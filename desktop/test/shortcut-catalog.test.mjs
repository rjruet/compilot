import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const shortcuts = readFileSync(
  new URL("../src-tauri/src/shortcuts.rs", import.meta.url),
  "utf8",
);
const assist = readFileSync(
  new URL("../src-tauri/src/assist.rs", import.meta.url),
  "utf8",
);

test("keyboard shortcuts use a dedicated left-menu category and searchable right data table", () => {
  for (const id of [
    "shortcutWorkspace",
    "shortcutCategoryMenu",
    "shortcutTableSearch",
    "shortcutStatusFilter",
    "shortcutResetAll",
    "shortcutTableBody",
    "shortcutEditPanel",
    "shortcutRecorderInput",
    "shortcutForceOverride",
    "shortcutEditSave",
    "shortcutConflictWarning",
  ]) {
    assert.ok(index.includes(`id="${id}"`), `missing #${id}`);
  }
  assert.match(index, /<table class="shortcut-table">/);
  assert.match(main, /function renderShortcutWorkspace/);
  assert.match(main, /function openShortcutEditor/);
  assert.match(main, /function wireShortcutWorkspace/);
  assert.match(main, /desktop_shortcut_catalog/);
  assert.match(styles, /\.shortcut-workspace\s*\{[\s\S]*grid-template-columns:\s*190px/);
});

test("canonical catalog makes global, ghost and editor actions configurable with compatibility", () => {
  assert.match(shortcuts, /pub const CATALOG: &\[ShortcutEntry\]/);
  for (const id of [
    "global.language",
    "global.layout",
    "global.meaning",
    "global.force",
    "global.toggle_bar",
    "global.pause_ghost",
    "global.review_line",
    "global.ai_assist",
    "global.caret_menu",
    "global.grammar_check",
    "global.typo_check",
    "ghost.accept",
    "ghost.word",
    "ghost.dismiss",
    "ghost.cycle",
    "editor.accept",
    "editor.next_word",
    "editor.dismiss",
    "editor.commit",
    "settings.search",
    "compose.accept_chip",
  ]) {
    assert.ok(shortcuts.includes(`id: "${id}"`), `catalog missing ${id}`);
  }
  assert.match(shortcuts, /id: "compose\.accept_chip"[\s\S]*?category: "compose"[\s\S]*?default_binding: "shift\+space"[\s\S]*?editable: false/);
  assert.match(shortcuts, /label: "Accept selected compose chip"/);
  assert.match(shortcuts, /\("compose", "Compose overlay"\)/);
  assert.match(shortcuts, /is fixed for/);
  assert.match(shortcuts, /\.filter\(\|entry\| !entry\.editable\)/);
  assert.match(main, /"compose\.accept_chip": "shift\+space"/);
  assert.match(main, /left === "compose"/);
  assert.match(main, /fixed for \$\{fixed\.map\(\(other\) => other\.label\)\.join\(", "\)\} and cannot be overridden/);
  assert.match(main, /row\.editable \? "Edit" : "Fixed"/);
  assert.match(shortcuts, /pub fn ensure_migrated/);
  assert.match(shortcuts, /pub fn sync_legacy_fields/);
  assert.match(shortcuts, /shortcut_bindings/);
  assert.match(shortcuts, /shortcut_forced/);
  assert.match(main, /matchesShortcutAction\("editor\.accept"/);
  assert.match(main, /matchesShortcutAction\("editor\.next_word"/);
  assert.match(main, /matchesShortcutAction\("editor\.dismiss"/);
  assert.match(main, /matchesShortcutAction\("editor\.commit"/);
  assert.match(main, /matchesShortcutAction\("settings\.search"/);
});

test("conflicting shortcuts warn and require persisted Force override with safe limits", () => {
  assert.match(shortcuts, /enum ShortcutEntry|pub struct ShortcutEntry/);
  assert.match(shortcuts, /HARD_RESERVED/);
  assert.match(shortcuts, /SOFT_APP_CHORDS/);
  assert.match(shortcuts, /commonly used by other applications\. Choose another key or enable Force override/);
  assert.match(shortcuts, /conflicts with .*Choose another key or enable Force override/);
  assert.match(shortcuts, /forced == "local-only"/);
  assert.match(shortcuts, /is reserved by Windows and cannot be used/);
  assert.match(shortcuts, /duplicate_requires_force_and_force_unbinds_previous_owner/);
  assert.match(main, /Force override/);
  assert.match(main, /enable Force override to take the chord and disable the previous action/);
  assert.match(main, /forced\[row\.id\] = validation\.forceKind/);
});

test("ghost hook passes registered global shortcuts through without hiding the offer", () => {
  assert.match(assist, /static GLOBAL_KEYS/);
  assert.match(assist, /pub fn bind_global_keys/);
  assert.match(assist, /fn is_registered_global_key/);
  assert.match(
    assist,
    /if is_registered_global_key\(info\.vkCode, ctrl, alt, shift\) \{\s*return CallNextHookEx\(None, code, wparam, lparam\);/,
  );
  assert.match(assist, /is_registered_global_key\(info\.vkCode, ctrl, alt, shift\)[\s\S]*?accept_key\.matches/);
});
