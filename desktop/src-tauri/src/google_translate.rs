//! Keyless Google Translate web dictionary for explicit meaning lookup.
//!
//! This uses Google's consumer web/extension dictionary endpoint
//! (`clients5.google.com/translate_a/single` with `client=dict-chrome-ex`). It
//! is not the official Cloud Translation API, has no SLA, and may be rate
//! limited, blocked or changed by Google. Network calls happen only after an
//! explicit meaning shortcut misses the local dictionaries; the selected word
//! or phrase is sent in a form-encoded POST body (never in the URL) and is
//! never logged or persisted.

use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use tauri::Manager;

const WEB_URL: &str = "https://clients5.google.com/translate_a/single";
const LEGACY_KEY_SERVICE: &str = "app.lekhok.desktop.translate";
const LEGACY_KEY_ACCOUNT: &str = "google-translate-api-key";
const LEGACY_SERVICE_ACCOUNT_FILE: &str = "google-translate-service-account.bin";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(12);
const MAX_RESPONSE_BYTES: u64 = 512 * 1024;
const MAX_TRANSLATION_CHARS: usize = 1000;
const MAX_TERM_CHARS: usize = 80;
const MAX_POS_CHARS: usize = 32;
const MAX_NAMED_TERMS: usize = 3;
const MAX_GROUP_TERMS: usize = 4;
const MAX_GROUPS: usize = 8;

pub const PROVIDER: &str = "Google Translate · web dictionary (experimental)";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DefinitionGroupView {
    pub pos: String,
    pub terms: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebDictionaryOutput {
    pub translation: String,
    pub phonetic: String,
    pub source_language: String,
    pub target_language: String,
    pub groups: Vec<DefinitionGroupView>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranslateError {
    Unavailable(String),
    Request(String),
    Parse(String),
}

impl std::fmt::Display for TranslateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TranslateError::Unavailable(message)
            | TranslateError::Request(message)
            | TranslateError::Parse(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for TranslateError {}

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

fn source_language_from_query(query: &str) -> &'static str {
    if query
        .chars()
        .any(|ch| ('\u{0980}'..='\u{09FF}').contains(&ch))
    {
        "bn"
    } else {
        "en"
    }
}

fn clean_text(raw: &str, max_chars: usize) -> String {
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
    cleaned.chars().take(max_chars).collect()
}

fn valid_language_code(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty()
        || trimmed.len() > 16
        || !trimmed
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return None;
    }
    Some(trimmed.to_ascii_lowercase())
}

fn encode_form_component(raw: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(raw.len());
    for byte in raw.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char)
            }
            _ => {
                out.push('%');
                out.push(HEX[(byte >> 4) as usize] as char);
                out.push(HEX[(byte & 0x0f) as usize] as char);
            }
        }
    }
    out
}

fn map_http_status(status: u16) -> TranslateError {
    match status {
        429 => TranslateError::Unavailable(
            "The Google Translate web dictionary is rate limited (HTTP 429).".into(),
        ),
        500..=599 => TranslateError::Unavailable(format!(
            "The Google Translate web dictionary is temporarily unavailable (HTTP {status})."
        )),
        401 | 403 => TranslateError::Request(
            "The Google Translate web dictionary refused the request.".into(),
        ),
        _ => TranslateError::Request(format!(
            "The Google Translate web dictionary rejected the request (HTTP {status})."
        )),
    }
}

fn read_bounded_response(response: ureq::Response) -> Result<String, TranslateError> {
    let mut bytes = Vec::new();
    let mut reader = response.into_reader().take(MAX_RESPONSE_BYTES + 1);
    reader.read_to_end(&mut bytes).map_err(|_| {
        TranslateError::Unavailable(
            "The Google Translate web dictionary returned an unreadable response.".into(),
        )
    })?;
    if bytes.len() as u64 > MAX_RESPONSE_BYTES {
        return Err(TranslateError::Unavailable(
            "The Google Translate web dictionary response was too large.".into(),
        ));
    }
    String::from_utf8(bytes).map_err(|_| {
        TranslateError::Parse("The Google Translate web dictionary returned invalid text.".into())
    })
}

fn send_post_form(url: &str, query: &str) -> Result<String, TranslateError> {
    let body = format!("q={}", encode_form_component(query));
    let agent = lekhok_core::ai::http_agent();
    match agent
        .post(url)
        .timeout(REQUEST_TIMEOUT)
        .set("Content-Type", "application/x-www-form-urlencoded")
        .set("Accept", "application/json")
        .send_string(&body)
    {
        Ok(response) => read_bounded_response(response),
        Err(ureq::Error::Status(status, _)) => Err(map_http_status(status)),
        Err(ureq::Error::Transport(_)) => Err(TranslateError::Unavailable(
            "The Google Translate web dictionary could not be reached.".into(),
        )),
    }
}

fn extend_unique_terms(target: &mut Vec<String>, terms: impl IntoIterator<Item = String>) {
    for term in terms {
        if target.len() >= MAX_GROUP_TERMS {
            break;
        }
        if !target.contains(&term) {
            target.push(term);
        }
    }
}

fn parse_web_response(
    body: &str,
    query: &str,
    requested_target: &str,
) -> Result<WebDictionaryOutput, TranslateError> {
    let root: Value = serde_json::from_str(body).map_err(|_| {
        TranslateError::Parse("The Google Translate web dictionary returned invalid JSON.".into())
    })?;
    let root = root.as_array().ok_or_else(|| {
        TranslateError::Parse(
            "The Google Translate web dictionary returned unexpected data.".into(),
        )
    })?;
    let chunks = root.first().and_then(Value::as_array).ok_or_else(|| {
        TranslateError::Parse("The Google Translate web dictionary returned no translation.".into())
    })?;

    let mut translation_parts = Vec::new();
    let mut phonetic = String::new();
    for chunk in chunks {
        let Some(parts) = chunk.as_array() else {
            continue;
        };
        if let Some(text) = parts
            .first()
            .and_then(Value::as_str)
            .map(|value| clean_text(value, MAX_TRANSLATION_CHARS))
            .filter(|value| !value.is_empty())
        {
            translation_parts.push(text);
        }
        if phonetic.is_empty() {
            if let Some(candidate) = parts
                .get(3)
                .and_then(Value::as_str)
                .map(|value| clean_text(value, MAX_TERM_CHARS))
                .filter(|value| !value.is_empty())
            {
                phonetic = candidate;
            }
        }
    }
    let translation = clean_text(&translation_parts.join(" "), MAX_TRANSLATION_CHARS);
    if translation.is_empty() {
        return Err(TranslateError::Parse(
            "The Google Translate web dictionary returned an empty translation.".into(),
        ));
    }

    let mut groups: Vec<DefinitionGroupView> = Vec::new();
    if let Some(raw_groups) = root.get(1).and_then(Value::as_array) {
        for raw_group in raw_groups {
            let Some(items) = raw_group.as_array() else {
                continue;
            };
            let pos = items
                .first()
                .and_then(Value::as_str)
                .map(|value| clean_text(value, MAX_POS_CHARS))
                .unwrap_or_default();
            let raw_terms = items.get(1).and_then(Value::as_array);
            let mut terms = Vec::new();
            let mut seen = HashSet::new();
            if let Some(raw_terms) = raw_terms {
                for term in raw_terms {
                    let Some(term) = term.as_str() else {
                        continue;
                    };
                    let clean = clean_text(term, MAX_TERM_CHARS);
                    if clean.is_empty() || !seen.insert(clean.clone()) {
                        continue;
                    }
                    terms.push(clean);
                }
            }
            if terms.is_empty() {
                continue;
            }
            if pos.is_empty() {
                if let Some(last) = groups.last_mut() {
                    extend_unique_terms(&mut last.terms, terms);
                } else if groups.len() < MAX_GROUPS {
                    let mut folded = Vec::new();
                    extend_unique_terms(&mut folded, terms);
                    groups.push(DefinitionGroupView {
                        pos: "meaning".into(),
                        terms: folded,
                    });
                }
                continue;
            }
            if let Some(existing) = groups
                .iter_mut()
                .find(|group| group.pos.eq_ignore_ascii_case(&pos))
            {
                extend_unique_terms(&mut existing.terms, terms);
                continue;
            }
            if groups.len() >= MAX_GROUPS {
                continue;
            }
            terms.truncate(MAX_NAMED_TERMS);
            groups.push(DefinitionGroupView { pos, terms });
        }
    }

    let source_language = root
        .get(2)
        .and_then(Value::as_str)
        .and_then(valid_language_code)
        .unwrap_or_else(|| source_language_from_query(query).to_string());

    Ok(WebDictionaryOutput {
        translation,
        phonetic,
        source_language,
        target_language: requested_target.to_string(),
        groups,
    })
}

fn translate_with_endpoint(
    query: &str,
    endpoint: &str,
) -> Result<WebDictionaryOutput, TranslateError> {
    let target = target_language(query);
    let url = format!(
        "{}?client=dict-chrome-ex&sl=auto&tl={target}&dt=t&dt=bd&dt=rm",
        endpoint.trim_end_matches('/')
    );
    let response = send_post_form(&url, query)?;
    parse_web_response(&response, query, target)
}

pub fn translate_web(query: &str) -> Result<WebDictionaryOutput, TranslateError> {
    translate_with_endpoint(query, WEB_URL)
}

fn remove_legacy_credential_files(dir: &Path) -> Result<(), String> {
    let mut failed = false;
    for name in [
        LEGACY_SERVICE_ACCOUNT_FILE,
        "google-translate-service-account.bin.tmp",
    ] {
        let path = dir.join(name);
        if path.exists() && fs::remove_file(&path).is_err() {
            failed = true;
        }
    }
    if failed {
        Err("Could not remove legacy Google Translate credentials.".into())
    } else {
        Ok(())
    }
}

/// Best-effort removal of credentials stored by v0.1.29-preview's Cloud
/// Translation feature. The web dictionary uses no credentials.
pub fn cleanup_legacy_credentials(app: &tauri::AppHandle) {
    if let Ok(entry) = keyring::Entry::new(LEGACY_KEY_SERVICE, LEGACY_KEY_ACCOUNT) {
        let _ = match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok::<(), ()>(()),
            Err(_) => Err(()),
        };
    }
    if let Ok(dir) = app.path().app_data_dir() {
        let _ = remove_legacy_credential_files(&dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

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

    fn mock_endpoint<F>(
        status: &'static str,
        body: &'static str,
        inspect: F,
    ) -> (String, Arc<Mutex<String>>)
    where
        F: FnOnce() + Send + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(String::new()));
        let seen_for_server = seen.clone();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_http_request(&mut stream);
            *seen_for_server.lock().unwrap() = request;
            inspect();
            let _ = stream.write_all(response(status, body).as_bytes());
        });
        (format!("http://127.0.0.1:{port}/translate_a/single"), seen)
    }

    fn dictionary_fixture() -> &'static str {
        r#"[
          [
            ["অ্যাকাউন্ট","account",null,null,3],
            [null,null,"account","əˈkount"]
          ],
          [
            ["noun",["হিসাব","বিবরণ","বর্ণনা","গণনা","কাহিনী"]],
            ["verb",["বিবেচনা করা","গণনা করা","মূল্য হিসাব করা","বিচার করা"]],
            ["",["মনে করা"]]
          ],
          "en"
        ]"#
    }

    #[test]
    fn target_language_uses_script_direction() {
        assert_eq!(target_language("hello"), "bn");
        assert_eq!(target_language("বাংলা"), "en");
        assert_eq!(target_language("mixed বাংলা"), "en");
        assert_eq!(source_language_from_query("বাংলা"), "bn");
        assert_eq!(source_language_from_query("hello"), "en");
    }

    #[test]
    fn form_encoding_keeps_query_out_of_url() {
        assert_eq!(encode_form_component("hello world"), "hello%20world");
        assert_eq!(
            encode_form_component("বাংলা"),
            "%E0%A6%AC%E0%A6%BE%E0%A6%82%E0%A6%B2%E0%A6%BE"
        );
    }

    #[test]
    fn web_dictionary_posts_query_and_parses_dictionary_groups() {
        let (endpoint, seen) = mock_endpoint("200 OK", dictionary_fixture(), || {});
        let output = translate_with_endpoint("account", &endpoint).expect("dictionary translation");
        let request = seen.lock().unwrap().clone();
        let (head, body) = request.split_once("\r\n\r\n").unwrap_or((&request, ""));
        assert!(head.starts_with(
            "POST /translate_a/single?client=dict-chrome-ex&sl=auto&tl=bn&dt=t&dt=bd&dt=rm HTTP/1.1"
        ));
        assert!(head
            .to_ascii_lowercase()
            .contains("content-type: application/x-www-form-urlencoded"));
        assert!(!head.contains("account"));
        assert!(!head.contains("q="));
        assert_eq!(body.trim(), "q=account");
        assert_eq!(output.translation, "অ্যাকাউন্ট");
        assert_eq!(output.phonetic, "əˈkount");
        assert_eq!(output.source_language, "en");
        assert_eq!(output.target_language, "bn");
        assert_eq!(output.groups.len(), 2);
        assert_eq!(
            output.groups[0],
            DefinitionGroupView {
                pos: "noun".into(),
                terms: vec!["হিসাব".into(), "বিবরণ".into(), "বর্ণনা".into()],
            }
        );
        assert_eq!(
            output.groups[1],
            DefinitionGroupView {
                pos: "verb".into(),
                terms: vec![
                    "বিবেচনা করা".into(),
                    "গণনা করা".into(),
                    "মূল্য হিসাব করা".into(),
                    "মনে করা".into(),
                ],
            }
        );
    }

    #[test]
    fn web_dictionary_targets_english_for_bengali_script() {
        let (endpoint, seen) = mock_endpoint(
            "200 OK",
            r#"[[["English","বাংলা"],[null,null,null,"bangla"]],null,"bn"]"#,
            || {},
        );
        let output = translate_with_endpoint("বাংলা", &endpoint).expect("bengali lookup");
        let request = seen.lock().unwrap().clone();
        let (head, body) = request.split_once("\r\n\r\n").unwrap_or((&request, ""));
        assert!(head.contains("&tl=en&"));
        assert!(!head.contains("%E0%A6"));
        assert!(body.starts_with("q=%E0%A6"));
        assert_eq!(output.translation, "English");
        assert_eq!(output.phonetic, "bangla");
        assert_eq!(output.source_language, "bn");
        assert_eq!(output.target_language, "en");
        assert!(output.groups.is_empty());
    }

    #[test]
    fn web_dictionary_errors_are_generic_and_never_echo_the_query() {
        let (endpoint, _) = mock_endpoint(
            "429 Too Many Requests",
            r#"{"error":"privateword should not be echoed"}"#,
            || {},
        );
        let error = translate_with_endpoint("privateword", &endpoint).unwrap_err();
        let message = error.to_string();
        assert!(!message.contains("privateword"));
        assert!(message.contains("429"));

        let (endpoint, _) =
            mock_endpoint("200 OK", "<html>Sorry... automated queries</html>", || {});
        let error = translate_with_endpoint("privateword", &endpoint).unwrap_err();
        assert!(!error.to_string().contains("privateword"));
        assert!(matches!(error, TranslateError::Parse(_)));
    }

    #[test]
    fn clean_text_bounds_controls_and_length() {
        assert_eq!(
            clean_text("  hello\nworld\t", MAX_TRANSLATION_CHARS),
            "hello world"
        );
        let long = "x".repeat(MAX_TRANSLATION_CHARS + 20);
        assert_eq!(
            clean_text(&long, MAX_TRANSLATION_CHARS).chars().count(),
            MAX_TRANSLATION_CHARS
        );
    }

    #[test]
    fn legacy_credential_files_are_removed() {
        let dir = std::env::temp_dir().join(format!(
            "lekhok-legacy-google-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or_default()
        ));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(LEGACY_SERVICE_ACCOUNT_FILE), b"encrypted").unwrap();
        fs::write(dir.join("google-translate-service-account.bin.tmp"), b"tmp").unwrap();
        remove_legacy_credential_files(&dir).expect("cleanup");
        assert!(!dir.join(LEGACY_SERVICE_ACCOUNT_FILE).exists());
        assert!(!dir
            .join("google-translate-service-account.bin.tmp")
            .exists());
        let _ = fs::remove_dir_all(dir);
    }
}
