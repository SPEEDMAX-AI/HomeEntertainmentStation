//! Continue-watching thresholds (QA F-16): the rule has to look at the current progress, and a
//! short clip must not be treated as "barely started" just because its position is small.

use hes_core::Progress;

fn in_continue_row(progress: &Progress) -> bool {
    // Same predicate hes-hub uses when it builds the CONTINUE row.
    !progress.is_finished() && !progress.is_untouched()
}

#[test]
fn ten_seconds_into_a_feature_film_is_still_untouched() {
    let p = Progress::new(10_000, 7_200_000);
    assert!(p.is_untouched());
    assert!(!in_continue_row(&p));
}

#[test]
fn a_short_clip_watched_into_is_not_untouched() {
    // 5 s of a 12 s clip = 41%: the position is under 15 s, the percentage is not under 5%.
    let p = Progress::new(5_000, 12_000);
    assert!(!p.is_untouched());
    assert!(!p.is_finished());
    assert!(
        in_continue_row(&p),
        "a short clip at 41% belongs in continue watching"
    );
}

#[test]
fn finishing_and_then_rewatching_brings_the_card_back() {
    // QA F-16 repro: 11933/12000 (99.4%) is finished, so continue disappears...
    let finished = Progress::new(11_933, 12_000);
    assert!(finished.is_finished());
    assert!(!in_continue_row(&finished));

    // ...and posting a partial position afterwards brings it back. The rule is "current progress",
    // not a permanent "watched" flag.
    let rewound = Progress::new(5_000, 12_000);
    assert!(in_continue_row(&rewound));
}

#[test]
fn the_last_five_percent_counts_as_watched() {
    assert!(!Progress::new(11_399, 12_000).is_finished());
    assert!(Progress::new(11_400, 12_000).is_finished());
}
