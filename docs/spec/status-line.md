# Status line

`claude-statusline` is a `statusLine` command for Claude Code and Antigravity CLI (`agy`). The
host hands it the session state as JSON on standard input, and prints its standard output under
the prompt. This specification states what the command reads and prints.

How the text is drawn (formats, meters, colours, widths, truncation) is in
[Status line rendering](status-line-rendering.md). The markers the command embeds for a Claude
Code mod are in [Mod markers](mod-markers.md).

The look started as the Python script `ai/claude/statusline.py` of `ba0918/dotfiles` at commit
`0fc6bb71155ff9add93fecdcec88e7d5165a1926`. That script is provenance only: every value the
command must reproduce is written in these specifications.

## Invocation

- With no arguments or `--provider claude`, the command reads Claude Code input to its end and
  prints its lines. `--provider agy` selects Antigravity CLI input instead. Both exit with status
  0 on successful output, including when there is no input data.
- `claude-statusline --version` prints `claude-statusline <version>` and a newline, the version
  being the one in `Cargo.toml`, and exits with status 0.
- `claude-statusline --help` prints a usage message to standard output and exits with status 0.
- Any other argument combination, including an unknown or missing provider, prints the usage
  message to standard error and exits with status 2.

Success: `claude-statusline --version` prints the manifest's version; `claude-statusline --bogus`
exits 2 with nothing on standard output.
Counter-example: an unknown argument that is ignored and the status line printed anyway.

## Reading the input

- Input that is not JSON, empty input, and JSON whose top-level value is not an object are all
  answered with the single line `[statusline: no data]`.
- Every field below is read by its path. A field that is absent or `null` is treated as absent
  and nothing is said about it.
- A field that is present with a type other than the one listed is treated as absent, and its
  path is reported on the [warning row](#warning-row). An object along the path with the wrong
  type (for example `"cost": "x"`) reports that object's path, and the fields under it are absent.
- Fields not listed for the selected provider are ignored.

### Claude Code

| Path | Type |
|---|---|
| `workspace` | object |
| `workspace.project_dir` | string |
| `cwd` | string |
| `worktree` | object |
| `worktree.name` | string |
| `model` | object |
| `model.display_name` | string |
| `effort` | object |
| `effort.level` | string |
| `thinking` | object |
| `thinking.enabled` | boolean |
| `fast_mode` | boolean |
| `context_window` | object |
| `context_window.used_percentage` | number |
| `context_window.total_input_tokens` | number |
| `rate_limits` | object |
| `rate_limits.five_hour` | object |
| `rate_limits.five_hour.used_percentage` | number |
| `rate_limits.five_hour.resets_at` | number (epoch seconds) |
| `rate_limits.seven_day` | object |
| `rate_limits.seven_day.used_percentage` | number |
| `rate_limits.seven_day.resets_at` | number (epoch seconds) |
| `prompt_cache` | object |
| `prompt_cache.caching_observed` | boolean |
| `prompt_cache.hit_ratio` | number |
| `prompt_cache.warm` | boolean |
| `prompt_cache.ttl` | string |
| `prompt_cache.expires_at` | number (epoch seconds) |
| `prompt_cache.recache_tokens_if_cold` | number |
| `prompt_cache.misses` | number |
| `prompt_cache.last_miss_cause` | object |
| `prompt_cache.last_miss_cause.causes` | array of strings |
| `cost` | object |
| `cost.total_cost_usd` | number |
| `cost.total_duration_ms` | number |
| `cost.total_lines_added` | number |
| `cost.total_lines_removed` | number |
| `pr` | object |
| `pr.number` | number |
| `pr.review_state` | string |

- Only the type is checked, not the range: a `hit_ratio` of 1.5 is used as it is.
- An array with an element of the wrong type is wrong as a whole: the array's path is reported
  and the array is absent.
- A string that is empty, and an object with no members, are treated as absent where the
  [Lines](#lines) say "present"; they are not reported.

Success: `{"cost": null}` prints the usual lines without a cost segment and without a warning
row; `{"cost": {"total_cost_usd": "6"}}` prints them without a cost segment and with a warning
row naming `cost.total_cost_usd`; `{"worktree": {}}` prints no `🌲` segment; `garbage` prints `[statusline: no data]`.
Counter-example: `{"cost": null}` ending the program with an error and an empty standard output,
which leaves Claude Code's status line blank.

### Antigravity CLI

The input follows the [Antigravity CLI status line protocol](https://antigravity.google/docs/cli/statusline/).
Fields are read in the order below, with the same treatment of missing, null, and wrongly
typed fields as for Claude Code. Within `quota`, bucket IDs are visited in lexicographic order.

| Path | Type |
|---|---|
| `workspace` | object |
| `workspace.project_dir` | string |
| `cwd` | string |
| `model` | object |
| `model.display_name` | string |
| `model.id` | string |
| `model.effort` | string |
| `context_window` | object |
| `context_window.used_percentage` | number |
| `context_window.total_input_tokens` | number |
| `terminal_width` | positive integer |
| `quota` | object |
| `quota.<bucket>` | object |
| `quota.<bucket>.remaining_fraction` | number from 0 to 1 |
| `quota.<bucket>.remaining_amount` | nonnegative number |
| `quota.<bucket>.reset_in_seconds` | number (relative seconds) |
| `quota.<bucket>.disabled` | boolean |
| `cost` | object |
| `cost.total_usd` | number (estimated USD) |

Values outside the listed ranges are reported like wrong types. Control characters in a bucket
ID are replaced by `�` in both the budget and warning rows. The command does not read the
transcript, infer cache state, or query agy for additional values.

## What the command looks at

The command reads nothing over the network and no credentials.

- **Project root**: `workspace.project_dir` when present and not empty, else `cwd` when present
  and not empty, else none.
- **Width**: `COLUMNS` minus one when `COLUMNS` is set and is a decimal integer, optionally
  signed and surrounded by whitespace. Otherwise, in agy mode, a valid `terminal_width` minus
  one. Otherwise, when `TMUX` is set, the output of
  `tmux display-message -p '#{pane_width}'` (with `-t "$TMUX_PANE"` when `TMUX_PANE` is not
  empty), given one second, minus one, when tmux exits 0 and its trimmed output is digits only.
  Otherwise the columns of the terminal on standard output minus one, and 79 when standard output
  is not a terminal (under Claude Code it is a pipe).
- **Branch**: with a project root, the output of `git -C <root> rev-parse --abbrev-ref HEAD`,
  trimmed, given one second; none when git fails, times out or prints nothing.
- **File counts**: with a project root, `git --no-optional-locks -C <root> status
  --porcelain=v1 -z`, given one second, counted as in [File counts](#file-counts); none when git
  fails or times out.
- **Now**: the system clock, in seconds with their fraction.

Success: counting files in a repository whose tracked file has a newer modification time leaves
`.git/index` byte for byte unchanged.
Counter-example: a status call without `--no-optional-locks`, killed by the timeout, leaving
`index.lock` behind and blocking the next commit in that repository.

## Lines

The output is the lines below, in order, each truncated to the width as in
[Truncation](status-line-rendering.md#truncation) and followed by a newline. Segments within a
line are joined by the separator: a space, `│` in dim, and a space.

When a line has several renderings, the first whose display width fits the width is printed,
else the last one. Detail is shed in that order instead of cutting from the right.

### Place line

Segments, in order, each left out when its value is absent:

1. `📁` and the project root's last path component (trailing `/` removed), in white; left out
   when that component is empty, as for the root `/`.
2. `🌿` and the branch, in green.
3. `🌲` and `worktree.name` in cyan, when `worktree` is present (not empty); `?` when the name is
   absent.
4. File counts: for each of `add`, `mod`, `del` and `?` (new) whose count is not zero, the label
   in dim, a space and the count in white; the kinds joined by a space into one segment.
5. Lines changed: `+<total_lines_added>` in green and `-<total_lines_removed>` in red, each only
   when not zero, joined by a space into one segment.
6. Pull request, when `pr.number` is present: `#<pr.number>` in cyan, then a space and the review state's mark: `✓` in green
   for `approved`, `✗` in red for `changes_requested`, `…` in yellow for `pending`, `draft` in dim
   for `draft`. Any other or absent state shows `#<pr.number>` alone.

Renderings, most detailed first: all segments; without the pull request; without the pull
request and file counts; the first three segments alone.

Success: with a pull request and a width that fits everything but the pull request, the line
ends with the lines changed.
Counter-example: a narrow width that keeps the pull request and drops the lines changed.

### File counts

The porcelain output is split on NUL and empty fields are dropped. The fields are then read in
order:

1. A field flagged as a source path by the record before it is skipped, and the flag cleared.
2. A field shorter than three characters, or with nothing after its first three characters, is
   skipped (and flags nothing).
3. A record whose first status letter is `R` or `C` flags the next field as its source path.
4. The record is counted by its two status letters:

- `??` counts as new;
- else one containing `D` counts as deleted;
- else one containing `A`, or whose first letter is `R` or `C`, counts as added;
- else it counts as modified.

Success: `R  new.txt\0old.txt\0` counts one added file; `AD gone.txt\0` counts one deleted;
`?? two words.txt\0` counts one new; `` and `\0\0` count nothing.
Counter-example: a rename's source path counted as a second record.

### Budget line

For Claude Code:

1. The head. The model label is `model.display_name` with ` (1M context)` replaced by ` 1M`, or
   `?` when absent. With `effort.level` present (not empty) the head is, byte for byte,
   `ESC[38;2;140;194;74m★ESC[0m`, two spaces, `ESC[96mESC[1m`, the label, a space, `ESC[2m·ESC[0m`,
   `ESC[96mESC[1m`, a space, the level, `ESC[0m`; without it, the same up to the label and then
   `ESC[0m`. With colour off the codes are empty. When `thinking.enabled` is `false`, a space and
   `no-think` in dim follow. When `fast_mode` is `true`, a space and `⚡` follow.
2. For each of `five_hour` (label `5h`, window 18000 s) and `seven_day` (label `7d`, window
   604800 s) whose `used_percentage` is present: the label in dim; a space and the
   [rate meter](status-line-rendering.md#rate-meter) when colour is on; a space and the
   percentage in the rate level colour; and, in the detailed rendering, a space and the time to
   `resets_at` in dim when `resets_at` is present.
The segments are joined by the separator, and the line ends with the Fable slot marker of
[Mod markers](mod-markers.md#fable-slot), with no separator before it.

Renderings: with the times to reset; without them.

Success: a payload without `rate_limits` prints the head and then, with nothing between, the slot
marker.
Counter-example: a `5h 0%` segment printed for an account whose payload has no `five_hour`.

For Antigravity CLI, the same head uses `model.display_name` when non-empty, otherwise
`model.id`, and the effort comes from `model.effort`. When the name ends in ` (level)` matching
the non-empty effort (ignoring ASCII case), that suffix is removed so the level is not printed
twice. For each enabled, nonempty quota bucket ID with a remaining value, the head is followed
by a segment `<bucket> <remaining> left`: a percentage from `remaining_fraction` (coloured
by the used percentage) or, if absent, the count from `remaining_amount`. The detailed
rendering follows each count or percentage with the countdown from `reset_in_seconds` when
present; the shorter rendering omits these countdowns. There is no pace meter or Fable slot.

Success: a quota bucket `gemini-weekly` with `remaining_fraction` 0.75 and `reset_in_seconds`
2700 shows `gemini-weekly 75% left 45m` when it fits, without a marker.

### Load line

1. Context: when `context_window.used_percentage` is present, `📜`; a space and the
   [context meter](status-line-rendering.md#context-meter) when colour is on; a space and the
   percentage in the context level colour; and, in the detailed rendering, a space and
   `total_input_tokens` as a token count in dim when it is present and not zero.
2. Cache: only when `prompt_cache.caching_observed` is `true`, and left out when it has no part.
   Its parts, joined by a space, are:
   - when `hit_ratio` is present, `💾`, a space and the hit ratio as a percentage, in green when
     the unrounded percentage is 50 or more, yellow when 20 or more, dim below;
   - when `warm` is `true` and `expires_at` is present, `warm` in dim, a space and the time to
     `expires_at` in green, wrapped in the cache marker of [Mod markers](mod-markers.md#cache-expiry);
     in the detailed rendering, `/` and `ttl` in dim follow when `ttl` is present (not empty);
   - when `warm` is not `true`, `cold` in yellow, then a space and `recache_tokens_if_cold` as a
     token count in dim when it is present and not zero;
   - when `misses` is present and not zero, `miss <misses>` in red; in the detailed rendering,
     when `last_miss_cause.causes` is not empty, a space and, in dim, the causes in parentheses,
     joined by `, `, each shortened: `tools_changed` to `tools`, `system_prompt_changed` to
     `system`, `ttl_expired_5m` to `ttl`, `likely_server_side` to `server`, any other as it is.
3. Cost: when `cost.total_cost_usd` (Claude Code) or `cost.total_usd` (agy) is present, `💰`, a
   space and the cost in yellow. agy's estimated cost is prefixed with `≈`.
4. Elapsed: when `cost.total_duration_ms` is present, `⏳`, a space and the duration in magenta.

Renderings: detailed; without the detail. The line is left out when it has no segment, as before
the session's first response.

Success: a cold cache with two misses whose last cause is `tools_changed` prints
`miss 2 (tools)` when the line fits, and `miss 2` when only the shorter rendering fits.
Counter-example: `💾 0%` printed for a provider that never reported cache tokens
(`caching_observed` false).

### Warning row

Only when at least one field was invalid: a last line, after the others, with `❗`, a space and
the paths of the fields, all in yellow. The paths are listed in the selected provider's input
table order and joined by spaces. Claude Code output starts this line with the
[warning-row marker](mod-markers.md#warning-row), which survives even when the line's visible
text does not fit. agy output has no marker.

Success: with no wrongly typed field the output has at most three lines; with
`{"cost": {"total_cost_usd": 1}, "pr": {"number": "42"}}` it has four lines and the visible text
of the fourth is `❗ pr.number`.
Counter-example: a warning printed because `rate_limits` is absent, which the documentation
describes as normal for an account without a subscription.

## Performance

A human-run check, on the owner's machine, before each release that changes the command's code: in a clean checkout of `ba0918/dotfiles`, with
`COLUMNS=120` and the input `tests/fixtures/bench.json` of this repository,
`hyperfine -N -w 5 -r 50 --input <this repository>/tests/fixtures/bench.json 'claude-statusline'`,
run from the dotfiles checkout, reports a mean of
10 ms or less. The Python script measured 33.0 ms under the same conditions.

Success: the reported mean is 10 ms or less.
Counter-example: a release whose mean exceeds 10 ms, found only after it was installed.

## Sameness with the Python script

The script's `render` function, at the commit above, is run on a set of inputs, each with a fixed width, time, branch and file counts, and its
lines are committed to this repository as fixtures. The command's rendering function, given the
same values, must produce the same lines with every marker removed, byte for byte.

A fixture input has none of these, which are the changes from the script: a `pr`; a non-empty
`last_miss_cause.causes`; a field of the wrong type; a line wider than the width while colour is
on; a number field holding a non-integer value where an integer is printed (`misses`, the lines
changed, `pr.number`); a `COLUMNS` value Python's `int()` accepts but a plain decimal integer is
not (`1_20`). Unknown arguments and non-object input are changes too, but are outside `render`.

Success: every committed fixture passes.
Counter-example: a meter whose cell count differs from the script's at 75 % because the
implementation rounded half away from zero.

## Not built

- Any network request, including the Fable allowance: the mod fetches it.
- A per-second countdown in the command, or a short `refreshInterval`: the mod redraws the cache
  countdown.
- Logging inputs that failed the type check to a file.
- A fallback to the Python script when the command is not installed.
- The session name, the context window's size and the other payload fields not in the input
  tables, including agy's absolute quota `reset_time`.

## Delegated

- How the code is split into the crates of the workspace, its types and error handling: decided
  by the implementation under the `ba0918-rust` rules.
- The Unicode version of the East Asian Width table: the script used Unicode 16.0; a crate's
  version is accepted, since it changes none of the fixed glyphs of these specifications. Text
  the user controls (project, branch, model and worktree names) may measure differently.

## Rejected

- The whole status line as a mod: a mod cannot read `prompt_cache`, so the cache's expiry would
  be a guess.
- Re-running the command every second for the countdown: a process every second is waste.
- The command fetching the Fable allowance: it would bring the network, credentials and a
  detached process into the command; the mod reaches the API without seeing the token.
- The warning at the end of the load line: truncation removes it first.

- Printing nothing for a wrongly shaped input, as the script did: one changed field blanked the
  whole status line.
- Colouring the rate percentage by pace, or adding a pace figure: the owner kept the two scales.
- The session name on the place line: a readable name is not guaranteed.
- The context window's size after the token count, and hiding the cost on a subscription.
- Warning on `null`: the documentation lists many fields that are `null` in normal use.
