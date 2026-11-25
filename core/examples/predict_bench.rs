//! Dependency-free latency benchmark for `Engine::predict`.
//!
//! Run it with:
//!
//!   cargo run --manifest-path core/Cargo.toml --example predict_bench
//!
//! Debug numbers are pessimistic; add `--release` for the shipping figure.
//! The corpus deliberately mixes finished lines with half-typed prefixes so
//! the run covers next-word, phrase, completion and correction paths.

use std::cmp::Ordering;
use std::time::Instant;

use lekhok_core::{Engine, FieldKind, Language, PredictRequest};

/// Ordinary English lines a writer would actually type into a normal field.
const ENGLISH: &[&str] = &[
    "Thank you for your message, I will reply today.",
    "I will get back to you shortly with the details.",
    "Please find the attached document and let me know if anything is missing.",
    "Looking forward to hearing from you.",
    "Let me know if you have any questions about the report.",
    "See you tomorrow at 10 in the office.",
    "The report is due on Friday afternoon.",
    "Could we schedule a meeting next week to discuss the plan?",
    "Thanks again for your help with the project.",
    "Best regards and have a great day.",
    "Dear team, the updated file is attached.",
    "I am working on the report right now.",
    "I think we should meet tomorrow morning.",
    "The meeting is scheduled for tomorrow afternoon.",
    "I will send you the details after lunch.",
    "I am available tomorrow afternoon if that works.",
    "Sorry for the late reply, it has been a busy week.",
    "Please confirm the time and the meeting room.",
    "We need to finish this before the end of the day.",
    "Let me check and get back to you soon.",
    "Here is the updated version of the document.",
    "Could you please send the file again?",
    "Can we schedule a quick call tomorrow?",
    "That sounds good to me, thank you.",
    "Have a great weekend and talk to you soon.",
    "How are you doing today?",
    "I will call you when I reach the office.",
    "Please let me know what you think about the draft.",
    "Kind regards, your friend and colleague.",
    "The document is on the shared drive.",
];

/// The same register in Bengali, so the script path is measured too.
const BENGALI: &[&str] = &[
    "আমি আজ অফিসে যাব।",
    "আপনাকে অনেক ধন্যবাদ।",
    "কাল দেখা হবে, ঠিক আছে।",
    "আমি কাজ করছি, একটু পরে কথা বলি।",
    "রিপোর্টটা পাঠিয়ে দিচ্ছি।",
    "দয়া করে একটা ইমেইল পাঠান।",
    "আমরা কাল মিটিং করব।",
    "আপনি কেমন আছেন?",
    "আমি ভালো আছি, ধন্যবাদ।",
    "কাজটা কাল শেষ হবে।",
    "কোনো সমস্যা নেই।",
    "একটু অপেক্ষা করুন।",
    "শুভ সকাল, আজ আবহাওয়া খুব ভালো।",
    "আমি সাহায্য করতে পারি।",
    "আপনার কী দরকার?",
    "আমি অফিসে আছি।",
    "আপনি কখন আসবেন?",
    "আমরা দেখা করব।",
    "আমি বুঝেছি।",
    "শুভ রাত্রি, কাল দেখা হবে।",
    "মিটিংটা সকাল দশটায় শুরু হবে।",
    "ডকুমেন্টটা আমাকে পাঠিয়ে দিন।",
    "আমি এখন ব্যস্ত আছি।",
    "আমরা এই কাজটা আজ শেষ করব।",
    "আপনাকে আবার ধন্যবাদ।",
    "ফাইলটা খুঁজে পাচ্ছি না।",
    "আমি কাল সকালে ফোন করব।",
    "সাহায্যের জন্য ধন্যবাদ।",
    "প্রশ্নটা আমি বুঝতে পারিনি।",
    "আজ আমরা একটা নতুন কাজ শুরু করেছি।",
];

/// Words still being typed: completion and spell correction, not next-word.
const PARTIAL: &[&str] = &[
    "I will get ba",
    "I think we shou",
    "Please recieve the doc",
    "Let me kn",
    "The meet",
    "আমি আজ অফি",
    "আপনাকে ধন্য",
    "আমরা কাল মি",
    "দয়া করে একটা ইমে",
    "রিপোর্টটা পাঠি",
];

fn main() {
    let mut engine = Engine::new();
    // Tier 0 starts empty after the seed dictionaries were removed, so seed it
    // with the benchmark corpus once to exercise the real prediction paths.
    for text in ENGLISH {
        engine.observe(text);
    }
    for text in BENGALI {
        engine.observe(text);
    }
    for text in PARTIAL {
        engine.observe(text);
    }
    let corpus = corpus();

    let mut durations = Vec::with_capacity(corpus.len());
    let mut non_empty = 0usize;
    let mut blocked = 0usize;
    for text in &corpus {
        let request = PredictRequest {
            text_before: text.clone(),
            context: None,
            app_id: None,
            field_kind: FieldKind::Normal,
            max_words: None,
            language: Some(Language::Auto),
        };
        let started = Instant::now();
        let prediction = engine.predict(&request);
        durations.push(started.elapsed().as_secs_f64() * 1000.0);
        if !prediction.suggestions.is_empty() {
            non_empty += 1;
        }
        if prediction.blocked.is_some() {
            blocked += 1;
        }
    }

    // A blocked call returns early and would make the timings look flattering,
    // so say out loud how many requests actually did model work.
    println!("calls: {}", durations.len());
    println!(
        "non-empty predictions: {} ({:.1}%)",
        non_empty,
        100.0 * non_empty as f64 / durations.len() as f64
    );
    println!("blocked: {blocked}");
    assert!(non_empty > 0, "the benchmark measured no prediction work");
    assert_eq!(blocked, 0, "unexpected block in a normal benchmark field");

    durations.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let mean = durations.iter().sum::<f64>() / durations.len() as f64;
    println!("p50_ms: {:.4}", percentile(&durations, 50.0));
    println!("p95_ms: {:.4}", percentile(&durations, 95.0));
    println!("mean_ms: {:.4}", mean);
}

/// Finished lines in both scripts plus half-typed prefixes; long enough that a
/// few outliers cannot hide behind the mean.
fn corpus() -> Vec<String> {
    let mut lines = Vec::new();
    let rounds = ENGLISH.len().max(BENGALI.len()) * 10;
    for i in 0..rounds {
        lines.push(ENGLISH[i % ENGLISH.len()].to_string());
        lines.push(BENGALI[i % BENGALI.len()].to_string());
    }
    for i in 0..PARTIAL.len() * 4 {
        lines.push(PARTIAL[i % PARTIAL.len()].to_string());
    }
    lines
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = (p / 100.0) * (sorted.len() - 1) as f64;
    sorted[(rank.round() as usize).min(sorted.len() - 1)]
}
