import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const mainRs = readFileSync(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
const composeRs = readFileSync(
  new URL("../src-tauri/src/compose_overlay.rs", import.meta.url),
  "utf8",
);
const inputRs = readFileSync(
  new URL("../src-tauri/src/keyboard_input.rs", import.meta.url),
  "utf8",
);
const assistRs = readFileSync(
  new URL("../src-tauri/src/assist.rs", import.meta.url),
  "utf8",
);
const capabilities = readFileSync(
  new URL("../src-tauri/capabilities/default.json", import.meta.url),
  "utf8",
);
const composeHtml = readFileSync(new URL("../web/compose.html", import.meta.url), "utf8");
const composeTs = readFileSync(new URL("../src/compose.ts", import.meta.url), "utf8");
const composeJs = readFileSync(new URL("../web/compose.js", import.meta.url), "utf8");
const policy = readFileSync(new URL("../../docs/POLICY.md", import.meta.url), "utf8");

test("caret-anchored compose overlay is non-activating, click-through and memory-only", () => {
  assert.match(capabilities, /"lekhok-compose"/);
  assert.match(mainRs, /mod compose_overlay;/);
  assert.match(mainRs, /compose_overlay::create_window\(/);
  assert.match(mainRs, /compose_overlay::compose_overlay_payload,/);
  assert.match(composeRs, /WebviewUrl::App\("compose\.html"\.into\(\)\)/);
  assert.match(composeRs, /"lekhok-compose"/);
  assert.match(composeRs, /\.transparent\(true\)/);
  assert.match(composeRs, /\.always_on_top\(true\)/);
  assert.match(composeRs, /\.skip_taskbar\(true\)/);
  assert.match(composeRs, /\.focused\(false\)/);
  assert.match(composeRs, /\.visible\(false\)/);
  assert.match(composeRs, /WS_EX_NOACTIVATE/);
  assert.match(composeRs, /WS_EX_TOOLWINDOW/);
  assert.match(composeRs, /WS_EX_APPWINDOW/);
  assert.match(composeRs, /set_ignore_cursor_events\(true\)/);
  assert.match(composeRs, /SW_SHOWNOACTIVATE/);
  assert.match(composeRs, /SW_HIDE/);
  assert.match(composeRs, /lekhok-compose-update/);
  assert.match(composeRs, /lekhok-compose-hide/);
  assert.match(composeRs, /WATCHDOG_POLL/);
  assert.match(composeRs, /gate_snapshot\(\)/);
  assert.match(composeRs, /discard_for_overlay/);
  assert.match(composeRs, /compose_caret_geometry/);
  assert.match(composeRs, /fn compute_placement/);
  assert.match(composeRs, /compose_work_area/);
  assert.doesNotMatch(composeRs, /record_keystroke|\/learn|learning::|console\.|https?:\/\//i);

  assert.match(inputRs, /crate::compose_overlay::preview\(/);
  assert.match(inputRs, /crate::compose_overlay::hide\(/);
  assert.match(inputRs, /discard_for_overlay/);
  assert.match(inputRs, /pub\(crate\) fn gate_snapshot/);
  assert.match(inputRs, /pub\(crate\) fn shutdown/);
  assert.match(mainRs, /fn desktop_quit\(app: tauri::AppHandle\)[\s\S]*keyboard_input::shutdown\(&app\)/);
  assert.match(mainRs, /"quit" => \{\s*keyboard_input::shutdown\(app\)/);
  assert.match(mainRs, /fn keyboard_insert_text\([\s\S]*keyboard_input::cancel\(&app\)/);

  assert.match(assistRs, /struct ComposeCaretGeometry/);
  assert.match(assistRs, /pub\(crate\) fn compose_caret_geometry/);
  assert.match(assistRs, /CurrentIsPassword/);
  assert.match(assistRs, /compose_work_area/);
  assert.match(policy, /caret-anchored|composition overlay|caret-anchored live composition|caret.*overlay/i);

  assert.match(composeHtml, /href="styles\.css"/);
  assert.match(composeHtml, /src="compose\.js"/);
  assert.match(composeHtml, /id="composeText"/);
  assert.doesNotMatch(composeHtml, /<(button|input|textarea|select)\b|tabindex=/i);
  assert.match(composeHtml, /prefers-reduced-motion/);
  assert.match(composeTs, /lekhok-compose-update/);
  assert.match(composeTs, /lekhok-compose-hide/);
  assert.match(composeTs, /lekhok-theme/);
  assert.match(composeTs, /compose_overlay_payload/);
  assert.match(composeTs, /export \{\};/);
  assert.match(composeJs, /lekhok-compose-update/);
  assert.doesNotMatch(composeTs, /fetch\(|XMLHttpRequest|https?:\/\/|localStorage|sessionStorage|console\.|record_keystroke|\/learn|learning::/i);
});
