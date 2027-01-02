# Android TV Launcher → Relay TV 主 UI：Watching 数据接口需求

## 目标

Windows 主 UI（Relay TV）需要读取 Android TV Launcher 的 Watching 页面数据，在主 UI 中渲染：

- `Continue watching`
- `Recommended`

数据由 Android TV Launcher 生成和拥有；主 UI 只读，不直接读取 Launcher 的数据库。

## 通信方式

- Launcher 内嵌一个轻量 HTTP 服务，**仅监听 `127.0.0.1:8787`**，不要监听 `0.0.0.0`，不需要公网访问。
- 开发机通过 ADB 端口转发访问：

```bash
adb -s emulator-5554 forward tcp:8787 tcp:8787
```

- Windows 主 UI 请求：

```text
http://127.0.0.1:8787
```

- 必须支持模拟器和真实 Android TV 设备；不要把 `10.0.2.2` 写死在 Launcher 中。
- 服务随 Launcher 启动，停止时可自动关闭；默认仍不需要登录（仅 loopback 读取）。
- 服务由前台服务 `WatchingApiService` 托管（`specialUse`），其他 app 在前台时也不会被冻住。

### 绑定地址与设备 token（v0.2 起）

默认仍只绑 `127.0.0.1:8787`。要让局域网的 hub 直连、或者允许 hub 下发 `POST /d1/execute`，需要两项设备设置：

| 设置键（`speedtv_settings`） | 含义 | 默认 |
|---|---|---|
| `watching_api_host` | 监听地址；`0.0.0.0` 才是局域网可达 | `127.0.0.1` |
| `watching_api_token` | 设备 token（hub 发 `Authorization: Bearer <token>`） | 空 |

两者都只能用 `am start` extra 写入，**不写在代码里**，启动日志也不打 token：

```bash
adb shell am start -n com.speedtv.launcher/.MainActivity \
  --es watching_api_host 0.0.0.0 --es watching_api_token <token>
```

- 配了 token 之后改设置会热重绑（服务监听设置变化，不需要重启 app）。
- **没有 token 时拒绝绑非 loopback**：`watching_api_host=0.0.0.0` + 空 token 会记一条警告并回落到 `127.0.0.1`。
- 鉴权矩阵（`04-device-protocol` S2/S3/S4）：

| 端点 | loopback 绑定 | 非 loopback 绑定 |
|---|---|---|
| `GET /v1/health` | 匿名 | 匿名（只有 `ok/service/version/launcherVersion/serverTime`） |
| `GET /v1/watching`、`GET /v1/assets/...` | 匿名（兼容 v1，已标废弃） | 要 `Authorization: Bearer <token>` |
| `POST /d1/execute` | **总要** token | 总要 token |

- token 存 SharedPreferences `speedtv_settings`；备份白名单（`backup_rules.xml` / `data_extraction_rules.xml`）只包含 `speed_tv_launcher.db`，所以 prefs 里的 token 不进备份。

## API

### 1. 健康检查

```http
GET /v1/health
```

响应：

```json
{
  "ok": true,
  "service": "relay-tv-watching",
  "version": 1,
  "launcherVersion": "0.1.0",
  "serverTime": "2026-12-31T08:00:00Z"
}
```

### 2. 获取 Watching 数据

```http
GET /v1/watching?limit=20&cursor=
```

- `limit`：每个分区最多返回多少条；默认 20，最大 50。
- `cursor`：可选；用于 `Recommended` 继续加载更多，第一页留空。
- 响应必须是 UTF-8 JSON，`Content-Type: application/json; charset=utf-8`。
- 标题和简介保留原始语言（中英文均可）。
- 数据按页面上最终展示的顺序返回，不要按字母重新排序。

响应示例：

```json
{
  "schemaVersion": 1,
  "revision": "2026-12-31T08:00:00Z-42",
  "generatedAt": "2026-12-31T08:00:00Z",
  "sections": [
    {
      "id": "continue-watching",
      "title": "Continue watching",
      "total": 3,
      "items": [
        {
          "id": "cw:youtube:abc123",
          "title": "Blade Runner 2049",
          "subtitle": "Prime Video · 44m left",
          "provider": "Prime Video",
          "contentType": "movie",
          "artwork": {
            "thumbnail": "http://127.0.0.1:8787/v1/assets/youtube/abc123/hqdefault.jpg",
            "backdrop": "http://127.0.0.1:8787/v1/assets/youtube/abc123/maxresdefault.jpg",
            "poster": null
          },
          "progress": {
            "positionMs": 3120000,
            "durationMs": 6200000,
            "percent": 50.3
          },
          "badges": [],
          "lastWatchedAt": "2026-12-30T21:15:00Z",
          "launch": {
            "kind": "deeplink",
            "uri": "https://www.youtube.com/watch?v=abc123",
            "package": "com.google.android.youtube.tv"
          }
        }
      ]
    },
    {
      "id": "recommended",
      "title": "Recommended",
      "total": 225,
      "items": [],
      "nextCursor": "eyJvZmZzZXQiOjIwfQ=="
    }
  ]
}
```

### 3. 设备步骤：`POST /d1/execute`（v0.2 deeplink 执行端）

hub 把 `ActionPlan` 的**一个 step** 直接 POST 过来（`04-device-protocol §2.5.8` + `§2.4.3(2)`）。本设备**只接 `open_intent`**：

```http
POST /d1/execute
Authorization: Bearer <token>
Content-Type: application/json

{
  "id": "s1",
  "target": "tv-living-7f3a",
  "op": "open_intent",
  "when": "after:s0",
  "params": {
    "uri": "https://www.youtube.com/watch?v=abc123",
    "package": "com.google.android.youtube.tv",
    "component": null,
    "extras": { "start_index": 3, "autoplay": true, "title": "Matrix" }
  }
}
```

响应（HTTP 200 就是“设备处理了这一步”，成败在 `status`）：

```json
{ "status": "succeeded" }
{ "status": "failed", "error": { "code": "INTENT_UNRESOLVED", "message": "No activity matched the intent" } }
```

| 情形 | HTTP | body |
|---|---|---|
| 无/错 token | 401 | `{"error":{"code":"UNAUTHORIZED",…}}` |
| `op` 不是 `open_intent`（`play`/`select_input`/`launch_steam`/`actuate`/`wake`） | 400 | `status=failed, error.code=UNSUPPORTED_OP` |
| body 不是 JSON / 缺 `params` / `uri` 与 `package` 都空 / `component` 不是 `pkg/cls` / extras 不是标量 | 400 | `status=failed, error.code=INVALID_REQUEST` |
| 目标应用/Activity 不在（包未安装、无匹配） | 200 | `status=failed, error.code=INTENT_UNRESOLVED` |
| `intent:#Intent;...` 解析失败 | 200 | `status=failed, error.code=INVALID_INTENT` |
| Launcher 不在屏幕上且未授“显示在其他应用上层” | 200 | `status=failed, error.code=BACKGROUND_BLOCKED` |

- **`params`**：`uri` 可以是 deep link、`intent:#Intent;...` 形式，或空字符串（`onFailure` 只退到包名）；`package` 用来定包或直接拉起该 app 的启动 Activity；`component` 是 `pkg/.Cls` 或 `pkg/full.Cls`；`extras` 只接字符串/数字/布尔标量（整数位存成 Int）。
- **`onFailure` 不在这里跑**：step 级的 `onFailure` 归 hub（hub 知道 plan）；设备只老实回报本次结果，不内嵌状态机。同时忽略 `id` / `target` / `when` / `timeoutMs`。
- 执行逻辑与 Watch Next 行共用同一条路径（`Intent.parseUri` + `resolveActivity` + 钉住组件 + `startActivity`）。
- **后台启动限制（BAL）**：Android 会默默拦掉后台 `startActivity`。Launcher 自己在前台时直接可以；如果当时屏幕上是别的 app，就要求 Launcher 持 “显示在其他应用上层”（`SYSTEM_ALERT_WINDOW`）：

```bash
adb shell appops set com.speedtv.launcher SYSTEM_ALERT_WINDOW allow
# 或电视上的 设置 > 应用 > 特殊访问
```

  没授的话接口不会调包说成功，而是回 `status=failed, error.code=BACKGROUND_BLOCKED`。

- 例（AVD 经 `adb forward tcp:8788 tcp:8787`）：

```bash
curl -s -X POST http://127.0.0.1:8788/d1/execute \
  -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
  -d '{"op":"open_intent","params":{"uri":"https://www.youtube.com/watch?v=abc123","package":"com.google.android.youtube.tv"}}'
```

## 字段要求

### 顶层

- `schemaVersion`：固定为 `1`。
- `revision`：数据内容变化时更新；无变化可不变，供主 UI 判断是否重绘。
- `generatedAt`：ISO 8601 UTC 时间。
- `sections`：按页面展示顺序返回。第一阶段固定：
  - `id`: `continue-watching`，`title`: `Continue watching`
  - `id`: `recommended`，`title`: `Recommended`
- 每个 section：
  - `id`、`title`：必填。
  - `total`：该分区完整数量，必填。
  - `items`：当前页数组，必填，可为空。
  - `nextCursor`：可选；没有更多时为 `null` 或省略。

### Item

必填：

- `id`：全局稳定且唯一；同一影片在不同分区也建议沿用同一内容 ID。推荐格式 `source:contentType:nativeId`。
- `title`：卡片主标题。
- `provider`：来源名称，例如 `Netflix`、`Prime Video`、`Haystack News`、`YouTube`、`Bilibili`。
- `contentType`：`movie | series | episode | live | video | app | game | unknown`。
- `artwork`：对象；三个键都返回，不支持时值为 `null`。
  - `thumbnail`：16:9 卡片图，优先 1280×720 或更高。
  - `backdrop`：可选宽幅背景图。
  - `poster`：竖版 2:3 海报，可选。
- `launch`：主 UI 可以执行的动作，必填：
  - `kind`: `deeplink | app | intent`
  - `uri`: Deep Link / Intent URI；`app` 类型可以为空字符串。
  - `package`: 目标 Android 包名，可为 `null`。`intent` 形式的 URI 里带了 `package=` 时以它为准；其余情况取条目的发布方包名。原因是 TvProvider 会把每行的 `package_name` 都写成发布方，一行想指向别的 app 只能靠 intent URI；而 hub 把 `launch.package` 直接拿给 `open_intent` 的 `params.package` 和它的包名回退用，它必须是「该拉起的 app」而不是「发布它的 app」。
  - `component`: 可选，显式 Activity 组件名；默认不使用。

可选：

- `subtitle`：卡片副标题；有剩余时长时可直接给 `44m left`，也可以只给简介。
- `badges`：字符串数组，例如 `["NEW SERIES", "NEW EPISODE"]`。
- `progress`：Continue watching 必填，Recommended 可为 `null`。
  - `positionMs`、`durationMs`：非负整数。
  - `percent`：0～100，保留一位小数。
- `lastWatchedAt`：Continue watching 必填，ISO 8601 UTC。
- `addedAt`：推荐内容加入时间，可选。

## 图片地址

- 主 UI 不直接访问 TV 内部文件。
- 如果 Launcher 已有图片缓存，可提供静态资源路由：

```http
GET /v1/assets/<path>
```

- 返回 `image/jpeg`、`image/png` 或 `image/webp`。路径必须限制在 Launcher 缓存目录，防止目录穿越。
- 也可以返回主 UI 可访问的 `https://` 图片 URL。
- 主 UI 必须在图片加载失败时回退到 `artworkFallback` 或纯色占位，不得显示破图。

## 行为与质量要求

- 服务耗时正常应小于 300ms；不要在主 UI 请求时同步抓取网络或重新计算推荐。
- 只读接口，不修改 Continue watching 进度。
- `/v1/watching` 可以在 Launcher 数据变更后立即生成新 `revision`；主 UI 轮询即可，不要求 WebSocket。
- 支持 `ETag` 和 `If-None-Match` 为加分项；不是第一版必须。
- 404/500 返回 JSON：

```json
{
  "error": {
    "code": "WATCHING_UNAVAILABLE",
    "message": "Watching data is not ready"
  }
}
```

- 应用关闭或数据尚未加载完成时，优先返回 `503` 与上述错误格式，而不是空成功响应。
- 不得返回登录 Cookie、账号 Token、播放地址或任何 DRM 信息；只返回展示所需的元数据与启动入口。

## 验收用例

另一个 session 完成后至少验证：

1. `curl http://127.0.0.1:8787/v1/health` 返回 200 且 `ok=true`。
2. `curl "http://127.0.0.1:8787/v1/watching?limit=20"` 返回两个分区。
3. `continue-watching` 的每项都有 `progress`、`lastWatchedAt` 和有效 `launch`。
4. `recommended` 能返回第一页，且 `nextCursor` 可继续翻页，不重复、不丢项。
5. 图片 URL 在 Windows 浏览器可直接打开，失败路径返回 404 JSON。
6. 关闭 Launcher 后健康检查明确失败，不返回伪造的成功数据。
7. 数据不含 Cookie、Token、视频流 URL。

## Relay TV 主 UI 这边会做什么

- 通过 `http://127.0.0.1:8787/v1/watching` 拉取数据。
- 用返回的顺序和标题替换当前写死的 Watching 数据。
- 保留静态兜底数据，接口不可用时仍可运行。
- 主 UI 的卡片选择、手柄操作和视觉样式不变。
- 后续点击卡片时，由主 UI 根据 `launch` 决定走 ADB Intent 还是拉启动。
