# Lekhok open offline dictionary pack — 2026.12.16 (EN↔BN)

**Channel:** preview open-data pack (not an app version release).
**Pack id:** `lekhok-open-bn-en`
**Version:** `2026.12.16`
**File:** `lekhok-open-bn-en-2026.12.16.lekhokdict`
**Size:** 20,664,261 bytes
**SHA-256:** `e58f204c7510c8bc7019420fb998e32f898a814ad642f8f9b525765b32424cfe`
**License (data):** `CC-BY-SA-4.0 AND CC-BY-SA-3.0 AND CC-BY-4.0 AND CC0-1.0 AND Apache-2.0`
Lekhok code remains MIT; data licenses are recorded in the pack manifest.

## Install

1. Download the pack and `SHA256SUMS.txt` from
   https://github.com/rjruet/compilot-release/releases/tag/dictionary-2026.12.16
   and verify the SHA-256.
2. In Lekhok open **Settings → Offline Dictionary → Install** and choose the
   `.lekhokdict` file.
3. Enable **Offline dictionary meanings** and/or **Dictionary typo
   suggestions** (both off by default).
4. In the editor select a word or place the caret on a word and press
   ``Ctrl+Shift+` `` for local meanings; the configured AI model is asked only
   on a local miss when AI is enabled and the field is not
   sensitive/incognito.

## Contents

- 79,993 entries: 40,748 Bengali→English and 39,245 English→Bengali.
- 398,000 valid forms (plus entry headwords; 446,013 core valid words).
- 40,000 frequency rows (20,000 per language) used for typo-candidate ranking.
- Dictionary typo suggestions target only frequency-ranked words, keep the
  first character, and ignore unranked Banglish guard words.

## Sources and attribution

- English Wiktionary's Bengali and English extracts via
  [kaikki.org](https://kaikki.org/) — Wiktionary contributors, CC BY-SA 4.0 /
  GFDL.
- [`bn-en-dictionary` 1.0.2](https://www.npmjs.com/package/bn-en-dictionary) —
  Wiktionary + Bengal Bird, CC BY-SA 3.0.
- [Wikidata interwiki title pairs](https://github.com/open-dict-data/wikidict-en)
  — Wikidata contributors, CC0 1.0.
- AOSP LatinIME English word list — Android Open Source Project, Apache-2.0.
- [wmkeyboard-data](https://github.com/wasi-master/wmkeyboard-data):
  `tahmid02016/bangla-wordlist` (public domain), Leipzig Corpora Collection
  frequency counts (CC BY 4.0), and `bangla-english-banglish-pairs` Romanized
  Bangla guards (CC BY 4.0).

## Reproduce

```powershell
node scripts/build-open-dictionary-pack.mjs `
  --cache-dir <source-cache> `
  --out lekhok-open-bn-en-2026.12.16.lekhokdict
```

The script pins each source URL and SHA-256, downloads/caches and verifies
them, normalizes entries/valid words/frequency, and delegates final manifest
validation and deterministic writing to `scripts/build-dictionary-pack.mjs`.
The builder fails closed on a missing file, hash mismatch, unknown license, or
size/entry/valid-word cap overflow.

## Evidence

- Pack built locally: 20,664,261 bytes; 79,993 entries; 398,000 valid words;
  40,000 frequency rows; manifest license/source/attribution present.
- Core verification on the real pack: lexicon build 517 ms; lookups 0.002–0.006
  ms; dictionary typo smoke `I recieve it` → `receive` 0.493 ms,
  `I definately agree` → `definitely` 0.712 ms; Banglish strings produce no
  fixes.
- Local gate: core 184 passed / 2 ignored (+152 with `--no-default-features`);
  desktop 115 passed / 5 ignored; npm build + 41 tests; FFI 12/1 ignored + 2
  conformance; Windows IME 23 passed + release DLL built; caret icon 23 passed
  / 2 ignored; bench PASS (175 samples; p95 0.015 ms); fmt and privacy PASS;
  Android 3-ABI core rebuilt and sync PASS; 29 JVM tests passed; debug APK
  BUILD SUCCESSFUL.
- Public release asset downloaded and verified against `SHA256SUMS.txt`.

## Known limitations

- No Bengali→Bengali definitions yet (Bengali Wiktionary dump is not parsed).
- The ≥500-case EN/BN typo/false-correction benchmark is still pending; the
  evidence above is a targeted smoke check.
- Installed-app UI checks in named apps were not run; no workflow is Verified.
- Android `FullCorpusInstrumentedTest` was not rerun on a device/emulator.
- This pack is not bundled in the installer; users download and install it
  explicitly. The release tag `dictionary-2026.12.16` does not start with `v`,
  so the app updater's atom feed parser ignores it.
