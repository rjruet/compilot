# Regenerate the full 137/38/50 conformance snapshot used by Android.
# Run after an intentional core-prediction change, review the diff, then run
# the device test. The desktop snapshot is kept beside the Android asset so a
# reviewer can compare the two files without a device.
param()

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
if (-not (Test-Path $cargo)) {
    $cargo = "cargo"
}

$env:CARGO_TARGET_DIR = Join-Path $env:TEMP "lekhok-full-conformance-target"
$snapshot = Join-Path $root "bench\conformance\full.json"
$android = Join-Path $root "android\app\src\androidTest\assets\core_full.json"

Push-Location $root
try {
    & $cargo run --manifest-path core-ffi/Cargo.toml --example full_golden -- $snapshot
    if ($LASTEXITCODE -ne 0) { throw "full snapshot generation failed" }
    Copy-Item -LiteralPath $snapshot -Destination $android -Force

    $left = (Get-FileHash $snapshot -Algorithm SHA256).Hash
    $right = (Get-FileHash $android -Algorithm SHA256).Hash
    if ($left -ne $right) {
        throw "desktop and Android full snapshots differ after copy"
    }
    $json = Get-Content $snapshot -Raw | ConvertFrom-Json
    Write-Host ("Full conformance snapshot synced: {0}; predictions={1}, grammar={2}" -f `
        $left, $json.counts.predictions, $json.counts.grammar)
}
finally {
    Pop-Location
}
