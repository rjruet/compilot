//! Phase 0/8 measurement primitives: latency histograms, paint traces, battery
//! deltas, and crash/ANR counters.
//!
//! These types are deliberately independent of a platform clock or UI. A shell
//! feeds samples; the core computes percentiles and enforces budgets. Nothing
//! here performs I/O or network access.

use serde::{Deserialize, Serialize};

/// A latency distribution with stable percentile calculation.
#[derive(Debug, Clone, Default)]
pub struct LatencyHistogram {
    samples: Vec<f64>,
    capacity: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatencySnapshot {
    pub count: usize,
    pub mean_ms: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
}

impl LatencyHistogram {
    pub fn new(capacity: usize) -> Self {
        Self {
            samples: Vec::new(),
            capacity: capacity.max(1),
        }
    }

    pub fn record(&mut self, millis: f64) {
        if !millis.is_finite() || millis < 0.0 {
            return;
        }
        if self.samples.len() == self.capacity {
            self.samples.remove(0);
        }
        self.samples.push(millis);
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    pub fn snapshot(&self) -> LatencySnapshot {
        if self.samples.is_empty() {
            return LatencySnapshot {
                count: 0,
                mean_ms: 0.0,
                p50_ms: 0.0,
                p95_ms: 0.0,
                p99_ms: 0.0,
                max_ms: 0.0,
            };
        }
        let mut sorted = self.samples.clone();
        sorted.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
        let sum: f64 = sorted.iter().sum();
        LatencySnapshot {
            count: sorted.len(),
            mean_ms: sum / sorted.len() as f64,
            p50_ms: percentile(&sorted, 0.50),
            p95_ms: percentile(&sorted, 0.95),
            p99_ms: percentile(&sorted, 0.99),
            max_ms: *sorted.last().unwrap_or(&0.0),
        }
    }

    pub fn passes(&self, budget_ms: f64) -> bool {
        self.snapshot().p95_ms <= budget_ms
    }
}

/// Nearest-rank percentile. Matches the bench harness so numbers are
/// comparable across reports.
pub fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = (fraction.clamp(0.0, 1.0) * sorted.len() as f64).ceil() as usize;
    let index = rank.saturating_sub(1).min(sorted.len() - 1);
    sorted[index]
}

/// One end-to-end paint sample. `keystroke_to_paint_ms` is measured by the
/// native shell; the core only stores and aggregates it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaintSample {
    pub keystroke_to_paint_ms: f64,
    pub paint_ms: f64,
}

/// Battery cost relative to a no-model baseline. Battery traces are collected
/// externally; this type only computes the gate arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryTrace {
    pub keystrokes: u64,
    pub battery_delta_percent: f64,
    pub baseline_delta_percent: f64,
}

impl BatteryTrace {
    /// Extra battery percentage per 10,000 keystrokes over the baseline.
    pub fn extra_per_10k(&self) -> f64 {
        if self.keystrokes == 0 {
            return 0.0;
        }
        let extra = (self.battery_delta_percent - self.baseline_delta_percent).max(0.0);
        extra / self.keystrokes as f64 * 10_000.0
    }

    pub fn passes(&self, budget_per_10k: f64) -> bool {
        self.extra_per_10k() <= budget_per_10k
    }
}

/// Crash-free and ANR counters used by the Phase 8 reliability gate.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReliabilityCounters {
    pub sessions: u64,
    pub crashes: u64,
    pub anrs: u64,
}

impl ReliabilityCounters {
    pub fn crash_free_rate(&self) -> f64 {
        if self.sessions == 0 {
            return 1.0;
        }
        (self.sessions.saturating_sub(self.crashes)) as f64 / self.sessions as f64
    }

    pub fn anr_rate(&self) -> f64 {
        if self.sessions == 0 {
            return 0.0;
        }
        self.anrs as f64 / self.sessions as f64
    }

    pub fn passes(&self) -> bool {
        self.crash_free_rate() >= 0.997 && self.anr_rate() <= 0.0005
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_match_the_nearest_rank_rule() {
        let mut histogram = LatencyHistogram::new(100);
        for value in 1..=100 {
            histogram.record(value as f64);
        }
        let snapshot = histogram.snapshot();
        assert_eq!(snapshot.count, 100);
        assert_eq!(snapshot.p50_ms, 50.0);
        assert_eq!(snapshot.p95_ms, 95.0);
        assert_eq!(snapshot.p99_ms, 99.0);
        assert_eq!(snapshot.max_ms, 100.0);
        assert!(snapshot.mean_ms > 50.0);
    }

    #[test]
    fn invalid_and_overflow_samples_are_ignored_or_evicted() {
        let mut histogram = LatencyHistogram::new(2);
        histogram.record(-1.0);
        histogram.record(f64::NAN);
        assert!(histogram.is_empty());
        histogram.record(1.0);
        histogram.record(2.0);
        histogram.record(3.0);
        assert_eq!(histogram.len(), 2);
        assert_eq!(histogram.snapshot().max_ms, 3.0);
    }

    #[test]
    fn paint_and_battery_budgets_are_explicit() {
        let mut paint = LatencyHistogram::new(10);
        for value in [10.0, 20.0, 30.0, 40.0] {
            paint.record(value);
        }
        assert!(paint.passes(40.0));
        assert!(!paint.passes(30.0));

        let trace = BatteryTrace {
            keystrokes: 10_000,
            battery_delta_percent: 1.4,
            baseline_delta_percent: 1.0,
        };
        assert!((trace.extra_per_10k() - 0.4).abs() < 1e-9);
        assert!(trace.passes(5.0));
    }

    #[test]
    fn reliability_gate_uses_crash_free_and_anr_rates() {
        let good = ReliabilityCounters {
            sessions: 10_000,
            crashes: 20,
            anrs: 2,
        };
        assert!(good.passes());
        let bad = ReliabilityCounters {
            sessions: 10_000,
            crashes: 100,
            anrs: 2,
        };
        assert!(!bad.passes());
    }
}
