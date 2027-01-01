import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const coreRs = readFileSync(
  new URL("../../core/src/auto_layout.rs", import.meta.url),
  "utf8",
);
const coreLibRs = readFileSync(
  new URL("../../core/src/lib.rs", import.meta.url),
  "utf8",
);
const layoutRs = readFileSync(
  new URL("../../core/src/layout.rs", import.meta.url),
  "utf8",
);
const mainRs = readFileSync(
  new URL("../src-tauri/src/main.rs", import.meta.url),
  "utf8",
);
const inputRs = readFileSync(
  new URL("../src-tauri/src/keyboard_input.rs", import.meta.url),
  "utf8",
);
const composeRs = readFileSync(
  new URL("../src-tauri/src/compose_overlay.rs", import.meta.url),
  "utf8",
);
const mainTs = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const barTs = readFileSync(new URL("../src/bar.ts", import.meta.url), "utf8");
const keyboardTs = readFileSync(
  new URL("../src/keyboard.ts", import.meta.url),
  "utf8",
);
const indexHtml = readFileSync(
  new URL("../web/index.html", import.meta.url),
  "utf8",
);
const barHtml = readFileSync(new URL("../web/bar.html", import.meta.url), "utf8");
const keyboardHtml = readFileSync(
  new URL("../web/keyboard.html", import.meta.url),
  "utf8",
);
const composeHtml = readFileSync(
  new URL("../web/compose.html", import.meta.url),
  "utf8",
);
const composeTs = readFileSync(
  new URL("../src/compose.ts", import.meta.url),
  "utf8",
);
const policy = readFileSync(
  new URL("../../docs/POLICY.md", import.meta.url),
  "utf8",
);

test("auto layout is an explicit local-only shared core detector", () => {
  assert.match(coreLibRs, /pub mod auto_layout;/);
  assert.match(coreRs, /pub struct AutoLayoutState/);
  assert.match(coreRs, /pub enum Board/);
  assert.match(coreRs, /AutoSnapshot/);
  assert.match(coreRs, /translit::transliterate/);
  assert.match(coreRs, /layout::old::render_keystrokes/);
  assert.match(coreRs, /MAX_AUTO_STROKES/);
  assert.match(coreRs, /Confidence::Low/);
  assert.match(coreRs, /ambiguous/);
  assert.match(coreRs, /fn badge/);
  assert.doesNotMatch(
    coreRs,
    /std::fs|std::net|reqwest|ureq|sqlite|localStorage|console\.|record_keystroke|learning::|println!/i,
  );
});

test("Auto is the single opt-in automatic layout mode across settings, bar, editor and keyboard", () => {
  assert.doesNotMatch(
    mainRs,
    /auto_layout: bool|fn apply_auto_layout|"auto-layout"|lekhok-auto-layout/,
  );
  assert.match(mainRs, /fn desktop_auto_layout\(/);
  assert.match(inputRs, /KeyboardLayout::Auto|Auto,/);
  assert.match(inputRs, /"auto" => Self::Auto/);
  assert.match(inputRs, /AutoLayoutState/);
  assert.match(inputRs, /preview_update_auto/);
  assert.doesNotMatch(inputRs, /lekhok-auto-layout|Auto layout/);
  assert.match(composeRs, /"board"/);
  assert.match(composeHtml, /id="composeBoard"/);
  assert.match(composeTs, /payload\.board/);
  assert.doesNotMatch(indexHtml, /id="autoLayoutEnabled"|Auto layout/);
  assert.match(indexHtml, /id="autoLayoutBadge"/);
  assert.doesNotMatch(
    mainTs,
    /autoLayoutEnabled|desktopSettings\.autoLayout|"auto-layout"|lekhok-auto-layout|Auto layout/,
  );
  assert.match(mainTs, /suggestionLanguage === "auto"/);
  assert.match(mainTs, /desktop_auto_layout/);
  assert.match(mainTs, /tryAutoLayoutKey/);
  assert.match(barHtml, /<option value="auto">Auto<\/option>/);
  assert.doesNotMatch(barHtml, /auto-layout|Auto layout/);
  assert.doesNotMatch(barTs, /autoLayout|auto-layout|lekhok-auto-layout|Auto layout/);
  assert.match(barTs, /payload\.board/);
  assert.match(keyboardTs, /desktop_auto_layout/);
  assert.match(keyboardTs, /autoKeys/);
  assert.match(keyboardTs, /suggestionLanguage === "auto"/);
  assert.doesNotMatch(keyboardTs, /autoLayout|auto-layout|lekhok-auto-layout|Auto layout/);
});

test("Auto policy is recorded as visible fail-closed and time-bound", () => {
  assert.match(policy, /Auto is selected/);
  assert.match(policy, /B\.3 Temporary Auto-mode hook/);
  assert.match(policy, /merge\s+its\s+setup\s+into\s+\*\*Auto\*\*/);
  assert.match(policy, /Auto is a distinct explicit picker option/);
  assert.match(policy, /Do not switch language\s+silently/);
  assert.match(policy, /preview[\s\S]{0,80}commit contract|commit contract/i);
  assert.match(policy, /expiry:\*\*\s+2027-06-30/i);
  assert.match(policy, /never logs, learns[\s\S]{0,30}persists/);
  assert.match(policy, /sensitive|password/i);
  assert.doesNotMatch(policy, /Auto layout|Auto-layout/);
});

test("auto layout hook is bounded and never persists content", () => {
  assert.match(inputRs, /clear_auto_session/);
  assert.match(inputRs, /auto\.clear_word\(\)/);
  assert.match(inputRs, /AutoSnapshot/);
  assert.match(inputRs, /board: Option<String>/);
  assert.match(inputRs, /MAX_AUTO_STROKES/);
  assert.doesNotMatch(
    inputRs,
    /auto_layout.*(http|fs::write|log|learn)/i,
  );
});

test("Auto UI keeps a visible board badge and bounded editor/keyboard buffers", () => {
  assert.match(indexHtml, /class="auto-badge"[^>]*id="autoLayoutBadge"/);
  assert.match(
    indexHtml,
    /Detect English, Avro, UniBijoy or UniBijoy Old from typed keys/,
  );
  assert.match(keyboardHtml, /data-layout="auto"[^>]*>Auto</);
  assert.doesNotMatch(keyboardHtml, /Auto layout/);
  assert.match(keyboardHtml, /id="keyboardBoard"/);
  assert.match(keyboardTs, /setBoardBadge/);
  assert.match(keyboardTs, /AUTO_MAX_STROKES = 256/);
  assert.match(keyboardTs, /canUseAltGr/);
  assert.ok(
    keyboardTs.includes('payload.preview === "" &&'),
    "on-screen keys must ignore the empty physical reset preview event",
  );
  assert.match(mainTs, /AUTO_MAX_STROKES = 256/);
  assert.match(mainTs, /showAutoIdleBadge/);
  assert.match(mainTs, /autoPendingVersion/);
  assert.match(mainTs, /altRightLatched/);
  assert.match(mainTs, /InputEvent\("input"/);
  assert.doesNotMatch(
    mainTs.slice(
      mainTs.indexOf("const AUTO_MAX_STROKES"),
      mainTs.indexOf("function setBengaliScheme"),
    ),
    /localStorage|sessionStorage|console\.|fetch\(|XMLHttpRequest/i,
  );
});
