//! Offline dictionary pack storage, verification and local lookup.
//!
//! Packs are plain JSON `.lekhokdict` files with an explicit manifest section
//! (id, version, license, source, attribution). The desktop shell verifies the
//! fields and copies a valid pack into app data; the shared core builds the
//! in-memory index. No user text is stored or logged.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use lekhok_core::digest::sha256_hex;
use lekhok_core::lexicon::{
    DictionaryEntry, DictionaryLexicon, DictionaryPackData, DictionaryTypoFix,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager};

const PACK_FILE_NAME: &str = "dictionary-pack.lekhokdict";
const SHARED_PACK_FILE_NAME: &str = "shared-dictionary.lekhokdict";
const MAX_PACK_BYTES: u64 = 64 * 1024 * 1024;
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(180);
const DOWNLOAD_EVENT: &str = "lekhok-dictionary-download";
const SHARED_SYNC_EVENT: &str = "lekhok-shared-dictionary-sync";

/// One downloadable open-license pack. URLs, byte size and SHA-256 are pinned
/// here; a download is installed only after exact size and SHA-256 match.
#[derive(Debug, Clone)]
pub struct DictionaryCatalogPack {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub description: &'static str,
    pub languages: &'static str,
    pub entry_count: u64,
    pub valid_word_count: u64,
    pub license: &'static str,
    pub attribution: &'static str,
    pub source: &'static str,
    pub release_url: &'static str,
    pub url: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

/// Open offline EN<->BN dictionary pack published as a data release. The app
/// UI lists this entry in Settings -> Offline Dictionary; nothing downloads
/// until the user clicks Download & install.
pub const CATALOG: &[DictionaryCatalogPack] = &[DictionaryCatalogPack {
    id: "lekhok-open-bn-en",
    name: "Open English and Bengali dictionary",
    version: "2026.12.16",
    description:
        "Offline meanings and typo dictionary for English and Bengali from open Wiktionary, Wikidata and AOSP data.",
    languages: "English <-> Bengali",
    entry_count: 79_993,
    valid_word_count: 398_000,
    license: "CC-BY-SA-4.0 AND CC-BY-SA-3.0 AND CC-BY-4.0 AND CC0-1.0 AND Apache-2.0",
    attribution: "Wiktionary contributors (CC BY-SA 4.0/3.0, GFDL); Wikidata contributors (CC0); Bengal Bird/bn-en-dictionary (CC BY-SA 3.0); AOSP LatinIME word list (Apache-2.0); tahmid02016/bangla-wordlist (public domain); Leipzig Corpora Collection (CC BY 4.0); bangla-english-banglish-pairs (CC BY 4.0)",
    source: "https://kaikki.org/dictionary/Bengali/; https://kaikki.org/dictionary/English/; https://www.npmjs.com/package/bn-en-dictionary; https://github.com/open-dict-data/wikidict-en; https://github.com/wasi-master/wmkeyboard-data",
    release_url: "https://github.com/rjruet/compilot-release/releases/tag/dictionary-2026.12.16",
    url: "https://github.com/rjruet/compilot-release/releases/download/dictionary-2026.12.16/lekhok-open-bn-en-2026.12.16.lekhokdict",
    bytes: 20_664_261,
    sha256: "e58f204c7510c8bc7019420fb998e32f898a814ad642f8f9b525765b32424cfe",
}];

/// Versioned shared side dictionary asset published in the public release
/// repository. It is synced explicitly from Settings -> Offline Dictionary and
/// verified by exact bytes and SHA-256 before entering the local cache.
pub const SHARED_CATALOG: &[DictionaryCatalogPack] = &[DictionaryCatalogPack {
    id: "lekhok-shared-side",
    name: "Lekhok shared side dictionary",
    version: "2026.12.18",
    description:
        "Open-license community-reviewed side dictionary for extra English and Bengali meanings, synced from the public release catalog.",
    languages: "English <-> Bengali",
    entry_count: 24,
    valid_word_count: 24,
    license: "CC-BY-SA-4.0 AND CC-BY-SA-3.0 AND CC-BY-4.0 AND CC0-1.0 AND Apache-2.0",
    attribution: "Wiktionary contributors (CC BY-SA 4.0/3.0, GFDL); Wikidata contributors (CC0); Bengal Bird/bn-en-dictionary (CC BY-SA 3.0); AOSP LatinIME word list (Apache-2.0); tahmid02016/bangla-wordlist (public domain); Leipzig Corpora Collection (CC BY 4.0); bangla-english-banglish-pairs (CC BY 4.0)",
    source: "https://kaikki.org/dictionary/Bengali/; https://kaikki.org/dictionary/English/; https://www.npmjs.com/package/bn-en-dictionary; https://github.com/open-dict-data/wikidict-en; https://github.com/wasi-master/wmkeyboard-data",
    release_url: "https://github.com/rjruet/compilot-release/releases/tag/shared-dictionary-2026.12.18",
    url: "https://github.com/rjruet/compilot-release/releases/download/shared-dictionary-2026.12.18/lekhok-shared-side-2026.12.18.lekhokdict",
    bytes: 4_802,
    sha256: "14ca7e8c827b42101b59abfbc5c3973e2813a14169b0a6aa4c2bc8a2628c7050",
}];

pub fn shared_catalog_entry() -> &'static DictionaryCatalogPack {
    &SHARED_CATALOG[0]
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DictionaryCatalogEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub languages: String,
    pub entry_count: u64,
    pub valid_word_count: u64,
    pub license: String,
    pub attribution: String,
    pub source: String,
    pub release_url: String,
    pub download_url: String,
    pub bytes: u64,
    pub sha256: String,
    pub installed: bool,
    pub installed_version: String,
}

pub fn catalog_entry(id: &str) -> Option<&'static DictionaryCatalogPack> {
    CATALOG.iter().find(|entry| entry.id == id)
}

pub fn catalog_with_status(status: &DictionaryStatus) -> Vec<DictionaryCatalogEntry> {
    CATALOG
        .iter()
        .map(|pack| {
            let installed = status.installed && status.id == pack.id;
            DictionaryCatalogEntry {
                id: pack.id.to_string(),
                name: pack.name.to_string(),
                version: pack.version.to_string(),
                description: pack.description.to_string(),
                languages: pack.languages.to_string(),
                entry_count: pack.entry_count,
                valid_word_count: pack.valid_word_count,
                license: pack.license.to_string(),
                attribution: pack.attribution.to_string(),
                source: pack.source.to_string(),
                release_url: pack.release_url.to_string(),
                download_url: pack.url.to_string(),
                bytes: pack.bytes,
                sha256: pack.sha256.to_string(),
                installed,
                installed_version: if installed {
                    status.version.clone()
                } else {
                    String::new()
                },
            }
        })
        .collect()
}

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
    shared_status: DictionaryStatus,
    shared_data: Option<Arc<DictionaryPackData>>,
    shared_lexicon: Option<Arc<DictionaryLexicon>>,
}

pub struct DictionaryState {
    cache: Mutex<DictionaryCache>,
    downloading: AtomicBool,
}

impl DictionaryState {
    pub fn new() -> Self {
        Self {
            cache: Mutex::new(DictionaryCache::default()),
            downloading: AtomicBool::new(false),
        }
    }

    pub fn load_existing(&self, app: &tauri::AppHandle) {
        let primary = pack_path(app);
        let shared = shared_pack_path(app);
        let loaded_primary = primary
            .as_deref()
            .and_then(|path| fs::read(path).ok())
            .and_then(|bytes| {
                parse_and_build(bytes, primary.as_deref().unwrap_or(Path::new(""))).ok()
            });
        let loaded_shared = shared
            .as_deref()
            .and_then(|path| fs::read(path).ok())
            .and_then(|bytes| {
                parse_and_build(bytes, shared.as_deref().unwrap_or(Path::new(""))).ok()
            });
        if let Ok(mut cache) = self.cache.lock() {
            if let Some((data, lexicon, status)) = loaded_primary {
                cache.status = status;
                cache.data = Some(Arc::new(data));
                cache.lexicon = Some(Arc::new(lexicon));
            }
            if let Some((data, lexicon, status)) = loaded_shared {
                cache.shared_status = status;
                cache.shared_data = Some(Arc::new(data));
                cache.shared_lexicon = Some(Arc::new(lexicon));
            }
        }
    }

    pub fn install_from_path(
        &self,
        app: &tauri::AppHandle,
        source_path: &Path,
    ) -> Result<DictionaryStatus, String> {
        self.install_from_path_checked(app, source_path, None)
    }

    fn install_from_path_checked(
        &self,
        app: &tauri::AppHandle,
        source_path: &Path,
        expected: Option<(&str, &str)>,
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
        if let Some((expected_id, expected_version)) = expected {
            if data.id != expected_id || data.version != expected_version {
                return Err(
                    "The downloaded dictionary pack does not match the catalog entry.".into(),
                );
            }
        }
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

    pub fn catalog(&self) -> Vec<DictionaryCatalogEntry> {
        catalog_with_status(&self.status())
    }

    /// Explicit user-triggered online download: HTTPS fetch with progress
    /// events, exact byte-count and SHA-256 verification, then the same atomic
    /// install path as a local `.lekhokdict` file. Never called from typing.
    pub fn download_and_install(
        &self,
        app: &AppHandle,
        id: &str,
    ) -> Result<DictionaryStatus, String> {
        if self.downloading.swap(true, Ordering::SeqCst) {
            return Err("A dictionary pack download is already in progress.".into());
        }
        let result = self.download_and_install_inner(app, id);
        self.downloading.store(false, Ordering::SeqCst);
        result
    }

    fn download_and_install_inner(
        &self,
        app: &AppHandle,
        id: &str,
    ) -> Result<DictionaryStatus, String> {
        let entry = catalog_entry(id)
            .ok_or_else(|| "That dictionary pack is not in the available list.".to_string())?;
        if !entry.url.starts_with("https://")
            || entry.bytes == 0
            || entry.bytes > MAX_PACK_BYTES
            || entry.sha256.len() != 64
            || !entry.sha256.chars().all(|ch| ch.is_ascii_hexdigit())
        {
            return Err("That dictionary pack entry is not downloadable.".into());
        }
        let app_data = app
            .path()
            .app_data_dir()
            .map_err(|error| format!("No app data folder: {error}"))?;
        fs::create_dir_all(&app_data).map_err(|error| error.to_string())?;
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let temp_path = app_data.join(format!(
            "dictionary-pack-{}-{nonce}.download.tmp",
            std::process::id()
        ));
        let result = self.download_verified(app, entry, &temp_path);
        let _ = fs::remove_file(&temp_path);
        result
    }

    fn fetch_verified(
        &self,
        app: &AppHandle,
        entry: &DictionaryCatalogPack,
        temp_path: &Path,
        event_name: &str,
    ) -> Result<(), String> {
        if !entry.url.starts_with("https://")
            || entry.bytes == 0
            || entry.bytes > MAX_PACK_BYTES
            || entry.sha256.len() != 64
            || !entry.sha256.chars().all(|ch| ch.is_ascii_hexdigit())
        {
            return Err("That dictionary pack entry is not downloadable.".into());
        }
        let agent = lekhok_core::ai::http_agent();
        let response = agent
            .get(entry.url)
            .timeout(DOWNLOAD_TIMEOUT)
            .set(
                "User-Agent",
                &format!("Lekhok/{}", env!("CARGO_PKG_VERSION")),
            )
            .call()
            .map_err(|error| format!("Could not download the dictionary pack: {error}"))?;
        if let Some(length) = response
            .header("Content-Length")
            .and_then(|value| value.trim().parse::<u64>().ok())
        {
            if length > entry.bytes || length > MAX_PACK_BYTES {
                return Err("The dictionary download is larger than expected.".into());
            }
        }
        let mut reader = response.into_reader();
        let mut file = fs::File::create(temp_path)
            .map_err(|error| format!("Could not create the dictionary download: {error}"))?;
        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 64 * 1024];
        let mut downloaded = 0u64;
        let mut last_emit: Option<Instant> = None;
        loop {
            let read = reader
                .read(&mut buffer)
                .map_err(|error| format!("Dictionary download failed: {error}"))?;
            if read == 0 {
                break;
            }
            downloaded = downloaded
                .checked_add(read as u64)
                .ok_or_else(|| "Dictionary download size overflow.".to_string())?;
            if downloaded > entry.bytes || downloaded > MAX_PACK_BYTES {
                return Err("The dictionary download exceeded the expected size.".into());
            }
            file.write_all(&buffer[..read])
                .map_err(|error| format!("Could not write the dictionary download: {error}"))?;
            hasher.update(&buffer[..read]);
            let should_emit = last_emit
                .map(|instant| instant.elapsed() >= Duration::from_millis(200))
                .unwrap_or(true);
            if should_emit {
                let _ = app.emit(
                    event_name,
                    serde_json::json!({
                        "id": entry.id,
                        "phase": "downloading",
                        "downloaded": downloaded,
                        "total": entry.bytes,
                    }),
                );
                last_emit = Some(Instant::now());
            }
        }
        file.flush()
            .map_err(|error| format!("Could not finish the dictionary download: {error}"))?;
        let _ = file.sync_all();
        drop(file);
        if downloaded != entry.bytes {
            return Err(format!(
                "The dictionary download is {downloaded} bytes, expected {}.",
                entry.bytes
            ));
        }
        let actual: String = hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if !actual.eq_ignore_ascii_case(entry.sha256) {
            return Err("The dictionary download failed SHA-256 verification.".into());
        }
        let _ = app.emit(
            event_name,
            serde_json::json!({
                "id": entry.id,
                "phase": "verified",
                "downloaded": downloaded,
                "total": entry.bytes,
            }),
        );
        Ok(())
    }

    fn download_verified(
        &self,
        app: &AppHandle,
        entry: &DictionaryCatalogPack,
        temp_path: &Path,
    ) -> Result<DictionaryStatus, String> {
        self.fetch_verified(app, entry, temp_path, DOWNLOAD_EVENT)?;
        let status =
            self.install_from_path_checked(app, temp_path, Some((entry.id, entry.version)))?;
        let _ = app.emit(
            DOWNLOAD_EVENT,
            serde_json::json!({
                "id": entry.id,
                "phase": "installed",
            }),
        );
        Ok(status)
    }

    /// Explicit user-triggered sync of the shared side dictionary from the
    /// public release catalog. Verifies exact bytes and SHA-256, then writes a
    /// separate local cache file; never touches the primary offline pack and
    /// never uploads anything.
    pub fn shared_sync(&self, app: &AppHandle) -> Result<DictionaryStatus, String> {
        if self.downloading.swap(true, Ordering::SeqCst) {
            return Err("A dictionary pack download is already in progress.".into());
        }
        let result = self.shared_sync_inner(app);
        self.downloading.store(false, Ordering::SeqCst);
        result
    }

    fn shared_sync_inner(&self, app: &AppHandle) -> Result<DictionaryStatus, String> {
        let entry = shared_catalog_entry();
        let app_data = app
            .path()
            .app_data_dir()
            .map_err(|error| format!("No app data folder: {error}"))?;
        fs::create_dir_all(&app_data).map_err(|error| error.to_string())?;
        let destination = app_data.join(SHARED_PACK_FILE_NAME);
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let temp_path = app_data.join(format!(
            "shared-dictionary-{}-{nonce}.download.tmp",
            std::process::id()
        ));
        let fetched = self.fetch_verified(app, entry, &temp_path, SHARED_SYNC_EVENT);
        if let Err(error) = fetched {
            let _ = fs::remove_file(&temp_path);
            let _ = app.emit(
                SHARED_SYNC_EVENT,
                serde_json::json!({
                    "id": entry.id,
                    "phase": "error",
                    "message": error,
                }),
            );
            return Err(error);
        }
        let outcome = (|| -> Result<DictionaryStatus, String> {
            let bytes = fs::read(&temp_path).map_err(|error| error.to_string())?;
            let (data, lexicon, mut status) = parse_and_build(bytes.clone(), &destination)?;
            if data.id != entry.id || data.version != entry.version {
                return Err("The synced side dictionary does not match the catalog entry.".into());
            }
            let tmp = destination.with_extension("lekhokdict.tmp");
            fs::write(&tmp, &bytes).map_err(|error| error.to_string())?;
            fs::rename(&tmp, &destination).map_err(|error| {
                let _ = fs::remove_file(&tmp);
                error.to_string()
            })?;
            status.path = destination.to_string_lossy().into_owned();
            if let Ok(mut cache) = self.cache.lock() {
                cache.shared_status = status.clone();
                cache.shared_data = Some(Arc::new(data));
                cache.shared_lexicon = Some(Arc::new(lexicon));
            }
            Ok(status)
        })();
        let _ = fs::remove_file(&temp_path);
        match outcome {
            Ok(status) => {
                let _ = app.emit(
                    SHARED_SYNC_EVENT,
                    serde_json::json!({
                        "id": entry.id,
                        "phase": "installed",
                        "version": status.version,
                    }),
                );
                Ok(status)
            }
            Err(error) => {
                let _ = app.emit(
                    SHARED_SYNC_EVENT,
                    serde_json::json!({
                        "id": entry.id,
                        "phase": "error",
                        "message": error,
                    }),
                );
                Err(error)
            }
        }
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

    pub fn shared_status(&self) -> DictionaryStatus {
        self.cache
            .lock()
            .map(|cache| cache.shared_status.clone())
            .unwrap_or_default()
    }

    pub fn shared_lookup(&self, query: &str) -> Option<(DictionaryStatus, Vec<DictionaryEntry>)> {
        let (lexicon, status) = {
            let cache = self.cache.lock().ok()?;
            (cache.shared_lexicon.clone()?, cache.shared_status.clone())
        };
        let entries = lexicon.lookup(query);
        if entries.is_empty() {
            return None;
        }
        Some((status, entries))
    }

    /// Exact valid-word check across the installed pack and the synced shared
    /// cache. Pure read-only; used by personal learning to skip spellchecking
    /// and duplicate dictionary words.
    pub fn is_valid_word(&self, word: &str) -> bool {
        let (installed, shared) = match self.cache.lock() {
            Ok(cache) => (cache.lexicon.clone(), cache.shared_lexicon.clone()),
            Err(_) => return false,
        };
        [installed, shared]
            .into_iter()
            .flatten()
            .any(|lexicon| lexicon.is_valid_word(word))
    }

    pub fn typo_fixes(&self, text: &str) -> Vec<DictionaryTypoFix> {
        self.lexicon()
            .map(|lexicon| lexicon.typo_fixes(text))
            .unwrap_or_default()
    }
}

fn shared_pack_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join(SHARED_PACK_FILE_NAME))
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

    #[test]
    fn catalog_entries_are_pinned_and_downloadable() {
        assert!(!CATALOG.is_empty());
        let mut ids = std::collections::HashSet::new();
        for entry in CATALOG {
            assert!(ids.insert(entry.id), "duplicate catalog id {}", entry.id);
            assert!(entry.url.starts_with("https://"));
            assert!(entry.release_url.starts_with("https://"));
            assert!(entry.bytes > 0 && entry.bytes <= MAX_PACK_BYTES);
            assert_eq!(entry.sha256.len(), 64);
            assert!(entry.sha256.chars().all(|ch| ch.is_ascii_hexdigit()));
            assert!(entry
                .id
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'));
            assert!(!entry.name.is_empty());
            assert!(!entry.version.is_empty());
            assert!(!entry.license.is_empty());
            assert!(!entry.attribution.is_empty());
            assert!(!entry.source.is_empty());
            assert!(entry.entry_count > 0);
            assert!(entry.valid_word_count > 0);
        }
        let sample = catalog_entry("lekhok-open-bn-en").expect("published pack listed");
        assert_eq!(sample.version, "2026.12.16");
        assert_eq!(sample.bytes, 20_664_261);
        assert_eq!(
            sample.sha256,
            "e58f204c7510c8bc7019420fb998e32f898a814ad642f8f9b525765b32424cfe"
        );
    }

    #[test]
    fn shared_lookup_uses_separate_shared_cache_only() {
        let state = DictionaryState::new();
        assert!(state.shared_lookup("receive").is_none());
        let (data, lexicon, status) =
            parse_and_build(test_pack_json(), Path::new("shared.lekhokdict")).unwrap();
        {
            let mut cache = state.cache.lock().unwrap();
            cache.shared_status = status;
            cache.shared_data = Some(Arc::new(data));
            cache.shared_lexicon = Some(Arc::new(lexicon));
        }
        let (found_status, entries) = state.shared_lookup("receive").expect("shared cache lookup");
        assert_eq!(found_status.id, "test-open-dict");
        assert_eq!(entries.len(), 1);
        // The shared side cache is separate from the primary offline pack.
        assert!(state.lookup("receive").is_none());
        assert!(!state.shared_status().id.is_empty());
    }

    #[test]
    fn shared_catalog_is_pinned_to_release_repo() {
        assert_eq!(SHARED_CATALOG.len(), 1);
        let entry = shared_catalog_entry();
        assert_eq!(entry.id, "lekhok-shared-side");
        assert_eq!(entry.version, "2026.12.18");
        assert!(entry
            .url
            .starts_with("https://github.com/rjruet/compilot-release/releases/download/shared-dictionary-2026.12.18/"));
        assert!(entry.release_url.starts_with(
            "https://github.com/rjruet/compilot-release/releases/tag/shared-dictionary-2026.12.18"
        ));
        assert_eq!(entry.bytes, 4_802);
        assert_eq!(
            entry.sha256,
            "14ca7e8c827b42101b59abfbc5c3973e2813a14169b0a6aa4c2bc8a2628c7050"
        );
        assert_eq!(entry.sha256.len(), 64);
        assert!(entry.entry_count > 0 && entry.valid_word_count > 0);
        assert!(!entry.license.is_empty());
        assert!(!entry.attribution.is_empty());
        assert!(!entry.source.is_empty());
    }

    #[test]
    fn catalog_status_marks_installed_id_and_version() {
        let empty = catalog_with_status(&DictionaryStatus::default());
        assert!(empty.iter().all(|entry| !entry.installed));
        let installed = DictionaryStatus {
            installed: true,
            id: "lekhok-open-bn-en".into(),
            version: "2026.12.16".into(),
            ..Default::default()
        };
        let listed = catalog_with_status(&installed);
        let item = listed
            .iter()
            .find(|entry| entry.id == "lekhok-open-bn-en")
            .expect("catalog entry");
        assert!(item.installed);
        assert_eq!(item.installed_version, "2026.12.16");
        assert!(catalog_entry("missing-pack").is_none());
        let other = DictionaryStatus {
            installed: true,
            id: "some-other-pack".into(),
            version: "1".into(),
            ..Default::default()
        };
        assert!(catalog_with_status(&other)
            .iter()
            .all(|entry| !entry.installed));
    }
}
