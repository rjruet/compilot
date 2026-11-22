# Moving Android onto the Rust core

**Status: Phase 1 one-core.** The IME loads `lekhok-core` through UniFFI
(`core-ffi/`); `BilingualEngine.kt` is a facade with a lazy `LekhokEngine`.
The duplicate Kotlin predictor has been removed. If the native library cannot
load, suggestions are disabled and typing continues; there is no second set of
prediction results. The Rust profile lives at
`filesDir/lekhok-profile.json`; old `SharedPreferences` data is not migrated yet.

The design notes below remain as the reference for the remaining work (profile
migration, instrumentation parity tests, release hardening).

## Target shape

```
LekhokImeService.kt
        │  calls
        ▼
BilingualEngine.kt  ──►  com.lekhok.core.NativeEngine (UniFFI-generated)
                                   │
                                   ▼
                        liblekhok_core.so (Rust)
                        predict / observe / forget / setPreferences
```

The Kotlin class keeps only Android concerns: `InputConnection` handling,
privacy classification from `EditorInfo`, suggestion bar rendering. All
prediction, script filtering, spelling and learning move to Rust.

## Why UniFFI

- Generates Kotlin bindings from the Rust API, so types stay in sync.
- Handles strings and lists without hand-written `JNIEnv` plumbing.
- The same `.udl`/proc-macro can serve macOS later; a C ABI is also possible if a
  shell is not Kotlin/Swift.

## API to expose

Keep it small and synchronous (fast, no I/O):

```rust
// core/src/ffi.rs (new)
pub struct PredictionRequest {
    pub text_before: String,
    pub field: FieldKind,        // Normal/Password/Email/Url/Number
    pub app_id: Option<String>,
    pub limit: u32,
}

pub struct PredictionResult {
    pub suggestions: Vec<PredictionItem>, // text + replace_chars + kind
    pub blocked: Option<BlockReason>,
    pub latency_ms: u64,
}

impl Engine {
    pub fn predict_ffi(&mut self, req: PredictionRequest) -> PredictionResult;
    pub fn observe_ffi(&mut self, text: String);   // caller must already gate
    pub fn forget_ffi(&mut self, word: String);
    pub fn save_ffi(&self, path: String) -> Result<(), String>;
    pub fn load_ffi(path: String) -> Result<Engine, String>;
    pub fn stats_ffi(&self) -> StatsSnapshot;
}
```

`observe_ffi` must still refuse sensitive content on the Rust side
(`PrivacyPolicy::contains_secret`), not only in Kotlin.

## Build steps

1. **Add the FFI module and UniFFI dependency**

   ```toml
   # core/Cargo.toml
   [lib]
   crate-type = ["cdylib", "rlib"]

   [dependencies]
   uniffi = { version = "0.29", features = ["cli"] }
   ```

   Generate bindings in `build.rs` or with `uniffi-bindgen`.

2. **Android targets**

   ```bash
   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
   cargo install cargo-ndk
   ```

3. **Build the shared libraries**

   ```bash
   cd core
   cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
     -o ../android/app/src/main/jniLibs build --release
   ```

   The IME is minSdk 26, which matches the Rust std Android baseline.

4. **Kotlin bindings**

   ```bash
   cargo run --bin uniffi-bindgen -- generate \
     --library target/aarch64-linux-android/release/liblekhok_core.so \
     --language kotlin --out-dir ../android/app/src/main/java
   ```

5. **Gradle**: nothing to add for a plain `jniLibs` layout. Keep the APK free of
   runtime dependencies; UniFFI's Kotlin output has no third-party deps (the JNA
   backend is the exception — use the default JNI backend).

6. **Swap the engine**

   ```kotlin
   class BilingualEngine(context: Context) {
       private val native = NativeEngine.load(profilePath(context))
       fun suggest(textBefore: String, limit: Int = 3): List<Suggestion> =
           native.predict(textBefore, fieldKind, limit).map { it.toSuggestion() }
       fun observe(text: String) = native.observe(text)
       fun flush() = native.save()
   }
   ```

   Keep the existing JSON migration once: on first launch, import the old
   `SharedPreferences` maps through `observe`, then delete the keys.

## Profile on Android

- Rust can own a file, e.g. `context.filesDir/lekhok-profile.json`.
- Call `save_ffi` on `onFinishInput` and every N observations; writes are small
  (bounded maps) and can run on a background thread.
- Never put the profile in external storage. No backup rules unless the user
  explicitly exports it (v2 profile backup).

## Privacy requirements for the bridge

1. Field classification stays in Kotlin (only it knows `EditorInfo`), but Rust
   must independently re-check text for secrets before learning or predicting.
2. No network code is linked into the Android build. `ai.rs` is `cfg`-gated out or
   simply unused; the IME manifest has no `INTERNET`.
3. The bridge must never log typed text. Log only latency and counts, and only
   behind a debug build flag.
4. Failure isolation: if the native library fails to load, the IME falls back to
   a plain keyboard with suggestions disabled — never a crash loop.

## Test plan

- Rust unit tests already cover completion, next-word, phrase, spellfix and
  script separation (38 tests).
- Add FFI round-trip tests (Rust side) for the request/result types.
- On device: type the same corpus in English and Bengali, compare suggestions
  with the desktop app; check latency with `adb shell dumpsys gfxinfo` or simple
  `System.nanoTime()` instrumentation around `predict`.
- Verify the password/email/URL gates after the swap and that no profile file is
  written for those fields.
