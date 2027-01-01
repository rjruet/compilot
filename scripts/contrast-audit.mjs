// WCAG 2.2 contrast audit for the desktop web surface.
//
// Reads the theme token blocks from desktop/web/styles.css, resolves
// var() references per theme, composites translucent colours over their
// backdrop, and checks every text/control pair against its WCAG threshold
// (4.5:1 body text, 3:1 large text and non-text UI).
//
// Usage:
//   node scripts/contrast-audit.mjs            # table + exit 1 on failure
//   node scripts/contrast-audit.mjs --json     # machine-readable result
//
// A pass here is a contrast result only. It does not replace the manual
// WCAG 2.2 AA audit (focus, target size, names, screen reader).

import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const cssPath = join(root, "desktop", "web", "styles.css");
const css = readFileSync(cssPath, "utf8");

// --- token extraction -------------------------------------------------------

function block(selector) {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const re = new RegExp(`${escaped}\\s*\\{([\\s\\S]*?)\\n\\}`, "m");
  const match = css.match(re);
  if (!match) throw new Error(`theme block not found: ${selector}`);
  const tokens = {};
  for (const [, name, value] of match[1].matchAll(/--([\w-]+)\s*:\s*([^;]+);/g)) {
    tokens[name] = value.trim();
  }
  return tokens;
}

const themes = {
  dark: block(":root"),
  light: block('[data-theme="light"]'),
  colorful: block('[data-theme="colorful"]'),
  midnight: block('[data-theme="midnight"]'),
  emerald: block('[data-theme="emerald"]'),
  sunrise: block('[data-theme="sunrise"]'),
};

// --- colour maths -----------------------------------------------------------

function parseColor(value, theme, seen = new Set()) {
  const text = value.trim();
  if (text.startsWith("var(")) {
    const name = text.slice(4, text.indexOf(")")).trim().replace(/^--/, "");
    if (seen.has(name)) throw new Error(`var cycle at --${name}`);
    if (!(name in theme)) throw new Error(`unknown token --${name}`);
    return parseColor(theme[name], theme, new Set([...seen, name]));
  }
  const hex = text.match(/^#([0-9a-f]{3,8})$/i);
  if (hex) {
    let h = hex[1];
    if (h.length === 3) h = [...h].map((c) => c + c).join("");
    if (h.length === 6) h += "ff";
    if (h.length !== 8) throw new Error(`bad hex: ${text}`);
    return {
      r: parseInt(h.slice(0, 2), 16),
      g: parseInt(h.slice(2, 4), 16),
      b: parseInt(h.slice(4, 6), 16),
      a: parseInt(h.slice(6, 8), 16) / 255,
    };
  }
  const rgba = text.match(/^rgba?\(([^)]+)\)$/i);
  if (rgba) {
    const [r, g, b, a = "1"] = rgba[1].split(",").map((p) => p.trim());
    return { r: +r, g: +g, b: +b, a: +a };
  }
  throw new Error(`unsupported colour: ${text}`);
}

function over(fg, bg) {
  if (fg.a >= 1) return { ...fg, a: 1 };
  return {
    r: fg.r * fg.a + bg.r * (1 - fg.a),
    g: fg.g * fg.a + bg.g * (1 - fg.a),
    b: fg.b * fg.a + bg.b * (1 - fg.a),
    a: 1,
  };
}

function luminance({ r, g, b }) {
  const channel = (v) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
}

function contrast(fg, bg) {
  const [hi, lo] = [luminance(fg), luminance(bg)].sort((a, b) => b - a);
  return (hi + 0.05) / (lo + 0.05);
}

function resolve(name, theme) {
  // A pair entry is either a token name ("text") or a literal ("#ffffff").
  return name in theme ? parseColor(`var(--${name})`, theme) : parseColor(name, theme);
}

// --- pairs ------------------------------------------------------------------

// min: 4.5 body text, 3.0 large text / non-text UI / control boundary.
// info: true marks a pair that WCAG 1.4.11 leaves to judgement (a border that
// is not the only affordance). Reported, never counted as a failure.
const pairs = [
  ["text", "bg", 4.5, "body text"],
  ["text", "surface", 4.5, "body text on surface"],
  ["text", "card", 4.5, "body text on card"],
  ["muted", "bg", 4.5, "muted text"],
  ["muted", "surface", 4.5, "muted text on surface"],
  ["faint", "bg", 4.5, "faint text"],
  ["faint", "surface", 4.5, "faint text on surface"],
  ["placeholder", "field-bg", 4.5, "input placeholder"],
  ["sug-text", "sug-bg", 4.5, "suggestion chip text"],
  ["kind-text", "kind-bg", 4.5, "suggestion kind badge"],
  ["button-text", "button-bg", 4.5, "secondary button text"],
  ["kbd-text", "kbd-bg", 4.5, "keyboard hint"],
  ["bar-text", "bar-bg", 4.5, "action bar text"],
  ["bar-muted", "bar-bg", 4.5, "action bar muted text"],
  ["bar-faint", "bar-bg", 4.5, "action bar faint text"],
  ["bar-success", "bar-bg", 4.5, "action bar success text"],
  ["bar-danger", "bar-bg", 4.5, "action bar danger text"],
  ["bar-input-text", "bar-input-bg", 4.5, "action bar input text"],
  ["green-text", "green-soft", 4.5, "success banner text"],
  ["blocked-text", "blocked-soft", 4.5, "blocked banner text"],
  ["accent", "bg", 4.5, "accent link on background"],
  ["accent", "surface", 4.5, "accent link on surface"],
  ["#ffffff", "primary", 4.5, "primary button label"],
  ["#ffffff", "logo-bg", 3.0, "logo glyph"],
  ["focus-border", "bg", 3.0, "focus ring against background"],
  ["focus-border", "surface", 3.0, "focus ring against surface"],
  ["bar-focus", "bar-bg", 3.0, "action bar focus ring"],
  ["bar-text", "bar-grad-1", 4.5, "floating bar text on gradient 1"],
  ["bar-text", "bar-grad-2", 4.5, "floating bar text on gradient 2"],
  ["bar-text", "bar-grad-3", 4.5, "floating bar text on gradient 3"],
  ["bar-focus", "bar-grad-1", 3.0, "floating bar focus ring on gradient 1"],
  ["bar-focus", "bar-grad-2", 3.0, "floating bar focus ring on gradient 2"],
  ["bar-focus", "bar-grad-3", 3.0, "floating bar focus ring on gradient 3"],
  ["bar-success", "bar-grad-1", 3.0, "floating bar status dot on gradient 1"],
  ["bar-success", "bar-grad-2", 3.0, "floating bar status dot on gradient 2"],
  ["bar-success", "bar-grad-3", 3.0, "floating bar status dot on gradient 3"],
  ["bar-danger", "bar-grad-1", 3.0, "floating bar danger dot on gradient 1"],
  ["bar-danger", "bar-grad-2", 3.0, "floating bar danger dot on gradient 2"],
  ["bar-danger", "bar-grad-3", 3.0, "floating bar danger dot on gradient 3"],
  // Informational: control borders. WCAG 1.4.11 applies only when the border
  // is what identifies the control; these buttons/fields also carry a fill.
  ["line", "bg", 3.0, "control boundary on background", true],
  ["line", "surface", 3.0, "control boundary on surface", true],
];

// --- run --------------------------------------------------------------------

const json = process.argv.includes("--json");
const rows = [];
let failures = 0;
let reviews = 0;

for (const [themeName, theme] of Object.entries(themes)) {
  for (const [fgName, bgName, min, label, info = false] of pairs) {
    let ratio;
    try {
      const bg = over(resolve(bgName, theme), { r: 255, g: 255, b: 255, a: 1 });
      const fg = over(resolve(fgName, theme), bg);
      ratio = contrast(fg, bg);
    } catch (error) {
      if (!info) failures += 1;
      rows.push({ theme: themeName, pair: `${fgName} on ${bgName}`, label, ratio: null, min, ok: false, info, error: String(error.message) });
      continue;
    }
    const ok = ratio >= min;
    if (!ok && info) reviews += 1;
    else if (!ok) failures += 1;
    rows.push({
      theme: themeName,
      pair: `${fgName} on ${bgName}`,
      label,
      ratio: Number(ratio.toFixed(2)),
      min,
      ok,
      info,
    });
  }
}

if (json) {
  console.log(JSON.stringify({ source: "desktop/web/styles.css", rows, failures, reviews }, null, 2));
} else {
  let themeName = null;
  for (const row of rows) {
    if (row.theme !== themeName) {
      themeName = row.theme;
      console.log(`\n[${themeName}]`);
    }
    const status = row.ok ? "PASS" : row.info ? "REVIEW" : "FAIL";
    const ratio = row.ratio === null ? "  n/a" : `${row.ratio.toFixed(2)}:1`.padStart(8);
    const detail = row.error ? `  ${row.error}` : "";
    console.log(`  ${status.padEnd(6)} ${ratio} (min ${row.min})  ${row.label}${detail}`);
  }
  console.log(`\n${rows.length} pairs, ${failures} below threshold, ${reviews} for manual judgement`);
  console.log(failures === 0 ? "CONTRAST: PASS" : "CONTRAST: FAIL");
}

process.exit(failures === 0 ? 0 : 1);
