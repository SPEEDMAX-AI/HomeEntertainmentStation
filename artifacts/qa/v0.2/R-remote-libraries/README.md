# R 组（远端媒体库）实跑记录 —— 2027-01-02

**构建**：`812c53f` → `2d1e0eb`（`2d1e0eb` = `812c53f` + retro/inputs `actuate` + 每行 `viewAll`；
远端库的连接器 / 代理 / 错误文案两版相同）。
`hub:start commit=812c53f` / `commit=2d1e0eb`、`shell:first_frame commit=2d1e0eb`。

**测试台**：Emby 4.10.3.0 `http://127.0.0.1:8096`、Jellyfin 12.4.0 `http://127.0.0.1:8097`，
四库各扫 `~/hes-fixtures/media`（Movie 14 / Audio 15 / Photo 12 / MusicAlbum 2，两台 `TotalRecordCount` 都是 **43**）。
凭证只在 VM 的 `~/.config/hes-testbeds.env`（`EMBY_ADMIN_USER/PASSWORD`、`JELLYFIN_ADMIN_USER/PASSWORD`）；
本目录里 **没有** 它们的值（`R1-emby-source/check.json` 的 `secrets_in_*` 是对着真值做子串搜索的结果，全是 `false`）。

## 先说「加源」这一条（→ F-33）

| 路径 | 实测 |
|---|---|
| `POST /v1/sources {"kind":"jellyfin", ...}` | **400** `INVALID_ARGUMENT`：`kind 只能是 folder、steam 或 live，收到 jellyfin`（**设计如此**，架构师 2027-01-02：远端源走 `hub.toml`） |
| 照口径在 `hub.toml` 加 `[[sources]] connector = "emby"` | 源起得来，但 `options` 恒为 `null`（`SourceDecl` 没有 `options` 字段，`apply_config_sources` 写 `Null`）→ 连接器报 `configuration error: this source needs a token, or a username and password`；`/v1/sources` 上变成通用文案 `Emby is not answering`（证据见下） |
| **本轮的绕行** | `qa/v02/r/seed-remote-source.sh <emby\|jellyfin>`：往 `~/.local/share/hes/hub.db` 的 `sources` 表插一行（id / connector_id / kind 都 = 连接器 id，`location` = 服务器 URL，`options` = `{username,password}`），再 `POST /v1/sources/<id>/refresh` → 202。它扛得住 hub 重启与换版（行不在 `hub.toml` 里，`apply_config_sources` 不碰它；实测跨 `812c53f → 2d1e0eb` 与两次 VM 重启都活着） |

## 逐条

| 条目 | 结论 | 证据 | 目录 |
|---|---|---|---|
| R1（Emby） | **加源 fail（F-33）/ 其余判据 pass** | `state=active`、`itemCount 43` = Emby `TotalRecordCount 43`、条目 `sourceId=emby`、海报全是 hub 代理 `/v1/remote/emby/image/remote:primary:<id>`（GET 200 `image/jpeg`）、`/v1/sources` 与 `/v1/home` 搜不到用户名/密码 | `R1-emby-source/` |
| R2（Emby） | **pass** | `params.media.url = http://127.0.0.1:8787/v1/media/ses_…/stream`（`source: hub-http`）；会话 `playing`（`positionMs 42042 → 45583`，`startPositionMs 42042` 接上 Emby 的进度）；mpv 的 URL 是同一条；Range 探针 **206** `video/mp4`；媒体树 0 文件 0 字节变化；stop → 会话清空、无 mpv | `R2-emby-play/` |
| R3（Emby） | **数据 pass / 交互 fail（F-34）** | 停 Emby → `state=error` + `error{title:"Emby is not answering", body, action:"Try again"}`，43 条仍在 `/v1/home`；`POST …/refresh` 202 → 起回后 `active`、`error=null`；`emby-badpw` 证实「凭证失效」与「不可达」两句文案不同（`Emby rejected the sign-in`）；**壳没有 52 对话框** | `R3-emby-offline/` |
| R4（Emby） | **pass** | `Sintel` `PlaybackPositionTicks=420000000` ↔ `/v1/home` `progress.positionMs=42000`；经 hub 播 5.5 s 停掉后仍是 `420000000`（`Played:false`），其余 42 条仍全 0 | `R4-emby-progress/` |
| R5（Jellyfin） | **数据 pass / 交互 fail（同 F-34）** | 同 R1–R4 跑一遍：`active`、43 条、代理海报 `/v1/remote/jellyfin/image/remote:primary:<guid>` GET 200；播 `Backyard Friends` 走同一套代理（206，Range）；播 5 s 后 Jellyfin 仍 0 ticks | `R5-jellyfin-*/` |

## 证据目录里各是什么

- `R1-emby-source/` —— `sources.json` `home.json` `check.json`（机判汇总：凭证子串=0、行、`sourceId`、海报形态、代理 GET 结果、库对账）；
  `sources-with-toml-declared-emby.json` + `toml-declared-emby-last-error.txt` 是 F-33 的实测；
  `01-home-emby.png` 首页截图（继续看 4 / 全部 56）、`poster-sintel-emby.jpg` 是代理取回的海报（720×1080）。
- `R2-emby-play/` —— `action-plan.json`（含 plan 全文）、`sessions.json`（1 秒采样）、`sessions-after-4s.json`、`after-stop.json`、
  `disk-before.json` `disk-after.json` `timing.json`（Δ：媒体树 0/0；hub data 目录 0 文件、`hub.db-wal` +12 360 B）。
- `R3-emby-offline/` —— `sources-before.json` `sources-offline.json` `home-offline.json` `plan-while-offline.json`
  `sources-recovered.json` `home-recovered.json` `sources-badpw.json`；
  `01-home-while-emby-offline.png` `02-quick-menu.png` `03-settings.png` `04-content-sources.png`
  （来源页只有一行 `Emby  Error`——没有 52 对话框、没有 title/body/action）。
- `R4-emby-progress/` —— `emby-before.json` `emby-after.json` `home.json` `home-sintel-progress.json`
  `sessions-during-play.json` `stream-probe.json`（206 `bytes 0-1023/29677824`）`compare.json`。
- `R5-jellyfin-source/` —— 同 R1 的 `sources.json` `home.json` `check.json`；`01-home-both-sources.png`（两库同时在首页）。
- `R5-jellyfin-play/` `R5-jellyfin-progress/` `R5-jellyfin-offline/` —— 同 R2/R4/R3 的形状。

## 两个来回（都不是产品缺陷，写清免得误读）

1. **离线时按 play 会先给 plan、再失败**：Emby 停着时 `POST /v1/action-plans` 仍 **200**（offer 是缓存好的），
   随后 hub 记 `WARN playback failed … code="PLAYBACK_FAILED"`、会话清空、无 mpv（`R3-emby-offline/plan-while-offline.json`）。
   同一刻 hub 把该条目的本地进度写成 0 → 它从「继续看」里掉出去；**Emby 起回、下一次成功扫描后，42000 ms 从对方的
   `UserData` 回来**（`home-recovered.json`）。过程见 O-7。
2. **冷启动抢跑**：VM 重启后 hub 的启动扫描比两个测试台早 ~1–3 s
   （`00:40:49.36` hub 扫 → `00:40:50/53` Jellyfin 才 listening、`00:40:52` Emby 才 ready），
   两个源都落成 `state=error`；手册 `POST …/refresh`（202）立刻恢复。见 O-8。

## 可重跑

```bash
# 1) 种子源（凭证走 env，不进命令行）
set -a; . ~/.config/hes-testbeds.env; set +a
sh qa/v02/r/seed-remote-source.sh emby
curl -s -X POST http://127.0.0.1:8787/v1/sources/emby/refresh

# 2) 四条探针（在 VM 上跑，写 JSON 到 ~/evidence-v02/r/…）
python3 qa/v02/r/r1_check.py emby      ~/evidence-v02/r/R1-emby
python3 qa/v02/r/r2_play.py  emby      ~/evidence-v02/r/R2-emby-play
sudo systemctl stop emby-server && curl -s -X POST http://127.0.0.1:8787/v1/sources/emby/refresh
sudo systemctl start emby-server && curl -s -X POST http://127.0.0.1:8787/v1/sources/emby/refresh
python3 qa/v02/r/r4_progress.py emby   ~/evidence-v02/r/R4-emby-progress
python3 qa/v02/r/r5_r4_jellyfin.py     ~/evidence-v02/r/R5-jellyfin-progress
```
