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

function hexLuminance(value) {
  const match = value.match(/#([0-9a-f]{6})/i);
  if (!match) throw new Error(`not a hex colour: ${value}`);
  const channels = [0, 2, 4].map((offset) => {
    const c = parseInt(match[1].slice(offset, offset + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2];
}

function popupBlock(html, theme) {
  const match = html.match(new RegExp(`:root\\[data-theme="${theme}"\\]\\s*\\{([\\s\\S]*?)\\n\\s*\\}`));
  assert.ok(match, `popup theme block ${theme} exists`);
  const tokens = {};
  for (const token of match[1].matchAll(/--([a-z0-9-]+)\s*:\s*([^;]+);/g)) {
    tokens[token[1]] = token[2].trim();
  }
  return { body: match[1], tokens };
}

test("only dark is dark; the other five themes are light palettes", () => {
  const blocks = themeBlocks();
  assert.match(styles, /:root\s*\{[^}]*color-scheme:\s*dark;/s);
  for (const theme of ["light", "colorful", "midnight", "emerald", "sunrise"]) {
    assert.match(
      styles,
      new RegExp(`\\[data-theme="${theme}"\\]\\s*\\{\\s*color-scheme:\\s*light;`),
      `${theme} must declare color-scheme: light`,
    );
    for (const token of ["bg", "bg-2", "card", "card-2", "surface", "surface-2", "field-bg"]) {
      assert.ok(
        hexLuminance(blocks[`:root`][token]) < 0.1,
        `dark ${token} stays black-based`,
      );
      const value = blocks[`[data-theme="${theme}"]`][token];
      assert.ok(
        hexLuminance(value) > 0.75,
        `${theme} ${token} must be a light colour (got ${value})`,
      );
    }
    assert.ok(
      hexLuminance(blocks[`[data-theme="${theme}"]`].text) < 0.15,
      `${theme} text must be dark ink on light surfaces`,
    );
    assert.ok(
      hexLuminance(blocks[`:root`].text) > 0.7,
      "dark text stays light on black",
    );
  }
  // Distinct light backgrounds, not copies of each other.
  const backgrounds = ["light", "colorful", "midnight", "emerald", "sunrise"].map(
    (theme) => blocks[`[data-theme="${theme}"]`].bg,
  );
  assert.equal(new Set(backgrounds).size, 5, "each light theme has its own base background");
  // Light is neutral daylight; Midnight must read as a clearly blue moonlit light theme.
  const lightBg = blocks['[data-theme="light"]'].bg;
  const midnightBg = blocks['[data-theme="midnight"]'].bg;
  const channels = (hex) => [1, 3, 5].map((offset) => parseInt(hex.slice(offset, offset + 2), 16));
  const [lr, lg, lb] = channels(lightBg);
  const [mr, mg, mb] = channels(midnightBg);
  assert.ok(Math.max(lr, lg, lb) - Math.min(lr, lg, lb) <= 12, "Light stays neutral");
  assert.ok(mb - mr >= 16, `Midnight must be visibly blue, got ${midnightBg}`);
  assert.notEqual(lightBg, midnightBg);
  assert.doesNotMatch(styles, /\[data-theme="colorful"\][\s\S]*?color-scheme:\s*dark/);
  assert.doesNotMatch(styles, /\[data-theme="midnight"\][\s\S]*?color-scheme:\s*dark/);
  assert.doesNotMatch(styles, /\[data-theme="emerald"\][\s\S]*?color-scheme:\s*dark/);
});

test("theme swatches and copy describe the light palettes", () => {
  assert.match(styles, /\.swatch-dark \{ background: #0f1115;/);
  assert.match(styles, /\.swatch-light \{ background: #f5f7fb;/);
  assert.match(styles, /\.swatch-colorful \{ background: #fbf6ff;/);
  assert.match(styles, /\.swatch-midnight \{ background: #e8f0ff;/);
  assert.match(styles, /\.swatch-emerald \{ background: #f2faf6;/);
  assert.match(styles, /\.swatch-sunrise \{ background: #fff8f0;/);
  assert.match(index, /Light lavender, violet, pink, mint/);
  assert.match(index, /Blue moonlight, deep royal blue/);
  assert.match(index, /Light mint, forest green, jade/);
  assert.match(index, /Warm dawn paper, amber and rose/);
});

test("ghost tones and startup cache treat only dark as dark", () => {
  const darkGhost = main.match(/const DARK_GHOST_THEMES[^;]*;/);
  assert.ok(darkGhost, "DARK_GHOST_THEMES exists");
  assert.match(darkGhost[0], /\["dark"\]/);
  assert.doesNotMatch(darkGhost[0], /colorful|midnight|emerald/);
  assert.match(main, /const knownThemes: Theme\[\] = \[[\s\S]*?"dark"[\s\S]*?"light"[\s\S]*?"colorful"[\s\S]*?"midnight"[\s\S]*?"emerald"[\s\S]*?"sunrise"/);
  assert.match(main, /localStorage\.getItem\(THEME_KEY\)/);
});

test("popup windows use matching light palettes for the redesigned themes", () => {
  const caret = readFileSync(new URL("../web/caret-menu.html", import.meta.url), "utf8");
  const meaning = readFileSync(new URL("../web/meaning-popup.html", import.meta.url), "utf8");
  for (const theme of ["light", "colorful", "midnight", "emerald", "sunrise"]) {
    assert.match(popupBlock(caret, theme).body, /color-scheme:\s*light/);
    assert.match(popupBlock(meaning, theme).body, /color-scheme:\s*light/);
  }
  const blocks = themeBlocks();
  const caretMap = {
    panel: "card",
    "panel-2": "card-2",
    surface: "surface",
    "surface-2": "surface-2",
    line: "line",
    "line-soft": "line-soft",
    text: "text",
    muted: "muted",
    faint: "faint",
    accent: "accent",
    "accent-text": "accent-text",
    "accent-2": "accent-2",
    "accent-soft": "accent-soft",
    primary: "primary",
    "primary-hover": "primary-hover",
    "button-bg": "button-bg",
    "button-hover": "button-hover",
    "button-text": "button-text",
    "kbd-bg": "kbd-bg",
    "kbd-border": "kbd-border",
    "kbd-text": "kbd-text",
    ok: "green",
    danger: "danger",
    focus: "focus-border",
  };
  const meaningMap = {
    panel: "card",
    surface: "surface",
    "surface-2": "surface-2",
    line: "line",
    "line-soft": "line-soft",
    text: "text",
    muted: "muted",
    faint: "faint",
    accent: "accent",
    "accent-text": "accent-text",
    "accent-soft": "accent-soft",
    "button-bg": "button-bg",
    "button-hover": "button-hover",
    "button-text": "button-text",
    ok: "green",
    danger: "danger",
    focus: "focus-border",
  };
  for (const theme of ["light", "colorful", "midnight", "emerald"]) {
    const main = blocks[`[data-theme="${theme}"]`];
    const caretTokens = popupBlock(caret, theme).tokens;
    const meaningTokens = popupBlock(meaning, theme).tokens;
    for (const [popupToken, mainToken] of Object.entries(caretMap)) {
      assert.equal(caretTokens[popupToken], main[mainToken], `${theme} caret ${popupToken}`);
    }
    for (const [popupToken, mainToken] of Object.entries(meaningMap)) {
      assert.equal(meaningTokens[popupToken], main[mainToken], `${theme} meaning ${popupToken}`);
    }
  }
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

test("floating bar uses six-theme gradient tokens and a collapsed/expanded layout", () => {
  const blocks = themeBlocks();
  for (const selector of Object.keys(blocks)) {
    for (const token of ["bar-grad-1", "bar-grad-2", "bar-grad-3"]) {
      assert.match(blocks[selector][token] || "", /^#[0-9a-f]{6}$/i, `${selector} defines ${token}`);
    }
    assert.notEqual(blocks[selector]["bar-grad-1"], blocks[selector]["bar-grad-2"]);
    assert.notEqual(blocks[selector]["bar-grad-2"], blocks[selector]["bar-grad-3"]);
  }
  const gradients = Object.keys(blocks).map((selector) => blocks[selector]["bar-grad-2"]);
  assert.ok(new Set(gradients).size >= 4, "themes have distinct gradient mid-stops");
  assert.match(
    styles,
    /body\[data-window="bar"\] \.editor-card\s*\{[^}]*background:\s*linear-gradient\(135deg,\s*var\(--bar-grad-1\) 0%,\s*var\(--bar-grad-2\) 52%,\s*var\(--bar-grad-3\) 100%\)/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\] \.bar-actions\s*\{[^}]*opacity:\s*0;[^}]*visibility:\s*hidden;/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\]\.bar-expanded \.bar-actions\s*\{[^}]*opacity:\s*1;[^}]*visibility:\s*visible;/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\]\.bar-expanded \.bar-collapsed\s*\{[^}]*opacity:\s*0;[^}]*visibility:\s*hidden;/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\] \.bar-collapsed\s*\{[^}]*transition:[\s\S]*?opacity var\(--bar-anim-duration\) var\(--bar-anim-ease\)/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\] \.bar-actions\s*\{[^}]*transition:[\s\S]*?opacity var\(--bar-anim-duration\) var\(--bar-anim-ease\)[\s\S]*?visibility 0s linear var\(--bar-anim-duration\)/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\]\.bar-expanded \.bar-actions\s*\{[^}]*transition:[\s\S]*?opacity var\(--bar-anim-duration\) var\(--bar-anim-ease\)[\s\S]*?visibility 0s linear 0s/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\] \.editor-card\s*\{[^}]*position:\s*fixed;[^}]*left:\s*4px;[^}]*bottom:\s*4px;[^}]*width:\s*192px;/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\] \.bar-backdrop\s*\{[^}]*position:\s*fixed;[^}]*left:\s*0;[^}]*bottom:\s*0;[^}]*width:\s*200px;[^}]*height:\s*40px;[^}]*border-radius:\s*22px;/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\] \.editor-card\s*\{[^}]*border-radius:\s*18px;/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\]\.bar-expanded \.editor-card\s*\{[^}]*width:\s*552px;/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\] \.bar-backdrop\s*\{[^}]*transition:[\s\S]*?width var\(--bar-anim-duration\) var\(--bar-anim-ease\)[\s\S]*?height var\(--bar-anim-duration\) var\(--bar-anim-ease\)/,
  );
  assert.match(
    styles,
    /body\[data-window="bar"\]\.bar-expanded \.bar-backdrop\s*\{\s*width:\s*560px;\s*height:\s*56px;/,
  );
  assert.match(styles, /html:has\(body\[data-window="bar"\]\)\s*\{\s*background:\s*transparent;\s*\}/);
  assert.match(styles, /\.bar-icon\.bar-drag\s*\{[^}]*cursor:\s*grab/);
  assert.match(styles, /\.bar-icon\.bar-caret\[aria-pressed="true"\]/);
  assert.match(
    styles,
    /@media \(prefers-reduced-motion: reduce\)\s*\{[\s\S]*?\.bar-collapsed[\s\S]*?\.bar-actions[\s\S]*?transition:\s*none/,
  );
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
