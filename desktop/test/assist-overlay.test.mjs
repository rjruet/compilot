import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const overlay = readFileSync(new URL("../web/assist.html", import.meta.url), "utf8");
const assistRust = readFileSync(new URL("../src-tauri/src/assist.rs", import.meta.url), "utf8");
const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");

test("assist overlay renders source, final secondary AI alternate and fix states", () => {
  for (const id of [
    "ghost",
    "text",
    "source",
    "alt",
    "secondary",
    "secondarySource",
    "secondaryText",
    "chips",
  ]) {
    assert.match(overlay, new RegExp(`id="${id}"`));
  }
  assert.match(overlay, /payload\.secondary/);
  assert.match(overlay, /AI fix/);
  assert.doesNotMatch(overlay, /drafting…/);
  assert.match(overlay, /secondary\.dataset\.state/);
  assert.match(overlay, /SOURCES/);
  assert.match(overlay, /payload\.chips/);
  assert.match(overlay, /chip\.active/);
  assert.match(overlay, /Number\(payload\.ghostWidth\)/);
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

test("assist overlay inline script parses", () => {
  const match = overlay.match(/<script>([\s\S]*?)<\/script>/);
  assert.ok(match, "inline script exists");
  assert.doesNotThrow(() => new Function(match[1]));
});
