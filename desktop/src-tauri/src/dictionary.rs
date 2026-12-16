//! Offline dictionary pack storage, verification and local lookup.
//!
//! Packs are plain JSON `.lekhokdict` files with an explicit manifest section
//! (id, version, license, source, attribution). The desktop shell verifies the
//! fields and copies a valid pack into app data; the shared core builds the
//! in-memory index. No user text is stored or logged.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use lekhok_core::digest::sha256_hex;
use lekhok_core::lexicon::{
    DictionaryEntry, DictionaryLexicon, DictionaryPackData, DictionaryTypoFix,
};
use serde::Serialize;
use tauri::Manager;

const PACK_FILE_NAME: &str = "dictionary-pack.lekhokdict";
const MAX_PACK_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DictionaryStatus {
    pub installed: bool,
    pub id: String,
    pub version: String,
    pub license: String,
    pub source: String,
    pub attribution: String,
    pub entry_count: usize,
    pub valid_word_count: usize,
    pub sha256: String,
    pub path: String,
}

#[derive(Default)]
struct DictionaryCache {
    status: DictionaryStatus,
    data: Option<Arc<DictionaryPackData>>,
    lexicon: Option<Arc<DictionaryLexicon>>,
}

pub struct DictionaryState {
    cache: Mutex<DictionaryCache>,
}

impl DictionaryState {
    pub fn new() -> Self {
        Self {
            cache: Mutex::new(DictionaryCache::default()),
        }
    }

    pub fn load_existing(&self, app: &tauri::AppHandle) {
        let Some(path) = pack_path(app) else {
            return;
        };
        if let Ok(bytes) = fs::read(&path) {
            if let Ok((data, lexicon, status)) = parse_and_build(bytes, &path) {
                if let Ok(mut cache) = self.cache.lock() {
                    cache.status = status;
                    cache.data = Some(Arc::new(data));
                    cache.lexicon = Some(Arc::new(lexicon));
                }
            }
        }
    }

    pub fn install_from_path(
        &self,
        app: &tauri::AppHandle,
        source_path: &Path,
    ) -> Result<DictionaryStatus, String> {
        let metadata = fs::metadata(source_path)
            .map_err(|error| format!("Could not read dictionary pack: {error}"))?;
        if !metadata.is_file() {
            return Err("Dictionary pack path is not a file.".into());
        }
        if metadata.len() > MAX_PACK_BYTES {
            return Err("Dictionary pack is larger than the allowed 64 MB limit.".into());
        }
        let bytes = fs::read(source_path)
            .map_err(|error| format!("Could not read dictionary pack: {error}"))?;
        let app_data = app
            .path()
            .app_data_dir()
            .map_err(|error| format!("No app data folder: {error}"))?;
        fs::create_dir_all(&app_data).map_err(|error| error.to_string())?;
        let destination = app_data.join(PACK_FILE_NAME);
        // Validate before replacing anything on disk.
        let (data, lexicon, mut status) = parse_and_build(bytes.clone(), &destination)?;
        let tmp = destination.with_extension("lekhokdict.tmp");
        fs::write(&tmp, &bytes).map_err(|error| error.to_string())?;
        fs::rename(&tmp, &destination).map_err(|error| {
            let _ = fs::remove_file(&tmp);
            error.to_string()
        })?;
        status.path = destination.to_string_lossy().into_owned();
        if let Ok(mut cache) = self.cache.lock() {
            cache.status = status.clone();
            cache.data = Some(Arc::new(data));
            cache.lexicon = Some(Arc::new(lexicon));
        }
        Ok(status)
    }

    pub fn reverify_existing(&self, app: &tauri::AppHandle) -> Result<DictionaryStatus, String> {
        let path =
            pack_path(app).ok_or_else(|| "No app data folder for dictionary pack.".to_string())?;
        if !path.exists() {
            self.clear_cache();
            return Ok(DictionaryStatus::default());
        }
        let bytes = fs::read(&path).map_err(|error| error.to_string())?;
        let (data, lexicon, status) = parse_and_build(bytes, &path)?;
        if let Ok(mut cache) = self.cache.lock() {
            cache.status = status.clone();
            cache.data = Some(Arc::new(data));
            cache.lexicon = Some(Arc::new(lexicon));
        }
        Ok(status)
    }

    pub fn remove(&self, app: &tauri::AppHandle) -> Result<DictionaryStatus, String> {
        if let Some(path) = pack_path(app) {
            if path.exists() {
                fs::remove_file(&path).map_err(|error| error.to_string())?;
            }
        }
        self.clear_cache();
        Ok(DictionaryStatus::default())
    }

    fn clear_cache(&self) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.status = DictionaryStatus::default();
            cache.data = None;
            cache.lexicon = None;
        }
    }

    pub fn status(&self) -> DictionaryStatus {
        self.cache
            .lock()
            .map(|cache| cache.status.clone())
            .unwrap_or_default()
    }

    pub fn lexicon(&self) -> Option<Arc<DictionaryLexicon>> {
        self.cache
            .lock()
            .ok()
            .and_then(|cache| cache.lexicon.clone())
    }

    pub fn lookup(&self, query: &str) -> Option<(DictionaryStatus, Vec<DictionaryEntry>)> {
        let lexicon = self.lexicon()?;
        let entries = lexicon.lookup(query);
        if entries.is_empty() {
            return None;
        }
        let status = self.status();
        Some((status, entries))
    }

    pub fn typo_fixes(&self, text: &str) -> Vec<DictionaryTypoFix> {
        self.lexicon()
            .map(|lexicon| lexicon.typo_fixes(text))
            .unwrap_or_default()
    }
}

fn pack_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join(PACK_FILE_NAME))
}

fn parse_and_build(
    bytes: Vec<u8>,
    path: &Path,
) -> Result<(DictionaryPackData, DictionaryLexicon, DictionaryStatus), String> {
    if bytes.len() as u64 > MAX_PACK_BYTES {
        return Err("Dictionary pack is larger than the allowed 64 MB limit.".into());
    }
    let data: DictionaryPackData = serde_json::from_slice(&bytes)
        .map_err(|error| format!("Dictionary pack is not valid JSON: {error}"))?;
    let lexicon = DictionaryLexicon::from_data(&data)
        .map_err(|error| format!("Dictionary pack verification failed: {error}"))?;
    let sha256 = sha256_hex(&bytes);
    let status = DictionaryStatus {
        installed: true,
        id: data.id.clone(),
        version: data.version.clone(),
        license: data.license.clone(),
        source: data.source.clone(),
        attribution: data.attribution.clone(),
        entry_count: lexicon.entry_count(),
        valid_word_count: lexicon.valid_word_count(),
        sha256,
        path: path.to_string_lossy().into_owned(),
    };
    Ok((data, lexicon, status))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_pack_json() -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "schema": 1,
            "id": "test-open-dict",
            "version": "1.0.0",
            "license": "CC-BY-SA-4.0",
            "source": "https://example.invalid/open-dictionary",
            "attribution": "Open dictionary contributors",
            "entries": [
                {
                    "headword": "receive",
                    "language": "en",
                    "pos": "verb",
                    "meanings": ["গ্রহণ করা"],
                    "translations": ["গ্রহণ করা"]
                }
            ],
            "validWords": ["hello", "spelling", "cart", "cant"],
            "frequency": [["receive", 100], ["spelling", 50]]
        }))
        .unwrap()
    }

    #[test]
    fn parses_valid_pack_and_rejects_invalid_metadata() {
        let path = Path::new("test.lekhokdict");
        let (data, lexicon, status) = parse_and_build(test_pack_json(), path).unwrap();
        assert_eq!(data.id, "test-open-dict");
        assert_eq!(status.license, "CC-BY-SA-4.0");
        assert_eq!(status.sha256.len(), 64);
        assert!(status.installed);
        assert_eq!(lexicon.lookup("receive").len(), 1);
        assert_eq!(lexicon.typo_fixes("speling").len(), 1);

        let mut bad = serde_json::from_slice::<serde_json::Value>(&test_pack_json()).unwrap();
        bad["license"] = serde_json::Value::String(String::new());
        assert!(parse_and_build(serde_json::to_vec(&bad).unwrap(), path).is_err());
        assert!(parse_and_build(b"not json".to_vec(), path).is_err());
    }
}
