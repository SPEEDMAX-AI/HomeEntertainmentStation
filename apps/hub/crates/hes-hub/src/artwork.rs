//! 壳要取的封面图都由 hub 代取（V0.2-WIRE §4 / §5）：壳永远拿不到 credential，也不自己
//! 拼对方地址。连接器的 `artwork` 给的是 **key**，不是 URL：[`crate::hub::proxy_one_artwork`]
//! 把它改写成 `<hub 基地址>/v1/remote/<sourceId>/image/<key>`，`GET /v1/remote/...` 再由这里
//! 拼上游地址、带凭证取回。
//!
//! 两种 key（一条规则，不分两份代码）：
//!
//! - 远端媒体库：`remote:(primary|backdrop):<id>` → `<base>/Items/<id>/Images/Primary|Backdrop/0`
//!   （凭证是登录令牌：`Authorization: MediaBrowser …` + `X-Emby-Token`）；
//! - 设备源（Google TV，QA O-15）：`device:asset:<file>` → `<设备地址>/v1/assets/<file>`
//!   （凭证是 `[[devices]].token` 的 `Authorization: Bearer`；设备收不到令牌就 401，
//!   所以把设备 URL 直接给壳是取不到的）。
//!
//! 安全：key 里的 `<file>` 只能是单个文件名（没有 `/`、`\`、`..`），于是路径构造不出别的地址；
//! 基地址只能来自 `hub.toml`（S7）；设备取图不跟随重定向（S11），401/403/404 一律当成
//! 「没有这张图」，不向壳泄漏到底是哪个。

use std::io::Read;

/// `artwork` 里的 key 形状。
pub enum ImageKey<'a> {
    /// 远端库：`remote:(primary|backdrop):<id>`（连接器只出它确实有的图，没有
    /// `BackdropImageTags` 的条目不会出 backdrop key，所以这里不补）。
    Remote { kind: &'a str, item_id: &'a str },
    /// 设备资源：`device:asset:<file>`（设备自己挂在 `/v1/assets/<file>` 上）。
    Device { asset: &'a str },
}

pub fn parse_image_key(key: &str) -> Option<ImageKey<'_>> {
    if let Some(rest) = key.strip_prefix("device:") {
        let asset = rest.strip_prefix("asset:")?;
        return is_plain_file_name(asset).then_some(ImageKey::Device { asset });
    }
    let rest = key.strip_prefix("remote:")?;
    let (kind, item_id) = rest.split_once(':')?;
    if !matches!(kind, "primary" | "backdrop") || item_id.is_empty() {
        return None;
    }
    Some(ImageKey::Remote { kind, item_id })
}

/// `thumb1.jpg` 这样的一层文件名：没有目录、没有父目录引用、没有空字节。
fn is_plain_file_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', '\0'])
        && !name.contains("..")
}

/// 上游的图片地址：primary 是 `Items/<id>/Images/Primary`，backdrop 是 `Backdrop/0`。
pub fn image_url(base_url: &str, key: &ImageKey<'_>) -> String {
    let base = base_url.trim_end_matches('/');
    match key {
        ImageKey::Remote { kind, item_id } => match *kind {
            "backdrop" => format!("{base}/Items/{item_id}/Images/Backdrop/0"),
            _ => format!("{base}/Items/{item_id}/Images/Primary"),
        },
        ImageKey::Device { asset } => format!("{base}/v1/assets/{asset}"),
    }
}

/// 上游取回的一张图。
pub struct FetchedImage {
    pub content_type: String,
    pub bytes: Vec<u8>,
}

/// 远端库取图。401/403/404 都当成「没有这张图」（壳回退占位，不暴露凭据状态）；
/// 连不上或 5xx 是 `Err`，调用方只记一条 warn 并回 404。
pub fn fetch_image(url: &str, token: &str) -> Result<FetchedImage, String> {
    fetch(url, &crate::remote::auth_headers(token), true)
}

/// 设备资源取图（`[[devices]].token`，非回环绑定的设备每个端点都要它）：
/// `Authorization: Bearer <token>`，**不跟随重定向**（S11）。
pub fn fetch_device_image(url: &str, token: Option<&str>) -> Result<FetchedImage, String> {
    let mut headers: Vec<(String, String)> = Vec::new();
    if let Some(token) = token.map(str::trim).filter(|token| !token.is_empty()) {
        headers.push(("Authorization".to_owned(), format!("Bearer {token}")));
    }
    fetch(url, &headers, false)
}

fn fetch(url: &str, headers: &[(String, String)], follow_redirects: bool) -> Result<FetchedImage, String> {
    let mut builder = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(3))
        .timeout(std::time::Duration::from_secs(10));
    if !follow_redirects {
        builder = builder.redirects(0);
    }
    let agent = builder.build();
    let mut request = agent.get(url);
    for (name, value) in headers {
        request = request.set(name, value);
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
    Ok(FetchedImage {
        content_type,
        bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_keys_are_remote_primary_or_backdrop_plus_device_assets() {
        let primary = parse_image_key("remote:primary:60").expect("primary");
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

        // 设备资产：`device:asset:<file>`，且 `<file>` 只能是单个文件名。
        let device = parse_image_key("device:asset:thumb1.jpg").expect("device asset");
        assert_eq!(
            image_url("http://192.168.1.20:8788/", &device),
            "http://192.168.1.20:8788/v1/assets/thumb1.jpg"
        );
        assert!(parse_image_key("device:asset:").is_none());
        assert!(parse_image_key("device:asset:../secret").is_none());
        assert!(parse_image_key("device:asset:a/b.jpg").is_none());
        assert!(parse_image_key("device:asset:..").is_none());
        assert!(parse_image_key("device:thumb:1").is_none());
    }
}
