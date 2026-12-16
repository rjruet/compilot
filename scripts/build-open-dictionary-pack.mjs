#!/usr/bin/env node
// Reproducible open-license EN<->BN `.lekhokdict` pack builder.
//
// Downloads (or reuses cached) pinned open datasets, normalizes them into
// dictionary entries, valid words and frequency ranks, then calls
// `scripts/build-dictionary-pack.mjs` to write the verified manifest.
//
// Sources and licenses (see also the pack attribution):
// - English Wiktionary's Bengali and English extracts via kaikki.org:
//   CC BY-SA 4.0 / GFDL (Wiktionary contributors).
// - bn-en-dictionary 1.0.2 (Wiktionary + Bengal Bird): CC BY-SA 3.0.
// - Wikidata interwiki title pairs via open-dict-data/wikidict-en: CC0 1.0.
// - Bengali word list (tahmid02016/bangla-wordlist, public domain),
//   Leipzig frequency counts (CC BY 4.0) and Romanized Bangla guards
//   (bangla-english-banglish-pairs, CC BY 4.0) via wasi-master/wmkeyboard-data.
// - AOSP LatinIME English word list (Apache-2.0) via wmkeyboard-data.
//
// Usage:
//   node scripts/build-open-dictionary-pack.mjs \
//     --cache-dir C:\Users\you\AppData\Local\Temp\opencode\lekhok-dict-src \
//     --out dist/lekhok-open-bn-en-2026.12.16.lekhokdict
//
// Use --refresh to re-download cached sources. The script fails closed on any
// missing file or SHA-256 mismatch and never creates network calls at runtime
// in the desktop app.

import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import {
  createReadStream,
  createWriteStream,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  renameSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { gunzipSync, createGunzip } from "node:zlib";
import process from "node:process";

export const PACK_ID = "lekhok-open-bn-en";
export const PACK_VERSION = "2026.12.16";
export const PACK_LICENSE =
  "CC-BY-SA-4.0 AND CC-BY-SA-3.0 AND CC-BY-4.0 AND CC0-1.0 AND Apache-2.0";
export const PACK_SOURCE =
  "https://kaikki.org/dictionary/Bengali/; https://kaikki.org/dictionary/English/; https://www.npmjs.com/package/bn-en-dictionary; https://github.com/open-dict-data/wikidict-en; https://github.com/wasi-master/wmkeyboard-data";
export const PACK_ATTRIBUTION =
  "Wiktionary contributors (CC BY-SA 4.0/3.0, GFDL); Wikidata contributors (CC0); Bengal Bird/bn-en-dictionary (CC BY-SA 3.0); AOSP LatinIME word list (Apache-2.0); tahmid02016/bangla-wordlist (public domain); Leipzig Corpora Collection (CC BY 4.0); bangla-english-banglish-pairs (CC BY 4.0)";

export const SOURCES = {
  kaikkiBengali: {
    filename: "kaikki-Bengali.jsonl",
    url: "https://kaikki.org/dictionary/Bengali/kaikki.org-dictionary-Bengali.jsonl",
    sha256: "3670f2c7607799ca9ae545f9903a59d0715c39ecaf432e21cdbe76d5a9615d70",
  },
  kaikkiEnglish: {
    filename: "kaikki-English.jsonl.gz",
    url: "https://kaikki.org/dictionary/English/kaikki.org-dictionary-English.jsonl.gz",
    sha256: "4d03b6cba283744756c57ff661c2c6cbfe34fcf8ff513a966576cf7d97e91a99",
  },
  bnEnDictionary: {
    filename: "bn-en-dictionary-1.0.2.tgz",
    url: "https://registry.npmjs.org/bn-en-dictionary/-/bn-en-dictionary-1.0.2.tgz",
    sha256: "6ec58e9fab2668af46c45767cbff30179bc2dff31a4299b31761b1173e28a83a",
  },
  wikidict: {
    filename: "bn-en_wiki.txt",
    url: "https://raw.githubusercontent.com/open-dict-data/wikidict-en/master/data/bn-en_wiki.txt",
    sha256: "e6c1f293376de6e58f0b7a438d0c460e0a3f42b7704800b47c334162f113320c",
  },
  bnWordFreq: {
    filename: "bn_full_v2.txt.gz",
    url: "https://raw.githubusercontent.com/wasi-master/wmkeyboard-data/master/data/bn/bn_full_v2.txt.gz",
    sha256: "3b29a4f20a89eec348fe41a9235265bb2c9e1d2d597dde60c1f22c5c4ab3ac9f",
  },
  enAosp: {
    filename: "en_aosp.txt.gz",
    url: "https://raw.githubusercontent.com/wasi-master/wmkeyboard-data/master/data/en/en_aosp.txt.gz",
    sha256: "13b00e7bf54295f9464079e9eec19c4fa79a83d6bf6ff410c7e2d2e4ceb8dfe1",
  },
  bnRoman: {
    filename: "bn_rom.txt.gz",
    url: "https://raw.githubusercontent.com/wasi-master/wmkeyboard-data/master/data/bn/bn_rom.txt.gz",
    sha256: "a5693c36ed115c898f78f2af1e1527d9d0c3f296fb647d9654bc506d767d8514",
  },
};

export const MAX_VALID_WORDS = 398_000;
export const MAX_FREQUENCY_ROWS_PER_LANGUAGE = 20_000;
const MAX_TEXT = 350;
const MAX_HEADWORD = 120;
const MAX_LINES = 12;
const BENGALI_RE = /^[\u0980-\u09FF]+$/u;
const LATIN_RE = /^[a-z]+$/;
const HAS_BENGALI_RE = /[\u0980-\u09FF]/u;

export function cleanText(value, max = MAX_TEXT) {
  if (typeof value !== "string") return "";
  const cleaned = value
    .replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f]/g, " ")
    .replace(/\s+/g, " ")
    .trim();
  if (!cleaned) return "";
  const chars = Array.from(cleaned);
  return chars.length > max ? chars.slice(0, max).join("") : cleaned;
}

function charLength(value) {
  return Array.from(value).length;
}

export function isValidBengaliToken(value) {
  const word = cleanText(value, 80).toLowerCase();
  return Boolean(
    word &&
      charLength(word) <= 40 &&
      !/\s/u.test(word) &&
      BENGALI_RE.test(word),
  );
}

export function isValidEnglishToken(value) {
  const word = cleanText(value, 80).toLowerCase();
  return Boolean(
    word &&
      charLength(word) <= 40 &&
      !/\s/u.test(word) &&
      LATIN_RE.test(word),
  );
}

function pushUnique(target, values) {
  for (const value of values) {
    if (target.length >= MAX_LINES) break;
    if (value && !target.includes(value)) target.push(value);
  }
}

class EntryStore {
  constructor() {
    this.byKey = new Map();
    this.firstByWord = new Map();
  }

  add(raw) {
    const headword = cleanText(raw.headword, MAX_HEADWORD);
    const language = cleanText(raw.language, 12).toLowerCase();
    if (!headword || !language) return;
    const pos = raw.pos ? cleanText(raw.pos, 40) || null : null;
    const meanings = (raw.meanings ?? [])
      .map((value) => cleanText(value, MAX_TEXT))
      .filter(Boolean);
    const translations = (raw.translations ?? [])
      .map((value) => cleanText(value, MAX_TEXT))
      .filter(Boolean);
    if (meanings.length === 0 && translations.length === 0) return;
    const key = `${language}\u0000${headword.toLowerCase()}\u0000${pos ?? ""}`;
    let entry = this.byKey.get(key);
    if (!entry) {
      entry = { headword, language, pos, meanings: [], translations: [] };
      this.byKey.set(key, entry);
    }
    pushUnique(entry.meanings, meanings);
    pushUnique(entry.translations, translations);
    const wordKey = `${language}\u0000${headword.toLowerCase()}`;
    if (!this.firstByWord.has(wordKey)) this.firstByWord.set(wordKey, entry);
  }

  // Auxiliary translation pairs (Wikipedia/Wikidata titles) attach to an
  // existing entry instead of creating a duplicate pos-less entry.
  addAux(raw) {
    const headword = cleanText(raw.headword, MAX_HEADWORD);
    const language = cleanText(raw.language, 12).toLowerCase();
    if (!headword || !language) return;
    const existing = this.firstByWord.get(`${language}\u0000${headword.toLowerCase()}`);
    if (!existing) {
      this.add({ ...raw, pos: null });
      return;
    }
    const meanings = (raw.meanings ?? [])
      .map((value) => cleanText(value, MAX_TEXT))
      .filter(Boolean);
    pushUnique(existing.meanings, meanings);
  }

  values() {
    return [...this.byKey.values()];
  }
}

export function parseKaikkiBengali(text, store, sets) {
  for (const line of text.split(/\r?\n/)) {
    if (!line.trim()) continue;
    let object;
    try {
      object = JSON.parse(line);
    } catch {
      continue;
    }
    if (object.lang_code && object.lang_code !== "bn") continue;
    const headword = cleanText(object.word, MAX_HEADWORD);
    if (!headword) continue;
    const pos = object.pos ? cleanText(object.pos, 40) : null;
    const meanings = [];
    for (const sense of object.senses ?? []) {
      for (const gloss of sense.glosses ?? []) {
        const value = cleanText(gloss, MAX_TEXT);
        if (value) meanings.push(value);
      }
    }
    if (meanings.length > 0) {
      store.add({ headword, language: "bn", pos, meanings, translations: [] });
    }
    for (const form of object.forms ?? []) {
      const value = cleanText(form.form, 80).toLowerCase();
      if (isValidBengaliToken(value)) sets.bnValid.add(value);
    }
  }
}

export function parseBnEnDictionary(text, store, sets) {
  const reversed = new Map();
  for (const line of text.split(/\r?\n/)) {
    if (!line.trim()) continue;
    let object;
    try {
      object = JSON.parse(line);
    } catch {
      continue;
    }
    const bn = cleanText(object.bn, MAX_HEADWORD);
    const en = cleanText(object.en, MAX_HEADWORD);
    const pos = object.pos ? cleanText(object.pos, 40) : null;
    const definition = cleanText(object.def, MAX_TEXT);
    if (bn) {
      const meanings = [];
      if (en) meanings.push(en);
      if (definition && definition.toLowerCase() !== en.toLowerCase()) {
        meanings.push(definition);
      }
      if (meanings.length > 0) {
        store.add({ headword: bn, language: "bn", pos, meanings, translations: [] });
      }
      if (isValidBengaliToken(bn)) sets.bnValid.add(bn.toLowerCase());
    }
    if (en && bn) {
      const key = `${en.toLowerCase()}\u0000${pos ?? ""}`;
      let group = reversed.get(key);
      if (!group) {
        group = { headword: en, pos, values: [] };
        reversed.set(key, group);
      }
      if (!group.values.includes(bn) && group.values.length < MAX_LINES) {
        group.values.push(bn);
      }
      if (isValidBengaliToken(bn)) sets.bnValid.add(bn.toLowerCase());
      if (isValidEnglishToken(en)) sets.enValid.add(en.toLowerCase());
    }
  }
  for (const group of reversed.values()) {
    store.add({
      headword: group.headword,
      language: "en",
      pos: group.pos,
      meanings: group.values,
      translations: [],
    });
  }
}

export function parseWikidict(text, store, sets) {
  for (const line of text.split(/\r?\n/)) {
    if (!line.trim()) continue;
    const parts = line.split("\t");
    if (parts.length < 2) continue;
    const bn = cleanText(parts[0], MAX_HEADWORD);
    const en = cleanText(parts[parts.length - 1], MAX_HEADWORD);
    if (!bn || !en) continue;
    if (/^(Category|Wikipedia|Template|বিষয়শ্রেণী|উইকিপিডিয়া|টেমপ্লেট):/u.test(bn)) continue;
    if (/^(Category|Wikipedia|Template):/u.test(en)) continue;
    if (/\p{Nd}/u.test(bn) || /\p{Nd}/u.test(en)) continue;
    store.addAux({ headword: bn, language: "bn", meanings: [en] });
    store.addAux({ headword: en, language: "en", meanings: [bn] });
    if (isValidBengaliToken(bn)) sets.bnValid.add(bn.toLowerCase());
    if (isValidEnglishToken(en)) sets.enValid.add(en.toLowerCase());
  }
}

export function extractKaikkiEnglish(object) {
  if (!object || typeof object !== "object") return null;
  if (object.lang_code && object.lang_code !== "en") return null;
  const headword = cleanText(object.word, MAX_HEADWORD);
  if (!headword) return null;
  const bengali = [];
  const collect = (list) => {
    if (!Array.isArray(list)) return;
    for (const translation of list) {
      if (!translation || typeof translation !== "object") continue;
      if (translation.code !== "bn" && translation.lang !== "Bengali") continue;
      const word = cleanText(translation.word || translation.alt, 200);
      if (word && HAS_BENGALI_RE.test(word)) bengali.push(word);
    }
  };
  collect(object.translations);
  for (const sense of object.senses ?? []) collect(sense.translations);
  if (bengali.length === 0) return null;
  return {
    headword,
    pos: object.pos ? cleanText(object.pos, 40) : null,
    bengali,
    forms: (object.forms ?? [])
      .map((form) => cleanText(form.form, 80).toLowerCase())
      .filter((value) => isValidEnglishToken(value)),
  };
}

export async function parseKaikkiEnglishFile(path, store, sets) {
  const reader = createInterface({
    input: createReadStream(path).pipe(createGunzip()),
    crlfDelay: Infinity,
  });
  for await (const line of reader) {
    if (!line.trim()) continue;
    let object;
    try {
      object = JSON.parse(line);
    } catch {
      continue;
    }
    const parsed = extractKaikkiEnglish(object);
    if (!parsed) continue;
    store.add({
      headword: parsed.headword,
      language: "en",
      pos: parsed.pos,
      meanings: parsed.bengali,
      translations: [],
    });
    for (const form of parsed.forms) sets.enValid.add(form);
    for (const translation of parsed.bengali) {
      const token = cleanText(translation, 80).toLowerCase();
      if (isValidBengaliToken(token)) sets.bnValid.add(token);
    }
  }
}

export function parseBnWordFrequency(text) {
  const frequency = new Map();
  for (const line of text.split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed) continue;
    const [wordRaw, rankRaw] = trimmed.split(/\s+/);
    const word = cleanText(wordRaw, 80).toLowerCase();
    const rank = Number.parseInt(rankRaw, 10);
    if (!isValidBengaliToken(word) || !Number.isFinite(rank) || rank <= 0) continue;
    frequency.set(word, Math.max(frequency.get(word) ?? 0, rank));
  }
  return frequency;
}

export function parseEnAospFrequency(text) {
  const frequency = new Map();
  for (const line of text.split(/\r?\n/)) {
    if (!line || line.startsWith("#")) continue;
    const [wordRaw, rankRaw] = line.trim().split(/\s+/);
    const word = cleanText(wordRaw, 80).toLowerCase();
    const rank = Number.parseInt(rankRaw, 10);
    if (!isValidEnglishToken(word) || !Number.isFinite(rank) || rank <= 0) continue;
    frequency.set(word, Math.max(frequency.get(word) ?? 0, rank));
  }
  return frequency;
}

// Romanized Bangla words are valid-word guards only: they are deliberately
// left out of the frequency table so the core never offers them as typo
// correction targets.
export function parseBnRomanized(text) {
  const words = new Set();
  for (const line of text.split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed) continue;
    const [wordRaw] = trimmed.split(/\s+/);
    const word = cleanText(wordRaw, 80).toLowerCase();
    if (isValidEnglishToken(word)) words.add(word);
  }
  return words;
}

function sortEntries(entries) {
  return [...entries].sort(
    (a, b) =>
      a.language.localeCompare(b.language) ||
      a.headword.localeCompare(b.headword) ||
      (a.pos ?? "").localeCompare(b.pos ?? ""),
  );
}

export function buildValidWords(forcedBn, forcedEn, bnFrequency, enFrequency) {
  const valid = new Set();
  const add = (word) => {
    if (valid.size >= MAX_VALID_WORDS || valid.has(word)) return false;
    valid.add(word);
    return true;
  };
  for (const word of [...forcedBn].sort()) add(word);
  for (const word of [...forcedEn].sort()) add(word);
  const remaining = MAX_VALID_WORDS - valid.size;
  if (remaining <= 0) return [...valid].sort();

  const bnByRank = [...bnFrequency.entries()]
    .filter(([word]) => !valid.has(word))
    .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]));
  const enByRank = [...enFrequency.entries()]
    .filter(([word]) => !valid.has(word))
    .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]));

  const bnBudget = Math.floor(remaining * 0.62);
  const enBudget = remaining - bnBudget;
  let addedBn = 0;
  let addedEn = 0;
  for (const [word] of bnByRank) {
    if (addedBn >= bnBudget || valid.size >= MAX_VALID_WORDS) break;
    if (add(word)) addedBn += 1;
  }
  for (const [word] of enByRank) {
    if (addedEn >= enBudget || valid.size >= MAX_VALID_WORDS) break;
    if (add(word)) addedEn += 1;
  }
  for (const [word] of bnByRank) {
    if (valid.size >= MAX_VALID_WORDS) break;
    add(word);
  }
  for (const [word] of enByRank) {
    if (valid.size >= MAX_VALID_WORDS) break;
    add(word);
  }
  return [...valid].sort();
}

export function extractTarEntry(tar, wantedName) {
  let offset = 0;
  while (offset + 512 <= tar.length) {
    const header = tar.subarray(offset, offset + 512);
    if (header.every((byte) => byte === 0)) break;
    const name = header
      .subarray(0, 100)
      .toString("utf8")
      .replace(/\0.*$/u, "");
    const sizeText = header
      .subarray(124, 136)
      .toString("ascii")
      .replace(/\0.*$/u, "")
      .trim();
    const size = Number.parseInt(sizeText || "0", 8);
    if (!Number.isFinite(size) || size < 0) break;
    const dataStart = offset + 512;
    if (name === wantedName) {
      return tar.subarray(dataStart, dataStart + size);
    }
    offset = dataStart + Math.ceil(size / 512) * 512;
  }
  throw new Error(`tar entry not found: ${wantedName}`);
}

export function readBnEnDictionaryTarGz(path) {
  const tar = gunzipSync(readFileSync(path));
  return extractTarEntry(tar, "package/data/dictionary.jsonl").toString("utf8");
}

function sha256File(path) {
  return createHash("sha256").update(readFileSync(path)).digest("hex");
}

export async function ensureSource(source, cacheDir, refresh = false) {
  mkdirSync(cacheDir, { recursive: true });
  const destination = join(cacheDir, source.filename);
  if (existsSync(destination) && !refresh) {
    const actual = sha256File(destination);
    if (actual !== source.sha256) {
      throw new Error(
        `source hash mismatch for ${source.filename}: expected ${source.sha256}, got ${actual}`,
      );
    }
    return destination;
  }
  const temporary = `${destination}.part`;
  console.log(`downloading ${source.filename}...`);
  const response = await fetch(source.url, { redirect: "follow" });
  if (!response.ok || !response.body) {
    throw new Error(`download failed for ${source.filename}: HTTP ${response.status}`);
  }
  await pipeline(Readable.fromWeb(response.body), createWriteStream(temporary));
  const actual = sha256File(temporary);
  if (actual !== source.sha256) {
    rmSync(temporary, { force: true });
    throw new Error(
      `downloaded source hash mismatch for ${source.filename}: expected ${source.sha256}, got ${actual}`,
    );
  }
  renameSync(temporary, destination);
  return destination;
}

function parseArgs(argv) {
  const args = {};
  for (let index = 0; index < argv.length; index += 1) {
    const token = argv[index];
    if (token === "--help" || token === "-h") {
      args.help = true;
      continue;
    }
    if (token === "--refresh") {
      args.refresh = true;
      continue;
    }
    if (token === "--keep-work") {
      args.keepWork = true;
      continue;
    }
    if (!token.startsWith("--")) {
      throw new Error(`unexpected argument: ${token}`);
    }
    const key = token.slice(2);
    const value = argv[index + 1];
    if (value === undefined || value.startsWith("--")) {
      throw new Error(`missing value for ${token}`);
    }
    args[key] = value;
    index += 1;
  }
  return args;
}

function usage() {
  return `Usage: node scripts/build-open-dictionary-pack.mjs [options]

Options:
  --cache-dir <dir>   Source download/cache folder (default: OS temp/lekhok-dict-cache)
  --out <path>        Output .lekhokdict path (default: ./${PACK_ID}-${PACK_VERSION}.lekhokdict)
  --refresh           Re-download cached sources (hash verified)
  --keep-work         Keep normalized entries/valid-words/frequency files
  -h, --help          Show this help

Pinned sources:
${Object.values(SOURCES)
  .map((source) => `  - ${source.filename}: ${source.url}`)
  .join("\n")}
`;
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  if (args.help) {
    process.stdout.write(usage());
    return;
  }
  const scriptDir = dirname(fileURLToPath(import.meta.url));
  const cacheDir = resolve(args["cache-dir"] ?? join(tmpdir(), "lekhok-dict-cache"));
  const outPath = resolve(args.out ?? `${PACK_ID}-${PACK_VERSION}.lekhokdict`);
  const workDir = mkdtempSync(join(tmpdir(), "lekhok-dict-work-"));

  try {
    const paths = {};
    for (const [key, source] of Object.entries(SOURCES)) {
      paths[key] = await ensureSource(source, cacheDir, Boolean(args.refresh));
    }

    const store = new EntryStore();
    const sets = { bnValid: new Set(), enValid: new Set() };

    parseKaikkiBengali(readFileSync(paths.kaikkiBengali, "utf8"), store, sets);
    parseBnEnDictionary(readBnEnDictionaryTarGz(paths.bnEnDictionary), store, sets);
    await parseKaikkiEnglishFile(paths.kaikkiEnglish, store, sets);
    parseWikidict(readFileSync(paths.wikidict, "utf8"), store, sets);

    const bnFrequency = parseBnWordFrequency(
      gunzipSync(readFileSync(paths.bnWordFreq)).toString("utf8"),
    );
    const enFrequency = parseEnAospFrequency(
      gunzipSync(readFileSync(paths.enAosp)).toString("utf8"),
    );
    const romanWords = parseBnRomanized(
      gunzipSync(readFileSync(paths.bnRoman)).toString("utf8"),
    );
    for (const word of romanWords) sets.enValid.add(word);

    const entries = store.values();
    for (const entry of entries) {
      if (entry.language === "bn" && isValidBengaliToken(entry.headword)) {
        sets.bnValid.add(entry.headword.toLowerCase());
      }
      if (entry.language === "en" && isValidEnglishToken(entry.headword)) {
        sets.enValid.add(entry.headword.toLowerCase());
      }
    }
    if (entries.length > 250_000) throw new Error(`entry limit exceeded: ${entries.length}`);
    const validWords = buildValidWords(
      sets.bnValid,
      sets.enValid,
      bnFrequency,
      enFrequency,
    );
    const validSet = new Set(validWords);
    const frequency = [];
    for (const [word, rank] of [...bnFrequency.entries()]
      .filter(([word]) => validSet.has(word))
      .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
      .slice(0, MAX_FREQUENCY_ROWS_PER_LANGUAGE)) {
      frequency.push([word, rank]);
    }
    for (const [word, rank] of [...enFrequency.entries()]
      .filter(([word]) => validSet.has(word))
      .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
      .slice(0, MAX_FREQUENCY_ROWS_PER_LANGUAGE)) {
      frequency.push([word, rank]);
    }

    const entriesPath = join(workDir, "entries.jsonl");
    const validPath = join(workDir, "valid-words.txt");
    const frequencyPath = join(workDir, "frequency.tsv");
    writeFileSync(
      entriesPath,
      `${sortEntries(entries)
        .map((entry) => JSON.stringify(entry))
        .join("\n")}\n`,
      "utf8",
    );
    writeFileSync(validPath, `${validWords.join("\n")}\n`, "utf8");
    writeFileSync(
      frequencyPath,
      `${frequency
        .sort((a, b) => a[0].localeCompare(b[0]))
        .map(([word, rank]) => `${word}\t${rank}`)
        .join("\n")}\n`,
      "utf8",
    );

    mkdirSync(dirname(outPath), { recursive: true });
    const builder = join(scriptDir, "build-dictionary-pack.mjs");
    const result = spawnSync(
      process.execPath,
      [
        builder,
        "--entries",
        entriesPath,
        "--valid-words",
        validPath,
        "--frequency",
        frequencyPath,
        "--id",
        PACK_ID,
        "--version",
        PACK_VERSION,
        "--license",
        PACK_LICENSE,
        "--source",
        PACK_SOURCE,
        "--attribution",
        PACK_ATTRIBUTION,
        "--out",
        outPath,
      ],
      { encoding: "utf8" },
    );
    if (result.status !== 0) {
      throw new Error(result.stderr.trim() || result.stdout.trim() || "pack builder failed");
    }
    if (result.stdout.trim()) process.stdout.write(result.stdout);
    if (result.stderr.trim()) process.stderr.write(result.stderr);

    const bytes = readFileSync(outPath);
    const pack = JSON.parse(bytes.toString("utf8"));
    if (pack.schema !== 1 || pack.id !== PACK_ID || pack.version !== PACK_VERSION) {
      throw new Error("built pack manifest failed verification");
    }
    if (bytes.length > 64 * 1024 * 1024) {
      throw new Error(`built pack exceeds 64 MB: ${bytes.length}`);
    }
    if (pack.entries.length > 250_000 || pack.validWords.length > 400_000) {
      throw new Error("built pack exceeds core limits");
    }
    const sha256 = createHash("sha256").update(bytes).digest("hex");
    const bnEntries = entries.filter((entry) => entry.language === "bn").length;
    const enEntries = entries.filter((entry) => entry.language === "en").length;
    process.stdout.write(
      `pack ${outPath} (${bytes.length} bytes, ${entries.length} entries: ${bnEntries} bn / ${enEntries} en, ${validWords.length} valid words, ${frequency.length} frequency rows, sha256 ${sha256})\n`,
    );
  } finally {
    if (!args.keepWork) rmSync(workDir, { recursive: true, force: true });
  }
}

const selfPath = fileURLToPath(import.meta.url);
const invokedPath = process.argv[1] ? resolve(process.argv[1]) : "";
if (invokedPath && invokedPath.toLowerCase() === selfPath.toLowerCase()) {
  main().catch((error) => {
    console.error(`open dictionary pack build failed: ${error.message}`);
    process.exit(1);
  });
}
