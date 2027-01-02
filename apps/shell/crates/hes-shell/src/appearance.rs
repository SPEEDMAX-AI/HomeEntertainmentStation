//! D10 appearance: the one place visual tokens are defined (the Rust side of `speed.css`'s `:root`
//! block), the two built-in themes, and the adaptive scrim. Nothing outside this file names a
//! colour, a radius or a type size - when the design system changes, it changes here and the
//! skeleton stays.
//!
//! Values come from the Speed Design System (`apps/web-launcher-mock/design-system/speed.css`) as
//! the field checklist in `docs/product/mocks/README.md` spells out; the dark theme and the light
//! theme are both read off that sheet. Alpha variants of a colour are an alpha field next to it
//! (CSS writes `rgba(255,255,255,0.11)`), so adding a token is one field plus its literal.
//!
//! A theme is tokens only - no layout (CONTRACT §1.6). Contrast is the shell's job: a user's own
//! wallpaper is never refused, a scrim derived from the wallpaper's own brightness is laid between
//! the picture and the text until the text reaches the contrast target.

/// How much contrast (WCAG ratio) text must reach over the wallpaper.
pub const TEXT_CONTRAST: f32 = 4.5;

/// Designer `100`–`103`: the lock screen lays a dark veil over the wallpaper before anything is
/// written on it - the frame puts it at 90–96 %, which is what makes the muted prompt readable.
/// Same black as the adaptive scrim, only much heavier.
pub const LOCK_VEIL_ALPHA: f32 = 0.92;

/// The top bar on its own has no panel (`speed.css` `.tv-top` is a bare flex row), so it sits on
/// whatever the wallpaper is behind it. `docs/product/mocks/mock.css` puts `--mock-veil` at 80 %
/// of the design system's scrim colour over the whole picture for exactly that reason; the shell
/// lays the same veil under the bar, in the theme's own scrim RGB (`--scrim` is the theme's
/// `background` in both themes), so `text_primary` and `text_secondary` reach `TEXT_CONTRAST`
/// over a bright wallpaper too.
pub const TOP_BAR_VEIL_ALPHA: f32 = 0.80;

/// R4 #38: `media.css .screen.backdrop` veils the detail page's artwork with a gradient of
/// `--bg` - `color-mix(--bg 58%, transparent)` at the top, 76 % at 46 %, 94 % at the bottom.
/// `linear_gradient` takes two stops, and interpolating the two ends puts that middle stop at
/// 74.6 %, within 1.5 % of the CSS - which is why the shell writes the veil as its two ends and
/// not as the CSS's three stops.
pub const DETAIL_VEIL_TOP_ALPHA: f32 = 0.58;
pub const DETAIL_VEIL_BOTTOM_ALPHA: f32 = 0.94;

/// Theme-dependent tokens: colours as `0xRRGGBB` with an alpha field where the design system
/// makes a colour translucent, radii and box geometry in 1080p design units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    // -- surfaces
    pub background: u32,
    pub surface: u32,
    /// Dropdowns and raised controls (`--dropdown-bg`).
    pub surface_raised: u32,
    pub input_bg: u32,
    /// Translucent panel (`--panel`), drawn over a blur of `panel_blur`.
    pub panel: u32,
    pub panel_alpha: f32,
    pub panel_blur: f32,

    // -- ink
    pub text_primary: u32,
    pub text_secondary: u32,
    pub text_muted: u32,
    /// Title of a card that cannot be played: present, visibly weaker (mock `.card.inert .title`).
    pub text_idle: u32,

    // -- lines
    pub border: u32,
    pub border_alpha: f32,
    pub border_strong: u32,
    pub border_strong_alpha: f32,
    pub panel_border: u32,
    pub panel_border_alpha: f32,
    /// Track a bar sits on (`--track-bg`).
    pub track_bg: u32,
    pub track_bg_alpha: f32,

    // -- focus
    /// The dot-matrix bracket ink (`--bracket-ink`); focus is carried by the bracket, not a scale.
    pub focus_ring: u32,
    /// Alpha of the weaker bracket a reachable-but-not-playable card still shows.
    pub focus_weak_alpha: f32,
    /// Fill and ink of a focused key or pill (`--pill-active` / `--pill-active-ink`): the lock
    /// screen's focused key and the on-screen keyboard's focused key both take this fill under
    /// their brackets (mock `.key.focus`). The design system's active-choice pill is a *fill*,
    /// not only the brackets.
    pub pill_active: u32,
    pub pill_active_ink: u32,

    // -- status and accent
    /// Accent (`--accent`): "this is it" - the active tab dot, the active search entry, playback
    /// progress.
    pub accent: u32,
    pub success: u32,
    pub warning: u32,
    pub danger: u32,
    /// Error text and the offline status dot (`--status-err-ink`).
    pub danger_ink: u32,

    // -- badges and progress
    /// Short reason badge on a card that cannot run: translucent chip over the artwork.
    pub badge_background: u32,
    pub badge_background_alpha: f32,
    pub badge_blur: f32,
    pub badge_text: u32,
    /// Alpha of the track a progress bar sits on.
    pub progress_track_alpha: f32,

    // -- shape
    pub card_radius: f32,
    /// Rows and choices.
    pub surface_radius: f32,
    pub dialog_radius: f32,
    /// The scrim a wallpaper sits under before any contrast correction (`--scrim`).
    pub scrim_base_alpha: f32,
}

pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub tokens: Tokens,
}

/// The dark theme: the default, and the one `speed.css` draws first (Dark + Speed Red).
const DARK: Theme = Theme {
    id: "dark",
    name: "Dark",
    tokens: Tokens {
        background: 0x0b0c0c,
        surface: 0x131615,
        surface_raised: 0x141817,
        input_bg: 0x0d0f0e,
        panel: 0x101312,
        panel_alpha: 0.88,
        panel_blur: 20.0,
        text_primary: 0xf2f1ec,
        text_secondary: 0xb3b6b2,
        text_muted: 0x7e827f,
        text_idle: 0xb3b6b2,
        border: 0xffffff,
        border_alpha: 0.11,
        border_strong: 0xffffff,
        border_strong_alpha: 0.24,
        panel_border: 0xffffff,
        panel_border_alpha: 0.13,
        track_bg: 0xffffff,
        track_bg_alpha: 0.09,
        focus_ring: 0xf2f1ec,
        focus_weak_alpha: 0.45,
        pill_active: 0xeaeae5,
        pill_active_ink: 0x111312,
        accent: 0xc7102c,
        success: 0x7ad49b,
        warning: 0xe0a33a,
        danger: 0xe0314b,
        danger_ink: 0xf05268,
        badge_background: 0x0c0d0c,
        badge_background_alpha: 0.78,
        badge_blur: 10.0,
        badge_text: 0xf2f1ec,
        progress_track_alpha: 0.28,
        card_radius: 12.0,
        surface_radius: 14.0,
        dialog_radius: 18.0,
        scrim_base_alpha: 0.16,
    },
};

const LIGHT: Theme = Theme {
    id: "light",
    name: "Light",
    tokens: Tokens {
        background: 0xf3f2ee,
        surface: 0xeae8e2,
        surface_raised: 0xf8f7f3,
        input_bg: 0xffffff,
        panel: 0xf8f7f3,
        panel_alpha: 0.88,
        panel_blur: 20.0,
        text_primary: 0x141615,
        text_secondary: 0x4a4d4b,
        text_muted: 0x757976,
        text_idle: 0x4a4d4b,
        border: 0x121413,
        border_alpha: 0.12,
        border_strong: 0x121413,
        border_strong_alpha: 0.26,
        panel_border: 0x121413,
        panel_border_alpha: 0.14,
        track_bg: 0x121413,
        track_bg_alpha: 0.11,
        focus_ring: 0x141615,
        focus_weak_alpha: 0.45,
        pill_active: 0x141615,
        pill_active_ink: 0xf5f4f0,
        accent: 0xc7102c,
        success: 0x1f9d55,
        warning: 0xa86410,
        danger: 0xc7102c,
        danger_ink: 0xb80f29,
        badge_background: 0x0c0d0c,
        badge_background_alpha: 0.78,
        badge_blur: 10.0,
        badge_text: 0xf2f1ec,
        progress_track_alpha: 0.22,
        card_radius: 12.0,
        surface_radius: 14.0,
        dialog_radius: 18.0,
        scrim_base_alpha: 0.16,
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

/// Type sizes and geometry: the same in every theme (speed.css + mock.css). 1080p design units.
pub mod metrics {
    // 顶栏：44 的上边距 + 76 的栏，内容从 148 开始
    pub const TOP_BAR_TOP: f32 = 44.0;
    pub const TOP_BAR_H: f32 = 76.0;
    pub const TOP_BAR_INSET_X: f32 = 88.0;
    /// 顶栏项之间的间距。窄窗口（比 16:9 更窄）里先缩到 `_MIN`，让时钟留在右边距以内。
    pub const TOP_BAR_GAP: f32 = 24.0;
    pub const TOP_BAR_GAP_MIN: f32 = 12.0;
    pub const TOP_BAR_INSET_X_MIN: f32 = 24.0;
    /// 品牌 logo 的方框（speed.css `.tv-brand img` 是 44，壳沿用 `BRAND_SIZE + 14`）。
    pub const TOP_BAR_LOGO: f32 = 48.0;
    /// Tab / Search 项左右的内边距。
    pub const TOP_BAR_CHIP_PAD: f32 = 10.0;
    /// 状态点与它右边文字之间的间距。
    pub const TOP_BAR_STATUS_GAP: f32 = 10.0;
/// 26 design px between the bar's two named entries `Search` and `Settings` (`mock.css`: "same
/// icon + label shape, 26 px apart", owner decision 2027-01-01, R4 #6).
pub const TOP_BAR_ENTRY_GAP: f32 = 26.0;
    /// 顶栏字符串按字号乘这个比例估宽，是字宽的上界：`STATION` 实测约 0.66 em，其余更窄。
    /// 宽度按 F-37 的算法写死在 `top_bar` 里，不靠文字度量，估宽只会偏大、不会偏小。
    pub const TOP_BAR_ADVANCE: f32 = 0.68;
    pub const BRAND_SIZE: f32 = 34.0;
    pub const CLOCK_SIZE: f32 = 26.0;
    /// Tab 是纯文字 + 活动项下方的 accent 圆点，没有 chip、没有圆角。
    pub const TAB_SIZE: f32 = 22.0;
    pub const TAB_ACTIVE_DOT: f32 = 6.0;
    pub const SEARCH_LABEL_SIZE: f32 = 20.0;
    /// 行标题右侧的数字（只写数字，不写单位）。
    pub const ROW_META_SIZE: f32 = 20.0;
    /// 顶栏那颗状态点的直径（speed.css `.ok-dot` / `.off-dot`）。
    pub const STATUS_DOT: f32 = 8.0;

    // 内容行与卡片
    // P1-6（外部视觉设计评审 2027-01-01，design system README “Type roles”）：**Doto 只用于三处**——
    // 字标（`STATION`，34）、时钟（26）和每屏至多一个 hero；**行标题不用 Doto**。内容行标题是
    // Instrument Sans 500、自然大小写、28 px、`--ink`；右侧计数 20 px、`--ink-2`。
    pub const FAMILY_DOT: &str = "Doto";
    pub const FAMILY_TITLE: &str = "Instrument Sans";
    /// R4 #37: the mock's `body` is `--font-serif` - NType 82, which is Nothing's and cannot be
    /// redistributed, falling back to the **Libre Caslon Condensed** the design system ships under
    /// the OFL for exactly this role. The shell's root family is Instrument Sans (P1-6), so the one
    /// paragraph the mock draws in the body voice - the detail page's synopsis - names it.
    pub const FAMILY_BODY: &str = "Libre Caslon Condensed";
    pub const ROW_TITLE_SIZE: f32 = 28.0;
    pub const CARD_W: f32 = 300.0;
    pub const CARD_ART_H: f32 = 156.0;

    /// Design 12.0·12 / `media.css` `.wall`: six equal columns of `1fr` 64 apart, rows 26 apart, the
    /// grid 22 below the heading. A wall card sizes itself from its column (`width: auto`) and its
    /// art is a 2:3 poster of that width - so the wall cards are **not** `CARD_W` wide, while a home
    /// row keeps the 300-wide 16:9 card of `01-home.html` whatever shape the row is.
    pub const WALL_COLUMNS: usize = 6;
    pub const WALL_GAP_X: f32 = 64.0;
    pub const WALL_GAP_Y: f32 = 26.0;
    pub const WALL_TOP: f32 = 22.0;
    /// `aspect-ratio: 2 / 3` (`media.css .wall .art.poster`).
    pub const POSTER_ASPECT: f32 = 1.5;
    pub const CARD_GAP: f32 = 40.0;
    pub const SCROLLER_PAD_TOP: f32 = 30.0;
    pub const SCROLLER_PAD_BOTTOM: f32 = 18.0;
    pub const SCROLLER_PAD_TOP_DENSE: f32 = 16.0;
    pub const CARD_TITLE_SIZE: f32 = 23.0;
    pub const CARD_TITLE_SIZE_DENSE: f32 = 21.0;
    /// R4 #43 (UI gate, QA `shots-v2`): a card's title is clamped to **two** lines and the
    /// subtitle is pushed below whatever the title took. One line keeps the 30 px box a
    /// single-line title always had (`CARD_TITLE_H`), so a single-line card does not move.
    pub const CARD_TITLE_LINES: usize = 2;
    pub const CARD_SUB_SIZE: f32 = 19.0;
    /// P1-8: the size of the monogram a card without artwork centres in its tile, and the dot that
    /// stands in when the label has no letter or digit to show. The tile is the art box itself now
    /// (surface + hairline), so there is no inner plate to size.
    pub const PLACEHOLDER_INITIAL_SIZE: f32 = 34.0;
    pub const PLACEHOLDER_GLYPH: f32 = 8.0;

    /// F-37: a home row is laid out at a height written down here rather than measured, so the
    /// scroll offset (arithmetic on these numbers) and the drawing cannot disagree. The two text
    /// lines get these boxes; both leave room for a line of that size.
    pub const ROW_HEAD_H: f32 = 40.0;
    pub const CARD_TEXT_GAP: f32 = 8.0;
    pub const CARD_TITLE_H: f32 = 30.0;
    pub const CARD_SUB_H: f32 = 26.0;

    /// P1-13 (visual design review 2027-01-01) + mock `50-live-rows` / `51-live-channels`
    /// (`live.css`): a live channel card has no poster, so its art box carries the stroked TV
    /// icon and the channel number the hub sent, and its second line is a readable programme line
    /// instead of a muted footnote.
    ///
    /// The icon is the mock's 24-unit `lv-ico` viewBox at 62 px: a screen body (`rect 3,5 18x12`,
    /// radius 2) and a stand (`M12 17 v3` neck, `M8.5 20 h7` base), stroked at 1.6 units.
    pub const LIVE_ICON: f32 = 62.0;
    pub const LIVE_ICON_VIEWBOX: f32 = 24.0;
    pub const LIVE_ICON_STROKE: f32 = 1.6;
    /// R4 #56 (manager, `shots-signoff-afd8513/01-01-home-top.png`): the row-end view-all card is
    /// the mock's `va` variant (`live.css .va-art` / `.va-ico`, `Card.jsx` `variant: 'va'`), not a
    /// card without art - a dashed `--border-strong` box with the stroked chevron
    /// (`M9.5 5 l7 7 -7 7` in a 24-unit box) at 54 px in `--ink-2`. It never draws a letter.
    pub const VIEW_ALL_ICON: f32 = 54.0;
    pub const VIEW_ALL_ICON_VIEWBOX: f32 = 24.0;
    pub const VIEW_ALL_ICON_STROKE: f32 = 1.8;
    /// `live.css .lv-num`: top-left inside the art box at 16 / 12, 22 px.
    pub const LIVE_NUMBER_SIZE: f32 = 22.0;
    pub const LIVE_NUMBER_INSET_X: f32 = 16.0;
    pub const LIVE_NUMBER_INSET_Y: f32 = 12.0;
    /// `live.css .card.lv .sub`: the programme line is 21 px where an ordinary card's sub is 19,
    /// and the review's floor for it is 20 px. Its line box is the 2 px taller for it, so the row
    /// block (`card_sub_h`) and the card still end at the same height.
    pub const LIVE_SUB_SIZE: f32 = 21.0;
    pub const LIVE_SUB_H: f32 = 28.0;
    /// How far the list is inset from the top of its viewport, so the focus brackets (12 design
    /// units outside a card) of the first row are not clipped.
    pub const LIST_INSET_TOP: f32 = 16.0;
    pub const PROGRESS_H: f32 = 6.0;
    pub const PROGRESS_INSET: f32 = 14.0;
    pub const BADGE_SIZE: f32 = 18.0;

    // 插件 widget：比一行矮
    pub const WIDGET_BODY_H: f32 = 84.0;
    pub const WIDGET_BODY_H_DENSE: f32 = 70.0;
    pub const WIDGET_BODY_SIZE: f32 = 30.0;
    pub const WIDGET_BODY_SIZE_DENSE: f32 = 26.0;
    /// Widget 的名称是块内的一个小标签。
    pub const WIDGET_LABEL_SIZE: f32 = 21.0;

    // 空态、对话框、设置
    pub const EMPTY_TITLE_SIZE: f32 = 64.0;
    pub const EMPTY_BODY_SIZE: f32 = 32.0;
    pub const PAGE_TITLE_SIZE: f32 = 52.0;
    pub const DIALOG_TITLE_SIZE: f32 = 54.0;
    pub const DIALOG_BODY_SIZE: f32 = 32.0;
    pub const KICKER_SIZE: f32 = 20.0;
    pub const HINT_SIZE: f32 = 22.0;
    pub const KIND_SIZE: f32 = 18.0;

    // 详情页的简介（`media.css` `.detail-overview`）
    /// The detail column's own gap between title, meta line, synopsis, Play row and seasons.
    pub const DETAIL_COLUMN_GAP: f32 = 16.0;
    /// The mock's `.actions { margin-top: 24px }`; the detail column already gaps
    /// `DETAIL_COLUMN_GAP` between its children, so the Play row carries the other 8. It is also
    /// what keeps the 12 px focus bracket (`BRACKET_INSET_LG`) of the Play button off the line
    /// above it.
    pub const DETAIL_PLAY_MT: f32 = 8.0;
    /// R4 #37: 26 px, `line-height: 1.5` (39), `max-width: 860px`, `--ink-2`. The row's prose said
    /// "condensed serif, line-height 24 px"; `media.css` is what that prose was reading from, and
    /// the CSS says 26 px on a 1.5 line - so 39 is the line box, not 24.
    pub const DETAIL_OVERVIEW_SIZE: f32 = 26.0;
    pub const DETAIL_OVERVIEW_LINE_H: f32 = 39.0;
    pub const DETAIL_OVERVIEW_MAX_W: f32 = 860.0;

    // 屏幕边距
    /// The viewport height every metric is written against: `ui_scale` is the live height over this,
/// so the shell always has `DESIGN_H` design units of height to lay out in whatever the window is.
pub const DESIGN_H: f32 = 1080.0;

pub const SCREEN_PAD_TOP: f32 = 148.0;
    /// 没有顶栏的设置页从这里开始。
    pub const SCREEN_PAD_TOP_NO_BAR: f32 = 88.0;
    pub const SCREEN_PAD_X: f32 = 88.0;
    pub const SCREEN_PAD_BOTTOM: f32 = 60.0;

    // 焦点：设计系统的四角点阵半包边（`bk bk-lg` 卡片/面板/对话框，`bk` 按钮/选项），
    // 不靠 scale - 焦点完全由包边承担。
    pub const BRACKET_ARM_LG: f32 = 32.0;
    pub const BRACKET_ARM: f32 = 15.0;
    pub const BRACKET_GRID_LG: f32 = 8.0;
    pub const BRACKET_GRID: f32 = 5.0;
    /// Dot **radius** (CSS `radial-gradient(circle, ink 1.5px, ...)`).
    pub const BRACKET_DOT_LG: f32 = 2.2;
    pub const BRACKET_DOT: f32 = 1.5;
    /// How far **outside** the element the corner box starts (`tl { left:-8px; top:-8px }`).
    pub const BRACKET_INSET_LG: f32 = 12.0;
    pub const BRACKET_INSET: f32 = 8.0;

    // On-screen keyboard (11-search-keyboard): `mock.css` `.kb` / `.key`.
    /// A key: 160 x 92 design px (`.key`), 12 apart in a row (`.kb-row`), rows 14 apart (`.kb`).
    pub const KEY_W: f32 = 160.0;
    pub const KEY_H: f32 = 92.0;
    pub const KEY_GAP: f32 = 12.0;
    pub const KEY_ROW_GAP: f32 = 14.0;
    /// The mock's wide keys (`.key.w2`..`.key.w5`): `space` is `w2`, `123` and `⌫` are `w3`,
    /// `Clear` and `Done` are `w4`, `.` and `-` are `w5`.
    pub const KEY_W2: f32 = 828.0;
    pub const KEY_W3: f32 = 180.0;
    pub const KEY_W4: f32 = 200.0;
    pub const KEY_W5: f32 = 120.0;
    /// The width the mock lays the keyboard out to (`.kb { width: 1708px }`): the QWERTY row
    /// and the bottom row fill it exactly.
    pub const KEYBOARD_W: f32 = 1708.0;
    /// `.kb-row.mid { padding-left: 86px }` / `.low { padding-left: 162px }`.
    pub const KEY_ROW_INDENT_MID: f32 = 86.0;
    pub const KEY_ROW_INDENT_LOW: f32 = 162.0;
    /// The key label (`.key { font-size: 30px }`).
    pub const KEY_LABEL_SIZE: f32 = 30.0;
}

/// R4 #76: the search-result caption scrim (`mock.css .screen.search .card::before`).
///
/// The mock layers a vertical `--bg` ramp over the caption block (nothing at the art's bottom
/// edge, 72 % behind the title, 88 % from the kind line down) under a horizontal mask that fades
/// the band's outer 5 % to nothing. A local band per result card, not a screen veil: Mosaic is
/// dark on average (49.9) with bright patches (128), and `.kind` (`--ink-3`) is what the adaptive
/// scrim never covered - `--ink-3` on a 133/255 patch is about 1:1.
///
/// gpui's `linear_gradient` takes two stops, so the mock's four stops are drawn as three straight
/// sections that meet at exactly the mock's values (`from_fraction`, `from_alpha`, `to_fraction`,
/// `to_alpha`). The mask has no gpui equivalent either: it is laid out as a strip of
/// `SEARCH_SCRIM_FEATHER` on each side at the ramp's mean - the same numbers, no new colour.
///
/// R4 #76 amendment (design `5bb9ae2`): the band runs `SEARCH_SCRIM_TAIL` past the caption block
/// and fades to nothing across that tail. Sections 0..3 are fractions of the caption block; the
/// fourth is the tail itself (its own box, 0.88 -> 0) - the band over the words is untouched, and
/// its bottom edge is a fade instead of a rectangle.
pub const SEARCH_SCRIM_SECTIONS: [(f32, f32, f32, f32); 4] = [
    (0.0, 0.0, 0.40, 0.72),
    (0.40, 0.72, 0.71, 0.88),
    (0.71, 0.88, 1.0, 0.88),
    (0.0, 0.88, 1.0, 0.0),
];
/// How far the band runs past the caption block, fading to nothing: the mock's 24 px tail
/// (caption block 77, tail end 101).
pub const SEARCH_SCRIM_TAIL: f32 = 24.0;
/// `mask-image: linear-gradient(90deg, transparent 0, currentColor 5%, currentColor 95%,
/// transparent 100%)`: the 5 % of the band that fades to nothing on each side, laid out as
/// `(fraction of the band, mask alpha)` strips - three steps where the mock has a continuous
/// ramp, ascending from the outside in.
pub const SEARCH_SCRIM_FEATHER: [(f32, f32); 3] = [(0.0167, 0.15), (0.0167, 0.45), (0.0167, 0.8)];
/// The mock's side overhang: `left: -24px; right: -24px`.
pub const SEARCH_SCRIM_OVERHANG: f32 = 24.0;

/// The alpha one caption-scrim strip paints: the vertical stop's alpha times the horizontal
/// mask's.
pub fn search_scrim_alpha(stop_alpha: f32, mask_alpha: f32) -> f32 {
    (stop_alpha * mask_alpha).clamp(0.0, 1.0)
}

/// P1-13 + #17: the ink a live card writes its programme line in. `live.css` puts `now.title` on
/// `--ink-2` and the "no programme info" stand-in one step below it on `--ink-3`; the review
/// called the build's muted pair faint, so both lines move up one step and keep the step between
/// them: `now.title` is `--ink` (`text_primary`), the stand-in `--ink-2` (`text_secondary`).
/// `text_muted` (`--ink-3`) is never a live card's line.
pub fn live_line_ink(tokens: &Tokens, has_programme: bool) -> u32 {
    if has_programme {
        tokens.text_primary
    } else {
        tokens.text_secondary
    }
}

/// P1-13: the height a card's second line takes, so a home row's block height and its cards agree
/// (`metrics::LIVE_SUB_H` for a live card's 21 px programme line, `metrics::CARD_SUB_H` otherwise).
pub fn card_sub_h(live: bool) -> f32 {
    if live {
        metrics::LIVE_SUB_H
    } else {
        metrics::CARD_SUB_H
    }
}

/// R4 #43: the box a card's title takes for the number of lines it measured at its card width,
/// clamped to `CARD_TITLE_LINES`. A one-line title keeps `CARD_TITLE_H` (30) - the box it had
/// before the clamp - and a two-line one takes the second line's worth on top of it, which is what
/// pushes the subtitle down instead of letting the second line draw over it.
pub fn card_title_h(lines: usize) -> f32 {
    metrics::CARD_TITLE_H * lines.clamp(1, metrics::CARD_TITLE_LINES) as f32
}

/// One corner of the design system's focus mark (`speed.css` `.bk` / `.bk-lg`): an L of dots on a
/// `grid` pitch, inside a corner box `arm` square. Returns the dot **centres** inside that box.
///
/// The first dot sits at `grid / 2` (the CSS paints the dots as a `radial-gradient` of
/// `grid x grid` tiles, so each dot is centred in its tile), and the two arms are `arm x grid`
/// and `grid x arm`: `1 + arm/grid` dots in total, the corner dot shared.
///
/// The corner box itself sits **outside** the element by `inset` (`tl { left:-8px; top:-8px }`;
/// large `-12px`), which the caller applies.
pub fn bracket_geometry(arm: f32, grid: f32) -> Vec<(f32, f32)> {
    let count = ((arm / grid).round() as usize).max(1);
    let mut dots = Vec::with_capacity(count + 1);
    for index in 0..=count {
        dots.push((index as f32 * grid + grid / 2.0, grid / 2.0));
    }
    for index in 1..=count {
        dots.push((grid / 2.0, index as f32 * grid + grid / 2.0));
    }
    dots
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

/// P2-23: which picture the root element paints. The design system's factory default is Mosaic in
/// both versions (`docs/product/mocks/README.md` appearance rule 7, `VISUAL-REVIEW-RESPONSE`
/// P2-23), so a shell the hub has served no wallpaper bytes for - a v0.1 hub has no appearance
/// asset at all - still sits on Mosaic rather than a flat colour. Bytes the hub served for the
/// current appearance always win.
pub fn wallpaper_or_default<'a>(
    served: Option<&'a std::path::Path>,
    mosaic: &'a std::path::Path,
) -> &'a std::path::Path {
    served.unwrap_or(mosaic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_search_caption_scrim_is_transparent_at_its_top_and_never_opaque() {
        // R4 #76, the mock's own numbers (`mock.css .screen.search .card::before`): nothing at the
        // caption block's top edge, 72 % behind the title, 88 % from the kind line down, and never
        // opaque - the wallpaper stays behind the caption.
        assert_eq!(SEARCH_SCRIM_SECTIONS[0], (0.0, 0.0, 0.40, 0.72));
        assert_eq!(SEARCH_SCRIM_SECTIONS[1], (0.40, 0.72, 0.71, 0.88));
        assert_eq!(SEARCH_SCRIM_SECTIONS[2], (0.71, 0.88, 1.0, 0.88));
        // The tail past the caption block fades the 0.88 it ends on down to nothing (design
        // `5bb9ae2`): the band's last row is transparent, not a rectangle edge.
        assert_eq!(SEARCH_SCRIM_SECTIONS[3], (0.0, 0.88, 1.0, 0.0));
        assert_eq!(SEARCH_SCRIM_SECTIONS[3].1, SEARCH_SCRIM_SECTIONS[2].3, "the tail starts where the block ends");
        assert_eq!(SEARCH_SCRIM_SECTIONS[3].3, 0.0, "and reaches nothing at its end");
        assert!(SEARCH_SCRIM_TAIL > 0.0);
        // The sections meet: no seam between one section's end and the next one's start.
        for pair in SEARCH_SCRIM_SECTIONS[..3].windows(2) {
            assert_eq!(pair[0].2, pair[1].0, "stops line up");
            assert_eq!(pair[0].3, pair[1].1, "alphas line up");
        }
        for (_, from, _, to) in SEARCH_SCRIM_SECTIONS {
            assert!(from < 1.0 && to <= 1.0);
        }
        // The horizontal feather only ever lowers a stop's alpha, down to nothing at the outer edge.
        assert_eq!(search_scrim_alpha(0.88, 0.0), 0.0);
        assert_eq!(search_scrim_alpha(0.88, 1.0), 0.88);
        // The feather covers the mock's 5 % of the band on each side, ascending outward-in.
        let covered: f32 = SEARCH_SCRIM_FEATHER.iter().map(|(fraction, _)| fraction).sum();
        assert!((covered - 0.05).abs() < 0.002, "the mask's 5 % on each side");
        for pair in SEARCH_SCRIM_FEATHER.windows(2) {
            assert!(pair[0].1 < pair[1].1, "the strips lighten towards the edge");
            assert!(pair[1].1 < 1.0, "even the innermost strip is below the full stop");
        }
        assert!(
            search_scrim_alpha(0.88, SEARCH_SCRIM_FEATHER[2].1) < 0.88,
            "an edge strip is lighter than the stop it carries"
        );
    }

    #[test]
    fn dark_is_the_default_and_an_unknown_id_falls_back_to_it() {
        assert_eq!(theme("dark").id, "dark");
        assert_eq!(theme("light").id, "light");
        assert_eq!(theme("neon-1999").id, "dark");
        assert_eq!(BUILTIN.len(), 2);
        assert_ne!(theme("dark").tokens.background, theme("light").tokens.background);
    }

    #[test]
    fn the_dark_theme_carries_the_speed_design_system_values() {
        // `apps/web-launcher-mock/design-system/speed.css` + the README checklist:
        // --bg #0B0C0C, --surface #131615, --ink #F2F1EC, --ink-3 #7E827F, --bracket-ink #F2F1EC,
        // --accent #C7102C, --r-card 12px, --panel rgba(16,19,18,.88).
        let dark = theme("dark").tokens;
        assert_eq!(dark.background, 0x0b0c0c);
        assert_eq!(dark.surface, 0x131615);
        assert_eq!(dark.text_primary, 0xf2f1ec);
        assert_eq!(dark.text_muted, 0x7e827f);
        assert_eq!(dark.focus_ring, 0xf2f1ec);
        assert_eq!(dark.accent, 0xc7102c);
        assert_eq!(dark.card_radius, 12.0);
        assert_eq!((dark.panel, dark.panel_alpha), (0x101312, 0.88));
        assert_eq!(dark.border_alpha, 0.11);
        assert_eq!(dark.scrim_base_alpha, 0.16);
        // Light mode is read off the same sheet, so the two must stay distinct.
        assert_ne!(theme("light").tokens.background, dark.background);
        assert_eq!(theme("light").tokens.focus_ring, 0x141615);
    }

    #[test]
    fn the_pill_active_pair_is_the_design_systems_light_and_dark_values() {
        // P1-15 / P2-22 (visual design review 2027-01-01): mock `100`-`103` `.key.focus` and the
        // on-screen keyboard's `.key.focus` are the `--pill-active` fill with `--pill-active-ink`
        // digits. Both themes read off `speed.css`: dark #EAEAE5 on #111312, light #141615 on
        // #F5F4F0.
        let dark = theme("dark").tokens;
        assert_eq!(dark.pill_active, 0xeaeae5);
        assert_eq!(dark.pill_active_ink, 0x111312);
        let light = theme("light").tokens;
        assert_eq!(light.pill_active, 0x141615);
        assert_eq!(light.pill_active_ink, 0xf5f4f0);
        for sheet in BUILTIN {
            let tokens = sheet.tokens;
            // The pair has to differ from the key's resting pair, or the fill is what the review
            // saw: a focused key painted the same dark as the pad around it.
            assert_ne!(tokens.pill_active, tokens.surface, "{} focused key fill", sheet.id);
            assert_ne!(tokens.pill_active_ink, tokens.text_primary, "{} focused key ink", sheet.id);
            // And the label stays legible on the fill the shell paints (`TEXT_CONTRAST`).
            let ratio = contrast(luminance(tokens.pill_active), luminance(tokens.pill_active_ink));
            assert!(ratio >= TEXT_CONTRAST, "{} focused key ink contrast: {ratio}", sheet.id);
        }
    }

    #[test]
    fn the_focus_bracket_is_an_l_of_dots_on_the_design_systems_grid() {
        // 32px arm on an 8px grid: the corner dot plus 4 along each arm, centred in their tiles.
        let large = bracket_geometry(metrics::BRACKET_ARM_LG, metrics::BRACKET_GRID_LG);
        assert_eq!(large.len(), 9);
        assert_eq!(large[0], (4.0, 4.0), "first dot at grid/2, not at 0");
        assert_eq!(large[4], (36.0, 4.0), "the arm runs 32px out: 4 + 4 * 8");
        assert_eq!(large[8], (4.0, 36.0));
        // 15px arm on a 5px grid.
        let small = bracket_geometry(metrics::BRACKET_ARM, metrics::BRACKET_GRID);
        assert_eq!(small.len(), 7);
        assert_eq!(small[0], (2.5, 2.5));
        assert_eq!(small[3], (17.5, 2.5));
        // Every dot sits on the pitch and no dot is repeated.
        for window in small.windows(2) {
            assert_ne!(window[0], window[1]);
        }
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
    fn the_root_paints_mosaic_until_the_hub_serves_a_wallpaper() {
        let mosaic = std::path::Path::new("/art/wallpaper-mosaic.png");
        let served = std::path::Path::new("/art/wallpaper-9f2c41ab.img");
        // No bytes from the hub: the Mosaic default, never "nothing".
        assert_eq!(wallpaper_or_default(None, mosaic), mosaic);
        // Bytes from the hub take priority, whatever the appearance names.
        assert_eq!(wallpaper_or_default(Some(served), mosaic), served);
    }

    #[test]
    fn blending_is_the_identity_at_zero_and_the_top_colour_at_one() {
        assert_eq!(blend(0x123456, 0xffffff, 0.0), 0x123456);
        assert_eq!(blend(0x123456, 0xffffff, 1.0), 0xffffff);
        assert_eq!(blend(0x000000, 0xffffff, 0.5), 0x808080);
    }

    #[test]
    fn the_top_bar_veil_keeps_what_is_written_on_it_readable() {
        // The bar sits straight on the wallpaper (`speed.css` `.tv-top` has no panel of its own),
        // so the veil of the theme's scrim colour is what carries the ink - in both themes.
        for sheet in BUILTIN {
            for wallpaper in [0x000000, 0x404040, 0x808080, 0xc0c0c0, 0xffffff, 0xf0e0a0, 0x2a6fd6] {
                let behind = luminance(blend(wallpaper, sheet.tokens.background, TOP_BAR_VEIL_ALPHA));
                let primary = contrast(luminance(sheet.tokens.text_primary), behind);
                let secondary = contrast(luminance(sheet.tokens.text_secondary), behind);
                assert!(
                    primary >= TEXT_CONTRAST,
                    "{} clock over {wallpaper:06x}: {primary}",
                    sheet.id
                );
                assert!(
                    secondary >= TEXT_CONTRAST,
                    "{} status over {wallpaper:06x}: {secondary}",
                    sheet.id
                );
            }
        }
        // And why the clock is the ink colour and not the muted one: muted never gets there over a
        // veiled bright wallpaper, which is the R3 defect QA saw.
        let dark = theme("dark").tokens;
        let bright = luminance(blend(0xffffff, dark.background, TOP_BAR_VEIL_ALPHA));
        assert!(contrast(luminance(dark.text_muted), bright) < TEXT_CONTRAST);
    }

    #[test]
    fn a_live_cards_programme_line_and_no_programme_line_are_readable_ink() {
        // P1-13 + #17: the review saw "No programme info" tiny and faint. Neither live line may be
        // the muted ink, the programme line is the brighter of the two, and both reach the text
        // contrast target on the theme's own card surface.
        for sheet in BUILTIN {
            let tokens = &sheet.tokens;
            let now = live_line_ink(tokens, true);
            let none = live_line_ink(tokens, false);
            assert_eq!(now, tokens.text_primary, "{} programme line", sheet.id);
            assert_eq!(none, tokens.text_secondary, "{} no-programme line", sheet.id);
            for ink in [now, none] {
                assert_ne!(ink, tokens.text_muted, "{} live line is muted", sheet.id);
                let ratio = contrast(luminance(ink), luminance(tokens.surface));
                assert!(ratio >= TEXT_CONTRAST, "{} {ink:06x} on the card surface: {ratio}", sheet.id);
            }
        }
    }

    #[test]
    fn a_live_card_line_is_at_least_twenty_px_and_has_its_own_line_box() {
        // The review's floor: the programme line and the no-programme line are >= 20 px.
        assert!(metrics::LIVE_SUB_SIZE >= 20.0, "programme line got {}", metrics::LIVE_SUB_SIZE);
        assert!(metrics::LIVE_NUMBER_SIZE >= 20.0, "channel number got {}", metrics::LIVE_NUMBER_SIZE);
        // The taller line takes a taller box, and `card_sub_h` is what says so - the row block
        // height and the card must not disagree (F-37).
        assert_eq!(card_sub_h(true), metrics::LIVE_SUB_H);
        assert_eq!(card_sub_h(false), metrics::CARD_SUB_H);
        assert!(metrics::LIVE_SUB_H > metrics::CARD_SUB_H);
        // The icon is the mock's 62 px `lv-ico` square, a 24-unit viewBox at 1.6 units of stroke.
        assert_eq!(metrics::LIVE_ICON, 62.0);
        assert_eq!(metrics::LIVE_ICON_VIEWBOX, 24.0);
        assert_eq!(metrics::LIVE_ICON_STROKE, 1.6);
    }

    #[test]
    fn the_type_roles_are_doto_for_the_wordmark_and_clock_and_instrument_sans_everywhere_else() {
        // P1-6 (visual design review): the family names are the design system's `@font-face` names -
        // a typo here and gpui silently falls back to the platform sans, which is the build the
        // review looked at.
        assert_eq!(metrics::FAMILY_DOT, "Doto");
        assert_eq!(metrics::FAMILY_TITLE, "Instrument Sans");
        assert_eq!(metrics::FAMILY_BODY, "Libre Caslon Condensed");
        // Doto keeps the two sizes the README names: the wordmark (34) and the clock (26).
        assert_eq!(metrics::BRAND_SIZE, 34.0);
        assert_eq!(metrics::CLOCK_SIZE, 26.0);
        // Row heads are Instrument Sans 500 at 28 px, the count beside them 20 px and no smaller.
        assert_eq!(metrics::ROW_TITLE_SIZE, 28.0);
        assert!(metrics::ROW_META_SIZE >= 20.0, "count got {}", metrics::ROW_META_SIZE);
    }

    #[test]
    fn a_card_title_box_is_one_line_for_one_line_and_two_lines_for_a_wrap() {
        // R4 #43 (UI gate): one title line keeps the 30 px box a single-line card always had, so a
        // single-line card does not move; a title that wraps takes the second line's worth, which
        // is what pushes the subtitle down instead of letting the second line draw over it.
        assert_eq!(metrics::CARD_TITLE_LINES, 2);
        assert_eq!(card_title_h(1), metrics::CARD_TITLE_H);
        assert_eq!(card_title_h(2), metrics::CARD_TITLE_H * 2.0);
        // The clamp holds: no fourth line, and no zero-line box.
        assert_eq!(card_title_h(4), card_title_h(2));
        assert_eq!(card_title_h(0), card_title_h(1));
    }

    #[test]
    fn the_detail_overview_is_media_css_26_on_a_1_5_line_and_860_wide() {
        // R4 #37: the review row said "condensed serif, 24 px" - `media.css .detail-overview` is
        // what it was describing, and the CSS is 26 px at `line-height: 1.5`, clamped to 860.
        assert_eq!(metrics::DETAIL_OVERVIEW_SIZE, 26.0);
        assert_eq!(
            metrics::DETAIL_OVERVIEW_LINE_H,
            metrics::DETAIL_OVERVIEW_SIZE * 1.5
        );
        assert_eq!(metrics::DETAIL_OVERVIEW_MAX_W, 860.0);
    }

    #[test]
    fn the_detail_veil_runs_from_media_css_58_to_94_and_clears_the_play_bracket() {
        // R4 #38: `.screen.backdrop`'s veil is `--bg` 58 % at the top and 94 % at the bottom, and
        // its middle stop (76 % at 46 %) is what a two-stop gpui gradient interpolates to.
        assert_eq!(DETAIL_VEIL_TOP_ALPHA, 0.58);
        assert_eq!(DETAIL_VEIL_BOTTOM_ALPHA, 0.94);
        let middle = DETAIL_VEIL_TOP_ALPHA + (DETAIL_VEIL_BOTTOM_ALPHA - DETAIL_VEIL_TOP_ALPHA) * 0.46;
        assert!((middle - 0.76).abs() < 0.02, "middle stop is {middle}, CSS says 0.76");
        // The Play row carries `.actions { margin-top: 24px }` over the column's own gap, and the
        // 12 px bracket must land above the line that precedes it, not on it.
        let mock_actions_mt = 24.0;
        assert_eq!(metrics::DETAIL_PLAY_MT + metrics::DETAIL_COLUMN_GAP, mock_actions_mt);
        assert!(
            mock_actions_mt > metrics::BRACKET_INSET_LG,
            "the Play bracket would land on the line above"
        );
    }
}
