# Lekhok Windows TSF IME (legacy developer tooling)

**Status: legacy, not bundled, not installed.** Lekhok no longer uses Windows
Text Services Framework (TSF), system keyboard layouts, `regsvr32`, HKLM/HKCU
TSF registration, language-list edits, UAC, or admin privileges for Bengali or
English typing.

## Current product: Lekhok Keyboard

Direct typing outside the editor now uses **Lekhok Keyboard**, the app-owned
floating on-screen keyboard inside the desktop app (Option B):

- Open it from **Keyboard** in the main toolbar, the keyboard button in the
  floating bar, or the tray menu's **Lekhok Keyboard** item.
- Choose **English**, **Avro**, **UniBijoy**, or **UniBijoy Old** (the optional
  secondary layout with its AltGr layer) inside the keyboard window.
- Avro and UniBijoy compose the current word through the same shared Rust
  tables (`core/src/translit.rs`, `core/src/layout.rs`, and
  `core/src/layout/old.rs`) used by the editor, preview it in the keyboard
  window, and commit the rendered text plus delimiter to the focused app with
  explicit `SendInput` calls. English sends each key directly.
- The keyboard window is non-activating (`WS_EX_NOACTIVATE` shown with
  `SW_SHOWNOACTIVATE`), so focus stays in Notepad, Chrome, or another text app.
  It installs no permanent global keyboard hook, logs no text, learns nothing,
  and clears its preview buffer when hidden.
- The same privacy gates apply before every insertion: policy-blocked apps,
  per-app opt-outs from Settings, password/payment/secret or blocked fields,
  sensitive site roles, and read-only surfaces are refused with a visible
  status message. Incognito mode is shown as a reminder and nothing is saved.
- No Windows language-list entry, system keyboard profile, TSF component, or
  administrator approval is needed.

## Legacy folder

`windows-ime/` and its manual scripts remain in the repository only as optional
developer tooling for historical TSF experiments. They are not referenced by
`tauri.conf.json`, are not staged into `desktop/src-tauri/`, and are not included
in the NSIS installer. `scripts/verify-tsf-bundle.ps1` (kept for CI continuity)
now asserts that the built installer and generated NSIS script contain **no**
`tsf-payload`, `lekhok_ime.dll`, `ime-hooks.nsh`, NSIS hook, or `regsvr32`
reference. `scripts/stage-windows-ime.ps1` is manual-only and stages into
`windows-ime/target/legacy-payload`.

The legacy DLL still consumes `core/src/translit.rs` and `core/src/layout.rs`,
so it can be built manually for developer reference with:

```powershell
cargo build --release --manifest-path windows-ime/Cargo.toml
```

Do not present that manual path as a Lekhok installation method; it requires
machine-wide registration and administrator approval.

## Optional cleanup for older installations

If an earlier preview installed the legacy TSF profiles, the current user's
Lekhok input tips and per-user HKCU enable flags can be removed without
elevation:

```powershell
# Preview what would be removed
powershell -ExecutionPolicy Bypass -File windows-ime\scripts\remove-user-profiles.ps1 -DryRun

# Remove current-user input tips and HKCU TSF flags
powershell -ExecutionPolicy Bypass -File windows-ime\scripts\remove-user-profiles.ps1
```

The cleanup script never elevates, calls `regsvr32`, or modifies HKLM. Leftover
machine-wide TSF registration (if any) is inert once the per-user tips are gone.
Full HKLM cleanup remains optional manual administrator work via the legacy
`windows-ime\scripts\uninstall.ps1`; ordinary Lekhok use and updates do not need
it.

## Legacy verification checklist (developer only)

- [ ] `scripts/verify-tsf-bundle.ps1` passes against a fresh installer build and
      reports no TSF payload, hooks, or `regsvr32` reference.
- [ ] `remove-user-profiles.ps1 -DryRun` reports any legacy Lekhok input tips and
      HKCU flags without changing them.
- [ ] With the legacy profiles removed, Windows language switching no longer
      lists Lekhok, while **Lekhok Keyboard** types English, Avro, UniBijoy, and
      UniBijoy Old into Notepad and Chrome without elevation.
