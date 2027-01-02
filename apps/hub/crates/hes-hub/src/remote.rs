//! 远端媒体库（Jellyfin / Emby）的定位符、上游 URL 与凭证。
//!
//! 连接器给远端条目的 `play` offer 的 `locator` 是 `item:<id>`（单版本）或
//! `item:<id>#<MediaSourceId>`（多版本）。字节和凭证都在对方服务器上，**壳不能拿 token**，
//! 所以 hub 自己拼上游地址（WIRE §4：`params.media.url` 永远是 hub 的 `/v1/media/...`），
//! 把登录头放在请求上（`Authorization: MediaBrowser … Token="…"` + `X-Emby-Token`）。
//! token 只活在内存里：不落库、不进 `Item`、不进任何响应、不写日志。

use std::collections::HashMap;
use std::io::Read;
use std::sync::Mutex;

/// `item:<id>` / `item:<id>#<MediaSourceId>` 的解析结果。
pub struct RemoteLocator<'a> {
    pub item_id: &'a str,
    pub media_source_id: Option<&'a str>,
}

/// 认不认得这个 `locator` 是远端的。认得就回答「可播」：扩展名只有对方知道，
/// 容器不认的失败留给播放期的原因码（和 http 地址同一条口径）。
pub fn parse_locator(locator: &str) -> Option<RemoteLocator<'_>> {
    let rest = locator.strip_prefix("item:")?;
    let (item_id, media_source_id) = match rest.split_once('#') {
        Some((item_id, source)) => (item_id, Some(source)),
        None => (rest, None),
    };
    if item_id.is_empty() || media_source_id == Some("") {
        return None;
    }
    Some(RemoteLocator {
        item_id,
        media_source_id,
    })
}

/// 上游请求的登录头：两个都发，一条代码路径覆盖 Jellyfin 12.4（只认 `Authorization`）
/// 与 Emby 4.10.3（两种都认）。
pub fn auth_headers(token: &str) -> Vec<(String, String)> {
    vec![
        hes_connectors::jellyfin::authorization_header(token),
        ("X-Emby-Token".to_owned(), token.to_owned()),
    ]
}

/// 上游的字节地址。`?api_key=` 不用：凭证不上 URL（mpv 的命令行会被别的进程看到）。
pub fn stream_url(base_url: &str, locator: &RemoteLocator<'_>) -> String {
    let base = base_url.trim_end_matches('/');
    match locator.media_source_id {
        Some(source) => {
            format!("{base}/Videos/{}/stream?static=true&MediaSourceId={source}", locator.item_id)
        }
        None => format!("{base}/Videos/{}/stream?static=true", locator.item_id),
    }
}

/// `artwork` 里的 key 形状：`remote:(primary|backdrop):<id>`（连接器只出它确实有的图，
/// 没有 `BackdropImageTags` 的条目不会出 backdrop key，所以这里不补）。
pub struct ImageKey<'a> {
    pub kind: &'a str,
    pub item_id: &'a str,
}

pub fn parse_image_key(key: &str) -> Option<ImageKey<'_>> {
    let rest = key.strip_prefix("remote:")?;
    let (kind, item_id) = rest.split_once(':')?;
    if !matches!(kind, "primary" | "backdrop") || item_id.is_empty() {
        return None;
    }
    Some(ImageKey { kind, item_id })
}

/// 上游的图片地址：primary 是 `Items/<id>/Images/Primary`，backdrop 是 `Backdrop/0`。
pub fn image_url(base_url: &str, key: &ImageKey<'_>) -> String {
    let base = base_url.trim_end_matches('/');
    match key.kind {
        "backdrop" => format!("{base}/Items/{}/Images/Backdrop/0", key.item_id),
        _ => format!("{base}/Items/{}/Images/Primary", key.item_id),
    }
}

/// 每个源的 token 记在内存里（同一个源不重复登录）：`resolve_token` 会走一次
/// `/Users/AuthenticateByName`，图片代理每次取图都登录一遍太慢。
#[derive(Default)]
pub struct TokenCache {
    tokens: Mutex<HashMap<String, String>>,
}

impl TokenCache {
    pub fn cached(&self, source_id: &str) -> Option<String> {
        self.tokens.lock().unwrap().get(source_id).cloned()
    }

    /// 有了就用，没有就请连接器登录一次并记下。失败的登录不记（下次还能重试）。
    pub fn token(
        &self,
        source_id: &str,
        base_url: &str,
        options: &serde_json::Value,
    ) -> Result<String, String> {
        if let Some(token) = self.cached(source_id) {
            return Ok(token);
        }
        let token = hes_connectors::jellyfin::resolve_token(base_url, options)
            .map_err(|error| error.to_string())?;
        self.tokens
            .lock()
            .unwrap()
            .insert(source_id.to_owned(), token.clone());
        Ok(token)
    }

    /// 上游回 401/403：把这条 token 丢掉，下次重新登录。
    pub fn forget(&self, source_id: &str) {
        self.tokens.lock().unwrap().remove(source_id);
    }
}

/// 上游取回的一张图。
pub struct RemoteImage {
    pub content_type: String,
    pub bytes: Vec<u8>,
}

/// 去上游取图。401/403/404 都当成「没有这张图」（壳回退占位，不暴露凭据状态）；
/// 连不上或 5xx 是 `Err`，调用方只记一条 warn 并回 404。
pub fn fetch_image(url: &str, token: &str) -> Result<RemoteImage, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(3))
        .timeout(std::time::Duration::from_secs(10))
        .build();
    let mut request = agent.get(url);
    for (name, value) in auth_headers(token) {
        request = request.set(&name, &value);
    }
    let response = match request.call() {
        Ok(response) => response,
        Err(ureq::Error::Status(code, _)) => return Err(format!("upstream said {code}")),
        Err(error) => return Err(error.to_string()),
    };
    let content_type = response
        .header("content-type")
        .unwrap_or("image/jpeg")
        .to_owned();
    let mut bytes = Vec::new();
    response
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    Ok(RemoteImage { content_type, bytes })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locators_are_item_or_item_with_a_media_source() {
        let single = parse_locator("item:60").expect("single source");
        assert_eq!(single.item_id, "60");
        assert_eq!(single.media_source_id, None);

        let multi = parse_locator("item:78#mediasource_78").expect("multiple sources");
        assert_eq!(multi.item_id, "78");
        assert_eq!(multi.media_source_id, Some("mediasource_78"));

        // 别的定位符（本地路径、http 地址、设备 step）不是远端条目。
        assert!(parse_locator("/media/movies/a.mp4").is_none());
        assert!(parse_locator("http://127.0.0.1:8096/x.mp4").is_none());
        assert!(parse_locator("launch:com.example#intent").is_none());
        assert!(parse_locator("item:").is_none());
        assert!(parse_locator("item:78#").is_none());
    }

    #[test]
    fn image_keys_are_primary_or_backdrop_only() {
        let primary = parse_image_key("remote:primary:60").expect("primary");
        assert_eq!(primary.kind, "primary");
        assert_eq!(primary.item_id, "60");
        assert_eq!(
            image_url("http://127.0.0.1:8096/", &primary),
            "http://127.0.0.1:8096/Items/60/Images/Primary"
        );

        let backdrop = parse_image_key("remote:backdrop:78").expect("backdrop");
        assert_eq!(
            image_url("http://127.0.0.1:8096", &backdrop),
            "http://127.0.0.1:8096/Items/78/Images/Backdrop/0"
        );

        assert!(parse_image_key("remote:thumb:1").is_none());
        assert!(parse_image_key("primary:1").is_none());
        assert!(parse_image_key("remote:primary:").is_none());
    }

    #[test]
    fn stream_urls_name_the_media_source_only_when_there_is_more_than_one() {
        let single = parse_locator("item:60").unwrap();
        assert_eq!(
            stream_url("http://127.0.0.1:8096", &single),
            "http://127.0.0.1:8096/Videos/60/stream?static=true"
        );
        let multi = parse_locator("item:78#mediasource_78").unwrap();
        assert_eq!(
            stream_url("http://127.0.0.1:8096/", &multi),
            "http://127.0.0.1:8096/Videos/78/stream?static=true&MediaSourceId=mediasource_78"
        );
    }

    #[test]
    fn credentials_never_appear_in_the_url() {
        let locator = parse_locator("item:60").unwrap();
        let url = stream_url("http://127.0.0.1:8096", &locator);
        assert!(!url.contains("api_key"));
        assert!(!url.contains("token"));
    }
}
