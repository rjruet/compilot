//! Layer C: optional, explicit BYOK writing actions.
//!
//! Nothing in this module runs on the keystroke path. The user picks an
//! endpoint and model, stores an API key in the shell's credential store, and
//! triggers an action such as rewrite or expand. That matches the plan:
//! OpenCode and other cloud models are an action, never the autocomplete.
//!
//! Supported wire formats:
//! - `openai_compatible`: OpenCode Zen, OpenRouter, OpenAI, Groq, Together,
//!   DeepSeek, Ollama, LM Studio — any `/chat/completions` server.
//! - `anthropic`: the Messages API.
//! - `google`: the Gemini `generateContent` API.
//!
//! The key is passed in at call time, never stored in [`AiConfig`], never
//! serialized, never logged, and never placed in a URL. Shells are responsible
//! for keeping it (Windows Credential Manager today, Android Keystore later).

use std::fmt;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::privacy::PrivacyPolicy;

pub const MAX_INPUT_CHARS: usize = 8_000;
pub const MAX_RESPONSE_CHARS: usize = 20_000;
/// The request budget rolls over after 30 days.
pub const BUDGET_PERIOD_SECS: u64 = 30 * 24 * 60 * 60;

const SYSTEM_PROMPT: &str = "You are Lekhok, a writing assistant inside a keyboard. \
Follow the instruction exactly. Return only the requested text: no preamble, no \
explanation, no quotation marks and no markdown fences. Keep the language of the \
original unless the instruction asks for a translation. Support English and Bengali, \
including mixed-language text, without translating one into the other.";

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
    TranslateEnglish,
    TranslateBengali,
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
            AiAction::TranslateEnglish => "Translate to English",
            AiAction::TranslateBengali => "Translate to Bengali",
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

/// User-facing BYOK configuration. Contains no secret material: only a masked
/// hint for display. `key_present` is filled in by the shell.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AiConfig {
    pub enabled: bool,
    pub format: ApiFormat,
    pub base_url: String,
    pub model: String,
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

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            format: ApiFormat::OpenAiCompatible,
            base_url: "https://opencode.ai/zen/v1".to_string(),
            model: String::new(),
            max_tokens: 400,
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
    /// Trim and clamp values from the UI before they are persisted.
    pub fn normalize(&mut self) {
        self.base_url = self.base_url.trim().trim_end_matches('/').to_string();
        self.model = self.model.trim().to_string();
        self.max_tokens = self.max_tokens.clamp(32, 4_096);
        self.temperature = self.temperature.clamp(0.0, 2.0);
        self.timeout_secs = self.timeout_secs.clamp(5, 120);
        if self.monthly_request_limit > 10_000 {
            self.monthly_request_limit = 10_000;
        }
        self.key_hint.retain(|c| c != '\n' && c != '\r');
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
/// be unit-tested without a network.
#[derive(Debug, Clone)]
pub struct PreparedRequest {
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Value,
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
    Upstream(String),
    Parse(String),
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
            AiError::Http(message) => write!(f, "Could not reach the endpoint: {}", message),
            AiError::Upstream(message) => write!(f, "The endpoint returned an error: {}", message),
            AiError::Parse(message) => write!(f, "Could not read the response: {}", message),
        }
    }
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
    if config.model.trim().is_empty() {
        return Err(AiError::MissingModel);
    }
    validate_base_url(config)
}

/// Base-URL rules only. Model discovery runs before a model is known, so it
/// must not require one.
fn validate_base_url(config: &AiConfig) -> Result<(), AiError> {
    let base = config.base_url.trim();
    if base.is_empty() {
        return Err(AiError::InvalidConfig(
            "Enter a base URL, for example https://opencode.ai/zen/v1".to_string(),
        ));
    }
    let lower = base.to_ascii_lowercase();
    let is_http = lower.starts_with("http://");
    let is_https = lower.starts_with("https://");
    if !is_http && !is_https {
        return Err(AiError::InvalidConfig(
            "The base URL must start with https:// (or http:// for a local server).".to_string(),
        ));
    }
    if is_http && !is_local_base(base) {
        return Err(AiError::InvalidConfig(
            "Plain http:// is only allowed for a local server. Use https:// for a remote endpoint."
                .to_string(),
        ));
    }
    Ok(())
}

fn is_local_base(base: &str) -> bool {
    let lower = base.trim().to_ascii_lowercase();
    let host = lower
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .split(['/', ':', '?'])
        .next()
        .unwrap_or("");
    matches!(host, "localhost" | "127.0.0.1" | "[::1]" | "::1")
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
            let mut text = "Treat Context as read-only reference and do not repeat it. \
Detect and support English and Bengali independently, including mixed-language writing. \
Fix spelling, grammar and punctuation in Text, preserving names and naturally mixed words. \
Then continue Text naturally with at most one short sentence in the language of its final segment. \
Keep the writer's meaning and tone. If Text already reads well, only add the continuation. \
Return the complete corrected and continued Text with no commentary, labels or quotation marks."
                .to_string();
            if let Some(custom) = custom.map(str::trim).filter(|value| !value.is_empty()) {
                text.push(' ');
                text.push_str(custom);
            }
            return Ok(text);
        }
        AiAction::TranslateEnglish => "Translate the text into natural English.",
        AiAction::TranslateBengali => "Translate the text into natural Bengali (বাংলা).",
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
    if key.is_empty() && config.format != ApiFormat::OpenAiCompatible {
        return Err(AiError::MissingKey);
    }

    let instruction = instruction_for(request.action, request.instruction.as_deref())?;
    let prompt = prompt_text(&instruction, context, text);
    let model = config.model.trim();

    match config.format {
        ApiFormat::OpenAiCompatible => {
            let mut headers = vec![("Content-Type".to_string(), "application/json".to_string())];
            if !key.is_empty() {
                headers.push(("Authorization".to_string(), format!("Bearer {}", key)));
            }
            if config.base_url.contains("openrouter.ai") {
                headers.push(("HTTP-Referer".to_string(), "https://lekhok.app".to_string()));
                headers.push(("X-Title".to_string(), "Lekhok".to_string()));
            }
            Ok(PreparedRequest {
                url: join_url(&config.base_url, "chat/completions"),
                headers,
                body: json!({
                    "model": model,
                    "messages": [
                        { "role": "system", "content": SYSTEM_PROMPT },
                        { "role": "user", "content": prompt }
                    ],
                    "max_tokens": config.max_tokens,
                    "temperature": config.temperature
                }),
            })
        }
        ApiFormat::Anthropic => {
            if key.is_empty() {
                return Err(AiError::MissingKey);
            }
            Ok(PreparedRequest {
                url: join_url(&config.base_url, "messages"),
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
            Ok(PreparedRequest {
                url: join_url(
                    &config.base_url,
                    &format!("models/{}:generateContent", model),
                ),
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
                    "generationConfig": {
                        "maxOutputTokens": config.max_tokens,
                        "temperature": config.temperature
                    }
                }),
            })
        }
    }
}

fn prompt_text(instruction: &str, context: Option<&str>, text: &str) -> String {
    match context {
        Some(context) => format!(
            "{instruction}\n\nContext (read-only; do not repeat or rewrite):\n{context}\n\nText to correct and continue:\n{text}"
        ),
        None => format!("{instruction}\n\nText:\n{text}"),
    }
}

fn text_from_parts(value: &Value) -> Option<String> {
    let parts = value.as_array()?;
    let mut out = String::new();
    for part in parts {
        if let Some(text) = part.get("text").and_then(Value::as_str) {
            out.push_str(text);
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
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

/// Extract the assistant text from any of the three response shapes.
pub fn parse_response(format: ApiFormat, body: &str) -> Result<String, AiError> {
    let value: Value =
        serde_json::from_str(body).map_err(|_| AiError::Parse("response was not JSON".into()))?;

    let text = match format {
        ApiFormat::OpenAiCompatible => {
            let choice = value
                .get("choices")
                .and_then(|c| c.get(0))
                .ok_or_else(|| AiError::Parse("no choices in response".into()))?;
            if let Some(content) = choice.get("message").and_then(|m| m.get("content")) {
                if let Some(s) = content.as_str() {
                    s.to_string()
                } else {
                    text_from_parts(content)
                        .ok_or_else(|| AiError::Parse("empty assistant message".into()))?
                }
            } else if let Some(s) = choice.get("text").and_then(Value::as_str) {
                s.to_string()
            } else {
                return Err(AiError::Parse("empty assistant message".into()));
            }
        }
        ApiFormat::Anthropic => {
            let content = value
                .get("content")
                .ok_or_else(|| AiError::Parse("no content in response".into()))?;
            text_from_parts(content)
                .ok_or_else(|| AiError::Parse("empty assistant message".into()))?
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
            text_from_parts(parts).ok_or_else(|| AiError::Parse("empty candidate".into()))?
        }
    };

    let text = tidy(&text);
    if text.is_empty() {
        return Err(AiError::Parse("the model returned no text".into()));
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

/// Read the models an OpenAI-compatible endpoint advertises. This is what
/// makes local servers (Ollama, LM Studio, llama.cpp) and hosted gateways easy
/// to configure: pick from the list instead of typing an id from memory.
pub fn list_models(config: &AiConfig, key: &str) -> Result<Vec<ModelInfo>, AiError> {
    if config.format != ApiFormat::OpenAiCompatible {
        return Err(AiError::InvalidConfig(
            "Model discovery works with OpenAI-compatible endpoints; type the model id for this provider."
                .to_string(),
        ));
    }
    validate_base_url(config)?;

    let url = join_url(&config.base_url, "models");
    let agent: ureq::Agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(15))
        .build();
    let mut call = agent.get(&url);
    let key = key.trim();
    if !key.is_empty() {
        call = call.set("Authorization", &format!("Bearer {}", key));
    }
    let body = match call.call() {
        Ok(response) => response
            .into_string()
            .map_err(|error| AiError::Http(sanitize(&error.to_string(), key)))?,
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            return Err(AiError::Upstream(sanitize(
                &format!("HTTP {}: {}", code, body.trim()),
                key,
            )));
        }
        Err(ureq::Error::Transport(error)) => {
            return Err(AiError::Http(sanitize(&error.to_string(), key)));
        }
    };
    let mut models = parse_models(&body)?;
    if is_local_base(&config.base_url) {
        for model in &mut models {
            model.free = Some(true);
        }
    }
    Ok(models)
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
    if !config.enabled {
        return Err(AiError::Disabled);
    }
    let prepared = prepare(config, key, request)?;
    let started = Instant::now();

    let agent: ureq::Agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(config.timeout_secs.clamp(5, 120)))
        .build();
    let mut call = agent.post(&prepared.url);
    for (name, value) in &prepared.headers {
        call = call.set(name, value);
    }

    let body = match call.send_json(prepared.body.clone()) {
        Ok(response) => {
            let status = response.status();
            let body = response
                .into_string()
                .map_err(|e| AiError::Http(sanitize(&e.to_string(), key)))?;
            if !(200..300).contains(&status) {
                return Err(AiError::Upstream(sanitize(
                    &format!("HTTP {}: {}", status, body.trim()),
                    key,
                )));
            }
            body
        }
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            return Err(AiError::Upstream(sanitize(
                &format!("HTTP {}: {}", code, body.trim()),
                key,
            )));
        }
        Err(ureq::Error::Transport(error)) => {
            return Err(AiError::Http(sanitize(&error.to_string(), key)));
        }
    };

    let text = parse_response(config.format, &body)?;
    Ok(AiResult {
        text,
        action: request.action,
        model: config.model.clone(),
        format: config.format,
        latency_ms: started.elapsed().as_millis() as u64,
        requests_this_month: config.requests_this_month,
        monthly_request_limit: config.monthly_request_limit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(format: ApiFormat, base: &str) -> AiConfig {
        AiConfig {
            enabled: true,
            format,
            base_url: base.to_string(),
            model: "test-model".to_string(),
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
    fn opencode_style_request_is_openai_compatible() {
        let config = cfg(ApiFormat::OpenAiCompatible, "https://opencode.ai/zen/v1/");
        let prepared = prepare(
            &config,
            "sk-secret-key",
            &request(AiAction::Rewrite, "hello"),
        )
        .expect("request");
        assert_eq!(prepared.url, "https://opencode.ai/zen/v1/chat/completions");
        assert!(!prepared.url.contains("sk-secret-key"));
        let auth = prepared
            .headers
            .iter()
            .find(|(name, _)| name == "Authorization")
            .map(|(_, value)| value.as_str());
        assert_eq!(auth, Some("Bearer sk-secret-key"));
        assert_eq!(prepared.body["model"], "test-model");
        assert_eq!(prepared.body["messages"][0]["role"], "system");
        assert!(prepared.body["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("hello"));
        assert_eq!(prepared.body["max_tokens"], 400);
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
        assert!(is_local_base("http://localhost:11434/v1"));
        assert!(is_local_base("http://127.0.0.1:1234/v1"));
        assert!(!is_local_base("https://opencode.ai/zen/v1"));
    }

    #[test]
    #[ignore = "hits the public OpenCode Zen models endpoint"]
    fn discovers_real_opencode_model_groups() {
        let config = AiConfig {
            format: ApiFormat::OpenAiCompatible,
            base_url: "https://opencode.ai/zen/v1".to_string(),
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
    fn model_discovery_is_openai_compatible_only() {
        let config = cfg(ApiFormat::Anthropic, "https://api.anthropic.com/v1");
        assert!(matches!(
            list_models(&config, "key").unwrap_err(),
            AiError::InvalidConfig(_)
        ));
    }
}
