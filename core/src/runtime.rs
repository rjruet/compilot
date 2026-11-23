//! Tier 1/2 model runtime boundary.
//!
//! The deterministic Tier 0 engine is always available. A neural tier may
//! rerank its candidates, but it must be able to run in shadow mode first: the
//! writer sees exactly the baseline offer while the candidate result is
//! recorded for comparison. This module defines that contract without pulling
//! in a model runtime; concrete backends (llama.cpp, ORT, Core ML, NNAPI) plug
//! in behind `Reranker`.
//!
//! Everything here is pure and offline.

use crate::model::Suggestion;
use serde::{Deserialize, Serialize};

/// Concrete model backend. `None` means Tier 0 only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Backend {
    None,
    LlamaCpp,
    Ort,
    CoreMl,
    Nnapi,
}

/// Budget a reranker must respect. The shell can lower these for low-RAM or
/// battery-sensitive devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeBudget {
    pub max_ms: u32,
    pub max_memory_mb: u32,
}

impl Default for RuntimeBudget {
    fn default() -> Self {
        Self {
            max_ms: 40,
            max_memory_mb: 250,
        }
    }
}

/// One rerank request. The reranker must not mutate the baseline candidates;
/// it returns its own ranked list or `None` when it cannot run within budget.
#[derive(Debug, Clone, Copy)]
pub struct RerankRequest<'a> {
    pub context: &'a str,
    pub candidates: &'a [Suggestion],
    pub budget: RuntimeBudget,
}

/// A neural or heuristic reranker behind the Tier 0 engine.
pub trait Reranker: Send + Sync {
    fn name(&self) -> &'static str;
    fn rerank(&self, request: RerankRequest<'_>) -> Option<Vec<Suggestion>>;
}

/// The identity reranker, used when no model is installed.
#[derive(Debug, Default)]
pub struct NoopReranker;

impl Reranker for NoopReranker {
    fn name(&self) -> &'static str {
        "none"
    }

    fn rerank(&self, _request: RerankRequest<'_>) -> Option<Vec<Suggestion>> {
        None
    }
}

/// What shadow mode observed. `Changed` never means the UI changed: shadow
/// mode always keeps the baseline offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShadowOutcome {
    Unavailable,
    Same,
    Changed {
        baseline: usize,
        candidate: usize,
        changed: usize,
    },
}

/// Compare a candidate ranking with the baseline without applying it. The
/// candidate must already have been produced by `Reranker::rerank`.
pub fn shadow_compare(
    baseline: &[Suggestion],
    candidate: Option<Vec<Suggestion>>,
) -> ShadowOutcome {
    let Some(candidate) = candidate else {
        return ShadowOutcome::Unavailable;
    };
    let changed = baseline
        .iter()
        .zip(candidate.iter())
        .filter(|(left, right)| left.text != right.text || left.kind != right.kind)
        .count()
        + baseline.len().abs_diff(candidate.len());
    if changed == 0 {
        ShadowOutcome::Same
    } else {
        ShadowOutcome::Changed {
            baseline: baseline.len(),
            candidate: candidate.len(),
            changed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SuggestionKind;

    fn suggestion(text: &str) -> Suggestion {
        Suggestion {
            text: text.to_string(),
            kind: SuggestionKind::WordCompletion,
            confidence: 0.5,
            replace_chars: 0,
        }
    }

    struct ReverseReranker;

    impl Reranker for ReverseReranker {
        fn name(&self) -> &'static str {
            "reverse-test"
        }

        fn rerank(&self, request: RerankRequest<'_>) -> Option<Vec<Suggestion>> {
            let mut ranked = request.candidates.to_vec();
            ranked.reverse();
            Some(ranked)
        }
    }

    #[test]
    fn noop_reranker_is_identity() {
        let reranker = NoopReranker;
        assert_eq!(reranker.name(), "none");
        assert!(reranker
            .rerank(RerankRequest {
                context: "hello ",
                candidates: &[suggestion("world")],
                budget: RuntimeBudget::default(),
            })
            .is_none());
    }

    #[test]
    fn shadow_mode_records_a_difference_without_changing_the_baseline() {
        let baseline = vec![suggestion("back"), suggestion("bad")];
        let candidate = ReverseReranker.rerank(RerankRequest {
            context: "I will get ba",
            candidates: &baseline,
            budget: RuntimeBudget::default(),
        });
        let outcome = shadow_compare(&baseline, candidate);
        assert_eq!(
            outcome,
            ShadowOutcome::Changed {
                baseline: 2,
                candidate: 2,
                changed: 2,
            }
        );
        assert_eq!(baseline[0].text, "back");
        assert_eq!(baseline[1].text, "bad");
    }

    #[test]
    fn shadow_mode_reports_same_and_unavailable() {
        let baseline = vec![suggestion("back")];
        assert_eq!(
            shadow_compare(&baseline, Some(baseline.clone())),
            ShadowOutcome::Same
        );
        assert_eq!(shadow_compare(&baseline, None), ShadowOutcome::Unavailable);
    }

    #[test]
    fn budget_is_explicit() {
        let budget = RuntimeBudget {
            max_ms: 15,
            max_memory_mb: 64,
        };
        assert_eq!(budget.max_ms, 15);
        assert_eq!(RuntimeBudget::default().max_memory_mb, 250);
    }
}
