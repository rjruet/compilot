use serde::{Deserialize, Serialize};

/// What kind of text field the user is typing into.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    #[default]
    Normal,
    Password,
    Email,
    Url,
    Search,
    Chat,
    Code,
    Number,
}

impl FieldKind {
    /// Fields where Compilot must never suggest anything (plan §119–121).
    pub fn is_sensitive(self) -> bool {
        matches!(
            self,
            FieldKind::Password
                | FieldKind::Email
                | FieldKind::Url
                | FieldKind::Search
                | FieldKind::Code
                | FieldKind::Number
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SuggestionKind {
    WordCompletion,
    NextWord,
    Phrase,
    Sentence,
    Correction,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    /// Text that should be inserted at the caret.
    pub text: String,
    pub kind: SuggestionKind,
    /// Ranked confidence in `0.0..=1.0`.
    pub confidence: f32,
    /// How many characters before the caret the shell must replace
    /// (the partially typed word). Zero for next-word suggestions.
    #[serde(default)]
    pub replace_chars: usize,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PredictRequest {
    /// Text before the caret in the active editor (bounded by the shell).
    #[serde(default)]
    pub text_before: String,
    /// Text from earlier in the same field, before the current line, so the
    /// next-word and spelling passes see the writer's real context instead of
    /// one isolated line. Bounded by the shell; may be empty.
    #[serde(default)]
    pub context: Option<String>,
    #[serde(default)]
    pub app_id: Option<String>,
    #[serde(default)]
    pub field_kind: FieldKind,
    /// Per-request override of the maximum words per suggestion.
    #[serde(default)]
    pub max_words: Option<usize>,
    /// Per-request language instead of the saved preference. `None` keeps the
    /// preference; `Some(Auto)` ignores it for this request. The system-wide
    /// ghost line uses this so an English line still gets English suggestions
    /// when Lekhok's own typing is set to বাংলা.
    #[serde(default)]
    pub language: Option<Language>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockReason {
    Paused,
    Disabled,
    SensitiveField,
    SensitiveApp,
    SensitiveContent,
    AppDisabled,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Prediction {
    pub suggestions: Vec<Suggestion>,
    /// Suggested debounce before showing the ghost text.
    pub delay_ms: u32,
    pub blocked: Option<BlockReason>,
    pub max_words: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Timing {
    Immediate,
    #[default]
    Balanced,
    OnPause,
}

/// Optional language lock for suggestions. Auto keeps the script-aware default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    Auto,
    English,
    Bengali,
}

/// Bengali input scheme, persisted in the portable profile so every shell
/// (desktop, Android, future platforms) reads the same setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum BengaliScheme {
    #[default]
    Avro,
    /// Sign-first UniBijoy / Bijoy Classic Unicode (`d` `j` → কি).
    UniBijoy,
    /// Historical four-layer UniBijoy (`j` `d` → কি, AltGr for vowels).
    #[serde(rename = "unibijoy_old")]
    UniBijoyOld,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    pub enabled: bool,
    pub suggestions_shown: usize,
    pub max_suggestion_words: usize,
    pub timing: Timing,
    #[serde(default)]
    pub language: Language,
    /// Avro phonetic, sign-first UniBijoy, or the historical UniBijoy Old.
    /// The `UniBijoy` variant name and `unibijoy` serde value are persisted
    /// compatibility identifiers; the old board uses `unibijoy_old`.
    #[serde(default)]
    pub bengali_scheme: BengaliScheme,
    pub offline_only: bool,
    pub window_context: bool,
    pub clipboard_context: bool,
    pub paused_until_ms: Option<u64>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            enabled: true,
            suggestions_shown: 1,
            max_suggestion_words: 18,
            timing: Timing::Balanced,
            language: Language::Auto,
            bengali_scheme: BengaliScheme::Avro,
            offline_only: true,
            window_context: false,
            clipboard_context: false,
            paused_until_ms: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub suggestions_shown: u64,
    pub suggestions_accepted: u64,
    pub words_saved: u64,
    pub keystrokes_saved: u64,
    pub corrections_accepted: u64,
    pub blocked_events: u64,
    pub learned_words: u64,
}

impl Stats {
    pub fn acceptance_rate(&self) -> f32 {
        if self.suggestions_shown == 0 {
            0.0
        } else {
            self.suggestions_accepted as f32 / self.suggestions_shown as f32
        }
    }
}
