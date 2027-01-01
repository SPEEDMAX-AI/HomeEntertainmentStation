$ErrorActionPreference = 'Stop'

$projectRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$androidHome = Join-Path $env:LOCALAPPDATA 'Android\Sdk'
$adb = Join-Path $androidHome 'platform-tools\adb.exe'
$emulator = Join-Path $androidHome 'emulator\emulator.exe'
$serial = 'emulator-5554'

$devices = & $adb devices
$running = $devices | Select-String -Pattern "^$serial\s+device"

if (-not $running) {
    Write-Host 'Starting Google TV emulator...'
    # Google TV accepts 1080p and 4K, not 1440p. The guest stays at 1920x1080 and
    # the window is scaled to fill the host display. Adjust this scale if the host
    # monitor is not 2560x1440 (use 1.0 for a 1080p monitor).
    Start-Process -FilePath $emulator -ArgumentList @('-avd', 'google_tv_1080p', '-scale', '1.333') | Out-Null

    $ready = ''
    for ($attempt = 0; $attempt -lt 90 -and "$ready".Trim() -ne '1'; $attempt++) {
        Start-Sleep -Seconds 2
        $ready = (& $adb -s $serial shell getprop sys.boot_completed 2>$null)
    }
    if ("$ready".Trim() -ne '1') {
        throw 'Google TV emulator did not finish booting.'
    }
}

& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $projectRoot 'scripts\fullscreen-emulator.ps1')

Write-Host 'Google TV emulator is ready.'

$bridgeRunning = Get-CimInstance Win32_Process -Filter "Name = 'powershell.exe'" -ErrorAction SilentlyContinue | Where-Object { $_.CommandLine -match 'xinput-bridge\.ps1' }
if (-not $bridgeRunning) {
    Write-Host 'Starting native XInput gamepad bridge...'
    Start-Process -FilePath 'powershell' -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-WindowStyle', 'Hidden', '-File', (Join-Path $projectRoot 'scripts\xinput-bridge.ps1')) -WindowStyle Hidden | Out-Null
}

Write-Host 'Open http://127.0.0.1:4173 for development, or http://127.0.0.1:4173/?tv=1 for TV preview.'
Write-Host 'Open http://127.0.0.1:4173 after the server starts.'

Set-Location $projectRoot
node server.js
