//! `claude-statusline`: the status line command for Claude Code and Antigravity CLI.

mod cli;
mod probe;

use std::io::{Read, Write};
use std::process::ExitCode;

use cli::Command;
use statusline_core::input::Provider;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match cli::parse(&args) {
        Command::Run(provider) => run(provider),
        Command::Version => print(&format!(
            "claude-statusline {}\n",
            env!("CARGO_PKG_VERSION")
        )),
        Command::Help => print(&cli::usage()),
        Command::UsageError => {
            // Nothing more can be done when standard error is closed.
            let _ = std::io::stderr().write_all(cli::usage().as_bytes());
            ExitCode::from(2)
        }
    }
}

fn run(provider: Provider) -> ExitCode {
    let mut stdin = Vec::new();
    // Unreadable input is answered like empty input.
    let _ = std::io::stdin().read_to_end(&mut stdin);
    let Ok(input) = provider.parse(&stdin) else {
        return print("[statusline: no data]\n");
    };
    let probe = probe::probe(input.project_root(), input.terminal_columns());
    let lines = statusline_core::render(&input, &probe, probe::colour());
    let mut out = String::new();
    for line in lines {
        out.push_str(&line);
        out.push('\n');
    }
    print(&out)
}

fn print(text: &str) -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    match stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
