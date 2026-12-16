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
});

test("inline corrections are local-first with learned/grammar/typo/AI sources", () => {
  assert.match(main, /runLocalInline/);
  assert.match(main, /"inline_corrections"/);
  assert.match(main, /"record_correction"/);
  assert.match(main, /"inline_ai_grammar"/);
  assert.match(main, /source === "learned"/);
  assert.match(main, /source === "ai"/);
  assert.match(main, /source === "grammar"/);
  assert.match(main, /mode === "grammar"/);
  assert.match(main, /mode === "typo"/);
  assert.match(main, /demoFieldKind !== "normal" && demoFieldKind !== "chat"/);
  assert.match(main, /assistIncognito/);
  assert.match(main, /if \(fix\.source !== "ai"\)/);
  assert.match(main, /INLINE_LOCAL_IDLE_MS = 300/);
  assert.match(main, /INLINE_AI_IDLE_MS = 1800/);
  assert.match(main, /TYPING_QUIET_MS = 70/);
  assert.match(main, /split\(\/\\s\+\/\)\.length < 2/);
});

test("Tab accepts one correction chip before any ghost suggestion", () => {
  const keydown = main.slice(main.indexOf('editor.addEventListener("keydown"'));
  const tabIndex = keydown.indexOf('event.key === "Tab"');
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
  assert.match(caret, /payload\.writable !== false/);
  assert.match(caret, /read-only/);
});
