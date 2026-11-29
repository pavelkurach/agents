# review-report

The context a reader needs to understand every finding in a code review report. The report is the source of
truth: explain each finding as written — add none, drop none, re-rate none. When evidence contradicts a finding's
premise (the cited code is not there, the path cannot be reached), show the contradiction with its evidence ids
under that finding; the finding stays.

Copy each report verbatim into the directory, per SKILL.md § Files — from a path, pasted text, or the PR's review
comments — and cite it per [evidence.md](evidence.md) § Citations. Explain the revision each report reviewed: the
one the invoker names, else the one the report names — a commit, a branch, or a PR head — checked out per
`common/evidence.md` § Worktrees, a PR head per [evidence.md](evidence.md) § Worktrees. When neither names one,
explain the snapshot and say so under Gaps.

Finding order and severity come from the report as given, whatever its heading depth. A finding whose report id
is short (`F1`) keeps it; any other id shape (a slug) becomes `F<n>` in report order, with the report's id quoted
once in its Per finding entry. A report that gives severity only by section (`## Blocking`) gives each finding its section's name as its
severity.

A request for a report's unconfirmed suspicions (revy-review's `## Suspicions (unconfirmed)` sections) explains
each suspicion as a finding: its id is the report's `U<k>`, else `U<k>` in report order, its claim the `###` heading, its check the
suggested fix.

## Enumerate

| Enumerate | Scope |
|---|---|
| Findings | every finding in the report, in report order — its id, severity or Conventional Comments label as the report gives it, site, and claim, verbatim |
| Sites | the code each finding cites, at the reviewed revision |
| Flows | the flow each finding runs through, trigger to failure — its entry points, actors, stages, and branches per [how-it-works.md](how-it-works.md) § Enumerate |
| Triggers | the input or sequence that makes each finding bite, as the report states it; reproduced when runnable |
| Causes | per finding, a deep root cause analysis per `common/evidence.md` § Root cause |
| Effects | what each finding does to the user, the data, and the consumers |
| Shared ground | findings that share a site, a flow, or a cause |

## Body

1. **At a glance** — a count line per severity or label, in the report's words (`blocking: 2 · non-blocking: 3`),
   then a table: finding, its severity or label verbatim (`blocking`, `issue (non-blocking)`, …), site, what
   breaks in one clause; blocking rows first, then the rest in report order. The Map marks where each finding
   sits.
2. **Per finding**, in report order, each under a heading `### <finding id> — <title>`. The heading answers to
   `#f1` too, and every bare `F1` in text links to it with a preview, so cite it bare or as `[F1](#f1)`. Each holds:
   - the finding, quoted;
   - the flow as a diagram, the failing edge marked `failure` and the site `focus`;
   - the code at the site, as a code block;
   - the trigger as given / when / then rows, with the reproduction when one ran;
   - the cause as a flowchart of the chain, each hop cited, the root cause marked `failure`, then what else it
     breaks;
   - the effect — what the user sees, what data or consumer is hurt;
   - the report's suggested fix, quoted, when it has one.
3. **Shared ground** — a diagram linking findings that share a site, a flow, or a cause.
