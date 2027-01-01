import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const mainRs = readFileSync(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
const composeRs = readFileSync(
  new URL("../src-tauri/src/compose_overlay.rs", import.meta.url),
  "utf8",
);
const suggestRs = readFileSync(
  new URL("../src-tauri/src/compose_suggest.rs", import.meta.url),
  "utf8",
);
const inputRs = readFileSync(
  new URL("../src-tauri/src/keyboard_input.rs", import.meta.url),
  "utf8",
);
const assistRs = readFileSync(
  new URL("../src-tauri/src/assist.rs", import.meta.url),
  "utf8",
);
const capabilities = readFileSync(
  new URL("../src-tauri/capabilities/default.json", import.meta.url),
  "utf8",
);
const composeHtml = readFileSync(new URL("../web/compose.html", import.meta.url), "utf8");
const composeTs = readFileSync(new URL("../src/compose.ts", import.meta.url), "utf8");
const composeJs = readFileSync(new URL("../web/compose.js", import.meta.url), "utf8");
const policy = readFileSync(new URL("../../docs/POLICY.md", import.meta.url), "utf8");

test("caret-anchored compose overlay is non-activating, click-through and memory-only", () => {
  assert.match(capabilities, /"lekhok-compose"/);
  assert.match(mainRs, /mod compose_overlay;/);
  assert.match(mainRs, /mod compose_suggest;/);
  assert.match(mainRs, /compose_overlay::create_window\(/);
  assert.match(mainRs, /compose_overlay::compose_overlay_payload,/);
  assert.match(composeRs, /WebviewUrl::App\("compose\.html"\.into\(\)\)/);
  assert.match(composeRs, /"lekhok-compose"/);
  assert.match(composeRs, /\.transparent\(true\)/);
  assert.match(composeRs, /\.always_on_top\(true\)/);
  assert.match(composeRs, /\.skip_taskbar\(true\)/);
  assert.match(composeRs, /\.focused\(false\)/);
  assert.match(composeRs, /\.visible\(false\)/);
  assert.match(composeRs, /WS_EX_NOACTIVATE/);
  assert.match(composeRs, /WS_EX_TOOLWINDOW/);
  assert.match(composeRs, /WS_EX_APPWINDOW/);
  assert.match(composeRs, /set_ignore_cursor_events\(true\)/);
  assert.match(composeRs, /SW_SHOWNOACTIVATE/);
  assert.match(composeRs, /SW_HIDE/);
  assert.match(composeRs, /lekhok-compose-update/);
  assert.match(composeRs, /lekhok-compose-hide/);
  assert.match(composeRs, /WATCHDOG_POLL/);
  assert.match(composeRs, /gate_snapshot\(\)/);
  assert.match(composeRs, /discard_for_overlay/);
  assert.match(composeRs, /compose_caret_geometry/);
  assert.match(composeRs, /fn compute_placement/);
  assert.match(composeRs, /compose_work_area/);
  assert.match(composeRs, /fn compose_height/);
  assert.match(composeRs, /"chips"/);
  assert.match(composeRs, /"number": index \+ 1/);
  assert.match(composeRs, /"selected"/);
  assert.doesNotMatch(composeRs, /record_keystroke|\/learn|learning::|console\.|https?:\/\//i);

  assert.match(inputRs, /crate::compose_suggest::update_preview\(/);
  assert.match(inputRs, /crate::compose_suggest::clear\(/);
  assert.doesNotMatch(inputRs, /crate::compose_overlay::(preview|hide)\(/);
  assert.match(inputRs, /discard_for_overlay/);
  assert.match(inputRs, /pub\(crate\) fn gate_snapshot/);
  assert.match(inputRs, /pub\(crate\) fn shutdown/);
  assert.match(inputRs, /selected_text_for/);
  assert.match(inputRs, /numbered_text_for/);
  assert.match(inputRs, /compose_number_slot/);
  assert.match(inputRs, /bind_compose_accept/);
  assert.match(inputRs, /compose_accept_matches/);
  assert.match(inputRs, /Plain Space always keeps the existing raw-preview commit/);
  assert.match(inputRs, /ComposeKey::ArrowLeft/);
  assert.match(inputRs, /ComposeKey::ArrowRight/);
  assert.match(inputRs, /ComposeSelection/);
  assert.doesNotMatch(inputRs, /crate::compose_overlay::preview\(/);
  assert.match(mainRs, /fn desktop_quit\(app: tauri::AppHandle\)[\s\S]*keyboard_input::shutdown\(&app\)/);
  assert.match(mainRs, /"quit" => \{\s*keyboard_input::shutdown\(app\)/);
  assert.match(mainRs, /fn keyboard_insert_text\([\s\S]*keyboard_input::cancel\(&app\)/);

  assert.match(assistRs, /struct ComposeCaretGeometry/);
  assert.match(assistRs, /pub\(crate\) fn compose_caret_geometry/);
  assert.match(assistRs, /pub\(crate\) struct ComposeFieldContext/);
  assert.match(assistRs, /pub\(crate\) fn compose_field_context/);
  assert.match(assistRs, /pub\(crate\) fn compose_ai_suggestion/);
  assert.match(assistRs, /CurrentIsPassword/);
  assert.match(assistRs, /compose_work_area/);
  assert.match(assistRs, /compose_ai_chip_from_answer/);
  assert.match(policy, /caret-anchored|composition overlay|caret-anchored live composition|caret.*overlay/i);

  assert.match(composeHtml, /href="styles\.css"/);
  assert.match(composeHtml, /src="compose\.js"/);
  assert.match(composeHtml, /id="composeText"/);
  assert.match(composeHtml, /id="composeChips"/);
  assert.doesNotMatch(composeHtml, /<(button|input|textarea|select)\b|tabindex=/i);
  assert.match(composeHtml, /prefers-reduced-motion/);
  assert.match(composeTs, /lekhok-compose-update/);
  assert.match(composeTs, /lekhok-compose-hide/);
  assert.match(composeTs, /lekhok-theme/);
  assert.match(composeTs, /compose_overlay_payload/);
  assert.match(composeTs, /renderChips/);
  assert.match(composeTs, /compose-chip-number/);
  assert.match(composeTs, /chip\.number/);
  assert.match(composeTs, /row\.append\(number, source, text\)/);
  assert.match(composeHtml, /\.compose-chip-number/);
  assert.match(composeTs, /payload\.chips/);
  assert.match(composeTs, /textContent/);
  assert.match(composeTs, /export \{\};/);
  assert.match(composeJs, /lekhok-compose-update/);
  assert.match(composeJs, /compose-chips|renderChips/);
  assert.doesNotMatch(composeTs, /innerHTML|fetch\(|XMLHttpRequest|https?:\/\/|localStorage|sessionStorage|console\.|record_keystroke|\/learn|learning::/i);
});

test("compose suggestion chips are local-first with gated AI after pause", () => {
  assert.match(suggestRs, /MAX_CHIPS/);
  assert.match(suggestRs, /compose_suffix_safe/);
  assert.match(suggestRs, /build_local_chips_with/);
  assert.match(suggestRs, /SuggestionKind::WordCompletion/);
  assert.match(suggestRs, /source: "local"/);
  assert.match(suggestRs, /kind: "completion"/);
  assert.match(suggestRs, /kind: "continuation"/);
  assert.match(suggestRs, /append_ai_chip/);
  assert.match(suggestRs, /assist::compose_ai_enabled/);
  assert.match(suggestRs, /assist::compose_ai_delay/);
  assert.match(suggestRs, /assist::compose_ai_suggestion/);
  assert.match(suggestRs, /assist::compose_field_context/);
  assert.match(suggestRs, /assist::compose_target_allowed/);
  assert.match(suggestRs, /selected_text_for/);
  assert.match(suggestRs, /numbered_text_for/);
  assert.match(suggestRs, /cycle_for/);
  assert.match(suggestRs, /preview_is_current/);
  assert.match(suggestRs, /lekhok-compose-suggest/);
  assert.match(suggestRs, /lekhok-compose-ai/);
  assert.doesNotMatch(suggestRs, /std::fs|record_keystroke|learning::|console\.|https?:\/\//i);
  assert.doesNotMatch(suggestRs, /compose_overlay::preview\(/);

  assert.match(assistRs, /pub\(crate\) fn compose_chips_enabled/);
  assert.match(assistRs, /pub\(crate\) fn compose_ai_enabled/);
  assert.match(assistRs, /pub\(crate\) fn compose_ai_delay/);
  assert.match(assistRs, /pub\(crate\) fn compose_target_allowed/);
  assert.match(assistRs, /if !context\.writable \|\| context\.field_kind\.is_sensitive\(\)/);
  assert.match(assistRs, /EXPLICIT_AI_ACTIVE/);
  assert.match(assistRs, /incognito/);
  assert.match(assistRs, /cancel\.load\(Ordering::SeqCst\)/);
  assert.doesNotMatch(assistRs.slice(assistRs.indexOf("pub(crate) struct ComposeFieldContext"), assistRs.indexOf("fn text_pattern_caret_rect(")), /std::fs|record_keystroke|println!|console\./i);
});

test("compose chip policy covers exact visible selection, bounded context and gating", () => {
  assert.match(policy, /suggestion chip|suggestion chips/i);
  assert.match(policy, /bounded.*(context|focus)/i);
  assert.match(policy, /preview-only fallback/i);
  assert.match(policy, /Shift\+Space/);
  assert.match(policy, /number keys 1.{0,4}4|numbered/i);
  assert.match(policy, /plain Space|raw-preview|raw preview/i);
  assert.match(policy, /shortcut list|Keyboard shortcuts/i);
  assert.match(policy, /never.*model.*keystroke|keystroke.*never.*model|off the keystroke|keystroke thread/i);
  assert.match(policy, /no extra field read/i);
  assert.match(policy, /quiet[- ]pause|quiet pause/i);
});
