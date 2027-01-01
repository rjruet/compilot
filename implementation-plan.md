# Lekhok implementation plan (v2 — verdict-led)

**Date:** 2026-11-22
**Revised:** 2026-11-24 — completed Windows slice
**Supersedes:** `implementation-plan.md` dated 2026-11-21
**Controlling plan:** [docs/opencode/verdict-1.md](docs/opencode/verdict-1.md) — architecture, phase order, gates, and v1.0 targets.
**Competitive input:** [lightkey-typeahead-feature-plan-bn.md](lightkey-typeahead-feature-plan-bn.md) — feature inventory only; not a commitment to copy every feature, price, platform order, or architecture.
**Status evidence:** [gaps.md](gaps.md), [docs/implementation-status.md](docs/implementation-status.md), `bench/`, `.github/workflows/`.

> **Precedence:** if this plan and `verdict-1.md` disagree, `verdict-1.md` wins. If `verdict-1.md` and the Bengali competitor plan disagree, `verdict-1.md` wins. The repository is the only evidence of what is actually built.

**Revision 2026-11-24:** this revision records the completed Windows slice:
Bijoy Classic Unicode TSF behavior and focused Notepad checks; repaired TSF
artifact integrity; OpenCode Zen/Go lanes and public catalog discovery; Windows
`.lekhokmodel`/llama.cpp parity with Android; and the native caret AI icon. It
does not mark any compatibility workflow Verified, does not claim publisher
signatures or live authenticated BYOK inference, and leaves the v0.2 gate unmet.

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
| Windows input path | App-owned non-activating **Lekhok Keyboard** (Option B) for explicit direct typing with English, Avro, UniBijoy and optional UniBijoy Old, plus a temporary `WH_KEYBOARD_LL` hook only while that explicit keyboard window is visible (policy B.2) for physical Bengali keys; UIA + `SendInput` Write anywhere remains the inline suggestion overlay; legacy TSF tooling is developer-only and not bundled/installed | System TSF/IME install, UAC, language-list edits, permanent global hook or admin dependency |
| Windows Bengali behavior | Sign-first UniBijoy, historical UniBijoy Old (`unibijoy_old`, AltGr) and Avro share the pure Rust tables between editor and app-owned keyboard; legacy `windows-ime/` keeps the old sign-first board for developer reference only | A new profile identity or the older Latin-then-`Tab` offer as the direct keyboard |
| Windows AI provider | One OpenCode provider with Zen/Go lanes, separate URLs/models, and one shared key | Two providers, split keys, or a cloud autocomplete path |
| Windows local model | `.lekhokmodel` parity with Android; bundled llama.cpp `v1.0.0` (`b1b770d`) x64 for explicit actions | Desktop-only pack format, cloud-only assistance, or inference on the keystroke path |
| Caret AI access | Native non-activating overlay adjacent to the caret | A focus-taking webview popup or mouse-following window |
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

## 2. Current baseline (revised 2026-11-24)

### 2.1 Repository and build

The checkout is now a Git repository on GitHub (`rjruet/compilot`), with:

- `.github/workflows/ci.yml` — core, bench, desktop, legacy Windows TSF tooling (not bundled), FFI, Android, installer, and the admin-free Windows bundle check.
- `.github/workflows/release.yml` — tagged/manual release path with the same TSF-absence bundle check.
- `core/` — Rust prediction engine.
- `core-ffi/` — UniFFI bridge, already used by Android.
- `desktop/` — Tauri Windows app, app-owned Lekhok Keyboard, UIA assist path, native caret AI overlay, and `.lekhokmodel`/llama.cpp x64 runtime.
- `windows-ime/` — legacy TSF developer tooling only; not staged, bundled or installed. Optional non-elevated cleanup for old per-user tips is `windows-ime/scripts/remove-user-profiles.ps1`.
- `android/` — native Android IME using the Rust core through UniFFI; suggestions fail closed if the native library cannot load.
- `bench/` — offline accuracy/latency harness with CI gate.

### 2.2 Recorded test and benchmark evidence

These are the last recorded numbers, not a claim that the current working tree is green. Re-run the commands in §9 before every phase exit.

| Suite | Last recorded result |
|---|---|
| `core` tests | 215 passed, 2 ignored (2026-12-21 v0.1.33-preview release prep gate: `ai` feature `--all-targets`; 162 passed with `--no-default-features`; `predict_bench` 640 calls p50 0.1556 ms / p95 0.3165 ms / mean 0.1725 ms) |
| `desktop/src-tauri` tests | 217 passed, 5 ignored (2026-12-21 v0.1.33-preview release prep gate rerun; Custom endpoint chip draft/save/Test and earlier dictionary prefix-completion, meaning AI migration, popup/Esc, Scintilla/capture guards and AI priority tests; three local-model probes plus two live release-feed probes ignored) |
| `windows-ime` tests | 23 passed (2026-12-21 v0.1.33-preview release prep gate rerun; tests + release DLL rebuilt); Bengali composition, artifact/profile behavior, English suggestion provider |
| caret AI overlay tests | 23 passed, 2 ignored (2026-12-21 v0.1.33-preview release prep gate rerun), including 8 px drag-jitter threshold and animated busy-dot phases; native window contract is the ignored manual check |
| `core-ffi` tests | 12 unit + 2 conformance passed, 1 ignored (2026-12-21 v0.1.33-preview release prep gate rerun); transliteration, gating, determinism, differential, panic isolation, full snapshot |
| Mobile core (`--no-default-features`) | 162 passed (2026-12-21 v0.1.33-preview release prep gate rerun); AI/network layer excluded |
| `bench` tests | 10 + 1 assistant corpus passed (2026-12-21 v0.1.33-preview release prep gate rerun); corpus-rights manifest included |
| `bench --check` | PASS; 175 samples, p50 0.002 ms / p95 0.005 ms / p99 0.011 ms (2026-12-21 v0.1.33-preview release prep gate rerun); langpacks 20 packs/60 cases/238 tokens/100%/100%, ablation 0.0 delta |
| Android instrumented | 2026-12-04 five-class run passed; 2026-12-21 v0.1.33-preview release prep gate rerun rebuilt 3-ABI native core (`-SkipBindings`) + `android/core-artifacts.json` sync PASS (`core_version=0.1.33-preview`), JVM 33 tests passed, `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, APK 18,906,041 bytes), privacy guard PASS; current five-device `FullCorpusInstrumentedTest` rerun pending (no device) |
| `langpacks` gate | PASS (2026-12-21 v0.1.33-preview release prep gate rerun); 20 packs, 60 synthetic cases, 238/238 classified tokens, 100% accuracy, 100% coverage |
| `ablation` gate | PASS (2026-12-21 v0.1.33-preview release prep gate rerun); Tier 1 stays shadow-only, 0.0 top-1 delta |
| `npm` checks | `npm run build` PASS + 109 passed (2026-12-21 v0.1.33-preview release prep gate rerun; Custom endpoint static regression included) |
| Android debug APK | 2026-12-21 v0.1.33-preview release prep gate build passed (18,906,041 bytes; contains 3 ABI core libs + `assets/local-models.json`); JVM unit 33 passed, 0 failed; privacy guard PASS; Android core sync PASS |
| Format/parse checks | passed (2026-12-21 v0.1.33-preview release prep gate rerun; fmt across core/bench/desktop/core-ffi/windows-ime/caret-icon, npm build, verify-version PASS (`0.1.33-preview`, `version_code=133`), contrast 174/0/12 PASS) |

**Bench quality baseline:**

> **Superseded on 2026-11-25 by the seed-dictionary removal** (`gaps.md`
> Appendix E). Every figure below was measured with the built-in seed
> dictionaries present. Those dictionaries are deleted, so a fresh profile now
> scores **0.0% top-1 on every next-word split — held-out, English, and
> domains** (measured 2026-12-04: `next`/`heldout`/`english next` all
> 0.0 / 0.0 / MRR 0.000). The bench gate still reports PASS because the
> next-word floors were reset to 0 at the same time, so **PASS on `bench
> --check` is not an accuracy result**. Typo, grammar, LID, and latency gates
> are unaffected and still meaningful. The numbers below are retained only as
> the pre-removal reference that Phase 2's target is stated against.

- Seed split: top-1 97.9%, top-3 99.0%, MRR 0.985 (regression only; do not present as product quality).
- Held-out split: **top-1 7.5%**, top-3 15.0%, MRR 0.113 (the pre-removal honest baseline).
- English slice: top-1 96.6%, top-3 98.3%.
- Typos: 100% precision/recall on 38 cases, including 12 Bengali.
- Grammar: F0.5 1.000 on 50 cases, including 13 Bengali.
- Latency: latest recorded bench p95 0.779 ms (2026-11-24); the earlier baseline was p50 0.105 ms, p95 0.624 ms, p99 1.328 ms.

The gap between the seed and held-out splits is the central quality problem Phase 2 must fix.

### 2.3 Compatibility truth

- Notepad, Gmail in Chrome, and Word are all **Untested** for the complete OS-wide assist workflow. Focused Notepad TSF codepoint/Backspace and caret-icon visibility/focus/click checks passed separately.
- The Windows TSF IME now uses the fixed sign-first Bijoy Classic Unicode behind persisted `unibijoy` with its GUID unchanged. Focused Notepad checks pass for কি, কো, আ, ক্ত, exact Backspace, no AltGr, plus Avro and English passthrough. The desktop/floating bar additionally offers historical UniBijoy Old with AltGr; the TSF language profile does not select it. Word, Gmail, 32-bit hosts, elevated windows, and the secure desktop remain unverified.
- The installed/staged release DLL mismatch is repaired: SHA-256 `A7928D76D0C5ACF4A8F5E02CF059A36384756FEBC9D545C5BA66DCAC4A0D542D`. English profile code is present and `status.ps1` is corrected; live English candidate UI is still unverified, and the bundle verifier now rejects stale payloads.
- No row in the compatibility matrix is **Verified**, so the v0.2 release gate is not met. A clean-profile install is not proven.
- The Android IME has no `INTERNET` permission; five-class smoke tests pass, and the full 175+50 corpus passes on all five device classes (2026-12-04).
- CSP is restrictive but not runtime-verified; signing is configured in CI but not exercised; no auto-update.

### 2.4 Phase position

| Phase | Position | Meaning |
|---|---|---|
| 0 — Measurement lab | **Partial** | Harness, CI gate, baseline, corpus-rights manifest, cold start/memory, editor paint trace, and paint/battery report primitives exist; licensed corpora and native/external paint/battery traces are missing |
| 1 - One core | **Complete (code and device parity)** | FFI bridge, Android native core, profile v3, panic isolation, 10k/100k differential, five-class matrix, and a full 137/38/50 snapshot asset exist; the full 175+50 corpus passes 5/5 on LDPlayer Android 9 and 1/1 on all five emulator classes (2026-12-04) |
| 2 - Neural tier | **Partial (runtime)** | Model lifecycle and shadow linear Tier 1 exist; Windows x64 and Android `.lekhokmodel`/llama.cpp runtimes pass real inference smoke (Windows 184.68 s). Curated catalog, verified download, streaming, cancellation, 4K context, KV prefix reuse, opt-in window context, bundled/measured Vulkan runtime, cache reuse, persisted local-source selection with active-pack controls, weights+headroom pre-load RAM guard, per-app tone, session metrics and a non-activating caret action menu exist. The Intel UHD 630 Vulkan path is slower than CPU (warm first token 88 vs 62 ms; 11.6 vs 16.0 tok/s); no discrete-GPU result, clipboard fallback, trained prediction lift, publisher signature, quality corpus, UI/resource proof, or ARM64 device result. Peak RSS is measured: 1,125 MB CPU / 1,679 MB Vulkan loaded, 8 MB / 243 MB retained after unload; the 250 MB Tier 1 ceiling is not met. |
| 3 — Multilingual | **Partial** | 20 language packs, sentence-level LID, romanized-Bengali floor, synthetic per-language slices, and focused Bijoy Classic Unicode TSF composition exist; no licensed per-language corpora, neural LID, full code-switch ranking, or broad direct-input host proof. |
| 4 — Grammar/style | **Partial** | Rule grammar/spellfix plus style profiles, snippets, and undo groups exist; no GEC model or acceptance A/B |
| 5 — Windows excellence | **Partial** | App-owned non-activating Lekhok Keyboard (English, Avro, UniBijoy, optional UniBijoy Old with AltGr) replaces the bundled TSF path: no TSF payload/hooks/registration/UAC/admin/system layout; shared Rust engine, live checks in Notepad, Chrome, WinForms read-only/password/blocked-app hosts, no-log/no-learning and privacy gates; TSF removed from installer and build; optional non-elevated legacy user cleanup added. No Verified workflow, clean-profile installer proof, publisher signature, or complete Word/Gmail/32-bit/elevated/secure-desktop proof. |
| 6 — macOS/Linux | **Scaffold only** | InputMethodKit and IBus source scaffolds exist; neither is built or tested |
| 7 — iOS | **Scaffold only** | Keyboard-extension source + local-only Info.plist exist; not built or tested |
| 8 — Scale/assurance | **Partial** | `cargo deny check` PASS on five manifests; SBOM review PASS (781 components); automated WCAG contrast PASS (87 pairs); reproducible build PASS (`lekhok_ime.dll` byte-identical). Still open: manual WCAG 2.2 AA audit, 80+ languages, and cross-platform release engineering |
| 9 — Prove against field | **Partial (harness)** | Blind A/B report and model-promotion gate exist; no external A/B or published scorecard |

---

## 3. Competitive feature scorecard

**Source caveat:** competitor cells come from the public-product research in `lightkey-typeahead-feature-plan-bn.md` (20 November 2026). They are public claims, not our measurements. “Not listed” means the capability was not found in that research, not that it is proven absent.

**Legend:** **Yes** = shipped or claimed; **Partial** = limited or unverified; **No** = not offered/not found; **n/s** = not specified.

### 3.1 Core prediction and acceptance

| Capability | Lightkey | Typeahead | Lekhok today | Target |
|---|---|---|---|---|
| Next-word prediction | Yes | Yes | Partial; fresh profile 0.0% (7.5% held-out was seed-derived, removed 2026-11-25) | Phase 2 |
| Phrase completion | Yes | Yes | Partial | Phase 2 |
| Full-sentence / next-sentence generation | No; 18-word max | Yes | No | Phase 2–4 |
| Single suggestion up to 18 words | Yes | n/s | Partial; desktop 18, Android 3 | Phase 5 |
| Inline ghost text at the caret | Yes | Yes | Partial; floating bar/UIA overlay | Phase 5 |
| Tab / Right-arrow / Esc | Tab | Yes | Yes; desktop rebindable (Tab/→/Esc defaults), Android tap | Phase 5 |
| Type-to-steer and custom accept keys | No / Yes | Yes | Partial; desktop accept/next-word/dismiss rebindable; type-to-steer absent | Phase 5 |
| Real-time spelling correction | Yes | Yes | Partial; small corpus | Phase 3 |
| Grammar correction | Not claimed | No | Partial; rule layer | Phase 4 |
| Adaptive typing speed/density/timing | Yes | Yes | Yes; core adaptive timing | Phase 0–2 |

### 3.2 Learning, context, and style

| Capability | Lightkey | Typeahead | Lekhok today | Target |
|---|---|---|---|---|
| On-device personal learning | Yes | Yes | Yes, partial | Phase 1–4 |
| Go-to lines, signatures, names | Yes | Yes | No | Phase 4 |
| Vocabulary import | Yes | No | No | Post-1.0 |
| Profile backup/restore/portability | Yes | No | Partial; desktop DPAPI profile, local `.lekbackup` backup/restore and per-account shared `app.lekhok.desktop` encrypted Drive sync with deterministic multi-device merge; built-in `lekhok-sync` OAuth desktop client automatic (user signs in with own Gmail; OAuth override UI removed, build-time override remains); Android plaintext/no UI | Phase 1/8 |
| Learning management UI | Partial | Yes | No | Phase 4 |
| Window/screen context | No | Yes | Partial; 600-char UIA context | Phase 4 |
| Clipboard context, opt-in | No | Yes | No | Phase 4 |
| Per-app style and custom instructions | No | Yes | No | Phase 4 |
| Built-in/custom tone styles | No | Yes | No | Phase 4 |
| 68 content domains | Yes | No | No | Post-1.0 |

### 3.3 Language and platform coverage

| Capability | Lightkey | Typeahead | Lekhok today | Target |
|---|---|---|---|---|
| 80+ languages | Yes | 16 | 20 packs; EN + BN proven | Phase 3: 20; Phase 8: 80+ |
| Code-switching | n/s | n/s | Partial; Auto ranking | Phase 3 |
| Romanized Bengali / Bijoy Classic Unicode | No | No | Partial; Avro, sign-first Bijoy Classic (`unibijoy`) and historical UniBijoy Old (`unibijoy_old`, AltGr) in the desktop/floating bar; TSF is sign-first only | Phase 3/5 |
| Windows system-wide | Yes | No | Partial; app-owned non-activating Lekhok Keyboard + UIA (legacy TSF not bundled/installed) | Phase 5 |
| macOS system-wide | No | Yes | No | Phase 6 |
| Linux system-wide | No | No | No | Phase 6 |
| Android IME | No | No | Yes; offline, native core | Phase 1/5 |
| iOS keyboard | No | No | No | Phase 7 |
| Chrome/Edge extension | Yes | No | No | Contingency only |
| Google Workspace / Microsoft 365 | Yes | Yes | Partial; Gmail/Word untested | Phase 5 |
| Bengali direct input | n/s | n/s | Partial; app-owned Lekhok Keyboard has English/Avro/UniBijoy/optional UniBijoy Old (AltGr) with separate per-layout live checks and real external-app exact save/read-back in Notepad, Chrome textarea/contenteditable and Notepad++ (password gate refused); no TSF/admin; Word/Gmail/32-bit/elevated/secure desktop and clean-profile installer unverified | Phase 5 |

### 3.4 Privacy, display, accessibility, and business

| Capability | Lightkey | Typeahead | Lekhok today | Target |
|---|---|---|---|---|
| Password/finance/crypto block | Partial | Yes | Partial | Phase 1 |
| No telemetry / no account | No telemetry; licence | No telemetry; no account | No telemetry; free, no account | Phase 0 |
| Zero network in keyboard/IME | Partial; licence checks | Claimed | Partial; IME no `INTERNET`; desktop BYOK opt-in | Phase 2/8 |
| Secret/card/link filtering | Partial | Yes | Partial | Phase 1 |
| App-font-matched ghost text | Yes | Yes | Partial; not pixel-matched | Phase 5 |
| Color-blind-safe themes | Yes | Yes | Partial; seven ghost palettes with light/dark values; full themes not audited | Phase 8 |
| Read-aloud | Yes | No | No | Phase 8 |
| Screen-reader / WCAG 2.2 AA | Yes; AT edition; automated contrast passes, manual AA audit open | Partial | No | Phase 8 |
| Dyslexia/ADHD optimisation | Yes | No | No | Phase 8 |
| Metrics/insights | Yes | Yes | Partial; core stats, no dashboard | Post-1.0 |
| Team dictionary/analytics | Yes | No | No | Post-1.0 |
| Silent enterprise deployment | Yes | No | No | Post-1.0 |
| Trial/licensing | Yes | Yes | No; free v1 | Post-1.0 decision |
| Auto-update | Yes | Yes | Partial; manual installer | Phase 5/8 |
| Local model choice / GGUF | No | Yes | Partial; `.lekhokmodel` + llama.cpp on Windows x64 and Android; ghost selects the local pack as the saved AI source when a pack is used/installed, with active-pack/Use-for-AI controls and a weights+headroom pre-load RAM guard; signatures/quality/resources and mid-stream memory-pressure pause open | Phase 2; custom GGUF post-1.0 |
| Model sleep/memory management | No | Yes | Partial; idle unload and weights+headroom pre-load guard exist; mid-stream memory-pressure pause, UI, peak RSS, and battery unmeasured | Phase 2 |

### 3.5 Where Lekhok stands

**Differentiated today**

- EN–BN bilingual core plus the app-owned non-activating **Lekhok Keyboard** (English, Avro, UniBijoy, optional UniBijoy Old) with shared Rust layout engine, explicit privacy gates and no admin/TSF dependency; live explicit typing checks pass in Notepad and Chrome plus WinForms read-only/password/blocked-app hosts, with clean-profile installer and broader host matrix still open.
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

- Full-sentence and next-sentence quality; held-out top-1 is 0.0% on a fresh profile (7.5% before the 2026-11-25 seed removal).
- Local-model quality, publisher signatures, UI, RSS/battery, and ARM64 proof despite working Windows x64/Android inference.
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

**Status: Partial — code-measurable lab and editor paint trace complete; licensed corpora and native/external paint/battery traces blocked.**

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

**Status: Complete (code and device parity); the full 175 + 50 corpus passes on LDPlayer 9 (Android 9) and on all five emulator classes (2026-12-04).**

Already present:

- `core-ffi/` UniFFI surface used by Android; one Rust prediction implementation.
- Native Rust core in the Android IME; the duplicate Kotlin predictor is deleted
  and a native load failure disables suggestions while typing continues.
- FFI tests and a mobile core build with the AI/network layer excluded.
- Crash-safe fallback when the native library cannot load; a panic is contained
  at the prediction boundary and the next call recovers.
- Profile schema v4 with portable JSON, removal tombstones for repaired/deleted phrases and corrections, atomic writes, migration/rejection tests.
- A 10,000-request differential in CI and a 100,000-request long-run in the
  nightly workflow (`nightly.yml`).
- Android instrumented tests on five device classes: API 26, 30, 34, low-RAM,
  and tablet (3/3 each); a 23-case desktop-generated golden corpus passes on
  API 30 (4/4 including the existing core tests).
- `FullCorpusInstrumentedTest` passes the full 175 prediction + 50 grammar
  corpus on all five classes (2026-12-04: API 26 / Android 8.0.0, API 30 /
  Android 11, API 34 phone, API 34 tablet 2560×1600, API 34 low-RAM at 990 MB
  `MemTotal`). The run required rebuilding the checked-in Android `.so` files
  and regenerating the UniFFI Kotlin bindings, both of which had drifted from
  the post-seed-removal core (see `gaps.md` Appendix G.3).
- LDPlayer 9 (`SM-G977N`, Android 9, x86_64) passes the full 175 prediction +
  50 grammar corpus through the same instrumentation (5/5, 0.447 s).
- Transliteration and the Bijoy Classic Unicode layout live in `core`; TSF uses both, and Android consumes the shared core.
- A full 137/38/50 snapshot (`bench/conformance/full.json`, 175 prediction +
  50 grammar cases) is generated through UniFFI and mirrored in the Android
  instrumented assets; `FullCorpusInstrumentedTest` compiles.

Residual measurement (closed 2026-12-04):

- `FullCorpusInstrumentedTest` now runs on all five classes, not only LDPlayer 9
  (Android 9, 5/5, 0.447 s). Supporting evidence is the same core, the 10k/100k
  FFI differential, the five-class smoke suite, the 23-case golden snapshot,
  and the full snapshot asset. The hosted nightly 100k run passed on 2026-11-22
  (run 44977074666). What this does **not** prove: any real-app Android UI
  workflow (WhatsApp/Chrome end-to-end) or on-device latency/memory, which stay
  in the Phase 2 and Phase 5 gates.

**Exit gate:** one implementation, Android accuracy equals desktop, zero
conformance drift. The Kotlin engine is deleted; the FFI/conformance evidence
above is the drift gate.

**Competitor read:** this is how Lekhok can match Typeahead’s Mac-native coherence and Lightkey’s Windows coverage without maintaining two engines.

### Phase 2 — Neural tier that beats n-grams (verdict weeks 9–18)

**Status: Partial (runtime) — model lifecycle and a shadow-only linear tier exist; Windows x64 and Android `.lekhokmodel`/llama.cpp runtimes pass real inference smoke. No trained prediction lift, publisher signature, quality corpus, UI/resource proof, or ARM64 device result.**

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
- Windows local-model parity: verified `.lekhokmodel` import/store/select/remove, a bundled llama.cpp `v1.0.0` (`b1b770d`) x64 runtime, and real English/Bengali inference smoke passed in 184.68 s. The Vulkan runtime is bundled from the same commit and measured on an Intel UHD 630 (warm first token 88 ms, 11.6 tok/s vs CPU 62 ms, 16.0 tok/s). Peak RSS is measured: Qwen3 0.6B Q8_0 uses 1,125 MB CPU / 1,679 MB Vulkan loaded and retains 8 MB / 243 MB after unload. The cached GGUF is hashed once per session and reused instead of being re-extracted on every call. Execution is proven; the 250 MB Tier 1 ceiling, battery and product quality are not.
- OpenCode BYOK: one provider with separate Zen/Go URLs/models, a shared key, schema-2 migration, official endpoints, `x-opencode-session`, and User-Agent. Public catalog discovery passed (Zen 108, Go 37 models); no user key was supplied, so live authenticated inference remains unverified.

Still missing:

- Apple backends and Windows ARM64; the Windows x64 llama.cpp path is implemented.
- Peak-RSS is measured but the 250 MB Tier 1 ceiling is not met by the 0.6B candidate; battery, an ARM64 device run, publisher signature verification, and a Bengali/English quality corpus remain open. Android resource/arm64/signature gates also remain open.
- A trained Tier 1 reranker/generator that actually beats the n-gram floor, token healing, and Tier 2.
- A production model update path and hardware-gated model manager UI.
- Publisher signature verification (ECDSA P-256) and a signed production model artifact. Real smoke models exist, but they are not publisher-signed release assets.
- An accuracy jump: the held-out top-1 is 0.0% on a fresh profile after the 2026-11-25 seed removal (7.5% before it), and the linear tier does not change it.
- A discrete-GPU measurement; the only recorded Vulkan result is an Intel UHD 630, which is slower than the CPU.
- Live authenticated OpenCode inference with a user-supplied key; catalog discovery alone does not verify the request path.

Build:

- Remaining runtimes: Windows ARM64 and Apple ORT/Core ML; Android ORT/NNAPI evaluation alongside the existing llama.cpp JNI path.
- Tier 1: a 0.3–1B quantized model used as reranker and phrase generator on top of Tier 0.
- Speculative start on debounce, token healing, and a discrete-GPU measurement.
- Tier 2: 1.7–4B optional model on 16 GB+ desktops.
- Model manager: hardware gating, checksummed download, idle unload, automatic fallback to Tier 0.
- Optional BYOK AI remains a separate explicit action, never the keystroke path.

**Gates:**

- Shadow mode: new model runs beside the old one with no UI change.
- Ablation: Tier 0 vs Tier 0+Tier 1 vs Tier 0+Tier 2 on the same corpus.
- Desktop p95 ≤ 40 ms warm; Android p95 ≤ 80 ms; cold start ≤ 300 ms.
- Memory: desktop ≤ 250 MB with Tier 1; Android IME ≤ 120 MB.
- Battery: ≤ 5% per 10k keystrokes over baseline; no wake locks.
- Quality: keystroke savings ≥ 35% EN / ≥ 25% BN; top-1 +10 points over the Phase 1 figure, measured against the pre-removal 7.5% held-out reference until a post-removal Phase 1 baseline is re-recorded on a warm learner profile; no latency regression.
- Automatic rollback if any gate fails.

**Exit gate:** a measurable accuracy jump with hard latency/memory ceilings. The held-out top-1 is the number that must move, and it must be measured against a stated baseline: the 7.5% pre-removal reference, or a post-removal Phase 1 baseline re-recorded on a warm learner profile — whichever the Phase 2 run names. **Not met:** real inference smoke does not establish accuracy lift or the resource/signature gates.

**Competitor read:** this is where Typeahead’s local-LLM full-sentence quality and Lightkey’s neural prediction are matched. Tier 0 must still work with zero model, zero network, and zero permissions.

### Phase 3 — Multilingual and code-switching (verdict weeks 14–24)

**Status: Partial — 20 packs, a sentence-level LID floor, and focused Bijoy Classic Unicode TSF composition exist; data, ranking, and broad direct-input host coverage are not production-grade.**

Already present:

- `core/src/langpack.rs`: 20 language packs (EN, BN, ES, FR, DE, PT, HI, UR, AR, RU, TR, ID, MS, FA, TA, TE, EL, HE, UK, VI), script detection, ambiguous-token handling, sentence-level evidence, and per-script code-switch segmentation.
- `bench/corpora/languages.jsonl`: 60 synthetic cases, three per pack.
- `bench --bin langpacks`: per-pack accuracy/coverage dashboard and a 98% accuracy / 50% coverage gate. Recorded run: **100% accuracy, 100% coverage, 60 cases** (synthetic).
- `Predictor::next_bilingual` now weights the non-caret script by its share of the recent context instead of a fixed 0.72.
- Sign-first Bijoy Classic Unicode now backs persisted `unibijoy` in TSF without changing its GUID; the desktop/floating bar also offers historical UniBijoy Old with AltGr. Focused Notepad codepoints (কি, কো, আ, ক্ত), pre-base vowels, `g` conversion, conjuncts/reph/phalas, exact Backspace, and no AltGr pass; Avro and English passthrough pass.

Still missing:

- Licensed or consented per-language corpora; the current slices are hand-authored.
- Neural LID and per-language dictionaries/morphology.
- Code-switch-aware ranking beyond the context-share weight.
- Spelling precision/recall and CER gates on held-out text.
- Published per-language scores that are not synthetic.
- Broad Windows direct-input coverage: Word, Gmail, 32-bit hosts, elevated windows, and the secure desktop.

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

**Status: Partial — the app-owned non-activating Lekhok Keyboard now provides direct English, Avro, UniBijoy and optional UniBijoy Old typing into other apps without TSF/register/language-list/UAC/admin, follows the app-wide layout, and adds a temporary explicit-window `WH_KEYBOARD_LL` physical-key hook (policy B.2) with live checks passing and privacy/read-only/blocked-app gates verified; the TSF payload, hooks and staging are removed from the installer/build and CI/release assert absence. A clean-profile installer proof, publisher signature, broad host matrix and all three Verified workflows remain open.**

Already present:

- App-owned non-activating **Lekhok Keyboard** (`desktop/web/keyboard.html`, `desktop/src/keyboard.ts`) with **English**, **Avro**, **UniBijoy** and optional **UniBijoy Old** (AltGr) layouts, local compose preview, Shift/AltGr/Space/Enter/Tab/Backspace, shared Rust commands (`desktop_transliterate`, `desktop_bengali_render`, `desktop_bengali_layout`) wrapping `translit.rs`/`layout.rs`/`layout::old`, explicit `SendInput`, no text logging/learning, preview cleared on hide, six theme tokens and focus-visible controls. Layout follows app settings/bar events (no stale localStorage); layout buttons persist via `desktop_set_bar_language`; bar uses `WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW`. Physical keyboard input while the explicit keyboard window is visible uses `keyboard_input.rs` temporary `WH_KEYBOARD_LL` hook (policy B.2): injected events ignored, shared-core composition, Right Alt AltGr, Backspace buffer editing, commit worker + `keyboard_target_allowed`, removed on close/hide/quit. Live checks pass in Notepad, Chrome, WinForms normal/read-only/password hosts and a policy-blocked app-name host; per-app disabled gate tested and settings restored with matching SHA-256; real mouse clicks keep focus in the target app.
- Legacy Windows TSF tooling remains in `windows-ime/` for developer reference only; `tauri.conf.json`, NSIS scripts and CI/release exclude all TSF payload/hooks/staging. `scripts/verify-tsf-bundle.ps1` now asserts absence; `windows-ime/scripts/remove-user-profiles.ps1` removes old per-user input tips and HKCU TSF flags without elevation, with optional HKLM residue left to manual admin cleanup. Historical focused Notepad checks and legacy TSF test coverage remain recorded below as history, not as the current product input path.
- Earlier supplemental WPS Office 64-bit and Chrome contenteditable checks converted `jd` → কি. Gmail and Microsoft Word remain unverified.
- UIA assist path with caret reading, suffix preservation, app identity, per-app switches, and a floating bar.
- Native non-activating caret-adjacent AI icon: 22 unit tests (including the 8 px drag threshold) and the native window contract pass; live Notepad visibility, focus, and click pass. The full app matrix and sensitive-field UI check remain open.
- Caret action popup (2026-12-15): one custom picker with Neutral/Friendly/Professional/Concise/Extend/Rephrase/Summarize/Expand/Reply/New; Run previews in the popup, Apply re-validates app/field/line/suffix/selection and commits the exact preview (stale refused, hook suspended), Copy copies it; selections open the same panel and drive selection actions; local offers stay local-first and AI never replaces a visible fix chip. Unit-tested; live selection/Apply/Copy/Summarize/Expand UI checks pending.
- Setup Helper (2026-12-31): fresh installs open a guided wizard on first launch (existing profiles migrate as completed so no surprise popup). Schema-4 fields `setupHelperCompleted`/`showSetupOnStartup` are machine-local and excluded from backups; startup shows the main window when the helper is due even with Start hidden. Choose Basic (reuses all nine non-AI panels: Appearance, Ghost appearance, Writing language/Bengali keyboard, Offline Dictionary, Keyboard shortcuts, Startup & window, Google Translate, Network & Proxy, Apps accession permission, with a sticky section jump bar; app permission, shortcut save/reset and dictionary pack actions apply immediately while other fields save on Finish) or Advanced (Basic + AI setup: Local AI Model download/import or Cloud AI Model and BYOK key in Windows Credential Manager + All settings full existing sidebar/panels). Back/Next/Skip/Finish navigation with busy guards during model download/import; Show on start up checkbox; Settings → Getting started → Setup helper (first sidebar entry, above General) reopens; Skip/X/Esc persists helper flags only; no auto network/download/model call on open; API keys stay in Credential Manager.
- Light palette redesign (2027-01-01): kept Dark as the only black-based theme; redesigned Light (daylight paper/crisp blue), Colorful (light lavender/violet-pink-mint), Midnight (blue moonlight `#e8f0ff`/blue-tinted cards/royal-sky, visibly distinct from neutral Light; key stays `midnight`), Emerald (light mint/forest-teal) and retained warm-light Sunrise with `color-scheme: light`, complete token parity and updated descriptions/swatches. Synced popup theme blocks in `caret-menu.html`/`meaning-popup.html`, limited `DARK_GHOST_THEMES` to `dark`, extended startup theme cache to all six themes, and added `theme-coverage.test.mjs` light-palette/luminance/swatch/ghost-cache/popup-sync tests; contrast audit PASS. Live CDP checks on branch debug exe 30,049,792 bytes at 2027-01-01 00:10:38 across all six themes and both popup pages: 0 failures; original theme `midnight` restored. CSS/HTML/TS-only; no backend/schema/Android changes; no compatibility row Verified; no version bump/tag/release.
- Theme-consistent controls (2026-12-31): repaired Learned Data repair buttons (`ghost primary` + shared ghost/primary geometry), added shared `input[type="search"]`/`textarea` theme rules, hidden native search cancel and wired themed clear buttons for Learned Data/shortcut search, scoped `.bar-select` fixed colors to the floating bar with bar input tokens so Settings selects follow all six themes, and replaced undefined shortcut-workspace tokens (`--border`→`--line`, `--ink`→`--text`, `--warn`→`--amber`, `--surface-strong`→`--surface`). `theme-coverage.test.mjs` guards var fallbacks, six-theme token parity, control selectors, button classes/base, bar scoping and clear-button wiring; contrast audit PASS; live CDP computed-style check across dark/light/colorful/midnight/emerald/sunrise passed with 0 failures. CSS/HTML/TS-only; no backend/FFI/Android change; no compatibility row Verified; no version bump/tag/release.
- Learned Data clean & correct (2026-12-31): `core/src/repair.rs` + `Engine::preview_learned_repair_with`/`apply_learned_repair` classify garbage words/phrases/corrections (secrets, links, numbers, opaque tokens, invalid dictionary words, short/suffix fragments, dangling/duplicate phrases, bad corrections, stale recency), fix local grammar/spelling (`grammar.rs`, `work proper → work properly`, dictionary-frequency truncations such as `hich → which`, `pply → apply`, `raft → draft`, `heir → their`), tombstone removed/repaired entries, invalidate queued learning jobs and save atomically. Desktop `Settings -> Learned Data` adds **Clean & correct learned data** with inline preview (no writes), Apply/Cancel, automatic backup and Restore last backup; `learned_data_repair_preview` uses the installed dictionary validator/oracle and `_apply` consumes the stored preview. Profile schema 4 adds `removed_phrases`/`removed_corrections` merged with forgotten-wins semantics; pause now stops learning/queued jobs; forgotten words stay out of correction memory; AI spelling sends only unresolved tokens; accepted editor AI continuations stay out of learning; shared privacy guard gates FFI observe. Remaining gaps: optional AI grammar pass, cross-device Clear-all propagation and Android profile encryption/management UI not yet implemented; no compatibility row Verified; no version bump/tag/release.
- `desktop/src-tauri/src/site_rules.rs`: per-site rules under universal writable scope allow ordinary browser/Gmail writing fields (including compose, To/Cc/Bcc, Subject and Search) while policy-sensitive field kinds (password/PIN/OTP/card/finance/secret labels) and blocked apps stay stopped before a field is read. Unit-tested; live UIA verification pending.
- Restrictive CSP in `tauri.conf.json` (replacing `null`); runtime verification pending.
- Solid palette and no gradients.
- `record_paint` / `paint_metrics` Tauri commands plus a webview caller that samples 1 in 8 keystroke-driven paints after `requestAnimationFrame`; a real editor trace is checked in (p95 33.7 ms), while external UIA/native traces are still missing.
- TSF removal from packaging (2027-01-01): `desktop/src-tauri/tauri.conf.json` has no `tsf-payload/*` resource glob, no `stage-windows-ime.ps1` build step and no NSIS `installerHooks`; `desktop/src-tauri/windows/ime-hooks.nsh` and the staged payload placeholder were deleted. `scripts/verify-tsf-bundle.ps1` fails if any TSF payload/hook/`regsvr32` remains; CI/release step names reflect the absence check; `scripts/stage-windows-ime.ps1` is manual legacy-only into `windows-ime/target/legacy-payload`. The legacy DLL still builds for developer tests (23 passed), but it is not product input.
- Legacy TSF English suggestion profile history remains in `windows-ime/` for developer reference only; no current installer registration, promotion, or live product claim is made.

Build / verify next:

- Keep the app-owned non-activating **Lekhok Keyboard** as the direct external-input path and UIA + `SendInput` as the prediction fallback; extend live keyboard proof to Word/Gmail, 32-bit hosts, elevated windows, and the secure desktop.
- Pixel-matched ghost text in the target app’s font, with mid-line acceptance.
- Clean-profile admin-free installer install/uninstall/rollback proof (no TSF payload/hooks/registration, no UAC), plus optional legacy cleanup script dry-run evidence on a profile that still has old tips.
- Live-verify remaining host matrix and confirm all six themes/contrast for the keyboard window beyond the current CDP style checks.
- Complete the caret AI icon app matrix and sensitive-field UI check.
- Per-site rules beyond Gmail; tray, autostart, pause, and floating-bar parity.
- Signed installer, install/uninstall/rollback tests.

**Windows trust invariants (implemented items must stay green):**

- Untested apps must be off by default when Write anywhere is enabled.
- Disabling an app must dismiss a pending offer; accept must re-check app/disabled/privacy state.
- AI must be explicitly opt-in, not force-enabled with Write anywhere.
- The Avro/Bijoy paths must pass the same privacy and per-app gates as normal prediction.
- Policy-sensitive fields (password/PIN/passcode/passphrase, OTP/verification, card/CVV/CVC, bank/finance/account/payment, API/secret keys) must be blocked everywhere, including Gmail; ordinary Gmail/browser writing fields use only the shared writable path; Chrome must not be labelled “Launch workflow” for every field.
- A caret-unknown fallback must be a deliberate bubble or no preview, never a misplaced overlay.
- The internal password simulator must not learn on Enter.
- `Offer` must carry app identity; trailing-whitespace-trimmed line comparison is not enough for stale detection.

**Gates:**

- Automation harness for Notepad, Word, Chrome/Gmail, WhatsApp Desktop, Slack, VS Code, Notepad++.
- Ten manual checks per workflow; **at least three Verified workflows** to ship.
- Bengali matrix: Bijoy Classic Unicode codepoints/Backspace and Avro in 64-bit Word, Gmail/Chrome, 32-bit hosts, elevated windows, and the secure desktop.
- Caret AI icon: full app matrix plus sensitive-field suppression/focus checks.
- Stale-offer test: type between offer and Tab → offer dropped, never misapplied.
- Soak: 8 hours continuous typing; no leak, focus theft, or crash.
- Signature/install/uninstall/rollback tests.
- No default-on untested apps; no network on the keystroke path.

**Exit gate:** the compatibility matrix stops saying “Untested.” **Not met:** no workflow is Verified.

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
| **A4. Windows assistant** | TSF suggestions, UIA fallback, native caret AI icon, global shortcut, preview | Compatibility matrix for Word, Notepad, Chrome, Edge, WhatsApp Desktop |
| **A5. Model runtime** | Bundled inference runtime + verified model pack | Signature/hash verified; latency/memory gates |
| **A6. Personalization** | Contextual bandit reranking; per-app style; pause/private/clear | No regression; reset works |
| **A7. Privacy and release** | Network audit, permission audit, store disclosures, signing | Zero network in keyboard; privacy review passed |

**Original immediate slice (historical):** A0 + A1 + the Android entry points (A2). The initial caution against starting with model download or a mouse-following overlay is retained as history; the native caret overlay and model runtime have since been implemented.

**Current correction/UX slice (2026-12-16, branch `feat/windows-ai-errors-popup-inline`, commit `56e3073`, CI run 49811955023 success):** Windows editor and Write-anywhere now show corrections as inline square-bracket `[ old → new ]` chips (editor chips anchored above the affected span; external apps use bracket fix chips in the ghost overlay, never the caret popup). Correction order is learned correction memory → deterministic grammar → high-confidence typo table → AI unresolved spans; learned correction memory, recency and bounded pruning are persisted in the shared core. Local grammar/typo runs automatically after a short pause; AI grammar/typo runs only when AI is explicitly enabled, after a 1300 ms editor idle or longer external idle, only with no local pending fix, and never in sensitive fields or incognito. Ghost sentence punctuation (`.`, `?`, Bengali `।`) and trailing separator space now follow one deterministic preview/accept rule. The caret action popup removes the Proofread mode and separate Proofread toggle (eight actions), shows the 8,000-character limit and read-only state, supports stable keys (`Ctrl+Shift+Space`, `Alt+Down`/`F4`, arrows/Home/End/1–8, Enter Run/Apply, Esc list→popup, Ctrl+C Copy), and supports non-editable selection-only surfaces (Copy-only, Apply disabled). `Ctrl+Shift+G` / `Ctrl+Shift+T` run grammar/typo checks; external apps run local fixes and their AI pass waits for idle. AI errors now expose structured empty-response reasons and retry once with a larger budget. Still open: no live named-app UI checks (no Verified workflow), external chips are overlay-at-caret rather than per-word geometry, no licensed compact EN/BN lexicon is bundled, external shortcut grammar check is local-only, DPAPI profile encryption is pending, and `FullCorpusInstrumentedTest` was not rerun on a device/emulator. No release/PR merge yet; committed as `56e3073` and hosted CI run 49811955023 succeeded.
**Previous v0.1.15 slice (2026-12-16):** Windows Write-anywhere now paints local learned offers on the first observed line change, learns completed words at trailing-whitespace word boundaries (so chat Send clears still feed the local profile when learning is opted in), and uses shared-core two-character prefix buckets for bounded completion lookup while preserving ranking. The overlay shows `Local`/`AI`/`AI fix` source badges and a visible secondary AI lane (`AI drafting…`, streamed continuation, ready alternate) without changing the local primary or fix chips. A separate opt-in **Proofread with AI** pass aligns corrected text into exact single-token `old → new` AI fix chips (`OfferOrigin::AiFix`), rejects token-count/no-op/cross-script/value-field answers, and never learns model text. Settings → Ghost activity exposes metadata-only diagnostics and text-bearing trace messages were scrubbed. Notepad++ Scintilla reads before-caret and suffix text for span-safe mid-line fixes; Chromium contenteditables get a bounded raw-view fallback and WhatsApp Web's "Type a message" classifies as Chat. High-confidence typo/contraction coverage was expanded; no licensed broad lexicon is bundled. Remaining: live named-app checks in WhatsApp Web (Chrome/Edge), Notepad++ (end-line/mid-line), Notepad, Word, Excel, Chrome Gmail/Docs, Edge, WhatsApp Desktop, Slack, Teams, VS Code; all-eligible-app debugging; installed artifact/clean-profile checks; shared profile-at-rest protection; signing and three Verified workflows. Local gate PASS (core 172/2 ignored; predict_bench p50 0.1438 ms / p95 0.1891 ms; bench PASS p50 0.004 / p95 0.008 / p99 0.030 ms, typo/grammar 100%, LID 99.1%; desktop 112/5 ignored; FFI 12+2 with 1 ignored; IME 23 + release DLL; mobile 143; Android debug + JVM 29 rerun + instrumented Kotlin compile; npm build + 15 tests; fmt/sync/version `0.1.15-preview`/115 PASS). No workflow Verified.

**Previous v0.1.14 slice (2026-12-16):** the Windows Write-anywhere ghost is now local-first with an AI alternate: learned words, two-character word completions and phrase/next-word continuations from the local profile paint immediately and remain the primary offer; fix chips and local corrections are protected. When **Use AI for uncommon continuations** is enabled, AI runs in the background after the delay and adds a secondary cycle alternate (appended/updated in place) instead of replacing the local primary; streaming partials never repaint over local; when no local suggestion exists AI remains the fallback ghost. Duplicate/stale AI results are ignored and AI offers keep `OfferOrigin::Ai`. Short Write-anywhere lines probe learned completion after a two-character word prefix without calling AI. The caret popup remains a stable pinned preview-and-commit surface with a themed 368×436 card, one custom action picker (Neutral/Friendly/Professional/Concise/Extend/Rephrase/Proofread/Summarize/Expand), polished working/result presentation, explicit Apply/Copy, whole focused-field scope (up to 8,000 chars) when there is no selection or selection-only scope when a real selection exists, and stale-target refusal; Apply replaces the whole field or selection only after re-validating app/target/foreground and exact text. The native caret icon animates busy dots on a 90 ms timer, reference-counted across overlapping AI calls. Tab accept still lands the caret after accepted text in the editor and uses a UIA-verified End nudge once only when synthetic text sits after an unmoved caret in an external app. Settings → Updates retains **Update now**, **Auto-update: Off/On**, and the background Atom-feed notice. Remaining: real installed/named-app UI checks for learned-primary + AI-alternate cycling, two-character learned completion, busy-icon timing, popup stability, whole-field Apply, selection Apply/Copy, Tab-accept caret placement and end-to-end update/restart in Chrome, WhatsApp Desktop, OpenCode and native apps; Word/Excel untested; Scintilla keeps its end-of-line eligibility rule and >8,000-char fields require a shorter selection; named-app proof, TSF English UI, full sensitive-field matrix, authenticated BYOK, RSS/battery/ARM64/signatures/quality corpus, physical `Ctrl+Alt+B` and clean TSF reinstall remain open without claiming Verified workflows.

**Pending tasklist:** [docs/assistant-pending-tasks.md](docs/assistant-pending-tasks.md) — the actionable A1–A7 checklist for the main worktree.

**Current status (2026-11-24):**

- **A0:** draft complete in `docs/assistant-privacy.md`.
- **A1:** seed corpus in `bench/assistant/` (24 rows across six categories) and a schema validator test; not the full 800-row corpus, and the 10% human review is pending.
- **A2:** Android `AiAssistActivity` accepts `ACTION_PROCESS_TEXT` and `ACTION_SEND`, shows a preview, and supports Copy and process-text Replace. Model-pack import and the llama.cpp runtime now exist, but model actions still fail closed without a publisher-verified pack; 4 JVM parser tests pass and the debug APK builds.
- **A3:** optional Android floating button service, draggable overlay, foreground notification with Stop, and Settings entry point. Compile-only; no device test yet.
- **A4 — Partial:** the Windows AI actions panel, floating bar, global shortcuts, `Ctrl+Alt+A`, native non-activating caret AI icon with animated busy state, local-first learned ghost with visible secondary AI streaming alternate and opt-in AI proofreading span fixes, metadata-only diagnostics, stable themed whole-field/selection caret popup, and in-app updater (manual Update now, opt-in Auto-update, automatic available-update notice) exist. Caret tests 23/23 plus the native window contract pass (desktop suite 112/5), and live Notepad visibility/focus/click passed; live learned-primary/AI-streaming, Notepad++ mid-line, WhatsApp Web, popup stability, whole-field Apply, selection Apply/Copy and animated icon checks in Chrome, WhatsApp Desktop and OpenCode remain pending. TSF English profile/candidate code is present (IME suite 23), but its live UI, the full app matrix, and sensitive-field UI checks remain open. No workflow is Verified.
- **A5 — Partial (runtime):** Windows and Android support `.lekhokmodel` verification/import/store/select/remove. Windows bundles llama.cpp `v1.0.0` (`b1b770d`) x64 and real English/Bengali inference smoke passed in 184.68 s; Android's Qwen2.5-0.5B smoke also passes. Model-manager UI, RSS/battery, ARM64 device proof, publisher signatures, and the quality corpus remain open. OpenCode Zen/Go catalog discovery passes (108/37), but authenticated inference is unverified because no user key was supplied.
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
| **v0.3 — Neural tier** | Phase 2 | Held-out top-1 +10 points over the named baseline (7.5% pre-removal reference, or a re-recorded post-removal Phase 1 number); savings ≥ 35% EN / ≥ 25% BN; latency/memory/battery gates; automatic rollback |
| **v0.4 — Multilingual** | Phases 3–4 | 20 languages with published scores; LID ≥ 98%; grammar F0.5 and false-fix gates |
| **v1.0 — Five platforms** | Phases 6–8 plus Phase 9 proof | Signed/notarized/rollback; 80+ languages; WCAG 2.2 AA; crash-free ≥ 99.7%; public scorecard |

**Current release truth (2026-12-16):** `v0.1.16-preview` is published as a
pre-release at
https://github.com/rjruet/compilot-release/releases/tag/v0.1.16-preview
(release run **49816031946**; verify, Windows, Android and publish jobs passed)
from commit `8fbb7e3`. Every downloaded asset matched `SHA256SUMS.txt`:
installer **11,347,304 bytes** SHA-256
`9c5314b8e872feab081d0fa766da5cff91b8b1a162ff55eff38f47c84758d3b7`; portable
ZIP **5,303,256 bytes** SHA-256
`2de34269e06c9d77f4a7b144e3608ccf121d9cf70d663fde0328666bc6814281`; APK
**20,099,671 bytes** SHA-256
`6c5b6a72e8d2f0581b9dcd0bb4698a1aae53ad5890ee4c986e6432dd26cf7a6c`;
standalone EXE **15,362,048 bytes** SHA-256
`80b26ca11a5b159c59c586c1309905be73c1a44d029dd9e36697c5bcd03f4e6d`. The
standalone EXE `--build-info` reports `version=0.1.16-preview` /
`ghost_model=gpt-6-luna`, Authenticode `NotSigned`; signing notes are
`Unsigned preview` / `Debug key (preview only)`. The portable ZIP contains that
EXE. It ships inline square-bracket correction chips, local-first learned →
grammar/typo → AI correction hierarchy, automatic local and opt-in AI
grammar/typos, ghost punctuation/space preview=accept parity, structured AI
empty-response retry, stable eight-action caret popup keys with visible
8,000-char limit and read-only selection surfaces, correction memory/recency/
bounded pruning, debounced learning flush, adaptive UIA read timing and synced
Android native libraries. Local gate: core 179/2 ignored (+147 no-default) with
predict_bench p50 0.1449 ms / p95 0.1834 ms, bench PASS (175 samples; p50 0.002
/ p95 0.005 / p99 0.013 ms, typo/grammar 100%, LID 99.1%), desktop 114/5
ignored, caret 23/2 ignored, FFI 12/1 + 2 conformance, IME 23 + release DLL,
mobile core 147, Android debug + JVM 29 + core sync PASS, npm build + 20
tests, fmt/sync/version `0.1.16-preview`/116 PASS. Installed public UI,
clean-profile install and named-app live UI checks remain pending; no workflow
Verified.

**Previous release truth (v0.1.15-preview, 2026-12-16):** `v0.1.15-preview` is published at
https://github.com/rjruet/compilot-release/releases/tag/v0.1.15-preview (release
run **49774928768**; verify, Windows, Android and publish jobs passed). Every
downloaded asset matched `SHA256SUMS.txt`: installer **11,266,617 bytes** SHA-256
`a31951d116567e1a34b19f59e9d16771f62196cc70d49c63d63b9db19c86947c`; portable
ZIP **5,196,379 bytes** SHA-256
`56030ef5c5bbe2c21025575a884e451dc50ae588d208a702de9b464f984ac110`; APK
**19,804,759 bytes** SHA-256
`f68097000aa9cf960f49bdef9259e32348b867b16006a057650d9ab415b735ef`;
standalone EXE **15,049,216 bytes** SHA-256
`6756e4c2b4a11931c6bb33fdf64890e84abbcf1ba8247f495d823c84906af6eb`. The
standalone EXE `--build-info` reports `version=0.1.15-preview` /
`ghost_model=gpt-6-luna`, Authenticode `NotSigned`; signing notes are
`Unsigned preview` / `Debug key (preview only)`. The portable ZIP contains that
EXE. It ships local-first learned completion with prefix buckets and first-tick
paint, word-boundary learning, source-labelled visible secondary AI streaming
and opt-in AI proofreading with exact single-token fixes, metadata-only
diagnostics, Notepad++ mid-line Scintilla reading, WhatsApp Web raw-view
fallback/Chat classification and expanded typo/contraction coverage. Local gate:
core 172/2 ignored (predict_bench p50 0.1438 ms / p95 0.1891 ms), bench PASS
(175 samples; p50 0.004 / p95 0.008 / p99 0.030 ms, typo/grammar 100%, LID
99.1%), desktop 112/5 ignored, caret 23/2 ignored, FFI 12/1 + 2 conformance,
Windows IME 23 + release DLL, mobile core 143, Android debug + JVM 29 rerun +
instrumented Kotlin compile, npm build + 15 tests, fmt/sync/version
`0.1.15-preview`/115 PASS. Installed public UI and clean-profile checks remain
pending; no workflow Verified.

**Previously published release truth (v0.1.14-preview, 2026-12-16):**
`v0.1.14-preview` is published at
https://github.com/rjruet/compilot-release/releases/tag/v0.1.14-preview (run
49759233639; verify, Windows, Android and publish jobs passed; all assets
matched `SHA256SUMS.txt`; standalone EXE `80f30550…`, 15,002,112 bytes,
`NotSigned`, `--build-info` `0.1.14-preview`/`gpt-6-luna`; signing notes
`Unsigned preview` / `Debug key (preview only)`). It makes Windows
Write-anywhere local-first with an AI alternate: learned words/two-character
completions and phrase/next-word continuations paint immediately and stay
primary; fix chips remain protected; when **Use AI for uncommon continuations**
is enabled, AI runs after the delay and adds a secondary cycle alternate
(appended or updated in place) instead of replacing the local primary, while
no-local cases keep the streaming AI fallback. Duplicate/stale AI results are
ignored and AI offers retain `OfferOrigin::Ai` so model text is not learned.
Windows settings copy now explains the routing and actual delay modes. Local
gate: core **170/2 ignored** (predict_bench p50 0.1810 ms / p95 0.3603 ms),
bench harness **10 + 1** assistant corpus, bench **PASS** (175 samples, p50
0.004 ms / p95 0.009 ms / p99 0.025 ms; language-ID 100%/100%, ablation 0.0),
desktop **107/5 ignored**, caret **23/2**, FFI **12+2** (1 ignored), Windows IME
**23** + release DLL, mobile core **141**, Android debug **BUILD SUCCESSFUL**,
Android JVM **29 passed** (rerun), instrumented compile, web build + **11** npm
tests PASS, fmt/sync/version `0.1.14-preview`/114 PASS. No new installed/DevTools
live acceptance was run for `v0.1.14-preview`: learned-primary/AI-alternate
cycling, two-character learned completion, busy-icon timing, popup stability,
whole-field Apply, selection Apply/Copy, Tab-accept caret placement, themed
popup in a running app and end-to-end update/restart remain pending; Word and
Excel are untested; Scintilla keeps its end-of-line rule and fields over 8,000
chars require a shorter selection. The previously published `v0.1.13-preview`
(run 49739670651) assets matched `SHA256SUMS.txt`; the public
`v0.1.10-preview` installer's TSF hook hung, the installed IME DLL is
`BF9ABAEF…`, and a clean TSF reinstall/registration check remains pending.
Physical `Ctrl+Alt+B` is unverified. The five-device instrumented run,
clean-profile install and installed public UI check are pending. The v0.2 gate
remains unmet: no compatibility workflow is Verified; the installer is not
publisher-signed; clean-profile install/rollback and three Verified workflows
remain unproven.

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
| Tier 0 engine | `predict_bench` p95 | ≤ 10 ms in CI; product floor ≤ 50 ms; latest recorded 0.779 ms |
| Desktop native end-to-end | keystroke → ghost paint p95, warm | ≤ 40 ms |
| Editor/webview | `invoke("predict")` → render p95 | ≤ 100 ms |
| UIA fallback | keystroke → overlay p95 | ≤ 250 ms; fallback only |
| Mobile | keystroke → suggestion p95 | ≤ 80 ms |
| Bengali key → glyph | TSF/hook trace p95 | ≤ 50 ms; zero Latin leak |
| Cold start | app/IME start p95 | ≤ 300 ms |

The 80 ms UIA poll cannot meet a 40 ms end-to-end target. TSF/IME is therefore the primary Windows path in Phase 5, with UIA retained as the prediction fallback; native/external paint traces are still required.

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
cd ..
node scripts/check-android-core-sync.mjs
cd android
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
9. Bengali TSF: with Bijoy Classic Unicode, confirm কি, কো, আ, ক্ত at the caret, exact Backspace, no Latin leak, and no AltGr mapping; repeat the host matrix with Avro and English passthrough.
10. Themes: dark/light/colorful, confirm solid colours and AA contrast.

---

## 11. Immediate next actions

1. **Verify the admin-free Windows bundle on a clean profile:** build the current NSIS installer, run `scripts/verify-tsf-bundle.ps1` (must PASS with no TSF payload/hooks/`regsvr32`), install/uninstall without elevation, confirm no TSF/language-list changes, then run the optional non-elevated `windows-ime/scripts/remove-user-profiles.ps1 -DryRun` on a legacy profile; clean-profile proof is still missing.
2. **Verify the three assist workflows:** Notepad, Gmail/Chrome, and Word; record versions and all ten checks. Focused Notepad and caret-icon passes do not make W1 Verified.
3. **Complete the direct-input host matrix:** extend Lekhok Keyboard live proof to 64-bit Word, Gmail/Chrome, 32-bit hosts, elevated windows, and the secure desktop for English, Avro, UniBijoy and UniBijoy Old; keep the read-only/sensitive/disabled-app gates tested.
4. **Keep legacy TSF out of the product:** do not re-add staging, hooks, payload resources or registration to builds; keep the verifier's TSF-absence check green and the legacy scripts manual-only.
5. **Complete the caret AI icon matrix:** visibility/focus/click across the supported apps and explicit suppression in sensitive fields.
6. **Verify authenticated BYOK with a user-supplied key:** exercise both OpenCode Zen and Go request paths. Public catalog discovery (108/37 models) is not authenticated inference evidence.
7. ~~**Run the Android full-corpus test** (`FullCorpusInstrumentedTest`) on the remaining four device classes.~~ **Done 2026-12-04:** 1/1 passed on API 26, API 30, API 34 phone, API 34 tablet, and API 34 low-RAM (990 MB), after rebuilding the stale `.so` files and bindings; LDPlayer Android 9 already passed 5/5.
8. **Close Phase 2 runtime gates:** battery, a smaller Tier 1 memory result, ARM64 device proof, publisher signatures, and an EN/BN quality corpus; peak RSS is measured but the 0.6B candidate exceeds the 250 MB Tier 1 ceiling. Then train/evaluate a Tier 1 model that beats the named baseline — the 7.5% pre-removal held-out top-1, or a post-removal Phase 1 baseline re-recorded on a warm learner profile, since a fresh profile now measures 0.0%. The linear asset stays shadow-only.
9. **Replace synthetic data:** obtain licensed/consented EN/BN and 20-pack slices; keep the held-out split frozen.
10. **Harden the release surface:** Authenticode + Android keystore secrets, `RELEASE_REPO_TOKEN`, auto-update, and rollback exercise.
11. ~~**Run assurance gates:** `cargo-deny`, reviewed SBOM, WCAG/accessibility audit, and reproducible-build comparison.~~ **Done 2026-12-04 (automated parts):** `cargo deny check` PASS on five manifests after remediating three advisories (`url`, `cookie`, `zip`); SBOM review PASS (781 components, 0 unlicensed); automated contrast audit PASS (87 pairs); two release builds of `lekhok_ime.dll` byte-identical. Still open: the manual WCAG 2.2 AA audit with screen-reader scripts, and an asset-level reproducibility check against a published release.
12. **Finish the desktop model runtime (new P0):** the curated Qwen catalog, verified download, streaming, cancellation, 4K context, KV prefix reuse, opt-in visible-window context, bundled/measured Vulkan runtime, one-time cache verification, installer payload, caret-menu clipboard fallback and Enter/Esc are implemented. Remaining: named-app proof and a discrete-GPU result. Authenticode signing stays blocked on the certificate. No named-app UI check has passed.

---

## 11.1 Test prerequisites and gate schedule

This section records what must be available before each gate and when a full-proof
pass is required. A checklist item is not a per-commit requirement; it becomes
mandatory at its gate.

### What must be available now (Gate 1)

| Need | Why | Blocking? |
|---|---|---|
| Clean Windows VM with a snapshot, or a clean user profile | Verify the admin-free installer leaves no TSF payload/hooks/registration or language-list edits | Yes |
| Admin/UAC access in that environment | Not required for the current installer or cleanup script; only optional removal of legacy HKLM residue needs elevation | No |
| Chrome + a Gmail account | Gmail compose-body workflow | Yes for the Gmail row |
| Desktop Microsoft Word | Word workflow; Word Online is not equivalent for UIA | Yes for the Word row |
| Notepad | Built into Windows | No |
| Sign out/in or reboot | Verify the admin-free app keyboard/tray state survives and Windows language lists stay untouched | Yes for persistence |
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
| Signed Tier 1 asset + quality corpus | Before Phase 2 accuracy claims; the x64 runtime already exists |
| Mac, Linux, iPhone + SDKs | Phases 6–7 testing |
| External A/B participants/documents | Phase 9 claims |
| NVDA/screen reader + contrast tooling | Phase 8 accessibility audit |

### Gate schedule

| Gate | Required before | Full-proof scope |
|---|---|---|
| **1 — Current batch** | Any commit of the Windows input/packaging changes | Admin-free NSIS install/uninstall with no TSF payload/hooks/registration/UAC/system layout or language-list edits; Lekhok Keyboard live checks (English/Avro/UniBijoy/UniBijoy Old, preview/Backspace/Space/Enter/Tab, non-activating SendInput, Notepad/Chrome/test hosts, read-only/password/blocked-app/disabled-app gates, no logging/learning); Notepad/Gmail/Word ten checks; password, disabled-app, stale-offer, suffix, `Esc`, `Ctrl+Z`, themes; core/mobile/desktop/IME/caret/FFI/npm/bench counts; evidence recorded |
| **2 — Next preview** | Publishing a preview | Clean install/uninstall, Android 175+50 corpus on API 26/30/34 phone, 34 tablet, 34 low-RAM; SHA-256; launch; rollback to v0.1.1; no-network check; unsigned/debug labels; hosted CI green |
| **3 — Stable** | Any stable release | Three workflows **Verified**; Authenticode + Android keystore exercised; `RELEASE_REPO_TOKEN`; privacy/support/changelog current; rollback; no open P0; crash-free/ANR and accessibility baseline |
| **4 — Phase exit** | Closing each phase | Phase 0 licensed corpora + real paint/battery; Phase 1 device parity; Phase 2 real model + ablation + latency/memory/battery + rollback + publisher signatures; Phase 3 licensed language data + LID/spelling gates; Phase 4 GEC + false-fix budget + A/B; Phase 5 Verified workflows + pixel ghost + live TSF English + signed installer; Phase 6 macOS/Linux builds and platform tests; Phase 7 iOS matrix + no-network proof; Phase 8 `cargo-deny` + SBOM + WCAG 2.2 AA + 80+ languages + reproducible builds; Phase 9 external blind A/B + reproducible scorecard |
| **5 — Continuous** | Ongoing | Quarterly competitor scorecard; release-candidate corpus rerun; signing and rollback re-check before every stable tag |

### Clean-profile truth

The current installer writes no machine-wide TSF registration and no per-user
input tips. A clean install still requires a VM snapshot or clean Windows user
profile with no legacy Lekhok TSF residue; the development machine has legacy
TSF history, so its current-user cleanup and a fresh-profile installer proof
remain required before claiming clean-profile verification.

### Hosted-CI truth

`scripts/verify-tsf-bundle.ps1` runs in the `desktop-installer` job, which is
currently gated to `main` pushes, and in the manual/tagged release workflow. It
does not run on a normal feature-branch PR unless that workflow condition is
widened.

### Recommended Gate 1 sequence

1. Create and snapshot a clean Windows VM or clean profile.
2. Install the current unsigned admin-free NSIS preview without elevation.
3. Verify no TSF payload/IME directory/HKLM or HKCU TSF keys were added and the Windows language list is unchanged (no UAC prompt).
4. Run the ten assist checks in Notepad, Gmail/Chrome, and Word, plus Lekhok Keyboard English/Avro/UniBijoy/UniBijoy Old live checks, read-only/password/blocked-app/disabled-app gates and optional `remove-user-profiles.ps1 -DryRun` on a legacy profile.
5. Uninstall; verify no TSF payload/hooks/files remain and app data cleanup is as expected.
6. Restore the snapshot.
7. Record evidence, then commit/push and let CI run.

Until step 6 is complete, the admin-free bundle is **code-complete and verifier-checked but not clean-profile compatibility-verified**.

---

## 12. Post-1.0 backlog

These are competitor gaps, but they are not in the verdict’s 12-month critical path:

- 30-day trial, licensing, accounts, paid tiers.
- Team dictionary, team analytics, silent enterprise deployment, SSO.
- 68 content domains and domain-tuned models.
- Vocabulary import and full learning-management UI.
- Android profile backup/restore and broader cross-platform sync (desktop encrypted `.lekbackup` export/import and opt-in encrypted Google Drive backup/sync landed in the 2026-12-18 Phase 2 slice).
- Metrics/insights dashboard.
- Publisher-signed custom model marketplace and advanced model sleep/memory controls for user models; the x64 runtime and idle unload already exist.
- Browser extension, if UIA/TSF cannot cover Chrome/Gmail reliably.
- Sound assistance and advanced AT edition features.
- 16-language UI localization (beyond the 20-language prediction packs).

---

## 13. Status log

| Date | Item | Status |
|---|---|---|
| 2026-12-23 | v0.1.35-preview published | PR #133 merged as `3224085`; tag `v0.1.35-preview` pushed; release workflow run **51233079150** succeeded and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.35-preview (2026-12-23T03:07:17Z). Every downloaded asset matched `SHA256SUMS.txt`: installer 11,966,523 bytes, portable ZIP 6,353,596 bytes (contains exe 18,488,832 bytes), APK 20,134,833 bytes (3 ABI core libs + `assets/local-models.json`), standalone EXE 18,488,832 bytes (`--build-info` 0.1.35-preview/gpt-6-luna/builtin/embedded), signing notes Unsigned preview / Debug key (preview only), Authenticode NotSigned. Preview only; no workflow Verified; named-app local-offer/flicker/DPI matrix, installed clean-profile, multi-device Android, remote LAN/default reasoning timeout/signing pending |
| 2026-12-23 | v0.1.35-preview local optimistic pipeline, typo/grammar speedups, anti-flicker + release prep | `assist.rs`: persistent latest-wins `lekhok-ghost-local` worker with seq/generation checks + post-hook freshness re-check, 400 ms snapshot cache, optimistic first-change enqueue (no local ghost-paint idle), AI quiet-gated/blocked while local pending, quiet same-field stale clear removes hook/offer but keeps mapped overlay pixels until replacement/empty, `present_assist_payload` skips identical show payloads/unchanged window rects, diagnostics local worker/cache/build + emit/place skips, debug startup/local timing traces; hook stays `try_send`-only/visible-only. `assist.html`: no `ghost-in` fade/opacity reset, cached payload/chips, style/badge/chip diffing. Typo/grammar: `DictionaryLexicon` pre-decoded ranked `TypoCandidate`, bounded `typo_memo`, `last_typo_fix` nearest/last word; `DictionaryState::last_typo_fix`, duplicate pack data dropped; `Engine::finish_word_fix` same gate/language/prefix rules without full second predict; `inline_corrections` async; `INLINE_LOCAL_IDLE_MS` 300→80; `main.js` regenerated. Gate: core 216/2 ignored + predict_bench 640/210/0 (latest solo p50 0.2998/p95 0.3729/mean 0.2533 ms; earlier 0.1496/0.3336/0.1618); mobile 163; desktop Rust 223/5 ignored; npm build + 113 tests; bench 10+1 + `--check` PASS p50 0.002/p95 0.004/p99 0.010 ms (175), LID 60 100%/100%, ablation +0.0; FFI 12/1+2; Windows IME 23 + release DLL; caret 23/2 ignored; Android 3-ABI core rebuilt/synced 0.1.35-preview + fresh 33 JVM + assembleDebug/AndroidTest BUILD SUCCESSFUL (JDK21, APK 19,990,239 bytes, SHA-256 `3076930f…0da`) + privacy PASS; contrast 174/0/12; fmt PASS; verify-version PASS (0.1.35-preview/135); debug exe 29,181,952 bytes. Debug trace: startup profile 57 ms / dictionary 3987 ms / setup 4448 ms (unoptimized); local worker empty build ~0.40-0.90 ms / total ~0.42-0.96 ms. Named-app local-offer/flicker/accept/DPI matrix, installed clean-profile, multi-device Android instrumented, remote LAN, reasoning-timeout and signing pending; dictionary startup load synchronous; no workflow Verified; preview only |
| 2026-12-22 | v0.1.34-preview published | PR #131 merged as `4896ae4`; tag `v0.1.34-preview` pushed; release run **50958896833** succeeded (verify, Android APK/AAB, Windows installer, publish) and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.34-preview (2026-12-22T03:06:38Z). Downloaded assets matched `SHA256SUMS.txt`: installer 11,967,842 bytes, portable ZIP 6,346,048 bytes, APK 20,151,217 bytes (3 ABI core libs + `assets/local-models.json`), standalone EXE 18,506,752 bytes (`--build-info` 0.1.34-preview/gpt-6-luna/builtin/embedded), signing notes Unsigned preview / Debug key (preview only), Authenticode NotSigned. Preview only; no workflow Verified; live matrix/installed/remote/default reasoning timeout/signing pending |
| 2026-12-22 | v0.1.34-preview ghost parity, host typography/DPI and local AI fix | `assist.html`: single faint regular-weight inline ghost, no inline source pill/alt/key/secondary, all 7 palette tints shared live with playground, Bold ghost hidden, top-caret LOCAL/AI badge, playground bracket fix chips; assist window `.shadow(false)`; UIA font size points?CSS px (Chrome 12pt?16px live probe), Scintilla style size/italic/underline + `SCI_TEXTHEIGHT` (Notepad++ style 0 10pt?13.33 CSS, 18px line), `layout_ghost_box` anchors `caret.top` + host `line_height_px`/CSS `font_px` across DPI; Qwen3 `/no_think` at end of user turn (AI `ok=true`); Ctrl+Space cycles/cache-bypassed forced AI variant/queues/holds `AiWorkerDone` slot/waits bounded behind busy/appends beside fixes/focus retry; privacy guards intact. Gate: core 215/2 ignored + predict_bench 640/210/0 p50 0.1558/p95 0.3250/mean 0.1611 ms; mobile 162; desktop 222/5 ignored; npm build +112 tests; bench + `--check` PASS p50 0.005/p95 0.030/p99 0.089 ms (175), LID 60 cases 100%/100%, ablation +0.0; FFI 12/1+2; IME 23 + release DLL; caret 23/2 ignored; Android core 3 ABI synced 0.1.34-preview + 33 JVM + assembleDebug/AndroidTest BUILD SUCCESSFUL (JDK21, APK 18,906,041) + privacy PASS; contrast 174/0/12; fmt PASS; verify-version PASS (0.1.34-preview/134); debug exe 29,080,576 bytes. Live: user confirmed debug build working good; Chrome/Notepad++ metadata probes and AI ok=true confirmed; full named-app/DPI/installed/remote/signing matrix pending; no workflow Verified |
| 2026-12-22 | Async ghost runtime, stable overlay lifetime, Ctrl+Space/Enter learning + dictionary buckets | `assist.rs`: persistent `lekhok-ghost-keys`/`lekhok-ghost-accept` command workers (`send_hook_command` only `try_send`; no spawn/lock/UIA in hook), persistent `lekhok-assist-hook` manager installs OS hook only while offer visible and unhooks on hide, cross-process UIA serialized via `lock_uia_access`, stale/short-line clears keep mapped transparent overlay same field (`clear_offer_keep_window`) with raw `SW_SHOWNOACTIVATE`/`SW_HIDE` + single `SetWindowPos`, local miss cache 400 ms while AI waits, proofread local-pending memo, no synchronous profile save on assist loop; `main.rs` queues `Ctrl+Space` off shortcut loop; `force_suggest` cycles local alternatives/requests AI alternate/queues forced AI behind busy; watcher finalizes pending learning tail on Enter/newline/line reset; `core/src/lexicon.rs` first-two-character ranked completion buckets; `assist.html` own CSS/badges/keys/chips/popups unchanged. Gate: core 215 passed/2 ignored + predict_bench 640 calls clean p50 0.1473/p95 0.2383/mean 0.1360 ms; mobile 162; desktop Rust 218/5 ignored (+1); npm build + 109 tests; bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.009 ms), langpacks 20/60/238 100/100, ablation 0.0; FFI 12/1+2; Windows IME 23 + release DLL; caret 23/2 ignored; Android core 3-ABI rebuilt/artifacts synced/sync PASS + 33 JVM + assembleDebug/assembleDebugAndroidTest BUILD SUCCESSFUL (JDK 21, APK 19,994,943 bytes) + privacy PASS; contrast 174/0/12 PASS; fmt PASS six manifests; verify-version PASS (0.1.33-preview/133); debug exe 29,050,880 bytes (`--build-info` 0.1.33-preview/gpt-6-luna/builtin). Live named-app typing/visual, Ctrl+Space/Enter/icon checks pending (installed app left running); local deterministic typo/grammar remain sync in local-first pass; cloud proofread may run beside continuation while local slot serialized; no version bump/tag/release; no workflow Verified |
| 2026-12-21 | v0.1.33-preview published | PR #128 merged (`cd4a167`); tag `v0.1.33-preview` pushed; release workflow run **50714180953** succeeded and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.33-preview (2026-12-21T02:35:43Z). Every downloaded asset matched `SHA256SUMS.txt`: installer `Lekhok_0.1.33-preview_x64-setup.exe` 11,936,526 bytes SHA-256 `6a4871ede7c5aaae7fb17c6e7b9566e43e9a1e1db49a18e250060669398bf99a`; portable ZIP `Lekhok_0.1.33-preview_x64-portable.zip` 6,309,626 bytes SHA-256 `66cbc827818f5287abf90ce8f19b9b0f26efc3c9f710a3b762ba08027b35b44c` containing `lekhok-desktop.exe` 18,369,024 bytes; APK `Lekhok_0.1.33-preview_android-debug.apk` 20,134,833 bytes SHA-256 `6f2c69c77654b7349798d2409295fb3d9e11ab649b16458f7c69859879728a28` containing `assets/local-models.json` + 3 ABI libs; standalone EXE `lekhok-desktop.exe` 18,369,024 bytes SHA-256 `9c1eeb2e5c70ec888e8b4c26e8e31af5749e6b5c539769d8d10af6d787a5769c`; `--build-info` reports `version=0.1.33-preview`/`ghost_model=gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned` (installer also `NotSigned`); signing notes `Unsigned preview` (18 bytes SHA-256 `a5ad0c1c890f4b429b4c2f9392fff6d405dd1c5478067756b49b74aea8dc8d1a`) and `Debug key (preview only)` (25 bytes SHA-256 `80fdd3e41f2f5f55bfa830ae370883fef1c72a4497be2e8b8f16f8dc4b429e8e`). Preview only; remaining live checks pending; no workflow Verified; stable release blocked by signing/unverified workflows |
| 2026-12-21 | v0.1.33-preview release prep | Version bumped to `0.1.33-preview` (`version_code=133`) across core/desktop/Android/tauri/package manifests and all Cargo lockfiles; release notes `docs/release-notes/0.1.33-preview.md`; Android 3-ABI native core rebuilt (`-SkipBindings`) + `android/core-artifacts.json` synced (`core_version=0.1.33-preview`) + core sync PASS; JDK 21 debug APK (18,906,041 bytes), 33 JVM tests, privacy PASS. Gate: core 215 passed/2 ignored + predict_bench 640 calls (p50 0.1556/p95 0.3165/mean 0.1725 ms), mobile 162, desktop Rust 217/5 ignored, npm build + 109 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.005/p99 0.011 ms), langpacks 20 packs/60 cases/238 tokens/100%/100%, ablation 0.0, FFI 12/1+2, Windows IME 23 + release DLL, caret 23/2 ignored, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (0.1.33-preview/133), debug exe 28,961,792 bytes. Live debug verification: Custom endpoint `127.0.0.1:8080/v1` / `qwen3-4b-q4_k_m`; Save kept URL/model; Find models 1 free; Test Connected 3546 ms (`--reasoning off`) while Run with remained local pack; helper server stopped, free RAM 5,786 MB. Limits: tag/publication/asset checks pending; default reasoning-enabled Qwen3 custom server exceeds 30 s timeout; remote LAN 192.168.38.208 checks pending; no workflow Verified; no stable release |
| 2026-12-21 | Separate Custom AI endpoint chip after DeepSeek + keyless local Test + RAM cleanup | `desktop/web/index.html` adds **Custom** right after **DeepSeek**; `desktop/src/main.ts` treats Custom non-destructively (keeps entered Base URL/model, preserves custom draft across preset switches, does not apply llama.cpp default, preserves custom marking in render/summary, local/no-key state), and Settings **Test** tests configured/Custom endpoint even while Run with stays verified local pack; existing local pack, `assistAiSource: local`, `meaningAiSource: local`, and all existing presets unchanged; `desktop/test/ai-provider.test.mjs` adds static regression. Live debug verification (Windows 11, WebView2 CDP, existing profile/packs): Custom active `http://127.0.0.1:8080/v1` / `qwen3-4b-q4_k_m`; Save kept URL/model; Find models 1 model / 1 free tier; Test `Connected · qwen3-4b-q4_k_m · 3546 ms` against keyless local llama.cpp b12443 (Qwen3 4B installed GGUF, reasoning off); helper server stopped after verification freeing RAM to **5,786 MB** / 16,225 MB (from ~1.1–1.4 GB while duplicate model loaded), enough for 2,978 MB local guard; app left running with profile/local source intact. Gate: core 215/2 ignored + predict_bench 640 calls (p50 0.1481/p95 0.2961/mean 0.1500 ms), mobile 162, desktop Rust 217/5 ignored, npm build + 109 tests (+1), bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.012/p99 0.021 ms), langpacks 60/238/100%, ablation 0.0, FFI 12/1+2, Windows IME 23 + release DLL, caret 23/2 ignored, Android core sync PASS + 33 JVM + assembleDebug/assembleDebugAndroidTest BUILD SUCCESSFUL (JDK 21, APK 18,906,041 bytes) + privacy PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (0.1.32-preview/132), debug exe 28,976,640 bytes. Remaining limit: default reasoning-enabled Qwen3 custom server exceeds 30 s timeout (live Test used reasoning off); remote LAN 192.168.38.208 checks pending; no version bump/tag/release; no workflow Verified |
| 2026-12-21 | Private LAN OpenAI-compatible AI endpoints + keyless local servers | `core/src/ai.rs` allows plain `http://` only for loopback + RFC1918 private IPv4 (`10/8`, `172.16/12`, `192.168/16`), rejects public HTTP/lookalikes/URL credentials/non-HTTP(S), exports `endpoint_accepts_keyless` for OpenAI-compatible `Other` local/private endpoints, keeps optional Bearer key + non-OpenAI key rules, marks local/private models free. Desktop `desktop_test_ai` + ghost/assist `run_ai` use keyless helper; TS mirrors checks, labels private network + no-key state, warns LAN HTTP is unencrypted/trusted-network-only; docs/README/architecture updated; `main.js` regenerated. Gate: core 215 passed/2 ignored (+2), predict_bench 640 calls (p50 0.1480/p95 0.1856/mean 0.1296 ms), mobile 162, desktop Rust 217/5 ignored (+2), npm build + 108 tests (+1), bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.013 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks 20 packs/60 cases/238 tokens/100%/100%, ablation 0.0, FFI 12/1+2, Windows IME 23 + release DLL, caret 23/2 ignored, Android 3-ABI core rebuilt + artifacts synced + sync PASS + 33 JVM + assembleDebug/assembleDebugAndroidTest BUILD SUCCESSFUL (JDK 21, APK 18,906,041 bytes) + privacy PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (0.1.32-preview/132), debug exe rebuilt (28,976,640 bytes). Live server verification pending: 192.168.38.208:8080-8082 unreachable from 192.168.0.100 (ping/TCP/HTTP timeouts); VPN/route/firewall/server bind/`/v1/models` IDs/`/v1/chat/completions`/Find models/Test/explicit+ghost+meaning AI/Qwen3.8 reasoning handling remain live-pending; no workflow Verified; v0.1.32-preview unchanged; no version bump/tag/release |
| 2026-12-20 | v0.1.32-preview published | PR #124 merged (`555ff0e`); tag `v0.1.32-preview` pushed; release run **50520489407** succeeded and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.32-preview (2026-12-19T18:09:09Z). Every downloaded asset matched `SHA256SUMS.txt`: installer `Lekhok_0.1.32-preview_x64-setup.exe` 11,945,142 bytes SHA-256 `92299c7ad1e33a094a12984f64e4d43e83ba502419708d2d2683581cd5908079`; portable ZIP `Lekhok_0.1.32-preview_x64-portable.zip` 6,304,179 bytes SHA-256 `5c3243b86dacebbb990897786790d774b6870f74dbb9c4634002431022550749` containing `lekhok-desktop.exe` 18,351,104 bytes; APK `Lekhok_0.1.32-preview_android-debug.apk` 20,134,833 bytes SHA-256 `df5a04ef6f52043772d4fa0cec35a7ede3ae88c84c86c92f4d7d13b058de1aa0` containing `assets/local-models.json` + 3 ABI libs; standalone EXE `lekhok-desktop.exe` 18,351,104 bytes SHA-256 `48ce6e98fbc50e1f16831b249e158babe6af8e2618fc890f3b1b9e3ce2cc05ae`; `--build-info` reports `version=0.1.32-preview`/`ghost_model=gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned` (installer also `NotSigned`); signing notes `Unsigned preview` (18 bytes SHA-256 `a5ad0c1c890f4b429b4c2f9392fff6d405dd1c5478067756b49b74aea8dc8d1a`) and `Debug key (preview only)` (25 bytes SHA-256 `80fdd3e41f2f5f55bfa830ae370883fef1c72a4497be2e8b8f16f8dc4b429e8e`). Preview only; remaining live checks (shared-dictionary local-missing, Chromium/Electron clipboard host, configured Cloud/BYOK, full named-app matrix, installed clean-profile artifact, five-device Android instrumented rerun) pending; no workflow Verified; stable release blocked by signing/unverified workflows |
| 2026-12-19 | Meaning popup close icon + Esc fix before v0.1.32-preview tag | User report confirmed valid: close icon invoked backend but Tauri `window.hide()` no-op'd after raw `SW_SHOWNOACTIVATE` show; local Esc listener never got keys in non-activating popup. Added raw Win32 `IsWindowVisible`/`SW_HIDE` helpers (`meaning_popup_is_visible`, `hide_meaning_popup`) used by show/close/watcher, `hide_and_disarm_meaning_popup`/`close_meaning_popup`, and temporary low-level Esc hook installed only while popup visible that swallows plain Esc (modifier chords pass through), closes on main thread with generation invalidation/payload clear, and is removed on hide/foreground loss; popup HTML keeps close click + Escape listener. Live debug verification after rebuild: physical mouse click on close icon hid popup (`IsWindowVisible=false`) with Notepad++ foreground; reopen worked; real plain Esc hid popup with Notepad++ still foreground; second reopen/Esc passed; app-data restored with matching SHA-256. Tests: desktop Rust 215 passed/5 ignored + npm build + 107 tests + fmt PASS; debug exe 28,975,616 bytes. Tag/publication pending after CI rerun; no workflow Verified |
| 2026-12-19 | Live verification + v0.1.32-preview release prep | Live debug verification (Windows 11 Pro 10.0.26200, WebView2 CDP, separate Notepad++ document, fresh temp profile; all app-data files restored with matching SHA-256): legacy `meaningAiSource` migration; Settings Off/Local/Cloud selector+hints+independent persistence; local-first dictionary completion (`please wel` -> `dictionary completion offers=3 source=local-dictionary`, overlay `Local dictionary`, diagnostics `activeSource=local-dictionary`/`aiState=local-first`/`localOffers=3`, no model completion while local offer existed, forced suggest log without AI wait); Notepad++ direct Scintilla capture + non-activating popup (foreground PID/handle/class stayed Notepad++) for `book` local dictionary and `flummoxed` Google web dictionary; independent meaning AI: Off with ghost local -> ai-source-off, Cloud with ghost local -> cloud-not-configured ai-source-unavailable without local fallback, Local with ghost remote -> `AI · Local model pack · Qwen3 4B (Q4_K_M)` Bengali explanation (ai-local-request/ai-local-ok); Chrome foreground switch canceled in-flight lookup (stage=cancelled). Version bumped to `0.1.32-preview` (`version_code=132`) across manifests/lockfiles; release notes `docs/release-notes/0.1.32-preview.md`; Android 3-ABI core rebuilt (`-SkipBindings`) + `android/core-artifacts.json` synced (`core_version=0.1.32-preview`) + core sync PASS. Gate: core 213 passed/2 ignored + predict_bench 640 calls (p50 0.1524/p95 0.2739/mean 0.1485 ms), mobile 162, desktop Rust 215/5 ignored, npm build + 107 tests, bench 10+1 + `--check` PASS (175 samples p50 0.004/p95 0.008/p99 0.029 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks 20 packs/60 cases/238 tokens/100%/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 33 JVM + assembleDebug/assembleDebugAndroidTest BUILD SUCCESSFUL (JDK 21, debug APK 18,906,041 bytes, 3 ABI libs + local-models.json) + privacy PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (0.1.32-preview), debug desktop exe rebuilt (28,965,376 bytes). Tag `v0.1.32-preview`, publication, asset/SHA verification and remaining live checks (shared-dictionary local-missing, Chromium/Electron clipboard host, configured Cloud/BYOK, full named-app matrix, installed clean-profile, five-device Android rerun) pending; installed v0.1.31-preview unchanged; preview only; no workflow Verified |
| 2026-12-19 | Meaning fallback + independent meaning AI source, non-activating popup/capture, local-first dictionary completion before automatic AI | `DictionaryLexicon::complete_prefix` (frequency-ranked or sorted frequency-less single words, script-matched, 2+ chars, bounded) + desktop `complete_local`/`complete_shared`; `build_local_offers` falls back to local then shared dictionary completion when learned/engine offers are empty, new `OfferOrigin::DictionaryLocal`/`DictionaryShared` (`local-dictionary`/`shared-dictionary`) with overlay badges. Automatic AI ghost/proofread gated by `should_request_auto_ai(local_quiet, has_local_offer)` (`local_quiet && !has_local_offer`); local suggestion stays primary and suppresses automatic AI; `force_suggest` returns after local suggestion without AI wait. Independent `meaningAiSource` (`off` fresh default / `local` active verified pack / `cloud` configured Cloud AI/BYOK) normalized, backed up/merged separately, migrated once from legacy `assistAiSource` only when absent (explicit wins, local→local otherwise cloud); Settings → Offline Dictionary **Meaning & translation AI** selector + hints; `compute_definition`/`dictionary_ai_explain` use `run_meaning_ai` with only this source after local→shared→Google stages; local pack uses `has_active_pack`/`active_pack_label`, popup labels `AI · Local model pack · <pack>` / `AI · Cloud endpoint · <model>`. `show_meaning_popup` uses Win32 `SW_SHOWNOACTIVATE` (skips if visible) instead of Tauri show. `read_meaning_surface` reads Notepad++/SciTE selections directly via Scintilla messages, guards UIA selection/caret-word by original foreground PID, verifies PID before clipboard clear/Ctrl+C and restores clipboard on focus move; metadata-only traces. Gate: desktop Rust 215 passed/5 ignored (220 tests), npm build + 107 tests, core 213/2 ignored + predict_bench 640 calls (p50 0.1533/p95 0.2585/mean 0.1468 ms), mobile 162, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.008 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks 20 packs/60 cases/238 tokens/100%/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 3-ABI core rebuilt + artifacts synced + sync PASS + 33 JVM tests + assembleDebug + assembleDebugAndroidTest BUILD SUCCESSFUL (JDK 21, APK 19,990,575 bytes) + privacy PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (0.1.31-preview), debug desktop exe rebuilt (28,949,504 bytes). Live named-app/installed checks pending; no tag/release; no workflow Verified |
| 2026-12-19 | Ghost/icon stability + explicit meaning priority | Latest debug log showed 1,503 ghost shows (465 redundant on unchanged field snapshots, max 101 consecutive), 338 local ghost cancellations, 361 ghost AI completions (2 ok / 252 no-token failures / 107 partial), 4,610 read-only icon-surface reads / 4,606 hides. Fixes: exact offer matching with CRLF normalization and trailing spaces preserved; quiet-window local ghost paint (`instant` 40 ms / `balanced` 140 ms / `pause` 300 ms); idempotent `show_offers`; `window_context` isolated from local stability/dismissal/AI cancel; UIA miss grace covers pending AI/proofread without extending itself; confirmed read-only icon hysteresis 300 ms + explicit-only verdict + redundant hide skip; local AI delay 350/600/1500 ms and 1,600 ms cold-load gate, cancellation checks pre/post load, busy dots only after first token; explicit AI guard cancels background and bounded-waits 20 s for runtime slot (`run_when_available`), background proofread/learning low priority; meaning metadata retry, clipboard fallback ~720 ms polling, two-poll watcher close, metadata-only capture/stage traces. Gate: desktop Rust 211 passed/5 ignored (+7), npm build + 105 tests, core 212/2 ignored + predict_bench 640 calls (p50 0.1505/p95 0.2127/mean 0.1409 ms), mobile 161, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.005/p99 0.022 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks PASS 60/238/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23, contrast 174/0/12 PASS, fmt/verify-version PASS, debug exe rebuilt (`28,872,192` bytes); Android native unchanged/not rebuilt. Live named-app typing/icon/meaning checks, installed clean-profile, descendant selection search/shortcut fallback, mid-stream pressure pause and Google endpoint SLA remain open; installed v0.1.31-preview unchanged; no tag/release; no workflow Verified |
| 2026-12-19 | Local model runtime recovery + Qwen3 no-think (follow-up to PR #121) | Live debug log showed local ghost failures from runtime `Busy` during explicit load then `model needs 2978 MB RAM` with pack resident (available fell below threshold); toast misleadingly said reinstall runtime. RAM guard now runs only on load/switch (`model_needs_load` + `last_used` on load); dev/test `sha2`/`digest` optimized (debug first-call ~17.7 s vs ~195 s). Ghost failure classifier keeps Busy/cancel/empty/too-long/sensitive silent, InsufficientRam/unsupported throttled non-reportable, genuine runtime errors reportable with re-check wording. Qwen3 ChatML prompts get `/no_think`; `strip_think_blocks` removes closed/unclosed reasoning and `/no_think` prefix. Live CDP debug check with Qwen3 4B: two rewrites returned `I am delighted to meet you today.` (17,740 ms first / 2,913 ms second; status loaded=true availableRamMb=1,150 below 2,978); debug log showed local ghost `AI done ok=true` (2,449/3,086 ms) and busy/cancel skipped/cancelled with no new runtime_missing diagnostics. Gate: core 212/2 ignored + predict_bench 640 calls (p50 0.2486/p95 0.4923/mean 0.2834 ms), mobile 161, desktop 204/5 ignored (+3), npm build + 105 tests, bench 10+1 + `--check` PASS (175 samples p50 0.004/p95 0.013/p99 0.110 ms; typos/grammar 100%, LID 99.1%), langpacks 60/238/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 33 JVM + debug APK BUILD SUCCESSFUL + privacy PASS + core sync PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (0.1.31-preview), debug exe rebuilt (`28,850,176` bytes). Named-app/installed artifact checks pending; installed v0.1.31-preview unchanged; mid-stream pressure pause open; no tag/release; no workflow Verified |
| 2026-12-19 | Local model selection persistence + pre-load RAM guard | `desktop_set_local_ai_source` validates an active pack, persists only `assistAiSource: "local"` (no unrelated unsaved form edits), refreshes assist and returns settings; Use/install/import update both AI source selectors; active packs show **Active · local AI source** or **Use for AI**; active-pack hint + Run-with sync; runtime RAM guard uses weights (MiB ceil) + max(512 MiB, 25% weights) for 4K KV/buffers while `minRamMb` stays total-system gate at verify/install/extract; Qwen3 4B (2,497,280,256 bytes) needs 2,978 MiB pre-load and passes on 16 GB PC with ~3.7 GB free. Gate: core 212/2 ignored + predict_bench 640 calls (p50 0.2610/p95 0.5275/mean 0.3145 ms under parallel compile load), mobile 161, desktop 201/5 ignored (+2), npm build + 104 tests (+2), bench 10+1 + `--check` PASS (175 samples p50 0.005/p95 0.010/p99 0.033 ms; typos/grammar 100%, LID 99.1%), langpacks 60 cases/238 tokens/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 33 JVM + debug APK BUILD SUCCESSFUL (JDK 21) + privacy PASS + core sync PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (0.1.31-preview), debug exe rebuilt (`28,874,240` bytes). Live installed/debug UI click-through and low-free-RAM Qwen3 4B request pending; mid-stream memory-pressure pause open; no tag/release; no workflow Verified |
| 2026-12-19 | v0.1.31-preview published | PR #118 merged (`ce8c064`) and release prep PR #119 merged (`d35727c`); tag `v0.1.31-preview` pushed; release run **50493619886** succeeded and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.31-preview (2026-12-19T13:40:38Z); every downloaded asset matched `SHA256SUMS.txt` (installer `0f1ca0ee…` 11,912,223 bytes, portable ZIP `8c516e17…` 6,257,349 bytes containing `lekhok-desktop.exe` 18,249,728 bytes, APK `3c7c1d83…` 20,118,449 bytes containing `assets/local-models.json` + 3 ABI libs, standalone EXE `105efede…` 18,249,728 bytes); standalone `--build-info` `version=0.1.31-preview`/`ghost_model=gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`, Authenticode `NotSigned` (installer `NotSigned`), signing notes `Unsigned preview` / `Debug key (preview only)`; both repos public with Issues enabled. Controlled Windows Edit host live checks verified local/shared/Google/AI fallback and read-only selection; named-app/installed clean-profile/five-device Android rerun pending; no workflow Verified |
| 2026-12-19 | v0.1.31-preview release prep | Version `0.1.31-preview` (`version_code=131`) across manifests/Cargo lockfiles; Android native core rebuilt 3 ABIs (`-SkipBindings`), `core-artifacts.json` synced (`core_version=0.1.31-preview`) + sync PASS; `docs/release-notes/0.1.31-preview.md` written. Gate: core 212/2 ignored + `predict_bench` 640 calls (p50 0.1481/p95 0.2010/mean 0.1333 ms), mobile 161, desktop 199/5 ignored, npm build + 102 tests, bench 10+1 + `--check` PASS (175 samples p50 0.004/p95 0.009/p99 0.032 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks 60/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 33 JVM + debug APK BUILD SUCCESSFUL + privacy PASS + core sync PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (v0.1.31-preview), debug exe rebuilt (`28,867,072` bytes). Controlled Windows Edit host live checks passed Local (`book` editable/read-only), Shared (local pack moved/restored by SHA-256), Google web (`flummoxed` translation/phonetic/POS), AI fallback (`flummoxed`, Google temporarily disabled/settings restored), popup status. Named-app/install checks pending; tag/publication pending; no workflow Verified |
| 2026-12-19 | Explicit meaning on read-only views + Google Translate web dictionary (Phase 5 slice) | `assist.rs`: new privacy-gated `read_meaning_metadata()` + `read_focused_field_for_meaning()` accept readable read-only/static views for explicit meaning (UIA selection -> bounded clipboard restore -> caret word; Scintilla foreground fallback), while automatic `read_caret_surface`/`read_focused_field`/`read_focused_field_whole`/menu/icon/ghost paths keep positive writable evidence and all password/sensitive/site/app/secret/incognito gates. `google_translate.rs`: removes Cloud Basic v2/Advanced v3 credentials/commands/UI/dependencies and adds keyless POST `clients5.google.com/translate_a/single?client=dict-chrome-ex&sl=auto&tl=…&dt=t&dt=bd&dt=rm` with form-encoded body, 12 s timeout, 512 KiB response cap, generic non-echoing errors/no logs, translation/phonetic (incl. Bengali fourth slot)/POS-group output; `googleTranslateWebEnabled` off-default only translation backup flag; legacy credential cleanup startup; both popups structured cards/suggestion attribution. Popup caches latest payload with generation + `meaning_popup_state` pull after listener attach; watcher cancels only when both foreground/owner PIDs known and differ; live controlled-host tests found/fixed popup `statusLine` global collision and clipboard shortcut-modifier race (bounded release wait + 120 ms settle) and verified Local (`book` editable/read-only), Shared (local pack temporarily moved/restored), Google (`flummoxed` translation/phonetic/POS) and AI fallback (`flummoxed`, Google temporarily disabled); settings/pack restored. Docs/README/architecture updated. Gate: core 212/2 ignored + `predict_bench` 640 calls (p50 0.1453/p95 0.2089/mean 0.1295 ms), mobile 161, desktop 199/5 ignored, npm build + 102 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.005/p99 0.021 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks PASS 60/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 33 JVM + debug APK BUILD SUCCESSFUL + privacy PASS + core sync PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (unchanged 0.1.30-preview); debug exe built (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, 28,839,424 bytes). PR #118 merged (`ce8c064`). Named-app workflows, Settings click-through, password/incognito live refusal, installed clean-profile checks pending; no tag/release; no workflow Verified |
| 2026-12-19 | v0.1.30-preview published | PR #116 merged (`60c8300`); tag `v0.1.30-preview` pushed; release run **50476926621** succeeded and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.30-preview (2026-12-19T10:42:40Z); every downloaded asset matched `SHA256SUMS.txt` (installer `c47769ca…` 11,992,526 bytes, portable ZIP `973d068d…` 6,369,161 bytes containing `lekhok-desktop.exe` 18,537,472 bytes, APK `db2a5419…` 20,118,449 bytes containing `assets/local-models.json` + 3 ABI libs, standalone EXE `1e4a0e09…` 18,537,472 bytes); standalone `--build-info` `version=0.1.30-preview`/`ghost_model=gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`, Authenticode `NotSigned`, signing notes `Unsigned preview` / `Debug key (preview only)`; both repos public with Issues enabled; live UI/real-account/provider/clean-profile/five-device Android rerun and Qwen3 `/no_think` port pending; no workflow Verified |
| 2026-12-19 | Open-only GitHub Issues menu + v0.1.30-preview release prep | `github_issues_url()` uses `state=open` and `parse_issue_list` keeps only open non-PR issues; UI copy/badge/messages open-only; current repo 0 open / 34 closed. Version bumped to `0.1.30-preview` (`version_code=130`) across core/desktop/Android config + lockfiles; `verify-version` PASS; `download` timeout test holds the stalled socket open 5 s for CI stability; Android 3-ABI core rebuilt (`-SkipBindings`) + artifacts synced + sync PASS; debug APK + 33 JVM tests BUILD SUCCESSFUL, privacy PASS; release notes `docs/release-notes/0.1.30-preview.md`. Gate: core 212/2 ignored + predict_bench 640 calls (p50 0.1454/p95 0.1804/mean 0.1263 ms), mobile 161, desktop 198/5 ignored, npm build + 102 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.008 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks PASS 60/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, contrast 174/0/12 PASS, fmt PASS, debug desktop exe built. Tag/publish/asset verification and live UI/Google account/provider/clean-profile checks pending; no workflow Verified |
| 2026-12-19 | Automatic Google Drive sync, complete Keyboard shortcuts reference + issue backlog hardening | Opt-in remembered sync passphrase in Windows Credential Manager (`app.lekhok.desktop.drive`/`sync-passphrase`, testable secret-store seam; cleared by Lock/Disconnect/toggle-off; startup restore; never in settings/backups/Drive/logs). `driveSyncIntervalSecs` presets 1/5/15/30 min default 5 + `driveRememberPassphrase` machine-local excluded from snapshots; 5 s scheduler while open/tray with startup catch-up, manual-Sync refresh, bounded 15 s-doubling retry capped at interval, reset on success, auth pause; no fully-closed service; status/UI next sync + waiting reasons. Settings → Keyboard shortcuts complete searchable reference (editable global/ghost keys, fixed globals, caret menu keys, editor/Settings/popup keys) + live `desktop_shortcut_state` Active now line; Help link. Release backlog `rjruet/compilot-release` #1–#34 triaged (23 budget, 3 quota, 2 auth, 2 update.available, 1 update.failed, 3 info/details meaning); `report_issue` routes info/details to toast, persisted/merged lists filter legacy non-actionable, `issue_report_now` refuses notices, assist notices non-reportable, updater reports only checksum/permission/helper stages, core 400 invalid-key redaction/auth + Gemini MAX_TOKENS tests; 34 issues stay open pending verified fixed preview. Gate: core 212/2 ignored + predict_bench 640 calls (p50 0.1457/p95 0.1880/mean 0.1284 ms), mobile 161, desktop 198/5 ignored, npm build + 101 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.013 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks PASS 60/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, contrast 174/0/12 PASS, fmt PASS, debug desktop exe rebuilt. Android unchanged; live UI/Google account/provider/clean-profile checks pending; no workflow Verified; tag/release pending |
| 2026-12-19 | Download resilience, shared local catalog + AI error hygiene | Unified desktop/Android Local AI list backed by `core/catalog/local-models.json` (9 models incl. Qwen3/Qwen2.5/Llama 3.2/Gemma 3/SmolLM2, same pinned HTTPS GGUF sources, exact bytes/SHA-256/licenses/prompt formats; Android packages asset via Gradle, browser Gets same source, no INTERNET, verified raw-GGUF/`.lekhokmodel` import). Resumable `core/src/download.rs` (idle connect/read/write timeouts, no overall deadline, Range/206 validation, 200 restart, cancel, `.part`, size/SHA checks) serves model catalog, updater and dictionary; model Cancel/progress phases, updater staged causes + non-reportable update toast. Cloud AI quota-vs-rate 429, 400 auth, Gemini Flash thinkingBudget=0, strict ghost policy + circuit-breaker, expected failures non-reportable, `formatAiError()`; issue code/action allowlist + event-time version/build. Gate: core 210/2 ignored + predict_bench 640 calls (p50 0.1571/p95 0.3533/mean 0.1707 ms), mobile 161, desktop 192/5 ignored, npm build + 97 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.005/p99 0.009 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks PASS 60/100%, ablation 0.0, FFI 12/1+2, caret 23/2, Windows IME 23, Android JVM 33, 3-ABI core rebuilt + sync PASS + debug APK BUILD SUCCESSFUL (JDK 21, shared catalog asset packaged), contrast 174/0/12 review PASS, fmt PASS, debug desktop exe built. Live >60 s download/resume/cancel/inference, unified UI click, real provider auth/quota/reasoning, five-device instrumented rerun and installed/clean-profile checks pending; Qwen3 `/no_think` patch port separate; no workflow Verified |
| 2026-12-19 | Universal writable-surface scope (Phase 5, merged with PR #112 learning slice) | Every user-writable focused text control in non-blocked apps allowed via shared writable path: native editors, browser address bars, Google/page search boxes, inputs/textareas/contenteditables, Gmail/ordinary fields, code editors (Scintilla mapped to Normal), chat, AI prompts (ChatGPT/Gemini/Claude etc.); only policy private/financial/secret classifications remain sensitive (`Password`/`Number`) with early sensitive-field rejection, password checks/app blocks/incognito/secret/URL-link guards unchanged; site rules allow ordinary writing fields; focused enabled Edit/ComboBox TextPattern/ValuePattern fallback grants writable only when actively editable and explicit read-only always wins; conflict resolution preserves PR #112 learning/spelling worker and writable learning gate; writable static test normalizes CRLF for Windows CI. Gate: desktop Rust 185 passed/5 ignored, npm build + 93 tests, core `--all-targets` 198 passed/2 ignored + `predict_bench` 640 calls (p50 0.2536/p95 0.4756/mean 0.2649 ms under parallel compile load), mobile 159, bench 10+1 tests + `--check` PASS (175 samples p50 0.003/p95 0.005/p99 0.010 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks PASS (60 cases, 100% accuracy/coverage), ablation PASS (0.0 delta), FFI 12 passed/1 ignored + 2 conformance, desktop caret-icon 23 passed, Windows IME 23, Android core sync PASS + debug APK BUILD SUCCESSFUL (JDK 21), contrast 174/0/12 review PASS, fmt PASS, debug exe rebuilt; local synthetic Chrome UIA metadata probe passed; live UI matrix pending; no workflow Verified |
| 2026-12-19 | Personal learning spelling slice (Phase 4/5 vertical slice) | Local-first learning correction before storage: `Tokenizer::word_spans` + `Predictor::observe_new_only`/`Engine::learn_corrected` insert-only exact-match skip (words/phrases/ngrams) and dictionary-valid skip; desktop `learning.rs` bounded ordered worker (off keystroke path), editor boundary-pause/Enter/blur commits + external trailing-word finalization, correction-memory/local dictionary/typo fixes, optional explicit `learningAiSpelling` (off default) validated spelling-only `AiAction::SpellCorrect` local/cloud fallback with protected-token/diff checks and correction caching, AI-inserted chip guard; profile v3/DPAPI/passphrase backup unchanged. Gate: core 198/2 ignored, mobile 159, desktop 181/5 ignored, npm build + 89 tests, `predict_bench` p50 0.2333 / p95 0.4121 / mean 0.2343 ms (parallel load), bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.013 ms; typos/grammar 100%, LID 99.1%), langpacks PASS (20/60/100%), ablation PASS (0.0), FFI 12/1+2, Windows IME 23, caret 23/2, Android core 3-ABI rebuilt + sync PASS + debug APK BUILD SUCCESSFUL, contrast 174/0/12 review PASS, fmt PASS, debug exe built. Live UI/real model/backup UI checks pending; no workflow Verified |
| 2026-12-19 | Browser address bar (omnibox) exception (Phase 5) | `site_rules::is_browser_omnibox` recognizes Chrome/Edge/Firefox omnibox UIA labels/classes (`OmniboxViewViews`, `Address and search bar`, `Search or type URL`, `Search or enter address`, `urlbar`); `classify_field_text` returns Normal before generic URL rule; `site_rules::classify` allows browser omnibox on Gmail tabs while keeping page URL/search/header fields blocked; existing writable/privacy/secret/AI-learning URL guards unchanged. Gate: desktop Rust 179 passed/5 ignored (+1), npm build + 90 tests (+1 static), core 195/2 ignored, mobile 157, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.011 ms; typos/grammar 100%, LID 99.1%), FFI 12/1+2, Windows IME 23, Android core sync PASS + debug APK BUILD SUCCESSFUL, contrast 174/0/12 review PASS, fmt PASS, debug exe built; live Chrome address-bar/page-field UI check pending; no workflow Verified |
| 2026-12-19 | Writable-surface gating vertical slice (Phase 5) | Shared writable probe in `assist.rs` (UIA `UIA_IsReadOnlyAttributeId`, ValuePattern `CurrentIsReadOnly`, Scintilla `SCI_GETREADONLY`, Edit/RichEdit `ES_READONLY`; unknown/static not writable; password/sensitive/app/site gates retained); `CaretSurface`/`FocusedField` propagation; auto ghost/AI/proofread/learning/icon and force-suggest/review/check gated on writable; read-only selection popup selection-only (`writable:false`, Apply disabled, Copy enabled), read-only no-selection polite "select text" hint with no model call; writeable-field selection scope captured; pending Apply revalidates writable state; frontend defaults missing writable to false and shows read-only Copy-only state. Gate: desktop Rust 178 passed/5 ignored, npm build + 89 tests, core 195/2 ignored, mobile 157, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.014 ms; typos/grammar 100%, LID 99.1%), FFI 12/1+2, Windows IME 23, Android core sync PASS + debug APK BUILD SUCCESSFUL, contrast 174/0/12 review PASS, fmt PASS, debug exe built; live UI/manual matrix pending; no workflow Verified |
| 2026-12-19 | v0.1.29-preview published | Release run 50357504358 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.29-preview from commit `ef4fb8e` (2026-12-18T18:18:27Z); all downloaded assets matched `SHA256SUMS.txt` (installer `da9b755b…` 11,931,901 bytes, portable ZIP `f7445a3b…` 6,296,971 bytes containing `lekhok-desktop.exe` 18,344,448 bytes, APK `7b31df8c…` 20,099,675 bytes, standalone EXE `f5c3a9a1…` 18,344,448 bytes); `--build-info` `0.1.29-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; both repos public with Issues enabled; live immediate-popup/real-Google-credential, installed artifact, clean-profile and five-device Android instrumented checks pending; no workflow Verified |
| 2026-12-19 | v0.1.29-preview release prep | Immediate meaning popup + Google Cloud Translation fallback on public `main` (`7ae80a6` + docs `2f9caf1`); version bumped to `0.1.29-preview` (`version_code=129`) across core/desktop/core-ffi/bench/windows-ime manifests/lockfiles, package/tauri/Android config; Android 3-ABI core rebuilt (`-SkipBindings`) + `android/core-artifacts.json` synced (core 0.1.29-preview) + sync PASS; release notes `docs/release-notes/0.1.29-preview.md` added; full local gate core 195/2 ignored, predict_bench 640 calls p50 0.1466 / p95 0.1959 / mean 0.1305 ms, bench 10+1 tests + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.009 ms; typos/grammar 100%, LID 99.1%), langpacks PASS (20 packs/60 cases/100%), ablation PASS (0.0 delta), desktop 175/5 ignored, npm build + 86 tests, caret 23/2 ignored, FFI 12/1 ignored+2 conformance, Windows IME 23 + release DLL, mobile 157, Android 29 JVM + debug APK BUILD SUCCESSFUL + privacy guard PASS, contrast 174 pairs/0 below/12 manual review PASS, verify-version + Android core sync + fmt PASS; both repos public with Issues enabled; preview only (no signing secrets/Verified workflows); tag/publish + installed public-artifact/live UI/real Google credential checks pending |
| 2026-12-18 | Immediate meaning popup + Google Cloud Translation fallback | PR #108 squash-merged (`7ae80a6`); hosted CI runs 50354356803 and 50354408970 green (installer skipped on non-main). External pre-created `meaning-popup` opens immediately with loading frame/spinner at quick cursor anchor before background `read_meaning_surface` capture and re-anchors to selection; editor popup inline spinner before `dictionary_lookup`; popup/lookup generations + `meaning_lookup_cancel` + foreground watcher cancel stale capture/lookup/result on close/hide/typing/Esc/new shortcut; `compute_definition` order local `.lekhokdict` pack -> synced shared cache -> optional Google Cloud Translation -> existing AI source (`assistAiSource` local `.lekhokmodel` or cloud AI) with privacy/secret/app/incognito gates, silent Google fallthrough and final-only error; new `google_translate.rs` Basic v2 (Credential Manager API key, `x-goog-api-key` header, fixed URL) and Advanced v3 (validated service-account JSON, minimal DPAPI-protected file, fixed token URL RS256 JWT exchange, in-memory bounded token cache, fixed v3 endpoint + Bearer), script target en/bn, sanitized errors; `google_translate_enabled`/`edition`/`project_id` defaults + backup/sync non-secret fields + Settings panel + credential commands; keys/private key/tokens excluded from settings/backups/sync; gate desktop 175/5 ignored (+11), npm build + 86 tests (+6 static), core 195/2 ignored, predict_bench p50 0.1853 / p95 0.3989 / mean 0.1970 ms, bench 10+1 + `--check` PASS (175 samples p50 0.003 / p95 0.005 / p99 0.011 ms), langpacks/ablation PASS, FFI 12/1+2, Windows IME 23 + release DLL, mobile 157, caret 23/2 ignored, Android 29 JVM + debug APK + privacy PASS, contrast 174/0/12 review PASS, fmt/version/Android core sync PASS; live UI/real Google credential checks and installed artifact pending; no workflow Verified and no new release cut (v0.1.28-preview remains) |
| 2026-12-18 | v0.1.28-preview published | Release run 50338002195 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.28-preview from commit `4260496` (2026-12-18T16:32:27Z); all downloaded assets matched `SHA256SUMS.txt` (installer `31271b6f…` 11,819,399 bytes, portable ZIP `7427b62e…` 6,153,202 bytes containing `lekhok-desktop.exe` 17,982,464 bytes, APK `c8cb956d…` 20,099,675 bytes, standalone EXE `3cb09618…` 17,982,464 bytes); `--build-info` `0.1.28-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; shared side dictionary release `shared-dictionary-2026.12.18` remains published; both repos public with Issues enabled; live named-app/browser UI, selection/clipboard/shared-sync/export, live Gemini and installed artifact checks pending; no workflow Verified |
| 2026-12-18 | v0.1.28-preview release prep | Combined Slice A/B/C commits on public `main` (`548d729`, `a21aafd`, `101a3d2`); version bumped to `0.1.28-preview` (`version_code=128`) across core/desktop/core-ffi/bench/windows-ime manifests/lockfiles, package/tauri/Android config; Android 3-ABI core rebuilt (`-SkipBindings`) + `android/core-artifacts.json` synced (core 0.1.28-preview) + sync PASS; shared side dictionary asset published in public `rjruet/compilot-release` release `shared-dictionary-2026.12.18` (4,802 bytes, 24 entries, SHA-256 `14ca7e8c…7050`) and downloaded/verified; release notes `docs/release-notes/0.1.28-preview.md` added; full local gate core 195/2 ignored, predict_bench 640 calls p50 0.1400 / p95 0.1736 / mean 0.1198 ms, bench 10+1 tests + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.007 ms; typos/grammar 100%, LID 99.1%), langpacks PASS (20 packs/60 cases/100%), ablation PASS (0.0 delta), desktop 164/5 ignored, npm build + 80 tests, caret 23/2 ignored, FFI 12/1 ignored+2 conformance, Windows IME 23 + release DLL, mobile 157, Android 29 JVM + debug APK BUILD SUCCESSFUL + privacy guard PASS, contrast 174 pairs/0 below/12 manual review PASS, verify-version + Android core sync + fmt PASS; both repos public with Issues enabled; preview only (no signing secrets/Verified workflows); tag/publish + installed public-artifact/live UI checks pending |
| 2026-12-18 | System-wide shared dictionary meanings + side-dictionary sync (Slice C) | `assist.rs` privacy metadata gate → UIA selection → explicit-shortcut bounded clipboard copy + restore → caret word; app-enable restriction removed (privacy/sensitive/site/secret gates kept); lookup order installed offline pack → synced shared side cache → optional explicit AI; shared source badge in editor/external popups; pinned `SHARED_CATALOG` `lekhok-shared-side` `2026.12.18` from public `rjruet/compilot-release` release `shared-dictionary-2026.12.18` (4802 bytes, 24 entries, SHA-256 `14ca7e8c…7050`) with separate cached verified `shared_sync`/`shared_lookup`; Settings Offline Dictionary shared status/Sync/progress/release link + pending suggestions review/Export/Clear; editor review form + external two-step Suggest to shared dictionary, sanitized local-only queue excluding field text/links/emails/secrets, no auto upload; tests desktop 164/5 ignored (+4), npm build + 80 tests (+2 static), core 195/2 ignored, fmt PASS; live installed UI/clipboard/sync/export checks pending; no workflow Verified |
| 2026-12-18 | Stable local-first ghost + anchored typo/grammar chips (Slice B) | Removed streamed `paint_partial`/draft placeholder; pending AI freezes visible local ghost/chips; final-only AI alternate; `GhostPhase` `idle/local-resolving/local-shown/ai-pending/ai-ready/accepted/dismissed` + metadata-only `ghost_phase`; stale drop by generation/context/fingerprint, cancel checks, 16-entry session-only fingerprint cache; editor chips centered above DOM Range span rect with lane stacking/wrap clamp and pending freeze; external chips from word-expanded spans + UIA `GetBoundingRectangles` union with DPI/per-monitor clamp/lane stacking/caret fallback, separate overlay chips layer, active highlight, no screenshot/OCR/background capture; tests desktop 160/5 ignored (+3), npm build + 78 tests (+1 static), core 195/2 ignored, fmt PASS; live named-app/browser + installed artifact checks pending; no workflow Verified |
| 2026-12-18 | Google AI Studio (Gemini) model discovery + reliable AI connectivity (Slice A) | `core/src/ai.rs` Google model list via `GET {base}/models` + `x-goog-api-key` header (required key, no URL key/log), parse `models[]`, strip `models/`, filter `generateContent`, conservative tier catalog (free/paid/unknown — check Google AI Studio); bounded transient retry (transport/408/429/5xx, 3 attempts, backoff+jitter+`Retry-After` 1–5 s, cancel) with `Auth` 401/403 and `Request` 400/404/422 no-retry classification; Settings preset **Google AI Studio (Gemini)**, model groups Free tier available/Paid/Pricing unknown, calm Connecting/Last failed/Retry states; tests core 195/2 ignored (+3), desktop 157/5 ignored, npm build + 77 tests (+4 static), mobile 157, bench `--check` PASS (175 samples p50 0.004 / p95 0.008 / p99 0.019 ms; typos/grammar 100%, LID 99.1%), fmt PASS; live Gemini calls/installed UI pending; no workflow Verified |
| 2026-12-18 | v0.1.27-preview published | Release run 50322330542 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.27-preview from commit `2fe2d84` (2026-12-18T15:10:34Z); all downloaded assets matched `SHA256SUMS.txt` (installer `c1aa0f72…` 11,778,374 bytes, portable ZIP `a9a7fdfc…` 6,092,327 bytes containing `lekhok-desktop.exe`, APK `b39a8a76…` 20,099,675 bytes, standalone EXE `50740f6a…` 17,794,048 bytes); `--build-info` `0.1.27-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; source and release repos remain public; live authenticated GitHub token/report/fetch, popup Report UI and installed artifact checks pending; no workflow Verified |
| 2026-12-18 | v0.1.27-preview release prep | GitHub issue management commit `a297d7f` on public `main`, CI run 50319706247 succeeded all jobs; version bumped to `0.1.27-preview` (`version_code=127`) across core/desktop/core-ffi/bench/windows-ime manifests/lockfiles, package/tauri/Android config; Android 3-ABI core rebuilt + `android/core-artifacts.json` synced (core 0.1.27-preview) + sync PASS; release notes `docs/release-notes/0.1.27-preview.md` added; post-bump core 189/2, desktop 157/5, npm build + 73 tests, Android 29 JVM + debug APK PASS, fmt PASS; public repos retained; preview only (no signing secrets/Verified workflows); tag/publish recorded after release run |
| 2026-12-18 | GitHub issue management | Stable issue IDs + merged/deduped local issue store with legacy hash migration, 200-entry diagnostics ring, persistent sent-status map; Windows popup Fix/Report/Close (updates hide Report), auto-hide hold, inline states; direct GitHub REST posting to public `rjruet/compilot-release` with fine-grained token in Windows Credential Manager (`app.lekhok.desktop.github`/`github-token`), metadata-only scrubber, `Lekhok-Issue-ID` duplicate search, error mapping, Sent #number only on success; Issues menu simplified to token save/test/remove + local Not sent/Report Now/Sent #number + fetched open/closed GitHub issues (PRs excluded, refresh on open/Refresh, no polling); removed old preview/consent/prefilled-browser flow and commands; source `rjruet/compilot` public, `rjruet/compilot-release` public/Issues enabled; unrelated features untouched. Gate: desktop 157/5 ignored (+3), npm build + 73 tests (+1), core 189/2 ignored, mobile 157, predict_bench p50 0.1430 / p95 0.1861 / mean 0.1249 ms, bench PASS (175 samples p50 0.002 / p95 0.004 / p99 0.008 ms), FFI 12/1+2, Windows IME 23 + DLL, caret 23/2, Android 29 JVM + debug APK + privacy/core sync PASS, contrast 174/0/12 review PASS, fmt PASS. Live authenticated GitHub report/fetch and installed UI checks pending; no workflow Verified |
| 2026-12-18 | v0.1.26-preview published | Release run 50305531709 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.26-preview from commit `533d8b0` (2026-12-18T13:36:28Z); all downloaded assets matched `SHA256SUMS.txt` (installer `f9dd5e27…` 11,760,328 bytes, portable ZIP `a0128ff1…` 6,028,901 bytes containing `lekhok-desktop.exe`, APK `7be83077…` 20,099,675 bytes, standalone EXE `1ef7cd55…` 17,559,552 bytes); `--build-info` `0.1.26-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; live cleaned Sync UI/Disconnect-reconnect/built-in sign-in/two-device UI and installed artifact checks pending; no workflow Verified |
| 2026-12-18 | v0.1.26-preview release prep | PR #98 merged (`99d3c4d`); version bumped to `0.1.26-preview` (`version_code=126`) across core/desktop/core-ffi/bench/windows-ime manifests/lockfiles, package/tauri/Android config; Android 3-ABI core rebuilt + `android/core-artifacts.json` synced (core 0.1.26-preview) + sync PASS; release notes `docs/release-notes/0.1.26-preview.md` added; post-bump core 189/2, desktop 154/5, npm build + 72 tests, Android 29 JVM + debug APK PASS, fmt PASS; preview only (no signing secrets/Verified workflows); tag/publish recorded after release run |
| 2026-12-18 | Simplified Sync settings UI | Removed OAuth client ID/secret override fields, built-in OAuth note, Connect Google Drive, Upload this device now and Merge from Drive from Settings -> Sync -> Advanced; top-level Sync calls `drive_connect` with blank client args (built-in client, clears legacy saved override); retained passphrase/keep-in-memory/lock/status, Auto-sync while unlocked, shared folder identity and Disconnect Google Drive; backend settings keys/commands/resolver and build-time `LEKHOK_GOOGLE_CLIENT_ID`/`LEKHOK_GOOGLE_CLIENT_SECRET` overrides preserved; `desktop/web/main.js` regenerated; static layout/backup/OAuth tests updated. Gate: desktop 154/5 ignored, npm build + 72 tests, core 189/2 ignored, mobile 157, predict_bench p50 0.1462 / p95 0.2412 / mean 0.1374 ms, bench PASS (175 samples p50 0.002 / p95 0.004 / p99 0.009 ms; tests 10+1), FFI 12/1+2, IME 23 + release DLL, caret 23/2, Android 29 JVM + debug APK + privacy/core sync PASS, contrast 174/0/12 review PASS, fmt PASS. Live installed UI click-through, Disconnect/reconnect, built-in sign-in/two-device UI and installed artifact checks pending; no workflow Verified |
| 2026-12-18 | v0.1.25-preview published | Release run 50297598677 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.25-preview from commit `7baa0c7` (2026-12-18T12:51:12Z); all downloaded assets matched `SHA256SUMS.txt` (installer `8098e792…` 11,758,940 bytes, portable ZIP `07e9adb6…` 6,026,510 bytes containing `lekhok-desktop.exe`, APK `ddad0243…` 20,099,675 bytes, standalone EXE `ce1e17e5…` 17,552,896 bytes); `--build-info` `0.1.25-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; live built-in OAuth/own-Gmail folder/two-device/conflict/wrong-passphrase UI and installed artifact checks pending; no workflow Verified |
| 2026-12-18 | v0.1.25-preview release prep | PR #95 merged (`adb413d`); version bumped to `0.1.25-preview` (`version_code=125`) across core/desktop/core-ffi/bench/windows-ime manifests/lockfiles, package/tauri/Android config; Android 3-ABI core rebuilt + `android/core-artifacts.json` synced (core 0.1.25-preview) + sync PASS; release notes `docs/release-notes/0.1.25-preview.md` added; post-bump core 189/2, desktop 154/5, npm build + 72 tests, Android 29 JVM + debug APK PASS, fmt PASS; main push CI run 50296531018 succeeded including main installer built-in/embedded OAuth build-info verification; preview only (no signing secrets/Verified workflows); tag/publish recorded after release run |
| 2026-12-18 | Built-in Google OAuth desktop client defaults for Sync | `backup.rs` public `lekhok-sync` desktop client ID default (`DEFAULT_GOOGLE_CLIENT_ID`) + build-time secret via `LEKHOK_GOOGLE_CLIENT_SECRET`/`LEKHOK_GOOGLE_CLIENT_ID`; `build.rs` generated OUT_DIR source with `rerun-if-env-changed` and no secret printing; CI tests/main installer/release Windows builds receive repo var/secret and `--build-info` verifies `google_oauth_client=builtin` / `google_oauth_client_secret=embedded` without exposing values; blank Advanced fields use built-in client, custom overrides bind secret only after successful sign-in in Credential Manager, built-in secret never stored/logged/synced/backed up; UI explains default and opens/focuses passphrase when missing; per-user own Google account sign-in keeps separate Drive folder per account. Gate: desktop 154/5 ignored (+4), npm build + 72 tests (+4 static), core 189/2 ignored, mobile 157, predict_bench p50 0.1436 / p95 0.1774 ms, bench PASS (175 samples p50 0.002 / p95 0.004 / p99 0.008 ms), FFI 12/1+2, Windows IME 23 + DLL, caret 23/2, Android 29 JVM + debug APK + privacy/core sync PASS, contrast 174/0/12 review PASS, fmt PASS; .gitignore excludes local client_secret_*.json. Live published-preview built-in sign-in/own-Gmail folder/two-device/conflict/wrong-passphrase UI and installed artifact checks pending; no workflow Verified |
| 2026-12-18 | v0.1.24-preview published | Release run 50283364845 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.24-preview from commit `fab2ad6` (2026-12-18T11:18:24Z); all downloaded assets matched `SHA256SUMS.txt` (installer `ec83d3ad…` 11,735,612 bytes, portable ZIP `0fba312a…` 5,992,809 bytes, APK `c3f789b2…` 20,099,675 bytes, standalone EXE `ca5f3c91…` 17,502,720 bytes); `--build-info` `0.1.24-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; live OAuth/shared-folder/two-device/conflict UI and installed artifact checks pending; no workflow Verified |
| 2026-12-18 | v0.1.24-preview release prep | PR #92 merged (`f2fa3a9`); version bumped to `0.1.24-preview` (`version_code=124`) across core/desktop/core-ffi/bench/windows-ime manifests/lockfiles, package/tauri/Android config; Android 3-ABI core rebuilt + `android/core-artifacts.json` synced (core 0.1.24-preview) + sync PASS; release notes `docs/release-notes/0.1.24-preview.md` added; post-bump core 189/2, desktop 150/5, npm build + 68 tests, Android 29 JVM + debug APK PASS; preview only (no signing secrets/Verified workflows); tag/publish recorded after release run |
| 2026-12-18 | Phase 4 shared app.lekhok.desktop Drive sync + Sync/Backup UI | `drive_sync.rs` visible `drive.file` shared folder `app.lekhok.desktop` per Google account + one encrypted `lekhok-sync.lekbackup` snapshot shared by all devices (no per-device files/folders); folder/account verification + explicit per-device confirmation, fail-closed changed account/folder; portable settings/permissions/learned profile/non-secret AI config/dictionary metadata; machine-local settings/keys/tokens/logs/binaries excluded; deterministic HLC LWW + app tombstones + additive dictionary metadata + learned merge; Drive If-Match ETag conflict re-fetch/re-merge retry (3); Sync & Backup separate Settings pages matching screenshots (Drive row/Sync/API Disclosure/folder confirm; Manual backup/Data backup/Backup, Restore/Data restore/Restore, storage warning); local backup AI/dictionary metadata + Phase 2 compat; legacy hidden appdata staged/merged; opt-in 60 s auto-sync off typing path. Gate: desktop 150/5 ignored (+10), npm build + 68 tests (+6), core 189/2 ignored, mobile 157, predict_bench p50 0.1459 / p95 0.2101 ms, bench PASS, FFI 12/1+2, Windows IME 23 + release DLL, caret 23/2, Android 29 JVM + debug APK + privacy/core sync PASS, contrast 174/0/12 review PASS, fmt PASS. Live OAuth/folder/two-device/conflict UI checks and installed artifact check pending; no workflow Verified |
| 2026-12-18 | v0.1.23-preview published | Release run 50265608928 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.23-preview from commit `c173ea3` (2026-12-18T09:30:31Z); all downloaded assets matched `SHA256SUMS.txt` (installer `914f8cb1…` 11,619,944 bytes, portable ZIP `1ba25e5b…` 5,815,385 bytes, APK `8f2e0444…` 20,099,675 bytes, standalone EXE `4799cae4…` 16,928,768 bytes); `--build-info` `0.1.23-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; live issue-report UI and installed artifact checks pending; no workflow Verified |
| 2026-12-18 | v0.1.23-preview release prep | PR #89 merged (`0112b07`); version bumped to `0.1.23-preview` (`version_code=123`) across core/desktop/core-ffi/bench/windows-ime manifests/lockfiles, package/tauri/Android config; Android 3-ABI core rebuilt + `android/core-artifacts.json` synced (core 0.1.23-preview) + sync PASS; release notes `docs/release-notes/0.1.23-preview.md` added; post-bump core 189/2, desktop 140/5, npm build + 62 tests, Android 29 JVM + debug APK PASS; preview only (no signing secrets/Verified workflows); tag/publish recorded after release run |
| 2026-12-18 | Phase 3 opt-in metadata-only GitHub issue reporting | `issue_report.rs` local metadata-only report builder with URL/email/path/token/card/control-char scrubber, 5-entry/body/URL bounds, fixed destination `github.com/rjruet/compilot/issues/new` and SHA-256 title+body fingerprint; `issue_report_preview` / `issue_report_open(fingerprint, confirmed)` reject unconfirmed or changed previews and open prefilled issue via HTTPS-only `backup::open_external_url`; Settings -> Issues preview, consent checkbox, disabled-until-confirmed Open button, stale/clear invalidation; no HTTP client/telemetry/automatic build or send. Gate: desktop 140/5 ignored (+6), npm build + 62 tests (+3), core 189/2, mobile 157, predict_bench p50 0.1457 / p95 0.2248 ms, bench PASS, FFI 12/1+2, Windows IME 23 + DLL, caret 23/2, Android 29 JVM + debug APK + privacy/core sync PASS, contrast 174/0/12 review PASS, fmt PASS. Live browser open/cancel check and installed artifact check pending; no workflow Verified |
| 2026-12-18 | v0.1.22-preview published | Release run 50259433103 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.22-preview from commit `0a935e1` (2026-12-18T08:51:23Z); all downloaded assets matched `SHA256SUMS.txt` (installer `1ac4f59f…` 11,589,325 bytes, portable ZIP `7f21ebb9…` 5,773,032 bytes, APK `163854da…` 20,099,675 bytes, standalone EXE `86a70027…` 16,812,544 bytes); `--build-info` `0.1.22-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; live Google OAuth/Drive, DPAPI-migration and installed artifact checks pending; no workflow Verified |
| 2026-12-18 | v0.1.22-preview release prep | PR #86 merged (`8524223`); version bumped to `0.1.22-preview` (`version_code=122`) across core/desktop/core-ffi/bench/windows-ime manifests/lockfiles, package/tauri/Android config; Android 3-ABI core rebuilt + `android/core-artifacts.json` synced (core 0.1.22-preview) + sync PASS; release notes `docs/release-notes/0.1.22-preview.md` added; post-bump core 189/2, desktop 134/5, npm build + 59 tests, Android 29 JVM + debug APK PASS; preview only (no signing secrets/Verified workflows); tag/publish recorded after release run |
| 2026-12-18 | Phase 2 DPAPI profile + encrypted Drive backup | Core `ProfileCipher`/`with_profile_cipher` (atomic encrypted writes, plaintext migration, unreadable-encrypted refusal); desktop `DpapiProfileCipher` (`LEKHOKENC1`); `backup.rs` Argon2id + AES-256-GCM `.lekbackup` payload with safe settings snapshot, conservative merge, local export/import, Google OAuth PKCE/S256 loopback `drive.appdata` + Credential Manager refresh token/optional secret + hidden `appDataFolder` upload/download + disconnect/revoke, 60 s opt-in auto-sync (enabled + connected + unlocked + changed content hash) off the typing path; Settings -> Backup & Sync panel. Gate: core 189/2 ignored (+2), mobile 157, desktop 134/5 ignored (+13), npm build + 59 tests (+6), contrast 174 pairs/0 fail/12 review PASS, predict_bench 640 calls p50 0.1478 / p95 0.2266 ms, bench PASS, FFI 12/1+2, Windows IME 23 + release DLL, caret 23/2, Android 29 JVM + debug APK + 3-ABI core rebuild/sync + privacy PASS, fmt PASS. Live OAuth/Drive and DPAPI-migration UI checks + installed artifact check pending; Android at-rest encryption/key rotation and Phase 3 issue reporting open; no workflow Verified |
| 2026-12-18 | v0.1.21-preview published | Release run 50248726837 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.21-preview from commit `8048190` (2026-12-18T07:36:40Z); all downloaded assets matched `SHA256SUMS.txt` (installer `b233187e…` 11,498,534 bytes, portable ZIP `5180b094…` 5,529,215 bytes, APK `0bc35540…` 20,099,675 bytes, standalone EXE `1cf42dbb…` 16,118,272 bytes); `--build-info` `0.1.21-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; live named-app/installed artifact checks pending; no workflow Verified |
| 2026-12-18 | v0.1.21-preview release prep | PR #83 merged (`2d70e08`); version bumped to `0.1.21-preview` (`version_code=121`) across core/desktop/core-ffi/bench/windows-ime manifests/lockfiles, package/tauri/Android config; Android 3-ABI core rebuilt + synced (core 0.1.21-preview) + sync PASS; release notes `docs/release-notes/0.1.21-preview.md` added; preview only (no secrets/Verified workflows); tag/publish recorded after release run |
| 2026-12-18 | Phase 1 stability, external meanings, typo pipeline, autostart, themes and swatches | Shared UIA foreground-root fallback + 900 ms icon grace / 700 ms ghost grace / 2 px deadband and metadata-only icon diagnostics; external selection meaning overlay with Bengali section + explicit AI Bengali explanation; shared editor/external typo pipeline with dictionary typo offers and opt-in auto-enable on explicit pack install; quoted HKCU Run autostart with StartupApproved repair + tray Settings/Show details/Pause-Resume; Midnight/Emerald/Sunrise themes + accessible color-circle ghost swatch dropdown; persisted metadata-only issue ring. Gate: desktop 121/5 ignored, npm 53, contrast PASS (174 pairs, 0 fail), core 187/2, mobile 155, bench PASS, FFI 12/1+2, IME 23 + DLL, caret 23/2, Android 29 JVM + debug APK + privacy/core sync PASS, fmt PASS; live named-app UI and installed artifact checks pending; no workflow Verified |
| 2026-12-17 | v0.1.20-preview published | Release run 49879477375 succeeded and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.20-preview from commit `007a2cf` (2026-12-16T19:08:04Z); every downloaded asset matched `SHA256SUMS.txt` (installer `af34bba8…` 11,456,263 bytes, portable ZIP `18763fd9…` 5,457,130 bytes, APK `eb3a8ae7…` 20,099,675 bytes, standalone EXE `c71499c5…` 15,859,200 bytes); standalone EXE `--build-info` `0.1.20-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; portable ZIP contains standalone EXE; installed public UI and clean-profile checks pending; no workflow Verified |
| 2026-12-17 | v0.1.20-preview release prep | PR #80 merged (`75e0e82`); version bumped to `0.1.20-preview` (`version_code=120`) across core/desktop/core-ffi/bench/windows-ime manifests/lockfiles, `desktop/package.json`, `desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`; Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced + sync PASS; release notes `docs/release-notes/0.1.20-preview.md` added; preview only (no signing secrets, no Verified workflows); tag/publish recorded after release run |
| 2026-12-17 | Meaning shortcut fixes, Learned Data menu and Developer card | `DesktopSettings.meaning_shortcut` default ``Ctrl+Shift+` `` persisted/migrated + Settings -> Keyboard shortcuts row recording/Reset and collision-safe registration with visible metadata-only startup/Save warnings; meaning popup keeps selection/caret local-first/AI-on-miss rules with 250 ms shortcut debounce + 120 ms open-input guard, Settings reload on open, explicit pack install/download auto-enables meanings while typos stay off; core `Predictor`/`Engine` learned-data snapshot/edit/remove/forget/clear with validation, bucket/n-gram/phrase cleanup, atomic `lekhok-profile.json` save and assist refresh; new 17th Settings panel Learned Data (Words/Phrases/Corrections, search, path/size, inline edit, Remove, Forget, Select all shown / Remove selected, Clear categories/all) and About Developer card (Md. Rabiul Alam, Software Engineer at Islami Bank Bangladesh PLC, Bangladesh; Lekhok/BirdsEye; fixed HTTPS website/GitHub/LinkedIn links opened only by explicit `open_developer_link`, unknown rejected, search-indexed). Gate: desktop 120/5 ignored, npm build + 45 tests, core 187/2 ignored (+155 no-default-features), predict_bench 640 calls p50 0.3291 ms / p95 1.0000 ms, bench PASS (175 samples p50 0.002 / p95 0.005 / p99 0.012 ms; typos/grammar 100%, LID 99.1%), langpacks PASS 100%, ablation PASS 0.0, FFI 12/1+2, IME 23 + release DLL, caret 23/2, Android JVM 29 + debug APK + 3-ABI core rebuild/sync + privacy PASS, fmt PASS. External-app selection popup remains an explicit info notice (unsupported/documented); live named-app UI and installed public artifact checks pending; no workflow Verified |
| 2026-12-16 | v0.1.19-preview published | Release run 49862637589 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.19-preview from commit `482e423` (2026-12-16T17:52:45Z); every downloaded asset matched `SHA256SUMS.txt` (installer `b5b02ea1…` 11,425,191 bytes, portable ZIP `ae3792fb…` 5,430,532 bytes, APK `b9e05c28…` 20,099,671 bytes, standalone EXE `5ed8266d…` 15,742,464 bytes); standalone EXE `--build-info` `0.1.19-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; portable ZIP contains standalone EXE; installed public UI and clean-profile checks pending; no workflow Verified |
| 2026-12-16 | v0.1.19-preview release prep | PR #77 merged (`c9702cc`); version bumped to `0.1.19-preview` (`version_code=119`) across core/desktop/Android manifests/lockfiles/config; Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced + sync PASS; release notes `docs/release-notes/0.1.19-preview.md` added; preview only (no signing secrets, no Verified workflows); tag/publish recorded after release run |
| 2026-12-16 | Offline Dictionary online pack catalog | Settings → Offline Dictionary lists available downloadable packs from `dictionary_catalog` (`lekhok-open-bn-en` 2026.12.16 metadata/license/attribution/source/SHA-256, Download & install / Download update, Release page, progress, Installed badge, Refresh); new `dictionary_download_install` explicit pinned HTTPS download with single-flight, 180 s timeout, 64 MB cap, progress events, exact size + SHA-256 verification, temp cleanup, manifest id/version check, atomic install; `dictionary_open_release` static release URL; manual Install from file kept; no network on typing path; gates desktop 117/5 ignored, npm build + 42 tests, core 184/2 ignored (+152 no-default), bench PASS p95 0.005 ms, FFI 12/1+2, IME 23 + release DLL, caret 23/2, Android JVM 29 + debug APK, privacy/core-sync/fmt PASS; pending live named-app UI click/download check, ≥500 typo benchmark, external-app meaning popup; no workflow Verified |
| 2026-12-16 | v0.1.18-preview published | Release run 49855027120 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.18-preview from commit `84472c1` (2026-12-16T17:11:56Z); every downloaded asset matched `SHA256SUMS.txt` (installer `39468daa…` 11,416,124 bytes, portable ZIP `ec4ba30e…` 5,419,389 bytes, APK `a4dca9e6…` 20,099,671 bytes, standalone EXE `44bb11ed…` 15,732,224 bytes); standalone EXE `--build-info` `0.1.18-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; portable ZIP contains standalone EXE; installed public UI and clean-profile checks pending; no workflow Verified |
| 2026-12-16 | v0.1.18-preview release prep | PR #74 merged (`3962479`); version bumped to `0.1.18-preview` (`version_code=118`) across core/desktop/Android manifests/lockfiles/config; Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced + sync PASS; release notes `docs/release-notes/0.1.18-preview.md` added; preview only (no signing secrets, no Verified workflows); tag/publish recorded after release run |
| 2026-12-16 | Open offline EN↔BN dictionary pack | Built and verified real open-license pack `lekhok-open-bn-en` `2026.12.16` (79,993 entries / 398,000 valid words / 40,000 frequency rows; 20,664,261 bytes; SHA-256 `e58f204c7510c8bc7019420fb998e32f898a814ad642f8f9b525765b32424cfe`) from pinned Kaikki Bengali/English (CC BY-SA 4.0/GFDL), bn-en-dictionary 1.0.2 (CC BY-SA 3.0), CC0 wikidict-en, AOSP English word list (Apache-2.0), wmkeyboard-data Bengali word list/Leipzig counts/Banglish guards (public domain/CC BY 4.0); `scripts/build-open-dictionary-pack.mjs` + compound open-license validation in `build-dictionary-pack.mjs`; core lexicon O(n) bucket build (74,480→517 ms) + first-char/frequency-ranked typo-candidate safety guards; published prerelease https://github.com/rjruet/compilot-release/releases/tag/dictionary-2026.12.16 (asset + SHA256SUMS verified; non-v tag ignored by updater); gates core 184/2 ignored (+152 no-default), desktop 115/5 ignored, npm build + 41 tests, caret 23/2, FFI 12/1+2, IME 23 + release DLL, bench PASS p95 0.015 ms, fmt/privacy PASS, Android 3-ABI core rebuilt + sync PASS, JVM 29, debug APK; pending installed/live named-app UI, ≥500 typo benchmark, BN→BN definitions, external-app meaning popup, instrumented Android run; no workflow Verified |
| 2026-12-16 | v0.1.17-preview published | Release run 49842544865 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.17-preview from commit `fd11355`; every downloaded asset matched `SHA256SUMS.txt` (installer `8ba1c886…` 11,423,939 bytes, portable ZIP `44358e69…` 5,420,447 bytes, APK `cc1a06d1…` 20,099,671 bytes, standalone EXE `74c811c9…` 15,732,224 bytes); standalone EXE `--build-info` `0.1.17-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; portable ZIP contains standalone EXE; installed public UI and clean-profile checks pending; no workflow Verified |
| 2026-12-16 | v0.1.17-preview release prep | PR #71 merged (`fafa64d`); version bumped to `0.1.17-preview` (`version_code=117`) across manifests/lockfiles/Android; Android native libs rebuilt 3 ABIs + core sync PASS; release notes `docs/release-notes/0.1.17-preview.md` added; preview only (no signing secrets, no Verified workflows); tag/publish recorded after release run |
| 2026-12-16 | Typing responsiveness, priority, offline dictionary + meaning shortcut | Input hides stale ghost/chips without blocking work; keyup navigation-only guard; single-flight coalesced predict with stale guards; 70 ms quiet floor, 300 ms local inline, 1800 ms AI inline only after local empty/focus; composition/blur cancellation; rAF scroll, ghost cache; assist/caret-icon loops skip own-process UIA and sleep longer disabled; Tab order typo/learned/dictionary → grammar/punctuation → AI → ghost with in-place remaining-chip shifts; core `lexicon.rs` (lookup + deterministic dictionary typo candidates, tie rejection, guards), desktop `.lekhokdict` loader/verifier + commands, `scripts/build-dictionary-pack.mjs` open-license pack builder, Offline Dictionary settings panel (16th item) with both toggles off by default, `Ctrl+Shift+`` meaning popup local-first then explicit AI fallback; gates core 182/2 ignored, desktop 115/5 ignored, npm build + 37 tests PASS, Android 3-ABI core sync PASS; pending real open dictionary pack, ≥500 typo benchmark, external-app selection popup, live named-app UI, instrumented Android run |
| 2026-12-16 | Structured settings sidebar + global search (frontend-only) | Two-pane Settings dialog: left sidebar search + 15 sections in order (Appearance, Ghost appearance, Writing language, Keyboard shortcuts, Startup & window, Lekhok AI settings, Local AI Model, Cloud AI Model and BYOK, Network & Proxy, Apps accession permission, Update, Ghost activity & diagnostics, Issues, About, Help); right pane shows one moved panel at a time with all original IDs/wiring preserved; global search with grouped highlighted results/navigation/highlight pulse/Ctrl+F/Esc; responsive + reduced motion + existing themes; no `desktop/src-tauri/**` changes; new `settings-layout.test.mjs` + updated `updates.test.mjs`; npm build + 25 tests PASS, desktop 114/5 ignored; live UI check pending |
| 2026-12-16 | v0.1.16-preview published | Release run 49816031946 published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.16-preview from commit `8fbb7e3`; every downloaded asset matched `SHA256SUMS.txt` (installer `9c5314b8…` 11,347,304 bytes, portable ZIP `2de34269…` 5,303,256 bytes, APK `6c5b6a72…` 20,099,671 bytes, standalone EXE `80b26ca1…` 15,362,048 bytes); standalone EXE `--build-info` `0.1.16-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; portable ZIP contains standalone EXE; installed public UI and clean-profile checks pending; no workflow Verified |
| 2026-12-16 | v0.1.16-preview release prep | Feature PR #67 merged (`d7892bf`); version bumped to `0.1.16-preview` (`version_code=116`) across manifests/lockfiles/Android; Android native libs rebuilt 3 ABIs + artifacts synced + sync PASS; release notes `docs/release-notes/0.1.16-preview.md` added; preview only (no signing secrets, no Verified workflow); tag/publish to be recorded after release run |
| 2026-12-16 | v4 corrections/UX slice (commit `56e3073`, CI 49811955023 success) | Inline bracket chips (editor mirror overlay above spans; learned/grammar/typo/AI labels), local-first correction hierarchy with persisted correction memory/recency/pruning, automatic local (180 ms) and opt-in AI (1300 ms idle) grammar/typo, ghost punctuation+space preview/accept parity, structured AI empty-response errors + retry, stable caret popup (`Ctrl+Shift+Space`, `Alt+Down`/`F4`, arrows/Home/End/1–8, Enter Run/Apply, Esc list→popup, Ctrl+C), visible 8,000-char limit, non-editable selection-only Copy-only surfaces, Proofread action/toggle removed, `Ctrl+Shift+G/T`; gates core 179/2 (+147 no-default; predict_bench p50 0.1449 ms / p95 0.1834 ms), bench PASS (175 samples; p95 0.005 ms; typos/grammar 100%; LID 99.1%), desktop 114/5, caret 23/2, FFI 12/1+2 conformance, IME 23, Android libs rebuilt 3 ABIs + sync PASS + debug APK + JVM 29 (UP-TO-DATE), npm build+20 tests, fmt PASS; pending: live named-app checks, per-word external chip anchoring, licensed EN/BN lexicon, DPAPI, instrumented device test, PR merge/release |
| 2026-12-11 | Configurable Suggest now key | New global `forceKey` (default `Ctrl+Alt+G`), Settings capture/reset, collision fallback, immediate local ghost with AI fallback; forced paint passes but Tab after force failed in the installed release (normal auto ghost accepts); hook lifecycle fix open; desktop 64 passed/3 ignored (+2), web build + 3 tests, fmt PASS |
| 2026-12-11 | Inline accept, context, BYOK | Hook ignores force chord and installs before paint; painted offer frozen on accept; per-char injection; corrections excluded from ghost; ghost aligned to caret baseline in host font; whole-field context up to 8k; continuation-only AI prompt/merge; OpenCode Go `deepseek-v4.1-flash` live ~2.1s; UI provider spelling + active-lane gate fixed; desktop 64/3 ignored, web build PASS; installed re-test open |
| 2026-12-11 | Reliable accept + Ctrl+Space | Hook ignores injected keys (accept-key test bypass), AI-only boundary ghosts, empty local slot kept while AI runs, 12 ms/char accept; live AI continuations appended exactly; Ctrl+Space default and registered; desktop 64/3 ignored, core 156/2 ignored; installer data-reset blocker |
| 2026-12-11 | Learning purity + modes | Startup allow-list sync; accepted suggestions skipped by the learner; clean learned words command/button; AI icon 8 px above caret; caret-menu suggestion dropdown (Neutral/Formal/Friendly/Extended/Concise) with paragraph prompt; desktop 69/3 ignored, web build PASS; live clicks/install pending |
| 2026-12-12 | Clipboard accept + learning guard | Long accepts via clipboard with full-format restore; accepted text skipped by app+replacement and 3 s pause; live debug exact text and 727-byte profile; desktop 69/3 ignored; reinstall/installed re-test pending |
| 2026-12-12 | Scintilla accept + AI budget | Scintilla-class targets use Unicode inserters; Notepad++ live debug appended the AI suffix exactly, restored a 48x48 clipboard image and learned no AI words; 400-token AI config migrates to 1,200; core 157/2, desktop 69/3, web build and fmt PASS; installed release pending |
| 2026-12-12 | Installed c930874 evidence | Upgrade preserved settings/AI/profile hashes; installed Ctrl+Space Notepad++ AI accept appended exactly, restored a 48x48 image, learned no AI words; installed clean button backed up 945 bytes and left 727; installed Bangla direct Unicode ghost appended a Bengali sentence exactly; TSF Avro typed `ami ` → `আমি `; combined TSF Bangla ghost, dropdown/icon position and earlier A.1.10 reset remain open |
| 2026-12-12 | Compact bar + auto ghost | 260x54 graphite bar with mic/language/power; installed c930874 produced automatic English and Bangla ghosts in Notepad++ without Ctrl+Space, exact appends, 727-byte profiles and no learned AI suffix; sparkle icon and click-loop fix compile; installed 49a3d04 sparkle click opened the Suggestion menu; Formal selection pending; desktop 69/3, caret 21/1, web build and fmt PASS |
| 2026-12-12 | Installed 49a3d04 release | Release installer kept settings/AI/profile hashes; compact bar, sparkle and caret fix installed; unsigned; live bar/icon UI check pending |
| 2026-12-12 | Public OSS + SignPath prep | Repo made public with root MIT LICENSE, code-signing policy and application notes; SignPath approval not yet requested; no signing key; binaries remain unsigned preview |
| 2026-12-12 | v0.1.4-preview release | Tag/version, Android and Windows build jobs PASS; publish job blocked by missing `RELEASE_REPO_TOKEN`, so published manually with verified `SHA256SUMS.txt`; installer 0.1.4-preview `NotSigned`, preserved settings/AI/profile; tagged-build UI check, signing and token remain open |
| 2026-12-12 | Notepad++ allow-list fix | `desktop_save_settings` dropped app ids containing `+`, silently removing `notepad++` on every save; shared validator now accepts `+`, per-app styles use it, unit tests added; fixed debug build produced a Notepad++ AI ghost and exact Tab append; desktop 71/3 ignored; installed re-test after patch preview pending |
| 2026-12-12 | v0.1.5-preview candidate | Version 0.1.5-preview built as NSIS; installed with settings/AI/profile hashes preserved; Notepad++ painted ` I will share my comments shortly.` and Tab appended it exactly; a real bar-language save kept `notepad++`; desktop 71/3, core 157/2, caret 21/2 ignored; tag and final public-installer check pending |
| 2026-12-12 | v0.1.5-preview release | Tag/version + Android + Windows build jobs PASS; publish job blocked by missing `RELEASE_REPO_TOKEN`; public assets published manually and matched `SHA256SUMS.txt`; installed public installer `0.1.5-preview` preserved data, `NotSigned`, and Notepad++ appended ` Please let me know if you need any changes.` exactly; signing and three Verified workflows remain open |
| 2026-12-12 | Ghost streaming + latency | SSE streaming for OpenAI-compatible endpoints, first-partial offer creation, 256-token/600-char/8 s ghost caps, 250 ms idle delay, shared HTTP agent, and `gpt-6-luna` ghost model; endpoint first token 832 ms vs 2,106 ms before; in-app first token 920–1,403 ms, total 1,204–1,493 ms; caret icon follows caret with busy dots, pinned panel + Ctrl+Shift+Space, theme-aware icon/bar; core 159/2, desktop 72/3; installed check pending |
| 2026-12-12 | v0.1.6-preview release | Tag/version + Android + Windows build jobs PASS; `RELEASE_REPO_TOKEN` configured and workflow run 48980839657 published end to end; public assets matched `SHA256SUMS.txt`; installed public installer `0.1.6-preview` passed caret icon/panel/shortcut checks; installed first paint 2.8–2.9 s, so the 1 s target remains open |
| 2026-12-12 | v0.1.7-preview published | Default-on eligible apps (policy B.1), one app gate, UIA caret-follow, empty-field panel, 28 px icon, build-info probe; release run 48992273548 published installer `3948dd79…`, portable ZIP `72131235…`, APK `49972e1b…`; public assets matched `SHA256SUMS.txt`; installed public build reports `gpt-6-luna`, OpenCode icon/panel PASS; public first token 1,606 ms; 1 s end-to-end target not met; signing and Verified workflows open |
| 2026-12-16 | v0.1.15-preview published | Release run 49774928768 published at https://github.com/rjruet/compilot-release/releases/tag/v0.1.15-preview; every downloaded asset matched `SHA256SUMS.txt` (installer `a31951d1…` 11,266,617 bytes, portable ZIP `56030ef5…` 5,196,379 bytes, APK `f6809700…` 19,804,759 bytes, standalone EXE `6756e4c2…` 15,049,216 bytes); standalone EXE `--build-info` `0.1.15-preview`/`gpt-6-luna`, `NotSigned`; portable ZIP contains the standalone EXE; signing notes `Unsigned preview` / `Debug key (preview only)`; installed public UI and clean-profile checks pending |
| 2026-12-16 | v0.1.15-preview candidate | Local-first fast path (prefix buckets, first observed line paint, word-boundary learning), visible secondary AI streaming with source badges, opt-in AI proofreading exact single-token AI fix chips, metadata-only diagnostics/trace scrub, Notepad++ mid-line Scintilla reading, WhatsApp Web raw-view fallback/Chat classification, expanded typo/contraction coverage, Android native core rebuild; core 172/2 ignored (predict_bench p50 0.1438 / p95 0.1891 ms), bench PASS (175 samples; p50 0.004 / p95 0.008 / p99 0.030 ms, typo/grammar 100%, LID 99.1%), desktop 112/5 ignored, caret 23/2 ignored, FFI 12/1 + 2 conformance, IME 23 + release DLL, mobile 143, Android debug + JVM 29 rerun + instrumented Kotlin compile, npm build + 15 tests, core sync/version `0.1.15-preview`/115 PASS; no installed/named-app live UI acceptance; candidate gate passed, published in the next row |
| 2026-12-16 | v0.1.14-preview published | Release run 49759233639 published at https://github.com/rjruet/compilot-release/releases/tag/v0.1.14-preview; every downloaded asset matched `SHA256SUMS.txt` (installer `75df1409…` 11,232,436 bytes, portable ZIP `30543567…` 5,169,838 bytes, APK `e762f375…` 19,722,839 bytes, standalone EXE `80f30550…` 15,002,112 bytes); standalone EXE `--build-info` `0.1.14-preview`/`gpt-6-luna`, `NotSigned`; portable ZIP contains standalone EXE; installed public UI and clean-profile checks pending |
| 2026-12-16 | v0.1.14-preview candidate | Windows-only local-first learned ghost with AI alternate: learned words/two-char completions and phrase/next-word continuations stay primary; AI appends/updates cycle alternate (streaming partials never overwrite local/fix chips), duplicate/stale refused, AI origin keeps no-learning guard; short-line completion probe without AI; settings copy updated; core 170/2 (predict_bench p50 0.1810 ms / p95 0.3603 ms), bench 10+1 + PASS (p50 0.004 ms / p95 0.009 ms / p99 0.025 ms, langpacks 100%/100%, ablation 0.0), desktop 107/5, caret 23/2, FFI 12+2 (1 ignored), IME 23 + release DLL, mobile 141, Android debug + JVM 29 (rerun) + instrumented compile, web build + 11 npm tests, fmt/sync/version PASS; no installed/named-app live UI acceptance; candidate gate passed, published in the next row |
| 2026-12-16 | v0.1.13-preview published | Release run 49739670651 published at https://github.com/rjruet/compilot-release/releases/tag/v0.1.13-preview; every downloaded asset matched `SHA256SUMS.txt` (installer `c76382e2…` 11,230,980 bytes, portable ZIP `f054352e…` 5,177,923 bytes, APK `2a6b3e1c…` 19,722,839 bytes, standalone EXE `09c3e1c9…` 15,031,808 bytes); standalone EXE `--build-info` `0.1.13-preview`/`gpt-6-luna`, `NotSigned`; portable ZIP contains standalone EXE; installed public UI and clean-profile checks pending |
| 2026-12-16 | v0.1.13-preview candidate | Stable pinned caret popup across transient UIA misses/opening chord auto-repeat; whole focused-field scope up to 8,000 chars (or selection-only) with explicit whole-field Apply via UIA document-range/Scintilla/ValuePattern after fresh validation, stale/sensitive refusal, animation/result presentation; native caret icon animated busy-dot timer for ghosts, shortcuts and popup Run with busy guard; core 170/2 (predict_bench p50 0.2005 ms / p95 0.4235 ms), bench 10+1 + PASS (p50 0.005 ms / p95 0.019 ms / p99 0.050 ms, langpacks 100%/100%, ablation 0.0), desktop 104/5, caret 23/2, FFI 12+2 (1 ignored), IME 23 + release DLL, mobile 141, Android debug + JVM 29 (rerun) + instrumented compile, web build + 11 npm tests, fmt/sync/version PASS; headless Chrome 368×436 no overflow; no installed/named-app live UI acceptance; candidate gate passed, published in the next row |
| 2026-12-15 | v0.1.12-preview published | Release run 49451561958 published at https://github.com/rjruet/compilot-release/releases/tag/v0.1.12-preview; every downloaded asset matched `SHA256SUMS.txt` (installer `d3b90d08…` 11,222,436 bytes, portable ZIP `b42475ce…` 5,142,459 bytes, APK `0b340af0…` 19,722,839 bytes, standalone EXE `cc2cd7d3…` 14,920,192 bytes); standalone EXE `--build-info` `0.1.12-preview`/`gpt-6-luna`, `NotSigned`; portable ZIP contains standalone EXE; both live updater probes passed again against published v0.1.12-preview feed/assets (3.3 s); installed public UI and clean-profile checks pending |
| 2026-12-15 | v0.1.12-preview candidate | Themed 368×436 caret popup for dark/light/colorful; Tab accept caret landing (editor focus/selection plus UIA-verified End once when inserted text sits after an unmoved caret); Settings → Updates **Update now**, opt-in **Auto-update: Off/On**, and automatic non-activating update notice from public Atom feed; HTTPS standalone EXE download, SHA-256 match against SHA256SUMS.txt, PowerShell replace-and-restart helper; core 170/2 (predict_bench p95 0.373 ms), desktop 101/5, caret 22/2, FFI 12+2 (1 ignored), IME 23, mobile 141, bench PASS (p95 0.009 ms, langpacks 100%, ablation 0.0), Android debug + JVM 29 + instrumented compile, web build + 10 npm tests, fmt/sync/version PASS; live ignored feed parse + 14,824,448-byte EXE SHA-256 download PASS; no installed/named-app live UI acceptance; candidate gate passed, published in the next row |
| 2026-12-15 | v0.1.11-preview candidate | Desktop-only caret popup preview/Apply/Copy, custom 9-action picker (incl. Summarize/Expand/Proofread), first-class selection surface and stale-target refusal; local-first correction/fix-chip preservation with AI origin guard; incremental word/phrase and accepted-local-suggestion learning with full-line secret/link/card/identifier and accepted-line guards; icon grace/backoff/deadband/bounds-cache/8 px drag threshold; core 170/2 (predict_bench p95 0.733 ms), desktop 93/3, caret 22/2, FFI 12+2 (1 ignored), IME 23, mobile 141, bench PASS (p95 0.015 ms, langpacks 100%, ablation 0.0), Android debug + JVM 29 + instrumented compile, web build + 3 tests, fmt/sync/version PASS; no new live UI acceptance (Chrome/WhatsApp/OpenCode selection/Apply/Copy/Summarize/Expand pending; Word/Excel untested); public release run 49442125520 published and every asset matched `SHA256SUMS.txt` (standalone EXE `3ddb4860…` `--build-info` `0.1.11-preview`/`gpt-6-luna`, `NotSigned`); clean-profile install/installed UI pending |
| 2026-12-14 | v0.1.10-preview candidate | Sign-first UniBijoy composer fix (reported **ভালবািস হেয়ছে** → **ভালবাসি হয়েছে**), historical UniBijoy Old with AltGr, three-board floating-bar/Settings picker, `Ctrl+Alt+B` cycle, schema-3 migration, Android core rebuilt; core 170/2, desktop 84/3, caret 21/2, FFI 12+2, IME 23, mobile 141, bench PASS, Android debug + 29 JVM, web/fmt/sync PASS; installed EXE `1CB01D26…`/installer `C0BA39EB…` migrated, produced expected text in a DevTools UI check, and registered `Ctrl+Alt+B` (physical chord unverified); public release 49198992568 published and matched checksums, installed public EXE `7BD6C18A…` rechecked; public TSF hook hung (IME DLL `BF9ABAEF…`, clean reinstall pending); five-device instrumented pending |
| 2026-12-14 | v0.1.9-preview candidate | Manual proxy (off by default), proxy-aware agent, Test proxy/AI, issue toast/list, settings window clamp/compact; local gate PASS; installed window 1136×711 in 1366×720, proxy default false, toast window created; stored proxy unreachable and AI returned empty messages; public pending |
| 2026-12-12 | v0.1.8-preview published | Continuation-only ghost, empty/partial stream recovery, capability-based surface gate, pinned panel, faster pacing; local gate PASS; installed panel pin PASS; Notepad `Hello ` ghost 1,182 ms first paint / 827 ms first token; local 0.6B >9 s on this CPU; public assets pending |
| 2026-12-11 | Installed release smoke | CI `main` `1a53074` installer 11,095,646 bytes (SHA-256 `7B65A683...`) installed; installed desktop 14,486,528 bytes (SHA-256 `2D3F9BFD...`) passed Notepad Tier 0; installed TSF 597,504 bytes (SHA-256 `94CC8642...`) passed Avro/Bijoy in a fresh process. No PFX; W1/W2 remain Partial |
| 2026-12-11 | Windows live app matrix | Local debug build from `33a1600` plus Pane/Group fallback and Esc suppression. Notepad 11.2609.11.0, Notepad++ 8.6.2, Chrome 158, Gmail compose, Edge 158: ghost/Tab/Esc/stale pass; Notepad suffix accept and Ctrl+Z restore pass. WPS (Group, no TextPattern), VS Code (Code blocked by privacy), Word 2007 32-bit (`_WwG`, no TextPattern) unsupported. Installed TSF `6D6A463A...735A7E`; Avro/Bijoy pass in Notepad and Avro passes in a Chrome textarea; TSF English candidate unseeded; no PFX. No workflow Verified; W1/W2 remain Partial |
| 2026-11-21 | Old plan baseline | 73 core + 11 desktop passing; no Git repository |
| 2026-11-22 | Plan rebuild | Verdict-led v2; old Phase 1–5 numbering retired |
| 2026-11-22 | Recorded baseline | 114 core, 16 desktop, 9 IME, 12 FFI unit + 1 conformance, 9 bench, 97 mobile; bench PASS; workflows Untested |
| 2026-11-22 | Phase 0 | Partial: harness, reproducibility, conformance, LID/code-switch, 20 synthetic domain slices, cold-start/memory, and competitor scorecard exist; licensed corpora and UI-paint/battery traces blocked |
| 2026-11-22 | Phase 1 | Complete: one core, Kotlin predictor deleted, profile v3, crash isolation, 10k CI + 100k hosted nightly, five-class Android matrix, 23-case golden parity |
| 2026-11-22 | Conformance slice | Reproducibility fingerprint (9 bench tests), 23-case snapshot replayed through UniFFI and Android, `sync-conformance.ps1`, `nightly.yml` 100k job |
| 2026-11-22 | Phase 0 lab | LID 40 cases / 117 tokens at 99.1%, mixed 14/14; 20 domains / 60 cases; cold p50 0.560 / p95 0.643 ms; RSS 4.8 MB; scorecard added |
| 2026-11-22 | Preview v0.1.1 | Published prerelease on `rjruet/compilot-release`; checksums, Android clean install/uninstall, Windows app install/uninstall, and previous-preview rollback hash verified. Unsigned Windows + debug Android; stable not released |
| 2026-11-22 | Phase 2 | Partial: runtime trait, budget, no-op reranker, and shadow comparison exist; backends, Tier 1, and model manager missing |
| 2026-12-04 | Android core sync guard | `scripts/check-android-core-sync.mjs` + `android/core-artifacts.json` + CI job `android-core-sync`: fails when `core`/`core-ffi` sources, the Kotlin bindings, or any `.so` hash move without a rebuild; CI also regenerates bindings and diffs them |
| 2026-12-04 | Android core sync guard fix | After `d696dab` added `license = "MIT"` to `core-ffi/Cargo.toml`, CI failed on the changed fingerprint as designed; rebuilding all three ABIs and the bindings at that commit produced byte-identical files, so the fingerprint was re-recorded with `core-ffi/Cargo.lock` added to the hashed inputs and the five-class evidence left unchanged |
| 2026-12-04 | Android full corpus | `FullCorpusInstrumentedTest` 1/1 on all five classes (API 26, API 30, API 34 phone, API 34 tablet, API 34 low-RAM 990 MB) after rebuilding the checked-in `.so` files and regenerating the stale Kotlin bindings; Phase 1 device parity closed |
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
| 2026-11-24 | Windows revision | Completed Windows slice recorded in this revision; Phases 2/3/5 and A4/A5 advance to Partial (runtime/evidence), but no phase exit or workflow verification is claimed |
| 2026-11-24 | Bijoy Classic Unicode TSF | Persisted `unibijoy` now uses Bijoy Classic Unicode with unchanged GUID. Notepad codepoints কি/কো/আ/ক্ত, pre-base vowels, `g`, conjuncts/reph/phalas, exact Backspace, no AltGr, Avro and English passthrough pass. Word/Gmail/32-bit/elevated/secure desktop unverified |
| 2026-11-24 | TSF artifact repair | Installed/staged release DLL SHA-256 `A7928D76D0C5ACF4A8F5E02CF059A36384756FEBC9D545C5BA66DCAC4A0D542D`; English profile code present; `status.ps1` corrected; bundle verifier rejects stale payload. Signed/clean-profile proof still missing |
| 2026-11-24 | OpenCode Zen/Go | One provider, separate lane URLs/models, shared key, schema-2 migration, official endpoints, `x-opencode-session`, User-Agent. Public discovery passed (Zen 108, Go 37). Live authenticated inference unverified: no user key |
| 2026-11-24 | Windows local model | `.lekhokmodel` import/store/select/remove plus bundled llama.cpp v1.0.0 (`b1b770d`) x64; real English/Bengali smoke passed in 184.68 s. UI/RSS/battery/ARM64/signatures/quality corpus open |
| 2026-11-24 | Caret AI icon | Native non-activating overlay; 21 tests + native window contract pass; live Notepad visibility/focus/click pass. Full app matrix and sensitive-field UI open |
| 2026-12-04 | Ghost parity settings | Desktop: rebindable accept/next-word/dismiss keys, opacity/bold/7 color-blind palettes, short/medium/long length, instant/balanced/on-pause model timing, incognito, and local-pack vs remote ghost model source. Desktop 35 tests pass (+3), web build + 3 tests pass. No named-app UI verification; see `gaps.md` Appendix F |
| 2026-12-07 | Desktop caret menu | Non-activating caret menu opens from the icon without a selection; eight rewrite/continuation modes, Run, shimmer, local/cloud routing and normal ghost/fix result; disabled apps and sensitive fields refused. Desktop 54 tests pass (+1), web build and fmt pass. Live focus/caret, clipboard fallback and panel Enter/Esc remain open |
| 2026-12-10 | Docs truth pass | Reconciled `implementation-status.md`, `architecture.md`, `competitor-scorecard.md`, `mvp-scope.md`, `assistant-pending-tasks.md`, `gaps.md` and this plan with the merged model-runtime slices through #27. Removed the stale "no catalog/GPU/streaming/window context" claims; recorded the Vulkan bundle/measurement and caret-menu clipboard items as the current slice. Docs-only: no test count or compatibility row changed |
| 2026-12-10 | Desktop Vulkan runtime | Bundled the pinned `b1b770d` Windows Vulkan asset (upstream `b12359`), added `scripts/fetch-windows-llama-vulkan.ps1`, accepted both runtime layouts, registered plugins through ggml, and surfaced `gpuActive`. Measured CPU vs Intel UHD 630: warm first token 62 vs 88 ms, 16.0 vs 11.6 tok/s; live no-Vulkan fallback passed. Fixed per-call model re-extraction (cache hashed once per session). Installer verifier PASS (11,091,012 bytes, SHA-256 `1F1A9708…6DEA7D`). Desktop 60 passed/3 ignored; core 156/2; mobile 132; IME 23; FFI 12+2/1; bench PASS; Android debug + privacy PASS. No workflow Verified |
| 2026-12-11 | Desktop caret menu clipboard/keys | Opt-in clipboard fallback (empty field only, 4,000-char bound, privacy guards), Enter/Esc through a temporary menu-only hook, stale-result generation guard, and app-switch dismissal. Desktop 62 passed/3 ignored (+2); web build + 3 tests; fmt PASS; installer verifier PASS (11,083,492 bytes, SHA-256 `2B4D3FC5…444E5E`). No named-app UI check; no workflow Verified |
| 2026-12-11 | Local-model memory | Perf probe reports working set and peak. Qwen3 0.6B Q8_0: 1,125 MB CPU / 1,679 MB Vulkan loaded; peak 1,126 / 1,756 MB; 8 MB / 243 MB retained after unload. The 250 MB Tier 1 ceiling is not met; battery remains open. Trace `bench/traces/local-model-2026-12-11.json`; desktop 62 passed/3 ignored; fmt PASS. No workflow Verified |
| 2026-12-07 | Desktop ghost metrics | Session counters for ghosts shown/accepted/word-accepted/dismissed, per-app shown/accepted, model started/completed/cancelled/failed and first-token p50/p95 over the last 128 local samples; Settings shows Refresh/Reset. Desktop 53 tests pass (+1), web build and fmt pass. Real ghost session and persisted daily stats remain open |
| 2026-12-07 | Desktop per-app tone | Settings → Apps adds a Neutral/Professional/Friendly/Concise/Warm/Direct tone per app; only non-neutral entries are stored (normalised id, whitelist, cap 64) and one tone line is appended to the ghost instruction. Desktop 52 tests pass (+1), web build and fmt pass. Real model tone check remains unrun |
| 2026-12-07 | Desktop GPU plumbing | Default-off “Use GPU when available”; prefers a Vulkan llama.cpp directory only when `ggml-vulkan.dll` exists, passes `n_gpu_layers=999`, retries 0 layers on load failure, and reports CPU/Vulkan/fallback. Desktop 51 tests pass (+1), web build and fmt pass. Vulkan runtime packaging, GPU measurement and no-Vulkan fallback remain unverified |
| 2026-12-07 | Desktop window context | Opt-in visible UIA range text (focused control only), cap 1,200 chars, ~900 ms cache, read-only prompt reference, exact Settings preview, incognito/sensitive/disabled exclusions, included in the AI key and stale check. Desktop 50 tests pass (+1), web build and fmt pass. Live reply-thread, preview and exclusion checks remain unrun |
| 2026-12-07 | Desktop model cache | KV cache keeps the shared prompt token prefix, removes the stale suffix, re-decodes the last shared token for correct logits and decodes only the new text; missing `llama_memory_seq_rm` falls back to a full clear. Context raised 2,048→4,096, prompt cap 3,800. Desktop 49 tests pass (+1), fmt passes. Real model cache hit, prefill timing and cancel-during-prefill remain unmeasured |
| 2026-12-07 | Desktop streaming ghost | Local llama.cpp generation streams token pieces through a callback; the ghost repaints merged partials at ≤70 ms and replaces them with the final answer. A shared cancel flag is set on field change, hide, pause, accept and app switch and checked during prefill/decode. Desktop 48 tests pass (+1), fmt passes. Real streaming/cancel/partial-accept runs and first-token latency remain unmeasured |
| 2026-12-06 | Desktop model catalog | Curated Qwen3 0.6B/1.7B/4B and Qwen2.5 1.5B entries with exact bytes/SHA-256, RAM recommendation, streamed download with 3× disk gate, verification and install through the existing `.lekhokmodel` verifier; UI shows recommended/install/use. Desktop 47 tests pass (+3), web build and fmt pass. Real download, UI click path and inference remain unrun |
| 2026-12-05 | Docs reconciliation | Reconciled `gaps.md`, `docs/mvp-scope.md`, `docs/competitor-scorecard.md`, `docs/architecture.md`, `docs/assistant-pending-tasks.md`, `implementation-plan.md` and `docs/implementation-status.md` with PR #15/#16/#17. Recorded counts core 156/2 ignored, desktop 44/1 ignored, npm 3; no workflow Verified. Added competitor model claims with confidence labels (TypeSeer Gemma 4 E2B/E4B; Typeahead Gemma/Qwen families; Foretype tiers plus namesake Qwen3/Gemma; Lightkey non-generative engine). |
| 2026-12-04 | Desktop assist learning | Opt-in (default off) learning of finished sentences from enabled Write-anywhere apps into the local profile; only new appended sentences of 4–60 words/≤300 chars; incognito, sensitive fields, disabled apps, links, emails, card runs and long tokens excluded; same sentence deduped; review/forget via the editor. Desktop 44 tests pass (+2), web build and 3 tests pass. Live learning check and encrypted profile remain open |
| 2026-12-04 | Desktop app coverage | Desktop shell now enforces an explicit Write-anywhere allow-list (unknown apps silent; engine veto still wins), lists apps seen in focus by id/name only (capped 64) in Settings, and enables/disables any app without a code change. Caret icon keeps the veto-list policy. Desktop 42 tests pass (+1), web build and 3 tests pass; live discovery check open |
| 2026-12-04 | Ghost inline parity slice | Ranked alternatives (best three, Alt+→ cycle, `1/3` badge), modifier chords for accept/word/dismiss/cycle with collision fallback, Settings English/Bengali lock sent to the ghost, caret-unknown suppression, length setting now shapes the model prompt, and one busy-retry for the local pack. Desktop 41 tests pass (+4), web build and fmt pass. No named-app UI verification; see `gaps.md` Appendix F |
| 2026-12-04 | Ghost font and PII | The ghost reads host font family/weight/italic/underline and point size from UIA, sanitises them for CSS, and falls back to the caret box; prose carrying a link, email, 13+ digit run or 32+ char opaque token blocks the model pass while Tier 0 continues. Desktop 37 tests pass (+2); live UI check open; see `gaps.md` Appendix F |
| 2026-11-24 | Final gates | Core 158/2 ignored; mobile 134; desktop 32/1 ignored plus real-model ignored test separately; IME 23; caret 21; FFI 12+2; npm 3; Android debug build; bench PASS p95 0.779 ms; fmt/parse pass |
| 2026-11-25 | Seed dictionaries removed | COMMON_WORDS, EXTRA_WORDS, BENGALI_WORDS, SEED_LINES and merge_seed() deleted from core/src/predictor.rs; core 156/2 ignored; core-ffi 12+2; desktop 32/1; windows-ime 23; mobile 132; bench PASS with next-word floors reset to 0; fmt pass |
| 2026-11-24 | Installer bundle | Unsigned NSIS preview 4,943,136 bytes, SHA-256 `7991E8440D894E14D1775BDE2C6994F58894912DEDD2D3F65F40BF6EF50957EC`; TSF bundle verifier PASS; llama.cpp DLLs/license/source present; clean-profile install unverified |
| 2026-11-24 | Release gate | Not met: zero Verified workflows; no publisher signatures, live authenticated BYOK, or clean-profile install claim |
| 2026-12-04 | Gate 1 automatable gate | Core 156/2 ignored; mobile 132; desktop 37/1 ignored; IME 23 + release build; caret 21 + native contract passed; FFI 12+2/1; npm build + 3 tests; Android debug build (JDK 21); all fmt and PowerShell parse checks pass; bench PASS at 175 samples, p95 0.005 ms, but next-word top-1 0.0% because seed removal reset the floors; TSF bundle verifier PASS (installer SHA-256 `A6267E43…7453`); Android privacy PASS. **Code/build gate only — no workflow Verified.** |
| 2026-12-04 | Gate 1 manual items | Still blocking: clean-profile TSF install/uninstall/rollback, Notepad/Gmail/Word ten checks, direct-Bengali host matrix, live TSF English candidate UI, caret-icon app/password matrix, authenticated BYOK Zen/Go, Phase 2 runtime gates, licensed corpora, release signing, manual WCAG 2.2 AA audit. These need the user's VM, apps, devices, or keys and were not run. The Android full-corpus item and the automated assurance gates (`cargo-deny`, SBOM, contrast, reproducible build) are closed (see rows below and `gaps.md` Appendix G.4). |
| 2026-12-04 | Accuracy baseline reconciled | The 2026-11-25 seed removal voided every next-word metric: the 2026-12-04 run measures `next`/`heldout`/`english` all at top-1 0.0%, top-3 0.0%, MRR 0.000, with `bench/thresholds.json` nextTop1/nextTop3/nextMrr/keystrokeSavings/heldoutTop1/englishTop1/englishTop3 all `0.0`. `bench --check` PASS is therefore a crash/determinism result, not an accuracy result. Plan, `bench/README.md`, and the Phase 2 targets were corrected to state the 7.5% held-out / 96.6% English figures as the pre-removal reference rather than current state, and the Phase 2 exit gate now requires naming which baseline it is claimed against. No test, code, or threshold was changed. |
| 2026-12-04 | Assurance gates | `cargo deny check` (0.22.3) PASS on `core`, `core-ffi`, `bench`, `desktop/src-tauri`, `windows-ime` after `url` 2.5.8→2.5.9 (RUSTSEC-2026-0592), `cookie` 0.18.2→0.18.3 (RUSTSEC-2026-0594) and `zip` 2.6.1→9.9.0 (six RUSTSEC IDs, one call-site change in `local_model.rs`); `CDLA-Permissive-2.0` and `allow-wildcard-paths` added to `deny.toml`; `license`/`publish` metadata added to three crates; `scripts/audit.ps1` fixed for cargo-deny ≥ 0.22. SBOM review PASS: 781 components, 532 unique, 5/5 manifests, 0 unlicensed, 0 outside allow-list. Automated WCAG contrast PASS: 87 pairs across three themes, 0 below threshold, 6 border pairs for manual 1.4.11 judgement; three tokens corrected. Reproducible build PASS: two clean builds of `lekhok_ime.dll` byte-identical, SHA-256 `41E9B6B8…C63068F6C9`, after `-C link-arg=/Brepro`. **Assurance only — no workflow Verified.** Manual WCAG 2.2 AA audit remains open. |

*Update this log after every phase gate. A passing build is not a compatibility result.*

| 2026-12-24 | v0.1.36-preview dedicated keyboard shortcut catalog/table + conflict Force override | Added canonical `shortcuts.rs` catalog/registry, migration/backup sync, conflict warning + persisted Force override, hard-reserved/soft-app checks, global handler by action ID, visible-hook global pass-through atomics, editor/settings key dispatch, dedicated Settings left-category/right searchable table UI with recorder/reset. Gate: core 216/2 ignored + predict_bench 640/210/0 (p50 0.4356/p95 0.9508/mean 0.4702 ms), mobile 163, desktop Rust 228/5 ignored, npm build +117 tests, bench 10+1 + --check PASS (p50 0.003/p95 0.006/p99 0.024 ms), langpacks 100/100, ablation 0.0, FFI 12/1+2, IME 23 + release DLL, caret 23/2 ignored, Android 3-ABI sync 0.1.36-preview + fresh 33 JVM + assembleDebug/AndroidTest SUCCESSFUL (JDK21, APK 18,906,041 bytes) + privacy PASS, contrast 174/0/12, fmt PASS, verify-version 0.1.36-preview/136, debug exe 29,342,720 bytes. Live named-app shortcut table/Force/restart checks pending; caret-menu navigation keys fixed; no workflow Verified; preview only |
| 2026-12-24 | Hook order + embedded WebView2 + Chrome NBSP + context privacy fixes | `show_offers_with_check` commits offer before installing visible hook; WinUI host Pane resolves focused child WebView2 Edit with strict foreground-child ownership, no cross-page context/whole-field reads; U+00A0 came from Chrome contenteditable word end; lower-case hex digest allowed in local context while secret gates stay strict elsewhere; opted-out apps skip UIA reads/polling; Android 3-ABI core resynced. Evidence: core 218/2 ignored, mobile 165, predict_bench 640/210/0 (p50 0.1468/p95 0.2256/mean 0.1363 ms), desktop Rust 229/5 ignored, npm build +118 tests, bench 10+1 + --check PASS (175 samples p50 0.004/p95 0.008/p99 0.015 ms; LID 99.1%), langpacks 20/60 100/100, ablation +0.0, FFI 12/1+2, IME 23 + release DLL, caret 23/2 ignored, Android 3-ABI sync `648da4b7...` + fresh 33 JVM + assembleDebug/AndroidTest SUCCESSFUL (JDK21, APK 18,922,425 bytes SHA-256 `4419c0f9...d270399`) + privacy PASS, fmt PASS, verify-version 0.1.36-preview/136, debug exe 29,374,464 bytes. Live debug: WhatsApp desktop offer+Tab accept restored draft hash; Chrome `role=textbox` NBSP offer+Tab accept; Notepad++ English hash context no longer blocked; OpenCode hook accepts. Limits: Google Docs/Sheets/Slides canvas UIA unsupported; Google Keep/Sheets live UI unverified; Android five-device FullCorpusInstrumentedTest pending; no version bump/tag; no workflow Verified |
| 2026-12-24 | v0.1.37-preview release prep | Bumped all manifests/Cargo lockfiles to `0.1.37-preview` (`version_code=137`), rebuilt/synced Android 3-ABI core (`be9e5491...`), added `docs/release-notes/0.1.37-preview.md` and README fix summary. Post-bump gate: core 218/2 ignored, mobile 165, predict_bench 640/210/0 (p50 0.1458/p95 0.1848/mean 0.1260 ms), desktop Rust 229/5 ignored, npm build +118 tests, bench 10+1 + --check PASS (p50 0.002/p95 0.004/p99 0.013 ms; LID 99.1%, typos/grammar 100%), langpacks 20/60 100/100, ablation +0.0, FFI 12/1+2, IME 23 + release DLL, caret 23/2 ignored, contrast 174/0/12 PASS, fmt PASS, verify-version 0.1.37-preview/137, Android fresh 33 JVM + assembleDebug/AndroidTest SUCCESSFUL (JDK21, APK 18,922,429 bytes SHA-256 `830695ce...6fde5`) + privacy PASS. Preview only; no workflow Verified; Google Docs/Sheets/Slides canvas UIA unsupported |
| 2026-12-24 | v0.1.37-preview published | Annotated tag `v0.1.37-preview` from merge `2bcd771` (PR #137); release run `51498615885` succeeded; public pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.37-preview; 7 assets matched `SHA256SUMS.txt` (installer 12,001,398 bytes SHA-256 `23b4bca6...b5ca97` NotSigned; portable ZIP 6,394,893 bytes `eaef4490...4b0f64`; APK 20,151,217 bytes `bcaded24...f814e`; standalone EXE 18,591,744 bytes `8da2fa0d...8cbfe` build-info 0.1.37-preview/gpt-6-luna/builtin/embedded NotSigned; signing notes unchanged). Preview only; no workflow Verified; stable release blocked by signing/unverified workflows |
| 2026-12-27 | Microsoft Word 2007 legacy COM ghost reader (Partial) | New `legacy_word.rs` read-only Word 2007 COM fallback on isolated 80 ms worker/70 ms cache for `winword`+`_WwG` UIA miss; version 12.0/OpusApp/caption/read-only/protection/main-text collapsed selection gates; bounded line/suffix/context + GetPoint caret rect; no writes/hooks/OCR/network/text logs; existing paths unchanged. Live Word 2007 temp-doc offer+Tab accept (result len 44, existing Document1 hash unchanged, foreground restored) and mid-line chars=15 after=8 suffix read; Document1 live offer observed. Gate: desktop Rust 234/5 ignored, npm build +119 tests, core 218/2 ignored, mobile 165, bench --check PASS p50 0.005/p95 0.009/p99 0.017 ms, FFI 12/1+2, IME 23, fmt PASS six, Android privacy PASS. Remaining Word checks/Excel/PowerPoint 2007/Docs/Sheets/Slides canvas unsupported; no version bump/tag/release; no workflow Verified |
| 2026-12-27 | AI ghost fallback + Word 2007 icon/menu (Partial) | `assist.rs` ordered ghost model chain (configured Go model then gpt-6-luna fallback), 512-token/5 s budget, per-model 60 s cooldown on TokenLimit/Empty instead of 30-minute pause, auth/quota all-candidate block, success clears block; `legacy_word.rs` adds metadata-only icon metadata (no text read), explicit selection read, validated COM whole-field selection for menu Apply; wired via `read_caret_surface`, `read_selection_field`, `apply_whole_field`. Live Word 2007: auto AI ghost `source=ai` + Tab accept 41→93 chars; icon visible/hidden Protected/visible Unprotected; whole-field menu Apply via clipboard 47 chars; selection menu scope=selection chars=4; temp docs closed, Document1 hash unchanged. Gate: desktop Rust 236/5 ignored, npm build +119, core 218/2 ignored, mobile 165, predict_bench 640/210/0 (p50 0.1433/p95 0.1852/mean 0.1258 ms), bench --check PASS (p50 0.004/p95 0.008/p99 0.017 ms), FFI 12/1+2, IME 23, caret 23/1 ignored, fmt PASS six, verify-version 0.1.37-preview, Android privacy PASS. Remaining Word matrix pending; canvas/elevated unsupported; no bump/tag/release; no workflow Verified |
| 2026-12-27 | v0.1.38-preview release prep | Bumped manifests/five Cargo lockfiles to `0.1.38-preview` (version_code 138); rebuilt/synced Android 3-ABI core (`96329a4b...`); added release notes + README update. Post-bump gate: core 218/2 ignored, mobile 165, predict_bench 640/210/0 (p50 0.1455/p95 0.1900/mean 0.1272 ms), desktop Rust 236/5 ignored, npm build +119 tests, bench --check PASS (175 samples p50 0.004/p95 0.009/p99 0.020 ms; LID 99.1%, typos/grammar 100%), FFI 12/1+2, IME 23, caret 23/1 ignored, fmt PASS six, verify-version 0.1.38-preview/138, Android fresh 33 JVM / 0 failures + assembleDebug/AndroidTest BUILD SUCCESSFUL (JDK21, debug APK 18,922,425 bytes SHA-256 `e5fcdac1...c3c8b3`) + sync/privacy PASS. Preview only; no workflow Verified; Word remaining matrix/canvas limits unchanged |
| 2026-12-27 | v0.1.38-preview published | Annotated tag `v0.1.38-preview` from merge `de37044` (PR #141); release run `52050225299` succeeded; public pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.38-preview (2026-12-27T03:32:51Z); 7 assets matched `SHA256SUMS.txt` (installer 12,014,022 bytes SHA-256 `e2fca964...cf230f` NotSigned; portable ZIP 6,399,054 bytes `868d11de...639fa8a`; APK 20,151,217 bytes `851614ce...efa924d`; standalone EXE 18,545,152 bytes `7a16f914...f97f792` build-info `0.1.38-preview`/`gpt-6-luna`/builtin/embedded NotSigned; signing notes unchanged). Preview only; no workflow Verified; stable release blocked by signing/unverified workflows |
| 2026-12-28 | Instant smooth busy dots + proofread busy guard + opt-in parallel proofread + window-context AI stability | Native icon starts logical busy at request begin, morphs over 100 ms with 180 ms minimum dwell and continuous back-to-back busy; `assist.rs` guards ghost/proofread at request start, adds fast cancellable 512-token/5 s proofread lane on the ghost model chain, excludes `window_context` from automatic ghost/proofread and stops page-repaint cancellations/idle poisoning; opt-in `assistParallelProofread` (default off) merges local fixes primary and drops overlapping AI spans externally and in editor. Gate: core 218/2 ignored, mobile 165, predict_bench 640/210/0 (p50 0.1801/p95 0.4773/mean 0.2239 ms), desktop Rust 240/5 ignored, npm build + 120 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.012 ms; typos/grammar 100%, LID 99.1%), langpacks/ablation PASS, FFI 12/1+2, IME 23, caret 25 passed + ignored integration/doctest, fmt PASS six, verify-version 0.1.38-preview/138, Android sync/privacy PASS. Live Notepad debug smoke: bounded proofread done ~1009/1127 ms with busy on/off, cancellation on edit, ghost completed while window context kept changing. No version bump/tag/release; Word 2007/canvas/Android five-device/visual morph checks and all Verified workflows remain pending |
| 2026-12-28 | v0.1.39-preview release prep | PR #143 merged (`b0335c4`) after CI runs `52210568549`/`52210529330` green. Bumped manifests/five Cargo lockfiles to `0.1.39-preview` (version_code 139); rebuilt/synced Android 3-ABI core (`source_sha256=6e3ad139...`; arm64 `38430d42...`, armeabi-v7a `26c5d149...`, x86_64 `9c36c2b3...`); added release notes and README section. Post-bump gate: core 218/2 ignored, mobile 165, predict_bench 640/210/0 (p50 0.1841/p95 0.3695/mean 0.1897 ms), desktop Rust 240/5 ignored, npm build + 120 tests, bench 10+1 + `--check` PASS (final quiet 175 samples p50 0.002/p95 0.004/p99 0.009 ms; typos/grammar 100%, LID 99.1%), langpacks/ablation PASS, FFI 12/1+2, IME 23 + release DLL, caret 25 passed + ignored integration/doctest, fmt PASS six, verify-version 0.1.39-preview/139, Android fresh 33 JVM/0 failures + assembleDebug/AndroidTest BUILD SUCCESSFUL (JDK21, APK 18,922,425 bytes SHA-256 `7fd4d716...`) + sync/privacy PASS. Preview only; no workflow Verified; tag/publication pending |
| 2026-12-28 | v0.1.39-preview published | Annotated tag `v0.1.39-preview` from merge `9309821` (PR #144); release run `52213016819` succeeded; public pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.39-preview (2026-12-28T03:03:23Z); 7 assets matched `SHA256SUMS.txt` (installer 12,020,873 bytes SHA-256 `6386ef23...f31daea` NotSigned; portable ZIP 6,414,723 bytes SHA-256 `79b8a71e...65fbe`; APK 20,151,217 bytes SHA-256 `2252fcd6...ed2806`; standalone EXE 18,595,840 bytes SHA-256 `4026f660...b0ebdb0` build-info 0.1.39-preview/gpt-6-luna/builtin/embedded NotSigned; signing notes unchanged). Preview only; no workflow Verified; stable release blocked by signing/unverified workflows |
| 2026-12-31 | Correction-aware fast AI suggestions (Partial) | OS ghost switches automatic AI to one `AiAction::Assist` request (cloud/local prompt parity); `core::ai::split_assist` + `analyze_assist` split the answer into span-scoped single-token same-script fixes (<=4, <=40 chars; rewrite/token-split/script/all-token guards) and a continuation cached under the corrected line fingerprint (never previewed on uncorrected text); AI fix chips non-overlapping, local fixes primary; editor adds `inline_ai_assist` on the focused tail (<=320 chars, 600 ms idle), aligns chips at full-editor positions, AI continuation ghost only with no local suggestion/chips and editor matching corrected text, Tab appends exact preview; legacy standalone `maybe_proofread` lane no longer scheduled; sized budgets `ghost_token_budget`/`proofread_token_budget`, local warm idle 250/400/900 ms, legacy proofread idle 350 ms / interval 600 ms; opt-in parallel pass runs combined Assist beside local fixes on background threads (typing cancels/stale-drops, never blocks keys). Gate (local code/build only): core 222/2 ignored, desktop Rust 246/5 ignored, npm build + 121 tests PASS; no live BYOK/local-model latency measured (no local pack installed), no named-app UI check; no version bump/tag/release; no workflow Verified. |
| 2026-12-31 | Live BYOK check + cloud token-budget and accept hardening (Partial) | Live OpenCode Go `deepseek-v4.1-flash-fast` check showed a 63-token ghost budget returned empty TokenLimit answers from `deepseek-v4.1-flash-fast` and `gpt-6-luna`; cloud ghost/proofread restored to the 512-token ceilings (local packs keep `ghost_token_budget`/`proofread_token_budget`). Accept rewrite now deletes in UIA-verified 3-key chunks (`delete_for_accept`/`delete_progress`) and pauses assist polling during the rewrite (`ACCEPTING`/`AcceptingGuard`). Live (debug exe 29,698,048 bytes): `AI request model="deepseek-v4.1-flash-fast" max_tokens=512` -> ok=true first_token 1108-1217 ms steady (one cold 6093 ms)/total 1167-1273 ms, one request per pause; Notepad 11 showed `[ Their -> They're ] AI FIX` (accept there corrupted by dropped synthetic Backspaces; chunked delete added, still unverified in Notepad 11); Notepad++ 8.6.2 Tab accept produced `They're going to the park` exactly and next request base 25 returned ok=true first_token=1346 ms total=1356 ms offering the closing period from corrected text. Gate: desktop Rust 248/5 ignored; core 222/2 ignored; npm 121; Android/FFI/IME/bench/privacy/sync/fmt PASS. Remaining: live local-model, editor ghost and Chrome/Word UI checks; no version bump/tag/release; no workflow Verified. |
| 2026-12-31 | Caret-menu Apply path per field family + live Notepad++ whole-field fix (Partial) | Explicit `ApplyPath` (`UiaText`, `ValuePattern`, `Scintilla { hwnd }`, `LegacyWord`, `Unknown`) set by each reader on `FocusedField`, carried in `PendingMenuResult`, and compared in `field_matches_pending()` for whole-field actions. `foreground_scintilla_field` adds the Notepad++/SciTE Scintilla fallback to `read_focused_field_whole()`/meaning; `menu_field_from_surface()` marks Scintilla surfaces exact with the Scintilla path. `apply_whole_field()` dispatches on `ApplyPath`: Scintilla verified re-read + select-all + Unicode insert + post-verify, UIA Text/ValuePattern/Legacy Word existing paths, Unknown refused. Whole-field `canApply` needs a known path (Copy-only hint); empty ValuePattern Insert uses SetValue. Gate: desktop Rust 252/5 ignored; npm build + 122 tests; fmt PASS. Live Notepad++ 8.6.2 (debug exe 29,701,632 bytes): 157-char doc, menu `scope=field chars=157`, preview 157 -> 164 chars, Apply replaced the document with exactly the previewed text, no error. Remaining: live matrix for Chrome/Edge/ValuePattern/WebView2/RichEdit/Word/legacy Word/canvas Copy-only and selection/Insert re-check; no compatibility row Verified; no version bump/tag/release. |
| 2026-12-31 | Caret-menu Apply live matrix + terminal read-only fix (Partial) | Live matrix found Windows Terminal `TermControl` exposing UIA TextPattern with `IsReadOnly=False`, so the menu offered a writable whole-field (`scope=field chars=520`) and would Apply into the shell. Added `is_terminal_app`/`is_terminal_surface_class`/`is_terminal_surface` and read-only guards in `probe_writable_element`, `read_focused_field_inner`, `read_selection_field`, `focused_read_only_surface` and `read_caret_surface`. Terminals now: no ghost/AI loop, no whole-field menu, read-only notice when no selection, selection-scope Copy-only (Apply disabled, Copy works). Gate: desktop Rust 253/5 ignored (new terminal test); core 222/2; mobile 165; FFI 12/1+2; windows-ime 23; bench 10 + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.008 ms, mismatches next=137 typos=0 grammar=0); npm build + 122 tests; Android unit + assembleDebug BUILD SUCCESSFUL (JDK 21); fmt/privacy/sync/verify-version PASS; final debug exe 29,704,192 bytes (17:44:05). Live (Windows 11, OpenCode Go `deepseek-v4.1-flash-fast`, scratch docs/pages/profiles): Windows Terminal no-selection read-only notice + selection 4157 chars Copy-only (preview 254, Copy exact); Notepad++ 8.6.2 70->84 exact; Windows 11 Notepad 68->73 exact + undo; Word 2007 66->86 exact; WinForms Win32 EDIT ValuePattern 75->77 exact + empty Insert 59 exact; WinForms RichTextBox Copy-only; Edge textarea whole 60->77, selection 77->75, contenteditable 76->79 exact; Edge canvas read-only notice; Chrome (earlier build, same Apply code) textarea whole/selection/contenteditable passed. Remaining untested: Gmail live (no account; user profile unused), WhatsApp composer (logged out at QR screen), IntelliJ (opted out in saved `disabledApps`), Notepad++ selection scope (Scintilla UIA); no compatibility row Verified; no version bump/tag/release. |
| 2026-12-31 | Live Gmail/Chrome/WhatsApp matrix + WebView2 composer Apply fix (Partial) | Live checks found WhatsApp Desktop WinUI WebView2 composer Apply failed: reader resolved focused child Edit in msedgewebview2.exe but used_webview kept ApplyPath::UiaText and writers re-read GetFocusedElement() (WinUI Pane). Now read_focused_field_inner sets ApplyPath::ValuePattern for used_webview; value_pattern_target() resolves host/child with process_parent_pid ownership + password + foreground checks; set_value_pattern_field() keeps host SetValue and for WebView2 children uses verified send_select_all() + insert_accepted_text + ValuePattern poll (1.2 s); caret_apply() logs metadata-only ok/failure and focused_field_meta mismatch diagnostics (no text). Gate: desktop Rust 254/5 ignored (new webview_composer_uses_value_pattern_writer); core 222/2; mobile 165; FFI 12/1+2; windows-ime 23; bench 10 + --check PASS (175 samples p50 0.005 / p95 0.009 / p99 0.016 ms, mismatches next=137 typos=0 grammar=0); npm build + 122 tests; Android unit + assembleDebug BUILD SUCCESSFUL (JDK 21); fmt/privacy/sync/verify-version PASS; fix build 29,718,016 bytes. Live: Gmail user-session Compose Subject 58->61 exact, Body 66->88 exact (draft discarded, nothing sent); Chrome final-build textarea whole 60->75, selection 75->73, contenteditable 76->90 exact; WhatsApp Desktop 2.2649.103.0 self chat composer scope=field chars=18 -> preview 19 -> keyboard Enter Run/Enter Apply caret apply ok + clipboard paste chars=19 + read-back exact `Hello, how are you?`, original draft restored. Caveat: mouse-click menu Run/Apply on WhatsApp activates the panel and loses WebView2 composer focus (fails `The field did not accept the full replacement.`); keyboard flow verified. Remaining: IntelliJ skipped per user request (idea64 disabled), modern Word not installed, Notepad++ selection scope; no compatibility row Verified; no version bump/tag/release. |
| 2026-12-31 | WhatsApp mouse-click Apply fix — non-activating caret menu (Partial) | Root cause: Tauri reset caret-menu exstyle to 0x00040118 (WS_EX_APPWINDOW; no NOACTIVATE/TOOLWINDOW), so clicking Run/Copy/Apply activated the panel on WinUI WebView2, WhatsApp composer lost keyboard focus and the paste fallback failed. apply_caret_menu_noactivate_style asserts WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW and clears WS_EX_APPWINDOW before/after show; show_caret_menu_window uses ShowWindow(SW_SHOWNOACTIVATE) + SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE|NOMOVE|NOSIZE|SHOWWINDOW); hide_caret_menu_window uses ShowWindow(SW_HIDE) + window.hide(); restore_hidden_caret_menu uses the same show helper; caret_apply_inner reads fresh field while non-activating panel is visible and hides only as fallback. New test caret_menu_stays_nonactivating. Gate: desktop Rust 255/5 ignored; core 222/2; mobile 165; FFI 12/1+2; windows-ime 23; bench 10 + --check PASS (175 samples p50 0.002 / p95 0.004 / p99 0.009 ms, mismatches next=137 typos=0 grammar=0); npm build + 122 tests; Android unit + assembleDebug OK (JDK 21); fmt/privacy/sync/verify-version PASS; final branch build 29,719,040 bytes (19:17:26). Live: WhatsApp Desktop 2.2649.103.0 mouse-click flow exstyle 0x08000198 noactivate/topmost/toolwindow, fg stayed WhatsApp pid 14540 through show/Run/Copy/Apply, scope=field chars=18 -> preview 19, menu closed 100 ms, composer exact 19, clipboard paste chars=19, caret apply ok, draft restored; keyboard flow re-passed; Notepad++ 8.6.2 mouse-click smoke 70->73 exact, caret apply ok. Remaining: IntelliJ skipped per user request, modern Word not installed, Notepad++ selection scope; no compatibility row Verified; no version bump/tag/release. |
| 2026-12-31 | Caret Reply/New actions with prompt field (Partial) | Added Reply (copy-only reply draft from selection/whole message or explicitly ticked empty-field clipboard; no surrounding context; `PendingMenuAction::Reply` never applies) and New (bounded 2,000-char prompt only, explicit Run; `Selection`/`Insert`/`WholeField`, read-only/unknown Copy-only) with a 10-action picker (9/0), prompt textarea + temporary panel activation (`caret_menu_prompt_editing`, hook bypass, foreground restore + NOACTIVATE/TOPMOST re-assert), sensitive prompt/source refusal before requests, memory-only prompt/source/result. `menu_text_is_blank` handles whitespace/zero-width/U+FFFC placeholders; process-owned WebView2 child is tried before generic descendant walks with a focus-validated cache; hook tracks Shift/Ctrl/Alt (`MENU_MODIFIERS`). Gate: desktop Rust 256/5 ignored, npm ci/build +123 tests, core 222/2 ignored, mobile 165, predict_bench 640/210/0 (p50 0.1565/p95 0.3674/mean 0.1764 ms), bench 10+1 + `--check` PASS (p50 0.002/p95 0.004/p99 0.008 ms), langpacks/ablation PASS, FFI 12/1+2, IME 23 + release DLL, caret-icon 25 (+1/1 ignored), fmt PASS six, verify-version 0.1.39-preview, Android privacy/sync PASS + assembleDebug (JDK 21); debug exe 29,745,664 bytes (20:49:13). Live (OpenCode Go `deepseek-v4.1-flash-fast`): Notepad++ 8.6.2 keyboard digit 0 New + prompt + Enter Apply exact 56 chars, Ctrl+C copy exact, digit 9 Reply copy-only 171 chars exact/field unchanged, sensitive prompt/source refused; Gmail Compose empty body New 380-char preview / 384 read-back (4 LF->CRLF) + selection Reply copy-only 53 chars exact (draft discarded, window closed); WhatsApp Desktop 2.2649.103.0 Reply composer 54 chars copy-only exact, clipboard Reply 36 chars exact, New empty composer preview 125 chars / Apply exact 125 chars (draft restored); Chrome read-only selection Reply 77 chars copy-only exact/Apply disabled/page unchanged. Remaining: prompt editing activates the panel temporarily by design; no compatibility row **Verified**; no version bump/tag/release; legacy Word/IntelliJ/modern Word/other apps unchanged. |
| 2026-12-31 | First-run Setup Helper wizard: Basic/Advanced, Back/Next, Local/Cloud AI (Partial) | Added schema-4 machine-local `setupHelperCompleted`/`showSetupOnStartup` (fresh incomplete; legacy profiles migrate completed; excluded from backups/Drive; startup reveals window when due even with Start hidden) and `desktop_set_setup_helper_state`. Setup Helper wizard in the Settings sheet with progress, Show on start up checkbox, Skip/Back/Next/Save & finish, Settings → Setup helper reopen, busy guards while catalog/local install runs. Basic reuses real Appearance/Writing language/Startup panels; Advanced flows Choose → Basic → AI setup (Keep off / Local AI / Cloud AI) → Local AI Model or Cloud AI Model and BYOK → All settings (full existing sidebar/panels); no auto network/model/download/keyring write on open; Cloud Next saves config only; Finish from All settings saves AI config; Skip/X/Esc persists helper flags and discards other edits. Gate: desktop Rust 257/5 ignored; npm ci/build +128 tests; core 222/2 ignored; mobile 165; predict_bench 640/210/0 (p50 0.1468/p95 0.2843/mean 0.1465 ms); bench 10+1 + --check PASS (p50 0.002/p95 0.004/p99 0.007 ms); langpacks/ablation PASS; FFI 12/1+2; IME 23 + release DLL; caret-icon 25 (+1/1 ignored); fmt PASS six; verify-version 0.1.39-preview PASS; Android privacy/sync PASS + assembleDebug (JDK 21); debug exe 29,756,928 bytes (21:44:49). Live (UIA invoke/selection/toggle checks; user settings/AI config restored): legacy profile schema4 completed=true no helper; fresh profile with startMinimized=true forced window and showed Choose (Back disabled, Next disabled until choice, Finish absent); Basic step + Dark + Show on start up + Finish saved version4 completed=true show=true theme=dark preserving startMinimized/assistEnabled/startWithWindows; relaunch auto-opened helper checkbox On; toggle Off + Skip saved completed=true show=false preserving theme/startMinimized; relaunch hidden in tray; --updated showed editor no helper; Advanced navigation Basic→Choose→Advanced→Basic→AI setup→Local AI Model (Import/Refresh/GPU)→Back→Cloud BYOK (preset/key/Save/Test)→All settings (Appearance + sidebar)→Back→Skip preserved other settings. Remaining: real Local download/import and real BYOK key entry/save not run inside wizard live (reused existing panels/upstream evidence; avoided model download and overwriting saved credential); no compatibility row Verified; no version bump/tag/release. |
| 2026-12-31 | Setup Helper Basic expanded: keyboard, dictionary, ghost, Google Translate, proxy, app permissions (Partial) | Basic (and Advanced → Basic) now shows all nine non-AI Settings panels in order (appearance, ghost-appearance, writing-language, dictionary, shortcuts, startup, google-translate, network, apps) via `BASIC_SETUP_PANEL_KEYS`, with sticky `#setupBasicJumps` section jump bar and immediate-action note. `openSetupHelper` loads shortcut catalog/live state, dictionary status/catalog/shared status/suggestions and apps list. Intermediate saves (`saveDesktopSettings(announce, commitSetup=false)`) preserve stored helper flags and restore staged Show on start up checkbox; only Finish commits `commitSetup=true`. Dictionary download/import busy state (`dictionaryDownloading`/`dictionaryInstalling`) feeds `setupNavBusy`; setup-mode dictionary install updates staged meanings/typos checkboxes without full rerender; shared dictionary sync skips settings reload in setup mode. Gate: desktop Rust 257/5 ignored; npm ci/build +130 tests (+2 setup-helper static tests); core 222/2 ignored; mobile 165; predict_bench 640/210/0 (p50 0.1506/p95 0.3003/mean 0.1551 ms); bench 10+1 + `--check` PASS (p50 0.002/p95 0.004/p99 0.009 ms; mismatch next 137); langpacks/ablation PASS; FFI 12/1+2; IME 23 + release DLL; caret-icon 25 (+1/1 ignored); fmt PASS six; verify-version 0.1.39-preview PASS; Android privacy/sync PASS + assembleDebug (JDK 21). Live on branch build 29,756,928 bytes (22:18:14) with UIA patterns; settings/AI config restored: fresh-like profile Basic title Basic settings; all nine jump buttons present, Dictionary jump invoked; controls present for theme, ghost, language/keyboard, dictionary, shortcuts, startup, Google Translate, proxy and apps master checkbox; Shortcut Reset all saved while helper stayed open and file remained completed=false/show=false; Google Translate toggle On + Skip reverted to false with completed=true/show=false; reopen → Google Translate On + Finish saved googleTranslateWebEnabled=true with completed=true. Remaining: dictionary download/import busy lock static-test verified only; app permission toggles and dictionary pack install/remove not live-exercised; no compatibility row Verified; no version bump/tag/release. |
| 2026-12-31 | Setup Helper moved to top of Settings sidebar under Getting started (Partial) | Moved `#settingsOpenSetupHelper` out of General to the start of `#settingsNav` under a new `Getting started` heading (`#settingsGettingStartedGroup`) above General; button id/label/icon/open behavior unchanged; heading hides with button in `refreshSetupNav` and restores in `exitSetupUi` so Advanced → All settings has no orphan heading; settings search still hides the whole nav. Static test asserts sidebar order, exclusion from General and hide/restore; `desktop/web/main.js` regenerated from TS. Gate: desktop Rust 257/5 ignored; npm ci/build +131 tests (+1 setup-helper test); core 222/2 ignored; mobile 165; predict_bench 640/210/0 (p50 0.1471/p95 0.3162/mean 0.1426 ms); bench 10+1 + `--check` PASS (p50 0.004/p95 0.008/p99 0.016 ms; mismatch next 137); langpacks/ablation PASS; FFI 12/1+2; IME 23 + release DLL; caret-icon 25 (+2 ignored); fmt PASS six; verify-version 0.1.39-preview PASS; Android privacy/sync PASS + assembleDebug (JDK 21). Live on branch debug exe 29,756,928 bytes (22:32:27) with UIA checks; settings/AI config restored: normal Settings order Getting started < Setup helper < General < Appearance; clicking Setup helper opened Set up Lekhok; Advanced All settings had entry+heading missing/offscreen while General visible; after Skip reopening Settings restored both. Remaining: prior Setup Helper dictionary busy-lock/app-permission live limits; no compatibility row Verified; no version bump/tag/release. |
| 2026-12-31 | Learned Data clean & correct button + self-learning hardening (Partial) | Added core `repair.rs` and `Engine::preview_learned_repair_with`/`apply_learned_repair` for dictionary-aware garbage cleanup, local grammar/spelling fixes, atomic apply, tombstones and queued-job invalidation; profile schema 4 adds `removed_phrases`/`removed_corrections` merged in backup/Drive sync. Desktop Settings -> Learned Data adds **Clean & correct learned data** with preview, Apply/Cancel, automatic backup and Restore last backup. Hardened: AI spelling sends only unresolved tokens (never surrounding line); accepted editor AI continuations are excluded from learning; Forget blocks correction-memory reinsertion; Pause/Incognito stop/pause learning and labels corrected; shared `PrivacyPolicy::is_learnable_text` gates core/FFI observe for Android; stale plaintext profile copy fixed; backups retain newest 3. Android core artifacts rebuilt/resynced (no FFI API change). Gate: desktop Rust **260 passed / 5 ignored**; npm ci+build+**135 tests** (+4 `learned-repair.test.mjs`, updated learning-spelling assertions); core `--all-targets` **230 passed / 2 ignored**; mobile `--no-default-features` **173 passed**; `predict_bench` 640/210/0 (p50 0.1555/p95 0.3783/mean 0.1822 ms); bench **10+1** + `--check` PASS (175 samples p50 0.004/p95 0.009/p99 0.018 ms; mismatch next 137); langpacks/ablation PASS; FFI 12/1+2; IME 23 + release DLL; caret-icon 25 (+2 ignored); fmt PASS six; verify-version 0.1.39-preview PASS; Android privacy/sync PASS + assembleDebug BUILD SUCCESSFUL (JDK 21, 35 up-to-date). Live Windows 11 x64 CDP check on debug exe 30,049,792 bytes (23:28:11), original profile backed up: Learned Data 35 words/30 phrases/33 corrections; Clean preview 60 changes/32 stale recency; Cancel left panel closed; Apply removed 32 words, 6 phrases, 0 corrections, fixed 3 phrases and 6 corrections -> 3 words/13 phrases/32 corrections; Restore returned 35/30/33; re-apply returned same cleaned counts, final 13 phrases include grammar/spelling fixes (`apply should work properly...`, `draft sentence...`, `their going`). Remaining limits: optional AI grammar pass, cross-device Clear-all propagation, Android plaintext profile/management UI, rename-word dependent n-gram warning, export/forgotten-list UI not yet implemented; no compatibility row Verified; no version bump/tag/release. |
| 2026-12-31 | Theme-consistent buttons, search fields, textareas, selects and shortcut workspace (Partial) | Fixed themed controls across the desktop main window: Learned Data Clean & correct / Apply buttons now use `ghost primary` and shared button geometry; shared field CSS covers `input[type="search"]` and `textarea` with theme tokens; themed search clear buttons wired for Learned Data/shortcut search and native search cancel hidden; `.bar-select` fixed colors scoped to `body[data-window="bar"]` using bar input tokens so Settings selects follow all six themes; shortcut workspace undefined vars replaced (`--border`→`--line`, `--ink`→`--text`, `--warn`→`--amber`, `--surface-strong`→`--surface`). Added `theme-coverage.test.mjs` (6 tests) guarding var fallbacks/token parity/control selectors/button base/bar scope/clear wiring; generated `main.js` rebuilt. Gate: desktop Rust 260/5 ignored; npm ci + build + **141 tests**; core 230/2 ignored; mobile 173; predict_bench 640/210/0 (p50 0.2684/p95 0.3608/mean 0.2480 ms); bench 10+1 + `--check` PASS (175 samples p50 0.005/p95 0.009/p99 0.021 ms; mismatch next 137); langpacks/ablation PASS; FFI 12/1+2; IME 23 + release DLL; caret-icon 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast audit PASS (174 pairs, 0 below, 12 manual); Android privacy/sync PASS + assembleDebug BUILD SUCCESSFUL (JDK 21). Live Windows 11 x64 CDP computed-style check on debug exe 30,053,888 bytes at 23:52:02 across dark/light/colorful/midnight/emerald/sunrise: 0 failures; repair button bg = `--primary` + 9 px radius/7px 12px padding; Learned Data search, suggest textarea and status filter = field tokens; shortcut workspace = `--surface`/`--line`/`--text`/`--accent`; bar-window select = `--bar-input-bg`; theme restored to `sunrise`. Remaining: CSS/HTML/TS-only; popup windows not live-switched beyond main window; no compatibility row Verified; no version bump/tag/release. |
| 2027-01-01 | Physical Bengali hook auto-activates from floating bar + bar preview + Avro-only phonetic chip (Partial) | Follow-up to user report with raw Latin `gfmfv cnfb fv` + PHONETIC chip on UniBijoy while keyboard window closed. `keyboard_input::sync` keeps temporary `WH_KEYBOARD_LL` hook active while Bengali layout selected and any Lekhok surface visible (bar/main/editor/keyboard), removes it on English/Auto, tray hide or quit; `sync_keyboard_input_layout` + `window_is_visible` wired into startup/show-hide bar/window-mode/main-close/keyboard-open-close; `keyboard_input::cancel` clears preview; `bar.ts` shows `lekhok-keyboard-physical` preview in `barContext` then restores context; `assist.rs phonetic_active_settings` requires `bengali_input == "phonetic"` so UniBijoy/Old no longer show PHONETIC chip; policy B.2 scope updated. Added Rust tests for screenshot UniBijoy `gfmfv`→`আমার`/`cnfb`→`সোন` and phonetic board gating; web static tests updated. Gate: desktop Rust **269 passed / 5 ignored**; web build + **154 tests**; core **230/2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 0.1686 / p95 0.3502 / mean 0.1936 ms); bench **10+1** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.014 ms; mismatch next 137); FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast 174/0/12 PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`). Live on final debug exe 30,251,008 bytes at 2027-01-01 12:09:08 (CDP 9222; user settings restored SHA-256 `4D71BBF957AB57A7C62F2A86D7FCF5603D8341FB9C8D32BF7DF6ACD5F7DBFF8C`): auto-hook **8/8 checks PASS** on user state `bengali/unibijoy`, `phoneticTyping=true`, main hidden, bar visible, keyboard window not open (hook active at startup, `gfmfv`→`আমার`, `cnfb`→`সোন`, bar preview shown/restored, English releases, UniBijoy re-activates, tray releases, full restores); layout/focus **18/18 checks PASS** (bar click keeps focus, Avro/UniBijoy/Old/English exact, bar select/keyboard layout sync, focus preserved). Remaining: real hardware physical-key conversion manual check (`LLKHF_INJECTED` ignored), B.2 expiry 2027-06-30, clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup, all-six-theme keyboard/bar switching; no compatibility row **Verified**; no version bump/tag/release. |
| 2027-01-01 | Bengali layout sync + temporary physical-keyboard hook for external typing (Partial) | Fixed external Bengali typing: `keyboard.ts` follows app settings/event layout (`layoutFromSettings`, `lekhok-language`, `lekhok-bengali-layout`, no localStorage), layout buttons persist through `desktop_set_bar_language`; bar `ensure_bar_window` sets `WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW` so clicks don't steal focus; new `desktop/src-tauri/src/keyboard_input.rs` temporary `WH_KEYBOARD_LL` hook active only while `lekhok-keyboard` is visible (policy B.2) converts physical Avro/UniBijoy/Old keys via shared Rust tables, Right Alt one-shot AltGr, Backspace buffer edit, Space/punctuation/Enter/Tab commit via worker+`SendInput`, ignores injected events, privacy-gated with `keyboard_target_allowed`, removed on close/hide/quit; added `keyboard_physical_active`/`keyboard_physical_reset`, `sync_keyboard_input_layout`, 6 Rust unit tests + 1 static web test; policy/docs updated. Gate: desktop Rust **267 passed / 5 ignored**; web build + **154 tests**; core **230/2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 0.1686 / p95 0.3502 / mean 0.1936 ms); bench **10+1** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.014 ms; mismatch next 137); FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast 174/0/12 PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`). Live on final debug exe 30,251,008 bytes at 2027-01-01 11:43:54 (PID 20400, CDP 9222; settings restored backup SHA-256 `BCAED0281A1E1D313E93FD7384CC2A1CB9EEB711DC526AF38A3FE2BCDF2B90A1`): layout/focus script **18/18 checks PASS** (bar click keeps host focus; keyboard starts Avro from settings; on-screen Avro `আমি `, UniBijoy `কি `, Old `কি `, English `ab `; bar select live-syncs keyboard; layout click updates backend/bar/main); hook smoke **9/9 checks PASS** (hook active only while visible, injected key passes raw, on-screen works with hook active, hook removed on close, host focus preserved). Remaining: real hardware physical-key conversion not manually verified (automated input is `LLKHF_INJECTED`); B.2 expires 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup, all-six-theme keyboard/bar visual switching; no compatibility row **Verified**; no version bump/tag/release. |
| 2027-01-01 | Always-visible separate floating bar beside editor and Settings (Partial) | Split the floating bar into a dedicated always-on-top `lekhok-bar` window (`bar.html`/`bar.ts`, 330x54 logical, primary bottom-center, `SW_SHOWNOACTIVATE` + topmost `SetWindowPos`), visible at startup even when `startMinimized` hides the main editor and kept beside Settings; main window stays full editor/settings; closing main hides only main, bar power hides both to tray, Ctrl+Alt+K toggles bar, tray clicks/menu keep bar visible; bar controls sync via `desktop_set_bar_language`, new `lekhok-theme` event, existing keyboard/voice/status/drag commands; removed duplicate bar UI from `index.html`/`main.ts`; updated focus restore; added `lekhok-bar` capability, `floating-bar.test.mjs` (+4), Rust source test (+1), startup copy and docs. Gate: desktop Rust **261 passed / 5 ignored**; npm build + **153 tests**; core **230/2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 0.2583 / p95 0.3767 / mean 0.2484 ms); bench **10+1** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.007 ms; mismatch next 137); FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast 174/0/12 PASS; Android sync/privacy PASS + assembleDebug BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`). Live on debug exe 30,147,072 bytes at 2027-01-01 11:05:13 (PID 2184/20420, CDP 9222; settings restored backup SHA-256 `BCAED0281A1E1D313E93FD7384CC2A1CB9EEB711DC526AF38A3FE2BCDF2B90A1`): bar-live **14/14 checks PASS** (bar 346x63 at 518,634 primary work area, exstyle topmost 0x40118; Settings open with bar visible and main rect 1136x711 unchanged; language/theme sync + restore; keyboard button open/close; power hides both and full restores both); main close hides main only/bar stays visible PASS; startMinimized=true shows bar and hides main PASS. Remaining: bar voice start/stop not live-audio tested; clean-profile admin-free installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup, all-six-theme bar visual switching; no compatibility row **Verified**; no version bump/tag/release. |
| 2027-01-01 | Lekhok Keyboard live outside Lekhok in real system apps (Partial) | Live-tested the app-owned non-activating keyboard in real external apps with scratch files/profiles/instances: Notepad (all four layouts exact UTF-8 88-byte save, 7 focus/status checks PASS, pre-existing tab preserved), Chrome isolated profile (English/Avro/UniBijoy textareas exact, UniBijoy Old contenteditable exact after NBSP normalization, password field refused with status error and empty value, 16 checks PASS), Notepad++ 8.6.2 separate `-multiInst -nosession` scratch instance (all four layouts exact 88-byte save, 7 checks PASS, pre-existing instance untouched). Foreground stayed each target app across every layout switch/commit; keyboard hidden and layout restored to `unibijoy_old`; app settings not written. Live UI check only; no code/build change. Remaining: Word/Gmail/32-bit/elevated/secure-desktop matrix, clean-profile admin-free installer proof, all-six-theme keyboard visual switching, legacy HKLM optional manual cleanup; no compatibility row **Verified**; no version bump/tag/release. |
| 2027-01-01 | Per-layout Lekhok Keyboard verification + Avro word-buffer fix (Partial) | Ran each layout separately in the live keyboard window against a fresh isolated WinForms host, fixing findings before rerun: Avro now buffers the shared editor word grammar `[A-Za-z0-9+']` so `+` hasant, digits and apostrophe stay in the word and transliterate via `desktop_transliterate` (`k+sh` -> `ক্শ`, `kk` -> `ক্ক`, `2026` -> `২০২৬`; previously `+` committed early and digits sent Latin), and one-shot Shift/AltGr reset synchronously before async preview/send so rapid key clicks cannot clobber the next modifier. Added static buffer regex assertion in `keyboard-window.test.mjs`; regenerated `keyboard.js`. Live results (Windows 11 x64, final debug exe 30,112,256 bytes at 2027-01-01 10:26:37 PID 2288/CDP 9222, isolated `keyboard-layout-host.exe`): English **15 checks PASS** (47 unshifted + 47 shifted keys exact host output, Shift labels/one-shot, Backspace/Space/Enter/Tab, preview empty, 52 visible keys, no clipping); Avro **17 checks PASS** (all 26 letters preview/clear, Shift uppercase, `ami`->`আমি`, `bhalo`->`ভালো`, `achhi`->`আছি`, `tumi`, Backspace recomposition, `k+sh`->`ক্শ`, `kk`->`ক্ক`, punctuation delimiter, `2026`->`২০২৬` commit, Enter/Tab, empty Backspace forward); UniBijoy **13 checks PASS** (`কি`, `কো`, `আ`, `ক্ত`, Backspace recomposition, all 47 normal+47 shift labels/previews match layout table and host commits, no clipping, AltGr hidden); UniBijoy Old **22 checks PASS** (`কি`, `ো`, AltGr `উ`/`ঋ`, Shift `j`, AltGr keys a/s/d/f/x/c, AltGr+Shift s/d/f/x/c, all layer labels/previews, unsupported AltGr refusal, recomposition, 47 normal + 47 shift + 6 AltGr + 5 AltGr+Shift commits, 53 visible keys, no clipping). Local gate for the TS change: npm build + **149 tests** PASS; desktop Rust 260/5 ignored; desktop fmt PASS. Keyboard layout restored to `unibijoy_old`; app settings untouched. Remaining: clean-profile admin-free installer proof, Word/Gmail/32-bit/elevated/secure-desktop keyboard matrix, legacy HKLM optional manual cleanup, keyboard all-six-theme visual switching; no compatibility row **Verified**; no version bump/tag/release. |
| 2027-01-01 | App-owned admin-free Lekhok Keyboard + TSF removal (Partial) | Added app-owned non-activating floating **Lekhok Keyboard** (`keyboard.html`/`keyboard.ts`/generated `keyboard.js`) with English, Avro, UniBijoy and optional UniBijoy Old (AltGr), local preview, Shift/Space/Enter/Tab/Backspace, shared Rust layout commands, explicit `SendInput`, no global hook/logging/learning, preview clear on hide, six-theme tokens and accessible controls; backend lazy window `WS_EX_NOACTIVATE`/`WS_EX_TOOLWINDOW` + `SW_SHOWNOACTIVATE`/`SW_HIDE`, no focus stealing, `assist::keyboard_target_allowed` gates blocked apps/disabled apps/sensitive/password/payment/secret/site-blocked/read-only fields; wired main toolbar/floating bar/tray. Removed TSF staging/payload/NSIS hooks (`ime-hooks.nsh`/placeholder deleted), verifier now asserts absence, CI/release step names updated, legacy staging manual-only, `gate1-sandbox.ps1` admin-free checks; added non-elevated `windows-ime/scripts/remove-user-profiles.ps1` with dry-run; added `keyboard-window.test.mjs` (+4). Gate: desktop Rust **260 passed / 5 ignored**; npm build + **149 tests**; core 230/2 ignored; mobile 173; predict_bench 640/210/0 (p50 0.3508 / p95 0.8179 / mean 0.4392 ms parallel load); bench 10+1 + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.013 ms; mismatch next 137); langpacks/ablation PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret-icon 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast PASS (174 pairs, 0 below, 12 manual); Android sync/privacy PASS + JVM 33/0 + assembleDebug BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`); local unsigned preview installer `Lekhok_0.1.39-preview_x64-setup.exe` 11,937,165 bytes SHA-256 `445D58B84C57F751C3C3D0F39904E7B4E25E903830DE8E50C20BC46D7AACCEBB`, `verify-tsf-bundle.ps1` PASS (no TSF payload/hooks), release exe 19,083,776 bytes. Live (Windows 11 x64, final debug exe 30,112,256 bytes at 2027-01-01 10:08:49, debug app restarted PID 21412/CDP 9222, settings restored SHA-256 `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`): Notepad `hello আমি ` (English + Avro, saved scratch file), Chrome textarea `hello আমি ` + password refused, WinForms host English/Backspace/Avro/UniBijoy/UniBijoy Old AltGr labels and commits, all layouts fit 768x356 with 0 clipped keys, real mouse non-activating, main-window foreground click refused without focus theft, read-only/password/policy-blocked/disabled-app gates refused (temporary disable restored settings SHA), cleanup dry-run detected 3 tips + 3 HKCU flags with no changes as non-admin. Remaining: clean-profile admin-free installer proof, Word/Gmail/32-bit/elevated/secure-desktop keyboard matrix, legacy HKLM optional manual cleanup, all-six-theme keyboard visual switching; no compatibility row Verified; no version bump/tag/release. |
| 2027-01-01 | Light palette redesign for Light, Colorful, Midnight, Emerald and Sunrise (Partial) | Kept Dark as the only black-based theme; redesigned Light (daylight paper/crisp blue), Colorful (light lavender/violet-pink-mint), Midnight (blue moonlight `#e8f0ff`/blue-tinted cards/royal-sky, visibly distinct from neutral Light; key stays `midnight`), Emerald (light mint/forest-teal) and retained warm-light Sunrise with `color-scheme: light`, token parity, updated Appearance descriptions/swatches, and matching popup theme blocks in `caret-menu.html`/`meaning-popup.html`. `DARK_GHOST_THEMES` now only `dark`; startup theme cache recognizes all six; `theme-coverage.test.mjs` +4 tests for light-only non-dark palettes, luminance/ink, swatches/copy, ghost-cache rules and popup sync. Gate: desktop Rust 260/5 ignored; npm ci + build + **145 tests**; core 230/2 ignored; mobile 173; predict_bench serial 640/210/0 (p50 0.1510/p95 0.3974/mean 0.1769 ms); bench 10+1 + `--check` PASS (175 samples p50 0.004/p95 0.009/p99 0.026 ms; mismatch next 137); langpacks/ablation PASS; FFI 12/1+2; IME 23 + release DLL; caret-icon 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast audit PASS (174 pairs, 0 below, 12 manual); Android privacy/sync PASS + assembleDebug BUILD SUCCESSFUL (JDK 21). Live Windows 11 x64 CDP computed-style check on debug exe 30,049,792 bytes at 2027-01-01 00:10:38 across dark/light/colorful/midnight/emerald/sunrise: main window 0 failures (dark only dark color-scheme/bg rgb(15,17,21); five light themes distinct light bg + dark ink + matching swatches/tokens); popup pages 0 failures light panel/text for five light themes. Original theme `midnight` restored; no settings/profile writes. Remaining: CSS/HTML/TS-only; `midnight` key/name unchanged despite blue-moonlight palette distinct from Light; no backend/schema/Android changes; no compatibility row Verified; no version bump/tag/release. |
