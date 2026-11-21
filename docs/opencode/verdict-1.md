# Lekhok — comprehensive competitive plan (v1)

**Baseline:** repository state of 2026-11-21 — Rust core, Tauri Windows app, native Android IME, optional BYOK AI.
**Scope:** Windows, macOS, Linux, Android and iOS.
**Purpose:** make Lekhok the best product in its category on every measurable parameter, with each phase gated by tests and recorded evidence rather than dates.

---

# Goal: beat the field on every parameter

**Product thesis:** the *fastest, most accurate private bilingual keyboard* — deterministic floor + small on-device neural tier + optional explicit AI, on Windows, macOS, Linux, Android and iOS.

**Parameters we must win (and how they are scored):**

| Parameter | Metric | Competitor reference |
|---|---|---|
| Accuracy | top-1 / top-3 next-word, MRR, keystroke savings | Foretype claims ~40–45% savings; Lightkey claims neural prediction |
| Spelling | precision / recall / CER reduction | Lightkey real-time spelling |
| Grammar | F0.5, false corrections per 100 words | Typeahead: none; TypeSeer: experimental |
| Multilingual | LID accuracy, code-switch accuracy, languages with eval | Lightkey 80+, Foretype 40+ |
| Speed | end-to-end p50/p95/p99, cold start | Lightkey claims <10 ms; Foretype 46–147 ms |
| Footprint | idle RSS, model size, battery per 10k keys | all competitors are heavy on Mac (1–4 GB models) |
| Coverage | OS × app matrix, verified workflows | Lightkey Windows-first; others Mac-first |
| Privacy | network calls in keyboard process, secret leaks | all claim local; we must prove it |
| Reliability | crash-free sessions, ANR, stale offers | not published by competitors |
| UX / a11y | acceptance rate, undo, WCAG 2.2 AA | Typeahead/TypeSeer strong on polish |

**Hard rule:** never regress the deterministic floor. Every phase must keep Tier 0 working with zero model, zero network, zero permissions.

---

## Phase 0 — Measurement lab before features (weeks 0–3)

Nothing can be called "best" without a scoreboard.

**Build**
- `bench/` crate + CI job; fixed seeds; stored JSON results per commit.
- Corpora (licensed/consented only): English email/chat/docs; Bengali prose/chat; **romanized Bengali**; mixed EN–BN code-switch; typo corpus (synthetic edits + real typos); grammar corpus (EN public GEC set + hand-labelled BN); 20 domain slices (legal, medical, tech, social).
- Baseline runs: current n-gram engine, + rule grammar, + current UIA path.

**Tests / gates**
- Conformance harness: request → prediction snapshots, versioned.
- Accuracy report: top-1/top-3/MRR, keystroke savings, spelling P/R, grammar F0.5, LID accuracy.
- Performance report: p50/p95/p99 engine and end-to-end, memory, cold start.
- Reproducibility test: two runs on same commit produce identical numbers.

**Exit:** dashboards exist, thresholds are written, every later phase is judged against them.

---

## Phase 1 — One core, one truth (weeks 3–9)

**Build**
- `core-ffi/` via **UniFFI**; delete the Kotlin engine (`BilingualEngine.kt` becomes an adapter).
- Profile schema v3: portable JSON, atomic writes, migration tests.
- Windows input: event hooks/TSF behind a flag, 80 ms polling kept as fallback.
- Shared transliteration/Bengali layout moved fully into core.

**Tests / gates**
- FFI round-trip tests (Rust ↔ Kotlin ↔ Swift), malformed input fuzz.
- **Differential test: Rust vs Kotlin adapter must return identical suggestions for 100k requests.**
- Property tests: Unicode boundaries, script classification, profile round-trip, `forget` invariants.
- Android instrumented tests on 5 device classes (API 26, 30, 34, low-RAM, tablet).
- Crash isolation test: engine panic → keyboard stays alive, suggestions off, no crash loop.

**Exit:** one implementation; Android accuracy = desktop accuracy; zero conformance drift.

---

## Phase 2 — Neural tier that actually beats n-grams (weeks 9–18)

**Build**
- `runtime/` trait with backends: **llama.cpp** (desktop), **ORT/Core ML** (Apple), **ORT Mobile/NNAPI** (Android).
- Tier 1: 0.3–1B quantized model used as **reranker + phrase generator** on top of Tier 0.
- Prefix caching, speculative start on debounce, cancellation on keystroke, token healing.
- Tier 2: 1.7–4B optional on 16 GB+ desktops.
- Model manager: hardware gating, checksummed download, idle unload.

**Tests / gates**
- Shadow mode: new model runs alongside old, no UI change; compare offline.
- Ablation: Tier0 vs Tier0+Tier1 vs Tier0+Tier2 on the same corpus.
- Perf gates: desktop p95 ≤ 40 ms warm; Android p95 ≤ 80 ms; cold start ≤ 300 ms.
- Memory gates: desktop ≤ 250 MB with Tier 1; Android IME ≤ 120 MB.
- Battery: ≤ 5% per 10k keystrokes vs baseline; no wake locks.
- Quality gates: **keystroke savings ≥ 35% EN / ≥ 25% BN**, top-1 +10 points over Phase 1, and no latency regression.

**Exit:** measurable accuracy jump with hard latency/memory ceilings; automatic rollback if any gate fails.

---

## Phase 3 — Multilingual and code-switching (weeks 14–24)

**Build**
- Per-token **language ID**; unified EN/BN/romanized vocabulary; code-switch-aware ranking.
- Romanized Bengali normalization and ambiguity handling.
- Language packs: 20 languages with per-language dictionaries + eval; transliteration for Bengali first-class.
- Spelling: noisy-channel + neural reranker; Bengali-specific rules.

**Tests / gates**
- LID accuracy ≥ 98% tokens on mixed corpus.
- Mixed EN–BN keystroke savings +10 points over Phase 2.
- Spelling: precision ≥ 95% (no wrong corrections), recall ≥ 60%, CER reduction ≥ 50%.
- Per-language regression gate: no language may drop >2 points when another improves.
- Golden tests for every transliteration/UniBijoy mapping and composition rule.

**Exit:** bilingual claim is evidence-based; 20 languages with published per-language scores.

---

## Phase 4 — Grammar and style (weeks 18–28)

**Build**
- Small GEC model (seq2seq/encoder-decoder) scoped to word/phrase; rule layer stays as fast floor.
- Per-app tone/style profiles; snippets/expansions; undo grouping.
- False-correction suppression: only offer when confidence and context agree.

**Tests / gates**
- Grammar F0.5 ≥ 0.70 EN, ≥ 0.55 BN on held-out sets.
- **False corrections ≤ 5 per 100 words**; a wrong correction is a P0 bug.
- Scope tests: never rewrite outside the edited span; suffix preserved; mid-word refused.
- A/B against rule-only: acceptance rate must rise, not just coverage.

**Exit:** grammar is a trustworthy feature, not an over-corrector.

---

## Phase 5 — Windows excellence (weeks 22–32)

**Build**
- TSF/IME text service as primary path; UIA + `SendInput` fallback.
- Pixel-matched ghost text, mid-line acceptance, per-app and per-site rules.
- Tray, autostart, pause, floating bar parity; signed installer.

**Tests / gates**
- Automation harness (WinAppDriver/UI Automation + Playwright) for Notepad, Word, Chrome/Gmail, WhatsApp Desktop, Slack, VS Code, Notepad++.
- Ten manual checks per workflow, recorded evidence; **≥3 Verified workflows** to ship.
- Stale-offer test: type between offer and Tab → offer dropped, never misapplied.
- Soak: 8 hours continuous typing, no leak, no focus theft, no crash.
- Signature/install/uninstall/rollback tests.

**Exit:** the compatibility matrix stops saying "Untested".

---

## Phase 6 — macOS + Linux (weeks 26–38)

**Build**
- macOS: **InputMethodKit** IME first; Accessibility overlay second; Core ML/MLX tier; notarized DMG.
- Linux: **IBus** engine first (Fcitx5 second); AT-SPI overlay best-effort; AppImage/deb/rpm.
- Shared settings UI reused via Tauri; input path never in the webview.

**Tests / gates**
- macOS XCTest UI tests across Mail, Notes, Safari/Chrome, Slack, VS Code; permission-denied path tested.
- Notarization + Gatekeeper test on a clean machine.
- Linux: IBus engine integration tests under X11 and Wayland; AT-SPI absence must degrade gracefully.
- Per-platform conformance: identical predictions to Windows for the same request.
- ≤ 50 ms desktop p95 on both.

**Exit:** two more signed, verified platforms; documented capability differences.

---

## Phase 7 — iOS, designed to its limits (weeks 32–44)

**Build**
- Keyboard extension: Tier 0 + smallest viable Tier 1 model (target ≤ 40 MB), App Group storage, mmap.
- No network (`RequestsOpenAccess` off), no cross-app context, no mic — by design.
- Suggestion bar, Bengali layouts, transliteration, learning inside the extension.

**Tests / gates**
- Memory ceiling test per device class; extension kill/restart test; cold start ≤ 300 ms.
- Host-app matrix: Messages, Mail, Safari, Notes, WhatsApp; secure fields → system keyboard.
- No-network proof: packet capture + entitlement audit.
- Prediction parity with Tier 0 desktop (Tier 1 may differ; documented).
- App Store review checklist: privacy manifest, no required full access, no misleading claims.

**Exit:** honest iOS product that is fast and stable within Apple's constraints.

---

## Phase 8 — Scale to 80+ languages, accessibility, assurance (weeks 38–50)

**Build**
- Multilingual model + language packs to 80+ languages, each with an eval slice and dictionary.
- Screen-reader pass, 200% scaling, contrast, reduced motion, RTL, Bengali rendering.
- Security: `cargo-deny`, dependency audit, secret scanning, fuzz corpus in CI, SBOM, reproducible builds.
- Release engineering: signing (Windows/macOS), notarization, Android keystore, update channel with rollback.

**Tests / gates**
- No language ships without: top-1/top-3, latency, memory, and 3 verifications.
- WCAG 2.2 AA audit + manual screen-reader scripts.
- Privacy audit: zero network in keyboard/IME processes; zero secrets in logs/profile; redaction tests.
- Update test: bad update rolls back automatically.
- Reliability: crash-free ≥ 99.7%, ANR ≤ 0.05%.

**Exit:** v1.0 quality bar across all five platforms.

---

## Phase 9 — Prove it against the field (continuous, from Phase 2)

- Blind human A/B on the same hardware and documents: our build vs Lightkey, Foretype, TypeSeer, Typeahead.
- Publish a reproducible benchmark: corpus, harness, numbers, versions, dates.
- Track competitor releases quarterly; re-run the scorecard.
- Model promotion: shadow → 5% canary → 100%, with automatic rollback on accuracy/latency/privacy gates.

---

## Test architecture (applies to every phase)

| Layer | What it proves |
|---|---|
| Unit | logic correctness (Rust, Kotlin, Swift) |
| Property-based | invariants (Unicode, spans, profile, forget) |
| Fuzz | FFI, profile JSON, transliteration, input parsing |
| Golden/conformance | every shell returns identical results |
| Differential | Rust core vs each binding; Tier1 vs Tier0 |
| Integration | Tauri commands, IME services, TSF, IBus, extensions |
| UI automation | real apps on real OSes; offer/accept/stale/undo |
| Performance | p50/p95/p99, cold start, memory, soak |
| Battery | per-10k-keystroke drain, wake locks |
| Privacy/security | no-network, secret gates, credential stores, audits |
| Accessibility | screen reader, scaling, contrast, motion |
| Model eval | top-k, savings, spelling, grammar, LID, per-language |
| Release | signing, notarization, install/update/rollback |

**Merge gates (all phases):** unit + property + fuzz pass; conformance 100%; perf budgets met; privacy invariants pass; no open P0/P1; docs updated. **Release gates:** device/app matrix evidence, accessibility pass, security audit, rollback proven.

---

## Definition of "best" per parameter (v1.0 targets)

| Parameter | Target |
|---|---|
| Keystroke savings | ≥ 45% EN, ≥ 35% BN, ≥ 35% mixed (own corpus, same documents) |
| Top-1 / top-3 | ≥ 45% / ≥ 70% EN; ≥ 35% / ≥ 60% BN |
| Spelling | precision ≥ 95%, recall ≥ 60%, CER reduction ≥ 50% |
| Grammar | F0.5 ≥ 0.70 EN, ≥ 0.55 BN, ≤ 5 false fixes/100 words |
| Multilingual | 80+ languages with eval; LID ≥ 98%; code-switch ≥ 35% savings |
| Latency | desktop p95 ≤ 40 ms; mobile p95 ≤ 80 ms; cold start ≤ 300 ms |
| Memory | desktop ≤ 250 MB with Tier 1; Android ≤ 120 MB; iOS within extension limit |
| Battery | ≤ 5% per 10k keystrokes over baseline |
| Coverage | 5 OSes; ≥ 10 verified apps per desktop OS, ≥ 5 mobile hosts |
| Privacy | zero network in keyboard processes; zero secret leaks; audited |
| Reliability | crash-free ≥ 99.7%; ANR ≤ 0.05%; stale offers ≤ 0.5% |
| Accessibility | WCAG 2.2 AA |
| Distribution | signed + notarized + rollback; SBOM |

---

## Top risks and mitigations

| Risk | Mitigation |
|---|---|
| Model too slow/low-RAM on Android | tiering, 0.3B floor, ORT/NNAPI, unload idle, hardware gating |
| iOS extension memory kills the feature | Tier 0 first, 20–40 MB model ceiling, test on oldest device |
| Linux Wayland blocks injection | IBus/Fcitx5 engine as primary, no global-hook promises |
| Two engines drift again | UniFFI + differential conformance gate in CI |
| Benchmark overfitting | held-out sets, human eval, quarterly refresh, no training on eval data |
| Bengali data scarcity | licensed corpora + synthetic typos + human review; publish per-language scores |
| Over-correction destroys trust | false-fix budget; corrections are P0 bugs; easy undo |
| Privacy claim challenged | static analysis, packet capture, audit report, no-network entitlements |
| Store policy rejection | decide distribution per platform early; keyboard-only iOS scope |

---

## Dependencies and sequencing

```
P0 eval ──► P1 unify ──► P2 neural ──► P3 multilingual ──► P4 grammar
                 │             │                │
                 └──► P5 Windows ──► P6 macOS/Linux ──► P7 iOS ──► P8 scale/assurance
                                                             └──► P9 proof (continuous)
```

Roughly **12 months** with parallel core/ML, platform, QA, and release streams; each phase is shippable on its own and gated by numbers, not dates.

---

## Immediate next actions (Phase 0 kick-off)

1. Freeze the baseline: run `core` tests, desktop tests, web build, Android APK, `predict_bench`; store results as the first benchmark snapshot.
2. Create `bench/` with the metric definitions above and a stable seed.
3. Assemble the first corpora and label the grammar/typo slices.
4. Add the CI perf job and the conformance snapshot format.
5. Record the current competitive scorecard (Lightkey, Foretype, TypeSeer, Typeahead) with versions and dates.
