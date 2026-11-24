<#
.SYNOPSIS
    Install the Lekhok Windows TSF text service for the current user.

.DESCRIPTION
    Copies lekhok_ime.dll to %LOCALAPPDATA%\Lekhok\IME, registers it with the
    64-bit regsvr32.exe, then adds the Avro phonetic, Bijoy Classic Unicode,
    and English suggestions profiles to the current user's input list.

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
    [switch]$Force,
    # Absolute path to a DLL shipped by an installer. When set, skip the repo
    # build/source lookup and install this file instead.
    [string]$SourceDll,
    # Validate the payload and exit without copying files or touching the
    # registry. Used by installer smoke tests and CI.
    [switch]$VerifyOnly
)

$ErrorActionPreference = 'Stop'

# NSIS is a 32-bit process, so its PowerShell hook is 32-bit too. TSF is a
# 64-bit COM server: regsvr32 and the HKLM checks must run in the 64-bit
# registry view. Relaunch once through Sysnative when needed.
if (-not [Environment]::Is64BitProcess) {
    $ps64 = Join-Path $env:WINDIR 'Sysnative\WindowsPowerShell\v1.0\powershell.exe'
    if (-not [IO.File]::Exists($ps64)) {
        throw '64-bit PowerShell is required to register the TSF service.'
    }
    $forward = @()
    foreach ($name in $PSBoundParameters.Keys) {
        $value = $PSBoundParameters[$name]
        if ($value -is [switch]) {
            if ($value.IsPresent) { $forward += "-$name" }
        } else {
            $forward += @("-$name", "$value")
        }
    }
    & $ps64 -NoLogo -NoProfile -ExecutionPolicy Bypass -File $PSCommandPath @forward
    exit $LASTEXITCODE
}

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
        if ([System.IO.File]::Exists($sysnative)) {
            return $sysnative
        }
        throw 'This is a 32-bit PowerShell session and the 64-bit regsvr32.exe is not reachable. Start 64-bit PowerShell and rerun this script.'
    }
    $regsvr = Join-Path $systemRoot 'System32\regsvr32.exe'
    if (-not [System.IO.File]::Exists($regsvr)) {
        throw "64-bit regsvr32.exe was not found at $regsvr."
    }
    return $regsvr
}

function Test-RegistryKey {
    param([string]$Path)
    if ($Path.StartsWith('HKLM:\')) {
        $root = [Microsoft.Win32.Registry]::LocalMachine
        $sub = $Path.Substring(6)
    } elseif ($Path.StartsWith('HKCU:\')) {
        $root = [Microsoft.Win32.Registry]::CurrentUser
        $sub = $Path.Substring(6)
    } else {
        return $false
    }
    $key = $root.OpenSubKey($sub)
    if ($null -eq $key) { return $false }
    $key.Close()
    return $true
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
        "0409:$Clsid$UniBijoyProfile",
        "0409:$Clsid$EnglishProfile"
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
    if (-not [string]::IsNullOrWhiteSpace($SourceDll) -and ($Build -or $DebugBuild)) {
        throw '-SourceDll cannot be combined with -Build or -DebugBuild.'
    }

    if ($Build) {
        if (-not [System.IO.File]::Exists($manifest)) {
            throw "Cargo manifest not found: $manifest"
        }
        $cargo = (Get-Command cargo -ErrorAction SilentlyContinue).Source
        if ([string]::IsNullOrWhiteSpace($cargo)) {
            $fallback = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
            if ([System.IO.File]::Exists($fallback)) {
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
    $source = if (-not [string]::IsNullOrWhiteSpace($SourceDll)) {
        [IO.Path]::GetFullPath($SourceDll)
    } else {
        Join-Path $repoRoot "windows-ime\target\$configuration\lekhok_ime.dll"
    }
    if (-not [System.IO.File]::Exists($source)) {
        $hint = if (-not [string]::IsNullOrWhiteSpace($SourceDll)) {
            "The installer payload is missing: $source"
        } elseif ($DebugBuild) {
            'cargo build --manifest-path windows-ime/Cargo.toml'
        } else {
            'cargo build --release --manifest-path windows-ime/Cargo.toml'
        }
        throw "DLL not found: $source`n$hint"
    }

    if ($VerifyOnly) {
        $hash = (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash
        Write-Host "TSF payload verified: $source"
        Write-Host "SHA256: $hash"
        exit 0
    }

    New-Item -ItemType Directory -Force -Path $installDir | Out-Null
    # Diagnostics: status and error text only; never typed text. The transcript
    # is capped by the install session and lives beside the DLL.
    $installLog = Join-Path $installDir 'install.log'
    try { Start-Transcript -Path $installLog -Append | Out-Null } catch { }
    Write-Host "install.ps1 admin=$(([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator))"
    Write-Host "install.ps1 source=$SourceDll installDir=$installDir"

    $sourceHash = (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash
    $destinationHash = $null
    if ([System.IO.File]::Exists($destination)) {
        $destinationHash = (Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash
    }
    $registeredPath = Get-HklmInProcPath
    $alreadyCurrent = (-not $Force) -and
        ($destinationHash -eq $sourceHash) -and
        (Test-SameFile -Left $registeredPath -Right $destination)

    if ($alreadyCurrent) {
        Write-Host 'The installed DLL is already current and registered. Use -Force to reinstall.'
    } else {
        if ($Force -and ([System.IO.File]::Exists($destination))) {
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
    if (Test-RegistryKey "HKCU:\Software\Classes\CLSID\$Clsid") {
        [Microsoft.Win32.Registry]::CurrentUser.DeleteSubKeyTree("Software\Classes\CLSID\$Clsid", $false)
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
    foreach ($profile in @($AvroProfile, $UniBijoyProfile, $EnglishProfile)) {
        $key = "HKLM:\Software\Microsoft\CTF\TIP\$Clsid\LanguageProfile\$LangId\$profile"
        if (-not (Test-RegistryKey $key)) {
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
    foreach ($profile in @($AvroProfile, $UniBijoyProfile, $EnglishProfile)) {
        $key = "HKCU:\Software\Microsoft\CTF\TIP\$Clsid\LanguageProfile\$LangId\$profile"
        New-Item -Path $key -Force | Out-Null
        New-ItemProperty -Path $key -Name Enable -Value 1 -PropertyType DWord -Force | Out-Null
    }

    Write-Host ''
    Write-Host 'Lekhok Windows TSF IME installed.' -ForegroundColor Green
    Write-Host "  DLL:          $destination"
    Write-Host "  COM:          HKLM -> $registeredPath"
    Write-Host "  Avro profile: $AvroProfile"
    Write-Host "  Bijoy Classic: $UniBijoyProfile"
    Write-Host "  English:      $EnglishProfile"
    Write-Host "  Input list:   $LangTag"
    Write-Host ''
    Write-Host 'Switch to it:'
    Write-Host '  Open any text field, press Win+Space (or click the language indicator),'
    Write-Host '  then choose Lekhok Bengali (Avro phonetic) or Lekhok Bengali (Bijoy Classic Unicode).'
    Write-Host ''
    Write-Host 'If the profiles are not listed yet, close and reopen the app. A sign-out is only needed if the language list did not refresh.'
    try { Stop-Transcript | Out-Null } catch { }
    exit 0
}
catch {
    Write-Host ''
    Write-Host "Install failed: $($_.Exception.Message)" -ForegroundColor Red
    try { Stop-Transcript | Out-Null } catch { }
    exit 1
}
