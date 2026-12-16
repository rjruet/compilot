import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const overlay = readFileSync(new URL("../web/assist.html", import.meta.url), "utf8");
const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");

test("assist overlay renders source, secondary AI draft and fix states", () => {
  for (const id of [
    "ghost",
    "text",
    "source",
    "alt",
    "secondary",
    "secondarySource",
    "secondaryText",
  ]) {
    assert.match(overlay, new RegExp(`id="${id}"`));
  }
  assert.match(overlay, /payload\.secondary/);
  assert.match(overlay, /AI fix/);
  assert.match(overlay, /drafting…/);
  assert.match(overlay, /secondary\.dataset\.state/);
  assert.match(overlay, /SOURCES/);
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
  assert.match(overlay, /"local-fix"/);
  assert.match(overlay, /\[" \+ payload\.label/);
});

test("assist overlay inline script parses", () => {
  const match = overlay.match(/<script>([\s\S]*?)<\/script>/);
  assert.ok(match, "inline script exists");
  assert.doesNotThrow(() => new Function(match[1]));
});
