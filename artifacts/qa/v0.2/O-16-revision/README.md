# O-16 —— hub 重启后 revision 单调（VM `fff0bdc`）

**升级副作用（架构师裁定可接受，记一笔）**：老二进制没写过 `meta.home_revision`，`fff0bdc` 首启从 0 重新起算 →
`revision` 4 → **2**；之后单调（deploy 重启一次 2 → 4）。

**判据（复验用）**：本次装机之后，重启 hub → revision 必须**比重启前大**、壳自己重拉 `/v1/home`（不用人重启壳），
`继续看` 从少变全。

**记账**（2027-01-02，`fff0bdc`）：
- 01:44:53Z 我 restart hub（改 `user_state` 恢复进度后）→ `/v1/health` = **16**（`meta.home_revision = 16`）
- 01:47:20Z `/v1/health` = **20** `/v1/items/all/children` 那次刷新（`sort`/`meta` 变化）后
- **待做**：一次干净的「重启前 N → 重启后第一份快照 N+1 → 壳自己重拉、`继续看` 变多」实测（需独占 VM 与壳）。
