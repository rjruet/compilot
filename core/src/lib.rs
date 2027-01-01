//! Lekhok core: an on-device, offline predictive writing engine.
//!
//! Layer A of the plan's three-tier model lives here: deterministic n-gram,
//! phrase memory, word completion and spelling correction. The same crate is
//! used by the desktop shell today and is intended to be bridged to the
//! Android IME and other shells through UniFFI / a C ABI later.
//!
//! Privacy rules are enforced in `Engine::predict` — never in the UI layer.

pub mod adaptive;
#[cfg(feature = "ai")]
pub mod ai;
pub mod auto_layout;
pub mod digest;
#[cfg(feature = "ai")]
pub mod download;
pub mod engine;
pub mod grammar;
pub mod langpack;
pub mod language;
pub mod layout;
pub mod lexicon;
pub mod local_catalog;
pub mod metrics;
pub mod model;
pub mod model_manager;
pub mod predictor;
pub mod privacy;
pub mod profile;
pub mod repair;
pub mod runtime;
pub mod style;
pub mod tier1;
pub mod tokenizer;
pub mod translit;

#[cfg(feature = "ai")]
pub use ai::{AiAction, AiActionRequest, AiConfig, AiResult, ApiFormat};
pub use engine::{Engine, Status, TextCorrection};
pub use langpack::{LanguagePack, PackToken, ScriptClass};
pub use language::{classify_text, classify_token, summarise, DetectedLanguage, LanguageSummary};
pub use metrics::{
    BatteryTrace, LatencyHistogram, LatencySnapshot, PaintSample, ReliabilityCounters,
};
pub use model::{
    BengaliScheme, BlockReason, FieldKind, Language, PredictRequest, Prediction, Preferences,
    Stats, Suggestion, SuggestionKind, Timing,
};
pub use model_manager::{ModelError, ModelManager, ModelManifest, ModelState};
pub use privacy::PrivacyPolicy;
pub use runtime::{
    shadow_compare, Backend, NoopReranker, RerankRequest, Reranker, RuntimeBudget, ShadowOutcome,
};
pub use style::{EditGroup, Snippet, SnippetBook, Style, StyleProfile};
pub use tier1::Tier1Reranker;
pub use translit::transliterate;
