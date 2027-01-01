# Lekhok implementation status

**Snapshot date:** 2027-01-01 (App-owned admin-free Lekhok Keyboard — English, Avro, UniBijoy, optional UniBijoy Old — with non-activating SendInput typing, shared Rust layout engine, privacy/read-only/blocked/disabled-app gates and no TSF/registration/UAC/admin; installer TSF payload/hooks/staging removed and verifier asserts absence; optional non-elevated legacy user cleanup; prior 2026-12-31 correction-aware fast AI suggestions: one `Assist` request for span fixes + continuation from corrected text, editor and OS ghost, sized local budgets and shorter idle gates; caret-menu Apply path made explicit per reader with a verified Scintilla whole-field path and Copy-only fields without a safe writer; BYOK cloud smoke in Notepad/Notepad++); **latest automatable Gate 1:** 2027-01-01 (local code/build + live Lekhok Keyboard checks only — no workflow Verified).

**Current desktop state (2026-12-19):** the UIA ghost has ranked alternatives and a cycle key, rebindable Shift/Ctrl chords, host-font matching, language lock, caret-unknown suppression, an all-eligible-apps master switch with a per-app opt-out (the explicit allow-list mode remains), opt-in incremental word/phrase learning plus local accepted-suggestion learning, and a configurable "Suggest now" global shortcut. The Write-anywhere ghost is local-first: learned words, two-character word completions and phrase continuations from the local profile paint immediately and stay the primary suggestion; when learned data has no offer, deterministic local then shared dictionary prefix completion can supply the suggestion, and automatic AI ghost/proofread waits for a quiet line with no local suggestion (a local miss) before running instead of racing the local offer. The local-model path now has a curated Qwen catalog with verified downloads, streaming and cancellation, a 4K KV prefix cache, opt-in visible-window context, a bundled and measured Vulkan runtime, per-app tone, session ghost metrics, a stable themed non-activating caret action popup that works on the whole focused field (up to 8,000 characters) or the selected text with explicit whole-field/selection Apply, Copy and animated busy icon states, and Settings → Updates with manual Update now, opt-in Auto-update, and automatic available-update notices. The explicit meaning shortcut uses installed local pack → shared side dictionary cache → optional Google Translate web dictionary → an independent meaning/translation AI source (`Off` / active `Local model pack` / configured `Cloud endpoint (BYOK)`, off by default for fresh installs and migrated once from legacy `assistAiSource`); its popup shows non-activating via Win32 `SW_SHOWNOACTIVATE`, reads Notepad++/SciTE selections directly through Scintilla messages, and guards UIA/clipboard/caret capture by the original foreground PID. The floating bar selects three Bengali boards (sign-first UniBijoy, historical UniBijoy Old with AltGr, and Avro) and `Ctrl+Alt+B` cycles them. Settings → Backup & Sync protects the learned profile with Windows DPAPI at rest and offers passphrase-encrypted `.lekbackup` export/import plus explicit opt-in encrypted Google Drive backup/sync. Settings now separates **Sync** and **Backup**: Sync uses the built-in `lekhok-sync` Google OAuth desktop client automatically (no OAuth fields in Settings; each user signs in with their own Google account) and one visible `app.lekhok.desktop` folder per Google account with one shared encrypted snapshot auto-merged across all devices on that account (`drive.file` scope, per-field clocks/tombstones, ETag conflict retry, explicit folder confirmation); Backup handles local encrypted manual backup/restore. Settings → Issues adds direct GitHub issue management: collected metadata-only issues use stable IDs; the Windows issue popup offers Fix/Report/Close; Report and Report Now create one scrubbed metadata-only public issue in `rjruet/compilot-release` via a fine-grained token stored only in Windows Credential Manager; Sent #number links are tracked and failures remain retryable; Settings -> Issues lists open GitHub issues on open/Refresh (closed issues and pull requests excluded) and removes the old preview/consent/prefilled-browser flow. Named-app ghost checks pass in Notepad, Notepad++, Chrome, Gmail and Edge; line-end undo, named-app live checks for the latest popup/update changes, TSF English candidate and signing still block a Verified workflow, so no compatibility row is Verified.
**Latest desktop slice (v0.1.35-preview, 2026-12-23):** local Tier 0 is now optimistic and off the UIA loop: the assist loop only enqueues a snapshot on the first observed change to a single latest-wins `lekhok-ghost-local` worker with sequence/generation freshness checks after hook setup, a 400 ms snapshot cache keyed by full local inputs, and no local ghost-paint idle wait (automatic AI keeps its separate quiet/idle gates). Typo/grammar work is faster: `DictionaryLexicon` pre-decodes frequency-ranked correction candidates, keeps a bounded per-word typo memo, and `last_typo_fix` scans nearest/last word backwards; `Engine::finish_word_fix` applies the same privacy/language/prefix rules without a second full prediction; `DictionaryState` drops duplicate parsed pack retention; editor `inline_corrections` is async; playground local correction idle is 80 ms (was 300 ms). Anti-flicker: `assist.html` has no `ghost-in` fade/opacity reset, caches payload/chips and only rewrites changed styles/badges/chips; Rust skips identical Tauri show payloads and unchanged `SetWindowPos` boxes; same-field stale clears remove the hook immediately but keep the mapped overlay's previous pixels until the replacement/empty result arrives. Metadata-only diagnostics add local worker/cache/build and overlay skip counters; debug traces record startup profile/dictionary timing. Full gate evidence is in the 2026-12-23 `0.1.35-preview` row of `tested_checklist.md` and release notes `docs/release-notes/0.1.35-preview.md`; named-app local-offer/flicker/DPI checks and workflow **Verified** remain pending.

**Previous desktop slice (v0.1.34-preview, 2026-12-22):** `assist.html` now matches the playground's single faint, regular-weight inline ghost (no inline source pill, key hint, counter or secondary line); all seven color palettes plus Auto are faint theme tints applied live to both the playground and external overlay, with the old Bold ghost control retired/hidden while keeping settings-file compatibility. The overlay window uses `.shadow(false)` to remove the white rounded card/shadow. A small top-caret `LOCAL`/`AI` badge (with alternative count) reports source; fix chips use playground square-bracket styling (`[ old → new ]`, dashed AI border). Host typography/geometry is normalized to CSS logical pixels: UIA FontSize is treated as points (live Chrome check: 12pt reported for 16px CSS), Scintilla style size/italic/underline and `SCI_TEXTHEIGHT` are read for Notepad++/SciTE (observed style 0 = 10pt → 13.33 CSS px, 18px line height at 100%), and the ghost anchors to the caret/line-box top using host line height instead of a guessed bottom-minus-font offset. Qwen3 `/no_think` moved to the end of the user turn after the typed text, restoring local AI continuations (`AI done ok=true` in live debug logs); explicit Ctrl+Space cycles offers, requests cache-bypassed forced AI variants, queues behind busy work, waits boundedly behind local proofread, appends beside fix chips without replacing them, and holds the AI worker slot through result processing. Privacy/sensitive/read-only/app/accept guards remain intact. Full gate evidence is in the 2026-12-22 `0.1.34-preview` row of `tested_checklist.md` and release notes `docs/release-notes/0.1.34-preview.md`; named-app matrix and workflow **Verified** remain pending.

**Earlier desktop slice (v0.1.15-preview, 2026-12-16):** learned prefix buckets bound completion lookup in the shared core; local offers paint on the first observed line change and completed words are also learned at word boundaries (chat Send capture). The overlay showed `Local` / `AI` / `AI fix` source badges and a visible secondary AI lane (drafting placeholder, streamed continuation, then ready alternate) while a local suggestion stays primary; that inline secondary lane and inline source pills were replaced by the single line + top-caret badge in v0.1.34-preview. A separate opt-in **Proofread with AI** pass aligns corrected text into exact single-token `old → new` fix chips (`OfferOrigin::AiFix`, never learned, never replacing local/fix chips; multi-token/word-count rewrites rejected). Metadata-only diagnostics (`assist_diagnostics`) report app, reader, gate, counts, timing and hide reasons with no text/titles/URLs/keys/paths; text-bearing traces were scrubbed. Notepad++ Scintilla reads text before the caret and its suffix for span-safe mid-line fixes; Chromium contenteditables (WhatsApp Web) gain a bounded raw-view fallback and Chat classification. No live named-app UI acceptance was run for this slice.

**Scope:** the Phase 1 correctness slice, the Phase 2 DPAPI/encrypted-backup slice, the Phase 3 opt-in metadata-only GitHub issue reporting slice (now direct GitHub issue management), the Phase 4 shared `app.lekhok.desktop` Drive sync + Sync/Backup UI slice, its built-in Google OAuth client defaults and simplified Sync settings UI in [implementation-plan.md](../implementation-plan.md), the app-owned admin-free Lekhok Keyboard input path (legacy `windows-ime/` TSF tooling is developer-only and not bundled or installed), the completed Windows integration slice (OpenCode provider lanes, local model packs, native caret AI icon with animated busy state, stable whole-field caret popup, local-first/AI-alternate ghost routing and in-app updater), and the roadmap in [verdict-1.md](opencode/verdict-1.md).
**Build:** desktop v0.1.39-preview (Tauri v2, Windows; app-owned Lekhok Keyboard; installer excludes TSF payload/hooks), Android IME v0.1.39-preview, legacy `windows-ime/` TSF developer tooling v0.1.10-preview (not bundled or installed).

Status vocabulary (same as `gaps.md`):

- **Verified** — passed the `gaps.md` §2.5 UI checks in the named app.
- **Partial** — implemented, with a specific known limitation or missing verification.
- **Untested** — not exercised at all yet.

A passing build or unit test is **not** a compatibility result. Nothing is marked Verified
without a real UI check.

The source repository `rjruet/compilot` is public; public builds and public
issues live in `rjruet/compilot-release` (public, Issues enabled).
`.github/workflows/ci.yml` runs on every push, `main` pushes build the Windows
installer, and `.github/workflows/release.yml` publishes tagged or manually
approved builds to `rjruet/compilot-release`. Hosted CI passes with the Node 24
action majors (run 44924661810), including the NSIS installer and debug APK.
See `docs/release-setup.md` for the secrets and signing setup.

- **Preview release published (v0.1.31-preview, 2026-12-19T13:40:38Z):**
  PR #118 merged as `ce8c064` and release prep PR #119 merged as `d35727c`;
  tag `v0.1.31-preview` pushed; release run **50493619886** succeeded and
  published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.31-preview as a
  pre-release. Every downloaded asset matched `SHA256SUMS.txt`: installer
  `0f1ca0ee…` 11,912,223 bytes; portable ZIP `8c516e17…` 6,257,349 bytes
  (contains `lekhok-desktop.exe` 18,249,728 bytes); APK `3c7c1d83…` 20,118,449
  bytes (contains `assets/local-models.json` and all three ABI core libraries);
  standalone EXE `105efede…` 18,249,728 bytes. Standalone EXE `--build-info`
  reports `version=0.1.31-preview` / `ghost_model=gpt-6-luna` /
  `google_oauth_client=builtin` / `google_oauth_client_secret=embedded`;
  Authenticode `NotSigned` (installer also `NotSigned`); signing notes
  `Unsigned preview` / `Debug key (preview only)`. Both repositories remain
  public with Issues enabled. Live named-app/installed clean-profile/five-device
  Android instrumented checks remain pending; no workflow is **Verified**.
- **Preview release published (v0.1.30-preview, 2026-12-19T10:42:40Z):**
  PR #116 merged as `60c8300`; tag `v0.1.30-preview` pushed; release run
  **50476926621** succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.30-preview as a
  pre-release. Every downloaded asset matched `SHA256SUMS.txt`: installer
  `c47769ca…` 11,992,526 bytes; portable ZIP `973d068d…` 6,369,161 bytes
  (contains `lekhok-desktop.exe` 18,537,472 bytes); APK `db2a5419…`
  20,118,449 bytes (contains `assets/local-models.json` and all three ABI core
  libraries); standalone EXE `1e4a0e09…` 18,537,472 bytes. Standalone EXE
  `--build-info` reports `version=0.1.30-preview` / `ghost_model=gpt-6-luna` /
  `google_oauth_client=builtin` / `google_oauth_client_secret=embedded`;
  Authenticode `NotSigned`; signing notes `Unsigned preview` /
  `Debug key (preview only)`. Both `rjruet/compilot` and
  `rjruet/compilot-release` remain public with Issues enabled. Live checks
  (open-only Issues panel showing 0 open / 34 closed, Keyboard shortcuts panel,
  remembered Drive passphrase/interval/startup catch-up/Lock/Disconnect with a
  real Google account, real provider auth/quota/reasoning, updater, installed
  public-artifact/clean-profile and five-device Android instrumented rerun)
  remain pending; no workflow is **Verified**.
- **Preview release published (v0.1.29-preview, 2026-12-18T18:18:27Z):**
  PR #110 merged as `ef4fb8e`; tag `v0.1.29-preview` pushed; release run
  **50357504358** succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.29-preview as a
  pre-release. Every downloaded asset matched `SHA256SUMS.txt`: installer
  `da9b755b…` 11,931,901 bytes; portable ZIP `f7445a3b…` 6,296,971 bytes
  (contains `lekhok-desktop.exe` 18,344,448 bytes); APK `7b31df8c…`
  20,099,675 bytes; standalone EXE `f5c3a9a1…` 18,344,448 bytes. Standalone
  EXE `--build-info` reports `version=0.1.29-preview` /
  `ghost_model=gpt-6-luna` / `google_oauth_client=builtin` /
  `google_oauth_client_secret=embedded`; Authenticode `NotSigned`; signing
  notes `Unsigned preview` / `Debug key (preview only)`. Both
  `rjruet/compilot` and `rjruet/compilot-release` remain public with Issues
  enabled. Live immediate-popup/real-Google-credential and installed
  public-artifact/clean-profile checks remain pending; no workflow is
  **Verified**.
- **Preview release published (v0.1.28-preview, 2026-12-18T16:32:27Z):**
  PR #106 merged as `4260496`; tag `v0.1.28-preview` pushed; release run
  **50338002195** succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.28-preview as a
  pre-release. Every downloaded asset matched `SHA256SUMS.txt`: installer
  `31271b6f…` 11,819,399 bytes; portable ZIP `7427b62e…` 6,153,202 bytes
  (contains `lekhok-desktop.exe` 17,982,464 bytes); APK `c8cb956d…` 20,099,675
  bytes; standalone EXE `3cb09618…` 17,982,464 bytes. Standalone EXE
  `--build-info` reports `version=0.1.28-preview` / `ghost_model=gpt-6-luna` /
  `google_oauth_client=builtin` / `google_oauth_client_secret=embedded`;
  Authenticode `NotSigned`; signing notes `Unsigned preview` /
  `Debug key (preview only)`. Shared side dictionary asset
  `lekhok-shared-side-2026.12.18.lekhokdict` remains published in
  `rjruet/compilot-release` release `shared-dictionary-2026.12.18` (4,802 bytes,
  SHA-256 `14ca7e8c…7050`). `rjruet/compilot` and `rjruet/compilot-release`
  remain public with Issues enabled. Live named-app/browser UI checks and
  installed public-artifact/clean-profile checks remain pending; no workflow is
  **Verified**.

## 2026-12-23 - v0.1.35-preview published

- **Publication:** PR #133 merged as `3224085`; tag `v0.1.35-preview` pushed; release workflow run **51233079150** succeeded (verify, Android APK/AAB, Windows installer and publish) and published a pre-release at https://github.com/rjruet/compilot-release/releases/tag/v0.1.35-preview (2026-12-23T03:07:17Z). Every downloaded asset matched `SHA256SUMS.txt`: installer `Lekhok_0.1.35-preview_x64-setup.exe` 11,966,523 bytes SHA-256 `9f7c515c32a2630ee662589fc5dc7d1e64c51ba0fa755f491416199d805a2dc7`; portable ZIP `Lekhok_0.1.35-preview_x64-portable.zip` 6,353,596 bytes SHA-256 `0a7b47d0a22f856b3c38525b43b874f6c68defe56d9ca2a596c4198f0aa5edb6` containing `lekhok-desktop.exe` 18,488,832 bytes; APK `Lekhok_0.1.35-preview_android-debug.apk` 20,134,833 bytes SHA-256 `96b6b619b09e5613ebf68e5b40413135c8be6183510606555dd256ecd9c7879c` containing `assets/local-models.json` and all three ABI core libs; standalone EXE `lekhok-desktop.exe` 18,488,832 bytes SHA-256 `c9ea9d282e02f856c097127db5920ff62c44b9a95dac290c8225677d2d208ea8`; `--build-info` reports `version=0.1.35-preview`/`ghost_model=gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned` for EXE and installer; signing notes `WINDOWS-SIGNING.txt` (`Unsigned preview`) and `ANDROID-SIGNING.txt` (`Debug key (preview only)`). Preview only; named-app local-offer/flicker/DPI matrix, installed clean-profile, multi-device Android instrumented, remote LAN, default reasoning Qwen3 timeout and signing remain pending; no workflow is **Verified**.

## 2026-12-23 - Local optimistic pipeline, typo/grammar speedups and anti-flicker ghost

- **Local pipeline:** `desktop/src-tauri/src/assist.rs` adds a persistent `lekhok-ghost-local` latest-wins worker (`LocalJob`, `local_job_fresh` sequence/generation check, `LocalActiveGuard`, bounded pending slot), a 400 ms `local_cache` keyed by app/target/line/suffix/full-context/exact/field-kind/language/phonetic/app-enabled/dictionary-typo inputs, and `clear_shown_state_quiet` / `hide_stale_dom` / `present_assist_payload` helpers. The assist loop enqueues on the first observed change instead of blocking on `show_local`; local results paint from the worker and are re-checked after hook setup (`show_offers_with_check`) so stale work cannot paint. Automatic AI remains gated by quiet/idle time and never starts while current local work is pending. The keyboard hook still only `try_send`s from the OS hook; it is installed only while an offer is visible, removed synchronously on stale clear, and `Offer`/suffix/stale/privacy/sensitive/read-only/app gates are unchanged.
- **Typo/grammar speedups:** `core/src/lexicon.rs` pre-decodes ranked `TypoCandidate` rows, adds a bounded `typo_memo`, and exposes `last_typo_fix` (nearest/last word backwards) used by external ghost typo offers via `DictionaryState::last_typo_fix`; `core/src/engine.rs` adds `finish_word_fix` (same gate, prefix rules and language lock, no grammar/next-word/sort allocation) used by the finished-word fallback instead of a second full `predict`; `desktop/src-tauri/src/dictionary.rs` stops retaining duplicate `DictionaryPackData`; `desktop/src-tauri/src/main.rs` makes `inline_corrections` an async Tauri command; `desktop/src/main.ts` lowers `INLINE_LOCAL_IDLE_MS` to 80 ms and adds diagnostics fields to `WriteAnywhereDiagnostics` (regenerated `desktop/web/main.js` via npm build).
- **Anti-flicker overlay:** `desktop/web/assist.html` removes `@keyframes ghost-in`/opacity reset, adds `visible()`, payload/chips keys, per-style `setPx`/`clearPx` diffing, and cached chip rebuilds; `assist.rs` tracks `last_payload` / `last_window_rect` and skips identical show emits (`overlay_emit_skips`) and unchanged `SetWindowPos` (`overlay_place_skips`); quiet stale clears keep the mapped overlay pixels until replacement, while explicit hides still hide. `assist::trace` now records metadata-only `startup profile_ms/dictionary_ms/setup_ms` and local worker `build_us/total_us` lines in debug/`LEKHOK_TRACE=1`.
- **Gate (2026-12-23, branch `fix/assist-local-latency`, version `0.1.35-preview`):** core `--all-targets` **216 passed / 2 ignored**; `predict_bench` 640 calls / 210 non-empty / 0 blocked (latest solo p50 **0.2998 ms** / p95 **0.3729 ms** / mean **0.2533 ms**; earlier run p50 0.1496 / p95 0.3336 / mean 0.1618 ms); mobile core `--no-default-features` **163 passed**; desktop Rust **223 passed / 5 ignored**; npm build + **113 tests**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.010 ms**, mismatches next=137 typos=0 grammar=0), `langpacks` PASS (20 packs / 60 cases / 238 tokens, 100%/100%), `ablation` PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android native core rebuilt all three ABIs (`-SkipBindings`), `android/core-artifacts.json` synced (`core_version=0.1.35-preview`) + core sync PASS, fresh `:app:testDebugUnitTest` **33 tests** (0 failed/0 skipped), `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, debug APK **19,990,239 bytes**, SHA-256 `3076930ff78a32f2cc90741018cceeff592b7510ba90f3ede2dde4d9c0d850da`), privacy guard PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS all six manifests; `verify-version` PASS (`0.1.35-preview`, `version_code=135`); debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **29,181,952 bytes**; `--build-info` version 0.1.35-preview/gpt-6-luna/builtin, local OAuth secret missing).
- **Debug metadata trace/limits:** a short debug launch (Windows 11 x64) logged startup `profile_ms=57`, `dictionary_ms=3987`, `setup_ms=4448` (unoptimized debug build) and local worker empty results around 0.40–0.90 ms build / 0.42–0.96 ms total off the UIA loop; the dictionary pack still loads synchronously at startup. The full named-app local-offer/flicker/DPI matrix for this artifact, installed clean-profile check, multi-device Android instrumented run, remote LAN, default reasoning-enabled Qwen3 custom-server timeout and signing remain pending; no workflow is **Verified**.

## 2026-12-22 - v0.1.34-preview published

- **Publication:** PR #131 merged as `4896ae4`; tag `v0.1.34-preview` pushed; release run **50958896833** succeeded (verify, Android APK/AAB, Windows installer and publish) and published a pre-release at https://github.com/rjruet/compilot-release/releases/tag/v0.1.34-preview (2026-12-22T03:06:38Z). Every downloaded asset matched `SHA256SUMS.txt`: installer `Lekhok_0.1.34-preview_x64-setup.exe` 11,967,842 bytes SHA-256 `29b0791a9d928c00bd1547cfd5bc8d0589a3f339814b4d7b7b872081ce7123d1`; portable ZIP `Lekhok_0.1.34-preview_x64-portable.zip` 6,346,048 bytes SHA-256 `0aaa6dacccd1e4349bad0d477dc90bb2f26f8458a9b56785c7a6588c8af1f10e` containing `lekhok-desktop.exe` 18,506,752 bytes; APK `Lekhok_0.1.34-preview_android-debug.apk` 20,151,217 bytes SHA-256 `697c50ae869ef4cc31b52172c0981357f21e986a91e695e5e8047908fe20b73a` containing `assets/local-models.json` and all three ABI core libs; standalone EXE `lekhok-desktop.exe` 18,506,752 bytes SHA-256 `539dc632d95f1bb3ef329f8b38c6a9391bd671adb4a7e9afc631b505d6e9fe4b`; `--build-info` reports `version=0.1.34-preview`/`ghost_model=gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned` for EXE and installer; signing notes `WINDOWS-SIGNING.txt` (`Unsigned preview`) and `ANDROID-SIGNING.txt` (`Debug key (preview only)`). Preview only; full named-app/DPI matrix, installed clean-profile, multi-device Android instrumented, remote LAN, default reasoning Qwen3 timeout and signing remain pending; no workflow is **Verified**.

## 2026-12-22 - Async ghost runtime, stable overlay lifetime, Ctrl+Space and Enter learning

- **Preserved UI:** `desktop/web/assist.html` keeps its own CSS, source badges (`Local`, `AI`, etc.), key hints, fix chips, secondary lane, popups and notifications unchanged; playground HTML/CSS was not modified.
- **Non-blocking hook/runtime:** `assist.rs` now queues hook events through two persistent bounded workers (`lekhok-ghost-keys` for hide/dismiss/cycle/force and `lekhok-ghost-accept` for accept/word-accept); the low-level hook returns immediately after `try_send` with no thread spawn, lock, UIA read or allocation. A persistent `lekhok-assist-hook` manager thread keeps the OS hook installed only while an offer is visibly active and removes it on hide/dismiss/pause/app switch, avoiding per-show thread churn.
- **Stable overlay + UIA contention:** stale/short-line clears remove offer state and unhook immediately while keeping the same mapped transparent overlay for the same eligible field; real hide still unmaps on leave/dismiss/disable. The assist window uses raw Win32 `SW_SHOWNOACTIVATE`/`SW_HIDE` plus a single `SetWindowPos` update (falling back to Tauri when needed); global `Suggest now` runs off the shortcut event loop. Cross-process UIA calls from ghost, caret icon and explicit paths are serialized with one mutex; local offers use a short miss cache while AI waits, and proofread snapshots memoize local-pending checks so the 40 ms loop does not rescan the same line/dictionary.
- **Ctrl+Space and learning:** `Ctrl+Space` cycles visible alternatives immediately, paints local offers without waiting for AI, requests a background AI alternate when enabled, and queues the forced request if a continuation is already in flight. The incremental learner finalizes pending tails on Enter/newline/line reset before resetting its prefix, while model/AI accepted text remains guarded out. Synchronous profile saves were removed from the assist loop (the ordered learning worker persists changed profiles atomically). `DictionaryLexicon` now buckets completion word indices by their first two characters in ranked order, scanning only the matching bucket while preserving exact ordering.
- **Verification (2026-12-22, branch `feat/assist-async-ghost-runtime`):** core `--all-targets` **215 passed / 2 ignored**; `predict_bench` 640 calls / 210 non-empty / 0 blocked (clean rerun p50 **0.1473 ms** / p95 **0.2383 ms** / mean **0.1360 ms**); mobile core `--no-default-features` **162 passed**; desktop Rust **218 passed / 5 ignored** (+1 async-runtime regression); npm build + **109 tests**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.009 ms**), langpacks PASS (20 packs / 60 cases / 238 tokens, 100%/100%), ablation PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android 3-ABI native core rebuilt (`-SkipBindings`) and `android/core-artifacts.json` synced (`core_version=0.1.33-preview`), core sync PASS, **33 JVM tests**, `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, APK **19,994,943 bytes**), privacy guard PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS all six manifests; `verify-version` PASS (`0.1.33-preview`, `version_code=133`); debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **29,050,880 bytes**; `--build-info` reports `0.1.33-preview` / `gpt-6-luna` / `google_oauth_client=builtin`).
- **Limits/pending:** live named-app typing/visual checks for the new async runtime (fast typing in Notepad/Notepad++/Chrome/Word, Ctrl+Space cycle/refresh, Enter learning and icon sync at 100/125/150% DPI) were not run because the installed app was left running and was not interrupted; local deterministic typo/grammar passes remain synchronous in the local-first snapshot and the local model slot stays serialized while cloud proofread may run beside continuation. No workflow **Verified**; no version bump/tag/release; `v0.1.33-preview` remains latest published preview.

## 2026-12-21 - v0.1.33-preview published

- **Publication:** PR #128 merged as `cd4a167`; tag `v0.1.33-preview` pushed; release workflow run **50714180953** succeeded (verify, Android APK/AAB, Windows installer and publish jobs) and published a pre-release at https://github.com/rjruet/compilot-release/releases/tag/v0.1.33-preview (2026-12-21T02:35:43Z). Every downloaded asset matched `SHA256SUMS.txt`: installer `Lekhok_0.1.33-preview_x64-setup.exe` 11,936,526 bytes SHA-256 `6a4871ede7c5aaae7fb17c6e7b9566e43e9a1e1db49a18e250060669398bf99a`; portable ZIP `Lekhok_0.1.33-preview_x64-portable.zip` 6,309,626 bytes SHA-256 `66cbc827818f5287abf90ce8f19b9b0f26efc3c9f710a3b762ba08027b35b44c` containing `lekhok-desktop.exe` 18,369,024 bytes; APK `Lekhok_0.1.33-preview_android-debug.apk` 20,134,833 bytes SHA-256 `6f2c69c77654b7349798d2409295fb3d9e11ab649b16458f7c69859879728a28` containing `assets/local-models.json` and all three ABI core libs; standalone EXE `lekhok-desktop.exe` 18,369,024 bytes SHA-256 `9c1eeb2e5c70ec888e8b4c26e8e31af5749e6b5c539769d8d10af6d787a5769c`; `--build-info` reports `version=0.1.33-preview`/`ghost_model=gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned` for EXE and installer; signing notes `WINDOWS-SIGNING.txt` (`Unsigned preview`, 18 bytes, SHA-256 `a5ad0c1c890f4b429b4c2f9392fff6d405dd1c5478067756b49b74aea8dc8d1a`) and `ANDROID-SIGNING.txt` (`Debug key (preview only)`, 25 bytes, SHA-256 `80fdd3e41f2f5f55bfa830ae370883fef1c72a4497be2e8b8f16f8dc4b429e8e`).
- **Limits/pending:** remaining live checks (default reasoning-enabled Qwen3 custom server timeout, remote LAN `192.168.38.208:8080-8082`, shared-dictionary local-missing completion/meaning, Chromium/Electron clipboard host + restore, configured Cloud/BYOK inference, full named-app matrix, installed clean-profile artifact and five-device Android instrumented rerun) remain pending; preview only (unsigned/debug unless signing secrets configured); no workflow **Verified**; stable release remains blocked by signing and unverified workflows.

## 2026-12-21 - v0.1.33-preview release prep

- **Version and release notes:** bumped to `0.1.33-preview` (`version_code=133`) across `core/Cargo.toml`, `desktop/src-tauri/Cargo.toml`, `desktop/package.json`, `desktop/src-tauri/tauri.conf.json`, `android/app/build.gradle.kts` defaults/comments, the core/desktop/bench/core-ffi/windows-ime Cargo lockfiles, and `docs/release-notes/0.1.33-preview.md`; `node scripts/verify-version.mjs v0.1.33-preview` PASS.
- **Android core:** rebuilt native core for all three ABIs with `scripts/build-android-core.ps1 -SkipBindings`, updated `android/core-artifacts.json` (`core_version=0.1.33-preview`, `node scripts/check-android-core-sync.mjs --update`), and verified with `node scripts/check-android-core-sync.mjs` PASS; JDK 21 debug APK **18,906,041 bytes**, 33 JVM tests passed, privacy guard PASS.
- **Gate evidence (2026-12-21, branch `release/v0.1.33-preview`):** core `--all-targets` **215 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1556 ms** / p95 **0.3165 ms** / mean **0.1725 ms**); mobile core `--no-default-features` **162 passed**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.005 ms** / p99 **0.011 ms**), `langpacks` PASS (20 packs / 60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); desktop Rust **217 passed / 5 ignored**; npm `build` PASS + **109 tests**; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android core sync PASS, `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, debug APK **18,906,041 bytes**), privacy guard PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS across all six manifests; `verify-version` PASS (`0.1.33-preview`, `version_code=133`); debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **28,961,792 bytes**).
- **Live debug verification (2026-12-21, Windows 11, WebView2 CDP, existing profile and installed Qwen3 4B pack):** custom endpoint `http://127.0.0.1:8080/v1` / `qwen3-4b-q4_k_m` selected as **Custom** (`Custom · qwen3-4b-q4_k_m · ready`, `Local server · no key needed`); Save kept the URL/model; Find models returned 1 free model; Test returned `Connected · qwen3-4b-q4_k_m · 3546 ms` against local llama.cpp b12443 with `--reasoning off` while Run with remained the verified local pack; helper server was stopped, leaving **5,786 MB** free RAM and the existing local source/settings intact.
- **Limits/pending:** tag `v0.1.33-preview`, hosted release workflow/publication and public asset/SHA-256 verification pending; default reasoning-enabled Qwen3 custom servers exceed 30 s timeout; remote `192.168.38.208:8080-8082` checks remain network-unreachable; no version tag yet and no workflow **Verified**; stable release remains blocked by signing/unverified workflows.

## 2026-12-21 - Separate Custom AI endpoint chip (keyless local server) + RAM cleanup

- **Separate Custom endpoint:** `desktop/web/index.html` adds a **Custom** chip immediately after **DeepSeek** while keeping the existing dropdown option and all existing presets/local AI sources unchanged. `desktop/src/main.ts` treats Custom as a non-destructive preset: selecting it keeps the entered Base URL/model, keeps a separate in-memory draft across preset switches, does not apply the `llama.cpp` default URL, and presets/save flow keep the entered URL. `renderAiConfig`/`updateAiSummary` preserve the Custom selection for saved custom endpoints; local Custom endpoints show local/no-key state; other presets keep their existing behavior. The Settings **Test** button tests the configured/Custom endpoint when Custom is selected even if the editor **Run with** selector is still the verified local pack (existing local AI source/settings unchanged).
- **Live debug verification (2026-12-21, Windows 11, debug desktop via WebView2 CDP):** existing profile, installed Qwen3 4B (Q4_K_M) pack, and `assistAiSource: local` / `meaningAiSource: local` were preserved. Saved `http://127.0.0.1:8080/v1` / `qwen3-4b-q4_k_m` appeared as **Custom** with `Custom · qwen3-4b-q4_k_m · ready` and `Local server · no key needed`; **Save config** kept both fields unchanged (`Configuration saved.`); **Find models** returned `1 model found · 1 free tier` with a populated picker (2 options); with **Run with** still `Verified local pack`, **Test** against the local llama.cpp `b12443` server (Qwen3 4B pack GGUF, `--reasoning off`, keyless) returned `Connected · qwen3-4b-q4_k_m · 3546 ms`. Helper llama-server was then stopped; free RAM rose from ~1.1–1.4 GB during duplicate loading to **5,786 MB** (total 16,225 MB), enough for the app's 2,978 MB local-model guard; debug app left running with profile/local source intact. Default reasoning-enabled server exceeds the 30 s timeout and remains a custom-endpoint limitation (local test used reasoning off).
- **Gate evidence (2026-12-21, branch `fix/ai-custom-endpoint-preset`):** core `--all-targets` **215 passed / 2 ignored**; `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1481 ms** / p95 **0.2961 ms** / mean **0.1500 ms**); mobile core `--no-default-features` **162 passed**; desktop Rust **217 passed / 5 ignored**; npm build PASS + **109 tests** (+1 Custom endpoint static test); bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.012 ms** / p99 **0.021 ms**), langpacks PASS (20 packs / 60 cases / 238 tokens, 100%/100%), ablation PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android core sync PASS, **33 JVM tests**, `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, debug APK **18,906,041 bytes**), privacy guard PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS across all six manifests; `verify-version` PASS (`0.1.32-preview`, `version_code=132`); debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **28,976,640 bytes**). No version bump/tag/release; `v0.1.32-preview` remains latest published preview; no workflow **Verified**.

## 2026-12-21 - Private LAN OpenAI-compatible AI endpoints + keyless local servers

- **URL policy:** `core/src/ai.rs` now accepts plain `http://` only for loopback and RFC1918 private IPv4 endpoints (`10/8`, `172.16/12`, `192.168/16`) and continues to reject public HTTP, lookalike/private-suffix hostnames, credentials in URLs, and non-HTTP(S) schemes. `endpoint_accepts_keyless` allows blank keys only for OpenAI-compatible `Other` endpoints on loopback/private LAN; optional keys still send `Authorization: Bearer …`, and non-OpenAI formats/public endpoints keep existing key behavior. Model discovery marks local/private OpenAI-compatible models free.
- **Desktop behavior/UI:** `desktop_test_ai` and automatic ghost/assist `run_ai` now use `endpoint_accepts_keyless`, so keyless private LAN OpenAI-compatible servers work in Test and ghost/assist paths without a dummy key. `desktop/src/main.ts` mirrors the loopback/private check, labels custom private endpoints **Private network**, shows **Private network server · no key needed**, and Settings warns that plain LAN HTTP is unencrypted and trusted-network-only. `desktop/web/index.html` documents loopback/private HTTP + optional key behavior; `desktop/web/main.js` regenerated by `npm run build`.
- **Offline verification (2026-12-21, branch `feat/lan-ai-endpoints`):** core `--all-targets` **215 passed / 2 ignored**, including `base_url_http_policy_allows_only_loopback_and_private_lan` and `private_lan_endpoints_allow_http_and_keyless_requests`; `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1480 ms** / p95 **0.1856 ms** / mean **0.1296 ms**); mobile core `--no-default-features` **162 passed**; desktop Rust **217 passed / 5 ignored** (including keyless LAN ghost/test policy tests); npm `build` + **108 tests**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.013 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (20 packs / 60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android 3-ABI core rebuilt (`-SkipBindings`), `android/core-artifacts.json` synced (`core_version=0.1.32-preview`), core sync PASS, **33 JVM tests passed**, `:app:assembleDebug`/`:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, debug APK **18,906,041 bytes**), privacy guard PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS across all six manifests; `verify-version` PASS (`0.1.32-preview`, `version_code=132`); debug exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **28,976,640 bytes**).
- **Live network verification pending:** `192.168.38.208:8080-8082` is unreachable from this PC (`192.168.0.100`; ping/TCP/HTTP timeouts), so `/v1/models`, model IDs (`qwen3.8`, `lfm3:1.7b-q4_K_M`, `minicpm5-2b:128k`), `/v1/chat/completions`, Find models/Test and explicit/ghost/meaning AI against those servers are not live-verified. VPN/route/firewall plus server binding (`0.0.0.0`), endpoint compatibility, and possible Qwen3.8 reasoning-output handling remain pending. No workflow **Verified**; `v0.1.32-preview` remains latest published preview; no version bump/tag/release.

## 2026-12-20 - v0.1.32-preview published

- **Publication:** PR #124 merged as `555ff0e`; tag `v0.1.32-preview` pushed; release workflow run **50520489407** succeeded (verify, Android APK, Windows installer and publish jobs) and published a pre-release at https://github.com/rjruet/compilot-release/releases/tag/v0.1.32-preview (2026-12-19T18:09:09Z). Every downloaded asset matched `SHA256SUMS.txt`: installer `Lekhok_0.1.32-preview_x64-setup.exe` 11,945,142 bytes SHA-256 `92299c7a…8079`; portable ZIP `Lekhok_0.1.32-preview_x64-portable.zip` 6,304,179 bytes SHA-256 `5c3243b8…0749` containing `lekhok-desktop.exe` 18,351,104 bytes; APK `Lekhok_0.1.32-preview_android-debug.apk` 20,134,833 bytes SHA-256 `df5a04ef…1aa0` containing `assets/local-models.json` and all three ABI core libs; standalone EXE `lekhok-desktop.exe` 18,351,104 bytes SHA-256 `48ce6e98…05ae`; standalone `--build-info` reports `version=0.1.32-preview` / `ghost_model=gpt-6-luna` / `google_oauth_client=builtin` / `google_oauth_client_secret=embedded`; Authenticode `NotSigned` for EXE and installer; signing notes `Unsigned preview` (18 bytes SHA-256 `a5ad0c1c…d1a`) and `Debug key (preview only)` (25 bytes SHA-256 `80fdd3e4…e8e`).
- **Limits/pending:** remaining live checks (shared-dictionary local-missing completion/meaning, Chromium/Electron clipboard host + restore, configured Cloud/BYOK inference, full named-app matrix, installed clean-profile artifact and five-device Android instrumented rerun) remain pending; preview only (unsigned/debug); no workflow **Verified**; stable release remains blocked by signing and unverified workflows.

## 2026-12-19 - v0.1.32-preview release prep

- **Version and release notes:** bumped to `0.1.32-preview` (`version_code=132`) across `core/Cargo.toml`, `desktop/src-tauri/Cargo.toml`, `desktop/package.json`, `desktop/src-tauri/tauri.conf.json`, `android/app/build.gradle.kts` defaults/comments and the core/desktop/bench/core-ffi/windows-ime Cargo lockfiles; `node scripts/verify-version.mjs v0.1.32-preview` PASS. Release notes added at `docs/release-notes/0.1.32-preview.md`.
- **Android core:** rebuilt native core for all three ABIs with `scripts/build-android-core.ps1 -SkipBindings`, updated `android/core-artifacts.json` (`core_version=0.1.32-preview`, `node scripts/check-android-core-sync.mjs --update`), and verified with `node scripts/check-android-core-sync.mjs` PASS.
- **Gate evidence (2026-12-19, branch `release/v0.1.32-preview`):** core `--all-targets` **213 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1524 ms** / p95 **0.2739 ms** / mean **0.1485 ms**); mobile core `--no-default-features` **162 passed**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.004 ms** / p95 **0.008 ms** / p99 **0.029 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (20 packs / 60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); desktop Rust **215 passed / 5 ignored** (220 tests); npm `build` PASS + **107 tests**; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android **33 JVM tests passed**, `:app:assembleDebug` + `:app:assembleDebugAndroidTest` **BUILD SUCCESSFUL** (JDK 21, debug APK **18,906,041 bytes** containing all three ABI `liblekhok_core_ffi.so` libs and `assets/local-models.json`), privacy guard PASS, core sync PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS across all six manifests; `verify-version` PASS (`0.1.32-preview`, `version_code=132`); debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **28,965,376 bytes**).
- **Close button and Esc fix (before tag):** `hide_meaning_popup` uses raw Win32 `ShowWindow(SW_HIDE)` on Windows (with `window.hide()` fallback) because Tauri's cached hide could no-op after raw `SW_SHOWNOACTIVATE`; `meaning_popup_is_visible` uses raw `IsWindowVisible` so reopen works; the foreground watcher uses the same hide/disarm path. A temporary low-level Esc hook (`install_meaning_escape_hook`/`uninstall_meaning_escape_hook`) is installed only while the popup is visible, swallows plain Esc (modifier chords pass through), closes on the main thread with generation cancellation/payload clear, and is removed on close or foreground loss; popup HTML keeps its close click + Escape listener. Live debug verification after rebuild: physical mouse click on close icon hid popup (`IsWindowVisible=false`), foreground stayed Notepad++; reopen worked; real Esc keypress hid popup while foreground stayed Notepad++; second reopen/Esc cycle passed; user app-data files restored with matching SHA-256. Desktop tests 215 passed/5 ignored + npm 107 tests + fmt PASS after fix; debug exe 28,975,616 bytes.
- **Limits/pending:** tag `v0.1.32-preview`, hosted release workflow/publication and public asset/SHA-256 verification pending; live verification items below (shared-dictionary local-missing completion/meaning, Chromium/Electron clipboard host + restore, real configured Cloud/BYOK inference, full named-app matrix, installed clean-profile artifact and five-device Android instrumented rerun) remain pending; installed `v0.1.31-preview` remains unchanged; preview only (unsigned/debug unless signing secrets are configured); no workflow **Verified**; stable release remains blocked by signing/unverified workflows.

## 2026-12-19 - Live verification: meaning capture/AI selector + local-first dictionary completion

- **Scope and safety:** reviewed debug desktop (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, Windows 11 Pro 10.0.26200, WebView2 CDP) with a separate Notepad++ instance and temporary fresh profile; backed up and restored `desktop-settings.json`, `ai-config.json`, `lekhok-profile.json`, `lekhok-diagnostics.jsonl`, `lekhok-issue-reports.json`, `lekhok-sync-state.json`, `lekhok-device-id`, `model-packs/catalog.json` and both dictionary packs. Every restored file matched its original SHA-256; test processes were stopped and only the pre-existing Notepad++ instance remained.
- **Legacy migration + Settings UI:** original settings lacked `meaningAiSource` with `assistAiSource: local`; launching the debug app migrated and persisted `meaningAiSource: local`. The live Settings DOM exposed `off:Off`, `local:Local model pack`, `cloud:Cloud endpoint (BYOK)` and updated the local/cloud hints on change; saving persisted `meaningAiSource` cloud/local independently from `assistAiSource` remote/local.
- **Local-first dictionary completion + AI wait:** with fresh profile, local source and the installed local pack, typing `please wel` in Notepad++ logged `dictionary completion offers=3 source=local-dictionary` and `show alternatives=3 chars=2 label_chars=10 source=local-dictionary fix=false`. The assist overlay showed visible ghost source **Local dictionary**, 3 alternatives and no AI badge; `assist_diagnostics` reported `activeSource: "local-dictionary"`, `localOffers: 3`, `aiState: "local-first"`, `ghostPhase: "local-shown"`. Explicit `Ctrl+Space` logged `force suggest used local suggestion without AI wait`; no model completion ran while the local dictionary offer existed.
- **Non-activating popup + direct Scintilla capture:** selected `book` + `Ctrl+Shift+`` in Notepad++ produced `capture=scintilla-selection`, `stage=local`, popup `Local dictionary` badge and Bengali meanings. `flummoxed` produced `capture=scintilla-selection`, `stage=google-ok`, badge `Google Translate · web dictionary (experimental)` and English phonetic/Bengali translation/`verb` group. Foreground window PID/handle/class stayed Notepad++ after both popups (Win32 `SW_SHOWNOACTIVATE` verified live). **Close/Esc fix verified live on rebuilt debug build:** physical click on close icon hid popup (`IsWindowVisible=false`) with Notepad++ foreground; reopen + real plain Esc hid it with Notepad++ still foreground; repeated reopen/Esc passed; temporary hook disarmed on hide.
- **Independent meaning AI selector live:** with Google disabled and `assistAiSource: local`, `meaningAiSource: off` on `flummoxed` showed the explicit AI-off message (`stage=ai-source-off`); `meaningAiSource: cloud` on `flummoxed` returned the cloud-not-configured fail-closed message (`stage=ai-source-unavailable`) without invoking the active local pack; with `assistAiSource: remote` and `meaningAiSource: local`, `flummoxed` returned popup badge `AI · Local model pack · Qwen3 4B (Q4_K_M)` with Bengali explanation and `stage=ai-local-request` / `stage=ai-local-ok`. A later foreground switch to Chrome cancelled an in-flight local lookup (`stage=cancelled`), and foreground stayed on Notepad++ for the completed local/Google/off/cloud popups.
- **Pending live checks:** shared-dictionary prefix/meaning capture with the local pack temporarily removed, Chromium/Electron clipboard-fallback host + clipboard restore, configured Cloud/BYOK inference (current local profile has provider `other` with empty model), full Notepad/Chrome/PDF/Gmail matrix, installed clean-profile artifact and five-device Android instrumented rerun. No workflow **Verified**; stable release remains blocked by signing/unverified workflows.

## 2026-12-19 - Meaning fallback order, independent meaning AI source, popup capture + local-first dictionary completion

- **Independent meaning/translation AI source:** `DesktopSettings` adds `meaningAiSource` (`off` default on fresh installs, `local` active verified model pack, `cloud` configured Cloud AI/BYOK endpoint), normalized and backed up/merged separately from `assistAiSource`; old settings files without the field migrate once from legacy `assistAiSource` (`local` → `local`, otherwise `cloud`) while explicit stored values win. Settings → Offline Dictionary adds **Meaning & translation AI** with `Off` / `Local model pack` / `Cloud endpoint (BYOK)` and live hint text. `compute_definition()` and `dictionary_ai_explain()` resolve the final AI fallback through this setting only, never the ghost/autocomplete source: lookup order stays installed local pack → shared side cache → optional Google Translate web dictionary → meaning AI (off returns an explicit message; local uses `LocalModelRuntime::has_active_pack`/`active_pack_label` via `run_meaning_ai`; cloud uses the configured cloud AI); the popup shows `AI · Local model pack · <pack>` or `AI · Cloud endpoint · <model>` and never logs keys.
- **Non-activating popup + deterministic external capture:** `show_meaning_popup()` uses Win32 `ShowWindow(SW_SHOWNOACTIVATE)` on Windows (and skips an already-visible popup) instead of Tauri `window.show()` so the loading/result popup never takes foreground away from the source field. `read_meaning_surface()` order is privacy metadata → direct Scintilla `SCI_GETSELECTIONSTART`/`SCI_GETSELECTIONEND`/`SCI_GETCHARAT` selection for Notepad++/SciTE → foreground-PID-guarded UIA selection → bounded clipboard copy guarded by the original foreground PID before clearing/sending Ctrl+C (restoring the clipboard if focus moved) → foreground-PID-guarded caret word; capture/stage traces remain metadata-only (`capture=scintilla-selection`, `capture=clipboard-wrong-foreground`, etc.).
- **Local-first suggestions before automatic AI:** `DictionaryLexicon::complete_prefix` provides deterministic bounded prefix completion (frequency-ranked single words when the pack has frequency data, otherwise sorted valid single words; Latin/Bengali script matched, 2+ characters, excludes exact prefix, cap 8); `DictionaryState::complete_local`/`complete_shared` wrap it. When learned/engine `build_local_offers` yields no offer, trailing-word completion checks the installed local pack then the synced shared cache (exact line end, suffix clear, privacy/secret/valid-word gates) with new `OfferOrigin::DictionaryLocal`/`DictionaryShared` (`local-dictionary`/`shared-dictionary`) and overlay badges **Local dictionary**/**Shared dictionary**. Automatic AI ghost/proofread requests use `should_request_auto_ai(local_quiet, has_local_offer)` = `local_quiet && !has_local_offer`; a local offer suppresses automatic AI (`ai_state = local-first`) and visible local suggestions stay primary; explicit `force_suggest` returns after a local suggestion and only requests AI on a local miss.
- **Gate evidence (2026-12-19, branch `fix/assist-stability-meaning`):** desktop Rust **215 passed / 5 ignored** (220 tests); npm `build` PASS + **107 tests**; core `--all-targets` **213 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1533 ms**, p95 **0.2585 ms**, mean **0.1468 ms**); mobile core `--no-default-features` **162 passed**; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.008 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (20 packs / 60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); Android 3-ABI core rebuilt (`-SkipBindings`, `android/core-artifacts.json` synced, core sync PASS), **33 JVM tests passed**, `:app:assembleDebug` + `:app:assembleDebugAndroidTest` **BUILD SUCCESSFUL** (JDK 21, debug APK 19,990,575 bytes), privacy guard PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `verify-version` PASS (`0.1.31-preview`, `version_code=131`); `cargo fmt` PASS across all six manifests; debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **28,949,504** bytes).
- **Limits/pending:** live debug verification (entry above) covered migration, Settings selector, local-first dictionary completion/AI wait, Scintilla capture, non-activating local/Google/off/cloud-unconfigured popups and active local-pack AI result; remaining live checks are shared-dictionary local-missing fallback, Chromium/Electron clipboard host + clipboard restore, real configured cloud BYOK inference, named-app workflow matrix, installed clean-profile artifact and five-device Android instrumented rerun; installed `v0.1.31-preview` is unchanged until a new build; no workflow **Verified**; stable release remains blocked by signing/unverified workflows.

## 2026-12-19 - Ghost/icon stability + explicit meaning priority

- **Root cause from latest debug log (`%TEMP%\lekhok-debug.log`, `opencode-desktop` typing session):** the main loop compared `offer.base.trim_end()` to the untrimmed `line`, so every suggestion on a line ending in a space looked missing every tick. The snapshot had **1,503 ghost `show` calls** with **465 redundant shows on unchanged field snapshots** (up to **101 consecutive shows** for one field), **338 local ghost cancellations**, **361 ghost AI completions (2 ok, 252 no-token failures, 107 partial failures)**, and **4,610 read-only icon-surface reads / 4,606 read-only hides** including isolated single-poll read-only classifications while the same app was writable. Ghost paint waited only one 40 ms tick; automatic local AI started after 120 ms and could begin a cold model load while the writer was typing; `window_context` changes cancelled AI and reset stability; a transient UIA miss could cancel pending AI; the icon busy state toggled for every cancelled ghost request.
- **Ghost/assist loop (`assist.rs`):** added exact offer identity with CRLF normalization and trailing spaces preserved; local ghost paint waits for a quiet line (`instant` 40 ms / `balanced` 140 ms / `pause` 300 ms) while stale offers still hide immediately and never accept; `show_offers` is idempotent when the same payload/geometry is already visible; `window_context` changes only affect AI reference/fingerprint (not local ghost stability, dismissed state or local AI cancel); the 700 ms UIA miss grace covers pending AI/proofread and no longer extends itself on every miss; local automatic ghost/proofread requests wait (`350/600/1500 ms` by delay) and cannot start a cold load before 1,600 ms idle; cancellation is checked before and after model load; busy dots animate only after the first token arrives.
- **Caret icon (`assist.rs`):** `focused_read_only_surface()` now treats only an explicit `read-only-field` verdict as confirmed read-only (not `writable-unknown`); a confirmed read-only result must persist for 300 ms before hiding (and resets when a writable surface returns), foreground app change/sensitive/blocked gates still hide immediately; `hide_caret_icon()` skips redundant worker commands when already hidden; the icon state and reason remain metadata-only diagnostics.
- **Explicit meaning/translation priority (`assist.rs`, `local_model.rs`, `learning.rs`, `main.rs`):** `ExplicitAiGuard` marks user-initiated `run_caret_ai` work (meaning lookup, AI explain, caret menu actions), cancels background ghost/proofread work, blocks automatic local requests while explicit work is active, and `LocalModelRuntime::run_when_available` waits up to 20 s for the single runtime slot instead of returning `Busy` immediately. Automatic proofread and learning spelling use `run_caret_ai_background`. Meaning capture retries optional UIA password checks three times (fail closed if still unknown), polls clipboard copy fallback up to ~720 ms before restoring, requires two consecutive foreground-loss polls (~400 ms) before hiding the popup, and emits metadata-only trace codes for capture method/stage (never query text).
- **Gate evidence (2026-12-19, branch `fix/assist-stability-meaning`):** desktop Rust **211 passed / 5 ignored** (+7 new tests covering trailing-space offer identity, quiet/cold local gates, read-only icon hysteresis, `shown_matches` idempotence, explicit AI guard, priority wiring, and bounded explicit runtime wait); `npm run build` PASS + **105 tests**; core `--all-targets` **212 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1505 ms**, p95 **0.2127 ms**, mean **0.1409 ms**); mobile core **161 passed**; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; caret **23 passed / 2 ignored**; bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.005 ms** / p99 **0.022 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); `cargo fmt` PASS across manifests; `verify-version` PASS (`0.1.31-preview`); contrast **174 pairs / 0 below / 12 manual review PASS**; debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **28,872,192** bytes). Android native code was unchanged and not rebuilt in this desktop-only slice; the prior recorded Android debug APK/JVM/privacy/core-sync evidence stands.
- **Limits/pending:** no named-app live typing/icon/meaning click-through was run for this slice; installed `v0.1.31-preview` remains unchanged; the descendant UIA selection search and global shortcut re-registration fallback remain open; true mid-stream memory-pressure pause, installed clean-profile checks, and the Google consumer endpoint SLA remain open; no tag/release; no workflow is **Verified**.

## 2026-12-19 - Local model runtime recovery: resident RAM, quiet busy/cancel, Qwen3 no-think

- **Root cause from the live debug log:** after PR #121 selected the local source, automatic local ghost calls failed twice in sequence: first with `A local model action is already running.` while an explicit local call loaded the model, then with `model needs 2978 MB RAM; 1513–2008 MB is available` after the loaded model had reduced free RAM below the guard threshold. Each failure was presented as the misleading “Reinstall the runtime or switch to Cloud” toast. The same log showed the Qwen3 4B rewrite output began with ` thinking` reasoning and exhausted its 128-token budget before the final answer.
- **Runtime/RAM fix:** `local_model.rs` moves `ensure_available_ram` inside the `model_needs_load` branch, so a resident pack skips the free-RAM check (it already owns that memory); loading/switching checks weights + headroom and records `last_used` on load so a cancelled/failed first generation still idle-unloads. `model_needs_load` is unit-tested. `Cargo.toml` sets dev/test `opt-level = 3` for `sha2`/`digest`, cutting first-call cache verification from ~188 s to ~10 s in the debug app.
- **Ghost error handling + Qwen3 output:** `assist.rs` adds `classify_local_ghost_failure`: `Busy`, `Cancelled`, cancelled `Invalid`, empty/too-long/sensitive inputs are silent skips; `InsufficientRam` and unsupported actions use throttled non-reportable notices with real values; genuine runtime failures keep a reportable `local.runtime_missing` notice with re-check wording and no false “reinstall” claim. `local_model.rs` adds `local_prompt_for_model` appending `/no_think` to Qwen3 ChatML prompts and `strip_think_blocks` removing closed/unclosed ` thinking` reasoning plus leading `/no_think` before output reaches the ghost, editor or accept path. Rust tests cover failure classification, Qwen3 prompt gating, and think-block stripping; static assertions cover the wiring.
- **Live controlled debug verification (2026-12-19, debug desktop `lekhok-desktop.exe`, Windows 11 x64, WebView2 CDP):** with the active Qwen3 4B pack and local source, `local_model_run` rewrite returned `I am delighted to meet you today.` twice in a row; first call 17,740 ms wall (7,660 ms model latency), status `loaded=true` and `availableRamMb=1,150` (below the 2,978 MB load threshold); second call 2,913 ms while resident, proving the guard skips free-RAM rejection. Debug log showed automatic local ghost completions `AI done ok=true` (first token 777 ms / total 2,449 ms and first token 958 ms / total 3,086 ms) and later busy/cancel events logged as `local ghost skipped` / `local ghost cancelled` with no new `local.runtime_missing` diagnostics entries. This was not a named-app acceptance matrix; no workflow is **Verified**.
- **Gate evidence (2026-12-19, branch `fix/local-model-runtime-recovery`):** core `--all-targets` **212 passed / 2 ignored**; `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.2486 ms**, p95 **0.4923 ms**, mean **0.2834 ms**); mobile core `--no-default-features` **161 passed**; desktop Rust **204 passed / 5 ignored** (+3 tests); `npm run build` + **105 tests**; bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.004 ms** / p95 **0.013 ms** / p99 **0.110 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed** + release DLL; Android **33 JVM tests passed** + debug APK **BUILD SUCCESSFUL** (JDK 21) + privacy guard PASS + core sync PASS; contrast **174 pairs, 0 below, 12 manual review PASS**; `cargo fmt` PASS; `verify-version` PASS (`0.1.31-preview`); debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **28,850,176** bytes).
- **Limits/pending:** installed `v0.1.31-preview` remains unchanged; named-app ghost/popup UI click-through and the full installed-artifact clean-profile check remain pending; true mid-stream memory-pressure pause remains open; no tag/release; no workflow **Verified**.

## 2026-12-19 - Local model selection persistence + pre-load RAM guard

- **AI source persistence:** `desktop/src-tauri/src/main.rs` adds `desktop_set_local_ai_source`, which verifies that a verified local pack is active, sets only `assistAiSource` to `local`, saves `desktop-settings.json` and calls `assist::refresh` without committing unrelated unsaved Settings edits; `select_local_ai_source` is unit-tested. In `desktop/src/main.ts`, **Use**, catalog install completion and pack import call `markLocalPackSelected` → `activateLocalAiSource`, updating both `assistAiSource` and the editor **Run with** selector; active packs show **Active · local AI source** or **Use for AI** when another source is chosen, `assistAiSourceHint` names the active pack, and `renderDesktopSettings` syncs the playground selector from the saved source. `settings-layout.test.mjs` and `local-model-list.test.mjs` cover the markup and wiring.
- **Runtime RAM guard:** `local_model.rs` adds `runtime_required_ram_mb` (weights rounded up to MiB plus headroom of max 512 MiB or 25% of weights for the 4K KV cache/buffers), `ensure_available_ram` and `ensure_total_ram`. Verification, install and extraction keep `minRamMb` as a total-system-RAM gate; runtime checks available RAM against weights+headroom instead of comparing free RAM to `minRamMb`. Qwen3 4B (2,497,280,256 bytes) requires 2,978 MiB at load and is no longer rejected on a 16 GB PC with ~3.7 GB free. Unit test `runtime_ram_guard_uses_weights_and_headroom_for_available_memory`; static test prevents reverting to `available < min_ram_mb`.
- **Gate evidence (2026-12-19, worktree `compilot-webdict` branch `fix/local-model-selection-ram-gate`):** core `--all-targets` **212 passed / 2 ignored**; `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.2610 ms**, p95 **0.5275 ms**, mean **0.3145 ms**, under parallel full-gate compile load); mobile core `--no-default-features` **161 passed**; desktop Rust **201 passed / 5 ignored** (+2 new tests); `npm run build` + **104 tests** (+2); bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.005 ms** / p95 **0.010 ms** / p99 **0.033 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed** + release DLL; Android **33 JVM tests passed** + debug APK **BUILD SUCCESSFUL** (JDK 21) + privacy guard PASS + core sync PASS; contrast **174 pairs, 0 below, 12 manual review PASS**; `cargo fmt` PASS; `verify-version` PASS (`0.1.31-preview`); debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **28,874,240** bytes).
- **Limits/pending:** live UI click-through in the installed app (Use for AI / install → Save/reopen shows Local model pack + active pack name) and a controlled local Qwen3 4B request with low free RAM were not run; installed `v0.1.31-preview` remains unchanged until a new build is installed. A true mid-stream memory-pressure pause remains open; no workflow **Verified**; no tag/release.

## 2026-12-19 - v0.1.31-preview release prep

- **Release prep:** version bumped to `0.1.31-preview` (`version_code=131`) across `core/Cargo.toml`, `desktop/src-tauri/Cargo.toml`, `desktop/package.json`, `desktop/src-tauri/tauri.conf.json`, `android/app/build.gradle.kts` and all Cargo lockfiles; `node scripts/verify-version.mjs v0.1.31-preview` PASS. Android native core rebuilt for all three ABIs with `scripts/build-android-core.ps1 -SkipBindings`, `android/core-artifacts.json` updated (`core_version=0.1.31-preview`) and `node scripts/check-android-core-sync.mjs` PASS. Release notes added at `docs/release-notes/0.1.31-preview.md`.
- **Live controlled-host verification (reviewed debug desktop, Windows 11 x64, WebView2):** editable and read-only selected text returned **Local dictionary** (`book`, Bengali meanings); temporarily moving the local pack and restoring it by SHA-256 verified **Shared dictionary** (`book`, verified cache); `flummoxed` (not in local pack) returned **Google Translate web dictionary** with English phonetic, Bengali translation and `verb` group; with Google temporarily disabled and the settings file restored afterward, `flummoxed` returned **AI · deepseek-v4.1-flash** dictionary explanation. Popup loading/result status rendered correctly and settings/dictionary pack were restored.
- **Gate evidence:** core `--all-targets` **212 passed / 2 ignored**, `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1481 ms**, p95 **0.2010 ms**, mean **0.1333 ms**); mobile core `--no-default-features` **161 passed**; desktop Rust **199 passed / 5 ignored**; `npm run build` + **102 tests**; bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.004 ms** / p95 **0.009 ms** / p99 **0.032 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60/100%), `ablation` PASS (0.0); FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed** + release DLL; Android **33 JVM tests passed** + debug APK **BUILD SUCCESSFUL** (JDK 21) + privacy guard PASS + core sync PASS; contrast **174 pairs, 0 below threshold, 12 manual review PASS**; fmt PASS; debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, 28,867,072 bytes).
- **Limits/pending:** named-app UI checks (Notepad, Notepad++, Chrome/PDF, Gmail), Settings Google Translate dictionary click-through, incognito/password/blocked-app live refusal, automatic ghost/icon unchanged on read-only surfaces, installed clean-profile artifact and five-device Android instrumented rerun remain pending; no workflow **Verified**. Stable release remains blocked by signing and unverified workflows. Tag `v0.1.31-preview` pushed on merge commit `d35727c`; release run **50493619886** published the pre-release (2026-12-19T13:40:38Z) and all downloaded assets matched `SHA256SUMS.txt` (see publication entry above).

## 2026-12-19 - Explicit meaning on read-only views + Google Translate web dictionary

- **Explicit meaning capture (fixes PR #113 regression on main):** `assist.rs` adds a privacy-gated `read_meaning_metadata()` that accepts readable read-only/static surfaces while still rejecting own windows, passwords, sensitive field kinds and blocked site rules, plus `read_focused_field_for_meaning()` (writable flag allowed false) and a foreground Scintilla child fallback. `read_meaning_surface()` now uses those for explicit shortcut capture (UIA selection -> bounded clipboard copy/restore -> caret word) while automatic icon/ghost/menu readers keep `read_caret_surface()` / `read_focused_field()` / `read_focused_field_whole()` and the strict writable evidence gate unchanged. `read_selection_field()` also checks the app blocklist. Privacy gates remain before any text read; never runs on the typing path or in the background.
- **Google Translate web dictionary replaces Google Cloud Translation:** `google_translate.rs` now posts the selected word/phrase in a form-encoded body to `https://clients5.google.com/translate_a/single?client=dict-chrome-ex&sl=auto&tl={en|bn}&dt=t&dt=bd&dt=rm` with a 12 s timeout, 512 KiB response cap, bounded input/terms, generic non-echoing errors and no logging. It parses translation, phonetic (including the Bengali-source fourth-slot romanization) and POS-grouped terms; Bengali-script input targets English, otherwise Bengali. Removed Basic v2/Advanced v3 credential commands, API-key/service-account storage, RSA/PKCS8 dependencies and Cloud settings fields/UI. New `googleTranslateWebEnabled` setting is off by default, the only translation field backed up/merged, legacy Cloud key/service-account files are cleaned best-effort at startup, and Settings labels the consumer endpoint experimental/no-SLA. Both meaning popups render the structured translation/phonetic/POS card; suggestion attribution is updated.
- **Popup delivery/cancellation hardening:** latest meaning payload is cached in Rust (`MEANING_POPUP_PAYLOAD`) with generation metadata and exposed via `meaning_popup_state`; the popup attaches its listener, then pulls the cached frame and ignores older generations. The foreground watcher cancels only when both foreground and owner PIDs are known and differ (unknown owner PID no longer hides the popup); close/typing/new shortcut still invalidate generations and clear cached state. Live controlled-host testing found and fixed two popup/capture issues: the popup's global `var status` collided with `window.status`, preventing status/result text from updating (renamed `statusLine`), and clipboard fallback sent Ctrl+C while the shortcut's Ctrl/Shift were still held (now waits bounded for modifier release plus a short settle before capture).
- **Live controlled-host verification (2026-12-19, reviewed debug desktop build, Windows 11 x64, WebView2):** using a controlled Windows Edit host (editable and read-only TextBox with selected text; popup DOM inspected through WebView2): editable selection and read-only selection returned **Local dictionary** (`book`, Bengali meanings); temporarily moving the local pack and restoring it by SHA-256 verified **Shared dictionary** fallback (`book`); `flummoxed` (not in local pack) returned **Google Translate web dictionary** with English phonetic, Bengali translation and `verb` group; with Google temporarily disabled and the settings file restored afterward, `flummoxed` returned **AI · deepseek-v4.1-flash** as a dictionary-style explanation; popup loading/result/error status updated visibly. Settings backups and the local dictionary pack were restored/verified. Named-app workflows (Notepad/Notepad++/Chrome/PDF/Gmail), Settings toggle click-through, incognito and installed public-artifact checks remain pending.
- **Gate evidence (2026-12-19, worktree `compilot-webdict` branch `feat/google-web-dictionary-main` from `0ae4dcc`):** core `--all-targets` **212 passed / 2 ignored**; `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1453 ms**, p95 **0.2089 ms**, mean **0.1295 ms**); mobile core `--no-default-features` **161 passed**; desktop Rust **199 passed / 5 ignored**; `npm run build` + **102 tests**; bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.005 ms** / p99 **0.021 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60/100%), `ablation` PASS (0.0); FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed** + release DLL; Android **33 JVM tests passed** + debug APK **BUILD SUCCESSFUL** (JDK 21) + privacy guard PASS + core sync PASS; contrast **174 pairs, 0 below threshold, 12 manual review PASS**; `cargo fmt` PASS; `verify-version` PASS (version unchanged `0.1.30-preview`); debug desktop exe built (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, 28,839,424 bytes, `--build-info` version/ghost model/builtin OAuth present).
- **Limits/pending live checks:** named-app UI checks (editable and read-only selections/caret words in Notepad, Notepad++, Chrome/PDF, Gmail; Settings toggle click-through; incognito refusal; automatic ghost/icon unchanged) and installed public-artifact/clean-profile checks remain pending. The controlled Windows Edit host live tests above passed local/shared/Google/AI paths. The earlier installed `lekhok-desktop.exe` was left untouched; close it before running the debug exe to avoid shared profile/shortcut conflicts. No version bump, tag, release or workflow **Verified** claim.

## 2026-12-19 - Open-only GitHub issues + v0.1.30-preview release prep

- **Open-only GitHub Issues menu:** `issue_report::github_issues_url()` fetches `GET /repos/rjruet/compilot-release/issues?state=open&sort=updated&direction=desc&per_page=30`; `parse_issue_list` keeps only open issues and still excludes pull requests. Settings → Issues subtitle/placeholder/button/status/empty copy and row badge now say open issues only; closed items are no longer fetched or displayed. Current `rjruet/compilot-release` state is 0 open / 34 closed, so the live panel shows “No open GitHub issues found.”
- **Release prep:** version bumped to `0.1.30-preview` (`version_code=130`) across `core/Cargo.toml`, `desktop/src-tauri/Cargo.toml`, `desktop/package.json`, `desktop/src-tauri/tauri.conf.json`, `android/app/build.gradle.kts` and all Cargo lockfiles; `node scripts/verify-version.mjs v0.1.30-preview` PASS. Android native core rebuilt for all three ABIs with `scripts/build-android-core.ps1 -SkipBindings`, `android/core-artifacts.json` updated (`core_version=0.1.30-preview`) and `node scripts/check-android-core-sync.mjs` PASS; debug APK `:app:assembleDebug` + `:app:testDebugUnitTest` BUILD SUCCESSFUL (JDK 21, 33 JVM tests); privacy guard PASS. Release notes written at `docs/release-notes/0.1.30-preview.md`.
- **CI test stabilization:** `download::tests::stalled_server_returns_friendly_timeout_and_cleans_up` now holds the stalled server socket open for 5 seconds instead of 500 ms so a loaded Windows CI runner cannot close the connection before the 200 ms read timeout fires; repeated 10/10 local passes. Core test source changed, so the 3-ABI Android native core and `android/core-artifacts.json` were rebuilt/synced again (`check-android-core-sync` PASS).
- **Gate evidence:** core `--all-targets` **212 passed / 2 ignored**; `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1454 ms**, p95 **0.1804 ms**, mean **0.1263 ms**); mobile core `--no-default-features` **161 passed**; desktop Rust **198 passed / 5 ignored**; npm build + **102 tests** (new open-only static test); bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.008 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed** + release DLL; contrast **174 pairs, 0 below threshold, 12 manual review PASS**; fmt PASS; debug desktop exe rebuilt.
- **Limits/pending:** live UI checks of the open-only GitHub Issues panel (shows 0 open issues), Keyboard shortcuts panel, remembered Drive passphrase/interval/startup catch-up/Lock/Disconnect with a real Google account, real provider auth/quota/reasoning, updater, throttled >60 s download, installed clean-profile artifact and five-device Android instrumented rerun remain pending; Qwen3 `/no_think` port separate; no workflow **Verified**. Tag `v0.1.30-preview` pushed on merge commit `60c8300`; release run **50476926621** published the pre-release and all downloaded assets matched `SHA256SUMS.txt` (see publication entry above).

## 2026-12-19 - Automatic Google Drive sync, full Keyboard shortcuts reference and issue-backlog hardening

- **Remembered sync passphrase (opt-in):** `backup.rs` adds a separate Credential Manager account `sync-passphrase` under `app.lekhok.desktop.drive` with a testable `SecretStore` seam; Settings → Sync has **Remember sync passphrase on this PC** (off by default). Lock passphrase clears both memory and Credential Manager, Disconnect clears the remembered entry, and turning the toggle off clears it on save. Startup restores the remembered passphrase into memory when automatic sync and remember are enabled, and empty-input Sync uses the remembered passphrase. The passphrase is never written to settings, profile, backups, Drive data, diagnostics or logs; status exposes only `passphraseInMemory` and `passphraseRemembered`.
- **Configurable automatic Drive sync:** `driveSyncIntervalSecs` presets **1 / 5 / 15 / 30 minutes** (default 5, clamped/nearest-normalized) and `driveRememberPassphrase` are machine-local fields excluded from backup/portable sync snapshots. The scheduler polls every 5 seconds while Lekhok is open or in the tray, runs a startup catch-up on the first ready poll, repeats at the selected interval when connected, folder-confirmed and passphrase-available (memory or Credential Manager), refreshes on manual Sync, retries transient failures with bounded backoff (15 s doubling capped at the interval) and resets on success, and pauses on auth/reconnect failures. It does not run while fully closed (no service or scheduled task). Status/UI expose interval, remembered/memory state, ready/waiting reasons, next sync time and last error; `drive_confirm_folder`/`drive_check_folder` reset the schedule.
- **Complete Keyboard shortcuts panel:** Settings → Keyboard shortcuts now lists all editable global shortcuts, ghost keys and Suggest now with live registered values (`desktop_shortcut_state` extended with fixed labels and shown in the `shortcutLiveState` line), fixed global shortcuts (`Ctrl+Alt+K`, `Ctrl+Alt+P`, `Ctrl+Alt+F`, `Ctrl+Alt+A`, `Ctrl+Shift+Space`, `Ctrl+Shift+G`, `Ctrl+Shift+T`), caret menu keys (`Alt+Down`/`F4`, arrows/Home/End, `1–8`, Enter, `Ctrl+C`, Esc, other-key dismiss), and editor/Settings/learned-data/color-picker/popup keys. Rows are searchable through the existing Settings index by key/label/description; Help links to the panel instead of keeping a partial list.
- **Release issue backlog #1–#34 hardening (`rjruet/compilot-release`):** all 34 open issues were triaged to six root causes: output-budget exhausted (23: #2–7, #10–18, #21–24, #27–30), quota/billing 429 (3: #32–34), auth 400/401 (2: #25, #31), `update.available` notices (2: #1, #19), `update.failed` (1: #20), and informational meaning guidance with `[redacted-token]` code (3: #8, #9, #26). `report_issue` now routes `info`/`details` notices to the non-reportable toast, persisted and merged issue lists filter legacy non-actionable entries, and `issue_report_now` refuses them; assist read-only/unsupported/app-disabled/prewarm notices become non-reportable toasts. `updater.rs` reports only unexpected `checksum`/`permission`/`helper` failures; expected `check`/`download`/`verify` failures stay in status/diagnostics. Core adds regression tests for Google 400 invalid API key redaction/non-reportable `Auth` and Gemini `MAX_TOKENS` thinking-only non-reportable `TokenLimit` (already existing fixes for 429 quota, 401 auth, thinkingBudget=0 for Flash/Flash-Lite, strict ghost policy and circuit-breakers retained). The 34 GitHub issues remain open pending the next fixed preview release and live verification before closing.
- **Tests:** core `--all-targets` **212 passed / 2 ignored**, `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1457 ms**, p95 **0.1880 ms**, mean **0.1284 ms**); mobile core `--no-default-features` **161 passed**; desktop Rust **198 passed / 5 ignored**; npm build + **101 tests** (including new `sync-shortcuts-issues.test.mjs` 4 tests); bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.013 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; caret-icon **23 passed / 2 ignored**; Windows IME **23 passed** + release DLL built; contrast **174 pairs, 0 below threshold, 12 manual review PASS**; fmt PASS on all manifests; debug desktop exe rebuilt at `desktop/src-tauri/target/debug/lekhok-desktop.exe`. Android code was unchanged and not rebuilt for this slice.
- **Limits/pending live checks:** debug UI clicks for the Keyboard shortcuts reference/search/live state, remembered passphrase + restart + startup catch-up + interval + Lock/Disconnect behavior with a real Google account, real provider auth/quota/reasoning and updater paths, installed clean-profile checks, throttled >60 s download/resume/inference, five-device Android instrumented rerun, and Qwen3 `/no_think` patch port remain pending; no workflow **Verified**; no tag/release created; 34 backlog issues await verified preview release before closure.

## 2026-12-19 - Download resilience, unified local-model source and AI error handling

- **Shared local-model catalog:** `core/catalog/local-models.json` and `core/src/local_catalog.rs` now own model IDs, pinned HTTPS GGUF URLs, exact bytes, SHA-256, licenses, RAM tiers, languages/capabilities, ChatML/Llama-3/Gemma-3 prompt templates and stop tokens. Nine curated models cover both former desktop lists and the Android catalog: Qwen3 0.6B/1.7B/4B, Qwen2.5 0.5B/1.5B, Llama 3.2 1B, Gemma 3 270M/1B and SmolLM2 360M. Desktop downloads directly from the pinned source; Android packages the same asset via Gradle, opens the same source URL in the external browser (no `INTERNET` permission and no network client), and accepts a raw catalog GGUF only when exact size and SHA-256 match, storing it app-private. `.lekhokmodel` manifests gain optional `promptFormat` resolved from the shared catalog. `platforms/README.md` records the same-source contract for future shells.
- **Unified Local AI list:** Settings → Local AI now renders one list of all catalog models plus imported/installed packs (Active/Use/Remove/Import, RAM gating, source/license/prompt-format metadata); the separate Recommended and Free on-device sections and Ollama download list are retired. Ollama remains an optional localhost preset in Cloud AI settings. GPU/Vulkan and runtime unload/refresh controls remain.
- **Download transport:** new `core/src/download.rs` uses a dedicated agent with connect/read/write idle timeouts and no overall deadline, `Range` resume with 206 `Content-Range` validation, safe 200 restart, bounded retries, cancellation, deterministic `.part` cleanup, exact byte caps, SHA-256 verification and friendly timeout/interrupted/IO errors. Model downloads expose `downloading`/`verified`/`packing`/`installing`/`installed`/`cancelled`/`error` plus **Cancel** via `model_catalog_cancel`; updater and dictionary use the same transport. Updater failures report stage-specific sanitized causes instead of always blaming the network; `update.available` uses a non-reportable toast that no longer enters the persisted/reportable issue ring.
- **Cloud AI / issue hygiene:** 429 quota/billing bodies classify as non-retryable `QuotaExceeded`, plain 429 rate limits still retry once, and 400 API-key errors map to `Auth`. Google Gemini 2.5 Flash/Flash-Lite requests set `thinkingBudget=0` while Pro/unknown models omit the field. Ghost requests use the strict 96-token/5-second policy with no empty-budget escalation, circuit-break auth/quota/request/TokenLimit failures per provider/model until settings or key change, and do not create reportable issues for expected auth/quota/config/empty/provider failures; explicit actions keep bounded budget escalation. `formatAiError()` distinguishes quota, rejected key, rate limit and network. Issue reports validate internal `code`/`action` with a safe identifier allowlist (preserving `dictionary.external-selection`), keep message scrubbing, and record event-time app version/build.
- **Tests:** core `--all-targets` **210 passed / 2 ignored**, `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1571 ms**, p95 **0.3533 ms**, mean **0.1707 ms**); mobile core `--no-default-features` **161 passed**; desktop Rust **192 passed / 5 ignored**, npm build + **97 tests**; bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.005 ms** / p99 **0.009 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; caret-icon **23 passed / 2 ignored**; Windows IME **23 passed**; Android JVM **33 passed**; Android 3-ABI native core rebuilt (`-SkipBindings`), `check-android-core-sync` PASS, debug APK **BUILD SUCCESSFUL** (JDK 21) and packages `assets/local-models.json`; contrast **174 pairs, 0 below threshold, 12 manual review PASS**; fmt PASS; debug desktop exe built.
- **Limits/pending live checks:** real throttled >60 s model download/resume/cancel + inference check; unified Local AI list UI click/layout check on desktop and Android; real provider auth/quota/reasoning-model checks; five-device Android `FullCorpusInstrumentedTest` rerun; installed public-artifact/clean-profile checks; Qwen3 `/no_think` + think-block stripping remains in the untouched old `compilot` worktree and is not part of this change. No workflow **Verified**.

## 2026-12-19 - Universal writable-surface scope

- **Scope:** every user-writable focused text control in non-blocked apps now uses the shared writable path: Notepad/Word/native editors, browser address bars, Google and other page search boxes, inputs/textareas/contenteditables, Gmail and ordinary headers/fields, code editors (including Scintilla editors mapped to `FieldKind::Normal`), chat and AI prompt boxes (ChatGPT, Gemini, Claude, etc.). Read-only/static text remains non-writable; explicit `Ctrl+Shift+Space` selection stays Copy-only.
- **Classification/site rules:** `classify_field_text` now returns sensitive kinds only for policy-mandated private/financial labels (password/passwd/passcode/passphrase/PIN/pincode, card/credit/debit/cardholder/CVV/CVC/CSC/security-code/expiry/expiration, OTP/one-time/verification/verify/2FA/MFA/two-factor/authenticator/recovery codes or phrases/seed phrase, bank/banking/finance/financial/payment/billing/account/routing/sort/IBAN/SWIFT/IFSC/UPI, SSN/social-security/tax-id, API/access/secret/private keys); ordinary Email/Url/Search/Code/phone/date labels map to `Normal`, chat/prompt/composer/message labels map to `Chat`, and browser omnibox recognition is retained. `read_focused_field_inner` now rejects a sensitive `FieldKind` before reading text (not only in browsers), and Scintilla editors use `Normal` instead of sensitive `Code`. `site_rules::classify` allows ordinary browser/Gmail writing fields and blocks only sensitive `FieldKind`s; existing app blocklists, password checks, incognito, secret/card/token and URL/link/email AI/learning guards remain unchanged. Core/Android `FieldKind` privacy semantics are untouched.
- **Writable probe:** added positive active-edit fallback for focused, enabled, focusable `Edit`/`ComboBox` controls with TextPattern or ValuePattern when `IsReadOnly` is unavailable (browser/Electron contenteditables). Explicit read-only signals from any source always win over the fallback; static documents/text never qualify. A local synthetic Chrome page UIA metadata probe confirmed contenteditable/textarea/search Edit controls report `IsReadOnly=false` while a readonly input, the RootWebArea document and static Text report `IsReadOnly=true`.
- **Tests (merged with PR #112 learning spelling slice):** desktop Rust **185 passed / 5 ignored** (updated universal classification tests: browser/native address labels, Website URL, Gmail To/Subject/Search, phone, code editor, ChatGPT/Claude prompt labels now Normal/Chat; expanded password/PIN/passcode/card/CVV/CVC/CSC/OTP/2FA/recovery/bank/finance/payment/billing/account/routing/IBAN/IFSC/UPI/SSN/tax/API/access/secret/private-key/seed blocks verified; read-only precedence over active-edit fallback tested; site-rules Gmail ordinary fields allowed and sensitive kinds blocked; personal-learning spelling/local-correction/AI-validation/backup tests retained); npm build + **93 tests** (`writable-surface.test.mjs` universal scope/production classification/no-sensitive-Code/early-sensitive-field/fallback assertions with CRLF normalization for Windows CI plus `learning-spelling.test.mjs` static assertions). Full local gate rerun: core `--all-targets` **198 passed / 2 ignored**, `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.2536 ms**, p95 **0.4756 ms**, mean **0.2649 ms**, run during parallel gate compile load); mobile core `--no-default-features` **159 passed**; bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.003 ms** / p95 **0.005 ms** / p99 **0.010 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%); `langpacks` PASS (60 cases, 100% accuracy/coverage); `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; desktop caret-icon **23 passed**; Windows IME **23 passed**; Android core sync PASS + debug APK **BUILD SUCCESSFUL** (JDK 21); contrast **174 pairs, 0 below threshold, 12 manual review PASS**; fmt PASS; debug desktop exe rebuilt.
- **Limits:** live UI checks across Chrome Google search, ChatGPT/Gemini/Claude prompts, Gmail fields/compose, page URL/search inputs, Notepad/Word/VS Code/native fields, read-only pages, and password/PIN/card/OTP/finance/secret/blocked-app/incognito fields remain pending; no workflow **Verified**.

## 2026-12-19 - Personal learning spelling correction slice

- **Personal learning pipeline:** new `desktop/src-tauri/src/learning.rs` runs a bounded ordered background worker (256 queued texts, off the keystroke path). Editor learning now commits at natural word boundaries after a 700 ms idle pause, on Enter, and on blur; external UIA learning finalizes a trailing word on field/app change. Existing incognito, sensitive-field/content, disabled-app, accepted-line and AI-origin guards remain.
- **Local-first spelling before storage:** correction memory, local dictionary valid words (installed pack + synced shared cache), builtin high-confidence typo fixes and dictionary typo fixes resolve words locally while preserving punctuation/casing; URLs, emails, numbers and opaque tokens are never corrected or sent. New explicit `learningAiSpelling` setting (off by default; serialized, backed up/restored, Settings toggle with local/cloud disclosure) routes only unresolved bounded words/phrases to the selected local `.lekhokmodel` or configured cloud AI through a new language-neutral `AiAction::SpellCorrect` instruction. Output is validated as spelling-only (equal word count, same script/leading case/punctuation skeleton, protected segments unchanged, small Damerau edit distance, only locally unknown tokens editable); failures fall back to locally normalized text. Validated single-token corrections are cached in existing correction memory.
- **Insert-only exact-match skip:** `Predictor::observe_new_only`, `Engine::learn_corrected` and `Engine::learn_new_only_quiet` store only new words, phrases, bigrams and trigrams; exact existing entries are skipped without count/recency increments. Local-dictionary exact words and phrases are skipped as learn targets while new context n-grams/phrases can still be stored once. `Tokenizer::word_spans` is the shared Unicode span helper. Profile schema v3, DPAPI live encryption, Learned Data controls and passphrase-encrypted backup/Drive sync are unchanged.
- **Editor/external safety fixes:** inline AI chip replacements now join the AI-inserted guard; editor learning queues line snapshots through the single worker so blur/Enter/boundary commits never double-count or block typing; accepted local suggestion learning and external accepted text also route through the worker.
- **Tests (branch `feat/personal-learning-spelling`, fresh worktree from `main` `918d1db`):** core `--all-targets` **198 passed / 2 ignored** (+3 core tests for new SpellCorrect prompt, insert-only exact skip/dictionary skip, corrected memory + forgotten); mobile core `--no-default-features` **159 passed**; desktop Rust **181 passed / 5 ignored** (+6: learning local correction/AI validation/Bengali, settings backup merge, loopback tests retained); npm build + **89 tests** (+3 static `learning-spelling.test.mjs`); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; caret **23 passed / 2 ignored**; `predict_bench` 640 calls p50 **0.2333 ms** / p95 **0.4121 ms** / mean **0.2343 ms** (run alongside parallel test compiles); bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.013 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%); langpacks PASS (20 packs/60 cases/100%); ablation PASS (0.0 delta); contrast **174 pairs, 0 below threshold, 12 manual review PASS**; Android 3-ABI core rebuilt (`-SkipBindings`), `check-android-core-sync` PASS, debug APK **BUILD SUCCESSFUL**; debug desktop exe built; `cargo fmt` PASS. Desktop tests used approved `TEMP`/`TMP` (`C:\Users\rj_ru\AppData\Local\Temp\opencode`) to avoid the existing temp-folder lock artifact.
- **Limits:** live UI check of the Settings toggle, editor/external learning and real local/cloud AI spelling call not run; no workflow Verified. AI fallback is off by default and remote mode sends unresolved words/phrases to the configured endpoint (disclosed in Settings). Local dictionary validity depends on installed `.lekhokdict`/shared cache; full per-language offline dictionaries are still needed to avoid AI calls for languages without packs. Strict insert-only skip stops count growth for new learning (ranking keeps existing count-based scoring); existing stored typos are not retroactively cleaned; negative feedback/recency decay and UIA coverage limits outside Windows Accessibility remain open.

## 2026-12-19 - Browser address bar (omnibox) exception (superseded by universal writable-surface scope)

- **Classification:** `site_rules::is_browser_omnibox` recognizes supported browser apps (`chrome`, `msedge`, `firefox`) by omnibox-specific UIA labels/classes (`OmniboxViewViews`/`OmniboxView`, `Address and search bar`, `Search or type URL`, `Search or enter address`/web address, Google/Bing enter-address labels, `urlbar`). `classify_field_text` checks it before the generic URL rule and returns `FieldKind::Normal`; non-browser labels and generic browser page URL fields still return `FieldKind::Url`.
- **Site rules:** `site_rules::classify` allows the confirmed browser omnibox before the Gmail/site header rules (including on Gmail tabs) with label `Browser address bar`; page Search/Subject/To/Cc/Bcc/URL/sensitive fields stay blocked. Existing master switch, per-app allow/opt-out, writable probe, incognito, secret/card/digit guards, and URL/link/email/long-token guards for AI/learning remain unchanged.
- **Tests:** desktop Rust **179 passed / 5 ignored** (+1 new `site_rules::tests::browser_omnibox_is_allowed_even_on_gmail_tabs_but_page_fields_stay_blocked`; updated `semantic_field_classification_blocks_private_roles` covers Chrome/Edge/Firefox omnibox names vs page/non-browser URL fields); npm build + **90 tests** (+1 static `writable-surface.test.mjs` omnibox assertions); `cargo fmt` PASS. Full local gate rerun: core `--all-targets` **195 passed / 2 ignored**; mobile core `--no-default-features` **157 passed**; bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.011 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; Android core sync PASS + debug APK **BUILD SUCCESSFUL** (JDK 21); contrast **174 pairs, 0 below threshold, 12 manual review PASS**; debug desktop exe built.
- **Limits:** only the supported browser app IDs (`chrome`/`msedge`/`firefox`) are recognized; browser UI localization without an `OmniboxView*`/`urlbar` class and without one of the known labels may still fall back to the generic URL rule (conservative). Full URLs still hit existing URL guards for AI/learning; raw omnibox text is not stored in diagnostics/logs. Live address-bar UI verification pending; no workflow Verified.

## 2026-12-19 - Writable-surface gating for automatic ghost and explicit selection popup

- **Shared probe:** `assist.rs` adds `WritableEvidence` / `resolve_writable` and Windows `probe_writable_element` (password failure, UIA TextRange `UIA_IsReadOnlyAttributeId` on selection/document fallback, ValuePattern `CurrentIsReadOnly`, native Scintilla `SCI_GETREADONLY`, Edit/RichEdit `ES_READONLY`). Any read-only signal wins; unknown/static/mixed evidence is not writable. `has_editable_pattern` now requires the writable verdict; read-only TextPattern/ValuePattern surfaces are detected and reported separately.
- **Propagation:** `CaretSurface` and `FocusedField` carry real writability; `menu_field_from_surface`, `scintilla_caret_surface`, `read_selection_field`, `read_focused_field_inner`, `read_focused_field_whole` and `last_surface_field` preserve it; cached surfaces are revalidated against current focus/target; `caret_menu_context` fallback defaults to `writable:false`; hardcoded production `writable:true` values removed.
- **Automatic gates:** `read_focused_field` returns only writable fields; `start` guards a non-writable field (flush previous learning, cancel AI/proofread, hide ghost, clear context, diagnostics `gate=read-only`), bypasses UIA-miss grace for a read-only focused surface, `learn_typed_chunk` rejects non-writable fields, `maybe_ai_with`/`maybe_proofread`/`force_suggest`/`force_review`/`force_check` reject read-only fields, and the caret icon hides on non-writable surfaces and clears stale cache. `focused_field_refused` remains sensitive/blocked-only so explicit read-only selection stays open.
- **Explicit popup:** writable fields capture selection scope (via `focused_selection_text`) or whole-field scope; read-only selections are selection-only with `writable:false`, Apply disabled, Copy enabled; read-only with no selection returns a polite "Select text to use actions..." warning without any model call. `show_caret_menu` refuses whole-field read-only openings; `read_whole_text_for_surface` refuses non-writable snapshots; `field_matches_pending`/`caret_apply`/`apply_whole_field` reject writable-state changes and fresh non-writable targets. `caret-menu.html` defaults missing writable to false, blocks whole-field runs on non-writable surfaces and shows read-only selection status/Copy-only result.
- **Tests (branch `feat/writable-surface-gating`, fresh worktree from `main` `918d1db`):** `cargo fmt` PASS; desktop Rust **178 passed / 5 ignored** (+3: conservative writable evidence/conflict/password test, menu surface read-only flag preservation, pending Apply writable-change refusal; existing 175 tests retained); npm build + **89 tests** (+3 static: updated caret menu/inline tests + new `writable-surface.test.mjs`; existing 86 retained). Full local gate also rerun: core `--all-targets` **195 passed / 2 ignored**; mobile core `--no-default-features` **157 passed**; bench **10 + 1 tests**, `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.014 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; Android core sync PASS + debug APK **BUILD SUCCESSFUL** (JDK 21); contrast **174 pairs, 0 below, 12 manual review PASS**; debug desktop exe built.
- **Live UI/remaining:** real-app checks of Notepad writable vs read-only, Chrome read-only selection/no-selection and contenteditable, Notepad++ read-only, password-field exclusion and learning exclusion are pending; no workflow Verified. Scintilla selection-only popup is not implemented (read-only Scintilla hides automatic paths and gives the select-text/unsupported notice); app providers that do not report `IsReadOnly` are treated as not writable by design.

## 2026-12-19 - v0.1.29-preview release prep

- **Release prep:** feature merged on public `main` (PR #108 squash
  `7ae80a6`; docs PR #109 `2f9caf1`) with hosted CI runs green. Version bumped
  to `0.1.29-preview` (`version_code=129`) across `core/Cargo.toml` and
  core/desktop/core-ffi/bench/windows-ime lockfiles, `desktop/package.json`,
  `desktop/src-tauri/Cargo.toml` + `tauri.conf.json` and
  `android/app/build.gradle.kts`; `node scripts/verify-version.mjs
  v0.1.29-preview` PASS. Android native core rebuilt for all three ABIs with
  `-SkipBindings`, `android/core-artifacts.json` synced (core
  0.1.29-preview) and `check-android-core-sync.mjs` PASS. Release notes added
  at `docs/release-notes/0.1.29-preview.md`; preview only (no signing secrets,
  no Verified workflows); tag/publish recorded after the release run.
- **Full local gate:** core **195 passed / 2 ignored**; `predict_bench` 640
  calls p50 **0.1466 ms** / p95 **0.1959 ms** / mean **0.1305 ms**; bench
  **10 + 1 assistant tests passed**, `bench --check` PASS (175 samples, p50
  **0.002 ms** / p95 **0.004 ms** / p99 **0.009 ms**; typos/grammar 100%,
  LID 99.1%); `langpacks` PASS (20 packs, 60 cases, 100%); `ablation` PASS
  (0.0 delta); desktop Rust **175 passed / 5 ignored**; npm build + **86
  tests**; caret **23 passed / 2 ignored**; FFI **12 passed / 1 ignored + 2
  conformance**; Windows IME **23 passed** + release DLL; mobile core **157
  passed**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL** +
  privacy guard PASS; contrast audit **174 pairs, 0 below threshold, 12
  manual review PASS**; version verifier, Android core sync, fmt PASS. Both
  repos remain public with Issues enabled. Live UI/real Google credential
  checks and installed public-artifact checks remain pending; no workflow
  **Verified**.

## 2026-12-18 - Immediate meaning popup and optional Google Cloud Translation fallback

- **Immediate loading popup:** `trigger_external_meaning` now shows the
  pre-created non-activating `meaning-popup` loading frame (`phase: loading`,
  quick cursor anchor) before any UIA/clipboard selection capture or network
  call; `assist::read_meaning_surface` runs in `spawn_blocking`, the popup
  re-anchors to the captured selection/caret, and `MEANING_POPUP_GENERATION` /
  `MEANING_LOOKUP_GENERATION` plus `show_meaning_loading` / cancellation checks
  drop stale capture or result frames. Closing, hiding, foreground change,
  typing, Esc, or a new shortcut increments both generations and cancels the
  stale lookup; the foreground watcher invalidates immediately. The editor
  `lookupMeaningFromEditor` popup shows an inline spinner before awaiting
  `dictionary_lookup` and calls `meaning_lookup_cancel` when hidden. Both
  external and editor popups render a Google Cloud Translation badge/body and
  reduced-motion spinner styling.
- **Lookup order and privacy:** `compute_definition` resolves installed offline
  `.lekhokdict` pack -> synced shared side dictionary cache -> optional Google
  Cloud Translation (Basic v2 or Advanced v3) -> the existing app AI source
  (`assist_ai_source == "local"` uses the local `.lekhokmodel` path, otherwise
  the configured cloud AI source) with `DICTIONARY_PROMPT`.
  Privacy field/site/app/secret gates and incognito apply before any network
  stage; explicit action only, no typing-path network. Google failures, missing
  credentials or empty output silently fall through to AI; the final error is
  shown only when every stage fails. `DefinitionResult.source` adds
  `google_translate` plus the provider label.
- **Google Cloud Translation client:** new
  `desktop/src-tauri/src/google_translate.rs`. Basic v2 stores the API key in
  Windows Credential Manager service `app.lekhok.desktop.translate` and sends
  it only in `x-goog-api-key` to the fixed v2 endpoint (never in a URL or log).
  Advanced v3 validates imported service-account JSON (type, email, project ID,
  PKCS#8 RSA key), stores the minimal credential in a Windows
  DPAPI-protected file (`google-translate-service-account.bin`), mints a
  short-lived RS256 JWT and exchanges it at the fixed token URL with
  `cloud-translation` scope, caches the access token in memory only (bounded
  expiry, cleared on save/remove), and posts to the fixed v3
  `projects/{projectId}/locations/global:translateText` endpoint with a Bearer
  header. Target is `en` for Bengali-script input and `bn` otherwise; output is
  cleaned/bounded; errors are sanitized and credentials never logged.
- **Settings, backup and sync:** added
  `DesktopSettings.google_translate_enabled` (off),
  `google_translate_edition` (`basic`/`advanced`), and
  `google_translate_project_id` (non-secret), with serde defaults,
  normalization/migration, backup snapshot/merge and portable sync inclusion of
  only the non-secret fields. New Settings -> **Google Cloud Translation**
  panel (nav/search-indexed) has off-by-default enable toggle, edition selector,
  Basic API key save/remove, Advanced project ID + service-account import/remove,
  masked credential statuses and privacy notes; importing a service account
  sets Advanced edition and the project ID. New commands
  `google_translate_status`, `google_translate_save_key`,
  `google_translate_remove_key`, `google_translate_pick_service_account`,
  `google_translate_import_service_account`,
  `google_translate_remove_service_account`. Keys, service-account private key
  and tokens are excluded from settings, backups and sync snapshots.
- **Tests/gate:** desktop Rust **175 passed / 5 ignored** (+11: 8
  `google_translate` tests for target script direction, service-account
  validation, Basic header key/response/error sanitization, Advanced v3 JWT
  token exchange/cache path, JWT claims and output cleanup; 3 main tests for
  settings sanitization, non-secret backup fields and lookup order); npm build
  + **86 tests** (+6 static `google-translate.test.mjs`); core **195 passed /
  2 ignored**; `predict_bench` 640 calls p50 **0.1853 ms** / p95 **0.3989 ms**
  / mean **0.1970 ms**; bench **10 + 1 tests** + `--check` PASS (175 samples,
  p50 **0.003 ms** / p95 **0.005 ms** / p99 **0.011 ms**; typos/grammar 100%,
  LID 99.1%); `langpacks` PASS (20 packs/60 cases/100%); `ablation` PASS (0.0
  delta); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23
  passed** + release DLL; mobile core **157 passed**; caret **23 passed / 2
  ignored**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL** +
  privacy guard PASS; contrast **174 pairs, 0 below threshold, 12 manual
  review**; format, version and Android core sync PASS. Note: the local
  desktop test run required `TEMP`/`TMP` set to the approved
  `...\Temp\opencode` folder because the default temp folder held a
  pre-existing file lock affecting two unrelated `ai_profiles` temp-file tests;
  rerun under the approved temp passed all 175.
- **Merge and CI:** PR #108 squash-merged to `main` as `7ae80a6`; hosted
  CI runs **50354356803** (branch push) and **50354408970** (PR) passed core,
  bench, desktop, caret, FFI, Windows IME, Android and Android core sync
  (Desktop installer skipped on non-`main`); both public repos retain Issues.
- **Pending:** live UI/API checks (shortcut spinner and re-anchor, close/typing
  cancel in editor and named apps, real Google Cloud Translation Basic v2 and
  Advanced v3 credentials/quotas/errors, Settings credential save/import/remove
  through real dialogs, installed public artifact) were not run; no workflow is
  **Verified**. No new release cut; current public release remains
  `v0.1.28-preview`.

## 2026-12-18 - v0.1.28-preview release prep

- **Release prep:** combined Slice A/B/C commits on public `main` (`548d729`,
  `a21aafd`, `101a3d2`) with all hosted CI runs green. Version bumped to
  `0.1.28-preview` (`version_code=128`) across core/desktop/core-ffi/bench/
  windows-ime manifests and lockfiles, `desktop/package.json`,
  `desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
  `node scripts/verify-version.mjs v0.1.28-preview` PASS. Android native core
  rebuilt for all three ABIs with `-SkipBindings`, `android/core-artifacts.json`
  synced (core 0.1.28-preview) and `check-android-core-sync.mjs` PASS. Shared
  side dictionary asset published in public `rjruet/compilot-release` release
  `shared-dictionary-2026.12.18` (`lekhok-shared-side-2026.12.18.lekhokdict`,
  4,802 bytes, SHA-256 `14ca7e8c…7050`) and downloaded/verified against the
  pinned catalog. Release notes added at `docs/release-notes/0.1.28-preview.md`;
  preview only (no signing secrets, no Verified workflows); tag/publish recorded
  after the release run.
- **Full local gate:** core **195 passed / 2 ignored**; `predict_bench` 640
  calls p50 **0.1400 ms** / p95 **0.1736 ms** / mean **0.1198 ms**; bench
  **10 + 1 assistant tests passed**, `bench --check` PASS (175 samples, p50
  0.002 / p95 0.004 / p99 0.007 ms; typos/grammar 100%, LID 99.1%);
  `langpacks` PASS (20 packs, 60 cases, 100% accuracy/coverage); `ablation`
  PASS (0.0 delta); desktop Rust **164 passed / 5 ignored**; npm build + **80
  tests**; caret **23 passed / 2 ignored**; FFI **12 passed / 1 ignored + 2
  conformance**; Windows IME **23 passed** + release DLL; mobile core **157
  passed**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL** +
  privacy guard PASS; contrast audit **174 pairs, 0 below threshold, 12 manual
  review PASS**; version verifier, Android core sync. fmt PASS. Both repos
  remain public with Issues enabled. Live UI/selection/clipboard/shared-
  dictionary/export checks and installed public-artifact checks remain pending;
  no workflow **Verified**.

## 2026-12-18 - System-wide shared dictionary meanings and side-dictionary sync (Slice C)

- **Selection capture:** `assist::read_meaning_surface` checks privacy
  metadata first (`read_caret_surface(false)`), then uses the native UIA
  selection, then an explicit-shortcut bounded clipboard copy fallback
  (`Ctrl+C` via `SendInput`, clipboard formats snapshotted and restored
  exactly, max 161 chars), then the caret word. No background reads, logs or
  persistence; every path still runs field/site/secret gates. Explicit meaning
  lookup no longer requires the app to be enabled/not-disabled in suggestion
  settings; only the privacy block list, sensitive fields/sites and secrets
  refuse it.
- **Lookup order:** `compute_definition` checks the installed offline pack,
  then the synced shared side dictionary cache, then optional AI fallback only
  on an explicit shortcut with meanings/AI enabled, not incognito and not
  sensitive. `DefinitionResult.source` now distinguishes `shared`; editor and
  external meaning popups badge it **Shared dictionary** and show its license
  and attribution.
- **Shared side dictionary:** added pinned `SHARED_CATALOG` entry
  `lekhok-shared-side` `2026.12.18` pointing to the public
  `rjruet/compilot-release` release tag `shared-dictionary-2026.12.18`
  (`lekhok-shared-side-2026.12.18.lekhokdict`, 4,802 bytes, 24 entries,
  SHA-256 `14ca7e8c…7050`). The asset and `SHA256SUMS.txt` were published in
  the public release repo. `DictionaryState` caches it separately
  (`shared-dictionary.lekhokdict`), reuses the same HTTPS size/SHA-256
  verification path (`shared_sync`), and exposes exact size/hash-verified lookup
  without touching the primary pack. Settings → Offline Dictionary shows the
  shared side dictionary, **Sync shared dictionary**, progress, release link
  and a metadata-only status line.
- **Suggest to shared dictionary:** both editor and external meaning popups
  offer an explicit suggestion action; the editor opens a review/edit form
  (word/phrase, language, POS, meanings, translations, source, license,
  attribution) and the external popup shows a two-step review before saving.
  Payloads are sanitized/bounded and rejected if they contain links, emails,
  secrets or field text; nothing auto-uploads. Suggestions are stored only in
  local `shared-dictionary-suggestions.json`, listed for review in Settings,
  with explicit Export JSON and Clear actions for the next pack release.
- **Tests:** desktop Rust **164 passed / 5 ignored** (+4: caret-word extraction,
  shared-catalog pin, separate shared-cache lookup, contribution sanitization);
  npm build + **80 tests** (+2 static selection-capture/shared-dictionary UI
  tests); core unchanged **195 passed / 2 ignored**; fmt PASS. Live
  installed-app selection/clipboard/sync UI checks and public artifact checks
  remain pending; no workflow **Verified**.

## 2026-12-18 - Stable local-first ghost and anchored typo/grammar chips (Slice B)

- **Frozen pending AI:** `assist.rs` no longer paints streamed partials,
  placeholders or a drafting secondary slot. While an AI fallback request is
  pending the current local ghost and fix chips stay frozen; only a validated
  final answer can append an alternate or become primary. Removed
  `paint_partial`, `update_ai_draft`, `merge_ai_draft`, `should_paint_ai_partial`
  and the `ai_draft` field; the secondary slot is final/ready only. Stale results
  are dropped by generation, line/suffix/app/target/context checks and a stable
  fingerprint; cancellation is checked before/after execution. A 16-entry
  session-only in-memory cache (`ghost_cache`) avoids duplicate network calls
  for the same line/caret/context/app/style fingerprint and is never persisted.
- **Ghost state machine:** `GhostPhase` records `idle`, `local-resolving`,
  `local-shown`, `ai-pending`, `ai-ready`, `accepted`, and `dismissed`
  transitions; `WriteAnywhereDiagnostics.ghost_phase` exposes only the phase
  name (metadata-only).
- **Editor chips:** `desktop/src/main.ts` centers correction chips above the
  DOM Range rect of the corrected span, clamps horizontally inside the editor
  wrap, stacks overlapping neighbor chips into additional lanes (above or below
  when the top edge is tight), and freezes mounted ghost/chips while an AI
  correction request is pending for the exact same text. Typing changes the
  value and immediately leaves the freeze so stale visuals still hide at once.
- **External chips:** `assist.rs` computes corrected char spans (word-expanded,
  pure insertions anchored to the adjacent word), reads UIA TextRange bounding
  rectangles (`GetBoundingRectangles`, unioned) only on the display path, falls
  back to the caret/ghost position when UIA geometry is unavailable, converts
  physical pixels with the window DPI scale, clamps per-monitor work areas, lane-
  stacks neighbors, and sends overlay-local chip boxes to `assist.html`. The
  overlay renders a separate anchored chips layer, highlights the active chip,
  keeps the normal ghost/fallback behavior, and never uses screenshot/OCR or
  background capture.
- **Tests:** desktop Rust **160 passed / 5 ignored** (+3: word-expanded/insertion
  chip spans, chip centering/lane-stacking/monitor clamp/fallback, ghost phase +
  fingerprint stability); npm build + **78 tests** (+1 static `assist-overlay`
  anchored-chip/freeze assertions, updated draft assertions); core unchanged
  **195 passed / 2 ignored**; fmt PASS. Live named-app/browser UI checks and
  installed artifact checks remain pending; no workflow **Verified**.

## 2026-12-18 - Google AI Studio (Gemini) model discovery and reliable AI connectivity (Slice A)

- **Gemini provider/model list:** `core/src/ai.rs` now accepts `ApiFormat::Google`
  in model discovery, calls `GET {base}/models` on
  `https://generativelanguage.googleapis.com/v1beta`, sends the key only in the
  `x-goog-api-key` header (never a URL/query or error/log), requires a saved key,
  parses `models[]`, normalizes `models/` prefixes, filters to
  `supportedGenerationMethods` containing `generateContent`, and sorts models
  into free-tier / paid / unknown groups. A dated conservative catalog marks
  known flash families free and pro/ultra families paid; unknown models stay
  unknown and the UI groups them as **Pricing unknown — check Google AI Studio**.
  Settings labels the preset **Google AI Studio (Gemini)** with live model
  discovery.
- **Connectivity/retries:** request paths retry bounded transient failures
  (transport/DNS/timeout/reset, HTTP 408/429/5xx) up to 3 total attempts with
  exponential backoff, deterministic jitter, `Retry-After` (clamped 1–5 s), and
  cancellation checks; auth errors (401/403) are classified as `Auth` and never
  retried, 400/404/422 request errors as `Request` and never retried, and
  invalid/response errors stay separate. Streaming setup retries before any
  output; no duplicate output is painted. Settings Test/Find models show calm
  status text (`Connecting…`, `Looking…`, `Last failed: …`, `Retry`) and map
  network/rate-limit errors to guidance instead of raw transport text.
- **Tests/evidence:** core **195 passed / 2 ignored** (+3: Google model-list
  header/normalization/filter test, request-error no-retry mock, retry-delay
  bounds/Retry-After), including the existing retrying 500/auth no-retry test;
  desktop Rust **157 passed / 5 ignored**; npm build + **77 tests** (+4 static
  `ai-provider.test.mjs`); mobile core (`--no-default-features`) **157 passed**;
  bench `--check` **PASS** (175 samples, p50 0.004 / p95 0.008 / p99 0.019 ms;
  typos/grammar 100%, LID 99.1%); fmt PASS. Live authenticated Gemini
  model-list/request checks and installed UI checks remain pending; no workflow
  **Verified**.

## 2026-12-18 - v0.1.27-preview release prep

- **Release prep:** GitHub issue management commit `a297d7f` on public `main`
  (CI run **50319706247** succeeded all jobs, including the main installer build
  with embedded OAuth build-info verification; `rjruet/compilot` and
  `rjruet/compilot-release` remain public). Version bumped to
  `0.1.27-preview` (`version_code=127`) across core/desktop/core-ffi/bench/
  windows-ime manifests and lockfiles, `desktop/package.json`,
  `desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
  `node scripts/verify-version.mjs v0.1.27-preview` PASS. Android native core
  rebuilt for all three ABIs with `-SkipBindings`, `android/core-artifacts.json`
  synced (core 0.1.27-preview) and `check-android-core-sync.mjs` PASS. Release
  notes added at `docs/release-notes/0.1.27-preview.md`; preview only (no
  signing secrets, no Verified workflows); tag/publish recorded after the
  release run.
- **Post-bump reruns:** core **189 passed / 2 ignored**; desktop **157 passed /
  5 ignored**; npm build + **73 tests**; Android **29 JVM tests** + debug APK
  **BUILD SUCCESSFUL**; version verifier and Android core sync PASS; fmt PASS.
- **Preview release published (v0.1.27-preview, 2026-12-18T15:10:34Z):** PR #101
  merged as `2fe2d84`; tag `v0.1.27-preview` pushed; release run **50322330542**
  succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.27-preview as a
  pre-release. Every downloaded asset matched `SHA256SUMS.txt`: installer
  `c1aa0f72…` 11,778,374 bytes; portable ZIP `a9a7fdfc…` 6,092,327 bytes
  (contains `lekhok-desktop.exe` 17,794,048 bytes); APK `b39a8a76…` 20,099,675
  bytes; standalone EXE `50740f6a…` 17,794,048 bytes. Standalone EXE
  `--build-info` reports `version=0.1.27-preview` / `ghost_model=gpt-6-luna` /
  `google_oauth_client=builtin` / `google_oauth_client_secret=embedded`;
  Authenticode `NotSigned`; signing notes `Unsigned preview` /
  `Debug key (preview only)`. `rjruet/compilot` and `rjruet/compilot-release`
  remain public. Live authenticated GitHub token/report/fetch, popup Report
  click-through, installed public-artifact and clean-profile checks remain
  pending; no workflow is **Verified**.

## 2026-12-18 - GitHub issue management

- **Source/release repositories:** `rjruet/compilot` is public;
  `rjruet/compilot-release` remains public with Issues enabled (verified with
  `gh repo view`).
- **Collection fixes:** `DesktopIssue` now carries a stable `id`;
  `report_issue` assigns `i-<millis>-<seq>` IDs, persists immediately, keeps a
  200-entry `lekhok-diagnostics.jsonl` ring, and `merged_issues` combines
  in-memory and persisted records newest-first, deduplicated by ID. Legacy
  records without IDs migrate deterministically to `legacy-<hash>`.
  `lekhok-issue-reports.json` stores `issueId -> {number,url,sentAtUnix}`;
  Clear removes both files and memory.
- **Windows popup:** `issue-toast.html` now has **Fix / Report / Close**
  (non-issue update notices hide Report), shows inline Reporting/Sent/error
  state, pauses auto-hide via `issue_toast_busy`, and closes after success;
  popup size 430x132.
- **GitHub connection + direct posting:** `issue_report.rs` stores a
  fine-grained token only in Windows Credential Manager (`app.lekhok.desktop.github`
  / `github-token`, target `github-token.app.lekhok.desktop.github`), provides
  save/status/remove/test, posts scrubbed metadata-only issues to
  `https://api.github.com/repos/rjruet/compilot-release/issues` with
  `Lekhok-Issue-ID` marker duplicate search and API version/User-Agent headers,
  marks Sent only on GitHub success, and fetches open/closed repo issues
  (excluding PRs) for the menu. No token or content is logged; no network call
  runs on the typing path/startup.
- **Simplified Issues menu:** removed the old preview `<pre>`, consent checkbox,
  Preview metadata report/Open GitHub issue buttons and obsolete
  `issue_report_preview`/`issue_report_open`/`desktop_persisted_issues`/
  `desktop_issues` commands. Added GitHub connection controls, local issue rows
  with Not sent + **Report Now** or **Sent #number** + Open on GitHub, and a
  GitHub issues list with Open/Closed state + refresh. `github_issue_open`
  validates the number and opens the HTTPS issue URL.
- **Tests/gate:** desktop Rust **157 passed / 5 ignored** (+3: 8 rewritten
  `issue_report` unit tests for scrubber/payload marker/bounds/API parsing/error
  mapping/token validation plus stable issue-ID/legacy migration test); npm
  build + **73 tests** (+1 rewritten static suite covering direct posting,
  popup buttons, menu cleanup and GitHub list); core **189 passed / 2 ignored**;
  mobile **157 passed**; `predict_bench` 640 calls p50 **0.1430 ms** / p95
  **0.1861 ms** / mean **0.1249 ms**; bench `--check` PASS (175 samples, p50
  0.002 / p95 0.004 / p99 0.008 ms; typos/grammar 100%, LID 99.1%; bench 10 + 1
  assistant tests); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME
  **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android **29
  JVM tests** + debug APK **BUILD SUCCESSFUL** + privacy/core-sync PASS;
  contrast audit **174 pairs, 0 below threshold, 12 manual review PASS**; fmt
  PASS.
- **Still open:** live authenticated GitHub token save/test/report/fetch against
  `rjruet/compilot-release`, real popup Report click-through, token error/path
  checks, installed public-artifact/clean-profile checks; no workflow is
  **Verified**.

## 2026-12-18 - v0.1.26-preview release prep

- **Release prep:** PR #98 merged (`99d3c4d`, simplified Sync settings UI
  removing manual OAuth override and redundant Drive buttons). Version bumped
  to `0.1.26-preview` (`version_code=126`) across core/desktop/core-ffi/bench/
  windows-ime manifests and lockfiles, `desktop/package.json`,
  `desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
  `node scripts/verify-version.mjs v0.1.26-preview` PASS. Android native core
  rebuilt for all three ABIs with `-SkipBindings`, `android/core-artifacts.json`
  synced (core 0.1.26-preview) and `check-android-core-sync.mjs` PASS. Release
  notes added at `docs/release-notes/0.1.26-preview.md`; preview only (no
  signing secrets, no Verified workflows); tag/publish recorded after the
  release run.
- **Post-bump reruns:** core **189 passed / 2 ignored**; desktop **154 passed /
  5 ignored**; npm build + **72 tests**; Android **29 JVM tests** + debug APK
  **BUILD SUCCESSFUL**; version verifier and Android core sync PASS; fmt PASS.
- **Hosted CI:** main push runs **50304604603** (`99d3c4d`) and **50305505554**
  (`533d8b0`) succeeded across all CI jobs, including `Desktop installer (main
  pushes)` with the repository Google OAuth defaults and embedded build-info
  verification.
- **Preview release published (v0.1.26-preview, 2026-12-18T13:36:28Z):** PR #99
  merged as `533d8b0`; tag `v0.1.26-preview` pushed; release run **50305531709**
  succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.26-preview as a
  pre-release. Every downloaded asset matched `SHA256SUMS.txt`: installer
  `f9dd5e27…` 11,760,328 bytes; portable ZIP `a0128ff1…` 6,028,901 bytes
  (contains `lekhok-desktop.exe` 17,559,552 bytes); APK `7be83077…` 20,099,675
  bytes; standalone EXE `1ef7cd55…` 17,559,552 bytes. Standalone EXE
  `--build-info` reports `version=0.1.26-preview` / `ghost_model=gpt-6-luna` /
  `google_oauth_client=builtin` / `google_oauth_client_secret=embedded`;
  Authenticode `NotSigned`; signing notes `Unsigned preview` /
  `Debug key (preview only)`. Live installed cleaned Sync UI click-through,
  Disconnect/reconnect, built-in Google sign-in/own-Gmail folder/two-device/
  conflict UI, installed public-artifact and clean-profile checks remain
  pending; no workflow is **Verified**.

## 2026-12-18 - Simplified Sync settings UI

- **Cleaner Sync Advanced:** `desktop/web/index.html` removes the Google OAuth
  desktop client ID and client secret override inputs, the built-in OAuth
  explanation paragraph, and the redundant **Connect Google Drive**, **Upload
  this device now** and **Merge from Drive** buttons. The top-level **Sync**
  button already performs sign-in, folder confirmation, merge and upload.
  Advanced now keeps only the sync passphrase, keep-in-memory toggle,
  passphrase/DPAPI status, Lock passphrase, Auto-sync while unlocked, shared
  folder identity, and **Disconnect Google Drive** (needed before switching
  Google accounts).
- **Frontend wiring:** `desktop/src/main.ts` invokes `drive_connect` with blank
  `clientId` and `clientSecret` so the backend always selects the built-in
  `lekhok-sync` client and clears any legacy saved override; removed element
  references/event handlers for the deleted controls and regenerated
  `desktop/web/main.js`. Disconnect, passphrase prompting/confirmation and
  auto-sync behavior are preserved.
- **Backend compatibility:** desktop settings keys (`drive_client_id`,
  `drive_auto_sync`), Tauri commands (`drive_connect`, `drive_disconnect`,
  `drive_sync_now`, `drive_confirm_folder`, `drive_check_folder`,
  `drive_backup`, `drive_restore`), built-in OAuth resolver and build-time
  `LEKHOK_GOOGLE_CLIENT_ID` / `LEKHOK_GOOGLE_CLIENT_SECRET` overrides remain
  unchanged; no secret handling or sync/backup data behavior changed.
- **Tests/gate:** updated static tests for removed controls/retained Disconnect
  and blank-argument `drive_connect` (`builtin-google-oauth.test.mjs`,
  `settings-layout.test.mjs`, `phase2-backup.test.mjs`). Desktop Rust **154
  passed / 5 ignored**; npm build + **72 tests**; core **189 passed / 2
  ignored**; mobile **157 passed**; `predict_bench` 640 calls p50 0.1462 ms /
  p95 0.2412 ms / mean 0.1374 ms; bench `--check` PASS (175 samples, p50 0.002
  / p95 0.004 / p99 0.009 ms; typos/grammar 100%, LID 99.1%; bench 10 + 1
  assistant tests); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME
  **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android **29
  JVM tests** + debug APK **BUILD SUCCESSFUL** + privacy/core-sync PASS;
  contrast audit **174 pairs, 0 below threshold, 12 manual review PASS**; fmt
  PASS.
- **Still open:** live installed-UI click-through of the cleaned Sync Advanced
  section, Disconnect/reconnect account switch, built-in Google sign-in in the
  published preview, two-device merge/conflict and installed public-artifact/
  clean-profile checks; no workflow is **Verified**.

## 2026-12-18 - v0.1.25-preview release prep

- **Release prep:** PR #95 merged (`adb413d`, built-in Google OAuth desktop
  client defaults for Sync). Version bumped to `0.1.25-preview`
  (`version_code=125`) across core/desktop/core-ffi/bench/windows-ime manifests
  and lockfiles, `desktop/package.json`,
  `desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
  `node scripts/verify-version.mjs v0.1.25-preview` PASS. Android native core
  rebuilt for all three ABIs with `-SkipBindings`, `android/core-artifacts.json`
  synced (core 0.1.25-preview) and `check-android-core-sync.mjs` PASS. Release
  notes added at `docs/release-notes/0.1.25-preview.md`; preview only (no
  signing secrets, no Verified workflows); tag/publish recorded after the
  release run.
- **Post-bump reruns:** core **189 passed / 2 ignored**; desktop **154 passed /
  5 ignored**; npm build + **72 tests**; Android **29 JVM tests** + debug APK
  **BUILD SUCCESSFUL**; version verifier and Android core sync PASS; fmt PASS.
- **Hosted CI:** push run **50296531018** on `adb413d` succeeded across all CI
  jobs, including `Desktop installer (main pushes)` with the repository Google
  OAuth variable/secret and the embedded `google_oauth_client=builtin` /
  `google_oauth_client_secret=embedded` build-info verification.
- **Preview release published (v0.1.25-preview, 2026-12-18T12:51:12Z):** PR #96
  merged as `7baa0c7`; tag `v0.1.25-preview` pushed; release run **50297598677**
  succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.25-preview as a
  pre-release. Every downloaded asset matched `SHA256SUMS.txt`: installer
  `8098e792…` 11,758,940 bytes; portable ZIP `07e9adb6…` 6,026,510 bytes
  (contains `lekhok-desktop.exe` 17,552,896 bytes); APK `ddad0243…` 20,099,675
  bytes; standalone EXE `ce1e17e5…` 17,552,896 bytes. Standalone EXE
  `--build-info` reports `version=0.1.25-preview` / `ghost_model=gpt-6-luna` /
  `google_oauth_client=builtin` / `google_oauth_client_secret=embedded`;
  Authenticode `NotSigned`; signing notes `Unsigned preview` /
  `Debug key (preview only)`. Live built-in Google sign-in/own-Gmail folder/
  two-device/conflict/wrong-passphrase UI, installed public-artifact and
  clean-profile checks remain pending; no workflow is **Verified**.

## 2026-12-18 - Built-in Google OAuth desktop client defaults for Sync

- **Built-in client + build-time secret:** `desktop/src-tauri/src/backup.rs`
  now defaults blank Sync Advanced fields to the public `lekhok-sync` Google
  OAuth desktop client ID (`DEFAULT_GOOGLE_CLIENT_ID`) and resolves an optional
  build-time client secret from `LEKHOK_GOOGLE_CLIENT_SECRET` (with
  `LEKHOK_GOOGLE_CLIENT_ID` override support). `desktop/src-tauri/build.rs`
  reads both environment variables (emitting `cargo:rerun-if-env-changed`) and
  writes them to a generated `OUT_DIR` source file without printing the
  secret. Non-empty Advanced fields remain a custom-project override; a
  user-supplied secret is stored bound to that client ID in Windows Credential
  Manager only after Google accepts sign-in, and a custom client never borrows
  the built-in secret. Built-in secrets are never written to settings,
  Credential Manager, backups, sync payloads or logs; `--build-info` reports
  only `google_oauth_client=builtin|missing` and
  `google_oauth_client_secret=embedded|missing`.
- **Workflow wiring:** `.github/workflows/ci.yml` passes the repository
  variable/secret to desktop tests and main installer builds and verifies the
  installer `--build-info`; `.github/workflows/release.yml` passes them to the
  Windows release build and fails the build-info probe if the built-in client
  ID or embedded secret is missing. `.gitignore` excludes local
  `client_secret_*.json` files. `docs/release-setup.md` records the Google
  Cloud project, consent-screen, Drive API and repository setup.
- **Per-user Sync flow:** Clicking **Sync** with blank fields opens the
  browser Google sign-in with the built-in app client; each user picks their
  own Gmail/Google account and consents to `drive.file`, receiving their own
  `My Drive/app.lekhok.desktop/lekhok-sync.lekbackup` shared folder per
  account. The Sync UI explains the built-in default and optional override,
  and opens/highlights the passphrase field if a passphrase is missing before
  folder confirmation, Sync, or Merge from Drive. Existing advanced controls,
  IDs, settings keys, portable-data exclusions, DPAPI profile protection and
  backup behavior are preserved.
- **Tests/gate:** desktop Rust **154 passed / 5 ignored** (+4: blank-field
  built-in resolution, custom override never borrowing the built-in secret,
  stored-override/embedded precedence, build-info presence without values);
  npm build + **72 tests** (+4 static tests in
  `builtin-google-oauth.test.mjs`: built-in ID/client defaults, build/workflow
  secret wiring without secret prefixes, blank-field UI/passphrase flow,
  snapshot/backup/portable secret exclusion); local debug `--build-info` with
  an injected non-real build secret reported `google_oauth_client=builtin` /
  `google_oauth_client_secret=embedded` and leaked no value. Full gate: core
  **189 passed / 2 ignored**, mobile **157 passed** (`--no-default-features`);
  `predict_bench` 640 calls p50 0.1436 ms / p95 0.1774 ms / mean 0.1229 ms;
  bench `--check` PASS (175 samples, p50 0.002 / p95 0.004 / p99 0.008 ms;
  typos/grammar 100%, LID 99.1%; bench tests 10 + 1 assistant corpus); FFI **12
  passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release
  DLL; caret **23 passed / 2 ignored**; Android **29 JVM tests** + debug APK
  **BUILD SUCCESSFUL** + privacy/core-sync PASS; contrast audit **174 pairs, 0
  below threshold, 12 manual review PASS**; fmt PASS.
- **Still open:** live Google sign-in/consent using the embedded built-in
  client in the published preview (with real GitHub Actions secret injection),
  own-Gmail folder inspection, two-device sync/merge/conflict, wrong-passphrase
  failure, installed public-artifact and clean-profile checks; no workflow is
  **Verified**.

## 2026-12-18 - v0.1.24-preview release prep

- **Release prep:** PR #92 merged (`f2fa3a9`, Phase 4 shared
  `app.lekhok.desktop` Drive sync and Sync/Backup UI). Version bumped to
  `0.1.24-preview` (`version_code=124`) across core/desktop/core-ffi/bench/
  windows-ime manifests and lockfiles, `desktop/package.json`,
  `desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
  `node scripts/verify-version.mjs v0.1.24-preview` PASS. Android native core
  rebuilt for all three ABIs with `-SkipBindings`, `android/core-artifacts.json`
  synced (core 0.1.24-preview) and `check-android-core-sync.mjs` PASS. Release
  notes added at `docs/release-notes/0.1.24-preview.md`; preview only (no
  signing secrets, no Verified workflows); tag/publish recorded after the
  release run.
- **Post-bump reruns:** core **189 passed / 2 ignored**; desktop **150 passed /
  5 ignored**; npm build + **68 tests**; Android **29 JVM tests** + debug APK
  **BUILD SUCCESSFUL**; version verifier and Android core sync PASS.
- **Preview release published (v0.1.24-preview, 2026-12-18T11:18:24Z):** PR #93
  merged as `fab2ad6`; tag `v0.1.24-preview` pushed; release run **50283364845**
  succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.24-preview as a
  pre-release. Every downloaded asset matched `SHA256SUMS.txt`: installer
  `ec83d3ad…` 11,735,612 bytes; portable ZIP `0fba312a…` 5,992,809 bytes
  (contains `lekhok-desktop.exe` 17,502,720 bytes); APK `c3f789b2…` 20,099,675
  bytes; standalone EXE `ca5f3c91…` 17,502,720 bytes. Standalone EXE
  `--build-info` reports `version=0.1.24-preview` / `ghost_model=gpt-6-luna`;
  Authenticode `NotSigned`; signing notes `Unsigned preview` /
  `Debug key (preview only)`. Live OAuth/shared-folder/two-device/conflict UI,
  installed public-artifact and clean-profile checks remain pending; no
  workflow is Verified.

## 2026-12-18 - Phase 4 shared app.lekhok.desktop Drive sync and Sync/Backup UI

- **Visible shared folder layout:** new `desktop/src-tauri/src/drive_sync.rs`
  switches to the least-privilege `drive.file` scope and uses one visible
  `app.lekhok.desktop` folder per Google account containing one shared
  encrypted snapshot `lekhok-sync.lekbackup`. All devices signed into that
  Google account share, merge, update and modify the same data; there are no
  per-device folders or files. Other Google accounts have their own separate
  Drive folder. Root and shared-file `appProperties` are verified and
  duplicate/missing/changed folders or changed accounts fail closed.
- **Portable data scope:** sync/backup includes portable settings
  (theme, shortcuts, writing/assist/ghost toggles, dictionary toggles, floating
  AI icon), per-app permissions and tone styles, learned profile, non-secret AI
  endpoint config, and installed dictionary metadata. Machine-local settings
  (`startWithWindows`, `startMinimized`, proxy host/port, GPU), AI keys,
  OAuth tokens/client secret, logs/diagnostics, caches, model binaries and
  20 MB+ dictionary pack binaries are never included.
- **Deterministic auto-merge + conflict handling:** `SyncSnapshot` v4 carries
  per-field/per-app hybrid-logical-clock LWW values with tombstones for removed
  app grants/styles, additive dictionary metadata, deterministic learned-data
  merge (forgotten words win, max counts, newest-source correction tie-break)
  and source metadata. `synchronize_remote` downloads all readable shared
  snapshots, merges all devices, uploads with a Drive `If-Match` ETag
  precondition, and re-fetches/re-merges up to three attempts on HTTP 409/412.
- **Account/folder confirmation + legacy migration:** `drive_connect` performs
  PKCE OAuth for `drive.file` in a browser tab and prepares the visible folder;
  `drive_confirm_folder` records explicit per-device confirmation of the shared
  folder; `drive_sync_now` requires a confirmed folder and matching account;
  `drive_check_folder` checks/repairs layout metadata; `drive_disconnect`
  revokes tokens and clears credentials/binding. Legacy hidden
  `appDataFolder/lekhok-profile.lekbackup` is read once (existing grant) into
  `legacy-pending.lekbackup` and merged on the first unlocked sync. Auto-sync
  stays off by default; when enabled + connected + confirmed + unlocked, the
  60-second loop runs the same merge/upload flow off the typing path.
- **Sync and Backup UI:** Settings now has separate **Sync** and **Backup**
  pages matching the requested screenshots. Sync shows the Google Drive row
  with inline logo + **Sync** button, **Google API Disclosure** link, shared
  folder explanation, folder confirmation panel (account, folder path, consent
  checkbox, Confirm folder & Sync/Check folder), metadata-only status, and
  collapsible advanced options preserving all previous IDs (passphrase,
  auto-sync, OAuth client ID/secret, connect/disconnect, legacy upload/merge).
  Backup shows Manual backup -> Data backup -> **Backup**, Restore -> Data
  restore -> **Restore**, storage-space warning, and passphrase controls; it
  uses local `.lekbackup` files and adds portable AI config/dictionary metadata
  plus legacy Phase 2 import compatibility.
- **Tests/gate:** desktop Rust **150 passed / 5 ignored** (+10 in
  `drive_sync.rs`: clock/tombstone LWW, deterministic/commutative/idempotent
  merge, order-independent three-device merge, dictionary additive metadata,
  encrypted snapshot round-trip, state persistence, profile merge); npm build
  + **68 tests** (+6 static tests in `phase4-shared-drive-sync.test.mjs`);
  core **189 passed / 2 ignored**, mobile **157 passed**; `predict_bench` 640
  calls p50 0.1459 ms / p95 0.2101 ms / mean 0.1322 ms; bench `--check` PASS
  (175 samples, p50 0.002 / p95 0.005 / p99 0.013 ms; typos/grammar 100%, LID
  99.1%); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23
  passed** + release DLL; caret **23 passed / 2 ignored**; Android **29 JVM
  tests** + debug APK **BUILD SUCCESSFUL** + privacy/core-sync PASS; contrast
  audit **174 pairs, 0 below threshold, 12 manual review PASS**; fmt PASS.
- **Still open:** live Google sign-in/consent with a real Cloud OAuth desktop
  client ID, visible `app.lekhok.desktop` folder inspection, two-device merge
  and ETag conflict exercise, wrong-passphrase failure, Sync/Backup UI check,
  installed artifact check; no workflow is **Verified**.

## 2026-12-18 - v0.1.23-preview release prep

- **Release prep:** PR #89 merged (`0112b07`, Phase 3 opt-in metadata-only GitHub
  issue reporting). Version bumped to `0.1.23-preview` (`version_code=123`)
  across core/desktop/core-ffi/bench/windows-ime manifests and lockfiles,
  `desktop/package.json`, `desktop/src-tauri/tauri.conf.json` and
  `android/app/build.gradle.kts`; `node scripts/verify-version.mjs
  v0.1.23-preview` PASS. Android native core rebuilt for all three ABIs with
  `-SkipBindings`, `android/core-artifacts.json` synced (core 0.1.23-preview)
  and `check-android-core-sync.mjs` PASS. Release notes added at
  `docs/release-notes/0.1.23-preview.md`; preview only (no signing secrets, no
  Verified workflows); tag/publish recorded after the release run.
- **Post-bump reruns:** core **189 passed / 2 ignored**; desktop **140 passed /
  5 ignored**; npm build + **62 tests**; Android **29 JVM tests** + debug APK
  **BUILD SUCCESSFUL**; version verifier and Android core sync PASS.
- **Preview release published (v0.1.23-preview, 2026-12-18T09:30:31Z):** PR #90
  merged as `c173ea3`; tag `v0.1.23-preview` pushed; release run **50265608928**
  succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.23-preview as a
  pre-release. Every downloaded asset matched `SHA256SUMS.txt`: installer
  `914f8cb1…` 11,619,944 bytes; portable ZIP `1ba25e5b…` 5,815,385 bytes
  (contains `lekhok-desktop.exe` 16,928,768 bytes); APK `8f2e0444…` 20,099,675
  bytes; standalone EXE `4799cae4…` 16,928,768 bytes. Standalone EXE
  `--build-info` reports `version=0.1.23-preview` / `ghost_model=gpt-6-luna`;
  Authenticode `NotSigned`; signing notes `Unsigned preview` /
  `Debug key (preview only)`. Live issue-report UI, installed public-artifact
  and clean-profile checks remain pending; no workflow is Verified.

## 2026-12-18 - Phase 3 opt-in metadata-only GitHub issue reporting

- **Report builder/scrubber:** new `desktop/src-tauri/src/issue_report.rs`
  defines `PUBLIC_ISSUE_URL` (fixed
  `https://github.com/rjruet/compilot/issues/new`), schema-less metadata-only
  `ReportContext`/`IssueReportPreview` (app version, OS/architecture, build
  profile, six boolean feature flags, generated time and up to five newest
  deduplicated error metadata entries), `build_report()` and `report_url()`.
  Issue codes/actions/messages are scrubbed before preview (control chars
  removed; URLs, emails, Windows/POSIX paths, long tokens/keys and 13+ digit
  runs replaced with `[redacted-*]` markers; app ids restricted to safe chars;
  message <=160 bytes, title <=120 bytes, body <=4200 bytes, URL <=7500 bytes).
  A SHA-256 fingerprint covers the exact title+body; `format_utc()` has no
  external dependency. The module has no HTTP client and never logs or posts.
- **Tauri commands:** `issue_report_preview` builds the report locally from
  `DesktopState` flags plus in-memory `ISSUES` and `read_persisted_issues()`
  (deduplicated). `issue_report_open(fingerprint, confirmed)` rejects
  unconfirmed clicks or a changed fingerprint, then opens the prefilled issue
  URL in the default browser through `backup::open_external_url`, which now
  accepts HTTPS links only. Nothing is stored, scheduled or sent; there is no
  telemetry and no network call on startup/timer/typing path.
- **Settings -> Issues UI:** added explicit **Preview metadata report** button,
  full preview `<pre>` (destination, title, body), consent checkbox
  ("I reviewed this metadata-only report and want to open a public GitHub
  issue"), disabled-until-confirmed **Open GitHub issue…** button and
  metadata-only status text. The consent resets on every new preview and after
  opening; preview changes/clears invalidate the fingerprint; the UI states
  Lekhok never posts and the writer must press **Submit new issue** on GitHub.
- **Tests/gate:** issue_report unit tests **6 passed** (scrubbing, bounds,
  environment/flags, fingerprint stability/change, URL encoding/length,
  UTC formatting); desktop Rust **140 passed / 5 ignored** (+6); npm build +
  **62 tests** (+3 static tests in `phase3-issue-report.test.mjs`); core **189
  passed / 2 ignored**, mobile **157 passed** (`--no-default-features`);
  `predict_bench` 640 calls p50 0.1457 ms / p95 0.2248 ms / mean 0.1351 ms;
  bench `--check` PASS (175 samples, p50 0.002 / p95 0.004 / p99 0.013 ms;
  typos/grammar 100%, LID 99.1%); FFI **12 passed / 1 ignored + 2
  conformance**; Windows IME **23 passed** + release DLL; caret **23 passed /
  2 ignored**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL** +
  privacy/core-sync PASS; contrast **174 pairs, 0 below threshold, 12 manual
  review PASS**; fmt PASS.
- **Still open:** live UI check of preview -> consent -> open prefilled GitHub
  composer (and cancelling without submitting), installed public-artifact check,
  Android reporting parity; no workflow is **Verified**.

## 2026-12-18 - v0.1.22-preview release prep

- **Release prep:** PR #86 merged (`8524223`, Phase 2 DPAPI profile
  protection and encrypted Google Drive backup). Version bumped to
  `0.1.22-preview` (`version_code=122`) across core/desktop/core-ffi/bench/
  windows-ime manifests and lockfiles, `desktop/package.json`,
  `desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
  `node scripts/verify-version.mjs v0.1.22-preview` PASS. Android native core
  rebuilt for all three ABIs with `-SkipBindings`, `android/core-artifacts.json`
  synced (core 0.1.22-preview) and `check-android-core-sync.mjs` PASS. Release
  notes added at `docs/release-notes/0.1.22-preview.md`; preview only (no
  signing secrets, no Verified workflows); tag/publish recorded after the
  release run.
- **Post-bump reruns:** core **189 passed / 2 ignored**; desktop **134 passed
  / 5 ignored**; npm build + **59 tests**; Android **29 JVM tests** + debug APK
  **BUILD SUCCESSFUL**; version verifier and Android core sync PASS.
- **Preview release published (v0.1.22-preview, 2026-12-18T08:51:23Z):** PR #87
  merged as `0a935e1`; tag `v0.1.22-preview` pushed; release run **50259433103**
  succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.22-preview as a
  pre-release. Every downloaded asset matched `SHA256SUMS.txt`: installer
  `1ac4f59f…` 11,589,325 bytes; portable ZIP `7f21ebb9…` 5,773,032 bytes
  (contains `lekhok-desktop.exe` 16,812,544 bytes); APK `163854da…` 20,099,675
  bytes; standalone EXE `86a70027…` 16,812,544 bytes. Standalone EXE
  `--build-info` reports `version=0.1.22-preview` / `ghost_model=gpt-6-luna`;
  Authenticode `NotSigned`; signing notes `Unsigned preview` /
  `Debug key (preview only)`. Live Google OAuth/Drive UI, DPAPI-migration UI,
  installed public-artifact and clean-profile checks remain pending; no
  workflow is Verified.

## 2026-12-18 - Phase 2 DPAPI profile protection and encrypted Google Drive backup

- **Core profile cipher:** `core/src/engine.rs` adds a pluggable
  `ProfileCipher` trait and `Engine::with_profile_cipher()`;
  `core/src/profile.rs` adds `to_bytes`, `load_bytes` and
  `write_atomic_bytes`. On Windows the engine writes `lekhok-profile.json`
  through the cipher, migrates an existing plaintext profile on first load/save,
  and refuses to overwrite an encrypted profile it cannot decrypt (the file is
  preserved instead of silently reset). Android keeps the same version-3 JSON
  schema without an OS cipher.
- **Desktop DPAPI protection:** `desktop/src-tauri/src/backup.rs` provides
  `DpapiProfileCipher` (`CryptProtectData`/`CryptUnprotectData`,
  `LEKHOKENC1` header) wired into `engine_with_profile()` for startup and
  `clean_learned_words`. `backup_status` reports whether the local profile is
  DPAPI-protected.
- **Encrypted backup payload:** `backup.rs` implements a schema-1
  `BackupPayload` (learned profile, device id, app version, export time and a
  whitelisted settings snapshot) sealed with Argon2id (19 MiB, t=2, p=1,
  16-byte salt, 32-byte key) + AES-256-GCM (12-byte nonce) and a
  `plain_sha256` integrity check. Passphrases require at least 8 characters,
  are never stored in settings, and can be kept only in process memory for the
  session or locked/cleared explicitly. The settings snapshot excludes AI keys,
  Drive client ids/tokens, proxy settings, auto-update, startup and GPU
  options; restore validates each field and applies only compatible
  writing/ghost/shortcut/dictionary/app settings through the normal settings
  save path.
- **Local export/import and merge:** `backup_export`/`backup_import` use the
  native file dialog for `.lekbackup` files (64 MB read cap). Restore merges
  learned words, bigrams, trigrams, phrases, corrections, recency and forgotten
  words conservatively (forgotten words win; counts take the maximum) before
  saving the profile.
- **Opt-in Google Drive backup/sync:** `drive_connect` runs Authorization Code
  + PKCE (S256) in the browser with a `127.0.0.1` loopback redirect and only
  `drive.appdata` scope; the refresh token and optional client secret live in
  Windows Credential Manager and access tokens stay in memory. Upload/download
  target hidden `appDataFolder/lekhok-profile.lekbackup` through the existing
  proxy-aware HTTP agent with bounded response sizes; disconnect revokes the
  token and clears stored credentials and sync metadata. `drive_backup`,
  `drive_restore`, `backup_lock` and `backup_status` expose explicit actions,
  and the separately opt-in `driveAutoSync` setting runs a 60-second background
  check that uploads only when connected, unlocked (session passphrase), and a
  canonical content hash differs from the last upload. Restore stays explicit.
  No network call is added to the typing path.
- **Settings -> Backup & Sync:** new sidebar panel with DPAPI protection
  status, passphrase field, keep-in-memory-until-quit toggle and Lock button,
  encrypted export/import, Google OAuth client id/optional client secret,
  Connect/Disconnect, auto-sync toggle, Back up now and Restore from Drive
  actions with metadata-only status text. The panel explains that the encrypted
  payload contains learned words/phrases/corrections and compatible settings,
  never AI keys, OAuth tokens, proxy passwords or current field text.
- **Tests/gate:** core **189 passed / 2 ignored** (+2 profile-cipher tests) and
  **157 passed** (`--no-default-features`); desktop Rust **134 passed / 5
  ignored** (+13 backup/DPAPI/crypto/merge/settings tests); npm build + **59
  tests** (+6 static tests in `phase2-backup.test.mjs`); contrast audit **174
  pairs, 0 below threshold, 12 manual review (PASS)**; `predict_bench` 640 calls
  p50 0.1478 ms / p95 0.2266 ms / mean 0.1383 ms; bench `--check` **PASS**
  (175 samples, p50 0.002 / p95 0.004 / p99 0.012 ms; typos/grammar 100%, LID
  99.1%); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23
  passed** + release DLL; caret icon **23 passed / 2 ignored**; Android **29
  JVM tests** + debug APK **BUILD SUCCESSFUL** + privacy PASS; Android native
  core rebuilt for 3 ABIs and `android/core-artifacts.json` synced (core
  0.1.21-preview), `check-android-core-sync.mjs` PASS; fmt PASS.
- **Still open:** live Google OAuth/Drive backup/restore UI check, real-profile
  DPAPI migration UI check, installed public-artifact/clean-profile check,
  Android at-rest profile encryption/key rotation, and Phase 3 central opt-in
  metadata-only GitHub issue reporting; no workflow is **Verified**.

## 2026-12-18 - v0.1.21-preview release prep

- **Release prep:** PR #83 merged (`2d70e08`, Phase 1 stability, external
  meanings, typo pipeline, autostart, themes and swatches). Version bumped to
  `0.1.21-preview` (`version_code=121`) across core/desktop/core-ffi/bench/
  windows-ime manifests and lockfiles, `desktop/package.json`,
  `desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
  `node scripts/verify-version.mjs v0.1.21-preview` PASS. Android native core
  rebuilt for all three ABIs with `-SkipBindings`, `android/core-artifacts.json`
  synced (core 0.1.21-preview) and `check-android-core-sync.mjs` PASS. Release
  notes added at `docs/release-notes/0.1.21-preview.md`; preview only (no
  signing secrets, no Verified workflows); tag/publish recorded after the
  release run.
- **Preview release published (v0.1.21-preview, 2026-12-18T07:36:40Z):** PR #84
  merged as `8048190`; tag `v0.1.21-preview` pushed; release run **50248726837**
  succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.21-preview as a
  pre-release. Every downloaded asset matched `SHA256SUMS.txt`: installer
  `b233187e…` 11,498,534 bytes; portable ZIP `5180b094…` 5,529,215 bytes
  (contains `lekhok-desktop.exe` 16,118,272 bytes); APK `0bc35540…` 20,099,675
  bytes; standalone EXE `1cf42dbb…` 16,118,272 bytes. Standalone EXE
  `--build-info` reports `version=0.1.21-preview` / `ghost_model=gpt-6-luna`;
  Authenticode `NotSigned`; signing notes `Unsigned preview` /
  `Debug key (preview only)`. Live named-app UI, installed public-artifact and
  clean-profile checks remain pending; no workflow is Verified.

## 2026-12-18 - Phase 1 stability, external meanings, typo pipeline, autostart, themes and swatches

- **Surface/icon/ghost stability:** `assist.rs` now resolves the foreground
  root when UIA briefly reports no focused element/own overlay, keeps a 900 ms
  surface grace and 700 ms ghost transient-miss grace for the same
  non-sensitive foreground app, uses a 2 px placement deadband, and no longer
  cancels/hides a stable ghost on a single transient UIA miss. Priority/secret
  gates still hide immediately; metadata-only diagnostics now expose
  `floatingAiEnabled`, `iconVisible`, `iconHiddenReason`, `iconTransitions` and
  `uiaAvailable`. The icon loop records `icon-off`, `own-window`,
  `no-eligible-surface`, `app-disabled`, `sensitive-field`,
  `monitor-unavailable` and `placement-failed` reasons.
- **External meaning lookup + Bengali presentation:** the global meaning
  shortcut now reads the focused selection/trailing word in other apps through
  `read_meaning_surface()` under the existing app/privacy/secret gates and
  displays a new non-activating `meaning-popup` Webview2 window (created at
  startup, positioned near the selection, hidden on focus change/Esc/Close).
  `compute_definition()` is shared by editor and external lookup; entries render
  **বাংলা অর্থ** before **English gloss**. Entries with no Bengali-script lines
  expose **Ask AI for Bengali explanation** (`dictionary_ai_explain`) under the
  same meanings/incognito/privacy/AI-config gates. The editor popup gained the
  same sections/action.
- **Typo pipeline:** new shared `collect_inline_corrections_with()` /
  `collect_inline_corrections()` is used by the editor command and external
  `assist::force_check()`, so dictionary typo suggestions now work in both
  paths when enabled; external automatic ghost offers also include
  `dictionary_typo_offer`. Explicit dictionary pack install/download now turns
  **both** entries on with a visible notice (fresh installs still default off).
- **Autostart/tray:** Windows startup is managed directly in HKCU Run with a
  properly quoted executable path + `--minimized`, read-back verification,
  Startup Apps (`StartupApproved\Run`) detection/re-enable, legacy plugin value
  cleanup, startup repair diagnostics and `desktop_startup_status` /
  `desktop_repair_startup`. Settings → Startup & window shows live status and a
  **Repair startup** button. Tray right-click menu keeps existing actions and
  adds Settings, Show details and Pause/Resume suggestions.
- **Themes and ghost swatches:** added Midnight, Emerald and Sunrise themes
  across main styles, caret menu and meaning popup; extended Rust theme
  validation and `scripts/contrast-audit.mjs`. Kept existing themes/tokens
  unchanged. Ghost color uses an accessible combobox/listbox with solid color
  circles + names for Auto + seven palettes while preserving the existing
  `<select id="assistGhostColor">` values and keyboard navigation.
- **Diagnostics persistence foundation:** metadata-only issues are appended to
  a bounded `lekhok-diagnostics.jsonl` ring (200 entries) in app data, exposed
  by `desktop_persisted_issues` and loaded by the Issues panel; no field text,
  titles, URLs, paths, keys or tokens are stored.
- **Tests/gate:** desktop Rust **121 passed / 5 ignored** (+1 startup quoting
  test), npm build + **53 tests** (+8 static tests in
  `phase1-stability-ux.test.mjs`); contrast audit **174 pairs, 0 below
  threshold, 12 manual review (PASS)**; core **187 passed / 2 ignored**,
  mobile **155 passed** (`--no-default-features`), `predict_bench` 640 calls
  p50 0.1480 ms / p95 0.2858 ms / mean 0.1411 ms; bench `--check` PASS; FFI
  **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** +
  release DLL; caret icon **23 passed / 2 ignored** (1 manual ignored);
  Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL**, privacy and core
  sync PASS; Android core unchanged/synced. Not run: live named-app UI checks
  (WhatsApp/Chrome/Notepad selection/meaning overlay, icon/ghost flicker,
  autostart sign-in/tray, new themes/swatch visual check, installed artifact
  check); no workflow is **Verified**.

## 2026-12-17 - v0.1.20-preview release prep

- **Release prep:** PR #80 merged (`75e0e82`, feat(desktop): fix meaning
  shortcut, add Learned Data menu and developer card). Version bumped to
  `0.1.20-preview` (`version_code=120`) across `core/Cargo.toml`,
  core/desktop/core-ffi/bench/windows-ime lockfiles, `desktop/package.json`,
  `desktop/src-tauri/Cargo.toml`, `desktop/src-tauri/tauri.conf.json` and
  `android/app/build.gradle.kts`; `scripts/verify-version.mjs v0.1.20-preview`
  reported version 0.1.20-preview / version_code 120. Android native core
  rebuilt for all three ABIs with `-SkipBindings`, `android/core-artifacts.json`
  synced (core 0.1.20-preview, 3 ABIs) and `check-android-core-sync.mjs` PASS.
  Release notes added at `docs/release-notes/0.1.20-preview.md`; preview only
  (no signing secrets; no Verified workflows); tag/publish recorded after the
  release run.
- **Preview release published (v0.1.20-preview, 2026-12-16T19:08:04Z):** PR #81
  merged as `007a2cf`; tag `v0.1.20-preview` pushed; release run
  **49879477375** succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.20-preview as a
  pre-release. Every downloaded asset matched `SHA256SUMS.txt`: installer
  `af34bba8…` 11,456,263 bytes; portable ZIP `18763fd9…` 5,457,130 bytes
  (contains `lekhok-desktop.exe` 15,859,200 bytes); APK `eb3a8ae7…` 20,099,675
  bytes; standalone EXE `c71499c5…` 15,859,200 bytes. Standalone EXE
  `--build-info` reports `version=0.1.20-preview` / `ghost_model=gpt-6-luna`;
  Authenticode `NotSigned`; signing notes `Unsigned preview` /
  `Debug key (preview only)`. Installed public-artifact UI and clean-profile
  checks remain pending; no workflow is Verified.

## 2026-12-17 - Meaning shortcut fixes, Learned Data menu and Developer card

- **Meaning shortcut reliability:** `DesktopSettings.meaning_shortcut` persists
  (default ``Ctrl+Shift+` ``; empty saved values migrate to the default) and the
  new `MEANING_SHORTCUT` registration slot registers it at startup and on Save
  with collision checks against language/layout/suggest-now and fixed global
  shortcuts. Registration failures are no longer ignored: startup records a
  `shortcut.meaning` warning (and restores the default when possible), Save
  keeps the active shortcut and returns a Settings warning naming the meaning
  field, and `desktop_shortcut_state` reports `meaning=...`.
- **Shortcut in Settings -> Keyboard shortcuts:** the left-sidebar Keyboard
  shortcuts panel now has a **Meaning lookup shortcut** row with recording,
  Reset, hint text and default ``Ctrl+Shift+` `` (the existing shortcut-row UI
  pattern); the `Backquote` accelerator label normalizes back to `` ` `` so
  Save/reopen shows the same chord. Settings reloads saved desktop settings when
  opened, so the Offline dictionary toggles reflect backend state.
- **Meaning popup behavior:** editor selection/caret lookup remains local
  dictionary first, AI only on a local miss when meanings are on, AI is
  configured and the field is not incognito/sensitive/secret/URL/email;
  findings are memory-only. A 250 ms shortcut-event debounce and 120 ms
  popup-open input guard keep the shortcut's own key/input echo from closing a
  freshly opened popup, while real typing/Esc/Close still hide it. Pack install
  or catalog download now turns **Offline dictionary meanings** on explicitly;
  **Dictionary typo suggestions** remains off by default. Outside the Lekhok
  window the shortcut records a clear info notice instead of selecting text;
  the external-app selection popup remains unimplemented and documented.
- **Learned Data backend:** `Engine::learned_data` returns bounded, searchable
  words/phrases/corrections plus summary counts, profile path and profile byte
  size. New `Engine`/`Predictor` methods update/rename/remove words, phrases and
  corrections (single-token/word-count/control-char validation, sensitive-text
  rejection, duplicate/count-zero errors, prefix-index rebuild, n-gram/phrase
  cleanup, forgotten-word guard) and clear words/phrases/corrections/all. Every
  mutation updates the in-memory predictor, saves `lekhok-profile.json`
  atomically and refreshes assist; commands are `learned_data_snapshot`,
  `learned_word_update`, `learned_word_remove`, `learned_phrase_update`,
  `learned_phrase_remove`, `learned_correction_update`,
  `learned_correction_remove` and `learned_data_clear`. Settings, apps,
  dictionary packs and the AI credential stay untouched.
- **Learned Data UI:** new 17th Settings sidebar item/panel **Learned Data**
  (`data-settings-target="learned-data"`) with summary, profile path/size,
  search, Words/Phrases/Corrections tabs, inline Edit/Save/Cancel, Remove,
  Forget (never relearn), row checkboxes, Select all shown, Remove selected
  with confirmation, category Clear buttons and Clear all; the main editor
  learned card refreshes after changes. Search index and deep links include the
  panel. The plaintext JSON profile remains a known encryption gap.
- **About -> Developer card:** inside the existing About panel,
  `aboutDeveloperCard` shows Md. Rabiul Alam, Software Engineer at Islami Bank
  Bangladesh PLC, Bangladesh, creator of Lekhok and BirdsEye, with visible
  fixed HTTPS links for website/GitHub/LinkedIn. `open_developer_link` maps only
  the three known targets (unknown rejected) and opens the system browser only
  on click; no network runs on typing. Search indexes the card text.
- **Tests/gate:** desktop Rust **120 passed / 5 ignored** (+3 shortcut/
  migration/developer tests); npm build + **45 tests** PASS (+3 static UI/
  wiring tests); core **187 passed / 2 ignored** (`--all-targets`, +5 learned
  data/validation/save-reload/bucket tests) and **155 passed** (`--no-default-
  features`); `predict_bench` 640 calls, p50 0.3291 ms / p95 1.0000 ms / mean
  0.4160 ms (210 non-empty); bench `--check` PASS (175 samples, p50 0.002 ms /
  p95 0.005 ms / p99 0.012 ms; typos/grammar 100%, LID 99.1%, 20 domains),
  langpacks LID gate PASS 100% and ablation PASS 0.0 delta; FFI **12 passed /
  1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL built;
  caret icon **23 passed / 2 ignored**; Android **29 JVM tests** passed, debug
  APK **BUILD SUCCESSFUL**, privacy guard PASS, 3-ABI native core rebuilt and
  sync PASS. Not run: live named-app UI check for the meaning shortcut/panels
  and installed public artifact check; no workflow is **Verified**.

## 2026-12-16 - v0.1.19-preview release prep

- **Release prep:** PR #77 merged (`c9702cc`); version bumped to
  `0.1.19-preview` (`version_code=119`) across core/desktop/Android manifests,
  lockfiles, `desktop/src-tauri/tauri.conf.json` and
  `android/app/build.gradle.kts`; Android native core rebuilt for all three
  ABIs and `android/core-artifacts.json` synced (sync PASS); release notes
  added at `docs/release-notes/0.1.19-preview.md`. Preview release only (no
  signing secrets; no Verified workflows); tag/publish recorded after the
  release run.
- **Preview release published (v0.1.19-preview, 2026-12-16):** PR #78 merged
  as `482e423`; tag `v0.1.19-preview` pushed; release run **49862637589**
  succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.19-preview as a
  pre-release (2026-12-16T17:52:45Z). Every downloaded asset matched
  `SHA256SUMS.txt`: installer `b5b02ea1…` 11,425,191 bytes; portable ZIP
  `ae3792fb…` 5,430,532 bytes (contains `lekhok-desktop.exe`); APK
  `b9e05c28…` 20,099,671 bytes; standalone EXE `5ed8266d…` 15,742,464 bytes.
  Standalone EXE `--build-info` reports `version=0.1.19-preview` /
  `ghost_model=gpt-6-luna`; Authenticode `NotSigned`; signing notes
  `Unsigned preview` / `Debug key (preview only)`. Installed public-artifact UI
  and clean-profile checks remain pending; no workflow is Verified.

## 2026-12-16 - Offline Dictionary online pack catalog and verified download

- **Online pack list in Settings → Offline Dictionary:** new **Available packs
  to download** section renders the catalog returned by the new
  `dictionary_catalog` command. It lists `lekhok-open-bn-en` version
  `2026.12.16` (English ↔ Bengali, 79,993 entries, 398,000 valid forms,
  20,664,261 bytes, data license, attribution, sources and pinned SHA-256)
  with **Download & install** / **Download update**, an **Installed** badge
  when the installed id/version matches, a **Release page** button, a
  progress bar/text area (`lekhok-dictionary-download` events) and a
  `role="status"` catalog status line. **Refresh** reloads both installed
  status and the list. **Install from file…** remains for manual packs. Both
  offline toggles remain off by default; catalog fetch/download are explicit UI
  actions and are not called from the editor input/typing path.
- **Verified download and install backend:** new `dictionary_download_install`
  runs on `spawn_blocking`; `DictionaryState` has a single-flight
  `AtomicBool` guard; fixed pinned HTTPS URL from `CATALOG` (unknown ids
  rejected); `lekhok_core::ai::http_agent()` respects the configured proxy;
  180 s timeout; Content-Length/streamed byte cap 64 MB; progress emits about
  every 200 ms; exact byte count and SHA-256 must match before install; unique
  temp file is removed on every exit; manifest id/version must match the
  catalog entry before the existing atomic install replaces the pack.
  `dictionary_open_release` opens only the static catalog release URL. No
  user text is sent and temp files never survive an error.
- **Tests/gate:** desktop Rust **117 passed / 5 ignored** (+2 catalog tests);
  npm build + **42 tests** PASS (+1 catalog UI/wiring test); core **184 passed
  / 2 ignored** (all-targets) and **152 passed** (`--no-default-features`);
  bench `--check` PASS (175 samples; p50 0.003 ms / p95 0.005 ms / p99
  0.020 ms; typos/grammar 100%; LID 99.1%); FFI **12 passed / 1 ignored + 2
  conformance**; Windows IME **23 passed** + release DLL built; caret icon
  **23 passed / 2 ignored**; Android **29 JVM tests** passed and debug APK
  **BUILD SUCCESSFUL**; Android privacy/core-sync PASS; formatting PASS.
  Not run: live named-app click/download/install UI check and installed public
  artifact check; no workflow is Verified.

## 2026-12-16 - v0.1.18-preview release prep

- **Release prep:** PR #74 merged (`3962479`); version bumped to
  `0.1.18-preview` (`version_code=118`) across core/desktop/Android manifests,
  lockfiles, `desktop/src-tauri/tauri.conf.json` and
  `android/app/build.gradle.kts`; Android native core rebuilt for all three
  ABIs and `android/core-artifacts.json` synced (sync PASS); release notes
  added at `docs/release-notes/0.1.18-preview.md`. Preview release only (no
  signing secrets; no Verified workflows); tag/publish recorded after the
  release run.
- **Preview release published (v0.1.18-preview, 2026-12-16):** PR #75 merged
  as `84472c1`; tag `v0.1.18-preview` pushed; release run **49855027120**
  succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.18-preview as a
  pre-release (2026-12-16T17:11:56Z). Every downloaded asset matched
  `SHA256SUMS.txt`: installer `39468daa…` 11,416,124 bytes; portable ZIP
  `ec4ba30e…` 5,419,389 bytes (contains `lekhok-desktop.exe`); APK
  `a4dca9e6…` 20,099,671 bytes; standalone EXE `44bb11ed…` 15,732,224 bytes.
  Standalone EXE `--build-info` reports `version=0.1.18-preview` /
  `ghost_model=gpt-6-luna`; Authenticode `NotSigned`; signing notes
  `Unsigned preview` / `Debug key (preview only)`. Installed public-artifact UI
  and clean-profile checks remain pending; no workflow is Verified.

## 2026-12-16 - Open offline EN↔BN dictionary pack built, verified and published

- **Real open-license pack:** `scripts/build-open-dictionary-pack.mjs` now
  builds the deterministic combined pack `lekhok-open-bn-en` version
  `2026.12.16` from pinned, SHA-256-checked open sources: English Wiktionary's
  Bengali and English extracts via kaikki.org (CC BY-SA 4.0 / GFDL),
  `bn-en-dictionary` 1.0.2 (CC BY-SA 3.0), CC0 Wikidata interwiki pairs via
  `open-dict-data/wikidict-en`, AOSP LatinIME English word list (Apache-2.0),
  and `wmkeyboard-data`'s Bengali word list (public domain), Leipzig frequency
  counts (CC BY 4.0) and Romanized Bangla guards (CC BY 4.0). The builder
  downloads/caches sources, verifies each pinned hash, fails closed, normalizes
  entries/valid words/frequency, then calls the existing
  `scripts/build-dictionary-pack.mjs`.
- **Pack manifest/contents:** id `lekhok-open-bn-en`, version `2026.12.16`,
  license `CC-BY-SA-4.0 AND CC-BY-SA-3.0 AND CC-BY-4.0 AND CC0-1.0 AND
  Apache-2.0`, source and attribution fields present; **79,993 entries**
  (40,748 Bengali→English / 39,245 English→Bengali), **398,000 valid forms**
  (plus entry headwords → 446,013 core valid words), **40,000 frequency rows**
  (20,000 per language), deterministic SHA-256
  `e58f204c7510c8bc7019420fb998e32f898a814ad642f8f9b525765b32424cfe`,
  **20,664,261 bytes** (under the 64 MB limit). No BN→BN definitions yet.
- **Builder license validation:** `scripts/build-dictionary-pack.mjs` now
  accepts documented compound open licenses (`AND`/`OR` components from the
  allowlist, including `Apache-2.0`) and preserves longer license/source/
  attribution metadata; unknown licenses fail closed. Browser/Node tests in
  `desktop/test/dictionary-pack-build.test.mjs` cover compound acceptance,
  rejection, source pins and normalization helpers.
- **Core lexicon performance/safety fixes required by the real pack:**
  `DictionaryLexicon::from_data` no longer does a quadratic `Vec::contains`
  scan when building length buckets (actual pack load dropped from **74,480 ms**
  to **517 ms** for 446k valid words). Dictionary typo candidates now keep the
  first character, only target frequency-ranked words, and leave unranked
  valid words (Romanized Bangla guards) non-targets so Banglish is not
  rewritten; two new core tests cover first-character and unranked-word guards.
  Actual-pack verification against `core`: lookup `dictionary`/`অভিধান`/`বাংলা`/
  `বাংলাদেশ`/`receive` 0.002–0.006 ms; `I recieve it` → `receive` 0.493 ms;
  `I definately agree` → `definitely` 0.712 ms; Banglish strings incl.
  `amar tumi kemon acho` returned no fixes.
- **Published data release:** pre-release
  https://github.com/rjruet/compilot-release/releases/tag/dictionary-2026.12.16
  (published 2026-12-16T16:50:47Z) carries
  `lekhok-open-bn-en-2026.12.16.lekhokdict` and `SHA256SUMS.txt` (tag does not
  start with `v`, so the app updater ignores it; not an app version release).
  Downloaded public asset verified: 20,664,261 bytes and SHA-256 matches
  `SHA256SUMS.txt`. No app artifact, version or tag was changed. Release notes:
  `docs/release-notes/dictionary-2026.12.16.md`.
- **Local gate run:** core **184 passed / 2 ignored** (`--all-targets`) and
  **152 passed** (`--no-default-features`); core `predict_bench` p50 0.1533 ms /
  p95 0.3531 ms / mean 0.1678 ms (640 calls, 210 non-empty); bench `--check`
  **PASS** (175 samples; p50 0.005 ms / p95 0.015 ms / p99 0.039 ms; typos and
  grammar 100%; LID 99.1%); desktop **115 passed / 5 ignored**; npm build +
  **41 tests** PASS; caret icon **23 passed / 2 ignored**; FFI **12 passed / 1
  ignored + 2 conformance**; Windows IME **23 passed** + release DLL built
  (692,736 bytes); formatting PASS; Android privacy guard PASS; Android core
  rebuilt for all 3 ABIs and `android/core-artifacts.json` synced (sync PASS);
  Android **29 JVM tests passed** (rerun) and debug APK **BUILD SUCCESSFUL**.
  Not run: installed public-artifact UI check, live named-app dictionary/settings
  verification, Android instrumented device run, and the ≥500 EN/BN typo/
  false-correction benchmark. No workflow is Verified.

## 2026-12-16 - Typing responsiveness, correction priority and offline dictionary meaning shortcut

- **Typing responsiveness (editor):** `input` now hides stale ghost/chips
  synchronously with minimal DOM work, clears mounted chips only when needed,
  and schedules no prediction, layout measurement, or inline scan on the key
  event itself. The blanket `keyup → immediate refresh` loop was removed;
  keyup refreshes only for caret-navigation keys when text did not change.
  Prediction is coalesced (one in-flight request, queued latest state,
  sequence + text/caret/focus stale guards) with a 70 ms typing quiet floor
  (`TYPING_QUIET_MS`). Local inline checks wait 300 ms idle
  (`INLINE_LOCAL_IDLE_MS`); automatic AI inline checks wait 1800 ms idle
  (`INLINE_AI_IDLE_MS`), only when local corrections are empty, editor is
  focused/visible and not composing. Composition/input/blur cancel pending
  timers. Scroll redraws are rAF-throttled; ghost rendering is cached by
  value/suffix/scroll key; AI auto calls are skipped while local fixes exist.
- **Background loop overhead:** the Write-anywhere assist loop skips the UIA
  `GetFocusedElement` path while Lekhok's own window is foreground (cheap PID
  check) and sleeps 90 ms there, sleeps 250 ms while assist is disabled, and
  the caret-icon loop skips its UIA read in the own process with extra sleep
  (80 ms) and sleeps longer when disabled (190 ms extra). Features and UIA
  fallback latency policy remain unchanged.
- **Correction priority:** inline chips still render above their spans in
  document order, but acceptance priority is now `learned`/`typo`/
  `dictionary` (typo rank) → `grammar`/punctuation → `ai` → ghost suggestion.
  `Tab` picks the highest-priority pending correction first; after accepting a
  chip, remaining chip offsets shift in place so repeated `Tab` accepts
  corrections one-by-one immediately. A ghost suggestion never outranks a
  pending correction chip.
- **Open dictionary core:** new `core/src/lexicon.rs` defines the
  open-license `.lekhokdict` payload schema (`DictionaryPackData`,
  `DictionaryEntry`), validates id/version/license/attribution, builds an
  in-memory headword/wordform/frequency index, script-aware auto-direction
  lookup (Latin → EN→BN; Bengali → BN→EN/BN→BN; multi-word selections),
  and deterministic dictionary typo candidates using OSA Damerau–Levenshtein,
  QWERTY adjacency bonus, frequency tie-break, and strict tie rejection.
  Proper-noun/capitalized tokens, digits, contractions, URLs/emails, mixed
  scripts, valid words and short tokens are skipped. Tests cover manifest
  validation, lookup, unknown-token-only fixes, valid-word preservation and
  tie rejection.
- **Pack builder and desktop loader:** new
  `scripts/build-dictionary-pack.mjs` builds deterministic `.lekhokdict` packs
  from normalized JSONL entries, valid-word and frequency files with required
  license/source/attribution metadata and an open-license allowlist; tested
  with a synthetic pack. New `desktop/src-tauri/src/dictionary.rs` verifies
  manifest fields, enforces a 64 MB cap, computes SHA-256 status, installs
  atomically into app data, and supports status/reverify/remove/lookup/typo
  fixes. New commands: `dictionary_status`, `dictionary_pick`,
  `dictionary_install`, `dictionary_reverify`, `dictionary_remove`,
  `dictionary_lookup`. `inline_corrections` merges opt-in dictionary typo
  spans (`dictionary_typos`, off by default) with source `"dictionary"` after
  existing local fixes and only after the privacy gate passes.
- **Settings:** new **Offline Dictionary** sidebar/panel (16th item; settings
  search auto-indexes it) with pack status/entry/valid-form/license/attribution/
  SHA display, Install/Reverify/Remove/Refresh buttons, and two opt-in toggles
  off by default: `Offline dictionary meanings` and `Dictionary typo
  suggestions`. `DesktopSettings` persists `dictionary_meanings` and
  `dictionary_typos` with serde defaults.
- **Meaning shortcut:** global `Ctrl+Shift+\`` (Backquote) registered in the
  desktop shell; when the main window is focused it emits
  `lekhok-meaning-shortcut`. The editor popup uses the selected word(s) or the
  word at the caret, calls `dictionary_lookup`, and shows a non-focus-stealing
  popup (`Local dictionary` with headword/POS/meanings/translations +
  license/attribution, or `AI · <model>` with a clear fallback note). Local
  hit never calls AI; local miss calls AI only when meanings are enabled, AI is
  explicitly configured, not incognito, not sensitive/secret/URL/email, and
  sends only the bounded query with no document context. AI results are
  memory-only and never learned. `Esc` closes; Copy copies definition; typing
  resumes and hides the popup. External-app lookup currently shows an
  informational issue toast (editor-selection lookup only; external UIA
  selection popup is still open).
- **Local gate run:** core **182 passed / 2 ignored** (`--features ai`; 4 new
  lexicon tests) and **150 passed** with `--no-default-features`; bench
  `--check` **PASS** (175 samples; p50 0.002 ms / p95 0.004 ms / p99 0.012 ms;
  typos/grammar 100%, LID 99.1%); desktop **115 passed / 5 ignored** (new
  dictionary pack tests); caret icon **23 passed / 2 ignored**; FFI **12 passed
  / 1 ignored + 2 conformance**; Windows IME **23 passed**; npm build + **37
  tests** PASS (new dictionary-meaning and typing-responsiveness tests);
  formatting PASS for core/desktop; Android privacy guard PASS; Android core
  rebuilt for all 3 ABIs, core sync **PASS**, debug APK **BUILD SUCCESSFUL** and
  JVM 29-test report UP-TO-DATE. Not yet done: real license-reviewed open
  dictionary data pack bundled/installed, ≥500 EN/BN typo benchmark,
  external-app meaning popup, live named-app UI checks, Android instrumented
  device run, and release. No workflow is Verified.
- **Release prep (2026-12-16):** PR #71 merged (`fafa64d`); version bumped to
  `0.1.17-preview` (`version_code=117`) across core/desktop/Android manifests
  and lockfiles; Android native libraries rebuilt for all three ABIs and
  `android/core-artifacts.json` synced; release notes added at
  `docs/release-notes/0.1.17-preview.md`. Preview release only (no signing
  secrets; no Verified workflows).
- **Preview release published (v0.1.17-preview, 2026-12-16):** release run
  **49842544865** succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.17-preview as a
  pre-release from commit `fd11355`. Every downloaded asset matched
  `SHA256SUMS.txt`: installer **11,423,939 bytes** SHA-256
  `8ba1c886babb69bacc56e55fad345fd18fe05b054ca57ae10002aaa907aa1dc0`;
  portable ZIP **5,420,447 bytes** SHA-256
  `44358e69c90b80c46291d62c928adea7d3a43214eec57c41b08ce0dedf51a6a9`; APK
  **20,099,671 bytes** SHA-256
  `cc1a06d1752fb72321bbe25d4b2f4b855e0c937aff5d1c3d158b94b7b597ab57`;
  standalone EXE **15,732,224 bytes** SHA-256
  `74c811c99085718fe6a63cca136e84a8a0fb7479da54bec15109e34be93ac36b`.
  Standalone EXE `--build-info` reports `version=0.1.17-preview` /
  `ghost_model=gpt-6-luna`, Authenticode `NotSigned`; signing notes are
  `Unsigned preview` / `Debug key (preview only)`; portable ZIP contains the
  standalone EXE. Installed public UI and clean-profile checks remain pending;
  no workflow is Verified.

## 2026-12-16 - Structured settings sidebar and global search (frontend-only)

- **Layout:** `desktop/web/index.html` settings sheet is now a two-pane dialog
  with a 248 px left sidebar (search bar + navigation) and a scrollable right
  pane showing one section at a time. Sidebar order: Appearance, Ghost
  appearance, Writing language, Keyboard shortcuts, Startup & window, Lekhok AI
  settings, Local AI Model, Cloud AI Model and BYOK, Network & Proxy, Apps
  accession permission, Update, Ghost activity & diagnostics, Issues, About,
  Help. Existing controls were only moved into their mapped panels; every
  existing element ID and event listener is preserved.
- **Global search:** filters an index built from panel titles/descriptions,
  control labels, helper text, option text and input aria/placeholder metadata.
  Results are grouped by panel with matched text highlighted; clicking a result
  opens that panel, scrolls to the control and pulses a highlight. Empty state
  reports no matches. `Ctrl+F` focuses search while Settings is open; `Esc`
  clears the search first, then closes Settings; Enter opens the first result
  and arrow keys move through results.
- **No backend changes:** `desktop/src-tauri/**` is untouched; existing save,
  cancel, update, proxy, AI, shortcut, apps and diagnostics behavior is
  unchanged. About reuses existing status/update state for version and profile
  path display. About/Help include static privacy and shortcut guidance.
- **Styling:** `desktop/web/styles.css` adds the two-pane layout, sidebar
  search/nav, active state, grouped results, highlight pulse, About/Help cards,
  responsive single-column layout at <=760 px and reduced-motion handling; all
  colors use the existing dark/light/colorful theme variables.
- **Tests:** new `desktop/test/settings-layout.test.mjs` verifies the 15 nav
  items and order, matching panels, mapped controls, unique IDs, CSS layout
  rules, search/navigation wiring and deep-link mapping; `updates.test.mjs`
  updated for the new section keys. `npm run build` PASS; `npm test` **25
  passed / 0 failed**; desktop `cargo test` **114 passed / 5 ignored**.
- **Live check:** no installed/live visual UI check was run for the rearranged
  settings dialog; no compatibility workflow is Verified.

## 2026-12-16 - v4 Windows correction/UX slice (branch `feat/windows-ai-errors-popup-inline`, commit `56e3073`, pushed; CI run 49811955023 success)

- **Inline square-bracket correction chips:** `Engine::inline_corrections`
  returns span-scoped character offsets with `source` values `learned`,
  `grammar`, `typo`; the editor renders `[ old → new ]` buttons in a mirror
  layer anchored above the affected word/span (`chipsLayer`/`chipsMirror`),
  with learned/grammar/typo/AI badges and a dashed AI border. `Tab` accepts one
  correction chip before any ghost suggestion; `Esc` dismisses chips; `Tab` on
  the ghost still accepts the whole suggestion when no chip is pending.
- **Local-first/AI grammar:** local learned correction memory → deterministic
  grammar → high-confidence typo table runs automatically after a 180 ms typing
  pause. When AI is explicitly enabled (editor `aiEnabled` + config, or Write
  anywhere `assist_ai`), AI grammar runs only after a 1300 ms idle pause (editor)
  or the longer external idle (`PROOFREAD_IDLE`), only with a non-sensitive
  field, not incognito, and only adds spans not covered by local fixes; AI chips
  are labeled `AI` and never learned. External AI fixes still use exact
  single-token mismatch alignment in the ghost overlay (overlay `[ old → new ]`
  fix chips; not the action popup). `Ctrl+Shift+G` / `Ctrl+Shift+T` trigger
  grammar / typo checks globally: in the main window they reach the editor
  chips, in another app local matching spans appear as bracket fix chips in the
  ghost overlay.
- **Ghost punctuation/space parity:** sentence suggestions and multi-word AI
  merges receive a deterministic terminal `.`, `?` (question openers) or `।`
  (Bengali last word) when missing; non-fix ghosts get one trailing space only
  when they do not already end with whitespace or punctuation. `ghost_text`
  keeps the trailing separator, so preview and accepted text are the same
  string; backend and editor JS apply the same rule (`decorate_ghost_spacing`,
  `ensure_sentence_punctuation`, `withGhostTrailingSpace`, `acceptSuggestion`).
- **Caret action popup:** removed the Proofread action and the separate
  Proofread with AI setting (auto AI grammar is covered by the AI opt-in);
  stable keys: `Ctrl+Shift+Space` toggle, explicit **Run/Enter** only, list
  toggle `Alt+Down`/`F4`, list navigation `↑/↓`, `Home/End`, `1–8`, `Esc`
  closes list then popup, `Ctrl+C` copies preview. Temporary hook waits for
  installation before show, swallows key repeat/hold while visible, and syncs
  the list-open flag (`caret_menu_list_open`). Payload/UI show the 8,000-char
  limit (`charLimit`) and read-only state; non-editable surfaces with a real
  selection use `read_selection_field` (`scope=selection`, `writable=false`),
  Run works on the selection, Apply is refused, Copy stays available.
- **Core/profile:** correction memory persisted (`corrections`) with
  backward-compatible serde defaults, recency logical clock persisted
  (`recency`) for frequency/recency ties, bounded profile pruning (20,000 words,
  50,000 bigrams, 50,000 trigrams, 2,000 phrases, 500 corrections), explicit
  `record_correction` (single-token, local/learned/grammar/typo accepts only).
  Structured AI empty-response errors (`TokenLimit`/`Refusal`/`Empty`) skip
  reasoning/thinking parts, include actionability, and retry once with a larger
  token budget when retryable; AI issue toast throttle is 900 s.
- **Learning/UIA timing:** incremental learning updates memory per chunk and
  flushes atomically on idle/app switch/disable/field loss (not per word);
  diagnostics expose `lastUiaReadUs`; the assist loop adapts its read cadence
  to the measured UIA cost. Correction memory and learned words are plaintext
  on disk; DPAPI at-rest protection is still not implemented (learning remains
  opt-in/off by default).
- **Local gate run (2026-12-16):** core **179 passed / 2 ignored** with `ai`
  feature and **147 passed** with `--no-default-features`; `predict_bench` p50
  0.1449 ms / p95 0.1834 ms (640 calls, 0 blocked, 210 non-empty); bench
  `--check` **PASS** (175 samples, p50 0.002 ms / p95 0.005 ms / p99 0.013 ms; typos
  100%/100%, grammar F0.5 1.000, LID 99.1%, Bengali typos/grammar 100%,
  next-word floor still 0% after seed removal); desktop **114 passed / 5
  ignored**; caret icon **23 passed / 2 ignored**; FFI **12 passed / 1 ignored
  + 2 conformance**; Windows IME **23 passed**; Android native core rebuilt for
  all 3 ABIs (`scripts/build-android-core.ps1 -SkipBindings`), artifact sync
  **PASS**, Android debug APK **BUILD SUCCESSFUL**, JVM tests **29** (report
  read; task UP-TO-DATE); npm build + **20 tests** PASS; `cargo fmt --check`
  PASS for core and desktop. `FullCorpusInstrumentedTest` on a device/emulator
  was **not** run; no live named-app UI checks were run; version remains
  `0.1.15-preview` at slice time; committed as `56e3073` and pushed to
  `feat/windows-ai-errors-popup-inline`; hosted CI run **49811955023** succeeded
  (core, bench, desktop, caret, FFI, IME, Android debug + core sync, mobile).
- **Release prep (2026-12-16):** feature PR **#67** merged to `main` as
  `d7892bf` after all checks passed (CI runs 49812538977 / 49814089422).
  Version bumped to `0.1.16-preview` (`verify-version` version_code 116) across
  core/desktop/Android manifests and lockfiles; Android native libraries
  rebuilt for all three ABIs and `android/core-artifacts.json` synced; release
  notes added at `docs/release-notes/0.1.16-preview.md`. Preview release only
  (no signing secrets; no Verified workflows).
- **Preview release published (v0.1.16-preview, 2026-12-16):** release run
  **49816031946** (verify, Windows, Android, publish) succeeded and published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.16-preview as a
  pre-release from commit `8fbb7e3`. Every downloaded asset matched
  `SHA256SUMS.txt`: installer **11,347,304 bytes** SHA-256
  `9c5314b8e872feab081d0fa766da5cff91b8b1a162ff55eff38f47c84758d3b7`;
  portable ZIP **5,303,256 bytes** SHA-256
  `2de34269e06c9d77f4a7b144e3608ccf121d9cf70d663fde0328666bc6814281`; APK
  **20,099,671 bytes** SHA-256
  `6c5b6a72e8d2f0581b9dcd0bb4698a1aae53ad5890ee4c986e6432dd26cf7a6c`;
  standalone EXE **15,362,048 bytes** SHA-256
  `80b26ca11a5b159c59c586c1309905be73c1a44d029dd9e36697c5bcd03f4e6d`.
  Standalone EXE `--build-info` reports `version=0.1.16-preview` /
  `ghost_model=gpt-6-luna`, Authenticode `NotSigned`; signing notes are
  `Unsigned preview` / `Debug key (preview only)`; the portable ZIP contains
  that standalone EXE. Installed public UI and clean-profile checks remain
  pending; no workflow is Verified.
- **Remaining gaps:** external-app correction chips are shown in the ghost
  overlay at the caret, not independently anchored above each word/span;
  non-editable selection-only surface is implemented but not live-tested; no
  licensed compact EN/BN lexicon is bundled (no license-reviewed data yet), so
  the hierarchy is learned → deterministic → high-confidence table → AI; DPAPI
  is pending; external shortcut `Ctrl+Shift+G/T` currently runs local
  corrections only (AI grammar for external apps runs automatically after the
  idle pause when AI is enabled).

## 2026-12-16 - v0.1.15-preview local-first streaming, proofreading diagnostics and surface fixes

- **Shared core:** learned-word prefix buckets maintain completion lookup in
  O(words sharing the first two characters), rebuilt on profile replacement and
  invalidated by raw-map access; tests cover observe/forget/replace/raw
  invalidation. High-confidence typo fixes expanded across common transpositions
  and misspellings; contraction grammar rules expanded. Rank order remains
  deterministic; Android native libraries were rebuilt from the same core
  (`scripts/build-android-core.ps1 -SkipBindings`) and `android/core-artifacts.json`
  refreshed; Kotlin bindings are unchanged.
- **Local paint and learning:** the OS-wide loop no longer skips a stable tick
  after a line change, so local offers paint on the first observed change;
  trailing-whitespace word boundaries now commit completed words to local
  learning (privacy/accepted-line guards unchanged) so chat editors that clear
  on Send can still feed the profile when learning is opted in.
- **Visible AI parallel lane:** overlay payload includes `source` and optional
  `secondary` (text/label/fix/source/state). While a local offer is primary, AI
  starts with an `AI drafting…` secondary placeholder, streams the continuation
  there without changing active offers, then shows the AI alternate with its
  source badge; duplicate/stale/cancel guards remain. When AI is primary, no
  duplicate secondary is shown.
- **Opt-in AI proofreading:** new `assistProofread` setting (default false),
  separate request after a longer pause and only when the continuation lane is
  not busy. Corrected text is aligned into exact single-token replacements;
  multi-token changes, token-count changes, no-ops, cross-script changes,
  value-only fields, sensitive text, disabled apps, incognito and stale results
  are refused. AI fixes use `OfferOrigin::AiFix`, preview exact `old → new`
  spans, never overwrite local/fix chips and are never learned.
- **Surfaces:** Notepad++ Scintilla reads before-caret and suffix text bounded
  per side and supports span-safe mid-line fixes; append ghosts remain refused
  when alphanumeric suffix text occupies the caret. Chromium contenteditable
  fallback uses a bounded 48-node raw-view walk; WhatsApp Web's "Type a message"
  classifies as Chat and stays eligible; Gmail header/search blocks unchanged.
- **Diagnostics/privacy:** metadata-only `assist_diagnostics` command plus
  Settings → Ghost activity panel (no text, titles, URLs, keys or paths);
  text-bearing trace messages now log lengths/metadata only.
- **Local gate:** core **172 passed / 2 ignored** (`predict_bench` p50 0.1438 ms
  / p95 0.1891 ms); bench **PASS** (175 samples, p50 0.004 ms / p95 0.008 ms /
  p99 0.030 ms; typos 100%/100%, grammar F0.5 1.000, LID 99.1%, Bengali typos
  100%/100%, Bengali grammar F0.5 1.000); desktop **112 passed / 5 ignored**;
  caret icon **23 passed / 2 ignored**; FFI **12 passed / 1 ignored + 2
  conformance passed**; Windows IME **23** passed + release DLL built; mobile
  core **143 passed**; Android debug **BUILD SUCCESSFUL**; Android JVM tests
  rerun **29 passed**, 0 failed (instrumented-test Kotlin compiled); npm build
  PASS and **15** tests passed; fmt, core sync and version `0.1.15-preview` /
  `115` PASS.
- **Public release:** release run **49774928768** published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.15-preview
  (verify, Windows, Android and publish jobs passed). Every downloaded asset
  matched `SHA256SUMS.txt`: installer **11,266,617 bytes** SHA-256
  `a31951d116567e1a34b19f59e9d16771f62196cc70d49c63d63b9db19c86947c`;
  portable ZIP **5,196,379 bytes** SHA-256
  `56030ef5c5bbe2c21025575a884e451dc50ae588d208a702de9b464f984ac110`;
  APK **19,804,759 bytes** SHA-256
  `f68097000aa9cf960f49bdef9259e32348b867b16006a057650d9ab415b735ef`;
  standalone EXE **15,049,216 bytes** SHA-256
  `6756e4c2b4a11931c6bb33fdf64890e84abbcf1ba8247f495d823c84906af6eb`.
  The standalone EXE `--build-info` reports `version=0.1.15-preview` /
  `ghost_model=gpt-6-luna`, Authenticode `NotSigned`; signing notes are
  `Unsigned preview` / `Debug key (preview only)`. The portable ZIP contains
  that standalone EXE. Installed public UI and clean-profile checks remain
  pending; no workflow is Verified.
- **Live status:** no installed or named-app UI checks were run. Real WhatsApp
  Web (Chrome/Edge), Notepad++ (end-of-line and mid-line), Notepad, Word, Excel,
  Gmail/Docs, Edge, WhatsApp Desktop, Slack, Teams, VS Code, installed public
  artifact and clean-profile checks remain pending; no workflow is Verified.

## 2026-12-16 - v0.1.14-preview local-first learned ghost with AI alternate

- **Local-first ghost routing:** learned word completions and phrase/next-word
  continuations from the local profile continue to paint immediately and stay
  the primary offer. Fix chips and local corrections still block the AI pass and
  are never overwritten. Write-anywhere now probes known completion on short
  lines once the current word prefix has at least two characters
  (`short_completion_probe`), while keeping AI off that short-line path.
- **AI alternate without replacement:** `merge_ai_offer`/`show_ai_offer` append
  the final AI continuation beside local alternatives (cycle with `Alt+→` by
  default) or update the existing AI alternate/primary in place. A streamed AI
  partial may repaint only when AI already owns the visible slot
  (`should_paint_ai_partial`); it never replaces a local continuation or fix
  chip. Duplicate and stale AI results add no cycle entry, and accepting an AI
  alternate retains `OfferOrigin::Ai` so model text is not learned as typing.
- **Settings copy:** Windows Write-anywhere now describes local learned
  suggestions as immediate and primary, AI as a cycle alternate or fallback for
  uncommon continuations, the AI model source, and the actual delay modes.
- **Scope:** Windows desktop only (`desktop/src-tauri/src/assist.rs`,
  `desktop/web/index.html`); no Android, TSF, FFI or updater runtime changes;
  `android/core-artifacts.json` refreshed for version `0.1.14-preview` only.
- **Local gate:** core **170 passed / 2 ignored** (`predict_bench` p50 0.1810 ms
  / p95 0.3603 ms); bench harness **10 + 1 assistant corpus**, bench **PASS**
  (175 samples, p50 0.004 ms / p95 0.009 ms / p99 0.025 ms), language-ID
  **100%** accuracy / **100%** coverage, Tier 1 ablation delta **0.0**;
  desktop **107 passed / 5 ignored** (new tests
  `learned_two_char_prefix_completes_from_local_engine`,
  `ai_alternate_never_replaces_local_primary` and
  `short_completion_probe_detects_two_char_word_prefix`); caret **23 passed /
  2 ignored**; FFI **12 + 2** conformance (1 ignored); Windows IME **23** and
  release DLL; mobile core **141**; Android debug **BUILD SUCCESSFUL**, Android
  JVM **29 passed** (rerun), instrumented tests compile; web build PASS and npm
  tests **11 passed**; fmt PASS; Android core sync PASS (version-only
  fingerprint; `.so` hashes and Kotlin bindings unchanged); `verify-version`
  reports `0.1.14-preview` / `version_code=114`.
- **Public release:** release run **49759233639** published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.14-preview
  (verify, Windows, Android and publish jobs passed). Every downloaded asset
  matched `SHA256SUMS.txt`: installer **11,232,436 bytes** SHA-256
  `75df14094c888010e0d1a831949c0c7de1ce935adcdbc86cf64df9a1513ea1c4`;
  portable ZIP **5,169,838 bytes** SHA-256
  `30543567bb1c7c97c76181dbad4c02fc07cc174aee56b66e84c6fbfb2d4e9a19`;
  APK **19,722,839 bytes** SHA-256
  `e762f375ed5db69d49c89d1d732de501f4ac84a3908951d549a06505ef3dea06`;
  standalone EXE **15,002,112 bytes** SHA-256
  `80f30550550c4364b0f50afb3b596702b8ebe49d9396e5fa0714ab091ec9835c`,
  `NotSigned`, and `--build-info` reported `version=0.1.14-preview` /
  `ghost_model=gpt-6-luna`. The portable ZIP contains that standalone EXE.
  Signing notes: `Unsigned preview` (Windows) and `Debug key (preview only)`
  (Android).
- **Live status:** no installed or named-app live UI acceptance was run for this
  slice. Real Notepad/Chrome/Gmail/Word/WhatsApp/OpenCode checks for learned
  primary + AI alternate cycling, two-character learned completion, busy-icon
  timing, plus previously pending popup/update/Word/Excel/clean-profile and
  five-device Android checks remain pending; no workflow is Verified. The public
  `v0.1.14-preview` release was published; installed public artifact and
  clean-profile checks remain pending.

## 2026-12-16 - v0.1.13-preview stable whole-field caret popup and animated busy icon

- **Stable pinned popup:** while the caret action menu is visible, the icon
  loop no longer treats a transient UIA miss, own WebView focus, or a stale
  surface as a reason to close it. It stays pinned while the foreground target
  is unchanged, freezes the icon position, and closes only on the toggle/Esc/
  other action key, a real foreground change, or focus landing on a
  sensitive/password/site-blocked field (checked explicitly with
  `focused_field_refused`). The opening `Ctrl+Shift+Space` chord is ignored by
  the temporary hook until the keys are released (`MENU_CHORD_ARMED` watcher),
  so auto-repeat cannot open and immediately close the popup.
- **Whole-field scope:** `read_menu_field`/`read_focused_field_inner(true)`
  capture the complete focused field text through UIA TextPattern
  `DocumentRange`, ValuePattern, or Scintilla value messages, bounded to
  `MENU_FIELD_MAX_CHARS = 8000`. Longer fields open with `fieldTooLong`, a
  disabled Run button and an explicit explanation; text is never truncated.
  With no selection, **Run** sends the entire field (or extends the whole field
  for Extend) and returns the full generated text for preview/Copy/Apply. With
  a real selection, Run and Apply continue to operate on the selection only.
- **Explicit whole-field Apply:** `PendingMenuAction::WholeField` validates
  app, target, foreground PID and exact whole-field text before and after
  hiding the panel. Apply selects only the UIA document range (or Scintilla
  selection messages) and inserts the exact preview, or uses ValuePattern
  `SetValue`; it verifies the selection/value and never uses a blanket Ctrl+A.
  Failures or stale text close/restore the panel without writing text. Whole-
  field acceptance marks the app out of incremental learning for the guard
  window so multi-line model output cannot be learned line by line.
- **Polished working/result presentation:** the popup has a replayable entry
  animation, scope/character summary in the header, animated thinking orb and
  wave bars while running, an accented result card with word count, selectable
  preview text, primary Apply/Copy state, and a temporary **Copied** button
  label. All three themes, solid surfaces and reduced-motion disabling remain.
- **Animated native busy icon:** the caret-icon Win32 worker now runs a 90 ms
  timer while visible and busy, cycling three staggered bounce/size dot phases
  and stopping the timer when hidden or idle. `AiBusyGuard` reference-counts
  overlapping AI requests (automatic ghost, forced Suggest now/review and
  popup Run) so the animation starts immediately and stays on until the last
  request ends.
- **Visual check:** headless Chromium at 368×436 for dark/light/colorful showed
  no horizontal overflow (`scrollWidth` 368 = `clientWidth` 368), panel
  352×420, result card 322×181, buttons inside the panel, Apply enabled and
  primary after a generated result on keyboard focus, Copy enabled, running
  orb/bars visible, selection scope labelled, and the too-long state disabling
  Run with its explanatory status. This is a static WebView render, not an
  installed/named-app UI check.
- **Local gate:** core **170 passed / 2 ignored** (`predict_bench` p50 0.2005 ms
  / p95 0.4235 ms); desktop **104 passed / 5 ignored**; caret **23 passed /
  2 ignored**; FFI **12 + 2** conformance (1 ignored); Windows IME **23** and
  release DLL; mobile core **141**; bench harness **10 + 1** assistant corpus,
  bench **PASS** (175 samples, p50 0.005 ms / p95 0.019 ms / p99 0.050 ms),
  language-ID **100%** accuracy / **100%** coverage, Tier 1 ablation delta
  **0.0**; web build PASS and npm tests **11 passed** (3 paint + 5 caret-menu +
  3 updates UI/wiring); fmt PASS; Android debug **BUILD SUCCESSFUL**, Android
  JVM **29 passed** (rerun), instrumented tests compile, Android core sync PASS
  (version-only fingerprint; `.so` hashes and Kotlin bindings unchanged);
  `verify-version` reports `0.1.13-preview` / `version_code=113`.
- **Public release:** release run **49739670651** published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.13-preview
  (verify, Windows, Android and publish jobs passed). Every downloaded asset
  matched `SHA256SUMS.txt`: installer **11,230,980 bytes** SHA-256
  `c76382e25d651bcb37ddbac1651fd5dc56412cc14948c5a5329179bf73d5e0db`;
  portable ZIP **5,177,923 bytes** SHA-256
  `f054352e39fa1822c648f1fadbbde715c886ecb76617911478fc91471a59a78e`;
  APK **19,722,839 bytes** SHA-256
  `2a6b3e1cd3d6ce647b0088137ff890d07e2f24ce82ed31e442cbc447ca6f680f`;
  standalone EXE **15,031,808 bytes** SHA-256
  `09c3e1c99860875bb1ea65f5e6b1548a0c47cf058ef8ecd6fd844ea2d6a28c0a`,
  `NotSigned`, and `--build-info` reported `version=0.1.13-preview` /
  `ghost_model=gpt-6-luna`. The portable ZIP contains that standalone EXE.
  Signing notes: `Unsigned preview` (Windows) and `Debug key (preview only)`
  (Android).
- **Live status:** no installed or named-app live UI acceptance was run for
  this slice. Real-app popup stability, whole-field Apply, selection Apply/Copy,
  native animated busy icon, Word/Excel, clean-profile install and the
  five-device Android run remain pending; no workflow is Verified. The public
  `v0.1.13-preview` release was published; installed public artifact and
  clean-profile checks remain pending.

## 2026-12-15 - v0.1.12-preview Tab caret landing and themed caret popup

- **Tab accept caret placement (editor):** the editor focuses before placing the
  caret so WebView2 does not reset the selection to the old position, then sets
  the caret after the accepted text and scrolls to the accepted end of line.
- **Tab accept caret placement (OS-wide assist):** after a line-end accept the
  native shell verifies through UIA (up to six short attempts) that the target
  caret advanced with the inserted text. Only when it positively sees the line
  still equal to the old base with the inserted text sitting in the suffix does
  it send End once. It never changes text, never learns from the move, and
  keeps the existing stale-target and privacy gates. The same check runs after
  a successful line-end caret-menu Apply. New unit test
  `stuck_caret_is_detected_only_when_accepted_text_sits_after_the_caret`.
- **Themed caret popup:** `show_caret_menu` and the `caret_menu_context`
  fallback now send the normalized desktop `theme`
  (`dark` / `light` / `colorful`; new unit test
  `caret_menu_theme_matches_the_desktop_theme_names`). The popup was rebuilt as
  a fixed 368×436 card that follows the app's palette tokens: branded header
  with app name/action badge, one action button with description, a two-column
  nine-action picker (all actions fit without scrolling), persistent preview
  card with empty/working/result states, status line with error/success
  colors, clipboard option shown only for an empty field, equal Run/Apply/Copy
  buttons with the primary action filled, keyboard-shortcut footer,
  focus-visible rings and reduced-motion handling. Solid palette surfaces only;
  no gradients.
- **Behavior preserved:** Run previews inside the popup and never writes to the
  target; Apply re-validates app/field/line/suffix/selection and refuses stale
  targets; Copy copies the preview; selecting an action never closes the panel;
  the temporary menu hook is still present only while the panel is visible.
- **Updates and automatic notice:** `desktop/src-tauri/src/updater.rs` checks
  the public `rjruet/compilot-release/releases.atom` feed shortly after launch
  and every six hours (Atom feed instead of GitHub API to avoid anonymous API
  quota; no user text leaves the machine). When a newer compatible release
  exists it emits status and shows one non-activating notice per version; the
  notice's **Update** button opens Settings → Updates. Settings has **Update
  now** (manual) and **Auto-update: Off/On** (opt-in automatic download and
  install).
- **Verified update install path:** the updater downloads the standalone
  `lekhok-desktop.exe` over HTTPS from the trusted release URL, requires its
  SHA-256 to match `SHA256SUMS.txt`, rejects oversized/short/incorrect files,
  never offers previews to stable installs, disables install in development
  builds, and runs a hidden PowerShell helper that waits for app exit, copies
  the verified exe over the running one, and restarts with `--updated` so the
  window shows even when Start minimized is on. The manual proxy applies via
  the shared core HTTP agent. Preview updates remain unsigned and the signing
  note is reported in the status.
- **Visual check:** headless Chrome rendered the popup page at 368×436 in dark,
  light and colorful themes. Bounding boxes confirmed 352×420 panels, no
  horizontal overflow (`scrollWidth` 368 = client 368) and a 247 px action menu
  inside its 252 px maximum in all three themes; result and placeholder states
  were checked in each theme. This is a static WebView page render, not an
  installed/named-app UI check.
- **Local gate:** core **170 passed / 2 ignored** (predict_bench p50 0.223 ms /
  p95 0.373 ms); desktop **101 passed / 5 ignored** (three local-model probes
  plus two live release-feed probes); caret **22 passed / 2 ignored**; FFI
  **12 + 2** conformance (1 ignored); Windows IME **23** and release DLL;
  mobile core **141**; bench **PASS** (p50 0.004 ms, p95 0.009 ms, p99
  0.020 ms), language-ID **100%** / coverage **100%**, Tier 1 ablation delta
  **0.0**; web build PASS and npm tests **10 passed** (3 paint + 4 caret-menu +
  3 updates UI/wiring); fmt PASS; Android debug **BUILD SUCCESSFUL**, Android
  JVM **29 passed**, instrumented tests compile, Android core sync PASS
  (version only; `.so` hashes and Kotlin bindings unchanged);
  `verify-version` reports `0.1.12-preview` / `version_code=112`.
- **Updater network evidence:** the ignored live tests passed locally:
  `live_release_feed_is_parseable` against the public Atom feed and
  `live_release_asset_matches_checksum`, which downloaded the public v0.1.11
  standalone EXE (14,824,448 bytes) and matched its SHA-256 in 2.9 s. After
  publication both probes passed again against v0.1.12-preview (3.3 s combined).
- **Public release:** release run **49451561958** published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.12-preview
  (verify, Windows, Android and publish jobs passed). Every downloaded asset
  matched `SHA256SUMS.txt`: installer **11,222,436 bytes** SHA-256
  `d3b90d08dce1bdfbc1cfa4a65536470fd588347847f01ca7aff7c06d82bac72d`;
  portable ZIP **5,142,459 bytes** SHA-256
  `b42475ce2a31a56a0e913d892abd5cbcd5ecbed8a8b79069cf150bc1c524b6de`;
  APK **19,722,839 bytes** SHA-256
  `0b340af0cbd3ac4a6cb0fbc3cad1af217facccb7e36ac433a5c418e0187cc6f2`;
  standalone EXE **14,920,192 bytes** SHA-256
  `cc2cd7d367b1333d970399ad1847baf0dfc27f7ade691d371b5362b66e3a999b`,
  `NotSigned`, and `--build-info` reported `version=0.1.12-preview` /
  `ghost_model=gpt-6-luna`. The portable ZIP contains that standalone EXE.
  Signing notes: `Unsigned preview` (Windows) and `Debug key (preview only)`
  (Android).
- **Live status:** no installed/DevTools live UI acceptance was run for this
  slice. Tab-accept caret placement in the editor and in Chrome, WhatsApp
  Desktop and OpenCode, the themed popup in a running installed app, and the
  end-to-end replace-exe/restart update flow remain pending real UI checks.
  Word and Excel remain untested; no workflow is Verified.

## 2026-12-15 - v0.1.11-preview desktop caret popup, Apply/Copy and incremental learning

- **Caret action popup:** the non-activating panel now pins the focused field or
  real text selection in memory and uses one custom action picker: Neutral,
  Friendly, Professional, Concise, Extend, Rephrase, Proofread, Summarize and
  Expand. Picking an action never closes the panel.
- **Run previews; Apply commits; Copy copies:** **Run** calls the configured
  local/cloud source against the pinned field or selection and shows the result
  inside the popup without touching the target. **Apply** re-checks the app,
  field, line, suffix and selection, refuses a stale target, hides/suspends the
  temporary hook, and commits the exact preview. **Copy** copies that preview.
  Both buttons remain available; Copy is primary for mouse/selection focus and
  Apply for keyboard/caret focus.
- **Selections are a first-class surface:** a non-collapsed UIA text selection
  is captured with its bounds and selected text only on menu open/click (the
  background icon loop stays metadata-only). Summarize, Expand, Rephrase,
  Proofread and tone rewrites operate on the selection when present, otherwise
  the current line. Keyboard Left/Right cycle actions, Enter runs/applies,
  Ctrl+C copies, Esc closes, and any other key dismisses through the temporary
  hook, which is installed only while the panel is visible.
- **Local-first suggestions and fix chips:** local correction offers are no
  longer dropped and local offers are not deferred when AI is on; a finished
  word's spelling fix chip is inserted first when the engine has no correction.
  Automatic and forced AI passes refuse to replace a visible fix chip, and
  streamed AI partials keep `OfferOrigin::Ai` so model text is never learned.
- **Incremental learning from the writer's own words:** enabled external
  learning observes newly completed words and short phrases on a 700 ms pause or
  sentence punctuation; accepted local continuations feed only the newly
  completed word/phrase. Model/AI text, incognito, sensitive fields, disabled
  apps, links, emails, card numbers and long tokens are never learned; the
  whole line is checked so split identifiers cannot slip across pauses, and a
  recently accepted line stays out of learning for 30 s. The editor's `observe`
  path and AI-inserted editor text got the same secret/link/incognito guards.
- **Smoother icon:** the background icon loop uses a 420 ms surface grace,
  260 ms unsupported-surface backoff, a >1 px placement deadband and a native
  `last_bounds` move cache; the click drag threshold is 8 px. Chrome, WhatsApp
  and OpenCode are the priority live targets; Word/Excel remain untested.
- **UI copy:** the full-window AI card now states that it runs only on the
  editor's text and points to the caret icon / Ctrl+Shift+Space for focused-app
  actions.
- **Local gate:** core **170 passed / 2 ignored** (predict_bench p95 0.7333 ms);
  desktop **93 passed / 3 ignored**; caret **22 passed / 2 ignored**; FFI
  **12 + 2** conformance (1 ignored); Windows IME **23**; mobile core **141**;
  bench **PASS** (p95 0.015 ms), language-ID 100% / coverage 100%, Tier 1
  ablation delta 0.0; Android debug **BUILD SUCCESSFUL**; Android JVM **29
  passed**; instrumented tests compile; web build and **3** paint tests PASS;
  fmt PASS; Android core sync PASS.
- **Public release:** release run **49442125520** published
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.11-preview
  (verify, Windows, Android and publish jobs passed). Every downloaded asset
  matched `SHA256SUMS.txt`: installer **11,185,244 bytes** SHA-256
  `a71f4795591e9650fdade29bb36e4ab5c72e76101fcd5c9735c6474f8213d78e`;
  portable ZIP **5,105,923 bytes** SHA-256
  `0835a62fdab98817c3ef361a8b2f1767f2efccfdc4e58d3ecbbc15b248675fbf`;
  Android APK **19,722,839 bytes** SHA-256
  `c09ef83426e2b2ee4b814b31110a1c448d15957bccc88fb3d1ab7e8614e700d3`;
  standalone EXE **14,824,448 bytes** SHA-256
  `3ddb486025bd607b24c081d4a231c585c9ad87905d7064900482ab5ee7a286ad`,
  `NotSigned`, and `--build-info` reported `version=0.1.11-preview` /
  `ghost_model=gpt-6-luna`. Signing notes: `Unsigned preview` (Windows) and
  `Debug key (preview only)` (Android). A clean-profile install and installed
  public UI check were not run for this slice.
- **Live status:** no new installed/DevTools live acceptance was run for this
  slice; selection capture, popup Apply/Copy/Summarize/Expand and the priority
  Chrome/WhatsApp/OpenCode checks remain pending. Unless explicitly listed as
  tested, a unit/build pass is not a compatibility result; no workflow is
  Verified and Word/Excel remain untested.

## 2026-12-14 - v0.1.10-preview candidate

- **UniBijoy regression fixed:** a pre-base sign typed before a consonant now
  binds to that consonant even while an earlier cluster is open. The reported
  **ভালবািস হেয়ছে** now renders **ভালবাসি হয়েছে**; core and desktop tests cover
  the exact sequence.
- **Three boards:** the floating bar and Settings expose **UniBijoy**
  (sign-first, `d` `j` → কি), **UniBijoy Old** (historical four-layer board,
  consonant-first `j` `d` → কি, AltGr independent vowels) and **Avro**
  (`ami` → আমি). The bar picker persists immediately.
- **Shortcut:** `Ctrl+Alt+B` switches to বাংলা and cycles the three boards;
  rebindable, collision-checked and registered at startup and save.
- **Migration:** desktop settings schema 3 moves a saved `unibijoy` choice to
  `unibijoy_old`; the fixed sign-first board remains selectable.
- **Android:** the shared layout/model changed, so all three `.so` files were
  rebuilt and provenance re-recorded; Kotlin bindings are unchanged. The
  five-device `FullCorpusInstrumentedTest` remains pending without a device.
- **TSF:** the Windows language profile still selects the sign-first UniBijoy
  board; Old and its AltGr layer are desktop/floating-bar only. The staged
  `lekhok_ime.dll` is SHA-256
  `59B031A877D86D9ECB4C42189CFA80E1DC77205AF6A374D93F06089A173B00E4`.
- **Tests:** core **170 passed / 2 ignored**; desktop **84 / 3**; caret **21 / 2**;
  FFI **12 + 2** (1 ignored); Windows IME **23**; mobile core **141**; bench
  **PASS** (p95 0.004 ms); Android debug **BUILD SUCCESSFUL**; Android JVM unit
  **29 passed**; web build and fmt PASS; Android core sync PASS.
- **Installed test:** `0.1.10-preview` EXE 14,748,160 bytes, SHA-256
  `1CB01D26…`, `NotSigned`; installer `C0BA39EB…`. A schema-2 `unibijoy`
  setting migrated to `unibijoy_old`/schema 3 and the default `Ctrl+Alt+B`;
  language/startup were restored and AI config was preserved. Window 1136×711
  inside 1366×720. The bar labels were **বাংলা · UniBijoy**, **বাংলা · UniBijoy
  Old** and **বাংলা · Avro**; a DevTools-driven check produced the expected
  **ভালবাসি** / **হয়েছে** on both positional boards and **উক** from old
  AltGr. The installed shortcut state reports `language=Ctrl+Alt+L`,
  `layout=Ctrl+Alt+B`, `force=Ctrl+Space`; synthetic key injection did not raise
  an OS hotkey in this session, so the physical chord is unverified. The live
  profile stats/`updatedAtMs` changed during the check; the learned-word count
  stayed 86 and the preferences were restored. Synthetic events are not a
  physical-key workflow. No workflow becomes Verified.
- **Public:** release run 49198992568 published `v0.1.10-preview`; every
  downloaded asset matched `SHA256SUMS.txt`. Installed public EXE 14,752,768
  bytes, SHA-256 `7BD6C18A…`, `NotSigned`; installer `702967D4…`, portable
  `07CF994D…`, APK `3A8C2E6F…`. The labels, expected positional/AltGr text and
  shortcut state were rechecked; the settings hash was unchanged, AI config was
  preserved, and profile preferences were restored. The public installer's TSF
  hook hung after the app files were installed and was terminated; the installed
  IME DLL is `BF9ABAEF…`, and a clean TSF reinstall/registration check remains
  pending.

## 2026-12-14 - v0.1.9-preview candidate

- **Proxy:** Settings → Network has **Use proxy** (off by default), host, port
  and **Test proxy**. The shared `ureq` agent is proxy-aware and rebuilt when
  the setting changes; AI requests, prewarm, model discovery and model downloads
  use it. Host validation rejects schemes/paths; the port is 1–65535; IPv6 is
  bracketed. There is no silent fallback to direct.
- **AI diagnostics:** **Test AI endpoint** sends a tiny `Continue` request with
  the stored key and reports model/latency/characters. Empty streams now record
  an issue and show a toast instead of silently producing no ghost.
- **Issues:** a non-activating toast (Fix/Dismiss) plus Settings → Issues (last
  20, code/app/time). Throttled per code/app for 60 s. Sensitive fields stay
  silent. The proxy audit found `192.168.46.8:8080` unreachable while direct
  HTTPS worked; the stored proxy must be corrected before enabling it.
- **Settings sizing:** the full window is clamped to the monitor work area
  before centering; the sheet scrolls with sticky header/footer and a compact
  layout for short screens; full-screen sheet on very small displays.
- **Local gate:** core **162 passed / 2 ignored**; desktop **78 / 3**; caret
  **21 / 2**; FFI **12 + 2**; Windows IME **23**; mobile core **133**; bench
  **PASS**; Android debug **BUILD SUCCESSFUL**; web build and fmt PASS; Android
  core sync PASS.
- **Installed test:** `0.1.9-preview` EXE 14,739,456 bytes, SHA-256
  `8BD778D1…`, `NotSigned`; installer `93DEF708…`; settings/AI/profile
  preserved; `useProxy=false`. Window 1136×711 inside the 1366×720 work area;
  Network/Issues controls rendered; the “Lekhok notice” toast window was
  created. Audit: stored proxy `192.168.46.8:8080` unreachable while direct
  HTTPS returned 200; cloud AI still returned empty assistant messages, now
  visible through Test AI and the Issues list.
- **Open:** public `v0.1.9-preview` assets, signing, and three Verified
  workflows. No workflow becomes Verified.

## 2026-12-12 - v0.1.8-preview candidate

- **Ghost:** the inline ghost now uses a continuation-only
  `AiAction::Continue` prompt. The merge accepts a pure next phrase, strips a
  repeated boundary word, and rejects a rewrite. An empty completed stream
  retries once with the configured model; a stream error after a partial keeps
  that partial instead of hiding the ghost.
- **Surface gate:** the control-type whitelist is replaced by a capability
  probe (TextPattern, TextPattern2, writable ValuePattern, native edit class).
  Pane/Group wrappers are searched for the real editable child; password,
  search and site rules are rechecked on that child.
- **Panel:** a `MenuTarget` PID snapshot pins the panel. A transient UIA miss
  no longer closes it; it closes only on the icon, Ctrl+Shift+Space, Esc, or a
  real foreground change to another app. The icon stays visible while the panel
  is open.
- **Latency:** tick 40 ms, idle 80 ms, interval 150 ms, AI floor 4 chars, ghost
  context 300 chars, output cap 96 tokens, timeout 5 s. The local ghost uses 64
  tokens and the continuation prompt.
- **Local model:** the bundled-runtime lookup now accepts both
  `<resource_dir>/runtime` and `<resource_dir>/resources/runtime`, so the
  installed CPU runtime is found. Qwen3 0.6B Q8_0 is the active pack and the
  fastest catalog model. On this i7-8700K it produced no first token within 9 s
  for the first request, so remote remains the fast inline path; the local pack
  is for offline or explicit actions.
- **Local gate:** core **161 passed / 2 ignored**; desktop **77 / 3**; caret
  **21 / 2**; FFI **12 + 2**; Windows IME **23**; mobile core **133**; bench
  **PASS**; Android debug **BUILD SUCCESSFUL**; web build and fmt PASS.
- **Installed test:** `0.1.8-preview` EXE 14,593,536 bytes, SHA-256
  `798B3F3928559C873E24B8638B0E0F5A1421843952F34BD3ECED5238C4F4AFA9`,
  `NotSigned`; installer SHA-256
  `80B4939BBE5986A7E5D99A07EAD6C4C2D72120B391CBFF62AD92B60C6D718938`.
  Settings, AI config and profile were preserved. In OpenCode the panel opened
  next to the icon, stayed visible for 5 s, the icon stayed visible, the second
  icon click closed it, and Ctrl+Shift+Space toggled it. In Notepad the
  short-line ghost `Hello ` had first paint **1,182 ms**; trace
  `AI request model="gpt-6-luna"` with first token **827 ms**, total **897 ms**.
  The local 0.6B runtime was found but produced no first token within 9 s on
  this CPU, so remote remains the fast path.
- **Open:** public `v0.1.8-preview` assets, signing, and three Verified
  workflows. No workflow becomes Verified.

## 2026-12-12 - v0.1.7-preview published and installed

- **Release:** tagged `v0.1.7-preview` at `1fdc765`; the public preview is
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.7-preview with
  the installer, portable ZIP, debug APK, standalone desktop EXE, signing notes
  and `SHA256SUMS.txt`. Release run 48992273548 passed the tag, Android, Windows
  and publish jobs; the Windows job's `--build-info` probe reported
  `ghost_model=gpt-6-luna`.
- **Artifacts:** installer 11,133,185 bytes, SHA-256
  `3948dd79d15192e843c6a63433516f880d239a0cbd2f7bfa6d0fba817469df62`;
  portable ZIP 5,020,710 bytes, SHA-256
  `72131235120a62be85d23e4d98e5fab2278bea9d5ff8afa7dbc5345e1c7dbdfa`;
  debug APK 19,722,839 bytes, SHA-256
  `49972e1bf843426edaa09df3773f778020653290bffe39fbdb20c0bcbf769b05`.
  Every downloaded asset matched `SHA256SUMS.txt`.
- **App gate:** every eligible app is on by default under policy Appendix B.1,
  with a master switch and a per-app opt-out. Existing schema-1 settings are
  widened on first launch and keep their old list for explicit mode. Password
  managers, finance apps, sensitive fields and secret-like text stay blocked on
  every path.
- **One gate:** the caret icon, ghost and icon click use the same settings gate.
  An empty allow-list no longer disables everything, and the icon is hidden in
  an app where clicking would be refused.
- **Caret-follow:** the icon uses the UIA text caret before the native caret and
  the field bounds, polls at 60 ms and drops a stale surface after 250 ms.
- **Panel:** icon click and Ctrl+Shift+Space open the action panel even in an
  empty field through a metadata-only fallback.
- **Icon:** 28 px badge with a deep-navy edge, a two-pixel theme accent ring, a
  white sparkle and a companion star; the busy state remains three dots.
- **Ghost latency:** `gpt-6-luna` on the OpenCode Go lane, 256 tokens, 600
  characters of context, 8 s timeout, a shared HTTP agent and a launch prewarm
  that sends no user text. Local trace: first token **1,288–1,298 ms**, total
  **1,361–1,377 ms**; public trace: first token **1,606 ms**, total **1,690 ms**.
  Release builds can trace with `LEKHOK_TRACE=1`.
- **Release integrity:** the workflow cleans the desktop crate and runs a
  `--build-info` probe that reports the ghost model the binary actually uses. A
  byte scan of the v0.1.6 installer payload found `gpt-6-luna` split across
  instruction boundaries, so the earlier "missing model" conclusion was wrong;
  the v0.1.6 2.8–2.9 s harness number is superseded by the v0.1.7 trace; the 1 s
  end-to-end target remains open.
- **Local gate:** core 160 passed / 2 ignored; desktop 75 / 3; caret 21 / 2;
  FFI 12 + 2; Windows IME 23; mobile core 133; bench PASS; Android debug BUILD
  SUCCESSFUL; web build and fmt PASS.
- **Installed public `0.1.7-preview`:** EXE 14,572,032 bytes, SHA-256
  `BE4393A66BA623D92D84C691D71988037960B6D8759FBEF8D00D3C4012DB01CB`,
  `NotSigned`; settings, AI config and profile hashes preserved. `--build-info`
  reports `version=0.1.7-preview` and `ghost_model=gpt-6-luna`. OpenCode (not in
  the old allow-list) shows the icon, opens the panel, and closes it on the
  second icon click. The local build also moved the icon with typing and the
  new line and toggled Ctrl+Shift+Space in a dedicated test; the public shortcut
  sample was inconclusive because the harness clicked an OpenCode menu item.
- **Open:** the 1 s end-to-end target is not met (first token 1.29–1.61 s),
  signing is pending, and no workflow is Verified.

## 2026-12-12 - v0.1.6-preview published and installed

- **Release:** tagged `v0.1.6-preview` at `8dc4428`; the public preview is
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.6-preview with
  the installer, portable ZIP, debug APK, standalone desktop EXE, signing notes
  and `SHA256SUMS.txt`. The workflow republished it from `a873131`.
- **Artifacts:** installer 11,145,793 bytes, SHA-256
  `8a7a0adbc93e8364212abfd36c7a0d1bee31de817a8c9d0329930666e770a801`;
  portable ZIP 5,033,562 bytes, SHA-256
  `9b37c8b3a48e2306a58a072df8e5418762c8cb2267ae901438eb6aa942fd8533`;
  debug APK 19,722,839 bytes, SHA-256
  `e0c6c7c123bd84fbe8a322260a49d339b1bd79abe03c85667b55e96b402248ed`.
  Every downloaded asset matched `SHA256SUMS.txt`.
- **Publishing:** `RELEASE_REPO_TOKEN` is configured. `release.yml` run
  48980839657 passed the tag/version, Android, Windows and **Publish to
  compilot-release** jobs end to end.
- **Installed public asset:** the public installer exited 0; the installed EXE
  reports `0.1.6-preview`, is 14,611,968 bytes, SHA-256
  `1F9451BD36D34FF3E637DD6256B8F7285D5CDE5DADE439D8385740E08F2E2E66`,
  and is **NotSigned**. Settings, AI config and profile remained valid.
- **Public UI proof:** the caret icon was visible at the caret, moved right with
  typing, moved to the new line, the action panel stayed open for 4 s and closed
  on the second icon click, and Ctrl+Shift+Space toggled it.
- **Public latency:** installed first paint measured **2.8–2.9 s**, versus
  **0.92–1.40 s** in the debug trace. The installed 1 s target is not yet met.
- **Open:** publisher signing, three Verified workflows, and the installed
  latency gap. No workflow is **Verified**.

## 2026-12-12 - Phase 1 ghost streaming and latency

- **Cloud streaming:** `core/src/ai.rs` now supports OpenAI-compatible SSE
  (`stream: true`), parses `choices[0].delta.content`, and hands each piece to
  the desktop ghost. The previous path read the whole response with
  `into_string()`, so `first_token` was always `None`.
- **First partial paints an offer:** `paint_partial()` now creates the first
  offer when no local offer exists, so an empty profile no longer waits for the
  full completion.
- **Short ghost request:** ghost output is capped at **256 tokens**, ghost
  context at **600 chars**, and ghost timeout at **8 s**. Explicit AI actions
  keep the full context and configured budget.
- **Fast ghost model:** OpenCode Go ghost calls use `gpt-6-luna`; explicit
  AI actions keep the writer's configured model. If the fast model or SSE
  fails before the first token, the app retries once with the configured model.
- **Faster pacing and reuse:** balanced idle delay is **250 ms**, minimum
  interval **600 ms**, and one shared `ureq::Agent` keeps DNS/TLS/HTTP
  connections warm.
- **Caret icon follows the caret:** centered over the caret, moving right with
  typing and to the new line after Enter; a 700 ms grace cache survives UIA
  focus flicker. The native icon paints **three busy dots** while a request is
  in flight.
- **Pinned caret panel:** clicking the icon toggles it, the panel stays open
  until the same icon, close button, or Esc, and **Ctrl+Shift+Space** toggles
  it globally. The icon ring follows the ghost color, and the floating bar uses
  the light/dark/colorful theme variables.
- **Measured endpoint latency (same key, same prompt, streamed):**
  `deepseek-v4.1-flash` first content token **2,106 ms** (total 2,185 ms, 26
  reasoning chunks); `gpt-6-luna` **832 ms**; `claude-haiku-5-5` **790 ms** on
  a short prompt but it sometimes spent the whole ghost budget on hidden
  reasoning; `glm-5.3-flash` **1,389 ms**; `minimax-m3.1-flash` **1,397 ms**;
  `qwen3.8-flash` **1,811 ms**.
- **In-app trace:** `gpt-6-luna` first token **920–1,403 ms**, total
  **1,204–1,493 ms** across three fresh sentences. The first sample painted a
  partial and was then cancelled; the other two completed. This is down from
  the 2.4–3.8 s end-to-end wait.
- **Tests:** core **159 passed / 2 ignored**; desktop **72 passed / 3 ignored**;
  web build and fmt PASS.
- **Installed artifact:** `v0.1.6-preview` installed with settings/AI/profile
  hashes preserved; `NotSigned`; the caret icon, panel toggle, follow behavior,
  and Ctrl+Shift+Space passed the hidden UI harness.
- **Installed first paint:** **2.8–2.9 s** in two hidden-harness runs, versus
  **0.92–1.40 s** in the debug trace. The installed 1 s target is not yet met;
  the gap is under investigation.
- **Pending:** the public `v0.1.6-preview` release and a warm-connection
  installed latency pass. No workflow is **Verified**.

## 2026-12-12 - v0.1.5-preview published and installed

- **Release:** tagged `v0.1.5-preview` at `cf15cfd`; the public preview is
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.5-preview with
  the installer, portable ZIP, debug APK, standalone desktop EXE, signing notes
  and `SHA256SUMS.txt`.
- **Artifacts:** installer 11,115,667 bytes, SHA-256
  `22250fae3f55e1066de60b573f3360f0bb9c78bfe586e3653b704c19ede3ea02`;
  portable ZIP 4,986,437 bytes, SHA-256
  `8486f762a7f81e2af3f4c0f0f626afb9c0b1ca39f5e36feff198907e4f2d5acf`;
  debug APK 19,722,843 bytes, SHA-256
  `278a2e47cc820aa9179d00b69976a101ed3f0cb2b90015f4ad30f33de28cd01a`.
  The downloaded public assets matched `SHA256SUMS.txt`.
- **Build jobs:** `release.yml` run 48959214747 passed the tag/version, Android
  and Windows build jobs. The publish job stopped at "Require the public
  release token" because `RELEASE_REPO_TOKEN` is not configured; the release was
  published manually with `gh release create`.
- **Installed public asset:** the published installer exited 0; the installed
  EXE reports `0.1.5-preview`, is 14,450,176 bytes, SHA-256
  `DA66E93AAA12CBE7763572721A21C7856402617946C08A37F1C09AC1C0AF349D`,
  and is **NotSigned**. Settings, AI config and profile hashes were preserved.
- **Public ghost proof:** typing `I have reviewed the document.` in Notepad++
  painted `ghost=" Please let me know if you need any changes."`; Tab appended
  it exactly. The synthetic Tab used the test-only injected-accept bypass; real
  keys are not injected. The test profile was restored to empty afterwards.
- **Open:** publisher signing (SignPath review pending), `RELEASE_REPO_TOKEN`,
  three Verified workflows, and the remaining per-app matrix. No workflow is
  **Verified**.

## 2026-12-12 - Notepad++ allow-list bug: `+` was dropped

- **Report:** the installed `0.1.4-preview` produced no inline ghost.
- **First check:** `lekhok-desktop` was not running (only Notepad++ was);
  starting it alone was not enough.
- **Root cause:** `desktop_save_settings` accepted only alphanumerics plus
  `-._ ` in app ids. `notepad++` contains `+`, so every settings save silently
  removed it from `enabledApps`. The desktop shell then blocked Notepad++
  before any prediction or AI call. The same filter dropped per-app ghost
  styles.
- **Second blocker:** the profile was empty (`words=0`, `bigrams=0`,
  `phrases=0`) and the language was locked to Bengali, so local Tier 0 had no
  English suggestion. AI was enabled with a present key.
- **Fix:** a shared `valid_app_id` now accepts `+`; `normalize_enabled_apps`
  is unit-tested, and `assist_styles` uses the same validator. `notepad++`
  survives a save/load.
- **Live proof (debug build):** after re-adding `notepad++`, typing in
  Notepad++ produced `ghost=" Thank you in advance for your response."` after a
  ~2.98 s AI call; Tab appended the ghost exactly. The learning guard learned
  only the typed sentence, not the AI suffix.
- **Tests:** desktop **71 passed / 3 ignored**; fmt PASS.
- **Installed 0.1.5-preview candidate:** the NSIS installer exited 0; the
  installed EXE reports `0.1.5-preview`, SHA-256
  `606F603D757A0EE0217DE36EB31D9DB0B31FAB0B8FD0607C819DCE67E2C6EB6A`,
  and is **NotSigned**. Settings, AI config and the profile were preserved
  byte-for-byte by the installer; the app compacted the profile to 679 bytes at
  startup.
- **Installed ghost proof:** in Notepad++ the candidate painted
  `ghost=" I will share my comments shortly."` and Tab appended it exactly.
  The synthetic Tab needed the test-only
  `LEKHOK_ALLOW_INJECTED_ACCEPT=1` bypass because release hooks ignore injected
  keys by design; a physical Tab is not injected.
- **Installed save proof:** changing the bar language selector triggered a real
  `desktop_save_settings` write; `notepad++` remained in `enabledApps` and the
  language was restored to Auto. The test profile was then restored to its
  pre-test empty state.
- **Pending:** merge/tag the release candidate and repeat the final check from
  the public tagged installer. Closed by the `v0.1.5-preview` public install
  section above. No workflow is **Verified**.

## 2026-12-12 - v0.1.4-preview published and installed

- **Release:** tagged `v0.1.4-preview` at `c05e1c2`; the public preview is
  https://github.com/rjruet/compilot-release/releases/tag/v0.1.4-preview with the
  NSIS installer, portable ZIP, debug APK, standalone desktop EXE, signing notes
  and `SHA256SUMS.txt`.
- **Artifacts:** installer 11,128,517 bytes, SHA-256
  `3b8a3235f03589c913c60648ab01ba1a0e7555b4db456c6c12a67ddb6aed48fc`;
  portable ZIP 4,999,895 bytes, SHA-256
  `998794fa0838291af80b2039dea6d2a3d8e1c805e8f8c6c387c1cf18d72ecb57`;
  debug APK 19,722,839 bytes, SHA-256
  `f388b09283679545e3500135cc9753207a38beb8a0f66fa89d0bc58407df1d9b`.
  All downloaded assets matched `SHA256SUMS.txt`.
- **Build jobs:** `release.yml` run 48949922782 passed the tag/version check,
  Android and Windows build jobs. The publish job stopped at "Require the public
  release token" because `RELEASE_REPO_TOKEN` is not configured; the release was
  published manually with `gh release create`.
- **Installed:** the installer exited 0; the installed EXE reports
  FileVersion/ProductVersion `0.1.4-preview`, is 14,510,592 bytes, SHA-256
  `2FAD0BB2A4C9EDB9CE1FC73128D1415FD2E02130126BABF836078548AE1A06E0`,
  and is **NotSigned**. `desktop-settings.json`, `ai-config.json` and the
  727-byte profile hashes were unchanged across the install.
- **Open:** publisher signing (SignPath review pending), `RELEASE_REPO_TOKEN`,
  and a real UI check of this exact tagged build. No workflow is **Verified**.

## 2026-12-12 - Compact bar, sparkle AI icon, auto Bangla/English proof

- **Automatic ghost, no shortcut:** on the installed `c930874` release, typing
  `I have reviewed the document.` in Notepad++ produced an AI ghost without
  Ctrl+Space; Tab appended ` Please let me know if you need any further changes.`
  exactly. The profile stayed 727 bytes and the AI suffix was not learned.
- **Automatic Bangla ghost:** typing
  `আমি ডকুমেন্টটি পর্যালোচনা করেছি।` produced a Bengali ghost without a
  shortcut; Tab appended
  ` কয়েকটি বিষয় আরও পরিষ্কার করা প্রয়োজন বলে আমি মনে করছি।` exactly.
  The profile stayed 727 bytes and no Bengali AI suffix word was learned.
- **Allow-list:** `notepad`, `notepad++`, `chrome`, `msedge` and `winword` are
  enabled; `assistDelay` is `instant`; language is `auto`.
- **Compact bar:** the floating bar is now a 260x54 graphite pill with mic,
  language selector and power/status. It was captured live with the debug build.
  The full editor and settings remain in the tray/full window.
- **Installed 49a3d04:** the release installer kept the settings, AI config and
  727-byte profile hashes unchanged. The installed release carries the compact
  bar, sparkle icon and caret lift; it is still **unsigned**.
- **AI icon:** the native icon now draws a white four-point sparkle instead of
  the literal `AI`, and is lifted 16 logical px above the caret. The click
  handler no longer exits after one refused click.
- **Live sparkle icon + menu:** on the installed `49a3d04` release in Notepad++,
  clicking the sparkle opened the **Lekhok actions** window. UIA exposed the
  **Suggestion ComboBox** and the Neutral / Friendly / Professional / Extend /
  Concise / Warm / Direct / Rephrase buttons. Selecting the ComboBox's Formal
  option was not separately exercised.
- **Tests:** desktop **69 passed / 3 ignored**; caret icon **21 passed / 1
  ignored**; web build PASS; fmt PASS. No workflow is **Verified**.

## 2026-12-12 - Public OSS repository and SignPath preparation

- `rjruet/compilot` is now **public**; GitHub detects the root **MIT** license.
- Added `LICENSE`, `CODE_SIGNING_POLICY.md` and `docs/signpath.md` with the
  SignPath Foundation application details and the post-approval signing shape.
- The free SignPath route requires its own review and approval; the
  application is not submitted yet and no signing key or project slug exists.
- **No binary is signed yet.** The installed `c930874` preview and the current
  installer remain unsigned; no workflow is **Verified**.

## 2026-12-12 - Clipboard accept, Scintilla Unicode, robust learning guard

- **Installed fd14618 test:** the AI continuation appended exactly, but the
  profile grew **727 -> 3,172** and picked up the AI word `changes`. The
  target-based accepted marker was too fragile when the field target changed.
- **Robust guard:** the learner now skips any line containing the accepted
  replacement for the same app, plus a 3-second post-accept pause. Accepted AI
  text cannot enter the profile even if the injection is altered.
- **Clipboard restore:** long accepts snapshot every clipboard format the app
  can own and put the whole clipboard back after the paste. A 48x48 image
  survived a Notepad accept unchanged; the previous text-only restore did not.
- **Scintilla path:** Notepad++ ignores the app's synthetic Ctrl+V, so a target
  whose class contains `Scintilla` now receives the inserted text as Unicode
  keystrokes instead. The automatic class check needs no per-app list; RichEdit
  and plain edit controls keep the clipboard path because they drop long
  synthetic Unicode runs under load.
- **AI token budget:** the old 400-token default was spent on reasoning before
  any content. `normalize()` migrates 400 to **1,200**; a live app started from
  a 400-token config wrote 1,200 and produced a ghost. 1,200-token requests
  appended `It appears to be in order.` exactly in Notepad.
- **Notepad++ live debug:** `app=notepad++`, Scintilla line 29, AI ghost, Tab
  appended ` I will share my comments with you shortly.` exactly; the 48x48
  clipboard image was restored; no AI suffix word was learned.
- **Installed c930874:** the NSIS upgrade kept `desktop-settings.json`,
  `ai-config.json` and the 727-byte profile byte-for-byte. On the installed
  release, Ctrl+Space in Notepad++ produced the AI ghost; Tab appended
  ` I will share my comments with you shortly.` exactly, the 48x48 image came
  back, no AI suffix word was learned, and the profile stayed 727 bytes.
- **Installed clean action:** seeded 4 words + 1 phrase (945 bytes); the live
  Settings **Clean learned words** button wrote a 945-byte backup, left a
  727-byte empty profile, removed `cleantestword`, and kept the settings and AI
  config hashes unchanged.
- **Installed Bangla (direct Unicode):** typed
  `আমি ডকুমেন্টটি পর্যালোচনা করেছি।` in Notepad++; the AI ghost appeared and
  Tab appended ` এতে কিছু গুরুত্বপূর্ণ পর্যবেক্ষণ পাওয়া গেছে।` exactly. The
  48x48 clipboard image came back, the profile stayed 727 bytes, and no Bangla
  AI suffix word was learned.
- **TSF Avro in Notepad++:** `ami ` produced `আমি `; the combined
  TSF-input → Bangla ghost run was not captured reliably by the focus-sensitive
  harness, so that path remains partial.
- **Android core sync:** `core-ffi` builds `lekhok-core` with
  `default-features = false`, so `core/src/ai.rs` is not linked into the
  Android artifact. The sync gate now excludes that feature-gated file; all
  three `.so` hashes and all 28 UniFFI symbols still pass and the native
  artifacts are unchanged.
- **Tests:** core **157 passed / 2 ignored**; desktop **69 passed / 3 ignored**;
  web build PASS; fmt PASS.
- **Still pending:** the combined TSF Bangla ghost, the live dropdown selection,
  the 8 px icon position in a named app, and A.1.10 (this upgrade preserved
  data, but the earlier 881e0c0 reset remains open). No workflow is **Verified**.

## 2026-12-11 - Allow-list sync, learning purity, clean data, icon lift and mode dropdown

- **No-suggestion root cause fixed:** a new/cleaned engine disables the
  verified apps, and the saved `enabledApps` list was never applied to it.
  `sync_enabled_apps()` now enables the saved list at startup, so Notepad is
  actually readable after a profile reset. Live debug: `app=notepad`, AI ghost
  present, Tab appended `I will share my comments shortly.` with 0 backspaces.
- **Learning purity:** accepting a suggestion now records the transition; the
  learner skips it. Live debug with learning on: profile stayed **727 bytes**
  after accepting an AI sentence; `share`, `reviewed` and the sentence were
  absent. Accepted model text can no longer become the writer's style.
- **Clean learned words:** new `clean_learned_words` command and Settings button.
  It backs up the profile, clears words/bigrams/phrases, keeps apps/settings/
  AI credential, re-syncs the allow-list, and refreshes the ghost. The button is
  implemented; a live click is still untested.
- **Icon lift:** the native AI icon anchors **8 logical px above** the caret,
  DPI-scaled; unit tests cover 96 and 192 DPI.
- **Suggestion dropdown:** the caret menu now opens with a **Neutral / Formal /
  Friendly / Extended / Concise** dropdown. Selecting a mode maps to the existing
  style/length (`professional`, `friendly`, `concise`, `long`), extended allows a
  short paragraph, and the ghost window can grow to 5 lines. The mode changes
  the next suggestion; it never rewrites the line.
- **Tests:** desktop **69 passed / 3 ignored**; web build PASS; fmt PASS. Live
  debug AI accept and learning-purity checks passed.
- **Not yet live:** the clean button click, the dropdown click, the installed
  release rebuild, and the 8 px icon position in a named app. The current
  installed release is still `0.1.3` from `881e0c0`.
- **A.1.10 remains P0:** the 881e0c0 install reset the profile/settings again;
  data was restored from backup. The allow-list sync mitigates the silent
  no-suggestion state, but the upgrade data reset is not fixed.
- No workflow is **Verified**.

## 2026-12-11 - Reliable accept, AI-only boundaries, Ctrl+Space

- **Synthetic-key feedback fixed:** the low-level hook ignores injected keys;
  tests can opt in for the accept/dismiss keys only with
  `LEKHOK_ALLOW_INJECTED_ACCEPT`. The app's own injected text can no longer
  re-enter the hook, so an accept cannot trigger itself.
- **AI at line boundaries:** when AI is on, local phrase fragments are deferred
  and the empty local slot is not hidden while the model runs. The AI ghost
  paints; mid-word completions stay local and instant.
- **Long accept:** accepted text is injected at 12 ms/char. Live debug runs:
  `I will share my comments with you shortly.` and `It appears to be in order.`
  appended exactly with 0 backspaces; the ghost was visible and the document was
  unchanged without Tab.
- **Ctrl+Space:** the default "Suggest now" key is now **Ctrl+Space**,
  registered and live-traced after the chord; Settings can still rebind it.
  Ctrl+Alt+G remains valid as a user binding.
- **Tests:** desktop **64 passed / 3 ignored**; core **156 passed / 2 ignored**;
  web build PASS; `cargo fmt --check` PASS.
- **Install note:** the 28b164d CI installer reset
  `%APPDATA%\app.lekhok.desktop` on upgrade (settings, AI config and profile);
  restored from backup. The installer must preserve user data; recorded as a
  release blocker. No workflow is **Verified**.

## 2026-12-11 - Inline ghost acceptance, full context and OpenCode Go

- **Accept path:** the hook now ignores the configured force chord, installs
  before the ghost paints, freezes the painted offer on the accept keydown,
  waits for the chord to be released, and injects long continuations one
  character at a time. This removes the Tab-captures-a-different-word and
  line-rewrite behavior seen in the previous installed build.
- **Inline look:** the ghost is drawn at the caret baseline in the host font,
  in the ghost color, with no Tab badge. Correction-style labels stay only on
  the explicit review action (Ctrl+Alt+F); correction offers are filtered out of
  the inline ghost. A live Notepad 11 screenshot shows `I will get ba` followed
  by ghost `ck` on the same baseline in the same font, gray, with no badge.
- **Context:** the reader now sends the whole preceding field text (up to 8,000
  chars) to the local and AI passes; a 677-char paragraph logged `ctx=611`.
- **AI contract:** the ghost prompt is continuation-only, `merge_ai` rejects
  rewrites instead of replacing the line, and a new sentence is appended. Local
  single-word boundary phrases are dropped when AI is enabled so the model owns
  sentence and paragraph continuations.
- **OpenCode Go (BYOK):** the UI now sends the core's `open_code` provider
  spelling (it previously sent `opencode`, which the core rejected), and the AI
  gate checks the active lane model. A live
  OpenCode Go request with `deepseek-v4.1-flash` returned
  `Please let me know if you need any further changes.` / `The changes look fine
  to me.` with a measured total of 2,126 ms; expected local word completion is
  ~130-200 ms. The installed release has not yet been re-tested with this build.
- **Tests:** desktop **64 passed / 3 ignored**; web build PASS;
  `cargo fmt --check` PASS.
- **Limitation:** the synthetic test harness occasionally leaves key-repeat
  garbage or a stuck accept key, so the final installed-release acceptance run
  remains open. This is a test-input defect, not a build failure.
- No workflow is **Verified**.

## 2026-12-11 - Configurable "Suggest now" shortcut (local)

- **Binding:** new global `forceKey`, default **Ctrl+Alt+G**, configurable in
  Settings (click-to-record). It is registered at startup and re-registered on
  save; collisions with Ctrl+Alt+K/P/A/F/L fall back safely.
- **Behavior:** bypasses the 80 ms assist loop and its pause, paints local
  offers first, and falls back to the model only when local offers are empty and
  AI is enabled. App, privacy, sensitive-field and incognito gates are unchanged.
  It also works after Esc has dismissed the line.
- **Live Notepad 11.2609.11.0:** automatic ghost appeared at 138 ms and the
  normal Tab accept passed; Esc hid it and Ctrl+Alt+G repainted it on the first
  poll. **Tab after the forced offer failed in the previous installed release**
  (text unchanged), while the normal auto ghost still accepts. Cause: the hook
  treated the chord's `G` as a stray key and hid the offer; the source now
  ignores the force chord and installs the hook before painting. Installed
  re-test pending.
- **Tests:** desktop **64 passed / 3 ignored** (+2: force/language shortcut
  parsing and reserved-chord rejection); web build + **3 tests**; fmt PASS.
- No workflow is **Verified**.

## 2026-12-11 - Installed release smoke (main 1a53074)

- **CI installer:** `Lekhok_0.1.3_x64-setup.exe`, **11,095,646 bytes**,
  SHA-256 `7B65A6837F5D9B333D85F7CCC5C553BCD9EA0D7A75C8CA00F5F3947ACCFD5E14`;
  portable ZIP SHA-256
  `3F0D7210E3792BAB09C2982360FD83D69CAF152CFD3122A7E20565DFD5655EF1`.
- **Installed app:** `%LOCALAPPDATA%\Lekhok\lekhok-desktop.exe`, 14,486,528
  bytes, SHA-256 `2D3F9BFDC0B768BEABC96F184CE569E9ABF98CBFEEFCC0C05ED0AC9AEE323640`.
- **Installed TSF:** `%LOCALAPPDATA%\Lekhok\IME\lekhok_ime.dll`, 597,504 bytes,
  SHA-256 `94CC864204E285D989ED16E7435FCD6E824D87796817EFD70CF3C6269897DA0B`.
- **Installed release Notepad 11.2609.11.0:** ghost, Tab accept, Esc dismissal,
  stale withdrawal, mid-line suffix accept, and suffix-case `Ctrl+Z` passed.
- **Final TSF payload:** Avro `ami ` produced U+0986 U+09AE U+09BF U+0020;
  Bijoy `jd ` produced U+0995 U+09BF U+0020; the US keyboard was restored.
- **Still open:** line-end `Ctrl+Z` under synthetic SendInput, TSF English
  candidate, 64-bit Word, signing PFX, and WhatsApp.
- No workflow is **Verified**; W1 and W2 remain **Partial**.

## 2026-12-11 - Windows live app matrix (local)

- **Build:** local debug `lekhok-desktop.exe` from `33a1600` plus the Pane/Group
  fallback and Esc-suppression fixes, SHA-256
  `72BF98B545E3CE24E034D019B431C623995E2CE14B2E670DAB6C12053116F477`.
  Unsigned. This local debug test used the `6D6A463A...735A7E` TSF payload; the
  installed release uses `94CC8642...97DA0B` (see above).
- **Notepad 11.2609.11.0:** ghost, Tab accept (`I will get back`), Esc dismissal,
  stale withdrawal, mid-line suffix acceptance (`I will get back to you.`), and
  suffix-case `Ctrl+Z` restore passed. The editor is a `Document` under a
  `NotepadTextBox` Pane; the reader now resolves the editable descendant.
- **Notepad++ 8.6.2:** ghost, Tab accept, and Esc dismissal passed through the
  Scintilla reader.
- **Chrome 158.0.8127.108 / Edge 158.0.4370.61:** textarea ghost, Tab accept,
  Esc dismissal, and stale withdrawal passed.
- **Gmail compose body in Chrome:** ghost, Tab accept, and `Ctrl+Z` restore
  passed; the draft was discarded and nothing was sent.
- **TSF Bengali (new payload):** Avro `ami bhalo achhi ` produced `আমি ভালো আছি `
  (U+0986 U+09AE U+09BF U+0020 U+09AD U+09BE U+09B2 U+09CB U+0020 U+0986 U+099B
  U+09BF U+0020), and Bijoy `jd`/`cjf`/`gf`/`jgk` produced `কি`/`কো`/`আ`/`ক্ত`;
  the US keyboard was restored.
- **TSF Avro in Chrome:** a Chrome textarea accepted `ami ` as U+0986 U+09AE
  U+09BF U+0020; the US keyboard was restored. Gmail-compose TSF was not run.
- **TSF English:** the `Lekhok English (suggestions)` profile activated and
  `abc ` passed through, but `ba` + Tab inserted a literal tab. No candidate
  appeared because `EnglishSuggester` starts empty and the service does not seed
  it.
- **Caret icon/menu:** icon and `Lekhok actions` menu visible in a Chrome normal
  field; Esc closed the menu. A Chrome password input (`IsPassword=true`)
  produced no icon and no ghost and logged `password field`.
- **Unsupported on this host:** WPS Office 12.1.0.29681 focuses a `KxWpsView`
  Group with an empty `ValuePattern` and no `TextPattern`; VS Code 1.146.0 is
  readable but `FieldKind::Code` is classified sensitive by `PrivacyPolicy`;
  Word 2007 12.0.4518.1014 (32-bit) exposes `_WwG` without `TextPattern`, and
  64-bit Word is unavailable.
- **Still open:** line-end `Ctrl+Z` after synthetic input (host undo grouping;
  the suffix case restored), TSF English candidate (unseeded), signing
  PFX, WhatsApp Desktop, and Slack.
- **Gates:** core **156 passed / 2 ignored**; desktop **62 passed / 3 ignored**;
  `cargo fmt --check` PASS.
- No workflow is **Verified**. W1 and W2 remain **Partial** until line-end undo,
  the TSF English candidate, and the Word workflow are proven.

## 2027-01-02 - Google Drive sync OAuth recovery, convergent merge and fail-closed hardening (local)

- **Implemented (`desktop/src-tauri/src/{drive_sync,backup,main}.rs`, `desktop/src/main.ts`, `desktop/web/{index.html,main.js}`, `desktop/test/{builtin-google-oauth,phase2-backup}.test.mjs`, docs):**
  - **OAuth missing-secret recovery:** a build compiled without `LEKHOK_GOOGLE_CLIENT_SECRET` now fails with an actionable message (official build / rebuild with the secret / custom client under Settings -> Sync -> Advanced) instead of pointing at removed fields. Optional custom OAuth client ID/secret fields are restored under Advanced: blank keeps the built-in client and clears legacy overrides, supplied values resolve through the existing `drive_connect`/Credential Manager binding and never borrow the built-in secret; the secret input is cleared after connect/disconnect and on settings load.
  - **Convergent learned-data merge:** snapshots carry a profile revision clock (profile-only changes now advance `updated_at_unix` and the writer, so a newer device's corrections actually win) and hashed tombstone clocks/clears (`forgotten:`/`phrase:`/`correction:` + SHA-256 of the lowercased entry; learned words never enter local sync state). A clear newer than its tombstone wins, so repair/re-learn/clean propagation survives sync; synced tombstone sets are applied exactly before the union merge in `perform_sync_inner`. Equal-metadata profile merges break ties on canonical learned content (commutative). Device-local stats/preferences/engine disabled-apps are zeroed in the sync snapshot so identical learned data no longer alternates uploads between devices. Zero clocks on a first sync against an existing remote are stamped after merging.
  - **In-flight safety:** `perform_sync_inner` fingerprints portable settings + canonical profile before the network call; if either changed during sync it re-runs (bounded, attempts < 3) instead of applying a stale merged snapshot over newer local edits. Synced state is saved only after successful apply.
  - **Fail-closed Drive handling:** `about` account lookup returns errors instead of falling back to the folder ID as identity (no false different-account lockout, no token clearing on transient failures); the account is verified before any folder creation, and a known root folder is verified by ID (404/moved/trash => explicit repair message) instead of being recreated. Duplicate shared files fail closed. Uploads require an ETag (no silent unconditional PATCH). File listings follow `nextPageToken` (20-page bound). 403 rate-limit bodies are transient, not reconnect; revoked/`invalid_grant` refresh tokens set `needs_reconnect` and pause auto-sync. Connect/confirm/check/disconnect take the shared sync guard. A newly entered/remembered passphrase refreshes the session copy; turning Remember off also clears session memory.
- **Gate (2027-01-02, local; parallel independent jobs with separate target dirs):** desktop Rust **305 passed / 5 ignored** (+4 drive_sync tests: tombstone-clear propagation, profile-only clock bump, equal-metadata commutativity, zero-clock stamping; 1 absorbed-snapshot test updated); web build + **167 tests**; contrast **246/0/12** PASS; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS (desktop auto-formatted once, then clean); verify-version `0.1.39-preview` PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`); langpacks **100.0%/100.0%** (60 cases); ablation **+0.0** PASS; bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.015 ms**; mismatch next 137); `predict_bench` **640/210/0** (final rerun p50 **0.1563** / p95 **0.3234** / mean **0.1608 ms**; parallel-load run p50 0.3063 / p95 1.5161 / mean 0.4600 ms).
 - **Release prep/publication (v0.1.40-preview, version_code 140):** bumped manifests/locks and rebuilt 3-ABI Android core (`source_sha256=410f708c3f331407ea63cc54efb56817c5af4821baa8c6d6ba7a9eed3b4e014b`; arm64 `1d1e3c16...`, armeabi-v7a `e7731e28...`, x86_64 `68db55c4...`); post-bump gate: desktop **305/5 ignored**, web **167**, core **241/2 ignored**, Android JVM **33/0** + `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (debug APK **18,922,425 bytes** SHA-256 `134366D28D95E9941F5C77232E711823B372F72EF3D3CD02DBA7E07DC3BD2DF2`), verify-version PASS.
- **Limits:** live Google sign-in/consent, visible-folder inspection, two-device merge/conflict, revoked-token reconnect and disconnect races remain **Untested** with a real account (unit/static coverage only); a local build still cannot use the built-in OAuth client until rebuilt with `LEKHOK_GOOGLE_CLIENT_SECRET` (CI/release builds embed and verify it) — the Advanced custom-client path covers local/custom builds; tombstone clears accumulate as hashed keys in snapshots (bounded by removals, never plaintext words in local state); no compatibility row **Verified**; preview release unsigned/debug-signed unless secrets configured.

## 2027-01-01 - Floating bar rounded backdrop, Settings button and bar keyboard button removed (local + live)

- **Implemented (`desktop/web/styles.css`, `desktop/web/bar.html`, `desktop/src/bar.ts`, generated `desktop/web/bar.js`, `desktop/test/{floating-bar,keyboard-window,theme-coverage}.test.mjs`, docs):**
  - **Rounded unified background:** `.bar-backdrop` now uses `border-radius: 22px` while `.editor-card` keeps `border-radius: 18px` at its 4px inset, so the outer background and inner gradient card form concentric corners in both collapsed (200x40 backdrop / 192x32 card) and expanded (560x56 / 552x48) states instead of a rectangular backing behind a rounded card.
  - **Expanded Settings button:** added `barSettings` to the expanded `.bar-toolbar` before `barPower` (`title`/`aria-label` `Open Settings`); its click handler invokes the existing `desktop_open_settings` command with `{ section: "appearance" }` so Settings opens directly on Appearance without stealing focus.
  - **Keyboard button removed from bar:** removed `barKeyboard` markup/icon and its `keyboard_open` click handler from `bar.html`/`bar.ts`; **Lekhok Keyboard** remains available from the main toolbar **Keyboard** button and tray menu (main-window keyboard path unchanged).
  - **Tests/docs:** static tests assert the 22px/18px concentric radii, `barSettings` presence/label/command/behavior, absence of `barKeyboard` on the bar while the main keyboard remains; README/architecture/status/checklist/gaps/plan updated.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs, final quiet `predict_bench` serial):** desktop Rust **301 passed / 5 ignored**; web build + **167 tests**; contrast **246/0/12** PASS; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (quiet serial p50 **0.1447** / p95 **0.1832** / mean **0.1250 ms**; parallel-load run p50 0.3880 / p95 1.1619 / mean 0.4898 ms); bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.003** / p95 **0.006** / p99 **0.020 ms**; mismatch next 137, typos 0, grammar 0); langpacks **100.0%/100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/floating-bar-left-native-animation`, final clean debug exe **30,534,144 bytes** at 2027-01-01 23:35:18, no source seam):** **26/26 checks PASS** with real Win32 hover/click/drag + CDP + WinForms host: collapsed backdrop 200x40 `rgb(255,248,240)`/card 192x32 inset 4px with `22px`/`18px` concentric radii; expand intermediates `249..549` over **392 ms** with sync error **0.000890**, `leftHeld=true`, `bottomHeld=true`, final backdrop 560x56/card 552x48; collapse intermediates `495..195` over **495 ms** with sync error **0.000955**, `leftHeld=true`, `bottomHeld=true`, `nativeHeld=true`, final 200x40; expanded `barSettings` labelled `Open Settings` at `[475,12,32,32]` before power at `[513,12,32,32]`, click opened Settings directly on Appearance (`opened=true`, main visible); no `barKeyboard` control exists and static tests assert its removal; drag moved expanded bar `[583,632,560,56]` -> `[693,562,560,56]` keeping foreground, then collapsed to `[693,578,200,40]`; six themes, language label sync, show reset, focus/blur, caret toggle pressed state/focus preserved all passed; user appdata/settings restored SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`.
- **Real screen-frame pixel capture (`rectcap3`, analyzer `analyze-rounded3.mjs`):** static collapsed **41 frames** all outer corners transparent (background pixels `[12,12,12]`/`[11,11,11]`) with mid-edge ring `rgb(255,248,240)`, card inset 4px, no outside halo/shadow, collapsed card `[587,652,192,32]`; static expanded **24 frames** same corner/inset/no-halo checks pass, expanded card `[587,636,552,48]`. One transient collapse-boundary frame (`frame 58`, 1992 ms) showed old bottom-corner antialias `[180,175,169]` for a single frame (same DWM/WebView2 native-collapse boundary artifact observed earlier), not persistent.
- **Limits:** CSS 460 ms shared-timeline animation (reduced motion disables transitions); native window resizes at animation start/end only (one transient collapse-boundary capture frame possible); live sync measured via DOM progress samples plus screen-frame pixel capture rather than continuous video; rounded backdrop is 22px concentric with the 18px card at 4px inset; bar keyboard button intentionally removed (main toolbar/tray entry remains); transient state resets on show; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 - Floating bar left/bottom anchored with shadowless native window and synchronized border (local + live)

- **Implemented (`desktop/src-tauri/src/main.rs`, `desktop/web/styles.css`, generated `desktop/web/{bar,compose,keyboard,main}.js`, `desktop/test/{floating-bar,theme-coverage}.test.mjs`, docs):**
  - **Left/bottom anchored growth:** `bar_target_rect` now keeps `x = old_x` and anchors `y = old_y + old_h - height` (rightward/upward expansion, leftward/downward collapse, work-area clamped, DPI/insets aware); `desktop_start_drag` calls `resize_bar_window(&window, true)` before `start_dragging` so pointer drags start from full expanded bounds lying entirely inside the window. CSS `.bar-backdrop` uses `left: 0; bottom: 0` and `.editor-card` uses `left: 4px; bottom: 4px` (removed `left: 50%; transform: translateX(-50%)`); `.bar-collapsed`/`.bar-actions` are start-aligned (`width: 190px` / `width: 550px; height: 32px`) so toolbar and label stay anchored to the fixed left edge.
  - **Border/shadow lag fixed:** `ensure_bar_window` now sets `.shadow(false)` alongside `.decorations(false)` and `.transparent(true)`. Without it Windows drew a DWM border/shadow around the native outer rect (216x49 collapsed / 576x65 expanded) that stayed expanded through CSS collapse and snapped at native collapse, which is what trailed the painted backdrop/card and looked like a lagging border. The frameless shadowless window now has outer == client rect (200x40 / 560x56 at 100% DPI), so the rectangular `.bar-backdrop`, rounded `.editor-card` gradient fill/border and toolbar opacity all finish on the shared 460 ms timeline with no OS border/shadow behind them.
  - **Docs:** README/architecture/status/checklist/gaps/plan updated for left/bottom anchoring, shadowless window, pre-drag resize and synchronized border.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; final serial bench checks):** desktop Rust **301 passed / 5 ignored**; web build + **166 tests** (static assertions updated for left-anchored backdrop/card, no `translateX(-50%)`, start-aligned label/toolbar, `.decorations(false) .shadow(false) .transparent(true)`); contrast **246/0/12** PASS; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (serial p50 **0.1433** / p95 **0.1756** / mean **0.1248 ms**); bench **10+1** + `--check` PASS (serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/floating-bar-left-native-animation`, final clean debug exe **30,534,144 bytes** at 2027-01-01 23:18:06, no source seam):** **22/22 checks PASS** with real Win32 hover/click/drag + CDP + WinForms host: collapsed rect equals client 200x40, backdrop 200x40 at `rgb(255, 248, 240)`, card 192x32 at 4px inset, transparent html/body; expand intermediates `249..549` over **400 ms** with sync error **0.000911** and `leftHeld=true`, final 560x56; collapse intermediates `495..195` over **491 ms** with sync error **0.000955**, `leftHeld=true` and `nativeHeld=true`, final 200x40; left drag from expanded 560x56 kept foreground and collapsed keeping left edge and bottom; six themes, language label, show reset, focus/blur, caret pressed state/focus preservation all passed; user appdata/settings restored SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`.
- **Real screen-frame pixel capture (Win32 `FrameCapLog` + solid backdrop, 110 frames at ~31 ms, capture region around the live bar):** backdrop exact color bbox showed left and bottom fixed and width/height animating 200x40 -> 560x56 -> 200x40; card bbox stayed exactly 4px inset on every size-changing frame; exact `--bar-line` border color count stayed a single constant per state (328 collapsed / 1056 expanded) with no border-color lag; the DWM shadow/border outside the painted bbox is gone after `.shadow(false)`; live `bar-rect-capture3` passed cleanly from a dragged position too. One capture frame at the native collapse snap showed the window clipped to the new 200x24 bounds for ~31 ms before repaint (same one-frame DWM/WebView2 resize boundary previously observed, not a persistent border lag); user confirmed the live animation now works.
- **Limits:** CSS 460 ms shared-timeline animation (reduced motion disables transitions); native window resizes at animation start/end only (single-frame capture boundary at the native collapse snap possible); live sync measured via DOM progress samples plus screen-frame pixel capture rather than continuous video; rectangular backdrop intentionally retained per user request and painted by `.bar-backdrop`; transient state resets on show; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 - Floating bar rectangular backdrop synchronized with front card (local + live)

- **Implemented (`desktop/web/{bar.html,styles.css}`, generated `desktop/web/bar.js`, `desktop/test/{floating-bar,theme-coverage}.test.mjs`, docs):**
  - **Root transparent + animated backdrop:** added `html:has(body[data-window="bar"]) { background: transparent; }` so the opaque `<html>` rectangle no longer follows the native window; added `.bar-backdrop` fixed bottom-center (`background: var(--bg)`, 200x40 collapsed -> 560x56 expanded) behind the rounded `.editor-card` (192x32 -> 552x48, 4px inset, z-index 1 vs 0), both using the same `--bar-anim-duration: 460ms` / `--bar-anim-ease` timeline. The rectangular back part now resizes frame-for-frame with the front rounded card/background, toolbar and label opacity; `bar-resetting` and reduced-motion rules include the backdrop.
  - **Docs:** README/architecture/status/checklist/gaps/plan updated to describe the synchronized rectangular backdrop.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; final clean build serial):** desktop Rust **301 passed / 5 ignored**; web build + **166 tests** (static backdrop/root transparency/timeline assertions updated); contrast **246/0/12** PASS; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (final serial p50 **0.1436** / p95 **0.2033** / mean **0.1282 ms**); bench **10+1** + `--check` PASS (final serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.008 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/floating-bar-sync-backdrop`, final clean debug exe **30,534,144 bytes** at 2027-01-01 21:49:07, no source seam):** **22/22 checks PASS** with real Win32 hover/click/drag + CDP + WinForms host: collapsed state has transparent html/body, rectangular backdrop 200x40 at `rgb(255, 248, 240)` and rounded card 192x32 inset 4px; expand card intermediates over **467 ms** with normalized sync error including backdrop progress **0.0000396** (undriven back/front offsets stay matched), final backdrop 560x56/card 552x48/560x56 viewport; collapse intermediates over **718 ms** with sync error **0.0000331** including backdrop progress and `nativeHeld=true` (native window held 560x56 until both finished then shrank to 200x40); controls/drag/caret/theme/language/show reset/focus checks passed; settings restored SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`.
- **Limits:** CSS 460 ms shared-timeline animation (reduced motion disables transitions); native window resizes at animation start/end only; live sync measured via DOM card/backdrop progress samples rather than video frames; rectangular backdrop intentionally retained per user request and painted by `.bar-backdrop`; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 - Floating bar collapse/expand front/background synchronization (local + live)

- **Implemented (`desktop/web/styles.css`, `desktop/src/bar.ts`, generated `desktop/web/bar.js`, `desktop/test/{floating-bar,theme-coverage}.test.mjs`, docs):**
  - **Shared animation timeline:** defined `--bar-anim-duration: 460ms` and `--bar-anim-ease: cubic-bezier(0.22, 1, 0.36, 1)` on `body[data-window="bar"]` and applied the exact same duration/easing to card width/height, `.bar-actions` opacity/visibility and `.bar-collapsed` opacity/visibility. Removed the earlier shorter 120/160/240 ms content fades/delays so toolbar, label and gradient background progress and finish together in both directions.
  - **No delayed background snap:** replaced the card's outer `box-shadow` (which could be clipped/snapped when the transparent window shrunk) with inset highlights/border; native window collapse is triggered by the card's `transitionend` (property `width`) through `finishNativeCollapse` with a 480 ms fallback and reduced-motion 0 ms path, so the native shrink happens only after the card is fully collapsed and invisible. Native window stays expanded until the card completes. Added `bar-resetting` class to disable transitions during `lekhok-bar-shown` reset so re-show is instantly collapsed.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; final clean build serial):** desktop Rust **301 passed / 5 ignored**; web build + **166 tests** (updated static sync/timeline assertions); contrast **246/0/12** PASS; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (final serial p50 **0.1477** / p95 **0.1975** / mean **0.1296 ms**); bench **10+1** + `--check` PASS (final serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/floating-bar-sync-collapse`, final clean debug exe **30,534,144 bytes** at 2027-01-01 21:27:11, no source seam):** **22/22 checks PASS** with real Win32 hover/click/drag + CDP + WinForms host: expand card intermediates `301,387,448,488,502,522,535,542,547` over **476 ms** with normalized front-vs-background sync error **0.00003**, final 552x48 card / 560x56 viewport; collapse card intermediates `495,397,324,274,256,231,209,202,197` over **705 ms** with sync error **0.000035**; native window remained 560x56 through the whole collapse animation (`nativeHeld=true`) and shrank to 200x40 only after the card finished; controls/drag grip/caret toggle/theme gradients/language label/show reset/focus-blur/drag checks all passed; settings restored SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`.
- **Limits:** CSS 460 ms shared-timeline animation (reduced motion disables transitions); native window resizes at animation start/end only (after card finish on collapse); live sync measured via DOM card width vs toolbar/label opacity progress per frame sample rather than video; transient state resets on show; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 - Floating bar slow smooth animation and left-side drag grip (local + live)

- **Implemented (`desktop/web/{bar.html,styles.css}`, `desktop/src/bar.ts`, generated `desktop/web/bar.js`, `desktop/src-tauri/src/main.rs`, `desktop/test/{floating-bar,theme-coverage}.test.mjs`, docs):**
  - **CSS-first slow smooth expansion/collapse:** replaced per-frame native window tweening with a fixed bottom-centered card (192x32 collapsed -> 552x48 expanded) using 420 ms cubic-bezier width/height transitions and opacity crossfades inside a stable transparent native window. The native `lekhok-bar` window grows immediately to 560x56 logical client (576x65 outer at 100% DPI) on hover and shrinks 450 ms after collapse starts (after the card finishes shrinking), so the card stays visually anchored and never jitters. `.bar-actions` is a fixed 550 px centered strip so toolbar buttons/select do not reflow during animation; `pointermove` now also re-arms hover after hide/show stale pointer state.
  - **Left-side drag grip button:** added `barDragHandle` (`class="bar-icon bar-drag"`, six-dot grip icon, `Drag floating bar` tooltip/aria-label) at the left edge of the expanded toolbar; `wireDragHandles` allows pointerdown on `#barDragHandle` (and empty toolbar/context) to call `desktop_start_drag`, stops bubbling, and keeps the bar expanded/styled while dragging. Expanded toolbar width increased to 560x56 client to fit the grip; all existing controls preserved.
  - **Geometry/docs:** `bar_target_rect`/`resize_bar_window` remain bottom-center anchored, DPI/frame-inset/work-area clamped, with async `desktop_set_bar_expanded` instant resize (no native per-frame tween); README/architecture/status/checklist/gaps/plan updated.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; final clean build serial):** desktop Rust **301 passed / 5 ignored** (geometry expectations updated for 560px expanded width; native tween test removed with CSS animation); web build + **166 tests** (+1 static animation/left-drag test; theme gradient/layout test updated); core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (final serial p50 **0.1419** / p95 **0.1776** / mean **0.1227 ms**); bench **10+1** + `--check` PASS (final serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.008 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **246/0/12** PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/floating-bar-animation-drag`, final clean debug exe **30,534,144 bytes** at 2027-01-01 21:11:58, no source seam used):** **22/22 checks PASS** with real Win32 mouse hover/click/drag + CDP + WinForms host: compressed pill starts at 200x40 client / 216x49 outer showing only layout name; hover expands smoothly through intermediate card widths (`311,401,461,482,512,530,540,546,549`) over **441 ms** to final 552x48 card / 560x56 viewport / 576x65 outer; all controls including left `barDragHandle` visible with no clipping/overflow and target foreground preserved; pointer leave collapses smoothly through intermediate card widths over **720 ms** to 192x32 card / 200x40 viewport; six distinct theme gradients; language label sync/restore; tray->full show resets collapsed; focus/blur expand/collapse; real caret button click opens/closes panel with pressed state and target focus/text unchanged; left grip cursor `grab`, real mouse drag moved expanded window from `[395,623,576,65]` to `[525,553,576,65]` while staying expanded and keeping target foreground; drag then pointer leave collapsed cleanly. Appdata/settings restored to backup SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`.
- **Limits:** animation is CSS width/height/fade (420 ms card, native window resizes at start/end, not per frame) with reduced-motion CSS disabling transitions; live test measured intermediate card widths and total duration rather than video frames; collapsed/expanded state is transient and resets on show; OS drag-while-expanded moved the window live but drag inertia/DPI scaling at 150% not re-measured; live voice audio not tested; B.2/B.3 expire 2027-06-30; Android has no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 - Floating bar gradient collapse-on-show and hover-expand toolbar with caret panel toggle (local + live)

- **Implemented (`desktop/web/bar.html`, `desktop/web/styles.css`, `desktop/src/bar.ts`, generated `desktop/web/bar.js`, `desktop/src-tauri/src/{main.rs,assist.rs}`, `desktop/test/{floating-bar,theme-coverage}.test.mjs`, `scripts/contrast-audit.mjs`, docs):**
  - **Collapsed layout pill + gradient:** the translucent `lekhok-bar` window starts each show collapsed at 200x40 logical client size (216x49 outer at 100% DPI) showing only the current layout name (`barLayoutName` from Auto / English / বাংলা board picker). Each of the six themes defines `--bar-grad-1..3` stops; the card renders a 135-degree gradient with theme-token controls, and contrast audit pairs were added for bar text, focus ring and status dots against every gradient stop (174 -> 246 pairs, 0 below, 12 manual review).
  - **Hover/focus expand + native window sizing:** `bar.ts` expands on pointer hover/focus after 100 ms and collapses after 220 ms pointer leave, with drag/select/user-interaction guards, Escape collapse, and `lekhok-bar-shown` resetting to collapsed and clearing `userInteracted` so browser auto-focus cannot expand on show. New async `desktop_set_bar_expanded` command resizes the native window around the same bottom-center point via `bar_target_rect` (pure unit-tested geometry with DPI scale, native frame insets, work-area clamping) and Win32 `SetWindowPos` (no main-thread deadlock, no focus activation); expanded client size is 512x56 (528x65 outer at 100% DPI) showing mic, inline voice status, language select, keyboard button, caret panel toggle, context status and power button. `show_bar_window` resets to collapsed before showing.
  - **Caret action panel toggle button:** expanded toolbar adds `barCaretMenu` (`title`/`aria-label` `Toggle caret action panel`, `aria-pressed`) calling async `desktop_toggle_caret_menu`, which delegates to `assist::toggle_caret_menu` with the same eligibility/privacy/sensitive-field/read-only gates as `Ctrl+Shift+Space` and the caret icon. `assist::caret_menu_visible` + `desktop_caret_menu_visible` and `lekhok-caret-menu-visibility` events (emitted from caret menu show/hide/restore) keep the button's accent pressed state and `Close caret action panel` tooltip synced; status polling also refreshes it. Collapsed view still shows only the layout name.
  - **Docs:** README (UC-17 flow, themes, floating-bar section), architecture (window geometry, hover/focus flow, gradient tokens, caret command/events), status/checklist/gaps/plan updated.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; final clean build serial):** desktop Rust **301 passed / 5 ignored** (+1 `bar_target_rect` geometry/DPI/inset/clamp test); web build + **165 tests** (+2 floating-bar hover/caret tests and +1 theme gradient/layout test; updated bar-select/theme tests); core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (final serial p50 **0.1411** / p95 **0.1762** / mean **0.1221 ms**); bench **10+1** + `--check` PASS (final serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **246/0/12** PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/floating-bar-hover-gradient`, clean debug exe **30,534,144 bytes** at 2027-01-01 20:49:40, no source seam used):** **18/18 checks PASS** against real Win32 mouse hover/click + CDP page state + isolated WinForms host: initial visible bar collapsed at outer 216x49 / viewport 200x40 showing only `Auto` layout label on a linear-gradient pill with all controls hidden; real cursor hover expanded native window to outer 528x65 / viewport 512x56 with mic/select/keyboard/caret/context/power visible, toolbar and controls inside viewport with no clipping and target host still foreground; real pointer leave collapsed back to 216x49 pill; six theme computed gradients all distinct; selecting English updated collapsed label to `English` and restoring Auto restored label; tray->full show reset expanded bar to collapsed layout-name pill; keyboard focus expansion/blur collapse passed; real click on caret button opened `Lekhok actions` panel, set `aria-pressed=true`/`Close caret action panel`, kept target host foreground and host text unchanged; second real click closed panel and restored unpressed tooltip; pointer leave collapsed bar. User appdata/settings restored to pre-test backup (settings SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`).
- **Limits:** floating-bar collapsed/expanded state is transient (not persisted) and resets on each show; actual OS drag-while-expanded and live microphone audio were not part of this live run (drag/voice paths preserved and static/unit covered); hover requires a mouse pointer (keyboard focus expansion is supported when the bar receives focus); B.2/B.3 expire 2027-06-30; Android has no floating bar/compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme full app matrix remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 - Numbered compose chips accept by pressing 1-4 (local + live)

- **Implemented (`desktop/src-tauri/src/{compose_overlay.rs,compose_suggest.rs,keyboard_input.rs,shortcuts.rs}`, `desktop/src/compose.ts`, `desktop/web/compose.html`, generated `desktop/web/compose.js`, tests, docs):**
  - **Numbered chips + payload:** visible chips stay capped at 4 and `compose_overlay.rs::payload_for` now emits a 1-based `number` per chip; `compose_height` adds the 2-char number-prefix width to its conservative wrap estimate. `compose.ts` renders `.compose-chip-number` before the source label and exact text via `textContent` (fallback `index+1` when payload number is absent/invalid), with `.compose-chip-number` theme-token styling in `compose.html` (tabular numerals, accent color); overlay remains visual, click-through, with no focusable controls, storage or network. `shortcuts.rs` keeps `compose.accept_chip` editable (default Shift+Space) and updates its description to mention number keys 1-4.
  - **Hook acceptance:** `compose_suggest.rs` adds `numbered_text_for(preview, number)` sharing `chip_text_for` with `selected_text_for`; it returns exact chip text for the 1-based index only when the preview matches (stale chips rejected) and never changes the selection. `keyboard_input.rs` adds `compose_number_slot` for plain unmodified `ComposeKey::Char('1'..='4')`; after the configured compose-accept chord and modifier shortcut pass-through, a non-empty word with no AltGr/altgr latch and a matching numbered chip commits that chip's exact text plus trailing space via the existing clear/preview-clear/SendText path, independent of the highlight. Digits without a matching chip (out-of-range, stale, empty word) and Shift/Ctrl/Alt/AltGr digits keep normal typing/shortcut behavior; plain Space stays raw preview and the editable accept shortcut still targets the selected chip.
  - **Docs:** `docs/POLICY.md` §2/§3.5/§6/B.2/B.3 now describe numbered chips 1-4 and selection-independent number-key acceptance while preserving plain-Space raw preview, editable accept shortcut and privacy/no-persistence rules; README/architecture/status/checklist/gaps/plan updated.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; final clean build serial):** desktop Rust **300 passed / 5 ignored** (+2 tests: numbered lookup ignores selection/stale previews; number keys accept numbered chip independent of selection with out-of-range/stale/Shift/Ctrl/Alt/AltGr/empty-word fallbacks); web build + **162 tests** (updated compose-overlay static assertions); core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (final serial p50 **0.1470** / p95 **0.2282** / mean **0.1478 ms**; parallel-load p50 0.2103 / p95 0.6287 / mean 0.2760 ms); bench **10+1** + `--check` PASS (final serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/compose-numbered-chips`, final clean debug exe **30,508,032 bytes** at 2027-01-01 19:30:48):** development live seam (temporary non-committed injected-key acceptance) **47/47 checks PASS** against two isolated WinForms hosts: all prior local continuation/completion/arrows/plain-Space/Shift+Space/Backspace/Escape/Avro/target-switch and editable-shortcut checks; payload chips carry `number` 1..N and DOM renders `.compose-chip-number` first with numbers 1..2 before `Local` and exact chip text; physical `2` accepted chip 2 (`computers `) while chip 1 was selected; after ArrowRight selected chip 2, physical `1` accepted chip 1 (`computer `); physical `5` with only two chips was not accepted (compose preview stayed `comput5`, host unchanged, Escape left host unchanged); after Settings UI rebound compose-accept to Ctrl+Alt+Y, numbered chips stayed numbered and physical `2` still accepted chip 2; explicit Bengali chips numbered and Shift+Space committed exact chip text; old Shift+Space raw and custom Ctrl+Alt+Y selected-chip commit passed; final clean source/exe verified free of seam markers; appdata restored to pre-test backup (settings SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`).
- **Limits:** numbers 1-4 are fixed built-in keys (not rebindable in Keyboard shortcuts); plain 1-4 are consumed for chip acceptance while a matching chip is visible (digits beyond the visible chip count, modified/AltGr digits, stale chips and empty words keep normal behavior); AI remote completion not live-asserted (endpoint absent; gating/stale/cancel/ordering unit/static covered); overlay visual/click-through with no focusable screen-reader controls; real hardware physical-key check remains manual (`LLKHF_INJECTED` ignored); B.2/B.3 expire 2027-06-30; Android has no compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 - Compose-accept shortcut is editable in Keyboard shortcuts (local + live)

- **Implemented (`desktop/src-tauri/src/{keyboard_input.rs,shortcuts.rs}`, `desktop/src/main.ts`, generated `desktop/web/main.js`, tests, docs):**
  - **Editable shortcut + live hook binding:** `compose.accept_chip` is now `editable: true` with an enabled **Edit** button in Settings → Keyboard shortcuts under **Compose overlay** (default `Shift+Space`). `keyboard_input.rs` parses the canonical chord, stores it in memory-only `COMPOSE_ACCEPT` state and matches configured modifiers/main key before shortcut pass-through; `shortcuts::apply_shortcuts` calls `keyboard_input::bind_compose_accept` after normalization/save so the native hook follows the saved chord immediately. Supported main keys include letters/digits/punctuation scan positions, Space/Enter/Tab/Backspace/Esc, arrows, Home/End/PageUp/PageDown/Insert/Delete and F1–F12; new navigation/function `ComposeKey` variants pass through as navigation when not bound to the compose action.
  - **Validation/behavior:** plain Space remains reserved for raw preview and cannot be assigned to compose-accept (blocked in both frontend recorder validation and backend normalization); `none`/missing chord is rejected for editable compose shortcut; invalid stored chords fail closed to `Shift+Space` in the hook. Default/unbound behavior keeps plain Space raw preview, configured shortcut accepts selected chip exact text + trailing space or falls back to raw preview when no chip is current, empty-word pass-through and arrows/Enter/Tab/Backspace/Escape/target/gate/layout/hide/cap behavior remain unchanged. Fixed-row handling remains available in catalog code but compose row is editable and conflict-checked like other actions (compose scope overlaps for conflicts).
  - **Docs:** `docs/POLICY.md` §2/§3.5/§6/B.2/B.3 now describe the editable compose-accept shortcut (default Shift+Space, plain Space reserved, hook updates on save); README/architecture/status/checklist/gaps/plan updated.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; final clean build serial):** desktop Rust **298 passed / 5 ignored** (+3 tests: editable compose shortcut catalog/validation; configurable hook binding with old-chord raw behavior and F2 fallback; existing Shift+Space tests); web build + **162 tests** (updated shortcut/catalog/compose static assertions); core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (final serial p50 **0.1474** / p95 **0.2777** / mean **0.1399 ms**; parallel-load p50 0.2253 / p95 0.4373 / mean 0.2398 ms); bench **10+1** + `--check` PASS (final serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/editable-compose-shortcut`, final clean debug exe **30,505,472 bytes** at 2027-01-01 18:08:24):** development live seam (temporary non-committed injected-key acceptance) **38/38 checks PASS** against two isolated WinForms hosts: all prior local continuation/completion/arrows/plain-Space/Shift+Space/Backspace/Escape/explicit Avro/target-switch checks; shortcut catalog row `compose.accept_chip` editable true default `Shift+Space` active under Compose overlay count 1; Settings table row enabled **Edit** button; opening editor, pressing plain Space showed blocked warning `"Plain Space is reserved for the raw compose preview. Add a modifier or choose another key."` with Save disabled; recording **Ctrl+Alt+Y** and clicking Save persisted `ctrl+alt+y` (`Ctrl+Alt+Y`) with default still `Shift+Space` and Edit enabled; physical old **Shift+Space** then committed raw preview (no chip); physical **Ctrl+Alt+Y** accepted the visibly selected chip exact text plus trailing space; final clean source/exe verified free of seam markers; appdata restored to pre-test backup (settings SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`).
- **Limits:** plain Space and `none` cannot be assigned to compose-accept; compose-accept is one chord (not multi-key sequences); AI remote completion not live-asserted (endpoint absent; gating/stale/cancel/ordering unit/static covered); overlay visual/click-through with no focusable screen-reader controls; real hardware physical-key check remains manual (`LLKHF_INJECTED` ignored); B.2/B.3 expire 2027-06-30; Android has no compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 - Compose chip acceptance is Shift+Space with fixed shortcut-list entry (local + live)

- **Implemented (`desktop/src-tauri/src/keyboard_input.rs`, `desktop/src-tauri/src/shortcuts.rs`, `desktop/src/main.ts`, generated `desktop/web/main.js`, tests, docs):**
  - **Input change:** `keyboard_input.rs` now keeps plain `Space` on the existing raw-preview commit path even while suggestion chips are visible; `Shift+Space` accepts the visibly selected chip’s exact full text plus trailing space (or falls back to the raw preview when no chip is selected/current). Left/Right cycling, Enter/Tab raw preview, Backspace/Escape/target/gate/layout/hide/cap clear behavior and the no-model/no-UIA hook path are unchanged.
  - **Shortcut list:** added a fixed, non-editable `compose.accept_chip` catalog entry under the new **Compose overlay** category (`label: Accept selected compose chip`, `binding: shift+space`, description explains plain Space keeps raw preview). Backend normalization pins fixed rows to their default, gives fixed rows conflict priority, disables conflicting editable actions with a warning and refuses/retargets stored tampering; frontend renders fixed rows with a disabled **Fixed** button, blocks assigning their chord to another action (no Force override), and treats `compose` scope as reserved for conflicts. The row is searchable/filterable in Settings → Keyboard shortcuts and exposes `Shift+Space` binding/default.
  - **Docs:** `docs/POLICY.md` §2/§3.5/§6/B.2/B.3 now state Shift+Space accepts the visibly selected chip while plain Space keeps the raw-preview commit and the fixed binding is listed in Keyboard shortcuts; README/architecture/status/checklist/gaps/plan updated.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; final clean build serial):** desktop Rust **297 passed / 5 ignored** (+2 tests: fixed shortcut catalog/conflict behavior and Shift+Space raw fallback); web build + **162 tests** (shortcut catalog and compose-overlay assertions updated); core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (serial p50 **0.1668** / p95 **0.4013** / mean **0.1957 ms**; parallel-load run p50 0.3131 / p95 0.9459 / mean 0.4213 ms); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.008** / p99 **0.022 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/compose-chip-shift-space`, final clean debug exe **30,496,256 bytes** at 2027-01-01 18:34:19):** development live seam (temporary non-committed injected-key acceptance) **32/32 checks PASS** against two isolated WinForms hosts: Auto hidden-local continuation `with local` from context `both ` shown local-first/selected/DOM exact/card 64px/foreground held; **plain Space committed raw `both with ` (not chip)** and cleared payload; completion `computer`/`computers` for `comput` with ArrowRight/Left cycle and DOM highlight; **physical Shift+Space committed cycled `computers `** (not raw preview); `progr` Backspace `prog` recompute; Escape cancel no commit; explicit Avro `বাংল` completions `বাংলাদেশ`/`বাংলাদেশের` and **Shift+Space committed exact `বাংলাদেশ `**; target switch cleared overlay/chips with no stale commit and host B untouched; shortcut catalog returned fixed `compose.accept_chip` (`Shift+Space`, editable false, active, Compose overlay count 1) and Settings table rendered disabled **Fixed** row with label/description/scope/binding. Final clean source/exe verified free of seam markers; user appdata/settings restored to pre-test backup (settings SHA-256 `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`).
- **Limits:** Shift+Space acceptance is fixed/read-only in the shortcut list (not rebindable); the overlay remains visual/click-through with no focusable screen-reader controls; AI remote completion not live-asserted (endpoint absent; gating/stale/cancel/ordering unit/static covered); real hardware physical-key check remains manual (`LLKHF_INJECTED` ignored); B.2/B.3 expire 2027-06-30; Android has no compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 - Compose overlay local-first suggestion chips with Space acceptance (local + live)

- **Implemented (`desktop/src-tauri/src/{compose_suggest.rs new,compose_overlay.rs,assist.rs,keyboard_input.rs,main.rs}`, `desktop/src/compose.ts`, `desktop/web/compose.html`, generated `desktop/web/compose.js`, `desktop/test/compose-overlay.test.mjs`, docs):**
  - **Local-first chips:** new `compose_suggest.rs` owns an in-memory chip state and two off-hook latest-wins workers (`lekhok-compose-suggest`, `lekhok-compose-ai`). Local Tier 0 chips render immediately with fixed bounds (max 3 local, 4 total, 64 chars / 5 words each): word completions from shared `Engine::predict` plus installed/shared local dictionary prefix completion when the composed word is not valid, then next-word/continuation chips from the engine's next-word pass. Ranking reuses `assist::compose_field_context` (same privacy-gated `read_focused_field` path, cached once per compose word; preview-only fallback, no extra field read); a suffix starting inside a word suppresses chips to prevent mid-word corruption. No logging, learning or persistence of preview/chips.
  - **Gated AI continuation:** optional AI chip is appended after local primary only when `assist::compose_ai_enabled` (Write-anywhere + AI opt-in, not incognito, no explicit AI active), after `compose_ai_delay` quiet pause (longer cold local pack) and `compose_ai_min_interval`; `assist::compose_ai_suggestion` re-checks target/foreground/privacy/secret-prose gates, uses existing bounded `run_ai` with timeout/cancellation, and accepts only a pure continuation of the exact typed base (`compose_ai_chip_from_answer` rejects corrections/rewrites). Every preview change invalidates revision and cancels stale work; the hook thread never calls a model or UIA.
  - **Preview/commit and input contract:** `keyboard_input.rs` treats Left/Right as chip cycling while alternatives are visible, keeps Enter/Tab on the raw-preview commit, and makes Space accept the visibly selected chip's exact full text plus trailing space (otherwise the existing raw preview). Backspace recomputes chips, Escape/target/gate/layout/hide/cap clear them. `compose_overlay.rs` carries exact chip text/source/selected state in the payload, grows/clamps the overlay height for wrapped chips, and keeps chips click-through/visual only. The page renders chips via `textContent` with selected/source styling, no focusable controls, no storage/network/logging. Editor and on-screen keyboard previews are unchanged; compose chips are overlay-only.
  - **Policy/docs:** `docs/POLICY.md` §2, §3.5/§3.9, §6, B.2/B.3 now record local-first compose chips, bounded focus-context reuse with preview-only fallback/no extra field read, immediate local Tier 0 vs opt-in/paused/stale-guarded off-thread AI, no logging/learning/persistence, visual click-through chips, and exact Space-selected chip commit; README/architecture/status/checklist/gaps/plan updated.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; final clean build serial):** desktop Rust **295 passed / 5 ignored** (+10 compose chip/overlay prompt/selection/privacy tests); web build + **162 tests** (+2 compose-overlay static chip/AI/policy tests); core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (p50 **0.1541** / p95 **0.3285** / mean **0.1620 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (unchanged core/artifacts; APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/compose-suggestion-chips`, final clean debug exe **30,493,184 bytes** at 2027-01-01 17:59:31):** development live seam (temporary non-committed injected-key acceptance) **29/29 checks PASS** against two isolated WinForms hosts: Auto hook local continuation chip `with local` from seeded context `both ` (local first/selected, DOM exact text/selected/source, overlay card grew 64px, foreground stayed host, Space committed exact `both with local `, payload cleared); local completion chips `computer`/`computers` for `comput` with DOM selected highlight, ArrowRight/Left cycle without clearing word, Space committed cycled `computers ` (not raw preview); `progr` chips and Backspace recompute to `prog`; Escape cancelled with host unchanged; explicit Avro preview `বাংল` produced local completion chips `বাংলাদেশ`/`বাংলাদেশের`, DOM selected, Space committed exact `বাংলাদেশ `; target switch cleared overlay/chips without stale commit and host B untouched; no focusable controls in overlay. AI network/remote call was not asserted live (localhost endpoint absent); AI gating/stale/cancel/ordering covered by unit/static tests. Final clean source/exe verified free of seam markers; user appdata/settings restored to pre-test backup (settings SHA-256 `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`).
- **Limits:** chip text is bounded to 64 chars/5 words and the overlay is visual/click-through with no screen-reader focusable controls; local-dictionary completion follows the existing valid-word skip rule; AI chips depend on the configured endpoint (no live authenticated AI pass in this run) and are not offered in incognito/explicit-AI/disabled contexts; AI chip selection is possible when it is the only chip after the pause; real hardware physical-key check remains manual (`LLKHF_INJECTED` ignored); B.2/B.3 expire 2027-06-30; Android has no compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme visual switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 - Merge automatic layout detection into Auto (local + live)

- **Implemented:** removed the separate `auto_layout` settings field, Settings checkbox (`autoLayoutEnabled`), floating-bar `Auto layout` option, `lekhok-auto-layout` event, `apply_auto_layout` command path and duplicated keyboard label. **Auto** is now the single automatic mode: `suggestionLanguage: "auto"` maps to `KeyboardLayout::Auto` in `keyboard_input::from_settings` and `sync_keyboard_input_layout`, the editor/on-screen keyboard use `desktop_auto_layout`, and the temporary hook/detector runs only while Auto is selected and a Lekhok surface is visible. Default remains English (Auto is explicit); explicit English and বাংলা boards override Auto and release its hook; legacy `autoLayout` fields in settings/backups are ignored and stripped on save, while saved `"auto"` profiles use Auto. Removed the phonetic-fix chip for Auto, kept the 256-stroke bound, exact preview→commit contract, AltGr tap/hold, punctuation literal preview, pending-preview flush and on-screen reset-echo fix. Editor/bar/overlay/keyboard badges show `Auto`, `Auto · Board` or `Auto? Board`; floating bar/Settings/keyboard selectors now expose only Auto, English and বাংলা (with Avro/UniBijoy/UniBijoy Old).
- **Policy/docs:** B.3 renamed to **Temporary Auto-mode hook and visible layout detection** with owner approval for the Auto merge and the scope/default text updated; §2, §3 rule 9, §6 and Appendix A now describe Auto as the single automatic mode; README, architecture, status, checklist, gaps and plan updated.
- **Gate (2027-01-01, local; parallel jobs with separate target dirs; final clean build serial):** desktop Rust **285 passed / 5 ignored**; web build + **160 tests**; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (p50 **0.1823** / p95 **0.3731** / mean **0.2036 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.011** / p99 **0.106 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android core sync/privacy PASS and `:app:assembleDebug` PASS (unchanged core/artifacts; APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/merge-auto-layout-into-auto`, final clean debug exe **30,392,832 bytes** at 2027-01-01 16:54:45):** development live seam (temporary non-committed injected-key acceptance) **70/70 checks PASS**: bar `Auto` sets `suggestionLanguage: "auto"` with no `autoLayout` field and activates the hook; external hook previews/commits English `hello`, Avro `আমি`, UniBijoy `কি` (`Auto? UniBijoy`), Old `কো`, AltGr `উ` and literal `hello,` with bar/overlay badges and host unchanged before commit; Backspace/Escape and foreground stay; manual English override/re-select Auto; on-screen keyboard opens in Auto with `Auto` badge, previews/commits `কি`, explicit English/Auto buttons work; Settings shows Auto radio checked with no Auto layout toggle; editor rapid pending-Space flush `hello `, Avro real-Space `hello আমি `, UniBijoy preview/Escape, tapped AltGr `উ`/Escape and `Auto · English`/`Auto · Avro`/`Auto? UniBijoy`/`Auto · UniBijoy Old` badges. Final clean source/exe verified free of seam markers; final app PID 20632 has Auto selected (`suggestionLanguage: "auto"`, no `autoLayout` key in returned settings, hook active, badge `Auto`, bar options `auto/english/bengali:*`) and user settings restored from the user's current backup SHA-256 `A87D1C9FAD5DE34F39FE33965ABEA33649C2169691AC4FF27EA2707524F01CFA` (original `desktop-settings-user-current-3.json` backup remains unchanged SHA-256 `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`).
- **Limits:** no separate Auto layout UI remains; deterministic compact word lists can still leave unknown single words visibly `Auto?` or fail closed to English; 256-stroke cap auto-commits a segment; real physical-hardware key check manual (`LLKHF_INJECTED` ignored); Android has no Auto layout UI/IME mode (shared core only); B.3 expires 2027-06-30; Android device instrumented test not run; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 - Auto layout detection across English/Avro/UniBijoy/UniBijoy Old (local + live)

- **Implemented (`core/src/auto_layout.rs`, `core/src/lib.rs`, `desktop/src-tauri/src/{main,keyboard_input,compose_overlay,assist}.rs`, `desktop/src/{main,bar,keyboard,compose}.ts`, `desktop/web/{index,bar,keyboard,compose}.html`, `desktop/web/styles.css`, generated JS, `desktop/test/auto-layout.test.mjs`, docs):**
  - **Shared detector:** pure `lekhok_core::auto_layout` (`AutoLayoutState`, `AutoSnapshot`, `Board`, `Confidence`, `MAX_AUTO_STROKES = 256`) replays every physical `(base, shift, altgr)` stroke through English, Avro, UniBijoy and UniBijoy Old, scoring built-in local EN/BN word evidence, script/marker evidence, AltGr/Old marker, ambiguity and in-memory last-committed board/saved-board preference. It is deterministic and offline: no field text read, no network/model call, no logging/learning/persistence. `AutoSnapshot::badge()` returns `Auto · Board` or `Auto? Board`; short unknown tokens fail closed to English (`Auto? English`).
  - **Explicit opt-in:** `DesktopSettings.autoLayout` (serde default false; schema stays `4`, backups/restore include it), Settings checkbox with local/hook/privacy copy, floating-bar `Auto layout` picker, on-screen keyboard `Auto layout` button and dedicated board badge. Enabling forces plain Auto suggestions (`suggestionLanguage = "auto"`) while keeping existing explicit boards, plain Auto, English input and manual overrides unchanged; selecting English/Avro/UniBijoy/Old or a language radio disables Auto layout. `desktop_auto_layout` exposes the stateless evaluator to the editor and on-screen keyboard; editor (persistent `autoLayoutBadge`), bar (`barContext`), caret compose overlay (`composeBoard`) and keyboard (`keyboardBoard`) show the active board badge.
  - **Hook and preview contract:** policy includes the owner-approved time-bound exception B.3 (plus §2/§3.9/§6/Appendix A amendments). The temporary `WH_KEYBOARD_LL` hook runs only while Auto layout is explicitly selected and a visible Lekhok surface exists; it ignores injected events, keeps a bounded memory-only stroke state, passes shortcuts/own-app/sensitive-password/read-only/blocked/disabled targets through, re-checks the foreground/focus privacy gate before `SendInput`, clears on target/field/selection/gate/layout/hide/quit, and never logs/learns/persists content. Space/Enter/Tab commit exactly the visible preview plus delimiter/key; Backspace edits the buffer; Escape/navigation cancel; punctuation stays literal in preview; at the 256-stroke cap the visible preview is committed verbatim and a fresh segment starts. Right Alt works as AltGr in Auto/Old (tap one-shot latch, hold, auto-repeat ignored); AltGr selects the Old independent-vowel layer.
  - **Editor and on-screen UI:** Auto typing inserts a live preview through `desktop_auto_layout`; Space/Enter/Tab commit the visible preview (including a pending-preview flush before inserting the delimiter), Backspace edits, Escape removes the preview, navigation/click/blur clear session state without rewriting committed text, and right-Alt tap/hold applies AltGr. The editor and keyboard cap at 256 strokes; the on-screen keyboard ignores the empty `keyboard_physical_reset` echo while local composition is active (live-found race) and continues to mirror physical previews/board badges. The phonetic fix chip stays disabled in Auto layout.
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/auto-layout`, final clean debug exe **30,397,440 bytes** at 2027-01-01 16:29:12; user settings restored hash `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`):**
  - **Development live seam (temporary non-committed injected-key acceptance): 70/70 checks PASS** against an isolated WinForms host: hook Auto English `hello`, Avro `ami`, UniBijoy `dj` (`Auto? UniBijoy` ambiguity marker), UniBijoy Old `xj`, AltGr tap+s (`উ`), literal punctuation `hello,`, Backspace `hello`→`hell`, Escape cancel with host unchanged, exact preview→Space commit and overlay/bar board badge clearing, foreground stayed host; manual English override released hook and clearing `autoLayout`, bar Auto re-selected it; on-screen keyboard opened in Auto layout, showed `Auto layout`/`Auto? UniBijoy` badge, committed `কি `; keyboard English/Auto buttons overrode and restored; Settings checkbox true; editor rapid typing + pending Space flushed to `hello ` with `Auto · English` badge, Avro `ami` previewed `hello আমি`, real Space committed `hello আমি ` with `Auto · Avro` idle badge, UniBijoy `dj` previewed `কি` with `Auto? UniBijoy`, Escape canceled without rewriting committed text, tapped Right Alt+s previewed `উ` with `Auto · UniBijoy Old` and Escape restored. Final clean source/exe verified free of seam/debug markers.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; predict_bench/bench serially after):** desktop Rust **285 passed / 5 ignored**; web build + **160 tests**; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (p50 **0.1490** / p95 **0.3562** / mean **0.1514 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.009** / p99 **0.027 ms**; mismatch next 137); langpacks accuracy **100.0%** / coverage **100.0%** (60 cases); ablation delta **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android 3-ABI core rebuilt + sync/privacy PASS; `:app:testDebugUnitTest` **33 tests / 0 failures**, `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21; APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`); contrast pairs **174 / 0 below / 12 manual review**.
- **Limits:** deterministic local scorer uses built-in compact word evidence plus session/preferred board memory, so unknown single words may remain visibly ambiguous (`Auto?`) or fail closed to English; at 256 strokes a segment commits automatically before a new one begins; real physical-hardware key check remains manual (`LLKHF_INJECTED` ignored); Android has no Auto layout UI/IME mode (shared core only); B.3 expires 2027-06-30 and needs review before stable; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 – UniBijoy Old sign-first pre-base composition + original chart fix (local + live)

- **Implemented (`core/src/layout.rs`, `desktop/src-tauri/src/main.rs` tests, README/architecture/status/checklist/gaps/plan):**
  - **Root cause:** `layout::old::render_keystrokes`/`convert` appended mapped text in typing order and only applied tail repairs, so a pre-base sign typed before its consonant (e.g. `... u (জ) d (ি) Y (ছ) ...`) stayed attached to the previous consonant (`জিছ`) instead of binding to the following consonant (`জছি`), producing **খুজিছলাম** instead of **খুজছিলাম** in both the physical hook and the editor. Both paths share `desktop_bengali_render`/`layout::old`.
  - **Fix:** `layout::old` now replays through the shared sign-first `Composer` (with `ো`/`ৌ` emitted directly by old `x`/`X` treated as pre-base signs and `্ো`/`্ৌ` hasant conversion added); trailing signs still attach to the open cluster (`jd` → কি); classic behavior unchanged. Corrected the old four-layer chart to the original UniBijoy table: `q` = `ং`/`ঙ` (was swapped) and `\` = `ৱ`/`ৰ` (was classic `ৎ`/`ঃ`).
  - **Tests:** added old-chart layer assertions and sign-first pre-base/word tests (`dj`, `cj`, `Cj`, `xj`, `Xj`, `jx`, `HfVhfdn icWcY` → ভালবাসি হয়েছে, `JsudYVfm`/raw keys → খুজছিলাম); updated desktop render test old phrase keys and added the reported word. Core **231 passed / 2 ignored** (+1), mobile **174** (+1).
  - **Android artifacts:** rebuilt all three native core ABIs from the changed shared core (`scripts/build-android-core.ps1 -SkipBindings`), re-recorded `android/core-artifacts.json` (new source fingerprint and `.so` hashes), `check-android-core-sync.mjs` PASS, privacy PASS, Gradle `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/unibijoy-old-sign-composition`, final clean debug exe **30,324,736 bytes** at 2027-01-01 15:18:50; user settings restored hash `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`):**
  - **Development live seam (temporary non-committed injected-key acceptance): 12/12 checks PASS:** external hook UniBijoy Old sign-first reported word `JsudYVfm` previews and commits exactly `খুজছিলাম `; `q` → ং / Shift+q → ঙ; `\` → ৱ / Shift+\ → ৰ; `x` then `j` → কো; AltGr tap+s → উ; foreground stayed host. Lekhok editor keydown sequence through the same shared renderer produced exact `খুজছিলাম`. Final clean source/exe verified free of seam markers.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs):** desktop Rust **281 passed / 5 ignored**; web build + **155 tests**; core `--all-targets` **231 passed / 2 ignored**; mobile **174**; predict_bench **640/210/0** (serial p50 **0.1473** / p95 **0.2567** / mean **0.1631 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.003** / p95 **0.006** / p99 **0.035 ms**; mismatch next 137); langpacks accuracy **100.0%** / coverage **100.0%** (60 cases); ablation delta **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- **Limits:** real physical-hardware key check remains manual (`LLKHF_INJECTED` ignored); UniBijoy Old sign-first mid-word typing shares the classic pre-base binding rule (a trailing sign at word end still attaches to the open consonant; old `,,`-style Avro controls do not apply); Android instrumented device test not run (no device); B.2 expires 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 — Physical Bengali keystroke/composition precision audit (local + live)

- **Implemented (`desktop/src-tauri/src/keyboard_input.rs`, `desktop/src/keyboard.ts`, `desktop/src/main.ts`, generated `desktop/web/keyboard.js`, `desktop/web/main.js`, `desktop/test/keyboard-window.test.mjs`, docs):**
  - **Layout-independent physical keys:** `keyboard_input.rs` now classifies printable keys by US Set-1 scan-code positions (`US_SCAN_KEYS`, all 47 keys) instead of layout-dependent virtual-key codes, uses scan/extended key ids for swallow tracking, keeps the VK fallback only when scan code is 0, and ignores CapsLock (no layer change, no word clear).
  - **Single preview/commit renderer and Avro precision:** `preview_for` and commit use one `render_word`. Avro's word buffer now matches the shared `translit.rs` in-word controls: letters, digits, `+` hasant, apostrophe, backtick controls, `:` visarga, `^` chandrabindu and `$` taka (`du:kho` → দুঃখ, `$500` → ৳৫০০, backtick sequences for ৎ and একই); ordinary punctuation still commits the word plus literal delimiter immediately. Live/editor Avro grammar and empty-conversion handling updated; `tryUnibijoyKey` now allows key repeat and tracks right Alt separately from Ctrl+Alt shortcuts.
  - **UniBijoy Old AltGr and navigation:** right Alt is AltGr only on UniBijoy Old: tap toggles the one-shot layer on release, holding applies AltGr while held without latching, auto-repeat is ignored, and Ctrl/left-Alt/Win chords pass through. The selected layer is validated (`AltGr+Shift` on `a` is undefined), so hook and on-screen keyboard report `AltGr layer is only on a, s, d, f, x and c (AltGr+Shift on s, d, f, x, c).` and keep a tapped latch instead of silently dropping the key; the on-screen label shows `—` for an undefined layer. Shift+Tab/Escape/navigation/function keys pass through and drop an unfinished word instead of committing; Enter/Tab (without Shift) commit then send the key.
  - **Tests/docs:** expanded `keyboard_input` Rust tests from 7 to 17 (scan table for all 47 keys and mismatched VK, Avro special/prefix parity, punctuation delimiters, every positional key/layer against shared core, AltGr tap/hold/repeat/undefined/shortcuts, Shift+Tab/navigation, CapsLock, preview==commit, target/chord clearing); updated static assertions and README/architecture/policy/plan/checklist/gaps.
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/bengali-physical-key-precision`, final clean debug exe **30,324,736 bytes** at 2027-01-01 14:12:46; user settings restored hash `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`):**
  - **Development live seam (temporary local acceptance of injected test keys, not committed; final source and binary verified free of seam/debug markers): 84/84 checks PASS** against an isolated WinForms host: Avro `ami`, `k+sh`, `du:kho`, `$500`, `ৎ`, `একই`, immediate literal comma delimiter plus empty-buffer Space, Backspace recomposition, Escape cancel, scan-code mapping with Q VK + S scan → `স`, Shift+O → `ও`; UniBijoy `dj` → `কি`, `gfmfv` → `আমার`, `cjf` → `কো` → Backspace `কে`, digit/Shift `১!`, Tab commit/send; UniBijoy Old `jd`, AltGr tap `s` → `উ` (one-shot; next `js` → `কু`), hold AltGr `d` → `ই`, AltGr+Shift `s` → `ঊ`, undefined AltGr+Shift `a` error with no latch leak, normal `a` → `ৃ`, unsupported `q` retains tap latch then AltGr `a` → `ঋ`; host final text matched cumulative expected exactly; foreground stayed host. On-screen keyboard check: Old AltGr+Shift `a` showed `—`, reported the enriched error, and kept AltGr pressed.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; failed parallel core download timing tests re-run serially PASS):** desktop Rust **281 passed / 5 ignored**; web build + **155 tests**; core `--all-targets` **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.1474** / p95 **0.2157** / mean **0.1491 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.008** / p99 **0.039 ms**; mismatch next 137); langpacks accuracy **100.0%** / coverage **100.0%** (60 cases); ablation delta **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- **Limits:** real physical-hardware key check remains manual (`LLKHF_INJECTED` ignored); Avro `,,` double-comma hasant is not available in word-commit mode (use `+`), and period delimiter remains literal rather than দাঁড়ি; UniBijoy Old AltGr+Shift remains undefined on `a` (reports error); overlay remains visual only until commit; B.2 expires 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme overlay/keyboard switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 — Compose overlay anchors below the caret to avoid AI icon overlap (local + live)

- **Implemented (`desktop/src-tauri/src/compose_overlay.rs`, docs):** `compute_placement` now anchors the `lekhok-compose` overlay just below the caret (`y = caret.bottom + 4 * scale` logical gap) instead of centering it on the caret line, so it cannot overlap the caret or the caret-adjacent AI icon above the focus point. Horizontal right-edge shift/alignment and work-area clamping stay; near the bottom work-area edge it falls back above the caret (`caret.top - height - gap`). Updated placement/DPI unit tests for below-caret normal, right-edge, bottom-edge fallback, negative secondary monitor and 150% gap/height; README/architecture/policy/plan/checklist updated.
- **Live evidence (Windows 11 x64, final debug exe **30,320,640 bytes** at 2027-01-01 13:04:38; settings restored backup SHA-256 `97D1362067C5329B6097066CEEFBB34196CF599AEDBA1D8DB016F5441F09B61C`):**
  - Development live seam (temporary local acceptance of injected test keys, not committed): target caret screen bottom `320`, `Lekhok compose` rect top `324`, measured gap **4 px** below the caret; overlay visible with composition while foreground stayed target. Unit tests cover bottom-edge above-caret fallback and 150% DPI scaling.
  - Final build compiled clean with no seam/debug strings; settings backup restored.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs):** desktop Rust **271 passed / 5 ignored**; web build + **155 tests**; core `--all-targets` **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.1486** / p95 **0.2152** / mean **0.1370 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.008** / p99 **0.020 ms**; mismatch next 137); FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- **Limits:** overlay remains visual composition below the caret until commit; bottom-edge fields fall back above the caret (possible proximity to AI icon only there); clicking/arrow keys/caret move cancels pending word; apps without usable caret geometry fall back to bar/keyboard preview; real physical-hardware test remains manual (`LLKHF_INJECTED` ignored); B.2 expires 2027-06-30; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 — Caret-anchored live Bengali composition overlay for physical typing (local + live)

- **Implemented (`desktop/src-tauri/src/compose_overlay.rs` new, `desktop/web/compose.html` new, `desktop/src/compose.ts` new, generated `desktop/web/compose.js`, `desktop/src-tauri/src/{assist.rs,keyboard_input.rs,main.rs}`, `desktop/src-tauri/capabilities/default.json`, `desktop/test/compose-overlay.test.mjs` new, `desktop/test/keyboard-window.test.mjs`, docs):**
  - Added the `lekhok-compose` caret-anchored composition overlay (`lekhok-compose` capability): frameless, transparent, topmost, skip-taskbar, created hidden at startup; `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` asserted before show (clearing `WS_EX_APPWINDOW`), raw `SW_SHOWNOACTIVATE` + topmost `SetWindowPos`, raw `SW_HIDE`, and `set_ignore_cursor_events(true)` for click-through. Page shows the in-memory Bengali preview with theme tokens and host font/weight/italic metadata, an accent caret with reduced-motion support, no focusable controls, no storage/network/logging.
  - `keyboard_input.rs` routes every `HookOutput::Preview` to `compose_overlay::preview`: non-empty text appears on first use at the focused caret and updates per key/Backspace/AltGr; empty preview (commit, cleared buffer, stop/cancel, English/Auto, tray hide/quit) hides and clears it. Added `gate_snapshot` and `discard_for_overlay`; `cancel`/`shutdown`/keyboard insert/on-screen reset now hide the overlay; worker error paths hide it; quit handlers use `keyboard_input::shutdown`.
  - `assist.rs` adds `ComposeCaretGeometry` plus `compose_caret_geometry`/`compose_work_area`: reads only caret rectangle and host font metadata from UIA TextPattern/GetGUIThreadInfo under the existing UIA lock (no field text; refuses own process, password fields, blocked/disabled apps). A 100 ms watchdog in `compose_overlay.rs` checks the foreground/focus gate token and caret rect, and clears/hides without committing on target, caret, gate, layout or surface changes. Placement clamps/flips within the monitor work area using DPI scale; `compose_overlay_payload` lets the page pull the latest memory-only payload on load. `main.rs` creates the overlay at startup and registers the command; B.2 policy text updated to cover the caret overlay/geometry-only metadata.
  - Tests/docs: added 2 Rust tests for overlay placement/clamp/DPI (desktop Rust **271 passed / 5 ignored**), `compose-overlay.test.mjs` static coverage (+1; web **155 tests**), updated keyboard-window static test and policy/README/architecture/status/gaps/plan/checklist.
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/compose-overlay`, final debug exe **30,320,640 bytes** at 2027-01-01 12:51:48, CDP 9222; user settings backup restored SHA-256 `97D1362067C5329B6097066CEEFBB34196CF599AEDBA1D8DB016F5441F09B61C`):**
  - **Final-build overlay smoke:** with Bengali active, hook active (`keyboard_physical_active` true), `compose_overlay_payload` initially null, `compose.html` initialized theme, CDP `lekhok-compose-update` rendered `আমি` with `emerald` theme and right alignment, and `lekhok-compose-hide` cleared the text; overlay window exists hidden (`Lekhok compose`).
  - **Development live seam (temporary local acceptance of injected test keys through the hook; not committed; final build ignores injected events):** overlay appeared at the caret on the first visible physical-style stroke (UniBijoy `j` → `ক`, `d` → `কি`), rect 380x44 inside the target window, exstyle `0x80801B8` (topmost/noactivate/toolwindow/transparent) while foreground stayed the target; bar preview mirrored the word; external field stayed untouched before commit; Backspace updated `কি` → `ক`; retyping restored `কি`; Space hid the overlay and committed exact `কি ` on a settled target; switching foreground hid/cleared via the watchdog without stale commit; English hid the overlay and stopped the hook; Bengali re-activated it. Windows 11 physical typing into the scratch host also produced converted Bengali words while the overlay was visible.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs):** desktop Rust **271 passed / 5 ignored** (+2 placement tests); web build + **155 tests** (+1); core `--all-targets` **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.3159** / p95 **0.6047** / mean **0.3409 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.005** / p99 **0.013 ms**; mismatch next 137); FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`).
- **Limits:** the overlay is visual composition at the caret until commit; the target field still receives Bengali only on Space/punctuation/Enter/Tab. Clicking/arrow keys/caret move cancels the pending word; apps exposing no usable caret geometry fall back to bar/keyboard preview only; host font/line alignment is approximate. Real physical-hardware key testing remains a manual check (`LLKHF_INJECTED` intentionally ignored); B.2 expires 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme overlay/keyboard visual switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 — Physical Bengali hook auto-activates from floating bar; bar preview; Avro-only phonetic chip (local + live)

- **Implemented (`desktop/src-tauri/src/keyboard_input.rs`, `desktop/src-tauri/src/{assist.rs,main.rs}`, `desktop/src/bar.ts`, generated `desktop/web/bar.js`, tests/docs):**
  - **Auto-active physical hook without opening the on-screen keyboard:** `keyboard_input::sync(app, layout, surface_visible)` keeps the temporary `WH_KEYBOARD_LL` hook active whenever a Bengali board is the active writing language and at least one Lekhok surface (floating bar, main editor/Settings, or Lekhok Keyboard) is visible; `sync_keyboard_input_layout` maps settings/layout and `window_is_visible` state. `show_bar_window`/`hide_bar_window`, window-mode changes, main close, startup, and `keyboard_open`/`keyboard_close` sync it. Selecting Bengali in the floating bar now converts physical typing in external apps immediately even with the main window hidden and the Lekhok Keyboard window never opened; English/Auto, tray hide (no visible surface) or quit removes the hook; closing the keyboard window leaves it active while the bar remains visible Bengali. In-memory composition clears on layout/target/hide changes; `keyboard_input::cancel` clears preview on keyboard close.
  - **Floating-bar composition preview:** `bar.ts` listens to `lekhok-keyboard-physical` and shows the memory-only Bengali compose word in `barContext` until it clears, then restores the last assist context; the keyboard window keeps its own preview too.
  - **Positional boards no longer show the phonetic chip:** `assist.rs` now has `phonetic_active_settings` requiring `suggestion_language == "bengali"`, `bengali_input == "phonetic"` (Avro only) and `phonetic_typing`; fixed the screenshot issue where a UniBijoy user saw `[ cnfb fv → সোশার ] PHONETIC` while typing raw Latin in an external app.
  - Policy B.2 scope/controls updated (owner-requested physical typing with Bengali layout selected in the floating bar); added Rust unit tests for the screenshot sequence (`gfmfv` → `আমার`, `cnfb` → `সোন`) and phonetic overlay board gating; static tests cover sync lifecycle and bar preview.
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/keyboard-bengali-auto-hook`, final debug exe **30,251,008 bytes** at 2027-01-01 12:09:08, CDP 9222):**
  - **Auto-hook script — 8/8 checks PASS on the user's actual settings (`bengali/unibijoy`, `phoneticTyping=true`, main hidden, bar visible, keypad window not open):** Bengali layout auto-activates `keyboard_physical_active` at startup; `desktop_bengali_render` confirms UniBijoy `gfmfv` → `আমার`, `cnfb` → `সোন`; emitting `lekhok-keyboard-physical` shows `আমার` in `barContext` then restores the focus context; English releases hook (`false`); UniBijoy from bar re-activates (`true`); tray hide releases (`false`); full mode restores bar and hook (`true`).
  - **Layout/focus script — 18/18 checks PASS on final debug exe:** bar click keeps host focus; keyboard opens Avro from settings; on-screen Avro `আমি `, UniBijoy `কি `, UniBijoy Old `কি `, English `ab ` exact; bar select live-syncs keyboard layout; keyboard layout button updates backend settings/bar/main radio; host focus stays target (longer 1.4 s read wait after language switch; no lost text).
  - **Physical input limit:** automated test keys carry `LLKHF_INJECTED` and are intentionally ignored; conversion pipeline is covered by 8 Rust unit tests (including the screenshot words), live hook activation/preview/release/gating is verified, and real physical hardware key testing requires a human keyboard.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs):** desktop Rust **269 passed / 5 ignored** (+2 versus main: screenshot UniBijoy words + phonetic gating tests); web build + **154 tests** (+1 static test); core `--all-targets` **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.1549** / p95 **0.3463** / mean **0.1686 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.007** / p99 **0.011 ms**; mismatch next 137); FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`).
- **Limits:** real physical-hardware key conversion still needs a manual keyboard check (automated input is flagged injected); B.2 expires 2027-06-30; clean-profile admin-free installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme bar/keyboard visual switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 — Bengali layout sync + temporary physical-keyboard hook for external typing (local + live)

- **Implemented (`desktop/src-tauri/src/keyboard_input.rs` new, `desktop/src/keyboard.ts`, generated `desktop/web/keyboard.js`, `desktop/src-tauri/src/main.rs`, `desktop/test/keyboard-window.test.mjs`, `docs/POLICY.md`, docs):**
  - **External physical Bengali typing (explicit-window hook, policy exception B.2):** added `keyboard_input.rs` with a temporary `WH_KEYBOARD_LL` hook active only while the `lekhok-keyboard` window is visible. `keyboard_open` starts it with the current app-wide layout; `keyboard_close`, tray quit and `desktop_quit` stop/unhook it and clear in-memory composition. Physical keys are converted with the shared Rust `translit.rs`, `layout.rs`, `layout::old` tables (Avro word buffer, UniBijoy/Old keystroke replay, Right Alt one-shot AltGr on Old, Backspace edits the buffer then passes through when empty, Space/punctuation/Enter/Tab commit through explicit `SendInput` on a worker thread). The hook ignores `LLKHF_INJECTED`/`LLKHF_LOWER_IL_INJECTED`, passes modifiers/shortcuts/navigation/own-app keys through, never logs/learns/persists key content, emits memory-only `lekhok-keyboard-physical` preview/status events, and gates with a background foreground/focus token plus `assist::keyboard_target_allowed` re-check before every send; denied/blocked/sensitive/read-only targets receive raw physical keys unchanged.
  - **Layout sync fixes:** `keyboard.ts` now derives its layout from app settings (`layoutFromSettings`) with no stale `localStorage` override, follows `lekhok-language` and `lekhok-bengali-layout` events live, persists layout-button choices through `desktop_set_bar_language` so the main Settings radio, backend settings and floating bar follow, and resets hook composition on on-screen key input (`keyboard_physical_reset`). Added `keyboard_physical_active` diagnostic command, refactored `insert_keyboard_text_to_target`/`insert_keyboard_key_to_target`, and added `sync_keyboard_input_layout` on all settings/language/layout saves.
  - **Focus fix:** `ensure_bar_window` now sets `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, so clicking the bar's keyboard button/select controls no longer activates the bar or steals focus from the external app; the keyboard opens in the app-wide Bengali board and works immediately.
  - **Policy/tests/docs:** documented the owner-approved temporary hook exception in `docs/POLICY.md` B.2 and A2/rule 9/Appendix A; added 6 `keyboard_input` Rust unit tests (Avro, UniBijoy/Old, Backspace, denied/shortcut, target switch, AltGr) and a static keyboard-window test for hook lifecycle/injected filtering/privacy; updated README/architecture/status/gaps/plan/checklist.
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/keyboard-bengali-sync`, final debug exe **30,251,008 bytes** at 2027-01-01 11:43:54, PID 20400, CDP 9222; isolated WinForms host; app settings restored to backup SHA-256 `BCAED0281A1E1D313E93FD7384CC2A1CB9EEB711DC526AF38A3FE2BCDF2B90A1`):**
  - **Layout/focus live script — 18/18 checks PASS:** clicking bar keyboard button kept host focused; keyboard opened in `avro` from app settings; on-screen Avro `আমি `, UniBijoy `কি `, UniBijoy Old `কি ` and English `ab ` typed exact; changing the bar select live-updated the open keyboard to UniBijoy/Old/English/Avro and typed exact; clicking keyboard layout button updated backend settings `bengali/unibijoy`, floating bar value `bengali:unibijoy` and main Settings radio `bengali`; host stayed focused throughout.
  - **Temporary-hook smoke — 9/9 checks PASS:** host focused; bar keyboard click kept host focus; keyboard visible; `keyboard_physical_active` true while visible; keyboard opened Avro from settings; injected test key `a` passed through raw and was not hooked; on-screen `ami ` still typed `আমি ` with hook active; hook removed on close (`false`); host stayed focused.
  - **Unit coverage:** 6 Rust `keyboard_input` tests cover physical Avro preview/commit, UniBijoy/Old shared-core render, Backspace buffer/pass-through, denied/shortcut pass-through, target-switch clear and Old one-shot AltGr supported/refused keys.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs):** desktop Rust **267 passed / 5 ignored** (+6 unit tests); web build + **154 tests** (+1 static test); core `--all-targets` **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.1686** / p95 **0.3502** / mean **0.1936 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.014 ms**; mismatch next 137); FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`).
- **Limits:** automated input is flagged `LLKHF_INJECTED` and intentionally ignored by the hook, so real physical-hardware key conversion in external apps still needs a manual keyboard check (Notepad/Chrome/Notepad++ recommended); the temporary hook exception B.2 expires 2027-06-30; clean-profile admin-free installer proof, Word/Gmail/32-bit/elevated/secure-desktop keyboard matrix, legacy HKLM cleanup and all-six-theme bar/keyboard visual switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 — Always-visible separate floating bar beside editor and Settings (local + live)

- **Implemented (`desktop/web/bar.html`, `desktop/src/bar.ts`, generated `desktop/web/bar.js`, `desktop/web/index.html`, `desktop/src/main.ts`, generated `desktop/web/main.js`, `desktop/src-tauri/src/main.rs`, `desktop/src-tauri/capabilities/default.json`, tests/docs):**
  - Split the floating bar out of the main window into its own always-on-top `lekhok-bar` Tauri window loading `bar.html`/`bar.ts`: frameless, non-resizable, skip-taskbar, 330x54 logical, positioned at the bottom center of the primary display. `show_bar_window` uses `SW_SHOWNOACTIVATE` + `SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE|...)`; it never steals focus and stays visible beside the full editor and Settings. `hide_bar_window` / `bar_window_is_visible` use raw Win32 visibility with Tauri fallback.
  - The bar is shown at startup even when `startMinimized` hides the main window; `Ctrl+Alt+K` shows/hides only the bar; tray left-click shows the bar when hidden or focuses main when visible; tray menu items now show/focus main + keep bar visible; `apply_window_mode("bar")` only shows the bar, `"full"` shows main and ensures the bar is visible, and `"tray"` hides both windows. The main window is always a full editor/settings window (no resizing/decorations/taskbar toggling to bar mode). Closing the main window hides only main; the bar remains visible. Bar power hides app to tray; right-click quits.
  - `bar.ts` owns only the compact controls (mic, language+layout pill, keyboard button, status/power button, voice status, drag handle) and keeps the main UI in sync via `desktop_get_settings`, new `desktop_set_bar_language` (shared Rust `apply_suggestion_language`/`apply_bengali_layout`), `desktop_set_window_mode`, `keyboard_open`, voice commands, `status`, and events `lekhok-theme`, `lekhok-language`, `lekhok-bengali-layout`, `lekhok-assist-context`, `lekhok-voice-state`, `lekhok-refresh`. Backend emits `lekhok-theme` on settings save. Removed duplicate bar markup/handlers from `index.html`/`main.ts`; updated focus restore to prefer the external window under a focused Lekhok window; added `lekhok-bar` capability.
  - Startup UI copy now explains the floating bar stays beside Settings/editor and `Start editor hidden` (main hidden, bar visible); `Show floating bar` no longer closes Settings. Added `desktop/test/floating-bar.test.mjs` (+4 tests) and Rust `floating_bar_is_separate_and_stays_visible_with_settings` (+1); updated keyboard-window test.
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/always-floating-bar`, debug exe **30,147,072 bytes** at 2027-01-01 11:05:13, PID 2184/20420, CDP 9222; isolated tests restored app settings backup SHA-256 `BCAED0281A1E1D313E93FD7384CC2A1CB9EEB711DC526AF38A3FE2BCDF2B90A1`):**
  - **Main + bar layout:** main window visible full-size 1136x711 at 115,8; bar window visible compact 346x63 at 518,634 on the primary display (1366x720 work area bottom center), exstyle `0x40118` includes topmost; bar page renders `.bar-toolbar` visible with mic/language/keyboard/power controls, no horizontal overflow, current theme `sunrise` and language `bengali:phonetic` loaded.
  - **Settings alongside bar:** clicking main **Settings** opens the Settings sheet (`Appearance`); bar remains visible; main window rect unchanged 1136x711; bar page stays live.
  - **Sync controls:** changing bar language to `english` updates main language radio and backend settings to `english`, then restoring the bar value restores `bengali/phonetic`; saving theme `emerald` updates bar dataset, restoring `sunrise` updates it back; bar keyboard button opens/closes `Lekhok Keyboard`; bar power button hides both bar and main (`hidden / hidden`) and `desktop_set_window_mode("full")` restores both.
  - **Close/start behavior:** sending `WM_CLOSE` to main hides only main while bar remains visible; `full` restores both; launching normally with `startMinimized=true` and setup completed shows bar visible while main stays hidden; auto-positioned bottom-center primary rect 346x63 at 518,634. Bar-live script **14/14 checks PASS**; main-close test PASS; startup-minimized test PASS.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; live build verified before final docs):** desktop Rust **261 passed / 5 ignored** (+1); web build + **153 tests** (+4); core `--all-targets` **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.2583** / p95 **0.3767** / mean **0.2484 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.007 ms**; mismatch next 137); FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast PASS (174 pairs, 0 below, 12 manual); Android sync/privacy PASS + `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`).
- **Limits:** bar microphone start/stop was covered by static tests and shared `voice.rs` events but not live-audio exercised this slice; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop keyboard matrix, legacy HKLM cleanup and all-six-theme bar visual switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 — Lekhok Keyboard live outside Lekhok in real system apps (local + live)

- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, `main` commit `0a2d14e`, debug exe 30,112,256 bytes at 2027-01-01 10:26:37, PID 2288/CDP 9222; scratch files/profiles/instances only; app settings not written; keyboard window hidden and layout restored to `unibijoy_old` at end):**
  - **Notepad (Windows 11 Notepad, scratch tab):** typed one line per layout with the real keyboard window and saved with Ctrl+S; UTF-8 read-back matched exactly (88 bytes, CRLF normalized):
    ```
    hello 123
    আমি ভালো আছি 
    কি কো আ 
    কি ো উ ঋ 
    ```
    Foreground stayed the Notepad window through every layout switch and commit (7 focus/status checks PASS); scratch tab closed restoring the pre-existing `*lekhok-live-test4.txt` tab unchanged.
  - **Chrome (isolated profile, CDP 9223, scratch page with textarea/contenteditable/password):** English textarea `hello 123`; Avro textarea `আমি ভালো আছি `; UniBijoy textarea `কি কো `; UniBijoy Old contenteditable `কি ো উ ` (Chrome represents contenteditable spaces as NBSP; normalized display text matched exactly); password input refused with `Lekhok Keyboard is off in password, payment, secret or blocked fields.` and stayed empty; foreground stayed Chrome across all fields/layouts (16 checks PASS). Isolated Chrome processes stopped.
  - **Notepad++ 8.6.2 (separate `-multiInst -nosession` scratch instance):** all four layouts typed and saved; UTF-8 read-back matched the same exact 88-byte body as Notepad; foreground stayed the scratch window through every layout switch (7 checks PASS); scratch instance closed and pre-existing `*new 7` instance remained alive and unchanged.
  - No code/build change in this slice; no compatibility row becomes **Verified** (Notepad, Chrome and Notepad++ live checks passed, while the broader Word/Gmail/clean-profile/signing matrix remains open).

## 2027-01-01 — Per-layout Lekhok Keyboard verification + Avro word-buffer fix (local + live)

- **Fixed (`desktop/src/keyboard.ts`, generated `desktop/web/keyboard.js`, `desktop/test/keyboard-window.test.mjs`):**
  - Live per-layout tests found Avro buffered only ASCII letters: `+` (Shift+=) committed the word instead of entering the hasant, and digits were sent as Latin instead of translating through the shared `desktop_transliterate` engine. Avro now buffers the same word grammar as the editor (`[A-Za-z0-9+']`), matching shared core results (`k+sh` -> `ক্শ`, `kk` -> `ক্ক`, `2026` -> `২০২৬`), while other punctuation still commits the word plus delimiter.
  - One-shot Shift/AltGr modifiers now reset synchronously before async preview/send work, preventing a fast following key click from having its modifier toggled off by the previous key's completion; added a static assertion for the Avro buffer regex in `keyboard-window.test.mjs`; regenerated `keyboard.js`.
  - Aligned `docs/POLICY.md` §2/Appendix A with the app-owned Lekhok Keyboard input path and legacy-only TSF tooling.
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/keyboard-avro-word-buffer`, final debug exe **30,112,256 bytes** at 2027-01-01 10:26:37, PID 2288/CDP 9222; isolated `keyboard-layout-host.exe` WinForms host per layout; each layout selected and tested separately; app settings untouched; keyboard localStorage layout restored to `unibijoy_old`):**
  - **English — 15 checks PASS:** 52 visible keys (AltGr hidden), 768x356 with 0 clipped/overflow, unshifted labels match keys, Shift labels/`aria-pressed` and one-shot reset, all **47 unshifted** and **47 shifted** printable keys produced exact host output (94 chars), Backspace/Space/Enter/Tab exact (final 96 chars), preview stayed empty, status success.
  - **Avro — 17 checks PASS:** 52 visible keys (AltGr hidden), fit/no clipping, Shift labels uppercase, all **26 letter keys** wired into buffer/preview and cleared by Backspace without typing into host, Shift+letter uppercase buffer/reset, `ami` preview `আমি` + commit `আমি `, `bhalo` -> `ভালো`, `achhi` -> `আছি`, `tumi` + Backspace recomposition, `k+sh` preview/commit `ক্শ `, `kk` `ক্ক `, punctuation delimiter `আমি,`, digits `2026` preview/commit `২০২৬ `, Enter/Tab commits, empty-buffer Backspace forwarded to host, status success.
  - **UniBijoy — 13 checks PASS:** 52 visible keys (AltGr hidden), 768x356 no clipping, all 47 normal and 47 shift labels match `desktop_bengali_layout`, words `d j` -> `কি`, `c j f` -> `কো`, `g f` -> `আ`, `j g k` -> `ক্ত`, Backspace recomposition `c j f` -> recompute -> clear without touching host, all 47 normal keys preview/Backspace/commit match `desktop_bengali_render`, all 47 shift keys preview/commit match shared core, status success.
  - **UniBijoy Old — 22 checks PASS:** 53 visible keys (AltGr shown), 768x356 no clipping, normal/shift/AltGr/AltGr+Shift labels match layout table, AltGr layer keys `a,s,d,f,x,c` and AltGr+Shift keys `s,d,f,x,c`, words `j d` -> `কি`, `x` -> `ো`, AltGr `s` -> `উ`, AltGr `a` -> `ঋ`, Shift `j` matches core, unsupported AltGr key `q` refuses with `AltGr layer is only on a, s, d, f, x and c.` and does not alter preview, Backspace recomposition, all 47 normal + 47 shift + 6 AltGr + 5 AltGr+Shift previews/commits match shared core, status success.
- **Local gate:** `npm run build` PASS + **149 tests** PASS (including keyboard buffer regex assertion); desktop Rust **260 passed / 5 ignored**; desktop `cargo fmt --check` PASS; debug exe **30,112,256 bytes** at 2027-01-01 10:26:37 (PID 2288, CDP 9222). No Rust backend change in this fix; no version bump/tag/release; no workflow **Verified**.
- **Limits:** clean-profile admin-free installer proof, Word/Gmail/32-bit/elevated/secure-desktop keyboard matrix, legacy HKLM optional manual cleanup and keyboard all-six-theme visual switching remain open; no compatibility row **Verified**.

## 2027-01-01 — App-owned admin-free Lekhok Keyboard + TSF removal (local + live)

- **Implemented (`desktop/web/keyboard.html`, `desktop/src/keyboard.ts`, generated `desktop/web/keyboard.js`, `desktop/src/main.ts`, `desktop/web/index.html`, `desktop/src-tauri/src/main.rs`, `desktop/src-tauri/src/assist.rs`, `desktop/src-tauri/capabilities/default.json`, packaging/scripts/workflows):**
  - Added the app-owned floating **Lekhok Keyboard** window (`lekhok-keyboard`, lazy async creation) with **English**, **Avro**, **UniBijoy** and optional **UniBijoy Old** selectors, local compose preview, Shift/AltGr/Space/Enter/Tab/Backspace, theme tokens, accessible labels/aria-live/focus-visible controls and a close button that clears the preview.
  - English sends each key directly; Avro/UniBijoy/UniBijoy Old compose through the shared Rust commands `desktop_transliterate`, `desktop_bengali_render` and `desktop_bengali_layout` (`translit.rs`, `layout.rs`, `layout::old`), commit rendered Bengali plus delimiter via explicit `SendInput`, and clear buffered text on hide; no keystroke logging, learning or model calls.
  - Window uses `WS_EX_NOACTIVATE`/`WS_EX_TOOLWINDOW`, raw `ShowWindow(SW_SHOWNOACTIVATE)`/`SW_HIDE`, `always_on_top`, skip-taskbar, draggable header and no focus stealing; `keyboard_ensure_external_target` returns a clear status message when Lekhok itself is in front. Wired from the main toolbar **Keyboard** button, the floating bar keyboard button and tray → **Lekhok Keyboard**.
  - Every insertion runs `assist::keyboard_target_allowed`: policy-blocked apps, per-app disabled apps from Settings, sensitive/password/payment/secret/blocked UIA fields, blocked site roles and read-only surfaces are refused with a visible status error. Incognito is surfaced as a reminder and nothing is saved; hidden windows clear their preview buffer.
  - Removed TSF from the product installer/build: `tauri.conf.json` no longer stages `stage-windows-ime.ps1`, bundles `tsf-payload/*` or sets NSIS `installerHooks`; deleted `desktop/src-tauri/windows/ime-hooks.nsh` and the `tsf-payload` placeholder. `scripts/verify-tsf-bundle.ps1` now asserts absence of TSF payload/hooks/`regsvr32`; CI/release step names updated; `scripts/stage-windows-ime.ps1` is manual legacy-only staging into `windows-ime/target/legacy-payload`; `scripts/gate1-sandbox.ps1` now checks admin-free install; `windows-ime/` remains developer-only.
  - Added `windows-ime/scripts/remove-user-profiles.ps1` for optional non-elevated cleanup of old per-user Lekhok input tips and HKCU TSF flags (`-DryRun` supported), with optional HKLM residue left to manual administrator cleanup.
  - Added `desktop/test/keyboard-window.test.mjs` (+4 static tests: packaging/TSF absence/verifier, no-elevation cleanup, native keyboard/shared-engine layout coverage, gate/backend wiring and no TSF/registration/UAC/logging/learning in runtime keyboard paths); updated `README.md`, `docs/architecture.md`, `docs/windows-tsf-ime.md`, `docs/POLICY.md`, `docs/mvp-scope.md`, `docs/release-setup.md`, `docs/environment.md`, `implementation-plan.md`, `gaps.md` and `tested_checklist.md`.
- **Live evidence (Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `feat/app-owned-keyboard`; CDP + Win32/WinForms fixture checks; original app settings backed up and restored SHA-256 `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`):**
  - Notepad: opened the keyboard from the main toolbar while Notepad was in front; English `hello ` + Avro `ami ` committed exactly `hello আমি ` to a scratch file (read-back bytes `EF-BB-BF` + UTF-8 `hello ` + `আমি`, saved tab then closed restoring the pre-existing unsaved tab).
  - Chrome (isolated profile, CDP 9223): autofocus textarea received `hello আমি ` via keyboard buttons; focusing a password input and pressing a key was refused (`Lekhok Keyboard is off in password, payment, secret or blocked fields.`) with value empty; foreground stayed Chrome.
  - Isolated WinForms host (`keyboard-normal-host.exe`): English `hi `, Backspace `hi`, Avro preview `আমি` → host `hiআমি `, UniBijoy preview `কি` → host `hiআমি কি `, UniBijoy Old `x` preview `ো`, AltGr `s` preview `উ` (labels changed to independent vowels `ঋ/উ/ই/আ/ও/এ`) → host `hiআমি কি ো উ `; `AltGr` hidden on non-Old layouts; per-layout fit check inside 768x356 showed 0 clipped keys/zero overflow; `open/close` cleared preview and hid/showed window with foreground unchanged.
  - Real mouse click on keyboard key `z` typed `z` into the WinForms host while foreground stayed the host (non-activating); clicking while the main Lekhok window was foreground returned `Click a text app first; Lekhok Keyboard types into the focused app.` without stealing focus.
  - Gate hosts: read-only WinForms field refused (`This field is read-only...`) unchanged; password WinForms field refused (`off in password, payment, secret or blocked fields.`) unchanged; policy-blocked executable `keyboard-password-host.exe` refused (`off in this app for privacy.`); disabled-app host `keyboard-normal-host` refused via temporary `set_app_enabled(false)` (`disabled for this app in Settings.`) and restored with matching settings SHA-256; Chrome password input refused on direct insertion.
  - Cleanup dry-run ran as non-admin (`isAdmin=False`): detected 3 old input tips and 3 per-user HKCU enable flags, reported `Done: would remove 3 input tip(s) and 3 per-user profile flag(s).`, and made no changes; noted legacy HKLM present but inert.
- **Gate (2027-01-01, local; parallel independent jobs with separate target dirs; docs/final build serial):** desktop Rust **260 passed / 5 ignored**; `npm run build` + **149 tests** (+4); core `--all-targets` **230 passed / 2 ignored**; mobile **173 passed**; `predict_bench` **640 calls / 210 non-empty / 0 blocked** (p50 **0.3508** / p95 **0.8179** / mean **0.4392 ms** under parallel gate load); bench **10 + 1** tests + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.013 ms**; mismatch next 137); FFI **12 passed / 1 ignored + 2 conformance**; legacy Windows IME **23 passed** + release DLL; caret-icon **25 passed (+2 ignored)**; fmt PASS six; `verify-version 0.1.39-preview` PASS; contrast audit PASS (174 pairs, 0 below threshold, 12 manual review); Android core sync PASS, privacy PASS, JVM **33 tests / 0 failures**, `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`); release installer build/verifier: local unsigned preview `desktop/src-tauri/target/release/bundle/nsis/Lekhok_0.1.39-preview_x64-setup.exe` built with `npx tauri build`, **11,937,165 bytes** SHA-256 `445D58B84C57F751C3C3D0F39904E7B4E25E903830DE8E50C20BC46D7AACCEBB`, release exe 19,083,776 bytes; `scripts/verify-tsf-bundle.ps1` **PASS** (`no TSF payload/hooks; runtime present`); generated `installer.nsi` contains no `tsf-payload`, `lekhok_ime.dll`, `ime-hooks.nsh`, `regsvr32` or `!macro NSIS_HOOK_*` definitions (Tauri's template-only `!ifmacrodef` condition remains). Final debug exe **30,112,256 bytes** built 2027-01-01 10:08:49; debug app restarted (PID 21412, CDP 9222) with original settings restored SHA-256 `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`; final live toolbar-button/editor check passed (main **Keyboard** button opened keyboard, close hid it, floating-bar button reopened; editor UniBijoy `d` `j` -> `কি`, Avro `a m i Space` -> `আমি `).
- **Limits:** no clean-profile installer proof and no compatibility workflow **Verified**; live keyboard proof covers Notepad, Chrome textarea/password, isolated WinForms normal/read-only/password/blocked-app hosts and real mouse non-activation, not Word/Gmail/32-bit/elevated/secure-desktop; legacy HKLM TSF residue remains on this machine for optional manual admin cleanup; keyboard window all-six-theme visual switching not re-run (Sunrise loaded live; shared theme tokens pass automated contrast audit); no version bump/tag/release.

## 2027-01-01 — Light palette redesign for Light, Colorful, Midnight, Emerald and Sunrise (local + live)

- **Implemented (`desktop/web/styles.css`, `desktop/web/index.html`, `desktop/web/caret-menu.html`, `desktop/web/meaning-popup.html`, `desktop/src/main.ts`, generated `desktop/web/main.js`, `desktop/test/theme-coverage.test.mjs`):**
  - Kept **Dark** (`:root`, `color-scheme: dark`, black `#0f1115`) unchanged as the only black-based theme.
  - Redesigned five themes as distinct light palettes (`color-scheme: light`): **Light** (daylight paper `#f5f7fb`, crisp blue `#2563eb`), **Colorful** (light lavender `#fbf6ff`, violet `#6d28d9`, pink `#db2777`, mint), **Midnight** (blue moonlight `#e8f0ff` with blue-tinted cards/surfaces, royal blue `#1d4ed8`, sky `#0284c7`; key stays `midnight`, visibly bluer than neutral Light), **Emerald** (light mint `#f2faf6`, forest `#047857`, teal `#0f766e`), and **Sunrise** (warm dawn `#fff8f0`, burnt orange `#c2410c`, rose/amber) retained as the warm light palette. All six blocks define the same colour tokens.
  - Updated Appearance theme descriptions and the Colorful/Midnight/Emerald/Light swatches to preview light backgrounds and accents; Dark swatch stays black.
  - Synced duplicate theme blocks in `caret-menu.html` and `meaning-popup.html` to the new light palettes (their five non-dark blocks declare `color-scheme: light` and match main tokens).
  - `DARK_GHOST_THEMES` now contains only `dark` (light themes use light ghost tones); the startup theme cache recognizes all six themes so `midnight`/`emerald`/`sunrise` do not flash dark.
  - Extended `theme-coverage.test.mjs` (+4 tests): only Dark is dark; five non-dark themes declare `color-scheme: light`, light token luminance and dark ink; distinct light backgrounds; swatches/copy; ghost/cache rules; popup token sync.
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/light-theme-palettes`, debug exe 30,049,792 bytes at 2027-01-01 00:10:38; CDP computed-style checks; original theme `midnight` restored, no settings/profile writes):**
  - Main window across dark/light/colorful/midnight/emerald/sunrise, 0 failures: dark only `color-scheme: dark` with bg `rgb(15,17,21)` and light text; other five `color-scheme: light` with distinct light backgrounds (`rgb(245,247,251)`, `rgb(251,246,255)`, `rgb(232,240,255)`, `rgb(242,250,246)`, `rgb(255,248,240)`), dark ink, matching swatches, body/search/clean-button backgrounds matching theme tokens.
  - Popup windows (`caret-menu.html`, `meaning-popup.html`) across all six themes, 0 failures: light `color-scheme`/light panel/text on the five light themes, dark only on Dark.
- **Gate (2027-01-01, local; parallel independent jobs):** desktop Rust **260 passed / 5 ignored**; `npm ci` + build + **145 tests** (+4 theme palette tests); core `--all-targets` **230 passed / 2 ignored**; mobile **173 passed**; `predict_bench` serial **640 calls / 210 non-empty / 0 blocked** (p50 **0.1510** / p95 **0.3974** / mean **0.1769 ms**); bench **10 + 1** tests + `--check` PASS (175 samples p50 **0.004** / p95 **0.009** / p99 **0.026 ms**; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed (+2 ignored)**; `cargo fmt --check` PASS six; `verify-version 0.1.39-preview` PASS; contrast audit PASS (174 pairs, 0 below threshold, 12 manual review); Android privacy/sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, 35 up-to-date).
- **Limits:** CSS/HTML/TS-only slice; theme keys and saved values unchanged (`midnight` keeps its key/name with a blue-moonlight light palette distinct from Light); no backend/schema/Android changes; no compatibility row **Verified**; no version bump/tag/release.

## 2026-12-31 — Theme-consistent buttons, search fields, textareas, selects and shortcut workspace (local + live)

- **Implemented (`desktop/web/styles.css`, `desktop/web/index.html`, `desktop/src/main.ts`, generated `desktop/web/main.js`, `desktop/test/theme-coverage.test.mjs`):**
  - Repair buttons `#learnedDataCleanCorrect` / `#learnedRepairApply` now use `class="ghost primary"` like other primary buttons, and CSS shares geometry/base rules (`border`, `border-radius: 9px`, `padding: 7px 12px`, font, cursor, focus-visible) between `button.ghost` and `button.primary` so standalone primary buttons no longer fall back to browser chrome.
  - Search fields: added `input[type="search"]` to the shared field/focus rules; native WebKit cancel controls hidden; themed `.search-field` + `.search-clear` buttons added for Learned Data search (`learnedDataSearchClear`) and shortcut search (`shortcutSearchClear`), wired in `main.ts`; settings search keeps its themed custom clear button.
  - Textareas: added `textarea` to the shared field/focus/placeholder rules (`--field-bg`, `--text`, `--line`, `--placeholder`, `--focus-border`) while preserving `textarea#editor` and caret-menu overrides; meaning-suggest textareas now follow the active theme.
  - `.bar-select`: fixed white/dark bar styling scoped to `body[data-window="bar"] .bar-select` using `--bar-input-bg`/`--bar-input-text`; settings selects using `.bar-select` (`shortcutStatusFilter`, `bengaliInput`, `meaningAiSource`, `acceptKey`, `wordKey`, `dismissKey`, `cycleKey`, `assistAiSource`, `assistDelay`, `assistLength`) now use normal theme field tokens.
  - Undefined shortcut-workspace tokens replaced: `--border` → `--line`, `--ink` → `--text`, `--warn` → `--amber`, `--surface-strong` → `--surface`; shortcut category/table/editor borders and status colors now use theme tokens. Contrast audit PASS (174 pairs, 0 below threshold, 12 manual review).
- **Live evidence (Windows 11 x64, branch `fix/theme-consistency-controls`, debug exe 30,053,888 bytes at 2026-12-31 23:52:02; CDP computed-style checks; original theme `sunrise` restored, no settings/profile writes):** across `dark`, `light`, `colorful`, `midnight`, `emerald`, `sunrise`, 0 failures: repair button background matched `--primary` with 9 px radius / 7px 12px padding; Learned Data search, meaning-suggest textarea and shortcut status filter matched `--field-bg`/`--text`; shortcut search matched field tokens; settings search matched `--card`; non-active shortcut category matched `--surface`/`--line`/`--text`; active category matched `--accent`; shortcut table/editor borders matched `--line`; inside `body[data-window="bar"]`, `#barLanguage` matched `--bar-input-bg`; outside the bar it uses normal field tokens.
- **Gate (2026-12-31, local; parallel independent jobs):** desktop Rust **260 passed / 5 ignored**; `npm ci` + build + **141 tests** (+6 `theme-coverage.test.mjs`); core `--all-targets` **230 passed / 2 ignored**; mobile **173 passed**; `predict_bench` 640/210/0 (p50 0.2684 / p95 0.3608 / mean 0.2480 ms); bench **10 + 1** tests + `--check` PASS (175 samples p50 0.005 / p95 0.009 / p99 0.021 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed (+2 ignored)**; `cargo fmt --check` PASS six; `verify-version 0.1.39-preview` PASS; contrast audit PASS; Android privacy/sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, 35 up-to-date).
- **Limits:** CSS/HTML/TS-only slice; no backend/schema/FFI/Android changes; no compatibility row **Verified**; no version bump/tag/release. Popup pages retain their own theme token blocks and were not live-switched beyond the main desktop window.

## 2026-12-31 — Learned Data Clean & correct button + self-learning hardening (local + live)

- **Implemented (`core/src/repair.rs`, `core/src/engine.rs`, `core/src/predictor.rs`, `core/src/profile.rs`, `core/src/privacy.rs`, `core/src/lexicon.rs`, `desktop/src-tauri/src/{main.rs,learning.rs,backup.rs,drive_sync.rs,dictionary.rs}`, `desktop/src/main.ts`, `desktop/web/{index.html,styles.css}`, generated `desktop/web/main.js`):**
  - **Settings → Learned Data → Clean & correct learned data**: inline preview panel with per-change category/reason rows, learned-data count summary, Apply/Cancel, busy guard and Restore last backup. Preview performs no writes and no network/model call. Apply stores the previewed plan in Rust, backs up `lekhok-profile.json` first (`lekhok-profile.repair-backup-<unix>.json`, newest 3 kept), applies atomically, saves once, refreshes Tier 0 and invalidates queued learning jobs (`learning::clear_pending`).
  - **Deterministic cleanup/repair (`core/src/repair.rs`)**: removes secrets/links/emails/card runs/opaque tokens (shared `PrivacyPolicy::is_learnable_text`), invalid or sensitive words, short/suffix fragments, digits/punctuation garbage, invalid or dangling/duplicate/fragment phrases, broken or sensitive corrections, garbage forgotten entries and stale recency (pruned with words). Desktop preview passes the installed dictionary validity oracle plus frequency suffix-correction oracle (`hich → which`, `pply → apply`, `urces → sources`, `inish → finish`, `ifle → rifle`, `eaning → meaning`, preserving existing suffix completions such as `llowing → allowing`). Local grammar/spelling fixes use `grammar.rs` hard rules, `work proper → work properly`, and dictionary spelling fixes for `heir → their`, `raft → draft`. **No AI grammar pass was implemented in this slice** (deterministic local rules only; recorded as remaining gap).
  - **Profile schema 4:** adds `removed_phrases` and `removed_corrections` tombstones; repair/removal/edit mark old entries; `learn_corrected` skips tombstoned phrases/corrections; backup import and Drive sync unions tombstones and filters entries (alongside forgotten-wins). Android 3-ABI core artifacts rebuilt and `android/core-artifacts.json` resynced (no FFI API change).
  - **Safety/correctness hardening:** `learningAiSpelling` now sends only unresolved tokens (`local.unknown.join(" ")`), applies validated token fixes back to locally normalized text and never sends the surrounding line; accepted editor AI continuation calls `rememberAiInserted(suffix)`; `record_correction`/`learn_corrected` reject forgotten/paused/tombstoned entries; `observe`/`learn_corrected`/background worker reject paused jobs and `learning::process_job` rechecks pause; core/FFI `observe_quiet` applies the shared privacy guard for Android; `clean_learned_words` prunes old profile backups to 3; Learned Data UI no longer claims plaintext JSON and labels Incognito/external learning/pause accurately.
- **Live evidence (Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/learned-data-clean-correct`, debug exe 30,049,792 bytes at 2026-12-31 23:28:11; CDP DOM/UIA checks; original settings/AI config/profile backed up and restored where noted):**
  - Opened Settings → Learned Data on original profile (35 words · 30 phrases · 33 corrections, 17.5 KB). Clicked **Clean & correct learned data**: preview showed `60 changes · 32 stale recency`, with rows such as invalid/garbage words and dictionary corrections; **Apply** was enabled; **Cancel** hid the panel without writes.
  - Re-ran preview and **Apply**: result `Removed 32 words, 6 phrases, 0 corrections; fixed 3 phrases, 6 corrections`; data summary became **3 words · 13 phrases · 32 corrections**. Remaining words `byok`, `intellij`, `policy`; remaining phrases include `apply should work properly on every editable`, `draft sentence needs friendly rephrasing`, `their going`, `i hope we can become good friends`, `please tell me`, `intellij idea`, and the rest; corrections include `hich → which`, `pply → apply`, `urces → sources`, `inish → finish`, `eaning → meaning`, `llowing → allowing`, `ifle → rifle`.
  - Clicked **Restore last backup** (confirm auto-accepted for test): data summary returned to **35 words · 30 phrases · 33 corrections**. Re-applied the repair: final profile returned to **3 words · 13 phrases · 32 corrections** (cleaned state left in place).
  - Static/secondary checks: `npm run build --prefix desktop` regenerated `main.js`; `desktop/test/learned-repair.test.mjs` covers button/preview/apply/restore wiring, UI copy, repair rules, tombstones, queue invalidation; `desktop/test/learning-spelling.test.mjs` updated for token-only AI payload, queue epoch and AI continuation exclusion.
- **Gate (2026-12-31, local; parallel independent jobs with separate target dirs):** desktop Rust **260 passed / 5 ignored**; `npm ci` + build + **135 tests**; core `--all-targets` **230 passed / 2 ignored**; mobile `--no-default-features` **173 passed**; `predict_bench` **640 calls / 210 non-empty / 0 blocked** (p50 **0.1555** / p95 **0.3783** / mean **0.1822 ms**); bench **10 + 1** tests + `--check` PASS (175 samples p50 **0.004** / p95 **0.009** / p99 **0.018 ms**; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks PASS (LID 100% / coverage 100% / 60 cases); ablation PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed (+2 ignored)**; `cargo fmt --check` PASS six manifests; `verify-version 0.1.39-preview` PASS; Android privacy PASS; Android core sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, 35 up-to-date).
- **Limits:** optional AI grammar pass is not implemented (button is local-only); cross-device Clear-all propagation (clear-all/all-device reset marker) remains unresolved; Android profile is still app-private JSON with no Learned Data repair/management UI (shared content privacy guard now blocks secrets/links/opaque tokens in core observe); rename-word still drops containing n-grams/phrases without a separate warning; no Learned Data export or forgotten-list review/un-forget UI; no compatibility row **Verified**; no version bump/tag/release.

## 2026-12-31 — Setup Helper moved to top of Settings sidebar under Getting started (local + live)

- **Implemented (`desktop/web/index.html`, `desktop/src/main.ts`, generated `desktop/web/main.js`, `desktop/test/setup-helper.test.mjs`):** moved `#settingsOpenSetupHelper` out of the General group to the very start of `#settingsNav`, under a new **Getting started** heading (`#settingsGettingStartedGroup`) placed above **General**. Button id, label, icon and open behavior are unchanged; no panel or wizard logic changed. The heading is hidden together with the button in `refreshSetupNav` and restored in `exitSetupUi`, so Advanced → All settings shows neither the entry nor an empty heading; settings search already hides the whole nav. No backend/schema change, no new network/model call, and `desktop/web/main.js` was regenerated from TypeScript.
- **Live evidence (Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `feat/settings-setup-helper-top`, debug exe 29,756,928 bytes at 2026-12-31 22:32:27; UIA checks; user settings/AI config backed up and restored):**
  - Normal Settings (title `Appearance`): `Getting started`, `Setup helper`, `General` and `Appearance` were present; top-coordinate order was `Getting started < Setup helper < General < Appearance`.
  - Clicking `Setup helper` opened the wizard with title `Set up Lekhok`.
  - Advanced → Basic settings → AI setup → All settings: `Setup helper` and `Getting started` were both missing/offscreen while `General` remained visible.
  - Skip exited the wizard; reopening Settings showed `Getting started` and `Setup helper` present again. Profile restored to `settingsVersion=4`, `setupHelperCompleted=true`, `showSetupOnStartup=false`, `theme=sunrise`, `startMinimized=true`.
- **Gate (2026-12-31, local; independent jobs run concurrently with separate target dirs, final bench test/predict rerun serial):** desktop Rust **257 passed / 5 ignored**; `npm ci` + build + **131 tests** (+1 `setup-helper.test.mjs` sidebar placement/hide-restore test); core `--all-targets` **222 passed / 2 ignored**; mobile `--no-default-features` **165 passed**; `predict_bench` **640 calls / 210 non-empty / 0 blocked** (p50 **0.1471** / p95 **0.3162** / mean **0.1426 ms**); bench **10 + 1** tests + `--check` PASS (175 samples p50 **0.004** / p95 **0.008** / p99 **0.016 ms**; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks PASS (LID 100% / coverage 100% / 60 cases); ablation PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed (+2 ignored)**; `cargo fmt --check` PASS six manifests; `verify-version 0.1.39-preview` PASS; Android privacy PASS; Android core sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, 35 up-to-date).
- **Limits:** no compatibility row **Verified**; no version bump/tag/release; prior Setup Helper limits (dictionary download/import busy lock static-test only; app permission toggles and dictionary pack install/remove not live-exercised) remain.

## 2026-12-31 — Setup Helper Basic expanded: keyboard, dictionary, ghost, Google Translate, proxy and app permissions (local + live)

- **Implemented (`desktop/src/main.ts`, `desktop/web/index.html`, `desktop/web/styles.css`, generated `desktop/web/main.js`):** expanded the Basic step (and Advanced → Basic) from 3 panels to all **9 non-AI panels** in Settings order: Appearance (theme), Ghost appearance (strength/color), Writing language / Bengali keyboard, Offline Dictionary, Keyboard shortcuts, Startup & window, Google Translate dictionary, Network & Proxy, and Apps accession permission. `BASIC_SETUP_PANEL_KEYS` drives panel visibility; a sticky **Basic section jump bar** (`#setupBasicJumps`) offers Appearance/Ghost/Language/Dictionary/Shortcuts/Startup/Translate/Network/Apps buttons that scroll to the matching existing panel (with reduced-motion support and scroll margin), plus a note that app permission changes, shortcut save/reset and dictionary pack changes apply immediately while other settings save with Save & finish. Choose/Basic descriptions were updated; Advanced still adds AI setup (Local/Cloud) and All settings. `openSetupHelper` now also loads shortcut catalog/live state, dictionary catalog/status/shared-dictionary status/suggestions and the detected apps list so every Basic panel is populated. **Helper-safe intermediate saves:** `collectDesktopSettings(commitSetup = false)` and `saveDesktopSettings(announce = false, commitSetup = false)` preserve the stored `setupHelperCompleted`/`showSetupOnStartup` flags and re-apply the staged Show on start up checkbox after intermediate saves (such as Shortcut Save/Reset all or app-tone change), so those actions cannot prematurely complete the helper or drop the checkbox; only `finishSetupHelper` calls `saveDesktopSettings(false, true)` to commit completion/show flag. **Dictionary busy guard:** `dictionaryDownloading`/`dictionaryInstalling` are tracked; `setupNavBusy()` includes them so Back/Next/Finish/Skip/close are disabled during a dictionary download or local file import, with refresh calls on start/end/error. Dictionary installs auto-enable meanings/typos in the backend; in setup mode the staged checkboxes and `desktopSettings` flags update directly without a full `loadDesktopSettings()` re-render (which would discard other staged controls), while shared-dictionary sync skips the settings reload in setup mode. No backend/schema change; no version bump.
- **Live evidence (Windows 11 x64, branch `feat/setup-helper-basic-all`, debug exe 29,756,928 bytes at 2026-12-31 22:18:14; UIA invoke/selection/toggle checks, user settings/AI config restored after tests):**
  - Fresh-like profile (`setupHelperCompleted=false`, `showSetupOnStartup=false`, `startMinimized=true`): Setup Helper Choose → Basic → title **Basic settings**.
  - All nine section jump buttons were present: Appearance, Ghost, Language, Dictionary, Shortcuts, Startup, Translate, Network, Apps; invoking the Dictionary jump succeeded. Controls were present for theme, ghost opacity/color, phonetic typing/Bengali input, dictionary install/meanings/typos/meaning-AI source, shortcut table/reset, Start with Windows/hidden, Google Translate toggle, proxy on/host/port/Test, and the apps master `suggestAllApps` checkbox (dynamic `appsList` is populated at runtime).
  - Shortcut **Reset all to defaults** inside Basic saved successfully while the helper remained open on Basic and `desktop-settings.json` stayed `setupHelperCompleted=false`, `showSetupOnStartup=false` (intermediate save did not complete the helper).
  - Deferred control test: toggling **Google Translate dictionary** On, then **Skip setup**, closed the helper and wrote `setupHelperCompleted=true`, `showSetupOnStartup=false`, with `googleTranslateWebEnabled` reverted to `false`.
  - Reopened via **Settings → Setup helper → Basic**, toggled Google Translate On, then **Save & finish**: helper closed with `setupHelperCompleted=true`, `showSetupOnStartup=false`, `googleTranslateWebEnabled=true`. Backup restored afterwards.
- **Gate (2026-12-31, local):** desktop Rust **257 passed / 5 ignored**; `npm ci` + build + **130 tests** (+2 static tests in `setup-helper.test.mjs`, existing Basic test expanded); core `--all-targets` **222 passed / 2 ignored**; mobile `--no-default-features` **165 passed**; `predict_bench` **640 calls / 210 non-empty / 0 blocked** (p50 **0.1506** / p95 **0.3003** / mean **0.1551 ms**); bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks PASS; ablation PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed** (+1 integration/1 doctest ignored); `cargo fmt --check` PASS six manifests; `verify-version 0.1.39-preview` PASS; Android privacy PASS; Android core sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- **Limits:** dictionary download/import busy lock was verified by static controller tests, not by starting a real dictionary download/import in live; no Live apps permission toggling or dictionary pack install/remove was exercised in this slice (existing panel actions remain). No compatibility row **Verified**; no version bump/tag/release.

## 2026-12-31 — First-run Setup Helper wizard (Basic/Advanced, Back/Next, Local/Cloud AI) (local + live)

- **Implemented (`desktop/src-tauri/src/main.rs`, `desktop/src/main.ts`, `desktop/web/index.html`, `desktop/web/styles.css`, generated `desktop/web/main.js`):** added a first-run Setup Helper inside the existing Settings sheet shell. `DesktopSettings` schema **4** adds machine-local `setupHelperCompleted` and `showSetupOnStartup` (both false for a fresh profile); legacy settings files without `setupHelperCompleted` migrate to completed=true so upgrades get no surprise popup, while fresh profiles start incomplete. `setup_helper_due()` is `!setup_helper_completed || show_setup_on_startup`; the main window is forced visible when setup is due even if `startMinimized` or `--minimized` would hide it. New command `desktop_set_setup_helper_state(completed, show_on_startup)` persists only those flags for Skip/close; Finish uses the normal `desktop_save_settings` path. Both flags are excluded from portable backups/Drive snapshots. The frontend auto-opens the helper in `init()` when due and adds **Settings → Setup helper** to reopen it. The wizard is a real multi-step flow with progress text and **Skip setup / Back / Next / Save & finish** controls: **Choose** requires Basic or Advanced before Next is enabled and never shows Finish; **Basic** reuses the real Appearance, Writing language and Startup panels (theme, writing language, Bengali layout/phonetic typing, Start with Windows, Start hidden in tray) with Back/Finish; **Advanced** runs Choose → Basic → AI setup → (Local or Cloud) → All settings. `AI setup` offers Keep off / Local AI / Cloud AI (BYOK) and does not download, call or enable anything by itself. The Local step reuses the existing **Local AI Model** panel (recommended catalog Install, Import pack from local `.lekhokmodel`/GGUF, Refresh, GPU); the Cloud step reuses **Cloud AI Model and BYOK** (provider presets, Base URL/model, Find models, password key field in Windows Credential Manager, Save config, explicit Test). Next from Cloud saves only AI configuration (no model/network call); Back/Next/Skip are disabled while a model download or local import is active (`catalogInstalling`/`localPackInstalling`). **All settings** shows the full existing Settings sidebar/panels so every advanced setting is reachable; Finish also saves AI config changes from that step. **Show on start up** checkbox is visible in every setup footer; Skip/X/Esc/backdrop persist the checkbox and mark completed while discarding other edits (theme/controls reverted); Finish saves all settings and closes. The sheet hides its sidebar and uses full-width setup styling until the All settings step, keeps keyboard focus/visible focus/accessible labels, and respects reduced motion.
- **Live evidence (Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `feat/setup-helper-wizard`, debug exe 29,756,928 bytes at 2026-12-31 21:44:49; controlled UIA invoke/selection/toggle checks on the real app UI; original user settings/AI config backed up and restored after tests):**
  - **Existing-profile migration:** after first launch of the new build, `desktop-settings.json` became `settingsVersion=4`, `setupHelperCompleted=true`, `showSetupOnStartup=false`; launching with the window forced visible (`--updated`) showed the editor with `setupSkip` absent (no helper popup).
  - **First-run launch with `startMinimized=true` and `setupHelperCompleted=false`:** the main window became visible despite start-minimized and the helper opened on **Set up Lekhok** (Choose) with Basic/Advanced radios, Skip visible, **Back disabled**, **Next disabled until a mode was chosen**, and Finish absent.
  - **Basic flow, Back/Next, Show on start up, Finish:** reopening from **Settings → Setup helper** gave title `Set up Lekhok`; select Basic → Next → title `Basic settings`; existing theme/writing-language/startup controls were shown. Select Dark, toggle **Show on start up** On, click **Save & finish**: sheet closed, file showed `settingsVersion=4`, `setupHelperCompleted=true`, `showSetupOnStartup=true`, `theme=dark`, while other settings were preserved (`startMinimized=true`, `assistEnabled=true`, `startWithWindows=true`).
  - **Startup with Show on start up:** relaunch auto-opened the helper (`title=Set up Lekhok`) with the checkbox On. Toggling it Off and clicking **Skip setup** closed the helper and wrote `setupHelperCompleted=true`, `showSetupOnStartup=false`, preserving `theme=dark` and `startMinimized=true`. Relaunching with `startMinimized=true` started hidden in the tray (no visible main window); launching with `--updated` forced the editor visible with `setupSkip` absent.
  - **Advanced navigation (UIA patterns):** from Basic step Back → `Set up Lekhok`; select Advanced → Next → `Basic settings` (Next visible, Finish absent) → Next → `AI setup` (Keep off / Local AI / Cloud AI radios present); select Local AI → Next → `Local AI Model` (Import pack, Refresh, GPU controls present) → Back → `AI setup`; select Cloud AI → Next → `Cloud AI Model and BYOK` (provider preset, API key field, Save config, Test controls present) → Next → **All settings** (title `Appearance`, full Settings sidebar present) → Back → `Cloud AI Model and BYOK` → **Skip setup** closed and preserved `theme=sunrise`, `startMinimized=true`, `completed=true`, `showOnStartup=false`.
  - **No automatic AI/network work on opening/navigation:** `openSetupHelper` loads settings/config/catalog/status only; static test asserts it does not invoke `ai_run`, `ai_list_models`, `model_catalog_install`, `local_model_install`, `saveAiConfig`, `testAi`, `installCatalogModel` or `installLocalPack`.
- **Gate (2026-12-31, local):** desktop Rust **257 passed / 5 ignored** (+1 `setup_helper_state_tracks_fresh_legacy_and_startup_show`; backup-snapshot test also asserts helper fields excluded); `npm ci` + build + **128 tests** (+5 new `setup-helper.test.mjs` static/UI-markup tests); core `--all-targets` **222 passed / 2 ignored**; mobile core `--no-default-features` **165 passed**; `predict_bench` **640 calls / 210 non-empty / 0 blocked** (p50 **0.1468** / p95 **0.2843** / mean **0.1465 ms**); bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.007 ms**; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks PASS; ablation PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed** (+1 integration/1 doctest ignored); `cargo fmt --check` PASS six manifests; `verify-version 0.1.39-preview` PASS; Android privacy PASS; Android core sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- **Limits:** real Local model download/import and real Cloud BYOK key entry/save were not run inside the wizard during this live pass (to avoid a large model download and overwriting the user's stored credential); both steps reuse the existing Local AI Model / Cloud AI Model and BYOK panels and commands, and live checks verified their controls appear and navigation works. Existing upstream Local/Cloud flows retain their prior evidence. No compatibility row **Verified**; no version bump/tag/release.

## 2026-12-31 — Caret Reply and New actions with prompt field (local + live)

- **Implemented (`assist.rs`, `main.rs`, `caret-menu.html`):** added **Reply** and **New** to the caret action menu (10 actions total; picker keys 9 = Reply, 0 = New). `MENU_REPLY_INSTRUCTION` drafts only a reply body from the selected text, whole message text, or clipboard text after an explicit empty-field clipboard tick; it never sends surrounding context/window reference. Reply results use `PendingMenuAction::Reply`, `menu_action_can_apply*` is false, `caret_apply_inner` refuses with `Reply drafts are copy-only. Use Copy instead.`, and the result payload carries `copyOnlyHint: "Reply ready — Copy it, then paste it into your compose field."`. `MENU_NEW_INSTRUCTION` sends the user's bounded prompt (`MENU_PROMPT_MAX_CHARS = 2000`, trimmed in memory by `bound_menu_prompt`) as the action text with no field/context/reference; an empty prompt is refused. New results become `Selection` when text is selected, `Insert` when the writable focused field is blank, or `WholeField` when non-empty; read-only selections remain Copy-only and unknown whole-field writers stay Copy-only. `menu_text_is_blank` treats whitespace and zero-width placeholders (U+200B/200C/200D/2060/FEFF/FFFC) as blank for menu scope/empty/Insert detection, fixing Chrome/Gmail empty Compose bodies (U+FFFC + newline) and WhatsApp empty composers. Both Reply and New run app/field/privacy gates plus `PrivacyPolicy::check` and `prose_has_sensitive_data` before any request (`Sensitive content is never sent.`); prompt/source/result text is never traced or persisted. The menu UI adds the prompt textarea (`maxlength=2000`, Run disabled while blank, clipboard row hidden for New, prompt-active result sizing) and keyboard Enter/Escape handling; focusing the prompt calls `caret_menu_prompt_editing(true)` (temporarily clears `WS_EX_NOACTIVATE`, activates the panel, remembers the prior foreground HWND) and Run/close/blur calls `(false)` (restores foreground, re-asserts `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` plus `SetWindowPos(HWND_TOPMOST, SWP_FRAMECHANGED)`), while the menu key hook bypasses keys during prompt editing. The hook tracks Shift/Ctrl/Alt from hook events (`MENU_MODIFIERS`) with `GetAsyncKeyState` fallback so Ctrl+C works reliably. `read_whole_text_for_surface` resolves the focused, process-owned WebView2 child before generic descendant walks; `focused_webview_child` is tried before the generic walk for foreground hosts and uses a short focus-validated thread-local cache (cutting WhatsApp Apply from ~8.2 s to ~3.7 s in the debug build).
- **Live evidence (Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `feat/caret-reply-new-actions`, final debug exe 29,745,664 bytes at 2026-12-31 20:49:13, OpenCode Go `deepseek-v4.1-flash-fast`, scratch docs/drafts only, nothing sent):**
  - **Notepad++ 8.6.2 (keyboard):** Ctrl+Shift+Space → F4 → digit 0 selected New (`ACTION New Draft new text from a prompt`); Enter on an empty prompt activated the panel for prompt input (`fg` = menu pid 23600); typed prompt; Enter with the prompt ran to a 56-char result (`Just a quick reminder that the invoice is due on Friday.`); spaced Ctrl+C copied the preview exactly; Enter applied the whole field (56 chars exact match, panel closed, `caret apply ok`). Digit 9 Reply produced a 171-char copy-only draft (`Apply` disabled), spaced Ctrl+C matched the preview, field unchanged at 58 chars. Sensitive prompt `card 4111 1111 1111 1111` → `Sensitive content is never sent.` with no result; Reply on a source containing a card number → `This field is not available.` with no result.
  - **Gmail (user's logged-in Chrome, Compose only, scratch draft discarded, nothing sent):** empty Compose body reported `scope=empty chars=2` (U+FFFC placeholder), prompt typed, New Run gave Apply enabled with a 380-char preview; Apply closed the panel and Gmail read-back was 384 chars = same text with 4 LF→CRLF paragraph breaks; draft discarded. Reply on a 54-char selection was copy-only (53-char draft, Apply disabled), Copy matched the preview, body text unchanged; Gmail window closed.
  - **WhatsApp Desktop 2.2649.103.0 (user-paired self “Message yourself” chat, draft restored, nothing sent):** Reply on the 18-char composer draft produced a copy-only 54-char draft, Copy matched the preview, draft unchanged. Reply on the empty composer with clipboard `Could you send the report by Friday?` produced a copy-only 36-char draft, Copy matched, composer stayed empty. New on the empty composer: prompt typed via temporary panel activation (foreground = menu pid 23600), Run preview 125 chars, Apply closed the panel (`caret apply ok`) and the composer equaled the 125-char preview exactly; draft restored to `hello how  are you`.
  - **Chrome read-only local page selection:** `scope=selection chars=84 ... read-only`; status `Ready — read-only selection. Preview, then Copy (Apply is disabled).` Reply produced a 77-char copy-only draft with `Reply ready — Copy it, then paste it into your compose field.`; Apply disabled, Copy matched preview exactly; heading + paragraph text unchanged; test window closed.
- **Gate (2026-12-31, local):** desktop Rust **256 passed / 5 ignored** (+1 test `reply_and_new_actions_are_explicit_and_copy_safe` covering instructions, prompt bound/blank handling, Reply never applying, New apply capability for Selection/Insert/WholeField, Unknown/read-only paths, placeholder matching and hook modifier bits); npm ci + build + **123 tests** (+1 static caret-menu test); core `--all-targets` **222 passed / 2 ignored**; mobile core `--no-default-features` **165 passed**; `predict_bench` **640 calls / 210 non-empty / 0 blocked** (p50 **0.1565** / p95 **0.3674** / mean **0.1764 ms**); bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.008 ms**; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks PASS; ablation PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed** (+1 integration/1 doctest ignored); `cargo fmt --check` PASS six manifests; `verify-version 0.1.39-preview` PASS; Android privacy PASS; Android core sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- **Limits:** no compatibility row **Verified**; no version bump/tag/release. Prompt typing intentionally requires temporary panel activation and returns to the non-activating state on Run/close. Word 2007 legacy/matrix, IntelliJ (skipped per user request), modern Word/other apps and Android device tests remain unchanged/unverified.

## 2026-12-31 — WhatsApp mouse-click Apply fix: non-activating caret menu (local + live)

- **Root cause:** `create_caret_menu` set `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` once, but Tauri reset the runtime ex-style to `0x00040118` (`WS_EX_APPWINDOW`, neither NOACTIVATE nor TOOLWINDOW). Clicking Run/Copy/Apply activated the panel on WinUI WebView2 hosts; WhatsApp's composer lost WebView2 keyboard focus and the paste fallback failed (`The field did not accept the full replacement.`).
- **Fix:** `apply_caret_menu_noactivate_style` asserts `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` and clears `WS_EX_APPWINDOW` before and after each show; `show_caret_menu_window` uses `ShowWindow(SW_SHOWNOACTIVATE)` + `SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE|SWP_NOMOVE|SWP_NOSIZE|SWP_SHOWWINDOW)` so the panel stays above other topmost hosts without taking foreground; `hide_caret_menu_window` calls `ShowWindow(SW_HIDE)` plus `window.hide()` (Tauri `hide()` no-oped after manual Win32 show); `restore_hidden_caret_menu` uses the same show helper; `caret_apply_inner` reads the fresh field while the non-activating panel is visible and hides only as a fallback, so target focus is preserved through Apply. New test `caret_menu_stays_nonactivating`.
- **Live verification (Windows 11, branch build 29,719,040 bytes at 19:17:26, OpenCode Go `deepseek-v4.1-flash-fast`, scratch draft/doc, restored, nothing sent):**
  - **WhatsApp Desktop 2.2649.103.0 mouse-click flow:** after show exstyle `0x08000198` (`noactivate=True`, `topmost=True`, `toolwindow=True`); foreground stayed WhatsApp (pid 14540) through show, Run, Copy and Apply; menu `scope=field chars=18`; Run → `Review…`; Copy preview `Hello, how are you?` (19); mouse Apply closed the menu at 100 ms; composer read back exactly 19 chars; trace `clipboard paste chars=19`, `caret apply ok`; original draft `hello how  are you` restored.
  - **WhatsApp keyboard flow regression:** chord → Enter Run → Enter Apply still passes (review 7400 ms, menu closed 100 ms, composer exactly 19 chars, `caret apply ok`, draft restored).
  - **Notepad++ 8.6.2 mouse-click smoke:** menu `scope=field chars=70`, foreground stayed Notepad++; mouse Run/Copy/Apply worked, menu closed, field exact 70→73 (`Hello writer, this Notepad++ draft sentence requires friendly rephrasing.`), `caret apply ok`.
- **Remaining:** IntelliJ skipped per user request (opt-out); modern Word not installed; Notepad++ selection scope via UIA; no compatibility row **Verified**; no version bump/tag/release.
- **Gate (branch `fix/whatsapp-menu-noactivate`):** desktop Rust **255 passed / 5 ignored** (new `caret_menu_stays_nonactivating`); core `--all-targets` **222 / 2 ignored**; mobile core **165**; FFI **12 / 1 ignored + 2 conformance**; windows-ime **23**; bench **10 tests + `--check` PASS** (175 samples p50 0.002 / p95 0.004 / p99 0.009 ms, mismatches next=137 typos=0 grammar=0); Android `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21); npm build + **122 tests**; Android privacy, core sync, `verify-version 0.1.39-preview`, `cargo fmt --check` (six manifests) PASS. Parallel: desktop+core/mobile, FFI/IME, Android, npm/scripts; bench alone; Git serial.

## 2026-12-31 — Gmail/Chrome/WhatsApp live matrix + WebView2 composer Apply fix (local + live)

- **Live checks on build `c0b41fc` (debug exe 29,704,192 bytes at 18:05:38, OpenCode Go `deepseek-v4.1-flash-fast`, scratch draft/fields only):**
  - **Gmail live (user's logged-in Chrome, Compose only, scratch draft discarded, nothing sent):** Subject 58 → 61 chars (`Please review the quarterly report and provide your feedback.`) exact match; Message Body contenteditable 66 → 88 chars (`Hello writer, this sentence in the Gmail draft needs to be rephrased in a friendly tone.`) exact match. Both opened `scope=field`; Apply wrote the previewed text into Gmail, then the draft was discarded and the Gmail window closed (the user's Facebook window was untouched).
  - **Google Chrome final-build re-check (clean test profile):** textarea whole-field 60 → 75 exact, selection-scope 75 → 73 exact, contenteditable 76 → 90 exact (matches the earlier-build Chrome pass).
- **WebView2/WhatsApp defect found and fixed (branch `fix/webview-apply`):**
  - **Root cause:** WinUI WebView2 hosts (WhatsApp Desktop) report only the WinUI composition Pane on `GetFocusedElement()`; the focused composer Edit lives in the app's direct `msedgewebview2.exe` child. The reader resolved it via `focused_webview_child`, but `exact=true` from its TextPattern selected `ApplyPath::UiaText`, and the writers re-read `GetFocusedElement()` (the Pane), so Apply failed (`the focused text or selection changed` / `The field did not accept the full replacement`). `read_focused_field_inner` now sets `ApplyPath::ValuePattern` when `used_webview`.
  - **ValuePattern writer:** new `value_pattern_target()` resolves the focused host/child with host-app ownership, password and foreground checks (`process_parent_pid` validates direct `msedgewebview2.exe` children; accepts a WebView2 child foreground); `set_value_pattern_field()` keeps direct host ValuePattern `SetValue` for normal fields and for WebView2 children falls back to verified input on the focused composer: `send_select_all()` (SendInput Ctrl+A) + `insert_accepted_text(replacement, false)` (clipboard paste/Unicode), then polls the ValuePattern up to 1.2 s until it equals the replacement. New test `webview_composer_uses_value_pattern_writer` covers the path.
  - **Diagnostics:** `caret_apply()` wraps `caret_apply_inner` and logs metadata-only `caret apply ok` / `caret apply failed: <static error>`; mismatch branches log `focused_field_meta` (app, writable, target, path, exact, whole/selection lengths — never text).
- **Live WhatsApp Desktop check (2.2649.103.0, user-paired account, self "Message yourself" chat, draft restored, nothing sent; fix build 29,718,016 bytes at 18:57:51):** draft `hello how  are you` (18 chars); `Ctrl+Shift+Space` opened `whatsapp.root` `scope=field chars=18`; Enter ran Run (preview `Hello, how are you?`, 19 chars, screenshot `live-whatsapp-kb-preview.png`); Enter applied (`clipboard paste chars=19`, `caret apply ok`); composer read back exactly `Hello, how are you?` (19 chars); original draft restored afterwards. **Caveat:** verified flow is the keyboard flow (chord → Enter → Enter). Mouse-clicking the menu's Run/Apply buttons activates the panel on this WinUI host, so the WebView2 composer loses keyboard focus and the fallback paste cannot verify; the field stays unchanged and Apply returns `The field did not accept the full replacement.` — mouse-click Apply on WhatsApp remains a gap in this slice (fixed in the non-activating caret-menu section above).
- **Still blocked/untested:** IntelliJ IDEA (`disabledApps` includes `idea64`; refused by design; skipped per user request); modern Microsoft Word (not installed; only Word 2007 exists and was tested); Notepad++ selection scope (UIA exposes no Scintilla selection; whole-field path verified); no compatibility row **Verified**; no version bump, tag or release.
- **Gate (branch `fix/webview-apply`):** desktop Rust **254 passed / 5 ignored**; core `--all-targets` **222 / 2 ignored**; mobile core **165**; FFI **12 / 1 ignored + 2 conformance**; windows-ime **23**; bench **10 tests + `--check` PASS** (175 samples p50 0.005 / p95 0.009 / p99 0.016 ms, mismatches next=137 typos=0 grammar=0); Android `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21); npm build + **122 tests**; Android privacy, core sync, `verify-version 0.1.39-preview`, `cargo fmt --check` (six manifests) PASS. Parallel: desktop+core/mobile, FFI/IME, Android, npm/scripts; bench alone for latency isolation; Git serial.

## 2026-12-31 — caret-menu Apply live matrix + terminal read-only fix (local + live)

- **Terminal defect found and fixed:** Windows Terminal's `TermControl` exposes a UIA TextPattern whose document range reports `IsReadOnly=False`. The caret menu treated it as a writable whole-field (`scope=field chars=520`) and would have offered Apply that types into the shell, contradicting the policy that terminals stay Copy-only/unsupported. New `is_terminal_app` / `is_terminal_surface_class` / `is_terminal_surface` helpers mark Windows Terminal, conhost/OpenConsole and common terminal app/class names (`TermControl`, `ConsoleWindowClass`, `CASCADIA_HOSTING_WINDOW_CLASS`, WezTerm/mintty/Alacritty/PuTTY/kitty) read-only in the shared writable probe, `read_focused_field_inner`, `read_selection_field`, `focused_read_only_surface` and `read_caret_surface`. Terminals no longer get ghost/AI auto suggestions or whole-field menus; a selection opens a read-only selection menu with Copy enabled and Apply disabled; no selection shows the read-only notice.
- **Live Windows Terminal check (PowerShell 5.1, final debug exe):** no selection → read-only notice toast `This view is read-only. Select text to use actions, then copy the result.`, no menu (`caret menu: read-only surface needs a selection`); `Ctrl+Shift+A` selection (4157 chars) → menu `scope=selection chars=4157 selection=true`, status `Ready — read-only selection. Preview, then Copy (Apply is disabled).`; Run → `Read-only selection — Copy the result. Apply is disabled.` (Apply disabled, Copy enabled, preview 254 chars); Copy matched the preview exactly; no Apply; terminal unchanged.
- **Live field-family matrix (Windows 11 x64, final debug exe 29,704,192 bytes built 2026-12-31 17:44:05, OpenCode Go `deepseek-v4.1-flash-fast`, scratch documents/pages/test exe only):**
  - **Notepad++ 8.6.2 (Scintilla `ApplyPath::Scintilla`):** 70-char scratch document → `scope=field chars=70`, preview 84 chars; Apply replaced the document with exactly the preview (Ctrl+A/C verified), title modified, closed without saving.
  - **Windows 11 Notepad (RichEdit/UIA):** 68-char scratch document → preview 73 chars; Apply exact match, title modified; Ctrl+Z undo restored, scratch tab closed.
  - **Microsoft Word 2007 12.0 (legacy Word COM path):** 65-char text (66 with paragraph mark) → preview 86 chars; Apply exact match in the document text; closed without saving and quit.
  - **Win32 EDIT / ValuePattern (local WinForms test exe, trace `exact=false`):** whole-field 60→75 (earlier build) and 75→77 (final build) exact; empty-field clipboard Insert (`scope=empty chars=0`) produced 61 chars (earlier build) and 59 chars (final build) exact.
  - **WinForms RichTextBox (no UIA text/value pattern; Pane only):** Run shows the preview; Apply disabled with `Copy only — this field can't be edited safely.`; Copy returns the preview exactly; field unchanged.
  - **Microsoft Edge (Chromium, clean test profile):** textarea whole-field 60→77 exact; textarea selection-scope 77→75 exact (`scope=selection`); contenteditable page 76→79 exact; local `<canvas>` page → read-only notice, no menu.
  - **Google Chrome (clean test profile, build 29,701,632 bytes at 17:10 containing the same Apply code before the terminal guard):** textarea whole-field, selection-scope and contenteditable whole-field applied the previewed text via real menu clicks.
  - **Canvas custom-drawn surface:** no editable field; `Ctrl+Shift+Space` shows the read-only notice, no whole-field menu.
- **Not tested / blocked:** Gmail live (requires a Google account; the user browser profile was not used; Chromium textarea/contenteditable stand-ins passed); WhatsApp Desktop 2.2649.103.0 loads at its QR sign-in screen (logged out; 87.5% near-white, QR-like center) so no composer existed to test and no account was paired; IntelliJ IDEA 2026.2.1 is opted out in saved settings (`disabledApps: ["dbeaver","idea64"]`), so the toggle was refused for `idea64` by design and no IDE test was run without changing user settings. No compatibility row becomes **Verified**; no version bump, tag or release.
- **Gate (final build, branch `fix/terminal-read-only`):** desktop Rust **253 passed / 5 ignored** (new `terminal_surfaces_are_read_only_and_never_whole_field`); core `--all-targets` **222 passed / 2 ignored**; mobile core **165**; FFI **12 / 1 ignored + 2 conformance**; windows-ime **23**; bench **10 tests + `--check` PASS** (175 samples p50 0.002 / p95 0.004 / p99 0.008 ms, mismatches next=137 typos=0 grammar=0); Android `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21); npm build + **122 tests**; Android privacy, core sync, `verify-version 0.1.39-preview`, `cargo fmt --check` (six manifests) PASS. Parallel jobs: desktop/npm/scripts, core/mobile, FFI/IME and Android ran concurrently; bench ran alone to keep latency measurement isolated; Git operations serial.

## 2026-12-31 — caret-menu Apply path per field family (local + live Notepad++)

- **Failure fixed:** whole-field caret-menu Apply in Notepad++ returned `Could not apply: The field no longer exposes an editable value.` The menu snapshot could come from `last_surface_field()` → `menu_field_from_surface()` with `exact=false` (no selection), and at Apply `apply_whole_field()` dispatched on `!field.exact` into `set_value_pattern_field()`, which fails because Scintilla exposes no UIA ValuePattern.
- **Explicit writer capability:** new `ApplyPath` (`UiaText`, `ValuePattern`, `Scintilla { hwnd }`, `LegacyWord`, `Unknown`) is stored on every `FocusedField` by the reader that actually read the field and carried in `PendingMenuResult`. `field_matches_pending()` requires the same `ApplyPath` for whole-field actions, so a fresh read that resolves a different reader is refused as stale instead of applying through the wrong writer.
- **Scintilla reader fallback:** `foreground_scintilla_field(with_whole, require_writable)` resolves the Notepad++/SciTE Scintilla child from the foreground window with app/privacy/site/writable checks; used by `read_focused_field_whole()` (menu snapshot) and `read_focused_field_for_meaning()` (deduplicated). `menu_field_from_surface()` derives `ApplyPath::Scintilla { hwnd }` for a Scintilla surface and marks it exact (no-selection whole-field safe); other surfaces stay `ApplyPath::Unknown` unless a specific reader is known.
- **Apply execution:** `apply_whole_field()` dispatches on `ApplyPath`: Scintilla (`apply_scintilla_whole_field` re-reads the whole document via `read_scintilla_whole_text`, requires equality with `original`, `select_all_scintilla`, Unicode insert, then polls re-read up to 1.2 s until it equals `replacement`), UIA Text (existing `select_all_uia_field` + insert), ValuePattern (existing `set_value_pattern_field` + read-back), Legacy Word (existing COM path), Unknown refused with `This field cannot be replaced safely. Copy the result instead.` Empty-field Insert on a ValuePattern field uses `SetValue` with read-back verification.
- **Copy-only UX:** `canApply` now uses `menu_action_can_apply_with_path()` (whole-field requires a known `ApplyPath`). Writable fields without a safe path show **Apply disabled** with `Copy only — this field can't be edited safely.` instead of failing after Run.
- **Gate (local code/build):** desktop Rust **252 passed / 5 ignored**; `npm run build` + **122 tests passed**; `cargo fmt --check` PASS. New tests cover `surface_apply_path`/`surface_exact_flag`, `menu_action_can_apply_with_path` (Unknown vs Scintilla/UIA/ValuePattern, selection/insert unaffected, read-only), whole-field `field_matches_pending` path-mismatch refusal, and source-level dispatch checks (no `!field.exact` fallback, Scintilla verified replace, whole-field reader fallback).
- **Live named-app check (2026-12-31, Windows 11 x64, debug exe 29,701,632 bytes, Notepad++ 8.6.2, OpenCode Go `deepseek-v4.1-flash-fast`):** 157-char scratch document in a fresh Notepad++ instance; `Ctrl+Shift+Space` opened the caret menu on the caret (`scope=field chars=157`); Run (Neutral) produced the preview `Entire field · 157 → 164 chars`; Enter/Apply replaced the document; status bar length 164, title modified, document text equaled the preview; no `Could not apply` error. Scratch file was closed without saving.
- **Not run in this slice (follow-up live matrix in the section above):** other field families in the live matrix (Chrome/Gmail, Edge, Win32 Edit/ValuePattern, WebView2/WhatsApp, RichEdit/Notepad/Word, legacy Word 2007 regression, canvas/IntelliJ/terminal Copy-only behavior) were not re-run in this slice; selection-scope Apply and empty-field Insert were not re-verified live; no compatibility row becomes **Verified**; no version bump, tag or release.

## 2026-12-31 — correction-aware fast AI suggestions (local)

- **One correction-aware AI request:** the automatic OS ghost now uses `AiAction::Assist` for cloud and local models (`run_ai`), replacing the separate `Continue` ghost plus automatic `Grammar` proofread calls. `assist_instruction` asks the model to fix only clear spelling, grammar and punctuation errors (preserving names, numbers, URLs and mixed Bengali/English words) and then continue; cloud `instruction_for(Assist)` and `local_instruction(Assist)` use the supplied ghost instruction verbatim (Qwen3 `/no_think` stays at the end of the user turn). `Continue` stays for explicit callers and appends custom variant text locally.
- **Span-scoped fixes first, continuation from corrected text:** `core::ai::split_assist` aligns the answer to single-token same-script edits (≤4 tokens, ≤40 chars each, no control characters; guards against token splits, all-token rewrites and unsafe alignment) and separates the continuation. The OS worker shows AI-only fix chips (`OfferOrigin::AiFix`, non-overlapping, local fixes remain primary and overlapping AI spans are dropped) and stores the continuation under the *corrected* line's fingerprint, so it paints at once once accepted chips or the writer's own edits make the line match; it is never previewed on the uncorrected line. Preview/accept parity, suffix, stale, privacy, incognito and disabled-app gates are unchanged.
- **Editor:** new `inline_ai_assist` command and `runAiInline` call one bounded `Assist` request on the focused tail (≤320 chars, word-aligned) instead of whole-document Grammar. `alignCorrections` produces AI chips at full-editor positions; the AI continuation ghost shows only when no local suggestion exists, no chip is pending and the editor matches `prefix + correctedTail`; `Tab` appends exactly the previewed suffix (`acceptAiContinuation`); typing/Esc clears the cached AI ghost.
- **Speed:** one automatic AI request per pause instead of two (the legacy standalone `maybe_proofread` lane is no longer scheduled; explicit `Ctrl+Shift+G/T` and caret-menu proofread keep using `Grammar`). Local packs size their output budget to the echoed corrected line (`ghost_token_budget`, `proofread_token_budget`); cloud requests keep the 512-token ceilings (`GHOST_MAX_TOKENS`/`PROOFREAD_MAX_TOKENS`) because a live check showed a 63-token budget returning empty `TokenLimit` answers from OpenCode Go `deepseek-v4.1-flash-fast` and fallback `gpt-6-luna`. Editor `INLINE_AI_IDLE_MS` 1800 → 600 ms; local warm idle gates 350/600/1500 → 250/400/900 ms (cold gate stays 1600 ms); legacy proofread idle 650 → 350 ms and min interval 1200 → 600 ms. The opt-in parallel pass now runs the combined Assist pass beside local fixes (default off); AI stays on background threads, typing cancels and stale-drops results, and keystrokes are never blocked.
- **Accept rewrite hardening:** accepting a replacement that starts earlier in the line deletes in verified 3-key chunks (UIA-confirmed before inserting; `delete_for_accept`/`delete_progress`) instead of one rapid Backspace burst, and the assist loop skips intermediate field text while an accept is in flight (`ACCEPTING`/`AcceptingGuard`).
- **Settings copy and README** describe correction chips first, corrected-text continuation and that parallel AI never blocks typing.
- **Gate (2026-12-31, local code/build):** core `--all-targets` **222 passed / 2 ignored**; desktop Rust **248 passed / 5 ignored**; `npm run build` + **121 tests passed**; mobile core **165**; FFI **12 / 1 ignored + 2 conformance**; windows-ime **23**; bench **10 tests + `--check` PASS**; Android `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21); Android privacy, Android core sync, `verify-version 0.1.39-preview`, `cargo fmt --check` (six manifests) PASS. New tests cover `split_assist` (English/Bengali/mixed, rewrite/token-split/script/all-token guards), `analyze_assist` (fixes + continuation, correction-only, bare-continuation fallback, rewrite rejection), local ghost instruction + Qwen3 `/no_think` placement, token budgets, correction-aware instruction, editor AI ghost ordering/sync, cloud ceiling retention and chunked delete progress. PR #146 merged as `2eacc6c`; the follow-up budget + accept-hardening commit is on `fix/cloud-ghost-token-budget`.
- **Live BYOK smoke (2026-12-31, debug build 29,698,048 bytes, OpenCode Go `deepseek-v4.1-flash-fast`, Windows 11):**
  - 63-token cloud budget: `AI stream failed: The model used its output budget before returning text` for `deepseek-v4.1-flash-fast` and fallback `gpt-6-luna` (`AI done ok=false total=2438 ms`). After restoring 512 tokens: `AI request ... max_tokens=512` → `AI done ok=true first_token=Some(1108–1217 ms) total=1167–1273 ms` in steady runs (one cold run `first_token=Some(6093 ms) total=6117 ms`), one request per pause.
  - Notepad 11 restored-tab scratch check: overlay showed `[ Their → They're ] AI FIX` above `Their going to the park`; accepting in Notepad 11 corrupted the line because the host dropped part of the synthetic Backspace burst (now mitigated by chunked verified deletes, but Notepad 11 synthetic accept remains unverified).
  - Notepad++ 8.6.2 temp-file check: typed `Their going to the park`; AI returned `source=ai-fix fix=true`; Tab accept rewrote the line exactly to `They're going to the park` (Scintilla line lengths 23→20→17→14→11→8→5→3 then 25 after insert); the next automatic request (base 25 chars) completed `ok=true first_token=1346 ms total=1356 ms` and offered the closing period from the corrected text (one automatic request per pause).
- **Not run / Untested:** no live local-model request (no `.lekhokmodel` pack installed on this host); full-window editor AI ghost not live-checked; Chrome/Word checks not run; accepting an AI fix in Windows 11 Notepad remains unreliable due to synthetic Backspace handling; no latency percentile gate added. No compatibility row becomes **Verified**; no version bump, tag or release.

## 2026-12-11 local-model memory (local)

- The perf probe now reports process working set before load, after load, the
  Windows peak, and the working set after idle unload.
- **CPU**, Qwen3 0.6B Q8_0, 4K context: 4 MB before, **1,125 MB loaded**,
  **1,126 MB peak**, **8 MB after unload**.
- **Vulkan** on the Intel UHD 630: 4 MB before, **1,679 MB loaded**,
  **1,756 MB peak**, **243 MB after unload**. The Vulkan driver retains memory
  after the model and context are freed.
- The optional 0.6B candidate is **far above the Phase 2 ≤250 MB Tier 1
  ceiling**. The idle unload works for the CPU path; battery and a smaller Tier
  1 memory result remain open.
- Trace: `bench/traces/local-model-2026-12-11.json` (also carries the timing
  rows). This run's timings are not a new best: CPU 62 ms / 18.72 tok/s and
  Vulkan 137 ms / 7.88 tok/s on a busier host; the 2026-12-10 trace remains the
  timing reference.
- **Tests:** desktop 62 passed, 3 ignored; fmt PASS. Probe-only change; no
  named-app UI run and no compatibility row Verified.

## 2026-12-11 desktop caret menu clipboard and keys (local)

- **Clipboard fallback:** opt-in checkbox in the caret menu, enabled only when
  the focused line is empty. Run reads the clipboard only for that explicit
  action, trims and bounds it to 4,000 characters, and runs it through the same
  privacy and secret guards as field text. A non-empty field refuses the
  fallback; the clipboard is never stored.
- **Enter/Esc:** a temporary low-level hook exists only while the menu is
  visible. Enter asks the panel to run the selected mode, Esc closes it, and any
  other key closes the menu and continues into the app. Modifier-only keys are
  ignored. The hook is removed on hide, run, app switch, disabled setting,
  sensitive field, or no focused surface.
- **Stale-result guard:** closing or re-showing the menu increments a
  generation; a model result that returns afterwards is dropped.
- **App switch:** the menu closes when the focused app or surface changes,
  becomes sensitive, or is disabled.
- **Tests:** desktop **62 passed, 0 failed, 3 ignored** (+2: clipboard
  eligibility and char-bounded trimming); web build + 3 tests; fmt PASS.
- **Installer:** `scripts/verify-tsf-bundle.ps1` **PASS**;
  `Lekhok_0.1.3_x64-setup.exe`, 11,083,492 bytes, SHA-256
  `2B4D3FC530DBAA3E9290F66757953B68610C6D0867D91B596F002EB4E5444E5E`;
  staged/release TSF DLL
  `30E05547FE820FB94F85B437AA39F6270E077810C982FECCFA60262BB2075581`.
  Unsigned preview.
- **Not run:** a live Notepad/Chrome/Word focus/caret check, a real clipboard
  source, or Enter/Esc with the hook installed. No row is Verified.

## 2026-12-10 desktop Vulkan runtime and cache reuse (local)

- **Bundled runtime:** the upstream llama.cpp `b12359` pre-release is built
  from the pinned `v1.0.0` commit `b1b770d`; its Windows x64 Vulkan asset
  (SHA-256 `e8d18c6e4210cca87e7307c2ea78363ac8d158e4e1397358ec96ab70b53a0d5e`)
  is reduced to the six DLLs Lekhok loads and committed under
  `desktop/src-tauri/resources/runtime/llama.cpp-v1.0.0-b1b770d-vulkan/`.
  `SOURCE.txt` records every file hash; `scripts/fetch-windows-llama-vulkan.ps1`
  reproduces the folder.
- **Loader:** supports both the source CPU layout (`ggml-cpu.dll`) and the
  upstream plugin layout (`libomp.dll`, `ggml-cpu-x64.dll`,
  `ggml-vulkan.dll`). `libomp.dll` loads first; the plugins are registered by
  `ggml_backend_load_all_from_path`, never raw-loaded.
- **GPU state:** `LocalModelStatus` now reports `gpuActive` (the actual load),
  so Settings distinguishes “Vulkan GPU” from “CPU fallback (GPU load failed)”.
- **Cache reuse (defect fixed):** `ensure_model_file` re-extracted and hashed
  the whole pack on every inference call, costing ~70 s per call on this host.
  The cached GGUF is now hashed once per session (length and SHA-256 against
  the manifest) and reused; a tampered or partial cache is re-extracted. Tests
  cover reuse, tamper and truncation.
- **Measurement:** `bench/traces/local-model-2026-12-10.json`; i7-8700K,
  16 GB, Intel UHD 630 (driver 31.0.101.2140), Windows 11 26200, Qwen3 0.6B
  Q8_0.
  - CPU: warm first token **62 ms**, **16.02 tok/s** decode, 128 tokens in
    8.05 s.
  - Vulkan: warm first token **88 ms**, **11.62 tok/s** decode, 128 tokens in
    11.10 s; `gpu_active` true.
  - First call (cache hash + model load + prefill): CPU 49.9 s, Vulkan 52.6 s.
    The host had only ~2.7 GB free, so this is a load/contention number, not a
    quiet-host latency claim.
  - The Intel iGPU is slower than the CPU for this 0.6B Q8 model; GPU stays
    default-off. No discrete-GPU result.
- **Fallback:** a live run with the GPU toggle on and no Vulkan directory
  completed on CPU, reported `gpu_active=false`, and returned non-empty output.
- **Tests:** desktop **60 passed, 0 failed, 3 ignored** (+6 passed: two cache
  tests and four runtime-layout tests; +2 ignored: the perf probe and the
  fallback probe); web build + 3 tests; core 156/2 ignored; mobile 132; IME 23;
  FFI 12 unit + 2 conformance/1 ignored; bench PASS; Android debug build;
  privacy guard PASS; fmt PASS.
- **Installer bundle:** `scripts/verify-tsf-bundle.ps1` **PASS**; the generated
  NSIS script contains the TSF payload plus the Vulkan runtime DLLs, `LICENSE`
  and `SOURCE.txt`, and every runtime hash matches `SOURCE.txt`. Installer
  `Lekhok_0.1.3_x64-setup.exe`, 11,091,012 bytes, SHA-256
  `1F1A97082AF48A6D1B247ADAB658D01B9217814A8F351B261479D6151C6DEA7D`;
  staged/release TSF DLL SHA-256
  `AABCB9D6C97DD5EA231743C073B257BE9D1BE52A9522B8E24ADE700EEF3342A9`.
  Unsigned preview: `WINDOWS_CERTIFICATE_PFX_BASE64` is not set.
- **Not verified:** a named-app UI run, a publisher signature, a discrete GPU,
  RSS/battery, or model quality. No compatibility row is Verified.

## 2026-12-07 desktop caret action menu (local)

- **No selection required:** clicking the caret icon reads the focused field and
  opens the menu; the old “select text first” MessageBox is gone.
- **Non-activating panel:** a `caret-menu` webview window is created at startup
  with `WS_EX_NOACTIVATE`, anchored below the caret, and never takes keyboard
  focus from the target field.
- **Modes:** Neutral, Friendly, Professional, Extend, Concise, Warm, Direct,
  Rephrase. The selected mode builds a strict “return only the rewritten or
  continuation text” instruction.
- **Run/progress:** Run invokes the configured local pack or cloud endpoint,
  shows a shimmer while the request is in flight, then paints the normal ghost
  or fix chip at the caret. Local/cloud choice follows the ghost model source.
- **Privacy:** disabled apps, sensitive fields, password boxes and the privacy
  gate are checked before the menu opens and again before the model call.
- **Tests:** desktop **54 passed, 0 failed, 1 ignored** (+1: caret mode
  instructions).
- **Not done:** clipboard fallback, Enter/Esc inside the non-activating panel,
  and a live focus/caret test in a named app. No row is Verified.

## 2026-12-07 desktop ghost activity metrics (local)

- **Session counters:** ghosts shown, accepted, word-accepted, dismissed,
  acceptance rate, and per-app shown/accepted (cap 64 apps).
- **Model counters:** started, completed, cancelled, failed.
- **Latency:** the first streamed token is timed for each local model call; the
  last 128 samples give p50/p95.
- **Surface:** Settings → Ghost activity shows the counts, acceptance rate,
  model outcomes and latency, with Refresh and Reset.
- **Privacy:** counters live in memory for the session only; no text, app titles
  or identifiers beyond the app id are stored, and nothing is sent.
- **Tests:** desktop **53 passed, 0 failed, 1 ignored** (+1: counters and
  percentile calculation).
- **Not run:** a real ghost session with a local model in a named app. No row is
  Verified.

## 2026-12-07 desktop per-app tone (local)

- **Presets:** Neutral, Professional, Friendly, Concise, Warm, Direct, chosen per
  app in Settings → Apps.
- **Prompt:** only non-neutral entries are stored (cap 64, normalised app id
  and whitelisted style); the ghost instruction appends one tone line.
- **Scope:** this is a preset tone, not a free-form per-app instruction or a
  classifier; the same model and length rules apply.
- **Tests:** desktop **52 passed, 0 failed, 1 ignored** (+1: case-insensitive
  style lookup/default neutral; length test now checks tone lines).
- **Not run:** a real model producing a different tone in Notepad/Chrome/Word.
  No row is Verified.

## 2026-12-07 desktop GPU offload plumbing (local)

- **Runtime selection:** when the **Use GPU when available** toggle is on, the
  runtime prefers a Vulkan llama.cpp directory next to the bundled CPU runtime
  (`llama.cpp-v1.0.0-b1b770d-vulkan`), or `LEKHOK_LLAMA_VULKAN_DIR`; otherwise it
  stays on CPU.
- **Layers:** `n_gpu_layers = 999` only when the toggle is on **and**
  `ggml-vulkan.dll` is present; otherwise 0.
- **Fallback:** if the model cannot load with GPU layers, it retries with 0 and
  continues on CPU.
- **Status:** Settings shows CPU / Vulkan GPU / “GPU requested, CPU fallback”.
- **Tests:** desktop **51 passed, 0 failed, 1 ignored** (+1: GPU layers require
  both the toggle and the Vulkan runtime).
- **Not done:** no Vulkan llama.cpp build is bundled, no GPU was measured, and
  the installer does not yet ship `ggml-vulkan.dll`. No row is Verified.

## 2026-12-07 desktop window context (local)

- **Opt-in only:** Settings → Write anywhere → **Use the window around the
  caret**, default off. It reads the focused text control's **visible UIA text
  ranges**, not screen pixels and not arbitrary window children.
- **Bound:** 1 200 characters, cached for ~900 ms so the 80 ms assist tick does
  not re-read the control, and included only as read-only model reference.
- **Privacy:** never read in incognito, sensitive fields, disabled apps or when
  the toggle is off; the existing link/email/card/token guard runs over the
  combined reference before any model call. Nothing is stored.
- **Preview:** Settings shows the exact reference block the next model call
  would receive; the preview saves pending settings first.
- **Staleness:** the window text is part of the AI key and the final stale check,
  so a changed thread cannot receive an old suggestion.
- **Tests:** desktop **50 passed, 0 failed, 1 ignored** (+1: reference includes
  window context and excludes the focused line).
- **Not run:** a real reply thread, the preview against a live field, or the
  incognito/sensitive-field exclusions in a named app. No row is Verified.

## 2026-12-07 desktop model cache and 4K context (local)

- **Prefix reuse:** the runtime now keeps the KV cache across ghost calls and
  finds the shared prompt token prefix. It removes the stale suffix, re-decodes
  the last shared token for correct logits, and decodes only the new text.
- **Safety fallback:** if the pinned runtime does not export
  `llama_memory_seq_rm`, the cache clears and the full prompt is decoded as
  before; inference never depends on the optimisation.
- **Context:** raised from 2 048 to 4 096 tokens; the prompt limit is 3 800 and
  generation remains capped at 128 tokens.
- **Tests:** desktop **49 passed, 0 failed, 1 ignored** (+1: common-prefix token
  run).
- **Not run:** a real model with a changing prompt, prefill/first-token timing
  before vs after, or a cache-miss/cancel sequence. No row is Verified.

## 2026-12-07 desktop streaming ghost (local)

- **Streaming:** the local llama.cpp path now emits each decoded token piece
  through a callback; the ghost repaints the merged partial at most every
  70 ms, then replaces it with the final answer.
- **Cancellation:** a shared cancel flag is set on every field change, hide,
  pause, accept and app switch. Prefill and decode check it, so typing stops
  the model instead of waiting for the old answer.
- **Safety:** partials use the same base/suffix/app/privacy gate as the final
  offer; a stale partial cannot be accepted after the line or caret changes.
  Cloud endpoints remain non-streaming.
- **Tests:** desktop **48 passed, 0 failed, 1 ignored** (+1: busy runtime refuses
  streaming without blocking).
- **Not run:** a real local model streaming through the ghost, cancellation in a
  named app, first-token latency, or a partial accept. No row is Verified.

## 2026-12-06 desktop curated model catalog (local)

- **Catalog:** Qwen3 0.6B (Q8_0), Qwen3 1.7B (Q8_0), Qwen3 4B (Q4_K_M) and
  Qwen2.5 1.5B Instruct (Q4_K_M), all Apache-2.0. Sizes and SHA-256 values are
  taken from the publishers' file metadata.
- **Recommendation:** below 6 GB RAM → 0.6B; 6–16 GB → 1.7B; 16 GB+ → 4B.
  Qwen2.5 1.5B is the measured Bengali fallback, not the default.
- **Download:** streamed with progress, a 3× model-size disk gate, exact byte
  count and SHA-256 verification, then wrapped into the existing
  `.lekhokmodel` format and installed through the same verifier. A failed
  download never installs a partial model.
- **UI:** a “Recommended on-device model” card with size, RAM requirement,
  licence and Install/Use state; progress and errors are shown in Settings.
- **Tests:** desktop **47 passed, 0 failed, 1 ignored** (+3: catalog shape,
  RAM recommendation, generated pack verifies and extracts).
- **Not run:** a real 0.6–2.5 GB network download, the UI click path, and
  llama.cpp inference with a catalog-installed model. No row is Verified.

## 2026-12-04 desktop assist learning (local)

- **Opt-in only:** Settings → Write anywhere → **Learn my finished sentences
  here** (default off). When on, a sentence the writer finishes in an enabled
  app is added to the same local profile the editor uses, so Tier 0 can suggest
  their own phrasing outside Lekhok.
- **Guards:** only new text appended to the focused line is considered; the line
  must end in `.`, `!`, `?` or `।`; the sentence must be 4–60 words and at most
  300 chars; incognito, sensitive fields, disabled apps, links, email
  addresses, card/account runs and long opaque tokens are refused. The same
  sentence is not counted twice.
- **Review/delete:** the learned text lands in the existing profile, visible in
  the editor's “Learned here” list and removable with Forget. The profile is
  still plaintext JSON (gap A.2.1); that is why learning is off by default.
- **No network:** learning only calls the local engine and its profile save.

| Suite | Command | Result |
|---|---|---|
| Desktop shell | `cargo test --manifest-path desktop/src-tauri/Cargo.toml` | **44 passed, 0 failed, 1 ignored** (+2: sentence extraction/guards, length cap) |
| Desktop web | `npm run build --prefix desktop` + `npm test --prefix desktop` | **PASS; 3 tests passed** |
| Format | `cargo fmt --manifest-path desktop/src-tauri/Cargo.toml --all -- --check` | **PASS** |

**Not verified:** live learning in Notepad/Word/Chrome, the incognito exclusion
with a real focus change, and the Learned-here review after an external
sentence. No row becomes Verified from this run.

## 2026-12-04 desktop app coverage (local)

- **Policy fixed:** the desktop shell now enforces an explicit allow-list. An app
  is silent unless it is enabled in Settings, and the engine's legacy blocklist
  can still veto it. Before this, unknown apps were enabled by default while the
  Settings sheet said every app starts off.
- **Dynamic list:** apps seen in a focused editable field are remembered by id
  and display name only (no text, titles or paths), capped at 64, and listed in
  Settings. Any app can be enabled or disabled without a code change; the
  allow-list persists in `desktop-settings.json`.
- **Separate icon policy:** the caret AI icon keeps using the engine's veto list
  and the privacy blocklist, so it is not tied to the ghost allow-list.
- **Tests:** `cargo test --manifest-path desktop/src-tauri/Cargo.toml` **42
  passed, 0 failed, 1 ignored** (+1 allow-list test); `npm run build` PASS;
  `npm test` 3 passed; `cargo fmt --check` PASS.
- **Not verified:** live app discovery and enable/disable in Notepad, Word or
  Chrome; the list is populated only while Write anywhere is on.

## 2026-12-04 desktop ghost parity slice (local)

Run on the `feat/desktop-ghost-parity` branch from `main` (`7657499`). This is a
code/unit-test record only; no named-app UI workflow was run.

- **Ranked alternatives:** the ghost keeps the engine's best three suggestions
  for one caret, shows `1/3`, and cycles with Alt+→ (rebindable). Accepting the
  selected one goes through the existing stale-offer, app, suffix and privacy
  gate.
- **Modifier chords:** accept / next-word / dismiss / cycle now accept Shift and
  Ctrl chords (Shift+Tab, Ctrl+Enter, Ctrl+→, Alt+→). Collisions fall back to
  Tab / → / Esc / Alt+→ on save; modifier key-down events no longer dismiss the
  ghost before a chord completes.
- **Language lock:** the OS ghost now sends the Settings English/Bengali lock to
  the engine instead of always sending `Auto`.
- **Caret unknown:** the ghost is suppressed instead of painting at the window's
  previous position.
- **Length:** Short/Medium/Long now changes the model instruction (five words /
  one short sentence / two sentences), not only the post-answer clamp.
- **Local model busy:** one short retry instead of silently dropping the ghost.

| Suite | Command | Result |
|---|---|---|
| Desktop shell | `cargo test --manifest-path desktop/src-tauri/Cargo.toml` | **41 passed, 0 failed, 1 ignored** (+4 tests: chord matching/round-trip, choice normalisation, language mapping, length instruction) |
| Desktop web | `npm run build --prefix desktop` | **PASS** |
| Format | `cargo fmt --manifest-path desktop/src-tauri/Cargo.toml --all -- --check` | **PASS** |

**Not verified:** live Notepad/Chrome/Word ghost, the cycle key and `1/3` badge,
chord swallowing in a real app, caret-unknown suppression, and local-pack
latency. None of these rows becomes Verified from this run.

## 2026-12-04 automatable Gate 1 gate (local)

Run on Windows 11 Pro 10.0.26200, branch `feat/remove-seed-dictionary`
(`34005ba`, dirty working tree: `bench/Cargo.lock`, `core-ffi/Cargo.lock`,
`desktop/web/paint.js` modified; `MyNote.txt` untracked and untouched). Tools:
Rust 1.100.0, Node 26.13.0, JDK 21 for Android. Independent Cargo jobs ran in
parallel with isolated `CARGO_TARGET_DIR`s under `target-parallel/`. This is a
**code/build gate only** — it does **not** make any compatibility row Verified.

| Suite | Command | Result |
|---|---|---|
| Core | `cargo test --manifest-path core/Cargo.toml --all-targets` | **156 passed, 0 failed, 2 ignored** (ignored tests hit public OpenCode Zen/Go endpoints) |
| Mobile core | `cargo test --manifest-path core/Cargo.toml --no-default-features` | **132 passed; AI/network layer excluded** |
| Desktop shell | `npm run build --prefix desktop` + `cargo test --manifest-path desktop/src-tauri/Cargo.toml` | **build passed; 37 passed, 0 failed, 1 ignored** (ignored real-GGUF smoke needs `LEKHOK_LLAMA_DIR`/`LEKHOK_TEST_MODEL_PACK`; no pack present, not run) |
| Windows TSF IME | `cargo test --manifest-path windows-ime/Cargo.toml` | **23 passed** |
| Native caret icon | `cargo test --manifest-path desktop/caret-icon/Cargo.toml` + `-- --ignored` | **21 unit tests passed; ignored native-window contract re-run with `--ignored`: 1 passed** |
| FFI | `cargo test --manifest-path core-ffi/Cargo.toml` | **12 unit + 2 conformance passed, 1 ignored** |
| Web tests | `npm test --prefix desktop` | **3 passed** |
| Android debug build | `:app:assembleDebug` in `android` (JDK 21) | **BUILD SUCCESSFUL** |
| Android native core refresh | three-ABI `cargo ndk … build --release` + `uniffi-bindgen generate` | **rebuilt**; the checked-in `jniLibs/*/liblekhok_core_ffi.so` predated the 2026-11-25 seed removal and the Kotlin bindings lacked `predictInner`, so both were regenerated and are now in sync with core |
| Android core sync guard | `node scripts/check-android-core-sync.mjs`; CI job `android-core-sync` | **PASS** on a clean tree and **fails** on a one-line change to `core/src/lib.rs` or to `core-ffi/Cargo.lock`; records `core`/`core-ffi` source, both manifests, the FFI lockfile, bindings and per-ABI `.so` hashes in `android/core-artifacts.json`, and the CI job also regenerates the bindings and fails on a diff |
| Android core sync CI fix | rebuild at `d696dab`, then `node scripts/check-android-core-sync.mjs --update` | **PASS** — `d696dab` added `license = "MIT"` to `core-ffi/Cargo.toml`, so the guard failed on the changed fingerprint; rebuilding all three ABIs and the bindings reproduced byte-identical files (`.so` hashes unchanged), the five-class evidence was left standing, and the fingerprint was re-recorded with the lockfile now included |
| Android full corpus | `:app:connectedDebugAndroidTest -Pandroid.testInstrumentationRunnerArguments.class=com.lekhok.keyboard.FullCorpusInstrumentedTest` (JDK 21) | **1/1 passed on all five classes**: API 26 (Android 8.0.0), API 30 (Android 11), API 34 phone, API 34 tablet 2560×1600, API 34 low-RAM (`-memory 1024`, 990 MB); each run asserts exact equality for 175 prediction + 50 grammar cases |
| Bench gate | `cargo run --release --manifest-path bench/Cargo.toml -- --check` | **PASS**; 175 samples, p50 0.002 ms, p95 0.005 ms, p99 0.014 ms; typo/grammar 100%; LID 99.1% (117 tokens, mixed 14/14). **Next-word top-1 0.0% (held-out/English/domains also 0.0%) because seed removal reset next-word floors to 0** — expected empty-Tier-0 state, not a quality claim. |
| Format checks | all six Cargo `fmt --check` gates | **PASS** |
| PowerShell parse | `Parser::ParseFile` over all 23 `*.ps1` | **0 failures** |
| TSF bundle verifier | `scripts/verify-tsf-bundle.ps1` | **PASS**; `Lekhok_0.1.3_x64-setup.exe`, installer SHA-256 `A6267E43BA0E39E50D14E403E66D919D14DB353F3AE946B0EC47332CF77D7453`, payload/release SHA-256 `3068EB28C883A2B24F16C72ABC748D8DC5FD4A3005B39C045B3327E9BC8566C2`, postinstall + preuninstall hooks present |
| Android privacy guard | `scripts/check-android-privacy.ps1` | **PASS**; no network permission, no cleartext traffic, overlay permission explicit |
| Dependency policy | `cargo deny check` (cargo-deny 0.22.3, all five manifests) | **PASS** — advisories, bans, licences and sources all ok. Remediated before the pass: `url` 2.5.8→2.5.9 (RUSTSEC-2026-0592), `cookie` 0.18.2→0.18.3 (RUSTSEC-2026-0594), `zip` 2.6.1→9.9.0 (RUSTSEC-2026-0367/0368/0369/0429/0545/0548). Policy added `CDLA-Permissive-2.0` (`webpki-roots` root-store data) and `allow-wildcard-paths`; workspace crates now declare `license`/`publish`. `scripts/audit.ps1` fixed for cargo-deny ≥ 0.22 (`--manifest-path` is global) |
| SBOM review | `scripts/sbom.ps1` then `node scripts/sbom-review.mjs` | **PASS** — 781 components, 532 unique, 5/5 manifests, 0 unlicensed, 0 licences outside the `deny.toml` allow-list; 149 crates with multiple versions recorded as informational. Generator now writes UTF-8 without BOM |
| WCAG contrast (automated) | `node scripts/contrast-audit.mjs` | **PASS** — 87 text/control pairs over dark/light/colourful, 0 below threshold; 6 control-border pairs flagged for manual WCAG 1.4.11 judgement. Three tokens corrected: light `--muted` 4.47→4.94, light `--focus-border` 2.29→4.86, colourful `--accent` 4.19→6.52 |
| Reproducible build | `scripts/reproducible-build.ps1` (two clean release builds) | **PASS** — two clean builds both produced `lekhok_ime.dll` SHA-256 `41E9B6B885BD32CD01BB27EB4FF1764FEEA8BEF2E292E1782BC550C63068F6C9`. Before the fix the PE timestamp and PDB signature differed by 20 bytes; `-C link-arg=/Brepro` makes the archive content-addressed |

**Gate 1 manual blockers still open (require user's VM/apps/devices/keys):**
clean-profile TSF install/uninstall/rollback; Notepad/Gmail/Word ten-check
workflows; direct-Bengali host matrix (64-bit Word, Gmail/Chrome, 32-bit,
elevated, secure desktop); live TSF English candidate UI; caret-icon
app/password matrix; authenticated BYOK Zen/Go inference with a real user key;
Phase 2 runtime gates (model UI, RSS/battery, ARM64, publisher signatures,
quality corpus);
licensed EN/BN corpora; release signing/`RELEASE_REPO_TOKEN`/auto-update/rollback;
manual WCAG 2.2 AA audit (focus order, target size, screen-reader scripts) — the
automated contrast pass above does not replace it.

## Test results

Final integrated slice, run locally on Windows 11 Pro 10.0.26200 and recorded
2026-11-24 (historical; the 2026-12-04 automatable gate above is the current run):

| Suite | Command | Result |
|---|---|---|
| Core | `cargo test` in `core` | **156 passed, 0 failed, 2 ignored** |
| Mobile core | `cargo test --manifest-path core/Cargo.toml --no-default-features` | **134 passed; AI/network layer excluded** |
| Desktop shell | `cargo test` in `desktop/src-tauri` | **35 passed, 0 failed, 1 ignored**; the ignored real-model smoke was run separately and passed |
| Windows TSF IME | `cargo test --manifest-path windows-ime/Cargo.toml` | **23 passed** |
| Native caret AI icon | caret-icon crate tests | **21 unit tests passed**; the ignored Windows native-window contract test was run manually and passed |
| FFI bridge | `cargo test --manifest-path core-ffi/Cargo.toml` | **12 unit + 2 conformance passed; 1 ignored** |
| Web build and tests | `npm run build` + `npm test` in `desktop` | **build passed; 3 tests passed** |
| Android debug build | `:app:assembleDebug` in `android` (JDK 21) | **exit 0** |
| Bench gate | `cargo run --release --manifest-path bench/Cargo.toml -- --check` | **PASS; p95 0.779 ms; held-out top1 7.5% (pre-removal, seeds present); typos/grammar 100%; LID 99.1%** |
| Format checks | all Cargo `fmt --check` gates | **PASS** |
| PowerShell parse checks | install/uninstall/status and bundle scripts | **PASS** |
| OpenCode catalog discovery | no-key Zen/Go catalog requests | **Zen HTTP 200 / 108 models; Go HTTP 200 / 37 models**; ignored core tests for both lanes passed |
| Windows model-pack smoke | explicit-action local rewrite | **PASS in 184.68 s**; English and Bengali rewrites completed |
| NSIS installer bundle | `npx tauri build` + `verify-tsf-bundle.ps1` | **PASS**; `Lekhok_0.1.1_x64-setup.exe` 4,943,136 bytes, SHA-256 `7991E8440D894E14D1775BDE2C6994F58894912DEDD2D3F65F40BF6EF50957EC`; TSF payload and llama.cpp DLL/license/source files present; unsigned preview |

Earlier supplemental results are retained as history; their counts and hashes
are not the final integrated-slice values:

| Suite | Command | Earlier result |
|---|---|---|
| Bench harness | `cargo test` in `bench` | **10 passed; corpus-rights manifest included** |
| Editor paint trace | `node scripts/paint-trace.mjs` with WebView2 CDP | **69 samples; p50 22.3 ms, p95 33.7 ms, p99 37.1 ms; 40 ms budget PASS** |
| Desktop build | `cargo build` in `desktop/src-tauri` | **exit 0** |
| Android build | `:app:assembleDebug :app:assembleRelease` in `android` (JDK 21) | **exit 0; 18.4 MB debug / 17.0 MB unsigned minified release (x86_64 + arm64 llama runtime)** |
| Android unit tests | `:app:testDebugUnitTest` in `android` (JDK 21) | **29 passed (12 assistant + 3 layout + 9 archive + 2 catalog + 3 prompt)** |
| Android test compile | `:app:compileDebugAndroidTestKotlin` | **exit 0; full-corpus test compiles** |
| Android instrumented | `:app:connectedDebugAndroidTest` on API 26, 30, 34 phone, 34 tablet, 34 low-RAM | **five-class smoke: 3/3 each; full 175+50 corpus 5/5 on LDPlayer Android 9 (SM-G977N, x86_64); 1/1 on all five emulator classes (2026-12-04, see the Gate 1 section); model-pack store + migration tests make it 7/7 on LDPlayer** |
| Android AI Assist | `:app:testDebugUnitTest :app:assembleDebug` (JDK 21) | **12 JVM tests passed (intent parser, model-pack verifier, local bandit); debug APK builds; model actions disabled until a verified pack** |
| Assistant corpus | `cargo test --manifest-path bench/Cargo.toml --test assistant_corpus` | **1 schema test passed; 24 seed rows across six categories** |
| Android privacy guard | `scripts/check-android-privacy.ps1` | **PASS: no `INTERNET`/network permission, no cleartext traffic; overlay permission explicit** |
| LID / domains | `cargo run --release --manifest-path bench/Cargo.toml -- --check` | **40 LID cases / 117 tokens at 99.1%; mixed 14/14; 20 domain slices / 60 cases** |
| 20-pack LID | `cargo run --release --manifest-path bench/Cargo.toml --bin langpacks` | **60 synthetic cases / 100% classified-token accuracy / 100% coverage** |
| Tier 1 ablation | `cargo run --release --manifest-path bench/Cargo.toml --bin ablation` | **0.0 top-1 delta; model stays shadow-only** |
| Cold start / memory | `cargo run --release --manifest-path core/Cargo.toml --example startup_bench` | **cold p50 0.560 / p95 0.643 ms; first predict p50 0.007 ms; RSS 4.8 MB** |
| Preview release | `gh release view v0.1.1 --repo rjruet/compilot-release` | **prerelease published; assets match SHA256SUMS; Android/Windows install/uninstall passed; rollback hash verified** |
| TSF bundle installer | `npx tauri build` in `desktop` | **PASS; `Lekhok_0.1.1_x64-setup.exe` 3.07 MiB; SHA-256 `70C13F55...F386BE`; payload SHA-256 `79FB1B45...7BD3E6`; `verify-tsf-bundle.ps1` PASS; hooks present; unsigned** |

Historical `core/examples/predict_bench.rs` capture, release, 640 calls
(before the final integrated gate):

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
| Phase 1 | `core-ffi/examples/full_golden.rs`; `bench/conformance/full.json`; Android `core_full.json`; `FullCorpusInstrumentedTest` | 175 prediction + 50 grammar snapshot generated; full corpus passes 1/1 on all five device classes (2026-12-04) | Closed |
| Phase 2 | SHA-256 digest; model manager; linear Tier 1 asset; shadow ranking; ablation binary; promotion margin | `ablation` PASS at 0.0 delta; model stays shadow-only | Trained backend, real accuracy lift, llama.cpp/ORT/Core ML/NNAPI |
| Phase 3 | 20 language packs; sentence-level LID; ambiguous-token handling; code-switch weighting | `langpacks` 60/60 synthetic cases, 100% accuracy/coverage | Licensed per-language data, neural LID, real per-language scores |
| Phase 4 | Style profiles; snippets; undo groups | Unit tests | GEC model, settings UI, acceptance A/B |
| Phase 5 | Gmail site rules; window-title plumbing; restrictive CSP; paint commands; TSF installer bundle + install/uninstall hooks | Desktop tests (20); installer built and NSIS inspected | Live UIA check, clean-profile TSF install/uninstall, TSF English live UI check, Verified workflows |
| Phases 6–7 | macOS InputMethodKit, Linux IBus, iOS extension scaffolds | None | Any SDK build or device test |
| Phase 8 | `deny.toml`; `audit.ps1`, `sbom.ps1`, `sbom-review.mjs`, `contrast-audit.mjs`, `reproducible-build.ps1`; reduced motion; ARIA labels | `cargo deny check` PASS on five manifests; SBOM review PASS (781 components, 0 unlicensed); automated WCAG contrast PASS (87 pairs, 0 failures); reproducible build PASS (`41E9B6B8…`) | Manual WCAG 2.2 AA audit, 80+ languages |
| Phase 9 | Blind A/B report; model-promotion gate | Harness unit paths | External A/B, published scorecard, live canary |

The Tier 1 model is deliberately **shadow-only**. Its conservative margin
(10.0) is unreachable on the bundled asset, so `predict_reranked` returns the
Tier 0 order exactly; the ablation reports 0.0 delta. This is honest scaffolding,
not a neural accuracy claim.

The Phase 0 accuracy gate lives in `bench/` and is run by CI. The final
integrated gate recorded on 2026-11-24 reports seed-split next-word top1 97.9%
(regression only), **held-out top1 7.5%**, **English slice top1 96.6%**, typo
precision/recall 100% (38 cases, including 12 Bengali), grammar F0.5 1.000
(50 cases, including 13 Bengali), and **bench p95 0.779 ms**. Earlier local
runs reported bench p95 0.635 ms and `predict_bench` p95 2.05 ms over 640 calls;
those measurements are retained above as history. The held-out number is the
honest quality baseline and the target for the Phase 2 neural tier; see
`bench/README.md`.

**Superseded 2026-11-25 by the seed-dictionary removal** (`gaps.md` Appendix E).
Every next-word figure in that paragraph was measured with the built-in seed
dictionaries. With them deleted, the 2026-12-04 run measures `next`
(137 cases), `heldout` (40) and `english next` (59) all at **top-1 0.0%, top-3
0.0%, MRR 0.000**, and `domains` at 0.0% average. Because
`bench/thresholds.json` now holds `nextTop1`/`nextTop3`/`nextMrr`/
`keystrokeSavings`/`heldoutTop1`/`englishTop1`/`englishTop3` at `0.0`, a
`bench --check` PASS asserts crash-free execution, corpus size, the typo,
grammar, LID and latency floors only — **it is not an accuracy result**. The
7.5% and 96.6% figures remain as the pre-removal reference that Phase 2's
"+10 points" target is stated against, until a post-removal Phase 1 baseline is
recorded on a warm learner profile. No test, code, or threshold was changed to
reach this conclusion.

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
- **Not done at this catalog checkpoint:** the llama.cpp runtime, per-model
  Bengali/English quality, and latency/RSS/battery gates; AI actions remained
  disabled. The Android llama.cpp runtime section above records the later
  runtime and smoke progress. Quality and performance gates remain open.

## Android model-pack import (2026-11-24)

- `.lekhokmodel` is a ZIP with exactly `manifest.json` and `model.bin`. The
  manifest declares schema 1, id, version, SHA-256, exact bytes, minimum RAM,
  languages, and capabilities.
- `ModelPackArchive` rejects extra entries, malformed JSON, wrong schema,
  size/hash mismatch, empty languages, and insufficient RAM. `ModelPackStore`
  copies a SAF-selected file into app-private storage, persists the manifest,
  and removes stale packs. No storage permission and no network.
- At this import-slice checkpoint, the setup screen had Install/Remove and a
  status row. AI Assist showed the installed pack and said the runtime was not
  implemented instead of "model pack not installed".
- Device evidence: LDPlayer 9 (`SM-G977N`, Android 9, x86_64). A 703-byte
  test-only archive with a 4 KB payload imported through the system picker and
  displayed as `test-only 0.0.1 · 4 KB · min RAM 1 MB · none declared ·
  SHA-256 verified, user-supplied (unsigned)`. Rewrite reports "runtime not
  implemented" and sends nothing.
- Tests: **24 JVM** (12 assistant including 4 verifier, 3 layout, 9 archive)
  and **6/6 instrumented** (5 existing + store install/remove). Debug APK
  4.74 MB; release APK 3.80 MB and unsigned.
- **Not done at this checkpoint:** publisher signature (ECDSA P-256), a real
  model file, and the inference runtime; actions remained disabled. The later
  Android llama.cpp and integrated Windows slice sections above record the
  real-model/runtime progress. Publisher signatures remain unverified.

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
- Release DLL at this checkpoint: 632,832 bytes, SHA-256
  `79FB1B4503FE414E6AD3565E23846C78964B98DC6477B1D902AB60A7EB7BD3E6`.
  The final installed/staged DLL hash is recorded in the integrated slice below.
- Desktop installer: `Lekhok_0.1.1_x64-setup.exe` 3,218,360 bytes, SHA-256
  `70C13F5565D2B2D7F2392CB609A4EB03DADB6E64B33048480B0FDA7074F386BE`;
  `scripts/verify-tsf-bundle.ps1` reports `TSF BUNDLE: PASS`; unsigned because
  `WINDOWS_CERTIFICATE_PFX_BASE64` is not set.
- **Live Notepad/Chrome English candidate UI remains pending.** At this
  checkpoint, the host's input-profile switcher did not respond to injected
  Win+Space, and the default-input override did not take effect on this image.
  The final slice below adds scoped TSF input and caret-icon evidence, not the
  English candidate UI. Do not mark the Windows English workflow Verified.

## Integrated Windows slice — final evidence (2026-11-24)

This section records the completed Windows slice. The scoped Notepad checks
below are real UI evidence, but they are **not** the full ten-check compatibility
workflow; no compatibility row is marked Verified.

### Bijoy Classic Unicode and TSF composition

- The persisted `unibijoy` setting now selects the Bijoy Classic Unicode TSF
  profile `{B47D2E19-6A83-4C05-9F1D-3E8A5C7B2D64}`.
- The pure composer covers pre-base vowels, `g` conversion, conjuncts,
  reph/phalas, exact Backspace recomposition, and direct input without AltGr.
- The zero-width TSF composition defect was fixed in `windows-ime/src/edit.rs`.
- Live Notepad input was checked through clipboard codepoints:

| Typed input | Committed clipboard codepoints |
|---|---|
| `dj ` | `U+0995 U+09BF space` (কি) |
| `cjf ` | `U+0995 U+09CB space` (কো) |
| `gf ` | `U+0986 space` (আ) |
| `jgk ` | `U+0995 U+09CD U+09A4 space` (ক্ত) |
| Avro `ami bhalo achhi ` | Correct Bengali codepoints for **আমি ভালো আছি** plus space |
| English `abc ` | `abc` plus space |

Notepad UIA renders Bengali as `?` visually in this automation, so the clipboard
codepoints—not the UIA rendering—are authoritative.

### TSF artifact repair

- The installed and staged release DLL now has SHA-256
  `A7928D76D0C5ACF4A8F5E02CF059A36384756FEBC9D545C5BA66DCAC4A0D542D`
  and contains the Avro, Bijoy, and English strings.
- The `status.ps1` GUID summary bug is fixed.
- `verify-tsf-bundle.ps1` now rejects stale staged payloads instead of accepting
  an installer bundle whose DLL does not match the current build.
- The final unsigned preview installer is 4,943,136 bytes, SHA-256
  `7991E8440D894E14D1775BDE2C6994F58894912DEDD2D3F65F40BF6EF50957EC`.
  Its generated NSIS script contains the TSF payload, all four llama.cpp DLLs,
  `LICENSE`, and `SOURCE.txt`.

### OpenCode provider lanes

- OpenCode is one provider with Zen and Go lanes and one shared Windows
  Credential Manager account, `opencode-api-key`.
- The schema-2 migration preserves the old configuration and safely migrates
  the legacy `ai-api-key`.
- Official endpoints and session/`User-Agent` headers are implemented.
- Real no-key catalog discovery passed: Zen **HTTP 200 / 108 models** and Go
  **HTTP 200 / 37 models**. The ignored core catalog tests for both lanes were
  also run and passed.
- BYOK inference with a real user key is **not verified** because no key was
  supplied.

### Windows `.lekhokmodel` parity

- Pack verification requires exactly two ZIP entries and checks SHA-256, exact
  size, schema, minimum RAM, language, and capability declarations.
- The Windows store supports multiple packs, selection, and removal.
- Bundled llama.cpp `v1.0.0` (`b1b770d`) x64 DLLs provide lazy,
  explicit-action-only inference with idle unload.
- A real smoke test passed in **184.68 s**: English rewrite succeeded, and
  Bengali rewrite produced **আমি অত্যন্ত আনন্দিত।** from
  **আমি আজ খুব খুশি।**.
- Desktop pack UI, peak RSS, battery impact, ARM64, publisher signatures, and a
  quality corpus remain unverified.

### Native caret AI icon

- The native caret icon crate has **21 passing unit tests**. Its ignored Windows
  native-window contract test was run manually and passed.
- In a live app/Notepad check, the icon was visible at the caret, focus was
  preserved on the first clean app run, and clicking the icon foregrounded
  `lekhok-desktop`.
- Sensitive-field UI behavior was not exercised; fail-closed metadata and unit
  tests exist.

### Final gates and remaining verification

The final gate counts are recorded in **Test results** above: core 158/2 ignored,
mobile core 134, desktop 32/1 ignored (the ignored real-model smoke passed
separately), Windows IME 23, caret icon 21 unit plus the manually run native
contract, FFI 12 unit + 2 conformance/1 ignored, web build + 3 tests, Android
debug build, all Cargo format checks, and all PowerShell parse checks passed.
The bench gate passed with p95 0.779 ms, held-out top1 7.5% (pre-removal, seeds
present), typo/grammar 100%, and LID 99.1%.

Still unverified: live Zen/Go inference with a key, Gmail and full Word
workflows, clean-profile installer behavior, model-pack desktop UI, the caret
icon in Word/Chrome/password fields, peak RSS, battery impact, ARM64, publisher
signatures, a model quality corpus, and stable signing.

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
| Local prediction engine | **Partial** | Seed dictionaries (COMMON_WORDS, EXTRA_WORDS, BENGALI_WORDS, SEED_LINES) removed on 2026-11-25 so ghost inline no longer uses canned completions; Tier 0 now learns only from the writer's own text. Grammar rules and high-confidence typo fixes remain. 156 core tests passed, 2 ignored; bench next-word floors reset to 0 because Tier 0 starts empty. |
| English/Bengali language handling | **Partial** | `Auto` keeps the caret script first and can return the other script as an alternative. Explicit English/Bengali locks still filter. Unit-tested, with scoped live TSF codepoint checks in Notepad; OS-wide UIA ghost workflows remain unverified. |
| Avro phonetic + Bijoy Classic Unicode | **Partial** | Mapping and per-word conversion work in Lekhok's own editor. The system-wide direct path is the TSF IME below; the persisted `unibijoy` setting and profile GUID are implemented. |
| Windows TSF IME (system-wide Bengali/English) | **Partial** | `windows-ime/` registers Avro, sign-first Bijoy Classic Unicode (`unibijoy`, `{B47D2E19-6A83-4C05-9F1D-3E8A5C7B2D64}`), and English under `en-US`. The desktop/floating bar additionally offers historical UniBijoy Old with AltGr; the TSF profile does not select it. The zero-width composition fix, exact Backspace, and scoped Notepad codepoint checks passed. The current installed/staged DLL hash is verified and stale bundle payloads are rejected. The NSIS installer and host install/uninstall path have been exercised, but the full Notepad ten-check workflow, Gmail, Word, 32-bit hosts, and a clean profile remain pending. |
| OS-wide UIA ghost line (opt-in) | **Partial** | Settings → Write anywhere; reads before-caret text, the suffix, and a 600-character backward context window where UIA supports character ranges (plus value/Scintilla fallbacks). Semantic field roles now distinguish password, email headers, URL, number/OTP and code surfaces. Draws an overlay at the caret and an exact `old → new` label for fixes. `Ctrl+Alt+F` forces a line review. 2026-12-04 parity settings: rebindable accept/next-word/dismiss/cycle keys with modifier chords, opacity, bold, seven color-blind-safe palettes, short/medium/long length (now shapes the model prompt), instant/balanced/on-pause model timing, incognito, and a local-pack vs remote-endpoint model source. The ghost keeps the best three suggestions and cycles them with Alt+→; it sends the Settings English/Bengali lock; it is suppressed when the caret rect is unknown; it also copies the host font family, weight, italic, underline and point size from UIA when the provider exposes them, and the model pass is withheld when the focused prose carries a link, email, long card/account number or opaque token. App coverage is an explicit allow-list: apps seen in focus are listed in Settings and stay silent until enabled. A separate opt-in learns finished sentences from enabled apps into the local profile, with incognito, sensitive fields and PII excluded. Implemented and unit-tested (47 desktop tests); never verified in a named editor. |
| Mid-line acceptance | **Implemented, unverified** | The reader no longer refuses a caret with text after it; accept compares the suffix and leaves it untouched; a mid-word append is refused. |
| Per-app controls and privacy | **Implemented, unverified** | PID → process name → `app_id`; `disabled_apps` / `set_app_enabled` commands; Settings Apps section; engine gate before prediction; privacy block list now applies to the external path. |
| BYOK AI | **Partial** | One OpenCode provider with Zen/Go lanes, one shared `opencode-api-key` Credential Manager account, schema-2 migration from legacy `ai-api-key`, official endpoints, and session/`User-Agent` headers. No-key catalog discovery passed (Zen 108, Go 37 models) and both ignored core catalog tests passed. Real inference with a user key is not verified. |
| Windows local AI/model packs | **Partial** | `.lekhokmodel` verification enforces two entries plus SHA-256, size, schema, RAM, language, and capability checks; multi-pack store/select/remove and bundled llama.cpp `v1.0.0` (`b1b770d`) x64 inference are present. Lazy explicit-action inference with idle unload is implemented, and a real English/Bengali rewrite smoke passed in 184.68 s. Desktop pack UI, peak RSS, battery, ARM64, publisher signatures, and a quality corpus remain unverified. |
| Native caret AI icon | **Partial** | 21 unit tests and the manually run ignored Windows native-window contract passed. The live app/Notepad check showed the icon at the caret, preserved focus on the first clean app run, and foregrounded `lekhok-desktop` on click. Sensitive-field UI and Word/Chrome behavior remain unverified; fail-closed metadata/unit tests exist. |
| Floating bar | **Partial** | Solid palette in dark/light/colorful, live `App · mode · support` header, per-app switches. Still missing selection-aware actions, bar-level undo, and a command palette. |
| Android IME | **Partial** | One Rust-core implementation through UniFFI; the duplicate Kotlin predictor is removed. Mobile-core tests: 134 passed; final Android debug build passed on JDK 21. Instrumented core tests pass on five device classes and the 23-case desktop golden corpus passes on API 30. The keyboard surface now follows Gboard with Tab at Shift (long-press caps), `✕` delete and `↵` enter; the double-encoded Bengali labels are fixed and guarded by 3 JVM tests. The full 175+50 corpus passes 5/5 on LDPlayer Android 9 and 1/1 on all five emulator classes (2026-12-04); release signing and minification verification remain pending. No `INTERNET` permission. |
| Android AI Assist | **Partial** | Explicit `ACTION_PROCESS_TEXT` and `ACTION_SEND` entry points; preview, Copy, and process-text Replace. Model actions require a verified pack and remain fail-closed otherwise. Multi-pack install/select/remove, llama.cpp x86_64 runtime, and real English/Bengali rewrite smokes passed on LDPlayer; inference is explicit-action only and unloads after use. arm64 device validation, broader quality, latency/RSS/battery gates, and signing remain unverified. |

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
- At foundation close, model file/runtime, notification listener, TSF English
  suggestions, caret chip, device UI tests, and the full store/privacy audit
  remained pending. The 2026-11-24 integrated slice above records later partial
  evidence for model/runtime, the TSF profile, caret chip, and scoped
  Notepad/device smokes; live English candidate UI, the full caret app/password
  matrix, notification previews, and the complete store/privacy audit remain
  open.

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
| Notepad — document body | **Partial** | Scoped TSF codepoint checks and the native caret icon check passed; the full ten-check ghost/accept/undo workflow has not run. Verify mid-sentence accept and `Ctrl+Z` undo. |
| Gmail in Chrome — compose body | **Untested** | Universal writable scope allows ordinary Gmail fields (compose, To/Cc/Bcc/Subject/Search/contenteditable) through the shared writable probe while password/finance/secret kinds stay blocked; run the ten checks and confirm the rule in the live UIA tree. |
| Word — document body | **Untested** | Verify caret/line behaviour, font size/position, and undo grouping. |
| Edge + Gmail — deferred | **Untested** | Same checks as Chrome; do not assume Chromium parity. |
| WhatsApp Desktop — deferred | **Untested** | Electron UIA exposure varies; verify caret and suffix preservation. |
| Slack — deferred | **Untested** | Electron; verify line/paragraph exposure. |
| Teams — deferred | **Untested** | Electron; verify focus and caret. |
| VS Code — deferred | **Untested** | Verify UIA text range; code buffers are opt-in elsewhere. |
| Notepad++ 8.6.2 — Scintilla | **Partial** | Live debug and installed c930874: English Ctrl+Space AI ghost/accept exact; installed Bangla direct Unicode ghost/accept exact; TSF Avro input `ami ` → `আমি `; combined TSF Bangla ghost and `Ctrl+Z` grouping pending. |

Deferred rows ship off by default. Record Windows and app/browser versions with
every result.

## Known limitations

- **UIA value-only fields are append-only.** Without a caret range, Lekhok cannot
  replace mid-field text safely; it appends or offers nothing.
- **Bengali direct input now exists through the TSF IME, but coverage is not
  universal.** `windows-ime/` provides Avro and Bijoy Classic Unicode
  (`unibijoy`) system-wide. Live clipboard-codepoint checks passed in Notepad,
  with earlier RichEdit, WPS Office, and Chrome contenteditable evidence. The
  full Notepad compatibility workflow, Word, 32-bit hosts, elevated windows, the
  secure desktop, and sign-out persistence remain unverified. The UIA overlay is
  still a separate English-suggestion path.
- **The bundled TSF path has host evidence, but clean-profile and rollback
  coverage is incomplete.** The NSIS payload and hooks have been built and the
  host install/uninstall/reinstall path was exercised. The current
  installed/staged DLL SHA-256 is
  `A7928D76D0C5ACF4A8F5E02CF059A36384756FEBC9D545C5BA66DCAC4A0D542D`;
  `verify-tsf-bundle.ps1` rejects stale staged payloads. A clean-profile install
  and full upgrade/rollback test remain pending. The separate
  `%LOCALAPPDATA%\Lekhok\IME` folder from older installs is still handled by
  `install.ps1`.
- **English TSF suggestions are implemented, but live candidate UI is not
  verified.** The English profile, `ITfCandidateListUIElement`, tooltip
  fallback, and replacement accept path exist and pass TSF tests. Current
  Notepad evidence covers English passthrough, not the candidate UI; the
  Notepad/Chrome English-suggestion workflow remains pending.
- **OpenCode keyed inference is unverified.** Zen/Go no-key catalogs and both
  ignored core catalog tests passed, and schema-2 migration uses the shared
  `opencode-api-key` account. No real user key was supplied for an inference
  check.
- **Windows local model inference is only partially gated.** The real
  English/Bengali rewrite smoke passed, but desktop pack UI, peak RSS, battery,
  ARM64, publisher signatures, and a quality corpus remain unverified.
- **The native caret icon has scoped live evidence only.** App/Notepad caret
  visibility, first-run focus preservation, and click foregrounding passed.
  Sensitive-field UI and Word/Chrome behavior remain unverified despite
  fail-closed metadata and unit tests.
- **Gmail/site rules use universal writable scope but are not live-verified.** `site_rules.rs` allows ordinary browser/Gmail writing fields and blocks only policy-sensitive field kinds (password/PIN/OTP/card/finance/secret labels, password checks, apps) from the window title/field name; the UIA path still needs a real Chrome/Gmail pass. Browser identity remains title + role based (`app_id` is the process name); Edge is treated as a browser but has not been separately UI-tested.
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

PowerShell, from this integration checkout at
`C:\My_Java_Home\keyboard\lekhok-integration`:

```powershell
# Core tests
cd C:\My_Java_Home\keyboard\lekhok-integration\core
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
9. Bengali: exercise both Avro and the persisted `unibijoy` (Bijoy Classic
   Unicode) TSF profile; compare clipboard codepoints, including pre-base vowels,
   conjuncts, and exact Backspace.
10. Themes: dark/light/colorful, confirm solid colours and AA contrast.

Only a UI check can move a row to **Verified**. Update this page and
`implementation-plan.md` §8 after each slice.

## 2026-12-24 - Dedicated keyboard shortcut catalog/table + conflict Force override

- **Implemented:** `desktop/src-tauri/src/shortcuts.rs` canonical catalog (11 global, 4 ghost, 5 editor/settings actions), legacy migration/sync (`shortcutBindings`, `shortcutForced`, `shortcutCatalogVersion`), cross-scope conflict validation, persisted Force override stealing/unbinding prior owners, hard OS-reserved blocks, soft app-chord warnings, external-registration fallback/local-only status, backup snapshot/merge support, global action dispatch by ID, `desktop_shortcut_catalog` command. Settings -> Keyboard shortcuts now has a dedicated left category menu + right searchable/filterable data table with recorder, live conflict warning, Force override checkbox, edit/save/cancel and reset-all; legacy controls remain hidden for compatibility. Ghost editor keys dispatch through `matchesShortcutAction`; `assist.rs` passes registered global chords through the visible hook via lock-free atomics without hiding.
- **Gate:** core `--all-targets` 216 passed / 2 ignored; predict_bench 640/210/0 (p50 0.4356 / p95 0.9508 / mean 0.4702 ms); mobile 163; desktop Rust 228 / 5 ignored; npm build + 117 tests; bench 10+1 + --check PASS (175 samples p50 0.003 / p95 0.006 / p99 0.024 ms), langpacks 100%/100%, ablation +0.0; FFI 12/1+2; Windows IME 23 + release DLL; caret 23/2 ignored; Android 3-ABI core rebuilt/synced 0.1.36-preview + fresh 33 JVM + assembleDebug/AndroidTest BUILD SUCCESSFUL (JDK21, APK 18,906,041 bytes) + privacy PASS; contrast 174/0/12; fmt PASS; verify-version PASS (0.1.36-preview/136); debug exe 29,342,720 bytes.
- **Limits:** named-app live shortcut table/Force override/restart checks pending; caret-menu navigation keys remain fixed UI navigation; no workflow **Verified**; preview only.

## 2026-12-24 - Ghost hook/embedded WebView2/Chrome NBSP/context privacy fixes

- **Implemented:** `desktop/src-tauri/src/assist.rs` now commits the visible offer before installing the helper hook (fixing `hook not ready before show` and Tab acceptance in OpenCode and other UIA apps); resolves focused editable UIA elements inside a WebView2 child owned by the foreground WinUI host (WhatsApp desktop `Microsoft.UI.Content.DesktopChildSiteBridge` Pane -> child `msedgewebview2.exe` window) using `CreateToolhelp32Snapshot`/`EnumWindows` and `UIA_HasKeyboardFocusPropertyId`, strictly scoped to direct child processes of the foreground app; reads no cross-page context or whole-field text from embedded WebView2 TextPattern (uses the focused composer ValuePattern for whole-field reads and skips context range reads); treats U+00A0 (Chrome contenteditable trailing space) as a word boundary for phonetic/typo offers and space decoration; stops polling/reading opted-out apps before UIA text reads. Core privacy: `contains_context_secret` allows plain lowercase hex digests (32/40/64/128) in earlier context while keeping full strict secret checks for the current line, AI, local models, storage/learning; `Engine::gate_local` applies the narrower context screen for Tier 0 prediction/fix/correction.
- **Live debug verification (Windows 11, debug exe 29,374,464 bytes, PID 13664 final clean launch):** WhatsApp desktop (WinUI/WebView2) — focused composer read as `whatsapp.root target=787688 chars=81 ctx=0 exact=true`; typing ` ami ` produced `phonetic offer for word_len=3 converted_len=3` + `show alternatives=1 source=phonetic fix=true` + `local worker shown=true`; synthetic test Tab triggered `hook accept vk=9` and `accept rewrites base_chars=86 replacement_chars=86: 4 backspaces, insert_chars=4`; draft restored byte-for-byte (81 chars, SHA-256 prefix `f1c52c25e924`). Chrome isolated profile contenteditable (`role=textbox`) — trailing DOM space is U+00A0; typing `ami ` produced a phonetic offer and Tab triggered `hook accept vk=9` + `clipboard paste chars=11 snapshot=4`, changing DOM text to Bengali codepoints ending in U+00A0. Notepad++ clean instance in English mode with a 40-char lowercase hex hash on the prior line — field read `chars=21 ctx=40`, `offered=True blocked=False`, Tab triggered `hook accept` + local phrase/correction acceptance; settings restored from backup with matching SHA-256 (`3471BAD8...`). OpenCode live logs on the hook-order commit: 0 `hook not ready` after show, 14 `hook accept` events. Final clean launch (Bengali phonetic profile, no test env): `assist start enabled=true ai=true language="bengali" phonetic=true`, 0 hook-not-ready, 0 disabled-app worker spam, process responsive.
- **Gate:** core `--all-targets` **218 passed / 2 ignored**; mobile core `--no-default-features --lib` **165 passed**; `predict_bench` **640 calls / 210 non-empty / 0 blocked** (p50 **0.1468** / p95 **0.2256** / mean **0.1363 ms**); desktop Rust **229 passed / 5 ignored**; `npm run build` + **118 tests**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.004** / p95 **0.008** / p99 **0.015 ms**; typos/grammar 100%; LID 99.1%), langpacks PASS (20 packs / 60 cases / 100% coverage), ablation PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android 3-ABI core rebuilt (`-SkipBindings`) + `.so`/`android/core-artifacts.json` synced (source fingerprint `648da4b7...`) + fresh `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, APK **18,922,425 bytes**, SHA-256 `4419c0f98ef0d1e29aa5e95b65f53dd02bd678046531ab890af036373d270399`); privacy guard PASS; `cargo fmt` checks PASS; `verify-version` PASS (`0.1.36-preview`, `version_code=136`).
- **Limits:** Google Docs/Sheets/Slides canvas surfaces still expose no UIA text/caret pattern and remain unsupported without policy-prohibited OCR/screenshot/background capture or a permanent hook; Google Keep and real Google Sheets web UI were not live-verified in this pass (Chrome contenteditable path was verified with a controlled `role=textbox` page). Android `FullCorpusInstrumentedTest` on five device classes after the 3-ABI sync remains pending. Caret-menu navigation keys remain fixed UI navigation; caret icon in WinUI WebView2 hosts not separately verified. No version bump/tag/release; no workflow **Verified**.

## 2026-12-24 - v0.1.37-preview release prep

- **Version bump:** all manifests/lockfiles (`core/Cargo.toml`, `desktop/src-tauri/Cargo.toml`, `desktop/package.json`, `desktop/src-tauri/tauri.conf.json`, `android/app/build.gradle.kts`, five Cargo lockfiles) and Android 3-ABI native artifacts synced to `0.1.37-preview` (`version_code=137`; `android/core-artifacts.json` `source_sha256=be9e5491...`). Added `docs/release-notes/0.1.37-preview.md` and README fix summary.
- **Gate (post-bump):** core `--all-targets` **218 passed / 2 ignored**; mobile core **165 passed**; `predict_bench` **640 calls / 210 non-empty / 0 blocked** (p50 **0.1458** / p95 **0.1848** / mean **0.1260 ms**); desktop Rust **229 passed / 5 ignored**; `npm run build` + **118 tests**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.013 ms**; typos/grammar 100%, LID 99.1%), langpacks PASS (20 packs / 60 cases / 100% / 100%), ablation PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; contrast **174 pairs / 0 below / 12 review PASS**; `cargo fmt` PASS across six manifests; `verify-version` PASS (`0.1.37-preview`, `version_code=137`); Android 3-ABI core rebuilt/synced + fresh `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, APK **18,922,429 bytes**, SHA-256 `830695ce080c7f1cab1f7471d5678d08eb5f516f51e2828bce63974ee36f6de5`) + privacy PASS.
- **Limits:** Google Docs/Sheets/Slides canvas surfaces remain unsupported (UIA exposes no text/caret; OCR/screenshots/background capture/permanent hook prohibited); Google Keep/real Sheets UI not live-verified; Android five-device `FullCorpusInstrumentedTest` after sync pending; preview only, no workflow **Verified**.

## 2026-12-24 - v0.1.37-preview published

- Published as preview release run **51498615885** from merge commit `2bcd771` (PR #137) at https://github.com/rjruet/compilot-release/releases/tag/v0.1.37-preview; all 7 assets verified against `SHA256SUMS.txt`.
- Installer 12,001,398 bytes SHA-256 `23b4bca6...b5ca97` (NotSigned); portable ZIP 6,394,893 bytes SHA-256 `eaef4490...4b0f64` (contains 18,591,744-byte exe SHA-256 `8da2fa0d...8cbfe`); APK 20,151,217 bytes SHA-256 `bcaded24...f814e`; standalone exe 18,591,744 bytes SHA-256 `8da2fa0d...8cbfe`, `--build-info` version `0.1.37-preview`/`gpt-6-luna`/builtin/embedded, Authenticode NotSigned; signing notes unchanged (`Unsigned preview` / `Debug key (preview only)`).
- Preview only; no workflow **Verified**; stable release remains blocked by signing/unverified workflows.

## 2026-12-27 - Microsoft Word 2007 legacy COM ghost reader (Partial)

- **Implemented:** `desktop/src-tauri/src/legacy_word.rs` + `assist.rs` fallback for Word 2007 `_WwG` no-UIA TextPattern surface: dedicated `lekhok-legacy-word` worker thread, `GetActiveObject("Word.Application")` read-only COM, version `12.0`/`OpusApp`/caption match, ReadOnly/ProtectionType/StoryType/Selection.Type gates, bounded before/after range text + `Window.GetPoint` caret rect, 80 ms timeout + 70 ms poll cache, fresh reads for explicit/accept validation; isolated from all other apps and existing UIA paths; privacy/site gates preserved; no writes/network/pixel capture/hooks/text logs. Added parser/version unit tests and static isolation/fail-closed test; Word matrix row Blocked->Partial.
- **Live verification (Word 2007 12.0.4518.1014 32-bit, debug exe 29,543,424 bytes PID 13348):** temp doc offer + Tab accept (`field target=393280 chars=16 after=0 exact=true app=winword`, `hook accept vk=9`, `accept rewrites base_chars=16 replacement_chars=21: 0 backspaces, insert_chars=5`, result len 44); temp doc closed without saving, existing Document1 hash unchanged, foreground restored; mid-line read captured `chars=15 after=8 exact=true app=winword`; Document1 live offer observed (`chars=132`, `offer kind=Sentence`, `source=local`).
- **Gate:** desktop Rust 234 passed / 5 ignored; npm build + 119 tests; core `--all-targets` 218 passed / 2 ignored; mobile 165; bench `--check` PASS (175 samples p50 0.005 / p95 0.009 / p99 0.017 ms), FFI 12 passed /1 ignored + 2 conformance; Windows IME 23 passed; fmt PASS six manifests; Android privacy guard PASS.
- **Limits:** Word 2007 stale/Esc/cycle/undo/suffix-accept/read-only/protected/caret-icon checks pending; Excel/PowerPoint 2007 and Google Docs/Sheets/Slides canvas surfaces unsupported; Google Keep/real Sheets UI not live-verified; no version bump/tag/release; no workflow **Verified**.

## 2026-12-27 - AI ghost fallback + Word 2007 icon and menu Apply (Partial)

- **Implemented:** `assist.rs` now builds an ordered inline-ghost model chain (configured OpenCode Go lane model first, `gpt-6-luna` fallback), caps ghost output at 512 tokens with the 5 s timeout, tries each unblocked candidate once, applies a 60 s per-model cooldown to TokenLimit/Empty failures instead of the old 30-minute provider pause, blocks auth/quota across candidates, and clears a model's cooldown on success; non-stream fallback remains for transport/empty cases, and `Cancelled` never blocks. `legacy_word.rs` adds a metadata-only Word 2007 icon surface (selection guard + `GetPoint`, no text read), explicit selection read for menu/meaning, validated whole-field COM selection for explicit menu Apply with a 500 ms bounded write wait, and granular fail-closed labels. `assist.rs` wires metadata into `read_caret_surface` for `winword`+`_WwG` UIA misses, adds legacy selection fallback in `read_selection_field`, and routes Word 2007 whole-field Apply through the COM-verified selection then the existing injection path. Static test assertions updated.
- **Live debug evidence (Word 2007 12.0.4518.1014 32-bit; debug exe 29,713,920 bytes PID 2640):** temp-doc automatic AI ghost after local miss (`field target=393280 chars=40 exact=true app=winword`; `AI request model="deepseek-v4.1-flash-fast" max_tokens=512 timeout=5s base_chars=40`; `AI done ok=true first_token=Some(1230) total=1235ms`; `show alternatives=1 source=ai`) + Tab accept (`hook accept vk=9`, `accept rewrites base_chars=40 replacement_chars=92: 0 backspaces, insert_chars=52`, `clipboard paste chars=52 snapshot=4`, length 41→93); caret icon visible in writable Word doc, hidden while `Protect(1)`ed, visible after `Unprotect()` (`visibleBefore=True hiddenProtected=True visibleAfterUnprotect=True`); `Ctrl+Shift+Space` whole-field menu (`scope=field chars=45`) Apply changed the field via `clipboard paste chars=47`; selection menu opened (`scope=selection chars=4 selection=true` on `beta`). Temporary documents closed without saving; `Document1` content hash stayed unchanged and `docs=1`; foreground restored.
- **Gate:** desktop Rust **236 passed / 5 ignored**; npm build + **119 tests**; core `--all-targets` **218 passed / 2 ignored**; mobile core **165 passed**; predict_bench **640 calls / 210 non-empty / 0 blocked** (p50 **0.1433** / p95 **0.1852** / mean **0.1258 ms**); bench `--check` PASS (175 samples p50 **0.004** / p95 **0.008** / p99 **0.017 ms**; typos/grammar 100%, LID 99.1%, mismatch next 137); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; caret-icon **23 passed / 1 ignored**; `cargo fmt` PASS six manifests; `verify-version` PASS (`0.1.37-preview`); Android privacy guard PASS (desktop-only slice; Android native unchanged).
- **Limits:** Word 2007 stale/Esc with visible ghost/Right/Alt+Right cycle/suffix-accept/undo/selection Apply still pending; Slack/Teams/VS Code/elevated apps/canvas surfaces untested or policy-unsupported; no version bump/tag/release; no workflow **Verified**; preview only.

## 2026-12-27 - v0.1.38-preview release prep

- **Version bump:** all manifests/lockfiles (`core/Cargo.toml`, `desktop/src-tauri/Cargo.toml`, `desktop/package.json`, `desktop/src-tauri/tauri.conf.json`, `android/app/build.gradle.kts`, five Cargo lockfiles) bumped to `0.1.38-preview` (`version_code=138`); Android 3-ABI `liblekhok_core_ffi.so` rebuilt (`-SkipBindings`) and `android/core-artifacts.json` resynced (`core_version=0.1.38-preview`, `source_sha256=96329a4b5526c4335fdda7b49af34cf1b284d43689651651bf22fe928664de24`, arm64 `62dd45ca...`, armeabi-v7a `6079d15f...`, x86_64 `6c5d64dd...`). Added `docs/release-notes/0.1.38-preview.md`; README Word/AI section updated.
- **Gate (post-bump):** core `--all-targets` **218 passed / 2 ignored**; mobile core **165 passed**; `predict_bench` **640 calls / 210 non-empty / 0 blocked** (p50 **0.1455** / p95 **0.1900** / mean **0.1272 ms**); desktop Rust **236 passed / 5 ignored**; `npm run build` + **119 tests**; bench `--check` PASS (175 samples p50 **0.004** / p95 **0.009** / p99 **0.020 ms**; typos/grammar 100%, LID 99.1%, mismatch next 137); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; caret-icon **23 passed / 1 ignored**; `cargo fmt` PASS six manifests; `verify-version` PASS (`0.1.38-preview`, `version_code=138`); Android core sync check PASS; Android privacy guard PASS.
- **Android:** fresh `:app:testDebugUnitTest --rerun-tasks` **33 tests / 0 failures**; `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21; debug APK **18,922,425 bytes**, SHA-256 `e5fcdac19e268fdf51f00db486e6a99ed7e9e29f4da41cfdda2505dd86c3c8b3`).
- **Limits:** Word 2007 remains Partial (stale/Esc/cycle/suffix-accept/undo/selection Apply/read-only live checks pending); canvas/elevated apps unsupported/untested; Google Keep/real Sheets UI not live-verified; Android five-device `FullCorpusInstrumentedTest` pending; preview only; no workflow **Verified**; release tag/publication verification pending.

## 2026-12-27 - v0.1.38-preview published

- **Published:** annotated tag `v0.1.38-preview` pushed from merge commit `de37044` (PR #141); GitHub release run **52050225299** succeeded and published public pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.38-preview at 2026-12-27T03:32:51Z. All 7 downloaded assets matched `SHA256SUMS.txt`.
- **Verified assets:** installer `Lekhok_0.1.38-preview_x64-setup.exe` 12,014,022 bytes SHA-256 `e2fca964...cf230f` (NotSigned); portable ZIP 6,399,054 bytes SHA-256 `868d11de...639fa8a` containing `lekhok-desktop.exe` 18,545,152 bytes SHA-256 `7a16f914...f97f792`; APK `Lekhok_0.1.38-preview_android-debug.apk` 20,151,217 bytes SHA-256 `851614ce...efa924d`; standalone EXE 18,545,152 bytes same SHA-256, `--build-info` reports `0.1.38-preview`/`gpt-6-luna`/builtin/embedded, Authenticode NotSigned (installer also NotSigned); signing notes `Unsigned preview` (18 bytes, SHA-256 `a5ad0c1c890f4b429b4c2f9392fff6d405dd1c5478067756b49b74aea8dc8d1a`) and `Debug key (preview only)` (25 bytes, SHA-256 `80fdd3e41f2f5f55bfa830ae370883fef1c72a4497be2e8b8f16f8dc4b429e8e`).
- **Limits:** Word 2007 remains Partial; canvas/Google Docs/Sheets/Slides/WPS and elevated apps unsupported/untested; Google Keep/real Sheets UI unverified; Android five-device `FullCorpusInstrumentedTest` pending; caret-menu keys fixed; preview unsigned; no workflow **Verified**; stable release blocked by signing/unverified workflows.

## 2026-12-28 - Instant smooth busy dots, proofread busy guard, opt-in parallel proofread and window-context AI stability (Partial)

- **Busy indicator (A1 + A2):** `desktop/caret-icon/src/platform/windows.rs` now tracks continuous visual presence between the sparkle and three busy dots. Logical busy is set at `0 ms` when an AI request starts (not on first token), the icon cross-fades/scales over `100 ms` (`20 ms` transition frames) while steadily busy animation keeps the `90 ms` timer, and dots hold a `180 ms` minimum dwell so fast cancellations cannot flash. Consecutive/overlapping requests keep the dots continuous; hide resets to the sparkle; `SetBusy` remains a non-activating command off the keyboard hook path.
- **Request coverage:** `desktop/src-tauri/src/assist.rs` creates `AiBusyGuard` before the ghost worker's `run_ai` call and before automatic proofread's request, while explicit caret actions keep their existing guard; a `ProofreadBusyGuard` releases the proofread slot on every exit. Added metadata-only `AI busy on/off` and `proofread AI done ok/cancelled/total` traces.
- **Fast proofread lane:** new `run_proofread_ai` uses the ghost model/fallback chain, 512-token cap, 5 s timeout, streaming cancellation and shared provider cooldowns; `inline_ai_grammar` and automatic Write-anywhere proofread share it. Automatic proofread now cancels promptly when the focused line/suffix/app/target changes and runs beside local fixes only when the opt-in `assistParallelProofread` setting is enabled (default off, backup/restore and Settings toggle wired). Local fixes stay primary; `retain_non_overlapping_ai_fixes` drops AI fixes overlapping a local span externally, and editor inline `mergeInlineLists` keeps local-first ordering and drops overlapping AI candidates.
- **Window context:** automatic ghost/proofread use `automatic_ai_reference` which excludes volatile `window_context`; window-only repaints no longer cancel `ai_cancel`/`proofread_cancel`, clear an AI offer, or poison memo/fingerprint/stale validation. Explicit caret-menu actions and the Settings preview keep opt-in window context as reference text. `last_window_change` no longer shortens the AI idle timer, so dynamic pages cannot starve proofread/ghost requests. Writable-field/explicit-action/IP-privacy gates and keyboard hook behavior are unchanged.
- **Gate (2026-12-28, branch `feat/busy-proofread-parallel`):** core `--all-targets` **218 passed / 2 ignored**; `predict_bench` **640 calls / 210 non-empty / 0 blocked** (p50 **0.1801** / p95 **0.4773** / mean **0.2239 ms**); mobile core `--no-default-features` **165 passed**; desktop Rust **240 passed / 5 ignored** (+4 tests); `npm run build` + **120 tests** (+1 static test; 3 timing/static expectations updated); bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.012 ms**; typos/grammar 100%, LID 99.1%); langpacks PASS; ablation PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; caret-icon **25 passed** (+2 tests) + 1 integration test ignored + 1 doctest ignored; `cargo fmt` PASS six manifests; `verify-version v0.1.38-preview` PASS (`0.1.38-preview`, `version_code=138`); Android core sync check PASS and Android privacy guard PASS (desktop-only slice; Android core/native unchanged, Gradle not rerun).
- **Live debug evidence (2026-12-28, Windows 11 x64, Notepad, debug exe 29,689,856 bytes SHA-256 `738F4FFEBF18F56ABB89F2928D8B777A6F8E2730D1171BFCFBBA4DB03A97384B`):** with temporary `assistParallelProofread=true` and existing AI/window-context settings, logs showed `AI busy on` before `proofread AI request model="deepseek-v4.1-flash-fast" max_tokens=512 timeout=5s chars=45` and `proofread AI done ok=true cancelled=false total=1009ms` (another bounded request **1127 ms**; cancellation on edit logged `ok=false cancelled=true`); proofread requests ran while local fix offers were visible; repeated `window context changed; active suggestion kept` lines occurred while an in-flight ghost completed `AI done ok=true first_token=Some(1394) total=1399ms` and `show ... source=ai`; earlier parallel run also completed ghost `ok=true` at 1394 ms. Temporary Notepad process was closed and desktop settings were restored from backup (`sha256 6DC2D87E...`), then the debug app was restarted.
- **Limits:** live visual confirmation of the smooth morph/minimum dwell and of rendered non-overlapping AI fix chips beside local chips in a named app was not performed; unit/static tests cover the transitions, busy guards, reference exclusion, overlap filtering and settings wiring. Word 2007 remaining matrix, canvas/elevated surfaces, Android five-device instrumented run and all `Verified` workflow items remain pending; no version bump/tag/release in this slice; preview only.

## 2026-12-28 - v0.1.39-preview release prep (Partial)

- **Version bump:** all manifests and five Cargo lockfiles bumped to `0.1.39-preview` (`version_code=139`): `core/Cargo.toml`, `desktop/src-tauri/Cargo.toml`, `desktop/package.json`, `desktop/src-tauri/tauri.conf.json`, `android/app/build.gradle.kts` plus Cargo lockfiles; `verify-version v0.1.39-preview` PASS. Added `docs/release-notes/0.1.39-preview.md` and README `v0.1.39-preview` section; PR #143 merged to `main` as `b0335c4` after green CI runs `52210568549` and `52210529330`.
- **Android artifacts:** 3-ABI `liblekhok_core_ffi.so` rebuilt (`scripts/build-android-core.ps1 -SkipBindings`) and `android/core-artifacts.json` resynced (`core_version=0.1.39-preview`, `source_sha256=6e3ad1398931f65ae7cd9aa87177120bef1c676d1c106730bca023c2a3612fd0`; arm64 `38430d42...` 1,466,320 bytes, armeabi-v7a `26c5d149...` 1,059,180 bytes, x86_64 `9c36c2b3...` 1,443,520 bytes); core sync PASS and Android privacy guard PASS.
- **Post-bump gate:** core `--all-targets` **218 passed / 2 ignored**; mobile core `--no-default-features` **165 passed**; `predict_bench` **640 calls / 210 non-empty / 0 blocked** (p50 **0.1841** / p95 **0.3695** / mean **0.1897 ms**); desktop Rust **240 passed / 5 ignored**; `npm run build` + **120 tests**; bench **10 + 1 tests** + `--check` PASS (final quiet run, 175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks PASS; ablation PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL build; caret-icon **25 passed** + integration/doctest ignored; `cargo fmt --check` PASS six manifests; `verify-version` PASS (`0.1.39-preview`/139).
- **Android post-bump:** fresh `:app:testDebugUnitTest --rerun-tasks` **33 tests / 0 failures** (7 suites XML report, 0 failures); `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21); debug APK **18,922,425 bytes**, SHA-256 `7fd4d716d6190e0887a685bedf451ab2982bbdcdd4b49523f4db6769d80d14dc`; Android core sync PASS; privacy PASS.
- **Limits:** named-app visual confirmation of the morph/dwell and non-overlapping AI chips, Word 2007 remaining matrix, canvas/elevated apps, Google Keep/real Sheets UI and Android five-device instrumented run remain pending; preview only; no workflow **Verified**; release tag/publication verification pending.

## 2026-12-28 - v0.1.39-preview published

- **Published:** annotated tag `v0.1.39-preview` pushed from merge commit `9309821` (PR #144); GitHub release run **52213016819** succeeded (verify, Windows installer, Android APK/AAB, publish) and published public pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.39-preview at **2026-12-28T03:03:23Z**. All 7 downloaded assets matched `SHA256SUMS.txt`.
- **Verified assets:** installer `Lekhok_0.1.39-preview_x64-setup.exe` 12,020,873 bytes SHA-256 `6386ef237fbe903550e009e6fbe365c599d67918419822a7340f23e44f31daea` (NotSigned); portable ZIP 6,414,723 bytes SHA-256 `79b8a71e6da066a0e38333eabd619987026535d9c55e8a40322ce04f8c265fbe` containing `lekhok-desktop.exe` 18,595,840 bytes SHA-256 `4026f660fa24f8b3520065eed9d63701ff6dc75d6dd4a0a1ab68d28d0b0ebdb0`; APK `Lekhok_0.1.39-preview_android-debug.apk` 20,151,217 bytes SHA-256 `2252fcd670521d2ecdf55e798df2b3a8932c26b827ad0a6fafc4da3477ed2806`; standalone EXE 18,595,840 bytes same SHA-256, `--build-info` reports `0.1.39-preview`/`gpt-6-luna`/builtin/embedded, Authenticode NotSigned (installer also NotSigned); signing notes `Unsigned preview` (18 bytes SHA-256 `a5ad0c1c890f4b429b4c2f9392fff6d405dd1c5478067756b49b74aea8dc8d1a`) and `Debug key (preview only)` (25 bytes SHA-256 `80fdd3e41f2f5f55bfa830ae370883fef1c72a4497be2e8b8f16f8dc4b429e8e`).
- **Limits:** Word 2007 remains Partial; canvas/Google Docs/Sheets/Slides/WPS and elevated apps unsupported/untested; named-app visual morph/dwell and non-overlap chip confirmation pending; Google Keep/real Sheets UI unverified; Android five-device `FullCorpusInstrumentedTest` pending; preview unsigned artifacts; no workflow **Verified**; stable release blocked by signing/unverified workflows.