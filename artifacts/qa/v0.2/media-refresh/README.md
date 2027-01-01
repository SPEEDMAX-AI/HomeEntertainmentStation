# 素材换血后的首页（2027-01-01 23:21 UTC，Arch VM）

不是验收结论（v0.2 还没开跑），而是「把 `~/media` 换成真素材」这一步的证据。

- 构建：`hub:start commit=3dfe630`、`shell:first_frame commit=de1845c`（见 `commits.txt`）。
- 素材：`~/hes-fixtures/media/`（VM 上 `~/media` 是指向它的符号链接）；来源/许可/署名见
  `qa/v02/fixtures/MEDIA.md`。
- 换血后 hub 重启一次（`systemctl --user restart hes-hub`）：这个构建没有
  `POST /v1/sources/<id>/refresh`（404），重扫靠重启或 `source_refresh_seconds=900`。

## 这一张图里能看到什么

- `全部` 行 **7** 张卡，其中 6 张有海报（`Caminandes 3 Llamigos`、`Caminandes Llama Drama`、
  `Cosmos Laundromat`、`Sintel`、`Tears of Steel`、`Big Buck Bunny`），`Sample` 无海报（旧合成片，保留给 v0.1 的 41% 卡点）。
- `继续看` 行 1 张（`Sample`，3533 / 12000 ms，带进度条）。
- 顶栏：全部影片 tab / Search / 绿点 Online；壁纸已是 **`mosaic`**（`appearance.json`：
  `wallpaper.id = mosaic`；`appearance-options.json`：`wallpapers = [default, mosaic]`）。
- `Second.mp4` 已删（它只在 v0.1 的“两排同条目”走查里当过第二张卡），旧条目也不再出现在 `/v1/home`。

## 文件

| 文件 | 内容 |
|---|---|
| `01-01-home-new-media.png` | 首页截屏（1600 宽） |
| `home.json` | `GET /v1/home`：2 行（continue 1 / all 7），6 张卡带 `artwork.poster` |
| `sources.json` | `GET /v1/sources`：`movies`（folder，active，7 items） |
| `appearance.json` / `appearance-options.json` | 当前壁纸 = `mosaic`，可选壁纸 = `default` / `mosaic` |
| `commits.txt` | `hub:start` / `shell:first_frame` 的 commit |
