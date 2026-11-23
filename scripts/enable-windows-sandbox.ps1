# Enable Windows Sandbox for Gate 1. Must be run elevated.
# Writes a short log so the non-elevated session can read the result.
$ErrorActionPreference = "Stop"
$log = Join-Path $env:TEMP "lekhok-enable-sandbox.log"
$feature = "Containers-DisposableClientVM"

try {
    $state = (Get-WindowsOptionalFeature -Online -FeatureName $feature).State
    "feature=$feature state=$state" | Set-Content -LiteralPath $log -Encoding utf8

    if ($state -eq "Enabled") {
        "already-enabled" | Add-Content -LiteralPath $log -Encoding utf8
        exit 0
    }

    $result = Enable-WindowsOptionalFeature -Online -FeatureName $feature -All -NoRestart
    "restartNeeded=$($result.RestartNeeded)" | Add-Content -LiteralPath $log -Encoding utf8
    "enabled" | Add-Content -LiteralPath $log -Encoding utf8
    exit 0
}
catch {
    $_ | Out-String | Add-Content -LiteralPath $log -Encoding utf8
    exit 1
}
