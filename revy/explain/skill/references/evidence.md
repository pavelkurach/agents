# Evidence

What revy-explain adds to `common/evidence.md`. The explained revision is the revision under study
(`common/evidence.md` § Snapshot), fixed by mode:
- `pull-request`: the PR's base and head, per § Worktrees;
- `review-report`: the revision the report reviewed, per [review-report.md](review-report.md);
- every other mode: a snapshot of the working tree.

## Worktrees

Beside the snapshot and named-commit worktrees, a pull request takes two. Read its revisions with
`gh pr view <n> --json state,baseRefName,headRefOid,mergeCommit,commits`; the head is `headRefOid`. Fetch it
with `git fetch origin +pull/<n>/head:revy-pr-<n>` (GitLab: `merge-requests/<n>/head`), and `mergeCommit.oid` too
when the PR is merged. Once a PR is merged, `git merge-base` returns its head, so the base follows the PR's state:

| PR | Base |
|---|---|
| open | `git merge-base origin/<baseRefName> <headRefOid>` |
| merged by a merge commit — one with two parents | `<mergeCommit.oid>^1` |
| squash- or rebase-merged | the parent of the PR's first commit, `<commits[0].oid>^1` |

Record both shas in `Request`, then `git worktree add --detach <dir>/scratch/wt-head <headRefOid>` and
`git worktree add --detach <dir>/scratch/wt-base <base>`.

The render resolves paths against the explained revision's worktree, `--repo <dir>/scratch/wt-<name>`; a pull
request passes `--repo <dir>/scratch/wt-head --repo base=<dir>/scratch/wt-base`.

## Runtime evidence

A probe script lives in `<dir>/scratch/probe/` and runs against a worktree, which stays the explained revision as
committed, since verifiers and the render read it. A ledger line citing a runtime artifact — a probe, its output —
is `via:runtime`, and cites the artifact as a path, `scratch/probe/<file>`; revy-render resolves it beside the log
and path-checks no `via:runtime` line.

## Bug that does not reproduce

Record the suspected reason and what would settle it (`common/evidence.md` § Runtime evidence) under Gaps, mark
the root cause a hypothesis wherever it appears, and go on with the explanation.

## Markers

| Marker | Means |
|---|---|
| `via:report` | quoted from the report under explanation; proves what the report says, not that it holds |

## Citations

For a pull request, a base-side path takes the `base:` alias, `base:src/a.rs:L3-L9`; a head-side path is bare. A
report: `report · <finding id>`; with several reports, `report-<n> · <finding id>`.
