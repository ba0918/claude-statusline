# claude-statusline

English | [日本語](README.ja.md)

The status line command for Claude Code and Antigravity CLI (`agy`). It reads session state as
JSON on standard input and prints lines under the prompt. For example, in Claude Code:

```
📁 dotfiles │ 🌿 main │ mod 3 │ +182 -47 │ #42 ✓
★  Opus 5 1M · high │ 5h ▀▀▀▀▀▀ 5% 50m │ 7d ▀▀▀▀▀▀ 58% 3d10h
📜 █▌     26% 263.7K │ 💾 99% warm 47m/1h │ 💰 $6.02 │ ⏳ 16m
```

- The place line: the project, its git branch and worktree, the changed files, the lines changed
  in the session and the pull request with its review state.
- The budget line: the model and effort, and the five-hour and seven-day rate limits. Each meter
  shows the usage in its upper half and the time elapsed in the window in its lower half, and is
  red when usage is ahead of the clock.
- The load line: the context window, the prompt cache (hit ratio, time until it goes cold,
  misses and their causes), the cost and the elapsed time.

A field that is absent leaves its segment out. A field of the wrong type is left out too, and
named on a last line starting with `❗`. When the width is short, detail is dropped first, and
a line that still does not fit is cut with `…`.

## Installing

Download the archive for `x86_64-unknown-linux-musl` from the
[releases](https://github.com/ba0918/claude-statusline/releases) and put `claude-statusline` on
your `PATH`, or install it with mise:

```sh
mise use -g github:ba0918/claude-statusline
```

### Claude Code

Set it as the status line command in `~/.claude/settings.json`:

```json
{
  "statusLine": {
    "type": "command",
    "command": "claude-statusline"
  }
}
```

### Antigravity CLI (`agy`)

Set the command in [`~/.gemini/antigravity-cli/settings.json`](https://antigravity.google/docs/cli/statusline/):

```json
{
  "statusLine": {
    "type": "command",
    "command": "claude-statusline --provider agy"
  }
}
```

The agy status line shows the project and git state, model and reasoning effort, context usage,
remaining quota, and estimated cost when available. It does not include Claude-specific cache
details or claude-mods markers.

## Settings

| Variable | Effect |
|---|---|
| `NO_COLOR`, `STATUSLINE_NO_COLOR` | Not empty: no colours and no meters. |
| `COLUMNS` | Override the terminal width; lines are fitted to one column less. Otherwise use agy's reported width (in agy mode), tmux's pane width, or the terminal's. |

## The claude-mods mod

Claude Code output carries markers for a mod in the
[claude-mods](https://github.com/ba0918/claude-mods) repository, which counts the cache
expiry down every second and adds the Fable allowance. Without the mod, the markers show
nothing.

## Licence

MIT or Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and
[LICENSE-APACHE](LICENSE-APACHE).

The character width table is derived from the Unicode Character Database; its licence notice
is in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), which the release archive also carries.
