# Sign a Windows binary with Authenticode. Tauri invokes this with the binary
# path as %1; the release workflow can invoke it once with both defaults.
#
# The release workflow supplies the PFX as base64 and its password. When the
# certificate is absent a preview build proceeds unsigned; a stable release job
# rejects that state separately.
param(
    [string]$Path = ""
)

$ErrorActionPreference = "Stop"

$srcTauri = Split-Path $PSScriptRoot -Parent
$desktopRoot = Split-Path $srcTauri -Parent
$pfxBase64 = $env:WINDOWS_CERTIFICATE_PFX_BASE64
if ([string]::IsNullOrWhiteSpace($pfxBase64)) {
    Write-Host "WINDOWS_CERTIFICATE_PFX_BASE64 is not set; leaving the preview unsigned."
    exit 0
}

if ([string]::IsNullOrWhiteSpace($env:WINDOWS_CERTIFICATE_PASSWORD)) {
    throw "WINDOWS_CERTIFICATE_PASSWORD is required when a PFX is supplied."
}

$tempDir = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { $env:TEMP }
$pfx = Join-Path $tempDir "lekhok-signing.pfx"
[IO.File]::WriteAllBytes($pfx, [Convert]::FromBase64String($pfxBase64))

$signtool = (Get-Command signtool.exe -ErrorAction SilentlyContinue).Source
if (-not $signtool) {
    $kits = "${env:ProgramFiles(x86)}\Windows Kits\10\bin"
    $signtool = Get-ChildItem $kits -Filter signtool.exe -Recurse -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -match '\\x64\\' } |
        Sort-Object FullName -Descending |
        Select-Object -First 1 -ExpandProperty FullName
}
if (-not $signtool) {
    throw "signtool.exe was not found on this runner."
}

$targets = @()
if (-not [string]::IsNullOrWhiteSpace($Path)) {
    if (-not (Test-Path $Path)) {
        throw "Tauri asked to sign a missing file: $Path"
    }
    $targets += (Resolve-Path $Path).Path
}
else {
    $portable = Join-Path $srcTauri "target\release\lekhok-desktop.exe"
    if (Test-Path $portable) {
        $targets += (Resolve-Path $portable).Path
    }
    $installer = Get-ChildItem (Join-Path $srcTauri "target\release\bundle\nsis\*.exe") `
        -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($installer) {
        $targets += $installer.FullName
    }
}
if ($targets.Count -eq 0) {
    throw "No Windows binaries were found to sign."
}

try {
    foreach ($target in $targets) {
        Write-Host "Signing $target"
        & $signtool sign /fd SHA256 /f $pfx /p $env:WINDOWS_CERTIFICATE_PASSWORD `
            /tr "http://timestamp.digicert.com" /td SHA256 $target
        if ($LASTEXITCODE -ne 0) {
            throw "signtool failed for $target"
        }
    }
}
finally {
    Remove-Item $pfx -Force -ErrorAction SilentlyContinue
}
