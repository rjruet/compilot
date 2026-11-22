//! Generate the cross-platform golden corpus used by the Android instrumented
//! tests. The output comes from the same UniFFI object Android calls, so the
//! test measures the FFI surface rather than an internal shortcut.
//!
//! ```text
//! cargo run --manifest-path core-ffi/Cargo.toml --example golden -- \
//!   android/app/src/androidTest/assets/core_golden.json
//! ```

use serde_json::{json, Value};

use lekhok_core_ffi::{FfiRequest, LekhokEngine};

struct Case {
    text: &'static str,
    app: Option<&'static str>,
    field: &'static str,
    language: &'static str,
}

fn main() {
    let cases = [
        Case {
            text: "I will get ba",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "The meeting is ",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "Please ",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "hello wor",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "I beleive",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "please recieve.",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "he dont know ",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "She go to school.",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "The quick brown ",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "Let me know if you ",
            app: Some("instrumented-test"),
            field: "chat",
            language: "auto",
        },
        Case {
            text: "আমি ",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "আমার ",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "বাংলা ",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "আমি বাংলা ",
            app: Some("instrumented-test"),
            field: "normal",
            language: "bengali",
        },
        Case {
            text: "I am ",
            app: Some("instrumented-test"),
            field: "normal",
            language: "english",
        },
        Case {
            text: "secret",
            app: Some("instrumented-test"),
            field: "password",
            language: "auto",
        },
        Case {
            text: "name@example.com",
            app: Some("instrumented-test"),
            field: "email",
            language: "auto",
        },
        Case {
            text: "https://example.com",
            app: Some("instrumented-test"),
            field: "url",
            language: "auto",
        },
        Case {
            text: "123456",
            app: Some("instrumented-test"),
            field: "number",
            language: "auto",
        },
        Case {
            text: "const value = ",
            app: Some("instrumented-test"),
            field: "code",
            language: "auto",
        },
        Case {
            text: "search query",
            app: Some("instrumented-test"),
            field: "search",
            language: "auto",
        },
        Case {
            text: "hello ",
            app: Some("chrome"),
            field: "normal",
            language: "auto",
        },
        Case {
            text: "hello ",
            app: Some("instrumented-test"),
            field: "normal",
            language: "auto",
        },
    ];

    let engine = LekhokEngine::new(None);
    let mut output = Vec::with_capacity(cases.len());
    for case in cases {
        let prediction = engine.predict(FfiRequest {
            text_before: case.text.to_string(),
            context: None,
            app_id: case.app.map(str::to_string),
            field_kind: case.field.to_string(),
            language: case.language.to_string(),
        });
        let suggestions: Vec<Value> = prediction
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
        output.push(json!({
            "textBefore": case.text,
            "appId": case.app,
            "fieldKind": case.field,
            "language": case.language,
            "blocked": prediction.blocked,
            "delayMs": prediction.delay_ms,
            "maxWords": prediction.max_words,
            "suggestions": suggestions,
        }));
    }

    let snapshot = json!({
        "schema": 1,
        "generatedBy": "core-ffi/examples/golden.rs",
        "cases": output,
    });
    let text = serde_json::to_string_pretty(&snapshot).expect("serialize golden corpus");
    if let Some(path) = std::env::args().nth(1) {
        if let Some(parent) = std::path::Path::new(&path).parent() {
            std::fs::create_dir_all(parent).expect("create golden directory");
        }
        std::fs::write(path, text).expect("write golden corpus");
    } else {
        println!("{text}");
    }
}
