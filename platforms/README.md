# Platform shells (Phases 6–7)

These are **scaffolds**, not shipped shells. They exist so the cross-platform
contract is explicit and so a macOS/Linux/iOS build can start without inventing
a second prediction engine.

Rules:

- Every shell calls the same Rust core. No shell owns a second predictor.
- The input path is native: InputMethodKit on macOS, IBus on Linux, a keyboard
  extension on iOS. A webview never sees keystrokes.
- iOS is local-only: `RequestsOpenAccess` is off, no network, no cross-app
  context, no microphone.
- A shell is not "complete" until it builds on its own SDK, passes the
  platform conformance corpus, and is recorded in `tested_checklist.md`.

Current state:

| Shell | Source | Build status | Gate |
|---|---|---|---|
| macOS InputMethodKit | `platforms/macos/` | Not built (no macOS SDK on this machine) | XCTest UI matrix, notarization |
| Linux IBus | `platforms/linux/` | Not built (no IBus dev package on this machine) | X11 + Wayland integration |
| iOS keyboard extension | `platforms/ios/` | Not built (no Xcode on this machine) | device matrix, no-network proof |

## Shared local-model source contract

All shells consume `core/catalog/local-models.json` (via the Rust core or the
Gradle-bundled asset) for local-model IDs, source URLs, exact bytes/SHA-256,
licenses, RAM tiers and prompt templates. Every platform uses the same pinned
GGUF source artifacts; none invents a private model list.

- Desktop downloads directly with the resumable verified transport and imports
  `.lekhokmodel` packs.
- Android has no `INTERNET` permission: it opens the same catalog URL in the
  external browser for the user to download, then imports the GGUF or a
  `.lekhokmodel` pack and verifies exact size/SHA-256 against the shared catalog
  before use.
- Future macOS/Linux shells use the same catalog and verified download/import
  contract in their host/UI process where policy allows network; keyboard/IME
  processes stay network-free.
- iOS keyboard extensions stay no-network (`RequestsOpenAccess` off) and only
  import verified catalog-matching artifacts through the host app/files.
