//! Opt-in, metadata-only GitHub issue reporting.
//!
//! No network request is made by this module: it builds a report locally, the
//! writer reviews the exact title/body preview, and an explicit confirmation
//! opens a prefilled public GitHub issue in the default browser. Nothing is
//! submitted until the writer presses Submit new issue on GitHub.
//!
//! The report contains app version, OS/architecture, build profile, a small
//! set of boolean feature flags and recent error metadata. Issue messages are
//! scrubbed for URLs, emails, file paths, long tokens, long digit runs and
//! control characters before they ever appear in the preview.

use serde::Serialize;
use sha2::{Digest, Sha256};

/// Public repository issue composer opened only after preview + confirmation.
pub const PUBLIC_ISSUE_URL: &str = "https://github.com/rjruet/compilot/issues/new";

const MAX_REPORT_ISSUES: usize = 5;
const MAX_TITLE_BYTES: usize = 120;
const MAX_BODY_BYTES: usize = 4200;
const MAX_MESSAGE_BYTES: usize = 160;
const MAX_URL_BYTES: usize = 7500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportIssue {
    pub code: String,
    pub severity: String,
    pub action: String,
    pub app_id: String,
    pub at_unix: u64,
    pub message: String,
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
    pub issues: Vec<ReportIssue>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueReportPreview {
    pub title: String,
    pub body: String,
    pub fingerprint: String,
    pub destination: String,
    pub issue_count: usize,
    pub total_issue_count: usize,
    pub generated_at_unix: u64,
}

/// Build the metadata-only report and a stable fingerprint of its exact
/// title/body. The caller shows this preview before anything opens.
pub fn build_report(context: &ReportContext) -> IssueReportPreview {
    let mut issues = context.issues.clone();
    issues.sort_by(|a, b| b.at_unix.cmp(&a.at_unix));
    let total_issue_count = issues.len();
    let shown_count = total_issue_count.min(MAX_REPORT_ISSUES);

    let mut lines: Vec<String> = Vec::new();
    for issue in issues.iter().take(shown_count) {
        let code = scrub_metadata_text(&issue.code, 64);
        let code = if code.is_empty() {
            "unknown".to_string()
        } else {
            code
        };
        let severity = normalize_severity(&issue.severity);
        let action = scrub_metadata_text(&issue.action, 40);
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
        lines.push(format!(
            "- {} | `{}` | {} | action=`{}` | app=`{}` | {}",
            format_utc(issue.at_unix),
            code,
            severity,
            action,
            app,
            message
        ));
    }

    let platform = if context.os.eq_ignore_ascii_case("windows") {
        "Windows"
    } else if context.os.is_empty() {
        "Desktop"
    } else {
        "Desktop"
    };
    let version = truncate_utf8_bytes(context.app_version.trim(), 48);
    let first_code = issues
        .first()
        .map(|issue| scrub_metadata_text(&issue.code, 48))
        .filter(|code| !code.is_empty());
    let raw_title = match first_code {
        Some(code) => format!("[{platform}] Lekhok {version} issue report: {code}"),
        None => format!("[{platform}] Lekhok {version} issue report"),
    };
    let title = truncate_utf8_bytes(&raw_title, MAX_TITLE_BYTES);

    let mut body = String::new();
    body.push_str("### Lekhok issue report (metadata only)\n\n");
    body.push_str(
        "Generated locally by Lekhok after an explicit preview and opt-in. This issue is \
         public when submitted. It contains environment metadata, feature flags and recent \
         error metadata only - no typed text, window titles, URLs, file paths, AI keys, \
         tokens or proxy passwords. Add any details you want to share before clicking \
         **Submit new issue**.\n\n",
    );
    body.push_str("### Environment\n");
    body.push_str(&format!(
        "- App version: {}\n",
        truncate_utf8_bytes(&context.app_version, 48)
    ));
    body.push_str(&format!(
        "- OS: {} ({})\n",
        truncate_utf8_bytes(&context.os, 24),
        truncate_utf8_bytes(&context.arch, 24)
    ));
    body.push_str(&format!(
        "- Build: {}\n",
        truncate_utf8_bytes(&context.build, 24)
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
        "- Auto-update: {}\n\n",
        yes_no(context.flags.auto_update)
    ));
    body.push_str("### Recent issue metadata\n");
    if lines.is_empty() {
        body.push_str("- No recent issues recorded on this computer.\n");
    } else {
        for line in &lines {
            body.push_str(line);
            body.push('\n');
        }
        if total_issue_count > shown_count {
            body.push_str(&format!(
                "\n_Showing the {shown_count} most recent of {total_issue_count} recorded metadata entries._\n"
            ));
        }
    }
    body.push_str(
        "\n_Generated locally by Lekhok. Nothing was sent automatically; you decide whether \
         to submit this issue on GitHub._\n",
    );
    let body = truncate_utf8_bytes(body.trim(), MAX_BODY_BYTES);

    let fingerprint = sha256_hex(&format!("{title}\n{body}"));
    IssueReportPreview {
        title,
        body,
        fingerprint,
        destination: PUBLIC_ISSUE_URL.to_string(),
        issue_count: shown_count,
        total_issue_count,
        generated_at_unix: context.generated_at_unix,
    }
}

/// Prefilled GitHub issue composer URL. The URL is built from the reviewed
/// preview only; the caller opens it in the default browser after confirming
/// the fingerprint still matches.
pub fn report_url(preview: &IssueReportPreview) -> String {
    let url = format!(
        "{}?title={}&body={}",
        PUBLIC_ISSUE_URL,
        percent_encode(&preview.title),
        percent_encode(&preview.body)
    );
    if url.len() <= MAX_URL_BYTES {
        return url;
    }
    // Extremely defensive fallback: keep a valid, bounded URL even if the
    // report grew unexpectedly. Callers always pass the bounded body above.
    let mut cut = preview.body.len();
    loop {
        let body = truncate_utf8_bytes(&preview.body, cut);
        let candidate = format!(
            "{}?title={}&body={}",
            PUBLIC_ISSUE_URL,
            percent_encode(&preview.title),
            percent_encode(&body)
        );
        if candidate.len() <= MAX_URL_BYTES || cut <= 64 {
            return candidate;
        }
        cut = (cut / 2).max(64);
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

fn sha256_hex(text: &str) -> String {
    let mut digest = Sha256::new();
    digest.update(text.as_bytes());
    digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn byte_len(text: &str) -> usize {
    text.len()
}

fn truncate_utf8_bytes(text: &str, max_bytes: usize) -> String {
    if byte_len(text) <= max_bytes {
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

/// Keep a short metadata field safe for a public issue: strip control
/// characters, redact URLs/emails/paths/secrets/numbers and bound the size.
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
    let joined = parts.join(" ");
    truncate_utf8_bytes(&joined, max_bytes.max(8))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_context(issues: Vec<ReportIssue>) -> ReportContext {
        ReportContext {
            app_version: "0.1.23-preview".into(),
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
            issues,
        }
    }

    fn issue(at_unix: u64, code: &str, message: &str) -> ReportIssue {
        ReportIssue {
            code: code.into(),
            severity: "error".into(),
            action: "ai".into(),
            app_id: "chrome".into(),
            at_unix,
            message: message.into(),
        }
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
        let preview = build_report(&sample_context(vec![issue(10, "ai.failed", message)]));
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
                !preview.body.contains(leaked),
                "report leaked {leaked}: {}",
                preview.body
            );
        }
        for marker in [
            "[redacted-url]",
            "[redacted-email]",
            "[redacted-path]",
            "[redacted-number]",
            "[redacted-token]",
        ] {
            assert!(preview.body.contains(marker), "missing {marker}");
        }
        assert!(!preview.body.chars().any(|ch| ch.is_control() && ch != '\n'));
        assert!(!preview.title.chars().any(char::is_control));
    }

    #[test]
    fn report_is_bounded_to_the_five_most_recent_entries() {
        let issues: Vec<ReportIssue> = (0..12)
            .map(|index| {
                issue(
                    1_700_000_000 + index,
                    &format!("code.{index}"),
                    &format!("message number {index}"),
                )
            })
            .collect();
        let preview = build_report(&sample_context(issues));
        assert_eq!(preview.issue_count, 5);
        assert_eq!(preview.total_issue_count, 12);
        assert!(preview.title.contains("code.11"));
        assert!(preview.body.contains("code.11"));
        assert!(preview.body.contains("code.7"));
        assert!(!preview.body.contains("code.6"));
        assert!(preview.body.contains("Showing the 5 most recent of 12"));
        assert!(preview.body.len() <= MAX_BODY_BYTES + 3);
    }

    #[test]
    fn report_contains_environment_flags_and_no_issue_fallback() {
        let preview = build_report(&sample_context(Vec::new()));
        assert!(preview
            .title
            .contains("[Windows] Lekhok 0.1.23-preview issue report"));
        assert!(preview.body.contains("App version: 0.1.23-preview"));
        assert!(preview.body.contains("OS: windows (x86_64)"));
        assert!(preview.body.contains("Build: release"));
        assert!(preview.body.contains("Generated: 2023-11-14T22:13:20Z"));
        assert!(preview.body.contains("Write anywhere enabled: yes"));
        assert!(preview.body.contains("Floating AI icon enabled: no"));
        assert!(preview
            .body
            .contains("No recent issues recorded on this computer."));
        assert!(preview.body.contains("Nothing was sent automatically"));
        assert_eq!(preview.destination, PUBLIC_ISSUE_URL);
        assert_eq!(preview.issue_count, 0);
    }

    #[test]
    fn fingerprint_tracks_content_and_url_is_prefilled_and_bounded() {
        let first = build_report(&sample_context(vec![issue(
            10,
            "a.code",
            "ordinary failure message here",
        )]));
        let same = build_report(&sample_context(vec![issue(
            10,
            "a.code",
            "ordinary failure message here",
        )]));
        assert_eq!(first.fingerprint, same.fingerprint);
        assert_eq!(first.fingerprint.len(), 64);
        let changed = build_report(&sample_context(vec![issue(
            10,
            "b.code",
            "ordinary failure message here",
        )]));
        assert_ne!(first.fingerprint, changed.fingerprint);

        let url = report_url(&first);
        assert!(url.starts_with("https://github.com/rjruet/compilot/issues/new?title="));
        assert!(url.contains("&body="));
        assert!(url.contains("%5BWindows%5D"));
        assert!(!url.contains('\n'));
        assert!(!url.contains(' '));
        assert!(url.len() <= MAX_URL_BYTES);

        let worst = build_report(&sample_context(
            (0..5)
                .map(|index| issue(10 + index, "a.code", &"বাংলা ".repeat(40)))
                .collect(),
        ));
        assert!(report_url(&worst).len() <= MAX_URL_BYTES);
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
