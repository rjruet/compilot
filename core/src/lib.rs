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
pub mod engine;
pub mod grammar;
pub mod language;
pub mod layout;
pub mod model;
pub mod predictor;
pub mod privacy;
pub mod profile;
pub mod runtime;
pub mod tokenizer;
pub mod translit;

#[cfg(feature = "ai")]
pub use ai::{AiAction, AiActionRequest, AiConfig, AiResult, ApiFormat};
pub use engine::{Engine, Status};
pub use language::{classify_text, classify_token, summarise, DetectedLanguage, LanguageSummary};
pub use model::{
    BengaliScheme, BlockReason, FieldKind, Language, PredictRequest, Prediction, Preferences,
    Stats, Suggestion, SuggestionKind, Timing,
};
pub use privacy::PrivacyPolicy;
pub use runtime::{
    shadow_compare, Backend, NoopReranker, RerankRequest, Reranker, RuntimeBudget, ShadowOutcome,
};
pub use translit::transliterate;
