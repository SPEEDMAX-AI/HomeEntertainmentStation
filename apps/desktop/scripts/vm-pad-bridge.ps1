param(
    [string]$SshTarget = 'arch@127.0.0.1',
    [int]$SshPort = 2222,
    [string]$GuestScript = '~/pad-bridge.py',
    [int]$Slot = 0,
    [int]$PollMs = 8
)

# Windows half of the VM controller bridge. QEMU only forwards keyboard and
# mouse into the guest, so the controller is polled here with XInput and the
# state is streamed over the SSH tunnel run-vm.ps1 already forwards (port 2222).
# The guest replays the lines onto a uinput gamepad
# (apps/desktop/scripts/vm-pad-bridge-guest.py), which is what gilrs and the TV UI read.
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class VmPadXInput {
    [StructLayout(LayoutKind.Sequential)]
    public struct State {
        public ushort Buttons;
        public byte LeftTrigger, RightTrigger;
        public short LX, LY, RX, RY;
    }
    [StructLayout(LayoutKind.Sequential)]
    private struct Raw { public uint Packet; public State Pad; }
    [DllImport("xinput1_4.dll")] private static extern uint XInputGetState(uint idx, out Raw st);
    // XInputGetStateEx also exposes the Guide button (bit 0x0400).
    [DllImport("xinput1_4.dll", EntryPoint = "#100")] private static extern uint XInputGetStateEx(uint idx, out Raw st);
    public static bool TryRead(uint idx, out State state) {
        Raw raw;
        uint result;
        try { result = XInputGetStateEx(idx, out raw); }
        catch (EntryPointNotFoundException) { result = XInputGetState(idx, out raw); }
        state = raw.Pad;
        return result == 0;
    }
}
"@

$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = 'ssh.exe'
$psi.Arguments = "-T -p $SshPort -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null $SshTarget `"sudo python3 $GuestScript`""
$psi.RedirectStandardInput = $true
$psi.UseShellExecute = $false
$proc = [System.Diagnostics.Process]::Start($psi)

$state = New-Object VmPadXInput+State
$ssh = $null
$connected = $false
$lastLine = ''
$lastSent = [DateTime]::MinValue
try {
    while ($true) {
        if (-not $ssh -or $ssh.HasExited) {
            if ($ssh) {
                Write-Host 'ssh pipe closed; reconnecting'
                try { $ssh.Kill() } catch {}
            }
            $ssh = [System.Diagnostics.Process]::Start($psi)
            $lastLine = ''
            Start-Sleep -Milliseconds 300
        }
        if ([VmPadXInput]::TryRead([uint32]$Slot, [ref]$state)) {
            if (-not $connected) {
                Write-Host "controller connected (slot $Slot)"
                $connected = $true
            }
            $line = 'S {0:X4} {1} {2} {3} {4} {5} {6}' -f $state.Buttons, $state.LX, $state.LY, $state.RX, $state.RY, $state.LeftTrigger, $state.RightTrigger
            $now = [DateTime]::UtcNow
            if ($line -ne $lastLine -or ($now - $lastSent).TotalMilliseconds -ge 500) {
                try {
                    $ssh.StandardInput.WriteLine($line)
                    $ssh.StandardInput.Flush()
                    $lastLine = $line
                    $lastSent = $now
                } catch {
                    try { $ssh.Kill() } catch {}
                    $ssh = $null
                    continue
                }
            }
        } elseif ($connected) {
            Write-Host 'controller disconnected'
            $connected = $false
        }
        Start-Sleep -Milliseconds $PollMs
    }
} finally {
    if ($ssh) {
        try { $ssh.StandardInput.Close() } catch {}
        try { if (-not $ssh.WaitForExit(2000)) { $ssh.Kill() } } catch {}
    }
}
