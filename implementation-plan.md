# Lekhok implementation plan (v2 — verdict-led)

**Date:** 2026-11-22
**Supersedes:** `implementation-plan.md` dated 2026-11-21
**Controlling plan:** [docs/opencode/verdict-1.md](docs/opencode/verdict-1.md) — architecture, phase order, gates, and v1.0 targets.
**Competitive input:** [lightkey-typeahead-feature-plan-bn.md](lightkey-typeahead-feature-plan-bn.md) — feature inventory only; not a commitment to copy every feature, price, platform order, or architecture.
**Status evidence:** [gaps.md](gaps.md), [docs/implementation-status.md](docs/implementation-status.md), `bench/`, `.github/workflows/`.

> **Precedence:** if this plan and `verdict-1.md` disagree, `verdict-1.md` wins. If `verdict-1.md` and the Bengali competitor plan disagree, `verdict-1.md` wins. The repository is the only evidence of what is actually built.

---

## 0. What this rebuild changes

| Old plan | This plan |
|---|---|
| Separate Windows-only Phase 1–5 numbering | Verdict Phase 0–9 numbering and gates |
| “Repository is not a git repository”; file-only partitioning | Git worktrees/branches plus CI; file ownership only for parallel agents |
| 250 ms external ghost-paint release gate | 40 ms desktop / 80 ms mobile on the native path; 250 ms is a UIA fallback ceiling only |
| Bengali low-level hook first | TSF/IME is the primary Windows input path; hook is a fallback |
| Feature parity list without competitor mapping | Capability-by-capability scorecard against Lightkey and Typeahead, mapped to verdict phases |
| v0.2 excludes macOS/local models but has no long-range plan | Verdict’s 5-OS, 12-month phase sequence is the long-range plan |
| Trial/licensing and team features implied | v1 is free; trial, licensing, team, and enterprise are post-1.0 |

### 0.1 Decision register (conflicts resolved in favour of the verdict)

| Decision | Verdict-led choice | Rejected alternative |
|---|---|---|
| iOS network model | Local-only keyboard extension; `RequestsOpenAccess` off; no cross-app context or mic | Bengali plan’s “cloud/BYOK first” iOS strategy |
| macOS input path | InputMethodKit IME first; Accessibility overlay second | Bengali plan’s `AXUIElement` + `CGEvent`-only path |
| Windows input path | TSF/IME primary; UIA + `SendInput` fallback | Low-level hook as the primary path |
| Desktop shell | Tauri for settings/shared UI; native code owns the input path; webview never sees keystrokes | Full Tauri input path or webview-only overlay as the final product |
| Android priority | Android is an existing first-class shell and must reach desktop prediction parity | Bengali plan’s “Windows → macOS → Android” order |
| Browser coverage | UIA/TSF covers Chrome/Gmail first; a browser extension is a contingency only | Chrome/Edge extension as a committed v1 feature |
| Cloud/BYOK | Optional explicit action only, off by default, never on the keystroke path; no cloud autocomplete | Cloud-first or BYOK-as-default completion |
| Pricing | Free v1, no trial/licence/account | 30-day trial and licence key in the MVP |
| Language sequence | 20 languages in Phase 3; 80+ in Phase 8 | 80+ languages in Phase 3 |
| Latency | 40 ms desktop / 80 ms mobile end-to-end on the native path | Using 250 ms UIA fallback latency as the product target |

---

## 1. Product thesis and hard rules

From `verdict-1.md`:

- **Thesis:** the fastest, most accurate, private bilingual keyboard.
- **Tier 0:** deterministic n-gram/phrase/spelling floor. Zero model, zero network, zero permissions. It must never regress.
- **Tier 1:** small on-device neural reranker and phrase generator.
- **Tier 2:** optional larger on-device model on capable desktops.
- **Optional AI:** explicit user action, not an autocomplete path.
- **Platforms:** Windows first, Android already live, then macOS/Linux, then iOS.
- **Privacy:** zero network in keyboard/IME processes; no telemetry; no secret leaks; local profiles.
- **Corrections:** span-scoped, previewed before acceptance, undoable. A wrong correction is a P0 bug.
- **Architecture:** one Rust core, thin native shells, identical predictions across platforms.
- **Release rule:** every phase is judged by tests and recorded evidence, not by a build passing.

---

## 2. Current baseline (recorded 2026-11-22)

### 2.1 Repository and build

The checkout is now a Git repository on GitHub (`rjruet/compilot`), with:

- `.github/workflows/ci.yml` — core, bench, desktop, Windows TSF IME, FFI, Android, installer.
- `.github/workflows/release.yml` — tagged/manual release path.
- `core/` — Rust prediction engine.
- `core-ffi/` — UniFFI bridge, already used by Android.
- `desktop/` — Tauri Windows app and the UIA assist path.
- `windows-ime/` — real TSF text service with Avro and UniBijoy profiles.
- `android/` — native Android IME using the Rust core with a Kotlin fallback.
- `bench/` — offline accuracy/latency harness with CI gate.

### 2.2 Recorded test and benchmark evidence

These are the last recorded numbers, not a claim that the current working tree is green. Re-run the commands in §9 before every phase exit.

| Suite | Last recorded result |
|---|---|
| `core` tests | 145 passed, 0 failed, 1 ignored (library; `--all-targets` run separately) |
| `desktop/src-tauri` tests | 20 passed, 0 failed |
| `windows-ime` tests | 13 passed; keys, Avro/UniBijoy buffers, English suggestion provider |
| `core-ffi` tests | 12 unit + 2 conformance passed; transliteration, gating, determinism, differential, panic isolation, full snapshot |
| Mobile core (`--no-default-features`) | 128 passed; AI/network layer excluded |
| `bench` tests | 10 passed; corpus-rights manifest included |
| `bench --check` | PASS; 137 next, 38 typo, 50 grammar cases; p95 0.635 ms on the recorded run |
| `langpacks` gate | PASS; 20 packs, 60 synthetic cases, 100% classified-token accuracy, 100% coverage |
| `ablation` gate | PASS; Tier 1 stays shadow-only, 0.0 top-1 delta |
| Web build | exit 0 |
| Android debug APK | build succeeded; Rust core packaged; androidTest Kotlin compiles |

**Bench quality baseline:**

- Seed split: top-1 97.9%, top-3 99.0%, MRR 0.985 (regression only; do not present as product quality).
- Held-out split: **top-1 7.5%**, top-3 15.0%, MRR 0.113 (the honest baseline).
- English slice: top-1 96.6%, top-3 98.3%.
- Typos: 100% precision/recall on 38 cases, including 12 Bengali.
- Grammar: F0.5 1.000 on 50 cases, including 13 Bengali.
- Latency: bench p95 0.624 ms (p50 0.105 ms, p99 1.328 ms).

The gap between the seed and held-out splits is the central quality problem Phase 2 must fix.

### 2.3 Compatibility truth

- Notepad, Gmail in Chrome, and Word are all **Untested** for the OS-wide assist path.
- The Windows TSF IME is verified only in a RichEdit control and Chrome. Notepad, Word, 32-bit hosts, elevated windows, and the secure desktop remain unverified.
- No row in the compatibility matrix is **Verified**, so the v0.2 release gate is not met.
- The Android IME has no `INTERNET` permission; five-class smoke tests pass, and the full-corpus device run is pending.
- CSP is restrictive but not runtime-verified; signing is configured in CI but not exercised; no auto-update.

### 2.4 Phase position

| Phase | Position | Meaning |
|---|---|---|
| 0 — Measurement lab | **Partial** | Harness, CI gate, baseline, corpus-rights manifest, cold start/memory, and paint/battery report primitives exist; licensed corpora and real paint/battery traces are missing |
| 1 - One core | **Complete (code); device run partial** | FFI bridge, Android native core, profile v3, panic isolation, 10k/100k differential, five-class matrix, and a full 137/38/50 snapshot asset exist; the full 175+50 corpus passes 5/5 on LDPlayer Android 9, while four device classes still need the full run |
| 2 - Neural tier | **Scaffold+** | Runtime trait, budget, SHA-256 model manager, checked-in linear Tier 1 asset, shadow comparison, ablation gate, a verified Android model-pack import path, a multi-model catalog/selection, and an Android llama.cpp runtime (x86_64/arm64) exist; no trained neural backend, publisher signature, quality corpus, or accuracy lift |
| 3 — Multilingual | **Partial** | 20 language packs, sentence-level LID, romanized-Bengali floor, and synthetic per-language slices exist; no licensed per-language corpora, neural LID, or full code-switch ranking |
| 4 — Grammar/style | **Partial** | Rule grammar/spellfix plus style profiles, snippets, and undo groups exist; no GEC model or acceptance A/B |
| 5 — Windows excellence | **Partial** | TSF IME and UIA assist exist; the TSF payload is now bundled in the NSIS installer with install/uninstall hooks. No Verified workflow, clean-profile test, or TSF English suggestions |
| 6 — macOS/Linux | **Scaffold only** | InputMethodKit and IBus source scaffolds exist; neither is built or tested |
| 7 — iOS | **Scaffold only** | Keyboard-extension source + local-only Info.plist exist; not built or tested |
| 8 — Scale/assurance | **Partial (tooling)** | Audit/SBOM/reproducible-build scripts, dependency policy, reduced-motion and ARIA fixes exist; no audit run, WCAG audit, or 80+ languages |
| 9 — Prove against field | **Partial (harness)** | Blind A/B report and model-promotion gate exist; no external A/B or published scorecard |

---

## 3. Competitive feature scorecard

**Source caveat:** competitor cells come from the public-product research in `lightkey-typeahead-feature-plan-bn.md` (20 November 2026). They are public claims, not our measurements. “Not listed” means the capability was not found in that research, not that it is proven absent.

**Legend:** **Yes** = shipped or claimed; **Partial** = limited or unverified; **No** = not offered/not found; **n/s** = not specified.

### 3.1 Core prediction and acceptance

| Capability | Lightkey | Typeahead | Lekhok today | Target |
|---|---|---|---|---|
| Next-word prediction | Yes | Yes | Partial; held-out top-1 7.5% | Phase 2 |
| Phrase completion | Yes | Yes | Partial | Phase 2 |
| Full-sentence / next-sentence generation | No; 18-word max | Yes | No | Phase 2–4 |
| Single suggestion up to 18 words | Yes | n/s | Partial; desktop 18, Android 3 | Phase 5 |
| Inline ghost text at the caret | Yes | Yes | Partial; floating bar/UIA overlay | Phase 5 |
| Tab / Right-arrow / Esc | Tab | Yes | Partial; desktop Tab, Right, Esc; Android tap | Phase 5 |
| Type-to-steer and custom accept keys | No / Yes | Yes | No | Phase 5 |
| Real-time spelling correction | Yes | Yes | Partial; small corpus | Phase 3 |
| Grammar correction | Not claimed | No | Partial; rule layer | Phase 4 |
| Adaptive typing speed/density/timing | Yes | Yes | Yes; core adaptive timing | Phase 0–2 |

### 3.2 Learning, context, and style

| Capability | Lightkey | Typeahead | Lekhok today | Target |
|---|---|---|---|---|
| On-device personal learning | Yes | Yes | Yes, partial | Phase 1–4 |
| Go-to lines, signatures, names | Yes | Yes | No | Phase 4 |
| Vocabulary import | Yes | No | No | Post-1.0 |
| Profile backup/restore/portability | Yes | No | Partial; JSON profile, no UI | Phase 1/8 |
| Learning management UI | Partial | Yes | No | Phase 4 |
| Window/screen context | No | Yes | Partial; 600-char UIA context | Phase 4 |
| Clipboard context, opt-in | No | Yes | No | Phase 4 |
| Per-app style and custom instructions | No | Yes | No | Phase 4 |
| Built-in/custom tone styles | No | Yes | No | Phase 4 |
| 68 content domains | Yes | No | No | Post-1.0 |

### 3.3 Language and platform coverage

| Capability | Lightkey | Typeahead | Lekhok today | Target |
|---|---|---|---|---|
| 80+ languages | Yes | 16 | 2; EN + BN | Phase 3: 20; Phase 8: 80+ |
| Code-switching | n/s | n/s | Partial; Auto ranking | Phase 3 |
| Romanized Bengali / UniBijoy | No | No | Partial; Avro/UniBijoy in TSF and playground | Phase 3/5 |
| Windows system-wide | Yes | No | Partial; UIA + TSF | Phase 5 |
| macOS system-wide | No | Yes | No | Phase 6 |
| Linux system-wide | No | No | No | Phase 6 |
| Android IME | No | No | Yes; offline, native core | Phase 1/5 |
| iOS keyboard | No | No | No | Phase 7 |
| Chrome/Edge extension | Yes | No | No | Contingency only |
| Google Workspace / Microsoft 365 | Yes | Yes | Partial; Gmail/Word untested | Phase 5 |
| Bengali direct input | n/s | n/s | Partial; TSF IME | Phase 5 |

### 3.4 Privacy, display, accessibility, and business

| Capability | Lightkey | Typeahead | Lekhok today | Target |
|---|---|---|---|---|
| Password/finance/crypto block | Partial | Yes | Partial | Phase 1 |
| No telemetry / no account | No telemetry; licence | No telemetry; no account | No telemetry; free, no account | Phase 0 |
| Zero network in keyboard/IME | Partial; licence checks | Claimed | Partial; IME no `INTERNET`; desktop BYOK opt-in | Phase 2/8 |
| Secret/card/link filtering | Partial | Yes | Partial | Phase 1 |
| App-font-matched ghost text | Yes | Yes | Partial; not pixel-matched | Phase 5 |
| Color-blind-safe themes | Yes | Yes | Partial; themes exist, not audited | Phase 8 |
| Read-aloud | Yes | No | No | Phase 8 |
| Screen-reader / WCAG 2.2 AA | Yes; AT edition | Partial | No | Phase 8 |
| Dyslexia/ADHD optimisation | Yes | No | No | Phase 8 |
| Metrics/insights | Yes | Yes | Partial; core stats, no dashboard | Post-1.0 |
| Team dictionary/analytics | Yes | No | No | Post-1.0 |
| Silent enterprise deployment | Yes | No | No | Post-1.0 |
| Trial/licensing | Yes | Yes | No; free v1 | Post-1.0 decision |
| Auto-update | Yes | Yes | Partial; manual installer | Phase 5/8 |
| Local model choice / GGUF | No | Yes | No; BYOK cloud only | Phase 2; custom GGUF post-1.0 |
| Model sleep/memory management | No | Yes | No | Phase 2 |

### 3.5 Where Lekhok stands

**Differentiated today**

- EN–BN bilingual core plus a real Windows TSF Bengali IME.
- Offline Android IME with no `INTERNET` permission.
- Deterministic Tier 0 latency; no model needed for the floor.
- Exact span-scoped corrections and suffix-safe mid-line acceptance.
- Free, no account, no telemetry; local profiles.
- A reproducible accuracy/latency harness in CI.

**At or near parity**

- Next-word/phrase prediction on seeded/common text.
- Adaptive timing and on-device learning.
- Basic spelling correction.
- Windows system-wide coverage, but not yet verified.

**Behind**

- Full-sentence and next-sentence quality; held-out top-1 is 7.5%.
- Inline pixel-matched ghost text.
- Window/clipboard context and per-app styles.
- 80+ languages and Bengali spellfix depth.
- Accessibility: read-aloud, screen-reader pass, dyslexia mode.
- Team/enterprise features and a business model.
- macOS and iOS.
- Browser-extension coverage and site-level rules.

**Deliberate differences**

- No cloud autocomplete; optional AI is an explicit action only.
- No trial, licence, or account in v1.
- No browser extension in the critical path; UIA/TSF covers Chrome/Gmail first.
- iOS is local-only, even if that means a smaller model.

---

## 4. Phase plan

Phase windows are the verdict’s estimates, preserved for continuity. **Gates are authoritative; dates are not.** Because Phases 0, 1, and 5 are already partially built, the program is rebased to “close the current phase gates first,” then proceed in verdict order.

### Phase 0 — Measurement lab (verdict weeks 0–3)

**Status: Partial — code-measurable lab complete; licensed corpora and UI/battery traces blocked.**

Already present:

- `bench/` crate, CI job, baseline JSON, thresholds.
- EN/BN/mixed next-word corpora, typo corpus, grammar corpus.
- `predict_bench`, `startup_bench`, and the `bench --check` gate.
- A quality-only reproducibility fingerprint; two evaluations of the same corpus
  must match (`quality_metrics_are_reproducible_across_two_runs`).
- A versioned conformance snapshot (`bench/conformance/snapshot.json`) replayed
  through the UniFFI surface and mirrored into the Android instrumented asset.
- LID/code-switch scoring: 40 cases / 117 tokens, 99.1% token accuracy,
  mixed subset 14/14. This is a lexicon + script classifier, not a trained model.
- 20 synthetic domain slices / 60 cases (`bench/corpora/domains/`), reported per
  slice as a coverage dashboard.
- Cold start / memory: p50 0.560 ms / p95 0.643 ms, first predict p50 0.007 ms,
  working set 4.8 MB.
- A dated competitor scorecard (`docs/competitor-scorecard.md`, 27 sources).

Still missing:

- Licensed/consented benchmark corpora; the current corpora are hand-authored
  synthetic seeds. See `bench/corpora/LICENSE-NOTES.md`; this is blocked on data
  rights.
- Native OS-keystroke→ghost paint, external UIA paint, and battery traces. The
  primitives, report harness, desktop commands, webview caller, and a real
  editor trace exist (`bench/traces/desktop-paint-2026-11-23.json`), but the
  native/external traces are still missing.

**Exit gate:** dashboards/reports exist, thresholds are written, and every later phase is judged against them. The held-out split stays frozen and out of training.

**Competitor read:** without this lab, Lightkey’s 80+ languages and Typeahead’s local-LLM claims cannot be compared honestly.

### Phase 1 — One core, one truth (verdict weeks 3–9)

**Status: Complete (code); full-corpus device run partial (LDPlayer Android 9, 5/5; four device classes pending).**

Already present:

- `core-ffi/` UniFFI surface used by Android; one Rust prediction implementation.
- Native Rust core in the Android IME; the duplicate Kotlin predictor is deleted
  and a native load failure disables suggestions while typing continues.
- FFI tests and a mobile core build with the AI/network layer excluded.
- Crash-safe fallback when the native library cannot load; a panic is contained
  at the prediction boundary and the next call recovers.
- Profile schema v3 with portable JSON, atomic writes, migration/rejection tests.
- A 10,000-request differential in CI and a 100,000-request long-run in the
  nightly workflow (`nightly.yml`).
- Android instrumented tests on five device classes: API 26, 30, 34, low-RAM,
  and tablet (3/3 each); a 23-case desktop-generated golden corpus passes on
  API 30 (4/4 including the existing core tests).
- LDPlayer 9 (`SM-G977N`, Android 9, x86_64) passes the full 175 prediction +
  50 grammar corpus through the same instrumentation (5/5, 0.447 s).
- Transliteration and UniBijoy layout live in `core`; the TSF service and
  Android both consume them.
- A full 137/38/50 snapshot (`bench/conformance/full.json`, 175 prediction +
  50 grammar cases) is generated through UniFFI and mirrored in the Android
  instrumented assets; `FullCorpusInstrumentedTest` compiles.

Residual measurement (not a code gap):

- Run `FullCorpusInstrumentedTest` on the remaining four device classes.
  LDPlayer 9 already passes 5/5 (175 prediction + 50 grammar, 0.447 s). The
  supporting evidence is the same core, the 10k/100k FFI differential, the
  five-class smoke suite, the 23-case golden snapshot, and the full snapshot
  asset. The hosted nightly 100k run passed on 2026-11-22 (run 44977074666).

**Exit gate:** one implementation, Android accuracy equals desktop, zero
conformance drift. The Kotlin engine is deleted; the FFI/conformance evidence
above is the drift gate.

**Competitor read:** this is how Lekhok can match Typeahead’s Mac-native coherence and Lightkey’s Windows coverage without maintaining two engines.

### Phase 2 — Neural tier that beats n-grams (verdict weeks 9–18)

**Status: Scaffold+ - model lifecycle, a shadow-only linear tier, a verified Android model-pack import path, a multi-model catalog/selection, and an Android llama.cpp runtime (x86_64/arm64) exist; no trained neural backend, publisher signature, quality corpus, or accuracy lift.**

Already present:

- `core/src/runtime.rs`: `Backend`, `RuntimeBudget`, `RerankRequest`, `Reranker`, `NoopReranker`, and `shadow_compare`.
- Shadow mode keeps the baseline offer visible while recording the candidate.
- Unit tests cover the no-op path, change detection, same/unavailable outcomes, and the default budget.
- `core/src/digest.rs`: dependency-free SHA-256 with known vectors.
- `core/src/model_manager.rs`: manifest, length/checksum verification, backend support, memory gate, idle unload, and fail-closed fallback.
- `core/src/tier1.rs` + `core/models/tier1-linear-v1.json`: a checked-in linear feature model, explicit weights, shadow ranking, and a conservative promotion margin that keeps the untrained model out of the visible UI.
- `bench --bin ablation`: Tier 0 vs Tier 0+Tier 1 on the frozen corpora; the recorded run is 0.0 top-1 delta and the gate passes because no UI change is made.
- Android model-pack delivery: a `.lekhokmodel` ZIP is verified (size, SHA-256, schema, languages, RAM), imported through SAF into app-private storage, and shown as installed. Several packs can be installed and one is active; `ModelCatalog` lists open-source Bengali/English candidates and `scripts/build-model-pack.ps1` builds a pack from a GGUF.
- Android llama.cpp runtime: a pinned `v1.0.0` JNI build for x86_64 and arm64; the selected pack is extracted and loaded per explicit action. Qwen2.5-0.5B English and Bengali rewrite smoke pass on LDPlayer (1.06 s load; 9.7 s / 17.8 s generation).

Still missing:

- Desktop/Apple backends; the core runtime-trait path is still not the Android implementation.
- A Bengali/English quality corpus, peak-RSS and battery measurements, an arm64 device run, and publisher signature verification.
- A trained Tier 1 reranker/generator that actually beats the n-gram floor, prefix cache, cancellation, token healing, and Tier 2.
- A real model download/update path and hardware-gated model manager UI.
- Publisher signature verification (ECDSA P-256), a real model file, and the inference runtime.
- An accuracy jump: the held-out top-1 is still 7.5%, and the linear tier does not change it.

Build:

- `runtime/` trait with backends: llama.cpp on desktop; ORT/Core ML on Apple; ORT Mobile/NNAPI on Android.
- Tier 1: a 0.3–1B quantized model used as reranker and phrase generator on top of Tier 0.
- Prefix caching, speculative start on debounce, cancellation on keystroke, token healing.
- Tier 2: 1.7–4B optional model on 16 GB+ desktops.
- Model manager: hardware gating, checksummed download, idle unload, automatic fallback to Tier 0.
- Optional BYOK AI remains a separate explicit action, never the keystroke path.

**Gates:**

- Shadow mode: new model runs beside the old one with no UI change.
- Ablation: Tier 0 vs Tier 0+Tier 1 vs Tier 0+Tier 2 on the same corpus.
- Desktop p95 ≤ 40 ms warm; Android p95 ≤ 80 ms; cold start ≤ 300 ms.
- Memory: desktop ≤ 250 MB with Tier 1; Android IME ≤ 120 MB.
- Battery: ≤ 5% per 10k keystrokes over baseline; no wake locks.
- Quality: keystroke savings ≥ 35% EN / ≥ 25% BN; top-1 +10 points over Phase 1; no latency regression.
- Automatic rollback if any gate fails.

**Exit gate:** a measurable accuracy jump with hard latency/memory ceilings. The held-out top-1 is the number that must move.

**Competitor read:** this is where Typeahead’s local-LLM full-sentence quality and Lightkey’s neural prediction are matched. Tier 0 must still work with zero model, zero network, and zero permissions.

### Phase 3 — Multilingual and code-switching (verdict weeks 14–24)

**Status: Partial — 20 packs and a sentence-level LID floor exist; data and ranking are not production-grade.**

Already present:

- `core/src/langpack.rs`: 20 language packs (EN, BN, ES, FR, DE, PT, HI, UR, AR, RU, TR, ID, MS, FA, TA, TE, EL, HE, UK, VI), script detection, ambiguous-token handling, sentence-level evidence, and per-script code-switch segmentation.
- `bench/corpora/languages.jsonl`: 60 synthetic cases, three per pack.
- `bench --bin langpacks`: per-pack accuracy/coverage dashboard and a 98% accuracy / 50% coverage gate. Recorded run: **100% accuracy, 100% coverage, 60 cases** (synthetic).
- `Predictor::next_bilingual` now weights the non-caret script by its share of the recent context instead of a fixed 0.72.

Still missing:

- Licensed or consented per-language corpora; the current slices are hand-authored.
- Neural LID and per-language dictionaries/morphology.
- Code-switch-aware ranking beyond the context-share weight.
- Spelling precision/recall and CER gates on held-out text.
- Published per-language scores that are not synthetic.

**Gates:**

- LID accuracy ≥ 98% tokens on the mixed corpus.
- Mixed EN–BN keystroke savings +10 points over Phase 2.
- Spelling precision ≥ 95%, recall ≥ 60%, CER reduction ≥ 50%.
- No language may drop more than 2 points when another improves.
- Golden transliteration/composition tests pass.

**Exit gate:** the bilingual claim is evidence-based; 20 languages have published per-language scores.

**Competitor read:** Lightkey claims 80+ languages; Typeahead claims 16. Twenty evaluated languages is the first credible parity step; 80+ is Phase 8.

### Phase 4 — Grammar and style (verdict weeks 18–28)

**Status: Partial — rules, style profiles, and snippets exist; no GEC model.**

Already present:

- Rule-based grammar and spellfix with span-scoped edits.
- Caret-nearest edit selection and suffix preservation.
- `core/src/style.rs`: neutral/formal/concise/friendly profiles, conservative contraction expansion, filler removal, snippet table with a hard budget, and undo `EditGroup`s.
- Unit tests for no-op defaults, false-trigger resistance, snippet validation, and code-point boundaries.

Build:

- Small GEC model scoped to word/phrase; the rule layer stays as the fast floor.
- Per-app tone/style profiles wired into the desktop/Android shells (the core types exist; the settings surface does not).
- Snippets/expansions in the shell UI and undo grouping on the accept path.
- False-correction suppression: only offer when confidence and context agree.

**Gates:**

- Grammar F0.5 ≥ 0.70 EN, ≥ 0.55 BN on held-out sets.
- False corrections ≤ 5 per 100 words; a wrong correction is a P0 bug.
- Scope tests: never rewrite outside the edited span; suffix preserved; mid-word refused.
- A/B against rule-only: acceptance rate must rise, not just coverage.

**Exit gate:** grammar is trustworthy, not an over-corrector.

**Competitor read:** Typeahead does not claim grammar; TypeSeer is experimental. A high-precision grammar layer is a chance to lead, but only if the false-fix budget is real.

### Phase 5 — Windows excellence (verdict weeks 22–32)

**Status: Partial — TSF bundle install/uninstall and Notepad/WPS/Chrome TSF input pass on the host; the English suggestions profile/candidate UI is implemented but its live Notepad/Chrome check is pending; Gmail/Word/clean-profile and the three assist workflows are not Verified.**

Already present:

- Windows TSF text service with Avro and UniBijoy profiles.
- Host NSIS install/reinstall/uninstall: `/S` exit 0; both profiles/input tips; uninstall removed HKLM/HKCU/tips, with the loaded-DLL folder caveat.
- Notepad Avro `ami bhalo achhi` → আমি ভালো আছি; UniBijoy `jd` → কি.
- WPS Office 64-bit and Chrome contenteditable both convert `jd` → কি (supplemental).
- UIA assist path with caret reading, suffix preservation, app identity, per-app switches, and a floating bar.
- `desktop/src-tauri/src/site_rules.rs`: Gmail compose-body scoping; Search, To/Cc/Bcc and Subject are blocked before a field is read. Unit-tested; live UIA verification pending.
- Restrictive CSP in `tauri.conf.json` (replacing `null`); runtime verification pending.
- Solid palette and no gradients.
- `record_paint` / `paint_metrics` Tauri commands plus a webview caller that samples 1 in 8 keystroke-driven paints after `requestAnimationFrame`; a real editor trace is checked in (p95 33.7 ms), while external UIA/native traces are still missing.
- TSF installer bundle: `scripts/stage-windows-ime.ps1` stages the release DLL and scripts into `tsf-payload`; `windows/ime-hooks.nsh` registers on post-install and unregisters on pre-uninstall. Installer built and inspected; hash recorded in `docs/implementation-status.md`.
- English suggestion profile and candidate UI: `GUID_PROFILE_ENGLISH` registers under en-US; the service publishes an `ITfCandidateListUIElement` and shows a caret-anchored tooltip fallback; Tab accepts, Esc dismisses, Backspace edits the context, and `ReplaceSession` replaces the typed prefix via `replace_chars`. TSF suite 15 passed; host installer exit 0 with all three profiles and the English input tip. Live Notepad/Chrome UI check is still pending, so the Windows English workflow is not Verified.

Build:

- TSF/IME as the primary path; UIA + `SendInput` as fallback.
- Pixel-matched ghost text in the target app’s font, with mid-line acceptance.
- Clean-user install/uninstall/rollback test for the bundled TSF profile.
- System-wide English suggestions in the TSF path.
- Per-site rules beyond Gmail; tray, autostart, pause, and floating-bar parity.
- Signed installer, install/uninstall/rollback tests.
- Fix the known P0 policy defects before calling this phase complete.

**Windows trust blockers to clear first:**

- Untested apps must be off by default when Write anywhere is enabled.
- Disabling an app must dismiss a pending offer; accept must re-check app/disabled/privacy state.
- AI must be explicitly opt-in, not force-enabled with Write anywhere.
- The phonetic/UniBijoy path must pass the same privacy and per-app gates as normal prediction.
- Gmail Search must be blocked; Chrome must not be labelled “Launch workflow” for every field.
- A caret-unknown fallback must be a deliberate bubble or no preview, never a misplaced overlay.
- The internal password simulator must not learn on Enter.
- `Offer` must carry app identity; trailing-whitespace-trimmed line comparison is not enough for stale detection.

**Gates:**

- Automation harness for Notepad, Word, Chrome/Gmail, WhatsApp Desktop, Slack, VS Code, Notepad++.
- Ten manual checks per workflow; **at least three Verified workflows** to ship.
- Stale-offer test: type between offer and Tab → offer dropped, never misapplied.
- Soak: 8 hours continuous typing; no leak, focus theft, or crash.
- Signature/install/uninstall/rollback tests.
- No default-on untested apps; no network on the keystroke path.

**Exit gate:** the compatibility matrix stops saying “Untested.”

**Competitor read:** Lightkey is Windows-first; this is where Lekhok must match its coverage and beat it on privacy, bilingual input, and exact accept behaviour.

### Phase 6 — macOS + Linux (verdict weeks 26–38)

**Status: Scaffold only.**

Already present:

- `platforms/macos/`: InputMethodKit controller + bundle plist scaffold with a single `LekhokCoreBridge` seam.
- `platforms/linux/`: IBus engine C scaffold + meson build file.
- `platforms/README.md`: platform contract, local-only iOS rule, and gate list.

Build:

- macOS: **InputMethodKit** IME first; Accessibility overlay second; Core ML/MLX tier; notarized DMG.
- Linux: **IBus** engine first; Fcitx5 second; AT-SPI overlay best-effort; AppImage/deb/rpm.
- Shared settings UI via Tauri; the input path never lives in the webview.

**Gates:**

- macOS XCTest UI tests across Mail, Notes, Safari/Chrome, Slack, VS Code; permission-denied path tested.
- Notarization and Gatekeeper test on a clean machine.
- Linux IBus integration tests under X11 and Wayland; graceful degradation without AT-SPI.
- Per-platform conformance: identical predictions to Windows for the same request.
- ≤ 50 ms desktop p95 on both.

**Exit gate:** two more signed, verified platforms with documented capability differences.

**Competitor read:** Typeahead is Mac-only; matching its core Mac app coverage is mandatory. Lightkey has no macOS presence. Linux is an open field.

### Phase 7 — iOS, designed to its limits (verdict weeks 32–44)

**Status: Scaffold only.**

Already present:

- `platforms/ios/`: `KeyboardViewController.swift` and an extension `Info.plist` with `RequestsOpenAccess` false, no network client, and no cross-app context.

Build:

- Keyboard extension: Tier 0 plus the smallest viable Tier 1 model, target ≤ 40 MB; App Group storage; mmap.
- No network (`RequestsOpenAccess` off), no cross-app context, no mic — by design.
- Suggestion bar, Bengali layouts, transliteration, and learning inside the extension.
- Link the shared Rust core and replace the scaffold candidate action.

**Gates:**

- Memory ceiling per device class; extension kill/restart test; cold start ≤ 300 ms.
- Host-app matrix: Messages, Mail, Safari, Notes, WhatsApp; secure fields use the system keyboard.
- No-network proof: packet capture plus entitlement audit.
- Prediction parity with Tier 0 desktop; Tier 1 differences documented.
- App Store review checklist: privacy manifest, no required full access, no misleading claims.

**Exit gate:** an honest iOS product that is fast and stable within Apple’s constraints.

**Competitor read:** neither Lightkey nor Typeahead is on iOS. This is first-mover territory, but only if the local-only promise is true. The Bengali plan’s cloud-first iOS recommendation is rejected.

### Phase 8 — Scale to 80+ languages, accessibility, assurance (verdict weeks 38–50)

**Status: Partial — assurance tooling and basic accessibility are in the tree; nothing audited.**

Already present:

- `deny.toml` dependency/licence/source policy.
- `scripts/audit.ps1`, `scripts/sbom.ps1`, `scripts/reproducible-build.ps1`.
- `prefers-reduced-motion` handling and ARIA labels in the desktop shell.
- Core reliability counters (`crash_free_rate`, `anr_rate`) with the v1.0 gate arithmetic.

Build:

- Multilingual model and language packs to 80+ languages, each with an evaluation slice and dictionary.
- Screen-reader pass, 200% scaling, contrast, reduced motion, RTL, Bengali rendering.
- Run `cargo-deny`, generate and review an SBOM, fuzz corpus in CI, reproducible builds.
- Release engineering: Windows/macOS signing, notarization, Android keystore, update channel with rollback.

**Gates:**

- No language ships without top-1/top-3, latency, memory, and three verifications.
- WCAG 2.2 AA audit plus manual screen-reader scripts.
- Privacy audit: zero network in keyboard/IME processes; zero secrets in logs/profile; redaction tests.
- Update test: a bad update rolls back automatically.
- Reliability: crash-free ≥ 99.7%; ANR ≤ 0.05%.

**Exit gate:** the v1.0 quality bar across all five platforms.

**Competitor read:** Lightkey’s 80+ languages and AT edition are the benchmark; Typeahead’s polish is the UX benchmark. This phase is table stakes for a credible v1.0.

### Phase 9 — Prove it against the field (continuous from Phase 2)

**Status: Partial — harness exists; no field data.**

Already present:

- `bench --bin ab_report`: blind A/B JSONL report with ties both ways, duplicate-participant rejection, and latency percentiles.
- `scripts/promote-model.ps1`: shadow → canary → full plan that refuses a top-1 regression.
- `bench/traces/README.md`: required capture schema and the rule that an empty trace cannot pass.

Still missing:

- Blind human A/B on the same hardware and documents: Lekhok vs Lightkey, Foretype, TypeSeer, Typeahead.
- A published reproducible benchmark: corpus, harness, numbers, versions, dates.
- Quarterly competitor tracking and a live canary/rollback run.

**Gate:** an external reader can reproduce the numbers without our help.

---

## 4A. Assistant workstream — Android and Windows

This workstream adds the private writing assistant on top of the existing Tier 0/1 core. It does not replace the verdict phases; it runs alongside them.

**Hard boundary:** the keyboard never reads another keyboard’s keystrokes and never reads other apps in the background. Context comes from the active field, selection, share, paste, or an explicit notification opt-in.

| Stage | Deliverable | Gate |
|---|---|---|
| **A0. Consent and source matrix** | Source table, retention rules, sensitive-field policy, permission list, threat model | Privacy review signed off |
| **A1. Corpus and benchmark** | English, Bengali, mixed, Banglish, phonetic; held-out split; 10% human review | Corpus locked; held-out frozen |
| **A2. Android entry points** | `ACTION_PROCESS_TEXT`, `ACTION_SEND`, paste, preview, copy fallback | Works in supported apps; no accessibility injection |
| **A3. Android overlay** | Optional floating button when another keyboard is active | Permission denial path works; battery measured |
| **A4. Windows assistant** | TSF suggestions, UIA fallback, caret chip, global shortcut, preview | Compatibility matrix for Word, Notepad, Chrome, Edge, WhatsApp Desktop |
| **A5. Model runtime** | Compact bundled model + verified richer model pack | Signature/hash verified; latency/memory gates |
| **A6. Personalization** | Contextual bandit reranking; per-app style; pause/private/clear | No regression; reset works |
| **A7. Privacy and release** | Network audit, permission audit, store disclosures, signing | Zero network in keyboard; privacy review passed |

**Immediate slice:** A0 + A1 + the Android entry points (A2). Do not start with model download or a mouse-following overlay.

**Pending tasklist:** [docs/assistant-pending-tasks.md](docs/assistant-pending-tasks.md) — the actionable A1–A7 checklist for the main worktree.

**Current status (2026-11-24):**

- **A0:** draft complete in `docs/assistant-privacy.md`.
- **A1:** seed corpus in `bench/assistant/` (24 rows across six categories) and a schema validator test; not the full 800-row corpus, and the 10% human review is pending.
- **A2:** Android `AiAssistActivity` accepts `ACTION_PROCESS_TEXT` and `ACTION_SEND`, shows a preview, supports Copy and process-text Replace, and keeps model actions explicitly disabled until a verified model pack exists. 4 JVM parser tests pass; debug APK builds.
- **A3:** optional Android floating button service, draggable overlay, foreground notification with Stop, and Settings entry point. Compile-only; no device test yet.
- **A4:** the existing Windows AI actions panel, floating bar, and global shortcuts cover the explicit-action part. `Ctrl+Alt+A` now opens the AI Assist panel for selected/pasted text. TSF English suggestions, caret chip, and the five-app compatibility matrix remain pending.
- **A5:** model-pack manifest and SHA-256/size/RAM verifier with 4 JVM tests. No model runtime or actual model file yet.
- **A6:** local contextual-bandit foundation with accept/reject/undo/ignore rewards and 4 JVM tests. Not wired to suggestions yet.
- **A7:** Android privacy guard script checks for `INTERNET`/network permissions and cleartext traffic; full store/privacy audit remains pending.

**Non-negotiables:**

- Incoming messages, clipboard text, and drafts are memory-only for the active request.
- Long-term storage is limited to the user dictionary, remembered phrases, style preferences, and feedback signals.
- No `INTERNET` permission in the Android keyboard.
- No auto-send and no silent replacement.
- Password, PIN, OTP, card, and finance fields never get assistance or learning.
- The base model stays fixed in v1; personalization is local reranking.

---

## 5. Release cuts

Release cuts are phase exits, not dates.

| Release | Contents | Gate |
|---|---|---|
| **v0.2 — Trusted Windows** | Phase 0/1 core gates; Phase 5 Windows excellence | Three Verified workflows; signed installer; no P0 privacy defects; exact preview/accept; stale-offer tests |
| **v0.3 — Neural tier** | Phase 2 | Held-out top-1 +10 points; savings ≥ 35% EN / ≥ 25% BN; latency/memory/battery gates; automatic rollback |
| **v0.4 — Multilingual** | Phases 3–4 | 20 languages with published scores; LID ≥ 98%; grammar F0.5 and false-fix gates |
| **v1.0 — Five platforms** | Phases 6–8 plus Phase 9 proof | Signed/notarized/rollback; 80+ languages; WCAG 2.2 AA; crash-free ≥ 99.7%; public scorecard |

---

## 6. Metric registry

### 6.1 Product and quality targets (from the verdict)

| Parameter | v1.0 target |
|---|---|
| Keystroke savings | ≥ 45% EN, ≥ 35% BN, ≥ 35% mixed |
| Top-1 / top-3 | ≥ 45% / ≥ 70% EN; ≥ 35% / ≥ 60% BN |
| Spelling | precision ≥ 95%, recall ≥ 60%, CER reduction ≥ 50% |
| Grammar | F0.5 ≥ 0.70 EN, ≥ 0.55 BN; ≤ 5 false fixes/100 words |
| Multilingual | 80+ languages with evaluation; LID ≥ 98%; code-switch ≥ 35% savings |
| Reliability | crash-free ≥ 99.7%; ANR ≤ 0.05%; stale offers ≤ 0.5% |
| Accessibility | WCAG 2.2 AA |
| Distribution | signed + notarized + rollback; SBOM |

### 6.2 Latency measurement points

Do not compare numbers from different rows. The old plan’s 250 ms figure is now explicitly a fallback ceiling.

| Path | Measurement | Gate |
|---|---|---|
| Tier 0 engine | `predict_bench` p95 | ≤ 10 ms in CI; product floor ≤ 50 ms |
| Desktop native end-to-end | keystroke → ghost paint p95, warm | ≤ 40 ms |
| Editor/webview | `invoke("predict")` → render p95 | ≤ 100 ms |
| UIA fallback | keystroke → overlay p95 | ≤ 250 ms; fallback only |
| Mobile | keystroke → suggestion p95 | ≤ 80 ms |
| Bengali key → glyph | TSF/hook trace p95 | ≤ 50 ms; zero Latin leak |
| Cold start | app/IME start p95 | ≤ 300 ms |

The 80 ms UIA poll cannot meet a 40 ms end-to-end target. That is why TSF/IME must become the primary Windows path in Phase 5, with UIA as a fallback.

### 6.3 Gate rules

- A fast wrong suggestion is a regression, not an optimization.
- Every latency change keeps the correctness and scope tests green.
- No phase exit without recorded evidence in `docs/implementation-status.md` and the relevant benchmark report.
- A passing build is not a compatibility result.
- Held-out data is never used for training or seed expansion.

---

## 7. Interfaces and invariants

### 7.1 Offer contract

```rust
struct Offer {
    base: String,        // text before the caret when the offer was built
    replacement: String, // full before-caret text after accepting
    suffix: String,      // text after the caret; must be unchanged at accept time
    app_id: String,      // target app identity; must match at accept time
    allow_replace: bool, // false for value-only fields
}
```

`apply_offer` rejects the offer when `base`, `suffix`, or `app_id` changed. `replacement_plan(base, replacement)` deletes only the common-prefix difference and inserts the new tail. The suffix is never touched.

### 7.2 Core types

```rust
// model.rs
pub enum BlockReason {
    Paused,
    Disabled,
    AppDisabled,
    SensitiveField,
    SensitiveApp,
    SensitiveContent,
}

// grammar.rs
pub struct LocalEdit {
    pub start: usize,          // byte offset in the line
    pub end: usize,            // byte offset, exclusive
    pub replacement: String,
    pub note: &'static str,
}

pub fn local_edits(text: &str) -> Vec<LocalEdit>;
```

### 7.3 Desktop commands and events

```rust
#[tauri::command] fn disabled_apps(state: State<AppState>) -> Vec<String>;
#[tauri::command] fn set_app_enabled(state: State<AppState>, app_id: String, enabled: bool) -> Vec<String>;
#[tauri::command] fn assist_current_context() -> Option<AssistContext>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistContext {
    pub app_id: String,
    pub app_name: String,
    pub support: String, // "Launch workflow" | "Untested"
    pub mode: String,    // "caret" | "value"
}
```

Events: `lekhok-assist-context`, `lekhok-assist-show`, `lekhok-assist-hide`, `lekhok-assist-enabled`, `lekhok-language`.

### 7.4 Non-negotiable invariants

- A suggestion shown at the caret is exactly the text `Tab` inserts.
- Accept applies the same `base`/`replacement`/`suffix` plan that produced the preview.
- Mid-line acceptance preserves the suffix and never rewrites unrelated text.
- Corrections are scoped to the current token/edit and previewed before acceptance.
- Disabled apps, sensitive fields, and secret content get no offer.
- Untested apps are off by default when Write anywhere is enabled.
- AI is explicitly opt-in and never on the keystroke path.
- No gradients in product chrome; solid palette tokens only.
- Code-point slicing, not UTF-16 units; no stray space mid-sentence.
- The Android IME has no `INTERNET` permission.

---

## 8. Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| UIA exposes only a value, not a caret | Unsafe replacement | `allow_replace = false`; append-only or no offer |
| Chrome renderer PID differs from browser PID | Per-app/site rules miss | Resolve process image name; treat browser surfaces as `chrome`; add site rules only after a verified UIA signal; extension is contingency |
| TSF IME fails in 32-bit/elevated/secure windows | Bengali input looks broken | Test the matrix; keep UIA fallback; ship only the path that passes |
| Low-level hook leaks Latin or races elevated apps | Bengali input looks broken | TSF/IME first; hook only as fallback; no Latin-then-Tab mislabelling |
| 80 ms polling raises CPU | Battery/CPU regression | Measure idle CPU; back off when no editable field is focused; TSF primary |
| Suffix or app changes between preview and accept | Wrong text inserted | Compare full suffix and app identity; drop stale offers |
| Whole-line grammar remains in older callers | Preview mismatch | Keep `check()` for compatibility; assist/editor path uses `local_edits` |
| iOS extension memory kills the feature | Feature disappears mid-word | Tier 0 first; ≤ 40 MB Tier 1; test on the oldest device |
| Android model/low RAM | Slow or killed IME | Hardware gating, 0.3B floor, ORT/NNAPI, idle unload |
| Benchmark overfitting | Fake quality | Frozen held-out sets, human eval, quarterly refresh, no training on eval data |
| Bengali data scarcity | Weak Bengali quality | Licensed corpora, synthetic typos, human review, per-language scores |
| Over-correction destroys trust | Users disable the product | False-fix budget; corrections are P0; easy undo |
| Privacy claim challenged | Reputation loss | Static analysis, packet capture, audit report, no-network entitlements |
| Store policy rejection | No distribution | Decide per platform early; keyboard-only iOS scope; privacy manifest |
| AV flags keyboard hooks | Install failure | Signed installer; transparent docs; prefer TSF/IME over hooks |

---

## 9. Execution rules

- Follow [.claude/skills/lekhok-dev-workflow/SKILL.md](.claude/skills/lekhok-dev-workflow/SKILL.md) for the step-by-step development, documentation, commit, push, and release loop.
- Parallelize independent work by default and treat it as mandatory: use subagents and separate worktrees, partition files, and isolate Cargo target dirs. Serialize only shared-file writes, Git mutations, IME installs, and the release sequence; record why any independent job ran serially.
- `main` is integrated through CI; use branches/worktrees for parallel agents.
- File ownership is still useful for large parallel changes, but it is no longer a workaround for missing Git.
- Every phase exit updates `docs/implementation-status.md`, `gaps.md`, and this plan’s status log.
- Every benchmark result records commit, build type, corpus version, device/OS, and date.
- No compatibility row moves to **Verified** without a real UI check.
- No language ships without per-language evaluation.
- No model ships without shadow mode and rollback.
- No signing/update claim is made until the signed artifact and rollback have been exercised.

---

## 10. Verification commands

```powershell
# Core
cd C:\My_Java_Home\keyboard\compilot\core
cargo test
cargo run --release --example predict_bench

# Accuracy/latency gate
cd ..
cargo run --release --manifest-path bench/Cargo.toml -- --check

# Desktop
cd desktop
npm run build
cd src-tauri
cargo test

# FFI
cd ..\..\core-ffi
cargo test

# Windows TSF IME
cd ..\windows-ime
cargo test

# Mobile core without AI/network
cd ..\core
cargo test --no-default-features

# Android
cd ..\android
.\gradlew :app:assembleDebug
```

Manual workflow checks (record pass/fail, Windows/app/browser versions, and notes in `gaps.md` §2.5):

1. Notepad: type a sentence, pause, confirm ghost text, `Tab`, `Ctrl+Z`.
2. Notepad: type `hel` in the middle of `hello world`, accept, confirm the suffix.
3. Chrome/Gmail: compose body, ghost text, `Tab`, dismiss with `Esc`, stale test by typing.
4. Word: body text, ghost text, `Tab`, `Ctrl+Z`; check font size/position.
5. Disable Chrome in Settings, confirm no offer in Gmail.
6. Open a password field, confirm no offer and no learning.
7. Switch apps with a pending offer, confirm it disappears.
8. Type in a value-only field, confirm no destructive offer.
9. Bengali: confirm the current path is labelled transliteration, not UniBijoy.
10. Themes: dark/light/colorful, confirm solid colours and AA contrast.

---

## 11. Immediate next actions

1. **Verify the TSF bundle:** install the NSIS build on a clean Windows profile, confirm both Bengali profiles register, then uninstall and confirm they disappear. Run `scripts/verify-tsf-bundle.ps1` before each installer build.
2. **Verify the three workflows:** Notepad, Gmail/Chrome, Word; record versions and pass/fail before any commit that includes desktop input changes.
3. **Run the Android full-corpus test** (`FullCorpusInstrumentedTest`) on the remaining four device classes; LDPlayer Android 9 already passes 5/5.
4. **Decide the Phase 2 backend:** choose llama.cpp or ORT and a 0.3–1B asset, then train/evaluate a Tier 1 model that actually beats the 7.5% held-out top-1. The current linear asset stays shadow-only.
5. **Replace synthetic data:** obtain licensed/consented EN/BN and 20-pack slices; keep the held-out split frozen.
6. **Harden the release surface:** Authenticode + Android keystore secrets, `RELEASE_REPO_TOKEN`, auto-update, and rollback exercise.
7. **Add system-wide English suggestions** to the TSF path.
8. **Run assurance gates:** `cargo-deny`, reviewed SBOM, WCAG/accessibility audit, and reproducible-build comparison.

---

## 11.1 Test prerequisites and gate schedule

This section records what must be available before each gate and when a full-proof
pass is required. A checklist item is not a per-commit requirement; it becomes
mandatory at its gate.

### What must be available now (Gate 1)

| Need | Why | Blocking? |
|---|---|---|
| Clean Windows VM with a snapshot, or permission to uninstall the existing TSF IME | TSF registration is machine-wide (`HKLM`); a new user profile alone is not a clean install | Yes |
| Admin/UAC access in that environment | `regsvr32` registration needs elevation | Yes |
| Chrome + a Gmail account | Gmail compose-body workflow | Yes for the Gmail row |
| Desktop Microsoft Word | Word workflow; Word Online is not equivalent for UIA | Yes for the Word row |
| Notepad | Built into Windows | No |
| Sign out/in or reboot | Verify profiles survive and appear in Win+Space | Yes for persistence |
| Evidence capture | Windows/app/browser versions, pass/fail, screenshots, installer hash | Recommended |

Signing certificates are **not** required for Gate 1; an unsigned preview
installer is sufficient.

### What can wait

| Item | Needed when |
|---|---|
| Windows Authenticode PFX + password | Before a **stable** release; previews may stay unsigned |
| Android keystore + alias/passwords | Before a signed Android release |
| `RELEASE_REPO_TOKEN` | Automated publishing only; not local tests |
| Android devices/emulators | Five-class full-corpus run |
| Licensed/consented corpora | Before publishing real Phase 0/3 scores |
| Chosen Tier 1 model asset/runtime | Before Phase 2 accuracy work |
| Mac, Linux, iPhone + SDKs | Phases 6–7 testing |
| External A/B participants/documents | Phase 9 claims |
| NVDA/screen reader + contrast tooling | Phase 8 accessibility audit |

### Gate schedule

| Gate | Required before | Full-proof scope |
|---|---|---|
| **1 — Current batch** | Any commit of the Windows input/packaging changes | TSF install → UAC registration → both profiles → uninstall; Notepad/Gmail/Word ten checks; password, disabled-app, stale-offer, suffix, `Esc`, `Ctrl+Z`, themes; core/mobile/desktop/IME/FFI/bench counts; evidence recorded |
| **2 — Next preview** | Publishing a preview | Clean install/uninstall, Android 175+50 corpus on API 26/30/34 phone, 34 tablet, 34 low-RAM; SHA-256; launch; rollback to v0.1.1; no-network check; unsigned/debug labels; hosted CI green |
| **3 — Stable** | Any stable release | Three workflows **Verified**; Authenticode + Android keystore exercised; `RELEASE_REPO_TOKEN`; privacy/support/changelog current; rollback; no open P0; crash-free/ANR and accessibility baseline |
| **4 — Phase exit** | Closing each phase | Phase 0 licensed corpora + real paint/battery; Phase 1 device parity; Phase 2 real model + ablation + latency/memory/battery + rollback; Phase 3 licensed language data + LID/spelling gates; Phase 4 GEC + false-fix budget + A/B; Phase 5 Verified workflows + pixel ghost + TSF English + signed installer; Phase 6 macOS/Linux builds and platform tests; Phase 7 iOS matrix + no-network proof; Phase 8 `cargo-deny` + SBOM + WCAG 2.2 AA + 80+ languages + reproducible builds; Phase 9 external blind A/B + reproducible scorecard |
| **5 — Continuous** | Ongoing | Quarterly competitor scorecard; release-candidate corpus rerun; signing and rollback re-check before every stable tag |

### Clean-profile truth

TSF registration is machine-wide. A new Windows user only tests the per-user
input list and HKCU flags. A true clean install requires a VM snapshot with no
Lekhok TSF registration, or uninstalling the existing TSF IME and restoring it
afterward. The current development machine has the separate TSF IME installed,
so it cannot prove a clean install as-is.

### Hosted-CI truth

`scripts/verify-tsf-bundle.ps1` runs in the `desktop-installer` job, which is
currently gated to `main` pushes, and in the manual/tagged release workflow. It
does not run on a normal feature-branch PR unless that workflow condition is
widened.

### Recommended Gate 1 sequence

1. Create and snapshot a clean Windows VM.
2. Install `Lekhok_0.1.1_x64-setup.exe`.
3. Approve UAC once; verify both Bengali profiles in Win+Space.
4. Run the ten checks in Notepad, Gmail/Chrome, and Word.
5. Uninstall; verify profiles, HKCU flags, HKLM COM/TIP keys, and
   `%LOCALAPPDATA%\Lekhok\IME`.
6. Restore the snapshot.
7. Record evidence, then commit/push and let CI run.

Until step 6 is complete, the TSF bundle is **code-complete but not
compatibility-verified**.

---

## 12. Post-1.0 backlog

These are competitor gaps, but they are not in the verdict’s 12-month critical path:

- 30-day trial, licensing, accounts, paid tiers.
- Team dictionary, team analytics, silent enterprise deployment, SSO.
- 68 content domains and domain-tuned models.
- Vocabulary import and full learning-management UI.
- Profile backup/restore UI and cross-device sync.
- Metrics/insights dashboard.
- Custom GGUF model marketplace and model sleep/memory management for user models.
- Browser extension, if UIA/TSF cannot cover Chrome/Gmail reliably.
- Sound assistance and advanced AT edition features.
- 16-language UI localization (beyond the 20-language prediction packs).

---

## 13. Status log

| Date | Item | Status |
|---|---|---|
| 2026-11-21 | Old plan baseline | 73 core + 11 desktop passing; no Git repository |
| 2026-11-22 | Plan rebuild | Verdict-led v2; old Phase 1–5 numbering retired |
| 2026-11-22 | Recorded baseline | 114 core, 16 desktop, 9 IME, 12 FFI unit + 1 conformance, 9 bench, 97 mobile; bench PASS; workflows Untested |
| 2026-11-22 | Phase 0 | Partial: harness, reproducibility, conformance, LID/code-switch, 20 synthetic domain slices, cold-start/memory, and competitor scorecard exist; licensed corpora and UI-paint/battery traces blocked |
| 2026-11-22 | Phase 1 | Complete: one core, Kotlin predictor deleted, profile v3, crash isolation, 10k CI + 100k hosted nightly, five-class Android matrix, 23-case golden parity |
| 2026-11-22 | Conformance slice | Reproducibility fingerprint (9 bench tests), 23-case snapshot replayed through UniFFI and Android, `sync-conformance.ps1`, `nightly.yml` 100k job |
| 2026-11-22 | Phase 0 lab | LID 40 cases / 117 tokens at 99.1%, mixed 14/14; 20 domains / 60 cases; cold p50 0.560 / p95 0.643 ms; RSS 4.8 MB; scorecard added |
| 2026-11-22 | Preview v0.1.1 | Published prerelease on `rjruet/compilot-release`; checksums, Android clean install/uninstall, Windows app install/uninstall, and previous-preview rollback hash verified. Unsigned Windows + debug Android; stable not released |
| 2026-11-22 | Phase 2 | Partial: runtime trait, budget, no-op reranker, and shadow comparison exist; backends, Tier 1, and model manager missing |
| 2026-11-22 | Phase 3 | Partial: script + romanized-Bengali LID floor and mixed scoring; 20 language packs, neural LID, and code-switch ranking missing |
| 2026-11-22 | Phase 4 | Partial: rule grammar/spellfix; GEC/style missing |
| 2026-11-22 | Phase 5 | Partial/early: TSF IME and UIA assist exist; verified workflows, pixel ghost, signing, P0 fixes missing |
| 2026-11-22 | Phases 6–9 | Not started |
| 2026-11-22 | Docs cleanup | Removed `docs/mvp-scope.md` and `docs/opencode/verdict-1.audit.md`; references now point to this plan and `docs/implementation-status.md` |
| 2026-11-22 | Workflow skill | `.claude/skills/lekhok-dev-workflow/SKILL.md` added; every development step now follows test → docs → commit → push → CI → release |
| 2026-11-22 | Release gate | Not met: zero Verified workflows; CSP runtime unverified; no auto-update; signing not exercised |
| 2026-11-22 | Phase 2 code batch | SHA-256 digest, model manager (checksum/memory/idle unload), linear Tier 1 asset, shadow ranking, conservative promotion margin, ablation binary; recorded delta 0.0, model stays shadow-only |
| 2026-11-22 | Phase 3 code batch | 20 language packs, sentence-level LID with ambiguous-token handling, per-script code-switch segmentation, context-share ranking weight, 60 synthetic cases at 100% accuracy/coverage |
| 2026-11-22 | Phase 4 code batch | Style profiles, conservative contraction/filler rules, snippet table, undo groups; unit-tested, not wired to a settings UI |
| 2026-11-22 | Phase 0/1 code batch | Corpus-rights manifest gate, paint/battery/reliability primitives, desktop paint commands, full 137/38/50 conformance snapshot + Android asset (175 prediction + 50 grammar cases) |
| 2026-11-22 | Phase 5 code batch | Gmail site rules (compose allowed; Search/To/Cc/Bcc/Subject blocked), restrictive CSP, UIA title plumbing, paint commands; live checks pending |
| 2026-11-22 | Phases 6–7 | InputMethodKit, IBus and iOS keyboard-extension scaffolds added; not built or tested |
| 2026-11-22 | Phases 8–9 | cargo-deny policy, audit/SBOM/reproducible-build scripts, blind A/B report, model-promotion gate; no audit or field run yet |
| 2026-11-22 | Phase 5 TSF bundle | `stage-windows-ime.ps1` stages the release DLL/scripts; NSIS post-install registration and pre-uninstall unregistration; installer built at 2.98 MiB with `tsf-payload` resources; unsigned preview. Clean-profile install/UI checks pending |
| 2026-11-22 | Gate 1 prep | Windows Sandbox feature enabled (reboot pending); `scripts/prepare-gate1-sandbox.ps1` + `scripts/gate1-sandbox.ps1` staged the installer and a disposable install/registration/uninstall harness. Gate 1 install test not yet run |
| 2026-11-22 | Gate 1 attempt 1 | FAIL: installer exit 0, payload/DLL copied, but no HKLM TSF registration and no input tips; Sandbox has no `notepad.exe`, so the harness stopped before uninstall. `install.ps1` logging and unattended cleanup added; retest pending |
| 2026-11-22 | Gate 1 attempt 2 | FAIL before registration: Sandbox constrained PowerShell rejected `Test-Path -PathType Leaf` in ` install.ps1`; file checks changed to `[System.IO.File]::Exists`; installer rebuild/retest in progress |
| 2026-11-23 | Gate 1 attempt 3 | FAIL: `install.ps1` relaunched in 64-bit PowerShell and ran 64-bit `regsvr32`, but HKLM TSF keys were still absent. Windows Sandbox appears to block unsigned COM/TSF registration; full Windows VM required. Installer hash `7F89B88B…FE26` |
| 2026-11-23 | Phase 0 paint trace | Editor trace captured: 69 samples, p50 22.3 ms, p95 33.7 ms, p99 37.1 ms, paint p95 13.6 ms; 40 ms budget PASS. Tauri dev debug, WebView2 157, Windows 11 x64 26200. External/native ghost trace still pending |
| 2026-11-23 | Gate 1 host | Installer `/S` exit 0; both profiles/tips. Notepad Avro/UniBijoy, WPS 64-bit, Chrome contenteditable PASS. Uninstall removed HKLM/HKCU/tips; loaded-DLL folder remained. Reinstall restored. Gmail/64-bit Word/clean profile pending |
| 2026-11-24 | Assistant A4 shortcut | `Ctrl+Alt+A` opens the Windows AI Assist panel and focuses the action picker; explicit selection/paste only. Desktop tests 20/20 and web build pass. TSF English suggestions, caret chip, and five-app matrix pending |
| 2026-11-24 | Assistant A1/A3/A5/A6/A7 | 24-row seed corpus + schema validator; Android floating-button service and settings; model-pack SHA-256/size/RAM verifier; local bandit rewards; Android privacy guard. 12 Android JVM tests pass; debug APK builds; privacy script passes. Device/model/Windows gates still pending |
| 2026-11-23 | TSF English foundation | `windows-ime/src/english.rs` bounded English context + Tier 0 suggestion provider; 4 unit tests, TSF suite 13 passed. No profile/candidate UI yet |
| 2026-11-23 | Assistant A0/A2 | Privacy/source matrix drafted; Android `ACTION_PROCESS_TEXT` + `ACTION_SEND` AI Assist activity with preview, Copy and process-text Replace; 4 JVM parser tests pass; debug APK builds. Model actions intentionally disabled until A5; A1/A3-A7 pending |
| 2026-11-23 | CI fix | TSF payload directory kept in clean checkouts so Tauri's `tsf-payload/*` resource glob resolves before staging; desktop tests 20/20 pass locally |
| 2026-11-22 | Test batch | Core 145, mobile 128, desktop 20, TSF 13, FFI 12+2, bench 10; bench gate PASS; LID 100% synthetic; ablation PASS at 0.0 delta; Android debug + androidTest compile PASS |
| 2026-11-24 | IME integration | Android Gboard layout (Tab at Shift, long-press caps, `✕`/`↵`) + TSF English profile/candidate list; core 145, TSF 15, Android JVM 15 (3 layout), LDPlayer 175+50 5/5 (layout + integrated); live TSF English UI check pending |

| 2026-11-24 | Android model pack | `.lekhokmodel` ZIP verification + SAF import + installed status; 24 JVM, 6/6 device; test-only pack installed; publisher signature and runtime pending |
| 2026-11-24 | Android model catalog | Multi-pack store + active selection + legacy migration; open-source Bengali/English catalog; host pack builder; 26 JVM, 7/7 device; llama.cpp runtime pending |
| 2026-11-24 | Android llama runtime | llama.cpp v1.0.0 JNI (x86_64 + arm64); Qwen2.5-0.5B pack load 1.5 s; English rewrite 9.7 s, Bengali 19.7 s with a one-shot prompt; 29 JVM, 7/7 device; RSS/battery/quality/arm64 device pending |

*Update this log after every phase gate. A passing build is not a compatibility result.*
