//! Blind A/B report for Phase 9.
//!
//! Input JSONL rows (one blind choice per participant/document):
//!   {"participant":"p01","document":"email-1","choice":"a",
//!    "latencyAMs":18.2,"latencyBMs":22.9,"modelA":"lekhok","modelB":"baseline"}
//!
//! `choice` is `a`, `b`, or `tie`. The harness reports a two-sided win rate
//! with ties excluded and retained, plus latency percentiles. It never reveals
//! which arm is which until the report is printed.

use std::collections::BTreeMap;

use lekhok_core::metrics::LatencyHistogram;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Vote {
    participant: String,
    document: String,
    choice: String,
    #[serde(default)]
    latency_a_ms: Option<f64>,
    #[serde(default)]
    latency_b_ms: Option<f64>,
    #[serde(default)]
    model_a: Option<String>,
    #[serde(default)]
    model_b: Option<String>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Tally {
    votes: usize,
    a: usize,
    b: usize,
    ties: usize,
}

impl Tally {
    fn a_share_without_ties(&self) -> f64 {
        let decided = self.a + self.b;
        if decided == 0 {
            0.5
        } else {
            self.a as f64 / decided as f64
        }
    }
    fn a_share_with_ties(&self) -> f64 {
        if self.votes == 0 {
            0.5
        } else {
            self.a as f64 / self.votes as f64
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    total: Tally,
    by_document: BTreeMap<String, Tally>,
    latency_a: lekhok_core::metrics::LatencySnapshot,
    latency_b: lekhok_core::metrics::LatencySnapshot,
    model_a: String,
    model_b: String,
    a_share_without_ties: f64,
    a_share_with_ties: f64,
    note: String,
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "bench/traces/ab.jsonl".to_string());
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        eprintln!("cannot read {path}: {error}");
        std::process::exit(2);
    });
    let mut total = Tally::default();
    let mut by_document: BTreeMap<String, Tally> = BTreeMap::new();
    let mut latency_a = LatencyHistogram::new(100_000);
    let mut latency_b = LatencyHistogram::new(100_000);
    let mut model_a = "A".to_string();
    let mut model_b = "B".to_string();
    let mut participants = std::collections::BTreeSet::new();

    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let vote: Vote = serde_json::from_str(line).unwrap_or_else(|error| {
            eprintln!("{path}:{}: {error}", index + 1);
            std::process::exit(2);
        });
        if !participants.insert(vote.participant.clone()) {
            eprintln!(
                "{path}:{}: participant {} voted twice",
                index + 1,
                vote.participant
            );
            std::process::exit(2);
        }
        if let Some(value) = vote.latency_a_ms {
            latency_a.record(value);
        }
        if let Some(value) = vote.latency_b_ms {
            latency_b.record(value);
        }
        if let Some(value) = vote.model_a {
            model_a = value;
        }
        if let Some(value) = vote.model_b {
            model_b = value;
        }
        let choice = vote.choice.trim().to_ascii_lowercase();
        add(&mut total, &choice);
        add(by_document.entry(vote.document).or_default(), &choice);
    }

    let share_without_ties = total.a_share_without_ties();
    let share_with_ties = total.a_share_with_ties();
    let report = Report {
        total,
        by_document,
        latency_a: latency_a.snapshot(),
        latency_b: latency_b.snapshot(),
        model_a,
        model_b,
        a_share_without_ties: share_without_ties,
        a_share_with_ties: share_with_ties,
        note: "Ties are reported both ways. A blind protocol and a fixed document set are required before this number is publishable.".into(),
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&report).expect("serialize report")
    );
}

fn add(tally: &mut Tally, choice: &str) {
    tally.votes += 1;
    match choice {
        "a" => tally.a += 1,
        "b" => tally.b += 1,
        "tie" => tally.ties += 1,
        _ => {
            eprintln!("invalid choice {choice:?}");
            std::process::exit(2);
        }
    }
}
