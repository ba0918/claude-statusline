//! Display width of a line, which counts neither SGR sequences nor markers.

use crate::eaw_table::WIDE;
use crate::marker::{self, Kind};
use crate::style::{Code, Style};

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

/// The width of `…`, which an East Asian terminal draws two cells wide.
const ELLIPSIS_WIDTH: usize = 2;

/// Cuts a line to `width` cells, ending it with reset and `…`.
///
/// SGR sequences stay where they stand, so the kept text keeps its colours,
/// and no sequence or marker is cut in the middle. A cut line loses the Fable
/// slot and any cache marker whose closing half was cut; the warning-row
/// marker stays even when nothing else does.
pub(crate) fn truncate(line: &str, width: i64, style: Style) -> String {
    if i64::try_from(display_width(line)).is_ok_and(|w| w <= width) {
        return line.to_owned();
    }
    let Some(room) = usize::try_from(width).ok().filter(|&w| w >= ELLIPSIS_WIDTH) else {
        return tokens(line)
            .filter_map(|t| match t {
                Token::Marker(m) if marker::kind(m) == Some(Kind::RowWarn) => Some(m),
                Token::Marker(_) | Token::Sgr(_) | Token::Char(_) => None,
            })
            .collect();
    };
    let mut kept = Vec::new();
    let mut used = 0;
    for token in tokens(line) {
        if let Token::Char(c) = token {
            let w = char_width(c);
            if used + w + ELLIPSIS_WIDTH > room {
                break;
            }
            used += w;
        }
        kept.push(token);
    }
    let closed = kept
        .iter()
        .any(|t| matches!(t, Token::Marker(m) if marker::kind(m) == Some(Kind::CacheEnd)));
    let mut out: String = kept
        .into_iter()
        .filter(|t| match t {
            Token::Marker(m) => match marker::kind(m) {
                Some(Kind::SlotFable) => false,
                Some(Kind::CacheOpen) => closed,
                Some(Kind::CacheEnd | Kind::RowWarn) | None => true,
            },
            Token::Sgr(_) | Token::Char(_) => true,
        })
        .map(Token::text)
        .collect();
    out.push_str(style.code(Code::Reset));
    out.push('…');
    out
}

impl Token<'_> {
    /// The bytes of the token as they stand in the line.
    pub(crate) fn text(self) -> String {
        match self {
            Token::Sgr(s) | Token::Marker(s) => s.to_owned(),
            Token::Char(c) => c.to_string(),
        }
    }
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

    use crate::marker::{CACHE_END, ROW_WARN, SLOT_FABLE, cache_open};
    use crate::style::Colour;

    const TEXTS: [&str; 4] = [
        "abcdefghij",
        "日本語のテキストです",
        "📁 dotfiles │ main",
        "a│b│c│d",
    ];

    fn on() -> Style {
        Style::new(Colour::On)
    }

    fn off() -> Style {
        Style::new(Colour::Off)
    }

    #[test]
    fn a_line_that_fits_is_left_alone() {
        let line = format!("ab{SLOT_FABLE}");
        assert_eq!(truncate(&line, 2, on()), line);
    }

    #[test]
    fn a_cut_line_is_never_wider_than_the_width() {
        for text in TEXTS {
            for width in 1..=20 {
                let cut = truncate(text, width, off());
                assert!(
                    display_width(&cut) <= width as usize,
                    "{text:?} at {width}: {cut:?}"
                );
            }
        }
    }

    #[test]
    fn a_line_narrower_than_the_ellipsis_becomes_empty() {
        assert_eq!(truncate("abc", 1, on()), "");
        assert_eq!(truncate("abc", -3, on()), "");
    }

    #[test]
    fn a_cut_coloured_line_keeps_its_colours_and_ends_reset_ellipsis() {
        let line = "\x1b[97mdotfiles\x1b[0m \x1b[2m│\x1b[0m";
        assert_eq!(truncate(line, 6, on()), "\x1b[97mdotf\x1b[0m…");
        assert_eq!(truncate("abcdef", 4, off()), "ab…");
    }

    #[test]
    fn sgr_right_after_the_last_kept_character_is_kept() {
        let line = "ab\x1b[92mcdef\x1b[0m";
        assert_eq!(truncate(line, 4, on()), "ab\x1b[92m\x1b[0m…");
    }

    #[test]
    fn a_cut_line_never_holds_an_opening_cache_marker_alone() {
        let line = format!("warm \x1b[92m{}47m{CACHE_END}\x1b[0m/1h", cache_open(9.0));
        for width in 2..=12 {
            let cut = truncate(&line, width, on());
            let opens = cut.matches("cache-exp=").count();
            let ends = cut.matches(CACHE_END).count();
            assert_eq!(opens, ends, "at {width}: {cut:?}");
        }
        let kept_whole = truncate(&line, 10, on());
        assert!(kept_whole.contains("cache-exp=9"), "{kept_whole:?}");
        let cut_inside = truncate(&line, 9, on());
        assert!(cut_inside.contains("47") && !cut_inside.contains("cache-exp"));
    }

    #[test]
    fn the_fable_slot_is_dropped_from_a_cut_line() {
        let line = format!("abcdef{SLOT_FABLE}");
        assert_eq!(truncate(&line, 4, off()), "ab…");
    }

    #[test]
    fn the_warning_row_marker_survives_an_emptied_line() {
        let line = format!("{ROW_WARN}abcdef");
        assert_eq!(truncate(&line, 1, on()), ROW_WARN);
        assert_eq!(truncate(&line, 4, off()), format!("{ROW_WARN}ab…"));
    }

    #[test]
    fn markers_have_no_width() {
        let line = "a\x1b]7777;claude-statusline/1;slot=fable\x07b";
        assert_eq!(display_width(line), 2);
    }
}
