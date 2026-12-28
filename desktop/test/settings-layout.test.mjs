import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");

const NAV_ORDER = [
  ["appearance", "Appearance"],
  ["ghost-appearance", "Ghost appearance"],
  ["writing-language", "Writing language"],
  ["dictionary", "Offline Dictionary"],
  ["learned-data", "Learned Data"],
  ["shortcuts", "Keyboard shortcuts"],
  ["startup", "Startup &amp; window"],
  ["lekhok-ai", "Lekhok AI settings"],
  ["local-ai", "Local AI Model"],
  ["cloud-ai", "Cloud AI Model and BYOK"],
  ["network", "Network &amp; Proxy"],
  ["apps", "Apps accession permission"],
  ["sync", "Sync"],
  ["backup", "Backup"],
  ["update", "Update"],
  ["diagnostics", "Ghost activity &amp; diagnostics"],
  ["issues", "Issues"],
  ["about", "About"],
  ["help", "Help"],
];

function panelHtml(key) {
  const marker = `data-settings-panel="${key}"`;
  const start = index.indexOf(marker);
  assert.ok(start >= 0, `panel ${key} exists`);
  const next = index.indexOf('data-settings-panel="', start + marker.length);
  return index.slice(start, next < 0 ? index.length : next);
}

test("settings has a left sidebar with search and all menu items in order", () => {
  assert.match(index, /class="sheet-backdrop" id="settingsSheet"/);
  assert.match(index, /class="settings-sidebar"/);
  assert.match(index, /id="settingsSearch"[^>]*type="search"|id="settingsSearch"[\s\S]{0,80}placeholder="Search settings…"/);
  assert.match(index, /id="settingsSearchClear"/);
  assert.match(index, /id="settingsSearchResults"/);
  assert.match(index, /id="settingsNav"/);
  let previous = -1;
  for (const [key, label] of NAV_ORDER) {
    const marker = `data-settings-target="${key}"`;
    const position = index.indexOf(marker);
    assert.ok(position > previous, `${key} appears in order`);
    previous = position;
    assert.match(index, new RegExp(`data-settings-target="${key}"[\\s\\S]*?<span>${label.replace(/[.*+?^${}()|[\\]\\\\]/g, "\\$&")}</span>`));
  }
});

test("every sidebar item has a matching settings panel", () => {
  for (const [key] of NAV_ORDER) {
    assert.match(index, new RegExp(`data-settings-panel="${key}"`));
  }
  assert.match(index, /id="settingsPanelTitle"/);
  assert.match(index, /id="settingsPanelDescription"/);
  assert.match(index, /id="settingsBody"/);
  assert.match(index, /id="settingsClose"/);
  assert.match(index, /id="settingsSave"/);
  assert.match(index, /id="settingsCancel"/);
});

test("existing controls stay in their mapped panels and ids remain unique", () => {
  const expectations = {
    appearance: ["name=\"theme\"", "value=\"midnight\"", "value=\"emerald\"", "value=\"sunrise\""],
    "ghost-appearance": [
      "assistOpacity",
      "assistGhostColor",
      "assistGhostColorButton",
      "assistGhostColorList",
      "assistGhostColorDot",
      "assistGhostColorLabel",
      "assistBold",
    ],
    "writing-language": ["phoneticTyping", "bengaliInput"],
    dictionary: [
      "dictionarySection",
      "dictionaryStatus",
      "dictionaryLicense",
      "dictionaryInstall",
      "dictionaryReverify",
      "dictionaryRemove",
      "dictionaryRefresh",
      "dictionaryMeanings",
      "dictionaryTypos",
      "dictionaryCatalogList",
      "dictionaryDownloadProgress",
      "dictionaryDownloadBar",
      "dictionaryDownloadText",
      "dictionaryCatalogStatus",
    ],
    shortcuts: [
      "languageShortcut",
      "layoutShortcut",
      "meaningShortcut",
      "meaningShortcutReset",
      "meaningShortcutHint",
      "forceKey",
      "acceptKey",
      "wordKey",
      "dismissKey",
      "cycleKey",
      "shortcutLiveState",
    ],
    "learned-data": [
      "learnedDataSection",
      "learnedDataSummary",
      "learnedDataProfilePath",
      "learnedDataSearch",
      "learnedDataRefresh",
      "learnedDataTabs",
      "learnedTabWords",
      "learnedTabPhrases",
      "learnedTabCorrections",
      "learnedDataList",
      "learnedDataSelectAll",
      "learnedDataRemoveSelected",
      "learnedDataStatus",
      "learnedDataClearWords",
      "learnedDataClearPhrases",
      "learnedDataClearCorrections",
      "learnedDataClearAll",
    ],
    startup: ["startWithWindows", "startMinimized", "settingsOpenBar", "startupStatus", "startupRepair"],
    "lekhok-ai": ["aiEnabled", "assistAi", "assistParallelProofread", "assistAiSource", "assistAiSourceHint", "assistDelay", "assistLength"],
    "local-ai": ["localModelSection", "localPackInstall", "localPackRefresh", "localModelList", "gpuOffload"],
    "cloud-ai": ["aiSettingsSection", "aiPreset", "aiBaseUrl", "aiModel", "aiKey", "aiSave", "aiTest", "aiRemoveKey"],
    network: ["networkSection", "useProxy", "proxyHost", "proxyPort", "proxyTest", "networkAiTest"],
    apps: ["assistSection", "assistEnabled", "assistIncognito", "assistLearning", "assistWindowContext", "floatingAiEnabled", "appsSection", "suggestAllApps", "appsList"],
    sync: [
      "backupDriveSection",
      "backupDriveStatus",
      "syncNow",
      "googleApiDisclosure",
      "syncConfirmSection",
      "syncConfirmDetails",
      "syncFolderConsent",
      "syncConfirmButton",
      "syncCheckFolder",
      "backupSyncStatus",
      "syncAdvanced",
      "backupProfileStatus",
      "backupPassphrase",
      "backupKeepPassphrase",
      "backupPassphraseStatus",
      "backupLock",
      "driveAutoSync",
      "driveSyncInterval",
      "driveRememberPassphrase",
      "driveDisconnect",
      "syncFolderIdentity",
    ],
    backup: [
      "backupSection",
      "backupExport",
      "backupRestoreSection",
      "backupImport",
      "backupStorageWarning",
      "manualEncryption",
      "manualPassphrase",
      "manualKeepPassphrase",
      "manualPassphraseStatus",
      "backupManualStatus",
    ],
    update: ["updatesSection", "updateNow", "updateAuto", "updateStatus"],
    diagnostics: ["ghostStatsSection", "ghostShown", "assistDiagnosticsRefresh", "assistDiagnostics"],
    issues: [
      "issuesSection",
      "githubConnectionSection",
      "githubTokenStatus",
      "githubTokenInput",
      "githubTokenSave",
      "githubTokenTest",
      "githubTokenRemove",
      "githubConnectionMessage",
      "issuesList",
      "issuesStatus",
      "issuesRefresh",
      "issuesClear",
      "githubIssuesSection",
      "githubIssuesList",
      "githubIssuesStatus",
      "githubIssuesRefresh",
    ],
    about: ["aboutVersion", "aboutProfilePath", "aboutDeveloperCard", "openDeveloperWebsite", "openDeveloperGithub", "openDeveloperLinkedin"],
    help: ["helpSection"],
  };
  for (const [key, ids] of Object.entries(expectations)) {
    const html = panelHtml(key);
    for (const id of ids) {
      const needle = id.includes("=") ? id : `id="${id}"`;
      assert.ok(html.includes(needle), `${key} contains ${needle}`);
    }
  }
  const ids = [...index.matchAll(/id="([^"]+)"/g)].map((match) => match[1]);
  const duplicates = [...new Set(ids.filter((id, i) => ids.indexOf(id) !== i))];
  assert.deepEqual(duplicates, []);
});

test("settings CSS provides the two-pane sidebar, search and responsive layout", () => {
  assert.match(styles, /\.settings-sheet\s*\{[\s\S]*?grid-template-columns:\s*248px minmax\(0, 1fr\)/);
  assert.match(styles, /\.settings-sidebar\s*\{/);
  assert.match(styles, /\.settings-search\s*\{/);
  assert.match(styles, /\.settings-nav-item\[aria-current="true"\]/);
  assert.match(styles, /\.settings-search-results\s*\{/);
  assert.match(styles, /\.settings-highlight\s*\{/);
  assert.match(styles, /\.settings-about-grid/);
  assert.match(styles, /@media \(max-width: 760px\)/);
  assert.match(styles, /prefers-reduced-motion: reduce/);
});

test("settings navigation and global search are wired without backend changes", () => {
  for (const token of [
    "SETTINGS_PANELS",
    "SETTINGS_DEEP_LINKS",
    "wireSettingsNavigation",
    "activateSettingsPanel",
    "buildSettingsSearchIndex",
    "renderSettingsSearch",
    "clearSettingsSearch",
    "settingsSearch",
    "settingsSearchClear",
    "settingsSearchResults",
  ]) {
    assert.ok(main.includes(token), `main.ts includes ${token}`);
  }
  assert.match(main, /matchesShortcutAction\("settings\.search", event\)/);
  assert.match(main, /Escape[\s\S]{0,260}clearSettingsSearch\(true\)/);
  assert.match(main, /updates: "update"/);
  assert.match(main, /local: "local-ai"/);
  assert.match(main, /ai: "cloud-ai"/);
  assert.match(main, /apps: "apps"/);
  assert.match(main, /details: "issues"/);
  assert.match(main, /aboutVersion\.textContent/);
  assert.match(main, /aboutProfilePath\.textContent/);
  assert.match(main, /"learned-data"/);
  assert.match(main, /learned: "learned-data"/);
  assert.match(main, /learned_data_snapshot/);
});
