# macOS InputMethodKit shell — scaffold

Not built on Windows. The Swift controller and `Info.plist` show the intended
shape: a background-only input method, Avro/UniBijoy buffer, and a single
`LekhokCoreBridge` seam.

Build prerequisites:

1. Build `lekhok-core` as a static library for `aarch64-apple-darwin` and
   `x86_64-apple-darwin`.
2. Generate UniFFI Swift bindings from `core-ffi` and replace
   `CoreBridgePlaceholder`.
3. Create an Xcode app target, embed `LekhokInputController.swift`, and set
   `InputMethodServerControllerClass`.
4. Sign, notarize, install under `/Library/Input Methods`, then log out/in.

Gate: XCTest UI matrix in Mail, Notes, Safari/Chrome, Slack, VS Code; permission
denied path; notarization on a clean machine; identical predictions to Windows.
Local models must use the shared `core/catalog/local-models.json` source and
verified import contract in `platforms/README.md`; the input method process
stays network-free. Until then this is **scaffold only**.
