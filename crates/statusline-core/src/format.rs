//! How numbers are written: percentages, token counts, money and times.
//!
//! `{:.N}` rounds the exact binary value to the nearest, ties to even, as
//! Python's `format` does, which is what the specification asks for.

/// `57.5` prints `58%`; the hit ratio is multiplied by 100 before it gets here.
pub(crate) fn percentage(value: f64) -> String {
    format!("{value:.0}%")
}

/// The value truncated, then with `K` or `M` and one decimal from a thousand up.
pub(crate) fn token_count(value: f64) -> String {
    let n = value.trunc();
    if n >= 1_000_000.0 {
        format!("{:.1}M", n / 1_000_000.0)
    } else if n >= 1_000.0 {
        format!("{:.1}K", n / 1_000.0)
    } else {
        integer(n)
    }
}

/// Dollars with two decimals, or cents with one below a cent.
pub(crate) fn cost(usd: f64) -> String {
    if usd < 0.01 {
        format!("{:.1}¢", usd * 100.0)
    } else {
        format!("${usd:.2}")
    }
}

/// A duration in milliseconds: `59s`, `16m`, `2h20m`.
pub(crate) fn duration(ms: f64) -> String {
    let s = seconds(ms / 1000.0);
    if s < 60 {
        return format!("{s}s");
    }
    let m = s / 60;
    if m < 60 {
        return format!("{m}m");
    }
    format!("{}h{:02}m", m / 60, m % 60)
}

/// The time from `now` to `epoch`: `now`, `42s`, `47m`, `1h01m`, `3d09h`.
pub(crate) fn time_to(epoch: f64, now: f64) -> String {
    let d = seconds(epoch - now);
    if d <= 0 {
        return "now".to_owned();
    }
    if d < 60 {
        return format!("{d}s");
    }
    let m = d / 60;
    if m < 60 {
        return format!("{m}m");
    }
    let h = m / 60;
    if h < 24 {
        return format!("{h}h{:02}m", m % 60);
    }
    format!("{}d{:02}h", h / 24, h % 24)
}

/// A number printed as an integer, truncated toward zero (`2.0` prints `2`).
pub(crate) fn integer(value: f64) -> String {
    // Adding zero turns the -0 that truncating -0.5 leaves into 0.
    format!("{:.0}", value.trunc() + 0.0)
}

/// Whole seconds, truncated toward zero; saturates far outside any real time.
fn seconds(value: f64) -> i64 {
    // `as` truncates toward zero, the rule here, and saturates out of range.
    value as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentage_rounds_ties_to_even() {
        assert_eq!(percentage(57.5), "58%");
        assert_eq!(percentage(58.5), "58%");
        assert_eq!(percentage(26.0), "26%");
    }

    #[test]
    fn token_count_uses_k_and_m_with_one_decimal() {
        assert_eq!(token_count(263_700.0), "263.7K");
        assert_eq!(token_count(999.9), "999");
        assert_eq!(token_count(1_000.0), "1.0K");
        assert_eq!(token_count(1_234_567.0), "1.2M");
    }

    #[test]
    fn cost_below_a_cent_prints_cents() {
        assert_eq!(cost(6.02), "$6.02");
        assert_eq!(cost(0.005), "0.5¢");
    }

    #[test]
    fn duration_prints_seconds_minutes_and_hours() {
        assert_eq!(duration(8_400_000.0), "2h20m");
        assert_eq!(duration(59_999.0), "59s");
        assert_eq!(duration(60_000.0), "1m");
    }

    #[test]
    fn time_to_counts_down_to_days() {
        let now = 1_000.0;
        assert_eq!(time_to(now + 295_000.0, now), "3d09h");
        assert_eq!(time_to(now, now), "now");
        assert_eq!(time_to(now - 5.0, now), "now");
        assert_eq!(time_to(now + 59.9, now), "59s");
        assert_eq!(time_to(now + 3_661.0, now), "1h01m");
    }

    #[test]
    fn integer_truncates_toward_zero() {
        assert_eq!(integer(2.0), "2");
        assert_eq!(integer(-2.7), "-2");
        assert_eq!(integer(-0.5), "0");
    }
}
