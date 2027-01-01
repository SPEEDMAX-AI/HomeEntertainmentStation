# v0.2 测试素材集（来源 / 许可证 / 重建）

> QA，2027-01-01。给 v0.2 验收、设计走查、开发自查用的媒体夹具。
> **字节不进 git**（体积 + 版权）；仓库里只有清单（`media-sources.tsv` / `media-outputs.tsv`）+ 取数脚本
> （`qa/v02/fetch-media.sh`）+ 直播模板（`fixtures/live/*.in`）。

## 0. 两条硬规矩

1. **只用可合法再分发的素材**：公有领域 / CC0 / CC-BY。**不**用 CC-BY-NC / CC-BY-ND（不能商用/不能改），
   **不**用电影预告片，**不**用 TMDB 类要 API key 的源，**不**写任何灰产 IPTV 地址。
2. **每个文件都能追到 URL + 许可证 + 作者**。CC-BY 的素材（下表里标了 CC-BY 的那些）分发时要带署名；
   本文 §5 就是那份署名表。

## 1. 一键重建

**骼径（稳定，不随人变）**：全部素材在 **`~/hes-fixtures/media/`**（`/home/arch/hes-fixtures/media/`）：

```
~/hes-fixtures/media/
  movies/   6 部 CC-BY 片段 + 各自的 -poster.jpg + Sample.mp4（12 s，v0.1 卡点）
  videos/   4 段 30–40 s 短夹
  photos/   12 张 CC0 / CC-BY / PD 照片
  music/    2 张 CC0 专辑（7 + 8 首，各带 cover.jpg）
  live/     iptv.m3u / iptv-1000.m3u / epg.xmltv + loop-1..6.mp4（符号链接）
  steam-fixture/  v0.1 的 Steam 夹具（不在取数脚本里）
```

**Jellyfin / Emby 测试台就扫这个路径**（linux dev 的两个实例指向它；建库与账号脚本归 linux dev，不在本套里）。
VM 上 `~/media` 是一个指向 `~/hes-fixtures/media` 的**符号链接**（dev hub 的 `movies` 源还写着旧路径），
换一台 VM 时只需要跑 `fetch-media.sh`，两个路径都会存在。

```bash
bash qa/v02/fetch-media.sh              # 下载 + 剪片 + 海报 + 相册 + 专辑 + 直播夹具 -> ~/hes-fixtures/media
bash qa/v02/fetch-media.sh --live-only  # 只重渲染 iptv.m3u / iptv-1000.m3u / epg.xmltv（不联网）
bash qa/v02/fetch-media.sh --report-sha # 只下源、打 sha256（填回 media-sources.tsv 用）
bash qa/v02/fetch-media.sh --force      # 已存在的产物也重建
```

幂等：源的 sha256 对得上就不重下；产物存在就不重建。源文件很大，缓存在 `~/hes-fixtures/media/.cache/`，
剪完就删（`KEEP_SOURCES=1` 可以留着）。VM 上第一次完整跑约 1.3 GB 下载，磁盘临时占用峰值约 2 GB。

接进 hub：
```bash
bash qa/v02/seed-media.sh              # POST /v1/sources，只加缺的
bash qa/v02/seed-media.sh --dry-run    # 看会做什么
bash qa/v02/seed-media.sh --cleanup    # 删掉它建过的源
```

## 2. 电影（`~/hes-fixtures/media/movies/`）

全部是 Blender 开放电影（CC-BY），取官网/archive.org 的完整片源的 90–150 s 片段，转 720p h264+aac mp4；
每部配一张 `-poster.jpg`（2:3 竖版，从片段里取一帧裁成 720×1080）。

| 输出文件 | 源（archive.org 项 / 文件） | 许可证 | 作者 | 裁剪 | 海报取帧 |
|---|---|---|---|---|---|
| `Big Buck Bunny (2008).mp4` | `BigBuckBunny` / `big_buck_bunny_720p_h264.mov` | CC-BY 3.0 | Blender Foundation | 65 s 起 120 s | 片段 24 s |
| `Sintel (2010).mp4` | `Sintel` / `sintel-2048-stereo.mp4` | CC-BY 3.0 | Blender Foundation | 340 s 起 120 s | 片段 30 s |
| `Tears of Steel (2012).mp4` | `tearsofsteelblendervfxopenmovie800p` / `Tears of Steel - Blender VFX Open Movie 800p.mp4` | CC-BY 3.0 | Blender Foundation | 120 s 起 120 s | 片段 40 s |
| `Cosmos Laundromat (2015).mp4` | `CosmosLaundromatFirstCycle` / `Cosmos Laundromat - First Cycle (1080p).mp4` | CC-BY 4.0 | Blender Foundation | 60 s 起 120 s | 片段 20 s |
| `Caminandes - Llama Drama (2013).mp4` | `Caminandes1LlamaDrama` / `01_llama_drama_1080p.mp4` | CC-BY 3.0 | Pablo Vázquez | 全片 90 s | 片段 15 s |
| `Caminandes 3 - Llamigos (2016).mp4` | `CaminandesLlamigos` / `Caminandes_ Llamigos-1080p.mp4` | CC-BY 3.0 | Blender Foundation | 全片 150 s | 片段 20 s |

URL 模板：`https://archive.org/download/<项>/<文件名>`（确切 URL 见 `media-sources.tsv`）。

**Tears of Steel 的许可证说明**：用到的 archive.org 项 `tearsofsteelblendervfxopenmovie800p` 的 `licenseurl` 字段是空的，
但片（Blender Foundation, 2012）本身是 CC-BY 3.0，同一作品的 `Tears-of-Steel` 项（作者 Ton Roosendaal）与
`satplus-tears-of-steel` 项都标了 CC-BY 3.0。本套按作品许可证记 CC-BY 3.0；要更严格的出处就换成
`Tears-of-Steel` 项的 `tears_of_steel_1080p.mkv`（575 MB）。

**保留的旧夹具**（不在取数脚本里，不要删）：
- `~/hes-fixtures/media/movies/Sample.mp4` — 12 s 合成片（linux dev 造的），**v0.1 验收 3 的「短片 41%」卡点靠它**，
  也是 `qa/v01` 夹具集（`~/qa/v01/fixtures/`）里的同名文件。
- `~/hes-fixtures/media/movies/Second.mp4` — 同期的第二个合成片，换血后**删掉**（它只在 v0.1 的“两排同条目”走查里当过第二张卡）。

## 3. 个人视频（`~/hes-fixtures/media/videos/`）、相册（`~/hes-fixtures/media/photos/`）、音乐（`~/hes-fixtures/media/music/`）

| 分类 | 落点 | 内容 |
|---|---|---|
| 个人视频 | `~/hes-fixtures/media/videos/` | 4 段 30–40 s 短夹，从上面四部 CC-BY 影片里另剪一段：
`Backyard Friends`（BBB 20 s 起 30 s）、`Mountain Crossing`（Sintel 5 s 起 40 s）、
`Rooftop Lab`（Tears of Steel 310 s 起 35 s）、`The Island`（Cosmos 210 s 起 40 s） |
| 相册 | `~/hes-fixtures/media/photos/` | **12 张**来自 Wikimedia Commons 的 CC0 / CC-BY / 公有领域照片（1600–1920 px），
逐张的来源/作者/许可证见 `media-sources.tsv` 的 `p01..p12` 行 |
| 音乐 | `~/hes-fixtures/media/music/` | **2 张 CC0 专辑**（Musopen – The Complete Chopin Collection，`archive.org/details/musopen-chopin`）：
`Chopin - Nocturnes`（7 首）、`Chopin - Ballades and Impromptus`（8 首），共 15 首 mp3，每张一首一个文件 |
| 专辑封面 | `music/*/cover.jpg` | 用本套相册里的 CC0 / 公有领域两张照片（`p11` Oregon Trail、`p06` Quebec 夜景）——
**不是专辑原始封面**（Musopen 项里的 PNG 是 800×200 的条形图，不适合当封面） |

## 4. 直播夹具（`~/hes-fixtures/media/live/`，不是下载的媒体，`--live-only` 就能重建）

| 文件 | 内容 |
|---|---|
| `iptv.m3u` | **4 个正常组 26 条**：新闻 6 + 电影 6 + 音乐 5 + 购物 3 + `#EXTGRP:Sport` 2 + 无组 1，
加 `rtp://` / `udp://` 各 1（不可播）与一条 URL 重复（去重后剩 25）。其中 1 条 URL 带 `|User-Agent=...` 后缀 |
| `iptv-1000.m3u` | **20 组 × 50 = 1000 条**（无 EPG），「一千频道不卡」用 |
| `epg.xmltv` | 渲染当天 00:00 UTC 起 **3 天**、每小时一条，**只给新闻/电影两组**（13 个 `tvg-id`，含 dup 那条），936 条 programme |
| `loop-1..6.mp4` | 指向 `~/hes-fixtures/media/movies/` 六部片段的符号链接；频道 URL 用 `file://$MEDIA_ROOT/live/loop-N.mp4`，
**整条链路不靠外网**，换一台机器也能复现 |

**故意没有 EPG 的组**（音乐 / 购物 / Sport / 未分组）：这些频道必须显示“没有节目信息”而不是造一个节目名。

## 5. 署名表（CC-BY 的部分，分发时带上）

- *Big Buck Bunny* — © Blender Foundation, CC-BY 3.0（archive.org `BigBuckBunny`）
- *Sintel* — © Blender Foundation, CC-BY 3.0（`Sintel`）
- *Tears of Steel* — © Blender Foundation, CC-BY 3.0（`tearsofsteelblendervfxopenmovie800p`）
- *Cosmos Laundromat: First Cycle* — © Blender Foundation, CC-BY 4.0（`CosmosLaundromatFirstCycle`）
- *Caminandes 1: Llama Drama* — © Pablo Vázquez / Blender Foundation, CC-BY 3.0（`Caminandes1LlamaDrama`）
- *Caminandes 3: Llamigos* — © Blender Foundation, CC-BY 3.0（`CaminandesLlamigos`）
- 12 张照片：逐张的作者与许可证见 `media-sources.tsv`（CC0 / CC-BY 2.0/3.0/4.0 / 公有领域），
  每张都有 Commons 页面链接（可查到原始署名写法）。
- 音乐：Musopen – The Complete Chopin Collection，CC0 1.0（无需署名，仍记来源）。

## 6. 完整性（sha256）

`media-sources.tsv` 的 `sha256` 列是**源文件**的 sha256（下载后校验，对不上就重下）；
产物（剪出来的片/海报）的 sha256 在下面这张表里，因为它是 `ffmpeg` 的输出，换一个 `ffmpeg` 版本字节可能不同。

<!-- SHA_TABLE -->
