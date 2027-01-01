//! Visible shared Google Drive sync for one account.
//!
//! All devices signed into the same Google account share one visible
//! `app.lekhok.desktop` folder containing one passphrase-encrypted
//! `lekhok-sync.lekbackup` snapshot. There are no per-device folders or files.
//! Sync downloads the shared snapshot, merges it deterministically with local
//! portable data, applies the merged result, and uploads with a Drive ETag
//! precondition; conflicts re-fetch, re-merge and retry a bounded number of
//! times. Credentials, machine-local settings and binaries never enter the
//! snapshot.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::backup;

pub const DRIVE_SCOPE: &str = backup::DRIVE_SCOPE;
pub const ROOT_FOLDER_NAME: &str = "app.lekhok.desktop";
pub const SHARED_FILE_NAME: &str = "lekhok-sync.lekbackup";
pub const SNAPSHOT_SCHEMA: u32 = 4;
pub const STATE_SCHEMA: u32 = 2;
pub const MAX_SYNC_BYTES: u64 = 64 * 1024 * 1024;
pub const GOOGLE_API_DISCLOSURE_URL: &str =
    "https://developers.google.com/terms/api-services-user-data-policy";

const MAX_LIST_BYTES: u64 = 2 * 1024 * 1024;
const MAX_SYNC_ATTEMPTS: usize = 3;
const DRIVE_API: &str = "https://www.googleapis.com/drive/v3";
const DRIVE_UPLOAD: &str = "https://www.googleapis.com/upload/drive/v3";
const UPLOAD_TIMEOUT: Duration = Duration::from_secs(180);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

// --- Clocked portable data and deterministic merge -------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FieldClock {
    pub updated_at_unix: u64,
    pub device_id: String,
}

impl FieldClock {
    fn is_zero(&self) -> bool {
        self.updated_at_unix == 0 && self.device_id.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClockedValue {
    pub value: Value,
    pub clock: FieldClock,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PortableData {
    pub settings: BTreeMap<String, Value>,
    pub app_enabled: BTreeMap<String, bool>,
    pub app_disabled: BTreeMap<String, bool>,
    pub app_styles: BTreeMap<String, Option<String>>,
    pub ai_config: Option<Value>,
    pub dictionary_packs: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StoredClocks {
    pub settings: BTreeMap<String, FieldClock>,
    pub app_enabled: BTreeMap<String, FieldClock>,
    pub app_disabled: BTreeMap<String, FieldClock>,
    pub app_styles: BTreeMap<String, FieldClock>,
    pub ai_config: Option<FieldClock>,
    pub dictionary_packs: BTreeMap<String, FieldClock>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalSyncState {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub device_id: String,
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub account_key: Option<String>,
    #[serde(default)]
    pub account_label: Option<String>,
    #[serde(default)]
    pub root_folder_id: Option<String>,
    #[serde(default)]
    pub shared_file_id: Option<String>,
    #[serde(default)]
    pub confirmed_folder_id: Option<String>,
    #[serde(default)]
    pub confirmed_at_unix: Option<u64>,
    #[serde(default)]
    pub last_sync_unix: Option<u64>,
    #[serde(default)]
    pub last_sync_summary: Option<String>,
    #[serde(default)]
    pub last_seen_max_clock: u64,
    #[serde(default)]
    pub clocks: StoredClocks,
    #[serde(default)]
    pub last_known: Option<PortableData>,
    #[serde(default)]
    pub snapshot_updated_at_unix: Option<u64>,
    #[serde(default)]
    pub last_snapshot_writer: Option<String>,
    #[serde(default)]
    pub profile_clock: FieldClock,
    #[serde(default)]
    pub last_known_profile_fingerprint: String,
    /// Hashed tombstone keys (`kind:sha256(lower-word)`) with their clocks.
    /// Learned words themselves never enter this machine-local state file.
    #[serde(default)]
    pub tombstone_clocks: BTreeMap<String, FieldClock>,
    #[serde(default)]
    pub tombstone_clears: BTreeMap<String, FieldClock>,
    #[serde(default)]
    pub last_remote_etag: Option<String>,
    #[serde(default)]
    pub legacy_checked: bool,
    #[serde(default)]
    pub needs_reconnect: bool,
    #[serde(default)]
    pub last_error: Option<String>,
}

impl LocalSyncState {
    pub fn new(device_id: String) -> Self {
        Self {
            schema: STATE_SCHEMA,
            device_id,
            scope: String::new(),
            account_key: None,
            account_label: None,
            root_folder_id: None,
            shared_file_id: None,
            confirmed_folder_id: None,
            confirmed_at_unix: None,
            last_sync_unix: None,
            last_sync_summary: None,
            last_seen_max_clock: 0,
            clocks: StoredClocks::default(),
            last_known: None,
            snapshot_updated_at_unix: None,
            last_snapshot_writer: None,
            profile_clock: FieldClock::default(),
            last_known_profile_fingerprint: String::new(),
            tombstone_clocks: BTreeMap::new(),
            tombstone_clears: BTreeMap::new(),
            last_remote_etag: None,
            legacy_checked: false,
            needs_reconnect: false,
            last_error: None,
        }
    }

    pub fn update_device_id(&mut self, device_id: &str) {
        if self.device_id.trim().is_empty() {
            self.device_id = device_id.to_string();
        }
        self.schema = STATE_SCHEMA;
    }

    pub fn reset_account_binding(&mut self) {
        self.scope.clear();
        self.account_key = None;
        self.account_label = None;
        self.root_folder_id = None;
        self.shared_file_id = None;
        self.confirmed_folder_id = None;
        self.confirmed_at_unix = None;
        self.last_remote_etag = None;
        self.needs_reconnect = false;
        self.last_error = None;
        self.last_sync_summary = None;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncSnapshot {
    pub schema: u32,
    pub app_version: String,
    pub updated_at_unix: u64,
    pub writer_device_id: String,
    #[serde(default)]
    pub profile_clock: FieldClock,
    /// Hashed tombstone clear events (`kind:sha256(lower-word)` -> clock).
    /// A clear newer than the matching tombstone clock wins the merge, so
    /// re-learned/repaired words can be un-forgotten across devices.
    #[serde(default)]
    pub tombstone_clears: BTreeMap<String, FieldClock>,
    #[serde(default)]
    pub tombstone_clocks: BTreeMap<String, FieldClock>,
    pub profile: lekhok_core::profile::ProfileFile,
    pub settings: BTreeMap<String, ClockedValue>,
    pub app_enabled: BTreeMap<String, ClockedValue>,
    pub app_disabled: BTreeMap<String, ClockedValue>,
    pub app_styles: BTreeMap<String, ClockedValue>,
    pub ai_config: Option<ClockedValue>,
    pub dictionary_packs: BTreeMap<String, ClockedValue>,
}

impl PartialEq for SyncSnapshot {
    fn eq(&self, other: &Self) -> bool {
        serde_json::to_value(self).ok() == serde_json::to_value(other).ok()
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncOutcome {
    pub portable: PortableData,
    pub profile: lekhok_core::profile::ProfileFile,
    pub uploaded: bool,
    pub remote_entries: usize,
    pub duplicate_files: usize,
    pub message: String,
}

pub fn device_short_id(device_id: &str) -> String {
    let cleaned: String = device_id
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase())
        .take(8)
        .collect();
    if cleaned.is_empty() {
        "device".to_string()
    } else {
        cleaned
    }
}

pub fn state_path(app_data_dir: &Path) -> std::path::PathBuf {
    app_data_dir.join("lekhok-sync-state.json")
}

pub fn load_state(path: &Path, device_id: &str) -> LocalSyncState {
    let mut state = fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<LocalSyncState>(&text).ok())
        .unwrap_or_else(|| LocalSyncState::new(device_id.to_string()));
    state.update_device_id(device_id);
    state
}

pub fn save_state(path: &Path, state: &LocalSyncState) -> Result<(), String> {
    let text = serde_json::to_string_pretty(state).map_err(|error| error.to_string())?;
    lekhok_core::profile::write_atomic_bytes(path, text.as_bytes())
        .map_err(|error| format!("Could not save sync state: {error}"))
}

fn next_clock(state: &mut LocalSyncState, now: u64, device_id: &str) -> FieldClock {
    let next = now.max(state.last_seen_max_clock.saturating_add(1));
    state.last_seen_max_clock = next;
    FieldClock {
        updated_at_unix: next,
        device_id: device_id.to_string(),
    }
}

fn update_clock_map(
    map: &mut BTreeMap<String, FieldClock>,
    key: &str,
    changed: bool,
    last_seen_max_clock: &mut u64,
    now: u64,
    device_id: &str,
) -> FieldClock {
    if changed {
        let next = now.max(last_seen_max_clock.saturating_add(1));
        *last_seen_max_clock = next;
        let clock = FieldClock {
            updated_at_unix: next,
            device_id: device_id.to_string(),
        };
        map.insert(key.to_string(), clock.clone());
        clock
    } else {
        let clock = map.get(key).cloned().unwrap_or_default();
        map.entry(key.to_string()).or_insert_with(|| clock.clone());
        clock
    }
}

fn hash_word(word: &str) -> String {
    let mut digest = Sha256::new();
    digest.update(word.to_lowercase().as_bytes());
    digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn tombstone_key(kind: &str, word: &str) -> String {
    format!("{}:{}", kind, hash_word(word))
}

/// Canonical fingerprint of learned-data content only. Device-local fields
/// (stats counters, engine preferences, engine-side disabled apps) are zeroed
/// first so two devices with identical learned data converge to one snapshot
/// instead of alternating uploads forever.
pub fn canonical_profile_fingerprint(profile: &lekhok_core::profile::ProfileFile) -> String {
    let mut stable = profile.clone();
    stable.stats = Default::default();
    stable.preferences = Default::default();
    stable.disabled_apps = Vec::new();
    stable.words.sort();
    stable.bigrams.sort();
    stable.trigrams.sort();
    stable.phrases.sort();
    stable.forgotten.sort();
    stable.corrections.sort();
    stable.removed_phrases.sort();
    stable.removed_corrections.sort();
    stable.recency.sort();
    let bytes = serde_json::to_vec(&stable).unwrap_or_default();
    let mut digest = Sha256::new();
    digest.update(bytes);
    digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn sanitized_sync_profile(
    profile: lekhok_core::profile::ProfileFile,
) -> lekhok_core::profile::ProfileFile {
    let mut profile = profile;
    profile.stats = Default::default();
    profile.preferences = Default::default();
    profile.disabled_apps = Vec::new();
    profile
}

fn current_tombstone_keys(profile: &lekhok_core::profile::ProfileFile) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for word in &profile.forgotten {
        keys.insert(tombstone_key("forgotten", word));
    }
    for phrase in &profile.removed_phrases {
        keys.insert(tombstone_key("phrase", phrase));
    }
    for typed in &profile.removed_corrections {
        keys.insert(tombstone_key("correction", typed));
    }
    keys
}

/// Build this device's clocked snapshot from current portable data. Fields
/// changed since the last known/merged snapshot get a new hybrid logical
/// clock; unchanged values keep their existing clock.
pub fn local_snapshot(
    state: &mut LocalSyncState,
    portable: &PortableData,
    profile: lekhok_core::profile::ProfileFile,
    app_version: &str,
    now: u64,
) -> SyncSnapshot {
    let device_id = state.device_id.clone();
    let first = state.last_known.is_none();
    let previous = state.last_known.clone().unwrap_or_default();
    let mut any_change = false;

    // Learned-data revision: bump the profile clock only when canonical
    // learned content actually changed, and record tombstone clears so a
    // re-learned/repaired word can win over an older removal on other devices.
    let profile = sanitized_sync_profile(profile);
    let fingerprint = canonical_profile_fingerprint(&profile);
    let profile_changed = fingerprint != state.last_known_profile_fingerprint;
    if profile_changed {
        any_change = true;
        state.profile_clock = next_clock(state, now, &device_id);
        state.last_known_profile_fingerprint = fingerprint;
    }
    let profile_clock = state.profile_clock.clone();
    let current_keys = current_tombstone_keys(&profile);
    let previous_keys: BTreeSet<String> = state.tombstone_clocks.keys().cloned().collect();
    for key in &current_keys {
        if !previous_keys.contains(key) {
            state
                .tombstone_clocks
                .insert(key.clone(), profile_clock.clone());
        }
    }
    for key in &previous_keys {
        if !current_keys.contains(key) {
            state.tombstone_clocks.remove(key);
            state
                .tombstone_clears
                .insert(key.clone(), profile_clock.clone());
        }
    }

    let mut settings = BTreeMap::new();
    for (key, value) in &portable.settings {
        let changed = !first && previous.settings.get(key) != Some(value);
        if changed {
            any_change = true;
        }
        let clock = update_clock_map(
            &mut state.clocks.settings,
            key,
            changed,
            &mut state.last_seen_max_clock,
            now,
            &device_id,
        );
        settings.insert(
            key.clone(),
            ClockedValue {
                value: value.clone(),
                clock,
            },
        );
    }

    let mut app_enabled = BTreeMap::new();
    let app_keys: BTreeSet<String> = previous
        .app_enabled
        .keys()
        .chain(portable.app_enabled.keys())
        .chain(state.clocks.app_enabled.keys())
        .cloned()
        .collect();
    for key in app_keys {
        let current = portable.app_enabled.get(&key).copied().unwrap_or(false);
        let prev = previous.app_enabled.get(&key).copied().unwrap_or(false);
        let changed = !first && current != prev;
        if changed {
            any_change = true;
        }
        let clock = update_clock_map(
            &mut state.clocks.app_enabled,
            &key,
            changed,
            &mut state.last_seen_max_clock,
            now,
            &device_id,
        );
        if current || !clock.is_zero() {
            app_enabled.insert(
                key,
                ClockedValue {
                    value: json!(current),
                    clock,
                },
            );
        }
    }

    let mut app_disabled = BTreeMap::new();
    let disabled_keys: BTreeSet<String> = previous
        .app_disabled
        .keys()
        .chain(portable.app_disabled.keys())
        .chain(state.clocks.app_disabled.keys())
        .cloned()
        .collect();
    for key in disabled_keys {
        let current = portable.app_disabled.get(&key).copied().unwrap_or(false);
        let prev = previous.app_disabled.get(&key).copied().unwrap_or(false);
        let changed = !first && current != prev;
        if changed {
            any_change = true;
        }
        let clock = update_clock_map(
            &mut state.clocks.app_disabled,
            &key,
            changed,
            &mut state.last_seen_max_clock,
            now,
            &device_id,
        );
        if current || !clock.is_zero() {
            app_disabled.insert(
                key,
                ClockedValue {
                    value: json!(current),
                    clock,
                },
            );
        }
    }

    let mut app_styles = BTreeMap::new();
    let style_keys: BTreeSet<String> = previous
        .app_styles
        .keys()
        .chain(portable.app_styles.keys())
        .chain(state.clocks.app_styles.keys())
        .cloned()
        .collect();
    for key in style_keys {
        let current = portable.app_styles.get(&key).cloned().flatten();
        let prev = previous.app_styles.get(&key).cloned().flatten();
        let changed = !first && current != prev;
        if changed {
            any_change = true;
        }
        let clock = update_clock_map(
            &mut state.clocks.app_styles,
            &key,
            changed,
            &mut state.last_seen_max_clock,
            now,
            &device_id,
        );
        if current.is_some() || !clock.is_zero() {
            app_styles.insert(
                key,
                ClockedValue {
                    value: match current {
                        Some(style) => Value::String(style),
                        None => Value::Null,
                    },
                    clock,
                },
            );
        }
    }

    let mut dictionary_packs = BTreeMap::new();
    // Dictionary metadata is additive: a device without the pack binary keeps
    // uploaded metadata for that pack instead of deleting it from the shared
    // snapshot. Only an actually changed local pack bumps its clock.
    let dict_keys: BTreeSet<String> = previous
        .dictionary_packs
        .keys()
        .chain(portable.dictionary_packs.keys())
        .chain(state.clocks.dictionary_packs.keys())
        .cloned()
        .collect();
    for key in dict_keys {
        let current = portable.dictionary_packs.get(&key);
        let prev = previous.dictionary_packs.get(&key);
        let value = current.or(prev);
        let changed = current.is_some() && !first && current != prev;
        if changed {
            any_change = true;
        }
        let clock = update_clock_map(
            &mut state.clocks.dictionary_packs,
            &key,
            changed,
            &mut state.last_seen_max_clock,
            now,
            &device_id,
        );
        if let Some(value) = value {
            dictionary_packs.insert(
                key,
                ClockedValue {
                    value: value.clone(),
                    clock,
                },
            );
        }
    }

    let ai_changed = !first && portable.ai_config != previous.ai_config;
    if ai_changed {
        any_change = true;
    }
    let ai_clock = if ai_changed {
        let clock = next_clock(state, now, &device_id);
        state.clocks.ai_config = Some(clock.clone());
        clock
    } else {
        let clock = state.clocks.ai_config.clone().unwrap_or_default();
        state.clocks.ai_config = Some(clock.clone());
        clock
    };
    let ai_config = portable.ai_config.as_ref().map(|value| ClockedValue {
        value: value.clone(),
        clock: ai_clock,
    });

    let mut updated_at = state.snapshot_updated_at_unix.unwrap_or(now);
    if first || any_change {
        updated_at = now.max(updated_at);
        state.snapshot_updated_at_unix = Some(updated_at);
        state.last_snapshot_writer = Some(device_id.clone());
    }
    let writer_device_id = state
        .last_snapshot_writer
        .clone()
        .unwrap_or_else(|| device_id.clone());
    state.last_known = Some(portable.clone());

    SyncSnapshot {
        schema: SNAPSHOT_SCHEMA,
        app_version: app_version.to_string(),
        updated_at_unix: updated_at,
        writer_device_id,
        profile_clock,
        tombstone_clears: state.tombstone_clears.clone(),
        tombstone_clocks: state.tombstone_clocks.clone(),
        profile,
        settings,
        app_enabled,
        app_disabled,
        app_styles,
        ai_config,
        dictionary_packs,
    }
}

/// When the account has no shared snapshot yet, this device creates the first
/// uploaded snapshot and stamps every portable field with a real clock.
pub fn initialize_all_clocks(state: &mut LocalSyncState, snapshot: &mut SyncSnapshot, now: u64) {
    let device_id = state.device_id.clone();
    for (key, entry) in snapshot.settings.iter_mut() {
        if entry.clock.is_zero() {
            entry.clock = next_clock(state, now, &device_id);
            state
                .clocks
                .settings
                .insert(key.clone(), entry.clock.clone());
        }
    }
    for (key, entry) in snapshot.app_enabled.iter_mut() {
        if entry.clock.is_zero() {
            entry.clock = next_clock(state, now, &device_id);
            state
                .clocks
                .app_enabled
                .insert(key.clone(), entry.clock.clone());
        }
    }
    for (key, entry) in snapshot.app_disabled.iter_mut() {
        if entry.clock.is_zero() {
            entry.clock = next_clock(state, now, &device_id);
            state
                .clocks
                .app_disabled
                .insert(key.clone(), entry.clock.clone());
        }
    }
    for (key, entry) in snapshot.app_styles.iter_mut() {
        if entry.clock.is_zero() {
            entry.clock = next_clock(state, now, &device_id);
            state
                .clocks
                .app_styles
                .insert(key.clone(), entry.clock.clone());
        }
    }
    for (key, entry) in snapshot.dictionary_packs.iter_mut() {
        if entry.clock.is_zero() {
            entry.clock = next_clock(state, now, &device_id);
            state
                .clocks
                .dictionary_packs
                .insert(key.clone(), entry.clock.clone());
        }
    }
    if let Some(entry) = snapshot.ai_config.as_mut() {
        if entry.clock.is_zero() {
            entry.clock = next_clock(state, now, &device_id);
            state.clocks.ai_config = Some(entry.clock.clone());
        }
    }
    if snapshot.profile_clock.is_zero() {
        snapshot.profile_clock = next_clock(state, now, &device_id);
    }
    state.profile_clock = snapshot.profile_clock.clone();
    for key in current_tombstone_keys(&snapshot.profile) {
        snapshot
            .tombstone_clocks
            .entry(key.clone())
            .or_insert_with(|| snapshot.profile_clock.clone());
        state
            .tombstone_clocks
            .entry(key)
            .or_insert_with(|| snapshot.profile_clock.clone());
    }
    snapshot.updated_at_unix = now.max(snapshot.updated_at_unix);
    snapshot.writer_device_id = device_id.clone();
    state.snapshot_updated_at_unix = Some(snapshot.updated_at_unix);
    state.last_snapshot_writer = Some(device_id);
}

/// Stamp only zero clocks in a merged snapshot (first sync against an
/// existing remote) without rewriting its writer/version metadata. Returns
/// true when any clock was stamped (and therefore an upload is needed).
fn stamp_zero_clocks(state: &mut LocalSyncState, snapshot: &mut SyncSnapshot, now: u64) -> bool {
    let device_id = state.device_id.clone();
    let mut stamped = false;
    macro_rules! stamp_map {
        ($entries:expr, $state_map:expr) => {
            for (key, entry) in $entries.iter_mut() {
                if entry.clock.is_zero() {
                    entry.clock = next_clock(state, now, &device_id);
                    $state_map.insert(key.clone(), entry.clock.clone());
                    stamped = true;
                }
            }
        };
    }
    stamp_map!(snapshot.settings, state.clocks.settings);
    stamp_map!(snapshot.app_enabled, state.clocks.app_enabled);
    stamp_map!(snapshot.app_disabled, state.clocks.app_disabled);
    stamp_map!(snapshot.app_styles, state.clocks.app_styles);
    stamp_map!(snapshot.dictionary_packs, state.clocks.dictionary_packs);
    if let Some(entry) = snapshot.ai_config.as_mut() {
        if entry.clock.is_zero() {
            entry.clock = next_clock(state, now, &device_id);
            state.clocks.ai_config = Some(entry.clock.clone());
            stamped = true;
        }
    }
    if snapshot.profile_clock.is_zero() {
        snapshot.profile_clock = next_clock(state, now, &device_id);
        stamped = true;
    }
    state.profile_clock = snapshot.profile_clock.clone();
    snapshot.updated_at_unix = snapshot
        .updated_at_unix
        .max(state.profile_clock.updated_at_unix);
    stamped
}

fn value_key(entry: &ClockedValue) -> String {
    serde_json::to_string(&entry.value).unwrap_or_default()
}

fn choose_clocked(a: &ClockedValue, b: &ClockedValue) -> ClockedValue {
    let ka = (a.clock.updated_at_unix, a.clock.device_id.as_str());
    let kb = (b.clock.updated_at_unix, b.clock.device_id.as_str());
    match ka.cmp(&kb) {
        std::cmp::Ordering::Greater => a.clone(),
        std::cmp::Ordering::Less => b.clone(),
        std::cmp::Ordering::Equal => {
            if value_key(a) >= value_key(b) {
                a.clone()
            } else {
                b.clone()
            }
        }
    }
}

fn merge_map(
    a: &BTreeMap<String, ClockedValue>,
    b: &BTreeMap<String, ClockedValue>,
) -> BTreeMap<String, ClockedValue> {
    let mut out = a.clone();
    for (key, entry) in b {
        match out.get(key) {
            Some(existing) => {
                let chosen = choose_clocked(existing, entry);
                out.insert(key.clone(), chosen);
            }
            None => {
                out.insert(key.clone(), entry.clone());
            }
        }
    }
    out
}

fn source_order(a_updated: u64, a_device: &str, b_updated: u64, b_device: &str) -> bool {
    (a_updated, a_device) >= (b_updated, b_device)
}

fn merge_profiles(
    a: &lekhok_core::profile::ProfileFile,
    a_updated: u64,
    a_device: &str,
    b: &lekhok_core::profile::ProfileFile,
    b_updated: u64,
    b_device: &str,
) -> lekhok_core::profile::ProfileFile {
    // Commutative preference: newer (updated, device) wins; exact ties break
    // on canonical learned content so argument order never matters.
    let a_preferred = {
        let ka = (a_updated, a_device, canonical_profile_fingerprint(a));
        let kb = (b_updated, b_device, canonical_profile_fingerprint(b));
        ka >= kb
    };
    let forgotten: BTreeSet<String> = a
        .forgotten
        .iter()
        .chain(b.forgotten.iter())
        .map(|word| word.to_lowercase())
        .collect();
    let forgotten_set = forgotten.clone();
    let is_forgotten = |word: &str| forgotten_set.contains(&word.to_lowercase());
    let removed_phrases: BTreeSet<String> = a
        .removed_phrases
        .iter()
        .chain(b.removed_phrases.iter())
        .map(|phrase| phrase.to_lowercase())
        .collect();
    let removed_corrections: BTreeSet<String> = a
        .removed_corrections
        .iter()
        .chain(b.removed_corrections.iter())
        .map(|typed| typed.to_lowercase())
        .collect();

    let mut words: BTreeMap<String, u32> = BTreeMap::new();
    for source in [a, b] {
        for (word, count) in &source.words {
            if is_forgotten(word) {
                continue;
            }
            words
                .entry(word.clone())
                .and_modify(|current| *current = (*current).max(*count))
                .or_insert(*count);
        }
    }
    let mut bigrams: BTreeMap<(String, String), u32> = BTreeMap::new();
    for source in [a, b] {
        for (key, count) in &source.bigrams {
            if is_forgotten(&key.0) || is_forgotten(&key.1) {
                continue;
            }
            bigrams
                .entry(key.clone())
                .and_modify(|current| *current = (*current).max(*count))
                .or_insert(*count);
        }
    }
    let mut trigrams: BTreeMap<(String, String, String), u32> = BTreeMap::new();
    for source in [a, b] {
        for (key, count) in &source.trigrams {
            if is_forgotten(&key.0) || is_forgotten(&key.1) || is_forgotten(&key.2) {
                continue;
            }
            trigrams
                .entry(key.clone())
                .and_modify(|current| *current = (*current).max(*count))
                .or_insert(*count);
        }
    }
    let mut phrases: BTreeMap<String, u32> = BTreeMap::new();
    for source in [a, b] {
        for (phrase, count) in &source.phrases {
            if removed_phrases.contains(&phrase.to_lowercase())
                || phrase.split_whitespace().any(&is_forgotten)
            {
                continue;
            }
            phrases
                .entry(phrase.clone())
                .and_modify(|current| *current = (*current).max(*count))
                .or_insert(*count);
        }
    }
    let mut recency: BTreeMap<String, u64> = BTreeMap::new();
    for source in [a, b] {
        for (word, clock) in &source.recency {
            if is_forgotten(word) {
                continue;
            }
            recency
                .entry(word.clone())
                .and_modify(|current| *current = (*current).max(*clock))
                .or_insert(*clock);
        }
    }
    let mut corrections: BTreeMap<String, String> = BTreeMap::new();
    let preferred = if a_preferred { a } else { b };
    let fallback = if a_preferred { b } else { a };
    for (typed, fixed) in &fallback.corrections {
        if !removed_corrections.contains(&typed.to_lowercase())
            && !is_forgotten(typed)
            && !is_forgotten(fixed)
        {
            corrections.insert(typed.clone(), fixed.clone());
        }
    }
    for (typed, fixed) in &preferred.corrections {
        if !removed_corrections.contains(&typed.to_lowercase())
            && !is_forgotten(typed)
            && !is_forgotten(fixed)
        {
            corrections.insert(typed.clone(), fixed.clone());
        }
    }
    let (disabled_apps, preferences, stats) = if a_preferred {
        (
            a.disabled_apps.clone(),
            a.preferences.clone(),
            a.stats.clone(),
        )
    } else {
        (
            b.disabled_apps.clone(),
            b.preferences.clone(),
            b.stats.clone(),
        )
    };
    lekhok_core::profile::ProfileFile {
        version: lekhok_core::profile::CURRENT_VERSION,
        format: lekhok_core::profile::PROFILE_FORMAT.to_string(),
        words: words.into_iter().collect(),
        bigrams: bigrams.into_iter().collect(),
        trigrams: trigrams.into_iter().collect(),
        phrases: phrases.into_iter().collect(),
        forgotten: forgotten.into_iter().collect(),
        corrections: corrections.into_iter().collect(),
        removed_phrases: removed_phrases.into_iter().collect(),
        removed_corrections: removed_corrections.into_iter().collect(),
        recency: recency.into_iter().collect(),
        disabled_apps,
        preferences,
        stats,
        updated_at_ms: a.updated_at_ms.max(b.updated_at_ms),
    }
}

fn clock_cmp(a: &FieldClock, b: &FieldClock) -> std::cmp::Ordering {
    (a.updated_at_unix, a.device_id.as_str()).cmp(&(b.updated_at_unix, b.device_id.as_str()))
}

fn merge_clock_maps(
    a: &BTreeMap<String, FieldClock>,
    b: &BTreeMap<String, FieldClock>,
) -> BTreeMap<String, FieldClock> {
    let mut out = a.clone();
    for (key, clock) in b {
        match out.get(key) {
            Some(existing) if clock_cmp(existing, clock) != std::cmp::Ordering::Less => {}
            _ => {
                out.insert(key.clone(), clock.clone());
            }
        }
    }
    out
}

fn tombstone_effective(
    key: &str,
    profile_clock: &FieldClock,
    clocks: &BTreeMap<String, FieldClock>,
    clears: &BTreeMap<String, FieldClock>,
) -> bool {
    let since = clocks.get(key).unwrap_or(profile_clock);
    match clears.get(key) {
        Some(clear) => clock_cmp(clear, since) == std::cmp::Ordering::Less,
        None => true,
    }
}

fn filter_effective_tombstones(
    profile: &lekhok_core::profile::ProfileFile,
    profile_clock: &FieldClock,
    clocks: &BTreeMap<String, FieldClock>,
    clears: &BTreeMap<String, FieldClock>,
) -> lekhok_core::profile::ProfileFile {
    let mut profile = profile.clone();
    profile.forgotten.retain(|word| {
        tombstone_effective(
            &tombstone_key("forgotten", word),
            profile_clock,
            clocks,
            clears,
        )
    });
    profile.removed_phrases.retain(|phrase| {
        tombstone_effective(
            &tombstone_key("phrase", phrase),
            profile_clock,
            clocks,
            clears,
        )
    });
    profile.removed_corrections.retain(|typed| {
        tombstone_effective(
            &tombstone_key("correction", typed),
            profile_clock,
            clocks,
            clears,
        )
    });
    profile
}

/// Deterministic, commutative and idempotent snapshot merge. Any input order
/// produces the same portable data and field clocks.
pub fn merge_snapshots(local: &SyncSnapshot, remote: &SyncSnapshot) -> SyncSnapshot {
    let local_newer = source_order(
        local.updated_at_unix,
        &local.writer_device_id,
        remote.updated_at_unix,
        &remote.writer_device_id,
    );
    let (updated_at, writer, app_version) = if local_newer {
        (
            local.updated_at_unix.max(remote.updated_at_unix),
            local.writer_device_id.clone(),
            local.app_version.clone(),
        )
    } else {
        (
            local.updated_at_unix.max(remote.updated_at_unix),
            remote.writer_device_id.clone(),
            remote.app_version.clone(),
        )
    };
    let merged_clocks = merge_clock_maps(&local.tombstone_clocks, &remote.tombstone_clocks);
    let merged_clears = merge_clock_maps(&local.tombstone_clears, &remote.tombstone_clears);
    let merged_profile_clock =
        if clock_cmp(&local.profile_clock, &remote.profile_clock) == std::cmp::Ordering::Less {
            remote.profile_clock.clone()
        } else {
            local.profile_clock.clone()
        };
    let local_filtered = filter_effective_tombstones(
        &local.profile,
        &local.profile_clock,
        &merged_clocks,
        &merged_clears,
    );
    let remote_filtered = filter_effective_tombstones(
        &remote.profile,
        &remote.profile_clock,
        &merged_clocks,
        &merged_clears,
    );
    let effective_clocks: BTreeMap<String, FieldClock> = merged_clocks
        .iter()
        .filter(|(key, _)| {
            tombstone_effective(key, &merged_profile_clock, &merged_clocks, &merged_clears)
        })
        .map(|(key, clock)| (key.clone(), clock.clone()))
        .collect();
    SyncSnapshot {
        schema: SNAPSHOT_SCHEMA,
        app_version,
        updated_at_unix: updated_at,
        writer_device_id: writer,
        profile_clock: merged_profile_clock,
        tombstone_clears: merged_clears,
        tombstone_clocks: effective_clocks,
        profile: sanitized_sync_profile(merge_profiles(
            &local_filtered,
            local.updated_at_unix,
            &local.writer_device_id,
            &remote_filtered,
            remote.updated_at_unix,
            &remote.writer_device_id,
        )),
        settings: merge_map(&local.settings, &remote.settings),
        app_enabled: merge_map(&local.app_enabled, &remote.app_enabled),
        app_disabled: merge_map(&local.app_disabled, &remote.app_disabled),
        app_styles: merge_map(&local.app_styles, &remote.app_styles),
        ai_config: match (&local.ai_config, &remote.ai_config) {
            (Some(a), Some(b)) => Some(choose_clocked(a, b)),
            (Some(a), None) => Some(a.clone()),
            (None, Some(b)) => Some(b.clone()),
            (None, None) => None,
        },
        dictionary_packs: merge_map(&local.dictionary_packs, &remote.dictionary_packs),
    }
}

pub fn merge_all_snapshots(base: &SyncSnapshot, remotes: &[SyncSnapshot]) -> SyncSnapshot {
    let mut merged = base.clone();
    for remote in remotes {
        merged = merge_snapshots(&merged, remote);
    }
    merged
}

pub fn snapshot_to_portable(snapshot: &SyncSnapshot) -> PortableData {
    let settings = snapshot
        .settings
        .iter()
        .map(|(key, entry)| (key.clone(), entry.value.clone()))
        .collect();
    let app_enabled = snapshot
        .app_enabled
        .iter()
        .filter(|(_, entry)| entry.value.as_bool() == Some(true))
        .map(|(key, _)| (key.clone(), true))
        .collect();
    let app_disabled = snapshot
        .app_disabled
        .iter()
        .filter(|(_, entry)| entry.value.as_bool() == Some(true))
        .map(|(key, _)| (key.clone(), true))
        .collect();
    let app_styles = snapshot
        .app_styles
        .iter()
        .filter_map(|(key, entry)| {
            entry
                .value
                .as_str()
                .filter(|style| !style.is_empty())
                .map(|style| (key.clone(), Some(style.to_string())))
        })
        .collect();
    let dictionary_packs = snapshot
        .dictionary_packs
        .iter()
        .filter(|(_, entry)| !entry.value.is_null())
        .map(|(key, entry)| (key.clone(), entry.value.clone()))
        .collect();
    PortableData {
        settings,
        app_enabled,
        app_disabled,
        app_styles,
        ai_config: snapshot.ai_config.as_ref().and_then(|entry| {
            if entry.value.is_null() {
                None
            } else {
                Some(entry.value.clone())
            }
        }),
        dictionary_packs,
    }
}

pub fn absorb_snapshot(state: &mut LocalSyncState, snapshot: &SyncSnapshot) {
    state.clocks = StoredClocks {
        settings: snapshot
            .settings
            .iter()
            .map(|(key, entry)| (key.clone(), entry.clock.clone()))
            .collect(),
        app_enabled: snapshot
            .app_enabled
            .iter()
            .map(|(key, entry)| (key.clone(), entry.clock.clone()))
            .collect(),
        app_disabled: snapshot
            .app_disabled
            .iter()
            .map(|(key, entry)| (key.clone(), entry.clock.clone()))
            .collect(),
        app_styles: snapshot
            .app_styles
            .iter()
            .map(|(key, entry)| (key.clone(), entry.clock.clone()))
            .collect(),
        ai_config: snapshot.ai_config.as_ref().map(|entry| entry.clock.clone()),
        dictionary_packs: snapshot
            .dictionary_packs
            .iter()
            .map(|(key, entry)| (key.clone(), entry.clock.clone()))
            .collect(),
    };
    let mut max_clock = state.last_seen_max_clock;
    for clock in state
        .clocks
        .settings
        .values()
        .chain(state.clocks.app_enabled.values())
        .chain(state.clocks.app_disabled.values())
        .chain(state.clocks.app_styles.values())
        .chain(state.clocks.dictionary_packs.values())
    {
        max_clock = max_clock.max(clock.updated_at_unix);
    }
    if let Some(clock) = &state.clocks.ai_config {
        max_clock = max_clock.max(clock.updated_at_unix);
    }
    state.last_seen_max_clock = max_clock;
    state.last_known = Some(snapshot_to_portable(snapshot));
    state.snapshot_updated_at_unix = Some(snapshot.updated_at_unix);
    state.last_snapshot_writer = Some(snapshot.writer_device_id.clone());
    state.profile_clock = snapshot.profile_clock.clone();
    state.tombstone_clocks = snapshot.tombstone_clocks.clone();
    state.tombstone_clears = snapshot.tombstone_clears.clone();
    state.last_known_profile_fingerprint = canonical_profile_fingerprint(&snapshot.profile);
    for clock in snapshot
        .tombstone_clocks
        .values()
        .chain(snapshot.tombstone_clears.values())
        .chain(std::iter::once(&snapshot.profile_clock))
    {
        state.last_seen_max_clock = state.last_seen_max_clock.max(clock.updated_at_unix);
    }
}

// --- Drive HTTP and shared folder/file API --------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveFileMeta {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub parents: Vec<String>,
    #[serde(default)]
    pub trashed: bool,
    #[serde(default)]
    pub app_properties: BTreeMap<String, String>,
    #[serde(default)]
    pub size: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub modified_time: Option<String>,
    #[serde(skip)]
    pub etag: Option<String>,
}

#[derive(Debug)]
pub struct PreparedAccount {
    pub root: DriveFileMeta,
    pub shared_files: Vec<DriveFileMeta>,
    pub account_key: String,
    pub account_label: String,
}

enum Body<'a> {
    None,
    Json(&'a str),
    Bytes(&'a [u8]),
}

struct HttpResponse {
    status: u16,
    body: String,
    etag: Option<String>,
}

fn percent_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push_str(&format!("{byte:02X}"));
        }
    }
    out
}

fn drive_request(
    method: &str,
    url: &str,
    token: &str,
    body: Body<'_>,
    if_match: Option<&str>,
    max_bytes: u64,
    timeout: Duration,
) -> Result<HttpResponse, String> {
    let agent = lekhok_core::ai::http_agent();
    let mut request = agent
        .request(method, url)
        .set("Authorization", &format!("Bearer {token}"))
        .timeout(timeout);
    if let Some(etag) = if_match {
        request = request.set("If-Match", etag);
    }
    let result = match body {
        Body::None => request.call(),
        Body::Json(text) => request
            .set("Content-Type", "application/json")
            .send_string(text),
        Body::Bytes(bytes) => request
            .set("Content-Type", "application/octet-stream")
            .send_bytes(bytes),
    };
    let response = match result {
        Ok(response) => response,
        Err(ureq::Error::Status(code, response)) => {
            let etag = response.header("etag").map(str::to_string);
            let mut text = String::new();
            let _ = response
                .into_reader()
                .take(max_bytes.min(4096))
                .read_to_string(&mut text);
            return Ok(HttpResponse {
                status: code,
                body: text,
                etag,
            });
        }
        Err(ureq::Error::Transport(error)) => {
            return Err(format!("Google Drive request failed: {error}"));
        }
    };
    let status = response.status();
    let etag = response.header("etag").map(str::to_string);
    let mut reader = response.into_reader().take(max_bytes.saturating_add(1));
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|error| format!("Google Drive response read failed: {error}"))?;
    if bytes.len() as u64 > max_bytes {
        return Err("Google Drive response exceeded the allowed size.".into());
    }
    Ok(HttpResponse {
        status,
        body: String::from_utf8_lossy(&bytes).into_owned(),
        etag,
    })
}

fn check_status(action: &str, response: &HttpResponse, accepted: &[u16]) -> Result<(), String> {
    if accepted.contains(&response.status) {
        return Ok(());
    }
    if response.status == 403
        && (response.body.contains("rateLimitExceeded")
            || response.body.contains("userRateLimitExceeded")
            || response.body.contains("dailyLimitExceeded")
            || response.body.contains("quotaExceeded"))
    {
        return Err(format!(
            "Google Drive rate limit during {action} (HTTP 403). Try sync again shortly."
        ));
    }
    if response.status == 401 || response.status == 403 || response.status == 400 {
        return Err(format!(
            "Google Drive authorization failed during {action} (HTTP {}). Reconnect Google Drive and confirm the shared folder again.",
            response.status
        ));
    }
    if response.status == 412 || response.status == 409 {
        return Err(format!(
            "SYNC_CONFLICT: Google Drive changed during {action} (HTTP {}).",
            response.status
        ));
    }
    Err(format!(
        "Google Drive {action} failed (HTTP {}).",
        response.status
    ))
}

pub struct SharedDriveClient {
    access_token: String,
}

impl SharedDriveClient {
    pub fn new(client_id: &str, client_secret: Option<&str>) -> Result<Self, String> {
        let access_token = backup::oauth_access_token(client_id, client_secret)?;
        Ok(Self { access_token })
    }

    fn get_meta(&self, file_id: &str) -> Result<DriveFileMeta, String> {
        let url = format!(
            "{DRIVE_API}/files/{}?fields=id,name,parents,trashed,appProperties,size,version,modifiedTime",
            percent_encode(file_id)
        );
        let response = drive_request(
            "GET",
            &url,
            &self.access_token,
            Body::None,
            None,
            MAX_LIST_BYTES,
            REQUEST_TIMEOUT,
        )?;
        check_status("file verification", &response, &[200])?;
        let mut meta: DriveFileMeta = serde_json::from_str(&response.body)
            .map_err(|error| format!("Google Drive file metadata was invalid: {error}"))?;
        meta.etag = response.etag;
        Ok(meta)
    }

    fn list_query(&self, query: &str) -> Result<Vec<DriveFileMeta>, String> {
        #[derive(Deserialize)]
        struct FileList {
            #[serde(default)]
            files: Vec<DriveFileMeta>,
            #[serde(rename = "nextPageToken", default)]
            next_page_token: Option<String>,
        }
        let mut files = Vec::new();
        let mut page_token: Option<String> = None;
        for _ in 0..20 {
            let mut url = format!(
                "{DRIVE_API}/files?spaces=drive&q={}&fields=files(id,name,parents,trashed,appProperties,size,version,modifiedTime),nextPageToken&pageSize=50",
                percent_encode(query)
            );
            if let Some(token) = &page_token {
                url.push_str(&format!("&pageToken={}", percent_encode(token)));
            }
            let response = drive_request(
                "GET",
                &url,
                &self.access_token,
                Body::None,
                None,
                MAX_LIST_BYTES,
                REQUEST_TIMEOUT,
            )?;
            check_status("file listing", &response, &[200])?;
            let parsed: FileList = serde_json::from_str(&response.body)
                .map_err(|error| format!("Google Drive file list was invalid: {error}"))?;
            files.extend(parsed.files);
            match parsed.next_page_token {
                Some(token) if !token.is_empty() => page_token = Some(token),
                _ => return Ok(files),
            }
        }
        Err("Google Drive file list has too many pages.".into())
    }

    fn account_info(&self) -> Result<(String, String), String> {
        let url = format!("{DRIVE_API}/about?fields=user(displayName,emailAddress,permissionId)");
        let response = drive_request(
            "GET",
            &url,
            &self.access_token,
            Body::None,
            None,
            64 * 1024,
            REQUEST_TIMEOUT,
        )?;
        check_status("account lookup", &response, &[200])?;
        let value: Value = serde_json::from_str(&response.body)
            .map_err(|error| format!("Google Drive account lookup was invalid: {error}"))?;
        let user = value
            .get("user")
            .ok_or_else(|| "Google Drive account lookup returned no user.".to_string())?;
        let key = user
            .get("permissionId")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .or_else(|| {
                user.get("emailAddress")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
            })
            .ok_or_else(|| {
                "Google Drive account lookup returned no account identity.".to_string()
            })?;
        let label = user
            .get("emailAddress")
            .and_then(Value::as_str)
            .or_else(|| user.get("displayName").and_then(Value::as_str))
            .unwrap_or("Google account");
        Ok((key.to_string(), label.to_string()))
    }

    fn verify_root_folder(&self, root_folder_id: &str) -> Result<DriveFileMeta, String> {
        let meta = self.get_meta(root_folder_id).map_err(|error| {
            if error.contains("(HTTP 404)") {
                "The shared app.lekhok.desktop folder could not be found in Drive. Restore or recreate it, then check the folder again, or disconnect and reconnect."
                    .to_string()
            } else {
                error
            }
        })?;
        if meta.trashed
            || meta.name != ROOT_FOLDER_NAME
            || meta.app_properties.get("lekhokKind").map(String::as_str) != Some("root")
        {
            return Err(
                "The shared app.lekhok.desktop folder could not be verified. Use Check folder to repair the folder before syncing."
                    .into(),
            );
        }
        Ok(meta)
    }

    fn ensure_root_folder(&self) -> Result<DriveFileMeta, String> {
        let query = format!(
            "name='{ROOT_FOLDER_NAME}' and mimeType='application/vnd.google-apps.folder' and trashed=false and 'root' in parents"
        );
        let candidates: Vec<DriveFileMeta> = self
            .list_query(&query)?
            .into_iter()
            .filter(|file| {
                file.name == ROOT_FOLDER_NAME
                    && file.app_properties.get("lekhokKind").map(String::as_str) == Some("root")
            })
            .collect();
        if candidates.len() > 1 {
            return Err(
                "Multiple app.lekhok.desktop folders were found for this Google account. Open Drive and remove the duplicate before syncing."
                    .into(),
            );
        }
        let root = if let Some(candidate) = candidates.into_iter().next() {
            let meta = self.get_meta(&candidate.id)?;
            if meta.trashed
                || meta.name != ROOT_FOLDER_NAME
                || meta.app_properties.get("lekhokKind").map(String::as_str) != Some("root")
            {
                return Err("The shared app.lekhok.desktop folder could not be verified.".into());
            }
            meta
        } else {
            let metadata = json!({
                "name": ROOT_FOLDER_NAME,
                "mimeType": "application/vnd.google-apps.folder",
                "parents": ["root"],
                "appProperties": {
                    "lekhokKind": "root",
                    "lekhokApp": "app.lekhok.desktop",
                    "lekhokSchema": "4"
                }
            })
            .to_string();
            let url = format!(
                "{DRIVE_API}/files?fields=id,name,parents,trashed,appProperties,size,version,modifiedTime"
            );
            let response = drive_request(
                "POST",
                &url,
                &self.access_token,
                Body::Json(&metadata),
                None,
                MAX_LIST_BYTES,
                REQUEST_TIMEOUT,
            )?;
            check_status("folder creation", &response, &[200, 201])?;
            let created: DriveFileMeta = serde_json::from_str(&response.body)
                .map_err(|error| format!("Google Drive folder response was invalid: {error}"))?;
            let verified = self.get_meta(&created.id)?;
            if verified.trashed
                || verified.name != ROOT_FOLDER_NAME
                || verified
                    .app_properties
                    .get("lekhokKind")
                    .map(String::as_str)
                    != Some("root")
            {
                return Err("The shared app.lekhok.desktop folder could not be verified.".into());
            }
            verified
        };
        Ok(root)
    }

    fn list_shared_files(&self, root_folder_id: &str) -> Result<Vec<DriveFileMeta>, String> {
        let query = format!(
            "name='{SHARED_FILE_NAME}' and trashed=false and '{root_folder_id}' in parents"
        );
        let mut files: Vec<DriveFileMeta> = self
            .list_query(&query)?
            .into_iter()
            .filter(|file| {
                file.name == SHARED_FILE_NAME
                    && file.parents.iter().any(|parent| parent == root_folder_id)
                    && file.app_properties.get("lekhokKind").map(String::as_str)
                        == Some("shared-sync")
            })
            .collect();
        files.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(files)
    }

    fn create_shared_file(&self, root_folder_id: &str) -> Result<DriveFileMeta, String> {
        let metadata = json!({
            "name": SHARED_FILE_NAME,
            "mimeType": "application/octet-stream",
            "parents": [root_folder_id],
            "appProperties": {
                "lekhokKind": "shared-sync",
                "lekhokApp": "app.lekhok.desktop",
                "lekhokSchema": "4"
            }
        })
        .to_string();
        let url = format!(
            "{DRIVE_API}/files?fields=id,name,parents,trashed,appProperties,size,version,modifiedTime"
        );
        let response = drive_request(
            "POST",
            &url,
            &self.access_token,
            Body::Json(&metadata),
            None,
            MAX_LIST_BYTES,
            REQUEST_TIMEOUT,
        )?;
        check_status("shared file creation", &response, &[200, 201])?;
        let created: DriveFileMeta = serde_json::from_str(&response.body)
            .map_err(|error| format!("Google Drive file response was invalid: {error}"))?;
        Ok(created)
    }

    fn download_file(&self, file_id: &str) -> Result<(String, Option<String>), String> {
        let url = format!("{DRIVE_API}/files/{}?alt=media", percent_encode(file_id));
        let response = drive_request(
            "GET",
            &url,
            &self.access_token,
            Body::None,
            None,
            MAX_SYNC_BYTES,
            UPLOAD_TIMEOUT,
        )?;
        check_status("download", &response, &[200])?;
        Ok((response.body, response.etag))
    }

    fn upload_file(
        &self,
        file_id: &str,
        envelope: &str,
        if_match: Option<&str>,
    ) -> Result<Result<Option<String>, String>, String> {
        let url = format!(
            "{DRIVE_UPLOAD}/files/{}?uploadType=media",
            percent_encode(file_id)
        );
        let response = drive_request(
            "PATCH",
            &url,
            &self.access_token,
            Body::Bytes(envelope.as_bytes()),
            if_match,
            MAX_LIST_BYTES,
            UPLOAD_TIMEOUT,
        )?;
        if response.status == 412 || response.status == 409 {
            return Ok(Err("conflict".to_string()));
        }
        check_status("upload", &response, &[200, 201])?;
        Ok(Ok(response.etag))
    }

    /// Resolve the signed-in account's root folder and list shared files.
    /// Verifies the account first so a folder is never created in the wrong
    /// account, and verifies a known root folder by ID instead of silently
    /// recreating a missing/moved one.
    pub fn prepare_account(
        &self,
        expected_account_key: Option<&str>,
        known_root_folder_id: Option<&str>,
    ) -> Result<PreparedAccount, String> {
        let (account_key, account_label) = self.account_info()?;
        if let Some(expected) = expected_account_key {
            if expected != account_key {
                return Err(
                    "This device is linked to a different Google account. Disconnect first, then connect the intended account."
                        .into(),
                );
            }
        }
        let root = match known_root_folder_id {
            Some(root_id) => self.verify_root_folder(root_id)?,
            None => self.ensure_root_folder()?,
        };
        let shared_files = self.list_shared_files(&root.id)?;
        Ok(PreparedAccount {
            root,
            shared_files,
            account_key,
            account_label,
        })
    }
}

/// Synchronize local portable data with the single shared snapshot in the
/// signed-in account's `app.lekhok.desktop` folder.
pub fn synchronize_remote(
    client: &SharedDriveClient,
    mut state: LocalSyncState,
    portable: &PortableData,
    profile: lekhok_core::profile::ProfileFile,
    app_version: &str,
    passphrase: &str,
    now: u64,
) -> Result<(SyncOutcome, LocalSyncState), String> {
    let prepared = client.prepare_account(
        state.account_key.as_deref(),
        state.root_folder_id.as_deref(),
    )?;
    if state.confirmed_folder_id.as_deref() != Some(prepared.root.id.as_str()) {
        return Err(
            "The shared app.lekhok.desktop folder is not confirmed for this device. Confirm the shared folder before syncing."
                .into(),
        );
    }

    let mut attempts = 0usize;
    loop {
        attempts += 1;
        let files = match client.list_shared_files(&prepared.root.id) {
            Ok(files) => files,
            Err(error) => return Err(error),
        };
        let mut existing = files;
        let mut created_empty = false;
        if existing.is_empty() {
            let created = client.create_shared_file(&prepared.root.id)?;
            existing.push(created);
            created_empty = true;
        }
        let duplicate_files = existing.len().saturating_sub(1);
        if duplicate_files > 0 {
            return Err(
                "Multiple lekhok-sync.lekbackup files were found in app.lekhok.desktop. Open Drive, keep one shared file, remove the duplicates, then sync again."
                    .into(),
            );
        }
        let canonical = existing[0].clone();
        let canonical_meta = client.get_meta(&canonical.id)?;
        let mut remote_snapshots: Vec<SyncSnapshot> = Vec::new();
        let mut remote_entries = 0usize;
        for (index, file) in existing.iter().enumerate() {
            let size_zero = if index == 0 {
                canonical_meta
                    .size
                    .as_deref()
                    .map(|size| size == "0")
                    .unwrap_or(created_empty)
            } else {
                file.size
                    .as_deref()
                    .map(|size| size == "0")
                    .unwrap_or(false)
            };
            if size_zero {
                continue;
            }
            let (envelope, _etag) = client.download_file(&file.id)?;
            if envelope.trim().is_empty() {
                continue;
            }
            let snapshot: SyncSnapshot = backup::open_json(&envelope, passphrase)
                .map_err(|_| {
                    "Could not decrypt the shared sync data. Every device on this Google account must use the same sync passphrase."
                        .to_string()
                })?;
            if snapshot.schema != SNAPSHOT_SCHEMA {
                return Err("The shared sync data uses an unsupported schema version.".into());
            }
            remote_entries += 1;
            remote_snapshots.push(snapshot);
        }

        let mut local = local_snapshot(&mut state, portable, profile.clone(), app_version, now);
        let mut merged = if remote_snapshots.is_empty() {
            initialize_all_clocks(&mut state, &mut local, now);
            local
        } else {
            let mut merged = merge_all_snapshots(&local, &remote_snapshots);
            // First sync on this device against an existing remote: local-only
            // fields may still carry zero clocks. Stamp them so they can win
            // future merges instead of always losing to remote values.
            stamp_zero_clocks(&mut state, &mut merged, now);
            merged
        };
        if remote_entries == 0 {
            merged.updated_at_unix = merged.updated_at_unix.max(now);
        }

        let upload_needed = remote_entries == 0
            || remote_snapshots
                .first()
                .map(|remote| *remote != merged)
                .unwrap_or(true);

        let mut uploaded = false;
        if upload_needed {
            let envelope = backup::seal_json(&merged, passphrase)?;
            let etag = canonical_meta.etag.clone();
            if etag.is_none() && !created_empty {
                return Err(
                    "Google Drive did not return a version tag for the shared file. Try sync again."
                        .into(),
                );
            }
            match client.upload_file(&canonical.id, &envelope, etag.as_deref())? {
                Ok(new_etag) => {
                    uploaded = true;
                    state.last_remote_etag = new_etag.or(etag);
                }
                Err(reason) if reason == "conflict" => {
                    if attempts >= MAX_SYNC_ATTEMPTS {
                        return Err(
                            "Sync conflict: another device changed the shared data repeatedly. Try Sync again."
                                .into(),
                        );
                    }
                    // Keep local clocks and local values; loop re-downloads the
                    // latest shared snapshot and merges again.
                    state.last_known = Some(portable.clone());
                    continue;
                }
                Err(reason) => return Err(reason),
            }
        } else {
            state.last_remote_etag = canonical_meta.etag.clone();
        }

        state.scope = DRIVE_SCOPE.to_string();
        state.account_key = Some(prepared.account_key.clone());
        state.account_label = Some(prepared.account_label.clone());
        state.root_folder_id = Some(prepared.root.id.clone());
        state.shared_file_id = Some(canonical.id.clone());
        state.needs_reconnect = false;
        state.last_sync_unix = Some(now);
        state.last_error = None;
        absorb_snapshot(&mut state, &merged);

        let message = if uploaded {
            format!(
                "Sync complete. app.lekhok.desktop/{} is up to date for this Google account.",
                SHARED_FILE_NAME
            )
        } else {
            "Sync complete. This device already matches the shared app.lekhok.desktop data."
                .to_string()
        };
        state.last_sync_summary = Some(message.clone());

        let outcome = SyncOutcome {
            portable: snapshot_to_portable(&merged),
            profile: merged.profile.clone(),
            uploaded,
            remote_entries,
            duplicate_files,
            message,
        };
        return Ok((outcome, state));
    }
}

pub fn snapshot_fingerprint(snapshot: &SyncSnapshot) -> String {
    let bytes = serde_json::to_vec(snapshot).unwrap_or_default();
    let mut digest = Sha256::new();
    digest.update(bytes);
    digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clock(at: u64, device: &str) -> FieldClock {
        FieldClock {
            updated_at_unix: at,
            device_id: device.into(),
        }
    }

    fn portable() -> PortableData {
        let mut settings = BTreeMap::new();
        settings.insert("theme".into(), json!("emerald"));
        settings.insert("suggestAllApps".into(), json!(true));
        PortableData {
            settings,
            app_enabled: BTreeMap::from([("notepad".into(), true)]),
            app_disabled: BTreeMap::new(),
            app_styles: BTreeMap::from([("code".into(), Some("friendly".into()))]),
            ai_config: Some(json!({"provider": "open_code", "model": "a"})),
            dictionary_packs: BTreeMap::new(),
        }
    }

    fn snapshot(with_profile: bool) -> SyncSnapshot {
        let mut state = LocalSyncState::new("device-a".into());
        let mut profile = lekhok_core::profile::ProfileFile::default();
        if with_profile {
            profile.words = vec![("hello".into(), 2)];
        }
        let mut snap = local_snapshot(&mut state, &portable(), profile, "test", 100);
        initialize_all_clocks(&mut state, &mut snap, 100);
        snap
    }

    #[test]
    fn local_snapshot_detects_changes_and_tombstones_without_bumping_unchanged() {
        let mut state = LocalSyncState::new("device-a".into());
        let mut data = portable();
        let mut snap = local_snapshot(&mut state, &data, Default::default(), "test", 100);
        initialize_all_clocks(&mut state, &mut snap, 100);
        absorb_snapshot(&mut state, &snap);
        let theme_clock = state.clocks.settings.get("theme").cloned();

        // No changes: clocks stay identical.
        let same = local_snapshot(&mut state, &data, Default::default(), "test", 200);
        assert_eq!(
            same.settings.get("theme").map(|entry| &entry.clock),
            theme_clock.as_ref()
        );

        // Change theme and remove an app grant.
        data.settings.insert("theme".into(), json!("midnight"));
        data.app_enabled.remove("notepad");
        let changed = local_snapshot(&mut state, &data, Default::default(), "test", 200);
        assert_eq!(changed.settings["theme"].value, json!("midnight"));
        assert!(changed.settings["theme"].clock.updated_at_unix > 100);
        assert_eq!(changed.app_enabled["notepad"].value, json!(false));
        assert!(changed.app_enabled["notepad"].clock.updated_at_unix > 100);
        // Unchanged app style stays at its original clock.
        assert_eq!(
            changed.app_styles["code"].clock,
            state.clocks.app_styles.get("code").cloned().unwrap()
        );
    }

    #[test]
    fn merge_is_deterministic_commutative_and_idempotent() {
        let a = snapshot(true);
        let mut b = snapshot(true);
        b.updated_at_unix = 200;
        b.writer_device_id = "device-b".into();
        b.settings.get_mut("theme").unwrap().value = json!("sunrise");
        b.settings.get_mut("theme").unwrap().clock = clock(200, "device-b");
        b.profile.words = vec![("world".into(), 5)];
        b.profile.forgotten = vec!["hello".into()];
        b.app_enabled.get_mut("notepad").unwrap().value = json!(false);
        b.app_enabled.get_mut("notepad").unwrap().clock = clock(200, "device-b");

        let ab = merge_snapshots(&a, &b);
        let ba = merge_snapshots(&b, &a);
        assert_eq!(snapshot_to_portable(&ab), snapshot_to_portable(&ba));
        assert_eq!(ab.settings, ba.settings);
        assert_eq!(ab.app_enabled, ba.app_enabled);
        assert_eq!(ab.profile.words, ba.profile.words);
        assert_eq!(ab.profile.forgotten, ba.profile.forgotten);
        assert_eq!(ab, merge_snapshots(&ab, &a));
        assert_eq!(ab, merge_snapshots(&ab, &ab));
        assert_eq!(ab.settings["theme"].value, json!("sunrise"));
        assert_eq!(ab.app_enabled["notepad"].value, json!(false));
        assert!(ab.profile.words.iter().all(|(word, _)| word != "hello"));
        assert!(ab
            .profile
            .words
            .iter()
            .any(|(word, count)| { word == "world" && *count == 5 }));
        assert_eq!(
            ab.ai_config.as_ref().map(|entry| entry.value.clone()),
            Some(json!({"provider": "open_code", "model": "a"}))
        );
    }

    #[test]
    fn merge_three_snapshots_in_any_order_gives_same_portable_data() {
        let a = snapshot(true);
        let mut b = snapshot(false);
        b.updated_at_unix = 200;
        b.writer_device_id = "device-b".into();
        b.settings.insert(
            "theme".into(),
            ClockedValue {
                value: json!("light"),
                clock: clock(200, "device-b"),
            },
        );
        let mut c = snapshot(false);
        c.updated_at_unix = 300;
        c.writer_device_id = "device-c".into();
        c.settings.insert(
            "theme".into(),
            ClockedValue {
                value: json!("sunrise"),
                clock: clock(300, "device-c"),
            },
        );
        c.app_styles.insert(
            "code".into(),
            ClockedValue {
                value: Value::Null,
                clock: clock(300, "device-c"),
            },
        );
        let orders = [[&a, &b, &c], [&b, &a, &c], [&c, &b, &a], [&b, &c, &a]];
        let mut results = Vec::new();
        for order in orders {
            let merged = merge_all_snapshots(order[0], &[order[1].clone(), order[2].clone()]);
            results.push(snapshot_to_portable(&merged));
        }
        assert!(results.windows(2).all(|pair| pair[0] == pair[1]));
        assert_eq!(results[0].settings["theme"], json!("sunrise"));
        assert!(!results[0].app_styles.contains_key("code"));
    }

    #[test]
    fn clocks_tie_break_by_device_and_value() {
        let a = ClockedValue {
            value: json!("a"),
            clock: clock(10, "device-a"),
        };
        let b = ClockedValue {
            value: json!("b"),
            clock: clock(10, "device-b"),
        };
        assert_eq!(choose_clocked(&a, &b), b);
        assert_eq!(choose_clocked(&b, &a), b);
        let c = ClockedValue {
            value: json!("c"),
            clock: clock(11, "device-a"),
        };
        assert_eq!(choose_clocked(&b, &c), c);
    }

    #[test]
    fn absorbed_snapshot_prevents_false_local_changes() {
        let mut state = LocalSyncState::new("device-a".into());
        let data = portable();
        let snap = snapshot(false);
        absorb_snapshot(&mut state, &snap);
        let rebuilt = local_snapshot(&mut state, &data, Default::default(), "test", 500);
        assert_eq!(
            rebuilt.settings["theme"].clock,
            snap.settings["theme"].clock
        );
        assert_eq!(rebuilt.updated_at_unix, snap.updated_at_unix);
    }

    #[test]
    fn tombstone_clear_propagates_and_relearned_word_stays() {
        // Device A forgets "hello" and syncs; device B absorbs, then clears
        // the tombstone (repair/re-learn) and syncs with a newer profile clock.
        let mut state_a = LocalSyncState::new("device-a".into());
        let mut profile_a = lekhok_core::profile::ProfileFile::default();
        profile_a.words = vec![("world".into(), 3)];
        profile_a.forgotten = vec!["hello".into()];
        let mut snap_a = local_snapshot(&mut state_a, &portable(), profile_a, "test", 100);
        initialize_all_clocks(&mut state_a, &mut snap_a, 100);

        let mut state_b = LocalSyncState::new("device-b".into());
        absorb_snapshot(&mut state_b, &snap_a);
        let mut profile_b = snap_a.profile.clone();
        profile_b.forgotten = Vec::new();
        profile_b.words = vec![("world".into(), 3), ("hello".into(), 1)];
        let snap_b = local_snapshot(&mut state_b, &portable(), profile_b, "test", 200);

        let merged = merge_snapshots(&snap_a, &snap_b);
        let merged_reverse = merge_snapshots(&snap_b, &snap_a);
        assert_eq!(
            canonical_profile_fingerprint(&merged.profile),
            canonical_profile_fingerprint(&merged_reverse.profile)
        );
        assert!(!merged.profile.forgotten.iter().any(|w| w == "hello"));
        assert!(merged.profile.words.iter().any(|(w, _)| w == "hello"));
    }

    #[test]
    fn profile_only_change_bumps_profile_clock_and_updated_at() {
        let mut state = LocalSyncState::new("device-a".into());
        let mut profile = lekhok_core::profile::ProfileFile::default();
        profile.words = vec![("hello".into(), 1)];
        let first = local_snapshot(&mut state, &portable(), profile.clone(), "test", 100);
        initialize_all_clocks(&mut state, &mut first.clone(), 100);
        let mut snap = first.clone();
        initialize_all_clocks(&mut state, &mut snap, 100);
        absorb_snapshot(&mut state, &snap);

        profile.words = vec![("hello".into(), 2), ("world".into(), 1)];
        let changed = local_snapshot(&mut state, &portable(), profile, "test", 300);
        assert!(changed.profile_clock.updated_at_unix > snap.profile_clock.updated_at_unix);
        assert!(changed.updated_at_unix > snap.updated_at_unix);
    }

    #[test]
    fn equal_metadata_merge_is_commutative() {
        let mut a = snapshot(false);
        let mut b = snapshot(false);
        a.updated_at_unix = 100;
        b.updated_at_unix = 100;
        a.writer_device_id = "device-a".into();
        b.writer_device_id = "device-a".into();
        a.profile.corrections = vec![("teh".into(), "the".into())];
        b.profile.corrections = vec![("teh".into(), "tea".into())];
        a.profile.words = vec![("alpha".into(), 1)];
        b.profile.words = vec![("beta".into(), 1)];
        let ab = merge_snapshots(&a, &b);
        let ba = merge_snapshots(&b, &a);
        assert_eq!(
            canonical_profile_fingerprint(&ab.profile),
            canonical_profile_fingerprint(&ba.profile)
        );
    }

    #[test]
    fn stamp_zero_clocks_only_stamps_zero_entries() {
        let mut state = LocalSyncState::new("device-a".into());
        absorb_snapshot(&mut state, &snapshot(true));
        let mut merged = snapshot(true);
        merged.settings.get_mut("theme").unwrap().clock = FieldClock::default();
        let before_writer = merged.writer_device_id.clone();
        let stamped = stamp_zero_clocks(&mut state, &mut merged, 500);
        assert!(stamped);
        assert!(!merged.settings["theme"].clock.is_zero());
        assert_eq!(merged.writer_device_id, before_writer);
    }

    #[test]
    fn merge_keeps_removed_phrases_and_corrections_removed() {
        let mut a = lekhok_core::profile::ProfileFile::default();
        a.phrases = vec![("good morning".into(), 2)];
        a.removed_phrases = vec!["good morning".into()];
        a.corrections = vec![("teh".into(), "the".into())];
        a.removed_corrections = vec!["teh".into()];
        let mut b = lekhok_core::profile::ProfileFile::default();
        b.phrases = vec![("good morning".into(), 9), ("clean phrase".into(), 2)];
        b.corrections = vec![("teh".into(), "the".into()), ("adn".into(), "and".into())];
        let merged = merge_profiles(&a, 10, "device-a", &b, 20, "device-b");
        assert!(!merged.phrases.iter().any(|(p, _)| p == "good morning"));
        assert!(merged.phrases.iter().any(|(p, _)| p == "clean phrase"));
        assert!(!merged.corrections.iter().any(|(t, _)| t == "teh"));
        assert!(merged
            .corrections
            .iter()
            .any(|(t, f)| t == "adn" && f == "and"));
        assert!(merged.removed_phrases.contains(&"good morning".to_string()));
        assert!(merged.removed_corrections.contains(&"teh".to_string()));
    }

    #[test]
    fn portable_state_file_round_trips_and_clears_account_binding() {
        let dir = std::env::temp_dir().join(format!("lekhok-sync-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = state_path(&dir);
        let mut state = LocalSyncState::new("0123456789abcdef".into());
        state.scope = DRIVE_SCOPE.into();
        state.account_key = Some("account-1".into());
        state.root_folder_id = Some("root-1".into());
        state.confirmed_folder_id = Some("root-1".into());
        save_state(&path, &state).unwrap();
        let loaded = load_state(&path, "0123456789abcdef");
        assert_eq!(loaded.account_key.as_deref(), Some("account-1"));
        assert_eq!(loaded.root_folder_id.as_deref(), Some("root-1"));
        assert_eq!(device_short_id(&loaded.device_id), "01234567");
        state.reset_account_binding();
        assert!(state.account_key.is_none());
        assert!(state.confirmed_folder_id.is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn merge_profiles_keeps_forgotten_words_deleted_and_takes_max_counts() {
        let mut a = lekhok_core::profile::ProfileFile::default();
        a.words = vec![("hello".into(), 2), ("old".into(), 3)];
        a.phrases = vec![("old friend".into(), 2)];
        a.corrections = vec![("teh".into(), "the".into())];
        a.forgotten = vec!["old".into()];
        let mut b = lekhok_core::profile::ProfileFile::default();
        b.words = vec![("hello".into(), 5), ("old".into(), 9), ("world".into(), 4)];
        b.phrases = vec![("good morning".into(), 3)];
        b.corrections = vec![("recieve".into(), "receive".into())];
        b.forgotten = vec!["world".into()];
        let merged = merge_profiles(&a, 10, "device-a", &b, 20, "device-b");
        assert!(merged
            .words
            .iter()
            .any(|(word, count)| { word == "hello" && *count == 5 }));
        assert!(!merged
            .words
            .iter()
            .any(|(word, _)| word == "old" || word == "world"));
        assert!(merged
            .phrases
            .iter()
            .any(|(phrase, count)| phrase == "good morning" && *count == 3));
        assert!(merged
            .corrections
            .iter()
            .any(|(typed, fixed)| typed == "recieve" && fixed == "receive"));
        assert!(merged
            .corrections
            .iter()
            .any(|(typed, fixed)| typed == "teh" && fixed == "the"));
        assert!(merged.forgotten.contains(&"world".to_string()));
    }

    #[test]
    fn snapshot_fingerprint_tracks_portable_content() {
        let a = snapshot(true);
        let b = merge_snapshots(&a, &a);
        assert_eq!(snapshot_fingerprint(&a), snapshot_fingerprint(&b));
    }

    #[test]
    fn dictionary_metadata_is_additive_when_local_binary_is_missing() {
        let mut state = LocalSyncState::new("device-a".into());
        let mut data = portable();
        data.dictionary_packs
            .insert("lekhok-open-bn-en".into(), json!({"version": "2026.12.16"}));
        let mut snap = local_snapshot(&mut state, &data, Default::default(), "test", 100);
        initialize_all_clocks(&mut state, &mut snap, 100);
        absorb_snapshot(&mut state, &snap);

        let mut other = LocalSyncState::new("device-b".into());
        absorb_snapshot(&mut other, &snap);
        let mut empty_local = portable();
        empty_local.dictionary_packs.clear();
        let rebuilt = local_snapshot(&mut other, &empty_local, Default::default(), "test", 200);
        assert!(rebuilt.dictionary_packs.contains_key("lekhok-open-bn-en"));
        assert_eq!(
            rebuilt.dictionary_packs["lekhok-open-bn-en"].clock,
            snap.dictionary_packs["lekhok-open-bn-en"].clock
        );
        assert_eq!(
            rebuilt.dictionary_packs["lekhok-open-bn-en"].value,
            json!({"version": "2026.12.16"})
        );
    }

    #[test]
    fn encrypted_sync_snapshot_round_trips_and_rejects_wrong_passphrase() {
        let snap = snapshot(true);
        let sealed = backup::seal_json(&snap, "shared sync passphrase").unwrap();
        let opened: SyncSnapshot = backup::open_json(&sealed, "shared sync passphrase").unwrap();
        assert_eq!(snap, opened);
        assert!(backup::open_json::<SyncSnapshot>(&sealed, "wrong passphrase").is_err());
        assert!(!sealed.contains("hello"));
    }
}
