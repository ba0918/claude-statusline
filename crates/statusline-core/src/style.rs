//! Colour codes, behind one switch that turns every one of them into nothing.

/// Whether the output carries colour (off under `NO_COLOR`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Colour {
    On,
    Off,
}

/// The 16-colour text codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Code {
    Cyan,
    Green,
    Yellow,
    Red,
    Magenta,
    White,
    Dim,
    Bold,
    Reset,
}

// Bare SGR parameters for the meters, which combine a foreground and a background.
pub(crate) const OK: &str = "38;2;140;194;74";
pub(crate) const WARN: &str = "38;2;220;200;60";
pub(crate) const ALERT: &str = "38;2;220;60;60";
pub(crate) const TRACK_FG: &str = "38;2;55;55;55";
pub(crate) const TRACK_BG: &str = "48;2;55;55;55";
pub(crate) const ELAPSED_BG: &str = "48;2;40;80;130";

/// Writes colour codes when colour is on, and nothing when it is off.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Style {
    colour: Colour,
}

impl Style {
    pub(crate) fn new(colour: Colour) -> Self {
        Self { colour }
    }

    pub(crate) fn is_on(self) -> bool {
        self.colour == Colour::On
    }

    pub(crate) fn code(self, code: Code) -> &'static str {
        if !self.is_on() {
            return "";
        }
        match code {
            Code::Cyan => "\x1b[96m",
            Code::Green => "\x1b[92m",
            Code::Yellow => "\x1b[93m",
            Code::Red => "\x1b[91m",
            Code::Magenta => "\x1b[95m",
            Code::White => "\x1b[97m",
            Code::Dim => "\x1b[2m",
            Code::Bold => "\x1b[1m",
            Code::Reset => "\x1b[0m",
        }
    }

    /// Text in a named colour: the code, the text and reset.
    pub(crate) fn text(self, code: Code, text: &str) -> String {
        format!("{}{text}{}", self.code(code), self.code(Code::Reset))
    }

    /// Text painted with bare SGR parameters, such as a meter colour.
    pub(crate) fn paint(self, sgr: &str, text: &str) -> String {
        if self.is_on() {
            format!("\x1b[{sgr}m{text}\x1b[0m")
        } else {
            text.to_owned()
        }
    }
}

/// A gauge whose fill level is coloured on the one scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Gauge {
    Rate,
    Context,
}

/// How alarming a fill level is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    Ok,
    Warn,
    Critical,
}

impl Level {
    /// The SGR parameters of the level: critical is bold alert.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Level::Ok => OK,
            Level::Warn => WARN,
            Level::Critical => "1;38;2;220;60;60",
        }
    }
}

/// The level of a percentage on a gauge.
pub(crate) fn level(pct: f64, gauge: Gauge) -> Level {
    let (warn, critical) = match gauge {
        Gauge::Rate => (60.0, 80.0),
        Gauge::Context => (50.0, 80.0),
    };
    if pct >= critical {
        Level::Critical
    } else if pct >= warn {
        Level::Warn
    } else {
        Level::Ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_in_a_colour_is_code_text_reset() {
        assert_eq!(
            Style::new(Colour::On).text(Code::Green, "main"),
            "\x1b[92mmain\x1b[0m"
        );
    }

    #[test]
    fn colour_off_leaves_text_plain() {
        let style = Style::new(Colour::Off);
        assert_eq!(style.text(Code::Green, "main"), "main");
        assert_eq!(style.paint(OK, "5%"), "5%");
        assert_eq!(style.code(Code::Reset), "");
    }

    #[test]
    fn paint_wraps_in_a_meter_colour() {
        assert_eq!(
            Style::new(Colour::On).paint(OK, "5%"),
            "\x1b[38;2;140;194;74m5%\x1b[0m"
        );
    }

    #[test]
    fn rate_levels_warn_at_60_and_alert_at_80() {
        assert_eq!(level(59.9, Gauge::Rate), Level::Ok);
        assert_eq!(level(60.0, Gauge::Rate), Level::Warn);
        assert_eq!(level(80.0, Gauge::Rate), Level::Critical);
    }

    #[test]
    fn context_levels_warn_at_50_and_alert_at_80() {
        assert_eq!(level(49.9, Gauge::Context), Level::Ok);
        assert_eq!(level(50.0, Gauge::Context), Level::Warn);
        assert_eq!(level(80.0, Gauge::Context), Level::Critical);
    }

    #[test]
    fn critical_is_bold_alert() {
        assert_eq!(Level::Critical.code(), "1;38;2;220;60;60");
        assert_eq!(Level::Warn.code(), WARN);
    }
}
