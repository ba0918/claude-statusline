# Changelog

What a user of `claude-statusline` can notice, one section per release, newest first. Versions
follow [Semantic Versioning](https://semver.org/).

## Unreleased

## [0.2.0] - 2026-12-09

- `claude-statusline --provider agy` can now be used as Antigravity CLI's status line command.
  It shows the model and reasoning effort, context usage, remaining quota and estimated cost
  when reported by agy. No changes are needed to existing Claude Code settings.

## [0.1.1] - 2026-11-30

- The release archive carries `THIRD_PARTY_NOTICES.md` beside the binary: the Unicode License V3
  notice for the character width table, which is derived from the Unicode Character Database.

## [0.1.0] - 2026-11-29

- The `claude-statusline` command: set as Claude Code's `statusLine` command, it reads the
  session state on standard input and prints the place line (project, branch, worktree, file
  counts, lines changed, pull request), the budget line (model, effort, five-hour and seven-day
  rate limits) and the load line (context window, prompt cache, cost, elapsed time). It keeps the
  look of the Python script it replaces, and changes it in these places:
  - the pull request's number and review state on the place line;
  - the causes of the last cache miss after the miss count;
  - a warning row naming any field of the wrong type, where the script printed nothing at all;
  - a line cut to the width keeps its colours and ends with `…`;
  - counts print as integers (`2`, not `2.0`);
  - a field that is `null` is treated as absent and leaves its segment out, where the script
    failed and printed nothing (for example on `"cost": null`);
  - input whose top-level JSON value is not an object prints `[statusline: no data]`, like input
    that is not JSON;
  - `COLUMNS` is read only as a decimal integer, optionally signed and surrounded by
    whitespace, so a value such as `1_20` that the script accepted is ignored;
  - an argument other than `--version` and `--help` is refused with exit status 2.
- Markers for the claude-mods mod, invisible without it: the cache expiry, the slot for the
  Fable allowance at the end of the budget line, and the start of the warning row.

[0.2.0]: https://github.com/ba0918/claude-statusline/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/ba0918/claude-statusline/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/ba0918/claude-statusline/releases/tag/v0.1.0
