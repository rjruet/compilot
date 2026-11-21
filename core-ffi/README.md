# core-ffi: UniFFI bridge for the Lekhok core

Phase 1 of the competitive plan. This crate exposes a small synchronous API for
shells that are not Rust, starting with Android.

The surface is intentionally narrow. All privacy, script ranking and learning
policy stays inside `Engine`, so a shell cannot bypass the gate by calling FFI
directly.

## API

```text
LekhokEngine(profilePath: String?)
  predict(FfiRequest) -> FfiPrediction
  observe(text: String)                 # learn without writing the profile
  accept(text, kind, replaceChars, firstWordOnly)
  fixWord(word) -> String?
  reviewLine(text, context) -> String?
  forget(word)
  setAppEnabled(appId, enabled)
  isAppDisabled(appId) -> Boolean
  setLanguage("auto"|"english"|"bengali")
  setSuggestionsShown(1..5)
  stats() -> FfiStats
  save() -> Result<Unit, FfiError>
```

`FfiRequest.fieldKind` is one of `normal`, `password`, `email`, `url`, `search`,
`chat`, `code`, `number`. The core re-checks the field and the text for secrets;
the shell's own gate is defence in depth, not the only gate.

`observe` deliberately does **not** save. The IME flushes every few observations
and on input finish, so a committed word never blocks the UI thread on disk I/O.

## Building the Android library

Prerequisites (already on the development machine): Android NDK, Rust Android
targets, `cargo-ndk`, JDK 21.

```powershell
# from the repository root
powershell -ExecutionPolicy Bypass -File scripts/build-android-core.ps1
```

The script regenerates the Kotlin bindings, copies them to
`android/app/src/main/java/com/lekhok/core/`, and writes the three ABIs to
`android/app/src/main/jniLibs/`.

Manual equivalent:

```powershell
cd core-ffi
cargo build --release
cargo run --release --features cli --bin uniffi-bindgen -- generate `
  --library target/release/lekhok_core_ffi.dll `
  --language kotlin --out-dir target/generated/kotlin
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 `
  -o ../android/app/src/main/jniLibs build --release
```

## Android runtime

- The generated Kotlin uses **JNA** (`net.java.dev.jna:jna:5.17.0@aar`). That is
  a local-only dependency; the IME still declares no `INTERNET` permission.
- `EngineFacade.kt` owns a `LekhokEngine` and falls back to the old Kotlin
  implementation if the library cannot load. A prediction or save failure falls
  back for that call and never crashes the input service.
- The Rust profile lives at `filesDir/lekhok-profile.json`.
- **Migration not done yet:** old `SharedPreferences` maps are not imported.
  A fresh native profile still gets the seed corpus, but previous learned words
  are not carried over. Add the one-time migration before a release.

## Why the AI feature is gated

`lekhok-core` has `default = ["ai"]`; the FFI crate depends on
`default-features = false`, so the mobile `.so` contains no `ureq`/TLS stack.
Desktop keeps the AI layer through default features.

## Tests

- `cargo test --manifest-path core-ffi/Cargo.toml` covers prediction, password
  blocking, app switches, learning, punctuation, determinism and language
  selection through the FFI types.
- `cargo test --manifest-path core/Cargo.toml --no-default-features` proves the
  mobile core builds without the network layer.
- Android instrumentation parity tests are the next Phase 1 step (a golden
  request file shared by both engines).
