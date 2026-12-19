import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const rustMain = readFileSync(
  new URL("../src-tauri/src/main.rs", import.meta.url),
  "utf8",
);
const backup = readFileSync(
  new URL("../src-tauri/src/backup.rs", import.meta.url),
  "utf8",
);
const assist = readFileSync(
  new URL("../src-tauri/src/assist.rs", import.meta.url),
  "utf8",
);
const updater = readFileSync(
  new URL("../src-tauri/src/updater.rs", import.meta.url),
  "utf8",
);
const coreAi = readFileSync(
  new URL("../../core/src/ai.rs", import.meta.url),
  "utf8",
);

function panelHtml(key) {
  const marker = `data-settings-panel="${key}"`;
  const start = index.indexOf(marker);
  assert.ok(start >= 0, `panel ${key} exists`);
  const next = index.indexOf('data-settings-panel="', start + marker.length);
  return index.slice(start, next < 0 ? index.length : next);
}

function plainText(html) {
  return html
    .replace(/<[^>]+>/g, "")
    .replace(/&amp;/g, "&")
    .replace(/\s+/g, " ")
    .trim();
}

test("sync passphrase is remembered only in Windows Credential Manager by explicit opt-in", () => {
  assert.match(backup, /SYNC_PASSPHRASE_ACCOUNT: &str = "sync-passphrase"/);
  assert.match(backup, /trait SecretStore/);
  assert.match(backup, /SystemSecretStore/);
  assert.match(backup, /pub fn store_sync_passphrase/);
  assert.match(backup, /pub fn load_sync_passphrase/);
  assert.match(backup, /pub fn clear_sync_passphrase/);
  assert.match(backup, /pub fn has_sync_passphrase/);
  assert.match(backup, /validate_sync_passphrase/);
  assert.match(backup, /fn sync_passphrase_round_trips_in_secret_store_without_touching_settings/);
  assert.match(rustMain, /fn remember_sync_passphrase_if_enabled/);
  assert.match(rustMain, /backup::store_sync_passphrase\(passphrase\)/);
  assert.match(rustMain, /backup::clear_sync_passphrase\(\)/);
  assert.match(rustMain, /backup::load_sync_passphrase\(\)/);
  assert.match(main, /driveRememberPassphrase/);
  assert.match(main, /Remember sync passphrase on this PC/);
  assert.match(index, /id="driveRememberPassphrase"/);
  assert.match(index, /Windows Credential Manager/);
  const syncHtml = panelHtml("sync");
  assert.match(syncHtml, /id="backupLock"[^>]*title="Clear the passphrase from memory and Windows Credential Manager"/);
  assert.match(syncHtml, /Cleared by Lock passphrase, Disconnect, or turning this off/);
});

test("automatic Drive sync has presets, startup catch-up, remembered unlock and bounded backoff", () => {
  assert.match(
    rustMain,
    /DRIVE_SYNC_INTERVAL_CHOICES: \[u64; 4\] = \[60, 300, 900, 1800\]/,
  );
  assert.match(
    rustMain,
    /DEFAULT_DRIVE_SYNC_INTERVAL_SECS: u64 = 300/,
  );
  assert.match(rustMain, /AUTO_SYNC_POLL_SECS: u64 = 5/);
  assert.match(rustMain, /fn normalize_drive_sync_interval/);
  assert.match(rustMain, /fn auto_sync_retry_delay/);
  assert.match(rustMain, /fn note_auto_sync_success/);
  assert.match(rustMain, /fn note_auto_sync_failure/);
  assert.match(rustMain, /reset_auto_sync_schedule/);
  const autoSyncStart = rustMain.indexOf("fn spawn_backup_auto_sync");
  const autoSyncEnd = rustMain.indexOf("#[tauri::command]", autoSyncStart);
  assert.ok(autoSyncStart > 0 && autoSyncEnd > autoSyncStart);
  const autoSync = rustMain.slice(autoSyncStart, autoSyncEnd);
  assert.match(autoSync, /settings\.drive_auto_sync/);
  assert.match(autoSync, /session_passphrase\(\)/);
  assert.match(autoSync, /backup::load_sync_passphrase\(\)/);
  assert.match(autoSync, /settings\.drive_remember_passphrase/);
  assert.match(autoSync, /AUTO_SYNC_POLL_SECS/);
  assert.match(autoSync, /perform_sync/);
  assert.match(autoSync, /confirmed_folder_id/);
  assert.match(rustMain, /setup restores remembered passphrase|settings\.drive_auto_sync && settings\.drive_remember_passphrase/);
  assert.match(rustMain, /previous_auto != settings\.drive_auto_sync/);
  assert.match(rustMain, /previous_remember && !settings\.drive_remember_passphrase/);

  const syncHtml = panelHtml("sync");
  for (const token of [
    'id="driveSyncInterval"',
    'value="60"',
    'value="300"',
    'value="900"',
    'value="1800"',
    "Every 1 minute",
    "Every 5 minutes",
    "Every 15 minutes",
    "Every 30 minutes",
    "catch up after launch",
    "does not run while Lekhok is fully closed",
  ]) {
    assert.ok(syncHtml.includes(token), `Sync panel missing ${token}`);
  }
  assert.match(main, /DRIVE_SYNC_INTERVAL_CHOICES = \[60, 300, 900, 1800\]/);
  assert.match(main, /function formatSyncInterval/);
  assert.match(main, /autoSyncReady/);
  assert.match(main, /nextAutoSyncUnix/);
  assert.match(main, /Startup catch-up is scheduled/);
});

test("Keyboard shortcuts panel is the complete searchable reference", () => {
  const shortcutsHtml = panelHtml("shortcuts");
  const text = plainText(shortcutsHtml);
  for (const token of [
    // Editable global shortcuts.
    "Change language shortcut",
    "Ctrl+Alt+L",
    "Bengali layout shortcut",
    "Ctrl+Alt+B",
    "Meaning lookup shortcut",
    "Ctrl+Shift+`",
    "Suggest now shortcut",
    "Ctrl+Space",
    // Fixed global shortcuts.
    "Toggle floating bar",
    "Ctrl+Alt+K",
    "Pause or resume ghost line",
    "Ctrl+Alt+P",
    "Review focused line",
    "Ctrl+Alt+F",
    "Open AI Assist",
    "Ctrl+Alt+A",
    "Toggle caret action panel",
    "Ctrl+Shift+Space",
    "Check grammar",
    "Ctrl+Shift+G",
    "Check typos",
    "Ctrl+Shift+T",
    // Caret action popup keys.
    "Caret action menu keys",
    "Open or close action list",
    "Alt+Down",
    "F4",
    "1–8",
    "Move through the action list",
    "Home",
    "End",
    "Cycle actions",
    "Copy preview",
    "Ctrl+C",
    "Close list or popup",
    "Dismiss and continue typing",
    // In-app keys.
    "Lekhok editor and panels",
    "Accept inline fix or suggestion",
    "Accept next word",
    "Dismiss in editor",
    "Commit editor line",
    "Search settings",
    "Ctrl+F",
    "Save or cancel an edited entry",
    "Ghost color picker",
    "Close popups",
  ]) {
    assert.ok(text.includes(token), `Keyboard shortcuts reference missing: ${token}`);
  }
  for (const id of [
    "languageShortcut",
    "layoutShortcut",
    "meaningShortcut",
    "forceKey",
    "acceptKey",
    "wordKey",
    "dismissKey",
    "cycleKey",
    "shortcutLiveState",
  ]) {
    assert.ok(shortcutsHtml.includes(`id="${id}"`), `Shortcuts panel missing #${id}`);
  }
  assert.match(shortcutsHtml, /Fixed chords cannot be recorded into an editable shortcut/);
  assert.match(styles, /\.shortcut-keys/);
  assert.match(styles, /\.shortcut-live/);
  assert.match(main, /SHORTCUT_STATE_LABELS/);
  assert.match(main, /function refreshShortcutLiveState/);
  assert.match(main, /desktop_shortcut_state/);
  assert.match(main, /Active now/);
  assert.match(rustMain, /"toggle=Ctrl\+Alt\+K"/);
  assert.match(rustMain, /"caret=Ctrl\+Shift\+Space"/);
  assert.match(rustMain, /"grammar=Ctrl\+Shift\+G"/);
  assert.match(rustMain, /"typo=Ctrl\+Shift\+T"/);
  assert.match(
    index,
    /<strong>Everyday shortcuts<\/strong>[\s\S]{0,260}Settings → Keyboard shortcuts/,
  );
});

test("expected and informational issue reports stay out of the public issue pipeline", () => {
  assert.match(rustMain, /fn issue_is_actionable\(severity: &str, action: &str\) -> bool/);
  assert.match(
    rustMain,
    /if !issue_is_actionable\(severity, action\) \{\s*show_notice_toast\(app, code, severity, message, action\);\s*return;/,
  );
  assert.match(
    rustMain,
    /filter\(\|issue\| issue_is_actionable\(&issue\.severity, &issue\.action\)\)/,
  );
  assert.match(rustMain, /Informational notices cannot be reported as issues/);
  assert.match(rustMain, /fn informational_issue_notices_are_not_actionable/);
  assert.match(
    assist,
    /show_notice_toast\([\s\S]{0,120}"surface\.read-only"/,
  );
  assert.match(
    assist,
    /show_notice_toast\([\s\S]{0,160}"ai\.prewarm"/,
  );
  assert.match(assist, /show_notice_toast\([\s\S]{0,160}"app\.disabled"/);
  assert.doesNotMatch(
    assist,
    /report_issue\([\s\S]{0,160}"surface\.(?:read-only|unsupported)"/,
  );
  assert.match(updater, /fn is_reportable\(&self\) -> bool/);
  assert.match(
    updater,
    /matches!\(self\.stage, "checksum" \| "permission" \| "helper"\)/,
  );
  assert.match(updater, /if error\.is_reportable\(\)/);
  assert.match(updater, /if auto && error\.is_reportable\(\)/);
  assert.match(updater, /fn only_unexpected_update_stages_are_reportable/);
  assert.match(coreAi, /fn invalid_api_key_400_is_auth_not_reportable_and_redacts_key/);
  assert.match(coreAi, /fn google_max_tokens_thinking_response_is_expected_token_limit/);
  assert.match(coreAi, /assert!\(!error\.is_reportable_issue\(\)\)/);
});
