//! D10 appearance: the one place visual tokens are defined (like `mock.css`'s `:root` block), the
//! two built-in themes, and the adaptive scrim. Nothing outside this file names a colour, a radius
//! or a type size - when the design system lands, it changes here and the skeleton stays.
//!
//! The values themselves are the provisional ones from `docs/product/mocks/mock.css`: dark graphite,
//! Doto display type, a dotted focus ring. Layout, hierarchy and focus behaviour are the final
//! spec; the pixel values will be tuned once more when the design system is frozen.
//!
//! A theme is tokens only - no layout (CONTRACT §1.6). Contrast is the shell's job: a user's own
//! wallpaper is never refused, a scrim derived from the wallpaper's own brightness is laid between
//! the picture and the text until the text reaches the contrast target.

/// How much contrast (WCAG ratio) text must reach over the wallpaper.
pub const TEXT_CONTRAST: f32 = 4.5;

/// Theme-dependent tokens: colours as `0xRRGGBB`, radii in 1080p design units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    pub background: u32,
    pub surface: u32,
    pub surface_raised: u32,
    pub text_primary: u32,
    pub text_secondary: u32,
    pub text_muted: u32,
    /// Title of a card that cannot be played: present, visibly weaker (mock `.card.inert .title`).
    pub text_idle: u32,
    pub focus_ring: u32,
    /// Alpha of the weaker ring a reachable-but-not-playable card still shows (mock `.weak`).
    pub focus_weak_alpha: f32,
    /// Accent: progress fill, the colour a play bar uses.
    pub accent: u32,
    pub success: u32,
    pub warning: u32,
    pub danger: u32,
    pub info: u32,
    /// Short reason badge on a card that cannot run.
    pub badge_background: u32,
    pub badge_text: u32,
    /// Alpha of the track a progress bar sits on.
    pub progress_track_alpha: f32,
    pub card_radius: f32,
    pub surface_radius: f32,
    pub dialog_radius: f32,
    pub ring_radius: f32,
    pub ring_width: f32,
    pub ring_offset: f32,
    pub card_shadow_alpha: f32,
    /// The scrim a wallpaper sits under before any contrast correction.
    pub scrim_base_alpha: f32,
}

pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub tokens: Tokens,
}

/// The dark theme: the default, and the one `mock.css` draws.
const DARK: Theme = Theme {
    id: "dark",
    name: "Dark",
    tokens: Tokens {
        background: 0x0b0d0e,
        surface: 0x141819,
        surface_raised: 0x16191b,
        text_primary: 0xf3f5f1,
        text_secondary: 0xc8cfcc,
        text_muted: 0xb7bebf,
        text_idle: 0xaeb6b6,
        focus_ring: 0xf0f0ec,
        focus_weak_alpha: 0.45,
        accent: 0xed3038,
        success: 0x3fb96b,
        warning: 0xe6a23c,
        danger: 0xe2504b,
        info: 0x4c9bee,
        badge_background: 0x0e1113,
        badge_text: 0xeef2f1,
        progress_track_alpha: 0.28,
        card_radius: 10.0,
        surface_radius: 12.0,
        dialog_radius: 18.0,
        ring_radius: 14.0,
        ring_width: 3.0,
        ring_offset: 5.0,
        card_shadow_alpha: 0.45,
        scrim_base_alpha: 0.25,
    },
};

const LIGHT: Theme = Theme {
    id: "light",
    name: "Light",
    tokens: Tokens {
        background: 0xf2efe8,
        surface: 0xffffff,
        surface_raised: 0xf7f5ef,
        text_primary: 0x14161c,
        text_secondary: 0x3c4249,
        text_muted: 0x5b6066,
        text_idle: 0x6e747a,
        focus_ring: 0x14161c,
        focus_weak_alpha: 0.45,
        accent: 0xd0202b,
        success: 0x1f8f4d,
        warning: 0xa86410,
        danger: 0xb3261e,
        info: 0x1f6fd0,
        badge_background: 0x0b0d0e,
        badge_text: 0xf3f5f1,
        progress_track_alpha: 0.22,
        card_radius: 10.0,
        surface_radius: 12.0,
        dialog_radius: 18.0,
        ring_radius: 14.0,
        ring_width: 3.0,
        ring_offset: 5.0,
        card_shadow_alpha: 0.25,
        scrim_base_alpha: 0.15,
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

/// Type sizes and geometry: the same in every theme (mock.css). 1080p design units.
pub mod metrics {
    // 顶栏
    pub const TOP_BAR_H: f32 = 64.0;
    pub const BRAND_SIZE: f32 = 34.0;
    pub const CLOCK_SIZE: f32 = 30.0;
    pub const TAB_SIZE: f32 = 22.0;
    pub const TAB_H: f32 = 52.0;
    pub const TAB_RADIUS: f32 = 10.0;

    // 内容行与卡片
    pub const ROW_TITLE_SIZE: f32 = 24.0;
    pub const CARD_W: f32 = 300.0;
    pub const CARD_ART_H: f32 = 156.0;
    pub const CARD_GAP: f32 = 40.0;
    pub const SCROLLER_PAD_TOP: f32 = 40.0;
    pub const SCROLLER_PAD_BOTTOM: f32 = 34.0;
    pub const CARD_TITLE_SIZE: f32 = 26.0;
    pub const CARD_SUB_SIZE: f32 = 22.0;
    pub const PROGRESS_H: f32 = 6.0;
    pub const PROGRESS_INSET: f32 = 12.0;
    pub const BADGE_SIZE: f32 = 18.0;

    // 插件 widget：比一行矮
    pub const WIDGET_BODY_H: f32 = 78.0;
    pub const WIDGET_BODY_SIZE: f32 = 30.0;

    // 空态、对话框、设置
    pub const EMPTY_TITLE_SIZE: f32 = 64.0;
    pub const EMPTY_BODY_SIZE: f32 = 32.0;
    pub const PAGE_TITLE_SIZE: f32 = 52.0;
    pub const DIALOG_TITLE_SIZE: f32 = 56.0;
    pub const DIALOG_BODY_SIZE: f32 = 32.0;
    pub const KICKER_SIZE: f32 = 24.0;
    pub const HINT_SIZE: f32 = 22.0;
    pub const KIND_SIZE: f32 = 18.0;

    // 屏幕边距
    pub const SCREEN_PAD_TOP: f32 = 22.0;
    pub const SCREEN_PAD_X: f32 = 72.0;
    pub const SCREEN_PAD_BOTTOM: f32 = 60.0;

    /// `scale(1.045)` on the focused card in the mock.
    pub const FOCUS_SCALE: f32 = 1.045;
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
    fn the_dark_theme_carries_the_mock_css_values() {
        // `docs/product/mocks/mock.css` `:root`: --bg #0b0d0e, --surface #141819, --text #f3f5f1,
        // --muted #b7bebf, --focus #f0f0ec; progress fill #ed3038 in `.prog i`.
        let dark = theme("dark").tokens;
        assert_eq!(dark.background, 0x0b0d0e);
        assert_eq!(dark.surface, 0x141819);
        assert_eq!(dark.text_primary, 0xf3f5f1);
        assert_eq!(dark.text_muted, 0xb7bebf);
        assert_eq!(dark.focus_ring, 0xf0f0ec);
        assert_eq!(dark.accent, 0xed3038);
        assert_eq!(dark.card_radius, 10.0);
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
