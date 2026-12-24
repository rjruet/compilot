use crate::model::{BlockReason, FieldKind};

/// Privacy rules run inside the core, before any suggestion is produced.
///
/// The plan's MVP decision list requires: password fields always off,
/// password managers / finance / crypto apps off, card numbers and secret
/// tokens never learned or predicted, and no telemetry.
pub struct PrivacyPolicy {
    /// Case-insensitive substrings matched against the app/package id.
    pub blocked_app_patterns: Vec<String>,
}

impl Default for PrivacyPolicy {
    fn default() -> Self {
        const PATTERNS: &[&str] = &[
            "1password",
            "bitwarden",
            "keepass",
            "lastpass",
            "dashlane",
            "enpass",
            "keeper",
            "vault",
            "authenticator",
            "password",
            "keychain",
            "secrets",
            "bank",
            "banking",
            "wallet",
            "metamask",
            "coinbase",
            "binance",
            "paypal",
            "cashapp",
            "venmo",
            "stripe",
            "finance",
        ];
        Self {
            blocked_app_patterns: PATTERNS.iter().map(|p| p.to_string()).collect(),
        }
    }
}

impl PrivacyPolicy {
    pub fn app_blocked(&self, app_id: Option<&str>) -> bool {
        let Some(id) = app_id else {
            return false;
        };
        let id = id.to_lowercase();
        self.blocked_app_patterns
            .iter()
            .any(|pattern| id.contains(pattern))
    }

    fn has_account_run(text: &str) -> bool {
        let mut run = 0usize;
        for ch in text.chars() {
            if ch.is_ascii_digit() || ch == ' ' || ch == '-' {
                if ch.is_ascii_digit() {
                    run += 1;
                }
            } else {
                if run >= 13 {
                    return true;
                }
                run = 0;
            }
        }
        run >= 13
    }

    /// A pure lowercase hexadecimal digest (Git commit/checksum lengths) is
    /// routine in code editors and not a credential. It still blocks the
    /// current line, AI, and learning through `contains_secret`; only earlier
    /// context uses this narrower check so one commit hash does not silence
    /// every following line in the document.
    fn is_lower_hex_digest(token: &str) -> bool {
        matches!(token.len(), 32 | 40 | 64 | 128)
            && token
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    }

    /// Extremely light content screen: card-like digit runs and long
    /// mixed digit tokens (API keys, recovery codes).
    pub fn contains_secret(&self, text: &str) -> bool {
        if Self::has_account_run(text) {
            return true;
        }
        text.split_whitespace().any(|token| {
            let len = token.chars().count();
            let digits = token.chars().filter(|c| c.is_ascii_digit()).count();
            len >= 28 && digits >= 6
        })
    }

    /// Earlier field context blocks local Tier 0 suggestions for strong
    /// secrets (card/account runs) and opaque tokens, while tolerating plain
    /// lowercase hex digests. Full `contains_secret` still gates the current
    /// line, AI requests, local models, and learning/storage.
    pub fn contains_context_secret(&self, text: &str) -> bool {
        if Self::has_account_run(text) {
            return true;
        }
        text.split_whitespace().any(|token| {
            let len = token.chars().count();
            let digits = token.chars().filter(|c| c.is_ascii_digit()).count();
            len >= 28 && digits >= 6 && !Self::is_lower_hex_digest(token)
        })
    }

    pub fn check(
        &self,
        field: FieldKind,
        app_id: Option<&str>,
        text: &str,
        enabled: bool,
    ) -> Option<BlockReason> {
        if !enabled {
            return Some(BlockReason::Disabled);
        }
        if field.is_sensitive() {
            return Some(BlockReason::SensitiveField);
        }
        if self.app_blocked(app_id) {
            return Some(BlockReason::SensitiveApp);
        }
        if self.contains_secret(text) {
            return Some(BlockReason::SensitiveContent);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_field_is_blocked() {
        let policy = PrivacyPolicy::default();
        assert_eq!(
            policy.check(FieldKind::Password, None, "", true),
            Some(BlockReason::SensitiveField)
        );
    }

    #[test]
    fn password_manager_app_is_blocked() {
        let policy = PrivacyPolicy::default();
        assert_eq!(
            policy.check(
                FieldKind::Normal,
                Some("com.agilebits.onepassword"),
                "hi ",
                true
            ),
            Some(BlockReason::SensitiveApp)
        );
    }

    #[test]
    fn semantic_private_fields_are_blocked() {
        let policy = PrivacyPolicy::default();
        for field in [
            FieldKind::Password,
            FieldKind::Email,
            FieldKind::Url,
            FieldKind::Search,
            FieldKind::Code,
            FieldKind::Number,
        ] {
            assert_eq!(
                policy.check(field, None, "hello ", true),
                Some(BlockReason::SensitiveField),
                "{field:?}"
            );
        }
        assert_eq!(policy.check(FieldKind::Chat, None, "hello ", true), None);
    }

    #[test]
    fn card_number_is_blocked() {
        let policy = PrivacyPolicy::default();
        assert!(policy.contains_secret("4111 1111 1111 1111"));
        assert!(!policy.contains_secret("the 3 of us met at 10"));
    }

    #[test]
    fn context_allows_git_hex_digests_but_keeps_current_line_strict() {
        let policy = PrivacyPolicy::default();
        let commit = "0123456789abcdef0123456789abcdef01234567";
        assert_eq!(commit.len(), 40);
        assert!(policy.contains_secret(commit));
        assert!(!policy.contains_context_secret(commit));
        assert!(policy.contains_context_secret("4111 1111 1111 1111"));
        assert!(policy.contains_context_secret("sk-live-0123456789abcdef0123456789abcdef"));
    }

    #[test]
    fn disabled_blocks_everything() {
        let policy = PrivacyPolicy::default();
        assert_eq!(
            policy.check(FieldKind::Normal, None, "hello ", false),
            Some(BlockReason::Disabled)
        );
    }
}
