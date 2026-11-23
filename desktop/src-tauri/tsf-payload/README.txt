This directory is populated by scripts/stage-windows-ime.ps1 before a bundle
build. The placeholder keeps Tauri's `bundle.resources` glob valid for
`cargo test` on a clean checkout; the stager preserves this file and adds the
DLL and install/uninstall scripts.
