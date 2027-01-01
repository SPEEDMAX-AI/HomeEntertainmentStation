//! D10 appearance: the theme token table, the two built-in themes, and the adaptive scrim.
//!
//! A theme is tokens only - no layout (CONTRACT §1.6). Contrast is the shell's job: a user's own
//! wallpaper is never refused, a scrim derived from the wallpaper's own brightness is laid between
//! the picture and the text until the text reaches the contrast target (CONTRACT §1.6: "壁纸对比度
//! 不靠拒绍用户的图").

/// How much contrast (WCAG ratio) text must reach over the wallpaper.
pub const TEXT_CONTRAST: f32 = 4.5;

/// The token table: colours as `0xRRGGBB`, sizes in 1080p design units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    pub background: u32,
    pub surface: u32,
    pub surface_raised: u32,
    pub border: u32,
    pub text_primary: u32,
    pub text_secondary: u32,
    pub text_muted: u32,
    pub focus_ring: u32,
    pub focus_ring_width: f32,
    pub accent: u32,
    pub success: u32,
    pub warning: u32,
    pub danger: u32,
    pub info: u32,
    pub card_radius: f32,
    pub card_radius_small: f32,
    pub card_shadow_alpha: f32,
    pub scrim_base_alpha: f32,
    pub progress_track: u32,
    pub progress_fill: u32,
}

pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub tokens: Tokens,
}

const DARK: Theme = Theme {
    id: "dark",
    name: "Dark",
    tokens: Tokens {
        background: 0x0b0c0f,
        surface: 0x14161b,
        surface_raised: 0x20242c,
        border: 0x2e3440,
        text_primary: 0xf5f7fa,
        text_secondary: 0xb9c0cc,
        text_muted: 0x7b8391,
        focus_ring: 0xffffff,
        focus_ring_width: 4.0,
        accent: 0xe23b3b,
        success: 0x3fb96b,
        warning: 0xe6a23c,
        danger: 0xe2504b,
        info: 0x4c9bee,
        card_radius: 28.0,
        card_radius_small: 14.0,
        card_shadow_alpha: 0.45,
        scrim_base_alpha: 0.25,
        progress_track: 0x353b45,
        progress_fill: 0xffffff,
    },
};

const LIGHT: Theme = Theme {
    id: "light",
    name: "Light",
    tokens: Tokens {
        background: 0xf4f5f7,
        surface: 0xffffff,
        surface_raised: 0xeef0f4,
        border: 0xd3d8e0,
        text_primary: 0x11151c,
        text_secondary: 0x44505f,
        text_muted: 0x7a8593,
        focus_ring: 0x11151c,
        focus_ring_width: 4.0,
        accent: 0xc22a2a,
        success: 0x1f8f4d,
        warning: 0xa86410,
        danger: 0xb3261e,
        info: 0x1f6fd0,
        card_radius: 28.0,
        card_radius_small: 14.0,
        card_shadow_alpha: 0.25,
        scrim_base_alpha: 0.15,
        progress_track: 0xc7ccd4,
        progress_fill: 0x11151c,
    },
};

/// Both built-in themes, dark first (the default, CONTRACT §1.6).
pub const BUILTIN: [&Theme; 2] = [&DARK, &LIGHT];

/// The theme `Appearance.themeId` names; an unknown id falls back to dark rather than failing.
pub fn theme(id: &str) -> &'static Theme {
    BUILTIN
        .iter()
        .find(|theme| theme.id == id)
        .copied()
        .unwrap_or(&DARK)
}

/// Relative luminance (WCAG) of an sRGB colour given as `0xRRGGBB`.
pub fn luminance(rgb: u32) -> f32 {
    let channel = |shift: u32| {
        let raw = ((rgb >> shift) & 0xff) as f32 / 255.0;
        if raw <= 0.03928 {
            raw / 12.92
        } else {
            ((raw + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

/// WCAG contrast ratio between two luminances (1.0 .. 21.0).
pub fn contrast(a: f32, b: f32) -> f32 {
    let (light, dark) = if a > b { (a, b) } else { (b, a) };
    (light + 0.05) / (dark + 0.05)
}

/// `top` blended over `bottom` at `alpha` (0..=1).
pub fn blend(bottom: u32, top: u32, alpha: f32) -> u32 {
    let alpha = alpha.clamp(0.0, 1.0);
    let mix = |shift: u32| {
        let b = ((bottom >> shift) & 0xff) as f32;
        let t = ((top >> shift) & 0xff) as f32;
        (b + (t - b) * alpha).round().clamp(0.0, 255.0) as u32
    };
    (mix(16) << 16) | (mix(8) << 8) | mix(0)
}

/// The smallest scrim alpha (0..=1) that brings `text` to at least `target` contrast over the
/// wallpaper, where the scrim colour is blended over the wallpaper. `scrim` is the theme's dark
/// (or light) scrim colour, so this always finds an answer for legible text - the shell never has
/// to turn a user's wallpaper down.
pub fn scrim_alpha(wallpaper: u32, scrim: u32, text: u32, target: f32) -> f32 {
    let text_luminance = luminance(text);
    // 100 steps of 1% is finer than any visible difference and avoids a monotonicity assumption.
    for step in 0..=100 {
        let alpha = step as f32 / 100.0;
        let behind = luminance(blend(wallpaper, scrim, alpha));
        if contrast(text_luminance, behind) >= target {
            return alpha;
        }
    }
    1.0
}

/// The scrim alpha a theme needs over `wallpaper` for its own text colour.
pub fn wallpaper_scrim(wallpaper: u32, theme: &Theme) -> f32 {
    scrim_alpha(wallpaper, 0x000000, theme.tokens.text_primary, TEXT_CONTRAST)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_is_the_default_and_an_unknown_id_falls_back_to_it() {
        assert_eq!(theme("dark").id, "dark");
        assert_eq!(theme("light").id, "light");
        assert_eq!(theme("neon-1999").id, "dark");
        assert_eq!(BUILTIN.len(), 2);
        assert_ne!(theme("dark").tokens.background, theme("light").tokens.background);
    }

    #[test]
    fn contrast_matches_the_wcag_reference_points() {
        assert!((contrast(luminance(0xffffff), luminance(0x000000)) - 21.0).abs() < 0.01);
        assert!((contrast(luminance(0x777777), luminance(0x777777)) - 1.0).abs() < 0.01);
    }

    #[test]
    fn a_bright_wallpaper_gets_a_heavier_scrim_than_a_dark_one() {
        let white = wallpaper_scrim(0xffffff, theme("dark"));
        let black = wallpaper_scrim(0x000000, theme("dark"));
        assert!(white > 0.3, "white text over white needs a real scrim, got {white}");
        assert_eq!(black, 0.0, "white text over black needs none, got {black}");
    }

    #[test]
    fn the_scrim_always_reaches_the_text_target() {
        let text = theme("dark").tokens.text_primary;
        for wallpaper in [0x000000, 0x404040, 0x808080, 0xc0c0c0, 0xffffff, 0xf0e0a0, 0x2a6fd6] {
            let alpha = scrim_alpha(wallpaper, 0x000000, text, TEXT_CONTRAST);
            let behind = luminance(blend(wallpaper, 0x000000, alpha));
            assert!(
                contrast(luminance(text), behind) >= TEXT_CONTRAST - 0.01,
                "wallpaper {wallpaper:06x} alpha {alpha} did not reach the target"
            );
        }
    }

    #[test]
    fn blending_is_the_identity_at_zero_and_the_top_colour_at_one() {
        assert_eq!(blend(0x123456, 0xffffff, 0.0), 0x123456);
        assert_eq!(blend(0x123456, 0xffffff, 1.0), 0xffffff);
        assert_eq!(blend(0x000000, 0xffffff, 0.5), 0x808080);
    }
}
