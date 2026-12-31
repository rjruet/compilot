import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const caret = readFileSync(new URL("../web/caret-menu.html", import.meta.url), "utf8");

test("editor renders square-bracket correction chips anchored above spans", () => {
  assert.match(index, /id="chipsLayer"/);
  assert.match(index, /id="chipsMirror"/);
  assert.match(styles, /\.correction-chip\s*\{/);
  assert.match(styles, /\.chips-mirror\s*\{/);
  assert.match(main, /\[ \$\{fix\.original\} → \$\{fix\.replacement\} \]/);
  assert.match(main, /chipsMirror/);
  assert.match(main, /correction-chip/);
  // Anchor directly above the corrected span (centered), stack overlapping
  // neighbors into lanes, and clamp inside the editor wrap.
  assert.match(main, /const center = rect\.left - wrapRect\.left \+ \(rect\.width \|\| 0\) \/ 2/);
  assert.match(main, /Math\.round\(center - width \/ 2\)/);
  assert.match(main, /button\.dataset\.lane = String\(lane\)/);
  assert.match(main, /wrap\.clientWidth - width - 2/);
  // Keep the current ghost/chips frozen while an AI fallback is pending for
  // the exact same text, then release on typing or completion.
  assert.match(main, /let inlineAiPendingValue: string \| null = null/);
  assert.match(main, /if \(inlineAiPendingValue !== null && inlineAiPendingValue === editor\.value\) \{\s*return;\s*\}/);
  assert.match(main, /inlineAiPendingValue = value;/);
  assert.match(main, /inlineAiPendingValue = null;/);
});

test("inline corrections are local-first with learned/grammar/typo/AI sources", () => {
  assert.match(main, /runLocalInline/);
  assert.match(main, /"inline_corrections"/);
  assert.match(main, /"record_correction"/);
  assert.match(main, /"inline_ai_assist"/);
  assert.match(main, /source === "learned"/);
  assert.match(main, /source === "ai"/);
  assert.match(main, /source === "grammar"/);
  assert.match(main, /mode === "grammar"/);
  assert.match(main, /mode === "typo"/);
  assert.match(main, /demoFieldKind !== "normal" && demoFieldKind !== "chat"/);
  assert.match(main, /assistIncognito/);
  assert.match(main, /if \(fix\.source !== "ai"\)/);
  assert.match(main, /INLINE_LOCAL_IDLE_MS = 80/);
  assert.match(main, /INLINE_AI_IDLE_MS = 600/);
  assert.match(main, /TYPING_QUIET_MS = 70/);
  assert.match(main, /split\(\/\\s\+\/\)\.length < 2/);
});

test("AI continuation is previewed only on the corrected text with no pending chips", () => {
  assert.match(main, /interface InlineAiAssist/);
  assert.match(main, /function aiAssistTail/);
  assert.match(main, /function syncAiContinuationGhost/);
  assert.match(main, /function aiContinuationSuffix/);
  // The AI ghost is derived from prefix + correctedTail, never the raw text.
  assert.match(main, /const correctedValue = `\$\{cache\.prefix\}\$\{cache\.correctedTail\}`;/);
  assert.match(main, /if \(editor\.value !== correctedValue\) return;/);
  assert.match(main, /if \(inlineCorrections\.length > 0\) return;/);
  // Local suggestions stay primary; AI continuation only when local has none.
  assert.match(main, /if \(!suggestion\) return aiContinuationSuffix\(\);/);
  // Accepting a chip re-evaluates the cached continuation for the corrected line.
  const acceptStart = main.indexOf("function acceptInlineCorrection");
  const acceptEnd = main.indexOf("async function runLocalInline", acceptStart);
  assert.match(main.slice(acceptStart, acceptEnd), /syncAiContinuationGhost\(\)/);
  // Typing clears both the ghost and the cached answer.
  const inputStart = main.indexOf('editor.addEventListener("input"');
  const inputEnd = main.indexOf('editor.addEventListener("scroll"', inputStart);
  const inputHandler = main.slice(inputStart, inputEnd);
  assert.match(inputHandler, /inlineAiGhost = null;/);
  assert.match(inputHandler, /inlineAiAssistCache = null;/);
  // Tab accepts the exact previewed AI suffix after chips and local ghost.
  const keydown = main.slice(main.indexOf('editor.addEventListener("keydown"'));
  const tab = keydown.indexOf('matchesShortcutAction("editor.accept", event)');
  const chips = keydown.indexOf("acceptInlineCorrection()", tab);
  const localGhost = keydown.indexOf("acceptSuggestion(false)", tab);
  const aiGhost = keydown.indexOf("acceptAiContinuation(aiSuffix)", tab);
  assert.ok(tab >= 0 && chips > tab && localGhost > chips && aiGhost > localGhost);
  assert.match(main, /function acceptAiContinuation/);
});

test("optional parallel proofread keeps local fixes primary and non-overlapping", () => {
  assert.match(index, /id="assistParallelProofread"/);
  assert.match(main, /assistParallelProofread: boolean/);
  assert.match(main, /assistParallelProofread: false/);
  assert.match(main, /assistParallelProofread\.checked = Boolean\(settings\.assistParallelProofread\)/);
  assert.match(main, /assistParallelProofread: assistParallelProofread\.checked/);
  assert.match(main, /inlineLocal\.length > 0 && !assistParallelProofread\.checked/);
  assert.match(main, /inlineLocal\.length === 0 \|\| assistParallelProofread\.checked/);
  // Local fixes are merged first and AI spans overlapping them are dropped.
  assert.match(main, /const merged = \[\.\.\.inlineLocal\]/);
  assert.match(main, /candidate\.start < item\.end && item\.start < candidate\.end/);
  assert.match(main, /Local fixes always stay first\/primary/);
});

test("Tab accepts one correction chip before any ghost suggestion", () => {
  const keydown = main.slice(main.indexOf('editor.addEventListener("keydown"'));
  const tabIndex = keydown.indexOf('matchesShortcutAction("editor.accept", event)');
  const chipIndex = keydown.indexOf("acceptInlineCorrection()", tabIndex);
  const ghostIndex = keydown.indexOf("acceptSuggestion(false)", tabIndex);
  assert.ok(tabIndex >= 0 && chipIndex > tabIndex && ghostIndex > chipIndex);
  assert.match(main, /acceptInlineCorrection\(target\?: InlineCorrection\)/);
  assert.match(main, /scheduleInlineCheck\(\)/);
  assert.match(main, /lekhok-inline-shortcut/);
});

test("caret popup keeps stable action keys and removes proofread mode", () => {
  assert.doesNotMatch(caret, /data-mode="proofread"/);
  assert.match(caret, /"menu"/);
  assert.match(caret, /Alt<\/kbd><kbd>↓<\/kbd> Action list/);
  assert.match(caret, /digit:/);
  assert.match(caret, /highlightMenuItem/);
  assert.match(caret, /caret_menu_list_open/);
  assert.match(caret, /charLimit/);
  assert.match(caret, /payload\.writable === true/);
  assert.match(caret, /read-only/);
});
