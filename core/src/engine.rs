use std::collections::HashSet;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::adaptive::Adaptive;
use crate::model::{
    BengaliScheme, BlockReason, FieldKind, Language, PredictRequest, Prediction, Preferences,
    Stats, Suggestion, SuggestionKind,
};
use crate::predictor::{Counts, Predictor};
use crate::privacy::PrivacyPolicy;
use crate::profile::{self, ProfileFile};
use crate::repair::{self, CorrectionFix, LearnedRepairPlan, LearnedRepairResult, PhraseFix};
use crate::runtime::{shadow_compare, RerankRequest, Reranker, RuntimeBudget, ShadowOutcome};
use crate::tokenizer;

/// The desktop surfaces the shell knows how to name. Every one starts disabled:
/// a fresh install must not suggest in an app until the writer has enabled it.
/// None of the launch workflows has passed the UI compatibility gate yet, so
/// "not verified" and "off by default" are the same list for this release.
const DEFAULT_DISABLED_APPS: &[&str] = &[
    "notepad", "winword", "chrome", "msedge", "code", "slack", "ms-teams", "whatsapp",
];

/// Apply the typed word's leading-capitalisation pattern to a replacement.
fn apply_word_case(typed: &str, replacement: &str) -> String {
    if typed.chars().next().is_some_and(char::is_uppercase) {
        let mut chars = replacement.chars();
        chars
            .next()
            .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
            .unwrap_or_else(|| replacement.to_string())
    } else {
        replacement.to_string()
    }
}

fn default_disabled_apps() -> HashSet<String> {
    DEFAULT_DISABLED_APPS
        .iter()
        .map(|app| (*app).to_string())
        .collect()
}

/// One local, span-scoped correction returned for inline bracket chips.
/// Offsets are Unicode scalar-value (character) positions in the input text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextCorrection {
    pub start: usize,
    pub end: usize,
    pub original: String,
    pub replacement: String,
    /// `grammar`, `typo`, `learned`, or `ai`.
    pub source: String,
}

/// Public snapshot of engine state for shells and status panels.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub stats: Stats,
    pub wpm: f32,
    pub paused: bool,
    pub acceptance_rate: f32,
    pub preferences: Preferences,
    pub profile_path: String,
    pub learned_phrases: usize,
    pub top_learned: Vec<(String, u32)>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LearnedWordView {
    pub word: String,
    pub count: u32,
    pub recency: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LearnedPhraseView {
    pub phrase: String,
    pub word_count: usize,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LearnedCorrectionView {
    pub typed: String,
    pub replacement: String,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LearnedDataSummary {
    pub words: usize,
    pub phrases: usize,
    pub bigrams: usize,
    pub trigrams: usize,
    pub corrections: usize,
    pub forgotten: usize,
    pub profile_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LearnedDataView {
    pub summary: LearnedDataSummary,
    pub words: Vec<LearnedWordView>,
    pub phrases: Vec<LearnedPhraseView>,
    pub corrections: Vec<LearnedCorrectionView>,
    pub profile_path: String,
    pub truncated: bool,
}

/// The single entry point both shells talk to.
///
/// Everything the product needs for MVP lives behind this type:
/// prediction, adaptive timing, privacy gating, on-device learning,
/// metrics, and persistence.
/// Pluggable at-rest protection for the local profile file. Shells supply an
/// OS-backed implementation (for example Windows DPAPI); the core keeps a
/// plaintext fallback when no cipher is configured.
pub trait ProfileCipher: Send + Sync {
    fn encrypt(&self, plain: &[u8]) -> Result<Vec<u8>, String>;
    fn decrypt(&self, stored: &[u8]) -> Result<Vec<u8>, String>;
}

pub struct Engine {
    predictor: Predictor,
    privacy: PrivacyPolicy,
    preferences: Preferences,
    stats: Stats,
    adaptive: Adaptive,
    forgotten: HashSet<String>,
    removed_phrases: HashSet<String>,
    removed_corrections: HashSet<String>,
    disabled_apps: HashSet<String>,
    profile_path: Option<PathBuf>,
    profile_cipher: Option<Arc<dyn ProfileCipher>>,
    /// Set when an existing profile could not be decrypted and is not plaintext
    /// JSON. Saves are refused so a temporary DPAPI failure or a profile
    /// copied from another Windows account is never silently overwritten.
    profile_blocked: bool,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        Self::with_profile(None)
    }

    pub fn with_profile(path: Option<PathBuf>) -> Self {
        Self::with_profile_cipher(path, None)
    }

    pub fn with_profile_cipher(
        path: Option<PathBuf>,
        cipher: Option<Arc<dyn ProfileCipher>>,
    ) -> Self {
        let mut engine = Engine {
            predictor: Predictor::new(),
            privacy: PrivacyPolicy::default(),
            preferences: Preferences::default(),
            stats: Stats::default(),
            adaptive: Adaptive::new(),
            forgotten: HashSet::new(),
            removed_phrases: HashSet::new(),
            removed_corrections: HashSet::new(),
            // A fresh profile is silent until the writer opts an app in. This
            // is the policy in gaps.md §2.4: unverified apps ship off.
            disabled_apps: default_disabled_apps(),
            profile_path: path,
            profile_cipher: cipher,
            profile_blocked: false,
        };
        if let Some(path) = engine.profile_path.clone() {
            if let Ok(stored) = std::fs::read(&path) {
                let (plain_bytes, migrate) = match engine.profile_cipher.as_ref() {
                    Some(cipher) => match cipher.decrypt(&stored) {
                        Ok(bytes) => (Some(bytes), false),
                        Err(_) => {
                            // Continue reading an existing plaintext profile so
                            // the first save can migrate it without data loss.
                            if profile::load_bytes(&stored).is_ok() {
                                (Some(stored), true)
                            } else {
                                // Encrypted but unreadable here (DPAPI failure or
                                // another account). Keep the file untouched.
                                (None, false)
                            }
                        }
                    },
                    None => (Some(stored), false),
                };
                match plain_bytes {
                    Some(bytes) => {
                        if let Ok(file) = profile::load_bytes(&bytes) {
                            engine.apply_profile(file);
                            if migrate && engine.profile_cipher.is_some() {
                                let _ = engine.save();
                            }
                        }
                    }
                    None => engine.profile_blocked = true,
                }
            }
        }
        engine
    }

    fn apply_profile(&mut self, file: ProfileFile) {
        let ProfileFile {
            version,
            words,
            bigrams,
            trigrams,
            phrases,
            forgotten,
            corrections,
            removed_phrases,
            removed_corrections,
            recency,
            disabled_apps,
            preferences,
            stats,
            ..
        } = file;
        let counts = Counts {
            words: words.into_iter().collect(),
            bigrams: bigrams.into_iter().collect(),
            trigrams: trigrams.into_iter().collect(),
            phrases: phrases.into_iter().collect(),
        };
        // Record the writer's forgotten words before the seed merge, then apply
        // them after it: a word the writer removed must not return just because
        // a newer release seeded it again.
        self.forgotten = forgotten.into_iter().collect();
        self.removed_phrases = removed_phrases.into_iter().collect();
        self.removed_corrections = removed_corrections.into_iter().collect();
        self.disabled_apps = disabled_apps.into_iter().collect();
        // Version 1 profiles predate the "unverified apps ship off" policy.
        // Merge the safe defaults in once; an explicit later enable removes
        // the app from this set and is preserved in version 2 profiles.
        if version < 2 {
            self.disabled_apps.extend(default_disabled_apps());
        }
        self.preferences = preferences;
        self.stats = stats;
        self.predictor.replace_counts(counts);
        self.predictor.replace_memory(corrections, recency);
        for word in &self.forgotten {
            self.predictor.forget(word);
        }
        self.predictor.prune_memory();
        self.stats.learned_words = self.predictor.counts().words.len() as u64;
    }

    pub fn profile_path(&self) -> Option<&PathBuf> {
        self.profile_path.as_ref()
    }

    pub fn preferences(&self) -> &Preferences {
        &self.preferences
    }

    pub fn set_preferences(&mut self, mut preferences: Preferences) {
        preferences.suggestions_shown = preferences.suggestions_shown.clamp(1, 5);
        preferences.max_suggestion_words = preferences.max_suggestion_words.clamp(1, 18);
        self.preferences = preferences;
        let _ = self.save();
    }

    /// The persisted Bengali input scheme. Defaults to Avro for v1/v2
    /// profiles that predate the field.
    pub fn bengali_scheme(&self) -> BengaliScheme {
        self.preferences.bengali_scheme
    }

    pub fn set_bengali_scheme(&mut self, scheme: BengaliScheme) {
        if self.preferences.bengali_scheme != scheme {
            self.preferences.bengali_scheme = scheme;
            let _ = self.save();
        }
    }

    pub fn stats(&self) -> &Stats {
        &self.stats
    }

    pub fn wpm(&self) -> f32 {
        self.adaptive.wpm()
    }

    pub fn is_paused(&self) -> bool {
        match self.preferences.paused_until_ms {
            Some(until) => now_ms() < until,
            None => false,
        }
    }

    pub fn pause_minutes(&mut self, minutes: u64) {
        if minutes == 0 {
            self.preferences.paused_until_ms = None;
        } else {
            self.preferences.paused_until_ms = Some(now_ms() + minutes * 60_000);
        }
        let _ = self.save();
    }

    pub fn resume(&mut self) {
        self.preferences.paused_until_ms = None;
        let _ = self.save();
    }

    pub fn record_keystroke(&mut self) {
        self.adaptive.record(now_ms());
    }

    /// The single policy gate for a surface. `predict` uses it, and the
    /// external Bengali/UniBijoy path calls it before building an offer so a
    /// transliteration cannot bypass the app block list or a disabled app.
    pub fn gate(&self, field: FieldKind, app_id: Option<&str>, text: &str) -> Option<BlockReason> {
        if let Some(app_id) = app_id {
            if self.disabled_apps.contains(&app_id.trim().to_lowercase()) {
                return Some(BlockReason::AppDisabled);
            }
        }
        self.privacy
            .check(field, app_id, text, self.preferences.enabled)
    }

    /// Local Tier 0 gate. The current line keeps the full secret screen while
    /// earlier context uses the narrower context screen (strong runs and
    /// opaque tokens, not routine lowercase hex digests).
    fn gate_local(
        &self,
        field: FieldKind,
        app_id: Option<&str>,
        text_before: &str,
        context: Option<&str>,
    ) -> Option<BlockReason> {
        if let Some(reason) = self.gate(field, app_id, text_before) {
            return Some(reason);
        }
        context
            .filter(|value| !value.is_empty())
            .filter(|value| self.privacy.contains_context_secret(value))
            .map(|_| BlockReason::SensitiveContent)
    }

    /// Produce ranked suggestions, or a block reason. Privacy is checked
    /// here, before any model or profile data is touched.
    pub fn predict(&mut self, request: &PredictRequest) -> Prediction {
        let requested_max = request
            .max_words
            .unwrap_or(self.preferences.max_suggestion_words);
        let max_words = self.adaptive.max_words(requested_max);
        let delay_ms = self.adaptive.delay_ms(self.preferences.timing);
        let language = request.language.unwrap_or(self.preferences.language);

        if self.is_paused() {
            return Prediction {
                suggestions: Vec::new(),
                delay_ms,
                blocked: Some(BlockReason::Paused),
                max_words,
            };
        }

        // The preceding field context is now sent to the core so the next-word
        // model can use more than one line. It must pass the privacy gate, but
        // uses the context screen so a commit hash above a line does not block
        // every local suggestion in the rest of the document.
        if let Some(reason) = self.gate_local(
            request.field_kind,
            request.app_id.as_deref(),
            &request.text_before,
            request.context.as_deref(),
        ) {
            self.stats.blocked_events += 1;
            return Prediction {
                suggestions: Vec::new(),
                delay_ms,
                blocked: Some(reason),
                max_words,
            };
        }

        // Earlier text in the same field is prepended for the statistical
        // passes. The editor still owns correction targeting: grammar edits and
        // the completion prefix always come from `text_before`.
        let combined = match request.context.as_deref() {
            Some(prefix) if !prefix.is_empty() => {
                format!("{prefix}{}", request.text_before)
            }
            _ => request.text_before.clone(),
        };

        let mut suggestions: Vec<Suggestion> = Vec::new();

        // A grammar slip can be fixed as soon as the offending word is complete,
        // with or without a trailing space. Edits cover whole tokens only, so a
        // half-written word is never matched and never rewritten.
        {
            let mut edits = crate::grammar::local_edits(&request.text_before);
            // Nearest the caret first: that is where the writer is looking.
            edits.sort_by(|a, b| b.end.cmp(&a.end));
            let total_chars = request.text_before.chars().count();
            for edit in edits {
                if edit.start > request.text_before.len()
                    || edit.end > request.text_before.len()
                    || !request.text_before.is_char_boundary(edit.start)
                    || !request.text_before.is_char_boundary(edit.end)
                {
                    continue;
                }
                let start_chars = request.text_before[..edit.start].chars().count();
                suggestions.push(Suggestion {
                    text: format!("{}{}", edit.replacement, &request.text_before[edit.end..]),
                    kind: SuggestionKind::Correction,
                    confidence: 0.95,
                    replace_chars: total_chars.saturating_sub(start_chars),
                });
            }
        }

        if let Some(prefix) = tokenizer::current_prefix(&request.text_before) {
            if prefix.chars().count() >= 2 {
                let context_text = &combined[..combined.len() - prefix.len()];
                let context = tokenizer::last_words(context_text, 12);
                if let Some(fix) = self.predictor.spellfix(&prefix, &context) {
                    let typed_len = prefix.chars().count();
                    let fixed_len = fix.text.chars().count();
                    // A fix for a word that is still being typed may complete it
                    // ("markt" → "market"), or correct a plausible typo that
                    // keeps the first letter ("recieve" → "receive"). It must
                    // never shorten the word ("show" → "how" would delete a
                    // character just typed) or turn a short fragment into a
                    // different word ("sho" → "who"). Finished words are still
                    // corrected after a space and by the review shortcut.
                    let same_start = prefix
                        .chars()
                        .next()
                        .zip(fix.text.chars().next())
                        .is_some_and(|(typed, fixed)| typed.eq_ignore_ascii_case(&fixed));
                    let allowed = fixed_len > typed_len || (typed_len >= 4 && same_start);
                    if typed_len >= 3 && allowed {
                        suggestions.push(Suggestion {
                            text: fix.text,
                            kind: SuggestionKind::Correction,
                            confidence: 0.9,
                            replace_chars: typed_len,
                        });
                    }
                }
                for candidate in self.predictor.complete(&prefix, &context, 3) {
                    suggestions.push(Suggestion {
                        text: candidate.text,
                        kind: candidate.kind,
                        confidence: 0.0,
                        replace_chars: prefix.chars().count(),
                    });
                }
            }
        } else {
            let context = tokenizer::last_words(&combined, 12);
            let capitalize = tokenizer::starts_new_sentence(&request.text_before);
            let candidates = if language == Language::Auto {
                self.predictor.next_bilingual(&context, max_words, 4)
            } else {
                self.predictor.next(&context, max_words, 4)
            };
            for candidate in candidates {
                let text = if capitalize {
                    tokenizer::capitalize(&candidate.text)
                } else {
                    candidate.text
                };
                suggestions.push(Suggestion {
                    text,
                    kind: candidate.kind,
                    confidence: 0.0,
                    replace_chars: 0,
                });
            }
        }

        if language != Language::Auto {
            suggestions.retain(|suggestion| {
                let script = suggestion
                    .text
                    .split_whitespace()
                    .map(tokenizer::script_of)
                    .find(|script| *script != tokenizer::Script::Other);
                match language {
                    Language::English => script == Some(tokenizer::Script::Latin),
                    Language::Bengali => script == Some(tokenizer::Script::Bengali),
                    Language::Auto => true,
                }
            });
        }

        // A correction is usually what the writer wants before another
        // completion. Prefer the most local correction (fewest characters
        // rewritten), so a typo in the word under the caret outranks an earlier
        // pronoun/grammar fix. The sort is stable, preserving model ranking.
        suggestions.sort_by(|left, right| {
            let left_fix = left.kind == SuggestionKind::Correction;
            let right_fix = right.kind == SuggestionKind::Correction;
            match (left_fix, right_fix) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                (true, true) => left.replace_chars.cmp(&right.replace_chars),
                (false, false) => std::cmp::Ordering::Equal,
            }
        });

        let mut seen = HashSet::new();
        suggestions.retain(|suggestion| seen.insert(suggestion.text.to_lowercase()));
        let shown = self.preferences.suggestions_shown.clamp(1, 5);
        suggestions.truncate(shown);
        for (rank, suggestion) in suggestions.iter_mut().enumerate() {
            if suggestion.confidence == 0.0 {
                suggestion.confidence = (1.0 - rank as f32 * 0.15).max(0.4);
            }
        }
        self.stats.suggestions_shown += suggestions.len() as u64;

        Prediction {
            suggestions,
            delay_ms,
            blocked: None,
            max_words,
        }
    }

    /// Lightweight same-prefix spelling check for a finished word (for example
    /// the word just before a trailing space). It applies the same privacy
    /// gate and prefix-fix rules as `predict` but skips grammar scanning,
    /// next-word ranking and suggestion sorting, so the desktop local path can
    /// repair a finished word without running the whole predictor twice.
    pub fn finish_word_fix(
        &mut self,
        request: &PredictRequest,
    ) -> Result<Option<Suggestion>, BlockReason> {
        if self.is_paused() {
            return Err(BlockReason::Paused);
        }
        if let Some(reason) = self.gate_local(
            request.field_kind,
            request.app_id.as_deref(),
            &request.text_before,
            request.context.as_deref(),
        ) {
            self.stats.blocked_events += 1;
            return Err(reason);
        }
        let Some(prefix) = tokenizer::current_prefix(&request.text_before) else {
            return Ok(None);
        };
        let typed_len = prefix.chars().count();
        if typed_len < 2 {
            return Ok(None);
        }
        let combined = match request.context.as_deref() {
            Some(context) if !context.is_empty() => {
                format!("{context}{}", request.text_before)
            }
            _ => request.text_before.clone(),
        };
        let context_text = &combined[..combined.len().saturating_sub(prefix.len())];
        let context = tokenizer::last_words(context_text, 12);
        let Some(fix) = self.predictor.spellfix(&prefix, &context) else {
            return Ok(None);
        };
        let fixed_len = fix.text.chars().count();
        let same_start = prefix
            .chars()
            .next()
            .zip(fix.text.chars().next())
            .is_some_and(|(typed, fixed)| typed.eq_ignore_ascii_case(&fixed));
        let allowed = fixed_len > typed_len || (typed_len >= 4 && same_start);
        let language = request.language.unwrap_or(self.preferences.language);
        if language != Language::Auto {
            let script = fix
                .text
                .split_whitespace()
                .map(tokenizer::script_of)
                .find(|script| *script != tokenizer::Script::Other);
            let script_ok = match language {
                Language::English => script == Some(tokenizer::Script::Latin),
                Language::Bengali => script == Some(tokenizer::Script::Bengali),
                Language::Auto => true,
            };
            if !script_ok {
                return Ok(None);
            }
        }
        if typed_len >= 3 && allowed {
            Ok(Some(Suggestion {
                text: fix.text,
                kind: SuggestionKind::Correction,
                confidence: 0.9,
                replace_chars: typed_len,
            }))
        } else {
            Ok(None)
        }
    }

    /// Produce a Tier 0 prediction, run an optional Tier 1 reranker in shadow
    /// mode, and return both the visible prediction and the shadow outcome.
    ///
    /// The reranker can only reorder candidates that Tier 0 produced; it can
    /// never inject a new suggestion. When the reranker is unavailable, exceeds
    /// its budget, or returns an empty list, the baseline is unchanged.
    pub fn predict_reranked(
        &mut self,
        request: &PredictRequest,
        reranker: &dyn Reranker,
    ) -> (Prediction, ShadowOutcome) {
        let mut prediction = self.predict(request);
        if prediction.suggestions.is_empty() {
            return (prediction, ShadowOutcome::Unavailable);
        }
        let context = match request.context.as_deref() {
            Some(prefix) if !prefix.is_empty() => format!("{prefix}{}", request.text_before),
            _ => request.text_before.clone(),
        };
        let baseline = prediction.suggestions.clone();
        let candidate = reranker.rerank(RerankRequest {
            context: &context,
            candidates: &baseline,
            budget: RuntimeBudget::default(),
        });
        let outcome = shadow_compare(&baseline, candidate.clone());
        if let Some(mut ranked) = candidate {
            // Enforce the Offer contract: a reranker may reorder, but it must
            // not invent text that Tier 0 did not offer.
            let allowed: std::collections::HashSet<String> = baseline
                .iter()
                .map(|suggestion| suggestion.text.to_lowercase())
                .collect();
            ranked.retain(|suggestion| allowed.contains(&suggestion.text.to_lowercase()));
            ranked.truncate(baseline.len());
            if ranked.len() == baseline.len() && !ranked.is_empty() {
                prediction.suggestions = ranked;
            }
        }
        (prediction, outcome)
    }

    /// Local inline corrections for an entire field/chunk: deterministic
    /// grammar span edits plus high-confidence typo fixes on whole words.
    /// Value-only positions are char offsets, sorted left-to-right, with
    /// overlapping edits dropped (grammar rules take precedence in order).
    pub fn inline_corrections(
        &self,
        text: &str,
        context: Option<&str>,
        field_kind: FieldKind,
        app_id: Option<&str>,
    ) -> Vec<TextCorrection> {
        if self.gate_local(field_kind, app_id, text, context).is_some() {
            return Vec::new();
        }
        let mut edits: Vec<(usize, usize, String, String, &'static str)> = Vec::new();
        for edit in crate::grammar::local_edits(text) {
            if edit.start >= edit.end
                || edit.end > text.len()
                || !text.is_char_boundary(edit.start)
                || !text.is_char_boundary(edit.end)
            {
                continue;
            }
            let start = text[..edit.start].chars().count();
            let end = start + text[edit.start..edit.end].chars().count();
            let original = text[edit.start..edit.end].to_string();
            if original == edit.replacement {
                continue;
            }
            edits.push((start, end, original, edit.replacement, "grammar"));
        }
        // High-confidence typo table on whole word tokens (not URLs/code/
        // identifiers: gate above already blocked code/search/url fields).
        let mut token_start = None;
        for (byte_index, ch) in text
            .char_indices()
            .chain(std::iter::once((text.len(), ' ')))
        {
            if (!ch.is_whitespace() && ch.is_alphanumeric())
                || ((ch == '\'' || ch == '\u{2019}') && token_start.is_some())
            {
                if token_start.is_none() && ch.is_alphanumeric() {
                    token_start = Some(byte_index);
                }
                continue;
            }
            if let Some(start_byte) = token_start.take() {
                if byte_index > start_byte {
                    let word = &text[start_byte..byte_index];
                    let lower = word.to_lowercase();
                    if let Some(fix) = self.predictor.spellfix_high_confidence(&lower) {
                        if fix.text.to_lowercase() != lower {
                            let start = text[..start_byte].chars().count();
                            let end = start + word.chars().count();
                            let replacement = apply_word_case(word, &fix.text);
                            let source = if self.predictor.corrections().contains_key(&lower) {
                                "learned"
                            } else {
                                "typo"
                            };
                            edits.push((start, end, word.to_string(), replacement, source));
                        }
                    }
                }
            }
        }
        let rank = |source: &str| match source {
            "learned" => 0,
            "grammar" => 1,
            _ => 2,
        };
        edits.sort_by_key(|(start, end, _, _, source)| (*start, rank(source), *end));
        let mut kept: Vec<(usize, usize, String, String, &'static str)> = Vec::new();
        for edit in edits {
            if kept.last().is_some_and(|last| edit.0 < last.1) {
                continue;
            }
            kept.push(edit);
        }
        kept.into_iter()
            .map(
                |(start, end, original, replacement, source)| TextCorrection {
                    start,
                    end,
                    original,
                    replacement,
                    source: source.into(),
                },
            )
            .collect()
    }

    /// Spelling fix for a finished word. Only explicit high-confidence typos
    /// are rewritten here; general edit-distance guessing is reserved for the
    /// live, in-progress path in `predict`.
    pub fn fix_word(&self, word: &str) -> Option<String> {
        self.predictor
            .spellfix_high_confidence(word)
            .map(|candidate| candidate.text)
    }

    /// Explicit "check this line" request (global shortcut). Unlike the live
    /// predictor this runs while a word is still being typed, applies every
    /// grammar edit and only high-confidence spelling fixes, and returns the
    /// corrected line only when something actually changed.
    ///
    /// Trailing punctuation is preserved: the fix applies to the word, never
    /// to the full stop after it. `context` is accepted for API compatibility
    /// and future style rules; the high-confidence pass does not need it.
    pub fn review_line(&self, text: &str, _context: Option<&str>) -> Option<String> {
        let mut result = text.to_string();
        let mut edits = crate::grammar::local_edits(text);
        // Apply from the end so earlier byte offsets stay valid.
        edits.sort_by(|a, b| b.start.cmp(&a.start));
        for edit in edits {
            if edit.start <= edit.end
                && edit.end <= result.len()
                && result.is_char_boundary(edit.start)
                && result.is_char_boundary(edit.end)
            {
                result.replace_range(edit.start..edit.end, &edit.replacement);
            }
        }
        let trimmed = result.trim_end();
        if !trimmed.is_empty() {
            let start = trimmed
                .char_indices()
                .rev()
                .find(|(_, ch)| ch.is_whitespace())
                .map(|(index, ch)| index + ch.len_utf8())
                .unwrap_or(0);
            let tail = &trimmed[start..];
            // Keep sentence punctuation out of the spelling comparison and
            // put it back untouched when the word is rewritten.
            let core_len = tail
                .trim_end_matches(|ch: char| {
                    matches!(
                        ch,
                        '.' | ',' | '!' | '?' | ';' | ':' | '।' | '॥' | '…' | '"' | '\''
                    )
                })
                .len();
            let word = &tail[..core_len];
            if !word.is_empty() {
                if let Some(fix) = self.predictor.spellfix_high_confidence(word) {
                    if !fix.text.eq_ignore_ascii_case(word) {
                        let end = start + word.len();
                        result.replace_range(start..end, &fix.text);
                    }
                }
            }
        }
        (result != text).then_some(result)
    }

    /// Record an accepted suggestion. `first_word_only` mirrors the
    /// Right-arrow gesture (plan §21).
    pub fn accept(&mut self, suggestion: &Suggestion, first_word_only: bool) -> Status {
        let text = if first_word_only {
            suggestion
                .text
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_string()
        } else {
            suggestion.text.clone()
        };
        if !text.is_empty() {
            let words = text.split_whitespace().count().max(1) as u64;
            self.stats.suggestions_accepted += 1;
            self.stats.words_saved += words.saturating_sub(1);
            let typed =
                (text.chars().count() as u64).saturating_sub(suggestion.replace_chars as u64);
            self.stats.keystrokes_saved += typed;
            if suggestion.kind == SuggestionKind::Correction {
                self.stats.corrections_accepted += 1;
            }
            self.predictor.observe(&text, &self.forgotten);
            self.stats.learned_words = self.predictor.counts().words.len() as u64;
        }
        let _ = self.save();
        self.status()
    }

    /// Record an explicit correction accept into the user correction memory
    /// (first tier of the correction hierarchy) and persist it.
    pub fn record_correction(&mut self, original: &str, replacement: &str) {
        if self.is_paused() {
            return;
        }
        let typed = original.trim().to_lowercase();
        let fixed = replacement.trim().to_lowercase();
        if typed.is_empty()
            || fixed.is_empty()
            || self.forgotten.contains(&typed)
            || self.forgotten.contains(&fixed)
        {
            return;
        }
        self.removed_corrections.remove(&typed);
        self.predictor.record_correction(original, replacement);
        let _ = self.save();
    }

    /// Learn from committed text the user typed themselves.
    pub fn observe(&mut self, text: &str) {
        self.observe_quiet(text);
        let _ = self.save();
    }

    /// Existing correction-memory entry for a typed word, if any.
    pub fn correction_for(&self, word: &str) -> Option<String> {
        self.predictor
            .corrections()
            .get(&word.trim().to_lowercase())
            .cloned()
    }

    /// Whether the exact lowercase word is already in the learned profile.
    pub fn is_learned_word(&self, word: &str) -> bool {
        self.predictor
            .counts()
            .words
            .contains_key(&word.trim().to_lowercase())
    }

    /// Whether an exact normalized multi-word phrase is already learned.
    pub fn is_learned_phrase(&self, phrase: &str) -> bool {
        let key = phrase
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        !key.is_empty() && self.predictor.counts().phrases.contains_key(&key)
    }

    /// Learn only new corrected units (insert-only exact-match skip). Optional
    /// validated spelling pairs are remembered in the existing correction
    /// memory; existing words, phrases and n-grams are never incremented.
    pub fn learn_corrected(
        &mut self,
        text: &str,
        skip_words: &HashSet<String>,
        skip_phrases: &HashSet<String>,
        corrections: &[(String, String)],
    ) -> bool {
        if self.is_paused() || !PrivacyPolicy::is_learnable_text(text) {
            return false;
        }
        let mut corrections_changed = false;
        for (typed, fixed) in corrections {
            let typed_key = typed.trim().to_lowercase();
            let fixed_key = fixed.trim().to_lowercase();
            let fixed_trimmed = fixed.trim();
            if typed_key.is_empty()
                || fixed_trimmed.is_empty()
                || self.forgotten.contains(&typed_key)
                || self.forgotten.contains(&fixed_key)
                || self.removed_corrections.contains(&typed_key)
                || !PrivacyPolicy::is_learnable_text(typed)
                || !PrivacyPolicy::is_learnable_text(fixed_trimmed)
            {
                continue;
            }
            let before = self.predictor.corrections().get(&typed_key).cloned();
            self.predictor.record_correction(typed, fixed_trimmed);
            if self.predictor.corrections().get(&typed_key).cloned() != before {
                corrections_changed = true;
            }
        }
        let mut blocked_phrases = skip_phrases.clone();
        blocked_phrases.extend(self.removed_phrases.iter().cloned());
        let learned =
            self.predictor
                .observe_new_only(text, &self.forgotten, skip_words, &blocked_phrases);
        if learned || corrections_changed {
            self.stats.learned_words = self.predictor.counts().words.len() as u64;
            let _ = self.save();
        }
        learned || corrections_changed
    }

    /// Insert-only learning without touching disk. Used by tests and shells
    /// that batch profile writes.
    pub fn learn_new_only_quiet(
        &mut self,
        text: &str,
        skip_words: &HashSet<String>,
        skip_phrases: &HashSet<String>,
    ) -> bool {
        let changed =
            self.predictor
                .observe_new_only(text, &self.forgotten, skip_words, skip_phrases);
        if changed {
            self.stats.learned_words = self.predictor.counts().words.len() as u64;
        }
        changed
    }

    /// Learn without touching the disk. Shells that type at keystroke speed use
    /// this and call `save` on a timer or when input finishes, so a committed
    /// word never blocks the UI thread on profile I/O.
    pub fn observe_quiet(&mut self, text: &str) {
        if self.is_paused() || !PrivacyPolicy::is_learnable_text(text) {
            return;
        }
        self.predictor.observe(text, &self.forgotten);
        self.stats.learned_words = self.predictor.counts().words.len() as u64;
    }

    /// "Forgotten stays forgotten" (plan §39).
    pub fn forget(&mut self, word: &str) {
        let word = word.trim().to_lowercase();
        if word.is_empty() {
            return;
        }
        self.forgotten.insert(word.clone());
        self.predictor.forget(&word);
        let _ = self.save();
    }

    fn reject_sensitive_learned(value: &str) -> Result<(), String> {
        if crate::privacy::PrivacyPolicy::default().contains_secret(value) {
            return Err("Sensitive-looking text cannot be stored in learned data.".into());
        }
        Ok(())
    }

    pub fn learned_data(&self, query: &str, limit: usize) -> LearnedDataView {
        let needle = query.trim().to_lowercase();
        let limit = limit.clamp(1, 500);
        let counts = self.predictor.counts();
        let mut words: Vec<LearnedWordView> = counts
            .words
            .iter()
            .filter(|(word, _)| needle.is_empty() || word.to_lowercase().contains(&needle))
            .map(|(word, count)| LearnedWordView {
                word: word.clone(),
                count: *count,
                recency: self.predictor.recency().get(word).copied().unwrap_or(0),
            })
            .collect();
        words.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.word.cmp(&b.word)));
        let mut phrases: Vec<LearnedPhraseView> = counts
            .phrases
            .iter()
            .filter(|(phrase, _)| needle.is_empty() || phrase.to_lowercase().contains(&needle))
            .map(|(phrase, count)| LearnedPhraseView {
                phrase: phrase.clone(),
                word_count: phrase.split(' ').filter(|part| !part.is_empty()).count(),
                count: *count,
            })
            .collect();
        phrases.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.phrase.cmp(&b.phrase)));
        let mut corrections: Vec<LearnedCorrectionView> = self
            .predictor
            .corrections()
            .iter()
            .filter(|(typed, fixed)| {
                needle.is_empty()
                    || typed.to_lowercase().contains(&needle)
                    || fixed.to_lowercase().contains(&needle)
            })
            .map(|(typed, replacement)| LearnedCorrectionView {
                typed: typed.clone(),
                replacement: replacement.clone(),
            })
            .collect();
        corrections.sort_by(|a, b| a.typed.cmp(&b.typed));
        let mut truncated = false;
        if words.len() > limit {
            words.truncate(limit);
            truncated = true;
        }
        if phrases.len() > limit {
            phrases.truncate(limit);
            truncated = true;
        }
        if corrections.len() > limit {
            corrections.truncate(limit);
            truncated = true;
        }
        LearnedDataView {
            summary: LearnedDataSummary {
                words: counts.words.len(),
                phrases: counts.phrases.len(),
                bigrams: counts.bigrams.len(),
                trigrams: counts.trigrams.len(),
                corrections: self.predictor.corrections().len(),
                forgotten: self.forgotten.len(),
                profile_bytes: self
                    .profile_path
                    .as_ref()
                    .and_then(|path| std::fs::metadata(path).ok())
                    .map(|metadata| metadata.len())
                    .unwrap_or(0),
            },
            words,
            phrases,
            corrections,
            profile_path: self
                .profile_path
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            truncated,
        }
    }

    pub fn update_learned_word(
        &mut self,
        original: &str,
        word: &str,
        count: u32,
    ) -> Result<(), String> {
        Self::reject_sensitive_learned(word)?;
        self.predictor.update_word(original, word, count)?;
        self.stats.learned_words = self.predictor.counts().words.len() as u64;
        let _ = self.save();
        Ok(())
    }

    pub fn remove_learned_word(
        &mut self,
        word: &str,
        forget_permanently: bool,
    ) -> Result<(), String> {
        let key = word.trim().to_string();
        if !self.predictor.counts().words.contains_key(&key) {
            return Err("That learned word no longer exists.".into());
        }
        if forget_permanently {
            self.forgotten.insert(key.to_lowercase());
            self.predictor.forget(&key);
        } else {
            self.predictor.remove_word(&key)?;
        }
        self.stats.learned_words = self.predictor.counts().words.len() as u64;
        let _ = self.save();
        Ok(())
    }

    pub fn update_learned_phrase(
        &mut self,
        original: &str,
        phrase: &str,
        count: u32,
    ) -> Result<(), String> {
        Self::reject_sensitive_learned(phrase)?;
        let old = original.trim().to_string();
        self.predictor.update_phrase(original, phrase, count)?;
        let new = phrase
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        if old != new {
            self.removed_phrases.insert(old);
            self.removed_phrases.remove(&new);
        }
        let _ = self.save();
        Ok(())
    }

    pub fn remove_learned_phrase(&mut self, phrase: &str) -> Result<(), String> {
        self.predictor.remove_phrase(phrase)?;
        self.removed_phrases.insert(phrase.trim().to_lowercase());
        let _ = self.save();
        Ok(())
    }

    pub fn update_learned_correction(
        &mut self,
        original: &str,
        typed: &str,
        replacement: &str,
    ) -> Result<(), String> {
        Self::reject_sensitive_learned(typed)?;
        Self::reject_sensitive_learned(replacement)?;
        let old = original.trim().to_lowercase();
        self.predictor
            .update_correction(original, typed, replacement)?;
        let new = typed.trim().to_lowercase();
        if old != new {
            self.removed_corrections.insert(old);
            self.removed_corrections.remove(&new);
        }
        let _ = self.save();
        Ok(())
    }

    pub fn remove_learned_correction(&mut self, typed: &str) -> Result<(), String> {
        self.predictor.remove_correction(typed)?;
        self.removed_corrections.insert(typed.trim().to_lowercase());
        let _ = self.save();
        Ok(())
    }

    pub fn clear_learned_data(&mut self, kind: &str) -> Result<(), String> {
        let existing_phrases: Vec<String> =
            self.predictor.counts().phrases.keys().cloned().collect();
        let existing_corrections: Vec<String> =
            self.predictor.corrections().keys().cloned().collect();
        self.predictor.clear_learned(kind)?;
        match kind {
            "phrases" => self.removed_phrases.extend(existing_phrases),
            "corrections" => self.removed_corrections.extend(existing_corrections),
            "all" => {
                self.forgotten.clear();
                self.removed_phrases.clear();
                self.removed_corrections.clear();
            }
            _ => {}
        }
        self.stats.learned_words = self.predictor.counts().words.len() as u64;
        let _ = self.save();
        Ok(())
    }

    pub fn disabled_apps(&self) -> Vec<String> {
        let mut apps: Vec<String> = self.disabled_apps.iter().cloned().collect();
        apps.sort();
        apps
    }

    pub fn is_app_disabled(&self, app_id: &str) -> bool {
        self.disabled_apps.contains(&app_id.trim().to_lowercase())
    }

    pub fn set_app_enabled(&mut self, app_id: &str, enabled: bool) {
        let app_id = app_id.trim().to_lowercase();
        if app_id.is_empty() {
            return;
        }
        if enabled {
            self.disabled_apps.remove(&app_id);
        } else {
            self.disabled_apps.insert(app_id);
        }
        let _ = self.save();
    }

    /// Clear the app blocklist for a shell that has its own, stricter gate.
    /// Privacy still blocks sensitive fields, apps and content on every path;
    /// this only removes the launch-workflow blocklist so an explicit
    /// "all eligible apps" choice is not vetoed twice.
    pub fn enable_all_apps(&mut self) {
        if self.disabled_apps.is_empty() {
            return;
        }
        self.disabled_apps.clear();
        let _ = self.save();
    }

    /// Restore the conservative launch-workflow blocklist. Used when a shell
    /// switches back to an explicit allow-list.
    pub fn reset_app_gate(&mut self) {
        self.disabled_apps = default_disabled_apps();
        let _ = self.save();
    }

    /// Replace the whole app gate in one save. In `all_eligible` mode `apps`
    /// is the opt-out list; otherwise it is the allow-list and the conservative
    /// launch-workflow blocklist stays in force for everything else.
    pub fn set_app_gate(&mut self, all_eligible: bool, apps: &[String]) {
        let mut disabled = if all_eligible {
            HashSet::new()
        } else {
            default_disabled_apps()
        };
        for app in apps {
            let app = app.trim().to_lowercase();
            if app.is_empty() {
                continue;
            }
            if all_eligible {
                disabled.insert(app);
            } else {
                disabled.remove(&app);
            }
        }
        self.disabled_apps = disabled;
        let _ = self.save();
    }

    pub fn status(&self) -> Status {
        Status {
            stats: self.stats.clone(),
            wpm: self.adaptive.wpm(),
            paused: self.is_paused(),
            acceptance_rate: self.stats.acceptance_rate(),
            preferences: self.preferences.clone(),
            profile_path: self
                .profile_path
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            learned_phrases: self.predictor.counts().phrases.len(),
            top_learned: self.predictor.top_phrases(8, 2),
        }
    }

    /// Build a deterministic clean-up and local grammar-repair preview. This
    /// performs no writes and no network/model call.
    pub fn preview_learned_repair(&self) -> LearnedRepairPlan {
        self.preview_learned_repair_with(None, None)
    }

    /// Dictionary-aware preview: `is_valid_word` lets the desktop shell flag
    /// out-of-vocabulary fragments against the installed local dictionary;
    /// `better_correction` can replace a wrong truncation correction with a
    /// higher-frequency suffix word.
    pub fn preview_learned_repair_with(
        &self,
        is_valid_word: Option<&dyn Fn(&str) -> bool>,
        better_correction: Option<&dyn Fn(&str, &str) -> Option<String>>,
    ) -> LearnedRepairPlan {
        let word_is_garbage = |word: &str| -> bool {
            if repair::is_garbage_word(word) {
                return true;
            }
            if let Some(valid) = is_valid_word {
                let lower = word.to_lowercase();
                if !repair::is_allowlisted_word(&lower) && !valid(&lower) {
                    return true;
                }
            }
            false
        };
        let correction_is_garbage = |typed: &str, fixed: &str| -> bool {
            if repair::is_garbage_correction(typed, fixed) {
                return true;
            }
            if let Some(valid) = is_valid_word {
                let fixed_lower = fixed.to_lowercase();
                if !repair::is_allowlisted_word(&fixed_lower) && !valid(&fixed_lower) {
                    return true;
                }
            }
            false
        };
        let mut plan = LearnedRepairPlan::default();
        let counts = self.predictor.counts();
        let mut bad_words: HashSet<String> = HashSet::new();
        for word in counts.words.keys() {
            if word_is_garbage(word) && bad_words.insert(word.clone()) {
                plan.remove_words.push(word.clone());
                plan.add_change(
                    "word",
                    "remove",
                    word.clone(),
                    None,
                    "invalid, sensitive or identifier-like word",
                );
            }
        }
        for (a, b) in counts.bigrams.keys() {
            for part in [a, b] {
                if word_is_garbage(part) && bad_words.insert(part.clone()) {
                    plan.remove_words.push(part.clone());
                    plan.add_change(
                        "word",
                        "remove",
                        part.clone(),
                        None,
                        "garbage token in learned context",
                    );
                }
            }
        }
        for (a, b, c) in counts.trigrams.keys() {
            for part in [a, b, c] {
                if word_is_garbage(part) && bad_words.insert(part.clone()) {
                    plan.remove_words.push(part.clone());
                    plan.add_change(
                        "word",
                        "remove",
                        part.clone(),
                        None,
                        "garbage token in learned context",
                    );
                }
            }
        }
        for (phrase, count) in &counts.phrases {
            let contains_bad = phrase
                .split_whitespace()
                .any(|word| bad_words.contains(word) || word_is_garbage(word));
            if repair::is_garbage_phrase(phrase) || contains_bad {
                plan.remove_phrases.push(phrase.clone());
                plan.add_change(
                    "phrase",
                    "remove",
                    phrase.clone(),
                    None,
                    if contains_bad {
                        "contains a garbage word"
                    } else {
                        "invalid, fragment or sensitive phrase"
                    },
                );
            } else {
                let mut spelling_fixed = phrase.clone();
                if let Some(better) = better_correction {
                    let mut changed = false;
                    let words: Vec<String> = phrase
                        .split_whitespace()
                        .map(|word| match better(word, word) {
                            Some(candidate) => {
                                changed = true;
                                candidate
                            }
                            None => word.to_string(),
                        })
                        .collect();
                    if changed {
                        spelling_fixed = words.join(" ");
                    }
                }
                let grammar_fixed = repair::grammar_fixed_phrase(&spelling_fixed);
                let fixed = if let Some(grammar_fixed) = grammar_fixed {
                    Some((
                        grammar_fixed,
                        if spelling_fixed != *phrase {
                            "local spelling and grammar correction"
                        } else {
                            "local grammar or spacing correction"
                        },
                    ))
                } else if spelling_fixed != *phrase && !repair::is_garbage_phrase(&spelling_fixed) {
                    Some((
                        spelling_fixed,
                        "local spelling correction from the dictionary",
                    ))
                } else {
                    None
                };
                if let Some((fixed, reason)) = fixed {
                    plan.fix_phrases.push(PhraseFix {
                        before: phrase.clone(),
                        after: fixed.clone(),
                        count: *count,
                    });
                    plan.add_change("grammar", "fix", phrase.clone(), Some(fixed), reason);
                }
            }
        }
        for (typed, fixed) in self.predictor.corrections() {
            let typed_key = typed.trim().to_lowercase();
            let fixed_key = fixed.trim().to_lowercase();
            let forgotten =
                self.forgotten.contains(&typed_key) || self.forgotten.contains(&fixed_key);
            let tombstoned = self.removed_corrections.contains(&typed_key);
            if correction_is_garbage(typed, fixed) || forgotten || tombstoned {
                plan.remove_corrections.push(typed.clone());
                plan.add_change(
                    "correction",
                    "remove",
                    format!("{typed} → {fixed}"),
                    None,
                    if forgotten {
                        "references a forgotten word"
                    } else if tombstoned {
                        "already removed correction"
                    } else {
                        "invalid, duplicate or sensitive correction"
                    },
                );
                continue;
            }
            let new_typed = typed.trim().to_lowercase();
            let mut new_fixed = fixed.trim().to_string();
            let mut reason = "normalized correction";
            if let Some(better) = better_correction {
                if let Some(candidate) = better(typed, fixed) {
                    new_fixed = candidate;
                    reason = "dictionary-corrected truncation";
                }
            }
            if new_typed != *typed || new_fixed != *fixed {
                plan.fix_corrections.push(CorrectionFix {
                    before_typed: typed.clone(),
                    after_typed: new_typed.clone(),
                    replacement: new_fixed.clone(),
                });
                plan.add_change(
                    "correction",
                    "fix",
                    format!("{typed} → {fixed}"),
                    Some(format!("{new_typed} → {new_fixed}")),
                    reason,
                );
            }
        }
        for word in &self.forgotten {
            if word_is_garbage(word) {
                plan.remove_forgotten.push(word.clone());
                plan.add_change(
                    "forgotten",
                    "remove",
                    word.clone(),
                    None,
                    "garbage forgotten entry",
                );
            }
        }
        let removed_words: HashSet<&String> = plan.remove_words.iter().collect();
        plan.pruned_recency = self
            .predictor
            .recency()
            .keys()
            .filter(|word| !counts.words.contains_key(*word) || removed_words.contains(word))
            .count();
        plan
    }

    /// Apply a previously previewed repair plan atomically. Returns counts for
    /// the UI and never partially saves on error.
    pub fn apply_learned_repair(
        &mut self,
        plan: &LearnedRepairPlan,
    ) -> Result<LearnedRepairResult, String> {
        if plan.is_empty() {
            return Ok(LearnedRepairResult::default());
        }
        let mut result = LearnedRepairResult::default();
        let mut changed = false;

        for word in &plan.remove_words {
            if self.predictor.counts().words.contains_key(word) {
                if self.predictor.remove_word(word).is_ok() {
                    result.removed_words += 1;
                    changed = true;
                }
            }
            self.predictor.remove_ngrams_for(word);
        }

        let removed_phrases: HashSet<String> = plan
            .remove_phrases
            .iter()
            .cloned()
            .chain(plan.fix_phrases.iter().map(|fix| fix.before.clone()))
            .collect();
        let mut existed_phrases: HashSet<String> = HashSet::new();
        for phrase in &removed_phrases {
            if self.predictor.remove_phrase_raw(phrase) {
                existed_phrases.insert(phrase.clone());
                if plan.remove_phrases.contains(phrase) {
                    result.removed_phrases += 1;
                }
                changed = true;
            }
            if self.removed_phrases.insert(phrase.clone()) {
                changed = true;
            }
        }
        let mut phrase_inserts: Vec<(String, u32)> = Vec::new();
        for fix in &plan.fix_phrases {
            if removed_phrases.contains(&fix.after)
                || repair::is_garbage_phrase(&fix.after)
                || phrase_inserts
                    .iter()
                    .any(|(phrase, _)| phrase == &fix.after)
            {
                continue;
            }
            let existing = self.predictor.phrase_count(&fix.after);
            let count = existing.unwrap_or(0).max(fix.count.max(1));
            let tombstone_cleared = self.removed_phrases.remove(&fix.after);
            let needs = existed_phrases.contains(&fix.before)
                || tombstone_cleared
                || existing != Some(count);
            if !needs {
                continue;
            }
            phrase_inserts.push((fix.after.clone(), count));
            result.fixed_phrases += 1;
            changed = true;
        }
        for (phrase, count) in phrase_inserts {
            self.predictor.insert_phrase_raw(phrase, count);
        }

        let removed_corrections: HashSet<String> = plan
            .remove_corrections
            .iter()
            .cloned()
            .chain(
                plan.fix_corrections
                    .iter()
                    .map(|fix| fix.before_typed.clone()),
            )
            .collect();
        let mut existed_corrections: HashSet<String> = HashSet::new();
        for typed in &removed_corrections {
            if self.predictor.remove_correction_raw(typed) {
                existed_corrections.insert(typed.clone());
                if plan.remove_corrections.contains(typed) {
                    result.removed_corrections += 1;
                }
                changed = true;
            }
            if self.removed_corrections.insert(typed.clone()) {
                changed = true;
            }
        }
        let mut correction_inserts: Vec<(String, String)> = Vec::new();
        for fix in &plan.fix_corrections {
            if plan.remove_corrections.contains(&fix.after_typed)
                || repair::is_garbage_correction(&fix.after_typed, &fix.replacement)
            {
                continue;
            }
            let existing = self.predictor.corrections().get(&fix.after_typed).cloned();
            let tombstone_cleared = self.removed_corrections.remove(&fix.after_typed);
            let needs = existed_corrections.contains(&fix.before_typed)
                || tombstone_cleared
                || existing.as_deref() != Some(fix.replacement.as_str());
            if !needs {
                continue;
            }
            correction_inserts.push((fix.after_typed.clone(), fix.replacement.clone()));
            result.fixed_corrections += 1;
            changed = true;
        }
        for (typed, fixed) in correction_inserts {
            self.predictor.insert_correction_raw(typed, fixed);
        }

        let remove_forgotten: HashSet<String> = plan
            .remove_forgotten
            .iter()
            .map(|word| word.trim().to_lowercase())
            .collect();
        let before = self.forgotten.len();
        self.forgotten
            .retain(|word| !remove_forgotten.contains(word));
        result.removed_forgotten = before.saturating_sub(self.forgotten.len());
        if result.removed_forgotten > 0 {
            changed = true;
        }

        self.predictor.prune_memory();
        result.pruned_recency = plan.pruned_recency;
        self.stats.learned_words = self.predictor.counts().words.len() as u64;
        if changed {
            self.save().map_err(|error| error.to_string())?;
        }
        result.changed = changed;
        Ok(result)
    }

    pub fn to_profile(&self) -> ProfileFile {
        let counts = self.predictor.counts();
        ProfileFile {
            version: profile::CURRENT_VERSION,
            format: profile::PROFILE_FORMAT.to_string(),
            words: counts.words.iter().map(|(k, v)| (k.clone(), *v)).collect(),
            bigrams: counts
                .bigrams
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect(),
            trigrams: counts
                .trigrams
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect(),
            phrases: counts
                .phrases
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect(),
            forgotten: self.forgotten.iter().cloned().collect(),
            corrections: self
                .predictor
                .corrections()
                .iter()
                .map(|(typed, fixed)| (typed.clone(), fixed.clone()))
                .collect(),
            removed_phrases: self.removed_phrases.iter().cloned().collect(),
            removed_corrections: self.removed_corrections.iter().cloned().collect(),
            recency: self
                .predictor
                .recency()
                .iter()
                .map(|(word, clock)| (word.clone(), *clock))
                .collect(),
            disabled_apps: self.disabled_apps.iter().cloned().collect(),
            preferences: self.preferences.clone(),
            stats: self.stats.clone(),
            updated_at_ms: now_ms(),
        }
    }

    /// Replace the in-memory profile from a verified backup/sync payload.
    /// Callers still own privacy/policy checks and must save explicitly.
    pub fn import_profile(&mut self, file: ProfileFile) {
        self.apply_profile(file);
    }

    pub fn save(&self) -> io::Result<()> {
        let Some(path) = &self.profile_path else {
            return Ok(());
        };
        if self.profile_blocked {
            return Err(io::Error::other(
                "profile could not be decrypted; refusing to overwrite it",
            ));
        }
        let bytes = profile::to_bytes(&self.to_profile())?;
        if let Some(cipher) = &self.profile_cipher {
            let encrypted = cipher
                .encrypt(&bytes)
                .map_err(|error| io::Error::other(format!("profile encryption failed: {error}")))?;
            return profile::write_atomic_bytes(path, &encrypted);
        }
        profile::write_atomic_bytes(path, &bytes)
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FieldKind;
    use std::collections::HashMap;
    use std::fs;

    fn request(text: &str) -> PredictRequest {
        PredictRequest {
            text_before: text.to_string(),
            ..Default::default()
        }
    }

    /// Byte offset of the `chars`-th character, or the end of the text.
    fn byte_at_char(text: &str, chars: usize) -> usize {
        text.char_indices()
            .nth(chars)
            .map(|(index, _)| index)
            .unwrap_or(text.len())
    }

    struct InjectingReranker;

    impl Reranker for InjectingReranker {
        fn name(&self) -> &'static str {
            "injecting-test"
        }

        fn rerank(&self, _request: RerankRequest<'_>) -> Option<Vec<Suggestion>> {
            Some(vec![Suggestion {
                text: "evil".into(),
                kind: SuggestionKind::NextWord,
                confidence: 1.0,
                replace_chars: 0,
            }])
        }
    }

    #[test]
    fn a_reranker_cannot_inject_or_drop_candidates() {
        let mut engine = Engine::new();
        engine.observe("I will get back");
        let mut baseline_engine = Engine::new();
        baseline_engine.observe("I will get back");
        let baseline = baseline_engine.predict(&request("I will get ba"));
        let (prediction, outcome) =
            engine.predict_reranked(&request("I will get ba"), &InjectingReranker);
        assert_eq!(prediction.suggestions, baseline.suggestions);
        assert!(prediction
            .suggestions
            .iter()
            .all(|suggestion| suggestion.text != "evil"));
        assert!(matches!(outcome, ShadowOutcome::Changed { .. }));
    }

    #[test]
    fn learned_data_can_be_viewed_updated_and_removed() {
        let mut engine = Engine::new();
        engine.observe("good morning friend");
        assert!(engine
            .update_learned_word("friend", "4111 1111 1111 1111", 2)
            .is_err());
        assert!(engine
            .update_learned_word("friend", "two words", 2)
            .is_err());
        assert!(engine.update_learned_word("friend", "friend2", 0).is_err());
        engine
            .update_learned_phrase("good morning friend", "good evening friend", 3)
            .unwrap();
        let view = engine.learned_data("evening", 10);
        assert_eq!(view.phrases.len(), 1);
        assert_eq!(view.phrases[0].phrase, "good evening friend");
        assert_eq!(view.phrases[0].count, 3);
        engine.remove_learned_phrase("good evening friend").unwrap();
        engine.update_learned_word("friend", "buddy", 7).unwrap();
        let view = engine.learned_data("", 100);
        assert!(view
            .words
            .iter()
            .any(|word| word.word == "buddy" && word.count == 7));
        assert!(!view.words.iter().any(|word| word.word == "friend"));
        engine.record_correction("teh", "the");
        engine
            .update_learned_correction("teh", "recieve", "receive")
            .unwrap();
        let view = engine.learned_data("recieve", 10);
        assert_eq!(view.corrections.len(), 1);
        assert_eq!(view.corrections[0].replacement, "receive");
        engine.remove_learned_correction("recieve").unwrap();
        engine.remove_learned_word("buddy", false).unwrap();
        let view = engine.learned_data("", 50);
        assert!(!view.words.iter().any(|word| word.word == "buddy"));
        assert_eq!(view.summary.phrases, 0);
        assert_eq!(view.summary.corrections, 0);
        engine.observe("hello world");
        assert!(engine.learned_data("", 50).summary.words > 0);
        engine.clear_learned_data("all").unwrap();
        let view = engine.learned_data("", 50);
        assert_eq!(view.summary.words, 0);
        assert_eq!(view.summary.phrases, 0);
    }

    struct TestCipher;

    impl ProfileCipher for TestCipher {
        fn encrypt(&self, plain: &[u8]) -> Result<Vec<u8>, String> {
            let mut out = b"TESTCIPHER:".to_vec();
            out.extend(plain.iter().map(|byte| byte ^ 0x5a));
            Ok(out)
        }

        fn decrypt(&self, stored: &[u8]) -> Result<Vec<u8>, String> {
            stored
                .strip_prefix(b"TESTCIPHER:".as_slice())
                .map(|body| body.iter().map(|byte| byte ^ 0x5a).collect())
                .ok_or_else(|| "not a test-cipher profile".to_string())
        }
    }

    #[test]
    fn profile_cipher_encrypts_saves_and_migrates_plaintext_profiles() {
        let path = std::env::temp_dir().join(format!(
            "lekhok-profile-cipher-{}-{}.json",
            std::process::id(),
            now_ms()
        ));
        let _ = fs::remove_file(&path);
        {
            let mut seed = Engine::with_profile(Some(path.clone()));
            seed.observe("alpha beta gamma");
        }
        let plain = fs::read(&path).unwrap();
        assert!(plain.starts_with(b"{"));

        let cipher: Arc<dyn ProfileCipher> = Arc::new(TestCipher);
        let loaded = Engine::with_profile_cipher(Some(path.clone()), Some(cipher));
        assert!(loaded.learned_data("alpha", 10).summary.words > 0);
        let stored = fs::read(&path).unwrap();
        assert!(stored.starts_with(b"TESTCIPHER:"));
        assert!(!stored.windows(5).any(|window| window == b"alpha"));

        let mut edited =
            Engine::with_profile_cipher(Some(path.clone()), Some(Arc::new(TestCipher)));
        assert!(edited.learned_data("beta", 10).summary.words > 0);
        edited.update_learned_word("gamma", "delta", 9).unwrap();
        let reloaded = Engine::with_profile_cipher(Some(path.clone()), Some(Arc::new(TestCipher)));
        assert!(reloaded
            .learned_data("delta", 10)
            .words
            .iter()
            .any(|word| word.word == "delta"));
        assert!(fs::read(&path).unwrap().starts_with(b"TESTCIPHER:"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn unreadable_encrypted_profile_is_not_overwritten() {
        let path = std::env::temp_dir().join(format!(
            "lekhok-profile-unreadable-{}-{}.json",
            std::process::id(),
            now_ms()
        ));
        let foreign = b"OTHER-ACCOUNT-CIPHERTEXT";
        fs::write(&path, foreign).unwrap();
        let mut engine =
            Engine::with_profile_cipher(Some(path.clone()), Some(Arc::new(TestCipher)));
        engine.observe("hello world");
        assert_eq!(fs::read(&path).unwrap(), foreign);
        assert!(engine.save().is_err());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn learned_data_edits_persist_across_profile_reload() {
        let path = std::env::temp_dir().join(format!(
            "lekhok-learned-edit-{}-{}.json",
            std::process::id(),
            now_ms()
        ));
        let _ = fs::remove_file(&path);
        {
            let mut engine = Engine::with_profile(Some(path.clone()));
            engine.observe("alpha beta gamma");
            engine
                .update_learned_phrase("alpha beta gamma", "one two three", 4)
                .unwrap();
            engine.update_learned_word("beta", "delta", 9).unwrap();
            engine.record_correction("adn", "and");
            engine
                .update_learned_correction("adn", "recieve", "receive")
                .unwrap();
            assert!(engine.learned_data("", 20).summary.profile_bytes > 0);
        }
        let reloaded = Engine::with_profile(Some(path.clone()));
        let view = reloaded.learned_data("", 50);
        assert!(view
            .words
            .iter()
            .any(|word| word.word == "delta" && word.count == 9));
        assert!(!view.words.iter().any(|word| word.word == "beta"));
        assert!(view
            .phrases
            .iter()
            .any(|phrase| phrase.phrase == "one two three"));
        assert!(view
            .corrections
            .iter()
            .any(|pair| pair.typed == "recieve" && pair.replacement == "receive"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn predicts_the_spacex_phrase() {
        let mut engine = Engine::new();
        engine.observe("SpaceX will launch an unmanned spacecraft to Mars.");
        let prediction = engine.predict(&request("SpaceX will launch an unmanned "));
        assert!(
            prediction
                .suggestions
                .iter()
                .any(|suggestion| suggestion.text.contains("spacecraft")),
            "got {:?}",
            prediction.suggestions
        );
    }

    #[test]
    fn continues_an_everyday_english_line() {
        let mut engine = Engine::new();
        engine.observe("I will send you the file.");
        let prediction = engine.predict(&request("I will send you the "));
        assert!(
            !prediction.suggestions.is_empty(),
            "expected a continuation for a common line"
        );
    }

    #[test]
    fn completes_partial_word() {
        let mut engine = Engine::new();
        engine.observe("I will get back");
        let prediction = engine.predict(&request("I will get ba"));
        let best = prediction.suggestions.first().expect("a suggestion");
        assert_eq!(best.text, "back");
        assert_eq!(best.replace_chars, 2);
    }

    #[test]
    fn corrects_typo() {
        let mut engine = Engine::new();
        let prediction = engine.predict(&request("Please recieve"));
        let best = prediction.suggestions.first().expect("a suggestion");
        assert_eq!(best.text, "receive");
        assert_eq!(best.replace_chars, 7);
    }

    #[test]
    fn blocks_password_fields() {
        let mut engine = Engine::new();
        let prediction = engine.predict(&PredictRequest {
            text_before: "secret".into(),
            field_kind: FieldKind::Password,
            ..Default::default()
        });
        assert_eq!(prediction.blocked, Some(BlockReason::SensitiveField));
        assert!(prediction.suggestions.is_empty());
    }

    #[test]
    fn learns_from_accepted_suggestion() {
        let mut engine = Engine::new();
        let suggestion = Suggestion {
            text: "quantum widget".into(),
            kind: SuggestionKind::Phrase,
            confidence: 1.0,
            replace_chars: 0,
        };
        let status = engine.accept(&suggestion, false);
        assert_eq!(status.stats.suggestions_accepted, 1);
        let prediction = engine.predict(&request("quantum "));
        assert!(prediction
            .suggestions
            .iter()
            .any(|suggestion| suggestion.text.contains("widget")));
    }

    #[test]
    fn right_arrow_accepts_one_word() {
        let mut engine = Engine::new();
        let suggestion = Suggestion {
            text: "get back to you".into(),
            kind: SuggestionKind::Phrase,
            confidence: 1.0,
            replace_chars: 0,
        };
        engine.accept(&suggestion, true);
        assert_eq!(engine.stats().words_saved, 0);
        assert_eq!(engine.stats().suggestions_accepted, 1);
    }

    #[test]
    fn pause_blocks_predictions() {
        let mut engine = Engine::new();
        engine.pause_minutes(30);
        assert!(engine.is_paused());
        let prediction = engine.predict(&request("hello "));
        assert_eq!(prediction.blocked, Some(BlockReason::Paused));
    }

    #[test]
    fn language_lock_filters_suggestions() {
        let mut engine = Engine::new();
        engine.observe("I will get back");
        let mut prefs = engine.preferences().clone();
        prefs.language = Language::English;
        engine.set_preferences(prefs);

        let bengali = engine.predict(&request("আমি "));
        assert!(
            bengali.suggestions.is_empty(),
            "English lock must hide Bengali suggestions: {:?}",
            bengali.suggestions
        );

        engine.observe("I will get back");
        let english = engine.predict(&request("I will get ba"));
        assert_eq!(
            english.suggestions.first().map(|s| s.text.as_str()),
            Some("back")
        );
    }

    #[test]
    fn bengali_suggestion() {
        let mut engine = Engine::new();
        engine.observe("আমি ভালো আছি।");
        let prediction = engine.predict(&request("আমি "));
        assert!(!prediction.suggestions.is_empty());
    }

    #[test]
    fn mid_word_fix_must_extend_the_word() {
        let mut engine = Engine::new();
        for _ in 0..12 {
            engine.observe("market");
        }
        // "markt" has a real extension, so a fix is offered while typing.
        let typo = engine.predict(&request("i went to the markt"));
        assert_eq!(
            typo.suggestions
                .first()
                .map(|suggestion| suggestion.text.as_str()),
            Some("market")
        );
        // Same-length guesses ("sho" → "who") and shortenings ("show" → "how")
        // are refused while the word is still being typed.
        let partial = engine.predict(&request("give a sho"));
        assert!(
            partial
                .suggestions
                .iter()
                .all(|suggestion| suggestion.kind != SuggestionKind::Correction),
            "no correction for an unfinished word: {:?}",
            partial.suggestions
        );
        let known = engine.predict(&request("give a show"));
        assert!(
            known
                .suggestions
                .iter()
                .all(|suggestion| suggestion.kind != SuggestionKind::Correction),
            "a known word is not a misspelling: {:?}",
            known.suggestions
        );
    }

    #[test]
    fn earlier_text_shapes_the_next_word() {
        let mut engine = Engine::new();
        engine.observe("are you doing");
        engine.observe("are you feeling");
        // "you doing" is a legitimate seed bigram, so the lone line may already
        // offer it. The point of this test is that earlier text still supplies
        // the full chain rather than suppressing it.
        let alone = engine.predict(&request("are you "));
        assert!(
            !alone.suggestions.is_empty(),
            "a known bigram should still predict"
        );
        let with_context = engine.predict(&PredictRequest {
            text_before: "are you ".into(),
            context: Some("How ".into()),
            ..Default::default()
        });
        assert!(
            with_context
                .suggestions
                .iter()
                .any(|suggestion| suggestion.text.contains("doing")
                    || suggestion.text.contains("feeling")),
            "earlier text completes the chain: {:?}",
            with_context.suggestions
        );
    }

    #[test]
    fn auto_language_offers_both_scripts_in_a_mixed_document() {
        let mut engine = Engine::new();
        engine.observe("hello world");
        engine.observe("hello আমি");
        let mut preferences = engine.preferences().clone();
        preferences.suggestions_shown = 5;
        preferences.language = Language::Auto;
        engine.set_preferences(preferences);

        let prediction = engine.predict(&request("hello "));
        assert!(
            prediction
                .suggestions
                .iter()
                .any(|suggestion| suggestion.text == "world"),
            "got {:?}",
            prediction.suggestions
        );
        assert!(
            prediction
                .suggestions
                .iter()
                .any(|suggestion| suggestion.text == "আমি"),
            "got {:?}",
            prediction.suggestions
        );
    }

    #[test]
    fn sensitive_context_blocks_prediction_and_ai_candidates() {
        let mut engine = Engine::new();
        let prediction = engine.predict(&PredictRequest {
            text_before: "I will send the ".into(),
            context: Some("Card 4111 1111 1111 1111\n".into()),
            ..Default::default()
        });
        assert_eq!(prediction.blocked, Some(BlockReason::SensitiveContent));
        assert!(prediction.suggestions.is_empty());
    }

    #[test]
    fn hex_digest_context_does_not_block_local_prediction() {
        let mut engine = Engine::new();
        let digest = "0123456789abcdef0123456789abcdef01234567\n";
        let prediction = engine.predict(&PredictRequest {
            text_before: "I will send the ".into(),
            context: Some(digest.into()),
            ..Default::default()
        });
        assert_eq!(prediction.blocked, None);
    }

    #[test]
    fn suggestion_order_is_deterministic_across_engines() {
        let request = request("The meeting is ");
        let first = Engine::new().predict(&request);
        let second = Engine::new().predict(&request);
        assert_eq!(
            first.suggestions, second.suggestions,
            "HashMap iteration must not decide ties"
        );
    }

    #[test]
    fn review_line_combines_grammar_and_spelling() {
        let engine = Engine::new();
        assert_eq!(
            engine.review_line("he dont recieve", None),
            Some("he doesn't receive".into())
        );
    }

    #[test]
    fn review_line_fixes_bengali_case_markers() {
        let engine = Engine::new();
        assert_eq!(
            engine.review_line("আমারকে দেখো", None),
            Some("আমাকে দেখো".into())
        );
        assert_eq!(engine.review_line("আমাকে দেখো", None), None);
        assert_eq!(
            engine.review_line("এখানকে আসো", None),
            Some("এখানে আসো".into())
        );
    }

    #[test]
    fn review_line_keeps_a_valid_finished_word() {
        let engine = Engine::new();
        assert_eq!(engine.review_line("She was late.", None), None);
        assert_eq!(
            engine.review_line("she dont care", None),
            Some("she doesn't care".into())
        );
        assert_eq!(
            engine.review_line("should of called", None),
            Some("should have called".into())
        );
    }

    #[test]
    fn review_line_keeps_punctuation_after_a_fix() {
        let engine = Engine::new();
        assert_eq!(
            engine.review_line("please recieve.", None),
            Some("please receive.".into())
        );
        assert_eq!(
            engine.review_line("thanks for the mesage!", None),
            Some("thanks for the message!".into())
        );
    }

    #[test]
    fn finished_words_only_use_high_confidence_fixes() {
        let engine = Engine::new();
        assert_eq!(engine.fix_word("recieve"), Some("receive".into()));
        assert_eq!(engine.fix_word("late"), None);
        assert_eq!(engine.fix_word("care"), None);
    }

    #[test]
    fn review_line_leaves_a_clean_line_alone() {
        let engine = Engine::new();
        assert_eq!(engine.review_line("I went to the office today", None), None);
    }

    #[test]
    fn finish_word_fix_matches_predict_prefix_rules() {
        let mut engine = Engine::new();
        let req = request("recieve");
        let predicted = engine.predict(&req);
        let expected = predicted
            .suggestions
            .iter()
            .find(|suggestion| suggestion.kind == SuggestionKind::Correction)
            .cloned();
        assert_eq!(engine.finish_word_fix(&req).unwrap(), expected);
        assert!(engine
            .finish_word_fix(&request("receive"))
            .unwrap()
            .is_none());
        let blocked = PredictRequest {
            text_before: "recieve".into(),
            field_kind: FieldKind::Password,
            app_id: Some("notepad".into()),
            ..Default::default()
        };
        assert!(engine.finish_word_fix(&blocked).is_err());
    }

    #[test]
    fn corrects_english_grammar() {
        let mut engine = Engine::new();
        let prediction = engine.predict(&request("he dont know "));
        let best = prediction.suggestions.first().expect("a grammar fix");
        // The edit starts after "he ", so only the tail is retyped.
        assert_eq!(best.text, "doesn't know ");
        assert_eq!(best.kind, SuggestionKind::Correction);
        assert_eq!(best.replace_chars, 10);
    }

    #[test]
    fn accepting_a_local_correction_keeps_the_prefix() {
        let mut engine = Engine::new();
        let text_before = "he dont know ";
        let prediction = engine.predict(&request(text_before));
        let best = prediction.suggestions.first().expect("a grammar fix");
        let total = text_before.chars().count();
        let keep = total - best.replace_chars;
        let result = format!(
            "{}{}",
            &text_before[..byte_at_char(text_before, keep)],
            &best.text
        );
        assert_eq!(result, "he doesn't know ");
    }

    #[test]
    fn mid_line_correction_preserves_text_before_the_edit() {
        let mut engine = Engine::new();
        let text_before = "he dont know what ";
        let prediction = engine.predict(&request(text_before));
        let best = prediction.suggestions.first().expect("a grammar fix");
        assert_eq!(best.text, "doesn't know what ");
        let total = text_before.chars().count();
        let keep = total - best.replace_chars;
        let result = format!(
            "{}{}",
            &text_before[..byte_at_char(text_before, keep)],
            &best.text
        );
        assert_eq!(result, "he doesn't know what ");
        assert!(result.starts_with("he "));
    }

    #[test]
    fn unverified_apps_are_disabled_on_a_fresh_engine() {
        let engine = Engine::new();
        for app in DEFAULT_DISABLED_APPS {
            assert!(
                engine.is_app_disabled(app),
                "unverified app {app} must ship off"
            );
        }
        // The editor's own synthetic app id is not in the desktop list.
        assert!(!engine.is_app_disabled("app.lekhok.desktop"));
    }

    #[test]
    fn a_shell_can_opt_into_all_apps_without_weakening_privacy() {
        let mut engine = Engine::new();
        engine.enable_all_apps();
        assert!(!engine.is_app_disabled("chrome"));
        assert_eq!(
            engine.gate(FieldKind::Normal, Some("chrome"), "hello "),
            None
        );
        assert_eq!(
            engine.gate(FieldKind::Password, Some("chrome"), "secret"),
            Some(BlockReason::SensitiveField)
        );
        assert_eq!(
            engine.gate(FieldKind::Normal, Some("1password"), "hello "),
            Some(BlockReason::SensitiveApp)
        );

        engine.set_app_enabled("chrome", false);
        assert!(engine.is_app_disabled("chrome"));
        engine.reset_app_gate();
        assert!(engine.is_app_disabled("chrome"));
        assert!(engine.is_app_disabled("notepad"));
    }

    #[test]
    fn a_version_1_profile_gets_the_safe_app_defaults() {
        let mut path = std::env::temp_dir();
        path.push(format!(
            "lekhok-migration-{}-{}.json",
            std::process::id(),
            now_ms()
        ));
        fs::write(
            &path,
            r#"{"version":1,"words":[["hello",3]],"disabled_apps":["slack"]}"#,
        )
        .unwrap();
        let engine = Engine::with_profile(Some(path.clone()));
        let _ = fs::remove_file(&path);
        for app in DEFAULT_DISABLED_APPS {
            assert!(engine.is_app_disabled(app), "migration must disable {app}");
        }
    }

    #[test]
    fn the_gate_refuses_a_disabled_app_and_a_password_field() {
        let engine = Engine::new();
        assert_eq!(
            engine.gate(FieldKind::Normal, Some("chrome"), "hello "),
            Some(BlockReason::AppDisabled)
        );
        assert_eq!(
            engine.gate(FieldKind::Password, Some("app.lekhok.desktop"), "secret"),
            Some(BlockReason::SensitiveField)
        );
        assert_eq!(
            engine.gate(FieldKind::Search, Some("app.lekhok.desktop"), "hello "),
            Some(BlockReason::SensitiveField)
        );
    }

    #[test]
    fn disabled_app_is_blocked_until_it_is_enabled_again() {
        let mut engine = Engine::new();
        engine.set_app_enabled("com.example.editor", false);
        let prediction = engine.predict(&PredictRequest {
            text_before: "Let me know if you ".into(),
            app_id: Some(" COM.Example.Editor ".into()),
            field_kind: FieldKind::Normal,
            ..Default::default()
        });
        assert_eq!(prediction.blocked, Some(BlockReason::AppDisabled));
        assert!(prediction.suggestions.is_empty());
        assert_eq!(engine.stats().blocked_events, 1);

        engine.set_app_enabled("com.example.editor", true);
        engine.observe("Let me know if you need");
        let prediction = engine.predict(&PredictRequest {
            text_before: "Let me know if you ".into(),
            app_id: Some("com.example.editor".into()),
            field_kind: FieldKind::Normal,
            ..Default::default()
        });
        assert_eq!(prediction.blocked, None);
        assert!(!prediction.suggestions.is_empty());
    }

    #[test]
    fn corrects_bengali_grammar() {
        let mut engine = Engine::new();
        let prediction = engine.predict(&request("আমারকে একটা কথা বলুন "));
        let best = prediction.suggestions.first().expect("a grammar fix");
        assert_eq!(best.text, "আমাকে একটা কথা বলুন ");
        assert_eq!(best.kind, SuggestionKind::Correction);
    }

    #[test]
    fn continues_a_bengali_line() {
        let mut engine = Engine::new();
        engine.observe("আমি আজ অফিসে যাব।");
        let prediction = engine.predict(&PredictRequest {
            text_before: "আমি আজ ".into(),
            language: Some(Language::Bengali),
            ..Default::default()
        });
        let best = prediction
            .suggestions
            .first()
            .expect("a Bengali continuation");
        assert!(best
            .text
            .chars()
            .any(|ch| ('\u{0980}'..='\u{09FF}').contains(&ch)));
        assert_eq!(best.replace_chars, 0);
        assert!(matches!(
            best.kind,
            SuggestionKind::Phrase | SuggestionKind::Sentence | SuggestionKind::NextWord
        ));
    }

    #[test]
    fn corrects_a_bengali_typo() {
        let mut engine = Engine::new();
        let prediction = engine.predict(&PredictRequest {
            text_before: "আমি ধন্নবাদ".into(),
            language: Some(Language::Bengali),
            ..Default::default()
        });
        let best = prediction.suggestions.first().expect("a correction");
        assert_eq!(best.text, "ধন্যবাদ");
        assert_eq!(best.kind, SuggestionKind::Correction);
        assert_eq!(best.replace_chars, "ধন্নবাদ".chars().count());
    }

    #[test]
    fn inline_corrections_return_spans_for_grammar_and_typos() {
        let mut engine = Engine::new();
        engine.enable_all_apps();
        let fixes = engine.inline_corrections(
            "teh 猫 he dont know",
            None,
            FieldKind::Normal,
            Some("notepad"),
        );
        assert!(
            fixes
                .iter()
                .any(|fix| fix.original == "teh" && fix.replacement == "the"),
            "got {fixes:?}"
        );
        assert!(
            fixes
                .iter()
                .any(|fix| fix.original == "dont" && fix.replacement == "doesn't"),
            "got {fixes:?}"
        );
        for fix in &fixes {
            let cps: Vec<char> = "teh 猫 he dont know".chars().collect();
            let original: String = cps[fix.start..fix.end].iter().collect();
            assert_eq!(original, fix.original);
            assert!(fix.source == "grammar" || fix.source == "typo");
        }
        // Sensitive/blocked fields stay silent.
        assert!(engine
            .inline_corrections("teh cat", None, FieldKind::Password, Some("notepad"))
            .is_empty());
    }

    #[test]
    fn inline_corrections_prefer_user_correction_memory() {
        let mut engine = Engine::new();
        engine.enable_all_apps();
        engine.record_correction("helo", "hallo");
        let fixes =
            engine.inline_corrections("helo world", None, FieldKind::Normal, Some("notepad"));
        let fix = fixes
            .iter()
            .find(|fix| fix.original == "helo")
            .unwrap_or_else(|| panic!("got {fixes:?}"));
        assert_eq!(fix.replacement, "hallo");
        assert_eq!(fix.source, "learned");
    }

    #[test]
    fn corrects_a_typo_after_a_finished_word() {
        let mut engine = Engine::new();
        for _ in 0..12 {
            engine.observe("name");
        }
        // No continuation exists for this line, so the correction of the word
        // before the space has to be the suggestion.
        let prediction = engine.predict(&request("whate is you neme"));
        assert!(prediction
            .suggestions
            .iter()
            .any(|suggestion| suggestion.kind == SuggestionKind::Correction
                && suggestion.text == "name"));
    }

    #[test]
    fn insert_only_learning_skips_exact_existing_and_dictionary_words() {
        let mut engine = Engine::new();
        let none = HashSet::new();
        let no_phrases = HashSet::new();
        assert!(engine.learn_new_only_quiet("wrold acme wrold", &none, &no_phrases));
        let after_first = engine.to_profile();
        let words: HashMap<String, u32> = after_first.words.iter().cloned().collect();
        assert_eq!(words.get("wrold"), Some(&1));
        assert_eq!(words.get("acme"), Some(&1));

        // Repeating existing words/phrases never increments counts.
        assert!(!engine.learn_new_only_quiet("wrold acme wrold", &none, &no_phrases));
        let after_repeat = engine.to_profile();
        assert_eq!(after_repeat.words, after_first.words);
        assert_eq!(after_repeat.phrases, after_first.phrases);

        // Exact local-dictionary words are skipped from unigram learning, but a
        // brand-new phrase/context around them can still be stored once.
        let mut skip = HashSet::new();
        skip.insert("hello".to_string());
        assert!(engine.learn_new_only_quiet("hello unique", &skip, &no_phrases));
        let profile = engine.to_profile();
        let words: HashMap<String, u32> = profile.words.iter().cloned().collect();
        assert!(!words.contains_key("hello"));
        assert_eq!(words.get("unique"), Some(&1));
        assert!(profile
            .phrases
            .iter()
            .any(|(phrase, _)| phrase == "hello unique"));
        let mut skip_phrases = HashSet::new();
        skip_phrases.insert("hello unique".to_string());
        assert!(engine.learn_new_only_quiet("hello unique again", &skip, &skip_phrases));
        let profile = engine.to_profile();
        assert_eq!(
            profile
                .phrases
                .iter()
                .filter(|(phrase, _)| phrase == "hello unique")
                .count(),
            1
        );
        assert!(profile
            .phrases
            .iter()
            .any(|(phrase, _)| phrase == "hello unique again"));
    }

    #[test]
    fn learn_corrected_caches_pairs_and_respects_forgotten() {
        let mut engine = Engine::new();
        engine.observe("teh");
        engine.forget("teh");
        let changed = engine.learn_corrected(
            "The report is ready.",
            &HashSet::new(),
            &HashSet::new(),
            &[
                ("teh".to_string(), "The".to_string()),
                ("recieve".to_string(), "receive".to_string()),
            ],
        );
        assert!(changed);
        assert_eq!(engine.correction_for("teh"), None);
        assert_eq!(
            engine.correction_for("recieve"),
            Some("receive".to_string())
        );
        let profile = engine.to_profile();
        let words: HashMap<String, u32> = profile.words.iter().cloned().collect();
        assert_eq!(words.get("report"), Some(&1));
        // Preserve the exact "forgotten stays forgotten" rule.
        assert!(!words.contains_key("teh"));
        // A second identical corrected commit adds nothing.
        assert!(!engine.learn_corrected(
            "The report is ready.",
            &HashSet::new(),
            &HashSet::new(),
            &[]
        ));
        // Explicit correction accept also respects a forbidden word.
        engine.record_correction("teh", "the");
        assert_eq!(engine.correction_for("teh"), None);
    }

    #[test]
    fn learned_repair_previews_and_applies_garbage_cleanup_and_grammar() {
        let mut engine = Engine::new();
        engine.observe("hello world");
        engine
            .predictor
            .counts_mut()
            .words
            .insert("https://example.com".into(), 1);
        engine
            .predictor
            .counts_mut()
            .words
            .insert("4111111111111111".into(), 1);
        engine
            .predictor
            .counts_mut()
            .phrases
            .insert("the the report is ready".into(), 1);
        engine
            .predictor
            .counts_mut()
            .phrases
            .insert("see https://example.com now".into(), 1);
        engine
            .predictor
            .insert_correction_raw("https://x.test".into(), "x".into());
        let plan = engine.preview_learned_repair();
        assert!(plan
            .remove_words
            .iter()
            .any(|word| word == "https://example.com"));
        assert!(plan
            .remove_words
            .iter()
            .any(|word| word == "4111111111111111"));
        assert!(plan
            .remove_phrases
            .iter()
            .any(|phrase| phrase == "see https://example.com now"));
        assert!(plan.fix_phrases.iter().any(|fix| {
            fix.before == "the the report is ready" && fix.after == "the report is ready"
        }));
        assert!(plan
            .remove_corrections
            .iter()
            .any(|typed| typed == "https://x.test"));
        let result = engine.apply_learned_repair(&plan).expect("apply repair");
        assert!(result.changed);
        assert!(engine.preview_learned_repair().is_empty());
        assert!(!engine
            .predictor
            .counts()
            .words
            .contains_key("https://example.com"));
        assert!(!engine
            .predictor
            .counts()
            .phrases
            .contains_key("see https://example.com now"));
        assert!(engine
            .predictor
            .counts()
            .phrases
            .contains_key("the report is ready"));
        assert!(!engine
            .predictor
            .corrections()
            .contains_key("https://x.test"));
        assert!(engine
            .removed_phrases
            .contains("see https://example.com now"));
        assert!(engine.removed_phrases.contains("the the report is ready"));
        let profile = engine.to_profile();
        assert_eq!(profile.version, profile::CURRENT_VERSION);
        assert!(profile
            .removed_phrases
            .iter()
            .any(|phrase| phrase == "see https://example.com now"));
        assert!(profile
            .removed_corrections
            .iter()
            .any(|typed| typed == "https://x.test"));
        assert_eq!(engine.apply_learned_repair(&plan).unwrap().changed, false);
    }

    #[test]
    fn learned_repair_applies_same_typed_correction_fix_without_dropping_it() {
        let mut engine = Engine::new();
        engine
            .predictor
            .insert_correction_raw("hich".into(), "high".into());
        engine
            .predictor
            .insert_correction_raw("llowing".into(), "allowing".into());
        engine
            .predictor
            .insert_phrase_raw("raft sentence needs friendly rephrasing".into(), 1);
        let valid = |word: &str| {
            matches!(
                word,
                "hich"
                    | "high"
                    | "which"
                    | "llowing"
                    | "allowing"
                    | "following"
                    | "raft"
                    | "draft"
                    | "sentence"
                    | "needs"
                    | "friendly"
                    | "rephrasing"
            )
        };
        let better = |typed: &str, fixed: &str| match (typed, fixed) {
            ("hich", "high") => Some("which".to_string()),
            ("raft", "raft") => Some("draft".to_string()),
            _ => None,
        };
        let plan = engine.preview_learned_repair_with(Some(&valid), Some(&better));
        assert!(plan.fix_corrections.iter().any(|fix| {
            fix.before_typed == "hich" && fix.after_typed == "hich" && fix.replacement == "which"
        }));
        assert!(plan.fix_phrases.iter().any(|fix| {
            fix.before == "raft sentence needs friendly rephrasing"
                && fix.after == "draft sentence needs friendly rephrasing"
        }));
        let result = engine.apply_learned_repair(&plan).unwrap();
        assert_eq!(result.fixed_corrections, 1);
        assert_eq!(result.fixed_phrases, 1);
        assert_eq!(engine.correction_for("hich"), Some("which".to_string()));
        assert_eq!(
            engine.correction_for("llowing"),
            Some("allowing".to_string())
        );
        assert!(engine
            .predictor
            .counts()
            .phrases
            .contains_key("draft sentence needs friendly rephrasing"));
    }

    #[test]
    fn pause_stops_learning_and_shared_privacy_guard_blocks_secrets() {
        let mut engine = Engine::new();
        engine.pause_minutes(30);
        engine.observe("hello world");
        assert!(engine.predictor.counts().words.is_empty());
        engine.resume();
        engine.observe("hello world");
        assert!(engine.predictor.counts().words.contains_key("hello"));
        engine.observe("mail me at person@example.com");
        assert!(!engine
            .predictor
            .counts()
            .words
            .contains_key("person@example.com"));
    }
}
