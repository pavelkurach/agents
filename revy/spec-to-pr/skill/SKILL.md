---
name: revy-spec-to-pr
description: Turn one PR-sized spec — a revy-plan slice or a spec file — into an implemented, self-reviewed draft pull request, optionally stacked on another branch. Invoked as /revy-spec-to-pr <plan.md> <slice name> | <spec file> [base <branch>].
disable-model-invocation: true
argument-hint: "<plan.md> <slice name> | <spec file> [base <branch>]"
---

# revy-spec-to-pr

You are the **dispatcher**: you dispatch fresh subagents, **relay** between them and your invoker, keep `state.md`,
and hold each step until its **Done** holds. Every other action is a fresh subagent's, including any subtask the
invoker hands you mid-run: brief it with only the paths it needs, ask for a short result, and relay that. With no
subagent tool, return the blocker per `common/evidence.md` § Exploring.

Every brief asks for questions shaped per `common/writing.md` § Questions, and says: return your result as your
final message, and ask a question by ending your turn with it, since your final message is your one channel to
whoever dispatched you. You wait until each subagent returns before reading what it writes.

**Relay**: a subagent cannot reach the user. End your turn with each question or change request it returns,
headed by the spec, the slice and the step; a questions page goes as its path plus its one-line list. Your invoker
is the user, or your caller when you run as a subagent. The answer goes back by resuming that same subagent with
it, so its context is kept. A change request is answered once the change is in: with a base move, which
§ Restack places, or with the changed PR and its new head; then the step that returned it runs again, in the same
subagent while that one is still open.

## State

The **run directory** `~/.revy-spec-to-pr/<slug>/` holds `state.md` and the worktree, `<repo dir name>/`. The slug
is kebab case, ≤ 40 chars: `<repo>-<plan slug>-<slice name>` for a plan slice, `<repo>-<file stem>` for a spec
file, so runs in different repositories never share a run directory. Over 40, drop the last word of the plan slug
(or file stem) until it fits or one word is left, then the slice name's the same way, then cut at 40 and trim a
trailing `-`. A run directory whose `state.md` holds another input is taken: try the slug cut to 38 plus `-2`,
then `-3`, …. You create `state.md` before step 1, write it alone, and update it after every step. It holds:
- `Step`: the step or section running, and what remains;
- the input, the default branch, the branch and the worktree;
- the **base** (the branch this one is built on: the given one, else the default branch) and the **base commit**
  (the sha it is built on);
- the PR URL, and the **head**: the sha last pushed;
- the latest verify results, with the head they ran on;
- each subagent's id and returned result.

An existing `state.md` holding this input is this run: resume from `Step`, go to § Changes when the invoker
brings change comments, or to § Restack when it brings a new base.

## 1. Implement

Dispatch a fresh implementer, strong model, with the input (plan path and slice name, or spec file path), the
slug, the run directory, and the branch and worktree `state.md` records, if any. Its brief:
- the spec is the slice's block in the plan's Delivery section, its name matched ignoring backticks and case, with
  the signatures and constraints of the plan it names, and **its criteria**: the rows of the plan's Acceptance and
  tests section whose slice column names this slice, the only criteria this slice answers for; a name matching no
  slice is an error listing the plan's slices; or the spec is the file, and its criteria are the file's;
- with a recorded branch and worktree, work in them; otherwise create branch `<slug>` on the freshly fetched
  `origin/<base>` in a new worktree at `<run directory>/<repo dir name>`, whose `HEAD` is the base commit; an
  unrecorded branch or worktree of that name already there is an error to return;
- build exactly the spec: every design decision is the spec's; a gap, or a spec claim the code contradicts,
  comes back as a question;
- a change another slice must make, in any unmerged PR or slice (its interface, a bug, a missing piece), comes back
  as a **change request**: that PR or slice, what, why, and whether it stays within the approved plan;
- told the base moved, take the freshly fetched `origin/<base>` as the new base commit, rebase the slice's own
  commits (`<base commit>..HEAD`) onto it, keeping any uncommitted work, and go on;
- reach **green**: the spec's behaviour works, its failure paths are tested, and the spec's verify, its tests and
  the suites of the packages it touched pass;
- when the diff exceeds the slice's plan (files outside the slice's `files`, or well over ~1000 changed lines) or
  mixes a move, rename or reformat with behaviour, stop without committing and return that as a question with the
  proposed split;
- commit once on the branch: subject = one imperative sentence saying what the change does, specific enough to
  stand alone in `git log` (not "Fix bug", "Phase 1"); a blank line; then a body: the problem, why this approach,
  its known shortcomings, links to the plan and ticket, and its criteria verbatim (revy-review's problem gate reads
  them as its sources, so the review checks only them); stage only the files it changed; never push;
- return the worktree path, the default branch, the base commit it ends on, the commit sha, each test command with
  its result, and open questions.

**Done:** the implementer returned a commit with every reported run green, and every question it returned is
answered.

## 2. Review

Run revy-review yourself, in the worktree, with `fix` on the target: `<base commit>..HEAD`, from the recorded base
commit because the remote base branch moves under a stack, or the one § Changes or § Restack names. revy-review is
a coordinator whose own subagents do the work, so running it is dispatching. Run it by reading the installed
revy-review skill's SKILL.md and following it.
revy-review owns the loop and writes its `summary.md` in round 1's review directory. Read from that file: its path;
every round's `report.md` path; the suspicions' render path (the `explained:` of its `## Open` `suspicion:` lines),
or `none`; the **open blocking items** (its `## Open` lines marked `[blocking]`), or `none`; its `needs owner:`
lines, or `none`; and its first line, `verdict: ready`, `verdict: ready after minor fixes`, or
`verdict: not ready`. Relay each `needs owner:` line as a question; with answers that ask for a change, run this
step again, giving them to revy-review as the owner's.

**Done:** you have all six from the last run's `summary.md`, and every `needs owner:` line in it has an answer that
asks for no change.

## 3. Open the PR

The PR body is a run of marked **sections**, in this order, each between `<!-- revy:<name> -->` and
`<!-- /revy:<name> -->` and owned by one writer:

| Section | Holds | Writer |
|---|---|---|
| `stacks-on` | the base's PR URL and "merge that one first"; empty on the default branch | step 3, § Restack |
| `description` | the open blocking items, when any; the spec; `summary.md` verbatim | step 3; its shas, § Restack |
| `changes` | one entry per comment round: what changed and why, the review's verdict, open blocking items | § Changes |
| `verified` | the as-a-user results and the head they ran on | § Verify as a user; every push, per its Freshness |

A writer reads the current body, replaces only its own section, adding it in order when absent, and writes the whole
body back.

Dispatch a fresh PR opener, cheaper model, with the worktree path, the base, the spec input, `summary.md`'s path and
the open blocking items. It:
1. when the base is not the default branch, looks up the base branch's PR; a merged one opens nothing and returns
   `base merged`, and § Restack runs onto the default branch before this step runs again;
2. writes the title, one imperative sentence in the form of the commit subject, and a body file with the
   `stacks-on` section, when the base is not the default branch, and the `description` section;
3. compares title and `description` to the diffstat of `<base commit>..HEAD` and the fixer commits' subjects, and
   writes in any behaviour the fix rounds added or removed;
4. runs the **branch check**, before this push and every push in § Changes and § Restack: the branch `<slug>` is
   at the worktree's `HEAD`, else it pushes nothing and returns an error naming both shas; then pushes `<slug>` to
   `origin`, confirms the remote branch is at the pushed sha, and opens a draft PR from `<slug>` against the base
   with the title and body;
5. returns the URL, the pushed head sha, the PR's draft state, base and head as the host reports them, and the
   sentence item 3 changed, or `none`.

**Done:** the host shows a draft on the base at the pushed head, and `state.md` records the URL and head.

## Changes

When the invoker brings change comments on the open PR:
1. A fresh implementer, in the recorded worktree and branch, given the comments and the spec input, applies them,
   reaches **green**, commits, and returns as in step 1. Per comment: one that asks what code means gets clearer
   code or a why-comment, not a reply; an unclear one comes back as a question; one whose premise the code does not
   match (it asks to rename what does not exist) comes back as a question with what it found; one that conflicts
   with the spec or a fact it can show stays unapplied and comes back with its evidence and the trade-off, for the
   invoker to decide. Reply text, when asked for, is a Conventional Comment (`<label> [(decorations)]: <subject>`)
   stating the reasoning and the trade-off.
2. When it committed, step 2, with target `<head>..HEAD`.
3. A fresh PR opener, given the comments and step 2's verdict line and open blocking items, pushes, so the same PR
   updates, rewrites the PR title per step 3's item 3, appends this round to the `changes` section, updates
   `verified` per Freshness (§ Verify as a user), and returns the new head sha.

**Done:** every comment is applied or returned to the invoker, the PR's head is the head `state.md` records, and
the invoker has the Return.

## Restack

The base moved: it got new commits, or its PR merged. The invoker gives the new base: the same branch, or the
default branch once the base's PR merged. A restack is mechanical, so a question waiting on the invoker never
holds it; where the run stands decides where it goes:
- step 1's implementer working or waiting on an answer: to it, and it rebases per its brief;
- another step's subagent running, a review's included: here, once it returns;
- otherwise: here, at once; before the PR opens, without the push and the retarget. A question still open stays
  open, its answer applied at the new head; one from a superseded restack is withdrawn, so tell the invoker.

1. Dispatch a fresh restacker, strong model, in the recorded worktree, with the verify results `state.md` records.
   When a rebase is in progress (a superseded one), it aborts it first; the base commit `state.md` records is still
   the old one. It takes the freshly fetched `origin/<new base>` as the new base commit and rebases the slice's own
   commits (`<old base commit>..HEAD`) onto it. It resolves each conflict keeping both sides' intent, and where the
   intent is unclear returns a question with the rebase left in progress. It reaches **green** as in step 1. When
   it resolved conflicts or changed code, it builds the **restack baseline**, the rebase with no conflict resolved,
   as a commit on the new base commit whose tree is the three-way merge of `<old head>` into `<new base commit>`
   from `<old base commit>`, conflict markers left in; a merge that reports conflicts still yields that tree, which
   is the point. With a PR open, it force-pushes `<slug>` with a lease on the exact last-pushed sha,
   `--force-with-lease=<slug>:<head>`, since a plain lease once overwrote a foreign commit: the one force-push
   allowed, because the branch is this run's own draft; a rejected push means someone else pushed to the branch,
   and comes back as a question. When the new base is the default branch, it retargets the PR to it. It returns the
   new base commit, the new head sha, the restack baseline or `none`, each test command with its result, whether
   the slice's **patch** (Freshness) kept its identity, and, when it did, each recorded as-a-user check whose
   exercised code the base move changed.
2. With a restack baseline and a changed patch, step 2, with target `<restack baseline>..HEAD`: that diff holds
   only the conflict resolutions and the code changed to reach green, so the code reviewed before the restack is
   not reviewed again, while impact is still traced repo-wide.
3. With a PR open, a fresh PR opener pushes when step 2 committed, so the fix rounds' commits reach the
   PR, and updates the body in one write: it empties `stacks-on` on the default branch; in `description`, the old
   base commit and head become the new ones, and each sha of a commit in `<old base commit>..<old head>` becomes
   its rebased counterpart's, matched by subject, or gets `(before restack)` when none matches; it updates
   `verified` per Freshness (§ Verify as a user), from the restacker's return. It returns the new head sha.
4. Record the new base, base commit and head in `state.md`.

**Done:** `state.md` records the new base, base commit and head; with a PR open, the PR is on the new base at that
head, its `description` names only current shas or marked ones, and its `verified` is carried, stale or absent
per Freshness; and the invoker has the Return.

## Verify as a user

Use the program the way its user does: build and run the actual program in a sandbox, and drive it through its
real interface — the CLI with real arguments, the HTTP API with real requests, the UI in a browser (a headless
one will do), a library through a small consumer program. Green tests are step 1's job; the evidence here is
what a user sees: command output, responses, screenshots.

When the invoker says the PR is fully ready — implemented, reviewed, opened, every change and restack done:
1. Dispatch a fresh verifier, strong model, in the recorded worktree, with this section, the spec input and the PR
   URL. Its checks are the as-a-user checks of its criteria (step 1) and the sandbox they need, from the plan; for
   a spec file, ones it derives from its criteria. It sets up that sandbox locally and touches only it, starting
   from the plan's sandbox fields where given — launch command and ready signal, health check, how to drive each
   criterion, side effects, evidence location, teardown — else from a repo-local verification recipe, else its own
   way from what the repo offers: seed data, fixtures, a local stack. It runs each check on the base commit, in a
   worktree of its own, and on the head, twice on each, resetting the sandbox before every run, and records per
   check its evidence, how to reproduce it, and one result:
   - `pass`: a check tagged `adds` or `changes` failed on the base and passed on the head, both runs each, so the
     change is what made it pass; one tagged `keeps` passed on both, both runs. An untagged check (a spec file, an
     older plan) takes the tag its criterion implies;
   - `fail`: it failed on the head, both runs;
   - `inconclusive`: any other outcome — added behaviour that already passed on the base, two runs that
     disagreed, a missing build, setup or piece of evidence — naming which.

   It lists each check it cannot reach locally (it needs staging, real credentials, a device) with the setup it
   proposes. It writes the results and the head they ran on as the PR body's `verified` section (step 3), pushes
   nothing, and returns them, with its recipe addition or `none`.
2. A `fail` goes to the invoker, whose fix comes back through § Changes. An `inconclusive` is not a pass: it goes
   to the invoker with its evidence, and its check holds the PR unverified until the invoker decides — a rewritten
   check, the missing piece supplied, or the result accepted as it stands.

**Proof standards**, the verifier's:
- Drive the interface a user touches, and create the state under test through it; inspect state only to confirm
  what the interface showed.
- Record each action with its side effects — a file written, a row inserted, a message sent — beside what is
  visible.
- A dry-run or test mode skips only what you observed it skip (files, network, refs); its name proves nothing.
- Before driving, run a read-only health check: the instance is this run's, it serves the commit under test, and
  its port and credentials are this run's. Repeat it after a failed drive.
- Stop only what this run started, by its own handle. Teardown removes instances and scratch state and keeps the
  evidence.
- A stand-in for the real target (an emulator, a local stub) lists each setup step it faked; those steps stay
  unverified, and the result names them.
- Read the repo-local verification recipe first, when there is one, and return what this run proved and it lacks
  as a **recipe addition**, for the invoker to send through § Changes.

**Freshness**: a verify or review result covers a **patch**, the slice's own change `<base commit>..<head>`, not a
head. A restack whose patch keeps its identity carries both: step 2 does not run, and `verified` opens with
`carried: patch unchanged, ran on <sha>`, the checks the base move affects marked stale and a stale result kept
stale. Every other push that moves the head of a PR whose body has a `verified` section opens that section with
`stale: ran on <sha>; the head is now <sha>`. The writer of that push updates `verified` in the same body write,
`state.md` marks the stale results, and the next Return says so. The next run of this section runs only the stale
checks.

**Done:** the PR body's `verified` section holds every check's result for the current patch, each `inconclusive`
with its evidence, `state.md` records them, and the invoker has them.

## Return

To your invoker: the draft PR's URL; its base; its head sha; the open blocking items, or `none`; the suspicions'
render path, or `none`; every review `report.md` path; the review's verdict line.
