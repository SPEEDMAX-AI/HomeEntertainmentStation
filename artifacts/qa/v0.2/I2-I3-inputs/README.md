# I2 / I3（VM `3e54e4d`，2027-01-02 01:17Z）—— hub 侧能测的部分

**造法**：`hub.toml` 加

```toml
[[devices]]
id = "self"
inputs = [
  { id = "hdmi1", label = "HDMI 1", type = "hdmi", switch = "native" },
  { id = "hdmi2", label = "HDMI 2", type = "hdmi", switch = "system_picker" },
  { id = "tuner", label = "Live TV", type = "tuner", switch = "none" },
]
```

→ 重启 hub → `/v1/sources` 多出 `inputs:self`（kind `inputs`、`active`、`itemCount 2`）。
`switch = "none"` 的那条**没有出卡**（2 条而不是 3 条）——与连接器口径一致。

## I2 —— 数据 `pass` / 壳侧未走

| 判据 | 实测（`observations.txt`） |
|---|---|
| `POST /v1/action-plans {itemId, action:"actuate"}` → 200 | ✓ 两条都是 200，**无 session**（`session: null`，`PlanEffect::Nothing`） |
| 步骤 `op == "select_input"` | ✓ `{"target": "self", "op": "select_input", "params": {"inputId": "hdmi1", "label": "HDMI 1", "strategy": "native"}}` |
| `params.strategy` 只能是三个值之一 | ✓ `native`（HDMI 1）/ `system_picker`（HDMI 2，同时 `ui.hint = "Pick the input on the TV."`）；`none` 那条**没有卡**，所以「`strategy == none` 时按 ENTER 不发 `action_sent`」这一句在这一版**没有可造的对象** → `criteria_gaps` |
| 条目形状 | `kind: inputSource`、`actions: ["actuate"]`（**不含 `play`**）、`input: {deviceId: "self", label: "HDMI 1"}`、`sourceId: "inputs:self"` |
| 壳上按 ENTER → `shell:action_sent item=<id>` | **未走**：`/v1/home` 还没有 `INPUT` 行（I1 未建），壳上看不到这两张卡 |

## I3 —— `pass`（API 部分）

- `GET /v1/apps` → `{"apps": []}`，**没有任何 `icon` 字段** ✓
- `/v1/home` 的 `rows[].items[].kind` 全是 `['album','episode','live','movie','photo','series']`，**没有 `app`** ✓
- 「输入源行/卡片上不画应用图标」的人判那半：等 I1 的 `INPUT` 行落地后补截图。

## 附带
- `GET /v1/items/inputs:self/children` → **404** `条目或行不存在：inputs:self`（源 id 不是行 id 也不是条目 id，符合预期；输入源条目只能从 `/v1/search` 或（将来）`INPUT` 行拿到）。
