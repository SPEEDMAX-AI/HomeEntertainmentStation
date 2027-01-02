<#
  Captures the VM screen to a PNG from the host.

  The QEMU window is not always on the same display: `run-vm.ps1 -Gui` on its own leaves it
  fullscreen on the primary monitor, while `move-vm-display.ps1` puts it on the "VDD by MTT"
  virtual screen. A hard-coded rect therefore photographs empty desktop (white frames) as soon
  as the window moves, so the rect is taken from the QEMU window itself: bring it to the front
  (SetForegroundWindow) and use its GetWindowRect. Only when no QEMU window rect can be taken
  does it fall back to the secondary monitor (the VDD screen) and then to the primary screen.

  Runs DPI-aware so CopyFromScreen speaks physical pixels. QEMU's GTK is only system-DPI aware,
  so the guest framebuffer (1817x1251) is stretched onto whatever panel the window is on - pass
  -ResizeWidth 1817 to get the guest framebuffer back.

  Diagnostics go to stderr, one line, so a bad shot can be explained:
    capture-vdd: rect=0,0 3840x2160 source=qemu-window pid=15804 hwnd=... focused=True out=...
  If the window rect could not be taken the warning names the failing step (no such process /
  no MainWindowHandle / GetWindowRect failed / rect smaller than -MinSize or off-screen), and the
  script says which fallback rect it used instead. A frame that comes out a single colour raises
  a warning too - that is the signature of an empty rect.

  Usage:
    .\capture-vdd.ps1 -Out shot.png
    .\capture-vdd.ps1 -Out shot.png -ResizeWidth 1817     # guest framebuffer pixels
    .\capture-vdd.ps1 -Out shot.png -NoFocus              # do not raise the window first
#>
param(
  [string]$Out = "$env:TEMP\vdd.png",
  [int]$ResizeWidth = 0,
  [string]$ProcessName = 'qemu-system-x86_64',
  [switch]$NoFocus,
  [int]$MinSize = 200
)
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Drawing;
using System.Runtime.InteropServices;
public static class VmCapture {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
  [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, UIntPtr dwExtraInfo);
  [DllImport("shcore.dll")] public static extern int SetProcessDpiAwareness(int v);
  public static void Aware() { try { SetProcessDpiAwareness(2); } catch {} }
  public static int[] RectOf(long h) {
    RECT r;
    if (!GetWindowRect(new IntPtr(h), out r)) return new int[0];
    return new int[] { r.Left, r.Top, r.Right - r.Left, r.Bottom - r.Top };
  }
  public static bool Focus(long h) {
    var p = new IntPtr(h);
    if (IsIconic(p)) ShowWindow(p, 9);
    ShowWindow(p, 5);
    // Windows only lets the foreground process hand over focus; a background script is refused
    // (SetForegroundWindow returns false and GetForegroundWindow stays put). Pressing ALT first
    // is the documented way to drop that lock without minimising the window, which would cost
    // QEMU its borderless-fullscreen geometry.
    keybd_event(0x12, 0, 0, UIntPtr.Zero);
    keybd_event(0x12, 0, 2, UIntPtr.Zero);
    BringWindowToTop(p);
    SetForegroundWindow(p);
    System.Threading.Thread.Sleep(600);
    return GetForegroundWindow() == p;
  }
  public static void Shot(int x, int y, int w, int h, string path) {
    using (var bmp = new Bitmap(w, h)) {
      using (var g = Graphics.FromImage(bmp)) g.CopyFromScreen(x, y, 0, 0, new Size(w, h));
      bmp.Save(path, System.Drawing.Imaging.ImageFormat.Png);
    }
  }
  public static bool IsUniform(string path, int grid) {
    using (var bmp = new Bitmap(path)) {
      Color? first = null;
      for (int ix = 0; ix < grid; ix++)
        for (int iy = 0; iy < grid; iy++) {
          var c = bmp.GetPixel(ix * (bmp.Width - 1) / grid, iy * (bmp.Height - 1) / grid);
          if (first == null) first = c;
          else if (c.ToArgb() != first.Value.ToArgb()) return false;
        }
      return true;
    }
  }
}
"@ -ReferencedAssemblies System.Drawing
[VmCapture]::Aware()

function Note([string]$message) { [Console]::Error.WriteLine("capture-vdd: $message") }

$rect = $null
$source = $null

# 1) the QEMU window, wherever it currently is
$procs = @(Get-Process -Name $ProcessName -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 })
if ($procs.Count -eq 0) {
  $running = @(Get-Process -Name $ProcessName -ErrorAction SilentlyContinue).Count
  if ($running -gt 0) {
    Note "no window rect: $running '$ProcessName' process(es) running but none has MainWindowHandle != 0"
  } else {
    Note "no window rect: no '$ProcessName' process is running"
  }
} else {
  $proc = $procs | Select-Object -First 1
  $hwnd = [int64]$proc.MainWindowHandle
  $focused = $true
  if (-not $NoFocus) {
    $focused = [VmCapture]::Focus($hwnd)
    if (-not $focused) { Note "could not raise pid $($proc.Id) to the foreground (SetForegroundWindow returned false); the shot may show whatever covers it" }
  }
  $r = [VmCapture]::RectOf($hwnd)
  if ($r.Length -lt 4) {
    Note "no window rect: GetWindowRect failed for pid $($proc.Id) (hwnd $hwnd)"
  } elseif ($r[2] -lt $MinSize -or $r[3] -lt $MinSize) {
    Note "no window rect: pid $($proc.Id) rect $($r[0]),$($r[1]) $($r[2])x$($r[3]) is smaller than ${MinSize}px (minimised?)"
  } else {
    $vs = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $left = [math]::Max($r[0], $vs.Left)
    $top = [math]::Max($r[1], $vs.Top)
    $right = [math]::Min($r[0] + $r[2], $vs.Right)
    $bottom = [math]::Min($r[1] + $r[3], $vs.Bottom)
    if (($right - $left) -lt $MinSize -or ($bottom - $top) -lt $MinSize) {
      Note "no window rect: pid $($proc.Id) rect $($r[0]),$($r[1]) $($r[2])x$($r[3]) is off-screen (virtual screen $($vs.Left),$($vs.Top) $($vs.Width)x$($vs.Height))"
    } else {
      $rect = @($left, $top, ($right - $left), ($bottom - $top))
      $source = "qemu-window pid=$($proc.Id) hwnd=$hwnd focused=$focused"
    }
  }
}

# 2) fallback: the dedicated VDD/secondary monitor, else the primary screen
if ($null -eq $rect) {
  $screens = [System.Windows.Forms.Screen]::AllScreens
  $secondary = $screens |
    Where-Object { -not $_.Primary -and $_.Bounds.Width -ge $MinSize -and $_.Bounds.Height -ge $MinSize } |
    Sort-Object { $_.Bounds.Width * $_.Bounds.Height } -Descending |
    Select-Object -First 1
  if ($null -ne $secondary) {
    $b = $secondary.Bounds
    $rect = @($b.X, $b.Y, $b.Width, $b.Height)
    $source = "secondary-screen $($secondary.DeviceName)"
  } else {
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $rect = @($b.X, $b.Y, $b.Width, $b.Height)
    $source = 'primary-screen'
  }
  Note "no QEMU window rect - falling back to $source at $($rect[0]),$($rect[1]) $($rect[2])x$($rect[3])"
}

[VmCapture]::Shot($rect[0], $rect[1], $rect[2], $rect[3], $Out)
Note "rect=$($rect[0]),$($rect[1]) $($rect[2])x$($rect[3]) source=$source out=$Out"
if ([VmCapture]::IsUniform($Out, 12)) {
  Write-Warning "capture-vdd: the frame is a single colour - the rect probably shows no window (rect $($rect[0]),$($rect[1]) $($rect[2])x$($rect[3]), source=$source)"
}
if ($ResizeWidth -gt 0) {
  $src = [System.Drawing.Image]::FromFile($Out)
  $h = [int]([math]::Round($src.Height * $ResizeWidth / $src.Width))
  $dst = New-Object System.Drawing.Bitmap $ResizeWidth, $h
  $g = [System.Drawing.Graphics]::FromImage($dst)
  $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
  $g.DrawImage($src, 0, 0, $ResizeWidth, $h)
  $g.Dispose(); $src.Dispose()
  $scaled = [System.IO.Path]::ChangeExtension($Out, $null).TrimEnd('.') + "-$ResizeWidth.png"
  $dst.Save($scaled, [System.Drawing.Imaging.ImageFormat]::Png)
  $dst.Dispose()
  Write-Output $scaled
}
Write-Output $Out
