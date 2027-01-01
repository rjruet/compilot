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
| `core/` — Rust prediction engine (Layer A) | ✅ 189 tests passing (157 without the AI feature), 2 live network tests ignored |
| `desktop/` — Tauri v2 Windows app (editor, suggestions, ghost text keys, stats, learning, BYOK AI, local model packs, caret AI icon, DPAPI profile + encrypted backup/Drive sync) | ✅ Debug exe and NSIS installer build |
| `android/` — native IME, EN QWERTY + বাংলা direct/phonetic, ghost line + Tab, Rust core via UniFFI | ✅ Debug APK builds |
| Lekhok Keyboard — app-owned English, Avro, UniBijoy, UniBijoy Old | ✅ Non-activating floating keyboard + temporary explicit-window physical-key hook (policy B.2); no TSF, system layout, admin or UAC; live checks in Notepad, Chrome and test hosts (no workflow Verified) |
| Optional AI layer (OpenCode Zen/Go, other BYOK endpoints, verified local packs) | ✅ Desktop only; authenticated OpenCode inference awaiting a user-key live check |

## Use cases — Windows desktop app

This section lists the **20 primary user-facing use cases** of the current
Windows desktop app. Related settings and actions are grouped into one use
case. Android IME is a separate input surface and is not counted here; the
app-owned Lekhok Keyboard is part of the desktop app's external typing story.

| Group | Use cases | Count |
|---|---|---:|
| A. Writing in the Lekhok editor | UC-01 to UC-06 | 6 |
| B. Optional AI and local models | UC-07 to UC-11 | 5 |
| C. Write anywhere in other apps | UC-12 to UC-16 | 5 |
| D. Floating bar, voice and system | UC-17 to UC-20 | 4 |
| **Total** |  | **20** |

```mermaid
flowchart LR
  W["Writer"] --> E["Lekhok editor"]
  W --> O["Other Windows apps"]
  W --> B["Floating bar / tray"]
  E --> U1["UC-01-06: writing, fixing, learning"]
  E --> U2["UC-07-10: AI actions and models"]
  O --> U3["UC-11-16: caret AI + Write anywhere"]
  B --> U4["UC-17-20: voice, bar, system, updates"]
```

### A. Writing in the Lekhok editor

<details>
<summary><strong>UC-01 — Choose writing language and Bengali layout</strong></summary>

**Goal:** Set the prediction language and Bengali keyboard scheme.

1. Open Settings → **Writing language** (or use the floating-bar language pill).
2. Choose **Auto**, **English**, or **বাংলা**.
3. For বাংলা choose **Avro phonetic**, **UniBijoy**, or **UniBijoy Old**.
4. Save. Shortcuts are registered; a conflicting shortcut keeps a safe fallback and shows a warning.
5. The editor, floating bar, predictions and transliteration use that choice. `Ctrl+Alt+B` cycles Bengali boards.

```mermaid
flowchart LR
  A["Open Writing language"] --> B["Pick Auto / English / বাংলা"]
  B --> C["Pick Avro / UniBijoy / UniBijoy Old"]
  C --> D["Save settings"]
  D --> E{"Shortcut available?"}
  E -->|Yes| F["Apply language + board"]
  E -->|No| G["Keep fallback + show warning"]
  G --> F
```

</details>

<details>
<summary><strong>UC-02 — Type in the editor and receive local suggestions</strong></summary>

**Goal:** Get inline ghost text, the suggestion bar and ranked alternatives from the local engine.

1. Click in the prediction editor and type.
2. The UI records paint/keystroke timing and calls the local `predict` command with text before the caret, context and field kind.
3. The privacy gate runs first. A blocked demo field shows the blocked banner instead of suggestions.
4. The Rust core returns completion, next-word, phrase or correction candidates.
5. The UI shows ghost text, suggestion bar and clickable alternatives. No AI is called on this path.

```mermaid
flowchart LR
  A["Writer types in editor"] --> B["Debounced local predict"]
  B --> C{"Privacy gate"}
  C -->|Blocked| D["Show blocked banner"]
  C -->|Allowed| E["Shared Rust core predicts"]
  E --> F["Paint ghost + suggestion bar"]
  F --> G["Show ranked alternatives"]
```

</details>

<details>
<summary><strong>UC-03 — Accept, word-accept, dismiss or choose an alternative</strong></summary>

**Goal:** Apply or reject the displayed editor suggestion.

1. A suggestion is visible.
2. **Tab** accepts the whole suggestion; **→** at the end of text accepts only the next word.
3. **Esc** dismisses it.
4. Click an alternative chip to choose a different ranked suggestion.
5. Statistics update only after a real acceptance.

```mermaid
flowchart LR
  A["Suggestion visible"] --> B{"Writer action"}
  B -->|Tab| C["Accept full suggestion"]
  B -->|Right arrow| D["Accept next word"]
  B -->|Esc| E["Dismiss"]
  B -->|Click chip| F["Choose ranked alternative"]
  C --> G["Update text + stats"]
  D --> G
  E --> H["Hide suggestion"]
  F --> G
```

</details>

<details>
<summary><strong>UC-04 — Apply a typo or grammar fix chip</strong></summary>

**Goal:** Fix a detected spelling or grammar mistake without rewriting the whole line.

1. Type a mistake. Lekhok checks the four-tier hierarchy: your learned correction memory, deterministic grammar and high-confidence typo rules, the bundled rules table (no licensed general lexicon is bundled yet), and only then — when AI is explicitly enabled and you pause — the model for unresolved spans.
2. The editor shows the correction as a square-bracket chip `[ old → new ]` above the affected word/span; Write anywhere shows bracket fix chips in the ghost overlay. No popup is opened for grammar or typos.
3. Review the exact change. Labeled badges show `learned`, `grammar`, `typo` or `AI`; AI spans are only added where local fixes did not resolve the text.
4. Press **Tab** (or click a chip) to accept corrections one by one. Tab checks pending correction chips before accepting a ghost suggestion.
5. Only the wrong span is replaced; surrounding words and sentence structure stay intact. Nothing is silently auto-corrected. Accepted local/learned/grammar/typo chips feed correction memory; AI chips are never learned.

```mermaid
flowchart LR
  A["Typed mistake"] --> B["Learned memory → deterministic grammar/typo"]
  B --> C{"Unresolved span?"}
  C -->|No| D["Show bracket chip above span"]
  C -->|Yes and AI enabled| E["AI check after idle pause; label AI"]
  E --> D
  D --> F{"Accept?"}
  F -->|Tab / click| G["Replace only that span; Tab one by one"]
  F -->|Ignore / keep typing| H["Leave text unchanged"]
```

</details>

<details>
<summary><strong>UC-05 — Learn, review, forget and clean words/phrases</strong></summary>

**Goal:** Manage the local dictionary/profile that powers local suggestions.

1. Type in the editor (learning commits at word boundaries after a short idle pause, on Enter/Shift+Enter, and on blur) or enable external learning in Write anywhere. Before storing, words are checked against correction memory and the local dictionary; unresolved words/phrases can use the explicit **Use AI to correct unknown learned words** setting (off by default, validated spelling-only output). Corrected words, phrases and context n-grams are stored insert-only: an exact existing word, phrase or local-dictionary entry is skipped instead of duplicated or counted again. AI-inserted text, sensitive fields and non-learnable content are excluded.
2. **Learned here** shows learned phrases; status shows learned word counts. The optional AI spelling toggle uses the selected local model pack or configured cloud endpoint and names that transfer in Settings.
3. Enter a word in **Forget a word** and apply it to remove the word and its n-grams from the profile.
4. **Clean learned words** backs up the old profile and resets learned personalization while keeping settings, apps and AI credentials.
5. External-app learning follows the separate Write-anywhere opt-in in UC-15; existing profile data and passphrase-encrypted backups keep the same format.

```mermaid
flowchart LR
  A["Finish local lines"] --> B["Core observes words/phrases"]
  B --> C["Update local profile + Learned here"]
  C --> D{"Management action"}
  D -->|Forget word| E["Remove word + related n-grams"]
  D -->|Clean learned words| F["Backup old profile, reset personalization"]
  E --> C
  F --> C
```

</details>

<details>
<summary><strong>UC-06 — Pause/resume, incognito and privacy field simulation</strong></summary>

**Goal:** Stop suggestions temporarily and verify that sensitive fields stay silent.

1. Press **Pause 30 min / 1 hour** or `Ctrl+Alt+P`; prediction returns paused and no suggestion is shown.
2. Press **Resume** or wait for expiry to restore predictions.
3. Turn on **Incognito** to keep Tier 0 local prediction while suppressing every model call.
4. Use the editor's **Demo field** selector: normal, chat, search, password, email address or number.
5. Search, password, email and number fields block prediction and learning and show the privacy banner.

```mermaid
flowchart LR
  A["Writer"] --> B{"Mode"}
  B -->|Pause| C["Set pause window"]
  C --> D["predict returns Paused"]
  B -->|Resume| E["Clear pause"]
  B -->|Incognito| F["Use Tier 0 only; block model calls"]
  B -->|Demo field| G{"Sensitive kind?"}
  G -->|Yes| H["Show blocked banner; no learning"]
  G -->|No| I["Normal local suggestions"]
  E --> I
```

</details>

### B. Optional AI and local models

<details>
<summary><strong>UC-07 — Run an explicit AI action in the editor</strong></summary>

**Goal:** Rewrite, expand, shorten, fix grammar, translate or run a custom instruction on selected editor text or the whole editor.

1. Select text, or leave no selection to use the whole editor.
2. Choose **Run with**: configured provider/server or **Verified local pack**.
3. Choose an action: Rewrite, Expand, Shorten, Fix grammar, Translate to English, Translate to Bengali or Custom.
4. Press **Run on selection**. Privacy/secret checks and request budget run before the call.
5. Preview the result, then click **Replace selection** to insert it or **Copy** to copy it. Nothing changes before an explicit action.

```mermaid
flowchart LR
  A["Select text or use whole editor"] --> B["Choose source + action (+ custom instruction)"]
  B --> C["Press Run on selection"]
  C --> D{"Privacy + budget checks"}
  D -->|Blocked| E["Show safe error"]
  D -->|OK| F["Configured model or local pack runs"]
  F --> G["Show result preview"]
  G --> H{"Action"}
  H -->|Replace selection| I["Insert result + mark as AI text"]
  H -->|Copy| J["Copy to clipboard"]
```

</details>

<details>
<summary><strong>UC-08 — Configure AI provider, key, proxy and test connection</strong></summary>

**Goal:** Connect Lekhok to a cloud BYOK provider or local server safely.

1. Open Settings → **Cloud AI Model and BYOK**.
2. Pick a provider/format: OpenCode Zen/Go, OpenRouter, OpenAI, Anthropic, Google, DeepSeek, Ollama, LM Studio, llama.cpp or Custom. For a local/private OpenAI-compatible server click **Custom** right after DeepSeek (or choose it in the dropdown) and format **OpenAI-compatible**, then enter its `/v1` base URL; plain `http://` is allowed only for loopback or private LAN IPv4 addresses and is unencrypted on a trusted LAN only.
3. Fill base URL and model; OpenCode lanes keep separate URLs/models. Private/loopback OpenAI-compatible endpoints may leave the key blank; otherwise enter the key.
4. **Save config**. Keys go to Windows Credential Manager; only a masked hint remains in config.
5. Optionally enable **Use proxy** under Network & Proxy, enter host/port, run **Test proxy**, then **Test AI** back in Cloud AI Model and BYOK. Tick **Enable AI actions** under Lekhok AI settings when ready; **Remove key** deletes the credential.

```mermaid
flowchart LR
  A["Settings → Cloud AI Model and BYOK"] --> B["Choose provider + format + URL/model"]
  B --> C["Enter key + Save config"]
  C --> D["Key stored in Credential Manager"]
  D --> E{"Use proxy?"}
  E -->|Yes| F["Host/port → Test proxy"]
  E -->|No| G["Test AI"]
  F --> G
  G --> H["Enable AI actions"]
  H --> I["Ready for explicit actions"]
```

</details>

<details>
<summary><strong>UC-09 — Discover and select models</strong></summary>

**Goal:** List models available from the configured endpoint and choose an active model.

1. Configure the endpoint and key (if required).
2. Press **Find models**.
3. Lekhok requests the endpoint model list (OpenAI-style or Ollama-style).
4. Results are grouped into **Free**, **Paid** and **Unpriced/Other**.
5. Pick a model or type an id; save, and the active model appears in the AI summary.

```mermaid
flowchart LR
  A["Configure endpoint"] --> B["Press Find models"]
  B --> C["GET endpoint /models"]
  C --> D{"Parse response"}
  D -->|OpenAI data or Ollama models| E["Group Free / Paid / Other"]
  D -->|Error or unsupported| F["Show sanitized error"]
  E --> G["Select model or type id"]
  G --> H["Save + show active model"]
```

</details>

<details>
<summary><strong>UC-10 — Install/select a local model pack and optionally enable GPU</strong></summary>

**Goal:** Run AI fully on this PC with a verified pack or curated model from the shared local-model catalog.

1. Open **Settings → Local AI Model → Local AI models**. One unified list shows all shared-catalog models and imported `.lekhokmodel` packs together.
2. Click **Install** beside any catalog model (Qwen3, Qwen2.5, Llama 3.2, Gemma 3 or SmolLM2) that fits this PC. Downloads use resumable HTTPS from one pinned source, show progress, can be cancelled, and verify exact size and SHA-256 before packing/installing.
3. **Import pack…** accepts a verified `.lekhokmodel` ZIP or a catalog GGUF downloaded from the same pinned source; manual packs verify schema, size, SHA-256, RAM, languages, capabilities and prompt format; failures install nothing.
4. Clicking **Install**, **Use**, or **Use for AI** selects the active pack as the **Local model pack** source for ghost/caret actions and persists `assistAiSource: "local"` without saving unrelated Settings edits. The active row shows **Active · local AI source**; if a pack is active but the source is still Cloud endpoint, click **Use for AI** or choose **Local model pack** under Lekhok AI settings and Save. The editor's **Run with** selector follows the saved source on launch.
5. Optionally enable **Use GPU when available** (falls back to CPU if Vulkan/model load fails). Use **Unload now** and **Refresh** to manage the runtime. Models load lazily for explicit actions or the local ghost; the manifest `minRamMb` is checked against total system RAM, while the pre-load guard checks that available RAM covers the model weights plus context headroom.
6. Android uses the same shared catalog metadata and pinned source URLs: the browser downloads the file and the app imports it without any network permission; the app verifies exact size/SHA-256 against the shared catalog before use.

```mermaid
flowchart LR
  A["Choose local model"] --> B["Direct catalog download"]
  A --> C["Import .lekhokmodel or verified catalog GGUF"]
  B --> D["Resumable HTTPS + progress/cancel"]
  C --> E["Verify schema/size/SHA-256/RAM/languages"]
  D --> F["Verify exact size + SHA-256 + prompt format"]
  F --> G{"Valid?"}
  E --> G
  G -->|No| H["Reject; no partial install"]
  G -->|Yes| I["Store + select active model"]
  I --> J["Optional GPU toggle"]
  J --> K["Lazy load on AI action / local ghost"]
```

</details>

<details>
<summary><strong>UC-11 — Use the caret AI popup on another app's field</strong></summary>

**Goal:** Run an AI action on the focused app's selected text or whole field without stealing focus.

1. Focus an editable text field in another app for automatic ghost suggestions; the caret AI icon and automatic ghost only appear on positively writable surfaces. This covers ordinary writing fields anywhere — native editors, browser address bars, page search boxes (Google and other sites), contenteditables, AI prompt boxes (ChatGPT/Gemini/Claude etc.), email/URL/chat/code writing fields — subject to the master Write-anywhere switch, per-app settings, incognito and policy blocks for password/PIN/OTP/card/finance/secret fields. For a read-only view, select text and press `Ctrl+Shift+Space` (no icon/ghost appears there; with no selection a polite "select text" message is shown and no model call runs).
2. In a writable field click the native **caret AI icon** or press `Ctrl+Shift+Space`.
3. The non-activating themed popup opens pinned to the target. In writable fields it reads the current selection or the whole focused field up to 8,000 characters; in a read-only selection it is selection-only and marks the surface read-only. The popup always shows the current character count against the 8,000 limit.
4. Choose one of ten actions: Neutral, Friendly, Professional, Concise, Extend, Rephrase, Summarize, Expand, Reply or New. Reply drafts a reply to the message text (selection, whole field, or clipboard after ticking the empty-field clipboard option) and is always Copy-only — it never overwrites the received message. New shows a prompt field (up to 2,000 characters) and drafts new text from that prompt alone; on an empty writable field it inserts the draft, on a non-empty field it replaces the whole field (or the selection), and on a read-only selection it is Copy-only. There is no Proofread action; grammar and typo fixes are automatic inline bracket chips.
5. Press **Run** (or Enter) to preview the result in the popup; nothing runs automatically on caret movement, popup open, selection change or typing, and the target text is untouched. Focusing the New prompt temporarily lets the panel take typing focus and restores the target on Run or close; prompt/source text is never logged or persisted.
6. **Apply** re-validates app, target and exact selection/field text, then replaces only that exact preview. **Copy** copies it; **Reply** is always Copy-only and never overwrites the received message. Stale or sensitive targets, over-limit fields and read-only surfaces (Apply disabled) are refused.
7. Stable keys: `Ctrl+Shift+Space` toggles the popup, `Alt+Down` or `F4` opens the action list, `↑/↓/Home/End` and `1–9` or `0` select an option, `Enter` confirms/runs/applies, `Esc` closes the list then the popup, and `Ctrl+C` copies the preview.

```mermaid
flowchart LR
  A["Focus field in another app"] --> B["Click caret icon or Ctrl+Shift+Space"]
  B --> C["Pinned popup reads selection / whole field"]
  C --> D["Choose one of 10 actions"]
  D --> E["Run"]
  E --> F["Show preview in popup"]
  F --> G{"Decision"}
  G -->|Apply| H{"Re-validate app/target/text"}
  H -->|Matches| I["Replace exact selection or whole field"]
  H -->|Stale/sensitive| J["Refuse; no text change"]
  G -->|Copy| K["Copy preview"]
```

</details>

### C. Write anywhere in other apps

<details>
<summary><strong>UC-12 — Enable Write anywhere and manage eligible apps/tones</strong></summary>

**Goal:** Control where OS-wide suggestions are allowed.

1. Open Settings → **Apps accession permission** and enable **Assist outside Lekhok**.
2. In **Apps**, detected apps appear after focusing a text field. In the preview, all eligible apps are on by default.
3. Switch individual apps off to opt out, or use explicit allow-list mode and enable selected apps.
4. Password managers, finance apps and sensitive fields stay blocked regardless of switches.
5. Optionally set a per-app tone: Neutral, Professional, Friendly, Concise, Warm or Direct.

```mermaid
flowchart LR
  A["Enable Write anywhere"] --> B["Focus field in an app"]
  B --> C["App appears in Apps list (id/name only)"]
  C --> D{"App mode"}
  D -->|All eligible| E["On by default; switch off to exclude"]
  D -->|Explicit list| F["Enable chosen apps only"]
  E --> G["Optional per-app tone"]
  F --> G
  G --> H["Policy gate still blocks sensitive apps/fields"]
```

</details>

<details>
<summary><strong>UC-13 — Use local-first ghost; AI waits for a local miss in another app</strong></summary>

**Goal:** See learned and dictionary suggestions instantly and call automatic AI only when no local suggestion matches.

1. Focus an eligible, non-sensitive field in another app and type.
2. The UIA/Scintilla reader collects the line before the caret, suffix and nearby context.
3. Local Tier 0 runs in a dedicated latest-wins worker: the first observed changed snapshot is queued immediately (no AI idle wait), stale work is dropped by sequence/generation checks, OOV typo scans only the nearest word with pre-decoded candidates and a bounded per-word memo, and a finished-word spelling pass avoids re-running full prediction. Fix chips are protected.
4. An optimistic local result replaces the painted ghost without a fade animation or a blank hide/show frame; a quiet stale clear removes the hook immediately but keeps the mapped overlay's last pixels until the replacement or an empty result arrives. Identical payloads and unchanged window boxes skip repaint/reposition work, and unchanged DOM styles/chips are not rewritten.
5. If the learned engine has no offer, the trailing word prefix is completed from the installed local dictionary first, then the synced shared side dictionary (frequency-ranked local words, sorted shared words; the top-caret badge reports **LOCAL** / **AI**).
6. Automatic AI is one correction-aware `Assist` request that waits for a quiet line with no local learned/dictionary suggestion by default. A local suggestion stays primary and suppresses automatic AI until a local miss or explicit action; on a local miss with AI enabled, the answer is split into span-scoped AI fix chips and a continuation computed from the corrected text. Fix chips show first; the continuation is cached under the corrected line and paints only once the line matches it, never on the uncorrected text. The opt-in **Run AI corrections beside local fixes** setting lets the same combined pass run beside visible local fixes while keeping local fixes primary and dropping overlapping AI spans. Automatic ghost/AI never send visible-window reference text; window_context is opt-in reference for explicit caret-menu actions only.
7. The cycle key reaches an AI alternate when present; stale/cancelled AI results are dropped. The top-caret badge shows `LOCAL` or `AI` (with the active alternative count); fix chips keep their source badge.

```mermaid
flowchart LR
  A["Type in eligible field"] --> B["Read focused line + suffix + context"]
  B --> C["Local engine predicts immediately"]
  C --> D{"Learned/engine offer?"}
  D -->|Yes| E["Paint local primary; skip automatic AI"]
  D -->|No| F{"Local dictionary completion?"}
  F -->|Yes| G["Paint Local dictionary primary; skip automatic AI"]
  F -->|No| H{"Shared dictionary completion?"}
  H -->|Yes| I["Paint Shared dictionary primary; skip automatic AI"]
  H -->|No| J["Quiet line, no local offer: one Assist request (fixes + continuation)"]
  J --> K["AI fix chips first; continuation cached for the corrected line"]
  E --> L["Cycle key reaches AI alternate only if present; local primary never overwritten"]
  G --> L
  I --> L
```

</details>

<details>
<summary><strong>UC-14 — Use automatic AI correction chips and corrected-text continuation in another app</strong></summary>

**Goal:** Get AI spelling/grammar fixes first and a continuation based on the corrected text, without a popup or automatic rewriting.

1. Enable **Use AI for corrections and continuations** in Write anywhere settings and configure a model source. Optionally enable **Run AI corrections beside local fixes** (off by default) to let the same combined pass run beside local fixes while local fixes stay primary.
2. Focus an exact-caret editable field (value-only fields cannot be rewritten) and type.
3. Local learned correction memory and deterministic grammar/typo rules run first. By default the focused line is sent for one `Assist` request (correct clear spelling/grammar/punctuation, then continue) only when no local correction is pending; with the parallel option, the combined pass also runs when local fixes are visible, and overlapping AI fixes are dropped so local fixes remain primary. Local packs use a bounded budget sized to the echoed corrected line plus the chosen continuation; cloud requests keep the 512-token ceiling so reasoning models can return visible text (live 2026-12-31: a 63-token budget returned empty `TokenLimit` answers from OpenCode Go models). The default 5 s timeout, cancellation on focused line/suffix/app/target changes, and exclusion of visible-window context are unchanged. The legacy standalone proofread lane is no longer scheduled.
4. The response is aligned into exact bracket `[ old → new ]` fix chips in the ghost overlay (never the action popup), labeled AI. Only single-token, same-script edits (at most four, each at most 40 characters, no control characters) are accepted; token-count changes, token-split misalignment, all-token rewrites, no-ops, cross-script rewrites, sensitive content and stale results are rejected. The continuation part is cached for the corrected line and is previewed only once the accepted chips (or the writer's own edits) make the line match it. While a request runs, the caret icon starts logical busy immediately and uses a smooth 100 ms morph with a 180 ms minimum dwell instead of flashing.
5. Accept AI fix chips one by one; only that exact span is replaced, local primary/fix chips are never overwritten and AI fixes are never learned. After the corrected line matches, the cached continuation paints (or is answered from cache) with no extra model call. In the Lekhok editor the focused tail (≤320 characters) is sent after a 600 ms idle pause; AI fixes become bracket chips anchored above the affected spans, and the AI continuation ghost appears only when no local suggestion exists, no correction chip is pending and the editor text equals the corrected text. `Tab` appends exactly the previewed suffix; typing or `Esc` clears it. `Ctrl+Shift+G` / `Ctrl+Shift+T` run explicit checks.

```mermaid
flowchart LR
  A["Enable AI + type"] --> B["Local corrections first"]
  B --> C{"Local correction pending?"}
  C -->|Yes, parallel off| D["Show local bracket chip; skip AI"]
  C -->|Yes, parallel on| G["One Assist request after idle"]
  C -->|No| E{"Idle / sensitive / incognito?"}
  E -->|Blocked| F["Skip this pass"]
  E -->|Ready| G
  G --> H["Split into span edits + continuation; drop overlap with local fixes"]
  H --> I{"Safe exact edits?"}
  I -->|No| J["Reject / keep Tier 0"]
  I -->|Yes fixes| K["Append AI bracket chips; cache continuation for corrected line"]
  I -->|Yes continuation| L["Paint continuation (or cache until corrected line matches)"]
  K --> M["After accept/edit matches corrected line: paint cached continuation"]
```

</details>

<details>
<summary><strong>UC-15 — Use ghost keyboard controls and tune ghost behaviour</strong></summary>

**Goal:** Accept, cycle or dismiss OS-wide suggestions and adjust how they appear and work.

1. While a ghost/fix is visible: **Tab** accepts, **→** takes one word, **Esc** dismisses, and the configured cycle key (default `Alt+→`) cycles local/AI alternatives.
2. Use configured **Suggest now** (`Ctrl+Space`) to paint or cycle the next suggestion (a repeat press requests a fresh cache-bypassed AI alternate, queued safely behind busy work); `Ctrl+Alt+F` reviews the focused line.
3. Settings sidebar splits these controls: **Ghost appearance** (faint tinted color palette and strength; the ghost is always regular weight), **Keyboard shortcuts** (complete reference for editable global shortcuts, ghost keys, fixed global keys, caret action menu keys, editor/panel keys, and live registered values), **Lekhok AI settings** (AI source, timing, length) and **Apps accession permission** (incognito, learning opt-in, window-context opt-in with exact context preview).
4. Changing learning/context toggles applies on the next refresh; conflicting shortcut choices fall back safely. **Remember sync passphrase on this PC** is separately opt-in; **Auto-sync interval** offers 1, 5, 15 or 30 minutes (default 5).
5. Every preview is built from the same base/replacement/suffix plan that accept uses; a stale line or suffix drops the offer.

```mermaid
flowchart LR
  A["Ghost or fix visible"] --> B{"Key / setting"}
  B -->|Tab| C["Accept full offer"]
  B -->|Right arrow| D["Accept next word"]
  B -->|Esc| E["Dismiss"]
  B -->|Cycle key| F["Cycle local / AI alternates"]
  B -->|Ctrl+Space| G["Force Suggest now"]
  B -->|Settings| H["Adjust look, timing, keys, context, learning"]
  H --> I["Save + refresh assist loop"]
```

</details>

<details>
<summary><strong>UC-16 — Debug app/field behaviour with diagnostics, issues and activity</strong></summary>

**Goal:** Find out why an app or field is silent or which path is active, without exposing text.

1. Open Settings → **Ghost activity & diagnostics**.
2. Refresh **Ghost activity** metrics: shown/accepted/dismissed, acceptance rate, model outcomes, first-token p50/p95.
3. Refresh **Write-anywhere diagnostics**: app id/name, field kind, reader path (`uia-text`, `uia-value`, `scintilla`), gate/failure reason, line flags, offer counts, source, AI fix state, UIA read/local timing (`lastUiaReadUs`, `lastLocalUs`) and learned-word count.
4. If an operation fails, check Settings → **Issues** and adjust app access, settings or model config.
5. To report a problem, connect a fine-grained GitHub token under Settings → **Issues** (scope `rjruet/compilot-release`, permission Issues read/write; stored only in Windows Credential Manager). Click **Report Now** on an unsent local issue, or click **Report** on the Windows issue popup. It directly creates a metadata-only public GitHub issue (scrubbed error metadata, app version, OS/architecture and boolean flags; never typed text, URLs, paths, keys or tokens). Sent issues show `Sent #number` with a GitHub link; failures remain retryable. The same panel fetches open GitHub issues from `rjruet/compilot-release` (closed issues and pull requests are excluded).
6. Diagnostics never contain field text, titles, URLs, keys or paths.

```mermaid
flowchart LR
  A["Settings → Ghost activity & diagnostics"] --> B["Refresh diagnostics + metrics"]
  B --> C["Read app, reader, gate, source, timing"]
  C --> D{"Problem?"}
  D -->|Reader unsupported / blocked| E["Check Apps / privacy / field type"]
  D -->|AI fix failed| F["Check model source, config, Issues"]
  D -->|No problem| G["Use selected app"]
  E --> H["Change setting + retest"]
  F --> H
  H --> B
```

</details>

### D. Floating bar, voice and system

<details>
<summary><strong>UC-17 — Toggle the floating bar and switch language/layout</strong></summary>

**Goal:** Use the compact always-visible floating bar alongside the editor and Settings.

1. The separate always-on-top floating bar appears at launch as a compact colorful gradient pill showing only the current keyboard layout name (Auto / English / বাংলা board), even when the main editor starts hidden, and stays visible beside the editor and Settings.
2. Hover over the pill (or focus a control) to expand it smoothly rightward/upward from a fixed left/bottom anchor with a slow 460 ms synchronized animation: the rounded theme-colored backdrop (22px corners), rounded gradient card border and fill (18px corners, 4px inset), and front content resize/fade on the same timeline; moving the pointer away shrinks every layer back toward the left/bottom into the layout-name pill together. The frameless bar window disables the native OS drop shadow so no outer border or shadow trails behind the animation. Every show starts collapsed. Press `Ctrl+Alt+K` to show or hide the floating bar from anywhere; drag the expanded bar by the **left-side grip button** or the empty toolbar area.
3. Use the language pill to switch Auto / English / বাংলা with Avro, UniBijoy or UniBijoy Old. Auto detects the board from typed keys; the collapsed pill updates to the selected layout name.
4. The expanded bar shows context/privacy state and voice status; it has no text field of its own.
5. The **Open Settings** button on the expanded bar opens Settings directly on the Appearance panel. **Lekhok Keyboard** for direct typing in other apps is opened from the main toolbar or tray menu. The **Toggle caret action panel** button opens or closes the caret action panel with the same eligibility/privacy gates as `Ctrl+Shift+Space` and the caret icon, and shows a pressed state while the panel is visible.
6. Press the power button to hide Lekhok to tray, or right-click it to quit. Closing the main editor/Settings window hides only that window; the floating bar remains visible.

```mermaid
flowchart LR
  A["Launch or Ctrl+Alt+K"] --> B["Show/hide collapsed gradient pill"]
  B -->|Hover/focus| C["Expand gradient toolbar"]
  C -->|Language pill| D["Change language / Bengali board"]
  C -->|Drag handle| E["Move bar"]
  C -->|Mic| F["Start/stop voice (UC-18)"]
  C -->|Caret panel button| G["Toggle caret action panel"]
  C -->|Power| H["Hide app to tray"]
  C -->|Right-click| I["Quit"]
```

</details>

<details>
<summary><strong>UC-18 — Dictate with voice</strong></summary>

**Goal:** Turn speech into text in the previously focused app.

1. Open the floating bar and choose the dictation language.
2. Click the microphone.
3. Lekhok restores the previous app and starts Windows' on-device speech recognizer.
4. Speak; recognized text is inserted into that app as Unicode input with a trailing space.
5. Click the mic again or leave the bar to stop; a pending sentence is discarded. Missing engines/languages show a named error; no audio is stored or uploaded.

```mermaid
flowchart LR
  A["Open bar + pick language"] --> B["Click mic"]
  B --> C["Restore previous app"]
  C --> D["Start Windows on-device speech"]
  D --> E{"Recognized or stopped?"}
  E -->|Recognized sentence| F["Type Unicode text into previous app"]
  E -->|Stop / leave bar| G["Discard pending sentence"]
  E -->|Missing engine / error| H["Show named error"]
```

</details>

<details>
<summary><strong>UC-19 — Manage tray, startup, theme and shortcuts</strong></summary>

**Goal:** Control desktop behaviour and global shortcuts.

1. Use the **system tray** menu: Show Lekhok, Floating bar, Settings, Show details, Pause / Resume suggestions, Quit. Closing the main editor/Settings window hides only that window; the floating bar remains visible until hidden with `Ctrl+Alt+K` or the bar's power button.
2. Settings → **Startup & window**: **Start with Windows**, **Start editor hidden** (the floating bar stays visible), live registration status and **Repair startup**.
3. Settings → **Appearance**: **Dark** (black-based) or one of five light palettes — **Light**, **Colorful**, **Midnight**, **Emerald**, **Sunrise**; window and startup options live under **Startup & window**.
4. Shortcut fields capture language (`Ctrl+Alt+L`), layout (`Ctrl+Alt+B`), force suggestion (`Ctrl+Space`) and pause (`Ctrl+Alt+P`).
5. On save, reserved or already-held shortcuts are rejected and a safe fallback is kept with a warning.

```mermaid
flowchart LR
  A["Writer"] --> B{"System task"}
  B -->|Tray menu| C["Open / bar / pause 30 min / quit"]
  B -->|Startup & window| D["Start with Windows / minimized"]
  B -->|Appearance| E["Dark / Light / Colorful theme"]
  B -->|Shortcuts| F["Capture global keys + save"]
  F --> G{"Allowed and free?"}
  G -->|Yes| H["Register shortcuts"]
  G -->|No| I["Keep fallback + show warning"]
  C --> J["App remains in tray or exits"]
```

</details>

<details>
<summary><strong>UC-20 — Check and install updates</strong></summary>

**Goal:** Notify about a newer build and install a verified update.

1. On launch and every six hours, the background updater reads the public release Atom feed. No user text is sent.
2. If a newer compatible build exists, a non-activating notice appears; **Update** opens Settings → **Update**.
3. **Update now** downloads the standalone EXE and checks it against `SHA256SUMS.txt` over HTTPS.
4. After verification, a helper waits for the app to exit, replaces the EXE and restarts with `--updated`.
5. Optional **Auto-update: Off/On** enables automatic verified install. Preview builds show unsigned status; dev builds disable install controls.

```mermaid
flowchart LR
  A["Launch / 6-hour timer"] --> B["Read public release Atom feed"]
  B --> C{"Newer compatible version?"}
  C -->|No| D["Stay quiet"]
  C -->|Yes| E["Show update notice"]
  E --> F["Open Settings → Update"]
  F --> G{"Update action"}
  G -->|Update now| H["Download EXE + SHA256SUMS over HTTPS"]
  G -->|Auto-update on| H
  H --> I{"SHA-256 matches?"}
  I -->|No| J["Refuse install; report issue"]
  I -->|Yes| K["Replace EXE + restart with --updated"]
```

</details>

### Use-case notes

- **Not counted separately:** theme, startup, shortcuts, proxy, app tones, context preview, diagnostics and forgetting words are part of the 20 workflows above.
- **Not active in the current UI:** the backend `desktop_insert_text` command exists, but the current frontend has no trigger for “send editor text to another app”; the footer mention of `Ctrl+Enter` is stale. It is not counted as an active use case.
- **Separate products:** Android IME is its own product; legacy `windows-ime/` TSF tooling is developer-only, not bundled and not installed by Lekhok.

### Public builds

The source repository is public at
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
- **First-run Setup Helper.** A fresh installation opens a guided Setup Helper once on first launch (existing installations migrate as already completed so an upgrade does not pop it unexpectedly; reopen it any time from Settings → Getting started → Setup helper, at the top of the sidebar). Choose **Basic** for all everyday non-AI settings (theme, ghost appearance, language/Bengali keyboard, offline dictionary, keyboard shortcuts, startup, Google Translate, network/proxy and app permissions) with a sticky section jump bar, or **Advanced** for Basic plus AI setup and all remaining advanced settings. App permission changes, shortcut save/reset and dictionary pack installs/removals apply immediately; other Basic settings save with Save & finish. Advanced flows through **AI setup** — Keep off, **Local AI** (download a verified catalog model or import a local `.lekhokmodel`/GGUF file) or **Cloud AI / BYOK** (provider preset, model, API key stored only in Windows Credential Manager, Save config and explicit Test) — then **All settings**, which exposes the complete existing Settings sidebar/panels. Use **Back/Next** to move through steps, **Save & finish** to persist, and **Skip setup** to leave without applying other edits; navigation is disabled while a model or dictionary download/import is active. The **Show on start up** checkbox reopens the helper at every launch, and a due helper still shows the window even if Start hidden in tray is enabled. Opening the helper makes no network, model or download call, and plaintext API keys are never written to settings files, backups or logs.
- Bengali and English suggestions are **script-ranked**. Auto keeps the language
  at the caret first, while spelling, grammar and alternatives can still cover
  the other language in a mixed document.
- **Bengali typing, four layouts plus Auto.** The floating-bar language picker and
  Settings → Writing language have a **Bengali keyboard** choice. `Ctrl+Alt+B`
  switches to বাংলা and cycles the three explicit boards. Auto is the single
  automatic mode for English/Avro/UniBijoy/UniBijoy Old detection.
  - **Avro phonetic** — Latin keys become Bengali as each word ends
    (`ami bhalo achhi` → আমি ভালো আছি, `k+sh` → ক্শ, `kk` → ক্ক, `2026` → ২০২৬,
    `du:kho` → দুঃখ, `$500` → ৳৫০০, and backtick controls for ৎ/independent
    vowels such as একই). Rules live in `core/src/translit.rs`; a small exception
    table covers words phonetics cannot reach (`kemon`, `school`). `:`, `^`, `$`,
    backtick, `+`, apostrophe and digits stay in the active word; other
    punctuation commits the word literally.
  - **UniBijoy** — the sign-first positional board: `d` `j` → কি, `c` `j` `f` →
    কো, `g` `f` → আ, and `Shift` gives the second letter. A pre-base sign binds
    to the consonant that follows it, so **ভালবাসি হয়েছে** stays correct even
    mid-word.
  - **UniBijoy Old** — the historical four-layer board with the original
    UniBijoy chart (`q` → ং/ঙ, `\` → ৱ/ৰ, digit/o-kar positions including
    `x` → ো/ৌ) and the same sign-first pre-base binding as UniBijoy
    (`d` `j` → কি, and sign-first words such as **খুজছিলাম** stay correct;
    a trailing sign still attaches to the open consonant). **AltGr** (right Alt:
    tap toggles one-shot, hold applies while held) carries the independent
    vowels on `a, s, d, f, x, c`; AltGr+Shift on `s, d, f, x, c` (undefined
    AltGr layers are refused rather than silently dropped). Pre-base vowels,
    conjuncts, reph/phalas and Backspace recomposition use the same pure Rust
    composer.
  - **Auto** — the automatic language/layout mode (default is English, so Auto
    is an explicit choice in Settings, the floating-bar picker and Lekhok
    Keyboard). A local in-memory detector (`core/src/auto_layout.rs`) replays the
    typed physical strokes through English, Avro, UniBijoy and UniBijoy Old,
    shows the detected board badge (`Auto · Board` or `Auto? Board`) with the
    active preview, and commits exactly the previewed text on Space/Enter/Tab;
    Backspace edits and Esc cancels. Suggestions also follow the typed script.
    It is deterministic and offline (no network, model, logging or persistence;
    sensitive/read-only/blocked fields pass through). In external apps the
    temporary hook runs only while Auto is selected and a Lekhok surface is
    visible (policy B.2/B.3); explicit English or বাংলা board selection always
    overrides Auto.

  All run entirely on-device. For direct typing in other apps, open the
  app-owned **Lekhok Keyboard** from the main toolbar or the tray menu. It is a
  non-activating always-on-top window with **English**, **Auto**, **Avro**,
  **UniBijoy**, and optional **UniBijoy Old** (with its
  AltGr layer) selectors, a local compose preview, a persistent Auto board
  badge, and controls for on-screen typing. The keyboard layout follows the
  app-wide writing language/Bengali board selected in Settings or the floating
  bar (live-synced via `desktop_set_bar_language`, `lekhok-language` and
  `lekhok-bengali-layout`), with no separate stale keyboard state. You can click
  its keys or type on the physical keyboard into the focused external app
  whenever a Bengali layout or Auto is selected and a Lekhok surface (floating
  bar, editor/Settings, or Lekhok Keyboard) is visible — no need to open the
  on-screen keyboard window. Physical Bengali/Auto typing uses a temporary
  `WH_KEYBOARD_LL` hook (`keyboard_input.rs`, policy exceptions B.2/B.3) that
  maps printable keys from US Set-1 scan-code positions (so a host OS keyboard
  layout cannot remap them), converts or detects words through the same shared
  Rust tables (`translit.rs`, `layout.rs`, `layout::old`, `auto_layout.rs`),
  shows live composition just below the focused caret (leaving the
  caret-adjacent AI icon above it clear; falling back above only near the bottom
  screen edge) in a small, non-activating, click-through, theme-aware compose
  overlay (`lekhok-compose`, with the floating bar and keyboard preview as
  fallback), and commits through explicit `SendInput`. Explicit boards commit on
  Space/punctuation/Enter/Tab; Auto shows `Auto · Board` or `Auto? Board` with
  the exact preview and commits only the visible preview (raw composition on
  plain Space/Enter/Tab; the configured compose-accept shortcut, default
  Shift+Space, accepts the visibly selected suggestion chip when chip suggestions
  are visible, and pressing plain number key 1-4 accepts the matching numbered
  chip regardless of the current highlight), with punctuation staying literal
  in the preview, Backspace editing and Esc cancelling.
  Preview and commit use the same renderer. The overlay also shows numbered
  local-first suggestion chips (word completions and next-word/continuation
  suggestions from local learned data, the shared engine and the installed
  dictionary, using the existing bounded focus context when available); visible
  chips are prefixed `1`-`4`, pressing a number key accepts that numbered chip
  exactly (full text plus trailing space) even when another chip is highlighted,
  the compose-accept shortcut (default Shift+Space) accepts the currently
  selected chip, plain Space keeps its existing raw-preview commit, Left/Right
  cycle visible chips, and an optional AI continuation is appended only after
  the existing quiet-pause, AI opt-in and privacy gates off the keystroke path.
  Digits beyond the visible chip count, stale chips, empty words and
  modified/AltGr digits keep normal behavior. The compose-accept shortcut is
  editable in Settings → Keyboard shortcuts under Compose overlay (plain Space
  stays reserved for raw preview).
  Chips are visual and click-through with no focusable controls. The overlay
  updates on every physical keystroke and Backspace, recomputes or clears chips
  with the preview, hides when the composition clears or commits, and clears
  without committing if the target app, focus, caret, privacy gate or layout
  changes. Right Alt toggles or holds the UniBijoy Old
  AltGr layer (and Auto's Old layer); Ctrl/Alt/Win shortcuts, own-app keys,
  CapsLock and pass-through navigation (including Shift+Tab) drop an unfinished
  word without committing. The hook exists only while Auto or a Bengali layout
  is active with a visible Lekhok surface, ignores injected events, never
  logs/persists/learns key content, and is removed when English is selected, all
  surfaces hide to the tray, or the app quits.
  The phonetic fix chip runs only on the Avro board, never on positional
  UniBijoy/UniBijoy Old or Auto. English sends each key directly; Avro and
  UniBijoy render words through the same shared tables so focus stays in
  Notepad/Chrome and no permanent global hook is installed. It clears its
  preview on close and refuses policy-blocked apps, per-app opt-outs,
  password/payment/secret or blocked fields, sensitive site roles, and read-only
  surfaces (physical keys pass through unchanged there rather than converting).
  No Windows system keyboard layout, TSF registration, administrator rights, or
  UAC is needed.
  Existing legacy TSF users can remove old per-user input tips and HKCU flags
  without elevation using `windows-ime/scripts/remove-user-profiles.ps1`;
  leftover HKLM registration is inert and optional manual admin cleanup. The
  *Write anywhere* fallback still converts a finished Latin word with **Tab to
  fix**; transliteration is never drawn at the caret.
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
- **Structured Settings with global search.** Settings opens as a two-pane dialog:
  a left sidebar with Search, **Getting started → Setup helper** first at the top
  above the **General** group, and nineteen sections (Appearance, Ghost appearance,
  Writing language, Offline Dictionary, Learned Data, Keyboard shortcuts,
  Startup & window, Lekhok AI settings, Local AI Model, Cloud AI Model and BYOK,
  Network & Proxy, Apps accession permission, Sync, Backup, Update, Ghost activity &
  diagnostics, Issues, About, Help) and the selected section on the right. Search matches section
  names, control labels, helper text and options, highlights matches in the
  sidebar, and jumps to and briefly highlights the control; `Ctrl+F` focuses
  search and `Esc` clears it before closing Settings. All controls keep their
  existing behavior and IDs. Buttons, search fields and their clear buttons,
  selects, textareas and the shortcut workspace all use the active theme's
  tokens across the six desktop themes; the floating bar keeps its own bar
  tokens.
- **Responsive typing with correction priority.** Ghost prediction, grammar
  checks, typo checks and chip rendering never run synchronously on a
  keystroke: input hides stale visuals immediately, prediction is coalesced
  with stale-response guards, keyup only refreshes navigation when text did not
  change, and local/AI checks wait for quiet idle time (80 ms local, 600 ms AI
  after local fixes are empty by default, or alongside local fixes when the
  opt-in parallel AI setting is on, and only while the editor is focused).
  Composition/IME pauses everything. Correction acceptance priority is typo/learned/dictionary
  first, then grammar/punctuation, then AI, then ghost suggestion; `Tab`
  accepts pending corrections one-by-one with remaining chips shifting in place.
  Background assist/caret-icon loops skip UIA reads while Lekhok's own window
  is focused and sleep longer when disabled. Write-anywhere local ghosts wait
  for a short quiet line before repainting (stale offers still hide at once and
  never apply), skip redundant `show` work for an identical visible offer, and
  ignore whole-window context churn for local stability and for in-flight AI:
  automatic AI skips visible-window reference text, so
  background page repaints never cancel or stall it (focused line, suffix,
  app/target edits still cancel). When learned data has no completion, the
  installed local dictionary then the synced shared dictionary complete the
  trailing word. Automatic AI is one correction-aware request per pause that
  waits for a quiet line plus cold-load gates, with the opt-in parallel path
  running beside local fixes; explicit meaning, translation and caret actions
  preempt background local work and wait for the runtime slot instead of failing
  with a busy error.
- **Offline open dictionary and meaning shortcut.** Settings → **Offline
  Dictionary** installs and verifies openly licensed `.lekhokdict` packs
  (Wiktionary/Kaikki CC BY-SA or CC0/CC BY 4.0 open data; license, source and
  attribution are required and shown). Two toggles are off by default:
  **Offline dictionary meanings** and **Dictionary typo suggestions**. Explicitly
  installing or downloading a dictionary pack turns **Offline dictionary
  meanings** and **Dictionary typo suggestions** on with a visible notice; either
  can be turned off anytime, and fresh installs stay off until that explicit
  action. ``Ctrl+Shift+` `` (configurable under **Settings → Keyboard shortcuts
  → Meaning lookup shortcut**, with Reset and collision handling) opens the
  meaning popup immediately with a loading spinner — before selection capture
  or any network call — and then looks up the selected word(s) or the word at
  the caret in the editor or another app. In the editor a non-activating popup
  opens; in another app a non-activating meaning overlay anchors near the
  cursor or caret and re-anchors to the selection once captured, without
  stealing focus. The explicit shortcut accepts read-only/static readable views
  (browser articles, PDFs, read-only editors) for selection or caret-word
  capture while automatic ghost/icon behavior stays writable-only. Local
  dictionary meanings appear first with **বাংলা অর্থ**
  lines before the English gloss, headword/POS/translations and attribution;
  when local entries have only English glosses, an explicit **Ask AI for
  Bengali explanation** button calls the configured model under the same gates.
  Lookup order is: installed offline pack → synced shared side dictionary
  cache → optional Google Translate web dictionary (below) → an independent
  **Meaning & translation AI** source chosen in Settings → Offline Dictionary
  (`Off` default on fresh installs, `Local model pack` for the currently active
  verified local pack, or `Cloud endpoint (BYOK)` for the configured Cloud
  AI/BYOK endpoint). It is independent of the ghost/autocomplete AI source;
  existing profiles without the field migrate once from legacy `assistAiSource`
  (`local` → `Local model pack`, otherwise `Cloud endpoint`) and an explicit
  stored choice wins; backups/merges carry it separately. Only on a local miss,
  when the selected meaning AI stage is enabled and the field is not
  sensitive/blocked/incognito, it asks that stage for a concise meaning (labeled
  `AI · Local model pack · <pack>` or `AI · Cloud endpoint · <model>`,
  memory-only, never learned); off returns an explicit message. A Google
  translation failure silently falls through to meaning AI; the final error
  appears only when every stage fails. The explicit lookup preempts background
  local ghost/proofread work and waits boundedly for the local runtime slot
  instead of failing busy, shows the popup without activation via Win32
  `SW_SHOWNOACTIVATE`, reads Notepad++/SciTE selections directly through
  Scintilla messages, guards UIA/clipboard/caret capture by the original
  foreground PID before clearing the clipboard or sending Ctrl+C (restoring the
  clipboard if focus moved), retries transient UIA metadata checks, extends the
  bounded clipboard copy wait to about 720 ms, and closes after two consecutive
  foreground-loss polls (~400 ms). Capture method and fallback stage emit
  metadata-only trace codes (never the query text). Open Settings / close /
  typing / a new shortcut cancels stale lookups; the popup pulls the latest
  cached loading/result frame on creation so a first shortcut after
  launch/reload never loses the result.
  Maintainers can build deterministic packs with
  `scripts/build-dictionary-pack.mjs` from normalized entries, valid words and
  frequency data.
  - **Download from the built-in online list:** open **Settings → Offline
    Dictionary → Available packs to download** and click **Download & install**
    for *Open English and Bengali dictionary* (`lekhok-open-bn-en` 2026.12.16).
    The list shows direction, entry/valid-form counts, size, license,
    attribution, source and pinned SHA-256; nothing is downloaded until you
    click. The app fetches the fixed HTTPS asset
    (`lekhok-open-bn-en-2026.12.16.lekhokdict`, 20,664,261 bytes; SHA-256
    `e58f204c7510c8bc7019420fb998e32f898a814ad642f8f9b525765b32424cfe`), shows
    progress, verifies exact size and SHA-256, and installs atomically; partial
    or mismatched files are never installed and temp files are removed. The
    **Release page** button opens
    [dictionary-2026.12.16](https://github.com/rjruet/compilot-release/releases/tag/dictionary-2026.12.16).
    **Install from file…** remains available for a `.lekhokdict` you downloaded
    yourself. Enable the toggles below only when you want them; installing or
    looking up locally makes no AI call and no download runs on the typing path.
    This is an open data pack, not an app update.
  - **Pack contents and licenses:** 79,993 entries (40,748 Bengali→English /
    39,245 English→Bengali), 398,000 valid forms and 40,000 frequency rows
    (20,000 per language) built from English Wiktionary's Bengali and English
    extracts via kaikki.org (CC BY-SA 4.0 / GFDL), `bn-en-dictionary` 1.0.2
    (CC BY-SA 3.0), CC0 Wikidata interwiki pairs via `wikidict-en`, the AOSP
    LatinIME English word list (Apache-2.0), and wmkeyboard-data's Bengali word
    list (public domain), Leipzig frequency counts (CC BY 4.0) and Romanized
    Bangla guards (CC BY 4.0). The pack manifest carries the combined licenses,
    sources and attribution; Lekhok's code license remains MIT. Reproducible
    source pins and build logic live in `scripts/build-open-dictionary-pack.mjs`.
  - **Typo safety:** dictionary typo suggestions only target frequency-ranked
    words, keep the first character, skip valid words and skip unranked guard
    words (so Banglish input is not rewritten); suggestions remain off by
    default and require an explicit `Tab`/click accept.
- **Optional Google Translate web dictionary fallback (experimental).**
  Settings → **Google Translate dictionary** is off by default. When enabled,
  after local dictionaries miss, the explicit meaning shortcut sends only the
  selected word or short phrase to Google's consumer web dictionary endpoint
  `https://clients5.google.com/translate_a/single`
  (`client=dict-chrome-ex&sl=auto&tl=…&dt=t&dt=bd&dt=rm`) as a form-encoded
  **POST body** (never in the URL or logs). No API key, project ID or billing
  setup is used. The popup shows translation, a phonetic hint when returned,
  and POS-grouped terms; target language is English for Bengali-script input
  and Bengali otherwise. This unofficial endpoint has no SLA and may be
  rate-limited, blocked or changed by Google. Sensitive fields, blocked
  apps/sites, secrets and incognito never send; failures quietly fall through
  to the selected **Meaning & translation AI** source; results are never stored
  or learned. Legacy Cloud Translation credentials/files are removed
  best-effort on startup and the new setting starts off after upgrade.
- **Learned Data menu (Settings → Learned Data).** A separate sidebar panel
  shows the live profile's learned words, phrases and correction memory with
  profile path and file size, search, Words/Phrases/Corrections tabs, Edit
  (rename/count or typed→replacement), Remove, Forget (words never relearn),
  per-row selection with Select all shown / Remove selected, and Clear
  words/phrases/corrections/all confirmations. Every change updates the
  in-memory `Predictor`, saves `lekhok-profile.json` atomically, refreshes ghost
  suggestions without restart and preserves settings, enabled apps, dictionary
  packs and the AI key. On Windows the profile file is encrypted at rest with
  Windows DPAPI (`LEKHOKENC1` header), and an existing plaintext profile is
  migrated on the first load/save; unreadable encrypted profiles are never
  overwritten. **Clean & correct learned data** previews garbage/fragment
  cleanup (secrets, links, numbers, opaque tokens, invalid dictionary words,
  short/suffix fragments, dangling and duplicate phrases, stale recency) and
  local spelling/grammar corrections before applying; it backs up the profile
  first, supports **Restore last backup**, skips all model/network calls, and
  keeps removed/repaired entries tombstoned across sync/backup merges. Profile
  schema 4 adds phrase/correction tombstones; known limits remain for optional
  AI grammar, cross-device Clear-all propagation, and Android profile
  encryption/management UI.
- **Sync (Settings -> Sync).** One visible `app.lekhok.desktop` folder per
  Google account (Google Drive API `drive.file` scope, PKCE loopback sign-in in
  a browser tab) contains one shared encrypted `lekhok-sync.lekbackup` snapshot
  for all devices signed into that account — no per-device folders or files;
  another Google account has its own separate folder. Click **Sync** to open
  Google sign-in in a browser tab and sign in with your own Gmail/Google
  account: the built-in `lekhok-sync` desktop OAuth client is used
  automatically when the build embeds its secret; a local build compiled
  without `LEKHOK_GOOGLE_CLIENT_SECRET` reports that clearly, and **Advanced**
  carries optional custom OAuth client ID/secret fields for those builds or
  your own Google Cloud project (blank fields keep using the built-in
  client). Advanced keeps the passphrase, keep-in-memory toggle, **Remember
  sync passphrase on this PC** (explicit opt-in, stored only in Windows
  Credential Manager, never in settings, backups, Drive data or logs),
  passphrase lock (clears memory and the remembered entry), DPAPI status,
  automatic sync toggle, **Auto-sync interval** (1 / 5 / 15 / 30 minutes,
  default 5), shared folder status and **Disconnect Google Drive** (also clears
  the remembered passphrase; needed before switching Google accounts).
  Builds for a custom Google Cloud project can still override the client via
  `LEKHOK_GOOGLE_CLIENT_ID` / `LEKHOK_GOOGLE_CLIENT_SECRET`; backend setting
  keys and commands remain compatible. The built-in client identifies Lekhok,
  not the user: each account's refresh token is stored per device, and the
  build-time client secret is never shown, logged, stored in settings, backed
  up or synced. Each device confirms the shared folder before syncing, and the
  folder/account is verified before every sync. Every Sync auto-merges
  all devices: learned profile unions conservatively with a profile revision
  clock, hashed tombstone-clear clocks (a re-learned or repaired word can be
  un-forgotten across devices), and max counts; device-local usage stats and
  engine preferences are not part of the shared snapshot, so unchanged
  devices converge instead of re-uploading forever. Portable
  settings/permissions/AI endpoint config/dictionary metadata use per-field
  LWW clocks with app tombstones and deterministic merge; a change made
  while a sync is in flight is re-merged instead of overwritten, and
  conflicts re-fetch/re-merge up to three times using Drive ETag
  preconditions. Duplicate shared files, a missing folder, or an unverifiable
  account fail closed before any upload.
  Portable data includes themes, shortcuts, assist, dictionary toggles, per-app
  permissions/styles, learned data, non-secret AI endpoint config and
  dictionary metadata; API keys, OAuth tokens, remembered or in-memory
  passphrases, proxy, startup/GPU machine settings, sync interval/remember
  preferences, logs, caches and pack/model binaries are never synced. Argon2id +
  AES-256-GCM with a shared passphrase (min 8, never stored unless explicitly
  remembered on this PC; optional in-memory session/lock); if the passphrase is
  missing when confirming or syncing, Advanced opens at the passphrase field.
  Clicking the top-level **Sync** button performs connect, merge and upload; the
  redundant manual Connect/Upload/Merge buttons were removed from Advanced.
  Current profile stays DPAPI-encrypted locally. **Automatic Google Drive sync**
  is separately opt-in and off by default; while Lekhok is open or in the tray,
  connected, folder-confirmed and the passphrase is available (in memory or
  remembered on this PC), it merges/uploads every selected interval, catches up
  shortly after launch, retries transient failures with bounded backoff, pauses
  on auth/reconnect failures, and does not run while Lekhok is fully closed. No
  Windows service or scheduled task is installed.
- **Backup (Settings -> Backup).** Manual local encrypted `.lekbackup` backup
  (Data backup -> **Backup**) and restore (Data restore -> **Restore**) through
  Windows file dialogs with a storage-space warning and the same portable data
  payload; no Google Drive use. Legacy Phase 2 backups remain importable.
- **Old hidden Drive backup migration.** Existing Phase 2 `drive.appdata`
  connections are re-consented once for `drive.file`; a best-effort read of the
  hidden `lekhok-profile.lekbackup` is staged locally and merged on the first
  unlocked sync.
- **About → Developer card.** Settings → About shows Md. Rabiul Alam, Software
  Engineer at Islami Bank Bangladesh PLC, Bangladesh, creator of Lekhok and
  BirdsEye, with visible fixed HTTPS links to `https://rjruet.github.io/`,
  `github.com/rjruet` and `linkedin.com/in/md-rabiul-alam-6382a833/`. Links open
  only on explicit click in the system browser; unknown targets are rejected.
- Settings: suggestion length (1–18 words), suggestions shown (1–3), timing,
  pause 30 min / 1 hour.
- **Keyboard shortcuts panel (Settings → Keyboard shortcuts).** The single
  complete, searchable reference lists editable global shortcuts (change
  language, Bengali layout, meaning lookup, Suggest now with recording, Reset
  and collision/fallback warnings), ghost-line keys, fixed global shortcuts
  (`Ctrl+Alt+K` floating bar, `Ctrl+Alt+P` pause/resume, `Ctrl+Alt+F` review
  line, `Ctrl+Alt+A` AI Assist, `Ctrl+Shift+Space` caret actions, `Ctrl+Shift+G`
  grammar, `Ctrl+Shift+T` typos), caret action menu keys (`Alt+Down`/`F4`,
  arrows/Home/End, `1–9`/`0`, Enter, `Ctrl+C`, Esc), and in-app editor/Settings/search/
  popup keys. A live “Active now” line shows the registered values, including
  safe fallbacks; Help links here instead of keeping a partial duplicate list.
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
- **Unified Local AI models, one shared source.** Settings → Local AI Model lists all catalog models and imported packs in one list, backed by the shared canonical catalog in `core/catalog/local-models.json` used by desktop, Android and future shells. The catalog includes Qwen3 0.6B/1.7B/4B, Qwen2.5 0.5B/1.5B, Llama 3.2 1B, Gemma 3 270M/1B and SmolLM2 360M, with pinned HTTPS source URL, exact bytes, SHA-256, license and prompt format. Desktop downloads directly with resumable transport, progress, cancel and a stall timeout (no overall download deadline); Android keeps no INTERNET permission and uses the same catalog URLs in the browser plus verified local import. The old separate Ollama model list is retired from Local AI (the Ollama localhost endpoint preset remains available), and every listed model runs offline on the bundled llama.cpp runtime with its own ChatML/Llama-3/Gemma-3 prompt template. Selecting/installing a pack also sets and persists the ghost/caret AI source to **Local model pack** (the separate **Meaning & translation AI** selector in Offline Dictionary uses whichever verified pack is active when set to Local model pack); the active row shows **Active · local AI source** or offers **Use for AI** when another source was chosen, and Lekhok AI settings shows the active pack name plus the saved source. The runtime checks `minRamMb` against total system RAM and checks available RAM only when loading or switching a pack, requiring model weights + headroom (≥ 512 MiB, or 25% of weights for larger models); a resident pack skips the free-RAM check because it already owns that memory. Qwen3 ChatML prompts append `/no_think` in the user turn, and any `<think>...</think>` blocks (including unclosed reasoning) are stripped before text reaches the ghost, editor or accept path. Automatic local ghost requests quietly skip when the runtime is busy or the request was cancelled instead of showing a false runtime-repair error.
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
- **A tone for each app.** Settings → Apps accession permission has a per-app tone menu
  (Neutral, Professional, Friendly, Concise, Warm, Direct). Only non-neutral
  choices are stored; the ghost instruction gets one tone line.
- **Caret action menu.** Click the caret icon or press `Ctrl+Shift+Space` in an
  enabled app. The non-activating popup follows the app's dark, light or
  colorful theme and stays pinned to its target across transient UIA misses;
  the opening shortcut cannot be closed by key auto-repeat. It works on the
  selected text when there is one, otherwise on the entire focused field (up to
  8,000 characters; longer fields ask for a shorter selection instead of
  truncating). The popup shows the character count against the 8,000-character
  limit and marks read-only surfaces. It offers Neutral/Friendly/Professional/
  Concise/Extend/Rephrase/Summarize/Expand/Reply/New in one custom picker, and
  picking an action never closes the popup. **Run** (or Enter) shows the generated result in
  the popup with a working animation and changes nothing in the target; nothing
  runs automatically on icon movement, popup open, selection change or typing.
  **Apply** commits that exact preview (replacing the whole field, or only the
  selection) and **Copy** puts it on the clipboard for reading elsewhere.
  Non-editable surfaces require a real selection and are Copy-only (Apply
  disabled). Both buttons stay available; Copy is the primary button for
  mouse/selection focus and Apply for keyboard/caret focus. **Reply** drafts a
  reply from the selected or current message text, or from the clipboard after
  ticking the empty-field clipboard option; it is always Copy-only and never
  changes the received message. **New** shows a prompt field (up to 2,000
  characters) and sends that prompt alone to the configured AI source on
  explicit Run; focusing the prompt temporarily lets the panel take input and
  Run or close returns focus to the target. A New draft inserts into an empty
  writable field, replaces the whole field or selection when non-empty, and is
  Copy-only on a read-only selection; prompt and source text are never logged
  or persisted. `Alt+Down`/`F4` opens the action list,
  `↑/↓`/`Home`/`End`/`1–9` or `0` select, Enter confirms/runs/applies, `Ctrl+C`
  copies, `Esc` closes the list then the popup, and any other key dismisses the
  popup before reaching the app.
  Apply re-checks the app, foreground target, and full field text or selection
  and refuses a stale target instead of pasting into changed text; sensitive
  or blocked fields close the popup and are never changed. The caret icon
  starts logical busy at AI request start (automatic ghost, grammar/typo
  proofread and explicit actions alike), morphs smoothly between the sparkle and
  three busy dots over 100 ms, and holds a 180 ms minimum dwell so rapid
  cancellations never flash; consecutive requests keep the dots continuous, and
  none of this runs on the keyboard hook path. An empty field can use the clipboard as the
  source through an explicit checkbox (bounded and filtered, never stored).
- **Ghost activity, not telemetry.** Settings shows this session’s ghosts shown,
  accepted, dismissed, acceptance rate, model outcomes, and first-token p50/p95
  for local calls. Counters stay in memory and never leave the PC.
- **Verified local models and packs.** Import an Android-style `.lekhokmodel` ZIP or a catalog GGUF; Lekhok verifies its exact size, SHA-256, schema, RAM, languages, capabilities and prompt format, stores multiple models, and runs the selected GGUF through the bundled x64 llama.cpp runtime. Loading is lazy; an explicit AI action or the opt-in ghost (when **Local model pack** is chosen) can invoke it. Activating or installing a pack selects it as the saved local AI source; an already active pack that is not selected offers **Use for AI**. Imported packs are user-supplied and unsigned; catalog downloads and imports are size/SHA-256 verified against the shared catalog but not publisher-signed.
- **Themes**: **Dark** is the only black-based theme; **Light**, **Colorful**, **Midnight**, **Emerald** and **Sunrise** are light palettes with distinct color combinations; the compact floating bar uses the active theme tokens for a colorful gradient pill/toolbar.
- No network access except an AI call you explicitly run and the update check:
  Lekhok reads only public release metadata from the `rjruet/compilot-release`
  GitHub repository to notify you of a newer build. That check sends no
  personal text. **Update now** downloads and verifies the standalone app
  against the release `SHA256SUMS.txt` before installing; **Auto-update** is
  opt-in and performs the same verified download and install automatically.
  Preview builds are unsigned.

### Floating bar — the always-visible system-wide soft keyboard

- A separate, compact, always-on-top **colorful gradient** control strip appears at
  launch and stays visible beside the main editor and Settings (even while
  Settings is open and even when the main editor starts hidden). **Ctrl+Alt+K**
  shows or hides it. It starts as a collapsed pill showing only the current
  keyboard layout name; hovering the pill (or focusing a control) expands it
  smoothly with a slow **460 ms shared-timeline animation** (rounded 22px
  theme-colored backdrop, rounded 18px gradient card at a 4px inset, toolbar
  and label opacity all use the same duration/easing) into the full toolbar
  with the left-side drag grip, mic, language pill, **Open Settings** button,
  **Toggle caret action panel** button and power/status button. Leaving the bar
  collapses every layer back to the layout-name pill together, so the rounded
  backdrop and front card keep their concentric corners and finish in the same
  frames. The **Open Settings** button calls `desktop_open_settings` with the
  Appearance section so Settings opens directly on Appearance; the bar no
  longer carries a keyboard button (Lekhok Keyboard stays on the main toolbar
  and tray menu). Expansion grows rightward/upward from a fixed
  left/bottom corner and collapse shrinks toward the left/bottom; the frameless
  native window turns off the OS drop shadow (`.shadow(false)`) so no outer
  window border or shadow lags the painted backdrop and card. It has no text
  field of its own: the writing happens in the app behind it.
- Drag it by the **left-side grip button** (`Drag floating bar`) or the empty
  expanded toolbar area; the native drag keeps the bar expanded and smooth while
  moving. The collapse/expand animation is a pure CSS card/backdrop size/fade
  transition anchored at the left/bottom corner (the transparent window enlarges
  immediately and shrinks only after the card finishes collapsing), so the
  toolbar does not reflow or vibrate while animating. It is not in the taskbar and does not
  activate when hovered or clicked (`WS_EX_NOACTIVATE`), so button/select clicks,
  drag and the caret action panel toggle keep focus in the editor, Settings or
  the app behind it. The caret panel button uses the same gated
  `toggle_caret_menu` path as `Ctrl+Shift+Space` / the caret icon and shows an
  accent pressed state while the panel is open. The main editor and Settings are
  a separate window, opened from the tray menu or **Show Lekhok**.
- The mic dictates on this PC (see **Voice writing** below). The language pill
  switches Auto / English / বাংলা without opening settings, and the collapsed
  pill follows the selected layout name. Each theme has its own gradient stops
  (dark blue/violet/cyan, light sky/violet/cyan, colorful violet/pink/peach,
  midnight indigo/blue/cyan, emerald green/teal/lime, sunrise orange/pink/amber)
  with contrast-audited text and controls.
- Settings → Apps accession permission lists every app with a switch, so suggestions can be turned
  off per app.
- Sending is the only moment Lekhok types into another app; there is no global key
  logger.
- The strip stays quiet: the credit **Developed by MindCoder** is the tooltip of
  its drag grip, not a chip that takes bar space. Voice status appears inline
  only while the microphone has a status to show.
- The power button hides main and bar to the system tray (right-click quits).
  Closing the main editor/Settings window hides only that window; the floating
  bar stays visible. Tray menu: Show Lekhok, Floating bar, Lekhok Keyboard,
  Settings, Show details, Pause / Resume suggestions, Quit. Optional
  **Start with Windows** registers a quoted executable path with `--minimized`
  (the main editor starts hidden, the floating bar stays visible), reports
  Startup Apps-disabled/missing status and offers **Repair startup**.
- **Appearance and ghost color:** six themes — **Dark** (black/charcoal,
  electric blue), **Light** (daylight paper, crisp blue), **Colorful** (light
  lavender, violet/pink/mint), **Midnight** (blue moonlight, deep royal blue),
  **Emerald** (light mint, forest/jade) and **Sunrise** (warm dawn paper,
  amber/rose) — define matching color tokens and pass the automated contrast
  audit; only Dark is dark/black-based, and ghost tones use the dark palette
  only on Dark. Ghost appearance uses a keyboard-accessible swatch dropdown with a
  colored circle and name for Auto, Slate, Blue, Teal, Green, Amber, Violet and
  Rose while preserving the existing `assistGhostColor` values. Auto and every palette are drawn as faint theme-tinted regular-weight ghosts shared with the playground preview; the old Bold ghost control is retired while its saved field stays compatible.
- **Typo pipeline:** editor and external apps share learned correction memory,
  deterministic grammar, high-confidence typo rules and (when enabled) the open
  dictionary typo source, including `Ctrl+Shift+T`, with the same privacy,
  secret, URL, email, valid-word and no-silent-replacement guards.
- **Diagnostics:** the ghost/icon surface resolver includes Chromium/Electron
  fallbacks, transient-miss hysteresis and metadata-only hide reasons
  (`iconHiddenReason`, `iconTransitions`, `uiaAvailable`, `floatingAiEnabled`)
  to diagnose per-app icon state without reading field text.

### Write anywhere — the inline ghost line

- Opt-in in Settings → **Apps accession permission**. After you pause, Lekhok reads the text
  before and after the caret, plus up to 600 characters of nearby context where
  Windows exposes it, through UI Automation. Automatic suggestions run only in
  positively writable text controls; read-only documents, static page text and
  unknown surfaces get no ghost, AI pass, proofread, learning or caret icon
  (an explicit `Ctrl+Shift+Space` selection remains Copy-only). It draws a grey ghost continuation
  **at the caret**, in the size of the text you are typing. `Tab` accepts it as
  real keystrokes, `→` takes one word, `Alt+→` cycles the best three, and `Esc`
  dismisses it. There is no popup and no panel. If Windows cannot report the caret
  rectangle, the ghost stays hidden rather than painting in the wrong place.
- **Tuned to your eye.** Settings → Apps accession permission accession permission has ghost opacity, bold, seven
  color-blind-safe palettes (light and dark), short/medium/long suggestion length,
  and instant/balanced/on-pause model timing. Accept, next-word, dismiss and cycle
  keys are rebindable, including Shift/Ctrl chords (Tab / → / Esc / Alt+→ by
  default); a conflicting chord falls back on save. The global Suggest-now key
  (Ctrl+Space by default) is also rebindable.
  **Incognito** keeps Tier 0 working while stopping every model call, local or remote,
  and pauses learning.
  Where Windows exposes it, the ghost also copies the host font's family, weight,
  italic and underline, and the model pass is withheld when the focused prose holds
  a link, an email address, a card/account number or a long opaque token.
- **Only the apps you enable.** Settings → Apps accession permission starts every app off. Apps you
  focus while Write anywhere is on appear in the list (id and display name only);
  enable the ones you trust. Password managers and finance apps stay blocked by
  policy whatever the switch says.
- **Learns only what you opt into.** **Learn my completed words and phrases here** is off
  by default. When on, your own completed words and short phrases are learned
  incrementally on word boundaries, pauses or sentence punctuation in an
  enabled app (so chat editors that clear on Send still capture completed
  words), and locally accepted suggestions add only the new word/phrase they
  inserted. Model text, incognito, sensitive fields, disabled apps, links,
  emails, card numbers and long tokens are never learned. On Windows the
  profile is DPAPI-encrypted at rest; review, clean/correct or forget learned
  phrases in the editor's "Learned here" list or Settings -> Learned Data.
  Pause stops learning as well as automatic suggestions, and Incognito pauses
  learning.
- **Metadata-only diagnostics.** Settings -> Ghost activity & diagnostics includes a
  Write-anywhere diagnostics panel showing app, reader path, gate, field kind,
  counts, active source, AI/fix state, timing and the last no-offer reason. It
  never displays or stores field text, titles, URLs, keys or paths.
   - **Universal writable scope:** any focused user-writable text control in a non-blocked app that exposes a readable writable surface gets the AI icon, automatic ghost and explicit popup when the writable probe succeeds — UIA TextPattern/ValuePattern fields, Scintilla editors (Notepad++/SciTE), Chromium contenteditables and Electron prompts (OpenCode, chat/AI prompt boxes), WinUI WebView2 hosts (WhatsApp Desktop), and Microsoft Word 2007's `_WwG` body through the isolated read-only COM fallback. Native editors, browser address bars, page search boxes (including Google), text inputs/textareas/contenteditables, Gmail ordinary headers and fields, and code editors use the same path. Canvas-composited surfaces (Google Docs/Sheets/Slides, WPS Writer) and elevated/UIPI-isolated windows expose no readable writable surface under `docs/POLICY.md` and stay unsupported. Read-only documents, static page text and unknown/non-writable surfaces get no automatic ghost, AI pass, proofread, learning or icon; an explicit `Ctrl+Shift+Space` selection on read-only text remains Copy-only. Policy-mandated exclusions remain blocked: password/PIN/passcode/passphrase/pincode fields, OTP/2FA/verification/recovery codes and seed phrases, card/CVV/CVC/security-code and bank/finance/account/payment/billing fields, API/access/secret/private-key labels and secret-looking content/tokens, sensitive/blocked apps, and incognito. Existing URL/link/email/long-token guards still keep full links and identifiers out of AI/learning; diagnostics stay metadata-only with no text, titles, URLs or keys. Automatic AI ghost still needs a working configured model source; a missing key, quota/auth failure or unavailable model leaves local Tier 0 working.
- **GitHub issue management (Settings -> Issues).** Collected metadata-only
  errors get a stable local ID and are persisted in
  `lekhok-diagnostics.jsonl`; the Windows issue popup offers **Fix**,
  **Report** and **Close**. **Report** and the menu's **Report Now** button
  directly create a public GitHub issue in `rjruet/compilot-release` (Issues
  REST API) only after an explicit click. A fine-grained token with Issues
  read/write is stored only in Windows Credential Manager and can be saved,
  tested or removed in Settings; it never enters settings, backups, Drive sync
  or logs. The payload is metadata-only and scrubbed: app version,
  OS/architecture, build, boolean feature flags and scrubbed issue metadata
  (no typed text, window titles, URLs, file paths, AI keys, tokens or proxy
  passwords). A unique `Lekhok-Issue-ID` marker prevents duplicate posts on
  retry. Success is shown as `Sent #number` with an open-on-GitHub link;
  failed reports remain **Not sent** and retryable. The Issues menu refreshes
  local issues and fetches open issues (excluding closed issues and pull requests) from
  `rjruet/compilot-release` on opening or via Refresh, with no background
  polling. The old local preview/consent/prefilled-browser flow is removed.
- **Works mid-sentence.** The text after the caret is preserved: accepting at
  `hel| world` produces `hello world`, never `hellolo world`. A caret inside a word
  only gets a change that replaces typed text, not an append.
- **What you see is what Tab types.** A correction is shown as a bracket
  `[ old → new ]` chip, built from the same plan that is typed; grammar fixes are
  scoped to the edited word, not the whole line. Sentence ghosts end with the
  appropriate `.`, `?` or Bengali `।` when needed, or with one separator space
  when there is no punctuation, and the preview keeps that exact trailing
  separator so accepting types exactly what was drawn. Accepting lands the
  caret after the accepted text at the end of the line in the editor and, when
  a host leaves the caret before synthetic text, the assist path moves it
  there once without changing text. If the line or the text after the caret
  changes before you press `Tab`, the offer is dropped rather than applied to
  the wrong place.
- **Editor inline chips.** Lekhok's own editor runs a local check after a short
  typing pause and shows `[ old → new ]` chips above the affected spans with
  `learned` / `grammar` / `typo` / `AI` labels. `Tab` accepts one chip at a
  time (before ghost acceptance); `Esc` dismisses chips. AI chips appear after
  a longer idle pause only when AI is explicitly enabled, never in sensitive
  fields or incognito, and never replace local chips on the same span.
  Diagnostics expose the UIA read and local prediction timing (`lastUiaReadUs` /
  `lastLocalUs`); the profile uses in-memory prefix buckets and correction
  memory rather than a disk database.
- Works where Windows exposes the text field: Word, Notepad, Gmail and other browser
  text boxes, WhatsApp Desktop, AI chat, Sheets' cell editor. Fields Windows does not
  expose (some canvas apps) are skipped rather than guessed. Compatibility is still
  being verified app by app — see [docs/implementation-status.md](docs/implementation-status.md).
- **Per-app control.** Settings → Apps accession permission switches suggestions off for a named app; the
  process name is also checked against the password-manager and finance block list
  before anything is read or offered.
- **Caret AI icon.** Settings can show a small native icon beside an editable
  caret. It uses only app/field/caret metadata, never reads text, and stays hidden
  in sensitive or disabled apps. Clicking it opens the caret action menu without
  stealing the caret or focus; while a ghost, proofread or explicit AI request
  is in progress the icon shows a smooth morph into three busy dots with a
  minimum dwell, then fades back to the sparkle; requests that cancel before the
  first visible frame never animate. `Ctrl+Alt+A` remains the separate text-only
  AI Assist panel.
- **Local-first suggestions with automatic AI after a local miss.** Learned words
  and phrases from your local profile paint on the first observed line change and
  stay the primary ghost (known word completion can start after two characters;
  two-character prefix buckets keep the lookup bounded as the profile grows).
  When the learned engine has no offer, the trailing word is completed from the
  installed local dictionary pack first and then the synced shared side
  dictionary (frequency-ranked single words for the local pack, sorted valid
  words for frequency-less packs; script-matched, 2+ characters, bounded) with
  **Local dictionary** / **Shared dictionary** source badges. Automatic AI is
  one correction-aware `AiAction::Assist` request per pause: it waits for a
  quiet line with no local suggestion; a local offer stays primary and
  suppresses automatic AI until a local miss or explicit action, unless the
  opt-in **Run AI corrections beside local fixes** setting is on (local fixes
  still stay primary and overlapping AI spans are dropped). When **Use AI for
  corrections and continuations** is on and no local suggestion matches, the
  single answer is split into span-scoped AI fix chips (shown first) and a
  continuation computed from the corrected text; the continuation is cached
  under the corrected line and paints only once the line matches it, never on
  the uncorrected text. Source badges show `Local`, `Local dictionary`, `Shared
  dictionary`, `AI` and `AI fix`. Sending the focused text and read-only nearby
  field context happens only for this explicit opt-in; automatic AI skips
  visible-window context, which stays opt-in reference text for explicit
  caret-menu actions only. Choose **Local model pack** to run a verified
  `.lekhokmodel` download entirely offline, or **Cloud endpoint** for the BYOK
  configuration. Selecting or installing a local pack sets the ghost/caret
  source to **Local model pack** automatically; an already active pack offers
  **Use for AI** in Local AI Model. Off by default. On the OpenCode Go lane the
  automatic request tries the configured fast lane model first and keeps
  `gpt-6-luna` as a fallback with the 512-token ceiling and a 5 s timeout
  (cloud reasoning models exhaust a smaller budget before returning text;
  local packs use a size-aware budget); it streams and cancels as soon as the
  focused text changes. A reasoning/token-budget miss
  cools down only that model for 60 s so the next candidate can answer, instead
  of pausing all automatic AI for 30 minutes. Auth/quota failures keep their
  longer cooldowns.
- **Correction-aware AI suggestions (opt-in via AI).** When **Use AI for
  corrections and continuations** is on, one bounded `Assist` request runs
  after the idle pause on the focused line (or the focused tail in the editor)
  and asks the model to correct only clear spelling, grammar and punctuation
  errors, preserving names, numbers, URLs and mixed Bengali/English words, then
  continue naturally. Local learned and deterministic fixes run first and stay
  primary. By default the request waits until no local correction is pending;
  the optional **Run AI corrections beside local fixes** setting runs it beside
  visible local fixes as well — on background threads, never blocking or
  interrupting typing, dropped as soon as the focused text changes.
  - **Fixes first, then corrected-text continuation.** The answer is aligned
    into exact single-token same-script span edits (at most four, each at most
    40 characters, no control characters; token-count changes, token-split
    misalignment and all-token rewrites are rejected) shown as bracket
    `[ old → new ]` fix chips labeled AI. The continuation is generated for the
    corrected text and cached under it; it is never previewed on the
    uncorrected line. Once accepted chips (or the writer's own edits) make the
    line match the corrected form, the continuation appears with no extra
    model call. Local primary/fix chips are never overwritten, AI fixes are
    never learned, and value-only fields, sensitive content, incognito and
    disabled apps are rejected.
  - **Editor:** after a 600 ms idle pause the focused tail (≤320 characters) is
    sent; AI fixes become bracket chips anchored above the affected spans, and
    the AI continuation ghost shows only when no local suggestion exists, no
    chip is pending and the editor matches the corrected text. `Tab` appends
    exactly the previewed suffix; typing or `Esc` clears it. `Ctrl+Shift+G`
    checks grammar and `Ctrl+Shift+T` checks typos explicitly.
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
  (**Avro**, or the sign-first positional **UniBijoy** / **UniBijoy Old**
  boards). When a word is finished with a space, the overlay offers a single
  **Tab to fix** key that replaces that word with its Bengali spelling —
  `tomar ` → তোমার, `dj` → কি under UniBijoy or UniBijoy Old.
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
│  └─ src-tauri/resources/ Pinned llama.cpp runtime
├─ windows-ime/           Legacy Windows TSF developer tooling (not bundled)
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

Installer output: `desktop/src-tauri/target/release/bundle/nsis/Lekhok_<version>_x64-setup.exe`.
It bundles the pinned x64 llama.cpp runtime and no TSF payload, installer hooks,
system keyboard layouts, or elevation step. The release executable is
`desktop/src-tauri/target/release/lekhok-desktop.exe`.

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

`core` covers the predictor (including learned prefix buckets), open dictionary
lexicon lookup/prefix completion/typo guards, bilingual ranking, transliteration,
the sign-first UniBijoy and historical UniBijoy Old composers, privacy gates,
caret-scoped grammar edits, disabled-app blocking and the forgotten-word profile
rule (213 tests with the AI feature plus two ignored live OpenCode catalogue
tests; 162 without default features). `desktop` covers the assist offer/apply
plans, ghost key bindings and continuation clamping, ghost punctuation/space
preview parity, local-first dictionary completion with AI suppression, editor
inline bracket correction chips, typo-first acceptance priority, typing
responsiveness and idle scheduling, offline dictionary pack loading/lookup,
online dictionary catalog download/verification, meaning shortcut
local/shared/Google/independent-meaning-AI fallback order, non-activating popup
show, direct Scintilla selection and foreground-PID-guarded capture,
click-through dictionary-group and phonetic rendering, loading-frame cancellation
and cached popup payload pull, read-only explicit meaning capture with automatic
writable gating retained, Google Translate web dictionary mock-HTTP POST-body
client parsing with Bengali phonetic slot, legacy credential cleanup, automatic
AI grammar/typo, metadata-only diagnostics, stable caret-popup keys and
read-only selection surfaces, DPAPI profile-cipher migration, encrypted backup
envelopes, conservative profile merge, OAuth/PKCE URL and loopback validation,
built-in Google OAuth client resolution/override binding and build-info presence
checks, backup settings whitelist/validation, Scintilla mid-line splitting,
OpenCode lane migration and shared-key handling, verified model-pack storage and
fail-closed runtime, host font sanitising, the prose PII guard, the caret-popup
whole-field/selection contracts, the metadata-only issue scrubber, stable
issue-ID migration, GitHub report/response/error parsing, deterministic
multi-device clocks/tombstone merge, portable-data exclusions and shared
folder/file verification (215 tests, plus five ignored local-model/live-release
probes). Web/npm tests cover settings search/layout, inline chips, typing
responsiveness, dictionary meaning, independent meaning AI selector/capture,
Google Translate web dictionary settings/loading/popup rendering, phase-2
backup/DPAPI contracts, phase-3 GitHub issue management (Fix/Report/Close popup,
Report Now/Sent status, GitHub issues list, token handling, removed
preview/consent flow), the phase-4 Sync/Backup pages, the cleaned Sync Advanced
controls with automatic built-in Google OAuth wiring and the open dictionary
pack builder/normalizers (107 tests). The
standalone caret-icon crate has 23 unit tests and a manually exercised Windows
native-window contract.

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
   network requests are update metadata checks against the public release
   repository (no user text; they can show a notice or install a
   SHA-256-verified update when Auto-update is on), and — only after you
   explicitly connect Google Drive, enable Auto-sync and keep the sync
   passphrase in memory — encrypted sync merges/uploads containing your learned
   profile and portable settings inside that Google account's shared
   `app.lekhok.desktop` folder. No plaintext learned data leaves the device.
   Issue reporting is explicit: only after you save a GitHub token and click
   **Report** / **Report Now** does Lekhok post one scrubbed metadata-only issue
   to the public `rjruet/compilot-release` tracker. Opening the Issues menu or
   clicking Refresh also fetches public GitHub issues. The token stays in
   Windows Credential Manager; no typed text, titles, URLs, paths or secrets are
   sent, and nothing is posted automatically.
2. Password fields, password managers, finance apps, card-like numbers and
   secret tokens are never suggested on and never learned.
3. The AI key is stored in Windows Credential Manager (desktop), is never
   written to the profile/config file, never logged, and never put in a URL.
4. AI is opt-in and off by default. Autocomplete and the ghost line use the local
   engine unless **Use AI for uncommon continuations** is switched on, and that
   switch states whether the line goes to a downloaded local model or to a cloud
   endpoint. A learned local suggestion stays primary; AI only adds a cycle
   alternate or fills the ghost when no local suggestion exists. Plain typing
   never reaches a model otherwise. The dictionary meaning shortcut is explicit:
   it checks the installed local open dictionary pack and synced shared cache
   first, then — only if enabled in Settings → Google Translate dictionary and
   not sensitive/blocked/incognito — sends the selected word/phrase in a POST
   body to Google's consumer web dictionary endpoint (`clients5.google.com`,
   no API key; experimental and off by default), and on a miss uses the separate
   **Meaning & translation AI** selector (`Off` default on fresh installs,
   `Local model pack` for the active local pack, or `Cloud endpoint (BYOK)`)
   independent of the ghost AI source; results are never stored or learned.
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

## Dedicated keyboard shortcut table (v0.1.36-preview)

Settings -> Keyboard shortcuts now provides a dedicated catalog workspace: a left category menu (All, Global/system, Ghost overlay, Compose overlay, Editor & Settings) and a searchable/filterable right data table. Every global shortcut (including formerly fixed Ctrl+Alt+K/P/F/A and Ctrl+Shift+Space/G/T), ghost-visible key, compose-overlay shortcut and editor/settings key can be reconfigured with a key recorder. The **Compose overlay** row **Accept selected compose chip** defaults to **Shift+Space**, has an enabled **Edit** button and updates the native hook binding on save; visible compose chips show numbers `1`-`4` and pressing plain `1`-`4` accepts the matching numbered chip regardless of the current highlight. Plain Space is reserved for the raw-preview commit and cannot be assigned, and no "none" binding is allowed. Conflicts with existing Lekhok shortcuts warn and require a persisted **Force override**; Force transfers the chord and unbinds the previous owner. Common application shortcuts warn; Windows-reserved combinations are always blocked. Other-app global hotkey collisions keep a fallback and explain local-only use. The ghost hook passes registered global chords through without hiding an offer. Caret-menu navigation keys remain fixed UI navigation.

## Ghost shortcut and embedded editor fixes (v0.1.37-preview)

- **OpenCode and UIA apps:** the visible ghost state is committed before the keyboard hook installs, so Tab/accept and the other ghost shortcuts no longer race hook startup.
- **WhatsApp desktop (WinUI/WebView2):** the focused edit inside the foreground app's child WebView2 window is resolved with strict ownership checks; no cross-page chat context or whole-page text is read.
- **Chrome contenteditables:** U+00A0 trailing spaces inserted by web editors are treated as word boundaries for phonetic/typo suggestions and learning.
- **Notepad++ / code editors:** lowercase hex commit/checksum hashes in earlier context no longer block local Tier 0 suggestions; current-line, AI and storage secret checks remain strict.
- **Canvas limitation:** Google Docs, Sheets and Slides canvas surfaces expose no UIA text/caret pattern and remain unsupported without prohibited OCR/screenshots/background capture or a permanent hook; Google Keep and the real Google Sheets web UI were not live-verified.

## Microsoft Word 2007 support and AI ghost fallback (v0.1.38-preview)

Microsoft Word 2007 renders its document body in a `_WwG` surface that exposes no UI Automation `TextPattern` or `ValuePattern`. When `winword` is foreground, the focused element is `_WwG`, and normal UIA finds no editable text, Lekhok uses a strictly isolated Word COM reader (`desktop/src-tauri/src/legacy_word.rs`). It attaches only to the already-running `Word.Application` on a dedicated `lekhok-legacy-word` worker thread, validates Word version `12.0`, `OpusApp` foreground handle/title match, non-read-only and unprotected state, and the main-text selection; reads bounded before/after text and `Window.GetPoint` caret geometry; and fails closed on any mismatch, timeout, or unsupported document. The same worker also serves a metadata-only caret-icon path (document/selection guard plus `GetPoint`, no text read), an explicit selection read for the caret menu and meaning shortcut, and a validated whole-field selection for the caret menu's explicit Apply. Ghost/icons never write Word; Apply only runs after re-reading and matching the pinned preview. It installs no hooks, captures no pixels, uses no OCR/network, and logs no text; all existing app/privacy/secret gates still apply. Other applications stay on the unchanged UIA path.

Live debug verification (Word 2007 12.0.4518.1014 32-bit, debug exe 29,713,920 bytes): in temporary documents (closed without saving; existing `Document1` hash unchanged on every run): automatic AI ghost after a local miss (`source=ai`, configured lane model with `gpt-6-luna` fallback, 512-token budget) + Tab accept grew the document 41→93 chars via `clipboard paste chars=52`; caret icon appeared on a writable document, hid while the document was protected, and reappeared after unprotect; `Ctrl+Shift+Space` opened the whole-field menu (`scope=field chars=45`) and Apply replaced the field via `clipboard paste chars=47`; selecting `beta` opened the selection menu (`scope=selection chars=4 selection=true`). A mid-line field read earlier captured `chars=15 after=8 exact=true` suffix text. Full Word 2007 matrix checks (stale dismissal, Esc dismissal with a visible ghost, Right/Alt+Right cycle, suffix acceptance, undo, selection Apply) remain pending as recorded in `gaps.md`. Google Docs/Sheets/Slides canvas surfaces remain unsupported under `docs/POLICY.md` §3.9; Google Keep/real Sheets UI was not live-verified.

## Caret-menu Apply path fixes (unreleased, 2026-12-31)

- **Reported error fixed:** whole-field caret-menu Apply in Notepad++ failed with `Could not apply: The field no longer exposes an editable value.` because the menu snapshot could fall back to a surface field with `exact=false`, and Apply then chose the UIA `ValuePattern` writer for a Scintilla editor. Field snapshots now carry an explicit writer path (`UiaText`, `ValuePattern`, `Scintilla { hwnd }`, `LegacyWord`, `Unknown`) from the reader that read them; whole-field Apply requires the same path on the re-read and dispatches accordingly.
- **Scintilla whole-field apply** re-reads and verifies the document before selecting all, types the replacement as Unicode, and verifies the document equals the preview afterwards. UIA Text, ValuePattern and legacy Word paths stay explicit; a fresh read that resolves a different path is refused as stale.
- **Copy-only fields:** writable fields with no safe writer path keep **Apply disabled** with `Copy only — this field can't be edited safely.` instead of failing after Run. Selection and empty-field Insert keep their existing paths (empty ValuePattern Insert uses `SetValue` with read-back).
- **Live check (Notepad++ 8.6.2, 2026-12-31):** a 157-character document previewed `Entire field · 157 → 164 chars`; Apply replaced it with exactly that text (status bar length 164, title modified), no error. Other field families and the full local gate are recorded in `docs/implementation-status.md` / `tested_checklist.md`; no compatibility row becomes **Verified**.
- **Terminals stay read-only:** Windows Terminal's `TermControl` exposes a UIA TextPattern that claims `IsReadOnly=False`; the menu previously treated it as a whole-field editable target (`scope=field chars=520`). Terminal apps and window classes (Windows Terminal, conhost/OpenConsole, WezTerm, mintty, Alacritty, PuTTY, kitty) are now classified read-only, so ghost/AI auto runs, whole-field menus and Apply are disabled; a selection opens Copy-only selection actions and no selection shows the read-only notice.
- **WebView2/WhatsApp composer fix + live Gmail/Chrome/WhatsApp checks (2026-12-31):** WinUI WebView2 hosts report only a composition Pane as focused while the composer Edit lives in the direct `msedgewebview2.exe` child. Whole-field Apply now uses `ApplyPath::ValuePattern` for those readers and `set_value_pattern_field()` resolves the validated WebView2 child, falling back to verified select-all + paste/type (ValuePattern read-back poll, 1.2 s) when the provider's `SetValue` does not stick. Live: Gmail Compose Subject 58→61 and Body 66→88 exact (draft discarded, nothing sent); Chrome final-build textarea whole 60→75, selection 75→73 and contenteditable 76→90 exact; WhatsApp Desktop composer 18→19 exact (`Hello, how are you?`) with the keyboard flow (Ctrl+Shift+Space → Enter → Enter), original draft restored. Mouse-click Run/Copy/Apply now works too: the caret-menu panel re-asserts `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, clears `WS_EX_APPWINDOW`, raises with `SW_SHOWNOACTIVATE` + `HWND_TOPMOST` without activation, and hides via `ShowWindow(SW_HIDE)`; the live WhatsApp mouse-click flow applied 18→19 chars exactly with foreground staying on WhatsApp, the keyboard flow re-passed, and a Notepad++ mouse-click smoke passed (70→73 exact). IntelliJ was skipped per its saved `disabledApps` opt-out, modern Word is not installed, and no compatibility row is **Verified**.
- **Live matrix (2026-12-31, Windows 11, final debug exe 29,704,192 bytes, OpenCode Go `deepseek-v4.1-flash-fast`, scratch documents/pages only):** Notepad++ 8.6.2 70→84 exact; Windows 11 Notepad 68→73 exact (undo restored); Word 2007 66→86 exact; Win32 EDIT ValuePattern 75→77 exact and empty-field clipboard Insert 59 exact; WinForms RichTextBox Copy-only (Apply disabled, Copy matches preview); Edge textarea whole 60→77, selection 77→75 and contenteditable 76→79 exact; Edge canvas read-only notice; Windows Terminal no-selection read-only notice and 4157-char selection Copy-only (254-char preview copied exactly, Apply disabled); earlier Chrome (same Apply code) textarea/selection/contenteditable passed. Gmail live (no test account), WhatsApp composer (logged out at QR screen) and IntelliJ (opted out in saved settings) remain untested; no compatibility row becomes **Verified**.

## Correction-aware fast AI suggestions (unreleased, 2026-12-31)

- **One correction-aware AI request:** the automatic OS ghost now uses `AiAction::Assist` for cloud and local models instead of a `Continue` ghost plus a separate automatic `Grammar` proofread. The instruction fixes only clear spelling, grammar and punctuation errors (keeping names, numbers, URLs and mixed Bengali/English words) and then continues; `Assist` honours the supplied ghost instruction verbatim in both cloud and local prompt builders, with the Qwen3 `/no_think` suffix still at the end of the user turn. `Continue` remains for explicit callers.
- **Fixes first, continuation from corrected text:** `core::ai::split_assist` splits the answer into single-token same-script edits (at most four, each at most 40 characters; rewrite, token-split and all-token-rewrite guards) and a continuation. The OS worker shows AI-only fix chips (local fixes stay primary; overlapping AI spans dropped) and caches the continuation under the corrected line's fingerprint — it paints once the accepted chips or the writer's own edits make the line match, never on the uncorrected line. The editor calls the new `inline_ai_assist` command on the focused tail (≤320 characters), aligns chips at full-editor positions and previews the AI continuation ghost only when no local suggestion exists, no chip is pending and the editor matches the corrected text; `Tab` appends exactly the previewed suffix.
- **Speed:** one automatic AI request per pause (the legacy standalone `maybe_proofread` lane is no longer scheduled; explicit `Ctrl+Shift+G/T` and caret-menu proofread keep using `Grammar`). Local packs size their output budget to the echoed corrected line (`ghost_token_budget`, `proofread_token_budget`); cloud requests keep the 512-token ceiling because reasoning models exhausted the smaller budget with empty `TokenLimit` answers in a live check. Editor AI idle 1800 → 600 ms; local warm idle gates 350/600/1500 → 250/400/900 ms (cold gate stays 1600 ms); legacy proofread idle 650 → 350 ms and min interval 1200 → 600 ms.
- **Parallel AI stays opt-in and cannot interrupt typing:** **Run AI corrections beside local fixes** (default off) runs the combined pass beside visible local fixes on background threads; typing cancels and stale-drops results, and local fixes remain primary.
- **Accept rewrite hardening:** accepting a replacement that starts earlier in the line deletes in verified 3-key chunks (UIA-confirmed before inserting) instead of one rapid Backspace burst, and the assist loop skips intermediate text while the accept is in flight. Windows 11 Notepad still drops part of synthetic Backspace bursts (host quirk); Notepad++ 8.6.2 applied the full correction exactly.
- **Live BYOK check (2026-12-31, OpenCode Go `deepseek-v4.1-flash-fast`, debug build):** with the 512-token ceiling, `AI done ok=true` at `first_token=1108–1217 ms`/`total=1167–1273 ms` in steady runs (one cold run `6093/6117 ms`); Notepad showed `[ Their → They're ] AI FIX` above `Their going to the park`. Accepting in Notepad++ 8.6.2 rewrote the line exactly to `They're going to the park` (line lengths 23→20→17→14→11→8→5→3 then 25), and the next automatic request (base 25 chars) completed `ok=true first_token=1346 ms total=1356 ms`, offering the closing period from the corrected text. One automatic AI request per pause (the client sends no second request).
- **Not verified:** local gate — core 222 passed / 2 ignored, desktop 248 passed / 5 ignored, npm build + 121 tests. No live local-model request was measured (no local pack is installed); the full-window editor AI ghost was not live-checked; accepting an AI fix in Windows 11 Notepad remained unreliable due to its synthetic Backspace handling; no compatibility row becomes Verified. See `docs/implementation-status.md` (2026-12-31) and `tested_checklist.md`.

## Instant busy dots, proofread and parallel corrections (v0.1.39-preview)

- **Busy indicator:** the caret AI icon starts logical busy at AI request start (`0 ms`) for automatic ghost, automatic grammar/typo proofread and explicit actions. It morphs smoothly between the sparkle and three busy dots over `100 ms`, holds a `180 ms` minimum dwell so fast cancellations do not flash, keeps consecutive/overlapping requests continuous, and keeps the `90 ms` steady timer. The icon remains non-activating and nothing runs on the keyboard hook path.
- **Proofread lane:** automatic proofread shows the same busy indicator with guaranteed slot cleanup, shares the ghost model/fallback chain, and uses a bounded streaming cancellable request (`512` tokens, `5 s`) that stops when the focused text/suffix/app/target changes. The editor inline grammar path uses the same helper.
- **Window-context stability:** automatic ghost/proofread exclude volatile visible-window text, so background page repaints no longer cancel in-flight AI, clear an AI offer, poison memo/stale keys or shorten the AI idle timer. Opt-in window context stays reference text for explicit caret-menu actions and the Settings preview.
- **Parallel proofread option:** **Run AI grammar and typo checks beside local fixes** (default off, backup/restore supported) lets automatic proofread run while local fixes are visible. Local fixes remain primary and overlapping AI spans are dropped in both the external ghost overlay and editor inline chips; default local-first behaviour is unchanged.
- **Live debug smoke (Notepad):** bounded proofread requests completed in `1009 ms` and `1127 ms` with `AI busy on/off`, cancellation on edit, proofread alongside visible local fixes, and a ghost completing `AI done ok=true first_token=Some(1394) total=1399ms` while `window context changed; active suggestion kept` repeated. Visual confirmation of the morph/dwell and non-overlapping AI chips in named apps remains pending; no workflow is **Verified**.