//! Search screen model (12.0·11): the on-screen keyboard grid and the query text.
//!
//! The remote walks the grid with the D-pad and confirms with OK; a keyboard (or the Deck's
//! Steam Input keyboard mapping) types the characters straight in. Both end up in `press`.
//!
//! The grid is QWERTY, matching `docs/product/mocks/11-search-keyboard.html`: the letters on
//! three rows, then `123` / `space` / `.` / `-` / `Clear` / `Done`, and the focus opens on `Q`.
//! The keyboard only types a search query - no address, path or password ever goes through it.

use crate::appearance::metrics;
use crate::home::Step;

/// The grid is six columns wide: every row is sized in those units (the mock uses w2..w5 spans
/// for the wide keys); the caller widens the last three keys of the bottom row.
pub const COLS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Space,
    Backspace,
    /// `123` / `ABC`: swaps the letters for digits and punctuation and back.
    Digits,
    Clear,
    Submit,
}

impl Key {
    /// What the key shows on screen.
    pub fn label(self) -> String {
        match self {
            Key::Char(ch) => ch.to_ascii_uppercase().to_string(),
            Key::Space => "space".to_string(),
            Key::Backspace => "\u{232b}".to_string(),
            Key::Digits => "123".to_string(),
            Key::Clear => "Clear".to_string(),
            Key::Submit => "Done".to_string(),
        }
    }
}

/// The rows for one mode. Letters: `QWERTYUIOP` / `ASDFGHJKL` / `ZXCVBNM` + backspace, then the
/// bottom row. Digits: `1234567890` / punctuation / backspace / bottom row, where the `123` key
/// reads `ABC` instead.
const LETTER_ROWS: [&[Key]; 3] = [
    &[
        Key::Char('q'), Key::Char('w'), Key::Char('e'), Key::Char('r'), Key::Char('t'),
        Key::Char('y'), Key::Char('u'), Key::Char('i'), Key::Char('o'), Key::Char('p'),
    ],
    &[
        Key::Char('a'), Key::Char('s'), Key::Char('d'), Key::Char('f'), Key::Char('g'),
        Key::Char('h'), Key::Char('j'), Key::Char('k'), Key::Char('l'),
    ],
    &[
        Key::Char('z'), Key::Char('x'), Key::Char('c'), Key::Char('v'), Key::Char('b'),
        Key::Char('n'), Key::Char('m'), Key::Backspace,
    ],
];

const DIGIT_ROWS: [&[Key]; 3] = [
    &[
        Key::Char('1'), Key::Char('2'), Key::Char('3'), Key::Char('4'), Key::Char('5'),
        Key::Char('6'), Key::Char('7'), Key::Char('8'), Key::Char('9'), Key::Char('0'),
    ],
    &[
        Key::Char('-'), Key::Char('/'), Key::Char(':'), Key::Char('('), Key::Char(')'),
        Key::Char('&'), Key::Char('.'), Key::Char(','), Key::Char('\''),
    ],
    &[
        Key::Char('?'), Key::Char('!'), Key::Char('"'), Key::Char('#'), Key::Char('+'),
        Key::Char('='), Key::Char('_'), Key::Backspace,
    ],
];

/// The whole grid for the current mode: three rows plus the bottom row, which always holds
/// `123`/`ABC`, `space`, `.`, `-`, `Clear` and `Done`.
pub fn keyboard(digits: bool) -> Vec<Vec<Key>> {
    let mut rows: Vec<Vec<Key>> = if digits {
        DIGIT_ROWS.iter().map(|row| row.to_vec()).collect()
    } else {
        LETTER_ROWS.iter().map(|row| row.to_vec()).collect()
    };
    rows.push(vec![
        Key::Digits,
        Key::Space,
        Key::Char('.'),
        Key::Char('-'),
        Key::Clear,
        Key::Submit,
    ]);
    rows
}

pub fn key_at(row: usize, col: usize, digits: bool) -> Option<Key> {
    keyboard(digits).get(row)?.get(col).copied()
}

/// The width of the key at `(row, col)` in design px: every key is `metrics::KEY_W` wide except
/// the mock's wide keys (`mock.css` `.key.w2`..`.w5`) - the bottom row takes `180 / 828 / 120 /
/// 120 / 200 / 200` for `123` `space` `.` `-` `Clear` `Done`, and the backspace is `180`.
pub fn key_width(row: usize, col: usize) -> f32 {
    const BOTTOM: [f32; 6] = [
        metrics::KEY_W3,
        metrics::KEY_W2,
        metrics::KEY_W5,
        metrics::KEY_W5,
        metrics::KEY_W4,
        metrics::KEY_W4,
    ];
    if row == 3 {
        return BOTTOM.get(col).copied().unwrap_or(metrics::KEY_W);
    }
    // The backspace ends both letter and digit rows; it is the other `.w3` key.
    if key_at(row, col, false) == Some(Key::Backspace) {
        return metrics::KEY_W3;
    }
    metrics::KEY_W
}

/// How far a keyboard row is inset in design px (`.kb-row.mid` / `.low` stagger the QWERTY rows;
/// the first and the bottom row start flush left).
pub fn row_indent(row: usize) -> f32 {
    match row {
        1 => metrics::KEY_ROW_INDENT_MID,
        2 => metrics::KEY_ROW_INDENT_LOW,
        _ => 0.0,
    }
}

/// Moves inside the grid: up/down keep the column and clamp to the row's length, left/right stop
/// at the ends so the focus cannot be lost.
pub fn step(pos: (usize, usize), step: Step, digits: bool) -> (usize, usize) {
    let rows = keyboard(digits);
    let (row, col) = pos;
    let new_row = match step {
        Step::Up => row.saturating_sub(1),
        Step::Down => (row + 1).min(rows.len() - 1),
        _ => row,
    };
    let width = rows.get(new_row).map(|r| r.len()).unwrap_or(1);
    let new_col = match step {
        Step::Left if new_row == row => col.saturating_sub(1),
        Step::Right if new_row == row => (col + 1).min(width - 1),
        _ => col.min(width - 1),
    };
    (new_row, new_col)
}

/// The query after one key press. `Submit` leaves the query alone - the caller sends it to
/// `GET /v1/search?q=`. `Digits` also leaves it alone: the mode flag lives with the screen.
pub fn press(query: &str, key: Key) -> String {
    match key {
        Key::Char(ch) => {
            if query.chars().count() >= MAX_QUERY {
                query.to_string()
            } else {
                format!("{query}{ch}")
            }
        }
        Key::Space => {
            if query.chars().count() >= MAX_QUERY || query.is_empty() || query.ends_with(' ') {
                query.to_string()
            } else {
                format!("{query} ")
            }
        }
        Key::Backspace => {
            let mut chars: Vec<char> = query.chars().collect();
            chars.pop();
            chars.into_iter().collect()
        }
        Key::Clear => String::new(),
        Key::Digits | Key::Submit => query.to_string(),
    }
}

/// The most a search box takes; the hub ignores more anyway.
pub const MAX_QUERY: usize = 64;

/// A physical key (or the Deck's keyboard mapping) as the character it types, so typing `QA`
/// followed by Enter is the same path as walking the grid to Q, A, SEARCH.
pub fn typed(key: &str) -> Option<Key> {
    let mut chars = key.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    match ch {
        ' ' => Some(Key::Space),
        'a'..='z' | 'A'..='Z' | '0'..='9' => Some(Key::Char(ch.to_ascii_lowercase())),
        // Punctuation the digits row also carries, so a typed path never needs the grid.
        '-' | '.' | '?' | '!' | ',' | ':' | '\'' => Some(Key::Char(ch)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_is_qwerty_and_covers_what_a_remote_can_reach() {
        let rows = keyboard(false);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].len(), 10, "QWERTYUIOP");
        assert_eq!(rows[0][0], Key::Char('q'), "the focus opens on Q");
        assert_eq!(rows[1].len(), 9, "ASDFGHJKL");
        assert_eq!(rows[2].len(), 8, "ZXCVBNM plus backspace");
        assert_eq!(*rows[2].last().unwrap(), Key::Backspace);
        assert_eq!(
            rows[3],
            vec![
                Key::Digits,
                Key::Space,
                Key::Char('.'),
                Key::Char('-'),
                Key::Clear,
                Key::Submit
            ]
        );
        // Every letter is on the grid, in QWERTY order.
        let order: Vec<char> = ["qwertyuiop", "asdfghjkl", "zxcvbnm"]
            .iter()
            .flat_map(|row| row.chars())
            .collect();
        let on_grid: Vec<char> = keyboard(false)
            .iter()
            .take(3)
            .flatten()
            .filter_map(|key| match key {
                Key::Char(ch) => Some(*ch),
                _ => None,
            })
            .collect();
        assert_eq!(on_grid, order);
        // The digits mode swaps the letters for digits and punctuation.
        let digits = keyboard(true);
        assert_eq!(digits[0][0], Key::Char('1'));
        assert_eq!(digits[0].len(), 10);
        assert_eq!(*digits[2].last().unwrap(), Key::Backspace);
        assert_eq!(digits[3][0], Key::Digits, "the bottom row keeps the mode key");
        assert_eq!(Key::Submit.label(), "Done");
        assert_eq!(Key::Digits.label(), "123");
        assert_eq!(key_at(99, 99, false), None);
    }

    #[test]
    fn the_grid_focus_stays_inside_each_row() {
        assert_eq!(step((0, 0), Step::Up, false), (0, 0));
        assert_eq!(step((0, 0), Step::Left, false), (0, 0));
        assert_eq!(step((3, 5), Step::Down, false), (3, 5));
        assert_eq!(step((3, 5), Step::Right, false), (3, 5));
        assert_eq!(step((1, 1), Step::Right, false), (1, 2));
        // Down onto a shorter row clamps the column instead of falling off (row 1 has 9 cells).
        assert_eq!(step((0, 9), Step::Down, false), (1, 8));
        assert_eq!(step((0, 9), Step::Down, true), (1, 8));
        // Back up keeps a column the shorter row can hold.
        assert_eq!(step((1, 8), Step::Up, false), (0, 8));
        assert_eq!(step((3, 0), Step::Up, false), (2, 0));
    }

    #[test]
    fn typing_qa_matches_walking_to_the_keys() {
        let mut query = String::new();
        for key in [typed("q").unwrap(), typed("a").unwrap()] {
            query = press(&query, key);
        }
        assert_eq!(query, "qa", "typed keys land lower-case, as the grid sends them");
        assert_eq!(press(&query, Key::Backspace), "q");
        assert_eq!(press(&query, Key::Clear), "");
        assert_eq!(press(&query, Key::Submit), "qa");
        // A space is never the first character and never doubled.
        assert_eq!(press("", Key::Space), "");
        assert_eq!(press("qa", Key::Space), "qa ");
        assert_eq!(press("qa ", Key::Space), "qa ");
        assert_eq!(typed("ab"), None, "one keystroke is one key");
    }

    #[test]
    fn the_keys_are_the_mocks_160_by_92_with_its_wide_bottom_row() {
        // `mock.css` `.key { width: 160px; height: 92px }`, `.kb-row { gap: 12px }`,
        // `.kb { width: 1708px }`; the mock's bottom row is w3 / w2 / w5 / w5 / w4 / w4.
        assert_eq!(metrics::KEY_W, 160.0);
        assert_eq!(metrics::KEY_H, 92.0);
        let widths: Vec<f32> = (0..6).map(|col| key_width(3, col)).collect();
        assert_eq!(widths, vec![180.0, 828.0, 120.0, 120.0, 200.0, 200.0]);
        assert_eq!(key_width(2, 7), metrics::KEY_W3, "the backspace is the other w3");
        assert_eq!(key_width(1, 4), metrics::KEY_W, "a letter key is 160 wide");
        // Both modes lay out inside the mock's 1708 px keyboard: the QWERTY row and the bottom
        // row fill it exactly, the staggered rows leave room for their indent.
        for digits in [false, true] {
            for (row_index, row) in keyboard(digits).iter().enumerate() {
                let keys: f32 = (0..row.len()).map(|col| key_width(row_index, col)).sum();
                let gaps = metrics::KEY_GAP * (row.len() - 1) as f32;
                let total = row_indent(row_index) + keys + gaps;
                assert!(
                    total <= metrics::KEYBOARD_W + 0.01,
                    "row {row_index} (digits: {digits}) is {total} wide"
                );
            }
        }
        let q_row = 10.0 * metrics::KEY_W + 9.0 * metrics::KEY_GAP;
        assert_eq!(q_row, metrics::KEYBOARD_W, "10 x 160 + 9 x 12 = 1708");
        let bottom = 180.0 + 828.0 + 120.0 + 120.0 + 200.0 + 200.0 + 5.0 * metrics::KEY_GAP;
        assert_eq!(bottom, metrics::KEYBOARD_W, "the bottom row fills it too");
        assert_eq!(row_indent(1), 86.0);
        assert_eq!(row_indent(2), 162.0);
        assert_eq!(row_indent(0), 0.0);
    }
}
