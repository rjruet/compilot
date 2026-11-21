# Architecture

Lekhok follows the plan's three-layer model. Only Layer A is required for
typing; everything above it is optional and explicit.

```
Layer C  optional AI (BYOK, explicit action)      desktop: core/src/ai.rs
Layer B  context, style, per-app tuning           partial: focused-app identity, per-app disable, caret context
Layer A  on-device prediction, learning, spellfix core/src/*
```

## Data flow (desktop)

```
keystroke ──► Tauri command `predict`
                 │
                 ├─ Engine::predict
                 │    ├─ PrivacyPolicy: field kind, blocked app, secret scan
                 │    ├─ Predictor::complete   (prefix, script filter, bigram boost)
                 │    ├─ Predictor::next       (phrase chain / next word, script filter)
                 │    └─ Predictor::spellfix   (edit distance ≤ 1, script filter)
                 │
                 └─ Prediction { kind, text, blocked?, latency_ms, stats }

accept / Tab ──► `observe` ──► counts update ──► profile.json (debounced)
```

- The UI holds no prediction logic. `Engine::predict` is the single gate, so a
  new shell cannot accidentally bypass privacy or script filtering.
- `core/src/model.rs` defines the wire types (`PredictRequest`, `Prediction`,
  `FieldKind`, `SuggestionKind`, `Preferences`, `Stats`).
- `core/src/profile.rs` persists words, bigrams, trigrams and settings to a JSON
  profile on disk. The Android IME currently keeps an equivalent profile in
  `SharedPreferences` because it does not yet link the Rust core.

## Script ranking and explicit language locks

`tokenizer::script_of` classifies a token as Bengali (U+0980–U+09FF), Latin, or
other. Every candidate path in `predictor.rs` passes through
`script_compatible(word, target)`:

- Word completion and spelling stay in the script of the word being typed.
- With `Language::English` or `Language::Bengali`, next-word/phrase candidates
  are filtered to that script.
- With `Language::Auto`, the caret script is ranked first and the other script
  can be returned as an alternative. This prevents a mixed document from being
  hard-locked to whichever language appeared last.
- Punctuation-only or mixed contexts (`Script::Other`) are not restricted.

This lets a bilingual user type "আমি" and "I" in the same session while keeping
the most relevant script first.

## Learning and pruning

- `observe` records word counts, bigrams and trigrams; the core prunes to
  bounded maps (see `predictor.rs` / `profile.rs`) so the profile stays small.
- `forget` removes a learned word and every pair/triple that contains it.
- Android uses 900 words / 1500 bigrams / 900 trigrams, encoded as JSON arrays in
  `SharedPreferences`, written every 3 observations and on input finish.

## Adaptive timing

`core/src/adaptive.rs` tracks typing rhythm and decides whether to show a
suggestion immediately or wait a little. The plan's non-functional target is
< 50 ms from keystroke to suggestion for local prediction; the engine is
deterministic map lookups and stays well inside that budget for the profile
sizes above.

## Optional AI layer

`core/src/ai.rs` is provider-agnostic:

| Format | Request | Auth |
|---|---|---|
| `openai_compatible` | `POST {base}/chat/completions` | `Authorization: Bearer <key>` |
| `anthropic` | `POST {base}/messages` | `x-api-key`, `anthropic-version` |
| `google` | `POST {base}/models/{model}:generateContent` | `x-goog-api-key` header |

- Arbitrary base URL; `http://` allowed only for loopback hosts (Ollama, LM Studio).
- The key is read at call time from Windows Credential Manager (service
  `app.lekhok.desktop`, account `ai-api-key`), with a `LEKHOK_AI_KEY` env
  fallback for development. It is never serialized to `ai-config.json`.
- `prepare()` builds the request and validates input *before* budget is spent;
  `begin_request()` increments a 30-day rolling request counter.
- Error text is sanitized: HTTP bodies are truncated and secret-looking values
  are redacted. The key never appears in errors, logs, or URLs.
- Secret-content detection (long digit runs, token-like strings) checks the text
  and any read-only surrounding context before the request is built.

AI never runs on a keystroke. Explicit actions send the selected text and show a
review panel. The opt-in Write-anywhere assist may refine the focused text after
a short idle pause; it sends that text plus read-only nearby context, and only
offers a suffix-safe replacement that the writer must accept.

## Shells

### Desktop

Tauri v2: Rust commands in `desktop/src-tauri/src/main.rs`, TypeScript UI in
`desktop/web` + `desktop/src/main.ts`. `withGlobalTauri` is on, so the UI calls
`window.__TAURI__.core.invoke`. It has an editor, and an opt-in **Write anywhere**
overlay (`assist.rs`) that reads the focused field and up to 600 characters of
nearby context through Windows UI Automation, classifies common private field
roles, and types accepted text with `SendInput`. It is not a TSF/IME service:
direct Bengali keystrokes in other apps, browser-host scoping, and text-change
events instead of polling are still open.

### Android

`android/app/src/main/java/com/lekhok/keyboard/`

- `LekhokImeService.kt` — `InputMethodService`; programmatic keyboard, two
  layouts, suggestion bar, privacy gate, learning hook.
- `BilingualEngine.kt` — Kotlin mirror of the Layer A behaviour. It is
  deliberately dependency-free (no Compose, no network libraries) so the IME
  starts fast and the APK stays small. It includes local completion, spellfix
  and high-confidence English/Bengali grammar suggestions.
- `MainActivity.kt` — enable/choose keyboard steps and privacy summary.

The Kotlin engine exists because the Rust core is not yet bridged. See
[android-core-bridge.md](android-core-bridge.md); when that lands, `BilingualEngine`
becomes a thin adapter over UniFFI and the two implementations stop drifting.
