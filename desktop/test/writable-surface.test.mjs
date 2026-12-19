import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const desktop = path.resolve(here, "..");
const assist = fs.readFileSync(
  path.join(desktop, "src-tauri", "src", "assist.rs"),
  "utf8",
).replace(/\r\n/g, "\n");
const testModule = assist.lastIndexOf("#[cfg(test)]\nmod tests");
assert.ok(testModule >= 0, "test module marker exists");
const production = assist.slice(0, testModule);

test("writable probe checks UIA read-only state and native read-only flags", () => {
  assert.match(production, /UIA_IsReadOnlyAttributeId/);
  assert.match(production, /fn text_pattern_is_read_only/);
  assert.match(production, /fn native_control_read_only/);
  assert.match(production, /SCI_GETREADONLY/);
  assert.match(production, /ES_READONLY/);
  assert.match(production, /fn probe_writable_element/);
  assert.match(production, /fn resolve_writable/);
  assert.match(production, /writable-unknown/);
});

test("automatic paths require writable and read-only surfaces stay selection-only", () => {
  assert.match(production, /fn focused_read_only_surface/);
  assert.match(production, /fn lookup_menu_field/);
  assert.match(production, /ReadOnlyNeedsSelection/);
  assert.match(production, /This view is read-only\. Select text to use actions, then copy the result\./);
  assert.match(production, /struct CaretSurface[\s\S]*?writable: bool,/);
  assert.match(production, /writable: surface\.writable/);
  assert.match(production, /if !surface\.writable \{\s*return \(None, false\);/);
  assert.match(production, /!field\.writable[\s\S]*?learning_on|!assist\.learning_on/);
  assert.doesNotMatch(
    production,
    /FocusedField\s*\{[^{}]*?writable:\s*true/,
    "no production FocusedField may hardcode writable: true",
  );
  assert.match(production, /auto path ignored: read-only field/);
  assert.match(production, /force suggest ignored: read-only field/);
  assert.match(production, /force review ignored: read-only field/);
  assert.match(production, /force check ignored: read-only field/);
  assert.match(production, /ai_state = "read-only"/);
  assert.match(production, /proofread_state = "read-only"/);
  assert.match(production, /field\.writable != pending\.field\.writable/);
  assert.match(production, /!fresh_field\.writable/);
});

test("universal writable scope allows ordinary text fields and keeps policy blocks", () => {
  const siteRules = fs.readFileSync(
    path.join(desktop, "src-tauri", "src", "site_rules.rs"),
    "utf8",
  );
  assert.match(siteRules, /pub\(crate\) fn is_browser_omnibox/);
  assert.match(siteRules, /"chrome" \| "msedge" \| "firefox"/);
  assert.match(siteRules, /Sensitive field/);
  assert.match(siteRules, /Gmail writing field/);
  assert.match(production, /crate::site_rules::is_browser_omnibox\(&app, &labels\)/);
  // Ordinary web labels no longer become sensitive FieldKind variants; code
  // editors use the same Normal path instead of the sensitive Code kind.
  assert.doesNotMatch(production, /return FieldKind::(Url|Email|Search|Code)\b/);
  assert.doesNotMatch(production, /FieldKind::(Url|Email|Search|Code)\b/);
  assert.match(production, /return FieldKind::Chat/);
  // Policy-mandated private/financial labels stay blocked.
  assert.match(production, /card number/);
  assert.match(production, /security code/);
  assert.match(production, /verification code/);
  assert.match(production, /has\(" bank"\)/);
  assert.match(production, /has\(" account"\)/);
  assert.match(production, /has\(" payment"\)/);
  assert.match(production, /social security/);
  assert.match(production, /api key/);
  assert.match(production, /note_read_issue\("sensitive-field"\)/);
  // Focused Edit/ComboBox contenteditables with an editable pattern get
  // positive writable evidence when IsReadOnly is unavailable, while
  // explicit read-only evidence still wins.
  assert.match(production, /UIA_EditControlTypeId/);
  assert.match(production, /UIA_ComboBoxControlTypeId/);
  assert.match(production, /CurrentHasKeyboardFocus/);
  assert.match(production, /fn resolve_writable_with_active_edit/);
  assert.match(production, /reason: "editable-control"/);
  assert.match(production, /let explicit_read_only/);
  assert.match(production, /if explicit_read_only \{/);
});

test("read-only popup frontend defaults missing writable to false and blocks whole-field runs", () => {
  const html = fs.readFileSync(
    path.join(desktop, "web", "caret-menu.html"),
    "utf8",
  );
  assert.match(html, /payload\.writable === true/);
  assert.match(html, /readOnlyNeedsSelection/);
  assert.match(html, /Ready — read-only selection\. Preview, then Copy \(Apply is disabled\)\./);
  assert.match(html, /Read-only selection — Copy the result\. Apply is disabled\./);
});
