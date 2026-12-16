import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const toast = readFileSync(new URL("../web/issue-toast.html", import.meta.url), "utf8");

test("settings exposes manual and automatic update buttons", () => {
  assert.match(index, /id="updatesSection"/);
  assert.match(index, /id="updateNow"[^>]*>Update now</);
  assert.match(index, /id="updateAuto"[^>]*>Auto-update: Off</);
  assert.match(index, /id="updateStatus"/);
});

test("frontend wires update commands and status events", () => {
  for (const command of [
    "desktop_update_state",
    "desktop_update_now",
    "desktop_update_auto",
  ]) {
    assert.match(main, new RegExp(`"${command}"`));
  }
  assert.match(main, /"lekhok-update-status"/);
  assert.match(main, /updates: "update"/);
  assert.match(main, /SETTINGS_DEEP_LINKS/);
});

test("update notice opens the updates section", () => {
  assert.match(toast, /current\.action === "updates"/);
  assert.match(toast, /Lekhok update available/);
  assert.match(toast, /isUpdate \? "Update" : "Fix"/);
});
