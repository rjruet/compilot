# Build liblekhok_llama.so for Android from a pinned llama.cpp checkout.
#
# The model file is not bundled. Build a .lekhokmodel pack from a GGUF with
# scripts/build-model-pack.ps1, import it on the device, and select it.
#
# This script is a host build step: the output .so files are packaged from
# android/app/src/main/jniLibs, so the Gradle build needs no NDK/CMake.
param(
    [string]$LlamaDir = "",
    [string[]]$Abis = @("x86_64", "arm64-v8a"),
    [string]$Ndk = "",
    [switch]$Clean
)

$ErrorActionPreference = "Continue"
$root = Split-Path -Parent $PSScriptRoot
$sdk = Join-Path $env:LOCALAPPDATA "Android\Sdk"
if ([string]::IsNullOrWhiteSpace($Ndk)) {
    $candidates = Get-ChildItem (Join-Path $sdk "ndk") -Directory -ErrorAction SilentlyContinue |
        Sort-Object Name -Descending
    if (-not $candidates) { throw "Android NDK not found under $sdk\ndk" }
    $Ndk = $candidates[0].FullName
}
$cmakeBin = Join-Path $sdk "cmake\3.22.1\bin"
$cmake = Join-Path $cmakeBin "cmake.exe"
$ninja = Join-Path $cmakeBin "ninja.exe"
if (-not (Test-Path -LiteralPath $cmake)) { throw "cmake not found: $cmake" }
if (-not (Test-Path -LiteralPath $ninja)) { throw "ninja not found: $ninja" }
if ([string]::IsNullOrWhiteSpace($LlamaDir)) {
    # Default to a checkout next to the repository, e.g.
    # C:\My_Java_Home\keyboard\llama.cpp-v1 at tag v1.0.0.
    $LlamaDir = Join-Path (Split-Path -Parent (Split-Path -Parent $PSScriptRoot)) "llama.cpp-v1"
}
if (-not (Test-Path -LiteralPath (Join-Path $LlamaDir "include\llama.h"))) {
    throw "llama.cpp not found at $LlamaDir; clone tag v1.0.0 and pass -LlamaDir if needed"
}
$env:PATH = "$cmakeBin;$env:PATH"

$cpp = Join-Path $root "android\app\src\main\cpp"
foreach ($abi in $Abis) {
    $build = Join-Path $root "android\.llama-build\$abi"
    if ($Clean -and (Test-Path -LiteralPath $build)) {
        Remove-Item -LiteralPath $build -Recurse -Force
    }
    Write-Host "=== Building liblekhok_llama.so for $abi ==="
    & $cmake -S $cpp -B $build -G Ninja `
        "-DCMAKE_TOOLCHAIN_FILE=$Ndk\build\cmake\android.toolchain.cmake" `
        "-DANDROID_ABI=$abi" `
        "-DANDROID_PLATFORM=android-26" `
        "-DCMAKE_BUILD_TYPE=Release" `
        "-DCMAKE_MAKE_PROGRAM=$ninja" `
        "-DLLAMA_DIR=$LlamaDir"
    if ($LASTEXITCODE -ne 0) { throw "configure failed for $abi" }

    & $cmake --build $build --config Release
    if ($LASTEXITCODE -ne 0) { throw "build failed for $abi" }

    $library = Get-ChildItem -LiteralPath $build -Recurse -Filter "liblekhok_llama.so" |
        Select-Object -First 1
    if (-not $library) { throw "liblekhok_llama.so not produced for $abi" }

    # Keep the committed jniLibs small; Gradle would strip this again anyway.
    $strip = Join-Path $Ndk "toolchains\llvm\prebuilt\windows-x86_64\bin\llvm-strip.exe"
    if (Test-Path -LiteralPath $strip) {
        & $strip --strip-unneeded $library.FullName
        if ($LASTEXITCODE -ne 0) { throw "llvm-strip failed for $abi" }
    }

    $destination = Join-Path $root "android\app\src\main\jniLibs\$abi"
    New-Item -ItemType Directory -Force -Path $destination | Out-Null
    Copy-Item -LiteralPath $library.FullName -Destination (Join-Path $destination "liblekhok_llama.so") -Force
    Write-Host "  -> $(Join-Path $destination 'liblekhok_llama.so') ($($library.Length) bytes)"
}

Write-Host "Done. Rebuild the debug APK to package the new JNI libraries."
