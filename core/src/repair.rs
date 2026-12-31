//! Learned-data repair: deterministic garbage cleanup and local grammar fixes
//! shared by desktop and other shells. No network or model call happens here;
//! an explicit AI pass can layer validated phrase fixes on top in the shell.

use serde::{Deserialize, Serialize};

use crate::grammar;
use crate::privacy::PrivacyPolicy;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LearnedRepairChange {
    /// word, phrase, correction, forgotten, or grammar.
    pub category: String,
    /// remove or fix.
    pub action: String,
    pub before: String,
    pub after: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PhraseFix {
    pub before: String,
    pub after: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CorrectionFix {
    pub before_typed: String,
    pub after_typed: String,
    pub replacement: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LearnedRepairPlan {
    pub remove_words: Vec<String>,
    pub remove_phrases: Vec<String>,
    pub fix_phrases: Vec<PhraseFix>,
    pub remove_corrections: Vec<String>,
    pub fix_corrections: Vec<CorrectionFix>,
    pub remove_forgotten: Vec<String>,
    pub pruned_recency: usize,
    pub changes: Vec<LearnedRepairChange>,
}

impl LearnedRepairPlan {
    pub fn is_empty(&self) -> bool {
        self.remove_words.is_empty()
            && self.remove_phrases.is_empty()
            && self.fix_phrases.is_empty()
            && self.remove_corrections.is_empty()
            && self.fix_corrections.is_empty()
            && self.remove_forgotten.is_empty()
            && self.pruned_recency == 0
    }

    pub fn add_change(
        &mut self,
        category: &str,
        action: &str,
        before: impl Into<String>,
        after: Option<String>,
        reason: &str,
    ) {
        self.changes.push(LearnedRepairChange {
            category: category.to_string(),
            action: action.to_string(),
            before: before.into(),
            after,
            reason: reason.to_string(),
        });
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LearnedRepairResult {
    pub removed_words: usize,
    pub removed_phrases: usize,
    pub fixed_phrases: usize,
    pub removed_corrections: usize,
    pub fixed_corrections: usize,
    pub removed_forgotten: usize,
    pub pruned_recency: usize,
    pub changed: bool,
}

/// Short function words that are legitimate learned tokens even though they
/// are only one or two characters. Other one/two-character fragments are
/// treated as garbage.
pub fn is_short_allowed(word: &str) -> bool {
    matches!(
        word,
        "a" | "i"
            | "am"
            | "an"
            | "as"
            | "at"
            | "be"
            | "by"
            | "do"
            | "go"
            | "he"
            | "if"
            | "in"
            | "is"
            | "it"
            | "me"
            | "my"
            | "no"
            | "of"
            | "on"
            | "or"
            | "so"
            | "to"
            | "up"
            | "us"
            | "we"
    )
}

/// Product/technical names that the open dictionary does not contain but that
/// are intentional vocabulary for Lekhok users.
pub fn is_allowlisted_word(word: &str) -> bool {
    matches!(
        word,
        "byok" | "intellij" | "lekhok" | "qwen" | "gguf" | "llama" | "json" | "api"
    )
}

fn is_suffix_fragment(word: &str) -> bool {
    matches!(
        word,
        "ing" | "ive" | "ove" | "ion" | "ent" | "ant" | "est" | "ers" | "ied"
    )
}

/// A learned single token is garbage when it is empty/overlong, carries
/// whitespace/control characters, contains digits or opaque identifier
/// punctuation, has no letters, is a short fragment, or looks like a
/// secret/link/address.
pub fn is_garbage_word(word: &str) -> bool {
    let trimmed = word.trim();
    if trimmed.is_empty()
        || trimmed.chars().count() > 64
        || trimmed != word
        || trimmed.chars().any(char::is_whitespace)
        || trimmed.chars().any(char::is_control)
        || !PrivacyPolicy::is_learnable_text(trimmed)
    {
        return true;
    }
    let lower = trimmed.to_lowercase();
    if (lower.chars().count() <= 2 && !is_short_allowed(&lower)) || is_suffix_fragment(&lower) {
        return true;
    }
    let mut has_alpha = false;
    for ch in trimmed.chars() {
        if ch.is_alphabetic() {
            has_alpha = true;
            continue;
        }
        if ch.is_ascii() {
            if ch == '\'' || ch == '-' {
                continue;
            }
            return true;
        }
        // Bengali and other Indic vowel signs are combining marks rather than
        // alphabetic; reject obvious non-ASCII punctuation/symbols instead.
        if matches!(ch, '।' | '॥' | '“' | '”' | '‘' | '’' | '…' | '—' | '–') {
            return true;
        }
    }
    !has_alpha
}

const DANGLING_START: &[&str] = &["and", "or", "but", "because", "that", "which"];
const DANGLING_END: &[&str] = &[
    "and", "or", "but", "because", "that", "which", "to", "of", "in", "on", "at", "for", "with",
    "from", "by", "as", "is", "are", "was", "were", "be", "been", "the", "a", "an",
];

pub fn phrase_looks_like_fragment(phrase: &str) -> bool {
    let words: Vec<&str> = phrase.split_whitespace().collect();
    if words.is_empty() {
        return true;
    }
    DANGLING_START.contains(&words[0]) || DANGLING_END.contains(&words[words.len() - 1])
}

pub fn is_garbage_phrase(phrase: &str) -> bool {
    let trimmed = phrase.trim();
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    if !(2..=24).contains(&words.len())
        || trimmed.chars().count() > 512
        || trimmed.chars().any(char::is_control)
        || !PrivacyPolicy::is_learnable_text(trimmed)
        || phrase_looks_like_fragment(trimmed)
    {
        return true;
    }
    words.iter().any(|word| is_garbage_word(word))
}

pub fn is_garbage_correction(typed: &str, replacement: &str) -> bool {
    let typed = typed.trim();
    let replacement = replacement.trim();
    typed.is_empty()
        || replacement.is_empty()
        || typed.eq_ignore_ascii_case(replacement)
        || is_garbage_word(typed)
        || is_garbage_word(replacement)
}

/// Normalize phrase whitespace and apply high-confidence local grammar rules.
/// Returns the corrected lowercase phrase when it is valid and different.
pub fn grammar_fixed_phrase(phrase: &str) -> Option<String> {
    let normalized = phrase.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut fixed = normalized.clone();
    for candidate in grammar::check(&normalized) {
        if candidate.hard {
            fixed = candidate.text;
            break;
        }
    }
    // Common adverb error: "work proper" -> "work properly".
    let tokens: Vec<&str> = fixed.split_whitespace().collect();
    let mut adverb_fixed: Vec<String> = Vec::with_capacity(tokens.len());
    for (index, token) in tokens.iter().enumerate() {
        let lower = token.to_lowercase();
        let previous = index
            .checked_sub(1)
            .map(|i| tokens[i].to_lowercase())
            .unwrap_or_default();
        if lower == "proper"
            && matches!(
                previous.as_str(),
                "work"
                    | "works"
                    | "worked"
                    | "working"
                    | "function"
                    | "functions"
                    | "run"
                    | "runs"
                    | "running"
                    | "go"
                    | "goes"
                    | "going"
            )
        {
            adverb_fixed.push("properly".to_string());
        } else {
            adverb_fixed.push(lower);
        }
    }
    fixed = adverb_fixed.join(" ");
    let fixed = fixed.split_whitespace().collect::<Vec<_>>().join(" ");
    let fixed = fixed.to_lowercase();
    if fixed == phrase || is_garbage_phrase(&fixed) {
        None
    } else {
        Some(fixed)
    }
}

pub fn phrase_needs_cleanup(phrase: &str) -> bool {
    is_garbage_phrase(phrase) || grammar_fixed_phrase(phrase).is_some()
}

/// Remove dropped-word tombstones and garbage words from a forgotten list.
pub fn forgotten_is_garbage(word: &str) -> bool {
    is_garbage_word(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn garbage_words_include_secrets_urls_numbers_and_punctuation() {
        assert!(!is_garbage_word("hello"));
        assert!(!is_garbage_word("বাংলা"));
        assert!(!is_garbage_word("don't"));
        assert!(!is_garbage_word("byok"));
        assert!(is_garbage_word("e"));
        assert!(is_garbage_word("md"));
        assert!(is_garbage_word("ing"));
        assert!(is_garbage_word("ive"));
        assert!(is_garbage_word("https://example.com"));
        assert!(is_garbage_word("person@example.com"));
        assert!(is_garbage_word("4111111111111111"));
        assert!(is_garbage_word("abc123"));
        assert!(is_garbage_word("token_with_underscore"));
        assert!(is_garbage_word(
            "sk-live-abcdefghijklmnopqrstuvwxyz0123456789"
        ));
        assert!(is_garbage_word("!!!"));
        assert!(is_garbage_word(""));
    }

    #[test]
    fn garbage_phrases_and_corrections_are_detected() {
        assert!(!is_garbage_phrase("good morning"));
        assert!(is_garbage_phrase("single"));
        assert!(is_garbage_phrase("see https://example.com now"));
        assert!(is_garbage_phrase("mail person@example.com today"));
        assert!(is_garbage_phrase("call 4111111111111111 now"));
        assert!(is_garbage_phrase("armer clearer and"));
        assert!(is_garbage_phrase("earning in"));
        assert!(is_garbage_phrase("pack is"));
        assert!(!is_garbage_phrase("i hope we can become good friends"));
        assert!(!is_garbage_correction("teh", "the"));
        assert!(is_garbage_correction("teh", "teh"));
        assert!(is_garbage_correction("https://x.test", "x"));
        assert!(is_garbage_correction("", "the"));
    }

    #[test]
    fn local_grammar_fixes_hard_phrases_without_rewriting_clean_ones() {
        assert_eq!(
            grammar_fixed_phrase("the the report is  ready"),
            Some("the report is ready".to_string())
        );
        assert_eq!(
            grammar_fixed_phrase("he don't know"),
            Some("he doesn't know".to_string())
        );
        assert_eq!(grammar_fixed_phrase("good morning"), None);
        assert_eq!(
            grammar_fixed_phrase("apply should work proper on every editable"),
            Some("apply should work properly on every editable".to_string())
        );
        assert_eq!(
            grammar_fixed_phrase("আমারকে দেখো"),
            Some("আমাকে দেখো".to_string())
        );
    }
}
