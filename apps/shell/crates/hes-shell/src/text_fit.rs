//! R4 #43: how many lines a card title takes in the box it is drawn in.
//!
//! The card's title box height has to be the height the text element will really take, or the
//! row block cuts the second line off. gpui measures text itself, but only inside an element it
//! owns; what it will not hand out is the wrapped line count as a number, so the wrap is done here
//! over the width of one character at a time - the same font and size the card draws with. It is a
//! greedy word wrap, the rule every text engine uses on a Latin title, with a character-level
//! fall-back for a title with no spaces to break at (CJK).

/// How many lines `text` wraps to inside `max_width`, where `width_of` measures a run of that text
/// at the card's font and size. An empty string still takes one line.
pub fn wrapped_lines(text: &str, max_width: f32, width_of: &dyn Fn(&str) -> f32) -> usize {
    let mut lines = 1usize;
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() {
            let mut candidate = String::with_capacity(line.len() + 1 + word.len());
            candidate.push_str(&line);
            candidate.push(' ');
            candidate.push_str(word);
            if width_of(&candidate) <= max_width {
                line = candidate;
                continue;
            }
            lines += 1;
            line.clear();
        }
        // A word that does not fit on a line of its own breaks by character: a CJK title has no
        // spaces at all, and one long unbroken word has to break somewhere.
        for ch in word.chars() {
            line.push(ch);
            if line.chars().count() > 1 && width_of(&line) > max_width {
                lines += 1;
                line.clear();
                line.push(ch);
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every character 10 wide, so the arithmetic in these tests is readable.
    fn ten_a_char(text: &str) -> f32 {
        text.chars().count() as f32 * 10.0
    }

    #[test]
    fn a_title_that_fits_inside_the_box_stays_on_one_line() {
        assert_eq!(wrapped_lines("Short Title", 200.0, &ten_a_char), 1);
        assert_eq!(wrapped_lines("Short Title", 110.0, &ten_a_char), 1, "exactly 110 wide");
        assert_eq!(wrapped_lines("", 200.0, &ten_a_char), 1, "nothing still takes a line");
    }

    #[test]
    fn a_title_one_word_too_long_wraps_at_the_last_space_that_fits() {
        // `Americans stuck in cuba speak out` is 33 characters; at 250 wide the greedy wrap takes
        // `Americans stuck in cuba` (24 with its spaces) and leaves `speak out` on the second line.
        assert_eq!(wrapped_lines("Americans stuck in cuba speak out", 250.0, &ten_a_char), 2);
        // A box that fits the whole title keeps it on one line.
        assert_eq!(wrapped_lines("Americans stuck in cuba speak out", 400.0, &ten_a_char), 1);
        // A narrow box takes more lines, not a different rule.
        assert_eq!(wrapped_lines("Americans stuck in cuba speak out", 120.0, &ten_a_char), 4);
    }

    #[test]
    fn a_title_with_no_spaces_breaks_by_character() {
        // A CJK title has nothing to break at, so it breaks on the characters themselves.
        let title = "一二三四五六七八九十";
        assert_eq!(wrapped_lines(title, 50.0, &ten_a_char), 2);
        assert_eq!(wrapped_lines(title, 150.0, &ten_a_char), 1, "ten characters at 10 = 100");
    }
}
