# qa/v01 — v0.1 验收驱动脚本

配合 `docs/qa/v0.1-acceptance.md`（每条验收的前置条件、步骤、判据、证据）。
本目录只做观测、不改产品；结论写 `artifacts/qa/v0.1/<NN>-<slug>/result.json`。

## 跑

```powershell
python qa/v01/run.py --list        # 12 条的 id / slug / owner
python qa/v01/run.py --all         # 跑全部，证据写 artifacts/qa/v0.1/
python qa/v01/run.py --item 03     # 只跑一条
python qa/v01/run.py --env-only    # 只做环境基线 + 六个端点探测
python qa/v01/run.py --all --fixtures   # 先重建 guest fixture
python qa/v01/run.py --env-only --slices   # 顺带在 guest 上跑交付分支的 cargo test（慢）
python qa/v01/test_checks.py       # 判定逻辑的单元测试（不用碰 VM）
```

连接参数全走环境变量（不写死机器）：

| 变量 | 默认 | 说明 |
|---|---|---|
| `HES_VM_HOST` / `HES_VM_PORT` / `HES_VM_USER` / `HES_VM_PASSWORD` | `127.0.0.1` / `2222` / `arch` / `arch` | SSH 目标 |
| `HES_CAPTURE_SCRIPT` | `C:\Users\xjttt\vms\arch\capture-vdd.ps1` | 宿主机截 VM 屏的脚本；不存在时界面证据记缺失，不伪造 |
| `HES_CAPTURE_RESIZE` | `1600` | 截屏缩放宽 |
| `HES_QA_HUB_URL` | `http://127.0.0.1:8787` | 在 guest 内访问 hub 的基地址 |
| `HES_QA_LOGS_SINCE` | 空（本次开机） | `logs_dump.py --since` 的时间串 |
| `HES_QA_YDO` | `~/ydo.sh` | guest 上发 Linux keycode 的脚本 |
| `HES_QA_RESTART_ALL` | `systemctl restart hes-hub hes-shell` | 重启 hub+壳的命令（unit 名变了就改这里） |
| `HES_QA_GUEST_DIR` | `~/qa/v01` | 上传脚本的 guest 目录 |

## 文件

| 文件 | 干什么 |
|---|---|
| `vmssh.py` | 主机 → guest 的最小 SSH/SFTP 封装（paramiko）；也能手动用：`python qa/v01/vmssh.py "uname -a"`（`-` 从 stdin 读脚本） |
| `run.py` | 主入口：连 VM、上传 guest 脚本、采基线、逐条出 `result.json` / `summary` |
| `checks.py` | 判定规则的纯函数（空行、零源、计时差值、搜索结果、外观对比、插件 tab/widget） |
| `test_checks.py` | `checks.py` 的 15 个单元测试 |
| `guest/env_baseline.sh` | guest 基线：内核/进程/8787/mpv/Steam manifest（key=value） |
| `guest/api_probe.sh` | 对 WIRE §1/§5 的 7 个端点发 GET（health/home/appearance/plugins/search/sessions/events），存 http code + body |
| `guest/logs_dump.py` | 从 journal 取 `hub:` / `shell:` 标记行，带 `__MONOTONIC_TIMESTAMP`，输出 jsonl |
| `guest/mpv_probe.py` | 连 mpv IPC，记首个 `time-pos > 0` 的 CLOCK_MONOTONIC 微秒；`--sample N` 连续采样（验收 6） |
| `guest/fixtures.sh` | 造 fixture：两个 mp4 + poster、三个 Steam manifest（已装/下载中/未装）、三个插件目录 |
| `guest/slice-selftest.sh` | 在 guest 上 clone 交付分支并跑它们的 `cargo test`（就绪度证据，不是验收） |

## 约定

- guest 脚本上传时强制转 LF（Windows checkout 的 CRLF 会让 `.sh` 在 guest 上报 `set: -: invalid option`）；`.gitattributes` 也把 `qa/v01/guest/**` 钉成 `eol=lf`。
- 前置条件不满足 → `blocked`，写明缺哪个；缺观测点 → `criteria-tbd`；绝不用轮询截屏凑计时。
- 计时只看 journal 的 `__MONOTONIC_TIMESTAMP`（跨进程）与 guest `time.monotonic_ns()`（同一个 CLOCK_MONOTONIC）；
  壳的 `t=<ms>` 只用于单进程内部互证。
- 发现缺陷只记失败项 + 复现步骤，不改产品代码。
