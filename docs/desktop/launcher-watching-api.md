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
- 服务随 Launcher 启动，停止时可自动关闭；不需要登录、账号或 API Key。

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
  - `package`: 目标 Android 包名，可为 `null`。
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
