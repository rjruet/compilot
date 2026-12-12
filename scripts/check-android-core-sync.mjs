#!/usr/bin/env node
// Fail when the checked-in Android native core or Kotlin bindings drift from
// the Rust sources they are supposed to represent.
//
// Why this exists: the 2026-11-25 seed removal changed `core/src` but the
// checked-in `jniLibs/*/liblekhok_core_ffi.so` files kept shipping a build from
// before that change, so devices returned seeded suggestions the conformance
// snapshot no longer expects. Nothing in CI noticed, because a green
// `assembleDebug` only proves the APK packages whatever `.so` is in the tree.
//
// What it checks:
//   1. `core/src` + `core-ffi/src` + the manifest and lockfile that fix the
//      build graph hash to the source fingerprint recorded in
//      `android/core-artifacts.json`.
//   2. Every checked-in `.so` hash matches the recorded hash.
//   3. The checked-in Kotlin bindings hash matches the recorded hash, and the
//      UniFFI symbols the bindings call are present in every `.so`.
//
// It does not rebuild anything and it does not run on a device. Rebuilding and
// the five-class `FullCorpusInstrumentedTest` run stay the real proof.
//
// Usage:
//   node scripts/check-android-core-sync.mjs            # verify (CI mode)
//   node scripts/check-android-core-sync.mjs --update    # record new hashes
//
// Run `--update` only after `scripts/build-android-core.ps1` and a passing
// `FullCorpusInstrumentedTest`; it records whatever is in the tree.

import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const PROVENANCE = "android/core-artifacts.json";
const BINDINGS = "android/app/src/main/java/com/lekhok/core/lekhok_core_ffi.kt";
const ABIS = ["arm64-v8a", "armeabi-v7a", "x86_64"];
const LIB = (abi) => `android/app/src/main/jniLibs/${abi}/liblekhok_core_ffi.so`;
const SOURCE_ROOTS = ["core/src", "core-ffi/src"];
// `core-ffi/Cargo.lock` pins every dependency in the library's build graph, so
// a lock-only change (a security bump, a transitive update) can alter the `.so`
// without touching a single source file. `core/Cargo.lock` is deliberately not
// hashed: the Android library is built through `core-ffi`, whose lock is the one
// Cargo resolves for this graph.
const SOURCE_FILES = ["core/Cargo.toml", "core-ffi/Cargo.toml", "core-ffi/Cargo.lock"];
// `core-ffi` depends on `lekhok-core` with `default-features = false`, so the
// feature-gated AI client is not linked into the Android artifact. Hashing it
// made AI-only changes demand a full native rebuild and five-device test run.
const EXCLUDED_FROM_ANDROID = new Set(["core/src/ai.rs"]);

const toPosix = (path) => path.split(sep).join("/");

function walk(relDir) {
  const absolute = join(ROOT, relDir);
  const out = [];
  for (const entry of readdirSync(absolute, { withFileTypes: true })) {
    const rel = `${relDir}/${entry.name}`;
    if (entry.isDirectory()) {
      out.push(...walk(rel));
    } else if (entry.isFile()) {
      out.push(rel);
    }
  }
  return out;
}

function sha256(data) {
  return createHash("sha256").update(data).digest("hex");
}

function fileSha256(relPath) {
  return sha256(readFileSync(join(ROOT, relPath)));
}

// The Kotlin bindings are text: hash them with LF endings so a Windows
// checkout (core.autocrlf) and a Linux checkout agree.
function textSha256(relPath) {
  const text = readFileSync(join(ROOT, relPath), "utf8").replace(/\r\n/g, "\n");
  return sha256(text);
}

function sourceFingerprint() {
  const files = [...SOURCE_FILES];
  for (const dir of SOURCE_ROOTS) {
    files.push(...walk(dir));
  }
  files.sort();
  const hash = createHash("sha256");
  const hashed = [];
  for (const file of files) {
    if (EXCLUDED_FROM_ANDROID.has(toPosix(file))) {
      continue;
    }
    hashed.push(file);
    hash.update(toPosix(file));
    hash.update("\0");
    // Normalize line endings so the fingerprint does not depend on
    // core.autocrlf or on the runner's platform.
    hash.update(readFileSync(join(ROOT, file), "utf8").replace(/\r\n/g, "\n"));
    hash.update("\0");
  }
  return { digest: hash.digest("hex"), files: hashed };
}

function bindingSymbols() {
  const text = readFileSync(join(ROOT, BINDINGS), "utf8");
  const names = text.match(/uniffi_lekhok_core_ffi_(?:fn|checksum)_method_[a-z0-9_]+/g) ?? [];
  return [...new Set(names)].sort();
}

function libContains(abi, symbol) {
  // ASCII symbol names survive in the ELF string tables, so a latin1 scan is
  // enough; this needs no nm/readelf and behaves the same on every runner.
  const bytes = readFileSync(join(ROOT, LIB(abi))).toString("latin1");
  return bytes.includes(symbol);
}

function coreVersion() {
  const toml = readFileSync(join(ROOT, "core/Cargo.toml"), "utf8");
  const match = toml.match(/^version\s*=\s*"([^"]+)"/m);
  return match ? match[1] : "unknown";
}

function readProvenance() {
  const path = join(ROOT, PROVENANCE);
  if (!existsSync(path)) {
    return null;
  }
  return JSON.parse(readFileSync(path, "utf8"));
}

function currentState() {
  const { digest, files } = sourceFingerprint();
  const artifacts = {};
  for (const abi of ABIS) {
    const rel = LIB(abi);
    artifacts[abi] = existsSync(join(ROOT, rel)) ? fileSha256(rel) : null;
  }
  return {
    schema: 1,
    core_version: coreVersion(),
    source_sha256: digest,
    source_files: files.length,
    bindings_sha256: textSha256(BINDINGS),
    artifacts,
  };
}

function fail(lines) {
  for (const line of lines) {
    console.error(line);
  }
  console.error(
    "\nRefresh the Android artifacts: run scripts/build-android-core.ps1, run " +
      "FullCorpusInstrumentedTest on the five device classes, then " +
      "`node scripts/check-android-core-sync.mjs --update`.",
  );
  process.exit(1);
}

function verify() {
  const recorded = readProvenance();
  if (!recorded) {
    fail([`FAIL ${PROVENANCE} is missing; run --update after a real rebuild.`]);
  }
  if (recorded.schema !== 1) {
    fail([`FAIL ${PROVENANCE} has schema ${recorded.schema}, expected 1.`]);
  }

  const state = currentState();
  const failures = [];

  if (state.source_sha256 !== recorded.source_sha256) {
    failures.push(
      `FAIL core sources changed since the artifacts were recorded ` +
        `(${recorded.core_version} -> ${state.core_version}; ` +
        `${state.source_files} source files hashed)`,
    );
  } else {
    console.log(`PASS core source fingerprint matches (${state.source_files} files)`);
  }

  if (state.bindings_sha256 !== recorded.bindings_sha256) {
    failures.push("FAIL checked-in Kotlin bindings differ from the recorded file");
  } else {
    console.log("PASS Kotlin bindings hash matches");
  }

  for (const abi of ABIS) {
    const actual = state.artifacts[abi];
    const expected = recorded.artifacts?.[abi];
    if (!actual) {
      failures.push(`FAIL missing ${LIB(abi)}`);
      continue;
    }
    if (actual !== expected) {
      failures.push(`FAIL ${LIB(abi)} hash differs from the recorded artifact`);
    } else {
      console.log(`PASS ${abi} library hash matches`);
    }
  }

  const symbols = bindingSymbols();
  if (symbols.length === 0) {
    failures.push(`FAIL no UniFFI symbols found in ${BINDINGS}`);
  }
  for (const abi of ABIS) {
    if (!state.artifacts[abi]) {
      continue;
    }
    const missing = symbols.filter((symbol) => !libContains(abi, symbol));
    if (missing.length > 0) {
      failures.push(
        `FAIL ${abi} library is missing ${missing.length} symbol(s) the bindings call: ` +
          missing.slice(0, 3).join(", ") +
          (missing.length > 3 ? ", …" : ""),
      );
    } else {
      console.log(`PASS ${abi} exports all ${symbols.length} UniFFI symbols the bindings call`);
    }
  }

  if (failures.length > 0) {
    fail(failures);
  }
  console.log("Android core artifacts are in sync with core.");
}

function update() {
  const state = currentState();
  const missing = ABIS.filter((abi) => !state.artifacts[abi]);
  if (missing.length > 0 || !existsSync(join(ROOT, BINDINGS))) {
    fail([`FAIL cannot record: missing ${missing.map(LIB).join(", ") || BINDINGS}`]);
  }
  const next = {
    schema: 1,
    note:
      "Recorded by scripts/check-android-core-sync.mjs --update. Android .so " +
      "hashes remain unchanged; the source fingerprint excludes core/src/ai.rs " +
      "because core-ffi builds lekhok-core with default-features=false. Rebuild " +
      "and run FullCorpusInstrumentedTest when Android-linked sources or the " +
      "artifacts themselves change.",
    recorded_at: new Date().toISOString().slice(0, 10),
    core_version: state.core_version,
    source_sha256: state.source_sha256,
    source_files: state.source_files,
    bindings_sha256: state.bindings_sha256,
    artifacts: state.artifacts,
  };
  writeFileSync(join(ROOT, PROVENANCE), `${JSON.stringify(next, null, 2)}\n`);
  console.log(`Recorded ${PROVENANCE} (core ${state.core_version}, ${ABIS.length} ABIs).`);
}

if (process.argv.includes("--update")) {
  update();
} else {
  verify();
}
