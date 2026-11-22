# Lekhok implementation status

**Snapshot date:** 2026-11-22
**Scope:** the Phase 1 correctness slice in [implementation-plan.md](../implementation-plan.md), the Windows TSF input path, and the roadmap in [verdict-1.md](opencode/verdict-1.md).
**Build:** desktop v0.1.0 (Tauri v2, Windows), Android IME v0.1.0, Windows TSF text service v0.1.0.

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
| Core | `cargo test` in `core` | **114 passed, 0 failed, 1 ignored** |
| Desktop shell | `cargo test` in `desktop/src-tauri` | **16 passed, 0 failed** |
| Windows TSF IME | `cargo test --manifest-path windows-ime/Cargo.toml` | **9 passed; keys + Avro/UniBijoy buffers** |
| Bench harness | `cargo test` in `bench` | **9 passed; reproducibility fingerprint included** |
| Bench gate | `cargo run --release --manifest-path bench/Cargo.toml -- --check` | **gate PASS; 137 next, 38 typo, 50 grammar cases** |
| FFI bridge | `cargo test --manifest-path core-ffi/Cargo.toml` | **12 unit + 1 conformance passed; 10k differential and panic isolation in CI; 100k long-run in `nightly.yml`** |
| Mobile core | `cargo test --manifest-path core/Cargo.toml --no-default-features` | **97 passed; AI/network layer excluded** |
| Web build | `npm run build` in `desktop` | **exit 0, no TypeScript errors** |
| Desktop build | `cargo build --target-dir target-verify` in `desktop/src-tauri` | **exit 0** |
| Android build | `:app:assembleDebug` in `android` (JDK 21) | **exit 0; debug APK rebuilt with current core `.so`** |
| Android instrumented | `:app:connectedDebugAndroidTest` on API 26, 30, 34 phone, 34 tablet, 34 low-RAM | **3 tests passed on each class; API 30 additionally passes the 23-case desktop golden snapshot (4 tests)** |
| LID / domains | `cargo run --release --manifest-path bench/Cargo.toml -- --check` | **40 LID cases / 117 tokens at 99.1%; mixed 14/14; 20 domain slices / 60 cases** |
| Cold start / memory | `cargo run --release --manifest-path core/Cargo.toml --example startup_bench` | **cold p50 0.560 / p95 0.643 ms; first predict p50 0.007 ms; RSS 4.8 MB** |
| Preview release | `gh release view v0.1.1 --repo rjruet/compilot-release` | **prerelease published; assets match SHA256SUMS; Android/Windows install/uninstall passed; rollback hash verified** |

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

The Phase 0 accuracy gate lives in `bench/` and is run by CI. Current release
figures: seed-split next-word top1 97.9% (regression only), **held-out top1
7.5%**, **English slice top1 96.6%**, typo precision/recall 100% (38 cases,
including 12 Bengali), grammar F0.5 1.000 (50 cases, including 13 Bengali),
bench p95 0.62 ms (predict_bench p95 2.05 ms over 640 calls). The held-out number is the honest quality baseline and the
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
  Windows app install → launch → uninstall passed (the pre-existing TSF IME
  directory remains separately installed); the prior `v0.1.0-preview` installer
  still downloads and matches its recorded SHA-256.
- Stable is **not** released: no Authenticode/keystore secrets, and
  Notepad/Gmail/Word remain Untested.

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
  `bench/corpora/LICENSE-NOTES.md`. UI paint and battery traces remain
  unverified.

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
| Local prediction engine | **Partial** | N-gram over small seed corpora, 18-word phrases, EN + BN. 107 core tests; held-out top1 7.5% in `bench/`. |
| English/Bengali language handling | **Partial** | `Auto` keeps the caret script first and can return the other script as an alternative. Explicit English/Bengali locks still filter. Unit-tested; no UI check. |
| Avro phonetic + UniBijoy in the playground | **Partial** | Mapping and per-word conversion work in Lekhok's own editor. The system-wide direct path is now the TSF IME below. |
| Windows TSF IME (system-wide Bengali) | **Partial** | `windows-ime/` registers Avro and UniBijoy under `en-US`; live per-key Bengali, backspace recompose, space/`?`/Enter commit, Win+Space switching. Verified in a RichEdit control and in Chrome; Notepad/Word and 32-bit hosts are pending. |
| OS-wide UIA ghost line (opt-in) | **Partial** | Settings → Write anywhere; reads before-caret text, the suffix, and a 600-character backward context window where UIA supports character ranges (plus value/Scintilla fallbacks). Semantic field roles now distinguish password, email headers, URL, number/OTP and code surfaces. Draws an overlay at the caret and an exact `old → new` label for fixes. `Ctrl+Alt+F` forces a line review. Implemented and unit-tested; never verified in a named editor. |
| Mid-line acceptance | **Implemented, unverified** | The reader no longer refuses a caret with text after it; accept compares the suffix and leaves it untouched; a mid-word append is refused. |
| Per-app controls and privacy | **Implemented, unverified** | PID → process name → `app_id`; `disabled_apps` / `set_app_enabled` commands; Settings Apps section; engine gate before prediction; privacy block list now applies to the external path. |
| BYOK AI | **Partial** | Opt-in, OpenAI-compatible/Anthropic/Google endpoints, key in Windows Credential Manager, secret refusal and review-before-replace. Assist now receives read-only surrounding context, supports mixed English/Bengali, starts after a 520 ms idle gate, and preserves a mid-line suffix. Live endpoint/UI verification pending. |
| Floating bar | **Partial** | Solid palette in dark/light/colorful, live `App · mode · support` header, per-app switches. Still missing selection-aware actions, bar-level undo, and a command palette. |
| Android IME | **Partial** | One Rust-core implementation through UniFFI; the duplicate Kotlin predictor is removed. Instrumented core tests pass on five device classes and the 23-case desktop golden corpus passes on API 30; the keyboard UI surface, full 137/38/50 corpus on-device, release signing and minification remain pending. No `INTERNET` permission. |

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
| Gmail in Chrome — compose body | **Untested** | Verify the site rule does not leak into Search/To/Subject or the contenteditable caret box. |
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
- **No system-wide English suggestions in the TSF IME.** English uses the normal
  US keyboard; the ghost/candidate UI is still a Lekhok-desktop/UIA feature.
- **No site-level Gmail rule yet.** Support is intended to be host
  `mail.google.com` + compose body only; Search, To, Cc, Bcc and Subject are out
  of scope but not yet enforced.
- **Browser site identity is still app-level only.** `app_id` is the process
  name, so disabling Chrome disables every Chrome surface. Semantic labels now
  block common To/Subject/email/URL/number/code roles, but `mail.google.com` +
  compose-body host scoping is not implemented and the classifier needs live UIA
  verification.
- **Signing is configured but not yet exercised.** CI builds the NSIS installer;
  the release workflow accepts Authenticode and Android keystore secrets and
  refuses a stable release without them. No certificate or keystore is committed.
- **No auto-update yet.** The Tauri updater plugin and `latest.json` publication
  are not wired; Android updates remain manual because the IME has no
  `INTERNET` permission.
- **Only core prediction is benchmarked.** External ghost paint, editor paint, and
  correction precision/recall remain unmeasured.
- **CSP is disabled** (`"csp": null` in `tauri.conf.json`).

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
