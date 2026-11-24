//! Desktop AI profile persistence and the single OpenCode credential.
//!
//! Zen and Go are lanes of one provider, so they deliberately use one Windows
//! Credential Manager account. The old `ai-api-key` account is copied to the new
//! account and removed only after the copy succeeds. Full keys never enter the
//! JSON config, command results, or logs.

#[cfg(test)]
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use lekhok_core::ai::AiConfig;
#[cfg(test)]
use lekhok_core::ai::AiError;
use serde_json::Value;
use tauri::Manager;

pub const AI_KEY_SERVICE: &str = "app.lekhok.desktop";
pub const AI_KEY_ACCOUNT: &str = "opencode-api-key";
pub const LEGACY_AI_KEY_ACCOUNT: &str = "ai-api-key";

pub trait CredentialStore: Send + Sync {
    fn get(&self, account: &str) -> Result<Option<String>, String>;
    fn set(&self, account: &str, key: &str) -> Result<(), String>;
    fn delete(&self, account: &str) -> Result<(), String>;
}

pub struct KeyringCredentialStore;

impl CredentialStore for KeyringCredentialStore {
    fn get(&self, account: &str) -> Result<Option<String>, String> {
        let entry = keyring::Entry::new(AI_KEY_SERVICE, account)
            .map_err(|error| format!("Credential store unavailable: {error}"))?;
        match entry.get_password() {
            Ok(key) if !key.trim().is_empty() => Ok(Some(key)),
            Ok(_) | Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(format!("Could not read the saved key: {error}")),
        }
    }

    fn set(&self, account: &str, key: &str) -> Result<(), String> {
        let entry = keyring::Entry::new(AI_KEY_SERVICE, account)
            .map_err(|error| format!("Credential store unavailable: {error}"))?;
        entry
            .set_password(key)
            .map_err(|error| format!("Could not save the key: {error}"))
    }

    fn delete(&self, account: &str) -> Result<(), String> {
        let entry = keyring::Entry::new(AI_KEY_SERVICE, account)
            .map_err(|error| format!("Credential store unavailable: {error}"))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(format!("Could not remove the key: {error}")),
        }
    }
}

#[cfg(test)]
#[derive(Default)]
pub struct MemoryCredentialStore {
    values: Mutex<HashMap<String, String>>,
}

#[cfg(test)]
impl CredentialStore for MemoryCredentialStore {
    fn get(&self, account: &str) -> Result<Option<String>, String> {
        Ok(self.values.lock().unwrap().get(account).cloned())
    }

    fn set(&self, account: &str, key: &str) -> Result<(), String> {
        self.values
            .lock()
            .unwrap()
            .insert(account.to_string(), key.to_string());
        Ok(())
    }

    fn delete(&self, account: &str) -> Result<(), String> {
        self.values.lock().unwrap().remove(account);
        Ok(())
    }
}

pub struct AiProfileStore {
    path: PathBuf,
    credentials: Box<dyn CredentialStore>,
}

impl AiProfileStore {
    pub fn new(path: PathBuf, credentials: Box<dyn CredentialStore>) -> Self {
        Self { path, credentials }
    }

    pub fn in_app_data(app: &tauri::AppHandle) -> Result<Self, String> {
        let dir = app
            .path()
            .app_data_dir()
            .map_err(|error| format!("No app data folder: {error}"))?;
        fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        Ok(Self::new(
            dir.join("ai-config.json"),
            Box::new(KeyringCredentialStore),
        ))
    }

    /// Credential-only access for shell paths that predate the profile store
    /// (the assist loop). No config path is read or written here.
    pub fn shared_credentials() -> Self {
        Self::new(PathBuf::new(), Box::new(KeyringCredentialStore))
    }

    pub fn load(&self) -> Result<AiConfig, String> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(AiConfig::default())
            }
            Err(error) => return Err(format!("Could not read AI configuration: {error}")),
        };
        let config = AiConfig::from_json(&text).map_err(|error| error.to_string())?;
        // A schema-1 read is migrated once, atomically. A failed write leaves
        // the original file untouched and reports the problem to the caller.
        let schema = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|value| value.get("schemaVersion").and_then(Value::as_u64))
            .unwrap_or(1);
        if schema <= 1 {
            self.save_config(&config)?;
        }
        Ok(config)
    }

    pub fn save_config(&self, config: &AiConfig) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let bytes = serde_json::to_vec_pretty(config).map_err(|error| error.to_string())?;
        atomic_write(&self.path, &bytes)
    }

    /// Read the one shared key, migrating the legacy account safely. The old
    /// entry is never deleted unless the new account already holds the key.
    pub fn read_key(&self) -> Option<String> {
        if let Ok(Some(key)) = self.credentials.get(AI_KEY_ACCOUNT) {
            return Some(key);
        }
        if let Ok(Some(legacy)) = self.credentials.get(LEGACY_AI_KEY_ACCOUNT) {
            if self.credentials.set(AI_KEY_ACCOUNT, &legacy).is_ok() {
                let _ = self.credentials.delete(LEGACY_AI_KEY_ACCOUNT);
            }
            return Some(legacy);
        }
        std::env::var("LEKHOK_AI_KEY")
            .ok()
            .filter(|key| !key.trim().is_empty())
    }

    pub fn save_key(&self, key: &str) -> Result<(), String> {
        let key = key.trim();
        if key.is_empty() {
            return Ok(());
        }
        self.credentials.set(AI_KEY_ACCOUNT, key)?;
        // Remove the legacy copy only after the shared account is durable.
        self.credentials.delete(LEGACY_AI_KEY_ACCOUNT)?;
        Ok(())
    }

    pub fn clear_key(&self) -> Result<(), String> {
        self.credentials.delete(AI_KEY_ACCOUNT)?;
        self.credentials.delete(LEGACY_AI_KEY_ACCOUNT)?;
        if std::env::var("LEKHOK_AI_KEY")
            .ok()
            .is_some_and(|key| !key.trim().is_empty())
        {
            return Err(
                "The saved key was removed, but LEKHOK_AI_KEY is still set in the environment."
                    .to_string(),
            );
        }
        Ok(())
    }

    pub fn with_key_state(&self, mut config: AiConfig) -> AiConfig {
        let key = self.read_key();
        config.key_present = key.is_some();
        if let Some(key) = key {
            config.key_hint = lekhok_core::ai::masked_key(&key);
        } else {
            config.key_hint.clear();
        }
        config
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "AI configuration path has no parent folder.".to_string())?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let temp = parent.join(format!(
        ".{}-{nonce}.tmp",
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("config")
    ));
    fs::write(&temp, bytes).map_err(|error| error.to_string())?;
    if let Err(error) = replace_file(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(format!("Could not replace AI configuration: {error}"));
    }
    Ok(())
}

#[cfg(windows)]
fn replace_file(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };
    let from: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
    let to: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
    let moved = unsafe {
        MoveFileExW(
            from.as_ptr(),
            to.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if moved == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn replace_file(from: &Path, to: &Path) -> std::io::Result<()> {
    if to.exists() {
        fs::remove_file(to)?;
    }
    fs::rename(from, to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lekhok_core::ai::{masked_key, OpenCodeLane};

    fn temp_path(label: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        std::env::temp_dir().join(format!("lekhok-ai-profile-{label}-{nonce}.json"))
    }

    #[test]
    fn migrates_legacy_config_and_shared_key_once() {
        let path = temp_path("migration");
        fs::write(
            &path,
            r#"{"enabled":true,"format":"openai_compatible","baseUrl":"https://opencode.ai/zen/v1","model":"old-model"}"#,
        )
        .unwrap();
        let credentials = Box::new(MemoryCredentialStore::default());
        credentials
            .set(LEGACY_AI_KEY_ACCOUNT, "sk-legacy-secret")
            .unwrap();
        let store = AiProfileStore::new(path.clone(), credentials);

        let config = store.load().unwrap();
        assert_eq!(config.active_model(), "old-model");
        assert_eq!(config.opencode_lane, OpenCodeLane::Zen);
        assert_eq!(store.read_key().as_deref(), Some("sk-legacy-secret"));
        assert!(store
            .credentials
            .get(LEGACY_AI_KEY_ACCOUNT)
            .unwrap()
            .is_none());
        assert_eq!(
            store.credentials.get(AI_KEY_ACCOUNT).unwrap().as_deref(),
            Some("sk-legacy-secret")
        );
        let saved = fs::read_to_string(&path).unwrap();
        assert!(saved.contains("\"schemaVersion\": 2"));
        assert!(!saved.contains("sk-legacy-secret"));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn lane_switch_does_not_change_the_other_lane_or_shared_key() {
        let path = temp_path("lanes");
        let credentials = Box::new(MemoryCredentialStore::default());
        let store = AiProfileStore::new(path.clone(), credentials);
        store.save_key("one-shared-key").unwrap();
        let mut config = AiConfig::default();
        config.opencode_zen_model = "zen-a".into();
        config.opencode_go_model = "go-b".into();
        config.select_opencode_lane(OpenCodeLane::Zen);
        store.save_config(&config).unwrap();
        config.select_opencode_lane(OpenCodeLane::Go);
        store.save_config(&config).unwrap();

        let loaded = store.load().unwrap();
        assert_eq!(loaded.opencode_lane, OpenCodeLane::Go);
        assert_eq!(loaded.opencode_zen_model, "zen-a");
        assert_eq!(loaded.active_model(), "go-b");
        assert_eq!(store.read_key().as_deref(), Some("one-shared-key"));
        let displayed = store.with_key_state(loaded);
        assert_eq!(displayed.key_hint, masked_key("one-shared-key"));
        assert!(!format!("{displayed:?}").contains("one-shared-key"));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_and_remove_use_only_the_shared_account() {
        let path = temp_path("key");
        let store = AiProfileStore::new(path.clone(), Box::new(MemoryCredentialStore::default()));
        store.save_key("shared-secret").unwrap();
        assert_eq!(
            store.credentials.get(AI_KEY_ACCOUNT).unwrap().as_deref(),
            Some("shared-secret")
        );
        store.clear_key().unwrap();
        assert!(store.read_key().is_none());
        assert!(store.credentials.get(AI_KEY_ACCOUNT).unwrap().is_none());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn invalid_and_future_configs_are_not_overwritten() {
        let path = temp_path("invalid");
        for text in ["not json", r#"{"schemaVersion":99}"#] {
            fs::write(&path, text).unwrap();
            let store =
                AiProfileStore::new(path.clone(), Box::new(MemoryCredentialStore::default()));
            assert!(store.load().is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), text);
        }
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn config_errors_never_echo_secret_material() {
        let error = AiError::MissingKey.to_string();
        assert!(!error.contains("sk-"));
        assert!(AiConfig::from_json("not json").is_err());
    }
}
