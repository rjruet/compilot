# Phase 8 dependency audit.
# Runs cargo-deny where available. A missing tool is reported as a pending job,
# never as a pass.
param(
    [switch]$RequireTool
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$manifests = @(
    "core/Cargo.toml",
    "core-ffi/Cargo.toml",
    "bench/Cargo.toml",
    "desktop/src-tauri/Cargo.toml",
    "windows-ime/Cargo.toml"
)

$deny = Get-Command cargo-deny -ErrorAction SilentlyContinue
if ($null -eq $deny) {
    $message = "cargo-deny is not installed. Install it with: cargo install cargo-deny --locked"
    if ($RequireTool) { throw $message }
    Write-Warning $message
    Write-Host "AUDIT: PENDING (tool missing)"
    exit 2
}

Push-Location $root
$failed = @()
try {
    foreach ($manifest in $manifests) {
        Write-Host "audit: $manifest"
        # --manifest-path is a global option in cargo-deny >= 0.22, so it must
        # precede the subcommand. deny.toml is discovered from the cwd.
        & $deny.Source --manifest-path $manifest check
        if ($LASTEXITCODE -ne 0) { $failed += $manifest }
    }
}
finally {
    Pop-Location
}

if ($failed.Count -gt 0) {
    Write-Host ("AUDIT: FAIL - " + ($failed -join ", "))
    exit 1
}
Write-Host "AUDIT: PASS"
