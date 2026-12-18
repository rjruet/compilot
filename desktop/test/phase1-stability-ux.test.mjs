import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const assist = readFileSync(new URL("../src-tauri/src/assist.rs", import.meta.url), "utf8");
const rustMain = readFileSync(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
const meaningPopup = readFileSync(
  new URL("../web/meaning-popup.html", import.meta.url),
  "utf8",
);
const caretMenu = readFileSync(new URL("../web/caret-menu.html", import.meta.url), "utf8");
const contrast = readFileSync(new URL("../../scripts/contrast-audit.mjs", import.meta.url), "utf8");

test("icon and ghost reading tolerates transient UIA misses without blinking", () => {
  assert.match(assist, /const SURFACE_GRACE: Duration = Duration::from_millis\(900\)/);
  assert.match(assist, /const GHOST_SURFACE_GRACE: Duration = Duration::from_millis\(700\)/);
  assert.match(assist, /transient-uia-miss/);
  assert.match(assist, /read_caret_surface\(false\)/);
  assert.match(assist, /ElementFromHandle/);
  assert.match(assist, /icon_hidden_reason/);
  assert.match(assist, /icon_transitions/);
  assert.match(assist, /previous\.anchor\.x - placement\.anchor\.x\)\.abs\(\) > 2/);
});

test("per-app diagnostics include icon visibility and reason without content", () => {
  assert.match(assist, /floating_ai_enabled: bool/);
  assert.match(assist, /icon_visible: bool/);
  assert.match(assist, /icon_hidden_reason: String/);
  assert.match(assist, /uia_available: bool/);
  assert.match(main, /iconHiddenReason: string/);
  assert.match(main, /iconTransitions: number/);
  assert.match(main, /uiaAvailable: boolean/);
});

test("external meaning lookup reads the focused selection on explicit shortcut", () => {
  assert.match(assist, /pub\(crate\) struct MeaningSurface/);
  assert.match(assist, /pub\(crate\) fn read_meaning_surface/);
  assert.match(rustMain, /fn trigger_external_meaning/);
  assert.match(rustMain, /fn compute_definition/);
  assert.match(rustMain, /dictionary_ai_explain/);
  assert.match(rustMain, /WS_EX_NOACTIVATE/);
  assert.match(rustMain, /meaning-popup/);
  assert.match(meaningPopup, /বাংলা অর্থ/);
  assert.match(meaningPopup, /English gloss/);
  assert.match(meaningPopup, /dictionary_ai_explain/);
  assert.match(meaningPopup, /meaning_popup_close/);
  assert.match(main, /meaning-section-label/);
  assert.match(main, /dictionary_ai_explain/);
  assert.match(index, /id="meaningAiExplain"/);
  const cap = readFileSync(new URL("../src-tauri/capabilities/default.json", import.meta.url), "utf8");
  assert.match(cap, /"meaning-popup"/);
});

test("typo corrections share one pipeline for editor and external apps", () => {
  assert.match(rustMain, /pub\(crate\) fn collect_inline_corrections_with/);
  assert.match(rustMain, /pub\(crate\) fn collect_inline_corrections/);
  assert.match(assist, /dictionary_typo_offer/);
  assert.match(assist, /crate::collect_inline_corrections/);
  assert.match(rustMain, /settings\.dictionary_typos = true/);
  assert.match(rustMain, /settings\.dictionary_meanings = true/);
});

test("autostart registration quotes the exe path and exposes repair status", () => {
  assert.match(rustMain, /fn startup_command_line/);
  assert.match(rustMain, /format!\("\\"\{\}\\" --minimized"/);
  assert.match(rustMain, /fn read_startup_status/);
  assert.match(rustMain, /fn apply_startup/);
  assert.match(rustMain, /STARTUP_APPROVED_KEY/);
  assert.match(rustMain, /desktop_startup_status/);
  assert.match(rustMain, /desktop_repair_startup/);
  assert.match(main, /renderStartupStatus/);
  assert.match(main, /desktop_repair_startup/);
  assert.match(index, /id="startupStatus"/);
  assert.match(index, /id="startupRepair"/);
});

test("tray menu keeps existing actions and adds settings, details and pause/resume", () => {
  for (const label of [
    "Show Lekhok",
    "Floating bar",
    "Settings",
    "Show details",
    "Pause / Resume suggestions",
    "Quit Lekhok",
  ]) {
    assert.ok(rustMain.includes(label), `tray includes ${label}`);
  }
  assert.match(rustMain, /lekhok-open-settings/);
  assert.match(rustMain, /engine\.is_paused\(\)/);
});

test("new appearance themes are additive and keep existing theme tokens", () => {
  for (const theme of ["dark", "light", "colorful", "midnight", "emerald", "sunrise"]) {
    if (theme === "dark") assert.match(styles, /^:root \{/m);
    else assert.match(styles, new RegExp(`\\[data-theme="${theme}"\\]`));
    assert.match(caretMenu, new RegExp(`:root\\[data-theme="${theme}"\\]`));
  }
  assert.match(index, /value="midnight"/);
  assert.match(index, /value="emerald"/);
  assert.match(index, /value="sunrise"/);
  assert.match(main, /type Theme = "dark" \| "light" \| "colorful" \| "midnight" \| "emerald" \| "sunrise"/);
  assert.match(rustMain, /"midnight" => "midnight"/);
  assert.match(rustMain, /"emerald" => "emerald"/);
  assert.match(rustMain, /"sunrise" => "sunrise"/);
  assert.match(contrast, /midnight: block/);
  assert.match(contrast, /emerald: block/);
  assert.match(contrast, /sunrise: block/);
});

test("ghost color dropdown shows color circles with names and stays accessible", () => {
  assert.match(index, /id="assistGhostColor"/);
  assert.match(index, /role="combobox"/);
  assert.match(index, /role="listbox"/);
  for (const color of ["auto", "slate", "blue", "teal", "green", "amber", "violet", "rose"]) {
    assert.match(index, new RegExp(`data-value="${color}"`));
    assert.match(index, new RegExp(`data-color="${color}"`));
    assert.match(styles, new RegExp(`\\.color-dot\\[data-color="${color}"\\]`));
  }
  assert.match(main, /renderGhostColorPicker/);
  assert.match(main, /closeGhostColorMenu/);
  assert.match(main, /ArrowDown/);
  assert.match(main, /Escape/);
});
