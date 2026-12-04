// Release SBOM review.
//
// Reads the component inventory written by scripts/sbom.ps1 and checks it
// against the licence policy in deny.toml. Registry-backed licence checks
// (cargo-deny) only see crates.io metadata; this review also confirms that
// every component in the shipped inventory carries a licence and that no
// expression fails the same allow-list the audit enforces.
//
// Usage:
//   pwsh scripts/sbom.ps1
//   node scripts/sbom-review.mjs [--sbom sbom.json] [--json]
//
// Exit codes: 0 review clean, 1 findings, 2 missing input.

import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const option = (name, fallback) => {
  const index = args.indexOf(name);
  return index >= 0 ? args[index + 1] : fallback;
};
const sbomPath = join(root, option("--sbom", "sbom.json"));
const json = args.includes("--json");

let sbom;
try {
  // Tolerate a UTF-8 BOM from older generators.
  sbom = JSON.parse(readFileSync(sbomPath, "utf8").replace(/^﻿/, ""));
} catch (error) {
  console.error(`sbom-review: cannot read ${sbomPath}: ${error.message}`);
  process.exit(2);
}

const denyToml = readFileSync(join(root, "deny.toml"), "utf8");
const licencesBlock = denyToml.match(/\[licenses\]([\s\S]*?)\n\[/);
if (!licencesBlock) {
  console.error("sbom-review: no [licenses] table in deny.toml");
  process.exit(2);
}
const allowed = new Set(
  [...licencesBlock[1].matchAll(/"([^"]+)"/g)].map((match) => match[1]),
);

// --- SPDX expression handling ----------------------------------------------

// Cargo still emits legacy slash-separated expressions ("MIT/Apache-2.0"),
// which mean the same as the OR form.
function alternatives(expression) {
  return expression
    .replace(/\(/g, "")
    .replace(/\)/g, "")
    .split(/\s+AND\s+/)
    .map((conjunct) =>
      conjunct
        .split(/\s+OR\s+|\s*\/\s*/)
        .map((part) => part.trim())
        .filter(Boolean),
    );
}

function satisfies(expression) {
  // Every AND group needs at least one allowed alternative.
  return alternatives(expression).every((group) =>
    group.some((licence) => allowed.has(licence)),
  );
}

// --- review -----------------------------------------------------------------

const components = sbom.components ?? [];
const unlicensed = [];
const rejected = [];
const versions = new Map();

for (const component of components) {
  const id = `${component.name}@${component.version}`;
  if (!component.license) {
    unlicensed.push({ id, manifest: component.manifest });
    continue;
  }
  versions.set(component.name, (versions.get(component.name) ?? 0) + 1);
  if (!satisfies(component.license)) {
    rejected.push({ id, license: component.license, manifest: component.manifest });
  }
}

for (const component of components) {
  if (!component.license) {
    const entry = versions.get(component.name);
    versions.set(component.name, entry ?? 0);
  }
}

const duplicates = [...versions]
  .filter(([, count]) => count > 1)
  .sort((a, b) => b[1] - a[1]);

const componentManifests = new Set(components.map((component) => component.manifest));
const expectedManifests = [
  "core/Cargo.toml",
  "core-ffi/Cargo.toml",
  "bench/Cargo.toml",
  "desktop/src-tauri/Cargo.toml",
  "windows-ime/Cargo.toml",
];
const missingManifests = expectedManifests.filter((m) => !componentManifests.has(m));

const findings = unlicensed.length + rejected.length + missingManifests.length;

if (json) {
  console.log(
    JSON.stringify(
      {
        sbom: sbomPath,
        generatedAt: sbom.generatedAt,
        components: components.length,
        unique: new Set(components.map((c) => `${c.name}@${c.version}`)).size,
        unlicensed,
        rejected,
        missingManifests,
        duplicates: duplicates.map(([name, count]) => ({ name, manifests: count })),
        findings,
      },
      null,
      2,
    ),
  );
} else {
  console.log(`SBOM: ${sbomPath}`);
  console.log(`generated: ${sbom.generatedAt}`);
  console.log(`components: ${components.length}, unique: ${new Set(components.map((c) => `${c.name}@${c.version}`)).size}`);
  console.log(`manifests: ${componentManifests.size}/${expectedManifests.length}`);
  if (missingManifests.length) console.log(`  missing: ${missingManifests.join(", ")}`);

  if (unlicensed.length) {
    console.log(`\nunlicensed components (${unlicensed.length}):`);
    for (const entry of unlicensed) console.log(`  ${entry.id}  (${entry.manifest})`);
  }
  if (rejected.length) {
    console.log(`\nlicences outside deny.toml allow-list (${rejected.length}):`);
    for (const entry of rejected) console.log(`  ${entry.id}  ${entry.license}  (${entry.manifest})`);
  }
  if (duplicates.length) {
    console.log(`\nmultiple versions in the inventory (${duplicates.length}, informational):`);
    for (const [name, count] of duplicates) console.log(`  ${name}: ${count} versions`);
  }

  console.log(findings === 0 ? "\nSBOM REVIEW: PASS" : "\nSBOM REVIEW: FAIL");
}

process.exit(findings === 0 ? 0 : 1);
