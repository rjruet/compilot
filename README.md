# Lekhok (লেখক)

An on-device, bilingual **Bengali + English** predictive writing tool, built from
the combined-decision column of [lightkey-typeahead-feature-plan-bn.md](lightkey-typeahead-feature-plan-bn.md).

Lekhok predicts words, short phrases and the next word while you type, fixes
typos in place, and learns your recurring phrasing on your own machine. It works
offline, has no account, sends no telemetry, and refuses to learn or predict in
password, payment or secret fields. Typing stays fully local; optional AI
rewriting is a separate, explicit action using **your own API key**.

> **Name note.** The plan analyses "Compilot" and flags the name overlap and
> trademark risk. This product is therefore named **Lekhok** (লেখক, "writer").
> The project folder keeps the original name `compilot` for continuity. There is
> no "Copilot"/"Compilot" branding in the app, package ids, or installers.

## What is built

| Piece | Status |
|---|---|
| `core/` — Rust prediction engine (Layer A) | ✅ 157 tests passing, 2 network tests ignored |
| `desktop/` — Tauri v2 Windows app (editor, suggestions, ghost text keys, stats, learning, BYOK AI, local model packs, caret AI icon) | ✅ Debug exe and NSIS installer build |
| `android/` — native IME, EN QWERTY + বাংলা direct/phonetic, ghost line + Tab, Rust core via UniFFI | ✅ Debug APK builds |
| Windows TSF IME — Avro phonetic, Bijoy Classic Unicode, English suggestions | ✅ Developer preview; Notepad smoke checks pass |
| Optional AI layer (OpenCode Zen/Go, other BYOK endpoints, verified local packs) | ✅ Desktop only; authenticated OpenCode inference awaiting a user-key live check |

### Public builds

The source is public at
[`rjruet/compilot`](https://github.com/rjruet/compilot) under the MIT License.
Windows installers and Android APKs are published from GitHub Actions to the
public [`rjruet/compilot-release`](https://github.com/rjruet/compilot-release)
repository:

- Every push runs tests and builds a debug APK; a push to `main` also builds the
  NSIS installer and a portable ZIP as private workflow artifacts.
- A `v*` tag (or a manual `Release` run) builds the release assets, checksums,
  and publishes them publicly. Secrets and signing setup are documented in
  [docs/release-setup.md](docs/release-setup.md).
- The public repository contains release assets and support documents, never
  source code or signing keys. The first preview is
  [Lekhok 0.1.0 preview](https://github.com/rjruet/compilot-release/releases/tag/v0.1.0-preview).

**Code signing policy:** free code signing provided by
[SignPath.io](https://signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/). See
[CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).

### Desktop app

- Live suggestions as you type: word completion, next word, up to 18-word phrase,
  and edit-distance-1 spelling correction.
- Bengali and English suggestions are **script-ranked**. Auto keeps the language
  at the caret first, while spelling, grammar and alternatives can still cover
  the other language in a mixed document.
- **Bengali typing, three layouts.** The floating-bar language picker and
  Settings → Writing language have a **Bengali keyboard** choice. `Ctrl+Alt+B`
  switches to বাংলা and cycles the three boards.
  - **Avro phonetic** — Latin keys become Bengali as each word ends
    (`ami bhalo achhi` → আমি ভালো আছি, `k+sh` → ক্শ, `kk` → ক্ক). Rules live in
    `core/src/translit.rs`; a small exception table covers words phonetics cannot
    reach (`kemon`, `school`).
  - **UniBijoy** — the sign-first positional board: `d` `j` → কি, `c` `j` `f` →
    কো, `g` `f` → আ, and `Shift` gives the second letter. A pre-base sign binds
    to the consonant that follows it, so **ভালবাসি হয়েছে** stays correct even
    mid-word.
  - **UniBijoy Old** — the historical four-layer board: consonant first
    (`j` `d` → কি), the original digit/o-kar positions, and **AltGr** for the
    independent vowels. Pre-base vowels, conjuncts, reph/phalas and Backspace
    recomposition use the same pure Rust composer.

  All run entirely on-device. For direct system-wide input, install/select the
  matching **Lekhok Bengali** TSF profile; the TSF profile is sign-first
  UniBijoy. The *Write anywhere* fallback still converts a finished Latin word
  with **Tab to fix**; transliteration is never drawn at the caret.
- **Autocomplete like typeahead:** the ghost sentence can wrap onto up to three
  lines across the screen. `Tab` accepts the whole suggestion, `→` accepts just
  the next word (so a long quote can be taken a word at a time), `Alt+→` cycles
  the best three suggestions, `Esc` dismisses, and any normal key rejects the
  ghost and keeps typing. Each action is rebindable. `Ctrl+Space` forces the
  ghost immediately without waiting for the pause; `Ctrl+Alt+F` reviews the line.
- Field-kind simulator (normal / password / email / URL / number) shows the
  privacy gate in action; secret-looking content is blocked.
- On-device learning with an inspectable phrase list, "Forget a word", and a
  local profile file.
- Stats: words saved, keystrokes saved, acceptance rate, typos fixed, WPM.
- Settings: suggestion length (1–18 words), suggestions shown (1–3), timing,
  pause 30 min / 1 hour.
- Saving settings never fails because a global shortcut is taken: the other
  settings are still saved, and a warning names the shortcut that stayed active.
- **AI actions** (rewrite, expand, shorten, grammar, translate EN↔BN, custom
  instruction) in this window run only on the editor's selection (or the whole
  editor when nothing is selected), never in the autocomplete path or on another
  app. For the focused app, use the caret icon or `Ctrl+Shift+Space`. Bring your
  own base URL + key — see [docs/ai-byok.md](docs/ai-byok.md).
- **Easy model setup.** Preset chips for Ollama, LM Studio, llama.cpp and the
  other cloud providers. **OpenCode** is one provider with **Zen** and **Go**
  lanes: separate base URLs and models, one shared Console key, and the required
  session header. *Find models* lists the active endpoint's catalogue grouped
  into **Free**, **Paid** and unpriced models.
- **Recommended model, one click.** Settings → Recommended on-device model lists
  Qwen3 0.6B / 1.7B / 4B and Qwen2.5 1.5B; the recommended row is chosen from
  this PC's RAM. The download is streamed with progress, checked for exact size
  and SHA-256, and installed through the same verifier.
- **Streams while it thinks.** The local model paints token pieces into the ghost
  as they decode, and typing cancels generation instead of waiting for an old
  answer. Partials use the same base/suffix/privacy gate as the final offer. The
  runtime keeps a 4K context and reuses the shared prompt prefix across calls.
- **Optional thread context.** **Use the window around the caret** is off by
  default. When on, the visible text of the focused control (up to 1,200
  characters) is sent as read-only context, never read in incognito/sensitive
  fields/disabled apps, and the exact reference block is previewable in Settings.
- **Optional GPU offload.** **Use GPU when available** is off by default. It
  prefers the bundled Vulkan llama.cpp runtime when `ggml-vulkan.dll` is
  available, offloads layers, and retries on CPU if the model cannot load on the
  GPU. Measured on an Intel UHD 630, the iGPU was slower than the CPU for Qwen3
  0.6B Q8_0 (11.6 vs 16.0 tok/s), so the toggle stays off unless a discrete GPU
  is measured.
- **Verified, then cached.** The selected pack is fully verified at install.
  The extracted GGUF is hashed once per session and reused; it is not
  re-extracted on every action. Measured Qwen3 0.6B Q8_0 memory: 1,125 MB CPU
  / 1,679 MB Vulkan loaded, with 8 MB / 243 MB retained after idle unload.
- **A tone for each app.** Settings → Apps has a per-app tone menu
  (Neutral, Professional, Friendly, Concise, Warm, Direct). Only non-neutral
  choices are stored; the ghost instruction gets one tone line.
- **Caret action menu.** Click the caret icon or press `Ctrl+Shift+Space` in an
  enabled app. The non-activating popup follows the app's dark, light or
  colorful theme and stays pinned to its target across transient UIA misses;
  the opening shortcut cannot be closed by key auto-repeat. It works on the
  selected text when there is one, otherwise on the entire focused field (up to
  8,000 characters; longer fields ask for a shorter selection instead of
  truncating). It offers Neutral/Friendly/Professional/Concise/Extend/Rephrase/
  Proofread/Summarize/Expand in one custom picker, and picking an action never
  closes the popup. **Run** shows the generated result in the popup with a
  working animation and changes nothing in the target; **Apply** commits that
  exact preview (replacing the whole field, or only the selection) and **Copy**
  puts it on the clipboard for reading elsewhere. Both buttons stay available;
  Copy is the primary button for mouse/selection focus and Apply for keyboard/
  caret focus. `←`/`→` cycle actions, Enter runs or applies, `Ctrl+C` copies,
  Esc closes, and any other key dismisses the popup before reaching the app.
  Apply re-checks the app, foreground target, and full field text or selection
  and refuses a stale target instead of pasting into changed text; sensitive
  or blocked fields close the popup and are never changed. The caret icon
  animates three busy dots while any AI request runs (automatic ghosts, forced
  suggestions and popup Run). An empty field can use the clipboard as the
  source through an explicit checkbox (bounded and filtered, never stored).
- **Ghost activity, not telemetry.** Settings shows this session’s ghosts shown,
  accepted, dismissed, acceptance rate, model outcomes, and first-token p50/p95
  for local calls. Counters stay in memory and never leave the PC.
- **Verified local model packs.** Install an Android-style `.lekhokmodel` ZIP;
  Lekhok verifies its exact size, SHA-256, schema, RAM, languages and
  capabilities, stores multiple packs, and runs the selected GGUF through the
  bundled x64 llama.cpp runtime. Loading is lazy; an explicit AI action or the
  opt-in ghost (when **Local model pack** is chosen) can invoke it. Packs are
  user-supplied and unsigned; catalog downloads are SHA-256 verified but not
  publisher-signed.
- **Themes**: dark, light and colorful; the compact floating bar uses a neutral graphite strip.
- No network access except an AI call you explicitly run and the update check:
  Lekhok reads only public release metadata from the `rjruet/compilot-release`
  GitHub repository to notify you of a newer build. That check sends no
  personal text. **Update now** downloads and verifies the standalone app
  against the release `SHA256SUMS.txt` before installing; **Auto-update** is
  opt-in and performs the same verified download and install automatically.
  Preview builds are unsigned.

### Floating bar — the system-wide soft keyboard

- **Ctrl+Alt+K** toggles a compact, always-on-top control strip from anywhere. It
  has no text field of its own: it carries the mic, the language pill and the
  power/status button, and the writing happens in the app behind it. Settings and
  the full editor stay in the tray menu.
- Drag it by the empty toolbar area. It is not in the taskbar and remembers the app
  that was in front when it opened.
- The mic dictates on this PC (see **Voice writing** below). The language pill
  switches Auto / English / বাংলা without opening settings.
- Settings → Apps lists every app with a switch, so suggestions can be turned
  off per app.
- Sending is the only moment Lekhok types into another app; there is no global key
  logger.
- The strip stays quiet: the credit **Developed by MindCoder** is the tooltip of
  its drag grip, not a chip that takes bar space. The footer appears only while
  the microphone has a status to show.
- Close hides to the system tray. Tray menu: Open, Floating bar, Pause 30 minutes,
  Quit. Optional **Start with Windows** launches hidden in the tray.

### Write anywhere — the inline ghost line

- Opt-in in Settings → **Write anywhere**. After you pause, Lekhok reads the text
  before and after the caret, plus up to 600 characters of nearby context where
  Windows exposes it, through UI Automation. It draws a grey ghost continuation
  **at the caret**, in the size of the text you are typing. `Tab` accepts it as
  real keystrokes, `→` takes one word, `Alt+→` cycles the best three, and `Esc`
  dismisses it. There is no popup and no panel. If Windows cannot report the caret
  rectangle, the ghost stays hidden rather than painting in the wrong place.
- **Tuned to your eye.** Settings → Write anywhere has ghost opacity, bold, seven
  color-blind-safe palettes (light and dark), short/medium/long suggestion length,
  and instant/balanced/on-pause model timing. Accept, next-word, dismiss and cycle
  keys are rebindable, including Shift/Ctrl chords (Tab / → / Esc / Alt+→ by
  default); a conflicting chord falls back on save. The global Suggest-now key
  (Ctrl+Space by default) is also rebindable.
  **Incognito** keeps Tier 0 working while stopping every model call, local or remote.
  Where Windows exposes it, the ghost also copies the host font's family, weight,
  italic and underline, and the model pass is withheld when the focused prose holds
  a link, an email address, a card/account number or a long opaque token.
- **Only the apps you enable.** Settings → Apps starts every app off. Apps you
  focus while Write anywhere is on appear in the list (id and display name only);
  enable the ones you trust. Password managers and finance apps stay blocked by
  policy whatever the switch says.
- **Learns only what you opt into.** **Learn my finished sentences here** is off
  by default. When on, your own completed words and short phrases are learned
  incrementally on word boundaries, pauses or sentence punctuation in an
  enabled app (so chat editors that clear on Send still capture completed
  words), and locally accepted suggestions add only the new word/phrase they
  inserted. Model text, incognito, sensitive fields, disabled apps, links,
  emails, card numbers and long tokens are never learned. The profile is a
  plain JSON file on this PC; review or forget learned phrases in the editor's
  "Learned here" list.
- **Metadata-only diagnostics.** Settings -> Ghost activity includes a
  Write-anywhere diagnostics panel showing app, reader path, gate, field kind,
  local/alternate counts, active source, AI/proofreading state, timing and the
  last no-offer reason. It never displays or stores field text, titles, URLs,
  keys or paths.
- **Works mid-sentence.** The text after the caret is preserved: accepting at
  `hel| world` produces `hello world`, never `hellolo world`. A caret inside a word
  only gets a change that replaces typed text, not an append.
- **What you see is what Tab types.** A correction is shown as `old → new`, built
  from the same plan that is typed; grammar fixes are scoped to the edited word, not
  the whole line. Accepting lands the caret after the accepted text at the end of
  the line in the editor and, when a host leaves the caret before synthetic text,
  the assist path moves it there once without changing text. If the line or the
  text after the caret changes before you press `Tab`, the offer is dropped rather
  than applied to the wrong place.
- Works where Windows exposes the text field: Word, Notepad, Gmail and other browser
  text boxes, WhatsApp Desktop, AI chat, Sheets' cell editor. Fields Windows does not
  expose (some canvas apps) are skipped rather than guessed. Compatibility is still
  being verified app by app — see [docs/implementation-status.md](docs/implementation-status.md).
- **Per-app control.** Settings → Apps switches suggestions off for a named app; the
  process name is also checked against the password-manager and finance block list
  before anything is read or offered.
- **Caret AI icon.** Settings can show a small native icon beside an editable
  caret. It uses only app/field/caret metadata, never reads text, and stays hidden
  in sensitive or disabled apps. Clicking it opens the caret action menu without
  stealing the caret or focus; while an AI response is in progress the icon
  animates its three busy dots. `Ctrl+Alt+A` remains the separate text-only
  AI Assist panel.
- **Local-first suggestions with a visible AI parallel lane.** Learned words and
  phrases from your local profile paint on the first observed line change and
  stay the primary ghost (known word completion can start after two characters;
  two-character prefix buckets keep the lookup bounded as the profile grows).
  When **Use AI for uncommon continuations** is on, AI runs after the chosen
  delay and streams its full-sentence draft into a visible secondary slot
  (`AI drafting…`, then the streamed text) while the local suggestion remains
  primary; the cycle key switches to it. If no local suggestion exists, AI
  fills the primary ghost. Source badges show `Local`, `AI` and `AI fix`.
  Sending the focused text and read-only nearby context happens only for this
  explicit opt-in. Choose **Local model pack** to run a verified
  `.lekhokmodel` download entirely offline, or **Cloud endpoint** for the BYOK
  configuration. Off by default.
- **Proofread with AI (opt-in).** A separate toggle sends the focused line to
  the selected model source after a longer pause for spelling, grammar and
  punctuation. Non-streaming responses are aligned into exact single-token
  `old → new` AI fix chips; multi-token rewrites, no-op, cross-script, value-only
  fields, sensitive content, incognito and disabled apps are rejected. AI fixes
  never replace a local primary or visible fix chip and are never learned.
- **Notepad++ and WhatsApp Web.** The Scintilla reader now reads the text before
  the caret and the suffix after it, allowing span-safe mid-line fixes while
  suppressing append ghosts where real text follows the caret. Chromium
  contenteditables have a bounded raw-view editable fallback, and WhatsApp Web's
  "Type a message" composer is classified as Chat and stays eligible. Real
  live checks in those apps remain pending.
- **Ctrl+Alt+P** pauses or resumes the ghost line from anywhere. Password fields,
  Lekhok's own windows and non-text controls are never read; keystrokes are never
  recorded.
- **Bengali at the caret.** With বাংলা selected, a Latin line is treated as
  Bengali being spelled out, not as English prose, and the chosen board applies
  (**Avro**, sign-first **UniBijoy**, or consonant-first **UniBijoy Old**). When
  a word is finished with a space, the overlay offers a single **Tab to fix**
  key that replaces that word with its Bengali spelling — `tomar ` → তোমার,
  `dj` → কি under UniBijoy, or `jd` → কি under UniBijoy Old.
  Transliteration is never drawn after the caret, in any app: only the finished
  Bengali word is ever typed, so the focus point never shows Latin ghost text.
  English completions and the AI pass are skipped for a Latin line in this mode.
  The LTR caret cannot delete a word without knowing its exact end, so fields
  that expose only a value (not a caret index) get no Bengali fix.
- **Word-by-word acceptance.** `→` takes only the next word of the ghost, so a
  long sentence can be accepted in pieces; `Tab` takes all of it.

### Voice writing

- The mic on the floating bar dictates in English or বাংলা through Windows'
  own on-device speech recognizer (`Windows.Media.SpeechRecognition`). Audio is
  processed by Windows on this PC; no audio is recorded, stored or uploaded.
- A finished sentence is typed into the app that had focus before the bar opened,
  using the same focus-restore and synthetic-Unicode path as sending.
- The bar shows *Listening in English (US)* / *বাংলা (ভারত)* and the error text
  when a microphone or speech engine is missing. Windows must have a speech
  language installed (Settings → Time & language → Language & region → Speech);
  a Bengali engine is needed for বাংলা and is not present on every Windows
  edition. Missing languages are reported by name instead of listening in the
  wrong one.
- Leaving the bar or pressing the mic again stops listening; a sentence that is
  still being recognized when you stop is discarded, not typed.

### Android keyboard

- System IME (`InputMethodService`) with two subtypes: **English (US)** and
  **বাংলা (বাংলাদেশ)**.
- **Bengali phonetic (Avro) is the default Bengali mode.** English QWERTY keys
  become Bengali at word end (`ami bhalo achhi` → আমি ভালো আছি), the live Bengali
  word appears in the ghost line, and `স` switches to the direct layout; `ফ`
  switches back. The scheme is remembered.
- English QWERTY with **Tab where Shift used to be**: tapping Tab accepts the
  top suggestion (completion, spelling or grammar); long-press Tab toggles
  shift for capitals and the Bengali second page.
- **One ghost line**, full width above the keys: tap anywhere on it or press
  `Tab` to accept, `✕` dismisses. There are no suggestion chips.
- The keyboard runs the **Rust core through UniFFI** (`core-ffi/`, JNA), with
  the old Kotlin engine only as a load-failure fallback. The profile lives at
  `filesDir/lekhok-profile.json`.
- Learns words, bigrams and trigrams on device, pruned and entirely local. No
  `INTERNET` permission is declared.
- Password, email, URL, phone, number and date fields: no suggestions, no learning.
- বাংলা/EN switch on the bottom row; follows the selected system subtype.

## Layout

```
compilot/
├─ core/                  Rust engine + BYOK AI layer (shared logic)
├─ desktop/               Tauri v2 desktop shell (TypeScript UI in web/)
│  ├─ caret-icon/         Native caret-adjacent AI icon
│  └─ src-tauri/resources/ Pinned llama.cpp runtime + TSF payload staging
├─ windows-ime/           Windows TSF Avro, Bijoy Classic Unicode, English suggestions
├─ android/               Native Android IME (Kotlin, no runtime deps)
├─ web/                   Original prototype assets
├─ docs/                  Policy, architecture, scope, environment, key handling
└─ lightkey-typeahead-feature-plan-bn.md
```

## Build and run

### Desktop (Windows)

```powershell
cd C:\My_Java_Home\keyboard\compilot\desktop
npm install
npm run build
cd src-tauri
cargo build
```

Run the debug build:

```powershell
C:\My_Java_Home\keyboard\compilot\desktop\src-tauri\target\debug\lekhok-desktop.exe
```

Release + NSIS installer (needs `%USERPROFILE%\.cargo\bin` on `PATH`):

```powershell
cd C:\My_Java_Home\keyboard\compilot\desktop
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
npx tauri build
```

Installer output: `desktop/src-tauri/target/release/bundle/nsis/Lekhok_0.1.1_x64-setup.exe`.
It bundles the TSF payload and the pinned x64 llama.cpp runtime. The release
executable is `desktop/src-tauri/target/release/lekhok-desktop.exe`.

### Android

```powershell
cd C:\My_Java_Home\keyboard\compilot\android
$env:JAVA_HOME = "C:\Program Files\Java\jdk-21"
.\gradlew.bat :app:assembleDebug
```

APK: `android/app/build/outputs/apk/debug/app-debug.apk` (minSdk 26, targetSdk 35).

Install and enable:

```powershell
adb install -r C:\My_Java_Home\keyboard\compilot\android\app\build\outputs\apk\debug\app-debug.apk
adb shell ime enable com.lekhok.keyboard/.LekhokImeService
adb shell ime set com.lekhok.keyboard/.LekhokImeService
```

Or open **Lekhok** and follow the two setup buttons. The setup screen now shows
whether Lekhok is merely enabled or actually selected. Tap its test text box
before opening the keyboard picker; some emulators suppress the picker when no
input field is focused.

### Tests

```powershell
cd C:\My_Java_Home\keyboard\compilot\core
cargo test
cd ..\desktop\src-tauri
cargo test
cd ..\..\bench
cargo run --release -- --check
```

`core` covers the predictor (including learned prefix buckets), bilingual
ranking, transliteration, the sign-first UniBijoy and historical UniBijoy Old
composers, privacy gates, caret-scoped grammar edits, disabled-app blocking and
the forgotten-word profile rule (172 tests, plus two ignored live OpenCode
catalogue tests). `desktop` covers the assist offer/apply plans, ghost key
bindings and continuation clamping, local-first primary with visible secondary
AI streaming, AI proofreading span alignment, metadata-only diagnostics,
Scintilla mid-line splitting, OpenCode lane migration and shared-key handling,
verified model-pack storage and fail-closed runtime, host font sanitising, the
prose PII guard and the caret-popup whole-field/selection contracts (112 tests,
plus five ignored local-model/live-release probes). The standalone caret-icon
crate has 23 unit tests and a manually exercised Windows native-window contract.

`bench` is the accuracy and latency gate: it runs the real core over JSONL
corpora, reports top-1/top-3/MRR, keystroke savings, spelling and grammar
precision/recall, and fails the build when a metric regresses or the p95 latency
ceiling is crossed. Its held-out split deliberately excludes the engine's seed
lines, so it measures generalization rather than phrase memorization. See
`bench/README.md` and `bench/thresholds.json`.

## Privacy invariants

These are product rules, not settings:

1. Typing, learning, prediction and voice recognition are local. There is no
   telemetry and no typing data or audio leaves the device. The only background
   network request is an update metadata check against the public release
   repository; it contains no user text and can only show a notice or, when the
   writer enabled Auto-update, install a SHA-256-verified update.
2. Password fields, password managers, finance apps, card-like numbers and
   secret tokens are never suggested on and never learned.
3. The AI key is stored in Windows Credential Manager (desktop), is never
   written to the profile/config file, never logged, and never put in a URL.
4. AI is opt-in and off by default. Autocomplete and the ghost line use the local
   engine unless **Use AI for uncommon continuations** is switched on, and that
   switch states whether the line goes to a downloaded local model or to a cloud
   endpoint. A learned local suggestion stays primary; AI only adds a cycle
   alternate or fills the ghost when no local suggestion exists. Plain typing
   never reaches a model otherwise.
5. Android declares no `INTERNET` permission; the mobile keyboard cannot make
   network calls.

## Roadmap (from the plan)

The MVP slice is implemented at app level. Still open, in plan order:

- **v1 (partly built)** — the opt-in OS-wide ghost line on Windows (UI Automation)
  and per-app on/off are done; still open: browser site/field rules, styles,
  teach/forget management UI, vocabulary import, more languages, clipboard context
  (opt-in), read-aloud.
- **v2** — macOS system-wide, profile backup/restore, enterprise team features,
  localization of the UI, and broader model quality/resource evidence.
- Update notifications and verified Windows updates are built (manual **Update
  now**, opt-in **Auto-update**, and an automatic available-update notice).
  There is no licensing or trial code: Lekhok is free to use.

See [docs/mvp-scope.md](docs/mvp-scope.md) for the item-by-item status and
[docs/android-core-bridge.md](docs/android-core-bridge.md) for moving Android
onto the Rust core.

## License

Lekhok is released under the [MIT License](LICENSE). The Windows release
binaries are signed under the [code signing policy](CODE_SIGNING_POLICY.md).
