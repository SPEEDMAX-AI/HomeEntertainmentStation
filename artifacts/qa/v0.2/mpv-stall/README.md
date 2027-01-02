# mpv 播到 ~42 s 卡住（`got error from kernel - expect bad rendering 24`）—— **直播与本地电影一样**（`9dde30e`，02:23–02:26Z）

> 这是上一轮 F-40 现场里那条 mpv 日志（`couldn't open play stream` + `expect bad rendering 24`）的复现与归类。
> 结论先说：**不是 live/relay、也不是 `/v1/media/<sid>/stream` 的锅** —— **本地 folder 电影一样卡**；hub 侧 F-40 修好后不再被拖死。

## 两遍实测

| 播放对象 | 会话 | 观察 |
|---|---|---|
| `QA File Path`（live，`file://`，经 hub `/v1/media/<sid>/stream` 中转） | `ses_bf13415f72a0` | 起播 02:23:06Z；**t≈80 s / t≈97 s / t≈105 s 三次读到 `positionMs` 都是 `41792`**（不动了）；mpv 日志 43 行（20 条 `got error from kernel - expect bad rendering 24` + 1 条 `couldn't open play stream: No such file or directory`）；那一刻 `GET /v1/media/<sid>/stream` 仍 **206、2048 字节、2 ms**（中转端还活着）→ 02:24:55Z `op=stop` → **204 但耗时 4111 ms**；journal：`session control` 02:24:55.79 → `playback ended via control stop … pid=Some(31952)` 02:24:59.90（+4.1 s）→ `playback ended reason=Quit` 02:25:01.95（+2 s）；mpv 在 POST 返回后 ~1.9 s 才没 |
| `Blender Shorts S01E04`（本地 folder 文件，不走 relay） | `ses_8c7e59c80309` | 起播 02:25:17Z；`t=8 s → 7500`、`t=22 s → 21500`、`t=38 s → 37500`、**`t=50 s → 41958`**（停在 ~42 s）；mpv 日志 51 行，同样有 `got error from kernel - expect bad rendering 24` → `op=stop` → **204、4061 ms**；journal `session control` 02:26:07.77 → `playback ended via control stop` 02:26:11.83（+4.1 s）→ `reason=Quit` 02:26:13.89（+2 s） |

**所以**：① mpv 在**本地文件**与 **hub 中转的直播**上都在 ~42 s 停住（位置不再前进），日志一片 `got error from kernel - expect bad rendering 24`（只有一遍）＋ `couldn't open play stream: No such file or directory`（那 VM 上本来就没声卡：ALSA `cannot find card '0'`、JACK 不在）；② hub 在 `9dde30e` 上**不再被拖死**：对卡住的会话，`op=stop` 只是**慢**（~4 s，超时后杀 mpv），`/v1/sessions`·`/v1/health`·`/v1/home` 全程 0–1 ms；③ 正常（没卡住）的会话 `op=stop` 4 ms、mpv 0.1 s 退（见 `../F40-regression/`）。

## 归类（待架构师定）
- 不是 `live` 连接器、不是 `/v1/media/<sid>/stream`（本地电影同样复现）。
- 指向 mpv 的**视频输出/解码**这台 VM 上（`expect bad rendering 24` 来自内核/渲染侧的错误回执；无 ALSA/JACK 设备，`--vo` 未指定 → 默认）。也可能是 `hes-media` 启 mpv 的参数集合。
- 若修：归 hub 媒体层（`hes-media` / mpv 参数）或环境（VM 显卡/声卡）；我这边把现场留在这里。

**现状清理**：S01E04 与 live 频道那次播放留下的 `user_state` 行已删（hub 停着时 sqlite），`continue` 回 7 条、`recent-games` 1、`all` 56。
