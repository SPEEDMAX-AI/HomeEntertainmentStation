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

全部是 Blender 开放电影（CC-BY），取官网/archive.org 的完整片源的 90–150 s 片段，转 720p h264+aac mp4。

**目录命名约定（给 Emby / Jellyfin 与 hub 两边都认）**：**每部片一个文件夹**，里面放
`<片名>/<片名>.mp4` + `<片名>/poster.jpg`（2:3 竖版 720×1080，从片段里取一帧裁成）。
之前平铺的 `<片名>-poster.jpg` Emby **不认**（实测它给 Photo 出了 `ImageTags`，Movie/Audio 是 `{}`），
而 `poster.jpg` 在一个只有一部片的文件夹里，hub 的 folder 连接器（`POSTER_NAMES` 里有 `poster.jpg`）
和 Emby/Jellyfin 两家都读得到。

| 文件夹 / 文件 | 源（archive.org 项 / 文件） | 许可证 | 作者 | 裁剪 | `poster.jpg` 取帧 |
|---|---|---|---|---|---|
| `Big Buck Bunny (2008)/Big Buck Bunny (2008).mp4` | `BigBuckBunny` / `big_buck_bunny_720p_h264.mov` | CC-BY 3.0 | Blender Foundation | 65 s 起 120 s | 片段 24 s |
| `Sintel (2010)/Sintel (2010).mp4` | `Sintel` / `sintel-2048-stereo.mp4` | CC-BY 3.0 | Blender Foundation | 340 s 起 120 s | 片段 30 s |
| `Tears of Steel (2012)/Tears of Steel (2012).mp4` | `tearsofsteelblendervfxopenmovie800p` / `Tears of Steel - Blender VFX Open Movie 800p.mp4` | CC-BY 3.0 | Blender Foundation | 120 s 起 120 s | 片段 40 s |
| `Cosmos Laundromat (2015)/Cosmos Laundromat (2015).mp4` | `CosmosLaundromatFirstCycle` / `Cosmos Laundromat - First Cycle (1080p).mp4` | CC-BY 4.0 | Blender Foundation | 60 s 起 120 s | 片段 20 s |
| `Caminandes - Llama Drama (2013)/Caminandes - Llama Drama (2013).mp4` | `Caminandes1LlamaDrama` / `01_llama_drama_1080p.mp4` | CC-BY 3.0 | Pablo Vázquez | 全片 90 s | 片段 15 s |
| `Caminandes 3 - Llamigos (2016)/Caminandes 3 - Llamigos (2016).mp4` | `CaminandesLlamigos` / `Caminandes_ Llamigos-1080p.mp4` | CC-BY 3.0 | Blender Foundation | 全片 150 s | 片段 20 s |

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
`Rooftop Lab`（Tears of Steel 310 s 起 35 s）、`The Island`（Cosmos 210 s 起 40 s）。
**每段一个文件夹**：`videos/<片名>/<片名>.mp4` + `videos/<片名>/poster.jpg`（2:3 720×1080，
从片子里取一帧）——和上面 `movies/` 同一个约定。平铺时 Emby 把它们当 `Movie` 索引但拿不到
图（`<片名>-poster.jpg` 平铺 Emby 不认，只当 Photo），白墙上是 4 张字母占位卡（R4 joint check
on `9d8b2df` 实测：4 张无海报卡就是这四段）。 |
| 相册 | `~/hes-fixtures/media/photos/` | **12 张**来自 Wikimedia Commons 的 CC0 / CC-BY / 公有领域照片（1600–1920 px），
逐张的来源/作者/许可证见 `media-sources.tsv` 的 `p01..p12` 行 |
| 音乐 | `~/hes-fixtures/media/music/` | **2 张 CC0 专辑**（Musopen – The Complete Chopin Collection，`archive.org/details/musopen-chopin`）：
`Chopin - Nocturnes`（7 首）、`Chopin - Ballades and Impromptus`（8 首），共 15 首 mp3，每张一首一个文件。
**每首打了 ID3**（`ffmpeg -c copy -metadata …`）：`album` = 专辑文件夹名、`album_artist` = `Musopen`、
`artist` = `Musopen (Aaron Dunn)`、`title` = 文件名里 `NN - ` 后面的部分、`track` = `NN`、`date` = `2008`。
这样 Emby/Jellyfin 才会建 `MusicAlbum` 并把 `Audio.AlbumId` 挂上 |
| 文件夹浏览 | `~/hes-fixtures/media/files/` | `library_kind = "files"` 的夹具（两层目录 + 混合类型）：
`files/Read me first.txt`、`files/Manual.pdf`（最小合法 PDF 存根）、
`files/Holiday 2027/{beach.jpg, clip.mp4（15 s，从 videos 里剪）, pack list.txt}`。
`.jpg`/`.mp4` 应该能预览（`open`），`.txt`/`.pdf` 无 offer + `unsupported-format` |
| 专辑封面 | `music/*/cover.jpg` + `music/*/folder.jpg` | 用本套相册里的 CC0 / 公有领域两张照片（`p11` Oregon Trail、`p06` Quebec 夜景）——
**不是专辑原始封面**（Musopen 项里的 PNG 是 800×200 的条形图，不适合当封面）。两张同名图并存：`cover.jpg` 给 hub/一般播放器，
`folder.jpg` 给 Emby/Jellyfin 认 |

## 4. 直播夹具（`~/hes-fixtures/media/live/`，不是下载的媒体，`--live-only` 就能重建）

| 文件 | 内容 |
|---|---|
| `iptv.m3u` | **26 行 `#EXTINF`**：新闻 6 + 电影 6 + 音乐 5 + 购物 3 + `#EXTGRP:Sport` 2（JP1 / SP2 各一行 `#EXTGRP`，一次性语义）
+ 无组 1（X1 Local）+ `rtp://` / `udp://` 各 1（不可播）+ **完全重复** 1（同 `tvg-id` + 同名 + 同 URL）
→ 按频道身份去重后 **25 条**：新闻 6 / 电影 6 / 音乐 5 / 购物 3 / Sport 2 / 未分组 3。
其中 `news.hn6` 的 URL 带 `|User-Agent=HesQaFixture/0.2` 后缀（要剥）。 |
| `iptv-1000.m3u` | **20 组 × 50 = 1000 条**（无 EPG），「一千频道不卡」用 |
| `epg.xmltv` | 渲染当天 00:00 UTC 起 **3 天**、每小时一条，**只给新闻/电影两组**（**12** 个 `tvg-id`），**864** 条 programme |
| `loop-1..6.mp4` | 指向 `~/hes-fixtures/media/movies/` 六部片段的符号链接；频道 URL 用 `file://$MEDIA_ROOT/live/loop-N.mp4`，
**整条链路不靠外网**，换一台机器也能复现 |

注意：**24 条频道只有 6 个不重复的 URL**（`loop-1..6.mp4` 被共用）。这不是错误——
去重必须按**频道身份**（`tvg-id` 优先，否则显示名），按 URL 去重会错压成 6 条。

**故意没有 EPG 的组**（音乐 / 购物 / Sport / 未分组）：这些频道必须显示“没有节目信息”而不是造一个节目名。

## 4b. 假剧集（`~/hes-fixtures/media/movies/Blender Shorts/`）

远端库（Jellyfin / Emby）要验 `series → episode` 映射，光有电影看不出那一层，所以从同一批 CC-BY 素材里
另剪了一部 **4 集的假剧集**（每集 60–75 s，文件名是 `<剧名> S01E01.mp4` 这种形式，目录名就是剧名）：

| 集 | 文件 | 来自哪部源 | 裁剪 | 许可 |
|---|---|---|---|---|
| E01 | `Blender Shorts S01E01.mp4` | *Big Buck Bunny*（`BigBuckBunny`） | 源 200 s 起 70 s | CC-BY 3.0, Blender Foundation |
| E02 | `Blender Shorts S01E02.mp4` | *Sintel*（`Sintel`） | 源 470 s 起 70 s | CC-BY 3.0, Blender Foundation |
| E03 | `Blender Shorts S01E03.mp4` | *Tears of Steel*（`tearsofsteelblendervfxopenmovie800p`） | 源 250 s 起 65 s | CC-BY 3.0, Blender Foundation |
| E04 | `Blender Shorts S01E04.mp4` | *Cosmos Laundromat: First Cycle*（`CosmosLaundromatFirstCycle`） | 源 330 s 起 70 s | CC-BY 4.0, Blender Foundation |

- 每集带自己的 `-poster.jpg`（hub）与同名 `Blender Shorts S01E01.jpg`（Emby/Jellyfin 的单集缩略图）；
  剧目录下另放一张 **`poster.jpg`**（剧集封面，两家都认）。
- folder 连接器把带 `SxxEyy` 的文件归到一个 `series` 条目（剧名 = 文件名里 `S01` 前的部分，即 `Blender Shorts`），
  4 个 `episode` 挂在它下面。
- **这 4 集在 hub 的首页上是额外 4 张卡**（v0.1 的 folder 连接器把集也当条目列），所以素材换血后
  `all` 行从 6 涨到 11；**v0.1 那 13 条已经收口，不用重跑**；若担心影响就单独用一个源只指 `movies/Blender Shorts/`。

## 4c. 双版本条目（`~/hes-fixtures/media/movies/Caminandes - Llama Drama (2013)/`）

给「多版本 / `Offer.quality` / 版本可选 / 海报墙角标」用的夹具：**同一部片两个真分辨率**的文件放在**该片自己的文件夹**里
（Emby 4.10 只有「同目录 + 去掉 ` - <版本>` 后缀的基名一致 + 目录就是该片目录」才会归成一个 item 多 `MediaSources`）。
**原来那个单片 `Caminandes - Llama Drama (2013).mp4` 已删**（否则它自己就是第三版）。

| 文件 | 分辨率 | 字节 | 源 |
|---|---|---|---|
| `Caminandes - Llama Drama (2013) - 1080p.mp4` | 1920×1080 | 22.1 M | Caminandes 1（`Caminandes1LlamaDrama`，CC-BY 3.0，全片 90 s，`clip:0:90:1080`） |
| `Caminandes - Llama Drama (2013) - 720p.mp4` | 1280×720 | 10.4 M | 同上（`clip:0:90:720`） |
| `poster.jpg` | 720×1080 | 78 K | 从 1080p 那版取帧 15 s 裁成 |

**两边行为不同，验收时分开看**：
- **Emby/Jellyfin**（实测，2027-01-02）：**1 条 item 带 2 个 `MediaSources`**（Emby item **78**，year 2013）：
  `mediasource_78` `Name: "1080p"` 1920×1080 1 961 501 bps；`mediasource_79` `Name: "720p"` 1280×720 926 711 bps，均 SDR h264。
  **Emby 4.10 的归组规则**（实测）：同目录 + 去掉 ` - <版本>` 后缀基名完全一致 + 该目录就是该片的电影目录（带年份）。
  **接口坑**：列表 `GET /Users/{uid}/Items?...&Fields=MediaSources` **只回主源**；要拿全部得读条目详情
  `GET /Users/{uid}/Items/78?Fields=MediaSources`（连接器已改成逐条读详情）。
  新版 hub 下应出 **2 条 offer**（`item:<itemId>#mediasource_78` / `#mediasource_79`）、`quality` 一遍 1920×1080 一遍 1280×720
  → hub 算出的最高分辨率角标是 **`1080p`**（不是 2160p，素材最高 1080p）。
- **本地 hub 的 folder 连接器**（实测 2027-01-02 `e43902e`）：**两个文件 = 两条 item**（各自 1 条 offer：720p / 1080p），
  **不合并、不出 `versions[]`** —— 架构师裁定这是预期（`V0.2-WIRE §7.2`：本地一文件一条目）。
  两条的 `title` 都是 `Caminandes Llama Drama`，别看标题以为是一条（拿 `GET /v1/items/<id>` 的 `offers[0].locator` 区分）。

## 5. 署名表（CC-BY 的部分，分发时带上）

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

**`movies/`**

| 文件 | 字节 | sha256（前 16） | 时长 s | 分辨率 |
|---|---|---|---|---|
| `movies/Big Buck Bunny (2008)-poster.jpg` | 63839 | `ea1ec544bd53c29d` | 0.0 | 720x1080 |
| `movies/Big Buck Bunny (2008).mp4` | 17201277 | `cd1bccee7307028d` | 120.0 | 1280x720 |
| `movies/Caminandes - Llama Drama (2013)-poster.jpg` | 77454 | `235ba04d6418a643` | 0.0 | 720x1080 |
| `movies/Caminandes - Llama Drama (2013).mp4` | 10425500 | `da3a8554b8051b2c` | 90.0 | 1280x720 |
| `movies/Caminandes 3 - Llamigos (2016)-poster.jpg` | 53130 | `2806941d57f77b09` | 0.0 | 720x1080 |
| `movies/Caminandes 3 - Llamigos (2016).mp4` | 30967562 | `a673b9454baa774a` | 150.0 | 1280x720 |
| `movies/Cosmos Laundromat (2015)-poster.jpg` | 40641 | `fb35c7310b4bdb86` | 0.0 | 720x1080 |
| `movies/Cosmos Laundromat (2015).mp4` | 40750020 | `1b4fe6c9292f139b` | 120.0 | 1720x720 |
| `movies/Sample.mp4` | 167918 | `836d4521dee7d461` | 12.0 | 640x360 |
| `movies/Sintel (2010)-poster.jpg` | 19551 | `5ccecdb8160b9ec8` | 0.0 | 720x1080 |
| `movies/Sintel (2010).mp4` | 29677824 | `b87a874aee9aa3c7` | 120.0 | 1692x720 |
| `movies/Tears of Steel (2012)-poster.jpg` | 61744 | `cd86c6a22f0f3367` | 0.0 | 720x1080 |
| `movies/Tears of Steel (2012).mp4` | 29195834 | `d6b261f553967168` | 120.0 | 1728x720 |

**`videos/`**

| 文件 | 字节 | sha256（前 16） | 时长 s | 分辨率 |
|---|---|---|---|---|
| `videos/Backyard Friends/Backyard Friends.mp4` | 6173930 | `d8aebe39786adcd0` | 30.0 | 1280x720 |
| `videos/Mountain Crossing/Mountain Crossing.mp4` | 8066090 | `fa5ddbf854d8714f` | 40.0 | 1692x720 |
| `videos/Rooftop Lab/Rooftop Lab.mp4` | 6363963 | `fd9647e2cbc028a2` | 35.0 | 1728x720 |
| `videos/The Island/The Island.mp4` | 12250795 | `8d12db940e57262d` | 40.0 | 1720x720 |

（每段的 `poster.jpg` 由 `posterfrom:` 同一帧裁出，720×1080；字节/sha 记在构建证据里，本表的
尺寸只列 mp4。）

**`music/`**

| 文件 | 字节 | sha256（前 16） | 时长 s | 分辨率 |
|---|---|---|---|---|
| `music/Chopin - Ballades and Impromptus/01 - Ballade no. 1 - Op. 23.mp3` | 12382720 | `d9778293f57d99c3` | 613.6 | - |
| `music/Chopin - Ballades and Impromptus/02 - Ballade no. 2 - Op. 38.mp3` | 10072576 | `e5c7687a848274f8` | 494.7 | - |
| `music/Chopin - Ballades and Impromptus/03 - Ballade no. 3 - Op. 47.mp3` | 10301440 | `f984f0438fba8d3a` | 507.0 | - |
| `music/Chopin - Ballades and Impromptus/04 - Ballade no. 4 - Op. 52.mp3` | 15201280 | `eaf161a595ff79e2` | 762.0 | - |
| `music/Chopin - Ballades and Impromptus/05 - Fantasie Impromptu Op. 66.mp3` | 6707200 | `8ec107d05c7420ba` | 326.9 | - |
| `music/Chopin - Ballades and Impromptus/06 - Impromptu no. 1 - Op. 29.mp3` | 5696000 | `962d0781025f4c28` | 280.1 | - |
| `music/Chopin - Ballades and Impromptus/07 - Impromptu no. 2 - Op. 36.mp3` | 7141888 | `b6cf6df06845ceeb` | 367.6 | - |
| `music/Chopin - Ballades and Impromptus/08 - Impromptu no. 3 - Op. 51.mp3` | 7642624 | `ccaf29bfc67fe8d0` | 388.7 | - |
| `music/Chopin - Ballades and Impromptus/cover.jpg` | 834051 | `633cf40af879edc9` | 0.0 | 1920x1229 |
| `music/Chopin - Nocturnes/01 - Nocturne Op. 9 no. 2 in E flat major.mp3` | 5354496 | `d6a289cd51123f00` | 276.6 | - |
| `music/Chopin - Nocturnes/02 - Nocturne Op. 15 no. 1 In F major.mp3` | 4979712 | `a10b15bfeecf0081` | 305.5 | - |
| `music/Chopin - Nocturnes/03 - Nocturne Op. 27 no. 1 in C sharp minor.mp3` | 5235712 | `0b043259b917fdaf` | 352.0 | - |
| `music/Chopin - Nocturnes/04 - Nocturne Op. 32 no. 1 in B major.mp3` | 5613056 | `3b91948a3137efac` | 301.0 | - |
| `music/Chopin - Nocturnes/05 - Nocturne Op. 32 no. 2 in A flat major.mp3` | 6925312 | `67db72eea3798206` | 343.2 | - |
| `music/Chopin - Nocturnes/06 - Nocturne Op. 48 no. 1 in C minor.mp3` | 6243328 | `d6ef702e05e24f91` | 379.3 | - |
| `music/Chopin - Nocturnes/07 - Nocturne Op. 55 no. 1 in F minor.mp3` | 5023232 | `5854956ddd1f738a` | 316.6 | - |
| `music/Chopin - Nocturnes/cover.jpg` | 1079154 | `f8516eca5e8a7dc6` | 0.0 | 1920x1499 |

**`photos/`**

| 文件 | 字节 | sha256（前 16） | 时长 s | 分辨率 |
|---|---|---|---|---|
| `photos/camden-market.jpg` | 211408 | `e6e3550f886e9802` | 0.0 | 1600x1200 |
| `photos/flower-garden-kromeriz.jpg` | 1052748 | `0688aa4695972386` | 0.0 | 1920x1440 |
| `photos/hong-kong-typhoon-night.jpg` | 538810 | `64c1e0c402ae0ac3` | 0.0 | 1920x1276 |
| `photos/lake-baikal-sunset.jpg` | 875706 | `340c7798c6648c4c` | 0.0 | 1920x1276 |
| `photos/mairangi-bay-waves.jpg` | 1247460 | `6f277fbb1d298348` | 0.0 | 1920x1440 |
| `photos/mangrove-beach.jpg` | 540993 | `84173b2105c5697b` | 0.0 | 1920x1280 |
| `photos/maracaibo-market.jpg` | 565393 | `2e406bfd38e2163b` | 0.0 | 1920x1278 |
| `photos/oregon-trail.jpg` | 1079154 | `f8516eca5e8a7dc6` | 0.0 | 1920x1499 |
| `photos/quebec-night.jpg` | 834051 | `633cf40af879edc9` | 0.0 | 1920x1229 |
| `photos/sunset-lake-2.jpg` | 764696 | `f61191c6be427c0b` | 0.0 | 1920x1281 |
| `photos/sunset-lake.jpg` | 482553 | `eece1a76b8485fab` | 0.0 | 1920x1269 |
| `photos/tokyo-night.jpg` | 418889 | `6531a3d137ef0f22` | 0.0 | 1920x1080 |

**`live/`**

| 文件 | 字节 | sha256（前 16） | 时长 s | 分辨率 |
|---|---|---|---|---|
| `live/epg.xmltv` | 123009 | `da53fde8f7564901` | 0.0 | - |
| `live/iptv-1000.m3u` | 153329 | `38b7e6d24f9ef4f8` | 0.0 | - |
| `live/iptv.m3u` | 4934 | `ace7a6b7938e2be1` | 0.0 | - |
| `live/test.m3u` | 259 | `e860b40573126c28` | 0.0 | - |

**`steam-fixture/`**

| 文件 | 字节 | sha256（前 16） | 时长 s | 分辨率 |
|---|---|---|---|---|
| `steam-fixture/steamapps/appmanifest_900001.acf` | 307 | `8e75ab596b797380` | 0.0 | - |
| `steam-fixture/steamapps/appmanifest_900002.acf` | 310 | `3a475623243e4717` | 0.0 | - |
| `steam-fixture/steamapps/appmanifest_900003.acf` | 305 | `0376daed8d544cff` | 0.0 | - |
| `steam-fixture/steamapps/libraryfolders.vdf` | 118 | `c7e8036b6fd60c6f` | 0.0 | - |

