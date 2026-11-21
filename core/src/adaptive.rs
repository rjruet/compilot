use std::collections::VecDeque;

use crate::model::Timing;

/// Adapts suggestion timing and length to the user's typing speed.
/// Fast typists get fewer, longer suggestions; slower typists get a
/// gentler debounce (plan §12–13).
pub struct Adaptive {
    stamps: VecDeque<u64>,
}

impl Adaptive {
    pub fn new() -> Self {
        Self {
            stamps: VecDeque::new(),
        }
    }

    /// Record one keystroke at `now_ms`, keeping a rolling 10 second window.
    pub fn record(&mut self, now_ms: u64) {
        self.stamps.push_back(now_ms);
        while let Some(front) = self.stamps.front() {
            if now_ms.saturating_sub(*front) > 10_000 {
                self.stamps.pop_front();
            } else {
                break;
            }
        }
        while self.stamps.len() > 240 {
            self.stamps.pop_front();
        }
    }

    pub fn wpm(&self) -> f32 {
        if self.stamps.len() < 4 {
            return 0.0;
        }
        let first = *self.stamps.front().unwrap_or(&0);
        let last = *self.stamps.back().unwrap_or(&0);
        let seconds = last.saturating_sub(first) as f32 / 1000.0;
        if seconds <= 0.5 {
            return 120.0;
        }
        (self.stamps.len() as f32 / 5.0) / (seconds / 60.0)
    }

    pub fn delay_ms(&self, timing: Timing) -> u32 {
        match timing {
            Timing::Immediate => 0,
            Timing::Balanced => {
                if self.wpm() > 70.0 {
                    0
                } else {
                    120
                }
            }
            Timing::OnPause => 400,
        }
    }

    pub fn max_words(&self, cap: usize) -> usize {
        let cap = cap.clamp(1, 18);
        if self.wpm() < 30.0 {
            cap.min(6)
        } else {
            cap
        }
    }
}

impl Default for Adaptive {
    fn default() -> Self {
        Self::new()
    }
}
