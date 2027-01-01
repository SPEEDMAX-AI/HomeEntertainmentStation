# Arch VM 实验台（Linux 侧开发环境）

Windows 宿主上用 QEMU 跑一台 Arch Linux 虚拟机，里面直接开机进 Relay TV 的 GPUI 界面（没有桌面），
窗口全屏放在宿主一块专用的虚拟显示器上。手柄从宿主桥进去，锁屏用宿主/系统账号的 PAM 密码。

## 目录

| 路径 | 跑在哪 | 作用 |
| --- | --- | --- |
| `apps/desktop/vm/host/run-vm.ps1` | Windows | 启动 QEMU（`virtio-vga-gl` + GTK、whpx、ssh 2222 端口转发），`-Gui` 时自动调用下一行脚本 |
| `apps/desktop/vm/host/move-vm-display.ps1` | Windows | 把 QEMU 窗口搬到专用虚拟显示器（`VDD by MTT`），去边框全屏，并向左外扩 1px 抵消窗口隐形边 |
| `apps/desktop/vm/host/capture-vdd.ps1` | Windows | DPI-aware 截那块屏（2420×1668）；`-ResizeWidth 1817` 去掉 DWM 的 4/3 上采样，得到 guest 帧缓冲尺寸 |
| `apps/desktop/vm/host/install-host.ps1` | Windows | 把上面几个脚本复制到放 qcow2 的目录（`C:\Users\xjttt\vms\arch`），那边是实际运行副本 |
| `apps/desktop/vm/host/ssh.sh` | Windows (Git Bash) | `ssh -p 2222 arch@127.0.0.1` 小包装，带免 known_hosts 选项 |
| `apps/desktop/vm/guest/start-tvui.sh` | Arch | kiosk 会话入口：`kwin_wayland --xwayland --no-lockscreen --exit-with-session=~/tvui-session.sh` |
| `apps/desktop/vm/guest/tvui-session.sh` | Arch | 等 KWin 的 Xwayland socket，跑 GPUI（退出就重启；自己的 kwin 没了就退出） |
| `apps/desktop/vm/guest/tvui.desktop` | Arch | `/usr/share/wayland-sessions/tvui.desktop`，SDDM 选择/自动登录的会话 |
| `apps/desktop/vm/guest/10-autologin.conf` | Arch | `/etc/sddm.conf.d/10-autologin.conf`：`Session=tvui` 自动登录，不进 Plasma |
| `apps/desktop/vm/guest/20-theme.conf` | Arch | `/etc/sddm.conf.d/20-theme.conf`：`Current=relay-tv`，启用下面那套 SDDM 主题 |
| `apps/desktop/vm/guest/sddm-theme-relay-tv/` | Arch | `/usr/share/sddm/themes/relay-tv`：SDDM 登录屏，和 GPUI 锁屏用同一套设计网格和同两个字体/背景资源（`Main.qml` 是 `lock_screen` 的移植） |
| `apps/desktop/vm/guest/pam-relay-tv-lock` | Arch | `/etc/pam.d/relay-tv-lock`：锁屏的 PAM 服务，`include system-login`（和 SDDM 登录同链） |
| `apps/desktop/vm/guest/ydo.sh` | Arch | 用 ydotool 发一个按键（测试用，需要 sudo 启动 ydotoold） |
| `apps/desktop/vm/guest/start-gtv-emulator.sh` | Arch | 手动启动 Android TV 模拟器（kiosk 下当普通 KWin 窗口开，会在 GPUI 上层）|
| `apps/desktop/vm/guest/install-guest.sh` | Arch | 把上面这些 + 依赖包 + `tvui-lock-auth` 二进制装进一台新的 guest（幂等） |
| `apps/desktop/vm/guest/archive/` | Arch | 当时一次性调试脚本的存档（不安装，见里面的 README） |
| `apps/desktop/scripts/vm-pad-bridge.ps1` | Windows | 轮询 XInput，把状态行通过 SSH 隧道送进 guest |
| `apps/desktop/scripts/vm-pad-bridge-guest.py` | Arch | 把状态行写到 uinput 虚拟手柄（`~/pad-bridge.py`），gilrs 认成 Xbox 360 手柄 |
| `apps/desktop/scripts/tvui-lock-auth.c` | Arch | PAM 认证 helper（`/usr/local/libexec/tvui-lock-auth`，setuid root） |

宿主的 qcow2、`vms/arch/` 里的运行副本、screenshots 不在仓库里。

## 接线

```
Windows 宿主                                  Arch guest
─────────────────────────────────────────────────────────────────
run-vm.ps1 -Gui                                SDDM autologin (session=tvui)
  └ QEMU virtio-vga-gl + GTK                      └ kwin_wayland --xwayland --no-lockscreen
      └ 窗口被挪到 VDD 虚拟屏 (2420×1668)             └ tvui-session.sh → relay-tv-gpui (自己 fullscreen)
           物理像素经过 DWM 4/3 → guest 1817×1251

xinput（Xbox 手柄）                            gilrs 读 /dev/input
  └ apps/desktop/scripts/vm-pad-bridge.ps1 ⇄ ssh 2222 ⇄ ~/pad-bridge.py（uinput 虚拟手柄）

锁屏（GPUI 覆盖层）                              /usr/local/libexec/tvui-lock-auth
  └ 后台线程：stdin “用户名\n密码\n” ──────────→ PAM service relay-tv-lock (system-login)
     退出码 0 解锁 / 1 密码错 / 3 faillock 锁定 / 2 内部错误

会话之外（SDDM）                                /usr/share/sddm/themes/relay-tv/Main.qml
  └ sddm-greeter-qt6（Qt Quick）                同一套视觉的登录屏，sddm.login() 走 PAM
     登进去就当 tvui 会话 -> kiosk + GPUI
```

## 常用命令

```powershell
# 启动 VM（自动全屏到专用屏）
C:\Users\xjttt\vms\arch\run-vm.ps1 -Gui

# 截图（-ResizeWidth 1817 得到 guest 实际分辨率）
C:\Users\xjttt\vms\arch\capture-vdd.ps1 -Out C:\temp\shot.png -ResizeWidth 1817

# 手柄桥（每次开机后跑一次；需要 VM 已 ssh 可用）
powershell -ExecutionPolicy Bypass -File apps\desktop\scripts\vm-pad-bridge.ps1
```

```bash
# 同步 GPUI 并重启 kiosk 会话
scp -P 2222 apps/desktop/gpui/src/main.rs arch@127.0.0.1:~/gpui/src/main.rs
ssh -p 2222 arch@127.0.0.1 'cd ~/gpui && cargo build --release && sudo systemctl restart sddm'

# 刷新 IPTV 订阅/EPG
ssh -p 2222 arch@127.0.0.1 '~/gpui/target/release/iptv-refresh "$HOME/.local/share/Relay TV/iptv.db"'

# 发个按键（ydotoold 需要 sudo；键码是 Linux input keycode，E=18）
ssh -p 2222 arch@127.0.0.1 '~/ydo.sh 18'

# 立即锁屏（GPUI 的 SIGUSR1 handler）
ssh -p 2222 arch@127.0.0.1 'kill -USR1 $(pgrep -x relay-tv-gpui)'

# 手动开 Android TV 模拟器（kiosk 里会当普通窗口盖在 GPUI 上面，需要时跑）
ssh -p 2222 arch@127.0.0.1 '~/start-gtv-emulator.sh'
```

## 坑和限制

- **分辨率 1817×1251 而不是 2420×1668**：QEMU 的 GTK 只到 system DPI aware（按主屏 150%），
  在 200% 缩放的虚拟屏上按 1.5× 渲染、再被 DWM 拉 4/3。`GDK_SCALE=2` 会变 908×626，
  AppCompat 的 `PERMONITORV2` 被 QEMU 的 manifest 盖掉，都不行。要真 1:1 得把虚拟屏缩放改成 150%。
- **屏幕全黑的“熄屏”是 GPUI 自己画的**：这台 VM 的 `/sys/class/drm/*/dpms` 只读，
  `kscreen-doctor` 没 dpms 选项，没有 PowerDevil，KWin 也不暴露 dpms。
- **`loginctl lock-session` 没用**：kiosk 从 `--no-lockscreen` 起步，总线上没有
  `org.freedesktop.ScreenSaver`；锁屏靠 GPUI 自己（空闲计时 / `Ctrl+L` / `SIGUSR1`）。
- **没有硬件 Vulkan**：virtio-gpu/virgl 只给 GL，GPUI 的 wgpu 跑在 llvmpipe（`vulkan-swrast`）上，
  所以 CPU 占用高、不适合拿来做性能结论。
- **QEMU 不转发手柄**：只转发键鼠，所以要 `apps/desktop/scripts/vm-pad-bridge.*` 那条桥。
- **SDDM 只在会话结束后露出**：`systemctl restart sddm` 会短暂看到它的登录框（就是下面说的 relay-tv 主题；autologin 随后自己进去）。
- **SDDM 登录屏和 GPUI 锁屏长得一样，但一个会话内一个会话外**：GPUI 锁屏（会话内，
  `--no-lockscreen` 关了 KDE 那套）走 `tvui-lock-auth` 验当前账号；SDDM 主题（会话外，正常开机
  看不到）走 `sddm.login()` 的 PAM，登进去就回到 kiosk。要手动看 SDDM 主题：
  `sudo pkill -x kwin_wayland`（杀掉 kiosk 会话 → greeter 出来），看完用 `sudo systemctl restart sddm`
  让 autologin 回到 kiosk。
- **SDDM 主题的 metadata 必须在 `[SddmGreeterTheme]` 组里写 `QtVersion=6`**：sddm 就是靠这个
  字段挑 `/usr/bin/sddm-greeter-qt6`；写错组（比如 `[Desktop Entry]`）它会去起 /usr/bin/sddm-greeter
  （Qt5 版），而 Arch 这套没装 Qt5 运行时 → 日志里 `Auth: sddm-helper exited with 127`，界面黑屏。
- **QML 的 `Text.lineHeight` 默认是倍数**：想和 GPUI 的 `line_height`（像素）对齐必须把
  `lineHeightMode` 设成 `Text.FixedHeight`，否则 130 会被当成 130 倍行高（时间那一行会被拉到三万多像素高，整个内容被挤出屏幕）。
- SFTP/scp 传文件用 `-P 2222`；`known_hosts` 在宿主上可能写不进去，带上
  `-o UserKnownHostsFile=/dev/null -o StrictHostKeyChecking=no`。
- **回到 Plasma**：把 `/etc/sddm.conf.d/10-autologin.conf` 的 `Session=tvui` 改回 `plasma`，再 `systemctl restart sddm`。
