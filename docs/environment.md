# Build environment

Verified on this machine (Windows 11 Pro 10.0.26200).

## Toolchains

| Tool | Version | Location |
|---|---|---|
| Rust / Cargo | 1.100.0 (rustc 1.100.0) | `C:\Users\rj_ru\.cargo\bin` — **not on the default PATH** |
| Node.js / npm | 26.13.0 / 12.2.2 | `C:\Program Files\nodejs` |
| Tauri CLI | 2.x (tauri 2.12.7 crate) | `desktop/node_modules/@tauri-apps/cli` |
| JDK | 21.0.2 LTS | `C:\Program Files\Java\jdk-21` |
| Gradle | 8.12 | cached at `C:\Users\rj_ru\.gradle\wrapper\dists\gradle-8.12-all\ejduaidbjup3bmmkhw3rie4zb\gradle-8.12` |
| Android SDK | platforms 33–36, build-tools 35.0.0 | `C:\Users\rj_ru\AppData\Local\Android\Sdk` |
| AGP / Kotlin | 8.7.3 / 2.1.0 | declared in `android/build.gradle.kts` |

`android/local.properties` pins `sdk.dir` to the SDK above. The Gradle wrapper
(`gradlew.bat`) uses the canonical `gradle-8.12-bin.zip` URL; if the machine is
offline, run the cached `gradle.bat` directly instead (command below).

## Commands used to verify the build

### Core tests

```powershell
cd C:\My_Java_Home\keyboard\compilot\core
& "$env:USERPROFILE\.cargo\bin\cargo.exe" test
```

Result: **93 passed, 0 failed, 1 ignored**.

### Desktop debug build

```powershell
cd C:\My_Java_Home\keyboard\compilot\desktop
npm install
npm run build
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo build --manifest-path src-tauri\Cargo.toml
```

Output: `desktop/src-tauri/target/debug/lekhok-desktop.exe` (~17 MB). Smoke test
launched it and confirmed the process stays alive.

### Desktop release + NSIS

```powershell
cd C:\My_Java_Home\keyboard\compilot\desktop
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
npx tauri build
```

Verified outputs (release build 3m03s, then NSIS):

- `desktop/src-tauri/target/release/lekhok-desktop.exe` (~11 MB)
- `desktop/src-tauri/target/release/bundle/nsis/Lekhok_0.1.0_x64-setup.exe`
  (2.7 MB)

Both were launched briefly: the process starts and stays alive; the release
build idles around 27 MB RSS.

If `npx tauri build` says `failed to run cargo metadata ... program not found`,
the `~/.cargo/bin` PATH export is missing — the npm script does not inherit a
shell profile.

### Android APK

```powershell
cd C:\My_Java_Home\keyboard\compilot\android
$env:JAVA_HOME = "C:\Program Files\Java\jdk-21"
.\gradlew.bat :app:assembleDebug
```

Offline variant (uses the cached Gradle 8.12 `-all` distribution, no download):

```powershell
& "C:\Users\rj_ru\.gradle\wrapper\dists\gradle-8.12-all\ejduaidbjup3bmmkhw3rie4zb\gradle-8.12\bin\gradle.bat" :app:assembleDebug
```

Output: `android/app/build/outputs/apk/debug/app-debug.apk` (~900 KB).
Verified with `aapt dump badging`: package `com.lekhok.keyboard`, IME component
present, no `uses-permission` entries (in particular no `INTERNET`).

## Notes and gotchas

- **Gradle wrapper download.** `gradle-wrapper.properties` points at
  `services.gradle.org`. On a fresh/offline machine, either allow that download or
  invoke the cached distribution directly as shown above.
- **`imeSubtypeLanguageTag` is not a valid attribute.** Only `imeSubtypeLocale`
  is accepted by AAPT; the runtime reads `languageTag` from the selected subtype.
- **Tauri adaptive icon needs a color resource.** `icons/android/values/
  ic_launcher_background.xml` must be copied into the app's `res/values`.
- **Cargo on PATH.** The desktop release bundle is the only step that needs it
  from `npx`; `cargo build` in a shell with the export works everywhere.
- **CI PowerShell module autoload.** GitHub's `powershell -NoProfile` step has
  been observed without `Get-FileHash`; `scripts/stage-windows-ime.ps1` and
  `scripts/verify-tsf-bundle.ps1` hash with .NET SHA-256 instead.
- **Android emulator/device.** The debug APK was installed on `emulator-5554`;
  `MainActivity` showed the enabled/current state correctly and the Android IME
  picker selected `com.lekhok.keyboard/.LekhokImeService`. Physical-device typing
  and layout checks are still pending. Install with
  `adb install -r app-debug.apk`, then follow the setup screen.
