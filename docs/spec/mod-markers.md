# Mod markers

The command's Claude Code output carries markers for a mod kept in the `claude-mods`
repository. The mod redraws the cache countdown every second, inserts the Fable allowance, and
adds its own warnings, which a command run once per update cannot do without starting a process
every second. The mod's own behaviour is specified in `claude-mods`; this document is the
command's side of the agreement, and the mod's specification links here for the marker format.
Antigravity CLI output does not carry these markers.

## Form

A marker is an OSC sequence:

```
ESC ] 7777 ; claude-statusline/1 ; <payload> BEL
```

- The spaces in the notation are for reading only: the bytes are `ESC`, `]`, `7777`, `;`,
  `claude-statusline/1`, `;`, the payload and `BEL`, with nothing between them, and nothing
  between a marker and the text next to it.
- `ESC` is U+001B and `BEL` is U+0007. `claude-statusline/1` names this agreement and its
  version; a change to any marker's meaning raises the number.
- Claude Code draws SGR sequences and OSC 8 links in a status line and drops any other escape, so
  with no mod installed a marker shows nothing.
- A marker has no display width ([Display width](status-line-rendering.md#display-width)), and
  truncation never cuts one ([Truncation](status-line-rendering.md#truncation)).
- The command prints markers whether colour is on or off.

Success: in Claude Code with no mod, a line holding the markers below looks the same as the line
without them, checked by a person on the screen after the command is built and after a change to
this document. A prototype on Claude Code 2.1.332 showed this for the same OSC number with a
shorter payload (`ESC ] 7777 ; exp=<epoch> BEL` … `ESC ] 7777 ; end BEL`), and showed a mod
replacing the text between them.
Counter-example: a marker printed with ST (`ESC \`) in one place and BEL in another, which a mod
reading for BEL does not find.

## Cache expiry

The time to the cache's expiry on the [load line](status-line.md#load-line) is wrapped as:

```
ESC ] 7777 ; claude-statusline/1 ; cache-exp=<expires_at> BEL <time> ESC ] 7777 ; claude-statusline/1 ; end BEL
```

- `<expires_at>` is `prompt_cache.expires_at` as a decimal integer of epoch seconds, truncated.
- `<time>` is the [time to](status-line-rendering.md#numbers) `expires_at` as the command
  computed it, which is what shows without a mod.
- The pair sits inside the green colour of that text: the green code, the opening marker, the
  time, the closing marker, reset.

Success: a warm cache expiring at 1764400000 prints `cache-exp=1764400000` in the opening marker,
followed by the minutes left and the closing marker.
Counter-example: the opening marker printed without the closing one.

## Fable slot

The [budget line](status-line.md#budget-line) ends with:

```
ESC ] 7777 ; claude-statusline/1 ; slot=fable BEL
```

It marks where the mod may insert the Fable allowance. It is printed on every budget line, and
dropped when the line is cut.

Success: an uncut budget line ends with the slot marker.
Counter-example: the slot marker in front of the rate windows, which puts the Fable allowance
before `7d`.

## Warning row

The [warning row](status-line.md#warning-row) starts with:

```
ESC ] 7777 ; claude-statusline/1 ; row=warn BEL
```

It tells the mod that this row is the command's warning row, so the mod appends its own warnings
to it instead of adding a row; with no warning row from the command, the mod adds the row itself.

Success: a warning row's first characters are this marker.
Counter-example: a mod that must guess the warning row from the `❗` character.
