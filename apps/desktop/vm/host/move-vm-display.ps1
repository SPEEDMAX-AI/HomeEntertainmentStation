<#
  Moves the QEMU GTK window onto a dedicated monitor and makes it a borderless
  fullscreen window there, so the Linux VM can live on its own physical screen
  without task bar / title bar chrome.

  Usage:
    .\move-vm-display.ps1                 # default: the "VDD by MTT" virtual display
    .\move-vm-display.ps1 -MonitorIndex 1 # or by EnumDisplayMonitors order
    .\move-vm-display.ps1 -Restore        # put the window back into a normal frame
#>
param(
  [int]$MonitorIndex = -1,
  [string]$MonitorName = 'VDD by MTT',
  [switch]$Restore,
  [int]$TimeoutSeconds = 30
)
$ErrorActionPreference = 'Stop'

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;
using System.Collections.Generic;

public static class VmDisplay {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
  public struct MONITORINFOEX {
    public int cbSize; public RECT rcMonitor; public RECT rcWork; public uint dwFlags;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string szDevice;
  }
  public delegate bool MonitorEnumProc(IntPtr hMonitor, IntPtr hdc, ref RECT rect, IntPtr data);

  [DllImport("user32.dll")] public static extern bool EnumDisplayMonitors(IntPtr hdc, IntPtr clip, MonitorEnumProc proc, IntPtr data);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern bool GetMonitorInfoW(IntPtr hMonitor, ref MONITORINFOEX info);
  [DllImport("user32.dll", CharSet=CharSet.Ansi)] public static extern bool EnumDisplayDevicesA(string device, uint devNum, ref DEVICE dd, uint flags);
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Ansi)]
  public struct DEVICE {
    public int cb;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string DeviceName;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst=128)] public string DeviceString;
    public int StateFlags;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst=128)] public string DeviceID;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst=128)] public string DeviceKey;
  }

  [DllImport("user32.dll")] public static extern IntPtr GetWindowLongPtrW(IntPtr hwnd, int index);
  [DllImport("user32.dll")] public static extern IntPtr SetWindowLongPtrW(IntPtr hwnd, int index, IntPtr value);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hwnd, int cmd);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern IntPtr GetParent(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
  [DllImport("shcore.dll")] public static extern int SetProcessDpiAwareness(int value);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();

  public static void MakeDpiAware() {
    try { SetProcessDpiAwareness(2); } catch { SetProcessDPIAware(); }
  }

  public class MonInfo {
    public string Device; public string Adapter; public int Left, Top, Right, Bottom; public bool Primary;
    public int Width { get { return Right - Left; } }
    public int Height { get { return Bottom - Top; } }
  }

  public static List<MonInfo> Monitors() {
    var list = new List<MonInfo>();
    EnumDisplayMonitors(IntPtr.Zero, IntPtr.Zero, (IntPtr hMon, IntPtr hdc, ref RECT r, IntPtr d) => {
      var info = new MONITORINFOEX();
      info.cbSize = Marshal.SizeOf(typeof(MONITORINFOEX));
      if (GetMonitorInfoW(hMon, ref info)) {
        var dd = new DEVICE(); dd.cb = Marshal.SizeOf(typeof(DEVICE));
        string adapter = "";
        if (EnumDisplayDevicesA(info.szDevice, 0, ref dd, 0)) adapter = dd.DeviceString;
        list.Add(new MonInfo {
          Device = info.szDevice, Adapter = adapter,
          Left = info.rcMonitor.Left, Top = info.rcMonitor.Top,
          Right = info.rcMonitor.Right, Bottom = info.rcMonitor.Bottom,
          Primary = (info.dwFlags & 1) != 0
        });
      }
      return true;
    }, IntPtr.Zero);
    return list;
  }

  const int GWL_STYLE = -16;
  const long WS_CAPTION = 0x00C00000L;
  const long WS_THICKFRAME = 0x00040000L;
  const long WS_POPUP = 0x80000000L;
  const long WS_VISIBLE = 0x10000000L;
  const uint SWP_NOZORDER = 0x0004;
  const uint SWP_SHOWWINDOW = 0x0040;
  const uint SWP_FRAMECHANGED = 0x0020;

  public static void BorderlessFullscreen(IntPtr hwnd, int x, int y, int w, int h) {
    long style = GetWindowLongPtrW(hwnd, GWL_STYLE).ToInt64();
    style &= ~(WS_CAPTION | WS_THICKFRAME);
    style |= WS_POPUP | WS_VISIBLE;
    SetWindowLongPtrW(hwnd, GWL_STYLE, new IntPtr(style));
    SetWindowPos(hwnd, IntPtr.Zero, x, y, w, h, SWP_NOZORDER | SWP_SHOWWINDOW | SWP_FRAMECHANGED);
    BringWindowToTop(hwnd);
    SetForegroundWindow(hwnd);
  }

  public static void RestoreFrame(IntPtr hwnd, int x, int y, int w, int h) {
    long style = GetWindowLongPtrW(hwnd, GWL_STYLE).ToInt64();
    style &= ~WS_POPUP;
    style |= WS_CAPTION | WS_THICKFRAME | WS_VISIBLE;
    SetWindowLongPtrW(hwnd, GWL_STYLE, new IntPtr(style));
    SetWindowPos(hwnd, IntPtr.Zero, x, y, w, h, SWP_NOZORDER | SWP_SHOWWINDOW | SWP_FRAMECHANGED);
  }

  public static string Rect(IntPtr hwnd) {
    RECT r;
    if (!GetWindowRect(hwnd, out r)) return "(no rect)";
    return string.Format("{0},{1} {2}x{3}", r.Left, r.Top, r.Right - r.Left, r.Bottom - r.Top);
  }
}
"@

[VmDisplay]::MakeDpiAware()

$monitors = [VmDisplay]::Monitors()
Write-Host "monitors:"
for ($i = 0; $i -lt $monitors.Count; $i++) {
  $m = $monitors[$i]
  Write-Host ("  [{0}] {1} '{2}' {3},{4} {5}x{6}{7}" -f $i, $m.Device, $m.Adapter, $m.Left, $m.Top, $m.Width, $m.Height, $(if ($m.Primary) { " (primary)" } else { "" }))
}

# Wait for the QEMU GTK window to show up.
$hwnd = [IntPtr]::Zero
$deadline = (Get-Date).AddSeconds($TimeoutSeconds)
do {
  $proc = Get-Process -Name 'qemu-system-x86_64' -ErrorAction SilentlyContinue |
    Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
  if ($proc) { $hwnd = [IntPtr]$proc.MainWindowHandle; break }
  Start-Sleep -Milliseconds 250
} while ((Get-Date) -lt $deadline)
if ($hwnd -eq [IntPtr]::Zero) { throw "no QEMU window found (is the VM started with -Gui?)" }

if ($Restore) {
  $target = $monitors | Where-Object { $_.Primary } | Select-Object -First 1
  [VmDisplay]::RestoreFrame($hwnd, $target.Left + 80, $target.Top + 80, 1600, 900)
  Write-Host "restored window frame at $([VmDisplay]::Rect($hwnd))"
  return
}

$target = $null
if ($MonitorIndex -ge 0) {
  $target = $monitors[$MonitorIndex]
} else {
  $target = $monitors | Where-Object { $_.Adapter -like "*$MonitorName*" -and -not $_.Primary } | Select-Object -First 1
  if (-not $target) { $target = $monitors | Where-Object { $_.Adapter -like "*$MonitorName*" } | Select-Object -First 1 }
  if (-not $target) { $target = $monitors | Where-Object { -not $_.Primary } | Select-Object -First 1 }
}
if (-not $target) { throw "target monitor '$MonitorName' not found" }

# Windows keeps a 1px invisible border on the left/right of a borderless window,
# so a window placed exactly on the monitor rect leaves the guest surface 1px
# right of the display's first pixel column. Overscan by 1px on both sides.
$x = $target.Left - 1
$w = $target.Width + 2
[VmDisplay]::BorderlessFullscreen($hwnd, $x, $target.Top, $w, $target.Height)
Start-Sleep -Milliseconds 400
[VmDisplay]::BorderlessFullscreen($hwnd, $x, $target.Top, $w, $target.Height)
Write-Host ("window on {0} ({1}): {2}" -f $target.Device, $target.Adapter, [VmDisplay]::Rect($hwnd))

