import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import {
  PACK_LICENSE,
  SOURCES,
  buildValidWords,
  cleanText,
  extractKaikkiEnglish,
  extractTarEntry,
  isValidBengaliToken,
  isValidEnglishToken,
  parseBnEnDictionary,
  parseBnRomanized,
  parseBnWordFrequency,
  parseEnAospFrequency,
  parseKaikkiBengali,
  parseWikidict,
} from "../../scripts/build-open-dictionary-pack.mjs";

const builderPath = fileURLToPath(
  new URL("../../scripts/build-dictionary-pack.mjs", import.meta.url),
);
const openBuilderPath = fileURLToPath(
  new URL("../../scripts/build-open-dictionary-pack.mjs", import.meta.url),
);

function makeStore() {
  const store = {
    entries: [],
    keys: new Set(),
    byWord: new Map(),
    add(raw) {
      const headword = cleanText(raw.headword, 120);
      const language = cleanText(raw.language, 12).toLowerCase();
      const pos = raw.pos ? cleanText(raw.pos, 40) : null;
      const meanings = (raw.meanings ?? []).map((v) => cleanText(v, 350)).filter(Boolean);
      const translations = (raw.translations ?? [])
        .map((v) => cleanText(v, 350))
        .filter(Boolean);
      if (!headword || !language || (meanings.length === 0 && translations.length === 0)) return;
      const key = `${language}\u0000${headword.toLowerCase()}\u0000${pos ?? ""}`;
      let entry = this.entries.find(
        (e) =>
          e.language === language &&
          e.headword.toLowerCase() === headword.toLowerCase() &&
          (e.pos ?? "") === (pos ?? ""),
      );
      if (!entry) {
        entry = { headword, language, pos, meanings: [], translations: [] };
        this.entries.push(entry);
      }
      for (const value of meanings) {
        if (entry.meanings.length < 12 && !entry.meanings.includes(value)) {
          entry.meanings.push(value);
        }
      }
      for (const value of translations) {
        if (entry.translations.length < 12 && !entry.translations.includes(value)) {
          entry.translations.push(value);
        }
      }
      const wordKey = `${language}\u0000${headword.toLowerCase()}`;
      if (!this.byWord.has(wordKey)) this.byWord.set(wordKey, entry);
      this.keys.add(key);
    },
    addAux(raw) {
      const headword = cleanText(raw.headword, 120);
      const language = cleanText(raw.language, 12).toLowerCase();
      const existing = this.byWord.get(`${language}\u0000${headword.toLowerCase()}`);
      if (!existing) {
        this.add({ ...raw, pos: null });
        return;
      }
      const meanings = (raw.meanings ?? []).map((v) => cleanText(v, 350)).filter(Boolean);
      for (const value of meanings) {
        if (existing.meanings.length < 12 && !existing.meanings.includes(value)) {
          existing.meanings.push(value);
        }
      }
    },
    values() {
      return this.entries;
    },
  };
  return store;
}

test("open dictionary source pins are present and open-license only", () => {
  const script = readFileSync(openBuilderPath, "utf8");
  assert.match(script, /kaikki\.org\/dictionary\/Bengali/);
  assert.match(script, /kaikki\.org\/dictionary\/English/);
  assert.match(script, /bn-en-dictionary-1\.0\.2\.tgz/);
  assert.match(script, /wikidict-en/);
  assert.match(script, /bn_full_v2\.txt\.gz/);
  assert.match(script, /en_aosp\.txt\.gz/);
  assert.match(script, /bn_rom\.txt\.gz/);
  assert.doesNotMatch(script, /MinhasKamal|GPL|CC-BY-NC/i);
  for (const source of Object.values(SOURCES)) {
    assert.match(source.url, /^https:\/\//);
    assert.match(source.sha256, /^[0-9a-f]{64}$/);
  }
  for (const component of PACK_LICENSE.split(/\s+AND\s+/)) {
    assert.ok(
      [
        "Apache-2.0",
        "CC-BY-SA-4.0",
        "CC-BY-SA-3.0",
        "CC-BY-4.0",
        "CC0-1.0",
        "GFDL-1.3",
        "MIT",
      ].includes(component),
      `unexpected license component ${component}`,
    );
  }
});

test("dictionary pack builder accepts compound open licenses and rejects unknown ones", () => {
  const dir = mkdtempSync(join(tmpdir(), "lekhok-dict-test-"));
  try {
    const entries = join(dir, "entries.jsonl");
    const valid = join(dir, "valid.txt");
    const frequency = join(dir, "frequency.tsv");
    const out = join(dir, "test.lekhokdict");
    writeFileSync(
      entries,
      `${JSON.stringify({
        headword: "receive",
        language: "en",
        pos: "verb",
        meanings: ["গ্রহণ করা"],
        translations: ["গ্রহণ করা"],
      })}\n`,
    );
    writeFileSync(valid, "receive\nspelling\n");
    writeFileSync(frequency, "receive\t100\n");
    const args = [
      builderPath,
      "--entries",
      entries,
      "--valid-words",
      valid,
      "--frequency",
      frequency,
      "--id",
      "test-combined",
      "--version",
      "1.0",
      "--license",
      "CC-BY-SA-4.0 AND CC0-1.0 AND Apache-2.0",
      "--source",
      "https://example.invalid/source",
      "--attribution",
      "Test contributors",
      "--out",
      out,
    ];
    const ok = spawnSync(process.execPath, args, { encoding: "utf8" });
    assert.equal(ok.status, 0, ok.stderr);
    const pack = JSON.parse(readFileSync(out, "utf8"));
    assert.equal(pack.license, "CC-BY-SA-4.0 AND CC0-1.0 AND Apache-2.0");
    assert.equal(pack.entries[0].headword, "receive");

    const bad = spawnSync(
      process.execPath,
      [...args.slice(0, args.indexOf("--license") + 1), "CC-BY-NC-4.0", ...args.slice(args.indexOf("--license") + 2)],
      { encoding: "utf8" },
    );
    assert.notEqual(bad.status, 0);
    assert.match(bad.stderr, /not a recognized open-license combination/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("source normalization keeps entries, forms and typo-guard word lists", () => {
  assert.equal(isValidBengaliToken("বাংলা"), true);
  assert.equal(isValidBengaliToken("bangla"), false);
  assert.equal(isValidEnglishToken("Receive"), true);
  assert.equal(isValidEnglishToken("receive!"), false);

  const kaikkiBn = [
    JSON.stringify({
      word: "অভিধান",
      lang_code: "bn",
      pos: "noun",
      senses: [{ glosses: ["dictionary", "reference work"] }],
      forms: [{ form: "অভিধানের" }, { form: "obhidhan" }],
    }),
  ].join("\n");
  const store = makeStore();
  const sets = { bnValid: new Set(), enValid: new Set() };
  parseKaikkiBengali(kaikkiBn, store, sets);
  assert.equal(store.values().length, 1);
  assert.deepEqual(store.values()[0].meanings, ["dictionary", "reference work"]);
  assert.equal(sets.bnValid.has("অভিধানের"), true);
  assert.equal(sets.bnValid.has("obhidhan"), false);

  parseBnEnDictionary(
    [
      JSON.stringify({
        en: "dictionary",
        bn: "অভিধান",
        pos: "noun",
        def: "A reference work.",
      }),
      JSON.stringify({
        en: "dictionary",
        bn: "ডিকশনারী",
        pos: "noun",
        def: "A reference work.",
      }),
    ].join("\n"),
    store,
    sets,
  );
  assert.equal(store.values().some((e) => e.language === "en" && e.headword === "dictionary"), true);
  const enEntry = store.values().find((e) => e.language === "en" && e.headword === "dictionary");
  assert.deepEqual(enEntry.meanings, ["অভিধান", "ডিকশনারী"]);

  parseWikidict("বাংলাদেশ\tBangladesh\n", store, sets);
  parseWikidict("বাংলাদেশ\tBangladesh\n", store, sets);
  const bnEntries = store.values().filter((e) => e.language === "bn" && e.headword === "বাংলাদেশ");
  assert.equal(bnEntries.length, 1);
  assert.deepEqual(bnEntries[0].meanings, ["Bangladesh"]);

  const english = extractKaikkiEnglish({
    word: "receive",
    lang_code: "en",
    pos: "verb",
    senses: [{ translations: [{ code: "bn", lang: "Bengali", word: "গ্রহণ করা" }] }],
    forms: [{ form: "receives" }],
  });
  assert.deepEqual(english.bengali, ["গ্রহণ করা"]);
  assert.deepEqual(english.forms, ["receives"]);
});

test("valid words include guards and frequency rows, and helper parsers read gzip text", () => {
  const bnFreq = parseBnWordFrequency("বাংলা 500\nবাংলাদেশ 300\n123 9\n");
  assert.deepEqual([...bnFreq.keys()].sort(), ["বাংলা", "বাংলাদেশ"].sort());
  const enFreq = parseEnAospFrequency("# header\nthe 222\nreceive 137\nbad! 1\n");
  assert.equal(enFreq.get("the"), 222);
  assert.equal(enFreq.has("bad!"), false);
  const roman = parseBnRomanized("amar 100\ntumi 50\n");
  assert.equal(roman.has("amar"), true);
  assert.equal(roman.has("tumi"), true);
  const valid = buildValidWords(
    new Set(["বাংলা"]),
    new Set(["receive", ...roman]),
    bnFreq,
    enFreq,
  );
  assert.equal(valid.includes("বাংলা"), true);
  assert.equal(valid.includes("receive"), true);
  assert.equal(valid.includes("amar"), true);
  assert.equal(valid.includes("বাংলাদেশ"), true);

  // Minimal tar reader extracts the named file from a synthetic archive.
  const name = "package/data/dictionary.jsonl";
  const data = Buffer.from('{"bn":"বাংলা"}\n', "utf8");
  const header = Buffer.alloc(512);
  header.write(name, 0, "utf8");
  header.write("0000644\0", 100, "ascii");
  header.write("0000000\0", 108, "ascii");
  header.write("0000000\0", 116, "ascii");
  header.write(`${data.length.toString(8).padStart(11, "0")}\0`, 124, "ascii");
  header.write("0", 156, "ascii");
  header.write("ustar\0", 257, "ascii");
  const tar = Buffer.concat([header, data, Buffer.alloc((512 - (data.length % 512)) % 512)]);
  assert.equal(extractTarEntry(tar, name).toString("utf8"), data.toString("utf8"));
});
