//! The command line: no argument, `--version` or `--help`, and nothing else.

use std::ffi::OsString;

/// What the arguments ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Command {
    Run,
    Version,
    Help,
    UsageError,
}

pub(crate) const USAGE: &str = "\
usage: claude-statusline [--version | --help]

Reads the Claude Code session state as JSON on standard input and prints the
status line. Set it as the statusLine command in Claude Code's settings.

  --version  print the version
  --help     print this message
";

/// The arguments after the program name.
pub(crate) fn parse(args: &[OsString]) -> Command {
    match args {
        [] => Command::Run,
        [only] if only == "--version" => Command::Version,
        [only] if only == "--help" => Command::Help,
        _ => Command::UsageError,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_args(args: &[&str]) -> Command {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        parse(&args)
    }

    #[test]
    fn no_argument_runs() {
        assert_eq!(parse_args(&[]), Command::Run);
    }

    #[test]
    fn version_and_help_alone() {
        assert_eq!(parse_args(&["--version"]), Command::Version);
        assert_eq!(parse_args(&["--help"]), Command::Help);
    }

    #[test]
    fn anything_else_is_a_usage_error() {
        assert_eq!(parse_args(&["--bogus"]), Command::UsageError);
        assert_eq!(parse_args(&["--version", "x"]), Command::UsageError);
        assert_eq!(parse_args(&["--help", "--help"]), Command::UsageError);
        assert_eq!(parse_args(&["-"]), Command::UsageError);
    }
}
