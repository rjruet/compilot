# Linux IBus shell — scaffold

Not built on Windows. The C engine buffers Latin keys, asks the Rust core for
Bengali, and commits through IBus.

Build prerequisites:

1. Install `libibus-1.0-dev`, `meson`, and `ninja`.
2. Export a C ABI from `core-ffi` (`lekhok_transliterate`,
   `lekhok_string_free`) and build `lekhok_core` as a static library.
3. `meson setup build && meson compile -C build`.
4. Install the engine XML under `/usr/share/ibus/component/` and restart IBus.

Gate: X11 and Wayland integration; graceful degradation without AT-SPI; no
network; identical predictions to Windows. Local models must use the shared
`core/catalog/local-models.json` source and verified import contract in
`platforms/README.md`; the IBus engine process stays network-free. Until then
this is **scaffold only**.
