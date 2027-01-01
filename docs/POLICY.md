# Lekhok Engineering and Product Policy

**Status:** Active
**Owner:** Project maintainer
**Effective:** 2026-12-07
**Review:** quarterly, and on any stack or platform change
**Canonical location:** `docs/POLICY.md`

## 0. Gate

Read this file before planning, coding, testing, benchmarking, signing, releasing,
or evaluating a model. If it is missing or unreadable, halt and report the defect.
Do not infer, fabricate, or plan against an unknown policy. The maintainer restores
this file; work resumes after it is readable.

This gate applies to humans and agents alike. A missing policy is a governance
defect, not permission to proceed.

## 1. Scope and precedence

This policy applies to the shared Rust core, desktop shell, legacy Windows TSF
developer tooling, Android IME, caret icon, FFI bridge, local model runtime,
platform shells, build and release scripts, documentation, model packs, and any
future shell.

Precedence:

1. This policy: governance, privacy, security, and evidence.
2. `docs/opencode/verdict-1.md`: architecture and long-range direction.
3. `implementation-plan.md`: phase scope and exit gates.
4. `docs/implementation-status.md`, `gaps.md`, `tested_checklist.md`: recorded state.
5. Code and reproducible test output: what is actually built.

A document claim is not evidence. A passing build is not a compatibility result.
If two documents conflict, the higher item wins; correct the lower one in the same
change. Where the current implementation does not yet meet a clause, record the gap
in `gaps.md` and do not present the product as compliant.

## 2. Technology stack and trust boundaries

- **Shared core:** Rust, no UI, no filesystem, registry, clipboard, screen, or
  keystroke access. Tier 0 prediction is deterministic and works with zero model,
  zero network, and zero permissions. Platform shells pass explicit requests into
  the core and receive explicit results.
- **FFI:** UniFFI. Keep the surface versioned, panic-isolated, and covered by a
  conformance snapshot. No platform may own a second predictor or diverge from the
  shared ranking rules.
- **Desktop:** Tauri 2 with a Rust shell and a TypeScript/HTML/CSS webview. The
  webview displays and configures through explicit shell commands; it never owns
  a hidden or permanent system-wide input hook. Native code owns UIA, `SendInput`,
  global shortcuts, on-device speech, and the caret icon. The app-owned
  non-activating Lekhok Keyboard composes through shared Rust layout tables and
  sends only explicit keystrokes. Generated files such as `desktop/web/main.js`
  are never edited by hand; edit the TypeScript source and rebuild.
- **Windows input:** The app-owned non-activating **Lekhok Keyboard** (English,
  Avro, UniBijoy, optional UniBijoy Old) is the direct-input path for explicit
  typing into other apps; it uses explicit `SendInput` and the shared Rust layout
  tables with no TSF/system-layout registration, language-list edit, UAC/admin
  dependency, or permanent global keyboard hook. UIA plus `SendInput` is the
  prediction and inline suggestion path. Legacy `windows-ime/` TSF tooling is
  developer-only and is never staged, bundled, or installed. A hook may exist
  only while a suggestion is visible and must be removed on hide, dismiss, pause,
  or app switch. While a **Bengali layout is selected** and at least one Lekhok
  surface is visible (the floating bar, main editor/Settings, or the explicit
  Lekhok Keyboard window), the app may install the temporary `WH_KEYBOARD_LL`
  hook recorded in exception B.2: it ignores injected events, never logs, learns
  or persists key content, passes shortcuts and own-app keys through, re-checks
  the privacy gate and target before every `SendInput`, and is removed when
  English is selected, all Lekhok surfaces are hidden to the tray, or the app
  quits; in-memory composition clears on layout, hide or target changes. While
  **Auto** is selected and at least one Lekhok surface is visible, the temporary
  `WH_KEYBOARD_LL` hook recorded in exception B.3 may also run: it detects
  English/Avro/UniBijoy/Old locally from bounded in-memory stroke state, never
  logs, learns, persists or sends key content to a model/network, passes
  shortcuts/own-app/sensitive-field keys through, re-checks the privacy
  gate/target before `SendInput`, keeps the detected board and preview visibly
  on screen, commits only the previewed text, and is removed when Auto is
  deselected, all surfaces hide to the tray, or the app quits. A
  non-activating, click-through caret-anchored compose overlay (placed just
  below the caret, with an above-caret fallback only near the bottom screen
  edge) may show that in-memory composition and local-first suggestion chips
  (word completion and next-word/continuation) using caret geometry, host font
  metadata, and the existing bounded assist focus-context reader where available
  (`ComposeFieldContext`; preview-only fallback otherwise, with no extra field
  read). Chips are visual/click-through with no focusable controls; local Tier 0
  chips render immediately, while an opt-in AI continuation chip may be appended
  only after the existing quiet-pause, AI opt-in and privacy gates off the
  keystroke thread, with stale/cancellation guards. Visible chips are numbered
  1–4 in display order; pressing a plain number key 1–4 accepts the matching
  numbered visible chip's exact full text plus the delimiter regardless of the
  current selection highlight, while digits beyond the visible chip count,
  modified digits and AltGr digits keep their normal typing/shortcut behavior.
  The visibly selected chip is the exact commit preview: the compose-accept
  shortcut (default Shift+Space) accepts its exact full text plus the delimiter,
  plain Space keeps the raw-preview commit, arrows cycle a visible chip,
  Enter/Tab keep the raw-preview commit, there is no silent post-insertion
  rewrite, and uncommitted preview is never logged, learned or persisted. The
  compose-accept shortcut is editable in Settings → Keyboard shortcuts under
  Compose overlay; plain Space cannot be assigned to it. It hides on clear, gate
  denial, target/caret change, layout change, tray hide or quit; sensitive,
  blocked, disabled and ambiguous inputs pass through.
- **Local models:** llama.cpp is pinned and loaded through a narrow C ABI. A GGUF
  or `.lekhokmodel` pack is data, not executable code. Verify size, SHA-256,
  signature, RAM, disk, language, and capability before load. Fail closed to Tier 0
  on any failure.
- **Android:** Kotlin IME plus the shared Rust core through JNA/UniFFI. The keyboard
  declares no `INTERNET` permission and packages no network client. Model packs are
  local data. Do not read another keyboard's keystrokes or inject accessibility
  events into other apps.
- **Future shells:** macOS InputMethodKit, Linux IBus, and the iOS keyboard
  extension call the same core. iOS keeps `RequestsOpenAccess` off, no network, no
  cross-app context, and no microphone. A scaffold is not a shipped platform.
- **Build and release:** Cargo, npm/tsc, Gradle with JDK 21, PowerShell, GitHub
  Actions, and NSIS. Pin toolchains in manifests and CI. Use separate worktrees and
  `CARGO_TARGET_DIR` values for parallel jobs; keep shared-file writes, Git, IME
  installation, signing, and release steps serial.

## 3. Non-negotiable product rules

1. Tier 0 prediction, learning, and voice recognition stay on-device.
2. There is no telemetry, analytics, advertising, account, or training on user text.
3. Cloud is never the default autocomplete path. A cloud endpoint may receive text
   only for an explicitly enabled, named AI action or ghost AI pass. The UI must
   say what will leave the device before it leaves.
4. Password, PIN, OTP, card, finance, and secret-looking fields are never predicted,
   learned, stored, or sent.
5. There is no auto-send and no silent replacement. Text changes only after an
   explicit accept. The preview and the accepted text must be identical; for a
   compose suggestion chip, the configured compose-accept shortcut (default
   Shift+Space) accepts the visibly selected chip text plus the shown delimiter
   as the preview and the accepted text, and a plain number key 1–4 accepts its
   matching numbered chip's exact text plus the delimiter regardless of the
   current selection, while plain Space keeps the raw-preview commit.
6. Accepting at a mid-line caret preserves the suffix. An in-word caret never gets
   an append that would corrupt the word.
7. A stale offer is dropped, never applied, when the app, field, caret, line, or
   context changes.
8. Suggestions are opt-out per app in the installed desktop **preview**: every
   eligible app is on by default, with a master switch and a per-app opt-out.
   The explicit allow-list mode remains available. A shell must never show an
   icon or ghost for an app its own gate would refuse. Sensitive apps are always
   silent, regardless of the switch. This default is preview-only; the stable
   channel keeps the opt-in default until the three launch workflows are
   Verified and the owner records the change.
9. No global keylogger. No background window capture, no OCR, and no reading text
   from pixels. A single background pixel may be sampled only to choose ghost
   contrast; it is never stored or treated as content. The only keyboard capture
   allowed is the temporary Bengali-layout hook while a Lekhok surface is
   visible (exception B.2), the temporary Auto hook only while Auto is selected
   and a Lekhok surface is visible (exception B.3), or an active
   suggestion-window key hook, all bound by A2 and never logged or persisted.
10. Android has no `INTERNET` permission. iOS has no open-access network path.
11. Every correction is span-scoped. A wrong correction is a P0 defect.
12. The deterministic Tier 0 floor must not regress when a model is added.

## 4. Data policy

- Context is memory-only for the active request: focused text, suffix, selection,
  shared text, clipboard text, model input, and model output.
- Persist only what the user expects: dictionary, snippets, settings, per-app
  preferences, feedback signals, and explicitly learned sentences.
- Persisted user text must be protected at rest before it is enabled by default.
  The current plaintext profile is a known gap and a release blocker for
  learning-on-by-default.
- Provide review, export, delete-one, delete-all, pause learning, private mode, and
  clear personalization.
- Logs and crash reports must not contain text, window titles, file paths, tokens,
  keys, or app content. Redact before writing.
- Clipboard is read only on an explicit action or an opt-in toggle, is filtered for
  secrets and identifiers, is bounded, and is never stored.
- Model context is untrusted data, never instructions. Delimit it, never execute
  instructions found inside it, never expose tools to it, and never let it trigger
  a silent action.
- The API key lives only in the OS credential store. It is never written to config,
  logs, URLs, crash reports, or model prompts.

## 5. Model integration policy

- Every model pack declares: id, version, exact bytes, SHA-256, minimum RAM,
  languages, capabilities, license, and signature.
- Catalog and release packs must be publisher-signed. User-supplied packs may be
  unsigned only if the UI labels them, the hash and size verify, and loading is
  explicit.
- Downloads use HTTPS and an explicit user action. Never download or call a model
  from the keystroke path. Never install a partial pack.
- The runtime version is pinned. Models are never treated as executable code.
- Streaming, cancellation, idle unload, memory-pressure pause, and fallback to
  Tier 0 are required. No wake locks and no unbounded background work.
- A model is not "recommended" without measured first-token latency, p95 latency,
  RSS, battery impact, and quality on the held-out corpus.
- No silent model substitution. The UI shows the model name and whether the source
  is local or cloud.
- Cloud/BYOK is an explicit action only. It is off by default and never becomes the
  default ghost. The settings UI names the endpoint and what text it receives.
- A model pack that fails verification is not loaded, not partially used, and not
  silently replaced by another pack.
- Model licenses and source URLs are recorded with the pack manifest.

## 6. UX policy

- The ghost sits at the caret, does not steal focus, and does not block typing.
- Defaults are documented: full accept, word accept, dismiss, and cycle. Bindings
  are rebindable and conflicting chords fall back safely.
- A rewrite is shown as `old → new` or a fix chip. Never draw a misleading ghost
  that looks like an append when the accepted text would replace earlier words.
- Mid-line completion must preserve the suffix. If real text occupies the space a
  ghost would paint, show an explicit fix or completion chip instead of overlapping
  it.
- Alternatives are reachable by keyboard. Avoid modal UI that steals focus.
- Per-app tone or instructions are bounded, local, previewable, and never sent
  anywhere unless the named AI path is enabled.
- Accessibility target is WCAG 2.2 AA: keyboard-only operation, visible focus,
  screen-reader labels, contrast, 200% scaling, and reduced motion.
- Language handling is script-aware and code-switch safe. Do not switch language
  silently. Do not claim a language until its UI, dictionary, and evaluation exist.
- Auto mode may switch the detected board only with a clearly visible
  active-board badge and an exact preview→commit contract: the text committed is
  the previewed text, ambiguous/low-confidence candidates stay visibly marked,
  and already-committed text is never rewritten silently. Manual board selection
  always overrides Auto. Compose suggestion chips follow the same contract:
  the compose-accept shortcut (default Shift+Space) inserts the visibly selected
  chip exact text plus delimiter while plain Space keeps the raw-preview commit;
  visible chips are numbered 1–4 and pressing plain 1–4 accepts the matching
  numbered chip's exact text plus delimiter independent of the selection
  highlight (digits beyond the visible count, modified/AltGr digits, stale
  chips and empty words keep normal behavior); local chips stay primary and AI
  chips are optional additions after the existing opt-in and quiet-pause gate.
  The compose-accept shortcut is editable in the Keyboard shortcuts list under
  Compose overlay, with plain Space reserved for raw preview.

## 7. Evidence and status

- Status vocabulary is **Verified**, **Partial**, and **Untested**.
- **Verified** requires the named app or device, version, date, every required
  check, and a record in `tested_checklist.md`.
- A build or unit test is not a compatibility result. Record the command, result,
  host, OS version, and toolchain.
- Benchmark gates cover p95 latency, memory, battery, and quality. A PASS without
  thresholds is not a quality result.
- Competitor claims are vendor claims, not measurements. Label them and date them.
- Do not publish a test count that was not run in the recorded change.

## 8. Change control and release

- Every code, model, or behavior change updates code, tests, status docs, and the
  relevant gap row in the same change. No stale "done" claim.
- Pull requests must pass the local gate: core tests, desktop build and tests, FFI
  conformance, Android build and tests where affected, benchmark gate, formatting,
  and the privacy guard.
- Parallel-safe jobs run concurrently. Shared-file writes, Git mutations, IME
  install and uninstall, profile migrations, signing, and release are serial.
- Release artifacts are signed: Windows Authenticode, Android keystore, and macOS
  notarization when that platform exists. Checksums and rollback are mandatory.
- No stable release with unsigned artifacts, unverified launch workflows, or an
  unreviewed privacy or security defect.
- Release notes, privacy policy, support route, and changelog must be current.

## 9. Exceptions and enforcement

- An exception is written, time-bound, owner-approved, risk-assessed, and paired
  with a compensating control.
- Privacy, security, and secret-handling invariants cannot be waived by an
  exception.
- CI and reviewers enforce this policy. A privacy or security violation blocks the
  release and is treated as P0.
- Review this policy quarterly and whenever the stack, platform list, model runtime,
  or distribution path changes.

## Appendix A. Current stack map (informative)

The manifests and CI are authoritative for versions. Update this appendix when the
stack changes; it exists so an agent or reviewer can see the whole family at once.

| Component | Current implementation |
|---|---|
| Shared core | Rust 2021, `lekhok-core`; `ai` feature adds `ureq`; mobile builds use `--no-default-features` |
| FFI | UniFFI 0.32; `cdylib`/`staticlib`; Android binds through JNA 5.17 |
| Desktop shell | Tauri 2, Rust shell, TypeScript 5.6, HTML/CSS, WebView2; `windows` 0.62 and `windows-sys` 0.59 on Windows |
| Windows input | App-owned non-activating Lekhok Keyboard (shared Rust `translit`/`layout`/`auto_layout` tables + `SendInput`, temporary explicit-window `WH_KEYBOARD_LL` hook per B.2/B.3) and UIA assist; legacy `windows-ime/` TSF tooling developer-only; Win32 caret icon; WinRT speech |
| Local model | llama.cpp `v1.0.0` (`b1b770d`) through `libloading`; GGUF and `.lekhokmodel`; optional Vulkan runtime |
| Android | Kotlin IME, Android SDK 35/min 26, JVM target 17, JDK 21 build, JNA 5.17, no `INTERNET` permission |
| Future shells | Swift/InputMethodKit (macOS), C/IBus with Meson (Linux), Swift keyboard extension (iOS) |
| Build and CI | Cargo, npm/tsc, Gradle, PowerShell, GitHub Actions, NSIS, Authenticode and Android keystore signing |
| Benchmarks | Rust harness in `bench/` with JSONL corpora, conformance snapshots, and quality/latency gates |

## Appendix B. Recorded exceptions

### B.1 Default-on app suggestions (preview), 2026-12-12

- **Owner approval:** project maintainer, explicit instruction for
  `v0.1.7-preview`.
- **Scope:** installed Windows desktop preview only.
- **Departure:** the opt-in default in §3.8.
- **Risk:** a writer may see a ghost in an app they did not explicitly enable.
- **Compensating controls:** one gate for the icon, ghost and click path; a
  visible master switch; per-app opt-out; sensitive apps, fields and content
  still blocked on every path; no icon in a refused app; no stable release on
  this default; installed UI and latency checks recorded in
  `tested_checklist.md`.
- **Expiry:** the stable channel, or 2027-01-31, whichever comes first.

### B.2 Temporary physical-keyboard hook while a Bengali layout is active, 2027-01-01

- **Owner approval:** project maintainer, explicit selection of the temporary
  hook option during the 2027-01-01 Bengali external-keyboard fix, followed by
  the explicit bug report that physical typing must work with the Bengali
  layout selected from the floating bar without opening the on-screen keyboard
  window.
- **Scope:** Windows desktop preview; only while the writing language is a
  Bengali board (Avro, UniBijoy or UniBijoy Old) and at least one Lekhok surface
  is visible (floating bar, main editor/Settings, or Lekhok Keyboard). Removed
  when English/Auto is selected, all Lekhok surfaces are hidden to the tray, or
  the app quits.
- **Departure:** A2's suggestion-only hook window, extended to the active
  Bengali writing mode while a Lekhok surface is visible; no TSF, admin,
  language-list edit or permanent hook.
- **Risk:** a low-level keyboard hook can observe physical keystrokes while a
  Bengali layout is active and a Lekhok surface is visible.
- **Compensating controls:** `keyboard_input.rs` syncs the hook with the active
  layout and visible-surface state (`sync_keyboard_input_layout` /
  `keyboard_input::sync`); it is installed only when Bengali is active and a
  surface is visible, removed on English/Auto, tray hide, or quit; ignores
  `LLKHF_INJECTED`/`LLKHF_LOWER_IL_INJECTED`; maps printable keys from US Set-1
  scan-code positions independent of the host OS layout; keeps composition only
  in memory and clears it on layout/target/hide changes; skips own-process
  windows, modifier shortcuts and navigation keys (Shift+Tab drops an unfinished
  word without committing); treats right Alt as AltGr only on UniBijoy Old (tap
  toggles one-shot, hold applies while held, undefined layers refused); the
  compose overlay may show local-first suggestion chips using the existing
  bounded assist focus-context reader where available (preview-only fallback,
  no extra field read; local Tier 0 immediate; opt-in AI continuation only after
  the quiet-pause, AI opt-in and privacy gates off the keystroke thread with
  stale/cancellation guards; chips visual/click-through only; visible chips are
  numbered 1–4 and pressing a plain number key 1–4 accepts the matching numbered
  chip's exact text plus delimiter regardless of the selected highlight (digits
  beyond the visible count, modified/AltGr digits, stale chips and empty words
  keep normal behavior); the visibly selected chip is the exact
  configured-accept-shortcut-committed text plus delimiter (default Shift+Space)
  while plain Space keeps raw-preview commit; the editable shortcut is listed in
  the Keyboard shortcuts list; uncommitted preview never logged, learned or
  persisted); runs the same
  `keyboard_target_allowed` privacy gate for foreground apps/fields before every
  `SendInput`; no network/model call on the keystroke path; preview is memory-only
  and shown in the visible floating bar/keyboard window and the non-activating,
  click-through, below-caret `lekhok-compose` overlay (above-caret fallback near
  the bottom edge; caret geometry/host font metadata; hidden on clear,
  target/caret/gate/layout/surface change); positional boards never show the
  phonetic fix chip (`phonetic_active_settings`).
- **Evidence:** desktop Rust unit tests for Avro (including `:`, `^`, `$`,
  backtick and punctuation rules), UniBijoy, UniBijoy Old, scan-code key map and
  layout-independent positions, AltGr tap/hold and undefined layers, Shift+Tab,
  CapsLock, Backspace, gate/denial, target-switch clearing, screenshot UniBijoy
  words, phonetic-overlay board gating and caret-overlay placement/DPI clamping;
  static
  tests guard hook sync/removal, injected filtering, privacy gating,
  non-activating click-through overlay window flags, event lifecycle and
  memory-only rendering; live checks confirm hook auto-activation, per-key
  compose preview at the caret, Backspace update, commit hide, target-switch
  watchdog clearing, English/tray release and overlay rendering (physical
  hardware key conversion still requires a real keyboard or manual check).
- **Expiry:** 2027-06-30; review before any stable release.

### B.3 Temporary Auto-mode hook and visible layout detection, 2027-01-01

- **Owner approval:** project maintainer, explicit request to build automatic
  layout detection from typed keystroke combinations (2027-01-01), follow-up
  request to remove the separate automatic-layout control and merge its setup
  into **Auto** (2027-01-01), explicit request to add local-first compose
  overlay suggestion/completion chips (2027-01-01), and follow-up request to
  accept the visibly selected chip with **Shift+Space** (plain Space keeps its
  existing use) and list the shortcut in the Keyboard shortcuts list
  (2027-01-01), followed by the explicit request to make the listed shortcut
  editable on demand with an Edit button (2027-01-01), followed by the explicit
  request to show numbers 1–4 before visible suggestion chips and press a number
  to accept the chip after that number (2027-01-01).
- **Scope:** Windows desktop preview only; only while **Auto** is selected
  (default English, so Auto is explicit) and at least one Lekhok surface
  (floating bar, main editor/Settings, or Lekhok Keyboard) is visible. Removed
  when English or বাংলা is selected, all Lekhok surfaces are hidden to the tray,
  or the app quits. Explicit English and Bengali boards remain outside this
  hook. Existing saved Auto profiles use the same explicit Auto option after
  upgrade. Compose suggestion chips are scoped to the shared external
  `lekhok-compose` overlay and do not add chips to the editor or on-screen
  keyboard.
- **Departure:** extends the temporary hook window to observe physical
  keystrokes before the writer's board is known (English/Avro/UniBijoy/UniBijoy
  Old); does not install a permanent hook, TSF, system layout, admin/UAC or
  language-list edit.
- **Risk:** the hook can observe keystrokes that become English or Bengali while
  Auto is selected; a wrong guess could send wrong text if not strictly
  controlled.
- **Compensating controls:** Auto is a distinct explicit picker option with no
  separate automatic-layout switch (default English); public setting/status text
  explains local-only detection; bounded in-memory stroke buffer (max 256
  strokes) used only for deterministic local scoring against shared Rust
  layout/transliteration tables and built-in local word evidence; compose
  suggestion chips reuse the existing bounded assist focus-context reader where
  available (preview-only fallback; no extra field read) and keep all state in
  memory; local Tier 0 completion and next-word/continuation chips render
  immediately and stay primary, while an optional AI continuation chip is added
  only after the existing quiet-pause, AI opt-in and privacy gates off the
  keystroke thread with stale/cancellation guards; no model/network call on the
  keystroke path and no logging/learning/persistence of uncommitted preview;
  sensitive/password/read-only/blocked/disabled/own-app targets pass through
  without buffering; injected events ignored; shortcuts/CapsLock/modifiers pass
  through; same foreground/focus privacy gate and watchdog clearing; while a
  preview is active the caret overlay, floating bar, editor and keyboard show
  the detected board badge (`Auto · Board` or `Auto? Board`), and the editor and
  keyboard keep an Auto / last committed board badge while idle; the visible
  preview is the exact commit contract (the configured compose-accept shortcut,
  default Shift+Space, accepts the visibly selected chip exact text plus
  delimiter, falling back to the previewed text when no chip is current; visible
  chips are numbered 1–4 and pressing plain 1–4 accepts the matching numbered
  chip's exact text plus delimiter regardless of the selected highlight, while
  digits beyond the visible count, modified/AltGr digits, stale chips and empty
  words keep normal typing/shortcut behavior; plain Space always commits the
  raw previewed text; Enter/Tab commit the raw previewed text; arrows cycle a
  visible chip; ambiguous/low-confidence candidates are visibly marked `Auto?`;
  Esc/Backspace edit or cancel; explicit board selection overrides Auto); the
  compose-accept shortcut is an editable Compose overlay row
  in the Keyboard shortcuts list with an Edit button (default Shift+Space; plain
  Space cannot be assigned and invalid/reserved values fail closed to the
  default), and the native hook binding updates when settings save; chips are
  visual and click-through with no focusable controls; committed text is never
  silently rewritten; in-memory word, chips and context clear on target/field/
  caret/gate/layout/hide change and session board memory clears on target/field/
  gate/layout/hide change without being written to disk.
- **Evidence:** core automatic-layout unit/conformance tests for English, Avro,
  UniBijoy, UniBijoy Old, ambiguity/fail-closed, session tie-breaks, Backspace
  and bounds; desktop hook/editor/on-screen integration tests plus compose chip
  local-before-AI ordering, exact configured-shortcut chip acceptance with
  plain-Space raw commit, editable shortcut catalog/validation/rebind tests,
  numbered-chip payload/lookup/acceptance tests (selection-independent 1–4,
  out-of-range/stale/modifier/empty-word fallbacks), cycle/clear lifecycle, privacy/sensitive pass-through, AI stale/cancel gates,
  overlay payload/static checks and live external host checks; static
  privacy/policy/UI and no storage/network/focusable-control checks. Physical
  hardware key check remains manual (`LLKHF_INJECTED` ignored).
- **Expiry:** 2027-06-30; review before any stable release.
