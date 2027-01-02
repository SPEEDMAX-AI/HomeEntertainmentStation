# I1 —— 首页有一行输入源（VM `fff0bdc`，2027-01-02 01:43Z）

`home.json` = 整份 `GET /v1/home`；`inputs-children.json` = `GET /v1/items/inputs/children`。

| 判据 | 实测 |
|---|---|
| 有 `kind == "INPUT"` 的行，`items[]` 非空 | `rows[9]`（在 8 个 `live:*` 行之后）：`{id: "inputs", kind: "INPUT", title: "输入源", cardShape: "LANDSCAPE", metaCount: 2, total: 2, viewAll: {label: "查看全部", route: "inputs"}}` |
| 每条 `kind == "inputSource"`、带 `input{deviceId,label}` | 2 张：`HDMI 1` / `HDMI 2`，`input = {deviceId: "self", label: "HDMI 1"/"HDMI 2"}` |
| `actions` 含 `actuate`、不含 `play` | 两条都 `["actuate"]`；`runnable: null` |
| 至少两条输入源 | 2 条（`hub.toml` 里三条：`hdmi1 switch=native`、`hdmi2 switch=system_picker`、`tuner switch=none` —— **`none` 那条没有卡**） |
| `all` 行里没有 input 卡 | `all.items` 的 kind 只有 `episode / movie / series`（12 卡、`total: 52`） |
| `GET /v1/items/inputs/children` = 整行 | 返回同样的 2 张 `inputSource`，id 与行 `items[].id` 顺序一致 |

`cardShape` 返回值是**全大写** `LANDSCAPE`（清单里写的是 `Landscape`，按返回值记，不算缺陷）。
`artwork` 是 `null`（不是 `{}`），不判缺图。`switch="none"` 的 `Live TV` 无卡 ✓。
壳还不会画这一行（I4 等 gpui），本项只按 API + `/v1/home` 判。
