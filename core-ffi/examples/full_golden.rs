//! Generate the full 137/38/50 cross-platform conformance snapshot.
//!
//! The 23-case snapshot stays small enough for a smoke test; this one covers
//! every next-word, typo and grammar case so an Android device can prove it
//! matches desktop on the whole corpus, not only on hand-picked examples.
//!
//! ```text
//! cargo run --manifest-path core-ffi/Cargo.toml --example full_golden -- \
//!   android/app/src/androidTest/assets/core_full.json
//! ```

use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use lekhok_core_ffi::{FfiRequest, LekhokEngine};

const NEXT_FILES: &[&str] = &[
    "bench/corpora/en_next.jsonl",
    "bench/corpora/bn_next.jsonl",
    "bench/corpora/en_heldout_next.jsonl",
    "bench/corpora/bn_heldout_next.jsonl",
    "bench/corpora/mixed_next.jsonl",
];
const TYPO_FILES: &[&str] = &["bench/corpora/typos.jsonl"];
const GRAMMAR_FILES: &[&str] = &["bench/corpora/grammar.jsonl"];

fn main() {
    let engine = LekhokEngine::new(None);
    let mut predictions = Vec::new();
    let mut grammar = Vec::new();

    for file in NEXT_FILES.iter().chain(TYPO_FILES.iter()) {
        for row in read_jsonl(file) {
            let text_before = string_field(&row, "textBefore");
            let context = optional_string(&row, "context");
            let language = string_field_or(&row, "language", "auto");
            let field_kind = string_field_or(&row, "fieldKind", "normal");
            let response = engine.predict(FfiRequest {
                text_before: text_before.clone(),
                context: context.clone(),
                app_id: Some("instrumented-test".into()),
                field_kind: field_kind.clone(),
                language: language.clone(),
            });
            let suggestions: Vec<Value> = response
                .suggestions
                .iter()
                .map(|suggestion| {
                    json!({
                        "text": suggestion.text,
                        "kind": suggestion.kind,
                        "confidence": suggestion.confidence,
                        "replaceChars": suggestion.replace_chars,
                    })
                })
                .collect();
            predictions.push(json!({
                "source": file,
                "textBefore": text_before,
                "context": context,
                "fieldKind": field_kind,
                "language": language,
                "blocked": response.blocked,
                "delayMs": response.delay_ms,
                "maxWords": response.max_words,
                "suggestions": suggestions,
            }));
        }
    }

    for file in GRAMMAR_FILES {
        for row in read_jsonl(file) {
            let text = string_field(&row, "text");
            let context = optional_string(&row, "context");
            let result = engine.review_line(text.clone(), context.clone());
            grammar.push(json!({
                "source": file,
                "text": text,
                "context": context,
                "result": result,
            }));
        }
    }

    let snapshot = json!({
        "schema": 2,
        "generatedBy": "core-ffi/examples/full_golden.rs",
        "counts": {
            "predictions": predictions.len(),
            "grammar": grammar.len(),
        },
        "predictions": predictions,
        "grammar": grammar,
    });
    let text = serde_json::to_string_pretty(&snapshot).expect("serialize full golden corpus");
    if let Some(path) = std::env::args().nth(1) {
        if let Some(parent) = Path::new(&path).parent() {
            fs::create_dir_all(parent).expect("create golden directory");
        }
        fs::write(path, text).expect("write full golden corpus");
    } else {
        println!("{text}");
    }
}

fn read_jsonl(path: &str) -> Vec<Value> {
    let text = fs::read_to_string(path).unwrap_or_else(|error| {
        panic!("cannot read {path}: {error}");
    });
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            serde_json::from_str(line)
                .unwrap_or_else(|error| panic!("{path}: invalid JSON line: {error}"))
        })
        .collect()
}

fn string_field(row: &Value, key: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("missing {key} in {row}"))
        .to_string()
}

fn string_field_or(row: &Value, key: &str, fallback: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .unwrap_or(fallback)
        .to_string()
}

fn optional_string(row: &Value, key: &str) -> Option<String> {
    row.get(key).and_then(Value::as_str).map(str::to_string)
}
