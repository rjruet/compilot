# Build the pinned Windows x64 llama.cpp DLLs bundled with Lekhok.
#
# For the Vulkan runtime, the upstream b12359 pre-release is built from the
# same commit; fetch it with scripts/fetch-windows-llama-vulkan.ps1 instead of
# rebuilding it locally.
#
# The model file is not bundled. Build a .lekhokmodel pack from a GGUF with
# scripts/build-model-pack.ps1, import it in Settings, and select it.
#
# Requires a llama.cpp checkout at v1.0.0 / b1b770d, CMake, and Visual Studio
# 2022 with the x64 C++ tools. Exact DLL hashes depend on the host CPU and MSVC
# toolchain; SOURCE.txt records the hashes used by the committed bundle.
param(
    [string]$LlamaDir = "",
    [string]$Cmake = "",
    [switch]$Clean
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($LlamaDir)) {
    $LlamaDir = Join-Path (Split-Path -Parent (Split-Path -Parent $root)) 'llama.cpp-v1'
}
if ([string]::IsNullOrWhiteSpace($Cmake)) {
    $command = Get-Command cmake.exe -ErrorAction SilentlyContinue
    if ($null -ne $command) {
        $Cmake = $command.Source
    } else {
        $vsCmake = 'C:\Program Files\Microsoft Visual Studio\2022\Community\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin\cmake.exe'
        if (Test-Path -LiteralPath $vsCmake) { $Cmake = $vsCmake }
    }
}
if (-not (Test-Path -LiteralPath (Join-Path $LlamaDir 'include\llama.h'))) {
    throw "llama.cpp not found at $LlamaDir; pass -LlamaDir for the pinned checkout"
}
if ([string]::IsNullOrWhiteSpace($Cmake) -or -not (Test-Path -LiteralPath $Cmake)) {
    throw 'CMake not found; pass -Cmake with the path to cmake.exe'
}
$commit = (& git -C $LlamaDir rev-parse HEAD).Trim()
if ($commit -notlike 'b1b770d*') {
    throw "llama.cpp commit is $commit; expected b1b770d"
}

$build = Join-Path $root 'desktop\.llama-build\windows-x64'
if ($Clean -and (Test-Path -LiteralPath $build)) {
    Remove-Item -LiteralPath $build -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $build | Out-Null

& $Cmake -S $LlamaDir -B $build -G 'Visual Studio 17 2022' -A x64 `
    -DCMAKE_BUILD_TYPE=Release `
    -DBUILD_SHARED_LIBS=ON `
    -DLLAMA_BUILD_TESTS=OFF `
    -DLLAMA_BUILD_EXAMPLES=OFF `
    -DLLAMA_BUILD_SERVER=OFF
if ($LASTEXITCODE -ne 0) { throw 'CMake configure failed' }

& $Cmake --build $build --config Release --target llama ggml ggml-base ggml-cpu
if ($LASTEXITCODE -ne 0) { throw 'llama.cpp build failed' }

$destination = Join-Path $root 'desktop\src-tauri\resources\runtime\llama.cpp-v1.0.0-b1b770d'
New-Item -ItemType Directory -Force -Path $destination | Out-Null
foreach ($name in @('ggml-base.dll', 'ggml-cpu.dll', 'ggml.dll', 'llama.dll')) {
    $source = Join-Path $build "bin\Release\$name"
    if (-not (Test-Path -LiteralPath $source)) { throw "build output missing: $source" }
    Copy-Item -LiteralPath $source -Destination (Join-Path $destination $name) -Force
    $hash = (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash
    Write-Host "  $name $hash"
}
Write-Host 'Done. Rebuild the desktop installer to package the refreshed runtime.'
