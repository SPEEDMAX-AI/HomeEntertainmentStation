# Win32 helpers for driving `hes-shell` on Windows (dot-sourced by drive.ps1).
#
# Everything that needs P/Invoke lives here: DPI-aware window lookup, key
# injection addressed to one window handle, and capturing that window's own
# pixels. Nothing here knows about the hub or the shell's env - drive.ps1 owns
# that.
#
# Windows PowerShell 5.1 is the target shell, so the embedded C# sticks to C# 5.

if ('HesWinUi' -as [type]) { return }

$HesWinUiSource = @'
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public static class HesWinUi
{
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }

    [StructLayout(LayoutKind.Sequential)]
    struct MONITORINFO { public int cbSize; public RECT rcMonitor; public RECT rcWork; public uint dwFlags; }

    [StructLayout(LayoutKind.Sequential)]
    struct POINT { public int X; public int Y; }

    [StructLayout(LayoutKind.Sequential)]
    struct KEYBDINPUT { public ushort wVk; public ushort wScan; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }

    [StructLayout(LayoutKind.Sequential)]
    struct MOUSEINPUT { public int dx; public int dy; public uint mouseData; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }

    [StructLayout(LayoutKind.Explicit)]
    struct INPUTUNION { [FieldOffset(0)] public KEYBDINPUT ki; [FieldOffset(0)] public MOUSEINPUT mi; }

    [StructLayout(LayoutKind.Sequential)]
    struct INPUT { public uint type; public INPUTUNION u; }

    delegate bool EnumWindowsProc(IntPtr hwnd, IntPtr lParam);

    [DllImport("user32.dll")] static extern bool EnumWindows(EnumWindowsProc cb, IntPtr lParam);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool IsWindow(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr hwnd);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr hwnd, StringBuilder sb, int max);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr hwnd, StringBuilder sb, int max);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr hwnd, int cmd);
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool BringWindowToTop(IntPtr hwnd);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool AttachThreadInput(uint idAttach, uint idAttachTo, bool attach);
    [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(POINT pt);
    [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr hwnd, uint flags);
    [DllImport("user32.dll", SetLastError = true)] static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
    [DllImport("user32.dll")] static extern uint MapVirtualKeyW(uint code, uint mapType);
    [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll", SetLastError = true)] static extern uint SendInput(uint count, INPUT[] inputs, int size);
    [DllImport("user32.dll")] static extern IntPtr MonitorFromWindow(IntPtr hwnd, uint flags);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool GetMonitorInfoW(IntPtr monitor, ref MONITORINFO info);
    [DllImport("user32.dll")] static extern bool AdjustWindowRectEx(ref RECT rect, uint style, bool menu, uint exStyle);
    [DllImport("user32.dll")] static extern int GetWindowLongW(IntPtr hwnd, int index);
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);

    const uint WM_KEYDOWN = 0x0100;
    const uint WM_KEYUP = 0x0101;
    const int SW_RESTORE = 9;
    const int SW_SHOW = 5;
    const uint GA_ROOT = 2;

    static string ClassOf(IntPtr hwnd) {
        StringBuilder sb = new StringBuilder(256);
        GetClassNameW(hwnd, sb, sb.Capacity);
        return sb.ToString();
    }

    static string TitleOf(IntPtr hwnd) {
        StringBuilder sb = new StringBuilder(512);
        GetWindowTextW(hwnd, sb, sb.Capacity);
        return sb.ToString();
    }

    /// Physical pixels, not virtualised ones: a DPI-unaware caller gets a scaled
    /// GetWindowRect and captures a cropped corner of the window instead.
    public static void Init() {
        try { SetProcessDpiAwarenessContext(new IntPtr(-4)); } catch { }
    }

    /// The top-level window of `pid` that looks like the app window: visible,
    /// with a title, and either the wanted title or the given window class.
    public static IntPtr FindWindow(uint pid, string wantedTitle, string wantedClass) {
        IntPtr best = IntPtr.Zero;
        int bestScore = -1;
        EnumWindows(delegate(IntPtr hwnd, IntPtr lParam) {
            uint owner;
            GetWindowThreadProcessId(hwnd, out owner);
            if (owner != pid) return true;
            if (!IsWindowVisible(hwnd)) return true;
            string title = TitleOf(hwnd);
            string cls = ClassOf(hwnd);
            int score = 0;
            if (wantedTitle.Length > 0 && title == wantedTitle) score += 4;
            else if (title.Length > 0) score += 1;
            if (wantedClass.Length > 0 && cls == wantedClass) score += 2;
            RECT r;
            if (GetWindowRect(hwnd, out r) && (r.Right - r.Left) > 100 && (r.Bottom - r.Top) > 100) score += 1;
            if (score > bestScore && score > 0) { bestScore = score; best = hwnd; }
            return true;
        }, IntPtr.Zero);
        return best;
    }

    public static string Describe(IntPtr hwnd) {
        if (hwnd == IntPtr.Zero || !IsWindow(hwnd)) return "<gone>";
        RECT r;
        GetWindowRect(hwnd, out r);
        RECT c;
        GetClientRect(hwnd, out c);
        return string.Format(
            "class={0} title=\"{1}\" rect=({2},{3}) {4}x{5} client={6}x{7} iconic={8} visible={9} fg={10}",
            ClassOf(hwnd), TitleOf(hwnd), r.Left, r.Top, r.Right - r.Left, r.Bottom - r.Top,
            c.Right, c.Bottom, IsIconic(hwnd), IsWindowVisible(hwnd), GetForegroundWindow() == hwnd);
    }

    /// A window launched from a hidden console comes up minimised; the capture and
    /// every geometry read below need it on screen.
    public static bool EnsureShown(IntPtr hwnd) {
        if (IsIconic(hwnd)) {
            ShowWindow(hwnd, SW_RESTORE);
        } else {
            ShowWindow(hwnd, SW_SHOW);
        }
        for (int i = 0; i < 40 && IsIconic(hwnd); i++) Thread.Sleep(50);
        return !IsIconic(hwnd);
    }

    /// Brings the window to the foreground (thread-input dance: a background
    /// process is not allowed to steal the foreground directly).
    public static bool Activate(IntPtr hwnd) {
        uint pid;
        uint target = GetWindowThreadProcessId(hwnd, out pid);
        uint me = GetCurrentThreadId();
        AttachThreadInput(me, target, true);
        try {
            BringWindowToTop(hwnd);
            SetForegroundWindow(hwnd);
        } finally {
            AttachThreadInput(me, target, false);
        }
        for (int i = 0; i < 20 && GetForegroundWindow() != hwnd; i++) Thread.Sleep(50);
        return GetForegroundWindow() == hwnd;
    }

    static long KeyLParam(int vk, bool extended, bool up) {
        uint scan = MapVirtualKeyW((uint)vk, 0);
        long lp = 1L | ((long)(scan & 0xFF) << 16);
        if (extended) lp |= 1L << 24;
        if (up) lp |= (1L << 30) | (1L << 31);
        return lp;
    }

    /// Key event addressed to one window handle: independent of which window is
    /// in the foreground, so an occluding window cannot swallow the sequence.
    /// The shell reads WM_KEYDOWN/WM_KEYUP exactly as it reads the real thing.
    public static void PostKey(IntPtr hwnd, int vk, bool extended, int holdMs) {
        PostMessageW(hwnd, WM_KEYDOWN, new IntPtr(vk), new IntPtr(KeyLParam(vk, extended, false)));
        if (holdMs > 0) Thread.Sleep(holdMs);
        PostMessageW(hwnd, WM_KEYUP, new IntPtr(vk), new IntPtr(KeyLParam(vk, extended, true)));
    }

    /// Real input through the OS queue. Needs the window in the foreground *and*
    /// an interactive desktop that lets this process inject input; returns the
    /// Win32 failure instead of pretending it worked.
    public static string SendKey(IntPtr hwnd, int vk, bool extended, int holdMs) {
        if (!Activate(hwnd)) return "window did not come to the foreground";
        INPUT[] down = new INPUT[1];
        down[0].type = 1;
        down[0].u.ki.wVk = (ushort)vk;
        down[0].u.ki.wScan = (ushort)(MapVirtualKeyW((uint)vk, 0) & 0xFF);
        down[0].u.ki.dwFlags = extended ? 1u : 0u;
        INPUT[] up = new INPUT[1];
        up[0].type = 1;
        up[0].u.ki.wVk = (ushort)vk;
        up[0].u.ki.wScan = down[0].u.ki.wScan;
        up[0].u.ki.dwFlags = (extended ? 1u : 0u) | 2u;
        int size = Marshal.SizeOf(typeof(INPUT));
        uint sent = SendInput(1, down, size);
        if (sent != 1) return "SendInput refused the key-down (error " + Marshal.GetLastWin32Error() + ") - the desktop may be non-interactive or at a higher integrity level";
        if (holdMs > 0) Thread.Sleep(holdMs);
        sent = SendInput(1, up, size);
        if (sent != 1) return "SendInput refused the key-up (error " + Marshal.GetLastWin32Error() + ")";
        return null;
    }

    /// The window that owns the middle of `hwnd`, i.e. what would pollute a
    /// screen copy. `hwnd` itself when nothing covers it.
    public static string TopWindowAtCentre(IntPtr hwnd) {
        RECT r;
        GetWindowRect(hwnd, out r);
        POINT p;
        p.X = (r.Left + r.Right) / 2;
        p.Y = (r.Top + r.Bottom) / 2;
        IntPtr hit = WindowFromPoint(p);
        if (hit == IntPtr.Zero) return "<none>";
        IntPtr root = GetAncestor(hit, GA_ROOT);
        if (root == hwnd) return "<self>";
        uint pid;
        GetWindowThreadProcessId(root, out pid);
        return "pid=" + pid + " class=" + ClassOf(root) + " title=\"" + TitleOf(root) + "\"";
    }

    static bool MostlyBlack(Bitmap bmp) {
        long seen = 0;
        long lit = 0;
        for (int y = 0; y < bmp.Height; y += 7) {
            for (int x = 0; x < bmp.Width; x += 7) {
                Color c = bmp.GetPixel(x, y);
                seen++;
                if (c.R != 0 || c.G != 0 || c.B != 0) lit++;
            }
        }
        return seen > 0 && lit * 100 < seen;
    }

    /// The monitor the window sits on, as `monitor WxH work WxH` in physical px.
    public static string MonitorInfo(IntPtr hwnd) {
        MONITORINFO mi = new MONITORINFO();
        mi.cbSize = Marshal.SizeOf(typeof(MONITORINFO));
        IntPtr mon = MonitorFromWindow(hwnd, 2);
        if (!GetMonitorInfoW(mon, ref mi)) return "<unknown>";
        return string.Format(
            "monitor {0}x{1} work {2}x{3} at ({4},{5})",
            mi.rcMonitor.Right - mi.rcMonitor.Left, mi.rcMonitor.Bottom - mi.rcMonitor.Top,
            mi.rcWork.Right - mi.rcWork.Left, mi.rcWork.Bottom - mi.rcWork.Top,
            mi.rcWork.Left, mi.rcWork.Top);
    }

    /// `left/top/right/bottom` pixels of the window hanging off its monitor, or
    /// "" when it is fully on screen. A 1600x900 logical window is 2400x1350
    /// physical at 150% scaling: larger than a 2560x1440 desktop, so it spills.
    public static string Overhang(IntPtr hwnd) {
        RECT r;
        if (!GetWindowRect(hwnd, out r)) return "";
        MONITORINFO mi = new MONITORINFO();
        mi.cbSize = Marshal.SizeOf(typeof(MONITORINFO));
        if (!GetMonitorInfoW(MonitorFromWindow(hwnd, 2), ref mi)) return "";
        int left = Math.Max(0, mi.rcMonitor.Left - r.Left);
        int top = Math.Max(0, mi.rcMonitor.Top - r.Top);
        int right = Math.Max(0, r.Right - mi.rcMonitor.Right);
        int bottom = Math.Max(0, r.Bottom - mi.rcMonitor.Bottom);
        if (left + top + right + bottom == 0) return "";
        return string.Format("{0}/{1}/{2}/{3}", left, top, right, bottom);
    }

    /// Resizes the window so its client area is `clientW`x`clientH` physical
    /// pixels and centres it in the monitor's work area. The shell derives its
    /// ui scale from the viewport height, so a smaller window keeps the same
    /// 1920x1080 design canvas at a smaller pixel size instead of spilling.
    public static string FitWindow(IntPtr hwnd, int clientW, int clientH) {
        RECT want;
        want.Left = 0;
        want.Top = 0;
        want.Right = clientW;
        want.Bottom = clientH;
        uint style = (uint)GetWindowLongW(hwnd, -16);
        uint exStyle = (uint)GetWindowLongW(hwnd, -20);
        AdjustWindowRectEx(ref want, style, false, exStyle);
        int w = want.Right - want.Left;
        int h = want.Bottom - want.Top;
        int x = 0;
        int y = 0;
        MONITORINFO mi = new MONITORINFO();
        mi.cbSize = Marshal.SizeOf(typeof(MONITORINFO));
        if (GetMonitorInfoW(MonitorFromWindow(hwnd, 2), ref mi)) {
            int workW = mi.rcWork.Right - mi.rcWork.Left;
            int workH = mi.rcWork.Bottom - mi.rcWork.Top;
            x = mi.rcWork.Left + Math.Max(0, (workW - w) / 2);
            y = mi.rcWork.Top + Math.Max(0, (workH - h) / 2);
        }
        // SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED
        SetWindowPos(hwnd, IntPtr.Zero, x, y, w, h, 0x0004 | 0x0010 | 0x0020);
        Thread.Sleep(400);
        RECT got;
        GetClientRect(hwnd, out got);
        return string.Format("client now {0}x{1}", got.Right - got.Left, got.Bottom - got.Top);
    }

    /// Captures `hwnd`'s own pixels into `path`.
    ///
    /// PrintWindow(PW_RENDERFULLCONTENT) asks the window to draw itself, so what
    /// is in front of it on the desktop is irrelevant. Only when that comes back
    /// empty does this fall back to copying the screen: and then it refuses to
    /// return a polluted image - a window covering ours is reported as an error.
    public static string Capture(IntPtr hwnd, string path, bool allowScreenFallback) {
        RectCheck(hwnd);
        RECT r;
        GetWindowRect(hwnd, out r);
        int w = r.Right - r.Left;
        int h = r.Bottom - r.Top;
        Bitmap bmp = new Bitmap(w, h, PixelFormat.Format32bppArgb);
        bool ok = false;
        using (Graphics g = Graphics.FromImage(bmp)) {
            IntPtr hdc = g.GetHdc();
            ok = PrintWindow(hwnd, hdc, 2);
            g.ReleaseHdc(hdc);
        }
        if (ok && !MostlyBlack(bmp)) {
            bmp.Save(path, ImageFormat.Png);
            bmp.Dispose();
            return "printwindow " + w + "x" + h;
        }
        bmp.Dispose();
        if (!allowScreenFallback) {
            throw new Exception("PrintWindow returned an empty image (" + w + "x" + h + ")");
        }
        EnsureShown(hwnd);
        Activate(hwnd);
        Thread.Sleep(200);
        string cover = TopWindowAtCentre(hwnd);
        if (cover != "<self>") {
            throw new Exception("PrintWindow came back empty and the screen fallback would capture " + cover + " instead - close or move the window covering mine");
        }
        GetWindowRect(hwnd, out r);
        w = r.Right - r.Left;
        h = r.Bottom - r.Top;
        using (Bitmap screen = new Bitmap(w, h, PixelFormat.Format32bppArgb)) {
            using (Graphics g = Graphics.FromImage(screen)) {
                g.CopyFromScreen(r.Left, r.Top, 0, 0, new Size(w, h), CopyPixelOperation.SourceCopy);
            }
            screen.Save(path, ImageFormat.Png);
        }
        return "screen-copy " + w + "x" + h;
    }

    static void RectCheck(IntPtr hwnd) {
        if (hwnd == IntPtr.Zero || !IsWindow(hwnd)) throw new Exception("no shell window");
        if (IsIconic(hwnd)) throw new Exception("the shell window is minimised");
    }
}
'@

Add-Type -TypeDefinition $HesWinUiSource -ReferencedAssemblies System.Drawing -ErrorAction Stop
[HesWinUi]::Init()
