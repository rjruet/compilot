# Lekhok implementation status

**Snapshot date:** 2026-11-23
**Scope:** the Phase 1 correctness slice in [implementation-plan.md](../implementation-plan.md), the Windows TSF input path, and the roadmap in [verdict-1.md](opencode/verdict-1.md).
**Build:** desktop v0.1.1 (Tauri v2, Windows), Android IME v0.1.1, Windows TSF text service v0.1.0.

Status vocabulary (same as `gaps.md`):

- **Verified** — passed the `gaps.md` §2.5 UI checks in the named app.
- **Partial** — implemented, with a specific known limitation or missing verification.
- **Untested** — not exercised at all yet.

A passing build or unit test is **not** a compatibility result. Nothing is marked Verified
without a real UI check.

The repository is now initialized on GitHub as the private `rjruet/compilot`.
`.github/workflows/ci.yml` runs on every push, `main` pushes build the Windows
installer, and `.github/workflows/release.yml` publishes tagged or manually
approved builds to the public `rjruet/compilot-release` repository. Hosted CI
passes with the Node 24 action majors (run 44924661810), including the NSIS
installer and debug APK. See `docs/release-setup.md` for the secrets and signing
setup.

## Test results

Run locally on Windows 11 Pro 10.0.26200 after the Phase 1 changes:

| Suite | Command | Result |
|---|---|---|
| Core | `cargo test` in `core` (library) | **145 passed, 0 failed, 1 ignored** |
| Desktop shell | `cargo test` in `desktop/src-tauri` | **20 passed, 0 failed** |
| Windows TSF IME | `cargo test --manifest-path windows-ime/Cargo.toml` | **15 passed; keys + Avro/UniBijoy buffers + English suggestion provider/candidate path** |
| Bench harness | `cargo test` in `bench` | **10 passed; corpus-rights manifest included** |
| Bench gate | `cargo run --release --manifest-path bench/Cargo.toml -- --check` | **gate PASS; 137 next, 38 typo, 50 grammar, 40 LID cases** |
| FFI bridge | `cargo test --manifest-path core-ffi/Cargo.toml` | **12 unit + 2 conformance passed; 10k differential and panic isolation in CI; 100k long-run in `nightly.yml`** |
| Mobile core | `cargo test --manifest-path core/Cargo.toml --no-default-features` | **128 passed; AI/network layer excluded** |
| Web build | `npm run build` in `desktop` | **exit 0, no TypeScript errors** |
| Paint unit tests | `npm test` in `desktop` | **3 passed; sample bounds and 1-in-8 cadence** |
| Editor paint trace | `node scripts/paint-trace.mjs` with WebView2 CDP | **69 samples; p50 22.3 ms, p95 33.7 ms, p99 37.1 ms; 40 ms budget PASS** |
| Desktop build | `cargo build` in `desktop/src-tauri` | **exit 0** |
| Android build | `:app:assembleDebug :app:assembleRelease` in `android` (JDK 21) | **exit 0; 18.4 MB debug / 17.0 MB unsigned minified release (x86_64 + arm64 llama runtime)** |
| Android unit tests | `:app:testDebugUnitTest` in `android` (JDK 21) | **29 passed (12 assistant + 3 layout + 9 archive + 2 catalog + 3 prompt)** |
| Android test compile | `:app:compileDebugAndroidTestKotlin` | **exit 0; full-corpus test compiles** |
| Android instrumented | `:app:connectedDebugAndroidTest` on API 26, 30, 34 phone, 34 tablet, 34 low-RAM | **five-class smoke: 3/3 each; full 175+50 corpus 5/5 on LDPlayer Android 9 (SM-G977N, x86_64); model-pack store + migration tests make it 7/7 on LDPlayer; five-class full-corpus run still pending** |
| Android AI Assist | `:app:testDebugUnitTest :app:assembleDebug` (JDK 21) | **12 JVM tests passed (intent parser, model-pack verifier, local bandit); debug APK builds; model actions disabled until a verified pack** |
| Assistant corpus | `cargo test --manifest-path bench/Cargo.toml --test assistant_corpus` | **1 schema test passed; 24 seed rows across six categories** |
| Android privacy guard | `scripts/check-android-privacy.ps1` | **PASS: no `INTERNET`/network permission, no cleartext traffic; overlay permission explicit** |
| LID / domains | `cargo run --release --manifest-path bench/Cargo.toml -- --check` | **40 LID cases / 117 tokens at 99.1%; mixed 14/14; 20 domain slices / 60 cases** |
| 20-pack LID | `cargo run --release --manifest-path bench/Cargo.toml --bin langpacks` | **60 synthetic cases / 100% classified-token accuracy / 100% coverage** |
| Tier 1 ablation | `cargo run --release --manifest-path bench/Cargo.toml --bin ablation` | **0.0 top-1 delta; model stays shadow-only** |
| Cold start / memory | `cargo run --release --manifest-path core/Cargo.toml --example startup_bench` | **cold p50 0.560 / p95 0.643 ms; first predict p50 0.007 ms; RSS 4.8 MB** |
| Preview release | `gh release view v0.1.1 --repo rjruet/compilot-release` | **prerelease published; assets match SHA256SUMS; Android/Windows install/uninstall passed; rollback hash verified** |
| TSF bundle installer | `npx tauri build` in `desktop` | **PASS; `Lekhok_0.1.1_x64-setup.exe` 3.07 MiB; SHA-256 `70C13F55...F386BE`; payload SHA-256 `79FB1B45...7BD3E6`; `verify-tsf-bundle.ps1` PASS; hooks present; unsigned** |

`core/examples/predict_bench.rs`, release, 640 calls:

```
non-empty predictions: 190 (29.7%)
blocked: 0
p50_ms: 0.5171
p95_ms: 1.1159
mean_ms: 0.7173
```

These counts and timings are automated evidence only. They do not establish editor
compatibility, external paint latency, or Bengali input in other apps.

## Phase 0–9 code batch (2026-11-22)

This batch adds code and local evidence. It does **not** close any phase that
needs a model, a platform SDK, licensed data, a signed build, or a real UI pass.

| Area | Added | Evidence | Still pending |
|---|---|---|---|
| Phase 0 | `bench/corpora/manifest.json` rights gate; `core/src/metrics.rs` (p50/p95/p99, battery, reliability); `bench --bin paint_report`; desktop `record_paint`/`paint_metrics`; webview paint caller; trace schema | Core metrics tests; bench manifest test; 3 paint tests; `npm run build` + 20 desktop tests | Licensed corpora; real paint/battery trace |
| Phase 1 | `core-ffi/examples/full_golden.rs`; `bench/conformance/full.json`; Android `core_full.json`; `FullCorpusInstrumentedTest` | 175 prediction + 50 grammar snapshot generated; Android test compiles | Device run on the five-class matrix |
| Phase 2 | SHA-256 digest; model manager; linear Tier 1 asset; shadow ranking; ablation binary; promotion margin | `ablation` PASS at 0.0 delta; model stays shadow-only | Trained backend, real accuracy lift, llama.cpp/ORT/Core ML/NNAPI |
| Phase 3 | 20 language packs; sentence-level LID; ambiguous-token handling; code-switch weighting | `langpacks` 60/60 synthetic cases, 100% accuracy/coverage | Licensed per-language data, neural LID, real per-language scores |
| Phase 4 | Style profiles; snippets; undo groups | Unit tests | GEC model, settings UI, acceptance A/B |
| Phase 5 | Gmail site rules; window-title plumbing; restrictive CSP; paint commands; TSF installer bundle + install/uninstall hooks | Desktop tests (20); installer built and NSIS inspected | Live UIA check, clean-profile TSF install/uninstall, TSF English live UI check, Verified workflows |
| Phases 6–7 | macOS InputMethodKit, Linux IBus, iOS extension scaffolds | None | Any SDK build or device test |
| Phase 8 | `deny.toml`; audit/SBOM/reproducible-build scripts; reduced motion; ARIA labels | Scripts compile-check not run | `cargo-deny`, SBOM review, WCAG audit, 80+ languages |
| Phase 9 | Blind A/B report; model-promotion gate | Harness unit paths | External A/B, published scorecard, live canary |

The Tier 1 model is deliberately **shadow-only**. Its conservative margin
(10.0) is unreachable on the bundled asset, so `predict_reranked` returns the
Tier 0 order exactly; the ablation reports 0.0 delta. This is honest scaffolding,
not a neural accuracy claim.

The Phase 0 accuracy gate lives in `bench/` and is run by CI. Current release
figures: seed-split next-word top1 97.9% (regression only), **held-out top1
7.5%**, **English slice top1 96.6%**, typo precision/recall 100% (38 cases,
including 12 Bengali), grammar F0.5 1.000 (50 cases, including 13 Bengali),
bench p95 0.635 ms (predict_bench p95 2.05 ms over 640 calls). The held-out number is the honest quality baseline and the
target for the Phase 2 neural tier; see `bench/README.md`.

## Preview release v0.1.1 (2026-11-22)

- Published [v0.1.1](https://github.com/rjruet/compilot-release/releases/tag/v0.1.1)
  as a GitHub **prerelease**: unsigned Windows installer/portable ZIP plus a
  debug-signed Android APK.
- Build: release workflow run 44980828582 passed the version check, Windows
  installer build, and Android build; the token-gated publish job was skipped.
  The artifacts were published manually because `RELEASE_REPO_TOKEN` is absent.
- Verification: downloaded assets match `SHA256SUMS.txt`; Authenticode status is
  `NotSigned` as labelled; Android clean install → launch → uninstall passed;
  Windows app install → launch → uninstall passed for the **published v0.1.1
  assets** (the pre-existing TSF IME directory remains separately installed); the prior `v0.1.0-preview` installer
  still downloads and matches its recorded SHA-256.
- Stable is **not** released: no Authenticode/keystore secrets, and
  Notepad/Gmail/Word remain Untested.

## TSF installer bundle (2026-11-22)

The desktop installer now carries the Windows TSF IME instead of requiring a
separate install:

- `scripts/stage-windows-ime.ps1` builds the release DLL and stages
  `lekhok_ime.dll`, `install.ps1`, `uninstall.ps1`, and `status.ps1` into
  `desktop/src-tauri/tsf-payload/` (gitignored build output).
- `desktop/src-tauri/windows/ime-hooks.nsh` runs registration in
  `NSIS_HOOK_POSTINSTALL` and unregistration in `NSIS_HOOK_PREUNINSTALL`.
- `install.ps1` accepts `-SourceDll` for the bundled payload and `-VerifyOnly`
  for a no-write smoke check; the staged DLL passed `-VerifyOnly` with SHA-256
  `65468B745881C6E3CC924B357045A39947907D5D1209182A0B796B906615E8FF`.
- Build result: `Lekhok_0.1.1_x64-setup.exe`, 2.98 MiB, SHA-256
  `7F89B88B5DCB637F3EC3F797242525628492B897E7CE9792725C1B570C6BFE26`.
- Generated `installer.nsi` contains all four payload files and both hooks;
  `scripts/verify-tsf-bundle.ps1` passes against the built installer and now
  runs in the CI installer and release jobs.
- **Not installed/tested:** a clean-profile install, the UAC registration path,
  the uninstall path, and the ten UI checks remain pending. The installer is
  unsigned because `WINDOWS_CERTIFICATE_PFX_BASE64` is absent.

### Gate 1 Windows Sandbox attempt (2026-11-22)

The first disposable-sandbox run produced a **FAIL**, with useful evidence:

- Installer hash matched the build; installer exit code **0**.
- `tsf-payload` and `%LOCALAPPDATA%\Lekhok\IME\lekhok_ime.dll` were copied.
- **No** HKLM `InProcServer32`, **no** HKLM TSF TIP, **no** HKCU Avro/UniBijoy
  flags, and only the default input tip remained. TSF registration did not run
  or did not succeed.
- Windows Sandbox has **no `notepad.exe`**, so the harness aborted before the
  uninstall step. The app therefore remained installed inside that disposable
  session.
- Report: `%TEMP%\lekhok-gate1\output\gate1-report.json`.
- Retest in progress: `install.ps1` now writes `%LOCALAPPDATA%\Lekhok\IME\install.log`,
  and the harness always attempts cleanup instead of stopping at the editor step.
- Root cause from the second run's installer log: the Sandbox's constrained
  PowerShell failed `Test-Path -LiteralPath … -PathType Leaf` with
  “Cannot retrieve the dynamic parameters for the cmdlet.” `install.ps1` now
  uses `[System.IO.File]::Exists` for file checks before registration.
- Third run: `install.ps1` relaunched through
  `Sysnative\WindowsPowerShell\v1.0\powershell.exe` and used 64-bit
  `System32\regsvr32.exe`. `regsvr32` returned without an error, but the HKLM
  `InProcServer32` and TSF TIP keys were still absent. Windows Sandbox appears
  to block unsigned COM/TSF registration; this needs a **full Windows VM** with
  UAC, not the Sandbox, to prove the installer path.
- Current installer hash: `7F89B88B5DCB637F3EC3F797242525628492B897E7CE9792725C1B570C6BFE26`.
  Uninstall/UI checks remain pending.

## Phase 0 measurement-lab update (2026-11-22)

- LID: 40 hand-authored cases / 117 tokens, **99.1%** token accuracy; mixed
  EN–BN subset **14/14 (100%)**. This is a lexicon + script classifier, not a
  trained model.
- Domain coverage: **20 synthetic slices / 60 cases**; average top-1 is 3.3%.
  The slice is a coverage dashboard, not a quality claim, and the files are not
  licensed production data.
- Cold start: p50 **0.560 ms**, p95 **0.643 ms**; first prediction p50
  **0.007 ms**; working set **4.8 MB**.
- Competitor scorecard: `docs/competitor-scorecard.md` (dated 2026-11-22, 27
  sources; vendor claims vs measured vs unknown).
- Licensed/consented corpora remain blocked on data rights; see
  `bench/corpora/LICENSE-NOTES.md`. External UIA/ghost paint and battery traces
  remain unverified; the editor webview trace is captured separately below.

## Gate 1 host test (2026-11-23)

Host: Windows 11 Pro x64 build 26200. Installer hash
`7F89B88B5DCB637F3EC3F797242525628492B897E7CE9792725C1B570C6BFE26`.

- Backed up the existing TSF registry and DLL, then uninstalled the separate IME.
- Ran the NSIS installer with `/S`; exit **0**. `status.ps1` then reported both
  Avro/UniBijoy profiles and both input tips.
- Notepad + Avro: `ami bhalo achhi ` produced **আমি ভালো আছি**; Backspace
  reduced the text; `?` appended normally.
- Notepad + UniBijoy: `jd ` produced **কি**.
- WPS Office 64-bit: `jd ` produced **কি** (supplemental; not Microsoft Word).
- Chrome contenteditable: `jd ` produced **কি** (supplemental; Gmail account not tested).
- Uninstall `/S`: exit **0**; HKLM CLSID/TIP keys, HKCU flags, and input tips
  were removed. `%LOCALAPPDATA%\Lekhok\IME` remained because a process held the
  loaded DLL; this is the known loaded-DLL cleanup limit.
- Reinstall `/S`: exit **0**; both profiles and tips returned.

Still not verified: clean Windows profile, Gmail signed-in compose body, and
64-bit Microsoft Word. Word 2007 on this host is 32-bit and cannot load the
64-bit TSF DLL.

## Android Gboard layout + LDPlayer corpus (2026-11-24)

- The IME letter block now follows Gboard: `Tab` sits where Shift was, and a
  long-press on Tab toggles capitals (one-shot in English/phonetic, page lock
  in direct Bengali). Delete is `✕` and Enter is `↵`.
- Every double-encoded Bengali label in `LekhokImeService.kt` was replaced with
  real UTF-8. On LDPlayer the language key renders `বাংলা`, phonetic input
  produces `আমি`, and the direct Bengali page keeps its grapheme clusters
  (e.g. `ড়` is one key, not a detached nukta).
- `KeyboardLayoutSourceTest` (3 JVM tests) guards the encoding and the
  Gboard/Tab shape against regression.
- Device evidence: LDPlayer 9 on `SM-G977N`, Android 9, x86_64, 1280x720.
  `FullCorpusInstrumentedTest` + `CoreInstrumentedTest`: **5/5 passed**,
  including **175 prediction + 50 grammar** cases, in 0.397 s on the
  pre-layout build; the final layout build re-ran the suite: **5/5 in 0.447 s**;
  the integrated tree (new main + both slices) re-ran it again: **5/5 in 1.279 s**.
- Local artifacts: debug APK 4,657,686 bytes; minified release APK 3,800,047
  bytes and **unsigned** (no release keystore on this machine).
- The emulator's ROM keeps `Settings.Secure.DEFAULT_INPUT_METHOD` on the
  built-in pinyin IME, so the setup screen can say "enabled but not selected"
  while the keyboard is actually active. Treat that string as unreliable on
  this image; the system `dumpsys input_method` state is authoritative.

## Android llama.cpp runtime (2026-11-24)

- `LlamaBridge` loads `liblekhok_llama.so`, a JNI build of llama.cpp pinned at
  `v1.0.0` (commit `b1b770d`), statically linked per ABI. The host builder is
  `scripts/build-android-llama.ps1`; `jniLibs` carries stripped x86_64 and
  arm64 libraries.
- `ModelPackStore.ensureModelFile` extracts `model.bin` from the selected pack
  into app-private storage and checks the verified byte size. Generation runs
  on a background thread; the model is loaded per action and freed afterwards.
  The app still has no `INTERNET` permission and no network client.
- Qwen2.5-0.5B-Instruct Q4_K_M (Apache-2.0) was built into a `.lekhokmodel`
  pack (`qwen2.5-0.5b-instruct 1.0.0`, 477,537,793 bytes; model 491,400,032
  bytes, SHA-256 `74a4da8c...`).
- LDPlayer 9 (`SM-G977N`, Android 9, x86_64, 6 GB): model load **1.06 s**.
  English `Rewrite` on "I am very happy to meet you today." took **9.7 s**
  (9 tokens) and produced "I am very pleased to meet you today." Bengali
  `Rewrite` on "আমি আজ খুব খুশি।" took **17.8 s** (6 tokens) and produced
  "আমি আজ অত্যন্ত আনন্দিত।" after adding a Bengali one-shot example to the
  system prompt. Without the example, the 0.5B model answered in English and
  inverted the meaning; that is recorded as a quality lesson.
- **Not measured:** peak RSS, battery, a Bengali/English quality corpus, and a
  device run on arm64. The runtime is explicit-action only and is not on the
  keystroke path. Qwen2.5-0.5B is a fast floor, not a quality bar; Qwen2.5-1.5B
  is the next candidate for Bengali.
- Local artifacts: debug APK 18.4 MB; release APK 17.0 MB and unsigned. Both
  carry the x86_64 and arm64 llama libraries.

## Android multi-model catalog and selection (2026-11-24)

- The store keeps several `.lekhokmodel` packs and an active selection. Imports
  add or replace a pack; the new pack becomes active. The old single-pack prefs
  schema migrates to the list.
- The setup screen lists every pack with size, languages, capabilities, and
  Use/Remove controls. AI Assist reads the active pack.
- `ModelCatalog` lists open-source-friendly options for Bengali/English:
  Qwen2.5 0.5B and 1.5B (Apache-2.0), SmolLM2 360M (Apache-2.0, English only),
  and Gemma 3 270M (Gemma Terms, flagged). The app never downloads a model:
  build a pack with `scripts/build-model-pack.ps1` from a GGUF and import it.
- Device evidence: two packs (`test-b` 2 KB, `test-only` 4 KB) imported through
  SAF, both listed, and Use switched the active pack. **7/7** instrumented
  tests include the Track A single-pack migration.
- Tests: **26 JVM** (2 catalog + 24 previous) and **7/7 instrumented**. Debug
  APK 4.74 MB; release APK 3.82 MB and unsigned.
- **Not done:** the llama.cpp runtime, per-model Bengali/English quality, and
  latency/RSS/battery gates. AI actions remain disabled.

## Android model-pack import (2026-11-24)

- `.lekhokmodel` is a ZIP with exactly `manifest.json` and `model.bin`. The
  manifest declares schema 1, id, version, SHA-256, exact bytes, minimum RAM,
  languages, and capabilities.
- `ModelPackArchive` rejects extra entries, malformed JSON, wrong schema,
  size/hash mismatch, empty languages, and insufficient RAM. `ModelPackStore`
  copies a SAF-selected file into app-private storage, persists the manifest,
  and removes stale packs. No storage permission and no network.
- The setup screen has Install/Remove and a status row. AI Assist shows the
  installed pack and says the runtime is not implemented instead of "model
  pack not installed".
- Device evidence: LDPlayer 9 (`SM-G977N`, Android 9, x86_64). A 703-byte
  test-only archive with a 4 KB payload imported through the system picker and
  displayed as `test-only 0.0.1 · 4 KB · min RAM 1 MB · none declared ·
  SHA-256 verified, user-supplied (unsigned)`. Rewrite reports "runtime not
  implemented" and sends nothing.
- Tests: **24 JVM** (12 assistant including 4 verifier, 3 layout, 9 archive)
  and **6/6 instrumented** (5 existing + store install/remove). Debug APK
  4.74 MB; release APK 3.80 MB and unsigned.
- **Not done:** publisher signature (ECDSA P-256), a real model file, and the
  inference runtime. Actions remain disabled.

## English suggester foundation (2026-11-23)

- `windows-ime/src/english.rs` adds a bounded English context and queries the
  shared Tier 0 engine for an English continuation.
- It is pure and testable; it does not register a profile, show a candidate
  list, or insert text by itself.
- TSF tests: **15 passed** (foundation plus the candidate/acceptance path).

## TSF English profile and candidate UI (2026-11-24)

- A third profile, `Lekhok English (suggestions)`, registers under en-US.
  `install.ps1` adds its input tip, `status.ps1` reports it, and
  `uninstall.ps1` removes it.
- The English provider now returns the engine's `replace_chars` with the text.
  `ReplaceSession` replaces the typed prefix instead of appending, so accepting
  `ba` → `back` cannot produce `baback`.
- The service publishes an `ITfCandidateListUIElement` and shows the suggestion
  in a caret-anchored tooltip fallback for apps that do not render TSF
  candidate UI. Tab accepts, Esc dismisses, Backspace edits the context.
- Host install on 2026-11-24: `install.ps1` exit 0; all three profiles and the
  English input tip are present.
- Release DLL: 632,832 bytes, SHA-256
  `79FB1B4503FE414E6AD3565E23846C78964B98DC6477B1D902AB60A7EB7BD3E6`.
- Desktop installer: `Lekhok_0.1.1_x64-setup.exe` 3,218,360 bytes, SHA-256
  `70C13F5565D2B2D7F2392CB609A4EB03DADB6E64B33048480B0FDA7074F386BE`;
  `scripts/verify-tsf-bundle.ps1` reports `TSF BUNDLE: PASS`; unsigned because
  `WINDOWS_CERTIFICATE_PFX_BASE64` is not set.
- **Live Notepad/Chrome UI check is still pending.** The host's input-profile
  switcher did not respond to injected Win+Space, and the default-input
  override did not take effect on this image. Do not mark the Windows English
  workflow Verified.

## Desktop paint caller (2026-11-23)

- The webview now starts a measurement on editor `keydown` (or `input` when no
  keydown was seen), samples **1 in 8** keystroke-driven paints, and calls
  `record_paint` after `requestAnimationFrame` confirms the frame was painted.
- `paintMs` is the render-to-frame time; `keystrokeToPaintMs` starts at the key
  event. No text, field content, or app identity is sent.
- Verified locally: `npm run build` exit 0, **3 paint unit tests** pass, and
  desktop tests **20 passed**.
- Real editor trace captured on 2026-11-23:
  `bench/traces/desktop-paint-2026-11-23.json` — 69 samples, p50 **22.3 ms**,
  p95 **33.7 ms**, p99 **37.1 ms**, paint p95 **13.6 ms**, 40 ms budget
  **PASS**. Build: Tauri dev debug, WebView2 157, Windows 11 x64 build 26200.
- This trace is the **editor webview** path. The native OS-keystroke→ghost and
  external UIA/ghost traces remain pending, as does battery.

## Conformance and reproducibility (2026-11-22)

- `bench` compares two evaluations of the same corpus with a quality-only
  fingerprint; latency and timestamps are excluded. The test passes.
- `bench/conformance/snapshot.json` is a versioned 23-case request → prediction
  snapshot generated through the same UniFFI object Android uses.
- `core-ffi/tests/conformance.rs` replays the snapshot and also asserts the
  Android asset is byte-identical.
- The Android instrumented suite replays the same snapshot; 4/4 tests pass on
  API 30 (23 golden cases plus the three smoke tests).
- `scripts/sync-conformance.ps1` regenerates both copies and checks their SHA-256.
- The 100,000-request FFI↔core differential is scheduled in
  `.github/workflows/nightly.yml`; the first hosted run passed on 2026-11-22
  (run 44977074666).

## Windows TSF IME update (2026-11-22)

`windows-ime/` is a real TSF text service, not a prediction overlay:

- Avro and UniBijoy profiles are registered under English (United States),
  installed for the current user, and listed in Win+Space.
- Live per-key Bengali, Backspace recomposition, Space/`?`/Enter commitment, and
  English passthrough were verified in a RichEdit control and in Chrome.
- The release DLL and installer were rebuilt and reinstalled; the installer now
  retires a loaded DLL safely instead of failing.
- The uninstall → reinstall cycle was exercised end to end; a loaded old DLL had
  to be moved before the folder could be removed, which matches Windows loader
  behaviour.
- The Android core and debug APK were rebuilt after the final transliteration
  change. Instrumented core tests pass on API 26, API 30, API 34 phone, API 34
  tablet, and API 34 low-RAM; the API 30 run also passes the 23-case desktop
  golden snapshot.

## What is implemented today

| Capability | Status | Notes |
|---|---|---|
| Local prediction engine | **Partial** | N-gram over small seed corpora, 18-word phrases, EN + BN. 145 core library tests; held-out top1 7.5% in `bench/`. |
| English/Bengali language handling | **Partial** | `Auto` keeps the caret script first and can return the other script as an alternative. Explicit English/Bengali locks still filter. Unit-tested; no UI check. |
| Avro phonetic + UniBijoy in the playground | **Partial** | Mapping and per-word conversion work in Lekhok's own editor. The system-wide direct path is now the TSF IME below. |
| Windows TSF IME (system-wide Bengali) | **Partial** | `windows-ime/` registers Avro and UniBijoy under `en-US`; live per-key Bengali, backspace recompose, space/`?`/Enter commit, Win+Space switching. Verified in a RichEdit control and in Chrome; Notepad/Word and 32-bit hosts are pending. The NSIS installer now bundles the TSF payload and registration hooks; install/uninstall remains unverified. |
| OS-wide UIA ghost line (opt-in) | **Partial** | Settings → Write anywhere; reads before-caret text, the suffix, and a 600-character backward context window where UIA supports character ranges (plus value/Scintilla fallbacks). Semantic field roles now distinguish password, email headers, URL, number/OTP and code surfaces. Draws an overlay at the caret and an exact `old → new` label for fixes. `Ctrl+Alt+F` forces a line review. Implemented and unit-tested; never verified in a named editor. |
| Mid-line acceptance | **Implemented, unverified** | The reader no longer refuses a caret with text after it; accept compares the suffix and leaves it untouched; a mid-word append is refused. |
| Per-app controls and privacy | **Implemented, unverified** | PID → process name → `app_id`; `disabled_apps` / `set_app_enabled` commands; Settings Apps section; engine gate before prediction; privacy block list now applies to the external path. |
| BYOK AI | **Partial** | Opt-in, OpenAI-compatible/Anthropic/Google endpoints, key in Windows Credential Manager, secret refusal and review-before-replace. Assist now receives read-only surrounding context, supports mixed English/Bengali, starts after a 520 ms idle gate, and preserves a mid-line suffix. Live endpoint/UI verification pending. |
| Floating bar | **Partial** | Solid palette in dark/light/colorful, live `App · mode · support` header, per-app switches. Still missing selection-aware actions, bar-level undo, and a command palette. |
| Android IME | **Partial** | One Rust-core implementation through UniFFI; the duplicate Kotlin predictor is removed. Instrumented core tests pass on five device classes and the 23-case desktop golden corpus passes on API 30. The keyboard surface now follows Gboard with Tab at Shift (long-press caps), `✕` delete and `↵` enter; the double-encoded Bengali labels are fixed and guarded by 3 JVM tests. The full 175+50 corpus passes 5/5 on LDPlayer Android 9; the five-class full-corpus run, release signing and minification verification remain pending. No `INTERNET` permission. |
| Android AI Assist | **Partial** | Explicit `ACTION_PROCESS_TEXT` and `ACTION_SEND` entry points; preview, Copy, and process-text Replace. Model actions are disabled with a clear “verified model pack required” state. Overlay service, model-pack verifier, and local bandit foundations are present; 12 JVM tests pass. No model file or device UI test yet. |

## Assistant workstream A0–A7 foundations (2026-11-24)

- `docs/assistant-privacy.md` defines allowed sources, memory-only retention, persisted data, controls, Android permissions, Windows sources, and the threat model.
- `AiAssistActivity` accepts selected text (`ACTION_PROCESS_TEXT`) and shared text (`ACTION_SEND`).
- Process-text results can be returned to the editor through `Intent.EXTRA_PROCESS_TEXT`; shared text is copy-only.
- `AssistIntentParser` rejects blank or mismatched intents; 4 JVM tests pass.
- `bench/assistant/` has a 24-row seed corpus and a schema validator (1 Rust test).
- `FloatingAssistService` provides an optional draggable overlay button with a foreground notification, Stop action, and Settings entry point.
- `ModelPackVerifier` checks model-pack size, SHA-256, id/version, and minimum RAM; 4 JVM tests pass.
- `LocalPersonalization` implements accept/reject/undo/ignore rewards and per-app/language/tone ranking; 4 JVM tests pass.
- `scripts/check-android-privacy.ps1` rejects network permissions and cleartext traffic.
- Windows `Ctrl+Alt+A` opens the AI actions panel and focuses the action picker; it uses explicit selection/paste, not background reading.
- Model file/runtime, notification listener, TSF English suggestions, caret chip, device UI tests, and full store/privacy audit remain pending.

## Phase 1 slice — implemented, verification pending

| Workstream | Item | Status |
|---|---|---|
| 1A | Latency reduction (80 ms poll, one stable tick, bounded 600-character focus context, 520 ms AI idle gate) | **Implemented — external p95 trace pending** |
| 1B | Mid-line acceptance (before/after caret, suffix preserved) | **Implemented — UI check pending** |
| 1C | Exact preview/accept (offer carries base + replacement + suffix, `old → new` label) | **Implemented — UI check pending** |
| 1D | Focused grammar (caret-scoped edits; whole-line `check` kept for compatibility) | **Implemented — typo quality still partial** |
| 1E | Per-app policy and privacy (real `app_id`, disabled apps, block list) | **Implemented — UI check pending** |
| 1F | Forgotten seed words re-applied after `merge_seed` | **Implemented, regression test passing** |
| 1G | Solid palette (no gradients in the bar or primary controls) | **Implemented — theme UI check pending** |
| 1H | Editor accept integrity (code-point slicing, no stray space) | **Implemented, build passing** |
| 1I | CI (`.github/workflows/ci.yml` for core, desktop, Android) | **Added — hosted runs pass** |
| 1J | Release pipeline (`.github/workflows/release.yml`, public `rjruet/compilot-release`) | **Build jobs dry-run passed; first preview published unsigned; publish token and signing secrets pending** |

The workflow invokes `core/examples/predict_bench.rs`, which exists. Hosted
results should be recorded after the first push; a green local build is not a
hosted-run result.

## Compatibility matrix

Per `gaps.md` §2.5. No row is Verified, so the v0.2 release gate (three Verified
workflows) is not met.

| Workflow | Status | Next check |
|---|---|---|
| Notepad — document body | **Untested** | Run the ten manual checks; verify mid-sentence accept and `Ctrl+Z` undo. |
| Gmail in Chrome — compose body | **Untested** | Code-level site rule blocks Search/To/Cc/Bcc/Subject; run the ten checks and confirm the rule in the live UIA tree. |
| Word — document body | **Untested** | Verify caret/line behaviour, font size/position, and undo grouping. |
| Edge + Gmail — deferred | **Untested** | Same checks as Chrome; do not assume Chromium parity. |
| WhatsApp Desktop — deferred | **Untested** | Electron UIA exposure varies; verify caret and suffix preservation. |
| Slack — deferred | **Untested** | Electron; verify line/paragraph exposure. |
| Teams — deferred | **Untested** | Electron; verify focus and caret. |
| VS Code — deferred | **Untested** | Verify UIA text range; code buffers are opt-in elsewhere. |
| Notepad++ — deferred | **Untested** | Scintilla code path exists in `assist.rs`; no UI verification. |

Deferred rows ship off by default. Record Windows and app/browser versions with
every result.

## Known limitations

- **UIA value-only fields are append-only.** Without a caret range, Lekhok cannot
  replace mid-field text safely; it appends or offers nothing.
- **Bengali direct input now exists through the TSF IME, but coverage is not
  universal.** `windows-ime/` provides Avro and UniBijoy system-wide; verified in a
  RichEdit control and Chrome. Notepad/Word, 32-bit hosts, elevated windows, the
  secure desktop, and sign-out persistence remain unverified. The UIA overlay is
  still a separate English-suggestion path.
- **The TSF IME now ships in the installer, but that path is unverified.**
  The NSIS payload and hooks build and are present in the generated script; a
  clean-profile install, UAC registration, uninstall, and upgrade/rollback test
  have not been run. The separate `%LOCALAPPDATA%\Lekhok\IME` folder from older
  installs is still handled by `install.ps1`.
- **No system-wide English suggestions in the TSF IME yet.** The pure English
  suggestion provider exists and is tested, but no English TSF profile,
  candidate list, or accept path is registered. English still uses the normal
  US keyboard; the ghost/candidate UI remains a desktop/UIA feature.
- **Gmail site rules are implemented but not live-verified.** `site_rules.rs`
  scopes Gmail to the compose body and blocks Search, To, Cc, Bcc and Subject
  from the window title/field name; the UIA path needs a real Chrome/Gmail pass.
- **Browser site identity is still title + role based.** `app_id` remains the
  process name; the Gmail rule is the only site scoped today. Edge is treated as
  a browser but has not been separately UI-tested.
- **Signing is configured but not yet exercised.** CI builds the NSIS installer;
  the release workflow accepts Authenticode and Android keystore secrets and
  refuses a stable release without them. No certificate or keystore is committed.
- **No auto-update yet.** The Tauri updater plugin and `latest.json` publication
  are not wired; Android updates remain manual because the IME has no
  `INTERNET` permission.
- **The editor webview path is measured; the native/external path is not.**
  A real trace now covers key→paint inside the Lekhok editor (p95 33.7 ms).
  External OS-keystroke→ghost paint, UIA overlay paint, and battery remain
  unmeasured.
- **CSP is now restrictive but unverified at runtime.** `tauri.conf.json` sets
  `default-src 'self'` plus IPC/asset allowances; the desktop UI must be
  exercised to prove every screen still loads.

## How to verify

PowerShell, from a checkout at `C:\My_Java_Home\keyboard\compilot`:

```powershell
# Core tests
cd C:\My_Java_Home\keyboard\compilot\core
cargo test

# Prediction benchmark
cargo run --release --example predict_bench

# Web UI build
cd ..\desktop
npm run build

# Desktop shell tests
cd src-tauri
cargo test
```

If `cargo` is not on the default PATH on this machine, use
`& "$env:USERPROFILE\.cargo\bin\cargo.exe" test` instead.

Manual workflow checks from `implementation-plan.md` §10 (record pass/fail and
notes in `gaps.md` §2.5):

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

Only a UI check can move a row to **Verified**. Update this page and
`implementation-plan.md` §8 after each slice.
