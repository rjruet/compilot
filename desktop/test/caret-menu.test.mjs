import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const html = readFileSync(new URL("../web/caret-menu.html", import.meta.url), "utf8");

test("caret menu offers the single custom ten-action picker without proofread", () => {
  const modes = [
    "neutral",
    "friendly",
    "professional",
    "concise",
    "extend",
    "rephrase",
    "summarize",
    "expand",
    "reply",
    "new",
  ];
  for (const mode of modes) {
    assert.match(html, new RegExp(`data-mode="${mode}"`));
  }
  assert.match(html, /data-mode="reply"[^>]*data-key="9"/);
  assert.match(html, /data-mode="new"[^>]*data-key="0"/);
  assert.doesNotMatch(html, /data-mode="proofread"/);
  assert.doesNotMatch(html, /<select\b/i);
  assert.match(html, /aria-haspopup="listbox"/);
  assert.match(html, /id="modeMenu"/);
});

test("caret menu offers Reply and New with a bounded New prompt field", () => {
  assert.match(html, /id="promptRow"/);
  assert.match(html, /id="promptInput"/);
  assert.match(html, /maxlength="2000"/);
  assert.match(html, /caret_menu_prompt_editing/);
  assert.match(html, /promptInput\.addEventListener\("mousedown"/);
  assert.match(html, /prompt: selected === "new" \? prompt : null/);
  assert.match(html, /Write a prompt for the new text\./);
  assert.match(html, /copyOnlyHint/);
  assert.match(html, /promptMissing/);
  assert.match(html, /Drafting a reply…/);
  assert.match(html, /Drafting new text…/);
});

test("caret menu exposes stable keyboard shortcuts and the character limit", () => {
  assert.match(html, /data-key="1"/);
  assert.match(html, /data-key="8"/);
  assert.match(html, /data-key="9"/);
  assert.match(html, /data-key="0"/);
  assert.match(html, /Alt<\/kbd><kbd>↓<\/kbd> Action list/);
  assert.match(html, /highlightMenuItem/);
  assert.match(html, /caret_menu_list_open/);
  assert.match(html, /charLimit/);
  assert.match(html, /payload\.writable === true/);
  assert.match(html, /surfaceWritable = writable/);
  assert.match(html, /readOnlyNeedsSelection/);
  assert.match(html, /This view is read-only\. Select text to use actions, then copy the result\./);
  assert.match(html, /Read-only selection — Copy the result\. Apply is disabled\./);
  assert.match(html, /read-only/);
});

test("caret menu previews before Apply and exposes Copy", () => {
  for (const id of ["run", "apply", "copy", "close", "resultEmpty", "resultBody"]) {
    assert.match(html, new RegExp(`id="${id}"`));
  }
  for (const command of ["caret_run", "caret_apply", "caret_copy", "caret_close"]) {
    assert.match(html, new RegExp(`"${command}"`));
  }
  assert.match(html, /Nothing changes in your app until you Apply\./);
});

test("caret menu keeps fields without a safe write path Copy-only", () => {
  assert.match(html, /canApply = payload\.canApply !== false/);
  assert.match(html, /apply\.disabled = running \|\| !hasResult \|\| !canApply/);
  assert.match(html, /Copy only — this field can't be edited safely\./);
});

test("caret menu styles all three desktop themes", () => {
  assert.match(html, /:root\[data-theme="dark"\]/);
  assert.match(html, /:root\[data-theme="light"\]/);
  assert.match(html, /:root\[data-theme="colorful"\]/);
  assert.match(html, /root\.dataset\.theme/);
  assert.match(html, /setTheme\(payload\.theme\)/);
  assert.match(html, /--accent-text/);
});

test("caret menu shows whole-field scope and a polished working/result state", () => {
  for (const id of [
    "resultCount",
    "workingLabel",
    "resultRunning",
    "resultEmpty",
    "resultBody",
  ]) {
    assert.match(html, new RegExp(`id="${id}"`));
  }
  assert.match(html, /Entire field/);
  assert.match(html, /Selection/);
  assert.match(html, /fieldTooLong/);
  assert.match(html, /fieldReady/);
  assert.match(html, /fieldChars/);
  assert.match(html, /result\.classList\.add\("has-result"\)/);
  assert.match(html, /resultCount\.textContent/);
  assert.match(html, /thinking-orb/);
  assert.match(html, /thinking-bars/);
  assert.match(html, /@keyframes panel-enter/);
  assert.match(html, /@keyframes result-enter/);
  assert.match(html, /@keyframes orb-breathe/);
  assert.match(html, /@keyframes bar-wave/);
  assert.match(html, /lekhok-caret-menu-reveal/);
  assert.match(html, /replayOpenAnimation/);
  assert.match(html, /prefers-reduced-motion: reduce/);
});

test("caret menu script parses", () => {
  const match = html.match(/<script>([\s\S]*?)<\/script>/);
  assert.ok(match, "inline script exists");
  assert.doesNotThrow(() => new Function(match[1]));
});
