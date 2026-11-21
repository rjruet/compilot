---
name: lekhok
description: Lekhok project handbook and full build history — from the original Lightkey plan request through the Rust prediction core, Windows Tauri app (tray, autostart, floating typing bar, system-wide Send, ghost text, three themes) and the Android IME, plus local/BYOK AI setup. Use when building, running, testing, packaging, or continuing Lekhok; contains exact commands, architecture map, privacy invariants and known limits.
---

# Lekhok (লেখক) project handbook

Lekhok is an on-device bilingual **Bengali + English** predictive writing tool built
from the “সম্মিলিত সিদ্ধান্ত” (combined-decision) column of
`lightkey-typeahead-feature-plan-bn.md`. The folder is still named `compilot`, but the
product, package ids and installers are **Lekhok** — the plan flags “Compilot” as a
trademark risk.

## Activity log (first request → last prompt)

1. **Read the plan, set up the environment, scaffolded the project.**
   Installed/validated Rust, Node, the Tauri CLI, JDK 21 and the Android SDK; created
   `core/` (Rust), `desktop/` (Tauri v2), `android/` (native Kotlin IME) and `docs/`.
2. **Named the keyboard.** Chose **Lekhok** (লেখক, “writer”) after reviewing the
   naming/trademark notes in the plan.
3. **Bengali + English as the primary languages.** Implemented in every layer:
   script-aware prediction, language preference (`Auto` / `English` / `Bengali`),
   Bengali keyboard layout, Bengali UI strings.
4. **Built the prediction core (Layer A).** Word completion, next-word, phrase
   prediction up to 18 words, edit-distance-1 spellfix, script separation,
   on-device learning with prune/forget, secret-field blocking. Covered by the
   `core` test suite.
5. **AI via BYOK.** Added `core/src/ai.rs`: OpenAI-compatible, Anthropic Messages
   and Google Gemini formats; arbitrary base URL + key; Windows Credential Manager
   storage; request budget; explicit-action model (rewrite/expand/shorten/grammar/
   translate/custom) that is never on the typing path.
6. **Desktop product shell.** System tray (Open, Floating bar, Pause 30 min, Quit),
   optional start with Windows, start hidden in tray, close-hides-to-tray, global
   **Ctrl+Alt+K** to toggle the floating bar, full settings sheet (appearance,
   writing language, startup/window, AI model & key).
7. **Floating bar + soft-keyboard behavior.** Compact always-on-top bar; Tab accepts,
   Ctrl+Enter sends. On **Send**, Lekhok restores the previously focused window and
   injects the composed text as Unicode keystrokes (`SendInput`), so Word, Notepad,
   mail clients etc. receive it. Only the explicit Send action types into other apps;
   there is no global key logger.
8. **Inline ghost-text autocomplete.** Mirrored `.ghost-content` layer under a
   transparent textarea shows the remaining sentence in the selected language; only
   when the caret is at the end. Tab accepts all, → accepts one word, Esc dismisses.
9. **Dark, light and colorful themes.** Tokenized CSS custom properties, theme
   radio cards in Settings, cached in `localStorage` to avoid a flash on launch.
10. **Easy local/BYOK AI.** Preset chips for Ollama, LM Studio, llama.cpp and seven
    cloud providers; API-format selection; “Find models” discovers models from
    OpenAI-style `data[].id` and Ollama-style `models[].name`; local endpoints need
    no key.
11. **This handbook skill.** Captures the whole history, commands, invariants and
    known limitations so a future session can continue without re-discovery.
12. **Fixed “Find models” and grouped the results.** Discovery no longer requires a
    model id (that check now only guards actual AI calls); the endpoint is asked for
    `/models` and the UI shows a picker grouped into Free, Paid and unpriced models.
    OpenCode Zen and OpenRouter `cost`/`pricing` blocks are parsed, ids ending in
    `:free`/`-free` count as free, and every model on a localhost server is free.
    A live ignored test (`cargo test discovers_real_opencode -- --ignored`) checks
    the public OpenCode catalogue.
13. **Redesigned the floating bar after the reference screenshot.** It is now a
    compact 560×146 blue gradient toolbar (mic placeholder disabled, white language
    pill, play/send, AI actions, full window, settings, hide) with a one-line input
    and a small footer; no “Type here” placeholder. It can be dragged from the
    toolbar or footer through `desktop_start_drag` → `start_dragging`, which is more
    reliable than HTML drag regions over buttons. The toolbar and footer show a
    grab cursor.
14. **Fixes found while testing.** `tsconfig.json` now emits to `./web` so Tauri
    actually loads `main.js`; `[hidden] { display: none !important; }` stops styled
    components (the suggestion bar) from showing when the `hidden` attribute is set.
15. **Configurable language shortcut + free on-device models.** The language cycle is
    a user-set global hotkey (`languageShortcut`, default Ctrl+Alt+L) validated against
    the bar toggle. Settings can download and run a free CPU model through Ollama
    (`localhost:11434/v1`), so AI stays on the machine with no key.
16. **Opt-in OS-wide assist.** `desktop/src-tauri/src/assist.rs` reads the focused
    editable line with UI Automation every 600 ms while **Write anywhere** is on:
    skips passwords, Lekhok's own windows and non-text controls; offers a local
    completion instantly and, after a pause, an AI correct-and-continue (cooldown,
    one call per distinct line, request budget). Tab accepts by re-reading the field,
    verifying the line, then sending backspaces + Unicode keystrokes; Esc dismisses.
    The keyboard hook exists only while a suggestion is visible.
17. **Inline ghost line, every-app focus, pause hotkey.** The overlay is no longer a
    card: `web/assist.html` draws a grey ghost continuation at the caret, sized from
    the caret box, light or dark from the pixel behind it. Ghost text is shown only
    when the suggestion keeps the typed prefix; a rewrite is offered as a small
    “Tab to fix” key instead of a misleading ghost. Browser/Electron fields (Gmail,
    WhatsApp, AI chat) have no native window handle, so identity falls back to the
    renderer pid and the caret box comes from the TextPattern range. `Ctrl+Alt+P`
    toggles the feature from anywhere.
18. **Saving settings never fails on a taken hotkey.** `register_language_shortcut`
    adopts an accelerator this process already owns (`is_registered`) and otherwise
    returns a friendly message; `desktop_save_settings` keeps every other setting,
    records the warning in a static, and the UI shows it through
    `desktop_take_shortcut_warning` with an amber `#settingsStatus.warn`. Startup does
    the same fallback to `Ctrl+Alt+L` when the saved combination is unavailable.
19. **Phonetic Bengali typing (`core/src/translit.rs` + `desktop_transliterate`).**
    With বাংলা selected and **Type Bengali phonetically** on, each Latin word is
    converted when it ends (space, punctuation, Enter) in the full-window editor:
    inherent vowel, matras vs independent vowels, uppercase retroflex letters,
    `ng` → ং/ঙ্গ, `+` → hasant, doubled consonant → conjunct, Bengali digits, and a
    nullary exception table (`kemon`, `onek`, `school`, …). Conversion runs on a word
    boundary so Backspace still edits Latin while typing.
20. **OS ghost reliability.** The caret-at-end test now compares the text *after* the
    caret instead of endpoint order (Word/WordPad put the caret before `\r\n`, which
    used to reject every line). `PredictRequest.language` lets the neighbour offer use
    the line's own script (`line_language`) instead of Lekhok's saved preference, so an
    English line in Chrome or Word still gets English completions when the writing
    language is বাংলা; the AI pass derives its prompt language from the line too.
21. **Floating-bar signature.** The bar stays a plain control strip: **Developed by
    MindCoder** is the `title` tooltip of the drag grip, not a visible chip. The bar
    footer is hidden entirely unless the microphone has a status to show, and the
    bar has no text field of its own.
22. **Phonetic typing at the caret (`assist.rs`).** With বাংলা + phonetic on, a
    Latin line is treated as Bengali in progress, not English prose:
    `build_local_offer` never offers Latin completions for it, English
    spell-completion is bypassed for a finished word, and the AI pass is skipped.
    `finished_word_offer` waits for a space, transliterates the finished token and
    returns a replace offer whose ghost is empty, so the overlay shows only
    **Tab to fix** and no transliteration is ever drawn at the caret. `allow_replace`
    requires an exact caret (`field.exact`), so value-only fields get no phonetic
    rewrite. Accepting `tomar nam ki ` sends 3 backspaces (`ki `) and then types
    `কি `; the plan is unit-tested. This is what makes it convert in Notepad++/Word
    rather than showing English ghost text.
23. **UniBijoy positional layout (`core/src/layout.rs` + `bengali_input`).**
    `DesktopSettings.bengali_input` is `"phonetic"` (default) or `"unibijoy"`,
    chosen by **Bengali keyboard** in Settings → Writing language. `layout.rs`
    holds the authority for UniBijoy, transcribed from the unibijoy.com key map:
    `lookup(key)` returns four layers (normal / Shift / AltGr / AltGr+Shift) and
    `convert()` maps a Latin string key by key, uppercasing to select Shift, then
    applies `COMPOSE` after every character (hasant + vowel sign → independent
    vowel, `া` + `ো` → `াও`, `য` + phala → `্য`, …). Three commands expose it:
    `desktop_bengali_convert(text, scheme)` (playground + tests),
    `desktop_bengali_layout()` (the key table for the JS keyboard) and
    `desktop_bengali_compose()` (the rules), both fetched once by
    `web/main.js:loadBengaliLayout`. In the playground `tryUnibijoyKey` runs
    before normal key handling while বাংলা + UniBijoy are selected: it reads the
    physical key (`KeyA`/`Digit1`/punctuation), treats AltGr as ctrl+alt, inserts
    the mapped Bengali and applies the composition suffix at the caret. There is
    deliberately no global keystroke-rewriting hook — that would break the "no key
    logger" promise. At the OS caret the same map is used by `bengali_word_with`
    in `assist.rs`, so `jd` + space offers **Tab to fix** → `কি`.
24. **Expanded ghost + word-wise accept.** `assist.rs:place_window` sizes the
    overlay from the caret to the monitor's right edge (CSS chars × font × 0.62,
    floored at 70 px), wraps up to 3 lines (`web/assist.html` `.text` is
    `pre-wrap`, `.ghost` is full height), so a long sentence reads as a paragraph
    instead of a clipped line. The low-level hook accepts `Tab` (whole ghost),
    `→` (`accept_word`, uses `first_word_offer` to keep one leading separator and
    one word plus a trailing space) and `Esc`; any other key rejects the ghost.
25. **Voice writing (`desktop/src-tauri/src/voice.rs`).** The bar's mic starts
    `Windows.Media.SpeechRecognition` on a worker thread after
    `focus_previous_app()`; each finished dictation is typed with `send_unicode`
    plus a space. Language comes from the bar's pill (`suggestionLanguage`);
    Bengali tries `bn-IN`/`bn-BD`/`bn`, English tries `en-US`/`en-GB`/`en-IN`/…
    and Auto follows Windows' dictation language. A missing engine fails with the
    installed engine list instead of listening in the wrong language. State is
    emitted as `lekhok-voice-state` (`listening`, `inserted`, `idle`, `error`);
    a `failed` flag suppresses the final `idle` so an error message stays visible.
    Stopping bumps `SESSION`, so a sentence still being recognized is discarded.

## Repository map

```
compilot/
├─ core/                  Rust engine + AI client (shared by desktop; Android bridge is future)
│  ├─ src/model.rs        Language, Preferences, profile types
│  ├─ src/engine.rs       Layer A prediction, learning, privacy gate
│  ├─ src/ai.rs           BYOK client, formats, budgets, list_models
│  ├─ src/translit.rs     Avro-style Latin → Bengali phonetic typing
│  ├─ src/layout.rs       UniBijoy positional Bangla layout + composition rules
│  └─ src/lib.rs          public exports
├─ desktop/
│  ├─ src/main.ts         UI logic (TypeScript, strict)
│  ├─ web/index.html      full window + floating bar + settings sheet
│  ├─ web/styles.css      themes and bar-mode layout
│  ├─ web/assist.html     transparent ghost-line overlay (grey continuation + Tab key)
│  └─ src-tauri/
│     ├─ src/main.rs      commands, tray, autostart, hotkey, window modes, SendInput
│     ├─ src/assist.rs    UI Automation reader, ghost line, AI assist, Tab accept hook
│     ├─ tauri.conf.json  window (visible false), frontendDist ../web, NSIS
│     └─ Cargo.toml       tauri tray-icon, autostart, global-shortcut, keyring, windows-sys
├─ android/               InputMethodService, EN QWERTY + two-page বাংলা layout
├─ docs/                  ai-byok, architecture, environment, mvp-scope, android bridge
└─ README.md
```

## Build, run, test

Always put Cargo on `PATH` in a fresh shell:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
```

### Desktop frontend

```powershell
cd C:\My_Java_Home\keyboard\compilot\desktop
npm run build
```

`tsconfig.json` emits to `./web` (it once pointed at `../web`, which silently produced
a `main.js` the Tauri app never loaded). Verify `desktop\web\main.js` exists after a
build. `npm run build` is TypeScript only; there is no bundler.

**Never edit `desktop/web/main.js`** — it is generated. Edit `desktop/src/main.ts`,
run `npm run build`, then rebuild the Rust side (`cargo build`), because Tauri
embeds the `web/` assets at compile time. A JS change that is not followed by a
`cargo build` reaches neither the debug nor the release app; `tauri build` runs
`tsc` itself through `beforeBuildCommand`.

### Desktop debug run

```powershell
cd C:\My_Java_Home\keyboard\compilot\desktop\src-tauri
cargo build
.\target\debug\lekhok-desktop.exe
```

Or `npm run dev` from `desktop` (runs `tsc`, then `tauri dev`).

### Desktop release + installer

```powershell
cd C:\My_Java_Home\keyboard\compilot\desktop
npx tauri build
```

`npx tauri build` shells out to `cargo metadata`, so the PATH line above is required —
without it the build stops with “program not found”. Piping the output through
`tail` hides that non-zero exit status, so check the bundle exists afterwards.

Outputs:

- `desktop\src-tauri\target\release\lekhok-desktop.exe`
- `desktop\src-tauri\target\release\bundle\nsis\Lekhok_0.1.0_x64-setup.exe`

### Core tests

```powershell
cd C:\My_Java_Home\keyboard\compilot\core
cargo test
```

### Android

```powershell
cd C:\My_Java_Home\keyboard\compilot\android
$env:JAVA_HOME = "C:\Program Files\Java\jdk-21"
.\gradlew.bat :app:assembleDebug
adb install -r app\build\outputs\apk\debug\app-debug.apk
adb shell ime enable com.lekhok.keyboard/.LekhokImeService
adb shell ime set com.lekhok.keyboard/.LekhokImeService
```

## How it works (short)

- **Layer A is the product.** Completion is deterministic and local: candidates are
  scored from learned n-grams and vocabulary, filtered by inferred script, then
  trimmed by the `Language` preference. A secret/field-kind gate returns nothing for
  password, email, URL, number or card-like content.
- **Desktop window modes.** `apply_window_mode` handles `full` (1120×800, decorated),
  `bar` (always-on-top, undecorated, not in taskbar, 560×146 bottom centre, remembers
  the foreground HWND) and `tray` (hidden). The tray and Ctrl+Alt+K toggle bar/full;
  close hides to tray unless quitting. The bar is dragged through the
  `desktop_start_drag` command (native `start_dragging`) from its toolbar/footer.
- **Send path.** `focus_previous_app` restores `PREVIOUS_FOREGROUND`, briefly waits,
  then `send_unicode` uses `SendInput` with `KEYEVENTF_UNICODE` in 64-unit chunks.
  It is shared by voice dictation and the full-window Send action. The floating bar
  itself has no text field: writing happens in the app behind it. `SendInput` can
  accept only part of a batch while the desktop switches (lock screen, secure
  desktop), so both `send_unicode` and the assist's `send_backspaces` continue from
  the first refused event; an accept whose backspaces fail is dropped entirely so a
  line never holds the Latin and the Bengali spelling side by side.
- **Settings.** Stored as `desktop-settings.json` in the app data dir; autostart uses
  `tauri-plugin-autostart` with `--minimized`. Startup registration defaults on only
  for installed release builds (path not containing `target`).
- **AI.** Config (base URL, model, format, budget, enabled) lives in app data; the key
  lives only in Windows Credential Manager under service `lekhok.ai`. The UI never
  re-displays it, only “saved / no key”. AI is disabled by default and is invoked
  only by Run. **Find models** works before a model is chosen: it GETs
  `{base}/models` (Bearer key when present), parses both OpenAI `data[]` and Ollama
  `models[]`, and returns `ModelInfo { id, name, free }`; the picker groups Free,
  Paid, then Other. It requires an OpenAI-compatible format.

## Non-negotiable invariants

1. Typing, learning, prediction and voice recognition stay on-device; no telemetry
   and no audio is recorded, stored or uploaded.
2. Password fields, card-like numbers and secret tokens are never predicted or learned.
3. The API key is never synced, logged, crash-reported, written to config, or placed
   in a URL; read on demand only.
4. AI is opt-in and never silent: autocomplete and the ghost line use the local
   engine unless **Fix grammar and continue with AI** is enabled; that switch names
   whether a local model or a cloud endpoint will receive the line.
5. Android declares no `INTERNET` permission.

## Known limits / next work

- The OS-wide ghost line depends on UI Automation exposing a text field. Word,
  Notepad, Chromium fields (Gmail, WhatsApp Web, AI chat) and Sheets' cell editor
  work; a canvas or custom-drawn surface with no UIA text provider shows nothing.
  Fields that expose only a value pattern are append-only (no rewrite offers).
- The overlay is a transparent, click-through window positioned at the caret, not
  text injected into the other app; it is visually inline but the other application
  never learns about it until Tab sends real keystrokes.
- Ghost text is only drawn when the suggestion keeps the typed prefix. A correction
  that changes earlier words shows a “Tab to fix” key instead of a ghost line.
- Notepad++ (Scintilla) exposes no UI Automation TextPattern; `read_scintilla_field`
  reads it through its own window messages instead, so the caret path (and phonetic
  Tab-to-fix) works there. A caret anywhere but the end of a line is still skipped.
- Phonetic typing is Avro-style and rule-based, not a full Avro dictionary: unusual
  words, conjuncts beyond `+`/doubling, and names may need the exception table in
  `core/src/translit.rs`. At the caret it converts one finished word per Tab, and
  the word stays Latin until a space is typed — there is no global key logger and
  nothing is auto-replaced.
- UniBijoy has no on-screen keyboard yet: the playground converts physical
  keystrokes and Settings shows the scheme, but there is no layout preview. In
  other apps UniBijoy is applied one finished Latin word per Tab (same as
  phonetic); typing directly in Bijoy layout needs the system-wide key hook that
  the no-key-logger rule forbids, so it is only in the playground for now.
- Notepad (the Windows 11 tabbed editor) corrupts injected Bengali after the first
  word because of its spellcheck/TSF layer; the same `SendInput` sequence lands
  correctly in Notepad++ and Word. This is the host editor, not the injection path.
- Voice writing needs a Windows speech engine for the chosen language. This PC has
  only `en-US`; বাংলা dictation fails with a message naming the installed engines
  until a Bengali speech pack is added in Windows Settings. The mic uses the
  on-device recognizer only; no audio is uploaded.
- The Android app learns in Kotlin; moving it onto the Rust core via JNI is documented
  in `docs/android-core-bridge.md` but not wired.
- macOS, GGUF model management, licensing and auto-update from the plan are not built.
- When debugging a blank/unstyled desktop window, first check that `tsc` wrote
  `desktop/web/main.js`, then that `frontendDist` is `../web`.

## Working style for this project

- Check the plan's combined-decision column before adding a feature.
- Run `cargo test` for core changes and `cargo check` for the desktop crate.
- Keep UI and settings consistent with the three themes and both languages.
- Never weaken the privacy invariants above for convenience.
