# Architecture

Lekhok follows the plan's three-layer model. Only Layer A is required for
typing; everything above it is optional and explicit.

```
Layer C  optional AI (BYOK, explicit action)      desktop: core/src/ai.rs
Layer B  context, style, per-app tuning           partial: focused-app identity, explicit app allow-list, caret context, alternatives, opt-in sentence learning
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
  profile on disk. Android uses the same Rust core through UniFFI and the same
  version-3 profile schema; there is no separate Kotlin predictor.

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

## Language identification and 20 packs

`core/src/langpack.rs` is the Phase 3 floor:

- 20 packs: EN, BN, ES, FR, DE, PT, HI, UR, AR, RU, TR, ID, MS, FA, TA, TE,
  EL, HE, UK, VI.
- Each pack carries a script, high-frequency words and a few spelling markers.
- `classify_text` first collects unambiguous evidence per script, then assigns
  ambiguous or unknown tokens to that script's dominant pack. A word shared by
  two packs is not credited to whichever pack happens to be first.
- `Predictor::next_bilingual` weights the non-caret script by its share of the
  recent context, so a genuinely mixed line lets both scripts compete.

The per-language dashboard is `bench --bin langpacks`; its 60 cases are
synthetic and must not be presented as licensed benchmark data.

## Optional neural tier

`core/src/runtime.rs` defines the `Reranker` contract. `core/src/model_manager.rs`
owns the lifecycle: manifest, SHA-256, size, backend support, memory gate, idle
unload, and fail-closed fallback. `core/src/tier1.rs` is a checked-in linear
feature model used in shadow mode. Its promotion margin is deliberately
unreachable, so `predict_reranked` returns the Tier 0 order until a trained
asset is evaluated. The ablation report is `bench --bin ablation`.

## Learning and pruning

- `observe` records word counts, bigrams and trigrams; the core prunes to
  bounded maps (see `predictor.rs` / `profile.rs`) so the profile stays small.
- `forget` removes a learned word and every pair/triple that contains it.
- Android writes the same profile JSON through the Rust core; it no longer keeps a
  separate Kotlin count map.
- Personal learning goes through `desktop/src-tauri/src/learning.rs` on a bounded
  ordered background worker, off the keystroke path. Editor commits
  (boundary pause, Enter/Shift+Enter, blur) and external UIA chunks are
  normalized and checked against correction memory, local dictionary valid
  words/phrases and builtin/dictionary typo fixes first. Only the unresolved
  token spans may use the explicit `learningAiSpelling` setting (off by
  default): the configured local model pack or cloud endpoint receives only
  those unresolved words (never the surrounding line), returns spelling-only
  corrections which are validated for word count, script, case, punctuation,
  protected tokens (URLs/emails/numbers) and small edit distance; failures keep
  local text. Valid single-token fixes are remembered in the existing
  correction map and the corrected text is stored through
  `Engine::learn_corrected` / `Predictor::observe_new_only`, which skips
  forgotten entries, removed tombstones and exact existing words, phrases and
  n-grams without incrementing counts. Dictionary-valid words/phrases are also
  skipped from learning while context n-grams/new phrases can still be stored
  once. Pause now stops learning submissions and queued worker jobs; the shared
  core privacy guard (`PrivacyPolicy::is_learnable_text`) also gates FFI observe
  for Android. Profile schema 4 adds `removed_phrases` and
  `removed_corrections` tombstones that sync/backup merges union and filter
  against; AI-inserted editor text (including accepted editor AI continuations),
  accepted AI chips and AI-spelling attempts for forgotten words stay out of
  learning.
- Profile schema 4 also backs the **Clean & correct learned data** action
  (`core/src/repair.rs`, `Engine::preview_learned_repair_with` /
  `apply_learned_repair`, desktop `learned_data_repair_preview` / `_apply` /
  `_restore`). The preview is deterministic/local-only: the desktop supplies the
  installed dictionary validator and frequency suffix-correction oracle; garbage
  rules remove secrets/links/numbers/opaque tokens, invalid dictionary words,
  short/suffix fragments, dangling/duplicate/invalid phrases, bad corrections,
  garbage forgotten entries and stale recency. Local grammar/spelling fixes
  include hard `grammar.rs` rules, "work proper → work properly" and
  dictionary-frequency truncation corrections (for example `hich → which`,
  `pply → apply`, `urings → sources`, `raft → draft`, `heir → their`). Apply
  backs up the profile first, applies the stored preview atomically, tombstones
  removed/repaired phrases/corrections, invalidates queued learning jobs
  (`learning::clear_pending`), refreshes Tier 0 and supports restoring the last
  backup. `clean_learned_words`/repair backups keep the newest three copies.
  Passphrase-encrypted backup/Drive sync (`Argon2id + AES-256-GCM`) carries the
  tombstoned profile.

## Adaptive timing

`core/src/adaptive.rs` tracks typing rhythm and decides whether to show a
suggestion immediately or wait a little. The plan's non-functional target is
< 50 ms from keystroke to suggestion for local prediction; the engine is
deterministic map lookups and stays well inside that budget for the profile
sizes above.

## Optional AI layer

`core/src/ai.rs` is provider-agnostic. OpenCode is one provider with two lanes
that share a key but keep independent URLs/models:

| Lane | Chat base | Model list |
|---|---|---|
| Zen | `https://opencode.ai/inference/openai/v1` | `https://opencode.ai/inference/v1/models` |
| Go | `https://opencode.ai/inference/go/openai/v1` | `https://opencode.ai/inference/go/v1/models` |

Both send `Authorization: Bearer`, an identifiable User-Agent and a stable
`x-opencode-session`. Other formats remain:

| Format | Request | Auth |
|---|---|---|
| `openai_compatible` | `POST {base}/chat/completions` | `Authorization: Bearer <key>` |
| `anthropic` | `POST {base}/messages` | `x-api-key`, `anthropic-version` |
| `google` | `POST {base}/models/{model}:generateContent` | `x-goog-api-key` header |

- Arbitrary base URL; `http://` allowed only for loopback hosts or RFC1918 private LAN IPv4 addresses (`10/8`, `172.16/12`, `192.168/16`). Public endpoints require HTTPS; LAN HTTP is unencrypted and is an explicit user choice.
- The key is read at call time from Windows Credential Manager (service
  `app.lekhok.desktop`, account `opencode-api-key`), with a `LEKHOK_AI_KEY` env
  fallback for development. Legacy `ai-api-key` credentials migrate only after a
  successful copy. The key is never serialized to `ai-config.json`.
- `prepare()` builds the request and validates input *before* budget is spent;
  `begin_request()` increments a 30-day rolling request counter.
- Error text is sanitized: HTTP bodies are truncated and secret-looking values
  are redacted. The key never appears in errors, logs, or URLs.
- Secret-content detection (long digit runs, token-like strings) checks the text
  and any read-only surrounding context before the request is built.

AI never runs on a keystroke. Explicit actions send the selected text and show a
review panel. The opt-in Write-anywhere assist is local-first: learned words and
phrases from the local profile (including known word completion after two
characters) paint on the first observed line change and remain the primary
ghost. Learned prefix buckets bound completion lookup as the profile grows, and
completed words are observed on word boundaries so chat editors that clear on
Send still feed the profile when learning is enabled. When the learned engine
has no offer, deterministic trailing-word completion (`DictionaryLexicon::
complete_prefix` via `DictionaryState::complete_local` then `complete_shared`)
checks the installed local dictionary and then the synced shared side cache at
an exact line end with a clear suffix, privacy/secret gates and valid-word
guards; frequency-ranked single words win when the pack has frequency rows,
otherwise sorted valid words, and offers use `OfferOrigin::DictionaryLocal` /
`DictionaryShared` (`local-dictionary` / `shared-dictionary`).

Automatic AI ghost and proofread requests wait for a quiet line and are gated by
`should_request_auto_ai(local_quiet, has_local_offer)`: by default they start
only when no local learned/dictionary offer is present. A visible local offer
stays primary and suppresses automatic AI until a local miss or explicit action;
when AI does run it sends focused text plus read-only earlier-field context and
offers only a suffix-safe replacement the writer must accept, frozen until the
validated final answer is ready. Automatic ghost/proofread exclude opt-in
visible-window text (`automatic_ai_reference`), so background page repaints do
not cancel in-flight requests or poison memo/fingerprint keys; explicit
caret-menu actions and the Settings preview keep the full opt-in reference.
A visible fix chip is never overwritten by automatic AI; explicit Suggest-now
may append an AI alternate without replacing the fix. The opt-in
`assistParallelProofread` setting lets automatic proofread run beside local
fixes while local fixes stay primary: AI fixes whose changed span overlaps a
local offer are dropped before display, and both external offers and editor
inline chips merge local first, AI only for non-overlapping spans.

Local Tier 0 work is optimistic and off the UIA loop. The assist loop queues a
snapshot on the first observed change to a single latest-wins
`lekhok-ghost-local` worker, which builds offers on its own thread and paints
only if its sequence and generation are still current. A bounded 400 ms
snapshot cache keys app, target, line, suffix, full context, field kind/exact,
language/phonetic/app-enabled and dictionary-typo settings so repeated polls do
not rescan. `DictionaryLexicon` pre-decodes frequency-ranked correction
candidates, memoizes per-word typo results, and external automatic offers use
`last_typo_fix` (nearest/last word) instead of scanning the whole line;
`Engine::finish_word_fix` applies the same privacy gate and prefix-fix rules
without a second full prediction, and `inline_corrections` runs as an async
Tauri command so the editor webview stays responsive. `DictionaryState` keeps
the verified lexicons in RAM without retaining duplicate parsed pack JSON. The
local worker, cache and overlay paths report metadata-only diagnostic counters
(`last_local_us`, `last_local_build_us`, `local_worker_jobs`,
`local_worker_drops`, `local_cache_hits`, `overlay_emit_skips`,
`overlay_place_skips`), and debug traces record metadata-only startup timing
for profile and dictionary loading.

A separate opt-in **Proofread with AI** lane waits for a longer idle pause and
one-at-a-time model availability, then requests corrected text only when no
local suggestion matched the quiet line (or alongside visible local fixes when
the opt-in parallel setting is on, with overlapping AI spans dropped). It uses
the same fast ghost model/fallback chain and bounded budget (512 tokens, 5 s)
through a streaming cancellable request, so a proofread stops promptly when the
focused line/suffix/app/target changes or an explicit action preempts it. The
alignment accepts exact single-token replacements, emits them as
`[ old → new ]` span-scoped fix chips matching the playground correction-chip
style, and rejects token-count rewrites, no-ops, cross-script changes,
value-only fields, sensitive content and stale results. AI fix offers keep
`OfferOrigin::AiFix`, so accepting one never learns model text. The editor's
inline AI grammar pass uses the same bounded proofread helper; its local chips
stay primary in parallel mode and AI chips are merged only when non-overlapping.
The inline ghost stays a single playground-style continuation line: regular
weight, faint theme-tinted palette, host family/size, with no inline source pill,
key hint or secondary line. A small badge above the caret reports `LOCAL` or `AI`
(and the active alternative count); the payload carries host font size/line
height and physical caret/line geometry for exact inline placement. Settings
diagnostics is metadata-only: app, reader path, gate, line length flags, counts,
timing and hide reason, with no field text, titles, URLs, keys or paths; debug
traces were scrubbed to lengths/metadata.

The desktop shell now resolves external selection meanings through one shared
`compute_definition()` path used by editor and the non-activating
`meaning-popup` window (opened only on the explicit configured shortcut; the
selection/word is read on that action, gated by the same app/privacy rules and
never stored). `show_meaning_popup()` uses Win32 `SW_SHOWNOACTIVATE` on Windows
(skipping a redundant show when already visible) instead of Tauri's activating
`window.show()`, keeping foreground on the source app for capture. The popup
opens immediately with a loading frame/spinner before selection capture or any
network stage: external capture runs in a background task in the order privacy
metadata → direct Scintilla selection messages (`SCI_GETSELECTIONSTART` /
`SCI_GETSELECTIONEND` / `SCI_GETCHARAT`) for Notepad++/SciTE → foreground-PID-
guarded UIA selection → bounded clipboard copy guarded by the original
foreground PID before clearing/sending Ctrl+C (restoring clipboard if focus
moved) → foreground-PID-guarded caret word, with a cursor anchor that re-anchors
to the captured selection; editor lookup shows an inline spinner before
`dictionary_lookup`. The latest loading/result payload is cached in Rust and
pulled by the popup after its event listener attaches, so creation/reload races
do not lose the first result. Popup/lookup generations and
`meaning_lookup_cancel` prevent stale captures or results from appearing after
close, hide, typing, or a new shortcut. Explicit meaning metadata/focused-field
readers accept readable read-only views (selection, bounded clipboard restore
polling ~720 ms, caret word) while automatic ghost/icon/menu readers keep
requiring positive writable evidence; password, sensitive-field, blocked-app/
site, secret and incognito gates remain shared. Metadata password checks retry
briefly and fail closed if still unknown; the popup watcher hides after two
consecutive foreground-loss polls (~400 ms); capture method and fallback stage
emit metadata-only trace codes, never query text. Explicit meaning/explain/menu
actions preempt background local ghost and proofread work and wait up to 20 s
for the single local runtime slot.
Lookup order is installed offline pack → synced shared side dictionary cache →
optional Google Translate web dictionary (consumer endpoint
`clients5.google.com/translate_a/single` with `client=dict-chrome-ex`; query in
a form-encoded POST body, experimental, no credentials, translation/phonetic/
POS-grouped terms) → independent meaning/translation AI source
(`meaningAiSource`: `off` default on fresh installs, `local` active verified
`.lekhokmodel` pack via `LocalModelRuntime::has_active_pack`/
`active_pack_label` and `run_meaning_ai`, or `cloud` configured Cloud AI/BYOK
endpoint; migrated once from legacy `assistAiSource` only when the field was
absent, explicit value wins, backed up/merged separately and never shared with
the ghost source). Settings → Offline Dictionary exposes **Meaning & translation
AI** with Off / Local model pack / Cloud endpoint (BYOK); the popup labels the
result `AI · Local model pack · <pack>` or `AI · Cloud endpoint · <model>`.
Google failures silently fall through to AI; off returns an explicit message;
only the explicit shortcut can invoke either, and sensitive/blocked/incognito
fields never do. Legacy Cloud Translation credentials/files are removed
best-effort at startup; the web setting is off by default and excluded from any
credential storage. Bengali-script lines render under **বাংলা অর্থ** before
English gloss, and an explicit `dictionary_ai_explain` action uses the same
independent meaning AI selector and handles entries without Bengali local
definitions. Editor and external typo checks share
`collect_inline_corrections_with()`, including dictionary typo offers when the
opt-in toggle is on. The icon and ghost readers tolerate transient UIA misses
with bounded grace/hysteresis and expose metadata-only hidden reasons; issue
metadata is kept in a bounded `lekhok-diagnostics.jsonl` ring with no field
text, titles, URLs, paths, keys or tokens.

The desktop shell also enforces an explicit app allow-list: an app is silent
unless enabled in Settings, regardless of the engine's legacy blocklist. A
per-app tone preset (professional, friendly, concise, warm, direct; neutral by
default) is appended to the model instruction. Opt-in learning from enabled
external apps observes newly completed words and short phrases (up to 300
chars per chunk, pausing or at sentence punctuation) plus locally accepted
suggestion continuations into the same local profile; model/AI text,
incognito, sensitive fields, disabled apps, links, emails, card numbers and
long-token exclusions apply on every path, including the whole line for
split identifiers. A separate opt-in reads the focused text control's
visible UIA ranges (1,200 chars, ~900 ms cache) as read-only context; the exact
reference block is previewable and the read is skipped in incognito, sensitive
fields and disabled apps. On Windows the profile is encrypted at rest with
Windows DPAPI through the core `ProfileCipher` hook (existing plaintext JSON is
migrated on first save; unreadable encrypted files are left untouched), while
Android keeps the same version-3 JSON schema in its private app storage.

## First-run Setup Helper

`DesktopSettings` schema 4 adds two machine-local flags, `setupHelperCompleted` and `showSetupOnStartup`. Fresh profiles default both to false; `parse_desktop_settings` treats a legacy settings file without `setupHelperCompleted` as completed so upgrades never open an unexpected popup. `setup_helper_due()` is `!setup_helper_completed || show_setup_on_startup`, and the Tauri setup path uses it to force the main window visible even when `startMinimized` or `--minimized` would hide it. Both flags are excluded from portable backup/Drive snapshots and never leave the device.

The Setup Helper is a mode of the existing Settings sheet (`index.html`/`styles.css`/`main.ts`) rather than a second settings implementation. `init()` opens it when due; **Settings → Getting started → Setup helper** reopens it manually. In normal Settings mode the sidebar places the **Getting started** group and **Setup helper** entry first, above **General**; while the wizard is active the entry and its group heading are hidden so the Advanced All settings step cannot reopen the helper. The controller keeps `setupStep`, mode, AI choice and progress text, with **Skip setup / Back / Next / Save & finish** in the footer plus the **Show on start up** checkbox. The **Choose** step requires Basic or Advanced before Next is enabled and never shows Finish. **Basic** reuses all nine real non-AI Settings panels in their existing order — Appearance (theme), Ghost appearance (opacity/color), Writing language (Auto/English/Bengali, phonetic typing, Bengali layout), Offline Dictionary (pack install/import/remove, meanings, typos, meaning AI source), Keyboard shortcuts (catalog/edit/reset), Startup & window (Start with Windows, hidden in tray), Google Translate dictionary, Network & Proxy and Apps accession permission — with a sticky `#setupBasicJumps` section jump bar (reduced-motion aware) and a note that app permission changes, shortcut save/reset and dictionary pack changes apply immediately while other settings save on Finish. `openSetupHelper` loads the shortcut catalog/live state, dictionary status/catalog/shared status/suggestions and detected apps. Intermediate saves (`saveDesktopSettings(announce, commitSetup=false)`, e.g. shortcut save/reset or app tone) preserve stored helper flags and restore the staged Show on start up checkbox; only Finish passes `commitSetup=true`. Dictionary download/import busy flags (`dictionaryDownloading`/`dictionaryInstalling`) feed `setupNavBusy` and disable wizard navigation; a setup-mode dictionary install updates staged meanings/typos checkboxes and settings flags without a full `loadDesktopSettings()` rerender, and shared-dictionary sync skips the settings reload in setup mode. **Advanced** runs Choose → Basic → AI setup (Keep off / Local AI / Cloud AI) → existing **Local AI Model** panel (catalog install, local file import, Refresh, GPU) or **Cloud AI Model and BYOK** panel (provider preset, Base URL/model, Find models, password API key, Save config, explicit Test) → **All settings**, which shows the full existing sidebar and every advanced panel. Choose/Return navigation preserves control state; Back/Next/Skip/Finish are disabled while a catalog model, dictionary, or local pack download/import is active (`catalogInstalling`/`localPackInstalling`/`dictionaryDownloading`/`dictionaryInstalling`). Next from Cloud saves only the AI configuration; Finish from All settings also saves AI config; **Skip setup**, X, Esc or backdrop persists the Show on start up checkbox and marks the helper completed while reverting other deferred edits (immediate actions already persisted remain). `desktop_set_setup_helper_state` updates only the two helper flags; Finish uses the normal `desktop_save_settings` path. Opening the helper performs only local reads (`loadDesktopSettings`, `loadAiConfig`, `loadLocalPacks`, `loadCatalog`) — no model download, network request or keyring write; API keys remain only in Windows Credential Manager through the existing AI profile store. The setup footer and setup panels are hidden in normal Settings mode, setup CSS only changes the sheet to full width until the All settings step, and keyboard focus/accessible names/reduced-motion rules are preserved.

**Control theming:** **Dark** is the only dark/black-based theme (`color-scheme: dark`, `:root` unchanged). **Light** (daylight paper/crisp blue), **Colorful** (light lavender/violet/pink/mint), **Midnight** (blue moonlight `#e8f0ff`/deep royal blue), **Emerald** (light mint/forest jade) and **Sunrise** (warm dawn/amber/rose) are light palettes (`color-scheme: light`, distinct light `--bg`/`--card`/`--surface` values and dark ink), and all six blocks define the same colour-token set. The theme swatches, Appearance descriptions, `DARK_GHOST_THEMES` (now only `dark`), the startup theme-cache allowlist (all six) and the duplicate token blocks in `caret-menu.html` and `meaning-popup.html` follow the palettes. Shared field rules in `styles.css` theme `select`, text/search/password/number inputs and `textarea` with `--field-bg`/`--text`/`--line`/`--placeholder`/`--focus-border`; the editor keeps its transparent overlay rules. `button.ghost` and `button.primary` share border/radius/padding/font/focus geometry so standalone primary buttons (including Learned Data Clean & correct/Apply) match themed ghost buttons. Search fields use `.search-field` + `.search-clear` with themed clear buttons and hidden native cancel controls. `.bar-select` serves settings selects with normal field tokens; fixed bar styling is scoped to `body[data-window="bar"]` using `--bar-input-bg`/`--bar-input-text`. The floating bar adds per-theme `--bar-grad-1..3` stops for its collapsed layout-name pill and hover-expanded gradient toolbar, with `bar-text`/`bar-focus`/status dots audited against every gradient stop. Legacy undefined tokens (`--border`, `--ink`, `--warn`, `--surface-strong`) are replaced with `--line`, `--text`, `--amber` and `--surface`; `desktop/test/theme-coverage.test.mjs` guards token parity, light-only non-dark palettes, swatches/copy, ghost/cache rules, popup token sync, control selectors, button classes and bar scoping, and live computed-style checks cover all six themes and both popup pages.

## Encrypted backup and opt-in Google Drive sync

`desktop/src-tauri/src/backup.rs` adds an explicit backup layer with no call on
the typing path:

- **Local at-rest protection:** `Engine::with_profile_cipher` wraps
  `lekhok-profile.json` writes through `DpapiProfileCipher`
  (`CryptProtectData`/`CryptUnprotectData`, `LEKHOKENC1` header, atomic replace).
  The core trait keeps plaintext fallback for shells without an OS cipher
  (Android). If DPAPI cannot decrypt an existing profile and it is not plaintext
  JSON, saves are refused so the file is never overwritten.
- **Encrypted envelope:** a `BackupPayload` (schema 1: profile learned data,
  device id, app version, export time and a whitelisted settings snapshot)
  is serialized and encrypted with Argon2id (19 MiB, t=2, p=1, 16-byte salt,
  32-byte key) + AES-256-GCM (12-byte nonce); the envelope carries metadata and
  a `plain_sha256` check. The passphrase (min 8 characters) is requested per
  action and kept only in memory when the writer opts in for the session; it is
  never saved. The settings snapshot excludes AI keys, Drive identifiers/tokens,
  proxy settings and machine startup/GPU options. Exported `.lekbackup` files
  and Drive uploads contain only this encrypted envelope.
- **Merge semantics:** restore/open merges profile words, bigrams, trigrams,
  phrases, corrections, recency and forgotten words; forgotten words win and
  counts take the maximum so repeated syncs do not double-count. Compatible
  settings from the snapshot are validated field-by-field before the normal
  settings-save path applies them; unknown or invalid fields are ignored.
- **Shared visible Drive folder:** Settings -> **Sync** uses Google OAuth
  Authorization Code + PKCE (S256) with a `127.0.0.1` loopback redirect and the
  least-privilege `drive.file` scope. Each Google account gets one visible
  `app.lekhok.desktop` folder in My Drive containing one shared encrypted
  snapshot `lekhok-sync.lekbackup`. There are no per-device folders or files;
  every device logged into that account reads, merges, updates and writes the
  same shared snapshot. Another Google account has its own separate Drive
  folder. The refresh token and optional user-supplied client secret live in
  Windows Credential Manager; access tokens stay in memory. The optional
  **Remember sync passphrase on this PC** setting (off by default) stores the
  sync passphrase only under the Drive service's `sync-passphrase` account; it
  is never written to settings, backups, Drive snapshots, diagnostics or logs,
  and is cleared by Lock passphrase, Disconnect Google Drive or turning the
  toggle off. The folder is
  created with `appProperties` (`lekhokKind=root`) and verified before every
  sync; a duplicate/missing/changed folder or a changed Google account fails
  closed and requires explicit confirmation/repair. Each device confirms the
  shared folder once before its first sync (`drive_confirm_folder`).
- **Built-in Google OAuth client defaults:** `backup.rs` carries the public
  desktop client ID for the `lekhok-sync` Google Cloud project
  (`DEFAULT_GOOGLE_CLIENT_ID`). `build.rs` reads the optional
  `LEKHOK_GOOGLE_CLIENT_ID` and `LEKHOK_GOOGLE_CLIENT_SECRET` build environment
  variables and writes them to a generated `OUT_DIR` source file; it never
  prints the secret and the repository never stores it. CI desktop tests and
  both installer/release builds receive the repo variable and secret, and
  `--build-info` reports presence only (`google_oauth_client=builtin`,
  `google_oauth_client_secret=embedded|missing`). Clicking Sync resolves the
  built-in client so any user can sign in with their own Gmail/Google account
  and get an encrypted snapshot in that account's own Drive. The Settings
  Advanced section exposes optional custom OAuth client ID/secret fields
  (blank keeps the built-in client) but no manual Connect/Upload/Merge
  buttons; it keeps passphrase/lock, auto-sync, shared folder identity and
  Disconnect Google Drive. Each Sync connection calls `drive_connect` with
  the trimmed Advanced values: blank selects the built-in client and clears
  any legacy saved override, non-blank supports local/custom-project builds
  compiled without the embedded secret. A build missing the embedded secret
  fails with an actionable message naming the official build,
  `LEKHOK_GOOGLE_CLIENT_SECRET` rebuild, and the Advanced custom-client path
  instead of pointing at removed fields. Backend commands and settings keys
  remain compatible, and custom-project builds override the client through the
  build-time variables (or explicit command arguments); a custom client never
  borrows the built-in secret. Built-in secrets are never written to settings,
  Credential Manager, backups, sync payloads or logs. The Sync page opens the
  passphrase prompt if it is missing when folder confirmation or a sync needs
  one.
- **Portable sync data:** `drive_sync.rs` carries portable settings (themes,
  shortcuts, writing/ghost/assist/startup-independent toggles), app
  permissions and per-app styles, the learned profile, non-secret AI endpoint
  configuration and installed dictionary metadata. Machine-local settings
  (`startWithWindows`, `startMinimized`, proxy host/port, GPU), AI API keys,
  OAuth tokens/client secret, diagnostics/logs, caches, model binaries and
  20 MB+ dictionary pack binaries are never included. Local profile files stay
  Windows DPAPI-encrypted.
- **Deterministic auto-merge and optimistic concurrency:** `Sync` downloads
  the one shared snapshot, merges it with local data and uploads the merged
  snapshot with a Drive `If-Match` ETag precondition (fail-closed when no
  ETag is returned); HTTP 409/412 conflicts re-fetch, re-merge and retry up
  to three times. Duplicate shared files fail closed. Learned data carries a
  profile revision clock (profile-only changes advance the snapshot clock)
  and hashed tombstone clocks/clears (`forgotten:`/`phrase:`/`correction:`
  + SHA-256 of the lowercased entry, never the entry itself in local state):
  a clear newer than its tombstone wins, so repair/re-learn/clean-learned
  propagation survives sync; equal-metadata profile merges break ties on
  canonical learned content, making merge commutative. Device-local stats,
  engine preferences and engine disabled-apps are zeroed in the sync
  snapshot (settings/app maps carry the portable equivalents), so identical
  learned data converges instead of alternating uploads. `perform_sync_inner`
  fingerprints settings+profile before the network call and re-runs (bounded)
  if either changed in flight, instead of applying a stale merged snapshot;
  synced tombstone sets are applied exactly before the union merge. Portable
  settings, AI config, dictionary metadata and per-app grants/styles use
  per-field/per-app hybrid-logical-clock LWW values; app removals carry
  tombstones; dictionary metadata is additive; zero clocks on a first sync
  against an existing remote are stamped after merging. Merged results apply
  through the validated desktop settings path, DPAPI profile save and
  non-secret AI config update (API key and local AI enable/session state stay
  untouched). The `about` account lookup is fail-closed (no folder-ID
  fallback identity), a known root folder is verified by ID instead of
  recreated, file listings follow `nextPageToken`, 403 rate-limit bodies are
  transient (not reconnect), revoked refresh tokens map to
  `needs_reconnect`, and connect/confirm/check/disconnect share the sync
  guard so disconnect cannot race an in-flight sync.
- **Legacy migration and automatic sync:** before re-consenting for `drive.file`, a
  best-effort one-time read of the old hidden `appDataFolder/lekhok-profile.lekbackup`
  (existing `drive.appdata` grant) stores an encrypted pending backup that merges
  locally on the first unlocked sync. `drive_auto_sync` and
  `drive_remember_passphrase` stay off by default. `drive_sync_interval_secs`
  accepts 60 / 300 / 900 / 1800 seconds (default 300; machine-local and excluded
  from snapshots). An automatic scheduler polls every 5 seconds while Lekhok is
  open or in the tray, runs a startup catch-up on the first ready poll, and when
  enabled, connected, folder-confirmed and the passphrase is available from
  session memory or Credential Manager, repeats the same merge/upload flow at the
  selected interval. Manual Sync refreshes the schedule; transient failures
  retry with bounded backoff (15 seconds doubling up to the interval) and reset
  on success; auth/revocation sets `needs_reconnect` and pauses until the user
  reconnects. It does not run while the app is fully closed (no service or
  scheduled task). Disconnect revokes the token and clears stored credentials,
  remembered passphrase and folder metadata.
- **Manual Backup/Restore:** Settings -> **Backup** is a separate local
  passphrase-encrypted `.lekbackup` export/import path (Windows file dialogs)
  containing the same portable data plus legacy Phase 2 import compatibility and
  a storage-space warning. It does not use Google Drive.

## Opt-in metadata-only GitHub issue management

`desktop/src-tauri/src/issue_report.rs` implements explicit GitHub issue
management for collected local error metadata:

- **Issue collection:** each recorded error gets a stable `id` plus code,
  severity, scrubbed message, action, app ID, timestamp and event-time app
  version/build (older persisted rows deserialize with empty fields and fall
  back to report-time context). Issues are persisted in
  `lekhok-diagnostics.jsonl` (200-entry ring), merged with the in-memory list
  by ID, newest first; legacy entries without IDs receive deterministic
  `legacy-<hash>` IDs. Informational (`info`) and guidance (`details`) notices
  are non-actionable: `report_issue` routes them to the transient toast instead
  of the persisted ring, legacy persisted info/details rows are filtered out on
  load, and `issue_report_now` refuses them. Report status lives separately in
  `lekhok-issue-reports.json` (`issueId` → GitHub number, URL, sent time) and is
  removed by Clear. Expected cloud AI failures (auth/quota/rate-limit/budget
  exhaustion) are classified before reporting and never enter the issue ring.
  Updater failures report only unexpected checksum/helper/permission stages;
  expected check/download/verify failures stay in status/diagnostics, and
  `update.available` uses a non-reportable notice toast.
- **Explicit actions only:** the Windows issue popup offers **Fix**,
  **Report** and **Close**. **Report** and Settings → Issues **Report Now**
  invoke `issue_report_now(issueId)`; the popup hides Report for non-issue
  notices. Opening the Issues panel or clicking Refresh fetches public GitHub
  issues from `rjruet/compilot-release` (pull requests excluded). Nothing runs
  on the typing path or startup, and there is no background polling or
  telemetry.
- **GitHub token:** a fine-grained PAT with Issues read/write is entered in
  Settings → Issues and stored only in Windows Credential Manager at service
  `app.lekhok.desktop.github`, account `github-token` (target
  `github-token.app.lekhok.desktop.github`). It is never written to settings,
  profiles, backups, Drive sync payloads or logs; Test/Remove/Save commands are
  explicit.
- **Direct posting:** `create_github_issue` posts to
  `https://api.github.com/repos/rjruet/compilot-release/issues` with
  `Accept: application/vnd.github+json`, `X-GitHub-Api-Version: 2022-11-28` and
  a `Lekhok/<version>` User-Agent. The report contains app version,
  OS/architecture, build, six boolean flags and one scrubbed issue record.
  Environment metadata uses the event-time app version/build. The internal
  `code` and `action` fields are validated with a strict safe-identifier
  allowlist (so `dictionary.external-selection` is preserved while token-like
  prefixes/URLs/paths are rejected); the free-form message is scrubbed: control
  characters are stripped; URLs, emails, paths, long tokens/keys and 13+ digit
  runs become `[redacted-*]` markers; sizes are bounded. A
  `Lekhok-Issue-ID: <id>` marker supports a best-effort duplicate search before
  create. **Sent #number** is stored only after GitHub returns a created issue;
  failures remain retryable. HTTP 401/403/404/410/422/429 and transport errors
  map to readable messages without exposing the token.
- **GitHub issues list:** `GET /repos/rjruet/compilot-release/issues?state=open` returns
  open issue title/number/state/updated time for the Issues menu; closed issues
  and pull requests are excluded; `Sent`
  issues open their GitHub URL through the HTTPS-only external URL helper.
  Public reads use the saved token when present or anonymous access otherwise.

## Local model packs and the shared catalog

`core/catalog/local-models.json` is the canonical local-model catalog shared
by desktop, Android and future shells. It carries metadata and prompt
templates only (never executable code or network behavior): model IDs, family,
prompt format/stop tokens, exact HTTPS GGUF source URL, byte count, SHA-256,
license/source, languages, capabilities and RAM tier. `core/src/local_catalog.rs`
embeds it and provides prompt rendering/cleanup; Android packages the same file
through Gradle assets and validates/imports against it.

`desktop/src-tauri/src/local_model.rs` and Android both keep the `.lekhokmodel`
flow: a ZIP with exactly `manifest.json` and `model.bin`, verified for schema,
exact size, SHA-256, minimum RAM, languages, capabilities and optional
`promptFormat` (defaulting to the catalog family/ChatML for older packs).
Multiple models live in app data; one is active. Android additionally accepts
a raw GGUF only when exact size+SHA-256 match a shared-catalog entry; it copies
the file into app-private storage without adding any INTERNET permission or
network client.

The desktop Local AI panel shows one unified list of canonical catalog models
plus imported packs. Installs use `core/src/download.rs`: a dedicated agent
with connect/read/write idle timeouts and no overall deadline, resumable
`Range` requests with validated `206 Content-Range`, safe restart on `200`,
bounded retries, cancel, deterministic `.part` files, SHA-256 verification and
friendly errors. The same transport serves dictionary packs and update
downloads (`updater.rs`, `dictionary.rs`). Catalog entries declare ChatML,
Llama 3 or Gemma 3 prompt templates and stops; desktop and Android render the
same templates and clean their stop tokens. Downloads are integrity-checked
and exact-size verified but not publisher-signed. The localhost Ollama preset
remains available in Cloud AI settings; the separate Ollama model list was
retired when the local lists were unified. The IME process still has no
network client.

Selecting or installing a pack also makes it the persisted AI source for the
ghost and caret actions (`assistAiSource: "local"`); the independent
meaning/translation AI selector stays separate (its Local model pack choice
uses whichever verified pack is active when selected). `local_model_select`
activates the pack; `desktop_set_local_ai_source` verifies that an active pack
exists, saves only `assistAiSource: "local"` to `desktop-settings.json`, refreshes assist
state and returns the saved settings without committing other unsaved Settings
form fields. The panel shows the active pack name under **AI model source**,
labels an active pack **Active · local AI source**, or offers **Use for AI**
when an active pack is not currently selected; the editor's **Run with**
selector follows the saved source on launch. The manifest `minRamMb` is checked
against total system RAM at verification, install and extraction. The pre-load
runtime guard separately requires available RAM for the model weights plus
headroom of at least 512 MiB (or 25% of the weights for larger models, covering
the 4K KV cache and buffers), and runs only when loading or switching a pack:
a resident pack skips the free-RAM check because it already owns that memory.
Qwen3 ChatML prompts append `/no_think` at the end of the user turn (after the
typed text, before `<|im_end|>`), and `clean_output`
strips `<think>...</think>` blocks (including unclosed reasoning) before any
ghost, editor or accept path receives text. Automatic local ghost calls treat
`Busy` (another explicit/local call loading or generating) and cancellation as
quiet skips rather than runtime failures; insufficient-RAM and unsupported
cases use throttled, non-reportable notices, while genuine runtime failures
keep the reportable local error. Automatic local ghost/proofread requests wait
for a quiet line (350/600/1500 ms by delay) and cannot start a cold model load
before 1,600 ms idle; cancellation is checked before and after load. Explicit
user actions preempt background work and wait boundedly for the runtime slot; a
forced Suggest-now request waits boundedly for a short local proofread
occupying the runtime or queues behind the active continuation.
The ghost loop uses exact CRLF-normalized offer identity preserving trailing
spaces. Local offers paint optimistically on the first changed snapshot while
only automatic AI waits for a quiet line; stale or cleared offers lose the hook
immediately but a quiet stale clear keeps the mapped overlay's previous pixels
until the new result replaces it or an explicit empty result hides it, avoiding
a blank frame between keystrokes. The external `assist.html` has no fade-in
animation, caches the last payload/chips and only rewrites changed styles,
badges and chips; native payload emission and `SetWindowPos` are skipped when
the payload or physical window box is unchanged. The loop records whole-window
context churn for diagnostics only: automatic ghost/proofread no longer use it
as reference, so a background page repaint never cancels an in-flight request
or drops a valid AI offer; focused line, suffix, app, field target or explicit
action changes still cancel and stale-check results. Explicit caret-menu actions
keep opt-in window context as reference text. Transient UIA misses keep pending
ghost/AI/proofread grace without extending it indefinitely; confirmed read-only
icon detection uses a 300 ms hysteresis and explicit read-only evidence only.
The external overlay is a shadowless
transparent window rendered from `assist.html`: the inline ghost matches the
playground's faint regular-weight theme-tinted colors (Auto or seven palettes,
shared with the playground preview), while a top-caret badge names `LOCAL` or
`AI` and fix chips use playground bracket styling. Host typography and geometry
are normalized to CSS logical pixels: UIA font sizes are treated as points
(1pt = 4/3 CSS px), Scintilla style size/italic/underline and line height are
read from the active style, and the ghost anchors to the host caret/line-box top
with the host line height instead of a guessed baseline offset. Font-appearance
changes are applied in the same frame without an inline source pill or secondary
line; `Ctrl+Space` cycles ranked offers or requests a fresh forced AI variant
(cache-bypassed, queue-safe and fix-chip safe). Keyboard and `Ctrl+Space`
commands are queued to persistent bounded workers while a persistent hook
manager installs the Windows hook only while an offer is visible and removes it
on hide/dismiss/pause/app switch. Cross-process UIA calls share one
serialization lock; local deterministic typo/grammar work runs on the
latest-wins worker with last-word lookup, pre-decoded/memoized candidates and
a finished-word spelling pass, a 400 ms snapshot cache absorbs repeated polls,
and short-line clears still remove content and the hook while keeping the mapped
overlay for the same field. A true mid-stream memory-pressure pause remains
open.

The Windows x64 bundle under `desktop/src-tauri/resources/runtime/` contains
llama.cpp `v1.0.0` / `b1b770d`. `scripts/build-windows-llama.ps1` rebuilds the
bundle from a pinned checkout. The runtime loads the selected GGUF for an
explicit action or the opt-in ghost when the local source is chosen, clears KV
state between actions, and unloads after 120 seconds idle. Local ghost
generation streams token pieces into the overlay, cancellation stops
prefill/decode, and the runtime reuses the shared prompt token prefix in a 4K
KV cache (falling back to a full clear when the pinned runtime lacks the
sequence-remove symbol). Cloud ghost requests use a strict 96-token/5-second
policy with no empty-response escalation, circuit-break auth/quota/reasoning
failures, and do not create reportable issues for expected provider errors.

GPU offload is implemented: with the default-off toggle, the runtime prefers a
bundled `llama.cpp-v1.0.0-b1b770d-vulkan` directory when it contains
`ggml-vulkan.dll`, passes `n_gpu_layers = 999`, and retries with 0 if the model
fails to load. The runtime is the upstream `b12359` asset built from `b1b770d`;
`SOURCE.txt` records every DLL hash. Measured on an Intel UHD 630, the iGPU was
slower than the CPU for Qwen3 0.6B Q8_0 (warm first token 88 ms vs 62 ms,
11.6 vs 16.0 tok/s), so GPU remains off by default. No discrete-GPU result.

The extracted GGUF is verified by length and SHA-256 once per session and then
reused. Before that change, every inference call re-extracted and re-hashed the
whole pack, costing ~70 s per call on the measured host. Peak memory is
measured: Qwen3 0.6B Q8_0 uses 1,125 MB CPU / 1,679 MB Vulkan loaded and retains
8 MB / 243 MB after unload; the 250 MB Tier 1 ceiling is not met.

Ghost activity is session-only: shown/accepted/word-accepted/dismissed, per-app
shown/accepted, model started/completed/cancelled/failed, and first-token p50/p95
over the last 128 local samples. No text or titles are stored.

Desktop updates live in `desktop/src-tauri/src/updater.rs`. A background check
reads the public release Atom feed from `rjruet/compilot-release` shortly after
launch and every six hours; it never sends user text. If a newer version exists
it posts a non-activating notice that opens Settings → Updates. **Update now**
and the opt-in **Auto-update** toggle download the standalone `lekhok-desktop.exe`
over HTTPS, require its SHA-256 to match the release `SHA256SUMS.txt`, and run a
short PowerShell helper that waits for the process to exit, replaces the exe
and restarts with `--updated`. Preview builds are unsigned and the signing note
is shown in the status/UI; a stable install is never offered a preview build.
The manual HTTP proxy setting is respected through the shared core agent.
Update failures are stage-tagged and sanitized; only unexpected checksum, helper
or permission stages remain reportable issues, while transient network/check/
download failures stay in status and diagnostics.

## Shells

### Desktop

Tauri v2: Rust commands in `desktop/src-tauri/src/main.rs`, TypeScript UI in
`desktop/web` + `desktop/src/main.ts`. `withGlobalTauri` is on, so the UI calls
`window.__TAURI__.core.invoke`. It has an editor, and an opt-in **Write anywhere**
overlay (`assist.rs`) that reads the focused field and up to 600 characters of
nearby context through Windows UI Automation, classifies policy-private roles,
keeps the engine's best three suggestions, cycles them with a rebindable
chord, and types accepted text with `SendInput`. `site_rules.rs` allows
ordinary browser/Gmail writing fields under the universal writable scope while
policy-sensitive field kinds stay blocked before a field is read. Apps
are silent until enabled in Settings; discovery is local and stores only id and
display name (cap 64). Settings → **Keyboard shortcuts** is the single complete
searchable reference: editable global shortcuts (language, Bengali layout,
meaning lookup, Suggest now), ghost-line keys, fixed global shortcuts
(`Ctrl+Alt+K` bar, `Ctrl+Alt+P` pause/resume, `Ctrl+Alt+F` review,
`Ctrl+Alt+A` AI Assist, `Ctrl+Shift+Space` caret actions, `Ctrl+Shift+G`/`T`
grammar/typos), caret action menu keys (`Alt+Down`/`F4`, arrows/Home/End,
`1–9`/`0`, Enter, `Ctrl+C`, Esc), and editor/Settings/learned-data/color-picker/
popup keys. A live "Active now" line comes from `desktop_shortcut_state`
(including fixed labels and fallback values) and Help links to this panel. A
separate native, non-activating caret icon (`desktop/caret-icon/`) uses only
focused-surface metadata while deciding whether to appear; the metadata loop
skips redundant Win32 moves for unchanged bounds and tolerates small pointer
jitter. Clicking it (or `Ctrl+Shift+Space`) opens the caret action menu, which
pins the focused field and, when there is no selection, the complete field text
(up to 8,000 characters) or a real text selection in memory (never persisted),
follows the saved desktop theme (dark/light/colorful), and offers Neutral/
Friendly/Professional/Concise/Extend/Rephrase/Summarize/Expand/Reply/New in a
custom picker. Fields over the whole-field bound open with an explicit message
and disabled **Run** rather than a truncated input. **Run** calls the configured
local/cloud source against the pinned whole field or selection and shows the
result inside the popup; nothing is written to the target until **Apply**
commits that exact preview, while **Copy** copies it or selects the result for
reading. Apply re-reads and validates the app, foreground target, selection or
complete field text; a stale target is dropped with no text change. A
whole-field Apply replaces the entire field through the UIA document range,
Scintilla selection messages, or ValuePattern `SetValue` after verifying the
field text again; a selection Apply replaces only the selected text. WinUI
WebView2 composers (WhatsApp Desktop) are resolved to the focused child Edit
inside the app's direct `msedgewebview2.exe`; when its ValuePattern `SetValue`
does not stick, the composer is replaced with verified select-all + paste/type
and read-back through that ValuePattern. **Reply** uses a fixed reply
instruction over the selection, whole message text, or clipboard after an
explicit empty-field clipboard tick, with no surrounding context or window
reference; its pending action is always Copy-only (Apply disabled and rejected
by `caret_apply`). **New** sends only the user's bounded memory-only prompt
(max 2,000 chars) with no field text or context, only on explicit Run, and
selects `Selection` when text is selected, `Insert` when the writable field is
blank (whitespace, zero-width placeholders and U+FFFC count as blank), or
`WholeField` when non-empty; read-only selections and unknown whole-field
writers stay Copy-only. Both actions apply the same app/field policy plus
`PrivacyPolicy::check` and `prose_has_sensitive_data` before any request and
never trace prompt, source or result text. Focusing the New prompt calls
`caret_menu_prompt_editing(true)` to temporarily activate the panel for typing
(remembering the previous foreground HWND) while the key hook passes keys
through; Run, close or leaving New calls `(false)` to restore the target and
re-assert `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` and `HWND_TOPMOST` with
`SWP_FRAMECHANGED`. The hook tracks Shift/Ctrl/Alt from hook events with
`GetAsyncKeyState` fallback so `Ctrl+C` works reliably. For foreground hosts
with a direct `msedgewebview2.exe` child, `focused_webview_child` is tried
before generic descendant walks and uses a short focus-validated thread-local
cache; `read_whole_text_for_surface` resolves the same process-owned child
first so WinUI WebView2 empty composers (WhatsApp) and Chrome/Gmail U+FFFC
placeholder bodies report blank scope without slow host-tree walks. The menu
window is `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` (re-asserted before and
after every show because Tauri resets the ex-style), clears
`WS_EX_APPWINDOW`, is anchored below the caret, and is shown with
`SW_SHOWNOACTIVATE` + `HWND_TOPMOST` without activating so mouse clicks and
the target's keyboard focus stay with the target; it hides with
`ShowWindow(SW_HIDE)` plus the Tauri hide. While open it stays pinned to its
target across transient UIA misses; only a
foreground change, focus on a sensitive/blocked field, Esc/toggle or another key
closes it. A writable verdict shared by the ghost loop, learning, force
commands and caret icon uses positive UIA/ValuePattern/TextRange `IsReadOnly`
evidence plus native Scintilla `SCI_GETREADONLY` and Edit/RichEdit
`ES_READONLY` checks; unknown or static text is treated as not writable. Only a
positively writable surface opens whole-field scope or allows Apply; a read-only
selection opened with `Ctrl+Shift+Space` is selection-only (Apply disabled,
Copy available), and a read-only surface with no selection shows a polite
"select text" message without a model call. Terminal emulators (Windows
Terminal's `TermControl`, conhost/OpenConsole, and common terminal window
classes) are treated as read-only even when their provider reports a writable
TextPattern, so no ghost/AI loop or whole-field Apply runs against a shell; a
terminal selection stays Copy-only. Pending Apply revalidates both
field identity and writable state. Desktop field classification applies the
universal writable scope: only policy-mandated private/financial roles
(password/PIN/passcode/passphrase/pincode, OTP/2FA/verification codes,
card/CVV/CVC/security code, bank/finance/account/payment/billing,
routing/IBAN/SSN/tax and API/access/secret/private-key labels) remain
sensitive; ordinary search/email/URL/code/chat/AI-prompt labels map to allowed
`Normal`/`Chat` effective kinds (Scintilla editors also use `Normal`) so every
user-writable text surface can use the same writable probe, ghost, icon and
popup paths, and `read_focused_field` rejects sensitive field kinds before
reading text. Browser/Gmail site rules no longer block ordinary writing
headers/search fields; hard-policy field kinds, password checks, apps and
secret/content URL/email/long-token guards still apply. Focused
browser/Electron Edit/ComboBox contenteditables with a TextPattern or
ValuePattern and no usable IsReadOnly signal receive positive writable evidence
only while enabled, focusable and keyboard-focused; any explicit read-only
signal still wins and static/read-only documents never qualify. Core/Android
privacy enums remain unchanged. A
temporary low-level hook, present only while the menu is visible,
maps Left/Right to cycling actions, Enter to run/apply, Ctrl+C to copy and Esc
to close; the opening chord is ignored until its keys release so auto-repeat
cannot close a freshly opened popup. The hook is suspended and the popup hidden
before Apply injects text. Apply validates again after hiding the popup and
fails closed if the field cannot be verified. A whole-field acceptance keeps
the app out of incremental learning for the 30 s guard window. The native icon
starts logical busy at AI request start (reference-counted across overlapping
ghost, proofread and explicit requests), morphs smoothly between the sparkle
and three dots over 100 ms, and holds a 180 ms minimum dwell so rapid
cancellations never flash; consecutive requests keep the dots continuous. The
worker uses a 20 ms timer only during the short transition/dwell and the 90 ms
animation timer while steadily busy, stops when hidden/idle, and keeps all
`SetBusy` work off the keyboard hook path (requests originate on worker threads;
the icon window stays `WS_EX_NOACTIVATE`). After a line-end accept, the native shell
verifies through UIA that the target caret advanced with the inserted text and
sends End once only when it positively sees the text sitting after an unmoved
caret; it never changes text. An empty field can use the clipboard as the
source through an explicit checkbox. The Scintilla reader (`read_scintilla_field`)
now reads bounded text before the caret and the suffix after it, plus the active
style size/italic/underline and `SCI_TEXTHEIGHT` line height, so Notepad++ and
SciTE receive span-safe mid-line fix chips and a matching-font inline ghost
while append ghosts are suppressed when suffix text is present. Microsoft Word
2007's `_WwG` document body exposes no UIA `TextPattern`/`ValuePattern`; an
isolated `legacy_word.rs` worker attaches read-only to the active
`Word.Application` COM object only when `winword` and `_WwG` are focused under
UIA miss, validates version `12.0`, foreground `OpusApp`/caption match, and
writable/unprotected state; for the ghost/menu readers it requires a collapsed
main-text selection, reads bounded line/context/suffix ranges and
`Window.GetPoint` caret geometry, and fails closed on any timeout or mismatch.
The same worker serves a metadata-only caret-icon surface (no text read), an
explicit selection read for the menu/meaning shortcut, and a revalidated
whole-field selection for explicit caret-menu Apply; only that explicit Apply
may select/write, after re-reading and matching the pinned preview, while
ghost/icon reads remain read-only. The worker enforces an 80 ms read wait (70 ms
poll cache, fresh reads for explicit actions/accept validation) and a 500 ms
bounded write selection; it installs no hooks, reads no pixels/OCR, uses no
network, and logs no text; other apps remain on the UIA path. The automatic AI
ghost on OpenCode Go tries the configured lane model then keeps `gpt-6-luna`
as fallback under a 512-token/5 s ghost budget; a token-budget miss cools down
only that model for 60 s while auth/quota failures keep their longer cooldowns.
Chromium contenteditables such as
WhatsApp Web get a bounded raw-view fallback (48 nodes) when the control view
has no editable pattern; WhatsApp's "Type a message" composer classifies as
Chat, while the same privacy/site gates still run before reading. Diagnostics
and trace output are metadata-only. The desktop CSP is restrictive
rather than `null`. Write anywhere remains a UIA suggestion overlay, not a
system IME: explicit typing into other apps comes from Lekhok Keyboard below,
and browser-host scoping beyond Gmail plus text-change events instead of polling
remain open.

The editor webview samples 1 in 8 keystroke-driven paints after
`requestAnimationFrame` and sends `record_paint`; `paint_metrics` reports the
histogram. No text or app identity is included, and an empty trace reports
count 0 and cannot pass.

### Floating bar window

The floating control strip is a separate always-on-top, transparent Tauri window `lekhok-bar`
loading `desktop/web/bar.html` + `desktop/src/bar.ts`, not a resized mode of the
main window. `ensure_bar_window` creates it on the primary display at the bottom
center with `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, frameless
(`.decorations(false)`), shadowless (`.shadow(false)`), transparent,
non-resizable and skip-taskbar. Its target client sizes are **200x40**
(collapsed layout-name pill) and **560x56** (hover/focus expanded toolbar,
including the left drag grip button); the shadowless frameless window has no
DWM frame/shadow, so at 100% DPI its outer rect equals the client rect and
`bar_window_metrics`/`resize_bar_window` still preserve any insets when present;
`position_bar_window` prefers the
primary monitor because a hidden new window can otherwise report the secondary
display. `show_bar_window` resets the window to collapsed, emits
`lekhok-bar-shown`, uses `ShowWindow(SW_SHOWNOACTIVATE)` plus
`SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE|SWP_NOMOVE|SWP_NOSIZE|SWP_SHOWWINDOW)`
so hover/click/show never steal focus from the editor, Settings or the app being
typed into; `hide_bar_window` uses `ShowWindow(SW_HIDE)`. It is shown at startup
even when `startMinimized` keeps the main window hidden and stays visible
alongside the editor and Settings. `Ctrl+Alt+K` toggles bar visibility, the bar
power button hides both windows to the tray, and closing the main window hides
only the main window.

The bar starts collapsed showing only the normalized layout label from the
language picker (`barLayoutName`). `bar.ts` manages hover/focus expansion with
100 ms expand and 220 ms collapse timers, pointer/focus/drag/select guards, a
`userInteracted` guard so browser auto-focus cannot expand it on show, and
Escape collapse; `desktop_set_bar_expanded` is an async Tauri command using the
pure `bar_target_rect` geometry helper (left/bottom anchored so expansion grows
rightward/upward and collapse shrinks toward the left/bottom, frame-inset and
DPI aware, clamped to the monitor work area) to resize the native transparent
window without a deadlock. `desktop_start_drag` first calls
`resize_bar_window(&window, true)` so a drag starts from the full left-anchored
expanded bounds before `start_dragging`. Collapse/expand animation is deliberately CSS-first
to avoid per-frame native resize vibration: the bar window's `html` root is
transparent in bar mode, and a dedicated `.bar-backdrop` layer paints the
rounded theme background (`var(--bg)`, `border-radius: 22px`), animating
200x40 collapsed -> 560x56 expanded with the same shared
`--bar-anim-duration: 460ms` / `--bar-anim-ease: cubic-bezier(0.22, 1, 0.36, 1)`
timeline as `.editor-card` (192x32 -> 552x48, fixed from `left: 4px`/`bottom: 4px`
with a 4px inset and `border-radius: 18px`) and the `.bar-actions` /
`.bar-collapsed` opacity/visibility transitions (the backdrop and card use
fixed left/bottom offsets instead of `translateX(-50%)`, so the left edge
never shifts during the animation). The 22px backdrop and 18px card at the
4px inset form concentric corners in both collapsed and expanded states, so
the outer background and inner gradient card read as one rounded surface while
they animate. The native window also disables the OS drop shadow; without that,
the DWM border/shadow followed the native outer rect and visibly trailed the
CSS backdrop/card during collapse. The
rounded back part and rounded gradient front therefore move and finish in the
same frames; the card uses only inset highlights/borders (no outer shadow
that the transparent window could clip). The native window stays expanded during
the animation and shrinks from the card's `transitionend`
(`finishNativeCollapse`, with a 480 ms fallback and reduced-motion 0 ms path)
only after both layers have finished, so the native resize is invisible.
`bar-resetting` disables transitions during a show reset so re-showing the bar
is instantly collapsed. `.bar-actions` is a fixed 550 px left-aligned strip
(`justify-self: start; align-self: center`) so toolbar controls never reflow
during the animation. Each theme defines
`--bar-grad-1..3` gradient stops and the card renders a 135-degree gradient
with theme-token controls and audited contrast.

The expanded toolbar begins with the left-side drag grip button
(`barDragHandle`, `Drag floating bar`, six-dot grip), followed by the mic,
layout select, **Open Settings** button (`barSettings`, calls
`desktop_open_settings` with `{ section: "appearance" }`), **Toggle caret
action panel** button, inline context status and power button;
the earlier bar keyboard button was removed, so **Lekhok Keyboard** is opened
from the main toolbar or tray menu only. `wireDragHandles` lets pointerdown on
the drag button or empty toolbar/context areas call `desktop_start_drag`, stops
event propagation and keeps the bar expanded/styled while dragging; mouse
clicks on other controls remain normal actions. The caret button invokes async
`desktop_toggle_caret_menu` (delegating to `assist::toggle_caret_menu`, so
existing eligibility/privacy gates are unchanged); `assist::caret_menu_visible`
and `desktop_caret_menu_visible`, plus the `lekhok-caret-menu-visibility` event
emitted by show/hide/restore, keep its `aria-pressed` accent state in sync
without stealing focus.

The main window is always full editor/settings: `apply_window_mode("bar")` only
shows the bar, `"full"` shows/focuses main and ensures the bar is visible, and
`"tray"` hides both windows. `bar.ts` stays synced with the main UI through
`desktop_get_settings`, `desktop_set_bar_language` (shared Rust language/layout
helpers), `desktop_set_bar_expanded`, `desktop_toggle_caret_menu`,
`desktop_caret_menu_visible`, `desktop_set_window_mode`,
`desktop_open_settings`, `desktop_voice_start`/`desktop_voice_stop`,
`desktop_start_drag`,
`desktop_quit`, `status`, and events `lekhok-theme`, `lekhok-language`,
`lekhok-bengali-layout`, `lekhok-assist-context`, `lekhok-voice-state`,
`lekhok-refresh`, `lekhok-bar-shown` and `lekhok-caret-menu-visibility`. All six
themes come from the same `styles.css` tokens under `body[data-window="bar"]`;
the bar logs no text and keeps the existing voice focus-restore path
(`focus_previous_app` now prefers the external window under a focused Lekhok
window).

### Lekhok Keyboard (app-owned external typing)

`desktop/web/keyboard.html` + `desktop/src/keyboard.ts` is the app-owned
floating keyboard for typing into other Windows apps. It is opened from the
main toolbar **Keyboard** button or the tray item **Lekhok Keyboard**; the
backend lazily creates the
`lekhok-keyboard` Tauri window and exposes it with `WS_EX_NOACTIVATE`,
`WS_EX_TOOLWINDOW` and raw `ShowWindow(SW_SHOWNOACTIVATE)`. The window is
always-on-top, taskbar-free, draggable and shows a local compose preview with
**English**, **Avro**, **UniBijoy** and optional **UniBijoy Old** selectors.

The keyboard has no second layout engine: it calls the same Tauri commands as
the editor (`desktop_transliterate`, `desktop_bengali_render`,
`desktop_bengali_layout`) which wrap the shared Rust `translit.rs`, `layout.rs`
and `layout::old` modules. Both positional boards replay through the shared
sign-first `Composer`, so pre-base signs bind to the following consonant
mid-word (`d` `j` and trailing `j` `d` both render কি); `layout::old` keeps the
original four-layer UniBijoy chart (`q` = ং/ঙ, `\` = ৱ/ৰ, `x` = ো/ৌ,
AltGr independent vowels). The shared pure `core::auto_layout` detector powers
**Auto**: it replays the same physical strokes through all four boards, scores
local word/marker/session evidence without network or model calls, and returns
the visible preview, board badge and ambiguity flag to the editor
(`desktop_auto_layout` command), floating bar and on-screen keyboard; the hook
uses the same core state under policy B.3. Auto commits only the previewed text
and never rewrites committed text; its stroke buffers are bounded to 256
strokes, and the editor and on-screen keyboard show a persistent Auto / last
board badge while the bar and caret overlay show `Auto · Board` / `Auto? Board`
during the active preview. The keyboard layout follows the app-wide writing
language/Bengali board instead of a stale `localStorage` value: on init/show it
reads `desktop_get_settings` (`layoutFromSettings`), listens to
`lekhok-language` and `lekhok-bengali-layout`, and its layout buttons (including
Auto) persist through `desktop_set_bar_language` so the bar/main Settings update
live too. English sends each key immediately; Avro accumulates a Latin word
(letters, digits, `+`, apostrophe, backtick controls, `:` visarga, `^`
chandrabindu and `$` taka), UniBijoy/Old accumulate physical `(key, shift,
altgr)` strokes, and Auto accumulates the same physical strokes for local
four-board detection. On space, punctuation or Enter/Tab the explicit boards
send the rendered Bengali text plus delimiter to the focused app through
explicit `SendInput` calls; Auto commits exactly its visible preview on
Space/Enter/Tab while punctuation stays literal in the preview. Preview and
commit share one renderer. On UniBijoy Old the AltGr layer is checked against the selected
shift layer (`a` has no AltGr+Shift layer), so undefined layers return a status
error instead of silently producing nothing. The window never activates, never
walks under Lekhok's own windows, and returns a clear status message instead of
stealing focus if Lekhok itself is in front. Backspace edits the local compose
buffer until empty, then sends a real Backspace.

Physical keyboard typing while a Bengali layout is active and a Lekhok surface
(floating bar, main editor/Settings or Lekhok Keyboard) is visible is handled by
`desktop/src-tauri/src/keyboard_input.rs` (temporary `WH_KEYBOARD_LL` hook,
policy exceptions B.2 and B.3). `sync_keyboard_input_layout` maps the writing
language to the layout (with `suggestionLanguage: "auto"` selecting `Auto`) and
`window_is_visible` state, then `keyboard_input::sync` starts the hook when
Auto or Bengali is active with a visible surface and stops/clears it when
English is chosen, all surfaces are hidden to tray, or
`desktop_quit`/tray quit runs;
`show_bar_window`/`hide_bar_window`, window-mode changes, main close, startup
and `keyboard_open`/`keyboard_close` all call that sync. The hook ignores
`LLKHF_INJECTED`/lower-IL events, maps printable keys from US Set-1 scan-code
positions (independent of the host OS keyboard layout), passes pure modifiers,
shortcuts, CapsLock and own-app keys through, and keeps the same memory-only
compose state (Latin word for Avro, raw `(key, shift, altgr)` strokes for
UniBijoy/Old, and shared `auto_layout::AutoLayoutState` for Auto) using the
shared Rust functions. Right Alt on UniBijoy Old or Auto acts as
AltGr: a tap toggles the one-shot layer on release, holding applies AltGr while
held without latching, and auto-repeat is ignored; undefined explicit-board
layers report an error and keep a tapped latch (matching the on-screen key
rules). Ctrl/Alt/Win shortcuts pass through and clear the auto session;
Shift+Tab and navigation drop an unfinished word/session without committing.
Space/punctuation commits through a worker thread that re-checks the external
target, `assist::keyboard_target_allowed` and `SendInput`; Auto keeps
punctuation in the exact preview and commits on Space/Enter/Tab; Enter/Tab
commit then send the key; Backspace pops the compose stroke then passes through
when empty. A background gate poller stores the
allowed foreground/focus token; the hook reads only that token and emits
`lekhok-keyboard-physical` preview/status events to both the keyboard window
and the floating bar (`barContext` shows the live compose word then restores
the focus context), never content logs. Positional boards also suppress the
phonetic fix chip via `phonetic_active_settings` (`bengali_input == "phonetic"`).
The keyboard layout changes live via `desktop_set_bar_language` and clears any
pending compose word; the bar itself uses `WS_EX_NOACTIVATE` so clicking its
keyboard button leaves the external app focused.

Live per-keystroke composition and local-first suggestion chips are rendered by
`compose_overlay.rs` in the `lekhok-compose` window (`desktop/web/compose.html`,
`desktop/src/compose.ts`, generated `compose.js`, capability
`lekhok-compose`). The window is created hidden at startup,
frameless/transparent/topmost/skip-taskbar, and uses
`WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` plus `set_ignore_cursor_events(true)` so
it is click-through and never steals focus. `keyboard_input.rs` forwards every
`HookOutput::Preview` to `compose_suggest::update_preview`, which updates the
overlay and schedules the suggestion workers: non-empty text shows the overlay
on first use at the focused caret and updates text/theme/font on subsequent
keys, Backspace and AltGr toggles; empty previews and commit/stop/cancel/English/
tray/quit paths clear suggestions and hide it. `assist.rs` exposes
`compose_caret_geometry` / `compose_work_area` for caret geometry and host font
metadata under the existing UIA lock (sensitive/disabled/blocked targets return
None). A 100 ms watchdog compares the
`keyboard_input::gate_snapshot()` foreground/focus token and the caret rect; on
mismatch it clears the in-memory compose word/chips and hides the overlay
without committing. Placement anchors the overlay just below the caret with a
DPI-scaled gap so the caret line and the AI icon above it stay clear; near the
bottom work-area edge it falls back above the caret using the current window
height (which grows for wrapped chips), and horizontal position clamps/shifts
left within the current monitor work area using DPI scale.

`compose_suggest.rs` owns the compose-chip state and two off-hook workers
(`lekhok-compose-suggest`, `lekhok-compose-ai`). Local Tier 0 work runs first,
with fixed bounds (max 3 local chips, 4 total, 64 chars/5 words per chip):
word completions come from the shared `Engine::predict` completion pass plus
the local installed/shared dictionary prefix completion when the composed word
is not already valid, and next-word/continuation chips come from the engine's
next-word pass after the composed preview. Ranking uses the existing bounded
`ComposeFieldContext` from `assist::compose_field_context` (the same
privacy-gated `read_focused_field` path, cached once per compose word) when
available, with a preview-only fallback and no extra field read; a suffix that
starts inside a word suppresses chips so no mid-word append can corrupt text.
An optional AI continuation is appended only after `compose_ai_enabled` (the
existing Write-anywhere + AI opt-in, not incognito, no explicit AI active),
`compose_ai_delay` (configured quiet pause; longer for cold local packs) and
`compose_ai_min_interval`; `assist::compose_ai_suggestion` re-checks
`compose_target_allowed`, privacy/secret prose gates and cancellation, calls the
existing `run_ai` path with bounded tokens/timeout, and accepts only a pure
continuation of the exact typed base (`compose_ai_chip_from_answer` rejects any
correction/rewrite). Revision/cancel flags drop stale work on every preview
change, and the hook thread never calls a model or UIA: the configured
compose-accept shortcut (default Shift+Space) accepts the visibly selected
chip's exact full text plus the trailing space (falling back to the raw preview
when no chip is current), plain Space keeps the raw-preview commit, plain
number keys `1`-`4` accept the matching numbered visible chip's exact full text
plus the trailing space independent of the current selection (out-of-range,
stale, empty-word and modified/AltGr digits keep normal behavior), Left/Right
cycle visible chips, Enter/Tab keep the raw-preview commit, and Backspace/
Escape/target/gate/layout/hide/cap paths clear or recompute chips. The
`compose.accept_chip` shortcut is an editable entry under the Compose overlay
category in Settings → Keyboard shortcuts (default Shift+Space, Edit button);
`shortcuts::apply_shortcuts` calls `keyboard_input::bind_compose_accept` after
normalization/save so the hook matches the configured chord. Plain Space is
rejected for that row (raw-preview preserved) and invalid stored values fail
closed to the default; compose chords conflict-check against other actions.

`compose_overlay::update` carries each chip's 1-based `number`, exact
text/source/selected state in the `lekhok-compose-update` payload; chips are
capped at 4. The page listens to `lekhok-compose-update`, `lekhok-compose-hide`
and `lekhok-theme`, pulls `compose_overlay_payload` on init, renders numbered
chip rows (`compose-chip-number` before the source/text) with `textContent`, and
has no focusable controls, no storage, no network and reduced-motion styling.
The overlay only displays the in-memory composition and suggestion chips
visually; the target field still changes only on the raw/selected/numbered
commit and uncommitted preview/chips are never logged, learned or persisted.

Before every insertion the backend runs the same privacy gates as Write
anywhere: policy-blocked app names, per-app opt-outs in Settings,
password/payment/secret/blocked UIA fields, blocked site roles and confirmed
read-only surfaces are refused. Physical keys pass through unchanged when the
gate is denied for an app/field rather than converting into a sensitive or
read-only target. Nothing is logged, learned or sent to a model; the preview
buffer clears whenever the keyboard hides, and incognito mode is surfaced as a
reminder. Shift, AltGr, Space, Enter, Tab and Backspace are keyboard-accessible
with visible focus rings and theme tokens for all six themes.

No TSF component, Windows system keyboard layout, `regsvr32`, HKLM/HKCU TSF
registration, language-list edit, permanent global keyboard hook or
administrator privilege is involved; the only key hook is the temporary
active-Bengali/Auto `WH_KEYBOARD_LL` described above and recorded in
policy B.2/B.3. The `lekhok-compose` overlay reads caret/font geometry metadata
and, where available, the existing bounded assist focus-context reader for
local-first chip ranking (preview-only fallback, no extra field read); it stores
no persisted text and hides on clear, gate denial, target/caret change, layout
change, tray hide or quit. Visible board badges are
rendered by the editor (`autoLayoutBadge`), floating bar (`barContext`), compose
overlay (`composeBoard`) and on-screen keyboard (`keyboardBoard`) without
displaying or persisting hidden key content.
`windows-ime/` stays as optional legacy developer tooling only and is not
staged or bundled: `scripts/verify-tsf-bundle.ps1` fails a build that contains
any `tsf-payload`, `lekhok_ime.dll`, `ime-hooks.nsh`, NSIS hook or `regsvr32`
reference. Existing users can remove old per-user Lekhok input tips and HKCU
TSF flags with the non-elevated
`windows-ime/scripts/remove-user-profiles.ps1`; leftover HKLM registration is
inert and optional manual administrator cleanup.

### Android

`android/app/src/main/java/com/lekhok/keyboard/`

- `LekhokImeService.kt` — `InputMethodService`; programmatic keyboard, two
  layouts, suggestion bar, privacy gate, learning hook.
- `EngineFacade.kt` / `lekhok_core_ffi.kt` — the UniFFI bridge to the one Rust
  core. The duplicate Kotlin predictor has been removed; a native-load failure
  disables suggestions while typing continues.
- `MainActivity.kt` — enable/choose keyboard steps and privacy summary.

Android uses the same prediction, privacy and profile code as desktop. The
instrumented suite covers API 26, 30, 34 phone, API 34 tablet and API 34 low-RAM,
plus a 23-case smoke snapshot. A full 175+50 case snapshot and test are in the
tree and pass 1/1 on all five classes (2026-12-04); real-app Android workflows
and on-device latency/memory remain unmeasured.

## Keyboard shortcut catalog (v0.1.36)

`desktop/src-tauri/src/shortcuts.rs` owns the canonical catalog of global, ghost-visible and editor/settings actions. `DesktopSettings.shortcutBindings` is the authoritative action-id map; `shortcutForced` persists explicit overrides and legacy fields stay synchronized for rollback/backup compatibility. Conflicts warn and require Force; hard Windows-reserved chords are rejected; external global registration failures fall back/default with a warning and support `local-only`. All global actions are registered once through this registry and dispatched by action ID. The visible-ghost hook reads a lock-free atomic table of registered global chords and passes them through without hiding an offer; only explicit ghost actions are consumed. Settings renders a dedicated left category menu and right searchable/filterable table with recorder, conflict warning, Force checkbox and reset-all. Editor/settings keys dispatch via `matchesShortcutAction`; caret-menu navigation keys remain fixed UI navigation.