//! Cold-start and memory probe for the offline core.
//!
//! Run in release:
//!   cargo run --release --manifest-path core/Cargo.toml --example startup_bench
//!
//! `cold` is engine construction plus seed loading; `first` is the first
//! prediction on that engine. On Windows the working set is reported too.

use std::time::Instant;

use lekhok_core::{Engine, PredictRequest};

fn percentile(values: &[f64], percentile: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let index = ((values.len() - 1) as f64 * percentile).round() as usize;
    values[index]
}

fn main() {
    let mut cold = Vec::with_capacity(20);
    let mut first = Vec::with_capacity(20);
    for _ in 0..20 {
        let started = Instant::now();
        let mut engine = Engine::new();
        cold.push(started.elapsed().as_secs_f64() * 1000.0);

        let started = Instant::now();
        let _ = engine.predict(&PredictRequest {
            text_before: "I will get ba".to_string(),
            ..Default::default()
        });
        first.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    cold.sort_by(|left, right| left.total_cmp(right));
    first.sort_by(|left, right| left.total_cmp(right));

    println!("samples: {}", cold.len());
    println!(
        "cold_start_ms: p50={:.3} p95={:.3} max={:.3}",
        percentile(&cold, 0.50),
        percentile(&cold, 0.95),
        cold.last().copied().unwrap_or(0.0)
    );
    println!(
        "first_predict_ms: p50={:.3} p95={:.3} max={:.3}",
        percentile(&first, 0.50),
        percentile(&first, 0.95),
        first.last().copied().unwrap_or(0.0)
    );
    #[cfg(windows)]
    if let Some(megabytes) = working_set_mb() {
        println!("working_set_mb: {megabytes:.1}");
    }
}

#[cfg(windows)]
fn working_set_mb() -> Option<f64> {
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    let mut counters = unsafe { std::mem::zeroed::<PROCESS_MEMORY_COUNTERS>() };
    counters.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    let ok = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) };
    if ok == 0 {
        None
    } else {
        Some(counters.WorkingSetSize as f64 / 1_048_576.0)
    }
}
