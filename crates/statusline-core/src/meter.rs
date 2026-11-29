//! The two six-cell meters: the rate meter and the context meter.

use crate::style::{ALERT, ELAPSED_BG, Gauge, OK, Style, TRACK_BG, TRACK_FG, WARN, level};

const CELLS: usize = 6;
const EIGHTHS: [&str; 8] = ["", "▏", "▎", "▍", "▌", "▋", "▊", "▉"];

fn clamp_pct(value: f64) -> f64 {
    value.clamp(0.0, 100.0)
}

/// Cells for a percentage: rounded half to even, at least one above zero.
fn cells(pct: f64) -> usize {
    let clamped = clamp_pct(pct);
    // Python's operation order, `(pct * width) / 100`, so the ties fall the same way.
    let n = (clamped * CELLS as f64 / 100.0).round_ties_even() as usize;
    if pct > 0.0 { n.max(1) } else { n }
}

/// How far into its window a rate limit is, 0 to 100, from its reset time.
pub(crate) fn elapsed(resets_at: f64, window: f64, now: f64) -> f64 {
    clamp_pct((1.0 - (resets_at - now) / window) * 100.0)
}

/// The meter colour for usage against the clock: ahead is alert.
pub(crate) fn pace(used: f64, elapsed: f64) -> &'static str {
    let diff = clamp_pct(used) - elapsed;
    if diff > 5.0 {
        ALERT
    } else if diff >= -5.0 {
        WARN
    } else {
        OK
    }
}

/// Usage in each cell's foreground, the elapsed time in its background.
pub(crate) fn rate_meter(style: Style, used: f64, elapsed: Option<f64>) -> String {
    if !style.is_on() {
        return String::new();
    }
    let fg = elapsed.map_or(OK, |e| pace(used, e));
    let used_cells = cells(used);
    let elapsed_cells = elapsed.map_or(0, cells);
    let mut out: String = (0..CELLS)
        .map(|i| {
            let f = if i < used_cells { fg } else { TRACK_FG };
            let b = if i < elapsed_cells {
                ELAPSED_BG
            } else {
                TRACK_BG
            };
            format!("\x1b[{f};{b}m▀")
        })
        .collect();
    out.push_str("\x1b[0m");
    out
}

/// A filled bar with eighth-cell resolution, in the context level colour.
pub(crate) fn context_meter(style: Style, pct: f64) -> String {
    if !style.is_on() {
        return String::new();
    }
    let clamped = clamp_pct(pct);
    let eighths = (clamped * CELLS as f64 * 8.0 / 100.0) as usize;
    let (full, part) = (eighths / 8, eighths % 8);
    let used = full + usize::from(part > 0);
    let body = format!(
        "{}{}{}",
        "█".repeat(full),
        EIGHTHS[part],
        " ".repeat(CELLS - used)
    );
    let colour = level(clamped, Gauge::Context).code();
    format!("\x1b[{TRACK_BG};{colour}m{body}\x1b[0m")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::Colour;

    fn on() -> Style {
        Style::new(Colour::On)
    }

    fn used_cells(meter: &str, fg: &str) -> usize {
        meter.matches(&format!("\x1b[{fg};")).count()
    }

    #[test]
    fn rate_cells_round_half_to_even() {
        assert_eq!(used_cells(&rate_meter(on(), 75.0, None), OK), 4);
        assert_eq!(used_cells(&rate_meter(on(), 25.0, None), OK), 2);
    }

    #[test]
    fn rate_meter_shows_at_least_one_cell_above_zero() {
        assert_eq!(used_cells(&rate_meter(on(), 0.4, None), OK), 1);
        assert_eq!(used_cells(&rate_meter(on(), 0.0, None), OK), 0);
    }

    #[test]
    fn rate_meter_cells_are_foreground_and_background_then_reset() {
        let meter = rate_meter(on(), 50.0, Some(50.0));
        let expected = format!(
            "{}{}\x1b[0m",
            format!("\x1b[{WARN};{ELAPSED_BG}m▀").repeat(3),
            format!("\x1b[{TRACK_FG};{TRACK_BG}m▀").repeat(3),
        );
        assert_eq!(meter, expected);
    }

    #[test]
    fn pace_ahead_of_the_clock_is_alert() {
        // 58 % used, 51 % elapsed: ahead by 7.
        assert_eq!(pace(58.0, 51.0), ALERT);
        assert_eq!(pace(56.0, 51.0), WARN);
        assert_eq!(pace(46.0, 51.0), WARN);
        assert_eq!(pace(45.9, 51.0), OK);
    }

    #[test]
    fn elapsed_percentage_of_a_window() {
        assert_eq!(elapsed(1_000.0 + 9_000.0, 18_000.0, 1_000.0), 50.0);
        assert_eq!(elapsed(1_000.0 + 20_000.0, 18_000.0, 1_000.0), 0.0);
        assert_eq!(elapsed(0.0, 18_000.0, 1_000.0), 100.0);
    }

    #[test]
    fn context_meter_truncates_to_eighths() {
        let meter = context_meter(on(), 26.0);
        assert_eq!(meter, format!("\x1b[{TRACK_BG};{OK}m█▌    \x1b[0m"));
    }

    #[test]
    fn meters_are_empty_with_colour_off() {
        let off = Style::new(Colour::Off);
        assert_eq!(rate_meter(off, 50.0, None), "");
        assert_eq!(context_meter(off, 50.0), "");
    }
}
