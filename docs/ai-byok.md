# Optional AI with your own key (BYOK)

Lekhok's typing engine never calls a server. The AI panel is a separate tool for
**explicit actions on selected text**: rewrite, expand, shorten, grammar, translate
English→Bengali or Bengali→English, or a custom instruction. The opt-in Write-anywhere
assist can also refine the focused text after a short idle pause.

It is **off by default**. Nothing is sent until you enable it, configure an
endpoint, and press **Run on selection**.

## Supported endpoint formats

| `format` | Base URL example | Request path | Auth header |
|---|---|---|---|
| `openai_compatible` (default) | `https://opencode.ai/inference/openai/v1` (Zen) | `{base}/chat/completions` | `Authorization: Bearer <key>` |
| `openai_compatible` | `https://opencode.ai/inference/go/openai/v1` (Go) | `{base}/chat/completions` | `Authorization: Bearer <key>` |
| `openai_compatible` | `https://openrouter.ai/api/v1` | `{base}/chat/completions` | `Authorization: Bearer <key>` |
| `openai_compatible` | `https://api.openai.com/v1` | `{base}/chat/completions` | `Authorization: Bearer <key>` |
| `openai_compatible` | `https://api.groq.com/openai/v1` | `{base}/chat/completions` | `Authorization: Bearer <key>` |
| `openai_compatible` | `http://localhost:11434/v1` (Ollama) | `{base}/chat/completions` | optional / dummy |
| `openai_compatible` | `http://localhost:1234/v1` (LM Studio) | `{base}/chat/completions` | optional / dummy |
| `openai_compatible` | `http://192.168.x.x:8080/v1` (private LAN server) | `{base}/chat/completions` | optional; omitted when blank |
| `anthropic` | `https://api.anthropic.com/v1` | `{base}/messages` | `x-api-key` + `anthropic-version` |
| `google` | `https://generativelanguage.googleapis.com/v1beta` | `{base}/models/{model}:generateContent` | `x-goog-api-key` |

Base URLs without a trailing `/v1` are normalized. Plain `http://` is accepted
**only** for loopback hosts (`localhost`, loopback IP) or RFC1918 private LAN
IPv4 addresses (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`). LAN HTTP is
unencrypted and should be used only on a trusted network; public endpoints
require `https://`.

The UI has one **OpenCode** provider with **Zen** and **Go** lanes. Both lanes
keep independent base URLs and model ids but share one Console API key. Other
presets remain OpenRouter, OpenAI, Anthropic, Google, Groq, DeepSeek, Ollama,
LM Studio and llama.cpp; click **Custom** right after DeepSeek (or choose it in
the dropdown) for a separate custom/local-server endpoint without changing the
active local model pack.

OpenCode model discovery uses:

- Zen: `https://opencode.ai/inference/v1/models`
- Go: `https://opencode.ai/inference/go/v1/models`

The public catalogues are readable without a key. A key narrows the list to the
workspace's available models. Inference always requires a key. Go requests also
carry a stable `x-opencode-session` header and an identifiable `User-Agent`.

## Configuring

Desktop → **AI actions** card:

1. Pick **OpenCode** and choose the active **Zen** or **Go** lane, or pick another
   preset/Custom and its API format.
2. For OpenCode, enter each lane's base URL and model id independently. For other
   providers, enter the shared base URL and model fields.
3. Paste the key into the password field and press **Save config**.
4. Set a monthly request budget if you want a hard stop (0 = unlimited).
5. Tick **Enable AI actions**.
6. Select text in the editor, choose an action, press **Run on selection**.
7. To use assist outside the editor, enable **Write anywhere** and its AI toggle.

**Test** performs a tiny rewrite request against the configured endpoint shown
in this card (including **Custom**, even when the editor's Run-with selector
stays on a local pack) so you can verify URL, model and key without using the
editor. **Remove key** deletes it from the credential store.

## Where the key lives

- Windows Credential Manager, service `app.lekhok.desktop`, account
  `opencode-api-key` for the shared OpenCode key (Rust `keyring` crate,
  `windows-native` backend). The legacy `ai-api-key` entry is copied before it is
  removed.
- Development fallback: the `LEKHOK_AI_KEY` environment variable, read only when
  the credential store has no entry.
- `ai-config.json` (app data dir) stores **no key** — only schema-2 provider/lane
  settings, token/temperature limits, timeout, budget and a masked hint
  (`abcd…wxyz`) plus `key_present`.

The key is read at the moment of a request. It is never:

- written to the profile, config, logs or crash output;
- put in a URL or query string (Google uses `x-goog-api-key`, not `?key=`);
- returned to the frontend — `ai_get_config` returns `key_hint`, never the key;
- included in error messages — upstream bodies are truncated and the key string
  is replaced with `[redacted]`.

## Guardrails

- **Explicit action or opt-in assist.** AI actions run from the AI card. The
  Write-anywhere assist is off by default, starts only after a short idle pause,
  and never calls a model on each keystroke or on an accepted suggestion.
- **Bounded text.** The request carries either the selected text or the focused
  text plus read-only surrounding context, capped at 8,000 characters total;
  responses are capped at 20,000 characters.
- **Secret refusal.** Text and surrounding context are checked for card-number
  and token-like content before any request is prepared.
- **Budget.** `monthly_request_limit` is a rolling 30-day counter persisted with
  the config; the request is validated first, then the counter is incremented
  before the network call. A rejected request does not spend budget.
- **Review before replace.** Output appears in a panel with **Replace selection**
  and **Copy**; nothing is inserted automatically.
- **No streaming, no tools, no system prompt exfiltration.** A short fixed
  instruction per action is sent along with your text.

## Failure messages you may see

| Error | Meaning |
|---|---|
| `Disabled` | Enable AI actions first |
| `MissingKey` | No key in Credential Manager / env |
| `MissingModel` | Model id is empty |
| `BudgetExceeded` | Rolling request budget reached |
| `SensitiveContent` | Selected text looks like a secret |
| `InvalidConfig` | Bad URL (e.g. remote `http://`) or endpoint shape |
| `Http` | DNS/TLS/timeout/status failure, sanitized |
| `Upstream` | Provider returned an error body, truncated and redacted |
| `Parse` | Response shape did not match the selected format |

## Live endpoint evidence

On 2026-11-24, the real public catalogues returned HTTP 200: Zen exposed 108
models and Go exposed 37. Both core discovery tests passed. Authenticated
Zen/Go rewrite inference remains **unverified** until a user enters a real
Console key in the desktop UI; no key is stored in the repository or test logs.

## Verified local model packs

Settings → **Verified local model packs** mirrors the Android deployment flow on
Windows:

1. Build a `.lekhokmodel` ZIP with `scripts/build-model-pack.ps1` from an
   open-source GGUF. The archive contains exactly `manifest.json` and `model.bin`.
2. Install it through the desktop file picker.
3. Lekhok verifies schema 1, id/version, exact byte size, SHA-256, minimum RAM,
   languages and capabilities before copying it into app data.
4. Select one active pack. The bundled x64 llama.cpp runtime loads it only for an
   explicit action and unloads after an idle period.
5. Choose **Verified local pack** as the AI source. No network request is made.

Packs are user-supplied and **unsigned**. Publisher signatures, a quality corpus,
peak-RSS/battery gates and Windows ARM64 remain future work.

## Ollama / LM Studio example

```
format:  openai_compatible
base URL: http://localhost:11434/v1     (Ollama)
model:   qwen2.5:7b                     (any model you have pulled)
key:     ollama                         (any non-empty string, or leave empty)
```

The AI card accepts an empty key for OpenAI-compatible endpoints on loopback or
a private LAN address; an optional key is still sent as `Authorization: Bearer`.
Public endpoints still require HTTPS and their key. Typing never calls an
endpoint; only configured explicit actions or opt-in AI passes do.

## Android

The Android IME has **no AI and no network permission** in this release. If AI is
added later it must follow the same rules: BYOK, explicit action, encrypted
storage (Android Keystore), and never in the suggestion path.
