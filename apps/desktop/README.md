# Relay TV · Home Entertainment Lab

纯软件 PoC：一个客厅 TV UI，通过 ADB 控制 Google TV 模拟器中的 YouTube，并读取真实 Steam 本地游戏库、调用 Steam 客户端启动。

## 当前已实现

- Speed TV 风格全屏 UI：抽象拼贴背景、像素字体、顶部 `Home / Watching / Gaming / IPTV` 导航、点线选中框、Continue watching、Steam library 和 Inputs。
- IPTV 直播（见下方“IPTV 直播”章节）：双栏常驻播放器、可折叠频道侧栏、订阅/分组/搜索/收藏、EPG 当前/下一节目、应用内全屏与全屏频道抽屉。浏览器预览中没有 Electron 桥时显示明确的“需要桌面应用”提示。
- Gaming 游戏库拆成 `Installed` 与 `Not installed` 两个分区，显示全部已知游戏并支持纵向滚动。
- 游戏封面：优先读取 Steam library 封面；缺失时自动获取 Steam 商店官方 header 图并缓存到 `.cache/steam-artwork.json`。Phantom Blade Zero 当前使用该兜底。
- 未安装游戏来源：
  - 推荐：设置 `STEAM_API_KEY` 与 `STEAM_ID`，通过官方 `IPlayerService/GetOwnedGames` 拉取完整已拥有游戏列表。
  - 无 Key：从本机 `appcache/librarycache` 提取候选 AppID，再运行 `node scripts/hydrate-steam-library.mjs` 获取公开商店元数据；结果缓存在 `.cache/steam-library.json`，可能不包含从未在本机缓存过的游戏。
- 键盘和手柄：方向键／左摇杆和 D-Pad 移动，Enter／A 确认，Esc／B 返回 TV UI，PageUp/PageDown 或 LB/RB 翻页，`/` 或手柄 View 键搜索。
- Google TV 模拟器全屏：Google TV 不支持 2560×1440 输出，因此 guest 保持 1920×1080，通过 `-scale 1.333` 和 `scripts/fullscreen-emulator.ps1` 无边框铺满 2560×1440 显示器；脚本会按 Windows DPI 缩放自动换算窗口尺寸。
- Google TV 模拟器链路：
  - Linux 风格的 TV UI → 本地控制服务 → ADB Deep Link → YouTube TV 打开指定视频。
  - 通过 `dumpsys media_session` 读取当前视频标题、播放状态和位置。
  - `Return to TV UI` 模拟 HDMI 信号切回 Linux（本 PoC 不操作真实电视输入源）。
- Android 卡片启动（`android-launch.js`）：
  - 支持 Launcher 的三种 `launch` 描述：`deeplink`、`intent`、`app`（仅包名时用 `monkey -c LAUNCHER`）。
  - `intent://…‌#Intent;scheme=https;…;end` 会还原成底层 URL；带 `#Intent;…;end` 后缀的 https 链接会去掉后缀、按 `component` 用 `-n` 启动（Netflix 的 deeplink 就是这种）；没有包装的裸 `intent://host/path?…` 原样透传，目标 App 自己认这个 scheme（Haystack News）。
  - 启动前先 `force-stop` 目标 App（`com.android.*` 除外），重复点击才会重新加载而不是只把旧 Activity 调回前台。
  - `adb shell am start` 失败时退出码仍是 0，失败只出现在 stderr，所以这里读 stderr 判定结果；`monkey` 则是非 0 退出。
  - 判定失败后会 `pm list packages` 区分“这台设备没装这个 App”“App 装了这个内容打不开”“ADB 连不上”，界面只显示一句话（如 `NETFLIX IS NOT INSTALLED ON THIS ANDROID TV`），原始 adb 输出只进服务端日志和接口的 `detail` 字段。
- 真实 Steam 链路：
  - 扫描本机 `libraryfolders.vdf` 和各个 `appmanifest_*.acf`。
  - 展示已安装游戏的本地名称和 Steam 封面。
  - 调用 `steam://rungameid/<AppID>` 启动游戏。
  - 调用 `steam://open/bigpicture` 打开 Steam 大屏幕。
- 所有服务只监听 `127.0.0.1:4173`。

## Electron 全屏版

```powershell
npm install
npm run electron    # 开发运行
npm run dist        # 构建 Windows 便携包
```

构建产物：

```text
release\Relay-TV-0.1.0-portable.exe
```

Electron 版会：

- 自动启动本地 Node 后端（端口被占用时自动选择空闲端口）。
- 启动直接进入 Windows 原生全屏（`setFullScreen(true)`）。4K 面板在 150% 缩放下对应 2560×1440 DIP 布局视口，由系统映射到完整 3840×2160 物理像素；不要在页面里再额外缩放，否则会只占屏幕左上角。
- 顶部有明确的 `⛶ FULLSCREEN` 按钮，点击始终强制进入/保持 Electron 原生全屏，不会缩小窗口。
- 自动启动隐藏的 XInput 手柄桥；退出时清理桥接进程。
- 桌面手柄 `Start / Menu` 用于 TV UI ↔ 游戏／外部 App 切换：
  - 在 TV UI 中按下：隐藏 TV UI，显示底部 Overlay，提示再按一次可返回。
  - 游戏／外部 App 在前台时按下：显示置顶但**不抢焦点**的 Overlay，提示 3.2 秒内再按一次回到 TV。
  - 再按一次：TV UI 重新回到最前。
- 全局快捷键 `Ctrl+Alt+T` 也可直接切换。
- 普通未安装 Steam 游戏卡片按 A 不会调用 Steam，只显示“未安装”提示，避免误触安装。
- 注意：XInput 无法读取真正的 Xbox Guide／Steam Guide 键；这两个键被平台自身接管。当前使用可靠的 `Start/Menu`，若需要 Guide 键需额外接入底层 HID/GameInput 监听。

## 运行（开发后端 / TV 预览）

前置条件：

- 已安装 Node.js 18+。
- 已安装 Android SDK，且存在 AVD `google_tv_1080p`。
- 已安装 Steam，游戏位于默认目录。其他路径可通过环境变量覆盖。

推荐直接运行：

```powershell
cd apps\desktop
.\start-poc.ps1
```

脚本会在需要时启动 Google TV 模拟器，然后启动 Node 服务。浏览器打开：

```text
http://127.0.0.1:4173
```

也可以分开运行：

```powershell
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" -s emulator-5554 get-state
node server.js
```

可选环境变量：

```text
PORT=4173
ANDROID_SERIAL=emulator-5554
ADB_PATH=C:\path\to\adb.exe
STEAM_PATH=C:\Program Files (x86)\Steam\steam.exe
```

## 操作

- `←` / `→`：在当前行内选择项目，到达边界停止，不会突然回绕。
- `↑` / `↓`：在 Home／Gaming 的分区之间移动；在第一行再按 `↑` 进入顶部 `Home / Watching / Gaming / IPTV` 导航，左右选择页面、`Enter` 打开、`↓` 返回内容。IPTV 页面的按键见“IPTV 直播 → 遥控/键盘/手柄”。
- `Enter`：播放视频、启动游戏或切换 Inputs。
- `Esc` / `Backspace`：切回 Linux TV UI。
- `PageUp` / `PageDown`（或手柄 LB/RB）：切换 Home / Watching / Gaming / IPTV（IPTV 全屏时 LB/RB 用于切换抽屉分组）。
- `1` / `2` / `3` / `4`：直接切换页面；`F` 切换浏览器全屏（IPTV 标签页内为应用内全屏）；`/` 打开搜索（IPTV 内为频道搜索）；`M` 开关按键音。
- 按键音由 Web Audio 实时合成（移动、进入／离开导航、确认、返回、边界提示、切页、错误）；底部 `♪ SOUND ON` 可点击开关。若浏览器拦截自动播放，按钮会变为 `♪ ENABLE SOUND`，点击一次即可解锁。
- 手柄：D-Pad／左摇杆移动，A 确认，B 返回，LB/RB 翻页，View 键回 Home／打开搜索。
- 手柄底层采用 Windows XInput 桥接（`scripts/xinput-bridge.ps1`），不依赖内置浏览器 iframe 的 Gamepad API；`start-poc.ps1` 会自动在后台启动桥接进程。

> 本 PoC 不自动启动大型游戏。选择真实游戏卡片后才会向 Steam 发送启动请求；测试大屏幕可使用接口 `POST /api/steam/bigpicture`。

## API

```text
GET  /api/health
GET  /api/videos
GET  /api/games
GET  /api/status
POST /api/play                 { "videoId": "big-buck-bunny" }
POST /api/android/launch       { "launch": { "uri": "…", "package": "…" }, "provider": "Netflix" }
POST /api/games/launch         { "appid": "1222140" }
POST /api/steam/bigpicture
POST /api/return
```

`POST /api/android/launch` 失败时返回 502：`{ "error": "<界面显示的一句话>", "code": "not-installed | unresolved | no-activities | device-offline | failed", "detail": "<原始 adb/am 输出，仅用于排障>" }`。

## 已实测

- Google TV AVD（Android 16 / API 36）可启动，ADB 连接正常。
- Play 商店中 Netflix 显示 `Your device isn't compatible with this version.`，模拟器无法覆盖认证。
- YouTube TV 可通过 Deep Link 打开 `Big Buck Bunny 60fps 4K`；`media_session` 返回 `playing`。
- Steam 本机库扫描到 5 款已安装游戏。
- `steam://open/bigpicture` 成功唤起本机 Steam 大屏幕窗口。

## 尚未实现 / 限制

- 当前 TV UI 是浏览器页面，不是真正的 Linux 桌面 Shell。
- 当前 x86/Linux 角色在 Windows 主机上以 Node 服务模拟，Steam 测试的是 Windows 客户端，不是 Linux Steam。
- 尚未接入真实 HDMI-CEC；`source` 是软件状态。
- 尚未实现游戏进程退出检测、焦点回切与手柄独占。
- 未模拟 Docker、Linux 虚拟机；后续可将控制服务容器化，并增加 Linux VM。
- Netflix DRM、HDR、杜比视界、HDCP 无法由 Android 模拟器验证，需要海外认证设备。
- IPTV 的限制见“IPTV 直播 → 已知限制”一节。

## IPTV 直播

IPTV 的数据、网络请求与播放器都在 Electron 主进程/渲染进程中完成，不内嵌 IPTV 服务端，也不依赖 `server.js`。

### 布局与交互

- **左侧可折叠频道侧栏（约占 30%）**：订阅源按钮（打开 SOURCES 管理）、内联搜索框、分组/收藏筛选条、窗口化频道列表（DOM 中最多 24 行）、每行的 EPG 当前/下一节目行、底部 EPG 状态。
- **右侧常驻播放器（约占 70%）**：进入 IPTV 标签页即自动播放“最近观看 → 收藏 → 第一个非 HEVC 的 H.264 频道”。切换频道只替换右侧流，不会离开双栏页面；没有任何单独弹出播放器。无订阅/无频道时右侧显示同风格占位与操作入口。
- **播放器右上角控制条**（鼠标、方向键和手柄均可操作）：`⛶ FULLSCREEN`、`★ FAVORITE`、`♪ SOUND ON / MUTED`、`⟨ HIDE SIDEBAR / SHOW SIDEBAR`、`⟳ RETRY`、`＋ SOURCES`。
- **EPG 信息条**在画面正下方：NOW（节目名、时间、简介、红色进度条）与 NEXT（节目名、时间）。节目单文字使用 `"Microsoft YaHei UI", "Microsoft YaHei", "Segoe UI", "PingFang SC", sans-serif` 常规字重（标题 500–600、时间/简介 400，行高约 1.45），不使用像素字体；Doto 只用于页面/频道大标题、品牌与装饰，Silkscreen 只用于控制按钮、标签等 UI 小字。现有 Home / Watching / Gaming 未改动。
- **应用内全屏**：不重建 HLS 实例、不移动 `<video>`、不打断播放。全屏时隐藏顶部导航、侧栏、内联 EPG 条、底部状态条和页面标题，视频铺满整个 TV UI；左上角频道名/EPG 与底部按键提示、右上角 `☰ CH LIST` / `⛶ EXIT FULLSCREEN` 按钮会在约 5 秒无操作后淡出，任何键鼠/手柄操作会重新显示。
- **全屏频道抽屉**：全屏时按 `OK/Enter`、手柄 `A`、方向上键或点击 `☰ CH LIST` 呼出右侧半透明抽屉，包含分组切换、窗口化频道列表（当前播放频道高亮并带 LIVE 标记）、当前/下一节目详情（无衬线字体）。抽屉打开时：`↑↓` 移动选择，`A` 立即切台并收起抽屉，`←→`（或全屏下的 `LB/RB`）切换分组，`B/Esc` 只收起抽屉，再按一次 `B/Esc` 才退出全屏；约 5 秒无操作自动收起抽屉（不退出全屏）。抽屉的开关与选择不会重建当前播放的 HLS 流。
- **订阅管理（SOURCES）**：同风格的圆角深色弹层，不使用浏览器默认 `<form>` 外观。支持新增、编辑（名称/M3U URL/EPG URL）、删除（二次确认）、SYNC、GUIDE、USE 切换当前源；网址原样保存（`?relay=2`、`?catchup=shift` 等查询参数不会丢失）。首次启动 503 时显示倒计时并只自动重试一次，之后需手动 `RETRY`，不会高频轮询。

### 遥控/键盘/手柄

| 输入 | 非全屏双栏 | 全屏 |
| --- | --- | --- |
| `LB` / `RB`（PageUp/PageDown、`[` `]`） | 切换顶级标签页（Home / Watching / Gaming / IPTV），离开 IPTV 时销毁 HLS、释放音频 | 抽屉打开时切换分组；不会切走标签页或误退出全屏 |
| 方向键 `↑↓` / 手柄 D-Pad | 在频道列表移动；首行再按 `↑` 进入筛选条，再按 `↑` 进入顶部导航；筛选条内 `↑` 进顶部导航、`↓` 回列表；鼠标滚轮滚动 2 行 | 抽屉关闭时 `↑`/`A`/`OK`/`CH LIST` 呼出抽屉，`↓` 仅唤醒 OSD；抽屉打开时 `↑↓` 移动选择 |
| 方向键 `←→` / 手柄左右 | 列表内 `←` 进筛选条、`→` 进播放器控制；筛选条内左右移动焦点；控制条内 `→` 前进、`←` 回到频道列表（侧栏收起时在控制条内前后移动） | 抽屉打开时 `←→` 切换分组 |
| `A` / `Enter` / 点击 | 列表：切换右侧播放频道；筛选条：应用分组/收藏；控制条：触发当前按钮；无频道时打开 SOURCES | 抽屉关闭时打开抽屉；抽屉打开时切到选中频道、收起抽屉并保持全屏；错误/HEVC 提示时再次 `A` 重试（从抽屉切台） |
| `B` / `Esc` | 关闭 SOURCES；恢复搜索框焦点；控制条 → 回频道列表/展开侧栏；筛选条 → 回列表；列表内 `B` 折叠侧栏并聚焦控制条，再按 `B` 展开。**不会直接退出 IPTV/应用** | 抽屉打开时只收抽屉；抽屉关闭时退出全屏，恢复进入前的双栏布局、侧栏展开/折叠状态与焦点；播放不中断 |
| View 键 / `/` | 聚焦左侧搜索框（`Esc` 清空并失焦）；侧栏收起时先展开 | 切换抽屉 |
| `F` 或顶栏 FULLSCREEN 按钮 | IPTV 页进入应用内全屏；其他页面请求 Electron 原生全屏（浏览器预览中使用浏览器全屏） | IPTV 内退出应用内全屏 |
| `C` | 折叠/展开左侧频道栏 | — |

### 数据与网络

- SQLite 数据库：`app.getPath('userData')/iptv.db`（Windows 下为 `%APPDATA%\Relay TV\iptv.db`），使用 Electron 45 内置 Node 24 的 `node:sqlite`，**不需要** `better-sqlite3` 或针对 Electron 的原生模块重编译。
- M3U 原文缓存：`%APPDATA%\Relay TV\iptv\<playlistId>.m3u`（离线启动/空库恢复用）。
- 表：`playlists`（原始 URL、EPG URL、最近错误、重试时间、频道/EPG 计数）、`channels`（`playlist_id+url` 唯一，保留 `favorite/hidden/sort_order`）、`epg_channels`（按 `playlist_id` 隔离，含归一化名称/ID）、`epg_programs`（UTC 毫秒 `start_ts/stop_ts`）、`settings`（刷新间隔、上次播放、静音等）。
- 刷新订阅时按 `playlist_id + url` upsert，收藏/隐藏/排序保留；播放列表里消失的频道会被删除。EPG 刷新失败或 XML 损坏时保留旧节目单；M3U 拉取失败时保留旧频道并记录错误。
- 所有网络请求在主进程完成：M3U 超时 30s / 上限 32MB；EPG 超时 60s / 上限 96MB；`503` 读取 `Retry-After`（默认 30s，范围 1–600s），`429` 同样退避；不做自动无限重试；失败后的后台自动重试有 15 分钟退避。后台刷新每 5 分钟检查一次：订阅默认 8 小时、EPG 默认 6 小时（可在设置中修改）。
- EPG 时区：`yyyyMMddHHmmss ±HHMM` 通过 `Date.UTC` 减偏移换算成 UTC 毫秒，不依赖本机时区；无偏移按 XMLTV 规范视为 UTC。
- 频道 ↔ EPG 映射：先按 `tvg-id`，再按 `tvg-name`/频道名归一化（NFKC、去标点，并去掉 `HD/高清/超清/4K` 等后缀）匹配 `epg_channels` 的 id 或显示名。
- 安全：`contextIsolation: true`、`nodeIntegration: false`、`sandbox: true`；preload 只暴露白名单内的 `window.iptv.*` IPC 方法，没有通用 `invoke/fs/child_process`。`index.html` 增加了 CSP：`script-src 'self'`、`media-src 'self' blob: http: https:`、`connect-src 'self' http: https:`、`worker-src 'self' blob:`。
- 私有/局域网/`127.0.0.1` 的订阅或 EPG 地址允许使用（自建服务常见部署方式，且由用户主动填写）。
- 播放器只把用户选中（或自动播放选中）的频道 URL 交给 `hls.js`/`<video>`，**不会**后台预检/批量探测任何频道；`rtmp://`、`rtsp://`、`udp://`、`.flv` 等不支持的协议在列表中标记为 `UNSUPPORTED` 并拒绝播放；`.mp4/.webm` 走原生 `<video>`；其余 http(s)（`.m3u8` 或无扩展名 302 地址）走 `hls.js`。
- 播放入口同时会识别后端返回的 JSON/纯文本错误并给出可读提示：`error code: 1034`（提示改用 `?relay=2` 并 SYNC）、`疑似播放器批量探测/暂停解析`（防探测提示，要求等待 5–10 秒再 RETRY）、版权/地区限制、HTTP 5xx 等。
- HEVC 检测：播放时间在走、`readyState` 正常但 `videoWidth === 0` 超过 1.5 秒时，判定为无视频解码并显示“H.265/HEVC 不支持，请换 H.264 源或使用 mpv/VLC”的提示（同时销毁流，避免只有声音继续播放）。若当前 Chromium/系统能直接解码 HEVC（本机 Electron 45 测试中真实 HEVC 测试流可硬解出画面），则正常播放不弹提示。

### 测试状态（2026-12-31，本机实测）

- `npm run check`：通过（server、android-launch、main、preload、IPTV 模块、app.js、iptv.js 语法检查）。
- `npm test`（`node --test tests/iptv.test.cjs tests/android-launch.test.cjs`，共 28 项）：全部通过。IPTV 9 项覆盖 XMLTV 时区换算、XMLTV 解析与坏数据、M3U 解析（BOM/CRLF/查询参数/管道参数/重复项）、URL 校验与 `Retry-After`、协议分类、抓取封装（503/HTTP 错误/超时/大小限制/网络失败/非法协议）、SQLite upsert 保留收藏/隐藏/排序与删除、EPG 映射（tvg-id 优先、归一化名称、+0800/-0500/UTC）、后台刷新失败退避、EPG 失败保留旧数据、设置校验、删除清理。Android 启动 19 项用 Launcher 真实返回的五种 `launch` 描述校对各转换后的 `am start` 参数在真机 `cmd package resolve-activity` 上解析到的 Activity 与 Launcher 原始描述一致（Netflix 走 `-n com.netflix.ninja/.MainActivity`，Haystack 的裸 `intent://` 原样透传），并覆盖“am 退出码为 0 但其实失败”、未安装 / 装了这个内容打不开 / ADB 连不上三种文案。
- 真实服务：从本机 IPTVnator 数据库 `%USERPROFILE%\.iptvnator\databases\iptvnator.db` 发现已有订阅 `http://203.0.113.10:1905/interface.m3u?relay=2`（EPG `http://203.0.113.10:1905/playback.xml`；真实地址已换成示例 IP），**未硬编码任何频道**，仅将该 URL 作为本地订阅数据测试/保留在 `%APPDATA%\Relay TV\iptv.db` 中。实测 2026-12-31 服务可直接访问（HTTP 200，非 503）：M3U 解析 1068 条、按 URL 去重后 **1026 个频道 / 64 个分组**（939 个 http HLS、79 个 https HLS、3 个 MP4、5 个不支持协议）；EPG 原始 42,730 条节目，按当前时间窗口过滤后入库 **16,681 条**；前 40 个频道中 16 个匹配到 EPG 且有当前节目。`CCTV5体育` 等真实频道在 Electron 中成功出画面（`videoWidth > 0`）。
- 本地 mock（`scripts/iptv-mock-server.cjs` + ffmpeg 生成的 H.264/HEVC HLS 与 MP4 夹具）：通过 CDP 驱动真实 Electron 页面、并通过本地后端 `POST /api/input` 模拟 XInput 手柄，共执行 **182 项断言，全部通过**。验证内容包括：双栏布局/自动播放、LB/RB 切顶级标签、方向键在列表/筛选/控制条间移动、A 切台不离开双栏、B 不退出 IPTV、静音/收藏/折叠侧栏、无 503 高频重试（503→倒计时→自动重试 1 次→手动 RETRY 成功）、订阅新增/编辑/删除/USE、1208 频道窗口化（DOM ≤ 24 行）、真实/模拟播放错误（1034、防探测、版权、HTTP 500、RTMP 不支持、MP4 原生）、HEVC `videoWidth=0` 提示回归、全屏进入/退出不重建 HLS、OSD 自动淡出、抽屉呼出/选择/切台/分组/LB-RB/自动收起/二次 B 退出、折叠侧栏状态恢复、持久化与重启后自动播放，以及 1708×960（Electron 实际 DIP）与 1920×1080 下的无溢出布局与无衬线 EPG 字体检查。
- 浏览器预览（无 `window.iptv`）：用无头 Chrome 打开 `http://127.0.0.1:4173/` 点击 IPTV，显示“IPTV LIVES IN THE DESKTOP APP”同风格提示，无脚本错误。

#### 复现 mock 测试

```powershell
# 1) 生成媒体夹具（需要 ffmpeg，含 libx264/libx265）
$dir = "$env:TEMP\opencode\iptv-mock"
ffmpeg -y -f lavfi -i "testsrc2=size=640x360:rate=25" -f lavfi -i "sine=frequency=440:sample_rate=48000" -t 10 `
  -c:v libx264 -preset ultrafast -pix_fmt yuv420p -g 25 -c:a aac -b:a 64k `
  -f hls -hls_time 2 -hls_list_size 0 -hls_playlist_type vod "$dir\h264.m3u8"
ffmpeg -y -f lavfi -i "testsrc2=size=640x360:rate=25" -f lavfi -i "sine=frequency=330:sample_rate=48000" -t 10 `
  -c:v libx265 -preset ultrafast -x265-params keyint=25:min-keyint=25:log-level=error -tag:v hvc1 -pix_fmt yuv420p -c:a aac -b:a 64k `
  -f hls -hls_time 2 -hls_list_size 0 -hls_playlist_type vod "$dir\hevc.m3u8"
ffmpeg -y -f lavfi -i "testsrc2=size=640x360:rate=25" -f lavfi -i "sine=frequency=550:sample_rate=48000" -t 6 `
  -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac -b:a 64k -movflags +faststart "$dir\sample.mp4"

# 2) 启动 mock 服务（仅测试用，应用不会自动启动它）
node scripts\iptv-mock-server.cjs --port 4180 --fixtures "$dir" --channels 1200
# 在 IPTV → SOURCES 里添加 http://127.0.0.1:4180/mock/playlist.m3u（EPG 自动取 x-tvg-url）
```

真实订阅冒烟（不硬编码 URL）：

```powershell
node scripts\iptv-smoke.cjs --url "http://<host>:1905/interface.m3u?relay=2" --epg "http://<host>:1905/playback.xml"
# 加 --db "$env:APPDATA\Relay TV" 可写入应用实际 userData 数据库
```

### 已知限制

- 不内置外部播放器兜底（mpv/VLC）；HEVC/4K 频道在无法解码时只显示提示。
- 不支持 FLV/RTMP/RTSP/UDP/裸 MPEG-TS 播放；不回看/时移（`catchup` 参数被忽略），不做录制。
- M3U 行内 `|User-Agent=...` / `#EXTVLCOPT` 的 UA/Referer 头不会转发给 `hls.js`（浏览器层无法设置），需要鉴权的源可能播不了。
- EPG 仅支持 XMLTV/XML 与 gzip 传输压缩，不支持 `.xz` 压缩的节目单；非标准 XMLTV 时间戳会被跳过。
- 隐藏频道（`hidden`）的数据库字段和 IPC 已保留，但当前 UI 未提供隐藏/取消隐藏入口；排序字段在刷新时保留，但没有拖拽排序 UI。
- 超长频道名/EPG 标题在侧栏和抽屉中按宽度省略；侧栏宽度固定为约 30%，窄窗口（<1000px）会隐藏侧栏，TV 全屏尺寸下不受影响。
- 真实服务与本机网络状况相关：首次启动服务可能返回 503，需要等待后手动重试；`?relay=2` 全代理画质受服务器带宽限制。

### 第三方许可与参考

- `hls.js`（Apache-2.0，浏览器构建位于 `public/vendor/hls.min.js`，可用 `npm run vendor` 重新复制）。
- `iptv-playlist-parser`（MIT）——M3U 解析。
- `saxes`（ISC）——流式 XMLTV 解析。
- SQLite 通过 Electron 内置 `node:sqlite` 使用，未引入 `better-sqlite3`。
- 界面与模块划分参考了 IPTVnator（`4gray/iptvnator`，MIT）与 `docs/iptv-electron-integration.md` 的设计思路/表结构；本项目未拷贝 IPTVnator 源码，也未使用其名称、Logo、吉祥物等品牌资产。本项目代码为独立实现。
- 未使用 IPTVnator 的 `video.js`、`mpegts.js`、`better-sqlite3`、`drizzle-orm`、`xz-decompress` 等依赖。

## 目录

```text
server.js                    本地控制服务与静态文件服务器
android-launch.js            Android 卡片启动：描述解析、命令拼装、结果判定与错误文案
public/index.html            TV UI 页面（含 CSP、IPTV 导航与 hls.js）
public/style.css             TV UI 视觉样式（Home / Watching / Gaming 等）
public/iptv.css              IPTV 双栏 / 播放器 / 全屏抽屉 / 订阅弹层样式
public/app.js                遥控器交互与状态轮询
public/iptv.js               IPTV 渲染层：频道列表、播放器、全屏、抽屉、订阅管理
public/vendor/hls.min.js     hls.js 浏览器构建（Apache-2.0）
electron/main.cjs            Electron 主进程（后端、桥、窗口、Overlay）
electron/preload.cjs         window.relayDesktop 与 window.iptv 白名单桥
electron/iptv.cjs            IPTV 主进程服务：抓取/解析/刷新/设置/IPC
electron/iptv-db.cjs         node:sqlite 存储层
electron/iptv-epg.cjs        XMLTV 解析与时区换算
scripts/iptv-smoke.cjs       真实/模拟订阅冒烟脚本
scripts/iptv-mock-server.cjs 本地 IPTV mock 服务（仅测试）
scripts/copy-vendor.mjs      复制 hls.js 到 public/vendor
scripts/vm-pad-bridge.ps1    Arch VM 手柄桥（宿主侧，轮询 XInput 后经 SSH 送给 guest）
scripts/vm-pad-bridge-guest.py Arch VM 手柄桥（guest 侧，写到 uinput 虚拟手柄）
scripts/tvui-lock-auth.c     锁屏的 PAM 认证 helper（/usr/local/libexec/tvui-lock-auth）
vm/                          Arch VM 亭子机实验台（kiosk 会话、SDDM 主题、电源助手），见 vm/README.md
tests/iptv.test.cjs          IPTV 后端自动化测试（node --test）
tests/android-launch.test.cjs Android 启动规则自动化测试（node --test）
start-poc.ps1                一键启动模拟器和 PoC
```
