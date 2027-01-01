# 存档：guest 里用完即弃的调试脚本

这些是开发过程中在 Arch guest 的 `~/` 里临时写的脚本，**不随 `install-guest.sh` 安装**，
留在这里只是方便以后查当时怎么测的。里面写死的路径（`/home/arch`）、会话环境变量、以及
IPTV 订阅地址（`iptv-update.sh` 里的 `8.133.239.39` → `47.102.23.197`）都可能已经过期。

| 文件 | 当时干什么用的 |
| --- | --- |
| `iptv-ch.sh` / `iptv-groups.sh` / `iptv-play.sh` / `iptv-now.sh` | 查本地 `iptv.db` 里的频道/分组，以及用 `ffprobe`/`curl` 试探流地址 |
| `iptv-count.sh` / `iptv-report.sh` / `iptv-verify.sh` | 刷完库后核对条数、域名分布、新旧主机替换是否干净 |
| `iptv-probe.sh` | 批量探测远端 m3u / EPG 是否在线 |
| `iptv-update.sh` | 一次性把库里的 IPTV 主机从旧 IP 改成新 IP（已完成，不要重复跑） |
| `run-gpui.sh` | Plasma 会话下在 XWayland 上层于窗口中跑 GPUI（已被 `~/tvui-session.sh` 的 kiosk 取代） |
| `shot.sh` | 用 spectacle 截 Plasma 桌面（已被宿主 `apps/desktop/vm/host/capture-vdd.ps1` 取代） |
| `probe.sh` | gpui dev 试 Android TV `watch_next_program` content provider 的 adb 探针 |
| `kwin/focusgpui.js` / `kwin/emufs.js` | Plasma 时代的 KWin 脚本（把 GPUI 窗口提到前面、把模拟器窗口全屏），kiosk 下已无必要 |
