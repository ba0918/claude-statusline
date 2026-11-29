//! Display width of a line, which counts neither SGR sequences nor markers.

use crate::eaw_table::WIDE;

const BEL: char = '\x07';
const MARKER_START: &str = "\x1b]7777;";

/// One piece of a line: something drawn, or a sequence that draws nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Token<'a> {
    /// `ESC [` digits and `;`, then `m`.
    Sgr(&'a str),
    /// `ESC ] 7777 ;` up to and including `BEL`.
    Marker(&'a str),
    Char(char),
}

/// Splits a line into its SGR sequences, markers and characters.
pub(crate) fn tokens(line: &str) -> impl Iterator<Item = Token<'_>> {
    let mut rest = line;
    std::iter::from_fn(move || {
        let first = rest.chars().next()?;
        let (token, taken) = escape(rest).unwrap_or((Token::Char(first), first.len_utf8()));
        rest = &rest[taken..];
        Some(token)
    })
}

/// The SGR sequence or marker `s` starts with, and its length in bytes.
fn escape(s: &str) -> Option<(Token<'_>, usize)> {
    if let Some(body) = s.strip_prefix("\x1b[") {
        let params = body.find(|c: char| !(c.is_ascii_digit() || c == ';'))?;
        let len = 2 + params + 1;
        return body[params..]
            .starts_with('m')
            .then(|| (Token::Sgr(&s[..len]), len));
    }
    if s.starts_with(MARKER_START) {
        let len = s.find(BEL)? + BEL.len_utf8();
        return Some((Token::Marker(&s[..len]), len));
    }
    None
}

/// The cells a character takes: 2 for East Asian Width W, F or A, else 1.
pub(crate) fn char_width(c: char) -> usize {
    let cp = u32::from(c);
    let wide = WIDE
        .binary_search_by(|&(lo, hi)| {
            if hi < cp {
                std::cmp::Ordering::Less
            } else if lo > cp {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok();
    if wide { 2 } else { 1 }
}

/// The width of a line in terminal cells.
pub fn display_width(line: &str) -> usize {
    tokens(line)
        .map(|t| match t {
            Token::Char(c) => char_width(c),
            Token::Sgr(_) | Token::Marker(_) => 0,
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_ascii_counts_one_per_character() {
        assert_eq!(display_width("main"), 4);
    }

    #[test]
    fn sgr_sequences_have_no_width() {
        assert_eq!(display_width("\x1b[92mmain\x1b[0m"), 4);
    }

    #[test]
    fn wide_and_ambiguous_characters_count_two() {
        assert_eq!(display_width("📁"), 2);
        assert_eq!(display_width("│"), 2);
        assert_eq!(display_width("日本語"), 6);
    }

    #[test]
    fn markers_have_no_width() {
        let line = "a\x1b]7777;claude-statusline/1;slot=fable\x07b";
        assert_eq!(display_width(line), 2);
    }
}
