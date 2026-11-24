# Build a .lekhokmodel pack from a GGUF file.
#
# The app never downloads a model: the keyboard has no INTERNET permission.
# Fetch an open-source GGUF (for example Qwen2.5-0.5B-Instruct) on the host,
# then build a pack and import it in Settings.
#
# The pack is data only: manifest.json + model.bin zipped together. The app
# verifies schema, exact size, SHA-256, languages, and minimum RAM.
param(
    [Parameter(Mandatory = $true)][string]$ModelPath,
    [string]$Id = "",
    [string]$Version = "1.0.0",
    [string]$Languages = "en,bn",
    [string]$Capabilities = "reply,rewrite,shorten,expand,formal,friendly",
    [int]$MinRamMb = 2048,
    [string]$Output = ""
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path -LiteralPath $ModelPath -PathType Leaf)) {
    throw "model file not found: $ModelPath"
}
if ([string]::IsNullOrWhiteSpace($Id)) {
    $Id = [System.IO.Path]::GetFileNameWithoutExtension($ModelPath)
}
if ([string]::IsNullOrWhiteSpace($Output)) {
    $Output = Join-Path (Split-Path -Parent (Resolve-Path -LiteralPath $ModelPath)) "$Id-$Version.lekhokmodel"
}

$model = Get-Item -LiteralPath $ModelPath
$bytes = $model.Length
$sha256 = (Get-FileHash -LiteralPath $ModelPath -Algorithm SHA256).Hash.ToLowerInvariant()
$languageList = @($Languages -split ',' | ForEach-Object { $_.Trim() } | Where-Object { $_ })
$capabilityList = @($Capabilities -split ',' | ForEach-Object { $_.Trim() } | Where-Object { $_ })

$work = Join-Path ([System.IO.Path]::GetTempPath()) ("lekhok-pack-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $work | Out-Null

try {
    Copy-Item -LiteralPath $ModelPath -Destination (Join-Path $work "model.bin") -Force
    $manifest = [ordered]@{
        schema       = 1
        id           = $Id
        version      = $Version
        sha256       = $sha256
        bytes        = $bytes
        minRamMb     = $MinRamMb
        languages    = $languageList
        capabilities = $capabilityList
    }
    $json = $manifest | ConvertTo-Json -Depth 4
    [System.IO.File]::WriteAllText(
        (Join-Path $work "manifest.json"),
        $json,
        (New-Object System.Text.UTF8Encoding($false))
    )

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    if (Test-Path -LiteralPath $Output) {
        Remove-Item -LiteralPath $Output -Force
    }
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        $work,
        $Output,
        [System.IO.Compression.CompressionLevel]::Optimal,
        $false
    )

    Write-Host "Model pack: $Output"
    Write-Host "  id:        $Id $Version"
    Write-Host "  model:     $bytes bytes"
    Write-Host "  sha256:    $sha256"
    Write-Host "  languages: $($languageList -join ', ')"
    Write-Host "  min RAM:   $MinRamMb MB"
} finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
