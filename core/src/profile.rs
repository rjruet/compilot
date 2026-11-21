use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::model::{Preferences, Stats};

/// Version 2 adds the safe "unverified apps ship off" migration. Older
/// profiles are upgraded in `Engine::apply_profile`.
pub const CURRENT_VERSION: u32 = 2;

/// On-disk profile. JSON for the first build; the plan's production target
/// is SQLite + SQLCipher, migrated in Rust (see docs/architecture.md).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileFile {
    #[serde(default = "default_version")]
    pub version: u32,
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

impl Default for ProfileFile {
    fn default() -> Self {
        Self {
            version: default_version(),
            words: Vec::new(),
            bigrams: Vec::new(),
            trigrams: Vec::new(),
            phrases: Vec::new(),
            forgotten: Vec::new(),
            disabled_apps: Vec::new(),
            preferences: Preferences::default(),
            stats: Stats::default(),
            updated_at_ms: 0,
        }
    }
}

/// Write to a temporary file then rename, so a crash never corrupts the
/// user's learning profile.
pub fn save_atomic(path: &Path, profile: &ProfileFile) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let tmp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(profile).map_err(io::Error::other)?;
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn load(path: &Path) -> io::Result<ProfileFile> {
    let bytes = fs::read(path)?;
    serde_json::from_slice(&bytes).map_err(io::Error::other)
}
