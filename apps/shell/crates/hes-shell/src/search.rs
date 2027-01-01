//! Search screen model (12.0·11): the on-screen keyboard grid and the query text.
//!
//! The remote walks the grid with the D-pad and confirms with OK; a keyboard (or the Deck's
//! Steam Input keyboard mapping) types the characters straight in. Both end up in `press`.

use crate::home::Step;

pub const ROWS: usize = 4;
pub const COLS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Space,
    Backspace,
    Clear,
    Submit,
}

impl Key {
    /// What the key shows on screen.
    pub fn label(self) -> String {
        match self {
            Key::Char(ch) => ch.to_ascii_uppercase().to_string(),
            Key::Space => "SPACE".to_string(),
            Key::Backspace => "DEL".to_string(),
            Key::Clear => "CLEAR".to_string(),
            Key::Submit => "SEARCH".to_string(),
        }
    }
}

/// The 4 x 10 grid: lower-case letters, then digits, then the four function keys.
const KEYBOARD: [[Key; COLS]; ROWS] = [
    [
        Key::Char('a'), Key::Char('b'), Key::Char('c'), Key::Char('d'), Key::Char('e'),
        Key::Char('f'), Key::Char('g'), Key::Char('h'), Key::Char('i'), Key::Char('j'),
    ],
    [
        Key::Char('k'), Key::Char('l'), Key::Char('m'), Key::Char('n'), Key::Char('o'),
        Key::Char('p'), Key::Char('q'), Key::Char('r'), Key::Char('s'), Key::Char('t'),
    ],
    [
        Key::Char('u'), Key::Char('v'), Key::Char('w'), Key::Char('x'), Key::Char('y'),
        Key::Char('z'), Key::Char('0'), Key::Char('1'), Key::Char('2'), Key::Char('3'),
    ],
    [
        Key::Char('4'), Key::Char('5'), Key::Char('6'), Key::Char('7'), Key::Char('8'),
        Key::Char('9'), Key::Space, Key::Backspace, Key::Clear, Key::Submit,
    ],
];

pub fn key_at(row: usize, col: usize) -> Option<Key> {
    KEYBOARD.get(row)?.get(col).copied()
}

/// The grid never wraps: moving off an edge stays put, so the focus cannot be lost.
pub fn step(pos: (usize, usize), step: Step) -> (usize, usize) {
    let (row, col) = pos;
    match step {
        Step::Up => (row.saturating_sub(1), col),
        Step::Down => ((row + 1).min(ROWS - 1), col),
        Step::Left => (row, col.saturating_sub(1)),
        Step::Right => (row, (col + 1).min(COLS - 1)),
    }
}

/// The query after one key press. `Submit` leaves the query alone - the caller sends it to
/// `GET /v1/search?q=`.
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
        Key::Submit => query.to_string(),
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
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_holds_what_a_remote_can_reach() {
        let letters: Vec<char> = KEYBOARD
            .iter()
            .flatten()
            .filter_map(|key| match key {
                Key::Char(ch) => Some(*ch),
                _ => None,
            })
            .collect();
        for ch in 'a'..='z' {
            assert!(letters.contains(&ch), "{ch} missing from the grid");
        }
        for ch in '0'..='9' {
            assert!(letters.contains(&ch), "{ch} missing from the grid");
        }
        for key in [Key::Space, Key::Backspace, Key::Clear, Key::Submit] {
            assert!(KEYBOARD.iter().flatten().any(|k| *k == key), "{key:?} missing");
        }
        assert_eq!(key_at(3, 9), Some(Key::Submit));
        assert_eq!(key_at(99, 99), None);
    }

    #[test]
    fn the_grid_focus_stays_inside() {
        assert_eq!(step((0, 0), Step::Up), (0, 0));
        assert_eq!(step((0, 0), Step::Left), (0, 0));
        assert_eq!(step((3, 9), Step::Down), (3, 9));
        assert_eq!(step((3, 9), Step::Right), (3, 9));
        assert_eq!(step((1, 1), Step::Right), (1, 2));
        assert_eq!(step((1, 1), Step::Up), (0, 1));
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
}