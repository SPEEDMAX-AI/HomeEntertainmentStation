//! Motion tokens from `docs/product/mocks/design-system/MOTION-SOUND.md` (V0.2-MERGE).
//!
//! The numbers live here so the drawing code and the tests read the same source, and so the §2.5
//! fallback is one place: a backend that does not tick turns every duration into 0 ms and these
//! functions then hand back the end state.

/// Designer cancelled the card scale (`FOCUS_SCALE = 1.0`): the focus does not grow, the four
/// corner dots come in.
pub const FOCUS_SCALE: f32 = 1.0;

/// `FOCUS_POP = SpringConfig::new(520, 26, 1.0)`.
pub const FOCUS_POP_STIFFNESS: f32 = 520.0;
pub const FOCUS_POP_DAMPING: f32 = 26.0;
pub const FOCUS_POP_MASS: f32 = 1.0;

/// `ROW_SCROLL = SpringConfig::new(260, 30, 1.0)`.
pub const ROW_SCROLL_STIFFNESS: f32 = 260.0;
pub const ROW_SCROLL_DAMPING: f32 = 30.0;
pub const ROW_SCROLL_MASS: f32 = 1.0;

/// `PAGE_FADE = 340 ms ease_out_quint`,整页 `opacity 0→1` 加 `translateY 16→0`。
pub const PAGE_FADE_MS: u64 = 340;
pub const PAGE_FADE_OFFSET: f32 = 16.0;

/// 浮层：快捷菜单、对话框、控制条、字幕/音轨列表。
pub const OVERLAY_IN_MS: u64 = 180;
pub const OVERLAY_OUT_MS: u64 = 120;
pub const OVERLAY_OFFSET: f32 = 24.0;

/// Where the corner dots rest and where they start: the inset is measured outwards, so the pop
/// goes from the wider `(8, 14)` to the static `(12, 8)` for the large and the small bracket.
pub const BRACKET_INSET_LARGE: f32 = 8.0;
pub const BRACKET_INSET_SMALL: f32 = 14.0;
pub const BRACKET_REST_LARGE: f32 = 12.0;
pub const BRACKET_REST_SMALL: f32 = 8.0;

/// What one frame of the focus pop looks like: `s` is the spring's value, clamped to `0..=1.1` per
/// the design, and both the dots' opacity and the inset use `min(s, 1)`. `large` picks the pair of
/// insets. `None` means the animation does not run (the §2.5 fallback): the end state.
pub fn focus_pop(sample: Option<f32>, large: bool) -> (f32, f32) {
    let rest = if large { BRACKET_REST_LARGE } else { BRACKET_REST_SMALL };
    let start = if large { BRACKET_INSET_LARGE } else { BRACKET_INSET_SMALL };
    let Some(sample) = sample else {
        return (1.0, rest);
    };
    let s = sample.clamp(0.0, 1.1).min(1.0);
    (s, start + (rest - start) * s)
}

/// The page fade's two values for a linear progress `t` in `0..=1`: opacity and how far the page
/// still sits below its place. Without an animation (`None`) the page is already in place.
pub fn page_fade(progress: Option<f32>) -> (f32, f32) {
    let Some(progress) = progress else {
        return (1.0, 0.0);
    };
    let eased = ease_out_quint(progress.clamp(0.0, 1.0));
    (eased, PAGE_FADE_OFFSET * (1.0 - eased))
}

/// `ROW_SCROLL = SpringConfig::new(260, 30, 1.0)`: the spring a home row slides on when its cards
/// shift sideways (F-44) - `(stiffness, damping, mass)`, the numbers the old shell scrolled with.
pub fn row_scroll_spring() -> (f32, f32, f32) {
    (ROW_SCROLL_STIFFNESS, ROW_SCROLL_DAMPING, ROW_SCROLL_MASS)
}

/// How far into `OVERLAY_IN` an overlay is, `0..=1`, or `None` once the 180 ms are up. The drawing
/// code attaches the animation element only while this says `Some`: one left on screen freezes at
/// whatever the last frame left it, which is the trap `PAGE_FADE` fell into.
pub fn overlay_in_progress(elapsed_ms: u64) -> Option<f32> {
    (elapsed_ms < OVERLAY_IN_MS).then(|| elapsed_ms as f32 / OVERLAY_IN_MS as f32)
}

/// The same for `OVERLAY_OUT` (120 ms): the overlay is still on screen while this says `Some`, on
/// its way out. `overlay(Some(1.0 - t))` gives the frame - full opacity and no offset at `t = 0`,
/// gone at the end.
pub fn overlay_out_progress(elapsed_ms: u64) -> Option<f32> {
    (elapsed_ms < OVERLAY_OUT_MS).then(|| elapsed_ms as f32 / OVERLAY_OUT_MS as f32)
}

/// `OVERLAY_IN` / `OVERLAY_OUT` for an overlay that hides itself on a timer rather than on a key:
/// the playback control bar is on screen from the last key until `hide_at` (5 s, V0.2-WIRE §2).
/// Given how many milliseconds are left of that window it says `Some(false)` while the overlay is
/// entering, `Some(true)` while it is leaving, and `None` in between - when it is simply up.
pub fn timed_overlay_motion(left_ms: i64, visible_ms: u64) -> Option<bool> {
    if left_ms <= 0 {
        return None;
    }
    let elapsed = visible_ms as i64 - left_ms;
    if elapsed < OVERLAY_IN_MS as i64 {
        Some(false)
    } else if left_ms <= OVERLAY_OUT_MS as i64 {
        Some(true)
    } else {
        None
    }
}

/// `ease_out_quint` as in gpui, kept here so the fallback and the drawing agree.
pub fn ease_out_quint(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(5)
}

/// An overlay slides the same way in and out (`MOTION-SOUND.md`): the panel fades and rises from
/// `OVERLAY_OFFSET`, the scrim fades in.
pub fn overlay(progress: Option<f32>) -> (f32, f32) {
    let Some(progress) = progress else {
        return (1.0, 0.0);
    };
    let eased = ease_out_quint(progress.clamp(0.0, 1.0));
    (eased, OVERLAY_OFFSET * (1.0 - eased))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_focus_pop_comes_in_from_the_wide_inset_and_lands_on_the_rest_inset() {
        // Start of the spring: invisible, still wide.
        assert_eq!(focus_pop(Some(0.0), true), (0.0, BRACKET_INSET_LARGE));
        // Overshoot past 1.1 is clamped, and opacity/inset both use min(s, 1).
        assert_eq!(focus_pop(Some(1.4), true), (1.0, BRACKET_REST_LARGE));
        assert_eq!(focus_pop(Some(1.4), false), (1.0, BRACKET_REST_SMALL));
        // Half way there.
        let (opacity, inset) = focus_pop(Some(0.5), true);
        assert!((opacity - 0.5).abs() < 0.001);
        assert!((inset - 10.0).abs() < 0.001, "halfway between 8 and 12");
        // No animation running: the end state (designer §2.5 fallback).
        assert_eq!(focus_pop(None, true), (1.0, BRACKET_REST_LARGE));
        assert_eq!(focus_pop(None, false), (1.0, BRACKET_REST_SMALL));
        assert_eq!(FOCUS_SCALE, 1.0, "the design cancelled the card scale");
    }

    #[test]
    fn a_small_bracket_pops_as_well_and_both_land_on_the_static_inset() {
        // F-45: the ring takes the node's own bracket, so both inset pairs have to be wired - the
        // large one for cards and rows (8 -> 12), the small one for buttons and choices (14 -> 8).
        // Either way the rest inset is the one the static bracket drew, or the ring would jump as
        // the pop settles.
        assert_eq!(focus_pop(None, true).1, crate::appearance::metrics::BRACKET_INSET_LG);
        assert_eq!(focus_pop(None, false).1, crate::appearance::metrics::BRACKET_INSET);
        let (opacity, inset) = focus_pop(Some(0.0), false);
        assert_eq!((opacity, inset), (0.0, BRACKET_INSET_SMALL));
        let (_, half) = focus_pop(Some(0.5), false);
        assert!((half - 11.0).abs() < 0.001, "halfway between 14 and 8, got {half}");
        // A call site that passes the large bracket for a small node would land 4 px out.
        assert_ne!(focus_pop(Some(0.5), false).1, focus_pop(Some(0.5), true).1);
    }

    #[test]
    fn the_row_scroll_spring_is_the_token_and_the_overlay_durations_open_and_close_a_window() {
        // F-44: `ROW_SCROLL` 260 / 30 / 1.0 and `OVERLAY_IN` 180 ms / `OVERLAY_OUT` 120 ms are
        // wired, not just declared.
        assert_eq!(row_scroll_spring(), (260.0, 30.0, 1.0));
        // `OVERLAY_IN`: running from the first frame, over when the token's duration is up.
        assert_eq!(overlay_in_progress(0), Some(0.0));
        assert_eq!(overlay_in_progress(90), Some(0.5));
        assert_eq!(overlay_in_progress(179), Some(179.0 / 180.0));
        assert_eq!(overlay_in_progress(180), None);
        assert_eq!(overlay_in_progress(400), None);
        // `OVERLAY_OUT`: the shorter window, and the frame is the in frame run backwards.
        assert_eq!(overlay_out_progress(0), Some(0.0));
        assert_eq!(overlay_out_progress(60), Some(0.5));
        assert_eq!(overlay_out_progress(120), None);
        let (opacity, rise) = overlay(Some(1.0 - 0.0));
        assert_eq!((opacity, rise), (1.0, 0.0), "up and in place at the start of the out window");
        let (opacity, rise) = overlay(Some(1.0 - overlay_out_progress(119).unwrap()));
        assert!(opacity < 0.05 && rise > 23.0, "and nearly gone by the end: {opacity} {rise}");
        assert!(OVERLAY_OUT_MS < OVERLAY_IN_MS, "an overlay leaves faster than it arrives");
    }

    #[test]
    fn a_timed_overlay_enters_at_the_start_and_leaves_in_the_last_120_ms() {
        // F-46: the playback control bar's 5 s window, read off its `hide_at`.
        const VISIBLE: u64 = 5000;
        assert_eq!(timed_overlay_motion(5000, VISIBLE), Some(false), "just shown: entering");
        assert_eq!(timed_overlay_motion(5000 - 179, VISIBLE), Some(false));
        assert_eq!(timed_overlay_motion(5000 - 180, VISIBLE), None, "the in window is over");
        assert_eq!(timed_overlay_motion(1000, VISIBLE), None, "up and not moving");
        assert_eq!(timed_overlay_motion(121, VISIBLE), None);
        assert_eq!(timed_overlay_motion(120, VISIBLE), Some(true), "the last 120 ms: leaving");
        assert_eq!(timed_overlay_motion(1, VISIBLE), Some(true));
        assert_eq!(timed_overlay_motion(0, VISIBLE), None, "hidden");
        assert_eq!(timed_overlay_motion(-50, VISIBLE), None, "past the end");
        // A key resets `hide_at`, so the bar enters again from the top.
        assert_eq!(timed_overlay_motion(5000, VISIBLE), Some(false));
    }

    #[test]
    fn the_page_fade_and_the_overlay_both_end_where_they_start_from() {
        assert_eq!(page_fade(None), (1.0, 0.0));
        assert_eq!(page_fade(Some(0.0)), (0.0, PAGE_FADE_OFFSET));
        let (opacity, offset) = page_fade(Some(1.0));
        assert!((opacity - 1.0).abs() < 0.001);
        assert!(offset.abs() < 0.001);
        let (opacity, offset) = page_fade(Some(0.5));
        assert!(opacity > 0.5, "ease out: most of the fade happens early");
        assert!(offset > 0.0 && offset < PAGE_FADE_OFFSET);

        assert_eq!(overlay(None), (1.0, 0.0));
        assert_eq!(overlay(Some(0.0)), (0.0, OVERLAY_OFFSET));
        assert!((overlay(Some(1.0)).0 - 1.0).abs() < 0.001);
        assert_eq!(PAGE_FADE_MS, 340);
        assert_eq!((OVERLAY_IN_MS, OVERLAY_OUT_MS), (180, 120));
    }
}
