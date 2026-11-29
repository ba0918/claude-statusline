# Status line rendering

How the segments of the [Status line](status-line.md) are written: numbers, meters, colours,
icons, display width and truncation. Every value here is the one the Python script named in
[Status line](status-line.md) used, except where [Numbers](#numbers) (integers) and
[Truncation](#truncation) say otherwise.

## Numbers

Rounding to a number of decimals rounds the exact binary value to the nearest, ties to even, as
Python's `format` does.

- **Percentage**: the value with no decimals, then `%` (`57.5` prints `58%`, `58.5` prints `58%`).
  The hit ratio is multiplied by 100 first.
- **Token count**: the value truncated to an integer `n`; `n / 1000000` with one decimal and `M`
  when `n` is at least 1,000,000; `n / 1000` with one decimal and `K` when at least 1,000; else
  `n` (`263700` prints `263.7K`).
- **Cost** in USD: below 0.01, the value times 100 with one decimal and `¢`; else `$` and two
  decimals (`6.02` prints `$6.02`, `0.005` prints `0.5¢`).
- **Duration** in ms: `s` = the value divided by 1000, truncated. Below 60, `<s>s`; else `m` =
  `s / 60` (integer division): below 60, `<m>m`; else `<m / 60>h` and `m % 60` as two digits and
  `m` (`8400000` prints `2h20m`).
- **Time to** an epoch second: `d` = the difference from now, truncated toward zero. At or below
  0, `now`; below 60, `<d>s`; else `m` = `d / 60`: below 60, `<m>m`; else `h` = `m / 60`: below
  24, `<h>h` and `m % 60` as two digits and `m`; else `<h / 24>d` and `h % 24` as two digits and
  `h` (`295000` s ahead prints `3d09h`).
- **Integers**: `misses`, the lines changed and `pr.number` print as integers, truncated toward
  zero (`2.0` prints `2`; the script printed `2.0`).

Success: each example above prints as given.
Counter-example: `0.005` printed as `$0.01`.

## Level colours

One scale for every fill level, with thresholds per gauge:

| Gauge | Warn at | Critical at |
|---|---|---|
| Rate limits (the percentage) | 60 | 80 |
| Context window | 50 | 80 |

At or above critical: bold and the alert colour. At or above warn: the warn colour. Below: the
OK colour.

**Pace**, for the rate meter: `diff` = the used percentage clamped to 0..100, minus the window's elapsed percentage.
Above 5: alert; from -5 to 5: warn; below -5: OK. The elapsed percentage is
`(1 - (resets_at - now) / window) * 100`, clamped to 0..100, and absent without `resets_at`.

Success: a 7-day window 58 % used and 51 % elapsed has a meter in the alert colour and `58%` in
the OK colour.
Counter-example: the percentage coloured by pace.

## Meters

Six cells wide. With colour off, no meter is printed and the segment loses the space before it.

### Rate meter

Each cell is `▀`; its foreground draws usage and its background the elapsed time.

- Used cells: the used percentage, clamped to 0..100, times 6 / 100, rounded half to even; at
  least 1 when the percentage is above 0.
- Elapsed cells: the same from the elapsed percentage; at least 1 when it is above 0; 0 when it
  is absent.
- Foreground: the pace colour for a used cell (OK when the elapsed percentage is absent), the
  track foreground otherwise. Background: the elapsed background for an elapsed cell, the track
  background otherwise.
- Each cell is written as `ESC [ <foreground> ; <background> m ▀`, and the meter ends with
  `ESC [ 0 m`.

Success: 75 % used gives 4 used cells (4.5 rounds to 4); 25 % gives 2 (1.5 rounds to 2).
Counter-example: 75 % giving 5 cells.

### Context meter

- `eighths` = the percentage, clamped to 0..100, times 48 / 100, truncated; `full` and `part` are
  its quotient and remainder by 8.
- The body is `full` times `█`, then the partial block for `part` (none, `▏`, `▎`, `▍`, `▌`, `▋`,
  `▊`, `▉` for 0 to 7), then spaces up to six cells.
- It is written as `ESC [ <track background> ; <level colour> m`, the body, `ESC [ 0 m`.

Success: 26 % prints `█▌` and four spaces.
Counter-example: 26 % printing `██` (rounded instead of truncated).

## Colours

Colour is off when `NO_COLOR` or `STATUSLINE_NO_COLOR` is set and not empty. With colour off,
every code below is the empty string and painted text is plain.

| Name | Code |
|---|---|
| cyan, green, yellow, red, magenta, white | `ESC[96m`, `ESC[92m`, `ESC[93m`, `ESC[91m`, `ESC[95m`, `ESC[97m` |
| dim, bold, reset | `ESC[2m`, `ESC[1m`, `ESC[0m` |
| OK, warn, alert (foreground) | `38;2;140;194;74`, `38;2;220;200;60`, `38;2;220;60;60` |
| track foreground, track background | `38;2;55;55;55`, `48;2;55;55;55` |
| elapsed background | `48;2;40;80;130` |

Text "in" a named colour is the code, the text and reset. Painting with a meter colour is
`ESC [ <code> m`, the text and `ESC[0m`; bold alert is `1;` before the alert code.

Success: with `NO_COLOR=1` the output contains no `ESC[` sequence.
Counter-example: `NO_COLOR=1` leaving the meters printed.

## Icons

`📁` U+1F4C1, `🌿` U+1F33F, `🌲` U+1F332, `📜` U+1F4DC, `💾` U+1F4BE, `💰` U+1F4B0, `⏳` U+23F3 and
`⚡` U+26A1 and `❗` U+2757 are each a single code point of East Asian Width `W`, so the terminal gives them the
two cells an emoji font draws into. `★` U+2605 is a text glyph and is followed by two spaces.

Success: each icon above is one code point whose East Asian Width is `W`.
Counter-example: U+23F1 (stopwatch) or U+26A0 (warning sign), Neutral width, drawn over the
space after it.

## Display width

The width of a text is the sum over its characters, after removing every SGR sequence
(`ESC [` digits and `;` then `m`) and every marker of [Mod markers](mod-markers.md): 2 for a
character whose East Asian Width is `W`, `F` or `A`, and 1 for any other. Ambiguous characters
such as `│` count as 2 because they are two cells in a CJK terminal, and counting short can only
leave a line short of the edge.

Success: `main` is 4; an SGR-coloured `main` is 4; `📁` is 2; `│` is 2; `日本語` is 6.
Counter-example: a marker counted as visible characters, which sheds detail from a line that fit.

## Truncation

A line wider than the width is cut:

- When the width is below the width of `…` (2), the line becomes empty.
- Otherwise characters are kept from the left while the kept width plus 2 stays within the
  width; then the reset code (empty with colour off) and `…` are appended. SGR sequences are
  kept where they stand, including those right after the last kept character, so the kept text
  keeps its colours; a sequence is never cut in the middle.
- A marker is never cut in the middle. When a cache marker's closing half would be cut, its
  opening half is dropped too, and the kept characters of the time stay as plain text. The Fable
  slot marker is dropped from a cut line. A warning-row marker is kept even when the line is
  emptied.

This differs from the script, which removed every colour from a cut line.

Success: for every width from 1 to 20 and the texts `abcdefghij`, `日本語のテキストです`,
`📁 dotfiles │ main` and `a│b│c│d`, the result is no wider than the width; a cut coloured text
still contains its SGR sequences and ends with `ESC[0m…` (`…` alone with colour off); a cut line never holds an opening
cache marker without its closing one.
Counter-example: a cut line that lost its colours, or ends inside `ESC[9`.
