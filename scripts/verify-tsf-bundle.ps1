# Verify that the last Tauri build bundled the pinned local runtime and does NOT
# bundle/register the legacy Windows TSF IME payload or installer hooks.
# Read-only: does not install, register, or modify anything.
param(
    [string]$Installer = "",
    [string]$Nsi = "desktop/src-tauri/target/release/nsis/x64/installer.nsi"
)

$ErrorActionPreference = "Stop"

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
    $required = @()
    foreach ($name in $runtimeFiles) {
        $required += "llama.cpp-v1.0.0-b1b770d-vulkan\$name"
    }
    $missing = @()
    foreach ($needle in $required) {
        if (-not $script.Contains($needle)) { $missing += $needle }
    }
    if ($missing.Count -gt 0) {
        throw ("generated installer is missing runtime files: " + ($missing -join ", "))
    }

    $forbidden = @(
        'tsf-payload',
        'lekhok_ime.dll',
        'lekhok_ime.old-',
        'ime-hooks.nsh',
        'regsvr32'
    )
    $found = @()
    foreach ($needle in $forbidden) {
        if ($script.Contains($needle)) { $found += $needle }
    }
    if ($script -match '(?im)^\s*!macro\s+(NSIS_HOOK_POSTINSTALL|NSIS_HOOK_PREUNINSTALL)\b') {
        $found += 'NSIS hook definition'
    }
    if ($found.Count -gt 0) {
        throw ("generated installer still references legacy TSF payload/hooks: " + ($found -join ", "))
    }
    $config = Get-Content "desktop/src-tauri/tauri.conf.json" -Raw | ConvertFrom-Json
    if ($config.bundle.resources -match 'tsf-payload') {
        throw "tauri.conf.json still bundles tsf-payload"
    }
    if ($config.bundle.windows.nsis -and $config.bundle.windows.nsis.installerHooks) {
        throw "tauri.conf.json still sets NSIS installerHooks"
    }
    if ($config.build.beforeBuildCommand -match 'stage-windows-ime') {
        throw "tauri.conf.json still stages the legacy TSF payload"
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

    $installerHash = Get-Sha256Hex $Installer
    Write-Host "WINDOWS BUNDLE: PASS (no TSF payload/hooks; runtime present)"
    Write-Host "  installer: $Installer"
    Write-Host "  installer SHA256: $installerHash"
}
finally {
    Pop-Location
}
