# Fails when the Android keyboard gains a network permission or cleartext traffic.
# The assistant may use a separately installed model pack, but the keyboard
# process itself stays offline.

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$manifestPath = Join-Path $root "android\app\src\main\AndroidManifest.xml"
if (-not (Test-Path -LiteralPath $manifestPath)) {
    throw "AndroidManifest.xml not found: $manifestPath"
}

$manifest = Get-Content -LiteralPath $manifestPath -Raw
$forbidden = @(
    "android.permission.INTERNET",
    "android.permission.ACCESS_NETWORK_STATE",
    "android.permission.ACCESS_WIFI_STATE"
)

foreach ($permission in $forbidden) {
    if ($manifest.Contains($permission)) {
        throw "Privacy regression: $permission is declared in AndroidManifest.xml"
    }
}

if ($manifest -match 'android:usesCleartextTraffic\s*=\s*"true"') {
    throw "Privacy regression: usesCleartextTraffic=true"
}

if (-not $manifest.Contains("android.permission.SYSTEM_ALERT_WINDOW")) {
    throw "Expected the optional overlay permission; update the privacy matrix if it was removed"
}

Write-Host "Android privacy check PASS: no network permission, no cleartext traffic, overlay permission is explicit."
