//! The lines of the status line, each with its renderings from most detailed down.

pub(crate) mod budget;
pub(crate) mod load;
pub(crate) mod place;

use crate::files::FileCounts;
use crate::style::{Code, Style};
use crate::text::display_width;

/// Everything the lines need that does not come from standard input.
#[derive(Debug, Clone, PartialEq)]
pub struct Probe {
    /// The width in cells the lines must fit, already one less than the terminal's.
    pub width: i64,
    /// Seconds since the epoch, with their fraction.
    pub now: f64,
    pub branch: Option<String>,
    pub file_counts: Option<FileCounts>,
}

/// Which rendering of a line: with its detail, or with it shed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Detail {
    Full,
    Short,
}

/// A space, `│` in dim, and a space.
fn join(style: Style, segments: &[String]) -> String {
    segments.join(&format!(" {} ", style.text(Code::Dim, "│")))
}

/// The first rendering whose display width fits, else the last one.
fn first_that_fits(width: i64, renderings: Vec<String>) -> String {
    let fits = |r: &String| i64::try_from(display_width(r)).is_ok_and(|w| w <= width);
    let last = renderings.len().saturating_sub(1);
    renderings
        .into_iter()
        .enumerate()
        .find(|(i, r)| fits(r) || *i == last)
        .map(|(_, r)| r)
        .unwrap_or_default()
}
