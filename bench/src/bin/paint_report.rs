//! End-to-end paint and battery report for Phase 0.
//!
//! Input JSONL rows:
//!   {"keystrokeToPaintMs": 18.4, "paintMs": 2.1}
//!   {"keystrokes": 10000, "batteryDeltaPercent": 1.4, "baselineDeltaPercent": 1.0}
//!
//! The harness only aggregates; it never invents a trace. A real Windows trace
//! must come from the native shell and a real battery trace from a device run.

use lekhok_core::metrics::{BatteryTrace, LatencyHistogram};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    #[serde(default)]
    keystroke_to_paint_ms: Option<f64>,
    #[serde(default)]
    paint_ms: Option<f64>,
    #[serde(default)]
    keystrokes: Option<u64>,
    #[serde(default)]
    battery_delta_percent: Option<f64>,
    #[serde(default)]
    baseline_delta_percent: Option<f64>,
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "bench/traces/paint.jsonl".to_string());
    let budget = std::env::args()
        .nth(2)
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or(40.0);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        eprintln!("cannot read {path}: {error}");
        eprintln!("record a real trace first; see bench/traces/README.md");
        std::process::exit(2);
    });
    let mut keystroke_to_paint = LatencyHistogram::new(50_000);
    let mut paint = LatencyHistogram::new(50_000);
    let mut battery = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let row: Row = serde_json::from_str(line).unwrap_or_else(|error| {
            eprintln!("{path}:{}: {error}", index + 1);
            std::process::exit(2);
        });
        if let Some(value) = row.keystroke_to_paint_ms {
            keystroke_to_paint.record(value);
        }
        if let Some(value) = row.paint_ms {
            paint.record(value);
        }
        if let (Some(keystrokes), Some(delta), Some(baseline)) = (
            row.keystrokes,
            row.battery_delta_percent,
            row.baseline_delta_percent,
        ) {
            battery.push(BatteryTrace {
                keystrokes,
                battery_delta_percent: delta,
                baseline_delta_percent: baseline,
            });
        }
    }
    let key = keystroke_to_paint.snapshot();
    let paint = paint.snapshot();
    let extra_per_10k: f64 = if battery.is_empty() {
        0.0
    } else {
        battery.iter().map(BatteryTrace::extra_per_10k).sum::<f64>() / battery.len() as f64
    };
    let report = serde_json::json!({
        "keystrokeToPaint": key,
        "paint": paint,
        "battery": {
            "rows": battery.len(),
            "extraPer10k": extra_per_10k,
            "passes": battery.iter().all(|trace| trace.passes(5.0)),
        },
        "budgetMs": budget,
        "passes": key.count > 0 && key.p95_ms <= budget && paint.count > 0,
        "note": "Synthetic or captured traces are reported as-is; an empty trace cannot pass."
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&report).expect("serialize report")
    );
    if key.count == 0 || key.p95_ms > budget {
        std::process::exit(1);
    }
}
