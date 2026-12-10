# Measure the pinned local model on CPU and Vulkan, then write a trace.
#
# Requires:
#   - an installed .lekhokmodel pack (build one with scripts/build-model-pack.ps1)
#   - the committed CPU and Vulkan runtime directories
#   - a GPU with a Vulkan driver for the Vulkan leg
#
# The probe runs in a real cargo test process, so the numbers include the
# pinned llama.cpp runtime, not a mock.
param(
    [Parameter(Mandatory = $true)][string]$ModelPack,
    [string]$CpuRuntime = "",
    [string]$VulkanRuntime = "",
    [string]$Out = ""
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($CpuRuntime)) {
    $CpuRuntime = Join-Path $root 'desktop\src-tauri\resources\runtime\llama.cpp-v1.0.0-b1b770d'
}
if ([string]::IsNullOrWhiteSpace($VulkanRuntime)) {
    $VulkanRuntime = Join-Path $root 'desktop\src-tauri\resources\runtime\llama.cpp-v1.0.0-b1b770d-vulkan'
}
if ([string]::IsNullOrWhiteSpace($Out)) {
    $date = Get-Date -Format 'yyyy-MM-dd'
    $Out = Join-Path $root "bench\traces\local-model-$date.json"
}
if (-not (Test-Path -LiteralPath $ModelPack -PathType Leaf)) {
    throw "model pack not found: $ModelPack"
}
if (-not (Test-Path -LiteralPath (Join-Path $CpuRuntime 'llama.dll'))) {
    throw "CPU runtime not found: $CpuRuntime"
}
if (-not (Test-Path -LiteralPath (Join-Path $VulkanRuntime 'ggml-vulkan.dll'))) {
    throw "Vulkan runtime not found: $VulkanRuntime"
}

function Invoke-Probe([string]$Backend) {
    Remove-Item Env:LEKHOK_LLAMA_DIR -ErrorAction SilentlyContinue
    Remove-Item Env:LEKHOK_LLAMA_VULKAN_DIR -ErrorAction SilentlyContinue
    $env:LEKHOK_TEST_MODEL_PACK = (Resolve-Path -LiteralPath $ModelPack).Path
    $env:LEKHOK_MEASURE_BACKEND = $Backend
    if (-not $env:LEKHOK_PROBE_RUNS) { $env:LEKHOK_PROBE_RUNS = '3' }
    if ($Backend -eq 'vulkan') {
        $env:LEKHOK_LLAMA_VULKAN_DIR = (Resolve-Path -LiteralPath $VulkanRuntime).Path
    } else {
        $env:LEKHOK_LLAMA_DIR = (Resolve-Path -LiteralPath $CpuRuntime).Path
    }
    Write-Host "Measuring $Backend..."
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $output = & cargo test --manifest-path (Join-Path $root 'desktop\src-tauri\Cargo.toml') `
        native_runtime_perf_probe -- --ignored --nocapture --test-threads=1 2>&1
    $exit = $LASTEXITCODE
    $ErrorActionPreference = $previous
    $output | ForEach-Object { Write-Host $_ }
    if ($exit -ne 0) {
        throw "probe failed for $Backend (exit $exit)"
    }
    $line = $output | Where-Object { $_ -match 'PROBE (\{.*\})\s*$' } | Select-Object -Last 1
    if (-not $line) {
        throw "probe produced no PROBE line for $Backend"
    }
    $json = [regex]::Match($line, 'PROBE (\{.*\})\s*$').Groups[1].Value
    return ($json | ConvertFrom-Json)
}

$cpu = Invoke-Probe 'cpu'
$vulkan = Invoke-Probe 'vulkan'

$model = Get-Item -LiteralPath $ModelPack
$gpu = Get-CimInstance Win32_VideoController |
    Where-Object { $_.Name -notmatch 'Virtual|Basic' } |
    Select-Object -First 1
$os = Get-CimInstance Win32_OperatingSystem
$trace = [ordered]@{
    date = (Get-Date -Format 'yyyy-MM-dd')
    host = [ordered]@{
        os = "$($os.Caption) $($os.Version)"
        cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name)
        gpu = if ($gpu) { $gpu.Name } else { 'unknown' }
        gpu_driver = if ($gpu) { $gpu.DriverVersion } else { 'unknown' }
    }
    runtime = [ordered]@{
        version = 'v1.0.0'
        commit = 'b1b770d'
        source = 'llama.cpp b12359 pre-release, Windows x64 Vulkan asset'
        asset_sha256 = 'e8d18c6e4210cca87e7307c2ea78363ac8d158e4e1397358ec96ab70b53a0d5e'
    }
    model = [ordered]@{
        file = $model.Name
        bytes = $model.Length
        sha256 = (Get-FileHash -LiteralPath $ModelPack -Algorithm SHA256).Hash.ToLowerInvariant()
    }
    runs = @($cpu, $vulkan)
}
$dir = Split-Path -Parent $Out
if (-not (Test-Path -LiteralPath $dir)) {
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
}
[System.IO.File]::WriteAllText(
    $Out,
    (($trace | ConvertTo-Json -Depth 6) + "`r`n"),
    (New-Object System.Text.UTF8Encoding($false))
)
Write-Host "Trace written to $Out"
$cpuFirst = $cpu.warm_first_token_ms
$vulkanFirst = $vulkan.warm_first_token_ms
Write-Host ("CPU warm first token: {0} ms, {1} tok/s" -f $cpuFirst, $cpu.decode_tok_per_s)
Write-Host ("Vulkan warm first token: {0} ms, {1} tok/s" -f $vulkanFirst, $vulkan.decode_tok_per_s)
