# HomeEntertainmentStation

客厅家庭娱乐终端。三条线：桌面端（Rust + GPUI，Web/Electron 版是纯软件 PoC）、Android TV / Google TV 端（Kotlin + Compose + Media3）、Web launcher 原型（React + Vite）。

## 目录结构

```text
apps/
  desktop/            桌面端
    gpui/             Rust + GPUI 的 TV UI（crate relay-tv-gpui）
    electron/ public/ server.js scripts/ tests/   Speed TV 的 Web / Electron PoC
    vm/               Arch VM 上的 Linux 亭子机实验台（kiosk 会话、锁屏 PAM helper、SDDM 主题）
    .cache/           Steam 封面与库元数据兑底（gpui 和 Electron 共用，本地生成，不进仓库）
  android-tv/         Android TV / Google TV 应用（含内嵌 Watching API server）
  web-launcher-mock/  React + Vite 的 launcher 界面原型
docs/
  launcher/           Android 端的架构 / 设计 / QA / 测试计划文档
  desktop/            桌面端 IPTV、Watching API 报告与截图
```

## 各条线怎么跑

### apps/desktop

- **gpui（Rust）**：`cd apps/desktop/gpui && cargo run --release`。直接读 Launcher API（`127.0.0.1:8788` / `8787`）、Steam `libraryfolders.vdf` 与 `appmanifest_*.acf`、`%APPDATA%/Relay TV/iptv.db`；IPTV 需要 `ffmpeg` 在 `PATH`。能力与已知缺口见 `apps/desktop/gpui/README.md`。
- **Electron / Web PoC**：`cd apps/desktop && npm install`，`npm start` 启本地服务（`127.0.0.1:4173`），`npm run electron` 开全屏壳，`npm run dist` 打便携包到 `release/`。完整说明在 `apps/desktop/README.md`。
- 两者共用 `apps/desktop/.cache/steam-artwork.json` 和 `steam-library.json`，所以 `gpui/` 必须和 `.cache/` 保持兄弟目录关系。这两个文件由本机 Steam 账号数据派生，已 gitignore；需要时在 `apps/desktop` 里跑 `node scripts/hydrate-steam-library.mjs` 重新生成。
- **Linux 亭子机 / VM 实验台**（`apps/desktop/vm/README.md`）：QEMU 里的 Arch 开机直接进 KWin kiosk 会话跑 gpui，没有桌面环境；锁屏走 `apps/desktop/scripts/tvui-lock-auth.c`（setuid PAM helper），重启/关机走 `tvui-reboot` / `tvui-poweroff` 助手，手柄用 `apps/desktop/scripts/vm-pad-bridge.ps1` 桥进去。

### apps/android-tv

Kotlin + Compose + Media3 的 TV launcher。Watching API server 在 `app/src/main/kotlin/com/speedtv/launcher/runtime/data/watchingapi/`（`WatchingApiServer.kt`、`WatchingApiPayloads.kt`），桌面端 gpui 就是读它。用 Gradle 构建，需要 Android SDK；架构和验收记录看 `docs/launcher/`。

### apps/web-launcher-mock

React + Vite 的 launcher 界面原型（原名 `nova-tv-launcher-mock`）：`cd apps/web-launcher-mock && npm install && npm run dev`。

## 文档

- `docs/launcher/`：`DESIGN.md`、`MILESTONE-2-ARCHITECTURE.md`、`ARCHITECTURE-REVIEW.md`、`RUNTIME.md`、`API-RESOURCES.md`、`TEST-PLAN.md`、`QA-MILESTONE-2.md`、`QA-M3-M5.md`、`TCL-HOME-REDIRECT.md`、`PHASE-3-REAL-DATA.md`。
- `docs/desktop/`：`launcher-watching-api.md`、`iptv-gpui/REPORT.md` 与截图。

## 来源与历史

- `apps/android-tv/`、`apps/web-launcher-mock/`、`docs/launcher/` 的 Git 历史来自原来的 `android_tv_launcher` 仓库（53 个提交），路径已重写为现在的目录；当时 `artifacts/qa` 里的 QA 截图与日志没有导入，散在根目录的粘贴图也没导入。
- `apps/desktop/` 与 `docs/desktop/` 是从本地 `home-entertainment-lab` 目录一次性导入的，那个目录没有 Git 历史。

## 构建产物

`node_modules/`、`target/`、`release/`、`dist/`、Gradle 的 `build/` 和 `.gradle/`、`apps/desktop/gpui/.cache/`、`apps/desktop/.cache/` 都已忽略，本地保留，需要时重新生成。
