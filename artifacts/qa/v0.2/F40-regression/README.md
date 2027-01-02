# F-40 回归（VM `9dde30e`，2027-01-02 02:22Z）—— **修好了**

`QA File Path`（`68c26965…`，`file://` 直播频道，源文件是指向 `Big Buck Bunny (120 s)` 的符号链接 `~/hes-fixtures/media/live/loop-1.mp4`）。

| 步骤 | 实测（我这遍） |
|---|---|
| `POST /v1/action-plans {action:"play"}` | **200**，10 ms → `ses_df99cd5581a0`；10 s 后 `/v1/sessions` = `playing`、`mpv` 1 个 |
| `POST /v1/sessions/ses_df99cd5581a0/control {"op":"stop"}` | **204**，**4 ms**（修复前是 500 之后整机卡死） |
| 紧接着 `GET /v1/sessions` | **200，0 ms** → `{"revision":12,"sessions":[]}`（会话立刻空） |
| 紧接着 `GET /v1/health` / `GET /v1/home` | **200，0 ms / 1 ms**（`revision 51`、14 行）—— **没有再卡** |
| mpv 退出 | **~0.10 s 后就没有 mpv 进程** |
| `ss -ltn :8787` | **Recv-Q 0**（Send-Q 128 是 backlog 上限，不是积压） |
| hub journal | `INFO session control … op=stop` → `INFO playback ended … reason=Quit` → `INFO playback ended via control stop … pid=Some(31846)` → `INFO playback ended reason=Quit … pid=31846` |

对照修复前（`fff0bdc`，`artifacts/qa/v0.2/F40-hub-hang/`）：`op=stop` → **500**，三个 tokio worker 卡在 `Mpvsession_summary → player_tracks → MpvConnection::connect`，`/v1/health` 也 `HTTP=000`。

**残余（新，见 `../mpv-stall/`）**：mpv 本身在播到 **~42 s** 时会**卡住不动**（本地电影也一样），卡住后 `op=stop` 从 4 ms 变成 **~4 s**（要等 hub 的超时把 mpv 杀掉）—— hub 不再被拖死（F-40 修的就是这个），但那个「mpv 卡住」本身还在，另记 **F-42 / 观察**。
