# Hub 的模块划分与运行时模型

> 架构师，2026-12-31。配套 `ARCHITECT-DECISIONS.md` 与 `docs/product/CONTRACT.md`。
> 回答两个问题：代码怎么分模块；hub 运行时是多进程还是多线程、怎么 load。

## 0. 结论

- **混合：hub 本体是单进程多线程，只有「外来二进制 / 会崩 / 必须活过 hub 重启」的东西才拆进程。**
- **模块按 Cargo crate 分；连接器编译期静态注册，不做动态库加载。**
- **插件没有进程**（声明式 JSON 视图）——没有代码，就没有崩溃路径。

## 1. 怎么切 crate

| crate | 装什么 | 依赖 | v0.1 |
|---|---|---|---|
| `hes-core` | 领域类型与规则：Item / Offer / Canonical / Profile / userState / ErrorCode / id 与指纹 / `canonical_id`。**无 IO、无网络**。线上的 DTO 不在这里，从 `hes-proto` 引 | proto | ✓ |
| `hes-store` | SQLite schema、迁移（只做加法）、仓储、**单写者队列** | core | ✓ |
| `hes-connector-api` | 连接器 trait、声明清单结构、能力三层（declared/verified/observed）、注册表 | core | ✓ |
| `hes-connectors` | 具体连接器：`folder`、`steam`、`webdav`(OpenList)、`remote-library`(jellyfin/navidrome/immich/romm)、`iptv`、`retro`、`android-tv` | core, connector-api | folder+steam ✓ |
| `hes-actions` | ActionPlan 求解（条目 × 设备能力 → steps）、会话与进度、`planId`/`expiresAt` | core, connector-api | ✓ |
| `hes-appearance` | 主题 token 表、壁纸存取、图标覆盖规则 | core | ✓ |
| `hes-plugins` | 插件目录扫描、manifest 校验、视图 JSON schema 校验、`data.json` 读取 | core | ✓ |
| `hes-components` | 组件清单、状态机、Quadlet 生成、`systemctl`/`podman` 调用、健康检查 | core | 接口先留 |
| `hes-proto` | `/v1/*` 与 `/d1/*` 的 DTO（serde）——**wire 类型的唯一来源**：`ItemRef`、`HomeSnapshot`、`ActionPlan`、`Appearance`、插件视图、`Health`、`SearchResponse`、`ProgressReport`、`Invalidate`。叶子 crate，**不依赖 hes-core**；壳也依赖它 | 无（serde） | ✓ |
| `hes-http` | axum 路由、SSE、revision | proto, actions, … | ✓ |
| `hes-media` | mpv 进程包装、IPC、进度回报 | core | ✓ |
| `hes-hub` | **装配根**（main）：配置、启动顺序、生命周期 | 全部 | ✓ |
| `hes-client` | 壳用的 HTTP 客户端 + 快照缓存（离线降级 D2）+ revision 轮询 | proto | ✓ |
| `hes-shell` | GPUI 壳（从 `apps/desktop/gpui` 演进）；**只依赖 `hes-client` + `hes-proto`** | client, proto | ✓ |

**目录**：

```
apps/hub/            Cargo workspace（或并进根 workspace）
  crates/hes-core … hes-hub/
apps/shell/          GPUI 壳
crates/hes-proto/    两端共享的线形 DTO（不在 apps/hub 下，壳也靠它）
```

> 2027-01-01 修订：`hes-proto` 提到仓库根 `crates/hes-proto/`（见 `WIRE-V0.1.md` §0）。

**依赖方向写死**：`proto ← core ← store / connector-api / actions ← connectors ← http ← hub`。壳不得依赖 `store` / `connectors` / `actions`——壳只能说 HTTP。

> 2027-01-01（iptv dev 开工后定）：**wire 类型只在 `crates/hes-proto`，不在 `hes-core`。** `hes-core` 依赖 `hes-proto`（不是反过来），`hes-core` 里不得再有一份 `ItemRef` / `HomeSnapshot` / `ActionPlan` / `Appearance` / 插件视图类型；要么直接 `use hes_proto::…`，要么 `pub use`。

## 2. hub 进程内：多线程怎么分

`tokio` multi-thread runtime（N = CPU 核）。五类常驻任务，**每类单 owner，不靠 `Mutex` 互相抢**：

| 任务 | 干什么 | 关键约束 |
|---|---|---|
| HTTP（axum） | 接 `/v1/*` 请求 | 只读不可变快照 + 把写请求丢队列 |
| store writer | 唯一写 SQLite 的 task（mpsc 队列） | 所有写串行化；读走只读连接池 + WAL；db 只能在本机盘 |
| connector supervisor | 每个启用的来源一个 task；定时 refresh；扫描用 `spawn_blocking` | CPU/IO 重的放 blocking pool |
| session/action manager | 播放/启动会话、进度、plan 过期清理 | 会话结束即焦点归还 |
| revision / event bus | 单调 revision + broadcast → SSE | SSE 只做失效通知，正确性靠轮询 revision |

- 共享不可变数据用 `ArcSwap`；可变状态只能通过消息交给 owner task。
- 取消：每次扫描/每个会话一个 `CancellationToken`。
- 连接器之间不互相调用，只经 `core` 类型 + `store`。

## 3. 为什么要拆进程（判定规则）

**只有满足下列之一才拆**：(a) 外来二进制；(b) 会崩 / 吃 CPU 内存、需要独立 cgroup；(c) **必须活过 hub 重启**。其余一律进程内。

| 东西 | 形态 | 理由 |
|---|---|---|
| 播放器 mpv | 子进程 + Unix socket IPC | 外来二进制；会崩；**hub 挂了已经在播的得继续播**（验收）→ 不能放进 hub 的 cgroup / 进程组 kill 范围，重启后按 socket 重连 |
| 复古核心（`retroarch -L` / libretro host） | 子进程 | 同上；独立 cgroup 限 CPU |
| ffmpeg（IPTV / 转码） | 子进程 | 同上；并发按帧率预算（03 领域） |
| Steam | 起动后交出去 | 不归我们管 |
| Android 设备动作 | adb 子进程 或 设备端 `/d1` | 第三方工具 |
| 组件（Jellyfin/Navidrome/Immich/AdGuard/OpenWrt） | systemd 单元 / Quadlet 容器 / VM | 生命周期独立，失败不拖垮 hub |
| 插件 tab/widget | **无进程** | 声明式 JSON，没代码可崩 |
| 连接器（编目、解析、远端 API） | hub 进程内 trait 对象 | 只是 IO + 解析，拆进程没收益；且第三方连接器暂不开放 |

**为什么不全部多进程**（HA supervisor 那样）：v0.1 只有本地库 + Steam，IPC 与序列化成本换不来隔离收益；壳有离线快照兜底。
**为什么不全部多线程**：mpv / 模拟器 / ffmpeg 是外来二进制，没法同进程；它们的崩溃、内存、CPU 必须隔离。

## 4. hub 怎么 load（启动顺序）

1. 读 `hub.toml`（data dir、端口 8787、启用哪些来源）。
2. **单实例锁**（flock）+ 打开 SQLite + 跑迁移（只做加法；破坏性迁移先自动备份）。
3. 建注册表：编译期内置连接器清单 + 扫插件目录（只收 manifest 合法的，默认启用）。
4. 读 `appearance`（缺则默认）、`profiles`（缺则建 default）、`sources`（DB）。
5. 每个 source → 实例化连接器 → 起 supervisor task（`hosting` 决定进程内 / 子进程 / 远端）。
6. 组件管理器读清单与启用位（v0.2+）：只发 `systemctl start`，**不阻塞启动**，状态 `preparing`。
7. 绑 8787，`/v1/health` 就绪 → bump revision → 壳拿到第一份 `HomeSnapshot`。
8. 关停：停 HTTP → 等写队列 flush → 给会话发关闭通知（mpv 按策略保留）。

**为什么不 dlopen**：第三方连接器暂不开放；静态注册避免 ABI、版本与崩溃锅。

## 5. 壳怎么接

- 启动：`GET /v1/home` → 写快照缓存 → 渲染；离线用缓存（10 分钟，D2）。
- SSE 订阅失效 + `revision` 轮询兜底。
- 只执行 `ActionPlan` 里 `target == self` 的步骤：对 mpv 是起/连进程；对复古是起子进程；对 `select_input`/`actuate` 是发 `/d1` 或本地命令。
- 壳**不**读 SQLite、**不**扫目录、**不**算可播性。

## 6. v0.1 的最小实现集（按依赖顺序）

1. `hes-core` + `hes-proto`（类型先冻）
2. `hes-store`（schema + 迁移）
3. `hes-connector-api` + `folder` 连接器 + 扫描器（含 D1 的 UUID + 指纹）
4. `hes-actions`（`play`）+ `hes-media`（mpv）
5. `hes-http` + `hes-hub`（装配根）
6. `hes-client` + 壳接 `/v1/home`（含 D5 按键表）
7. `hes-appearance`
8. `hes-plugins`（扫描 + 一个示例 tab 和一个示例 widget）
9. `steam` 连接器（`StateFlags == 4`）

`components` / `iptv` / `retro` / `remote-library` 是 v0.2+；接口先留，不实现。

## 7. 待验证

1. **mpv 在 hub 重启后重新接管**的 IPC 行为（socket 重连 / 重新 `--input-ipc-server`）。
2. tokio + SQLite 单写者队列在**大目录扫描**时的吞吐（批量事务）。
3. **GPUI 壳与 tokio 共存**：GPUI 自带 executor，别让两套 runtime 打架。建议壳里用专用线程 + blocking HTTP client（ureq）拉 `/v1/home`，事件接收另走一个线程。
