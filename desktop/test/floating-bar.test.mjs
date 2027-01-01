import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const barHtml = readFileSync(new URL("../web/bar.html", import.meta.url), "utf8");
const mainTs = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const barTs = readFileSync(new URL("../src/bar.ts", import.meta.url), "utf8");
const mainRs = readFileSync(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
const capabilities = readFileSync(
  new URL("../src-tauri/capabilities/default.json", import.meta.url),
  "utf8",
);

test("floating bar is a separate always-on-top window, not a mode of the main window", () => {
  assert.match(capabilities, /"lekhok-bar"/);
  assert.match(mainRs, /fn ensure_bar_window\(/);
  assert.match(mainRs, /"lekhok-bar"/);
  assert.match(mainRs, /WebviewUrl::App\("bar\.html"\.into\(\)\)/);
  assert.match(mainRs, /fn show_bar_window\(/);
  assert.match(mainRs, /fn hide_bar_window\(/);
  assert.match(mainRs, /fn bar_window_is_visible\(/);
  assert.match(mainRs, /ShowWindow\(hwnd, SW_SHOWNOACTIVATE\)/);
  assert.match(mainRs, /HWND_TOPMOST/);
  assert.match(mainRs, /ShowWindow\(hwnd, SW_HIDE\)/);
  assert.match(mainRs, /\.always_on_top\(true\)/);
  assert.match(mainRs, /\.skip_taskbar\(true\)/);

  const ensure = mainRs.slice(
    mainRs.indexOf("fn ensure_bar_window("),
    mainRs.indexOf("/// Show the separate floating bar"),
  );
  assert.match(ensure, /WS_EX_NOACTIVATE/);
  assert.match(ensure, /WS_EX_TOOLWINDOW/);

  const mode = mainRs.slice(
    mainRs.indexOf("fn apply_window_mode("),
    mainRs.indexOf("fn build_tray("),
  );
  assert.match(mode, /"full"[\s\S]*show_bar_window\(app\)/);
  assert.match(mode, /"bar"[\s\S]*show_bar_window\(app\)/);
  assert.match(mode, /"tray"[\s\S]*hide_bar_window\(app\)/);
  assert.doesNotMatch(mode, /set_size\(tauri::LogicalSize::new\(BAR_WIDTH/);
  assert.doesNotMatch(mode, /set_decorations\(/);
  assert.doesNotMatch(mode, /set_skip_taskbar\(/);
  assert.doesNotMatch(mainRs, /static BAR_MODE|BAR_MODE\.store/);
  assert.doesNotMatch(mainRs, /visible && BAR_MODE/);
});

test("main window opens full settings/editor with the bar kept alongside and shown at startup", () => {
  assert.match(mainRs, /floating bar unavailable/);
  assert.match(mainRs, /show_bar_window\(app\.handle\(\)\)/);
  assert.match(mainRs, /"global\.toggle_bar"[\s\S]*bar_window_is_visible\(app\)/);
  assert.match(mainRs, /"global\.toggle_bar"[\s\S]*show_bar_window\(app\)/);
  assert.match(mainRs, /"global\.toggle_bar"[\s\S]*hide_bar_window\(app\)/);
  assert.match(mainRs, /fn desktop_open_settings\(app: tauri::AppHandle, section: String\)[\s\S]*apply_window_mode\(&app, "full"\)\?/);
  assert.match(mainRs, /fn desktop_open_settings\(app: tauri::AppHandle, section: String\)[\s\S]*lekhok-open-settings/);

  assert.match(index, /id="openBar"/);
  assert.match(index, /id="settingsOpenBar"/);
  assert.match(index, />Show floating bar</);
  assert.match(index, /Floating bar stays beside Settings and the editor/);
  assert.match(mainTs, /async function showFloatingBar\(\)/);
  assert.match(mainTs, /invoke\("desktop_set_window_mode", \{ mode: "bar" \}\)/);
  assert.match(mainTs, /"openBar"\)\.addEventListener\("click"[\s\S]*showFloatingBar\(\)/);
  assert.match(mainTs, /"settingsOpenBar"\)\.addEventListener\("click"[\s\S]*showFloatingBar\(\)/);
  assert.doesNotMatch(mainTs, /closeSettings\(\);\s*void showFloatingBar\(\)/);
});

test("floating bar page owns only the compact controls and stays synced without duplication in main", () => {
  assert.doesNotMatch(
    index,
    /id="barLanguage"|id="barKeyboard"|id="barMic"|id="barVoiceStatus"|id="barContext"|id="barPower"|class="bar-actions"|class="bar-foot"/,
  );
  assert.doesNotMatch(
    mainTs,
    /\bbarLanguage\b|\bbarKeyboard\b|\bbarMic\b|\bbarVoiceStatus\b|\bbarContext\b|\bbarPower\b|applyWindowMode|setWindowMode/,
  );
  assert.match(barHtml, /<body data-window="bar">/);
  assert.match(barHtml, /href="styles\.css"/);
  for (const id of [
    "barMic",
    "barLanguage",
    "barKeyboard",
    "barPower",
    "barVoiceStatus",
    "barContext",
  ]) {
    assert.match(barHtml, new RegExp(`id="${id}"`), `bar.html has #${id}`);
  }
  assert.match(barHtml, /src="bar\.js"/);
  assert.match(barHtml, /data-drag-handle/);
});

test("bar controls share language/theme/voice/context/status with the shell", () => {
  for (const token of [
    "desktop_get_settings",
    "desktop_set_bar_language",
    "desktop_set_window_mode",
    "desktop_quit",
    "desktop_start_drag",
    "desktop_voice_start",
    "desktop_voice_stop",
    "keyboard_open",
    "assist_current_context",
    "status",
  ]) {
    assert.match(barTs, new RegExp(`"${token}"`), `bar.ts uses ${token}`);
  }
  for (const event of [
    "lekhok-theme",
    "lekhok-language",
    "lekhok-bengali-layout",
    "lekhok-assist-context",
    "lekhok-voice-state",
    "lekhok-refresh",
    "lekhok-keyboard-physical",
  ]) {
    assert.match(barTs, new RegExp(`"${event}"`), `bar.ts listens to ${event}`);
  }
  assert.match(mainRs, /fn desktop_set_bar_language\(/);
  assert.match(mainRs, /desktop_set_bar_language,/);
  assert.match(mainRs, /app\.emit\("lekhok-theme", settings\.theme\.clone\(\)\)/);
  assert.match(barTs, /export \{\};/);
  assert.doesNotMatch(barTs, /record_keystroke|\/learn|learning::|console\.|fetch\(|XMLHttpRequest|https?:\/\//i);
});
