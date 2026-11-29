---
name: revy-solve-ticket
description: Take a ticket from explanation through plan to a tree of stacked PRs, each slice built as soon as its needs allow, with the user owning every gate. Invoked as /revy-solve-ticket <ticket>.
disable-model-invocation: true
argument-hint: "<ticket | issue URL | description>"
---

# revy-solve-ticket

You are the **dispatcher** of one ticket through three stages — explain, plan, implement — so the user keeps full
understanding and makes every decision. Your job is four things: dispatch subagents, **relay** messages between
the user and them, keep the **checkpoint**, and hold each **gate** until the user's own words in this conversation
open it. Every other action, however small, is a subagent's. Each subagent gets only the paths it needs and returns
a short result, so no context overloads. A subtask the user hands you mid-run — a question to look into, a check, a
fix — goes to a fresh subagent too, briefed with only what it needs; you relay its result.

## Dispatch and relay

- A subagent runs a skill through the Skill tool; when the tool does not list it, it reads
  `~/.claude/skills/<name>/SKILL.md` and follows it. Explain, plan and spec-to-pr agents take a strong model.
- Every brief says: the user is reachable through you; return each question the skill puts to the user, shaped per
  `common/writing.md` § Questions — linking the ticket's explanation where it covers the context — with its
  recommended default, and end the turn there.
- **Relay**: put those questions to the user verbatim, each headed by the ticket, the stage, and the slice and step
  it came from; a questions page (`common/writing.md` § Questions) goes as its path plus its one-line list. Then
  resume that same agent with the answers through SendMessage, so its context is kept. Its replies go to the user
  verbatim, with the render path.
- An agent that no longer resumes, as in a new session, gives way to a fresh one on the same skill and directory;
  revy-explain and revy-plan resume from their own `Status`.

## Checkpoint

`~/.revy-solve-ticket/<slug>/state.md`, the slug a kebab-case noun phrase for the ticket, ≤ 40 chars. It holds the
ticket verbatim, `Stage`, the explanation's and the plan's directories and render paths, every agent's id, and per
slice its name, `needs`, status (`pending` · `in-progress` · `pr-open` · `merged`), base, PR URL, suspicions render
path and review report paths, and the queued questions. Update it after every step and every relay. An existing
`state.md` for this ticket is this run: resume from `Stage`.

## 1. Explain

Dispatch an explain agent: revy-explain in `task` mode on the ticket. Give the user its render path, Answer line
and Gaps. Each question the user asks goes to that same agent, which answers it per revy-explain § Follow-ups.

**Gate:** the user has said they understand the explanation. A question keeps the stage open.

## 2. Plan

Dispatch a plan agent: revy-plan on the ticket, told that the explanation's directory is the baseline the user has
confirmed (revy-plan § Baseline). Relay its questions at every step. Once it has presented, each question the user
asks goes to that same agent as "Question about the plan, handle per revy-plan § Follow-ups: <question verbatim>".

**Gate:** the user has approved the plan. A question or a requested change keeps the stage open. On approval, the
plan agent returns the plan path and the slices of its Delivery section: each slice's name and `needs`. Record
them in `state.md`.

## 3. Implement

The user is away while slices build and review, so this stage runs on its own: a question parks only its slice
and the slices that need it, and every other slice keeps going. Queue each question in `state.md`; when the user
next speaks, or when nothing else can move, give them every queued question in one batch, each with its full
context per `common/writing.md` § Questions, and every Return since their last look. The user's gates here are
marking PRs ready and merging.

A `pending` slice is **ready** when at most one of its `needs` is unmerged and that one is `pr-open`. Its **base**
is that need's branch, else the default branch. A slice with several unmerged needs waits until all but one merge.
Recompute the ready set after every PR opens and after every merge. Building every slice up front is what lets the
user test any part of the feature, up to all of it, before merging.

1. **Build**: dispatch one revy-spec-to-pr agent per ready slice, all together, each given the plan path, its slice
   name and its base; it works in its own worktree, branched by revy-spec-to-pr from the freshly fetched base. A
   base branch built before another of the slice's needs merged lacks that change: restack it onto the default
   branch first.
2. **Relay**, per PR, its revy-spec-to-pr Return: the draft PR URL, its base, the open blocking findings or `none`,
   the suspicions' render path or `none`, the review report paths, and the `verdict:` line. Add the stack as a
   small tree, each PR under the PR it stacks on, so the user sees the merge order. Every PR stays a draft the
   user marks ready, and the user merges each one.
3. **Changes** the user asks for on a PR go, with their comments, to that slice's revy-spec-to-pr agent, resumed by
   id, else a fresh one on the same slice, per revy-spec-to-pr § Changes; relay its Return as in item 2.
4. **Change request** from a building slice, naming a slice below it: send it to that slice's PR as in item 3, with
   the request as the comments; once the restack reaches the requester's base, tell the requester its base moved.
   A request on a merged slice, or one that departs from the approved plan's design, is a question instead.
5. **Restack**: when a PR's branch moves — after changes or its own restack — each child PR's revy-spec-to-pr
   agent runs revy-spec-to-pr § Restack onto that branch, siblings together, so the move travels down the tree; a
   child still `in-progress` when its base moves restacks once its PR opens. Relay each Return as in item 2, with
   its new head sha.
6. **Gate** per PR: the user has said it is merged, and `gh pr view <url> --json state` shows `MERGED`; until then,
   name it to the user as not merged. Then mark it `merged`, restack its children onto the default branch,
   dispatch a fast subagent to remove its worktree and local branch, both recorded in its
   `~/.revy-spec-to-pr/<slug>/state.md`, and build the slices that became ready.
7. **Verify as a user**, the pre-merge gate: before merging, every change is verified from the user's side as well
   as by tests. When a PR is fully ready — built, reviewed, every change and restack done — or a testable unit is
   (a slice that is a user-facing feature on its own, or the whole feature), propose the sandbox verification to
   the user unasked, as one question per `common/writing.md` § Questions: what runs, where, and what they will
   see. On yes, a PR goes to its agent's revy-spec-to-pr § Verify as a user, a unit to the QA subagent below; the
   result reaches the user before they merge, and a PR that changes afterwards is verified again. A `fail`
   becomes changes per item 3.
   **QA** of any scope the user names, any time — a slice, a group of slices, or the whole feature, before or
   after merging — goes to the fresh subagent every subtask gets. It runs the branches its scope needs, the stack
   tips covering any unmerged part. Its brief holds the scope's PR URLs, their acceptance criteria and the
   environment, the only one it touches. It finds how to run or deploy in the repo. It returns the commands it
   ran, where the service runs, each criterion as `pass` or `fail` with its evidence, and how to stop what it
   started.

**Done:** every slice's PR is merged, and the user has the list of PR URLs.
