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

test("setup helper markup offers Basic and Advanced with wizard navigation", () => {
  for (const id of [
    "setupProgress",
    "setupShowOnStartup",
    "setupShowOnStartupRow",
    "setupBack",
    "setupNext",
    "setupFinish",
    "setupSkip",
    "settingsOpenSetupHelper",
  ]) {
    assert.match(index, new RegExp(`id="${id}"`));
  }
  assert.match(index, /data-setup-step="choose"/);
  assert.match(index, /data-setup-step="ai-choice"/);
  assert.match(index, /input type="radio" name="setupMode" value="basic"/);
  assert.match(index, /input type="radio" name="setupMode" value="advanced"/);
  assert.match(index, /input type="radio" name="setupAiChoice" value="off"/);
  assert.match(index, /input type="radio" name="setupAiChoice" value="local"/);
  assert.match(index, /input type="radio" name="setupAiChoice" value="cloud"/);
  assert.match(index, /Show on start up/);
  assert.match(index, /<span>Setup helper<\/span>/);
  // Basic and Advanced reuse the real Settings panels instead of duplicating forms.
  assert.match(index, /data-settings-panel="appearance"/);
  assert.match(index, /data-settings-panel="writing-language"/);
  assert.match(index, /data-settings-panel="startup"/);
  assert.match(index, /data-settings-panel="local-ai"/);
  assert.match(index, /data-settings-panel="cloud-ai"/);
});

test("setup helper styles keep the sheet full-width until advanced all-settings", () => {
  assert.match(styles, /\.settings-sheet \[hidden\]\s*\{\s*display:\s*none\s*!important;/);
  assert.match(styles, /\.settings-sheet\.setup-mode:not\(\.setup-all\)\s*\{/);
  assert.match(styles, /\.settings-sheet\.setup-mode:not\(\.setup-all\)\s+\.settings-sidebar\s*\{\s*display:\s*none;/);
  assert.match(styles, /\.setup-option-grid\s*\{/);
  assert.match(styles, /\.setup-option:has\(input:checked\)/);
  assert.match(styles, /\.settings-foot-status\s*\{/);
  assert.match(styles, /\.setup-progress\s*\{/);
});

test("setup helper controller has first-run, navigation, busy guard and finish/skip paths", () => {
  assert.match(main, /setupHelperCompleted: boolean;/);
  assert.match(main, /showSetupOnStartup: boolean;/);
  assert.match(main, /settingsVersion: 4,/);
  assert.match(main, /function setupStepsFor\(/);
  assert.match(main, /steps\.push\("advanced-all"\)/);
  assert.match(main, /function setupNavBusy\(/);
  assert.match(main, /catalogInstalling !== "" \|\| localPackInstalling/);
  assert.match(main, /function refreshSetupNav\(/);
  assert.match(main, /function showSetupStep\(/);
  assert.match(main, /async function openSetupHelper\(/);
  assert.match(main, /async function setupGoNext\(/);
  assert.match(main, /function setupGoBack\(/);
  assert.match(main, /async function finishSetupHelper\(/);
  assert.match(main, /async function skipSetupHelper\(/);
  assert.match(
    main,
    /if \(\s*!desktopSettings\.setupHelperCompleted \|\|\s*desktopSettings\.showSetupOnStartup\s*\)/,
  );
  assert.match(main, /desktop_set_setup_helper_state/);
  assert.match(main, /setupBack\.addEventListener\("click"/);
  assert.match(main, /setupNext\.addEventListener\("click"/);
  assert.match(main, /setupFinish\.addEventListener\("click"/);
  assert.match(main, /setupSkip\.addEventListener\("click"/);
  assert.match(main, /const isLast =\s*setupStep !== "choose" && index === steps\.length - 1/);
  assert.match(main, /"Setup · Choose"/);
  assert.match(main, /settingsOpenSetupHelper\.addEventListener\("click"/);
  assert.match(main, /input\[name="setupMode"\]/);
  assert.match(main, /input\[name="setupAiChoice"\]/);
  assert.match(main, /showSetupOnStartup:\s*setupHelperActive/);
  assert.match(main, /setupHelperCompleted:\s*setupHelperActive/);
});

test("setup helper reuses existing Basic, Local and Cloud panels without auto AI actions", () => {
  const block = main.slice(
    main.indexOf("function showSetupStep("),
    main.indexOf("async function openSetupHelper("),
  );
  assert.match(block, /key === "appearance"/);
  assert.match(block, /key === "writing-language"/);
  assert.match(block, /key === "startup"/);
  assert.match(block, /key === "local-ai"/);
  assert.match(block, /key === "cloud-ai"/);
  assert.match(block, /activateSettingsPanel\(activeSettingsPanel\)/);
  const openBlock = main.slice(
    main.indexOf("async function openSetupHelper("),
    main.indexOf("async function setupGoNext("),
  );
  assert.match(openBlock, /loadAiConfig\(\)/);
  assert.match(openBlock, /loadLocalPacks\(false\)/);
  assert.match(openBlock, /loadCatalog\(false\)/);
  assert.doesNotMatch(
    openBlock,
    /ai_run|ai_list_models|model_catalog_install|local_model_install|saveAiConfig|testAi|installCatalogModel|installLocalPack/,
  );
  const nextBlock = main.slice(
    main.indexOf("async function setupGoNext("),
    main.indexOf("function setupGoBack("),
  );
  assert.match(nextBlock, /await saveAiConfig\(false\)/);
  assert.match(nextBlock, /showSetupStep\(next\)/);
  const finishBlock = main.slice(
    main.indexOf("async function finishSetupHelper("),
    main.indexOf("async function skipSetupHelper("),
  );
  assert.match(finishBlock, /setupHelperMode === "advanced" && setupStep === "advanced-all"/);
  assert.match(finishBlock, /await saveAiConfig\(false\)/);
  assert.doesNotMatch(finishBlock, /ai_run|ai_list_models|testAi/);
  assert.match(main, /localPackInstalling = true;/);
  assert.match(main, /localPackInstalling = false;/);
});

test("backend tracks setup helper state, migration and window reveal", () => {
  assert.match(rustMain, /const DESKTOP_SETTINGS_VERSION: u32 = 4;/);
  assert.match(rustMain, /setup_helper_completed: bool/);
  assert.match(rustMain, /show_setup_on_startup: bool/);
  assert.match(rustMain, /fn setup_helper_due\(/);
  assert.match(rustMain, /!settings\.setup_helper_completed \|\| settings\.show_setup_on_startup/);
  assert.match(rustMain, /had_setup_helper_state/);
  assert.match(rustMain, /settings\.setup_helper_completed = true;/);
  assert.match(rustMain, /fn desktop_set_setup_helper_state\(/);
  assert.match(rustMain, /desktop_set_setup_helper_state,/);
  assert.match(rustMain, /!updated_launch\s*&&\s*!setup_helper_due\(&settings\)/);
  // Machine-local helper state must not leak into portable backups.
  const snapshotStart = rustMain.indexOf("fn backup_settings_snapshot(");
  const snapshotEnd = rustMain.indexOf("fn merge_backup_settings(", snapshotStart);
  const snapshot = rustMain.slice(snapshotStart, snapshotEnd);
  assert.doesNotMatch(snapshot, /setupHelperCompleted|showSetupOnStartup/);
});
