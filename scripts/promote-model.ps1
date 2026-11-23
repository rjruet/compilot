# Phase 9 model promotion gate.
# Consumes an ablation report and refuses promotion on a top-1 regression.
# This script never deploys; it writes a canary plan for the release workflow.
param(
    [string]$Report = "bench/results/ablation.json",
    [int]$CanaryPercent = 5,
    [string]$Output = "bench/results/promotion-plan.json"
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path -LiteralPath $Report)) {
    throw "ablation report not found: $Report (run the ablation binary first)"
}
$data = Get-Content -LiteralPath $Report -Raw | ConvertFrom-Json
if (-not $data.gatePass) {
    throw "ablation gate failed; model must stay in shadow mode"
}
if ($data.top1Delta -lt -0.005) {
    throw "top-1 regressed by $($data.top1Delta); refusing promotion"
}
if ($CanaryPercent -lt 1 -or $CanaryPercent -gt 25) {
    throw "canary percent must be between 1 and 25"
}

$plan = [pscustomobject]@{
    schema = 1
    createdAt = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    model = $data.model
    modelVersion = $data.modelVersion
    baselineTop1 = $data.baselineTop1
    tier1Top1 = $data.tier1Top1
    top1Delta = $data.top1Delta
    canaryPercent = $CanaryPercent
    stages = @(
        [pscustomobject]@{ name = "shadow"; percent = 0; gate = "no UI change" },
        [pscustomobject]@{ name = "canary"; percent = $CanaryPercent; gate = "accuracy, latency, privacy" },
        [pscustomobject]@{ name = "full"; percent = 100; gate = "canary clean for 7 days" }
    )
    rollback = "return to Tier 0 and keep the previous model asset"
}
$directory = Split-Path -Parent $Output
if ($directory -and -not (Test-Path -LiteralPath $directory)) {
    New-Item -ItemType Directory -Path $directory | Out-Null
}
$plan | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $Output -Encoding utf8
Write-Host "PROMOTION PLAN: $Output (canary $CanaryPercent%)"
