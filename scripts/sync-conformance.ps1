# Regenerate the versioned conformance snapshot and the Android test asset.
# Run after an intentional core-prediction change, then review the diff.
#
#   powershell -ExecutionPolicy Bypass -File scripts/sync-conformance.ps1
param()

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
if (-not (Test-Path $cargo)) {
    $cargo = "cargo"
}

$env:CARGO_TARGET_DIR = Join-Path $env:TEMP "lekhok-conformance-target"

Push-Location $root
try {
    & $cargo run --manifest-path core-ffi/Cargo.toml --example golden -- bench/conformance/snapshot.json
    if ($LASTEXITCODE -ne 0) { throw "snapshot generation failed" }

    & $cargo run --manifest-path core-ffi/Cargo.toml --example golden -- android/app/src/androidTest/assets/core_golden.json
    if ($LASTEXITCODE -ne 0) { throw "Android asset generation failed" }

    $snapshot = (Get-FileHash bench/conformance/snapshot.json -Algorithm SHA256).Hash
    $android = (Get-FileHash android/app/src/androidTest/assets/core_golden.json -Algorithm SHA256).Hash
    if ($snapshot -ne $android) {
        throw "snapshot and Android asset differ after generation"
    }
    Write-Host "Conformance snapshot synced: $snapshot"
}
finally {
    Pop-Location
}
