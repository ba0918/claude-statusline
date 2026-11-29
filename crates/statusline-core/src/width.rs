//! The width the lines must fit, from what the environment says about the terminal.

/// `COLUMNS` minus one, when it is a decimal integer, optionally signed and
/// surrounded by whitespace.
pub fn from_columns(value: &str) -> Option<i64> {
    let trimmed = value.trim();
    let digits = trimmed.strip_prefix(['+', '-']).unwrap_or(trimmed);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    trimmed.parse::<i64>().ok().map(|n| n.saturating_sub(1))
}

/// The output of `tmux display-message -p '#{pane_width}'` minus one, when its
/// trimmed text is digits only.
pub fn from_tmux(output: &[u8]) -> Option<i64> {
    let text = std::str::from_utf8(output).ok()?.trim();
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<i64>().ok().map(|n| n - 1)
}

/// The terminal's columns minus one, or 79 when standard output is not a
/// terminal (under Claude Code it is a pipe) or reports no columns.
pub fn from_terminal(columns: Option<u16>) -> i64 {
    columns.filter(|&c| c > 0).map_or(79, |c| i64::from(c) - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_is_a_signed_decimal_integer_minus_one() {
        assert_eq!(from_columns("120"), Some(119));
        assert_eq!(from_columns(" +80\n"), Some(79));
        assert_eq!(from_columns("-5"), Some(-6));
    }

    #[test]
    fn columns_that_is_not_a_plain_integer_is_ignored() {
        assert_eq!(from_columns("1_20"), None);
        assert_eq!(from_columns(""), None);
        assert_eq!(from_columns("12a"), None);
        assert_eq!(from_columns("+"), None);
        assert_eq!(from_columns("١٢٠"), None);
    }

    #[test]
    fn tmux_pane_width_is_digits_only_minus_one() {
        assert_eq!(from_tmux(b"200\n"), Some(199));
        assert_eq!(from_tmux(b"-3\n"), None);
        assert_eq!(from_tmux(b"\n"), None);
    }

    #[test]
    fn terminal_columns_minus_one_or_79() {
        assert_eq!(from_terminal(Some(100)), 99);
        assert_eq!(from_terminal(None), 79);
        assert_eq!(from_terminal(Some(0)), 79);
    }
}
