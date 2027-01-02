<#
.SYNOPSIS
Makes a tiny local movie library for `drive.ps1 -MediaDir`: N `Title (Year)`
folder / `Title (Year).mp4` / `poster.png` triplets, which is the layout the hub's
`folder` connector reads.

.DESCRIPTION
The posters are drawn with System.Drawing and the `.mp4` files are small stubs -
the folder connector indexes by name and file fingerprint, so this is enough for
home rows, the poster wall, the detail page and focus walks. Nothing here tries
to play: on Windows the hub's playback executor is a stub anyway (see
`docs/desktop/windows-shell.md`).

.EXAMPLE
new-fixtures.ps1 -Dir "$env:TEMP\hes-shell-win\media"
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Dir,
    [switch]$Force
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$Titles = @(
    'Amber Lantern (2001)',
    'Blue Harbour (2002)',
    'Copper Sky (2003)',
    'Delta Rain (2004)',
    'Ember Field (2005)',
    'Frost Line (2006)',
    'Glass Tides (2007)',
    'Hollow Pine (2008)'
)

$PosterSource = @'
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;

public static class HesFixturePoster {
    public static void Draw(string path, string title, int hue) {
        using (Bitmap bmp = new Bitmap(300, 450, PixelFormat.Format32bppArgb))
        using (Graphics g = Graphics.FromImage(bmp)) {
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.Clear(Color.FromArgb(24 + (hue * 21) % 90, 28 + (hue * 7) % 40, 36 + hue * 23 % 120));
            using (Brush b = new LinearGradientBrush(new Rectangle(0, 0, 300, 450),
                       Color.FromArgb(180, 40 + hue * 17 % 200, 60 + hue * 11 % 160, 120),
                       Color.FromArgb(230, 20, 22, 28), 90f)) {
                g.FillRectangle(b, 0, 0, 300, 450);
            }
            using (Pen p = new Pen(Color.FromArgb(90, 255, 255, 255), 2f)) {
                g.DrawRectangle(p, 14, 14, 272, 422);
            }
            using (Font f = new Font("Segoe UI", 18, FontStyle.Bold, GraphicsUnit.Pixel))
            using (Brush ink = new SolidBrush(Color.FromArgb(240, 245, 245, 250))) {
                StringFormat fmt = new StringFormat();
                fmt.Alignment = StringAlignment.Center;
                fmt.LineAlignment = StringAlignment.Center;
                g.DrawString(title, f, ink, new RectangleF(20, 180, 260, 120), fmt);
            }
            bmp.Save(path, ImageFormat.Png);
        }
    }
}
'@

Add-Type -TypeDefinition $PosterSource -ReferencedAssemblies System.Drawing -ErrorAction Stop

$index = 0
foreach ($title in $Titles) {
    $index++
    $folder = Join-Path (Join-Path $Dir 'movies') $title
    New-Item -ItemType Directory -Force -Path $folder | Out-Null
    $video = Join-Path $folder "$title.mp4"
    if ($Force -or -not (Test-Path -LiteralPath $video)) {
        # A stub, not a real film: enough bytes for the connector's fingerprint
        # (head + tail of 64 KiB) and an .mp4 name.
        $bytes = New-Object byte[] 4096
        $bytes[0] = 0x00; $bytes[1] = 0x00; $bytes[2] = 0x00; $bytes[3] = 0x18
        $bytes[4] = 0x66; $bytes[5] = 0x74; $bytes[6] = 0x79; $bytes[7] = 0x70
        [System.IO.File]::WriteAllBytes($video, $bytes)
    }
    $poster = Join-Path $folder 'poster.png'
    if ($Force -or -not (Test-Path -LiteralPath $poster)) {
        [HesFixturePoster]::Draw($poster, $title, $index)
    }
}

Write-Host "[fixtures] $($Titles.Count) movies under $(Join-Path $Dir 'movies')"
