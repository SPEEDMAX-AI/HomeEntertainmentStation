param(
    [int]$Width = 0,
    [int]$Height = 0,
    [string]$WindowTitle = 'Android Emulator'
)

# Remove the frame and stretch the emulator over a monitor. The guest framebuffer should
# already match the monitor resolution (for example -skin 2560x1440 on a 2560x1440 display).
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System;
using System.Runtime.InteropServices;

public static class EmulatorWindow {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern int GetWindowLong(IntPtr hWnd, int nIndex);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern int SetWindowLong(IntPtr hWnd, int nIndex, int dwNewLong);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int x, int y, int cx, int cy, uint flags);

    [DllImport("user32.dll")]
    public static extern bool ShowWindowAsync(IntPtr hWnd, int nCmdShow);

    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern uint GetDpiForWindow(IntPtr hWnd);
}
"@

$screen = if ($Width -gt 0 -and $Height -gt 0) {
    [PSCustomObject]@{ Bounds = [PSCustomObject]@{ Width = $Width; Height = $Height; X = 0; Y = 0 } }
} else {
    [System.Windows.Forms.Screen]::PrimaryScreen
}

$deadline = (Get-Date).AddSeconds(45)
$windowProcess = $null
while ((Get-Date) -lt $deadline -and -not $windowProcess) {
    $windowProcess = Get-Process | Where-Object { $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle -match $WindowTitle } | Select-Object -First 1
    if (-not $windowProcess) { Start-Sleep -Milliseconds 500 }
}

if (-not $windowProcess) {
    throw "Could not find an emulator window matching '$WindowTitle'."
}

$handle = [IntPtr]$windowProcess.MainWindowHandle

# Qt/emulator windows size in logical pixels at the current Windows display scale.
# Divide the physical monitor size by that scale so the final window fills the monitor
# without cropping when Windows is using 125%, 150%, etc.
$windowDpi = [EmulatorWindow]::GetDpiForWindow($handle)
$dpiScale = if ($windowDpi -gt 0) { $windowDpi / 96.0 } else { 1.0 }
$targetWidth = if ($Width -gt 0) { $Width } else { [int][Math]::Round($screen.Bounds.Width / $dpiScale) }
$targetHeight = if ($Height -gt 0) { $Height } else { [int][Math]::Round($screen.Bounds.Height / $dpiScale) }

$GWL_STYLE = -16
$WS_CAPTION = 0x00C00000
$WS_THICKFRAME = 0x00040000
$SWP_FRAMECHANGED = 0x0020
$SWP_SHOWWINDOW = 0x0040

$style = [EmulatorWindow]::GetWindowLong($handle, $GWL_STYLE)
$newStyle = $style -band (-bnot $WS_CAPTION) -band (-bnot $WS_THICKFRAME)
[void][EmulatorWindow]::SetWindowLong($handle, $GWL_STYLE, $newStyle)
$HWND_TOPMOST = [IntPtr](-1)
$HWND_NOTOPMOST = [IntPtr](-2)
[void][EmulatorWindow]::ShowWindowAsync($handle, 5)
[void][EmulatorWindow]::SetWindowPos(
    $handle,
    $HWND_TOPMOST,
    [int]$screen.Bounds.X,
    [int]$screen.Bounds.Y,
    $targetWidth,
    $targetHeight,
    $SWP_FRAMECHANGED
)
[void][EmulatorWindow]::SetWindowPos(
    $handle,
    $HWND_NOTOPMOST,
    [int]$screen.Bounds.X,
    [int]$screen.Bounds.Y,
    $targetWidth,
    $targetHeight,
    $SWP_SHOWWINDOW
)
[void][EmulatorWindow]::SetForegroundWindow($handle)

Write-Output "Emulator window set to borderless $targetWidth x $targetHeight logical pixels on a $($screen.Bounds.Width)x$($screen.Bounds.Height) display at $windowDpi DPI (PID $($windowProcess.Id))."
