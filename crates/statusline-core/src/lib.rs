//! The lines of the status line, computed from plain values: no clock, no
//! terminal, no subprocess. The binary gathers those and hands them in.
#![deny(clippy::print_stdout, clippy::print_stderr)]

mod eaw_table;
pub mod files;
mod format;
pub mod input;
mod lines;
pub mod marker;
mod meter;
pub mod render;
mod style;
pub mod text;
pub mod width;

pub use render::{Colour, Probe, render};
