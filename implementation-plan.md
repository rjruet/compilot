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
| `core` tests | 107 passed, 0 failed, 1 ignored |
| `desktop/src-tauri` tests | 16 passed, 0 failed |
| `windows-ime` tests | 9 passed; keys, Avro and UniBijoy buffers |
| `core-ffi` tests | 12 passed; transliteration, gating, determinism, differential, panic isolation |
| Mobile core (`--no-default-features`) | 90 passed; AI/network layer excluded |
| `bench --check` | PASS; 137 next, 38 typo, 50 grammar cases; p95 0.624 ms |
| `predict_bench`, release, 640 calls | p50 0.6682 ms, p95 2.0516 ms, mean 0.9195 ms, 0 blocked |
| Web build | exit 0 |
| Android debug APK | build succeeded; Rust core packaged |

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
- The Android IME has no `INTERNET` permission and is not device-tested.
- CSP is still `null`; signing is configured in CI but not exercised; no auto-update.

### 2.4 Phase position

| Phase | Position | Meaning |
|---|---|---|
| 0 — Measurement lab | **Partial** | Harness, CI gate, and baseline exist; licensed corpora, domain slices, conformance snapshots, end-to-end p99/cold-start/memory, and UI paint metrics are missing |
| 1 — One core | **Partial** | FFI bridge, Android native core, profile v3, FFI panic isolation, and a 10k differential exist; a scheduled 100k run, 5-class Android matrix, and full transliteration centralisation are missing |
| 2 — Neural tier | **Partial** | Runtime trait, explicit budget, no-op reranker, and shadow comparison exist; concrete backends, Tier 1 model, and model manager are missing |
| 3 — Multilingual | **Not started** | EN + BN only; no LID, 20-language packs, or code-switch evaluation |
| 4 — Grammar/style | **Partial** | Rule grammar and spellfix exist; no GEC model, style system, or acceptance A/B |
| 5 — Windows excellence | **Partial/early** | TSF IME and UIA assist exist; verified workflows, pixel-matched ghost text, per-site rules, signing, and P0 policy fixes are missing |
| 6 — macOS/Linux | **Not started** | No shells |
| 7 — iOS | **Not started** | No extension |
| 8 — Scale/assurance | **Not started** | No 80+ language packs, WCAG audit, SBOM, rollback, or v1.0 reliability evidence |
| 9 — Prove against field | **Not started** | No external A/B or published benchmark scorecard |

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
- Full input-to-paint p99, UI paint, and battery traces. Engine p99, cold start,
  and process memory are measured; the desktop paint/battery harness is not.

**Exit gate:** dashboards/reports exist, thresholds are written, and every later phase is judged against them. The held-out split stays frozen and out of training.

**Competitor read:** without this lab, Lightkey’s 80+ languages and Typeahead’s local-LLM claims cannot be compared honestly.

### Phase 1 — One core, one truth (verdict weeks 3–9)

**Status: Complete (local + hosted nightly).**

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
- Transliteration and UniBijoy layout live in `core`; the TSF service and
  Android both consume them.

Residual measurement (not a code gap):

- A full 137/38/50 corpus run on Android. The current evidence is the same core,
  the 10k/100k FFI differential, the five-class smoke suite, and the 23-case
  golden snapshot. The hosted nightly 100k run passed on 2026-11-22
  (run 44977074666).

**Exit gate:** one implementation, Android accuracy equals desktop, zero
conformance drift. The Kotlin engine is deleted; the FFI/conformance evidence
above is the drift gate.

**Competitor read:** this is how Lekhok can match Typeahead’s Mac-native coherence and Lightkey’s Windows coverage without maintaining two engines.

### Phase 2 — Neural tier that beats n-grams (verdict weeks 9–18)

**Status: Partial.**

Already present:

- `core/src/runtime.rs`: `Backend`, `RuntimeBudget`, `RerankRequest`, `Reranker`, `NoopReranker`, and `shadow_compare`.
- Shadow mode keeps the baseline offer visible while recording the candidate.
- Unit tests cover the no-op path, change detection, same/unavailable outcomes, and the default budget.

Still missing:

- Concrete llama.cpp / ORT / Core ML / NNAPI backends.
- Tier 1 reranker/generator, prefix cache, cancellation, and model manager.
- Shadow-mode corpus comparison, ablation, and the full latency/memory/battery quality gates.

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

**Status: Not started.**

Build:

- Per-token language ID; unified EN/BN/romanized vocabulary; code-switch-aware ranking.
- Romanized Bengali normalization and ambiguity handling.
- Language packs: 20 languages with per-language dictionaries and evaluation slices.
- Spelling: noisy-channel plus neural reranker; Bengali-specific rules.
- Golden tests for every transliteration/UniBijoy mapping and composition rule.

**Gates:**

- LID accuracy ≥ 98% tokens on the mixed corpus.
- Mixed EN–BN keystroke savings +10 points over Phase 2.
- Spelling precision ≥ 95%, recall ≥ 60%, CER reduction ≥ 50%.
- No language may drop more than 2 points when another improves.
- Golden transliteration/composition tests pass.

**Exit gate:** the bilingual claim is evidence-based; 20 languages have published per-language scores.

**Competitor read:** Lightkey claims 80+ languages; Typeahead claims 16. Twenty evaluated languages is the first credible parity step; 80+ is Phase 8.

### Phase 4 — Grammar and style (verdict weeks 18–28)

**Status: Partial.**

Already present:

- Rule-based grammar and spellfix with span-scoped edits.
- Caret-nearest edit selection and suffix preservation.

Build:

- Small GEC model scoped to word/phrase; the rule layer stays as the fast floor.
- Per-app tone/style profiles and custom instructions.
- Snippets/expansions and undo grouping.
- False-correction suppression: only offer when confidence and context agree.

**Gates:**

- Grammar F0.5 ≥ 0.70 EN, ≥ 0.55 BN on held-out sets.
- False corrections ≤ 5 per 100 words; a wrong correction is a P0 bug.
- Scope tests: never rewrite outside the edited span; suffix preserved; mid-word refused.
- A/B against rule-only: acceptance rate must rise, not just coverage.

**Exit gate:** grammar is trustworthy, not an over-corrector.

**Competitor read:** Typeahead does not claim grammar; TypeSeer is experimental. A high-precision grammar layer is a chance to lead, but only if the false-fix budget is real.

### Phase 5 — Windows excellence (verdict weeks 22–32)

**Status: Partial/early.**

Already present:

- Windows TSF text service with Avro and UniBijoy profiles.
- UIA assist path with caret reading, suffix preservation, app identity, per-app switches, and a floating bar.
- Solid palette and no gradients.

Build:

- TSF/IME as the primary path; UIA + `SendInput` as fallback.
- Pixel-matched ghost text in the target app’s font, with mid-line acceptance.
- Per-app and per-site rules; Gmail compose-body scoping; block Search, To/Cc/Bcc, and Subject.
- Tray, autostart, pause, and floating-bar parity.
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

**Status: Not started.**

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

**Status: Not started.**

Build:

- Keyboard extension: Tier 0 plus the smallest viable Tier 1 model, target ≤ 40 MB; App Group storage; mmap.
- No network (`RequestsOpenAccess` off), no cross-app context, no mic — by design.
- Suggestion bar, Bengali layouts, transliteration, and learning inside the extension.

**Gates:**

- Memory ceiling per device class; extension kill/restart test; cold start ≤ 300 ms.
- Host-app matrix: Messages, Mail, Safari, Notes, WhatsApp; secure fields use the system keyboard.
- No-network proof: packet capture plus entitlement audit.
- Prediction parity with Tier 0 desktop; Tier 1 differences documented.
- App Store review checklist: privacy manifest, no required full access, no misleading claims.

**Exit gate:** an honest iOS product that is fast and stable within Apple’s constraints.

**Competitor read:** neither Lightkey nor Typeahead is on iOS. This is first-mover territory, but only if the local-only promise is true. The Bengali plan’s cloud-first iOS recommendation is rejected.

### Phase 8 — Scale to 80+ languages, accessibility, assurance (verdict weeks 38–50)

**Status: Not started.**

Build:

- Multilingual model and language packs to 80+ languages, each with an evaluation slice and dictionary.
- Screen-reader pass, 200% scaling, contrast, reduced motion, RTL, Bengali rendering.
- Security: `cargo-deny`, dependency audit, secret scanning, fuzz corpus in CI, SBOM, reproducible builds.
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

**Status: Not started.**

- Blind human A/B on the same hardware and documents: Lekhok vs Lightkey, Foretype, TypeSeer, Typeahead.
- Publish a reproducible benchmark: corpus, harness, numbers, versions, dates.
- Track competitor releases quarterly and re-run the scorecard.
- Model promotion: shadow → 5% canary → 100%, with automatic rollback on accuracy, latency, or privacy gates.

**Gate:** an external reader can reproduce the numbers without our help.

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

1. **Freeze the baseline:** run every suite in §10 and store the first post-rebuild benchmark snapshot.
2. **Close the P0 policy defects** in the Windows trust blockers list before any further coverage work.
3. **Verify the three workflows:** Notepad, Gmail/Chrome, Word; record versions and pass/fail.
4. **Finish Phase 0:** licensed corpora, 20 domain slices, LID, conformance snapshots, end-to-end p99/cold start/memory, UI paint metrics, reproducibility.
5. **Finish Phase 1:** schedule the 100k differential gate, run the Android five-device matrix, and finish transliteration centralisation. Profile v3, FFI crash isolation, and the 10k CI differential are already in place.
6. **Harden the release surface:** signing, updater, CSP, Android release signing/minify, privacy policy, support route, changelog.
7. **Ratify the decision register** in §0.1 so engineering does not re-litigate free-vs-trial, iOS-local-vs-cloud, or UIA-vs-extension.
8. **Publish the competitor scorecard** with versions and dates, then re-run it quarterly.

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
| 2026-11-22 | Release gate | Not met: zero Verified workflows; CSP null; no auto-update; signing not exercised |

*Update this log after every phase gate. A passing build is not a compatibility result.*
