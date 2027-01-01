# Lekhok — all-platform tested checklist

**Date:** 2026-11-24 (historical baseline); **latest automatable gate:** 2027-01-01; **latest live matrix:** 2027-01-02 (Google Drive sync OAuth recovery and convergent merge: desktop Rust **305/5 ignored**, web **167 tests**, core 241/2, mobile 184, bench `--check` PASS, langpacks 100%/100%, ablation +0.0, Android JVM 33/0 + assembleDebug PASS; live two-device/account checks Untested; prior Floating bar rounded backdrop, Settings button and bar keyboard button removed: **26/26** checks PASS on clean debug exe **30,534,144 bytes**, collapsed/expanded rounded concentric 22px/18px corners, expand over 392 ms syncError 0.000890 leftHeld/bottomHeld true, collapse over 495 ms syncError 0.000955 leftHeld/bottomHeld/nativeHeld true, `barSettings` opens Settings on Appearance before power, no `barKeyboard` control, pixel capture corners transparent/halo-free across 41 collapsed + 24 expanded frames, drag/caret/theme/language/show reset/focus pass; prior Floating bar left/bottom anchored with shadowless native window and synchronized border: **22/22** checks PASS on clean debug exe **30,534,144 bytes**, expand over 400 ms syncError 0.000911 leftHeld true, collapse over 491 ms syncError 0.000955 leftHeld/nativeHeld true, outer=client 200x40/560x56, 110-frame screen capture border constant 328/1056 px and 4px inset with no DWM shadow, drag/caret/theme/language/show reset/focus pass; prior Floating bar rectangular backdrop synchronized with front card: **22/22** checks PASS on clean debug exe **30,534,144 bytes**, backdrop 200x40/560x56 and card 192x32/552x48 both on 460 ms timeline, sync error 0.0000396 expand / 0.0000331 collapse including backdrop, native held until both finish, drag/caret/theme/language/focus pass; prior Floating bar collapse/expand front/background synchronization: **22/22** checks PASS on clean debug exe **30,534,144 bytes**, expand syncError 0.00003 over 476 ms, collapse syncError 0.000035 over 705 ms with native window held until card completed, all drag/caret/theme/language/focus checks pass; prior Floating bar slow smooth animation and left-side drag grip: **22/22** checks PASS on clean debug exe **30,534,144 bytes**, CSS card expands 192x32->552x48 via intermediate widths over 441 ms inside 560x56 viewport, collapses over 720 ms back to 192x32/200x40, left drag grip moves expanded bar [395,623]->[525,553] with foreground/expanded preserved, prior gradient pill/caret toggle checks pass; prior Floating bar gradient collapse-on-show and hover-expand toolbar with caret panel toggle: **18/18** checks PASS on clean debug exe **30,534,144 bytes**, collapsed pill 200x40 viewport/216x49 outer label-only, hover expands 512x56/528x65 with all controls, leave collapses, six distinct gradients, language label sync, tray/full reset collapsed, focus/blur expand/collapse, real caret button click opens/closes panel pressed state with target focus preserved; prior Numbered compose chips accept by pressing 1-4: **47/47** checks PASS on development seam, final clean debug exe **30,508,032 bytes**, payload/DOM numbers 1..N, number 2 accepts chip 2 while chip 1 selected, number 1 accepts chip 1 while chip 2 selected, out-of-range 5 types normally, numbers still work after shortcut rebind; prior Compose-accept shortcut is editable in Keyboard shortcuts: **38/38** checks PASS on development seam, final clean debug exe **30,505,472 bytes**, editable catalog row/Edit button/plain-Space blocked/Ctrl+Alt+Y save/hook rebind with old chord raw; prior Compose chip acceptance is Shift+Space with fixed shortcut-list entry: **32/32** checks PASS on development seam, final clean debug exe **30,496,256 bytes**, plain Space raw commit, Shift+Space selected-chip commit, arrows/Backspace/Escape/target-switch/Avro completion, fixed Compose overlay shortcut catalog + Settings row; prior Compose overlay local-first suggestion chips: **29/29** checks PASS on development seam, final clean debug exe **30,493,184 bytes**, local context continuation/completion/arrows/Space/Backspace/Escape/target-switch/Avro completion; prior Merge automatic layout detection into Auto: **70/70** checks PASS on development seam, final clean debug exe **30,392,832 bytes**, single Auto option; prior Auto layout detection across English/Avro/UniBijoy/UniBijoy Old: **70/70** checks PASS on development seam, final clean debug exe **30,397,440 bytes**; prior UniBijoy Old sign-first composition + chart fix: **12/12** checks PASS on development seam, final clean debug exe **30,324,736 bytes**; prior Bengali physical-key precision: **84/84** checks PASS on development seam, final clean debug exe **30,324,736 bytes**; prior Bengali layout sync + temporary physical-keyboard hook fix: 18/18 layout/focus checks PASS + 9/9 hook smoke checks PASS on debug exe 30,251,008 bytes; hook active only while keyboard visible, injected test keys ignored, bar clicks keep target focus; prior always-visible separate `lekhok-bar` window alongside main editor and Settings: 14/14 checks PASS, main-close and start-minimized bar visibility PASS, topmost primary bottom-center placement, language/theme sync, bar keyboard/power controls; prior Lekhok Keyboard outside Lekhok in real Notepad, Chrome textarea/contenteditable/password and Notepad++ — all four layouts exact UTF-8 read-back, focus stayed target, Chrome password refused; prior per-layout separate Lekhok Keyboard verification — English 15 / Avro 17 / UniBijoy 13 / UniBijoy Old 22 checks PASS after fixing Avro +/digit buffer; prior app-owned admin-free Lekhok Keyboard in Notepad/Chrome/WinForms normal/read-only/password/policy-blocked hosts + real mouse non-activation + per-app disabled gate; prior caret-menu Apply: terminal read-only Copy-only, Notepad++, Notepad, Word 2007, Win32 EDIT ValuePattern, RichEdit Copy-only, Chromium Edge/Chrome, Gmail live, WhatsApp WebView2 composer keyboard + mouse-click flow, canvas, plus caret-menu Reply/New actions in Notepad++ keyboard flow, Gmail Compose/selection, WhatsApp Reply/clipboard/New, and Chrome read-only selection, plus Setup Helper first-run/Basic/Advanced/Show-on-startup, expanded Basic non-AI panels and sidebar top placement under Getting started, and Learned Data Clean & correct preview/apply/restore live checks; IntelliJ skipped per user opt-out, modern Word not installed; no workflow Verified).
**Rule:** a box is checked **only** when the item was actually tested and passed.
Unchecked items are either not done or not yet verified; they are for later work.

## 2027-01-02 - Google Drive sync OAuth recovery, convergent merge and fail-closed hardening (local)

Run on Windows 11 x64 with the 2027-01-02 local gate (parallel jobs, separate `CARGO_TARGET_DIR` values); no compatibility row becomes **Verified**; live Google account checks remain Untested.

- [x] OAuth missing-secret recovery: `resolve_oauth_client_parts` error names the official build, `LEKHOK_GOOGLE_CLIENT_SECRET` rebuild, and Settings -> Sync -> Advanced custom-client path; optional `driveClientId`/`driveClientSecret` fields restored under Advanced (blank = built-in client, supplied values pass through `drive_connect`, secret input cleared after connect/disconnect/load, stored secret binds per client ID and never borrows the built-in secret); static tests updated in `builtin-google-oauth.test.mjs` and `phase2-backup.test.mjs`.
- [x] Convergent merge: profile revision clock advances on canonical learned-data change (profile-only edits move `updated_at_unix`/writer); equal-metadata merges tie-break on canonical content; device-local stats/preferences/engine disabled-apps zeroed in sync snapshots; hashed tombstone clocks/clears propagate repair/re-learn/clean; synced tombstone sets applied exactly before union merge; first-sync zero clocks stamped after merge. New unit tests: `tombstone_clear_propagates_and_relearned_word_stays`, `profile_only_change_bumps_profile_clock_and_updated_at`, `equal_metadata_merge_is_commutative`, `stamp_zero_clocks_only_stamps_zero_entries`.
- [x] In-flight safety + fail-closed Drive: settings/profile fingerprint re-check with bounded re-sync; account lookup fail-closed (no folder-ID identity) before folder creation; known root verified by ID; duplicate shared files fail closed; ETag required for upload; `nextPageToken` pagination (20-page bound); 403 rate-limit transient vs auth; revoked/`invalid_grant` -> `needs_reconnect`; connect/confirm/check/disconnect share the sync guard; passphrase session refresh on new/remembered input and clear when Remember turns off.
- [x] Full local gate: desktop Rust **305 passed / 5 ignored**; web build + **167 tests**; contrast **246/0/12** PASS; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (final rerun p50 **0.1563** / p95 **0.3234** / mean **0.1608 ms**; parallel-load p50 0.3063 / p95 1.5161 / mean 0.4600 ms); bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.015 ms**; mismatch next 137, typos 0, grammar 0); langpacks **100.0%/100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; Android core sync/privacy PASS + JVM **33/0** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [x] Release prep `v0.1.40-preview` (version_code 140): manifests/locks bumped; 3-ABI Android core rebuilt + `android/core-artifacts.json` resynced (`source_sha256=410f708c3f331407ea63cc54efb56817c5af4821baa8c6d6ba7a9eed3b4e014b`; arm64 `1d1e3c16...`, armeabi-v7a `e7731e28...`, x86_64 `68db55c4...`); post-bump desktop **305/5 ignored**, web **167**, core **241/2 ignored**, Android JVM **33/0** + `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (debug APK **18,922,425 bytes** SHA-256 `134366D28D95E9941F5C77232E711823B372F72EF3D3CD02DBA7E07DC3BD2DF2`); verify-version PASS.
- [ ] Live Google checks pending: real sign-in/consent, visible `app.lekhok.desktop` folder inspection, two-device merge/conflict, wrong passphrase, revoked-token reconnect, missing/moved/duplicate folder, disconnect during sync; local built-in-client sign-in still requires a build embedding `LEKHOK_GOOGLE_CLIENT_SECRET` (CI/release verified) or the Advanced custom-client path; no workflow **Verified**; preview unsigned/debug-signed unless secrets configured.

## 2027-01-01 - Floating bar rounded backdrop, Settings button and bar keyboard button removed (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/floating-bar-left-native-animation`, final clean debug exe **30,534,144 bytes** at 2027-01-01 23:35:18; user appdata/settings restored to pre-test backup SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`; no compatibility row becomes **Verified**.

- [x] Rounded unified background: `.bar-backdrop` uses `border-radius: 22px` while `.editor-card` keeps `border-radius: 18px` at its 4px inset, giving concentric corners in collapsed (200x40 backdrop / 192x32 card) and expanded (560x56 / 552x48) states; static theme test asserts both radii.
- [x] Expanded **Open Settings** button: `barSettings` placed before `barPower` with `title`/`aria-label` `Open Settings`; click handler calls `desktop_open_settings` with `{ section: "appearance" }`; static floating-bar test asserts presence, label, command and click behavior.
- [x] Floating-bar keyboard button removed: `barKeyboard` markup/icon and `keyboard_open` click handler removed from `bar.html`/`bar.ts`; main toolbar **Keyboard** button and tray menu remain and `keyboard-window.test.mjs` asserts the bar omits the keyboard while the main window keeps it.
- [x] Static tests: web build + **167 tests** PASS (updated floating-bar, keyboard-window and theme-coverage assertions).
- [x] Full local gate: desktop Rust **301 passed / 5 ignored**; web build + **167 tests**; contrast **246/0/12** PASS; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (quiet serial p50 **0.1447** / p95 **0.1832** / mean **0.1250 ms**; parallel-load p50 0.3880 / p95 1.1619 / mean 0.4898 ms); bench **10+1** + `--check` PASS (175 samples p50 **0.003** / p95 **0.006** / p99 **0.020 ms**; mismatch next 137, typos 0, grammar 0); langpacks **100.0%/100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; Android core sync/privacy PASS + JVM **33/0** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [x] Live verification on clean exe (no seam): **26/26 checks PASS** with real Win32 hover/click/drag + CDP + WinForms host - collapsed/expanded backdrop radius 22px / card radius 18px concentric; expand intermediates `249..549` over **392 ms** syncError **0.000890** `leftHeld=true`/`bottomHeld=true`, final 560x56/552x48; collapse intermediates `495..195` over **495 ms** syncError **0.000955** `leftHeld=true`/`bottomHeld=true`/`nativeHeld=true`, final 200x40/192x32; `barSettings` labelled/positioned before power at `[475,12,32,32]`, click opened Settings on Appearance (`opened=true`, main visible); no `barKeyboard` control; drag `[583,632,560,56]` -> `[693,562,560,56]`, collapse `[693,578,200,40]`; six themes, language label, show reset, focus/blur, caret pressed state/focus preserved; settings restored.
- [x] Screen-frame pixel capture (`rectcap3`, analyzer `analyze-rounded3.mjs`): static collapsed **41 frames** and static expanded **24 frames** all outer corners transparent (background pixels `[12,12,12]`/`[11,11,11]`), mid-edge ring `rgb(255,248,240)`, card inset 4px, no outside halo/shadow; expanded card `[587,636,552,48]`, collapsed card `[587,652,192,32]`; one transient collapse-boundary frame (`frame 58`, 1992 ms) showed old bottom-corner antialias `[180,175,169]` for one frame only.
- [ ] Limits: CSS 460 ms shared-timeline animation (reduced motion disables transitions); native window resizes at start/end only (one transient collapse-boundary capture frame possible); live sync measured via DOM samples plus screen-frame pixels rather than continuous video; rounded backdrop 22px concentric with 18px card at 4px inset; bar keyboard button intentionally removed (main toolbar/tray entry remains); transient state resets on show; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 - Floating bar left/bottom anchored with shadowless native window and synchronized border (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/floating-bar-left-native-animation`, final clean debug exe **30,534,144 bytes** at 2027-01-01 23:18:06; user appdata/settings restored to pre-test backup SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`; no compatibility row becomes **Verified**.

- [x] Left/bottom anchor geometry: `bar_target_rect` keeps `x = old_x` and anchors `y = old_y + old_h - height` (rightward/upward expand, leftward/downward collapse, DPI/inset/work-area clamped); `desktop_start_drag` resizes to expanded bounds before `start_dragging`; CSS `.bar-backdrop` `left: 0; bottom: 0`, `.editor-card` `left: 4px; bottom: 4px`, `translateX(-50%)` removed, `.bar-collapsed` width 190px and `.bar-actions` width 550px/height 32px start-aligned.
- [x] Border/shadow lag: `ensure_bar_window` uses `.decorations(false) .shadow(false) .transparent(true)`, removing the Windows DWM frame/shadow that followed native outer bounds (216x49/576x65) and trailed the CSS backdrop/card; outer rect now equals client rect (200x40/560x56 at 100% DPI); card keeps inset highlight and 1px `--bar-line` border on the shared 460 ms timeline.
- [x] Static tests: web build + **166 tests** updated for left-anchored backdrop/card, no `translateX(-50%)`, start-aligned label/toolbar, and `.decorations(false) .shadow(false) .transparent(true)` in `ensure_bar_window`.
- [x] Full local gate: desktop Rust **301 passed / 5 ignored**; web build + **166 tests**; contrast **246/0/12** PASS; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; `predict_bench` **640/210/0** (serial p50 **0.1433** / p95 **0.1756** / mean **0.1248 ms**); bench **10+1** + `--check` PASS (serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; mismatch next 137); langpacks **100.0%/100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; Android core sync/privacy PASS + JVM **33/0** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [x] Live verification on clean exe (no seam): **22/22 checks PASS** with real Win32 hover/click/drag + CDP + WinForms host - collapsed rect equals client 200x40 at transparent html/body with backdrop 200x40 `rgb(255,248,240)` and card 192x32 inset 4px; expand intermediates `249..549` over **400 ms** syncError **0.000911** `leftHeld=true`; collapse intermediates `495..195` over **491 ms** syncError **0.000955** `leftHeld=true`/`nativeHeld=true`; drag moved expanded bar and collapse kept left/bottom; six themes, language label, show reset, focus/blur, caret pressed state/focus preserved; settings restored.
- [x] Screen-frame pixel capture (110 frames): backdrop bbox left/bottom fixed while width/height animated 200x40 -> 560x56 -> 200x40; card bbox exactly 4px inset every size-changing frame; exact border color count constant 328 collapsed / 1056 expanded with no border-color lag; DWM shadow/border outside painted bbox absent.
- [ ] Limits: CSS 460 ms shared-timeline animation (reduced motion disables transitions); native window resizes at start/end only (one capture frame at the native collapse snap can show the window clipped to 200x24 before repaint); live sync measured via DOM samples plus screen-frame pixels rather than continuous video; rectangular backdrop intentionally retained; transient state resets on show; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 – Floating bar rectangular backdrop synchronized with front card (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/floating-bar-sync-backdrop`, final clean debug exe **30,534,144 bytes** at 2027-01-01 21:49:07; user appdata/settings restored to pre-test backup SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`; no compatibility row becomes **Verified**.

- [x] Rectangular theme backdrop retained as `.bar-backdrop` (`background: var(--bg)`, 200x40 -> 560x56, fixed bottom-center, z-index 0) while bar-mode `<html>` becomes transparent; rounded `.editor-card` 192x32 -> 552x48 stays 4px inside with z-index 1; both share the 460 ms `--bar-anim-duration`/`--bar-anim-ease` timeline and `bar-resetting`/reduced-motion rules include the backdrop.
- [x] Static tests: web build + **166 tests** updated for barBackdrop element/root transparency/backdrop sizes/background/shared transition/z-index/reset/reduced-motion rules.
- [x] Live verification on clean exe (no seam): **22/22 checks PASS** with real Win32 hover/click/drag + CDP + WinForms host — collapsed html/body transparent, backdrop 200x40 `rgb(255,248,240)`, card 192x32 at 4px inset; expand intermediates over 467 ms with sync error including backdrop progress **0.0000396**, final backdrop 560x56/card 552x48/560x56 viewport; collapse intermediates over 718 ms with sync error **0.0000331** including backdrop and native held until complete then 200x40; controls, drag/caret/theme/language/show reset/focus pass; settings restored; final clean source/exe no seam markers.
- [x] Full local gate: desktop Rust **301 passed / 5 ignored**; web build + **166 tests**; contrast **246/0/12** PASS; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final serial p50 **0.1436** / p95 **0.2033** / mean **0.1282 ms**); bench **10+1** + `--check` PASS (final serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.008 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [ ] Limits: CSS 460 ms shared-timeline animation; reduced-motion disables transitions; native window resizes at animation start/end only; live sync measured via DOM progress samples rather than video; rectangular backdrop retained per user request; transient state resets on show; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer proof, host matrix, legacy HKLM cleanup and all-six-theme full app matrix remain open; no version bump/tag/release.

## 2027-01-01 – Floating bar collapse/expand front/background synchronization (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/floating-bar-sync-collapse`, final clean debug exe **30,534,144 bytes** at 2027-01-01 21:27:11; user appdata/settings restored to pre-test backup SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`; no compatibility row becomes **Verified**.

- [x] Shared 460 ms timeline token `--bar-anim-duration`/`--bar-anim-ease` applied to card width/height, `.bar-actions` opacity/visibility and `.bar-collapsed` opacity/visibility; removed shorter content fades/delays so front content and gradient background progress/finish together; removed outer clipped box-shadow for inset highlight/border; native collapse triggered by card `transitionend` width (`finishNativeCollapse`, 480 ms fallback, reduced-motion 0 ms) only after card finish; `bar-resetting` makes show reset instant.
- [x] Static tests: web build + **166 tests** updated to assert shared timeline vars, same transitions on card/actions/label, no outer shadow clip, transitionend/finishNativeCollapse, reduced-motion and bar-resetting reset.
- [x] Live verification on clean exe (no seam): **22/22 checks PASS** with real Win32 hover/click/drag + CDP + WinForms host — expand card intermediates `301..547` over 476 ms with front/background sync error **0.00003**; collapse card intermediates `495..197` over 705 ms with sync error **0.000035** and native window held expanded (`nativeHeld=true`) until card finished then shrank to 200x40; controls, drag grip, caret toggle, theme gradients, language label, show reset, focus/blur and real drag all passed; settings restored; final clean source/exe no seam markers.
- [x] Full local gate: desktop Rust **301 passed / 5 ignored**; web build + **166 tests**; contrast **246/0/12** PASS; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final serial p50 **0.1477** / p95 **0.1975** / mean **0.1296 ms**); bench **10+1** + `--check` PASS (final serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [ ] Limits: CSS 460 ms shared-timeline animation; reduced-motion disables transitions; native window resizes at animation start/end only; live sync measured via DOM progress samples rather than video; transient state resets on show; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer proof, host matrix, legacy HKLM cleanup and all-six-theme full app matrix remain open; no version bump/tag/release.

## 2027-01-01 – Floating bar slow smooth animation and left-side drag grip (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/floating-bar-animation-drag`, final clean debug exe **30,534,144 bytes** at 2027-01-01 21:11:58; user appdata/settings restored to pre-test backup SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`; no compatibility row becomes **Verified**.

- [x] Smooth CSS-first expansion/collapse: fixed bottom-centered `.editor-card` 192x32 -> 552x48 with 420 ms cubic-bezier width/height transitions and opacity crossfade; `.bar-actions` fixed 550 px centered so controls do not reflow/jitter; transparent native window 200x40 client (216x49 outer) expands immediately to 560x56 client (576x65 outer) on hover and shrinks 450 ms after collapse starts via `barNativeExpanded`/`nativeCollapseTimer`; `pointermove` re-arms hover after hidden/show stale pointer state; no per-frame native resize (removed Rust tween).
- [x] Left drag grip button: `barDragHandle` left of mic with six-dot icon/tooltip `Drag floating bar`; `wireDragHandles` allows pointerdown on `#barDragHandle`/empty toolbar to call `desktop_start_drag`, stops bubbling, keeps expanded state/cursor grab/grabbing; other buttons unaffected; toolbar fits 560x56 client with no clipping.
- [x] Tests: desktop Rust **301 passed / 5 ignored** (geometry expectations updated to 560 expanded client width; native tween test removed); web build + **166 tests** (+1 static slow animation/left drag test; theme gradient/layout test updated); contrast **246/0/12** PASS.
- [x] Live verification on clean exe (no seam): **22/22 checks PASS** with real Win32 mouse hover/click/drag + CDP + WinForms host — collapsed pill 200x40 client/216x49 outer; hover animation sampled intermediate card widths `311..549` over 441 ms ending 552x48 card / 560x56 viewport / 576x65 outer; all controls incl. left drag grip visible/no clipping/target foreground preserved; pointer leave collapsed through card intermediates over 720 ms to 192x32/200x40; six distinct gradients; language label sync/restore; tray->full show reset collapsed; focus/blur expand/collapse; real caret button click opens/closes panel with pressed state and target focus/text unchanged; left grip cursor grab; real mouse drag moved expanded bar `[395,623,576,65]` -> `[525,553,576,65]` keeping expanded and target foreground; pointer leave after drag collapses cleanly. Final clean source/exe no seam markers; settings restored.
- [x] Full local gate: desktop Rust **301 passed / 5 ignored**; web build + **166 tests**; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final serial p50 **0.1419** / p95 **0.1776** / mean **0.1227 ms**); bench **10+1** + `--check` PASS (final serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.008 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **246/0/12** PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [ ] Limits: CSS 420 ms card animation + reduced-motion disables transitions; native window resizes at animation start/end only; live timing measured via DOM card widths/timestamps not video frames; collapsed/expanded transient and resets on show; 150% DPI drag and live voice audio not re-measured; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer proof, host matrix, legacy HKLM cleanup and all-six-theme full app matrix remain open; no version bump/tag/release.

## 2027-01-01 – Floating bar gradient collapse-on-show and hover-expand toolbar with caret panel toggle (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/floating-bar-hover-gradient`, final clean debug exe **30,534,144 bytes** at 2027-01-01 20:49:40; user appdata/settings restored to pre-test backup SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`; no compatibility row becomes **Verified**.

- [x] Collapsed-on-show gradient pill: separate `lekhok-bar` window is transparent, starts at 200x40 logical client (216x49 outer at 100% DPI) showing only the current layout name (`barLayoutName` from Auto/English/বাংলা picker); all controls hidden; six themes define `--bar-grad-1..3` stops rendered as a 135-degree linear gradient; each show resets to collapsed via `show_bar_window`/`lekhok-bar-shown`.
- [x] Hover/focus expansion: pointer enter expands after 100 ms; pointer leave collapses after 220 ms; focus/select/drag guards, `userInteracted` startup guard, Escape collapse; async `desktop_set_bar_expanded` uses tested `bar_target_rect` geometry (DPI, frame insets, work-area clamp, bottom-center anchor) and Win32 `SetWindowPos` with no main-thread deadlock/activation; expanded client 512x56 (528x65 outer) shows mic, voice status, language select, keyboard, caret toggle, inline context and power controls without clipping.
- [x] Caret action panel toggle: expanded button `barCaretMenu` invokes async `desktop_toggle_caret_menu` -> `assist::toggle_caret_menu` (same eligibility/privacy/read-only gates as `Ctrl+Shift+Space`/icon); `assist::caret_menu_visible`, `desktop_caret_menu_visible` and `lekhok-caret-menu-visibility` events keep `aria-pressed`/tooltip (`Toggle caret action panel`/`Close caret action panel`) and accent styling synced; collapsed view still shows only layout name.
- [x] Tests: desktop Rust **301 passed / 5 ignored** (+1 geometry/DPI/frame-inset/clamp test); web build + **165 tests** (+3: floating bar hover/collapse static, caret toggle static, six-theme gradient tokens/CSS); contrast audit extended with gradient text/focus/status-dot pairs: **246 pairs, 0 below threshold, 12 manual review PASS**.
- [x] Live verification on clean exe (no source seam): **18/18 checks PASS** with real Win32 mouse hover/click + CDP + WinForms host — collapsed pill size/label/gradient; hover expands native window to full toolbar with all controls/no overflow and target foreground preserved; leave collapses; six theme gradients distinct; language change updates/restores collapsed label; tray->full show resets collapsed; focus/blur expand/collapse; real click caret button opens `Lekhok actions` panel with pressed state while target focus and host text unchanged; second click closes and restores unpressed tooltip; pointer leave collapses. Final clean source/exe verified no seam markers; settings restored to backup hash.
- [x] Full local gate: desktop Rust **301 passed / 5 ignored**; web build + **165 tests**; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final serial p50 **0.1411** / p95 **0.1762** / mean **0.1221 ms**); bench **10+1** + `--check` PASS (final serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **246/0/12** PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [ ] Limits: collapsed/expanded state is transient memory-only and resets on show; OS drag-while-expanded and live voice audio not exercised in this live run (existing drag/voice paths preserved, static/unit covered); hover requires pointer, focus expansion supported when bar receives focus; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer proof, host matrix, legacy HKLM cleanup and all-six-theme full app matrix remain open; no version bump/tag/release.

## 2027-01-01 – Numbered compose chips accept by pressing 1-4 (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/compose-numbered-chips`, final clean debug exe **30,508,032 bytes** at 2027-01-01 19:30:48; user appdata/settings restored to pre-test backup SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`; no compatibility row becomes **Verified**.

- [x] Visible chips carry 1-based payload `number` (capped at 4) and render `.compose-chip-number` before source/text with theme tokens via `textContent`; chip height estimate includes number-prefix width; overlay stays click-through/visual with no focusable controls/storage/network.
- [x] `compose_suggest::numbered_text_for(preview, number)` returns exact chip text by 1-based number with shared stale-preview guard and no selection change; `selected_text_for` shares helper; `keyboard_input` matches plain unmodified 1-4 after configured accept chord/shortcut pass-through, excludes AltGr/altgr latch, accepts chip N exact text + trailing space independent of selection, clears word/preview/swallows; out-of-range/stale/empty-word/Shift/Ctrl/Alt/AltGr digits keep normal typing/shortcut behavior; plain Space raw and editable selected-chip shortcut unchanged.
- [x] Rust tests: desktop Rust **300 passed / 5 ignored** (+2 tests: numbered chip lookup and number-key acceptance independent of selection with fallback/modifier coverage); web build + **162 tests** (updated compose-overlay static assertions for number payload/rendering/policy).
- [x] Live development seam (temporary non-committed injected-key acceptance): **47/47 checks PASS** against two WinForms hosts — payload/DOM numbers 1..N first in each chip row; physical number 2 accepted chip 2 (`computers `) while chip 1 selected; physical number 1 accepted chip 1 (`computer `) while chip 2 selected; physical number 5 with two chips typed normally (`comput5` preview, host unchanged, Escape cancelled); numbered chips and number 2 acceptance still worked after Settings UI rebind to Ctrl+Alt+Y; prior completion/continuation/arrows/plain-Space/Shift+Space/Backspace/Escape/Avro/target-switch/editable shortcut checks passed. Final clean source/exe free of seam markers.
- [x] Full local gate: desktop Rust **300 passed / 5 ignored**; web build + **162 tests**; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final serial p50 **0.1470** / p95 **0.2282** / mean **0.1478 ms**; parallel-load p50 0.2103 / p95 0.6287 / mean 0.2760 ms); bench **10+1** + `--check` PASS (final serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [ ] Limits: numbers 1-4 are fixed built-in keys (not rebindable); plain 1-4 consumed for matching chips while visible (digits beyond visible count, modified/AltGr digits, stale/empty-word keep normal behavior); AI remote completion not live-asserted (endpoint absent; gating/stale/cancel/ordering unit/static covered); overlay visual/click-through no focusable screen-reader controls; real hardware physical-key check manual (`LLKHF_INJECTED` ignored); B.2/B.3 expiry 2027-06-30; Android has no compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no version bump/tag/release.

## 2027-01-01 – Compose-accept shortcut is editable in Keyboard shortcuts (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/editable-compose-shortcut`, final clean debug exe **30,505,472 bytes** at 2027-01-01 18:08:24; user appdata/settings restored to pre-test backup SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`; no compatibility row becomes **Verified**.

- [x] `compose.accept_chip` catalog entry is editable (`editable: true`) under **Compose overlay**, defaults to `Shift+Space`; Settings row shows enabled **Edit**; frontend validation blocks plain Space (`Plain Space is reserved for the raw compose preview...`) and none; backend normalization rejects plain Space/none and accepts custom chords.
- [x] `keyboard_input.rs` parses canonical chords (modifiers + letters/digits/punctuation/named keys/arrows/Home/End/PageUp/PageDown/Insert/Delete/F1–F12), stores memory-only `COMPOSE_ACCEPT` state, matches configured chord before shortcut pass-through; `shortcuts::apply_shortcuts` binds saved chord via `bind_compose_accept`; invalid stored values fail closed to default Shift+Space; configured chord accepts selected chip exact text + trailing space or raw fallback; plain Space always raw preview; old chord stops accepting after rebind.
- [x] Rust tests: desktop Rust **298 passed / 5 ignored** (+1 new configurable-chord test and updated catalog test; updated classification for new keys); web build + **162 tests** (updated static assertions for editable/plain-Space/hook binding).
- [x] Live development seam (temporary non-committed injected-key acceptance): **38/38 checks PASS** against two WinForms hosts — prior local continuation/completion/arrows/plain-Space/Shift+Space/Backspace/Escape/Avro/target-switch checks all pass; catalog row editable true/default Shift+Space/active; Settings row enabled **Edit**; shortcut editor blocks plain Space with save disabled; recorder captures Ctrl+Alt+Y and Save persists `Ctrl+Alt+Y`; Settings row updates with Edit still enabled; physical old Shift+Space now commits raw preview (not chip); physical Ctrl+Alt+Y accepts selected chip exact + trailing space. Final clean source/exe free of seam markers.
- [x] Full local gate: desktop Rust **298 passed / 5 ignored**; web build + **162 tests**; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final serial p50 **0.1474** / p95 **0.2777** / mean **0.1399 ms**; parallel-load p50 0.2253 / p95 0.4373 / mean 0.2398 ms); bench **10+1** + `--check` PASS (final serial 175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [ ] Limits: plain Space and none cannot be assigned; single chord only (no multi-key sequences); AI remote completion not live-asserted (endpoint absent; gating/stale/cancel/ordering unit/static covered); overlay visual/click-through no focusable screen-reader controls; real hardware physical-key check manual (`LLKHF_INJECTED` ignored); B.2/B.3 expiry 2027-06-30; Android has no compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no version bump/tag/release.

## 2027-01-01 – Compose chip acceptance is Shift+Space with fixed shortcut-list entry (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/compose-chip-shift-space`, final clean debug exe **30,496,256 bytes** at 2027-01-01 18:34:19; user appdata/settings restored to pre-test backup SHA-256 `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`; no compatibility row becomes **Verified**.

- [x] `keyboard_input.rs` keeps plain Space on the existing raw-preview commit path even while chips are visible; Shift+Space accepts the visibly selected chip exact full text plus trailing space or falls back to raw preview when no chip is current; empty-word pass-through, arrows cycling, Enter/Tab raw preview, Backspace/Escape/target/gate/layout/hide/cap clear unchanged.
- [x] Fixed shortcut list entry: `compose.accept_chip` under **Compose overlay** with label `Accept selected compose chip`, binding `Shift+Space`, description clarifying plain Space raw-preview behavior; backend fixed-row pinning/priority/no-override conflict handling; frontend disabled `Fixed` button, conflict block without Force override, compose-scope reservation; searchable/filterable Settings table row.
- [x] Rust tests: desktop Rust **297 passed / 5 ignored** (+2: fixed compose shortcut listed/non-overridable/tamper-clamped and Shift+Space fallback/stale-preview test); updated keyboard arrows/Space test proves plain Space commits raw preview and Shift+Space commits selected chip.
- [x] Web build + **162 tests** (updated shortcut-catalog and compose-overlay static assertions for Shift+Space, plain Space, fixed read-only shortcut row, compose conflict text).
- [x] Live development seam (temporary non-committed injected-key acceptance): **32/32 checks PASS** against two WinForms hosts — local continuation `with local`, plain Space commits raw `both with ` (not chip), completion `computer`/`computers` with ArrowRight/Left cycle, physical Shift+Space commits cycled `computers ` (not raw preview), `progr` -> Backspace `prog` recompute, Escape cancel, explicit Avro `বাংল` completions `বাংলাদেশ`/`বাংলাদেশের` + Shift+Space exact `বাংলাদেশ `, target switch clears overlay/chips with no stale commit/host B untouched, catalog row fixed `Shift+Space`/editable false/active/Compose overlay count 1, Settings table disabled Fixed row with exact label/description/scope/binding. Final clean source/exe free of seam markers.
- [x] Full local gate: desktop Rust **297 passed / 5 ignored**; web build + **162 tests**; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (serial p50 **0.1668** / p95 **0.4013** / mean **0.1957 ms**; parallel-load p50 0.3131 / p95 0.9459 / mean 0.4213 ms); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.008** / p99 **0.022 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [ ] Limits: fixed/read-only shortcut not rebindable; overlay visual/click-through no focusable screen-reader controls; AI remote completion not live-asserted (endpoint absent; gating/stale/cancel/ordering unit/static covered); real hardware physical-key check manual (`LLKHF_INJECTED` ignored); B.2/B.3 expiry 2027-06-30; Android has no compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no version bump/tag/release.

## 2027-01-01 – Compose overlay local-first suggestion chips with Space acceptance (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/compose-suggestion-chips`, final clean debug exe **30,493,184 bytes** at 2027-01-01 17:59:31; user appdata/settings restored to pre-test backup SHA-256 `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`; no compatibility row becomes **Verified**.

- [x] `compose_suggest.rs` local-first chips: shared `Engine::predict` word completion + local/shared dictionary prefix completion, then next-word/continuation; fixed bounds (max 3 local, 4 total, 64 chars/5 words); reuses bounded `ComposeFieldContext` from existing `read_focused_field` reader (cached per word, preview-only fallback, no extra field read); suffix mid-word suppression; privacy/secret/app gates; preview/chip state never logged/learned/persisted.
- [x] Optional AI continuation is off-hook and gated by existing opt-in (`assist_enabled` + `assist_ai`, not incognito, no explicit AI active), quiet pause (`compose_ai_delay`, cold local extra wait), min interval, target/foreground/privacy/prose gates, cancellation/revision stale guards, and pure-continuation validation rejecting corrections/rewrites; local chips remain primary.
- [x] Exact contract/input: Space accepts the visibly selected chip exact full text plus trailing space (otherwise raw preview); Enter/Tab keep raw preview; Left/Right cycle visible chips without clearing; Backspace recomputes; Escape/target/gate/layout/hide/cap clear; overlay payload carries exact chip text/source/selected, dynamic height/clamping for wrapped chips, click-through/visual only, no focusable controls/storage/network.
- [x] Tests: desktop Rust 295 passed / 5 ignored (+10 compose overlay/suggest tests for payload/chips height+flip, selection/preview mismatch, local completion/continuation, local-before-AI append, privacy/bounds, suffix safety, AI pure-continuation validation, keyboard arrows/Space exact chip commit); web build + 162 tests (+2 compose-overlay static chip/AI/policy/no-focusable/no-storage/no-network assertions).
- [x] Live development seam (temporary non-committed injected-key acceptance): **29/29 checks PASS** against two WinForms hosts — Auto hidden-local continuation `with local` from context `both ` (local selected/DOM exact/card 64px/host foreground, Space commits `both with local `, payload clears); completion chips `computer`/`computers` for `comput` with ArrowRight/Left cycle and DOM selection, Space commits cycled `computers ` not raw preview; `progr` -> Backspace `prog` recompute; Escape cancel no commit; explicit Avro `বাংল` -> local completions `বাংলাদেশ`/`বাংলাদেশের`, Space commits exact `বাংলাদেশ `; target switch clears overlay/chips with no stale commit and host B untouched; no focusable overlay controls. Final clean source/exe free of seam markers.
- [x] Full local gate: desktop Rust **295 passed / 5 ignored**; web build + **162 tests**; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (p50 **0.1541** / p95 **0.3285** / mean **0.1620 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.009 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android core sync/privacy PASS + `:app:testDebugUnitTest` **33 tests / 0 failures** + `:app:assembleDebug` PASS (APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [ ] Limits: AI remote completion not live-asserted in this run (configured localhost endpoint absent; AI gating/stale/cancel/ordering unit/static covered); chip text bounded 64 chars/5 words; visual click-through overlay has no focusable screen-reader controls; AI-only chip can be selected after pause; real hardware physical-key check manual (`LLKHF_INJECTED` ignored); B.2/B.3 expiry 2027-06-30; Android has no compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no version bump/tag/release.

## 2027-01-01 – Merge automatic layout detection into Auto (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/merge-auto-layout-into-auto`, final clean debug exe **30,392,832 bytes** at 2027-01-01 16:54:45; original settings backup unchanged `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`, current user Auto settings backup restored `A87D1C9FAD5DE34F39FE33965ABEA33649C2169691AC4FF27EA2707524F01CFA`; no compatibility row becomes **Verified**.

- [x] Removed separate `autoLayout` setting/backup field/toggle, `lekhok-auto-layout` event, `apply_auto_layout` path, floating-bar `Auto layout` option and duplicated keyboard label. `Auto` (`suggestionLanguage: "auto"`) is now the single automatic mode: `KeyboardLayout::from_settings` maps it to `Auto`, `sync_keyboard_input_layout`/Settings Save/bar/keyboard use it, and the temporary hook/detector runs only while Auto is selected with a visible Lekhok surface. Default remains English; explicit English/বাংলা boards override and release Auto; legacy `autoLayout` keys are ignored and stripped on save; phonetic fix chip excluded.
- [x] Auto UI/badges unified: editor/bar/overlay/keyboard show `Auto`, `Auto · Board` or `Auto? Board`; Settings has Auto/English/বাংলা radios (Auto copy explains local detection and policy B.3 hook) with no separate Auto layout toggle; floating bar exposes Auto/English/বাংলা boards only; keyboard selector is English/Auto/Avro/UniBijoy/UniBijoy Old.
- [x] Policy B.3 renamed/updated to **Temporary Auto-mode hook and visible layout detection** with owner approval for merging into Auto; §2, §3 rule 9, §6 and Appendix A updated; README/architecture/status/checklist/gaps/plan updated.
- [x] Development live seam (temporary, non-committed injected-key acceptance): **70/70 checks PASS** — bar Auto sets language auto/no autoLayout field, hook active; external hook exact preview/commit for English/Avro/UniBijoy/Old (`hello`, `আমি`, `কি`, `কো`), AltGr `উ`, literal `hello,`, Backspace/Escape, badges/bar mirror, host unchanged before commit/foreground preserved; manual English override/re-select Auto; on-screen Auto keyboard previews/commits `কি`, buttons override/restore; Settings Auto radio checked and no old checkbox; editor rapid pending-Space flush `hello `, Avro real-Space `hello আমি `, UniBijoy/Escape, tapped AltGr `উ`/Escape and persistent Auto board badges. Final clean source/exe free of seam markers; final app PID 20632 showed `suggestionLanguage: "auto"`, no `autoLayout` field, hook true, Auto badge, bar values `auto/english/bengali:*`.
- [x] Full local gate: desktop Rust **285 passed / 5 ignored**; web build + **160 tests**; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (p50 **0.1823** / p95 **0.3731** / mean **0.2036 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.011** / p99 **0.106 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android core sync/privacy PASS and `:app:assembleDebug` PASS (core/artifacts unchanged; APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [ ] Limits: compact local word evidence can leave unknown single words visibly `Auto?` or fail closed to English; 256-stroke cap auto-commits a segment; real physical-hardware key check manual (`LLKHF_INJECTED` ignored); Android has no Auto layout UI/IME mode (shared core only); B.3 expires 2027-06-30; Android device instrumented test not run; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no version bump/tag/release.

## 2027-01-01 – Auto layout detection across English/Avro/UniBijoy/UniBijoy Old (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/auto-layout`, final clean debug exe **30,397,440 bytes** at 2027-01-01 16:29:12; user settings restored hash `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`; no compatibility row becomes **Verified**.

- [x] Shared pure `core/src/auto_layout.rs` detector replays physical `(base, shift, altgr)` strokes through all four boards and scores local word/marker/session evidence with no network, model, logging or persistence; `AutoSnapshot::badge()` shows `Auto · Board`/`Auto? Board`; 10 core auto-layout tests cover English/Avro/positional/Old, AltGr, ambiguity/fail-closed, mixed sentences/session memory, literal punctuation, common Avro words, Backspace/lifecycle and 256-stroke bound.
- [x] Explicit opt-in `autoLayout` setting (default false, backup/restore, schema 4 unchanged) in Settings and floating bar plus on-screen keyboard `Auto layout` button/board badge; enabling forces plain Auto suggestions while manual board/radio selection overrides; existing explicit layouts and plain Auto/English unchanged; phonetic fix chip excluded in Auto layout.
- [x] Policy amended (§2 Windows input, §3 rule 9, §6 UX, Appendix A) with owner-approved time-bound exception **B.3 Temporary Auto-layout hook** (expiry 2027-06-30): hook only while Auto layout selected and a Lekhok surface visible, injected events ignored, bounded memory-only strokes, sensitive/password/read-only/blocked/disabled/own-app pass-through, gate/target re-check before `SendInput`, no logging/learning/persistence/model/network; cleared on target/field/caret/gate/layout/hide/quit.
- [x] Hook/editor/bar/overlay/keyboard preview contract: Space/Enter/Tab commit exact visible preview (editor flushes pending preview before delimiter); Backspace edits; Escape/navigation cancels without rewriting committed text; punctuation stays literal; 256-stroke cap commits preview verbatim then restarts; right Alt tap/hold AltGr works in Auto/Old; on-screen keyboard ignores empty physical-reset preview race while local composition is active.
- [x] Live development seam (temporary non-committed injected-key acceptance): **70/70 checks PASS** — external hook Auto English/Avro/UniBijoy/Old previews and commits exact (`hello`, `আমি`, `কি` with `Auto? UniBijoy`, `কো`, AltGr `উ`, literal `hello,`), board badge/bar mirror/host-unchanged checks, Backspace/Escape, host foreground preserved; manual English override releases/re-enables hook; on-screen Auto layout previews `কি` and commits; keyboard English/Auto buttons; Settings checkbox; editor rapid pending-Space flush `hello `, Avro real-Space `hello আমি `, UniBijoy preview/Escape, tapped AltGr `উ`/Escape and persistent `Auto · English`/`Auto · Avro`/`Auto? UniBijoy`/`Auto · UniBijoy Old` badges. Final clean source/exe free of seam/debug markers.
- [x] Android 3-ABI core rebuilt after final fmt (`scripts/build-android-core.ps1 -SkipBindings`), `android/core-artifacts.json` re-recorded, `check-android-core-sync.mjs` PASS and `check-android-privacy.ps1` PASS; Gradle `:app:testDebugUnitTest` **33 tests / 0 failures**, `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21; APK **20,009,511 bytes** SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- [x] Full local gate: desktop Rust **285 passed / 5 ignored**; web build + **160 tests**; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (serial p50 **0.1490** / p95 **0.3562** / mean **0.1514 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.009** / p99 **0.027 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1 ignored + 2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; final clean debug exe `--build-info` `0.1.39-preview`/`gpt-6-luna`/builtin OAuth; final app PID 1548, Auto layout default off, bar option present, settings hash restored `EB76…68F34`.
- [ ] Limits: deterministic local scorer uses compact built-in word lists plus session/preferred board memory, so unknown single words can remain visibly ambiguous (`Auto?`) or fail closed to English; at 256 strokes a segment commits automatically before a new one begins; real physical-hardware key check manual (`LLKHF_INJECTED` ignored); Android has no Auto layout UI/IME mode (shared core only); B.3 expires 2027-06-30; Android device instrumented run not run (no device); clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no version bump/tag/release.

## 2027-01-01 – UniBijoy Old sign-first pre-base composition + original chart fix (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/unibijoy-old-sign-composition`, final clean debug exe **30,324,736 bytes** at 2027-01-01 15:18:50; user settings restored hash `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`; no compatibility row becomes **Verified**.

- [x] `layout::old` replays through the shared sign-first `Composer` (including old `ো`/`ৌ` pre-base signs and hasant conversion); pre-base signs bind to the following consonant mid-word (`... u d Y ...` → জছি, `JsudYVfm` → খুজছিলাম; `HfVhfdn icWcY` → ভালবাসি হয়েছে), trailing signs still attach to open cluster (`jd` → কি); classic tests unchanged.
- [x] Original UniBijoy chart restored: `q` = `ং`/`ঙ`, `\` = `ৱ`/`ৰ`, plus existing `x`/AltGr layers; tests assert all corrected rows; desktop `desktop_bengali_render` updated/added for old phrase and reported word.
- [x] Live development seam (temporary non-committed injected-key acceptance): **12/12 checks PASS** — external hook reports/commits exact `খুজছিলাম`, chart rows `ংঙ`, `ৱৰ`, `কো`, AltGr `উ`, foreground preserved; Lekhok editor keydown sequence renders exact `খুজছিলাম`; final clean source/exe free of seam markers.
- [x] Android native core rebuilt for all 3 ABIs and `android/core-artifacts.json` re-recorded; sync/privacy PASS; Gradle `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- [x] Full local gate: desktop Rust **281 passed / 5 ignored**; web build + **155 tests**; core **231 passed / 2 ignored**; mobile **174**; predict_bench **640/210/0** (serial p50 **0.1473** / p95 **0.2567** / mean **0.1631 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.003** / p95 **0.006** / p99 **0.035 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- [ ] Limits: real physical-hardware key check manual (`LLKHF_INJECTED` ignored); UniBijoy Old uses sign-first mid-word pre-base binding (trailing sign at word end still attaches to open consonant); Android instrumented device test not run; B.2 expires 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no version bump/tag/release.

## 2027-01-01 — Physical Bengali keystroke/composition precision audit (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/bengali-physical-key-precision`, final clean debug exe **30,324,736 bytes** at 2027-01-01 14:12:46; user settings restored hash `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`; no compatibility row becomes **Verified**.

- [x] `keyboard_input.rs` maps all 47 printable keys by US Set-1 scan code with scan/extended swallow ids and VK fallback only for scan 0; unit test covers every key and mismatched VK/scan; CapsLock passed through without clearing; Shift+Tab/navigation drop pending word; Enter/Tab commit then send key; single preview/commit renderer.
- [x] Avro special rules match `translit.rs` in tests and live: `:`, `^`, `$`, backtick, `+`, apostrophe and digits stay in word (`du:kho` → দুঃখ, `$500` → ৳৫০০, ৎ, একই); ordinary punctuation commits word plus literal delimiter; on-screen/editor grammar and live conversion updated.
- [x] UniBijoy/Old every key and layer matches shared core; Old AltGr tap toggles one-shot on release, hold applies while held without latching, repeat ignored, undefined AltGr+Shift `a` reports error/keeps tapped latch; on-screen selected-layer error and `—` label verified.
- [x] Development live seam (non-committed injected-key acceptance): **84/84 checks PASS** across Avro, UniBijoy and UniBijoy Old in an isolated WinForms host with exact cumulative host read-back and preserved foreground; final source/exe free of seam/debug markers.
- [x] Full local gate: desktop Rust **281 passed / 5 ignored**; web build + **155 tests**; core **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.1474** / p95 **0.2157** / mean **0.1491 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.008** / p99 **0.039 ms**; mismatch next 137); langpacks **100.0% / 100.0%** (60 cases); ablation **+0.0** PASS; FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21). Note: parallel core run hit 6 unrelated `download::tests` timing failures; serial rerun **230/0** PASS.
- [ ] Limits: real physical-hardware test remains manual (`LLKHF_INJECTED` ignored); Avro `,,` double-comma hasant unavailable in word mode (use `+`); period delimiter stays literal; Old AltGr+Shift on `a` undefined and reports error; B.2 expires 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme overlay/keyboard switching remain open; no version bump/tag/release.

## 2027-01-01 — Compose overlay anchors below the caret to avoid AI icon overlap (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/compose-overlay-below-caret`, final debug exe **30,320,640 bytes** at 2027-01-01 13:04:38; user settings restored backup SHA-256 `97D1362067C5329B6097066CEEFBB34196CF599AEDBA1D8DB016F5441F09B61C`; no compatibility row becomes **Verified**.

- [x] `compute_placement` anchors overlay top at `caret.bottom + 4px` logical gap (DPI-scaled), preserving right-edge horizontal shift/alignment and work-area clamp; bottom-edge fallback above caret; updated unit tests for normal, right-edge, bottom-edge, negative secondary monitor and 150% DPI.
- [x] Development live seam (temporary non-committed injected-key acceptance): measured target caret screen bottom `320`, overlay window top `324`, gap `4 px` below caret; composition visible while foreground stayed target. Final build contains no seam/debug strings.
- [x] Full local gate: desktop Rust **271 passed / 5 ignored**; web build + **155 tests**; core **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.1486** / p95 **0.2152** / mean **0.1370 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.008** / p99 **0.020 ms**; mismatch next 137); FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- [ ] Limits: bottom-edge fallback above caret may be near AI icon; real physical-hardware key check remains manual (`LLKHF_INJECTED` ignored); B.2 expires 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme overlay/keyboard switching remain open; no version bump/tag/release.

## 2027-01-01 — Caret-anchored live Bengali composition overlay for physical typing (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/compose-overlay`, final debug exe **30,320,640 bytes** at 2027-01-01 12:51:48 (CDP 9222); user settings restored backup SHA-256 `97D1362067C5329B6097066CEEFBB34196CF599AEDBA1D8DB016F5441F09B61C`; no compatibility row becomes **Verified**.

- [x] Final-build overlay smoke: Bengali hook active; `compose_overlay_payload` null initially; `compose.html` initialized theme; CDP `lekhok-compose-update` rendered `আমি` with `emerald` theme/right alignment; `lekhok-compose-hide` cleared text; hidden `Lekhok compose` window present.
- [x] Development live seam (temporary non-committed injected-key acceptance) verified caret overlay appearance on first visible stroke, per-key UniBijoy `ক` → `কি`, 380x44 placement inside target window, exstyle `0x80801B8` (topmost/noactivate/toolwindow/transparent) with foreground kept on target, bar preview mirror, host field untouched until commit, Backspace `কি` → `ক` and retype, Space hide + exact `কি ` commit on settled focus, target-switch watchdog hide/clear without stale commit, and English layout hide/stop hook then Bengali re-activate.
- [x] Rust tests: 2 placement/clamp/DPI tests for `compose_overlay` (total desktop Rust **271 passed / 5 ignored**); static `compose-overlay.test.mjs` covers window flags, click-through, lifecycle wiring, memory-only/no-network/no-storage, policy wording, and no focusable page controls (web **155 tests**).
- [x] Full local gate: desktop Rust **271 passed / 5 ignored**; web build + **155 tests**; core **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.3159** / p95 **0.6047** / mean **0.3409 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.005** / p99 **0.013 ms**; mismatch next 137); FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`).
- [ ] Limits: overlay is visual composition only until commit; target field text appears on Space/punctuation/Enter/Tab; click/arrow/caret move cancels pending composition; apps without usable caret geometry fall back to bar/keyboard preview; host font alignment approximate; real physical-hardware key check remains manual (`LLKHF_INJECTED` ignored); B.2 expires 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme overlay/keyboard visual switching remain open; no version bump/tag/release.

## 2027-01-01 — Physical Bengali hook auto-activates from floating bar; bar preview; Avro-only phonetic chip (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/keyboard-bengali-auto-hook`, final debug exe **30,251,008 bytes** at 2027-01-01 12:09:08 (CDP 9222); user settings restored backup SHA-256 `4D71BBF957AB57A7C62F2A86D7FCF5603D8341FB9C8D32BF7DF6ACD5F7DBFF8C`; no compatibility row becomes **Verified**.

- [x] Auto-hook script **8/8 checks PASS** on user state `bengali/unibijoy`, `phoneticTyping=true`, main hidden, bar visible, keyboard window not open: `keyboard_physical_active` true at startup without opening keyboard; `desktop_bengali_render` UniBijoy `gfmfv` → `আমার`, `cnfb` → `সোন`; `lekhok-keyboard-physical` preview `আমার` shown in `barContext` then focus context restored; English releases hook; UniBijoy from bar re-activates; tray hide releases; full restores bar and hook.
- [x] Layout/focus script **18/18 checks PASS** on final debug exe: bar keyboard click keeps host focus; keyboard opens Avro from settings; on-screen Avro `আমি `, UniBijoy `কি `, UniBijoy Old `কি `, English `ab ` exact; bar select live-syncs keyboard layout; keyboard layout button updates backend/bar/main; host focus preserved.
- [x] Rust unit/static coverage: screenshot UniBijoy physical keys `gfmfv`/`cnfb` → `আমার`/`সোন`; `phonetic_active_settings` only on Avro board; hook sync/preview/release lifecycle and bar preview events.
- [x] Full local gate: desktop Rust **269 passed / 5 ignored**; web build + **154 tests**; core **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.1549** / p95 **0.3463** / mean **0.1686 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.007** / p99 **0.011 ms**; mismatch next 137); FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- [ ] Limits: real physical-hardware key conversion still requires manual verification (automated SendInput is `LLKHF_INJECTED` and intentionally ignored); B.2 expires 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme keyboard/bar visual switching remain open; no version bump/tag/release.

## 2027-01-01 — Bengali layout sync + temporary physical-keyboard hook for external typing (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `fix/keyboard-bengali-sync`, final debug exe **30,251,008 bytes** at 2027-01-01 11:43:54 (PID 20400, CDP 9222); isolated WinForms host; settings restored to backup SHA-256 `BCAED0281A1E1D313E93FD7384CC2A1CB9EEB711DC526AF38A3FE2BCDF2B90A1`; no compatibility row becomes **Verified**.

- [x] Layout sync/focus live script **18/18 checks PASS**: bar keyboard click keeps host focus; keyboard opens in Avro from app settings; on-screen Avro/UniBijoy/UniBijoy Old/English commit exact (`আমি `, `কি `, `কি `, `ab `); bar select live-updates open keyboard layout; keyboard layout click updates backend (`bengali/unibijoy`), bar (`bengali:unibijoy`) and main Settings radio (`bengali`); host focus stays target.
- [x] Temporary physical hook smoke **9/9 checks PASS**: `keyboard_physical_active` true only while keyboard visible; opens in Avro from settings; injected test key passes raw and is not hooked; on-screen `ami ` still commits `আমি ` with hook active; hook removed on close; host stays focused; bar uses `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`.
- [x] Rust `keyboard_input` unit coverage **6 tests PASS**: Avro physical preview/commit, UniBijoy/Old shared-core render, Backspace buffer/pass-through, denied/shortcut pass-through, target-switch clear, Old one-shot AltGr supported/refused keys; static test guards hook lifecycle, injected filter, privacy gate and no logging/learning.
- [x] Policy exception B.2 recorded and docs updated (README, architecture, status, gaps, plan, checklist, POLICY).
- [x] Full local gate: desktop Rust **267 passed / 5 ignored**; web build + **154 tests**; core **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.1686** / p95 **0.3502** / mean **0.1936 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.014 ms**; mismatch next 137); FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`).
- [ ] Limits: real physical-hardware key conversion in external apps not yet manually verified (automated SendInput is `LLKHF_INJECTED` and intentionally ignored); verify with a physical keyboard in Notepad/Chrome/Notepad++ before claiming it works; hook exception B.2 expires 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme keyboard/bar visual switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 — Always-visible separate floating bar beside editor and Settings (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, branch `feat/always-floating-bar`, debug exe **30,147,072 bytes** at 2027-01-01 11:05:13 (PID 2184/20420, CDP 9222); app settings restored to backup SHA-256 `BCAED0281A1E1D313E93FD7384CC2A1CB9EEB711DC526AF38A3FE2BCDF2B90A1`; no compatibility row becomes **Verified**.

- [x] Separate always-on-top `lekhok-bar` window (`bar.html`/`bar.ts`/`bar.js`) with frameless 330x54 logical toolbar, primary bottom-center placement (measured 346x63 including shadow at 518,634 on 1366x720 work area), topmost exstyle `0x40118`; shown at startup even when `startMinimized=true` keeps main hidden.
- [x] Main window remains full editor/settings beside bar: settings sheet opened (`Appearance`), bar still visible, main rect unchanged 1136x711; closing main with WM_CLOSE hides main only while bar stays visible; `full` restores both.
- [x] Bar controls live: compact toolbar visible no overflow; mic/language/keyboard/power/status controls present; language change to `english` syncs main radio + backend then restores `bengali/phonetic`; theme save `emerald` -> bar dataset sync then restore `sunrise`; bar keyboard opens/closes Lekhok Keyboard; bar power hides both bar+main and `full` restores both. Live script **14/14 checks PASS**.
- [x] Tests/docs: added `floating-bar.test.mjs` (+4 static tests), Rust `floating_bar_is_separate_and_stays_visible_with_settings` (+1); updated keyboard-window test; store/settings copy and README/architecture/status/gaps/plan updated.
- [x] Full local gate: desktop Rust **261 passed / 5 ignored**; web build + **153 tests**; core **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.2583** / p95 **0.3767** / mean **0.2484 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.007 ms**; mismatch next 137); FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`).
- [ ] Limits: bar microphone start/stop not live-audio exercised (static/shared voice event path only); clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop keyboard matrix, legacy HKLM cleanup and all-six-theme bar visual switching remain open; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 — Lekhok Keyboard live outside Lekhok in real system apps (local + live)

Run on Windows 11 x64, Node 26.13.0, Rust 1.100.0, `main` commit `0a2d14e`, debug exe **30,112,256 bytes** at 2027-01-01 10:26:37 (PID 2288, CDP 9222); scratch files/profiles/instances only; app settings not written; keyboard hidden and layout restored to `unibijoy_old` at end; no compatibility row becomes **Verified**.

- [x] **Notepad** scratch tab: all four layouts typed into the live external window, foreground stayed Notepad through every switch/commit (7 checks PASS); Ctrl+S UTF-8 read-back matched exactly 88 bytes (`hello 123\nআমি ভালো আছি \nকি কো আ \nকি ো উ ঋ `); scratch tab closed leaving pre-existing `*lekhok-live-test4.txt` unchanged.
- [x] **Chrome** isolated profile: English textarea `hello 123`; Avro textarea `আমি ভালো আছি `; UniBijoy textarea `কি কো `; UniBijoy Old contenteditable `কি ো উ ` (NBSP normalized); password input refused with `Lekhok Keyboard is off in password, payment, secret or blocked fields.` and stayed empty; foreground stayed Chrome throughout (16 checks PASS); isolated processes stopped.
- [x] **Notepad++ 8.6.2** separate `-multiInst -nosession` scratch instance: all four layouts typed and saved; UTF-8 read-back matched same exact 88-byte body; foreground stayed scratch window (7 checks PASS); scratch instance closed; pre-existing `*new 7` instance stayed alive/unchanged.
- [ ] Limits: broader Word/Gmail/32-bit/elevated/secure-desktop keyboard matrix, clean-profile admin-free installer proof and keyboard all-six-theme visual switching remain open; legacy HKLM residue optional manual admin cleanup; no compatibility row **Verified**; no version bump/tag/release.

## 2027-01-01 — Per-layout Lekhok Keyboard verification + Avro word-buffer fix (local + live)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `fix/keyboard-avro-word-buffer`, final debug exe **30,112,256 bytes** at 2027-01-01 10:26:37 (PID 2288, CDP 9222), isolated `keyboard-layout-host.exe` WinForms host per layout; each layout selected/tested separately; app settings untouched; keyboard layout restored to `unibijoy_old`; no compatibility row becomes **Verified**.

- [x] Found and fixed Avro word-buffer gap: on-screen Avro now buffers `[A-Za-z0-9+']` matching editor `convertWordEndingAt`, so `+` hasant (`k+sh` -> `ক্শ`), `kk` -> `ক্ক`, and digits (`2026` -> `২০২৬`) translate through shared `desktop_transliterate`; other punctuation still commits word + delimiter; one-shot Shift/AltGr reset synchronously before async preview/send to prevent rapid-click modifier races; static buffer regex assertion added in `keyboard-window.test.mjs`; `keyboard.js` regenerated.
- [x] **English layout (15 checks PASS):** 52 visible keys (AltGr hidden), fit 768x356 no clipping; all 47 unshifted and 47 shifted printable keys produced exact host output; Shift labels/one-shot; Backspace/Space/Enter/Tab exact; preview empty; status success.
- [x] **Avro layout (17 checks PASS):** 52 visible keys (AltGr hidden), fit/no clipping; all 26 letters preview/clear via Backspace without typing to host; Shift uppercase; `ami` -> `আমি`, `bhalo` -> `ভালো`, `achhi` -> `আছি`, `tumi`; Backspace recomposition; `k+sh` -> `ক্শ`; `kk` -> `ক্ক`; punctuation `আমি,`; digits `2026` -> `২০২৬`; Enter/Tab; empty Backspace forward; status success.
- [x] **UniBijoy layout (13 checks PASS):** 52 visible keys (AltGr hidden), fit/no clipping; 47 normal + 47 shift labels match `desktop_bengali_layout`; `d j` -> `কি`, `c j f` -> `কো`, `g f` -> `আ`, `j g k` -> `ক্ত`; Backspace recomposition never types to host; full 47 normal and 47 shift previews/commits match `desktop_bengali_render`; status success.
- [x] **UniBijoy Old layout (22 checks PASS):** 53 visible keys (AltGr shown), fit/no clipping; all four layer labels match layout table; AltGr keys `a,s,d,f,x,c`, AltGr+Shift keys `s,d,f,x,c`; `j d` -> `কি`, `x` -> `ো`, AltGr `s` -> `উ`, AltGr `a` -> `ঋ`, Shift `j` matches core; unsupported AltGr `q` refuses with status error and unchanged preview; Backspace recomposition; full 47 normal + 47 shift + 6 AltGr + 5 AltGr+Shift previews/commits match shared core; status success.
- [x] Local gate for fix: `npm run build` PASS + **149 tests** PASS; desktop Rust **260 passed / 5 ignored**; desktop `cargo fmt --check` PASS; final debug exe 30,112,256 bytes at 10:26:37 PID 2288 running with CDP 9222.
- [ ] Limits: no clean-profile installer proof; no compatibility row **Verified**; no Word/Gmail/32-bit/elevated/secure-desktop keyboard matrix; legacy HKLM residue optional manual admin cleanup; keyboard all-six-theme visual switching not separately re-run; no version bump/tag/release.

## 2027-01-01 — App-owned admin-free Lekhok Keyboard + TSF removal (local + live)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `feat/app-owned-keyboard`; final debug exe **30,112,256 bytes** at 2027-01-01 10:08:49; original app settings restored with SHA-256 `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`; no compatibility row becomes **Verified**.

- [x] TSF removed from packaging/build: `tauri.conf.json` has `beforeBuildCommand: npm run build`, no `tsf-payload/*` resources and no NSIS `installerHooks`; `desktop/src-tauri/windows/ime-hooks.nsh` and `desktop/src-tauri/tsf-payload/README.txt` deleted; `.gitignore` TSF payload entries removed; `scripts/verify-tsf-bundle.ps1` now fails on any TSF payload/hook/`regsvr32`; CI/release step names updated; `scripts/stage-windows-ime.ps1` manual legacy-only staging into `windows-ime/target/legacy-payload`; `scripts/gate1-sandbox.ps1` admin-free install checks; release build `npx tauri build` produced unsigned preview `Lekhok_0.1.39-preview_x64-setup.exe` **11,937,165 bytes** SHA-256 `445D58B84C57F751C3C3D0F39904E7B4E25E903830DE8E50C20BC46D7AACCEBB`; `scripts/verify-tsf-bundle.ps1` **PASS** (`no TSF payload/hooks; runtime present`); generated `installer.nsi` has no TSF payload/IME/hook/`regsvr32`/hook-macro definitions.
- [x] Optional non-elevated cleanup script `windows-ime/scripts/remove-user-profiles.ps1`: PowerShell parse PASS; static test forbids `RunAs`/`regsvr32`/`Start-Process`; `-DryRun` ran as non-admin (`isAdmin=False`), reported 3 legacy input tips + 3 HKCU enable flags and `Done: would remove ...`, made no changes; noted legacy HKLM residue as inert optional manual admin cleanup.
- [x] Native keyboard UI (`desktop/web/keyboard.html`, `desktop/src/keyboard.ts`, generated `desktop/web/keyboard.js`): English / Avro / UniBijoy / UniBijoy Old selectors, local preview, Shift/AltGr/Space/Enter/Tab/Backspace, close clears preview, `aria-pressed`/`aria-live`/focus-visible, six theme tokens, hidden `lekhok-keyboard-show`/`hide` events refresh settings/clear on hide, no logging/learning/network calls in source.
- [x] Backend (`desktop/src-tauri/src/main.rs`, `assist.rs`, `capabilities/default.json`): lazy async window, `WS_EX_NOACTIVATE`/`WS_EX_TOOLWINDOW` + raw `SW_SHOWNOACTIVATE`/`SW_HIDE`, `SendInput` Unicode/Backspace/Enter/Tab, no `SetWindowsHookEx`/`WH_KEYBOARD_LL`/TSF/registration/UAC/language-list calls; `keyboard_target_allowed` applies policy-blocked app, per-app disabled, `focused_field_refused`, and `focused_read_only_surface`; main toolbar **Keyboard**, floating bar keyboard button and tray item wired. `keyboard-window.test.mjs` **4 passed**; whole web suite **149 passed**.
- [x] Live Notepad: opened keyboard from main toolbar while Notepad foreground; typed English `hello ` + Avro `ami ` -> scratch file read-back `hello আমি ` (UTF-8 bytes verified); saved and closed scratch tab restoring pre-existing tab; foreground stayed Notepad.
- [x] Live Chrome isolated profile: note textarea received `hello আমি ` via keyboard; password input refused with `Lekhok Keyboard is off in password, payment, secret or blocked fields.` and value stayed empty; foreground stayed Chrome.
- [x] Live WinForms host: English `hi ` + Backspace `hi`; Avro preview `আমি` committed `hiআমি `; UniBijoy preview `কি` committed `hiআমি কি `; UniBijoy Old `x` preview `ো`, AltGr labels switched (`a/s/d/f/x/c` -> `ঋ/উ/ই/আ/ও/এ`), AltGr `s` preview `উ`, committed `hiআমি কি ো উ `; AltGr key hidden on non-Old layouts; all four layouts fit 768x356 with 0 clipped keys.
- [x] Live non-activation/focus: real mouse click on key `z` typed into WinForms host while foreground remained the host; opening/closing/opening hid/showed keyboard, cleared preview, preserved layout; clicking a key while main Lekhok window was foreground returned `Click a text app first; Lekhok Keyboard types into the focused app.` and did not steal focus.
- [x] Live privacy gates: WinForms read-only field refused (`This field is read-only...`) unchanged; WinForms password field refused (`off in password, payment, secret or blocked fields.`) unchanged; policy-blocked `keyboard-password-host.exe` refused (`off in this app for privacy.`); temporarily disabled `keyboard-normal-host` refused (`disabled for this app in Settings.`), re-enabled with settings SHA-256 matching backup; Chrome password field refused.
- [x] Full local gate: desktop Rust **260 passed / 5 ignored**; core `--all-targets` **230 passed / 2 ignored**; mobile **173 passed**; predict_bench **640 calls / 210 non-empty / 0 blocked** (p50 **0.3508** / p95 **0.8179** / mean **0.4392 ms** under parallel gate load); bench **10 + 1** tests + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.013 ms**; mismatch next 137); FFI **12 passed / 1 ignored + 2 conformance**; legacy Windows IME **23 passed** + release DLL; caret-icon **25 passed (+2 ignored)**; fmt PASS six manifests; `verify-version 0.1.39-preview` PASS; contrast audit PASS (174 pairs, 0 below threshold, 12 manual); Android core sync PASS, privacy PASS, JVM **33 / 0 failures**, `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`); release installer unsigned preview 11,937,165 bytes SHA-256 `445D58B84C57F751C3C3D0F39904E7B4E25E903830DE8E50C20BC46D7AACCEBB`, verifier PASS; release exe 19,083,776 bytes; final live toolbar button open + close + floating-bar reopen and editor UniBijoy `কি` / Avro `আমি ` passed; debug app restarted (PID 21412, CDP 9222).
- [ ] Limits: no clean-profile installer proof; no compatibility row **Verified**; live keyboard matrix not run in Word/Gmail/32-bit/elevated/secure-desktop; legacy HKLM residue remains optional manual admin cleanup; all-six-theme visual switching for the keyboard window not separately re-run; no version bump/tag/release.

## 2027-01-01 — Light palette redesign for Light, Colorful, Midnight, Emerald and Sunrise (local + live)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `feat/light-theme-palettes`, debug exe 30,049,792 bytes at 2027-01-01 00:10:38; CDP computed-style checks across all six themes and popup pages; original theme `midnight` restored; no settings/profile writes; no compatibility row becomes **Verified**.

- [x] Dark remains the only black-based theme (`:root`, `color-scheme: dark`, `#0f1115` background, light text, black swatch).
- [x] Five light palettes redesigned (`color-scheme: light`): Light `#f5f7fb`/blue, Colorful `#fbf6ff`/violet-pink-mint, Midnight `#e8f0ff`/royal-sky (blue moonlight, blue-tinted cards/surfaces distinct from Light), Emerald `#f2faf6`/forest-teal, Sunrise `#fff8f0`/amber-rose; all six theme blocks define the same color tokens and pass contrast audit (174 pairs, 0 below threshold, 12 manual review).
- [x] Appearance descriptions and swatches updated to light previews/accents; popup theme blocks in `caret-menu.html` and `meaning-popup.html` synced to new light palettes (`color-scheme: light`, matching tokens).
- [x] `DARK_GHOST_THEMES` limited to `dark`; startup theme cache recognizes all six themes; `theme-coverage.test.mjs` extended (+4 tests) for light-only non-dark palettes, luminance/ink checks, swatches/copy, ghost/cache rules and popup token sync; web suite **145 passed**.
- [x] Live CDP check main window (dark/light/colorful/midnight/emerald/sunrise), 0 failures: only dark reports `color-scheme: dark` and `rgb(15,17,21)` background; other five report `color-scheme: light`, distinct light backgrounds (`rgb(245,247,251)`, `rgb(251,246,255)`, `rgb(232,240,255)`, `rgb(242,250,246)`, `rgb(255,248,240)`), dark ink, matching swatches and field/button tokens. Popup pages (`meaning-popup.html`, `caret-menu.html`) across all six themes: 0 failures, light panel/text on the five light themes.
- [x] Full local gate: desktop Rust **260 passed / 5 ignored**; core `--all-targets` **230 passed / 2 ignored**; mobile **173 passed**; predict_bench serial 640/210/0 (p50 0.1510 / p95 0.3974 / mean 0.1769 ms); bench **10 + 1** tests + `--check` PASS (175 samples p50 0.004 / p95 0.009 / p99 0.026 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed (+2 ignored)**; fmt PASS six; verify-version `0.1.39-preview` PASS; Android privacy/sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, 35 up-to-date).
- [ ] Limits: CSS/HTML/TS-only slice; theme keys/names unchanged (`midnight` stays a key/name with a blue-moonlight palette distinct from Light); no compatibility row **Verified**; no version bump/tag/release.

## 2026-12-31 — Theme-consistent buttons, search fields, textareas, selects and shortcut workspace (local + live)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `fix/theme-consistency-controls`, debug exe 30,053,888 bytes at 2026-12-31 23:52:02; CDP computed-style checks across all six themes; original `sunrise` theme restored; no settings/profile writes; no compatibility row becomes **Verified**.

- [x] Learned Data **Clean & correct learned data** and **Apply clean & correct** buttons now use `class="ghost primary"`; CSS shares border/radius/padding/font/cursor/focus geometry between `button.ghost` and `button.primary`; both match theme `--primary` in all six themes (9 px radius, 7px 12px padding live).
- [x] Shared field CSS covers `input[type="search"]` and `textarea` with `--field-bg`/`--text`/`--line`/`--placeholder`/`--focus-border`; native WebKit search cancel hidden; themed `.search-field` + `.search-clear` buttons added and wired for Learned Data (`learnedDataSearchClear`) and shortcuts (`shortcutSearchClear`); Settings search keeps its themed clear button.
- [x] `.bar-select` hardcoded light colors scoped to `body[data-window="bar"] .bar-select` using `--bar-input-bg`/`--bar-input-text`; settings selects using `.bar-select` follow normal field tokens; shortcut workspace undefined variables replaced (`--border`→`--line`, `--ink`→`--text`, `--warn`→`--amber`, `--surface-strong`→`--surface`).
- [x] Added `desktop/test/theme-coverage.test.mjs` (6 tests): CSS var definition/fallback check, six-theme color-token parity, shared search/textarea selectors, ghost/primary button base + repair button classes, bar-select scoping, shortcut workspace defined tokens and clear-button wiring; web suite **141 passed**; contrast audit PASS (174 pairs, 0 below threshold, 12 manual review).
- [x] Live CDP check (dark, light, colorful, midnight, emerald, sunrise): 0 failures; repair button bg = `--primary` in every theme; Learned Data search, suggest textarea and shortcut status filter = `--field-bg`/`--text`; shortcut search = field tokens; settings search = `--card`; non-active shortcut category = `--surface`/`--line`/`--text`, active = `--accent`; shortcut table/editor borders = `--line`; `#barLanguage` in `body[data-window="bar"]` = `--bar-input-bg`, outside bar = normal field tokens; theme restored to `sunrise`.
- [x] Full local gate: desktop Rust **260 passed / 5 ignored**; core `--all-targets` **230 passed / 2 ignored**; mobile `--no-default-features` **173 passed**; predict_bench 640/210/0 (p50 0.2684 / p95 0.3608 / mean 0.2480 ms); bench **10 + 1** tests + `--check` PASS (175 samples p50 0.005 / p95 0.009 / p99 0.021 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed (+2 ignored)**; fmt PASS six; verify-version `0.1.39-preview` PASS; Android privacy/sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, 35 up-to-date).
- [ ] Limits: CSS/HTML/TS-only slice; popup windows retain their own theme token blocks and were not live-switched beyond the main window; no compatibility row **Verified**; no version bump/tag/release.

## 2026-12-31 — Learned Data Clean & correct button + self-learning hardening (local + live)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `feat/learned-data-clean-correct`, debug exe 30,049,792 bytes at 2026-12-31 23:28:11; CDP DOM + UIA checks; original user settings/AI config/profile backed up and final cleaned profile left after restore/re-apply; no compatibility row becomes **Verified**.

- [x] Settings → Learned Data has `Clean & correct learned data`, preview panel with counts/rows, Apply, Cancel and Restore last backup; preview makes no writes/network/model calls; Apply saves only the stored previewed plan after profile backup, refreshes Tier 0, clears queued learning jobs and keeps newest 3 repair/clean backups.
- [x] Core `repair.rs` / `Engine::preview_learned_repair_with` / `apply_learned_repair` clean garbage words/phrases/corrections/forgotten/stale recency and apply local grammar/spelling fixes using installed dictionary validity and frequency suffix oracle; profile schema 4 adds `removed_phrases`/`removed_corrections` tombstones merged in backup + Drive sync.
- [x] Hardening: AI spelling sends only unresolved tokens; accepted editor AI continuation calls `rememberAiInserted(suffix)`; forgotten words blocked in `record_correction`/`learn_corrected` (test updated); pause blocks `observe`/`learn_corrected`/worker jobs; shared `PrivacyPolicy::is_learnable_text` gates core/FFI observe; stale plaintext copy replaced; Incognito/external/pause labels updated; `record_correction` enforces pause/forgotten/removed-correction guards in the engine.
- [x] Tests: desktop Rust **260 passed / 5 ignored**; npm ci + build + **135 tests** (+4 `learned-repair.test.mjs`, updated `learning-spelling.test.mjs`); core `--all-targets` **230 passed / 2 ignored**; mobile `--no-default-features` **173 passed**; predict_bench serial 640/210/0 (p50 0.1555 / p95 0.3783 / mean 0.1822 ms).
- [x] Full gate: bench **10 + 1** tests + `--check` PASS (175 samples p50 0.004 / p95 0.009 / p99 0.018 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed (+2 ignored)**; fmt PASS six; verify-version `0.1.39-preview` PASS; Android privacy/sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, 35 up-to-date); Android 3-ABI core artifacts rebuilt/resynced.
- [x] Live original profile: Learned Data 35 words · 30 phrases · 33 corrections; clean preview `60 changes · 32 stale recency`; Cancel closed panel with no writes; Apply `Removed 32 words, 6 phrases, 0 corrections; fixed 3 phrases, 6 corrections` → **3 words · 13 phrases · 32 corrections**; remaining words `byok`, `intellij`, `policy`; grammar/spelling fixes observed (`apply should work properly on every editable`, `draft sentence needs friendly rephrasing`, `their going`, `hich → which`, `pply → apply`, `urces → sources`, `inish → finish`, `eaning → meaning`, `llowing → allowing`, `ifle → rifle`); Restore returned 35/30/33; re-apply returned 3/13/32 (cleaned profile left in place).
- [ ] Limits: optional AI grammar pass not implemented (local-only button); cross-device Clear-all reset propagation unresolved; Android profile still plaintext app-private JSON with no Learned Data repair/management UI; rename-word dependent n-gram warning, Learned Data export, forgotten-list review/un-forget and session-scoped backup restore UI remain; no compatibility row **Verified**; no version bump/tag/release.

## 2026-12-31 — Setup Helper moved to top of Settings sidebar under Getting started (local + live)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `feat/settings-setup-helper-top`, debug exe 29,756,928 bytes at 2026-12-31 22:32:27; UIA checks; original user settings/AI config backed up and restored; no compatibility row becomes **Verified**.

- [x] Settings sidebar markup moves `#settingsOpenSetupHelper` out of General to the top of `#settingsNav`, under new `#settingsGettingStartedGroup` heading `Getting started` placed before the `General` group; button id/label/icon/open behavior unchanged.
- [x] `settingsGettingStartedGroup` is hidden with the setup helper button in `refreshSetupNav` and restored in `exitSetupUi`; settings search still hides the whole nav. Static test asserts sidebar order (Getting started → Setup helper → General → Appearance), that Setup helper is no longer inside General, and both hide/restore paths.
- [x] `npm run build --prefix desktop` regenerated `desktop/web/main.js`; desktop web tests **131 passed / 0 failed** (+1 `setup-helper.test.mjs` test).
- [x] Live normal Settings (title `Appearance`): `Getting started`, `Setup helper`, `General`, `Appearance` present with top order `Getting started < Setup helper < General < Appearance`; clicking `Setup helper` opened `Set up Lekhok`.
- [x] Live Advanced → Basic settings → AI setup → All settings: `Setup helper` and `Getting started` missing/offscreen while `General` visible; after Skip, reopening Settings showed both restored.
- [x] Full local gate: desktop Rust **257 passed / 5 ignored**; core `--all-targets` **222 passed / 2 ignored**; mobile `--no-default-features` **165 passed**; `predict_bench` 640/210/0 (p50 0.1471 / p95 0.3162 / mean 0.1426 ms); bench **10 + 1** tests + `--check` PASS (175 samples p50 0.004 / p95 0.008 / p99 0.016 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed (+2 ignored)**; fmt PASS six manifests; verify-version `0.1.39-preview` PASS; Android privacy/sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, 35 up-to-date).
- [ ] Limits: no compatibility row **Verified**; no version bump/tag/release; prior Setup Helper limits (dictionary busy lock static-test only; app permission toggles and dictionary pack install/remove not live-exercised) remain.

## 2026-12-31 — Setup Helper Basic expanded: keyboard, dictionary, ghost, Google Translate, proxy and app permissions (local + live)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `feat/setup-helper-basic-all`, debug exe 29,756,928 bytes at 2026-12-31 22:18:14; UIA invoke/selection/toggle checks; original user settings/AI config backed up and restored; no compatibility row becomes **Verified**.

- [x] Basic (and Advanced → Basic) now includes all nine non-AI panels in Settings order: Appearance, Ghost appearance, Writing language/Bengali keyboard, Offline Dictionary, Keyboard shortcuts, Startup & window, Google Translate dictionary, Network & Proxy, Apps accession permission. `BASIC_SETUP_PANEL_KEYS` drives visibility; AI-only/other panels remain excluded from Basic (`lekhok-ai`, `local-ai`, `cloud-ai`, `learned-data`, sync/backup/update/diagnostics/issues/about/help).
- [x] Sticky Basic section jump bar `#setupBasicJumps` with nine buttons (Appearance/Ghost/Language/Dictionary/Shortcuts/Startup/Translate/Network/Apps), reduced-motion scroll, scroll-margin; Choose/Basic copy updated; note says app permission, shortcut save/reset and dictionary pack changes apply immediately while other settings save on Finish.
- [x] `openSetupHelper` loads the added panel data: shortcut catalog/live state, dictionary status/catalog/shared status/suggestions, detected apps; no auto network/model/download/keyring write.
- [x] Intermediate save safety: `collectDesktopSettings(commitSetup=false)` / `saveDesktopSettings(announce, commitSetup=false)` preserve stored helper flags and restore staged Show on start up checkbox; only `finishSetupHelper` calls `saveDesktopSettings(false, true)`.
- [x] Dictionary busy guard: `dictionaryDownloading`/`dictionaryInstalling` in `setupNavBusy`; refresh on start/end/error; setup-mode dictionary install updates staged meanings/typos checkboxes and settings flags without full `loadDesktopSettings()` reset; shared dictionary sync skips settings reload in setup mode.
- [x] Tests: desktop Rust **257 passed / 5 ignored**; `npm ci` + build + **130 tests** (+2 static tests, expanded Basic controller/panel assertions).
- [x] Live fresh-like profile (`completed=false`, `show=false`, `startMinimized=true`): helper Choose → Basic → title `Basic settings`; all nine jump buttons present; Dictionary jump invoked; controls present for theme, ghost opacity/color, language phonetic/Bengali input, dictionary install/meanings/typos/meaningAiSource, shortcut table/reset, startup toggles, Google Translate, proxy on/host/port/Test, and apps master `suggestAllApps` checkbox.
- [x] Live Shortcut Reset all inside Basic: helper stayed open on Basic and file remained `setupHelperCompleted=false`, `showSetupOnStartup=false` (intermediate save did not mark helper complete).
- [x] Live deferred Skip: Google Translate toggle On then Skip closed helper with `setupHelperCompleted=true`, `showSetupOnStartup=false`, `googleTranslateWebEnabled=false` (reverted).
- [x] Live Finish: reopen via Settings → Setup helper → Basic, Google Translate On, Save & finish closed helper with `setupHelperCompleted=true`, `showSetupOnStartup=false`, `googleTranslateWebEnabled=true`.
- [x] Full local gate: core `--all-targets` **222 passed / 2 ignored**; mobile `--no-default-features` **165 passed**; `predict_bench` 640/210/0 (p50 0.1506 / p95 0.3003 / mean 0.1551 ms); bench **10 + 1 tests** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.009 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks PASS; ablation PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed** (+1 integration/1 doctest ignored); fmt PASS six manifests; verify-version `0.1.39-preview` PASS; Android privacy PASS; Android core sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- [ ] Limits: dictionary download/import busy lock is static-test verified only; app permission toggles and dictionary pack install/remove were not live-exercised in this slice; existing Local/Cloud upstream limits remain; no compatibility row **Verified**; no version bump/tag/release.

## 2026-12-31 — First-run Setup Helper wizard: Basic/Advanced, Back/Next and Local/Cloud AI (local + live)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `feat/setup-helper-wizard`, debug exe 29,756,928 bytes at 2026-12-31 21:44:49; controlled UIA invoke/selection/toggle checks on the real app UI; original user settings/AI config backed up and restored after tests; no compatibility row becomes **Verified**.

- [x] `DesktopSettings` schema 4 adds machine-local `setupHelperCompleted` / `showSetupOnStartup` (false on fresh defaults); legacy settings files without `setupHelperCompleted` migrate to completed=true; `setup_helper_due()` is `!completed || showOnStartup`; startup shows the main window when setup is due even with `startMinimized`/`--minimized`; `desktop_set_setup_helper_state` persists Skip/close flags only; Finish uses the normal save path; helper flags excluded from backup/Drive snapshots (Rust test asserts).
- [x] Setup Helper wizard inside the existing Settings sheet: progress text, Show on start up checkbox, Skip setup/Back/Next/Save & finish, Choose step (Basic/Advanced, Next disabled until mode chosen, Finish never on Choose), Basic step reusing real Appearance/Writing language/Startup panels, Advanced flow Choose → Basic → AI setup (Keep off / Local AI / Cloud AI) → existing Local AI Model or Cloud AI Model and BYOK panel → All settings (full existing sidebar/panels), Settings → Setup helper reopen, busy guard during catalog/local model install, Finish saves AI config from All settings, Skip/X/Esc discards other edits while persisting helper flags, existing sidebar hidden until All settings, accessible labels/focus/reduced-motion CSS.
- [x] No auto network/model/download/keyring write on helper open; `openSetupHelper` loads only settings/config/catalog/status; static test forbids `ai_run`/`ai_list_models`/`model_catalog_install`/`local_model_install`/`saveAiConfig`/`testAi`/install helpers in open block; Cloud Next saves configuration only (no model request).
- [x] Tests: desktop Rust **257 passed / 5 ignored** (+1 `setup_helper_state_tracks_fresh_legacy_and_startup_show`; backup snapshot excludes helper fields); `npm ci` + build + **128 tests** (+5 `setup-helper.test.mjs` markup/controller/backend static tests).
- [x] Live migration: existing profile became `settingsVersion=4`, `setupHelperCompleted=true`, `showSetupOnStartup=false`; `--updated` launch showed editor with no helper (`setupSkip` absent).
- [x] Live first-run with `startMinimized=true`, `setupHelperCompleted=false`: main window shown despite start-minimized; helper opened on **Set up Lekhok** Choose with Basic/Advanced radios, Skip visible, Back disabled, Next disabled (no mode picked), Finish absent.
- [x] Live Basic flow via UIA patterns: reopen from Settings → Setup helper; title `Set up Lekhok` → Basic → Next → title `Basic settings` with real theme/writing-language/startup controls; selected Dark, toggled Show on start up On, clicked Save & finish: sheet closed; file `settingsVersion=4`, `setupHelperCompleted=true`, `showSetupOnStartup=true`, `theme=dark`, other settings preserved (`startMinimized=true`, `assistEnabled=true`, `startWithWindows=true`).
- [x] Live Show on start up startup: relaunch auto-opened helper (`title=Set up Lekhok`) with checkbox On; toggled Off + Skip → `completed=true`, `showOnStartup=false`, `theme=dark`/`startMinimized=true` preserved; relaunch with startMinimized true stayed hidden in tray; `--updated` launch showed editor with `setupSkip` absent.
- [x] Live Advanced navigation: from Basic step Back → Choose; Advanced → Next → `Basic settings` (Next visible, Finish absent) → Next → `AI setup`; Local AI → Next → `Local AI Model` (Import pack/Refresh/GPU controls present) → Back → `AI setup`; Cloud AI → Next → `Cloud AI Model and BYOK` (provider preset/API key/Save config/Test controls present) → Next → All settings (title `Appearance`, full Settings sidebar present) → Back → `Cloud AI Model and BYOK` → Skip closed and preserved `theme=sunrise`, `startMinimized=true`, `completed=true`, `showOnStartup=false`.
- [x] Full local gate: core `--all-targets` **222 passed / 2 ignored**; mobile `--no-default-features` **165 passed**; `predict_bench` 640/210/0 (p50 0.1468 / p95 0.2843 / mean 0.1465 ms); bench **10 + 1 tests** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.007 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks PASS; ablation PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed** (+1 integration/1 doctest ignored); fmt PASS six manifests; verify-version `0.1.39-preview` PASS; Android privacy PASS; Android core sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- [ ] Limits: real Local model download/import and real Cloud BYOK key entry/save were not run inside the wizard live (to avoid a large model download and overwriting the user's stored credential); those steps reuse existing Local AI Model / Cloud AI Model and BYOK controls and commands, whose upstream evidence remains. No compatibility row **Verified**; no version bump/tag/release.

## 2026-12-31 — Caret Reply and New actions with prompt field (local + live)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `feat/caret-reply-new-actions`, final debug exe 29,745,664 bytes at 2026-12-31 20:49:13, OpenCode Go `deepseek-v4.1-flash-fast`; scratch docs/drafts only, drafts restored or discarded, nothing sent; no compatibility row becomes **Verified**.

- [x] Reply action: fixed reply instruction over selection/whole message or clipboard fallback on an explicitly ticked empty field; no surrounding context/window reference; `PendingMenuAction::Reply` is always Copy-only (`menu_action_can_apply*` false, `caret_apply_inner` refuses with `Reply drafts are copy-only. Use Copy instead.`); result shows `Reply ready — Copy it, then paste it into your compose field.`
- [x] New action: prompt textarea (maxlength 2000; backend trims/bounds to 2,000 code points), prompt alone sent on explicit Run with no field/context/reference; empty prompt refused; target is `Selection` when selected, `Insert` when writable field blank, `WholeField` when non-empty; read-only selections and unknown whole-field writers stay Copy-only; prompt state hidden unless New; clipboard row hidden for New; Enter runs/Escape closes prompt; prompt row + result sizing in prompt-active mode.
- [x] Prompt editing focus toggle: `caret_menu_prompt_editing(true)` removes `WS_EX_NOACTIVATE`, activates the panel, stores previous foreground HWND and focuses the prompt; `(false)` restores target focus and re-asserts `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` + `SetWindowPos(HWND_TOPMOST, SWP_FRAMECHANGED|SWP_NOACTIVATE|SWP_NOMOVE|SWP_NOSIZE)`; menu keys pass through while editing; hidden/close paths reset prompt state and styles.
- [x] Privacy: both actions run app/field policy + `PrivacyPolicy::check` + `prose_has_sensitive_data` before any request (`Sensitive content is never sent.`); prompt/source/result text is never logged or persisted; only metadata traces.
- [x] Empty-placeholder handling: `menu_text_is_blank` treats whitespace/zero-width placeholders/U+FFFC as blank for menu scope, empty-field and Insert detection; `read_whole_text_for_surface` resolves the process-owned focused WebView2 child before generic descendant walks; `focused_webview_child` uses a short focus-validated cache and is tried before generic descendant walks for foreground hosts.
- [x] Hook modifier tracking: Shift/Ctrl/Alt tracked from hook events (`MENU_MODIFIERS`) with `GetAsyncKeyState` fallback; spaced and normal Ctrl+C copy verified; digit 0 maps to `digit:10`/New.
- [x] Tests: desktop Rust **256 passed / 5 ignored** (+1 `reply_and_new_actions_are_explicit_and_copy_safe` covering instructions, prompt trim/bound/blank, Reply never applies, New apply capability per scope/Unknown/read-only, placeholder pending match, modifier bits and source invariants); `npm ci` + build + **123 tests** (+1 static caret-menu test).
- [x] Live Notepad++ 8.6.2 (keyboard, final build): Ctrl+Shift+Space → F4 → digit 0 selects New; Enter on empty prompt activates panel for prompt (fg = menu pid), prompt typed, Enter runs to 56-char preview; spaced Ctrl+C matches preview; Enter applies whole field exactly 56 chars, panel closes (`caret apply ok`); digit 9 Reply gives copy-only 171-char draft, Ctrl+C exact, field unchanged 58 chars; sensitive prompt refused `Sensitive content is never sent.`; Reply with card-number source refused `This field is not available.`.
- [x] Live Gmail (logged-in Chrome, Compose only, scratch draft discarded, nothing sent): empty body `scope=empty chars=2` (U+FFFC); New prompt → preview 380 chars, Apply closed, Gmail body read-back 384 chars = same text with 4 LF→CRLF paragraph breaks; Reply on 54-char selection copy-only 53-char draft, Copy exact, body unchanged; Gmail window closed.
- [x] Live WhatsApp Desktop 2.2649.103.0 (user-paired self chat, draft restored, nothing sent): Reply on 18-char composer copy-only 54-char draft exact, draft unchanged; clipboard Reply on empty composer copy-only 36-char draft exact, composer stays empty; New on empty composer prompt typed via temporary activation (fg = menu pid), preview 125 chars, Apply closed (`caret apply ok`), composer exact 125 chars; draft restored `hello how  are you`.
- [x] Live Chrome read-only local page selection: `scope=selection chars=84 ... read-only`; status read-only Copy-only; Reply preview 77 chars, status copy-only hint, Apply disabled, Copy exact; heading + paragraph text unchanged; test window closed.
- [x] Full local gate: core `--all-targets` **222 passed / 2 ignored**; mobile `--no-default-features` **165 passed**; `predict_bench` 640/210/0 (p50 0.1565 / p95 0.3674 / mean 0.1764 ms); bench 10+1 + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.008 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks PASS; ablation +0.0 PASS; FFI 12/1 ignored + 2 conformance; Windows IME 23 + release DLL; caret-icon 25 (+1 integration/1 doctest ignored); fmt PASS six manifests; `npm ci`/build/123 tests; verify-version `0.1.39-preview` PASS; Android privacy PASS; Android core sync PASS; Android `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- [ ] Limits: prompt input temporarily activates the panel while editing (by design; restored on Run/close); Word 2007 legacy/matrix, IntelliJ (user opt-out), modern Word/other apps and Android device tests remain unchanged/unverified; no compatibility row **Verified**; no version bump/tag/release.

## 2026-12-31 — WhatsApp mouse-click Apply fix: non-activating caret menu (local + live)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, branch `fix/whatsapp-menu-noactivate`, final debug exe 29,719,040 bytes at 19:17:26, OpenCode Go `deepseek-v4.1-flash-fast`; scratch draft/doc only, restored, nothing sent; no workflow row becomes **Verified**.

- [x] Caret-menu ex-style reasserted (`WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, clear `WS_EX_APPWINDOW`) before and after each `SW_SHOWNOACTIVATE` + `SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE...)` show; `hide_caret_menu_window` uses `ShowWindow(SW_HIDE)` + `window.hide()`; `restore_hidden_caret_menu` uses the same show helper; `caret_apply_inner` reads the fresh field while the non-activating panel is visible and hides only as fallback.
- [x] Live WhatsApp Desktop 2.2649.103.0 mouse-click flow: exstyle `0x08000198` (`noactivate=True topmost=True toolwindow=True`), foreground stayed WhatsApp pid 14540 through show/Run/Copy/Apply; `scope=field chars=18`; preview `Hello, how are you?` (19); mouse Apply closed menu at 100 ms; composer exact 19 chars; `clipboard paste chars=19`, `caret apply ok`; original draft restored.
- [x] Live WhatsApp keyboard regression: chord → Enter Run → Enter Apply passed (review 7400 ms, menu closed 100 ms, composer exactly 19 chars, `caret apply ok`, draft restored).
- [x] Live Notepad++ 8.6.2 mouse-click smoke: `scope=field chars=70`; foreground stayed Notepad++; Run/Copy/Apply worked; menu closed; field exact 70→73; `caret apply ok`.
- [x] Gate: desktop Rust **255 passed / 5 ignored** (new `caret_menu_stays_nonactivating`); core `--all-targets` **222 / 2 ignored**; mobile **165**; FFI **12 / 1 ignored + 2 conformance**; windows-ime **23**; bench **10 + `--check` PASS** (175 samples p50 0.002 / p95 0.004 / p99 0.009 ms, mismatches next=137 typos=0 grammar=0); Android unit + `assembleDebug` BUILD SUCCESSFUL (JDK 21); npm build + **122 tests**; privacy/sync/verify-version/fmt (six) PASS.
- [ ] IntelliJ skipped per user request (`idea64` in saved `disabledApps`); modern Word not installed; Notepad++ selection scope (UIA); no workflow row **Verified**; no version bump/tag/release.

## 2026-12-31 — Gmail/Chrome/WhatsApp live matrix and WebView2 composer Apply fix (local + live)

Run on Windows 11 x64; Gmail/Chrome live on build `c0b41fc` (debug exe 29,704,192 bytes at 18:05:38), WhatsApp on fix branch build 29,718,016 bytes at 18:57:51; OpenCode Go `deepseek-v4.1-flash-fast`; scratch drafts/fields only; no compatibility row becomes **Verified**.

- [x] **Gmail live** (user's logged-in Chrome, Compose only, scratch draft discarded, nothing sent): Subject 58 → 61 chars exact; Message Body contenteditable 66 → 88 chars exact; both `scope=field`; Apply wrote previewed text; draft discarded; Gmail window closed; user's Facebook window untouched.
- [x] **Chrome final-build re-check** (clean test profile): textarea whole 60 → 75 exact; selection 75 → 73 exact; contenteditable 76 → 90 exact.
- [x] **WebView2 composer writer fix:** `read_focused_field_inner` uses `ApplyPath::ValuePattern` for `used_webview`; `value_pattern_target` resolves host/WebView2 child with ownership/password/foreground checks (`process_parent_pid`); `set_value_pattern_field` keeps host `SetValue` and for WebView2 children uses verified `send_select_all()` + `insert_accepted_text` + ValuePattern polling; `caret_apply` metadata-only ok/failure trace and mismatch diagnostics.
- [x] **Live WhatsApp Desktop** (2.2649.103.0, user-paired, self "Message yourself" chat, draft restored, nothing sent): `whatsapp.root` `scope=field chars=18`; preview `Hello, how are you?` (19); keyboard Enter Run then Enter Apply → `clipboard paste chars=19`, `caret apply ok`; composer read-back exactly 19 chars; draft restored.
- [x] New test `webview_composer_uses_value_pattern_writer`; desktop Rust **254 passed / 5 ignored**; core `--all-targets` 222 / 2 ignored; mobile 165; FFI 12 / 1 ignored + 2 conformance; windows-ime 23; bench 10 + `--check` PASS (175 samples p50 0.005 / p95 0.009 / p99 0.016 ms, mismatches next=137 typos=0 grammar=0); Android unit + `assembleDebug` BUILD SUCCESSFUL (JDK 21); npm build + 122 tests; privacy/sync/verify-version/fmt (six) PASS.
- [x] WhatsApp mouse-click Apply (completed in the non-activating caret-menu section above: exstyle 0x08000198 noactivate/topmost/toolwindow, foreground stayed WhatsApp, mouse Run/Copy/Apply exact 18→19, menu closed, `caret apply ok`, draft restored; keyboard flow re-passed).
- [ ] IntelliJ IDEA (skipped per user request; `idea64` in saved `disabledApps`); modern Microsoft Word (not installed; only Word 2007 tested); no workflow row **Verified**; no version bump/tag/release.

## 2026-12-31 — caret-menu Apply live matrix and terminal read-only fix (local + live)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, final debug exe 29,704,192 bytes (2026-12-31 17:44:05) unless noted, OpenCode Go `deepseek-v4.1-flash-fast`; test windows used scratch documents/pages and clean browser test profiles only. No compatibility workflow row becomes **Verified**.

- [x] Desktop Rust tests: **253 passed / 5 ignored** (new `terminal_surfaces_are_read_only_and_never_whole_field`).
- [x] Terminal surfaces (Windows Terminal `TermControl`, conhost/OpenConsole, `ConsoleWindowClass`, `CASCADIA_HOSTING_WINDOW_CLASS`, WezTerm/mintty/Alacritty/PuTTY/kitty) are read-only in `probe_writable_element`, `read_focused_field_inner`, `read_selection_field`, `focused_read_only_surface` and `read_caret_surface`; no ghost/AI auto loop, no whole-field menu, no Apply, no shell input.
- [x] Live Windows Terminal (PowerShell 5.1): no selection → read-only notice toast `This view is read-only. Select text to use actions, then copy the result.`, no menu; `Ctrl+Shift+A` selection (4157 chars) → selection menu `scope=selection chars=4157 selection=true`, `Ready — read-only selection. Preview, then Copy (Apply is disabled).`; Run → `Read-only selection — Copy the result. Apply is disabled.` (Apply disabled, Copy enabled, preview 254 chars); Copy matched the preview exactly; terminal unchanged.
- [x] Live Notepad++ 8.6.2 whole-field (Scintilla): 70-char scratch → preview 84 chars; Apply exact match; closed without saving.
- [x] Live Windows 11 Notepad (RichEdit/UIA): 68-char scratch → preview 73 chars; Apply exact match, title modified; Ctrl+Z undo restored, scratch tab closed.
- [x] Live Microsoft Word 2007 12.0 (legacy Word COM): 65-char text (66 with paragraph mark) → preview 86 chars; Apply exact match in document text; closed without saving and quit.
- [x] Live Win32 EDIT / ValuePattern (local WinForms test exe): whole-field 60→75 (earlier build) and 75→77 (final build) exact; empty-field clipboard Insert (`scope=empty chars=0`) 61 chars (earlier build) and 59 chars (final build) exact.
- [x] Live WinForms RichTextBox (Pane only; no UIA text/value pattern): Run preview shown; `Copy only — this field can't be edited safely.`, Apply disabled; Copy matched preview; field unchanged.
- [x] Live Chromium Edge (clean profile): textarea whole-field 60→77 exact; textarea selection 77→75 exact (`scope=selection`); contenteditable page 76→79 exact; canvas page → read-only notice, no menu.
- [x] Chrome (clean profile, earlier build 29,701,632 bytes at 17:10, same Apply code before terminal guard): textarea whole-field, selection-scope and contenteditable applied the previewed text.
- [x] Canvas custom-drawn surface: read-only notice, no whole-field menu.
- [x] Gate: core `--all-targets` **222 passed / 2 ignored**; mobile core **165**; FFI **12 / 1 ignored + 2 conformance**; windows-ime **23**; bench **10 tests + `--check` PASS** (175 samples p50 0.002 / p95 0.004 / p99 0.008 ms, mismatches next=137 typos=0 grammar=0); Android `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21); npm build + **122 tests**; Android privacy, core sync, `verify-version 0.1.39-preview`, `cargo fmt --check` (six manifests) PASS. Parallel: desktop/npm/scripts, core/mobile, FFI/IME, Android; bench ran alone for latency isolation; Git serial.
- [x] Gmail live (completed in the section above: Subject 58→61 and Body 66→88 exact; draft discarded, nothing sent).
- [x] WhatsApp Desktop 2.2649.103.0 composer (completed in the section above via keyboard flow; mouse-click Apply gap recorded there).
- [ ] IntelliJ IDEA 2026.2.1 editor (`idea64` is in saved `disabledApps` opt-out; toggle refused by design; skipped per user request; custom-drawn surface covered by canvas).
- [ ] No compatibility workflow row **Verified**; no version bump, tag or release.

## 2026-12-31 — caret-menu Apply path per field family (local + live Notepad++)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, debug exe 29,701,632 bytes (2026-12-31 17:02), Notepad++ 8.6.2, OpenCode Go `deepseek-v4.1-flash-fast`. No compatibility workflow row becomes **Verified**.

- [x] Desktop Rust tests: **252 passed / 5 ignored**.
- [x] Editor build + npm tests: `npm run build` PASS, **122 tests passed**.
- [x] `ApplyPath` is set by each reader, carried from snapshot to Apply, and whole-field `field_matches_pending` rejects a different path (surface fallback refused).
- [x] `read_focused_field_whole()` resolves the Notepad++/SciTE Scintilla child when UIA reports a Pane/top-level window; `menu_field_from_surface()` marks Scintilla surfaces exact with the Scintilla path.
- [x] `apply_whole_field()` dispatches on `ApplyPath` (Scintilla verified re-read + select-all + Unicode insert + post-verify; UIA Text; ValuePattern; legacy Word; Unknown refused).
- [x] Writable fields with `ApplyPath::Unknown` show Apply disabled with the Copy-only hint.
- [x] Live Notepad++ 8.6.2 whole-field Apply (the reported bug): 157-char scratch document, menu `scope=field chars=157`, preview `Entire field · 157 → 164 chars`, Apply replaced the document with exactly the previewed text (status length 164, title modified), no error; closed without saving.
- [x] `cargo fmt --check` (desktop) PASS.
- [ ] Live matrix for other families: Chrome/Gmail, Edge, Win32 Edit ValuePattern, WebView2/WhatsApp, RichEdit/Notepad/Word, legacy Word 2007, canvas/IntelliJ/terminal Copy-only (follow-up sections above: Chromium/Edge, Win32 Edit, Notepad/Word 2007, Gmail, WhatsApp keyboard flow and terminal passed; IntelliJ skipped per request; modern Word not installed).
- [x] Live selection-scope Apply and empty-field Insert re-check (Chrome/Edge selection and Win32 EDIT ValuePattern empty Insert passed in the follow-up section above).
- [ ] No workflow row Verified.

## 2026-12-23 - v0.1.35-preview local optimistic pipeline, typo/grammar speedups and anti-flicker

- [x] Local pipeline: `assist.rs` adds `lekhok-ghost-local` latest-wins worker with sequence/generation stale checks, 400 ms full-input snapshot cache, optimistic first-change enqueue, re-check after hook setup, AI gated off while local work pending; hook remains `try_send` only and only installed while an offer is visible; `Offer`/suffix/stale/privacy/sensitive/read-only/app gates preserved. `dictionary.rs` stops retaining duplicate pack data.
- [x] Typo/grammar speedups: `DictionaryLexicon` pre-decoded `TypoCandidate` rows + bounded `typo_memo` + `last_typo_fix` nearest/last word; `Engine::finish_word_fix` shares the privacy gate/language lock/prefix rules and avoids the second full prediction; editor `inline_corrections` async; `INLINE_LOCAL_IDLE_MS` 300→80; `desktop/web/main.js` regenerated.
- [x] Anti-flicker: `assist.html` no `ghost-in` fade/opacity reset, cached payload/chips, style/badge/chip diffing; Rust skips identical payload emits and unchanged window placement; quiet stale clears keep mapped overlay pixels while synchronously removing actionable offer/hook; diagnostics add worker/cache/build and emit/place skip counters; debug traces record startup and local timing metadata.
- [x] Gate (2026-12-23, branch `fix/assist-local-latency`): core `--all-targets` **216 passed / 2 ignored**; `predict_bench` 640/210/0 (latest solo p50 **0.2998 ms** / p95 **0.3729 ms** / mean **0.2533 ms**; earlier same-build run p50 0.1496 / p95 0.3336 / mean 0.1618); mobile core **163 passed**; desktop Rust **223 passed / 5 ignored**; npm build + **113 tests**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.010 ms**, mismatches next=137 typos=0 grammar=0), LID **60 cases 100%/100%**, ablation **+0.0 pts**; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android 3-ABI core rebuilt + sync PASS (`core_version=0.1.35-preview`), fresh **33 JVM tests** (0 failed/0 skipped), `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, APK **19,990,239 bytes**, SHA-256 `3076930ff78a32f2cc90741018cceeff592b7510ba90f3ede2dde4d9c0d850da`), privacy PASS; contrast **174/0/12 manual PASS**; fmt PASS six manifests; `verify-version` PASS (`0.1.35-preview`, `135`); debug exe **29,181,952 bytes** (`--build-info` version 0.1.35-preview/gpt-6-luna/builtin, local secret missing).
- [x] Debug metadata launch trace: startup `profile_ms=57`, `dictionary_ms=3987`, `setup_ms=4448` (unoptimized debug build); local worker empty snapshots typically 0.40–0.90 ms build / 0.42–0.96 ms total off the UIA loop.
- [ ] Named-app local-offer/flicker/accept/DPI visual verification for this exact preview artifact (Notepad, Notepad++, Chrome, Word, Gmail, Edge at 100/125/150%), installed clean-profile check, multi-device Android instrumented run, remote LAN, default reasoning-enabled Qwen3 custom-server timeout and signing remain pending; dictionary startup load remains synchronous (~4 s debug). No workflow **Verified**; preview only.
- [x] Published preview `v0.1.35-preview` (PR #133 merge `3224085`, release run **51233079150**, 2026-12-23T03:07:17Z): all downloaded assets matched `SHA256SUMS.txt`; installer 11,966,523 bytes, portable ZIP 6,353,596 bytes, APK 20,134,833 bytes (3 ABI core libs + `assets/local-models.json`), standalone EXE 18,488,832 bytes (`--build-info` version 0.1.35-preview/gpt-6-luna/builtin/embedded), signing notes Unsigned preview / Debug key (preview only), Authenticode NotSigned. Preview only; no workflow Verified.

## 2026-12-22 - v0.1.34-preview ghost parity, host typography and local AI fix

- [x] Playground-parity ghost: `desktop/web/assist.html` now renders one faint, regular-weight inline continuation (400 weight, host face/size, `lineHeightPx`), no inline `LOCAL` pill/alt counter/key hint/secondary line; all seven palettes plus Auto are faint theme tints shared with the playground preview (`desktop/src/main.ts` `GHOST_COLOR_TONES`/`applyGhostPreviewAppearance`); Bold ghost UI retired/hidden while settings compatibility remains; top-caret `LOCAL`/`AI` badge (`source_badge_text`, `badge_*` geometry) and playground-style bracket fix chips remain.
- [x] Window/placement: assist window builder uses `.decorations(false).shadow(false).transparent(true)`; `layout_ghost_box` anchors `y = caret.top` with host line height and `font_px` CSS logical px (no `font*1.8`/`caret.bottom - font` guess); Scintilla reads `SCI_GETSTYLEAT`/`SCI_STYLEGETBOLD`/`ITALIC`/`SIZE`/`UNDERLINE`/sizefractional and `SCI_TEXTHEIGHT`; UIA FontSize converted from points (Chrome live probe: 12pt → 16px); Chrome/Notepad++ metadata checks recorded.
- [x] Local AI/Ctrl+Space: Qwen3 `/no_think` moved to end of user turn after typed text (before `<|im_end|>`) with exact-placement test; debug logs confirmed `AI done ok=true`; explicit Ctrl+Space cycles, requests cache-bypassed forced AI variants (variant prompt on repeat), queues behind busy work, holds `ai_busy` via `AiWorkerDone` through result processing, waits boundedly behind local runtime busy, appends beside fix chips without replacing them; focused-field retry added. Privacy/read-only/sensitive/app/accept guards intact.
- [x] Gate: core `--all-targets` **215 passed / 2 ignored**; `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1558 ms** / p95 **0.3250 ms** / mean **0.1611 ms**); mobile core **162 passed**; bench tests PASS + `--check` PASS (175 samples p50 **0.005 ms** / p95 **0.030 ms** / p99 **0.089 ms**, mismatches next=137/typos=0/grammar=0), LID gate PASS (60 cases, 100.0%/100.0%), ablation PASS (+0.0 pts); desktop Rust **222 passed / 5 ignored**; npm build + **112 tests**; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android core rebuilt 3 ABIs + sync PASS (`core_version=0.1.34-preview`), **33 JVM tests**, `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, APK **18,906,041 bytes**), privacy PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS all six manifests; `verify-version` PASS (`0.1.34-preview`, `134`); debug exe **29,080,576 bytes**.
- [x] Live debug confirmation: user reported the new debug build "working good" after visual/AI changes; metadata-only logs confirmed Chrome 12pt→16 CSS px, Notepad++ style 0 10pt→13.33 CSS px / 18px line, and local ghost AI `ok=true`; isolated Chrome calibration page used, no user text stored.
- [x] Published preview `v0.1.34-preview` (release run **50958896833**, 2026-12-22T03:06:38Z): all downloaded assets matched `SHA256SUMS.txt`; installer 11,967,842 bytes, portable ZIP 6,346,048 bytes, APK 20,151,217 bytes (3 ABI core libs + `assets/local-models.json`), standalone EXE 18,506,752 bytes (`--build-info` version 0.1.34-preview/gpt-6-luna/builtin/embedded), signing notes Unsigned preview / Debug key (preview only), Authenticode NotSigned. Preview only; no workflow Verified.
- [ ] Named-app visual/accept matrix for this exact artifact (Notepad, Notepad++, Chrome, Gmail, Word/Edge at 100/125/150% DPI), installed clean-profile check, multi-device Android instrumented run, remote LAN, default reasoning-enabled Qwen3 custom server timeout and signing remain pending; no workflow **Verified**; preview only.

## 2026-12-22 - Async ghost runtime, stable overlay lifetime, Ctrl+Space and Enter learning

- [x] Non-blocking hook/event path: `assist.rs` uses persistent bounded `lekhok-ghost-keys` and `lekhok-ghost-accept` workers; low-level `keyboard_hook` returns after `try_send` with no thread spawn, lock, UIA read or allocation. Persistent `lekhok-assist-hook` manager installs the OS hook only while a suggestion is visible and removes it on hide/dismiss/pause/app switch; no per-show hook thread churn.
- [x] UI preserved: `desktop/web/assist.html` own CSS, source badges, key hints, fix chips, secondary lane, popups and notifications remain unchanged; playground HTML/CSS untouched.
- [x] Stable overlay + UIA/CPU optimization: stale/short-line clears use `clear_offer_keep_window` with hook removal while keeping the mapped transparent overlay for the same eligible field; real hide still unmaps; raw Win32 `SW_SHOWNOACTIVATE`/`SW_HIDE` + single `SetWindowPos`; `lock_uia_access` serializes cross-process UIA; local miss cache (400 ms) avoids re-running engine/dictionary/typo scans while AI waits; proofread memoizes local-pending snapshots; synchronous profile save removed from assist loop; `DictionaryLexicon` builds first-two-character completion buckets preserving ranked order.
- [x] Ctrl+Space + Enter learning: global `Suggest now` queued off the shortcut event loop (`queue_force_suggest`), cycles visible alternatives, paints local offers without AI wait and queues/requests background AI alternate; forced request queued behind busy continuation (`FORCE_AI_PENDING` + drain); Enter/newline/line-reset finalizes pending learning tail once; model/AI generated text remains excluded by existing guards.
- [x] Tests/gate: core `--all-targets` **215 passed / 2 ignored**; `predict_bench` 640 calls / 210 non-empty / 0 blocked (clean rerun p50 **0.1473 ms** / p95 **0.2383 ms** / mean **0.1360 ms**); mobile core **162 passed**; desktop Rust **218 passed / 5 ignored** (+1 async-runtime regression); npm build + **109 tests**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.009 ms**), langpacks PASS (20 packs / 60 cases / 238 tokens, 100%/100%), ablation PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android 3-ABI native core rebuilt (`-SkipBindings`), `android/core-artifacts.json` synced (`core_version=0.1.33-preview`), core sync PASS, **33 JVM tests**, `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, APK **19,994,943 bytes**), privacy guard PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS all six manifests; `verify-version` PASS (`0.1.33-preview`, `version_code=133`); debug exe rebuilt **29,050,880 bytes** (`--build-info` reports `0.1.33-preview`/`gpt-6-luna`/`google_oauth_client=builtin`).
- [ ] Live named-app typing/visual verification pending: fast typing in Notepad/Notepad++/Chrome/Word, overlay source/badge visibility, Ctrl+Space cycle/refresh, Enter learning and AI icon sync at 100/125/150% DPI were not run because the installed app was left running and not interrupted. Local deterministic typo/grammar passes remain synchronous in the local-first snapshot; local model slot remains serialized (cloud proofread may run beside continuation). No workflow **Verified**; no version bump/tag/release; `v0.1.33-preview` remains latest published preview.

## 2026-12-21 - v0.1.33-preview release prep

- [x] Version and release notes: `0.1.33-preview` (`version_code=133`) across core/desktop/tauri/package/Android/Cargo lockfiles; `node scripts/verify-version.mjs v0.1.33-preview` PASS; release notes written at `docs/release-notes/0.1.33-preview.md`.
- [x] Android native core rebuilt for all three ABIs (`scripts/build-android-core.ps1 -SkipBindings`), `android/core-artifacts.json` synced (`core_version=0.1.33-preview`), `node scripts/check-android-core-sync.mjs` PASS; JDK 21 `:app:testDebugUnitTest`, `:app:assembleDebug`, `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL, 33 JVM tests passed, debug APK **18,906,041 bytes**, privacy guard PASS.
- [x] Full local gate: core `--all-targets` **215 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1556 ms** / p95 **0.3165 ms** / mean **0.1725 ms**); mobile core `--no-default-features` **162 passed**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.005 ms** / p99 **0.011 ms**), `langpacks` PASS (20 packs / 60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); desktop Rust **217 passed / 5 ignored**; npm `build` PASS + **109 tests**; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS across all six manifests; debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **28,961,792 bytes**).
- [x] Live debug verification: Custom endpoint `http://127.0.0.1:8080/v1` / `qwen3-4b-q4_k_m`; Save kept URL/model; Find models returned 1 free model; Test `Connected · qwen3-4b-q4_k_m · 3546 ms` against local llama.cpp b12443 (`--reasoning off`) while Run with stayed verified local pack; helper server stopped after verification, free RAM **5,786 MB**, existing profile/local source untouched.
- [x] Tag/publication/asset verification: PR #128 merged as `cd4a167`; tag `v0.1.33-preview` pushed; release workflow run **50714180953** succeeded and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.33-preview (2026-12-21T02:35:43Z); every downloaded asset matched `SHA256SUMS.txt` (installer `6a4871ed…bf99a` 11,936,526 bytes; portable ZIP `66cbc827…b44c` 6,309,626 bytes containing `lekhok-desktop.exe` 18,369,024 bytes; APK `6f2c69c7…8a28` 20,134,833 bytes containing `assets/local-models.json` + 3 ABI libs; standalone EXE `9c1eeb2e…769c` 18,369,024 bytes); standalone `--build-info` reports `0.1.33-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned` (installer `NotSigned`); signing notes `Unsigned preview` / `Debug key (preview only)`. Preview only; no workflow **Verified**; stable release blocked by signing/unverified workflows.
- [ ] Remaining live checks pending: default reasoning-enabled Qwen3 custom server timeout, remote LAN `192.168.38.208:8080-8082` (network unreachable), shared-dictionary local-missing completion/meaning, Chromium/Electron clipboard fallback + restore, configured Cloud/BYOK inference, named-app matrix, installed clean-profile artifact and five-device Android instrumented rerun.

## 2026-12-21 - Separate Custom AI endpoint chip (keyless local server) + RAM cleanup

- [x] UI/behavior: **Custom** chip added immediately after **DeepSeek**; selecting Custom keeps the entered Base URL/model, preserves a custom draft across preset switches, never applies the llama.cpp default URL, and **Save config** preserves `http://127.0.0.1:8080/v1` / `qwen3-4b-q4_k_m`. Existing local model pack, `assistAiSource: local`, `meaningAiSource: local`, existing presets and other functions remain unchanged. Settings **Test** tests the configured/Custom endpoint while Custom is selected even when **Run with** remains the verified local pack.
- [x] Static/unit tests: `desktop/test/ai-provider.test.mjs` added Custom order/no-default/save/Test assertions; npm build + **109 tests** passed (+1); desktop Rust **217 passed / 5 ignored**; core `--all-targets` **215 passed / 2 ignored**; mobile core **162 passed**; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android core sync PASS, **33 JVM tests**, assembleDebug/assembleDebugAndroidTest BUILD SUCCESSFUL (JDK 21, APK **18,906,041 bytes**), privacy guard PASS.
- [x] Remaining local gate: bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.012 ms** / p99 **0.021 ms**), langpacks PASS (20 packs / 60 cases / 238 tokens, 100%/100%), ablation PASS (0.0 delta); contrast **174 pairs / 0 below / 12 manual review PASS**; fmt PASS all six manifests; `verify-version` PASS (`0.1.32-preview`, `version_code=132`); `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1481 ms** / p95 **0.2961 ms** / mean **0.1500 ms**); debug exe rebuilt (**28,976,640 bytes**).
- [x] Live debug verification (Windows 11, WebView2 CDP, existing profile and Qwen3 4B pack preserved): Custom active with saved `http://127.0.0.1:8080/v1` / `qwen3-4b-q4_k_m`; **Save config** kept fields intact; **Find models** returned 1 model / 1 free tier; **Test** with Run with still local pack returned `Connected · qwen3-4b-q4_k_m · 3546 ms` against local llama.cpp `b12443` (Qwen3 4B GGUF, reasoning off, no key). Helper llama-server was stopped after verification; free RAM **5,786 MB** / 16,225 MB total (enough for the 2,978 MB local-model guard); app left running with existing profile/local AI source.
- [ ] Remaining limit: default reasoning-enabled Qwen3 custom server exceeded the 30 s timeout; a reasoning-off local server was used for the live Test. Remote `192.168.38.208` LAN checks remain pending; no version bump/tag/release; `v0.1.32-preview` remains latest published preview; no workflow **Verified**.

## 2026-12-21 - Private LAN OpenAI-compatible AI endpoints + keyless local servers

- [x] Core URL policy/tests: loopback + RFC1918 private IPv4 (`10/8`, `172.16/12`, `192.168/16`) plain HTTP accepted; public HTTP, lookalike/private-suffix hostnames, URL credentials, and non-HTTP(S) schemes rejected; `endpoint_accepts_keyless` for OpenAI-compatible `Other` local/private endpoints; optional keys still sent as Bearer; non-OpenAI formats unchanged. Core `--all-targets` **215 passed / 2 ignored** (+2); `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1480 ms** / p95 **0.1856 ms** / mean **0.1296 ms**); mobile core **162 passed**.
- [x] Desktop keyless + UI warning: `desktop_test_ai` and ghost/assist `run_ai` allow keyless private/loopback OpenAI-compatible calls; `isLocalBase`/`isPrivateLanBase` mirror range checks; Settings labels private servers **Private network server · no key needed**, shows **Private network** summary, and warns LAN HTTP is unencrypted/trusted-network-only. Desktop Rust **217 passed / 5 ignored** (+2); npm build + **108 tests** (+1); fmt PASS.
- [x] Full local gate: bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.013 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (20 packs / 60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android 3-ABI core rebuilt (`-SkipBindings`), `android/core-artifacts.json` synced/core sync PASS, **33 JVM tests passed**, `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, debug APK 18,906,041 bytes), privacy guard PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `verify-version` PASS (`0.1.32-preview`, `version_code=132`); debug desktop exe rebuilt (`28,976,640` bytes).
- [ ] Live network/server verification pending: `192.168.38.208:8080-8082` unreachable from `192.168.0.100` (ping/connect/GET timeouts). Once VPN/route is available: verify `/v1/models`, exact IDs `qwen3.8`, `lfm3:1.7b-q4_K_M`, `minicpm5-2b:128k`, `/v1/chat/completions`, Find models/Test, explicit action, ghost/assist and meaning fallback, optional key and Qwen3.8 reasoning behavior. No workflow **Verified**; `v0.1.32-preview` unchanged; no release/tag.

## 2026-12-19 - v0.1.32-preview release prep

- [x] Version and release notes: `0.1.32-preview` (`version_code=132`) across core/desktop/tauri/package/Android/Cargo lockfiles; `node scripts/verify-version.mjs v0.1.32-preview` PASS; release notes written at `docs/release-notes/0.1.32-preview.md`.
- [x] Android native core rebuilt for all three ABIs (`scripts/build-android-core.ps1 -SkipBindings`), `android/core-artifacts.json` synced (`core_version=0.1.32-preview`), `node scripts/check-android-core-sync.mjs` PASS.
- [x] Full local gate: core `--all-targets` **213 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1524 ms** / p95 **0.2739 ms** / mean **0.1485 ms**); mobile core `--no-default-features` **162 passed**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.004 ms** / p95 **0.008 ms** / p99 **0.029 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (20 packs / 60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); desktop Rust **215 passed / 5 ignored**; npm `build` PASS + **107 tests**; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android **33 JVM tests passed** + `:app:assembleDebug`/`:app:assembleDebugAndroidTest` **BUILD SUCCESSFUL** (JDK 21, debug APK **18,906,041 bytes** with 3 ABI libs + `assets/local-models.json`) + privacy guard PASS + core sync PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS across all six manifests; debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **28,965,376 bytes**).
- [x] Popup close icon + Esc fix: raw Win32 `SW_HIDE`/`IsWindowVisible` helpers fix Tauri hide no-op after `SW_SHOWNOACTIVATE`; temporary low-level Esc hook installed only while popup visible swallows plain Esc (modifier chords pass), closes on main thread with cancellation/payload clear, uninstalls on hide/foreground loss; popup HTML retains close click/Escape handlers. Live debug check: physical close click hid popup (`IsWindowVisible=false`), foreground stayed Notepad++; reopen worked; real Esc hid popup with foreground still Notepad++; repeated reopen/Esc passed; all app-data restored with matching SHA-256. Desktop Rust 215 passed/5 ignored, npm 107, fmt PASS after fix; debug exe rebuilt (28,975,616 bytes).
- [x] Tag/publication/asset verification: PR #124 merged as `555ff0e`; tag `v0.1.32-preview` pushed; release workflow run **50520489407** succeeded and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.32-preview (2026-12-19T18:09:09Z); every downloaded asset matched `SHA256SUMS.txt` (installer `92299c7a…8079` 11,945,142 bytes, portable ZIP `5c3243b8…0749` 6,304,179 bytes containing `lekhok-desktop.exe` 18,351,104 bytes, APK `df5a04ef…1aa0` 20,134,833 bytes containing `assets/local-models.json` + 3 ABI libs, standalone EXE `48ce6e98…05ae` 18,351,104 bytes); standalone EXE `--build-info` reports `0.1.32-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned` (installer also `NotSigned`); signing notes `Unsigned preview` / `Debug key (preview only)`. Preview only; no workflow **Verified**; stable release blocked by signing/unverified workflows.
- [ ] Remaining live checks pending: shared-dictionary local-missing completion/meaning, Chromium/Electron clipboard fallback + restore, real configured Cloud/BYOK inference, full named-app matrix, installed clean-profile artifact and five-device Android instrumented rerun. The installed local app remains `v0.1.31-preview`; installed `v0.1.32-preview` live checks remain pending.

## 2026-12-19 - Live verification: meaning capture/AI selector + local-first dictionary completion

- [x] Scope/safety: debug build verified on Windows 11 Pro 10.0.26200 (WebView2 CDP) with separate Notepad++ document and fresh temporary profile; all backed-up settings/AI/profile/diagnostics/sync/dictionary/catalog/device-id files restored with matching SHA-256 hashes; test processes stopped (only pre-existing Notepad++ remained).
- [x] Legacy migration + Settings UI: absent `meaningAiSource` with `assistAiSource: local` migrated/persisted `meaningAiSource: local` on launch; live Settings DOM showed Off / Local model pack / Cloud endpoint (BYOK), updated hints on change, and saving persisted cloud/local values independently of `assistAiSource` remote/local.
- [x] Local-first dictionary completion + AI wait: typing `please wel` in Notepad++ logged `dictionary completion offers=3 source=local-dictionary` and `show alternatives=3 chars=2 label_chars=10 source=local-dictionary fix=false`; overlay showed visible ghost with `Local dictionary` badge and 3 alternatives; `assist_diagnostics` reported `activeSource: "local-dictionary"`, `localOffers: 3`, `aiState: "local-first"`, `ghostPhase: "local-shown"`; `Ctrl+Space` logged `force suggest used local suggestion without AI wait`; no model completion ran while the local offer existed.
- [x] Non-activating popup + Scintilla capture: selecting `book` in Notepad++ + `Ctrl+Shift+`` logged `capture=scintilla-selection` / `stage=local` and rendered `Local dictionary` + Bengali meanings; `flummoxed` logged `capture=scintilla-selection` / `stage=google-ok` and rendered Google Translate phonetic/translation/POS. Foreground PID/handle/class stayed Notepad++ after both popups.
- [x] Independent meaning AI selector live: Google off + `assistAiSource: local` + `meaningAiSource: off` gave explicit AI-off message (`stage=ai-source-off`); `meaningAiSource: cloud` gave cloud-not-configured fail-closed message (`stage=ai-source-unavailable`) without local fallback; `assistAiSource: remote` + `meaningAiSource: local` gave `AI · Local model pack · Qwen3 4B (Q4_K_M)` Bengali explanation (`stage=ai-local-request` / `stage=ai-local-ok`); a later Chrome foreground switch cancelled an in-flight lookup (`stage=cancelled`), and completed local/Google/off/cloud popups left Notepad++ foreground.
- [ ] Pending live checks: shared-dictionary local-missing completion/meaning, Chromium/Electron clipboard fallback + clipboard restore, real configured Cloud BYOK inference, full named-app workflow matrix, installed clean-profile artifact and five-device Android instrumented rerun. No workflow **Verified**.

## 2026-12-19 - Meaning fallback/independent AI source + popup capture + local-first dictionary completion

- [x] Independent meaning AI source: `DesktopSettings.meaningAiSource` (`off` fresh-install default, `local`, `cloud`) is separate from `assistAiSource`; legacy settings without the field migrate once (`assistAiSource == local` → `local`, otherwise `cloud`) while explicit stored values win; save/load normalization and backup snapshot/merge include `meaningAiSource`. Settings → Offline Dictionary adds **Meaning & translation AI** Off / Local model pack / Cloud endpoint (BYOK) with dynamic hints; `compute_definition()` and `dictionary_ai_explain()` use `run_meaning_ai` with this source only (never ghost source); local uses active verified pack through `has_active_pack`/`active_pack_label`, cloud uses configured Cloud AI/BYOK, final popup shows `AI · Local model pack · <pack>` or `AI · Cloud endpoint · <model>`.
- [x] Non-activating popup + capture guards: `show_meaning_popup()` uses Win32 `SW_SHOWNOACTIVATE` (and skips if visible) instead of Tauri `window.show()`; `read_meaning_surface()` reads Notepad++/SciTE selections directly via Scintilla messages, guards UIA selection/caret-word fallback with original foreground PID, and verifies foreground PID before clipboard clear/Ctrl+C (restores clipboard on focus move); capture/stage traces remain metadata-only (`capture=scintilla-selection`, `capture=clipboard-wrong-foreground`, etc.).
- [x] Local-first suggestions + AI fallback gating: core `DictionaryLexicon::complete_prefix` (frequency-ranked single words or sorted frequency-less valid words, script matched, 2+ chars, bounded) + desktop `DictionaryState::complete_local`/`complete_shared`; `build_local_offers` falls back to local dictionary then shared dictionary trailing-word completion only when learned/engine offers are empty; new `OfferOrigin::DictionaryLocal`/`DictionaryShared` (`local-dictionary`/`shared-dictionary`) with overlay badges **Local dictionary**/**Shared dictionary**; automatic AI ghost/proofread uses `should_request_auto_ai(local_quiet, has_local_offer)` = quiet and no local offer, and `force_suggest` returns after a local suggestion without requesting AI.
- [x] Static/unit coverage: new core prefix-completion test; desktop dictionary local/shared completion test; `meaning_ai_source_migrates_backup_merges_and_normalizes_independently` including legacy-absent parser cases; `meaning_popup_show_is_non_activating`; Scintilla/capture/foreground assertions; `local_dictionary_completion_helpers_are_conservative`; updated frontend static tests for selector/hints/badges/local-first gating.
- [x] Full local gate: desktop Rust **215 passed / 5 ignored** (220 tests); npm `build` PASS + **107 tests**; core `--all-targets` **213 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1533 ms** / p95 **0.2585 ms** / mean **0.1468 ms**); mobile core `--no-default-features` **162 passed**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.008 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (20 packs / 60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL built; caret **23 passed / 2 ignored**; Android 3-ABI core rebuilt (`-SkipBindings`), `android/core-artifacts.json` synced + core sync **PASS**, **33 JVM tests passed**, `:app:assembleDebug` + `:app:assembleDebugAndroidTest` **BUILD SUCCESSFUL** (JDK 21, debug APK **19,990,575** bytes), privacy guard **PASS**; contrast **174 pairs / 0 below / 12 manual review PASS**; `verify-version` PASS (`0.1.31-preview`, `version_code=131`); `cargo fmt` PASS across all six manifests; debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **28,949,504** bytes).
- [ ] Live named-app checks pending: popup non-activation/capture in Notepad++/SciTE (Scintilla) and Chromium/Electron clipboard hosts, foreground-PID guard behavior, live meaning AI source selector Off/Local/Cloud fallback and popup label, local-first dictionary completion and AI-wait behavior, plus previously pending Notepad/Chrome/PDF/Gmail, installed clean-profile and five-device Android instrumented checks. Installed `v0.1.31-preview` unchanged; no tag/release; no workflow **Verified**.

## 2026-12-19 - Ghost/icon stability + explicit meaning priority

- [x] Root-cause diagnosis from latest debug log (`opencode-desktop` typing snapshot): 1,503 ghost `show` calls with 465 redundant unchanged-field shows (max 101 consecutive), 338 local ghost cancellations, 361 ghost AI completions (2 ok / 252 no-token failures / 107 partial), 4,610 read-only icon reads / 4,606 hides. Trailing-space offer comparison, per-keystroke hide/show at 40 ms, window-context invalidation, transient UIA miss cancel, 120 ms local AI debounce/cold load, and per-request busy animation were the causes.
- [x] Ghost/assist loop: exact CRLF-normalized offer identity preserving trailing spaces; quiet-window local ghost paint (`instant` 40 ms / `balanced` 140 ms / `pause` 300 ms) with immediate stale hide/no stale accept; idempotent `show_offers`; `window_context` isolated to AI reference/invalidation; UIA miss grace covers pending AI/proofread without self-extension; local AI delay 350/600/1500 ms + 1,600 ms cold-load gate, cancel checks before/after load, busy dots only after first token; `ExplicitAiGuard` + `run_when_available` priority with 20 s bound; background proofread/learning low priority.
- [x] Icon/meaning hardening: confirmed read-only only from explicit `read-only-field` with 300 ms hysteresis and immediate sensitive/blocked/foreground hides; redundant hidden-icon worker commands skipped; meaning metadata password retry (3 attempts, fail closed), clipboard fallback polling up to ~720 ms, popup watcher requires 2 consecutive foreground-loss polls (~400 ms), metadata-only capture/stage trace codes (no query text).
- [x] Desktop Rust **211 passed / 5 ignored** (+7 tests: trailing-space/CRLF offer identity, local quiet/cold gates, read-only icon hysteresis, `shown_matches`, explicit AI guard, priority/rendering wiring, bounded explicit runtime wait); `npm run build` PASS + **105 tests**; `cargo fmt` PASS across manifests.
- [x] Other local gate: core `--all-targets` **212 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1505 ms** / p95 **0.2127 ms** / mean **0.1409 ms**); mobile core **161 passed**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.005 ms** / p99 **0.022 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed** (tests only); contrast **174 pairs / 0 below threshold / 12 manual review PASS**; `verify-version` PASS (`0.1.31-preview`); debug desktop exe rebuilt (`desktop/src-tauri/target/debug/lekhok-desktop.exe`, **28,872,192** bytes). Android native code unchanged/not rebuilt; prior Android JVM/APK/privacy/core-sync evidence stands.
- [ ] Live named-app checks pending: type continuously in `opencode-desktop` and a control app, confirm no unchanged-field ghost repaint storm / icon transition spike, verify ghost accept stays current, run repeated local-hit and local-miss meaning lookups while local ghost AI is enabled (no Busy failure, clipboard restored, focus never stolen, popup closes on real app switch), check metadata-only traces contain no query text. Installed `v0.1.31-preview` unchanged; descendant UIA selection search, global shortcut re-registration fallback, true mid-stream memory-pressure pause, installed clean-profile check and Google endpoint SLA remain open; no workflow **Verified**; no tag/release.

## 2026-12-19 - Local model runtime recovery: resident RAM, quiet busy/cancel, Qwen3 no-think

- [x] Root-cause diagnosis from live debug log: local ghost failed first with runtime `Busy` during an explicit local load, then with `model needs 2978 MB RAM` after the loaded model lowered free RAM; the generic toast claimed the runtime was missing. Qwen3 4B also emitted ` thinking` reasoning that consumed the output budget.
- [x] Runtime fix: `ensure_available_ram` runs only inside `model_needs_load` (resident packs skip the free-RAM check); load sets `last_used`; dev/test `sha2`/`digest` opt-level 3 reduces first debug verification from ~188 s to ~10 s. Rust unit tests cover `model_needs_load` and RAM guard math.
- [x] Ghost/output fix: `classify_local_ghost_failure` makes `Busy`/cancel/empty/too-long/sensitive silent, emits throttled non-reportable notices for insufficient RAM/unsupported actions, and keeps genuine runtime failures reportable with re-check wording; Qwen3 ChatML prompts append `/no_think` and `clean_local_output_for` removes closed/unclosed thinking tags and `/no_think` prefixes. Rust tests cover classification, Qwen3-only prompt suffix, and think-block stripping; static assertions cover wiring.
- [x] Controlled live debug verification (Windows 11 x64, WebView2 CDP, active Qwen3 4B pack/local source): two consecutive `local_model_run` rewrites returned `I am delighted to meet you today.` — first 17,740 ms wall (7,660 ms model latency), second 2,913 ms with `loaded=true` and `availableRamMb=1,150` (below 2,978 MB load threshold); debug log showed local ghost `AI done ok=true` completions (2,449 ms and 3,086 ms) and busy/cancel logged as skipped/cancelled with no new `local.runtime_missing` diagnostics.
- [x] Full local gate (`fix/local-model-runtime-recovery`): core **212 passed / 2 ignored** + `predict_bench` 640 calls (p50 **0.2486 ms** / p95 **0.4923 ms** / mean **0.2834 ms**); mobile core **161 passed**; desktop Rust **204 passed / 5 ignored**; `npm run build` + **105 tests**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.004 ms** / p95 **0.013 ms** / p99 **0.110 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed** + release DLL; Android **33 JVM tests passed** + debug APK **BUILD SUCCESSFUL** (JDK 21) + privacy guard PASS + core sync PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS; `verify-version` PASS (`0.1.31-preview`); debug desktop exe rebuilt (**28,850,176** bytes).
- [ ] Named-app/installed check pending: click-through in named apps and installed `v0.1.31-preview` artifact; installed app remains unchanged until a new build; mid-stream memory-pressure pause remains open; no tag/release; no workflow **Verified**.

## 2026-12-19 - Local model selection persistence + pre-load RAM guard

- [x] AI source persistence: `desktop_set_local_ai_source` verifies an active pack, saves only `assistAiSource: "local"` (no unrelated unsaved Settings edits), refreshes assist state and returns saved settings; `Use`, catalog install completion and import persist the source and update both AI source selectors; active packs show **Active · local AI source** or **Use for AI**, `assistAiSourceHint` names the active pack, and **Run with** follows the saved source on launch; Rust unit test `local_ai_source_selection_targets_only_the_source_field` and static tests in `local-model-list.test.mjs` / `settings-layout.test.mjs` pass.
- [x] Runtime RAM guard: `runtime_required_ram_mb` requires weights (MiB, rounded up) + max(512 MiB, 25% of weights) for the 4K KV cache/buffers; runtime checks available RAM against that while verification/install/extraction keep `minRamMb` as a total-system-RAM gate. Qwen3 4B (2,497,280,256 bytes) needs 2,978 MiB pre-load and passes on a 16 GB PC with ~3.7 GB free; unit test `runtime_ram_guard_uses_weights_and_headroom_for_available_memory` and static guard assertion pass.
- [x] Full local gate (`fix/local-model-selection-ram-gate`): core `--all-targets` **212 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.2610 ms** / p95 **0.5275 ms** / mean **0.3145 ms** under parallel full-gate compile load); mobile core **161 passed**; desktop Rust **201 passed / 5 ignored**; `npm run build` + **104 tests**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.005 ms** / p95 **0.010 ms** / p99 **0.033 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases / 238 tokens, 100%/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed** + release DLL; Android **33 JVM tests passed** + debug APK **BUILD SUCCESSFUL** (JDK 21) + privacy guard PASS + core sync PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS; `verify-version` PASS (`0.1.31-preview`); debug desktop exe rebuilt (`28,874,240` bytes).
- [ ] Live UI/installed check pending: click **Use for AI** / install in the installed or debug UI, reopen Settings and confirm **Local model pack** + active pack name, and make a local Qwen3 4B request with low free RAM. Installed `v0.1.31-preview` is unchanged until a new build; mid-stream memory-pressure pause remains open; no tag/release; no workflow **Verified**.

## 2026-12-19 - v0.1.31-preview release prep

- [x] Version release prep: `node scripts/verify-version.mjs v0.1.31-preview` PASS (`version=0.1.31-preview`, `version_code=131`) across core/desktop/Android/tauri/package versions and Cargo lockfiles; Android native core rebuilt 3 ABIs (`-SkipBindings`), `android/core-artifacts.json` synced (`core_version=0.1.31-preview`), `node scripts/check-android-core-sync.mjs` PASS; `docs/release-notes/0.1.31-preview.md` written.
- [x] Full local gate: core **212 passed / 2 ignored**, `predict_bench` 640 calls (p50 **0.1481 ms** / p95 **0.2010 ms** / mean **0.1333 ms**), mobile core **161 passed**; desktop Rust **199 passed / 5 ignored**, `npm run build` + **102 tests**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.004 ms** / p95 **0.009 ms** / p99 **0.032 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` **60/100%**, `ablation` **0.0**; FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed** + release DLL; Android **33 JVM tests passed** + debug APK **BUILD SUCCESSFUL** (JDK 21) + privacy guard PASS + core sync PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; `cargo fmt` PASS; debug desktop exe rebuilt (`28,867,072` bytes).
- [x] Controlled-host live checks (debug build, Windows 11 x64, WebView2): local (`book` editable/read-only), shared (`book` with local pack moved/restored by SHA-256), Google web (`flummoxed` translation/phonetic/POS), AI fallback (`flummoxed` with Google temporarily disabled; settings restored), popup loading/result status. Settings and dictionary pack restored.
- [x] Release PR #119 merged as `d35727c`; tag `v0.1.31-preview` pushed; public release run **50493619886** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.31-preview as a pre-release (2026-12-19T13:40:38Z); every downloaded asset matched `SHA256SUMS.txt` (installer `0f1ca0ee…` 11,912,223 bytes, portable ZIP `8c516e17…` 6,257,349 bytes containing `lekhok-desktop.exe` 18,249,728 bytes, APK `3c7c1d83…` 20,118,449 bytes containing `assets/local-models.json` + 3 ABI libs, standalone EXE `105efede…` 18,249,728 bytes); standalone EXE `--build-info` reports `0.1.31-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; both repos remain public with Issues enabled.
- [ ] Live named-app/install checks pending: Notepad, Notepad++, Chrome article/PDF, Gmail; Settings toggle click-through; incognito/password/blocked-app refusals; automatic ghost/icon unchanged on read-only surfaces; installed clean-profile artifact and five-device Android instrumented rerun. No workflow **Verified**; stable release remains blocked by signing/unverified workflows.

## 2026-12-19 - Explicit meaning on read-only views + Google Translate web dictionary

- [x] Explicit meaning capture: `assist.rs` adds `MeaningMetadata`/`read_meaning_metadata()` (privacy gates before text; accepts readable read-only/static views) and `read_focused_field_for_meaning()` with writable allowed false + Scintilla foreground child fallback; `read_meaning_surface()` orders metadata -> UIA selection -> bounded clipboard restore -> caret word and keeps app/field privacy checks; automatic `read_caret_surface`, `read_focused_field`, `read_focused_field_whole`, menu/icon/ghost paths keep positive writable gating. Rust test `explicit_meaning_capture_allows_readable_views_but_automatic_paths_require_writable` and updated static dictionary-meaning test cover the split.
- [x] Google Translate web dictionary replaces Cloud Translation: keyless POST to `clients5.google.com/translate_a/single` with `client=dict-chrome-ex`, form-encoded body (no query in URL/logs), 12 s timeout, 512 KiB response cap, generic errors, translation/phonetic/POS-group parser including Bengali-source fourth-slot phonetic; `googleTranslateWebEnabled` default off and backup/merge only that flag; Cloud commands/credentials/UI/RSA-PKCS8 deps removed; legacy credential cleanup at startup; both popups render structured dictionary cards and updated suggestion attribution; no search-time network path added.
- [x] Popup delivery/cancellation: Rust caches latest payload with `popupGeneration`, exposes `meaning_popup_state`; popup awaits listener registration then pulls cached frame and ignores older generations; watcher cancels only when foreground and owner PID are both known and differ; close/typing/new shortcut still invalidate/clear. Rust test `meaning_watcher_keeps_popup_when_owner_pid_is_unknown`, updated static external-popup/loading assertions.
- [x] Live controlled-host fixes/tests (debug desktop build, Windows 11 x64, WebView2): renamed popup `status` global to `statusLine` because it collided with `window.status` and suppressed status/result text updates; clipboard fallback now waits bounded for Ctrl/Shift/Alt release plus 120 ms before Ctrl+C (read-only selected text works through clipboard restore); verified Local dictionary (`book` editable + read-only), Shared dictionary (local pack temporarily moved, restored with matching SHA-256), Google web dictionary (`flummoxed` → Bengali translation/phonetic/verb group), and AI fallback (`flummoxed` with Google temporarily disabled → AI dictionary-style result); settings and dictionary pack restored.
- [x] Local gate: core `--all-targets` **212 passed / 2 ignored**, `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1453 ms** / p95 **0.2089 ms** / mean **0.1295 ms**); mobile core `--no-default-features` **161 passed**; desktop Rust **199 passed / 5 ignored**; `npm run build` + **102 tests**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.005 ms** / p99 **0.021 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60/100%), `ablation` PASS (0.0); FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed** + release DLL; Android **33 JVM tests passed**, debug APK **BUILD SUCCESSFUL** (JDK 21), privacy guard **PASS**, Android core sync **PASS**; contrast **174 pairs, 0 below, 12 manual review PASS**; fmt PASS; version verifier PASS (unchanged `0.1.30-preview`).
- [x] Debug desktop executable built at `desktop/src-tauri/target/debug/lekhok-desktop.exe` (28,839,424 bytes); `--build-info` reports `version=0.1.30-preview`, `ghost_model=gpt-6-luna`, `google_oauth_client=builtin`, `google_oauth_client_secret=missing` (local env has no OAuth secret).
- [ ] Live named-app UI checks pending: editable/read-only selections and caret fallback in Notepad, Notepad++, Chrome article/PDF, Gmail; Settings Google Translate dictionary toggle click-through; incognito/password/blocked-app refusals; automatic ghost/icon unchanged on read-only surfaces. Controlled Windows Edit host checks passed local/shared/Google/AI/read-only selection and popup rendering. The installed app was left untouched; close it before testing the debug exe. No version bump, tag/release, or workflow **Verified**.

## 2026-12-19 - Open-only GitHub Issues menu and v0.1.30-preview release prep

- [x] Open-only GitHub issues: `issue_report.rs` uses `github_issues_url()` with `state=open&sort=updated&direction=desc&per_page=30`; `parse_issue_list` filters to `state == "open"` and still excludes pull requests; no `state=all` in production code. Rust test covers open/closed/PR mix and URL helper.
- [x] UI copy updated in `desktop/web/index.html` and `desktop/src/main.ts` (`main.js` regenerated): “Open issues from rjruet/compilot-release.”, placeholder/button/status/empty messages for open issues, Open-only badge; existing IDs/links/layout preserved. Static test `GitHub issues menu fetches only open issues` added; `rjruet/compilot-release` currently has 0 open issues (34 closed).
- [x] Version release prep: `node scripts/verify-version.mjs v0.1.30-preview` PASS (`version=0.1.30-preview`, `version_code=130`) across core/desktop/Android/tauri/package versions and Cargo lockfiles; Android native core rebuilt 3 ABIs (`-SkipBindings`), `android/core-artifacts.json` synced (core 0.1.30-preview), `node scripts/check-android-core-sync.mjs` PASS; `docs/release-notes/0.1.30-preview.md` written.
- [x] CI stabilization: `stalled_server_returns_friendly_timeout_and_cleans_up` holds the stalled socket open for 5 s so the 200 ms read timeout cannot race an early server close on loaded CI; repeated 10/10 local passes; Android 3-ABI native core/artifacts rebuilt and synced again after the core test source changed.
- [x] Full local gate: core **212 passed / 2 ignored**, `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1454 ms** / p95 **0.1804 ms** / mean **0.1263 ms**); mobile core `--no-default-features` **161 passed**; desktop Rust **198 passed / 5 ignored**; npm build + **102 tests**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.008 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed** + release DLL; Android **33 JVM tests passed**, debug APK **BUILD SUCCESSFUL**, privacy guard **PASS**, core sync **PASS**; contrast **174 pairs, 0 below, 12 manual review PASS**; fmt PASS; debug desktop exe rebuilt.
- [x] Tag `v0.1.30-preview` pushed on merge commit `60c8300`; public release run **50476926621** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.30-preview as a pre-release (2026-12-19T10:42:40Z); every downloaded asset matched `SHA256SUMS.txt` (installer `c47769ca…` 11,992,526 bytes, portable ZIP `973d068d…` 6,369,161 bytes containing `lekhok-desktop.exe` 18,537,472 bytes, APK `db2a5419…` 20,118,449 bytes containing `assets/local-models.json` and 3 ABI core libs, standalone EXE `1e4a0e09…` 18,537,472 bytes); standalone EXE `--build-info` reports `0.1.30-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; both repos remain public with Issues enabled.
- [ ] Live checks pending: debug Issues panel click showing “No open GitHub issues found.”; Keyboard shortcuts panel; remembered Drive passphrase/interval/startup catch-up/Lock/Disconnect with real Google account; real provider auth/quota/reasoning; updater; throttled >60 s download/resume/inference; installed clean-profile artifact; five-device Android instrumented rerun; Qwen3 `/no_think` port. No workflow **Verified**; stable release blocked by unsigned/unverified workflows.

## 2026-12-19 - Automatic Google Drive sync, complete Keyboard shortcuts reference and release issue hardening

- [x] Remember sync passphrase on this PC (opt-in): Windows Credential Manager account `sync-passphrase` under service `app.lekhok.desktop.drive` via `SecretStore` seam; `store/load/has/clear_sync_passphrase`; passphrase validation (8–256 chars) and memory-only unit-test store; startup restore when automatic sync + remember enabled; manual sync/backup falls back to remembered passphrase; Lock passphrase/Disconnect/toggle-off clear it; never written to settings, backups, Drive payloads, diagnostics or logs; status only reports `passphraseRemembered`.
- [x] Automatic Google Drive sync interval: `driveSyncIntervalSecs` presets 60/300/900/1800 (default 300, normalized), `driveRememberPassphrase`, both excluded from backup/portable snapshots and restore merges; scheduler polls every 5 s (`AUTO_SYNC_POLL_SECS`), startup catch-up on first ready poll, repeated at selected interval when connected/folder-confirmed/passphrase-available, manual Sync refreshes next due, bounded backoff `auto_sync_retry_delay` (15 s doubling capped at interval) resets on success, pauses on reconnect/auth; no fully-closed service; status fields `autoSyncIntervalSecs`, `autoSyncReady`, `nextAutoSyncUnix`; UI interval select/remember toggle/waiting/next-sync text.
- [x] Complete Keyboard shortcuts panel: editable global shortcuts + ghost keys + Suggest now, fixed global shortcuts (Ctrl+Alt+K/P/F/A, Ctrl+Shift+Space/G/T), caret action menu keys (Alt+Down/F4, arrows/Home/End, 1–8, Enter, Ctrl+C, Esc, other key), editor/Settings/learned-data/color-picker/popup keys; live `shortcutLiveState` from extended `desktop_shortcut_state`; searchable rows via existing Settings search; Help points to panel; CSS `.shortcut-keys`/`.shortcut-live`; contrast audit PASS.
- [x] Release issue backlog analysis (`rjruet/compilot-release` #1–#34 all open): triaged output-budget (23), quota 429 (3), auth 400/401 (2), update.available (2), update.failed (1), info/details meaning guidance (3). Hardening: `report_issue` redirects info/details to non-reportable toast; persisted/merged lists filter legacy non-actionable records; `issue_report_now` refuses notices; assist read-only/unsupported/app-disabled/prewarm notices use `show_notice_toast`; updater `is_reportable()` reports only checksum/permission/helper, expected check/download/verify stay status/diagnostics; core tests for 400 invalid-key auth redaction and Gemini MAX_TOKENS TokenLimit; existing quota/auth/thinkingBudget/circuit-breaker behavior retained.
- [x] Local gate: core `--all-targets` **212 passed / 2 ignored**, `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 **0.1457 ms** / p95 **0.1880 ms** / mean **0.1284 ms**); mobile core `--no-default-features` **161 passed**; desktop Rust **198 passed / 5 ignored**; npm build + **101 tests** (new `sync-shortcuts-issues.test.mjs` 4 tests); bench **10 + 1 tests** + `--check` PASS (175 samples p50 **0.002 ms** / p95 **0.004 ms** / p99 **0.013 ms**; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed** + release DLL; contrast **174 pairs, 0 below, 12 manual review PASS**; fmt PASS all manifests; debug desktop exe rebuilt.
- [ ] Live checks pending: debug app Keyboard shortcuts panel click/search/live values; remembered passphrase + real Google sign-in + restart + startup catch-up + 1/5/15/30-minute interval + Lock/Disconnect + encrypted upload/merge across devices; live status waiting states; real provider auth/quota/reasoning; updater failures; clean-profile installed artifact; throttled >60 s download/resume/inference; five-device Android instrumented rerun; Qwen3 `/no_think` port. 34 GitHub backlog issues remain open until fixed preview release + live verification; no workflow **Verified**; no tag/release.

## 2026-12-19 - Download resilience, unified local-model source and AI error handling

- [x] Shared canonical local-model catalog `core/catalog/local-models.json` + `core/src/local_catalog.rs` with 9 models, exact HTTPS GGUF source URLs/bytes/SHA-256/licenses/RAM/languages/capabilities, and ChatML/Llama-3/Gemma-3 prompt templates/stop tokens; desktop and Android both consume it; Android packages it as `assets/local-models.json` via Gradle and confirms APK presence.
- [x] Unified Local AI list on desktop (catalog + imported packs, Active/Use/Remove/Import/Cancel, progress phases) and Android (catalog + installed packs, browser **Get** to same source with no INTERNET permission, verified raw-GGUF import and `.lekhokmodel` import); separate Recommended/Free/Ollama model lists retired from the Local AI panel while Ollama endpoint preset remains.
- [x] Resumable download transport (`core/src/download.rs`): idle connect/read/write timeouts, no overall deadline, Range resume with 206 Content-Range validation, safe 200 restart, bounded retries, cancel, deterministic `.part` cleanup, byte/SHA-256 checks, friendly errors; applied to model catalog, updater and dictionary downloads; model Cancel command and `downloading`/`verified`/`packing`/`installing`/`installed`/`cancelled`/`error` events tested.
- [x] Cloud AI handling: quota/billing 429 non-retryable `QuotaExceeded` vs plain 429 retry, 400 API-key `Auth`, Gemini 2.5 Flash/Flash-Lite `thinkingBudget=0` only, ghost 96-token/5-second strict policy without empty escalation, per-model ghost circuit-break, expected failures kept out of reportable issues, `formatAiError()` calm quota/key/rate-limit/network states.
- [x] Issue/updater hygiene: safe `code`/`action` identifier allowlist preserves `dictionary.external-selection` while message scrubbing stays strict; event-time app version/build recorded; update.available non-reportable toast; updater stage-specific sanitized failure cause; auto-update-off check suppression preserved.
- [x] Local gate: core **210 passed / 2 ignored**, `predict_bench` 640 calls (p50 0.1571 / p95 0.3533 / mean 0.1707 ms); mobile core **161 passed**; desktop Rust **192 passed / 5 ignored**, npm build + **97 tests**; bench **10 + 1 tests**, `--check` PASS (175 samples p50 0.002 / p95 0.005 / p99 0.009 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases/100%), `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; caret **23 passed / 2 ignored**; Windows IME **23 passed**; Android JVM **33 passed**; 3-ABI Android core rebuilt + sync PASS + debug APK **BUILD SUCCESSFUL** (JDK 21); contrast **174 pairs, 0 below, 12 manual review PASS**; fmt PASS; debug desktop exe built.
- [ ] Live UI/device checks pending: throttled >60 s download, disconnect/resume, cancel, verified import and local inference; desktop/Android unified list click checks; real provider auth/quota/reasoning checks; five-device Android instrumented rerun; installed/clean-profile checks. Qwen3 `/no_think` patch port remains separate. No workflow **Verified**.

## 2026-12-19 - Universal writable-surface scope

- [x] Universal desktop classification: password/passwd/pincode/passcode/passphrase/PIN, card/credit/debit/cardholder/CVV/CVC/CSC/security-code/expiry/expiration, OTP/one-time/verification/verify/2FA/MFA/two-factor/authenticator/recovery-code/recovery-phrase/seed-phrase, bank/banking/finance/financial/payment/billing/account/routing/sort/IBAN/SWIFT/IFSC/UPI, SSN/social-security/tax-id and API/access/secret/private-key labels remain sensitive; ordinary Email/Url/Search/Code/phone/date labels map to Normal, chat/message/composer/prompt labels map to Chat; browser omnibox recognition retained; Scintilla editors map to Normal instead of sensitive Code.
- [x] `read_focused_field_inner` rejects sensitive `FieldKind` before reading text; site rules allow ordinary browser/Gmail writing fields (search/To/Cc/Bcc/Subject etc.) and block only policy-sensitive field kinds; app blocklists, password checks, incognito, secret/card/token and URL/link/email AI-learning guards remain.
- [x] Writable probe adds positive active-edit evidence for focused/enabled/focusable Edit/ComboBox controls with TextPattern/ValuePattern when IsReadOnly is unavailable; explicit read-only signals always win over the fallback and static documents/text are rejected. Local synthetic Chrome UIA metadata probe confirmed contenteditable/textarea/search Edit `IsReadOnly=false` and readonly input/RootWebArea/static Text `IsReadOnly=true`.
- [x] Desktop Rust **185 passed / 5 ignored** (updated universal classification/private-role tests, read-only-precedence fallback test, site-rules Gmail ordinary vs sensitive-kind tests, plus retained learning-spelling tests); npm build + **93 tests** (`writable-surface.test.mjs` universal scope/hard blocks/no-sensitive-Code/early-sensitive-check/fallback assertions with CRLF normalization for Windows CI plus `learning-spelling.test.mjs`).
- [x] Full local gate rerun (merged with PR #112): core `--all-targets` **198 passed / 2 ignored**, `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 0.2536 / p95 0.4756 / mean 0.2649 ms, under parallel gate compile load); mobile core `--no-default-features` **159 passed**; bench **10 + 1 tests**, `--check` PASS (175 samples p50 0.003 / p95 0.005 / p99 0.010 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%); `langpacks` PASS (60 cases, 100% accuracy/coverage); `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; desktop caret-icon **23 passed**; Windows IME **23 passed**; Android core sync PASS + debug APK **BUILD SUCCESSFUL** (JDK 21); contrast **174 pairs, 0 below threshold, 12 manual review PASS**; fmt PASS; debug desktop exe rebuilt.
- [ ] Live UI matrix pending: Chrome Google/search box, ChatGPT/Gemini/Claude prompts, Gmail fields/compose, page URL/search inputs, Notepad/Word/VS Code/native fields → icon/ghost/popup; static/read-only page text → no auto icon, Copy-only selection; password/PIN/card/OTP/finance/secret fields and blocked apps/incognito → silent. No workflow **Verified**.

## 2026-12-19 - Personal learning spelling correction slice

- [x] Core `--all-targets`: **198 passed / 2 ignored** (new `observe_new_only` exact skip/dictionary skip test, `learn_corrected` correction-memory/forgotten test, `AiAction::SpellCorrect` language-neutral prompt test; existing tests retained). Mobile core `--no-default-features`: **159 passed**.
- [x] Desktop Rust: **181 passed / 5 ignored** (new `learning.rs` local correction URL/email/digit protection, AI spelling validator rewrite/translation/protected-token rejection, Bengali typo acceptance, correction-pair/dictionary-known collection, settings backup/restore merge; `TEMP`/`TMP` set to `C:\Users\rj_ru\AppData\Local\Temp\opencode` for the pre-existing temp-lock artifact).
- [x] Frontend: `npm run build` + **89 tests passed** (new static `desktop/test/learning-spelling.test.mjs`: explicit off-by-default toggle + HTML/TS/Rust wiring independent of Write-anywhere controls, local-first worker path, spell-only AI action, insert-only skip, AI-inserted/blur learning guards).
- [x] Other local gate: `predict_bench` 640 calls p50 0.2333 / p95 0.4121 / mean 0.2343 ms; bench **10 + 1 tests** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.013 ms; typos/grammar 100%, LID 99.1%); langpacks PASS (20 packs/60 cases/100%); ablation PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; caret **23 passed / 2 ignored**; contrast **174 pairs, 0 below threshold, 12 manual review PASS**; `cargo fmt` PASS.
- [x] Android: 3-ABI native core rebuilt with `scripts/build-android-core.ps1 -SkipBindings`; `android/core-artifacts.json` updated; `node scripts/check-android-core-sync.mjs` PASS; `gradlew :app:assembleDebug` (JDK 21) **BUILD SUCCESSFUL**.
- [x] Desktop debug executable built: `desktop/src-tauri/target/debug/lekhok-desktop.exe`.
- [ ] Live UI/real-model verification pending: toggle and save `Use AI to correct unknown learned words`, edited/blurred and external UIA commits, real local/cloud `SpellCorrect` call and validation fallback, Learned Data showing corrected new entries only, existing profile/backup restore. Five-device Android instrumented rerun and installed public-artifact checks also pending; **no workflow Verified**.

## 2026-12-19 - Browser address bar (omnibox) exception (superseded by universal writable-surface scope)

- [x] `site_rules::is_browser_omnibox` for `chrome`/`msedge`/`firefox` specific omnibox labels/classes; `classify_field_text` returns `FieldKind::Normal` before generic URL rule; `site_rules::classify` allows browser address bar even on Gmail tabs with label `Browser address bar`; generic page URL/search/header fields stay sensitive/blocked.
- [x] Tests: desktop Rust **179 passed / 5 ignored** (updated `semantic_field_classification_blocks_private_roles`; new `browser_omnibox_is_allowed_even_on_gmail_tabs_but_page_fields_stay_blocked`); npm build + **90 tests** (`writable-surface.test.mjs` static omnibox exception/order assertions); `cargo fmt` PASS.
- [x] Full local gate rerun: core `--all-targets` **195 passed / 2 ignored**; mobile core `--no-default-features` **157 passed**; bench **10 + 1 tests**, `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.011 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; Android core sync PASS + debug APK **BUILD SUCCESSFUL** (JDK 21); contrast **174 pairs, 0 below threshold, 12 manual review PASS**; debug desktop exe built.
- [ ] Live Chrome address bar check: icon visible, ghost appears after pause, popup works; generic page URL/search fields remain silent; Gmail header/search still blocked; read-only surfaces unchanged. No workflow **Verified**.

## 2026-12-19 - Writable-surface gating for automatic ghost and explicit selection popup

- [x] `cargo fmt --manifest-path desktop/src-tauri/Cargo.toml --all -- --check` PASS.
- [x] Desktop Rust **178 passed / 5 ignored** (`writable_evidence_is_conservative_and_readonly_wins`, `menu_field_from_surface_preserves_read_only_selection`, `pending_result_cannot_apply_after_writable_state_changes`; existing 175 passed/5 ignored retained).
- [x] npm build + **89 tests passed** (updated `caret-menu.test.mjs` and `inline-chips.test.mjs`; new `writable-surface.test.mjs` static assertions for probe/gating/read-only popup default).
- [x] Full local gate: core `--all-targets` **195 passed / 2 ignored**; mobile core `--no-default-features` **157 passed**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.014 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; Android core sync PASS + debug APK **BUILD SUCCESSFUL** (JDK 21); contrast **174 pairs, 0 below threshold, 12 manual review PASS**; desktop debug exe built.
- [ ] Live UI checks pending: Notepad writable ghost + selection/whole-field popup; Notepad read-only file no ghost/icon/AI/learning + selection-only Copy; Chrome read-only page selection and no-selection select-text notice; Chrome contenteditable writable ghost/Apply; Notepad++ writable/read-only Scintilla icon hidden; password/sensitive fields blocked; Learned Data unchanged by read-only text. No workflow **Verified**.

## 2026-12-19 - v0.1.29-preview publication

- [x] Tag `v0.1.29-preview` pushed; public release run **50357504358** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.29-preview as a pre-release (2026-12-18T18:18:27Z) from commit `ef4fb8e`; every downloaded asset matched `SHA256SUMS.txt` (installer `da9b755b…` 11,931,901 bytes, portable ZIP `f7445a3b…` 6,296,971 bytes containing `lekhok-desktop.exe` 18,344,448 bytes, APK `7b31df8c…` 20,099,675 bytes, standalone EXE `f5c3a9a1…` 18,344,448 bytes); standalone EXE `--build-info` reports `0.1.29-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; both repos remain public with Issues enabled.
- [ ] Live UI/API checks (immediate popup spinner/re-anchor/cancel, real Google Cloud Translation Basic v2/Advanced v3 credentials, Settings credential dialogs), installed public-artifact/clean-profile checks and five-device `FullCorpusInstrumentedTest` remain pending; no workflow **Verified**.

## 2026-12-19 - v0.1.29-preview release prep

- [x] Feature commits merged on public `main` (PR #108 squash `7ae80a6`; docs PR #109 `2f9caf1`); hosted CI runs green; both `rjruet/compilot` and `rjruet/compilot-release` remain public with Issues enabled.
- [x] `node scripts/verify-version.mjs v0.1.29-preview` PASS (`version=0.1.29-preview`, `version_code=129`) across core/desktop/Android/tauri/package versions and lockfiles; Android native core rebuilt 3 ABIs (`-SkipBindings`) + `android/core-artifacts.json` synced (core 0.1.29-preview) + core sync PASS; release notes `docs/release-notes/0.1.29-preview.md` written.
- [x] Full local gate: core **195 passed / 2 ignored**; `predict_bench` 640 calls p50 **0.1466 ms** / p95 **0.1959 ms** / mean **0.1305 ms**; bench **10 + 1 assistant tests**, `bench --check` PASS (175 samples, p50 0.002 / p95 0.004 / p99 0.009 ms; typos/grammar 100%, LID 99.1%); `langpacks` PASS (20 packs/60 cases/100%); `ablation` PASS (0.0 delta); desktop Rust **175 passed / 5 ignored**; npm build + **86 tests**; caret **23 / 2 ignored**; FFI **12 / 1 ignored + 2**; Windows IME **23** + release DLL; mobile core **157**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL** + privacy guard PASS; contrast **174 pairs, 0 below, 12 manual review PASS**; fmt PASS.
- [ ] Live UI/API checks (immediate popup spinner/re-anchor/cancel, real Google Cloud Translation Basic v2/Advanced v3 credentials, Settings credential dialogs), installed public-artifact/clean-profile checks and five-device Android instrumented rerun for `v0.1.29-preview` remain pending; no workflow **Verified**.

## 2026-12-18 - Immediate meaning popup and optional Google Cloud Translation fallback

- [x] External meaning popup opens immediately with a loading frame/spinner before selection capture or network: pre-created `meaning-popup` + cursor anchor, background `assist::read_meaning_surface`, re-anchor to captured selection/caret, popup/lookup generations and foreground watcher cancellation; editor popup shows inline spinner before `dictionary_lookup` and cancels on hide/typing/Esc/new shortcut; reduced-motion spinner styling in both popups.
- [x] Lookup order local `.lekhokdict` pack -> synced shared side dictionary cache -> optional Google Cloud Translation -> existing AI source (`assistAiSource` local `.lekhokmodel` or configured cloud AI); privacy/field/site/app/secret gates and incognito before network; Google failures silently fall through, final error only when every stage fails; `google_translate` source badge/body in both popups.
- [x] `desktop/src-tauri/src/google_translate.rs`: Basic v2 API key in Windows Credential Manager service `app.lekhok.desktop.translate` via `x-goog-api-key` header/fixed URL; Advanced v3 service-account JSON validation, DPAPI-protected minimal credential file, fixed token URL RS256 JWT exchange with `cloud-translation` scope, memory-only bounded token cache cleared on save/remove, fixed v3 `translateText` endpoint + Bearer header; target language English for Bengali script else Bengali; sanitized errors/no logging/no URL secrets.
- [x] Desktop settings fields/defaults (`google_translate_enabled=false`, `google_translate_edition=basic`, `google_translate_project_id`), normalization/migration, backup snapshot/merge and portable sync only non-secret fields; Settings -> Google Cloud Translation panel with toggle, edition selector, Basic key save/remove, Advanced project ID + service-account import/remove, masked statuses and privacy notes; commands registered; key/private key/tokens excluded from settings, backups and sync.
- [x] Tests: desktop Rust **175 passed / 5 ignored** (+11: 8 `google_translate` mock-HTTP/JWT/validation/target-language tests, 3 settings/backup/lookup-order tests); npm build + **86 tests** (+6 static `google-translate.test.mjs` tests); core **195 passed / 2 ignored**; `predict_bench` 640 calls p50 **0.1853 ms** / p95 **0.3989 ms** / mean **0.1970 ms**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 0.003 / p95 0.005 / p99 0.011 ms; typos/grammar 100%, LID 99.1%); `langpacks` PASS (20 packs/60 cases/100%); `ablation` PASS (0.0 delta); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; mobile core **157 passed**; caret **23 passed / 2 ignored**; Android **29 JVM tests** (forced rerun) + debug APK **BUILD SUCCESSFUL** + privacy guard PASS; contrast **174 pairs, 0 below threshold, 12 manual review PASS**; format/version/Android core sync PASS.
- [x] Local desktop test rerun note: default temp folder had a pre-existing file lock affecting two unrelated `ai_profiles` temp-file tests on the first run; rerun with `TEMP`/`TMP` set to the approved `C:\Users\rj_ru\AppData\Local\Temp\opencode` passed 175/5. No production code changed for that environment artifact.
- [x] PR #108 squash-merged to `main` as `7ae80a6`; hosted CI runs **50354356803** and **50354408970** passed core, bench, desktop, caret, FFI, Windows IME, Android and Android core sync (Desktop installer skipped on non-`main`).
- [ ] Live UI/API checks remain pending: real shortcut loading spinner/re-anchor/cancel in editor and named apps, Basic v2 and Advanced v3 calls with real Google Cloud credentials/quotas/error paths, Settings credential save/import/remove through real dialogs, installed public artifact; no workflow **Verified** and no new release cut (current public release remains `v0.1.28-preview`).

## 2026-12-18 - v0.1.28-preview release prep

- [x] Combined Slice A/B/C commits merged on public `main` (`548d729`, `a21aafd`, `101a3d2`); all hosted CI runs green; both `rjruet/compilot` and `rjruet/compilot-release` remain public with Issues enabled.
- [x] `node scripts/verify-version.mjs v0.1.28-preview` PASS (`version=0.1.28-preview`, `version_code=128`) across core/desktop/Android/tauri/package versions and lockfiles; Android native core rebuilt 3 ABIs (`-SkipBindings`) + `android/core-artifacts.json` synced (core 0.1.28-preview) + core sync PASS; release notes `docs/release-notes/0.1.28-preview.md` written.
- [x] Full local gate: core **195 passed / 2 ignored**; `predict_bench` 640 calls p50 **0.1400 ms** / p95 **0.1736 ms** / mean **0.1198 ms**; bench **10 + 1 assistant tests**, `bench --check` PASS (175 samples, p50 0.002 / p95 0.004 / p99 0.007 ms; typos/grammar 100%, LID 99.1%); `langpacks` PASS (20 packs, 60 cases, 100% accuracy/coverage); `ablation` PASS (0.0 delta); desktop Rust **164 passed / 5 ignored**; npm build + **80 tests**; caret **23 / 2 ignored**; FFI **12 / 1 ignored + 2**; Windows IME **23** + release DLL; mobile core **157**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL** + privacy guard PASS; contrast **174 pairs, 0 below, 12 manual review PASS**; fmt PASS.
- [x] Shared side dictionary release `shared-dictionary-2026.12.18` published in public `rjruet/compilot-release`; downloaded asset verified `14ca7e8c827b42101b59abfbc5c3973e2813a14169b0a6aa4c2bc8a2628c7050` / 4,802 bytes against pinned catalog.
- [x] Public `v0.1.28-preview` release run **50338002195** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.28-preview as a pre-release (2026-12-18T16:32:27Z) from commit `4260496`; every downloaded asset matched `SHA256SUMS.txt` (installer `31271b6f…` 11,819,399 bytes, portable ZIP `7427b62e…` 6,153,202 bytes containing `lekhok-desktop.exe` 17,982,464 bytes, APK `c8cb956d…` 20,099,675 bytes, standalone EXE `3cb09618…` 17,982,464 bytes); standalone EXE `--build-info` reports `0.1.28-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; both repos remain public with Issues enabled.
- [ ] Live named-app/browser UI checks (frozen pending ghost, anchored chips across DPI/multi-monitor, selection+clipboard copy/restore, shared sync, suggestion export/review, live Gemini), installed public-artifact/clean-profile checks for `v0.1.28-preview` remain pending; no workflow **Verified**.

## 2026-12-18 - System-wide shared dictionary meanings and side-dictionary sync (Slice C)

- [x] `assist.rs` selection capture: metadata privacy gate first, then UIA selection, then explicit shortcut bounded clipboard copy with exact restore (`capture_clipboard`/`restore_clipboard`, `send_ctrl_c`), then caret word; no background reads/logging/persistence.
- [x] Explicit meaning lookup no longer gated by suggestion app-enable/disable settings; privacy block list, sensitive field/site rules, secrets and incognito remain enforced.
- [x] `main.rs`: lookup order installed offline pack → synced shared side dictionary cache → optional explicit AI fallback; `DefinitionResult.source` adds `shared`; editor/external popups badge **Shared dictionary**.
- [x] `dictionary.rs`: separate shared cache file `shared-dictionary.lekhokdict`, pinned `SHARED_CATALOG` entry `lekhok-shared-side` `2026.12.18` from public `rjruet/compilot-release` release `shared-dictionary-2026.12.18` (`lekhok-shared-side-2026.12.18.lekhokdict`, 4,802 bytes, SHA-256 `14ca7e8c827b42101b59abfbc5c3973e2813a14169b0a6aa4c2bc8a2628c7050`), HTTPS exact-size/SHA-256 verified sync, separate lookup without touching primary pack.
- [x] Settings → Offline Dictionary shared side dictionary status/Sync/progress/release link and pending suggestions review list/Export JSON/Clear; editor review form + external two-step review; explicit **Suggest to shared dictionary** only, sanitized/bounded local pending queue excluding field text/links/emails/secrets; no auto upload.
- [x] Tests: desktop Rust **164 passed / 5 ignored** (+4), npm build + **80 tests** (+2 static), core unchanged **195 / 2 ignored**, fmt PASS.
- [ ] Live installed-app selection/clipboard copy-restore checks, real shared-dictionary sync/overlap/multi-monitor UI checks, exported suggestion review, and installed public-artifact checks remain pending; no workflow **Verified**.

## 2026-12-18 - Stable local-first ghost and anchored typo/grammar chips (Slice B)

- [x] `assist.rs`: pending AI no longer paints streamed partials/placeholders; current local ghost/chips stay frozen until a validated final answer. Removed `paint_partial`/`update_ai_draft`/`merge_ai_draft`/`should_paint_ai_partial`/`ai_draft`; final-only secondary slot.
- [x] `assist.rs`: `GhostPhase` state machine (`idle`, `local-resolving`, `local-shown`, `ai-pending`, `ai-ready`, `accepted`, `dismissed`) + metadata-only `ghost_phase` diagnostics; stale drop by generation/context/fingerprint; cancellation checked; 16-entry session-only in-memory ghost cache, never persisted.
- [x] `desktop/src/main.ts`: editor chips centered above DOM Range span rect, clamped to wrap, lane-stacked for neighbors; ghost/chips frozen while AI correction request pending for the same text (typing leaves the freeze immediately).
- [x] `assist.rs` + `desktop/web/assist.html`: external chips from word-expanded char spans + UIA TextRange `GetBoundingRectangles` (unioned), physical/DPI conversion, per-monitor work-area clamp, lane stacking, caret/ghost fallback; separate anchored overlay chips layer with active highlight; no screenshot/OCR/background capture.
- [x] Tests: desktop Rust **160 passed / 5 ignored** (+3), npm build + **78 tests** (+1 static), core unchanged **195 / 2 ignored**, fmt PASS.
- [ ] Live named-app/browser checks of frozen pending ghost, anchored external chips across DPI/multi-monitor, and installed public-artifact checks remain pending; no workflow **Verified**.

## 2026-12-18 - Google AI Studio (Gemini) model discovery and reliable AI connectivity (Slice A)

- [x] `core/src/ai.rs`: Google model discovery uses `GET /v1beta/models` with `x-goog-api-key` header auth (no URL key), requires a key, parses `models[]`, strips `models/` prefixes, filters `generateContent`, and groups known flash free / pro paid / unknown left unknown.
- [x] `desktop/src/main.ts` + `desktop/web/index.html`: preset/format labels **Google AI Studio (Gemini)**, model picker groups **Free tier available / Paid / Pricing unknown — check Google AI Studio**, calm Test/Find models statuses (`Connecting…`, `Looking…`, `Last failed: …`, `Retry`).
- [x] Retry classification in `core/src/ai.rs`: transient transport/408/429/5xx retried up to 3 attempts with backoff/jitter/`Retry-After` (1–5 s clamp), auth 401/403 `Auth` no retry, 400/404/422 `Request` no retry, response/parse errors separate; streaming retries only before output.
- [x] Tests: core **195 passed / 2 ignored** (+3), desktop Rust **157 passed / 5 ignored**, npm build + **77 tests** (+4 static `ai-provider.test.mjs`), mobile core **157 passed**, bench `--check` PASS (175 samples; p50 0.004 / p95 0.008 / p99 0.019 ms), fmt PASS.
- [ ] Live authenticated Google AI Studio model-list/inference check, installed UI check, and clean-profile artifact check remain pending; no workflow **Verified**.

## 2026-12-18 - v0.1.27-preview release prep

- [x] Feature commit `a297d7f` on public `main`; CI run **50319706247** succeeded all jobs including main installer embedded OAuth build-info verification; `rjruet/compilot` and `rjruet/compilot-release` remain public with Issues enabled.
- [x] `node scripts/verify-version.mjs v0.1.27-preview` PASS (`version=0.1.27-preview`, `version_code=127`) across core/desktop/Android/tauri/package versions and lockfiles; Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced (core 0.1.27-preview) + core sync PASS; release notes `docs/release-notes/0.1.27-preview.md` written.
- [x] Post-bump reruns: core **189 passed / 2 ignored**; desktop **157 passed / 5 ignored**; npm build + **73 tests**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL**; version verifier + Android core sync PASS; fmt PASS.
- [x] Public `v0.1.27-preview` release run **50322330542** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.27-preview as a pre-release (2026-12-18T15:10:34Z) from commit `2fe2d84`; every downloaded asset matched `SHA256SUMS.txt` (installer `c1aa0f72…` 11,778,374 bytes, portable ZIP `a9a7fdfc…` 6,092,327 bytes containing `lekhok-desktop.exe` 17,794,048 bytes, APK `b39a8a76…` 20,099,675 bytes, standalone EXE `50740f6a…` 17,794,048 bytes); standalone EXE `--build-info` reports `0.1.27-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; both repos remain public.
- [ ] Live authenticated GitHub token save/test/report/fetch, popup Report click-through, wrong-permission/error checks, and installed public-artifact/clean-profile checks for `v0.1.27-preview` remain pending; no workflow Verified.

## 2026-12-18 - GitHub issue management

- [x] Repositories: `rjruet/compilot` is public; `rjruet/compilot-release` is public with Issues enabled (verified).
- [x] Collection: `DesktopIssue` stable IDs, in-memory + persisted JSONL merge/dedup with legacy migration, 200 ring, `lekhok-issue-reports.json` sent map, Clear removes both.
- [x] Popup: `issue-toast.html` Fix / Report / Close (updates hide Report), busy hold, inline Reporting/Sent #number/error states; `issue_toast_busy`.
- [x] GitHub API/token: fine-grained token save/status/remove/test in Windows Credential Manager (`app.lekhok.desktop.github`/`github-token`); direct `compilot-release` create issue with metadata-only scrubbed payload, marker duplicate search, Sent tracking on success, error mapping; list open/closed repo issues excluding PRs; `github_issue_open` validated URL.
- [x] Menu cleanup: removed preview/consent/prefilled-browser UI and `issue_report_preview`/`issue_report_open`/`desktop_persisted_issues`/`desktop_issues`; added compact connection/local/GitHub issue sections.
- [x] Tests/gate: desktop Rust **157 passed / 5 ignored** (+3); npm build + **73 tests** (+1 static suite); core **189 / 2 ignored**; mobile **157**; `predict_bench` 640 calls p50 **0.1430 ms** / p95 **0.1861 ms** / mean **0.1249 ms**; bench PASS (175 samples, p50 0.002 / p95 0.004 / p99 0.008 ms; typos/grammar 100%, LID 99.1%; 10 + 1 assistant tests); FFI **12 / 1 ignored + 2**; Windows IME **23** + release DLL; caret **23 / 2 ignored**; Android **29 JVM** + debug APK + privacy/core-sync PASS; contrast **174 pairs, 0 below, 12 manual review PASS**; fmt PASS.
- [ ] Live authenticated GitHub token save/test/report/fetch against `rjruet/compilot-release`, real popup Report click-through, wrong-permission/error checks, installed public-artifact/clean-profile checks; no workflow **Verified**.

## 2026-12-18 - v0.1.26-preview release prep

- [x] PR #98 merged (`99d3c4d`, simplified Sync settings UI); `node scripts/verify-version.mjs v0.1.26-preview` PASS (`version=0.1.26-preview`, `version_code=126`) across core/desktop/Android/tauri/package versions and lockfiles; Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced (core 0.1.26-preview) + core sync PASS; release notes `docs/release-notes/0.1.26-preview.md` written.
- [x] Post-bump reruns: core **189 passed / 2 ignored**; desktop **154 passed / 5 ignored**; npm build + **72 tests**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL**; version verifier + Android core sync PASS; fmt PASS.
- [x] Hosted CI main push runs **50304604603** (`99d3c4d`) and **50305505554** (`533d8b0`) succeeded including main installer OAuth build-info verification.
- [x] Public `v0.1.26-preview` release run **50305531709** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.26-preview as a pre-release (2026-12-18T13:36:28Z) from commit `533d8b0`; every downloaded asset matched `SHA256SUMS.txt` (installer `f9dd5e27…` 11,760,328 bytes, portable ZIP `a0128ff1…` 6,028,901 bytes containing `lekhok-desktop.exe` 17,559,552 bytes, APK `7be83077…` 20,099,675 bytes, standalone EXE `1ef7cd55…` 17,559,552 bytes); standalone EXE `--build-info` reports `0.1.26-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`.
- [ ] Live installed cleaned Sync UI click-through, Disconnect/reconnect account switch, published-preview built-in Google sign-in/own-Gmail folder, two-device merge/conflict, and installed public-artifact/clean-profile checks for `v0.1.26-preview` remain pending; no workflow Verified.

## 2026-12-18 - Simplified Sync settings UI

- [x] `desktop/web/index.html`: removed Google OAuth client ID/secret override fields, built-in OAuth explanation, and redundant Connect Google Drive / Upload this device now / Merge from Drive buttons from Sync → Advanced; retained passphrase/keep-in-memory/lock/passphrase+DPAPI status, Auto-sync while unlocked, shared folder identity, and Disconnect Google Drive.
- [x] `desktop/src/main.ts`: removed references/handlers for deleted controls; Sync invokes `drive_connect` with blank `clientId: ""` / `clientSecret: null` (built-in client, clears legacy saved override); Disconnect/passphrase/confirmation/auto-sync preserved; `desktop/web/main.js` regenerated.
- [x] Backend preserved: settings keys (`drive_client_id`, `drive_auto_sync`), commands (`drive_connect`, `drive_disconnect`, `drive_sync_now`, `drive_confirm_folder`, `drive_check_folder`, `drive_backup`, `drive_restore`), built-in OAuth resolver and build-time env overrides unchanged; no secret handling or sync-data change.
- [x] Tests/gate: static layout/backup/OAuth tests updated; desktop Rust **154 passed / 5 ignored**; npm build + **72 tests**; core **189 passed / 2 ignored**; mobile **157 passed**; `predict_bench` 640 calls p50 **0.1462 ms** / p95 **0.2412 ms** / mean **0.1374 ms**; bench `--check` PASS (175 samples, p50 0.002 / p95 0.004 / p99 0.009 ms; typos/grammar 100%, LID 99.1%; bench 10 + 1 assistant tests); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL** + privacy/core-sync PASS; contrast audit **174 pairs, 0 below threshold, 12 manual review PASS**; fmt PASS; docs updated.
- [ ] Live installed UI click-through of cleaned Sync Advanced, Disconnect/reconnect account switch, published-preview built-in Google sign-in, two-device merge/conflict, and installed public-artifact/clean-profile checks; no workflow **Verified**.

## 2026-12-18 - v0.1.25-preview release prep

- [x] PR #95 merged (`adb413d`, built-in Google OAuth desktop client defaults for Sync); `node scripts/verify-version.mjs v0.1.25-preview` PASS (`version=0.1.25-preview`, `version_code=125`) across core/desktop/Android/tauri/package versions and lockfiles; Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced (core 0.1.25-preview) + core sync PASS; release notes `docs/release-notes/0.1.25-preview.md` written.
- [x] Post-bump reruns: core **189 passed / 2 ignored**; desktop **154 passed / 5 ignored**; npm build + **72 tests**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL**; version verifier + Android core sync PASS; fmt PASS. Main push CI run **50296531018** (`adb413d`) succeeded all jobs, including the main installer build with real repo var/secret and embedded `google_oauth_client=builtin` / `google_oauth_client_secret=embedded` build-info verification.
- [x] Public `v0.1.25-preview` release run **50297598677** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.25-preview as a pre-release (2026-12-18T12:51:12Z) from commit `7baa0c7`; every downloaded asset matched `SHA256SUMS.txt` (installer `8098e792…` 11,758,940 bytes, portable ZIP `07e9adb6…` 6,026,510 bytes containing `lekhok-desktop.exe` 17,552,896 bytes, APK `ddad0243…` 20,099,675 bytes, standalone EXE `ce1e17e5…` 17,552,896 bytes); standalone EXE `--build-info` reports `0.1.25-preview`/`gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`.
- [ ] Live built-in Google sign-in/consent with the published preview, own-Gmail visible folder inspection, two-device merge/ETag conflict, custom override check, wrong-passphrase failure, and installed public-artifact/clean-profile checks for `v0.1.25-preview` remain pending; no workflow Verified.

## 2026-12-18 - Built-in Google OAuth desktop client defaults for Sync

- [x] `backup.rs`: public `lekhok-sync` desktop client ID default (`DEFAULT_GOOGLE_CLIENT_ID`), build-time `LEKHOK_GOOGLE_CLIENT_ID` override + `LEKHOK_GOOGLE_CLIENT_SECRET` presence, pure resolver/override/binding logic, user override secret stored in Credential Manager bound to its client ID only after successful sign-in, custom client never borrows built-in secret, built-in secret never written to settings/Credential Manager/backups/sync/logs; `build.rs` `rerun-if-env-changed` and generated `OUT_DIR` file with no secret printing.
- [x] Workflows/config/docs: CI desktop tests + main installer and release Windows build receive `vars.LEKHOK_GOOGLE_CLIENT_ID` / `secrets.LEKHOK_GOOGLE_CLIENT_SECRET`; CI/main installer and release `--build-info` verification require `google_oauth_client=builtin` and `google_oauth_client_secret=embedded`; `.gitignore` excludes `client_secret_*.json`; `docs/release-setup.md`, `docs/architecture.md`, README updated.
- [x] UI flow: Sync page explains built-in client + own Gmail sign-in and optional Advanced override; blank fields use built-in client; clicking Sync opens browser sign-in; missing passphrase opens/focuses Advanced field before confirmation/Sync/Merge from Drive; folder confirmation, per-account Drive folder isolation, portable-data exclusions and existing IDs preserved.
- [x] Tests/gate: desktop Rust **154 passed / 5 ignored** (+4); npm build + **72 tests** (+4 static `builtin-google-oauth.test.mjs`); local debug `--build-info` with injected non-real build secret reported `google_oauth_client=builtin` / `google_oauth_client_secret=embedded`, no value; core **189 passed / 2 ignored**; mobile **157 passed**; `predict_bench` 640 calls p50 **0.1436 ms** / p95 **0.1774 ms** / mean **0.1229 ms**; bench `--check` PASS (175 samples, p50 0.002 / p95 0.004 / p99 0.008 ms; typos/grammar 100%, LID 99.1%; bench 10 + 1 assistant tests); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL** + privacy/core-sync PASS; contrast audit **174 pairs, 0 below threshold, 12 manual review PASS**; fmt PASS.
- [ ] Live checks in named/public apps: real published-preview Google sign-in/consent with the embedded built-in client (real GitHub secret injected), own-Gmail Drive folder inspection, two-device merge/ETag conflict, wrong-passphrase failure, custom override/no-borrowing auth check, Sync/Backup layout and installed public-artifact/clean-profile check; no workflow **Verified**.

## 2026-12-18 - v0.1.24-preview release prep

- [x] PR #92 merged (`f2fa3a9`, shared `app.lekhok.desktop` Drive sync + Sync/Backup UI); `node scripts/verify-version.mjs v0.1.24-preview` PASS (`version=0.1.24-preview`, `version_code=124`) across core/desktop/Android/tauri/package versions and lockfiles; Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced (core 0.1.24-preview) + core sync PASS; release notes `docs/release-notes/0.1.24-preview.md` written.
- [x] Post-bump reruns: core **189 passed / 2 ignored**; desktop **150 passed / 5 ignored**; npm build + **68 tests**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL**; version verifier + Android core sync PASS.
- [x] Public `v0.1.24-preview` release run **50283364845** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.24-preview as a pre-release (2026-12-18T11:18:24Z) from commit `fab2ad6`; every downloaded asset matched `SHA256SUMS.txt` (installer `ec83d3ad…` 11,735,612 bytes, portable ZIP `0fba312a…` 5,992,809 bytes containing `lekhok-desktop.exe`, APK `c3f789b2…` 20,099,675 bytes, standalone EXE `ca5f3c91…` 17,502,720 bytes); standalone EXE `--build-info` `0.1.24-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`.
- [ ] Live OAuth/shared-folder/two-device/conflict UI checks and installed public-artifact/clean-profile checks for `v0.1.24-preview` remain pending; no workflow Verified.

## 2026-12-18 - Phase 4 shared app.lekhok.desktop Drive sync and Sync/Backup UI

- [x] `drive_sync.rs`: visible `drive.file` scope, `ROOT_FOLDER_NAME = app.lekhok.desktop`, one shared `SHARED_FILE_NAME = lekhok-sync.lekbackup` per Google account; root/file `appProperties` verification; duplicate/missing/changed folder and changed-account fail-closed; no per-device folders/files.
- [x] Deterministic auto-merge: `SyncSnapshot` v4 HLC per-field LWW, per-app grant/style tombstones, additive dictionary metadata, learned-data union (forgotten wins, max counts, correction tie-break), `merge_snapshots` commutative/idempotent/order-independent; Drive `If-Match` ETag upload with 409/412 re-fetch/re-merge retry up to 3 attempts; duplicate shared files merged and canonical updated.
- [x] Portable payload: settings/permissions/styles/learned profile/non-secret AI endpoint config/dictionary metadata; machine-local settings (startup, proxy, GPU), AI key/hint/enabled/session/counters, OAuth tokens/secret, logs/diagnostics, caches, binaries excluded; DPAPI local profile unchanged.
- [x] Commands/flow: `drive_connect` (PKCE `drive.file` browser sign-in + prepare visible folder + legacy hidden backup read), `drive_confirm_folder` (per-device shared-folder confirmation), `drive_check_folder`, `drive_sync_now`, `drive_backup`, `drive_restore`, `drive_disconnect`, `open_google_api_disclosure`; auto-sync 60 s off by default only when connected + confirmed + unlocked; no typing-path network.
- [x] Sync/Backup UI split per screenshots: Sync (Google Drive logo row + Sync + Google API Disclosure + shared-folder explanation + folder confirmation consent/Confirm & Sync/Check folder + advanced preserved IDs), Backup (Manual backup/Data backup/Backup + Restore/Data restore/Restore + storage warning + passphrase), local `.lekbackup` now includes AI config/dictionary metadata, legacy Phase 2 import preserved.
- [x] Tests: desktop Rust **150 passed / 5 ignored** (+10: clocks/tombstones, deterministic/commutative/idempotent merge, 3-device order independence, dictionary additive metadata, encrypted snapshot round-trip, state persistence, profile merge); npm build + **68 tests** (+6 static `phase4-shared-drive-sync.test.mjs`); contrast audit **174 pairs, 0 below threshold, 12 manual review PASS**.
- [x] Full local gate: core **189 passed / 2 ignored**; mobile **157 passed**; `predict_bench` 640 calls p50 0.1459 ms / p95 0.2101 ms / mean 0.1322 ms; bench `--check` PASS (175 samples, p50 0.002 / p95 0.005 / p99 0.013 ms; typos/grammar 100%, LID 99.1%); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL** + privacy/core-sync PASS; fmt PASS.
- [ ] Live UI checks: real Google OAuth `drive.file` consent, visible `app.lekhok.desktop/lekhok-sync.lekbackup` inspection, two-device auto-merge and ETag conflict, wrong-passphrase failure, folder repair, Sync/Backup layout and file dialogs, installed public-artifact check; no workflow **Verified**.

## 2026-12-18 - v0.1.23-preview release prep

- [x] PR #89 merged (`0112b07`, opt-in metadata-only GitHub issue reporting); `node scripts/verify-version.mjs v0.1.23-preview` PASS (`version=0.1.23-preview`, `version_code=123`) across core/desktop/Android/tauri/package versions and lockfiles; Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced (core 0.1.23-preview) + core sync PASS; release notes `docs/release-notes/0.1.23-preview.md` written.
- [x] Post-bump reruns: core **189 passed / 2 ignored**; desktop **140 passed / 5 ignored**; npm build + **62 tests**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL**; version verifier + Android core sync PASS.
- [x] Public `v0.1.23-preview` release run **50265608928** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.23-preview as a pre-release (2026-12-18T09:30:31Z) from commit `c173ea3`; every downloaded asset matched `SHA256SUMS.txt` (installer `914f8cb1…` 11,619,944 bytes, portable ZIP `1ba25e5b…` 5,815,385 bytes containing `lekhok-desktop.exe`, APK `8f2e0444…` 20,099,675 bytes, standalone EXE `4799cae4…` 16,928,768 bytes); standalone EXE `--build-info` `0.1.23-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`.
- [ ] Live issue-report preview/consent/open-prefilled-GitHub/cancel UI check, and installed public-artifact/clean-profile checks for `v0.1.23-preview` remain pending; no workflow Verified.

## 2026-12-18 - Phase 3 opt-in metadata-only GitHub issue reporting

- [x] `issue_report.rs`: fixed public destination `https://github.com/rjruet/compilot/issues/new`; local-only builder with app version, OS/architecture, build profile, six boolean feature flags and five newest deduplicated issue metadata entries; no HTTP client, token, logging, automatic build/send or telemetry; **6 unit tests** cover scrubbing (URLs/emails/paths/tokens/cards/control chars), bounds (5 entries, body/URL limits), environment/flags, fingerprint stability/change, URL encoding and UTC formatting.
- [x] Scrubber redacts URLs, emails, Windows/POSIX paths, long tokens/keys, 13+ digit runs and control characters; app ids restricted; message/title/body/URL bounded; fingerprint is SHA-256 of exact title+body.
- [x] Tauri commands: `issue_report_preview` gathers local metadata; `issue_report_open(fingerprint, confirmed)` rejects unconfirmed clicks or changed previews and opens the prefilled HTTPS issue URL through the HTTPS-only `backup::open_external_url`; both registered. Nothing is posted or stored; no startup/timer/typing network call.
- [x] Settings -> Issues panel: `issueReportSection`, Preview metadata report button, full destination/title/body preview, explicit consent checkbox, disabled-until-confirmed Open GitHub issue button, status text and stale-preview/clear handling; static tests in `phase3-issue-report.test.mjs`; npm build + **62 tests**; contrast audit **174 pairs, 0 below threshold, 12 manual review PASS**.
- [x] Local gate: desktop Rust **140 passed / 5 ignored** (+6 issue-report tests); core **189 passed / 2 ignored**; mobile **157 passed** (`--no-default-features`); `predict_bench` 640 calls p50 0.1457 ms / p95 0.2248 ms / mean 0.1351 ms; bench `--check` PASS (175 samples, p50 0.002 / p95 0.004 / p99 0.013 ms; typos/grammar 100%, LID 99.1%); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL** + privacy/core-sync PASS; fmt PASS.
- [ ] Live UI check: preview -> consent -> open prefilled GitHub issue composer in the default browser, verify URL contents and cancel without submitting, verify changed/cleared preview invalidation and disabled states; installed public-artifact check and Android reporting parity pending; no workflow **Verified**.

## 2026-12-18 - v0.1.22-preview release prep

- [x] PR #86 merged (`8524223`, DPAPI profile protection + encrypted Google Drive backup/sync); `node scripts/verify-version.mjs v0.1.22-preview` PASS (`version=0.1.22-preview`, `version_code=122`) across core/desktop/Android/tauri/package versions and lockfiles; Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced (core 0.1.22-preview) + core sync PASS; release notes `docs/release-notes/0.1.22-preview.md` written.
- [x] Post-bump reruns: core **189 passed / 2 ignored**; desktop **134 passed / 5 ignored**; npm build + **59 tests**; Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL**; version verifier + Android core sync PASS.
- [x] Public `v0.1.22-preview` release run **50259433103** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.22-preview as a pre-release (2026-12-18T08:51:23Z) from commit `0a935e1`; every downloaded asset matched `SHA256SUMS.txt` (installer `1ac4f59f…` 11,589,325 bytes, portable ZIP `7f21ebb9…` 5,773,032 bytes containing `lekhok-desktop.exe`, APK `163854da…` 20,099,675 bytes, standalone EXE `86a70027…` 16,812,544 bytes); standalone EXE `--build-info` `0.1.22-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`.
- [ ] Live Google OAuth/Drive backup/restore UI, local `.lekbackup` dialog export/import, real-profile DPAPI migration, auto-sync after unlock and installed public-artifact/clean-profile checks for `v0.1.22-preview` remain pending; no workflow Verified.

## 2026-12-18 - Phase 2 DPAPI profile protection and encrypted Google Drive backup

- [x] Core `ProfileCipher` + `Engine::with_profile_cipher`: encrypted atomic profile saves, plaintext migration on first load/save, and refusal to overwrite an unreadable encrypted profile; core **189 passed / 2 ignored** (+2), mobile **157 passed** (`--no-default-features`).
- [x] Desktop Windows DPAPI `DpapiProfileCipher` (`CryptProtectData`/`CryptUnprotectData`, `LEKHOKENC1`) wired into startup and clean-learned-words engines; DPAPI round-trip unit test passed.
- [x] Encrypted backup envelope: Argon2id (19 MiB, t=2, p=1) + AES-256-GCM with passphrase minimum 8, `plain_sha256` check, tamper/wrong-passphrase tests; zeroization not claimed (strings in memory only while kept).
- [x] Local `.lekbackup` export/import with bounded read, conservative profile merge (forgotten words win; max counts), validated settings snapshot whitelist and restore; unit tests prove snapshot excludes Drive id/auto-sync/proxy/auto-update/startup/GPU options and restore ignores invalid/unknown keys.
- [x] Google Drive OAuth PKCE/S256 loopback + `drive.appdata` only, Credential Manager refresh token and optional client secret, hidden `appDataFolder` upload/download, disconnect/revoke; URL/loopback/client-secret encoding tests passed. Live Google sign-in/upload/download not run.
- [x] Settings -> Backup & Sync panel (DPAPI/Drive/passphrase status, export/import, connect/disconnect, Back up now, Restore from Drive, Lock passphrase, opt-in auto-sync, keep-passphrase checkbox) wired in `main.ts` + static tests; npm build + **59 tests**; contrast audit **174 pairs, 0 below threshold, 12 manual review PASS**.
- [x] Auto-sync is off by default and only runs every 60 s with auto-sync on, Drive connected, session passphrase present and a changed canonical content hash; no network call on the typing path (`assist.rs` untouched by backup). Manual action and auto-sync share a sync lock.
- [x] Desktop Rust **134 passed / 5 ignored** (+13); core `predict_bench` 640 calls p50 0.1478 ms / p95 0.2266 ms / mean 0.1383 ms; bench `--check` PASS (175 samples, p50 0.002 / p95 0.004 / p99 0.012 ms; typos/grammar 100%, LID 99.1%); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret icon **23 passed / 2 ignored**; fmt PASS.
- [x] Android **29 JVM tests** + debug APK **BUILD SUCCESSFUL** + privacy PASS; Android native core rebuilt for 3 ABIs and `android/core-artifacts.json` synced (core 0.1.21-preview), `check-android-core-sync.mjs` PASS.
- [ ] Live UI checks: Google OAuth connect/disconnect with a real Google Cloud project, Drive backup/restore round-trip, local `.lekbackup` export/import through file dialogs, DPAPI migration of a real existing plaintext profile, auto-sync upload after unlock, locked-passphrase refusal, and passphrase lock/quit clearing; no workflow **Verified**.
- [ ] Installed public-artifact/clean-profile checks for v0.1.22-preview (after release), Android at-rest encryption/key rotation, and Phase 3 opt-in metadata-only GitHub issue reporting remain pending.

## 2026-12-18 - v0.1.21-preview release prep

- [x] PR #83 merged (`2d70e08`); `node scripts/verify-version.mjs v0.1.21-preview` PASS (`version=0.1.21-preview`, `version_code=121`) across core/desktop/Android/tauri/package versions and lockfiles; Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced (core 0.1.21-preview) + core sync PASS; release notes `docs/release-notes/0.1.21-preview.md` written. Hosted CI on PR #83 green (Core, Bench, Desktop, FFI, Windows IME, caret icon, Android core sync, Android debug APK).
- [x] Public `v0.1.21-preview` release run **50248726837** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.21-preview as a pre-release (2026-12-18T07:36:40Z) from commit `8048190`; every downloaded asset matched `SHA256SUMS.txt` (installer `b233187e…` 11,498,534 bytes, portable ZIP `5180b094…` 5,529,215 bytes containing `lekhok-desktop.exe`, APK `0bc35540…` 20,099,675 bytes, standalone EXE `1cf42dbb…` 16,118,272 bytes); standalone EXE `--build-info` `0.1.21-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`.
- [ ] Live named-app UI checks and installed public-artifact/clean-profile checks for `v0.1.21-preview` remain pending; no workflow Verified.

## 2026-12-18 - Phase 1 stability, external meanings, typo pipeline, autostart, themes and swatches

- [x] Surface/icon/ghost stability: foreground-root fallback, 900 ms icon grace, 700 ms ghost transient-miss grace, 2 px deadband, metadata-only icon state diagnostics; `desktop/src-tauri` **121 passed / 5 ignored**.
- [x] External selection meaning lookup: shared definition helper, non-activating `meaning-popup` overlay, Bengali/English sections, explicit AI Bengali explanation action, privacy/app gates, capability registration; static tests in `phase1-stability-ux.test.mjs` pass.
- [x] Typo unification: shared correction collector used by editor and external checks; dictionary typo offer in external automatic ghost; both dictionary toggles auto-enable only on explicit pack install/download.
- [x] Autostart/tray: quoted HKCU Run entry + `--minimized`, StartupApproved re-enable, verification/repair status, tray Settings/Show details/Pause-Resume items; startup quoting unit test passes.
- [x] Themes/ghost swatches: Midnight/Emerald/Sunrise across main/caret/meaning UI; contrast audit **174 pairs, 0 below threshold, 12 manual review PASS**; accessible color-circle dropdown with names; npm build + **53 tests** pass.
- [x] Diagnostics: persistent metadata-only issue ring (`lekhok-diagnostics.jsonl`, 200 entries) + diagnostics fields shown in Settings; no text/paths/URLs/keys.
- [x] Local gate: core 187/2 ignored, mobile 155, `predict_bench` p50 0.1480 ms / p95 0.2858 ms, bench PASS, FFI 12/1+2, Windows IME 23 + release DLL, caret 23/2, Android JVM 29 + debug APK + privacy/core-sync PASS, fmt PASS.
- [ ] Live named-app UI checks: WhatsApp/Chrome/Notepad external selection meaning overlay and Bengali rendering, icon/ghost stability ≥30 s, autostart sign-in/tray menu, all six themes/swatch visual check, installed artifact check; no workflow **Verified** yet.

## 2026-12-17 - v0.1.20-preview release prep

- [x] Release prep: PR #80 merged (`75e0e82`); `node scripts/verify-version.mjs v0.1.20-preview` PASS (`version=0.1.20-preview`, `version_code=120`) across core/desktop/Android/tauri/package versions and lockfiles; Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced (core 0.1.20-preview) + core sync PASS; release notes `docs/release-notes/0.1.20-preview.md` written. Hosted CI on PR #80 green (Core, Bench, Desktop, FFI, Windows IME, caret icon, Android core sync, Android debug APK).
- [x] Public `v0.1.20-preview` release run **49879477375** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.20-preview as a pre-release (2026-12-16T19:08:04Z) from commit `007a2cf`; every downloaded asset matched `SHA256SUMS.txt` (installer `af34bba8…` 11,456,263 bytes, portable ZIP `18763fd9…` 5,457,130 bytes containing `lekhok-desktop.exe`, APK `eb3a8ae7…` 20,099,675 bytes, standalone EXE `c71499c5…` 15,859,200 bytes); standalone EXE `--build-info` `0.1.20-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`.
- [ ] Installed public-artifact UI check and clean-profile install for `v0.1.20-preview` remain pending; live named-app UI checks of the new meaning shortcut/Learned Data/Developer card remain pending; no workflow Verified.

## 2026-12-17 - Meaning shortcut fixes, Learned Data menu and Developer card

- [x] Meaning shortcut: `DesktopSettings.meaning_shortcut` default ``Ctrl+Shift+` ``, empty-value migration, `MEANING_SHORTCUT` registration at startup/Save with collision checks and visible warnings, `desktop_shortcut_state` includes `meaning=`; desktop tests 120 passed / 5 ignored (`parse_meaning_shortcut`, migration, developer URLs, plus earlier shortcut tests).
- [x] Settings -> Keyboard shortcuts row `meaningShortcut` with recording/Reset/hint; Settings reloads saved settings on open; popup 250 ms shortcut debounce and 120 ms open-input guard; Esc/Close/typing still hide; explicit pack install/download turns meanings on while typo suggestions stay off (static tests in `dictionary-meaning.test.mjs`, `npm build` + 45 tests PASS).
- [x] Core learned-data validation/mutations: update/rename/remove words, update/remove phrases, update/remove corrections, clear words/phrases/corrections/all, sensitive/duplicate/count-zero validation, bucket rebuild, n-gram/phrase cleanup, forgotten guard, atomic save/reload; core **187 passed / 2 ignored** (`--all-targets`) and **155 passed** (`--no-default-features`).
- [x] Desktop learned-data commands/UI: snapshot (query/limit/summary/path/bytes), update/remove/forget/clear commands, 17th sidebar panel Learned Data with search, tabs, inline edit, single remove, selection + Select all shown / Remove selected, clear confirmations; main editor learned card refreshes.
- [x] About developer card: exact name/role/location/bio, visible fixed HTTPS website/GitHub/LinkedIn links, `open_developer_link` rejects unknown targets and only opens on click; settings search indexes it; no network or typing-path calls.
- [x] Full local gate: core 187/2 ignored + predict_bench 640 calls p50 0.3291 ms / p95 1.0000 ms / mean 0.4160 ms; bench `--check` PASS (175 samples, p50 0.002 ms / p95 0.005 ms / p99 0.012 ms; typos/grammar 100%, LID 99.1%, 20 domains), langpacks PASS 100%, ablation PASS 0.0; desktop 120 passed / 5 ignored; npm build + 45 tests; FFI 12 passed / 1 ignored + 2 conformance; Windows IME 23 passed + release DLL; caret icon 23 passed / 2 ignored; Android 29 JVM tests passed, debug APK BUILD SUCCESSFUL, 3-ABI core rebuild + sync PASS, privacy PASS; fmt PASS.
- [ ] Live named-app UI check of the meaning shortcut (select/caret lookup, popup stays open, Esc/typing closes, off message), Keyboard shortcuts recording/Reset, Learned Data edit/remove/clear live refresh, About link clicks and offline dictionary install auto-enable pending; installed public artifact check pending; no workflow is Verified.
- [ ] External-app selection popup (global shortcut outside the Lekhok window currently shows a clear info notice) remains unimplemented; >=500 EN/BN typo benchmark and Android instrumented rerun remain pending; plaintext profile encryption remains open.

## 2026-12-16 - v0.1.19-preview release prep

- [x] Release prep: PR #77 merged (`c9702cc`); version `0.1.19-preview` / `119` verified (`scripts/verify-version.mjs`); Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced + core sync PASS; release notes `docs/release-notes/0.1.19-preview.md` written.
- [x] Public `v0.1.19-preview` release run **49862637589** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.19-preview from commit `482e423`; every downloaded asset matched `SHA256SUMS.txt` (installer `b5b02ea1…` 11,425,191 bytes, portable ZIP `ae3792fb…` 5,430,532 bytes, APK `b9e05c28…` 20,099,671 bytes, standalone EXE `5ed8266d…` 15,742,464 bytes); standalone EXE `--build-info` `0.1.19-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; portable ZIP contains the standalone EXE.
- [ ] Installed public artifact UI check and clean-profile install for `v0.1.19-preview` remain pending; no workflow is Verified.

## 2026-12-16 - Offline Dictionary online pack catalog and verified download

- [x] Settings → Offline Dictionary lists **Available packs to download** from `dictionary_catalog` with `lekhok-open-bn-en` 2026.12.16 metadata, license/attribution/source/SHA-256, Installed/update badges, Download & install / Download update, Release page, progress bar/text, Refresh and `role="status"` status (`dictionary-meaning.test.mjs`, `settings-layout.test.mjs`).
- [x] Backend `dictionary_download_install`: single-flight guard, fixed pinned HTTPS URL, proxy-aware HTTP agent, 180 s timeout, 64 MB cap, progress events, exact byte + SHA-256 verification, temp cleanup, manifest id/version match, atomic install; unknown id and invalid catalog entry rejected; `dictionary_open_release` opens only the static catalog release URL (`dictionary.rs` catalog tests pass).
- [x] No network on typing path: catalog/download commands are explicit UI actions only; both offline dictionary toggles remain off by default; no user text sent.
- [x] Local gate: desktop Rust **117 passed / 5 ignored**; npm build + **42 tests** PASS; core **184 passed / 2 ignored** and **152 passed** (`--no-default-features`); bench PASS (175 samples; p95 0.005 ms; typos/grammar 100%; LID 99.1%); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android **29 JVM tests**, debug APK BUILD SUCCESSFUL, privacy/core-sync PASS; fmt PASS.
- [ ] Live named-app UI check (open Settings → Offline Dictionary → click Download & install → progress → Installed badge → meaning shortcut/typo chip) and installed public artifact check pending; no workflow Verified.
- [ ] ≥500 EN/BN typo benchmark and external-app meaning popup remain pending.

## 2026-12-16 - v0.1.18-preview release prep

- [x] Release prep: PR #74 merged (`3962479`); version `0.1.18-preview` / `118` verified (`scripts/verify-version.mjs`); Android native core rebuilt 3 ABIs + `android/core-artifacts.json` synced + core sync PASS; release notes `docs/release-notes/0.1.18-preview.md` written.
- [x] Public `v0.1.18-preview` release run **49855027120** succeeded and published https://github.com/rjruet/compilot-release/releases/tag/v0.1.18-preview from commit `84472c1`; every downloaded asset matched `SHA256SUMS.txt` (installer `39468daa…` 11,416,124 bytes, portable ZIP `ec4ba30e…` 5,419,389 bytes, APK `a4dca9e6…` 20,099,671 bytes, standalone EXE `44bb11ed…` 15,732,224 bytes); standalone EXE `--build-info` `0.1.18-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; portable ZIP contains the standalone EXE.
- [ ] Installed public artifact UI check and clean-profile install for `v0.1.18-preview` remain pending; no workflow is Verified.

## 2026-12-16 - Open offline EN↔BN dictionary pack built, verified and published

- [x] Reproducible pack builder `scripts/build-open-dictionary-pack.mjs`: pinned HTTPS sources + SHA-256 fail-closed cache/download; normalizes Kaikki Bengali/English, `bn-en-dictionary` 1.0.2, CC0 `wikidict-en`, wmkeyboard-data Bengali frequency/AOSP English/Banglish guard lists, then invokes `build-dictionary-pack.mjs`; `desktop/test/dictionary-pack-build.test.mjs` covers source pins, normalization helpers and tar/gzip parsing.
- [x] `scripts/build-dictionary-pack.mjs` accepts documented compound open-license expressions (incl. `Apache-2.0`) and longer license/source/attribution metadata; unknown license rejected (test passes).
- [x] Real pack built in local cache: id `lekhok-open-bn-en`, version `2026.12.16`, **79,993 entries** (40,748 bn / 39,245 en), **398,000 valid words**, **40,000 frequency rows**, 20,664,261 bytes, SHA-256 `e58f204c7510c8bc7019420fb998e32f898a814ad642f8f9b525765b32424cfe`; license/attribution/source fields present.
- [x] Core lexicon fixes required by the real pack: non-quadratic length-bucket index build (74,480 ms → 517 ms for 446,013 valid words), first-character preservation, frequency-ranked-only typo candidates, unranked guard words never targets; new tests in `core/src/lexicon.rs`; actual-pack core check: lookups 0.002–0.006 ms; `recieve`→`receive` 0.493 ms; `definately`→`definitely` 0.712 ms; Banglish `amar bangla` / `amar tumi kemon acho` / `ami tomake bhalobashi` produce no fixes.
- [x] Local gate: core **184 passed / 2 ignored** (`--all-targets`) and **152 passed** (`--no-default-features`); core `predict_bench` p50 0.1533 ms / p95 0.3531 ms / mean 0.1678 ms (640 calls, 210 non-empty); bench `--check` **PASS** (175 samples; p50 0.005 ms / p95 0.015 ms / p99 0.039 ms; typos/grammar 100%; LID 99.1%); desktop **115 passed / 5 ignored**; npm build + **41 tests** PASS; caret icon **23 passed / 2 ignored**; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL built (692,736 bytes); fmt PASS; Android privacy guard PASS; Android native core rebuilt all 3 ABIs and `android/core-artifacts.json` synced + sync PASS; Android **29 JVM tests passed** (rerun) and debug APK **BUILD SUCCESSFUL**.
- [x] Public data release published: https://github.com/rjruet/compilot-release/releases/tag/dictionary-2026.12.16 (pre-release, 2026-12-16T16:50:47Z; tag not `v*`, ignored by app updater); assets `lekhok-open-bn-en-2026.12.16.lekhokdict` (20,664,261 bytes) + `SHA256SUMS.txt` (107 bytes); downloaded public asset SHA-256 matches `SHA256SUMS.txt`.
- [ ] Installed-app UI check (download pack → Settings → Offline Dictionary → Install → meaning shortcut/typo chip in a real named app) not run; no workflow Verified.
- [ ] ≥500 EN/BN typo benchmark + valid-word false-correction suite still pending; lookup p95 <10 ms and typing <50 ms benchmark coverage still pending beyond the smoke timings above.
- [ ] No BN→BN definitions in this v1 pack; no Android model/offline dictionary UI verification; `FullCorpusInstrumentedTest` not rerun on device/emulator.

## 2026-12-16 - Typing responsiveness, correction priority and offline dictionary meaning shortcut

- [x] Non-blocking typing: input hides stale ghost/chips immediately without prediction/layout work; blanket keyup refresh removed; navigation-only keyup with value-unchanged guard; coalesced single in-flight `predict` + sequence/text/caret/focus guards; 70 ms typing quiet floor; 300 ms local inline idle; 1800 ms AI idle only after local empty + focused; composition/input/blur timer cancellation; rAF scroll; cached ghost render; fast chip clear (`typing-responsiveness.test.mjs`).
- [x] Background loop overhead reduced: assist loop skips UIA in own process (90 ms cadence) and sleeps 250 ms disabled; caret-icon loop skips own-process UIA and sleeps longer disabled; no feature/policy latency change.
- [x] Correction priority: typo/learned/dictionary > grammar/punctuation > AI > ghost; Tab accepts priority-first; remaining chip offsets shift in place for immediate one-by-one acceptance; ghost never outranks pending corrections (`typing-responsiveness.test.mjs`, `inline-chips.test.mjs`).
- [x] Core open dictionary lexicon (`core/src/lexicon.rs`): manifest field validation, auto-direction lookup (EN↔BN/multi-word), valid-word/frequency index, deterministic Damerau–Levenshtein typo candidates with QWERTY adjacency, tie rejection, proper-noun/digit/URL/email/mixed-script/secret guards; 4 core lexicon tests pass (core total 182 passed / 2 ignored).
- [x] Pack builder script `scripts/build-dictionary-pack.mjs`: deterministic pack from JSONL entries + valid words + frequency with required id/version/license/source/attribution and recognized open-license allowlist; synthetic pack build successful.
- [x] Desktop dictionary pack loader/commands (`desktop/src-tauri/src/dictionary.rs`, 115 desktop tests / 5 ignored): `.lekhokdict` verify, 64 MB cap, SHA-256 status, atomic app-data install, status/pick/install/reverify/remove/lookup, dictionary typo tier opt-in after privacy gate; Android native core rebuilt 3 ABIs and sync PASS.
- [x] Settings Offline Dictionary panel + 16th sidebar item, search-indexed; pack status/license/attribution/SHA, install/reverify/remove/refresh, `Offline dictionary meanings` and `Dictionary typo suggestions` default off and persisted; `dictionary-meaning.test.mjs` + updated `settings-layout.test.mjs`.
- [x] Meaning shortcut/popup in editor: global `Ctrl+Shift+\`` registered; selection or caret word; local dictionary first; AI fallback only on miss with meanings enabled, AI explicitly configured, not incognito/sensitive/secret/URL/email; labels local vs AI model; memory-only no learning; Esc/Copy/typing-hide behavior (`dictionary-meaning.test.mjs`).
- [x] Local gate executed: core 182 passed / 2 ignored (`--features ai`) and 150 passed (`--no-default-features`); bench `--check` PASS (175 samples; p50 0.002 ms / p95 0.004 ms / p99 0.012 ms; typos/grammar 100%, LID 99.1%); desktop 115 passed / 5 ignored; caret 23 / 2 ignored; FFI 12 passed / 1 ignored + 2 conformance; Windows IME 23 passed; npm build + 37 tests PASS; fmt core/desktop PASS; Android privacy + core sync PASS; Android debug APK BUILD SUCCESSFUL; JVM 29-test report UP-TO-DATE.
- [ ] Real open-license dictionary pack (Wiktionary/Kaikki CC BY-SA + CC0/CC BY 4.0 as selected) not yet built/installed in this change; only synthetic pack and loader tests exist.
- [ ] ≥500 EN/BN typo benchmark + valid-word false-correction suite not yet added/run; lookup p95 <10 ms and typing <50 ms benchmark pending.
- [ ] External-app meaning lookup via UIA selection popup is still pending (global shortcut outside main window currently reports an info toast); no live named-app UI validation run; no workflow Verified.
- [ ] Android 3-ABI .so labels/tests were synced; `FullCorpusInstrumentedTest` not rerun on device/emulator.
- [x] Release prep: PR #71 merged (`fafa64d`); version `0.1.17-preview` / `117` verified; Android native libs rebuilt 3 ABIs + core sync PASS; release notes `docs/release-notes/0.1.17-preview.md` written.
- [x] Public `v0.1.17-preview` release run **49842544865** published https://github.com/rjruet/compilot-release/releases/tag/v0.1.17-preview from release-prep merge `fd11355`; every downloaded asset matched `SHA256SUMS.txt` (installer `8ba1c886…` 11,423,939 bytes, portable ZIP `44358e69…` 5,420,447 bytes, APK `cc1a06d1…` 20,099,671 bytes, standalone EXE `74c811c9…` 15,732,224 bytes); standalone EXE `--build-info` `0.1.17-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; portable ZIP contains the standalone EXE.
- [ ] Installed public artifact UI check and clean-profile install for `v0.1.17-preview` remain pending; no workflow is Verified.

## 2026-12-16 - Structured settings sidebar and global search (frontend-only)

- [x] Settings two-pane layout: left sidebar with Search + 15 nav entries in order (Appearance, Ghost appearance, Writing language, Keyboard shortcuts, Startup & window, Lekhok AI settings, Local AI Model, Cloud AI Model and BYOK, Network & Proxy, Apps accession permission, Update, Ghost activity & diagnostics, Issues, About, Help) and one visible panel on the right (`settings-layout.test.mjs`).
- [x] All existing settings controls moved into mapped panels with every original ID preserved; no duplicate IDs; `desktop/src-tauri/**` unchanged.
- [x] Global search indexes panel titles/descriptions, control labels, helper text, options and input aria/placeholder metadata; grouped highlighted results, click navigation/scroll/highlight pulse, Ctrl+F focus, Esc clears search then closes, Enter/arrow key result navigation.
- [x] Styling: 248 px sidebar grid, search bar/results, active nav state, About/Help cards, responsive <=760 px layout, reduced-motion fallback and existing dark/light/colorful theme variables.
- [x] About shows version and profile path from existing update/status state; Help provides static shortcut/privacy/troubleshooting guidance; no new backend commands.
- [x] `updates.test.mjs` updated for new deep-link keys (`updates: "update"` etc.) and `settings-layout.test.mjs` added; `npm run build` PASS, `npm test` **25 passed**, desktop `cargo test` **114 passed / 5 ignored**.
- [ ] Live visual check of the rearranged Settings dialog in the running desktop app (all themes, narrow width, search result navigation) remains pending; no workflow Verified.

## 2026-12-16 - v4 Windows correction/UX slice (branch `feat/windows-ai-errors-popup-inline`, commit `56e3073`, CI run 49811955023 success)

- [x] Core inline correction spans: `inline_corrections` returns learned correction memory → deterministic grammar → high-confidence typo spans with char offsets and `learned`/`grammar`/`typo` sources; sensitive/blocked fields return empty (`inline_corrections_return_spans_for_grammar_and_typos`, `inline_corrections_prefer_user_correction_memory`).
- [x] Correction memory and learning bounds: persisted `corrections`/`recency` profile fields with serde defaults; correction memory outranks the typo table; strongly learned words (count ≥ 3) are not rewritten unless an explicit memory entry exists; bounded correction memory (500); profile pruning caps; recency tie-break (`correction_memory_precedes_table_and_strongly_learned_words_win`, `recency_breaks_equal_frequency_ties_and_corrections_are_bounded`).
- [x] Editor inline bracket chips: mirror overlay positions `[ old → new ]` chips above the affected spans; learned/grammar/typo/AI badges; `Tab` accepts one chip before ghost acceptance; `Esc` dismisses; local auto check after 180 ms pause, AI auto after 1300 ms idle only when AI is explicitly enabled and the field is non-sensitive/not incognito; AI spans aligned by token LCS and dropped where local fixes overlap. Static UI/wiring tests in `inline-chips.test.mjs` pass.
- [x] Global grammar/typo shortcuts: `Ctrl+Shift+G` and `Ctrl+Shift+T` registered; main window routes to editor chips, external app runs `force_check` local spans and shows `[ old → new ]` fix chips in the ghost overlay (never the caret popup). Not live-tested in a named app.
- [x] Ghost punctuation/space parity: shared deterministic terminal punctuation (`?` for question openers, `।` for Bengali last word, `.` otherwise), trailing space only when no punctuation/whitespace, `ghost_text` preserves trailing separator, editor preview/accept use the same rule; unit tests `sentence_punctuation_and_space_preview_matches_accept_text`, `merge_ai_adds_punctuation_to_a_multi_word_continuation`.
- [x] Caret popup: Proofread action and separate Proofread with AI setting/toggle removed; eight actions; list keys `Alt+Down`/`F4`, `↑/↓`, `Home/End`, `1–8`, `Enter`, `Esc` closes list then popup; hook repeat suppression and list-open sync; visible `8,000`-char limit; non-editable selection-only surface (`read_selection_field`, `writable=false`, Copy-only, Apply refused); static caret-menu tests pass.
- [x] AI error handling: structured empty-response reasons, reasoning/thinking part skipping, non-streaming retry with larger token budget, tests pass in core.
- [x] Gate rerun: core core 179 passed / 2 ignored (`--features ai`, `--all-targets`) and 147 passed (`--no-default-features`); `predict_bench` p50 0.1449 ms / p95 0.1834 ms (640 calls, 0 blocked, 210 non-empty); bench PASS (175 samples, p50 0.002 ms / p95 0.005 ms / p99 0.013 ms, typos 100%/100%, grammar F0.5 1.000, LID 99.1%); desktop 114 passed / 5 ignored; caret icon 23 passed / 2 ignored; FFI 12 passed / 1 ignored + 2 conformance; Windows IME 23 passed + release DLL built; Android native core rebuilt all 3 ABIs + `android/core-artifacts.json` updated + sync PASS; debug APK BUILD SUCCESSFUL; Android JVM 29 tests in report (task UP-TO-DATE); npm build + 20 tests PASS; fmt core/desktop PASS.
- [ ] Live named-app UI acceptance (editor chips, popup keyboard stability, selection-only read-only Copy-only, external shortcut chips, ghost punctuation/preview parity) was not run; no compatibility workflow is Verified.
- [ ] External-app chips are overlay-at-caret fix chips, not per-word/span anchored chips; `Ctrl+Shift+G/T` external path runs local fixes only (AI grammar waits for the idle auto pass).
- [ ] Licensed compact EN/BN lexicon is still absent (no license-reviewed dataset bundled); correction hierarchy is learned memory → deterministic grammar/typo table → AI.
- [ ] DPAPI profile encryption is still absent; learning remains opt-in/off by default and plaintext.
- [ ] `FullCorpusInstrumentedTest` was not run on a device/emulator for the rebuilt Android `.so` files.
- [x] Release prep: feature PR #67 merged (`d7892bf`); version `0.1.16-preview` / `116` verified across manifests; Android native libs rebuilt for 3 ABIs and core sync PASS; preview release notes written.
- [x] Public `v0.1.16-preview` release run **49816031946** published https://github.com/rjruet/compilot-release/releases/tag/v0.1.16-preview from release-prep merge `8fbb7e3`; every downloaded asset matched `SHA256SUMS.txt` (installer `9c5314b8…` 11,347,304 bytes, portable ZIP `2de34269…` 5,303,256 bytes, APK `6c5b6a72…` 20,099,671 bytes, standalone EXE `80b26ca1…` 15,362,048 bytes); standalone EXE `--build-info` `0.1.16-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` / `Debug key (preview only)`; portable ZIP contains the standalone EXE.
- [ ] Installed public artifact UI check and clean-profile install for `v0.1.16-preview` remain pending; no workflow is Verified.

## 2026-12-16 - v0.1.15-preview local-first streaming, proofreading diagnostics and surface fixes

- [x] Local-first fast path: learned two-character prefix buckets cover observe/forget/replace/raw-map invalidation (`prefix_index_tracks_observe_forget_replace_and_raw_invalidation`); local offers paint on the first observed line change (stable-tick skip removed); AI timing is independent.
- [x] Boundary learning: trailing whitespace now commits a completed word chunk so chat Send clears can still feed the local profile when learning is opted in; accepted-line, secret, incognito and sensitive-field guards remain.
- [x] Visible AI streaming: `AssistPayload` carries `source` and optional `secondary`; overlay renders `Local` / `AI` / `AI fix`, `AI drafting…`, streamed secondary text and fix alt labels without changing active offers; duplicate/stale cancellation guards remain (`secondary_slot_shows_ai_draft_and_final_ai_alternate`).
- [x] Opt-in AI proofreading: separate `assistProofread` setting; exact single-token alignment (`proofread_edits_are_exact_single_token_changes`); token-count/cross-script/no-op/value-field rejection; `OfferOrigin::AiFix` never learned and never overrides local/fix chip.
- [x] Metadata-only diagnostics: new `assist_diagnostics` command and Settings → Ghost activity panel; text-bearing trace messages scrubbed; diagnostic serialization test asserts no text/title/url/key/replacement fields (`write_anywhere_diagnostics_are_metadata_only`).
- [x] Notepad++: Scintilla reader splits line before caret and suffix after it, supports mid-line span fixes; UTF-8 and suffix split tested (`split_scintilla_line_preserves_midline_suffix`); raw-view fallback helper compiles for Windows UIA.
- [x] WhatsApp Web classification: "Type a message" in Chrome and Edge classifies as Chat and site rules allow it (`whatsapp_web_message_is_chat_and_not_site_blocked`); site-rules test also checks WhatsApp Web.
- [x] Typo/grammar coverage expanded: high-confidence typo table test (`high_confidence_table_covers_common_transpositions`) and contraction fixes test (transposed typos, `couldve`/`theyve`/`mustnt`). No licensed general EN/BN lexicon bundled; recorded open.
- [x] Local gate executed:
  - core **172 passed / 2 ignored** (`cargo test --manifest-path core/Cargo.toml --all-targets`); `predict_bench` p50 **0.1438 ms** / p95 **0.1891 ms**;
  - bench **PASS** (`cargo run --release --manifest-path bench/Cargo.toml -- --check`): 175 samples, p50 0.004 ms / p95 0.008 ms / p99 0.030 ms; typos 100%/100%, grammar F0.5 1.000; LID 99.1%; Bengali typos 100%/100%, Bengali grammar F0.5 1.000;
  - desktop **112 passed / 5 ignored** (`cargo test --manifest-path desktop/src-tauri/Cargo.toml`); caret icon **23 passed / 2 ignored**;
  - FFI **12 passed / 1 ignored + 2 conformance passed** (`cargo test --manifest-path core-ffi/Cargo.toml`);
  - Windows IME **23 passed** + release DLL built (`cargo test` and `cargo build --release --manifest-path windows-ime/Cargo.toml`);
  - mobile core **143 passed** (`cargo test --manifest-path core/Cargo.toml --no-default-features`, separate target dir);
  - Android: native core rebuilt for all 3 ABIs (`scripts/build-android-core.ps1 -SkipBindings`), `android/core-artifacts.json` updated and sync PASS; JDK 21 `:app:assembleDebug` **BUILD SUCCESSFUL**; `:app:testDebugUnitTest --rerun-tasks` **29 passed**, 0 failures; `:app:compileDebugAndroidTestKotlin --rerun-tasks` passed;
  - web: `npm run build --prefix desktop` PASS; `npm test --prefix desktop` **15 passed**;
  - `node scripts/verify-version.mjs v0.1.15-preview` reports `0.1.15-preview` / `115`; Android core sync PASS; `cargo fmt --check` PASS for core, bench, desktop, Windows IME, core-ffi and caret-icon; `git diff --check` PASS.
- [ ] Live named-app UI acceptance remains pending for WhatsApp Web (Chrome and Edge), Notepad++ (end-of-line and mid-line fixes), Notepad, Word, Excel, Chrome Gmail/Docs, Edge, WhatsApp Desktop, Slack, Teams and VS Code; no workflow is Verified.
- [x] Public `v0.1.15-preview` release run **49774928768** published at https://github.com/rjruet/compilot-release/releases/tag/v0.1.15-preview; every downloaded asset matched `SHA256SUMS.txt` (installer `a31951d1…` 11,266,617 bytes, portable ZIP `56030ef5…` 5,196,379 bytes, APK `f6809700…` 19,804,759 bytes, standalone EXE `6756e4c2…` 15,049,216 bytes). The portable ZIP contains the standalone EXE.
- [x] Public standalone EXE `--build-info` reports `version=0.1.15-preview`, `ghost_model=gpt-6-luna`; Authenticode `NotSigned`; signing notes are `Unsigned preview` / `Debug key (preview only)`.
- [ ] Installed public artifact UI check and clean-profile install for `v0.1.15-preview` remain pending; no workflow is Verified.

## 2026-12-16 - v0.1.14-preview local-first learned ghost with AI alternate

- [x] Local learned suggestions remain primary: `show_local` paints learned word/phrase candidates immediately; `show_ai_offer` appends AI as a cycle alternate rather than replacing the local primary, and updates an existing AI alternative in place.
- [x] Streaming AI partials never overwrite a local continuation or fix chip (`should_paint_ai_partial`); when no local offer exists, AI partial/final behavior creates/updates the primary ghost as before.
- [x] Duplicate AI replacements are ignored, stale base/suffix AI results are refused, and accepting an AI alternate preserves `OfferOrigin::Ai` for the no-learning guard.
- [x] Short-line learned completion probe (`short_completion_probe`) allows two-character word prefixes on Write-anywhere short lines without calling AI on short lines; one-character and trailing-space fragments remain gated.
- [x] Windows settings copy describes local learned suggestions as immediate/primary, AI as a cycle alternate or fallback for uncommon continuations, the AI model source, and actual delay modes.
- [x] New unit tests: `learned_two_char_prefix_completes_from_local_engine`, `ai_alternate_never_replaces_local_primary`, `short_completion_probe_detects_two_char_word_prefix`.
- [x] Local gate: core **170 passed / 2 ignored** (`predict_bench` p50 0.1810 ms / p95 0.3603 ms); bench harness **10 + 1** assistant corpus; bench **PASS** (175 samples, p50 0.004 ms / p95 0.009 ms / p99 0.025 ms), language-ID **100%** accuracy / **100%** coverage, Tier 1 ablation delta **0.0**; desktop **107 passed / 5 ignored**; caret **23 passed / 2 ignored**; FFI **12 + 2** (1 ignored); Windows IME **23** + release DLL; mobile core **141**; Android debug **BUILD SUCCESSFUL**, Android JVM **29 passed** (rerun), instrumented compile; web build + **11** npm tests PASS; fmt/sync/version `0.1.14-preview`/`114` PASS.
- [ ] Real installed/named-app checks for learned-primary + AI-alternate cycling, two-character learned completion, busy-icon timing, and previously pending popup/update/Word/Excel/clean-profile checks remain pending; no compatibility workflow becomes Verified.
- [x] Public `v0.1.14-preview` release run **49759233639** published at https://github.com/rjruet/compilot-release/releases/tag/v0.1.14-preview; every downloaded asset matched `SHA256SUMS.txt` (installer `75df1409…` 11,232,436 bytes, portable ZIP `30543567…` 5,169,838 bytes, APK `e762f375…` 19,722,839 bytes, standalone EXE `80f30550…` 15,002,112 bytes). The portable ZIP contains the standalone EXE.
- [x] Public standalone EXE `--build-info` reports `version=0.1.14-preview`, `ghost_model=gpt-6-luna`; Authenticode `NotSigned`; signing notes are `Unsigned preview` / `Debug key (preview only)`.
- [ ] Installed public artifact UI check and clean-profile install for `v0.1.14-preview` remain pending.

## 2026-12-16 - v0.1.13-preview stable whole-field caret popup and animated busy icon

- [x] Popup stability: while visible, icon loop keeps the popup pinned across transient UIA misses, own-panel focus and stale surfaces; closes only on toggle/Esc/key dismissal, foreground target loss, or explicit sensitive/password/site-blocked refusal.
- [x] Opening chord stability: `Ctrl+Shift+Space` auto-repeat is swallowed by the temporary menu hook until the keys release (`MENU_CHORD_ARMED` watcher), instead of closing the freshly opened popup.
- [x] Whole-field read: no-selection popup reads complete focused field text through UIA TextPattern `DocumentRange`, ValuePattern, or Scintilla value messages, bounded to 8,000 characters; over-limit fields set `fieldTooLong` and never truncate.
- [x] Whole-field Run/Apply: rewrite actions transform the entire field (Extend merges whole-field continuation), preview in the popup with Apply enabled, and Apply replaces all field text only after re-validating app/target/foreground and exact whole-field text before and after hiding the panel.
- [x] Scoped Apply path: UIA `DocumentRange.Select()` + insertion, Scintilla `SCI_SETSEL(0,-1)` + Unicode insertion, or ValuePattern `SetValue` with verification; no blanket Ctrl+A shortcut and no write on stale/unreadable/refused targets.
- [x] Selection scope preserved: real selection still drives Run/Apply/Copy and Apply replaces only the selection, preserving surrounding field text.
- [x] Learning guard: whole-field acceptance keeps the app out of incremental learning for the 30 s guard window (`accepted_text_keeps_its_line_out_of_learning` extended with `whole_field`).
- [x] Presentation: replayable entry animation, scope/char summary, thinking orb and wave bars, accented result card with word count, selectable preview, Copy feedback label, solid palette styles and reduced-motion handling; all three themes parse and render.
- [x] Native icon animation: caret-icon worker runs a 90 ms busy timer while visible and busy, cycles three staggered bounce/size phases, stops when hidden or idle; `AiBusyGuard` reference-counts overlapping AI requests so auto ghost, Suggest now/review and popup Run all animate until the last request ends.
- [x] Unit tests updated/added: `pending_result_validation_checks_selection_and_whole_field_identity`, `whole_field_text_is_bounded_without_truncation`, `field_extension_merges_long_fields_but_rejects_rewrites`, `busy_counter_stays_busy_until_the_last_release`, `menu_actions_apply_only_with_a_real_change`; caret-icon `busy_dots_animate_and_repeat_every_period`.
- [x] Headless Chromium at 368×436 (dark/light/colorful): client/scroll width 368, panel 352×420, result 322×181, buttons inside panel; ready/working/result/selection/too-long states measured; after result Apply enabled and primary on keyboard focus, Copy enabled; too-long state disables Run with explanation.
- [x] Local gate: core **170 passed / 2 ignored** (`predict_bench` p50 0.2005 ms / p95 0.4235 ms); bench harness **10 + 1** assistant corpus; bench **PASS** (175 samples, p50 0.005 ms / p95 0.019 ms / p99 0.050 ms), language-ID **100%** accuracy / **100%** coverage, Tier 1 ablation delta **0.0**; desktop **104 passed / 5 ignored**; caret **23 passed / 2 ignored**; FFI **12 + 2** (1 ignored); Windows IME **23** + release DLL; mobile core **141**; Android debug **BUILD SUCCESSFUL**, Android JVM **29 passed** (rerun), instrumented compile; web build + **11** npm tests PASS; fmt/sync/version `0.1.13-preview`/`113` PASS.
- [ ] Real installed/named-app popup stability, whole-field Apply, selection Apply/Copy and animated native icon checks in Chrome, WhatsApp Desktop, OpenCode and native apps are not yet exercised in a live UI session; the headless render is not a compatibility result.
- [ ] Word and Excel remain untested; no compatibility workflow becomes Verified.
- [x] Public `v0.1.13-preview` release run **49739670651** published at https://github.com/rjruet/compilot-release/releases/tag/v0.1.13-preview; every downloaded asset matched `SHA256SUMS.txt` (installer `c76382e2…` 11,230,980 bytes, portable ZIP `f054352e…` 5,177,923 bytes, APK `2a6b3e1c…` 19,722,839 bytes, standalone EXE `09c3e1c9…` 15,031,808 bytes). The portable ZIP contains the standalone EXE.
- [x] Public standalone EXE `--build-info` reports `version=0.1.13-preview`, `ghost_model=gpt-6-luna`; Authenticode `NotSigned`; signing notes are `Unsigned preview` / `Debug key (preview only)`.
- [ ] Installed public artifact UI check and clean-profile install for `v0.1.13-preview` remain pending.
- [ ] Scintilla surfaces retain the existing end-of-line eligibility rule; whole-field actions are limited to 8,000 characters (select a shorter passage for longer fields).

## 2026-12-15 - v0.1.12-preview Tab caret landing and themed caret popup

- [x] Editor Tab accept focuses the editor before setting selection, places the caret after the accepted text, and scrolls to the accepted end of line.
- [x] OS-wide line-end accept verifies via UIA that the caret advanced; only positive stuck-caret detection (old base line + inserted suffix) sends End once, without changing text or weakening stale/privacy checks; same check runs after line-end caret-menu Apply.
- [x] Unit tests `stuck_caret_is_detected_only_when_accepted_text_sits_after_the_caret` and `caret_menu_theme_matches_the_desktop_theme_names` pass.
- [x] Caret popup receives the normalized desktop theme (`dark`/`light`/`colorful`) in both show payload and context fallback.
- [x] Popup redesigned as a fixed 368×436 themed card: branded header, action button with description, 2-column 9-action picker, persistent preview card with empty/working/result states, status colors, empty-field-only clipboard option, equal Run/Apply/Copy buttons with filled primary, shortcut footer, focus-visible and reduced-motion styles, solid palette surfaces.
- [x] Behavioral contract retained: Run previews only, Apply validates stale targets and commits exact preview, Copy copies preview, action switch does not close panel, temporary hook lifetime unchanged.
- [x] Settings → Updates adds **Update now** (manual check/download/verify/install) and **Auto-update: Off/On** (opt-in automatic download and install); `autoUpdate` defaults off in desktop settings.
- [x] Updater uses the public release Atom feed (no anonymous GitHub API quota), selects only newer compatible tags, never moves stable to preview, validates trusted release download URLs, enforces size caps, and requires exact 64-hex SHA-256 match in `SHA256SUMS.txt`.
- [x] Updater runs a hidden PowerShell helper after exit to replace the exe and restart with `--updated`; startup honors `--updated` to show the main window even when Start minimized is on.
- [x] Automatic update notice: launch and 6-hour background check emits status and shows one non-activating notice per version when an update is available; **Update** opens Settings → Updates; dismiss leaves the choice to the writer; automatic check failures are silent; auto-install failures report only when Auto-update is on.
- [x] Updater unit tests pass: version/tag ordering, checksum parser, Atom tag extraction, stable-vs-preview selection and trusted URLs, PowerShell quoting, auto-update default off.
- [x] Live updater probes passed locally: `live_release_feed_is_parseable` against `releases.atom`; `live_release_asset_matches_checksum` downloaded the public standalone EXE (14,824,448 bytes) and matched its SHA-256 in 2.9 s.
- [x] npm tests **10 passed** (3 paint + 4 caret-menu + 3 updates UI/wiring); web build PASS.
- [x] Headless Chrome static render at 368×436 checked for dark/light/colorful: panel 352×420, no horizontal overflow, 9-action menu 247 px within 252 px max; placeholder and result states checked in each theme.
- [x] Local gate: core **170 passed / 2 ignored** (predict_bench p50 0.223 ms / p95 0.373 ms); desktop **101 passed / 5 ignored**; caret **22 passed / 2 ignored**; FFI **12 + 2** (1 ignored); IME **23**; mobile **141**; bench **PASS** (p95 0.009 ms), language-ID **100%**/**100%**, ablation delta **0.0**; Android debug **BUILD SUCCESSFUL**, JVM **29 passed**, instrumented compile; web build, fmt, Android core sync, `verify-version` `0.1.12-preview`/`112` PASS.
- [ ] Live Tab accept caret placement in the editor and in Chrome, WhatsApp Desktop and OpenCode is not yet exercised in a real UI session.
- [ ] Themed popup in a running installed app is not yet exercised; the headless render is not a named-app compatibility result.
- [ ] End-to-end installed update flow (download → verify → replace exe → restart) and Auto-update from an older installed build are not yet exercised in a real UI session.
- [ ] Word and Excel remain untested; no compatibility workflow becomes Verified.
- [x] Public `v0.1.12-preview` release run **49451561958** published at https://github.com/rjruet/compilot-release/releases/tag/v0.1.12-preview; every downloaded asset matched `SHA256SUMS.txt` (installer `d3b90d08…` 11,222,436 bytes, portable ZIP `b42475ce…` 5,142,459 bytes, APK `0b340af0…` 19,722,839 bytes, standalone EXE `cc2cd7d3…` 14,920,192 bytes). The portable ZIP contains the standalone EXE.
- [x] Public standalone EXE `--build-info` reports `version=0.1.12-preview`, `ghost_model=gpt-6-luna`; Authenticode `NotSigned`; signing notes are `Unsigned preview` / `Debug key (preview only)`. Both live updater probes passed again against the published v0.1.12-preview feed/assets (3.3 s combined).
- [ ] Installed public artifact UI check and clean-profile install for `v0.1.12-preview` remain pending.

## 2026-12-15 - v0.1.11-preview caret popup, Apply/Copy, selections and incremental learning

- [x] Non-activating caret panel pins the focused field/selection in memory; one custom mode picker offers Neutral, Friendly, Professional, Concise, Extend, Rephrase, Proofread, Summarize and Expand without closing the panel.
- [x] Run shows the suggestion inside the popup and writes nothing to the target; Apply commits the exact preview; Copy copies the preview; both buttons remain available and the primary follows mouse/selection vs keyboard/caret focus.
- [x] `caret_apply` re-validates app, field, line, suffix and selection, refuses stale targets, hides/suspends the temporary menu hook and restores it on error; `caret_copy` copies only the memory-only preview.
- [x] Selection branch in `read_caret_surface` captures selected text and bounds only on menu open/click; background icon loop stays metadata-only; Summarize/Expand/Rephrase/Proofread/tone modes use selection when present, else current line.
- [x] Keyboard mapping: Left/Right cycle, Enter run/apply, Ctrl+C copy, Esc closes, Ctrl+Shift+Space toggles; other keys dismiss and pass through; hook is present only while the panel is visible.
- [x] Local-first offers: correction offers are retained; local offers are painted even when AI is on; finished-word spelling fix chip is offered first; AI (automatic or forced) never replaces a visible fix chip; streamed AI partials carry `OfferOrigin::Ai`.
- [x] Incremental learning: completed words/phrases are observed on pause/sentence punctuation; local accepted continuations learn only their new word/phrase; fix chips are not learned.
- [x] Learning guards unit-tested: model/AI text, incognito, disabled apps, sensitive fields, links, emails, card numbers, long tokens and split identifiers across pauses are excluded; accepted lines stay out of learning for 30 s; editor `observe` and AI-inserted editor text guard secrets/links/incognito.
- [x] Icon smoothness: 420 ms surface grace, 260 ms unsupported-surface backoff, >1 px placement deadband, native `last_bounds` cache, and 8 px click-drag threshold (caret-icon unit test).
- [x] New unit tests: `menu_actions_apply_only_when_target_contract_allows`, `pending_insert_and_selection_are_refused_when_target_changes`, `learning_guard_blocks_secrets_links_and_identifiers`, `accepted_text_keeps_its_line_out_of_learning`, `correction_chips_are_never_ghosts_or_learned`, `learning_delta_waits_for_a_completed_word_boundary`, `local_accept_learning_uses_the_completed_word_not_the_model`, `pending_result_validation_checks_selection_and_line_identity`, `caret_menu_has_summarize_and_expand_actions`, `click_jitter_does_not_start_a_drag`.
- [x] Local gate: core **170 passed / 2 ignored** (predict_bench p95 0.7333 ms); desktop **93 passed / 3 ignored**; caret **22 passed / 2 ignored**; FFI **12 + 2** (1 ignored); Windows IME **23**; mobile core **141**; bench **PASS** (p95 0.015 ms), language-ID **100%** / coverage **100%**, Tier 1 ablation delta **0.0**.
- [x] Web build PASS; npm paint tests **3 passed**; fmt checks PASS; Android debug **BUILD SUCCESSFUL**; Android JVM **29 passed**; Android instrumented tests compile; Android core sync PASS.
- [x] Public `v0.1.11-preview` release run **49442125520** published at https://github.com/rjruet/compilot-release/releases/tag/v0.1.11-preview; every downloaded asset matched `SHA256SUMS.txt` (installer `a71f4795…`, portable ZIP `0835a62f…`, APK `c09ef834…`, standalone EXE `3ddb4860…`).
- [x] Public standalone EXE `--build-info` reports `version=0.1.11-preview`, `ghost_model=gpt-6-luna`; Authenticode `NotSigned`; signing notes are `Unsigned preview` / `Debug key (preview only)`.
- [ ] Live UIA selection capture, popup Apply/Copy/Summarize/Expand and stale-target refusal in Chrome, WhatsApp Desktop and OpenCode are not yet exercised in a real UI session.
- [ ] Word and Excel remain untested; no compatibility workflow becomes Verified.
- [ ] Clean-profile install and installed public UI check for `v0.1.11-preview` pending.

## 2026-12-14 - v0.1.10-preview UniBijoy fix and three Bengali boards

- [x] Sign-first UniBijoy binds a pre-base sign to the next consonant mid-word; exact `ভালবাসি হয়েছে` test passes.
- [x] Historical UniBijoy Old restored: consonant-first `jd` → **কি**, original digit/o-kar positions, AltGr independent vowels.
- [x] Floating bar and Settings offer **বাংলা · UniBijoy**, **বাংলা · UniBijoy Old** and **বাংলা · Avro**; the bar saves immediately.
- [x] `Ctrl+Alt+B` layout shortcut is rebindable, collision-checked, registered at startup/save and cycles the three boards.
- [x] Desktop settings schema 3 migrates a saved `unibijoy` choice to `unibijoy_old`; the fixed board remains selectable.
- [x] Core **170 passed / 2 ignored**; desktop **84 / 3**; caret **21 / 2**; FFI **12 + 2** (1 ignored); Windows IME **23**; mobile core **141 passed**; bench **PASS** (p95 0.004 ms).
- [x] Web/TypeScript build PASS; Android core **rebuilt** for all three ABIs and provenance sync PASS; bindings unchanged.
- [x] Android debug **BUILD SUCCESSFUL**; Android JVM unit **29 passed**, 0 failed.
- [ ] Five-device `FullCorpusInstrumentedTest` remains pending without a device.
- [x] Installed `0.1.10-preview`: EXE 14,748,160 bytes, SHA-256 `1CB01D2646316A646D381941B7A91E6A512D07A36FCCD9F7CE177B81E635DE5E`, `NotSigned`; installer `C0BA39EB0058469F831C350E1EE2254CC375430AA33C85E56BC658592C815C48`; schema-2 `unibijoy` migrated to `unibijoy_old`, version 3 and `Ctrl+Alt+B`.
- [x] Installed window 1136×711 inside 1366×720; picker labels exactly **বাংলা · UniBijoy**, **বাংলা · UniBijoy Old**, **বাংলা · Avro**.
- [x] DevTools-driven installed UI check: sign-first **ভালবাসি**/**হয়েছে**, old **ভালবাসি**/**হয়েছে**, old AltGr **উক**; `newShortcutChord`/`oldShortcutChord` stayed empty.
- [x] Installed shortcut state: `language=Ctrl+Alt+L`, `layout=Ctrl+Alt+B`, `force=Ctrl+Space` registered.
- [ ] Physical `Ctrl+Alt+B` chord and physical-key typing in Notepad, Gmail in Chrome and Word; synthetic key injection did not raise an OS hotkey in this session.
- [x] Live profile stats/`updatedAtMs` changed during the installed check; learned words stayed 86 and language/scheme were restored to English/Avro.
- [x] Public `v0.1.10-preview` release run 49198992568; every downloaded asset matched `SHA256SUMS.txt` (installer `702967D4…`, portable `07CF994D…`, APK `3A8C2E6F…`, standalone EXE `1F165249…`).
- [x] Installed public EXE 14,752,768 bytes, SHA-256 `7BD6C18A…`, `NotSigned`; three labels, expected positional/AltGr text and registered `Ctrl+Alt+B` state rechecked; settings hash unchanged; AI config preserved.
- [ ] Public installer TSF hook hung after the app files were installed and was terminated; installed IME DLL `BF9ABAEF…` needs a clean reinstall/registration check.
- [ ] Physical `Ctrl+Alt+B` chord; synthetic key injection did not raise an OS hotkey in this session.
- [ ] Notepad, Gmail in Chrome and Word remain unverified; no workflow becomes Verified.

## 2026-12-14 - v0.1.9-preview proxy, issue notices and settings fit

- [x] `Use proxy` defaults to **false**; existing settings without the field load direct.
- [x] Proxy host/port validation accepts bare IPv4, IPv6 and hostnames; rejects schemes/paths/spaces; port 1–65535.
- [x] Shared `ureq` agent is proxy-aware and rebuilt when the proxy changes; AI requests, prewarm, model discovery and model downloads use it.
- [x] Proxy test and **Test AI endpoint** commands are wired; failures record an issue.
- [x] Empty cloud responses record an issue and show a toast; stream errors after a partial keep the partial.
- [x] Non-activating issue toast with Fix/Dismiss; Settings → Issues stores the last 20 entries; 60 s throttle per code/app.
- [x] Sensitive fields remain silent; no field text/title/key/proxy password in notices.
- [x] Full window clamps to the monitor work area; sheet scrolls with sticky header/footer; compact layout for short screens.
- [x] Local gate: core **162 passed / 2 ignored**; desktop **78 / 3**; caret **21 / 2**; FFI **12 + 2**; Windows IME **23**; mobile core **133**; bench **PASS**; Android debug **BUILD SUCCESSFUL**; web build and fmt PASS; Android core sync PASS.
- [x] Installed `0.1.9-preview`: EXE 14,739,456 bytes, SHA-256 `8BD778D134B2898EC37F17A0E034A043F7158444696407D00983E36E5358A81A`, `NotSigned`; installer SHA-256 `93DEF708C63A42CA95D838C5D752D284E93602683130F884B55D977A69AC8513`; settings/AI/profile preserved; `useProxy=false`.
- [x] Installed window 1136×711 inside the 1366×720 work area; Network/Issues controls rendered; “Lekhok notice” toast window created.
- [x] Audit: stored proxy `192.168.46.8:8080` unreachable; direct HTTPS 200; cloud AI returned empty assistant messages (visible via Test AI/Issues).
- [ ] Full ghost session through the corrected proxy: pending the user’s valid proxy host/port.
- [ ] Public `v0.1.9-preview` assets and installed public artifact.
- [ ] Notepad, Gmail in Chrome and Word remain unverified; no workflow becomes Verified.

## 2026-12-12 - v0.1.8-preview continuation ghost, capability gate and pinned panel

- [x] Inline ghost uses `AiAction::Continue`; the prompt asks only for the next few words and the merge accepts a pure continuation.
- [x] Repeated-base responses are accepted as the full text; a duplicated boundary word is stripped; a rewrite is rejected.
- [x] Empty completed stream retries once with the configured model; a stream error after a partial keeps the partial.
- [x] Surface gate uses TextPattern/TextPattern2/ValuePattern/native edit classes; Pane/Group wrappers are searched for the editable child.
- [x] Password, search and site rules are rechecked on the editable descendant.
- [x] Panel target PID is pinned; transient UIA misses keep the panel open; it closes only on toggle/Esc or a real foreground app change.
- [x] Latency constants: tick 40 ms, idle 80 ms, interval 150 ms, AI floor 4 chars, context 300 chars, 96 tokens, 5 s timeout; local ghost 64 tokens.
- [x] Local model check: Qwen3 0.6B Q8_0 is installed and active; it is the fastest catalog model; GPU offload is on in the current settings and should be off for the UHD 630.
- [x] Local gate: core **161 passed / 2 ignored**; desktop **77 / 3**; caret **21 / 2**; FFI **12 + 2**; Windows IME **23**; mobile core **133**; bench **PASS**; Android debug **BUILD SUCCESSFUL**; web build and fmt PASS.
- [x] Installed `0.1.8-preview`: EXE 14,593,536 bytes, SHA-256 `798B3F3928559C873E24B8638B0E0F5A1421843952F34BD3ECED5238C4F4AFA9`, `NotSigned`; installer SHA-256 `80B4939BBE5986A7E5D99A07EAD6C4C2D72120B391CBFF62AD92B60C6D718938`; settings/AI/profile preserved.
- [x] Installed OpenCode: menu opened next to the icon, stayed visible for 5 s, the icon stayed visible, the second icon click closed it, and Ctrl+Shift+Space toggled it.
- [x] Installed Notepad: `Hello ` produced a ghost with first paint **1,182 ms**; trace `gpt-6-luna`, first token **827 ms**, total **897 ms**, 96 tokens, 5 s timeout.
- [x] Local runtime lookup now finds `resources\runtime`; Qwen3 0.6B Q8_0 loaded.
- [ ] Local 0.6B first token within 9 s on this i7-8700K: **not met**; remote remains the fast path.
- [ ] Public `v0.1.8-preview` assets and installed public artifact.
- [ ] Notepad, Gmail in Chrome and Word remain unverified; no workflow becomes Verified.

## 2026-12-12 - v0.1.7-preview default apps, caret follow and icon/panel

- [x] Policy Appendix B.1 recorded the preview default-on app rule with owner approval, risk and compensating controls.
- [x] One settings gate for the icon, ghost and click path; an empty allow-list no longer disables everything.
- [x] Schema-1 settings migrate to `suggestAllApps=true`; the old 10-app list is preserved for explicit mode. Installed file: `settingsVersion=2`, `suggestAllApps=True`, `disabledApps=0`.
- [x] Installed OpenCode (not in the old allow-list) shows the caret icon and a ghost request with `app=opencode`; the all-apps gate works in the user's app.
- [x] Icon follows typing in OpenCode (`x=-998` → `-895`) and the new line in Notepad++ (`y=66` → `87`).
- [x] Empty-field panel opens below the icon (rect `190,183,538,498`), stays open, and the second icon click closes it.
- [x] Dedicated Ctrl+Shift+Space test: menu opens on the first press and closes on the second.
- [x] Auto ghost trace: `AI request model="gpt-6-luna"`; local first token **1,288–1,298 ms**, total **1,361–1,377 ms**; public first token **1,606 ms**, total **1,690 ms**.
- [ ] End-to-end 1 s target: **not met**. The endpoint first token alone is 1.29–1.61 s; the measured end-to-end is ~1.5–1.8 s.
- [x] Installed local `0.1.7-preview`: EXE 14,572,032 bytes, SHA-256 `638E0521D4B4EB420EDC8186355CC04EA07D3D8ABDCAA9B4D73DF99C23ACB995`, `NotSigned`; installer SHA-256 `BD569823178BFAAEB41BCE2A9E410AA8C820473D4F76CDEBCB5F5CC4D3C770F5`.
- [x] `--build-info` probe reports `version=0.1.7-preview` and `ghost_model=gpt-6-luna`.
- [x] Android core sync provenance refreshed for `0.1.7-preview`: source fingerprint and version changed; all three `.so` hashes and the Kotlin bindings are unchanged, so the Android binary is byte-identical.
- [ ] Five-device `FullCorpusInstrumentedTest` on the 0.1.7 artifacts: not rerun because no Android-linked binary changed.
- [x] Local gate: core **160 passed / 2 ignored**; desktop **75 / 3**; caret **21 / 2**; FFI **12 + 2**; Windows IME **23**; mobile core **133**; bench **PASS**; Android debug **BUILD SUCCESSFUL**; web build and fmt PASS.
- [x] Published `v0.1.7-preview` via release run 48992273548: installer 11,133,185 bytes, SHA-256 `3948dd79d15192e843c6a63433516f880d239a0cbd2f7bfa6d0fba817469df62`; portable ZIP SHA-256 `72131235120a62be85d23e4d98e5fab2278bea9d5ff8afa7dbc5345e1c7dbdfa`; APK SHA-256 `49972e1bf843426edaa09df3773f778020653290bffe39fbdb20c0bcbf769b05`; every downloaded asset matched `SHA256SUMS.txt`.
- [x] Public Windows job's `--build-info` probe reported `ghost_model=gpt-6-luna` before packaging.
- [x] Installed public installer: version `0.1.7-preview`, EXE 14,572,032 bytes, SHA-256 `BE4393A66BA623D92D84C691D71988037960B6D8759FBEF8D00D3C4012DB01CB`, `NotSigned`; settings/AI/profile preserved; `--build-info` reports `ghost_model=gpt-6-luna`.
- [x] Public OpenCode: icon visible, panel opened, second icon click closed it.
- [ ] Public Ctrl+Shift+Space sample was inconclusive because the harness clicked an OpenCode menu item; the local 0.1.7 dedicated test passed.
- [ ] Notepad, Gmail in Chrome and Word remain unverified; no workflow becomes Verified.

## 2026-12-12 - Phase 1 ghost streaming and latency

- [x] OpenAI-compatible SSE request body and delta parser implemented; non-streaming formats keep the old path.
- [x] Streamed first partial creates the first ghost offer when the local profile is empty.
- [x] Ghost caps: 256 output tokens, 600-char context, 8 s timeout; explicit AI actions unchanged.
- [x] OpenCode Go ghost uses `gpt-6-luna`; fallback uses the configured model.
- [x] Balanced idle delay 250 ms; minimum interval 600 ms; shared HTTP agent.
- [x] Caret icon centered over the caret, follows typing and new lines, with a 700 ms grace cache.
- [x] Native three-dot busy state while a ghost request is in flight.
- [x] Caret panel stays open, icon click toggles it, and Ctrl+Shift+Space toggles it globally.
- [x] Icon accent follows the ghost color; floating bar follows light/dark/colorful theme variables.
- [x] Live UI: icon visible at caret, moved right with typing, moved to the new line, panel stayed 4 s, second icon click closed it, Ctrl+Shift+Space toggled it.
- [x] Installed `0.1.6-preview`: version `0.1.6-preview`, data hashes preserved, `NotSigned`; icon/panel/shortcut UI checks pass.
- [x] Published `v0.1.6-preview` via the release workflow: installer SHA-256 `8a7a0adbc93e8364212abfd36c7a0d1bee31de817a8c9d0329930666e770a801`; portable ZIP `9b37c8b3a48e2306a58a072df8e5418762c8cb2267ae901438eb6aa942fd8533`; APK `e0c6c7c123bd84fbe8a322260a49d339b1bd79abe03c85667b55e96b402248ed`; public assets matched `SHA256SUMS.txt`.
- [x] `RELEASE_REPO_TOKEN` configured; workflow run 48980839657 passed the publish job.
- [x] Installed public installer: version `0.1.6-preview`; installed EXE SHA-256 `1F9451BD36D34FF3E637DD6256B8F7285D5CDE5DADE439D8385740E08F2E2E66`; `NotSigned`; UI checks pass.
- [ ] Installed first paint is **2.8–2.9 s** (debug trace 0.92–1.40 s); the 1 s target is not yet met.
- [x] Endpoint measurement: `deepseek-v4.1-flash` first token 2,106 ms; `gpt-6-luna` 832 ms; `claude-haiku-5-5` 790 ms (but unstable with hidden reasoning); `glm-5.3-flash` 1,389 ms; `minimax-m3.1-flash` 1,397 ms; `qwen3.8-flash` 1,811 ms.
- [x] In-app trace: first token **920–1,403 ms**, total **1,204–1,493 ms**; first sample painted then cancelled, two completed.
- [x] Core **159 passed / 2 ignored**; desktop **72 passed / 3 ignored**; web build and fmt PASS.
- [ ] Install the `v0.1.6-preview` candidate and verify the final artifact.

## 2026-12-12 - Notepad++ allow-list fix

- [x] Reproduced on installed `0.1.4-preview`: `lekhok-desktop` was not running; after launch, `notepad++` was absent from `enabledApps`.
- [x] Root cause: `valid_app_id` rejected `+`, so every settings save removed `notepad++` and the shell blocked the app.
- [x] Fixed: shared validator accepts `+`; path and control-character ids are still rejected; duplicates are removed.
- [x] Unit tests: `notepad++` survives normalization; malformed ids do not.
- [x] Debug build: `notepad++` persisted in settings; Notepad++ produced an AI ghost and Tab appended ` Thank you in advance for your response.` exactly.
- [x] Learning guard: only the typed sentence was learned; no AI suffix word was stored.
- [x] Desktop **71 passed / 3 ignored**; fmt PASS.
- [x] Installed the patched **0.1.5-preview** candidate: installer exit 0; version `0.1.5-preview`; settings, AI config and profile hashes preserved; profile compacted to 679 bytes at startup; `NotSigned`.
- [x] Installed ghost: Notepad++ painted ` I will share my comments shortly.` and Tab appended it exactly. Synthetic Tab used the test-only `LEKHOK_ALLOW_INJECTED_ACCEPT=1` bypass; real keys are not injected.
- [x] Installed save: changing the bar language selector wrote settings; `notepad++` survived in `enabledApps`, and the language was restored to Auto.
- [x] Test profile restored to its pre-test empty state.
- [x] Repeat the ghost/save checks from the final public tagged installer: **PASS** (see below).
- [x] Published `v0.1.5-preview`: installer 11,115,667 bytes, SHA-256 `22250fae3f55e1066de60b573f3360f0bb9c78bfe586e3653b704c19ede3ea02`; portable ZIP SHA-256 `8486f762a7f81e2af3f4c0f0f626afb9c0b1ca39f5e36feff198907e4f2d5acf`; APK SHA-256 `278a2e47cc820aa9179d00b69976a101ed3f0cb2b90015f4ad30f33de28cd01a`; public assets matched `SHA256SUMS.txt`.
- [x] Installed the public installer: version `0.1.5-preview`; installed EXE 14,450,176 bytes, SHA-256 `DA66E93AAA12CBE7763572721A21C7856402617946C08A37F1C09AC1C0AF349D`; settings/AI/profile hashes preserved; `NotSigned`.
- [x] Public ghost: Notepad++ painted ` Please let me know if you need any changes.` and Tab appended it exactly; test profile restored to empty.

## 2026-12-12 - v0.1.4-preview release

- [x] `node scripts/verify-version.mjs v0.1.4-preview`: PASS, version_code=104.
- [x] Release run 48949922782: tag/version, Android and Windows build jobs PASS.
- [x] Installer `Lekhok_0.1.4-preview_x64-setup.exe` 11,128,517 bytes, SHA-256 `3b8a3235f03589c913c60648ab01ba1a0e7555b4db456c6c12a67ddb6aed48fc`; portable ZIP 4,999,895 bytes, SHA-256 `998794fa0838291af80b2039dea6d2a3d8e1c805e8f8c6c387c1cf18d72ecb57`; debug APK 19,722,839 bytes, SHA-256 `f388b09283679545e3500135cc9753207a38beb8a0f66fa89d0bc58407df1d9b`.
- [x] Published preview `v0.1.4-preview` on `rjruet/compilot-release` with 7 assets; every downloaded file matched `SHA256SUMS.txt`.
- [x] Installed 0.1.4-preview: installer exit 0; FileVersion/ProductVersion `0.1.4-preview`; installed EXE 14,510,592 bytes, SHA-256 `2FAD0BB2A4C9EDB9CE1FC73128D1415FD2E02130126BABF836078548AE1A06E0`; `NotSigned`.
- [x] Install preserved `desktop-settings.json`, `ai-config.json` and the 727-byte profile hashes.
- [ ] Release workflow publish step: failed because `RELEASE_REPO_TOKEN` is not configured; the release was created manually.
- [ ] Real UI check of the exact tagged `v0.1.4-preview` build (bar, sparkle, automatic ghost); only the install is verified so far.

## 2026-12-12 - Compact bar, sparkle AI icon, auto Bangla/English proof

- [x] Installed c930874 automatic English ghost in Notepad++: no shortcut; Tab appended ` Please let me know if you need any further changes.` exactly; profile 727; no AI suffix learned.
- [x] Installed c930874 automatic Bangla ghost in Notepad++: no shortcut; Tab appended ` কয়েকটি বিষয় আরও পরিষ্কার করা প্রয়োজন বলে আমি মনে করছি।` exactly; profile 727; no AI suffix learned.
- [x] Allow-list enabled for Notepad, Notepad++, Chrome, Edge and Word; language Auto.
- [x] Compact graphite bar live with mic / language / power; 260x54 debug build.
- [x] Installed 49a3d04: settings, AI config and 727-byte profile hashes preserved; release carries the compact bar and sparkle code; unsigned.
- [x] Sparkle icon source and 16 logical px caret lift; click loop no longer exits on refusal.
- [x] Live 49a3d04 sparkle icon click in Notepad++ opened the Lekhok actions menu with the Suggestion ComboBox and mode buttons.
- [ ] Select the Suggestion ComboBox Formal option and verify the saved style.
- [x] Desktop **69 passed / 3 ignored**; caret icon **21 passed / 1 ignored**; web build PASS; fmt PASS.

## 2026-12-12 - Clipboard accept, Scintilla Unicode, robust learning guard

- [x] Long accepted text uses clipboard paste on non-Scintilla controls; the whole clipboard (including a 48x48 image) is snapshotted and restored.
- [x] Scintilla targets (Notepad++) receive Unicode keystrokes instead of synthetic Ctrl+V; the class check is automatic.
- [x] Accepted AI text skipped by app + replacement match and a 3-second post-accept learning pause; profile stayed 727 bytes and no accepted words appeared.
- [x] AI 400-token migration to 1,200: live config on disk changed 400 -> 1,200 and produced an AI ghost; 400-token requests returned an empty assistant message.
- [x] Live Notepad++ 8.6.2 debug: `app=notepad++`, AI ghost, Tab appended ` I will share my comments with you shortly.` exactly, clipboard image restored, learned hits empty.
- [x] Installed c930874: upgrade kept settings, AI config and the 727-byte profile byte-for-byte.
- [x] Installed Notepad++ with Ctrl+Space: AI ghost, exact append ` I will share my comments with you shortly.`, 48x48 clipboard image restored, no AI suffix learned, profile 727 bytes.
- [x] Installed clean button: seeded 4 words + 1 phrase; live click backed up 945 bytes, left a 727-byte empty profile, removed `cleantestword`, kept settings/AI config hashes.
- [x] Installed Bangla direct Unicode: `আমি ডকুমেন্টটি পর্যালোচনা করেছি।` → AI ghost → Tab appended ` এতে কিছু গুরুত্বপূর্ণ পর্যবেক্ষণ পাওয়া গেছে।` exactly; image restored; profile 727; no Bangla AI suffix learned.
- [x] TSF Avro input in Notepad++: `ami ` → `আমি `.
- [ ] Combined TSF-input → Bangla ghost run (focus-sensitive harness did not capture it reliably).
- [x] Core **157 passed / 2 ignored**; desktop **69 passed / 3 ignored**; web build PASS; fmt PASS.
- [x] Android core sync: gate excludes the feature-gated `core/src/ai.rs`; all three `.so` hashes and 28 UniFFI symbols pass, artifacts unchanged.
- [ ] Live dropdown selection and 8 px icon position in a named app.
- [ ] A.1.10 upgrade data reset (this upgrade preserved data; earlier 881e0c0 reset still open).

## 2026-12-11 - Allow-list sync, learning purity, clean data, icon lift and mode dropdown

- [x] Startup sync applies the saved allow-list to the engine; live debug now reads `app=notepad` after a new profile.
- [x] Live debug: AI ghost appeared, Tab appended `I will share my comments shortly.` with 0 backspaces, document unchanged before Tab.
- [x] Learning purity: with learning on, accepting an AI sentence left the profile at 727 bytes; `share`, `reviewed` and the sentence were absent.
- [x] `clean_learned_words` command + Settings button implemented; backs up the profile and keeps settings/apps/AI.
- [x] Icon offset: 8 logical px above the caret; unit tests at 96/192 DPI.
- [x] Suggestion dropdown: Neutral / Formal / Friendly / Extended / Concise maps to style/length; Extended prompt allows 2–4 sentences; ghost can grow to 5 lines.
- [x] Tests: desktop **69 passed / 3 ignored**; web build PASS; fmt PASS.
- [ ] Live click of the clean button and the dropdown; installed release rebuild/install.
- [ ] Live icon position in Notepad/Chrome/Word; A.1.10 upgrade data-reset fix.

## 2026-12-11 - Reliable accept, AI-only boundaries, Ctrl+Space

- [x] Hook ignores injected keys; accept/dismiss keys can be opted in for tests only (`LEKHOK_ALLOW_INJECTED_ACCEPT`), so the app cannot accept its own injected text.
- [x] AI-enabled line boundaries defer local fragments; the AI ghost paints and the document stays unchanged without Tab.
- [x] Long AI continuations accepted exactly with 0 backspaces at 12 ms/char: `I will share my comments with you shortly.`, `It appears to be in order.`
- [x] `Ctrl+Space` registered and force-fired; now the default, rebindable in Settings; Ctrl+Alt+G remains valid.
- [x] Gates: desktop **64 passed / 3 ignored**; core **156 passed / 2 ignored**; web build PASS; fmt PASS.
- [ ] Release-installer upgrade preserves the profile, settings and AI config. The 28b164d installer reset them once (restored from backup).
- [ ] Installed **release** build (not the debug test copy) re-test of the accepted long continuation.

## 2026-12-11 - Inline ghost acceptance, full context and OpenCode Go

- [x] Hook ignores the configured force chord, installs before the ghost paints, freezes the painted offer on accept keydown, waits for the chord release, and injects long text per character.
- [x] Live Notepad 11: forced offer accepted `I will get ba` -> `I will get back`; the earlier installed failure is fixed in source.
- [x] Live Notepad 11 screenshot: ghost `ck` on the same baseline and font as `I will get ba`, gray, no badge.
- [x] Correction offers are filtered out of the inline ghost; the top-style fix card remains only for the explicit review action.
- [x] Full preceding text is passed as context (677-char paragraph logged `ctx=611`).
- [x] AI ghost prompt is continuation-only; full-line rewrites are rejected. OpenCode Go `deepseek-v4.1-flash` produced a sentence continuation in ~2.1 s.
- [x] UI sends the core's `open_code` provider spelling; active-lane model gate fixed; web build passes.
- [x] Gates: desktop **64 passed / 3 ignored**; web build PASS; `cargo fmt --check` PASS.
- [ ] Installed-release re-test of the fixed accept path and the AI ghost; the synthetic harness sometimes leaves key-repeat garbage/stuck Tab.

## 2026-12-11 - Configurable "Suggest now" key (local)

- [x] Default global **Ctrl+Alt+G** forces the inline ghost immediately, bypassing the assist-loop pause.
- [x] Settings exposes a click-to-record "Suggest now" field with a Reset button.
- [x] Collision handling rejects Ctrl+Alt+K/P/A/F/L and the reserved review/language keys (2 unit tests).
- [x] Live Notepad 11.2609.11.0: auto ghost at 138 ms, Esc hid it, Ctrl+Alt+G repainted it on the first poll.
- [ ] Tab after the forced offer: failed in the installed release (`I will get ba` unchanged), while the normal auto ghost accepted. The hook-lifecycle trace was blocked by a locked session; fix and re-test open.
- [x] Gates: desktop **64 passed / 3 ignored**; web build + **3 tests**; `cargo fmt --check` PASS.
- [ ] Live test of a user-recorded custom key, and the force key in Word/Gmail/WhatsApp; install this build.


## 2026-12-11 - Installed release smoke (main 1a53074)

- [x] CI installer `Lekhok_0.1.3_x64-setup.exe` from `main` `1a53074`, **11,095,646 bytes**, SHA-256 `7B65A6837F5D9B333D85F7CCC5C553BCD9EA0D7A75C8CA00F5F3947ACCFD5E14`; portable ZIP SHA-256 `3F0D7210E3792BAB09C2982360FD83D69CAF152CFD3122A7E20565DFD5655EF1`.
- [x] Installed desktop app `%LOCALAPPDATA%\Lekhok\lekhok-desktop.exe`, 14,486,528 bytes, SHA-256 `2D3F9BFDC0B768BEABC96F184CE569E9ABF98CBFEEFCC0C05ED0AC9AEE323640`.
- [x] Installed TSF `%LOCALAPPDATA%\Lekhok\IME\lekhok_ime.dll`, 597,504 bytes, SHA-256 `94CC864204E285D989ED16E7435FCD6E824D87796817EFD70CF3C6269897DA0B`.
- [x] Installed release Notepad 11.2609.11.0: ghost, Tab accept (`I will get back`), Esc dismissal, stale withdrawal, mid-line suffix accept, and suffix-case `Ctrl+Z` passed.
- [x] Final TSF payload in a fresh Notepad++ process: Avro `ami ` -> U+0986 U+09AE U+09BF U+0020; Bijoy `jd ` -> U+0995 U+09BF U+0020; US keyboard restored.
- [ ] Line-end `Ctrl+Z` under synthetic SendInput; TSF English candidate; 64-bit Word; signing; WhatsApp.


## 2026-12-11 - Windows live app matrix (local)

Run on Windows 11 Pro 10.0.26200.0, i7-8700K, 16 GB, Intel UHD 630.
Build: local debug `lekhok-desktop.exe` from `33a1600` plus the two fixes
below, SHA-256 `72BF98B545E3CE24E034D019B431C623995E2CE14B2E670DAB6C12053116F477`.
Unsigned. The local debug test used the `6D6A463A...735A7E` TSF payload; the
installed release uses `94CC8642...97DA0B` (see above). No compatibility row is
**Verified**.

- [x] Gates: core **156 passed / 2 ignored**; desktop **62 passed / 3 ignored**; cargo fmt --check PASS.
- [x] Windows 11 Notepad 11.2609.11.0 (`RichEditD2DPT`): ghost `I will get ba` -> `ck`; Tab accepted `I will get back`; Esc hid the ghost and it stayed hidden; typing `x` withdrew the stale offer; a mid-line caret preserved ` to you.` and accepted `I will get back to you.`; `Ctrl+Z` restored the suffix case.
- [x] Notepad++ 8.6.2 (Scintilla): ghost, Tab accept `I will get back`, and Esc dismissal passed.
- [x] Chrome 158.0.8127.108 textarea: ghost, Tab accept, Esc dismissal, stale withdrawal passed.
- [x] Gmail compose body in Chrome (signed in to a test Google account): ghost, Tab accept `I will get back`, and `Ctrl+Z` restored `I will get ba`; the draft was discarded and nothing was sent.
- [x] Edge 158.0.4370.61 textarea: ghost, Tab accept, Esc dismissal, stale withdrawal passed.
- [x] Caret icon/menu in a Chrome normal field: icon visible; `Lekhok actions` menu visible with Close/Neutral/Friendly/Professional/Extend/Concise/Warm/Direct/Rephrase/Run; Esc closed the menu.
- [x] Chrome password input (`IsPassword=true`): no caret icon, no ghost, log `password field` and `sensitive field`; the normal field on the same page showed the ghost.
- [ ] WPS Office 12.1.0.29681 x64: typing works, but focus is a `KxWpsView` Group with an empty `ValuePattern` and no `TextPattern`; the ghost cannot read it. Unsupported.
- [ ] VS Code 1.146.0: readable as `native-edit-context` Edit, but `FieldKind::Code` is classified sensitive by `PrivacyPolicy`, so the ghost is suppressed by policy. Policy-blocked, not a pass.
- [ ] Word 2007 12.0.4518.1014 (32-bit): focus is a `_WwG` Pane with no `TextPattern`; the ghost cannot read the document. 64-bit Word is unavailable on this host.
- [ ] Line-end `Ctrl+Z` after accept: Notepad/Notepad++/Chrome/Edge undid the whole synthetic line under SendInput (host undo grouping). The suffix case restored the base. Re-check with real keystrokes before claiming the undo gate.
- [x] New-build TSF payload `6D6A463AE3D878083E172825BED3094520F19894ACA13DE1D909E69BC5735A7E` installed: Avro `ami bhalo achhi ` produced `আমি ভালো আছি ` (U+0986 U+09AE U+09BF U+0020 U+09AD U+09BE U+09B2 U+09CB U+0020 U+0986 U+099B U+09BF U+0020), and Bijoy `jd`/`cjf`/`gf`/`jgk` produced `কি`/`কো`/`আ`/`ক্ত`; the US keyboard was restored.
- [x] TSF Avro in a Chrome textarea: `ami ` produced `আমি ` (U+0986 U+09AE U+09BF U+0020); the US keyboard was restored. Gmail-compose TSF was not run.
- [ ] TSF English candidate UI: the `Lekhok English (suggestions)` profile activated and `abc ` passed through, but `ba` + Tab inserted a literal tab; no candidate appeared because `EnglishSuggester` starts empty and the TSF service does not seed it.
- [ ] Signed build: `WINDOWS_CERTIFICATE_PFX_BASE64` and `WINDOWS_CERTIFICATE_PASSWORD` are absent.
- [ ] WhatsApp Desktop and Slack: not installed/skipped.

---

## 2026-12-31 — correction-aware fast AI suggestions (local + BYOK smoke in Notepad/Notepad++)

Run on Windows 11 x64, Rust 1.100.0, Node 26.13.0, debug build 29,698,048 bytes (2026-12-31 16:23), OpenCode Go `deepseek-v4.1-flash-fast` (BYOK). No compatibility row becomes **Verified**.

- [x] Core tests: **222 passed / 2 ignored** (`cargo test --manifest-path core/Cargo.toml --all-targets`).
- [x] Desktop Rust tests: **248 passed / 5 ignored** (`cargo test --manifest-path desktop/src-tauri/Cargo.toml`).
- [x] Editor build + npm tests: `npm run build` PASS, **121 tests passed**.
- [x] `split_assist` rejects rewrites, token splits, script switches and no-ops, and returns span edits + continuation for English and Bengali.
- [x] OS ghost uses one correction-aware `AiAction::Assist` request; AI fix chips are span-scoped, non-overlapping with local fixes, and the continuation is cached under the corrected line only.
- [x] Editor AI chips/continuation use the corrected tail; the AI ghost appears only with no local suggestion, no pending chip and editor text equal to the corrected form; typing/Esc clears it; Tab appends the exact previewed suffix.
- [x] Instruction parity: cloud `Assist` and local `Assist` use the supplied ghost instruction; Qwen3 `/no_think` stays at the end of the user turn; `Continue` keeps its built-in task and appends custom text.
- [x] Local packs use bounded line-sized budgets (`ghost_token_budget`, `proofread_token_budget`); cloud keeps the 512-token ceilings after a live 63-token budget produced empty `TokenLimit` answers from `deepseek-v4.1-flash-fast` and `gpt-6-luna`.
- [x] Accept delete-phase hardening: chunked UIA-verified Backspaces (`delete_for_accept`/`delete_progress`) and assist polling paused during an accept (`ACCEPTING`/`AcceptingGuard`); unit tests added.
- [x] Live BYOK OS ghost (2026-12-31): `AI request model="deepseek-v4.1-flash-fast" max_tokens=512` → `AI done ok=true first_token=Some(1108–1217 ms) total=1167–1273 ms` in steady runs (one cold run `6093 / 6117 ms`), one request per pause; Notepad 11 overlay showed `[ Their → They're ] AI FIX` above `Their going to the park`.
- [x] Live Notepad++ 8.6.2: Tab accept applied `Their going to the park` → `They're going to the park` exactly (Scintilla line lengths 23→20→17→14→11→8→5→3 then 25); next automatic request (base 25) completed `ok=true first_token=1346 ms total=1356 ms` and offered the closing period from the corrected text.
- [x] Notepad 11 accept caveat recorded: the host dropped part of the synthetic Backspace burst; accept now deletes in verified 3-key chunks but Notepad 11 synthetic accept remains unverified (scratch document was closed without saving).
- [x] Gate: mobile core 165; FFI 12 / 1 ignored + 2 conformance; windows-ime 23; bench 10 tests + `--check` PASS (175 samples p50 0.005 / p95 0.059 / p99 0.276 ms; typos/grammar 100%, LID 99.1%); Android `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21); privacy, Android core sync, `verify-version 0.1.39-preview`, `cargo fmt --check` (six) PASS.
- [ ] Live local-model measurement (no `.lekhokmodel` pack installed on this host).
- [ ] Full-window editor live UI check, Chrome/Word checks, and a clean-profile installed-artifact run; no row Verified.
- [ ] Windows 11 Notepad AI-fix accept reliability beyond the Notepad++ result.

---

## 2026-12-11 — local-model memory (local)

Run on Windows 11 Pro 10.0.26200, i7-8700K, 16 GB, Intel UHD 630 (driver
31.0.101.2140), Qwen3 0.6B Q8_0. Probe-only record; no compatibility row
becomes **Verified**.

- [x] Probe reports working set before load, loaded, peak and after unload.
- [x] CPU: 4 MB before, **1,125 MB loaded**, **1,126 MB peak**, **8 MB after
      unload**.
- [x] Vulkan: 4 MB before, **1,679 MB loaded**, **1,756 MB peak**, **243 MB
      after unload** (driver retains memory).
- [x] Idle unload releases the CPU model memory; the Vulkan path retains ~243 MB.
- [x] Trace: `bench/traces/local-model-2026-12-11.json`.
- [ ] The ≤250 MB Tier 1 memory gate: **not met** by the 0.6B candidate.
- [ ] Battery impact; a smaller Tier 1 memory measurement; a named-app run.

---

## 2026-12-11 — desktop caret menu clipboard and keys (local)

Run on Windows 11 Pro 10.0.26200, Rust 1.100.0, Node 26.13.0. Local code/build
record only; no compatibility row becomes **Verified**.

- [x] Desktop Rust tests: **62 passed / 3 ignored** (+2: clipboard eligibility
      and char-bounded trimming).
- [x] `npm run build` and `npm test`: **build PASS; 3 tests passed**.
- [x] `cargo fmt --check` passed.
- [x] Clipboard fallback is an explicit checkbox, enabled only for an empty
      field, trimmed and bounded to 4,000 characters.
- [x] Clipboard text uses the same privacy/secret guards as field text and is
      never stored.
- [x] Enter runs the selected mode; Esc closes the menu.
- [x] The menu keyboard hook exists only while the menu is visible and is
      removed on hide, run, app switch, disabled setting, sensitive field, or no
      focused surface.
- [x] Other keys close the menu and continue into the app; modifier-only keys
      are ignored.
- [x] Closing or re-showing the menu drops an in-flight model result.
- [x] Installer bundle verification: **PASS**; `Lekhok_0.1.3_x64-setup.exe`,
      11,083,492 bytes, SHA-256
      `2B4D3FC530DBAA3E9290F66757953B68610C6D0867D91B596F002EB4E5444E5E`;
      staged TSF DLL `30E05547…75581`. Unsigned preview.
- [ ] Live Notepad/Chrome/Word focus/caret check with clipboard and Enter/Esc.
- [ ] A real clipboard source containing links/emails/cards is refused in a
      named app.

---

## 2026-12-10 — desktop Vulkan runtime and cache reuse (local)

Run on Windows 11 Pro 10.0.26200, i7-8700K, 16 GB, Intel UHD 630 (driver
31.0.101.2140), Rust 1.100.0, Node 26.13.0. This is a local code/build and
measurement record; no compatibility row becomes **Verified**.

- [x] Desktop Rust tests: **60 passed / 3 ignored** (+6 passed: two cache-reuse
      tests and four runtime-layout tests; +2 ignored: perf and fallback probes).
- [x] `npm run build` and `npm test`: **build PASS; 3 tests passed**.
- [x] `cargo fmt --check` passed.
- [x] Core **156 passed / 2 ignored**; mobile core **132 passed**; FFI **12 unit
      + 2 conformance / 1 ignored**; Windows IME **23 passed**.
- [x] Bench `--check`: **PASS**; next-word top-1 0.0% (post-seed-removal floor,
      not an accuracy result); typo/grammar 100%; LID 99.1%; p95 0.005 ms.
- [x] Android `:app:assembleDebug` (JDK 21): **BUILD SUCCESSFUL**.
- [x] `scripts/check-android-privacy.ps1`: **PASS**.
- [x] Vulkan runtime committed: six DLLs plus `LICENSE`/`SOURCE.txt`; every
      hash recorded; `scripts/fetch-windows-llama-vulkan.ps1` reproduces the
      folder from the pinned `b12359` asset.
- [x] Both runtime layouts are accepted; `libomp.dll` loads before
      `ggml-base.dll`; plugin DLLs are registered by ggml, not raw-loaded.
- [x] `gpuActive` reports the actual backend after load/fallback.
- [x] Cache reuse: a verified GGUF is hashed once per session and reused; a
      tampered or truncated cache is re-extracted.
- [x] CPU measured: warm first token **62 ms**, **16.02 tok/s** decode.
- [x] Vulkan measured: warm first token **88 ms**, **11.62 tok/s** decode,
      `gpu_active=true`. The Intel iGPU is slower than the CPU for this model.
- [x] Live GPU-toggle fallback without a Vulkan directory: **PASS**,
      `gpu_active=false`, non-empty output.
- [x] Installer bundle verification: **PASS**; `Lekhok_0.1.3_x64-setup.exe`,
      11,091,012 bytes, SHA-256
      `1F1A97082AF48A6D1B247ADAB658D01B9217814A8F351B261479D6151C6DEA7D`;
      Vulkan files, `LICENSE` and `SOURCE.txt` are in the generated NSIS script.
      Unsigned preview (no `WINDOWS_CERTIFICATE_PFX_BASE64`).
- [ ] Named-app UI run for the local model.
- [ ] Publisher signature (blocked on the certificate).
- [ ] Discrete-GPU measurement; RSS/battery; model quality corpus.

---

## 2026-12-04 — Gate 1 automatable gate (branch feat/remove-seed-dictionary)

Run on Windows 11 Pro 10.0.26200, branch `feat/remove-seed-dictionary`
(`34005ba`), Rust 1.100.0, Node 26.13.0, JDK 21. Parallel Cargo jobs used
isolated `target-parallel/*` dirs. This is a **code/build gate only**; no
compatibility row becomes **Verified**.

- [x] Core `cargo test --all-targets`: **156 passed / 2 ignored** (ignored tests
      hit public OpenCode Zen/Go endpoints).
- [x] Bench `--check`: **PASS**; 175 samples, p50 0.002 ms, p95 0.005 ms, p99
      0.014 ms; typos/grammar 100%; LID 99.1%. Next-word top-1 **0.0%**
      (held-out/English/domains 0.0%) — seed removal reset next-word floors to 0;
      expected empty-Tier-0 state, not a quality claim. PASS covers crash-free
      execution, corpus size, typo, grammar, LID and latency only.
- [x] FFI: **12 unit + 2 conformance passed / 1 ignored**.
- [x] Desktop `npm run build` + `cargo test`: **build PASS; 37 passed / 1
      ignored**. Ignored real-GGUF smoke needs `LEKHOK_LLAMA_DIR` /
      `LEKHOK_TEST_MODEL_PACK`; no pack present, not run.
- [x] Windows TSF IME: **23 passed**.
- [x] Mobile core `--no-default-features`: **132 passed**.
- [x] Caret icon: **21 unit passed**; ignored native-window contract re-run with
      `--ignored`: **1 passed**.
- [x] `npm test`: **3 passed**.
- [x] Android `:app:assembleDebug` (JDK 21): **BUILD SUCCESSFUL**.
- [x] All six Cargo `fmt --check` gates: **PASS**.
- [x] PowerShell parse over all 23 `*.ps1`: **0 failures**.
- [x] `scripts/verify-tsf-bundle.ps1`: **PASS**; `Lekhok_0.1.3_x64-setup.exe`,
      installer SHA-256 `A6267E43BA0E39E50D14E403E66D919D14DB353F3AE946B0EC47332CF77D7453`,
      payload/release SHA-256 `3068EB28C883A2B24F16C72ABC748D8DC5FD4A3005B39C045B3327E9BC8566C2`,
      postinstall + preuninstall hooks present.
- [x] `scripts/check-android-privacy.ps1`: **PASS** (no network permission, no
      cleartext traffic, overlay permission explicit).
- [x] `cargo deny check` (0.22.3) on all five manifests: **PASS** —
      advisories/bans/licences/sources clean after `url` 2.5.8→2.5.9,
      `cookie` 0.18.2→0.18.3, `zip` 2.6.1→9.9.0 and the `deny.toml` policy
      additions.
- [x] SBOM review: **PASS** — 781 components, 532 unique, 5/5 manifests,
      0 unlicensed, 0 outside the allow-list.
- [x] Automated WCAG contrast audit: **PASS** — 87 pairs over three themes,
      0 below threshold, 6 border pairs for manual 1.4.11 judgement.
- [x] Reproducible build: **PASS** — two clean builds of `lekhok_ime.dll`
      byte-identical, SHA-256 `41E9B6B8…C63068F6C9` (`-C link-arg=/Brepro`).
- [ ] Manual/physical gate (needs VM/apps/devices/keys): clean-profile TSF
      install/uninstall/rollback; Notepad/Gmail/Word ten checks; direct-Bengali
      host matrix (64-bit Word, Gmail/Chrome, 32-bit, elevated, secure desktop);
      live TSF English candidate UI; caret-icon app/password matrix; authenticated
      BYOK Zen/Go with real user key; Phase 2 runtime gates (model UI, RSS/battery, ARM64, publisher
      signatures, quality corpus); licensed EN/BN corpora; release
      signing/`RELEASE_REPO_TOKEN`/auto-update/rollback; manual WCAG 2.2 AA
      audit with screen-reader scripts.

---

## 2026-12-04 — assurance gates (branch feat/remove-seed-dictionary)

Same machine and branch as the Gate 1 run above, `cargo-deny` 0.22.3.
Assurance only: no compatibility row becomes **Verified**.

- [x] `cargo deny check` on `core`, `core-ffi`, `bench`,
      `desktop/src-tauri` and `windows-ime`: **PASS** (advisories, bans,
      licences, sources). Remediated before the pass: `url` 2.5.8→2.5.9
      (RUSTSEC-2026-0592), `cookie` 0.18.2→0.18.3 (RUSTSEC-2026-0594), `zip`
      2.6.1→9.9.0 (six RUSTSEC IDs); added `CDLA-Permissive-2.0` and
      `allow-wildcard-paths` to `deny.toml`; added `license`/`publish`
      metadata to three workspace crates; fixed `scripts/audit.ps1` for the
      cargo-deny ≥ 0.22 global `--manifest-path`.
- [x] Zip 9 call-site update in `desktop/src-tauri/src/local_model.rs`
      (`ZipEntry::name()` now returns `Result<Cow<'_, str>, ZipError>`);
      desktop tests **37 passed / 1 ignored** after it.
- [x] `scripts/sbom.ps1` → `scripts/sbom-review.mjs`: **PASS**; 781
      components, 532 unique, 5/5 manifests, 0 unlicensed, 0 outside the
      allow-list, 149 multi-version informational. Output is UTF-8 without
      BOM.
- [x] `scripts/contrast-audit.mjs`: **PASS**; 87 pairs across the dark,
      light and colorful token sets, 0 below threshold, 6 `--line` borders
      flagged for manual 1.4.11 judgement. Token fixes: light `--muted`,
      light `--focus-border`, colorful `--accent`/`--accent-soft`.
- [x] `scripts/reproducible-build.ps1`: **PASS**; two clean release builds of
      `lekhok_ime.dll` byte-identical,
      SHA-256 `41E9B6B885BD32CD01BB27EB4FF1764FEEA8BEF2E292E1782BC550C63068F6C9`,
      after adding `-C link-arg=/Brepro` (the 20-byte delta was the PE
      timestamp and PDB RSDS GUID).
- [ ] Manual WCAG 2.2 AA audit: focus order/visibility, target size,
      screen-reader scripts, and the six border-pair judgements. Needs a real
      UI pass; not run.
- [ ] Bench `--check` re-run: skipped deliberately — no prediction code
      changed in this slice (lockfile patch only).

---

## 2026-12-07 — desktop caret action menu

- [x] Desktop Rust tests: **54 passed / 1 ignored** (+1: caret mode instructions).
- [x] `npm run build` and `cargo fmt --check` passed.
- [x] Clicking the caret icon no longer requires a text selection.
- [x] `caret-menu` is non-activating and anchored below the caret.
- [x] Eight modes build strict rewrite/continuation instructions.
- [x] Run uses the configured local or cloud source, shows progress and paints
      the normal ghost/fix chip.
- [x] Disabled apps and sensitive fields are refused before and during the call.
- [ ] Live focus/caret test in Notepad, Chrome/Gmail and Word.
- [ ] Clipboard fallback and Enter/Esc in the non-activating panel.

## 2026-12-07 — desktop ghost activity metrics

- [x] Desktop Rust tests: **53 passed / 1 ignored** (+1: counters/percentiles).
- [x] `npm run build` and `cargo fmt --check` passed.
- [x] Shown/accepted/word-accepted/dismissed and per-app counters.
- [x] Model started/completed/cancelled/failed counters.
- [x] First-token p50/p95 over the last 128 local samples.
- [x] Settings shows Refresh/Reset; counters are session-only.
- [ ] Real ghost session with a local model.
- [ ] Persist daily/weekly stats (not included).

## 2026-12-07 — desktop per-app tone

- [x] Desktop Rust tests: **52 passed / 1 ignored** (+1: style lookup).
- [x] `npm run build` and `cargo fmt --check` passed.
- [x] Per-app tone select persists; neutral is the default and is not stored.
- [x] Rust normalises app ids and whitelists styles, cap 64.
- [x] The ghost instruction appends the selected tone.
- [ ] Real model tone check in Notepad, Chrome/Gmail and Word.
- [ ] Free-form per-app instructions (not included).

## 2026-12-07 — desktop GPU offload plumbing

- [x] Desktop Rust tests: **51 passed / 1 ignored** (+1: GPU layers require both
      the toggle and the Vulkan runtime).
- [x] `npm run build` and `cargo fmt --check` passed.
- [x] Toggle persists; default off; CPU remains the default.
- [x] Runtime prefers a Vulkan directory only when the toggle is on and
      `ggml-vulkan.dll` exists.
- [x] Model load retries with 0 layers if GPU load fails.
- [x] Status shows CPU / Vulkan GPU / fallback.
- [ ] Bundle and sign the Vulkan llama.cpp runtime.
- [ ] Measure GPU vs CPU prefill, first token and decode on real hardware.
- [ ] Confirm a no-Vulkan machine falls back cleanly.

## 2026-12-07 — desktop window context

- [x] Desktop Rust tests: **50 passed / 1 ignored** (+1: reference includes
      window context and excludes the focused line).
- [x] `npm run build` and `cargo fmt --check` passed.
- [x] Opt-in toggle persists; default off.
- [x] Reads the focused control's visible UIA ranges, cap 1 200 chars, cached
      ~900 ms.
- [x] Window text is in the AI key and the final stale check.
- [x] Exact reference preview in Settings.
- [ ] Live reply-thread check (name from quoted message).
- [ ] Incognito/sensitive-field/disabled-app exclusion in a named app.
- [ ] Preview text matches the payload byte-for-byte in a live field.

## 2026-12-07 — desktop model cache and 4K context

- [x] Desktop Rust tests: **49 passed / 1 ignored** (+1: common-prefix run).
- [x] `cargo fmt --check` passed.
- [x] KV cache keeps the shared prompt prefix; stale suffix removed and last
      shared token re-decoded for correct logits.
- [x] Missing `llama_memory_seq_rm` falls back to a full clear/decode.
- [x] Context raised to 4 096; prompt limit 3 800.
- [ ] Real model with changing prompts and a cache hit.
- [ ] Prefill and first-token latency before/after.
- [ ] Cancel during prompt prefill and next-call cache validity.

## 2026-12-07 — desktop streaming ghost

- [x] Desktop Rust tests: **48 passed / 1 ignored** (+1: busy runtime refuses
      streaming without blocking).
- [x] `cargo fmt --check` passed; web build unchanged and still passes.
- [x] Local generation streams token pieces through a callback; the ghost
      repaints merged partials at ≤70 ms intervals.
- [x] A shared cancel flag is set on field change, hide, pause, accept and app
      switch; prefill/decode check it.
- [x] Partials go through the same base/suffix/privacy gate.
- [ ] Real local-model streaming through the ghost.
- [ ] Cancellation by typing in a named app.
- [ ] First-token latency measurement and partial accept.

## 2026-12-06 — desktop curated model catalog

- [x] Desktop Rust tests: **47 passed / 1 ignored** (+3: catalog shape,
      RAM recommendation, generated pack verifies and extracts).
- [x] `npm run build` (tsc) passed; `cargo fmt --check` passed.
- [x] Catalog entries carry exact bytes, SHA-256, licence, languages and RAM.
- [x] Recommendation tiers: <6 GB → 0.6B; 6–16 GB → 1.7B; 16 GB+ → 4B.
- [x] A generated catalog pack passes the existing verifier and extracts the
      model.
- [ ] Real 0.6–2.5 GB download and resume/abort path.
- [ ] UI click path (Install → progress → installed) in the running app.
- [ ] llama.cpp inference with a catalog-installed model.

## 2026-12-04 — desktop assist learning

- [x] Desktop Rust tests: **44 passed / 1 ignored** (+2: sentence extraction and
      guards, length cap).
- [x] `npm run build` (tsc) passed; `npm test` **3 passed**; `cargo fmt --check`
      passed.
- [x] Learning is off by default; the toggle persists in desktop settings.
- [x] Only new text appended to a focused line is considered; the sentence must
      end in `. ! ? ।`, be 4–60 words and at most 300 chars.
- [x] Incognito, sensitive fields, disabled apps, links, emails, card runs and
      long tokens are refused; the same sentence is not learned twice.
- [x] Learned text lands in the existing profile and is reviewable/forgettable
      in the editor.
- [ ] Live check of learning in Notepad/Word/Chrome, incognito exclusion, and
      the Learned-here review after an external sentence.
- [ ] Encrypted profile at rest (gap A.2.1) remains open.

## 2026-12-04 — desktop app coverage

- [x] Desktop Rust tests: **42 passed / 1 ignored** (+1: explicit allow-list
      matching is case-insensitive and does not enable an app by absence).
- [x] `npm run build` (tsc) passed; `npm test` **3 passed**; `cargo fmt --check`
      passed.
- [x] Unknown apps are silent until enabled; the engine veto list still wins.
- [x] Settings lists detected apps (id + display name only, capped at 64) and
      can enable/disable any of them; the allow-list persists.
- [x] The caret AI icon uses the veto list, not the ghost allow-list.
- [ ] Live check of discovery and enable/disable in Notepad, Word and Chrome.

## 2026-12-04 — ghost inline parity slice

- [x] Desktop Rust tests: **41 passed / 1 ignored** (+4: chord matching and
      round-trip, choice normalisation, language mapping, length instruction).
- [x] `npm run build` (tsc) passed; `cargo fmt --check` passed.
- [x] Settings persist `cycleKey`; accept/word/dismiss/cycle chords normalize and
      fall back on a physical-chord collision during save.
- [x] The ghost keeps up to three ranked offers; Alt+→ cycles and the overlay
      shows `1/3`.
- [x] The ghost sends the Settings English/Bengali lock instead of always Auto.
- [x] A missing caret rect suppresses the ghost instead of painting at the
      window's previous position.
- [x] Short/Medium/Long changes the model instruction, not only the clamp.
- [x] A busy local model retries once instead of dropping the ghost silently.
- [ ] Live UI check of alternatives/cycle, chord swallowing, language lock and
      caret-unknown suppression in Notepad, Word and Chrome/Gmail.

## 2026-12-04 — ghost-inline parity settings

- [x] Desktop Rust tests: **35 passed / 1 ignored** (+3 tests: key map,
      word-boundary length clamp, length ordering).
- [x] `npm run build` (tsc) passed; `npm test` **3 passed**.
- [x] Settings model: accept/next-word/dismiss keys, opacity, bold, palette,
      length, delay, incognito, and local/remote model source persist and
      normalize on save.
- [ ] Live UI check of rebinding (e.g. Enter to accept), ghost opacity/palette,
      short/medium/long length, and incognito in Notepad, Word and Chrome/Gmail.
- [ ] Local-pack ghost inference live check with a verified `.lekhokmodel` pack.

### 2026-12-04 — host font match and prose PII guard

- [x] Desktop Rust tests: **37 passed / 1 ignored** (+2: host font sanitising and
      point-to-pixel conversion; prose PII guard).
- [x] `cargo fmt --check` passed and the desktop crate compiles with the UIA
      Variant features.
- [ ] Live check that the ghost matches the host face in Notepad, Word and a
      browser field (font family, weight, italic, underline, size).
- [ ] Live check that a line with a link, email or card number shows Tier 0 but
      receives no model continuation, local or remote.

---

## 2026-11-24 — integrated Windows slice

- [x] Final gates: core **158 passed / 2 ignored**; mobile core **134 passed**;
      desktop **32 passed / 1 ignored** (the ignored real-model smoke passed
      separately); Windows IME **23 passed**; caret icon **21 unit tests passed**
      plus the manually run ignored native-window contract; FFI **12 unit + 2
      conformance passed / 1 ignored**; web build + **3 tests**; Android debug
      build; all Cargo format checks and PowerShell parse checks.
- [x] Bench gate **PASS**: p95 **0.779 ms**, held-out top1 **7.5%**, typos and
      grammar **100%**, LID **99.1%**. *(Pre-removal: measured with the seed
      dictionaries present. Those were deleted on 2026-11-25; a fresh profile
      now scores 0.0% next-word.)*
- [x] Bijoy Classic Unicode persisted `unibijoy` profile, pure-composer rules,
      exact Backspace, no AltGr, and the zero-width TSF fix. Notepad clipboard
      codepoints passed for `dj `, `cjf `, `gf `, `jgk `, Avro, and English;
      Bengali UIA `?` rendering is not authoritative.
- [x] Current installed/staged TSF DLL SHA-256
      `A7928D76D0C5ACF4A8F5E02CF059A36384756FEBC9D545C5BA66DCAC4A0D542D`;
      Avro/Bijoy/English strings present; `status.ps1` GUID summary fixed;
      stale staged payloads rejected by `verify-tsf-bundle.ps1`.
- [x] OpenCode Zen/Go no-key catalogs: **HTTP 200 / 108 models** and
      **HTTP 200 / 37 models**; both ignored core catalog tests passed. One
      shared `opencode-api-key` account and schema-2 legacy migration are in
      place.
- [x] Windows `.lekhokmodel` verification, multi-pack store/select/remove,
      llama.cpp `v1.0.0` (`b1b770d`) x64 inference, and idle unload; real
      English/Bengali rewrite smoke passed in **184.68 s**.
- [x] Native caret icon visible at the caret in live app/Notepad, focus
      preserved on first clean app run, and click foregrounded
      `lekhok-desktop`.
- [x] Final unsigned NSIS preview: 4,943,136 bytes, SHA-256
      `7991E8440D894E14D1775BDE2C6994F58894912DEDD2D3F65F40BF6EF50957EC`;
      `verify-tsf-bundle.ps1` passed and the generated NSIS script contains the
      TSF payload plus all llama.cpp DLLs, `LICENSE`, and `SOURCE.txt`.
- [ ] Still unverified: keyed Zen/Go inference, full Gmail/Word workflows,
      clean-profile installer, desktop model-pack UI, caret icon in
      Word/Chrome/password fields, peak RSS, battery, ARM64, publisher
      signatures, model quality corpus, and stable signing.

No compatibility workflow is marked **Verified**; the checks above are scoped
evidence, not the full ten-check app matrix.

---

## 1. Shared core and transliteration

### Done

- [x] Core engine tests, final integrated gate: **158 passed, 2 ignored**.
- [x] Deterministic tie-breaking for equal-scoring predictions.
- [x] High-confidence-only finished-word spelling correction.
- [x] Punctuation-preserving `review_line`.
- [x] Avro phonetic rules with **94 conformance assertions**.
- [x] Common-word dictionary for forms pure rules cannot reach
      (`dhonnobad` → ধন্যবাদ, `school` → স্কুল, `bhalo` → ভালো).
- [x] Historical UniBijoy positional layout and composition rules (superseded by the Bijoy Classic Unicode composer below; persisted id remains `unibijoy`).
- [x] Bijoy Classic Unicode pure composer: pre-base vowels, `g` conversion,
      conjuncts, reph/phalas, exact Backspace, and direct input without AltGr;
      the persisted `unibijoy` setting selects TSF profile GUID
      `{B47D2E19-6A83-4C05-9F1D-3E8A5C7B2D64}`.
- [x] Bengali typo slice: 12 cases at 100% precision/recall.
- [x] Bengali grammar slice: 13 cases at F0.5 1.000.
- [x] FFI surface tests: **12 unit + 2 conformance passed + 1 ignored long-run**,
      including a 10,000-request CI differential, a scheduled 100,000-request
      nightly run, and a panic-isolation recovery test.
- [x] Offline IME build excludes the AI/network feature
      (`lekhok-core` with `default-features = false`); mobile-core tests:
      **134 passed** in the final integrated gate.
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
- [ ] Shared cross-platform conformance corpus for Avro and Bijoy Classic Unicode.

---

## 2. Benchmark and quality gates

### Done

- [x] Phase 0 corpus: **137 next-word / 38 typo / 50 grammar** cases.
- [x] English next-word top-1 **96.6%**, top-3 **98.3%**, MRR **0.975**.
- [x] Held-out top-1 **7.5%**, top-3 **15.0%**, MRR **0.113**.
- [x] Typos: precision **100%**, recall **100%**.
- [x] Grammar: precision **100%**, recall **100%**, F0.5 **1.000**.
- [x] Final integrated latency (2026-11-24): **p95 0.779 ms**; bench gate
      **PASS**. Earlier local measurements (p50 0.107 ms, p95 0.618 ms,
      p99 0.650 ms) are retained as history, not the current gate result.
- [x] LID/code-switch: 40 cases / 117 tokens at **99.1%**; mixed 14/14.
- [x] Domain coverage: **20 synthetic slices / 60 cases** (avg top-1 3.3%).
- [x] Cold start: p50 **0.560 ms**, p95 **0.643 ms**; first predict p50 **0.007 ms**; RSS **4.8 MB**.
- [x] Dated competitor scorecard (`docs/competitor-scorecard.md`, 27 sources).
- [x] Gate result: **PASS**.
- [x] Baseline and thresholds are stored in the repo.
- [x] Reproducibility: two evaluations of the same corpus produce an identical
      quality fingerprint (latency/timestamp excluded); the reproducibility
      test passes.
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

- [x] Desktop tests, final integrated gate: **32 passed, 1 ignored**; the
      ignored real-model smoke was run separately and passed.
- [x] English inline ghost suggestion verified (`I will get ba` → `bad`).
- [x] Tab accepts the ghost suggestion.
- [x] Inline ghost text only; no suggestion strip.
- [x] Writing-language “বাংলা” selection follows phonetic typing.
- [x] Desktop settings persist in `desktop-settings.json`.
- [x] Avro/Bijoy Classic Unicode selector exists in the playground (stored positional value is `unibijoy`).
- [x] AI configuration exists; Ollama `qwen2.5:0.5b` is reachable.
- [x] `Ctrl+Alt+A` opens the AI actions panel and focuses the action picker.
- [x] Web UI builds with `npm run build`; **3 tests passed** in the final gate.
- [x] Desktop app builds and tests locally.
- [x] NSIS installer includes the TSF payload (`tsf-payload/lekhok_ime.dll` and
      scripts) and install/uninstall hooks; `scripts/verify-tsf-bundle.ps1`
      passed on the earlier build, generated `installer.nsi` was inspected, and
      that installer SHA-256 was `70C13F55...F386BE`. The final slice repaired
      stale-payload acceptance in the verifier; see the current DLL evidence
      below.
- [x] `install.ps1 -SourceDll … -VerifyOnly` validates the staged DLL without
      copying or touching the registry; the earlier check recorded SHA-256
      `65468B74…E8FF`.
- [x] Current installed/staged release DLL SHA-256
      `A7928D76D0C5ACF4A8F5E02CF059A36384756FEBC9D545C5BA66DCAC4A0D542D`;
      binary strings include Avro, Bijoy, and English. `status.ps1` GUID summary
      bug fixed; `verify-tsf-bundle.ps1` rejects stale staged payloads.
- [x] OpenCode is one provider with Zen/Go lanes and the shared Credential
      Manager account `opencode-api-key`; schema-2 migration preserves old
      config and safely migrates legacy `ai-api-key`; official endpoints and
      session/`User-Agent` headers are implemented.
- [x] No-key OpenCode catalog discovery: Zen **HTTP 200 / 108 models**, Go
      **HTTP 200 / 37 models**; ignored core tests for both lanes passed.
- [x] Windows `.lekhokmodel` parity: exact two-entry ZIP verification with
      SHA-256, size, schema, RAM, language, and capability checks; multi-pack
      store/select/remove; bundled llama.cpp `v1.0.0` (`b1b770d`) x64 DLLs;
      lazy explicit-action inference and idle unload.
- [x] Real Windows model smoke passed in **184.68 s**: English rewrite and
      Bengali rewrite **আমি আজ খুব খুশি।** → **আমি অত্যন্ত আনন্দিত।**.
- [x] Native caret AI icon: **21 unit tests passed**; ignored Windows
      native-window contract test run manually and passed. Live app/Notepad:
      icon visible at caret, focus preserved on first clean app run, click
      foregrounded `lekhok-desktop`.

### To do later

- [ ] Re-verify desktop playground **live per-letter** Bengali conversion
      end to end.
- [ ] Verify BYOK inference end to end with a real user key and the live assist
      UI; no key was supplied for the OpenCode Zen/Go inference check.
- [ ] Test the caret-adjacent AI chip in Word, Chrome, Edge, WhatsApp Desktop,
      and password/sensitive fields; fail-closed metadata/unit tests exist, but
      the sensitive-field UI check was not run.
- [ ] Run the live TSF English suggestion UI check and record the five-app
      compatibility matrix; the profile/candidate path is implemented.
- [ ] Verify the opt-in “Write anywhere” UIA overlay in a third-party app.
- [ ] Verify the floating typing bar and global shortcut UX.
- [ ] Test desktop English/Bengali suggestions after the core rewrite.
- [x] Bundled TSF install on the host: NSIS `/S` exit 0; all three profiles and
      input tips registered at the English-profile checkpoint; reinstall after
      uninstall also exit 0.
- [x] Bundled TSF uninstall: HKLM CLSID/TIP, HKCU flags and input tips removed;
      `%LOCALAPPDATA%\Lekhok\IME` remained because a loaded DLL held it.
- [x] Notepad clipboard-codepoint checks (2026-11-24): `dj ` → `U+0995 U+09BF
      space` (কি), `cjf ` → `U+0995 U+09CB space` (কো), `gf ` → `U+0986 space`
      (আ), `jgk ` → `U+0995 U+09CD U+09A4 space` (ক্ত); Avro
      `ami bhalo achhi ` produced correct Bengali codepoints and English
      `abc ` produced `abc`. Notepad UIA renders Bengali as `?` in this
      automation, so codepoints are authoritative.
- [x] Earlier Notepad + Avro: `ami bhalo achhi ` → **আমি ভালো আছি**; Backspace
      and `?` checked. UniBijoy `jd ` → **কি**.
- [ ] Full ten-check Notepad document-body workflow, including ghost accept,
      suffix preservation, and `Ctrl+Z`; the scoped checks above do not make the
      compatibility workflow Verified.
- [x] WPS Office 64-bit: `jd ` → **কি** (supplemental, not Microsoft Word).
- [x] Chrome contenteditable: `jd ` → **কি** (supplemental; Gmail not signed in).
- [ ] Windows Sandbox is **not** a valid TSF registration target: attempts 1–3
      failed at registration. Do not use it for this gate.
- [ ] Gmail signed-in compose-body check.
- [ ] 64-bit Microsoft Word check (Word 2007 on this host is 32-bit and cannot
      load the 64-bit TSF DLL).
- [ ] Desktop model-pack UI, peak RSS, battery impact, ARM64, publisher
      signatures, and a model quality corpus.
- [ ] Test on a clean Windows user profile.

---

## 4. Windows TSF IME (historical legacy tooling — removed from installer 2027-01-01)

### Done

- [x] Release DLL builds (`lekhok_ime.dll`).
- [x] Installed at `%LOCALAPPDATA%\Lekhok\IME\lekhok_ime.dll`.
- [x] HKLM COM registration and `ThreadingModel=Apartment`.
- [x] Three TSF profiles registered under `en-US`:
      Avro `{9C2E4D71-3B5A-4F08-A6D2-8E1B7C5F0A93}`,
      Bijoy Classic Unicode/`unibijoy`
      `{B47D2E19-6A83-4C05-9F1D-3E8A5C7B2D64}`, and the English suggestions
      profile.
- [x] Avro and Bijoy profiles enabled in HKCU (`Enable=1`); the English input
      tip is present in the `en-US` input list.
- [x] `status.ps1` reports the install; its GUID summary bug is fixed.
- [x] Installer UAC flow works for the machine-wide registration.
- [x] Persisted `unibijoy` setting selects the Bijoy Classic Unicode TSF profile
      GUID; zero-width TSF composition fixed in `windows-ime/src/edit.rs`.
- [x] Avro live conversion in a real RichEdit control:
      `ami` → আমি, `bangla` → বাংলা, `bhalO` → ভালো, `bybohar` → ব্যবহার,
      `orrko` → অর্ক, `aZDmin` → অ্যাডমিন, `k,,` → ক্.
- [x] Backspace recomposes: আমি → আম → আ → empty.
- [x] Boundary keys commit correctly: Space, `?`, Enter (CRLF).
- [x] UniBijoy live: `jd` → কি, Backspace → ক, Space commits.
- [x] Earlier Win+Space cycle before the English profile: US → Avro → UniBijoy
      → US. The current three-profile live switching sequence is not separately
      verified.
- [x] English passthrough on US: `abc` → `abc`.
- [x] Third-party **Chrome** test:
      Avro `ami` → আমি, `bangla` → বাংলা, `k,,` → ক্;
      UniBijoy `jd` → কি; US `abc` → `abc`.
- [x] Release rebuilt with the final common-word dictionary and reinstalled.
- [x] Dictionary verified with the installed release:
      `ami bhalo achhi` → আমি ভালো আছি, `dhonnobad` → ধন্যবাদ,
      `school` → স্কুল.
- [x] Earlier uninstall → reinstall end to end: input tips removed/restored,
      HKLM registration removed/recreated, folder removed/restored in that run.
- [x] Installer hot-replaces a loaded DLL by retiring it to
      `lekhok_ime.old-<timestamp>.dll`, so new processes pick up the new build.
- [x] Final Windows IME suite: **23 passed**.

### To do later

- [x] Fresh Notepad process checks with the dictionary and final composition
      build passed; authoritative clipboard codepoints are recorded in §3.
- [ ] Build and test the 32-bit (`i686`) TSF DLL.
- [ ] Test elevated apps and the secure desktop.
- [ ] Test persistence after sign-out/reboot.
- [x] English suggestion provider foundation: 4 unit tests.
- [x] English TSF profile registers under en-US; `ITfCandidateListUIElement` plus
      a caret-anchored tooltip fallback; Tab accepts, Esc dismisses, Backspace
      edits the context; `ReplaceSession` replaces the typed prefix via
      `replace_chars`. Final TSF suite: **23 passed** (15 in the earlier
      English-profile slice).
- [ ] Live Notepad/Chrome English suggestion UI check. The host input-profile
      switch did not respond to injected Win+Space and the default-input
      override did not take effect, so the Windows English workflow is **not
      Verified**.
- [ ] Add system-wide **English inline ghost text** to the TSF path (the
      candidate list is implemented; inline ghost is still open).
- [x] TSF candidate list / display attributes (element + tooltip fallback;
      app-hosted candidate rendering is unverified).
- [x] TSF IME integrated into the desktop installer; host install, uninstall,
      and reinstall paths were exercised. Clean-profile behavior remains open.

---

## 5. Android keyboard (IME)

### Done (verified in the earlier Android session)

- [x] Debug APK builds; final integrated `:app:assembleDebug` passed on JDK 21.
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
- [x] Setup screen Install/Remove and installed status. In the earlier import
      slice, AI Assist said "runtime not implemented" instead of "model pack not
      installed"; the later runtime smoke below supersedes that placeholder.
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
- [ ] Check whether Bijoy Classic Unicode is available and tested on Android.
- [ ] Test WhatsApp, Chrome, Settings, and a chat app end to end.
- [ ] Test all-field-kind privacy blocking on device.
- [x] 23-case desktop-generated golden corpus passes on Android API 30 (4/4
      tests including the golden snapshot).
- [x] Run the full 175/50 corpus on Android on LDPlayer (5/5) and on all five
      emulator device classes (1/1 each, 2026-12-04).
- [ ] Treat the setup screen's "enabled but not selected" text as unreliable on
      the LDPlayer ROM: its `Settings.Secure.DEFAULT_INPUT_METHOD` stays on the
      built-in pinyin IME even while Lekhok is the active IME.
- [ ] Sign the release APK.
- [ ] Measure on-device latency and memory.
- [ ] Add Android to the shared Avro/Bijoy Classic Unicode conformance run.
- [ ] Device-test AI Assist from Chrome, Gmail, WhatsApp, and a notes app.
- [ ] Device-test the optional floating button, overlay permission denial, drag,
      Stop action, and battery impact.
- [ ] Add notification-listener previews after a Play-policy review.
- [x] Verified on-device model pack installed and used for real model actions;
      actions remain disabled/fail-closed without a verified pack.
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
- [x] AI is opt-in, local or BYOK, and not on the per-keystroke path; local
      model inference is explicit-action only and unloads when idle.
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
- [x] `install.ps1`, `uninstall.ps1`, `status.ps1`, and bundle verifier
      parse-check clean; all PowerShell parse checks and all Cargo `fmt --check`
      gates passed in the final integrated slice.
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
- [x] Desktop installer includes the TSF DLL and runs registration; the host
      install/uninstall/reinstall path was exercised.
- [ ] Code-sign the TSF DLL and Android release APK.
- [ ] True clean-Windows-user install test (the current profile had the separate
      TSF IME installed).

---

## 9. Phase 1 readiness

### Done

- [x] Shared offline core with Avro, Bijoy Classic Unicode, English prediction, typos, and
      grammar.
- [x] Phase 0 benchmark gate.
- [x] Windows Bengali TSF foundation with live Avro and Bijoy Classic Unicode.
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
- [ ] Remaining Phase 2 backends (ORT/Core ML/NNAPI) and a trained Tier 1 model;
      llama.cpp x64 runtime evidence now exists on Windows and Android x86_64.
- [ ] Phase 3 20 language packs and neural LID/code-switch ranking.
- [ ] All-platform feature parity.
- [ ] Commit/push and CI green for the current checkpoint.

---

## 10. Phase 0–9 program checklist (updated 2026-11-24)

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
      after `requestAnimationFrame`; `npm run build` and 3 paint unit tests pass.
      The final desktop suite is **32 passed / 1 ignored** (20 passed at the
      original trace capture).
- [x] Real editor key→paint trace: 69 samples, p95 **33.7 ms**, p99 **37.1 ms**,
      40 ms budget PASS (`bench/traces/desktop-paint-2026-11-23.json`).
- [ ] Licensed/consented production corpora (blocked on data rights; see
      `bench/corpora/LICENSE-NOTES.md`).
- [ ] Native OS-keystroke→ghost and external UIA paint traces.
- [ ] Battery trace per 10k keystrokes on a real device.

### Phase 1 — one core, one truth

- [x] `core-ffi` UniFFI surface and Android native-core bridge.
- [x] Shared transliteration and Bijoy Classic Unicode layout live in `core`.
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
- [x] Android core sync guard: `node scripts/check-android-core-sync.mjs` passes
      on the committed tree and fails on a core-source edit or a
      `core-ffi/Cargo.lock` edit (2026-12-04); CI job `android-core-sync` runs
      it and also diffs regenerated Kotlin bindings. After `d696dab` changed
      `core-ffi/Cargo.toml`, rebuilding all three ABIs and the bindings produced
      byte-identical files, so only the source fingerprint was re-recorded.
- [x] `FullCorpusInstrumentedTest` (175 prediction + 50 grammar) passed 1/1 on
      API 26 (Android 8.0.0), API 30 (Android 11), API 34 phone (Pixel_8),
      API 34 tablet (2560×1600), and API 34 low-RAM (`-memory 1024`, 990 MB
      `MemTotal`) on 2026-12-04. The run required rebuilding the checked-in
      `jniLibs/*/liblekhok_core_ffi.so` (they predated the 2026-11-25 seed
      removal) and regenerating `lekhok_core_ffi.kt`, which had drifted from
      the FFI (see `gaps.md` Appendix G.3).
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
- [x] Concrete llama.cpp `v1.0.0` (`b1b770d`) x64 runtime on Windows and Android
      x86_64, with explicit-action inference and idle unload; real rewrite
      smokes passed on both platforms.
- [ ] ORT / Core ML / NNAPI backends and arm64 device validation (Android arm64
      llama libraries are built but not device-tested).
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

- [x] TSF/IME primary path with Avro, Bijoy Classic Unicode (`unibijoy`), and
      English profiles.
- [x] UIA assist with app identity, suffix preservation and per-app switches.
- [x] Gmail site rules: compose body allowed; Search/To/Cc/Bcc/Subject blocked (superseded 2026-12-19 by universal writable-surface scope: ordinary Gmail fields allowed; policy-sensitive kinds and apps remain blocked)
      before a field is read (unit-tested).
- [x] Window-title plumbing for site rules.
- [x] Restrictive CSP replaces `null` (runtime check pending).
- [x] Paint telemetry commands + webview caller for a real trace.
- [ ] Live Gmail/Chrome UIA check for the new site rules.
- [ ] Automation harness for Notepad, Word, Chrome/Gmail, Slack, VS Code.
- [ ] Ten manual checks per workflow; at least three Verified workflows.
- [x] Host TSF uninstall/reinstall exercised (including the known loaded-DLL
      cleanup limit).
- [ ] Stale-offer, 8-hour soak, signed-installer, and full upgrade/rollback tests.
- [x] Bundle the TSF DLL in the desktop installer with post-install registration
      and pre-uninstall unregistration; installer built and NSIS inspected.
- [ ] Install the bundled TSF into a clean Windows profile, verify all three
      profiles, uninstall, and check rollback.
- [x] System-wide English suggestions in the TSF path (profile, candidate
      element, tooltip fallback, replacement acceptance, 23 passing TSF tests).
- [ ] Live Notepad/Chrome English candidate UI and five-app compatibility matrix.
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
- [x] Run `cargo-deny` and review findings: **PASS**, five manifests.
- [x] Generate and review an SBOM for a release: **PASS**, 781 components.
- [x] Automated WCAG contrast audit (`scripts/contrast-audit.mjs`): **PASS**,
      87 pairs, 0 failures.
- [x] Reproducible-build comparison: **PASS**, `lekhok_ime.dll` byte-identical.
- [ ] Manual WCAG 2.2 AA audit plus manual screen-reader scripts.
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
android\gradlew.bat :app:connectedDebugAndroidTest -Pandroid.testInstrumentationRunnerArguments.class=com.lekhok.keyboard.FullCorpusInstrumentedTest
node scripts/check-android-core-sync.mjs   # fails when the Android .so or bindings drift from core
```

Latest integrated local results (2026-11-24):

```text
core:      158 passed, 2 ignored; mobile core 134 passed
ffi:        12 unit + 2 conformance passed, 1 ignored
desktop:    32 passed, 1 ignored; ignored real-model smoke run separately PASS
tsf ime:    23 passed
caret icon: 21 unit tests PASS; ignored native-window contract run manually PASS
bench:      gate PASS; p95 0.779 ms; held-out top1 7.5%; typos/grammar 100%; LID 99.1%
npm:        build PASS; 3 tests PASS
android:    assembleDebug PASS (JDK 21)
fmt/parse:  all Cargo fmt checks and PowerShell parse checks PASS
opencode:   no-key Zen HTTP 200/108 models, Go HTTP 200/37 models; both ignored core catalog tests PASS; keyed inference unverified
model:      Windows English/Bengali rewrite smoke PASS in 184.68 s
tsf payload: installed/staged SHA256 A7928D76D0C5ACF4A8F5E02CF059A36384756FEBC9D545C5BA66DCAC4A0D542D; stale bundle payloads rejected
notepad:    Bijoy/Avro/English clipboard-codepoint checks PASS; caret icon visible and click foregrounded desktop
pending:    keyed Zen/Go inference, full Notepad/Gmail/Word workflows, clean-profile installer, desktop pack UI, caret Word/Chrome/password fields, RSS/battery/ARM64/signatures/quality corpus
history:    editor paint trace 69 samples p95 33.7 ms/p99 37.1 ms PASS; external/native trace pending
```

## 2026-12-24 - v0.1.36-preview dedicated keyboard shortcut catalog/table + conflict Force override

- [x] Dedicated two-pane Keyboard shortcuts workspace: left category menu + right searchable/filterable data table; recorder, conflict warning, persisted Force override, reset all; legacy controls/IDs preserved hidden.
- [x] Canonical catalog/registry (`shortcuts.rs`) makes all 11 global (including formerly fixed) and 4 ghost actions rebindable; editor accept/word/dismiss/commit and Settings search dispatch from the same map; legacy fields/backup compatibility retained.
- [x] Conflicts warn and require Force; Force transfers chord and unbinds prior owner; hard OS chords blocked; external global failures fall back with local-only explanation. Visible ghost hook passes registered global chords through via lock-free atomics without hiding.
- [x] Gate: core 216/2 ignored + predict_bench 640/210/0 (p50 0.4356/p95 0.9508/mean 0.4702 ms); mobile 163; desktop Rust 228/5 ignored; npm build + 117 tests; bench 10+1 + --check PASS p50 0.003/p95 0.006/p99 0.024 ms (175), langpacks 100%/100%, ablation +0.0; FFI 12/1+2; IME 23 + release DLL; caret 23/2 ignored; Android 3-ABI core synced 0.1.36-preview + fresh 33 JVM + assembleDebug/AndroidTest SUCCESSFUL (JDK21, APK 18,906,041 bytes, SHA-256 bacf381f...11f2b) + privacy PASS; contrast 174/0/12; fmt PASS; verify-version PASS (0.1.36-preview/136); debug exe 29,342,720 bytes.
- [ ] Live named-app recording/conflict/Force/restart verification pending; caret-menu navigation keys remain fixed UI navigation; no workflow **Verified**.

## 2026-12-24 - Ghost hook/embedded WebView2/Chrome NBSP/context privacy fixes

- [x] Hook state ordering: offer is committed before `install_hook`/`hook_ready`; ordering regression assertion added (`assist-overlay.test.mjs`); live OpenCode debug log after gain showed 0 `hook not ready` and 14 `hook accept` events.
- [x] WinUI/WebView2 focus bridge: foreground WinUI host Pane resolves the focused Edit in its direct child `msedgewebview2.exe` via ToolHelp + `EnumWindows` + UIA `HasKeyboardFocusPropertyId`; strict parent-process ownership check; no cross-page context or whole-field TextPattern read (focused value only); verified live in WhatsApp desktop (offer shown, synthetic Tab accepted, composer draft hash restored to `f1c52c25e924`, 81 chars).
- [x] Chrome contenteditable NBSP boundary: phonetic and typo/space logic treat U+00A0 as trailing whitespace; live isolated Chrome `role=textbox` page offered on `ami ` + NBSP and Tab accepted via clipboard/backspaces, changing DOM text to Bengali codepoints while preserving NBSP.
- [x] Notepad++ / local prediction context: lower-case hex digest (32/40/64/128) no longer blocks local Tier 0 context, while current-line/AI/learning gates stay strict and account runs remain blocked; live Notepad++ English mode with 40-char hash context showed `blocked=False`, offered local suggestion, Tab accepted. Settings restored from backup (SHA-256 `3471BAD8...`).
- [x] Opted-out apps stop before UIA text reads/polling (final debug log: 0 disabled-app worker spam).
- [x] Gate: core 218 passed / 2 ignored + mobile core 165 passed; predict_bench 640 calls / 210 non-empty / 0 blocked (p50 0.1468 / p95 0.2256 / mean 0.1363 ms); bench 10+1 tests + `--check` PASS (175 samples p50 0.004 / p95 0.008 / p99 0.015 ms; LID 99.1%), langpacks 20 packs / 60 cases / 100% / 100%, ablation PASS (+0.0); desktop Rust 229 passed / 5 ignored; npm build + 118 tests; FFI 12 passed / 1 ignored + 2 conformance; Windows IME 23 passed + release DLL; caret 23 passed / 2 ignored; Android 3-ABI core rebuilt/synced (source fingerprint `648da4b7...`), fresh 33 JVM tests + assembleDebug/AndroidTest SUCCESSFUL (JDK 21, APK 18,922,425 bytes, SHA-256 `4419c0f98ef0d1e29aa5e95b65f53dd02bd678046531ab890af036373d270399`), privacy PASS; fmt PASS; verify-version PASS (`0.1.36-preview`/136); final debug exe 29,374,464 bytes visible PID 13664.
- [ ] Google Docs/Sheets/Slides canvas surfaces remain unsupported (no UIA text/caret pattern; OCR/screenshot/background capture/permanent hook prohibited); Google Keep/Sheets real UI not live-verified; Android five-device FullCorpusInstrumentedTest after 3-ABI sync pending; caret-menu navigation keys remain fixed UI navigation; no workflow **Verified**.

## 2026-12-24 - v0.1.37-preview release prep

- [x] Version bump to `0.1.37-preview` (`version_code=137`) across manifest files and five Cargo lockfiles; `docs/release-notes/0.1.37-preview.md` added; README fix summary added.
- [x] Android 3-ABI core rebuilt (`-SkipBindings`), `android/core-artifacts.json` synced (`core_version=0.1.37-preview`, `source_sha256=be9e5491...`), sync check PASS.
- [x] Post-bump gate: core 218/2 ignored, mobile core 165, predict_bench 640/210/0 (p50 0.1458 / p95 0.1848 / mean 0.1260 ms), desktop Rust 229/5 ignored, npm build + 118 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.013 ms; LID 99.1%, typos/grammar 100%), langpacks 20/60 100/100, ablation +0.0, FFI 12/1+2, Windows IME 23 + release DLL, caret 23/2 ignored, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (`0.1.37-preview`/137).
- [x] Android fresh `:app:testDebugUnitTest` 33 tests / 0 failures; `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, APK 18,922,429 bytes, SHA-256 `830695ce080c7f1cab1f7471d5678d08eb5f516f51e2828bce63974ee36f6de5`); privacy guard PASS.
- [ ] Release tag/publication and asset verification pending; Google Docs/Sheets/Slides canvas UIA unsupported; Android five-device FullCorpusInstrumentedTest pending; no workflow **Verified**.

## 2026-12-24 - v0.1.37-preview published

- [x] Annotated tag `v0.1.37-preview` pushed from merge commit `2bcd771`; release workflow run **51498615885** succeeded; public pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.37-preview published with all 7 assets.
- [x] Downloaded assets matched `SHA256SUMS.txt`: installer 12,001,398 bytes SHA-256 `23b4bca6...b5ca97` (NotSigned); portable ZIP 6,394,893 bytes SHA-256 `eaef4490...4b0f64`; APK 20,151,217 bytes SHA-256 `bcaded24...f814e`; standalone EXE 18,591,744 bytes SHA-256 `8da2fa0d...8cbfe`, `--build-info` `version=0.1.37-preview`/`ghost_model=gpt-6-luna`/builtin/embedded, Authenticode `NotSigned`; signing notes unchanged.
- [ ] Preview only; no workflow **Verified**; stable release blocked by signing/unverified workflows; Google Docs/Sheets/Slides canvas UIA unsupported; Android five-device FullCorpusInstrumentedTest pending.

## 2026-12-27 - Microsoft Word 2007 legacy COM ghost reader (Partial)

- [x] Added `desktop/src-tauri/src/legacy_word.rs`: isolated `lekhok-legacy-word` worker, read-only `GetActiveObject("Word.Application")` COM, version `12.0`/`OpusApp`/caption/read-only/protection/main-text collapsed-selection gates, bounded before/after ranges + `Window.GetPoint` caret rect, 80 ms timeout, 70 ms poll cache, fresh explicit/accept reads, no writes/hooks/pixels/network/text logs.
- [x] `assist.rs` invokes it only for foreground `winword` + focused `_WwG` when UIA exposes no editable pattern; `read_focused_field_poll` uses cache for background polling; explicit/accept readers stay fresh; all existing UIA/Scintilla/WebView2 paths unchanged.
- [x] Tests: 5 legacy_word parser/version unit tests (desktop Rust 234 passed / 5 ignored); 1 static isolation/fail-closed test (npm build + 119 tests); full changed-slice checks: core 218/2 ignored, mobile 165, bench --check PASS (175 samples p50 0.005 / p95 0.009 / p99 0.017 ms, typos/grammar 100%), FFI 12/1+2, Windows IME 23, fmt PASS six manifests, Android privacy PASS.
- [x] Live Word 2007 verification (12.0.4518.1014 32-bit, debug exe 29,543,424 bytes PID 13348): temp-doc ghost offer + Tab accept (field `chars=16 after=0 exact=true app=winword`; `hook accept vk=9`; `accept rewrites base_chars=16 replacement_chars=21: 0 backspaces, insert_chars=5`; result len 44); temp doc closed without saving, existing Document1 hash unchanged; mid-line temp-doc read captured `chars=15 after=8 exact=true app=winword`.
- [ ] Word 2007 stale/Esc/cycle/undo/suffix-accept/read-only/protected/caret-icon checks pending; Excel/PowerPoint 2007 and Google Docs/Sheets/Slides canvas surfaces unsupported; Google Keep/real Sheets UI unverified; no workflow **Verified**.

## 2026-12-27 - AI ghost fallback + Word 2007 icon and menu Apply (Partial)

- [x] `assist.rs`: ordered ghost model chain (configured lane model then `gpt-6-luna`), 512-token/5 s ghost budget, per-candidate fallback, 60 s per-model TokenLimit/Empty cooldown, auth/quota all-candidate block, success clears block, Cancelled does not block; unit test for chain and cooldown.
- [x] `legacy_word.rs` + `assist.rs`: metadata-only Word icon surface (no text read), explicit selection read, validated COM whole-field selection for menu Apply, granular fail-closed labels; wired into `read_caret_surface`, `read_selection_field`, and `apply_whole_field`; static isolation assertions expanded.
- [x] Tests: desktop Rust **236 passed / 5 ignored**; npm build + **119 tests**; core `--all-targets` **218 passed / 2 ignored**; mobile core **165 passed**; predict_bench 640/210/0 p50 0.1433 / p95 0.1852 / mean 0.1258 ms; bench `--check` PASS (175 samples p50 0.004 / p95 0.008 / p99 0.017 ms; typos/grammar 100%, LID 99.1%); FFI 12/1 ignored + 2 conformance; Windows IME 23; caret-icon 23/1 ignored; fmt PASS six manifests; verify-version 0.1.37-preview; Android privacy PASS.
- [x] Live Word 2007 verification (debug exe 29,713,920 bytes): automatic AI ghost after local miss (`source=ai`, 512-token budget) + Tab accept (length 41→93); metadata icon visible → hidden on Protected → visible after Unprotect; whole-field `Ctrl+Shift+Space` menu Apply via clipboard paste (44→51 chars after rewrite); selection menu open (`scope=selection chars=4 selection=true`); temp docs closed without saving; `Document1` hash unchanged; foreground restored.
- [ ] Remaining Word 2007 matrix: stale offer, Esc with visible ghost, Right/Alt+Right cycle, suffix accept, undo, selection Apply, read-only live refusal; no version bump/tag/release; no workflow **Verified**; canvas/elevated surfaces stay unsupported.

## 2026-12-27 - v0.1.38-preview release prep

- [x] Version bump to `0.1.38-preview` (`version_code=138`) across manifests and five Cargo lockfiles; `docs/release-notes/0.1.38-preview.md` added; README Word/AI section updated.
- [x] Android 3-ABI core rebuilt (`-SkipBindings`), `.so` hashes and `android/core-artifacts.json` synced (`core_version=0.1.38-preview`, `source_sha256=96329a4b...`), sync check PASS.
- [x] Post-bump gate: core 218/2 ignored, mobile core 165, predict_bench 640/210/0 (p50 0.1455 / p95 0.1900 / mean 0.1272 ms), desktop Rust 236/5 ignored, npm build + 119 tests, bench `--check` PASS (175 samples p50 0.004 / p95 0.009 / p99 0.020 ms; LID 99.1%, typos/grammar 100%), FFI 12/1+2, Windows IME 23, caret 23/1 ignored, fmt PASS six manifests, verify-version PASS (`0.1.38-preview`/138), Android privacy PASS.
- [x] Android fresh `:app:testDebugUnitTest --rerun-tasks` **33 tests / 0 failures**; `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, debug APK 18,922,425 bytes SHA-256 `e5fcdac1...c3c8b3`).
- [ ] Release tag/publication and asset verification pending; Word 2007 remaining matrix, canvas/elevated limits and Android five-device FullCorpusInstrumentedTest remain pending; no workflow **Verified**.

## 2026-12-27 - v0.1.38-preview published

- [x] Annotated tag `v0.1.38-preview` pushed from merge `de37044` (PR #141); release run **52050225299** succeeded; public pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.38-preview published 2026-12-27T03:32:51Z.
- [x] All 7 downloaded assets matched `SHA256SUMS.txt`: installer 12,014,022 bytes SHA-256 `e2fca964...cf230f` (NotSigned); portable ZIP 6,399,054 bytes `868d11de...639fa8a` containing `lekhok-desktop.exe` 18,545,152 bytes `7a16f914...f97f792`; APK 20,151,217 bytes `851614ce...efa924d`; standalone EXE same exe hash with `--build-info` `0.1.38-preview`/`gpt-6-luna`/builtin/embedded, Authenticode NotSigned; signing notes `Unsigned preview` and `Debug key (preview only)` unchanged.
- [ ] Word 2007 remaining matrix, canvas/Google Docs/Sheets/Slides/WPS/elevated limits, Google Keep/real Sheets UI and Android five-device FullCorpusInstrumentedTest remain pending; no workflow **Verified**; stable release blocked by signing/unverified workflows.

## 2026-12-28 - Instant smooth busy dots, proofread busy guard, opt-in parallel proofread, window-context AI stability

- [x] Native caret icon (`desktop/caret-icon/src/platform/windows.rs`): logical busy at request start, 100 ms smooth sparkle <-> busy-dot morph, 180 ms minimum dwell, continuous busy across overlapping/back-to-back requests, 20 ms transition / 90 ms steady timers, hide reset; non-activating contract and keyboard path unchanged. Tests: 25 passed (+2: smooth transition symmetry, dwell bounds); 1 integration + 1 doctest ignored.
- [x] `assist.rs`: ghost `AiBusyGuard` at worker request start, proofread `AiBusyGuard` + `ProofreadBusyGuard`, fast bounded/cancellable `run_proofread_ai` (512 tokens/5 s, ghost model chain/cooldowns), automatic reference excludes `window_context`, window repaints no longer cancel/clear AI or starve idle; stale checks/memo keys exclude volatile window text; explicit caret-menu/window preview keep opt-in window context. Tests: desktop Rust **240 passed / 5 ignored** (+4: automatic reference exclusion, parallel non-overlap filter, busy/window static invariants, parallel settings backup/restore).
- [x] Optional `assistParallelProofread` setting (default off) wired through Rust settings/backup, TS/HTML Settings toggle, external proofread path and editor inline merge; local fixes stay primary, overlapping AI spans dropped; editor AI idle stays 1800 ms. Tests: `npm run build` + **120 tests** (+1 static parallel test; updated timing/settings expectations).
- [x] Full gate: core **218 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 0.1801 / p95 0.4773 / mean 0.2239 ms); mobile core **165 passed**; bench **10 + 1 tests** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.012 ms; typos/grammar 100%; LID 99.1%); langpacks PASS; ablation PASS (+0.0 pts); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; `cargo fmt --check` PASS all six manifests; `verify-version v0.1.38-preview` PASS (0.1.38-preview/138); Android core sync PASS; Android privacy guard PASS.
- [x] Live debug smoke (Windows 11 x64, debug exe 29,689,856 bytes SHA-256 `738F4FFE...`): Notepad logs showed `AI busy on` before bounded proofread (`max_tokens=512 timeout=5s`) and `proofread AI done ok=true cancelled=false total=1009ms`/`1127ms`, cancellation on edit (`cancelled=true`), proofread running beside visible local fixes, and repeated `window context changed; active suggestion kept` while a ghost completed `AI done ok=true first_token=Some(1394) total=1399ms` + `show ... source=ai`. Settings restored from backup SHA-256 `6DC2D87E...`; temporary Notepad closed; debug app restarted.
- [ ] Live visual check of the morph/minimum dwell and rendered non-overlapping AI fix chips beside local chips in named apps remains pending; Word 2007 matrix, canvas/elevated limits, Android five-device instrumented run and all workflow **Verified** items remain pending; no version bump/tag/release; preview only.

## 2026-12-28 - v0.1.39-preview release prep

- [x] PR #143 merged to `main` (`b0335c4`) after CI runs `52210568549` and `52210529330` passed (green after billing restore).
- [x] Version bump to `0.1.39-preview` (`version_code=139`) across manifests and five Cargo lockfiles; `verify-version v0.1.39-preview` PASS; `docs/release-notes/0.1.39-preview.md` and README section added.
- [x] Android 3-ABI `liblekhok_core_ffi.so` rebuilt (`-SkipBindings`) and `android/core-artifacts.json` resynced (`core_version=0.1.39-preview`, `source_sha256=6e3ad139...`; arm64 `38430d42...`, armeabi-v7a `26c5d149...`, x86_64 `9c36c2b3...`); sync check PASS.
- [x] Post-bump gate: core **218 passed / 2 ignored** + mobile core **165 passed** + `predict_bench` 640/210/0 (p50 0.1841 / p95 0.3695 / mean 0.1897 ms); desktop Rust **240 passed / 5 ignored**; npm build + **120 tests**; bench **10 + 1 tests** + `--check` PASS (final quiet 175 samples p50 0.002 / p95 0.004 / p99 0.009 ms; typos/grammar 100%, LID 99.1%); langpacks/ablation PASS; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed** + ignored integration/doctest; `cargo fmt --check` PASS six manifests; verify-version PASS.
- [x] Android post-bump: fresh `:app:testDebugUnitTest --rerun-tasks` **33 tests / 0 failures**; `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, debug APK 18,922,425 bytes SHA-256 `7fd4d716...`); Android privacy PASS.
- [ ] Release tag/publication, asset/SHA-256 verification and post-release status update pending; Word 2007 remaining matrix, canvas/elevated limits and Android five-device FullCorpusInstrumentedTest remain pending; no workflow **Verified**.

## 2026-12-28 - v0.1.39-preview published

- [x] Annotated tag `v0.1.39-preview` pushed from merge `9309821` (PR #144); release run **52213016819** succeeded; public pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.39-preview published 2026-12-28T03:03:23Z.
- [x] All 7 downloaded assets matched `SHA256SUMS.txt`: installer 12,020,873 bytes SHA-256 `6386ef237fbe903550e009e6fbe365c599d67918419822a7340f23e44f31daea` (NotSigned); portable ZIP 6,414,723 bytes SHA-256 `79b8a71e6da066a0e38333eabd619987026535d9c55e8a40322ce04f8c265fbe` containing `lekhok-desktop.exe` 18,595,840 bytes SHA-256 `4026f660fa24f8b3520065eed9d63701ff6dc75d6dd4a0a1ab68d28d0b0ebdb0`; APK 20,151,217 bytes SHA-256 `2252fcd670521d2ecdf55e798df2b3a8932c26b827ad0a6fafc4da3477ed2806`; standalone EXE same exe hash with `--build-info` `0.1.39-preview`/`gpt-6-luna`/builtin/embedded, Authenticode NotSigned; signing notes `Unsigned preview` and `Debug key (preview only)` unchanged.
- [ ] Word 2007 remaining matrix, canvas/elevated limits, named-app visual morph/non-overlap checks, Android five-device FullCorpusInstrumentedTest and all workflow **Verified** items remain pending; preview only; stable release blocked by signing and unverified workflows.