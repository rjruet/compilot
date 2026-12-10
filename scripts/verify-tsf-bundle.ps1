# Verify that the last Tauri build bundled the TSF payload, hooks, and the
# pinned local runtimes. Read-only: does not install, register, or modify the
# profile.
param(
    [string]$Installer = "",
    [string]$Nsi = "desktop/src-tauri/target/release/nsis/x64/installer.nsi"
)

$ErrorActionPreference = "Stop"

# See scripts/stage-windows-ime.ps1: do not rely on Get-FileHash autoload.
function Get-Sha256Hex([string]$Path) {
    $stream = [System.IO.File]::OpenRead($Path)
    try {
        $sha = [System.Security.Cryptography.SHA256]::Create()
        try {
            $bytes = $sha.ComputeHash($stream)
            return ([System.BitConverter]::ToString($bytes) -replace '-', '').ToLowerInvariant()
        }
        finally {
            $sha.Dispose()
        }
    }
    finally {
        $stream.Dispose()
    }
}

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
    $runtimeFiles = @(
        'llama.dll',
        'ggml.dll',
        'ggml-base.dll',
        'ggml-vulkan.dll',
        'ggml-cpu-x64.dll',
        'libomp.dll',
        'SOURCE.txt',
        'LICENSE'
    )
    foreach ($name in $runtimeFiles) {
        $required += "llama.cpp-v1.0.0-b1b770d-vulkan\$name"
    }
    $missing = @()
    foreach ($needle in $required) {
        if (-not $script.Contains($needle)) { $missing += $needle }
    }
    if ($missing.Count -gt 0) {
        throw ("generated installer is missing: " + ($missing -join ", "))
    }

    $vulkanRuntime = "desktop/src-tauri/resources/runtime/llama.cpp-v1.0.0-b1b770d-vulkan"
    $source = Get-Content (Join-Path $vulkanRuntime "SOURCE.txt") -Raw
    foreach ($name in $runtimeFiles) {
        $path = Join-Path $vulkanRuntime $name
        if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
            throw "committed Vulkan runtime file missing: $path"
        }
        if ($name -in @('SOURCE.txt', 'LICENSE')) { continue }
        $hash = Get-Sha256Hex $path
        if (-not $source.Contains($hash)) {
            throw "Vulkan runtime hash is not recorded in SOURCE.txt: $name $hash"
        }
    }

    $payload = "desktop/src-tauri/tsf-payload/lekhok_ime.dll"
    if (-not (Test-Path -LiteralPath $payload -PathType Leaf)) {
        throw "staged payload not found: $payload"
    }
    $dllHash = Get-Sha256Hex $payload
    $releaseDll = "windows-ime/target/release/lekhok_ime.dll"
    if (-not (Test-Path -LiteralPath $releaseDll -PathType Leaf)) {
        throw "release DLL not found: $releaseDll"
    }
    $releaseHash = Get-Sha256Hex $releaseDll
    if ($dllHash -ne $releaseHash) {
        throw "staged TSF payload is stale: staged $dllHash, release $releaseHash"
    }
    $installerHash = Get-Sha256Hex $Installer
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
