# Gap Analysis — Lekhok vs Lightkey & Typeahead

**Original date:** 2026-11-21
**Last revised:** 2027-01-02 (Google Drive sync OAuth recovery and convergent merge: local builds without embedded `LEKHOK_GOOGLE_CLIENT_SECRET` get an actionable error plus optional custom OAuth client ID/secret fields under Sync -> Advanced (blank still selects the built-in client, secrets bind in Credential Manager and never cross clients); learned-data sync now carries a profile revision clock and hashed tombstone clocks/clears so re-learned/repaired/cleaned entries propagate, equal-metadata merges are commutative, device-local stats/preferences are excluded from the shared snapshot so identical devices converge, in-flight local edits trigger a bounded re-merge instead of being overwritten, and Drive handling fails closed on account lookup, known-folder verification, duplicate shared files, missing ETags and revoked refresh tokens (`needs_reconnect`), with paginated listings and sync-guard serialization on connect/confirm/check/disconnect; desktop Rust 305 passed / 5 ignored, web 167 tests, live two-device/account checks remain Untested; prior Floating bar rounded backdrop, Settings button and bar keyboard button removed: `.bar-backdrop` `border-radius: 22px` concentric with `.editor-card` `border-radius: 18px` at 4px inset in collapsed 200x40/192x32 and expanded 560x56/552x48 states; expanded `barSettings` (`Open Settings`) calls `desktop_open_settings` `{section:"appearance"}` before power and opens Settings directly on Appearance; `barKeyboard` markup/handler removed (main toolbar/tray keyboard remains); static tests 167; live 26/26 syncError 0.000890/0.000955 leftHeld/bottomHeld/nativeHeld true on clean debug exe 30,534,144 bytes; pixel capture rounded corners transparent/halo-free, one transient collapse-boundary frame; prior Floating bar left/bottom anchored with shadowless native window and synchronized border: `bar_target_rect` keeps `x = old_x` and `y = old_y + old_h - height`, `desktop_start_drag` expands bounds first; `.bar-backdrop` `left:0;bottom:0` and `.editor-card` `left:4px;bottom:4px` without `translateX(-50%)`, start-aligned label/toolbar; `ensure_bar_window` `.decorations(false) .shadow(false) .transparent(true)` removes DWM border/shadow trail, outer==client 200x40<->560x56; live 22/22 syncError 0.000911/0.000955, leftHeld/nativeHeld true; 110-frame pixel capture border constant 328/1056 px, inset 4px every size-changing frame, left/bottom fixed; final clean debug exe 30,534,144 bytes; prior Floating bar rectangular backdrop synchronized with front card: `html:has(body[data-window="bar"])` transparent; `.bar-backdrop` fixed bottom-center `background: var(--bg)` 200x40<->560x56 sharing `--bar-anim-duration: 460ms`/`--bar-anim-ease` with `.editor-card` 192x32<->552x48, toolbar/label opacity; backdrop included in syncError 0.00004/0.000033; live 22/22; native held until both finish; final clean debug exe 30,534,144 bytes; prior Floating bar collapse/expand front/background synchronization: shared `--bar-anim-duration: 460ms`/`--bar-anim-ease` timeline applied to card width/height, toolbar opacity/visibility and label opacity/visibility; removed shorter fades/delays; replaced outer clipped box-shadow with inset highlight; native shrink triggered by card `transitionend` width via `finishNativeCollapse` with 480 ms fallback/reduced-motion 0; `bar-resetting` instant show reset; live syncError 0.00003/0.000035, native held until card complete; final clean debug exe 30,534,144 bytes; prior Floating bar slow smooth animation and left-side drag grip: fixed bottom-centered CSS card 192x32->552x48 with 420 ms width/height transitions and opacity crossfade, toolbar fixed 550 px centered to stop reflow vibration, transparent native window expands 560x56 immediately and shrinks 450 ms after collapse starts, pointermove hover re-arm, left drag grip `barDragHandle` calls `desktop_start_drag`; live 22/22 with intermediate card sizes/timings and real drag; final clean debug exe 30,534,144 bytes; prior Floating bar gradient collapse-on-show and hover-expand toolbar with caret panel toggle: transparent `lekhok-bar` starts collapsed 200x40 client pill showing only current layout name, 100 ms hover/focus expand to 512x56 gradient toolbar with mic/select/keyboard/caret/context/power, 220 ms leave collapse, six `--bar-grad-1..3` theme gradients, async `desktop_set_bar_expanded` Win32 geometry; new caret action panel toggle button `barCaretMenu` calls async `desktop_toggle_caret_menu`/`assist::toggle_caret_menu` with synced pressed state via `desktop_caret_menu_visible` + `lekhok-caret-menu-visibility`; live 18/18; final clean debug exe 30,534,144 bytes; prior Numbered compose chips 1-4 accept matching chip independent of selection: visible chips carry 1-based number payload/DOM `.compose-chip-number`, plain unmodified 1-4 accept numbered chip exact text + trailing space regardless of highlight, out-of-range/stale/empty-word/modified/AltGr digits keep normal behavior, numbers survive shortcut rebind; live seam 47/47; final clean debug exe 30,508,032 bytes; prior Compose-accept shortcut editable in Keyboard shortcuts: `compose.accept_chip` editable row with Edit button under Compose overlay, default Shift+Space, plain Space/none rejected, custom chord saved and bound to native hook via `bind_compose_accept`; old chord stops accepting after rebind; live seam 38/38; final clean debug exe 30,505,472 bytes; prior Compose chip acceptance is Shift+Space with fixed shortcut-list entry: plain Space keeps raw-preview commit, Shift+Space accepts selected chip exact text + trailing space with raw fallback, new fixed non-editable `compose.accept_chip` Compose overlay row in shortcut catalog/Settings table and conflict gate; policy B.2/B.3/§2/§3.5/§6/docs updated; live seam 32/32; final clean debug exe 30,496,256 bytes; prior Compose overlay local-first suggestion chips: `compose_suggest.rs` off-hook local completion/continuation workers, bounded existing focus-context reuse with preview-only fallback, gated AI continuation after quiet pause with stale/cancel guards, ArrowLeft/Right cycling, exact Space-selected chip commit, visual click-through DOM/no focusable controls, policy B.2/B.3 updated; live seam 29/29; final clean debug exe 30,493,184 bytes; prior Merge automatic layout detection into Auto: removed separate autoLayout field/toggle/event/bar option/keyboard label, Auto maps directly to automatic detector/hook with default English and explicit override; policy B.3 renamed Auto-mode hook; live seam 70/70; final clean debug exe 30,392,832 bytes; prior Auto layout detection across English/Avro/UniBijoy/UniBijoy Old: shared pure core detector, opt-in setting/bar/Settings/keyboard button, policy B.3 hook, visible board badges, exact preview/commit, bounded 256-stroke memory buffer; live seam 70/70; final clean debug exe 30,397,440 bytes; prior UniBijoy Old sign-first pre-base composition + original chart fix: old replays through shared sign-first composer, `q`/`\` chart corrected, Android native core rebuilt; live 12/12; prior Physical Bengali keystroke/composition precision audit: US scan-code key map, single preview/commit renderer, Avro `:`/`^`/`$`/backtick word rules, UniBijoy Old AltGr tap/hold/repeat/undefined-layer handling, Shift+Tab/CapsLock fixes; live seam 84/84 PASS; final debug clean; prior Compose overlay anchors below caret to avoid AI icon overlap: 4*scale gap below caret.bottom, right-edge/work-area clamp retained, bottom-edge above fallback; unit/DPI tests updated; live seam measured caret bottom 320/overlay top 324 gap 4px; final debug clean; prior Caret-anchored live Bengali composition overlay for physical typing: non-activating click-through `lekhok-compose` window with per-key/Backspace/AltGr updates, watchdog target/caret/gate clearing, memory-only geometry/font metadata only, policy B.2 updated; prior Physical Bengali hook auto-activates while Bengali layout selected and any Lekhok surface visible; floating-bar compose preview; positional boards no longer show PHONETIC chip; prior Bengali layout sync + temporary explicit-window hook; prior Always-visible separate `lekhok-bar` window beside editor and Settings with topmost primary placement, startup-minimized visibility, main-close retention, language/theme/keyboard/power sync; prior Lekhok Keyboard live outside Lekhok in real Notepad, Chrome textarea/contenteditable/password and Notepad++ for all four layouts with exact UTF-8 read-back and preserved focus; prior Per-layout Lekhok Keyboard live verification – English/Avro/UniBijoy/UniBijoy Old – with Avro `+`/digit word-buffer and modifier-reset fixes; prior App-owned admin-free Lekhok Keyboard with English/Avro/UniBijoy/UniBijoy Old, TSF payload/hooks/staging removed from installer/build, non-elevated legacy user cleanup; prior Light palette redesign for Light, Colorful, Midnight, Emerald and Sunrise with only Dark black-based; prior Theme-consistent buttons, search fields, textareas, selects and shortcut workspace; prior Learned Data Clean & correct button + self-learning hardening; prior Setup Helper sidebar entry moved to top under Getting started above General; prior WhatsApp mouse-click Apply fixed via non-activating caret-menu show/hide + fresh read before hide; prior live Gmail/Chrome/WhatsApp matrix + WebView2 composer ValuePattern/keyboard fallback fix; prior live caret-menu Apply matrix across Scintilla/RichEdit/UIA/ValuePattern/legacy Word/Chromium + terminal read-only Copy-only fix; prior caret-menu Apply path per field family: explicit ApplyPath carried from reader to Apply, verified Scintilla whole-field replace, Copy-only unknown fields, live Notepad++ whole-field Apply; prior correction-aware fast AI suggestions: one correction-aware `Assist` request returns span-scoped fixes first and a continuation cached for the corrected text on both the OS ghost and editor, with sized token budgets and shorter idle gates; prior 2026-12-28 (instant smooth busy dots, proofread busy guard, opt-in parallel proofread and window-context AI stability; prior v0.1.35-preview local optimistic Tier 0 latest-wins pipeline, typo/grammar lookup speedups, anti-flicker overlay and release prep; prior v0.1.34-preview ghost parity, host typography/DPI and local AI fix; prior (async ghost runtime, stable overlay lifetime, Ctrl+Space/Enter learning + core dictionary buckets; prior v0.1.33-preview published; prior release prep: version/lockfiles/Android 3-ABI core/artifacts synced, full gate green, tag/publication pending; prior separate Custom endpoint chip after DeepSeek + keyless local Test while local AI source remains active + helper llama-server stopped freeing 5,786 MB RAM; prior private LAN OpenAI-compatible AI endpoints + keyless local servers, offline-tested/live network pending; prior v0.1.32-preview published; prior meaning popup close icon + Esc fix before tag; prior live verification of meaning capture/AI selector + local-first dictionary completion and release prep; prior meaning fallback order + independent meaning AI source, non-activating popup/capture guards + local-first dictionary completion before automatic AI; prior ghost/icon stability + explicit meaning priority: exact trailing-space offer identity, quiet-window ghost paint, idempotent show, window-context isolation, UIA miss grace for pending AI, confirmed read-only icon hysteresis, local quiet/cold-load gates, first-token busy dots, explicit AI priority with bounded runtime wait, meaning capture/metadata/watcher hardening and metadata-only traces; prior local model runtime recovery: resident RAM guard, quiet busy/cancel, Qwen3 no-think; prior local model selection persistence + pre-load RAM guard; prior v0.1.31-preview published; prior v0.1.31-preview release prep; prior explicit meaning on read-only views + Google Translate web dictionary; prior v0.1.30-preview published; prior open-only GitHub Issues menu + v0.1.30-preview release prep; prior automatic Drive sync remembered passphrase + configurable interval + complete Keyboard shortcuts reference + release issue backlog hardening; download resilience + shared local-model catalog + unified Local AI list + cloud AI error/quota/ghost hygiene + issue/updater cleanup; personal learning spelling correction slice + universal writable-surface scope, browser address bar omnibox exception, writable-surface gating vertical slice, v0.1.29-preview publication etc.)
**Project:** `compilot` — shipping as **Lekhok** (on-device Bengali + English predictive writer)
**Compared with:** [Lightkey](https://www.lightkey.io/) (Windows predictive text) and [Typeahead](https://www.typeahead.ai/) (macOS local-LLM autocomplete)
**Method:** Public product pages read on 2026-11-21, plus the repository's README, `docs/`, and source. Competitor entries are their published claims. "Lekhok today" is what the code actually does, not what the roadmap intends.

**Revision 62 (2026-12-22, async ghost runtime + stable overlay + Ctrl+Space/Enter learning — Partial):**
- **Closed/advanced:** `desktop/src-tauri/src/assist.rs` routes hook commands through persistent bounded `lekhok-ghost-keys`/`lekhok-ghost-accept` workers (no thread spawn per key), uses persistent `lekhok-assist-hook` manager that installs `WH_KEYBOARD_LL` only while a ghost/chip is visible and removes it on hide/dismiss/pause/app switch, serializes UIA calls with `lock_uia_access`, keeps the mapped transparent overlay during same-field stale clears (`clear_offer_keep_window` + raw Win32 `SW_SHOWNOACTIVATE`/`SW_HIDE` + single `SetWindowPos`), caches local misses for 400 ms while AI waits, memoizes proofread local-pending checks, and removes synchronous profile saves from the assist loop. `desktop/src-tauri/src/main.rs` queues `Ctrl+Space` off the shortcut event loop; `force_suggest` cycles local alternatives, requests background AI alternate, and queues forced AI behind busy continuation. Watcher finalizes pending learning tails on Enter/newline/line reset. `core/src/lexicon.rs` adds ranked first-two-character completion buckets. `desktop/web/assist.html` own CSS/badges/keys and playground UI remain untouched.
- **Remaining limits / new gaps:** live named-app typing/visual verification (Notepad/Notepad++/Chrome/Word at 100/125/150% DPI), hook/Ctrl+Space/Enter behavior in real apps, and icon sync were not run because the installed app stayed running; local deterministic typo/grammar passes remain synchronous in the local-first snapshot and the local model slot remains serialized while cloud proofread can run beside continuation; earlier pending live checks, remote LAN, reasoning-timeout and signed/verified workflow gaps remain. No version bump/tag/release; no workflow **Verified**.
- **Evidence:** core **215 passed / 2 ignored** + `predict_bench` 640 calls (p50 0.1473 / p95 0.2383 / mean 0.1360 ms); mobile 162; desktop Rust **218 passed / 5 ignored**; npm build + 109 tests; bench 10+1 + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.009 ms), langpacks 20/60/238 100%/100%, ablation 0.0; FFI 12/1+2; Windows IME 23 + release DLL; caret 23/2 ignored; Android 3-ABI core rebuilt + sync PASS + 33 JVM + APK 19,994,943 bytes + privacy PASS; contrast 174/0/12 PASS; fmt/verify-version PASS (`0.1.33-preview`, 133); debug exe 29,050,880 bytes.

**Revision 61 (2026-12-21, v0.1.33-preview published — Partial):**
- **Closed/advanced:** PR #128 merged (`cd4a167`); tag `v0.1.33-preview` pushed; release workflow run **50714180953** succeeded (verify, Android APK/AAB, Windows installer, publish) and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.33-preview (2026-12-21T02:35:43Z). Downloaded assets matched `SHA256SUMS.txt`: installer `Lekhok_0.1.33-preview_x64-setup.exe` 11,936,526 bytes SHA-256 `6a4871ede7c5aaae7fb17c6e7b9566e43e9a1e1db49a18e250060669398bf99a`; portable ZIP `Lekhok_0.1.33-preview_x64-portable.zip` 6,309,626 bytes SHA-256 `66cbc827818f5287abf90ce8f19b9b0f26efc3c9f710a3b762ba08027b35b44c` containing `lekhok-desktop.exe` 18,369,024 bytes; APK `Lekhok_0.1.33-preview_android-debug.apk` 20,134,833 bytes SHA-256 `6f2c69c77654b7349798d2409295fb3d9e11ab649b16458f7c69859879728a28` containing `assets/local-models.json` + 3 ABI libs; standalone EXE `lekhok-desktop.exe` 18,369,024 bytes SHA-256 `9c1eeb2e5c70ec888e8b4c26e8e31af5749e6b5c539769d8d10af6d787a5769c`; `--build-info` reports `version=0.1.33-preview`/`ghost_model=gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned` (installer also `NotSigned`); signing notes `Unsigned preview` (18 bytes SHA-256 `a5ad0c1c890f4b429b4c2f9392fff6d405dd1c5478067756b49b74aea8dc8d1a`) and `Debug key (preview only)` (25 bytes SHA-256 `80fdd3e41f2f5f55bfa830ae370883fef1c72a4497be2e8b8f16f8dc4b429e8e`).
- **Remaining limits / new gaps:** remaining live checks (default reasoning-enabled Qwen3 custom server timeout, remote LAN `192.168.38.208:8080-8082`, shared-dictionary local-missing completion/meaning, Chromium/Electron clipboard host + restore, configured Cloud/BYOK inference, full named-app matrix, installed clean-profile artifact and five-device Android instrumented rerun) remain pending; preview only (unsigned/debug unless signing secrets configured); no workflow **Verified**; stable release remains blocked by signing/unverified workflows.
- **Evidence:** release workflow run **50714180953** all jobs success; downloaded assets verified against `SHA256SUMS.txt`; standalone EXE `--build-info` and Authenticode probe verified; release notes/status/checklist/plan updated.

**Revision 60 (2026-12-21, v0.1.33-preview release prep — Partial):**
- **Closed/advanced:** version bumped to `0.1.33-preview` (`version_code=133`) across core/desktop/Android/tauri/package manifests and all Cargo lockfiles; `verify-version` PASS; release notes added at `docs/release-notes/0.1.33-preview.md`; Android native core rebuilt for all three ABIs (`-SkipBindings`), `android/core-artifacts.json` synced (`core_version=0.1.33-preview`), core sync PASS; debug APK rebuilt (18,906,041 bytes, 3 ABI libs + `assets/local-models.json`).
- **Gate evidence:** core `--all-targets` **215 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 0.1556 / p95 0.3165 / mean 0.1725 ms); mobile core **162 passed**; desktop Rust **217 passed / 5 ignored**; npm build + **109 tests**; bench **10 + 1** + `--check` PASS (175 samples p50 0.002 / p95 0.005 / p99 0.011 ms), langpacks PASS 20 packs/60 cases/238 tokens/100%/100%, ablation 0.0 delta; FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret **23 passed / 2 ignored**; Android **33 JVM tests** + assembleDebug/assembleDebugAndroidTest BUILD SUCCESSFUL (JDK 21) + privacy PASS; contrast **174 pairs / 0 below / 12 manual review PASS**; fmt PASS all six manifests; verify-version PASS (`0.1.33-preview`, `version_code=133`); debug desktop exe rebuilt **28,961,792 bytes**.
- **Live verification:** Custom endpoint `http://127.0.0.1:8080/v1` / `qwen3-4b-q4_k_m`; Save kept URL/model; Find models 1 free model; Test `Connected · qwen3-4b-q4_k_m · 3546 ms` against local llama.cpp b12443 with `--reasoning off` while Run with stayed verified local pack; helper server stopped afterward leaving **5,786 MB** free RAM; existing profile/local source intact.
- **Remaining limits / new gaps:** tag `v0.1.33-preview`, hosted release workflow/publication and public asset/SHA-256 verification pending; default reasoning-enabled Qwen3 custom server exceeds 30 s timeout (live Test used reasoning off); remote `192.168.38.208:8080-8082` checks remain network-unreachable; previously pending live matrix items remain; preview only (unsigned/debug unless signing secrets configured); no workflow **Verified**; stable release remains blocked by signing/unverified workflows.

**Revision 59 (2026-12-21, separate Custom AI endpoint chip + keyless local Test + RAM cleanup — Partial):**
- **Closed/advanced:** `desktop/web/index.html` adds **Custom** right after **DeepSeek**; `desktop/src/main.ts` makes Custom non-destructive (keeps entered Base URL/model, preserves custom draft, never applies llama.cpp default), preserves Custom across Save/renders, shows local/no-key state, and makes Settings **Test** test the configured/Custom endpoint even when editor **Run with** remains the verified local pack; existing local model pack, `assistAiSource: local`, `meaningAiSource: local`, and all existing presets stay intact. Static test added in `desktop/test/ai-provider.test.mjs`.
- **Live verification:** debug desktop via WebView2 CDP with existing profile/packs: Custom active `http://127.0.0.1:8080/v1` / `qwen3-4b-q4_k_m`; Save kept fields; Find models returned 1 model / 1 free tier; Test returned `Connected · qwen3-4b-q4_k_m · 3546 ms` against local llama.cpp b12443 server (Qwen3 4B installed GGUF, `--reasoning off`, keyless) while Run with remained local pack. Helper llama-server stopped after verification; free RAM rose from ~1.1–1.4 GB to **5,786 MB** (16,225 MB total), enough for the app 2,978 MB local-model guard; debug app left running with profile/local source intact.
- **Remaining limits / new gaps:** default reasoning-enabled Qwen3 custom server exceeds 30 s timeout (live Test used reasoning off); remote `192.168.38.208:8080-8082` live checks still pending/network unreachable. Gate: core 215/2 ignored + predict_bench 640 calls (p50 0.1481/p95 0.2961/mean 0.1500 ms), mobile 162, desktop Rust 217/5 ignored, npm build + 109 tests (+1), bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.012/p99 0.021 ms), langpacks 60/238/100%, ablation 0.0, FFI 12/1+2, Windows IME 23 + release DLL, caret 23/2 ignored, Android core sync PASS + 33 JVM + assembleDebug/assembleDebugAndroidTest BUILD SUCCESSFUL (JDK 21, APK 18,906,041 bytes) + privacy PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (0.1.32-preview/132), debug exe 28,976,640 bytes. No version bump/tag/release; no workflow Verified.

**Revision 58 (2026-12-21, private LAN OpenAI-compatible AI endpoints + keyless local servers — Partial):**
- **Closed/advanced:** `core/src/ai.rs` accepts plain `http://` only for loopback and RFC1918 private IPv4 (`10/8`, `172.16/12`, `192.168/16`), rejects public HTTP/lookalikes/credentials/non-HTTP(S), exports `endpoint_accepts_keyless` for OpenAI-compatible `Other` local/private endpoints, and marks local/private models free; optional keys still use Bearer. Desktop `desktop_test_ai` + ghost/assist `run_ai` allow keyless local/private calls; TS/UI mirrors private IPv4 checks, labels **Private network server · no key needed**/**Private network**, and warns LAN HTTP is unencrypted/trusted-network-only; docs/README/architecture updated. Offline gate evidence in `docs/implementation-status.md`/`tested_checklist.md`; Android 3-ABI core rebuilt/synced after core change.
- **Remaining limits / new gaps:** live verification against `192.168.38.208:8080-8082` is pending because the server subnet is unreachable from `192.168.0.100` (ping/TCP/HTTP timeouts); VPN/route/firewall, server bind `0.0.0.0`, `/v1/models` IDs (`qwen3.8`, `lfm3:1.7b-q4_K_M`, `minicpm5-2b:128k`), `/v1/chat/completions`, Find models/Test, explicit/ghost/meaning AI and possible Qwen3.8 reasoning handling remain unverified live. No workflow **Verified**; no version bump/tag/release (`v0.1.32-preview` latest published preview).

**Revision 57 (2026-12-20, v0.1.32-preview published — Partial):**
- **Closed/advanced:** PR #124 merged (`555ff0e`); tag `v0.1.32-preview` pushed; release workflow run **50520489407** succeeded (verify, Android APK, Windows installer, publish) and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.32-preview (2026-12-19T18:09:09Z). Downloaded assets matched `SHA256SUMS.txt`: installer `Lekhok_0.1.32-preview_x64-setup.exe` 11,945,142 bytes SHA-256 `92299c7a…8079`; portable ZIP `Lekhok_0.1.32-preview_x64-portable.zip` 6,304,179 bytes SHA-256 `5c3243b8…0749` containing `lekhok-desktop.exe` 18,351,104 bytes; APK `Lekhok_0.1.32-preview_android-debug.apk` 20,134,833 bytes SHA-256 `df5a04ef…1aa0` containing `assets/local-models.json` + 3 ABI core libs; standalone EXE `lekhok-desktop.exe` 18,351,104 bytes SHA-256 `48ce6e98…05ae`; `--build-info` reports `version=0.1.32-preview`/`ghost_model=gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`; Authenticode `NotSigned` (installer also `NotSigned`); signing notes `Unsigned preview` (18 bytes, SHA-256 `a5ad0c1c…d1a`) and `Debug key (preview only)` (25 bytes, SHA-256 `80fdd3e4…e8e`).
- **Remaining limits / new gaps:** remaining live checks (shared-dictionary local-missing completion/meaning, Chromium/Electron clipboard host + restore, configured Cloud/BYOK inference, full named-app matrix, installed clean-profile artifact and five-device Android instrumented rerun) remain pending; preview only (unsigned/debug); no workflow **Verified**; stable release remains blocked by signing/unverified workflows.
- **Evidence:** release workflow run **50520489407** all jobs success; downloaded assets verified against `SHA256SUMS.txt`; standalone EXE `--build-info` and Authenticode probe verified; release notes/status/checklist/plan updated.

**Revision 56 (2026-12-19, meaning popup close icon + Esc fix before v0.1.32-preview tag — Partial):**
- **Closed/advanced:** confirmed valid user report. Close icon invoked `meaning_popup_close` but `window.hide()` could no-op after raw Win32 `SW_SHOWNOACTIVATE` show; popup local theming/Esc listener also never received keys because the non-activating window does not get focus. Added `meaning_popup_is_visible` (raw `IsWindowVisible`), `hide_meaning_popup` (raw Win32 `SW_HIDE`, Tauri fallback), `hide_and_disarm_meaning_popup` used by close and foreground watcher, and temporary low-level Esc hook installed only while popup visible, swallowing plain Esc (modifier chords pass through), closing on main thread with generation invalidation/payload clear, and removed on hide/foreground loss; popup HTML retains close click + Escape listener. Live debug verification after rebuild: physical mouse click on close icon hid popup (`IsWindowVisible=false`), foreground stayed Notepad++; reopen worked; real plain Esc hid popup while Notepad++ stayed foreground; second reopen/Esc cycle passed; all app-data files restored with matching SHA-256. Static/unit tests updated (`meaning_popup_show_is_non_activating`, dictionary-meaning/google-translate tests) 215 passed/5 ignored; npm 107 passed; fmt PASS; debug exe rebuilt (28,975,616 bytes).
- **Remaining limits / new gaps:** tag/publication/asset verification and remaining live checks (shared-dictionary local-missing, Chromium/Electron clipboard host, configured Cloud/BYOK, full named-app matrix, installed clean-profile, five-device Android rerun) pending; no workflow **Verified**; preview only; stable release remains blocked by signing/unverified workflows.
- **Evidence:** live popup close/Esc check above; desktop Rust **215 passed / 5 ignored**, npm build + **107 tests**, fmt PASS, debug desktop exe **28,975,616 bytes**.

**Revision 55 (2026-12-19, v0.1.32-preview release prep — Partial):**
- **Closed/advanced:** version bumped to `0.1.32-preview` (`version_code=132`) across core/desktop/Android/tauri/package manifests and Cargo lockfiles; `verify-version` PASS; release notes written at `docs/release-notes/0.1.32-preview.md`; Android native core rebuilt for all three ABIs (`-SkipBindings`), `android/core-artifacts.json` synced (`core_version=0.1.32-preview`), Android core sync PASS; debug APK rebuilt (18,906,041 bytes, 3 ABI core libs + `assets/local-models.json`); full local gate green; debug desktop exe rebuilt (28,965,376 bytes).
- **Remaining limits / new gaps:** tag `v0.1.32-preview`, hosted release workflow/publication and public asset/SHA-256 verification pending; live verification items recorded in Revision 54 (shared-dictionary local-missing completion/meaning, Chromium/Electron clipboard host, real configured Cloud/BYOK, full named-app matrix, installed clean-profile artifact, five-device Android instrumented rerun) remain pending; installed `v0.1.31-preview` unchanged; preview only (unsigned/debug unless signing secrets configured); no workflow **Verified**; stable release remains blocked by signing/unverified workflows.
- **Evidence:** core `--all-targets` **213 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 0.1524 / p95 0.2739 / mean 0.1485 ms), mobile core **162 passed**, desktop Rust **215 passed / 5 ignored**, npm build + **107 tests**, bench **10 + 1** + `--check` PASS (175 samples p50 0.004 / p95 0.008 / p99 0.029 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks PASS 20 packs/60 cases/238 tokens/100%/100%, ablation 0.0 delta, FFI **12 passed / 1 ignored + 2 conformance**, Windows IME **23 passed** + release DLL, caret **23 passed / 2 ignored**, Android core 3-ABI rebuilt + sync PASS + **33 JVM tests** + `:app:assembleDebug`/`:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21) + privacy guard PASS, contrast **174 / 0 / 12** PASS, fmt PASS, verify-version PASS (`0.1.32-preview`, `version_code=132`), debug desktop exe **28,965,376 bytes**.

**Revision 54 (2026-12-19, live verification of meaning capture/AI selector + local-first dictionary completion — Partial):**
- **Closed/advanced:** live debug verification (Windows 11 Pro 10.0.26200, WebView2 CDP, separate Notepad++ document, fresh temp profile, backups restored with matching SHA-256) passed: legacy `meaningAiSource` migration to `local`; Settings selector Off / Local model pack / Cloud endpoint (BYOK), hints, and independent persistence of `meaningAiSource` vs `assistAiSource`; local-first dictionary completion (`please wel` → `dictionary completion offers=3 source=local-dictionary`, overlay `Local dictionary` badge, diagnostics `activeSource=local-dictionary` / `aiState=local-first` / `localOffers=3`, forced suggest trace without AI wait, no model completion while local offer existed); direct Notepad++ Scintilla capture with non-activating popup (foreground PID/handle/class stayed Notepad++) for `book` local dictionary and `flummoxed` Google web dictionary; independent AI selector live: Off with ghost local → explicit AI-off, Cloud with ghost local → cloud-not-configured fail-closed without local fallback, Local with ghost remote → `AI · Local model pack · Qwen3 4B (Q4_K_M)` Bengali explanation (`ai-local-request`/`ai-local-ok`), and foreground switch to Chrome canceled an in-flight lookup (`stage=cancelled`).
- **Remaining limits / new gaps:** shared-dictionary local-missing completion/meaning, Chromium/Electron clipboard fallback + clipboard restore, real configured Cloud BYOK inference, full Notepad/Chrome/PDF/Gmail matrix, installed clean-profile artifact and five-device Android instrumented rerun remain pending; no workflow **Verified**; stable release remains blocked by signing/unverified workflows.
- **Evidence:** live logs/DOM/diagnostics in `docs/implementation-status.md` and `tested_checklist.md`; all user app-data files restored/verified SHA-256; full release-gate numbers recorded in Revision 55.

**Revision 53 (2026-12-19, meaning fallback order + independent meaning AI source, popup capture guards + local-first dictionary completion — Partial):**
- **Closed/advanced:** `DesktopSettings.meaningAiSource` (`off` default on fresh installs, `local` active verified pack, `cloud` configured Cloud AI/BYOK) is independent of `assistAiSource`, normalized in save/load, migrated once from legacy `assistAiSource` only when the field is absent (local→local, otherwise cloud), explicit values win, and it is included in backup snapshot/merge. Settings → Offline Dictionary adds **Meaning & translation AI** Off / Local model pack / Cloud endpoint (BYOK) with live hints. `compute_definition()` and `dictionary_ai_explain()` use only this source for the final AI stage after installed local pack → shared cache → optional Google Translate web dictionary; local uses the active verified pack via `LocalModelRuntime::has_active_pack`/`active_pack_label` and `run_meaning_ai`, cloud uses configured Cloud AI/BYOK, and off returns an explicit message; popup labels `AI · Local model pack · <pack>` or `AI · Cloud endpoint · <model>`. The meaning popup now shows with Win32 `SW_SHOWNOACTIVATE` (skips redundant show when visible) instead of Tauri `window.show()`, keeping source focus for capture. `read_meaning_surface()` reads Notepad++/SciTE selections directly through Scintilla messages, guards UIA selection and caret-word fallback with the original foreground PID, and checks that PID before clearing clipboard/sending Ctrl+C and restores clipboard if focus moved; traces remain metadata-only. `DictionaryLexicon::complete_prefix` adds deterministic frequency-ranked (or sorted frequency-less) single-word prefix completion; core `DictionaryState::complete_local`/`complete_shared` and `dictionary_completion_offers` provide local-dictionary then shared-dictionary trailing-word completions when learned/engine offers are empty, with `OfferOrigin::DictionaryLocal`/`DictionaryShared` and overlay labels **Local dictionary**/**Shared dictionary**. Automatic AI ghost/proofread is gated by `should_request_auto_ai(local_quiet, has_local_offer)` (`local_quiet && !has_local_offer`), so a local suggestion stays primary and suppresses automatic AI until a local miss; explicit `force_suggest` returns without AI wait when a local suggestion exists and only requests AI on a miss.
- **Remaining limits / new gaps:** no live named-app UI validation of this slice (popup non-activation and Notepad++/SciTE/clipboard capture in real hosts, live meaning AI selector, local-first dictionary completion and AI-wait behavior); installed `v0.1.31-preview` remains unchanged; existing open gaps (descendant UIA selection search, global shortcut fallback, mid-stream memory-pressure pause, installed clean-profile/five-device Android instrumented rerun, experimental Google endpoint no-SLA) remain; no workflow **Verified**; stable release remains blocked by signing/unverified workflows.
- **Evidence:** desktop Rust **215 passed / 5 ignored** (220 tests), npm build + **107 tests**, core `--all-targets` **213 passed / 2 ignored** + `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 0.1533 / p95 0.2585 / mean 0.1468 ms), mobile core **162 passed**, bench **10 + 1** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.008 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks PASS 20 packs/60 cases/238 tokens/100%/100%, ablation 0.0 delta, FFI **12 passed / 1 ignored + 2 conformance**, caret **23 / 2 ignored**, Windows IME **23 passed** + release DLL, Android 3-ABI core rebuilt + artifacts synced + core sync PASS + **33 JVM tests** + debug/test APK BUILD SUCCESSFUL (JDK 21, APK 19,990,575 bytes) + privacy guard PASS, contrast **174 / 0 / 12** PASS, fmt PASS, verify-version PASS (`0.1.31-preview`), debug desktop exe rebuilt (**28,949,504** bytes).

**Revision 52 (2026-12-19, ghost/icon stability + explicit meaning priority — Partial):**
- **Closed/advanced:** Latest debug log showed 1,503 ghost `show` calls (465 redundant on unchanged field snapshots, max 101 consecutive), 338 local ghost cancellations, 361 ghost AI completions (2 ok / 252 no-token failures / 107 partial) and 4,610 read-only icon reads / 4,606 hides. `assist.rs`/`local_model.rs`/`main.rs` fix the trailing-space offer comparison with CRLF-normalized exact identity; local ghost paint waits for a quiet line (40/140/300 ms) while stale offers still hide immediately and never accept; `show_offers` skips redundant window/hook work for identical visible payloads; `window_context` changes invalidate AI offers/requests only and no longer reset local stability or dismissals; the 700 ms UIA miss grace covers pending AI/proofread and is not extended on each miss; confirmed read-only icon detection uses explicit `read-only-field` only with 300 ms hysteresis (sensitive/blocked/foreground change immediate hide) and skips redundant worker hides; automatic local ghost/proofread waits 350/600/1500 ms and needs 1,600 ms idle before a cold load, checks cancel before/after load, and animates busy dots only after first token; `ExplicitAiGuard` + `LocalModelRuntime::run_when_available` make explicit meaning/explain/menu actions preempt background work and wait up to 20 s for the runtime slot; automatic proofread/learning use the background path. Meaning capture retries optional password UIA checks, extends clipboard fallback polling to ~720 ms, closes after two consecutive foreground-loss polls (~400 ms), and traces capture/stage codes without query text.
- **Remaining limits / new gaps:** no named-app live UI typing/icon/meaning click-through was run for this slice; installed `v0.1.31-preview` remains unchanged; descendant UIA selection search and global meaning-shortcut registration fallback remain open; true mid-stream memory-pressure pause remains open; Google consumer endpoint remains experimental/no-SLA; no workflow **Verified**; stable release remains blocked by signing/unverified workflows.
- **Evidence:** desktop Rust **211 passed / 5 ignored** (+7 tests), `npm run build` + **105 tests**, core **212/2 ignored** + `predict_bench` 640 calls (p50 0.1505/p95 0.2127/mean 0.1409 ms), mobile **161**, bench **10+1** + `--check` PASS (175 samples p50 0.002/p95 0.005/p99 0.022 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks 60/238/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 (tests only), contrast 174/0/12 PASS, fmt PASS, verify-version PASS (`0.1.31-preview`), debug exe rebuilt (`28,872,192` bytes); Android native unchanged/not rebuilt.

**Revision 51 (2026-12-19, local model runtime recovery: resident RAM guard, quiet busy/cancel, Qwen3 no-think — Partial):**
- **Closed/advanced:** Diagnosed live debug failure: local ghost requests hit `Busy` while an explicit local call loaded the model and then `model needs 2978 MB RAM` after the loaded pack lowered available RAM; Qwen3 4B also produced ` thinking` reasoning that exhausted output budget. RAM guard now runs only on load/switch and load sets `last_used` for idle unload; dev/test `sha2`/`digest` are optimized (first debug verification ~10 s vs ~188 s). Ghost classification makes Busy/cancel/empty/too-long/sensitive silent, uses throttled non-reportable notices for RAM/unsupported actions, and keeps genuine runtime failures reportable with re-check wording. Qwen3 ChatML prompts append `/no_think`, and `strip_think_blocks` removes closed/unclosed thinking before ghost/editor/accept output.
- **Remaining limits / new gaps:** installed `v0.1.31-preview` remains unchanged; named-app ghost/popup click-through and installed clean-profile artifact checks pending; true mid-stream memory-pressure pause remains open; no workflow **Verified**; stable release remains blocked by signing/unverified workflows.
- **Evidence:** controlled debug desktop WebView2 CDP live check with Qwen3 4B: first rewrite `I am delighted to meet you today.` in 17,740 ms wall (7,660 ms model latency), status `loaded=true`/`availableRamMb=1,150`; second resident rewrite 2,913 ms; debug log showed automatic local ghost `AI done ok=true` (2,449 ms and 3,086 ms) and busy/cancel quiet skips with no new `local.runtime_missing` entries. Full gate: core 212 passed/2 ignored + `predict_bench` 640 calls (p50 0.2486/p95 0.4923/mean 0.2834 ms), mobile 161, desktop 204 passed/5 ignored (+3), npm build + 105 tests, bench 10+1 + `--check` PASS (175 samples p50 0.004/p95 0.013/p99 0.110 ms; typos/grammar 100%, LID 99.1%), langpacks 60/238/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 33 JVM + debug APK BUILD SUCCESSFUL + privacy PASS + core sync PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (0.1.31-preview), debug exe rebuilt (`28,850,176` bytes).

**Revision 50 (2026-12-19, local model selection persistence + pre-load RAM guard — Partial):**
- **Closed/advanced:** `desktop_set_local_ai_source` validates an active local pack, persists only `assistAiSource: "local"` to `desktop-settings.json` and refreshes assist state; Use/install/import wire this into both source selectors, active packs show **Active · local AI source** or offer **Use for AI**, `assistAiSourceHint` names the active pack, and the editor Run-with selector follows the saved source. Runtime RAM pre-load guard requires weights (MiB rounded up) + max(512 MiB, 25% of weights) for the 4K KV cache/buffers; manifest `minRamMb` remains a total-system-RAM gate at verify/install/extraction, so Qwen3 4B is no longer rejected when free RAM is below 8 GB on a 16 GB PC.
- **Remaining limits / new gaps:** true mid-stream memory-pressure pause remains open; live installed/debug UI click-through (Use for AI/install → reopen shows Local model pack + active pack name) and a controlled low-free-RAM Qwen3 4B request were not run; installed `v0.1.31-preview` remains unchanged until a new build; no workflow **Verified** and stable release remains blocked by signing/unverified workflows.
- **Evidence:** core 212 passed/2 ignored + `predict_bench` 640 calls (p50 0.2610/p95 0.5275/mean 0.3145 ms under parallel compile load), mobile 161, desktop 201 passed/5 ignored (+2), npm build + 104 tests (+2), bench 10+1 tests + `--check` PASS (175 samples p50 0.005/p95 0.010/p99 0.033 ms; typos/grammar 100%, LID 99.1%), langpacks 60/100% (238 tokens), ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 33 JVM + debug APK BUILD SUCCESSFUL + privacy PASS + core sync PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (0.1.31-preview), debug exe rebuilt (`28,874,240` bytes).

**Revision 49 (2026-12-19, v0.1.31-preview published — Partial):**
- **Closed/advanced:** PR #118 merged (`ce8c064`) and release prep PR #119 merged (`d35727c`); tag `v0.1.31-preview` pushed; release run **50493619886** succeeded and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.31-preview (2026-12-19T13:40:38Z); every downloaded asset matched `SHA256SUMS.txt` (installer `0f1ca0ee…` 11,912,223 bytes, portable ZIP `8c516e17…` 6,257,349 bytes containing `lekhok-desktop.exe` 18,249,728 bytes, APK `3c7c1d83…` 20,118,449 bytes containing `assets/local-models.json` + 3 ABI libs, standalone EXE `105efede…` 18,249,728 bytes); `--build-info` `version=0.1.31-preview`/`ghost_model=gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`, Authenticode `NotSigned` (installer also `NotSigned`), signing notes `Unsigned preview` / `Debug key (preview only)`; both repos public with Issues enabled. Controlled Windows Edit host live checks verified local/shared/Google/AI fallback and read-only selection before release.
- **Remaining limits:** named-app UI checks (Notepad, Notepad++, Chrome article/PDF, Gmail), Settings Google Translate dictionary click-through, incognito/password/blocked-app live refusal, automatic ghost/icon unchanged on read-only surfaces, installed clean-profile artifact and five-device Android instrumented rerun remain pending; Google web endpoint is an unofficial consumer endpoint with no SLA; existing Cloud users move to the new off-by-default toggle; no workflow **Verified**; stable release remains blocked by signing/unverified workflows.
- **Evidence:** core 212 passed/2 ignored + `predict_bench` 640 calls (p50 0.1481/p95 0.2010/mean 0.1333 ms), mobile 161, desktop 199 passed/5 ignored, npm build + 102 tests, bench 10+1 + `--check` PASS (175 samples p50 0.004/p95 0.009/p99 0.032 ms; typos/grammar 100%, LID 99.1%), langpacks 60/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 33 JVM + debug APK BUILD SUCCESSFUL + privacy PASS + core sync PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS; release workflow all jobs success and downloaded assets verified.

**Revision 48 (2026-12-19, v0.1.31-preview release prep — Partial):**
- **Closed/advanced:** version bumped to `0.1.31-preview` (`version_code=131`) across core/desktop/Android/tauri/package manifests and Cargo lockfiles; Android native core rebuilt for all three ABIs (`-SkipBindings`), `android/core-artifacts.json` synced (`core_version=0.1.31-preview`) and core sync PASS; release notes written at `docs/release-notes/0.1.31-preview.md`; full local gate green; controlled Windows Edit host live checks verified Local (`book` editable/read-only), Shared (local pack temporarily moved/restored by SHA-256), Google web (`flummoxed` translation/phonetic/POS) and AI fallback (`flummoxed` with Google temporarily disabled; settings restored), plus popup status rendering.
- **Remaining limits:** named-app UI checks (Notepad/Notepad++/Chrome/PDF/Gmail), Settings Google Translate dictionary click-through, incognito/password/blocked-app live refusal, automatic ghost/icon unchanged on read-only surfaces, installed clean-profile artifact and five-device Android instrumented rerun remain pending; Google web endpoint is an unofficial consumer endpoint with no SLA; existing Cloud users move to the new off-by-default toggle; no workflow **Verified**; stable release remains blocked by signing and unverified workflows. Tag/publish verification pending release merge.
- **Evidence:** core 212 passed/2 ignored + `predict_bench` 640 calls (p50 0.1481/p95 0.2010/mean 0.1333 ms), mobile 161, desktop 199 passed/5 ignored, npm build + 102 tests, bench 10+1 + `--check` PASS (175 samples p50 0.004/p95 0.009/p99 0.032 ms; typos/grammar 100%, LID 99.1%), langpacks 60/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 33 JVM + debug APK BUILD SUCCESSFUL + privacy PASS + core sync PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (v0.1.31-preview).

**Revision 47 (2026-12-19, explicit meaning on read-only views + Google Translate web dictionary — Partial):**
- **Closed/advanced:** PR #113's writable gate no longer blocks the explicit meaning shortcut: a new privacy-gated `read_meaning_metadata()` + `read_focused_field_for_meaning()` accept readable read-only/static views for UIA selection, bounded clipboard restore and caret-word fallback (with Scintilla foreground child fallback), while automatic ghost/icon/learning/menu paths still require writable evidence and all password/sensitive/site/app/secret/incognito gates stay intact. Google Cloud Translation (Basic v2/Advanced v3 credentials, commands, UI, RSA/PKCS8 deps) is replaced by an opt-in keyless Google Translate web dictionary (`clients5.google.com/translate_a/single`, `client=dict-chrome-ex`, POST form body, 12 s/512 KiB bounds, generic errors, translation/phonetic incl. Bengali fourth-slot/POS-group parsing); `googleTranslateWebEnabled` defaults off and is the only backed-up/merged translation flag; legacy Cloud credentials/files are cleaned best-effort at startup. Both popups render structured translation/phonetic/POS cards, cache/pull the latest payload via `meaning_popup_state` after listener attach, and only cancel on confirmed different foreground PID when owner PID is known.
- **Live controlled-host verification (debug desktop, Windows 11 x64, WebView2):** fixed popup `statusLine` global collision (status/result text now updates) and clipboard fallback shortcut-modifier race (bounded wait + 120 ms settle before Ctrl+C); verified Local dictionary (`book`, editable + read-only TextBox), Shared dictionary (`book`, local pack temporarily moved/restored by SHA-256), Google web dictionary (`flummoxed` → Bengali translation/phonetic/verb group), and AI fallback (`flummoxed` with Google temporarily disabled → AI dictionary result); settings and dictionary pack restored. Named-app workflows (Notepad/Notepad++/Chrome/PDF/Gmail), Settings toggle click-through, incognito and installed public-artifact checks remain pending.
- **Remaining limits / new gaps:** named-app UI checks (editable/read-only selections and caret fallback in Notepad/Notepad++/Chrome/PDF/Gmail; Settings toggle click-through; incognito/password/blocked refusals; automatic ghost/icon unchanged on read-only surfaces) remain pending. The web endpoint is an undocumented consumer endpoint with no SLA and may rate-limit/block/change; existing Cloud users are intentionally moved to the new toggle off by default. No version bump, tag/release, installed clean-profile check, five-device Android rerun, or workflow **Verified**.
- **Evidence:** core 212 passed/2 ignored + `predict_bench` 640 calls (p50 0.1453/p95 0.2089/mean 0.1295 ms), mobile 161, desktop 199 passed/5 ignored, npm build + 102 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.005/p99 0.021 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks 60/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 33 JVM + debug APK BUILD SUCCESSFUL + privacy PASS + core sync PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS (unchanged 0.1.30-preview), debug exe built (28,839,424 bytes).

**Revision 46 (2026-12-19, v0.1.30-preview published — Partial):**
- **Closed/advanced:** PR #116 merged (`60c8300`), tag `v0.1.30-preview` pushed, release run **50476926621** published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.30-preview (2026-12-19T10:42:40Z); every downloaded asset matched `SHA256SUMS.txt` (installer `c47769ca…` 11,992,526 bytes, portable ZIP `973d068d…` 6,369,161 bytes containing `lekhok-desktop.exe` 18,537,472 bytes, APK `db2a5419…` 20,118,449 bytes with shared catalog asset + 3 ABI libs, standalone EXE `1e4a0e09…` 18,537,472 bytes); `--build-info` `version=0.1.30-preview`/`ghost_model=gpt-6-luna`/`google_oauth_client=builtin`/`google_oauth_client_secret=embedded`, Authenticode `NotSigned`, signing notes `Unsigned preview` / `Debug key (preview only)`; both repos public with Issues enabled.
- **Remaining limits:** live UI checks of open-only Issues panel, Keyboard shortcuts, remembered Drive passphrase/interval/startup catch-up/Lock/Disconnect with real Google account, real provider auth/quota/reasoning, updater, throttled >60 s download, installed clean-profile artifact, five-device Android instrumented rerun and Qwen3 `/no_think` port remain pending; no workflow **Verified**; stable release remains blocked by signing/unverified workflows.
- **Evidence:** core 212 passed/2 ignored + `predict_bench` 640 calls (p50 0.1454/p95 0.1804/mean 0.1263 ms), mobile 161, desktop 198 passed/5 ignored, npm build + 102 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.008 ms; typos/grammar 100%, LID 99.1%), langpacks 100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 33 JVM + debug APK BUILD SUCCESSFUL + privacy PASS + core sync PASS, contrast 174/0/12 PASS, fmt PASS, verify-version PASS; release workflow all jobs success and downloaded assets verified.

**Revision 45 (2026-12-19, open-only GitHub Issues menu + v0.1.30-preview release prep — Partial):**
- **Closed/advanced:** Issues menu now fetches only open issues (`state=open`), parser drops closed issues and PRs, and UI labels/badges/messages are open-only (current repo state: 0 open / 34 closed). Version bumped to `0.1.30-preview` (`version_code=130`) across manifests/lockfiles/config; Android native core rebuilt for all three ABIs and artifacts synced; release notes written; full local gate green; `download` timeout test holds the stalled socket open 5 s for CI stability (10/10 local repeat passes) and Android 3-ABI artifacts resynced after the core test source changed.
- **Remaining limits:** live UI check of the empty open-issues panel, Keyboard shortcuts panel, remembered Drive passphrase/interval/startup catch-up/Lock/Disconnect with a real Google account, real provider auth/quota/reasoning, updater, throttled >60 s download, installed clean-profile artifact, five-device Android instrumented rerun and Qwen3 `/no_think` port remain pending; tag/release publication and asset verification pending; no workflow **Verified**.
- **Evidence:** core 212 passed/2 ignored + `predict_bench` 640 calls (p50 0.1454/p95 0.1804/mean 0.1263 ms), mobile 161, desktop 198 passed/5 ignored, npm build + 102 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.008 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks 60/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, Android 33 JVM + debug APK BUILD SUCCESSFUL + privacy PASS + core sync PASS, contrast 174/0/12 PASS, fmt PASS, debug desktop exe rebuilt, version verifier PASS.

**Revision 44 (2026-12-19, automatic Drive sync + complete Keyboard shortcuts reference + issue backlog hardening — Partial):**
- **Closed/advanced:** `backup.rs` adds opt-in Credential Manager `sync-passphrase` storage (separate account under `app.lekhok.desktop.drive`, testable secret-store seam), cleared by Lock/Disconnect/toggle-off, restored at startup for auto-sync, used for manual sync when input is blank, never written to settings/backups/Drive/logs. `driveSyncIntervalSecs` (1/5/15/30 min presets, default 5) and `driveRememberPassphrase` are machine-local (excluded from snapshots/portable sync); 5-second-lightweight scheduler runs while open/tray with startup catch-up, manual-Sync refresh, bounded retry/backoff, success reset, auth pause and no fully-closed service. Status/UI show interval, remembered/in-memory state, ready/waiting reasons and next sync. Settings → Keyboard shortcuts is now the complete searchable reference (editable global + ghost keys, fixed global shortcuts, caret menu keys, editor/Settings/learned-data/color-picker/popup keys) with live `Active now` registered values and a Help link. Release issue backlog #1–#34 triaged to six root causes; `report_issue` routes info/details to non-reportable toast, legacy non-actionable entries filtered, `issue_report_now` refuses notices, assist/prewarm notices non-reportable, updater reports only unexpected checksum/permission/helper failures, and core adds 400 API-key redaction/auth and Gemini MAX_TOKENS non-reportable regression tests.
- **Remaining limits:** live UI checks for shortcuts search/live state, passphrase remember/restart/startup catch-up/interval/lock/disconnect with a real Google account, installed clean-profile checks, real provider auth/quota/reasoning, updater, >60 s throttled download/resume/inference, five-device Android instrumented rerun and Qwen3 `/no_think` port remain pending; 34 open issues await next fixed preview release and live verification before closing; Android unchanged; no workflow **Verified** and no tag/release.
- **Evidence:** core 212 passed/2 ignored + `predict_bench` 640 calls (p50 0.1457/p95 0.1880/mean 0.1284 ms), mobile 161, desktop 198 passed/5 ignored, npm build + 101 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.013 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), langpacks 60 cases/100%, ablation 0.0, FFI 12/1+2, caret 23/2 ignored, Windows IME 23 + release DLL, contrast 174/0/12, fmt PASS, debug desktop exe rebuilt.

**Revision 43 (2026-12-19, download resilience + shared local catalog + AI issue hygiene — Partial):**
- **Closed/advanced:** desktop/Android now share `core/catalog/local-models.json` (9 curated models, same pinned HTTPS GGUF source URLs, exact bytes/SHA-256, licenses, RAM tiers and ChatML/Llama-3/Gemma-3 prompt templates); desktop has one unified Local AI list with direct resumable downloads, cancel/progress phases and verified imports; Android has one unified list using the same catalog/source, no INTERNET permission, external-browser download and verified raw-GGUF/`.lekhokmodel` import. `core/src/download.rs` replaces overall-deadline download paths in model catalog/updater/dictionary with idle-timeout resumable transport; updater gains staged sanitized errors and non-reportable update-available toast; cloud AI classifies quota vs rate limit/auth, disables Gemini Flash thinking, keeps ghost strict without empty escalation, circuit-breaks ghost failures, keeps expected failures out of reportable issues, and issue reports use a safe code/action allowlist plus event-time version/build.
- **Remaining limits:** live throttled >60 s download/resume/cancel/inference check, desktop/Android unified list UI checks, real provider auth/quota/reasoning checks, five-device Android instrumented rerun, installed/clean-profile checks, and the separate Qwen3 `/no_think` patch port remain pending; providers exposing no verified provider-specific reasoning control fall back to per-model ghost circuit-breaking; no workflow **Verified**.
- **Evidence:** core 210 passed/2 ignored + `predict_bench` 640 calls (p50 0.1571/p95 0.3533/mean 0.1707 ms), mobile 161, desktop 192 passed/5 ignored, npm build + 97 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.005/p99 0.009 ms; typos/grammar 100%, LID 99.1%), langpacks 60 cases/100%, ablation 0.0, FFI 12/1+2, caret 23/2, Windows IME 23, Android JVM 33, 3-ABI Android core rebuilt + sync PASS + debug APK BUILD SUCCESSFUL with shared catalog asset packaged; contrast 174/0/12, fmt PASS; debug desktop exe built.

**Revision 42 (2026-12-19, universal writable-surface scope — Partial):**
- **Closed/advanced:** desktop `classify_field_text` now blocks only policy-mandated private/financial labels (password/passwd/passcode/passphrase/pincode/PIN, card/credit/debit/cardholder/CVV/CVC/CSC/security-code/expiry/expiration, OTP/one-time/verification/verify/2FA/MFA/two-factor/authenticator/recovery codes or phrases/seed phrase, bank/banking/finance/financial/payment/billing/account/routing/sort/IBAN/SWIFT/IFSC/UPI/SSN/social-security/tax-id, API/access/secret/private keys); ordinary URL/Email/Search/Code/phone/date fields map to Normal, chat/prompt/composer/message fields map to Chat, and `site_rules` allows ordinary browser/Gmail writing fields while blocking sensitive kinds/apps. `read_focused_field_inner` rejects sensitive kinds before reading text and Scintilla editors map to Normal instead of sensitive Code. All user-writable focused controls—native editors, browser chrome, Google/page search boxes, contenteditables, Gmail/ordinary fields, code editors, ChatGPT/Gemini/Claude prompts, etc.—share the writable probe, icon/ghost/popup paths and read-only selection rules. Focused/enabled/focusable browser/Electron Edit/ComboBox controls with TextPattern/ValuePattern gain positive writable evidence when `IsReadOnly` is unavailable; explicit read-only signals always win and static document surfaces stay non-writable. Core/Android privacy enums and existing secret/card/token/URL-link/email AI-learning guards remain unchanged.
- **Remaining limits:** live UI matrix (Chrome Google search, ChatGPT/Gemini/Claude prompts, Gmail fields/compose, page URL/search inputs, Notepad/Word/VS Code/native fields, static/read-only text, password/PIN/card/OTP/finance/blocked apps/incognito) remains pending; providers exposing no UIA editable/caret information remain unsupported without forbidden keylogging/OCR; no workflow **Verified**.
- **Evidence:** desktop Rust **185 passed / 5 ignored**, npm build + **93 tests**, fmt PASS; full local gate (merged with PR #112 learning slice): core `--all-targets` **198 passed / 2 ignored** + `predict_bench` 640 calls (210 non-empty, 0 blocked; p50 0.2536 / p95 0.4756 / mean 0.2649 ms, under parallel gate compile load), mobile core **159 passed**, bench **10 + 1 tests** + `--check` PASS (175 samples p50 0.003 / p95 0.005 / p99 0.010 ms; typos/grammar 100%, LID 99.1%, next-word 0.0%), `langpacks` PASS (60 cases, 100% accuracy/coverage), `ablation` PASS (0.0 delta), FFI **12 passed / 1 ignored + 2 conformance**, desktop caret-icon **23 passed**, Windows IME **23 passed**, Android core sync PASS + debug APK **BUILD SUCCESSFUL** (JDK 21), contrast **174 pairs / 0 below / 12 manual review PASS**; local synthetic Chrome UIA metadata probe confirmed Edit `IsReadOnly=false` for contenteditable/textarea/search and `IsReadOnly=true` for readonly input/RootWebArea/static text; writable static test normalizes CRLF for Windows CI; debug desktop exe rebuilt.

**Revision 41 (2026-12-19, browser address bar omnibox exception — Partial):**
- **Closed/advanced:** Chrome/Edge/Firefox browser address-bar UIA surfaces (`OmniboxViewViews`/`OmniboxView`, `Address and search bar`, `Search or type URL`, `Search or enter address`, `urlbar`) are recognized as browser omniboxes and classified `FieldKind::Normal`/allowed even on Gmail tabs, so the writable probe permits the automatic AI icon/ghost/popup in an allowed browser. Generic page URL inputs (`Website URL`), Gmail Search/Subject/To/Cc/Bcc, non-browser address labels and all sensitive/secret/incognito/app gates remain blocked. Existing URL/link/email/long-token guards for AI/learning still apply; no diagnostics/logging of address text added.
- **Remaining limits:** live Chrome address-bar UI check (icon/ghost/popup, page URL field still silent) and installed artifact check pending; only `chrome`/`msedge`/`firefox` are recognized, localized browser UI without a known class/label stays conservatively URL/blocked; raw checkbox/field-kind diagnostics remain metadata-only; no workflow **Verified**.
- **Evidence:** desktop Rust **179 passed / 5 ignored** (+1 new omnibox site-rules test; updated classification test), npm build + **90 tests** (+1 static), fmt PASS; full local gate core 195/2 ignored, mobile 157, bench 10+1 + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.011 ms; typos/grammar 100%, LID 99.1%), FFI 12/1 ignored + 2 conformance, Windows IME 23, Android core sync PASS + debug APK BUILD SUCCESSFUL, contrast PASS; debug desktop exe built. Details in `docs/implementation-status.md` and `tested_checklist.md`.

**Revision 40 (2026-12-19, writable-surface gating vertical slice — Partial):**
- **Closed/advanced:** one shared writable probe (`UIA_IsReadOnlyAttributeId` text-range attribute with selection/document fallback, ValuePattern `CurrentIsReadOnly`, native Scintilla `SCI_GETREADONLY`, Edit/RichEdit `ES_READONLY`, password/sensitive/site/app gates) treats unknown/static text as non-writable; read-only signals always win. Auto ghost/learning/AI/proofread/force-suggest/force-review/force-check and caret icon now require writable; read-only focus hides the ghost, cancels pending work, suppresses learning, clears context and uses the existing diagnostics without content. Writable fields capture selection scope in the explicit popup; read-only selections opened with `Ctrl+Shift+Space` are selection-only (`writable:false`, Copy enabled, Apply disabled); read-only with no selection gives a polite select-text warning and no model call; pending Apply revalidates writable state and whole-field reads refuse non-writable surfaces. Frontend defaults missing `writable` to false and shows read-only Copy-only status.
- **Gaps/limits:** live UI checks in Notepad, Chrome, Notepad++ and sensitive fields and installed-artifact checks remain pending; no workflow **Verified**. Providers that expose TextPattern but not `IsReadOnly` are conservatively non-writable by requirement. Scintilla selection-only popup remains unsupported (read-only Scintilla hides automatic paths; explicit selection copy in Notepad++ is not captured). Automatic writeable-field behavior still requires the master Write anywhere switch to stay on, per existing settings semantics.
- **Evidence:** desktop Rust 178 passed/5 ignored, npm build + 89 tests, fmt PASS, debug desktop exe built; full local gate core 195/2 ignored, mobile 157, bench 10+1 + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.014 ms; typos/grammar 100%, LID 99.1%), FFI 12/1 ignored + 2 conformance, Windows IME 23, Android core sync PASS + debug APK BUILD SUCCESSFUL, contrast PASS; details in `docs/implementation-status.md` and `tested_checklist.md`.

**Revision 39 (2026-12-19, personal learning spelling correction slice — Partial):**
- **Closed/advanced:** new local-first learning pipeline (`desktop/src-tauri/src/learning.rs` background worker; editor boundary pause/Enter/blur and external focus-loss finalization) corrects spelling before insert-only storage using correction memory, local dictionary valid words/phrases and builtin/dictionary typo fixes; unresolved words/phrases can use explicit `learningAiSpelling` (off by default) with local `.lekhokmodel` or cloud AI, language-neutral `SpellCorrect` instruction, protected URL/email/number/token handling and strict spelling-only validation + correction caching. `Predictor::observe_new_only`/`Engine::learn_corrected` skip exact existing words/phrases/ngrams and dictionary-valid targets without count/recency increments; new context n-grams/new phrases store once. Existing DPAPI profile schema v3, Learned Data and passphrase Argon2id+AES-256-GCM backup/Drive sync unchanged. Editor inline AI chips now join AI-inserted guard; profile backup merge covers the new toggle.
- **New/remaining gaps:** AI fallback is explicit opt-in (remote mode sends unresolved bounded words/phrases to configured endpoint; UI discloses source), local dictionary coverage depends on installed `.lekhokdict`/shared cache (per-language offline dictionaries still needed to avoid AI calls), strict insert-only skip freezes newly learned counts so ranking keeps existing count-based scoring (standard frequency/decay + negative dismiss/undo feedback remain open), existing stored typos are not retroactively cleaned, OAuth/Drive and AI live UI checks plus five-device Android instrumented rerun and installed-artifact checks are still pending; no workflow is **Verified**.
- **Evidence:** core 198/2 ignored, mobile 159, desktop 181/5 ignored, npm build + 89 tests, bench 10+1 + `--check` PASS, FFI 12/1+2, Windows IME 23, caret 23/2, Android 3-ABI core sync PASS + debug APK build PASS, contrast PASS, fmt PASS (details in `docs/implementation-status.md` and `tested_checklist.md`).

**Revision 2 (2026-11-21, after the Phase 1 build):** the P0 correctness slice in
[implementation-plan.md](implementation-plan.md) has landed. Mid-line acceptance, exact
preview/accept parity, caret-scoped grammar, app identity with per-app disable, the
forgotten-seed fix, the solid-colour bar, code-point-safe acceptance, lower latency
constants, a benchmark, CI, and a test for each invariant are now in the code. Test and
benchmark evidence is in [docs/implementation-status.md](docs/implementation-status.md).
The three launch workflows are still **Untested** under §2.5, because no real UI pass
has been recorded: a green build is not a compatibility result. Bengali direct input in
other apps, language packs, signing/auto-update, and the accessibility work remain open.

**Revision 3 (2026-11-21, first live UI trial):** the focused-line pass and the writer's
feedback exposed three real defects, now fixed in code:

- **Destructive mid-word "fixes" removed.** The live predictor used to spellfix the word
  being typed, which offered `sho → so` and `show → how` — deleting characters the writer
  had just typed. A mid-word correction must now *extend* the word (`markt → market`) or
  keep its first letter at 4+ characters (`recieve → receive`); finished words are still
  corrected after a space, and same-length slips go through `fix_word` / the review
  shortcut. Grammar edits also run without a trailing space now, so `he dont` → `doesn't`
  appears while the word is complete.
- **Whole-field context, not one line.** The UIA reader now returns up to 600
  characters of earlier text in the same field (bounded by the editor/field
  range), with value-only and Scintilla fallbacks. `PredictRequest.context`
  feeds next-word, phrase-chain and spelling ranking, so a continuation can follow the
  paragraph instead of the last four words. Correction targeting stays on the current
  line so an accepted fix never retypes earlier text. `PredictRequest` wire compat is
  preserved (`context` is optional and defaults to empty).
- **A forced review shortcut.** `Ctrl+Alt+F` checks the focused line on demand: every
  grammar edit plus the spelling fix for the last word, even mid-word; if the line is
  clean and AI assist is on, it asks for a continuation instead.
- **A usable base vocabulary.** ~450 common English words and ~30 natural continuation
  lines were added, so spell-check has real candidates on a fresh profile instead of
  only the business/email seed.

Evidence: 93 core tests and 16 desktop tests pass; `predict_bench` (release, 640 EN/BN
calls, Auto ranking) is p50 0.6682 ms, p95 2.0516 ms, mean 0.9195 ms, 0 blocked, 190 non-empty. That
benchmark does not yet pass `context`, so the whole-field path adds only the UIA read
in the overlay. The three launch workflows remain **Untested** under §2.5 until the
writer's UI pass is recorded.

**Revision 4 (2026-11-21, release engineering and policy hardening):** the private
source repository now has GitHub CI and a tagged/manual release workflow. Every push
runs tests and builds a debug APK; a `main` push builds the NSIS installer and a
portable ZIP; a `v*` tag or approved manual run publishes checksums and assets to the
public `rjruet/compilot-release` repository. The release workflow refuses a stable
release without Windows Authenticode and Android keystore secrets; Tauri's Windows
`signCommand` signs the EXE before NSIS packages it. Policy fixes in the same build:
all desktop apps ship **off** until enabled, a per-app disable clears a pending
preview, assist AI is a separate **off-by-default** switch, Search fields are blocked,
the external phonetic/UniBijoy offer runs the same app/privacy gate as prediction,
and an `Offer` carries its app/field identity so accept cannot land in another field.
An unsigned `v0.1.1` preview is published on the public repository (previous
`v0.1.0-preview` kept as rollback); a signed stable release and the signing
secrets are still pending. The three launch workflows remain **Untested**.

**Revision 5 (2026-11-24, completed Windows slice):** Bijoy Classic Unicode now
provides the behavior behind persisted `unibijoy`, with the existing TSF GUID
unchanged. Focused live Notepad codepoint checks passed for **কি, কো, আ, ক্ত**,
including pre-base vowels, `g` conversion, conjuncts/reph/phalas, exact
Backspace, and no AltGr mapping; Avro and English passthrough still pass. Word,
Gmail, 32-bit hosts, elevated windows, and the secure desktop remain unverified.
The staged/installed TSF release mismatch was repaired: the release DLL SHA-256
is `A7928D76D0C5ACF4A8F5E02CF059A36384756FEBC9D545C5BA66DCAC4A0D542D`,
the English profile code is present, `status.ps1` reports the corrected state,
and the bundle verifier now fails on a stale payload. The optional AI layer now
has one OpenCode provider with separate Zen/Go URLs and models, a shared key,
schema-2 migration, official endpoints, `x-opencode-session`, and an
identifiable User-Agent; public catalog discovery passed (108 Zen, 37 Go), but
authenticated inference is **not verified** because no user key was supplied.
Windows now matches Android's `.lekhokmodel` import/store/select/remove flow and
bundles llama.cpp `v1.0.0` (`b1b770d`) for x64; real English/Bengali inference
smoke passed in 184.68 s. A native non-activating caret-adjacent AI icon passed
21 unit tests, the native window contract, and live Notepad visibility/focus/click
checks. Final gates are recorded in Appendix D. **No compatibility workflow is
Verified, and the v0.2 gate remains unmet.**

**Revision 6 (2026-12-11, live Windows app matrix):** a local debug build from
`33a1600` passed ghost display, Tab acceptance, Esc dismissal, and stale-offer
withdrawal in Windows 11 Notepad 11.2609.11.0, Notepad++ 8.6.2, Chrome
158.0.8127.108, Edge 158.0.4370.61, and the Gmail compose body; Notepad also
passed mid-line suffix preservation and the suffix-case `Ctrl+Z` restore, and
Gmail passed `Ctrl+Z`. The caret icon/menu is live in Chrome and Esc closes it;
a Chrome password input is fail-closed. Two defects were found and fixed: the
Windows 11 Notepad `Pane` wrapper is now resolved to its `Document`, and `Esc`
now suppresses the same line until the text or caret changes instead of being
repainted on the next 80 ms tick.

The new TSF payload `6D6A463A...735A7E` passed Avro and Bijoy exact codepoints
(`আমি ভালো আছি ` and `কি`/`কো`/`আ`/`ক্ত`). The English suggestion profile
activated and passed `abc ` through, but `ba` + Tab inserted a literal tab; no
candidate appeared because `EnglishSuggester` starts empty and the TSF service
does not seed it. TSF Avro also passed in a Chrome textarea (U+0986 U+09AE U+09BF
U+0020); Gmail-compose TSF and Word remain open.

The matrix also found real limits: WPS Writer 12.1.0.29681 focuses a `KxWpsView`
Group with an empty `ValuePattern` and no `TextPattern`; VS Code 1.146.0 is
readable but `FieldKind::Code` is classified sensitive, so the privacy policy
suppresses suggestions by design; Word 2007 12.0.4518.1014 (32-bit) exposes
`_WwG` without `TextPattern`, and 64-bit Word is unavailable on this host.
Line-end `Ctrl+Z` under synthetic SendInput undid the whole line in
Notepad/Notepad++/Chrome/Edge (host undo grouping); the suffix case restored the
expected base. The new-build TSF payload is installed; its English suggestion
profile remains unseeded. The signing PFX is absent. **No compatibility row
becomes Verified; W1 and W2 remain Partial.**

The CI-built installer from `main` `1a53074` (11,095,646 bytes, SHA-256
`7B65A683...`), the installed desktop app (SHA-256 `2D3F9BFD...`) and the
installed TSF payload (597,504 bytes, SHA-256 `94CC8642...`) passed the installed
release Notepad Tier 0 suite and a final Avro/Bijoy check in a fresh process.
**No workflow becomes Verified; W1 and W2 remain Partial.**
**Revision 7 (2026-12-11, configurable "Suggest now" key):** added a global
`Ctrl+Alt+G` shortcut, rebindable in Settings with collision fallback, that
paints the inline ghost immediately instead of waiting for the pause. It tries
local offers first and only asks an enabled model when local returns nothing;
app, privacy, sensitive-field and incognito gates are unchanged. Live Notepad
11.2609.11.0: auto ghost 138 ms, Esc hides, the shortcut repaints on the first
poll; Tab after the forced offer failed in the installed release while the
normal auto ghost accepts. Desktop 64 passed/3 ignored (+2), web build + 3
tests, fmt PASS. A.1.2's separate force-suggestion binding is configurable;
A.1.9 is **Partial** because the forced offer's accept path is not reliable.
The hook-lifecycle fix and live re-test remain open; arbitrary key capture and
live Word/Gmail/WhatsApp coverage also remain open. **No workflow becomes
Verified.**
**Revision 8 (2026-12-11, inline acceptance and BYOK):** the force chord is now
ignored by the hook, the hook installs before paint, the painted offer is frozen
on the accept keydown, synthetic text waits for the chord release, and long
continuations are injected per character. Correction offers are excluded from
the inline ghost; fixes remain on the explicit review action. The ghost is
positioned on the caret baseline in the host font with no Tab badge, verified by
a Notepad 11 screenshot. The reader now supplies the whole preceding field text
(up to 8,000 chars) as context. The AI ghost prompt is continuation-only and
rejects a full-line rewrite. OpenCode Go BYOK is live with
`deepseek-v4.1-flash`: a sentence continuation measured 2,126 ms; local word
completion is ~130-200 ms. The UI now sends the core's `open_code` provider
spelling, and the active-lane model gate is fixed. Desktop 64 passed/3 ignored;
web build PASS; fmt PASS. The installed release has not been re-tested
with this build; the synthetic harness occasionally leaves key-repeat garbage or
a stuck Tab. A.1.9 remains **Partial** until the installed re-test.
**No workflow becomes Verified.**
**Revision 9 (2026-12-11, reliable accept and Ctrl+Space):** the hook ignores
injected keys; tests can opt in for accept/dismiss only with
`LEKHOK_ALLOW_INJECTED_ACCEPT`. AI-enabled line boundaries defer local fragments
and the empty local slot is no longer hidden while the model runs, so the AI
continuation paints. Long accepts inject at 12 ms/char; live debug runs appended
`I will share my comments with you shortly.` and `It appears to be in order.`
with 0 backspaces, and the document was unchanged before Tab. Ctrl+Space is the
default "Suggest now" key and is registered. Desktop 64 passed/3 ignored; core
156 passed/2 ignored; web build and fmt PASS. The 28b164d installer reset the
app data once (restored); preserving the profile/settings on upgrade is a P0
blocker. A.1.9 remains **Partial** until the installed release is re-tested.
**No workflow becomes Verified.**

**Revision 10 (2026-12-11, allow-list sync, learning purity and modes):** a
new/cleaned engine now receives the saved `enabledApps` list at startup; without
it the allow-list was only in settings and every app stayed disabled. Accepting a
suggestion records a transition and the learner skips it, so accepted AI text
never becomes learned style (live: 727-byte profile unchanged after accepting).
Added `clean_learned_words` with a backup and a Settings button. The native AI
icon anchors 8 logical px above the caret (DPI-scaled). The caret menu has a
Neutral/Formal/Friendly/Extended/Concise suggestion dropdown mapped to
style/length; Extended allows a short paragraph and 5 ghost lines. Desktop 67
passed/3 ignored; web build and fmt PASS. Live clicks of the clean button and
dropdown, the installed release and the icon position are still untested.
A.1.10 (upgrade data reset) remains P0. **No workflow becomes Verified.**

**Revision 16 (2026-12-12, ghost streaming and latency):** OpenAI-compatible
cloud requests now stream SSE deltas, and the first partial creates a ghost
offer even when the local profile is empty. The ghost request is capped at 256
tokens, 600 chars of context and 8 s; balanced idle delay is 250 ms, the minimum
interval is 600 ms, and one shared HTTP agent keeps connections warm. OpenCode
Go ghosts use `gpt-6-luna` while explicit actions keep the configured model.
The caret icon is centered over the caret, follows typing and new lines with a
700 ms grace cache, and paints three busy dots during a request. The action
panel is pinned/toggleable by icon click and Ctrl+Shift+Space; the icon accent
follows the ghost color and the floating bar follows the theme. Endpoint
measurement: old `deepseek-v4.1-flash` first token 2,106 ms; `gpt-6-luna`
832 ms; `claude-haiku-5-5` was fast on a short prompt but unstable because it
sometimes spent the whole budget on hidden reasoning. In-app trace: first token
920–1,403 ms, total 1,204–1,493 ms. Core 159/2 ignored; desktop 72/3 ignored;
web build and fmt PASS. The installed `v0.1.6-preview` UI check passed and
`RELEASE_REPO_TOKEN` now publishes end to end; the installed first paint is
2.8–2.9 s, so the 1 s latency target remains open. **No workflow becomes
Verified.**

**Revision 28 (2026-12-16, typing responsiveness, correction priority and offline dictionary meaning shortcut):**
Typing is decoupled from prediction and correction work: input hides stale
ghost/chips without layout/prediction, keyup only refreshes navigation when
text is unchanged, prediction is single-flight/coalesced with stale guards and
a 70 ms quiet floor, local inline checks wait 300 ms and AI inline 1800 ms only
after local empty/focus; composition/blur cancels timers; scroll uses rAF and
ghost rendering is cached. Assist/caret-icon loops skip own-process UIA reads
and sleep longer while disabled. Tab acceptance priority is typo/learned/
dictionary → grammar/punctuation → AI → ghost with immediate offset shifting
for remaining chips. New core `lexicon.rs` adds an open-license dictionary
index, auto-direction lookup, valid-word/frequency data and deterministic
Damerau–Levenshtein typo candidates with strict tie/proper-noun/URL/secret
guards; new desktop `.lekhokdict` loader/verifier and commands support atomic
pack install/reverify/remove/lookup; `scripts/build-dictionary-pack.mjs`
builds deterministic packs requiring explicit open license/source/attribution.
Settings adds Offline Dictionary panel with both toggles off by default.
Ctrl+Shift+` meaning popup uses editor selection/caret word, local dictionary
first, and explicit AI fallback only on a local miss when AI is configured and
not incognito/sensitive/secret. Gates: core 182/2 ignored, desktop 115/5
ignored, npm build + 37 tests PASS, bench PASS (175 samples; p95 0.004 ms),
IME 23, FFI 12/1+2 conformance, Android 3-ABI core rebuilt and sync PASS;
fmt/privacy PASS.
Still open: real open dictionary data pack not yet built/bundled, ≥500 EN/BN
typo/false-correction benchmark not yet added, external-app meaning popup not
implemented (info toast only), live named-app UI checks and instrumented
Android test pending; no workflow Verified. PR #71 subsequently merged to main
(`fafa64d`) and release prep bumped the tree to `0.1.17-preview` with rebuilt
Android libraries; public pre-release `v0.1.17-preview` published by release run
49842544865 (all assets matched `SHA256SUMS.txt`; unsigned preview/debug).
**No workflow Verified.**

**Revision 101 (2027-01-02, Google Drive sync OAuth recovery and convergent merge - Partial):**
- **Closed/advanced:** Fixed the local-build OAuth dead end: missing embedded `LEKHOK_GOOGLE_CLIENT_SECRET` now reports an actionable path (official build, rebuild with the secret, or custom client ID/secret under Sync -> Advanced, where optional fields were restored; blank still uses the built-in client, supplied secrets bind in Credential Manager per client and never borrow the built-in secret, and the input is cleared after use). Made learned-data sync convergent: snapshots carry a profile revision clock so profile-only changes advance merge order, equal-metadata merges tie-break on canonical content (commutative), device-local stats/preferences/engine disabled-apps are excluded from the shared snapshot, and hashed tombstone clocks/clears let re-learned/repaired/cleaned entries win over older removals across devices (synced tombstone sets applied exactly on apply). `perform_sync_inner` re-merges (bounded) when settings/profile changed during the network call instead of overwriting them. Drive handling now fails closed: account lookup errors do not fall back to folder IDs, known roots are verified by ID, duplicate shared files and missing ETags abort uploads, listings paginate, 403 rate limits are transient, revoked refresh tokens set `needs_reconnect`, and connect/confirm/check/disconnect share the sync guard; passphrase session/remembered state refreshes on new input and clears when Remember is turned off. First-sync zero clocks are stamped after merge.
- **Evidence:** Desktop Rust **305 passed / 5 ignored** (+4: tombstone-clear propagation/commutativity, profile-only clock bump, equal-metadata commutativity, zero-clock stamping); web build + **167 tests**; contrast **246/0/12** PASS; core **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final rerun p50 0.1563 / p95 0.3234 / mean 0.1608 ms; parallel-load p50 0.3063 / p95 1.5161 / mean 0.4600 ms); bench **10+1** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.015 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; Android core sync/privacy PASS + JVM 33/0 + assembleDebug PASS (APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`).
- **Remaining gaps:** live Google sign-in/folder confirmation, two-device merge and conflict, revoked-token reconnect, wrong-passphrase and disconnect-race behavior remain Untested with a real account (unit/static only); local builds still need `LEKHOK_GOOGLE_CLIENT_SECRET` at compile time for the built-in client (CI/release builds embed and verify it; Advanced custom-client path covers local/custom builds); hashed tombstone clears accumulate in snapshots; no compatibility row **Verified**; no version bump/tag/release in this slice.

**Revision 100 (2027-01-01, Floating bar rounded backdrop, Settings button and bar keyboard button removed - Partial):**
- **Closed/advanced:** Rounded `.bar-backdrop` to `border-radius: 22px`, matching `.editor-card` (`border-radius: 18px`) at its 4px inset so the outer background and inner gradient card are concentric in collapsed (200x40/192x32) and expanded (560x56/552x48) states. Added expanded `barSettings` button before power (`title`/`aria-label` `Open Settings`) calling `desktop_open_settings` `{section:"appearance"}` so Settings opens directly on Appearance. Removed `barKeyboard` markup/icon and `keyboard_open` click handler from the floating bar; Lekhok Keyboard remains on the main toolbar and tray menu. Static tests assert 22px/18px radii, Settings command/behavior and bar keyboard absence while main keyboard remains; README/architecture/status/checklist/plan updated.
- **Evidence:** Desktop Rust **301 passed / 5 ignored**; web build + **167 tests**; contrast **246/0/12** PASS; core **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (quiet serial p50 0.1447 / p95 0.1832 / mean 0.1250 ms; parallel-load p50 0.3880 / p95 1.1619 / mean 0.4898 ms); bench **10+1** + `--check` PASS (175 samples p50 0.003 / p95 0.006 / p99 0.020 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; Android JVM 33/0 + assembleDebug PASS (APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`). Live clean debug exe **30,534,144 bytes** at 2027-01-01 23:35:18, no seam, **26/26 checks PASS** (real Win32 hover/click/drag + CDP + WinForms host): concentric radii collapsed/expanded; expand over 392 ms syncError 0.000890 leftHeld/bottomHeld true; collapse over 495 ms syncError 0.000955 leftHeld/bottomHeld/nativeHeld true; Settings labelled at `[475,12,32,32]` before power and click opens Settings on Appearance; no bar keyboard control; six themes, language, show reset, focus/blur, caret toggle, drag/collapse pass; appdata restored SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`. Pixel capture (41 collapsed/24 expanded frames) showed transparent outer corners, mid-edge `rgb(255,248,240)`, 4px inset, no outside halo/shadow; one transient collapse-boundary frame (`frame 58`, 1992 ms) showed old bottom-corner antialias `[180,175,169]` only for that frame.
- **Remaining gaps:** CSS 460 ms shared-timeline animation (reduced-motion disables transitions); native window resizes at animation start/end only (one transient collapse-boundary frame possible); live sync measured via DOM progress samples plus screen-frame pixel capture not continuous video; rounded backdrop is 22px concentric with 18px card at 4px inset; bar keyboard button intentionally removed (main toolbar/tray entry remains); transient state resets on show; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 99 (2027-01-01, Floating bar left/bottom anchored with shadowless native window and synchronized border - Partial):**
- **Closed/advanced:** Anchored floating-bar expansion rightward/upward and collapse leftward/downward from a fixed left/bottom corner: `bar_target_rect` keeps `x = old_x` and `y = old_y + old_h - height` (work-area/DPI/inset clamped); `desktop_start_drag` calls `resize_bar_window(&window, true)` before `start_dragging`; `.bar-backdrop` uses `left:0; bottom:0` and `.editor-card` uses `left:4px; bottom:4px`, removing `left:50%; transform:translateX(-50%)`; `.bar-collapsed` width 190px and `.bar-actions` width 550px/height 32px are start-aligned. Fixed the remaining visible border lag by adding `.shadow(false)` to the frameless `.decorations(false).transparent(true)` bar window: the Windows DWM border/shadow around the native outer rect (216x49/576x65) had stayed expanded through the CSS collapse and snapped at native collapse, trailing the painted backdrop/card; the shadowless window has outer == client bounds (200x40/560x56 at 100% DPI), so backdrop, card gradient/border and toolbar opacity share the 460 ms CSS timeline with no OS border/shadow behind them. Static tests assert left-anchored CSS, no `translateX(-50%)`, start-aligned label/toolbar and `.decorations(false) .shadow(false) .transparent(true)`. README/architecture/status/checklist/plan updated.
- **Evidence:** Desktop Rust **301 passed / 5 ignored**; web build + **166 tests** (updated static left-anchor/shadow assertions); contrast **246/0/12** PASS; core **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (serial p50 0.1433 / p95 0.1756 / mean 0.1248 ms); bench **10+1** + `--check` PASS (serial 175 samples p50 0.002 / p95 0.004 / p99 0.009 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; Android core sync/privacy PASS + JVM 33/0 + assembleDebug PASS (APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`). Live clean exe **30,534,144 bytes** at 2027-01-01 23:18:06, no seam, **22/22 checks PASS** (real Win32 hover/click/drag + CDP + WinForms host): collapsed rect=client 200x40, transparent html/body, backdrop 200x40 `rgb(255,248,240)`, card 192x32 inset 4px; expand intermediates `249..549` over 400 ms, syncError **0.000911**, leftHeld true; collapse intermediates `495..195` over 491 ms, syncError **0.000955**, leftHeld/nativeHeld true; outer rect equals client (200x40 collapsed, 560x56 expanded); six themes, language label, show reset, focus/blur, caret pressed state/focus preserved, drag/collapse pass; appdata restored SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`. 110-frame real screen pixel capture: backdrop left/bottom fixed and width/height animated 200x40<->560x56; card inset 4px on every size-changing frame; exact `--bar-line` border pixel count constant 328 collapsed / 1056 expanded (no border-color lag); DWM shadow/border outside painted bbox gone.
- **Remaining gaps:** CSS 460 ms shared-timeline animation (reduced-motion disables transitions); native window resizes at animation start/end only (one capture frame at the native collapse snap can show the window clipped to the new bounds for ~31 ms before repaint); live sync measured via DOM progress samples plus screen-frame pixel capture not continuous video; rectangular backdrop intentionally retained; transient state resets on show; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 98 (2027-01-01, Floating bar rectangular backdrop synchronized with front card - Partial):**
- **Closed/advanced:** Retained the rectangular theme background per user request but detached it from the native window: bar-mode `<html>` is now transparent (`html:has(body[data-window="bar"])`), and a dedicated `.bar-backdrop` fixed bottom-center layer paints `var(--bg)` at 200x40 collapsed -> 560x56 expanded with the same `--bar-anim-duration: 460ms` / `--bar-anim-ease` timeline as rounded `.editor-card` (192x32 -> 552x48, 4px inset, z-index1 behind backdrop z-index0) and toolbar/label opacity. Backdrop included in `bar-resetting`, reduced-motion rules and static/live sync checks; native window held until both finish then shrinks invisibly. README/architecture/status/checklist/plan updated.
- **Evidence:** Desktop Rust **301 passed / 5 ignored**; web build + **166 tests** (updated static backdrop/root transparency/timeline assertions); contrast **246/0/12** PASS; core **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final serial p50 0.1436 / p95 0.2033 / mean 0.1282 ms); bench **10+1** + `--check` PASS (final serial 175 samples p50 0.002 / p95 0.004 / p99 0.008 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; Android core sync/privacy PASS + JVM 33/0 + assembleDebug PASS (APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`). Live clean exe **30,534,144 bytes** at 2027-01-01 21:49:07, no seam, **22/22 checks PASS** (real Win32 hover/click/drag + CDP + WinForms host): collapsed html/body transparent, backdrop 200x40 `rgb(255,248,240)`, card 192x32 inset 4px; expand intermediates over 467 ms, syncError including backdrop **0.0000396**, final backdrop 560x56/card 552x48; collapse over 718 ms, syncError **0.0000331**, nativeHeld true then 200x40; controls/drag/caret/theme/language/show reset/focus pass; appdata restored SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`.
- **Remaining gaps:** CSS 460 ms shared-timeline animation (reduced-motion disables transitions); native window resizes at animation start/end only; live sync measured via DOM progress samples not video frames; rectangular backdrop intentionally retained; transient state resets on show; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 97 (2027-01-01, Floating bar collapse/expand front/background synchronization - Partial):**
- **Closed/advanced:** Synchronized collapse/expand layers to one shared CSS timeline `--bar-anim-duration: 460ms` / `--bar-anim-ease: cubic-bezier(0.22, 1, 0.36, 1)` used by card width/height and both `.bar-actions` and `.bar-collapsed` opacity/visibility; removed the shorter 120/160/240 ms content fades/delays so front content and gradient background finish together. Replaced outer clipped box-shadow with inset highlight/border; native window collapse is now triggered by card `transitionend` (`width`) through `finishNativeCollapse` (480 ms fallback, reduced-motion 0 ms) only after card is fully collapsed, while native window remains expanded during animation; `bar-resetting` disables transitions for instant show reset. Outward animation/zoom now finishes with no early front disappearance or late background snap. README/architecture/status/checklist/plan updated.
- **Evidence:** Desktop Rust **301 passed / 5 ignored**; web build + **166 tests** (static sync/timeline assertions updated); contrast **246/0/12** PASS; core **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final serial p50 0.1477 / p95 0.1975 / mean 0.1296 ms); bench **10+1** + `--check` PASS (final serial 175 samples p50 0.002 / p95 0.004 / p99 0.009 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; Android core sync/privacy PASS + JVM 33/0 + assembleDebug PASS (APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`). Live clean exe **30,534,144 bytes** at 2027-01-01 21:27:11, no seam, **22/22 checks PASS** with real Win32 hover/click/drag + CDP + WinForms host: expand card intermediates `301,387,448,488,502,522,535,542,547` over 476 ms, syncError **0.00003**; collapse intermediates `495,397,324,274,256,231,209,202,197` over 705 ms, syncError **0.000035**, native window held 560x56 until card finished then shrank to 200x40; controls/drag/caret/theme/language/show reset/focus checks pass; appdata restored SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`.
- **Remaining gaps:** CSS 460 ms shared-timeline animation (reduced-motion disables transitions); native window resizes at animation start/end only; live sync measured via DOM progress samples not video frames; transient state resets on show; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 96 (2027-01-01, Floating bar slow smooth animation and left-side drag grip - Partial):**
- **Closed/advanced:** Replaced per-frame native window tweening with CSS-first slow animation to eliminate expansion vibration: `.editor-card` fixed bottom center 192x32 collapsed -> 552x48 expanded with 420 ms cubic-bezier width/height transitions and opacity crossfades; `.bar-actions` fixed 550 px centered strip prevents toolbar flex reflow/jitter; transparent native `lekhok-bar` window 200x40 client (216x49 outer) grows immediately to 560x56 client (576x65 outer) on hover and shrinks 450 ms after collapse starts once the card finishes shrinking; `bar.ts` tracks `barNativeExpanded`/`nativeCollapseTimer`, re-arms hover via `pointermove` after hidden/show stale pointer state, and retains userInteracted/focus/Escape guards. Added left-side `barDragHandle` grip button (`Drag floating bar`, six-dot icon, cursor grab/grabbing) before mic; `wireDragHandles` allows pointerdown on the drag button or empty toolbar/context to call `desktop_start_drag`, stops bubbling and keeps the expanded state during drag. Removed native tween functions/constants; updated README/architecture/status/checklist/gaps/plan.
- **Evidence:** Desktop Rust **301 passed / 5 ignored** (geometry expectations updated for 560 expanded client width; native tween test removed); web build + **166 tests** (+1 static slow animation/left drag test; theme gradient/layout test updated); contrast **246/0/12** PASS; core **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final serial p50 0.1419 / p95 0.1776 / mean 0.1227 ms); bench **10+1** + `--check` PASS (final serial 175 samples p50 0.002 / p95 0.004 / p99 0.008 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; Android core sync/privacy PASS + JVM 33/0 + assembleDebug PASS (APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`). Live clean exe **30,534,144 bytes** at 2027-01-01 21:11:58, no seam, **22/22 checks PASS** with real Win32 mouse hover/click/drag + CDP + WinForms host: hover expanded through card widths `311,401,461,482,512,530,540,546,549` over 441 ms to final 552x48 card/560x56 viewport/576x65 outer; all controls incl. left drag grip visible/no clipping/target foreground preserved; pointer leave collapsed through card intermediates over 720 ms to 192x32/200x40; six distinct gradients; language label sync/restore; tray->full reset collapsed; focus/blur expand/collapse; real caret button toggle preserved focus/text; left grip cursor grab; real mouse drag moved expanded window `[395,623,576,65]` -> `[525,553,576,65]` while expanded/foreground preserved; appdata restored SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`.
- **Remaining gaps:** animation is CSS width/height/fade (420 ms, reduced-motion disables transitions) with native window resizes at start/end only; live timing measured via DOM card widths/timestamps not video frames; collapsed/expanded state transient and resets on show; 150% DPI drag and live voice audio not re-measured; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 95 (2027-01-01, Floating bar gradient collapse-on-show and hover-expand toolbar with caret panel toggle - Partial):**
- **Closed/advanced:** Redesigned the separate always-on-top transparent `lekhok-bar` window so each show starts collapsed at 200x40 logical client (216x49 outer at 100% DPI) showing only the current layout name pill (`barLayoutName` from Auto/English/বাংলা picker). Six themes define `--bar-grad-1..3` gradient stops; collapsed pill and expanded toolbar render a 135-degree colorful linear gradient with theme-token controls and extended contrast pairs (bar text/focus/status dots against every gradient stop). `bar.ts` expands on pointer hover/focus after 100 ms and collapses 220 ms after leave with drag/select/userInteracted/Escape guards; `lekhok-bar-shown` resets to collapsed and clears interaction so browser auto-focus cannot expand on show. New async Tauri command `desktop_set_bar_expanded` uses pure unit-tested `bar_target_rect` geometry (DPI, native frame insets, bottom-center anchor, work-area clamp) and Win32 `SetWindowPos` (no main-thread deadlock/focus activation); expanded client is 512x56 (528x65 outer) with mic/voice status, language select, keyboard, caret panel toggle, inline context and power controls. Expanded toolbar adds `barCaretMenu` toggle invoking async `desktop_toggle_caret_menu` -> `assist::toggle_caret_menu` (same eligibility/privacy/sensitive-field/read-only gates as Ctrl+Shift+Space/caret icon) with pressed state/tooltip synced via `assist::caret_menu_visible`, `desktop_caret_menu_visible`, and `lekhok-caret-menu-visibility` events. README/architecture/status/checklist/plan updated.
- **Evidence:** Desktop Rust **301 passed / 5 ignored** (+1 `bar_target_rect` geometry/DPI/frame-inset/clamp test); web build + **165 tests** (+3 floating-bar hover/caret toggle and theme gradient tests); core **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final serial p50 0.1411 / p95 0.1762 / mean 0.1221 ms); bench **10+1** + `--check` PASS (final serial 175 samples p50 0.002 / p95 0.004 / p99 0.009 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast **246/0/12** PASS; Android core sync/privacy PASS + JVM 33/0 + assembleDebug PASS (APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`). Live on clean debug exe **30,534,144 bytes** at 2027-01-01 20:49:40 (no source seam) **18/18 checks PASS** with real Win32 mouse hover/click + CDP + WinForms host: initial collapsed size/label/gradient; hover expand 528x65 outer/512x56 viewport with all controls/no clipping and target foreground preserved; leave collapse; distinct six theme gradients; language label sync/restore; tray/full show resets collapsed; focus/blur expand/collapse; real caret button click opens/closes `Lekhok actions` with pressed state, target focus preserved and host text unchanged; final clean exe/source no seam markers; appdata restored SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`.
- **Remaining gaps:** collapsed/expanded state is transient memory-only and resets on show; OS drag-while-expanded and live voice audio not exercised in this live run (existing paths preserved, static/unit covered); hover requires pointer (focus expansion works when bar receives focus); AI remote not relevant; B.2/B.3 expiry 2027-06-30; Android no floating bar/compose overlay; clean-profile installer/host matrix/legacy cleanup/all-six-theme full app matrix open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 94 (2027-01-01, Numbered compose chips accept by pressing 1-4 - Partial):**
- **Closed/advanced:** `compose_overlay.rs` emits a 1-based `number` per chip (max 4) and includes the 2-char number prefix in the conservative chip-height wrap estimate. `compose.ts`/`compose.html` render `.compose-chip-number` before source/text using theme tokens (`tabular-nums`, accent color) via `textContent`, with index fallback and unchanged click-through/no-focusable/no-storage/no-network visuals. `compose_suggest.rs` adds selection-independent `numbered_text_for(preview, number)` sharing the stale-preview/exact-text helper with `selected_text_for`. `keyboard_input.rs` matches plain unmodified `ComposeKey::Char('1'..='4')` after configured accept chord/modifier shortcut handling, requires non-empty word and no AltGr/altgr latch, and when the exact-preview chip exists commits that chip's exact text + trailing space via the existing clear/SendText path regardless of current highlight; out-of-range, stale, empty-word, Shift/Ctrl/Alt/AltGr digits keep normal typing/passthrough. Plain Space raw preview and editable selected-chip shortcut unchanged; `compose.accept_chip` description notes number keys. Policy §2/§3.5/§6/B.2/B.3, README/architecture/status/checklist/plan updated.
- **Evidence:** Desktop Rust **300 passed / 5 ignored** (+2 tests: numbered lookup selection/stale/out-of-range; number-key acceptance independent of selection with fallback/modifier/AltGr/empty-word cases); web build + **162 tests** (updated compose-overlay static assertions); core **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final serial p50 0.1470 / p95 0.2282 / mean 0.1478 ms; parallel-load p50 0.2103 / p95 0.6287 / mean 0.2760 ms); bench **10+1** + `--check` PASS (final serial 175 samples p50 0.002 / p95 0.004 / p99 0.009 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast 174/0/12 PASS; Android core sync/privacy PASS + JVM 33/0 + assembleDebug PASS (APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`). Live development seam (non-committed injected-key acceptance) **47/47 checks PASS** on two WinForms hosts: prior continuation/completion/arrows/plain-Space/Shift+Space/Backspace/Escape/Avro/target-switch/editable-shortcut checks; payload/DOM `number` 1..N and `.compose-chip-number` first; physical `2` accepted chip 2 (`computers `) while chip 1 selected; after ArrowRight physical `1` accepted chip 1 (`computer `) while chip 2 selected; physical `5` with two chips stayed in preview `comput5` and host unchanged, Escape cancelled; after Settings UI rebind to Ctrl+Alt+Y numbered chips kept numbers and physical `2` still accepted chip 2; explicit Bengali chips numbered; final clean debug exe **30,508,032 bytes** at 2027-01-01 19:30:48, no seam markers; appdata restored SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`.
- **Remaining gaps:** numbers 1-4 are fixed built-in keys (not rebindable); plain 1-4 are consumed for matching chips while visible (digits beyond visible count/modified/AltGr/stale/empty-word keep normal behavior); AI remote completion not live-asserted in this run (endpoint absent; gating/stale/cancel/ordering unit/static covered); overlay visual/click-through with no focusable screen-reader controls; real physical hardware key check manual (`LLKHF_INJECTED` ignored); B.2/B.3 expiry 2027-06-30; Android has no compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 93 (2027-01-01, Compose-accept shortcut editable in Keyboard shortcuts - Partial):**
- **Closed/advanced:** Made `compose.accept_chip` editable (`editable: true`) under **Compose overlay** with default `shift+space` and enabled Edit button in Settings → Keyboard shortcuts; frontend/backend validation rejects plain Space (reserved raw preview) and none, accepts custom chords and applies normal conflict checks. `keyboard_input.rs` parses canonical chords (modifiers/letters/digits/punctuation/arrows/Home/End/PageUp/PageDown/Insert/Delete/F1-F12), stores memory-only `COMPOSE_ACCEPT`, matches configured chord before shortcut pass-through, and `shortcuts::apply_shortcuts` calls `bind_compose_accept` after normalize/save so the hook follows saved settings; invalid stored values fail closed to Shift+Space. Plain Space keeps raw-preview commit; configured chord accepts selected chip exact text + trailing space or raw fallback; old chord stops accepting after rebind. Policy B.2/B.3/§2/§3.5/§6, README/architecture/status/checklist/plan updated.
- **Evidence:** Desktop Rust **298 passed / 5 ignored** (+3 shortcut/rebind tests); web build + **162 tests** (updated catalog/compose static checks); core **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (final serial p50 0.1474 / p95 0.2777 / mean 0.1399 ms; parallel-load p50 0.2253 / p95 0.4373 / mean 0.2398 ms); bench **10+1** + `--check` PASS (final serial 175 samples p50 0.002 / p95 0.004 / p99 0.009 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast 174/0/12 PASS; Android core sync/privacy PASS + JVM 33/0 + assembleDebug PASS (APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`). Live development seam (non-committed injected-key acceptance) **38/38 checks PASS** on two WinForms hosts: prior continuation/completion/arrows/plain-Space/Shift+Space/Backspace/Escape/Avro/target-switch checks; catalog editable true default Shift+Space/active/Compose overlay count 1; Settings enabled Edit button; editor blocks plain Space save disabled; recorder captures Ctrl+Alt+Y and Save persists `Ctrl+Alt+Y` with Shift+Space default; Settings row updates with Edit still enabled; physical old Shift+Space commits raw preview; physical Ctrl+Alt+Y accepts selected chip exact + trailing space. Final clean debug exe **30,505,472 bytes** at 2027-01-01 18:08:24, no seam markers; appdata restored SHA-256 `74D780A8BDC3051B09630CAC04F35C3A0CFFADC4B3554CC52435403063E2623B`.
- **Remaining gaps:** plain Space and none cannot be assigned; single chord only (no multi-key sequences); AI remote completion not live-asserted in this run (endpoint absent; gating/stale/cancel/ordering unit/static covered); overlay visual/click-through with no focusable screen-reader controls; real physical hardware key check manual (`LLKHF_INJECTED` ignored); B.2/B.3 expiry 2027-06-30; Android has no compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 92 (2027-01-01, Compose chip acceptance is Shift+Space with fixed shortcut-list entry - Partial):**
- **Closed/advanced:** `keyboard_input.rs` keeps plain Space on the existing raw-preview commit path even while chips are visible; Shift+Space accepts the visibly selected chip exact full text plus trailing space or falls back to the raw preview when no chip is current; empty-word pass-through, arrows cycling, Enter/Tab raw preview, Backspace/Escape/target/gate/layout/hide/cap clear remain unchanged. Added fixed non-editable `compose.accept_chip` shortcut catalog entry under new **Compose overlay** category (`Accept selected compose chip`, `shift+space`, description notes plain Space raw commit); backend pins fixed rows/defaults, prioritizes fixed rows, disables conflicting editable actions with warning and removes tampered fixed forced data; frontend renders disabled **Fixed** button, blocks assigning the fixed chord from another action (no Force override), and treats `compose` scope as conflict-overlapping; Settings → Keyboard shortcuts row is searchable/filterable and shows binding/default `Shift+Space`. Policy B.2/B.3/§2/§3.5/§6, README/architecture/status/checklist/plan updated.
- **Evidence:** Desktop Rust **297 passed / 5 ignored** (+2: fixed shortcut listed/non-overridable/tamper-clamped and Shift+Space no-chip/stale fallback); web build + **162 tests** (updated shortcut-catalog and compose-overlay static assertions); core **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (serial p50 0.1668 / p95 0.4013 / mean 0.1957 ms; parallel-load run p50 0.3131 / p95 0.9459 / mean 0.4213 ms); bench **10+1** + `--check` PASS (175 samples p50 0.004 / p95 0.008 / p99 0.022 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast 174/0/12 PASS; Android core sync/privacy PASS + JVM 33/0 + assembleDebug PASS (APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`). Live development seam (non-committed injected-key acceptance) **32/32 checks PASS** on two WinForms hosts: local continuation `with local` + plain Space commits raw `both with ` not chip; completion `computer`/`computers` for `comput` arrows cycle and physical Shift+Space commits cycled `computers ` not raw preview; `progr` Backspace `prog` recompute; Escape cancel; explicit Avro `বাংল` completions `বাংলাদেশ`/`বাংলাদেশের` + Shift+Space exact `বাংলাদেশ `; target switch clears overlay/chips with no stale commit and host B untouched; shortcut catalog fixed row (`Shift+Space`, editable false, active, Compose overlay count 1) and Settings shortcut table disabled **Fixed** row with exact label/description/scope/binding. Final clean debug exe **30,496,256 bytes** at 2027-01-01 18:34:19, no seam markers; appdata restored SHA-256 `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`.
- **Remaining gaps:** Shift+Space is fixed/read-only and not rebindable; AI remote completion not live-asserted in this run (endpoint absent; gating/stale/cancel/ordering unit/static covered); overlay visual/click-through with no focusable screen-reader controls; real physical hardware key check manual (`LLKHF_INJECTED` ignored); B.2/B.3 expiry 2027-06-30; Android has no compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 91 (2027-01-01, Compose overlay local-first suggestion chips with Space acceptance - Partial):**
- **Closed/advanced:** Added `desktop/src-tauri/src/compose_suggest.rs` off-hook latest-wins local/AI workers for the external `lekhok-compose` overlay. Local Tier 0 chips use shared `Engine::predict` word completion plus local/shared dictionary prefix completion and next-word/continuation passes, reusing `assist::compose_field_context` from the existing bounded privacy-gated `read_focused_field` reader where available (cached per word; preview-only fallback, no extra field read) with fixed bounds (max 3 local/4 total, 64 chars/5 words) and mid-word suffix suppression. Optional AI continuation (`compose_ai_enabled`, quiet pause `compose_ai_delay`, `compose_ai_min_interval`, target/privacy/secret checks, cancellation/revision guards, pure-continuation validation rejecting corrections/rewrites) appends only after local primary and never runs on the hook thread. `keyboard_input.rs` adds ArrowLeft/Right chip cycling, Space accepting the visibly selected chip's exact full text plus trailing space (otherwise raw preview), keeps Enter/Tab raw preview, and clears/recomputes chips on Backspace/Escape/target/gate/layout/hide/cap. `compose_overlay.rs`/`compose.html`/`compose.ts` render exact chip payload text/source/selected with dynamic height/clamping, visual click-through DOM (`textContent`), no focusable controls/storage/network/logging; editor/on-screen previews unchanged. Policy B.2/B.3/§2/§3.5/§3.9/§6 and docs updated.
- **Evidence:** Desktop Rust **295 passed / 5 ignored** (+10 compose overlay/suggest/assist/keyboard tests); web build + **162 tests** (+2 compose-overlay static chip/AI/policy checks); core **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (p50 0.1541 / p95 0.3285 / mean 0.1620 ms); bench **10+1** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.009 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast 174/0/12 PASS; Android core sync/privacy PASS + JVM 33/0 + assembleDebug PASS (APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`). Live development seam (non-committed injected-key acceptance) **29/29 checks PASS** on two WinForms hosts: hidden-local continuation `with local` from context `both ` (local selected, DOM exact, card 64px, foreground held, Space commits exact `both with local `, payload clears); completion chips `computer`/`computers` for `comput` with ArrowRight/Left cycle and Space committing cycled `computers `; `progr` Backspace recompute `prog`; Escape cancel no commit; explicit Avro `বাংল` completions `বাংলাদেশ`/`বাংলাদেশের` and Space commit `বাংলাদেশ `; target switch clears overlay/chips with no stale commit and host B untouched; no focusable controls. Final clean debug exe **30,493,184 bytes** at 2027-01-01 17:59:31, no seam markers; appdata restored hash `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`.
- **Remaining gaps:** AI remote completion not live-asserted in this run (endpoint absent; gating/stale/cancel/ordering unit/static covered); chip text bounded 64 chars/5 words; overlay visual/click-through with no focusable screen-reader controls; an AI-only chip can become selected after pause; real physical hardware key check manual (`LLKHF_INJECTED` ignored); B.2/B.3 expiry 2027-06-30; Android has no compose overlay; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 90 (2027-01-01, Merge automatic layout detection into Auto - Partial):**
- **Closed/advanced:** Removed the separate `autoLayout` settings field/toggle/backup snapshot/merge, `apply_auto_layout` and `lekhok-auto-layout` event path, floating-bar `Auto layout` option, on-screen `Auto layout` label and Settings checkbox. `Auto` (`suggestionLanguage: "auto"`) is now the single automatic mode: `KeyboardLayout::from_settings` maps it to `Auto`, sync/settings/bar/keyboard/editor detect and preview with the shared core, and the temporary hook runs only while Auto is selected and a Lekhok surface is visible. Default stays English (Auto explicit); English/বাংলা override and release Auto; legacy `autoLayout` keys are ignored/stripped on save, existing saved Auto profiles use Auto; phonetic fix chip remains off for Auto. Badges use `Auto`/`Auto · Board`/`Auto? Board`; README/architecture/policy/status/checklist/plan updated, B.3 renamed **Temporary Auto-mode hook and visible layout detection** with owner approval for the merge.
- **Evidence:** Desktop Rust **285 passed / 5 ignored**; web build + **160 tests**; core `--all-targets` **241 passed / 2 ignored**; mobile **184**; predict_bench **640/210/0** (p50 0.1823 / p95 0.3731 / mean 0.2036 ms); bench **10+1** + `--check` PASS (175 samples p50 0.004 / p95 0.011 / p99 0.106 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast 174/0/12 PASS; Android core sync/privacy PASS + assembleDebug PASS (unchanged core/artifacts; APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`). Live dev seam **70/70 checks PASS** merged Auto: bar Auto/hook active/settings auto with no autoLayout field; hook four boards/AltGr/punctuation/Backspace/Escape/override; on-screen Auto badge/preview/commit/buttons; Settings Auto radio with no old toggle; editor pending flush/Avro/UniBijoy/Old badges/cancel. Final clean debug exe 30,392,832 bytes at 2027-01-01 16:54:45, no seam markers, final app PID 20632 with Auto selected/hook active and settings restored `A87D1C9FAD5DE34F39FE33965ABEA33649C2169691AC4FF27EA2707524F01CFA` (original backup unchanged `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`).
- **Remaining gaps:** compact local word evidence can leave unknown single words visibly `Auto?` or fail closed to English; 256-stroke cap auto-commits a segment; real hardware manual check (`LLKHF_INJECTED` ignored); Android has no Auto layout UI/IME mode (shared core only); B.3 expires 2027-06-30; Android device instrumented test not run; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 89 (2027-01-01, Auto layout detection across English/Avro/UniBijoy/UniBijoy Old - Partial):**
- **Closed/advanced:** Added shared pure `core/src/auto_layout.rs` (`AutoLayoutState`, `AutoSnapshot`, `Board`, `Confidence`, `MAX_AUTO_STROKES = 256`) that replays physical `(base, shift, altgr)` strokes through English, Avro, UniBijoy and UniBijoy Old and scores built-in local EN/BN word evidence, script/marker evidence, AltGr/Old marker, ambiguity and in-memory board memory; no network, model, logging, learning or persistence. Added explicit opt-in `autoLayout` setting (default false, backup/restore, schema 4 unchanged), Settings checkbox, floating-bar `Auto layout` option, on-screen keyboard `Auto layout` button/board badge, `desktop_auto_layout` stateless evaluator, persistent editor badge, bar/overlay board badge (`Auto · Board`/`Auto? Board`), and hook Auto layout under owner-approved time-bound policy B.3 (plus §2/§3.9/§6/Appendix A updates). Space/Enter/Tab commit the exact visible preview; Backspace edits; Escape/navigation cancels; punctuation stays literal; 256-stroke cap commits the preview verbatim before restarting; editor flushes pending previews before delimiter and supports right-Alt tap/hold AltGr; on-screen keyboard ignores the empty physical-reset preview echo while local composition is active. Existing explicit boards, plain Auto, English input and manual overrides stay unchanged; phonetic fix chip disabled in Auto layout.
- **Evidence:** Core **241 passed / 2 ignored** (+10 auto-layout tests); mobile **184**; desktop Rust **285 passed / 5 ignored** (+4); web build + **160 tests** (+5 `auto-layout.test.mjs`); predict_bench **640/210/0** (serial p50 0.1490 / p95 0.3562 / mean 0.1514 ms); bench **10+1** + `--check` PASS (175 samples p50 0.004 / p95 0.009 / p99 0.027 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1 ignored + 2 conformance; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast 174/0/12 PASS; Android core rebuild + sync/privacy PASS; Gradle `:app:testDebugUnitTest` 33/0 + `:app:assembleDebug` + `:app:assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21; APK 20,009,511 bytes SHA-256 `2CE8D4E82066D448EC131EDEA754A44E041C2F716B40EC52819B71647F547C93`). Live dev seam (non-committed injected-key acceptance) **70/70 checks PASS**: hook Auto English/Avro/UniBijoy/Old/AltGr/punctuation previews and commits exact with host untouched until commit and foreground preserved; manual override/Hook release; on-screen Auto keyboard preview/commit; editor rapid pending-Space flush, Avro real-Space commit, UniBijoy/Old preview/cancel and badges. Final clean debug exe 30,397,440 bytes at 2027-01-01 16:29:12, no seam markers, app PID 1548, settings restored SHA-256 `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`.
- **Remaining gaps:** deterministic local scorer uses compact built-in word lists plus session/preferred board memory, so unknown single words can remain visibly ambiguous (`Auto?`) or fail closed to English; at 256 strokes a segment auto-commits; real physical-hardware key check manual (`LLKHF_INJECTED` ignored); Android has no Auto layout UI/IME mode (shared core only); B.3 expires 2027-06-30; Android device instrumented test not run; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 88 (2027-01-01, UniBijoy Old sign-first pre-base composition + original chart fix - Partial):**
- **Closed/advanced:** User reported UniBijoy Old typed `খুজছিলাম` as `খুজিছলাম` in both external hook and editor. Root cause was `layout::old::render_keystrokes`/`convert` concatenating mapped text with tail repairs only, leaving a sign-first pre-base sign attached to the previous consonant. Old now replays through the shared sign-first `Composer` with old `ো`/`ৌ` (`x`/`X`) treated as pre-base signs and `্ো`/`্ৌ` hasant conversion; trailing signs still attach to the open cluster. Corrected old chart rows to the original UniBijoy table: `q` = `ং`/`ঙ` and `\` = `ৱ`/`ৰ` (previous old rows were mixed with classic `ঙ/ং` and `ৎ/ঃ`). Added core/desktop regression tests (`JsudYVfm` / raw keys → খুজছিলাম, sign-first phrase, chart rows); rebuilt Android native core for 3 ABIs and re-recorded `android/core-artifacts.json`; README/architecture/plan/checklist/status updated.
- **Evidence:** Core **231 passed / 2 ignored**; mobile **174**; desktop Rust **281 passed / 5 ignored**; web **155**; predict_bench **640/210/0** (serial p50 0.1473 / p95 0.2567 / mean 0.1631 ms); bench **10+1** + `--check` PASS (175 samples p50 0.003 / p95 0.006 / p99 0.035 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast 174/0/12 PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21). Live dev seam **12/12 checks PASS**: hook preview/commit exact `খুজছিলাম`, chart rows `ংঙ`, `ৱৰ`, `কো`, AltGr `উ`; editor renders exact `খুজছিলাম`. Final clean debug exe 30,324,736 bytes at 2027-01-01 15:18:50; settings restored hash `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`.
- **Remaining gaps:** real hardware physical check manual (`LLKHF_INJECTED` ignored); old uses sign-first mid-word pre-base binding (trailing sign still attaches to open consonant); Android instrumented device test not run (no device); B.2 expires 2027-06-30; clean-profile installer proof, host matrix, legacy HKLM cleanup, all-six-theme switching remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 87 (2027-01-01, Physical Bengali keystroke/composition precision audit - Partial):**
- **Closed/advanced:** `keyboard_input.rs` maps printable keys from US Set-1 scan codes (all 47 keys; scan/extended key ids; VK fallback only when scan 0) instead of layout-dependent virtual keys, ignores CapsLock, and uses one renderer for preview and commit. Avro word grammar now matches shared `translit.rs` controls (`:`, `^`, `$`, backtick, `+`, apostrophe, digits) while ordinary punctuation still commits word + literal delimiter. On-screen/editor Avro grammar and live conversion updated; `tryUnibijoyKey` allows key repeat and tracks right Alt separately from Ctrl+Alt shortcuts. UniBijoy Old right Alt is AltGr with tap-toggle on release, hold-without-latching, repeat ignored, and selected-layer validation (`AltGr+Shift` on `a` reports an error and keeps a tapped latch; on-screen label `—`). Shift+Tab/navigation/function keys drop the pending word without committing; Enter/Tab (unshifted) commit then send. README/architecture/policy/plan/checklist/status updated.
- **Evidence:** Live Windows 11 x64 development seam (temporary injected-key acceptance, not committed; final source/exe clean) **84/84 checks PASS** across Avro, UniBijoy and UniBijoy Old with exact cumulative host read-back, scan-code mismatch (`Q` VK + `S` scan → `স`), AltGr tap/hold/shift/undefined/unsupported cases, Tab commit/send, Escape/Backspace, foreground preserved; on-screen Old AltGr+Shift `a` showed `—`, enriched error, retained AltGr. Final debug exe 30,324,736 bytes at 2027-01-01 14:12:46; user settings restored hash `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`. Gate: desktop Rust **281 passed / 5 ignored**; web build + **155 tests**; core **230 passed / 2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 0.1474 / p95 0.2157 / mean 0.1491 ms); bench **10+1** + `--check` PASS (175 samples p50 0.004 / p95 0.008 / p99 0.039 ms; mismatch next 137); langpacks 100.0%/100.0% (60 cases); ablation +0.0 PASS; FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21). Parallel core run's 6 `download::tests` timing failures were unrelated and passed on serial rerun.
- **Remaining gaps:** real hardware key conversion manual (`LLKHF_INJECTED` ignored); Avro `,,` double-comma hasant unavailable in word-commit mode (use `+`), period delimiter literal; Old AltGr+Shift on `a` undefined (reports error); overlay visual until commit; B.2 expires 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme overlay/keyboard switching remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 86 (2027-01-01, Compose overlay anchors below caret to avoid AI icon overlap - Partial):**
- **Closed/advanced:** `compose_overlay.rs::compute_placement` now anchors `lekhok-compose` below the caret (`y = caret.bottom + 4 * scale` logical gap) instead of centering over the caret line, preventing overlap with the caret and AI icon above the focus point. Right-edge horizontal shift/alignment and monitor work-area clamping retained; bottom-edge fallback above caret. Placement/DPI unit tests updated (normal below-caret, right-edge, bottom-edge fallback, negative secondary monitor, 150% scaling); README/architecture/policy/plan/checklist updated.
- **Evidence:** Live Windows 11 seam check (temporary local injected-key acceptance, not committed) measured target caret screen bottom `320`, overlay top `324` (4 px below caret), composition visible with foreground target. Final debug exe 30,320,640 bytes at 2027-01-01 13:04:38 compiled clean, no seam/debug strings; user settings restored SHA-256 `97D1362067C5329B6097066CEEFBB34196CF599AEDBA1D8DB016F5441F09B61C`. Gate: desktop Rust **271 passed / 5 ignored**; web build + **155 tests**; core **230/2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.1486** / p95 **0.2152** / mean **0.1370 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.004** / p95 **0.008** / p99 **0.020 ms**; mismatch next 137); FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21).
- **Remaining gaps:** bottom-edge fallback above caret may be near AI icon; overlay remains visual composition only until commit; click/arrow/caret move cancels; no caret geometry falls back to bar/keyboard; real physical hardware check manual (`LLKHF_INJECTED` ignored); B.2 expiry 2027-06-30; no compatibility row **Verified**; no version bump/tag/release.

**Revision 85 (2027-01-01, Caret-anchored live Bengali composition overlay for physical typing - Partial):**
- **Closed/advanced:** Added `desktop/src-tauri/src/compose_overlay.rs`, `desktop/web/compose.html`, `desktop/src/compose.ts` + generated `compose.js`, capability `lekhok-compose`: non-activating, click-through (`set_ignore_cursor_events`), transparent topmost frameless overlay created hidden at startup; `WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW` asserted before raw `SW_SHOWNOACTIVATE` show, raw `SW_HIDE` hide, 380x44 logical placement clamped/flipped within monitor work area with DPI scale. `keyboard_input.rs` forwards every `HookOutput::Preview` to overlay (per key/Backspace/AltGr), hides on empty preview/commit/stop/cancel/English/tray/quit; `gate_snapshot`/`discard_for_overlay` plus 100 ms watchdog in `compose_overlay.rs` check gate token + caret rect and clear/hide without committing on target/caret/gate/layout/surface changes. `assist.rs` `compose_caret_geometry`/`compose_work_area` read only UIA TextPattern/GetGUIThreadInfo caret geometry and host font metadata (no field text; refuses own process, password/blocked/disabled targets). Overlay page listens `lekhok-compose-update`/`lekhok-compose-hide`/`lekhok-theme`, pulls `compose_overlay_payload`, theme tokens + host font/align, no focusable controls/storage/network/logging. Main creates overlay in setup, registers payload command; policy B.2 A2/rule 9/controls updated. Tests: 2 Rust placement tests, `compose-overlay.test.mjs` static coverage, updated keyboard-window tests.
- **Evidence:** final debug exe 30,320,640 bytes at 2027-01-01 12:51:48 (CDP 9222; user settings restored SHA-256 `97D1362067C5329B6097066CEEFBB34196CF599AEDBA1D8DB016F5441F09B61C`): final smoke 5/5 checks PASS (hook active, payload empty initially, theme init, CDP update renders text/theme/align, hide clears, hidden compose window present). Development live seam (temporary non-committed injected-key acceptance): overlay appears at caret on first visible stroke (`j`→`ক`, `d`→`কি`), placed 380x44 inside target window with exstyle `0x80801B8`, foreground stays target, bar preview mirror, cell untouched before commit, Backspace `কি`→`ক`, retype, Space hide + exact `কি ` commit on settled target, target-switch watchdog hide/clear no stale commit, English hide/stop hook, Bengali re-activate. Gate: desktop Rust **271 passed / 5 ignored**; web build + **155 tests**; core **230/2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.3159** / p95 **0.6047** / mean **0.3409 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.005** / p99 **0.013 ms**; mismatch next 137); FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`).
- **Remaining gaps:** overlay is visual composition only until commit (target field receives Bengali on delimiter); click/arrow/caret move cancels pending word; apps without usable caret geometry fall back to bar/keyboard preview; host font/line alignment approximate; real physical hardware test still manual (`LLKHF_INJECTED` ignored); B.2 expiry 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme overlay/keyboard visual switching remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 84 (2027-01-01, Physical Bengali hook auto-activates from floating bar + bar preview + Avro-only phonetic chip - Partial):**
- **Closed/advanced:** Follow-up to the user's screenshot showing raw Latin `gfmfv cnfb fv` and a `[ cnfb fv → সোশার ] PHONETIC` chip with UniBijoy selected and no keyboard window open. `keyboard_input::sync` now keeps the temporary `WH_KEYBOARD_LL` hook active whenever a Bengali board is the active writing language and any Lekhok surface (floating bar, main editor/Settings, or Lekhok Keyboard) is visible; `sync_keyboard_input_layout` + `window_is_visible` wire startup, show/hide bar, window-mode changes, main close, keyboard open/close; English/Auto, tray hide or quit removes the hook; closing the keyboard leaves it active while the bar remains visible Bengali. `bar.ts` shows `lekhok-keyboard-physical` compose preview in `barContext` and restores the focus context. `assist.rs phonetic_active_settings` now requires `bengali_input == "phonetic"` so positional UniBijoy/UniBijoy Old no longer shows the PHONETIC fix chip. Policy B.2 updated to the visible-Bengali scope.
- **Evidence:** Live on final debug exe 30,251,008 bytes at 2027-01-01 12:09:08 (CDP 9222; user settings restored SHA-256 `4D71BBF957AB57A7C62F2A86D7FCF5603D8341FB9C8D32BF7DF6ACD5F7DBFF8C`): auto-hook **8/8 checks PASS** on user state `bengali/unibijoy`, `phoneticTyping=true`, main hidden, bar visible, no keyboard window open — hook active at startup, UniBijoy `gfmfv`→`আমার`, `cnfb`→`সোন`, bar preview shows `আমার` then restores context, English releases, UniBijoy re-activates, tray releases, full restores; layout/focus **18/18 checks PASS** (bar click keeps host focus, Avro/UniBijoy/Old/English on-screen exact, bar select/keyboard layout sync, focus preserved). Rust unit tests 269 passed/5 ignored (screenshot physical words + phonetic board gating added); web build +154 tests. Full gate: core 230/2 ignored; mobile 173; predict_bench 640/210/0 (p50 0.1686 / p95 0.3502 / mean 0.1936 ms); bench 10+1 + --check PASS (175 samples p50 0.002 / p95 0.004 / p99 0.014 ms; mismatch next 137); FFI 12/1+2; legacy IME 23 + release DLL; caret 25 (+2 ignored); fmt six PASS; verify-version 0.1.39-preview PASS; contrast 174/0/12 PASS; Android sync/privacy PASS + unit/assembleDebug BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`).
- **Remaining gaps:** real physical hardware key conversion still needs a manual keyboard check (automated input is `LLKHF_INJECTED` and intentionally ignored); B.2 expires 2027-06-30; clean-profile installer proof, Word/Gmail/32-bit/elevated/secure-desktop matrix, legacy HKLM cleanup and all-six-theme keyboard/bar visual switching remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 83 (2027-01-01, Bengali layout sync + temporary physical-keyboard hook for external typing - Partial):**
- **Closed/advanced:** Fixed external Bengali typing after user report. (1) `desktop/src/keyboard.ts` now follows the app-wide writing language/Bengali board via `desktop_get_settings` (`layoutFromSettings`) and `lekhok-language`/`lekhok-bengali-layout` events instead of a stale `localStorage` layout; layout clicks persist through `desktop_set_bar_language` so bar/main Settings update live, and on-screen input resets physical composition. (2) `ensure_bar_window` sets `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, so clicking the bar keyboard button/select never steals focus from the external app. (3) Added `desktop/src-tauri/src/keyboard_input.rs` temporary `WH_KEYBOARD_LL` hook (policy exception B.2) active only while `lekhok-keyboard` is visible: converts physical Avro/UniBijoy/UniBijoy Old keys through shared Rust `translit.rs`/`layout.rs`/`layout::old` tables, Right Alt one-shot AltGr, Backspace buffer editing, Space/punctuation/Enter/Tab commit through worker + explicit `SendInput`, injected-event filtering, own-app/shortcut/navigation pass-through, memory-only preview events, foreground/focus gate token + `keyboard_target_allowed` re-check before every send, stopped/cleared on close/hide/quit. Added `keyboard_physical_active`, `keyboard_physical_reset`, `sync_keyboard_input_layout`, 6 Rust unit tests and 1 static web test.
- **Evidence:** Live Windows 11 x64 on final debug exe 30,251,008 bytes at 2027-01-01 11:43:54 (PID 20400, CDP 9222; settings backup SHA-256 `BCAED0281A1E1D313E93FD7384CC2A1CB9EEB711DC526AF38A3FE2BCDF2B90A1`): layout/focus script **18/18 checks PASS** (bar keyboard click keeps host focus; keyboard opens Avro from settings; on-screen Avro `আমি `, UniBijoy `কি `, Old `কি `, English `ab `; bar select live-syncs keyboard layout; keyboard layout button updates backend/bar/main Settings; host focus stays target); hook smoke **9/9 checks PASS** (`keyboard_physical_active` true while visible, keyboard opens Avro from settings, injected test key passes raw and is not hooked, on-screen `আমি ` works with hook active, hook inactive after close, host focus preserved). Gate: desktop Rust **267 passed / 5 ignored** (+6); web build + **154 tests** (+1); core **230/2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.1686** / p95 **0.3502** / mean **0.1936 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.014 ms**; mismatch next 137); FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`).
- **Remaining gaps:** automated inputs are `LLKHF_INJECTED` and intentionally ignored, so real physical-hardware key conversion in external apps remains a manual check (Notepad/Chrome/Notepad++ recommended); B.2 expires 2027-06-30 and requires review before stable; clean-profile admin-free installer proof, Word/Gmail/32-bit/elevated/secure-desktop keyboard matrix, legacy HKLM cleanup and all-six-theme keyboard/bar visual switching remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 82 (2027-01-01, Always-visible separate floating bar beside editor and Settings - Partial):**
- **Closed/advanced:** Replaced the single-window bar mode with a dedicated always-on-top `lekhok-bar` window (`desktop/web/bar.html`, `desktop/src/bar.ts`, generated `bar.js`) at 330x54 logical bottom-center of the primary display. `ensure_bar_window`/`position_bar_window`/`show_bar_window`/`hide_bar_window`/`bar_window_is_visible` in `main.rs` create it once and show with Win32 `SW_SHOWNOACTIVATE` + `SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE|...)` so it stays visible without stealing focus from editor, Settings or target apps. Startup shows the bar even when `startMinimized` hides main; `apply_window_mode("bar")` only shows the bar, `"full"` shows main and ensures bar visible, `"tray"` hides both; main window stays full editor/settings (no resizing/decorations/taskbar mode switching). Closing main hides only main; bar power hides both to tray; Ctrl+Alt+K toggles bar; tray click shows bar if hidden else focuses main; tray menu keeps bar visible when showing settings/details. Bar controls (mic, language/layout, keyboard, power, voice status, drag) sync with main via `desktop_set_bar_language` (shared Rust language/layout helpers), existing commands, and new `lekhok-theme` event; removed duplicate bar markup/handlers from `index.html`/`main.ts`; updated focus restore; added `lekhok-bar` capability, `floating-bar.test.mjs` (+4), Rust source test (+1), updated startup copy (`Start editor hidden`, `Show floating bar` no longer closes Settings).
- **Evidence:** Live Windows 11 x64 on debug exe 30,147,072 bytes at 2027-01-01 11:05:13 (PID 2184/20420, CDP 9222; settings backup SHA-256 `BCAED0281A1E1D313E93FD7384CC2A1CB9EEB711DC526AF38A3FE2BCDF2B90A1`): 14/14 bar-live checks PASS (main 1136x711 + bar 346x63 at 518,634 on primary 1366x720 work area, topmost exstyle `0x40118`; settings open with bar visible and main rect unchanged; bar language `english` syncs main radio+backend then restores `bengali/phonetic`; theme `emerald` syncs bar dataset then restores `sunrise`; bar keyboard opens/closes keyboard; bar power hides both and full restores both); WM_CLOSE main hidden/bar visible PASS; startMinimized=true main hidden/bar visible PASS. Gate: desktop Rust **261 passed / 5 ignored** (+1); npm build + **153 tests** (+4); core **230/2 ignored**; mobile **173**; predict_bench **640/210/0** (p50 **0.2583** / p95 **0.3767** / mean **0.2484 ms**); bench **10+1** + `--check` PASS (175 samples p50 **0.002** / p95 **0.004** / p99 **0.007 ms**; mismatch next 137); FFI **12/1+2**; legacy IME **23** + release DLL; caret **25 (+2 ignored)**; fmt six PASS; verify-version `0.1.39-preview` PASS; contrast **174/0/12** PASS; Android sync/privacy PASS + `:app:assembleDebug` BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`).
- **Remaining gaps:** bar microphone start/stop not live-audio exercised (static/shared voice path only); clean-profile admin-free installer proof, Word/Gmail/32-bit/elevated/secure-desktop keyboard matrix, optional legacy HKLM cleanup and all-six-theme bar visual switching remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 81 (2027-01-01, Lekhok Keyboard live outside Lekhok in real system apps - Partial):**
- **Closed/advanced:** Exercised the app-owned non-activating Lekhok Keyboard with the real debug app (30,112,256 bytes, `main` `0a2d14e`, PID 2288/CDP 9222) in three real external applications outside Lekhok using scratch files/profiles only, preserving existing user tabs/instances and app settings:
  - **Notepad:** all four layouts typed in one session into a scratch tab and saved; exact UTF-8 88-byte body (`hello 123` / `আমি ভালো আছি ` / `কি কো আ ` / `কি ো উ ঋ `); foreground remained Notepad throughout (7 checks PASS); pre-existing `*lekhok-live-test4.txt` tab restored.
  - **Chrome isolated profile:** English/Avro/UniBijoy textareas exact (`hello 123`, `আমি ভালো আছি `, `কি কো `), UniBijoy Old contenteditable exact after NBSP normalization (`কি ো উ `), password input refused with status error and stayed empty, foreground stayed Chrome throughout (16 checks PASS).
  - **Notepad++ 8.6.2 separate `-multiInst -nosession` instance:** all four layouts typed/saved with exact same UTF-8 88-byte body; foreground stayed scratch window (7 checks PASS); pre-existing `*new 7` instance untouched.
  - Cleanup: keyboard hidden, layout restored to `unibijoy_old`, isolated Chrome stopped, scratch Notepad tab/Notepad++ instance closed; no app settings written.
- **Evidence:** live UI checks only (no code/build change); Notepad 7/7 + exact file, Chrome 16/16 + exact fields/password refusal, Notepad++ 7/7 + exact file; exact Unicode bytes verified from saved files.
- **Remaining gaps:** broader Word/Gmail/32-bit/elevated/secure-desktop keyboard matrix, clean-profile admin-free installer proof, keyboard all-six-theme visual switching and optional legacy HKLM cleanup remain open; no compatibility row **Verified**; no version bump/tag/release.

**Revision 80 (2027-01-01, Per-layout Lekhok Keyboard verification + Avro word-buffer fix - Partial):**
- **Closed/advanced:** Tested each layout separately in the live keyboard window with a fresh isolated WinForms host per layout. Found and fixed Avro keyboard buffering to match the editor's shared word grammar `[A-Za-z0-9+']`, so `+` hasant (`k+sh` -> `ক্শ`), `kk` -> `ক্ক`, apostrophe and digits (`2026` -> `২০২৬`) stay in the word and preview/commit through `desktop_transliterate`; other punctuation still commits word + delimiter. Moved one-shot Shift/AltGr reset ahead of async preview/send so a fast following key cannot lose its modifier. Added static Avro buffer regex assertion in `desktop/test/keyboard-window.test.mjs`; regenerated `keyboard.js`; aligned `docs/POLICY.md` §2/Appendix A, README, plan, status and checklist with the app-owned keyboard path.
- **Evidence:** Live Windows 11 x64 per-layout runs (final debug exe 30,112,256 bytes at 2027-01-01 10:26:37, PID 2288/CDP 9222, isolated WinForms `keyboard-layout-host.exe`, app settings untouched, keyboard layout restored to `unibijoy_old`): English **15 checks PASS** (47 unshifted + 47 shifted exact host output incl. Backspace/Space/Enter/Tab, Shift labels/one-shot, fit 768x356, AltGr hidden); Avro **17 checks PASS** (26 letter previews/Backspace clears, Shift uppercase, `আমি`/`ভালো`/`আছি`/`তুমি`, Backspace recomposition, `k+sh` -> `ক্শ`, `kk` -> `ক্ক`, punctuation, `2026` -> `২০২৬`, Enter/Tab, empty Backspace forward); UniBijoy **13 checks PASS** (`কি`/`কো`/`আ`/`ক্ত`, recomposition, 47 normal + 47 shift labels/previews/commits match layout table/core, fit, AltGr hidden); UniBijoy Old **22 checks PASS** (53 keys, all 4 layer labels, AltGr keys a/s/d/f/x/c and AltGr+Shift s/d/f/x/c, `কি`/`ো`/`উ`/`ঋ`, Shift j, unsupported AltGr refusal, recomposition, 47 normal + 47 shift + 6 AltGr + 5 AltGr+Shift previews/commits, fit). Local gate for the TS fix: npm build + **149 tests** PASS; desktop Rust **260 passed / 5 ignored**; desktop fmt PASS.
- **Remaining gaps:** no clean-profile admin-free installer proof; no compatibility row **Verified**; live keyboard host matrix does not cover Word/Gmail/32-bit/elevated/secure-desktop; legacy HKLM TSF residue optional manual admin cleanup; keyboard all-six-theme visual switching not separately re-run; no version bump/tag/release.

**Revision 79 (2027-01-01, App-owned admin-free Lekhok Keyboard + TSF removal - Partial):**
- **Closed/advanced:** Replaced the bundled TSF/system-keyboard path with an app-owned non-activating floating **Lekhok Keyboard** (`desktop/web/keyboard.html`, `desktop/src/keyboard.ts`) offering **English**, **Avro**, **UniBijoy** and optional **UniBijoy Old** (AltGr), local compose preview, Shift/Space/Enter/Tab/Backspace, shared Rust layout commands (`desktop_transliterate`, `desktop_bengali_render`, `desktop_bengali_layout`), explicit `SendInput`, no global hook, no logging/learning, preview cleared on hide, six-theme tokens and accessible controls. Backend creates the window lazily (`WS_EX_NOACTIVATE`/`WS_EX_TOOLWINDOW` + raw `SW_SHOWNOACTIVATE`/`SW_HIDE`), refuses to steal focus from Lekhok's own windows, and gates every insertion through policy-blocked app, per-app disabled, sensitive/password/payment/secret/blocked UIA fields, blocked site roles and read-only surfaces (`assist::keyboard_target_allowed`). Wired to main toolbar **Keyboard**, floating bar keyboard button and tray **Lekhok Keyboard**. Removed TSF packaging: no `stage-windows-ime.ps1` build step, no `tsf-payload/*`, no NSIS `installerHooks`, deleted `ime-hooks.nsh`/placeholder; `verify-tsf-bundle.ps1` asserts absence; CI/release step names updated; `stage-windows-ime.ps1` manual legacy-only; `gate1-sandbox.ps1` checks admin-free install. Added non-elevated legacy cleanup `windows-ime/scripts/remove-user-profiles.ps1` (removes per-user input tips + HKCU flags, dry-run; HKLM residue left optional manual admin cleanup). Added `desktop/test/keyboard-window.test.mjs` (+4 tests). Updated README/architecture/status/plan/checklist/policy/scope/release/environment docs.
- **Evidence:** desktop Rust **260 passed / 5 ignored**; npm build + **149 tests** (+4); core `--all-targets` 230/2 ignored; mobile 173; predict_bench 640/210/0 (p50 0.3508 / p95 0.8179 / mean 0.4392 ms under parallel gate load); bench **10+1** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.013 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI 12/1+2; legacy IME 23 + release DLL; caret-icon 25 (+2 ignored); fmt six PASS; verify-version `0.1.39-preview` PASS; contrast PASS (174 pairs, 0 below, 12 manual); Android sync/privacy PASS, JVM 33/0, assembleDebug BUILD SUCCESSFUL (JDK 21, APK 20,010,327 bytes SHA-256 `E6D6C386077B216A58CF964E651168B6CA078EAE409BC6957590B61EB92B2765`); local unsigned preview installer `Lekhok_0.1.39-preview_x64-setup.exe` **11,937,165 bytes** SHA-256 `445D58B84C57F751C3C3D0F39904E7B4E25E903830DE8E50C20BC46D7AACCEBB` with `scripts/verify-tsf-bundle.ps1` **PASS** (no TSF payload/hooks; generated NSI has no TSF/IME/hook/`regsvr32`/hook macro definitions), release exe 19,083,776 bytes. Live (Windows 11 x64, final debug exe **30,112,256 bytes** at 2027-01-01 10:08:49, debug app restarted PID 21412/CDP 9222 with original settings restored SHA-256 `EB76F16A8EF5CFBFACD3087CB44217F5559F3856C81CA1B14311B87355068F34`): Notepad saved `hello আমি ` from English + Avro; Chrome textarea `hello আমি ` and password field refused; WinForms host English `hi ` + Backspace `hi`, Avro `hiআমি `, UniBijoy `hiআমি কি `, UniBijoy Old `x` preview `ো`, AltGr labels `ঋ/উ/ই/আ/ও/এ` and AltGr `s` preview `উ`, committed `hiআমি কি ো উ `; all layouts fit 768x356 with 0 clipped keys; real mouse click kept host foreground; main-window foreground click produced `Click a text app first...` error without focus theft; read-only/password/blocked-app/disabled-app gates refused with distinct status messages and temporary `set_app_enabled` restored matching settings SHA; cleanup `-DryRun` as non-admin detected 3 tips + 3 HKCU flags and made no changes.
- **Remaining gaps:** no clean-profile admin-free installer install/uninstall/rollback proof; no compatibility row **Verified**; live keyboard host matrix does not cover Word/Gmail/32-bit/elevated/secure-desktop; legacy HKLM TSF residue remains optional manual admin cleanup; keyboard all-six-theme visual switching not separately re-run (shared tokens pass contrast); final toolbar-button/editor live check passed (main Keyboard button opened keyboard, close hid it, floating-bar button reopened; editor UniBijoy `d` `j` -> `কি`, Avro `a m i Space` -> `আমি `); no version bump/tag/release.

**Revision 78 (2027-01-01, Light palette redesign for Light, Colorful, Midnight, Emerald and Sunrise — Partial):**
- **Closed/advanced:** kept **Dark** as the only black-based theme (`:root`, `color-scheme: dark`). Redesigned **Light** (daylight paper `#f5f7fb`/crisp blue), **Colorful** (light lavender `#fbf6ff`/violet `#6d28d9`/pink `#db2777`/mint), **Midnight** (blue moonlight `#e8f0ff` with blue-tinted cards/surfaces/royal blue `#1d4ed8`/sky `#0284c7`, visibly bluer than neutral Light), **Emerald** (light mint `#f2faf6`/forest `#047857`/teal `#0f766e`) and retained warm-light **Sunrise** (`#fff8f0`/amber/rose) with `color-scheme: light` and complete token parity. Updated Appearance descriptions/swatches, synced popup theme blocks in `caret-menu.html`/`meaning-popup.html`, limited `DARK_GHOST_THEMES` to `dark`, and made the startup theme cache recognize all six themes. Extended `theme-coverage.test.mjs` with light-only non-dark palette, luminance, swatch/copy, ghost/cache and popup sync tests.
- **Evidence:** desktop Rust **260 passed / 5 ignored**; npm ci/build/**145 tests** (+4); core 230/2 ignored; mobile 173; predict_bench 640/210/0 (p50 0.1510 / p95 0.3974 / mean 0.1769 ms); bench **10+1** + `--check` PASS (175 samples p50 0.004 / p95 0.009 / p99 0.026 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI 12/1+2; IME 23 + release DLL; caret-icon 25 (+2 ignored); fmt six PASS; verify-version `0.1.39-preview` PASS; contrast audit PASS (174 pairs, 0 below threshold, 12 manual review); Android privacy/sync PASS + assembleDebug BUILD SUCCESSFUL (JDK 21). Live Windows 11 x64 CDP computed-style check on branch debug exe 30,049,792 bytes at 2027-01-01 00:10:38, original theme `midnight` restored, no settings/profile writes: main window 0 failures across dark/light/colorful/midnight/emerald/sunrise — only dark has `color-scheme: dark` and bg `rgb(15,17,21)`; other five are `color-scheme: light` with distinct light backgrounds and dark ink; swatches, body/search/clean-button backgrounds match tokens. Popup pages `caret-menu.html` and `meaning-popup.html` 0 failures across all six themes (light panel/text for five light themes).
- **Remaining gaps:** CSS/HTML/TS-only; theme keys/names unchanged (`midnight` key stays while palette is blue-moonlight and distinct from Light); no backend/schema/Android changes; no compatibility row **Verified**; no version bump/tag/release.

**Revision 77 (2026-12-31, Theme-consistent buttons, search fields, textareas, selects and shortcut workspace — Partial):**
- **Closed/advanced:** repaired the Settings/control theming gaps: Learned Data **Clean & correct** / **Apply** buttons now use `ghost primary` and shared `button.ghost, button.primary` geometry so they no longer fall back to browser chrome; shared field CSS now covers `input[type="search"]` and `textarea` (background/text/border/placeholder/focus tokens) with themed `.search-field` + `.search-clear` buttons wired for Learned Data and shortcut search; native search-cancel controls hidden; `.bar-select` fixed light/dark colors scoped to `body[data-window="bar"]` using bar input tokens so Settings selects follow the active theme; shortcut workspace undefined tokens replaced (`--border` → `--line`, `--ink` → `--text`, `--warn` → `--amber`, `--surface-strong` → `--surface`); contrast audit PASS. Added `desktop/test/theme-coverage.test.mjs` guarding token parity/fallbacks, shared control selectors, button class/base styles, bar scoping and clear-button wiring; regenerated `desktop/web/main.js`.
- **Evidence:** desktop Rust **260 passed / 5 ignored**; npm ci/build/**141 tests** (+6 `theme-coverage.test.mjs`); core 230/2 ignored; mobile 173; predict_bench 640/210/0 (p50 0.2684 / p95 0.3608 / mean 0.2480 ms); bench **10+1** + `--check` PASS (175 samples p50 0.005 / p95 0.009 / p99 0.021 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI 12/1+2; IME 23 + release DLL; caret-icon 25 (+2 ignored); fmt six PASS; verify-version `0.1.39-preview` PASS; contrast audit PASS (174 pairs, 0 below threshold, 12 manual review); Android privacy/sync PASS + assembleDebug BUILD SUCCESSFUL (JDK 21). Live Windows 11 x64 CDP computed-style check on branch debug exe 30,053,888 bytes at 23:52:02 across dark/light/colorful/midnight/emerald/sunrise with 0 failures: repair button bg = `--primary` and geometry 9 px/7px 12px; Learned Data search, suggest textarea and status filter = `--field-bg`/`--text`; shortcut search = field tokens; settings search = `--card`; shortcut categories/table/editor use `--surface`/`--line`/`--text`/`--accent`; bar-scoped `#barLanguage` uses `--bar-input-bg`; theme restored to `sunrise`, no settings/profile writes.
- **Remaining gaps:** CSS/HTML/TS-only slice; no backend/FFI changes; popup windows retain their own token blocks and were not live-switched in this run beyond the main window; no compatibility row **Verified**; no version bump/tag/release.

**Revision 76 (2026-12-31, Learned Data Clean & correct button + self-learning hardening — Partial):**
- **Closed/advanced:** Added **Settings → Learned Data → Clean & correct learned data** with local-only deterministic preview, Apply/Cancel, automatic backup, Restore last backup and count summary; core `repair.rs`/`Engine` clean garbage (secrets/links/numbers/opaque tokens, invalid dictionary words, short/suffix fragments, dangling/duplicate phrases, bad corrections, garbage forgotten entries, stale recency) and fix local grammar/spelling (hard rules, `work proper → work properly`, dictionary-frequency truncations such as `hich → which`, `pply → apply`, `urces → sources`, `raft → draft`, `heir → their`). Profile schema 4 adds `removed_phrases`/`removed_corrections` tombstones merged across backup/Drive sync; Apply invalidates queued learning jobs, tombstones repaired/removed entries and saves atomically. Hardened AI spelling to send only unresolved tokens, excluded accepted editor AI continuations from learning, enforced Forget against correction memory, made Pause stop learning/worker jobs, corrected Incognito/external-learning/plaintext-profile copy, added shared core/FFI privacy guard (`PrivacyPolicy::is_learnable_text`), pruned old profile backups to 3, and rebuilt/resynced Android core artifacts.
- **Evidence:** desktop Rust **260 passed / 5 ignored**; npm ci/build/**135 tests** (+4 `learned-repair.test.mjs`, updated learning-spelling assertions); core `--all-targets` **230 passed / 2 ignored**; mobile **173 passed**; `predict_bench` 640/210/0 (p50 0.1555 / p95 0.3783 / mean 0.1822 ms); bench **10+1** + `--check` PASS (175 samples p50 0.004 / p95 0.009 / p99 0.018 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI 12/1+2 conformance; Windows IME 23 + release DLL; caret-icon 25 (+2 ignored); fmt PASS six; verify-version `0.1.39-preview` PASS; Android privacy/sync PASS + assembleDebug BUILD SUCCESSFUL (JDK 21). Live Windows 11 x64 CDP check on branch debug exe 30,049,792 bytes at 23:28:11 (original profile backed up): Learned Data 35 words/30 phrases/33 corrections; Clean preview 60 changes/32 stale recency; Cancel no writes; Apply removed 32 words, 6 phrases, 0 corrections and fixed 3 phrases/6 corrections → 3 words/13 phrases/32 corrections; Restore returned 35/30/33; re-apply returned 3/13/32 (cleaned state left). Final phrases include `apply should work properly on every editable`, `draft sentence needs friendly rephrasing`, `their going`; corrections include `hich → which`, `pply → apply`, `urces → sources`, `inish → finish`, `eaning → meaning`, `llowing → allowing`, `ifle → rifle`.
- **Remaining gaps:** no optional AI grammar pass in this slice (button local-only); cross-device Clear-all reset propagation still unresolved (repair/delete-one tombstones only; `clear_learned_data("all")` clears local tombstones and `clean_learned_words` can be re-merged from remote); Android profile remains plaintext app-private JSON with no Learned Data management/repair UI (FFI observe now has shared content privacy filtering); rename-word still silently drops containing n-grams/phrases (no extra warning); no Learned Data export or forgotten-list review/un-forget UI; restored backup is session-scoped in UI; no compatibility row **Verified**; no version bump/tag/release.

**Revision 75 (2026-12-31, Setup Helper moved to top of Settings sidebar under Getting started — Partial):**
- **Closed/advanced:** moved the `Setup helper` button out of the **General** group to the very start of the Settings sidebar under a new **Getting started** heading above **General**, keeping the same button id, label, icon and wizard launch behavior. The heading is hidden with the button during setup mode (`refreshSetupNav`) and restored in `exitSetupUi`, so Advanced → All settings shows no orphan heading; settings search continues to hide the whole nav. No panel, backend or schema change.
- **Evidence:** desktop Rust **257 passed / 5 ignored**; `npm ci` + build + **131 tests** (+1 `setup-helper.test.mjs` sidebar order/hide-restore test); core **222 passed / 2 ignored**; mobile **165 passed**; `predict_bench` 640/210/0 (p50 0.1471 / p95 0.3162 / mean 0.1426 ms); bench **10 + 1** tests + `--check` PASS (175 samples p50 0.004 / p95 0.008 / p99 0.016 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI 12/1 ignored + 2 conformance; Windows IME 23 + release DLL; caret-icon 25 (+2 ignored); fmt PASS six; verify-version `0.1.39-preview` PASS; Android privacy/sync PASS + `assembleDebug` BUILD SUCCESSFUL (JDK 21). Live on branch debug exe 29,756,928 bytes at 2026-12-31 22:32:27 (UIA checks; settings/AI config backed up and restored): normal Settings had `Getting started < Setup helper < General < Appearance` in top order; clicking `Setup helper` opened `Set up Lekhok`; Advanced → All settings had both entry and heading missing/offscreen while `General` remained visible; Skip restored both after reopening Settings.
- **Remaining gaps:** prior Setup Helper limits remain (dictionary download/import busy lock static-test only; app permission toggles and dictionary pack install/remove not live-exercised); no compatibility row **Verified**; no version bump/tag/release.

**Revision 74 (2026-12-31, Setup Helper Basic expanded: keyboard, dictionary, ghost, Google Translate, proxy, app permissions — Partial):**
- **Advanced:** Basic (and Advanced → Basic) now shows all nine non-AI Settings panels in order — appearance, ghost-appearance, writing-language, dictionary, shortcuts, startup, google-translate, network, apps — via `BASIC_SETUP_PANEL_KEYS`, with a sticky `#setupBasicJumps` section jump bar and an immediate-action note. `openSetupHelper` loads shortcut catalog/live state, dictionary status/catalog/shared-dictionary/suggestions and apps data. Intermediate saves (`saveDesktopSettings(announce, commitSetup=false)`) preserve stored helper flags and restore the staged Show on start up checkbox; only Finish passes `commitSetup=true`. Dictionary download/import busy state (`dictionaryDownloading`/`dictionaryInstalling`) feeds `setupNavBusy`; setup-mode dictionary installs update staged meanings/typos checkboxes without a full settings rerender; shared dictionary sync skips settings reload in setup mode. No backend/schema change.
- **Evidence:** desktop Rust **257 passed / 5 ignored**; `npm ci` + build + **130 tests** (+2 tests in `setup-helper.test.mjs`, expanded Basic list/controller assertions); core 222/2 ignored; mobile 165; `predict_bench` 640/210/0 (p50 0.1506 / p95 0.3003 / mean 0.1551 ms); bench 10+1 + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.009 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI 12/1 ignored + 2 conformance; Windows IME 23 + release DLL; caret-icon 25 (+1 integration/1 doctest ignored); fmt PASS six; verify-version `0.1.39-preview` PASS; Android privacy/sync PASS + `assembleDebug` BUILD SUCCESSFUL (JDK 21). Live on branch build 29,756,928 bytes at 22:18:14 (UIA patterns; user settings/AI config restored): fresh-like profile Basic title `Basic settings`; all nine jump buttons present and Dictionary jump invoked; controls present for theme, ghost, language/keyboard, dictionary, shortcuts, startup, Google Translate, proxy and apps master checkbox; Shortcut Reset all saved while helper stayed open and `completed=false`/`show=false`; Google Translate toggle On + Skip reverted to `false` with `completed=true`/`show=false`; reopen → Google Translate On + Finish saved `googleTranslateWebEnabled=true` with `completed=true`.
- **Remaining gaps:** dictionary download/import busy lock is static-test verified only (no real download/import started in live); app permission toggles and dictionary pack install/remove were not live-exercised in this slice; no compatibility row **Verified**; no version bump/tag/release.

**Revision 73 (2026-12-31, first-run Setup Helper wizard with Basic/Advanced, Back/Next and Local/Cloud AI — Partial):**
- **Advanced:** `DesktopSettings` schema 4 adds machine-local `setupHelperCompleted` and `showSetupOnStartup`; fresh defaults are incomplete/off, legacy settings without the field migrate to completed so existing profiles do not get a surprise popup. `setup_helper_due()` forces the main window visible at startup even when `startMinimized`/`--minimized` would hide it; `desktop_set_setup_helper_state` persists only Skip/close flags; Finish uses `desktop_save_settings`; helper flags are excluded from backups/Drive snapshots. `main.ts`/`index.html`/`styles.css` add a Setup Helper wizard inside the existing Settings sheet with **Settings → Setup helper** reopen, progress text, Skip/Back/Next/Save & finish, Show on start up checkbox and busy guards while catalog/local model install is active. Basic reuses the real Appearance/Writing language/Startup panels; Advanced flows Choose → Basic → AI setup → Local AI Model or Cloud AI Model and BYOK (existing panels/controls) → All settings (full existing sidebar/panels). Choose requires a mode before Next; All settings exposes every advanced setting; Finish from All settings also saves AI config; Skip/X/Esc discard other edits and persist helper flags. No prompt/download/network call runs on helper open; no automatic AI/model action.
- **Evidence:** desktop Rust **257 passed / 5 ignored** (+1 `setup_helper_state_tracks_fresh_legacy_and_startup_show`; backup snapshot asserts helper fields excluded); `npm ci` + build + **128 tests** (+5 `setup-helper.test.mjs`); core `--all-targets` 222/2 ignored; mobile 165; `predict_bench` 640/210/0 (p50 0.1468 / p95 0.2843 / mean 0.1465 ms); bench 10+1 + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.007 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI 12/1 ignored + 2 conformance; Windows IME 23 + release DLL; caret-icon 25 (+1 integration/1 doctest ignored); fmt PASS six; verify-version `0.1.39-preview` PASS; Android privacy/sync PASS + `assembleDebug` BUILD SUCCESSFUL (JDK 21). Live (Windows 11 x64, branch `feat/setup-helper-wizard`, debug exe 29,756,928 bytes at 2026-12-31 21:44:49, UIA invoke/selection/toggle checks, user settings/AI config restored): legacy profile migrated to schema 4 completed=true/show=false and `--updated` showed editor with no helper; fresh-profile `startMinimized=true` launch forced main window visible and opened Choose (Back disabled, Next disabled until Basic/Advanced picked, Finish absent); Basic step showed existing panels; Dark + Show on start up On + Save & finish saved `version=4 completed=true show=true theme=dark` with other settings preserved; relaunch auto-opened helper (checkbox On); toggled Off + Skip saved `completed=true show=false` preserving theme/startMinimized; reload with startMinimized true stayed in tray, `--updated` showed editor without helper; Advanced navigation verified Basic→Choose→Advanced→Basic→AI setup→Local AI Model (Import pack/Refresh/GPU controls)→Back→Cloud AI Model and BYOK (preset/key/Save/Test controls)→All settings (Appearance + full sidebar)→Back→Skip with other settings preserved.
- **Remaining gaps:** real Local model download/import and real Cloud BYOK key entry/save were not run inside the wizard live (reused existing panels; avoided model download and overwriting the stored credential); existing Local/Cloud upstream flow evidence applies. No compatibility row **Verified**; no version bump/tag/release.

**Revision 72 (2026-12-31, caret Reply and New actions with prompt field — Partial):**
- **Advanced:** `assist.rs`/`main.rs`/`caret-menu.html` add **Reply** (fixed reply instruction over selection, whole field, or explicitly ticked empty-field clipboard source; no surrounding context; `PendingMenuAction::Reply` always Copy-only and rejected by Apply with `Reply drafts are copy-only. Use Copy instead.`; `copyOnlyHint` shown) and **New** (fixed drafting instruction over a trimmed 2,000-char memory-only prompt with no field/context; explicit Run only; `Selection` when selected, `Insert` when blank, `WholeField` when non-empty, read-only/unknown-writer Copy-only). Prompt textarea hides clipboard row, disables Run while blank, supports Enter run/Escape close; prompt editing calls `caret_menu_prompt_editing` to temporarily activate the panel (remembering/restoring the previous HWND and re-asserting `WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW` + `HWND_TOPMOST` + `SWP_FRAMECHANGED`), while the menu hook passes keys through. `menu_text_is_blank` handles whitespace/zero-width/U+FFFC placeholder text for Chrome/Gmail and WhatsApp empty composers; both actions run app/field policy + `PrivacyPolicy::check` + `prose_has_sensitive_data` before any model request and never trace prompt/source/result text. Hook tracks modifiers from events (`MENU_MODIFIERS`) with `GetAsyncKeyState` fallback (Ctrl+C verified); `read_whole_text_for_surface` and `read_focused_field_inner` try the process-owned WebView2 child before generic descendant walks and cache the focused child briefly with `HasKeyboardFocus` validation (WhatsApp Apply latency reduced from ~8.2 s to ~3.7 s in debug).
- **Evidence:** desktop Rust **256 passed / 5 ignored** (new `reply_and_new_actions_are_explicit_and_copy_safe`); npm ci + build + **123 tests** (+1 static test); core `--all-targets` 222/2 ignored; mobile 165; `predict_bench` 640/210/0 (p50 0.1565 / p95 0.3674 / mean 0.1764 ms); bench 10+1 + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.008 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks/ablation PASS; FFI 12/1 ignored + 2 conformance; Windows IME 23 + release DLL; caret-icon 25 (+1 integration/1 doctest ignored); fmt PASS six; verify-version `0.1.39-preview` PASS; Android privacy/sync PASS + `assembleDebug` BUILD SUCCESSFUL (JDK 21). Live on branch build 29,745,664 bytes at 20:49:13 with OpenCode Go `deepseek-v4.1-flash-fast`: Notepad++ 8.6.2 keyboard digit 0 New + prompt via temporary activation + Enter Apply exact 56 chars, spaced Ctrl+C exact, digit 9 Reply copy-only 171 chars exact/field unchanged, sensitive prompt refused (`Sensitive content is never sent.`), sensitive source refused (`This field is not available.`); Gmail Compose (scratch draft discarded) empty-body `scope=empty chars=2` → New preview 380 chars / Apply closed / body 384 chars (4 LF→CRLF breaks); Reply on 54-char selection copy-only 53 chars exact, body unchanged; WhatsApp Desktop 2.2649.103.0 (draft restored) Reply 18-char composer copy-only 54 chars exact, clipboard Reply empty-field 36 chars exact, New empty composer preview 125 chars / Apply closed / composer exact 125 chars; Chrome local read-only selection `scope=selection chars=84 read-only` Reply copy-only 77 chars exact, Apply disabled, page unchanged.
- **Remaining gaps:** prompt input activates the panel while editing (by design; restores target on Run/close); no compatibility row **Verified**; no version bump/tag/release; legacy Word/IntelliJ/modern Word/other app matrix and Android device tests unchanged/unverified.

**Revision 71 (2026-12-31, WhatsApp mouse-click Apply fix — non-activating caret menu — Partial):**
- **Fixed:** Tauri reset the caret-menu runtime ex-style to `0x00040118` (`WS_EX_APPWINDOW`; no `WS_EX_NOACTIVATE`/`WS_EX_TOOLWINDOW`), so mouse clicks activated the panel on WinUI WebView2 hosts (WhatsApp) and the composer lost keyboard focus before the paste fallback (Apply failed with `The field did not accept the full replacement.`). `apply_caret_menu_noactivate_style` now asserts `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` and clears `WS_EX_APPWINDOW` before/after every show; `show_caret_menu_window` uses `ShowWindow(SW_SHOWNOACTIVATE)` + `SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE|SWP_NOMOVE|SWP_NOSIZE|SWP_SHOWWINDOW)`; `hide_caret_menu_window` uses `ShowWindow(SW_HIDE)` + `window.hide()`; `restore_hidden_caret_menu` uses the same show helper; `caret_apply_inner` reads the fresh field with the non-activating panel visible and hides only as fallback.
- **Evidence:** desktop Rust **255 passed / 5 ignored** (new `caret_menu_stays_nonactivating`); core 222/2 ignored; mobile 165; FFI 12/1 ignored + 2 conformance; windows-ime 23; bench 10 + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.009 ms, mismatches next=137 typos=0 grammar=0); npm build + 122 tests; Android unit + assembleDebug BUILD SUCCESSFUL (JDK 21); privacy/sync/verify-version/fmt PASS; final branch build 29,719,040 bytes (19:17:26). Live WhatsApp Desktop 2.2649.103.0 mouse-click flow: exstyle `0x08000198` (`noactivate=True topmost=True toolwindow=True`), foreground stayed WhatsApp pid 14540 through show/Run/Copy/Apply; `scope=field chars=18`; preview `Hello, how are you?` (19); menu closed at 100 ms; composer read-back exact 19; `clipboard paste chars=19`, `caret apply ok`; original draft restored. WhatsApp keyboard flow re-passed; Notepad++ 8.6.2 mouse-click smoke 70→73 exact, menu closed, `caret apply ok`.
- **Remaining gaps:** IntelliJ IDEA skipped per user request (`idea64` in saved `disabledApps`); modern Microsoft Word not installed (only Word 2007 tested); Notepad++ selection scope (UIA); no compatibility row **Verified**; no version bump/tag/release.

**Revision 70 (2026-12-31, live Gmail/Chrome/WhatsApp matrix + WebView2 composer Apply fix — Partial):**
- **Fixed (new finding):** WhatsApp Desktop's WinUI WebView2 composer failed whole-field Apply: the reader resolved the focused child Edit inside `msedgewebview2.exe`, but `used_webview` fields got `ApplyPath::UiaText` and writers re-read `GetFocusedElement()` (the WinUI Pane), yielding `the focused text or selection changed` / `The field did not accept the full replacement`. `read_focused_field_inner` now sets `ApplyPath::ValuePattern` for `used_webview`; `value_pattern_target()` resolves host/WebView2 child with ownership (`process_parent_pid`), password and foreground checks; `set_value_pattern_field()` keeps direct host `SetValue` and for WebView2 children falls back to verified input (`send_select_all()` + `insert_accepted_text` + ValuePattern poll up to 1.2 s); `caret_apply()` logs metadata-only ok/failure and mismatch diagnostics (`focused_field_meta`, no text).
- **Evidence:** desktop Rust **254 passed / 5 ignored** (new `webview_composer_uses_value_pattern_writer`); core 222/2 ignored; mobile 165; FFI 12/1 ignored + 2 conformance; windows-ime 23; bench 10 + `--check` PASS (175 samples p50 0.005 / p95 0.009 / p99 0.016 ms, mismatches next=137 typos=0 grammar=0); npm build + 122 tests; Android unit + assembleDebug BUILD SUCCESSFUL (JDK 21); privacy/sync/verify-version/fmt PASS; fix build 29,718,016 bytes (18:57:51). Live on build `c0b41fc` (29,704,192 bytes): Gmail user-session Compose Subject 58→61 exact and Body 66→88 exact (draft discarded, nothing sent); Chrome test profile textarea whole 60→75, selection 75→73, contenteditable 76→90 exact. Live WhatsApp Desktop 2.2649.103.0 (user-paired self chat, draft restored, nothing sent): composer `scope=field chars=18` → preview 19 chars; keyboard Enter Run/Enter Apply → `clipboard paste chars=19`, `caret apply ok`, read-back exactly `Hello, how are you?` (19).
- **Remaining gaps:** WhatsApp mouse-click Apply fails because clicking the panel activates the WinUI host and loses WebView2 composer focus (`The field did not accept the full replacement.`); verified flow is keyboard (chord → Enter → Enter). IntelliJ IDEA skipped per user request (`idea64` in saved `disabledApps`); modern Microsoft Word not installed (only Word 2007 tested); Notepad++ selection scope not exposed via UIA; no compatibility row **Verified**; no version bump/tag/release.

**Revision 69 (2026-12-31, live caret-menu Apply matrix + terminal read-only fix — Partial):**
- **Fixed (new finding):** Windows Terminal's `TermControl` exposes a UIA TextPattern whose document range reports `IsReadOnly=False`, so the caret menu treated the terminal as a writable whole-field (`scope=field chars=520`) and would have offered Apply that types into the shell. `is_terminal_app` / `is_terminal_surface_class` / `is_terminal_surface` now mark Windows Terminal, conhost/OpenConsole and common terminal app/class names (`TermControl`, `ConsoleWindowClass`, `CASCADIA_HOSTING_WINDOW_CLASS`, WezTerm/mintty/Alacritty/PuTTY/kitty) read-only in `probe_writable_element`, `read_focused_field_inner`, `read_selection_field`, `focused_read_only_surface` and `read_caret_surface`: no ghost/AI auto loop, no whole-field menu, no Apply; a selection opens a read-only selection menu (Copy enabled, Apply disabled) and no-selection shows the read-only notice.
- **Evidence:** desktop Rust **253 passed / 5 ignored** (new `terminal_surfaces_are_read_only_and_never_whole_field`); core `--all-targets` 222/2 ignored; mobile core 165; FFI 12/1 ignored + 2 conformance; windows-ime 23; bench 10 + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.008 ms, mismatches next=137 typos=0 grammar=0); npm build + 122 tests; Android `:app:testDebugUnitTest :app:assembleDebug` BUILD SUCCESSFUL (JDK 21); privacy/core-sync/verify-version/fmt PASS; final debug exe 29,704,192 bytes (2026-12-31 17:44:05). Live (Windows 11, OpenCode Go `deepseek-v4.1-flash-fast`, scratch docs/pages/profiles only): Windows Terminal no-selection read-only notice (`caret menu: read-only surface needs a selection`) and selection (4157 chars) read-only Copy-only with Copy equal to the 254-char preview; Notepad++ 8.6.2 70→84 exact; Windows 11 Notepad 68→73 exact + undo; Word 2007 66→86 exact; WinForms Win32 EDIT ValuePattern 75→77 exact + empty-field Insert 59 exact; WinForms RichTextBox Copy-only (`Copy only — this field can't be edited safely.`, Apply disabled, Copy matches preview, field unchanged); Edge textarea whole 60→77, selection 77→75, contenteditable 76→79 exact; Edge canvas read-only notice; Chrome (earlier build 29,701,632 bytes with the same Apply code) textarea whole/selection/contenteditable passed.
- **Remaining gaps:** Gmail live (requires a Google account; user browser profile unused); WhatsApp Desktop 2.2649.103.0 is logged out at its QR sign-in screen so the WebView2 composer was not live-tested; IntelliJ IDEA 2026.2.1 is opted out in saved `disabledApps` (`idea64`), so the toggle is refused by design and no IDE test ran; Notepad++ Scintilla keeps whole-field scope because UIA does not expose its selection; no compatibility row **Verified**; no version bump/tag/release.

**Revision 68 (2026-12-31, caret-menu Apply path per field family — Partial):**
- **Fixed:** Notepad++ whole-field caret-menu Apply failed with `The field no longer exposes an editable value.` A menu snapshot from `last_surface_field()` → `menu_field_from_surface()` had `exact=false` (no selection), and `apply_whole_field()` sent `!field.exact` to `set_value_pattern_field()` even though the target was Scintilla (no UIA ValuePattern). New `ApplyPath` (`UiaText`, `ValuePattern`, `Scintilla { hwnd }`, `LegacyWord`, `Unknown`) is set by each reader on `FocusedField`, carried in `PendingMenuResult`, and compared in `field_matches_pending()` for whole-field actions. `foreground_scintilla_field(with_whole, require_writable)` adds the Notepad++/SciTE Scintilla fallback to `read_focused_field_whole()` and `read_focused_field_for_meaning()`; `menu_field_from_surface()` marks Scintilla surfaces exact with the Scintilla path. `apply_whole_field()` dispatches on `ApplyPath`: Scintilla re-reads the whole doc, requires equality with `original`, selects all, inserts Unicode, and post-verifies the replacement; UIA Text/ValuePattern/Legacy Word keep their verified paths; Unknown refuses without typing. Whole-field `canApply` requires a known path (Copy-only hint otherwise); empty ValuePattern Insert uses SetValue.
- **Evidence:** desktop Rust **252 passed / 5 ignored**; npm build + **122 tests**; fmt PASS. Live Notepad++ 8.6.2 (debug exe 29,701,632 bytes): 157-char scratch document, menu `scope=field chars=157`, preview `Entire field · 157 → 164 chars`, Apply replaced the document with exactly the previewed text (status length 164, title modified), no error.
- **Remaining gaps:** live matrix not rerun for Chrome/Edge, ValuePattern-only fields, WebView2/WhatsApp, RichEdit/Notepad/Word, legacy Word, canvas/IntelliJ/terminal Copy-only; selection/Insert live re-check pending; no compatibility row **Verified**; no version bump/tag/release.

**Revision 67 (2026-12-31, correction-aware fast AI suggestions - Partial):**
- **Advanced:** the automatic AI ghost now sends one `AiAction::Assist` request (cloud and local prompt parity) that asks for clear spelling/grammar/punctuation fixes followed by a continuation, instead of a non-correcting `Continue` ghost plus a separate automatic `Grammar` proofread. `core::ai::split_assist` splits the answer into single-token same-script span edits (≤4 edits, ≤40 chars, rewrite/token-split/script/all-token guards) and a continuation; the OS worker shows non-overlapping AI fix chips (local fixes stay primary) and caches the continuation under the corrected line's fingerprint so it is previewed only once the line matches the corrected text. The editor sends the focused tail (≤320 chars) through the new `inline_ai_assist` command after a 600 ms idle pause, aligns chips with `alignCorrections`, and previews the AI continuation ghost only when no local suggestion exists, no chip is pending and the editor matches the corrected text; Tab appends the exact previewed suffix. Local packs size output budgets to the echoed corrected line (`ghost_token_budget`, `proofread_token_budget`); cloud keeps the 512-token ceilings after a live 63-token budget returned empty TokenLimit answers from deepseek-v4.1-flash-fast and gpt-6-luna. A replacement that starts earlier in the line now deletes in UIA-verified 3-key chunks (`delete_for_accept`/`delete_progress`) and pauses assist polling while the accept is in flight (`ACCEPTING`/`AcceptingGuard`). Local warm idle gates 250/400/900 ms (cold 1600 ms), legacy proofread idle 350 ms / min interval 600 ms, editor AI idle 600 ms. The opt-in parallel pass runs the combined Assist pass beside local fixes (default off) on background threads; typing cancels/stale-drops and keystrokes are never blocked.
- **Evidence (local code/build + live BYOK smoke):** core `--all-targets` **222 passed / 2 ignored**; desktop Rust **248 passed / 5 ignored**; `npm run build` + **121 tests passed**; mobile core 165; FFI 12/1 ignored + 2 conformance; windows-ime 23; bench 10 + `--check` PASS; Android unit tests + `assembleDebug` BUILD SUCCESSFUL (JDK 21); privacy/core-sync/verify-version/fmt PASS. Live debug build 29,698,048 bytes, OpenCode Go `deepseek-v4.1-flash-fast`: with 512-token ceiling `AI done ok=true first_token` 1108–1217 ms steady (one cold run 6093 ms)/total 1167–1273 ms, one request per pause; Notepad 11 showed `[ Their → They're ] AI FIX`; Notepad++ 8.6.2 Tab-accepted the fix exactly to `They're going to the park` (line 23→25) and the next request (base 25) returned `ok=true first_token=1346 ms total=1356 ms` offering the closing period from the corrected text.
- **Remaining gaps:** no live local-model measurement (no pack installed on this host); full-window editor AI ghost, Chrome and Word not live-checked; Windows 11 Notepad dropped part of the synthetic Backspace burst during accept (chunked verified delete added; Notepad 11 synthetic accept remains unverified); local prompt/instruction parity is unit-tested only; the legacy standalone proofread lane is no longer scheduled but its code remains; no version bump/tag/release; **no workflow Verified**.

**Revision 66 (2026-12-23, v0.1.35-preview published - Partial):**
- **Published:** PR #133 merged (`3224085`); tag `v0.1.35-preview` pushed; release workflow run **51233079150** succeeded (verify, Android APK/AAB, Windows installer and publish) and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.35-preview (2026-12-23T03:07:17Z). Every downloaded asset matched `SHA256SUMS.txt`: installer 11,966,523 bytes SHA-256 `9f7c515c…2dc7`, portable ZIP 6,353,596 bytes SHA-256 `0a7b47d0…edb6` containing exe 18,488,832 bytes, APK 20,134,833 bytes SHA-256 `96b6b619…879c` (3 ABI core libs + `assets/local-models.json`), standalone EXE 18,488,832 bytes SHA-256 `c9ea9d28…8ea8` (`--build-info` version 0.1.35-preview/gpt-6-luna/builtin/embedded), signing notes `Unsigned preview` / `Debug key (preview only)`, Authenticode NotSigned for EXE and installer.
- **Remaining limits:** named-app local-offer/flicker/accept/DPI visual matrix for this artifact, installed clean-profile check, multi-device Android instrumented run, remote LAN, default reasoning-enabled Qwen3 custom-server timeout and signing remain pending; dictionary startup load remains synchronous; preview only; no workflow **Verified**.

**Revision 65 (2026-12-23, local optimistic Tier 0 pipeline, typo/grammar speedups and anti-flicker - Partial):**
- **Closed/advanced:** `desktop/src-tauri/src/assist.rs` moves local offers to a persistent latest-wins `lekhok-ghost-local` worker with sequence/generation checks (`local_job_fresh`), re-checks freshness after hook setup (`show_offers_with_check`), adds a 400 ms full-input snapshot cache, and enqueues optimistically on the first observed change (no local ghost-paint idle wait; automatic AI still quiet-gated and blocked while local work is pending). Same-field stale clears remove the offer + hook immediately but keep the mapped overlay's last pixels until replacement/empty (`clear_shown_state_quiet`), avoiding per-keystroke blank frames. Overlay dedupe: `present_assist_payload` skips identical payload emits (`overlay_emit_skips`) and unchanged `SetWindowPos` (`overlay_place_skips`); `assist.html` removes the `ghost-in` fade/opacity reset, caches payload/chips keys, and diffs style/badge/chip writes. Typo/grammar: `core/src/lexicon.rs` pre-decodes `TypoCandidate` rows, bounds `typo_memo`, and adds `last_typo_fix` (nearest/last word backwards) used by `DictionaryState::last_typo_fix`; `core/src/engine.rs` adds `finish_word_fix` sharing the privacy gate/language lock/prefix rules without the second full prediction; `DictionaryState` drops duplicate parsed pack data; editor `inline_corrections` is async; playground local idle is 80 ms. Debug traces record metadata-only startup profile/dictionary/setup and local worker timings; diagnostics expose local worker/cache/build and overlay skip counters. Hook path remains `try_send`-only and visible-only; `Offer`/suffix/stale/privacy/read-only/sensitive/app gates retained.
- **Remaining limits / new gaps:** named-app local-offer/flicker/accept/DPI visual verification for this preview artifact, installed clean-profile check, multi-device Android instrumented run, remote LAN, default reasoning-enabled Qwen3 custom-server timeout and signing remain pending; dictionary startup load remains synchronous (~3.99 s in unoptimized debug trace; release startup not separately measured again). Debug launch trace recorded `profile_ms=57`, `dictionary_ms=3987`, `setup_ms=4448` and local worker empty snapshots around 0.40–0.90 ms build / 0.42–0.96 ms total; no named-app local-offer acceptance was completed. No workflow **Verified**; preview only.
- **Evidence:** core `--all-targets` **216 passed / 2 ignored** + `predict_bench` 640/210/0 (latest solo p50 0.2998 / p95 0.3729 / mean 0.2533 ms; earlier run 0.1496 / 0.3336 / 0.1618 ms); mobile **163**; desktop Rust **223/5 ignored**; npm build + **113 tests**; bench **10+1** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.010 ms), langpacks 20/60/238 100%/100%, ablation +0.0; FFI **12/1+2**; Windows IME **23** + release DLL; caret **23/2 ignored**; Android 3-ABI core rebuilt + sync PASS (`core_version=0.1.35-preview`), fresh **33 JVM** + assembleDebug/AndroidTest BUILD SUCCESSFUL (JDK 21, APK 19,990,239 bytes SHA-256 `3076930ff78a32f2cc90741018cceeff592b7510ba90f3ede2dde4d9c0d850da`) + privacy PASS; contrast 174/0/12 PASS; fmt PASS; verify-version PASS (`0.1.35-preview`, 135); debug exe **29,181,952 bytes** (`--build-info` 0.1.35-preview/gpt-6-luna/builtin, local secret missing).

**Revision 64 (2026-12-22, v0.1.34-preview published - Partial):**
- **Published:** PR #131 merged (`4896ae4`); tag `v0.1.34-preview` pushed; release run **50958896833** succeeded (verify, Android APK/AAB, Windows installer, publish) and published pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.34-preview (2026-12-22T03:06:38Z). Downloaded assets matched `SHA256SUMS.txt`: installer 11,967,842 bytes, portable ZIP 6,346,048 bytes (contains exe 18,506,752 bytes), APK 20,151,217 bytes (3 ABI core libs + `assets/local-models.json`), standalone EXE 18,506,752 bytes (`--build-info` version 0.1.34-preview), signing notes `Unsigned preview` / `Debug key (preview only)`, Authenticode NotSigned. Preview only; full named-app/DPI matrix, installed clean-profile, multi-device Android, remote LAN, default reasoning timeout and signing remain pending; no workflow **Verified**.

**Revision 63 (2026-12-19, v0.1.29-preview publication):**
PR #110 merged (`ef4fb8e`), tag `v0.1.29-preview` pushed, release run
**50357504358** succeeded and published pre-release
https://github.com/rjruet/compilot-release/releases/tag/v0.1.29-preview
(2026-12-18T18:18:27Z); every downloaded asset matched `SHA256SUMS.txt`:
installer `da9b755b…` 11,931,901 bytes, portable ZIP `f7445a3b…` 6,296,971
bytes containing `lekhok-desktop.exe` (18,344,448 bytes), APK `7b31df8c…`
20,099,675 bytes, standalone EXE `f5c3a9a1…` 18,344,448 bytes. Standalone EXE
`--build-info` reports `version=0.1.29-preview` / `ghost_model=gpt-6-luna` /
`google_oauth_client=builtin` / `google_oauth_client_secret=embedded`;
Authenticode `NotSigned`; signing notes `Unsigned preview` /
`Debug key (preview only)`. `rjruet/compilot` and `rjruet/compilot-release`
remain public with Issues enabled. Live immediate-popup/real-Google-credential
checks, installed public-artifact/clean-profile checks and the five-device
`FullCorpusInstrumentedTest` rerun remain pending; preview only (no Verified
workflows).

**Revision 62 (2026-12-19, v0.1.29-preview release prep):**
Immediate meaning popup + optional Google Cloud Translation fallback landed on
public `main` via PR #108 (squash `7ae80a6`) and docs PR #109 (`2f9caf1`) with
hosted CI green. Version bumped to `0.1.29-preview` (`version_code=129`) across
core/desktop/core-ffi/bench/windows-ime manifests and lockfiles,
`desktop/package.json`, `tauri.conf.json`, `android/app/build.gradle.kts`;
`verify-version.mjs v0.1.29-preview` PASS; Android native core rebuilt 3 ABIs
(`-SkipBindings`), `android/core-artifacts.json` synced (core 0.1.29-preview),
core sync PASS. Full local gate: core **195 passed / 2 ignored**;
`predict_bench` 640 calls p50 **0.1466 ms** / p95 **0.1959 ms** / mean
**0.1305 ms**; bench **10 + 1 assistant tests**, `bench --check` PASS (175
samples, p50 0.002 / p95 0.004 / p99 0.009 ms; typos/grammar 100%, LID 99.1%);
`langpacks` PASS (20 packs, 60 cases, 100%); `ablation` PASS (0.0 delta);
desktop Rust **175 passed / 5 ignored**; npm build + **86 tests**; caret
**23 / 2 ignored**; FFI **12 / 1 ignored + 2**; Windows IME **23** + release
DLL; mobile **157**; Android **29 JVM** + debug APK **BUILD SUCCESSFUL** +
privacy guard PASS; contrast **174 pairs, 0 below, 12 manual review PASS**;
fmt PASS. Release notes added at `docs/release-notes/0.1.29-preview.md`.
Preview only (unsigned/debug, no Verified workflows); both repos remain public
with Issues enabled. Tag/publish, installed public-artifact and live
UI/real-Google-credential checks remain open and will be recorded after the
release run.

**Revision 61 (2026-12-18, immediate meaning popup + optional Google Cloud Translation fallback):**
The meaning shortcut now opens the pre-created external `meaning-popup` loading
frame (cursor anchor, spinner, `phase: loading`) before any selection capture
or network work; UIA/clipboard/caret capture runs in `spawn_blocking`, the
popup re-anchors to the captured selection, and popup/lookup generations plus
`meaning_lookup_cancel` drop stale results when the popup closes, hides, loses
foreground, the writer types, presses Esc, or starts a new shortcut. The editor
popup shows an inline spinner before `dictionary_lookup` and cancels the
in-flight lookup when hidden; both popups render a Google Cloud Translation
source badge/body with reduced-motion spinner fallback. Lookup order is
installed offline `.lekhokdict` pack -> synced shared side dictionary cache ->
optional Google Cloud Translation -> existing app AI source (`assistAiSource`
local `.lekhokmodel` path or configured cloud model), with privacy/secret/app
gates and incognito enforced before network; Google missing/failed/empty
responses silently fall through to AI and a final error appears only when all
stages fail. New `google_translate.rs` adds Basic v2 (API key in Windows
Credential Manager `app.lekhok.desktop.translate`, sent only in
`x-goog-api-key`, fixed URL) and Advanced v3 (validated service-account JSON,
minimal credential DPAPI-encrypted on disk, fixed token URL RS256 JWT exchange,
`cloud-translation` scope, memory-only bounded token cache, fixed v3
`translateText` URL with Bearer header); target language is English for
Bengali-script input and Bengali otherwise; errors are sanitized and credentials
are never logged or put in URLs. Settings adds
`google_translate_enabled` (off by default), `google_translate_edition`
(`basic`/`advanced`), and non-secret `google_translate_project_id`, included
in backup snapshot/merge and portable sync without secrets; new Settings ->
Google Cloud Translation panel (off-by-default toggle, edition selector, Basic
key save/remove, Advanced project ID + service-account import/remove, masked
statuses, privacy note) and credential commands. Evidence: desktop Rust **175
passed / 5 ignored** (+11 tests), npm build + **86 tests** (+6 static), core
**195 / 2 ignored**, bench **10 + 1 tests** + `--check` PASS (175 samples p50
0.003 / p95 0.005 / p99 0.011 ms), langpacks/ablation PASS, FFI **12 / 1
ignored + 2**, Windows IME **23** + release DLL, mobile **157**, caret **23 / 2
ignored**, Android **29 JVM** + debug APK + privacy guard PASS, contrast **174
pairs / 0 below / 12 manual**, fmt/version/Android core sync PASS. PR #108
squash-merged to `main` as `7ae80a6`; hosted CI runs 50354356803 and 50354408970
passed all jobs (installer skipped on non-main). Still open: live UI/API
verification (real shortcut spinner/re-anchor/cancel in editor and named apps,
real Basic v2 and Advanced v3 Google Cloud credentials/quotas/error paths, real
Settings credential dialogs, installed public artifact); no workflow Verified,
no new release cut, and current public release remains `v0.1.28-preview`.

**Revision 60 (2026-12-18, v0.1.28-preview publication):**
PR #106 merged (`4260496`), tag `v0.1.28-preview` pushed, release run
**50338002195** succeeded and published pre-release
https://github.com/rjruet/compilot-release/releases/tag/v0.1.28-preview
(2026-12-18T16:32:27Z); every downloaded asset matched `SHA256SUMS.txt`:
installer `31271b6f…` 11,819,399 bytes, portable ZIP `7427b62e…` 6,153,202
bytes containing `lekhok-desktop.exe` (17,982,464 bytes), APK `c8cb956d…`
20,099,675 bytes, standalone EXE `3cb09618…` 17,982,464 bytes. Standalone EXE
`--build-info` reports `version=0.1.28-preview` / `ghost_model=gpt-6-luna` /
`google_oauth_client=builtin` / `google_oauth_client_secret=embedded`;
Authenticode `NotSigned`; signing notes `Unsigned preview` /
`Debug key (preview only)`. Shared side dictionary release
`shared-dictionary-2026.12.18` remains published in public
`rjruet/compilot-release`; both repos remain public with Issues enabled. Live
named-app/browser UI, selection/clipboard/shared-sync/export, live Gemini and
installed public-artifact/clean-profile checks remain pending; preview only
(no Verified workflows).

**Revision 59 (2026-12-18, v0.1.28-preview release prep):**
Combined Slices A/B/C landed on public `main` (`548d729` Google AI Studio +
AI connectivity; `a21aafd` frozen local-first ghost + anchored chips;
`101a3d2` system-wide meanings + shared side dictionary), all hosted CI runs
green. Version bumped to `0.1.28-preview` (`version_code=128`) across
core/desktop/core-ffi/bench/windows-ime manifests and lockfiles,
`desktop/package.json`, `tauri.conf.json`, `android/app/build.gradle.kts`;
`verify-version.mjs v0.1.28-preview` PASS; Android native core rebuilt 3 ABIs
(`-SkipBindings`), `android/core-artifacts.json` synced (core 0.1.28-preview),
core sync PASS. Shared side dictionary asset
`lekhok-shared-side-2026.12.18.lekhokdict` (4,802 bytes, SHA-256
`14ca7e8c827b42101b59abfbc5c3973e2813a14169b0a6aa4c2bc8a2628c7050`) published in
public `rjruet/compilot-release` release `shared-dictionary-2026.12.18` and
downloaded/verified. Full local gate: core **195 passed / 2 ignored**;
`predict_bench` 640 calls p50 **0.1400 ms** / p95 **0.1736 ms** / mean
**0.1198 ms**; bench **10 + 1 assistant tests**, `bench --check` PASS (175
samples, p50 0.002 / p95 0.004 / p99 0.007 ms; typos/grammar 100%, LID 99.1%);
`langpacks` PASS (20 packs, 60 cases, 100% accuracy/coverage); `ablation` PASS
(0.0 delta); desktop Rust **164 / 5 ignored**; npm build + **80 tests**; caret
**23 / 2 ignored**; FFI **12 / 1 ignored + 2**; Windows IME **23** + release
DLL; mobile **157**; Android **29 JVM** + debug APK **BUILD SUCCESSFUL** +
privacy guard PASS; contrast **174 pairs, 0 below, 12 manual review PASS**;
fmt PASS. Preview only (unsigned/debug, no Verified workflows); both repos
remain public with Issues enabled. Tag/publish, installed public-artifact and
live UI checks recorded after the release run.

**Revision 58 (2026-12-18, Slice C — system-wide shared dictionary meanings):**
`assist::read_meaning_surface` now checks privacy metadata before reading any
text, then tries UIA selection, an explicit-shortcut bounded clipboard copy
fallback with exact clipboard snapshot restore, and the caret word. Explicit
meaning lookup no longer requires per-app suggestion enablement; privacy block
list, sensitive/site rules, secrets and incognito still refuse it. Lookup order
is installed offline pack → synced shared side dictionary cache → optional AI
fallback on the explicit shortcut when meanings/AI are enabled. Added pinned
`SHARED_CATALOG` entry `lekhok-shared-side` `2026.12.18` pointing to public
`rjruet/compilot-release` release `shared-dictionary-2026.12.18`
(`lekhok-shared-side-2026.12.18.lekhokdict`, 4,802 bytes, 24 entries, SHA-256
`14ca7e8c827b42101b59abfbc5c3973e2813a14169b0a6aa4c2bc8a2628c7050`), published
with SHA256SUMS; separate verified local cache and cache-first lookup without
touching the primary pack. Settings → Offline Dictionary shows shared side
dictionary status/Sync and pending suggestions review/Export/Clear; editor and
external meaning popups have explicit **Suggest to shared dictionary** review
flows with sanitized/bounded local-only payloads excluding field text, links,
emails and secrets; no auto upload. Evidence: desktop Rust **164 passed / 5
ignored** (+4), npm build + **80 tests** (+2 static), core unchanged **195 / 2
ignored**, fmt PASS. Live installed UI/clipboard/sync/export checks remain
pending; no workflow Verified.

**Revision 57 (2026-12-18, Slice B — stable local-first ghost + anchored chips):**
The external inline ghost no longer repaints token-by-token: pending AI freezes
the visible local ghost and fix chips and only a validated final answer may
append an alternate or become primary; streamed draft/placeholder code was
removed. `GhostPhase` tracks `idle → local-resolving → local-shown → ai-pending
→ ai-ready/accepted/dismissed` (metadata-only diagnostics field `ghost_phase`);
stale responses drop by generation/context/fingerprint, cancellation is checked,
and a 16-entry session-only in-memory fingerprint cache avoids duplicate calls
(never persisted). Editor chips center above DOM Range span rects with wrap clamp
and neighbor lane stacking; ghost/chips freeze while an AI correction request is
pending for the same text. External chips use word-expanded char spans and UIA
TextRange `GetBoundingRectangles` (unioned), DPI conversion, per-monitor work
area clamp, lane stacking, and caret/ghost fallback; a separate anchored chips
layer renders them with active highlight and no screenshot/OCR/background reads.
Evidence: desktop Rust **160 passed / 5 ignored** (+3), npm build + **78 tests**
(+1 static), core unchanged **195 / 2 ignored**, fmt PASS. Live named-app/browser
and installed artifact checks remain pending; no workflow Verified.

**Revision 56 (2026-12-18, Slice A — Google AI Studio + reliable AI connectivity):**
`core/src/ai.rs` now lists Gemini models from `GET {base}/models` with
`x-goog-api-key` header auth (required key, never in URL/logs), parses
`models[]`, normalizes `models/` IDs, filters `generateContent`, and groups
known flash families as free tier, pro/ultra families as paid, and unknown
models as **Pricing unknown — check Google AI Studio** via a dated conservative
catalog. Settings labels the preset **Google AI Studio (Gemini)** and keeps live
model discovery. Request execution retries bounded transient failures
(transport/DNS/timeout/reset, 408/429/5xx) up to 3 attempts with exponential
backoff/jitter/`Retry-After` (1–5 s clamp) and cancellation; auth 401/403 (`Auth`)
and 400/404/422 (`Request`) never retry; streaming retries only before output.
Settings shows calm `Connecting…` / `Last failed: …` / `Retry` states. Evidence:
core **195 passed / 2 ignored** (+3), desktop Rust **157 passed / 5 ignored**,
npm build + **77 tests** (+4 static `ai-provider.test.mjs`), mobile **157
passed**, bench `--check` PASS (175 samples, p50 0.004 / p95 0.008 / p99 0.019 ms;
typos/grammar 100%, LID 99.1%), fmt PASS. Live authenticated Gemini requests and
installed UI checks remain pending; no workflow Verified.

**Revision 55 (2026-12-18, v0.1.27-preview publication):**
PR #101 merged (`2fe2d84`), tag `v0.1.27-preview` pushed, release run
**50322330542** succeeded and published pre-release
https://github.com/rjruet/compilot-release/releases/tag/v0.1.27-preview
(2026-12-18T15:10:34Z); every downloaded asset matched `SHA256SUMS.txt`:
installer `c1aa0f72…` 11,778,374 bytes, portable ZIP `a9a7fdfc…` 6,092,327
bytes containing `lekhok-desktop.exe` (17,794,048 bytes), APK `b39a8a76…`
20,099,675 bytes, standalone EXE `50740f6a…` 17,794,048 bytes. Standalone EXE
`--build-info` reports `version=0.1.27-preview` / `ghost_model=gpt-6-luna` /
`google_oauth_client=builtin` / `google_oauth_client_secret=embedded`;
Authenticode `NotSigned`; signing notes `Unsigned preview` /
`Debug key (preview only)`. Both `rjruet/compilot` and
`rjruet/compilot-release` remain public (Issues enabled). Live authenticated
GitHub token/report/fetch, popup Report click-through, installed public-artifact
and clean-profile checks remain pending; preview only (no Verified workflows).

**Revision 54 (2026-12-18, v0.1.27-preview release prep):**
GitHub issue management commit `a297d7f` on public `main` (CI run
**50319706247** succeeded all jobs, including main installer embedded OAuth
build-info verification; `rjruet/compilot` and `rjruet/compilot-release` both
remain public with Issues enabled). Version bumped to `0.1.27-preview`
(`version_code=127`) across core/desktop/core-ffi/bench/windows-ime manifests
and lockfiles, `desktop/package.json`,
`desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
`verify-version.mjs v0.1.27-preview` PASS; Android native core rebuilt 3 ABIs
and `android/core-artifacts.json` synced (core 0.1.27-preview), core sync PASS;
release notes `docs/release-notes/0.1.27-preview.md` added; post-bump core
189/2 ignored, desktop 157/5 ignored, npm build + 73 tests, Android 29 JVM +
debug APK BUILD SUCCESSFUL, fmt PASS. Preview only (no signing secrets, no
Verified workflows); tag/publish and live authenticated GitHub UI/installed
artifact checks recorded after the release run.

**Revision 53 (2026-12-18, GitHub issue management):**
Collected issues now carry stable local IDs and are merged/deduplicated across
memory and `lekhok-diagnostics.jsonl` (200 ring; legacy hash migration); sent
state persists in `lekhok-issue-reports.json`. Windows issue popup has
Fix/Report/Close; Report and Issues-menu Report Now post one scrubbed
metadata-only GitHub issue to `rjruet/compilot-release` via the REST API using
a fine-grained token stored only in Windows Credential Manager
(`app.lekhok.desktop.github` / `github-token`), with `Lekhok-Issue-ID` duplicate
search, Sent #number tracking on success and retryable failures. Issues menu
replaces old preview/consent/browser controls with token save/test/remove,
local Not sent / Sent #number rows, and fetched open/closed GitHub issues
(excluding PRs) refreshed on open/Refresh without polling. Removed obsolete
preview/open commands and UI; unrelated features untouched. Source repo
`rjruet/compilot` is public; `rjruet/compilot-release` remains public with
Issues enabled. Gate: desktop 157/5 ignored (+3), npm build + 73 tests (+1),
core 189/2 ignored, mobile 157, predict_bench 640 calls p50 0.1430 / p95 0.1861
ms / mean 0.1249 ms, bench PASS (175 samples p50 0.002 / p95 0.004 / p99 0.008
ms), FFI 12/1+2, Windows IME 23 + release DLL, caret 23/2, Android 29 JVM +
debug APK + privacy/core sync PASS, contrast 174/0/12 review PASS, fmt PASS.
Still open: live authenticated GitHub token/test/report/fetch, popup Report
click-through, installed artifact checks; no workflow Verified.

**Revision 52 (2026-12-18, v0.1.26-preview publication):**
PR #99 merged (`533d8b0`), tag `v0.1.26-preview` pushed, release run
**50305531709** succeeded and published pre-release
https://github.com/rjruet/compilot-release/releases/tag/v0.1.26-preview
(2026-12-18T13:36:28Z); every downloaded asset matched `SHA256SUMS.txt`:
installer `f9dd5e27…` 11,760,328 bytes, portable ZIP `a0128ff1…` 6,028,901
bytes containing `lekhok-desktop.exe` (17,559,552 bytes), APK `7be83077…`
20,099,675 bytes, standalone EXE `1ef7cd55…` 17,559,552 bytes. Standalone EXE
`--build-info` reports `version=0.1.26-preview` / `ghost_model=gpt-6-luna` /
`google_oauth_client=builtin` / `google_oauth_client_secret=embedded`;
Authenticode `NotSigned`; signing notes `Unsigned preview` /
`Debug key (preview only)`. Main push CI runs 50304604603 and 50305505554
succeeded including installer OAuth build-info verification. Live installed
cleaned Sync UI/Disconnect-reconnect/built-in sign-in/two-device UI and
installed public-artifact checks remain pending; preview only (no Verified
workflows).

**Revision 51 (2026-12-18, v0.1.26-preview release prep):**
PR #98 merged (`99d3c4d`) with the simplified Sync settings UI. Version bumped
to `0.1.26-preview` (`version_code=126`) across core/desktop/core-ffi/bench/
windows-ime manifests and lockfiles, `desktop/package.json`,
`desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
`verify-version.mjs v0.1.26-preview` PASS; Android native core rebuilt 3 ABIs
and `android/core-artifacts.json` synced (core 0.1.26-preview), core sync PASS;
release notes `docs/release-notes/0.1.26-preview.md` added; post-bump core
189/2 ignored, desktop 154/5 ignored, npm build + 72 tests, Android 29 JVM +
debug APK BUILD SUCCESSFUL, fmt PASS. Preview only (no signing secrets, no
Verified workflows); tag/publish and live cleaned-UI/installed artifact checks
recorded after the release run.

**Revision 50 (2026-12-18, simplified Sync settings UI):**
Removed the Google OAuth client ID/secret override fields, built-in OAuth note,
Connect Google Drive, Upload this device now and Merge from Drive from Sync ->
Advanced. Top-level Sync calls `drive_connect` with blank `clientId`/
`clientSecret`, selecting the built-in `lekhok-sync` client and clearing any
legacy saved override; Advanced retains passphrase, keep-in-memory toggle,
passphrase/DPAPI status, Lock passphrase, Auto-sync while unlocked, shared
folder identity and Disconnect Google Drive (needed to switch Google accounts).
Backend settings keys, Tauri commands, built-in resolver and build-time
`LEKHOK_GOOGLE_CLIENT_ID`/`LEKHOK_GOOGLE_CLIENT_SECRET` overrides remain
unchanged; no secret-handling or sync-data behavior changed. Gate: desktop
154/5 ignored, npm build + 72 tests (static layout/backup/OAuth tests updated),
core 189/2 ignored, mobile 157, predict_bench 640 calls p50 0.1462 / p95 0.2412
ms / mean 0.1374 ms, bench PASS (175 samples p50 0.002 / p95 0.004 / p99 0.009
ms), FFI 12/1+2, Windows IME 23 + release DLL, caret 23/2, Android 29 JVM +
debug APK + privacy/core sync PASS, contrast 174/0/12 review PASS, fmt PASS.
Still open: installed UI click-through of cleaned Sync Advanced, Disconnect/
reconnect account switch, live built-in sign-in/two-device UI and installed
artifact checks; no workflow Verified.

**Revision 49 (2026-12-18, v0.1.25-preview publication):**
PR #96 merged (`7baa0c7`), tag `v0.1.25-preview` pushed, release run
**50297598677** succeeded and published pre-release
https://github.com/rjruet/compilot-release/releases/tag/v0.1.25-preview
(2026-12-18T12:51:12Z); every downloaded asset matched `SHA256SUMS.txt`:
installer `8098e792…` 11,758,940 bytes, portable ZIP `07e9adb6…` 6,026,510
bytes containing `lekhok-desktop.exe` (17,552,896 bytes), APK `ddad0243…`
20,099,675 bytes, standalone EXE `ce1e17e5…` 17,552,896 bytes. Standalone EXE
`--build-info` reports `version=0.1.25-preview` / `ghost_model=gpt-6-luna` /
`google_oauth_client=builtin` / `google_oauth_client_secret=embedded`;
Authenticode `NotSigned`; signing notes `Unsigned preview` /
`Debug key (preview only)`. Live built-in Google sign-in/own-Gmail folder/
two-device/conflict/wrong-passphrase UI, installed public-artifact and
clean-profile checks remain pending; preview only (no Verified workflows).

**Revision 48 (2026-12-18, v0.1.25-preview release prep):**
PR #95 merged (`adb413d`) with the built-in Google OAuth desktop client
defaults for Sync. Version bumped to `0.1.25-preview`
(`version_code=125`) across core/desktop/core-ffi/bench/windows-ime manifests
and lockfiles, `desktop/package.json`,
`desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
`verify-version.mjs v0.1.25-preview` PASS; Android native core rebuilt 3 ABIs
and `android/core-artifacts.json` synced (core 0.1.25-preview), core sync PASS;
release notes `docs/release-notes/0.1.25-preview.md` added; post-bump core
189/2 ignored, desktop 154/5 ignored, npm build + 72 tests, Android 29 JVM +
debug APK BUILD SUCCESSFUL, fmt PASS; main push CI run 50296531018 succeeded
including main installer build-info verification of real embedded OAuth
defaults. Preview only (no signing secrets, no Verified workflows); tag/publish
and live built-in OAuth/installed artifact checks recorded after the release
run.

**Revision 47 (2026-12-18, built-in Google OAuth desktop client defaults for Sync):**
Sync Advanced fields are now optional overrides: blank client ID/secret use
the public `lekhok-sync` Google OAuth desktop client ID
(`DEFAULT_GOOGLE_CLIENT_ID`) and a build-time client secret injected from the
repository secret `LEKHOK_GOOGLE_CLIENT_SECRET` (with
`LEKHOK_GOOGLE_CLIENT_ID` override support). `build.rs` emits
`cargo:rerun-if-env-changed` and writes a generated `OUT_DIR` source file
without printing the secret; CI desktop tests, main installer and release
Windows builds receive the repo variable/secret, and main/release `--build-info`
checks fail if `google_oauth_client=builtin` or
`google_oauth_client_secret=embedded` is missing. `backup.rs` binds any
user-supplied secret in Credential Manager to its client ID only after a
successful sign-in, never pairs a custom client with the built-in secret, and
keeps built-in secrets out of settings, Credential Manager, backups, sync and
logs. Blank-field UI launches the browser sign-in with the built-in client so
each user signs in with their own Gmail/Google account into their own
`app.lekhok.desktop/lekhok-sync.lekbackup`; Sync opens and focuses the
passphrase field when confirmation/Sync/Merge needs one. Gate: desktop
154/5 ignored (+4), npm build + 72 tests (+4 static
`builtin-google-oauth.test.mjs`), core 189/2 ignored, mobile 157,
predict_bench 640 calls p50 0.1436 / p95 0.1774 ms, bench PASS (175 samples,
p50 0.002 / p95 0.004 / p99 0.008 ms), FFI 12/1+2, Windows IME 23 + release
DLL, caret 23/2, Android 29 JVM + debug APK + privacy/core sync PASS,
contrast 174/0/12 review PASS, fmt PASS. Local debug `--build-info` with an
injected non-real build secret reported builtin/embedded without values. Still
open: live published-preview Google sign-in/consent with the real injected
release secret, own-Gmail folder inspection, two-device merge/conflict,
wrong-passphrase UI, installed artifact and clean-profile checks; no workflow
Verified.

**Revision 46 (2026-12-18, v0.1.24-preview publication):**
PR #93 merged (`fab2ad6`), tag `v0.1.24-preview` pushed, release run
**50283364845** succeeded and published pre-release
https://github.com/rjruet/compilot-release/releases/tag/v0.1.24-preview
(2026-12-18T11:18:24Z); all downloaded assets matched `SHA256SUMS.txt`
(installer `ec83d3ad…` 11,735,612 bytes, portable ZIP `0fba312a…` 5,992,809
bytes containing `lekhok-desktop.exe`, APK `c3f789b2…` 20,099,675 bytes,
standalone EXE `ca5f3c91…` 17,502,720 bytes; `--build-info`
`0.1.24-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` /
`Debug key (preview only)`). Live OAuth/shared-folder/two-device/conflict UI,
installed public-artifact and clean-profile checks remain pending; preview only
(no Verified workflows).

**Revision 45 (2026-12-18, v0.1.24-preview release prep):**
PR #92 merged (`f2fa3a9`) with the Phase 4 shared per-account
`app.lekhok.desktop` Drive sync and Sync/Backup UI slice. Version bumped to
`0.1.24-preview` (`version_code=124`) across core/desktop/core-ffi/bench/
windows-ime manifests and lockfiles, `desktop/package.json`,
`desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
`verify-version.mjs v0.1.24-preview` PASS; Android native core rebuilt 3 ABIs
and `android/core-artifacts.json` synced (core 0.1.24-preview), sync PASS;
release notes `docs/release-notes/0.1.24-preview.md` added; post-bump core
189/2 ignored, desktop 150/5 ignored, npm build + 68 tests, Android 29 JVM +
debug APK BUILD SUCCESSFUL. Preview only (no signing secrets, no Verified
workflows); tag/publish recorded after the release run.

**Revision 44 (2026-12-18, Phase 4 shared app.lekhok.desktop Drive sync and Sync/Backup UI):**
Desktop Drive sync now uses the visible least-privilege `drive.file` scope and
one `app.lekhok.desktop` folder per Google account containing one shared
encrypted `lekhok-sync.lekbackup` snapshot; no per-device folders or files, all
devices on that Google account auto-merge, update and modify the same data,
while another Google account has its own separate folder. Folder/account/file
ownership is verified before sync, each device confirms the shared folder, and
a changed account/file/folder fails closed. Portable data includes portable
settings, app permissions/styles, learned profile, non-secret AI endpoint config
and dictionary metadata; API keys, OAuth tokens, logs, machine-local settings
and pack/model binaries are excluded. Merge uses HLC per-field/per-app LWW with
tombstones, additive dictionary metadata, deterministic learned-data merge, and
Drive `If-Match` ETag conflict retry (3 attempts). Sync and Backup are separate
Settings pages matching the requested screenshots (Google Drive row + Sync +
Google API Disclosure + explanation + folder confirmation; Manual backup/Data
backup/Backup, Restore/Data restore/Restore, storage warning); local manual
backup payload includes AI config/dictionary metadata and stays compatible with
Phase 2 backups. Legacy hidden appdata backup is staged once and merged.
Gate: desktop 150/5 ignored (+10), npm build + 68 tests (+6), core 189/2
ignored, mobile 157, predict_bench 640 calls p50 0.1459 / p95 0.2101 ms, bench
PASS, FFI 12/1+2, Windows IME 23 + release DLL, caret 23/2, Android 29 JVM +
debug APK + privacy/core sync PASS, contrast 174/0/12 review PASS, fmt PASS.
Still open: live OAuth/visible-folder/two-device/ETag conflict/wrong-passphrase
UI checks, installed artifact check, Android parity; no workflow Verified.

**Revision 43 (2026-12-18, v0.1.23-preview publication):**
PR #90 merged (`c173ea3`), tag `v0.1.23-preview` pushed, release run
**50265608928** succeeded and published pre-release
https://github.com/rjruet/compilot-release/releases/tag/v0.1.23-preview
(2026-12-18T09:30:31Z); all downloaded assets matched `SHA256SUMS.txt`
(installer `914f8cb1…` 11,619,944 bytes, portable ZIP `1ba25e5b…` 5,815,385
bytes containing `lekhok-desktop.exe`, APK `8f2e0444…` 20,099,675 bytes,
standalone EXE `4799cae4…` 16,928,768 bytes; `--build-info`
`0.1.23-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` /
`Debug key (preview only)`). Live issue-report UI, installed public-artifact
and clean-profile checks remain pending; preview only (no Verified workflows).

**Revision 42 (2026-12-18, v0.1.23-preview release prep):**
PR #89 merged (`0112b07`) with the Phase 3 opt-in metadata-only GitHub issue
reporting slice. Version bumped to `0.1.23-preview` (`version_code=123`) across
core/desktop/core-ffi/bench/windows-ime manifests and lockfiles,
`desktop/package.json`, `desktop/src-tauri/tauri.conf.json` and
`android/app/build.gradle.kts`; `verify-version.mjs v0.1.23-preview` PASS;
Android native core rebuilt 3 ABIs and `android/core-artifacts.json` synced
(core 0.1.23-preview), sync PASS; release notes
`docs/release-notes/0.1.23-preview.md` added; post-bump core 189/2 ignored,
desktop 140/5 ignored, npm build + 62 tests, Android 29 JVM + debug APK BUILD
SUCCESSFUL. Preview only (no signing secrets, no Verified workflows);
tag/publish recorded after the release run.

**Revision 41 (2026-12-18, opt-in metadata-only GitHub issue reporting):**
Phase 3 additive slice implemented on top of v0.1.22-preview without removing
settings, shortcuts, themes, dictionary, backup or release behavior. New
`desktop/src-tauri/src/issue_report.rs` builds a local metadata-only report
from app version, OS/architecture, build profile, six boolean feature flags and
the newest five deduplicated error metadata entries (in-memory + persisted
`lekhok-diagnostics.jsonl` ring). Issue text is scrubbed (control characters,
URLs, emails, Windows/POSIX paths, long tokens/keys and 13+ digit runs ->
`[redacted-*]`), identifiers are restricted, and title/body/URL sizes are
bounded. `issue_report_preview` returns title, body, counts, fixed destination
`https://github.com/rjruet/compilot/issues/new` and a SHA-256 fingerprint;
Settings -> Issues shows the complete preview and requires an explicit consent
checkbox. `issue_report_open(fingerprint, confirmed)` rejects unconfirmed or
changed reports, then opens the prefilled issue composer in the default browser
via the HTTPS-only `backup::open_external_url` helper. Nothing is posted or sent
by Lekhok; the writer presses **Submit new issue** on GitHub. No HTTP client,
token or telemetry is added to `issue_report.rs`; no network call runs on
startup, a timer or the typing path. Gate: desktop 140/5 ignored (+6 issue
report scrubber/bounds/fingerprint/UTC tests), npm build + 62 tests (+3 static
tests in `phase3-issue-report.test.mjs`), core 189/2 ignored, mobile 157,
predict_bench 640 calls p50 0.1457 / p95 0.2248 ms, bench PASS, FFI 12/1+2,
Windows IME 23 + release DLL, caret 23/2, Android 29 JVM + debug APK + privacy
and core sync PASS, contrast 174 pairs/0 fail/12 review PASS, fmt PASS. Still
open: live UI preview/confirm/open prefilled GitHub issue and cancel/no-submit
check, installed artifact check, Android reporting parity; no workflow Verified.

**Revision 40 (2026-12-18, v0.1.22-preview publication):**
PR #87 merged (`0a935e1`), tag `v0.1.22-preview` pushed, release run
**50259433103** succeeded and published pre-release
https://github.com/rjruet/compilot-release/releases/tag/v0.1.22-preview
(2026-12-18T08:51:23Z); all downloaded assets matched `SHA256SUMS.txt`
(installer `1ac4f59f…` 11,589,325 bytes, portable ZIP `7f21ebb9…` 5,773,032
bytes containing `lekhok-desktop.exe`, APK `163854da…` 20,099,675 bytes,
standalone EXE `86a70027…` 16,812,544 bytes; `--build-info`
`0.1.22-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` /
`Debug key (preview only)`). Live Google OAuth/Drive, DPAPI-migration,
installed public-artifact and clean-profile checks remain pending; preview
only (no Verified workflows).

**Revision 39 (2026-12-18, v0.1.22-preview release prep):**
PR #86 merged (`8524223`) with the Phase 2 DPAPI/encrypted-backup slice.
Version bumped to `0.1.22-preview` (`version_code=122`) across core/desktop/
core-ffi/bench/windows-ime manifests and lockfiles, `desktop/package.json`,
`desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
`verify-version.mjs v0.1.22-preview` PASS; Android native core rebuilt 3 ABIs
and `android/core-artifacts.json` synced (core 0.1.22-preview), sync PASS;
release notes `docs/release-notes/0.1.22-preview.md` added; post-bump core
189/2 ignored, desktop 134/5 ignored, npm build + 59 tests, Android 29 JVM +
debug APK BUILD SUCCESSFUL. Preview only (no signing secrets, no Verified
workflows); tag/publish recorded after the release run.

**Revision 38 (2026-12-18, DPAPI profile protection and encrypted Google Drive backup/sync):**
Phase 2 additive backup slice implemented on top of v0.1.21-preview without
removing settings, shortcuts, themes, dictionary behavior or releases. Core
gained a pluggable `ProfileCipher` used by `Engine::with_profile_cipher`
(atomic encrypted writes, plaintext migration, refusal to overwrite an
unreadable encrypted profile). Desktop wires `DpapiProfileCipher`
(`CryptProtectData`/`CryptUnprotectData`, `LEKHOKENC1` header) so
`lekhok-profile.json` is DPAPI-encrypted at rest. New `backup.rs` adds
Argon2id (19 MiB, t=2, p=1) + AES-256-GCM passphrase envelopes with a
schema-1 `BackupPayload` (learned profile + whitelisted non-secret settings),
conservative merge (forgotten words win, max counts), local `.lekbackup`
export/import, and explicit opt-in Google Drive OAuth via Authorization Code +
PKCE/S256 loopback with `drive.appdata` scope, refresh token and optional
client secret in Windows Credential Manager, bounded upload/download to hidden
`appDataFolder/lekhok-profile.lekbackup`, disconnect/revoke, and a 60 s opt-in
auto-sync loop that runs only while enabled, connected and the passphrase is
kept in memory. Settings -> Backup & Sync exposes DPAPI/Drive/passphrase
status, passphrase keep-until-quit and lock, export/import, connect/disconnect,
backup/restore now, and auto-sync; the passphrase is never saved. No AI key,
token, proxy password, current field text or telemetry is included; no network
call runs on the typing path. Android native core artifacts rebuilt for 3 ABIs
and synced. Gate: core 189/2 ignored (157 no-default-features), desktop 134/5
ignored, npm build + 59 tests, contrast 174 pairs/0 fail/12 review PASS,
predict_bench p50 0.1478 / p95 0.2266 ms, bench PASS, FFI 12/1+2, Windows IME
23 + release DLL, caret 23/2, Android 29 JVM + debug APK + privacy/core sync
PASS, fmt PASS. Still open: live Google OAuth/Drive backup/restore UI check,
real-profile DPAPI migration UI check, installed artifact check, Android
at-rest encryption and Key rotation; central opt-in issue reporting remains
Phase 3; no workflow Verified.

**Revision 37 (2026-12-18, v0.1.21-preview publication):**
PR #84 merged (`8048190`), tag `v0.1.21-preview` pushed, release run
**50248726837** succeeded and published pre-release
https://github.com/rjruet/compilot-release/releases/tag/v0.1.21-preview
(2026-12-18T07:36:40Z); all downloaded assets matched `SHA256SUMS.txt`
(installer `b233187e…` 11,498,534 bytes, portable ZIP `5180b094…` 5,529,215
bytes containing `lekhok-desktop.exe`, APK `0bc35540…` 20,099,675 bytes,
standalone EXE `1cf42dbb…` 16,118,272 bytes; `--build-info`
`0.1.21-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` /
`Debug key (preview only)`). Live named-app UI, installed public-artifact and
clean-profile checks remain pending; preview only (no Verified workflows).

**Revision 36 (2026-12-18, v0.1.21-preview release prep):**
PR #83 merged (`2d70e08`) with the Phase 1 slice. Version bumped to
`0.1.21-preview` (`version_code=121`) across core/desktop/core-ffi/bench/
windows-ime manifests and lockfiles, `desktop/package.json`,
`desktop/src-tauri/tauri.conf.json` and `android/app/build.gradle.kts`;
`verify-version.mjs v0.1.21-preview` PASS; Android native core rebuilt 3 ABIs
and `android/core-artifacts.json` synced (core 0.1.21-preview), sync PASS;
release notes `docs/release-notes/0.1.21-preview.md` added. Preview only (no
signing secrets, no Verified workflows); tag/publish recorded after release
run.

**Revision 35 (2026-12-18, Phase 1 stability, external meanings, typo pipeline, autostart, themes and swatches):**
Phase 1 additive enhancement slice implemented without removing existing settings,
shortcuts, themes, dictionary profiles or releases. Shared surface resolver now
falls back to the foreground UIA root, records metadata-only icon hidden reasons
and transition counts, keeps 900 ms icon grace and 700 ms ghost transient-miss
grace, uses a 2 px placement deadband and avoids hiding/cancelling on a single
transient miss while preserving immediate privacy/sensitive hides. External-app
selection meaning lookup uses `read_meaning_surface()` under existing gates and a
new non-activating `meaning-popup` overlay with **বাংলা অর্থ** before English
gloss, explicit `dictionary_ai_explain` action for local entries without Bengali
lines, and shared `compute_definition()` with editor lookup. Typo corrections use
one shared pipeline for editor and external checks, with `dictionary_typo_offer`
for automatic external ghost offers; explicit pack install/download auto-enables
both dictionary meanings and typo suggestions. Windows autostart uses a quoted
HKCU Run command with read-back verification, StartupApproved detection/repair,
`desktop_startup_status`/`desktop_repair_startup`, and a status/Repair UI; tray
adds Settings, Show details and Pause/Resume while keeping existing actions.
Added Midnight, Emerald and Sunrise themes (existing themes unchanged) and an
accessible color-circle ghost swatch dropdown preserving stored values.
Metadata-only persisted issue ring added (`lekhok-diagnostics.jsonl`, 200 max).
Gate: desktop 121/5 ignored (+1), npm 53 (+8), contrast 174 pairs/0 fail/12
review PASS; core 187/2 ignored, mobile 155, predict_bench p50 0.1480 / p95
0.2858 ms, bench PASS, FFI 12/1+2, IME 23 + release DLL, caret 23/2, Android 29
JVM + debug APK + privacy/core sync PASS, fmt PASS. Still open: live named-app UI
verification (WhatsApp/Chrome meaning/icon stability, autostart/tray, theme and
swatch visuals), installed artifact check, and no workflow Verified. Google
Drive backup/sync and central opt-in issue reporting remain Phase 2/3.

**Revision 34 (2026-12-17, v0.1.20-preview release prep and publication):**
PR #80 merged (`75e0e82`) with the meaning shortcut fixes, Learned Data menu
and Developer card slice. Version bumped to `0.1.20-preview`
(`version_code=120`) across core/desktop/core-ffi/bench/windows-ime manifests
and lockfiles, `desktop/package.json`, `desktop/src-tauri/tauri.conf.json` and
`android/app/build.gradle.kts`; Android native core rebuilt 3 ABIs and
`android/core-artifacts.json` synced; release notes
`docs/release-notes/0.1.20-preview.md` added. PR #81 merged (`007a2cf`), tag
`v0.1.20-preview` pushed, release run **49879477375** succeeded and published
pre-release
https://github.com/rjruet/compilot-release/releases/tag/v0.1.20-preview
(2026-12-16T19:08:04Z); all downloaded assets matched `SHA256SUMS.txt`
(installer `af34bba8…` 11,456,263 bytes, portable ZIP `18763fd9…` 5,457,130
bytes containing `lekhok-desktop.exe`, APK `eb3a8ae7…` 20,099,675 bytes,
standalone EXE `c71499c5…` 15,859,200 bytes; `--build-info`
`0.1.20-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` /
`Debug key (preview only)`). Installed public-artifact UI/clean-profile and
live named-app UI checks remain pending; preview only (unsigned/debug, no
Verified workflows).

**Revision 33 (2026-12-17, meaning shortcut fixes, Learned Data menu and Developer card):**
PR #80 merged as `75e0e82`; release prep bumped the tree to `0.1.20-preview`
(`version_code=120`) with Android 3-ABI core rebuilt/synced and release notes
`docs/release-notes/0.1.20-preview.md` added.
Settings -> Keyboard shortcuts now exposes a configurable **Meaning lookup
shortcut** row (default ``Ctrl+Shift+` ``, recording, Reset, hint) persisted as
`DesktopSettings.meaning_shortcut` with migration and collision handling
against active language/layout/suggest-now and fixed global shortcuts;
registration failures report metadata-only warnings at startup/Save instead of
being ignored. Meaning lookup stays local dictionary first with AI fallback only
on a local miss when meanings are enabled, AI is configured and the field is
not incognito/sensitive/secret/URL/email; editor selection/caret popup adds a
shortcut-event debounce and open-input guard so the hotkey echo cannot close it,
Settings reloads saved state on open, and explicit pack install/download now
turns Offline dictionary meanings on while typo suggestions stay off by
default. New **Settings -> Learned Data** (17th sidebar item/panel) provides
search, Words/Phrases/Corrections tabs, profile path/size, bounded snapshot
(`learned_data_snapshot`), inline edit/save/cancel, single Remove, Forget
(never relearn), row selection with Select all shown / Remove selected, and
Clear words/phrases/corrections/all confirmations. Core `Predictor`/`Engine`
update/remove/clear methods validate single tokens/phrases/correction pairs and
sensitive-looking text, clean buckets/n-grams/phrases, persist atomically,
refresh assist and preserve settings/apps/packs/AI key; profile remains
plaintext JSON. **Settings -> About** now has a Developer card (Md. Rabiul Alam,
Software Engineer at Islami Bank Bangladesh PLC, Bangladesh; creator of Lekhok
and BirdsEye) with visible fixed HTTPS website/GitHub/LinkedIn links opened only
by an explicit click through `open_developer_link` (unknown targets rejected).
Gate: desktop 120/5 ignored (+3), npm build + 45 tests (+3), core 187/2 ignored
(+5; 155 no-default-features), `predict_bench` 640 calls p50 0.3291 ms / p95
1.0000 ms, bench PASS (175 samples, p50 0.002 / p95 0.005 / p99 0.012 ms; typos
and grammar 100%, LID 99.1%), langpacks PASS 100%, ablation PASS 0.0, FFI 12/
1+2, IME 23 + release DLL, caret 23/2, Android JVM 29 + debug APK +
3-ABI core rebuild/sync + privacy PASS, fmt PASS. Still open: live named-app UI
validation of the shortcut/panels/links (no workflow Verified), external-app
selection popup remains an info notice and is explicitly documented as
unsupported, plaintext profile encryption, installed public-artifact check,
>=500 EN/BN typo benchmark and Android instrumented rerun.

**Revision 32 (2026-12-16, v0.1.19-preview release prep and publication):**
PR #77 merged (`c9702cc`) with the Offline Dictionary online pack catalog and
verified download slice. Version bumped to `0.1.19-preview`
(`version_code=119`) across core/desktop/Android manifests, lockfiles and
Android/desktop config; Android native core rebuilt 3 ABIs and
`android/core-artifacts.json` synced; release notes
`docs/release-notes/0.1.19-preview.md` added. PR #78 merged (`482e423`), tag
`v0.1.19-preview` pushed, release run **49862637589** succeeded and published
pre-release
https://github.com/rjruet/compilot-release/releases/tag/v0.1.19-preview; all
downloaded assets matched `SHA256SUMS.txt` (installer `b5b02ea1…` 11,425,191
bytes, portable ZIP `ae3792fb…` 5,430,532 bytes, APK `b9e05c28…` 20,099,671
bytes, standalone EXE `5ed8266d…` 15,742,464 bytes; `--build-info`
`0.1.19-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` /
`Debug key (preview only)`). Installed public-artifact UI/clean-profile checks
remain pending; preview only (unsigned/debug, no Verified workflows).

**Revision 31 (2026-12-16, Offline Dictionary online pack catalog and verified download):**
The Settings → Offline Dictionary panel now shows an **Available packs to
download** list backed by `dictionary_catalog`, starting with
`lekhok-open-bn-en` 2026.12.16 (English ↔ Bengali, 79,993 entries, 398,000
valid forms, 20,664,261 bytes, license/attribution/sources/pinned SHA-256).
Users click **Download & install** (or Download update), see progress and an
Installed badge, open the static **Release page**, or use Refresh; manual
Install from file remains. New `dictionary_download_install` downloads only
the fixed pinned HTTPS URL via the proxy-aware agent with single-flight guard,
180 s timeout, 64 MB cap, progress events, exact size + SHA-256 verification,
temp cleanup, manifest id/version match and atomic install.
`dictionary_open_release` opens only the catalog release URL. Catalog/download
are explicit UI actions, never on the editor typing path; both offline toggles
remain off by default. Gate: desktop 117/5 ignored (+2 catalog tests), npm
build + 42 tests (+1 catalog UI test), core 184/2 ignored (+152 no-default),
bench PASS p95 0.005 ms, FFI 12/1+2, IME 23 + release DLL, caret 23/2,
Android JVM 29, debug APK, privacy/core-sync/fmt PASS. Still open: installed
and live named-app UI click/download check not run; ≥500 EN/BN typo benchmark
and external-app meaning popup pending; no workflow Verified.

**Revision 30 (2026-12-16, v0.1.18-preview release prep and publication):**
PR #74 merged (`3962479`) with the open EN↔BN dictionary pack builder/core
fixes. Version bumped to `0.1.18-preview` (`version_code=118`) across
core/desktop/Android manifests, lockfiles and Android/desktop config; Android
native core rebuilt 3 ABIs and `android/core-artifacts.json` synced; release
notes `docs/release-notes/0.1.18-preview.md` added. PR #75 merged (`84472c1`),
tag `v0.1.18-preview` pushed, release run **49855027120** succeeded and
published pre-release
https://github.com/rjruet/compilot-release/releases/tag/v0.1.18-preview; all
downloaded assets matched `SHA256SUMS.txt` (installer `39468daa…` 11,416,124
bytes, portable ZIP `ec4ba30e…` 5,419,389 bytes, APK `a4dca9e6…` 20,099,671
bytes, standalone EXE `44bb11ed…` 15,732,224 bytes; `--build-info`
`0.1.18-preview`/`gpt-6-luna`, `NotSigned`; signing notes `Unsigned preview` /
`Debug key (preview only)`). Installed public-artifact UI/clean-profile checks
remain pending; preview only (unsigned/debug, no Verified workflows).

**Revision 29 (2026-12-16, open offline EN↔BN dictionary pack built, verified and published):**
The open dictionary data gap is now closed at pack level: `scripts/build-open-dictionary-pack.mjs`
builds a real, deterministic, SHA-256-pinned pack `lekhok-open-bn-en` version
`2026.12.16` from English Wiktionary's Bengali and English extracts via
kaikki.org (CC BY-SA 4.0 / GFDL), `bn-en-dictionary` 1.0.2 (CC BY-SA 3.0), CC0
Wikidata interwiki pairs (`wikidict-en`), AOSP LatinIME English word list
(Apache-2.0), and wmkeyboard-data's Bengali word list (public domain), Leipzig
frequency counts (CC BY 4.0) and Romanized Bangla guards (CC BY 4.0). The pack
has 79,993 entries (40,748 bn / 39,245 en), 398,000 valid forms, 40,000
frequency rows and is 20,664,261 bytes (`SHA-256
e58f204c7510c8bc7019420fb998e32f898a814ad642f8f9b525765b32424cfe`); it is
published as pre-release
https://github.com/rjruet/compilot-release/releases/tag/dictionary-2026.12.16
(assets verified against `SHA256SUMS.txt`; tag not `v*` so the app updater
ignores it). `build-dictionary-pack.mjs` now accepts documented compound open
licenses (incl. Apache-2.0). The real pack exposed and fixed two core defects:
quadratic length-bucket construction (74,480 ms → 517 ms for 446k valid
words) and over-broad dictionary typo candidates; candidates now keep the
first character, require a frequency rank, and never target unranked guard
words (Banglish is not rewritten). Gate: core 184/2 ignored (+152
no-default), desktop 115/5 ignored, npm 41, FFI 12/1+2, IME 23, caret 23/2,
bench PASS p95 0.015 ms, fmt/privacy PASS; Android 3-ABI core rebuilt + sync
PASS, JVM 29 passed, debug APK BUILD SUCCESSFUL. Still open: pack not bundled
or installed by default (user downloads/installs it in Settings → Offline
Dictionary), no BN→BN definitions, ≥500 EN/BN typo/false-correction benchmark
not added, installed/live named-app UI checks not run, external-app meaning
popup pending, Android instrumented device test not rerun; **no workflow
Verified**.

**Revision 27 (2026-12-16, structured settings sidebar and global search, frontend-only):**
The desktop Settings dialog is rearranged as a two-pane UI: a 248 px left
sidebar with a global search bar and fifteen ordered navigation sections
(Appearance, Ghost appearance, Writing language, Keyboard shortcuts, Startup &
window, Lekhok AI settings, Local AI Model, Cloud AI Model and BYOK, Network &
Proxy, Apps accession permission, Update, Ghost activity & diagnostics, Issues,
About, Help), plus a scrollable right pane showing one panel at a time.
Existing controls were moved without changing their IDs, behavior or any Rust
backend code (`desktop/src-tauri/**` untouched). Search indexes panel titles,
descriptions, control labels/helper text/options and aria metadata, renders
grouped highlighted results, navigates/scrolls/highlights the matched control,
and supports Ctrl+F focus plus Esc clear-then-close. Tests: npm build PASS,
npm tests 25 passed, desktop cargo tests 114/5 ignored. Live visual verification
of the new layout remains pending; no workflow Verified.

**Revision 26 (2026-12-16, v4 correction/UX slice, branch `feat/windows-ai-errors-popup-inline`, commit `56e3073`):**
Shared core adds learned correction memory (`corrections`), recency clocks
(`recency`), bounded profile pruning and `inline_corrections` span results.
Editor/Write-anywhere punctuation+space parity, structured AI empty-response
errors with one larger-budget retry, stable caret popup keys/visible 8,000-char
limit/read-only selection-only surfaces, eight-action picker (Proofread action
and separate Proofread with AI toggle removed), automatic local (180 ms) and
opt-in AI (1300 ms idle) inline bracket chips in the editor, global
`Ctrl+Shift+G/T` checks, and external overlay bracket fix chips replace the old
popup proofread lane. Gates: core 179/2 ignored (+147 no-default-features;
predict_bench p50 0.1449 ms / p95 0.1834 ms), bench PASS (175 samples; p95
0.005 ms; typos/grammar/Bengali 100%, LID 99.1%, next-word 0% post-seed-removal),
desktop 114/5 ignored, caret 23/2 ignored, FFI
12/1 + 2 conformance, IME 23, Android native libs rebuilt all 3 ABIs + sync
PASS + debug APK BUILD SUCCESSFUL + JVM 29 report (UP-TO-DATE), npm build + 20
tests PASS, fmt PASS. Still open: no licensed compact EN/BN lexicon, external
chips are overlay-at-caret rather than per-word geometry, external
`Ctrl+Shift+G/T` is local-only (AI grammar runs on the idle pass), DPAPI
profile encryption pending, `FullCorpusInstrumentedTest` not rerun on device,
no live named-app UI check; committed as `56e3073`, pushed, hosted CI run
49811955023 succeeded; feature PR #67 subsequently merged to main (`d7892bf`)
and release prep bumped the tree to `0.1.16-preview` with rebuilt Android
libraries; public pre-release `v0.1.16-preview` published by release run
49816031946 (all assets matched `SHA256SUMS.txt`; unsigned preview/debug).
**No workflow Verified.**

**Revision 25 (2026-12-16, v0.1.15-preview local-first streaming, proofreading diagnostics and surface fixes):**
Shared-core learned completion now uses two-character prefix buckets,
maintaining O(prefix-bucket) lookup with rebuild on profile replacement and
fallback on raw-map mutation; high-confidence typo pairs and contraction rules
were expanded. Windows Write-anywhere paints local offers on the first observed
line change and learns completed words at trailing-whitespace boundaries while
keeping privacy/accepted-line guards. The overlay now shows source badges and
a visible secondary AI lane: drafting placeholder, streamed continuation, then
ready alternate, without changing local primary/fix chips. A separate opt-in
**Proofread with AI** lane requests corrected text, aligns exact single-token
edits into `AI fix` chips (`OfferOrigin::AiFix`), rejects token-count/no-op/
cross-script/value-field results, and never learns model text. Metadata-only
diagnostics and trace scrubbing remove text/title/URL/key content; Notepad++
Scintilla reads partial line + suffix for span-safe mid-line fixes; Chromium
contenteditables get a 48-node raw-view fallback and WhatsApp Web "Type a
message" classifies as Chat. Android native libraries were rebuilt from the
shared core (bindings unchanged). Gates: core 172/2 ignored (predict_bench p50
0.1438 ms / p95 0.1891 ms), bench PASS (175 samples; p50 0.004 / p95 0.008 /
p99 0.030 ms; typo and grammar 100%, LID 99.1%, Bengali slices 100%), desktop
112/5 ignored, FFI 12/1 + 2 conformance, IME 23 + release DLL, mobile core 143,
Android debug BUILD SUCCESSFUL, Android JVM 29 passed (rerun), instrumented
Kotlin compiled, npm build + 15 tests PASS, core sync/version `0.1.15-preview`/
115 PASS. Still open: no live named-app checks (WhatsApp Web Chrome/Edge,
Notepad++ end/mid-line, Word/Excel, native apps, all-eligible-app matrix); no
licensed general EN/BN lexicon; AI proofreading only single-token aligned fixes
and waits while continuation is busy; local profile plaintext/opt-in learning;
no publisher signing or Verified workflow. **Public release
(v0.1.15-preview, run 49774928768):** published at
https://github.com/rjruet/compilot-release/releases/tag/v0.1.15-preview; every
downloaded asset matched `SHA256SUMS.txt` (installer `a31951d1…` 11,266,617
bytes, portable ZIP `56030ef5…` 5,196,379 bytes, APK `f6809700…` 19,804,759
bytes, standalone EXE `6756e4c2…` 15,049,216 bytes). The standalone EXE
`--build-info` reports `0.1.15-preview` / `gpt-6-luna`, `NotSigned`; portable ZIP
contains that EXE; signing notes `Unsigned preview` / `Debug key (preview
only)`. Installed public UI and clean-profile checks remain pending; no workflow
Verified.

**Revision 24 (2026-12-16, v0.1.14-preview local-first learned ghost + AI alternate):**
Windows Write-anywhere suggestions are now strictly local-first for display:
learned words/word-completions and phrase/next-word continuations paint
immediately from the local profile and stay the primary ghost. Known completion
is probed on short lines once the trailing word prefix has at least two
characters, while AI stays off that short-line path. When AI is enabled it runs
after the configured delay and, if a local suggestion exists, its final result
is appended as a cycle alternate (`merge_ai_offer`/`show_ai_offer`) instead of
overwriting the local primary; streaming partials cannot repaint over a local
continuation or fix chip (`should_paint_ai_partial`). Existing AI alternates are
updated in place, duplicate/stale results are ignored, and AI offers keep
`OfferOrigin::Ai` so model text is not learned as typing. When no local
suggestion exists, AI remains the streaming/fallback ghost as before. Windows
settings copy now explains the routing, cycle alternate, AI model source, and
delay modes. Gates: core 170/2 ignored (predict_bench p50 0.1810 ms / p95
0.3603 ms), bench harness 10 + 1 assistant corpus, bench PASS (175 samples,
p50 0.004 ms / p95 0.009 ms / p99 0.025 ms, language-ID 100%/100%, ablation
0.0), desktop 107/5 ignored, caret 23/2 ignored, FFI 12+2 (1 ignored), IME 23 +
release DLL, mobile 141, Android debug BUILD SUCCESSFUL, JVM 29 passed (rerun),
instrumented compile, web build + 11 npm tests PASS, fmt/sync/version
`0.1.14-preview`/114. Scope is Windows desktop only; Android, TSF, FFI and
updater runtime code unchanged (`android/core-artifacts.json` version-only
fingerprint). No installed/named-app live UI acceptance was run: learned
primary + AI alternate cycling, two-character learned completion, icon timing,
and previously open popup/update/Word/Excel/clean-profile/Android device checks
remain pending. Public release is recorded below; no workflow Verified.

**Public release (v0.1.14-preview, run 49759233639):** published at
https://github.com/rjruet/compilot-release/releases/tag/v0.1.14-preview. Every
downloaded asset matched `SHA256SUMS.txt`: installer `75df1409…` (11,232,436
bytes), portable ZIP `30543567…` (5,169,838 bytes), APK `e762f375…`
(19,722,839 bytes), standalone EXE `80f30550…` (15,002,112 bytes), with signing
notes `Unsigned preview` / `Debug key (preview only)`. The standalone EXE is
`NotSigned` and `--build-info` reports `version=0.1.14-preview` /
`ghost_model=gpt-6-luna`; the portable ZIP contains that standalone EXE.
Installed public UI and clean-profile checks remain pending; no workflow is
Verified.

**Revision 23 (2026-12-16, v0.1.13-preview stable whole-field popup):** the
caret action popup now stays pinned while visible: the icon loop ignores
transient UIA misses, own-panel focus and stale surfaces, closes only on
toggle/Esc/key dismissal, foreground target loss or explicit
sensitive/password/site-blocked refusal, and the opening `Ctrl+Shift+Space`
chord is armed only after the keys release so auto-repeat cannot close it.
With no selection, Run reads the complete focused field up to 8,000 characters
(over-limit fields open with a disabled Run and clear message, never truncated),
sends the whole field or merges the whole-field continuation, previews the
generated text with an animated working orb/wave bars and accented result card,
and enables Apply; Apply re-validates app/target/foreground and exact field text
before and after hiding the panel and replaces the whole field through UIA
document-range selection, Scintilla `SCI_SETSEL` or ValuePattern `SetValue`
(verified, no blanket Ctrl+A). Selections keep selection-only scope. Stale,
unreadable or sensitive targets write nothing; a whole-field acceptance keeps
the app out of incremental learning for the guard window. The native caret icon
now animates its three busy dots on a 90 ms timer for automatic ghosts, forced
shortcuts and popup Run, with reference-counted overlapping AI requests.
Gates: core 170/2 ignored (predict_bench p50 0.2005 ms / p95 0.4235 ms), bench
harness 10 + 1 assistant corpus, bench PASS (175 samples, p50 0.005 ms / p95
0.019 ms / p99 0.050 ms, language-ID 100%/100%, ablation 0.0), desktop
104/5 ignored, caret 23/2 ignored, FFI 12+2 (1 ignored), IME 23 + release DLL,
mobile 141, Android debug BUILD SUCCESSFUL, JVM 29 passed (rerun), instrumented
compile, web build + 11 npm tests PASS, fmt/sync/version `0.1.13-preview`/113.
Headless Chromium at 368×436 showed no horizontal overflow, panel 352×420,
Apply enabled/primary after result and too-long Run disabled with explanation.
No installed/named-app live UI acceptance was run: real-app popup stability,
whole-field Apply, selection Apply/Copy, animated icon, Word/Excel,
clean-profile install and five-device Android run remain pending; Scintilla
keeps its existing end-of-line eligibility rule and fields over 8,000 chars
require a shorter selection.

**Public release (v0.1.13-preview, run 49739670651):** published at
https://github.com/rjruet/compilot-release/releases/tag/v0.1.13-preview. Every
downloaded asset matched `SHA256SUMS.txt`: installer `c76382e2…` (11,230,980
bytes), portable ZIP `f054352e…` (5,177,923 bytes), APK `2a6b3e1c…`
(19,722,839 bytes), standalone EXE `09c3e1c9…` (15,031,808 bytes), with signing
notes `Unsigned preview` / `Debug key (preview only)`. The standalone EXE is
`NotSigned` and `--build-info` reports `version=0.1.13-preview` /
`ghost_model=gpt-6-luna`; the portable ZIP contains that standalone EXE.
Installed public UI and clean-profile checks remain pending; no workflow is
Verified.

**Revision 22 (2026-12-15, v0.1.12-preview caret/theme fix):** Tab accept now
lands the caret at the end of the line: the desktop editor focuses before
placing the caret and scrolls to the accepted text; the OS-wide assist path
verifies through UIA after a line-end accept and sends End once only when it
positively sees the inserted text sitting after an unmoved caret (never
changing text; same check after line-end caret-menu Apply). The caret popup now
follows the saved desktop `dark`/`light`/`colorful` theme through show payload
and context fallback, and was rebuilt as a fixed 368×436 solid-surface card
with branded header, action description, 2-column 9-action picker, persistent
preview states, empty-field-only clipboard option, equal Run/Apply/Copy buttons
with filled primary, status colors, focus-visible rings and reduced motion.
Gates: core 170/2 ignored (predict_bench p95 0.373 ms), desktop 101/5, caret
22/2, FFI 12+2 (1 ignored), IME 23, mobile 141, bench PASS (p95 0.009 ms;
langpacks 100%, ablation 0.0), web build + 10 npm tests PASS, fmt PASS, Android
debug BUILD SUCCESSFUL, JVM 29 passed, instrumented compile, core sync PASS
(version-only fingerprint; `.so` hashes and bindings unchanged), version
`0.1.12-preview`/112. Headless Chrome rendered the popup at 368×436 in all
three themes with no horizontal overflow and all nine actions visible.

**Updates and automatic notice (v0.1.12-preview):** Settings → Updates now has
**Update now** (manual) and **Auto-update: Off/On** (opt-in automatic download
and install). A background updater reads the public release Atom feed
(`releases.atom`, avoiding anonymous GitHub API quota), never sends user text,
checks shortly after launch and every six hours, and shows one non-activating
notice per newer version; the notice's Update button opens Settings → Updates.
Download uses the trusted GitHub release URL for the standalone
`lekhok-desktop.exe`, enforces size bounds and requires an exact SHA-256 match
from `SHA256SUMS.txt`; stable installs are never offered previews, development
builds disable installation, and a hidden PowerShell helper replaces the exe
after exit and restarts with `--updated`. Preview updates are unsigned and the
signing note is shown. Unit tests cover version/tag ordering, checksum parsing,
Atom extraction, selection and quoting; the ignored live probes passed locally
(feed parse; downloaded public standalone EXE 14,824,448 bytes and matched
SHA-256 in 2.9 s). A running process on a shared IP must not use the GitHub
API for updates because anonymous quota is 60/h (observed 403); the Atom feed
avoids that. No installed/named-app live UI acceptance was run: Tab-accept
caret placement in the editor and Chrome/WhatsApp Desktop/OpenCode, the themed
popup in a running installed app, and the end-to-end installed update/restart
flow remain pending; Word/Excel untested; no workflow Verified.

**Public release (v0.1.12-preview, run 49451561958):** published at
https://github.com/rjruet/compilot-release/releases/tag/v0.1.12-preview. Every
downloaded asset matched `SHA256SUMS.txt`: installer `d3b90d08…` (11,222,436
bytes), portable ZIP `b42475ce…` (5,142,459 bytes), APK `0b340af0…`
(19,722,839 bytes), standalone EXE `cc2cd7d3…` (14,920,192 bytes), with signing
notes `Unsigned preview` / `Debug key (preview only)`. The standalone EXE is
`NotSigned` and `--build-info` reports `version=0.1.12-preview` /
`ghost_model=gpt-6-luna`; the portable ZIP contains that standalone EXE. Both
live updater probes passed again against the published v0.1.12-preview feed and
asset (3.3 s combined). Installed public UI and clean-profile checks remain
pending; no workflow is Verified.

**Revision 21 (2026-12-15, v0.1.11-preview desktop slice):** the caret popup is
now a preview-and-commit surface instead of painting a ghost: one custom action
picker offers Neutral/Friendly/Professional/Concise/Extend/Rephrase/Proofread/
Summarize/Expand without closing the panel; **Run** shows the result in the
popup, **Apply** commits that exact preview after re-checking app/field/line/
suffix/selection (stale targets refused) and suspending the temporary hook,
and **Copy** copies the preview; Copy is primary for mouse/selection focus and
Apply for keyboard/caret focus. Real text selections are captured only on menu
open/click (background icon loop stays metadata-only) and drive Summarize/
Expand/Rephrase/Proofread/tone rewrites, falling back to the current line.
Local correction offers are retained and a spelling fix chip is offered first;
AI (auto or forced) never replaces a visible fix chip, and streamed partials
keep `OfferOrigin::Ai`. Opt-in learning now increments on completed words/short
phrases (pause or punctuation) and locally accepted non-fix continuations, with
whole-line secret/card/link/identifier guards, a 30 s accepted-line guard, and
editor `observe`/AI-inserted-text guards. The caret icon loop gained a 420 ms
surface grace, 260 ms unsupported-surface backoff, >1 px placement deadband, a
native `last_bounds` cache, and an 8 px drag threshold. Gates: core 170/2
ignored, desktop 93/3, caret 22/2, FFI 12+2 (1 ignored), IME 23, mobile 141,
bench PASS (p95 0.015 ms), Android debug BUILD SUCCESSFUL, Android JVM 29,
instrumented compile PASS, web build + 3 tests PASS, fmt PASS, Android core
sync PASS (version-only fingerprint update; `.so` hashes and bindings
unchanged). The public release `v0.1.11-preview` (run 49442125520) published
and every downloaded asset matched `SHA256SUMS.txt` (installer `a71f4795…`,
portable ZIP `0835a62f…`, APK `c09ef834…`, standalone EXE `3ddb4860…`,
`NotSigned`; public `--build-info` reports `0.1.11-preview`/`gpt-6-luna`).
No new installed/live UI acceptance was run: real selection capture, popup
Apply/Copy/Summarize/Expand and stale-target refusal in Chrome, WhatsApp Desktop
and OpenCode remain pending; Word and Excel are untested; clean-profile install
and installed public UI check remain pending. The plaintext profile (A.2.1),
PII detector breadth (A.2.2), signing, TSF hook/clean reinstall, physical
Ctrl+Alt+B, and three Verified workflows remain open. No workflow becomes
Verified.

**Revision 20 (2026-12-14, v0.1.10-preview candidate):** the sign-first
UniBijoy composer no longer attaches a pre-base sign to the previous open
cluster. The reported **ভালবািস হেয়ছে** now renders **ভালবাসি হয়েছে**; a
pre-base sign typed before a consonant binds to that consonant even mid-word,
and a sign at the end of the run still falls back to the open consonant. The
desktop/floating bar now offers three boards: **UniBijoy** (sign-first),
**UniBijoy Old** (the historical four-layer board restored from the initial
implementation; consonant-first `jd` → কি, AltGr independent vowels) and
**Avro**. `Ctrl+Alt+B` switches to বাংলা and cycles the boards; it is
rebindable and collision-checked. Desktop settings schema 3 migrates a saved
`unibijoy` choice to `unibijoy_old`, while the fixed board remains selectable.
The Android core was rebuilt for the shared layout/model change (all three
`.so` files; bindings unchanged). Gates: core **170/2 ignored**, desktop
**84/3**, caret **21/2**, FFI **12+2** (1 ignored), Windows IME **23**, mobile
core **141**, bench **PASS** (p95 0.004 ms), Android debug **BUILD SUCCESSFUL**,
Android JVM **29 passed**, web build and fmt PASS, Android core sync PASS. The
the five-device instrumented run remains pending. The public release
`v0.1.10-preview` (run 49198992568) published and every downloaded asset matched
`SHA256SUMS.txt`; installed public EXE `7BD6C18A…` rechecked the labels,
positional/AltGr text and registered accelerator state. The local installed
`0.1.10-preview` (EXE `1CB01D26…`, installer `C0BA39EB…`, `NotSigned`) migrated
schema-2 `unibijoy` to `unibijoy_old`/schema 3, fits the 1366×720 work area, and
shows the three bar labels. A DevTools-driven check produced **ভালবাসি** /
**হয়েছে** on both positional boards and **উক** from old AltGr. The installed
shortcut state reports `language=Ctrl+Alt+L`, `layout=Ctrl+Alt+B`,
`force=Ctrl+Space`; synthetic key injection did not raise an OS hotkey in this
session, so the physical chord is unverified. The public installer's TSF hook
hung after the app files were installed and was terminated; the installed IME
DLL is `BF9ABAEF…`, and a clean TSF reinstall/registration check remains
pending. The live profile stats and `updatedAtMs` changed during the checks;
learned words stayed 86 and the preferences were restored. Synthetic events are
not a physical-key workflow. **The TSF language profile still selects sign-first
UniBijoy; UniBijoy Old and AltGr are desktop/floating-bar only.** No workflow
becomes Verified.

**Revision 19 (2026-12-14, v0.1.9-preview candidate):** Settings → Network now
offers **Use proxy** (off by default), host, port and **Test proxy**. The shared
`ureq` agent is rebuilt when the proxy changes and is used by AI requests,
prewarm, model discovery and model downloads. Host validation rejects
schemes/paths/spaces; IPv6 is bracketed; the port is 1–65535; there is no silent
fallback to direct. **Test AI endpoint** sends a tiny `Continue` request with
the stored key and reports model/latency/characters. Empty streams record an
issue and show a non-activating toast with Fix/Dismiss; Settings → Issues keeps
the last 20 entries, throttled per code/app for 60 s. Sensitive fields stay
silent and notices contain no text/title/key/proxy password. The full window is
clamped to the monitor work area; the sheet scrolls with sticky header/footer
and a compact layout for short screens. Audit: Windows had
`ProxyEnable=0` but stored `ProxyServer=http://192.168.46.8:8080`; that proxy was
unreachable (TCP connect false; proxy requests timed out) while direct HTTPS to
example.com and opencode.ai returned 200. The app's direct AI requests reached
the endpoint but returned an empty assistant message, so the new Test AI
endpoint button is the diagnostic. Local gate: core 162/2 ignored, desktop 78/3,
caret 21/2, FFI 12+2, Windows IME 23, mobile core 133, bench PASS, Android debug
BUILD SUCCESSFUL, web build and fmt PASS, Android core sync PASS. Installed
`0.1.9-preview` (EXE `8BD778D1…`, installer `93DEF708…`, `NotSigned`) preserved
settings/AI/profile and keeps `useProxy=false`; the window is 1136×711 inside
the 1366×720 work area, the Network/Issues controls render, and the “Lekhok
notice” toast window is created. The cloud AI still returned empty assistant
messages on this network; Test AI and the Issues list make that visible.
**No workflow becomes Verified.**

**Revision 18 (2026-12-12, v0.1.8-preview candidate):** The inline ghost now
uses a continuation-only `AiAction::Continue` prompt, so a corrected line is no
longer rejected as a rewrite. The merge accepts a pure next phrase, strips a
duplicated boundary word, and rejects a rewrite. An empty completed stream
retries once with the configured model; a stream error after a partial keeps the
partial. The surface gate is capability-based (TextPattern, TextPattern2,
writable ValuePattern, native edit class), and Pane/Group wrappers are searched
for the editable child; password, search and site rules are rechecked on that
child. The action panel is pinned by a target PID snapshot: a transient UIA miss
no longer closes it; it closes only on the icon, Ctrl+Shift+Space, Esc, or a
real foreground app change. Latency constants are 40 ms tick, 80 ms idle,
150 ms interval, 4-char AI floor, 300-char ghost context, 96 tokens and a 5 s
timeout; the local ghost uses 64 tokens. Local gate: core 161/2 ignored,
desktop 77/3, caret 21/2, FFI 12+2, Windows IME 23, mobile core 133, bench
PASS, Android debug BUILD SUCCESSFUL, web build and fmt PASS. The bundled
runtime lookup now accepts both `<resource_dir>/runtime` and
`<resource_dir>/resources/runtime`, so the installed CPU runtime is found.
Installed `0.1.8-preview` (EXE `798B3F39…`, installer `80B4939B…`,
`NotSigned`) preserved settings/AI/profile. OpenCode: the panel opened next to
the icon, stayed visible for 5 s, the icon stayed visible, the second icon
click closed it, and Ctrl+Shift+Space toggled it. Notepad: `Hello ` produced a
ghost with first paint **1,182 ms**; trace `gpt-6-luna`, first token **827 ms**,
total **897 ms**, 96 tokens, 5 s timeout. The local Qwen3 0.6B Q8_0 loaded but
produced no first token within 9 s on the i7-8700K, so remote remains the fast
path. **No workflow becomes Verified.**

**Revision 17 (2026-12-12, v0.1.7-preview published):** The installed preview
now enables every eligible app by default under policy Appendix B.1, with a
master switch and a per-app opt-out; existing schema-1 settings are widened on
first launch and keep their old list for explicit mode. The caret icon, ghost
and icon click share one gate, so an icon cannot appear in an app where
clicking is refused. The icon uses the UIA text caret before the native caret
and the field bounds, polls at 60 ms and drops a stale surface after 250 ms.
The caret panel opens in empty fields through a metadata-only fallback. The
icon is a 28 px badge with a deep-navy edge, a two-pixel accent ring and a
companion sparkle. The inline ghost keeps `gpt-6-luna` on the OpenCode Go lane
and prewarms the endpoint at launch without user text. The release workflow
cleans the desktop crate and runs a `--build-info` probe that reports the ghost
model the binary actually uses. A byte scan of the v0.1.6 installer payload
found `gpt-6-luna` split across instruction boundaries, so the earlier
"missing model" conclusion was wrong; the v0.1.6 2.8–2.9 s harness number is
superseded by the v0.1.7 trace, and the 1 s target remains open. Local gate:
core 160/2 ignored, desktop 75/3, caret 21/2, FFI 12+2, Windows IME 23, mobile
core 133, bench PASS, Android debug BUILD SUCCESSFUL, web build and fmt PASS.
Installed local `0.1.7-preview` (SHA-256 `638E0521…`, `NotSigned`) migrated to
`settingsVersion=2`, `suggestAllApps=true`, `disabledApps=0`; OpenCode (not in
the old allow-list) showed the icon, opened and closed the panel, and produced
a ghost with `app=opencode`. The local trace reported
`AI request model="gpt-6-luna"` with first token **1,288–1,298 ms** and total
**1,361–1,377 ms**. Public `v0.1.7-preview` (release run 48992273548) published
installer SHA-256 `3948dd79…`, portable ZIP `72131235…`, APK `49972e1b…`; every
asset matched `SHA256SUMS.txt`. The public Windows job's `--build-info` probe
reported `ghost_model=gpt-6-luna`. The installed public EXE is SHA-256
`BE4393A6…`, `NotSigned`, and preserved settings/AI/profile; `--build-info`
reported `version=0.1.7-preview`, `ghost_model=gpt-6-luna`; OpenCode showed the
icon, opened the panel and closed it on the second icon click. The public trace
reported first token **1,606 ms**, total **1,690 ms**. The 1 s end-to-end target
is **not met** (first token 1.29–1.61 s). The public Ctrl+Shift+Space sample was
inconclusive because the harness clicked an OpenCode menu item; the local
dedicated test passed. **No workflow becomes Verified.**

**Revision 15 (2026-12-12, Notepad++ removed from the allow-list):** the
installed `0.1.4-preview` produced no ghost. `lekhok-desktop` was not running,
and after it was started, Notepad++ was still absent from `enabledApps`.
`desktop_save_settings` accepted only alphanumerics plus `-._ ` in app ids, so
the `+` in `notepad++` made every save silently delete it; the shell then
blocked the app before prediction or AI. The same validator dropped per-app
styles. A shared `valid_app_id` now accepts `+`, and `normalize_enabled_apps`
is unit-tested while path/control-character ids stay rejected. The empty
profile (`words=0`) and Bengali language lock also meant local Tier 0 had no
English suggestion. On the fixed debug build, `notepad++` persisted, Notepad++
produced `ghost=" Thank you in advance for your response."` after a ~2.98 s AI
call, and Tab appended it exactly; only the typed sentence was learned. The
installed **0.1.5-preview** candidate then preserved settings/AI/profile hashes,
painted `ghost=" I will share my comments shortly."` in Notepad++, appended it
exactly on Tab (with the test-only injected-accept bypass for automation), and
kept `notepad++` through a real bar-language settings save. A public
`v0.1.5-preview` installer then preserved data, installed `0.1.5-preview`, and
painted `ghost=" Please let me know if you need any changes."` in Notepad++,
appending it exactly on Tab. Desktop 71/3 ignored; fmt PASS. Signing,
`RELEASE_REPO_TOKEN` and three Verified workflows remain open. **No workflow
becomes Verified.**

**Revision 14 (2026-12-12, v0.1.4-preview published):** `v0.1.4-preview`
(`c05e1c2`) is published as a public preview with the NSIS installer, portable
ZIP, standalone desktop EXE, debug APK, signing notes and `SHA256SUMS.txt`;
every downloaded asset matched the checksums. The tagged `release.yml` run
passed the tag/version, Android and Windows build jobs, but its publish job
stopped at "Require the public release token" because `RELEASE_REPO_TOKEN` is
not configured, so the release was created manually on `rjruet/compilot-release`.
The installer exited 0; the installed EXE reports `0.1.4-preview`, is
**NotSigned**, and kept the settings, AI config and 727-byte profile hashes
unchanged. No real UI check of this exact tagged build has run yet. Signing, the
publish token and three Verified workflows still block stable. **No workflow
becomes Verified.**

**Revision 13 (2026-12-12, compact bar and automatic Bangla/English ghost):** the
installed c930874 release produced an **automatic** AI ghost in Notepad++ without
Ctrl+Space for both English and Bangla. English: `I have reviewed the document.`
+ ` Please let me know if you need any further changes.`; Bangla:
`আমি ডকুমেন্টটি পর্যালোচনা করেছি।` + ` কয়েকটি বিষয় আরও পরিষ্কার করা প্রয়োজন বলে আমি মনে করছি।`.
Both profiles stayed 727 bytes and no AI suffix was learned. The floating bar is
now a 260x54 graphite strip with mic, language and power; the caret icon uses a
sparkle and a 16 px lift, and its click loop no longer exits after a refused
click. On the installed 49a3d04 release, clicking the sparkle in Notepad++ opened the Lekhok actions menu with the Suggestion ComboBox and mode buttons; selecting the ComboBox Formal option is still unverified. The installed 49a3d04 release kept the settings, AI config and
727-byte profile hashes unchanged; it carries the compact bar and sparkle code
and remains unsigned. Desktop 69/3 ignored; caret 21/1 ignored; web build and fmt
PASS. **No workflow becomes Verified.**

**Revision 12 (2026-12-12, clipboard restore, Scintilla Unicode and AI budget):** long
accepts now snapshot and restore every clipboard format (a 48x48 image survived a
Notepad accept). Notepad++ ignores synthetic Ctrl+V, so Scintilla-class targets
receive Unicode keystrokes; the automatic class check needs no per-app list. The
old 400-token AI default was spent on reasoning, so `normalize()` migrates it to
1,200; a 400-token config wrote 1,200 and produced a ghost, and 1,200-token
requests appended exactly. Live Notepad++ 8.6.2 debug: `app=notepad++`, AI ghost,
Tab appended ` I will share my comments with you shortly.` exactly, clipboard
image restored, no AI suffix word learned. The Android sync gate now excludes the
feature-gated `core/src/ai.rs` because `core-ffi` builds with
`default-features = false`; all `.so` hashes and UniFFI symbols still pass.
Installed c930874 preserved the settings, AI config and profile byte-for-byte;
on the installed release, Ctrl+Space in Notepad++ produced an AI ghost, Tab
appended ` I will share my comments with you shortly.` exactly, the 48x48 image
came back, no AI suffix word was learned, and the profile stayed 727 bytes. The
installed Clean learned words button backed up a 945-byte seeded profile, left
727 bytes, removed `cleantestword`, and kept settings/AI hashes. Installed
Bangla direct Unicode in Notepad++: `আমি ডকুমেন্টটি পর্যালোচনা করেছি।` → AI
ghost → Tab appended ` এতে কিছু গুরুত্বপূর্ণ পর্যবেক্ষণ পাওয়া গেছে।` exactly;
image restored, profile 727, no Bangla AI suffix learned. TSF Avro typed
`ami ` → `আমি ` in Notepad++; the combined TSF-input → ghost run is still
pending. Core 157/2 ignored; desktop 69/3 ignored; web build and fmt PASS. Live
dropdown selection, the 8 px icon position, the combined TSF Bangla ghost, and
the earlier A.1.10 reset remain open. **No workflow becomes Verified.**

**Revision 11 (2026-12-12, clipboard accept and robust learning guard):** the
installed fd14618 test appended the AI text exactly but the profile grew 727 ->
3,172 with the AI word `changes`; the target-based accepted marker failed when
the field target changed. Long accepts now use clipboard paste (previous
clipboard restored) and accepted text is skipped by app + replacement match plus
a 3-second pause. Live debug: two AI accepts appended exactly and the profile
stayed 727 bytes with no accepted words. Desktop 69/3 ignored; fmt PASS. Reinstall,
live clean/dropdown clicks and the installed release are still pending. A.1.10
data survived fd14618 but the earlier reset remains open. **No workflow becomes
Verified.**

Status key: **✅ parity · ◐ partial · ✗ missing**
Priority key: **P0** = blocks the niche-first release · **P1** = required for competitive parity · **P2** = later / optional.

This revision incorporates the product direction supplied on 2026-11-21:

- **Multilingual by architecture, launching with two languages** (English + Bengali).
- **Free to use** — no trial, licence key, subscription, paywall, ads, or account.
- **Bengali must appear at the caret as the key is pressed**, not as Latin text that is replaced after `Tab`.
- **A super-smart, attractive floating bar with solid colours and no gradients.**
- **Fast suggestions, exact preview/accept parity, focused typo/grammar correction, and peak measurable KPIs.**
- **A niche-first release** limited to two or three verified workflows before expanding.

---

## 0. Product direction (decided inputs)

| Decision | What it means for this document |
|---|---|
| Multilingual architecture, two launch languages | Stop treating "English + Bengali" as a hard-coded pair. Introduce a language-pack layer now; ship EN + BN; add the third language only after the interface is proven. |
| Free to use | Remove pricing, trial, licensing, and payment from the critical path. Keep the trust surface (signing, privacy policy, updates, support) because free software still has to be safe to install. |
| Bengali glyphs at the caret | TSF is now the direct Windows input path: Bijoy Classic Unicode and Avro pass focused Notepad checks. The UIA overlay remains for prediction and its older transliteration offer; broader direct-input hosts are still unverified. |
| Smart floating bar | The bar becomes the command surface: app/field/language status, selection-aware actions, voice, preview/accept/undo, per-app controls, solid-colour themes. |
| Speed and correctness | Set measurable latency and correction targets, then build a benchmark harness. "Feels fast" is not a release criterion. |
| Niche-first | Verify two or three named workflows end-to-end before claiming system-wide support. Everything else is explicitly Untested. |

---

## 1. Quality bar and KPIs

The release targets are in the table below. The latest recorded local-engine
benchmark is **PASS at p95 0.005 ms** (2026-12-04, 175 samples); the earlier 640-call result is
retained in Revision 3 as history. The webview editor trace is p95 33.7 ms over
69 samples. External UIA/native keystroke-to-overlay paint and correction
precision/recall remain unmeasured.

| KPI | Target | How it is measured |
|---|---|---|
| Local prediction CPU time | p50 ≤ 25 ms, p95 ≤ 50 ms for a profile of ≤ 5,000 words | Rust benchmark over a fixed 500-line corpus |
| Editor keystroke → suggestion paint | p95 ≤ 100 ms | Front-end performance marks around `predict` + render |
| External app keystroke → ghost paint | p95 ≤ 250 ms after the last keystroke | Timestamped trace in `assist.rs`; the poll is now 80 ms with one stable tick, but the end-to-end paint is not yet traced |
| Preview/accept integrity | 100%: accepted text equals the previewed continuation | Automated offer/apply tests plus UI checks |
| Stale insertion rate | 0 in the test suite | Type, move caret, switch fields with a pending preview |
| Typo-correction precision | ≥ 95% on a curated 500-case set | Precision/recall report; no corrections in URLs, code, names, or secrets |
| Typo-correction recall | ≥ 80% on the same set | Same report |
| Grammar-correction precision | ≥ 98% for hard rules; ≥ 90% overall | Curated EN/BN grammar set; every fix individually previewable |
| Grammar-correction recall | ≥ 70% for hard rules | Same set |
| Bengali key → glyph | p95 ≤ 50 ms; 100% of mapped keys; zero Latin leak | Hook/IME integration test in Word, Chrome, Notepad |
| Undo after accept | 100% one-step `Ctrl+Z` | Per-workflow UI check |
| Crash-free sessions | ≥ 99.5% | Local crash log count; no telemetry upload |
| Idle CPU / memory | ≤ 1% idle CPU; ≤ 300 MB resident | Task Manager / ETW trace |
| Accessibility | WCAG 2.2 AA for the app surface | Audit checklist and screen-reader pass |
| Workflow compatibility | 3 workflows **Verified** before public release | Compatibility matrix in §3.5 |

**Rule:** never trade correctness for speed. A slow correct suggestion is better than a fast wrong one, but neither is acceptable at the targets above.

---

## 2. Niche-first release plan (v0.2)

### 2.1 Launch workflows

Choose two or three workflows the current integration can support well. The repository provides no analytics, so the choice is based on (a) what `assist.rs` already handles, (b) what the README claims, and (c) the writing contexts both competitors emphasise: email and documents.

**Confirmed launch workflows:**

1. **Notepad document body on Windows 11** — baseline. UIA `TextPattern` on a plain edit control; the least ambiguous place to prove preview, accept, dismiss, undo, and stale protection.
2. **Gmail message body in Chrome on Windows 11** — the highest-value everyday writing surface and the clearest browser test. Contenteditable exposes a `TextPattern`; support is scoped to `mail.google.com`, the compose body only.
3. **Microsoft Word document body on Windows 11** — the highest-value document surface. Word exposes a `Document`/`TextPattern`; it exercises richer text runs and font metrics.

**Why these three:** they are the smallest set that covers plain text (Notepad), a browser web app (Gmail/Chrome), and a rich desktop editor (Word). All three are named in the current README as expected to work. They give a deterministic regression baseline before touching Electron apps, terminals, or canvas-rendered editors.

**Confirmed (2026-11-21):** Notepad, Gmail in Chrome, and Word are the three v0.2 launch workflows. The repository has no usage analytics, so the ranking is based on code support, the README, and competitor positioning, and the user confirmed the set. The contract, controls, and checks stay the same if the set changes later.

**Deferred and marked Untested:** WhatsApp Desktop, Slack, Teams, VS Code, Edge, Notepad++. They are Electron, canvas, or terminal surfaces with variable UIA exposure. The Scintilla special case in `assist.rs` is promising for Notepad++ but is not verified. Do not enable them by default until they pass the checks in §2.3 and §2.5.

### 2.2 Workflow definitions

Each workflow is defined at the site/editor level, not merely "Chrome" or "Word".

| Workflow | Exact surface | Preview type | Accept | Dismiss | Undo | Support rule |
|---|---|---|---|---|---|---|
| W1 — Notepad | Windows 11 Notepad, document body, English and Bengali text | Overlay at caret (Lekhok has no in-app rendering in Notepad) | `Tab` | `Esc` | `Ctrl+Z` | App-level: `notepad.exe` |
| W2 — Gmail in Chrome | Chrome on Windows 11, `mail.google.com`, standard compose window, message body only | Overlay at caret | `Tab` | `Esc` | `Ctrl+Z` | Site + editor: host `mail.google.com`, compose body; not Search, To, Cc, Bcc, or Subject |
| W3 — Word | Microsoft 365 Word desktop on Windows 11, document body | Overlay at caret | `Tab` | `Esc` | `Ctrl+Z` | App-level: `WINWORD.EXE`; document body only, not headers/footers/comments until verified |

**Preview visibility:** every workflow must show whether the preview is inline or an overlay. Lekhok's own editor is inline; external apps are overlays. The bar and the settings sheet should state this plainly, and the overlay should sit at the caret with the matched font size.

**Bengali note:** these three workflows first ship **prediction**. Direct Bengali keying uses the separate TSF track (§2.6 and §3.1); focused Notepad checks now pass, but a Bengali workflow is not Verified until its full checklist passes with **কি at the caret** and no Latin glyph.

### 2.3 Predictable suggestion contract

For each selected workflow, all of the following must be true.

| # | Requirement | Current state | Action |
|---|---|---|---|
| 2.3.1 | **Preview tells the user inline vs overlay.** | ◐ **Implemented:** the bar shows `App · caret/value · Launch workflow` from the live `lekhok-assist-context` event; the overlay is still visually a caret overlay. | UI check that the header follows focus across the three workflows. |
| 2.3.2 | **Accept at the caret, including the middle of a sentence, preserving the suffix.** | ✅ **Implemented:** `line_from_text_pattern` returns before-caret text **and** suffix; offers carry both; `apply_offer` rejects a changed suffix. A mid-word append is refused rather than corrupting the word. | UI checks in Notepad, Gmail, Word; `hel` in `hel\| world` must accept to `hello world`. |
| 2.3.3 | **Dismiss without changing text.** | ✅ `Esc` hides the offer and uninstalls the hook. | Keep; add a UI check. |
| 2.3.4 | **Undo an accepted suggestion in one action using the editor's normal Undo.** | ◐ Synthetic backspaces + Unicode insert usually undo in one step, but this is untested per app. | Verify `Ctrl+Z` in all three; if a target app groups events differently, send the insertion as one undo unit where possible. |
| 2.3.5 | **Continue typing, move the caret, or switch fields while a preview is pending without stale text.** | ✅ **Implemented:** the loop resets on line **or suffix** change, compares both on accept, and the generation counter discards an in-flight AI result. | UI check for focus switch and caret movement. |
| 2.3.6 | **Accepted text exactly equals the previewed text.** | ✅ **Implemented:** a fix shows `old → new` built from the same `base`/`replacement` pair that `replacement_plan` types; grammar now returns caret-scoped edits instead of the whole line; AI offers carry the same suffix-safe contract. | UI check per offer type. |
| 2.3.7 | **Bengali direct input at the caret.** | ◐ **Implemented app-owned and admin-free:** **Lekhok Keyboard** is a non-activating floating window with **English**, **Avro**, **UniBijoy** and optional **UniBijoy Old** (AltGr), local compose preview, Shift/Space/Enter/Tab/Backspace, shared Rust `translit.rs`/`layout.rs`/`layout::old` commands, explicit `SendInput`, no logging/learning, preview cleared on hide, and privacy/read-only/blocked-field/disabled-app gates. The keyboard follows the app-wide language/Bengali board (bar/settings/keyboard sync, no stale localStorage); bar clicks keep target focus (`WS_EX_NOACTIVATE`). Physical external keys use the temporary `WH_KEYBOARD_LL` hook in `keyboard_input.rs` (policy B.2): active while Bengali is selected and any Lekhok surface is visible, injected events ignored, US scan-code key mapping, shared core composition with single preview/commit renderer, sign-first pre-base binding and original four-layer chart for UniBijoy Old, Avro `:`, `^`, `$`, backtick controls and punctuation commit rules, Right Alt AltGr tap/hold on UniBijoy Old with undefined-layer errors, Shift+Tab/CapsLock handling, Backspace buffer edit, Space/punctuation/Enter/Tab commit with `keyboard_target_allowed` gate, removed on English/Auto, tray hide or quit. A caret-anchored, non-activating, click-through `lekhok-compose` overlay shows the in-memory composition plus local-first suggestion chips per keystroke using caret/font geometry metadata and the existing bounded assist focus-context reader where available (preview-only fallback, no extra field read; local Tier 0 immediate, optional AI continuation only after existing quiet-pause/opt-in/privacy gates off the keystroke thread with stale/cancel guards; the configured compose-accept shortcut (default Shift+Space, editable Compose overlay row with Edit button in Keyboard shortcuts; plain Space reserved raw preview) accepts the visibly selected chip's exact text plus delimiter, arrows cycle, Enter/Tab keep raw preview, no logging/learning/persistence of preview/chips), with watchdog clearing on target/caret/gate/layout/surface changes and fallback to bar/keyboard preview; the target field text still updates only on commit. Live checks pass in Notepad, Chrome, WinForms normal/read-only/password and policy-blocked hosts plus layout/focus/hook/overlay smoke; real hardware key conversion manual check remains pending. Legacy `windows-ime/` TSF is developer-only, not bundled or installed; installer hooks/payload/staging removed and `verify-tsf-bundle.ps1` asserts absence; optional non-elevated user cleanup script added. Word/Gmail/32-bit/elevated/secure-desktop and clean-profile installer proof remain open. | Complete manual hardware physical-key check, host matrix, clean-profile admin-free install/uninstall/rollback and ten workflow checks; no focused keyboard pass is a Verified workflow. |

### 2.4 Controls

- **On by default only in Verified workflows.** Until a row is Verified, it ships off by default; the release gate is three Verified rows. All other apps say "Untested — suggestions are off here".
- **Persistent per-app disable.** ✅ Implemented: Settings → Apps has a switch per app, backed by `disabled_apps` / `set_app_enabled`; the assist loop passes the real process name as `app_id`, and the core refuses before prediction. The policy is persisted in the profile.
- **Browser rules at site + editor level.** ◐ Still open. For Chrome, support is `mail.google.com` + compose body. A rule for `mail.google.com` must not enable suggestions in the search box or the To/Subject fields. The current implementation is app-level only.
- **Turning suggestions off must dismiss any pending preview.** ✅ The offer is cleared and the window hidden when assist is disabled, the app is disabled, or focus leaves a text field.
- **Password fields are always excluded.** ✅ `CurrentIsPassword` is checked, and the process name now reaches `core/src/privacy.rs`, so password-manager and finance process patterns apply to the external path too.
- **Visible status.** ✅ The bar shows the focused app, caret/value mode, and whether it is one of the three launch workflows; Settings lists every app switch.

### 2.5 Compatibility matrix and test record

Statuses are defined exactly as required:

- **Verified** — all checks in §2.3 passed in the named editor.
- **Partial** — testing confirmed a specific limitation; describe the user-visible effect.
- **Untested** — still requires verification.

No workflow is Verified yet. This table is the release gate, not a claim. The local debug matrix on 2026-12-11 passed ghost/accept/Esc/stale in Notepad, Notepad++, Chrome, Gmail and Edge; line-end undo, TSF English candidate, Word, WPS and VS Code remain open or blocked.

**2026-11-24 focused evidence:** Notepad passed Bijoy Classic Unicode codepoint
checks for কি, কো, আ, and ক্ত, exact Backspace, and no AltGr; Avro and English
passthrough also passed. The native caret AI icon passed visibility, focus, and
click checks in the same host. These are useful component checks, but they do not
complete W1's prediction, dismissal, undo, stale-offer, and per-app-control checks.
Gmail, Word, 32-bit hosts, elevated windows, and the secure desktop remain
unverified.

| Workflow | Windows | App/browser version | Editor tested | Preview type | Status | Known limitation / next check |
|---|---|---|---|---|---|---|
| W1 - Notepad | Windows 11 Pro 10.0.26200 | Notepad 11.2609.11.0 | Notepad document body | Overlay at caret | **Partial** | Ghost, Tab accept, Esc, stale withdrawal, suffix accept and suffix-case Ctrl+Z pass on the local debug build and the installed release; line-end Ctrl+Z under synthetic input remains open; TSF English candidate is a separate open gate |
| W2 - Gmail in Chrome | Windows 11 Pro 10.0.26200 | Chrome 158.0.8127.108 | Gmail standard compose body | Overlay at caret | **Partial** | Ghost, Tab accept and Ctrl+Z pass; Chrome textarea TSF Avro passed; Gmail-compose TSF, Esc/suffix, TSF English candidate and a contenteditable font/size check remain open |
| W3 - Word | Windows 11 Pro 10.0.26200 | Word 2007 12.0.4518.1014 (32-bit) | Word document body | Overlay at caret | **Partial** | Isolated Word COM worker supplies ghost/Tab accept (incl. automatic AI ghost after local miss), mid-line suffix read, metadata-only caret icon, selection read/menu open, and validated whole-field menu Apply; live temp-doc checks pass and `Document1` hash stays unchanged. Remaining pending: stale/Esc/cycle/suffix-accept/undo/selection Apply/full keyboard matrix; 64-bit Word unavailable |
| Edge + Gmail | Windows 11 | Edge 158.0.4370.61 | Local textarea | Overlay | **Partial** | Ghost/Tab/Esc/stale pass; Gmail-in-Edge was not run; line-end undo grouping is open |
| WhatsApp Desktop | Windows 11 | Record version | Message composer | Overlay | **Partial** | WinUI/WebView2 bridge recorded live debug offer+Tab accept restoring draft hash (Revision 68); full caret icon/shortcut/undo matrix pending |
| Slack | Windows 11 | Record version | Message composer | Overlay | **Untested** | Electron; verify line/paragraph exposure |
| Teams | Windows 11 | Record version | Chat composer | Overlay | **Untested** | Electron; verify focus and caret |
| VS Code | Windows 11 | 1.146.0 | Editor buffer | Overlay | **Untested** | Current universal classifier maps code editors to `Normal` (earlier `Blocked` row was stale); live UIA/ghost/icon check pending |
| Notepad++ | Windows 11 | 8.6.2 | Scintilla editor | Overlay | **Partial** | Ghost/Tab/Esc pass; line-end undo grouping and TSF English candidate remain open |
| WPS Writer | Windows 11 | 12.1.0.29681 x64 | Document body | Overlay | **Blocked** | Focused `KxWpsView` Group has an empty `ValuePattern` and no `TextPattern` |
| 1Password / Bitwarden | Windows 11 | Record version | Password field | None expected | **Untested** | Must produce no preview, no learning, no network |
| Lekhok editor | Windows 11 | Build version | Internal textarea | Inline | **Untested** | Verify Tab/→/Esc, undo, and Bengali direct input |

**Manual checks for every row (record pass/fail and notes):**

1. Focus the exact editor; type at least 10 characters; pause.
2. Record whether the preview is inline or overlay, its position, and its font size.
3. Place the caret in the middle of a sentence; type; accept with `Tab`; confirm the suffix after the caret is unchanged.
4. Press `Esc`; confirm no text changed.
5. Accept a suggestion; press `Ctrl+Z` once; confirm the whole suggestion is undone.
6. Type while a preview is pending; move the caret; switch fields; confirm no stale text appears.
7. Disable the app in settings; confirm the pending preview disappears and no new preview appears.
8. Focus a password field; confirm no preview and no learning.
9. With বাংলা + sign-first UniBijoy, open **Lekhok Keyboard** (main toolbar Keyboard button or tray) and type **d** **j** for **কি** in Notepad/Chrome; confirm the local preview shows **কি**, commit with Space, and check **কো**, **আ**, **ক্ত**, exact Backspace, and that UniBijoy ignores AltGr. Select UniBijoy Old and confirm **x** without AltGr and AltGr **s** → **উ**. Confirm focus stays in the target app, no TSF/system layout/language-list/admin/UAC is used, and read-only/password/blocked-field/disabled-app targets refuse insertion with a status message.
10. Record Windows version, app/browser version, editor, preview type, and every limitation in this table.

A passing build or unit test does **not** establish app compatibility. Only the UI checks do.

### 2.6 Scope guard and architectural blockers

The original brief said to defer a system-wide TSF/IME rewrite unless a reproducible blocker justifies it. Four blockers were found; the Bengali key-to-glyph blocker has since been addressed by the app-owned Lekhok Keyboard path (legacy TSF tooling is developer-only and not installed), while complete host coverage remains open:

| Blocker | Reproducible? | Can the niche-first overlay fix it? | Decision |
|---|---|---|---|
| **Bengali key → Bengali glyph at the caret in other apps** | Yes: the old overlay typed Latin first and replaced it on `Tab` | **No.** The overlay reads text after the fact; it cannot consume the key before the Latin glyph is written | **Resolved architecturally:** app-owned non-activating **Lekhok Keyboard** composes the word locally through the shared Rust tables and commits Bengali text with explicit `SendInput`; no TSF/system layout/admin. English/Avro/UniBijoy/UniBijoy Old live checks pass in Notepad, Chrome and WinForms hosts; Word/Gmail/32-bit/elevated/secure-desktop coverage remains open. |
| **Mid-sentence acceptance** | Was yes; **fixed** in the Phase 1 build: the reader now returns before-caret text and suffix separately | Yes: read before/after caret ranges and apply only the before-caret span | Fixed inside the existing UIA integration; no TSF. UI check still pending. |
| **Preview/accept mismatch** | Was yes; **fixed** for local and AI offers: grammar returns caret-scoped edits, the overlay shows `old → new`, and accept applies the same `base`/`replacement` pair while preserving the suffix | Yes: make the offer carry the exact previewed span and apply only that span | Fixed inside the offer contract. UI check still pending. |
| **Latency** | Was yes: 200 ms poll + 2 stable ticks + 120/400 ms timing delay; now 80 ms + 1 tick and 45 ms Balanced debounce | Yes: event-driven change notifications, fewer stable ticks, worker thread, cached candidates | Partly fixed. Event-driven UIA changes and worker-thread prediction remain open. |

**Release split (current truth):**

- **v0.2 (niche-first, English prediction in W1–W3)** — still gated on three Verified workflows and a signed installer. The focused Notepad TSF and caret-icon checks do not close those gates.
- **v0.2-B (Bengali input track)** — the TSF path is implemented. Bijoy Classic Unicode and Avro pass focused Notepad checks; Gmail, 64-bit Word, 32-bit hosts, elevated windows, and the secure desktop remain unverified.
- **v0.3** — TSF is the selected primary Windows input path. Keep UIA + `SendInput` for prediction/fallback, verify the remaining host matrix, and document limitations before expanding.

---

## 3. Detailed gaps

### 3.1 Bengali input and multilingual architecture

This is now a headline gap, not a language-count footnote.

| # | Gap | Lightkey | Typeahead | Lekhok today | Priority |
|---|---|---|---|---|---|
| 3.1.1 | **Bijoy Classic Unicode types Bengali directly at the caret in other apps** | n/a | n/a | ◐ TSF implementation preserves persisted `unibijoy` and its GUID; focused Notepad codepoint/Backspace checks pass. Word/Gmail/32-bit/elevated/secure desktop remain unverified. | P0 |
| 3.1.2 | **Avro phonetic types Bengali directly at the caret in other apps** | n/a | n/a | ◐ TSF Avro remains working and passthrough checks pass; the same broader host matrix is still open | P0 |
| 3.1.3 | **No Latin ghost while composing Bengali** | n/a | n/a | ◐ Focused Notepad TSF checks produced Bengali at the caret with no Latin glyph for the tested sequences; broader key/host coverage is unverified | P0 |
| 3.1.4 | **Key-level input path (hook/IME/TSF)** | n/a | n/a | ◐ Real TSF text service for external apps plus the desktop editor path; TSF is primary, UIA remains the prediction fallback | P0 |
| 3.1.5 | **Multilingual architecture, not a hard-coded pair** | ✅ 80+ languages | ✅ 16 languages | ◐ 20 language packs with script/code-switch support exist; EN/BN remain the proven input/prediction pair and UI localization is absent | P1 |
| 3.1.6 | **Language auto-detection beyond script** | ✅ | ✅ | ◐ script switching only; no word-frequency/locale detection | P1 |
| 3.1.7 | **Per-language dictionary, spellfix, grammar, and profile** | ✅ | ✅ | ◐ 20 pack definitions exist; dictionaries, morphology, and grammar depth are still mostly EN/BN | P1 |
| 3.1.8 | **UI localization** | ◐ | ✅ 16 UI languages | ✗ English UI | P2 |
| 3.1.9 | **Font fallback, RTL, and complex-script shaping** | ✅ | ✅ | ◐ Bengali font availability depends on Windows; no RTL framework | P2 |
| 3.1.10 | **Bengali spelling dictionary and evaluation** | n/a | n/a | ✗ no Bengali spellfix corpus; quality unmeasured | P1 |

**2026-11-24 Bijoy Classic Unicode evidence:**

- Persisted `unibijoy` now selects Bijoy Classic Unicode behavior; the existing
  TSF profile GUID is unchanged.
- Live Notepad codepoint checks passed for **কি, কো, আ, ক্ত**, covering pre-base
  vowels, `g` conversion, conjuncts, reph, and phalas.
- Backspace removed exactly the composed Bengali unit, and AltGr had no mapping.
- Avro and English passthrough still pass.
- The installed and staged release DLL SHA-256 is
  `A7928D76D0C5ACF4A8F5E02CF059A36384756FEBC9D545C5BA66DCAC4A0D542D`.
  The English profile code is present, `status.ps1` reports the corrected state,
  and the bundle verifier now fails on a stale payload.
- Word, Gmail, 32-bit hosts, elevated windows, and the secure desktop remain
  unverified; a clean-profile install has not been proven.

**What "direct Bengali at the caret" requires:**

1. **Consume the physical key before the Latin character reaches the app.** A low-level keyboard hook or an IME/TSF service maps `j` + `d` to `কি` and emits Unicode into the focused field.
2. **Maintain composition state** for matras, hasant, conjuncts, reph, phalas, and scheme-specific Shift layers. Sign-first Bijoy Classic in TSF deliberately has **no AltGr mapping**; the desktop/floating bar's historical UniBijoy Old uses AltGr; Avro uses its separate phonetic rules.
3. **Never show Latin ghost text**; show the composed Bengali in the field as it is typed.
4. **Handle Backspace at the glyph level**, not the Latin character level.
5. **Respect per-app exclusions**; never engage in password fields.
6. **Have a fallback** when a hook is refused (elevated apps, protected fields, remote desktop): explain that direct Bengali input is unavailable there and do not type Latin silently.

**Implementation decision (2026-11-24):** TSF is the selected primary Windows
input path. The earlier hook-first spike order below is retained as history, not
as the current plan. Bijoy Classic Unicode and Avro pass focused Notepad checks;
the remaining work is host/architecture coverage, English candidate UI,
sensitive-field behavior, and a clean-profile install.

- **Spike A (1–2 weeks):** low-level `WH_KEYBOARD_LL` hook + `SendInput` Unicode, reusing `core/src/layout.rs` and `core/src/translit.rs`. Test in Notepad, Chrome, and Word. Measure key-to-glyph latency and missed keys.
- **Spike B (1–2 weeks):** TSF text service or Windows IME path if the hook is unreliable in Word/Chrome or blocked in common configurations.
- **Decision gate:** pick one path based on measured reliability in W1–W3. Document limitations (elevated apps, games, remote desktops) before expanding.
- **Do not** label the older Latin-then-`Tab` overlay path as Bijoy typing. It is a transliteration offer, not the direct TSF keyboard.

**Multilingual architecture (start with two, design for N):**

- Replace the `Language` enum with a `LanguagePack` registry:
  - `id`, display name, script, direction, locale variants.
  - tokenizer, word/bigram/trigram dictionaries, spellfix model, grammar rules.
  - input methods (direct layout, phonetic, IME), composition rules, font fallback.
  - UI strings and pluralization.
- Keep EN + BN as the only packs at launch. Add a third pack (for example Hindi or Arabic) as the proof that the interface is real, not just a refactor.
- Store profiles per language; keep the existing bounded maps and atomic JSON write.
- Auto-detect by script first, then by word-frequency confidence; always show the detected language and let the user override.
- Make every language pack free; no per-language licensing.

### 3.2 Prediction quality and latency

| # | Gap | Lightkey | Typeahead | Lekhok today | Priority |
|---|---|---|---|---|---|
| 3.2.1 | **Out-of-box English quality** | ✅ trained engine | ✅ local LLM | ◐ n-gram over a small seed corpus | P1 |
| 3.2.2 | **Bengali quality** | n/a | n/a | ◐ works, no corpus/eval | P1 |
| 3.2.3 | **Suggestion latency** | ✅ instant | ✅ instant/balanced | ◐ **Improved:** 80 ms poll + one stable tick, so the local offer starts after ~80–160 ms plus UIA read; Balanced editor debounce is 45 ms. Still timer-driven, so the external p95 target needs a UIA/native trace. | P0 |
| 3.2.4 | **Semantic/sentence completion** | ◐ 18 words | ✅ sentence + next sentence | ◐ 18-word phrase chains | P2 |
| 3.2.5 | **Steering/frequency controls** | ◐ | ✅ | ◐ timing + shown count | P2 |
| 3.2.6 | **Domain tuning** | ✅ 68 domains | ✗ | ◐ 20 synthetic domain slices / 60 cases (avg top-1 3.3%); coverage fixtures, not tuned or licensed corpora | P2 |
| 3.2.7 | **Local model option** | ✗ | ✅ Gemma/Qwen/GGUF | ◐ Windows and Android accept verified `.lekhokmodel` packs; Windows bundles llama.cpp `v1.0.0` (`b1b770d`) x64 and passed a real English/Bengali smoke in 184.68 s. UI, RSS/battery, ARM64, publisher signatures, and quality corpus remain open. | P2 |
| 3.2.8 | **Benchmark harness** | ✅ | ✅ | ✅ **`core/examples/predict_bench.rs`** and `bench --check`; latest recorded gate **PASS**, engine p95 **0.005 ms** (2026-12-04, 175 samples) | P0 |

**Why the external path is slow (exact causes, updated):**

- `assist.rs` now polls every **80 ms** (`TICK`) and requires **one stable tick** (`STABLE_TICKS = 1`). The old 200 ms × 2 pacing was ~400 ms before anything appeared.
- The latest recorded engine benchmark is **p95 0.005 ms** with `bench --check` PASS (2026-12-04), so prediction is not the demonstrated bottleneck; UIA reads (now up to 600 characters of earlier field text per tick), the Tauri IPC round trip, and rendering dominate.
- `Adaptive::delay_ms` still adds **120 ms** in Balanced mode (0 above 70 WPM) and **400 ms** in OnPause mode; the desktop editor now uses a 45 ms Balanced debounce for its own `predict` call.
- The AI pass now waits for a **520 ms idle gate**, allows at most one distinct request per 1.1 s, receives read-only context, and preserves a mid-line suffix.
- There is still no event-driven text-change subscription; the loop is a timer.

**Fix plan:**

1. Subscribe to UIA text-change/focus events instead of polling; debounce only for the user's chosen timing.
2. ✅ **Done:** one stable tick at 80 ms.
3. Move prediction to a worker thread; keep the overlay paint on the UI thread; cache candidates for the current prefix.
4. Paint the short completion immediately, then replace it with the longer phrase when ready. Never blank the preview.
5. Keep AI out of the keystroke path; if enabled, update the preview asynchronously and never block acceptance.
6. ✅ **Done:** the benchmark harness exists; the latest gate is PASS at p95 0.005 ms (2026-12-04). Publish the current numbers in release notes and add an external/native ghost-paint trace.

**Quality plan:** measure first, then expand the seed corpus, add a Bengali dictionary, add trigram back-off and punctuation/capitalisation modelling. A local LLM completion mode is the only realistic path to Typeahead-level sentence quality without sending text to a cloud; keep it opt-in, local-only, and debounced.

**Windows runtime evidence (2026-11-24):** the desktop now follows the Android
`.lekhokmodel` import/store/select/remove flow and bundles llama.cpp `v1.0.0`
(`b1b770d`) for x64. Real English/Bengali inference smoke passed in 184.68 s.
This proves runtime execution, not product-quality, memory, battery, ARM64, or
publisher-signature gates; those remain open.

### 3.3 Preview/accept integrity, typo correction, grammar correction

This is the "Tab accepts the mess sentence" cluster.

| # | Gap | Typeahead | Lightkey | Lekhok today | Priority |
|---|---|---|---|---|---|
| 3.3.1 | **Accepted text equals previewed text** | ✅ | ✅ | ✅ **Fixed for local and AI offers:** the overlay label (`old → new`) and the typed text come from the same `base`/`replacement`; mid-line AI uses the same suffix-safe contract; tests cover ghost, fix, and suffix cases | P0 |
| 3.3.2 | **Accept mid-sentence** | ✅ | ✅ | ✅ **Fixed:** the reader returns before-caret text and suffix; accept replaces only the before-caret plan and never touches the suffix | P0 |
| 3.3.3 | **Correction scoped to the current focus** | ✅ | ✅ | ✅ **Fixed for grammar:** `grammar::local_edits` returns byte spans; the engine suggests the edit nearest the caret with `replace_chars` from the edit start, so the prefix is preserved. `fix_previous_word` still only runs for a finished word at the caret | P0 |
| 3.3.4 | **Typo correction quality** | ✅ | ✅ | ◐ edit distance ≤ 1; no keyboard-adjacency, phonetic matching, or Bengali dictionary; no accept/reject learning | P0 |
| 3.3.5 | **Grammar correction quality** | ◐ styles, not grammar | ✅ | ◐ a small set of hand-written rules; Bengali rules are limited; no parser or model | P0 |
| 3.3.6 | **Every correction individually previewable/accepted** | ✅ | ✅ | ✅ **Fixed:** each local correction is a caret-scoped offer and the overlay shows its exact change; accepting applies only that edit | P0 |
| 3.3.7 | **No corrections in URLs, code, names, secrets** | ✅ | ✅ | ◐ secret screen only; no URL/code/name guard | P1 |
| 3.3.8 | **User feedback learning** | ✅ | ✅ | ✗ accepted/rejected fixes are not learned | P1 |

**Why "accept" inserted a different sentence (root cause, now fixed):**

- `core/src/grammar.rs` returned the **whole corrected line**, because the old suggestion contract replaced text backwards from the caret.
- The engine turned that into a suggestion whose `replace_chars` was the line length. In the OS-wide path, `apply_offer` computed a prefix diff and rewrote from the first difference, so `Tab` could change words before the caret.
- The AI "fix grammar and continue" path merged the model's output into the line; if the model rewrote the sentence, `Tab` inserted the rewrite.
- The ghost could show only the tail (or a "fix" key) while the accepted offer carried a larger replacement.

**What changed:** `grammar::local_edits` returns hard edits as `LocalEdit { start, end, replacement }`. The engine emits a suggestion per edit, nearest the caret first, with `replace_chars = total_chars − start_chars` and text `replacement + tail`, so the prefix is untouched. The assist overlay shows `change_label(base, replacement)` — the same two strings that `replacement_plan` types — and `apply_offer` compares both the before-caret text and the suffix before sending anything. AI is not called when text follows the caret.

**Required contract:**

- The offer must carry the **exact span** that will be replaced and the **exact text** that will be inserted.
- The preview must render that same span, in place, with the same text.
- A correction that touches earlier text must be shown in place and accepted individually; never silently rewrite the line.
- A prediction that only appends must never delete anything.
- An in-flight suggestion that no longer matches the field must be discarded, not applied.
- Add a test invariant: `previewed_replacement == applied_replacement` for every offer type.

**Typo correction plan:**

- Check the **current word or the word just finished at the caret**, not arbitrary earlier text.
- Add Damerau–Levenshtein, keyboard-adjacency, phonetic matching for Bengali, and confusion sets.
- Require a minimum frequency and context confidence; never correct names, URLs, code, or secrets.
- Show an inline underline or a one-word chip; accept one word; learn from accept/reject.
- Target precision ≥ 95%, recall ≥ 80% on the curated set.

**Grammar correction plan:**

- Precision first. A false correction is worse than a missed one.
- Expand the rule set for English and Bengali; add agreement, articles, prepositions, verb forms, punctuation, and common Bengali morphology.
- Show each fix inline; accept individually; no whole-line replacement.
- Keep the optional local-model grammar pass, but make it explicit and off by default.
- Target hard-rule precision ≥ 98%, overall precision ≥ 90%, recall ≥ 70%.

### 3.4 Floating bar and system-wide UX

The floating bar is a control strip (`Ctrl+Alt+K`) with mic, language pill, send, AI, full window, settings, and hide. It has no text field of its own; it sends into the app behind it. The Phase 1 build added a live context line and an Apps section and replaced every gradient with a solid theme-aware palette. A separate native, non-activating caret-adjacent AI icon now provides explicit AI access without moving focus. The bar is still not fully "smart": selection-aware actions, a command palette, and bar-level undo are missing.

| # | Gap | Lightkey | Typeahead | Lekhok today | Priority |
|---|---|---|---|---|---|
| 3.4.1 | **Context header** (app, field, language, privacy state) | ✅ Control Center | ✅ menu bar | ◐ **Implemented:** the bar shows `App · caret/value · Launch workflow` from a live event; language and a privacy chip are still missing | P1 |
| 3.4.2 | **Selection-aware actions** | ✗ | ◐ styles | ◐ AI actions only in the desktop card | P1 |
| 3.4.3 | **One-tap best next action** | ✗ | ◐ suggested style | ✗ | P2 |
| 3.4.4 | **Command palette / keyboard-first actions** | ◐ | ✅ | ✗ | P2 |
| 3.4.5 | **Voice with live partials** | ✗ | ✗ | ◐ Windows speech, status only | P1 |
| 3.4.6 | **Preview/accept/undo controls in the bar** | ✅ | ✅ | ✗ | P1 |
| 3.4.7 | **Per-app on/off and "why off" status** | ✅ | ✅ | ✅ **Implemented:** an Apps section with a switch per app, persisted through `disabled_apps` / `set_app_enabled` and enforced before prediction | P0 |
| 3.4.8 | **Solid-colour visual system, no gradients** | ✅ | ✅ | ✅ **Implemented:** every gradient token replaced with a solid palette in dark, light, and colorful; `grep -in gradient desktop/web/styles.css` finds none | P0 |
| 3.4.9 | **Caret-adjacent explicit AI action** | n/a | ◐ menu-bar action | ◐ Native non-activating overlay icon; 21 unit tests + native window contract pass, and live Notepad visibility/focus/click passed. Full app matrix and sensitive-field UI behavior remain open. | P1 |

**Smart-bar feature set (concrete):**

- **Status row:** app name, editor, detected language, "Overlay at caret", and whether suggestions are on for this app. If off, one tap explains why and offers "Enable here".
- **Selection row:** show only the actions that make sense for the selection — Fix, Rewrite, Shorten, Expand, Translate EN↔BN, Tone, Summarize, Continue.
- **One-tap action:** predict the most likely action from the field and selection (for example, a selected email → "Shorten"; a half-written sentence → "Continue").
- **Command palette:** `Ctrl+K` for actions, language, per-app settings, and "forget this word".
- **Voice:** live partial text, language auto, stop/cancel, never type a discarded sentence.
- **Suggestion controls:** accept all, accept one word, dismiss, undo, and "show me another".
- **Privacy:** a lock/status chip that says what is local and what would leave the device; no hidden network.
- **Accessibility:** keyboard-only operation, visible focus, screen-reader labels, reduced motion.

**Visual direction — solid, no gradients:**

- ✅ Removed every gradient token in `desktop/web/styles.css` (`--bar-grad`, `--primary-grad`, `--logo-grad`, `--sug-bg`, and the gradient card backgrounds) and replaced them with `--bar-bg`, `--logo-bg`, `--primary`, and a solid `--sug-bg`.
- Use solid fills, 1 px borders, 12–16 px radii, subtle shadows, 8 pt spacing, and 44 px targets.
- Suggested palettes (pick one, keep it consistent):
  - **Ink** — background `#0F172A`, surface `#1E293B`, text `#F8FAFC`, accent `#38BDF8`, success `#22C55E`.
  - **Paper** — background `#FAFAF9`, surface `#FFFFFF`, text `#1C1917`, accent `#2563EB`, success `#059669`, warning `#D97706`.
  - **Citrus** — background `#111827`, surface `#1F2937`, text `#FEF3C7`, accent `#F59E0B`, focus `#FBBF24`.
  - **Rose** — background `#1F2937`, surface `#FFFFFF`, text `#111827`, accent `#E11D48`, soft surface `#FFF1F2`.
  - **Teal** — background `#042F2E`, surface `#0F766E`, text `#F0FDFA`, accent `#2DD4BF`, success `#34D399`.
- Contrast ≥ 4.5:1 for text, ≥ 3:1 for large text and controls.
- Motion ≤ 150 ms, with a reduced-motion setting.
- Acceptance: no `linear-gradient`/`radial-gradient` in the bar or primary controls; the bar shows context in one line; any action is reachable in ≤ 3 actions; 60 fps while typing.

### 3.5 Context, styles, learning, and insights

These remain real gaps versus the competitors, but they come after the niche-first correctness work.

| Area | Gap | Lightkey | Typeahead | Lekhok today | Priority |
|---|---|---|---|---|---|
| Context | Window/paragraph context | ✗ | ✅ ~1,400 chars | ◐ up to 600 characters of preceding field text (1,200 for value fields) feed next-word and spelling; corrections stay line-scoped | P1 |
| Context | Clipboard context, opt-in, secret-filtered | ✗ | ✅ ~400 chars | ✗ | P1 |
| Context | UI-chrome filtering and app-specific cleanup | n/a | ✅ | ✗ | P2 |
| Styles | Built-in styles (Professional, Friendly, Concise) | ✗ | ✅ | ✗ | P1 |
| Styles | Plain-English custom styles | ✗ | ✅ | ◐ custom AI instruction on selection | P1 |
| Styles | Per-app style and instructions | ✗ | ✅ | ✗ | P2 |
| Learning | Search/filter/forget-all | ✅ | ✅ | ◐ Settings -> Learned Data now searches/edits/removes/clears words, phrases and corrections with selection; vocabulary import/export, encrypted profile and backup/restore still open | P1 |
| Learning | Vocabulary import | ✅ | ✗ | ✗ | P1 |
| Learning | Profile backup/restore/transfer | ✅ | ◐ | ✗ | P1 |
| Learning | Per-app learning toggle and clear | ✗ | ✅ | ✗ backend exists but is dead | P1 |
| Learning | Team lexicon | ✅ Business | ✗ | ✗ | P2 |
| Insights | Time saved, weekly and per-app | ✅ | ✅ | ✗ | P1 |
| Insights | History and export | ✅ | ◐ | ✗ | P2 |

**Context:** read the current paragraph or visible thread only, opt-in, never store it, and filter secrets/URLs. Do not copy Typeahead's full-window read by default.

**Styles:** because Lekhok keeps AI out of the keystroke path, implement a **local rule-based style layer** (tone substitutions, greeting/closing templates, brevity rules) for the typing path, or an explicit **assisted mode** with a local model. Do not pretend the existing AI-actions card is a style feature.

**Learning:** Settings -> Learned Data now reviews, searches, edits, removes, forgets and clears learned words, phrases and correction memory (with atomic profile saves and live predictor/assist refresh); import/export, backup/restore, encrypted profile storage and per-language profiles remain open. The engine already has atomic JSON writes, bounded maps, and a persisted `forgotten` set.

**Insights:** the data is mostly in `Stats`; add weekly, per-app, per-language, and time-saved views, all local and exportable. Free to use means no telemetry — keep it that way.

### 3.6 Accessibility

| # | Gap | Lightkey | Typeahead | Lekhok today | Priority |
|---|---|---|---|---|---|
| 3.6.1 | **Read-aloud predictions/corrections** | ✅ AT edition | ✗ | ✗ | P1 |
| 3.6.2 | **Dyslexia/SpLD/ADHD mode** | ✅ AT | ✗ | ✗ | P1 |
| 3.6.3 | **Screen-reader-compatible onboarding/dashboard** | ✅ AT | ◐ | ✗ not audited | P1 |
| 3.6.4 | **Color-blind-safe palettes / custom** | ✅ AT | ✅ 7 + custom | ✗ three fixed themes | P1 |
| 3.6.5 | **Suggestion opacity/bold** | ◐ | ✅ | ✗ | P2 |
| 3.6.6 | **Honor OS contrast/transparency** | ◐ | ✅ | ✗ | P2 |
| 3.6.7 | **Sound assistance** | ✅ | ✗ | ✗ | P2 |
| 3.6.8 | **WCAG 2.2 AA audit** | ✅ | ◐ | ◐ automated contrast audit passes (87 pairs, three themes); manual focus/target-size/screen-reader audit not done | P1 |

**Opportunity:** Lightkey sells its accessibility edition separately. A free Lekhok with Bengali support, read-aloud, high-contrast palettes, and reduced-keystroke prediction is a strong niche differentiator. Do the baseline audit before claiming it.

### 3.7 Free distribution and trust surface

Being free removes the pricing/licensing gaps but does not remove the distribution gaps.

| # | Gap | Lightkey | Typeahead | Lekhok today | Priority |
|---|---|---|---|---|---|
| 3.7.1 | **Free to use** | ✗ paid Pro/Business/AT | ✗ paid trial/subscription/lifetime | ✅ intended | ✅ |
| 3.7.2 | **Signed Windows installer** | ✅ | n/a | ◐ v0.1.6-preview is unsigned and labelled; Authenticode secrets absent, stable blocked | P0 |
| 3.7.3 | **Signed Android release** | n/a | n/a | ◐ v0.1.6-preview is debug-signed and labelled; release keystore/minify absent | P0 |
| 3.7.4 | **Auto-update and release notes** | ✅ | ✅ | ◐ dated release notes and public changelog exist; Tauri updater not configured | P0 |
| 3.7.5 | **Privacy policy and terms** | ✅ | ✅ | ✅ public `PRIVACY.md`, `SUPPORT.md`, `SECURITY.md`, `RELEASE-POLICY.md`; terms still absent | P0 |
| 3.7.6 | **Support channel** | ✅ email/phone | ✅ | ◐ Settings -> Issues manages a fine-grained GitHub token in Windows Credential Manager, reports one scrubbed metadata-only issue directly to public `rjruet/compilot-release` via Report/Report Now, marks `Sent #number`, and lists fetched open/closed GitHub issues; live authenticated submission/fetch and installed UI checks pending, Android has no report path and support email is absent | P1 |
| 3.7.7 | **Docs/changelog site** | ✅ | ✅ | ✅ public changelog and release docs; no standalone site | P1 |
| 3.7.8 | **Store presence / SmartScreen reputation** | ✅ | ✅ | ✗ | P1 |
| 3.7.9 | **Local diagnostics export** | ✅ | ✅ | ◐ Settings -> Issues lists persisted metadata-only local issues with Report Now / Sent #number and fetches public GitHub issues; no local file export yet | P2 |
| 3.7.10 | **No account, no ads, no telemetry** | ✗ account/licence | ✅ | ✅ | ✅ |

**Free-release package:** signed installer, signed APK/AAB, auto-update with a privacy-preserving update check, privacy policy, terms, a support email, a changelog, and a "no account, no ads, no telemetry" statement. Optional donations are fine; do not add ads or data monetisation.

### 3.8 Engineering quality

| # | Gap | Evidence | Priority |
|---|---|---|---|
| 3.8.1 | **Docs contradict the product** | ◐ README counts corrected and `docs/implementation-status.md` added; `implementation-plan.md` now owns scope; `docs/architecture.md` still needs the same truth pass | P0 |
| 3.8.2 | **No CI** | ✅ **Added** `.github/workflows/ci.yml` for core (format + tests + benchmark), desktop (web build + Rust tests + installer on `main`), and Android (debug APK). `.github/workflows/release.yml` builds tagged/manual releases and publishes them to the public `rjruet/compilot-release` repository. Hosted CI passes; `RELEASE_REPO_TOKEN` is configured and run 48980839657 published end to end. Signing secrets remain open | P0 |
| 3.8.3 | **No latency benchmark** | ✅ `core/examples/predict_bench.rs` + `startup_bench`; latest bench PASS at p95 0.005 ms (2026-12-04); cold p50 0.560 / p95 0.643 ms, first predict p50 0.007 ms, RSS 4.8 MB. Editor paint p95 33.7 ms; external UIA/native ghost traces, local-model first-token latency and battery remain unmeasured | P0 |
| 3.8.4 | **No Android tests** | ✅ Instrumented core tests pass 3/3 on API 26, API 30, API 34 phone, API 34 tablet, and API 34 low-RAM; API 30 passes the 23-case golden snapshot (4/4); LDPlayer 9 (Android 9, x86_64) passes the full 175+50 corpus (5/5, 0.447 s layout build; 5/5, 1.279 s integrated tree); `FullCorpusInstrumentedTest` passes 1/1 on all five classes (2026-12-04, Appendix G.3). The Gboard-style keyboard surface is checked on LDPlayer; WhatsApp/Chrome end-to-end remains open | P1 |
| 3.8.5 | **End-to-end UI checks** | ◐ Focused Notepad TSF codepoint/Backspace and caret-icon visibility/focus/click checks passed; the complete §2.5 workflow matrix has not been executed | P0 |
| 3.8.6 | **App block list bypassed in assist** | ✅ Fixed: PID → process image name becomes `app_id`, which reaches `Privacy::check`; a blocked process gets no offer | P0 |
| 3.8.7 | **Mid-line refusal** | ✅ Fixed: `line_from_text_pattern` returns before-caret text and suffix | P0 |
| 3.8.8 | **Whole-line grammar offers** | ✅ Fixed: `grammar::local_edits` + caret-scoped engine suggestions; `check()` remains for compatibility | P0 |
| 3.8.9 | **Forgotten seed words can return** | ✅ Fixed: `apply_profile` re-applies `forgotten` after `merge_seed`; test added | P2 |
| 3.8.10 | **Dead per-app disable** | ✅ Fixed: Tauri commands, Settings UI, assist `app_id`, engine gate, tests | P1 |
| 3.8.11 | **CSP disabled** | ✅ Fixed: `tauri.conf.json` has a restrictive `default-src 'self'` policy; runtime screen check pending | P1 |
| 3.8.12 | **Android release hardening** | ◐ `build.gradle.kts` has a keystore-driven signing config and minify/shrink enabled; a real signed release is untested | P1 |
| 3.8.13 | **Engine duplication** | ✅ Kotlin predictor deleted; Android uses the Rust core through UniFFI. A 10k CI differential, a 100k nightly run, and 23-case + full-corpus conformance snapshots guard the boundary | P2 |
| 3.8.14 | **Test-count inconsistency** | ✅ Updated: core 156 (2 ignored) + mobile 132 + desktop 54 (1 ignored) + 23 IME + 21 caret + 12 FFI unit + 2 conformance + npm 3; bench PASS p95 0.005 ms (2026-12-04). These are engine/unit counts, not compatibility proof | P1 |
| 3.8.16 | **No reproducibility or conformance snapshot** | ✅ `bench` compares two evaluations with a quality-only fingerprint; `bench/conformance/snapshot.json` is replayed through UniFFI and mirrored into the Android instrumented asset; `sync-conformance.ps1` regenerates both and checks their hash | P1 |
| 3.8.17 | **No LID, domain, or competitor dashboard** | ✅ LID 40 cases / 117 tokens at 99.1% (mixed 14/14); 20 synthetic domain slices / 60 cases; dated `docs/competitor-scorecard.md` with 27 sources | P1 |
| 3.8.18 | **No licensed corpora** | ✗ Current corpora are hand-authored synthetic seeds; production licensed/consented corpora are blocked on data rights. See `bench/corpora/LICENSE-NOTES.md` | P0 |
| 3.8.15 | **No i18n framework** | UI strings hard-coded English | P2 |

### 3.9 Assistant workstream

| # | Gap | Evidence | Priority |
|---|---|---|---|
| 3.9.1 | **No explicit selected-text/share assistant** | ◐ Android `ACTION_PROCESS_TEXT` and `ACTION_SEND` are wired to `AiAssistActivity`; 12 JVM tests pass; APK builds. Device/UI check pending | P0 |
| 3.9.2 | **No preview/apply contract for actions** | ◐ Preview, Copy and process-text Replace exist; local model actions remain gated on a verified `.lekhokmodel` pack, and publisher-signature trust is still open | P0 |
| 3.9.3 | **On-device writer model** | ◐ Windows and Android `.lekhokmodel` verification/import/store/select/remove plus llama.cpp runtimes exist. Windows x64 bundles `v1.0.0` (`b1b770d`) and real English/Bengali smoke passed in 184.68 s; publisher signatures, quality corpus, and resource gates remain open. | P0 |
| 3.9.4 | **No floating button when another keyboard is active** | ○ Partial: draggable overlay service, foreground notification, Stop action, Settings entry; device and Play-policy review pending | P1 |
| 3.9.5 | **Windows assistant panel** | ◐ AI actions panel, floating bar, global shortcuts, `Ctrl+Alt+A`, and a native non-activating caret AI icon exist. 21 caret tests/native contract and live Notepad visibility/focus/click pass; TSF English live UI, the full app matrix, and sensitive-field UI checks remain open. | P0 |
| 3.9.6 | **No local personalization loop** | ○ Partial: local contextual-bandit rewards, per-context ranking, and reset (4 tests); not wired to suggestions yet | P1 |
| 3.9.7 | **No assistant privacy audit** | ◐ Source/retention/threat matrix plus Android privacy guard script; full store, network, and permission audit pending | P0 |
| 3.9.8 | **No notification previews** | ○ Deferred to a later release; requires notification access and Play disclosure | P2 |
| 3.9.9 | **On-device model quality and resource gates** | ◐ Android llama.cpp runtime exists for x86_64 and arm64; Qwen2.5-0.5B English/Bengali smoke passed on LDPlayer (9.7 s / 17.8 s, 1.06 s load). Windows x64 now bundles the same pinned `v1.0.0`/`b1b770d` runtime and passed real English/Bengali smoke in 184.68 s. No quality corpus, peak RSS, battery, Windows/Android ARM64 device proof, UI gate, or publisher signature. | P1 |
| 3.9.10 | **OpenCode Zen/Go BYOK integration** | ◐ One provider with separate lane URLs/models, one shared key, schema-2 migration, official endpoints, `x-opencode-session`, and User-Agent. Public catalog discovery passed (Zen 108, Go 37 models). Live authenticated inference is **not verified**: no user key was supplied. | P0 |

---

## 4. At a glance (updated)

| Dimension | Lightkey | Typeahead | Lekhok today |
|---|---|---|---|
| Platforms | Windows desktop + Chrome/Edge extensions | macOS 14+ native app | Windows x64 desktop (Tauri v2) + Android 8+ IME |
| System-wide | Virtually every Windows app | Standard macOS text fields | ◐ TSF direct input + UIA prediction overlay with ranked alternatives, rebindable chords and an explicit app allow-list; focused Notepad checks pass, but Word/Gmail/32-bit/elevated/secure desktop are unverified |
| Prediction | Proprietary, 18 words, 80+ languages | Local LLM, sentence/multi-sentence, 16 languages | N-gram, 18-word phrases, EN/BN proven, 20 language packs; empty-profile next-word is 0.0% after seed removal; curated Qwen catalog, but no bundled default model |
| Bengali input | None | None | ✅ Android IME; ◐ Bijoy Classic Unicode TSF (persisted `unibijoy`, GUID unchanged) passes focused Notepad codepoints and Avro passes; broader Windows host matrix open |
| Latency | Instant | Instant/balanced | ◐ Latest engine p95 0.005 ms (2026-12-04, 175 samples); editor paint p95 33.7 ms; local-model warm first token 62 ms CPU / 88 ms Vulkan (Intel UHD 630, 2026-12-10); external UIA/native paint still unmeasured |
| Preview/accept | Predictable | Predictable | ✅ Local offers: exact `old → new` label, suffix preserved, stale suffix rejected |
| Typo/grammar | Strong spelling | Strong completion | ◐ caret-scoped fixes; small rule set, no Bengali dictionary or learning from accept/reject |
| Floating bar | Control Center | Menu bar | ✅ solid bar with live app/mode header and per-app switches; ◐ native caret AI icon passes Notepad checks; no selection actions or bar-level undo |
| Context/styles | App-aware, team tone | Window/clipboard context, per-app styles | ◐ opt-in visible-window context (1,200 chars) and per-app tone presets exist; opt-in clipboard and live named-app proof open |
| Learning | Import, backup, team lexicon | Search/filter/per-app | ◐ editor list + one-word Forget, opt-in finished-sentence learning from enabled external apps, and Desktop Settings -> Backup & Sync; desktop profile is DPAPI-encrypted at rest with passphrase-encrypted `.lekbackup`/Drive backup; Android profile remains plaintext JSON and no per-sentence export/source exist |
| AI/local model | Cloud/local options | Local Gemma/Qwen/GGUF | ◐ `.lekhokmodel` runtime plus Ollama/BYOK; curated Qwen catalog, streaming/cancellation, 4K KV cache, opt-in window context, bundled/measured Vulkan runtime, per-app tone presets; selecting/installing a pack persists it as the local AI source (active-pack hint + Use for AI), and the pre-load RAM guard uses weights+headroom instead of transient free RAM vs total-RAM `minRamMb`. The Intel UHD 630 Vulkan path is slower than CPU; mid-stream memory-pressure pause, discrete-GPU result, free-form per-app instructions, publisher signatures, live BYOK and quality/resources remain open |
| Accessibility | AT edition | Color-blind palette | ◐ reduced-motion/ARIA basics and seven color-blind ghost palettes; no WCAG or screen-reader audit |
| Price | Paid | Paid | ✅ free to use |
| Distribution | Installer, extensions, updates | Signed app, updates | ◐ unsigned preview NSIS + debug APK; no signed stable, auto-update, or rollback proof |

**2026-12-10 delta:** the Vulkan runtime is bundled and measured on an Intel
UHD 630 (warm first token 88 ms, 11.6 tok/s vs CPU 62 ms, 16.0 tok/s), and the
per-call model re-extraction defect is fixed (desktop 60 tests). Remaining P0:
clipboard fallback, named-app proof, and a discrete-GPU result. No workflow is
Verified.

---

## 5. Where Lekhok already matches or leads

1. **Bengali input is unique.** Neither competitor offers Avro phonetic or Bijoy Classic Unicode. Android ships an IME, and Windows now has a TSF path with focused Notepad evidence; broader Windows host coverage is the remaining proof, not the initial implementation.
2. **Script-separated bilingual prediction.** English context never proposes Bengali and vice versa (`core/src/tokenizer.rs`).
3. **Android IME with no `INTERNET` permission.** A fully offline mobile keyboard is a strong privacy story and a platform neither competitor covers.
4. **Voice dictation in English and Bengali.** Windows' on-device recogniser. Neither competitor offers dictation.
5. **BYOK AI with local or cloud endpoints.** Rewrite/expand/shorten/grammar/translate/custom on selected text, Credential Manager storage, a rolling budget, secret refusal, and review-before-replace. OpenCode is one provider with Zen/Go lanes; catalog discovery passes, but live authenticated inference awaits a user key.
6. **Privacy architecture.** No telemetry, no account, no network on Android, credential-manager key storage, secret scanning, and password/finance app patterns.
7. **Free.** Lightkey and Typeahead are paid. Free + local + Bengali is a clear position.
8. **Core interaction.** `Tab` accepts, `→` takes one word, `Esc` dismisses, 18-word phrases are configurable.
9. **Small, understandable build.** An NSIS installer with the app-owned Lekhok Keyboard and bundled x64 local-model runtime (no TSF payload, hooks or registration), a shared Rust core, the desktop suite plus the caret suite, and a dependency-free Kotlin IME.
10. **Ghost parity slice (2026-12-04/05).** Ranked alternatives with `Alt+→`, rebindable Shift/Ctrl chords, host-font matching, caret-unknown suppression, an explicit app allow-list with discovery, and opt-in external sentence learning — all local, unit-tested, not yet Verified in a named app.

---

## 6. Prioritized backlog

### P0 — required for the niche-first release

**New P0 (2026-12-05, updated 2026-12-10):** the catalog, verified download, streaming, cancellation, 4K KV cache, opt-in window context, bundled Vulkan runtime and iGPU measurement are implemented. Remaining: a discrete-GPU result, clipboard fallback, and named-app proof. No row is Verified.

1. **Bengali direct-input coverage.** ◐ TSF path implemented; Bijoy Classic Unicode and Avro pass focused Notepad checks. 64-bit Word, Gmail, 32-bit hosts, elevated windows, secure desktop, and clean-profile install remain open.
2. **Preview/accept integrity.** ✅ Implemented for local and AI offers (exact `base`/`replacement`, `old → new` label, same plan typed, suffix preserved mid-line).
3. **Mid-sentence acceptance.** ✅ Implemented (before/suffix read, suffix compared on accept, suffix never touched).
4. **Focused typo/grammar correction.** ◐ Grammar is caret-scoped; typo quality (adjacency, Bengali dictionary, accept/reject learning) is still open.
5. **Latency work.** ◐ Engine p95 0.005 ms (2026-12-04); editor paint p95 33.7 ms; local-model warm first token 62 ms CPU / 88 ms Vulkan (2026-12-10). External UIA/native paint remains missing.
6. **Niche-first workflows.** ◐ Explicit app allow-list with discovery, process/app enforcement, password exclusion and Gmail site rules are implemented; focused Notepad component checks pass, but no §2.5 workflow is Verified.
7. **Floating bar redesign.** ◐ Solid palette, context header, and per-app switches shipped; selection-aware actions, preview/accept/undo in the bar, and a command palette remain.
8. **Free-release trust surface.** ◐ CSP is restrictive, Android release signing config exists, and changelog/privacy/support files exist; Windows Authenticode, a real Android keystore build, auto-update and rollback proof are open.
9. **Multilingual language-pack architecture.** ◐ 20 packs, sentence-level LID and synthetic per-language slices exist; licensed data, neural LID and full code-switch ranking remain open.
10. **CI, benchmarks, docs truth.** ◐ CI workflows and the benchmark exist; the latest local gate record is captured here. Hosted CI still needs to run on the integrated commit.

### P1 — parity after the niche release

11. Prediction quality: evaluation corpus, larger EN/BN dictionaries, Bengali spellfix, and local-model quality/resource evaluation. The Windows/Android runtime exists; peak RSS is measured for 0.6B (1.1 GB CPU / 1.7 GB Vulkan, 243 MB retained by Vulkan after unload), but the ≤250 MB Tier 1 gate is not met, and battery, signatures, ARM64 and a quality corpus remain open.
12. Context: opt-in visible-window context (1,200 chars, ~900 ms cache) and secret/URL filtering exist; opt-in clipboard and live named-app proof remain open.
13. Learning management: search/filter/forget-all, import/export, backup/restore, per-app learning controls; external sentence learning is opt-in. Desktop now has DPAPI-at-rest protection, encrypted `.lekbackup` export/import and opt-in encrypted Google Drive backup/sync (Revision 38); per-sentence export/source and Android at-rest encryption remain open.
14. Insights: session ghost counters (shown/accepted/dismissed, model outcomes, first-token p50/p95) and per-app shown/accepted exist; weekly/persisted, per-language, time-saved and local export remain.
15. Styles: per-app tone presets exist; free-form per-app instructions and a classifier remain.
16. Accessibility baseline: screen-reader labels, keyboard-only operation, contrast, read-aloud; the seven color-blind ghost palettes exist.
17. Third language pack + UI localization proof; the core has 20 synthetic packs, the desktop surfaces EN/BN.
18. Android: emoji row and word-level learning controls; the Rust link, full corpus and both Avro/Bijoy layouts exist.
19. macOS system-wide app, if the market warrants it.

### P2 — later

20. More language packs and domain tuning.
21. Publisher signatures, a quality corpus, sleep/memory management, and Windows ARM64 support; the x64 `.lekhokmodel` runtime and lazy unload exist. The catalog/download/GPU/streaming work moved to P0.
22. Team dictionary and silent deployment — only if they remain free; otherwise defer.
23. iOS keyboard.
24. Long-text repetition completion, advanced grammar.
25. Marketing/docs site, support desk, diagnostics export.

---

## 7. Fix now: small, high-leverage corrections

1. **Docs truth pass.** ✅ This pass reconciled `gaps.md`, `mvp-scope.md`, `competitor-scorecard.md`, `architecture.md`, `assistant-pending-tasks.md`, `implementation-plan.md` and `implementation-status.md` with the merged desktop slices through #27.
2. **Test count.** ✅ Latest recorded gates: core 156 passed/2 ignored; mobile 132; desktop 54 passed/1 ignored; IME 23; caret 21; FFI 12+2; npm build + 3 tests; Android debug build; bench PASS p95 0.005 ms; fmt/parse checks pass. These are engine/unit counts, not compatibility proof.
3. **App block list in the assist path.** ✅ PID → process name, `app_id` passed to the engine and `Privacy::check`; disabled-app test added.
4. **Mid-line refusal.** ✅ Removed; before-caret text and suffix are read separately and the suffix is compared on accept.
5. **Whole-line grammar offers.** ✅ `grammar::local_edits` returns spans; the engine emits caret-scoped suggestions; the overlay shows the exact change.
6. **Forgotten seed words.** ✅ `apply_profile` re-applies `forgotten` after `merge_seed`; regression test added.
7. **Dead per-app feature.** ✅ Commands, Settings Apps section, `app_id` from the assist loop, engine gate.
8. **CSP.** ✅ Replaced `"csp": null` with a restrictive `default-src 'self'` policy plus IPC/asset allowances. Runtime verification in every desktop screen is still pending.
9. **Android release config.** ◐ Signing config reads `ANDROID_KEYSTORE_*` and release builds enable minification/shrinking; a real keystore-signed release has not been produced or installed.
10. **Remove gradients.** ✅ Replaced with a solid palette in all three themes; `styles.css` contains no `gradient`.
11. **Bengali wording in the UI.** ✅ The README's *Write anywhere* section now describes the current ghost/TSF behaviour and the cycle/learning controls.
12. **Locale honesty.** ◐ Still to document: Android BN-BD versus the Windows voice path's BN-IN.
13. **Ghost UI parity slice (2026-12-04/05).** ✅ Ranked alternatives + cycle key, rebindable Shift/Ctrl chords, language lock, caret-unknown suppression, prompt-length control, explicit app allow-list with discovery, and opt-in external sentence learning. Unit-tested; named-app UI checks remain open.
14. **Next build priority.** ◐ Catalog, download, streaming, 4K KV cache, window context, bundled/measured Vulkan runtime, cache reuse, caret-menu clipboard/keys, per-app tone, ghost metrics and the caret action menu are in; pass named-app proof and add a discrete-GPU result.
15. **Repeated model-pack extraction.** ✅ Fixed 2026-12-10: the cached GGUF is hashed once per session and reused; tampered or partial caches are re-extracted. This removed ~70 s per model call on the measured host.
16. **Caret menu clipboard and keys.** ✅ 2026-12-11: empty-field-only clipboard fallback (4,000-char bound, same privacy guards, never stored), Enter runs/Esc closes through a hook that exists only while the menu is visible, and an in-flight result is dropped if the menu closes or the app switches. Live named-app check remains open.
17. **Local-model memory.** ◐ 2026-12-11: peak RSS and idle-unload memory are measured. Qwen3 0.6B Q8_0 uses 1,125 MB CPU / 1,679 MB Vulkan loaded, with 8 MB / 243 MB retained after unload. The 250 MB Tier 1 ceiling is not met; battery is still unmeasured.

---

## 8. Sources

### Lightkey
- [Lightkey home](https://www.lightkey.io/) — Windows app + Chrome/Edge extensions, 18-word predictions, 80+ languages, on-device/offline, AT and Business overview.
- [Lightkey editions and pricing](https://www.lightkey.io/editions) — Pro $49.95/yr or $229.95 lifetime; Business $69.95/yr or $299.95 lifetime; AT via distributors; 30-day no-card trial; vocabulary import, profile backup/restore, team terminology, silent deployment, phone support.

### Typeahead
- [Typeahead home](https://www.typeahead.ai/) — macOS 14+, local Gemma/Qwen, custom GGUF, ghost text, Tab/→/Esc, context, styles, privacy, pricing.
- [Typeahead features](https://www.typeahead.ai/features) — window/clipboard context, per-app learning, styles, insights, 16 languages, 7 color-blind colors, model sleep/memory behaviour.
- [Typeahead compatibility](https://www.typeahead.ai/compatibility) — supported apps, opt-in terminals/code editors, excluded password managers/finance apps, Accessibility limitations.

### Repository
- `README.md` — current feature claims and roadmap.
- `docs/architecture.md`, `implementation-plan.md`, `docs/ai-byok.md` — architecture, phased scope, AI guardrails.
- `core/src/predictor.rs`, `core/src/engine.rs`, `core/src/grammar.rs`, `core/src/privacy.rs`, `core/src/layout.rs`, `core/src/translit.rs`, `core/src/adaptive.rs` — engine, learning, grammar, privacy, Bengali layouts, timing.
- `desktop/src-tauri/src/assist.rs` — OS-wide UIA overlay, line reader, offers, accept/apply, latency constants.
- `desktop/src-tauri/src/main.rs`, `desktop/src-tauri/tauri.conf.json` — commands, settings, bundle config.
- `desktop/web/index.html`, `desktop/web/main.js`, `desktop/web/styles.css` — desktop UI, Bengali editor input handling, solid theme palette, context header, per-app switches.
- `android/app/src/main/java/com/lekhok/keyboard/*.kt`, `android/app/src/main/AndroidManifest.xml`, `android/app/build.gradle.kts` — Android IME, privacy gate, release config.
- `lightkey-typeahead-feature-plan-bn.md` — source feature matrix and roadmap.

---

*Competitor features and prices change; re-check the linked pages before roadmap or pricing decisions. This document describes the code as of 2026-11-24 and marks unverified app compatibility as Untested rather than assuming it works.*

---

## Appendix A — Supplemental gap audit: expanded competitor set

**Added:** 2026-11-21. No existing gap was removed or reclassified.

This appendix adds only gaps that were not already explicit in the audit above. It was produced by re-reading the Lightkey and Typeahead product pages, checking TypeSeer, Foretype, Keystroke, Microsoft SwiftKey and Gboard as additional comparators, and then verifying each claim against the repository. Competitor statements are their published claims, not independent benchmarks.

**Verification performed for this appendix**

> Historical record from the pass that produced this appendix. Current counts
> are in Appendix D.

- `core`: `cargo test` — **93 passed, 0 failed, 1 ignored**.
- `desktop/src-tauri`: `cargo test` — **16 passed, 0 failed**.
- The passing tests do not establish UI compatibility, operating-system coverage or competitor parity.
- The Android IME was source-reviewed, not device-tested for this appendix.

### A.1 Desktop integration and overlay

| # | New gap | Competitor / evidence | Lekhok today | Priority |
|---|---|---|---|---|
| A.1.1 | **Semantic field and site identity beyond “password or not”** | Typeahead leaves email To/Subject lines alone and supports per-app behaviour; Lightkey uses Chrome/Edge integrations for web-app scope. | ◐ `read_focused_field` resolves PID → process image name and now classifies common password, email-header, URL, number/OTP and code-editor roles before prediction. It still does not resolve browser host or editor role, and the metadata classifier needs live UIA verification. Browser site scoping remains open. | P1 |
| A.1.2 | **Configurable accept, word-accept, dismiss, cycle and force-suggestion keys** | Typeahead: "Your own keys"; TypeSeer/Foretype: rebindable shortcuts; Keystroke advertises a different accept-word chord. | ✅ Accept, next-word, dismiss and cycle are rebindable; the separate **Suggest now** key is now configurable (Ctrl+Alt+G default) with collision fallback. Arbitrary key capture remains open. | P1 |
| A.1.3 | **Pixel-perfect overlay typography and a bubble fallback for an unknown caret** | Typeahead claims font family, size, weight and zoom matching, and a floating bubble when inline position is unreliable. | ◐ The overlay receives only an approximate font size and a dark/light flag (`assist.rs:1196-1205`); family, weight and zoom are not matched. If `caret` is `None`, `show_offer` still shows the window without repositioning it (`assist.rs:309-336`) instead of using a deliberate bubble or suppressing the preview. | P1 |
| A.1.4 | **Mixed-DPI, multi-monitor, zoom and RTL placement QA** | Lightkey publicly documents mixed-scaling misalignment; Typeahead explicitly claims zoom-aware placement. | ✗ No automated or documented UI test covers 100/125/150/200% scaling, mixed-DPI monitors, display changes while a preview is pending, browser zoom, or RTL fields. The implementation reads one caret rectangle and one monitor work area (`assist.rs:1234-1278`). | P1 |
| A.1.5 | **Explicit state for elevated, protected, remote-desktop and UIA-invisible surfaces** | TypeSeer states that administrator windows are unreachable; Typeahead states that remote desktops expose pixels rather than text fields. | ✗ UIA failures are trace-only. The user gets no persistent “unavailable here because …” status and no explanation of why a field will never work. | P1 |
| A.1.6 | **Guided first-run setup and self-diagnostics** | Typeahead, TypeSeer and Lightkey publish guided setup/compatibility paths; TypeSeer has a dedicated “If no suggestion appears” help flow. | ✗ Setup is documented in README/docs only. There is no desktop onboarding that checks UIA access, explains the opt-in Write-anywhere switch, tests a safe field, verifies Bengali fonts, or reports unsupported apps. | P1 |
| A.1.7 | **Public Windows requirements and support matrix** | TypeSeer publishes Windows 10/11; Foretype publishes Windows 10 22H2/11, x64/ARM64, RAM and disk requirements. | ◐ Only Windows 11 Pro 10.0.26200 is recorded as verified in `docs/environment.md`. There is no public minimum Windows build, architecture, RAM, disk, GPU, display-scaling or supported-locale matrix. | P1 |
| A.1.8 | **Chrome/Edge extension path for web apps** | Lightkey ships Chrome and Edge extensions that work alongside its desktop app. | ✗ No browser extension or content script exists; web support depends entirely on the source app exposing UIA text patterns. | P2 |
| A.1.9 | **On-demand "suggest now" command** | Foretype provides a force-activation shortcut that bypasses the debounce. | ◐ **Ctrl+Space** (default; Ctrl+Alt+G also valid) paints the inline ghost immediately, bypassing the pause; local word completions are instant, AI owns sentence/paragraph continuations. The forced accept, AI-only boundary and long-text append pass in the debug build; installed release re-test pending. | P2 |
| A.1.10 | **Upgrade preserves user data** | Installers must keep the profile, settings and AI config across an upgrade. | ✗ The 28b164d installer reset `%APPDATA%\app.lekhok.desktop` once; restored from backup. Fix the installer before a stable release. | P0 |
| A.1.10 | **Linux support** | Foretype lists Linux as in testing. | ✗ Windows desktop plus Android only; the public roadmap names macOS but not Linux. | P2 |

**2026-12-04 ghost parity slice (partial closure):**

- **A.1.2** — accept, next-word, dismiss and cycle are now rebindable
  (Tab / Enter / Shift+Tab / Ctrl+Enter / `` ` ``, → / Ctrl+→,
  Esc / Shift+Esc, Alt+→) with a physical-chord collision fallback. Arbitrary
  key capture remains open; the separate **Suggest now** binding is now
  configurable as Ctrl+Alt+G.
- **A.1.3** — host font family, weight, italic, underline and size are matched,
  and a missing caret rect now suppresses the ghost instead of painting at the
  window's previous position. Zoom/mixed-DPI proof and a bubble fallback remain
  open.
- **New A.1.11** — ranked alternatives: the best three suggestions are kept for
  one caret and Alt+→ cycles them with a `1/3` badge. Unit-tested; live UI check
  open.
- **New A.1.12** — the OS ghost now honours the Settings English/Bengali lock
  instead of always sending `Auto`. Unit-tested; live check open.
- **New A.1.13** — the desktop shell now enforces an explicit app allow-list
  instead of treating every app outside the legacy blocklist as enabled. Apps
  seen in focus are listed in Settings (id and display name only) and can be
  enabled or disabled without a code change. Unit-tested; live discovery check
  open.
- **New A.1.14** — a non-activating caret action menu opens from the floating
  icon without a text selection and offers Neutral/Friendly/Professional/Extend/
  Concise/Warm/Direct/Rephrase with a Run action and progress state. Unit-tested;
  the live focus/caret check, clipboard fallback and panel Enter/Esc remain open.
- **New A.2.6** — opt-in learning from enabled Write-anywhere apps now feeds the
  same local profile as the editor, with incognito, sensitive-field and PII
  exclusions and review/forget in the editor. Encrypted-at-rest (A.2.1) and a
  per-sentence review/export flow remain open.

### A.2 Privacy, secrets and user control

| # | New gap | Competitor / evidence | Lekhok today | Priority |
|---|---|---|---|---|
| A.2.1 | **Encrypted-at-rest learning profile** | Keystroke uses DPAPI for secrets; TypeSeer publishes that its settings and learned data are plain files. Competitor practice is mixed, but `profile.rs` itself names SQLite + SQLCipher as the production target. | ◐ Desktop now encrypts `lekhok-profile.json` with Windows DPAPI through core `ProfileCipher` (plaintext migrates on first save; unreadable encrypted files are not overwritten), with passphrase-encrypted `.lekbackup` export/import and opt-in Google Drive backup/sync (Argon2id + AES-256-GCM). Android learning data remains JSON in ordinary app storage (`BilingualEngine.kt:22`, `219-231`); key rotation and a documented threat model are still absent. | P1 |
| A.2.2 | **Broad PII/secret detector coverage** | Keystroke advertises 16 detectors: cards, SSNs, emails, phones, IPv4/6, JWTs, bearer tokens, API keys, AWS secrets, private keys, OAuth tokens, IBANs, passwords, street addresses and custom regex. | ◐ `contains_secret` detects only a 13+ digit run or a 28+ character mixed digit token (`privacy.rs:45-77`). It does not cover most of the list above, including email addresses, phone numbers, OTPs, SSNs, IBANs, JWTs, bearer/API/OAuth tokens and private-key blocks. | P1 |
| A.2.3 | **Custom privacy rules and a live outbound-payload inspector** | Keystroke ships a user-editable `privacy-rules.json` plus a settings inspector showing exactly what would leave the machine. | ✗ Privacy patterns are fixed in source. The AI review panel shows the result, and Settings -> Issues reports a scrubbed metadata-only GitHub issue only on explicit Report/Report Now, but there is still no “show the exact AI prompt/request that would be sent” inspector or user-defined redaction rule editor. | P2 |
| A.2.4 | **Temporary incognito / never-learn session** | SwiftKey has an explicit Incognito mode that turns learning off and changes the keyboard theme; Typeahead supports per-app learning controls. | ◐ Desktop has an Incognito switch that stops ghost model calls and all assist learning (including accepted-line and editor guards); Android still lacks a temporary no-learning mode. | P1 |
| A.2.5 | **Clear disclosure of plaintext profile consequences and encrypted export** | TypeSeer documents exactly where its local files live; Keystroke documents its local data path and DPAPI use. | ◐ Settings -> Backup & Sync states that learned words, phrases, corrections and compatible preferences are encrypted with DPAPI locally and Argon2id + AES-256-GCM for `.lekbackup` export and Drive uploads; no AI key, OAuth token, proxy password or current field text is included. Sync uses the built-in `lekhok-sync` Google OAuth desktop client automatically so each user signs in with their own Google account (OAuth override fields removed from Settings; build-time env/command overrides remain; built-in secret never stored/logged/synced). The encrypted payload includes learned words/phrases (the point of backup); Phase 4 shares one encrypted `app.lekhok.desktop/lekhok-sync.lekbackup` snapshot per Google account across that account's devices with deterministic merge and folder confirmation. Android has no encrypted export/protection UI yet. | P1 |

### A.3 Reusable text, snippets and clipboard

| # | New gap | Competitor / evidence | Lekhok today | Priority |
|---|---|---|---|---|
| A.3.1 | **Snippet / text-expander engine with triggers** | TypeSeer types an address, sign-off or whole reply from a trigger; SwiftKey supports clipboard shortcuts. | ✗ No snippet model, storage, trigger expansion, management UI or insertion path exists. Prediction learns words/phrases but cannot store a user-authored reusable block. | P1 |
| A.3.2 | **Dynamic snippet placeholders and fill-in forms** | TypeSeer supports `{date}`, `{time}`, `{clipboard}`, `{input:Name}` and `{cursor}`. | ✗ None. | P2 |
| A.3.3 | **Snippet import, export, and encrypted cross-device sync** | TypeSeer imports from TextExpander/Raycast/Espanso/macOS replacements and syncs through a user-chosen encrypted folder. | ◐ No snippet import/export or user-chosen sync folder. The learned profile now has encrypted `.lekbackup` local backup/restore and one visible shared `app.lekhok.desktop` encrypted Drive snapshot per Google account with deterministic multi-device auto-merge; snippets themselves remain absent. | P2 |
| A.3.4 | **Clipboard history and quick paste** | SwiftKey provides a managed clipboard with saved clips and shortcuts; Gboard/SwiftKey expose clipboard actions from the keyboard. | ✗ There is no clipboard manager. `clipboard_context` is a preference field only and is not wired into prediction. This is distinct from the existing opt-in clipboard-as-context gap in §3.5. | P2 |
| A.3.5 | **Suggest a repeated sentence as a new snippet** | TypeSeer offers text you type often as a new snippet. | ✗ Lekhok learns bounded words/bigrams/trigrams/phrases but has no review flow that turns a repeated sentence into an editable snippet. | P2 |

### A.4 Android keyboard parity

| # | New gap | Competitor / evidence | Lekhok today | Priority |
|---|---|---|---|---|
| A.4.1 | **Glide / gesture typing** | Gboard and SwiftKey both offer swipe typing. | ✗ Every key is a clickable `TextView`; there is no touch-path decoder or candidate ranking for glide input. | P2 |
| A.4.2 | **Mobile voice typing with live partials, punctuation and voice commands** | Gboard adds punctuation while speaking, supports voice editing/commands and keeps the mic on across messages; SwiftKey offers voice typing from the keyboard. | ✗ The Android IME has no microphone button or speech path. Desktop Windows dictation does not cover the mobile keyboard. | P1 |
| A.4.3 | **Keyboard toolbar: emoji, GIF, stickers, translation, clipboard** | SwiftKey’s customizable toolbar includes GIFs, clipboard, translator and stickers; Gboard includes emoji and GIF panels. | ✗ Android has a fixed suggestion strip plus the key area. The roadmap names an emoji row, but there is no toolbar shell, GIF/sticker picker, translator action, or clipboard menu. | P1 |
| A.4.4 | **One-handed, floating, split and resizable keyboard layouts** | SwiftKey supports keyboard resizing; mainstream Android keyboards offer one-handed and floating modes. | ✗ The IME renders a fixed full-width four-row layout and has no resize, one-hand, split or floating mode. | P2 |
| A.4.5 | **Android keyboard accessibility and themes** | SwiftKey publishes a WCAG AAA high-contrast theme, resize options, TalkBack and Explore-by-Touch support. | ✗ Colours are hard-coded in `LekhokImeService.kt`; the Tab and language keys now have content descriptions, but delete/enter do not, and there is no high-contrast/custom theme, keyboard-size control, TalkBack/Explore-by-Touch test, or magnification check. | P1 |
| A.4.6 | **Setup status can disagree with the active IME** | A real device should reflect the selected input method. | ✗ The LDPlayer Android 9 ROM keeps `Settings.Secure.DEFAULT_INPUT_METHOD` on the built-in pinyin IME, so the setup screen can say "enabled but not selected" while Lekhok is the active IME (`dumpsys input_method` is authoritative). Reproduce on hardware before changing the check. | P2 |

### A.5 Accessibility and interaction polish

| # | New gap | Competitor / evidence | Lekhok today | Priority |
|---|---|---|---|---|
| A.5.1 | **Focus visibility, live-region announcements and reduced motion** | Typeahead exposes color-blind-safe colours and display controls; Lightkey sells an accessibility edition. | ✗ No `prefers-reduced-motion` rule exists, only one `focus-visible` rule was found in `styles.css`, and no live-region/status announcement pattern was found for changing suggestions or errors. This is more concrete than the general WCAG audit row in §3.6.8. | P1 |
| A.5.2 | **Emoji suggestions from typed context** | Foretype lists emoji suggestions; SwiftKey learns words, phrases and emoji. | ✗ No emoji candidate model or emoji picker on desktop; Android also lacks the emoji row listed in the backlog. | P2 |
| A.5.3 | **Keyboard sound, vibration and key-preview customization** | Gboard/SwiftKey expose keyboard theme, sound and vibration settings. | ◐ Android requests a fixed haptic constant; there is no app-level sound or vibration setting, and no per-key preview/popup. | P2 |

### A.6 Newly verified release actions

These are additions to, not replacements for, the existing backlog.

1. **Make external app/site/field identity real.** ◐ PID → app ID and semantic UIA field classification are done; the field kind reaches the engine/privacy gate. Still open: browser host, editor role, and live verification on real web/mail/code surfaces.
2. **Harden learned-data storage.** Desktop DPAPI-at-rest encryption, encrypted `.lekbackup` export/import and opt-in encrypted Google Drive backup/sync landed in Revision 38; Android at-rest encryption, key rotation and a documented threat model remain open.
3. **Expand PII detection and add Incognito.** Cover the Keystroke-style detector set and provide a one-click temporary no-learn mode.
4. **Fix overlay robustness.** Add font-family/weight/zoom matching, a caret-unknown bubble or suppression rule, and mixed-DPI/multi-monitor tests.
5. **Add configurable keys and force-suggestion.** Make accept, accept-word, dismiss and suggest-now rebindable and detect collisions.
6. **Ship snippet support before calling the writer feature-complete.** Trigger expansion, variables, import/export and an encrypted sync folder are now table stakes among this comparison set.
7. **Raise Android parity.** Voice input, toolbar actions, emoji/GIF, resizing and accessible themes are the largest user-visible gaps.
8. **Add onboarding and published requirements.** A guided setup/self-test and a public Windows/Android support matrix should precede release.

### A.7 Additional sources checked

- [Lightkey home](https://www.lightkey.io/) — Windows app, Chrome/Edge extensions, 18-word predictions, 80+ languages, offline/private claims, accessibility, sound assistance and metrics.
- [Lightkey integrations](https://www.lightkey.io/integrations) — native Windows apps plus Chrome/Edge web-app coverage.
- [Lightkey technical support PDF](https://lightkey.blob.core.windows.net/documents/Lightkey.TechnicalSupport.pdf) — documents mixed display-scaling alignment limitations.
- [Typeahead features](https://www.typeahead.ai/features) — configurable keys, app-font/zoom matching, bubble fallback, per-app learning, styles and next-sentence behaviour.
- [Typeahead compatibility](https://www.typeahead.ai/compatibility) — email To/Subject exclusions, opt-in code/terminal surfaces, password-manager/finance exclusions and remote-desktop limitations.
- [TypeSeer](https://typeseer.com/) — snippets, dynamic placeholders, import/export, encrypted folder sync, offline dictation/translation and local storage wording.
- [TypeSeer for Windows](https://typeseer.com/windows/) — snippets, app exclusions, spelling corrections and administrator-window limitation.
- [Foretype](https://foretype.app/) — rebindable/force shortcuts, per-app or per-domain controls, mid-line completions, emoji suggestions, bring-your-own GGUF, Windows requirements and Linux testing status.
- [Keystroke](https://www.keystroke-app.com/) — 16 PII detectors, custom privacy rules, live privacy inspector, DPAPI use, per-app learning and sub-300 ms claim.
- [Microsoft SwiftKey](https://www.microsoft.com/en-us/swiftkey/) — toolbar, GIFs, clipboard, translator, stickers, voice, Flow/glide typing and multi-language typing.
- [SwiftKey clipboard](https://support.microsoft.com/en-us/swiftkey-keyboard/how-does-the-clipboard-work-with-microsoft-swiftkey-keyboard) — saved clips and clipboard shortcuts.
- [SwiftKey Incognito](https://support.microsoft.com/en-au/swiftkey-keyboard/how-does-incognito-mode-work-on-your-microsoft-swiftkey-keyboard) — temporary no-learning mode and automatic private-field handling.
- [SwiftKey accessibility](https://support.microsoft.com/en-gb/swiftkey-keyboard/accessibility-in-microsoft-swiftkey-keyboard) — high-contrast theme, resizing, TalkBack and Explore-by-Touch.
- [Gboard setup](https://support.google.com/gboard/answer/6380730?hl=en) — glide typing, text correction, voice typing and language/layout selection.
- [Gboard keyboard guide](https://support.google.com/gboard/answer/2842292?hl=en) — emoji/GIF panels, handwriting and key-hold options.
- [Gboard advanced voice typing](https://support.google.com/gboard/answer/11197787?hl=en) — live dictation, punctuation, voice commands and voice editing.
- [Gboard glide typing](https://support.google.com/gboard/answer/2811346?hl=en) — swipe-to-type behaviour.
- Repository evidence re-checked: `desktop/src-tauri/src/assist.rs`, `desktop/web/main.js`, `desktop/web/styles.css`, `core/src/privacy.rs`, `core/src/profile.rs`, `android/app/src/main/java/com/lekhok/keyboard/LekhokImeService.kt`, `BilingualEngine.kt` and `docs/environment.md`.

---

## Appendix B — Implementation audit after the bilingual assist pass

**Audit date:** 2026-11-21. Existing gap entries are preserved. This appendix records what is now implemented, what remains, and the evidence used to verify the change.

### B.1 Requirements implemented in this pass

| Requirement | Status | Implementation evidence |
|---|---|---|
| **English + Bengali suggestions without hard-locking one language** | ✅ Implemented in the core; ◐ one ghost/primary suggestion is shown in the external overlay | `Predictor::next_bilingual` now keeps the caret language first and returns candidates from the other script with a score penalty. `Engine::predict` uses it when `Language::Auto` is selected. The external assist path now requests `Language::Auto` instead of locking the whole mixed document to the first script found. |
| **Ghost suggestion from the focused text, not just a short word** | ✅ Implemented | The UIA reader keeps the current line plus a 600-character backward context window where the provider exposes character ranges, with a word-range fallback. Value-only fields and Scintilla also retain preceding context. |
| **At least 100 characters of current-focus context** | ✅ Implemented where the field exposes text | `FOCUS_CONTEXT_CHARS = 600`; UIA uses `TextUnit_Character` with `-600` first. Value controls retain up to 1,200 preceding characters. The internal editor sends a bounded 600-character focus window plus 1,200 characters of earlier context. |
| **English/Bengali spelling correction** | ✅ Local spelling path extended | Added high-confidence English and Bengali typo pairs, context-aware bigram scoring for spelling candidates, and the existing edit-distance pass. The internal editor and Android IME both use local spell correction. |
| **English/Bengali grammar correction** | ✅ Local path extended; ◐ rule-based, not a full parser | Added pronoun `i → I` correction, `they/we/you is → are`, `he/she/it are → is`, context-scored spelling, and Android grammar rules for contractions, repeated words, agreement, `your welcome`, `their is`, `should of`, `alot`, and Bengali case-marker slips. |
| **Skip private field roles outside the editor** | ✅ Implemented with conservative metadata classification | `classify_field_text` now identifies password, email/recipient/To/CC/BCC/Subject, URL/address bar, number/phone/card/OTP, code-editor and chat/message roles. The detected field kind reaches `Engine::predict` and the AI privacy gate instead of passing `Normal` unconditionally. |
| **Use local or BYOK AI for correction and continuation** | ✅ Implemented | The optional assist path sends the current text plus read-only surrounding context to the configured local or BYOK endpoint. The prompt explicitly supports English, Bengali and mixed-language text. |
| **AI should not wait eight seconds** | ✅ Implemented | Replaced the global eight-second cooldown with a 520 ms idle gate and a 1.1 s minimum interval between distinct snapshots. Local prediction still paints immediately; AI refines asynchronously. |
| **AI must receive useful context without repeating/rewriting it** | ✅ Implemented | `AiActionRequest` now carries optional read-only `context`. The request checks both text and context for secrets, includes context in the prompt, and instructs the model not to repeat it. |
| **Mid-line completion must preserve the suffix** | ✅ Implemented for local and AI offers | Existing suffix checks remain, and AI offers now carry the same suffix and `allow_replace` state as local offers. A changed or stale suffix prevents application. |
| **Privacy gate must cover context and AI** | ✅ Implemented | `Engine::predict` privacy-checks the surrounding context as well as the text before the caret. The assist AI path independently checks the app, semantic field kind, app disable state and combined context/text before making a request. |
| **Android should not be limited to raw completion** | ✅ Local grammar suggestions added | `BilingualEngine` emits a nearest grammar correction ahead of next-word candidates; acceptance replaces only the corrected tail and avoids adding an unnecessary extra space after punctuation or an existing trailing space. |
| **Internal editor performance on long documents** | ✅ Implemented | The editor now sends a bounded focus window and prior context instead of the entire document before the caret on every prediction. |

### B.2 Still open after this pass

These are not removed from the gap analysis; they remain real gaps or unverified areas.

> Historical snapshot from 2026-11-21. Item 1 was subsequently addressed by
> the TSF work recorded in Appendix D; the other items retain their stated
> verification limits unless a later revision says otherwise.

1. **Direct Bengali key-to-glyph input in other Windows apps.** Addressed by the TSF work recorded in Appendix D; the broad host matrix, clean-profile install and 32-bit/elevated/secure-desktop proof remain open. This pass improved prediction, correction and AI continuation.
2. **External overlay alternatives.** Addressed 2026-12-04: the OS-wide ghost keeps the engine's best three offers and cycles them with `Alt+→`, with a `1/3` badge. A list/panel and a clickable alternatives menu are still open.
3. **Spelling/grammar quality is still not benchmarked.** Local corrections are high-confidence rules plus a small learned dictionary. No 500-case precision/recall corpus or p95 correction benchmark exists yet.
4. **PII coverage is still narrower than Keystroke’s published 16 detectors.** Context and field-role checks help, but emails, phone numbers, OTPs, SSNs, IBANs, JWTs, bearer tokens, API keys and private-key blocks are not all detected by `contains_secret`.
5. **Profiles remain plaintext JSON / Android SharedPreferences.** Encryption, migration and secure export are still open.
6. **Snippets, clipboard history, browser extensions, per-app management UI and accessibility work remain open.** See §A.1–A.5.
7. **Real-surface compatibility is still unverified.** The new field classifier and 600-character UIA context were unit-tested, but not live-tested in Word, Gmail, Notepad, Slack, Teams, VS Code, remote desktops or mixed-DPI monitors.
8. **Android has no true inline ghost line in other apps.** It now has local grammar/spell candidates in the suggestion bar, but not desktop-style ghost text inside arbitrary Android fields.
9. **Android voice, toolbar, glide typing and accessible themes remain open.** See §A.4.
10. **No end-to-end or soak test exists for the new AI timing path.** AI requests are tested at the request-shaping level, not against a live local/cloud endpoint under typing load.

### B.3 Verification record

> Historical record from this pass; current counts are in Appendix D.

| Check | Result |
|---|---|
| `core` tests | **93 passed, 0 failed, 1 ignored** |
| `desktop/src-tauri` tests | **16 passed, 0 failed** |
| TypeScript build (`npm run build`) | **passed** |
| Android debug APK (`:app:assembleDebug`) | **passed**; APK produced at `android/app/build/outputs/apk/debug/app-debug.apk` |
| Desktop debug build in an isolated target directory | **passed** |
| Live Word/Gmail/Notepad UI compatibility | **not performed in this pass** |
| Android physical-device/IME interaction test | **not performed in this pass** |

### B.4 Main files changed in this pass

- `core/src/predictor.rs` — bilingual candidate generation, script scoring and context-aware spelling.
- `core/src/engine.rs` — Auto bilingual prediction, context privacy gating, correction ordering and app-disable helper.
- `core/src/grammar.rs` — additional high-confidence English grammar rules.
- `core/src/ai.rs` — read-only context in AI requests, bilingual/mixed-language assist prompt and context secret checks.
- `desktop/src-tauri/src/assist.rs` — semantic field classification, 600-character focus context, context-aware AI refinement, faster AI timing, suffix-safe AI offers and AppDisable/privacy checks.
- `desktop/src/main.ts` — bounded editor focus/context windows.
- `desktop/web/index.html` — updated Write-anywhere and AI setup wording.
- `android/app/src/main/java/com/lekhok/keyboard/BilingualEngine.kt` — local grammar corrections for English and Bengali.
- `android/app/src/main/java/com/lekhok/keyboard/LekhokImeService.kt` — correction-aware acceptance spacing.

---

## Appendix C — 2026-11-22 code-level phase batch

This batch adds code and local evidence. It does not claim a phase is done when
the remaining work needs a model, an SDK, licensed data, a device, or a UI pass.

### C.1 New code and gates

| Area | Artifact | Local evidence | Still open |
|---|---|---|---|
| Phase 0 | `core/src/metrics.rs`, `bench/src/bin/paint_report.rs`, desktop `record_paint`/`paint_metrics` + webview caller, `bench/corpora/manifest.json` | Unit tests; manifest test; 3 paint tests; `npm run build` + 20 desktop tests | Real paint/battery traces; licensed corpora |
| Phase 1 | `core-ffi/examples/full_golden.rs`, `bench/conformance/full.json`, Android `core_full.json`, `FullCorpusInstrumentedTest` | 175 prediction + 50 grammar cases generated; Android test compiles; full corpus passes 1/1 on all five device classes (2026-12-04) | Closed |
| Phase 2 | `core/src/digest.rs`, `model_manager.rs`, `tier1.rs`, `models/tier1-linear-v1.json`, `bench --bin ablation` | Model-manager/Tier1 tests; 0.0 top-1 delta; shadow-only | Trained backend, accuracy lift, real runtime |
| Phase 3 | `core/src/langpack.rs`, `bench/corpora/languages.jsonl`, `bench --bin langpacks` | 60 synthetic cases, 100% classified accuracy/coverage | Licensed data, neural LID, real scores |
| Phase 4 | `core/src/style.rs` | Style/snippet/undo tests | GEC, settings wiring, A/B |
| Phase 5 | `desktop/src-tauri/src/site_rules.rs`, window-title plumbing, CSP, paint commands, `desktop/web/keyboard.html`, `desktop/src/keyboard.ts`, `windows-ime/scripts/remove-user-profiles.ps1` | Desktop Rust 260/5 ignored; live Lekhok Keyboard checks pass in Notepad, Chrome and WinForms normal/read-only/password/blocked hosts; non-activating real mouse typing; installer excludes TSF payload/hooks and verifier asserts absence; legacy tests 23 pass | Live Gmail UIA, 64-bit Word, clean-profile admin-free installer, 32-bit/elevated/secure-desktop keyboard matrix, Verified workflows |
| Phase 6 | `platforms/macos/`, `platforms/linux/` | None | SDK builds and platform tests |
| Phase 7 | `platforms/ios/` | None | Xcode build and device matrix |
| Phase 8 | `deny.toml`, `scripts/audit.ps1`, `scripts/sbom.ps1`, `scripts/sbom-review.mjs`, `scripts/contrast-audit.mjs`, `scripts/reproducible-build.ps1`, reduced-motion/ARIA | `cargo deny check` PASS; SBOM review PASS; automated WCAG contrast PASS; reproducible build PASS (Appendix H) | Manual WCAG audit, 80+ languages |
| Phase 9 | `bench/src/bin/ab_report.rs`, `scripts/promote-model.ps1` | Harness paths | External A/B, published scorecard |

### C.2 New or changed gaps

1. **Tier 1 is not useful yet.** The linear model changes shadow rankings but is
   deliberately blocked from the visible list; held-out top-1 remains 7.5%.
2. **20-pack LID is synthetic.** 100% on 60 hand-authored cases is a floor and a
   regression check, not a product-quality claim. Shared Malay/Indonesian words
   are still ambiguous.
3. **Full corpus device evidence is recorded (2026-12-04).** The snapshot and
   Android test exist and pass 1/1 on all five classes (Appendix G.3). What is
   still missing is real-app WhatsApp/Chrome end-to-end use and on-device
   latency/memory numbers.
4. **Gmail rules are unit-tested, not live-tested.** The UIA title/role signals
   need a real Chrome/Gmail pass before the row can move to Verified.
5. **CSP runtime is unverified.** A restrictive policy can break a screen that
   worked with `null`; every desktop screen must be exercised.
6. **Platform scaffolds do not build here.** macOS/Linux/iOS need their SDKs and
   a core static library/C ABI.
7. **Assurance tooling had not run (closed 2026-12-04).** `cargo-deny`, the
   SBOM review, the automated contrast audit and the reproducible-build compare
   now pass; see Appendix H. The manual WCAG audit and 80+ languages remain.
8. **A/B and promotion are not exercised.** No external participant data, no
   canary deployment, no rollback drill.
9. **Desktop paint caller and editor trace are in place.** The webview samples
   1 in 8 keystroke-driven paints and records after `requestAnimationFrame`.
   A real editor trace (69 samples, p95 33.7 ms, p99 37.1 ms, 40 ms budget
   PASS) is checked in; native OS-keystroke→ghost and external UIA traces are
   still missing.
10. **TSF installer bundling now passes on the host.** Host install/reinstall
    `/S` exit 0; both profiles and input tips registered. Uninstall removed
    HKLM/HKCU/profile/tips; the IME folder remained while a loaded DLL held it.
    Clean-profile install, Gmail, and 64-bit Word remain unverified.
11. **Windows Sandbox is not a valid TSF registration target.** Attempts 1–3
    failed at registration even after 64-bit relaunch and 64-bit `regsvr32`.
    Use a full Windows VM or host for this gate. The host path now passes
    install/uninstall; Notepad, WPS 64-bit, and Chrome contenteditable show
    Bengali. Gmail/Word/clean profile remain pending.
12. **English TSF suggestions are implemented; live UI check pending.** The
    English profile, `ITfCandidateListUIElement`, tooltip fallback, Tab accept,
    prefix-aware `ReplaceSession`, and 15 TSF tests exist. The host input-profile
    switch did not respond to injected Win+Space, so Notepad/Chrome remain
    untested and the Windows English workflow is not Verified.

### C.3 Recorded test counts

```text
core library:  145 passed, 1 ignored
mobile core:   128 passed
ffi:            12 unit + 2 conformance passed
desktop:        20 passed
windows-ime:    13 passed
bench:          10 passed
LID 20-pack:    60 synthetic cases, 100% classified-token accuracy
ablation:       0.0 top-1 delta, gate PASS, shadow-only
android:        assembleDebug + compileDebugAndroidTestKotlin PASS
installer:      2.98 MiB; tsf-payload + hooks present; SHA256 7F89B88B...FE26; install test pending
paint:          editor trace 69 samples; p95 33.7 ms, p99 37.1 ms; 40 ms budget PASS
```

---

## Appendix D — 2026-11-24 completed Windows slice

This appendix records the completed Windows work without promoting component
checks to workflow compatibility or release claims.

### D.1 Evidence recorded

| Area | Completed evidence | Still open |
|---|---|---|
| Bengali TSF input | Bijoy Classic Unicode replaces the behavior behind persisted `unibijoy`; the TSF GUID is unchanged. Live Notepad codepoint checks passed for **কি, কো, আ, ক্ত**, including pre-base vowels, `g` conversion, conjuncts/reph/phalas, exact Backspace, and no AltGr. Avro and English passthrough pass. | Word, Gmail, 32-bit hosts, elevated windows, secure desktop, clean-profile install |
| TSF artifact integrity | Installed/staged release DLL SHA-256 `A7928D76D0C5ACF4A8F5E02CF059A36384756FEBC9D545C5BA66DCAC4A0D542D`; English profile code present; `status.ps1` summary corrected; bundle verifier fails on stale payload | Signed installer; clean-profile install/uninstall/rollback; live English candidate UI |
| Installer bundle | Unsigned NSIS preview 4,943,136 bytes, SHA-256 `7991E8440D894E14D1775BDE2C6994F58894912DEDD2D3F65F40BF6EF50957EC`; TSF bundle verifier PASS; llama.cpp DLLs, license and source manifest present | Clean-profile install/uninstall/rollback; publisher signing |
| OpenCode BYOK | One provider with Zen/Go lanes, separate official URLs/models, one shared key, schema-2 migration, `x-opencode-session`, and User-Agent. Public catalog discovery passed: Zen 108, Go 37 models. | Live authenticated inference: no user key supplied |
| Windows local model | `.lekhokmodel` import/store/select/remove matches Android; bundled llama.cpp `v1.0.0` (`b1b770d`) x64. Real English/Bengali inference smoke passed in 184.68 s. | Model-manager UI, RSS/battery, ARM64, publisher signatures, quality corpus |
| Caret AI icon | Native non-activating overlay; 21 unit tests + native window contract pass; live Notepad visibility/focus/click pass | Full app matrix and sensitive-field UI check |

Official OpenCode endpoints in the implementation are:

- Zen inference: `https://opencode.ai/inference/openai/v1`
- Go inference: `https://opencode.ai/inference/go/openai/v1`
- Zen catalog: `https://opencode.ai/inference/v1/models`
- Go catalog: `https://opencode.ai/inference/go/v1/models`

### D.2 Final gate record

> Historical 2026-11-24 record. Current counts are in
> `docs/implementation-status.md` (core 156/2 ignored, desktop 44/1 ignored,
> npm 3; bench p95 0.005 ms on 2026-12-04).

```text
core:          158 passed, 2 ignored
mobile core:   134 passed
desktop:       32 passed, 1 ignored; real-model ignored test passed separately
windows-ime:   23 passed
caret:         21 passed
FFI:           12 unit + 2 conformance passed
npm:           3 passed
Android:       debug build passed
bench:         PASS; engine p95 0.779 ms
installer:    unsigned NSIS 4,943,136 bytes; SHA-256 7991E844...0957EC; bundle PASS
fmt/parse:     passed
```

### D.3 Release truth

- No compatibility workflow is **Verified**.
- Publisher signatures and live authenticated BYOK inference are not claimed.
- A clean-profile install is not claimed.
- The v0.2 gate remains unmet.


## Appendix E - 2026-11-25 remove seed dictionaries

### E.1 Change

Built-in seed dictionaries (`COMMON_WORDS`, `EXTRA_WORDS`, `BENGALI_WORDS`,
`SEED_LINES`) and `Predictor::merge_seed()` were removed from `core/src/predictor.rs`.
`Engine::apply_profile` no longer merges seed words into a loaded profile.
Grammar rules and `HIGH_CONFIDENCE_FIXES` remain.

### E.2 Evidence

- `core`: 156 passed, 0 failed, 2 ignored
- `core-ffi`: 12 unit + 2 conformance passed
- `desktop/src-tauri`: 32 passed, 1 ignored
- `windows-ime`: 23 passed
- mobile core (`--no-default-features`): 132 passed
- `bench --check`: PASS (next-word floors reset to 0; typo/grammar/lid gates unchanged)
- conformance snapshots regenerated (`sync-conformance.ps1`, `sync-full-conformance.ps1`)

### E.3 Impact

Tier 0 starts empty on a fresh install and learns only from the writer's own text.
Offline ghost inline therefore depends on learned text or the optional AI model.

---

## Appendix F — 2026-12-04 ghost-inline parity audit

Compared `desktop/` against Foretype, TypeSeer, Lightkey and Typeahead on
ghost-inline completion and model integration only (pricing and billing
excluded). The table records what this change closes in code; none of it is a
**Verified** UI result.

### F.1 Closed in code (unit-tested, live UI check pending)

| Gap vs competitors | Fix |
|---|---|
| Accept keys were hard-coded to Tab, → and Esc | `acceptKey`, `wordKey`, `dismissKey` settings; hook reads atomic bindings. Defaults unchanged; Enter, ` and none are selectable; a conflicting pair falls back to Tab/→/Esc on save |
| No ghost appearance control | Opacity 35–100 %, bold, and seven color-blind-safe palettes (`slate`, `blue`, `teal`, `green`, `amber`, `violet`, `rose`) each with light and dark values, plus Auto. Key hint now names the configured accept key |
| No suggestion-length choice | `short` (80 chars), `medium` (480, previous default) and `long` (900). A continuation is clamped at a word boundary before the offer is stored, so the drawn ghost and Tab's result are identical |
| One fixed model delay | `instant` (250 ms), `balanced` (520 ms, previous default) and `pause` (900 ms) gate only the model layer. Tier 0 still paints on the first stable tick |
| No incognito | `assistIncognito` stops every model call (local and remote) while Tier 0 keeps working. Explicit AI Assist remains user-initiated |
| Ghost model path only used the configured remote endpoint | `assistAiSource` selects `local` (verified `.lekhokmodel` pack through `LocalModelRuntime`, single-flight, RAM/language/capability gates, idle unload, no socket) or `remote` (existing BYOK). Both use the same Assist prompt and `merge_ai` policy; local output passes `clean_local_output` |
| Ghost copied only the host font size | `UIA_FontName`, `FontWeight`, `IsItalic`, `IsUnderline` and `FontSize` are read from the caret range and sanitised for CSS; point sizes convert to pixels. A provider that reports nothing falls back to the caret box. A separate zoom factor is not read |
| PII inside prose still reached the model | `prose_has_sensitive_data` stops every model call (local and remote) when the focused line or reference carries a link, an email address, a 13+ digit card/account run, or a 32+ character opaque token. Tier 0 completions are untouched; `@mention` is deliberately allowed |

### F.2 Still lacking after these changes

1. **Bubble fallback.** When the inline ghost would overlap existing content the
   overlay shows a fix label, but there is no floating bubble placement mode.
2. **Screen and clipboard context.** The model still receives only the focused
   line plus up to 600 characters of preceding text; clipboard context is absent.
3. **Type-to-steer, per-app tone/style, and next-sentence readiness.** Not wired
   to the ghost path.
4. **Snippets with `{date}`, `{time}`, `{clipboard}`, `{input:Name}`, `{cursor}`.**
   A core snippet table exists but is not exposed in desktop Settings.
5. **Double-accept.** `Ctrl+Alt+F` reviews the line and `Ctrl+Alt+G` forces the
   inline ghost; Tab-Tab sentence accept remains open.
6. **Streaming local ghost.** The local pack returns one completed line after
   inference; tokens are not painted as they arrive.
7. **Multiple suggestions and cycling.** Only the first engine suggestion is offered.
8. **Arbitrary GGUF import.** Only signed `.lekhokmodel` packs are accepted.
9. **Hardware recommendation in the ghost settings.** The model manager reports
   RAM/disk, but the ghost sheet does not recommend a pack.
10. **Live UI verification.** Notepad, Word, Chrome/Gmail and WhatsApp ghost,
    accept, undo, stale-offer and new key bindings have not been run in a real app.

### F.3 Evidence

```text
desktop cargo test: 37 passed, 0 failed, 1 ignored (was 35; +2 new tests)
npm run build:      tsc PASS
npm test:           3 passed
UI verification:    not run; no workflow row becomes Verified
```

---

## Appendix G — 2026-12-04 Gate 1 automatable gate

Local code/build gate on Windows 11 Pro 10.0.26200, branch
`feat/remove-seed-dictionary`, Rust 1.100.0, Node 26.13.0, JDK 21. Independent
Cargo jobs ran in parallel with isolated `target-parallel/*` dirs.

### G.1 Passed

- Core: **156 passed / 2 ignored** (`--all-targets`); ignored tests hit public
  OpenCode Zen/Go endpoints.
- Bench `--check`: **PASS**; 175 samples, p50 0.002 ms, p95 0.005 ms, p99
  0.014 ms; typos/grammar 100%; LID 99.1%. **Next-word top-1 0.0%** because the
  floors were reset to 0 with the seed removal (Appendix E) — the empty-Tier-0
  state, not the earlier 7.5% held-out number.
  - **Read this PASS narrowly.** The 2026-12-04 run measured `next` (137
    cases), `heldout` (40) and `english next` (59) all at top-1 0.0%, top-3
    0.0%, MRR 0.000, and `domains` at 0.0% average. `bench/thresholds.json`
    holds `nextTop1`, `nextTop3`, `nextMrr`, `keystrokeSavings`, `heldoutTop1`,
    `englishTop1` and `englishTop3` at `0.0`, so those assertions cannot fail.
    The gate still proves the engine runs, the corpora are intact, and the
    typo (0.9/0.6), grammar (0.8), LID (0.95) and latency (10 ms) floors hold.
    It proves nothing about next-word quality.
  - The live 7.5% held-out and 96.6% English figures were seed-derived and are
    now pre-removal reference values only. Phase 2's "+10 points over Phase 1"
    target must name the baseline it is claimed against until a post-removal
    Phase 1 baseline is recorded on a warm learner profile. Reconciled in
    `implementation-plan.md` and `bench/README.md` on 2026-12-04; no code,
    test, or threshold was changed.
- FFI: **12 unit + 2 conformance passed / 1 ignored**.
- Desktop: `npm run build` PASS; **37 passed / 1 ignored**; the ignored real-GGUF
  smoke was not run because no `LEKHOK_TEST_MODEL_PACK` is present.
- Windows TSF IME: **23 passed**; release DLL built.
- Mobile core: **132 passed**.
- Caret icon: **21 unit tests passed**; ignored native-window contract re-run
  with `--ignored` and passed.
- `npm test`: **3 passed**.
- Android `:app:assembleDebug` (JDK 21): **BUILD SUCCESSFUL**.
- Android full corpus in `FullCorpusInstrumentedTest`: **1/1 passed on all five
  classes** — see G.3.
- All six Cargo `fmt --check` gates: **PASS**.
- PowerShell parse over all 23 `*.ps1`: **0 failures**.
- `verify-tsf-bundle.ps1`: **PASS**; installer `Lekhok_0.1.3_x64-setup.exe`,
  SHA-256 `A6267E43BA0E39E50D14E403E66D919D14DB353F3AE946B0EC47332CF77D7453`,
  payload/release SHA-256 `3068EB28C883A2B24F16C72ABC748D8DC5FD4A3005B39C045B3327E9BC8566C2`.
- Android privacy guard: **PASS**.

### G.2 Not run / still open

- Every manual/physical Gate 1 item: clean-profile TSF install → UAC →
  profiles → uninstall/rollback; Notepad/Gmail/Word ten checks; direct-Bengali
  host matrix (64-bit Word, Gmail/Chrome, 32-bit, elevated, secure desktop);
  live TSF English candidate UI; caret-icon app/password matrix; authenticated
  BYOK Zen/Go; Phase 2 runtime gates; licensed corpora; release signing.
- Manual WCAG 2.2 AA audit (focus order, target size, screen-reader scripts).
  The automated contrast gate passed — see G.4 — but WCAG 1.4.11 also needs
  the border judgement calls in G.4 and the manual checks cannot be automated.
- The 80+ language gate.

### G.3 Android full-corpus device run (2026-12-04)

The Gate 1 blocker was that `FullCorpusInstrumentedTest` failed on API 26 with
`count @ 0 expected:<0> but was:<1>` for `en_next.jsonl` case
`"Thank you for your "`. Root cause was **stale checked-in artifacts, not a
core regression**:

- `android/app/src/main/jniLibs/{arm64-v8a,armeabi-v7a,x86_64}/liblekhok_core_ffi.so`
  were last committed on 2026-11-22, before the 2026-11-25 seed removal
  (commit 75a7dc2 changed `core_full.json` but not the `.so` files; no CI job
  rebuilds or stages them). The device therefore still ran a core with seed
  dictionaries and returned one suggestion where the post-removal snapshot
  expects zero.
- `android/app/src/main/java/com/lekhok/core/lekhok_core_ffi.kt` was also
  stale: it lacked `predictInner` (from `37a6336`) and carried a different
  `predict` API checksum, which a rebuilt library rejects at load.

Fix: rebuilt all three ABIs with
`cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o ../android/app/src/main/jniLibs build --release`
(the body of `scripts/build-android-core.ps1`, run without the
execution-policy flag its invocation would need) and regenerated the Kotlin
bindings with `uniffi-bindgen generate --library target/release/lekhok_core_ffi.dll --language kotlin`.
Both are now in sync with core at this branch tip.

Results, JDK 21, one emulator at a time (shared adb/Gradle state, so serial):

| Device class | Image | Result |
|---|---|---|
| API 26 phone | Android 8.0.0, x86_64 (`Lekhok_API26`) | 1/1 passed |
| API 30 phone | Android 11, x86_64 (`Lekhok_API30`) | 1/1 passed |
| API 34 phone | Android 14, 2 GB (`Pixel_8`) | 1/1 passed |
| API 34 tablet | Android 14, 2560×1600 (`Lekhok_Tablet`) | 1/1 passed |
| API 34 low-RAM | Android 14, `-memory 1024`, 990 MB `MemTotal` (`Pixel_8`) | 1/1 passed, 8.651 s |

Each run replays the same 175 prediction + 50 grammar snapshot through the
shipped UniFFI surface and asserts exact equality, so "passed" means zero
conformance drift on that device, not a smoke check.

**Residual risk, now guarded:** the same drift is why this shipped unnoticed.
`scripts/check-android-core-sync.mjs` plus `android/core-artifacts.json` now
record a hash of `core/src`, `core-ffi/src`, both manifests and
`core-ffi/Cargo.lock` (the lock that fixes the library's dependency graph), the
hash of the checked-in Kotlin bindings, and the hash of each `.so`, and the CI
job `android-core-sync` fails when any of them moves without a refresh. The same
job re-runs `uniffi-bindgen` and fails on a bindings diff, so the FFI surface
cannot change while the checked-in bindings stay behind.

The guard fired on its first post-merge commit, `d696dab`, which added
`license = "MIT"` to `core-ffi/Cargo.toml` without refreshing the provenance.
That was correct behaviour for a hashed input but not a stale binary: rebuilding
all three ABIs from `d696dab` produced `.so` files byte-identical to the
recorded ones (`739f9812…`, `27d577b1…`, `de5c5ed7…`) and `uniffi-bindgen`
produced an identical bindings file, so the five-class evidence still applies to
the recorded bytes and only the source fingerprint was re-recorded. A
metadata-only manifest edit therefore still costs a rebuild-and-re-record cycle;
the guard deliberately does not try to decide which manifest fields are inert. A
one-line edit to `core-ffi/Cargo.lock` also fails the guard (probe run
2026-12-04, exit 1; restored, exit 0). What the guard still does **not** do:
rebuild the `.so` files, so a deliberate `--update` after a real build is still
trusted, and it never runs on a device. The five-class
`FullCorpusInstrumentedTest` remains the proof that a rebuild is correct. The ARM
ABIs (`arm64-v8a`, `armeabi-v7a`) were rebuilt alongside `x86_64`, but all five
runs used x86_64 emulators, so ARM device execution of the refreshed artifacts
is still unproven.

No compatibility row moves to **Verified** from this gate.

### G.4 Assurance gates (2026-12-04)

The four Phase 8 assurance gates had only scripts, never a run. All four now
run to a recorded result with `cargo-deny` 0.22.3 on this machine.

| Gate | Command | Result |
|---|---|---|
| Dependency policy | `cargo deny check` on `core`, `core-ffi`, `bench`, `desktop/src-tauri`, `windows-ime` | **PASS** — advisories, bans, licences, sources clean on all five manifests |
| SBOM review | `scripts/sbom.ps1` then `node scripts/sbom-review.mjs` | **PASS** — 781 components, 532 unique, 5/5 manifests, 0 unlicensed, 0 outside the allow-list, 149 multi-version informational |
| WCAG contrast (automated) | `node scripts/contrast-audit.mjs` | **PASS** — 87 token pairs across `:root`, `[data-theme="light"]`, `[data-theme="colorful"]`; 0 below threshold; 6 for manual 1.4.11 judgement |
| Reproducible build | `scripts/reproducible-build.ps1` | **PASS** — two clean release builds of `lekhok_ime.dll` byte-identical, SHA-256 `41E9B6B885BD32CD01BB27EB4FF1764FEEA8BEF2E292E1782BC550C63068F6C9` |

Remediations required to reach those results — each is a real defect, not a
policy relaxation:

- **Advisories.** `url` 2.5.8 → 2.5.9 (RUSTSEC-2026-0592), `cookie`
  0.18.2 → 0.18.3 (RUSTSEC-2026-0594), `zip` 2.6.1 → 9.9.0
  (RUSTSEC-2026-0367, -0368, -0369, -0429, -0545, -0548; all patched ranges
  confirmed against the RustSec entries). The `zip` major bump needed one
  source change in `desktop/src-tauri/src/local_model.rs`: zip 9 returns
  `Result<Cow<'_, str>, ZipError>` from `ZipEntry::name()`, so the caller now
  binds it with `map_err` before matching. The model-pack reader still rejects
  encrypted entries, still requires exactly `manifest.json` and `model.bin`,
  and still never calls `extract`.
- **Licence policy.** `webpki-roots` (via `ureq`) ships Mozilla root-store data
  under `CDLA-Permissive-2.0`, now on the `deny.toml` allow-list with the
  justification recorded inline. `deny.toml` also gains
  `allow-wildcard-paths = true` for the workspace-local path dependencies;
  `lekhok-desktop` and `lekhok-ime` needed `publish = false` before that
  exemption applied to them.
- **Crate metadata.** `lekhok-core-ffi`, `lekhok-bench` and `lekhok-desktop`
  had no `license` field and failed the licence check as unlicensed; each now
  declares `MIT` to match the workspace.
- **Tool invocation.** cargo-deny ≥ 0.22 makes `--manifest-path` a global
  option that must precede the subcommand and has no `--config` flag
  (`deny.toml` is discovered from the working directory). `scripts/audit.ps1`
  was corrected; as written it could not have run the gate at all.
- **SBOM encoding.** `scripts/sbom.ps1` wrote a UTF-8 BOM that every JSON
  consumer rejected; it now writes BOM-free UTF-8, and
  `scripts/sbom-review.mjs` strips a leading BOM defensively.
- **Contrast.** Three light/colorful tokens failed 4.5:1: light `--muted`
  `#64748b` → `#5f6d82` (4.47 → 4.94 on `--bg`), light `--focus-border`
  `#7aa7f2` → `#2563eb` (2.29 → 4.86), colorful `--accent` `#8b5cf6` →
  `#a78bfa` with its `--accent-soft` tint (4.19 → 6.52 on bg, 3.91 → 6.08 on
  surface). White on primary stays 5.17:1.
- **Reproducibility.** The pre-fix delta was exactly 20 bytes in
  `lekhok_ime.dll`: the PE `TimeDateStamp` and the debug-directory/PDB RSDS
  GUID, because rustc does not pass `/Brepro` to the MSVC linker.
  `scripts/reproducible-build.ps1` now adds `-C link-arg=/Brepro`, which
  removes the wall-clock stamp and content-hashes the debug signature.

**Still open, and not replaced by any of the above:** the manual WCAG 2.2 AA
audit (focus order and visibility, target size, screen-reader scripts) and the
six `--line` border pairs (`info: true` in `scripts/contrast-audit.mjs`) whose
1.4.11 compliance depends on the control also carrying a fill or other
non-colour affordance — a human judgement. The reproducible-build result is a
local two-build comparison with path remapping, not a comparison of published
release assets against a rebuild on another machine, and it covers
`lekhok_ime.dll`, not the signed installer or Android artifacts. The bench
`--check` accuracy/latency gate was not re-run for this change: no prediction
code changed, only a lockfile patch to `url`.

No compatibility row moves to **Verified** from this gate.

## Revision 67 (2026-12-24, v0.1.36-preview dedicated keyboard shortcut catalog/table + conflict Force override - Partial)

- **Closed/advanced:** Dedicated shortcuts workspace (left category menu + searchable/filterable right data table, recorder, reset all) backed by `shortcuts.rs` canonical catalog; global/ghost/editor/settings defaults preserved; legacy migration/sync and backup metadata; all global (including formerly fixed) and ghost chords rebindable; conflict warnings + persisted Force override (steals chord/unbinds prior owner); hard OS reserved chords blocked; soft app chords require Force; external global registration fallback/local-only status; editor/settings dispatch via shared bindings; visible ghost hook passes registered globals through lock-free atomics without hiding.
- **Remaining limits:** live named-app table/recording/Force/restart verification pending; caret-menu navigation keys remain fixed UI navigation; no workflow Verified; preview only.
- **Evidence:** core 216/2 ignored, predict_bench 640/210/0 (p50 0.4356/p95 0.9508/mean 0.4702 ms); mobile 163; desktop Rust 228/5 ignored; npm build +117 tests; bench 10+1 + --check PASS (p50 0.003/p95 0.006/p99 0.024 ms), langpacks 100/100, ablation 0.0; FFI 12/1+2; IME 23 + release DLL; caret 23/2 ignored; Android 3-ABI sync 0.1.36-preview + fresh 33 JVM + APK 18,906,041 bytes + privacy PASS; contrast 174/0/12; fmt PASS; verify-version 0.1.36-preview/136; debug exe 29,342,720 bytes.

## Revision 68 (2026-12-24, hook ordering + embedded WebView2 + Chrome NBSP + context privacy - Partial)

- **Closed/advanced:** `assist.rs` commits shown offer state before installing the visible keyboard hook (OpenCode/ghost accept/word/dismiss/cycle fixed; `hook not ready before show` gone). WinUI host focus Pane resolves to focused Edit inside its direct child `msedgewebview2.exe` window (ToolHelp/EnumWindows + UIA focus condition, strict foreground-process ownership); cross-page TextPattern context/whole-field reads are skipped/isolated, using focused compose value for whole-field menu reads. U+00A0 (Chrome contenteditable trailing space) is treated as whitespace for phonetic/typo offers, previous-word fixes, learning triggers and ghost spacing. Core local prediction context tolerates lowercase hex digests (commit hashes) while current-line, AI, local-model and learning/storage secret gates remain strict; opted-out apps stop before UIA text reads/polling. Android 3-ABI `liblekhok_core_ffi.so` rebuilt and `android/core-artifacts.json` updated.
- **Remaining limits / new gaps:** Google Docs/Sheets/Slides canvas surfaces expose no UIA text/caret pattern and remain unsupported without prohibited OCR/screenshot/background capture or permanent hook; Google Keep/Sheets real web UI not live-verified (controlled Chrome `role=textbox` verified); Android five-device `FullCorpusInstrumentedTest` after core sync pending; caret-menu navigation keys fixed; caret icon in WinUI WebView2 hosts not separately verified; no version bump/tag/release; no workflow **Verified**.
- **Evidence:** live debug tests (Windows 11, 29,374,464-byte exe PID 13664 final clean Bengali launch): WhatsApp desktop composer read as `whatsapp.root chars=81 ctx=0 exact=true` after bridge, phonetic offer on `ami `, Tab `hook accept vk=9` + `accept rewrites base_chars=86 replacement_chars=86` restored exact draft hash `f1c52c25e924`; isolated Chrome contenteditable `role=textbox` offered on U+00A0 word end, Tab accepted via clipboard, DOM changed to Bengali; Notepad++ English mode with 40-char hex context read `chars=21 ctx=40`, `offered=True blocked=False`, Tab accepted; OpenCode 0 hook-not-ready/14 hook-accepts after ordering fix; settings restored hash `3471BAD8...`. Gate: core 218/2 ignored, mobile 165, predict_bench 640/210/0 (p50 0.1468/p95 0.2256/mean 0.1363 ms), bench 10+1 + `--check` PASS (175 samples p50 0.004/p95 0.008/p99 0.015 ms; LID 99.1%), langpacks 20/60 100/100, ablation +0.0; desktop Rust 229/5 ignored, npm build +118 tests; FFI 12/1+2; IME 23 + release DLL; caret 23/2 ignored; Android 3-ABI sync source `648da4b7...` + fresh 33 JVM + assembleDebug/AndroidTest SUCCESSFUL (JDK21, APK 18,922,425 bytes SHA-256 `4419c0f98ef0d1e29aa5e95b65f53dd02bd678046531ab890af036373d270399`) + privacy PASS; fmt PASS; verify-version 0.1.36-preview/136.

## Revision 69 (2026-12-24, v0.1.37-preview release prep - Partial)

- **Closed/advanced:** bumped all manifests/Cargo lockfiles and Android 3-ABI native artifacts to `0.1.37-preview` (`version_code=137`), created `docs/release-notes/0.1.37-preview.md`, updated README with the 0.1.37 fix summary, and re-ran the post-bump gate. Release contains the ghost hook-order fix, WinUI/WebView2 WhatsApp bridge, Chrome U+00A0 contenteditable fix, lowercase hex context privacy allowance with strict current-line/AI/storage gates, disabled-app polling skip and v0.1.36 keyboard shortcut catalog/table/Force override.
- **Remaining limits / new gaps:** Google Docs/Sheets/Slides canvas surfaces remain unsupported; Google Keep/real Sheets UI not live-verified; Android five-device `FullCorpusInstrumentedTest` after 0.1.37 sync pending; caret-menu navigation keys fixed; caret icon in WinUI WebView2 hosts unverified; preview unsigned artifacts expected until signing secrets exist; no workflow **Verified**.
- **Evidence:** post-bump core 218/2 ignored, mobile 165, predict_bench 640/210/0 (p50 0.1458/p95 0.1848/mean 0.1260 ms), desktop Rust 229/5 ignored, npm build +118 tests, bench 10+1 + `--check` PASS (175 samples p50 0.002/p95 0.004/p99 0.013 ms; LID 99.1%, typos/grammar 100%), langpacks 20/60 100/100, ablation +0.0; FFI 12/1+2, IME 23 + release DLL, caret 23/2 ignored; contrast 174/0/12 PASS; fmt PASS; verify-version 0.1.37-preview/137; Android 3-ABI sync (`be9e5491...`) + fresh 33 JVM + assembleDebug/AndroidTest SUCCESSFUL (JDK21, APK 18,922,429 bytes SHA-256 `830695ce080c7f1cab1f7471d5678d08eb5f516f51e2828bce63974ee36f6de5`) + privacy PASS. Live debug verification from Revision 68 applies (code identical except version bump); final publication verification pending.

## Revision 70 (2026-12-24, v0.1.37-preview published - Partial)

- **Published:** preview release run `51498615885` from merge commit `2bcd771` (PR #137) at https://github.com/rjruet/compilot-release/releases/tag/v0.1.37-preview; all downloaded assets matched `SHA256SUMS.txt`.
- **Verified assets:** installer 12,001,398 bytes SHA-256 `23b4bca6e7d619a6a894ee06cfe2bbd3b4efbe0a7e00273b358e4500c0b5ca97` (NotSigned); portable ZIP 6,394,893 bytes SHA-256 `eaef4490d8e39fd7ad8b3b38e4a8708c6e5acea6a7a567d36feeae175b4b0f64` containing 18,591,744-byte EXE SHA-256 `8da2fa0da809d5cf4c97690f96642907715bc9630caf66ebf58926009d08cbfe`; APK 20,151,217 bytes SHA-256 `bcaded249394e62be81f0c2245595226402834b7b4f2e124cd5fb85826bf814e`; standalone EXE 18,591,744 bytes same SHA-256, `--build-info` reports `0.1.37-preview`/`gpt-6-luna`/builtin/embedded, Authenticode NotSigned; signing notes `Unsigned preview` (18 bytes SHA-256 `a5ad0c1c...dc8d1a`) and `Debug key (preview only)` (25 bytes SHA-256 `80fdd3e4...29e8e`).
- **Remaining limits:** Google Docs/Sheets/Slides canvas UIA unsupported; Google Keep/real Sheets UI not live-verified; Android five-device `FullCorpusInstrumentedTest` after 0.1.37 sync pending; caret-menu navigation keys fixed; caret icon in WinUI WebView2 hosts unverified; preview unsigned artifacts; no workflow **Verified**; stable release remains blocked by signing/unverified workflows.

## Revision 71 (2026-12-27, Microsoft Word 2007 legacy COM ghost reader - Partial)

- **Closed/advanced:** `desktop/src-tauri/src/legacy_word.rs` adds a strictly isolated read-only Word 2007 COM reader for the `_WwG` document body (UIA exposes no `TextPattern`/`ValuePattern`). It runs on a dedicated `lekhok-legacy-word` worker with an 80 ms bounded wait and 70 ms poll cache (fresh reads for explicit actions/accept validation), gates on foreground `winword` app, focused `_WwG`, Word version `12.0`, `OpusApp` handle/title/caption match, non-read-only/unprotected main-text collapsed selection, bounded before/after ranges, and `Window.GetPoint` caret geometry; no writes, hooks, pixel/OCR, network, or text logging; fail closed. `assist.rs` calls it only from the UIA-miss `None` branch for `winword` + `_WwG`; other apps use unchanged UIA paths. Word compatibility matrix row moved from Blocked to Partial.
- **Live debug evidence (Windows 11; Word 2007 12.0.4518.1014 32-bit; debug exe 29,543,424 bytes PID 13348):** Word temp-doc case 1 read `field target=393280 chars=16 after=0 ctx=0 caret=true exact=true app=winword`, `show alternatives=1 source=local`, synthetic Tab fired `hook accept vk=9` and `accept rewrites base_chars=16 replacement_chars=21: 0 backspaces, insert_chars=5`, result length 44; temp doc closed without saving, existing `Document1` content hash unchanged (`docs=1`), foreground restored. Mid-line temp-doc read captured `field target=393280 chars=15 after=8 ctx=0 caret=true exact=true app=winword` (suffix correctly bounded). Existing `Document1` also produced live Word ghost offers (`field ... chars=132 ... exact=true app=winword`, `offer kind=Sentence`, `source=local`). Google Docs/Slides remain canvas unsupported; Google Keep/real Sheets UI unverified.
- **Gate:** desktop Rust **234 passed / 5 ignored** (+5 legacy_word parser/version tests); npm build + **119 tests** (+1 static isolation/fail-closed test); core `--all-targets` **218 passed / 2 ignored**; mobile core **165 passed**; bench `--check` PASS (175 samples p50 **0.005** / p95 **0.009** / p99 **0.017 ms**; typos/grammar 100%, mismatch next 137); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; `cargo fmt` PASS six manifests; Android privacy guard PASS. (Core prediction/Android native unchanged since v0.1.37-preview; no version bump/tag/release, desktop-only slice.)
- **Remaining limits:** Word 2007 live stale/Esc/cycle/undo/suffix-accept/read-only/protected checks and caret icon remain pending; Excel/PowerPoint 2007 are different surfaces and unsupported; Google Docs/Sheets/Slides canvas surfaces remain unsupported; no workflow **Verified**; preview only.

## Revision 72 (2026-12-27, AI ghost fallback + Word 2007 icon/menu Apply - Partial)

- **Closed/advanced:** `desktop/src-tauri/src/assist.rs` now builds an ordered ghost model chain (configured OpenCode Go lane model first, `gpt-6-luna` fallback), uses a 512-token ghost budget, tries each unblocked candidate once, treats TokenLimit/Empty as a short per-model 60 s cooldown instead of a 30-minute provider pause, blocks auth/quota across candidates, and clears a model's cooldown on success; `core/src/ai.rs` request policy unchanged (no token-escalation retry loop for ghost). `desktop/src-tauri/src/legacy_word.rs` extends the isolated Word 2007 COM worker with a metadata-only caret-icon surface (no document text read), explicit selection read for menu/meaning, a validated whole-field selection for explicit caret-menu Apply (500 ms bounded write timeout), and granular fail-closed labels (read-only, protected, story, selection type, selection range). `assist.rs` wires the metadata path into `read_caret_surface` for `winword`+`_WwG` UIA misses, adds `read_selection_field` legacy selection fallback, and routes Word 2007 whole-field menu Apply through the COM-verified selection then existing injection path. Static regression assertions added in `desktop/test/assist-overlay.test.mjs`.
- **Live debug evidence (Windows 11; Word 2007 12.0.4518.1014 32-bit; debug exe 29,713,920 bytes PID 2640):** auto AI ghost after local miss in temp doc: `field target=393280 chars=40 ... exact=true app=winword`, `AI request model="deepseek-v4.1-flash-fast" max_tokens=512 timeout=5s base_chars=40`, `AI done ok=true first_token=Some(1230) total=1235ms`, `show alternatives=1 ... source=ai`, `hook accept vk=9`, `accept rewrites base_chars=40 replacement_chars=92: 0 backspaces, insert_chars=52`, `clipboard paste chars=52 snapshot=4`, document length 41→93; whole-field menu `scope=field chars=45` + Apply changed `The quarterly report needs a careful review.` → `The quarterly report requires a careful review.` via `clipboard paste chars=47`; selection menu `scope=selection chars=4 selection=true` with `beta`; caret icon visible in writable Word doc, hidden while document Protected, visible again after Unprotect (`visibleBefore=True hiddenProtected=True visibleAfterUnprotect=True`); temp docs closed without saving, `Document1` hash unchanged and `docs=1`, foreground restored.
- **Gate:** desktop Rust **236 passed / 5 ignored** (+2: Word rect bounds, ghost model chain); npm build + **119 tests** (static assertions expanded); core `--all-targets` **218 passed / 2 ignored**; mobile core **165 passed**; predict_bench **640 calls / 210 non-empty / 0 blocked** (p50 **0.1433** / p95 **0.1852** / mean **0.1258 ms**); bench `--check` PASS (175 samples p50 **0.004** / p95 **0.008** / p99 **0.017 ms**; typos/grammar 100%, LID 99.1%, mismatch next 137); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; caret-icon **23 passed / 1 ignored**; `cargo fmt` PASS six manifests; `verify-version` PASS (`0.1.37-preview`); Android privacy guard PASS (desktop-only slice; Android native unchanged).
- **Remaining limits:** Word 2007 stale/Esc with visible ghost/cycle/suffix-accept/undo/selection Apply/read-only live refusal still pending; app compatibility matrix still rows Untested (Slack/Teams/VS Code/elevated/canvas), canvas apps (Docs/Sheets/Slides) and WPS unsupported under policy; no version bump/tag/release; no workflow **Verified**; preview only.

## Revision 73 (2026-12-27, v0.1.38-preview release prep - Partial)

- **Closed/advanced:** bumped all manifests/Cargo lockfiles to `0.1.38-preview` (`version_code=138`), rebuilt/synced Android 3-ABI core (`source_sha256=96329a4b...`), added `docs/release-notes/0.1.38-preview.md` and updated README word/AI section. Release carries the Word 2007 COM ghost/icon/menu slice (Revisions 71-72) and AI ghost fallback/budget fix.
- **Evidence (post-bump):** core 218/2 ignored, mobile 165, predict_bench 640/210/0 (p50 0.1455/p95 0.1900/mean 0.1272 ms), desktop Rust 236/5 ignored, npm build +119 tests, bench `--check` PASS (175 samples p50 0.004/p95 0.009/p99 0.020 ms; LID 99.1%, typos/grammar 100%, mismatch next 137), FFI 12/1+2, Windows IME 23, caret 23/1 ignored, fmt PASS six manifests, verify-version 0.1.38-preview/138, Android 3-ABI sync PASS + fresh 33 JVM tests / 0 failures + assembleDebug/AndroidTest BUILD SUCCESSFUL (JDK21, APK 18,922,425 bytes SHA-256 `e5fcdac1...c3c8b3`) + privacy PASS. Live Word 2007/normal gate evidence from Revision 72 applies (code identical except version bump).
- **Remaining limits:** Word 2007 stale/Esc/cycle/suffix-accept/undo/selection Apply/read-only live checks pending; canvas/Google Docs/Sheets/Slides/WPS and elevated apps unsupported/untested; Google Keep/real Sheets UI unverified; Android five-device `FullCorpusInstrumentedTest` pending; caret-menu keys fixed; preview unsigned artifacts expected; no workflow **Verified**; tag/publication verification pending.

## Revision 74 (2026-12-27, v0.1.38-preview published - Partial)

- **Published:** annotated tag `v0.1.38-preview` pushed from merge commit `de37044` (PR #141); release run `52050225299` succeeded; public pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.38-preview at 2026-12-27T03:32:51Z; 7 downloaded assets matched `SHA256SUMS.txt` (installer 12,014,022 bytes SHA-256 `e2fca964...cf230f` NotSigned; portable ZIP 6,399,054 bytes `868d11de...639fa8a`; APK 20,151,217 bytes `851614ce...efa924d`; standalone EXE 18,545,152 bytes `7a16f914...f97f792` build-info `0.1.38-preview`/`gpt-6-luna`/builtin/embedded NotSigned; signing notes unchanged).
- **Remaining limits:** Word 2007 remains Partial (stale/Esc/cycle/suffix-accept/undo/selection Apply/read-only live checks pending); canvas/Google Docs/Sheets/Slides/WPS/elevated apps unsupported/untested; Google Keep/real Sheets UI unverified; Android five-device `FullCorpusInstrumentedTest` pending; preview unsigned artifacts; no workflow **Verified**; stable release blocked by signing/unverified workflows.

## Revision 75 (2026-12-28, instant smooth busy dots, proofread busy guard, opt-in parallel proofread and window-context AI stability - Partial)

- **Closed/advanced:** `desktop/caret-icon/src/platform/windows.rs` now starts logical busy at AI request start, cross-fades/scales the sparkle and three busy dots over 100 ms using 20 ms transition frames, holds a 180 ms minimum dwell to prevent cancellation flicker, keeps consecutive/overlapping requests continuous, returns to the 90 ms animation timer when steady and resets on hide; `SetBusy` remains non-activating and off the keyboard hook path. `desktop/src-tauri/src/assist.rs` starts `AiBusyGuard` at ghost request begin and in automatic proofread (with `ProofreadBusyGuard` cleanup), adds fast streaming/cancellable `run_proofread_ai` (512-token cap, 5 s timeout, ghost model chain/cooldowns, shared provider blocks), excludes `window_context` from automatic ghost/proofread via `automatic_ai_reference`, stops window-repaint cancellation/clearing and idle-timer poisoning while keeping focused line/suffix/app/target cancellation and stale checks, and adds metadata-only busy/proofread traces. `desktop/src/main.ts`/`main.rs`/HTML add opt-in `assistParallelProofread` (default off, backup/restore wired): external `retain_non_overlapping_ai_fixes` and editor `mergeInlineLists` keep local fixes primary and drop overlapping AI spans; `inline_ai_grammar` uses the same bounded proofread helper. Strict writable/explicit-action/privacy gates and existing local Tier 0/keyboard behavior are unchanged.
- **Gate evidence:** core `--all-targets` **218 passed / 2 ignored**; `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 0.1801 / p95 0.4773 / mean 0.2239 ms); mobile **165 passed**; desktop Rust **240 passed / 5 ignored** (+4); npm build + **120 tests** (+1); bench **10 + 1 tests** + `--check` PASS (175 samples p50 0.002 / p95 0.004 / p99 0.012 ms; typos/grammar 100%, LID 99.1%); langpacks PASS; ablation PASS (+0.0); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed**; caret-icon **25 passed** + 1 integration/1 doctest ignored; fmt PASS six manifests; verify-version PASS (`0.1.38-preview`, 138); Android core sync PASS and privacy guard PASS.
- **Live debug evidence:** Windows 11 x64, Notepad, debug exe 29,689,856 bytes SHA-256 `738F4FFE...`; logs showed `AI busy on` before proofread requests (`max_tokens=512 timeout=5s`), `proofread AI done ok=true cancelled=false total=1009ms`/`1127ms`, `ok=false cancelled=true` on edit, proofread beside visible local fixes, and repeated `window context changed; active suggestion kept` while ghost completed `AI done ok=true first_token=Some(1394) total=1399ms` with `source=ai`. Settings restored from backup SHA-256 `6DC2D87E...`; temporary Notepad closed; debug app restarted.
- **Remaining limits:** live visual confirmation of the smooth morph/dwell and rendered non-overlapping AI fix chips beside local chips in named apps pending; Word 2007 remaining matrix, canvas/Google Docs/Sheets/Slides/WPS/elevated surfaces, Google Keep/real Sheets UI, Android five-device `FullCorpusInstrumentedTest` and all workflow **Verified** items remain pending; no version bump/tag/release; preview only.

## Revision 76 (2026-12-28, v0.1.39-preview release prep - Partial)

- **Closed/advanced:** PR #143 merged to `main` as `b0335c4` after CI runs `52210568549` and `52210529330` passed (GitHub billing blocker cleared). All manifests and five Cargo lockfiles bumped to `0.1.39-preview` (`version_code=139`); `docs/release-notes/0.1.39-preview.md`, README `v0.1.39-preview` section and status/checklist/plan entries added; `verify-version v0.1.39-preview` PASS. Android 3-ABI `liblekhok_core_ffi.so` rebuilt with `scripts/build-android-core.ps1 -SkipBindings` and `android/core-artifacts.json` resynced (`core_version=0.1.39-preview`, `source_sha256=6e3ad139...`; arm64 `38430d42...`, armeabi-v7a `26c5d149...`, x86_64 `9c36c2b3...`); sync check PASS.
- **Gate evidence (post-bump):** core **218 passed / 2 ignored**; mobile core **165 passed**; `predict_bench` 640 calls / 210 non-empty / 0 blocked (p50 0.1841 / p95 0.3695 / mean 0.1897 ms); desktop Rust **240 passed / 5 ignored**; npm build + **120 tests**; bench **10 + 1 tests** + `--check` PASS (final quiet 175 samples p50 0.002 / p95 0.004 / p99 0.009 ms; typos/grammar 100%, LID 99.1%, mismatch next 137); langpacks PASS; ablation PASS (+0.0); FFI **12 passed / 1 ignored + 2 conformance**; Windows IME **23 passed** + release DLL; caret-icon **25 passed** + ignored integration/doctest; `cargo fmt --check` PASS six manifests; Android fresh **33 tests / 0 failures** + `assembleDebug`/`assembleDebugAndroidTest` BUILD SUCCESSFUL (JDK 21, APK **18,922,425 bytes** SHA-256 `7fd4d716...`) + privacy PASS.
- **Remaining limits:** release tag/publication/asset verification pending; live visual morph/non-overlap chip confirmation in named apps, Word 2007 remaining matrix, canvas/elevated apps, Google Keep/real Sheets UI, Android five-device `FullCorpusInstrumentedTest` and all workflow **Verified** items remain pending; preview only.

## Revision 77 (2026-12-28, v0.1.39-preview published - Partial)

- **Published:** annotated tag `v0.1.39-preview` pushed from merge commit `9309821` (PR #144); release run **52213016819** succeeded (verify, Windows installer, Android APK/AAB, publish); public pre-release https://github.com/rjruet/compilot-release/releases/tag/v0.1.39-preview published 2026-12-28T03:03:23Z; all 7 downloaded assets matched `SHA256SUMS.txt`.
- **Verified assets:** installer 12,020,873 bytes SHA-256 `6386ef237fbe903550e009e6fbe365c599d67918419822a7340f23e44f31daea` NotSigned; portable ZIP 6,414,723 bytes SHA-256 `79b8a71e6da066a0e38333eabd619987026535d9c55e8a40322ce04f8c265fbe` containing `lekhok-desktop.exe` 18,595,840 bytes SHA-256 `4026f660fa24f8b3520065eed9d63701ff6dc75d6dd4a0a1ab68d28d0b0ebdb0`; APK 20,151,217 bytes SHA-256 `2252fcd670521d2ecdf55e798df2b3a8932c26b827ad0a6fafc4da3477ed2806`; standalone EXE same exe hash with `--build-info` `0.1.39-preview`/`gpt-6-luna`/builtin/embedded NotSigned; signing notes unchanged (`Unsigned preview` / `Debug key (preview only)`).
- **Remaining limits:** Word 2007 remains Partial; canvas/Google Docs/Sheets/Slides/WPS/elevated apps unsupported/untested; named-app visual morph/dwell and non-overlap chip confirmation pending; Google Keep/real Sheets UI unverified; Android five-device `FullCorpusInstrumentedTest` pending; preview unsigned artifacts; no workflow **Verified**; stable release blocked by signing/unverified workflows.