# Verify that the last Tauri build bundled the TSF payload and hooks.
# Read-only: does not install, register, or modify the profile.
param(
    [string]$Installer = "",
    [string]$Nsi = "desktop/src-tauri/target/release/nsis/x64/installer.nsi"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($Installer)) {
    $config = Get-Content (Join-Path $root "desktop/src-tauri/tauri.conf.json") -Raw | ConvertFrom-Json
    $Installer = "desktop/src-tauri/target/release/bundle/nsis/Lekhok_$($config.version)_x64-setup.exe"
}
Push-Location $root
try {
    if (-not (Test-Path -LiteralPath $Installer -PathType Leaf)) {
        throw "installer not found: $Installer"
    }
    if (-not (Test-Path -LiteralPath $Nsi -PathType Leaf)) {
        throw "generated NSIS script not found: $Nsi"
    }
    $script = Get-Content -LiteralPath $Nsi -Raw
    $required = @(
        'tsf-payload\lekhok_ime.dll',
        'tsf-payload\install.ps1',
        'tsf-payload\uninstall.ps1',
        'tsf-payload\status.ps1',
        'NSIS_HOOK_POSTINSTALL',
        'NSIS_HOOK_PREUNINSTALL',
        'ime-hooks.nsh'
    )
    $missing = @()
    foreach ($needle in $required) {
        if (-not $script.Contains($needle)) { $missing += $needle }
    }
    if ($missing.Count -gt 0) {
        throw ("generated installer is missing: " + ($missing -join ", "))
    }

    $payload = "desktop/src-tauri/tsf-payload/lekhok_ime.dll"
    if (-not (Test-Path -LiteralPath $payload -PathType Leaf)) {
        throw "staged payload not found: $payload"
    }
    $dllHash = (Get-FileHash -LiteralPath $payload -Algorithm SHA256).Hash
    $releaseDll = "windows-ime/target/release/lekhok_ime.dll"
    if (-not (Test-Path -LiteralPath $releaseDll -PathType Leaf)) {
        throw "release DLL not found: $releaseDll"
    }
    $releaseHash = (Get-FileHash -LiteralPath $releaseDll -Algorithm SHA256).Hash
    if ($dllHash -ne $releaseHash) {
        throw "staged TSF payload is stale: staged $dllHash, release $releaseHash"
    }
    $installerHash = (Get-FileHash -LiteralPath $Installer -Algorithm SHA256).Hash
    Write-Host "TSF BUNDLE: PASS"
    Write-Host "  installer: $Installer"
    Write-Host "  installer SHA256: $installerHash"
    Write-Host "  payload SHA256:   $dllHash"
    Write-Host "  release SHA256:   $releaseHash"
    Write-Host "  hooks: postinstall + preuninstall"
}
finally {
    Pop-Location
}
