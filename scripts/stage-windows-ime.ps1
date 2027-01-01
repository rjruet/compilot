# Stage the legacy Windows TSF IME for optional manual developer testing only.
# Lekhok no longer bundles, stages, registers or installs TSF from the desktop
# build; tauri.conf.json and the NSIS installer contain no TSF payload or hooks.
param(
    [string]$Destination = ""
)

$ErrorActionPreference = "Stop"

# GitHub's `powershell -NoProfile` step has been observed without the
# Microsoft.PowerShell.Utility module, which makes Get-FileHash unavailable.
# Use .NET directly so the installer build does not depend on cmdlet autoload.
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
if ([string]::IsNullOrWhiteSpace($Destination)) {
    $Destination = Join-Path $root "windows-ime\target\legacy-payload"
}
$cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
if (-not (Test-Path $cargo)) { $cargo = "cargo" }

Push-Location $root
try {
    # Cargo writes progress to stderr. With ErrorActionPreference=Stop, a cold
    # cache turns the first "Compiling ..." line into a terminating PowerShell
    # error even when the build succeeds. Capture the real exit code instead.
    $previousPreference = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        & $cargo build --release --manifest-path windows-ime/Cargo.toml
        $buildExit = $LASTEXITCODE
    }
    finally {
        $ErrorActionPreference = $previousPreference
    }
    if ($buildExit -ne 0) { throw "windows-ime release build failed" }
}
finally {
    Pop-Location
}

$dll = Join-Path $root "windows-ime\target\release\lekhok_ime.dll"
if (-not (Test-Path -LiteralPath $dll -PathType Leaf)) {
    throw "release DLL not found: $dll"
}

New-Item -ItemType Directory -Force -Path $Destination | Out-Null
Get-ChildItem -LiteralPath $Destination -Force | Remove-Item -Recurse -Force
Copy-Item -LiteralPath $dll -Destination (Join-Path $Destination "lekhok_ime.dll") -Force
Copy-Item -LiteralPath (Join-Path $root "windows-ime\scripts\install.ps1") -Destination $Destination -Force
Copy-Item -LiteralPath (Join-Path $root "windows-ime\scripts\uninstall.ps1") -Destination $Destination -Force
Copy-Item -LiteralPath (Join-Path $root "windows-ime\scripts\status.ps1") -Destination $Destination -Force

$hash = Get-Sha256Hex (Join-Path $Destination "lekhok_ime.dll")
Write-Host "Legacy TSF payload staged for manual testing only (not bundled): $Destination"
Write-Host "  lekhok_ime.dll SHA256: $hash"
