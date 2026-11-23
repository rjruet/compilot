use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use serde_json::Value;

const CATEGORIES: &[&str] = &[
    "english", "bengali", "mixed", "banglish", "reply", "phonetic",
];
const SPLITS: &[&str] = &["adapt", "dev", "heldout"];

fn corpus_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assistant")
        .join("corpus.jsonl")
}

#[test]
fn assistant_corpus_schema_is_valid() {
    let text = fs::read_to_string(corpus_path()).expect("assistant corpus exists");
    let mut ids = BTreeSet::new();
    let mut categories = BTreeSet::new();
    let mut splits = BTreeSet::new();
    let mut rows = 0usize;

    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let row: Value = serde_json::from_str(line)
            .unwrap_or_else(|error| panic!("line {} is not JSON: {error}", index + 1));

        let id = row["id"].as_str().expect("id is a string");
        assert!(ids.insert(id.to_string()), "duplicate id: {id}");

        let category = row["category"].as_str().expect("category is a string");
        assert!(
            CATEGORIES.contains(&category),
            "unknown category on {id}: {category}"
        );
        categories.insert(category.to_string());

        let split = row["split"].as_str().expect("split is a string");
        assert!(SPLITS.contains(&split), "unknown split on {id}: {split}");
        splits.insert(split.to_string());

        let context = row["context"].as_str().expect("context is a string");
        let target = row["target"].as_str().expect("target is a string");
        let full = row["full"].as_str().expect("full is a string");
        assert!(!context.trim().is_empty(), "empty context on {id}");
        assert!(!target.trim().is_empty(), "empty target on {id}");
        assert!(!full.trim().is_empty(), "empty full on {id}");
        assert!(
            full.contains(target),
            "full does not contain target on {id}"
        );

        let source = row["source"].as_str().expect("source is a string");
        assert!(
            source == "original" || source == "licensed",
            "unknown source on {id}: {source}"
        );

        if category == "banglish" || category == "phonetic" {
            let variants = row["variants"].as_array().expect("variants is an array");
            assert!(
                !variants.is_empty(),
                "Banglish/phonetic row needs a variant or note: {id}"
            );
        }

        rows += 1;
    }

    assert!(rows >= 20, "seed corpus is too small: {rows} rows");
    for category in CATEGORIES {
        assert!(
            categories.contains(*category),
            "missing category: {category}"
        );
    }
    for split in SPLITS {
        assert!(splits.contains(*split), "missing split: {split}");
    }
}
