# Evidence

What revy-explain adds to `common/evidence.md`. The explained revision is the revision under study
(`common/evidence.md` § Snapshot), fixed by mode:
- `pull-request`: the PR's base and head, per § Worktrees;
- `review-report`: the revision the report reviewed, per [review-report.md](review-report.md);
- every other mode: a snapshot of the working tree.

## Worktrees

Beside the snapshot and named-commit worktrees, a pull request takes two. Read its state, base branch, head sha,
merge commit and commits from the host, and fetch its head, and its merge commit when merged. Once a PR is merged,
the merge-base of its base branch and head is the head itself, so the base follows the PR's state:

| PR | Base |
|---|---|
| open | the merge-base of `origin/<base branch>` and the head |
| merged by a merge commit — one with two parents | that commit's first parent |
| squash- or rebase-merged | the parent of the PR's first commit |

Record both shas in `Request`, and build detached worktrees on them: `<dir>/scratch/wt-head` and
`<dir>/scratch/wt-base`.

The render resolves paths against the explained revision's worktree, `--repo <dir>/scratch/wt-<name>`; a pull
request passes `--repo <dir>/scratch/wt-head --repo base=<dir>/scratch/wt-base`, and links the base side at the
base commit with `--link base=<web-url>@<base sha>` beside the head's plain `--link`.

## Runtime evidence

A probe script lives in `<dir>/scratch/probe/` and runs against a worktree, which stays the explained revision as
committed, since verifiers and the render read it. A ledger line citing a runtime artifact — a probe, its output —
is `via:runtime`, and cites the artifact as a path, `scratch/probe/<file>`; revy-render resolves it beside the log
and path-checks no `via:runtime` line.

When a test cannot run locally, the explained revision's CI job log is its runtime evidence: a `via:doc` line citing
the job URL, naming the commit the job ran, and quoting the log lines that show the result. A pass, local or CI,
backs the path the test asserts once its output tells that path apart from every way the test can skip or pass
vacuously — cfg gates, early returns, ignored errors; until then the path is an open item.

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
