import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const driveSync = readFileSync(
  new URL("../src-tauri/src/drive_sync.rs", import.meta.url),
  "utf8",
);
const backup = readFileSync(
  new URL("../src-tauri/src/backup.rs", import.meta.url),
  "utf8",
);
const rustMain = readFileSync(
  new URL("../src-tauri/src/main.rs", import.meta.url),
  "utf8",
);
const assist = readFileSync(
  new URL("../src-tauri/src/assist.rs", import.meta.url),
  "utf8",
);

test("one shared app.lekhok.desktop folder per Google account with one shared file", () => {
  assert.match(driveSync, /ROOT_FOLDER_NAME: &str = "app\.lekhok\.desktop"/);
  assert.match(driveSync, /SHARED_FILE_NAME: &str = "lekhok-sync\.lekbackup"/);
  assert.match(driveSync, /DRIVE_SCOPE: &str = backup::DRIVE_SCOPE/);
  assert.match(backup, /DRIVE_SCOPE: &str = "https:\/\/www\.googleapis\.com\/auth\/drive\.file"/);
  assert.match(driveSync, /lekhokKind.*root/);
  assert.match(driveSync, /lekhokKind.*shared-sync/);
  assert.match(driveSync, /Ensure_root_folder|ensure_root_folder/);
  assert.match(driveSync, /app\.lekhok\.desktop/);
  // No per-device folder/file layout is written.
  assert.doesNotMatch(driveSync, /device-\{shortId\}|device folder creation/);
  assert.match(driveSync, /spaces=drive/);
  assert.doesNotMatch(driveSync, /spaces=appDataFolder/);
});

test("sync merges all devices deterministically with E-Tag conflict retry", () => {
  assert.match(driveSync, /pub fn merge_snapshots/);
  assert.match(driveSync, /pub fn merge_all_snapshots/);
  assert.match(driveSync, /pub fn initialize_all_clocks/);
  assert.match(driveSync, /pub fn absorb_snapshot/);
  assert.match(driveSync, /FieldClock/);
  assert.match(driveSync, /choose_clocked/);
  assert.match(driveSync, /merge_profiles/);
  assert.match(driveSync, /"If-Match"/);
  assert.match(driveSync, /MAX_SYNC_ATTEMPTS: usize = 3/);
  assert.match(driveSync, /"conflict"/);
  assert.match(driveSync, /retry/i);
  assert.match(driveSync, /status == 412 \|\| response\.status == 409/);
  assert.match(driveSync, /forgotten/);
});

test("Drive connection verifies the shared folder and account before syncing", () => {
  assert.match(rustMain, /async fn drive_connect/);
  assert.match(rustMain, /async fn drive_confirm_folder/);
  assert.match(rustMain, /async fn drive_check_folder/);
  assert.match(rustMain, /async fn drive_sync_now/);
  assert.match(rustMain, /fn open_google_api_disclosure/);
  for (const command of [
    "drive_connect",
    "drive_confirm_folder",
    "drive_check_folder",
    "drive_sync_now",
    "drive_backup",
    "drive_restore",
    "backup_export",
    "backup_import",
  ]) {
    assert.match(
      rustMain,
      new RegExp(`\\b${command},`),
      `command ${command} is registered`,
    );
  }
  assert.match(rustMain, /confirmed_folder_id/);
  assert.match(rustMain, /linked to a different Google account/);
  assert.match(rustMain, /Confirm the shared app\.lekhok\.desktop folder before syncing/);
  assert.match(driveSync, /Their own separate|different Google account/);
});

test("portable sync data excludes credentials, machine-local settings and binaries", () => {
  assert.match(rustMain, /fn portable_data_from/);
  const start = rustMain.indexOf("fn portable_data_from");
  const end = rustMain.indexOf("fn apply_portable_settings", start);
  assert.ok(start > 0 && end > start);
  const portable = rustMain.slice(start, end);
  for (const forbidden of [
    "start_with_windows",
    "start_minimized",
    "use_proxy",
    "proxy_host",
    "proxy_port",
    "gpu_offload",
    "drive_client_id",
    "drive_auto_sync",
    "drive_sync_interval_secs",
    "drive_remember_passphrase",
    "api_key",
    "lekhok-diagnostics",
  ]) {
    assert.ok(
      !portable.includes(forbidden),
      `portable data must not include ${forbidden}`,
    );
  }
  assert.match(portable, /backup_settings_snapshot/);
  assert.match(portable, /app_enabled/);
  assert.match(portable, /app_styles/);
  assert.match(portable, /portable_ai_config_value/);
  assert.match(portable, /dictionary_sync_metadata/);
  const aiStart = rustMain.indexOf("fn portable_ai_config_value");
  const aiEnd = rustMain.indexOf("fn apply_portable_ai_config", aiStart);
  const ai = rustMain.slice(aiStart, aiEnd);
  for (const removed of [
    "enabled",
    "requestsThisMonth",
    "periodStartUnix",
    "keyHint",
    "keyPresent",
    "opencodeSessionId",
  ]) {
    assert.ok(ai.includes(removed), `portable AI config strips ${removed}`);
  }
  assert.match(rustMain, /fn apply_portable_ai_config/);
  assert.match(rustMain, /next\.enabled = current\.enabled/);
  assert.match(rustMain, /next\.key_hint = current\.key_hint/);
  assert.match(assist, /^(?![\s\S]*drive_sync::)[\s\S]*$/);
});

test("Sync and Backup settings pages match the requested layout", () => {
  assert.match(index, /data-settings-target="sync"/);
  assert.match(index, /data-settings-target="backup"/);
  const syncStart = index.indexOf('data-settings-panel="sync"');
  const backupStart = index.indexOf('data-settings-panel="backup"');
  assert.ok(syncStart > 0 && backupStart > syncStart);
  const syncHtml = index.slice(syncStart, backupStart);
  const backupHtml = index.slice(backupStart);
  for (const token of [
    "Google Drive",
    "id=\"syncNow\"",
    "Google API Disclosure",
    "id=\"googleApiDisclosure\"",
    "Enabling Sync keeps",
    "app.lekhok.desktop",
    "id=\"syncConfirmSection\"",
    "id=\"syncFolderConsent\"",
    "id=\"syncConfirmButton\"",
    "Confirm this device may sync with the shared app.lekhok.desktop folder",
  ]) {
    assert.ok(syncHtml.includes(token), `Sync page missing ${token}`);
  }
  for (const token of [
    "Manual backup",
    "Data backup",
    "id=\"backupExport\"",
    "Data restore",
    "id=\"backupImport\"",
    "Backup and restoration can require significant storage space",
    "id=\"backupStorageWarning\"",
  ]) {
    assert.ok(backupHtml.includes(token), `Backup page missing ${token}`);
  }
  assert.match(styles, /\.drive-sync-card/);
  assert.match(styles, /\.sync-storage-warning/);
  assert.match(main, /function renderBackupStatus/);
  assert.match(main, /function updateSyncConfirmControls/);
  assert.match(main, /function doDriveSync/);
  assert.match(main, /drive_connect/);
  assert.match(main, /drive_confirm_folder/);
  assert.match(main, /drive_check_folder/);
  assert.match(main, /drive_sync_now/);
  assert.match(main, /open_google_api_disclosure/);
  assert.match(main, /manualPassphrase/);
  assert.match(main, /backupExport/);
  assert.match(main, /backupImport/);
});

test("manual backup includes non-secret AI config and legacy sync migration stays safe", () => {
  assert.match(rustMain, /seal_payload\(&payload, &passphrase\)/);
  assert.match(rustMain, /"aiConfig"/);
  assert.match(rustMain, /"dictionaryPacks"/);
  assert.match(rustMain, /apply_portable_ai_config/);
  assert.match(backup, /pub fn seal_json/);
  assert.match(backup, /pub fn open_json/);
  assert.match(backup, /read_legacy_hidden_backup/);
  assert.match(rustMain, /legacy-pending\.lekbackup/);
  assert.match(backup, /drive\.file/);
});
