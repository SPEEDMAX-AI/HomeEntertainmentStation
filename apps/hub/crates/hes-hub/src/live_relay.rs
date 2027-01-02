//! `stream: "hub"` 的直播中转（V0.2-WIRE §1，A4）：频道字节经
//! `GET /v1/media/<session>/stream` 由 hub 取，**不落盘、不转码**，只是把请求头带上。
//!
//! 为什么需要中转：国内源大量要 `Referer`/UA，有的绑定 IP；这些头只能由 hub 带（播放器读的是
//! hub 的流地址，源地址不在壳或播放器手里）。源要什么头写在 `POST /v1/sources` 的 `config`
//! （即 `SourceRecord.options`）里：`userAgent`（或 `user_agent`）与 `referer`；没配就只发 hub
//! 自己的 UA（同直播连接器拉清单时的那个），不编 Referer。

/// 拉清单/代取字节时 hub 自己的 User-Agent（与 `hes-connectors::live::HttpFetcher` 一致）。
pub const HUB_USER_AGENT: &str = "HomeEntertainmentStation/0.2";

/// 中转一个直播频道时要带的请求头。`options` 是这个源的配置（没有源记录就传 `None`）。
pub fn relay_headers(options: Option<&serde_json::Value>) -> Vec<(String, String)> {
    let text = |keys: &[&str]| -> Option<String> {
        let options = options?;
        keys.iter().find_map(|key| {
            options
                .get(*key)
                .and_then(|value| value.as_str())
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
        })
    };

    let mut headers = vec![(
        "User-Agent".to_owned(),
        text(&["userAgent", "user_agent"]).unwrap_or_else(|| HUB_USER_AGENT.to_owned()),
    )];
    if let Some(referer) = text(&["referer", "Referer"]) {
        headers.push(("Referer".to_owned(), referer));
    }
    headers
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_source_without_headers_still_identifies_the_hub() {
        // 不发一个假的 Referer：没有就是没有。
        assert_eq!(
            relay_headers(None),
            vec![("User-Agent".to_owned(), HUB_USER_AGENT.to_owned())]
        );
        assert_eq!(
            relay_headers(Some(&json!({"epgUrl": "http://provider/epg.xml"}))),
            vec![("User-Agent".to_owned(), HUB_USER_AGENT.to_owned())]
        );
    }

    #[test]
    fn configured_user_agent_and_referer_are_sent() {
        let options = json!({ "userAgent": "VLC/3.0", "referer": "http://provider/" });
        assert_eq!(
            relay_headers(Some(&options)),
            vec![
                ("User-Agent".to_owned(), "VLC/3.0".to_owned()),
                ("Referer".to_owned(), "http://provider/".to_owned()),
            ]
        );
        // 空白值不算配置。
        let blank = json!({ "userAgent": "   ", "user_agent": "VLC/3.0" });
        assert_eq!(
            relay_headers(Some(&blank)),
            vec![("User-Agent".to_owned(), "VLC/3.0".to_owned())]
        );
    }
}
