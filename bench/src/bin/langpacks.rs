//! Per-language LID dashboard for the twenty Phase 3 packs.
//!
//! Reads `bench/corpora/languages.jsonl` (synthetic, hand-authored) and reports
//! token accuracy on classified tokens plus coverage. Ambiguous tokens are
//! skipped rather than credited to whichever pack happens to be first.
//!
//! Usage:
//!   cargo run --release --manifest-path bench/Cargo.toml --bin langpacks
//!   cargo run --release ... --bin langpacks -- path/to/cases.jsonl

use std::collections::BTreeMap;

use lekhok_core::langpack::{classify_text, pack};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
struct Case {
    language: String,
    text: String,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct PackStats {
    cases: usize,
    tokens: usize,
    classified: usize,
    correct: usize,
    accuracy: f64,
    coverage: f64,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    cases: usize,
    tokens: usize,
    classified: usize,
    correct: usize,
    accuracy: f64,
    coverage: f64,
    per_language: BTreeMap<String, PackStats>,
    missing_packs: Vec<String>,
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut path = "bench/corpora/languages.jsonl".to_string();
    let mut output_path: Option<String> = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => output_path = args.next(),
            other => path = other.to_string(),
        }
    }
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        eprintln!("cannot read {path}: {error}");
        std::process::exit(2);
    });
    let mut report = Report::default();
    let mut seen: BTreeMap<String, bool> = BTreeMap::new();

    for (line_number, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let case: Case = serde_json::from_str(line).unwrap_or_else(|error| {
            eprintln!("{path}:{}: {error}", line_number + 1);
            std::process::exit(2);
        });
        if pack(&case.language).is_none() {
            eprintln!(
                "{path}:{}: unknown pack {:?}",
                line_number + 1,
                case.language
            );
            std::process::exit(2);
        }
        seen.insert(case.language.clone(), true);
        let stats = report
            .per_language
            .entry(case.language.clone())
            .or_default();
        stats.cases += 1;
        report.cases += 1;
        for token in classify_text(&case.text) {
            report.tokens += 1;
            stats.tokens += 1;
            report.classified += 1;
            stats.classified += 1;
            if token.code == case.language {
                report.correct += 1;
                stats.correct += 1;
            } else if std::env::var_os("LEKHOK_LID_DEBUG").is_some() {
                eprintln!(
                    "wrong: expected {} got {} for {:?} in {:?}",
                    case.language, token.code, token.text, case.text
                );
            }
        }
    }

    for (code, stats) in report.per_language.iter_mut() {
        stats.accuracy = ratio(stats.correct, stats.classified);
        stats.coverage = ratio(stats.classified, stats.tokens);
        if stats.accuracy < 0.98 || stats.coverage < 0.5 {
            eprintln!(
                "pack {code}: accuracy {:.1}% coverage {:.1}%",
                stats.accuracy * 100.0,
                stats.coverage * 100.0
            );
        }
    }
    report.accuracy = ratio(report.correct, report.classified);
    report.coverage = ratio(report.classified, report.tokens);
    report.missing_packs = lekhok_core::langpack::PACKS
        .iter()
        .filter(|pack| !seen.contains_key(pack.code))
        .map(|pack| pack.code.to_string())
        .collect();

    println!(
        "{}",
        serde_json::to_string_pretty(&report).expect("serialize report")
    );
    if let Some(path) = output_path {
        let rendered = serde_json::to_string_pretty(&report).expect("serialize report");
        if let Some(parent) = std::path::Path::new(&path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&path, rendered).unwrap_or_else(|error| {
            eprintln!("cannot write {path}: {error}");
            std::process::exit(2);
        });
    }
    println!(
        "LID gate: accuracy {:.1}% (>=98.0), coverage {:.1}% (>=50.0), cases {}",
        report.accuracy * 100.0,
        report.coverage * 100.0,
        report.cases
    );
    if report.accuracy < 0.98 || report.coverage < 0.5 || !report.missing_packs.is_empty() {
        std::process::exit(1);
    }
}

fn ratio(part: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        part as f64 / total as f64
    }
}
