# revy-review CLI

A small Rust binary, `revy-review`, that the skill runs to validate every step. Principles, file formats and what
`check` enforces are in [spec.md](spec.md).

## Install

From the repository root:

```
cargo install --path revy/review/cli    # puts `revy-review` on PATH
ln -s "$PWD/revy/review/skill" ~/.claude/skills/revy-review
```

Tests: `cd revy/review/cli && cargo test`.

## Commands

```
revy-review rules     # validate the rules and specialists, print the rules index
revy-review check     # validate every file in a review directory and the accounting across them
revy-review sync      # render report.md from a clean review, or read back your edits; prints the verdict and summary
revy-review comments  # print the post-ready comments from report.md
```

Reviews live in `~/.revy/reviews/<repo>/<target>/<base7>..<head7>/`, `<repo>` being the main worktree's name, so
all worktrees of a repository share them; `report.md` there is the report you edit before posting.

`revy-review rules` names every broken rule or specialist file; fix it before reviewing.
