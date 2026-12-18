import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const popup = readFileSync(new URL("../web/meaning-popup.html", import.meta.url), "utf8");
const rustMain = readFileSync(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
const translate = readFileSync(new URL("../src-tauri/src/google_translate.rs", import.meta.url), "utf8");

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
  assert.match(loadingFn, /"lekhok-meaning-show"/);
  assert.match(loadingFn, /place_meaning_popup\(/);
  assert.match(loadingFn, /window\.show\(\)/);
  assert.doesNotMatch(loadingFn, /read_meaning_surface|compute_definition|spawn_blocking/);

  // Closing/cancelling hides immediately and invalidates both popup and lookup
  // generations so a late capture or network stage can never resurface.
  const closeStart = rustMain.indexOf("fn meaning_popup_close(");
  const closeEnd = rustMain.indexOf("fn trigger_external_meaning(", closeStart);
  const closeFn = rustMain.slice(closeStart, closeEnd);
  assert.match(closeFn, /MEANING_POPUP_GENERATION\.fetch_add/);
  assert.match(closeFn, /MEANING_LOOKUP_GENERATION\.fetch_add/);
  assert.match(closeFn, /window\.hide\(\)/);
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

  assert.match(main, /result\.source === "google_translate"/);
  assert.match(main, /meaning-translate-text/);
  assert.match(styles, /\.meaning-translate-text\s*\{/);
  assert.match(main, /Google Cloud Translation/);
  // Typing still cannot invoke lookup or translation on the input path.
  const inputStart = main.indexOf('editor.addEventListener("input"');
  const inputHandler = main.slice(
    inputStart,
    main.indexOf('editor.addEventListener("scroll"', inputStart),
  );
  assert.match(inputHandler, /hideMeaningPopup\(\)/);
  assert.doesNotMatch(inputHandler, /dictionary_lookup|google_translate|meaning_lookup_cancel/);
});

test("external popup renders loading spinner and Google Cloud Translation results", () => {
  assert.match(popup, /id="meaningLoading"/);
  assert.match(popup, /class="spinner"/);
  assert.match(popup, /function showLoading\(payload\)/);
  assert.match(popup, /payload\.phase === "loading"/);
  assert.match(popup, /showLoading\(payload\)/);
  assert.match(popup, /current\.source === "google_translate"/);
  assert.match(popup, /badge\.textContent = current\.model \|\| "Google Cloud Translation"/);
  assert.match(popup, /loading\.hidden = false/);
  assert.match(popup, /loading\.hidden = true/);
  assert.match(popup, /@keyframes meaning-spin/);
  assert.match(popup, /prefers-reduced-motion: reduce/);
  assert.match(popup, /Google Cloud Translation-assisted user suggestion/);
});

test("lookup order is local pack, shared cache, Google Translate, then existing AI source", () => {
  const start = rustMain.indexOf("async fn compute_definition(");
  const end = rustMain.indexOf("fn meaning_lookup_cancel(", start);
  assert.ok(start >= 0 && end > start);
  const fn = rustMain.slice(start, end);
  const local = fn.indexOf("dictionary.lookup(&query)");
  const shared = fn.indexOf("dictionary.shared_lookup(&query)");
  const google = fn.indexOf("google_translate::translate_from_app");
  const ai = fn.indexOf("assist::run_caret_ai(&app_for, &request)");
  assert.ok(local >= 0 && local < shared && shared < google && google < ai);
  // Privacy / secret / app gates and incognito apply before any network stage.
  assert.match(fn, /PrivacyPolicy::default\(\)/);
  assert.match(fn, /contains_secret\(&query\)/);
  assert.match(fn, /app_blocked\(Some\(owner_app_id\)\)/);
  const incognito = fn.indexOf("if incognito {");
  assert.ok(incognito >= 0 && incognito < google && incognito < ai);
  // Local hits return before any network call, and cancellation is checked
  // between each stage.
  assert.match(fn, /source: "local"\.into\(\)/);
  assert.match(fn, /source: "shared"\.into\(\)/);
  assert.ok(fn.indexOf("meaning_lookup_stale(generation)") < google);
  assert.ok(fn.lastIndexOf("meaning_lookup_stale(generation)") > ai);
  // A Google failure or empty response silently falls through to AI.
  assert.match(fn, /if let Ok\(Ok\(output\)\) = translated/);
  assert.match(fn, /source: "google_translate"\.into\(\)/);
  assert.match(fn, /model: output\.provider/);
  assert.doesNotMatch(fn, /TranslateError/);
  // AI stage uses the same existing source resolution as ghost/assistant.
  assert.match(fn, /assist_ai_source == "local"/);
  assert.match(fn, /load_ai_config\(app\)/);
  assert.match(fn, /assist::run_caret_ai/);
  assert.match(fn, /DICTIONARY_PROMPT/);
  assert.match(fn, /source: "ai"\.into\(\)/);
});

test("Google Cloud Translation settings UI is opt-in and wired to credential commands", () => {
  assert.match(index, /data-settings-target="google-translate"/);
  assert.match(index, /data-settings-panel="google-translate"/);
  assert.match(index, /id="googleTranslateEnabled" type="checkbox" \/>/);
  for (const id of [
    "googleTranslateSection",
    "googleTranslateEnabled",
    "googleTranslateEdition",
    "googleTranslateBasicFields",
    "googleTranslateAdvancedFields",
    "googleTranslateKey",
    "googleTranslateSaveKey",
    "googleTranslateRemoveKey",
    "googleTranslateKeyState",
    "googleTranslateProjectId",
    "googleTranslateImport",
    "googleTranslateRemoveServiceAccount",
    "googleTranslateServiceAccountState",
    "googleTranslateStatus",
  ]) {
    assert.match(index, new RegExp(`id="${id}"`));
  }
  assert.match(index, /<option value="basic">/);
  assert.match(index, /<option value="advanced">/);
  assert.match(index, /Windows Credential Manager/);
  assert.match(index, /DPAPI/);
  assert.match(index, /never included in backups or sync/);
  assert.match(main, /googleTranslateEnabled: boolean;/);
  assert.match(main, /googleTranslateEdition: "basic" \| "advanced";/);
  assert.match(main, /googleTranslateProjectId: string;/);
  assert.match(main, /googleTranslateEnabled: false,/);
  assert.match(main, /googleTranslateEdition: "basic",/);
  assert.match(main, /googleTranslateEnabled\.checked = Boolean\(settings\.googleTranslateEnabled\)/);
  assert.match(main, /googleTranslateEnabled: googleTranslateEnabled\.checked/);
  assert.match(main, /"google-translate": "google-translate"/);
  for (const cmd of [
    "google_translate_status",
    "google_translate_save_key",
    "google_translate_remove_key",
    "google_translate_pick_service_account",
    "google_translate_import_service_account",
    "google_translate_remove_service_account",
  ]) {
    assert.match(main, new RegExp(`"${cmd}"`));
    assert.match(rustMain, new RegExp(`fn ${cmd}\\(`));
    assert.match(rustMain, new RegExp(`${cmd},`));
  }
  // API keys never enter DesktopSettings or backup payloads.
  assert.doesNotMatch(main, /googleTranslateApiKey/);
  const snapshotStart = rustMain.indexOf("fn backup_settings_snapshot(");
  const snapshotEnd = rustMain.indexOf("fn merge_backup_settings(", snapshotStart);
  const snapshot = rustMain.slice(snapshotStart, snapshotEnd);
  assert.match(snapshot, /"googleTranslateEnabled"/);
  assert.match(snapshot, /"googleTranslateEdition"/);
  assert.match(snapshot, /"googleTranslateProjectId"/);
  assert.doesNotMatch(snapshot, /apiKey|api_key|privateKey|private_key|serviceAccount/i);
  // Opening Settings and the panel both refresh credential presence.
  assert.match(main, /void refreshGoogleTranslateStatus\(\);\s*void loadLearnedData\(\)/);
  assert.match(main, /panelKey === "google-translate"[\s\S]{0,120}refreshGoogleTranslateStatus/);
});

test("Google Cloud Translation client keeps secrets in headers/DPAPI and never logs them", () => {
  assert.match(translate, /const BASIC_URL: &str = "https:\/\/translation\.googleapis\.com\/language\/translate\/v2"/);
  assert.match(translate, /const ADVANCED_BASE: &str = "https:\/\/translation\.googleapis\.com\/v3\/projects"/);
  assert.match(translate, /const TOKEN_URL: &str = "https:\/\/oauth2\.googleapis\.com\/token"/);
  assert.match(translate, /const TRANSLATE_KEY_SERVICE: &str = "app\.lekhok\.desktop\.translate"/);
  assert.match(translate, /"x-goog-api-key"/);
  assert.match(translate, /format!\("Bearer \{token\}"\)/);
  assert.match(translate, /grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer/);
  assert.match(translate, /"alg": "RS256"/);
  assert.match(translate, /RsaPrivateKey::from_pkcs8_pem/);
  assert.match(translate, /DpapiProfileCipher\.encrypt/);
  assert.match(translate, /DpapiProfileCipher\.decrypt/);
  assert.match(translate, /keyring::Entry::new\(TRANSLATE_KEY_SERVICE/);
  assert.match(translate, /TOKEN_CACHE/);
  assert.match(translate, /clear_cached_token\(\)/);
  assert.match(translate, /valid_project_id/);
  assert.match(translate, /is_ascii_alphanumeric\(\)/);
  assert.match(translate, /fn target_language/);
  assert.match(translate, /"en"/);
  assert.match(translate, /"bn"/);
  assert.match(translate, /fn parse_and_save_service_account/);

  const production = translate.slice(0, translate.indexOf("#[cfg(test)]"));
  // Credentials go in headers and DPAPI-protected files, never query URLs,
  // plaintext files, logs or stored token files.
  assert.doesNotMatch(production, /\?key=/);
  assert.doesNotMatch(production, /token_uri/);
  assert.doesNotMatch(production, /println!|eprintln!|log::|dbg!/);
  assert.doesNotMatch(production, /token.*std::fs::write|std::fs::write.*token/);
  const saveStart = production.indexOf("fn save_service_account_credential(");
  const saveEnd = production.indexOf("fn load_service_account_credential(", saveStart);
  const saveFn = production.slice(saveStart, saveEnd);
  assert.ok(saveFn.indexOf("encrypt(&plain)") >= 0);
  assert.ok(saveFn.indexOf("fs::write") > saveFn.indexOf("encrypt(&plain)"));
  // Fixed token URL rather than attacker-controlled token_uri from JSON.
  assert.match(production, /translate_advanced_with_endpoints\([\s\S]*?TOKEN_URL/);
  assert.match(production, /load_service_account_credential\(app\)/);
  // Tests cover header-only key, v3 JWT token exchange, response parsing and
  // sanitized auth errors.
  const tests = translate.slice(translate.indexOf("#[cfg(test)]"));
  assert.match(tests, /basic_translation_uses_header_key_and_parses_response/);
  assert.match(tests, /basic_translation_maps_errors_without_leaking_key/);
  assert.match(tests, /advanced_translation_mints_token_and_calls_v3/);
  assert.match(tests, /service_account_jwt_is_rs256_with_expected_claims/);
  assert.match(tests, /assert!\(!request\.contains\("\?key="\)\)/);
  assert.match(tests, /secret-key-should-not-leak/);
  assert.match(tests, /assert!\(!error\.to_string\(\)\.contains\("secret-key-should-not-leak"\)\)/);
});
