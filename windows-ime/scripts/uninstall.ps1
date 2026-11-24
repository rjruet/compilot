<#
.SYNOPSIS
    Remove the Lekhok Windows TSF text service.

.DESCRIPTION
    Removes the Avro phonetic, Bijoy Classic Unicode, and English suggestions
    profiles from the current user's input list, unregisters the DLL from HKLM
    (one UAC prompt), removes leftover per-user TSF flags, and deletes only
    %LOCALAPPDATA%\Lekhok\IME.

    Other Lekhok data under %LOCALAPPDATA%\Lekhok is kept.

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File windows-ime\scripts\uninstall.ps1
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'

$nativePreference = Get-Variable -Name PSNativeCommandUseErrorActionPreference -ErrorAction SilentlyContinue
if ($null -ne $nativePreference) {
    $PSNativeCommandUseErrorActionPreference = $false
}

$Clsid = '{6F3B0A52-7E4C-4A57-9E3B-2D7C1A9F4B61}'
$AvroProfile = '{9C2E4D71-3B5A-4F08-A6D2-8E1B7C5F0A93}'
$UniBijoyProfile = '{B47D2E19-6A83-4C05-9F1D-3E8A5C7B2D64}'
$EnglishProfile = '{D5A7C2E1-4B96-4F38-8A1D-7C3E9B5F2A64}'
$LangId = '0x00000409'
$LangTag = 'en-US'

function Get-NativeRegsvr32 {
    $systemRoot = if ($env:SystemRoot) { $env:SystemRoot } else { $env:windir }
    if (-not [Environment]::Is64BitProcess) {
        $sysnative = Join-Path $systemRoot 'Sysnative\regsvr32.exe'
        if (Test-Path -LiteralPath $sysnative -PathType Leaf) {
            return $sysnative
        }
        throw 'This is a 32-bit PowerShell session and the 64-bit regsvr32.exe is not reachable. Start 64-bit PowerShell and rerun this script.'
    }
    $regsvr = Join-Path $systemRoot 'System32\regsvr32.exe'
    if (-not (Test-Path -LiteralPath $regsvr -PathType Leaf)) {
        throw "64-bit regsvr32.exe was not found at $regsvr."
    }
    return $regsvr
}

function Invoke-Unregistration {
    param([string]$Dll)
    $regsvr = Get-NativeRegsvr32
    $isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
        [Security.Principal.WindowsBuiltInRole]::Administrator)
    if ($isAdmin) {
        & $regsvr /u /s $Dll
        $exit = $LASTEXITCODE
        if ($null -eq $exit) { $exit = 0 }
        return $exit
    }
    Write-Host 'TSF unregistration is machine-wide; Windows will ask for administrator approval.'
    try {
        $process = Start-Process -FilePath $regsvr -ArgumentList @('/u', '/s', $Dll) -Verb RunAs -Wait -PassThru
        return $process.ExitCode
    } catch {
        Write-Host "  [warn] Administrator approval was not granted: $($_.Exception.Message)" -ForegroundColor Yellow
        return 1
    }
}

function Remove-LekhokInputTips {
    $tips = @(
        "0409:$Clsid$AvroProfile",
        "0409:$Clsid$UniBijoyProfile",
        "0409:$Clsid$EnglishProfile"
    )
    try {
        $list = Get-WinUserLanguageList
        $changed = $false
        foreach ($language in @($list)) {
            if ($language.LanguageTag -ne $LangTag) { continue }
            foreach ($tip in $tips) {
                while ($language.InputMethodTips.Contains($tip)) {
                    [void]$language.InputMethodTips.Remove($tip)
                    $changed = $true
                }
            }
        }
        if ($changed) {
            Set-WinUserLanguageList $list -Force -WarningAction SilentlyContinue
            Write-Host "  [done] Removed the Lekhok profiles from $LangTag."
        } else {
            Write-Host "  [skip] No Lekhok profiles in $LangTag."
        }
    } catch {
        Write-Host "  [warn] Could not update the language list: $($_.Exception.Message)" -ForegroundColor Yellow
    }
}

$failed = $false
$installDir = $null
if ([string]::IsNullOrWhiteSpace($env:LOCALAPPDATA)) {
    Write-Host 'LOCALAPPDATA is not set; cannot locate the per-user install directory.' -ForegroundColor Red
    exit 1
}

$installDir = [IO.Path]::GetFullPath((Join-Path $env:LOCALAPPDATA 'Lekhok\IME'))
$dll = Join-Path $installDir 'lekhok_ime.dll'

Write-Host 'Lekhok Windows TSF IME uninstall'
Write-Host '================================'

Remove-LekhokInputTips

if (Test-Path -LiteralPath $dll -PathType Leaf) {
    $regsvrExit = Invoke-Unregistration -Dll $dll
    if ($regsvrExit -eq 0) {
        Write-Host '  [done] DLL unregistered.'
    } else {
        Write-Host "  [warn] regsvr32 /u returned $regsvrExit. Removing the remaining keys anyway." -ForegroundColor Yellow
        $failed = $true
    }
} else {
    Write-Host "  [skip] DLL not installed: $dll"
}

# The DLL's DllUnregisterServer removes the HKLM TIP tree and the CLSID. If it
# did not run, leave a clear manual command instead of silently pretending the
# machine is clean.
if (Test-Path -LiteralPath "HKLM:\Software\Classes\CLSID\$Clsid") {
    Write-Host "  [warn] HKLM CLSID is still present: HKLM\Software\Classes\CLSID\$Clsid" -ForegroundColor Yellow
    Write-Host '         Run an elevated prompt and execute:'
    Write-Host "         reg delete ""HKLM\Software\Classes\CLSID\$Clsid"" /f"
    Write-Host "         reg delete ""HKLM\Software\Microsoft\CTF\TIP\$Clsid"" /f"
    $failed = $true
} else {
    Write-Host '  [done] HKLM CLSID removed.'
}

foreach ($profile in @($AvroProfile, $UniBijoyProfile, $EnglishProfile)) {
    $key = "HKCU:\Software\Microsoft\CTF\TIP\$Clsid\LanguageProfile\$LangId\$profile"
    if (Test-Path -LiteralPath $key) {
        Remove-Item -LiteralPath $key -Recurse -Force -ErrorAction SilentlyContinue
    }
}
Remove-Item -LiteralPath "HKCU:\Software\Classes\CLSID\$Clsid" -Recurse -Force -ErrorAction SilentlyContinue
$hkcuTip = "HKCU:\Software\Microsoft\CTF\TIP\$Clsid"
if (Test-Path -LiteralPath $hkcuTip) {
    Remove-Item -LiteralPath $hkcuTip -Recurse -Force -ErrorAction SilentlyContinue
    Write-Host '  [done] Removed the per-user TSF flags.'
}

# Refuse to recurse anywhere except the exact per-user IME directory.
$expectedInstallDir = [IO.Path]::GetFullPath((Join-Path $env:LOCALAPPDATA 'Lekhok\IME'))
$targetInstallDir = [IO.Path]::GetFullPath($installDir)
if (-not [string]::Equals($targetInstallDir, $expectedInstallDir, [StringComparison]::OrdinalIgnoreCase)) {
    Write-Host "  [fail] Refusing to remove '$targetInstallDir'." -ForegroundColor Red
    $failed = $true
} elseif (Test-Path -LiteralPath $installDir) {
    try {
        Remove-Item -LiteralPath $installDir -Recurse -Force
        Write-Host "  [done] Removed $installDir"
    } catch {
        Write-Host "  [fail] Could not remove $installDir. A running app may still hold the DLL." -ForegroundColor Red
        Write-Host '         Close text apps (or sign out and back in), then run uninstall.ps1 again.'
        Write-Host "         Details: $($_.Exception.Message)"
        $failed = $true
    }
} else {
    Write-Host "  [skip] $installDir is absent."
}

Write-Host ''
if ($failed) {
    Write-Host 'Uninstall is incomplete. Follow the warnings above, then rerun this script.' -ForegroundColor Red
    exit 1
}
Write-Host 'Lekhok Windows TSF IME uninstalled.' -ForegroundColor Green
Write-Host 'Sign out and back in if the input indicator still lists a Lekhok profile.'
exit 0
