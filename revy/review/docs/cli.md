# revy-review CLI

A small Rust binary, `revy-review`, that the skill runs to validate every step. Principles, file formats and what
`check` enforces are in [spec.md](spec.md).

## Install

From the repository root; the skill links into your harness's skills directory (Claude Code: `~/.claude/skills`):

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
revy-review next <round commit> --depth <full|focused|light> --why "<why>"
                      # from a round's directory: create the next fix round's directory, print its path
```

Reviews live under `~/.revy/reviews/` ([spec.md](spec.md) § Review directory); `report.md` in a review's directory
is the report you edit before posting.

`revy-review rules` names every broken rule or specialist file; fix it before reviewing.
