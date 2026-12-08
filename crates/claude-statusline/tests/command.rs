//! The command as its host runs it: JSON on standard input, lines on standard output.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_claude-statusline");

/// The command with the variables that change its output removed, and git
/// kept away from the machine's own configuration.
fn command() -> Command {
    let mut cmd = Command::new(BIN);
    for var in [
        "COLUMNS",
        "TMUX",
        "TMUX_PANE",
        "NO_COLOR",
        "STATUSLINE_NO_COLOR",
    ] {
        cmd.env_remove(var);
    }
    cmd.env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1");
    cmd
}

fn run_with(mut cmd: Command, stdin: &[u8]) -> Output {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary starts");
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(stdin)
        .expect("stdin takes the input");
    child.wait_with_output().expect("the binary finishes")
}

fn run(stdin: &str) -> Output {
    run_with(command(), stdin.as_bytes())
}

fn stdout(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).expect("stdout is UTF-8")
}

#[test]
fn version_prints_the_manifest_version() {
    let out = command().arg("--version").output().expect("runs");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        stdout(&out),
        format!("claude-statusline {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help_prints_usage_to_stdout() {
    let out = command().arg("--help").output().expect("runs");
    assert_eq!(out.status.code(), Some(0));
    assert!(!out.stdout.is_empty());
}

#[test]
fn an_unknown_argument_exits_2_with_nothing_on_stdout() {
    // No input is written: the command refuses before reading any, and writing
    // to a pipe it has already closed would fail the test instead.
    let out = command().arg("--bogus").output().expect("runs");
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let help = command().arg("--help").output().expect("runs");
    assert_eq!(out.stderr, help.stdout);
}

#[test]
fn unsupported_or_incomplete_provider_options_are_usage_errors() {
    for args in [
        &["--provider"][..],
        &["--provider", "other"],
        &["--provider", "agy", "--version"],
    ] {
        let out = command().args(args).output().expect("runs");
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains("--provider"));
    }
}

#[test]
fn agy_prints_its_session_data_without_claude_markers() {
    let repo = repository();
    std::fs::write(repo.path().join("new.txt"), "new\n").expect("write");
    let input = serde_json::json!({
        "product": "antigravity",
        "workspace": {"project_dir": repo.path()},
        "model": {"display_name": "Gemini 4 Argon (Medium)", "effort": "medium"},
        "quota": {
            "gemini-weekly": {"remaining_fraction": 0.75, "reset_in_seconds": 2700},
            "credits": {"remaining_amount": 17},
            "disabled-bucket": {"disabled": true, "remaining_fraction": 0.5}
        },
        "context_window": {"used_percentage": 26, "total_input_tokens": 42000},
        "cost": {"total_usd": 0.42},
        "terminal_width": 120
    });
    let mut cmd = command();
    cmd.args(["--provider", "agy"]).env("NO_COLOR", "1");
    let out = run_with(cmd, input.to_string().as_bytes());
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stderr.is_empty());
    let text = stdout(&out);
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text:?}");
    assert!(lines[0].ends_with("🌿 trunk │ ? 1"), "{text:?}");
    assert_eq!(
        lines[1],
        "★  Gemini 4 Argon · medium │ credits 17 left │ gemini-weekly 75% left 45m"
    );
    assert_eq!(lines[2], "📜 26% 42.0K │ 💰 ≈$0.42");
}

#[test]
fn agy_prefers_columns_then_its_live_terminal_width() {
    let input = serde_json::json!({
        "model": {"display_name": "m".repeat(200)},
        "terminal_width": 28
    })
    .to_string();
    for (columns, width) in [(None, 27), (Some("41"), 40)] {
        let mut cmd = command();
        cmd.args(["--provider", "agy"]).env("NO_COLOR", "1");
        if let Some(columns) = columns {
            cmd.env("COLUMNS", columns);
        }
        let out = run_with(cmd, input.as_bytes());
        assert_eq!(out.status.code(), Some(0));
        let actual = stdout(&out)
            .lines()
            .map(statusline_core::text::display_width)
            .max();
        assert_eq!(actual, Some(width));
    }
}

#[test]
fn agy_warns_with_its_own_field_paths_and_no_claude_marker() {
    let mut cmd = command();
    cmd.args(["--provider", "agy"]).env("NO_COLOR", "1");
    let out = run_with(
        cmd,
        br#"{"model":{"id":"Gemini","display_name":null,"effort":false},
              "quota":{"gemini-weekly":{"remaining_fraction":"75%"}},
              "cost":{"total_usd":"0.42"}}"#,
    );
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        stdout(&out),
        "\n★  Gemini\n❗ model.effort quota.gemini-weekly.remaining_fraction cost.total_usd\n"
    );
}

#[test]
fn explicit_claude_matches_the_default_and_ignores_agy_fields() {
    let input = r#"{"model":{"display_name":"Opus","effort":"medium"},
                    "effort":{"level":"high"},"terminal_width":5}"#;
    let mut cmd = command();
    cmd.args(["--provider", "claude"]);
    let out = run_with(cmd, input.as_bytes());
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, run(input).stdout);
    assert!(stdout(&out).contains("high"));
}

#[test]
fn input_that_is_not_an_object_prints_no_data() {
    for input in [&b"garbage"[..], b"", b"[]", b"\xff"] {
        let out = run_with(command(), input);
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(stdout(&out), "[statusline: no data]\n");
    }
}

#[test]
fn a_null_object_prints_the_usual_lines_without_a_warning() {
    let out = run(r#"{"cost": null, "model": {"display_name": "Opus"}}"#);
    assert_eq!(out.status.code(), Some(0));
    let text = stdout(&out);
    assert_eq!(text.lines().count(), 2, "{text:?}");
    assert!(text.contains("Opus") && !text.contains('💰') && !text.contains('❗'));
}

#[test]
fn a_wrongly_typed_field_is_named_on_a_warning_row() {
    let out = run(r#"{"cost": {"total_cost_usd": "6"}}"#);
    let text = stdout(&out);
    let last = text.lines().last().expect("lines");
    assert!(last.contains("❗ cost.total_cost_usd"), "{text:?}");
    assert!(!text.contains('💰'));
}

#[test]
fn an_empty_worktree_prints_no_worktree_segment() {
    assert!(!stdout(&run(r#"{"worktree": {}}"#)).contains('🌲'));
}

#[test]
fn no_color_removes_every_sgr_sequence() {
    let input = r#"{"model": {"display_name": "Opus"}, "context_window": {"used_percentage": 40}}"#;
    for var in ["NO_COLOR", "STATUSLINE_NO_COLOR"] {
        let mut cmd = command();
        cmd.env(var, "1");
        let text = stdout(&run_with(cmd, input.as_bytes()));
        assert!(!text.contains("\x1b["), "{var}: {text:?}");
    }
    let mut cmd = command();
    cmd.env("NO_COLOR", "");
    assert!(stdout(&run_with(cmd, input.as_bytes())).contains("\x1b["));
}

#[test]
fn columns_sets_the_width_and_a_pipe_without_it_is_79() {
    let long = format!(r#"{{"model": {{"display_name": "{}"}}}}"#, "m".repeat(200));
    let widest = |out: &Output| {
        stdout(out)
            .lines()
            .map(statusline_core::text::display_width)
            .max()
            .expect("lines")
    };
    assert_eq!(widest(&run(&long)), 79);
    let mut cmd = command();
    cmd.env("COLUMNS", " 41 ");
    assert_eq!(widest(&run_with(cmd, long.as_bytes())), 40);
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-C",
        ])
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdout(Stdio::null())
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

fn repository() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a temporary directory");
    git(dir.path(), &["init", "-q", "-b", "trunk"]);
    std::fs::write(dir.path().join("kept.txt"), "one\n").expect("write");
    git(dir.path(), &["add", "kept.txt"]);
    git(dir.path(), &["commit", "-q", "-m", "first"]);
    dir
}

fn in_repository(dir: &Path) -> String {
    let input = serde_json::json!({ "workspace": { "project_dir": dir } }).to_string();
    let mut cmd = command();
    cmd.env("NO_COLOR", "1");
    stdout(&run_with(cmd, input.as_bytes()))
}

#[test]
fn the_branch_and_file_counts_come_from_git() {
    let repo = repository();
    std::fs::write(repo.path().join("kept.txt"), "two\n").expect("write");
    std::fs::write(repo.path().join("new.txt"), "new\n").expect("write");
    let first = in_repository(repo.path());
    let place = first.lines().next().expect("a place line");
    assert!(place.contains("🌿 trunk"), "{place:?}");
    assert!(place.ends_with("mod 1 ? 1"), "{place:?}");
}

#[test]
fn counting_files_leaves_the_index_unchanged() {
    let repo = repository();
    let tracked = repo.path().join("kept.txt");
    std::fs::write(&tracked, "one\n").expect("rewrite with the same content");
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
    std::fs::File::options()
        .write(true)
        .open(&tracked)
        .and_then(|f| f.set_modified(later))
        .expect("a newer modification time");
    let index = repo.path().join(".git/index");
    let before = std::fs::read(&index).expect("the index");
    in_repository(repo.path());
    assert_eq!(std::fs::read(&index).expect("the index"), before);
}

#[test]
fn outside_a_repository_there_is_no_branch() {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let out = in_repository(dir.path());
    assert!(!out.contains('🌿'), "{out:?}");
}
