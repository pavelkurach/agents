# agents

Agent tooling I use day to day.

## revy

A cohesive software-engineering suite for coding agents: **explain** the problem, **plan** the change,
**spec-to-pr** each slice into a reviewed pull request, **review** what a change breaks, with **render** turning any
of the markdown into one polished page. **solve-ticket** drives the whole flow on one ticket. Skills live under
[`revy/`](revy); each is symlinked into `~/.claude/skills/` under its `revy-<name>` name (run from the repository root).

### revy-explain

[`revy/explain`](revy/explain) answers how something works, and lays out the full context of a task, a pull request
to review, every finding in a review report, or a piece of code: picture first, from first principles, for a reader
with no prior context, every claim backed by evidence. Follow-up questions land in the explanation's FAQ.

- `skill/SKILL.md`: the workflow (frame, explore, draft, verify, render, follow-ups).
- `skill/references/`: its sections and look, its evidence on top of `common/` (a link to [`revy/common`](revy/common), the rules shared with revy-plan), and one shape per mode (`how-it-works`, `task`, `pull-request`, `review-report`, `code`).

Each explanation lives in `~/.revy-explain/explanations/<slug>/`: `explanation.md`, `log.md` (status, request,
evidence ledger), `render/` (the rendered page). `revy-plan` reads a matching explanation as the user's baseline.
Rendering goes to the skill named in `~/.revy-explain/config.toml` (asked for on first run); its writing follows
the markup contract in `revy/common/writing.md`, which revy-render implements:

```toml
renderer = "revy-render"
```

```
ln -s "$PWD/revy/explain/skill" ~/.claude/skills/revy-explain
```

Invoke as `/revy-explain <question | task | PR | report | code>`.

### revy-plan

[`revy/plan`](revy/plan) plans a non-trivial change evidence-first, before implementation: full impact traced, every
requirement clarified, reviewed by lenses picked for what the change touches.

- `skill/SKILL.md`: the workflow (capabilities, frame, explore, decide, draft, review, converge, present).
- `skill/references/`: its evidence on top of `common/` (a link to [`revy/common`](revy/common), the rules shared with revy-explain; impact lanes), design, reviewer lenses, its sections and presentation.

Each plan lives in `~/.revy-plan/plans/<slug>/`: `plan.md`, `log.md` (evidence, decisions, review history),
`presentation.md` (how to render it). Rendering goes to the skill named in `~/.revy-plan/config.toml` (asked for on first run):

```toml
renderer = "revy-render"
```

```
ln -s "$PWD/revy/plan/skill" ~/.claude/skills/revy-plan
```

### revy-spec-to-pr

[`revy/spec-to-pr`](revy/spec-to-pr) turns one PR-sized spec, a slice of a revy-plan plan
(`<plan.md> <slice name>`) or a spec file, into a draft pull request: a fresh subagent implements it to green and
commits, the coordinator runs revy-review in `fix` mode on the branch (a coordinator skill, so running it is
dispatching), and the draft PR carries the spec and the review's final summary. The coordinator only dispatches and
relays; change requests on the open PR run the same loop again. The PR body is a run of marked sections, each with
one writer that replaces only its own, and every push first checks that the branch is at the worktree's HEAD.
With `base <branch>` the PR stacks on that branch instead of the default one, and its body says to merge the base's
PR first. A slice answers only for the plan's acceptance criteria its slice column names, and returns a change
another slice must make as a change request. When the base moves (new commits, or its PR merged), § Restack runs
at once, even while a question waits: it rebases the branch onto it, reaches green, force-pushes with a lease,
retargets the PR to the default branch once the base merged, and updates the body's shas. After a conflicted
restack, the re-review covers only the resolution: the range from the rebase with conflicts unresolved to the new
head. Once the PR is fully ready, § Verify as a user runs the plan's as-a-user checks in a local sandbox under
proof standards (the real interface, side effects recorded, a read-only health check first, only its own processes
stopped), twice on the base and twice on the head, and records each result, with how to reproduce it, in the PR
body: `pass` only when the check failed on the base and passed on the head, `fail`, or `inconclusive`, which goes to
the invoker with its evidence. Results cover the patch, not the head: a restack that leaves the patch unchanged
carries the verify and review results and re-runs only the checks the base move affects; any other push marks them
stale.

Each run directory, `~/.revy-spec-to-pr/<slug>/`, holds `state.md` (step, input, branch, worktree, base and base
commit, PR URL and pushed head, verify results, each subagent's result) and the worktree the branch is built in. It
returns the PR URL, its base and head, the open blocking findings (or `none`), the explanation of the review's
unconfirmed suspicions (or `none`), the review report paths, and the review's `verdict:` line. Needs revy-review
(and, for suspicions, revy-explain) installed, plus the code host's CLI (`gh` for GitHub).

```
ln -s "$PWD/revy/spec-to-pr/skill" ~/.claude/skills/revy-spec-to-pr
```

Invoke as `/revy-spec-to-pr <plan.md> <slice name> [base <branch>]` or `/revy-spec-to-pr <spec file> [base <branch>]`.

### revy-review

[`revy/review`](revy/review) reviews a change for what it breaks: a problem gate that also sets the review's depth,
one to four lens reviewers that trace impact beyond the diff and probe edge cases against base, specialists that each
review one focus, at `full` depth an adversary that attacks the reviewers' `fine` verdicts, parallel investigators for
unsettled doubts, one verifier, an editable report, a visual explanation of it, and a fix loop for self-review. A
curated rules base carries the non-obvious knowledge; a small Rust CLI validates every step.

- `skill/`: `SKILL.md` (the coordinator's steps), subagent briefs, `rules/`, `reviewers/` (specialists), `examples/`.
- `cli/`: the `revy-review` binary the skill runs. Install, commands and tests: [docs/cli.md](revy/review/docs/cli.md).
- `docs/spec.md`: principles, file formats, what `revy-review check` enforces, and why.
- `ingest/`: the `revy-rules-ingest` skill, which turns a book, article, postmortem or escaped-bug PR into rules.

```
cargo install --path revy/review/cli
ln -s "$PWD/revy/review/skill" ~/.claude/skills/revy-review
ln -s "$PWD/revy/review/ingest" ~/.claude/skills/revy-rules-ingest
```

- `/revy-review` reviews the current branch; `/revy-review <PR/MR | commit | A..B>` reviews that target.
- `/revy-review fix` reviews your branch and fixes the findings on its own; nothing waits for you. Fixes land in the
  worktree that has the branch checked out; uncommitted tracked work there is first committed as
  `wip: revy-review snapshot` (undo: `git reset --soft HEAD~1`). Each round re-reviews only the previous round's
  fixes, at a depth that follows their severity, for at most 5 rounds; one commit per round, never pushed. It ends
  with one summary per round and what is left open.

Reviews live in `~/.revy/reviews/<repo>/<target>/<base7>..<head7>/`; `report.md` there is the report you edit before
posting. Every finding names its root cause, the decision that makes it possible, and the sibling sites that share it.
A finding whose claim rests on runtime behaviour, and outside `fix` every blocking one, comes with a test that fails
at head wherever its code can run here, committed on a local `revy/<head7>/proofs-<n>` branch; `report.md`'s
`## Proofs` names them and how to run or drop them. They are never pushed, and in team mode the PR branch is never touched.

**Extending.** Rules (one question a reviewer must answer where the diff matches a condition) and specialists (an
extra reviewer with its own focus) ship in `skill/rules/` and `skill/reviewers/`. Yours go in `~/.revy-review/`,
loaded after the built-ins; a specialist file with a built-in's name extends it instead of replacing it:

```
~/.revy-review/
├── rules/<topic>/<id>.md     # one rule per file; the folder is its topic, the file name its id
└── reviewers/<name>.md       # one specialist per file; the file name is its name
```

A rule, `~/.revy-review/rules/payments/amount-as-float.md`:

```markdown
# amount-as-float
langs: python, typescript

When: The diff stores, computes or serializes a money amount.
Ask: Is the amount an integer of minor units or a decimal type end to end, including JSON and the database column?
Not when: display-only formatting of an amount that is never stored or summed.
Report as: `<amount>` is a float, so `<operation>` rounds cents; fix: integer minor units or Decimal end to end.
```

Formats: `revy/review/skill/rules/README.md` and `revy/review/skill/reviewers/README.md`. To share a company pack,
keep `~/.revy-review/` in a git repository and clone it there. Your tone for posted comments goes in
`revy/review/skill/voice.md`.

### revy-render

[`revy/render`](revy/render) renders a markdown plan or document, with an optional `presentation.md`, into one
polished, self-contained HTML page: highlighted code, linked file paths, colour-coded status, diagrams. It is the
default renderer of revy-explain. `skill/references/` documents the components and visuals; `skill/render/` is the
Node package (`npm install --prefix revy/render/skill/render`, then `npm test` there).

```
ln -s "$PWD/revy/render/skill" ~/.claude/skills/revy-render
```

### revy-solve-ticket

[`revy/solve-ticket`](revy/solve-ticket) is the full flow on one ticket, with the user keeping full understanding and
every decision:

0. **Prior work**: a subagent looks for an open or merged PR, commits, a branch or a claim on the ticket; the user decides whether to continue, adopt it, or stop.
1. **Explain**: revy-explain in `task` mode; the user's questions land in its FAQ until they say they understand.
2. **Plan**: revy-plan with the explanation as baseline; its questions are relayed to the user, later ones land in the plan's FAQ, until the user approves.
3. **Implement**: a tree of stacked draft PRs from the plan's Delivery, built without waiting for merges, so the user can test any part of the feature, up to all of it, before merging. A slice is built, in parallel with the other ready ones, once at most one of its `needs` is unmerged and that one has an open PR, which becomes its base. The stage runs while the user is away: a question parks only its slice and the slices that need it, and waits in a batch for the user's return. A slice that needs a change in any other unmerged slice gets that PR changed, then re-runs its blocked step; changes to a PR restack its children, even while they wait on questions; a merge (said by the user, confirmed on the host) restacks its children and every other PR on the default branch onto the new default branch, and frees the slices waiting on it. Whenever two unmerged stack tips exist, a scratch integration worktree merges them all, nothing pushed, so a conflict between siblings becomes a change request before any merge; whole-feature QA runs there. The user gets the stack as a tree, marks PRs ready, merges in that order, and can ask for QA of whatever they name: a slice, a group of slices, or the whole feature, before or after merging. Before any merge, the dispatcher proposes, unasked, verifying each fully ready PR or testable unit from the user's side in a sandbox, and the result reaches the user before they merge; it covers the patch, so a restack that leaves the patch unchanged keeps it and any other moved head is proposed again; an inconclusive check goes to the user with its evidence; and the user may decline.

The coordinator is a pure dispatcher: every other action, a mid-run subtask included, goes to a fresh subagent.
Subagents cannot reach the user, so the dispatcher relays every question and resumes the same agent with the answer; a subagent's final message is its one channel back, and the dispatcher waits until each returns.
Each stage's agent runs its skill on the user's behalf by reading its `SKILL.md` and following it, the user's request
covering it; an agent that needs subagents and cannot start one reports a blocker.
Progress is checkpointed in `~/.revy-solve-ticket/<slug>/state.md`, so a new session resumes it. Needs revy-explain,
revy-plan, revy-spec-to-pr and revy-review installed, plus the code host's CLI (`gh` for GitHub).

```
ln -s "$PWD/revy/solve-ticket/skill" ~/.claude/skills/revy-solve-ticket
```

Invoke as `/revy-solve-ticket <ticket | issue URL | description>`.

## summarize-technical-book

[**skills/summarize-technical-book**](skills/summarize-technical-book) — turns a technical PDF or
EPUB into a decision-focused engineering notebook: concise context, durable learnings, transferable
concepts, selective technologies/APIs, critical commentary, and a deduplicated book-wide synthesis.
Ships its own extraction, schema, assembly, and validation tools.

```
ln -s $PWD/skills/summarize-technical-book ~/.claude/skills/summarize-technical-book
```

MIT.
