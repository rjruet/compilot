import test from "node:test";
import assert from "node:assert/strict";

import { paintSample, shouldSample } from "../web/paint.js";

test("builds a keystroke-to-paint sample", () => {
  assert.deepEqual(paintSample(10, 12, 20), {
    keystrokeToPaintMs: 10,
    paintMs: 8,
  });
});

test("drops impossible or stale samples", () => {
  assert.equal(paintSample(21, 12, 20), null);
  assert.equal(paintSample(0, 10, 9), null);
  assert.equal(paintSample(0, 0, 5_001), null);
  assert.equal(paintSample(Number.NaN, 0, 1), null);
});

test("samples one in every eight paints", () => {
  assert.equal(shouldSample(1), false);
  assert.equal(shouldSample(7), false);
  assert.equal(shouldSample(8), true);
  assert.equal(shouldSample(16), true);
  assert.equal(shouldSample(8, 0), false);
});
