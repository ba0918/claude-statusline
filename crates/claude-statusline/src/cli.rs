use std::ffi::OsString;

use statusline_core::input::Provider;

/// What the arguments ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Command {
    Run(Provider),
    Version,
    Help,
    UsageError,
}

pub(crate) fn usage() -> String {
    let names: Vec<_> = Provider::SUPPORTED.iter().map(|p| p.name()).collect();
    let name_width = names.iter().map(|name| name.len()).max().unwrap_or(0);
    let providers = names.join("|");
    let mut message = format!(
        "\
usage: claude-statusline [--provider {providers} | --version | --help]

Reads session state as JSON on standard input and prints the status line.

"
    );
    for &provider in Provider::SUPPORTED {
        let default = if provider == Provider::default() {
            " (default)"
        } else {
            ""
        };
        message.push_str(&format!(
            "  --provider {:<name_width$}  read {} session state{default}\n",
            provider.name(),
            provider.host_name(),
        ));
    }
    let flag_width = "--provider ".len() + name_width;
    message.push_str(&format!(
        "  {:<flag_width$}  print the version\n  {:<flag_width$}  print this message\n",
        "--version", "--help",
    ));
    message
}

/// The arguments after the program name.
pub(crate) fn parse(args: &[OsString]) -> Command {
    match args {
        [] => Command::Run(Provider::default()),
        [flag, value] if flag == "--provider" => {
            Provider::from_name(value).map_or(Command::UsageError, Command::Run)
        }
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
    fn no_argument_uses_claude() {
        assert_eq!(parse_args(&[]), Command::Run(Provider::Claude));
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
