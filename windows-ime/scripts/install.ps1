<#
.SYNOPSIS
    Install the Lekhok Windows TSF text service for the current user.

.DESCRIPTION
    Copies lekhok_ime.dll to %LOCALAPPDATA%\Lekhok\IME, registers it with the
    64-bit regsvr32.exe, then adds the two Bengali profiles to the current
    user's input list.

    TSF registration itself is machine-wide and needs administrator approval
    (one UAC prompt). The input-list step is per-user and does not need
    elevation. Existing keyboard layouts are preserved.

.PARAMETER Build
    Run 'cargo build --release --manifest-path windows-ime/Cargo.toml' first.

.PARAMETER DebugBuild
    Use windows-ime\target\debug\lekhok_ime.dll instead of the release DLL.

.PARAMETER Force
    Reinstall even when the installed DLL is already identical, and clear a
    read-only flag on the installed file.

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File windows-ime\scripts\install.ps1 -Build

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File windows-ime\scripts\install.ps1 -Force
#>
[CmdletBinding()]
param(
    [switch]$Build,
    [switch]$DebugBuild,
    [switch]$Force
)

$ErrorActionPreference = 'Stop'

$nativePreference = Get-Variable -Name PSNativeCommandUseErrorActionPreference -ErrorAction SilentlyContinue
if ($null -ne $nativePreference) {
    $PSNativeCommandUseErrorActionPreference = $false
}

$Clsid = '{6F3B0A52-7E4C-4A57-9E3B-2D7C1A9F4B61}'
$AvroProfile = '{9C2E4D71-3B5A-4F08-A6D2-8E1B7C5F0A93}'
$UniBijoyProfile = '{B47D2E19-6A83-4C05-9F1D-3E8A5C7B2D64}'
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

function Get-HklmInProcPath {
    $key = Get-Item -LiteralPath $inprocKey -ErrorAction SilentlyContinue
    if ($null -eq $key) {
        return $null
    }
    $value = $key.GetValue('')
    if ($null -eq $value) {
        return $null
    }
    return [string]$value
}

function Invoke-Registration {
    param([string]$Dll)
    $regsvr = Get-NativeRegsvr32
    $isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
        [Security.Principal.WindowsBuiltInRole]::Administrator)

    if ($isAdmin) {
        Write-Host "Registering (already elevated): `"$regsvr`" /s `"$Dll`""
        & $regsvr /s $Dll
        $exit = $LASTEXITCODE
        if ($null -eq $exit) { $exit = 0 }
        return $exit
    }

    Write-Host 'TSF registration is machine-wide; Windows will ask for administrator approval.'
    Write-Host "  `"$regsvr`" /s `"$Dll`""
    try {
        $process = Start-Process -FilePath $regsvr -ArgumentList @('/s', $Dll) -Verb RunAs -Wait -PassThru
        return $process.ExitCode
    } catch {
        throw "Administrator approval was not granted, so the text service was not registered. $($_.Exception.Message)"
    }
}

function Add-LekhokInputTips {
    $tips = @(
        "0409:$Clsid$AvroProfile",
        "0409:$Clsid$UniBijoyProfile"
    )
    $list = Get-WinUserLanguageList
    $english = @($list | Where-Object { $_.LanguageTag -eq $LangTag })
    if ($english.Count -eq 0) {
        $english = @((New-WinUserLanguageList $LangTag)[0])
        $list.Add($english[0])
    }
    $language = $english[0]
    foreach ($tip in $tips) {
        if (-not ($language.InputMethodTips -contains $tip)) {
            $language.InputMethodTips.Add($tip)
        }
    }
    Set-WinUserLanguageList $list -Force -WarningAction SilentlyContinue
    Start-Sleep -Milliseconds 400

    $after = Get-WinUserLanguageList
    $afterEnglish = @($after | Where-Object { $_.LanguageTag -eq $LangTag })
    if ($afterEnglish.Count -eq 0) {
        return $false
    }
    foreach ($tip in $tips) {
        if (-not ($afterEnglish[0].InputMethodTips -contains $tip)) {
            return $false
        }
    }
    return $true
}

try {
    if ([string]::IsNullOrWhiteSpace($env:LOCALAPPDATA)) {
        throw 'LOCALAPPDATA is not set; the per-user install directory cannot be resolved.'
    }

    $repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
    $manifest = Join-Path $repoRoot 'windows-ime\Cargo.toml'
    $installDir = Join-Path $env:LOCALAPPDATA 'Lekhok\IME'
    $destination = Join-Path $installDir 'lekhok_ime.dll'
    $inprocKey = "HKLM:\Software\Classes\CLSID\$Clsid\InProcServer32"
    $hklmTip = "HKLM:\Software\Microsoft\CTF\TIP\$Clsid"
    $hkcuTip = "HKCU:\Software\Microsoft\CTF\TIP\$Clsid"

    if ($Build -and $DebugBuild) {
        throw '-Build and -DebugBuild cannot be combined.'
    }

    if ($Build) {
        if (-not (Test-Path -LiteralPath $manifest -PathType Leaf)) {
            throw "Cargo manifest not found: $manifest"
        }
        $cargo = (Get-Command cargo -ErrorAction SilentlyContinue).Source
        if ([string]::IsNullOrWhiteSpace($cargo)) {
            $fallback = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
            if (Test-Path -LiteralPath $fallback -PathType Leaf) {
                $cargo = $fallback
            }
        }
        if ([string]::IsNullOrWhiteSpace($cargo)) {
            throw 'cargo was not found in PATH or in $env:USERPROFILE\.cargo\bin.'
        }
        Write-Host 'Building the release DLL...'
        Push-Location -LiteralPath $repoRoot
        try {
            & $cargo build --release --manifest-path 'windows-ime/Cargo.toml'
            $buildExit = $LASTEXITCODE
        } finally {
            Pop-Location
        }
        if ($buildExit -ne 0) {
            throw "cargo build failed with exit code $buildExit."
        }
    }

    $configuration = if ($DebugBuild) { 'debug' } else { 'release' }
    $source = Join-Path $repoRoot "windows-ime\target\$configuration\lekhok_ime.dll"
    if (-not (Test-Path -LiteralPath $source -PathType Leaf)) {
        $hint = if ($DebugBuild) {
            'cargo build --manifest-path windows-ime/Cargo.toml'
        } else {
            'cargo build --release --manifest-path windows-ime/Cargo.toml'
        }
        throw "DLL not found: $source`nBuild it first: $hint`nor rerun with -Build."
    }

    New-Item -ItemType Directory -Force -Path $installDir | Out-Null

    $sourceHash = (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash
    $destinationHash = $null
    if (Test-Path -LiteralPath $destination -PathType Leaf) {
        $destinationHash = (Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash
    }
    $registeredPath = Get-HklmInProcPath
    $alreadyCurrent = (-not $Force) -and
        ($destinationHash -eq $sourceHash) -and
        (Test-SameFile -Left $registeredPath -Right $destination)

    if ($alreadyCurrent) {
        Write-Host 'The installed DLL is already current and registered. Use -Force to reinstall.'
    } else {
        if ($Force -and (Test-Path -LiteralPath $destination -PathType Leaf)) {
            try { (Get-Item -LiteralPath $destination -Force).IsReadOnly = $false } catch { }
        }
        try {
            Copy-Item -LiteralPath $source -Destination $destination -Force
        } catch {
            # Windows lets a loaded DLL be renamed, but not overwritten. Retire
            # the loaded copy and put the new build at the registered path; new
            # processes pick it up immediately, the old process keeps the
            # renamed file until it exits.
            $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
            $retiredName = "lekhok_ime.old-$stamp.dll"
            $retired = Join-Path $installDir $retiredName
            try {
                Rename-Item -LiteralPath $destination -NewName $retiredName -Force
                Copy-Item -LiteralPath $source -Destination $destination -Force
                Write-Host "The old DLL was loaded; retired it as $retiredName."
            } catch {
                throw "Could not replace $destination. Close text apps (or sign out and back in), then retry. Details: $($_.Exception.Message)"
            }
        }
    }

    # Remove a stale per-user COM key from older builds. TSF must resolve the
    # class from HKLM; an HKCU override can point new processes at an old DLL.
    if (Test-Path -LiteralPath "HKCU:\Software\Classes\CLSID\$Clsid") {
        Remove-Item -LiteralPath "HKCU:\Software\Classes\CLSID\$Clsid" -Recurse -Force
        Write-Host 'Removed a stale per-user CLSID override.'
    }

    $regsvrExit = 0
    if (-not $alreadyCurrent) {
        $regsvrExit = Invoke-Registration -Dll $destination
        if ($regsvrExit -ne 0) {
            throw "regsvr32 failed with exit code $regsvrExit. Run it without /s in an elevated prompt to see the error dialog: `"$((Get-NativeRegsvr32))`" `"$destination`""
        }
    }

    $registeredPath = Get-HklmInProcPath
    $pathMatches = Test-SameFile -Left $registeredPath -Right $destination
    if (-not $pathMatches) {
        throw "The HKLM registration does not point at $destination. Current value: $registeredPath"
    }

    $profilesHealthy = $true
    foreach ($profile in @($AvroProfile, $UniBijoyProfile)) {
        $key = "HKLM:\Software\Microsoft\CTF\TIP\$Clsid\LanguageProfile\$LangId\$profile"
        if (-not (Test-Path -LiteralPath $key)) {
            $profilesHealthy = $false
        }
    }
    if (-not $profilesHealthy) {
        throw "The TSF language profiles were not registered under $hklmTip. Re-register the DLL with -Force."
    }

    $tipsHealthy = Add-LekhokInputTips
    if (-not $tipsHealthy) {
        Write-Host 'Warning: the profiles were registered, but the current user input list did not show them yet.' -ForegroundColor Yellow
        Write-Host 'Open Settings > Time & language > Language & region > English (United States) > Language options and add them, or sign out and back in.'
    }

    # EnableLanguageProfile writes this flag. Set it here as well so the
    # profiles are enabled even when registration ran under another admin user.
    foreach ($profile in @($AvroProfile, $UniBijoyProfile)) {
        $key = "HKCU:\Software\Microsoft\CTF\TIP\$Clsid\LanguageProfile\$LangId\$profile"
        New-Item -Path $key -Force | Out-Null
        New-ItemProperty -Path $key -Name Enable -Value 1 -PropertyType DWord -Force | Out-Null
    }

    Write-Host ''
    Write-Host 'Lekhok Windows TSF IME installed.' -ForegroundColor Green
    Write-Host "  DLL:          $destination"
    Write-Host "  COM:          HKLM -> $registeredPath"
    Write-Host "  Avro profile: $AvroProfile"
    Write-Host "  UniBijoy:     $UniBijoyProfile"
    Write-Host "  Input list:   $LangTag"
    Write-Host ''
    Write-Host 'Switch to it:'
    Write-Host '  Open any text field, press Win+Space (or click the language indicator),'
    Write-Host '  then choose Lekhok Bengali (Avro phonetic) or Lekhok Bengali (UniBijoy).'
    Write-Host ''
    Write-Host 'If the profiles are not listed yet, close and reopen the app. A sign-out is only needed if the language list did not refresh.'
    exit 0
}
catch {
    Write-Host ''
    Write-Host "Install failed: $($_.Exception.Message)" -ForegroundColor Red
    exit 1
}
