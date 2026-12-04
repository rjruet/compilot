# Bench: offline accuracy and latency harness

Phase 0 of the competitive plan. This crate links the real `lekhok-core`
`Engine`, runs JSONL corpora, and writes a reproducible JSON report. It never
touches the network and never creates a user profile.

## Why two splits

| Split | What it measures | How to read it |
|---|---|---|
| `seed` | Regression safety on continuations derived from the engine's own seed lines | **Do not treat as product quality.** It is high because the corpus is aligned with the seed; it only proves nothing broke. |
| `heldout` | Generalization on everyday lines that are **not** in the seed corpus | The honest number, and the number that must improve in Phase 2. Since 2026-11-25 a fresh profile scores **0.0%** here because the seed dictionaries were removed; see "Seed removal" below. |

The baseline below is the **pre-seed-removal** reference (2026-11-22, release build):

```
seed     top1 97.9%  top3 99.0%  MRR 0.985  savings 87.4%  (97 cases)
heldout  top1  7.5%  top3 15.0%  MRR 0.113  savings  5.0%  (40 cases)
english  top1 96.6%  top3 98.3%  MRR 0.975  (59 cases)
typos    precision 100%  recall 100%  false corrections 0.00/100 words
grammar  precision 100%  recall 100%  F0.5 1.000  false fixes 0.00/100 words
bengali  typos 12 cases, 100% precision/recall; grammar 13 cases, F0.5 1.000
latency  p50 0.11 ms  p95 0.62 ms  p99 1.33 ms (175 samples)
predict  p50 0.67 ms  p95 2.05 ms  mean 0.92 ms (640 calls)
```

Latest local run on 2026-11-22 after the Phase 0–4 batch: `latency p50 0.082
ms, p95 0.635 ms, p99 0.974 ms`; the gate still passes. Do not replace the
stored baseline with a single quiet-machine run without a written comparison.

### Seed removal — 2026-11-25

`COMMON_WORDS`, `EXTRA_WORDS`, `BENGALI_WORDS`, `SEED_LINES` and
`Predictor::merge_seed()` were deleted (`gaps.md` Appendix E). Tier 0 now starts
empty on a fresh install and learns only from the writer's own text.

Consequence for this harness: **the next-word floors were reset to 0**, so
`--check` still reports `gate: PASS`, but that PASS carries no accuracy meaning
for next-word. The 2026-12-04 run measured:

```
next     top1 0.0%  top3 0.0%  MRR 0.000  (137 cases)
heldout  top1 0.0%  top3 0.0%  MRR 0.000  (40 cases)
english  top1 0.0%  top3 0.0%  MRR 0.000  (59 cases)
typos / grammar / LID / latency gates unchanged and still meaningful
```

Do not quote 7.5% or 96.6% as the current product state. They are the
pre-removal reference that the Phase 2 target is stated against until a
post-removal Phase 1 baseline is recorded on a warm learner profile.

The held-out result is the important one: with the seed gone, the n-gram engine
only generalizes from text it has actually seen. Phase 2 adds the neural
reranker and is gated on raising the held-out split, not the seed split.

The **English** slice is scored separately (`englishTop1`, `englishTop3`),
and so are **Bengali typos** and **Bengali grammar** (`bengaliTypo*`,
`bengaliGrammarF0_5`). A run with fewer than the configured minimum Bengali or
English cases fails the gate.

> The corpora are hand-authored seeds for harness bring-up. Replace them with
> the licensed benchmark set before publishing competitive numbers. Keep the
> held-out split frozen and out of any training or seed data.

## Metrics

### Next-word / phrase

A candidate matches an expected continuation when, after case folding and
whitespace normalization, it equals the expected text or continues from it at a
word boundary. Trailing sentence punctuation is excluded until punctuation is
scored separately (Phase 3/4).

- **top1 / top3** — first matching candidate at rank 1 / within rank 3.
- **MRR** — mean of `1 / rank` of the first match; 0 when nothing matches.
- **keystroke savings** — oracle proxy on the matched expected continuation:
  `(min(suggestion_chars, expected_chars) - replace_chars) / expected_chars`,
  only when the match is rank 1. It measures the continuation, not the whole
  line.

### Typos

- Cases with `expected` must offer that word among `Correction` suggestions.
- Cases without `expected` are clean text; any correction is a false positive.
- `precision = TP / (TP + FP)`, `recall = TP / (TP + FN)`.
- `falseCorrectionsPer100Words` counts false positives on clean cases.

### Grammar

`Engine::review_line` must return exactly the expected line, or `None` for
clean text. Sentence-level `precision`, `recall`, and `F0.5` (precision weighted
twice as heavily) are reported. `falseFixesPer100Words` counts wrong changes on
clean cases.

### Latency

Wall time of `Engine::predict` per case. Grammar review is on demand and is not
in the latency figure. CI allows 10 ms p95 on a shared runner; the product
target is <50 ms end-to-end including the shell.

### LID and code-switch

`lid.jsonl` contains one JSON object per line:

```json
{"text":"I am bhalo","expected":["english","english","romanized_bengali"],"note":"mixed"}
```

`expected` has exactly one label per Unicode word: `english`, `bengali`,
`romanized_bengali`, or `other`. The harness reports token accuracy and a
mixed/code-switch subset. The current floor is `lidAccuracy: 0.95` with at least
20 cases. This is a lexicon + script classifier, not a trained LID model; see
`core/src/language.rs`.

### Domain slices

`bench/corpora/domains/*.jsonl` holds 20 synthetic domain corpora (60 cases):
legal, medical, technology, social, finance, education, news, sports, travel,
food, retail, support, HR, real estate, automotive, gaming, entertainment,
science, government, and personal. They use the normal next-word schema and are
reported per slice. These are hand-authored, not licensed production corpora;
the report is a coverage/dashboard signal, not a quality claim. The gate requires
20 slices with at least two cases each.

### 20 language packs

```powershell
cargo run --release --manifest-path bench/Cargo.toml --bin langpacks
```

`languages.jsonl` has 60 synthetic cases, three for each of the 20 packs. The
gate is 98% accuracy on classified tokens and at least 50% coverage. The
recorded run is 100% / 100%; this is a hand-authored floor, not a product claim.

### Corpus rights manifest

`bench/corpora/manifest.json` lists every evaluation file and its rights. A test
fails if a `.jsonl` file is not declared or if a synthetic file claims
`productionData: true`. Licensed or consented text must be added to the manifest
before it can replace the synthetic seeds.

### Tier 1 ablation

```powershell
cargo run --release --manifest-path bench/Cargo.toml --bin ablation -- --out bench/results/ablation.json
```

Compares Tier 0 with the bundled linear Tier 1 asset on the frozen next-word
corpora. The recorded run is **0.0 top-1 delta**. The model is intentionally
shadow-only: its promotion margin is unreachable, so the visible list never
changes. The gate fails if a future asset regresses top-1 by more than 0.5
points.

### Paint, battery, and A/B

See `bench/traces/README.md`. `paint_report` refuses an empty trace; `ab_report`
rejects duplicate participants and reports ties both ways. No real trace or
external A/B result is checked in.

```powershell
cargo run --release --manifest-path core/Cargo.toml --example startup_bench
```

The probe creates 20 engines, takes the first prediction on each, and reports
p50/p95/max cold-start and first-prediction times. On Windows it also reports the
process working set. Latest local result:

```text
cold_start_ms: p50=0.560 p95=0.643 max=0.715
first_predict_ms: p50=0.007 p95=0.011 max=0.040
working_set_mb: 4.8
```

## Corpus schema

`bench/corpora/*_next.jsonl`:

```json
{"textBefore":"I would like to ","expected":["book","schedule"],"language":"english","fieldKind":"normal","split":"heldout"}
```

`typos.jsonl`:

```json
{"textBefore":"I will recieve","expected":"receive"}
{"textBefore":"hello","note":"clean: no correction allowed"}
```

`grammar.jsonl`:

```json
{"text":"he dont know","expected":"he doesn't know"}
{"text":"I have a plan","note":"clean: must stay unchanged"}
```

Blank lines and lines starting with `#` are ignored. Files ending
`_next.jsonl` are merged into the next-word corpus; `typos.jsonl` and
`grammar.jsonl` are loaded by name.

## Commands

```powershell
# run and print the summary
cargo run --release --manifest-path bench/Cargo.toml

# CI gate: absolute floors + no regression beyond tolerance
cargo run --release --manifest-path bench/Cargo.toml -- --check

# refresh the stored baseline after a deliberate improvement
cargo run --release --manifest-path bench/Cargo.toml -- --write-baseline

# see every mismatch
cargo run --release --manifest-path bench/Cargo.toml -- --verbose
```

The report is written to `bench/results/latest.json` (gitignored).
`bench/baseline.json`, `bench/thresholds.json`, and the corpora are tracked.

## Reproducibility and conformance

- `deterministic_fingerprint(&Report)` serializes only deterministic quality
  fields. Latency and wall-clock timestamps are excluded.
- `quality_metrics_are_reproducible_across_two_runs` evaluates the corpus twice
  and requires identical fingerprints.
- `bench/conformance/snapshot.json` is a versioned request → prediction
  snapshot. `core-ffi/tests/conformance.rs` replays it through the UniFFI
  surface; `android/app/src/androidTest/assets/core_golden.json` is the same
  snapshot for the Android instrumented test. The FFI test also asserts the two
  copies are identical.
- Regenerate both copies only after an intentional prediction change:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/sync-conformance.ps1
```

- The 100,000-request long-run differential is the `nightly.yml` scheduled job;
  the fast 10,000-request version stays in `ci.yml`.

## Gate policy

1. `thresholds.json` holds absolute floors and a regression tolerance.
2. `baseline.json` is the last accepted run. A metric may not fall more than
   `regressionTolerance` below it.
3. Corpus size floors prevent a shrunken corpus from passing silently.
4. The held-out split has its own floor and must contain at least
   `minHeldoutCases`. **As of 2026-11-25 that floor, and the next-word,
   English, and savings floors, are all `0.0`** (see "Seed removal"). Only the
   typo, grammar, LID, latency, and corpus-size floors currently reject a
   result. A green `--check` therefore proves the engine did not crash and the
   deterministic gates held — not that next-word quality is acceptable.
5. Update the baseline only in a commit that explains the change.

## Phase 2 target

| Metric | Pre-removal (heldout) | Fresh profile today | Phase 2 gate |
|---|---|---|---|
| top1 | 7.5% | 0.0% | **≥ 35%** |
| top3 | 15.0% | 0.0% | **≥ 55%** |
| keystroke savings | 5.0% | 0.0% | **≥ 30%** |
| p95 latency | 0.19 ms | 0.005 ms (empty Tier 0) | **≤ 40 ms** with the reranker |
| memory | — | — | **≤ 250 MB** desktop |

The Phase 2 gate values are unchanged. The "pre-removal" column is the stated
reference; a fresh profile cannot reproduce it without the deleted seeds, so a
Phase 2 run must say which baseline it is claiming against. Do not lower these
gates to make a release pass; add a model or the phase is not done.
