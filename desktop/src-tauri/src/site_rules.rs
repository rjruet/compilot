//! Per-site assist rules, especially Gmail-in-Chrome.
//!
//! App-level identity is not enough for a browser: disabling Chrome would
//! disable every site. Under universal writable scope ordinary browser and
//! Gmail writing fields use the shared writable path while policy-sensitive
//! field kinds stay blocked. These rules are pure and unit-tested; the UIA
//! reader supplies the window title, field name and semantic role.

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

fn is_browser_app(app: &str) -> bool {
    matches!(
        app.trim().to_ascii_lowercase().as_str(),
        "chrome" | "msedge" | "firefox"
    )
}

/// True only for the browser's own address bar / omnibox chrome, not a page
/// form's URL or search input. Callers pass the lowercase UIA app id and the
/// label/name/class text; matching is restricted to supported browsers and
/// specific omnibox evidence. Ordinary page fields are handled by the
/// universal writable path rather than blocked by site rules.
pub(crate) fn is_browser_omnibox(app_id: &str, labels: &str) -> bool {
    if !is_browser_app(app_id) {
        return false;
    }
    let normalized = labels
        .to_ascii_lowercase()
        .replace('_', " ")
        .replace('-', " ");
    normalized.contains("omniboxviewviews")
        || normalized.contains("omniboxview")
        || normalized.contains("address and search bar")
        || normalized.contains("search or type url")
        || normalized.contains("search or enter address")
        || normalized.contains("search or enter web address")
        || normalized.contains("search with google or enter address")
        || normalized.contains("search with bing or enter address")
        || normalized.contains("urlbar input")
        || normalized.contains("urlbar")
}

/// Classify a focused surface. A title or role is evidence, never a guess:
/// when the signal is absent the field stays in the existing app-level policy.
/// Only policy-mandated private/financial roles remain blocked here; ordinary
/// writable browser fields (search, email, URL, code, chat, AI prompt, etc.)
/// use the universal writable path.
pub fn classify(
    app_id: &str,
    window_title: &str,
    field_name: &str,
    field_kind: FieldKind,
) -> SiteDecision {
    let app = app_id.trim().to_ascii_lowercase();
    let title = window_title.to_ascii_lowercase();
    let name = field_name.to_ascii_lowercase();
    let browser = is_browser_app(&app);
    if !browser {
        return SiteDecision {
            surface: Surface::Native,
            blocked: false,
            label: "Native app",
        };
    }
    if is_browser_omnibox(&app, &name) {
        return SiteDecision {
            surface: Surface::BrowserOther,
            blocked: false,
            label: "Browser address bar",
        };
    }
    if field_kind.is_sensitive() {
        return SiteDecision::blocked("Sensitive field");
    }
    let gmail = title.contains("gmail") || title.contains("mail - ") || title.contains("compose");
    if gmail {
        return SiteDecision {
            surface: Surface::GmailCompose,
            blocked: false,
            label: "Gmail writing field",
        };
    }
    SiteDecision {
        surface: Surface::BrowserOther,
        blocked: false,
        label: "Browser",
    }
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
    fn gmail_ordinary_fields_allowed_and_private_kinds_blocked() {
        // Under universal writable scope ordinary Gmail writing fields are
        // allowed (classification maps them to Normal/Chat); only policy
        // private/financial field kinds remain blocked here.
        for name in ["Search", "Subject", "To", "Cc", "Bcc"] {
            assert!(
                !classify("chrome", "Gmail - Compose", name, FieldKind::Normal).blocked,
                "{name} is a normal writing field"
            );
        }
        for kind in [FieldKind::Password, FieldKind::Number] {
            let decision = classify("chrome", "Gmail - Compose", "Card number", kind);
            assert!(decision.blocked, "{kind:?} must be blocked");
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

    #[test]
    fn browser_omnibox_allowed_and_ordinary_page_fields_follow_universal_scope() {
        for (app, title, name) in [
            (
                "chrome",
                "Gmail - Compose - Google Chrome",
                "Address and search bar",
            ),
            ("msedge", "Gmail - Microsoft Edge", "OmniboxViewViews"),
            (
                "firefox",
                "Gmail - Mozilla Firefox",
                "Search or enter address",
            ),
        ] {
            let decision = classify(app, title, name, FieldKind::Normal);
            assert!(!decision.blocked, "{app} omnibox must be allowed");
            assert_eq!(decision.label, "Browser address bar");
        }
        // Policy private/financial kinds and non-browser address labels are
        // still blocked/not treated as the browser omnibox.
        assert!(FieldKind::Password.is_sensitive());
        assert!(FieldKind::Number.is_sensitive());
        assert!(!is_browser_omnibox("notepad", "Address and search bar"));
        assert!(!is_browser_omnibox("chrome", "Website URL"));
        assert!(
            classify(
                "chrome",
                "Gmail - Compose",
                "Card number",
                FieldKind::Number
            )
            .blocked
        );
        assert!(!classify("chrome", "Example", "Website URL", FieldKind::Normal).blocked);
    }
}
