//! The one place that reads the clock, the terminal, the environment and git.

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use statusline_core::files::{self, FileCounts};
use statusline_core::{Colour, Probe, width};

/// How long each subprocess is given.
const TIMEOUT: Duration = Duration::from_secs(1);

/// How often a process whose output has ended is checked for its exit.
const POLL: Duration = Duration::from_millis(1);

/// Colour is off when `NO_COLOR` or `STATUSLINE_NO_COLOR` is set and not empty.
pub(crate) fn colour() -> Colour {
    let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    if set("NO_COLOR") || set("STATUSLINE_NO_COLOR") {
        Colour::Off
    } else {
        Colour::On
    }
}

/// Everything the lines need besides the input, with git asked about `root`.
pub(crate) fn probe(root: Option<&str>, reported_columns: Option<i64>) -> Probe {
    // Both git commands start before either is waited on, so they run side by side.
    let branch = root.and_then(|r| {
        let mut cmd = Command::new("git");
        cmd.arg("-C")
            .arg(r)
            .args(["rev-parse", "--abbrev-ref", "HEAD"]);
        Running::start(&mut cmd)
    });
    // Without --no-optional-locks, status takes index.lock to refresh stale stat
    // data; a timeout kills git, which leaves the lock behind and blocks every
    // later commit in that repository.
    let status = root.and_then(|r| {
        let mut cmd = Command::new("git");
        cmd.arg("--no-optional-locks")
            .arg("-C")
            .arg(r)
            .args(["status", "--porcelain=v1", "-z"]);
        Running::start(&mut cmd)
    });
    let width = terminal_width(reported_columns);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let branch = branch
        .and_then(Running::finish)
        .and_then(|out| String::from_utf8(out).ok())
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let file_counts: Option<FileCounts> =
        status.and_then(Running::finish).map(|o| files::count(&o));
    Probe {
        width,
        now,
        branch,
        file_counts,
    }
}

fn terminal_width(reported_columns: Option<i64>) -> i64 {
    if let Some(w) = std::env::var("COLUMNS")
        .ok()
        .as_deref()
        .and_then(width::from_columns)
    {
        return w;
    }
    if let Some(columns) = reported_columns {
        return columns - 1;
    }
    if std::env::var_os("TMUX").is_some()
        && let Some(w) = tmux_width()
    {
        return w;
    }
    let columns = terminal_size::terminal_size_of(std::io::stdout()).map(|(w, _)| w.0);
    width::from_terminal(columns)
}

fn tmux_width() -> Option<i64> {
    let mut cmd = Command::new("tmux");
    cmd.arg("display-message");
    if let Some(pane) = std::env::var_os("TMUX_PANE").filter(|p| !p.is_empty()) {
        cmd.arg("-t").arg(pane);
    }
    cmd.args(["-p", "#{pane_width}"]);
    let out = Running::start(&mut cmd)?.finish()?;
    width::from_tmux(&out)
}

/// A subprocess whose standard output is being read on its own thread.
struct Running {
    child: Child,
    output: mpsc::Receiver<Vec<u8>>,
    deadline: Instant,
}

impl Running {
    fn start(cmd: &mut Command) -> Option<Self> {
        let mut child = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let deadline = Instant::now() + TIMEOUT;
        let mut stdout = child.stdout.take()?;
        let (tx, output) = mpsc::channel();
        thread::spawn(move || {
            let mut buf = Vec::new();
            if stdout.read_to_end(&mut buf).is_ok() {
                // The receiver is gone only when the deadline passed; nothing to tell.
                let _ = tx.send(buf);
            }
        });
        Some(Self {
            child,
            output,
            deadline,
        })
    }

    /// The standard output when the process exits 0 before the deadline; a
    /// process still running then is killed and reaped.
    fn finish(mut self) -> Option<Vec<u8>> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        // The end of standard output is not the end of the process: one that
        // closes it and keeps running must still be stopped at the deadline.
        if let Ok(out) = self.output.recv_timeout(left)
            && let Some(ok) = self.exit_status()
        {
            return ok.then_some(out);
        }
        // Killing fails only when the process already exited; reap it either way.
        let _ = self.child.kill();
        let _ = self.child.wait();
        None
    }

    /// Whether the process exited 0, or `None` when it has not exited by the deadline.
    fn exit_status(&mut self) -> Option<bool> {
        loop {
            match self.child.try_wait() {
                Ok(Some(status)) => return Some(status.success()),
                Ok(None) if Instant::now() < self.deadline => thread::sleep(POLL),
                _ => return None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_process_past_its_deadline_is_killed_and_gives_nothing() {
        let started = Instant::now();
        let mut cmd = Command::new("sleep");
        cmd.arg("5");
        let running = Running::start(&mut cmd).expect("sleep starts");
        assert_eq!(running.finish(), None);
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn a_process_that_closes_its_output_and_keeps_running_is_killed_at_its_deadline() {
        let started = Instant::now();
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "exec 1>&-; exec sleep 5"]);
        let running = Running::start(&mut cmd).expect("sh starts");
        assert_eq!(running.finish(), None);
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn a_process_that_fails_gives_nothing() {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "echo out; exit 1"]);
        assert_eq!(Running::start(&mut cmd).expect("sh starts").finish(), None);
    }

    #[test]
    fn a_process_that_succeeds_gives_its_output() {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "echo out"]);
        let out = Running::start(&mut cmd).expect("sh starts").finish();
        assert_eq!(out.as_deref(), Some(&b"out\n"[..]));
    }
}
