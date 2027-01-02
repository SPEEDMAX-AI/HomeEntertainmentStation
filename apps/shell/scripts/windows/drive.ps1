<#
.SYNOPSIS
Drives the GPUI shell (`hes-shell`) on a Windows dev box: a local hub on a free
port with a temp data dir, the shell windowed against it, a key sequence, a
screenshot of the shell's own window, and the `shell:*` log lines.

.DESCRIPTION
One command does the whole loop, e.g.

    scripts/windows/drive.ps1 -Keys "down,enter" -Shot out.png

A profile keeps the hub + shell alive between invocations when `-Keep` is
given, so a multi-step walkthrough is `-Keep` followed by more `-Keys` calls
against the same running shell. Without `-Keep` the invocation stops what it
started.

.EXAMPLE
drive.ps1 -Keys "down,enter" -Shot out.png

.EXAMPLE
drive.ps1 -Pin 1234 -Keep            # locked hub on a fresh profile
drive.ps1 -Keys "1,2" -Shot lock-typed.png
drive.ps1 -Keys "0,0,0,0,right,enter" -Shot lock-wrong.png
drive.ps1 -Stop
#>
[CmdletBinding()]
param(
    # Comma/space separated key tokens. Names: up down left right enter back
    # escape backspace tab space menu home delete search, a single letter or
    # digit, or `/`. `<key>:<ms>` holds the key that long (long-press OK = `enter:700`),
    # `wait:<ms>` sleeps between keys.
    [string]$Keys = '',
    # PNG to write. Always the shell window's own pixels, see hes-winui.ps1.
    [string]$Shot = '',
    # Where the shell's stdout goes when copied out (default: the profile's shell.log).
    [string]$Log = '',
    # Named workspace under %TEMP%\hes-shell-win\ (hub.toml, data dir, logs, state).
    [string]$Profile = 'default',
    # Override the workspace directory.
    [string]$WorkDir = '',
    # Add `-MediaDir` as the hub's folder source (movies library) in hub.toml.
    [string]$MediaDir = '',
    # 4-digit PIN: set it on the hub and turn the lock screen on, then restart
    # the hub so it comes up locked (that is what the shell reads at start-up).
    [string]$Pin = '',
    [int]$Port = 0,
    [string]$HubExe = '',
    [string]$ShellExe = '',
    # post (default): WM_KEYDOWN/WM_KEYUP straight to the shell window.
    # sendinput: real OS input, needs the window in the foreground and an
    # interactive desktop.
    [ValidateSet('post', 'sendinput')]
    [string]$KeyMode = 'post',
    [int]$KeyDelayMs = 140,
    [int]$KeyHoldMs = 40,
    # Wait after the last key before the shot.
    [int]$SettleMs = 420,
    # Client size in *physical* pixels, e.g. `1600x900`. Without it the shell's
    # own 1600x900 logical window stays as it is - which at 150% display scaling is
    # 2400x1350 px and hangs off a 2560x1440 desktop (the shell keeps the same
    # design canvas either way, the pixels just get smaller).
    [string]$WindowSize = '',
    [int]$HubTimeoutMs = 15000,
    [int]$ShellTimeoutMs = 25000,
    # Leave the hub and the shell running for the next invocation.
    [switch]$Keep,
    # Tear down the profile's hub and shell and exit.
    [switch]$Stop,
    # Wipe the profile's data dir (fresh hub database) before starting.
    [switch]$Fresh,
    # Restart the shell even if one is already up for this profile.
    [switch]$RestartShell,
    # Send one harmless printable key (`x`) after the sequence. The shell applies the
    # confirm on OK-release without calling `cx.notify()`, so after a short OK on the
    # home screen the window keeps drawing the frame from before it; any key that
    # does not change the page repaints it. `x` is a no-op everywhere except the
    # search box, where it would type.
    [switch]$Repaint,
    # Leave the shell's key sounds on (default sets HES_SOUND=0: no beeps, and
    # no `shell:sound` lines).
    [switch]$WithSound,
    # Do not raise the shell window before a capture (raising it takes the
    # foreground away from whatever the developer was doing).
    [switch]$NoActivate,
    [switch]$Quiet
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 2.0

. (Join-Path $PSScriptRoot 'hes-winui.ps1')

$RepoRoot = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $PSScriptRoot)))
$WindowTitle = 'HomeEntertainmentStation'
$WindowClass = 'Zed::Window'

function Write-Step([string]$Message) {
    if (-not $Quiet) { Write-Host "[drive] $Message" }
}

function Resolve-Exe([string]$Explicit, [string]$Name, [string]$Workspace, [string]$ParamName) {
    if ($Explicit) {
        if (-not (Test-Path -LiteralPath $Explicit)) { throw "$Name not found: $Explicit" }
        return (Resolve-Path -LiteralPath $Explicit).Path
    }
    $candidates = @(
        (Join-Path $Workspace "target\release\$Name.exe"),
        (Join-Path $Workspace "target\debug\$Name.exe")
    )
    foreach ($candidate in $candidates) {
        if (Test-Path -LiteralPath $candidate) { return $candidate }
    }
    throw "$Name.exe is not built - run `cargo build` (or `cargo build --release`) in $Workspace, or pass -$ParamName"
}

function Get-FreePort {
    $listener = New-Object System.Net.Sockets.TcpListener([System.Net.IPAddress]::Loopback, 0)
    $listener.Start()
    $port = ([System.Net.IPEndPoint]$listener.LocalEndpoint).Port
    $listener.Stop()
    return $port
}

function Invoke-Hub {
    param(
        [string]$BaseUrl,
        [string]$Method = 'GET',
        [string]$Path = '/v1/health',
        [string]$Body = '',
        [int]$TimeoutMs = 4000
    )
    $seconds = [int][math]::Ceiling($TimeoutMs / 1000.0)
    if ($seconds -lt 1) { $seconds = 1 }
    $request = @{
        Uri = "$BaseUrl$Path"
        Method = $Method
        UseBasicParsing = $true
        TimeoutSec = $seconds
    }
    if ($Body) {
        $request.Body = $Body
        $request.ContentType = 'application/json'
    }
    try {
        $response = Invoke-WebRequest @request -ErrorAction Stop
        return @{ Status = [int]$response.StatusCode; Body = [string]$response.Content }
    } catch {
        $status = 0
        if ($_.Exception.Response) { $status = [int]$_.Exception.Response.StatusCode }
        $text = ''
        if ($_.ErrorDetails) { $text = [string]$_.ErrorDetails.Message }
        if (-not $text -and $status -eq 0) { $text = $_.Exception.Message }
        return @{ Status = $status; Body = $text }
    }
}

function Get-StatePath([string]$Dir) { Join-Path $Dir 'state.json' }

function Read-State([string]$Dir) {
    $path = Get-StatePath $Dir
    if (-not (Test-Path -LiteralPath $path)) { return $null }
    try {
        $state = Get-Content -LiteralPath $path -Raw | ConvertFrom-Json
    } catch { return $null }
    if (-not $state.PSObject.Properties['CurrentShellLog']) {
        $state | Add-Member -NotePropertyName CurrentShellLog -NotePropertyValue ''
    }
    return $state
}

function Save-State([string]$Dir, $State) {
    $path = Get-StatePath $Dir
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($path, ($State | ConvertTo-Json -Depth 5), $utf8)
}

function Test-ProcessAlive($ProcessId) {
    if (-not $ProcessId) { return $false }
    return ($null -ne (Get-Process -Id $ProcessId -ErrorAction SilentlyContinue))
}

function Stop-ProcessQuiet($ProcessId) {
    if (-not (Test-ProcessAlive $ProcessId)) { return }
    try { Stop-Process -Id $ProcessId -Force -ErrorAction Stop } catch { }
}

function Wait-Until {
    param([scriptblock]$Condition, [int]$TimeoutMs, [int]$IntervalMs = 100)
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        if (& $Condition) { return $true }
        Start-Sleep -Milliseconds $IntervalMs
    }
    return $false
}

# PIDs this invocation started: a failure must not leave them behind.
$createdHubPid = 0
$createdShellPid = 0

trap {
    Write-Host "[drive] aborted: $($_.Exception.Message)"
    if ($createdShellPid) { Stop-ProcessQuiet $createdShellPid }
    if ($createdHubPid) { Stop-ProcessQuiet $createdHubPid }
    exit 1
}

function Write-NoBom([string]$Path, [string]$Text) {
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($Path, $Text, $utf8)
}

function Format-TomlPath([string]$Path) {
    # TOML strings would need the backslashes escaped; forward slashes avoid it.
    return ($Path -replace '\\', '/')
}

function New-HubToml([string]$Path, [string]$DataDir, [int]$Port, [string]$Media) {
    $lines = @(
        '# Written by apps/shell/scripts/windows/drive.ps1 - a throw-away dev hub.',
        "data_dir = `"$(Format-TomlPath $DataDir)`"",
        'bind = "127.0.0.1"',
        "port = $Port",
        'mpv = "mpv"'
    )
    if ($Media) {
        $lines += @(
            '',
            '[[sources]]',
            'id = "win-dev-movies"',
            'connector = "folder"',
            "location = `"$(Format-TomlPath $Media)`"",
            'library_kind = "movie"'
        )
    }
    Write-NoBom $Path (($lines -join "`n") + "`n")
}

# ------------------------------------------------------------------ key names

$KeyTable = @{
    'up'        = @(0x26, $true)
    'down'      = @(0x28, $true)
    'left'      = @(0x25, $true)
    'right'     = @(0x27, $true)
    'enter'     = @(0x0D, $false)
    'ok'        = @(0x0D, $false)
    'escape'    = @(0x1B, $false)
    'esc'       = @(0x1B, $false)
    'back'      = @(0x1B, $false)
    'backspace' = @(0x08, $false)
    'tab'       = @(0x09, $false)
    'space'     = @(0x20, $false)
    'menu'      = @(0x5D, $true)
    'home'      = @(0x24, $true)
    'delete'    = @(0x2E, $true)
    'search'    = @(0xBF, $false)
}

function Resolve-KeyToken([string]$Token) {
    $key = $Token
    $hold = $KeyHoldMs
    $colon = $Token.IndexOf(':')
    if ($colon -gt 0) {
        $key = $Token.Substring(0, $colon).ToLowerInvariant()
        $hold = [int]$Token.Substring($colon + 1)
        return @($key, $hold)
    }
    return @($key.ToLowerInvariant(), $hold)
}

function Get-KeyVk([string]$Name) {
    if ($KeyTable.ContainsKey($Name)) { return $KeyTable[$Name] }
    if ($Name.Length -eq 1) {
        $ch = [char]$Name[0]
        if ($ch -ge 'a' -and $ch -le 'z') { return @((0x41 + ([int]$ch - [int][char]'a')), $false) }
        if ($ch -ge '0' -and $ch -le '9') { return @((0x30 + ([int]$ch - [int][char]'0')), $false) }
        if ($ch -eq '/') { return @(0xBF, $false) }
        if ($ch -eq '.') { return @(0xBE, $false) }
        if ($ch -eq '-') { return @(0xBD, $false) }
    }
    throw "unknown key token '$Name' (known: $((($KeyTable.Keys | Sort-Object) -join ' ')), a digit, a letter, /)"
}

# ---------------------------------------------------------------------- setup

if (-not $WorkDir) { $WorkDir = Join-Path (Join-Path $env:TEMP 'hes-shell-win') $Profile }
$HubToml = Join-Path $WorkDir 'hub.toml'
$DataDir = Join-Path $WorkDir 'data'
$LogDir = Join-Path $WorkDir 'logs'
$HubLog = Join-Path $LogDir 'hub.log'
$HubErrLog = Join-Path $LogDir 'hub.err.log'
$ShellLog = Join-Path $LogDir 'shell.log'
$ShellErrLog = Join-Path $LogDir 'shell.err.log'
$CacheFile = Join-Path $WorkDir 'cache\home-snapshot.json'

function Get-ShellWindow($ProcessId) {
    if (-not (Test-ProcessAlive $ProcessId)) { return [IntPtr]::Zero }
    return [HesWinUi]::FindWindow([uint32]$ProcessId, $WindowTitle, $WindowClass)
}

if ($Stop) {
    $state = Read-State $WorkDir
    if (-not $state) { Write-Step "no profile at $WorkDir"; exit 0 }
    if ($state.ShellPid) { Stop-ProcessQuiet $state.ShellPid; Write-Step "stopped shell pid $($state.ShellPid)" }
    if ($state.HubPid) { Stop-ProcessQuiet $state.HubPid; Write-Step "stopped hub pid $($state.HubPid)" }
    Remove-Item -LiteralPath (Get-StatePath $WorkDir) -Force -ErrorAction SilentlyContinue
    exit 0
}

New-Item -ItemType Directory -Force -Path $WorkDir, $DataDir, $LogDir, (Split-Path -Parent $CacheFile) | Out-Null

$state = Read-State $WorkDir
if ($Fresh) {
    if ($state) {
        if ($state.ShellPid) { Stop-ProcessQuiet $state.ShellPid }
        if ($state.HubPid) { Stop-ProcessQuiet $state.HubPid }
    }
    $state = $null
    if (Test-Path -LiteralPath $DataDir) { Remove-Item -LiteralPath $DataDir -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $DataDir | Out-Null
    Remove-Item -LiteralPath (Get-StatePath $WorkDir) -Force -ErrorAction SilentlyContinue
}

if (-not $state) {
    $state = [pscustomobject]@{ WorkDir = $WorkDir; HubPid = 0; HubPort = 0; ShellPid = 0; ShellLog = $ShellLog; HubLog = $HubLog; CurrentShellLog = '' }
}

# ------------------------------------------------------------------------ hub

$hubUrl = ''
$hubAlive = $false
if ($state.HubPid -and (Test-ProcessAlive $state.HubPid) -and $state.HubPort) {
    $probe = Invoke-Hub -BaseUrl "http://127.0.0.1:$($state.HubPort)" -Path '/v1/health'
    if ($probe.Status -eq 200) { $hubAlive = $true; $hubUrl = "http://127.0.0.1:$($state.HubPort)" }
}

$restartHub = $false
if ($Pin) { $restartHub = $true }

if ($hubAlive -and -not $restartHub) {
    Write-Step "hub       $hubUrl (pid $($state.HubPid), reused)"
} else {
    if ($restartHub -and $state.HubPid) {
        Stop-ProcessQuiet $state.HubPid
        $hubAlive = $false
        $state.HubPid = 0
    }
    $HubExePath = Resolve-Exe $HubExe 'hes-hub' (Join-Path $RepoRoot 'apps\hub') 'HubExe'
    $media = ''
    if ($MediaDir) {
        if (-not (Test-Path -LiteralPath $MediaDir)) { throw "-MediaDir does not exist: $MediaDir" }
        $media = (Resolve-Path -LiteralPath $MediaDir).Path
    }
    $started = $false
    for ($attempt = 0; $attempt -lt 3 -and -not $started; $attempt++) {
        $hubPort = if ($Port -and $attempt -eq 0) { $Port } else { Get-FreePort }
        New-HubToml $HubToml $DataDir $hubPort $media
        $hubProcess = Start-Process -FilePath $HubExePath -ArgumentList '--config', $HubToml `
            -RedirectStandardOutput $HubLog -RedirectStandardError $HubErrLog -PassThru -WindowStyle Hidden
        $state.HubPid = $hubProcess.Id
        $state.HubPort = $hubPort
        $state.HubLog = $HubLog
        $candidateUrl = "http://127.0.0.1:$hubPort"
        $healthy = { (Invoke-Hub -BaseUrl $candidateUrl -Path '/v1/health' -TimeoutMs 500).Status -eq 200 }
        $started = Wait-Until -TimeoutMs $HubTimeoutMs -Condition $healthy
        if (-not $started) {
            Stop-ProcessQuiet $hubProcess.Id
            $hint = (Get-Content -LiteralPath $HubErrLog -Raw -ErrorAction SilentlyContinue)
            $hint += (Get-Content -LiteralPath $HubLog -Raw -ErrorAction SilentlyContinue)
            if ($attempt -eq 2) { throw "hes-hub did not answer /v1/health on port $hubPort`n$hint" }
            Write-Step "hub       port $hubPort did not come up, trying another ($hint)"
        }
    }
    $hubUrl = "http://127.0.0.1:$($state.HubPort)"
    $createdHubPid = $state.HubPid
    Write-Step "hub       $hubUrl (pid $($state.HubPid), started)"
    if ($media) { Write-Step "media     folder source -> $media" }
    # A shell that was started against the old hub still points at the old port:
    # its env is fixed at launch, so it would sit there reporting Offline.
    if ($state.ShellPid -and (Test-ProcessAlive $state.ShellPid)) {
        Stop-ProcessQuiet $state.ShellPid
        $state.ShellPid = 0
        $state.CurrentShellLog = ''
        Write-Step "shell     stopped: the hub it was pointed at is gone"
    }
}

if ($Pin) {
    if ($Pin -notmatch '^[0-9]{4}$') { throw '-Pin needs exactly 4 digits' }
    $pinBody = '{"pin":"' + $Pin + '"}'
    $setPin = Invoke-Hub -BaseUrl $hubUrl -Method 'PUT' -Path '/v1/lock/pin' -Body $pinBody
    if ($setPin.Status -ne 204 -and $setPin.Status -ne 200) { throw "PUT /v1/lock/pin -> $($setPin.Status) $($setPin.Body)" }
    $enable = Invoke-Hub -BaseUrl $hubUrl -Method 'PUT' -Path '/v1/lock' -Body '{"enabled":true}'
    if ($enable.Status -ne 204 -and $enable.Status -ne 200) { throw "PUT /v1/lock -> $($enable.Status) $($enable.Body)" }
    $lockState = Invoke-Hub -BaseUrl $hubUrl -Path '/v1/lock'
    Write-Step "lock      GET /v1/lock -> $($lockState.Body)"
    # The shell reads /v1/lock once at start-up and the hub's `unlocked` flag
    # lives in its process, so a locked start means a new shell - and the hub
    # already got restarted above.
    if ($state.ShellPid) { Stop-ProcessQuiet $state.ShellPid; $state.ShellPid = 0 }
    $state.CurrentShellLog = ''
}

# ---------------------------------------------------------------------- shell

$shellAlive = $false
$shellHwnd = [IntPtr]::Zero
if ($state.ShellPid -and (Test-ProcessAlive $state.ShellPid)) {
    $shellHwnd = Get-ShellWindow $state.ShellPid
    if ($shellHwnd -ne [IntPtr]::Zero) { $shellAlive = $true }
}
if ($shellAlive -and $RestartShell) {
    Stop-ProcessQuiet $state.ShellPid
    $shellAlive = $false
    $shellHwnd = [IntPtr]::Zero
}

$logOffset = 0
if ($state.CurrentShellLog -and (Test-Path -LiteralPath $state.CurrentShellLog)) {
    $logOffset = @(Get-Content -LiteralPath $state.CurrentShellLog).Count
}

if ($shellAlive) {
    Write-Step "shell     pid $($state.ShellPid), reused"
} else {
    $ShellExePath = Resolve-Exe $ShellExe 'hes-shell' (Join-Path $RepoRoot 'apps\shell') 'ShellExe'
    $env:RELAY_HUB = $hubUrl
    $env:RELAY_WINDOWED = '1'
    $env:RELAY_SHELL_CACHE = $CacheFile
    if (-not $WithSound) { $env:HES_SOUND = '0' } else { Remove-Item Env:HES_SOUND -ErrorAction SilentlyContinue }
    $shellProcess = Start-Process -FilePath $ShellExePath `
        -RedirectStandardOutput $ShellLog -RedirectStandardError $ShellErrLog -PassThru
    $state.ShellPid = $shellProcess.Id
    $state.ShellLog = $ShellLog
    $state.CurrentShellLog = $ShellLog
    $logOffset = 0
    $pidOfShell = $shellProcess.Id
    $windowUp = { (Get-ShellWindow $pidOfShell) -ne [IntPtr]::Zero }
    $appeared = Wait-Until -TimeoutMs $ShellTimeoutMs -Condition $windowUp
    if ($shellProcess.HasExited) {
        $err = (Get-Content -LiteralPath $ShellErrLog -Raw -ErrorAction SilentlyContinue)
        throw "hes-shell exited before opening a window (exit $($shellProcess.ExitCode))`n$err"
    }
    if (-not $appeared) {
        $err = (Get-Content -LiteralPath $ShellErrLog -Raw -ErrorAction SilentlyContinue)
        throw "hes-shell never opened a window in $ShellTimeoutMs ms`n$err"
    }
    $shellHwnd = Get-ShellWindow $pidOfShell
    $createdShellPid = $pidOfShell
    Write-Step "shell     pid $pidOfShell, started"
}

# A window launched from a hidden console comes up minimised; a minimised
# window has no pixels to capture or click.
[HesWinUi]::EnsureShown($shellHwnd) | Out-Null
if ($WindowSize) {
    if ($WindowSize -notmatch '^(\d+)x(\d+)$') { throw '-WindowSize wants WIDTHxHEIGHT in physical pixels, e.g. 1600x900' }
    $sizeLine = [HesWinUi]::FitWindow($shellHwnd, [int]$Matches[1], [int]$Matches[2])
    Write-Step "window    $sizeLine (resized to fit $([HesWinUi]::MonitorInfo($shellHwnd)))"
}
$waited = Wait-Until -TimeoutMs 8000 -Condition {
    (Get-Content -LiteralPath $state.CurrentShellLog -ErrorAction SilentlyContinue | Select-String -SimpleMatch 'shell:first_frame') -ne $null
}
if (-not $waited) {
    $err = (Get-Content -LiteralPath $ShellErrLog -Raw -ErrorAction SilentlyContinue)
    Write-Host "[drive] warning: no shell:first_frame line yet$([Environment]::NewLine)$err"
}

# ----------------------------------------------------------------------- keys

$tokens = @()
if ($Keys) {
    $tokens = @($Keys -split '[,\s]+' | Where-Object { $_ -ne '' })
}

foreach ($token in $tokens) {
    if ($token -match '^wait:(\d+)$') {
        Start-Sleep -Milliseconds ([int]$Matches[1])
        continue
    }
    $resolved = Resolve-KeyToken $token
    $name = $resolved[0]
    $hold = $resolved[1]
    $vk = Get-KeyVk $name
    if ($KeyMode -eq 'sendinput') {
        $failure = [HesWinUi]::SendKey($shellHwnd, [int]$vk[0], [bool]$vk[1], $hold)
        if ($failure) { throw "key '$token': $failure" }
    } else {
        [HesWinUi]::PostKey($shellHwnd, [int]$vk[0], [bool]$vk[1], $hold)
    }
    Start-Sleep -Milliseconds $KeyDelayMs
}
if ($tokens.Count -gt 0) { Write-Step "keys      $($tokens -join ' ') ($KeyMode)" }
if ($Repaint) {
    $repaintKey = Get-KeyVk 'x'
    [HesWinUi]::PostKey($shellHwnd, [int]$repaintKey[0], [bool]$repaintKey[1], $KeyHoldMs)
    Start-Sleep -Milliseconds $KeyDelayMs
    Write-Step "repaint   one no-op key (see -Repaint)"
}

# ----------------------------------------------------------------------- shot

if ($Shot) {
    Start-Sleep -Milliseconds $SettleMs
    [HesWinUi]::EnsureShown($shellHwnd) | Out-Null
    if (-not $NoActivate) {
        # Raising the shell before the capture is not needed for PrintWindow itself,
        # but it keeps the shell in front of the developer's other windows and gives
        # the repaint a moment to land after the raise.
        [HesWinUi]::Activate($shellHwnd) | Out-Null
        Start-Sleep -Milliseconds 250
    }
    $shotPath = if ([System.IO.Path]::IsPathRooted($Shot)) { $Shot } else { Join-Path (Get-Location).Path $Shot }
    $shotTargetDir = Split-Path -Parent $shotPath
    if ($shotTargetDir -and -not (Test-Path -LiteralPath $shotTargetDir)) { New-Item -ItemType Directory -Force -Path $shotTargetDir | Out-Null }
    $how = [HesWinUi]::Capture($shellHwnd, $shotPath, $true)
    $cover = [HesWinUi]::TopWindowAtCentre($shellHwnd)
    Write-Step "shot      $shotPath ($how)"
    if ($cover -ne '<self>') { Write-Host "[drive] note: $cover covers the centre of the shell window (the capture above is still the shell's own pixels)" }
}

# ------------------------------------------------------------------------ log

$newLines = @()
if (Test-Path -LiteralPath $state.CurrentShellLog) {
    $newLines = @(Get-Content -LiteralPath $state.CurrentShellLog | Select-Object -Skip $logOffset)
}
Write-Step "window    $([HesWinUi]::Describe($shellHwnd)) on $([HesWinUi]::MonitorInfo($shellHwnd))"
$overhang = [HesWinUi]::Overhang($shellHwnd)
if ($overhang) {
    Write-Step "window    hangs off the monitor by left/top/right/bottom = $overhang px - a screen capture would clip that; -WindowSize 1600x900 fits it (the window capture above does not care)"
}
Write-Step "logs      $($state.CurrentShellLog) (hub: $HubLog)"
if (-not $Quiet) {
    Write-Host '--- shell log (new lines) ---'
    if ($newLines.Count -eq 0) { Write-Host '(no new shell:* lines)' } else { $newLines | ForEach-Object { Write-Host $_ } }
    $errLines = @(Get-Content -LiteralPath $ShellErrLog -ErrorAction SilentlyContinue)
    if ($errLines.Count -gt 0) {
        Write-Host '--- shell stderr ---'
        $errLines | ForEach-Object { Write-Host $_ }
    }
    Write-Host '--- end ---'
}

if ($Log) {
    $logTarget = if ([System.IO.Path]::IsPathRooted($Log)) { $Log } else { Join-Path (Get-Location).Path $Log }
    $logTargetDir = Split-Path -Parent $logTarget
    if ($logTargetDir -and -not (Test-Path -LiteralPath $logTargetDir)) { New-Item -ItemType Directory -Force -Path $logTargetDir | Out-Null }
    Copy-Item -LiteralPath $state.CurrentShellLog -Destination $logTarget -Force
    Write-Step "log       $logTarget"
}

# ------------------------------------------------------------------- teardown

if ($Keep) {
    Save-State $WorkDir $state
    Write-Step "kept      hub pid $($state.HubPid) on $hubUrl, shell pid $($state.ShellPid) - another -Profile $Profile run reuses them, -Stop ends them"
} else {
    if ($state.ShellPid) { Stop-ProcessQuiet $state.ShellPid }
    if ($state.HubPid) { Stop-ProcessQuiet $state.HubPid }
    Remove-Item -LiteralPath (Get-StatePath $WorkDir) -Force -ErrorAction SilentlyContinue
    Write-Step "stopped   hub pid $($state.HubPid), shell pid $($state.ShellPid) (logs kept in $LogDir)"
}
