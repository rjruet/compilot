<#
.SYNOPSIS
    Report the state of the Lekhok Windows TSF text service.

.DESCRIPTION
    Read-only. Shows the installed DLL, the HKLM COM registration, the Avro and
    UniBijoy TSF profiles, their per-user Enable flags, and the current Windows
    input tips. Always exits with code 0.
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Continue'

$Clsid = '{6F3B0A52-7E4C-4A57-9E3B-2D7C1A9F4B61}'
$AvroProfile = '{9C2E4D71-3B5A-4F08-A6D2-8E1B7C5F0A93}'
$UniBijoyProfile = '{B47D2E19-6A83-4C05-9F1D-3E8A5C7B2D64}'
$EnglishProfile = '{D5A7C2E1-4B96-4F38-8A1D-7C3E9B5F2A64}'
$LangId = '0x00000409'
$LangTag = 'en-US'

function Test-SameFile {
    param([string]$Left, [string]$Right)
    if ([string]::IsNullOrWhiteSpace($Left) -or [string]::IsNullOrWhiteSpace($Right)) {
        return $false
    }
    $a = [Environment]::ExpandEnvironmentVariables($Left.Trim().Trim('"'))
    $b = [Environment]::ExpandEnvironmentVariables($Right.Trim().Trim('"'))
    try { $a = [IO.Path]::GetFullPath($a) } catch { }
    try { $b = [IO.Path]::GetFullPath($b) } catch { }
    return [string]::Equals($a.TrimEnd('\'), $b.TrimEnd('\'), [StringComparison]::OrdinalIgnoreCase)
}

Write-Host 'Lekhok Windows TSF IME - status'
Write-Host '================================'
Write-Host ''

if ([string]::IsNullOrWhiteSpace($env:LOCALAPPDATA)) {
    Write-Host 'LOCALAPPDATA is not set; the install directory cannot be resolved.'
    exit 0
}

$installDir = Join-Path $env:LOCALAPPDATA 'Lekhok\IME'
$dll = Join-Path $installDir 'lekhok_ime.dll'
$inprocKey = "HKLM:\Software\Classes\CLSID\$Clsid\InProcServer32"
$hklmTip = "HKLM:\Software\Microsoft\CTF\TIP\$Clsid"
$hkcuTip = "HKCU:\Software\Microsoft\CTF\TIP\$Clsid"

Write-Host 'DLL'
if (Test-Path -LiteralPath $dll -PathType Leaf) {
    $file = Get-Item -LiteralPath $dll
    Write-Host "  Path:   $dll"
    Write-Host "  State:  installed ($($file.Length) bytes, modified $($file.LastWriteTime.ToString('yyyy-MM-dd HH:mm:ss')))"
} else {
    Write-Host "  Path:   $dll"
    Write-Host '  State:  missing'
}

Write-Host ''
Write-Host 'COM registration (HKLM, machine-wide)'
$inproc = Get-Item -LiteralPath $inprocKey -ErrorAction SilentlyContinue
if ($null -eq $inproc) {
    Write-Host "  InProcServer32: missing  ($inprocKey)"
} else {
    $registeredPath = [string]$inproc.GetValue('')
    $threading = [string]$inproc.GetValue('ThreadingModel')
    $matches = if (Test-SameFile -Left $registeredPath -Right $dll) { 'yes' } else { 'no' }
    Write-Host '  InProcServer32: present'
    Write-Host "  DLL:            $registeredPath"
    Write-Host "  ThreadingModel: $threading"
    Write-Host "  Matches install: $matches"
}

Write-Host ''
Write-Host 'TSF language profiles (HKLM registration)'
foreach ($item in @(
    @{ Name = 'Avro phonetic'; Guid = $AvroProfile },
    @{ Name = 'UniBijoy'; Guid = $UniBijoyProfile },
    @{ Name = 'English suggestions'; Guid = $EnglishProfile }
)) {
    $key = "HKLM:\Software\Microsoft\CTF\TIP\$Clsid\LanguageProfile\$LangId\$($item.Guid)"
    $profile = Get-Item -LiteralPath $key -ErrorAction SilentlyContinue
    if ($null -eq $profile) {
        Write-Host "  $($item.Name): missing  ($($item.Guid))"
        continue
    }
    $description = [string]$profile.GetValue('Description')
    $enabled = $profile.GetValue('Enable')
    Write-Host "  $($item.Name): present  ($($item.Guid))"
    Write-Host "    Description: $description"
    Write-Host "    HKLM Enable: $enabled"
}

Write-Host ''
Write-Host 'Per-user flags (HKCU)'
foreach ($item in @(
    @{ Name = 'Avro phonetic'; Guid = $AvroProfile },
    @{ Name = 'UniBijoy'; Guid = $UniBijoyProfile },
    @{ Name = 'English suggestions'; Guid = $EnglishProfile }
)) {
    $key = "HKCU:\Software\Microsoft\CTF\TIP\$Clsid\LanguageProfile\$LangId\$($item.Guid)"
    $profile = Get-Item -LiteralPath $key -ErrorAction SilentlyContinue
    if ($null -eq $profile) {
        Write-Host "  $($item.Name): missing"
    } else {
        $enabled = $profile.GetValue('Enable')
        Write-Host "  $($item.Name): Enable=$enabled"
    }
}

Write-Host ''
Write-Host "Input tips ($LangTag)"
try {
    $list = Get-WinUserLanguageList
    $english = @($list | Where-Object { $_.LanguageTag -eq $LangTag })
    if ($english.Count -eq 0) {
        Write-Host "  $LangTag is not in the user's language list."
    } else {
        $tips = @($english[0].InputMethodTips)
        if ($tips.Count -eq 0) {
            Write-Host '  (no input tips)'
        }
        foreach ($tip in $tips) {
            $label = ''
            if ($tip -match [regex]::Escape($AvroProfile)) { $label = '  [Lekhok Avro phonetic]' }
            elseif ($tip -match [regex]::Escape($UniBijoyProfile)) { $label = '  [Lekhok UniBijoy]' }
            elseif ($tip -match [regex]::Escape($EnglishProfile)) { $label = '  [Lekhok English suggestions]' }
            elseif ($tip -match [regex]::Escape($Clsid)) { $label = '  [Lekhok]' }
            Write-Host "  $tip$label"
        }
    }
} catch {
    Write-Host "  Could not read the language list: $($_.Exception.Message)"
}

Write-Host ''
$comOk = ($null -ne $inproc) -and (Test-SameFile -Left ([string]$inproc.GetValue('')) -Right $dll)
$profilesOk = (Test-Path -LiteralPath "HKLM:\Software\Microsoft\CTF\TIP\$Clsid\LanguageProfile\$LangId\$AvroProfile") -and
    (Test-Path -LiteralPath "HKLM:\Software\Microsoft\CTF\TIP\$Clsid\LanguageProfile\$LangId\$UniBijoyProfile") -and
    (Test-Path -LiteralPath "HKLM:\Software\Microsoft\CTF\TIP\$Clsid\LanguageProfile\$LangId\$EnglishProfile")
if ($comOk -and $profilesOk) {
    Write-Host 'Summary: registered machine-wide and installed for this user.'
} else {
    Write-Host 'Summary: not fully installed. Run install.ps1 -Build -Force.'
}

exit 0
