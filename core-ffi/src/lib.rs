//! UniFFI surface for the Lekhok core.
//!
//! The bridge deliberately exposes a small, synchronous API. All policy stays
//! inside `Engine`: a shell cannot bypass the privacy gate or the script rules
//! by calling the FFI layer directly.
//!
//! Android is the first consumer. Build the shared library with:
//!
//! ```text
//! cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
//!   -o ../android/app/src/main/jniLibs build --release
//! ```
//!
//! and generate Kotlin bindings with:
//!
//! ```text
//! cargo run --features cli --bin uniffi-bindgen -- generate \
//!   --library target/release/lekhok_core_ffi.dll \
//!   --language kotlin --out-dir ../android/app/src/main/java
//! ```

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

#[cfg(test)]
use std::cell::Cell;

use lekhok_core::{
    BlockReason, Engine, FieldKind, Language, PredictRequest, Suggestion, SuggestionKind,
};

uniffi::setup_scaffolding!();

/// Errors that cross the FFI boundary. Keep the message free of typed text.
#[derive(Debug, uniffi::Error)]
pub enum FfiError {
    Internal { reason: String },
}

impl std::fmt::Display for FfiError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FfiError::Internal { reason } => write!(formatter, "internal error: {reason}"),
        }
    }
}

impl std::error::Error for FfiError {}

impl From<std::io::Error> for FfiError {
    fn from(error: std::io::Error) -> Self {
        FfiError::Internal {
            reason: error.to_string(),
        }
    }
}

/// One prediction request from a shell.
#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiRequest {
    pub text_before: String,
    pub context: Option<String>,
    pub app_id: Option<String>,
    /// `normal`, `password`, `email`, `url`, `search`, `chat`, `code`, `number`.
    pub field_kind: String,
    /// `auto`, `english`, `bengali`.
    pub language: String,
}

/// One ranked suggestion.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct FfiSuggestion {
    pub text: String,
    /// `word_completion`, `next_word`, `phrase`, `sentence`, `correction`.
    pub kind: String,
    pub confidence: f64,
    pub replace_chars: u32,
}

/// The complete response for one request.
#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiPrediction {
    pub suggestions: Vec<FfiSuggestion>,
    /// `paused`, `sensitive_field`, `app_disabled`, `sensitive_content`, ...
    /// Empty when the request was allowed.
    pub blocked: Option<String>,
    pub delay_ms: u32,
    pub max_words: u32,
}

fn blocked_prediction(reason: &str) -> FfiPrediction {
    FfiPrediction {
        suggestions: Vec::new(),
        blocked: Some(reason.to_string()),
        delay_ms: 0,
        max_words: 0,
    }
}

#[cfg(test)]
thread_local! {
    /// Test-only panic injection. Thread-local so one test cannot make a
    /// concurrent prediction test fail with an "internal" block.
    static PANIC_ON_PREDICT: Cell<bool> = const { Cell::new(false) };
}

/// Snapshot of the counters the shell shows in its status panel.
#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiStats {
    pub suggestions_shown: u64,
    pub suggestions_accepted: u64,
    pub words_saved: u64,
    pub keystrokes_saved: u64,
    pub corrections_accepted: u64,
    pub blocked_events: u64,
    pub learned_words: u64,
    pub acceptance_rate: f64,
    pub paused: bool,
}

/// The single object an Android shell holds for the lifetime of the process.
#[derive(uniffi::Object)]
pub struct LekhokEngine {
    inner: Mutex<Engine>,
}

impl LekhokEngine {
    fn engine(&self) -> MutexGuard<'_, Engine> {
        // A panic in one prediction must not take down the keyboard. Recover
        // the inner engine rather than poisoning every later call.
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[uniffi::export]
impl LekhokEngine {
    /// Create an engine, optionally loading the profile at `profile_path`.
    #[uniffi::constructor]
    pub fn new(profile_path: Option<String>) -> Arc<Self> {
        let path = profile_path.map(PathBuf::from);
        Arc::new(Self {
            inner: Mutex::new(Engine::with_profile(path)),
        })
    }

    /// Rank suggestions for the text before the caret.
    ///
    /// A panic in the engine is contained at the FFI boundary: the shell gets a
    /// blocked/no-suggestion result and the engine remains usable on the next
    /// call. This is the crash-isolation guarantee the Android IME relies on.
    pub fn predict(&self, request: FfiRequest) -> FfiPrediction {
        catch_unwind(AssertUnwindSafe(|| self.predict_inner(request)))
            .unwrap_or_else(|_| blocked_prediction("internal"))
    }

    fn predict_inner(&self, request: FfiRequest) -> FfiPrediction {
        #[cfg(test)]
        if PANIC_ON_PREDICT.with(|flag| flag.replace(false)) {
            panic!("injected prediction panic");
        }
        let mut engine = self.engine();
        let prediction = engine.predict(&PredictRequest {
            text_before: request.text_before,
            context: request.context,
            app_id: request.app_id,
            field_kind: parse_field_kind(&request.field_kind),
            language: Some(parse_language(&request.language)),
            ..Default::default()
        });
        FfiPrediction {
            suggestions: prediction
                .suggestions
                .into_iter()
                .map(|suggestion| FfiSuggestion {
                    text: suggestion.text,
                    kind: suggestion_kind_name(suggestion.kind).to_string(),
                    confidence: suggestion.confidence as f64,
                    replace_chars: suggestion.replace_chars as u32,
                })
                .collect(),
            blocked: prediction
                .blocked
                .map(block_reason_name)
                .map(str::to_string),
            delay_ms: prediction.delay_ms,
            max_words: prediction.max_words as u32,
        }
    }

    /// Learn from text the writer committed themselves. The profile is not
    /// written here; call `save` on input finish or every few observations.
    pub fn observe(&self, text: String) {
        self.engine().observe_quiet(&text);
    }

    /// Record an accepted suggestion, update counters, and learn from it.
    pub fn accept(&self, text: String, kind: String, replace_chars: u32, first_word_only: bool) {
        let suggestion = Suggestion {
            text,
            kind: parse_suggestion_kind(&kind),
            confidence: 1.0,
            replace_chars: replace_chars as usize,
        };
        self.engine().accept(&suggestion, first_word_only);
    }

    /// Avro-style phonetic Bengali for a Latin word or line.
    pub fn transliterate(&self, text: String) -> String {
        lekhok_core::transliterate(&text)
    }

    /// A finished word's high-confidence spelling fix, if one exists.
    pub fn fix_word(&self, word: String) -> Option<String> {
        self.engine().fix_word(&word)
    }

    /// Review a finished line: grammar plus high-confidence spelling.
    pub fn review_line(&self, text: String, context: Option<String>) -> Option<String> {
        self.engine().review_line(&text, context.as_deref())
    }

    /// "Forgotten stays forgotten."
    pub fn forget(&self, word: String) {
        self.engine().forget(&word);
    }

    /// Per-app switch, keyed by the process name the shell reports.
    pub fn set_app_enabled(&self, app_id: String, enabled: bool) {
        self.engine().set_app_enabled(&app_id, enabled);
    }

    pub fn is_app_disabled(&self, app_id: String) -> bool {
        self.engine().is_app_disabled(&app_id)
    }

    /// `auto`, `english`, or `bengali`.
    pub fn set_language(&self, language: String) {
        let mut engine = self.engine();
        let mut preferences = engine.preferences().clone();
        preferences.language = parse_language(&language);
        engine.set_preferences(preferences);
    }

    /// How many ranked suggestions the shell can show (1..=5).
    pub fn set_suggestions_shown(&self, shown: u32) {
        let mut engine = self.engine();
        let mut preferences = engine.preferences().clone();
        preferences.suggestions_shown = (shown as usize).clamp(1, 5);
        engine.set_preferences(preferences);
    }

    pub fn stats(&self) -> FfiStats {
        let engine = self.engine();
        let status = engine.status();
        FfiStats {
            suggestions_shown: status.stats.suggestions_shown,
            suggestions_accepted: status.stats.suggestions_accepted,
            words_saved: status.stats.words_saved,
            keystrokes_saved: status.stats.keystrokes_saved,
            corrections_accepted: status.stats.corrections_accepted,
            blocked_events: status.stats.blocked_events,
            learned_words: status.stats.learned_words,
            acceptance_rate: status.acceptance_rate as f64,
            paused: status.paused,
        }
    }

    /// Persist the profile now. Called from `onFinishInput` and on a timer.
    pub fn save(&self) -> Result<(), FfiError> {
        self.engine().save().map_err(FfiError::from)
    }
}

fn parse_field_kind(value: &str) -> FieldKind {
    match value.trim().to_ascii_lowercase().as_str() {
        "password" => FieldKind::Password,
        "email" => FieldKind::Email,
        "url" => FieldKind::Url,
        "search" => FieldKind::Search,
        "chat" => FieldKind::Chat,
        "code" => FieldKind::Code,
        "number" => FieldKind::Number,
        _ => FieldKind::Normal,
    }
}

fn parse_language(value: &str) -> Language {
    match value.trim().to_ascii_lowercase().as_str() {
        "english" | "en" => Language::English,
        "bengali" | "bn" => Language::Bengali,
        _ => Language::Auto,
    }
}

fn parse_suggestion_kind(value: &str) -> SuggestionKind {
    match value.trim().to_ascii_lowercase().as_str() {
        "word_completion" => SuggestionKind::WordCompletion,
        "phrase" => SuggestionKind::Phrase,
        "sentence" => SuggestionKind::Sentence,
        "correction" => SuggestionKind::Correction,
        _ => SuggestionKind::NextWord,
    }
}

fn suggestion_kind_name(kind: SuggestionKind) -> &'static str {
    match kind {
        SuggestionKind::WordCompletion => "word_completion",
        SuggestionKind::NextWord => "next_word",
        SuggestionKind::Phrase => "phrase",
        SuggestionKind::Sentence => "sentence",
        SuggestionKind::Correction => "correction",
    }
}

fn block_reason_name(reason: BlockReason) -> &'static str {
    match reason {
        BlockReason::Paused => "paused",
        BlockReason::Disabled => "disabled",
        BlockReason::SensitiveField => "sensitive_field",
        BlockReason::SensitiveApp => "sensitive_app",
        BlockReason::AppDisabled => "app_disabled",
        BlockReason::SensitiveContent => "sensitive_content",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(text_before: &str) -> FfiRequest {
        FfiRequest {
            text_before: text_before.to_string(),
            context: None,
            app_id: None,
            field_kind: "normal".to_string(),
            language: "auto".to_string(),
        }
    }

    #[test]
    fn completes_a_word_through_the_ffi() {
        let engine = LekhokEngine::new(None);
        engine.observe("I will get back".to_string());
        let prediction = engine.predict(request("I will get ba"));
        let first = prediction.suggestions.first().expect("a suggestion");
        assert_eq!(first.text, "back");
        assert_eq!(first.replace_chars, 2);
        assert_eq!(first.kind, "word_completion");
    }

    #[test]
    fn password_fields_are_blocked() {
        let engine = LekhokEngine::new(None);
        let mut request = request("secret");
        request.field_kind = "password".to_string();
        let prediction = engine.predict(request);
        assert_eq!(prediction.blocked.as_deref(), Some("sensitive_field"));
        assert!(prediction.suggestions.is_empty());
    }

    #[test]
    fn app_switch_is_enforced() {
        let engine = LekhokEngine::new(None);
        engine.set_app_enabled("com.example.editor".to_string(), false);
        assert!(engine.is_app_disabled("com.example.editor".to_string()));
        let mut request = request("Let me know if you ");
        request.app_id = Some("com.example.editor".to_string());
        assert_eq!(
            engine.predict(request).blocked.as_deref(),
            Some("app_disabled")
        );
    }

    #[test]
    fn acceptance_updates_stats_and_learning() {
        let engine = LekhokEngine::new(None);
        engine.accept("quantum widget".to_string(), "phrase".to_string(), 0, false);
        let stats = engine.stats();
        assert_eq!(stats.suggestions_accepted, 1);
        let prediction = engine.predict(request("quantum "));
        assert!(prediction
            .suggestions
            .iter()
            .any(|suggestion| suggestion.text.contains("widget")));
    }

    #[test]
    fn bengali_typo_is_suggested_through_predict() {
        let engine = LekhokEngine::new(None);
        let prediction = engine.predict(request("আমি বাংলাদেস"));
        assert!(prediction.suggestions.iter().any(
            |suggestion| suggestion.kind == "correction" && suggestion.text.contains("বাংলাদেশ")
        ));
    }

    #[test]
    fn bengali_spelling_and_grammar_cross_the_ffi() {
        let engine = LekhokEngine::new(None);
        assert_eq!(
            engine.fix_word("ধন্নবাদ".to_string()),
            Some("ধন্যবাদ".to_string())
        );
        assert_eq!(
            engine.review_line("আমারকে দেখো".to_string(), None),
            Some("আমাকে দেখো".to_string())
        );
    }

    #[test]
    fn transliterates_phonetic_bengali() {
        let engine = LekhokEngine::new(None);
        let output = engine.transliterate("ami".to_string());
        assert!(
            output
                .chars()
                .any(|ch| ('\u{0980}'..='\u{09FF}').contains(&ch)),
            "expected Bengali output, got {output:?}"
        );
        assert_ne!(output, "ami");
    }

    #[test]
    fn review_keeps_punctuation() {
        let engine = LekhokEngine::new(None);
        assert_eq!(
            engine.review_line("please recieve.".to_string(), None),
            Some("please receive.".to_string())
        );
        assert_eq!(engine.review_line("She was late.".to_string(), None), None);
    }

    #[test]
    fn predictions_are_deterministic_across_engines() {
        let first = LekhokEngine::new(None).predict(request("The meeting is "));
        let second = LekhokEngine::new(None).predict(request("The meeting is "));
        assert_eq!(first.suggestions, second.suggestions);
    }

    #[test]
    fn language_and_limit_are_settable() {
        let engine = LekhokEngine::new(None);
        engine.observe("আমি ভালো".to_string());
        engine.set_language("bengali".to_string());
        engine.set_suggestions_shown(5);
        let prediction = engine.predict(request("আমি "));
        assert!(!prediction.suggestions.is_empty());
    }

    #[test]
    fn a_prediction_panic_is_contained_and_the_engine_survives() {
        let engine = LekhokEngine::new(None);
        engine.observe("I will get back".to_string());
        PANIC_ON_PREDICT.with(|flag| flag.set(true));
        let prediction = engine.predict(request("I will get ba"));
        assert_eq!(prediction.blocked.as_deref(), Some("internal"));
        assert!(prediction.suggestions.is_empty());

        let recovered = engine.predict(request("I will get ba"));
        assert_eq!(
            recovered.suggestions.first().expect("a suggestion").text,
            "back"
        );
    }

    #[test]
    fn ffi_matches_the_core_for_ten_thousand_requests() {
        differential_requests(10_000);
    }

    #[test]
    #[ignore = "100k long-run conformance; run locally with --ignored"]
    fn ffi_matches_the_core_for_one_hundred_thousand_requests() {
        differential_requests(100_000);
    }

    fn differential_requests(requests: usize) {
        let ffi = LekhokEngine::new(None);
        let mut direct = Engine::new();
        let words = [
            "I", "will", "get", "ba", "hello", "world", "the", "quick", "brown", "fox", "please",
            "recieve", "ami", "bhalo",
        ];
        let kinds = ["normal", "chat", "search", "code", "url"];
        let languages = ["auto", "english", "bengali"];

        for index in 0..requests {
            let count = index % 6;
            let text = (0..count)
                .map(|step| words[(index + step * 7) % words.len()])
                .collect::<Vec<_>>()
                .join(" ");
            let field = kinds[index % kinds.len()];
            let language = languages[index % languages.len()];

            let expected = direct.predict(&PredictRequest {
                text_before: text.clone(),
                context: None,
                app_id: None,
                field_kind: parse_field_kind(field),
                language: Some(parse_language(language)),
                ..Default::default()
            });
            let actual = ffi.predict(FfiRequest {
                text_before: text,
                context: None,
                app_id: None,
                field_kind: field.to_string(),
                language: language.to_string(),
            });

            assert_eq!(
                actual.blocked,
                expected.blocked.map(block_reason_name).map(str::to_string),
                "blocked at request {index}"
            );
            assert_eq!(actual.delay_ms, expected.delay_ms, "delay at {index}");
            assert_eq!(
                actual.max_words, expected.max_words as u32,
                "max_words at {index}"
            );
            assert_eq!(
                actual.suggestions.len(),
                expected.suggestions.len(),
                "count at {index}"
            );
            for (actual, expected) in actual.suggestions.iter().zip(expected.suggestions.iter()) {
                assert_eq!(actual.text, expected.text, "text at {index}");
                assert_eq!(
                    actual.kind,
                    suggestion_kind_name(expected.kind),
                    "kind at {index}"
                );
                assert_eq!(
                    actual.replace_chars, expected.replace_chars as u32,
                    "replace_chars at {index}"
                );
                assert!(
                    (actual.confidence - expected.confidence as f64).abs() < 1e-9,
                    "confidence at {index}"
                );
            }
        }
    }
}
