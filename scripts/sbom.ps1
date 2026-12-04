# Phase 8 SBOM generator.
# Emits a deterministic JSON component list from cargo metadata for each
# workspace. It is not a full SPDX document; it is the dependency inventory a
# reviewer can diff between releases.
param(
    [string]$Output = "sbom.json"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
if (-not (Test-Path $cargo)) { $cargo = "cargo" }

$manifests = @(
    "core/Cargo.toml",
    "core-ffi/Cargo.toml",
    "bench/Cargo.toml",
    "desktop/src-tauri/Cargo.toml",
    "windows-ime/Cargo.toml"
)
$components = @()

Push-Location $root
try {
    foreach ($manifest in $manifests) {
        # Use --offline and Continue so Windows PowerShell 5 does not turn
        # cargo's stderr progress line into a terminating error.
        $previous = $ErrorActionPreference
        $ErrorActionPreference = "Continue"
        $raw = & $cargo metadata --manifest-path $manifest --format-version 1 2>$null
        $code = $LASTEXITCODE
        $ErrorActionPreference = $previous
        if ($code -ne 0) { throw "cargo metadata failed for $manifest" }
        $meta = $raw | ConvertFrom-Json
        foreach ($package in $meta.packages) {
            $components += [pscustomobject]@{
                name = $package.name
                version = $package.version
                license = $package.license
                manifest = $manifest
            }
        }
    }
}
finally {
    Pop-Location
}

$unique = $components |
    Sort-Object name, version, manifest -Unique
$document = [pscustomobject]@{
    schema = 1
    generatedAt = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    generator = "scripts/sbom.ps1"
    components = $unique
}
# UTF-8 without BOM: JSON consumers (node, jq, diff tools) reject a BOM.
$json = $document | ConvertTo-Json -Depth 6
$utf8 = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText((Join-Path (Get-Location) $Output), $json, $utf8)
Write-Host ("SBOM: {0} components -> {1}" -f @($unique).Count, $Output)
