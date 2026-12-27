import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const overlay = readFileSync(new URL("../web/assist.html", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const assistRust = readFileSync(new URL("../src-tauri/src/assist.rs", import.meta.url), "utf8");

test("assist overlay renders an inline faint ghost and a top-caret source badge", () => {
  for (const id of ["ghost", "text", "sourceBadge", "chips"]) {
    assert.match(overlay, new RegExp(`id="${id}"`));
  }
  assert.match(overlay, /GHOST_COLORS/);
  assert.match(overlay, /sourceKind\(payload\.source\)/);
  assert.match(overlay, /text\.style\.fontWeight = "400"/);
  assert.match(overlay, /var lineHeightValue = lineHeight \+ "px"/);
  assert.match(overlay, /ghost\.style\.lineHeight = lineHeightValue/);
  assert.match(overlay, /payload\.badgeLeft/);
  assert.match(overlay, /Number\(payload\.ghostWidth\)/);
  assert.match(overlay, /payload\.chips/);
  assert.match(overlay, /chip\.active/);
  assert.match(overlay, /"local-fix"/);
  assert.match(overlay, /"\[ " \+ \(chip\.label/);
  // The old inline source pill, alternate counter, key hint, and secondary
  // line are gone from the ghost so it matches the playground inline suffix.
  assert.doesNotMatch(overlay, /id="secondary"/);
  assert.doesNotMatch(overlay, /id="source"/);
  assert.doesNotMatch(overlay, /id="alt"/);
  assert.doesNotMatch(overlay, /id="key"/);
  // No fade-in animation or per-update opacity reset: updates replace the
  // ghost content once with stable geometry so rapid typing cannot blink.
  assert.doesNotMatch(overlay, /@keyframes ghost-in|animation:\s*ghost-in/);
  assert.match(overlay, /opacity:\s*var\(--ghost-opacity,\s*1\)/);
  assert.match(overlay, /lastPayloadKey/);
  assert.match(overlay, /lastChipsKey/);
  assert.match(overlay, /function visible\(\)/);
  assert.match(overlay, /if \(!visible\(\)\) return;/);
});

test("ghost colors are faint and regular weight in both overlay and playground", () => {
  assert.match(overlay, /rgba\(15, 23, 42, 0\.30\)/);
  assert.match(overlay, /rgba\(248, 250, 252, 0\.32\)/);
  for (const source of [overlay, main]) {
    assert.match(source, /rgba\(13, 148, 136, 0\.40\)/);
    assert.match(source, /rgba\(45, 212, 191, 0\.36\)/);
    assert.match(source, /rgba\(225, 29, 72, 0\.36\)/);
  }
  assert.match(styles, /\.ghost-suffix\s*\{[^}]*font-weight:\s*400/);
  assert.match(styles, /--ghost-color,\s*var\(--ghost\)/);
  assert.match(main, /applyGhostPreviewAppearance/);
  assert.match(main, /--ghost-color/);
  assert.match(main, /--ghost-strength/);
  assert.match(index, /Every palette is drawn as a faint/);
  assert.match(index, /class="toggle-row" hidden>\s*<input id="assistBold"/);
});

test("assist overlay avoids gradients and respects reduced motion", () => {
  assert.doesNotMatch(overlay, /gradient/i);
  assert.match(overlay, /prefers-reduced-motion: reduce/);
});

test("settings exposes auto AI grammar/typos and metadata-only diagnostics", () => {
  assert.doesNotMatch(index, /id="assistProofread"/);
  assert.match(index, /Use AI for continuations, grammar and typos/);
  assert.match(index, /id="assistDiagnosticsRefresh"/);
  assert.match(index, /id="assistDiagnostics"/);
  assert.match(main, /"assist_diagnostics"/);
  assert.doesNotMatch(main, /assistProofread/);
});

test("overlay uses a transparent undecorated shadowless window and top badge geometry", () => {
  assert.match(assistRust, /\.decorations\(false\)\s*\.shadow\(false\)\s*\.transparent\(true\)/);
  assert.match(assistRust, /fn source_badge_text/);
  assert.match(assistRust, /fn layout_source_badge_box/);
  assert.match(assistRust, /badge_left/);
  assert.match(assistRust, /badge_width/);
  assert.match(assistRust, /"AI"[\s\S]*"LOCAL"/);
});

test("host font size, line height and caret line box are measured per provider", () => {
  assert.match(assistRust, /fn uia_font_size_px/);
  assert.match(assistRust, /fn rect_scale/);
  assert.match(assistRust, /fn line_height_css/);
  assert.match(assistRust, /line_height_px/);
  assert.match(assistRust, /SCI_STYLEGETSIZE/);
  assert.match(assistRust, /SCI_STYLEGETSIZEFRACTIONAL/);
  assert.match(assistRust, /SCI_STYLEGETBOLD/);
  assert.match(assistRust, /SCI_GETSTYLEAT/);
  // The ghost anchors to the host caret/line top with the host line height;
  // no guessed baseline offset or fixed 1.8x line-height.
  assert.match(assistRust, /let mut y = caret\.top;/);
  assert.match(assistRust, /line_height_px: if shown\.font_style\.line_height_px > 0\.0/);
  assert.doesNotMatch(assistRust, /let mut y = \(caret\.bottom - font\.round\(\) as i32\)\.max\(0\)/);
});

test("local offers paint optimistically on first change and typo lookup is last-word only", () => {
  const assist = readFileSync(new URL("../src-tauri/src/assist.rs", import.meta.url), "utf8");
  const dictionary = readFileSync(new URL("../src-tauri/src/dictionary.rs", import.meta.url), "utf8");
  const lexicon = readFileSync(new URL("../../core/src/lexicon.rs", import.meta.url), "utf8");
  assert.match(assist, /Optimistic Tier 0/);
  assert.match(assist, /if missing \{/);
  assert.doesNotMatch(assist, /typing-quiet-wait/);
  assert.match(assist, /commit_shown_offer\(shown, &payload\);\s*if window_exists \{\s*\/\/ Install the hook/);
  assert.match(assist, /dictionary\.last_typo_fix\(line\)/);
  assert.match(assist, /Identical AI result: no DOM repaint\/payload churn/);
  assert.match(dictionary, /pub fn last_typo_fix/);
  assert.doesNotMatch(dictionary, /data: Option<Arc<DictionaryPackData>>/);
  assert.match(lexicon, /pub fn last_typo_fix/);
  assert.match(lexicon, /struct TypoCandidate/);
  assert.match(lexicon, /typo_memo/);
  assert.match(dictionary, /pub fn last_typo_fix/);
  assert.match(assist, /lekhok-ghost-local/);
  assert.match(assist, /fn local_job_fresh/);
  assert.match(assist, /LOCAL_CACHE_TTL/);
  assert.match(assist, /clear_shown_state_quiet/);
  assert.match(assist, /fn present_assist_payload/);
  assert.match(assist, /overlay_emit_skips/);
  assert.match(assist, /overlay_place_skips/);
  assert.match(assist, /finish_word_fix/);
});

test("assist overlay anchors external chips with UIA geometry and freezes pending AI", () => {
  // External chips use UIA text-range bounding rectangles, converted from
  // physical screen pixels with per-monitor clamping/lane stacking and a
  // caret/ghost fallback. No screenshot/OCR path is involved.
  assert.match(assistRust, /fn changed_span_chars/);
  assert.match(assistRust, /fn layout_chip_boxes/);
  assert.match(assistRust, /fn read_fix_span_rects/);
  assert.match(assistRust, /GetBoundingRectangles/);
  assert.match(assistRust, /MonitorFromPoint/);
  assert.match(assistRust, /display_work_area/);
  assert.match(assistRust, /window_rect/);
  assert.doesNotMatch(assistRust, /GetPixels|BitBlt|PrintWindow/);
  // Pending AI freezes the visible ghost/chips: no token-by-token draft,
  // final-only secondary slot, phase state machine and session-only cache.
  for (const phase of [
    "Idle",
    "LocalResolving",
    "LocalShown",
    "AiPending",
    "AiReady",
    "Accepted",
    "Dismissed",
  ]) {
    assert.match(assistRust, new RegExp(`GhostPhase::${phase}`));
  }
  assert.doesNotMatch(assistRust, /fn paint_partial|fn update_ai_draft|ai_draft/);
  assert.match(assistRust, /ghost_cache_put/);
  assert.match(assistRust, /ghost_cache_get/);
});

test("embedded WebView2 focus bridge, NBSP word ends and hex-digest context are guarded", () => {
  const assist = readFileSync(new URL("../src-tauri/src/assist.rs", import.meta.url), "utf8");
  const engine = readFileSync(new URL("../../core/src/engine.rs", import.meta.url), "utf8");
  const privacy = readFileSync(new URL("../../core/src/privacy.rs", import.meta.url), "utf8");
  assert.match(assist, /fn foreground_child_webview_pids/);
  assert.match(assist, /fn focused_webview_child/);
  assert.match(assist, /UIA_HasKeyboardFocusPropertyId/);
  assert.match(assist, /line_from_text_pattern\(&pattern, &app_id, &class_name, !used_webview\)/);
  assert.match(assist, /phonetic_offer_treats_browser_nbsp_as_a_finished_word_boundary/);
  assert.match(assist, /trim_end_matches\(char::is_whitespace\)/);
  assert.match(engine, /fn gate_local/);
  assert.match(engine, /contains_context_secret/);
  assert.match(privacy, /fn is_lower_hex_digest/);
  assert.match(privacy, /pub fn contains_context_secret/);
});

test("legacy Word 2007 reader is isolated, read-only and fail-closed", () => {
  const assist = readFileSync(new URL("../src-tauri/src/assist.rs", import.meta.url), "utf8");
  const word = readFileSync(new URL("../src-tauri/src/legacy_word.rs", import.meta.url), "utf8");
  assert.match(assist, /app_id\.eq_ignore_ascii_case\("winword"\)/);
  assert.match(assist, /class_name\.eq_ignore_ascii_case\("_WwG"\)/);
  assert.match(assist, /crate::legacy_word::read_focused\([\s\S]{0,120}fresh_legacy_word/);
  assert.match(assist, /fn read_focused_field_poll\(\)/);
  assert.match(word, /WORD_2007_VERSION/);
  assert.match(word, /OpusApp/);
  assert.match(word, /GetActiveObject/);
  assert.match(word, /WORD_READ_TIMEOUT/);
  assert.match(word, /WORD_POLL_INTERVAL/);
  assert.match(word, /DocumentBlocked/);
  assert.match(word, /WORD_MAIN_TEXT_STORY/);
  assert.match(word, /WORD_SELECTION_NORMAL/);
  assert.match(assist, /fn legacy_word_caret_surface\(/);
  assert.match(assist, /crate::legacy_word::read_metadata\(pid\)/);
  assert.match(assist, /crate::legacy_word::read_selection\(pid\)/);
  assert.match(assist, /crate::legacy_word::select_whole_field\(/);
  assert.match(assist, /fn read_menu_field\(\)[\s\S]{0,600}read_selection_field\(\)/);
  assert.match(assist, /fn ghost_model_chain\(/);
  assert.match(assist, /block_ai_ghost_all\(/);
  assert.match(word, /pub\(crate\) fn read_metadata\(/);
  assert.match(word, /pub\(crate\) fn read_selection\(/);
  assert.match(word, /pub\(crate\) fn select_whole_field\(/);
  const metadata = word.slice(
    word.indexOf("fn read_word_metadata_com("),
    word.indexOf("fn read_word_selection_com("),
  );
  assert.ok(metadata.length > 0, "metadata COM reader exists");
  assert.doesNotMatch(metadata, /range_text|prop_string|GetText/);
  assert.doesNotMatch(word, /trace\(|LEKHOK_ALLOW_INJECTED|SendInput|keybd_event/);
  assert.doesNotMatch(word, /SetWindowText|PrintWindow|BitBlt|GetPixels/);
});

test("assist overlay inline script parses", () => {
  const match = overlay.match(/<script>([\s\S]*?)<\/script>/);
  assert.ok(match, "inline script exists");
  assert.doesNotThrow(() => new Function(match[1]));
});
