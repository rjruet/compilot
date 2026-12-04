# Regenerate the UniFFI Kotlin bindings and the Android shared libraries.
#
# Usage (from anywhere):
#   powershell -ExecutionPolicy Bypass -File scripts/build-android-core.ps1
#
# Optional:
#   -Abis "x86_64"          build one ABI (default: all three)
#   -SkipBindings           keep the checked-in Kotlin file
#   -SkipAndroid            host build + bindings only (used by CI's sync check,
#                           which has no Android NDK); does not touch jniLibs
param(
    [string]$Abis = "arm64-v8a,armeabi-v7a,x86_64",
    [switch]$SkipBindings,
    [switch]$SkipAndroid
)

$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
if (-not (Test-Path $cargo)) {
    $cargo = "cargo"
}
if (-not $env:ANDROID_HOME) {
    $env:ANDROID_HOME = Join-Path $env:LOCALAPPDATA "Android\Sdk"
}

Push-Location (Join-Path $root "core-ffi")
try {
    Write-Host "Building the FFI library..."
    & $cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

    if (-not $SkipBindings) {
        Write-Host "Generating Kotlin bindings..."
        # --no-format keeps the output byte-identical whether or not ktlint is
        # installed, so the checked-in file can be verified by hash and by diff.
        & $cargo run --release --features cli --bin uniffi-bindgen -- generate `
            --library target/release/lekhok_core_ffi.dll `
            --language kotlin --out-dir target/generated/kotlin --no-format
        if ($LASTEXITCODE -ne 0) { throw "uniffi-bindgen failed" }

        $source = "target/generated/kotlin/com/lekhok/core/lekhok_core_ffi.kt"
        $destination = Join-Path $root "android/app/src/main/java/com/lekhok/core/lekhok_core_ffi.kt"
        New-Item -ItemType Directory -Force (Split-Path $destination) | Out-Null
        Copy-Item $source $destination -Force
        Write-Host "Bindings -> $destination"
    }

    if (-not $SkipAndroid) {
        $targetArgs = @("ndk")
        foreach ($abi in $Abis.Split(",")) {
            $targetArgs += @("-t", $abi.Trim())
        }
        $targetArgs += @("-o", (Join-Path $root "android/app/src/main/jniLibs"), "build", "--release")

        Write-Host "Building Android libraries: $Abis"
        & $cargo @targetArgs
        if ($LASTEXITCODE -ne 0) { throw "cargo ndk failed" }
    }
}
finally {
    Pop-Location
}

Write-Host "Done. Rebuild the APK with: android\gradlew.bat :app:assembleDebug"
