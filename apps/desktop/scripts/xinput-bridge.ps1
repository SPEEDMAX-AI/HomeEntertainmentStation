param(
    [string]$Server = 'http://127.0.0.1:4173'
)

# Windows-native controller bridge. The OpenCode browser preview runs inside a
# sandboxed iframe where the Gamepad API is not reliably exposed. XInput is read
# here, outside the browser, and button changes are pushed to the local PoC server.
Add-Type -AssemblyName System.Net.Http
Add-Type @"
using System;
using System.Runtime.InteropServices;

public static class XInputBridge {
    [StructLayout(LayoutKind.Sequential)]
    public struct XINPUT_GAMEPAD {
        public ushort wButtons;
        public byte bLeftTrigger;
        public byte bRightTrigger;
        public short sThumbLX;
        public short sThumbLY;
        public short sThumbRX;
        public short sThumbRY;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct XINPUT_STATE {
        public uint dwPacketNumber;
        public XINPUT_GAMEPAD Gamepad;
    }

    [DllImport("xinput1_4.dll")]
    public static extern uint XInputGetState(uint dwUserIndex, out XINPUT_STATE pState);

    // Undocumented XInputGetStateEx: exposes the Xbox Guide button in bit 0x0400.
    [DllImport("xinput1_4.dll", EntryPoint = "#100")]
    public static extern uint XInputGetStateEx(uint dwUserIndex, out XINPUT_STATE pState);

    public static uint GetState(uint dwUserIndex, out XINPUT_STATE pState) {
        try { return XInputGetStateEx(dwUserIndex, out pState); }
        catch (EntryPointNotFoundException) { return XInputGetState(dwUserIndex, out pState); }
    }
}
"@

$W = @{
    Up = 0x0001; Down = 0x0002; Left = 0x0004; Right = 0x0008
    Start = 0x0010; Back = 0x0020; LeftThumb = 0x0040; RightThumb = 0x0080
    LB = 0x0100; RB = 0x0200; Guide = 0x0400; A = 0x1000; B = 0x2000; X = 0x4000; Y = 0x8000
}

function Read-Buttons([uint16]$bits) {
    return [ordered]@{
        up    = (($bits -band $W.Up) -ne 0)
        down  = (($bits -band $W.Down) -ne 0)
        left  = (($bits -band $W.Left) -ne 0)
        right = (($bits -band $W.Right) -ne 0)
        a     = (($bits -band $W.A) -ne 0)
        b     = (($bits -band $W.B) -ne 0)
        lb    = (($bits -band $W.LB) -ne 0)
        rb    = (($bits -band $W.RB) -ne 0)
        view  = (($bits -band $W.Back) -ne 0)
        menu  = (($bits -band $W.Start) -ne 0)
        guide = (($bits -band $W.Guide) -ne 0)
    }
}

$http = New-Object System.Net.Http.HttpClient
$http.Timeout = [TimeSpan]::FromSeconds(1)
$endpoint = "$Server/api/input"
$lastConnected = $false
$lastSignature = $null
$stickDirection = $null
$lastSentAt = [DateTime]::MinValue
Write-Host 'XInput bridge started. Sending button changes + 10 Hz held heartbeats to POST /api/input ...'

while ($true) {
    $found = $false
    $activeSlot = 0
    $state = New-Object XInputBridge+XINPUT_STATE

    for ($slot = 0; $slot -lt 4; $slot++) {
        if ([XInputBridge]::GetState([uint32]$slot, [ref]$state) -eq 0) {
            $found = $true
            $activeSlot = $slot
            break
        }
    }

    if ($found) {
        $buttons = Read-Buttons $state.Gamepad.wButtons
        # Analog stick: press threshold 0.40, release threshold 0.24, choose only the
        # dominant axis. This prevents drift and diagonals from producing unintended
        # up/down jumps while moving horizontally (or vice versa).
        $dpadDown = ($state.Gamepad.wButtons -band 0x000F) -ne 0
        if ($dpadDown) {
            $stickDirection = $null
        } else {
            $axisX = [int]$state.Gamepad.sThumbLX
            $axisY = [int]$state.Gamepad.sThumbLY
            $stillHeld = switch ($stickDirection) {
                'left'  { $axisX -lt -7800 }
                'right' { $axisX -gt 7800 }
                'up'    { $axisY -gt 7800 }
                'down'  { $axisY -lt -7800 }
                default { $false }
            }
            if (-not $stillHeld) { $stickDirection = $null }
            if (-not $stickDirection) {
                $absX = [Math]::Abs($axisX)
                $absY = [Math]::Abs($axisY)
                if ($absX -gt 13000 -or $absY -gt 13000) {
                    if ($absX -gt 13000 -and $absX -ge ($absY * 1.15)) {
                        $stickDirection = if ($axisX -lt 0) { 'left' } else { 'right' }
                    } elseif ($absY -gt 13000 -and $absY -ge ($absX * 1.15)) {
                        $stickDirection = if ($axisY -lt 0) { 'down' } else { 'up' }
                    }
                }
            }
            if ($stickDirection) { $buttons[$stickDirection] = $true }
        }

        # Send edges only. A 30 Hz stream of unchanged held state caused press/release
        # events to queue in the browser and made movement feel stuck and then jump.
        # The UI now repeats held directions locally on its own animation loop.
        $pressedNames = @($buttons.GetEnumerator() | Where-Object { $_.Value } | ForEach-Object { $_.Key })
        $anyPressed = $pressedNames.Count -gt 0
        $signature = ($pressedNames -join ',') + "|$activeSlot"
        $msSinceSend = ([DateTime]::UtcNow - $lastSentAt).TotalMilliseconds
        # Immediate edge on every press/release. While something is held, a slow 10 Hz
        # heartbeat drives repeat in the UI even if iframe animation frames are throttled.
        $shouldSend = ($signature -ne $lastSignature) -or (-not $lastConnected) -or ($anyPressed -and $msSinceSend -ge 100)
        if ($shouldSend) {
            $payload = @{
                connected = $true
                controller = "XInput slot $activeSlot"
                buttons = $buttons
            } | ConvertTo-Json -Compress -Depth 4
            try {
                $content = New-Object System.Net.Http.StringContent($payload, [System.Text.Encoding]::UTF8, 'application/json')
                [void]$http.PostAsync($endpoint, $content).GetAwaiter().GetResult()
                $lastSignature = $signature
                $lastSentAt = [DateTime]::UtcNow
                if (-not $lastConnected) { Write-Host 'Controller connected.'; $lastConnected = $true }
            } catch {
                # Server may still be starting; retry the same change on the next tick.
            }
        }
    } elseif ($lastConnected) {
        $payload = @{ connected = $false; controller = $null; buttons = @{} } | ConvertTo-Json -Compress
        try {
            $content = New-Object System.Net.Http.StringContent($payload, [System.Text.Encoding]::UTF8, 'application/json')
            [void]$http.PostAsync($endpoint, $content).GetAwaiter().GetResult()
            Write-Host 'Controller disconnected.'
            $lastConnected = $false
            $lastSignature = $null
        } catch {}
    }

    Start-Sleep -Milliseconds 25
}
