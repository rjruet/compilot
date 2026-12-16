//! Per-site assist rules, especially Gmail-in-Chrome.
//!
//! App-level identity is not enough for a browser: disabling Chrome would
//! disable every site, while enabling it would expose Search, To/Cc/Bcc and
//! Subject. These rules are pure and unit-tested; the UIA reader supplies the
//! window title, field name and semantic role.

use lekhok_core::FieldKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    GmailCompose,
    GmailBlocked,
    BrowserOther,
    Native,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiteDecision {
    pub surface: Surface,
    /// True when the assist path must not read or offer in this surface.
    pub blocked: bool,
    pub label: &'static str,
}

impl SiteDecision {
    const fn blocked(label: &'static str) -> Self {
        Self {
            surface: Surface::GmailBlocked,
            blocked: true,
            label,
        }
    }
}

/// Classify a focused surface. A title or role is evidence, never a guess:
/// when the signal is absent the field stays in the existing app-level policy.
pub fn classify(
    app_id: &str,
    window_title: &str,
    field_name: &str,
    field_kind: FieldKind,
) -> SiteDecision {
    let app = app_id.trim().to_ascii_lowercase();
    let title = window_title.to_ascii_lowercase();
    let name = field_name.to_ascii_lowercase();
    let browser = matches!(app.as_str(), "chrome" | "msedge" | "firefox");
    if !browser {
        return SiteDecision {
            surface: Surface::Native,
            blocked: false,
            label: "Native app",
        };
    }
    let gmail = title.contains("gmail") || title.contains("mail - ") || title.contains("compose");
    if !gmail {
        return SiteDecision {
            surface: Surface::BrowserOther,
            blocked: false,
            label: "Browser",
        };
    }

    // Headers and search are never writing surfaces, even if the browser
    // reports them as a generic edit control.
    if field_kind == FieldKind::Search
        || name.contains("search")
        || name.contains("subject")
        || has_word(&name, "to")
        || name.contains("recipient")
        || has_word(&name, "cc")
        || has_word(&name, "bcc")
    {
        return SiteDecision::blocked("Gmail header or search");
    }
    if field_kind.is_sensitive() {
        return SiteDecision::blocked("Gmail sensitive field");
    }
    if name.contains("message body") || name.contains("compose") || field_kind == FieldKind::Normal
    {
        return SiteDecision {
            surface: Surface::GmailCompose,
            blocked: false,
            label: "Gmail compose body",
        };
    }
    SiteDecision::blocked("Gmail surface not verified")
}

fn has_word(haystack: &str, needle: &str) -> bool {
    haystack
        .split(|ch: char| !ch.is_alphanumeric())
        .any(|word| word == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gmail_compose_body_is_allowed() {
        let decision = classify(
            "chrome",
            "Gmail - Compose - Google Chrome",
            "Message Body",
            FieldKind::Normal,
        );
        assert_eq!(decision.surface, Surface::GmailCompose);
        assert!(!decision.blocked);
    }

    #[test]
    fn gmail_search_and_headers_are_blocked() {
        for (name, kind) in [
            ("Search", FieldKind::Search),
            ("Subject", FieldKind::Normal),
            ("To", FieldKind::Normal),
            ("Cc", FieldKind::Normal),
            ("Bcc", FieldKind::Normal),
        ] {
            let decision = classify("chrome", "Gmail - Compose", name, kind);
            assert!(decision.blocked, "{name} must be blocked");
        }
    }

    #[test]
    fn other_sites_and_native_apps_keep_app_level_policy() {
        let whatsapp = classify(
            "chrome",
            "WhatsApp - Google Chrome",
            "Type a message",
            FieldKind::Chat,
        );
        assert!(!whatsapp.blocked);
        assert!(!classify("chrome", "Example - Google Chrome", "", FieldKind::Normal).blocked);
        assert!(
            !classify(
                "notepad",
                "Untitled - Notepad",
                "Text Editor",
                FieldKind::Normal
            )
            .blocked
        );
        assert!(
            !classify(
                "chrome",
                "Gmail - Compose",
                "Success message",
                FieldKind::Normal
            )
            .blocked
        );
    }

    #[test]
    fn edge_is_treated_as_a_browser_not_assumed_to_match_chrome() {
        let decision = classify(
            "msedge",
            "Gmail - Compose - Microsoft Edge",
            "Message Body",
            FieldKind::Normal,
        );
        assert_eq!(decision.surface, Surface::GmailCompose);
    }
}
