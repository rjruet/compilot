# Fetch the pinned Windows x64 Vulkan llama.cpp runtime bundled with Lekhok.
#
# The upstream v1.0.0 release has source only. The b12359 pre-release is built
# from the same commit (b1b770d) and publishes the Windows Vulkan x64 asset.
# This script verifies the asset SHA-256, extracts only the DLLs the Lekhok
# runtime loads, and records per-file hashes in SOURCE.txt.
param(
    [string]$Destination = "",
    [switch]$Force
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($Destination)) {
    $Destination = Join-Path $root 'desktop\src-tauri\resources\runtime\llama.cpp-v1.0.0-b1b770d-vulkan'
}

$url = 'https://github.com/ggml-org/llama.cpp/releases/download/b12359/llama-b12359-bin-win-vulkan-x64.zip'
$assetSha256 = 'e8d18c6e4210cca87e7307c2ea78363ac8d158e4e1397358ec96ab70b53a0d5e'
$files = @('llama.dll', 'ggml.dll', 'ggml-base.dll', 'ggml-vulkan.dll', 'ggml-cpu-x64.dll', 'libomp.dll')

if (-not $Force -and (Test-Path -LiteralPath (Join-Path $Destination 'llama.dll'))) {
    throw "Vulkan runtime already exists at $Destination; pass -Force to replace it"
}

$work = Join-Path ([System.IO.Path]::GetTempPath()) ('lekhok-vulkan-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $work | Out-Null
try {
    $zip = Join-Path $work 'llama-vulkan.zip'
    Write-Host "Downloading $url"
    Invoke-WebRequest -Uri $url -OutFile $zip
    $hash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($hash -ne $assetSha256) {
        throw "asset SHA-256 mismatch: expected $assetSha256, got $hash"
    }

    $extract = Join-Path $work 'extract'
    Expand-Archive -LiteralPath $zip -DestinationPath $extract
    New-Item -ItemType Directory -Force -Path $Destination | Out-Null
    foreach ($name in $files) {
        $source = Join-Path $extract $name
        if (-not (Test-Path -LiteralPath $source -PathType Leaf)) {
            throw "asset is missing $name"
        }
        Copy-Item -LiteralPath $source -Destination (Join-Path $Destination $name) -Force
    }

    $license = Join-Path $root 'desktop\src-tauri\resources\runtime\llama.cpp-v1.0.0-b1b770d\LICENSE'
    if (-not (Test-Path -LiteralPath $license -PathType Leaf)) {
        throw "base runtime LICENSE not found: $license"
    }
    Copy-Item -LiteralPath $license -Destination (Join-Path $Destination 'LICENSE') -Force

    $lines = @(
        'llama.cpp v1.0.0 (commit b1b770d) Windows x64 Vulkan runtime',
        '',
        'Source: upstream GitHub pre-release b12359, built from commit b1b770d:',
        'https://github.com/ggml-org/llama.cpp/releases/tag/b12359',
        'Asset: llama-b12359-bin-win-vulkan-x64.zip',
        "Asset SHA-256: $assetSha256",
        '',
        'Only the files required by the Lekhok runtime are bundled:',
        'llama.dll, ggml.dll, ggml-base.dll, ggml-vulkan.dll,',
        'ggml-cpu-x64.dll (generic x64 CPU fallback plugin), libomp.dll.',
        '',
        'SHA-256 of the bundled files:'
    )
    foreach ($name in $files) {
        $fileHash = (Get-FileHash -LiteralPath (Join-Path $Destination $name) -Algorithm SHA256).Hash.ToLowerInvariant()
        $lines += "  $name $fileHash"
    }
    $lines += ''
    $lines += 'License: MIT (see LICENSE). The Vulkan backend loads vulkan-1.dll from the installed GPU driver.'
    [System.IO.File]::WriteAllText(
        (Join-Path $Destination 'SOURCE.txt'),
        ($lines -join "`r`n"),
        (New-Object System.Text.UTF8Encoding($false))
    )

    Write-Host "Vulkan runtime staged in $Destination"
    foreach ($name in $files) {
        $fileHash = (Get-FileHash -LiteralPath (Join-Path $Destination $name) -Algorithm SHA256).Hash.ToLowerInvariant()
        Write-Host "  $name $fileHash"
    }
} finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
