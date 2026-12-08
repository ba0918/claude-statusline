//! The markers the output carries for the claude-mods mod (`docs/spec/mod-markers.md`).

use crate::format;
use crate::input::ModMarkers;
use crate::text::{Token, tokens};

/// `ESC ] 7777 ; claude-statusline/1 ;`, the part every marker starts with.
const PREFIX: &str = "\x1b]7777;claude-statusline/1;";

/// Where the mod may insert the Fable allowance; ends every uncut budget line.
pub const SLOT_FABLE: &str = "\x1b]7777;claude-statusline/1;slot=fable\x07";
/// The first characters of the command's warning row.
pub const ROW_WARN: &str = "\x1b]7777;claude-statusline/1;row=warn\x07";
/// Closes the cache expiry marker.
pub const CACHE_END: &str = "\x1b]7777;claude-statusline/1;end\x07";

impl ModMarkers {
    pub(crate) fn budget_suffix(self) -> &'static str {
        match self {
            Self::ClaudeMods => SLOT_FABLE,
            Self::None => "",
        }
    }

    pub(crate) fn warning_prefix(self) -> &'static str {
        match self {
            Self::ClaudeMods => ROW_WARN,
            Self::None => "",
        }
    }

    pub(crate) fn cache_expiry(self, expires_at: f64) -> (String, &'static str) {
        match self {
            Self::ClaudeMods => (cache_open(expires_at), CACHE_END),
            Self::None => (String::new(), ""),
        }
    }
}

/// Opens the cache expiry marker, for an expiry in epoch seconds.
pub(crate) fn cache_open(expires_at: f64) -> String {
    format!("{PREFIX}cache-exp={}\x07", format::integer(expires_at))
}

/// The markers truncation treats differently.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    CacheOpen,
    CacheEnd,
    SlotFable,
    RowWarn,
}

/// Which marker a marker token is, if it is one of this agreement's.
pub(crate) fn kind(marker: &str) -> Option<Kind> {
    let payload = marker.strip_prefix(PREFIX)?.strip_suffix('\x07')?;
    match payload {
        "end" => Some(Kind::CacheEnd),
        "slot=fable" => Some(Kind::SlotFable),
        "row=warn" => Some(Kind::RowWarn),
        p if p.starts_with("cache-exp=") => Some(Kind::CacheOpen),
        _ => None,
    }
}

/// The line with every marker removed.
pub fn strip(line: &str) -> String {
    tokens(line)
        .filter(|t| !matches!(t, Token::Marker(_)))
        .map(Token::text)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_are_osc_7777_ending_in_bel() {
        assert_eq!(SLOT_FABLE, "\x1b]7777;claude-statusline/1;slot=fable\x07");
        assert_eq!(ROW_WARN, "\x1b]7777;claude-statusline/1;row=warn\x07");
        assert_eq!(CACHE_END, "\x1b]7777;claude-statusline/1;end\x07");
    }

    #[test]
    fn cache_opening_marker_carries_the_truncated_expiry() {
        assert_eq!(
            cache_open(1_764_400_000.9),
            "\x1b]7777;claude-statusline/1;cache-exp=1764400000\x07"
        );
    }

    #[test]
    fn marker_kinds_are_read_back_from_their_bytes() {
        assert_eq!(kind(SLOT_FABLE), Some(Kind::SlotFable));
        assert_eq!(kind(ROW_WARN), Some(Kind::RowWarn));
        assert_eq!(kind(CACHE_END), Some(Kind::CacheEnd));
        assert_eq!(kind(&cache_open(5.0)), Some(Kind::CacheOpen));
        assert_eq!(kind("\x1b]7777;other\x07"), None);
    }

    #[test]
    fn strip_removes_every_marker() {
        let line = format!("{ROW_WARN}a{}b{CACHE_END}c{SLOT_FABLE}", cache_open(1.0));
        assert_eq!(strip(&line), "abc");
    }
}
