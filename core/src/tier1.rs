//! Tier 1 linear reranker: the first concrete model behind `runtime::Reranker`.
//!
//! This is not a transformer and it does not claim a neural accuracy jump. It
//! is a checked-in, checksum-verifiable feature model that reranks Tier 0
//! candidates using context overlap, prefix agreement, script agreement,
//! repetition, length and the baseline rank. It exists so the model lifecycle,
//! shadow mode, ablation harness, and rollback path are real before a larger
//! backend is wired in.
//!
//! The asset is pure JSON and the inference is pure Rust, so desktop, Android,
//! and the TSF service can all run the same ranking with no network.

use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::langpack;
use crate::model::{Suggestion, SuggestionKind};
use crate::runtime::{RerankRequest, Reranker};

/// Weights for the linear feature model. Keeping every feature explicit makes
/// shadow disagreements explainable.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinearWeights {
    pub bias: f32,
    pub prior: f32,
    pub context_overlap: f32,
    pub prefix_similarity: f32,
    pub script_match: f32,
    pub length: f32,
    pub confidence: f32,
    pub repetition: f32,
    pub sentence: f32,
    pub correction: f32,
}

#[derive(Debug, Clone, Deserialize)]
struct ModelFile {
    schema: String,
    version: u32,
    #[serde(default = "default_min_margin")]
    min_margin: f32,
    weights: LinearWeights,
}

fn default_min_margin() -> f32 {
    10.0
}

/// A loaded Tier 1 model.
#[derive(Debug, Clone)]
pub struct Tier1Reranker {
    model_version: u32,
    min_margin: f32,
    weights: LinearWeights,
}

impl Tier1Reranker {
    pub fn from_json(json: &str) -> Result<Self, String> {
        let file: ModelFile =
            serde_json::from_str(json).map_err(|error| format!("tier1 model JSON: {error}"))?;
        if file.schema != "lekhok.tier1.linear.v1" {
            return Err(format!("unsupported tier1 schema {:?}", file.schema));
        }
        if file.version == 0 {
            return Err("tier1 model version must be positive".into());
        }
        for (name, value) in [
            ("bias", file.weights.bias),
            ("prior", file.weights.prior),
            ("contextOverlap", file.weights.context_overlap),
            ("prefixSimilarity", file.weights.prefix_similarity),
            ("scriptMatch", file.weights.script_match),
            ("length", file.weights.length),
            ("confidence", file.weights.confidence),
            ("repetition", file.weights.repetition),
            ("sentence", file.weights.sentence),
            ("correction", file.weights.correction),
        ] {
            if !value.is_finite() {
                return Err(format!("tier1 weight {name} is not finite"));
            }
        }
        if !file.min_margin.is_finite() || file.min_margin < 0.0 {
            return Err("tier1 minMargin must be finite and non-negative".into());
        }
        Ok(Self {
            model_version: file.version,
            min_margin: file.min_margin,
            weights: file.weights,
        })
    }

    /// The bundled model. A missing or malformed asset is a build error in the
    /// test suite, not a silent Tier 0 fallback.
    pub fn bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../models/tier1-linear-v1.json"))
    }

    pub fn model_version(&self) -> u32 {
        self.model_version
    }

    pub fn weights(&self) -> LinearWeights {
        self.weights
    }

    fn score(&self, context: &str, suggestion: &Suggestion, rank: usize) -> f32 {
        let words: Vec<&str> = context.split_whitespace().collect();
        let recent: Vec<String> = words
            .iter()
            .rev()
            .take(8)
            .map(|word| normalize_word(word))
            .filter(|word| !word.is_empty())
            .collect();
        let candidate_words: Vec<String> = suggestion
            .text
            .split_whitespace()
            .map(normalize_word)
            .filter(|word| !word.is_empty())
            .collect();
        let first = candidate_words.first().cloned().unwrap_or_default();

        let overlap = if candidate_words.is_empty() {
            0.0
        } else {
            candidate_words
                .iter()
                .filter(|word| recent.contains(word))
                .count() as f32
                / candidate_words.len() as f32
        };
        let repetition = if !first.is_empty() && recent.contains(&first) {
            1.0
        } else {
            0.0
        };
        let prefix = words
            .last()
            .map(|word| normalize_word(word))
            .filter(|_| !context.ends_with(char::is_whitespace))
            .unwrap_or_default();
        let prefix_similarity = if prefix.is_empty() || first.is_empty() {
            0.0
        } else {
            let prefix_chars: Vec<char> = prefix.chars().collect();
            let candidate_chars: Vec<char> = first.chars().collect();
            let shared = prefix_chars
                .iter()
                .zip(candidate_chars.iter())
                .take_while(|(left, right)| left == right)
                .count();
            shared as f32 / prefix_chars.len() as f32
        };
        let script_match = if recent.is_empty() || first.is_empty() {
            0.0
        } else {
            let context_script = langpack::dominant_script(&recent[0]);
            let candidate_script = langpack::dominant_script(&first);
            if context_script == candidate_script {
                1.0
            } else {
                0.0
            }
        };
        let length = candidate_words.len().min(18) as f32 / 18.0;
        let sentence = if suggestion.kind == SuggestionKind::Sentence {
            1.0
        } else {
            0.0
        };
        let correction = if suggestion.kind == SuggestionKind::Correction {
            1.0
        } else {
            0.0
        };
        let prior = 1.0 / (rank as f32 + 1.0);

        self.weights.bias
            + self.weights.prior * prior
            + self.weights.context_overlap * overlap
            + self.weights.prefix_similarity * prefix_similarity
            + self.weights.script_match * script_match
            + self.weights.length * length
            + self.weights.confidence * suggestion.confidence
            + self.weights.repetition * repetition
            + self.weights.sentence * sentence
            + self.weights.correction * correction
    }
}

fn normalize_word(word: &str) -> String {
    word.trim_matches(|ch: char| !ch.is_alphanumeric())
        .to_lowercase()
}

impl Tier1Reranker {
    /// Rank candidates without deciding whether to promote them. Shadow mode
    /// uses this to compare rankings; the visible path uses `rerank`.
    pub fn rank(
        &self,
        context: &str,
        candidates: &[Suggestion],
        budget_ms: u32,
    ) -> Option<Vec<Suggestion>> {
        if candidates.is_empty() {
            return Some(Vec::new());
        }
        let started = Instant::now();
        let mut ranked: Vec<(usize, f32, Suggestion)> = candidates
            .iter()
            .enumerate()
            .map(|(rank, suggestion)| {
                let score = self.score(context, suggestion, rank);
                let mut copy = suggestion.clone();
                // Keep the range valid and monotonic so a shell can still sort
                // or display confidence without knowing the model.
                copy.confidence = 1.0 / (1.0 + (-score).exp());
                (rank, score, copy)
            })
            .collect();
        ranked.sort_by(|left, right| {
            right
                .1
                .partial_cmp(&left.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left.0.cmp(&right.0))
                .then_with(|| left.2.text.cmp(&right.2.text))
        });
        if started.elapsed().as_millis() as u32 > budget_ms {
            return None;
        }
        Some(
            ranked
                .into_iter()
                .map(|(_, _, suggestion)| suggestion)
                .collect(),
        )
    }
}

impl Reranker for Tier1Reranker {
    fn name(&self) -> &'static str {
        "tier1-linear"
    }

    fn rerank(&self, request: RerankRequest<'_>) -> Option<Vec<Suggestion>> {
        if request.candidates.is_empty() {
            return Some(Vec::new());
        }
        let ranked = self.rank(request.context, request.candidates, request.budget.max_ms)?;
        // Conservative promotion: a model that has not been trained on the
        // frozen split must not move the baseline at all. The default margin is
        // deliberately unreachable; a trained asset may lower it.
        let baseline_score = self.score(request.context, &request.candidates[0], 0);
        let promotes = ranked
            .first()
            .map(|suggestion| {
                suggestion.text != request.candidates[0].text
                    && self.score(request.context, suggestion, 0) - baseline_score
                        >= self.min_margin
            })
            .unwrap_or(false);
        if !promotes {
            return Some(request.candidates.to_vec());
        }
        Some(ranked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{shadow_compare, RuntimeBudget, ShadowOutcome};

    fn suggestion(text: &str, kind: SuggestionKind) -> Suggestion {
        Suggestion {
            text: text.into(),
            kind,
            confidence: 0.5,
            replace_chars: 0,
        }
    }

    #[test]
    fn bundled_model_parses() {
        let model = Tier1Reranker::bundled().expect("bundled tier1 model");
        assert_eq!(model.model_version(), 1);
        assert_eq!(model.name(), "tier1-linear");
    }

    #[test]
    fn malformed_models_are_rejected() {
        assert!(Tier1Reranker::from_json("{}").is_err());
        let bad = r#"{"schema":"other","version":1,"weights":{"bias":0,"prior":0,"contextOverlap":0,"prefixSimilarity":0,"scriptMatch":0,"length":0,"confidence":0,"repetition":0,"sentence":0,"correction":0}}"#;
        assert!(Tier1Reranker::from_json(bad).is_err());
    }

    #[test]
    fn context_overlap_outranks_the_baseline_prior_in_shadow_ranking() {
        let model = Tier1Reranker::bundled().unwrap();
        let candidates = vec![
            suggestion("world", SuggestionKind::NextWord),
            suggestion("market", SuggestionKind::NextWord),
        ];
        let ranked = model
            .rank("we should go to the market ", &candidates, 40)
            .expect("rank");
        assert_eq!(ranked[0].text, "market");
        assert_eq!(
            shadow_compare(&candidates, Some(ranked)),
            ShadowOutcome::Changed {
                baseline: 2,
                candidate: 2,
                changed: 2,
            }
        );
    }

    #[test]
    fn prefix_agreement_wins_the_shadow_ranking() {
        let model = Tier1Reranker::bundled().unwrap();
        let candidates = vec![
            suggestion("tomorrow", SuggestionKind::NextWord),
            suggestion("the file", SuggestionKind::Phrase),
        ];
        let ranked = model.rank("please send th", &candidates, 40).expect("rank");
        assert_eq!(ranked[0].text, "the file");
    }

    #[test]
    fn untrained_promotion_is_disabled_by_the_margin() {
        let model = Tier1Reranker::bundled().unwrap();
        let candidates = vec![
            suggestion("world", SuggestionKind::NextWord),
            suggestion("market", SuggestionKind::NextWord),
        ];
        let visible = model
            .rerank(RerankRequest {
                context: "we should go to the market ",
                candidates: &candidates,
                budget: RuntimeBudget::default(),
            })
            .expect("rerank");
        assert_eq!(
            visible[0].text, "world",
            "the untrained model must not move the UI"
        );
    }

    #[test]
    fn empty_candidates_are_a_valid_result() {
        let model = Tier1Reranker::bundled().unwrap();
        let empty: Vec<Suggestion> = Vec::new();
        assert_eq!(
            model.rerank(RerankRequest {
                context: "hello",
                candidates: &empty,
                budget: RuntimeBudget::default(),
            }),
            Some(Vec::new())
        );
    }
}
