import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");

function themeBlocks() {
  const blocks = {};
  let current = null;
  for (const line of styles.split(/\r?\n/)) {
    const header = line.match(/^(:root|\[data-theme="(?:light|colorful|midnight|emerald|sunrise)"\])\s*\{/);
    if (header) {
      current = header[1];
      blocks[current] = {};
      continue;
    }
    if (current && line.startsWith("}")) {
      current = null;
      continue;
    }
    if (current) {
      const token = line.match(/^\s*--([a-z0-9-]+)\s*:\s*([^;]+);/);
      if (token) blocks[current][token[1]] = token[2].trim();
    }
  }
  return blocks;
}

test("every CSS var has a definition or explicit fallback", () => {
  const defined = new Set();
  for (const match of styles.matchAll(/--([a-z0-9-]+)\s*:/g)) defined.add(match[1]);
  const allowFallback = new Set(["ghost-color", "ghost-strength"]);
  for (const match of styles.matchAll(/var\(--([a-z0-9-]+)([,)])/g)) {
    const name = match[1];
    if (defined.has(name)) continue;
    assert.equal(match[2], ",", `var(--${name}) needs a definition or fallback`);
    assert.ok(allowFallback.has(name), `unexpected fallback-only token --${name}`);
  }
  // Known undefined legacy names are gone.
  for (const stale of ["--border", "--ink", "--warn", "--surface-strong"]) {
    assert.doesNotMatch(styles, new RegExp(`var\\(${stale}[,)]`), `${stale} should not be referenced`);
  }
});

test("all six themes define the same colour tokens as the dark root", () => {
  const blocks = themeBlocks();
  const selectors = Object.keys(blocks);
  assert.deepEqual(selectors.sort(), [
    ":root",
    '[data-theme="colorful"]',
    '[data-theme="emerald"]',
    '[data-theme="light"]',
    '[data-theme="midnight"]',
    '[data-theme="sunrise"]',
  ]);
  // Geometry-only tokens may be inherited unchanged from :root.
  const colorToken = (value) => /#[0-9a-f]{3,8}|rgba?\(/i.test(value);
  const rootColors = Object.entries(blocks[":root"])
    .filter(([, value]) => colorToken(value))
    .map(([name]) => name)
    .sort();
  for (const selector of selectors) {
    const missing = rootColors.filter((name) => !(name in blocks[selector]));
    assert.deepEqual(missing, [], `${selector} missing colour tokens`);
  }
});

test("shared field controls style search inputs and textareas with theme tokens", () => {
  assert.match(
    styles,
    /select,\s*input\[type="text"\],\s*input\[type="search"\],\s*input\[type="password"\],\s*input\[type="number"\],\s*textarea\s*\{/,
  );
  assert.match(
    styles,
    /select:focus,\s*input\[type="text"\]:focus,\s*input\[type="search"\]:focus,\s*input\[type="password"\]:focus,\s*input\[type="number"\]:focus,\s*textarea:focus\s*\{/,
  );
  assert.match(styles, /select, input\[type="text"\], input\[type="search"\]/);
  assert.match(styles, /input\[type="search"\]::-webkit-search-cancel-button/);
  assert.match(styles, /\.search-field\s*\{/);
  assert.match(styles, /\.search-clear\s*\{/);
  assert.match(styles, /\.search-clear\[hidden\]\s*\{\s*display:\s*none;/);
  // Textareas get the same field background/text/border as other inputs.
  const baseStart = styles.indexOf('select, input[type="text"], input[type="search"]');
  const baseField = styles.slice(baseStart, baseStart + 900);
  assert.match(baseField, /background:\s*var\(--field-bg\)/);
  assert.match(baseField, /color:\s*var\(--text\)/);
  assert.match(baseField, /border:\s*1px solid var\(--line\)/);
});

test("buttons share a themed ghost/primary base and repair buttons use it", () => {
  assert.match(styles, /button\.ghost,\s*button\.primary\s*\{/);
  assert.match(styles, /button\.ghost,\s*button\.primary[\s\S]{0,220}border:\s*1px solid var\(--line\)/);
  assert.match(styles, /button\.ghost,\s*button\.primary[\s\S]{0,260}padding:\s*7px 12px/);
  assert.match(
    styles,
    /button\.ghost,\s*button\.primary[\s\S]{0,360}font:\s*inherit/,
  );
  assert.match(index, /class="ghost primary" id="learnedDataCleanCorrect"/);
  assert.match(index, /class="ghost primary" id="learnedRepairApply"/);
  assert.match(styles, /button\.primary\s*\{[\s\S]{0,180}background:\s*var\(--primary\)/);
  assert.match(styles, /button\.primary:hover\s*\{[^}]*var\(--primary-hover\)/);
});

test("bar-select fixed light colours are scoped to the floating bar window", () => {
  const bareRule = styles.match(/^\.bar-select\s*\{([^}]*)\}/m);
  assert.ok(bareRule, "bare .bar-select rule exists");
  assert.doesNotMatch(bareRule[1], /#f8fafc|#0f172a|background:|color:/);
  const barRule = styles.match(/body\[data-window="bar"\]\s+\.bar-select\s*\{([^}]*)\}/);
  assert.ok(barRule, "bar window scope exists");
  assert.match(barRule[1], /background:\s*var\(--bar-input-bg\)/);
  assert.match(barRule[1], /color:\s*var\(--bar-input-text\)/);
  // Settings selects that use .bar-select are present and no longer hit by the fixed bar block.
  for (const id of ["shortcutStatusFilter", "bengaliInput", "meaningAiSource", "acceptKey", "assistAiSource"]) {
    assert.match(index, new RegExp(`id="${id}"[^>]*class="bar-select"`));
  }
});

test("shortcut workspace and search clear buttons use defined theme tokens", () => {
  for (const token of ["--line", "--text", "--amber"]) {
    assert.ok(styles.includes(`var(${token})`), `${token} used`);
  }
  const shortcut = styles.slice(styles.indexOf("/* Dedicated keyboard-shortcut workspace"));
  assert.doesNotMatch(shortcut, /var\(--border|var\(--ink|var\(--warn/);
  assert.match(shortcut, /border:\s*1px solid var\(--line\)/);
  assert.match(shortcut, /color:\s*var\(--text\)/);
  assert.match(shortcut, /color:\s*var\(--amber\)/);
  assert.match(shortcut, /\.shortcut-toolbar \.search-field\s*\{/);
  assert.match(index, /id="learnedDataSearchClear"/);
  assert.match(index, /id="shortcutSearchClear"/);
  assert.match(main, /learnedDataSearchClear\.addEventListener\("click"/);
  assert.match(main, /shortcutSearchClear\.addEventListener\("click"/);
  assert.match(main, /learnedDataSearchClear\.hidden\s*=\s*learnedDataSearch\.value\.length === 0/);
  assert.match(main, /shortcutSearchClear\.hidden\s*=\s*shortcutTableSearch\.value\.length === 0/);
});
