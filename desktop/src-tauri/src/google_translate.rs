//! Google Cloud Translation (Basic v2 and Advanced v3) for explicit meaning
//! lookup. Network calls happen only after an explicit meaning shortcut misses
//! the local dictionaries; secrets never enter settings, logs, URLs, backups,
//! or command results.
//!
//! - Basic v2 authenticates with an API key stored in Windows Credential
//!   Manager and sent in the `x-goog-api-key` header.
//! - Advanced v3 does not support API keys. It imports a service-account JSON
//!   file, protects the minimal credential at rest with Windows DPAPI, and
//!   mints a short-lived OAuth token cached only in memory for the process.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use lekhok_core::engine::ProfileCipher;
use rsa::pkcs1v15::SigningKey;
use rsa::pkcs8::DecodePrivateKey;
use rsa::signature::{SignatureEncoding, Signer};
use rsa::RsaPrivateKey;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tauri::Manager;

pub const TRANSLATE_KEY_SERVICE: &str = "app.lekhok.desktop.translate";
const TRANSLATE_KEY_ACCOUNT: &str = "google-translate-api-key";
const SERVICE_ACCOUNT_FILE: &str = "google-translate-service-account.bin";
const BASIC_URL: &str = "https://translation.googleapis.com/language/translate/v2";
const ADVANCED_BASE: &str = "https://translation.googleapis.com/v3/projects";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const SCOPE: &str = "https://www.googleapis.com/auth/cloud-translation";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(12);
const MAX_TRANSLATION_CHARS: usize = 1000;
const MAX_SERVICE_ACCOUNT_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edition {
    BasicV2,
    AdvancedV3,
}

impl Edition {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "basic" | "basic_v2" | "v2" => Some(Edition::BasicV2),
            "advanced" | "advanced_v3" | "v3" => Some(Edition::AdvancedV3),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranslationOutput {
    pub text: String,
    pub provider: String,
    pub target_language: String,
    pub detected_language: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranslateError {
    MissingKey,
    MissingProjectId,
    InvalidProjectId,
    InvalidServiceAccount(String),
    Auth(String),
    Request(String),
    Unavailable(String),
    Parse(String),
}

impl std::fmt::Display for TranslateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TranslateError::MissingKey => write!(f, "Google Cloud Translation API key is missing."),
            TranslateError::MissingProjectId => {
                write!(f, "Google Cloud Translation Advanced needs a project ID.")
            }
            TranslateError::InvalidProjectId => {
                write!(f, "Google Cloud Translation project ID is invalid.")
            }
            TranslateError::InvalidServiceAccount(message) => write!(f, "{message}"),
            TranslateError::Auth(message)
            | TranslateError::Request(message)
            | TranslateError::Unavailable(message)
            | TranslateError::Parse(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for TranslateError {}

#[derive(Clone, Serialize, Deserialize)]
pub struct ServiceAccountCredential {
    pub(crate) client_email: String,
    pub(crate) project_id: String,
    pub(crate) private_key: String,
}

impl std::fmt::Debug for ServiceAccountCredential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never print the private key.
        f.debug_struct("ServiceAccountCredential")
            .field("client_email", &self.client_email)
            .field("project_id", &self.project_id)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Serialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TranslateCredentialsStatus {
    pub api_key_present: bool,
    pub api_key_hint: String,
    pub service_account_present: bool,
    pub service_account_email: String,
    pub service_account_project_id: String,
}

pub fn valid_project_id(project_id: &str) -> bool {
    let trimmed = project_id.trim();
    !trimmed.is_empty()
        && trimmed.len() <= 80
        && trimmed
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

pub fn target_language(query: &str) -> &'static str {
    if query
        .chars()
        .any(|ch| ('\u{0980}'..='\u{09FF}').contains(&ch))
    {
        "en"
    } else {
        "bn"
    }
}

fn clean_translation_text(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|ch| {
            if ch == '\n' || ch == '\r' || ch == '\t' || ch.is_control() {
                ' '
            } else {
                ch
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    cleaned.chars().take(MAX_TRANSLATION_CHARS).collect()
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn parse_service_account(text: &str) -> Result<ServiceAccountCredential, TranslateError> {
    if text.len() > MAX_SERVICE_ACCOUNT_BYTES {
        return Err(TranslateError::InvalidServiceAccount(
            "The service-account file is too large.".into(),
        ));
    }
    let value: Value = serde_json::from_str(text).map_err(|_| {
        TranslateError::InvalidServiceAccount("The service-account file is not valid JSON.".into())
    })?;
    if value.get("type").and_then(Value::as_str).map(str::trim) != Some("service_account") {
        return Err(TranslateError::InvalidServiceAccount(
            "Choose a Google service-account JSON file with type service_account.".into(),
        ));
    }
    let client_email = value
        .get("client_email")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default()
        .to_string();
    if client_email.is_empty()
        || client_email.len() > 320
        || client_email.chars().any(char::is_control)
        || client_email.chars().any(char::is_whitespace)
        || client_email.matches('@').count() != 1
    {
        return Err(TranslateError::InvalidServiceAccount(
            "The service-account client_email is invalid.".into(),
        ));
    }
    let project_id = value
        .get("project_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default()
        .to_string();
    if !valid_project_id(&project_id) {
        return Err(TranslateError::InvalidServiceAccount(
            "The service-account project_id is invalid.".into(),
        ));
    }
    let private_key = value
        .get("private_key")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if private_key.len() > 20_000 || !private_key.contains("BEGIN PRIVATE KEY") {
        return Err(TranslateError::InvalidServiceAccount(
            "The service-account private_key is missing or unsupported.".into(),
        ));
    }
    RsaPrivateKey::from_pkcs8_pem(private_key.as_str()).map_err(|_| {
        TranslateError::InvalidServiceAccount(
            "The service-account private_key could not be parsed.".into(),
        )
    })?;
    Ok(ServiceAccountCredential {
        client_email,
        project_id,
        private_key,
    })
}

fn service_account_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map(|dir| dir.join(SERVICE_ACCOUNT_FILE))
        .map_err(|error| format!("No app data folder: {error}"))
}

fn save_service_account_credential(
    app: &tauri::AppHandle,
    credential: &ServiceAccountCredential,
) -> Result<(), String> {
    let plain = serde_json::to_vec(credential).map_err(|error| error.to_string())?;
    let encrypted = crate::backup::DpapiProfileCipher.encrypt(&plain)?;
    let destination = service_account_path(app)?;
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)
            .map_err(|_| "Could not prepare the translation credential folder.".to_string())?;
    }
    let tmp = destination.with_extension("bin.tmp");
    fs::write(&tmp, encrypted)
        .map_err(|_| "Could not save the translation credential.".to_string())?;
    fs::rename(&tmp, &destination).map_err(|_| {
        let _ = fs::remove_file(&tmp);
        "Could not save the translation credential.".to_string()
    })?;
    clear_cached_token();
    Ok(())
}

fn load_service_account_credential(app: &tauri::AppHandle) -> Option<ServiceAccountCredential> {
    let path = service_account_path(app).ok()?;
    let stored = fs::read(path).ok()?;
    let plain = crate::backup::DpapiProfileCipher.decrypt(&stored).ok()?;
    serde_json::from_slice(&plain).ok()
}

pub fn parse_and_save_service_account(
    app: &tauri::AppHandle,
    text: &str,
) -> Result<ServiceAccountCredential, String> {
    let credential = parse_service_account(text).map_err(|error| error.to_string())?;
    save_service_account_credential(app, &credential)?;
    Ok(credential)
}

pub fn read_service_account_text(path: &Path) -> Result<String, String> {
    let metadata =
        fs::metadata(path).map_err(|_| "Could not read the service-account file.".to_string())?;
    if !metadata.is_file() {
        return Err("The service-account path is not a file.".into());
    }
    if metadata.len() as usize > MAX_SERVICE_ACCOUNT_BYTES {
        return Err("The service-account file is too large.".into());
    }
    fs::read_to_string(path).map_err(|_| "Could not read the service-account file.".to_string())
}

pub fn clear_service_account(app: &tauri::AppHandle) -> Result<(), String> {
    let path = service_account_path(app)?;
    if path.exists() {
        fs::remove_file(path)
            .map_err(|_| "Could not remove the translation credential.".to_string())?;
    }
    clear_cached_token();
    Ok(())
}

pub fn save_api_key(key: &str) -> Result<(), String> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    if trimmed.len() > 512 || trimmed.chars().any(char::is_control) {
        return Err("The Google Cloud Translation API key is invalid.".into());
    }
    let entry = keyring::Entry::new(TRANSLATE_KEY_SERVICE, TRANSLATE_KEY_ACCOUNT)
        .map_err(|_| "Credential store unavailable.".to_string())?;
    entry
        .set_password(trimmed)
        .map_err(|_| "Could not save the Google Cloud Translation key.".to_string())
}

pub fn read_api_key() -> Option<String> {
    let entry = keyring::Entry::new(TRANSLATE_KEY_SERVICE, TRANSLATE_KEY_ACCOUNT).ok()?;
    match entry.get_password() {
        Ok(key) if !key.trim().is_empty() => Some(key),
        _ => None,
    }
}

pub fn clear_api_key() -> Result<(), String> {
    let entry = keyring::Entry::new(TRANSLATE_KEY_SERVICE, TRANSLATE_KEY_ACCOUNT)
        .map_err(|_| "Credential store unavailable.".to_string())?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err("Could not remove the Google Cloud Translation key.".into()),
    }
}

pub fn credential_status(app: &tauri::AppHandle) -> TranslateCredentialsStatus {
    let api_key = read_api_key();
    let service_account = load_service_account_credential(app);
    TranslateCredentialsStatus {
        api_key_present: api_key.is_some(),
        api_key_hint: api_key
            .as_deref()
            .map(lekhok_core::ai::masked_key)
            .unwrap_or_default(),
        service_account_present: service_account.is_some(),
        service_account_email: service_account
            .as_ref()
            .map(|credential| credential.client_email.clone())
            .unwrap_or_default(),
        service_account_project_id: service_account
            .as_ref()
            .map(|credential| credential.project_id.clone())
            .unwrap_or_default(),
    }
}

fn map_http_status(context: &str, status: u16) -> TranslateError {
    match status {
        401 | 403 => TranslateError::Auth(format!(
            "{context} rejected the credentials (HTTP {status})."
        )),
        429 => TranslateError::Unavailable(format!("{context} is rate limited (HTTP 429).")),
        _ if (500..600).contains(&status) => TranslateError::Unavailable(format!(
            "{context} is temporarily unavailable (HTTP {status})."
        )),
        _ => TranslateError::Request(format!("{context} rejected the request (HTTP {status}).")),
    }
}

fn send_post_json(
    url: &str,
    headers: &[(&str, String)],
    body: &Value,
    context: &str,
) -> Result<String, TranslateError> {
    let agent = lekhok_core::ai::http_agent();
    let mut call = agent
        .post(url)
        .timeout(REQUEST_TIMEOUT)
        .set("Content-Type", "application/json")
        .set("Accept", "application/json");
    for (name, value) in headers {
        call = call.set(name, value);
    }
    match call.send_json(body.clone()) {
        Ok(response) => response.into_string().map_err(|_| {
            TranslateError::Unavailable(format!("{context} returned an unreadable response."))
        }),
        Err(ureq::Error::Status(status, _)) => Err(map_http_status(context, status)),
        Err(ureq::Error::Transport(_)) => Err(TranslateError::Unavailable(format!(
            "{context} could not be reached."
        ))),
    }
}

fn parse_basic_response(body: &str) -> Result<TranslationOutput, TranslateError> {
    let value: Value = serde_json::from_str(body).map_err(|_| {
        TranslateError::Parse("Google Cloud Translation returned invalid JSON.".into())
    })?;
    let item = value
        .get("data")
        .and_then(|data| data.get("translations"))
        .and_then(Value::as_array)
        .and_then(|items| items.first())
        .ok_or_else(|| {
            TranslateError::Parse("Google Cloud Translation returned no translation.".into())
        })?;
    let text = item
        .get("translatedText")
        .and_then(Value::as_str)
        .map(clean_translation_text)
        .unwrap_or_default();
    if text.is_empty() {
        return Err(TranslateError::Parse(
            "Google Cloud Translation returned an empty translation.".into(),
        ));
    }
    let detected = item
        .get("detectedSourceLanguage")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    Ok(TranslationOutput {
        text,
        provider: "Google Cloud Translation · Basic v2".into(),
        target_language: String::new(),
        detected_language: detected,
    })
}

pub fn translate_basic_with_endpoint(
    query: &str,
    api_key: &str,
    endpoint: &str,
) -> Result<TranslationOutput, TranslateError> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err(TranslateError::MissingKey);
    }
    let target = target_language(query);
    let body = json!({
        "q": query,
        "target": target,
        "format": "text",
    });
    let response = send_post_json(
        endpoint,
        &[("x-goog-api-key", key.to_string())],
        &body,
        "Google Cloud Translation",
    )?;
    let mut output = parse_basic_response(&response)?;
    output.target_language = target.to_string();
    Ok(output)
}

pub fn translate_basic(query: &str, api_key: &str) -> Result<TranslationOutput, TranslateError> {
    translate_basic_with_endpoint(query, api_key, BASIC_URL)
}

fn base64url_json(value: &Value) -> Result<String, TranslateError> {
    serde_json::to_vec(value)
        .map(|bytes| URL_SAFE_NO_PAD.encode(bytes))
        .map_err(|_| {
            TranslateError::Parse("Could not encode the service-account assertion.".into())
        })
}

fn build_service_account_jwt(
    credential: &ServiceAccountCredential,
    token_url: &str,
) -> Result<String, TranslateError> {
    let now = unix_now();
    let header = base64url_json(&json!({"alg": "RS256", "typ": "JWT"}))?;
    let claims = base64url_json(&json!({
        "iss": credential.client_email,
        "scope": SCOPE,
        "aud": token_url,
        "iat": now,
        "exp": now + 3600,
    }))?;
    let signing_input = format!("{}.{}", header, claims);
    let key = RsaPrivateKey::from_pkcs8_pem(credential.private_key.as_str()).map_err(|_| {
        TranslateError::InvalidServiceAccount(
            "The service-account private_key could not be parsed.".into(),
        )
    })?;
    let signing_key = SigningKey::<Sha256>::new(key);
    let signature = signing_key.sign(signing_input.as_bytes());
    Ok(format!(
        "{}.{}",
        signing_input,
        URL_SAFE_NO_PAD.encode(signature.to_bytes())
    ))
}

#[derive(Clone)]
struct CachedToken {
    fingerprint: [u8; 32],
    token: String,
    expires_at: Instant,
}

static TOKEN_CACHE: OnceLock<Mutex<Option<CachedToken>>> = OnceLock::new();

fn token_cache() -> &'static Mutex<Option<CachedToken>> {
    TOKEN_CACHE.get_or_init(|| Mutex::new(None))
}

fn clear_cached_token() {
    if let Ok(mut cache) = token_cache().lock() {
        *cache = None;
    }
}

fn credential_fingerprint(credential: &ServiceAccountCredential, token_url: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(token_url.as_bytes());
    hasher.update(b"\0");
    hasher.update(credential.client_email.as_bytes());
    hasher.update(b"\0");
    hasher.update(credential.private_key.as_bytes());
    hasher.finalize().into()
}

fn fetch_access_token(
    credential: &ServiceAccountCredential,
    token_url: &str,
) -> Result<String, TranslateError> {
    let fingerprint = credential_fingerprint(credential, token_url);
    if let Ok(cache) = token_cache().lock() {
        if let Some(cached) = cache.as_ref() {
            if cached.fingerprint == fingerprint && Instant::now() < cached.expires_at {
                return Ok(cached.token.clone());
            }
        }
    }
    let jwt = build_service_account_jwt(credential, token_url)?;
    let body =
        format!("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer&assertion={jwt}");
    let agent = lekhok_core::ai::http_agent();
    let response = match agent
        .post(token_url)
        .timeout(REQUEST_TIMEOUT)
        .set("Content-Type", "application/x-www-form-urlencoded")
        .set("Accept", "application/json")
        .send_string(&body)
    {
        Ok(response) => response.into_string().map_err(|_| {
            TranslateError::Unavailable("Google sign-in returned no token response.".into())
        })?,
        Err(ureq::Error::Status(status, _)) => {
            return Err(map_http_status("Google Cloud Translation OAuth", status));
        }
        Err(ureq::Error::Transport(_)) => {
            return Err(TranslateError::Unavailable(
                "Google Cloud Translation OAuth could not be reached.".into(),
            ));
        }
    };
    let value: Value = serde_json::from_str(&response).map_err(|_| {
        TranslateError::Parse("Google Cloud Translation returned an invalid token response.".into())
    })?;
    let token = value
        .get("access_token")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .ok_or_else(|| {
            TranslateError::Auth("Google Cloud Translation did not return an access token.".into())
        })?;
    if token
        .chars()
        .any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return Err(TranslateError::Parse(
            "Google Cloud Translation returned an invalid access token.".into(),
        ));
    }
    let expires_in = value
        .get("expires_in")
        .and_then(Value::as_u64)
        .unwrap_or(3600)
        .clamp(120, 3600);
    let lifetime = Duration::from_secs(expires_in.saturating_sub(60).max(60));
    if let Ok(mut cache) = token_cache().lock() {
        *cache = Some(CachedToken {
            fingerprint,
            token: token.clone(),
            expires_at: Instant::now() + lifetime,
        });
    }
    Ok(token)
}

fn parse_advanced_response(body: &str) -> Result<TranslationOutput, TranslateError> {
    let value: Value = serde_json::from_str(body).map_err(|_| {
        TranslateError::Parse("Google Cloud Translation returned invalid JSON.".into())
    })?;
    let item = value
        .get("translations")
        .and_then(Value::as_array)
        .and_then(|items| items.first())
        .ok_or_else(|| {
            TranslateError::Parse("Google Cloud Translation returned no translation.".into())
        })?;
    let text = item
        .get("translatedText")
        .and_then(Value::as_str)
        .map(clean_translation_text)
        .unwrap_or_default();
    if text.is_empty() {
        return Err(TranslateError::Parse(
            "Google Cloud Translation returned an empty translation.".into(),
        ));
    }
    let detected = item
        .get("detectedLanguageCode")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    Ok(TranslationOutput {
        text,
        provider: "Google Cloud Translation · Advanced v3".into(),
        target_language: String::new(),
        detected_language: detected,
    })
}

pub fn translate_advanced_with_endpoints(
    query: &str,
    credential: &ServiceAccountCredential,
    project_id: &str,
    token_url: &str,
    advanced_base: &str,
) -> Result<TranslationOutput, TranslateError> {
    let project = if project_id.trim().is_empty() {
        credential.project_id.trim()
    } else {
        project_id.trim()
    };
    if project.is_empty() {
        return Err(TranslateError::MissingProjectId);
    }
    if !valid_project_id(project) {
        return Err(TranslateError::InvalidProjectId);
    }
    let token = fetch_access_token(credential, token_url)?;
    let target = target_language(query);
    let url = format!(
        "{}/{}/locations/global:translateText",
        advanced_base.trim_end_matches('/'),
        project
    );
    let body = json!({
        "contents": [query],
        "mimeType": "text/plain",
        "targetLanguageCode": target,
    });
    let response = send_post_json(
        &url,
        &[("Authorization", format!("Bearer {token}"))],
        &body,
        "Google Cloud Translation",
    )?;
    let mut output = parse_advanced_response(&response)?;
    output.target_language = target.to_string();
    Ok(output)
}

pub fn translate_from_app(
    app: &tauri::AppHandle,
    query: &str,
    edition: Edition,
    project_id: &str,
) -> Result<TranslationOutput, TranslateError> {
    match edition {
        Edition::BasicV2 => {
            let key = read_api_key().ok_or(TranslateError::MissingKey)?;
            translate_basic(query, &key)
        }
        Edition::AdvancedV3 => {
            let credential = load_service_account_credential(app).ok_or_else(|| {
                TranslateError::InvalidServiceAccount(
                    "Import a Google service-account JSON file for Advanced translation.".into(),
                )
            })?;
            translate_advanced_with_endpoints(
                query,
                &credential,
                project_id,
                TOKEN_URL,
                ADVANCED_BASE,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rsa::pkcs8::EncodePrivateKey;
    use rsa::pkcs8::LineEnding;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex as StdMutex};

    fn read_http_request(stream: &mut std::net::TcpStream) -> String {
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

    fn response(status: &str, body: &str) -> String {
        format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }

    fn test_service_account() -> ServiceAccountCredential {
        let key = RsaPrivateKey::new(&mut rand::rngs::OsRng, 1024).expect("generate test key");
        let pem = key
            .to_pkcs8_pem(LineEnding::LF)
            .expect("encode test key")
            .to_string();
        ServiceAccountCredential {
            client_email: "lekhok-test@example.iam.gserviceaccount.com".into(),
            project_id: "lekhok-test-project".into(),
            private_key: pem,
        }
    }

    #[test]
    fn target_language_uses_script_direction() {
        assert_eq!(target_language("hello"), "bn");
        assert_eq!(target_language("বাংলা"), "en");
        assert_eq!(target_language("mixed বাংলা"), "en");
    }

    #[test]
    fn service_account_parser_rejects_bad_files() {
        assert!(parse_service_account("not json").is_err());
        assert!(parse_service_account(r#"{"type":"authorized_user"}"#).is_err());
        assert!(parse_service_account(
            r#"{"type":"service_account","client_email":"a@b.iam.gserviceaccount.com","project_id":"bad/id","private_key":"x"}"#
        )
        .is_err());
        assert!(parse_service_account(
            r#"{"type":"service_account","client_email":"not-an-email","project_id":"ok","private_key":"x"}"#
        )
        .is_err());
        let valid = test_service_account();
        let json = serde_json::to_string(&json!({
            "type": "service_account",
            "client_email": valid.client_email,
            "project_id": valid.project_id,
            "private_key": valid.private_key,
            "token_uri": "https://oauth2.googleapis.com/token"
        }))
        .unwrap();
        let parsed = parse_service_account(&json).expect("valid service account");
        assert_eq!(parsed.project_id, "lekhok-test-project");
        assert!(!format!("{:?}", parsed).contains("PRIVATE KEY"));
    }

    #[test]
    fn basic_translation_uses_header_key_and_parses_response() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(StdMutex::new(String::new()));
        let seen_for_server = seen.clone();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_http_request(&mut stream);
            *seen_for_server.lock().unwrap() = request;
            let body = r#"{"data":{"translations":[{"translatedText":"বই","detectedSourceLanguage":"en"}]}}"#;
            let _ = stream.write_all(response("200 OK", body).as_bytes());
        });
        let output = translate_basic_with_endpoint(
            "book",
            "test-translate-key",
            &format!("http://127.0.0.1:{port}/language/translate/v2"),
        )
        .expect("basic translation");
        let request = seen.lock().unwrap().clone();
        assert!(request.starts_with("POST /language/translate/v2 HTTP/1.1"));
        assert!(request
            .to_ascii_lowercase()
            .contains("x-goog-api-key: test-translate-key"));
        assert!(!request.contains("?key="));
        assert!(request.contains(r#""q":"book""#));
        assert!(request.contains(r#""target":"bn""#));
        assert_eq!(output.text, "বই");
        assert_eq!(output.target_language, "bn");
        assert_eq!(output.detected_language.as_deref(), Some("en"));
        assert!(output.provider.contains("Basic v2"));
    }

    #[test]
    fn basic_translation_maps_errors_without_leaking_key() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(2) {
                let mut stream = stream.unwrap();
                let _ = read_http_request(&mut stream);
                let body = r#"{"error":{"message":"secret-key-should-not-leak"}}"#;
                let _ = stream.write_all(response("401 Unauthorized", body).as_bytes());
            }
        });
        let endpoint = format!("http://127.0.0.1:{port}/language/translate/v2");
        let error = translate_basic_with_endpoint("book", "secret-key-should-not-leak", &endpoint)
            .unwrap_err();
        assert!(matches!(error, TranslateError::Auth(_)));
        assert!(!error.to_string().contains("secret-key-should-not-leak"));
        let error = translate_basic_with_endpoint("book", "   ", &endpoint).unwrap_err();
        assert_eq!(error, TranslateError::MissingKey);
    }

    #[test]
    fn advanced_translation_mints_token_and_calls_v3() {
        clear_cached_token();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(StdMutex::new(Vec::<String>::new()));
        let seen_for_server = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(2) {
                let mut stream = stream.unwrap();
                let request = read_http_request(&mut stream);
                seen_for_server.lock().unwrap().push(request.clone());
                let body = if request.starts_with("POST /token ") {
                    r#"{"access_token":"test-access-token","expires_in":3600,"token_type":"Bearer"}"#
                } else {
                    r#"{"translations":[{"translatedText":"বই","detectedLanguageCode":"en"}]}"#
                };
                let _ = stream.write_all(response("200 OK", body).as_bytes());
            }
        });
        let credential = test_service_account();
        let token_url = format!("http://127.0.0.1:{port}/token");
        let advanced_base = format!("http://127.0.0.1:{port}/v3/projects");
        let output = translate_advanced_with_endpoints(
            "book",
            &credential,
            "lekhok-test-project",
            &token_url,
            &advanced_base,
        )
        .expect("advanced translation");
        let requests = seen.lock().unwrap().clone();
        assert_eq!(requests.len(), 2);
        assert!(requests[0].starts_with("POST /token "));
        assert!(requests[0]
            .contains("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer"));
        assert!(requests[0].contains("assertion="));
        assert!(requests[1].starts_with(
            "POST /v3/projects/lekhok-test-project/locations/global:translateText HTTP/1.1"
        ));
        assert!(requests[1]
            .to_ascii_lowercase()
            .contains("authorization: bearer test-access-token"));
        assert!(requests[1].contains(r#""contents":["book"]"#));
        assert!(requests[1].contains(r#""targetLanguageCode":"bn""#));
        assert_eq!(output.text, "বই");
        assert!(output.provider.contains("Advanced v3"));
    }

    #[test]
    fn service_account_jwt_is_rs256_with_expected_claims() {
        let credential = test_service_account();
        let jwt = build_service_account_jwt(&credential, "https://oauth2.googleapis.com/token")
            .expect("jwt");
        let parts: Vec<&str> = jwt.split('.').collect();
        assert_eq!(parts.len(), 3);
        let header: Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0]).expect("header")).unwrap();
        let claims: Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).expect("claims")).unwrap();
        assert_eq!(header["alg"], "RS256");
        assert_eq!(header["typ"], "JWT");
        assert_eq!(claims["iss"], credential.client_email);
        assert_eq!(claims["scope"], SCOPE);
        assert_eq!(claims["aud"], "https://oauth2.googleapis.com/token");
        let iat = claims["iat"].as_u64().expect("iat");
        let exp = claims["exp"].as_u64().expect("exp");
        assert_eq!(exp, iat + 3600);
        assert!(parts[2].len() > 100);
        assert!(!jwt.contains("PRIVATE KEY"));
    }

    #[test]
    fn advanced_translation_rejects_missing_project() {
        let credential = test_service_account();
        let error = translate_advanced_with_endpoints(
            "book",
            &credential,
            "bad/project",
            "http://127.0.0.1:9/token",
            "http://127.0.0.1:9/v3/projects",
        )
        .unwrap_err();
        assert_eq!(error, TranslateError::InvalidProjectId);
    }

    #[test]
    fn clean_translation_text_bounds_controls_and_length() {
        assert_eq!(clean_translation_text("  hello\nworld\t"), "hello world");
        let long = "x".repeat(MAX_TRANSLATION_CHARS + 20);
        assert_eq!(
            clean_translation_text(&long).chars().count(),
            MAX_TRANSLATION_CHARS
        );
    }
}
