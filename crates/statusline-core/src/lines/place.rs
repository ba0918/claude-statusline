//! The place line: the project, its branch and worktree, and what changed.

use super::{Probe, first_that_fits, join};
use crate::files::FileCounts;
use crate::input::Input;
use crate::style::{Code, Style};

pub(crate) fn place(input: &Input, probe: &Probe, style: Style) -> String {
    let mut head = Vec::new();
    if let Some(name) = input
        .project_root()
        .map(last_component)
        .filter(|n| !n.is_empty())
    {
        head.push(format!("📁 {}", style.text(Code::White, name)));
    }
    if let Some(branch) = probe.branch.as_deref().filter(|b| !b.is_empty()) {
        head.push(format!("🌿 {}", style.text(Code::Green, branch)));
    }
    if let Some(worktree) = &input.worktree {
        let name = worktree.name.as_deref().unwrap_or("?");
        head.push(format!("🌲 {}", style.text(Code::Cyan, name)));
    }
    let files = probe.file_counts.and_then(|c| file_counts(c, style));
    let changed = lines_changed(input, style);
    let pr = pull_request(input, style);

    let line = |parts: &[&Option<String>]| {
        let mut segments = head.clone();
        segments.extend(parts.iter().filter_map(|p| (*p).clone()));
        join(style, &segments)
    };
    first_that_fits(
        probe.width,
        vec![
            line(&[&files, &changed, &pr]),
            line(&[&files, &changed]),
            line(&[&changed]),
            line(&[]),
        ],
    )
}

/// The last path component, trailing `/` removed.
fn last_component(root: &str) -> &str {
    let trimmed = root.trim_end_matches('/');
    trimmed.rsplit('/').next().unwrap_or(trimmed)
}

fn file_counts(counts: FileCounts, style: Style) -> Option<String> {
    let kinds = [
        ("add", counts.added),
        ("mod", counts.modified),
        ("del", counts.deleted),
        ("?", counts.new),
    ];
    let shown: Vec<String> = kinds
        .iter()
        .filter(|(_, n)| *n != 0)
        .map(|(label, n)| {
            format!(
                "{} {}",
                style.text(Code::Dim, label),
                style.text(Code::White, &n.to_string())
            )
        })
        .collect();
    (!shown.is_empty()).then(|| shown.join(" "))
}

fn lines_changed(input: &Input, style: Style) -> Option<String> {
    let mut churn = Vec::new();
    if let Some(added) = input.lines_added.as_ref().filter(|n| !n.is_zero()) {
        churn.push(style.text(Code::Green, &format!("+{}", added.text())));
    }
    if let Some(removed) = input.lines_removed.as_ref().filter(|n| !n.is_zero()) {
        churn.push(style.text(Code::Red, &format!("-{}", removed.text())));
    }
    (!churn.is_empty()).then(|| churn.join(" "))
}

fn pull_request(input: &Input, style: Style) -> Option<String> {
    let number = input.pr_number.as_ref()?;
    let mut out = style.text(Code::Cyan, &format!("#{}", number.text()));
    let mark = match input.pr_review_state.as_deref() {
        Some("approved") => Some((Code::Green, "✓")),
        Some("changes_requested") => Some((Code::Red, "✗")),
        Some("pending") => Some((Code::Yellow, "…")),
        Some("draft") => Some((Code::Dim, "draft")),
        Some(_) | None => None,
    };
    if let Some((code, mark)) = mark {
        out.push(' ');
        out.push_str(&style.text(code, mark));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::parse;
    use crate::style::Colour;
    use crate::text::display_width;

    fn plain(json: &str, branch: Option<&str>, width: i64) -> String {
        let input = parse(json.as_bytes()).expect("an object");
        let probe = Probe {
            width,
            now: 0.0,
            branch: branch.map(str::to_owned),
            file_counts: Some(FileCounts {
                added: 0,
                modified: 3,
                deleted: 0,
                new: 0,
            }),
        };
        place(&input, &probe, Style::new(Colour::Off))
    }

    const WITH_PR: &str = r#"{"cwd": "/w/dotfiles",
        "cost": {"total_lines_added": 182, "total_lines_removed": 47},
        "pr": {"number": 42, "review_state": "approved"}}"#;

    #[test]
    fn the_pull_request_follows_the_lines_changed() {
        assert_eq!(
            plain(WITH_PR, Some("main"), 200),
            "📁 dotfiles │ 🌿 main │ mod 3 │ +182 -47 │ #42 ✓"
        );
    }

    #[test]
    fn the_pull_request_is_shed_first() {
        let without_pr = "📁 dotfiles │ 🌿 main │ mod 3 │ +182 -47";
        let width = i64::try_from(display_width(without_pr)).expect("small");
        assert_eq!(plain(WITH_PR, Some("main"), width), without_pr);
        assert_eq!(
            plain(WITH_PR, Some("main"), width - 1),
            "📁 dotfiles │ 🌿 main │ +182 -47"
        );
    }

    #[test]
    fn review_states_have_marks() {
        let pr = |state: &str| {
            plain(
                &format!(r#"{{"pr": {{"number": 7, "review_state": "{state}"}}}}"#),
                None,
                200,
            )
        };
        assert_eq!(pr("changes_requested"), "mod 3 │ #7 ✗");
        assert_eq!(pr("pending"), "mod 3 │ #7 …");
        assert_eq!(pr("draft"), "mod 3 │ #7 draft");
        assert_eq!(pr("merged"), "mod 3 │ #7");
    }

    #[test]
    fn integers_print_truncated() {
        let line = plain(
            r#"{"cost": {"total_lines_added": 2.0}, "pr": {"number": 42.9}}"#,
            None,
            200,
        );
        assert_eq!(line, "mod 3 │ +2 │ #42");
    }

    #[test]
    fn an_empty_worktree_shows_nothing() {
        assert_eq!(plain(r#"{"worktree": {}}"#, None, 200), "mod 3");
    }
}
