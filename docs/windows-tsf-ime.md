# Lekhok Windows TSF IME

**Status: developer preview.** Built from `windows-ime/`, registered machine-wide and enabled for the current user. The desktop NSIS installer now bundles the DLL and runs the same registration; that install path is built but not yet tested on a clean profile.

## What it is

TSF (Text Services Framework) is Windows' COM layer for input methods. A TSF
text service loads in-process in the app that owns the focused text field,
receives key events through TSF, and writes Unicode text into the document. It
does not use a global keyboard hook or synthesise keys with `SendInput`.

The DLL (`lekhok_ime.dll`) provides three TSF profiles under English (United States), language id `0x0409`:

- **Lekhok Bengali (Avro phonetic)** — Latin keys transliterated by
  `core/src/translit.rs`.
- **Lekhok Bengali (Bijoy Classic Unicode)** — the traditional positional Bijoy
  layout from `core/src/layout.rs`. The profile GUID and persisted `unibijoy`
  value remain unchanged for compatibility.
- **Lekhok English (suggestions)** — normal US QWERTY typing plus an opt-in
  Tier-0 candidate list/tooltip; Tab accepts and Esc dismisses.

All three profiles come from the same DLL and are registered by its
`DllRegisterServer`. This manual covers the input path; prediction, AI
continuation, and the UI Automation assist are separate desktop features.

The ordinary US keyboard remains available with Win+Space. The optional
**Lekhok English (suggestions)** profile leaves QWERTY typing unchanged and adds
a local candidate list; its live Notepad/Chrome UI check is still pending.

## Privacy

- **In-process.** The DLL runs in the app being typed into; no privileged helper
  reads the screen or the keyboard queue.
- **No network.** The IME links `lekhok-core` with its `ai` feature disabled, so
  the HTTP client is not compiled in. There is no telemetry endpoint.
- **No typed-text logs.** Conversion is in memory. Diagnostics are off unless
  `LEKHOK_IME_DEBUG` names a file, and then only status/counts are written, never
  typed characters.
- **No global hook.** No `WH_KEYBOARD_LL` or similar system-wide keyboard hook.
  The IME sees TSF key events only while its profile is active.

These guarantees cover the IME's own code. The host app and Windows still handle
text under their own policies.

## Build

Rust 1.77+ and the 64-bit MSVC build tools. From the repository root:

```powershell
cargo build --release --manifest-path windows-ime/Cargo.toml
cargo build --manifest-path windows-ime/Cargo.toml
```

The first produces `windows-ime/target/release/lekhok_ime.dll`; the second
produces the debug DLL at `windows-ime/target/debug/lekhok_ime.dll`. The MSVC
build normally needs the x64 Visual C++ runtime.

## Install and remove

Windows requires TSF registration to be machine-wide (`HKLM`), so the installer
asks for administrator approval **once** through UAC. Enabling the profiles for
the current user is separate, writes `HKCU`, and needs no elevation. The scripts
never stop apps.

```powershell
# Build and install the release DLL
powershell -ExecutionPolicy Bypass -File windows-ime\scripts\install.ps1 -Build
# Install an existing release DLL; -DebugBuild for the debug DLL; -Force to reinstall
powershell -ExecutionPolicy Bypass -File windows-ime\scripts\install.ps1
# Verify a bundled payload without copying or registering anything
powershell -ExecutionPolicy Bypass -File windows-ime\scripts\install.ps1 -SourceDll <dll> -VerifyOnly
# Inspect, then remove
powershell -ExecutionPolicy Bypass -File windows-ime\scripts\status.ps1
powershell -ExecutionPolicy Bypass -File windows-ime\scripts\uninstall.ps1
```

### Desktop installer bundle

`npx tauri build` runs `scripts/stage-windows-ime.ps1`, which builds the release
DLL and stages it with the install/uninstall scripts into
`desktop/src-tauri/tsf-payload/`. The NSIS hooks run registration after the app
files are copied and unregistration before they are removed. The payload is
installed under `$INSTDIR\tsf-payload`; `install.ps1` still copies the DLL to
`%LOCALAPPDATA%\Lekhok\IME` and elevates only the `regsvr32` step. A failed
registration shows a warning but does not roll back the desktop app.

The installer build is verified; the install/uninstall path is not. Test it on a
clean Windows user profile before calling the bundle complete.

Host smoke test (2026-11-24), Windows 11 Notepad: Avro
`ami bhalo achhi ` → আমি ভালো আছি; Bijoy Classic `dj ` → কি, `cjf ` → কো,
`gf ` → আ and `jgk ` → ক্ত (verified from clipboard Unicode codepoints);
ordinary English `abc ` remained `abc`. The installed/staged release DLL SHA-256
is `A7928D76D0C5ACF4A8F5E02CF059A36384756FEBC9D545C5BA66DCAC4A0D542D`.
The final unsigned NSIS preview is 4,943,136 bytes, SHA-256
`7991E8440D894E14D1775BDE2C6994F58894912DEDD2D3F65F40BF6EF50957EC`.
Gmail, 64-bit Word, elevated/32-bit hosts and a clean Windows profile remain
untested.

`install.ps1`:

1. copies the DLL to `%LOCALAPPDATA%\Lekhok\IME\lekhok_ime.dll`;
2. runs the 64-bit `regsvr32.exe /s` on that copy, elevating only that step;
3. verifies `HKLM\Software\Classes\CLSID\{6F3B0A52-7E4C-4A57-9E3B-2D7C1A9F4B61}\InProcServer32`
   points at the installed DLL;
4. adds all three profiles to the current user's English (United States) input list
   with `Set-WinUserLanguageList`, preserving existing keyboard layouts; and
5. sets the per-user `Enable` flags for all three profiles.

When started from the 32-bit NSIS hook, the script relaunches itself through
`Sysnative\WindowsPowerShell\v1.0\powershell.exe` so registration and the HKLM
checks use the 64-bit registry view. It writes status-only diagnostics to
`%LOCALAPPDATA%\Lekhok\IME\install.log`; typed text is never logged.

On failure it prints the exact unwrapped `regsvr32` command and likely causes.
If an app holds the old DLL open, the installer renames that file to
`lekhok_ime.old-<timestamp>.dll` and puts the new build at the registered path,
so new processes pick it up immediately; the old process keeps the renamed
file until it exits.

`uninstall.ps1` removes all three profiles from the current user's input list, runs
`regsvr32.exe /u /s` with elevation, removes leftover per-user TSF flags, and
deletes only `%LOCALAPPDATA%\Lekhok\IME`. Other Lekhok data under
`%LOCALAPPDATA%\Lekhok` is kept.

## Switch to it

1. Click a text field in a TSF-aware app.
2. Press **Win+Space** repeatedly, or click the language indicator on the task
   bar, and choose **Lekhok Bengali (Avro phonetic)**,
   **Lekhok Bengali (Bijoy Classic Unicode)**, or
   **Lekhok English (suggestions)**.
3. Press Win+Space again to leave it; only one Lekhok profile is active.

Both profiles are registered under **English (United States)**. Add that
language in Windows settings if it is missing. If the input indicator is hidden,
enable it in Settings → Personalization → Taskbar (system tray icons).

## Avro phonetic examples

| Type | Result |
| --- | --- |
| `ami` | আমি |
| `ami bhalO achhi` | আমি ভালো আছি |
| `amar nam` | আমার নাম |
| `tumi kemon achho` | তুমি কেমন আছো |
| `bangla` | বাংলা |
| `bybohar` | ব্যবহার |
| `k,,` | ক্ |
| `2026` | ২০২৬ |

`o` is the inherent vowel and usually writes nothing after a consonant
(`kemon` → কেমন); capital `O` is ও/ো (`bhalO` → ভালো). `,,` is an explicit
hasant, `t``` is ৎ, `ng` is ং, `:` is ঃ, `^` is ঁ, and `$` is ৳. Spaces,
punctuation, and existing Bengali pass through. This is rule-based Avro
transliteration, not a full Avro dictionary, so a few English spellings that
Avro's dictionary would correct follow the pure rules instead.

## Bijoy Classic Unicode examples

Bijoy Classic is the traditional positional Bangla layout. It is not phonetic
and does not interpret English spelling. Pre-base vowels are typed before the
consonant, and `g` converts vowel signs into independent vowels.

| Type | Result |
| --- | --- |
| `d j` | কি |
| `c j` | কে |
| `c j f` | কো |
| `c j X` | কৌ |
| `g f` | আ |
| `g d` | ই |
| `g s` | উ |
| `g c` | এ |
| `g X` | ঔ |
| `j g k` | ক্ত |
| `q g j` | ঙ্ক |
| `j g N g m` | ক্ষ্ম |
| `j Q` | কং |
| `p` / `P` | ড় / ঢ় |
| `w` / `W` | য / য় |
| `v` / `V` | র / ল |

Shift selects the second letter. Classic Bijoy has no AltGr layer, so Ctrl/Alt
shortcuts pass through. A pending pre-base sign owns the composition while
rendering no visible text; Backspace removes the raw key and recomputes the
whole word. The historical profile name/GUID and saved `unibijoy` value remain
unchanged.

## Troubleshooting

**The profile is not listed in Win+Space.** Close and reopen the app. If it is
still absent, run `install.ps1 -Force` so the input list is written again, then
sign out and back in if TSF still has not refreshed. Run `status.ps1`: it should
show the installed DLL, a matching HKLM `InProcServer32`, all three GUIDs under
`HKLM:\Software\Microsoft\CTF\TIP\{6F3B0A52-7E4C-4A57-9E3B-2D7C1A9F4B61}`, and
both tips in the English (United States) list. Also confirm English (United
States) is in the Windows language list.

**`regsvr32` fails or registration is missing.** Run the printed command without
`/s` in an **elevated** 64-bit PowerShell to see the dialog:
`& "$env:SystemRoot\System32\regsvr32.exe" "$env:LOCALAPPDATA\Lekhok\IME\lekhok_ime.dll"`.
Common causes: UAC was declined, 32-bit/64-bit mismatch, missing Visual C++
runtime, a file blocked by Windows (Properties → Unblock), an app holding the old
DLL, or a stale `HKCU\Software\Classes\CLSID` override from an older build (the
installer removes that override).

**A 32-bit app does not see the IME.** A 64-bit DLL cannot load in a 32-bit-only
process. Build the `i686-pc-windows-msvc` DLL and register it with the 32-bit
`regsvr32.exe`. These scripts install the default 64-bit build only.

**An elevated app does not show the profile.** Per-user registration follows the
Windows account; an app running as another account needs its own install. Text
services are unavailable on the secure desktop (UAC consent, lock screen).

**Uninstall leaves a language entry.** Files and HKCU keys are removed, but the
indicator can keep a stale entry until apps restart or you sign out. Close apps
holding the DLL if uninstall reports a locked folder.

## Verification checklist

- [ ] `status.ps1` reports the installed DLL and a matching HKLM `InProcServer32`.
- [ ] All Avro, Bijoy Classic Unicode and English suggestion profiles are present under the HKLM `CTF\TIP` key.
- [ ] The English (United States) input tip list shows all three Lekhok profiles.
- [ ] In a 64-bit app (for example Notepad), Avro turns `ami` into আমি and
      `bangla` into বাংলা.
- [ ] Backspace recomposes (`আমি` → `আম` → `আ` → empty), and Space or `?`
      commits the word and keeps the delimiter.
- [ ] Bijoy Classic turns `d j` into কি, `c j f` into কো and `g f` into আ;
      `Shift+j` gives খ.
- [ ] Switching to the ordinary US keyboard with Win+Space gives Latin `abc`.
- [ ] Switching apps keeps the profile working, with no Latin word left behind;
      `uninstall.ps1` removes the keys and folder, and `status.ps1` then reports
      the DLL as missing.
