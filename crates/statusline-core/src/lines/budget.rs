//! The budget line: the model, and how much of each rate-limit window is spent.

use super::{Detail, Probe, first_that_fits, join};
use crate::format::{percentage, time_to};
use crate::input::{Input, Quota, RateWindow, Remaining};
use crate::marker::SLOT_FABLE;
use crate::meter::{elapsed, rate_meter};
use crate::style::{Code, Gauge, OK, Style, level};

pub(crate) fn budget(input: &Input, probe: &Probe, style: Style) -> String {
    first_that_fits(
        probe.width,
        vec![
            line(input, probe.now, style, Detail::Full),
            line(input, probe.now, style, Detail::Short),
        ],
    )
}

fn line(input: &Input, now: f64, style: Style, detail: Detail) -> String {
    let mut segments = vec![head(input, style)];
    if let Some(agy) = &input.agy {
        segments.extend(agy.quotas.iter().map(|q| quota_segment(q, style, detail)));
        return join(style, &segments);
    }
    let windows = [
        (&input.five_hour, "5h", 18_000.0),
        (&input.seven_day, "7d", 604_800.0),
    ];
    segments.extend(
        windows
            .into_iter()
            .filter_map(|(w, label, secs)| window(w, label, secs, now, style, detail)),
    );
    format!("{}{SLOT_FABLE}", join(style, &segments))
}

fn quota_segment(quota: &Quota, style: Style, detail: Detail) -> String {
    let label = style.text(Code::Dim, &quota.label);
    let remaining = match quota.remaining {
        Remaining::Fraction(fraction) => style.paint(
            level((1.0 - fraction) * 100.0, Gauge::Rate).code(),
            &percentage(fraction * 100.0),
        ),
        Remaining::Amount(amount) => style.text(Code::White, &amount.to_string()),
    };
    let mut out = format!("{label} {remaining} {}", style.text(Code::Dim, "left"));
    if let (Detail::Full, Some(seconds)) = (detail, quota.reset_in_seconds) {
        out.push(' ');
        out.push_str(&style.text(Code::Dim, &time_to(seconds, 0.0)));
    }
    out
}

fn head(input: &Input, style: Style) -> String {
    let model = input
        .model
        .as_deref()
        .unwrap_or("?")
        .replace(" (1M context)", " 1M");
    let strong = format!("{}{}", style.code(Code::Cyan), style.code(Code::Bold));
    let mut out = format!("{}  {strong}{model}", style.paint(OK, "★"));
    if let Some(level) = input.effort.as_deref().filter(|l| !l.is_empty()) {
        out.push_str(&format!(" {}{strong} {level}", style.text(Code::Dim, "·")));
    }
    out.push_str(style.code(Code::Reset));
    if input.thinking == Some(false) {
        out.push_str(&format!(" {}", style.text(Code::Dim, "no-think")));
    }
    if input.fast_mode == Some(true) {
        out.push_str(" ⚡");
    }
    out
}

fn window(
    window: &RateWindow,
    label: &str,
    secs: f64,
    now: f64,
    style: Style,
    detail: Detail,
) -> Option<String> {
    let used = window.used?;
    let elapsed = window.resets_at.map(|r| elapsed(r, secs, now));
    let mut out = style.text(Code::Dim, label);
    let meter = rate_meter(style, used, elapsed);
    if !meter.is_empty() {
        out.push(' ');
        out.push_str(&meter);
    }
    out.push(' ');
    out.push_str(&style.paint(level(used, Gauge::Rate).code(), &percentage(used)));
    if let (Detail::Full, Some(resets_at)) = (detail, window.resets_at) {
        out.push(' ');
        out.push_str(&style.text(Code::Dim, &time_to(resets_at, now)));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::parse;
    use crate::marker::SLOT_FABLE;
    use crate::style::Colour;

    fn render(json: &str, colour: Colour) -> String {
        let input = parse(json.as_bytes()).expect("an object");
        let probe = Probe {
            width: 200,
            now: 1_000.0,
            branch: None,
            file_counts: None,
        };
        budget(&input, &probe, Style::new(colour))
    }

    #[test]
    fn the_head_with_effort_is_byte_for_byte() {
        let line = render(
            r#"{"model": {"display_name": "Opus 5 (1M context)"}, "effort": {"level": "high"}}"#,
            Colour::On,
        );
        assert_eq!(
            line,
            format!(
                "\x1b[38;2;140;194;74m★\x1b[0m  \x1b[96m\x1b[1mOpus 5 1M \x1b[2m·\x1b[0m\x1b[96m\x1b[1m high\x1b[0m{SLOT_FABLE}"
            )
        );
    }

    #[test]
    fn without_rate_limits_the_slot_follows_the_head() {
        let line = render(r#"{"model": {"display_name": "Opus"}}"#, Colour::Off);
        assert_eq!(line, format!("★  Opus{SLOT_FABLE}"));
    }

    #[test]
    fn a_missing_window_prints_nothing_for_it() {
        let line = render(
            r#"{"rate_limits": {"seven_day": {"used_percentage": 58}}}"#,
            Colour::Off,
        );
        assert_eq!(line, format!("★  ? │ 7d 58%{SLOT_FABLE}"));
    }

    #[test]
    fn the_slot_ends_the_line_after_the_windows() {
        let line = render(
            r#"{"rate_limits": {"five_hour": {"used_percentage": 5, "resets_at": 4000},
                "seven_day": {"used_percentage": 58}}}"#,
            Colour::Off,
        );
        assert_eq!(line, format!("★  ? │ 5h 5% 50m │ 7d 58%{SLOT_FABLE}"));
    }

    #[test]
    fn the_rate_percentage_is_coloured_by_level_and_the_meter_by_pace() {
        // 58 % used, 51 % of the seven days elapsed.
        let resets_at = 1_000.0 + 604_800.0 * 0.49;
        let line = render(
            &format!(
                r#"{{"rate_limits": {{"seven_day": {{"used_percentage": 58, "resets_at": {resets_at}}}}}}}"#
            ),
            Colour::On,
        );
        assert!(
            line.contains("\x1b[38;2;220;60;60;48;2;40;80;130m▀"),
            "{line:?}"
        );
        assert!(line.contains("\x1b[38;2;140;194;74m58%\x1b[0m"), "{line:?}");
    }
}
