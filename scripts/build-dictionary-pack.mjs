#!/usr/bin/env node
// Build a deterministic open-license `.lekhokdict` pack from normalized
// open dictionary extracts. The maintainer is responsible for using sources
// whose license permits redistribution (for example CC BY-SA Wiktionary /
// Kaikki extracts, plus optional CC0 Wikidata pairs) and for keeping the
// attribution and source URLs accurate.
//
// Usage:
//   node scripts/build-dictionary-pack.mjs \
//     --entries entries.jsonl \
//     --valid-words words.txt \
//     --frequency frequency.tsv \
//     --id wiktionary-en-bn --version 2026-12-16 \
//     --license CC-BY-SA-4.0 \
//     --source https://kaikki.org/ \
//     --attribution "Wiktionary contributors (CC BY-SA 4.0)" \
//     --out dictionary-pack.lekhokdict
//
// entries.jsonl: one JSON object per line with headword, language, optional pos,
//   meanings[], translations[].
// valid-words.txt: one word/form per line.
// frequency.tsv: optional `word<TAB>rank` lines (higher rank = more frequent).
// Never use data whose license is missing or incompatible with redistribution.

import { createHash } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import process from "node:process";

const KNOWN_OPEN_LICENSES = [
  "Apache-2.0",
  "CC-BY-SA-4.0",
  "CC-BY-SA-3.0",
  "CC-BY-4.0",
  "CC0-1.0",
  "GFDL-1.3",
  "MIT",
];

// A single recognized license or a documented combination such as
// "CC-BY-SA-4.0 AND CC0-1.0 AND Apache-2.0". Every component must be known.
function isAllowedLicense(value) {
  const trimmed = value.trim();
  if (!trimmed) return false;
  return trimmed
    .split(/\s+(?:AND|OR)\s+/)
    .map((part) => part.trim())
    .every((part) => KNOWN_OPEN_LICENSES.includes(part));
}

function fail(message) {
  console.error(`dictionary pack build failed: ${message}`);
  process.exit(1);
}

function parseArgs(argv) {
  const args = {};
  for (let i = 0; i < argv.length; i += 1) {
    const key = argv[i];
    if (!key.startsWith("--")) fail(`unexpected argument ${key}`);
    const value = argv[i + 1];
    if (value === undefined || value.startsWith("--")) {
      fail(`missing value for ${key}`);
    }
    args[key.slice(2)] = value;
    i += 1;
  }
  return args;
}

function cleanText(value, max = 400) {
  if (typeof value !== "string") return "";
  return value
    .replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f]/g, " ")
    .replace(/\s+/g, " ")
    .trim()
    .slice(0, max);
}

function normalizeEntry(raw, lineNumber) {
  if (!raw || typeof raw !== "object") {
    fail(`entries line ${lineNumber} is not a JSON object`);
  }
  const headword = cleanText(raw.headword ?? raw.word, 120);
  const language = cleanText(raw.language ?? raw.lang, 12).toLowerCase();
  if (!headword) fail(`entries line ${lineNumber} has no headword`);
  if (!language) fail(`entries line ${lineNumber} has no language`);
  const meanings = Array.isArray(raw.meanings)
    ? raw.meanings.map((v) => cleanText(v)).filter(Boolean)
    : [];
  const translations = Array.isArray(raw.translations)
    ? raw.translations.map((v) => cleanText(v)).filter(Boolean)
    : [];
  if (meanings.length === 0 && translations.length === 0) {
    fail(`entries line ${lineNumber} has no meanings or translations`);
  }
  return {
    headword,
    language,
    pos: raw.pos ? cleanText(raw.pos, 40) : null,
    meanings: [...new Set(meanings)].slice(0, 12),
    translations: [...new Set(translations)].slice(0, 12),
  };
}

const args = parseArgs(process.argv.slice(2));
const required = [
  "entries",
  "valid-words",
  "id",
  "version",
  "license",
  "source",
  "attribution",
  "out",
];
for (const key of required) {
  if (!args[key]?.trim()) fail(`--${key} is required`);
}
if (!isAllowedLicense(args.license)) {
  fail(
    `license "${args.license}" is not a recognized open-license combination (${KNOWN_OPEN_LICENSES.join(", ")}; join components with AND or OR). Review the license and update the script deliberately before shipping data.`,
  );
}
if (!existsSync(args.entries)) fail(`entries file not found: ${args.entries}`);
if (!existsSync(args["valid-words"])) {
  fail(`valid-words file not found: ${args["valid-words"]}`);
}

const entriesRaw = readFileSync(args.entries, "utf8");
const entriesByKey = new Map();
let lineNumber = 0;
for (const line of entriesRaw.split(/\r?\n/)) {
  lineNumber += 1;
  const trimmed = line.trim();
  if (!trimmed) continue;
  let parsed;
  try {
    parsed = JSON.parse(trimmed);
  } catch (error) {
    fail(`entries line ${lineNumber}: ${error.message}`);
  }
  const entry = normalizeEntry(parsed, lineNumber);
  const key = `${entry.language}\u0000${entry.headword.toLowerCase()}\u0000${entry.pos ?? ""}`;
  if (!entriesByKey.has(key)) entriesByKey.set(key, entry);
  if (entriesByKey.size > 250_000) fail("entry limit (250,000) exceeded");
}
if (entriesByKey.size === 0) fail("no entries found");

const validWords = [
  ...new Set(
    readFileSync(args["valid-words"], "utf8")
      .split(/\r?\n/)
      .map((line) => cleanText(line, 80).toLowerCase())
      .filter((line) => line && !line.includes(" ") && line.length <= 40),
  ),
].slice(0, 400_000);
if (validWords.length === 0) fail("no valid words found");

const frequencyMap = new Map();
if (args.frequency) {
  if (!existsSync(args.frequency)) {
    fail(`frequency file not found: ${args.frequency}`);
  }
  for (const line of readFileSync(args.frequency, "utf8").split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed) continue;
    const [wordRaw, rankRaw] = trimmed.split(/\t/);
    const word = cleanText(wordRaw, 80).toLowerCase();
    const rank = Number.parseInt(rankRaw, 10);
    if (!word || !Number.isFinite(rank) || rank < 0) continue;
    frequencyMap.set(word, Math.max(frequencyMap.get(word) ?? 0, rank));
  }
}

const entries = [...entriesByKey.values()].sort((a, b) =>
  a.language.localeCompare(b.language) ||
  a.headword.localeCompare(b.headword) ||
  (a.pos ?? "").localeCompare(b.pos ?? ""),
);
validWords.sort((a, b) => a.localeCompare(b));
const frequency = [...frequencyMap.entries()].sort((a, b) =>
  a[0].localeCompare(b[0]),
);

const pack = {
  schema: 1,
  id: cleanText(args.id, 80),
  version: cleanText(args.version, 40),
  license: cleanText(args.license, 160),
  source: cleanText(args.source, 500),
  attribution: cleanText(args.attribution, 600),
  entries,
  validWords,
  frequency,
};
const bytes = Buffer.from(`${JSON.stringify(pack)}\n`, "utf8");
if (bytes.length > 64 * 1024 * 1024) {
  fail("pack exceeds the 64 MB limit enforced by the desktop loader");
}
writeFileSync(args.out, bytes);
const sha256 = createHash("sha256").update(bytes).digest("hex");
console.log(
  `wrote ${args.out} (${bytes.length} bytes, ${entries.length} entries, ${validWords.length} valid forms, ${frequency.length} frequency rows, sha256 ${sha256})`,
);
