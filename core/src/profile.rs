use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::model::{Preferences, Stats};

/// Version 4 adds portable removal tombstones for repaired/deleted phrases and
/// correction memory. Older profiles are upgraded in `Engine::apply_profile`.
pub const CURRENT_VERSION: u32 = 4;

/// Stable marker for exported/imported profiles. It lets a future shell
/// reject an unrelated JSON file before attempting a migration.
pub const PROFILE_FORMAT: &str = "lekhok-profile";

/// On-disk profile. JSON for the first build; the plan's production target
/// is SQLite + SQLCipher, migrated in Rust (see docs/architecture.md).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileFile {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default)]
    pub words: Vec<(String, u32)>,
    #[serde(default)]
    pub bigrams: Vec<((String, String), u32)>,
    #[serde(default)]
    pub trigrams: Vec<((String, String, String), u32)>,
    #[serde(default)]
    pub phrases: Vec<(String, u32)>,
    #[serde(default)]
    pub forgotten: Vec<String>,
    /// User correction memory (typed form → accepted replacement), the first
    /// tier of the correction hierarchy. Only explicit accepts are recorded.
    #[serde(default)]
    pub corrections: Vec<(String, String)>,
    /// Phrases explicitly removed/repaired; sync merges keep them removed.
    #[serde(default)]
    pub removed_phrases: Vec<String>,
    /// Typed correction keys explicitly removed/repaired; sync keeps them gone.
    #[serde(default)]
    pub removed_corrections: Vec<String>,
    /// Last-seen logical clock per word for recency tie-breaking.
    #[serde(default)]
    pub recency: Vec<(String, u64)>,
    #[serde(default)]
    pub disabled_apps: Vec<String>,
    #[serde(default)]
    pub preferences: Preferences,
    #[serde(default)]
    pub stats: Stats,
    #[serde(default)]
    pub updated_at_ms: u64,
}

fn default_version() -> u32 {
    CURRENT_VERSION
}

fn default_format() -> String {
    PROFILE_FORMAT.to_string()
}

impl Default for ProfileFile {
    fn default() -> Self {
        Self {
            version: default_version(),
            format: default_format(),
            words: Vec::new(),
            bigrams: Vec::new(),
            trigrams: Vec::new(),
            phrases: Vec::new(),
            forgotten: Vec::new(),
            corrections: Vec::new(),
            removed_phrases: Vec::new(),
            removed_corrections: Vec::new(),
            recency: Vec::new(),
            disabled_apps: Vec::new(),
            preferences: Preferences::default(),
            stats: Stats::default(),
            updated_at_ms: 0,
        }
    }
}

pub fn to_bytes(profile: &ProfileFile) -> io::Result<Vec<u8>> {
    serde_json::to_vec_pretty(profile).map_err(io::Error::other)
}

/// Write already-serialized (or encrypted) profile bytes atomically.
pub fn write_atomic_bytes(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let tmp = temp_path(path);
    let result = (|| -> io::Result<()> {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        replace_file(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// Write to a unique temporary file, flush it, then replace the destination in
/// one step. The destination survives a crash and is never left half-written.
pub fn save_atomic(path: &Path, profile: &ProfileFile) -> io::Result<()> {
    write_atomic_bytes(path, &to_bytes(profile)?)
}

fn temp_path(path: &Path) -> PathBuf {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("profile.json");
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    parent.join(format!(".{name}.{}.{unique}.tmp", std::process::id()))
}

#[cfg(windows)]
fn replace_file(from: &Path, to: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };

    let from: Vec<u16> = from
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let to: Vec<u16> = to
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let ok = unsafe {
        MoveFileExW(
            from.as_ptr(),
            to.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn replace_file(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}

/// Read and validate a profile. A v1/v2 profile without the v3 format marker is
/// migrated by serde defaults; a v3 file must carry the marker, and a profile
/// written by a newer build is rejected instead of silently losing fields.
pub fn load(path: &Path) -> io::Result<ProfileFile> {
    load_bytes(&fs::read(path)?)
}

pub fn load_bytes(bytes: &[u8]) -> io::Result<ProfileFile> {
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(io::Error::other)?;
    let version = value
        .get("version")
        .and_then(|version| version.as_u64())
        .unwrap_or(CURRENT_VERSION as u64);
    if version > CURRENT_VERSION as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "profile was written by a newer Lekhok build",
        ));
    }
    if version >= 3
        && value.get("format").and_then(|format| format.as_str()) != Some(PROFILE_FORMAT)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not a Lekhok profile",
        ));
    }
    serde_json::from_value(value).map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::BengaliScheme;

    fn unique_dir(tag: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "lekhok-profile-{tag}-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn v2_profiles_get_v3_defaults() {
        let dir = unique_dir("v2");
        let path = dir.join("profile.json");
        fs::write(&path, br#"{"version":2,"words":[["hello",3]]}"#).unwrap();
        let profile = load(&path).unwrap();
        assert_eq!(profile.version, 2);
        assert_eq!(profile.format, PROFILE_FORMAT);
        assert_eq!(profile.preferences.bengali_scheme, BengaliScheme::Avro);
        assert_eq!(profile.words, vec![("hello".to_string(), 3)]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn portable_json_uses_camel_case_and_a_format_marker() {
        let mut profile = ProfileFile::default();
        profile.preferences.bengali_scheme = BengaliScheme::UniBijoy;
        let value = serde_json::to_value(&profile).unwrap();
        assert_eq!(value["version"], CURRENT_VERSION);
        assert_eq!(value["format"], PROFILE_FORMAT);
        assert_eq!(value["preferences"]["bengaliScheme"], "unibijoy");
        assert!(value["preferences"].get("bengali_scheme").is_none());
    }

    #[test]
    fn atomic_save_replaces_an_existing_profile_and_leaves_no_temp_file() {
        let dir = unique_dir("atomic");
        let path = dir.join("nested/profile.json");
        let mut first = ProfileFile::default();
        first.stats.words_saved = 1;
        save_atomic(&path, &first).unwrap();
        let mut second = ProfileFile::default();
        second.stats.words_saved = 7;
        second.preferences.bengali_scheme = BengaliScheme::UniBijoy;
        save_atomic(&path, &second).unwrap();

        let loaded = load(&path).unwrap();
        assert_eq!(loaded.stats.words_saved, 7);
        assert_eq!(loaded.preferences.bengali_scheme, BengaliScheme::UniBijoy);
        let temp_files = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
            .count();
        assert_eq!(temp_files, 0);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn foreign_corrupt_and_future_profiles_are_rejected() {
        let dir = unique_dir("reject");
        let path = dir.join("profile.json");

        fs::write(&path, b"{not json").unwrap();
        assert!(load(&path).is_err());

        fs::write(&path, br#"{"hello":"world"}"#).unwrap();
        assert!(load(&path).is_err());

        fs::write(&path, br#"{"version":3}"#).unwrap();
        assert!(load(&path).is_err());

        fs::write(&path, br#"{"version":99,"format":"lekhok-profile"}"#).unwrap();
        assert!(load(&path).is_err());

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn arbitrary_json_bytes_are_rejected_without_panicking() {
        let dir = unique_dir("fuzz");
        let path = dir.join("profile.json");
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        for _ in 0..2_000 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let length = (state % 96) as usize;
            let mut bytes = Vec::with_capacity(length);
            for _ in 0..length {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                bytes.push((state & 0xff) as u8);
            }
            fs::write(&path, &bytes).unwrap();
            let _ = load(&path);
        }
        let _ = fs::remove_dir_all(dir);
    }
}
