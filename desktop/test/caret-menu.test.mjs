import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const html = readFileSync(new URL("../web/caret-menu.html", import.meta.url), "utf8");

test("caret menu offers the single custom nine-action picker", () => {
  const modes = [
    "neutral",
    "friendly",
    "professional",
    "concise",
    "extend",
    "rephrase",
    "proofread",
    "summarize",
    "expand",
  ];
  for (const mode of modes) {
    assert.match(html, new RegExp(`data-mode="${mode}"`));
  }
  assert.doesNotMatch(html, /<select\b/i);
  assert.match(html, /aria-haspopup="listbox"/);
  assert.match(html, /id="modeMenu"/);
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

test("caret menu styles all three desktop themes", () => {
  assert.match(html, /:root\[data-theme="dark"\]/);
  assert.match(html, /:root\[data-theme="light"\]/);
  assert.match(html, /:root\[data-theme="colorful"\]/);
  assert.match(html, /root\.dataset\.theme/);
  assert.match(html, /setTheme\(payload\.theme\)/);
  assert.match(html, /--accent-text/);
});

test("caret menu script parses", () => {
  const match = html.match(/<script>([\s\S]*?)<\/script>/);
  assert.ok(match, "inline script exists");
  assert.doesNotThrow(() => new Function(match[1]));
});
