import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const backup = readFileSync(new URL("../src-tauri/src/backup.rs", import.meta.url), "utf8");
const rustMain = readFileSync(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
const cargo = readFileSync(new URL("../src-tauri/Cargo.toml", import.meta.url), "utf8");
const engine = readFileSync(new URL("../../core/src/engine.rs", import.meta.url), "utf8");
const profile = readFileSync(new URL("../../core/src/profile.rs", import.meta.url), "utf8");
const assist = readFileSync(new URL("../src-tauri/src/assist.rs", import.meta.url), "utf8");

test("local profile is protected at rest with Windows DPAPI and migrates plaintext", () => {
  assert.match(engine, /pub trait ProfileCipher/);
  assert.match(engine, /with_profile_cipher/);
  assert.match(engine, /profile_cipher: Option<Arc<dyn ProfileCipher>>/);
  assert.match(profile, /write_atomic_bytes/);
  assert.match(profile, /load_bytes/);
  assert.match(backup, /CryptProtectData/);
  assert.match(backup, /CryptUnprotectData/);
  assert.match(backup, /LEKHOKENC1/);
  assert.match(rustMain, /fn engine_with_profile/);
  assert.match(rustMain, /Engine::with_profile_cipher\(path, dpapi_cipher\(\)\)/);
  assert.match(rustMain, /DpapiProfileCipher/);
  assert.match(cargo, /"Win32_Security_Cryptography"/);
  assert.match(cargo, /aes-gcm/);
  assert.match(cargo, /argon2/);
});

test("backup payloads are passphrase-encrypted with Argon2id + AES-256-GCM before upload", () => {
  assert.match(backup, /Argon2::new\(Algorithm::Argon2id/);
  assert.match(backup, /Aes256Gcm/);
  assert.match(backup, /lekhok-encrypted-backup/);
  assert.match(backup, /MIN_PASSPHRASE_CHARS/);
  assert.match(backup, /seal_payload/);
  assert.match(backup, /open_payload/);
  assert.match(backup, /plain_sha256/);
  assert.match(backup, /format: "lekhok-encrypted-backup"/);
  assert.match(backup, /cipher: "aes-256-gcm"/);
  assert.match(rustMain, /backup::seal_payload\(&payload, &passphrase\)/);
});

test("Google Drive OAuth uses PKCE, drive.file scope and Credential Manager only", () => {
  assert.match(backup, /drive\.file/);
  assert.match(backup, /code_challenge_method=S256/);
  assert.match(backup, /127\.0\.0\.1:0/);
  assert.match(backup, /oauth-refresh-token/);
  assert.match(backup, /oauth-client-secret/);
  // The hidden appDataFolder is referenced only by legacy migration reads.
  assert.match(backup, /read_legacy_hidden_backup/);
  assert.match(backup, /appDataFolder/);
  assert.match(backup, /lekhok-profile\.lekbackup/);
  assert.match(backup, /keyring::Entry::new/);
  assert.match(backup, /Authorization/);
  assert.doesNotMatch(backup, /println!|eprintln!|dbg!/);
});

test("backup snapshot excludes secrets and machine-only settings", () => {
  assert.match(rustMain, /fn backup_settings_snapshot/);
  assert.match(rustMain, /fn merge_backup_settings/);
  const snapshotStart = rustMain.indexOf("fn backup_settings_snapshot");
  const snapshotEnd = rustMain.indexOf("fn merge_backup_settings", snapshotStart);
  assert.ok(snapshotStart > 0 && snapshotEnd > snapshotStart);
  const snapshot = rustMain.slice(snapshotStart, snapshotEnd);
  for (const forbidden of [
    "drive_client_id",
    "drive_auto_sync",
    "drive_sync_interval_secs",
    "drive_remember_passphrase",
    "passphrase",
    "use_proxy",
    "proxy_host",
    "proxy_port",
    "auto_update",
    "start_with_windows",
    "gpu_offload",
    "api_key",
    "ai_key",
  ]) {
    assert.ok(
      !snapshot.includes(forbidden),
      `backup snapshot must not include ${forbidden}`,
    );
  }
  assert.match(snapshot, /settings\.theme/);
  assert.match(snapshot, /settings\.assist_ghost_color/);
  assert.match(snapshot, /settings\.dictionary_meanings/);
  assert.match(backup, /merge_profile/);
  assert.match(backup, /forgotten/);
});

test("Drive commands and auto-sync are explicit, opt-in and off the typing path", () => {
  for (const command of [
    "backup_status",
    "backup_export",
    "backup_import",
    "backup_lock",
    "drive_connect",
    "drive_disconnect",
    "drive_backup",
    "drive_restore",
  ]) {
    assert.match(
      rustMain,
      new RegExp(`(?:async )?fn ${command}\\b`),
      `missing command ${command}`,
    );
    assert.match(
      rustMain,
      new RegExp(`\\b${command},`),
      `command ${command} is not registered`,
    );
  }
  const autoSyncStart = rustMain.indexOf("fn spawn_backup_auto_sync");
  assert.ok(autoSyncStart > 0);
  const autoSync = rustMain.slice(
    autoSyncStart,
    rustMain.indexOf("#[tauri::command]", autoSyncStart),
  );
  assert.match(autoSync, /settings\.drive_auto_sync/);
  assert.match(autoSync, /session_passphrase\(\)/);
  assert.match(autoSync, /load_sync_passphrase\(\)/);
  assert.match(autoSync, /drive_remember_passphrase/);
  assert.match(autoSync, /confirmed_folder_id/);
  assert.match(autoSync, /perform_sync/);
  assert.match(autoSync, /AUTO_SYNC_POLL_SECS/);
  assert.match(autoSync, /Duration::from_secs\(AUTO_SYNC_POLL_SECS\)/);
  assert.match(autoSync, /backup\.set_next_auto_sync\(Some\(now\)\)/);
  assert.doesNotMatch(autoSync, /Duration::from_secs\(60\)/);
  assert.match(rustMain, /drive_auto_sync: false/);
  assert.match(
    rustMain,
    /drive_client_id: String::new\(\),\s*drive_auto_sync: false,\s*drive_sync_interval_secs: DEFAULT_DRIVE_SYNC_INTERVAL_SECS,\s*drive_remember_passphrase: false/,
  );
  assert.match(rustMain, /fn auto_sync_retry_delay/);
  assert.match(rustMain, /fn note_auto_sync_failure/);
  assert.doesNotMatch(assist, /drive_sync::|DriveClient|drive_backup|drive_restore/);
});

test("Settings has a Backup & Sync panel with passphrase, DPAPI status, export/import and Drive controls", () => {
  assert.match(index, /data-settings-target="backup"/);
  assert.match(index, /data-settings-panel="backup"/);
  for (const id of [
    "backupSection",
    "backupProfileStatus",
    "backupPassphrase",
    "backupKeepPassphrase",
    "backupPassphraseStatus",
    "backupExport",
    "backupImport",
    "backupLock",
    "backupDriveSection",
    "backupDriveStatus",
    "driveDisconnect",
    "driveAutoSync",
    "driveSyncInterval",
    "driveRememberPassphrase",
    "backupSyncStatus",
  ]) {
    assert.ok(index.includes(`id="${id}"`), `missing #${id}`);
  }
  for (const id of ["driveClientId", "driveClientSecret"]) {
    assert.ok(index.includes(`id="${id}"`), `missing optional custom OAuth #${id}`);
  }
  assert.match(main, /driveClientId\.value/);
  assert.match(main, /driveClientSecret\.value\s*=\s*""/);
  for (const removed of ["driveConnect", "backupNow", "backupRestore", "driveOAuthNote"]) {
    assert.ok(!index.includes(`id="${removed}"`), `removed #${removed} is still present`);
    assert.ok(!main.includes(`${removed}.`), `removed ${removed} wiring is still present`);
  }
  assert.match(main, /interface BackupStatusView/);
  assert.match(main, /backup_status/);
  assert.match(main, /backup_export/);
  assert.match(main, /backup_import/);
  assert.match(main, /backup_lock/);
  assert.match(main, /drive_connect/);
  assert.match(main, /drive_disconnect/);
  assert.match(main, /drive_sync_now/);
  assert.match(main, /lekhok-backup-status/);
  assert.match(main, /renderBackupStatus/);
  assert.match(main, /driveAutoSync\.checked/);
  assert.match(main, /driveRememberPassphrase\.checked/);
  assert.match(main, /driveSyncInterval\.value/);
  assert.match(main, /formatSyncInterval/);
  assert.match(main, /passphraseRemembered/);
  assert.match(main, /nextAutoSyncUnix/);
  assert.match(main, /backupKeepPassphrase\.checked/);
  assert.match(main, /Local profile: protected with Windows DPAPI/);
  assert.match(styles, /\.backup-fields/);
  assert.doesNotMatch(main, /drive_restore/);
});
