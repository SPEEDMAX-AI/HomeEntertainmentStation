<#
  Captures the VM screen to a PNG from the host.

  The QEMU window is not always on the same display: `run-vm.ps1 -Gui` on its own leaves it
  fullscreen on the primary monitor, while `move-vm-display.ps1` puts it on the "VDD by MTT"
  virtual screen. A hard-coded rect therefore photographs empty desktop (white frames) as soon
  as the window moves, so the rect is taken from the QEMU window itself (its GetWindowRect).
  Only when no QEMU window rect can be taken does it fall back to the secondary monitor (the VDD
  screen) and then to the primary screen.

  The window is NOT raised by default: a screenshot must not steal the host's focus, because a
  foreground QEMU window takes whatever is typed on the host straight into the guest. Pass
  -Focus only when the VM window is covered (that also un-minimises it). CopyFromScreen
  photographs the desktop rather than one window, so a covered window would simply show whoever
  covers it: before writing anything the script samples a 7x7 grid inside the rect and, if the
  top-level window at any point is not the QEMU one, exits 1 and names it - clear it or pass
  -Focus. Nothing is written in that case.

  Runs DPI-aware so CopyFromScreen speaks physical pixels. The kiosk pins the guest screen to
  1920x1080 (apps/desktop/vm/guest/tvui-session.sh) while the QEMU window fills the host VDD
  panel's 2420x1668 (aspect 1.451), so QEMU stretches the 16:9 framebuffer across the window:
  pass -ResizeWidth 1920 -ResizeHeight 1080 to get the 1920x1080 guest pixels back.

  Diagnostics go to stderr, one line, so a bad shot can be explained:
    capture-vdd: rect=0,0 3840x2160 source=qemu-window pid=15804 hwnd=... focused=True out=...
  `focused=` is whether the VM window was the foreground window when the shot was taken (`False`
  is the normal, unraised case). If the window rect could not be taken the warning names the
  failing step (no such process / no MainWindowHandle / GetWindowRect failed / rect smaller than
  -MinSize or off-screen), and the script says which fallback rect it used instead. A frame that
  comes out a single colour raises a warning too - that is the signature of an empty rect.

  Usage:
    .\capture-vdd.ps1 -Out shot.png
    .\capture-vdd.ps1 -Out shot.png -ResizeWidth 1920 -ResizeHeight 1080     # 1920x1080 guest pixels
    .\capture-vdd.ps1 -Out shot.png -Focus                # raise the window first (it is covered)
  -NoFocus is still accepted and changes nothing: not raising is the default now.
#>
param(
  [string]$Out = "$env:TEMP\vdd.png",
  [int]$ResizeWidth = 0,
  # With -ResizeWidth: resize to exactly WxH instead of keeping the window's aspect.
  [int]$ResizeHeight = 0,
  [string]$ProcessName = 'qemu-system-x86_64',
  # Off by default on purpose: raising the QEMU window makes it swallow host keystrokes.
  [switch]$Focus,
  # Kept so callers that already pass -NoFocus keep working; not raising is the default.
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
  [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(POINT p);
  [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr h, uint flags);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, System.Text.StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr h, System.Text.StringBuilder s, int n);
  [DllImport("shcore.dll")] public static extern int SetProcessDpiAwareness(int v);
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  public static void Aware() { try { SetProcessDpiAwareness(2); } catch {} }
  public static bool IsForeground(long h) { return GetForegroundWindow() == new IntPtr(h); }
  // Who is in front of the VM window, or "" when the whole rect belongs to it. Sampled on a 7x7
  // grid inset from the edges (a rounded corner belongs to nobody).
  public static string Occluder(long hwnd, int left, int top, int right, int bottom) {
    for (int ix = 1; ix < 8; ix++)
      for (int iy = 1; iy < 8; iy++) {
        int x = left + (right - left) * ix / 8;
        int y = top + (bottom - top) * iy / 8;
        var h = WindowFromPoint(new POINT { X = x, Y = y });
        var root = h == IntPtr.Zero ? IntPtr.Zero : GetAncestor(h, 2);
        if (root == new IntPtr(hwnd)) continue;
        var t = new System.Text.StringBuilder(256);
        var c = new System.Text.StringBuilder(256);
        if (root != IntPtr.Zero) { GetWindowText(root, t, t.Capacity); GetClassName(root, c, c.Capacity); }
        string title = t.Length > 0 ? t.ToString() : "(untitled)";
        string cls = c.Length > 0 ? c.ToString() : "(no class)";
        return title + " [" + cls + "] at " + x + "," + y;
      }
    return "";
  }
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
  if ($Focus -and -not $NoFocus) {
    if (-not [VmCapture]::Focus($hwnd)) {
      Note "could not raise pid $($proc.Id) to the foreground (SetForegroundWindow returned false)"
    }
  }
  $focused = [VmCapture]::IsForeground($hwnd)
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
      $cover = [VmCapture]::Occluder($hwnd, $left, $top, $right, $bottom)
      if ($cover) {
        Note "window occluded: $cover is in front of pid $($proc.Id); not writing $Out (clear it or pass -Focus to raise the QEMU window first)"
        exit 1
      }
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
  # -ResizeWidth alone keeps the captured rect's aspect. The window is the VDD panel (2420x1668,
  # 1.451) and the guest is pinned to 1920x1080 (16:9), so QEMU fills the window by stretching:
  # -ResizeWidth 1920 -ResizeHeight 1080 reverses that on both axes and gives the guest pixels.
  $w = $ResizeWidth
  $h = if ($ResizeHeight -gt 0) { $ResizeHeight } else { [int]([math]::Round($src.Height * $ResizeWidth / $src.Width)) }
  $dst = New-Object System.Drawing.Bitmap $w, $h
  $g = [System.Drawing.Graphics]::FromImage($dst)
  $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
  $g.DrawImage($src, 0, 0, $w, $h)
  $g.Dispose(); $src.Dispose()
  $suffix = if ($ResizeHeight -gt 0) { "$ResizeWidth" + "x$ResizeHeight" } else { "$ResizeWidth" }
  $scaled = [System.IO.Path]::ChangeExtension($Out, $null).TrimEnd('.') + "-$suffix.png"
  $dst.Save($scaled, [System.Drawing.Imaging.ImageFormat]::Png)
  $dst.Dispose()
  Write-Output $scaled
}
Write-Output $Out
