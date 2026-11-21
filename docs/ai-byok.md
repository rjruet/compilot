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
| `openai_compatible` (default) | `https://opencode.ai/zen/v1` | `{base}/chat/completions` | `Authorization: Bearer <key>` |
| `openai_compatible` | `https://openrouter.ai/api/v1` | `{base}/chat/completions` | `Authorization: Bearer <key>` |
| `openai_compatible` | `https://api.openai.com/v1` | `{base}/chat/completions` | `Authorization: Bearer <key>` |
| `openai_compatible` | `https://api.groq.com/openai/v1` | `{base}/chat/completions` | `Authorization: Bearer <key>` |
| `openai_compatible` | `http://localhost:11434/v1` (Ollama) | `{base}/chat/completions` | optional / dummy |
| `openai_compatible` | `http://localhost:1234/v1` (LM Studio) | `{base}/chat/completions` | optional / dummy |
| `anthropic` | `https://api.anthropic.com/v1` | `{base}/messages` | `x-api-key` + `anthropic-version` |
| `google` | `https://generativelanguage.googleapis.com/v1beta` | `{base}/models/{model}:generateContent` | `x-goog-api-key` |

Base URLs without a trailing `/v1` are normalized. Plain `http://` is accepted
**only** for loopback hosts (`localhost`, `127.0.0.1`) so local models work while
remote keys are never sent in cleartext.

The UI has presets for OpenCode Zen, OpenRouter, OpenAI, Anthropic, Google,
Ollama and LM Studio; choose **Custom** for anything else. The model id is
provider-specific — copy it from the provider's model list.

## Configuring

Desktop → **AI actions** card:

1. Pick a preset (or Custom) and the API format.
2. Enter base URL and model id.
3. Paste the key into the password field and press **Save config**.
4. Set a monthly request budget if you want a hard stop (0 = unlimited).
5. Tick **Enable AI actions**.
6. Select text in the editor, choose an action, press **Run on selection**.
7. To use assist outside the editor, enable **Write anywhere** and its AI toggle.

**Test** performs a tiny rewrite request so you can verify URL, model and key
without using the editor. **Remove key** deletes it from the credential store.

## Where the key lives

- Windows Credential Manager, service `app.lekhok.desktop`, account `ai-api-key`
  (Rust `keyring` crate, `windows-native` backend).
- Development fallback: the `LEKHOK_AI_KEY` environment variable, read only when
  the credential store has no entry.
- `ai-config.json` (app data dir) stores **no key** — only enabled flag, format,
  base URL, model, token/temperature limits, timeout, budget and a masked hint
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

## Ollama / LM Studio example

```
format:  openai_compatible
base URL: http://localhost:11434/v1     (Ollama)
model:   qwen2.5:7b                     (any model you have pulled)
key:     ollama                         (any non-empty string, or leave empty)
```

The AI card requires a key only for remote endpoints; local ones are allowed
with an empty key. Everything then stays on the machine — the only outbound
call this product can make is to an endpoint you configured yourself.

## Android

The Android IME has **no AI and no network permission** in this release. If AI is
added later it must follow the same rules: BYOK, explicit action, encrypted
storage (Android Keystore), and never in the suggestion path.
