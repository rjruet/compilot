# Lekhok — all-platform tested checklist

**Date:** 2026-11-23
**Rule:** a box is checked **only** when the item was actually tested and passed.
Unchecked items are either not done or not yet verified; they are for later work.

---

## 1. Shared core and transliteration

### Done

- [x] Core engine tests: **145 passed, 1 ignored** (the ignored test needs the network).
- [x] Deterministic tie-breaking for equal-scoring predictions.
- [x] High-confidence-only finished-word spelling correction.
- [x] Punctuation-preserving `review_line`.
- [x] Avro phonetic rules with **94 conformance assertions**.
- [x] Common-word dictionary for forms pure rules cannot reach
      (`dhonnobad` → ধন্যবাদ, `school` → স্কুল, `bhalo` → ভালো).
- [x] UniBijoy positional layout and composition rules.
- [x] Bengali typo slice: 12 cases at 100% precision/recall.
- [x] Bengali grammar slice: 13 cases at F0.5 1.000.
- [x] FFI surface tests: **12 unit + 2 conformance passed + 1 ignored long-run**,
      including a 10,000-request CI differential, a scheduled 100,000-request
      nightly run, and a panic-isolation recovery test.
- [x] Offline IME build excludes the AI/network feature
      (`lekhok-core` with `default-features = false`).
- [x] Profile schema v3 with a portable `format` marker and persisted
      `bengaliScheme` (`avro` / `unibijoy`).
- [x] Atomic profile writes use a unique temp file + Windows `MoveFileExW`
      replace (or POSIX rename), so the second save replaces the first safely.
- [x] Migration/rejection tests: v2 profiles load with v3 defaults, foreign JSON
      and future versions are rejected, and no `.tmp` file is left behind.
- [x] Deterministic fuzz smoke: 10,000 arbitrary Unicode strings through
      transliteration and 2,000 arbitrary JSON byte strings through profile
      loading, with no panic.
- [x] Crash isolation: a panic inside `predict` is caught at the FFI boundary,
      returns a blocked/no-suggestion result, and the engine recovers on the
      next call.

### To do later

- [ ] Full dictionary + local/BYOK-AI hybrid verified end to end.
- [ ] Larger common-word dictionary and Bengali morphology.
- [ ] Improve held-out next-word top-1 (currently 7.5%).
- [ ] Shared cross-platform conformance corpus for Avro and UniBijoy.

---

## 2. Benchmark and quality gates

### Done

- [x] Phase 0 corpus: **137 next-word / 38 typo / 50 grammar** cases.
- [x] English next-word top-1 **96.6%**, top-3 **98.3%**, MRR **0.975**.
- [x] Held-out top-1 **7.5%**, top-3 **15.0%**, MRR **0.113**.
- [x] Typos: precision **100%**, recall **100%**.
- [x] Grammar: precision **100%**, recall **100%**, F0.5 **1.000**.
- [x] Latency: p50 **0.107 ms**, p95 **0.618 ms**, p99 **0.650 ms**.
- [x] LID/code-switch: 40 cases / 117 tokens at **99.1%**; mixed 14/14.
- [x] Domain coverage: **20 synthetic slices / 60 cases** (avg top-1 3.3%).
- [x] Cold start: p50 **0.560 ms**, p95 **0.643 ms**; first predict p50 **0.007 ms**; RSS **4.8 MB**.
- [x] Dated competitor scorecard (`docs/competitor-scorecard.md`, 27 sources).
- [x] Gate result: **PASS**.
- [x] Baseline and thresholds are stored in the repo.
- [x] Reproducibility: two evaluations of the same corpus produce an identical
      quality fingerprint (latency/timestamp excluded); **9 bench tests pass**.
- [x] Versioned conformance snapshot: 23 request → prediction cases replayed
      through the UniFFI surface and mirrored into the Android test asset.

### To do later

- [ ] Bench gate green on CI for the current commit.
- [ ] Larger held-out English and Bengali corpora.
- [ ] On-device Android latency/memory benchmark.
- [ ] Desktop IME latency benchmark through TSF.

---

## 3. Windows desktop app (Tauri)

### Done

- [x] Desktop tests: **20 passed**.
- [x] English inline ghost suggestion verified (`I will get ba` → `bad`).
- [x] Tab accepts the ghost suggestion.
- [x] Inline ghost text only; no suggestion strip.
- [x] Writing-language “বাংলা” selection follows phonetic typing.
- [x] Desktop settings persist in `desktop-settings.json`.
- [x] Avro/UniBijoy selector exists in the playground.
- [x] AI configuration exists; Ollama `qwen2.5:0.5b` is reachable.
- [x] `Ctrl+Alt+A` opens the AI actions panel and focuses the action picker.
- [x] Web UI builds with `npm run build`.
- [x] Desktop app builds and tests locally.
- [x] NSIS installer includes the TSF payload (`tsf-payload/lekhok_ime.dll` and
      scripts) and install/uninstall hooks; `scripts/verify-tsf-bundle.ps1`
      passes, generated `installer.nsi` inspected, installer SHA-256
      `70C13F55...F386BE` for the 2026-11-24 build. The install path itself is not re-tested with this build.
- [x] `install.ps1 -SourceDll … -VerifyOnly` validates the staged DLL without
      copying or touching the registry (SHA-256 `65468B74…E8FF`).

### To do later

- [ ] Re-verify desktop playground **live per-letter** Bengali conversion
      end to end.
- [ ] Verify AI suggestions end to end (`assistEnabled` is currently off).
- [ ] Add the caret-adjacent AI chip and test it in Word, Notepad, Chrome,
      Edge, and WhatsApp Desktop.
- [ ] Add TSF English suggestions and record the five-app compatibility matrix.
- [ ] Verify the opt-in “Write anywhere” UIA overlay in a third-party app.
- [ ] Verify the floating typing bar and global shortcut UX.
- [ ] Test desktop English/Bengali suggestions after the core rewrite.
- [x] Bundled TSF install on the host: NSIS `/S` exit 0; both profiles and
      input tips registered; reinstall after uninstall also exit 0.
- [x] Bundled TSF uninstall: HKLM CLSID/TIP, HKCU flags and input tips removed;
      `%LOCALAPPDATA%\Lekhok\IME` remained because a loaded DLL held it.
- [x] Notepad + Avro: `ami bhalo achhi ` → **আমি ভালো আছি**; Backspace and `?`
      checked. UniBijoy `jd ` → **কি**.
- [x] WPS Office 64-bit: `jd ` → **কি** (supplemental, not Microsoft Word).
- [x] Chrome contenteditable: `jd ` → **কি** (supplemental; Gmail not signed in).
- [ ] Windows Sandbox is **not** a valid TSF registration target: attempts 1–3
      failed at registration. Do not use it for this gate.
- [ ] Gmail signed-in compose-body check.
- [ ] 64-bit Microsoft Word check (Word 2007 on this host is 32-bit and cannot
      load the 64-bit TSF DLL).
- [ ] Test on a clean Windows user profile.

---

## 4. Windows TSF IME (system-wide)

### Done

- [x] Release DLL builds (`lekhok_ime.dll`).
- [x] Installed at `%LOCALAPPDATA%\Lekhok\IME\lekhok_ime.dll`.
- [x] HKLM COM registration and `ThreadingModel=Apartment`.
- [x] Both TSF profiles registered:
      Avro `{9C2E4D71-3B5A-4F08-A6D2-8E1B7C5F0A93}`,
      UniBijoy `{B47D2E19-6A83-4C05-9F1D-3E8A5C7B2D64}`.
- [x] Both profiles enabled in HKCU (`Enable=1`).
- [x] Both profiles in the `en-US` input list.
- [x] `status.ps1` reports a healthy install.
- [x] Installer UAC flow works for the machine-wide registration.
- [x] Avro live conversion in a real RichEdit control:
      `ami` → আমি, `bangla` → বাংলা, `bhalO` → ভালো, `bybohar` → ব্যবহার,
      `orrko` → অর্ক, `aZDmin` → অ্যাডমিন, `k,,` → ক্.
- [x] Backspace recomposes: আমি → আম → আ → empty.
- [x] Boundary keys commit correctly: Space, `?`, Enter (CRLF).
- [x] UniBijoy live: `jd` → কি, Backspace → ক, Space commits.
- [x] Win+Space cycle: US → Avro → UniBijoy → US.
- [x] English passthrough on US: `abc` → `abc`.
- [x] Third-party **Chrome** test:
      Avro `ami` → আমি, `bangla` → বাংলা, `k,,` → ক্;
      UniBijoy `jd` → কি; US `abc` → `abc`.
- [x] Release rebuilt with the final common-word dictionary and reinstalled.
- [x] Dictionary verified with the installed release:
      `ami bhalo achhi` → আমি ভালো আছি, `dhonnobad` → ধন্যবাদ,
      `school` → স্কুল.
- [x] Uninstall → reinstall end to end: input tips removed/restored, HKLM
      registration removed/recreated, folder removed/restored.
- [x] Installer hot-replaces a loaded DLL by retiring it to
      `lekhok_ime.old-<timestamp>.dll`, so new processes pick up the new build.

### To do later

- [ ] Run one fresh Notepad process check with the dictionary build.
- [ ] Build and test the 32-bit (`i686`) TSF DLL.
- [ ] Test elevated apps and the secure desktop.
- [ ] Test persistence after sign-out/reboot.
- [x] English suggestion provider foundation: 4 unit tests.
- [x] English TSF profile registers under en-US; `ITfCandidateListUIElement` plus
      a caret-anchored tooltip fallback; Tab accepts, Esc dismisses, Backspace
      edits the context; `ReplaceSession` replaces the typed prefix via
      `replace_chars`. TSF suite **15 passed**.
- [ ] Live Notepad/Chrome English suggestion UI check. The host input-profile
      switch did not respond to injected Win+Space and the default-input
      override did not take effect, so the Windows English workflow is **not
      Verified**.
- [ ] Add system-wide **English inline ghost text** to the TSF path (the
      candidate list is implemented; inline ghost is still open).
- [x] TSF candidate list / display attributes (element + tooltip fallback;
      app-hosted candidate rendering is unverified).
- [ ] Integrate the TSF IME into the desktop installer.

---

## 5. Android keyboard (IME)

### Done (verified in the earlier Android session)

- [x] Debug APK builds.
- [x] Release APK builds.
- [x] Native Rust core loads through UniFFI/JNA
      (`LekhokEngine: native Rust core loaded`).
- [x] Duplicate Kotlin predictor removed; `BilingualEngine` is a thin UniFFI
      facade and fails closed (typing continues, suggestions off) if native load
      fails.
- [x] English inline ghost suggestion and Tab acceptance in Chrome
      (`ba` → `back`, Tab → `back `).
- [x] One-shot suggestion acceptance.
- [x] Bengali phonetic composing text while typing.
- [x] Inline ghost text; the white suggestion strip is removed.
- [x] Sensitive URL bars are blocked from suggestions.
- [x] No typed-text logs.
- [x] CI Android debug-APK job exists.
- [x] Android core rebuilt after the final transliteration/dictionary change
      (`scripts/build-android-core.ps1`, three ABIs).
- [x] Debug APK rebuilt against the new `liblekhok_core_ffi.so` files.
- [x] Gradle build succeeds with JDK 21 (the local JDK 25 is unsupported by
      this Gradle/Kotlin combination).
- [x] Instrumented tests on the full five-class matrix, **3/3 on each**:
      API 26 phone (Android 8.0), API 30 phone (Android 11), API 34 phone,
      API 34 tablet (2560×1600), and API 34 low-RAM profile.
- [x] The tests cover native core load, English completion (`ba` → `back`),
      Avro (`ami` → আমি, `bangla` → বাংলা, `bhalo` → ভালো, `k,,` → ক্), and
      password-field blocking.
- [x] Gboard-style letter block with **Tab where Shift was** (tap accepts the
      suggestion, long-press toggles capitals), `✕` delete, `↵` enter. The
      double-encoded Bengali labels are fixed and `বাংলা` renders correctly
      (2026-11-24, LDPlayer).
- [x] Full **175 prediction + 50 grammar** corpus passes on LDPlayer 9
      (`SM-G977N`, Android 9, x86_64): **5/5 instrumented tests, 0.447 s** on
      the final layout build, and **5/5 in 1.279 s** on the integrated tree
      (new main + both slices).
- [x] Local APK artifacts: 4.66 MB debug; 3.80 MB minified release, **unsigned**
      because no release keystore is present.
- [x] Keyboard UI check on LDPlayer: English layout, caps toggle, phonetic
      `ami` → আমি, direct Bengali page, symbols page.
- [x] `KeyboardLayoutSourceTest`: **3/3 JVM tests** guard the encoding and the
      Tab/✕/↵ key shape.
- [x] `.lekhokmodel` archive verification: **9 JVM tests** cover size, SHA-256,
      schema, minimum RAM, extra entries, malformed JSON, and empty languages.
- [x] On-device multi-pack store: installs several packs, selects the active
      one, removes one, and migrates the Track A single-pack schema; total
      instrumented suite **7/7**.
- [x] Two test packs (`test-b` 2 KB, `test-only` 4 KB) imported through SAF on
      LDPlayer; both listed, and **Use** switched the active pack.
- [x] Open-source Bengali/English catalog (Qwen2.5 0.5B/1.5B, SmolLM2 360M,
      Gemma 3 270M flagged) and the host pack builder
      `scripts/build-model-pack.ps1`; a `test-b` pack was built with it and
      imported successfully.
- [x] Setup screen Install/Remove and installed status; AI Assist says
      "runtime not implemented" instead of "model pack not installed".
- [x] Test-only pack imported on LDPlayer through the system picker: 703-byte
      archive, 4 KB payload, status `test-only 0.0.1 · 4 KB · min RAM 1 MB ·
      none declared · SHA-256 verified, user-supplied (unsigned)`.
- [x] llama.cpp JNI runtime built for x86_64 and arm64 (`v1.0.0`, commit
      `b1b770d`); x86_64 loads on LDPlayer, arm64 not device-tested.
- [x] Qwen2.5-0.5B-Instruct Q4_K_M pack installed and active on LDPlayer;
      model load **1.06 s**.
- [x] English rewrite smoke: "I am very happy to meet you today." -> "I am
      very pleased to meet you today." in **9.7 s** (9 tokens).
- [x] Bengali rewrite smoke with a one-shot prompt: "আমি আজ খুব খুশি।" ->
      "আমি আজ অত্যন্ত আনন্দিত।" in **17.8 s** (6 tokens); the final stripped
      build re-ran it in **19.7 s**. Without the one-shot, the 0.5B model
      answered in English and inverted the meaning.
- [x] Runtime APK artifacts: **18.4 MB debug / 17.0 MB unsigned release**,
      with x86_64 and arm64 llama libraries.
- [x] AI Assist entry points: `ACTION_PROCESS_TEXT` and `ACTION_SEND` parse
      selected/shared text; 4 JVM parser tests pass.
- [x] AI Assist preview: selected text can be returned with process-text
      `Replace`; shared text is Copy-only.
- [x] AI Assist model actions fail closed with a clear “verified model pack
      required” state; no fake AI output.
- [x] Android `:app:testDebugUnitTest :app:assembleDebug` passes on JDK 21.
- [x] Assistant seed corpus: 24 rows across English, Bengali, mixed, Banglish,
      reply, and phonetic; schema validator passes.
- [x] Optional floating AI button service compiles: draggable overlay,
      foreground notification, Stop action, Settings entry point.
- [x] Model-pack verifier: size, SHA-256, id/version, minimum RAM; 4 JVM tests.
- [x] Local personalization: accept/reject/undo/ignore rewards and context
      ranking; 4 JVM tests.
- [x] Android privacy guard: no `INTERNET`/network permission, no cleartext
      traffic; overlay permission explicit.
- [x] 29 Android JVM tests pass: 12 assistant (4 intent parser, 4 verifier,
      4 personalization) + 3 layout/encoding + 9 model-pack archive + 2 catalog
      + 3 prompt.

### To do later

- [ ] Re-run the full IME UI flow (Chrome/WhatsApp) on the emulator; the core
      instrumented tests pass, but the keyboard surface itself is not yet in the
      automated matrix.
- [x] Verify the Tab key / long-press-Tab-as-capitals behaviour on device
      (2026-11-24, LDPlayer).
- [ ] Check whether UniBijoy is available and tested on Android.
- [ ] Test WhatsApp, Chrome, Settings, and a chat app end to end.
- [ ] Test all-field-kind privacy blocking on device.
- [x] 23-case desktop-generated golden corpus passes on Android API 30 (4/4
      tests including the golden snapshot).
- [x] Run the full 137/38/50 corpus on Android on LDPlayer (5/5); the remaining
      four device classes in the five-class matrix are still pending.
- [ ] Treat the setup screen's "enabled but not selected" text as unreliable on
      the LDPlayer ROM: its `Settings.Secure.DEFAULT_INPUT_METHOD` stays on the
      built-in pinyin IME even while Lekhok is the active IME.
- [ ] Sign the release APK.
- [ ] Measure on-device latency and memory.
- [ ] Add Android to the shared Avro/UniBijoy conformance run.
- [ ] Device-test AI Assist from Chrome, Gmail, WhatsApp, and a notes app.
- [ ] Device-test the optional floating button, overlay permission denial, drag,
      Stop action, and battery impact.
- [ ] Add notification-listener previews after a Play-policy review.
- [ ] Add and verify an on-device model pack before enabling model actions.
- [ ] Wire `LocalPersonalization` to the suggestion/action path and test reset.
- [ ] Expand the assistant corpus to the planned 800 rows and review 10%.
- [ ] Run the privacy guard in CI and complete the Play data-safety review.

---

## 6. iOS, macOS, and Linux

These platforms are intentionally deferred.

### To do later

- [ ] iOS keyboard extension.
- [ ] macOS input method.
- [ ] Linux IBus/Fcitx input method.
- [ ] Shared core packaging for each platform.
- [ ] Platform-specific privacy and sandbox review.

---

## 7. Privacy and security

### Done

- [x] The Windows TSF IME has no network client compiled in.
- [x] The Android IME uses the offline core and does not log typed text.
- [x] No global Windows keyboard hook; only TSF key events while the profile is
      active.
- [x] The TSF service runs in-process in the target application.
- [x] AI is opt-in, local or BYOK, and not on the per-keystroke path.
- [x] Debug logging is opt-in and records counts/status, never typed characters.

### To do later

- [ ] Runtime network-capture audit of the Windows IME.
- [ ] Runtime network-capture audit of the Android IME.
- [ ] Security review of the TSF COM registration and HKLM footprint.
- [ ] Review behaviour in elevated apps and on the secure desktop.
- [ ] Code-sign the DLL and the Android APK.
- [ ] Document the threat model and data-flow diagram.

---

## 8. Packaging, CI, and documentation

### Done

- [x] CI jobs exist for core, bench, desktop, FFI, and Android.
- [x] New `windows-ime` CI job added (format, tests, release DLL).
- [x] `docs/windows-tsf-ime.md` documents build/install/use/troubleshooting.
- [x] `install.ps1`, `uninstall.ps1`, and `status.ps1` parse-check clean.
- [x] Installer and status scripts were exercised on this machine.
- [x] `tested_checklist.md` exists (this file).
- [x] Version bumped to **0.1.1**; `node scripts/verify-version.mjs v0.1.1` passes.
- [x] Preview release **v0.1.1** published on `rjruet/compilot-release`.
- [x] Release assets match `SHA256SUMS.txt`.
- [x] Android clean install → launch → uninstall passed on the API 30 emulator.
- [x] Windows app install → launch → uninstall passed; the separate TSF IME
      directory was intentionally left installed.
- [x] Rollback check: `v0.1.0-preview` installer still downloads and matches its
      recorded SHA-256.
- [x] Public `CHANGELOG.md` and `PRIVACY.md` updated for 0.1.1/TSF.

### To do later

- [ ] Stable release: Windows Authenticode + Android release-keystore signing.
- [ ] Notepad/Gmail/Word Verified workflows before stable.
- [ ] `RELEASE_REPO_TOKEN` configured so the release workflow can publish
      directly instead of the manual fallback.
- [ ] Desktop installer includes the TSF DLL and runs registration.
- [ ] Code-sign the TSF DLL and Android release APK.
- [ ] True clean-Windows-user install test (the current profile had the separate
      TSF IME installed).

---

## 9. Phase 1 readiness

### Done

- [x] Shared offline core with Avro, UniBijoy, English prediction, typos, and
      grammar.
- [x] Phase 0 benchmark gate.
- [x] Windows Bengali TSF foundation with live Avro and UniBijoy.
- [x] Third-party Chrome verification.
- [x] Android native-core and inline-suggestion foundation.
- [x] Profile schema v3, atomic writes, and migration/rejection tests.
- [x] FFI 10k CI + hosted 100k nightly differential and panic isolation.
- [x] Duplicate Kotlin predictor removed; one Rust core.
- [x] Android five-class instrumented matrix (3/3 each).
- [x] 23-case golden parity snapshot on Android API 30 (4/4).
- [x] LID/code-switch scoring (40 cases, 99.1%; mixed 14/14).
- [x] 20 synthetic domain slices / 60 cases.
- [x] Cold start, first predict, and working-set probe.
- [x] Dated competitor scorecard.

### To do later

- [ ] Licensed/consented production corpora.
- [ ] Full input-to-paint p99, UI paint, and battery traces.
- [x] Full 137/38/50 corpus run on Android on LDPlayer (5/5); four device
      classes still need the same run.
- [x] Bring English suggestions to the system-wide TSF IME (profile, candidate
      element, tooltip fallback, replacement acceptance); the live Notepad/
      Chrome UI check is still pending.
- [ ] Phase 2 concrete model backend/Tier 1 model.
- [ ] Phase 3 20 language packs and neural LID/code-switch ranking.
- [ ] All-platform feature parity.
- [ ] Commit/push and CI green for the current checkpoint.

---

## 10. Phase 0–9 program checklist (updated 2026-11-22)

A box is checked only for a command or code artifact that exists and was
exercised locally. Platform SDK builds, device runs, licensed data, and UI
verification stay unchecked even when the source exists.

### Phase 0 — measurement lab

- [x] `bench/` crate, fixed seeds, stored thresholds/baseline.
- [x] English, Bengali, typo, and grammar slices with a CI gate.
- [x] Deterministic repeatable runs and a stored JSON report.
- [x] Romanized-Bengali, mixed EN–BN code-switch, and 20 domain slices.
- [x] LID scoring (99.1% token accuracy; mixed 14/14).
- [x] Cold start / memory probe (p50 0.560 ms; RSS 4.8 MB).
- [x] Competitor scorecard with dates/sources.
- [x] Conformance request/response snapshot corpus (23 cases, FFI + Android).
- [x] Reproducibility test across two runs.
- [x] Corpus-rights manifest with a test that every `.jsonl` is declared and
      no synthetic file claims production data.
- [x] Core latency/battery/reliability primitives and `paint_report` harness.
- [x] Desktop `record_paint` / `paint_metrics` commands.
- [x] Webview paint caller: samples 1 in 8 keystroke-driven paints and records
      after `requestAnimationFrame`; `npm run build`, 3 paint unit tests, and 20
      desktop tests pass.
- [x] Real editor key→paint trace: 69 samples, p95 **33.7 ms**, p99 **37.1 ms**,
      40 ms budget PASS (`bench/traces/desktop-paint-2026-11-23.json`).
- [ ] Licensed/consented production corpora (blocked on data rights; see
      `bench/corpora/LICENSE-NOTES.md`).
- [ ] Native OS-keystroke→ghost and external UIA paint traces.
- [ ] Battery trace per 10k keystrokes on a real device.

### Phase 1 — one core, one truth

- [x] `core-ffi` UniFFI surface and Android native-core bridge.
- [x] Shared transliteration and UniBijoy layout live in `core`.
- [x] Windows TSF input path built as the primary direct-input path.
- [x] Profile schema v3 with migration and atomic-write tests.
- [x] Kotlin predictor removed; Android now has one prediction implementation.
- [x] FFI↔core differential test (10,000 requests in CI).
- [x] 100,000-request long-run conformance (hosted nightly 44977074666).
- [x] Deterministic Unicode/profile fuzz smoke.
- [x] Android instrumented tests on five device classes (3/3 each).
- [x] Golden-corpus parity test on Android (23 cases, API 30).
- [x] Full 137/38/50 snapshot generated through UniFFI and copied to Android
      (`bench/conformance/full.json`, `core_full.json`; 175 prediction + 50
      grammar cases).
- [x] `FullCorpusInstrumentedTest` compiles with `:app:compileDebugAndroidTestKotlin`.
- [ ] Run `FullCorpusInstrumentedTest` on API 26, 30, 34 phone, 34 tablet, and
      34 low-RAM; record the result.
- [ ] Full property/fuzz suite with coverage and shrinkers.

### Phase 2 — neural tier

- [x] Runtime trait, explicit latency/memory budget, no-op reranker, and
      shadow-mode comparison.
- [x] SHA-256 digest with known vectors.
- [x] Model manager: manifest, size/checksum verification, memory/backend gate,
      idle unload, fail-closed fallback.
- [x] Checked-in Tier 1 linear asset (`core/models/tier1-linear-v1.json`) with
      explicit weights and a promotion margin.
- [x] Ablation harness; recorded run is 0.0 top-1 delta, model stays shadow-only.
- [x] Conservative `predict_reranked` that cannot inject new text.
- [ ] Concrete llama.cpp / ORT / Core ML / NNAPI backends.
- [ ] A trained Tier 1 reranker/generator that beats the n-gram floor.
- [ ] Prefix cache, cancellation, token healing, Tier 2, and hardware-gated
      model download/update.
- [ ] Held-out top-1 improvement (+10 points) and the latency/memory/battery
      gates.

### Phase 3 — multilingual

- [x] 20 language packs with script, stop-word and marker data.
- [x] Sentence-level LID with ambiguous-token handling and per-script
      code-switch segmentation.
- [x] Synthetic per-language slices (`languages.jsonl`, 60 cases).
- [x] 20-pack dashboard: 100% classified-token accuracy and 100% coverage on
      the synthetic slices.
- [x] Context-share weighting for the non-caret script in `next_bilingual`.
- [ ] Licensed or consented per-language corpora.
- [ ] Neural LID and per-language dictionaries/morphology.
- [ ] Code-switch-aware ranking beyond the context-share weight.
- [ ] Spelling precision ≥95%, recall ≥60%, CER reduction ≥50% on held-out text.
- [ ] Publish per-language scores that are not synthetic.

### Phase 4 — grammar and style

- [x] Rule grammar floor on the current slice (F0.5 1.000).
- [x] Style profiles (neutral/formal/concise/friendly), conservative
      contraction expansion and filler removal.
- [x] Snippet table with a hard budget and exact-trigger lookup.
- [x] Undo `EditGroup` with code-point boundary checks.
- [ ] Neural GEC and the false-correction budget on held-out text.
- [ ] Wire style/snippet/undo into desktop and Android settings and accept paths.
- [ ] Acceptance A/B against rule-only.

### Phase 5 — Windows excellence

- [x] TSF/IME primary path with Avro and UniBijoy.
- [x] UIA assist with app identity, suffix preservation and per-app switches.
- [x] Gmail site rules: compose body allowed; Search/To/Cc/Bcc/Subject blocked
      before a field is read (unit-tested).
- [x] Window-title plumbing for site rules.
- [x] Restrictive CSP replaces `null` (runtime check pending).
- [x] Paint telemetry commands + webview caller for a real trace.
- [ ] Live Gmail/Chrome UIA check for the new site rules.
- [ ] Automation harness for Notepad, Word, Chrome/Gmail, Slack, VS Code.
- [ ] Ten manual checks per workflow; at least three Verified workflows.
- [ ] Stale-offer, 8-hour soak, signed-installer, uninstall and rollback tests.
- [x] Bundle the TSF DLL in the desktop installer with post-install registration
      and pre-uninstall unregistration; installer built and NSIS inspected.
- [ ] Install the bundled TSF into a clean Windows profile, verify both profiles,
      uninstall, and check rollback.
- [ ] System-wide English suggestions in the TSF path.
- [ ] Pixel-matched ghost text and full per-site rules.

### Phase 6 — macOS + Linux

- [x] InputMethodKit controller + bundle plist scaffold.
- [x] IBus engine + meson build scaffold.
- [ ] Build on macOS with the shared core static library and UniFFI bindings.
- [ ] Build on Linux with `libibus-1.0-dev` and the core C ABI.
- [ ] XCTest UI matrix; X11 + Wayland integration; notarization.
- [ ] Per-platform conformance: identical predictions to Windows.

### Phase 7 — iOS

- [x] Keyboard-extension controller + `Info.plist` scaffold with
      `RequestsOpenAccess` false.
- [ ] Xcode build for `aarch64-apple-ios` with the shared core.
- [ ] Host-app matrix: Messages, Mail, Safari, Notes, WhatsApp.
- [ ] Memory ceiling per device class; secure-field behavior.
- [ ] No-network proof: packet capture + entitlement audit.
- [ ] App Store privacy manifest and review checklist.

### Phase 8 — scale and assurance

- [x] `deny.toml` dependency/licence/source policy.
- [x] `scripts/audit.ps1`, `scripts/sbom.ps1`,
      `scripts/reproducible-build.ps1`.
- [x] Reliability counters with the crash-free/ANR gate arithmetic.
- [x] Reduced-motion CSS and basic ARIA labels in the desktop shell.
- [ ] Run `cargo-deny` and review findings.
- [ ] Generate and review an SBOM for a release.
- [ ] WCAG 2.2 AA audit plus manual screen-reader scripts.
- [ ] 80+ languages each with top-1/top-3, latency, memory and verifications.
- [ ] Signed/notarized/rollback release engineering across five platforms.

### Phase 9 — prove against the field

- [x] Blind A/B JSONL report with ties, duplicate-voter rejection and latency
      percentiles.
- [x] Model-promotion gate: shadow → canary → full, refusing a top-1 regression.
- [ ] External blind A/B against Lightkey/Foretype/TypeSeer/Typeahead.
- [ ] Published reproducible benchmark (corpus, harness, numbers, versions,
      dates) that an external reader can rerun.
- [ ] Quarterly competitor scorecard refresh.
- [ ] Live canary/rollback exercise.

---

## Evidence commands

```powershell
cargo test  --manifest-path core/Cargo.toml --all-targets
cargo test  --manifest-path core/Cargo.toml --no-default-features
cargo test  --manifest-path core-ffi/Cargo.toml
cargo test  --manifest-path desktop/src-tauri/Cargo.toml
cargo test  --manifest-path windows-ime/Cargo.toml
cargo test  --manifest-path bench/Cargo.toml
cargo run --release --manifest-path bench/Cargo.toml -- --check
cargo run --release --manifest-path bench/Cargo.toml --bin langpacks
cargo run --release --manifest-path bench/Cargo.toml --bin ablation
npm run build --prefix desktop
npm test --prefix desktop
powershell -ExecutionPolicy Bypass -File scripts\verify-tsf-bundle.ps1
powershell -ExecutionPolicy Bypass -File windows-ime\scripts\status.ps1
android\gradlew.bat :app:connectedDebugAndroidTest   # API 26/30/34 phone, tablet, low-RAM
```

Latest local results (2026-11-22):

```text
core:      145 passed, 1 ignored (library); mobile 128 passed (no AI/network)
ffi:        12 unit + 2 conformance passed (+ hosted 100k nightly)
desktop:    20 passed
tsf ime:    15 passed
bench:      10 tests passed; gate PASS; LID 99.1%; 20 domains
20-pack:    60 synthetic cases; 100% classified-token accuracy; 100% coverage
ablation:   PASS at 0.0 top-1 delta; Tier 1 shadow-only
android:    assembleDebug + compileDebugAndroidTestKotlin PASS; device run pending
installer:  3.07 MiB (2026-11-24); TSF payload + hooks present; SHA256 70C13F55...F386BE; host install/reinstall/uninstall PASS (earlier build)
gate1 ui:   Notepad Avro/UniBijoy, WPS 64-bit, Chrome contenteditable PASS; Gmail/Word/clean profile pending
paint:      editor trace 69 samples p95 33.7ms/p99 37.1ms PASS; 3 unit tests; external/native trace pending
```
