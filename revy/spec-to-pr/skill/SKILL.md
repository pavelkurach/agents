---
name: revy-spec-to-pr
description: Turn one PR-sized spec — a revy-plan slice or a spec file — into an implemented, self-reviewed draft pull request. Invoked as /revy-spec-to-pr <plan.md> <slice name> | <spec file>.
disable-model-invocation: true
argument-hint: "<plan.md> <slice name> | <spec file>"
---

# revy-spec-to-pr

You are the **dispatcher**. Your job is four things: dispatch fresh subagents — implementer, reviewer, PR opener
— **relay** messages between them and your invoker, keep `state.md`, and hold each step until its **Done** holds.
Every other action, however small, is a subagent's. Each subagent gets only the paths it needs and returns a short
result, so no context overloads. A subtask the invoker hands you mid-run — a question to look into, a check, a fix
— goes to a fresh subagent too, briefed with only what it needs; you relay its result.

A subagent runs a skill through the Skill tool; when the tool does not list it, it reads
`~/.claude/skills/<name>/SKILL.md` and follows it.

**Relay**: a subagent cannot reach the user. A question it returns — or a questions page per `common/writing.md` §
Questions, as its path plus the one-line list — goes to your invoker, naming the spec, the slice, and the step it
came from: the user, or your caller when you run as a subagent, by ending your turn with it. The answer goes back
to that same subagent through SendMessage, so its context is kept. Every brief asks for questions shaped per
`common/writing.md` § Questions.

## State

Slug, ≤ 40 chars in kebab case: `<repo>-<plan slug>-<slice name>` for a plan slice, `<repo>-<file stem>` for a
spec file, so runs in different repositories never share a directory. Directory: `~/.revy-spec-to-pr/<slug>/`. You
create its `state.md` before step 1 and you alone write it; it holds `Step` (the current step and what remains; update it
after every step), the input, the branch, the worktree, each subagent's id and its returned result. An existing
`state.md` is this run: resume from `Step`, or go to § Changes when the invoker brings change comments.

## 1. Implement

Dispatch a fresh implementer, strong model, with the input (plan path and slice name, or spec file path), the
slug, the directory, and the branch and worktree `state.md` records, if any. Its brief:
- the spec is the slice's block in the plan's Delivery section, with the signatures, criteria and constraints of
  the plan it names; a name matching no slice is an error listing the plan's slices; or the spec is the file;
- with a recorded branch and worktree, work in them; otherwise `git fetch origin`, then
  `git worktree add -b <slug> <directory>/<repo dir name> origin/<default branch>`; an unrecorded branch or
  worktree of that name already there is an error to return;
- build exactly the spec: every design decision is the spec's; a gap, or a spec claim the code contradicts,
  comes back as a question;
- reach **green**: the spec's behaviour works, its failure paths are tested, and the spec's verify, its tests and
  the suites of the packages it touched pass;
- when the diff exceeds the slice's plan (files outside the slice's `files`, or well over ~1000 changed lines) or
  mixes a move, rename or reformat with behaviour, stop without committing and return that as a question with the
  proposed split;
- commit once on the branch: subject = one imperative sentence saying what the change does, specific enough to
  stand alone in `git log` (not "Fix bug", "Phase 1"); a blank line; then a body: the problem, why this approach,
  its known shortcomings, links to the plan and ticket, and the acceptance criteria verbatim (revy-review's
  problem gate reads them as its sources); stage only the files it changed; never push;
- return the worktree path, the default branch, the commit sha, each test command with its result, and open
  questions.

**Done:** the implementer returned a commit with every reported run green, and every question is answered.

## 2. Review

Dispatch a fresh reviewer, strong model, given only the worktree path, the directory and the target. From the
worktree it runs revy-review with that target and `fix`; the target is none — the branch against its merge-base
with the default branch — except in § Changes; revy-review owns the loop and writes its `summary.md` in round 1's
review directory. The reviewer returns, read from that file: its path; every round's `report.md` path; the render
path of the unconfirmed suspicions' explanation (its `## Open` `suspicion:` lines), or `none`; the open blocking
items (its `## Open` lines marked blocking), or `none`; its `needs owner:` lines, or `none`; and its first line,
`verdict: ready`, `verdict: ready after minor fixes`, or `verdict: not ready`. Relay each `needs owner:` line as a
question; an answer that settles a finding goes to a fresh reviewer, which runs step 2 again with it.

**Done:** the reviewer returned all six, and every `needs owner:` line has the invoker's answer.

## 3. Open the PR

Dispatch a fresh PR opener, fast model, with the worktree path, the spec input, `summary.md`'s path and the
open blocking findings. It runs `git push -u origin <slug>`, confirms the branch with `git ls-remote origin <slug>`, and `gh pr create --draft --base <default branch>
--head <slug>`, titled by one imperative sentence in the form of the commit subject; the body is the open
blocking findings first, when any, then the spec, then the summary verbatim. Before `gh pr create` it compares
the title and body to `git diff <default branch>...HEAD --stat` and the fixer commits' subjects, and writes into
the body any behaviour the fix rounds added or removed. It returns the URL that `gh pr view` shows as an open
draft, and the sentence it changed, or `none`.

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

## Return

To your invoker: the draft PR's URL; the open blocking findings, stated explicitly, or `none`; the
suspicions' render path, or `none`; every review `report.md` path; the review's verdict line.
