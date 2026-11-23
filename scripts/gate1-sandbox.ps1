# Gate 1: run inside Windows Sandbox as the logged-in user.
# Installs the bundled TSF payload, records registration state and the installer
# log, uninstalls, and verifies cleanup. This version is unattended: it does not
# open an editor or wait for a human, so it always reaches cleanup.
#
# UI input checks (Notepad/Gmail/Word) are a separate host/VM gate.
$ErrorActionPreference = "Stop"

$installer = Get-ChildItem "C:\Gate1\installer" -Filter *.exe | Select-Object -First 1
if ($null -eq $installer) { throw "No installer in C:\Gate1\installer" }
$output = "C:\Gate1\output"
New-Item -ItemType Directory -Force -Path $output | Out-Null
$transcript = Join-Path $output "gate1-transcript.txt"
$reportPath = Join-Path $output "gate1-report.json"
Start-Transcript -Path $transcript -Force | Out-Null

$clsid = "{6F3B0A52-7E4C-4A57-9E3B-2D7C1A9F4B61}"
$avro = "{9C2E4D71-3B5A-4F08-A6D2-8E1B7C5F0A93}"
$unibijoy = "{B47D2E19-6A83-4C05-9F1D-3E8A5C7B2D64}"
$appDir = Join-Path $env:LOCALAPPDATA "Lekhok"
$payload = Join-Path $appDir "tsf-payload"
$installedDll = Join-Path $env:LOCALAPPDATA "Lekhok\IME\lekhok_ime.dll"
$inproc = "HKLM:\Software\Classes\CLSID\$clsid\InProcServer32"
$tip = "HKLM:\Software\Microsoft\CTF\TIP\$clsid"
$avroFlag = "HKCU:\Software\Microsoft\CTF\TIP\$clsid\LanguageProfile\0x00000409\$avro"
$uniFlag = "HKCU:\Software\Microsoft\CTF\TIP\$clsid\LanguageProfile\0x00000409\$unibijoy"
$report = [ordered]@{}
$checks = [ordered]@{}
$uninstaller = $null

function Check($name, $ok, $detail = "") {
    $checks[$name] = [ordered]@{ pass = [bool]$ok; detail = "$detail" }
    Write-Host ("[{0}] {1} {2}" -f ($(if ($ok) { "PASS" } else { "FAIL" })), $name, $detail)
}

function Invoke-Cleanup {
    if (-not (Test-Path $appDir)) {
        Check "uninstaller present" $false "app dir absent"
        return
    }
    $script:uninstaller = Get-ChildItem $appDir -Filter "uninstall.exe" -File -ErrorAction SilentlyContinue |
        Select-Object -First 1
    Check "uninstaller present" ($null -ne $script:uninstaller) "$($script:uninstaller.FullName)"
    if ($null -ne $script:uninstaller) {
        Write-Host "Uninstalling..."
        try {
            $uninstall = Start-Process -FilePath $script:uninstaller.FullName -ArgumentList "/S" -PassThru
            $null = $uninstall | Wait-Process -Timeout 90 -ErrorAction SilentlyContinue
            if (-not $uninstall.HasExited) {
                $uninstall.Kill()
                $report.uninstallError = "timeout after 90s"
                Check "uninstaller finished" $false "timeout after 90s"
            } else {
                $report.uninstallExitCode = $uninstall.ExitCode
                Start-Sleep -Seconds 4
                Check "uninstaller exited 0" ($uninstall.ExitCode -eq 0) "exit=$($uninstall.ExitCode)"
            }
        } catch {
            $report.uninstallError = $_.Exception.Message
            Check "uninstaller ran" $false $_.Exception.Message
        }
    }
}

try {
    $report.startedAt = (Get-Date).ToUniversalTime().ToString("o")
    $report.os = (Get-CimInstance Win32_OperatingSystem).Caption
    $report.installer = $installer.FullName
    $report.installerSha256 = (Get-FileHash $installer.FullName -Algorithm SHA256).Hash
    $report.user = whoami
    $report.isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
        [Security.Principal.WindowsBuiltInRole]::Administrator
    )
    $uac = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System" -ErrorAction SilentlyContinue
    if ($null -ne $uac) {
        $report.enableLua = $uac.EnableLUA
        $report.consentPromptBehaviorAdmin = $uac.ConsentPromptBehaviorAdmin
    }
    Write-Host "admin=$($report.isAdmin) EnableLUA=$($report.enableLua) ConsentPrompt=$($report.consentPromptBehaviorAdmin)"

    $expected = ""
    $expectedPath = "C:\Gate1\installer\expected-sha256.txt"
    if (Test-Path $expectedPath) { $expected = (Get-Content $expectedPath -Raw).Trim().ToUpperInvariant() }
    Check "installer hash matches build" ($expected -ne "" -and $report.installerSha256 -eq $expected) "$($report.installerSha256)"

    Write-Host "Installing..."
    try {
        $install = Start-Process -FilePath $installer.FullName -ArgumentList "/S" -Verb RunAs -Wait -PassThru
        $report.installExitCode = $install.ExitCode
        Start-Sleep -Seconds 4
        Check "installer exited 0" ($install.ExitCode -eq 0) "exit=$($install.ExitCode)"
    } catch {
        $report.installError = $_.Exception.Message
        Check "installer ran" $false $_.Exception.Message
    }

    Check "payload staged" (Test-Path (Join-Path $payload "lekhok_ime.dll")) $payload
    Check "IME DLL copied" (Test-Path $installedDll) $installedDll
    Check "HKLM InProcServer32" (Test-Path $inproc) $inproc
    Check "HKLM TSF TIP" (Test-Path $tip) $tip
    Check "HKCU Avro flag" (Test-Path $avroFlag) $avroFlag
    Check "HKCU UniBijoy flag" (Test-Path $uniFlag) $uniFlag

    $tips = @((Get-WinUserLanguageList).InputMethodTips)
    Check "Avro input tip" ($tips -contains "0409:$clsid$avro") "tips=$($tips.Count)"
    Check "UniBijoy input tip" ($tips -contains "0409:$clsid$unibijoy") "tips=$($tips.Count)"

    $installLog = Join-Path $appDir "IME\install.log"
    if (Test-Path $installLog) {
        Copy-Item -LiteralPath $installLog -Destination (Join-Path $output "install.log") -Force
        $report.installLogTail = @(Get-Content $installLog -Tail 60)
    } else {
        $report.installLogTail = @("missing: $installLog")
    }
    $status = Join-Path $payload "status.ps1"
    if (Test-Path $status) {
        $statusOut = Join-Path $output "status.txt"
        & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $status *> $statusOut
        $report.statusExitCode = $LASTEXITCODE
    } else {
        $report.statusExitCode = "missing"
    }
    $report.visualCheck = "not-run; use a Windows VM with Notepad/Word/Chrome for the UI gate"

    # Checkpoint before cleanup, so a stuck uninstaller cannot hide the install
    # and registration evidence.
    $report.checks = $checks
    $report.partial = $true
    $report | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $output "gate1-partial.json") -Encoding utf8
}
catch {
    $report.error = $_.Exception.Message
    Write-Host "Gate 1 setup failed: $($_.Exception.Message)"
}
finally {
    try { Invoke-Cleanup } catch { $report.cleanupError = $_.Exception.Message }

    Start-Sleep -Seconds 2
    $tipsAfter = @((Get-WinUserLanguageList).InputMethodTips)
    Check "HKLM InProcServer32 removed" (-not (Test-Path $inproc)) $inproc
    Check "HKLM TSF TIP removed" (-not (Test-Path $tip)) $tip
    Check "HKCU Avro flag removed" (-not (Test-Path $avroFlag)) $avroFlag
    Check "HKCU UniBijoy flag removed" (-not (Test-Path $uniFlag)) $uniFlag
    Check "Avro input tip removed" (-not ($tipsAfter -contains "0409:$clsid$avro")) "tips=$($tipsAfter.Count)"
    Check "UniBijoy input tip removed" (-not ($tipsAfter -contains "0409:$clsid$unibijoy")) "tips=$($tipsAfter.Count)"
    Check "IME directory removed" (-not (Test-Path (Join-Path $env:LOCALAPPDATA "Lekhok\IME"))) "IME dir"

    $report.checks = $checks
    $report.passed = (-not $report.Contains("error")) -and
        (-not $report.Contains("installError")) -and
        (-not $report.Contains("cleanupError")) -and
        (-not ($checks.Values | Where-Object { -not $_.pass }))
    $report.finishedAt = (Get-Date).ToUniversalTime().ToString("o")
    $report | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $reportPath -Encoding utf8
    Write-Host "Gate 1 report: $reportPath"
    Write-Host ("Gate 1 result: {0}" -f $(if ($report.passed) { "PASS" } else { "FAIL" }))
    Stop-Transcript | Out-Null
}
