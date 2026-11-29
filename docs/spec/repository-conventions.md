# Repository conventions

What holds for the whole repository: which documents exist in which languages, and where an
agent starts reading. The program's own behaviour is in its specification, which is added when
it is designed.

These conventions are the ones of the `claude-mods` repository, carried over at the owner's
request and cut down to what applies to a repository that holds one program and is not
published.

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

## Not built

- The `README.md` pair itself: it is written when the program exists and there is something for
  a user to read.
- A licence: the repository is private and for its owner's own use.
- Rules for versions, a changelog and releases: they are decided together with how the program
  is installed.
- An automatic check that a pair's two sides agree.
