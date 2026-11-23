project(
  'lekhok-ibus',
  'c',
  version: '0.1.1',
  license: 'MIT',
  default_options: ['c_std=c11', 'warning_level=3'],
)

ibus_dep = dependency('ibus-1.0', version: '>=1.5.0')
# Link the same Rust core used by Windows and Android. The path is relative to
# a checkout; a packaged build must use the installed static library.
core_lib = meson.get_compiler('c').find_library(
  'lekhok_core',
  dirs: [meson.current_source_dir() / '../../core/target/release'],
  required: false,
)

executable(
  'lekhok-ibus-engine',
  'ibus-engine.c',
  dependencies: [ibus_dep],
  link_with: core_lib,
  install: true,
)
