//! 源错误的两类与文案（V0.2-WIRE §4、QA F-33）。
//!
//! `SourceRecord.last_error` 是一列文本（不为它加 migration），症状靠前缀区分：
//! **配置类**（连接器配置缺字段/配置错，如没有凭证）和**网络/服务类**（不应答、凭证被拒）
//! 必须读成两句不同的话，修法也不同（改配置 vs 等它回来）。
//!
//! 以前配置错也落成一句普通文本，`remote_error_kind_from` 又把它当「不应答」，于是
//! `/v1/sources` 把一个没配凭证的源说成了 `Emby is not answering`。

/// 存进 `SourceRecord.last_error` 的配置错前缀：`supervisor::describe_error` 写，
/// 这里读。
pub const CONFIG_ERROR_TAG: &str = "config";

/// 把一个连接器给出的配置错原因标成配置类错误。
pub fn config_error(detail: impl AsRef<str>) -> String {
    format!("{CONFIG_ERROR_TAG}: {}", detail.as_ref())
}

/// `last_error` 是不是一条配置类错误；是的话给出连接器写的那一句原因（去掉前缀）。
pub fn config_error_detail(stored: &str) -> Option<&str> {
    stored
        .strip_prefix(CONFIG_ERROR_TAG)
        .and_then(|rest| rest.strip_prefix(": "))
}

/// 配置类错误的文案（`SourceEntry.error`，壳的 52 屏画它）。
///
/// 和「不应答」分开：没有主按钮——重试治不了缺配置，得改 `hub.toml` / 环境变量后重启。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceConfigErrorCopy {
    pub title: String,
    pub body: String,
}

/// `items_from_last_scan` 是上一次成功扫描存下的条目数（从没有过就是 0）。失败不删条目，
/// 所以正文可以说「上次扫到的还在」，但不能编出根本没有的条数。
pub fn source_config_error_copy(
    source_name: &str,
    items_from_last_scan: usize,
    detail: &str,
) -> SourceConfigErrorCopy {
    let (title_name, body_name) = match source_name.trim() {
        "" => ("This source", "this source"),
        name => (name, name),
    };
    // 连接器的那句话自己带句号或不带：拼进正文时只留一个句号。
    let detail = detail.trim().trim_end_matches('.');
    let missing = if detail.is_empty() {
        format!("The hub is missing a setting it needs for {body_name}.")
    } else {
        format!("The hub is missing a setting it needs for {body_name}: {detail}.")
    };
    let body = if items_from_last_scan == 0 {
        format!("{missing} Nothing has been scanned from it yet.")
    } else {
        format!(
            "{missing} The {} items from the last scan are still listed, but they cannot play until the setting is fixed.",
            crate::with_thousands(items_from_last_scan)
        )
    };
    SourceConfigErrorCopy {
        title: format!("{title_name} isn’t set up yet"),
        body,
    }
}

/// 设备源（`android-tv:<deviceId>`）连不上时的文案（`FAILURE-COPY` 的「远端库 / 设备
/// 连不上」一行，`72-android-tv-failed` 那张屏）。
///
/// 标题念设备名（`[[devices]].id`），正文一句说清「电视在这张网上没应答」+ 该查什么。不是
/// 「确认后设备步骤失败」那张表（那是 `DeviceFailureCopy`，`INTENT_UNRESOLVED` 之类）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceSourceErrorCopy {
    pub title: String,
    pub body: String,
}

/// 设备源连不上的主按钮字：`POST /v1/sources/<id>/refresh` 能治（多试一次可能就回来了）。
pub const DEVICE_SOURCE_ERROR_ACTION: &str = "Try again";

pub fn device_source_error_copy(device_name: &str) -> DeviceSourceErrorCopy {
    let name = if device_name.trim().is_empty() {
        "the TV"
    } else {
        device_name.trim()
    };
    DeviceSourceErrorCopy {
        title: format!("Can\u{2019}t reach {name}"),
        body: "The TV did not answer on this network. Check that it is switched on and on the same network as this box.".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_config_tag_round_trips_and_never_matches_a_plain_error() {
        let stored = config_error("this source needs a token, or a username and password");
        assert_eq!(
            config_error_detail(&stored),
            Some("this source needs a token, or a username and password")
        );
        // 别的错误（网络类、老行、没前缀）都不是配置错。
        assert_eq!(config_error_detail("offline: 127.0.0.1:8096 unreachable"), None);
        assert_eq!(config_error_detail("something went wrong"), None);
        assert_eq!(config_error_detail("configuration error: boom"), None);
    }

    #[test]
    fn the_config_copy_names_the_missing_setting_and_invents_no_item_count() {
        let copy = source_config_error_copy(
            "emby-toml",
            0,
            "this source needs a token, or a username and password",
        );
        assert_eq!(copy.title, "emby-toml isn’t set up yet");
        assert!(
            copy.body.contains("needs a token, or a username and password"),
            "{}",
            copy.body
        );
        assert!(copy.body.contains("Nothing has been scanned"), "{}", copy.body);
        assert!(!copy.body.contains("is not answering"));

        // 已经扫到过东西的源：可以承诺条目还在，但明说放不了。
        let copy = source_config_error_copy("emby-toml", 43, "media server URL must be http or https");
        assert!(copy.body.contains("The 43 items from the last scan"), "{}", copy.body);
        assert!(copy.body.contains("cannot play"), "{}", copy.body);

        // 没名字 / 没原因也不出半截话。
        let copy = source_config_error_copy("  ", 0, "");
        assert_eq!(copy.title, "This source isn\u{2019}t set up yet");
        assert_eq!(
            copy.body,
            "The hub is missing a setting it needs for this source. Nothing has been scanned from it yet."
        );
    }

    #[test]
    fn a_device_that_did_not_answer_gets_the_reach_copy_from_the_table() {
        // F-38：设备源连不上时要有 52 文案（FAILURE-COPY「远端库 / 设备连不上」一行）。
        let copy = device_source_error_copy("tv-avd");
        assert_eq!(copy.title, "Can\u{2019}t reach tv-avd");
        assert_eq!(
            copy.body,
            "The TV did not answer on this network. Check that it is switched on and on the same network as this box."
        );
        assert_eq!(DEVICE_SOURCE_ERROR_ACTION, "Try again");

        // 没名字就退成「那台电视」，不出半截话。
        assert_eq!(device_source_error_copy("  ").title, "Can\u{2019}t reach the TV");
    }
}
