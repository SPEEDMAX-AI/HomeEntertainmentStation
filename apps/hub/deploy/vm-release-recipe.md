# 验收 VM 发版配方（装机 + testbed 交接）

这份文档是环境线把「在 Arch 验收 VM 上装一个 `origin/dev` 版本」的整套做法交给 QA 发版子线程。
脚本是同目录的 `vm-release.sh`（宿主机上跑，快路）与 `vm-install.sh`（VM 上跑，两条路都用）；
testbed 的细节在 `testbeds/README.md` 与 `testbeds/jellyfin-emby.sh`。

边界：`vm-qa`（ssh 2222）现在是 QA 独占，环境线不再进去装机、不再碰里面的 testbed；
环境线负责的是 VM 池本身（golden/overlay、起停与回滚、宿主内存），见 `apps/desktop/vm/README.md`。

## 1. 宿主机：打一个干净源码包

```bash
tip=$(git rev-parse --short origin/dev)
git archive --format=tar.gz --prefix=hes-$tip/ -o hes-$tip.tgz origin/dev
sha256sum hes-$tip.tgz                  # 记下来，传给 VM 后对比
scp -P 2222 hes-$tip.tgz arch@127.0.0.1:~/hes-$tip.tgz
```

`git archive` 出来的树没有 `.git`，两个 `build.rs` 把 `HES_COMMIT` 写进 `commit=<sha>`（`hub:start`
和 `shell:first_frame` 都会打）。**必须**用 `--prefix=hes-$tip/`，`vm-install.sh` 会 `--strip-components=1`。

## 2. 快路（推荐）：dev 容器里编一次，把二进制拷到 VM

```bash
git checkout <sha>                       # 容器编的是挂载进去的 /work，HEAD 必须就是那个 sha
apps/hub/deploy/vm-release.sh <sha> --vm-port 2222
# 默认 origin/dev 的 tip；--reset-lock 透传给 vm-install.sh；--skip-build 跳过编译
```

`vm-release.sh`（宿主机跑）做的：在 dev 容器里 `HES_COMMIT=<sha> cargo build --release`（hub + shell，
容器默认并行度，不用 `CARGO_BUILD_JOBS=2`）→ `docker cp` 出两个二进制 + 两个 unit 文件 →
scp 到 VM → 在 VM 上跑 `vm-install.sh --bins ~/hes-bins-<sha> <sha>`。VM 上**不编译**：
不碰 `~/hub-target` / `~/shell-target`（留给回退路），备份、装二进制与 unit、重启、核对的流程
和源码包那条完全一样。

实测（2027-01-02，宿主 dev 容器 + `vm-dev` 6144 MB/6 vCPU，sha `5d83a77`）：

| 路径 | 时间 | 备注 |
| --- | --- | --- |
| 旧：VM 上编（源码包，targets 已热） | **52 s** | hub 25 s + shell 22 s；VM **冷 targets**（新盘/依赖变动）就是 10–15 分钟 |
| 新：`vm-release.sh`（容器编 + 拷 + 装） | **29 s** | 容器编译 22–23 s（重新打 `HES_COMMIT` 时；全缓存时 ~0 s）+ 传输 + VM 上安装与核对 ~4 s |
| 新：同一宿主的另一个容器再编（共享 `hes-cargo-target`） | **7.8 s**（cargo）/ 14.8 s 含启容器 | 空 target 卷（冷）同一命令 **89 s**（24 核，crate 已在 registry 卷里）；失败/重建 GPUI 不再要 ~2.5 分钟 |

`vm-install.sh --bins <dir> <sha>` 可以单独用：`<dir>` 里放 `hes-hub`、`hes-shell`
（可选 `hes-hub.service` / `hes-shell.service`，没给就保留现有 unit）。

## 3. 回退路：在 VM 上编（源码包）

```bash
ssh -p 2222 arch@127.0.0.1
sha256sum ~/hes-$tip.tgz
~/vm-install.sh ~/hes-$tip.tgz $tip
```

如果不方便在 VM 上拷脚本，把 `apps/hub/deploy/vm-install.sh` 和 `vm-release-recipe.md` scp 过去一次即可：
`scp -P 2222 apps/hub/deploy/vm-install.sh arch@127.0.0.1:~/`。

脚本按顺序做这些事（每一步都不需要 root）：

1. 停 `hes-shell.service` 和 `hes-hub.service`，等 hub 真的退出（否则 db 拷贝是半截）。
2. 备份到 `~/hes-backup/<tip>-<UTC 时间戳>/`（`chmod 700`，`hub.toml` 里可能有 token）：
   `hub.db` + `hub.db-wal` + `hub.db-shm`（干净停机会把 wal CHECKPOINT 掉、只有 `hub.db`，脚本容忍缺的）、
   `hub.toml`、`lock.json`。新迁移（v4 inputs / v5 runnable 等）在启动时跑，所以必须先备份。
3. 解包到 `~/hes-dev-src`（先删掉旧树），确认里面没有 `.git`，然后 `find … -exec touch {} +`。
4. 构建：`HES_COMMIT=$tip CARGO_BUILD_JOBS=2 cargo build --release -p hes-hub`（在 `apps/hub`，
   `CARGO_TARGET_DIR=~/hub-target`）和 `hes-shell`（在 `apps/shell`，`CARGO_TARGET_DIR=~/shell-target`）。
   **`CARGO_BUILD_JOBS=2` 不能省**：12 GB 的 VM 上 rustc 并行多了会 SIGABRT。
5. 装二进制到 `~/.local/bin/`，重装 `~/.config/systemd/user/hes-{hub,shell}.service`，
   `systemctl --user daemon-reload`。
6. `restart hes-hub.service`，等 `/v1/health` 起来，再 `restart hes-shell.service`。
7. 核对下面第 6 节那一串，全部 PASS 才 exit 0，否则 exit 1。

选项：`--reset-lock`（把 `lock.json` 挪进备份 → `/v1/lock` 回到 `{"enabled":false,"pinSet":false}`，见第 5 节）、
`--no-install`（只编不装）、`--targets DIR`（构建输出换地方）。

### 为什么一定要 touch（mtime 坑）

`git archive` 给每个文件的 mtime 是**提交时间**，往往比上一次构建的产物还早；cargo 会把
`hes-core` / `hes-proto` / `hes-actions` 当“已经编译好”，于是拿旧 rlib 去链新的 `hes-hub`：
二进制里的 `commit=` 是新 sha，代码却是旧的（甚至直接一堆 `cannot find function … in crate`）。
不是仓库的问题，`apps/hub/deploy/README.md` 第 4 节也记了。

## 4. 备份、回滚

- 备份目录：`~/hes-backup/<tip>-<stamp>/`（每次装都新建一个，不覆盖）。
- 回滚到上一个版本：`systemctl --user stop hes-shell.service hes-hub.service`，把 `~/hes-backup/<旧>/` 里的
  `hub.db`（连同 wal/shm）、`hub.toml`、`lock.json` 拷回 `~/.local/share/hes/`（`hub.toml` 回 `~/.config/hes/`），
  然后把旧版本二进制 `install -Dm755` 回 `~/.local/bin/`，再起 unit。

## 5. `lock.json` 基线

- 锁屏状态不在 sqlite 里，在 `~/.local/share/hes/lock.json`（`enabled` / `pin`）。
- 新 VM 没有这个文件 → `/v1/lock` = `{"enabled":false,"pinSet":false,"locked":false}`，
  这就是 K1 的基线。`pinSet=true` 说明之前有人设过 PIN（hub 没有删 PIN 的 API，只能置/改）。
- 要回到基线：`~/vm-install.sh ~/hes-$tip.tgz $tip --reset-lock`，或手动把 `lock.json` 挪进备份后
  `systemctl --user restart hes-hub.service`。**动前先问在跑 K 组的人**，否则会把别人正在用/测的 PIN 抹掉。
- 锁屏开关的状态会保留：上一次装完 `enabled=false` 就还是 `false`。

## 6. 装完核对清单（脚本里已实现）

| 项 | 期望 |
| --- | --- |
| `curl -s localhost:8787/v1/health` | `{"ok":true,…}` |
| `curl -s localhost:8787/v1/sources` | 源列表正常；**不能出现** `token`/`password`/`apiKey`/`secret`/`credentials` 这类键；每个源的 `config` 只有 `{"root": …}` 之类非凭证字段 |
| `curl -s localhost:8787/v1/lock` | 恰为 `{"enabled":<bool>,"pinSet":<bool>,"locked":<bool>}` |
| `journalctl --user -u hes-hub` | 最新 `hub:start … commit=<tip>` |
| `journalctl --user -u hes-shell` | 最新 `shell:first_frame … commit=<tip>` |
| shell 日志 | `enabled=false` 时 **0** 条 `shell:lock`，壳直接到 home（`shell:focus kind=item …`） |
| `pgrep -c mpv` / `/v1/sessions` | 没人看片时 0 / 空列表 |
| `~/.config/kwinrulesrc` | 保留 `mpv → acceptfocus=false` 这条（v0.2 设备配置，不要改） |
| `~/.config/hes/hub.toml` | 脚本不动它；`[[sources]]` / `[[devices]]` 改了要重启 hub 才生效 |

## 7. Emby / Jellyfin testbed

在 VM 上（`apps/hub/deploy/testbeds/`）：

```sh
set -a; . ~/.config/hes-testbeds.env; set +a   # 凭证只在这里，600，不进仓库、不进消息
sh ~/jellyfin-emby.sh                          # 幂等：起服务、等健康、建 4 个库、扫库
```

- 服务：`jellyfin.service`（`:8097`，Jellyfin 12.4）、`emby-server.service`（`:8096`，Emby 4.10）。
- 凭证怎么到 hub：`hub.toml` 里两个源写 `options = { username = "${EMBY_ADMIN_USER}", password = "${…}" }`，
  hub 启动时从自己的环境展开 —— 所以还要有 drop-in
  `~/.config/systemd/user/hes-hub.service.d/10-testbeds-env.conf`（`[Service]` +
  `EnvironmentFile=%h/.config/hes-testbeds.env`），`daemon-reload` 后重启 hub。
  细节在 `testbeds/README.md` 的 “Wiring the bench into the hub (F-33)” 一节。
- 库：四个，路径 `/home/arch/hes-fixtures/media/{movies,music,photos,videos}`（不要 `live/`、不要 `steam-fixture/`）。
- QA 换了媒体之后：`POST /Library/Refresh` 两个服各打一次（Emby 与 Jellyfin 各自带自己的 token/Authorization）。
- 当前库对账：两边都是 **Movie 14 / Audio 15 / Photo 12**（`/Users/{uid}/Items?Recursive=true` 分组计数）。
- Jellyfin 建库的坑（这块就是当时卡住的地方，`jellyfin-emby.sh` 里已固化成代码）：
  - 头必须是 `Authorization: MediaBrowser Client="hes-qa", Device="…", DeviceId="…", Version="…", Token="<token>"`；
    `X-Emby-Token` 对 `POST /Library/VirtualFolders` 答 401。
  - 除了 query 参数（`name=` / `collectionType=` / `refreshLibrary=` 等）还得带 JSON body：
    `{"LibraryOptions":{"Enabled":true,"EnablePhotos":true,"EnableRealtimeMonitor":true,"PathInfos":[{"Path":"…"}]}}`；
    少了 body 或 shape 不对就是 400/500。成功回 204。
  - Emby 的 `POST /Library/VirtualFolders` 只有 query 参数（同样要 `X-Emby-Token`），脚本里分了两个分支。

## 8. 速查

```bash
ssh -p 2222 arch@127.0.0.1                                          # vm-qa
curl -s localhost:8787/v1/health; curl -s localhost:8787/v1/lock
journalctl --user -u hes-hub --no-pager -n 20 | grep -E 'hub:start|ERROR|WARN'
journalctl --user -u hes-shell --no-pager -n 20 | grep -E 'shell:(first_frame|lock)|panic'
ls -d ~/hes-backup/*/
systemctl --user is-active hes-hub.service hes-shell.service
```

环境线保留的：VM 池的 golden/overlay、vm-qa / vm-dev 的起停与回滚、宿主内存与 dev 容器镜像。
需要开机、要回滚到 golden（overlay 重建）找环境线。
