# Prepare a disposable Windows Sandbox for Gate 1.
# Creates a staging folder, copies the installer and test harness, and writes
# a .wsb configuration. Run after Windows Sandbox has been enabled + rebooted.
param(
    [string]$Stage = (Join-Path $env:TEMP "lekhok-gate1")
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$config = Get-Content (Join-Path $root "desktop/src-tauri/tauri.conf.json") -Raw | ConvertFrom-Json
$version = $config.version
$installer = Join-Path $root "desktop/src-tauri/target/release/bundle/nsis/Lekhok_${version}_x64-setup.exe"
if (-not (Test-Path -LiteralPath $installer -PathType Leaf)) {
    throw "Installer not found: $installer. Run 'npx tauri build' in desktop first."
}

$installerDir = Join-Path $Stage "installer"
$outputDir = Join-Path $Stage "output"
if (Test-Path -LiteralPath $Stage) { Remove-Item -LiteralPath $Stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $installerDir, $outputDir | Out-Null

Copy-Item -LiteralPath $installer -Destination $installerDir -Force
Copy-Item -LiteralPath (Join-Path $root "scripts/gate1-sandbox.ps1") -Destination $installerDir -Force
Copy-Item -LiteralPath (Join-Path $root "windows-ime/scripts/status.ps1") -Destination $installerDir -Force
(Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash |
    Set-Content -LiteralPath (Join-Path $installerDir "expected-sha256.txt") -Encoding ascii

$wsb = @"
<Configuration>
  <MappedFolders>
    <MappedFolder>
      <HostFolder>$installerDir</HostFolder>
      <SandboxFolder>C:\Gate1\installer</SandboxFolder>
      <ReadOnly>true</ReadOnly>
    </MappedFolder>
    <MappedFolder>
      <HostFolder>$outputDir</HostFolder>
      <SandboxFolder>C:\Gate1\output</SandboxFolder>
      <ReadOnly>false</ReadOnly>
    </MappedFolder>
  </MappedFolders>
  <LogonCommand>
    <Command>powershell.exe -NoProfile -ExecutionPolicy Bypass -File C:\Gate1\installer\gate1-sandbox.ps1</Command>
  </LogonCommand>
</Configuration>
"@
$wsbPath = Join-Path $Stage "gate1.wsb"
$wsb | Set-Content -LiteralPath $wsbPath -Encoding ascii

Write-Host "Gate 1 sandbox prepared."
Write-Host "  installer: $installer"
Write-Host "  stage:     $Stage"
Write-Host "  launch:    $wsbPath"
Write-Host "  output:    $outputDir"
Write-Host "After the sandbox closes, read gate1-report.json and gate1-transcript.txt."
