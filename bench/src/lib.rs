//! Offline evaluation harness for the Lekhok core.
//!
//! The harness is deliberately dependency-light: it links the real `Engine`,
//! loads JSONL corpora, and reports accuracy, correction quality and latency.
//! It never touches the network and never writes a user profile.
//!
//! Metric definitions live in `bench/README.md`. The short version:
//!
//! * **next**: a suggestion matches when it starts with an expected
//!   continuation at a word boundary. Top-1/top-3 and MRR are computed from the
//!   first matching candidate. Oracle keystroke savings are measured on the
//!   matched continuation only.
//! * **typos**: a typo case expects the correctly spelled word among
//!   `Correction` suggestions. Clean cases expect no correction at all.
//! * **grammar**: `Engine::review_line` must return the exact expected line, or
//!   `None` for clean text.
//! * **latency**: wall time of `Engine::predict` per case, reported as
//!   p50/p95/p99. Grammar review runs on demand and is measured separately.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use lekhok_core::language::{classify_text, DetectedLanguage};
use lekhok_core::{Engine, FieldKind, Language, PredictRequest, Preferences, SuggestionKind};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// On-disk report schema. Bump when a metric changes meaning.
pub const SCHEMA_VERSION: u32 = 2;

// ---------------------------------------------------------------------------
// Corpus types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NextCase {
    pub text_before: String,
    #[serde(default)]
    pub context: Option<String>,
    /// `english`, `bengali`, `auto`; omitted keeps the engine default (Auto).
    #[serde(default)]
    pub language: Option<String>,
    /// `normal`, `chat`, `email`, ...; omitted means `normal`.
    #[serde(default)]
    pub field_kind: Option<String>,
    /// Acceptable continuations. The first matching candidate wins; order
    /// does not matter.
    pub expected: Vec<String>,
    /// `seed` (default) or `heldout`; the harness reports both separately so
    /// seed-aligned regression checks cannot hide generalization quality.
    #[serde(default)]
    pub split: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypoCase {
    pub text_before: String,
    #[serde(default)]
    pub context: Option<String>,
    /// `Some(word)` expects a correction to `word` (or a completion that
    /// starts with it). `None` marks clean text where any `Correction` is a
    /// false positive.
    #[serde(default)]
    pub expected: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrammarCase {
    pub text: String,
    #[serde(default)]
    pub context: Option<String>,
    /// `Some(line)` expects `review_line` to return exactly that. `None`
    /// expects the line to be left alone.
    #[serde(default)]
    pub expected: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// One language-ID case: `expected` is one label per Unicode word in `text`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LidCase {
    pub text: String,
    pub expected: Vec<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Default, Clone)]
pub struct Corpus {
    pub next: Vec<NextCase>,
    pub typos: Vec<TypoCase>,
    pub grammar: Vec<GrammarCase>,
    pub lid: Vec<LidCase>,
    pub domains: BTreeMap<String, Vec<NextCase>>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CorpusSummary {
    pub next_cases: usize,
    pub typo_cases: usize,
    pub grammar_cases: usize,
    #[serde(default)]
    pub lid_cases: usize,
    #[serde(default)]
    pub domain_slices: usize,
    #[serde(default)]
    pub domain_cases: usize,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LidStats {
    pub cases: usize,
    pub tokens: usize,
    pub correct: usize,
    pub accuracy: f64,
    pub mixed_cases: usize,
    pub mixed_correct: usize,
    pub mixed_accuracy: f64,
}

// ---------------------------------------------------------------------------
// Report types
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NextStats {
    pub cases: usize,
    pub hits: usize,
    pub top1: f64,
    pub top3: f64,
    pub mrr: f64,
    /// Oracle keystroke savings on the expected continuation (0..1).
    pub keystroke_savings: f64,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TypoStats {
    pub cases: usize,
    pub expected_cases: usize,
    pub clean_cases: usize,
    pub clean_words: usize,
    pub true_positive: usize,
    pub false_positive: usize,
    pub false_negative: usize,
    pub precision: f64,
    pub recall: f64,
    /// False corrections offered on clean text, per 100 clean words.
    pub false_corrections_per_100_words: f64,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrammarStats {
    pub cases: usize,
    pub fix_cases: usize,
    pub clean_cases: usize,
    pub clean_words: usize,
    pub true_positive: usize,
    pub false_positive: usize,
    pub false_negative: usize,
    pub precision: f64,
    pub recall: f64,
    #[serde(rename = "f0_5")]
    pub f0_5: f64,
    /// Wrong changes on clean text, per 100 clean words.
    pub false_fixes_per_100_words: f64,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LatencyStats {
    pub samples: usize,
    pub mean_ms: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NextFailure {
    pub text_before: String,
    pub expected: Vec<String>,
    pub got: Vec<String>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TypoFailure {
    pub text_before: String,
    pub expected: Option<String>,
    pub got: Vec<String>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrammarFailure {
    pub text: String,
    pub expected: Option<String>,
    pub got: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Failures {
    pub next: Vec<NextFailure>,
    pub typos: Vec<TypoFailure>,
    pub grammar: Vec<GrammarFailure>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub schema: u32,
    pub generated_at_ms: u64,
    pub corpus: CorpusSummary,
    pub next: NextStats,
    pub next_by_language: BTreeMap<String, NextStats>,
    pub next_by_split: BTreeMap<String, NextStats>,
    pub typos: TypoStats,
    pub grammar: GrammarStats,
    /// Bengali-only slices, scored on a fresh engine so coverage cannot hide
    /// behind the English cases.
    #[serde(default)]
    pub typos_bengali: TypoStats,
    #[serde(default)]
    pub grammar_bengali: GrammarStats,
    #[serde(default)]
    pub lid: LidStats,
    #[serde(default)]
    pub domains: BTreeMap<String, NextStats>,
    pub latency_ms: LatencyStats,
    pub blocked_predictions: u64,
    pub failures: Failures,
}

// ---------------------------------------------------------------------------
// Gate configuration
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Thresholds {
    pub next_top1: f64,
    pub next_top3: f64,
    pub next_mrr: f64,
    pub keystroke_savings: f64,
    pub typo_precision: f64,
    pub typo_recall: f64,
    #[serde(rename = "grammarF0_5")]
    pub grammar_f0_5: f64,
    pub max_p95_ms: f64,
    pub min_next_cases: usize,
    pub min_typo_cases: usize,
    pub min_grammar_cases: usize,
    /// Floor for the held-out split; skipped when no held-out cases exist.
    pub heldout_top1: f64,
    pub min_heldout_cases: usize,
    /// Bengali-only floors. Coverage is part of the gate: a run with no
    /// Bengali typo/grammar cases fails when the minimum is non-zero.
    #[serde(default)]
    pub bengali_typo_precision: f64,
    #[serde(default)]
    pub bengali_typo_recall: f64,
    #[serde(default, rename = "bengaliGrammarF0_5")]
    pub bengali_grammar_f0_5: f64,
    #[serde(default)]
    pub min_bengali_typo_cases: usize,
    #[serde(default)]
    pub min_bengali_grammar_cases: usize,
    /// English-only next-word floors, read from `nextByLanguage.english`.
    #[serde(default)]
    pub english_top1: f64,
    #[serde(default)]
    pub english_top3: f64,
    #[serde(default)]
    pub min_english_cases: usize,
    /// Language-ID coverage and accuracy floors.
    #[serde(default = "default_min_lid_cases")]
    pub min_lid_cases: usize,
    #[serde(default = "default_lid_accuracy")]
    pub lid_accuracy: f64,
    /// Domain-slice coverage: number of slices and minimum cases per slice.
    #[serde(default = "default_min_domain_slices")]
    pub min_domain_slices: usize,
    #[serde(default = "default_min_domain_cases")]
    pub min_domain_cases_per_slice: usize,
    /// Absolute drop allowed against the stored baseline on any 0..1 metric.
    pub regression_tolerance: f64,
}

fn default_min_lid_cases() -> usize {
    20
}

fn default_lid_accuracy() -> f64 {
    0.95
}

fn default_min_domain_slices() -> usize {
    20
}

fn default_min_domain_cases() -> usize {
    2
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            next_top1: 0.0,
            next_top3: 0.0,
            next_mrr: 0.0,
            keystroke_savings: 0.0,
            typo_precision: 0.0,
            typo_recall: 0.0,
            grammar_f0_5: 0.0,
            max_p95_ms: 50.0,
            min_next_cases: 20,
            min_typo_cases: 10,
            min_grammar_cases: 10,
            heldout_top1: 0.0,
            min_heldout_cases: 0,
            bengali_typo_precision: 0.0,
            bengali_typo_recall: 0.0,
            bengali_grammar_f0_5: 0.0,
            min_bengali_typo_cases: 0,
            min_bengali_grammar_cases: 0,
            english_top1: 0.0,
            english_top3: 0.0,
            min_english_cases: 0,
            min_lid_cases: default_min_lid_cases(),
            lid_accuracy: default_lid_accuracy(),
            min_domain_slices: default_min_domain_slices(),
            min_domain_cases_per_slice: default_min_domain_cases(),
            regression_tolerance: 0.02,
        }
    }
}

/// Compare a fresh report against absolute floors and, when available, the
/// stored baseline. Returns human-readable failure messages.
pub fn check_report(
    report: &Report,
    thresholds: &Thresholds,
    baseline: Option<&Report>,
) -> Vec<String> {
    let mut failures = Vec::new();

    if report.corpus.next_cases < thresholds.min_next_cases {
        failures.push(format!(
            "next corpus too small: {} < {} cases",
            report.corpus.next_cases, thresholds.min_next_cases
        ));
    }
    if report.corpus.typo_cases < thresholds.min_typo_cases {
        failures.push(format!(
            "typo corpus too small: {} < {} cases",
            report.corpus.typo_cases, thresholds.min_typo_cases
        ));
    }
    if report.corpus.grammar_cases < thresholds.min_grammar_cases {
        failures.push(format!(
            "grammar corpus too small: {} < {} cases",
            report.corpus.grammar_cases, thresholds.min_grammar_cases
        ));
    }
    if report.corpus.lid_cases < thresholds.min_lid_cases {
        failures.push(format!(
            "LID corpus too small: {} < {} cases",
            report.corpus.lid_cases, thresholds.min_lid_cases
        ));
    }
    if report.lid.cases > 0 && report.lid.accuracy + f64::EPSILON < thresholds.lid_accuracy {
        failures.push(format!(
            "LID accuracy {:.4} below floor {:.4}",
            report.lid.accuracy, thresholds.lid_accuracy
        ));
    }
    if report.corpus.domain_slices < thresholds.min_domain_slices {
        failures.push(format!(
            "domain slices too few: {} < {}",
            report.corpus.domain_slices, thresholds.min_domain_slices
        ));
    }
    for (name, stats) in &report.domains {
        if stats.cases < thresholds.min_domain_cases_per_slice {
            failures.push(format!(
                "domain slice {name} too small: {} < {} cases",
                stats.cases, thresholds.min_domain_cases_per_slice
            ));
        }
    }
    if let Some(heldout) = report.next_by_split.get("heldout") {
        if heldout.cases < thresholds.min_heldout_cases {
            failures.push(format!(
                "held-out split too small: {} < {} cases",
                heldout.cases, thresholds.min_heldout_cases
            ));
        }
        if heldout.top1 + f64::EPSILON < thresholds.heldout_top1 {
            failures.push(format!(
                "held-out top1 {:.4} below floor {:.4}",
                heldout.top1, thresholds.heldout_top1
            ));
        }
    } else if thresholds.min_heldout_cases > 0 {
        failures.push("held-out split is missing".to_string());
    }
    if report.typos_bengali.cases < thresholds.min_bengali_typo_cases {
        failures.push(format!(
            "Bengali typo corpus too small: {} < {} cases",
            report.typos_bengali.cases, thresholds.min_bengali_typo_cases
        ));
    }
    if report.grammar_bengali.cases < thresholds.min_bengali_grammar_cases {
        failures.push(format!(
            "Bengali grammar corpus too small: {} < {} cases",
            report.grammar_bengali.cases, thresholds.min_bengali_grammar_cases
        ));
    }
    if report.typos_bengali.cases > 0 {
        if report.typos_bengali.precision + f64::EPSILON < thresholds.bengali_typo_precision {
            failures.push(format!(
                "Bengali typo precision {:.4} below floor {:.4}",
                report.typos_bengali.precision, thresholds.bengali_typo_precision
            ));
        }
        if report.typos_bengali.recall + f64::EPSILON < thresholds.bengali_typo_recall {
            failures.push(format!(
                "Bengali typo recall {:.4} below floor {:.4}",
                report.typos_bengali.recall, thresholds.bengali_typo_recall
            ));
        }
    }
    if report.grammar_bengali.cases > 0
        && report.grammar_bengali.f0_5 + f64::EPSILON < thresholds.bengali_grammar_f0_5
    {
        failures.push(format!(
            "Bengali grammar F0.5 {:.4} below floor {:.4}",
            report.grammar_bengali.f0_5, thresholds.bengali_grammar_f0_5
        ));
    }
    match report.next_by_language.get("english") {
        Some(stats) => {
            if stats.cases < thresholds.min_english_cases {
                failures.push(format!(
                    "English next-word corpus too small: {} < {} cases",
                    stats.cases, thresholds.min_english_cases
                ));
            }
            if stats.top1 + f64::EPSILON < thresholds.english_top1 {
                failures.push(format!(
                    "English top1 {:.4} below floor {:.4}",
                    stats.top1, thresholds.english_top1
                ));
            }
            if stats.top3 + f64::EPSILON < thresholds.english_top3 {
                failures.push(format!(
                    "English top3 {:.4} below floor {:.4}",
                    stats.top3, thresholds.english_top3
                ));
            }
        }
        None if thresholds.min_english_cases > 0 => {
            failures.push("English next-word slice is missing".to_string());
        }
        None => {}
    }

    let floors = [
        ("next top1", report.next.top1, thresholds.next_top1),
        ("next top3", report.next.top3, thresholds.next_top3),
        ("next MRR", report.next.mrr, thresholds.next_mrr),
        (
            "keystroke savings",
            report.next.keystroke_savings,
            thresholds.keystroke_savings,
        ),
        (
            "typo precision",
            report.typos.precision,
            thresholds.typo_precision,
        ),
        ("typo recall", report.typos.recall, thresholds.typo_recall),
        ("grammar F0.5", report.grammar.f0_5, thresholds.grammar_f0_5),
    ];
    for (name, actual, floor) in floors {
        if actual + f64::EPSILON < floor {
            failures.push(format!("{name} {actual:.4} below floor {floor:.4}"));
        }
    }
    if report.latency_ms.p95_ms > thresholds.max_p95_ms {
        failures.push(format!(
            "predict p95 {:.3} ms above ceiling {:.3} ms",
            report.latency_ms.p95_ms, thresholds.max_p95_ms
        ));
    }

    if let Some(base) = baseline {
        let tol = thresholds.regression_tolerance;
        let regressions = [
            ("next top1", report.next.top1, base.next.top1),
            ("next top3", report.next.top3, base.next.top3),
            ("next MRR", report.next.mrr, base.next.mrr),
            (
                "keystroke savings",
                report.next.keystroke_savings,
                base.next.keystroke_savings,
            ),
            (
                "typo precision",
                report.typos.precision,
                base.typos.precision,
            ),
            ("typo recall", report.typos.recall, base.typos.recall),
            ("grammar F0.5", report.grammar.f0_5, base.grammar.f0_5),
        ];
        for (name, actual, previous) in regressions {
            if actual + tol < previous {
                failures.push(format!(
                    "{name} regressed: {actual:.4} vs baseline {previous:.4} (tolerance {tol:.4})"
                ));
            }
        }
    }

    failures
}

// ---------------------------------------------------------------------------
// Loading
// ---------------------------------------------------------------------------

/// Read JSONL, ignoring blank lines and `#` comments. Every other line must
/// deserialize; an error names the file and line so a corpus edit is easy to
/// fix.
pub fn load_jsonl<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut rows = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let row = serde_json::from_str::<T>(line)
            .map_err(|error| format!("{}:{}: {error}", path.display(), index + 1))?;
        rows.push(row);
    }
    Ok(rows)
}

/// Load every `*_next.jsonl` file plus `typos.jsonl` and `grammar.jsonl`.
pub fn load_corpus(dir: &Path) -> Result<Corpus, String> {
    let mut corpus = Corpus::default();
    let entries = fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let mut paths: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    paths.sort();

    let mut saw_next = false;
    for path in paths {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.ends_with("_next.jsonl") {
            corpus.next.extend(load_jsonl::<NextCase>(&path)?);
            saw_next = true;
        } else if name == "typos.jsonl" {
            corpus.typos.extend(load_jsonl::<TypoCase>(&path)?);
        } else if name == "grammar.jsonl" {
            corpus.grammar.extend(load_jsonl::<GrammarCase>(&path)?);
        } else if name == "lid.jsonl" {
            corpus.lid.extend(load_jsonl::<LidCase>(&path)?);
        }
    }
    if !saw_next {
        return Err(format!("{}: no *_next.jsonl files", dir.display()));
    }
    validate_next_cases(&corpus.next, dir)?;

    let domains_dir = dir.join("domains");
    if domains_dir.is_dir() {
        let mut domain_paths: Vec<_> = fs::read_dir(&domains_dir)
            .map_err(|error| format!("{}: {error}", domains_dir.display()))?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("jsonl"))
            .collect();
        domain_paths.sort();
        for path in domain_paths {
            let Some(name) = path.file_stem().and_then(|value| value.to_str()) else {
                continue;
            };
            let cases = load_jsonl::<NextCase>(&path)?;
            validate_next_cases(&cases, &domains_dir)?;
            corpus.domains.insert(name.to_string(), cases);
        }
    }

    for case in &corpus.lid {
        let tokens = classify_text(&case.text);
        if tokens.len() != case.expected.len() {
            return Err(format!(
                "lid case has {} tokens but {} expected labels: {}",
                tokens.len(),
                case.expected.len(),
                case.text
            ));
        }
        for label in &case.expected {
            if DetectedLanguage::parse(label).is_none() {
                return Err(format!("unknown LID label {label:?} in {:?}", case.text));
            }
        }
    }
    Ok(corpus)
}

fn validate_next_cases(cases: &[NextCase], dir: &Path) -> Result<(), String> {
    for case in cases {
        if case.expected.is_empty() {
            return Err(format!(
                "{}: next case has no expected continuations: {}",
                dir.display(),
                case.text_before
            ));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Evaluation
// ---------------------------------------------------------------------------

/// Normalize case and whitespace, then drop trailing sentence punctuation.
///
/// Lexical continuation is what this harness scores; punctuation prediction is
/// a separate Phase 3/4 metric, so `"দেখা হবে।"` and `"দেখা হবে"` compare equal.
pub fn normalize(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .trim()
        .trim_end_matches(|ch: char| {
            matches!(ch, '.' | ',' | '!' | '?' | ';' | ':' | '।' | '॥' | '…')
        })
        .trim()
        .to_string()
}

fn is_boundary(ch: char) -> bool {
    ch.is_whitespace()
        || matches!(
            ch,
            '.' | ','
                | '!'
                | '?'
                | ';'
                | ':'
                | '-'
                | '—'
                | '–'
                | '…'
                | '"'
                | '\''
                | '('
                | ')'
                | '['
                | ']'
                | '।'
                | '॥'
        )
}

/// A suggestion matches an expected continuation when it equals it or
/// continues from it at a word or punctuation boundary.
pub fn suggestion_matches(expected: &str, suggestion: &str) -> bool {
    let expected = normalize(expected);
    let suggestion = normalize(suggestion);
    if expected.is_empty() || suggestion.is_empty() {
        return false;
    }
    if suggestion == expected {
        return true;
    }
    match suggestion.strip_prefix(&expected) {
        Some(rest) => rest.chars().next().is_some_and(is_boundary),
        None => false,
    }
}

fn parse_language(value: Option<&str>) -> Result<Option<Language>, String> {
    match value.map(|value| value.trim().to_ascii_lowercase()) {
        None => Ok(None),
        Some(value) => match value.as_str() {
            "" | "auto" => Ok(Some(Language::Auto)),
            "english" | "en" => Ok(Some(Language::English)),
            "bengali" | "bn" => Ok(Some(Language::Bengali)),
            other => Err(format!("unknown language {other:?}")),
        },
    }
}

fn parse_field(value: Option<&str>) -> Result<FieldKind, String> {
    match value.map(|value| value.trim().to_ascii_lowercase()) {
        None => Ok(FieldKind::Normal),
        Some(value) => match value.as_str() {
            "" | "normal" => Ok(FieldKind::Normal),
            "password" => Ok(FieldKind::Password),
            "email" => Ok(FieldKind::Email),
            "url" => Ok(FieldKind::Url),
            "search" => Ok(FieldKind::Search),
            "chat" => Ok(FieldKind::Chat),
            "code" => Ok(FieldKind::Code),
            "number" => Ok(FieldKind::Number),
            other => Err(format!("unknown field kind {other:?}")),
        },
    }
}

fn request_for(case: &NextCase) -> Result<PredictRequest, String> {
    Ok(PredictRequest {
        text_before: case.text_before.clone(),
        context: case.context.clone(),
        language: parse_language(case.language.as_deref())?,
        field_kind: parse_field(case.field_kind.as_deref())?,
        ..Default::default()
    })
}

#[derive(Default)]
struct NextAccumulator {
    cases: usize,
    hits: usize,
    top1: usize,
    top3: usize,
    rr: f64,
    savings: f64,
}

impl NextAccumulator {
    fn record(&mut self, rank: Option<usize>, savings: f64) {
        self.cases += 1;
        self.savings += savings;
        if let Some(rank) = rank {
            self.hits += 1;
            if rank == 1 {
                self.top1 += 1;
            }
            if rank <= 3 {
                self.top3 += 1;
            }
            self.rr += 1.0 / rank as f64;
        }
    }

    fn finish(&self) -> NextStats {
        let cases = self.cases.max(1) as f64;
        NextStats {
            cases: self.cases,
            hits: self.hits,
            top1: self.top1 as f64 / cases,
            top3: self.top3 as f64 / cases,
            mrr: self.rr / cases,
            keystroke_savings: self.savings / cases,
        }
    }
}

fn first_match(
    expected: &[String],
    suggestions: &[lekhok_core::Suggestion],
) -> Option<(usize, usize)> {
    for (index, suggestion) in suggestions.iter().enumerate() {
        if let Some(expected_index) = expected
            .iter()
            .position(|item| suggestion_matches(item, &suggestion.text))
        {
            return Some((index + 1, expected_index));
        }
    }
    None
}

fn continuation_savings(suggestion: &lekhok_core::Suggestion, expected: &str) -> f64 {
    let expected_chars = expected.chars().count();
    if expected_chars == 0 {
        return 0.0;
    }
    let accepted = suggestion.text.chars().count().min(expected_chars);
    let replaced = suggestion.replace_chars.min(expected_chars);
    accepted.saturating_sub(replaced) as f64 / expected_chars as f64
}

fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() - 1) as f64 * fraction).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

fn latency_from(mut samples: Vec<f64>) -> LatencyStats {
    if samples.is_empty() {
        return LatencyStats::default();
    }
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    samples.sort_by(|left, right| left.total_cmp(right));
    LatencyStats {
        samples: samples.len(),
        mean_ms: mean,
        p50_ms: percentile(&samples, 0.50),
        p95_ms: percentile(&samples, 0.95),
        p99_ms: percentile(&samples, 0.99),
    }
}

/// Run the whole corpus against a fresh engine. The engine is created once so
/// the run matches the desktop process (seeded predictor, default policy).
pub fn evaluate(corpus: &Corpus) -> Result<Report, String> {
    let mut engine = Engine::new();
    let mut preferences: Preferences = engine.preferences().clone();
    // Evaluate the three candidates the UI can show; the default is one.
    preferences.suggestions_shown = preferences.suggestions_shown.max(3);
    engine.set_preferences(preferences);

    let mut latency = Vec::with_capacity(corpus.next.len() + corpus.typos.len());
    let mut blocked = 0u64;
    let mut overall = NextAccumulator::default();
    let mut by_language: BTreeMap<String, NextAccumulator> = BTreeMap::new();
    let mut by_split: BTreeMap<String, NextAccumulator> = BTreeMap::new();
    let mut failures = Failures::default();

    for case in &corpus.next {
        let request = request_for(case)?;
        let started = Instant::now();
        let prediction = engine.predict(&request);
        latency.push(started.elapsed().as_secs_f64() * 1000.0);
        if prediction.blocked.is_some() {
            blocked += 1;
        }

        let matched = first_match(&case.expected, &prediction.suggestions);
        if matched.is_none() {
            failures.next.push(NextFailure {
                text_before: case.text_before.clone(),
                expected: case.expected.clone(),
                got: prediction
                    .suggestions
                    .iter()
                    .take(3)
                    .map(|suggestion| suggestion.text.clone())
                    .collect(),
            });
        }
        let savings = matched
            .map(|(rank, expected_index)| {
                if rank == 1 {
                    continuation_savings(
                        &prediction.suggestions[rank - 1],
                        &case.expected[expected_index],
                    )
                } else {
                    0.0
                }
            })
            .unwrap_or(0.0);
        overall.record(matched.map(|(rank, _)| rank), savings);

        let key = case.language.clone().unwrap_or_else(|| "auto".to_string());
        by_language
            .entry(key)
            .or_default()
            .record(matched.map(|(rank, _)| rank), savings);

        let split = case.split.clone().unwrap_or_else(|| "seed".to_string());
        by_split
            .entry(split)
            .or_default()
            .record(matched.map(|(rank, _)| rank), savings);
    }

    let mut true_positive = 0usize;
    let mut false_positive = 0usize;
    let mut false_negative = 0usize;
    let mut expected_cases = 0usize;
    let mut clean_cases = 0usize;
    let mut clean_words = 0usize;

    for case in &corpus.typos {
        let request = PredictRequest {
            text_before: case.text_before.clone(),
            context: case.context.clone(),
            ..Default::default()
        };
        let started = Instant::now();
        let prediction = engine.predict(&request);
        latency.push(started.elapsed().as_secs_f64() * 1000.0);
        if prediction.blocked.is_some() {
            blocked += 1;
        }
        let corrections: Vec<_> = prediction
            .suggestions
            .iter()
            .filter(|suggestion| suggestion.kind == SuggestionKind::Correction)
            .collect();

        match case.expected.as_deref() {
            Some(expected) => {
                expected_cases += 1;
                if corrections
                    .iter()
                    .any(|suggestion| suggestion_matches(expected, &suggestion.text))
                {
                    true_positive += 1;
                } else {
                    false_negative += 1;
                    if !corrections.is_empty() {
                        false_positive += 1;
                    }
                    failures.typos.push(TypoFailure {
                        text_before: case.text_before.clone(),
                        expected: case.expected.clone(),
                        got: corrections
                            .iter()
                            .map(|suggestion| suggestion.text.clone())
                            .collect(),
                    });
                }
            }
            None => {
                clean_cases += 1;
                clean_words += case.text_before.split_whitespace().count();
                if !corrections.is_empty() {
                    false_positive += 1;
                    failures.typos.push(TypoFailure {
                        text_before: case.text_before.clone(),
                        expected: None,
                        got: corrections
                            .iter()
                            .map(|suggestion| suggestion.text.clone())
                            .collect(),
                    });
                }
            }
        }
    }

    let typo_precision = if true_positive + false_positive == 0 {
        0.0
    } else {
        true_positive as f64 / (true_positive + false_positive) as f64
    };
    let typo_recall = if expected_cases == 0 {
        0.0
    } else {
        true_positive as f64 / (true_positive + false_negative) as f64
    };
    let false_corrections_per_100_words = if clean_words == 0 {
        0.0
    } else {
        false_positive as f64 * 100.0 / clean_words as f64
    };

    let mut grammar_tp = 0usize;
    let mut grammar_fp = 0usize;
    let mut grammar_fn = 0usize;
    let mut grammar_fix_cases = 0usize;
    let mut grammar_clean_cases = 0usize;
    let mut grammar_clean_words = 0usize;

    for case in &corpus.grammar {
        match case.expected.as_deref() {
            Some(expected) => {
                grammar_fix_cases += 1;
                let actual = engine.review_line(&case.text, case.context.as_deref());
                if actual.as_deref() == Some(expected) {
                    grammar_tp += 1;
                } else {
                    grammar_fn += 1;
                    if actual.is_some() {
                        grammar_fp += 1;
                    }
                    failures.grammar.push(GrammarFailure {
                        text: case.text.clone(),
                        expected: case.expected.clone(),
                        got: actual,
                    });
                }
            }
            None => {
                grammar_clean_cases += 1;
                grammar_clean_words += case.text.split_whitespace().count();
                let actual = engine.review_line(&case.text, case.context.as_deref());
                if actual.is_some() {
                    grammar_fp += 1;
                    failures.grammar.push(GrammarFailure {
                        text: case.text.clone(),
                        expected: None,
                        got: actual,
                    });
                }
            }
        }
    }

    let grammar_precision = if grammar_tp + grammar_fp == 0 {
        0.0
    } else {
        grammar_tp as f64 / (grammar_tp + grammar_fp) as f64
    };
    let grammar_recall = if grammar_fix_cases == 0 {
        0.0
    } else {
        grammar_tp as f64 / (grammar_fix_cases) as f64
    };
    let grammar_f0_5 = if grammar_precision + grammar_recall == 0.0 {
        0.0
    } else {
        1.25 * grammar_precision * grammar_recall / (0.25 * grammar_precision + grammar_recall)
    };
    let false_fixes_per_100_words = if grammar_clean_words == 0 {
        0.0
    } else {
        grammar_fp as f64 * 100.0 / grammar_clean_words as f64
    };
    let lid = evaluate_lid(corpus);
    let domains = evaluate_domains(corpus)?;

    Ok(Report {
        schema: SCHEMA_VERSION,
        generated_at_ms: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or(0),
        corpus: CorpusSummary {
            next_cases: corpus.next.len(),
            typo_cases: corpus.typos.len(),
            grammar_cases: corpus.grammar.len(),
            lid_cases: corpus.lid.len(),
            domain_slices: corpus.domains.len(),
            domain_cases: corpus.domains.values().map(Vec::len).sum(),
        },
        next: overall.finish(),
        next_by_language: by_language
            .iter()
            .map(|(key, accumulator)| (key.clone(), accumulator.finish()))
            .collect(),
        next_by_split: by_split
            .iter()
            .map(|(key, accumulator)| (key.clone(), accumulator.finish()))
            .collect(),
        typos: TypoStats {
            cases: corpus.typos.len(),
            expected_cases,
            clean_cases,
            clean_words,
            true_positive,
            false_positive,
            false_negative,
            precision: typo_precision,
            recall: typo_recall,
            false_corrections_per_100_words,
        },
        grammar: GrammarStats {
            cases: corpus.grammar.len(),
            fix_cases: grammar_fix_cases,
            clean_cases: grammar_clean_cases,
            clean_words: grammar_clean_words,
            true_positive: grammar_tp,
            false_positive: grammar_fp,
            false_negative: grammar_fn,
            precision: grammar_precision,
            recall: grammar_recall,
            f0_5: grammar_f0_5,
            false_fixes_per_100_words,
        },
        typos_bengali: evaluate_bengali_typos(corpus),
        grammar_bengali: evaluate_bengali_grammar(corpus),
        lid,
        domains,
        latency_ms: latency_from(latency),
        blocked_predictions: blocked,
        failures,
    })
}

fn evaluate_lid(corpus: &Corpus) -> LidStats {
    let mut stats = LidStats {
        cases: corpus.lid.len(),
        ..Default::default()
    };
    for case in &corpus.lid {
        let classified = classify_text(&case.text);
        let mut case_correct = 0usize;
        let mut has_english = false;
        let mut has_bengali = false;
        for ((_, actual), expected) in classified.iter().zip(case.expected.iter()) {
            let Some(expected) = DetectedLanguage::parse(expected) else {
                continue;
            };
            stats.tokens += 1;
            if *actual == expected {
                stats.correct += 1;
                case_correct += 1;
            }
            match expected {
                DetectedLanguage::English => has_english = true,
                DetectedLanguage::Bengali | DetectedLanguage::RomanizedBengali => {
                    has_bengali = true
                }
                DetectedLanguage::Other => {}
            }
        }
        if has_english && has_bengali {
            stats.mixed_cases += 1;
            if case_correct == case.expected.len() {
                stats.mixed_correct += 1;
            }
        }
    }
    stats.accuracy = if stats.tokens == 0 {
        0.0
    } else {
        stats.correct as f64 / stats.tokens as f64
    };
    stats.mixed_accuracy = if stats.mixed_cases == 0 {
        0.0
    } else {
        stats.mixed_correct as f64 / stats.mixed_cases as f64
    };
    stats
}

fn evaluate_domains(corpus: &Corpus) -> Result<BTreeMap<String, NextStats>, String> {
    let mut output = BTreeMap::new();
    for (name, cases) in &corpus.domains {
        let mut engine = Engine::new();
        let mut preferences = engine.preferences().clone();
        preferences.suggestions_shown = preferences.suggestions_shown.max(3);
        engine.set_preferences(preferences);
        let mut accumulator = NextAccumulator::default();
        for case in cases {
            let request = request_for(case)?;
            let prediction = engine.predict(&request);
            let matched = first_match(&case.expected, &prediction.suggestions);
            let savings = matched
                .map(|(rank, expected_index)| {
                    if rank == 1 {
                        continuation_savings(
                            &prediction.suggestions[rank - 1],
                            &case.expected[expected_index],
                        )
                    } else {
                        0.0
                    }
                })
                .unwrap_or(0.0);
            accumulator.record(matched.map(|(rank, _)| rank), savings);
        }
        output.insert(name.clone(), accumulator.finish());
    }
    Ok(output)
}

/// Whether a case contains Bengali script. Used to keep a separate slice for
/// spelling and grammar instead of letting English cases dominate the score.
fn is_bengali(text: &str) -> bool {
    text.chars()
        .any(|ch| ('\u{0980}'..='\u{09FF}').contains(&ch))
}

fn evaluate_bengali_typos(corpus: &Corpus) -> TypoStats {
    let mut engine = Engine::new();
    let mut true_positive = 0usize;
    let mut false_positive = 0usize;
    let mut false_negative = 0usize;
    let mut expected_cases = 0usize;
    let mut clean_cases = 0usize;
    let mut clean_words = 0usize;
    let mut clean_false_positive = 0usize;
    let mut cases = 0usize;

    for case in corpus
        .typos
        .iter()
        .filter(|case| is_bengali(&case.text_before))
    {
        cases += 1;
        let prediction = engine.predict(&PredictRequest {
            text_before: case.text_before.clone(),
            context: case.context.clone(),
            ..Default::default()
        });
        let corrections: Vec<_> = prediction
            .suggestions
            .iter()
            .filter(|suggestion| suggestion.kind == SuggestionKind::Correction)
            .collect();
        match case.expected.as_deref() {
            Some(expected) => {
                expected_cases += 1;
                if corrections
                    .iter()
                    .any(|suggestion| suggestion_matches(expected, &suggestion.text))
                {
                    true_positive += 1;
                } else {
                    false_negative += 1;
                    if !corrections.is_empty() {
                        false_positive += 1;
                    }
                }
            }
            None => {
                clean_cases += 1;
                clean_words += case.text_before.split_whitespace().count();
                if !corrections.is_empty() {
                    false_positive += 1;
                    clean_false_positive += 1;
                }
            }
        }
    }

    let precision = if true_positive + false_positive == 0 {
        0.0
    } else {
        true_positive as f64 / (true_positive + false_positive) as f64
    };
    let recall = if expected_cases == 0 {
        0.0
    } else {
        true_positive as f64 / expected_cases as f64
    };
    let false_corrections_per_100_words = if clean_words == 0 {
        0.0
    } else {
        clean_false_positive as f64 * 100.0 / clean_words as f64
    };

    TypoStats {
        cases,
        expected_cases,
        clean_cases,
        clean_words,
        true_positive,
        false_positive,
        false_negative,
        precision,
        recall,
        false_corrections_per_100_words,
    }
}

fn evaluate_bengali_grammar(corpus: &Corpus) -> GrammarStats {
    let engine = Engine::new();
    let mut true_positive = 0usize;
    let mut false_positive = 0usize;
    let mut false_negative = 0usize;
    let mut fix_cases = 0usize;
    let mut clean_cases = 0usize;
    let mut clean_words = 0usize;
    let mut clean_false_positive = 0usize;
    let mut cases = 0usize;

    for case in corpus.grammar.iter().filter(|case| is_bengali(&case.text)) {
        cases += 1;
        match case.expected.as_deref() {
            Some(expected) => {
                fix_cases += 1;
                let actual = engine.review_line(&case.text, case.context.as_deref());
                if actual.as_deref() == Some(expected) {
                    true_positive += 1;
                } else {
                    false_negative += 1;
                    if actual.is_some() {
                        false_positive += 1;
                    }
                }
            }
            None => {
                clean_cases += 1;
                clean_words += case.text.split_whitespace().count();
                if engine
                    .review_line(&case.text, case.context.as_deref())
                    .is_some()
                {
                    false_positive += 1;
                    clean_false_positive += 1;
                }
            }
        }
    }

    let precision = if true_positive + false_positive == 0 {
        0.0
    } else {
        true_positive as f64 / (true_positive + false_positive) as f64
    };
    let recall = if fix_cases == 0 {
        0.0
    } else {
        true_positive as f64 / fix_cases as f64
    };
    let f0_5 = if precision + recall == 0.0 {
        0.0
    } else {
        1.25 * precision * recall / (0.25 * precision + recall)
    };
    let false_fixes_per_100_words = if clean_words == 0 {
        0.0
    } else {
        clean_false_positive as f64 * 100.0 / clean_words as f64
    };

    GrammarStats {
        cases,
        fix_cases,
        clean_cases,
        clean_words,
        true_positive,
        false_positive,
        false_negative,
        precision,
        recall,
        f0_5,
        false_fixes_per_100_words,
    }
}

/// Stable quality-only fingerprint for the reproducibility gate. Latency and
/// wall-clock timestamps are intentionally excluded: they vary per run even
/// when every prediction is identical.
pub fn deterministic_fingerprint(report: &Report) -> String {
    serde_json::json!({
        "schema": report.schema,
        "corpus": report.corpus,
        "next": report.next,
        "nextByLanguage": report.next_by_language,
        "nextBySplit": report.next_by_split,
        "typos": report.typos,
        "typosBengali": report.typos_bengali,
        "grammar": report.grammar,
        "grammarBengali": report.grammar_bengali,
        "lid": report.lid,
        "domains": report.domains,
        "blockedPredictions": report.blocked_predictions,
        "failures": report.failures,
    })
    .to_string()
}

/// Render a short human-readable summary for CI logs.
pub fn summary_lines(report: &Report) -> Vec<String> {
    vec![
        format!(
            "corpus: next={} typos={} grammar={} lid={} domains={} domain_cases={}",
            report.corpus.next_cases,
            report.corpus.typo_cases,
            report.corpus.grammar_cases,
            report.corpus.lid_cases,
            report.corpus.domain_slices,
            report.corpus.domain_cases
        ),
        format!(
            "next: top1={:.1}% top3={:.1}% mrr={:.3} savings={:.1}% blocked={}",
            report.next.top1 * 100.0,
            report.next.top3 * 100.0,
            report.next.mrr,
            report.next.keystroke_savings * 100.0,
            report.blocked_predictions
        ),
        match report.next_by_split.get("heldout") {
            Some(stats) => format!(
                "heldout: top1={:.1}% top3={:.1}% mrr={:.3} cases={}",
                stats.top1 * 100.0,
                stats.top3 * 100.0,
                stats.mrr,
                stats.cases
            ),
            None => "heldout: no cases".to_string(),
        },
        match report.next_by_language.get("english") {
            Some(stats) => format!(
                "english next: top1={:.1}% top3={:.1}% mrr={:.3} cases={}",
                stats.top1 * 100.0,
                stats.top3 * 100.0,
                stats.mrr,
                stats.cases
            ),
            None => "english next: no cases".to_string(),
        },
        format!(
            "typos: precision={:.1}% recall={:.1}% false/100w={:.2}",
            report.typos.precision * 100.0,
            report.typos.recall * 100.0,
            report.typos.false_corrections_per_100_words
        ),
        format!(
            "grammar: precision={:.1}% recall={:.1}% F0.5={:.3} false/100w={:.2}",
            report.grammar.precision * 100.0,
            report.grammar.recall * 100.0,
            report.grammar.f0_5,
            report.grammar.false_fixes_per_100_words
        ),
        format!(
            "lid: accuracy={:.1}% mixed={}/{} ({:.1}%) tokens={}",
            report.lid.accuracy * 100.0,
            report.lid.mixed_correct,
            report.lid.mixed_cases,
            report.lid.mixed_accuracy * 100.0,
            report.lid.tokens
        ),
        format!(
            "domains: {} slices, top1 average={:.1}%",
            report.domains.len(),
            if report.domains.is_empty() {
                0.0
            } else {
                report.domains.values().map(|stats| stats.top1).sum::<f64>()
                    / report.domains.len() as f64
                    * 100.0
            }
        ),
        format!(
            "bengali typos: cases={} precision={:.1}% recall={:.1}% false/100w={:.2}",
            report.typos_bengali.cases,
            report.typos_bengali.precision * 100.0,
            report.typos_bengali.recall * 100.0,
            report.typos_bengali.false_corrections_per_100_words
        ),
        format!(
            "bengali grammar: cases={} F0.5={:.3} false/100w={:.2}",
            report.grammar_bengali.cases,
            report.grammar_bengali.f0_5,
            report.grammar_bengali.false_fixes_per_100_words
        ),
        format!(
            "latency: p50={:.3} ms p95={:.3} ms p99={:.3} ms ({} samples)",
            report.latency_ms.p50_ms,
            report.latency_ms.p95_ms,
            report.latency_ms.p99_ms,
            report.latency_ms.samples
        ),
    ]
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_corpus_file_declares_its_rights() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpora");
        let manifest_text = fs::read_to_string(root.join("manifest.json")).expect("manifest");
        let manifest: serde_json::Value =
            serde_json::from_str(&manifest_text).expect("manifest JSON");
        let entries = manifest["corpora"]
            .as_array()
            .expect("corpora array")
            .iter()
            .filter_map(|entry| entry["file"].as_str())
            .collect::<Vec<_>>();
        for entry in fs::read_dir(&root).expect("corpora dir") {
            let path = entry.expect("entry").path();
            if path.extension().and_then(|value| value.to_str()) != Some("jsonl") {
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy();
            assert!(
                entries.iter().any(|listed| *listed == name),
                "{name} is missing from manifest.json"
            );
        }
        assert!(
            entries.iter().any(|entry| entry.ends_with('/')),
            "directory-backed corpora must be declared too"
        );
        for entry in manifest["corpora"].as_array().unwrap() {
            assert_eq!(
                entry["productionData"].as_bool(),
                Some(false),
                "no synthetic corpus may be labelled production data"
            );
            assert!(
                entry["rights"]
                    .as_str()
                    .is_some_and(|rights| !rights.is_empty()),
                "every corpus needs a rights label"
            );
        }
    }

    fn suggestion(text: &str, replace_chars: usize) -> lekhok_core::Suggestion {
        lekhok_core::Suggestion {
            text: text.to_string(),
            kind: SuggestionKind::WordCompletion,
            confidence: 1.0,
            replace_chars,
        }
    }

    #[test]
    fn normalization_collapses_space_and_case() {
        assert_eq!(normalize("  Hello   World  "), "hello world");
        assert_eq!(normalize("আমি  ভালো"), "আমি ভালো");
        assert_eq!(normalize("message."), "message");
        assert_eq!(normalize("দেখা হবে।"), "দেখা হবে");
    }

    #[test]
    fn matching_requires_a_word_boundary() {
        assert!(suggestion_matches("back", "back"));
        assert!(suggestion_matches("message", "message."));
        assert!(suggestion_matches(
            "get back to you",
            "get back to you shortly"
        ));
        assert!(suggestion_matches("ধন্যবাদ", "ধন্যবাদ।"));
        assert!(!suggestion_matches("the", "there"));
        assert!(!suggestion_matches("back", "backspace"));
    }

    #[test]
    fn first_match_reports_rank_and_expected_index() {
        let suggestions = vec![suggestion("hello there", 0), suggestion("message.", 0)];
        let expected = vec!["message".to_string(), "hello".to_string()];
        assert_eq!(first_match(&expected, &suggestions), Some((1, 1)));

        let suggestions = vec![suggestion("something else", 0), suggestion("message.", 0)];
        assert_eq!(first_match(&expected, &suggestions), Some((2, 0)));
    }

    #[test]
    fn savings_subtract_the_typed_prefix() {
        let case = suggestion("back", 2);
        assert!((continuation_savings(&case, "back") - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn percentiles_are_stable() {
        let values: Vec<f64> = (1..=100).map(|value| value as f64).collect();
        let stats = latency_from(values);
        assert_eq!(stats.samples, 100);
        assert!((stats.p50_ms - 51.0).abs() < 1e-9);
        assert!((stats.p95_ms - 95.0).abs() < 1e-9);
        assert!((stats.p99_ms - 99.0).abs() < 1e-9);
    }

    #[test]
    fn a_threshold_violation_is_reported() {
        let mut report = Report::default();
        report.corpus = CorpusSummary {
            next_cases: 100,
            typo_cases: 100,
            grammar_cases: 100,
            lid_cases: 100,
            domain_slices: 20,
            domain_cases: 60,
        };
        report.next.top1 = 0.30;
        report.latency_ms.p95_ms = 80.0;
        let thresholds = Thresholds {
            next_top1: 0.40,
            max_p95_ms: 50.0,
            ..Default::default()
        };
        let failures = check_report(&report, &thresholds, None);
        assert!(failures.iter().any(|line| line.contains("next top1")));
        assert!(failures.iter().any(|line| line.contains("p95")));
    }

    #[test]
    fn a_regression_beyond_tolerance_is_reported() {
        let mut report = Report::default();
        report.corpus = CorpusSummary {
            next_cases: 100,
            typo_cases: 100,
            grammar_cases: 100,
            lid_cases: 100,
            domain_slices: 20,
            domain_cases: 60,
        };
        report.next.top1 = 0.50;
        let mut baseline = report.clone();
        baseline.next.top1 = 0.60;
        let thresholds = Thresholds {
            regression_tolerance: 0.02,
            ..Default::default()
        };
        let failures = check_report(&report, &thresholds, Some(&baseline));
        assert!(failures.iter().any(|line| line.contains("regressed")));
    }

    #[test]
    fn quality_metrics_are_reproducible_across_two_runs() {
        let corpus_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpora");
        let corpus = load_corpus(&corpus_path).expect("load corpus");
        let first = evaluate(&corpus).expect("first evaluation");
        let second = evaluate(&corpus).expect("second evaluation");

        let fingerprint = deterministic_fingerprint(&first);
        assert_eq!(fingerprint, deterministic_fingerprint(&second));
        assert!(
            !fingerprint.contains("latency"),
            "latency must not be part of the quality fingerprint"
        );

        let mut changed = first.clone();
        changed.next.hits += 1;
        assert_ne!(fingerprint, deterministic_fingerprint(&changed));
    }

    #[test]
    fn jsonl_loader_skips_comments_and_blank_lines() {
        let path = std::env::temp_dir().join(format!(
            "lekhok-bench-{}-{}.jsonl",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        ));
        fs::write(
            &path,
            "# a comment\n\n{\"textBefore\":\"I will get ba\",\"expected\":[\"back\"]}\n",
        )
        .unwrap();
        let rows = load_jsonl::<NextCase>(&path).expect("valid jsonl");
        let _ = fs::remove_file(&path);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].expected, vec!["back".to_string()]);
    }
}
