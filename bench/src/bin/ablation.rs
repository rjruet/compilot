//! Tier 0 vs Tier 0+Tier 1 ablation on the frozen next-word corpora.
//!
//! This is a shadow/ablation report, not a product-quality claim. It uses the
//! bundled linear Tier 1 asset and reports top-1, top-3 and MRR per split.
//!
//! Usage:
//!   cargo run --release --manifest-path bench/Cargo.toml --bin ablation
//!   cargo run --release ... --bin ablation -- --model path/to/model.json

use std::collections::BTreeMap;
use std::path::Path;

use lekhok_bench::{load_jsonl, suggestion_matches, NextCase};
use lekhok_core::runtime::NoopReranker;
use lekhok_core::{Engine, FieldKind, Language, PredictRequest, Tier1Reranker};
use serde::Serialize;

#[derive(Debug, Default, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ArmStats {
    cases: usize,
    top1: usize,
    top3: usize,
    reciprocal_rank: f64,
}

impl ArmStats {
    fn top1_rate(&self) -> f64 {
        ratio(self.top1, self.cases)
    }
    fn top3_rate(&self) -> f64 {
        ratio(self.top3, self.cases)
    }
    fn mrr(&self) -> f64 {
        ratio_f64(self.reciprocal_rank, self.cases)
    }
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct SplitReport {
    split: String,
    baseline: ArmStats,
    tier1: ArmStats,
    top1_delta: f64,
    top3_delta: f64,
    mrr_delta: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    model: String,
    model_version: u32,
    splits: Vec<SplitReport>,
    baseline_top1: f64,
    tier1_top1: f64,
    top1_delta: f64,
    gate_pass: bool,
    gate_note: String,
}

fn main() {
    let mut model_path: Option<String> = None;
    let mut output_path: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--model" => model_path = args.next(),
            "--out" => output_path = args.next(),
            other => {
                eprintln!("unknown argument {other:?}");
                std::process::exit(2);
            }
        }
    }
    let reranker = match model_path {
        Some(path) => {
            let json = std::fs::read_to_string(&path).unwrap_or_else(|error| {
                eprintln!("cannot read {path}: {error}");
                std::process::exit(2);
            });
            Tier1Reranker::from_json(&json).unwrap_or_else(|error| {
                eprintln!("invalid model {path}: {error}");
                std::process::exit(2);
            })
        }
        None => Tier1Reranker::bundled().unwrap_or_else(|error| {
            eprintln!("bundled model is invalid: {error}");
            std::process::exit(2);
        }),
    };

    let mut cases: Vec<NextCase> = Vec::new();
    cases.extend(load_jsonl(Path::new("bench/corpora/en_next.jsonl")).unwrap_or_else(fail));
    cases.extend(load_jsonl(Path::new("bench/corpora/bn_next.jsonl")).unwrap_or_else(fail));
    cases.extend(load_jsonl(Path::new("bench/corpora/en_heldout_next.jsonl")).unwrap_or_else(fail));
    cases.extend(load_jsonl(Path::new("bench/corpora/bn_heldout_next.jsonl")).unwrap_or_else(fail));
    cases.extend(load_jsonl(Path::new("bench/corpora/mixed_next.jsonl")).unwrap_or_else(fail));

    let mut splits: BTreeMap<String, SplitReport> = BTreeMap::new();
    for case in &cases {
        let split = case.split.clone().unwrap_or_else(|| "seed".to_string());
        let entry = splits.entry(split.clone()).or_insert_with(|| SplitReport {
            split,
            ..SplitReport::default()
        });
        let request = request_for(case);
        let mut baseline_engine = Engine::new();
        let mut tier1_engine = Engine::new();
        // The product shows one suggestion by default; the ablation needs a
        // ranked list to reorder, so both arms ask for four.
        let mut preferences = baseline_engine.preferences().clone();
        preferences.suggestions_shown = 4;
        baseline_engine.set_preferences(preferences.clone());
        tier1_engine.set_preferences(preferences);
        let (baseline, _) = baseline_engine.predict_reranked(&request, &NoopReranker);
        let (tier1, _) = tier1_engine.predict_reranked(&request, &reranker);
        score(&mut entry.baseline, &baseline.suggestions, &case.expected);
        score(&mut entry.tier1, &tier1.suggestions, &case.expected);
    }

    let mut reports: Vec<SplitReport> = splits.into_values().collect();
    for report in &mut reports {
        report.top1_delta = report.tier1.top1_rate() - report.baseline.top1_rate();
        report.top3_delta = report.tier1.top3_rate() - report.baseline.top3_rate();
        report.mrr_delta = report.tier1.mrr() - report.baseline.mrr();
    }
    let baseline_top1 = mean(reports.iter().map(|report| report.baseline.top1_rate()));
    let tier1_top1 = mean(reports.iter().map(|report| report.tier1.top1_rate()));
    let top1_delta = tier1_top1 - baseline_top1;
    let gate_pass = top1_delta >= -0.005;
    let report = Report {
        model: "tier1-linear-v1".into(),
        model_version: reranker.model_version(),
        splits: reports,
        baseline_top1,
        tier1_top1,
        top1_delta,
        gate_pass,
        gate_note: if gate_pass {
            "Tier 1 did not regress held-out/seed top-1 by more than 0.5 points".into()
        } else {
            "Tier 1 regressed top-1 by more than 0.5 points; do not promote".into()
        },
    };
    let rendered = serde_json::to_string_pretty(&report).expect("serialize report");
    if let Some(path) = output_path {
        if let Some(parent) = Path::new(&path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&path, &rendered).unwrap_or_else(|error| {
            eprintln!("cannot write {path}: {error}");
            std::process::exit(2);
        });
    }
    println!("{rendered}");
    println!(
        "Ablation gate: {} (baseline top1 {:.1}%, tier1 top1 {:.1}%, delta {:+.1} pts)",
        if gate_pass { "PASS" } else { "FAIL" },
        baseline_top1 * 100.0,
        tier1_top1 * 100.0,
        top1_delta * 100.0
    );
    if !gate_pass {
        std::process::exit(1);
    }
}

fn score(stats: &mut ArmStats, suggestions: &[lekhok_core::Suggestion], expected: &[String]) {
    stats.cases += 1;
    let mut first_hit: Option<usize> = None;
    for (rank, suggestion) in suggestions.iter().enumerate() {
        if expected
            .iter()
            .any(|want| suggestion_matches(want, &suggestion.text))
        {
            first_hit.get_or_insert(rank);
        }
    }
    if let Some(rank) = first_hit {
        if rank == 0 {
            stats.top1 += 1;
        }
        if rank < 3 {
            stats.top3 += 1;
        }
        stats.reciprocal_rank += 1.0 / (rank as f64 + 1.0);
    }
}

fn request_for(case: &NextCase) -> PredictRequest {
    PredictRequest {
        text_before: case.text_before.clone(),
        context: case.context.clone(),
        app_id: Some("bench".into()),
        field_kind: case
            .field_kind
            .as_deref()
            .map(parse_field)
            .unwrap_or_default(),
        max_words: None,
        language: case.language.as_deref().and_then(parse_language),
    }
}

fn parse_language(value: &str) -> Option<Language> {
    match value.trim().to_ascii_lowercase().as_str() {
        "auto" => Some(Language::Auto),
        "english" | "en" => Some(Language::English),
        "bengali" | "bn" => Some(Language::Bengali),
        _ => None,
    }
}

fn parse_field(value: &str) -> FieldKind {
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

fn ratio(part: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        part as f64 / total as f64
    }
}

fn ratio_f64(part: f64, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        part / total as f64
    }
}

fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let mut sum = 0.0;
    let mut count = 0usize;
    for value in values {
        sum += value;
        count += 1;
    }
    if count == 0 {
        0.0
    } else {
        sum / count as f64
    }
}

fn fail<T>(error: String) -> T {
    eprintln!("{error}");
    std::process::exit(2)
}
