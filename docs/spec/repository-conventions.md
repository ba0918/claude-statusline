# Repository conventions

What holds for the whole repository: which documents exist in which languages, where an agent
starts reading, the licence and releases. The program's own behaviour is in
[Status line](status-line.md).

These conventions are the ones of the `claude-mods` repository, carried over at the owner's
request and cut down to what applies to a repository that holds one program. The repository is
public, and the program is installed from its GitHub releases.

## Document languages

Documents are written in English. Documents a user of the program reads are also provided in
Japanese; development documents are not.

| Document | Languages |
|---|---|
| `README.md` at the root | English and Japanese |
| Everything under `docs/`, `AGENTS.md`, `CHANGELOG.md` | English only |
| `<stem>.i18n.yaml` | A record, not a document; it has no language |

A document provided in both languages is a pair, kept in the form kotowari uses for translation
pairs:

- The English side has no suffix (`README.md`). The Japanese side sits beside it with the tag
  before the extension (`README.ja.md`).
- `<stem>.i18n.yaml` beside the English side maps each side's file name to the git blob hash of
  that side when the two were last confirmed to say the same thing.
- The first non-blank line after the title of each side is the switcher line: `English` and
  `日本語`, in that order on both sides, separated by ` | `, the side's own language as plain
  text and the other as a link to that side's file.

```markdown
# claude-statusline

English | [日本語](README.ja.md)
```

```markdown
# claude-statusline

[English](README.md) | 日本語
```

- A change to one side of a pair changes the other side and the record in the same commit.

Success: for every pair, both sides and the record exist, each side has its switcher line, and
`git hash-object <side>` equals the hash the record holds for that side.
Counter-example: a commit that edits `README.md` and leaves `README.ja.md` and
`README.i18n.yaml` as they were.

## Agent entry point

`AGENTS.md` at the root links to `docs/README.md`, which links to every document under
`docs/spec/`.

Success: `AGENTS.md` contains a relative link to `docs/README.md`, and every file under
`docs/spec/` is the target of a link in `docs/README.md`.
Counter-example: a specification added under `docs/spec/` that `docs/README.md` does not list.

## Licence

The repository is licensed under MIT or Apache-2.0, at the user's option. The texts are
`LICENSE-MIT` and `LICENSE-APACHE` at the root, and `Cargo.toml` says
`license = "MIT OR Apache-2.0"`.

Work of others that the repository contains or derives from keeps its copyright and permission
notice in `THIRD_PARTY_NOTICES.md` at the root: one section per source, naming the source, the
files in this repository that come from it, and the notice's text as its owner publishes it. The
width table `crates/statusline-core/src/eaw_table.rs` comes from the Unicode Character Database
(`EastAsianWidth.txt`), under the Unicode License V3 published at
<https://www.unicode.org/license.txt>; the generated file names `THIRD_PARTY_NOTICES.md` in its
header.

Success: both files exist at the root and every package in the workspace inherits that licence;
`THIRD_PARTY_NOTICES.md` has a section for the Unicode Character Database whose notice text
equals <https://www.unicode.org/license.txt>, checked by a person comparing the two.
Counter-example: a crate in the workspace with no licence field, or a release that carries the
width table with no Unicode notice beside it.

## Releases

The program reaches a machine only through a release: dotfiles installs it with mise's GitHub
backend (`"github:ba0918/claude-statusline"`), which downloads a release's archive.

- The version is the `version` under `[workspace.package]` in the root `Cargo.toml`, inherited by
  every package, and declared nowhere else. `claude-statusline --version` prints it.
- Versions follow Semantic Versioning. Below 1.0.0, a new feature or a change that breaks what a
  user relied on raises the minor number, and a fix raises the patch number.
- `CHANGELOG.md` records what a user of the program can notice: one section per release, newest
  first, under an `Unreleased` section at the top. An entry is written in the commit that makes
  the change, says what changed and what that does to someone who has the program installed, and
  is marked `**BREAKING**` when it breaks what a user relied on.
- A release is one commit that sets the new version, turns `Unreleased` into the heading
  `## [<version>] - <date>`, adds the comparison link `[<version>]: <url>` (a first release links
  to its tag), and leaves a new empty `Unreleased` above it.
- CI runs the checks on every push and pull request: `cargo fmt --check`, `cargo clippy` with
  warnings as errors, and `cargo test`, the tests on both `x86_64-unknown-linux-gnu` and
  `x86_64-unknown-linux-musl`. On a push to `main`, after the checks pass,
  it releases when the manifest's version has a dated changelog heading and a comparison link and
  the tag `v<version>` does not exist yet; any other push releases nothing. Releasing builds the
  binary for `x86_64-unknown-linux-musl`, checks that its `--version` prints the manifest's
  version, packs it and `THIRD_PARTY_NOTICES.md` at the root of
  `claude-statusline-v<version>-x86_64-unknown-linux-musl.tar.gz` with a `.sha256` file beside it, creates the tag and the release with the changelog section as
  its notes, and reads back that the release carries both files.
- The first release also carries the `README.md` pair of [Document languages](#document-languages).
- A pushed tag is never moved or reused. A mistake in a release is fixed by a new release.

Success: for every tag `v<version>`, `git show <tag>:Cargo.toml` holds that version,
`git show <tag>:CHANGELOG.md` has a `## [<version>]` heading, and the release carries the
archive and its `.sha256`.
Counter-example: a feature merged into `main` with the version unchanged and no entry under
`Unreleased`: installed copies never receive it, and nothing records that it is waiting.

## Not built

- An automatic check that a pair's two sides agree.
- Builds for any target other than `x86_64-unknown-linux-musl`: dotfiles installs only on Linux
  x86_64.
