param(
  [string]$Out = "$env:TEMP\vdd.png",
  [int]$ResizeWidth = 0
)
# Capture the VM's dedicated display (the "VDD by MTT" monitor, physical rect
# 710,2160 2420x1668). Runs DPI-aware so CopyFromScreen speaks physical pixels;
# QEMU's GTK is only system-DPI aware, so the guest framebuffer (1817x1251) is
# stretched 4/3 onto this panel - pass -ResizeWidth 1817 to get it back.
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @"
using System;
using System.Drawing;
using System.Runtime.InteropServices;
public static class VddCapture {
  [DllImport("shcore.dll")] public static extern int SetProcessDpiAwareness(int v);
  public static void Aware() { try { SetProcessDpiAwareness(2); } catch {} }
  public static void Shot(int x, int y, int w, int h, string path) {
    using (var bmp = new Bitmap(w, h)) {
      using (var g = Graphics.FromImage(bmp)) g.CopyFromScreen(x, y, 0, 0, new Size(w, h));
      bmp.Save(path, System.Drawing.Imaging.ImageFormat.Png);
    }
  }
}
"@ -ReferencedAssemblies System.Drawing
[VddCapture]::Aware()
[VddCapture]::Shot(710, 2160, 2420, 1668, $Out)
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
