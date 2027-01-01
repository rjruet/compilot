import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const backup = readFileSync(
  new URL("../src-tauri/src/backup.rs", import.meta.url),
  "utf8",
);
const rustMain = readFileSync(
  new URL("../src-tauri/src/main.rs", import.meta.url),
  "utf8",
);
const buildRs = readFileSync(
  new URL("../src-tauri/build.rs", import.meta.url),
  "utf8",
);
const ci = readFileSync(new URL("../../.github/workflows/ci.yml", import.meta.url), "utf8");
const release = readFileSync(
  new URL("../../.github/workflows/release.yml", import.meta.url),
  "utf8",
);

test("built-in Lekhok Google OAuth desktop client is the default for every user", () => {
  assert.match(
    backup,
    /DEFAULT_GOOGLE_CLIENT_ID: &str =\s*"551118804138-sahbkg6scur625l22bhvtqqfrjh0geg6\.apps\.googleusercontent\.com"/,
  );
  assert.match(backup, /BUILD_GOOGLE_CLIENT_ID/);
  assert.match(backup, /BUILD_GOOGLE_CLIENT_SECRET/);
  assert.match(backup, /google_oauth_defaults\.rs/);
  assert.match(backup, /pub fn default_google_client_id\(\)/);
  assert.match(backup, /fn resolve_oauth_client_parts\(/);
  assert.match(backup, /pub\(crate\) fn resolve_oauth_client\(/);
  assert.match(backup, /DriveScope|DRIVE_SCOPE/);
  assert.match(backup, /https:\/\/www\.googleapis\.com\/auth\/drive\.file/);
  assert.match(backup, /code_challenge_method=S256/);
  assert.match(backup, /prompt=consent/);
  // The client ID identifies the app; each user still gets a per-device refresh
  // token in Credential Manager for the Google account they sign into.
  assert.match(backup, /oauth-refresh-token/);
  assert.match(backup, /oauth-client-secret/);
  assert.match(backup, /oauth-client-id/);
});

test("build-time OAuth defaults come from repo variable and secret without logging", () => {
  assert.match(buildRs, /LEKHOK_GOOGLE_CLIENT_ID/);
  assert.match(buildRs, /LEKHOK_GOOGLE_CLIENT_SECRET/);
  assert.match(buildRs, /cargo:rerun-if-env-changed=\{name\}/);
  assert.match(buildRs, /google_oauth_defaults\.rs/);
  assert.doesNotMatch(buildRs, /cargo:rustc-env/);
  assert.doesNotMatch(buildRs, /print(?:ln)?!\([^)]*client_secret/);
  const googleClientSecretPrefix = ["GO", "CSPX-"].join("");
  assert.ok(!buildRs.includes(googleClientSecretPrefix));
  assert.ok(!backup.includes(googleClientSecretPrefix));
  assert.ok(!rustMain.includes(googleClientSecretPrefix));
  assert.ok(!ci.includes(googleClientSecretPrefix));
  assert.ok(!release.includes(googleClientSecretPrefix));

  for (const workflow of [ci, release]) {
    assert.match(workflow, /vars\.LEKHOK_GOOGLE_CLIENT_ID/);
    assert.match(workflow, /secrets\.LEKHOK_GOOGLE_CLIENT_SECRET/);
  }
  assert.match(release, /google_oauth_client=builtin/);
  assert.match(release, /google_oauth_client_secret=embedded/);
  assert.match(ci, /google_oauth_client_secret=embedded/);
});

test("Sync uses the built-in client by default with optional custom OAuth fields and guides passphrase/folder confirmation", () => {
  const connectStart = main.indexOf("async function connectGoogleDrive");
  const wireStart = main.indexOf("function wireBackupEvents");
  assert.ok(connectStart > 0 && wireStart > connectStart);
  const connect = main.slice(connectStart, wireStart);
  assert.doesNotMatch(connect, /if \(!clientId\)/);
  assert.match(connect, /const clientId = driveClientId\.value\.trim\(\)/);
  assert.match(connect, /const clientSecret = driveClientSecret\.value\.trim\(\) \|\| null/);
  assert.match(
    connect,
    /invoke<BackupStatusView>\("drive_connect",\s*\{\s*clientId,\s*clientSecret,?\s*\}\)/,
  );
  assert.match(connect, /driveClientSecret\.value = ""/);
  assert.match(connect, /hasUsablePassphrase\(\)/);
  assert.match(connect, /syncAdvanced\.open = true/);
  assert.match(main, /function hasUsablePassphrase/);
  assert.match(main, /function promptForSyncPassphrase/);
  assert.match(main, /Google Drive connected\. Enter a Sync passphrase/);
  assert.match(main, /drive_sync_now/);

  const syncStart = index.indexOf('data-settings-panel="sync"');
  const backupStart = index.indexOf('data-settings-panel="backup"');
  const syncHtml = index.slice(syncStart, backupStart);
  for (const removed of [
    'id="driveOAuthNote"',
    'id="driveConnect"',
    'id="backupNow"',
    'id="backupRestore"',
  ]) {
    assert.ok(!syncHtml.includes(removed), `Sync page still contains ${removed}`);
  }
  for (const custom of ['id="driveClientId"', 'id="driveClientSecret"', "Custom Google OAuth client ID (optional)"]) {
    assert.ok(syncHtml.includes(custom), `Sync page missing optional custom OAuth ${custom}`);
  }
  for (const kept of [
    'id="backupPassphrase"',
    'id="backupKeepPassphrase"',
    'id="backupLock"',
    'id="driveAutoSync"',
    'id="driveDisconnect"',
    'id="syncFolderIdentity"',
    "Disconnect Google Drive",
    "sign in with your own Google",
    "browser tab",
  ]) {
    assert.ok(syncHtml.includes(kept), `Sync page missing ${kept}`);
  }
  assert.doesNotMatch(main, /backupNow|backupRestore|driveConnect\.addEventListener|drive_restore/);
  assert.match(backup, /no embedded Google OAuth client secret\. Use an official Lekhok build/);
  assert.match(backup, /Settings -> Sync -> Advanced/);
});

test("built-in OAuth secret never enters settings snapshots, backups or portable sync data", () => {
  const snapshotStart = rustMain.indexOf("fn backup_settings_snapshot");
  const snapshotEnd = rustMain.indexOf("fn merge_backup_settings", snapshotStart);
  assert.ok(snapshotStart > 0 && snapshotEnd > snapshotStart);
  const snapshot = rustMain.slice(snapshotStart, snapshotEnd);
  assert.doesNotMatch(snapshot, /client_secret|BUILD_GOOGLE_CLIENT_SECRET|DEFAULT_GOOGLE_CLIENT_ID/);
  assert.doesNotMatch(snapshot, /drive_client_id|drive_auto_sync|drive_sync_interval_secs|drive_remember_passphrase/);

  const portableStart = rustMain.indexOf("fn portable_data_from");
  const portableEnd = rustMain.indexOf("fn apply_portable_settings", portableStart);
  assert.ok(portableStart > 0 && portableEnd > portableStart);
  const portable = rustMain.slice(portableStart, portableEnd);
  assert.doesNotMatch(portable, /client_secret|BUILD_GOOGLE_CLIENT_SECRET|DEFAULT_GOOGLE_CLIENT_ID/);
  assert.doesNotMatch(portable, /drive_client_id|drive_auto_sync|drive_sync_interval_secs|drive_remember_passphrase/);

  const connectStart = rustMain.indexOf("async fn drive_connect");
  const confirmStart = rustMain.indexOf("async fn drive_confirm_folder", connectStart);
  assert.ok(connectStart > 0 && confirmStart > connectStart);
  const connect = rustMain.slice(connectStart, confirmStart);
  assert.match(connect, /backup::resolve_oauth_client\(&override_client_id/);
  assert.match(connect, /if let Some\(secret\) = secret_to_store\.as_deref\(\)/);
  assert.match(connect, /store_client_secret_for\(&client_id_for, secret\)/);
  assert.match(connect, /else if uses_embedded_secret/);
  assert.match(connect, /clear_client_secret\(\)/);
  assert.match(connect, /settings\.drive_client_id = override_client_id/);
  // Blank input must remain blank in settings so the built-in client can be
  // updated by a later build without persisting a stale override.
  assert.doesNotMatch(connect, /settings\.drive_client_id = client_id;/);
  assert.match(rustMain, /google_oauth_client_secret=\{\}/);
  assert.match(rustMain, /google_oauth_client=\{\}/);
  assert.doesNotMatch(buildRs, /dbg!|eprintln!/);
});
