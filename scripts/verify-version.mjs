#!/usr/bin/env node
// Verify that the release tag matches every version stored in the project.
// Usage: node scripts/verify-version.mjs v0.1.0
//
// When GitHub Actions sets GITHUB_OUTPUT, the script also emits:
//   version=0.1.0
//   version_code=100
//
// Android's versionCode is derived as major * 10000 + minor * 100 + patch.
// A prerelease suffix is kept in the display version but not in the code.

import fs from "node:fs";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..");

function fail(message) {
  console.error(`version check failed: ${message}`);
  process.exit(1);
}

function read(relative) {
  return fs.readFileSync(path.join(root, relative), "utf8");
}

function jsonVersion(relative) {
  try {
    return JSON.parse(read(relative)).version;
  } catch (error) {
    fail(`${relative}: ${error.message}`);
  }
}

function cargoVersion(relative) {
  const text = read(relative);
  const match = text.match(/^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m);
  if (!match) fail(`${relative}: no [package] version found`);
  return match[1];
}

function gradleVersion() {
  const text = read("android/app/build.gradle.kts");
  const envDefault = text.match(/LEKHOK_VERSION_NAME"\)\s*\?:\s*"([^"]+)"/);
  const direct = text.match(/versionName\s*=\s*"([^"]+)"/);
  const version = envDefault?.[1] ?? direct?.[1];
  if (!version) fail("android/app/build.gradle.kts: no versionName found");
  return version;
}

const raw = process.argv[2] || process.env.GITHUB_REF_NAME || "";
if (!raw) {
  fail("pass a tag such as v0.1.0 (or set GITHUB_REF_NAME)");
}
const version = raw.replace(/^v/, "");
if (!/^\d+\.\d+\.\d+([-.][0-9A-Za-z.-]+)?$/.test(version)) {
  fail(`"${raw}" is not a semantic version tag`);
}

const found = {
  "desktop/src-tauri/tauri.conf.json": jsonVersion("desktop/src-tauri/tauri.conf.json"),
  "desktop/package.json": jsonVersion("desktop/package.json"),
  "core/Cargo.toml": cargoVersion("core/Cargo.toml"),
  "desktop/src-tauri/Cargo.toml": cargoVersion("desktop/src-tauri/Cargo.toml"),
  "android/app/build.gradle.kts": gradleVersion(),
};

const mismatched = Object.entries(found).filter(([, value]) => value !== version);
if (mismatched.length > 0) {
  console.error(`tag ${raw} -> ${version}`);
  for (const [file, value] of Object.entries(found)) {
    console.error(`  ${file}: ${value}${value === version ? "" : "  <-- mismatch"}`);
  }
  fail("bump every version (or choose the matching tag) before releasing");
}

const [major, minor, patch] = version
  .split("-")[0]
  .split(".")
  .map((part) => Number.parseInt(part, 10));
const versionCode = major * 10000 + minor * 100 + patch;
if (!Number.isInteger(versionCode) || versionCode < 1) {
  fail(`cannot derive an Android versionCode from ${version}`);
}

console.log(`version=${version}`);
console.log(`version_code=${versionCode}`);
for (const [file, value] of Object.entries(found)) {
  console.log(`checked ${file}: ${value}`);
}

if (process.env.GITHUB_OUTPUT) {
  fs.appendFileSync(
    process.env.GITHUB_OUTPUT,
    `version=${version}\nversion_code=${versionCode}\n`,
  );
}
