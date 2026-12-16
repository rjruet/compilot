import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const rustMain = readFileSync(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
const dictionary = readFileSync(new URL("../src-tauri/src/dictionary.rs", import.meta.url), "utf8");
const coreLexicon = readFileSync(new URL("../../core/src/lexicon.rs", import.meta.url), "utf8");

test("settings has an Offline Dictionary panel with both opt-in toggles", () => {
  assert.match(index, /data-settings-target="dictionary"/);
  assert.match(index, /data-settings-panel="dictionary"/);
  for (const id of [
    "dictionarySection",
    "dictionaryStatus",
    "dictionaryLicense",
    "dictionaryInstall",
    "dictionaryReverify",
    "dictionaryRemove",
    "dictionaryRefresh",
    "dictionaryMeanings",
    "dictionaryTypos",
    "dictionaryHint",
    "dictionaryCatalogList",
    "dictionaryDownloadProgress",
    "dictionaryDownloadBar",
    "dictionaryDownloadText",
    "dictionaryCatalogStatus",
  ]) {
    assert.match(index, new RegExp(`id="${id}"`));
  }
  // Default checkboxes are unchecked in the static markup.
  assert.match(index, /id="dictionaryMeanings" type="checkbox" \/>/);
  assert.match(index, /id="dictionaryTypos" type="checkbox" \/>/);
  assert.match(index, /Ctrl<\/kbd>\+<kbd>Shift<\/kbd>\+<kbd>`<\/kbd>/);
  assert.match(index, /Available packs to download/);
  assert.match(index, /id="dictionaryCatalogStatus" role="status" aria-live="polite"/);
});

test("dictionary settings are persisted and opt-in by default", () => {
  assert.match(main, /dictionaryMeanings: boolean;/);
  assert.match(main, /dictionaryTypos: boolean;/);
  assert.match(main, /dictionaryMeanings: false,/);
  assert.match(main, /dictionaryTypos: false,/);
  assert.match(main, /dictionaryMeanings: dictionaryMeanings\.checked/);
  assert.match(main, /dictionaryTypos: dictionaryTypos\.checked/);
  assert.match(main, /dictionaryMeanings\.checked = Boolean\(settings\.dictionaryMeanings\)/);
  assert.match(main, /dictionaryTypos\.checked = Boolean\(settings\.dictionaryTypos\)/);
  assert.match(main, /"dictionary_install"/);
  assert.match(main, /"dictionary_reverify"/);
  assert.match(main, /"dictionary_remove"/);
  assert.match(main, /"dictionary_status"/);
  assert.match(main, /"dictionary_pick"/);
  assert.match(main, /"dictionary_catalog"/);
  assert.match(main, /"dictionary_download_install"/);
  assert.match(main, /"dictionary_open_release"/);
});

test("meaning shortcut popup is explicit, local-first and supports AI fallback on miss", () => {
  assert.match(index, /id="meaningPopup"/);
  for (const id of [
    "meaningWord",
    "meaningSource",
    "meaningStatus",
    "meaningBody",
    "meaningClose",
    "meaningCopy",
    "meaningAttribution",
  ]) {
    assert.match(index, new RegExp(`id="${id}"`));
  }
  assert.match(main, /function lookupMeaningFromEditor/);
  assert.match(main, /invoke<DefinitionResultView>\("dictionary_lookup"/);
  assert.match(main, /fieldKind: demoFieldKind/);
  assert.match(main, /lekhok-meaning-shortcut/);
  assert.match(main, /"Local dictionary"/);
  assert.match(main, /AI · \$\{result\.model/);
  assert.match(main, /Not in the local dictionary/);
  assert.match(main, /function currentMeaningQuery/);
  assert.match(main, /editor\.selectionStart/);
  // No automatic lookup on input; popup hides when typing resumes.
  const inputStart = main.indexOf('editor.addEventListener("input"');
  const inputHandler = main.slice(inputStart, main.indexOf('editor.addEventListener("scroll"', inputStart));
  assert.match(inputHandler, /hideMeaningPopup\(\)/);
  assert.doesNotMatch(inputHandler, /dictionary_lookup/);
  assert.match(styles, /\.meaning-popup\s*\{/);
  assert.match(styles, /\.meaning-entry\s*\{/);
  assert.match(styles, /\.meaning-ai-text\s*\{/);
});

test("Offline Dictionary shows an online downloadable catalog with verified install", () => {
  assert.match(main, /interface DictionaryCatalogEntryView/);
  assert.match(main, /async function loadDictionaryCatalog/);
  assert.match(main, /async function downloadDictionaryFromCatalog/);
  assert.match(main, /async function openDictionaryRelease/);
  assert.match(main, /function renderDictionaryCatalog/);
  assert.match(main, /invoke<DictionaryCatalogEntryView\[\]>\("dictionary_catalog"\)/);
  assert.match(main, /invoke<DictionaryStatusView>\("dictionary_download_install"/);
  assert.match(main, /invoke\("dictionary_open_release"/);
  assert.match(main, /lekhok-dictionary-download/);
  assert.match(main, /Download & install/);
  assert.match(main, /Download update/);
  assert.match(main, /Release page/);
  assert.match(main, /dictionaryDownloadBar\.style\.width/);
  assert.match(main, /dictionaryDownloading !== ""/);
  assert.match(main, /entry\.installedVersion === entry\.version/);
  assert.match(styles, /\.dictionary-pack\s*\{/);
  // Catalog loading and downloading are explicit UI actions, never on input.
  const inputStart = main.indexOf('editor.addEventListener("input"');
  const inputHandler = main.slice(inputStart, main.indexOf('editor.addEventListener("scroll"', inputStart));
  assert.doesNotMatch(inputHandler, /dictionary_catalog|dictionary_download_install/);

  assert.match(dictionary, /pub const CATALOG: &\[DictionaryCatalogPack\]/);
  assert.match(dictionary, /lekhok-open-bn-en/);
  assert.match(dictionary, /dictionary-2026\.12\.16\/lekhok-open-bn-en-2026\.12\.16\.lekhokdict/);
  assert.match(dictionary, /e58f204c7510c8bc7019420fb998e32f898a814ad642f8f9b525765b32424cfe/);
  assert.match(dictionary, /20_664_261/);
  assert.match(dictionary, /pub fn catalog_with_status/);
  assert.match(dictionary, /pub fn download_and_install/);
  assert.match(dictionary, /DOWNLOAD_TIMEOUT/);
  assert.match(dictionary, /Could not download the dictionary pack/);
  assert.match(dictionary, /failed SHA-256 verification/);
  assert.match(dictionary, /does not match the catalog entry/);
  assert.match(dictionary, /dictionary-pack-\{/);
  assert.match(rustMain, /fn dictionary_catalog\(/);
  assert.match(rustMain, /async fn dictionary_download_install\(/);
  assert.match(rustMain, /fn dictionary_open_release\(/);
  assert.match(rustMain, /spawn_blocking\(move \|\|/);
});

test("backend registers the shortcut and verifies/handles dictionary packs", () => {
  assert.match(rustMain, /fn meaning_shortcut\(\) -> Shortcut/);
  assert.match(rustMain, /Code::Backquote/);
  assert.match(rustMain, /"lekhok-meaning-shortcut"/);
  assert.match(rustMain, /dictionary_status,/);
  assert.match(rustMain, /dictionary_install,/);
  assert.match(rustMain, /dictionary_lookup,/);
  assert.match(rustMain, /dictionary_meanings: bool/);
  assert.match(rustMain, /dictionary_typos: bool/);
  assert.match(dictionary, /DictionaryLexicon::from_data/);
  assert.match(dictionary, /license/);
  assert.match(dictionary, /attribution/);
  assert.match(dictionary, /MAX_PACK_BYTES/);
  assert.match(coreLexicon, /pub fn lookup\(&self, query: &str\)/);
  assert.match(coreLexicon, /pub fn typo_fixes\(&self, text: &str\)/);
  assert.match(coreLexicon, /max_dist/);
  assert.match(coreLexicon, /tied/);
});

test("dictionary typo fixes are accepted at typo priority and labeled", () => {
  assert.match(main, /fix\.source === "dictionary"/);
  assert.match(main, /if \(source === "dictionary"\) return "dictionary";/);
  assert.match(styles, /\.correction-chip\[data-source="dictionary"\]/);
  assert.match(rustMain, /source: "dictionary"\.into\(\)/);
  assert.match(rustMain, /dictionary\.typo_fixes\(&text\)/);
});
