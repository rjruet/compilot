import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");

test("typing hides stale visuals and never runs prediction or layout work synchronously", () => {
  const inputStart = main.indexOf('editor.addEventListener("input"');
  const inputEnd = main.indexOf('editor.addEventListener("scroll"', inputStart);
  const inputHandler = main.slice(inputStart, inputEnd);
  assert.ok(inputStart >= 0 && inputEnd > inputStart);
  assert.match(inputHandler, /dismissSuggestionImmediately\(\)/);
  assert.match(inputHandler, /scheduleRefresh\(\)/);
  assert.doesNotMatch(inputHandler, /scheduleRefresh\(true\)/);
  assert.doesNotMatch(inputHandler, /renderGhost\(\)/);
  assert.doesNotMatch(inputHandler, /renderInlineChips\(\)/);
  assert.doesNotMatch(inputHandler, /getBoundingClientRect/);
  assert.match(main, /function dismissSuggestionImmediately/);
  assert.match(main, /refreshSeq \+= 1/);
  assert.match(main, /ghostContent\.replaceChildren\(\)/);
});

test("keyup only refreshes for caret navigation when text did not change", () => {
  const keyupStart = main.indexOf('editor.addEventListener("keyup"');
  const keyupEnd = main.indexOf('editor.addEventListener("compositionstart"', keyupStart);
  const handler = main.slice(keyupStart, keyupEnd);
  assert.match(handler, /"ArrowLeft"/);
  assert.match(handler, /"Home"/);
  assert.match(handler, /editor\.value !== keydownValue/);
  assert.doesNotMatch(handler, /scheduleRefresh\(true\)/);
  assert.doesNotMatch(handler, /renderGhost/);
  // The old blanket keyup loop must be gone.
  assert.doesNotMatch(main, /for \(const eventName of \["click", "keyup"\]/);
});

test("prediction is coalesced, stale-guarded and idle-gated", () => {
  assert.match(main, /let refreshInFlight = false;/);
  assert.match(main, /let refreshQueued = false;/);
  assert.match(main, /if \(refreshInFlight\) \{\s*refreshQueued = true;\s*return;/);
  assert.match(main, /seq !== refreshSeq/);
  assert.match(main, /editor\.value !== value/);
  assert.match(main, /editor\.selectionStart !== caret/);
  assert.match(main, /document\.activeElement !== editor/);
  assert.match(main, /const TYPING_QUIET_MS = 70;/);
  assert.match(main, /Math\.max\(base, TYPING_QUIET_MS\)/);
});

test("composition, idle timers and AI checks cannot interrupt typing", () => {
  assert.match(main, /let compositionActive = false;/);
  assert.match(main, /"compositionstart"/);
  assert.match(main, /"compositionend"/);
  assert.match(main, /if \(compositionActive \|\| document\.hidden\) return;/);
  assert.match(main, /function scheduleAutoAiInline/);
  assert.match(main, /if \(inlineLocal\.length > 0 && !assistParallelProofread\.checked\) return;/);
  assert.match(main, /if \(editor\.value !== value \|\| document\.activeElement !== editor\) return;/);
  assert.match(main, /const INLINE_LOCAL_IDLE_MS = 80;/);
  assert.match(main, /const INLINE_AI_IDLE_MS = 1800;/);
  // Local timer callback must verify focus/hidden/composition before invoking.
  const scheduleInlineStart = main.indexOf("function scheduleInlineCheck");
  const scheduleInlineEnd = main.indexOf("async function runExplicitInline", scheduleInlineStart);
  const scheduleInline = main.slice(scheduleInlineStart, scheduleInlineEnd);
  assert.doesNotMatch(scheduleInline, /inlineAiTimer = window\.setTimeout/);
  assert.match(scheduleInline, /document\.hidden \|\| compositionActive/);
  assert.match(scheduleInline, /document\.activeElement !== editor/);
  // AI waits for the local result; default local-first skips AI while local
  // fixes exist, and opt-in parallel still keeps local fixes primary.
  const localStart = main.indexOf("async function runLocalInline");
  const localEnd = main.indexOf("interface TextToken", localStart);
  const local = main.slice(localStart, localEnd);
  assert.match(local, /scheduleAutoAiInline\(value\)/);
  assert.match(local, /if \(mode === undefined\)/);
});

test("scroll rendering is animation-frame throttled and ghost rendering is cached", () => {
  assert.match(main, /let scrollRenderQueued = false;/);
  assert.match(main, /if \(scrollRenderQueued\) return;/);
  assert.match(main, /window\.requestAnimationFrame\(\(\) => \{\s*scrollRenderQueued = false;/);
  assert.match(main, /const key = suffix\s*\? `\$\{editor\.value\}\\u0000\$\{suffix\}\\u0000\$\{editor\.scrollTop\}`\s*: "";/);
  assert.match(main, /if \(key === ghostRenderKey\) return;/);
  assert.match(main, /let inlineChipsMounted = false;/);
  assert.match(main, /if \(!inlineChipsMounted && !hadState\) return;/);
});

test("correction priority is typo then grammar/punctuation then AI then ghost", () => {
  assert.match(main, /function inlineCorrectionRank/);
  assert.match(
    main,
    /fix\.source === "learned" \|\|\s*fix\.source === "typo" \|\|\s*fix\.source === "dictionary"\s*\)\s*\{\s*return 0;\s*\}\s*if \(fix\.source === "grammar"\) return 1;\s*if \(fix\.source === "ai"\) return 2;/,
  );
  assert.match(main, /function nextInlineCorrection/);
  assert.match(main, /const fix = target \?\? nextInlineCorrection\(\);/);
  assert.match(main, /inlineCorrectionRank\(fix\) < inlineCorrectionRank\(best\)/);
  // Remaining chips shift so repeated Tab accepts one-by-one immediately.
  assert.match(main, /const delta = codePoints\(fix\.replacement\)\.length - \(fix\.end - fix\.start\);/);
  assert.match(main, /item\.start >= fix\.end/);
  assert.match(main, /renderInlineChips\(\);\s*scheduleInlineCheck\(\);\s*scheduleRefresh\(\);/);
  // Tab accepts chips before ghost suggestion.
  const keydownStart = main.indexOf('editor.addEventListener("keydown"');
  const keydown = main.slice(keydownStart, main.indexOf('editor.addEventListener("keyup"', keydownStart));
  const tabStart = keydown.indexOf('matchesShortcutAction("editor.accept", event)');
  const chipAccept = keydown.indexOf("acceptInlineCorrection()", tabStart);
  const ghostAccept = keydown.indexOf("acceptSuggestion(false)", tabStart);
  assert.ok(tabStart >= 0 && chipAccept > tabStart && ghostAccept > chipAccept);
});

test("existing editor UI ids remain intact for the shortcuts and chips", () => {
  for (const id of ["editor", "ghostContent", "chipsLayer", "chipsMirror", "suggestionBar", "alternatives"]) {
    assert.match(index, new RegExp(`id="${id}"`));
  }
  assert.match(styles, /\.correction-chip/);
  assert.match(styles, /\.ghost-suffix/);
});
