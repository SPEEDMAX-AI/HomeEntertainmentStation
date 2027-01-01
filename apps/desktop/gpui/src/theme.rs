use gpui::{FontWeight, Hsla, rgb, rgba};

pub const DISPLAY_FONT: &str = "Doto";
pub const MICRO_FONT: &str = "Silkscreen";

pub const WHITE: u32 = 0xf5f3ed;
pub const MUTED: u32 = 0xd3d1cb;
pub const RED: u32 = 0xf04b3e;

pub fn white() -> Hsla {
    rgb(WHITE).into()
}

pub fn muted() -> Hsla {
    rgb(MUTED).into()
}

pub fn red() -> Hsla {
    rgb(RED).into()
}

pub fn line() -> Hsla {
    rgba(0xf5f3ed52).into()
}

pub const BRAND_SIZE: f32 = 43.0;
pub const NAV_SIZE: f32 = 35.0;
pub const CLOCK_SIZE: f32 = 42.0;
pub const HEADING_SIZE: f32 = 60.0;
pub const ROW_HEADING_SIZE: f32 = 44.0;
pub const CARD_TITLE_SIZE: f32 = 32.0;
pub const GAME_TITLE_SIZE: f32 = 25.0;
pub const STATUS_SIZE: f32 = 10.0;

pub const WEIGHT_BLACK: FontWeight = FontWeight::BLACK;
pub const WEIGHT_BOLD: FontWeight = FontWeight::BOLD;

