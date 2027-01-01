//! 内置壁纸（`V0.2-MERGE`）：字节烘进 hub 二进制，设备上不需要额外的图。
//!
//! `GET /v1/appearance/options` 列它们，`GET /v1/assets/appearance/wallpaper` 发它们——
//! 和用户自己传的 `own-*` 走同一个端点，壳只认 `appearance.wallpaper.id`（WIRE §10）。
//!
//! 出厂默认是 **mosaic**（拼贴图，用户点名要的）；`id` 为空（= v0.1 的 `Restore defaults`）
//! 也按默认壁纸解，所以「恢复默认」回到的也是 mosaic。显式选 `default` 才是那张纯色底。

/// 一张内置壁纸：id 是 `appearance.wallpaper.id` 里写的值。
pub struct BuiltinWallpaper {
    pub id: &'static str,
    pub name: &'static str,
    pub content_type: &'static str,
    pub bytes: &'static [u8],
}

/// 出厂默认壁纸的 id（`Wallpaper::default()` 用的就是它）。
pub const DEFAULT_ID: &str = "mosaic";

pub static BUILTIN: &[BuiltinWallpaper] = &[BuiltinWallpaper {
    id: DEFAULT_ID,
    name: "Mosaic",
    content_type: "image/png",
    // 拼贴底图归 hub 自己管（`apps/hub/assets/wallpaper-mosaic.png`，与设计系统那份同一张图）；
    // 打包只带 hub 自己的资产，不依赖 `apps/desktop/` 下旧壳的图。
    bytes: include_bytes!("../../../assets/wallpaper-mosaic.png"),
}];

/// `id` → 内置壁纸。`None`（老 `appearance.json` 里没有 id、或壳发来「恢复默认」）取默认那张；
/// 显式写的 id 不匹配就是 `None`（纯色底）。
pub fn builtin(id: Option<&str>) -> Option<&'static BuiltinWallpaper> {
    match id {
        None => BUILTIN.iter().find(|wallpaper| wallpaper.id == DEFAULT_ID),
        Some(id) => BUILTIN.iter().find(|wallpaper| wallpaper.id == id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_wallpaper_is_mosaic_and_its_bytes_are_a_png() {
        let wallpaper = builtin(None).expect("no id selects the default wallpaper");
        assert_eq!(wallpaper.id, "mosaic");
        assert_eq!(builtin(Some("mosaic")).map(|w| w.id), Some("mosaic"));
        assert!(wallpaper.bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "mosaic is a PNG");
        assert!(wallpaper.bytes.len() > 100_000, "the mosaic image is a real picture");
        // A flat background ("default") and an unknown id have no bytes, so the shell keeps
        // drawing the theme colour.
        assert!(builtin(Some("default")).is_none());
        assert!(builtin(Some("nope")).is_none());
    }
}
