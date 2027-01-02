# Arch VM 实验台（Linux 侧开发环境）

Windows 宿主上用 QEMU 跑一台 Arch Linux 虚拟机，里面直接开机进 Relay TV 的 GPUI 界面（没有桌面），
窗口全屏放在宿主一块专用的虚拟显示器上。手柄从宿主桥进去，锁屏用宿主/系统账号的 PAM 密码。

## 目录

| 路径 | 跑在哪 | 作用 |
| --- | --- | --- |
| `apps/desktop/vm/host/run-vm.ps1` | Windows | 启动 QEMU：按 `-Name` 选一台 VM（`vm-qa` ssh 2222、`vm-dev` ssh 2223），每个名字一个 qcow2 overlay、backing file 是同一个 golden；`-Reset` 删掉 overlay 回出厂；`-Gui` 时自动调用下一行脚本 |
| `apps/desktop/vm/host/move-vm-display.ps1` | Windows | 把 QEMU 窗口搬到专用虚拟显示器（`VDD by MTT`），去边框全屏，并向左外扩 1px 抵消窗口隐形边 |
| `apps/desktop/vm/host/capture-vdd.ps1` | Windows | DPI-aware 截图：**按 QEMU 窗口自己的 rect 取**，取不到才退回副屏（VDD）/主屏；`-ResizeWidth 1920 -ResizeHeight 1080` 把 2420×1668 的窗口缩回 1920×1080 的 guest 帧（QEMU 把 16:9 的帧缓冲拉伸铺满 1.451 的窗口）。**默认不动宿主焦点**（只有传 `-Focus` 才把窗口提到前台），窗口被挡住时拒绝出图并点名遮挡者 |
| `apps/desktop/vm/host/install-host.ps1` | Windows | 把上面几个脚本复制到放 qcow2 的目录（`C:\Users\xjttt\vms\arch`），那边是实际运行副本 |
| `apps/desktop/vm/host/ssh.sh` | Windows (Git Bash) | `ssh -p 2222 arch@127.0.0.1` 小包装，带免 known_hosts 选项 |
| `apps/desktop/vm/guest/start-tvui.sh` | Arch | kiosk 会话入口：`kwin_wayland --xwayland --no-lockscreen --exit-with-session=~/tvui-session.sh` |
| `apps/desktop/vm/guest/tvui-session.sh` | Arch | 等 KWin 的 Xwayland socket，把输出钉成 1920×1080（`kscreen-doctor`，见“坑和限制”第一条），然后 `systemctl --user restart hes-shell.service` 拉起壳（壳是 systemd user unit：退出自己重启、日志进 journal；自己的 kwin 没了就退出）；`RELAY_LOCK_ON_START=1` 让每次开机从登录屏/锁屏开始。**开机不起** focus 监视、`steam -silent`、Android TV（要就手动，见下） |
| `apps/desktop/vm/guest/tvui.desktop` | Arch | `/usr/share/wayland-sessions/tvui.desktop`，SDDM 选择/自动登录的会话 |
| `apps/desktop/vm/guest/10-autologin.conf` | Arch | `/etc/sddm.conf.d/10-autologin.conf`：`Session=tvui` 自动登录，不进 Plasma |
| `apps/desktop/vm/guest/20-theme.conf` | Arch | `/etc/sddm.conf.d/20-theme.conf`：`Current=relay-tv`，启用下面那套 SDDM 主题 |
| `apps/desktop/vm/guest/sddm-theme-relay-tv/` | Arch | `/usr/share/sddm/themes/relay-tv`：SDDM 登录屏（**只是会话起不来时的兜底**，日常登录屏是 GPUI 自己画的），和锁屏用同一套设计网格和同两个字体/背景资源（`Main.qml` 是 `lock_screen` 的移植） |
| `apps/desktop/vm/guest/pam-relay-tv-lock` | Arch | `/etc/pam.d/relay-tv-lock`：锁屏的 PAM 服务，`include system-login`（和 SDDM 登录同链） |
| `apps/desktop/vm/guest/ydo.sh` | Arch | 用 ydotool 发一个按键（测试用，需要 sudo 启动 ydotoold） |
| `apps/desktop/vm/guest/start-gtv-emulator.sh` | Arch | Android TV 模拟器：**按需起**（D15：AVD-in-VM 只在 E2E 验收窗口，开机不自动起）；窗口做成全屏再最小化，藏在壳后面；声音开着，`-gpu host`（无 GPU 的 VM 用 `RELAY_AVD_GPU=swiftshader_indirect`） |
| `apps/desktop/vm/guest/relay-tv-focus.py` | Arch | 会话监视：把当前前台窗口写到 `$XDG_RUNTIME_DIR/relay-tv-focus`（`own/class/name/pid`），并监听手柄回壳组合键（START+SELECT 按 1 秒 → 把壳激活到前台）；`return` / `present <substr>` / `state` 子命令可手动用。v0.1 起会话脚本不再自动拉起它，需要时手动跑 |
| `apps/desktop/vm/guest/install-guest.sh` | Arch | 把上面这些 + 依赖包 + `tvui-lock-auth` 二进制装进一台新的 guest（幂等） |
| `apps/desktop/vm/guest/archive/` | Arch | 当时一次性调试脚本的存档（不安装，见里面的 README） |
| `apps/desktop/scripts/vm-pad-bridge.ps1` | Windows | 轮询 XInput，把状态行通过 SSH 隧道送进 guest |
| `apps/desktop/scripts/vm-pad-bridge-guest.py` | Arch | 把状态行写到 uinput 虚拟手柄（`~/pad-bridge.py`），gilrs 认成 Xbox 360 手柄 |
| `apps/desktop/scripts/tvui-lock-auth.c` | Arch | PAM 认证 helper（`/usr/local/libexec/tvui-lock-auth`，setuid root） |

宿主的 qcow2、`vms/arch/` 里的运行副本、screenshots 不在仓库里。

## VM 池（vm-qa / vm-dev）

一台 VM 一个 overlay，backing file 是同一份 golden：
`C:\Users\xjttt\vms\arch\Arch-Linux-x86_64-basic.qcow2`（约 35 GB，**只读、不直接启动、不改它**）。
overlay 在各自目录 `C:\Users\xjttt\vms\arch\<name>\<name>.qcow2`，几十 MB 起、按需长大；
回滚到出厂就是删掉那个 overlay。

| VM | ssh | 内存 / vCPU | 归谁 | 什么时候开 |
| --- | --- | --- | --- | --- |
| `vm-qa` | 2222 | 12288 MB / 8 | QA 独占（验收窗口） | QA 窗口才开 |
| `vm-dev` | 2223 | 6144 MB / 6 | linux dev（F-42/mpv 复现、试装） | 平时开着 |

**第三台暂不建，也不预留 2224 端口**：它没有对应职责。只有 QA 窗口和 linux dev 复现真撞在同一时段、
且 headless 判据下沉（B）之后 VM 窗口仍然紧，才从同一 golden 起一台（三分钟的事），
到那时再定名字和端口（`run-vm.ps1 -Name <name> -SshPort <port>`；名字没有默认端口时会直接报错）。

```powershell
# 起（第一次会自动建 overlay）；池里的 VM 开 GTK 窗口，不占专屏、不抢宿主焦点
C:\Users\xjttt\vms\arch\run-vm.ps1 -Name vm-dev -Gui -Windowed
C:\Users\xjttt\vms\arch\run-vm.ps1 -Name vm-qa -Gui    # QA 那台照旧全屏到专用屏（VDD）

# 关（先干净关机，QEMU 随 guest 断电退出；同名 VM 还在跑时 run-vm.ps1 会报错、不会起第二份）
ssh -p 2223 arch@127.0.0.1 'sudo systemctl poweroff'

# 回滚到 golden（必须先关机；overlay 删了重建，VM 里装的东西/QA 状态全部丢掉）
C:\Users\xjttt\vms\arch\run-vm.ps1 -Name vm-dev -Reset -Gui -Windowed
```

参数：`-Name`（`vm-qa` / `vm-dev`）、`-MemoryMB` / `-Cpus` / `-SshPort`（不传按表里给）、`-Reset`
（先删 overlay）、`-Windowed`、`-NoGl`。

golden 不要直接动：要给它装东西就在一台 overlay 里装好、关机，然后 `qemu-img commit` 把那个
overlay 合回 golden（只写变化的簇，不拷 35 GB），再删掉 overlay 让各 VM 重建。

### 开机后、报「已就绪」之前：读一次状态（只读）

报「`vm-qa` 起来了、状态干净」之前先登进去读一眼，别只凭 SSH banner 和上一手的说明推断。
2027-01-02 06:43 那次就是这么漏掉一个别人留下的 `lock.json` 的：VM 起来时停在 PIN 屏上，
回报却写着「上一手交回来的干净状态」。规则 10 仍然有效——**只读，不驱动、不改配置、不发按键**：

```bash
ssh -p 2222 arch@127.0.0.1 '
  curl -s localhost:8787/v1/lock; echo
  ls -l ~/.local/share/hes/lock.json 2>&1
  curl -s localhost:8787/v1/sessions; echo
  pgrep -c mpv
  journalctl --user -u hes-hub   --no-pager | grep "hub:start" | tail -1
  journalctl --user -u hes-shell --no-pager | grep "shell:first_frame" | tail -1
'
```

把这些照实写进回报：`/v1/lock` 原样、`lock.json` 在不在（在且 `pinSet:true` 就是别人留下的 PIN，
不能说「干净」）、`sessions` 空不空、mpv 几个、两条 `commit=` 是哪个 build。实际状态和上一手
说明对不上就直接写「有别人留下的 X」，别替它圆。

宿主内存：31.1 GB 总，VM 全关时可用 ~16 GB，Docker Desktop 的 WSL 上限还是默认 16 GB
（`.wslconfig` 还不存在）。**所以现在只开 vm-dev 一台**，别同时开 vm-qa；等 `.wslconfig`
的 `memory=8GB` 批下来再谈同时开两台。实测 vm-dev（6144 MB）在宿主的 working set ~6.1 GB，
拉起后宿主可用内存 15.8 → 10.5 GB。

## 接线

```
Windows 宿主                                  Arch guest
─────────────────────────────────────────────────────────────────
run-vm.ps1 -Gui                                SDDM autologin (session=tvui)
  └ QEMU virtio-vga-gl + GTK                      └ kwin_wayland --xwayland --no-lockscreen
      └ 窗口被挪到 VDD 虚拟屏 (2420×1668)             └ tvui-session.sh → hes-shell.service（GPUI 壳，自己 fullscreen）
           200% 缩放 → guest 先 1817×1251，钉成 1920×1080        └ RELAY_LOCK_ON_START=1：开机就是 GPUI 登录屏

xinput（Xbox 手柄）                            gilrs 读 /dev/input
  └ apps/desktop/scripts/vm-pad-bridge.ps1 ⇄ ssh 2222 ⇄ ~/pad-bridge.py（uinput 虚拟手柄）

登录屏 / 锁屏（GPUI 自己画的）                  /usr/local/libexec/tvui-lock-auth
  └ 后台线程：stdin “用户名\n密码\n” ──────────→ PAM service relay-tv-lock (system-login)
     退出码 0 解锁 / 1 密码错 / 3 faillock 锁定 / 2 内部错误

会话起不来时的兜底（SDDM）                      /usr/share/sddm/themes/relay-tv/Main.qml
  └ sddm-greeter-qt6（Qt Quick）                同一套视觉的登录屏，sddm.login() 走 PAM
     登进去就当 tvui 会话 -> kiosk + GPUI

前台监视 / 回壳（relay-tv-focus.py）              /run/user/1000/relay-tv-focus
  └ 轮询 _NET_ACTIVE_WINDOW ──────→ own/class/name/pid（GPUI 轮询这个文件）
  └ 读手柄（含 Steam Input 的虚拟手柄）START+SELECT 按 1 秒 → xdotool 把 GPUI 窗口激活回前台

Steam / 游戏 / Android TV                          外部全屏 X11 窗口（Xwayland）
  └ steam -silent 常驻 → 拉游戏/大屏不再弹客户端窗口
  └ 游戏 WM_CLASS=steam_app_<appid>，大屏 = steamwebhelper "Steam Big Picture Mode"
  └ Android TV：start-gtv-emulator.sh（按需起，开机不启动）
```

## 常用命令

```powershell
# 启动 VM（自动全屏到专用屏）
C:\Users\xjttt\vms\arch\run-vm.ps1 -Gui

# 截图（-ResizeWidth 1920 -ResizeHeight 1080 得到 1920×1080 的 guest 帧；默认不抢焦点，被挡住时才加 -Focus）
C:\Users\xjttt\vms\arch\capture-vdd.ps1 -Out C:\temp\shot.png -ResizeWidth 1920 -ResizeHeight 1080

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

# 当前前台窗口 / 手动回壳 / 把一个外部窗口拉回前台
ssh -p 2222 arch@127.0.0.1 'DISPLAY=:1 python3 ~/relay-tv-focus.py state'
ssh -p 2222 arch@127.0.0.1 'DISPLAY=:1 python3 ~/relay-tv-focus.py return'
ssh -p 2222 arch@127.0.0.1 'DISPLAY=:1 python3 ~/relay-tv-focus.py present steamwebhelper'

# Steam：常驻（不弹窗口）、开大屏、按 AppID 拉游戏
ssh -p 2222 arch@127.0.0.1 'DISPLAY=:1 XDG_RUNTIME_DIR=/run/user/1000 steam -silent'
ssh -p 2222 arch@127.0.0.1 'DISPLAY=:1 XDG_RUNTIME_DIR=/run/user/1000 steam steam://open/bigpicture'
ssh -p 2222 arch@127.0.0.1 'DISPLAY=:1 XDG_RUNTIME_DIR=/run/user/1000 steam -applaunch 304430'

# 手动开 Android TV 模拟器（开机不启动；重复调用会直接退出）
ssh -p 2222 arch@127.0.0.1 '~/start-gtv-emulator.sh'
```

## 坑和限制

- **截图白屏 = 取错了矩形**：`capture-vdd.ps1` 以前把矩形写死在 VDD 副屏（`710,2160 2420×1668`），
  而 `run-vm.ps1 -Gui` 单独起时 QEMU 是全屏在**主屏**，副屏那块就是空桌面 → 白帧；反过来 VDD 分辨率变了
  也一样。现在它按 **QEMU 窗口自己的 `GetWindowRect`** 取，取不到才退回副屏、再退回主屏。
  **拍不到就看它打的那条 stderr**：`capture-vdd: rect=x,y WxH source=qemu-window pid=… focused=True`；
  取不到时会直接说哪一步没成（没有该进程 / 有进程但 `MainWindowHandle=0` / `GetWindowRect` 失败 /
  rect 小于 `-MinSize` 或在虚拟屏外），并说明退回了哪个矩形。整张图只有一个颜色时会额外
  `Write-Warning`——那就是空矩形的特征。
- **截图默认不抢宿主焦点**：修白屏时它顺手 `SetForegroundWindow` 把 QEMU 窗口提到了前台，而前台是 QEMU
  窗口时**宿主上敲的键盘会直接进 guest**（2027-01-02 01:44–01:45Z 那次「不知是谁在按壳 UI」就是这么来的：
  宿主有人对着那个窗口打字，VM 和宿主两侧都没有任何脚本在发键）。所以现在**只有传 `-Focus` 才提窗口**
  （旧调用方传的 `-NoFocus` 仍然接受，等于默认行为）。代价：`CopyFromScreen` 拍的是桌面不是单个窗口，
  窗口被挡住就会拍到挡住它的那个程序——所以出图前按 7×7 网格采样，发现前面不是 QEMU 就 `exit 1` 并
  点名遮挡者（`capture-vdd: window occluded: <标题> [<类名>] at x,y is in front of pid…`），**不写文件**；
  清掉遮挡或加 `-Focus`。`focused=False` 是正常的未提权情形。
- **guest 的屏幕被钉成 1920×1080，不是宿主 VDD 的 2420×1668**（R4 #66）：QEMU 的 GTK 只到
  system DPI aware（按主屏 150%），在 200% 缩放的虚拟屏上按 1.5× 渲染、再被 DWM 拉 4/3，
  virtio-gpu 报给 KWin 的 preferred mode 就是窗口大小 ×(150/200) = **1817×1251**
  （1.45 宽高比，比 16:9 宽 18%）。那个 2420×1668 的虚拟屏不是我们设的：它是宿主上
  EternalMonitor（iPad 副屏 App）装的 VDD，分辨率和缩放由它自己配
  （`C:\VirtualDisplayDriver\vdd_settings.xml`、`%APPDATA%\EternalMonitor\vdd-*.json`），
  它还用自己的计划任务开关这个设备（`schtasks /Run /TN "EternalMonitor VDD Enable"`）——
  **不要去改宿主那边的分辨率**，它一改只会改窗口大小（因而改宿主截图的缩放系数）。
  16:9 由 **kiosk 自己钉**：`tvui-session.sh` 在 KWin 起来后跑 `kscreen-doctor
  output.Virtual-1.mode.1920x1080@60`，KWin 会写进 `~/.config/kwinoutputconfig.json`，
  重启会话与开机都保持（`xrandr` 里 `current 1920 x 1080`）。QEMU 把这个 1920×1080 的帧缓冲
  拉伸铺满 2420×1668 的窗口，所以宿主窗口截图还是 2420×1668：
  `capture-vdd.ps1 -ResizeWidth 1920 -ResizeHeight 1080` 缩回来才是 1920×1080 的 guest 帧
  （只传 `-ResizeWidth` 会保持窗口的 1.451 宽高比，得到 1920×1323，不对）。
  临时再钉一次（不用重装）：在 VM 里 `XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-0
  kscreen-doctor output.Virtual-1.mode.1920x1080@60`，或者 `sudo systemctl restart sddm`。
- **屏幕全黑的“熄屏”是 GPUI 自己画的**：这台 VM 的 `/sys/class/drm/*/dpms` 只读，
  `kscreen-doctor` 没 dpms 选项，没有 PowerDevil，KWin 也不暴露 dpms。
- **`loginctl lock-session` 没用**：kiosk 从 `--no-lockscreen` 起步，总线上没有
  `org.freedesktop.ScreenSaver`；锁屏靠 GPUI 自己（空闲计时 / `Ctrl+L` / `SIGUSR1`）。
- **没有硬件 Vulkan**：virtio-gpu/virgl 只给 GL，GPUI 的 wgpu 跑在 llvmpipe（`vulkan-swrast`）上，
  所以 CPU 占用高、不适合拿来做性能结论。
- **QEMU 不转发手柄**：只转发键鼠，所以要 `apps/desktop/scripts/vm-pad-bridge.*` 那条桥。
- **SDDM 登录屏只是兜底，日常看不到**：开机走 autologin 直接进 kiosk 会话，登录屏是 GPUI 自己画的（`RELAY_LOCK_ON_START=1`，手柄 + 软键盘 + `tvui-lock-auth`）。只有会话根本起不来时才会看到 SDDM 的 `relay-tv` 主题登录屏（和锁屏同一套视觉）；它不是日常路径，不能用手柄。要手动看它：`sudo pkill -x kwin_wayland`，看完 `sudo systemctl restart sddm` 回 kiosk。
- **SDDM 主题的 metadata 必须在 `[SddmGreeterTheme]` 组里写 `QtVersion=6`**：sddm 就是靠这个
  字段挑 `/usr/bin/sddm-greeter-qt6`；写错组（比如 `[Desktop Entry]`）它会去起 /usr/bin/sddm-greeter
  （Qt5 版），而 Arch 这套没装 Qt5 运行时 → 日志里 `Auth: sddm-helper exited with 127`，界面黑屏。
- **QML 的 `Text.lineHeight` 默认是倍数**：想和 GPUI 的 `line_height`（像素）对齐必须把
  `lineHeightMode` 设成 `Text.FixedHeight`，否则 130 会被当成 130 倍行高（时间那一行会被拉到三万多像素高，整个内容被挤出屏幕）。
- **Steam 常驻和窗口身份**：`steam -silent` 拉起的客户端不开窗口（实测没有 `steam` 窗口，活动窗口仍是 GPUI）；
  `steam steam://open/bigpicture` 才出大屏窗口：`WM_CLASS=("steamwebhelper","steam")`、标题
  `Steam Big Picture Mode`、全屏；游戏的窗口是 `WM_CLASS=("steam_app_<appid>", ...)`、标题是游戏名。
  三者的 `_NET_ACTIVE_WINDOW` 都能被 `relay-tv-focus.py` 读到。
- **Steam Input 开着时的回壳**：Steam 接管物理手柄后会自己造一只虚拟 uinput 手柄，而
  `relay-tv-focus.py` 对可见手柄是只读监听（不 grab），虚拟手柄上的 START+SELECT 也收得到；
  另外 `steamwebhelper` / 游戏的窗口都识别得到（见上）。键盘热键这条路在这台 VM 上没开：
  `/dev/input/event*` 是 `root:input 660`，arch 不在 input 组、也没 uaccess ACL（只有我们自己的 uinput 虚拟手柄可读）。
- **Android TV 模拟器**：**按需起**（D15：AVD-in-VM 只在 E2E 验收窗口），开机不跑；窗口做好后被 `xdotool windowminimize`；
  声音开着（去掉 `-no-audio`），GPU 用 `-gpu host`（无 GPU 的 VM 要 `RELAY_AVD_GPU=swiftshader_indirect`）；
  日志在 `~/.local/share/android-tv-emulator.log`。
- SFTP/scp 传文件用 `-P 2222`；`known_hosts` 在宿主上可能写不进去，带上
  `-o UserKnownHostsFile=/dev/null -o StrictHostKeyChecking=no`。
- **回到 Plasma**：把 `/etc/sddm.conf.d/10-autologin.conf` 的 `Session=tvui` 改回 `plasma`，再 `systemctl restart sddm`。
