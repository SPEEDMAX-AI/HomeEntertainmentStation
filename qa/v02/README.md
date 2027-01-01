# qa/v02 — v0.2 验收脚本与测试素材

v0.2 的验收清单在 `docs/qa/v0.2-acceptance.md`。本目录只放它的工具与素材，
**v0.1 的 13 条脚本不动**（在 `qa/v01/`）。

| 文件 | 是什么 |
|---|---|
| `fetch-media.sh` | 取数 + 剪片 + 海报 + 直播夹具。幂等；`--live-only` 只重渲染 m3u/epg（不联网）；`--report-sha` 打 sha256 |
| `seed-media.sh` | 把 `~/hes-fixtures/media/{movies,videos,photos,music,live}` 通过 `POST /v1/sources` 接进 hub；`--dry-run` / `--cleanup` |
| `fixtures/media-sources.tsv` | 要下的源：`src_id  url  sha256  cache_name  license  author  source_page` |
| `fixtures/media-outputs.tsv` | 从每个源生成哪些文件：`src_id  out_path  op`（`copy` / `clip:START:SEC` / `posterfrom:SEC:clip`） |
| `fixtures/live/*.in` | IPTV 模板（含 `@MEDIA@` 占位符，渲染时换成 `$MEDIA_ROOT`） |
| `fixtures/MEDIA.md` | **素材的单一来源**：来源 URL、许可证、作者、是否裁剪、sha256、怎么重建 |

素材字节**不进 git**；只进仓库的是清单与模板。
连接参数与 v0.1 一致（`HES_VM_HOST` / `HES_VM_PORT` / `HES_VM_USER` / `HES_VM_PASSWORD` / `HES_QA_HUB_URL`），
发键与截屏复用 `qa/v01/vmssh.py`、`qa/v01/uiwalk.py`。
