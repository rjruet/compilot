//! CLI for the Lekhok evaluation harness.
//!
//! ```text
//! cargo run --release --manifest-path bench/Cargo.toml                 # run + print
//! cargo run --release --manifest-path bench/Cargo.toml -- --check     # CI gate
//! cargo run --release --manifest-path bench/Cargo.toml -- --write-baseline
//! ```

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use lekhok_bench::{check_report, evaluate, load_corpus, summary_lines, Report, Thresholds};

const USAGE: &str = "\
Usage: lekhok-bench [OPTIONS]

Options:
  --corpora <DIR>      Corpus directory (default: bench/corpora)
  --report <FILE>      Write the JSON report here (default: bench/results/latest.json)
  --write-baseline     Also write the report to bench/baseline.json
  --check              Compare against thresholds.json and baseline.json; exit 1 on failure
  --verbose            Print every mismatch, not just the counts
  -h, --help           Show this help
";

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    }

    let root = manifest_dir();
    let mut corpora = root.join("corpora");
    let mut report_path = root.join("results").join("latest.json");
    let mut write_baseline = false;
    let mut check = false;
    let mut verbose = false;

    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--corpora" => {
                index += 1;
                corpora = PathBuf::from(
                    args.get(index)
                        .ok_or_else(|| "--corpora needs a path".to_string())?,
                );
            }
            "--report" => {
                index += 1;
                report_path = PathBuf::from(
                    args.get(index)
                        .ok_or_else(|| "--report needs a path".to_string())?,
                );
            }
            "--write-baseline" => write_baseline = true,
            "--check" => check = true,
            "--verbose" => verbose = true,
            other => return Err(format!("unknown option {other:?}\n\n{USAGE}")),
        }
        index += 1;
    }

    let corpus = load_corpus(&corpora)?;
    let report = evaluate(&corpus)?;

    for line in summary_lines(&report) {
        println!("{line}");
    }

    let mismatch_total =
        report.failures.next.len() + report.failures.typos.len() + report.failures.grammar.len();
    if mismatch_total > 0 {
        println!(
            "mismatches: next={} typos={} grammar={}",
            report.failures.next.len(),
            report.failures.typos.len(),
            report.failures.grammar.len()
        );
        if verbose {
            for case in &report.failures.next {
                println!(
                    "  next  {:?} expected {:?} got {:?}",
                    case.text_before, case.expected, case.got
                );
            }
            for case in &report.failures.typos {
                println!(
                    "  typo  {:?} expected {:?} got {:?}",
                    case.text_before, case.expected, case.got
                );
            }
            for case in &report.failures.grammar {
                println!(
                    "  gram  {:?} expected {:?} got {:?}",
                    case.text, case.expected, case.got
                );
            }
        }
    }

    write_json(&report_path, &report)?;
    println!("report: {}", report_path.display());

    if write_baseline {
        let baseline = root.join("baseline.json");
        write_json(&baseline, &report)?;
        println!("baseline: {}", baseline.display());
    }

    if check {
        let thresholds_path = root.join("thresholds.json");
        let thresholds: Thresholds = read_json(&thresholds_path)?;
        let baseline_path = root.join("baseline.json");
        let baseline: Option<Report> = if baseline_path.exists() {
            Some(read_json(&baseline_path)?)
        } else {
            eprintln!(
                "warning: {} is missing; checking absolute floors only",
                baseline_path.display()
            );
            None
        };
        let failures = check_report(&report, &thresholds, baseline.as_ref());
        if failures.is_empty() {
            println!("gate: PASS");
            Ok(ExitCode::SUCCESS)
        } else {
            for failure in &failures {
                println!("gate: FAIL - {failure}");
            }
            Ok(ExitCode::FAILURE)
        }
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))
}

fn write_json<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(value)
        .map_err(|error| format!("serialize report: {error}"))?;
    fs::write(path, format!("{text}\n")).map_err(|error| format!("{}: {error}", path.display()))
}
