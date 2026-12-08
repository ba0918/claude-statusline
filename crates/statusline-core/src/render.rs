//! The whole status line: every line in order, each cut to the width.

use crate::input::Input;
pub use crate::lines::Probe;
use crate::lines::{budget::budget, load::load, place::place};
use crate::marker::ROW_WARN;
pub use crate::style::Colour;
use crate::style::{Code, Style};
use crate::text::truncate;

/// The lines to print, in order, without their newlines.
pub fn render(input: &Input, probe: &Probe, colour: Colour) -> Vec<String> {
    let style = Style::new(colour);
    let mut lines = vec![place(input, probe, style), budget(input, probe, style)];
    lines.extend(load(input, probe, style));
    lines.extend(warning_row(input, style));
    lines
        .iter()
        .map(|line| truncate(line, probe.width, style))
        .collect()
}

fn warning_row(input: &Input, style: Style) -> Option<String> {
    if input.wrong.is_empty() {
        return None;
    }
    let text = format!("❗ {}", input.wrong.join(" "));
    let marker = if input.agy.is_none() { ROW_WARN } else { "" };
    Some(format!("{marker}{}", style.text(Code::Yellow, &text)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::parse;
    use crate::marker::{self, ROW_WARN};

    fn lines(json: &str, width: i64, colour: Colour) -> Vec<String> {
        let input = parse(json.as_bytes()).expect("an object");
        let probe = Probe {
            width,
            now: 0.0,
            branch: Some("main".to_owned()),
            file_counts: None,
        };
        render(&input, &probe, colour)
    }

    const WRONG_PR: &str = r#"{"cost": {"total_cost_usd": 1}, "pr": {"number": "42"}}"#;

    #[test]
    fn a_wrongly_typed_field_adds_a_warning_row() {
        let out = lines(WRONG_PR, 200, Colour::On);
        assert_eq!(out.len(), 4);
        let visible = marker::strip(&out[3])
            .replace("\x1b[93m", "")
            .replace("\x1b[0m", "");
        assert_eq!(visible, "❗ pr.number");
    }

    #[test]
    fn the_warning_row_starts_with_its_marker() {
        let out = lines(WRONG_PR, 200, Colour::On);
        assert!(out[3].starts_with(ROW_WARN), "{:?}", out[3]);
    }

    #[test]
    fn the_warning_row_marker_stays_when_the_width_empties_the_row() {
        let out = lines(WRONG_PR, 1, Colour::On);
        assert_eq!(out[3], ROW_WARN);
    }

    #[test]
    fn without_a_wrong_field_there_are_at_most_three_lines() {
        let out = lines(
            r#"{"cost": null, "context_window": {"used_percentage": 5}}"#,
            200,
            Colour::On,
        );
        assert_eq!(out.len(), 3);
        assert!(out.iter().all(|l| !l.contains("💰")));
    }

    #[test]
    fn colour_off_prints_no_sgr_sequence() {
        let json = r#"{"model": {"display_name": "Opus"}, "effort": {"level": "high"},
            "rate_limits": {"five_hour": {"used_percentage": 50, "resets_at": 100}},
            "context_window": {"used_percentage": 30},
            "prompt_cache": {"caching_observed": true, "warm": true, "expires_at": 50},
            "cost": {"total_cost_usd": "x"}}"#;
        for width in [200, 10] {
            let out = lines(json, width, Colour::Off);
            assert!(out.iter().all(|l| !l.contains("\x1b[")), "{out:?}");
        }
    }

    #[test]
    fn an_uncut_budget_line_ends_with_the_slot_marker() {
        let out = lines(r#"{"model": {"display_name": "Opus"}}"#, 200, Colour::On);
        assert!(out[1].ends_with(marker::SLOT_FABLE));
    }

    #[test]
    fn agy_sheds_the_reset_countdown_before_cutting_the_quota() {
        let input = crate::input::Provider::Agy
            .parse(
                br#"{"model":{"display_name":"Gemini"},
                    "quota":{"weekly":{"remaining_fraction":0,"reset_in_seconds":7260}}}"#,
            )
            .expect("an object");
        let short = "★  Gemini │ weekly 0% left";
        let mut probe = Probe {
            width: 200,
            now: 100_000.0,
            branch: None,
            file_counts: None,
        };
        assert_eq!(
            render(&input, &probe, Colour::Off)[1],
            format!("{short} 2h01m")
        );
        probe.width = i64::try_from(crate::text::display_width(short)).expect("small");
        assert_eq!(render(&input, &probe, Colour::Off)[1], short);
    }

    #[test]
    fn every_line_is_cut_to_the_width() {
        let out = lines(WRONG_PR, 5, Colour::Off);
        assert_eq!(
            out,
            [
                "🌿 …".to_owned(),
                format!("★  ?{}", marker::SLOT_FABLE),
                "💰 …".to_owned(),
                format!("{ROW_WARN}❗ …"),
            ]
        );
    }
}
