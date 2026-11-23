//! English suggestion buffer for a future TSF English profile.
//!
//! This module owns no window or COM UI. It keeps a bounded typing context and
//! asks the shared Tier 0 engine for an English continuation. The TSF service
//! can use it once the English candidate-list UI exists; keeping the provider
//! separate makes it testable without installing a keyboard.

use lekhok_core::{Engine, FieldKind, Language, PredictRequest};

const MAX_CONTEXT_CHARS: usize = 600;

/// One continuation plus the number of characters it covers before the caret.
///
/// A mid-word completion (`ba` → `back to you`) replaces the two typed
/// characters; a next-word prediction (`get ` → `back`) replaces nothing.
/// The service must use `replace_chars` when it applies the suggestion,
/// otherwise accepting a completion duplicates the typed prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnglishSuggestion {
    pub text: String,
    pub replace_chars: usize,
}

/// Bounded English typing context and the shared prediction engine.
pub struct EnglishSuggester {
    engine: Engine,
    context: String,
}

impl Default for EnglishSuggester {
    fn default() -> Self {
        Self::new()
    }
}

impl EnglishSuggester {
    pub fn new() -> Self {
        Self {
            engine: Engine::new(),
            context: String::new(),
        }
    }

    /// Seed the engine for tests or a future local profile importer. This is
    /// not called by the TSF service yet.
    pub fn observe(&mut self, text: &str) {
        self.engine.observe_quiet(text);
    }

    pub fn feed_char(&mut self, ch: char) {
        if ch.is_control() {
            return;
        }
        self.context.push(ch);
        self.trim();
    }

    pub fn feed_str(&mut self, text: &str) {
        for ch in text.chars() {
            self.feed_char(ch);
        }
    }

    pub fn backspace(&mut self) -> bool {
        self.context.pop().is_some()
    }

    pub fn clear(&mut self) {
        self.context.clear();
    }

    pub fn context(&self) -> &str {
        &self.context
    }

    /// Ask Tier 0 for the best English continuation. The TSF UI decides
    /// whether, where, and how to show it; this method never inserts text.
    pub fn suggestion(&mut self) -> Option<EnglishSuggestion> {
        if self.context.trim().is_empty() {
            return None;
        }
        let prediction = self.engine.predict(&PredictRequest {
            text_before: self.context.clone(),
            context: None,
            app_id: None,
            field_kind: FieldKind::Normal,
            max_words: Some(6),
            language: Some(Language::English),
        });
        if prediction.blocked.is_some() {
            return None;
        }
        prediction
            .suggestions
            .into_iter()
            .find(|suggestion| {
                suggestion.kind != lekhok_core::SuggestionKind::Correction
                    && !suggestion.text.trim().is_empty()
            })
            .map(|suggestion| EnglishSuggestion {
                text: suggestion.text,
                replace_chars: suggestion.replace_chars,
            })
    }

    fn trim(&mut self) {
        let count = self.context.chars().count();
        if count > MAX_CONTEXT_CHARS {
            let skip = count - MAX_CONTEXT_CHARS;
            self.context = self.context.chars().skip(skip).collect();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_an_english_continuation_after_seed() {
        let mut suggester = EnglishSuggester::new();
        suggester.observe("I will get back to you shortly.");
        suggester.feed_str("I will get ba");
        let suggestion = suggester.suggestion().expect("a continuation");
        assert!(
            suggestion.text.to_ascii_lowercase().starts_with("back")
                || suggestion.text.to_ascii_lowercase().contains("back"),
            "got {suggestion:?}"
        );
        assert_eq!(
            suggestion.replace_chars, 2,
            "accepting must replace the typed prefix `ba`"
        );
    }

    #[test]
    fn backspace_and_clear_change_the_context() {
        let mut suggester = EnglishSuggester::new();
        suggester.feed_str("hello");
        assert_eq!(suggester.context(), "hello");
        assert!(suggester.backspace());
        assert_eq!(suggester.context(), "hell");
        suggester.clear();
        assert_eq!(suggester.context(), "");
        assert!(!suggester.backspace());
        assert!(suggester.suggestion().is_none());
    }

    #[test]
    fn context_is_bounded() {
        let mut suggester = EnglishSuggester::new();
        suggester.feed_str(&"a".repeat(MAX_CONTEXT_CHARS + 50));
        assert_eq!(suggester.context().chars().count(), MAX_CONTEXT_CHARS);
    }

    #[test]
    fn control_characters_are_ignored() {
        let mut suggester = EnglishSuggester::new();
        suggester.feed_char('a');
        suggester.feed_char('\n');
        assert_eq!(suggester.context(), "a");
    }
}
