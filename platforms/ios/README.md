# iOS keyboard extension — scaffold

Not built on Windows. The extension is local-only: `RequestsOpenAccess` is
false, there is no network client, no cross-app context, and no microphone.

Build prerequisites:

1. Create an Xcode keyboard-extension target with this `Info.plist` and
   `KeyboardViewController.swift`.
2. Build `lekhok-core` for `aarch64-apple-ios` and link it into the extension.
3. Replace the placeholder candidate action with the shared-core result.
4. Add an App Group only for the profile, never for cross-app text.

Gate: Messages, Mail, Safari, Notes, WhatsApp; secure fields use the system
keyboard; memory ceiling per device class; packet capture plus entitlement audit
proves no network; App Store privacy manifest. Local models must use the shared
`core/catalog/local-models.json` source and verified host-app/file import
contract in `platforms/README.md`; keyboard extension downloads stay off. Until
then this is **scaffold only**.
