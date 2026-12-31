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
  assert.match(dictionary, /lekhok_core::download::download_to_file/);
  assert.match(dictionary, /expected_sha256/);
  assert.match(dictionary, /Could not download the dictionary pack/);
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

test("Settings has a Learned Data menu with view, edit, remove and clear wiring", () => {
  assert.match(index, /data-settings-target="learned-data"/);
  assert.match(index, /data-settings-panel="learned-data"/);
  assert.match(index, /<span>Learned Data<\/span>/);
  for (const token of [
    "loadLearnedData",
    "renderLearnedData",
    "clearLearnedCategory",
    "removeSelectedLearned",
    "toggleLearnedSelectAll",
    "learnedSelectionBox",
    "selectedLearned",
    "learned_data_snapshot",
    "learned_word_update",
    "learned_word_remove",
    "learned_phrase_update",
    "learned_phrase_remove",
    "learned_correction_update",
    "learned_correction_remove",
    "learned_data_clear",
    "editingLearned",
    "forgetPermanently",
    "Forget",
    "profileBytes",
  ]) {
    assert.match(main, new RegExp(token));
  }
  assert.match(index, /Clear all learned data/);
  assert.match(index, /id="learnedDataSelectAll"/);
  assert.match(index, /id="learnedDataRemoveSelected"/);
  assert.match(main, /profileBytes: number/);
  assert.match(main, /selectedVisible\.length/);
  assert.match(main, /window\.confirm\(/);
  for (const token of [
    "learned_data_snapshot",
    "learned_word_update",
    "learned_word_remove",
    "learned_phrase_update",
    "learned_phrase_remove",
    "learned_correction_update",
    "learned_correction_remove",
    "learned_data_clear",
    "fn learned_data_snapshot",
    "fn learned_word_update",
  ]) {
    assert.match(rustMain, new RegExp(`fn ${token.replace("fn ", "")}`));
  }
  assert.match(rustMain, /fn learned_data_snapshot/);
  assert.match(rustMain, /fn learned_word_update/);
  assert.match(rustMain, /fn learned_word_remove/);
  assert.match(rustMain, /fn learned_phrase_update/);
  assert.match(rustMain, /fn learned_phrase_remove/);
  assert.match(rustMain, /fn learned_correction_update/);
  assert.match(rustMain, /fn learned_correction_remove/);
  assert.match(rustMain, /fn learned_data_clear/);
  const coreEngine = readFileSync(new URL("../../core/src/engine.rs", import.meta.url), "utf8");
  const corePredictor = readFileSync(new URL("../../core/src/predictor.rs", import.meta.url), "utf8");
  assert.match(coreEngine, /pub fn learned_data/);
  assert.match(coreEngine, /pub fn update_learned_word/);
  assert.match(coreEngine, /profile_bytes: u64/);
  assert.match(coreEngine, /pub fn remove_learned_word/);
  assert.match(coreEngine, /pub fn clear_learned_data/);
  assert.match(corePredictor, /pub fn update_word/);
  assert.match(corePredictor, /pub fn update_phrase/);
  assert.match(corePredictor, /pub fn update_correction/);
  assert.match(corePredictor, /pub fn clear_learned/);
  // Learned data mutations never run from the editor typing input handler.
  const inputStart = main.indexOf('editor.addEventListener("input"');
  const inputHandler = main.slice(inputStart, main.indexOf('editor.addEventListener("scroll"', inputStart));
  assert.doesNotMatch(inputHandler, /learned_word_update|learned_data_clear|learned_word_remove/);
});

test("Settings About contains developer details from rjruet.github.io", () => {
  const aboutStart = index.indexOf('data-settings-panel="about"');
  const aboutEnd = index.indexOf('data-settings-panel="help"', aboutStart);
  const about = index.slice(aboutStart, aboutEnd);
  assert.match(about, /id="aboutDeveloperCard"/);
  assert.match(about, /Md\. Rabiul Alam/);
  assert.match(about, /Software Engineer at Islami Bank Bangladesh PLC/);
  assert.match(about, /Creator of Lekhok and BirdsEye/);
  assert.match(about, /rjruet\.github\.io/);
  assert.match(about, /id="openDeveloperWebsite"/);
  assert.match(about, /id="openDeveloperGithub"/);
  assert.match(about, /id="openDeveloperLinkedin"/);
  assert.match(about, /https:\/\/rjruet\.github\.io\//);
  assert.match(about, /github\.com\/rjruet/);
  assert.match(about, /linkedin\.com\/in\/md-rabiul-alam-6382a833\//);
  assert.match(about, /Based in Bangladesh/);
  assert.match(about, /Rust, Dart and Go/);
  assert.match(main, /open_developer_link/);
  assert.match(main, /openDeveloperLink\("website"\)/);
  assert.match(rustMain, /fn open_developer_link/);
  assert.match(rustMain, /https:\/\/rjruet\.github\.io\//);
  assert.match(rustMain, /https:\/\/github\.com\/rjruet/);
  assert.match(rustMain, /https:\/\/www\.linkedin\.com\/in\/md-rabiul-alam-6382a833\//);
  assert.match(rustMain, /Unknown developer link/);
});

test("Keyboard shortcuts panel exposes configurable meaning shortcut and registration", () => {
  assert.match(index, /id="meaningShortcut"/);
  assert.match(index, /id="meaningShortcutReset"/);
  assert.match(index, /id="meaningShortcutHint"/);
  assert.match(index, /Meaning lookup shortcut/);
  assert.match(main, /const DEFAULT_MEANING_SHORTCUT = "Ctrl\+Shift\+`"/);
  assert.match(main, /meaningShortcut: string/);
  assert.match(main, /meaningShortcut: meaningShortcut\.dataset\.value \|\| DEFAULT_MEANING_SHORTCUT/);
  assert.match(main, /setMeaningShortcutField/);
  assert.match(main, /recordingMeaningShortcut/);
  assert.match(rustMain, /DEFAULT_MEANING_SHORTCUT/);
  assert.match(rustMain, /MEANING_SHORTCUT/);
  assert.match(rustMain, /fn register_meaning_shortcut/);
  assert.match(rustMain, /meaning_shortcut: String/);
  assert.match(rustMain, /meaning_shortcut: DEFAULT_MEANING_SHORTCUT/);
  assert.match(rustMain, /shortcuts::apply_shortcuts\(app, &mut settings\)/);
  // Catalog install enables local dictionary meanings.
  assert.match(rustMain, /fn enable_dictionary_meanings/);
  assert.match(rustMain, /enable_dictionary_meanings\(&app\)/);
  // Opening Settings reloads saved settings; popup stays usable through the
  // shortcut's own key/input echo and hides for real typing after that.
  assert.match(
    main,
    /void loadDesktopSettings\(\);\s*void loadStartupStatus\(\);\s*(?:void refreshBackupStatus\(\);\s*)?clearSettingsSearch\(false\)/,
  );
  assert.match(main, /meaningOpenedAt/);
  assert.match(main, /meaningShortcutGuardUntil/);
  assert.match(main, /performance\.now\(\) - meaningOpenedAt > 120/);
  assert.match(rustMain, /MEANING_SHORTCUT\.lock\(\)/);
  assert.match(main, /developer: "about"/);
  assert.match(main, /Offline dictionary meanings and dictionary typo suggestions are now on/);
  assert.match(main, /dictionary_ai_explain/);
  assert.match(main, /meaningAiExplain/);
  assert.match(rustMain, /fn dictionary_ai_explain/);
  assert.match(rustMain, /fn trigger_external_meaning/);
  assert.match(rustMain, /fn create_meaning_popup/);
  assert.match(index, /id="meaningAiExplain"/);
});

test("system-wide meaning capture uses privacy-gated UIA, clipboard restore and caret fallback", () => {
  const assistRust = readFileSync(new URL("../src-tauri/src/assist.rs", import.meta.url), "utf8");
  const start = assistRust.indexOf("pub(crate) fn read_meaning_surface()");
  const end = assistRust.indexOf("fn send_ctrl_c()", start);
  assert.ok(start >= 0 && end > start);
  const surface = assistRust.slice(start, end);
  // Privacy metadata gate first (accepts readable non-writable views), then
  // native UIA selection, bounded clipboard copy with restore, then the caret
  // word fallback for explicit meaning lookup.
  const metadata = surface.indexOf("read_meaning_metadata()?");
  const scintillaSelection = surface.indexOf("foreground_scintilla_selection(&metadata)");
  const uiaSelection = surface.indexOf("read_selection_field()");
  const clipboard = surface.indexOf("clipboard_copy_selection_bounded(metadata.pid)");
  const caretWord = surface.indexOf("read_focused_field_for_meaning()");
  assert.ok(metadata >= 0 && metadata < scintillaSelection && scintillaSelection < uiaSelection && uiaSelection < clipboard && clipboard < caretWord);
  assert.doesNotMatch(surface, /read_caret_surface\(|read_focused_field\(\)/);
  assert.match(surface, /PrivacyPolicy::default\(\)\.app_blocked/);
  assert.match(surface, /capture=scintilla-selection/);
  assert.match(assistRust, /fn read_meaning_metadata\(\)/);
  assert.match(assistRust, /fn foreground_scintilla_selection/);
  assert.match(assistRust, /fn read_scintilla_selection_text/);
  assert.match(assistRust, /if !surface_writable \{\s*return None;/);
  assert.match(assistRust, /if require_writable && !access\.writable/);
  assert.match(assistRust, /fn send_ctrl_c\(\)/);
  assert.match(assistRust, /capture_clipboard\(\)/);
  assert.match(assistRust, /restore_clipboard\(&snapshot\)/);
  assert.match(assistRust, /MAX_LOOKUP_CHARS \+ 1/);
  assert.match(assistRust, /fn caret_word_from_line/);
  assert.match(assistRust, /foreground_process_id\(\) != Some\(expected_pid\)/);
  assert.match(assistRust, /capture=clipboard-wrong-foreground/);
  assert.doesNotMatch(surface, /std::fs::write|log::|println!/);
});

test("meaning popup shows non-activating and meaning AI source is independent", () => {
  const helper = rustMain.slice(
    rustMain.indexOf("fn show_meaning_popup("),
    rustMain.indexOf("fn show_meaning_loading("),
  );
  assert.match(rustMain, /fn show_meaning_popup\(window: &tauri::WebviewWindow\)/);
  assert.match(helper, /SW_SHOWNOACTIVATE/);
  assert.match(helper, /if meaning_popup_is_visible\(window\)/);
  assert.match(rustMain, /fn meaning_popup_is_visible\(/);
  assert.match(rustMain, /fn hide_meaning_popup\(/);
  assert.match(rustMain, /ShowWindow\(hwnd, SW_HIDE\)/);
  assert.match(rustMain, /fn hide_and_disarm_meaning_popup\(/);
  assert.match(rustMain, /fn close_meaning_popup\(/);
  assert.match(rustMain, /fn meaning_escape_hook\(/);
  assert.match(rustMain, /fn install_meaning_escape_hook\(/);
  assert.match(rustMain, /fn uninstall_meaning_escape_hook\(/);
  assert.match(rustMain, /KBDLLHOOKSTRUCT/);
  assert.match(rustMain, /0x1B/);
  assert.match(rustMain, /MEANING_POPUP_OPEN\.swap\(false/);
  assert.match(rustMain, /hide_and_disarm_meaning_popup\(&app_for_main\)/);
  assert.match(rustMain, /close_meaning_popup\(&app_for_close\)/);
  assert.match(rustMain, /install_meaning_escape_hook\(window\.app_handle\(\)\.clone\(\)\)/);
  const meaningPopup = readFileSync(new URL("../web/meaning-popup.html", import.meta.url), "utf8");
  assert.match(meaningPopup, /id="close"/);
  assert.match(meaningPopup, /addEventListener\("click", close\)/);
  assert.match(meaningPopup, /keydown[\s\S]*?event\.key === "Escape"[\s\S]*?close\(\)/);
  const displayed = rustMain.slice(
    rustMain.indexOf("fn show_meaning_loading("),
    rustMain.indexOf("fn show_meaning_error("),
  );
  assert.match(displayed, /show_meaning_popup\(&window\)/);
  assert.doesNotMatch(displayed, /window\.show\(\)/);

  assert.match(index, /id="meaningAiSource"/);
  assert.match(index, /id="meaningAiSourceHint"/);
  assert.match(index, /<option value="off">Off<\/option>/);
  assert.match(index, /<option value="local">Local model pack<\/option>/);
  assert.match(index, /<option value="cloud">Cloud endpoint \(BYOK\)<\/option>/);
  assert.match(main, /meaningAiSource: "off"/);
  assert.match(main, /meaningAiSource: meaningAiSource\.value as DesktopSettings\["meaningAiSource"\]/);
  assert.match(main, /renderMeaningAiSourceState/);
  assert.match(rustMain, /meaning_ai_source: String/);
  assert.match(rustMain, /meaning_ai_source: "off"\.into\(\)/);
  assert.match(rustMain, /fn normalize_meaning_ai_source/);
  assert.match(rustMain, /fn legacy_meaning_ai_source/);
  assert.match(rustMain, /set_enum!\(\s*meaning_ai_source,\s*"meaningAiSource",\s*\["off", "local", "cloud"\]\s*\)/);
  assert.match(rustMain, /"meaningAiSource": normalize_meaning_ai_source/);
  assert.match(rustMain, /fn run_meaning_ai|assist::run_meaning_ai/);
});

test("local-first suggestions use learned data, local/shared dictionary, then wait for AI", () => {
  const assistRust = readFileSync(new URL("../src-tauri/src/assist.rs", import.meta.url), "utf8");
  assert.match(assistRust, /fn should_request_auto_ai\(/);
  assert.match(assistRust, /local_quiet && !has_local_offer/);
  assert.match(assistRust, /dictionary_completion_offers\(/);
  assert.match(assistRust, /if offers\.is_empty\(\)\s*\{[\s\S]*?dictionary_completion_offers/);
  assert.match(assistRust, /dictionary\.complete_local\(prefix, 3\)/);
  assert.match(assistRust, /dictionary\.complete_shared\(prefix, 3\)/);
  assert.match(assistRust, /OfferOrigin::DictionaryLocal => "local-dictionary"/);
  assert.match(assistRust, /OfferOrigin::DictionaryShared => "shared-dictionary"/);
  const assistHtml = readFileSync(new URL("../web/assist.html", import.meta.url), "utf8");
  assert.match(assistHtml, /"local-dictionary": "Local dictionary"/);
  assert.match(assistHtml, /"shared-dictionary": "Shared dictionary"/);
  assert.match(assistRust, /should_request_auto_ai\(local_quiet, current_offer\(\)\.is_some\(\)\)/);
  assert.match(
    assistRust,
    /if should_request_auto_ai\(local_quiet, current_offer\(\)\.is_some\(\)\)\s*&&\s*!local_work_pending\(\)\s*\{[\s\S]*?maybe_ai\(&handle, &field, ai_idle\);[\s\S]*?\}\s*else\s*\{[\s\S]*?parallel_proofread[\s\S]*?maybe_ai\(&handle, &field, ai_idle\);/,
  );
  // Automatic corrections now ride the single correction-aware Assist request;
  // the legacy standalone proofread lane is no longer scheduled.
  assert.doesNotMatch(assistRust, /maybe_proofread\(&handle/);
  assert.match(coreLexicon, /pub fn complete_prefix\(&self, prefix: &str, limit: usize\)/);
  assert.match(dictionary, /pub fn complete_local\(&self, prefix: &str, limit: usize\)/);
  assert.match(dictionary, /pub fn complete_shared\(&self, prefix: &str, limit: usize\)/);
});

test("shared side dictionary sync, catalog pins and suggestion review are wired", () => {
  const meaningPopup = readFileSync(new URL("../web/meaning-popup.html", import.meta.url), "utf8");
  for (const id of [
    "sharedDictionaryStatus",
    "sharedDictionaryLicense",
    "sharedDictionarySync",
    "sharedDictionaryRelease",
    "sharedDictionaryProgress",
    "sharedDictionaryHint",
    "sharedSuggestionsCount",
    "sharedSuggestionsList",
    "sharedSuggestionsExport",
    "sharedSuggestionsClear",
    "meaningSuggest",
    "meaningSuggestForm",
    "suggestWord",
    "suggestLanguage",
    "suggestPos",
    "suggestMeanings",
    "suggestTranslations",
    "suggestSource",
    "suggestLicense",
    "suggestAttribution",
    "meaningSuggestSave",
    "meaningSuggestCancel",
    "meaningSuggestStatus",
  ]) {
    assert.match(index, new RegExp(`id="${id}"`));
  }
  assert.match(index, /Sync shared dictionary/);
  assert.match(index, /Suggest to shared dictionary/);
  assert.match(main, /interface SharedDictionaryInfoView/);
  assert.match(main, /function syncSharedDictionary/);
  assert.match(main, /"shared_dictionary_status"/);
  assert.match(main, /"shared_dictionary_sync"/);
  assert.match(main, /"shared_dictionary_open_release"/);
  assert.match(main, /"shared_dictionary_suggest"/);
  assert.match(main, /"shared_dictionary_suggestions"/);
  assert.match(main, /"shared_dictionary_suggestions_clear"/);
  assert.match(main, /"shared_dictionary_suggestions_export"/);
  assert.match(main, /Shared dictionary/);
  assert.match(main, /lekhok-shared-dictionary-sync/);
  assert.match(rustMain, /struct SharedDictionaryInfo/);
  assert.match(rustMain, /fn shared_dictionary_status/);
  assert.match(rustMain, /async fn shared_dictionary_sync/);
  assert.match(rustMain, /fn shared_dictionary_suggest/);
  assert.match(rustMain, /fn sanitize_shared_suggestion/);
  assert.match(rustMain, /shared_dictionary_suggestions_export/);
  assert.match(rustMain, /source: "shared"\.into\(\)/);
  assert.match(rustMain, /dictionary\.shared_lookup\(&query\)/);
  assert.match(rustMain, /SHARED_SUGGESTIONS_FILE/);
  assert.match(rustMain, /shared_suggestions_path/);
  assert.match(rustMain, /fn meaning_app_allowed[\s\S]{0,200}app_blocked/);
  assert.doesNotMatch(
    rustMain.slice(
      rustMain.indexOf("fn meaning_app_allowed"),
      rustMain.indexOf("const MEANING_POPUP_WIDTH"),
    ),
    /app_enabled_in_settings|is_app_disabled/,
  );
  // Shared side dictionary is a pinned .lekhokdict asset in the public release repo.
  assert.match(dictionary, /pub const SHARED_CATALOG/);
  assert.match(dictionary, /lekhok-shared-side/);
  assert.match(dictionary, /shared-dictionary-2026\.12\.18\/lekhok-shared-side-2026\.12\.18\.lekhokdict/);
  assert.match(dictionary, /14ca7e8c827b42101b59abfbc5c3973e2813a14169b0a6aa4c2bc8a2628c7050/);
  assert.match(dictionary, /4_802/);
  assert.match(dictionary, /fn shared_sync_inner/);
  assert.match(dictionary, /fn shared_lookup/);
  assert.match(dictionary, /SHARED_PACK_FILE_NAME/);
  // External popup shows the shared source and stages a reviewed suggestion.
  assert.match(meaningPopup, /Shared dictionary/);
  assert.match(meaningPopup, /id="suggestReview"/);
  assert.match(meaningPopup, /dictionary_shared_suggest/);
  assert.match(meaningPopup, /Nothing was uploaded/);
  // No automatic upload or typing-path trigger for shared suggestions.
  const inputStart = main.indexOf('editor.addEventListener("input"');
  const inputHandler = main.slice(inputStart, main.indexOf('editor.addEventListener("scroll"', inputStart));
  assert.doesNotMatch(inputHandler, /shared_dictionary_suggest|shared_dictionary_sync/);
});

test("dictionary typo fixes are accepted at typo priority and labeled", () => {
  assert.match(main, /fix\.source === "dictionary"/);
  assert.match(main, /if \(source === "dictionary"\) return "dictionary";/);
  assert.match(styles, /\.correction-chip\[data-source="dictionary"\]/);
  assert.match(rustMain, /source: "dictionary"\.into\(\)/);
  assert.match(rustMain, /dictionary\.typo_fixes\(text\)/);
  assert.match(rustMain, /fn collect_inline_corrections/);
});
