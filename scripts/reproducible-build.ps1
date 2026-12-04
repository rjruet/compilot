# Phase 8 reproducible-build check for the Windows TSF DLL.
# Builds twice with a remapped path and compares the SHA-256 of the output.
# This is a local check; CI reproducibility needs a pinned toolchain and runner.
param(
    [string]$Artifact = "windows-ime\target\release\lekhok_ime.dll"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
if (-not (Test-Path $cargo)) { $cargo = "cargo" }

$env:CARGO_INCREMENTAL = "0"
# /Brepro removes the MSVC linker's wall-clock PE timestamp and replaces the
# debug-directory/PDB signature with a content hash, so two builds match.
$env:RUSTFLAGS = "--remap-path-prefix=$root=. -C link-arg=/Brepro"
$artifactPath = Join-Path $root $Artifact

Push-Location $root
try {
    & $cargo build --release --manifest-path windows-ime/Cargo.toml
    if ($LASTEXITCODE -ne 0) { throw "first build failed" }
    $first = (Get-FileHash $artifactPath -Algorithm SHA256).Hash

    & $cargo clean --manifest-path windows-ime/Cargo.toml
    & $cargo build --release --manifest-path windows-ime/Cargo.toml
    if ($LASTEXITCODE -ne 0) { throw "second build failed" }
    $second = (Get-FileHash $artifactPath -Algorithm SHA256).Hash
}
finally {
    Pop-Location
}

if ($first -ne $second) {
    Write-Host "REPRODUCIBLE: FAIL"
    Write-Host "first:  $first"
    Write-Host "second: $second"
    exit 1
}
Write-Host "REPRODUCIBLE: PASS ($first)"
