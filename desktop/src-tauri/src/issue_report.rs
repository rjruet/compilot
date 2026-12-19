//! Explicit, metadata-only GitHub issue management.
//!
//! Issues are collected locally with a stable id. Nothing is sent until the
//! writer clicks **Report** on a Windows issue popup or **Report Now** in
//! Settings. Posting uses a fine-grained GitHub token stored only in Windows
//! Credential Manager and sends scrubbed metadata to the public
//! `rjruet/compilot-release` issue tracker. Public issue fetching uses the
//! GitHub REST API.

use std::io::Read;
use std::time::Duration;

use serde::{Deserialize, Serialize};

pub const GITHUB_REPO: &str = "rjruet/compilot-release";
pub const GITHUB_API_BASE: &str = "https://api.github.com";
pub const CREDENTIAL_SERVICE: &str = "app.lekhok.desktop.github";
pub const CREDENTIAL_ACCOUNT: &str = "github-token";

const ISSUE_MARKER_PREFIX: &str = "Lekhok-Issue-ID:";
const MAX_TITLE_BYTES: usize = 120;
const MAX_BODY_BYTES: usize = 4200;
const MAX_MESSAGE_BYTES: usize = 160;
const MAX_RESPONSE_BYTES: u64 = 1024 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportIssue {
    pub id: String,
    pub code: String,
    pub severity: String,
    pub action: String,
    pub app_id: String,
    pub at_unix: u64,
    pub message: String,
    #[serde(default)]
    pub app_version: String,
    #[serde(default)]
    pub build: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReportFlags {
    pub assist_enabled: bool,
    pub floating_ai_enabled: bool,
    pub assist_incognito: bool,
    pub assist_learning: bool,
    pub use_proxy: bool,
    pub auto_update: bool,
}

#[derive(Debug, Clone)]
pub struct ReportContext {
    pub app_version: String,
    pub os: String,
    pub arch: String,
    pub build: String,
    pub generated_at_unix: u64,
    pub flags: ReportFlags,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportDraft {
    pub issue_id: String,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostedIssue {
    pub number: u64,
    pub url: String,
    pub already_reported: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GitHubIssueItem {
    pub number: u64,
    pub title: String,
    pub state: String,
    pub url: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GitHubTokenStatus {
    pub has_token: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GitHubTestResult {
    pub connected: bool,
    pub repo: String,
    pub issues_enabled: bool,
    pub message: String,
}

pub fn issue_url(number: u64) -> String {
    format!("https://github.com/{GITHUB_REPO}/issues/{number}")
}

pub fn normalize_token(input: &str) -> Result<String, String> {
    let token = input.trim();
    if token.is_empty() {
        return Err("Enter a GitHub token first.".into());
    }
    if token.len() < 16 || token.len() > 512 {
        return Err("That does not look like a valid GitHub token.".into());
    }
    if token.chars().any(char::is_control) {
        return Err("The GitHub token contains invalid control characters.".into());
    }
    Ok(token.to_string())
}

fn credential_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new(CREDENTIAL_SERVICE, CREDENTIAL_ACCOUNT)
        .map_err(|error| format!("Credential store unavailable: {error}"))
}

pub fn load_token() -> Option<String> {
    credential_entry()
        .ok()?
        .get_password()
        .ok()
        .filter(|token| !token.trim().is_empty())
}

pub fn save_token(input: &str) -> Result<(), String> {
    let token = normalize_token(input)?;
    credential_entry()?
        .set_password(&token)
        .map_err(|error| format!("Could not save the GitHub token: {error}"))
}

pub fn clear_token() -> Result<(), String> {
    match credential_entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(format!("Could not remove the GitHub token: {error}")),
    }
}

pub fn token_status() -> GitHubTokenStatus {
    let has_token = load_token().is_some();
    GitHubTokenStatus {
        has_token,
        message: if has_token {
            "GitHub token saved in Windows Credential Manager.".into()
        } else {
            "No GitHub token saved. Add a fine-grained token with Issues read/write access to rjruet/compilot-release.".into()
        },
    }
}

fn safe_issue_id(input: &str) -> String {
    let cleaned: String = input
        .trim()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
        .take(64)
        .collect();
    if cleaned.is_empty() {
        "unknown".into()
    } else {
        cleaned
    }
}

pub fn issue_marker(issue_id: &str) -> String {
    format!("{ISSUE_MARKER_PREFIX} {}", safe_issue_id(issue_id))
}

pub fn dedupe_search_query(issue_id: &str) -> String {
    format!("repo:{GITHUB_REPO} in:body \"{}\"", issue_marker(issue_id))
}

/// Internal issue codes and actions are app-generated identifiers, not free
/// text. Validate them with a strict allowlist so the generic long-token
/// scrubber does not turn valid codes like `dictionary.external-selection`
/// into `[redacted-token]`, while URLs, paths and token-looking prefixes are
/// still rejected.
fn safe_identifier(input: &str, max_len: usize) -> String {
    let trimmed = input.trim();
    let cleaned: String = trimmed
        .chars()
        .take(max_len)
        .take_while(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
        .collect();
    if cleaned.is_empty() || cleaned.len() != trimmed.chars().count().min(max_len) {
        return String::new();
    }
    let first = cleaned.as_bytes().first().copied().unwrap_or_default();
    if !first.is_ascii_alphanumeric() {
        return String::new();
    }
    let lowered = cleaned.to_ascii_lowercase();
    if lowered.starts_with("sk-")
        || lowered.starts_with("aiza")
        || lowered.starts_with("ghp_")
        || lowered.starts_with("github_pat_")
    {
        return String::new();
    }
    cleaned
}

/// Build the metadata-only GitHub issue for one collected issue.
pub fn build_issue_report(context: &ReportContext, issue: &ReportIssue) -> ReportDraft {
    let issue_id = safe_issue_id(&issue.id);
    let code = safe_identifier(&issue.code, 64);
    let code = if code.is_empty() {
        "unknown".to_string()
    } else {
        code
    };
    let severity = normalize_severity(&issue.severity);
    let action = safe_identifier(&issue.action, 40);
    let action = if action.is_empty() {
        "-".to_string()
    } else {
        action
    };
    let app = scrub_app_id(&issue.app_id);
    let message = scrub_metadata_text(&issue.message, MAX_MESSAGE_BYTES);
    let message = if message.is_empty() {
        "-".to_string()
    } else {
        message
    };
    let platform = if context.os.eq_ignore_ascii_case("windows") {
        "Windows"
    } else if context.os.is_empty() {
        "Desktop"
    } else {
        "Desktop"
    };
    let version_text = if issue.app_version.trim().is_empty() {
        context.app_version.trim()
    } else {
        issue.app_version.trim()
    };
    let version = truncate_utf8_bytes(version_text, 48);
    let build_text = if issue.build.trim().is_empty() {
        context.build.trim()
    } else {
        issue.build.trim()
    };
    let title = truncate_utf8_bytes(
        &format!("[{platform}] Lekhok {version} issue: {code}"),
        MAX_TITLE_BYTES,
    );

    let mut body = String::new();
    body.push_str("### Lekhok issue report (metadata only)\n\n");
    body.push_str(
        "Generated directly by Lekhok after an explicit Report action. This issue is public. \
         It contains environment metadata, feature flags and scrubbed issue metadata only - no \
         typed text, window titles, URLs, file paths, AI keys, tokens or proxy passwords.\n\n",
    );
    body.push_str("### Issue\n");
    body.push_str(&format!(
        "- Time: {}\n- Code: `{}`\n- Severity: {}\n- Action: `{}`\n- App: `{}`\n- Message: {}\n\n",
        format_utc(issue.at_unix),
        code,
        severity,
        action,
        app,
        message
    ));
    body.push_str("### Environment\n");
    body.push_str(&format!("- App version: {}\n", version));
    body.push_str(&format!(
        "- OS: {} ({})\n",
        truncate_utf8_bytes(&context.os, 24),
        truncate_utf8_bytes(&context.arch, 24)
    ));
    body.push_str(&format!(
        "- Build: {}\n",
        truncate_utf8_bytes(build_text, 24)
    ));
    body.push_str(&format!(
        "- Generated: {}\n\n",
        format_utc(context.generated_at_unix)
    ));
    body.push_str("### Feature flags (metadata only)\n");
    body.push_str(&format!(
        "- Write anywhere enabled: {}\n",
        yes_no(context.flags.assist_enabled)
    ));
    body.push_str(&format!(
        "- Floating AI icon enabled: {}\n",
        yes_no(context.flags.floating_ai_enabled)
    ));
    body.push_str(&format!(
        "- Incognito: {}\n",
        yes_no(context.flags.assist_incognito)
    ));
    body.push_str(&format!(
        "- Write-anywhere learning: {}\n",
        yes_no(context.flags.assist_learning)
    ));
    body.push_str(&format!(
        "- Proxy configured: {}\n",
        yes_no(context.flags.use_proxy)
    ));
    body.push_str(&format!(
        "- Auto-update: {}\n",
        yes_no(context.flags.auto_update)
    ));
    let marker = issue_marker(&issue_id);
    let marker_block = format!("\n{marker}\n");
    let budget = MAX_BODY_BYTES.saturating_sub(marker_block.len());
    let body = format!(
        "{}{}",
        truncate_utf8_bytes(body.trim(), budget),
        marker_block
    );
    ReportDraft {
        issue_id,
        title,
        body,
    }
}

fn normalize_severity(value: &str) -> &'static str {
    match value.trim().to_ascii_lowercase().as_str() {
        "error" => "error",
        "warning" => "warning",
        _ => "info",
    }
}

fn yes_no(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "no"
    }
}

fn truncate_utf8_bytes(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_string();
    }
    let budget = max_bytes.saturating_sub(3);
    let mut end = budget;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &text[..end])
}

fn scrubbed_token(raw: &str) -> Option<&'static str> {
    let token = raw.trim_matches(|ch: char| {
        matches!(
            ch,
            '"' | '\'' | '(' | ')' | '[' | ']' | '<' | '>' | ',' | ';' | ':'
        )
    });
    if token.is_empty() {
        return None;
    }
    let lowered = token.to_ascii_lowercase();
    if lowered.starts_with("http://")
        || lowered.starts_with("https://")
        || lowered.starts_with("www.")
        || token.contains("://")
    {
        return Some("[redacted-url]");
    }
    if token.contains(":\\")
        || token.contains(":/")
        || token.starts_with("\\\\")
        || token.starts_with('/')
        || lowered.contains("/users/")
        || lowered.contains("/home/")
        || lowered.contains("\\users\\")
    {
        return Some("[redacted-path]");
    }
    if token.contains('@') && token.contains('.') {
        return Some("[redacted-email]");
    }
    if lowered.starts_with("sk-")
        || lowered.starts_with("aiza")
        || lowered.starts_with("ghp_")
        || lowered.starts_with("github_pat_")
        || token.chars().count() >= 28
    {
        return Some("[redacted-token]");
    }
    let digit_run = token
        .chars()
        .fold((0usize, 0usize), |(best, run), ch| {
            if ch.is_ascii_digit() {
                let next = run + 1;
                (best.max(next), next)
            } else {
                (best, 0)
            }
        })
        .0;
    if digit_run >= 13 {
        return Some("[redacted-number]");
    }
    None
}

fn scrub_metadata_text(input: &str, max_bytes: usize) -> String {
    let cleaned: String = input
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    let mut parts: Vec<String> = Vec::new();
    for raw in cleaned.split_whitespace() {
        if let Some(replacement) = scrubbed_token(raw) {
            parts.push(replacement.to_string());
            continue;
        }
        let token = raw.trim_matches(|ch: char| {
            matches!(
                ch,
                '"' | '\'' | '(' | ')' | '[' | ']' | '<' | '>' | ',' | ';'
            )
        });
        if !token.is_empty() {
            parts.push(token.to_string());
        }
    }
    truncate_utf8_bytes(&parts.join(" "), max_bytes.max(8))
}

fn scrub_app_id(input: &str) -> String {
    let cleaned: String = input
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-' | '+'))
        .take(64)
        .collect();
    if cleaned.is_empty() {
        "-".to_string()
    } else {
        cleaned
    }
}

fn percent_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push_str(&format!("{byte:02X}"));
        }
    }
    out
}

/// Format Unix seconds as `YYYY-MM-DDTHH:MM:SSZ` without external crates.
pub fn format_utc(unix_seconds: u64) -> String {
    let days = (unix_seconds / 86_400) as i64;
    let seconds_of_day = unix_seconds % 86_400;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    let hour = seconds_of_day / 3_600;
    let minute = (seconds_of_day % 3_600) / 60;
    let second = seconds_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

fn github_error(status: u16, body: &str) -> String {
    let detail = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("message")
                .and_then(|m| m.as_str())
                .map(str::to_string)
        })
        .map(|message| scrub_metadata_text(&message, 180))
        .filter(|message| !message.is_empty());
    match status {
        401 => "GitHub rejected the token (401). Update the token in Settings -> Issues.".into(),
        403 => {
            if detail
                .as_deref()
                .is_some_and(|m| m.to_ascii_lowercase().contains("rate limit"))
            {
                "GitHub API rate limit reached (403). Try again later.".into()
            } else {
                "GitHub denied access (403). The token needs Issues read/write permission on rjruet/compilot-release.".into()
            }
        }
        404 => "GitHub repository or issue was not found (404). Check the token repository access."
            .into(),
        410 => "GitHub Issues are disabled for rjruet/compilot-release (410).".into(),
        422 => format!(
            "GitHub rejected the issue (422): {}",
            detail.unwrap_or_else(|| "validation failed".into())
        ),
        429 => "GitHub rate limit reached (429). Try again later.".into(),
        _ => {
            if let Some(detail) = detail {
                format!("GitHub request failed (HTTP {status}): {detail}")
            } else {
                format!("GitHub request failed (HTTP {status}).")
            }
        }
    }
}

fn request_github(
    method: &str,
    url: &str,
    token: Option<&str>,
    body: Option<&str>,
) -> Result<(u16, String), String> {
    let mut request = lekhok_core::ai::http_agent()
        .request(method, url)
        .set("Accept", "application/vnd.github+json")
        .set("X-GitHub-Api-Version", "2022-11-28")
        .set(
            "User-Agent",
            &format!("Lekhok/{}", env!("CARGO_PKG_VERSION")),
        )
        .timeout(REQUEST_TIMEOUT);
    if let Some(token) = token.map(str::trim).filter(|token| !token.is_empty()) {
        request = request.set("Authorization", &format!("Bearer {token}"));
    }
    let result = match body {
        Some(body) => request
            .set("Content-Type", "application/json")
            .send_string(body),
        None => request.call(),
    };
    let response = match result {
        Ok(response) => response,
        Err(ureq::Error::Status(_, response)) => response,
        Err(ureq::Error::Transport(error)) => {
            return Err(format!("GitHub request failed: {error}"));
        }
    };
    let status = response.status();
    let mut text = String::new();
    response
        .into_reader()
        .take(MAX_RESPONSE_BYTES)
        .read_to_string(&mut text)
        .map_err(|error| format!("GitHub response read failed: {error}"))?;
    Ok((status, text))
}

#[derive(Deserialize)]
struct RepoInfo {
    #[serde(default)]
    full_name: Option<String>,
    #[serde(default)]
    has_issues: bool,
}

#[derive(Deserialize)]
struct RawIssue {
    number: u64,
    title: String,
    state: String,
    updated_at: String,
    #[serde(default)]
    pull_request: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct CreatedIssue {
    number: u64,
}

#[derive(Deserialize)]
struct SearchResponse {
    #[serde(default)]
    items: Vec<SearchItem>,
}

#[derive(Deserialize)]
struct SearchItem {
    number: u64,
    #[serde(default)]
    pull_request: Option<serde_json::Value>,
}

fn parse_created_issue(status: u16, body: &str) -> Result<PostedIssue, String> {
    if status != 201 {
        return Err(github_error(status, body));
    }
    let created: CreatedIssue = serde_json::from_str(body)
        .map_err(|_| "GitHub returned an invalid issue response.".to_string())?;
    Ok(PostedIssue {
        number: created.number,
        url: issue_url(created.number),
        already_reported: false,
    })
}

fn parse_issue_list(status: u16, body: &str) -> Result<Vec<GitHubIssueItem>, String> {
    if status != 200 {
        return Err(github_error(status, body));
    }
    let raw: Vec<RawIssue> = serde_json::from_str(body)
        .map_err(|_| "GitHub returned an invalid issue list.".to_string())?;
    Ok(raw
        .into_iter()
        .filter(|issue| issue.pull_request.is_none() && issue.state.eq_ignore_ascii_case("open"))
        .map(|issue| GitHubIssueItem {
            number: issue.number,
            title: issue.title.chars().take(180).collect(),
            state: "open".into(),
            url: issue_url(issue.number),
            updated_at: issue.updated_at.chars().take(40).collect(),
        })
        .collect())
}

fn github_issues_url() -> String {
    format!(
        "{GITHUB_API_BASE}/repos/{GITHUB_REPO}/issues?state=open&sort=updated&direction=desc&per_page=30"
    )
}

fn parse_search_response(status: u16, body: &str) -> Result<Option<u64>, String> {
    if status != 200 {
        return Err(github_error(status, body));
    }
    let parsed: SearchResponse = serde_json::from_str(body)
        .map_err(|_| "GitHub returned an invalid issue search response.".to_string())?;
    Ok(parsed
        .items
        .into_iter()
        .find(|item| item.pull_request.is_none())
        .map(|item| item.number))
}

/// Fetch repository metadata and verify the token can access the public issue tracker.
pub fn test_github_connection() -> Result<GitHubTestResult, String> {
    let token = load_token().ok_or_else(|| "Save a GitHub token first.".to_string())?;
    let url = format!("{GITHUB_API_BASE}/repos/{GITHUB_REPO}");
    let (status, body) = request_github("GET", &url, Some(&token), None)?;
    if status != 200 {
        return Err(github_error(status, &body));
    }
    let repo: RepoInfo = serde_json::from_str(&body)
        .map_err(|_| "GitHub returned invalid repository metadata.".to_string())?;
    let issues_enabled = repo.has_issues;
    Ok(GitHubTestResult {
        connected: true,
        repo: repo.full_name.unwrap_or_else(|| GITHUB_REPO.to_string()),
        issues_enabled,
        message: if issues_enabled {
            "GitHub token works and Issues are enabled on rjruet/compilot-release.".into()
        } else {
            "GitHub token works, but Issues are disabled on rjruet/compilot-release.".into()
        },
    })
}

/// Fetch open repository issues for the Issues menu; closed issues and pull
/// requests are excluded.
pub fn list_github_issues() -> Result<Vec<GitHubIssueItem>, String> {
    let token = load_token();
    let url = github_issues_url();
    let (status, body) = request_github("GET", &url, token.as_deref(), None)?;
    parse_issue_list(status, &body)
}

/// Best-effort duplicate check by the unique local issue marker.
fn find_existing_issue(token: &str, issue_id: &str) -> Result<Option<u64>, String> {
    let query = percent_encode(&dedupe_search_query(issue_id));
    let url = format!("{GITHUB_API_BASE}/search/issues?q={query}&per_page=5");
    let (status, body) = request_github("GET", &url, Some(token), None)?;
    parse_search_response(status, &body)
}

/// Create one public GitHub issue for a collected local issue. The caller
/// stores the returned number/url only after success.
pub fn create_github_issue(token: &str, draft: &ReportDraft) -> Result<PostedIssue, String> {
    let token = normalize_token(token)?;
    if let Ok(Some(number)) = find_existing_issue(&token, &draft.issue_id) {
        return Ok(PostedIssue {
            number,
            url: issue_url(number),
            already_reported: true,
        });
    }
    let url = format!("{GITHUB_API_BASE}/repos/{GITHUB_REPO}/issues");
    let payload = serde_json::json!({
        "title": draft.title,
        "body": draft.body,
    })
    .to_string();
    let (status, body) = request_github("POST", &url, Some(&token), Some(&payload))?;
    parse_created_issue(status, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_context() -> ReportContext {
        ReportContext {
            app_version: "0.1.27-preview".into(),
            os: "windows".into(),
            arch: "x86_64".into(),
            build: "release".into(),
            generated_at_unix: 1_700_000_000,
            flags: ReportFlags {
                assist_enabled: true,
                floating_ai_enabled: false,
                assist_incognito: false,
                assist_learning: true,
                use_proxy: false,
                auto_update: false,
            },
        }
    }

    fn sample_issue(message: &str) -> ReportIssue {
        ReportIssue {
            id: "i-test-1".into(),
            code: "ai.failed".into(),
            severity: "error".into(),
            action: "ai".into(),
            app_id: "chrome".into(),
            at_unix: 1_700_000_000,
            message: message.into(),
            app_version: String::new(),
            build: String::new(),
        }
    }

    #[test]
    fn issue_code_allowlist_preserves_valid_codes_and_rejects_tokens() {
        let issue = ReportIssue {
            code: "dictionary.external-selection".into(),
            action: "dictionary".into(),
            ..sample_issue("ordinary failure")
        };
        let draft = build_issue_report(&sample_context(), &issue);
        assert!(draft.title.contains("dictionary.external-selection"));
        assert!(draft.body.contains("Code: `dictionary.external-selection`"));
        assert!(draft.body.contains("Action: `dictionary`"));
        assert!(!draft.body.contains("[redacted-token]"));

        for bad in [
            "sk-abcdefghijklmnopqrstuvwxyz0123456789",
            "ghp_abcdefghijklmnopqrstuvwxyz0123456789",
            "https://example.test/code",
            "path/to/file",
        ] {
            let issue = ReportIssue {
                code: bad.into(),
                action: bad.into(),
                ..sample_issue("ordinary failure")
            };
            let draft = build_issue_report(&sample_context(), &issue);
            assert!(draft.body.contains("Code: `unknown`"), "{bad}");
            assert!(draft.body.contains("Action: `-`"), "{bad}");
        }

        let message = "token dictionary.external-selection abcdefghijklmnopqrstuvwxyz0123456789";
        let draft = build_issue_report(&sample_context(), &sample_issue(message));
        assert!(draft.body.contains("[redacted-token]"));
        assert!(!draft.body.contains("abcdefghijklmnopqrstuvwxyz0123456789"));
    }

    #[test]
    fn issue_report_prefers_event_time_version_and_build() {
        let issue = ReportIssue {
            app_version: "0.1.27-preview".into(),
            build: "debug".into(),
            ..sample_issue("queued failure")
        };
        let draft = build_issue_report(&sample_context(), &issue);
        assert!(draft.title.contains("0.1.27-preview"));
        assert!(!draft.title.contains("0.1.29"));
        assert!(draft.body.contains("App version: 0.1.27-preview"));
        assert!(draft.body.contains("Build: debug"));
    }

    #[test]
    fn utc_format_matches_known_instants() {
        assert_eq!(format_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_utc(1_700_000_000), "2023-11-14T22:13:20Z");
        assert_eq!(format_utc(86_399), "1970-01-01T23:59:59Z");
    }

    #[test]
    fn report_scrubs_urls_emails_paths_tokens_cards_and_controls() {
        let message = "failed https://evil.example/secret?token=abc123 \
            user@example.com C:\\Users\\Alice\\secret.txt \
            4111111111111111 \
            sk-abcdefghijklmnopqrstuvwxyz0123456789 \
            abcdefghijklmnopqrstuvwxyz0123456789 \
            control\x07char";
        let draft = build_issue_report(&sample_context(), &sample_issue(message));
        for leaked in [
            "evil.example",
            "token=abc123",
            "user@example.com",
            "Alice",
            "secret.txt",
            "4111111111111111",
            "abcdefghijklmnopqrstuvwxyz0123456789",
            "control\x07char",
        ] {
            assert!(
                !draft.body.contains(leaked),
                "report leaked {leaked}: {}",
                draft.body
            );
        }
        for marker in [
            "[redacted-url]",
            "[redacted-email]",
            "[redacted-path]",
            "[redacted-number]",
            "[redacted-token]",
        ] {
            assert!(draft.body.contains(marker), "missing {marker}");
        }
        assert!(!draft.body.chars().any(|ch| ch.is_control() && ch != '\n'));
        assert!(!draft.title.chars().any(char::is_control));
    }

    #[test]
    fn report_contains_issue_environment_flags_and_marker() {
        let draft = build_issue_report(
            &sample_context(),
            &sample_issue("ordinary failure message here"),
        );
        assert!(draft
            .title
            .starts_with("[Windows] Lekhok 0.1.27-preview issue: ai.failed"));
        assert!(draft.body.contains("Code: `ai.failed`"));
        assert!(draft.body.contains("Severity: error"));
        assert!(draft.body.contains("Action: `ai`"));
        assert!(draft.body.contains("App: `chrome`"));
        assert!(draft
            .body
            .contains("Message: ordinary failure message here"));
        assert!(draft.body.contains("App version: 0.1.27-preview"));
        assert!(draft.body.contains("OS: windows (x86_64)"));
        assert!(draft.body.contains("Build: release"));
        assert!(draft.body.contains("Generated: 2023-11-14T22:13:20Z"));
        assert!(draft.body.contains("Write anywhere enabled: yes"));
        assert!(draft.body.contains("Floating AI icon enabled: no"));
        assert!(draft.body.contains("Lekhok-Issue-ID: i-test-1"));
        assert!(draft.body.len() <= MAX_BODY_BYTES + 3);
        assert!(draft.title.len() <= MAX_TITLE_BYTES + 3);
    }

    #[test]
    fn report_body_is_bounded_and_keeps_marker() {
        let issue = ReportIssue {
            id: "issue-".to_string() + &"a".repeat(120),
            message: "বাংলা ".repeat(2000),
            ..sample_issue("long")
        };
        let draft = build_issue_report(&sample_context(), &issue);
        assert!(draft.body.len() <= MAX_BODY_BYTES + 3);
        assert!(draft.body.contains("Lekhok-Issue-ID: issue-"));
    }

    #[test]
    fn marker_and_search_query_are_safe_and_stable() {
        assert_eq!(issue_marker("i-abc_123"), "Lekhok-Issue-ID: i-abc_123");
        assert_eq!(issue_marker("bad id/.."), "Lekhok-Issue-ID: badid");
        assert_eq!(issue_marker(""), "Lekhok-Issue-ID: unknown");
        let query = dedupe_search_query("i-abc_123");
        assert_eq!(
            query,
            "repo:rjruet/compilot-release in:body \"Lekhok-Issue-ID: i-abc_123\""
        );
        assert!(percent_encode("a b\"c").contains("%20"));
        assert_eq!(
            issue_url(42),
            "https://github.com/rjruet/compilot-release/issues/42"
        );
    }

    #[test]
    fn github_responses_and_errors_are_parsed_safely() {
        let created = parse_created_issue(201, r#"{"number":17,"html_url":"x"}"#).unwrap();
        assert_eq!(created.number, 17);
        assert_eq!(
            created.url,
            "https://github.com/rjruet/compilot-release/issues/17"
        );
        assert!(!created.already_reported);
        assert!(
            parse_created_issue(422, r#"{"message":"Validation Failed"}"#)
                .unwrap_err()
                .contains("Validation Failed")
        );
        assert!(parse_created_issue(401, "{}").unwrap_err().contains("401"));
        assert!(parse_created_issue(403, "{}").unwrap_err().contains("403"));
        assert!(parse_created_issue(500, "{}").unwrap_err().contains("500"));

        let listed = parse_issue_list(
            200,
            r#"[
              {"number":3,"title":"Open bug","state":"open","updated_at":"2026-12-18T00:00:00Z"},
              {"number":2,"title":"Closed bug","state":"closed","updated_at":"2026-12-18T00:00:00Z"},
              {"number":1,"title":"PR","state":"open","updated_at":"2026-12-17T00:00:00Z","pull_request":{}}
            ]"#,
        )
        .unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].number, 3);
        assert_eq!(listed[0].state, "open");
        assert_eq!(
            listed[0].url,
            "https://github.com/rjruet/compilot-release/issues/3"
        );
        let url = github_issues_url();
        assert!(url.contains("/repos/rjruet/compilot-release/issues?state=open&"));
        assert!(url.contains("per_page=30"));
        assert!(!url.contains("state=all"));

        let found = parse_search_response(
            200,
            r#"{"items":[{"number":9},{"number":10,"pull_request":{}}]}"#,
        )
        .unwrap();
        assert_eq!(found, Some(9));
        assert_eq!(parse_search_response(200, r#"{"items":[]}"#).unwrap(), None);
    }

    #[test]
    fn token_validation_and_status_do_not_expose_secret() {
        assert!(normalize_token("   ").is_err());
        assert!(normalize_token("short").is_err());
        assert!(normalize_token("github_pat_1234567890abcdef").is_ok());
        assert!(normalize_token(&("a".repeat(600))).is_err());
        assert!(normalize_token("github_pat_abc\ndef").is_err());
        let status = token_status();
        assert!(!status.message.contains("github_pat_"));
    }

    #[test]
    fn scrubbed_metadata_handles_empty_and_long_values() {
        assert_eq!(scrub_metadata_text("", 32), "");
        assert_eq!(scrub_metadata_text("short message", 32), "short message");
        let long = "a".repeat(200);
        assert!(scrub_metadata_text(&long, 32).len() <= 32);
        assert_eq!(scrub_app_id(""), "-");
        assert_eq!(scrub_app_id("Notepad++"), "Notepad++");
        assert_eq!(scrub_app_id("bad/id"), "badid");
    }
}
