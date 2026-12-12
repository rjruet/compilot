# Assistant privacy and source matrix

**Status:** A0 draft for the assistant workstream.
**Rule:** context is explicit, local, and request-scoped unless the user deliberately saves it.

## 1. Allowed context sources

| Source | Android | Windows | Default | Retention |
|---|---|---|---|---|
| Active text field | IME `InputConnection` | UIA / TSF / focused control | On | Memory only for the request |
| Selected text | `ACTION_PROCESS_TEXT` | UIA selection or explicit copy | On when the user invokes | Memory only |
| Shared message | `ACTION_SEND` `text/plain` | Clipboard or explicit paste | On when shared | Memory only |
| Explicit paste | Clipboard read on user action | Clipboard read on user action | On when invoked | Memory only |
| Remembered phrase | Local user dictionary | Local user dictionary | Only after **Remember this phrase** | Persisted, encrypted |
| Notification preview | `NotificationListenerService`; selected apps only | Not in v1 | Off | Memory only for the reply |
| Other apps’ messages | Not allowed in v1 | Not allowed in v1 | Off | Never |
| Background screen capture | Not allowed | Not in v1 | Off | Never |
| Keystrokes from another keyboard | Not possible | Not possible | Never | Never |

## 2. Retention

### Memory only

- Current field text and suffix
- Selected text
- Shared incoming message
- Clipboard text
- Reply/draft prompt
- Model input and output buffers

These are cleared when the request finishes. They are not written to the profile, logs, crash reports, or analytics.

### Persisted locally

- User dictionary and **Remember this phrase** entries
- Style preferences (per app, language, tone)
- Feedback signals (accept, reject, undo, edit)
- Per-app enable/disable and privacy settings

Persisted data is encrypted at rest, exportable, and deletable.

## 3. Controls

- **Pause learning** — stop updating style and feedback until resumed.
- **Private mode** — no context capture beyond the active request; no learning.
- **Clear personalization** — delete dictionary, remembered phrases, style profile, and feedback.
- **Per-app control** — the installed desktop preview enables every eligible app
  by default, with a master switch and a per-app opt-out. The explicit
  allow-list mode remains available. Sensitive apps and fields are always
  blocked.
- **Sensitive fields** — password, PIN, OTP, card, finance, and private semantic roles are blocked.
- **Visible indicator** — show when context is attached to a request.
- **No auto-send / no silent replace** — preview, approve, then insert, replace, or copy.

## 4. Android permissions

| Permission / mechanism | Why | User-visible? |
|---|---|---|
| `BIND_INPUT_METHOD` | Keyboard service | Yes, keyboard settings |
| `ACTION_PROCESS_TEXT` | Selected-text assistant | Yes, text selection menu |
| `ACTION_SEND` `text/plain` | Share an incoming message | Yes, share sheet |
| `SYSTEM_ALERT_WINDOW` | Optional floating button when another keyboard is active | Yes, special access screen |
| `POST_NOTIFICATIONS` + `NotificationListenerService` | Optional notification previews, later release | Yes, notification access |

The keyboard itself declares **no `INTERNET`** permission.

## 5. Windows sources

- **TSF** for supported editors; UIA overlay fallback.
- **Global shortcut** `Ctrl+Alt+A` opens the assistant panel for selected or
  pasted text.
- **Clipboard** only on explicit action.
- No background reading of unfocused windows.
- No screen OCR in v1.

## 6. Threat model

| Risk | Mitigation |
|---|---|
| Keylogger perception | No global keyboard hook; explicit selection/share/paste; visible indicator |
| Third-party message retention | Incoming text is memory-only; never used for training |
| Secret leakage | Field-role classifier + token/card detection before any model or storage |
| Overlay abuse | Optional permission; no silent clickjacking; hide over sensitive screens |
| Model supply chain | Signed manifest + SHA-256 before load; no unsigned packs |
| Cloud exfiltration | No network in keyboard; local model only in v1 |
| Feedback poisoning | Bounded rewards; exploration cap; offline replay; reset |
| Crash dumps containing text | Disable text-bearing crash payloads; redact logs |

## 7. Model pack rules

- The keyboard package stays free of `INTERNET`.
- A model pack is data, not executable code.
- The manifest carries id, version, SHA-256, byte size, minimum RAM, languages,
  and capabilities.
- `ModelPackVerifier` checks the file exists, size matches, SHA-256 matches,
  id/version are non-empty, and `minRamMb` is positive.
- A pack that fails verification is not loaded; the keyboard falls back to
  Tier 0/compact behavior.
- Signature verification is a release gate for third-party packs; the current
  slice verifies size/hash and leaves signed-manifest verification pending.

## 8. Verification

Run:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/check-android-privacy.ps1
```

It fails if the Android manifest gains `INTERNET`, `ACCESS_NETWORK_STATE`,
`ACCESS_WIFI_STATE`, or `usesCleartextTraffic="true"`.

The Android unit suite covers:

- `AssistIntentParser` (4 tests)
- `ModelPackVerifier` (4 tests)
- `LocalPersonalization` (4 tests)

Device tests for selection/share, the floating button, overlay denial, battery,
and notification previews remain pending.

## 9. Out of scope for v1

- Reading Gboard’s keystrokes
- Reading arbitrary app databases
- Background screen capture
- Training on incoming messages
- Automatic sending
- Silent replacement
- Cloud inference without an explicit, separate opt-in
