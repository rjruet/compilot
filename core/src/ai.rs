//! Layer C: optional, explicit BYOK writing actions.
//!
//! Nothing in this module runs on the keystroke path. The user picks an
//! endpoint and model, stores an API key in the shell's credential store, and
//! triggers an action such as rewrite or expand. That matches the plan:
//! OpenCode and other cloud models are an action, never the autocomplete.
//!
//! Supported wire formats:
//! - `openai_compatible`: OpenCode Zen/Go, OpenRouter, OpenAI, Groq, Together,
//!   DeepSeek, Ollama, LM Studio — any `/chat/completions` server.
//! - `anthropic`: the Messages API.
//! - `google`: the Gemini `generateContent` API.
//!
//! OpenCode is one provider with two lanes. Zen and Go keep independent base
//! URLs and model ids but share one shell-supplied Console key. Every OpenCode
//! request carries a stable per-conversation `x-opencode-session` header and an
//! identifiable User-Agent; Go requires the session header.
//!
//! The key is passed in at call time, never stored in [`AiConfig`], never
//! serialized, never logged, and never placed in a URL. Shells are responsible
//! for keeping it (Windows Credential Manager today, Android Keystore later).

use std::fmt;
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::privacy::PrivacyPolicy;

pub const MAX_INPUT_CHARS: usize = 8_000;
pub const MAX_RESPONSE_CHARS: usize = 20_000;
/// The request budget rolls over after 30 days.
pub const BUDGET_PERIOD_SECS: u64 = 30 * 24 * 60 * 60;

pub const OPENCODE_ZEN_BASE_URL: &str = "https://opencode.ai/inference/openai/v1";
pub const OPENCODE_GO_BASE_URL: &str = "https://opencode.ai/inference/go/openai/v1";
pub const OPENCODE_ZEN_MODELS_URL: &str = "https://opencode.ai/inference/v1/models";
pub const OPENCODE_GO_MODELS_URL: &str = "https://opencode.ai/inference/go/v1/models";
pub const OPENCODE_USER_AGENT: &str = "Lekhok/0.1.1 (Windows; OpenCode-BYOK)";

/// Manual HTTP proxy for shells that sit behind one. Off by default; the
/// desktop settings own the toggle and validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProxyConfig {
    pub host: String,
    pub port: u16,
}

impl ProxyConfig {
    pub fn new(host: impl Into<String>, port: u16) -> Self {
        Self {
            host: host.into(),
            port,
        }
    }

    pub fn url(&self) -> String {
        let host = self.host.trim();
        if host.contains(':') && !host.starts_with('[') {
            format!("http://[{}]:{}", host, self.port)
        } else {
            format!("http://{}:{}", host, self.port)
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyTest {
    pub status: u16,
    pub latency_ms: u64,
}

static PROXY: OnceLock<RwLock<Option<ProxyConfig>>> = OnceLock::new();

fn proxy_slot() -> &'static RwLock<Option<ProxyConfig>> {
    PROXY.get_or_init(|| RwLock::new(None))
}

/// Set or clear the manual proxy. The next HTTP request rebuilds the shared
/// agent so DNS/TLS is not reused across different routes.
pub fn set_proxy(config: Option<ProxyConfig>) {
    if let Ok(mut slot) = proxy_slot().write() {
        *slot = config;
    }
}

pub fn proxy() -> Option<ProxyConfig> {
    proxy_slot().read().ok().and_then(|slot| slot.clone())
}

static AGENT_CACHE: OnceLock<Mutex<Option<(Option<ProxyConfig>, ureq::Agent)>>> = OnceLock::new();

fn agent_cache() -> &'static Mutex<Option<(Option<ProxyConfig>, ureq::Agent)>> {
    AGENT_CACHE.get_or_init(|| Mutex::new(None))
}

fn build_agent(proxy: Option<&ProxyConfig>) -> ureq::Agent {
    let mut builder = ureq::AgentBuilder::new().timeout(Duration::from_secs(120));
    if let Some(proxy) = proxy {
        if let Ok(proxy) = ureq::Proxy::new(&proxy.url()) {
            builder = builder.proxy(proxy);
        }
    }
    builder.build()
}

/// One agent keeps DNS/TLS/HTTP connections warm across ghost requests. It is
/// rebuilt only when the manual proxy changes.
pub fn http_agent() -> ureq::Agent {
    let current = proxy();
    let Ok(mut cache) = agent_cache().lock() else {
        return build_agent(current.as_ref());
    };
    if let Some((cached, agent)) = cache.as_ref() {
        if *cached == current {
            return agent.clone();
        }
    }
    let agent = build_agent(current.as_ref());
    *cache = Some((current, agent.clone()));
    agent
}

/// Test the proxy and an HTTPS URL through it. A status response still proves
/// the proxy reached the target; only a transport failure is an error.
pub fn test_proxy(config: &ProxyConfig, url: &str) -> Result<ProxyTest, AiError> {
    validate_base_url(url)?;
    let proxy = ureq::Proxy::new(&config.url())
        .map_err(|error| AiError::InvalidConfig(format!("invalid proxy: {error}")))?;
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(15))
        .proxy(proxy)
        .build();
    let started = Instant::now();
    match agent.get(url).call() {
        Ok(response) => Ok(ProxyTest {
            status: response.status(),
            latency_ms: started.elapsed().as_millis() as u64,
        }),
        Err(ureq::Error::Status(status, _)) => Ok(ProxyTest {
            status,
            latency_ms: started.elapsed().as_millis() as u64,
        }),
        Err(ureq::Error::Transport(error)) => Err(AiError::Http(error.to_string())),
    }
}

const SYSTEM_PROMPT: &str = "You are Lekhok, a writing assistant inside a keyboard. \
Follow the instruction exactly. Return only the requested text: no preamble, no \
explanation, no quotation marks and no markdown fences. Keep the language of the \
original unless the instruction asks for a translation. Support the input \
language or languages, including mixed-language text, without translating one \
language into another.";

/// How requests and responses are encoded for the configured endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ApiFormat {
    #[default]
    #[serde(rename = "openai_compatible")]
    OpenAiCompatible,
    Anthropic,
    Google,
}

/// What the user asked the model to do. These are explicit actions only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiAction {
    Rewrite,
    Expand,
    Shorten,
    Grammar,
    /// On-the-fly assist: correct the current line and continue it naturally.
    /// Used only by the opt-in assist overlay, never by plain autocomplete.
    Assist,
    /// Inline ghost only: return the next few words without repeating or
    /// correcting the typed text. This keeps the ghost a pure continuation.
    Continue,
    TranslateEnglish,
    TranslateBengali,
    /// Correct spelling only, preserving language, names, punctuation and
    /// wording. Used by the explicit background learning correction fallback,
    /// never by the keystroke path.
    SpellCorrect,
    Custom,
}

impl AiAction {
    pub fn label(self) -> &'static str {
        match self {
            AiAction::Rewrite => "Rewrite",
            AiAction::Expand => "Expand",
            AiAction::Shorten => "Shorten",
            AiAction::Grammar => "Fix grammar",
            AiAction::Assist => "Assist typing",
            AiAction::Continue => "Continue",
            AiAction::TranslateEnglish => "Translate to English",
            AiAction::TranslateBengali => "Translate to Bengali",
            AiAction::SpellCorrect => "Correct spelling",
            AiAction::Custom => "Custom",
        }
    }
}

/// A single explicit AI action. The text is what the user selected (or the
/// whole document in the playground), never a background keystroke stream.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiActionRequest {
    pub action: AiAction,
    pub text: String,
    /// Earlier text from the same field, used only as read-only context. The
    /// model must correct and continue `text`, not repeat this context.
    #[serde(default)]
    pub context: Option<String>,
    #[serde(default)]
    pub instruction: Option<String>,
}

/// The top-level provider family. Other OpenAI-compatible, Anthropic and Google
/// presets keep their existing `format`/`base_url`/`model` fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AiProvider {
    #[default]
    OpenCode,
    Other,
}

/// OpenCode's two inference lanes. They share a key but never share model or
/// base-URL state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum OpenCodeLane {
    #[default]
    Zen,
    Go,
}

/// User-facing BYOK configuration. Contains no secret material: only a masked
/// hint for display. `key_present` is filled in by the shell.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AiConfig {
    /// Config schema 2 introduces the OpenCode lane model. Missing values in an
    /// older file deliberately deserialize as schema 1 so migration can detect
    /// the legacy OpenCode Zen URL.
    #[serde(default = "legacy_schema_version")]
    pub schema_version: u32,
    pub enabled: bool,
    pub provider: AiProvider,
    pub format: ApiFormat,
    /// Effective fields for non-OpenCode providers. OpenCode reads its lane
    /// fields instead, so switching lanes cannot overwrite these presets.
    pub base_url: String,
    pub model: String,
    pub opencode_lane: OpenCodeLane,
    pub opencode_zen_base_url: String,
    pub opencode_zen_model: String,
    pub opencode_go_base_url: String,
    pub opencode_go_model: String,
    /// Stable for one assistant conversation. It is not a credential.
    pub opencode_session_id: String,
    pub max_tokens: u32,
    pub temperature: f32,
    pub timeout_secs: u64,
    /// 0 means no limit. Counts requests, not currency, so it works for every
    /// provider without hard-coding prices.
    pub monthly_request_limit: u32,
    pub requests_this_month: u32,
    pub period_start_unix: u64,
    /// Masked display hint such as "sk-a…wxyz". Never the full key.
    pub key_hint: String,
    pub key_present: bool,
}

fn legacy_schema_version() -> u32 {
    1
}

fn new_session_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default();
    format!(
        "lekhok-{millis:x}-{:016x}",
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            schema_version: 2,
            enabled: false,
            provider: AiProvider::OpenCode,
            format: ApiFormat::OpenAiCompatible,
            base_url: OPENCODE_ZEN_BASE_URL.to_string(),
            model: String::new(),
            opencode_lane: OpenCodeLane::Zen,
            opencode_zen_base_url: OPENCODE_ZEN_BASE_URL.to_string(),
            opencode_zen_model: String::new(),
            opencode_go_base_url: OPENCODE_GO_BASE_URL.to_string(),
            opencode_go_model: String::new(),
            opencode_session_id: new_session_id(),
            max_tokens: 1200,
            temperature: 0.4,
            timeout_secs: 30,
            monthly_request_limit: 0,
            requests_this_month: 0,
            period_start_unix: 0,
            key_hint: String::new(),
            key_present: false,
        }
    }
}

impl AiConfig {
    /// Parse either the legacy single-endpoint schema or the lane-aware schema.
    /// Invalid/future files are rejected rather than silently overwritten.
    pub fn from_json(text: &str) -> Result<Self, AiError> {
        let value: Value = serde_json::from_str(text)
            .map_err(|_| AiError::InvalidConfig("AI configuration is not valid JSON.".into()))?;
        let schema = value
            .get("schemaVersion")
            .and_then(Value::as_u64)
            .unwrap_or(1);
        if schema > 2 {
            return Err(AiError::InvalidConfig(format!(
                "AI configuration schema {schema} is newer than this app supports."
            )));
        }
        let mut config: Self = serde_json::from_value(value).map_err(|_| {
            AiError::InvalidConfig("AI configuration has invalid or missing fields.".into())
        })?;
        if schema <= 1 {
            config.migrate_legacy();
        }
        config.ensure_session_id();
        config.normalize();
        Ok(config)
    }

    fn migrate_legacy(&mut self) {
        let legacy_base = self.base_url.trim().trim_end_matches('/');
        let lower = legacy_base.to_ascii_lowercase();
        let is_opencode = self.format == ApiFormat::OpenAiCompatible
            && lower.starts_with("https://opencode.ai/")
            && (lower == "https://opencode.ai/zen/v1"
                || lower.contains("/zen/v1")
                || lower == OPENCODE_ZEN_BASE_URL
                || lower == OPENCODE_GO_BASE_URL);
        if is_opencode {
            self.provider = AiProvider::OpenCode;
            if lower == OPENCODE_GO_BASE_URL || lower.contains("/inference/go/") {
                self.opencode_lane = OpenCodeLane::Go;
                self.opencode_go_base_url = OPENCODE_GO_BASE_URL.to_string();
                self.opencode_go_model = self.model.trim().to_string();
                self.base_url = OPENCODE_GO_BASE_URL.to_string();
            } else {
                self.opencode_lane = OpenCodeLane::Zen;
                self.opencode_zen_base_url = OPENCODE_ZEN_BASE_URL.to_string();
                self.opencode_zen_model = self.model.trim().to_string();
                self.base_url = OPENCODE_ZEN_BASE_URL.to_string();
            }
        } else {
            // Ollama, LM Studio, llama.cpp and every other preset keep working
            // unchanged. Their effective fields remain base_url/model.
            self.provider = AiProvider::Other;
        }
        self.schema_version = 2;
    }

    pub fn ensure_session_id(&mut self) {
        if self.opencode_session_id.trim().is_empty() {
            self.opencode_session_id = new_session_id();
        }
    }

    /// Trim and clamp values from the UI before they are persisted. Lane fields
    /// are normalized independently; selecting a lane never copies one into the
    /// other.
    pub fn normalize(&mut self) {
        self.base_url = self.base_url.trim().trim_end_matches('/').to_string();
        self.model = self.model.trim().to_string();
        self.opencode_zen_base_url = self
            .opencode_zen_base_url
            .trim()
            .trim_end_matches('/')
            .to_string();
        self.opencode_go_base_url = self
            .opencode_go_base_url
            .trim()
            .trim_end_matches('/')
            .to_string();
        self.opencode_zen_model = self.opencode_zen_model.trim().to_string();
        self.opencode_go_model = self.opencode_go_model.trim().to_string();
        if self.opencode_zen_base_url.is_empty() {
            self.opencode_zen_base_url = OPENCODE_ZEN_BASE_URL.to_string();
        }
        if self.opencode_go_base_url.is_empty() {
            self.opencode_go_base_url = OPENCODE_GO_BASE_URL.to_string();
        }
        if self.provider == AiProvider::OpenCode {
            self.format = ApiFormat::OpenAiCompatible;
        }
        self.opencode_session_id = self
            .opencode_session_id
            .trim()
            .chars()
            .filter(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
            .take(128)
            .collect();
        self.ensure_session_id();
        // 400 was the old default. Reasoning models can spend that budget
        // before emitting any content and return an empty assistant message.
        if self.max_tokens == 400 {
            self.max_tokens = 1200;
        }
        self.max_tokens = self.max_tokens.clamp(32, 4_096);
        self.temperature = self.temperature.clamp(0.0, 2.0);
        self.timeout_secs = self.timeout_secs.clamp(5, 120);
        if self.monthly_request_limit > 10_000 {
            self.monthly_request_limit = 10_000;
        }
        self.key_hint.retain(|c| c != '\n' && c != '\r');
    }

    pub fn select_opencode_lane(&mut self, lane: OpenCodeLane) {
        self.provider = AiProvider::OpenCode;
        self.format = ApiFormat::OpenAiCompatible;
        self.opencode_lane = lane;
    }

    pub fn active_base_url(&self) -> &str {
        match (self.provider, self.opencode_lane) {
            (AiProvider::OpenCode, OpenCodeLane::Zen) => &self.opencode_zen_base_url,
            (AiProvider::OpenCode, OpenCodeLane::Go) => &self.opencode_go_base_url,
            (AiProvider::Other, _) => &self.base_url,
        }
    }

    pub fn active_model(&self) -> &str {
        match (self.provider, self.opencode_lane) {
            (AiProvider::OpenCode, OpenCodeLane::Zen) => &self.opencode_zen_model,
            (AiProvider::OpenCode, OpenCodeLane::Go) => &self.opencode_go_model,
            (AiProvider::Other, _) => &self.model,
        }
    }

    /// Count one request against the rolling budget. Returns the new count.
    pub fn begin_request(&mut self, now_unix: u64) -> Result<u32, AiError> {
        if self.period_start_unix == 0
            || now_unix.saturating_sub(self.period_start_unix) >= BUDGET_PERIOD_SECS
        {
            self.period_start_unix = now_unix;
            self.requests_this_month = 0;
        }
        if self.monthly_request_limit > 0 && self.requests_this_month >= self.monthly_request_limit
        {
            return Err(AiError::BudgetExceeded);
        }
        self.requests_this_month = self.requests_this_month.saturating_add(1);
        Ok(self.requests_this_month)
    }
}

/// A prepared HTTP call. Kept separate from [`execute`] so request shaping can
/// be unit-tested without a network. Debug output redacts every credential
/// header; the prepared value itself is only held by the executing shell.
#[derive(Clone)]
pub struct PreparedRequest {
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Value,
}

impl fmt::Debug for PreparedRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let headers = self.headers.iter().map(|(name, value)| {
            let safe = if matches!(
                name.to_ascii_lowercase().as_str(),
                "authorization" | "x-api-key" | "x-goog-api-key"
            ) {
                "[redacted]"
            } else {
                value.as_str()
            };
            (name.as_str(), safe)
        });
        formatter
            .debug_struct("PreparedRequest")
            .field("url", &self.url)
            .field("headers", &headers.collect::<Vec<_>>())
            .field("body", &self.body)
            .finish()
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiResult {
    pub text: String,
    pub action: AiAction,
    pub model: String,
    pub format: ApiFormat,
    pub latency_ms: u64,
    pub requests_this_month: u32,
    pub monthly_request_limit: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyReason {
    TokenLimit,
    Refusal,
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiError {
    Disabled,
    MissingKey,
    EmptyInput,
    InputTooLong,
    SensitiveContent,
    BudgetExceeded,
    MissingModel,
    InvalidConfig(String),
    Http(String),
    Auth(String),
    QuotaExceeded(String),
    Request(String),
    Upstream(String),
    Parse(String),
    EmptyResponse {
        reason: EmptyReason,
        message: String,
    },
    Cancelled,
}

impl fmt::Display for AiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AiError::Disabled => write!(f, "AI actions are turned off."),
            AiError::MissingKey => write!(
                f,
                "No API key saved. Add one below, or set LEKHOK_AI_KEY in the environment."
            ),
            AiError::EmptyInput => write!(f, "Select some text first."),
            AiError::InputTooLong => write!(
                f,
                "That selection is too long for one request (limit {} characters).",
                MAX_INPUT_CHARS
            ),
            AiError::SensitiveContent => write!(
                f,
                "That text looks like a card number or secret token, so it is never sent."
            ),
            AiError::BudgetExceeded => {
                write!(f, "The request budget for this period is used up.")
            }
            AiError::MissingModel => write!(f, "Enter a model id for this endpoint."),
            AiError::InvalidConfig(message) => write!(f, "{}", message),
            AiError::Http(message) => {
                write!(
                    f,
                    "Network unavailable — check the connection or endpoint ({}).",
                    message
                )
            }
            AiError::Auth(message) => write!(f, "Authentication failed: {}", message),
            AiError::QuotaExceeded(message) => {
                write!(f, "Quota or billing limit reached: {}", message)
            }
            AiError::Request(message) => {
                write!(f, "The endpoint rejected the request: {}", message)
            }
            AiError::Upstream(message) => write!(f, "The endpoint returned an error: {}", message),
            AiError::Parse(message) => write!(f, "Could not read the response: {}", message),
            AiError::EmptyResponse { message, .. } => write!(f, "{}", message),
            AiError::Cancelled => write!(f, "The request was cancelled."),
        }
    }
}

impl AiError {
    /// Whether repeating the same action once with a larger output budget
    /// could produce text. Refusals are final; empty responses and token-limit
    /// hits can come from reasoning models spending budget before content.
    pub fn retryable_empty(&self) -> bool {
        matches!(
            self,
            AiError::EmptyResponse {
                reason: EmptyReason::TokenLimit | EmptyReason::Empty,
                ..
            }
        )
    }

    pub fn is_auth(&self) -> bool {
        matches!(self, AiError::Auth(_))
    }

    pub fn is_quota(&self) -> bool {
        matches!(self, AiError::QuotaExceeded(_))
    }

    pub fn is_network(&self) -> bool {
        matches!(self, AiError::Http(_))
    }

    pub fn is_request(&self) -> bool {
        matches!(self, AiError::Request(_))
    }

    /// Expected provider/configuration outcomes stay in diagnostics and UI
    /// status; only parse/protocol/upstream faults become reportable issues.
    pub fn is_reportable_issue(&self) -> bool {
        matches!(self, AiError::Parse(_) | AiError::Upstream(_))
    }
}

fn transient_http_status(status: u16) -> bool {
    status == 408 || status == 429 || (500..=599).contains(&status)
}

fn quota_like_body(body: &str) -> bool {
    let lower = body.to_ascii_lowercase();
    [
        "quota",
        "billing",
        "insufficient_quota",
        "credit balance",
        "credits exhausted",
        "usage limit",
        "plan limit",
        "payment required",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn auth_like_bad_request(body: &str) -> bool {
    let lower = body.to_ascii_lowercase();
    [
        "api_key_invalid",
        "api key not valid",
        "invalid api key",
        "incorrect api key",
        "invalid_api_key",
        "invalid credential",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn retryable_http_status(status: u16, body: &str) -> bool {
    transient_http_status(status) && !(status == 429 && quota_like_body(body))
}

fn auth_http_status(status: u16) -> bool {
    status == 401 || status == 403
}

fn retry_after_secs(response: &ureq::Response) -> Option<u64> {
    response
        .header("Retry-After")
        .and_then(|value| value.trim().parse::<u64>().ok())
        .map(|seconds| seconds.min(5))
}

fn retry_delay(attempt: u32, retry_after: Option<u64>) -> Duration {
    if let Some(seconds) = retry_after {
        return Duration::from_secs(seconds.clamp(1, 5));
    }
    let millis = 80u64.saturating_mul(1u64 << attempt.min(4)).min(1_500);
    // Small deterministic jitter derived from the attempt keeps tests stable.
    Duration::from_millis(millis + u64::from(attempt) * 17)
}

fn http_status_error(status: u16, key: &str, body: &str) -> AiError {
    let detail = sanitize(body.trim(), key);
    if auth_http_status(status) || (status == 400 && auth_like_bad_request(body)) {
        return AiError::Auth(sanitize(&format!("HTTP {}: {}", status, detail), key));
    }
    let message = sanitize(&format!("HTTP {}: {}", status, detail), key);
    if status == 429 && quota_like_body(body) {
        return AiError::QuotaExceeded(message);
    }
    if !(400..500).contains(&status) || transient_http_status(status) {
        return AiError::Upstream(message);
    }
    AiError::Request(message)
}

fn empty_response(reason: EmptyReason) -> AiError {
    let message = match reason {
        EmptyReason::TokenLimit => {
            "The model used its output budget before returning text. Retry or choose a faster model."
        }
        EmptyReason::Refusal => "The model refused this request and returned no text.",
        EmptyReason::Empty => "The model returned no usable text. Retry or choose another model.",
    };
    AiError::EmptyResponse {
        reason,
        message: message.to_string(),
    }
}

fn looked_like_reasoning(message: &Value) -> bool {
    message.get("reasoning_content").is_some()
        || message.get("reasoning").is_some()
        || message.get("reasoning_details").is_some()
}

fn text_from_content(value: &Value) -> Option<String> {
    if let Some(text) = value.as_str() {
        let trimmed = text.trim();
        return (!trimmed.is_empty()).then(|| text.to_string());
    }
    let parts = value.as_array()?;
    let mut out = String::new();
    for part in parts {
        if part.get("thought").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        if let Some(kind) = part.get("type").and_then(Value::as_str) {
            if matches!(
                kind.to_ascii_lowercase().as_str(),
                "thinking" | "reasoning" | "reasoning_content" | "redacted_thinking"
            ) {
                continue;
            }
        }
        if let Some(text) = part.get("text").and_then(Value::as_str) {
            out.push_str(text);
        } else if let Some(text) = part.get("content").and_then(Value::as_str) {
            out.push_str(text);
        }
    }
    (!out.trim().is_empty()).then_some(out)
}

impl std::error::Error for AiError {}

/// A masked hint safe to persist and show. Never returns the full key.
pub fn masked_key(key: &str) -> String {
    let chars: Vec<char> = key.chars().collect();
    if chars.len() < 12 {
        return "••••".to_string();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{}…{}", head, tail)
}

fn validate_config(config: &AiConfig) -> Result<(), AiError> {
    if config.active_model().trim().is_empty() {
        return Err(AiError::MissingModel);
    }
    validate_base_url(config.active_base_url())
}

/// Base-URL rules only. Model discovery runs before a model is known, so it
/// must not require one.
fn validate_base_url(base: &str) -> Result<(), AiError> {
    let base = base.trim();
    if base.is_empty() {
        return Err(AiError::InvalidConfig(
            "Enter a base URL, for example https://opencode.ai/inference/openai/v1".to_string(),
        ));
    }
    let lower = base.to_ascii_lowercase();
    let is_http = lower.starts_with("http://");
    let is_https = lower.starts_with("https://");
    if !is_http && !is_https {
        return Err(AiError::InvalidConfig(
            "The base URL must start with https:// (or http:// for a loopback or private LAN server)."
                .to_string(),
        ));
    }
    if is_http && !is_local_or_private_base(base) {
        return Err(AiError::InvalidConfig(
            "Plain http:// is only allowed for a loopback or private LAN server. Use https:// for a remote endpoint."
                .to_string(),
        ));
    }
    Ok(())
}

/// Extract an authority host without accepting URL credentials. Loopback and
/// RFC1918 private IPv4 hosts are local-network endpoints; public hosts still
/// require HTTPS for requests.
fn base_host(base: &str) -> Option<String> {
    let lower = base.trim().to_ascii_lowercase();
    let rest = lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"))?;
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    if let Some(v6) = authority.strip_prefix('[') {
        return v6.split(']').next().map(str::to_string);
    }
    let host = if authority.matches(':').count() == 1 {
        authority.split(':').next()?
    } else {
        authority
    };
    Some(host.to_string())
}

fn is_local_or_private_base(base: &str) -> bool {
    let Some(host) = base_host(base) else {
        return false;
    };
    if host == "localhost" || host == "::1" {
        return true;
    }
    let Ok(ip) = host.parse::<std::net::Ipv4Addr>() else {
        return false;
    };
    let [a, b, _, _] = ip.octets();
    a == 127 || a == 10 || (a == 172 && (16..=31).contains(&b)) || (a == 192 && b == 168)
}

/// OpenAI-compatible loopback/private-LAN servers may accept keyless requests.
/// Public or non-OpenAI-compatible endpoints keep the key requirement.
pub fn endpoint_accepts_keyless(config: &AiConfig) -> bool {
    config.provider == AiProvider::Other
        && config.format == ApiFormat::OpenAiCompatible
        && is_local_or_private_base(config.active_base_url())
}

fn instruction_for(action: AiAction, custom: Option<&str>) -> Result<String, AiError> {
    let text = match action {
        AiAction::Rewrite => {
            "Rewrite the text so it is clearer and flows better. Keep the same language, meaning and tone."
        }
        AiAction::Expand => {
            "Expand the text with one or two natural, relevant sentences. Keep the same language and tone."
        }
        AiAction::Shorten => {
            "Make the text more concise without losing meaning. Keep the same language."
        }
        AiAction::Grammar => {
            "Fix spelling, grammar and punctuation. Keep the same language and wording where possible."
        }
        AiAction::Assist => {
            // The desktop shell supplies the full ghost instruction (correction
            // plus continuation length/tone) as a custom instruction. Use it
            // verbatim so the built-in one-sentence cap does not conflict with
            // the writer's chosen length. Without one, keep the built-in task.
            if let Some(custom) = custom.map(str::trim).filter(|value| !value.is_empty()) {
                return Ok(custom.to_string());
            }
            "Treat Context as read-only reference and do not repeat it. \
Detect and support English and Bengali independently, including mixed-language writing. \
Fix spelling, grammar and punctuation in Text, preserving names and naturally mixed words. \
Then continue Text naturally with at most one short sentence in the language of its final segment. \
Keep the writer's meaning and tone. If Text already reads well, only add the continuation. \
Return the complete corrected and continued Text with no commentary, labels or quotation marks."
        }
        AiAction::Continue => {
            let mut text = "Return only the next few words that naturally continue Text. \
Do not repeat, correct, rewrite, explain, or quote Text. \
Match the language and tone of Text. \
Return no labels, quotation marks, or commentary."
                .to_string();
            if let Some(custom) = custom.map(str::trim).filter(|value| !value.is_empty()) {
                text.push(' ');
                text.push_str(custom);
            }
            return Ok(text);
        }
        AiAction::TranslateEnglish => "Translate the text into natural English.",
        AiAction::TranslateBengali => "Translate the text into natural Bengali (বাংলা).",
        AiAction::SpellCorrect => {
            "Correct only misspelled words in Text, in any language or mixed-language text. \
Keep the exact language(s), meaning, word order, capitalization, punctuation, names, numbers, \
URLs and tone. Do not translate, rewrite, expand, shorten, explain or add commentary. \
If every word is already correctly spelled or is a valid name or brand, return Text unchanged. \
Return only the corrected text with no labels, quotes or markdown."
        }
        AiAction::Custom => {
            let custom = custom.unwrap_or("").trim();
            if custom.is_empty() {
                return Err(AiError::InvalidConfig(
                    "Write a custom instruction first.".to_string(),
                ));
            }
            return Ok(custom.to_string());
        }
    };
    Ok(text.to_string())
}

fn join_url(base: &str, suffix: &str) -> String {
    let base = base.trim().trim_end_matches('/');
    if base.ends_with(suffix) {
        base.to_string()
    } else {
        format!("{}/{}", base, suffix.trim_start_matches('/'))
    }
}

/// Build the HTTP request for the configured format. Pure and testable.
pub fn prepare(
    config: &AiConfig,
    key: &str,
    request: &AiActionRequest,
) -> Result<PreparedRequest, AiError> {
    prepare_with_session(config, key, request, &config.opencode_session_id)
}

/// Build a request with an explicit stable assistant-conversation id. Shells
/// keep this id for the lifetime of one conversation and may rotate it when the
/// user starts a new one.
pub fn prepare_with_session(
    config: &AiConfig,
    key: &str,
    request: &AiActionRequest,
    session_id: &str,
) -> Result<PreparedRequest, AiError> {
    prepare_with_session_mode(config, key, request, session_id, false)
}

/// Build a streaming request for OpenAI-compatible endpoints. The caller must
/// only use this for [`ApiFormat::OpenAiCompatible`]; other formats keep the
/// non-streaming path.
pub fn prepare_streaming_with_session(
    config: &AiConfig,
    key: &str,
    request: &AiActionRequest,
    session_id: &str,
) -> Result<PreparedRequest, AiError> {
    if config.format != ApiFormat::OpenAiCompatible {
        return Err(AiError::InvalidConfig(
            "Streaming is only supported for OpenAI-compatible endpoints.".into(),
        ));
    }
    prepare_with_session_mode(config, key, request, session_id, true)
}

fn prepare_with_session_mode(
    config: &AiConfig,
    key: &str,
    request: &AiActionRequest,
    session_id: &str,
    stream: bool,
) -> Result<PreparedRequest, AiError> {
    let text = request.text.trim();
    let context = request
        .context
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if text.is_empty() {
        return Err(AiError::EmptyInput);
    }
    let total_chars =
        text.chars().count() + context.map(|value| value.chars().count()).unwrap_or(0);
    if total_chars > MAX_INPUT_CHARS {
        return Err(AiError::InputTooLong);
    }
    let privacy = PrivacyPolicy::default();
    if privacy.contains_secret(text) || context.is_some_and(|value| privacy.contains_secret(value))
    {
        return Err(AiError::SensitiveContent);
    }
    validate_config(config)?;
    let key = key.trim();
    let is_opencode = config.provider == AiProvider::OpenCode;
    if key.is_empty() && (is_opencode || config.format != ApiFormat::OpenAiCompatible) {
        return Err(AiError::MissingKey);
    }
    if is_opencode {
        validate_session_id(session_id)?;
    }

    let instruction = instruction_for(request.action, request.instruction.as_deref())?;
    let prompt = prompt_text(request.action, &instruction, context, text);
    let model = config.active_model().trim();
    let base = config.active_base_url();

    match config.format {
        ApiFormat::OpenAiCompatible => {
            let mut headers = vec![("Content-Type".to_string(), "application/json".to_string())];
            if !key.is_empty() {
                headers.push(("Authorization".to_string(), format!("Bearer {}", key)));
            }
            if is_opencode {
                headers.push(("User-Agent".to_string(), OPENCODE_USER_AGENT.to_string()));
                headers.push(("x-opencode-session".to_string(), session_id.to_string()));
            }
            if config.provider == AiProvider::Other && base.contains("openrouter.ai") {
                headers.push(("HTTP-Referer".to_string(), "https://lekhok.app".to_string()));
                headers.push(("X-Title".to_string(), "Lekhok".to_string()));
            }
            Ok(PreparedRequest {
                url: join_url(base, "chat/completions"),
                headers,
                body: json!({
                    "model": model,
                    "messages": [
                        { "role": "system", "content": SYSTEM_PROMPT },
                        { "role": "user", "content": prompt }
                    ],
                    "max_tokens": config.max_tokens,
                    "temperature": config.temperature,
                    "stream": stream
                }),
            })
        }
        ApiFormat::Anthropic => {
            if key.is_empty() {
                return Err(AiError::MissingKey);
            }
            Ok(PreparedRequest {
                url: join_url(base, "messages"),
                headers: vec![
                    ("Content-Type".to_string(), "application/json".to_string()),
                    ("x-api-key".to_string(), key.to_string()),
                    ("anthropic-version".to_string(), "2023-06-01".to_string()),
                ],
                body: json!({
                    "model": model,
                    "max_tokens": config.max_tokens,
                    "temperature": config.temperature,
                    "system": SYSTEM_PROMPT,
                    "messages": [
                        { "role": "user", "content": prompt }
                    ]
                }),
            })
        }
        ApiFormat::Google => {
            if key.is_empty() {
                return Err(AiError::MissingKey);
            }
            let model = model.trim_start_matches("models/");
            let mut generation = json!({
                "maxOutputTokens": config.max_tokens,
                "temperature": config.temperature
            });
            if google_thinking_can_disable(model) {
                generation["thinkingConfig"] = json!({ "thinkingBudget": 0 });
            }
            Ok(PreparedRequest {
                url: join_url(base, &format!("models/{}:generateContent", model)),
                // Header auth keeps the key out of URLs and error messages.
                headers: vec![
                    ("Content-Type".to_string(), "application/json".to_string()),
                    ("x-goog-api-key".to_string(), key.to_string()),
                ],
                body: json!({
                    "systemInstruction": { "parts": [{ "text": SYSTEM_PROMPT }] },
                    "contents": [{
                        "role": "user",
                        "parts": [{ "text": prompt }]
                    }],
                    "generationConfig": generation
                }),
            })
        }
    }
}

/// Gemini 2.5 Flash and Flash-Lite accept thinkingBudget 0; Pro and unknown
/// models may reject it, so only send the field for known families.
fn google_thinking_can_disable(model: &str) -> bool {
    let lower = model
        .trim()
        .trim_start_matches("models/")
        .to_ascii_lowercase();
    lower.starts_with("gemini-2.5-flash")
}

fn validate_session_id(session_id: &str) -> Result<(), AiError> {
    let valid = !session_id.is_empty()
        && session_id.len() <= 128
        && session_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'));
    if valid {
        Ok(())
    } else {
        Err(AiError::InvalidConfig(
            "OpenCode needs a stable session id containing only letters, numbers, '-' or '_'."
                .to_string(),
        ))
    }
}

fn prompt_text(action: AiAction, instruction: &str, context: Option<&str>, text: &str) -> String {
    let label = match action {
        AiAction::Continue => "Text to continue",
        AiAction::Assist => "Text to correct and continue",
        _ => "Text",
    };
    match context {
        Some(context) => format!(
            "{instruction}\n\nContext (read-only; do not repeat or rewrite):\n{context}\n\n{label}:\n{text}"
        ),
        None => format!("{instruction}\n\n{label}:\n{text}"),
    }
}

/// One single-token correction from an `Assist` answer. Byte spans refer to the
/// typed base.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssistEdit {
    pub start: usize,
    pub end: usize,
    pub original: String,
    pub replacement: String,
}

/// An `Assist` answer split into span-scoped corrections and a continuation.
/// `corrected_base` is the typed base with only the accepted single-token edits
/// applied (all other bytes preserved). `continuation` is the trimmed text the
/// model added after the corrected base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistSplit {
    pub corrected_base: String,
    pub edits: Vec<AssistEdit>,
    pub continuation: String,
}

fn whitespace_tokens(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (index, ch) in text.char_indices() {
        if ch.is_whitespace() {
            if let Some(begin) = start.take() {
                out.push((begin, index));
            }
        } else if start.is_none() {
            start = Some(index);
        }
    }
    if let Some(begin) = start {
        out.push((begin, text.len()));
    }
    out
}

/// Split an `Assist` answer ("corrected Text + continuation") relative to the
/// typed base. Only same-token, same-script replacements (at most four, each
/// at most 40 characters, no control characters) are accepted as corrections;
/// anything else (a rewrite, a changed word count, a script switch, a long
/// answer) returns `None` so the caller fails closed to local Tier 0.
pub fn split_assist(base: &str, output: &str) -> Option<AssistSplit> {
    let text = output.trim().trim_matches('"').trim();
    if text.is_empty() || base.trim().is_empty() {
        return None;
    }
    let base_chars = base.trim_end().chars().count();
    let max_chars = base_chars
        .saturating_mul(2)
        .saturating_add(320)
        .clamp(320, 720);
    if text.chars().count() > max_chars {
        return None;
    }
    let base_tokens = whitespace_tokens(base);
    let out_tokens = whitespace_tokens(text);
    let count = base_tokens.len();
    if count == 0 || out_tokens.len() < count {
        return None;
    }
    let mut edits: Vec<AssistEdit> = Vec::new();
    for (before_span, after_span) in base_tokens.iter().zip(out_tokens.iter()).take(count) {
        let before = &base[before_span.0..before_span.1];
        let after = &text[after_span.0..after_span.1];
        if before == after {
            continue;
        }
        if before.chars().count() > 40
            || after.chars().count() > 40
            || after.is_empty()
            || after.chars().any(char::is_control)
            || crate::tokenizer::script_of(before) != crate::tokenizer::script_of(after)
        {
            return None;
        }
        edits.push(AssistEdit {
            start: before_span.0,
            end: before_span.1,
            original: before.to_string(),
            replacement: after.to_string(),
        });
        if edits.len() > 4 {
            return None;
        }
    }
    let continuation_start = out_tokens[count - 1].1;
    let continuation = text[continuation_start..].trim().to_string();
    if edits.is_empty() && continuation.is_empty() {
        return None;
    }
    // Guard against a changed token count (for example "dont" split into
    // "do not") shifting the one-to-one alignment: if the apparent
    // continuation starts with a word that an edit just replaced, the model
    // has not finished restating the base and the split is unsafe.
    let word_key = |word: &str| -> String {
        word.trim_matches(|ch: char| !ch.is_alphanumeric())
            .to_lowercase()
    };
    if let Some(first) = continuation.split_whitespace().next() {
        let first = word_key(first);
        if !first.is_empty() && edits.iter().any(|edit| word_key(&edit.original) == first) {
            return None;
        }
    }
    // Rewriting every token of a longer line is a rewrite, not a correction.
    if count >= 3 && edits.len() == count {
        return None;
    }
    let mut corrected_base = String::with_capacity(base.len());
    let mut cursor = 0usize;
    for edit in &edits {
        if edit.start < cursor || edit.end > base.len() || edit.start >= edit.end {
            return None;
        }
        corrected_base.push_str(&base[cursor..edit.start]);
        corrected_base.push_str(&edit.replacement);
        cursor = edit.end;
    }
    corrected_base.push_str(&base[cursor..]);
    Some(AssistSplit {
        corrected_base,
        edits,
        continuation,
    })
}

fn tidy(text: &str) -> String {
    let mut out = text.trim().to_string();
    if out.starts_with("```") && out.ends_with("```") {
        if let Some(first_newline) = out.find('\n') {
            out = out[first_newline + 1..].trim_end().to_string();
        }
        if out.ends_with("```") {
            out.truncate(out.len() - 3);
        }
        out = out.trim().to_string();
    }
    if out.chars().count() > MAX_RESPONSE_CHARS {
        out = out.chars().take(MAX_RESPONSE_CHARS).collect();
    }
    out
}

/// Extract the assistant text from any of the three response shapes. Reasoning
/// or thinking blocks are never shown; a reasoning-only or token-limited
/// response becomes a structured retryable error instead of a generic "empty
/// assistant message".
pub fn parse_response(format: ApiFormat, body: &str) -> Result<String, AiError> {
    let value: Value =
        serde_json::from_str(body).map_err(|_| AiError::Parse("response was not JSON".into()))?;

    let (text, empty_reason) = match format {
        ApiFormat::OpenAiCompatible => {
            let choice = value
                .get("choices")
                .and_then(|c| c.get(0))
                .ok_or_else(|| AiError::Parse("no choices in response".into()))?;
            let finish = choice
                .get("finish_reason")
                .and_then(Value::as_str)
                .unwrap_or("");
            let message = choice.get("message");
            let content = message.and_then(|m| m.get("content"));
            let extracted = content
                .and_then(text_from_content)
                .or_else(|| choice.get("text").and_then(text_from_content));
            if let Some(text) = extracted {
                (text, None)
            } else {
                let refusal = message
                    .and_then(|m| m.get("refusal"))
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.trim().is_empty())
                    || finish == "content_filter"
                    || finish == "refusal";
                let reasoning = message.is_some_and(looked_like_reasoning);
                let reason = if refusal {
                    EmptyReason::Refusal
                } else if finish == "length" || reasoning {
                    EmptyReason::TokenLimit
                } else {
                    EmptyReason::Empty
                };
                (String::new(), Some(reason))
            }
        }
        ApiFormat::Anthropic => {
            let content = value
                .get("content")
                .ok_or_else(|| AiError::Parse("no content in response".into()))?;
            let stop = value
                .get("stop_reason")
                .and_then(Value::as_str)
                .unwrap_or("");
            let extracted = text_from_content(content);
            if let Some(text) = extracted {
                (text, None)
            } else {
                let has_thinking = content.as_array().is_some_and(|parts| {
                    parts.iter().any(|part| {
                        matches!(
                            part.get("type").and_then(Value::as_str),
                            Some("thinking" | "reasoning" | "redacted_thinking")
                        )
                    })
                });
                let reason = if stop == "refusal" {
                    EmptyReason::Refusal
                } else if stop == "max_tokens" || has_thinking {
                    EmptyReason::TokenLimit
                } else {
                    EmptyReason::Empty
                };
                (String::new(), Some(reason))
            }
        }
        ApiFormat::Google => {
            let candidate = value
                .get("candidates")
                .and_then(|c| c.get(0))
                .ok_or_else(|| AiError::Parse("no candidates in response".into()))?;
            let parts = candidate
                .get("content")
                .and_then(|c| c.get("parts"))
                .ok_or_else(|| AiError::Parse("no content in response".into()))?;
            let finish = candidate
                .get("finishReason")
                .and_then(Value::as_str)
                .unwrap_or("");
            let extracted = text_from_content(parts);
            if let Some(text) = extracted {
                (text, None)
            } else {
                let has_thought = parts.as_array().is_some_and(|items| {
                    items.iter().any(|part| {
                        part.get("thought").and_then(Value::as_bool) == Some(true)
                            || matches!(
                                part.get("type").and_then(Value::as_str),
                                Some("thinking" | "reasoning")
                            )
                    })
                });
                let reason = if matches!(finish, "SAFETY" | "REFUSAL" | "PROHIBITED_CONTENT") {
                    EmptyReason::Refusal
                } else if finish == "MAX_TOKENS" || has_thought {
                    EmptyReason::TokenLimit
                } else {
                    EmptyReason::Empty
                };
                (String::new(), Some(reason))
            }
        }
    };

    let text = tidy(&text);
    if text.is_empty() {
        return Err(empty_response(empty_reason.unwrap_or(EmptyReason::Empty)));
    }
    Ok(text)
}

fn sanitize(message: &str, key: &str) -> String {
    let mut out = message.replace('\n', " ");
    if !key.is_empty() {
        out = out.replace(key, "[redacted]");
    }
    out.chars().take(400).collect()
}

/// One model advertised by an endpoint, with enough detail for the UI to group
/// the list into free and paid picks.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    /// `Some(true)` = advertised as free, `Some(false)` = paid,
    /// `None` = the endpoint gave no pricing metadata.
    pub free: Option<bool>,
}

/// The discovery URL for the active provider/lane. OpenCode Go intentionally
/// uses `/inference/go/v1/models`, not its `/openai/v1` chat base plus `models`.
pub fn models_url(config: &AiConfig) -> String {
    let base = config.active_base_url().trim().trim_end_matches('/');
    if config.format == ApiFormat::Google {
        return join_url(base, "models");
    }
    if config.provider == AiProvider::OpenCode {
        match (config.opencode_lane, base) {
            (OpenCodeLane::Zen, OPENCODE_ZEN_BASE_URL) => OPENCODE_ZEN_MODELS_URL.to_string(),
            (OpenCodeLane::Go, OPENCODE_GO_BASE_URL) => OPENCODE_GO_MODELS_URL.to_string(),
            _ => join_url(base, "models"),
        }
    } else {
        join_url(base, "models")
    }
}

/// Read the models an endpoint advertises. OpenAI-compatible endpoints use
/// `data[].id` or `models[].name`; Google AI Studio uses the Gemini `models`
/// endpoint with `supportedGenerationMethods` and display names.
pub fn list_models(config: &AiConfig, key: &str) -> Result<Vec<ModelInfo>, AiError> {
    list_models_with_session(config, key, &config.opencode_session_id)
}

pub fn list_models_with_session(
    config: &AiConfig,
    key: &str,
    session_id: &str,
) -> Result<Vec<ModelInfo>, AiError> {
    if config.format != ApiFormat::OpenAiCompatible && config.format != ApiFormat::Google {
        return Err(AiError::InvalidConfig(
            "Model discovery works with OpenAI-compatible and Google Gemini endpoints; type the model id for this provider."
                .to_string(),
        ));
    }
    validate_base_url(config.active_base_url())?;
    let key = key.trim();
    if config.format == ApiFormat::Google && key.is_empty() {
        return Err(AiError::MissingKey);
    }
    if config.provider == AiProvider::OpenCode && config.format == ApiFormat::OpenAiCompatible {
        // The public inference catalog is readable without a key. A key, when
        // present, narrows it to the workspace's available models.
        validate_session_id(session_id)?;
    }

    let url = models_url(config);
    let agent = http_agent();
    let mut call = agent.get(&url);
    if config.format == ApiFormat::Google {
        if !key.is_empty() {
            call = call.set("x-goog-api-key", key);
        }
        call = call.set("Accept", "application/json");
    } else {
        if !key.is_empty() {
            call = call.set("Authorization", &format!("Bearer {}", key));
        }
        if config.provider == AiProvider::OpenCode {
            call = call
                .set("User-Agent", OPENCODE_USER_AGENT)
                .set("x-opencode-session", session_id);
        }
    }
    let body = match call.call() {
        Ok(response) => response
            .into_string()
            .map_err(|error| AiError::Http(sanitize(&error.to_string(), key)))?,
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            return Err(http_status_error(code, key, &body));
        }
        Err(ureq::Error::Transport(error)) => {
            return Err(AiError::Http(sanitize(&error.to_string(), key)));
        }
    };
    let mut models = if config.format == ApiFormat::Google {
        parse_google_models(&body)?
    } else {
        parse_models(&body)?
    };
    if config.format == ApiFormat::OpenAiCompatible
        && is_local_or_private_base(config.active_base_url())
    {
        for model in &mut models {
            model.free = Some(true);
        }
    }
    Ok(models)
}

/// Parse Google AI Studio's `models[]` response. Only models that support
/// `generateContent` are listed; `models/` prefixes are normalized and a dated
/// tier table marks known free/paid families, leaving new models unknown.
pub fn parse_google_models(body: &str) -> Result<Vec<ModelInfo>, AiError> {
    let value: Value =
        serde_json::from_str(body).map_err(|_| AiError::Parse("response was not JSON".into()))?;
    let entries = value
        .get("models")
        .and_then(Value::as_array)
        .ok_or_else(|| AiError::Parse("the endpoint returned no models".into()))?;
    let mut models: Vec<ModelInfo> = Vec::new();
    for entry in entries {
        let Some(raw_name) = entry.get("name").and_then(Value::as_str) else {
            continue;
        };
        let raw_name = raw_name.trim();
        let id = raw_name.strip_prefix("models/").unwrap_or(raw_name);
        if id.is_empty() {
            continue;
        }
        if let Some(methods) = entry
            .get("supportedGenerationMethods")
            .and_then(Value::as_array)
        {
            let supports_generate = methods
                .iter()
                .filter_map(Value::as_str)
                .any(|method| method == "generateContent");
            if !supports_generate {
                continue;
            }
        }
        let name = entry
            .get("displayName")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or(id);
        if !models.iter().any(|existing| existing.id == id) {
            models.push(ModelInfo {
                id: id.to_string(),
                name: name.to_string(),
                free: google_model_tier(id),
            });
        }
    }
    if models.is_empty() {
        return Err(AiError::Parse("the endpoint returned no models".into()));
    }
    sort_models(&mut models);
    Ok(models)
}

/// Dated Google AI Studio tier hint. The models API does not expose a reliable
/// billing flag; known fast/flash families are marked free-tier, pro/paid media
/// families paid, and anything newer stays unknown for the UI to label.
pub fn google_model_tier(id: &str) -> Option<bool> {
    let lower = id.trim().to_ascii_lowercase();
    if lower.is_empty()
        || lower.contains("embedding")
        || lower.contains("aqa")
        || lower.contains("imagen")
        || lower.contains("veo")
        || lower.contains("lyria")
    {
        return None;
    }
    if lower.contains("flash")
        || lower.starts_with("gemini-2.0-flash")
        || lower.starts_with("gemini-2.5-flash")
    {
        return Some(true);
    }
    if lower.contains("pro") || lower.contains("ultra") || lower.contains("nano-banana") {
        return Some(false);
    }
    None
}

fn sort_models(models: &mut [ModelInfo]) {
    models.sort_by(|left, right| {
        let rank = |model: &ModelInfo| match model.free {
            Some(true) => 0,
            None => 1,
            Some(false) => 2,
        };
        rank(left)
            .cmp(&rank(right))
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
            .then_with(|| left.id.cmp(&right.id))
    });
}

/// Parse both the OpenAI `data[].id` shape and the Ollama `models[].name`
/// shape, keeping names and price information when the endpoint provides them.
/// Free models are listed first.
pub fn parse_models(body: &str) -> Result<Vec<ModelInfo>, AiError> {
    let value: Value =
        serde_json::from_str(body).map_err(|_| AiError::Parse("response was not JSON".into()))?;
    let mut models: Vec<ModelInfo> = Vec::new();

    for key in ["data", "models"] {
        if let Some(entries) = value.get(key).and_then(Value::as_array) {
            for entry in entries {
                if let Some(model) = model_info(entry) {
                    if !models.iter().any(|existing| existing.id == model.id) {
                        models.push(model);
                    }
                }
            }
        }
    }

    sort_models(&mut models);
    if models.is_empty() {
        return Err(AiError::Parse("the endpoint returned no models".into()));
    }
    Ok(models)
}

fn model_info(entry: &Value) -> Option<ModelInfo> {
    let id = entry
        .get("id")
        .and_then(Value::as_str)
        .or_else(|| entry.get("name").and_then(Value::as_str))?
        .trim();
    if id.is_empty() {
        return None;
    }
    let name = entry
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(id);
    Some(ModelInfo {
        id: id.to_string(),
        name: name.to_string(),
        free: model_is_free(entry, id),
    })
}

/// Recognize the free markers used by OpenCode Zen and OpenRouter, plus the
/// `cost` / `pricing` blocks both APIs expose when they publish prices.
fn model_is_free(entry: &Value, id: &str) -> Option<bool> {
    let lower = id.to_ascii_lowercase();
    if lower.ends_with(":free") || lower.contains("-free") {
        return Some(true);
    }
    if let Some(cost) = entry.get("cost") {
        let input = cost.pointer("/text/input/price").and_then(value_as_f64);
        let output = cost.pointer("/text/output/price").and_then(value_as_f64);
        if input.is_some() || output.is_some() {
            return Some(input.unwrap_or(0.0) == 0.0 && output.unwrap_or(0.0) == 0.0);
        }
    }
    if let Some(pricing) = entry.get("pricing") {
        let prompt = pricing.get("prompt").and_then(value_as_f64);
        let completion = pricing.get("completion").and_then(value_as_f64);
        if prompt.is_some() || completion.is_some() {
            return Some(prompt.unwrap_or(0.0) == 0.0 && completion.unwrap_or(0.0) == 0.0);
        }
    }
    None
}

fn value_as_f64(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()))
}

/// Run an explicit action. Blocking; callers on a UI thread should offload it.
pub fn execute(
    config: &AiConfig,
    key: &str,
    request: &AiActionRequest,
) -> Result<AiResult, AiError> {
    execute_with_session(config, key, request, &config.opencode_session_id)
}

/// Strict inline-ghost request policy: short budget and no empty-response
/// budget escalation. The caller circuit-breaks a model that spends its budget
/// on hidden reasoning instead of retrying the same short request repeatedly.
pub fn execute_ghost(
    config: &AiConfig,
    key: &str,
    request: &AiActionRequest,
) -> Result<AiResult, AiError> {
    execute_with_session_policy(config, key, request, &config.opencode_session_id, false)
}

pub fn execute_streaming(
    config: &AiConfig,
    key: &str,
    request: &AiActionRequest,
    on_piece: &mut dyn FnMut(&str),
    cancel: &AtomicBool,
) -> Result<AiResult, AiError> {
    execute_streaming_with_session(
        config,
        key,
        request,
        &config.opencode_session_id,
        on_piece,
        cancel,
    )
}

pub fn execute_streaming_ghost(
    config: &AiConfig,
    key: &str,
    request: &AiActionRequest,
    on_piece: &mut dyn FnMut(&str),
    cancel: &AtomicBool,
) -> Result<AiResult, AiError> {
    execute_streaming_with_session_policy(
        config,
        key,
        request,
        &config.opencode_session_id,
        on_piece,
        cancel,
        false,
    )
}

/// Warm DNS/TLS for the configured endpoint without sending user text. The
/// caller decides when this is allowed (explicit AI on, not incognito). A
/// status error still means the connection is warm; only transport failures
/// are reported.
pub fn prewarm(config: &AiConfig, key: &str) -> Result<(), AiError> {
    if !config.enabled {
        return Err(AiError::Disabled);
    }
    validate_base_url(config.active_base_url())?;
    let url = models_url(config);
    let mut call = http_agent().get(&url).timeout(Duration::from_secs(5));
    if !key.trim().is_empty() {
        call = call.set("Authorization", &format!("Bearer {}", key));
    }
    if config.provider == AiProvider::OpenCode {
        call = call
            .set("User-Agent", OPENCODE_USER_AGENT)
            .set("x-opencode-session", &config.opencode_session_id);
    }
    match call.call() {
        Ok(_) | Err(ureq::Error::Status(_, _)) => Ok(()),
        Err(ureq::Error::Transport(error)) => Err(AiError::Http(sanitize(&error.to_string(), key))),
    }
}

pub fn execute_with_session(
    config: &AiConfig,
    key: &str,
    request: &AiActionRequest,
    session_id: &str,
) -> Result<AiResult, AiError> {
    execute_with_session_policy(config, key, request, session_id, true)
}

fn execute_with_session_policy(
    config: &AiConfig,
    key: &str,
    request: &AiActionRequest,
    session_id: &str,
    allow_token_escalation: bool,
) -> Result<AiResult, AiError> {
    if !config.enabled {
        return Err(AiError::Disabled);
    }
    let started = Instant::now();
    let mut attempt_config = config.clone();
    let mut transient_attempts = 0u32;
    let mut empty_retries = 0u32;
    loop {
        let prepared = prepare_with_session(&attempt_config, key, request, session_id)?;
        let mut call = http_agent()
            .post(&prepared.url)
            .timeout(Duration::from_secs(
                attempt_config.timeout_secs.clamp(5, 120),
            ));
        for (name, value) in &prepared.headers {
            call = call.set(name, value);
        }

        let body = match call.send_json(prepared.body.clone()) {
            Ok(response) => {
                let status = response.status();
                let retry_after = retry_after_secs(&response);
                let body = response
                    .into_string()
                    .map_err(|e| AiError::Http(sanitize(&e.to_string(), key)))?;
                if !(200..300).contains(&status) {
                    if retryable_http_status(status, &body) && transient_attempts < 2 {
                        std::thread::sleep(retry_delay(transient_attempts, retry_after));
                        transient_attempts += 1;
                        continue;
                    }
                    return Err(http_status_error(status, key, &body));
                }
                body
            }
            Err(ureq::Error::Status(code, response)) => {
                let retry_after = retry_after_secs(&response);
                let body = response.into_string().unwrap_or_default();
                if retryable_http_status(code, &body) && transient_attempts < 2 {
                    std::thread::sleep(retry_delay(transient_attempts, retry_after));
                    transient_attempts += 1;
                    continue;
                }
                return Err(http_status_error(code, key, &body));
            }
            Err(ureq::Error::Transport(error)) => {
                if transient_attempts < 2 {
                    std::thread::sleep(retry_delay(transient_attempts, None));
                    transient_attempts += 1;
                    continue;
                }
                return Err(AiError::Http(sanitize(&error.to_string(), key)));
            }
        };

        match parse_response(attempt_config.format, &body) {
            Ok(text) => {
                return Ok(AiResult {
                    text,
                    action: request.action,
                    model: attempt_config.active_model().to_string(),
                    format: attempt_config.format,
                    latency_ms: started.elapsed().as_millis() as u64,
                    requests_this_month: config.requests_this_month,
                    monthly_request_limit: config.monthly_request_limit,
                });
            }
            Err(error) => {
                let can_retry = allow_token_escalation
                    && empty_retries < 2
                    && error.retryable_empty()
                    && attempt_config.max_tokens < 4_096;
                if can_retry {
                    empty_retries += 1;
                    let next = if attempt_config.max_tokens <= 256 {
                        attempt_config.max_tokens.saturating_mul(4)
                    } else {
                        attempt_config.max_tokens.saturating_mul(2)
                    };
                    attempt_config.max_tokens = next.clamp(256, 4_096);
                    continue;
                }
                return Err(error);
            }
        }
    }
}

/// Run an OpenAI-compatible request as Server-Sent Events. Each content delta is
/// handed to `on_piece` as soon as it arrives, so the shell can paint the ghost
/// before the full completion finishes. Non-OpenAI formats fall back to the
/// non-streaming path.
pub fn execute_streaming_with_session(
    config: &AiConfig,
    key: &str,
    request: &AiActionRequest,
    session_id: &str,
    on_piece: &mut dyn FnMut(&str),
    cancel: &AtomicBool,
) -> Result<AiResult, AiError> {
    execute_streaming_with_session_policy(config, key, request, session_id, on_piece, cancel, true)
}

fn execute_streaming_with_session_policy(
    config: &AiConfig,
    key: &str,
    request: &AiActionRequest,
    session_id: &str,
    on_piece: &mut dyn FnMut(&str),
    cancel: &AtomicBool,
    allow_token_escalation: bool,
) -> Result<AiResult, AiError> {
    if !config.enabled {
        return Err(AiError::Disabled);
    }
    if config.format != ApiFormat::OpenAiCompatible {
        return execute_with_session_policy(
            config,
            key,
            request,
            session_id,
            allow_token_escalation,
        );
    }
    let prepared = prepare_streaming_with_session(config, key, request, session_id)?;
    let started = Instant::now();
    let response = {
        let mut transient_attempts = 0u32;
        loop {
            if cancel.load(Ordering::SeqCst) {
                return Err(AiError::Cancelled);
            }
            let mut call = http_agent()
                .post(&prepared.url)
                .timeout(Duration::from_secs(config.timeout_secs.clamp(5, 120)));
            for (name, value) in &prepared.headers {
                call = call.set(name, value);
            }
            match call.send_json(prepared.body.clone()) {
                Ok(response) => {
                    let status = response.status();
                    if !(200..300).contains(&status) {
                        let retry_after = retry_after_secs(&response);
                        let body = response.into_string().unwrap_or_default();
                        if retryable_http_status(status, &body) && transient_attempts < 2 {
                            std::thread::sleep(retry_delay(transient_attempts, retry_after));
                            transient_attempts += 1;
                            continue;
                        }
                        return Err(http_status_error(status, key, &body));
                    }
                    break response;
                }
                Err(ureq::Error::Status(code, response)) => {
                    let retry_after = retry_after_secs(&response);
                    let body = response.into_string().unwrap_or_default();
                    if retryable_http_status(code, &body) && transient_attempts < 2 {
                        std::thread::sleep(retry_delay(transient_attempts, retry_after));
                        transient_attempts += 1;
                        continue;
                    }
                    return Err(http_status_error(code, key, &body));
                }
                Err(ureq::Error::Transport(error)) => {
                    if transient_attempts < 2 {
                        std::thread::sleep(retry_delay(transient_attempts, None));
                        transient_attempts += 1;
                        continue;
                    }
                    return Err(AiError::Http(sanitize(&error.to_string(), key)));
                }
            }
        }
    };

    let reader = BufReader::new(response.into_reader());
    let mut text = String::new();
    let mut saw_reasoning = false;
    let mut refusal = false;
    for line in reader.lines() {
        if cancel.load(Ordering::SeqCst) {
            return Err(AiError::Cancelled);
        }
        let line = line.map_err(|error| AiError::Http(sanitize(&error.to_string(), key)))?;
        let trimmed = line.trim();
        let Some(data) = trimmed.strip_prefix("data:") else {
            continue;
        };
        let data = data.trim();
        if data == "[DONE]" {
            break;
        }
        if let Ok(value) = serde_json::from_str::<Value>(data) {
            if value.get("error").is_some() {
                return Err(AiError::Upstream(sanitize(data, key)));
            }
            if value
                .get("choices")
                .and_then(|c| c.get(0))
                .and_then(|c| c.get("finish_reason"))
                .and_then(Value::as_str)
                .is_some_and(|reason| matches!(reason, "content_filter" | "refusal"))
            {
                refusal = true;
            }
            if sse_has_reasoning(&value) {
                saw_reasoning = true;
            }
        }
        if let Some(piece) = sse_delta(data) {
            text.push_str(&piece);
            on_piece(&piece);
        }
    }
    if text.trim().is_empty() {
        return Err(empty_response(if refusal {
            EmptyReason::Refusal
        } else if saw_reasoning {
            EmptyReason::TokenLimit
        } else {
            EmptyReason::Empty
        }));
    }
    Ok(AiResult {
        text,
        action: request.action,
        model: config.active_model().to_string(),
        format: config.format,
        latency_ms: started.elapsed().as_millis() as u64,
        requests_this_month: config.requests_this_month,
        monthly_request_limit: config.monthly_request_limit,
    })
}

/// Extract one text delta from an OpenAI-compatible SSE `data:` payload.
/// Supports both a plain string and an array of content parts; reasoning
/// deltas are never painted as assistant text.
fn sse_delta(data: &str) -> Option<String> {
    let value: Value = serde_json::from_str(data).ok()?;
    let delta = value.get("choices")?.get(0usize)?.get("delta")?;
    let content = delta.get("content")?;
    let piece = text_from_content(content)?;
    (!piece.is_empty()).then_some(piece)
}

fn sse_has_reasoning(value: &Value) -> bool {
    let Some(delta) = value
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("delta"))
    else {
        return false;
    };
    ["reasoning_content", "reasoning", "reasoning_details"]
        .iter()
        .any(|key| delta.get(*key).is_some_and(|v| !v.is_null()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxy_url_is_standard_http_or_ipv6() {
        assert_eq!(
            ProxyConfig::new("192.168.46.8", 8080).url(),
            "http://192.168.46.8:8080"
        );
        assert_eq!(
            ProxyConfig::new("proxy.local", 3128).url(),
            "http://proxy.local:3128"
        );
        assert_eq!(
            ProxyConfig::new("2001:db8::1", 8080).url(),
            "http://[2001:db8::1]:8080"
        );
    }

    fn cfg(format: ApiFormat, base: &str) -> AiConfig {
        AiConfig {
            enabled: true,
            provider: AiProvider::Other,
            format,
            base_url: base.to_string(),
            model: "test-model".to_string(),
            ..AiConfig::default()
        }
    }

    fn opencode(lane: OpenCodeLane, model: &str) -> AiConfig {
        AiConfig {
            enabled: true,
            provider: AiProvider::OpenCode,
            format: ApiFormat::OpenAiCompatible,
            opencode_lane: lane,
            opencode_zen_model: "zen-model".to_string(),
            opencode_go_model: model.to_string(),
            opencode_session_id: "conversation-123".to_string(),
            ..AiConfig::default()
        }
    }

    fn request(action: AiAction, text: &str) -> AiActionRequest {
        AiActionRequest {
            action,
            text: text.to_string(),
            context: None,
            instruction: None,
        }
    }

    #[test]
    fn raises_the_old_token_default_for_reasoning_models() {
        let mut config = cfg(ApiFormat::OpenAiCompatible, "https://x.test/v1");
        config.max_tokens = 400;
        config.normalize();
        assert_eq!(config.max_tokens, 1200);
        config.max_tokens = 512;
        config.normalize();
        assert_eq!(config.max_tokens, 512);
    }

    #[test]
    fn opencode_style_request_is_openai_compatible() {
        let config = opencode(OpenCodeLane::Zen, "go-model");
        let prepared = prepare(
            &config,
            "sk-secret-key",
            &request(AiAction::Rewrite, "hello"),
        )
        .expect("request");
        assert_eq!(
            prepared.url,
            "https://opencode.ai/inference/openai/v1/chat/completions"
        );
        assert!(!prepared.url.contains("sk-secret-key"));
        let auth = prepared
            .headers
            .iter()
            .find(|(name, _)| name == "Authorization")
            .map(|(_, value)| value.as_str());
        assert_eq!(auth, Some("Bearer sk-secret-key"));
        assert_eq!(prepared.body["model"], "zen-model");
        assert_eq!(prepared.body["messages"][0]["role"], "system");
        assert!(prepared.body["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("hello"));
        assert_eq!(prepared.body["max_tokens"], 1200);
    }

    #[test]
    fn migrates_legacy_opencode_config_without_losing_other_presets() {
        let legacy = r#"{
            "enabled": true,
            "format": "openai_compatible",
            "baseUrl": "https://opencode.ai/zen/v1/",
            "model": "legacy-zen-model",
            "maxTokens": 512,
            "monthlyRequestLimit": 9
        }"#;
        let migrated = AiConfig::from_json(legacy).expect("legacy config");
        assert_eq!(migrated.schema_version, 2);
        assert_eq!(migrated.provider, AiProvider::OpenCode);
        assert_eq!(migrated.opencode_lane, OpenCodeLane::Zen);
        assert_eq!(migrated.active_base_url(), OPENCODE_ZEN_BASE_URL);
        assert_eq!(migrated.active_model(), "legacy-zen-model");
        assert_eq!(migrated.max_tokens, 512);
        assert_eq!(migrated.monthly_request_limit, 9);
        assert!(!migrated.opencode_session_id.is_empty());

        let other = r#"{
            "enabled": true,
            "format": "openai_compatible",
            "baseUrl": "http://localhost:11434/v1",
            "model": "qwen2.5:0.5b"
        }"#;
        let migrated = AiConfig::from_json(other).expect("local preset");
        assert_eq!(migrated.provider, AiProvider::Other);
        assert_eq!(migrated.active_base_url(), "http://localhost:11434/v1");
        assert_eq!(migrated.active_model(), "qwen2.5:0.5b");

        let go = r#"{
            "enabled": true,
            "format": "openai_compatible",
            "baseUrl": "https://opencode.ai/inference/go/openai/v1",
            "model": "legacy-go-model"
        }"#;
        let migrated = AiConfig::from_json(go).expect("Go config");
        assert_eq!(migrated.provider, AiProvider::OpenCode);
        assert_eq!(migrated.opencode_lane, OpenCodeLane::Go);
        assert_eq!(migrated.active_model(), "legacy-go-model");
        assert_eq!(migrated.active_base_url(), OPENCODE_GO_BASE_URL);
    }

    #[test]
    fn future_config_schema_is_rejected() {
        let error = AiConfig::from_json(r#"{"schemaVersion":3}"#).unwrap_err();
        assert!(matches!(error, AiError::InvalidConfig(_)));
    }

    #[test]
    fn opencode_lanes_keep_independent_urls_and_models() {
        let mut config = opencode(OpenCodeLane::Zen, "go-model");
        config.opencode_zen_base_url = "https://zen.example/openai/v1/".into();
        config.opencode_go_base_url = "https://go.example/openai/v1/".into();
        config.normalize();
        config.select_opencode_lane(OpenCodeLane::Go);
        assert_eq!(config.active_model(), "go-model");
        assert_eq!(config.active_base_url(), "https://go.example/openai/v1");
        config.select_opencode_lane(OpenCodeLane::Zen);
        assert_eq!(config.active_model(), "zen-model");
        assert_eq!(config.active_base_url(), "https://zen.example/openai/v1");
    }

    #[test]
    fn opencode_urls_and_required_headers_are_lane_specific() {
        let zen = opencode(OpenCodeLane::Zen, "go-model");
        let go = opencode(OpenCodeLane::Go, "go-model");
        assert_eq!(models_url(&zen), OPENCODE_ZEN_MODELS_URL);
        assert_eq!(models_url(&go), OPENCODE_GO_MODELS_URL);

        for (config, expected_url) in [
            (
                &zen,
                "https://opencode.ai/inference/openai/v1/chat/completions",
            ),
            (
                &go,
                "https://opencode.ai/inference/go/openai/v1/chat/completions",
            ),
        ] {
            let prepared =
                prepare(config, "shared-key", &request(AiAction::Rewrite, "hi")).expect("prepared");
            assert_eq!(prepared.url, expected_url);
            assert!(prepared.headers.iter().any(|(name, value)| {
                name == "x-opencode-session" && value == "conversation-123"
            }));
            assert!(prepared
                .headers
                .iter()
                .any(|(name, value)| { name == "User-Agent" && value == OPENCODE_USER_AGENT }));
        }
    }

    #[test]
    fn opencode_session_id_is_stable_across_normalize_and_save() {
        let mut config = AiConfig::default();
        let session = config.opencode_session_id.clone();
        assert!(!session.is_empty());
        config.normalize();
        assert_eq!(config.opencode_session_id, session);
        let saved = serde_json::to_string(&config).unwrap();
        let loaded = AiConfig::from_json(&saved).unwrap();
        assert_eq!(loaded.opencode_session_id, session);
    }

    #[test]
    fn opencode_requires_a_key_and_a_valid_session() {
        let config = opencode(OpenCodeLane::Go, "go-model");
        assert_eq!(
            prepare(&config, "", &request(AiAction::Rewrite, "hi")).unwrap_err(),
            AiError::MissingKey
        );
        assert!(matches!(
            prepare_with_session(
                &config,
                "key",
                &request(AiAction::Rewrite, "hi"),
                "bad\nsession"
            ),
            Err(AiError::InvalidConfig(_))
        ));
    }

    #[test]
    fn config_and_debug_output_never_contain_the_full_key() {
        let key = "sk-abcdefghijklmnop";
        let mut config = opencode(OpenCodeLane::Zen, "go-model");
        config.key_hint = masked_key(key);
        let serialized = serde_json::to_string(&config).expect("config JSON");
        assert!(!serialized.contains(key));
        let prepared = prepare(&config, key, &request(AiAction::Rewrite, "hi")).expect("request");
        let debug = format!("{prepared:?}");
        assert!(!debug.contains(key));
        assert!(debug.contains("[redacted]"));
    }

    #[test]
    fn local_openai_server_needs_no_key() {
        let config = cfg(ApiFormat::OpenAiCompatible, "http://localhost:11434/v1");
        let prepared = prepare(&config, "", &request(AiAction::Rewrite, "hi")).expect("request");
        assert_eq!(prepared.url, "http://localhost:11434/v1/chat/completions");
        assert!(!prepared
            .headers
            .iter()
            .any(|(name, _)| name == "Authorization"));
    }

    #[test]
    fn private_lan_endpoints_allow_http_and_keyless_requests() {
        for base in [
            "http://192.168.38.208:8080/v1",
            "http://10.1.2.3:8081/v1",
            "http://172.16.0.5:8082/v1",
        ] {
            let config = cfg(ApiFormat::OpenAiCompatible, base);
            assert!(endpoint_accepts_keyless(&config), "{base}");
            let prepared = prepare(&config, "", &request(AiAction::Rewrite, "hi"))
                .expect("keyless private LAN request");
            assert_eq!(prepared.url, format!("{base}/chat/completions"));
            assert!(!prepared
                .headers
                .iter()
                .any(|(name, _)| name == "Authorization"));
        }

        let config = cfg(ApiFormat::OpenAiCompatible, "http://192.168.38.208:8080/v1");
        let keyed =
            prepare(&config, "local-key", &request(AiAction::Rewrite, "hi")).expect("keyed");
        assert!(keyed
            .headers
            .iter()
            .any(|(name, value)| name == "Authorization" && value == "Bearer local-key"));

        assert!(!endpoint_accepts_keyless(&cfg(
            ApiFormat::OpenAiCompatible,
            "https://api.example.com/v1"
        )));
        assert!(!endpoint_accepts_keyless(&cfg(
            ApiFormat::Anthropic,
            "http://192.168.38.208:8080/v1"
        )));
    }

    #[test]
    fn streaming_is_opt_in_and_only_for_openai_compatible() {
        let config = cfg(ApiFormat::OpenAiCompatible, "http://localhost:11434/v1");
        let plain = prepare(&config, "", &request(AiAction::Rewrite, "hi")).expect("plain");
        assert_eq!(plain.body["stream"], false);
        let streamed = prepare_streaming_with_session(
            &config,
            "",
            &request(AiAction::Rewrite, "hi"),
            &config.opencode_session_id,
        )
        .expect("streamed");
        assert_eq!(streamed.body["stream"], true);

        let anthropic = cfg(ApiFormat::Anthropic, "https://api.anthropic.com/v1");
        assert!(matches!(
            prepare_streaming_with_session(
                &anthropic,
                "key",
                &request(AiAction::Rewrite, "hi"),
                &anthropic.opencode_session_id
            ),
            Err(AiError::InvalidConfig(_))
        ));
    }

    #[test]
    fn sse_delta_reads_openai_content_and_ignores_empty_pieces() {
        let chunk = r#"{"choices":[{"delta":{"content":" Hello"}}]}"#;
        assert_eq!(sse_delta(chunk).as_deref(), Some(" Hello"));
        let empty = r#"{"choices":[{"delta":{"content":""}}]}"#;
        assert_eq!(sse_delta(empty), None);
        assert_eq!(sse_delta("[DONE]"), None);
    }

    #[test]
    fn remote_plain_http_is_refused() {
        let config = cfg(ApiFormat::OpenAiCompatible, "http://example.com/v1");
        let error = prepare(&config, "key", &request(AiAction::Rewrite, "hi")).unwrap_err();
        assert!(matches!(error, AiError::InvalidConfig(_)));
    }

    #[test]
    fn anthropic_uses_messages_api_and_header_key() {
        let config = cfg(ApiFormat::Anthropic, "https://api.anthropic.com/v1");
        let prepared = prepare(
            &config,
            "sk-ant-key",
            &request(AiAction::TranslateBengali, "Hello"),
        )
        .expect("request");
        assert_eq!(prepared.url, "https://api.anthropic.com/v1/messages");
        assert!(!prepared.url.contains("sk-ant-key"));
        assert_eq!(
            prepared
                .headers
                .iter()
                .find(|(name, _)| name == "x-api-key")
                .map(|(_, value)| value.as_str()),
            Some("sk-ant-key")
        );
        assert!(prepared.body["system"].as_str().unwrap().contains("Lekhok"));
        assert_eq!(prepared.body["messages"][0]["role"], "user");
    }

    #[test]
    fn google_uses_model_path_and_header_key() {
        let config = cfg(
            ApiFormat::Google,
            "https://generativelanguage.googleapis.com/v1beta",
        );
        let prepared =
            prepare(&config, "google-key", &request(AiAction::Grammar, "helo")).expect("request");
        assert_eq!(
            prepared.url,
            "https://generativelanguage.googleapis.com/v1beta/models/test-model:generateContent"
        );
        assert!(!prepared.url.contains("google-key"));
        assert!(prepared
            .headers
            .iter()
            .any(|(name, value)| name == "x-goog-api-key" && value == "google-key"));
        assert!(prepared.body["contents"][0]["parts"][0]["text"]
            .as_str()
            .unwrap()
            .contains("helo"));
    }

    #[test]
    fn parses_all_three_response_shapes() {
        let openai = r#"{"choices":[{"message":{"content":"Rewritten text."}}]}"#;
        assert_eq!(
            parse_response(ApiFormat::OpenAiCompatible, openai).unwrap(),
            "Rewritten text."
        );

        let anthropic =
            r#"{"content":[{"type":"text","text":"এটি বাংলা।"},{"type":"text","text":" আরও।"}]}"#;
        assert_eq!(
            parse_response(ApiFormat::Anthropic, anthropic).unwrap(),
            "এটি বাংলা। আরও।"
        );

        let google = r#"{"candidates":[{"content":{"parts":[{"text":"Fixed text."}]}}]}"#;
        assert_eq!(
            parse_response(ApiFormat::Google, google).unwrap(),
            "Fixed text."
        );
    }

    #[test]
    fn rejects_reasoning_only_and_refusal_with_actionable_errors() {
        let openai_reasoning = r#"{"choices":[{"message":{"content":null,"reasoning_content":"thinking..."},"finish_reason":"length"}]}"#;
        let error = parse_response(ApiFormat::OpenAiCompatible, openai_reasoning).unwrap_err();
        assert!(matches!(
            error,
            AiError::EmptyResponse {
                reason: EmptyReason::TokenLimit,
                ..
            }
        ));
        assert!(error.retryable_empty());

        let openai_refusal = r#"{"choices":[{"message":{"content":null,"refusal":"I can't help."},"finish_reason":"stop"}]}"#;
        let error = parse_response(ApiFormat::OpenAiCompatible, openai_refusal).unwrap_err();
        assert!(matches!(
            error,
            AiError::EmptyResponse {
                reason: EmptyReason::Refusal,
                ..
            }
        ));
        assert!(!error.retryable_empty());

        let anthropic_thinking =
            r#"{"content":[{"type":"thinking","thinking":"..."}],"stop_reason":"max_tokens"}"#;
        let error = parse_response(ApiFormat::Anthropic, anthropic_thinking).unwrap_err();
        assert!(matches!(
            error,
            AiError::EmptyResponse {
                reason: EmptyReason::TokenLimit,
                ..
            }
        ));

        let google_thought = r#"{"candidates":[{"content":{"parts":[{"thought":true,"text":"hidden"}]},"finishReason":"STOP"}]}"#;
        let error = parse_response(ApiFormat::Google, google_thought).unwrap_err();
        assert!(matches!(
            error,
            AiError::EmptyResponse {
                reason: EmptyReason::TokenLimit,
                ..
            }
        ));
    }

    #[test]
    fn parses_openai_content_parts_and_ignores_thinking_parts() {
        let body = r#"{"choices":[{"message":{"content":[{"type":"thinking","text":"hidden"},{"type":"text","text":"Visible "},{"type":"output_text","text":"text."}]}}]}"#;
        assert_eq!(
            parse_response(ApiFormat::OpenAiCompatible, body).unwrap(),
            "Visible text."
        );
    }

    #[test]
    fn sse_delta_reads_string_and_array_content_and_ignores_reasoning() {
        let plain = r#"{"choices":[{"delta":{"content":" Hello"}}]}"#;
        assert_eq!(sse_delta(plain).as_deref(), Some(" Hello"));
        let parts = r#"{"choices":[{"delta":{"content":[{"type":"text","text":"World"}]}}]}"#;
        assert_eq!(sse_delta(parts).as_deref(), Some("World"));
        let reasoning = r#"{"choices":[{"delta":{"content":null,"reasoning_content":"hidden"}}]}"#;
        assert_eq!(sse_delta(reasoning), None);
        let value: Value = serde_json::from_str(reasoning).unwrap();
        assert!(sse_has_reasoning(&value));
    }

    #[test]
    fn rejects_secrets_and_empty_text() {
        assert_eq!(
            prepare(
                &cfg(ApiFormat::OpenAiCompatible, "https://x.test/v1"),
                "k",
                &request(AiAction::Rewrite, "")
            )
            .unwrap_err(),
            AiError::EmptyInput
        );
        assert_eq!(
            prepare(
                &cfg(ApiFormat::OpenAiCompatible, "https://x.test/v1"),
                "k",
                &request(AiAction::Rewrite, "4111 1111 1111 1111")
            )
            .unwrap_err(),
            AiError::SensitiveContent
        );
    }

    #[test]
    fn assist_asks_for_a_corrected_continuation() {
        let config = cfg(ApiFormat::OpenAiCompatible, "http://localhost:11434/v1");
        let prepared = prepare(
            &config,
            "",
            &request(AiAction::Assist, "i went to the markt"),
        )
        .expect("request");
        let content = prepared.body["messages"][1]["content"]
            .as_str()
            .expect("prompt");
        assert!(content.contains("English and Bengali"));
        assert!(content.contains("continue Text naturally"));
        assert!(content.contains("complete corrected and continued Text"));
        assert!(content.contains("i went to the markt"));
        assert_eq!(AiAction::Assist.label(), "Assist typing");
    }

    #[test]
    fn assist_custom_instruction_replaces_the_builtin_one() {
        let config = cfg(ApiFormat::OpenAiCompatible, "http://localhost:11434/v1");
        let request = AiActionRequest {
            action: AiAction::Assist,
            text: "teh report is".into(),
            context: None,
            instruction: Some("Fix errors, then add at most five words.".into()),
        };
        let prepared = prepare(&config, "", &request).expect("request");
        let content = prepared.body["messages"][1]["content"]
            .as_str()
            .expect("prompt");
        assert!(content.contains("Fix errors, then add at most five words."));
        assert!(!content.contains("complete corrected and continued Text"));
        assert!(content.contains("Text to correct and continue"));
    }

    #[test]
    fn split_assist_returns_span_edits_and_continuation() {
        let split = split_assist(
            "i went to the markt ",
            "I went to the market. We can meet tomorrow.",
        )
        .expect("split");
        assert_eq!(split.corrected_base, "I went to the market. ");
        assert_eq!(split.edits.len(), 2);
        assert_eq!(split.edits[0].original, "i");
        assert_eq!(split.edits[0].replacement, "I");
        assert_eq!(split.edits[1].original, "markt");
        assert_eq!(split.edits[1].replacement, "market.");
        assert_eq!(split.continuation, "We can meet tomorrow.");

        let plain = split_assist("I will send", "I will send the file tomorrow.").expect("split");
        assert!(plain.edits.is_empty());
        assert_eq!(plain.corrected_base, "I will send");
        assert_eq!(plain.continuation, "the file tomorrow.");
    }

    #[test]
    fn split_assist_accepts_bengali_typo_and_continuation() {
        let split = split_assist("আমি ভালু আছি", "আমি ভালো আছি। আমরা কাল যাব।").expect("split");
        assert_eq!(split.corrected_base, "আমি ভালো আছি।");
        assert_eq!(split.edits.len(), 2);
        assert_eq!(split.edits[0].replacement, "ভালো");
        assert_eq!(split.continuation, "আমরা কাল যাব।");
    }

    #[test]
    fn split_assist_rejects_rewrites_script_switches_and_no_ops() {
        // Too many changed tokens: a rewrite, not a correction.
        assert!(
            split_assist("i went to the markt", "I visited the store today morning.").is_none()
        );
        // A token count change is never offered as a span correction.
        assert!(split_assist("dont stop", "do not stop now.").is_none());
        // Script switches need the phonetic path, not an AI rewrite.
        assert!(split_assist("ami bhalo achhi", "আমি ভালো আছি।").is_none());
        // No change at all.
        assert!(split_assist("hello world", "hello world").is_none());
        assert!(split_assist("hello", "   ").is_none());
        // An overstated answer is rejected by the length cap.
        assert!(split_assist("hello", &"word ".repeat(200)).is_none());
    }

    #[test]
    fn spell_correct_asks_for_spelling_only_and_stays_language_neutral() {
        let config = cfg(ApiFormat::OpenAiCompatible, "http://localhost:11434/v1");
        let prepared = prepare(
            &config,
            "",
            &request(AiAction::SpellCorrect, "Je recois teh lettre"),
        )
        .expect("request");
        let content = prepared.body["messages"][1]["content"]
            .as_str()
            .expect("prompt");
        assert!(content.contains("Correct only misspelled words"));
        assert!(content.contains("Do not translate, rewrite"));
        assert!(content.contains("Return only the corrected text"));
        let system = prepared.body["messages"][0]["content"]
            .as_str()
            .expect("system prompt");
        assert!(system.contains("Support the input language or languages"));
        assert_eq!(AiAction::SpellCorrect.label(), "Correct spelling");
    }

    #[test]
    fn continue_asks_only_for_the_next_words() {
        let config = cfg(ApiFormat::OpenAiCompatible, "http://localhost:11434/v1");
        let request = AiActionRequest {
            action: AiAction::Continue,
            text: "The report is".into(),
            context: None,
            instruction: None,
        };
        let prepared = prepare(&config, "", &request).expect("request");
        let content = prepared.body["messages"][1]["content"]
            .as_str()
            .expect("prompt");
        assert!(content.contains("next few words"));
        assert!(content.contains("Do not repeat, correct, rewrite"));
        assert!(content.contains("Text to continue"));
        assert!(!content.contains("correct and continue"));
        assert_eq!(AiAction::Continue.label(), "Continue");
    }

    #[test]
    fn assist_receives_read_only_field_context() {
        let config = cfg(ApiFormat::OpenAiCompatible, "http://localhost:11434/v1");
        let request = AiActionRequest {
            action: AiAction::Assist,
            text: "I will send the ".into(),
            context: Some("Earlier paragraph about the quarterly launch. ".repeat(4)),
            instruction: None,
        };
        let prepared = prepare(&config, "", &request).expect("request");
        let content = prepared.body["messages"][1]["content"]
            .as_str()
            .expect("prompt");
        assert!(content.contains("read-only; do not repeat"));
        assert!(content.contains("quarterly launch"));
        assert!(content.contains("Text to correct and continue"));
    }

    #[test]
    fn secrets_in_context_are_never_sent() {
        let config = cfg(ApiFormat::OpenAiCompatible, "http://localhost:11434/v1");
        let request = AiActionRequest {
            action: AiAction::Assist,
            text: "I will send the ".into(),
            context: Some("4111 1111 1111 1111".into()),
            instruction: None,
        };
        assert_eq!(
            prepare(&config, "", &request).unwrap_err(),
            AiError::SensitiveContent
        );
    }

    #[test]
    fn custom_action_requires_instruction() {
        let request = AiActionRequest {
            action: AiAction::Custom,
            text: "hello".into(),
            context: None,
            instruction: Some("  ".into()),
        };
        assert!(matches!(
            prepare(
                &cfg(ApiFormat::OpenAiCompatible, "https://x.test/v1"),
                "k",
                &request
            )
            .unwrap_err(),
            AiError::InvalidConfig(_)
        ));
    }

    #[test]
    fn budget_rolls_over_and_blocks() {
        let mut config = AiConfig {
            monthly_request_limit: 2,
            ..AiConfig::default()
        };
        assert_eq!(config.begin_request(1_000).unwrap(), 1);
        assert_eq!(config.begin_request(1_100).unwrap(), 2);
        assert_eq!(
            config.begin_request(1_200).unwrap_err(),
            AiError::BudgetExceeded
        );
        assert_eq!(config.begin_request(1_000 + BUDGET_PERIOD_SECS).unwrap(), 1);
    }

    #[test]
    fn masked_key_never_leaks_the_key() {
        let key = "sk-abcdefghijklmnop";
        let mask = masked_key(key);
        assert!(!mask.contains(key));
        assert!(mask.starts_with("sk-a"));
        assert!(mask.ends_with("mnop"));
        assert_eq!(masked_key("short"), "••••");
    }

    #[test]
    fn reads_model_lists_from_both_shapes() {
        let openai = r#"{"object":"list","data":[{"id":"llama3.2"},{"id":"qwen2.5"}]}"#;
        let parsed = parse_models(openai).unwrap();
        assert_eq!(
            parsed
                .iter()
                .map(|model| model.id.as_str())
                .collect::<Vec<_>>(),
            vec!["llama3.2", "qwen2.5"]
        );
        assert!(parsed.iter().all(|model| model.free.is_none()));

        let ollama = r#"{"models":[{"name":"mistral:latest"}]}"#;
        let parsed = parse_models(ollama).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].id, "mistral:latest");

        assert!(parse_models("{}").is_err());
        assert!(parse_models("not json").is_err());
    }

    #[test]
    fn groups_models_by_advertised_price() {
        let opencode = r#"{"object":"list","data":[
            {"id":"paid-model","name":"Paid Model","cost":{"text":{"input":{"price":3},"output":{"price":15}}}},
            {"id":"big-pickle","name":"Big Pickle","cost":{"text":{"input":{"price":0},"output":{"price":0}}}},
            {"id":"deepseek-v4.1-flash-free","name":"DeepSeek Free"}
        ]}"#;
        let parsed = parse_models(opencode).unwrap();
        assert_eq!(parsed[0].id, "big-pickle");
        assert_eq!(parsed[0].free, Some(true));
        assert_eq!(parsed[1].id, "deepseek-v4.1-flash-free");
        assert_eq!(parsed[1].free, Some(true));
        assert_eq!(parsed[2].id, "paid-model");
        assert_eq!(parsed[2].free, Some(false));

        let openrouter = r#"{"data":[
            {"id":"openai/gpt-4o","pricing":{"prompt":"0.0000025","completion":"0.00001"}},
            {"id":"meta/llama:free","pricing":{"prompt":"0","completion":"0"}}
        ]}"#;
        let parsed = parse_models(openrouter).unwrap();
        assert_eq!(parsed[0].id, "meta/llama:free");
        assert_eq!(parsed[0].free, Some(true));
        assert_eq!(parsed[1].free, Some(false));
    }

    #[test]
    fn reads_display_names_and_recognizes_local_hosts() {
        let parsed = parse_models(r#"{"data":[{"id":"llama3.2","name":"Llama 3.2"}]}"#).unwrap();
        assert_eq!(parsed[0].name, "Llama 3.2");
        assert!(parsed[0].free.is_none());
        assert!(is_local_or_private_base("http://localhost:11434/v1"));
        assert!(is_local_or_private_base("http://127.0.0.1:1234/v1"));
        assert!(is_local_or_private_base("http://192.168.38.208:8080/v1"));
        assert!(!is_local_or_private_base("https://opencode.ai/zen/v1"));
        assert!(!is_local_or_private_base("http://example.com/v1"));
    }

    #[test]
    fn base_url_http_policy_allows_only_loopback_and_private_lan() {
        for base in [
            "http://localhost:11434/v1",
            "http://127.0.0.1:1234/v1",
            "http://127.5.6.7:1234/v1",
            "http://[::1]:8080/v1",
            "http://10.1.2.3:8081/v1",
            "http://172.16.0.5:8082/v1",
            "http://172.31.255.254:8082/v1",
            "http://192.168.38.208:8080/v1",
            "https://api.example.com/v1",
        ] {
            assert!(validate_base_url(base).is_ok(), "expected accepted: {base}");
        }
        for base in [
            "http://8.8.8.8/v1",
            "http://example.com/v1",
            "http://172.15.0.1/v1",
            "http://172.32.0.1/v1",
            "http://192.169.0.1/v1",
            "http://192.168.38.208.evil.test/v1",
            "http://user@192.168.38.208:8080/v1",
        ] {
            assert!(
                validate_base_url(base).is_err(),
                "expected rejected: {base}"
            );
        }
    }

    #[test]
    #[ignore = "hits the public OpenCode Zen models endpoint"]
    fn discovers_real_opencode_model_groups() {
        let config = AiConfig {
            format: ApiFormat::OpenAiCompatible,
            base_url: OPENCODE_ZEN_BASE_URL.to_string(),
            ..AiConfig::default()
        };
        let models = list_models(&config, "").expect("public model list");
        assert!(models.iter().any(|model| model.free == Some(true)));
        assert!(models.iter().any(|model| model.free == Some(false)));
        // Free models are listed before paid ones.
        let first_paid = models
            .iter()
            .position(|model| model.free == Some(false))
            .unwrap();
        assert!(models[..first_paid]
            .iter()
            .all(|model| model.free != Some(false)));
    }

    #[test]
    #[ignore = "hits the public OpenCode Go models endpoint"]
    fn discovers_real_opencode_go_models() {
        let mut config = AiConfig::default();
        config.select_opencode_lane(OpenCodeLane::Go);
        let models = list_models(&config, "").expect("public Go model list");
        assert!(!models.is_empty());
        assert!(models.iter().all(|model| !model.id.trim().is_empty()));
    }

    #[test]
    fn model_discovery_is_openai_compatible_only() {
        let config = cfg(ApiFormat::Anthropic, "https://api.anthropic.com/v1");
        assert!(matches!(
            list_models(&config, "key").unwrap_err(),
            AiError::InvalidConfig(_)
        ));
    }

    #[test]
    fn parses_google_models_into_free_paid_and_unknown_groups() {
        let body = r#"{
          "models": [
            {"name":"models/gemini-2.5-pro","displayName":"Gemini 2.5 Pro","supportedGenerationMethods":["generateContent"]},
            {"name":"models/gemini-2.5-flash","displayName":"Gemini 2.5 Flash","supportedGenerationMethods":["generateContent"]},
            {"name":"models/gemini-3-flash-preview","displayName":"Gemini 3 Flash","supportedGenerationMethods":["generateContent"]},
            {"name":"models/text-embedding-004","displayName":"Embedding","supportedGenerationMethods":["embedContent"]},
            {"name":"models/gemini-future","displayName":"Future","supportedGenerationMethods":["generateContent"]}
          ]
        }"#;
        let models = parse_google_models(body).unwrap();
        assert_eq!(models.len(), 4);
        assert!(models.iter().all(|m| !m.id.starts_with("models/")));
        let flash = models.iter().find(|m| m.id == "gemini-2.5-flash").unwrap();
        assert_eq!(flash.free, Some(true));
        let pro = models.iter().find(|m| m.id == "gemini-2.5-pro").unwrap();
        assert_eq!(pro.free, Some(false));
        let future = models.iter().find(|m| m.id == "gemini-future").unwrap();
        assert_eq!(future.free, None);
        // Free models sort before unknown and paid models.
        assert_eq!(models[0].free, Some(true));
        assert_eq!(models.last().unwrap().free, Some(false));
        let config = cfg(
            ApiFormat::Google,
            "https://generativelanguage.googleapis.com/v1beta",
        );
        assert_eq!(
            models_url(&config),
            "https://generativelanguage.googleapis.com/v1beta/models"
        );
    }

    #[test]
    fn google_model_tier_catalog_is_conservative() {
        assert_eq!(google_model_tier("gemini-2.5-flash"), Some(true));
        assert_eq!(google_model_tier("gemini-2.5-flash-lite"), Some(true));
        assert_eq!(google_model_tier("gemini-2.5-pro"), Some(false));
        assert_eq!(google_model_tier("gemini-3-pro-preview"), Some(false));
        assert_eq!(google_model_tier("gemini-future"), None);
        assert_eq!(google_model_tier("text-embedding-004"), None);
        assert_eq!(google_model_tier("imagen-4.0"), None);
    }

    #[test]
    fn execute_retries_transient_http_and_does_not_retry_auth_errors() {
        use std::io::Write;
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let calls = std::sync::Arc::new(AtomicUsize::new(0));
        let calls_for_server = calls.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(2) {
                let mut stream = stream.unwrap();
                read_http_request(&mut stream);
                let attempt = calls_for_server.fetch_add(1, AtomicOrdering::SeqCst);
                let (status, body) = if attempt == 0 {
                    ("500 Internal Server Error", "{}")
                } else {
                    (
                        "200 OK",
                        "{\"choices\":[{\"message\":{\"content\":\"ok\"}}]}",
                    )
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        let config = AiConfig {
            enabled: true,
            provider: AiProvider::Other,
            format: ApiFormat::OpenAiCompatible,
            base_url: format!("http://127.0.0.1:{port}/v1"),
            model: "test-model".into(),
            timeout_secs: 5,
            ..AiConfig::default()
        };
        let result = execute(&config, "test-key", &request(AiAction::Rewrite, "hi")).unwrap();
        assert_eq!(result.text, "ok");
        assert_eq!(calls.load(AtomicOrdering::SeqCst), 2);

        let auth_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let auth_port = auth_listener.local_addr().unwrap().port();
        let auth_calls = std::sync::Arc::new(AtomicUsize::new(0));
        let auth_calls_for_server = auth_calls.clone();
        std::thread::spawn(move || {
            for stream in auth_listener.incoming().take(3) {
                let mut stream = stream.unwrap();
                read_http_request(&mut stream);
                auth_calls_for_server.fetch_add(1, AtomicOrdering::SeqCst);
                let body = "{\"error\":{\"message\":\"bad key\"}}";
                let response = format!(
                    "HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        let auth_config = AiConfig {
            base_url: format!("http://127.0.0.1:{auth_port}/v1"),
            ..config
        };
        let error =
            execute(&auth_config, "test-key", &request(AiAction::Rewrite, "hi")).unwrap_err();
        assert!(error.is_auth(), "expected auth error, got {error}");
        assert!(!error.is_reportable_issue());
        assert_eq!(auth_calls.load(AtomicOrdering::SeqCst), 1);
    }

    #[test]
    fn invalid_api_key_400_is_auth_not_reportable_and_redacts_key() {
        use std::io::Write;
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let key = "AIza-test-secret-key-0123456789";
        let key_for_server = key.to_string();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            read_http_request(&mut stream);
            let body = format!(
                r#"{{"error":{{"code":400,"message":"API key not valid ({key_for_server}). Please pass a valid API key.","status":"INVALID_ARGUMENT"}}}}"#
            );
            let response = format!(
                "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
        });
        let config = AiConfig {
            enabled: true,
            provider: AiProvider::Other,
            format: ApiFormat::Google,
            base_url: format!("http://127.0.0.1:{port}/v1beta"),
            model: "gemini-2.5-flash".into(),
            timeout_secs: 5,
            ..AiConfig::default()
        };
        let error = execute(&config, key, &request(AiAction::Grammar, "helo")).unwrap_err();
        assert!(error.is_auth(), "expected auth error, got {error}");
        assert!(!error.is_reportable_issue());
        let text = error.to_string();
        assert!(!text.contains(key), "error leaked key: {text}");
        assert!(text.contains("[redacted]"), "key was not redacted: {text}");
    }

    #[test]
    fn google_max_tokens_thinking_response_is_expected_token_limit() {
        let body = r#"{"candidates":[{"content":{"parts":[{"thought":true,"text":"reasoning"}]},"finishReason":"MAX_TOKENS"}]}"#;
        let error = parse_response(ApiFormat::Google, body).unwrap_err();
        assert!(matches!(
            error,
            AiError::EmptyResponse {
                reason: EmptyReason::TokenLimit,
                ..
            }
        ));
        assert!(!error.is_reportable_issue());
    }

    #[test]
    fn google_model_discovery_uses_header_key_filters_and_normalizes() {
        use std::io::Write;
        use std::net::TcpListener;
        use std::sync::{Arc, Mutex};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(String::new()));
        let seen_for_server = seen.clone();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_http_request(&mut stream);
            *seen_for_server.lock().unwrap() = request;
            let body = r#"{"models":[
                {"name":"models/gemini-2.5-pro","displayName":"Gemini 2.5 Pro","supportedGenerationMethods":["generateContent"]},
                {"name":"models/gemini-2.5-flash","displayName":"Gemini 2.5 Flash","supportedGenerationMethods":["generateContent"]},
                {"name":"models/gemini-new","displayName":"Gemini New","supportedGenerationMethods":["generateContent"]},
                {"name":"models/embedding-001","displayName":"Embedding","supportedGenerationMethods":["embedContent"]}
            ]}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
        });
        let config = AiConfig {
            enabled: true,
            provider: AiProvider::Other,
            format: ApiFormat::Google,
            base_url: format!("http://127.0.0.1:{port}/v1beta"),
            model: "gemini-2.5-flash".into(),
            ..AiConfig::default()
        };
        let models = list_models_with_session(&config, "google-test-key", "").unwrap();
        let request = seen.lock().unwrap().clone();
        assert!(
            request.starts_with("GET /v1beta/models HTTP/1.1\r\n"),
            "{request}"
        );
        assert!(request
            .to_ascii_lowercase()
            .contains("x-goog-api-key: google-test-key"));
        assert!(!request.contains("?key="));
        assert!(!request
            .lines()
            .next()
            .unwrap_or("")
            .contains("google-test-key"));
        assert_eq!(models.len(), 3);
        assert!(models.iter().all(|model| !model.id.starts_with("models/")));
        assert_eq!(models[0].id, "gemini-2.5-flash");
        assert_eq!(models[0].name, "Gemini 2.5 Flash");
        assert_eq!(models[0].free, Some(true));
        assert_eq!(models[1].id, "gemini-new");
        assert_eq!(models[1].free, None);
        assert_eq!(models.last().unwrap().id, "gemini-2.5-pro");
        assert_eq!(models.last().unwrap().free, Some(false));
        assert!(matches!(
            list_models_with_session(&config, "", "").unwrap_err(),
            AiError::MissingKey
        ));
    }

    #[test]
    fn request_errors_are_not_retried() {
        use std::io::Write;
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let calls = std::sync::Arc::new(AtomicUsize::new(0));
        let calls_for_server = calls.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(2) {
                let mut stream = stream.unwrap();
                read_http_request(&mut stream);
                calls_for_server.fetch_add(1, AtomicOrdering::SeqCst);
                let body = r#"{"error":{"message":"bad request"}}"#;
                let response = format!(
                    "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        let config = AiConfig {
            enabled: true,
            provider: AiProvider::Other,
            format: ApiFormat::OpenAiCompatible,
            base_url: format!("http://127.0.0.1:{port}/v1"),
            model: "test-model".into(),
            ..AiConfig::default()
        };
        let error = execute(&config, "test-key", &request(AiAction::Rewrite, "hi")).unwrap_err();
        assert!(error.is_request(), "expected request error, got {error}");
        assert_eq!(calls.load(AtomicOrdering::SeqCst), 1);
    }

    #[test]
    fn quota_429_is_not_retried_and_is_classified_expected() {
        use std::io::Write;
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let calls = std::sync::Arc::new(AtomicUsize::new(0));
        let calls_for_server = calls.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(1) {
                let mut stream = stream.unwrap();
                read_http_request(&mut stream);
                calls_for_server.fetch_add(1, AtomicOrdering::SeqCst);
                let body =
                    r#"{"error":{"message":"You exceeded your current quota, check billing"}}"#;
                let response = format!(
                    "HTTP/1.1 429 Too Many Requests\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        let config = AiConfig {
            enabled: true,
            provider: AiProvider::Other,
            format: ApiFormat::OpenAiCompatible,
            base_url: format!("http://127.0.0.1:{port}/v1"),
            model: "test-model".into(),
            ..AiConfig::default()
        };
        let error = execute(&config, "test-key", &request(AiAction::Rewrite, "hi")).unwrap_err();
        assert!(error.is_quota(), "expected quota error, got {error}");
        assert!(!error.is_auth());
        assert!(!error.is_reportable_issue());
        assert_eq!(calls.load(AtomicOrdering::SeqCst), 1);
    }

    #[test]
    fn plain_429_rate_limit_is_retried_once() {
        use std::io::Write;
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let calls = std::sync::Arc::new(AtomicUsize::new(0));
        let calls_for_server = calls.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(2) {
                let mut stream = stream.unwrap();
                read_http_request(&mut stream);
                let attempt = calls_for_server.fetch_add(1, AtomicOrdering::SeqCst);
                let (status, body) = if attempt == 0 {
                    (
                        "429 Too Many Requests",
                        r#"{"error":{"message":"rate limit exceeded, retry soon"}}"#,
                    )
                } else {
                    ("200 OK", r#"{"choices":[{"message":{"content":"ok"}}]}"#)
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nRetry-After: 1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        let config = AiConfig {
            enabled: true,
            provider: AiProvider::Other,
            format: ApiFormat::OpenAiCompatible,
            base_url: format!("http://127.0.0.1:{port}/v1"),
            model: "test-model".into(),
            ..AiConfig::default()
        };
        let result = execute(&config, "test-key", &request(AiAction::Rewrite, "hi")).unwrap();
        assert_eq!(result.text, "ok");
        assert_eq!(calls.load(AtomicOrdering::SeqCst), 2);
    }

    #[test]
    fn ghost_does_not_retry_token_limit_with_a_larger_budget() {
        use std::io::Write;
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let calls = std::sync::Arc::new(AtomicUsize::new(0));
        let calls_for_server = calls.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(1) {
                let mut stream = stream.unwrap();
                read_http_request(&mut stream);
                calls_for_server.fetch_add(1, AtomicOrdering::SeqCst);
                let body = r#"{"choices":[{"message":{"content":null,"reasoning_content":"thinking"},"finish_reason":"length"}]}"#;
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        let config = AiConfig {
            enabled: true,
            provider: AiProvider::Other,
            format: ApiFormat::OpenAiCompatible,
            base_url: format!("http://127.0.0.1:{port}/v1"),
            model: "reasoning-model".into(),
            max_tokens: 96,
            ..AiConfig::default()
        };
        let error =
            execute_ghost(&config, "test-key", &request(AiAction::Continue, "hi")).unwrap_err();
        assert!(matches!(
            error,
            AiError::EmptyResponse {
                reason: EmptyReason::TokenLimit,
                ..
            }
        ));
        assert_eq!(calls.load(AtomicOrdering::SeqCst), 1);
    }

    #[test]
    fn google_thinking_is_disabled_only_for_supported_flash_families() {
        let mut config = cfg(
            ApiFormat::Google,
            "https://generativelanguage.googleapis.com/v1beta",
        );
        config.model = "gemini-2.5-flash".into();
        let flash = prepare(&config, "key", &request(AiAction::Grammar, "helo")).unwrap();
        assert_eq!(
            flash.body["generationConfig"]["thinkingConfig"]["thinkingBudget"],
            serde_json::json!(0)
        );
        config.model = "gemini-2.5-pro".into();
        let pro = prepare(&config, "key", &request(AiAction::Grammar, "helo")).unwrap();
        assert!(pro.body["generationConfig"].get("thinkingConfig").is_none());
        assert!(google_thinking_can_disable("gemini-2.5-flash-lite"));
        assert!(!google_thinking_can_disable("gemini-2.5-pro"));
    }

    #[test]
    fn retry_delay_bounds_backoff_and_honors_retry_after() {
        assert_eq!(retry_delay(0, Some(2)), Duration::from_secs(2));
        assert_eq!(retry_delay(0, Some(60)), Duration::from_secs(5));
        assert_eq!(retry_delay(0, Some(0)), Duration::from_secs(1));
        let first = retry_delay(0, None);
        let second = retry_delay(1, None);
        let capped = retry_delay(9, None);
        assert!(first < second);
        assert!(capped <= Duration::from_millis(1_600));
    }

    /// Read the complete HTTP request (headers plus Content-Length body) before
    /// a mock server replies, so Windows never resets a half-read POST socket.
    fn read_http_request(stream: &mut std::net::TcpStream) -> String {
        use std::io::Read;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
        let mut data = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let read = stream.read(&mut buf).unwrap_or(0);
            if read == 0 {
                break;
            }
            data.extend_from_slice(&buf[..read]);
            let text = String::from_utf8_lossy(&data);
            if let Some(idx) = text.find("\r\n\r\n") {
                let head = &text[..idx];
                let len = head
                    .lines()
                    .find_map(|line| {
                        let (key, value) = line.split_once(':')?;
                        key.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().ok())
                            .flatten()
                    })
                    .unwrap_or(0);
                if data.len() >= idx + 4 + len {
                    break;
                }
            }
        }
        String::from_utf8_lossy(&data).into_owned()
    }
}
