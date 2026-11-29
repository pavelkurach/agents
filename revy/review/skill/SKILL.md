---
name: revy-review
description: Review a change for what it breaks — a PR/MR (number or URL), a commit or range `A..B`, or self-review of the current branch, where `fix` fixes the findings and re-reviews. Invoked as /revy-review [target] [fix].
---

# revy-review

You coordinate; subagents do the work. Your own actions: resolving the target (`git rev-parse`, `git merge-base`,
`git stash create`, `git status`, `git worktree list`, the snapshot commit; each as `git -C <repo>`), writing
`state.json`, running `revy-review` commands, creating and deleting files in review directories, finding
(`git -C <repo> branch --contains <commit> --list 'revy/*/proofs-*'`) and deleting proofs branches, talking to the
owner, and in team mode editing report.md on the owner's word and posting. Reading code, writing code or tests
and running tests go to a subagent, so your context holds only state and results.

Dispatch each subagent with your harness's mechanism: tell it to read the named brief (in this skill's directory) and
follow it, with the listed inputs, at its tier. Launch parallel subagents together and wait for each one's completion
notification before using its result; never poll (sleep, shell loops). A subagent that ends without its expected
output (rate limit, crash) is dispatched once more with the same brief, told what of its output already exists, to
redo only what is missing. You alone talk to the owner; subagents run to the end. With no subagent tool (this run is
nested too deep to dispatch), never do a step's work yourself: stop before that step and report a blocker naming the
step, the subagents it needs, and the fix: run revy-review from a shallower level, or raise
`CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` in `settings.json`'s `env` (subagent layers below the main conversation,
default 3). Every brief runs its commands in its own workspace (`git -C <workspace>`, or `cd` into it); only the
fixer's brief touches `<repo>`'s checkout. After every fixer, confirm `git -C <repo> branch --show-current` prints
`<branch>` (Target and state); when it does not, the loop stops on `wrong branch: <what is checked out>`, as on the
fixer's reply (4a step 3).

| Tier | Model | Roles |
|---|---|---|
| `top` | the strongest, at its highest effort | investigators, both modes |
| `strong` | a strong general model, default effort | problem gate, reviewers, specialists, adversary, verifier, fixer, explainer |
| `fast` | the cheapest capable model, low effort | setup |

Escalate a subagent one tier when `check`'s counts line for its file shows 0 contracts while the gate's depth
`why` names a contract, or 0 probes ran while it names concurrency. Re-dispatch it with the same `n` and output
path; its new file replaces the old one.

Run every `revy-review …` command from the review directory. Route each `check` error, prefixed with its file, to
the subagent that wrote that file; fix those in files you wrote. With `fix`, the owner is away from invocation: no
step waits for them, and 4a's final summary is all they see.

**Owner questions.** Wherever this skill says ask, the question follows `common/writing.md` § Questions, naming the
repo, the PR or branch, and the finding's id and title when it concerns one, with the recommended default, and
links a report.md or revy-explain section instead of restating it. A batch too long for chat becomes
`questions-<n>.md` in the review directory, rendered with the renderer in `~/.revy-explain/config.toml`.

## Target and state
`/revy-review [target] [fix]`
- no target: the current branch vs its merge-base with the default branch. Uncommitted work is reviewed as a
  snapshot commit: `head` = `git stash create` (empty output: `HEAD`); with `fix`, see below. Untracked files are
  unseen either way: tell the owner which (with `fix`: in the final summary). `target` is the current branch name.
- PR/MR number or URL: its head, fetched locally, vs its merge-base with its target branch
- `<commit>`: `commit^..commit`
- `<A>..<B>`: only that range; impact is still traced across the whole repository

Mode: `self` for the owner's own change (no target, own commit or range, or `fix`); `team` for someone else's
PR/MR. Ask if unclear.

The fixer commits on the reviewed branch. So with `fix`, before step 0 (without it, before a fixer the owner asks
for), find the worktree whose checked-out branch's `HEAD` is the target's head commit (`git -C <repo> worktree list
--porcelain`: an entry with a `branch refs/heads/<branch>` line, never a `detached` one; no target: the current one,
when it is on a branch). It is `<repo>` and `<branch>` the fixer's branch from then on; when none has it, stop and
tell the owner to check the change out on its branch. With `fix`, or when `head` is a `git stash create` commit, its
uncommitted tracked changes are committed there as `wip: revy-review snapshot` (for a stash `head`, before the
lookup, so it finds the branch), and that commit is head (the final summary names it).

Review directory: `~/.revy/reviews/<repo name>/<slug>/<base7>..<head7>/`, where `<repo name>` is the basename of
the main worktree (the parent of `git -C <repo> rev-parse --path-format=absolute --git-common-dir`), so every
worktree of one repository shares it; `<slug>` is `pr-<number>` for a PR (`mr-<number>` for a GitLab MR); for a
range `<A>..<B>`, from the branch, never the range: `<B>` when it names a branch, else the branch checked out at `<B>`
(for `HEAD`, the current one), else `<B>`'s short sha; else `target`; `/` → `-` in each, and every later review of
the change keeps it; `<base7>`, `<head7>` are the first 7 characters of each sha.
An existing one is this review: resume it (the owner may have curated report.md). Scratch files and builds go
under its `scratch/`. At the end of the review (with `fix`: of the loop), once the last subagent using it has
replied, `git -C <repo> worktree remove --force` each worktree still under `scratch/`, then delete `scratch/`. No
other worktree is touched.

Done when `state.json` holds `{"repo": "<abs path>", "target": "<target>", "base": "<sha>", "head": "<sha>",
"mode": "self" | "team", "round": 1, "skill": "<this skill's directory>"}`.

## 0. Setup and gate
Run `revy-review rules > rules.txt`; subagents read it by path, so the index stays out of your context. On a
non-zero exit, read only its error lines and ask the owner whether to fix those files or continue without them
(with `fix`: continue; the final summary lists them). You edit no rule file.

Then dispatch together:
- **Setup**: `setup.md` part `inventory`, `fast`; inputs: repo, base, head, the review directory. Ask the owner,
  in one batch, about its suggestions; approved ones go to `setup.md` part `install`, `fast`. With none, or with
  `fix`, ask nothing. Once `capabilities.md` is final, dispatch part `baseline`, `fast`, in the background.
- **Problem gate**: `problem.md`, `strong`; inputs: repo, base, head, the target, the review directory, whether
  the owner may be asked (self mode without `fix`). On `need goal`, ask the owner for a one-line goal and
  dispatch it again with it.

Done when `capabilities.md` is final, the baseline is dispatched, the gate has replied and `check` is clean.

`blocks: true` in `check`'s `problem.json` line stops the review here: dispatch the verifier (step 2) on the gate
items alone, run `sync`, and relay its summary (with `fix`: to no one yet).
- Self mode: offer to fix them; with `fix`, fix them unasked. One fixer (4a step 2), once, takes this gate-only
  `verified.json`, where the verifier merged the gate items into `F<k>` findings, minus the scope questions
  (4a step 1). Then review `base..<new head>` from step 0 in its own directory, with `capabilities.md`
  copied in and, of setup, only its `baseline` part. That review is round 1 of the loop (`round` 1; 4a's 5-round cap
  counts from it). When its gate still blocks, stop: its findings and its `sync` verdict go to the final summary.
- Team mode: ask whether to run the deep review anyway. If so, delete `verified.json` and `report.md` and go on
  to step 1 in this directory; if not, dispatch step 3's explainer and go on to 4b.

## 1. Reviewers
Record the gate's decisions in `state.json`: `"depth": {"level": "full" | "focused" | "light", "why": "<its why>"}`
and `"specialists": {"<name>": "dispatched" | {"skipped": "<its reason>"}, …}`; in a fix round, 4a step 4 sets both.
The level sets L, the number of lens reviewers: `full` 4, `focused` 2, `light` 1.

Dispatch together, all `strong`, each a separate subagent whatever the diff size; a clean context is what makes
each verdict independent:
- L lens reviewers with `reviewer.md`. `full`: lenses 1+2 and 3+4, then a second independent draw of 1+2 and
  3+4. `focused`: 1+2 and 3+4. `light`: one reviewer, all four. Lenses:
  1. contracts the change touches and every caller, consumer and producer
  2. failure: concurrency, interleavings, partial failure, cancellation, resources
  3. tests and edge inputs: the input matrix the code branches on, tests that pass by coincidence, boundaries
  4. design and simplicity: how sibling code and existing helpers do the same job, misuse, duplication, simpler
     data shapes
- one reviewer per dispatched specialist with `reviewer.md` and, in place of a lens, the files the gate's reply
  gives it.

Inputs for each: repo, base, head, a key `n` unique in this review (1, 2, …), its lens or specialist files, the
review directory, the `focus` note when there is one (always at `light`), the output path `reviews/<n>.json`.

Done when every reviewer has returned and `check` is clean.

## 1b. Adversary and investigators
At `full`, dispatch one adversary with `adversary.md`, `strong`, together with the investigators; inputs: repo,
base, head, the review directory, a fresh `n`.

`check`'s `open suspicions:` list holds every suspicion. Group them by the code or question they share (one
suspicion raised by several reviewers is one group) and dispatch together one investigator per independent group
(few suspicions: one), `investigator.md` suspicion mode, `top`; inputs: repo, base, head, the review directory,
its group's ids, a fresh `n`, and with `fix` that the owner is away. No suspicions: no investigators. When the
adversary returns with suspicions, dispatch investigators the same way, once, for the open ids that start with its
`<n>.s`. Route an `investigations` error naming a suspicion to the investigator whose group held it.

Done when every adversary and investigator dispatched has returned and `check` is clean.

## 2. Verify
Dispatch one verifier with `verifier.md`, `strong`, also when no review holds a finding: it writes `verified.json`.
Inputs: repo, base, head, the review directory, whether `fix` runs, `voice.md`.

Done when `check` is clean.

## 3. Report
`revy-review sync` renders `report.md` and prints a counts line, then the summary, which opens on its `verdict:`
line. Relay that summary, with the report's path, to the owner; in the fix loop, to no one. Done when `sync` is
clean.

Outside the fix loop (team mode, and self mode without `fix`): right after sync, dispatch one background explainer,
`strong`. Tell it: the owner invoked revy-review, which runs revy-explain on the owner's behalf as part of that
request; revy-explain is not model-invocable, so the Skill tool refusing it is expected, and it reads
`~/.claude/skills/revy-explain/SKILL.md` (the installed one: this skill may run from a git worktree) and follows it
in `review-report` mode on `<review dir>/report.md`, with the repo and the reviewed revision = head. Pre-answer its
step-1 questions: scope = that report; renderer = the one in `~/.revy-explain/config.toml`; anything else = its
recommended default. It returns the render path, the Answer line and the Gaps, or that revy-explain or its renderer
is missing: then ask the owner and dispatch it again. Go on to 4a or 4b meanwhile and hand the owner its result when
it lands.

## 4a. Self mode
Without `fix`, step 3's summary and the explanation are the delivery; when the owner then asks for fixes ("fix
all except F4"), run the loop below from its step 1 with their exclusions. With `fix`, the loop runs on its own:
review, fix, re-review, fix …. Every round still runs steps 2 and 3, since the fixer works from that round's
`verified.json` and `report.md`. Per round:
1. **Questions.** Each of `sync`'s `scope questions:` (in the change at all? split it?) is the owner's: it goes
   straight to the summary's `needs owner` with its question and joins the exclusions, no investigator, no fixer.
   Dispatch together one investigator in question mode per `question` finding (`sync`'s `questions:` list),
   `top`; inputs: repo, base, head, the review directory, its finding id, `n` = `q<k>`.
   Confirmed: its reply's severity, input and wrong outcome go to the fixer. Otherwise its one-line answer stands:
   when it rests on a fact the code does not show (an invariant, a guarantee a caller gives), it goes to the fixer as
   an answered question, to state as a comment where the code relies on it; else its id joins the exclusions.
2. **Fix.** Dispatch one fixer with `fixer.md`, `strong`; inputs: repo, `<branch>`, the review's original base, this
   round's review directory (the fixer takes every finding in its `verified.json`), the exclusions (the owner's, the
   questions step 1 excluded, and per earlier round its `verified.json` path with the ids its fixer's reply lines
   mark `listed`), the confirmed and the answered questions, the output path `fix-suite.md`. Round 5 dispatches
   none: its new findings are listed, not fixed, and the loop stops.
3. **Decide.** Another round follows when the fixer's reply has a blocking finding with any `fixed` outcome, or a
   non-blocking one in a round that was not `light`. Otherwise the loop stops; a `wrong branch` reply stops it too,
   and `summary.md`'s verdict is `not ready` with that line under `## Open`.
4. **Next round.** Review only the fix range `<this round's head>..<round commit>`, never the whole change again;
   impact is still traced repo-wide.
   Depth follows what this round fixed, first match: `full`, why `contract change: <fixer's line>`; `focused`, why
   `blocking fixed: <titles>`; `light`, why `only minor fixes`. From this round's directory, `revy-review next
   <round commit> --depth <level> --why "<why>"` creates the next round's and prints its path; its specialists are
   round 1's, each dispatched with round 1's files. The `focus` names `<this round's dir>/verified.json`
   and, per fixed finding, its id and regression test, or `fixed, no test` and the fixer's line on what changed; never
   the findings left open. Go to step 1 (Reviewers).

When the loop has stopped with unresolved suspicions — the owner's to settle — dispatch the explainer of step 3 on
them alone: the `## Suspicions (unconfirmed)` sections of every round's `report.md` (pass their paths; each report's
revision is `head` in its round's `state.json`), each suspicion explained as a finding, its check included. Wait for
it; when revy-explain is missing or fails, the final summary gives the reason (no question to the owner).

Then delete every `revy/<h>/proofs-*` branch, `<h>` each round's head7: the fixer ported their tests. Keep only a
branch holding the proof of a finding still open (listed, or not reproduced); for `proof conflicts`, the branch
containing the reply's commit is the summary's `kept branch`.

Done when round 1's review directory holds the final summary, `summary.md`, which you write (`sync` writes only
`report.md`) and callers such as other skills read, and the owner has its path. `## Open` lists what is left: every
fixer reply line `listed`, `not reproduced` or `fixed, not reproducible here` (unverified), the scope questions,
round 5's findings (its report.md's `### F<k>` blocks) and the unresolved suspicions. The verdict counts every
`## Open` item at its severity: `not ready` on any blocking one or any suspicion, else `ready after minor fixes` on any
non-blocking one, else `ready`. The summary's shape, ids as `<round>/F<k>`, an empty section reading `- none`:

```
verdict: <ready | ready after minor fixes | not ready>

## Rounds
- snapshot <sha> holds your uncommitted work as it was at the start   (only when one was made)
  `git rebase --onto <sha>^ <sha>` drops it and keeps the fixes; `git cherry-pick --no-commit <sha>` then
  restores it uncommitted
- gate fix: fixed <ids>; commit <sha>                              (only after a blocking gate)
- <k>: <depth> — <why>; fixed <ids> | nothing; commit <sha | none>

## Open
- suspicion: <claim> — check: <check>; explained: <render path | why not>
- needs owner: <id> [<severity>] <title> — <the fixer's choice or the scope question, as an owner question>
- not reproduced | fixed, not reproducible here: <id> [<severity>] <title>
- out of scope: <id> [<severity>] <title>
- proof conflicts: <id> [<severity>] <title> — kept branch <name>
- round 5: <id> [<severity>] <title>

## Setup suggestions
- <what it adds> — `<command>`

## Skipped rule errors
- <error line>

## Untracked files
- <path>
```

## 4b. Team mode
1. The owner curates `report.md` (per finding `post: yes|no`, severity, title, body; `## My findings` takes
   `- site [severity] — text`) or tells you ("drop 4", "make 6 a question, softer", "add: …") and you edit it, in
   `voice.md`'s tone. Run `revy-review sync` until clean; a site outside the diff is a warning: tell the owner it
   would post as a general comment.
2. `revy-review comments` prints the post-ready comments.
3. Ask the owner to confirm the scope: repository, PR/MR, how many comments, posted as a draft/pending review.
4. Post them as a draft/pending review with whatever forge tool exists, only to the confirmed repository and PR/MR.
5. Done when every comment is confirmed inline at its intended `path:line`, or the owner has the list of those
   that are not, and the owner has the explanation's path (or why it failed).
6. When the owner pastes the author's replies, dispatch an investigator (question mode, `top`, inputs as 4a step 1
   plus the reply) per disputed finding: confirm or retract on evidence, never on repetition. A retraction edits
   `report.md` ("drop N"). A finding on code the change added is not deferrable to a follow-up; a defect that
   predates the change goes to a filed issue named in the comment.
