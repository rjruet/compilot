import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const popup = readFileSync(new URL("../web/meaning-popup.html", import.meta.url), "utf8");
const rustMain = readFileSync(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
const translate = readFileSync(new URL("../src-tauri/src/google_translate.rs", import.meta.url), "utf8");
const cargo = readFileSync(new URL("../src-tauri/Cargo.toml", import.meta.url), "utf8");

test("external meaning popup shows a loading frame before selection capture or network", () => {
  const triggerStart = rustMain.indexOf("fn trigger_external_meaning(");
  const triggerEnd = rustMain.indexOf("fn trigger_meaning_shortcut(", triggerStart);
  assert.ok(triggerStart >= 0 && triggerEnd > triggerStart);
  const trigger = rustMain.slice(triggerStart, triggerEnd);
  const loading = trigger.indexOf("show_meaning_loading(");
  const capture = trigger.indexOf("spawn_blocking(assist::read_meaning_surface)");
  const lookup = trigger.indexOf("compute_definition(");
  assert.ok(loading >= 0 && loading < capture && capture < lookup);
  assert.match(trigger, /quick_meaning_anchor\(\)/);
  assert.match(trigger, /Reading selection/);
  assert.match(trigger, /Looking up/);
  assert.match(trigger, /surface\.anchor/);
  assert.match(trigger, /update_meaning_loading\(/);
  assert.match(trigger, /meaning_lookup_stale\(generation\)/);
  assert.match(trigger, /MEANING_POPUP_GENERATION/);
  assert.match(trigger, /show_meaning_popup_state\(/);

  const payloadStart = rustMain.indexOf("fn meaning_loading_payload(");
  const payloadEnd = rustMain.indexOf("fn show_meaning_loading(", payloadStart);
  const payloadFn = rustMain.slice(payloadStart, payloadEnd);
  assert.match(payloadFn, /"phase": "loading"/);
  const loadingStart = rustMain.indexOf("fn show_meaning_loading(");
  const loadingEnd = rustMain.indexOf("fn update_meaning_loading(", loadingStart);
  const loadingFn = rustMain.slice(loadingStart, loadingEnd);
  assert.match(loadingFn, /meaning_loading_payload\(/);
  assert.match(loadingFn, /emit_meaning_payload\(/);
  assert.match(loadingFn, /place_meaning_popup\(/);
  assert.match(loadingFn, /show_meaning_popup\(&window\)/);
  assert.match(rustMain, /SW_SHOWNOACTIVATE/);
  assert.doesNotMatch(loadingFn, /read_meaning_surface|compute_definition|spawn_blocking/);
  const emitStart = rustMain.indexOf("fn emit_meaning_payload(");
  const emitFn = rustMain.slice(
    emitStart,
    rustMain.indexOf("fn show_meaning_loading(", emitStart),
  );
  assert.match(emitFn, /store_meaning_payload/);
  assert.match(emitFn, /"lekhok-meaning-show"/);
  assert.match(rustMain, /fn meaning_popup_state\(\) -> Option<serde_json::Value>/);
  assert.match(rustMain, /"popupGeneration": generation/);
  assert.match(rustMain, /fn meaning_foreground_lost\(/);

  const closeStart = rustMain.indexOf("fn meaning_popup_close(");
  const closeEnd = rustMain.indexOf("fn trigger_external_meaning(", closeStart);
  const closeFn = rustMain.slice(closeStart, closeEnd);
  assert.match(closeFn, /close_meaning_popup\(&app\)/);
  assert.match(rustMain, /fn close_meaning_popup\(/);
  assert.match(rustMain, /MEANING_POPUP_GENERATION\.fetch_add/);
  assert.match(rustMain, /MEANING_LOOKUP_GENERATION\.fetch_add/);
  assert.match(rustMain, /clear_meaning_payload\(\)/);
  assert.match(rustMain, /fn hide_meaning_popup\(/);
  assert.match(rustMain, /window\.hide\(\)/);
  assert.match(rustMain, /fn meaning_lookup_cancel\(\)/);
});

test("editor meaning popup shows a spinner before dictionary_lookup and cancels stale work", () => {
  for (const token of [
    'id="meaningLoading"',
    'id="meaningLoadingText"',
    'class="meaning-spinner"',
    'role="status"',
  ]) {
    assert.ok(index.includes(token), `index missing ${token}`);
  }
  assert.match(styles, /\.meaning-loading\s*\{/);
  assert.match(styles, /\.meaning-spinner\s*\{/);
  assert.match(styles, /@keyframes meaning-spin\s*\{/);
  assert.match(styles, /\.meaning-spinner\s*\{\s*animation:\s*none;/);
  assert.match(main, /const meaningLoading = element<HTMLElement>\("meaningLoading"\)/);
  assert.match(main, /function showMeaningLoading\(/);
  assert.match(main, /function cancelMeaningLookup\(/);
  assert.match(main, /invoke\("meaning_lookup_cancel"\)/);

  const fnStart = main.indexOf("async function lookupMeaningFromEditor(");
  const fnEnd = main.indexOf("function openSettingsSection(", fnStart);
  const lookupFn = main.slice(fnStart, fnEnd);
  const show = lookupFn.indexOf("showMeaningLoading(query");
  const call = lookupFn.indexOf('await invoke<DefinitionResultView>("dictionary_lookup"');
  assert.ok(show >= 0 && call > show, "spinner must appear before awaiting dictionary_lookup");
  assert.match(lookupFn, /meaningLookupActive = true/);
  assert.match(lookupFn, /seq !== meaningSeq \|\| meaningPopup\.hidden/);
  assert.match(lookupFn, /renderMeaningResult\(result, query\)/);

  const hideStart = main.indexOf("function hideMeaningPopup(");
  const hideEnd = main.indexOf("function showMeaningLoading(", hideStart);
  const hideFn = main.slice(hideStart, hideEnd);
  assert.match(hideFn, /cancelMeaningLookup\(\)/);
  assert.match(hideFn, /meaningLoading\.hidden = true/);

  // Structured Google dictionary rendering in the editor popup.
  assert.match(main, /interface DefinitionGroupView/);
  assert.match(main, /function renderGoogleDictionaryCard\(/);
  assert.match(main, /result\.source === "google_translate"/);
  assert.match(main, /meaning-dict-card/);
  assert.match(main, /meaning-dict-phonetic/);
  assert.match(main, /meaning-dict-target/);
  assert.match(main, /meaning-dict-translation/);
  assert.match(main, /meaning-dict-groups/);
  assert.match(main, /meaning-dict-group/);
  assert.match(main, /meaning-dict-pos/);
  assert.match(main, /meaning-dict-terms/);
  assert.match(styles, /\.meaning-dict-card\s*\{/);
  assert.match(styles, /\.meaning-dict-translation\s*\{/);
  assert.match(styles, /\.meaning-dict-group\s*\{/);
  assert.match(main, /Google Translate web dictionary · experimental · not stored or learned/);
  assert.match(main, /Google Translate web dictionary-assisted user suggestion/);
  // Typing still cannot invoke lookup or translation on the input path.
  const inputStart = main.indexOf('editor.addEventListener("input"');
  const inputHandler = main.slice(
    inputStart,
    main.indexOf('editor.addEventListener("scroll"', inputStart),
  );
  assert.match(inputHandler, /hideMeaningPopup\(\)/);
  assert.doesNotMatch(inputHandler, /dictionary_lookup|google_translate|meaning_lookup_cancel/);
});

test("external popup renders loading spinner and dictionary-style Google results", () => {
  assert.match(popup, /id="meaningLoading"/);
  assert.match(popup, /class="spinner"/);
  assert.match(popup, /function showLoading\(payload\)/);
  assert.match(popup, /var statusLine = document\.getElementById\("status"\)/);
  assert.match(popup, /statusLine\.textContent/);
  assert.doesNotMatch(popup, /var status = document\.getElementById\("status"\)/);
  assert.match(popup, /data\.phase === "loading"/);
  assert.match(popup, /showLoading\(data\)/);
  assert.match(popup, /popupGeneration/);
  assert.match(popup, /invoke\("meaning_popup_state"\)/);
  assert.match(popup, /function renderGoogleDictionary\(result\)/);
  assert.match(popup, /current\.source === "google_translate"/);
  assert.match(popup, /current\.model \|\| "Google Translate · web dictionary \(experimental\)"/);
  assert.match(popup, /\.dict-card\s*\{/);
  assert.match(popup, /\.dict-phonetic\s*\{/);
  assert.match(popup, /\.dict-target\s*\{/);
  assert.match(popup, /\.dict-translation\s*\{/);
  assert.match(popup, /\.dict-group\s*\{/);
  assert.match(popup, /dict-pos/);
  assert.match(popup, /dict-terms/);
  assert.match(popup, /Google Translate web dictionary · experimental · not stored or learned/);
  assert.match(popup, /Google Translate web dictionary-assisted user suggestion/);
  assert.match(popup, /current\.dictionaryGroups/);
  assert.match(popup, /loading\.hidden = false/);
  assert.match(popup, /loading\.hidden = true/);
  assert.match(popup, /@keyframes meaning-spin/);
  assert.match(popup, /prefers-reduced-motion: reduce/);
});

test("lookup order is local pack, shared cache, Google web dictionary, then independent meaning AI source", () => {
  const start = rustMain.indexOf("async fn compute_definition(");
  const end = rustMain.indexOf("fn meaning_lookup_cancel(", start);
  assert.ok(start >= 0 && end > start);
  const fn = rustMain.slice(start, end);
  const local = fn.indexOf("dictionary.lookup(&query)");
  const shared = fn.indexOf("dictionary.shared_lookup(&query)");
  const google = fn.indexOf("google_translate::translate_web");
  const ai = fn.indexOf("assist::run_meaning_ai(&app_for, &request, &source_for_call)");
  assert.ok(local >= 0 && local < shared && shared < google && google < ai);
  // Privacy / secret / app gates and incognito apply before any network stage.
  assert.match(fn, /PrivacyPolicy::default\(\)/);
  assert.match(fn, /contains_secret\(&query\)/);
  assert.match(fn, /app_blocked\(Some\(owner_app_id\)\)/);
  const incognito = fn.indexOf("if incognito {");
  assert.ok(incognito >= 0 && incognito < google && incognito < ai);
  // Local hits return before any network call; cancellation is checked around stages.
  assert.match(fn, /source: "local"\.into\(\)/);
  assert.match(fn, /source: "shared"\.into\(\)/);
  assert.ok(fn.indexOf("meaning_lookup_stale(generation)") < google);
  assert.ok(fn.lastIndexOf("meaning_lookup_stale(generation)") > ai);
  // A web dictionary failure silently falls through to AI.
  assert.match(fn, /if let Ok\(Ok\(output\)\) = translated/);
  assert.match(fn, /source: "google_translate"\.into\(\)/);
  assert.match(fn, /model: google_translate::PROVIDER\.into\(\)/);
  assert.match(fn, /phonetic: output\.phonetic/);
  assert.match(fn, /dictionary_groups: output\.groups/);
  assert.doesNotMatch(fn, /translate_from_app|google_translate_enabled|google_translate_edition/);
  // AI stage uses the independent meaning/translation setting, never the ghost source.
  assert.match(fn, /settings\.google_translate_web_enabled/);
  assert.match(fn, /settings\.meaning_ai_source/);
  assert.match(fn, /normalize_meaning_ai_source/);
  assert.match(fn, /meaning_ai_model_label/);
  assert.match(fn, /assist::run_meaning_ai/);
  assert.match(fn, /DICTIONARY_PROMPT/);
  assert.match(fn, /source: "ai"\.into\(\)/);
  assert.doesNotMatch(fn, /assist_ai_source/);
  assert.doesNotMatch(fn, /assist::run_caret_ai/);
});

test("Google Translate web dictionary settings UI is opt-in and removes Cloud setup", () => {
  assert.match(index, /data-settings-target="google-translate"/);
  assert.match(index, /data-settings-panel="google-translate"/);
  assert.match(index, /<span>Google Translate dictionary<\/span>/);
  assert.match(index, /id="googleTranslateWebEnabled" type="checkbox" \/>/);
  for (const id of [
    "googleTranslateSection",
    "googleTranslateWebEnabled",
    "googleTranslateWebStatus",
  ]) {
    assert.match(index, new RegExp(`id="${id}"`));
  }
  assert.match(index, /clients5\.google\.com/);
  assert.match(index, /not Google Cloud Translation/);
  assert.match(index, /POST body/);
  assert.match(index, /experimental/i);
  assert.match(index, /rate-limited, blocked or changed by Google/);
  assert.match(main, /googleTranslateWebEnabled: boolean;/);
  assert.match(main, /googleTranslateWebEnabled: false,/);
  assert.match(main, /googleTranslateWebEnabled\.checked = Boolean\(settings\.googleTranslateWebEnabled\)/);
  assert.match(main, /googleTranslateWebEnabled: googleTranslateWebEnabled\.checked/);
  assert.match(main, /"google-translate": "google-translate"/);
  assert.match(main, /function renderGoogleTranslateWebState\(/);
  // Cloud settings/UI/commands are gone.
  for (const forbidden of [
    "googleTranslateEnabled",
    "googleTranslateEdition",
    "googleTranslateProjectId",
    "googleTranslateKey",
    "googleTranslateSaveKey",
    "googleTranslateRemoveKey",
    "googleTranslateImport",
    "googleTranslateRemoveServiceAccount",
    "google_translate_status",
    "google_translate_save_key",
    "google_translate_remove_key",
    "google_translate_pick_service_account",
    "google_translate_import_service_account",
    "google_translate_remove_service_account",
    "googleTranslateBasicFields",
    "googleTranslateAdvancedFields",
  ]) {
    assert.ok(!main.includes(forbidden), `main.ts still contains ${forbidden}`);
    assert.ok(!index.includes(forbidden), `index.html still contains ${forbidden}`);
  }
  assert.ok(!rustMain.includes("Google Cloud Translation"));
  assert.ok(!rustMain.includes("x-goog-api-key"));
  assert.ok(!rustMain.includes("google_translate_save_key"));
  assert.ok(!rustMain.includes("fn google_translate_status"));
  const snapshotStart = rustMain.indexOf("fn backup_settings_snapshot(");
  const snapshotEnd = rustMain.indexOf("fn merge_backup_settings(", snapshotStart);
  const snapshot = rustMain.slice(snapshotStart, snapshotEnd);
  assert.match(snapshot, /"googleTranslateWebEnabled"/);
  assert.doesNotMatch(snapshot, /googleTranslateEnabled|googleTranslateEdition|googleTranslateProjectId|apiKey|privateKey|serviceAccount/i);
  // Legacy stored credentials are cleaned up on startup.
  assert.match(rustMain, /google_translate::cleanup_legacy_credentials\(app\.handle\(\)\)/);
});

test("Google Translate web client uses POST body, parses dictionary groups and removes Cloud code", () => {
  assert.match(translate, /const WEB_URL: &str = "https:\/\/clients5\.google\.com\/translate_a\/single"/);
  assert.match(translate, /client=dict-chrome-ex&sl=auto&tl=\{target\}&dt=t&dt=bd&dt=rm/);
  assert.match(translate, /application\/x-www-form-urlencoded/);
  assert.match(translate, /format!\("q=\{\}", encode_form_component\(query\)\)/);
  assert.match(translate, /\.post\(url\)/);
  assert.match(translate, /send_string\(&body\)/);
  assert.match(translate, /fn encode_form_component/);
  assert.match(translate, /const REQUEST_TIMEOUT: Duration = Duration::from_secs\(12\)/);
  assert.match(translate, /const MAX_RESPONSE_BYTES: u64 = 512 \* 1024/);
  assert.match(translate, /pub const PROVIDER: &str = "Google Translate · web dictionary \(experimental\)"/);
  assert.match(translate, /pub struct WebDictionaryOutput/);
  assert.match(translate, /groups: Vec<DefinitionGroupView>/);
  assert.match(rustMain, /dictionary_groups: Vec<google_translate::DefinitionGroupView>/);
  assert.match(translate, /pub fn translate_web\(query: &str\)/);
  assert.match(translate, /kind\(\)|extend_unique_terms|MAX_NAMED_TERMS/);
  assert.match(translate, /MAX_NAMED_TERMS: usize = 3/);
  assert.match(translate, /MAX_GROUP_TERMS: usize = 4/);
  assert.match(translate, /LEGACY_KEY_SERVICE/);
  assert.match(translate, /cleanup_legacy_credentials/);
  assert.match(translate, /delete_credential\(\)/);
  assert.match(translate, /remove_legacy_credential_files/);
  assert.match(translate, /google-translate-service-account\.bin/);

  const production = translate.slice(0, translate.indexOf("#[cfg(test)]"));
  // All Cloud Translation credential/JWT/client code is gone.
  for (const forbidden of [
    "translation.googleapis.com",
    "oauth2.googleapis.com",
    "x-goog-api-key",
    "RsaPrivateKey",
    "DpapiProfileCipher",
    "save_api_key",
    "ServiceAccountCredential",
    "service_account_path",
    "Edition::BasicV2",
    "Edition::AdvancedV3",
    "oauth",
  ]) {
    assert.ok(!production.includes(forbidden), `google_translate.rs still contains ${forbidden}`);
  }
  assert.doesNotMatch(production, /println!|eprintln!|log::|dbg!/);
  // No Cloud dependencies remain in the desktop manifest.
  assert.doesNotMatch(cargo, /^rsa\s*=/m);
  assert.doesNotMatch(cargo, /^pkcs8\s*=/m);
  assert.match(cargo, /^sha2 = "0\.10"$/m);

  const tests = translate.slice(translate.indexOf("#[cfg(test)]"));
  assert.match(tests, /web_dictionary_posts_query_and_parses_dictionary_groups/);
  assert.match(tests, /web_dictionary_targets_english_for_bengali_script/);
  assert.match(tests, /web_dictionary_errors_are_generic_and_never_echo_the_query/);
  assert.match(tests, /legacy_credential_files_are_removed/);
  assert.match(tests, /assert!\(!head\.contains\("account"\)\)/);
  assert.match(tests, /assert_eq!\(body\.trim\(\), "q=account"\)/);
  assert.match(tests, /হিসাব/);
  assert.match(tests, /মনে করা/);
});
