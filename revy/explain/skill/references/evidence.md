# Evidence

What revy-explain adds to `common/evidence.md`. The revision under study is the explained one — the snapshot of
the working tree, a PR's head and base, or the revision a report reviewed.

## Worktrees

Beside the snapshot and named-commit worktrees, a pull request takes two:
- PR head: `git fetch origin +pull/<n>/head:revy-pr-<n>` (GitLab: `merge-requests/<n>/head`), then
  `git worktree add <dir>/scratch/wt-head revy-pr-<n>`.
- PR base: `git worktree add <dir>/scratch/wt-base $(git merge-base origin/<baseRefName> revy-pr-<n>)`.

## Bug that does not reproduce

Record the suspected reason and what would settle it (`common/evidence.md` § Runtime evidence) under Gaps, mark
the root cause a hypothesis wherever it appears, and go on with the explanation.

## Markers

| Marker | Means |
|---|---|
| `via:report` | quoted from the report under explanation; proves what the report says, not that it holds |

## Citations

For a pull request, say which side: `base:` or `head:`. A report: `report · <finding id>`; with several reports,
`report-<n> · <finding id>`.
