import test from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const barHtml = readFileSync(new URL("../web/bar.html", import.meta.url), "utf8");
const barTs = readFileSync(new URL("../src/bar.ts", import.meta.url), "utf8");
const keyboardHtml = readFileSync(new URL("../web/keyboard.html", import.meta.url), "utf8");
const keyboardJs = readFileSync(new URL("../web/keyboard.js", import.meta.url), "utf8");
const keyboardTs = readFileSync(new URL("../src/keyboard.ts", import.meta.url), "utf8");
const mainTs = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const mainRs = readFileSync(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
const assistRs = readFileSync(new URL("../src-tauri/src/assist.rs", import.meta.url), "utf8");
const config = JSON.parse(
  readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"),
);
const capabilities = readFileSync(
  new URL("../src-tauri/capabilities/default.json", import.meta.url),
  "utf8",
);
const verifyBundle = readFileSync(
  new URL("../../scripts/verify-tsf-bundle.ps1", import.meta.url),
  "utf8",
);
const cleanup = readFileSync(
  new URL("../../windows-ime/scripts/remove-user-profiles.ps1", import.meta.url),
  "utf8",
);

test("installer no longer bundles, stages or registers the TSF system keyboard", () => {
  assert.equal(config.build.beforeBuildCommand, "npm run build");
  assert.doesNotMatch(JSON.stringify(config.bundle.resources), /tsf-payload/);
  assert.equal(config.bundle.windows.nsis, undefined);
  assert.equal(
    existsSync(new URL("../src-tauri/windows/ime-hooks.nsh", import.meta.url)),
    false,
  );
  assert.equal(
    existsSync(new URL("../src-tauri/tsf-payload/README.txt", import.meta.url)),
    false,
  );
  assert.match(verifyBundle, /tsf-payload/);
  assert.match(verifyBundle, /NSIS_HOOK_POSTINSTALL/);
  assert.match(verifyBundle, /generated installer still references legacy TSF payload\/hooks/);
  assert.match(verifyBundle, /tauri\.conf\.json still bundles tsf-payload/);
  const stage = readFileSync(
    new URL("../../scripts/stage-windows-ime.ps1", import.meta.url),
    "utf8",
  );
  assert.doesNotMatch(stage, /desktop\\src-tauri\\tsf-payload/);
  assert.match(stage, /legacy/i);
  assert.doesNotMatch(index, /TSF|regsvr32|Lekhok Bengali profile/i);
  assert.doesNotMatch(mainTs, /TSF profile|install\/select/i);
  for (const source of [mainRs, mainTs, index, keyboardHtml, keyboardTs, assistRs]) {
    assert.doesNotMatch(
      source,
      /regsvr32|WinUserLanguageList|CTF\\TIP|lekhok_ime\.dll|tsf-payload|RunAs|UAC prompt/i,
      "runtime keyboard path must not depend on TSF, registration, language-list edits or elevation",
    );
  }
});

test("legacy cleanup removes only per-user tips/flags without elevation", () => {
  assert.match(cleanup, /Get-WinUserLanguageList/);
  assert.match(cleanup, /Set-WinUserLanguageList/);
  assert.match(cleanup, /HKCU:\\Software\\Microsoft\\CTF\\TIP/);
  assert.doesNotMatch(cleanup, /RunAs|regsvr32|Start-Process/);
  assert.match(cleanup, /does not elevate/i);
});

test("Lekhok owns English, Avro and UniBijoy layouts in its own keyboard window", () => {
  assert.match(keyboardHtml, /data-layout="english"[^>]*>English</);
  assert.match(keyboardHtml, /data-layout="avro"[^>]*>Avro</);
  assert.match(keyboardHtml, /data-layout="unibijoy"[^>]*>UniBijoy</);
  assert.match(keyboardHtml, /data-layout="unibijoy_old"[^>]*>UniBijoy Old</);
  assert.match(keyboardHtml, /id="keyboardPreview"/);
  assert.match(keyboardHtml, /id="keyboardKeys"/);
  assert.match(keyboardHtml, /keyboard\.js/);
  for (const command of [
    "keyboard_insert_text",
    "keyboard_insert_key",
    "keyboard_close",
    "desktop_transliterate",
    "desktop_bengali_render",
    "desktop_bengali_layout",
    "desktop_get_settings",
    "desktop_set_bar_language",
  ]) {
    assert.match(keyboardTs, new RegExp(`"${command}"`), `keyboard.ts uses ${command}`);
  }
  for (const event of ["lekhok-language", "lekhok-bengali-layout"]) {
    assert.match(keyboardTs, new RegExp(`"${event}"`), `keyboard.ts follows ${event}`);
  }
  assert.match(keyboardTs, /function layoutFromSettings\(/);
  assert.match(keyboardTs, /function layoutSettingValue\(/);
  assert.match(keyboardTs, /async function syncLayoutFromSettings\(/);
  assert.match(keyboardTs, /function chooseLayout\(/);
  assert.match(keyboardTs, /lekhok-keyboard-physical/);
  assert.match(keyboardTs, /keyboard_physical_reset/);
  assert.doesNotMatch(keyboardTs, /localStorage/);
  assert.match(keyboardTs, /const ROWS: string\[\]\[\] = \[/);
  assert.match(keyboardTs, /"Shift", "z", "x", "c", "v", "b", "n", "m"/);
  assert.match(keyboardTs, /"AltGr", "Space", "Enter", "Tab"/);
  assert.match(keyboardTs, /\[string, string, string, string, string\]\[\]/);
  assert.match(keyboardTs, /altgrShift/);
  assert.match(keyboardTs, /AltGr/);
  assert.ok(keyboardTs.includes("[A-Za-z0-9+'`:^$]"));
  assert.ok(mainTs.includes("[A-Za-z0-9+'`:^$]"));
  assert.match(keyboardTs, /assistIncognito/);
  assert.match(keyboardTs, /lekhok-keyboard-show/);
  assert.match(keyboardTs, /lekhok-keyboard-hide/);
  assert.match(keyboardTs, /clearBuffer\(\)/);
  assert.match(keyboardHtml, /aria-live="polite"/);
  assert.match(keyboardHtml, /focus-visible/);
  assert.doesNotMatch(keyboardTs, /record_keystroke|\/learn|learning::|console\.|fetch\(|XMLHttpRequest|https?:\/\//i);
  assert.match(keyboardJs, /keyboard_insert_text/);
});

test("main window and floating bar open the app-owned keyboard, and backend sends explicitly", () => {
  assert.match(index, /id="openKeyboard"/);
  assert.match(barHtml, /id="barKeyboard"/);
  assert.match(mainTs, /openKeyboard\.addEventListener\("click"/);
  assert.match(barTs, /barKeyboard\.addEventListener\("click"/);
  assert.match(mainTs, /invoke\("keyboard_open"\)/);
  assert.match(barTs, /"keyboard_open"/);
  assert.match(capabilities, /"lekhok-keyboard"/);

  assert.match(mainRs, /fn keyboard_window\(/);
  assert.match(mainRs, /async fn keyboard_open\(/);
  assert.match(mainRs, /fn keyboard_close\(/);
  assert.match(mainRs, /fn keyboard_insert_text\(/);
  assert.match(mainRs, /fn keyboard_insert_key\(/);
  assert.match(mainRs, /"lekhok-keyboard"/);
  assert.match(mainRs, /WS_EX_NOACTIVATE/);
  assert.match(mainRs, /PREVIOUS_FOREGROUND/);
  assert.match(mainRs, /SendInput/);
  assert.match(mainRs, /"keyboard", "Lekhok Keyboard"/);
  for (const command of [
    "keyboard_open",
    "keyboard_close",
    "keyboard_insert_text",
    "keyboard_insert_key",
  ]) {
    assert.match(mainRs, new RegExp(`\\b${command},`), `invoke handler registers ${command}`);
  }

  const keyboardBlock = mainRs.slice(
    mainRs.indexOf("fn keyboard_window("),
    mainRs.indexOf("// --- Verified local model packs"),
  );
  assert.match(keyboardBlock, /SW_SHOWNOACTIVATE/);
  assert.match(keyboardBlock, /SW_HIDE/);
  assert.match(keyboardBlock, /keyboard_ensure_external_target/);
  assert.match(keyboardBlock, /assist::keyboard_target_allowed/);
  assert.match(keyboardBlock, /lekhok-keyboard-show/);
  assert.match(keyboardBlock, /lekhok-keyboard-hide/);
  assert.doesNotMatch(keyboardBlock, /focus_previous_app|keyboard_focus_target|keyboard_target_hwnd/);
  assert.doesNotMatch(keyboardBlock, /SetWindowsHookEx|WH_KEYBOARD_LL|record_keystroke|learning::/);

  const gateStart = assistRs.indexOf("pub(crate) fn keyboard_target_allowed");
  assert.ok(gateStart > 0, "assist exposes keyboard_target_allowed");
  const gate = assistRs.slice(gateStart, gateStart + 1800);
  assert.match(gate, /PrivacyPolicy::default\(\)\.app_blocked/);
  assert.match(gate, /app_disabled\(app, &app_id\)/);
  assert.match(gate, /focused_field_refused\(\)/);
  assert.match(gate, /focused_read_only_surface\(app\)/);
  assert.doesNotMatch(gate, /record_keystroke|learning::/);
});

test("physical keyboard hook is temporary, explicit-window scoped and privacy-gated", () => {
  const inputRs = readFileSync(
    new URL("../src-tauri/src/keyboard_input.rs", import.meta.url),
    "utf8",
  );
  assert.match(mainRs, /mod keyboard_input;/);
  assert.match(mainRs, /fn keyboard_open\([\s\S]*sync_keyboard_input_layout\(&app\)/);
  assert.match(mainRs, /fn keyboard_close\([\s\S]*keyboard_input::cancel\(&app\)/);
  assert.match(mainRs, /fn desktop_quit\([\s\S]*keyboard_input::shutdown\(&app\)/);
  assert.match(mainRs, /"quit" => \{\s*keyboard_input::shutdown\(app\)/);
  assert.match(mainRs, /fn sync_keyboard_input_layout\(/);
  assert.match(mainRs, /fn window_is_visible\(/);
  assert.match(mainRs, /fn keyboard_physical_active\(/);
  assert.match(mainRs, /show_bar_window[\s\S]*sync_keyboard_input_layout\(app\)/);
  assert.match(inputRs, /pub\(crate\) fn sync\(/);
  assert.match(inputRs, /SetWindowsHookExW\(WH_KEYBOARD_LL/);
  assert.match(inputRs, /UnhookWindowsHookEx/);
  assert.match(inputRs, /LLKHF_INJECTED/);
  assert.match(inputRs, /GetForegroundWindow\(\)/);
  assert.match(inputRs, /keyboard_target_allowed\(&app\)/);
  assert.match(inputRs, /insert_keyboard_text_to_target/);
  assert.match(inputRs, /send_unicode|insert_keyboard_key_to_target/);
  assert.match(inputRs, /lekhok-keyboard-physical/);
  assert.match(inputRs, /process_keydown/);
  assert.match(inputRs, /process_keyup/);
  assert.match(inputRs, /LLKHF_EXTENDED/);
  assert.match(inputRs, /scan_to_base_key/);
  assert.match(inputRs, /US_SCAN_KEYS/);
  assert.match(inputRs, /altgr_layer_supported/);
  for (const token of [
    "UniBijoyOld", "transliterate", "layout::render_keystrokes", "layout::old::render_keystrokes",
  ]) {
    assert.match(inputRs, new RegExp(token), `keyboard_input uses ${token}`);
  }
  assert.doesNotMatch(inputRs, /record_keystroke|\/learn|learning::|console\.|https?:\/\//i);
  const phoneticStart = assistRs.indexOf("fn phonetic_active_settings(");
  assert.ok(phoneticStart > 0, "assist exposes phonetic_active_settings");
  const phonetic = assistRs.slice(phoneticStart, phoneticStart + 600);
  assert.match(phonetic, /settings\.bengali_input == "phonetic"/);
  assert.match(barTs, /lekhok-keyboard-physical/);
});
