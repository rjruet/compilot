import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const barHtml = readFileSync(new URL("../web/bar.html", import.meta.url), "utf8");
const mainTs = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const barTs = readFileSync(new URL("../src/bar.ts", import.meta.url), "utf8");
const assistRs = readFileSync(
  new URL("../src-tauri/src/assist.rs", import.meta.url),
  "utf8",
);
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
  assert.match(mainRs, /BAR_COLLAPSED_WIDTH: f64 = 200\.0/);
  assert.match(mainRs, /BAR_COLLAPSED_HEIGHT: f64 = 40\.0/);
  assert.match(mainRs, /BAR_EXPANDED_WIDTH: f64 = 560\.0/);
  assert.match(mainRs, /BAR_EXPANDED_HEIGHT: f64 = 56\.0/);
  assert.match(mainRs, /fn bar_target_rect\(/);
  assert.match(mainRs, /fn resize_bar_window\(/);
  assert.match(mainRs, /fn desktop_set_bar_expanded\(/);
  assert.match(mainRs, /desktop_set_bar_expanded,/);
  assert.match(mainRs, /\.transparent\(true\)/);
  assert.match(mainRs, /app\.emit\("lekhok-bar-shown"/);

  const ensure = mainRs.slice(
    mainRs.indexOf("fn ensure_bar_window("),
    mainRs.indexOf("/// Show the separate floating bar"),
  );
  assert.match(ensure, /\.decorations\(false\)\s*\.shadow\(false\)\s*\.transparent\(true\)/);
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
    /id="barLanguage"|id="barKeyboard"|id="barMic"|id="barVoiceStatus"|id="barContext"|id="barSettings"|id="barPower"|class="bar-actions"|class="bar-foot"/,
  );
  assert.doesNotMatch(
    mainTs,
    /\bbarLanguage\b|\bbarKeyboard\b|\bbarMic\b|\bbarVoiceStatus\b|\bbarContext\b|\bbarSettings\b|\bbarPower\b|applyWindowMode|setWindowMode/,
  );
  assert.match(barHtml, /<body data-window="bar">/);
  assert.match(barHtml, /href="styles\.css"/);
  for (const id of [
    "barCard",
    "barCollapsed",
    "barLayoutName",
    "barDragHandle",
    "barBackdrop",
    "barMic",
    "barLanguage",
    "barCaretMenu",
    "barSettings",
    "barPower",
    "barVoiceStatus",
    "barContext",
  ]) {
    assert.match(barHtml, new RegExp(`id="${id}"`), `bar.html has #${id}`);
  }
  assert.match(barHtml, /class="bar-icon bar-drag"[\s\S]*?id="barDragHandle"/);
  assert.match(barHtml, /title="Drag floating bar"/);
  assert.match(barHtml, /aria-expanded="false"/);
  assert.match(barHtml, /title="Toggle caret action panel"/);
  assert.match(barHtml, /id="barSettings"[^>]*title="Open Settings"[^>]*aria-label="Open Settings"/);
  assert.match(barHtml, /aria-pressed="false"/);
  assert.match(barHtml, /src="bar\.js"/);
  assert.match(barHtml, /data-drag-handle/);
});

test("bar controls share language/theme/voice/context/status with the shell", () => {
  for (const token of [
    "desktop_get_settings",
    "desktop_set_bar_language",
    "desktop_set_bar_expanded",
    "desktop_toggle_caret_menu",
    "desktop_caret_menu_visible",
    "desktop_open_settings",
    "desktop_set_window_mode",
    "desktop_quit",
    "desktop_start_drag",
    "desktop_voice_start",
    "desktop_voice_stop",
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
    "lekhok-bar-shown",
    "lekhok-caret-menu-visibility",
  ]) {
    assert.match(barTs, new RegExp(`"${event}"`), `bar.ts listens to ${event}`);
  }
  assert.match(mainRs, /fn desktop_set_bar_language\(/);
  assert.match(mainRs, /desktop_set_bar_language,/);
  assert.match(mainRs, /fn desktop_toggle_caret_menu\(/);
  assert.match(mainRs, /desktop_toggle_caret_menu,/);
  assert.match(mainRs, /fn desktop_caret_menu_visible\(/);
  assert.match(mainRs, /desktop_caret_menu_visible,/);
  assert.match(assistRs, /pub fn caret_menu_visible\(\) -> bool/);
  assert.match(assistRs, /app\.emit\("lekhok-caret-menu-visibility"/);
  assert.match(mainRs, /app\.emit\("lekhok-theme", settings\.theme\.clone\(\)\)/);
  assert.match(barTs, /export \{\};/);
  assert.doesNotMatch(barTs, /record_keystroke|\/learn|learning::|console\.|fetch\(|XMLHttpRequest|https?:\/\//i);
});

test("floating bar starts collapsed, expands on hover/focus and collapses on leave", () => {
  assert.match(barTs, /BAR_EXPAND_DELAY = 100/);
  assert.match(barTs, /BAR_COLLAPSE_DELAY = 220/);
  assert.match(barTs, /let userInteracted = false;/);
  assert.match(barTs, /if \(!userInteracted\)/);
  assert.match(barTs, /function applyBarExpanded\(/);
  assert.match(barTs, /function scheduleExpand\(/);
  assert.match(barTs, /function scheduleCollapse\(/);
  assert.match(barTs, /function syncLayoutLabel\(/);
  assert.match(barTs, /barLayoutName\.textContent = label/);
  assert.match(barTs, /barCard\.addEventListener\("pointerenter", pointerEntered\)/);
  assert.match(barTs, /barCard\.addEventListener\("pointerleave", pointerLeft\)/);
  assert.match(barTs, /document\.documentElement\.addEventListener\("pointerenter", pointerEntered\)/);
  assert.match(barTs, /document\.documentElement\.addEventListener\("pointerleave", pointerLeft\)/);
  assert.match(barTs, /barCard\.addEventListener\("pointerdown"/);
  assert.match(barTs, /barCard\.addEventListener\("focusin"/);
  assert.match(barTs, /barCard\.addEventListener\("focusout"/);
  assert.match(barTs, /document\.body\.classList\.toggle\("bar-expanded", expanded\)/);
  assert.match(barTs, /barCard\.setAttribute\("aria-expanded", expanded \? "true" : "false"\)/);
  assert.match(barTs, /call\("desktop_set_bar_expanded", \{ expanded \}\)/);
  assert.match(barTs, /event\.key === "Escape"/);
  assert.match(barTs, /pointerInside = barCard\.matches\(":hover"\)/);
  assert.match(barTs, /"lekhok-bar-shown"[\s\S]*applyBarExpanded\(false, false\)/);
  assert.match(barTs, /selectOpen[\s\S]*barLanguage\.addEventListener\("blur"/);
});

test("floating bar caret button toggles the caret action panel with pressed state", () => {
  assert.match(barTs, /barCaretMenu\.addEventListener\("click"/);
  assert.match(barTs, /call<boolean>\("desktop_toggle_caret_menu"\)/);
  assert.match(barTs, /function updateCaretMenuState\(visible: boolean\)/);
  assert.match(barTs, /barCaretMenu\.setAttribute\("aria-pressed", visible \? "true" : "false"\)/);
  assert.match(barTs, /Close caret action panel/);
  assert.match(barTs, /Toggle caret action panel/);
  assert.match(barTs, /"lekhok-caret-menu-visibility"/);
  assert.match(barTs, /call<boolean>\("desktop_caret_menu_visible"\)/);
  assert.match(barHtml, /id="barCaretMenu"[^>]*title="Toggle caret action panel"[^>]*aria-label="Toggle caret action panel"[^>]*aria-pressed="false"/);
});

test("floating bar settings button opens Settings directly from the expanded toolbar", () => {
  assert.match(
    barTs,
    /barSettings\.addEventListener\("click",\s*\(\)\s*=>\s*\{[\s\S]*?call\("desktop_open_settings",\s*\{\s*section:\s*"appearance"\s*\}\)/,
  );
  assert.match(barHtml, /class="bar-icon bar-settings"[\s\S]*?id="barSettings"/);
  assert.match(mainRs, /fn desktop_open_settings\(app: tauri::AppHandle, section: String\)[\s\S]*?apply_window_mode\(&app, "full"\)\?[\s\S]*?lekhok-open-settings/);
  assert.match(mainRs, /desktop_open_settings,/);
});

test("floating bar animates collapse/expand smoothly and drags from the left button", () => {
  const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
  assert.match(mainRs, /fn bar_target_rect\(/);
  assert.match(mainRs, /let mut x = old_x;/);
  assert.match(
    mainRs,
    /fn desktop_start_drag[\s\S]*?resize_bar_window\(&window, true\)[\s\S]*?start_dragging/,
  );
  assert.match(mainRs, /async fn desktop_set_bar_expanded\(/);
  assert.match(mainRs, /resize_bar_window\(&window, expanded\)\?/);
  assert.doesNotMatch(mainRs, /BAR_ANIMATION_MS|animate_bar_window|bar_interpolate_rect|DwmFlush/);
  assert.match(
    styles,
    /body\[data-window="bar"\] \{[\s\S]*?--bar-anim-duration:\s*460ms;[\s\S]*?--bar-anim-ease:\s*cubic-bezier\(0\.22, 1, 0\.36, 1\);/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\] \.editor-card\s*\{[^}]*left:\s*4px;[^}]*bottom:\s*4px;[^}]*width:\s*192px;[^}]*height:\s*32px;[^}]*transition:[\s\S]*?width var\(--bar-anim-duration\) var\(--bar-anim-ease\),[\s\S]*?height var\(--bar-anim-duration\) var\(--bar-anim-ease\)/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\] \.bar-backdrop\s*\{[^}]*left:\s*0;[^}]*bottom:\s*0;[^}]*width:\s*200px;[^}]*height:\s*40px;[^}]*border-radius:\s*22px;/,
  );
  assert.doesNotMatch(styles, /translateX\(-50%\)/);
  assert.match(
    styles,
    /body\[data-window="bar"\] \.bar-collapsed\s*\{[^}]*justify-self:\s*start;[^}]*width:\s*190px;/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\] \.bar-actions\s*\{[^}]*justify-self:\s*start;[^}]*width:\s*550px;/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\]\.bar-expanded \.editor-card\s*\{\s*width:\s*552px;\s*height:\s*48px;/,
  );
  assert.match(styles, /body\[data-window="bar"\] \.bar-actions\s*\{[^}]*width:\s*550px;[^}]*opacity:\s*0;[^}]*transition:[\s\S]*?opacity var\(--bar-anim-duration\) var\(--bar-anim-ease\)/);
  assert.match(styles, /body\[data-window="bar"\] \.bar-collapsed\s*\{[^}]*opacity:\s*1;[^}]*transition:[\s\S]*?opacity var\(--bar-anim-duration\) var\(--bar-anim-ease\)/);
  assert.doesNotMatch(styles, /body\[data-window="bar"\] \.editor-card:hover\s*\{/);
  assert.doesNotMatch(styles, /0 10px 26px rgba\(4, 8, 24, 0\.28\)/);
  assert.match(styles, /\.bar-icon\.bar-drag\s*\{[^}]*cursor:\s*grab/);
  assert.match(barTs, /BAR_CARD_ANIMATION_MS = 480/);
  assert.match(barTs, /let barNativeExpanded = false;/);
  assert.match(barTs, /let nativeCollapseTimer = 0;/);
  assert.match(barTs, /function finishNativeCollapse\(\)/);
  assert.match(barTs, /barCard\.addEventListener\("transitionend"/);
  assert.match(barTs, /\(event as TransitionEvent\)\.propertyName === "width"/);
  assert.match(barTs, /prefers-reduced-motion: reduce/);
  assert.match(barTs, /nativeCollapseTimer = window\.setTimeout\(/);
  assert.match(barTs, /document\.body\.classList\.add\("bar-resetting"\)/);
  assert.match(styles, /body\[data-window="bar"\]\.bar-resetting \.editor-card[\s\S]*?transition:\s*none;/);
  assert.match(barHtml, /<div class="bar-backdrop" id="barBackdrop" aria-hidden="true"><\/div>/);
  assert.match(
    styles,
    /html:has\(body\[data-window="bar"\]\)\s*\{\s*background:\s*transparent;\s*\}/,
  );
  assert.match(
    styles,
    /html, body\s*\{\s*margin:\s*0;\s*min-height:\s*100%;\s*background:\s*var\(--bg\);/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\] \.bar-backdrop\s*\{[^}]*width:\s*200px;[^}]*height:\s*40px;[^}]*background:\s*var\(--bg\);[^}]*transition:[\s\S]*?width var\(--bar-anim-duration\) var\(--bar-anim-ease\),[\s\S]*?height var\(--bar-anim-duration\) var\(--bar-anim-ease\)/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\]\.bar-expanded \.bar-backdrop\s*\{\s*width:\s*560px;\s*height:\s*56px;/,
  );
  assert.match(styles, /body\[data-window="bar"\] \.editor-card\s*\{[^}]*z-index:\s*1;/);
  assert.match(styles, /body\[data-window="bar"\] \.bar-backdrop\s*\{[^}]*z-index:\s*0;/);
  assert.match(
    styles,
    /body\[data-window="bar"\]\.bar-resetting \.editor-card,\s*body\[data-window="bar"\]\.bar-resetting \.bar-backdrop,/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\] \.editor-card,\s*body\[data-window="bar"\] \.bar-backdrop,\s*body\[data-window="bar"\] \.bar-collapsed/,
  );
  assert.match(barTs, /if \(!barNativeExpanded\) \{\s*barNativeExpanded = true;\s*invokeBarExpanded\(true\);/);
  assert.match(barTs, /const barDragHandle = byId<HTMLButtonElement>\("barDragHandle"\)/);
  assert.match(barTs, /target\.closest\("#barDragHandle"\)/);
  assert.match(barTs, /pointerdown[\s\S]*?draggingBar = true[\s\S]*?desktop_start_drag/);
  assert.match(barTs, /barDragHandle\.addEventListener\("keydown"/);
});
