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

const BASIC_PANELS = [
  "appearance",
  "ghost-appearance",
  "writing-language",
  "dictionary",
  "shortcuts",
  "startup",
  "google-translate",
  "network",
  "apps",
];

test("setup helper markup offers Basic and Advanced with wizard navigation", () => {
  for (const id of [
    "setupProgress",
    "setupShowOnStartup",
    "setupShowOnStartupRow",
    "setupBack",
    "setupNext",
    "setupFinish",
    "setupSkip",
    "setupBasicJumps",
    "settingsGettingStartedGroup",
    "settingsOpenSetupHelper",
  ]) {
    assert.match(index, new RegExp(`id="${id}"`));
  }
  assert.match(index, /data-setup-step="choose"/);
  assert.match(index, /data-setup-step="basic"/);
  assert.match(index, /data-setup-step="ai-choice"/);
  assert.match(index, /input type="radio" name="setupMode" value="basic"/);
  assert.match(index, /input type="radio" name="setupMode" value="advanced"/);
  assert.match(index, /input type="radio" name="setupAiChoice" value="off"/);
  assert.match(index, /input type="radio" name="setupAiChoice" value="local"/);
  assert.match(index, /input type="radio" name="setupAiChoice" value="cloud"/);
  assert.match(index, /Show on start up/);
  assert.match(index, /<span>Setup helper<\/span>/);
  assert.match(index, /Theme, ghost, language\/keyboard, dictionary, shortcuts, startup, Google Translate, network\/proxy and app permissions\./);
  assert.match(index, /App permission changes, shortcut save\/reset and dictionary pack changes apply immediately/);
  for (const key of BASIC_PANELS) {
    assert.match(index, new RegExp(`data-setup-jump="${key}"`));
    assert.match(index, new RegExp(`data-settings-panel="${key}"`));
  }
  assert.match(index, /data-settings-panel="local-ai"/);
  assert.match(index, /data-settings-panel="cloud-ai"/);
});

test("setup helper is the first Settings sidebar entry under Getting started", () => {
  const navStart = index.indexOf('<nav class="settings-nav" id="settingsNav"');
  const navEnd = index.indexOf("</nav>", navStart);
  assert.ok(navStart >= 0 && navEnd > navStart, "Settings nav exists");
  const nav = index.slice(navStart, navEnd);
  const started = nav.indexOf(
    '<p class="settings-nav-group" id="settingsGettingStartedGroup">Getting started</p>',
  );
  const helper = nav.indexOf('id="settingsOpenSetupHelper"');
  const general = nav.indexOf('<p class="settings-nav-group">General</p>');
  const appearance = nav.indexOf('data-settings-target="appearance"');
  assert.ok(started >= 0, "Getting started heading exists");
  assert.ok(helper > started, "Setup helper follows Getting started heading");
  assert.ok(general > helper, "Setup helper appears before General");
  assert.ok(appearance > general, "General items follow General heading");
  assert.match(nav.slice(helper, general), /<span>Setup helper<\/span>/);
  const ai = nav.indexOf('<p class="settings-nav-group">AI</p>');
  assert.doesNotMatch(
    nav.slice(general, ai),
    /id="settingsOpenSetupHelper"/,
    "Setup helper is no longer inside General",
  );
  assert.match(
    main,
    /const settingsGettingStartedGroup = element<HTMLElement>\(\s*"settingsGettingStartedGroup",?\s*\)/,
  );
  const refreshBlock = main.slice(
    main.indexOf("function refreshSetupNav("),
    main.indexOf("function exitSetupUi("),
  );
  assert.match(
    refreshBlock,
    /settingsOpenSetupHelper\.hidden = true;\s*settingsGettingStartedGroup\.hidden = true;/,
  );
  const exitBlock = main.slice(
    main.indexOf("function exitSetupUi("),
    main.indexOf("function showSetupStep("),
  );
  assert.match(
    exitBlock,
    /settingsOpenSetupHelper\.hidden = false;\s*settingsGettingStartedGroup\.hidden = false;/,
  );
});

test("setup helper styles keep the sheet full-width until advanced all-settings", () => {
  assert.match(styles, /\.settings-sheet \[hidden\]\s*\{\s*display:\s*none\s*!important;/);
  assert.match(styles, /\.settings-sheet\.setup-mode:not\(\.setup-all\)\s*\{/);
  assert.match(styles, /\.settings-sheet\.setup-mode:not\(\.setup-all\)\s+\.settings-sidebar\s*\{\s*display:\s*none;/);
  assert.match(styles, /\.setup-option-grid\s*\{/);
  assert.match(styles, /\.setup-option:has\(input:checked\)/);
  assert.match(styles, /\.settings-foot-status\s*\{/);
  assert.match(styles, /\.setup-progress\s*\{/);
  assert.match(styles, /\.setup-basic-jumps\s*\{/);
  assert.match(styles, /\.setup-basic-jumps \.chip\s*\{/);
  assert.match(styles, /\.settings-sheet\.setup-mode \.settings-panel\s*\{\s*scroll-margin-top:/);
});

test("setup helper controller has first-run, navigation, busy guard and finish/skip paths", () => {
  assert.match(main, /setupHelperCompleted: boolean;/);
  assert.match(main, /showSetupOnStartup: boolean;/);
  assert.match(main, /settingsVersion: 4,/);
  assert.match(main, /function setupStepsFor\(/);
  assert.match(main, /steps\.push\("advanced-all"\)/);
  assert.match(main, /function setupNavBusy\(/);
  assert.match(main, /catalogInstalling !== ""/);
  assert.match(main, /localPackInstalling/);
  assert.match(main, /dictionaryDownloading !== ""/);
  assert.match(main, /dictionaryInstalling/);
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
  assert.match(main, /setupBasicJumps\?\.addEventListener\("click"/);
  assert.match(main, /const isLast =\s*setupStep !== "choose" && index === steps\.length - 1/);
  assert.match(main, /"Setup · Choose"/);
  assert.match(main, /settingsOpenSetupHelper\.addEventListener\("click"/);
  assert.match(main, /input\[name="setupMode"\]/);
  assert.match(main, /input\[name="setupAiChoice"\]/);
  assert.match(main, /showSetupOnStartup:\s*setupHelperActive/);
  assert.match(main, /setupHelperCompleted:\s*setupHelperActive/);
});

test("setup helper Basic includes all requested non-AI panels and jump links", () => {
  const listStart = main.indexOf("const BASIC_SETUP_PANEL_KEYS = [");
  assert.ok(listStart >= 0, "Basic panel list exists");
  const listEnd = main.indexOf("] as const;", listStart) + "] as const;".length;
  const basicList = main.slice(listStart, listEnd);
  for (const key of BASIC_PANELS) {
    assert.match(basicList, new RegExp(`"${key}"`));
  }
  assert.doesNotMatch(basicList, /lekhok-ai|local-ai|cloud-ai|learned-data|sync|backup|update|diagnostics|issues/);
  const block = main.slice(
    main.indexOf("function showSetupStep("),
    main.indexOf("async function openSetupHelper("),
  );
  assert.match(block, /BASIC_SETUP_PANEL_KEYS as readonly string\[\]\)\.includes\(key\)/);
  assert.match(block, /key === "local-ai"/);
  assert.match(block, /key === "cloud-ai"/);
  assert.match(block, /activateSettingsPanel\(activeSettingsPanel\)/);
  assert.match(main, /Theme, ghost, keyboard, dictionary, shortcuts, startup, Google Translate, network and app permissions\./);
  assert.match(main, /panel\.scrollIntoView\(/);
  assert.match(main, /\[data-setup-jump\]/);
});

test("setup helper loads all Basic panel data and reuses AI panels without auto AI actions", () => {
  const openBlock = main.slice(
    main.indexOf("async function openSetupHelper("),
    main.indexOf("async function setupGoNext("),
  );
  assert.match(openBlock, /loadAiConfig\(\)/);
  assert.match(openBlock, /loadLocalPacks\(false\)/);
  assert.match(openBlock, /loadCatalog\(false\)/);
  assert.match(openBlock, /loadShortcutCatalog\(\)/);
  assert.match(openBlock, /loadDictionaryStatus\(\)/);
  assert.match(openBlock, /loadDictionaryCatalog\(\)/);
  assert.match(openBlock, /loadSharedDictionaryStatus\(\)/);
  assert.match(openBlock, /loadSharedSuggestions\(\)/);
  assert.match(openBlock, /loadDisabledApps\(\)/);
  assert.doesNotMatch(
    openBlock,
    /ai_run|ai_list_models|model_catalog_install|local_model_install|saveAiConfig|testAi|installCatalogModel|installLocalPack|dictionary_download_install|dictionary_install|shared_dictionary_sync/,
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
  assert.match(finishBlock, /await saveDesktopSettings\(false, true\)/);
  assert.doesNotMatch(finishBlock, /ai_run|ai_list_models|testAi/);
});

test("setup Basic panel actions preserve helper state and guard dictionary work", () => {
  assert.match(main, /function collectDesktopSettings\(commitSetup = false\): DesktopSettings/);
  assert.match(main, /setupHelperActive && commitSetup/);
  assert.match(main, /async function saveDesktopSettings\(\s*announce = false,\s*commitSetup = false,\s*\)/);
  const saveBlock = main.slice(
    main.indexOf("async function saveDesktopSettings("),
    main.indexOf("interface StartupStatusView"),
  );
  assert.match(saveBlock, /const stagedShowOnStartup = setupHelperActive/);
  assert.match(saveBlock, /if \(setupHelperActive && !commitSetup\)/);
  assert.match(saveBlock, /setupShowOnStartup\.checked = stagedShowOnStartup;/);
  // Dictionary downloads/imports disable wizard navigation until they finish.
  assert.match(main, /dictionaryDownloading = id;[\s\S]{0,100}refreshSetupNav\(\);/);
  assert.match(main, /dictionaryInstalling = true;\s*refreshSetupNav\(\);/);
  assert.match(main, /finally \{\s*dictionaryInstalling = false;\s*refreshSetupNav\(\);\s*\}/);
  // Installing a dictionary auto-enables meanings/typos in backend settings;
  // update the staged checkboxes without re-rendering the whole setup form.
  assert.match(main, /if \(setupHelperActive\) \{\s*dictionaryMeanings\.checked = true;\s*dictionaryTypos\.checked = true;/);
  assert.match(main, /if \(!setupHelperActive\) \{\s*await loadDesktopSettings\(\);\s*\}\s*await loadSharedSuggestions\(\);/);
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
