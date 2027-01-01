<#
.SYNOPSIS
    Remove the legacy Lekhok TSF input tips/flags for the current user without admin.

.DESCRIPTION
    Lekhok no longer installs a Windows TSF/system keyboard. This optional cleanup
    removes the three legacy Lekhok input tips from the current user's Windows
    language list and the per-user HKCU TSF enable flags. It does not elevate or
    modify HKLM. Leftover machine-wide TSF registration is inert
    once the tips are removed; full HKLM cleanup remains the optional legacy
    administrator uninstaller (windows-ime/scripts/uninstall.ps1).
#>
[CmdletBinding()]
param(
    [switch]$DryRun
)

$ErrorActionPreference = 'Stop'
$Clsid = '{6F3B0A52-7E4C-4A57-9E3B-2D7C1A9F4B61}'
$Profiles = @(
    '{9C2E4D71-3B5A-4F08-A6D2-8E1B7C5F0A93}',
    '{B47D2E19-6A83-4C05-9F1D-3E8A5C7B2D64}',
    '{D5A7C2E1-4B96-4F38-8A1D-7C3E9B5F2A64}'
)
$LangTag = 'en-US'
$Tips = $Profiles | ForEach-Object { "0409:$Clsid$_" }

Write-Host 'Legacy Lekhok TSF user cleanup (no administrator rights required)'
if ($DryRun) { Write-Host 'Dry run: no changes will be made.' }

$removedTips = 0
$changed = $false
try {
    $list = Get-WinUserLanguageList
    foreach ($language in @($list)) {
        if ($language.LanguageTag -ne $LangTag) { continue }
        foreach ($tip in $Tips) {
            if ($language.InputMethodTips.Contains($tip)) {
                Write-Host "  remove input tip: $tip"
                if (-not $DryRun) {
                    $language.InputMethodTips.Remove($tip) | Out-Null
                    $changed = $true
                }
                $removedTips += 1
            }
        }
    }
    if ($changed) {
        Set-WinUserLanguageList $list -Force -WarningAction SilentlyContinue
        Start-Sleep -Milliseconds 300
    }
} catch {
    Write-Host "  [warn] could not update the language list: $($_.Exception.Message)"
}

$removedFlags = 0
foreach ($profile in $Profiles) {
    $key = "HKCU:\Software\Microsoft\CTF\TIP\$Clsid\LanguageProfile\0x00000409\$profile"
    if (Test-Path -LiteralPath $key) {
        Write-Host "  remove HKCU enable flag: $key"
        if (-not $DryRun) {
            Remove-Item -LiteralPath $key -Recurse -Force -ErrorAction SilentlyContinue
        }
        $removedFlags += 1
    }
}
$hkcuTip = "HKCU:\Software\Microsoft\CTF\TIP\$Clsid"
if (Test-Path -LiteralPath $hkcuTip) {
    Write-Host "  remove HKCU TSF tree: $hkcuTip"
    if (-not $DryRun) {
        Remove-Item -LiteralPath $hkcuTip -Recurse -Force -ErrorAction SilentlyContinue
    }
}
$hkcuClsid = "HKCU:\Software\Classes\CLSID\$Clsid"
if (Test-Path -LiteralPath $hkcuClsid) {
    Write-Host "  remove HKCU CLSID override: $hkcuClsid"
    if (-not $DryRun) {
        Remove-Item -LiteralPath $hkcuClsid -Recurse -Force -ErrorAction SilentlyContinue
    }
}

$hklmTip = "HKLM:\Software\Microsoft\CTF\TIP\$Clsid"
if (Test-Path -LiteralPath $hklmTip) {
    Write-Host '  note: legacy HKLM TSF registration is present but no longer listed in your input tips.'
    Write-Host '        It is inert; remove it once with windows-ime\scripts\uninstall.ps1 only if you choose to elevate.'
}

$summaryVerb = if ($DryRun) { "would remove" } else { "removed" }
Write-Host "Done: $summaryVerb $removedTips input tip(s) and $removedFlags per-user profile flag(s)."
if ($DryRun) { exit 0 }
exit 0
