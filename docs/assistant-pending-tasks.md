# Assistant pending tasks

**Status:** open items after the 2026-12-07 desktop model-runtime and caret-menu slices. Checkboxes below still reflect recorded evidence; the Windows/Android gates remain unverified.
**Base worktree:** `C:\My_Java_Home\keyboard\compilot` (main).
**Rule:** each item is complete only with recorded evidence in `docs/implementation-status.md` and `tested_checklist.md`.

## A1 — Corpus and benchmark

- [ ] Expand `bench/assistant/corpus.jsonl` from the 24-row seed to the planned category counts.
- [ ] Add licensed or explicitly consented Bengali/Banglish rows; update `bench/corpora/manifest.json` rights.
- [ ] Have a human review at least 10% of Bengali and Banglish rows; record reviewer/date.
- [ ] Freeze the `heldout` split.
- [ ] Run `cargo test --manifest-path bench/Cargo.toml --test assistant_corpus`.
- [ ] Add the assistant metrics table (top-1/top-5, script violations, latency, RSS) to the bench report.

## A2 — Android entry points

- [ ] Device-test `ACTION_PROCESS_TEXT` from Chrome, Gmail, WhatsApp, and a notes app.
- [ ] Device-test `ACTION_SEND` from a messaging app.
- [ ] Confirm process-text **Replace** returns the approved text and leaves the suffix intact.
- [ ] Confirm shared text is **Copy-only**.
- [ ] Confirm the model-missing state shows no fake output.
- [ ] Record app versions and pass/fail in `tested_checklist.md`.

## A3 — Android floating button

- [ ] Device-test overlay permission grant, denial, and revocation.
- [ ] Test drag, tap-to-open, Stop action, and notification behavior.
- [ ] Verify the button is hidden or harmless over password/PIN/OTP screens.
- [ ] Measure idle battery and memory while the overlay runs.
- [ ] Review Google Play policy for `SYSTEM_ALERT_WINDOW` and foreground service type `specialUse`.
- [ ] Run `powershell -ExecutionPolicy Bypass -File scripts/check-android-privacy.ps1`.

## A4 — Windows assistant

- [x] Add the TSF English profile and candidate/display-attribute path (live Notepad/Chrome candidate UI remains open).
- [ ] Add a configurable global "Suggest now" shortcut (Ctrl+Alt+G default) that forces the inline ghost and bypasses the pause. Implemented and setting live-tested for painting; Tab after a forced offer failed in the installed release and needs a hook-lifecycle fix.
- [x] Implement the accept path for TSF English suggestions (`ReplaceSession`, Tab/Esc/Backspace); live named-app UI remains open.
- [x] Add the caret-adjacent AI chip; default off, opt-in.
- [x] Caret menu clipboard fallback (empty field only, bounded, privacy-filtered) and Enter/Esc through a temporary menu-only hook.
- [ ] Decide whether mouse-follow mode is needed; keep it opt-in.
- [x] Test `Ctrl+Alt+A` on the host.
- [ ] Record the five-app matrix: Word, Notepad, Chrome, Edge, WhatsApp Desktop.
- [x] Keep the UIA + `SendInput` fallback for apps without TSF candidates, including the explicit app allow-list.

## A5 — On-device model

- [x] Provide an open-source model catalog for Bengali/English and multi-pack
      selection.
- [x] Provide a host pack builder (`scripts/build-model-pack.ps1`) for GGUF
      files.
- [ ] Choose the compact model only after Bengali/Banglish quality, p95, RSS, and battery tests. Qwen2.5-0.5B is a smoke-tested floor, not a final choice.
- [x] Android llama.cpp JNI runtime (x86_64 and arm64); desktop/Apple backends and the `core/src/runtime.rs` backend remain pending.
- [x] Side-loaded `.lekhokmodel` delivery and the host pack builder; a Play asset pack remains pending.
- [x] Bengali + English rewrite smoke on Qwen2.5-0.5B (with a one-shot prompt); quality corpus, peak RSS, battery, and an arm64 device run remain open.
- [x] Verify SHA-256, exact size, schema, id/version, languages and minimum
      RAM in the app.
- [x] Wire model-pack verification to the import and status UI.
- [ ] Add publisher signature verification (ECDSA P-256) and require a signed
      pack before enabling actions.
- [x] Add a curated Windows model catalog with one-click download and a RAM
      recommendation (P0; see `docs/competitor-scorecard.md`).
- [ ] Add download resume across app restarts.
- [x] Add GPU-offload plumbing, streaming/cancellation and KV-cache reuse to the
      desktop runtime (P0).
- [x] Bundle and measure the Vulkan runtime (Intel UHD 630: slower than CPU;
      no discrete-GPU result) and prove the no-Vulkan CPU fallback.
- [ ] Add a richer model pack for actions on capable devices.
- [ ] Add shadow mode, ablation, latency/memory/battery gates, and automatic fallback to Tier 0.

## A6 — Personalization

- [x] Add opt-in finished-sentence learning from enabled Write-anywhere apps,
      with incognito/PII exclusions and review/forget through the editor profile.
- [ ] Persist `LocalPersonalization` state locally and load it at startup.
- [ ] Wire accept/reject/undo/ignore signals from suggestions and actions.
- [ ] Add **Pause learning**, **Private mode**, and **Clear personalization** controls.
- [ ] Add an export/delete path for personalization data.
- [ ] Evaluate the bandit offline against a frozen replay before enabling it by default.
- [ ] Add a reset/rollback test.

## A7 — Privacy and release

- [ ] Add `scripts/check-android-privacy.ps1` to CI.
- [ ] Packet-capture the Android and Windows keyboard processes; confirm zero network.
- [ ] Complete Play data-safety answers for overlay, notifications, and model packs.
- [ ] Document the data-flow diagram and threat model in `docs/assistant-privacy.md`.
- [ ] Run the full privacy audit after model integration.
- [ ] Re-run the three Verified workflows before any stable release.

## Immediate local gate

```powershell
cargo test --manifest-path core/Cargo.toml --all-targets
cargo test --manifest-path core/Cargo.toml --no-default-features
cargo test --manifest-path core-ffi/Cargo.toml
cargo test --manifest-path windows-ime/Cargo.toml
cargo test --manifest-path bench/Cargo.toml
cargo run --release --manifest-path bench/Cargo.toml -- --check
npm ci --prefix desktop
npm run build --prefix desktop
npm test --prefix desktop
cargo test --manifest-path desktop/src-tauri/Cargo.toml
$env:JAVA_HOME = "C:\Program Files\Java\jdk-21"
$env:Path = "$env:JAVA_HOME\bin;$env:Path"
Push-Location android
.\gradlew :app:testDebugUnitTest :app:assembleDebug
Pop-Location
powershell -ExecutionPolicy Bypass -File scripts/check-android-privacy.ps1
```

## Known release blockers

- No verified Notepad/Gmail/Word workflow yet.
- No discrete-GPU measurement and no named-app model proof; Qwen2.5-0.5B remains a smoke-tested floor.
- No quality corpus, peak-RSS/battery measurement, publisher signature, or arm64 device run for the model.
- No device test for the Android overlay or selection/share paths.
- TSF English suggestions have a profile, candidate list and accept path; no live Notepad/Chrome UI check yet.
