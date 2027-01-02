# O-16 —— hub 重启后 revision 单调（VM `fff0bdc`）

**升级副作用（架构师裁定可接受，记一笔）**：老二进制没写过 `meta.home_revision`，`fff0bdc` 首启从 0 重新起算 →
`revision` 4 → **2**；之后单调（deploy 重启一次 2 → 4）。

**判据（复验用）**：本次装机之后，重启 hub → revision 必须**比重启前大**、壳自己重拉 `/v1/home`（不用人重启壳），
`继续看` 从少变全。

**记账**（2027-01-02，`fff0bdc`）：
- 01:44:53Z 我 restart hub（改 `user_state` 恢复进度后）→ `/v1/health` = **16**（`meta.home_revision = 16`）
- 01:47:20Z `/v1/health` = **20** `/v1/items/all/children` 那次刷新（`sort`/`meta` 变化）后
- **待做**：一次干净的「重启前 N → 重启后第一份快照 N+1 → 壳自己重拉、`继续看` 变多」实测（需独占 VM 与壳）。

## 干净复测（2027-01-02 02:02Z，`fff0bdc`）—— `pass`

| 步骤 | 实测 |
|---|---|
| 壳在首页、无播放；`/v1/health` | revision **30**；`continue` **7** 条（`Sintel / Backyard Friends / Blender Shorts S01E01 / Big Buck Bunny / Sample / QA Continue Old / QA Continue New`） |
| `systemctl --user stop hes-hub`，**hub 停着的时候**往 `user_state` 加一条进度（`Caminandes - Llama Drama` `838741df…` 30000/90000，`last_watched_at` = 现在），再 `start hes-hub` | 重启后第一份 `/v1/health` revision **32**（**> 30**，`meta.home_revision = 32`；+2 是因为启动快照之外 `android-tv` 那次刷新又失效了一次首页）；`/v1/home` `continue` **8** 条（多了 `Caminandes - Llama Drama`） |
| **不重启壳、不按任何键**，等几秒后截图 | `04-03-home-after-hub-restart.png`：顶栏 `继续看 8`，第二张卡就是 `Caminandes - Llama Drama`（还带 `1080p` 角标）、绿点 `Online` —— **壳自己重拉的 `/v1/home`** |

**清理**：再停一次 hub 删掉那条注入的进度、启动 → `continue` 回到 **7**、revision **34**、7 个源全 `active`、无会话无 mpv、forward 在。
帧：`03-02-home-before.png`（重启前 `继续看 7`）、`04-03-home-after-hub-restart.png`（重启后 `继续看 8`）。
