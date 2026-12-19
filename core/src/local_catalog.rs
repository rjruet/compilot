//! Canonical local-model catalog shared by desktop, Android and future shells.
//!
//! The JSON file is the single source of truth for model IDs, pinned HTTPS
//! downloads, exact size/SHA-256 checks, licenses, RAM tiers and prompt
//! templates. It carries data only and never opens a socket.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

pub const CATALOG_JSON: &str = include_str!("../catalog/local-models.json");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogModel {
    pub id: String,
    pub name: String,
    pub family: String,
    pub prompt_format: String,
    pub license: String,
    pub license_url: String,
    pub parameters: String,
    pub quantization: String,
    pub quantized_mb: u64,
    pub min_ram_mb: u64,
    pub languages: Vec<String>,
    pub capabilities: Vec<String>,
    pub notes: String,
    pub url: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptFormatSpec {
    pub template: String,
    pub stop_tokens: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalModelCatalog {
    pub schema: u32,
    pub version: String,
    pub system_prompt: String,
    pub prompt_formats: BTreeMap<String, PromptFormatSpec>,
    pub models: Vec<CatalogModel>,
}

static CATALOG: OnceLock<LocalModelCatalog> = OnceLock::new();

pub fn catalog() -> &'static LocalModelCatalog {
    CATALOG.get_or_init(|| {
        serde_json::from_str(CATALOG_JSON).expect("embedded local-model catalog is valid JSON")
    })
}

pub fn catalog_json() -> &'static str {
    CATALOG_JSON
}

/// Resolve the prompt family from the manifest when present, otherwise fall
/// back to a canonical ID/prefix mapping so older imported packs still get the
/// right template.
pub fn prompt_format_for(model_id: &str, manifest_format: &str) -> String {
    let explicit = manifest_format.trim().to_ascii_lowercase();
    if !explicit.is_empty() && catalog().prompt_formats.contains_key(&explicit) {
        return explicit;
    }
    if let Some(model) = catalog()
        .models
        .iter()
        .find(|model| model.id.eq_ignore_ascii_case(model_id.trim()))
    {
        return model.prompt_format.clone();
    }
    let lower = model_id.trim().to_ascii_lowercase();
    if lower.contains("gemma-3") || lower.contains("gemma3") {
        "gemma3".to_string()
    } else if lower.contains("llama-3.2") || lower.contains("llama3.2") || lower.contains("llama-3")
    {
        "llama3".to_string()
    } else {
        "chatml".to_string()
    }
}

pub fn render_prompt(
    format_key: &str,
    system: &str,
    instruction: &str,
    text: &str,
) -> Option<String> {
    let spec = catalog().prompt_formats.get(format_key.trim())?;
    Some(
        spec.template
            .replace("{system}", system)
            .replace("{instruction}", instruction)
            .replace("{text}", text),
    )
}

/// Remove model control/stop tokens for the format and trim the result.
pub fn clean_output(format_key: &str, output: &str) -> String {
    let mut text = output.to_string();
    if let Some(spec) = catalog().prompt_formats.get(format_key.trim()) {
        for stop in &spec.stop_tokens {
            if let Some(index) = text.find(stop) {
                text.truncate(index);
            }
        }
    }
    text.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_catalog_is_well_formed_and_unique() {
        let data = catalog();
        assert_eq!(data.schema, 1);
        assert!(!data.version.trim().is_empty());
        assert!(!data.system_prompt.trim().is_empty());
        assert!(data.models.len() >= 9);
        let mut ids = std::collections::BTreeSet::new();
        for model in &data.models {
            assert!(ids.insert(model.id.clone()), "duplicate id {}", model.id);
            assert!(model
                .id
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_')));
            assert!(!model.name.trim().is_empty());
            assert!(model.url.starts_with("https://"), "{}", model.id);
            assert!(
                model.sha256.len() == 64 && model.sha256.chars().all(|ch| ch.is_ascii_hexdigit())
            );
            assert!(model.bytes > 0);
            assert!(model.min_ram_mb > 0);
            assert!(model.quantized_mb > 0);
            assert!(!model.license.trim().is_empty());
            assert!(model.license_url.starts_with("https://"));
            assert!(!model.languages.is_empty());
            assert!(data.prompt_formats.contains_key(&model.prompt_format));
        }
        for (key, format) in &data.prompt_formats {
            assert!(format.template.contains("{system}"), "{key}");
            assert!(format.template.contains("{instruction}"), "{key}");
            assert!(format.template.contains("{text}"), "{key}");
            assert!(!format.stop_tokens.is_empty());
        }
    }

    #[test]
    fn renders_each_prompt_family_and_cleans_stop_tokens() {
        let data = catalog();
        for (key, format) in &data.prompt_formats {
            let prompt = render_prompt(key, "SYSTEM", "INSTRUCTION", "TEXT").unwrap();
            assert!(prompt.contains("SYSTEM"));
            assert!(prompt.contains("INSTRUCTION"));
            assert!(prompt.contains("TEXT"));
            let stop = &format.stop_tokens[0];
            let cleaned = clean_output(key, &format!(" answer {stop} trailing"));
            assert_eq!(cleaned, "answer");
        }
        assert_eq!(prompt_format_for("gemma-3-1b-it-q4_k_m", ""), "gemma3");
        assert_eq!(prompt_format_for("legacy-gemma-3-270m-it", ""), "gemma3");
        assert_eq!(prompt_format_for("legacy-llama3.2:1b", ""), "llama3");
        assert_eq!(prompt_format_for("anything-else", ""), "chatml");
        assert_eq!(prompt_format_for("anything", "llama3"), "llama3");
        assert_eq!(prompt_format_for("anything", "not-a-format"), "chatml");
    }
}
