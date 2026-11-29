---
name: revy-spec-to-pr
description: Turn one PR-sized spec — a revy-plan slice or a spec file — into an implemented, self-reviewed draft pull request, optionally stacked on another branch. Invoked as /revy-spec-to-pr <plan.md> <slice name> | <spec file> [base <branch>].
disable-model-invocation: true
argument-hint: "<plan.md> <slice name> | <spec file> [base <branch>]"
---

# revy-spec-to-pr

You are the **dispatcher**. Your job is four things: dispatch fresh subagents — implementer, reviewer, PR opener,
verifier — **relay** messages between them and your invoker, keep `state.md`, and hold each step until its **Done**
holds. Every other action, however small, is a subagent's. Each subagent gets only the paths it needs and returns a
short result, so no context overloads. A subtask the invoker hands you mid-run — a question to look into, a check,
a fix — goes to a fresh subagent too, briefed with only what it needs; you relay its result.

A subagent runs a skill through the Skill tool; when the tool does not list it, it reads
`~/.claude/skills/<name>/SKILL.md` and follows it.

**Relay**: a subagent cannot reach the user. A question it returns — or a questions page per `common/writing.md` §
Questions, as its path plus the one-line list — goes to your invoker, naming the spec, the slice, and the step it
came from: the user, or your caller when you run as a subagent, by ending your turn with it; a change request
goes the same way. The answer goes back to that same subagent through SendMessage, so its context is kept. Every
brief asks for questions shaped per `common/writing.md` § Questions.

## State

Slug, ≤ 40 chars in kebab case: `<repo>-<plan slug>-<slice name>` for a plan slice, `<repo>-<file stem>` for a
spec file, so runs in different repositories never share a directory. Directory: `~/.revy-spec-to-pr/<slug>/`. You
create its `state.md` before step 1 and you alone write it; it holds `Step` (the current step and what remains;
update it after every step), the input, the branch, the worktree, the **base** (the branch this one is built on:
the given one, else the default branch) and the **base commit** (the sha it is built on), each subagent's id and
its returned result. An existing `state.md` is this run: resume from `Step`, or go to § Changes when the invoker
brings change comments, or to § Restack when the invoker brings a new base.

## 1. Implement

Dispatch a fresh implementer, strong model, with the input (plan path and slice name, or spec file path), the
slug, the directory, and the branch and worktree `state.md` records, if any. Its brief:
- the spec is the slice's block in the plan's Delivery section, with the signatures, criteria and constraints of
  the plan it names; a name matching no slice is an error listing the plan's slices; or the spec is the file;
- with a recorded branch and worktree, work in them; otherwise `git fetch origin`, then
  `git worktree add -b <slug> <directory>/<repo dir name> origin/<base>`, and `git rev-parse HEAD` there is the
  base commit; an unrecorded branch or worktree of that name already there is an error to return;
- build exactly the spec: every design decision is the spec's; a gap, or a spec claim the code contradicts,
  comes back as a question;
- a change the base's slice, or one below it, must make (its interface, a bug, a missing piece) comes back as a
  **change request**: that slice, what, and why; once the invoker says the base moved, `git fetch origin`, resolve
  `origin/<base>` to the new base commit, run `git rebase --autostash --onto <new base commit> <base commit>`, and
  go on;
- reach **green**: the spec's behaviour works, its failure paths are tested, and the spec's verify, its tests and
  the suites of the packages it touched pass;
- when the diff exceeds the slice's plan (files outside the slice's `files`, or well over ~1000 changed lines) or
  mixes a move, rename or reformat with behaviour, stop without committing and return that as a question with the
  proposed split;
- commit once on the branch: subject = one imperative sentence saying what the change does, specific enough to
  stand alone in `git log` (not "Fix bug", "Phase 1"); a blank line; then a body: the problem, why this approach,
  its known shortcomings, links to the plan and ticket, and the acceptance criteria verbatim (revy-review's
  problem gate reads them as its sources); stage only the files it changed; never push;
- return the worktree path, the default branch, the base commit, the commit sha, each test command with its
  result, and open questions.

**Done:** the implementer returned a commit with every reported run green, and every question is answered.

## 2. Review

Dispatch a fresh reviewer, strong model, given only the worktree path, the directory and the target. From the
worktree it runs revy-review with that target and `fix`; the target is `<base commit>..HEAD`, except in § Changes
and § Restack; revy-review owns the loop and writes its `summary.md` in round 1's review directory. The reviewer
returns, read from that file: its path; every round's `report.md` path; the render path of the unconfirmed
suspicions' explanation (its `## Open` `suspicion:` lines), or `none`; the open blocking items (its `## Open`
lines marked blocking), or `none`; its `needs owner:` lines, or `none`; and its first line, `verdict: ready`,
`verdict: ready after minor fixes`, or `verdict: not ready`. Relay each `needs owner:` line as a question; an answer
that settles a finding goes to a fresh reviewer, which runs step 2 again with it.

**Done:** the reviewer returned all six, and every `needs owner:` line has the invoker's answer.

## 3. Open the PR

Dispatch a fresh PR opener, fast model, with the worktree path, the spec input, `summary.md`'s path and the
open blocking findings. It runs `git push -u origin <slug>`, confirms the branch with `git ls-remote origin <slug>`,
and `gh pr create --draft --base <base> --head <slug>`, titled by one imperative sentence in the form of the commit
subject. The body opens, when the base is not the default branch, with a **stacks-on line**: the base's PR URL
(`gh pr view <base> --json url`) and "merge that one first"; then the open blocking findings, when any; then the
spec; then the summary verbatim. Before `gh pr create` it compares the title and body to
`git diff <base commit>..HEAD --stat` and the fixer commits' subjects, and writes into the body any behaviour the
fix rounds added or removed. It returns the URL that `gh pr view` shows as an open draft, and the sentence it
changed, or `none`.

**Done:** the PR opener returned the draft PR's URL.

## Changes

When the invoker asks for changes to the open PR, with their comments:
1. Dispatch a fresh implementer in the recorded worktree and branch, given the comments and the spec input; it
   applies them, reaches **green**, commits, and returns as in step 1. Per comment: one that asks what code
   means gets clearer code or a why-comment, not a reply; an unclear one comes back as a question; one that
   conflicts with the spec or a fact it can show is not applied: it returns the comment, its evidence and the
   trade-off, and the invoker decides. Reply text, when asked for, is a Conventional Comment
   (`<label> [decorations]: <subject>`) stating the reasoning and the trade-off.
2. Step 2, with target `<branch head before the change>..HEAD`.
3. A fresh PR opener compares the PR's title and body to the new diff as in step 3, runs `git push` to the same
   branch, so the same PR updates, and returns its URL.

**Done:** the PR shows the new commits, and the invoker has the Return.

## Restack

When the branch under this PR moved — the base PR got new commits, or merged — the invoker gives the new base: the
same branch, or the default branch once the base PR merged. The old base commit is the one `state.md` records.
1. Dispatch a fresh restacker, strong model, in the recorded worktree. It runs `git fetch origin`, resolves
   `origin/<new base>` to a sha, the new base commit, then runs
   `git rebase --onto <new base commit> <old base commit>`. It resolves each conflict keeping both sides' intent,
   and returns a question where the intent is unclear. It reaches **green** as in step 1, then runs
   `git push --force-with-lease=<slug>:<head before the rebase>`: this is the one force-push allowed, because the
   branch is this run's own draft. A rejected push means someone else pushed to the branch, and returns as a
   question. When the base PR merged, it runs `gh pr edit <url> --base <default branch>` and removes the body's
   stacks-on line. It returns the new base commit, the new head sha, whether it resolved conflicts, and each test
   command with its result.
2. When it resolved conflicts, step 2, with target `<new base commit>..HEAD`; a fresh PR opener then runs
   `git push`, so the fix rounds' commits reach the PR.
3. Record the new base and base commit in `state.md`.

**Done:** the PR's head is the new head sha, on the new base, and the invoker has the Return plus that sha.

## Verify as a user

Use the program the way its user does: build and run the actual program in a sandbox, and drive it through its
real interface — the CLI with real arguments, the HTTP API with real requests, the UI in a browser (headless Chrome
will do), a library through a small consumer program. Green tests are step 1's job; the evidence here is what a
user sees: command output, responses, screenshots.

When the invoker says the PR is fully ready — implemented, reviewed, opened, every change and restack done:
1. Dispatch a fresh verifier, strong model, in the recorded worktree, with this section, the spec input and the PR
   URL. Its checks are the slice's as-a-user checks and the sandbox they need, from the plan; for a spec file,
   ones it derives from the acceptance criteria. It sets up that sandbox locally, its own way, from what the repo
   offers — seed data, fixtures, a local stack — and touches only that sandbox. It runs each check and records
   `pass` or `fail` with its evidence and how to reproduce it. It lists each check it cannot reach locally (it
   needs staging, real credentials, a device) with the setup it proposes. It stops what it started, writes the
   results into the PR body's `Verified as a user` section with `gh pr edit`, pushes nothing, and returns them.
2. A `fail` goes to the invoker, whose fix comes back through § Changes.

**Done:** the PR body's `Verified as a user` section holds every check's result, and the invoker has them.

## Return

To your invoker: the draft PR's URL; its base; the open blocking findings, stated explicitly, or `none`; the
suspicions' render path, or `none`; every review `report.md` path; the review's verdict line.
