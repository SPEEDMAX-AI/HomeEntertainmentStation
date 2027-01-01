# Relay TV (GPUI) — IPTV 实现报告

日期：2026-12-31 · 二进制：`gpui/target/release/relay-tv-gpui.exe`

## 结论

IPTV 页面已经从占位符变成可用功能：分组列 / 频道列（台标 + 正在播节目 + 进度条）/
播放台（实时 HLS 视频 + LIVE 标识 + NOW·NEXT 节目单）。键盘或手柄选中频道按 `A` / Enter
即开始播放，换台会杀掉旧的 ffmpeg 子进程，离开 IPTV 页面会自动停播。

## 新增/改动的文件

| 文件 | 作用 |
| --- | --- |
| `gpui/src/iptv.rs`（新） | 只读打开 `%APPDATA%/Relay TV/iptv.db`，一次性读出播放列表、频道、分组、EPG 节目，并在内存里对齐频道↔节目单（沿用 Electron 的 `tvg_id → 归一化名称 → 去画质后缀` 匹配规则） |
| `gpui/src/player.rs`（新） | ffmpeg 双进程播放管线：视频子进程出 BGRA 原始帧，音频子进程出 PCM；视频 1280×720、上限 30fps，自动定位 ffmpeg（PATH 或 WinGet 包目录） |
| `gpui/src/sound.rs` | 混音器加了 PCM 队列，电视声音和按键音共用一个 cpal 输出流；队列上限 0.3 秒，避免音画不同步 |
| `gpui/src/main.rs` | IPTV 页面（三栏布局）、行/列导航、频道切换、节目单渲染、帧丢弃与纹理回收 |
| `gpui/Cargo.toml` | 新增 `rusqlite`（bundled SQLite，读 Electron 的库）和 `image`（把帧包装成 GPUI 的 `RenderImage`） |
| `gpui/README.md` | 写明 IPTV 依赖 ffmpeg、数据来自 Electron 的 `iptv.db`，以及仍未做的部分 |

## 交互模型

| 输入 | 行为 |
| --- | --- |
| 上 / 下 | 在当前列内移动；分组列第一行再往上会回到顶部导航 |
| 右 / `A` | 从分组列进入频道列 |
| 左 / `B` | 频道列 → 分组列；分组列 → 顶部导航 |
| `A` / Enter（频道列） | 调台播放 |
| `LB`/`RB`、`PageUp`/`PageDown`、`Q`/`E` | 切页（离开 IPTV 自动停播） |
| `F` | 原生全屏切换 |

页面内两列都用弹簧动画滚动，选中的行是白色虚线框；正在播放的频道行有红色 `LIVE` 标签。

## 实测证据（4K 屏 3840×2160，截图存同目录）

> 同目录的截图已做马赛克处理（整图 24px 像素化）：分组、频道名、EPG 节目单、视频画面和 Steam 游戏库卡片
> 均不可读，只保留界面布局与配色；下表描述的是打码前的内容。

| 截图 | 内容 |
| --- | --- |
| `01-iptv-groups.png` | 进入 IPTV：65 个分组、首个分组 3 个频道、播放台显示“PRESS A TO WATCH” |
| `02-channels-epg.png` | 选中「央视」：25 个频道带台标，每行有正在播节目名和红色进度条 |
| `03-playing-cctv1.png` | 按 A 播放 CCTV1 综合：实时画面 + LIVE 标签 + NOW 22:00–22:30 晚间新闻 / NEXT 22:30 |
| `04-playing-cctv2.png` | 下移一行再按 A 换到 CCTV2 财经：画面切换成功，NOW 22:03–22:59 |
| `05-playing-browse.png` | 播放中按 B/上键回到分组列和顶部导航，画面继续播 |
| `06-gaming.png` `07-watching.png` `08-home.png` | 其他三页回归检查，布局与卡片圆角正常 |

实测过的行为：

- `grep` 运行日志：`%APPDATA%/Relay TV/iptv.db` 里有 1 个播放列表「iPTV 上海」、1030 个频道、
  65 个分组、16096 条 EPG；Rust 侧读出的分组计数与数据库一致。
- 换台后 `Get-Process ffmpeg` 的两个 PID 变化（旧进程被杀掉），离开 IPTV 页面后 ffmpeg 进程数变 0。
- 连续播放 40 秒，进程工作集稳定在 2.09 GB 不增长（每帧 3.7 MB 的 `RenderImage` 用后即在下一帧释放，
  不进 GPU 图集缓存）。
- 音频链路用日志确认：`pcm_push` 被持续调用、队列在 0.3 秒上限内波动（说明 cpal 回调在消费）；
  **没有**用耳朵验证实际出声，也没有验证左右声道和音量大小。
- `panic.log` 全程为空。

## 验证到 / 没验证到

已验证：数据库读取、分组切换、频道列表与 EPG、调台、换台、停播、页面回归、内存与进程行为。

未验证 / 已知限制：

- **声音只验证到管线层面**，没有实际听到；如果无声，先看 `sound::output_format()` 是否返回 `Some`。
- 没有做频道搜索、收藏、隐藏、全屏视频模式、画中画、回看（catch-up）。
- 频道列表的台标只按当前分组懒加载（切组才下载），字体渲染用的是应用自带像素字体。
- 视频按 1280×720 解码再放大，4K 全屏下会略软；如果要更清晰，把 `player.rs` 的
  `VIDEO_W/VIDEO_H` 提到 1920×1080（代价是每帧 8 MB 拷贝 + 更高的 GPU 上载带宽）。
- 订阅刷新和 EPG 刷新已经搬进 Rust（`apps/desktop/gpui/src/iptv_refresh.rs` + `apps/desktop/gpui/src/bin/iptv-refresh.rs`），
  在同一个 SQLite 库上写；订阅的增删/收藏/隐藏和 Electron 界面仍留在 Electron 版（`apps/desktop/electron/` 是历史原型）。
- 只在一台机器（4K@150%，cn-shanghai ECS 上的 iPTV 上海源）上跑过。

## 顺带发现的一个坑（未改）

本轮排查时一度以为 UI 在 4K@150% 下放大了 1.5 倍，后来证明是我的截图脚本是 DPI 无感知进程，
只截到了整屏的左上 2560×1440 区域；应用本身的缩放算法是对的（`viewport_size()` 返回逻辑像素）。
截图脚本已改成先调用 `SetProcessDpiAwarenessContext`，所以本目录的截图是完整的 3840×2160 缩到 1920×1080。

## 环境

- 测试期间依赖的阿里云 ECS（`i-xxxxxxxxxxxx` / `iptv-demo` / 203.0.113.20，按量付费）在测试结束后已释放。
  实例 ID、名称与 IP 已替换为占位值。
  释放后 IPTV 源不可用，要再测需要重新起一台或换订阅源。
- 开发机上的 Arch 虚拟机（`C:\Users\xjttt\vms\arch`）现在跑在专用的虚拟显示器（`VDD by MTT`，2420×1668@200%）上：
  宿主侧 `apps/desktop/vm/host/run-vm.ps1 -Gui` 会用 `move-vm-display.ps1` 把 QEMU 窗口挪成那块屏的无边框全屏。
  注意 QEMU 的 GTK 只是“系统 DPI 感知”（用的是主屏 150%），所以那块 200% 的屏上 GDK 会按 1.5x 绘制再由
  DWM 放大 4/3，guest 拿到的是 1817×1251 而不是 2420×1668；要像素级 1:1 得把那块屏的缩放也调成 150%。
- guest 开机直接进 KWin 亭子会话（`/usr/share/wayland-sessions/tvui.desktop` →
  `~/start-tvui.sh` = `kwin_wayland --xwayland --exit-with-session=~/tvui-session.sh`），
  没有 plasmashell，`tvui-session.sh` 直接 exec GPUI（应用自己会 toggle_fullscreen）。
  想回 Plasma 把 `/etc/sddm.conf.d/10-autologin.conf` 的 `Session=` 改回 `plasma` 重启即可；
  Android TV 模拟器不再自启，需要时手动跑 `~/start-gtv-emulator.sh`。
