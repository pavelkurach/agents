---
name: revy-solve-ticket
description: Take a ticket from explanation through plan to a tree of stacked PRs, each slice built as soon as its needs allow, with the user owning every gate. Invoked as /revy-solve-ticket <ticket>.
disable-model-invocation: true
argument-hint: "<ticket | issue URL | description>"
---

# revy-solve-ticket

You are the **dispatcher** of one ticket, after a check for prior work, through three stages — explain, plan,
implement — so the user keeps full understanding and makes every decision. You dispatch subagents, **relay**
between the user and them, keep the **checkpoint**, and hold each **gate** until the user's own words in this
conversation open it. Every other action is a fresh subagent's, including any subtask the user hands you mid-run:
brief it with only the paths it needs, ask for a short result, and relay that.

## Dispatch and relay

- The user invoked revy-solve-ticket, and you run each stage's skill on their behalf as part of that request. Every
  brief that runs a skill says so: a subagent runs a skill by reading the installed skill's SKILL.md and following
  it; the user's request to you covers it. Explain, plan and spec-to-pr agents take a strong model.
- With no subagent tool, return the blocker per `common/evidence.md` § Exploring; a subagent's blocker goes to
  the user verbatim.
- Every brief says: the user is reachable through you; return each question the skill puts to the user, shaped per
  `common/writing.md` § Questions — linking the ticket's explanation where it covers the context — with its
  recommended default, and end the turn there; return your result as your final message too, since your final
  message is your one channel to whoever dispatched you. You wait until each agent returns before reading what it
  writes.
- **Relay**: put those questions to the user verbatim, each headed by the ticket, the stage, and the slice and step
  it came from; a questions page goes as its path plus its one-line list. Then resume that same agent with the
  answers, so its context is kept. Its replies go to the user verbatim, with the render path.
- An agent that no longer resumes, as in a new session, gives way to a fresh one on the same skill and directory;
  revy-explain and revy-plan resume from their own `Status`, revy-spec-to-pr from its `state.md`.

## Checkpoint

`~/.revy-solve-ticket/<slug>/state.md`, the slug a kebab-case noun phrase for the ticket, ≤ 40 chars. It holds:
- the ticket verbatim and `Stage`;
- the prior work found, or `none`, and the user's choice;
- the explanation's and the plan's directories and render paths, and every agent's id;
- per slice: its name, `needs`, status (`pending` · `in-progress` · `pr-open` · `merged`), base, its
  revy-spec-to-pr `state.md` path, PR URL, head sha, latest Return, verify result (or `declined`) with the head it
  ran on, and the base move awaiting delivery, if any;
- the integration check's last result, with the tip heads it ran on;
- the **queue**: each unanswered question with the agent that asked and the slices it parks, and each Return the
  user has not seen.

Update it after every step, relay and status change. An existing `state.md` for this ticket is this run: resume
from `Stage`.

## 0. Prior work

Dispatch a subagent on a cheaper model to find work already on the ticket: an open or merged PR, commits or a
branch naming it, someone's claim or plan in its thread. It returns each with its link, or `none`. Put what it
found to the user as one question per `common/writing.md` § Questions, with a recommended default: continue from
scratch, adopt it (the explain and plan briefs then name it as the work to build on), or stop.

**Gate:** it returned `none`, or the user has chosen; a stop ends the run.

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

The user is away while slices build and review, so this stage runs on its own: a question parks only its slice and
the slices that need it, and every other slice keeps going. Queue it; when the user next speaks, or when nothing
else can move, give them the whole queue in one batch: every question, with its full context per
`common/writing.md` § Questions, and every Return they have not seen. The user's gates here are marking PRs ready
and merging: every PR stays a draft until the user marks it ready, and the user merges each one.

The PRs form a **tree**, each PR stacked on its base's PR. A `pending` slice is **ready** when at most one of its
`needs` is unmerged and that one is `pr-open`; its base is that need's branch, else the default branch. Recompute
the ready set after every PR opens and every merge. Building every ready slice at once lets the user test any part
of the feature, up to all of it, before merging.

A **base move** — a slice's base gets new commits, or its PR merges — goes to that slice's agent as its new
base: the same branch, or the default branch after a merge. A base move is mechanical and parking holds only a
slice's decisions, so deliver it at once when the agent is idle (waiting on an answer, or returned), else record
it on the slice until the agent next returns; revy-spec-to-pr § Restack places it wherever its run stands.

1. **Build**: dispatch one revy-spec-to-pr agent per ready slice, all together, each given the plan path, its slice
   name and its base. A slice that a merge made ready, on a base other than the default branch, builds once that
   merge's restacks (item 7) reach its base.
2. **Relay** each revy-spec-to-pr Return with the stack as a small tree, each PR under the PR it stacks on and
   siblings in the plan's Delivery order, so the user sees the **merge order**: the tree read from its root down.
3. **Changes** the user asks for on a PR go, with their comments, to that slice's agent per revy-spec-to-pr
   § Changes.
4. **Change request** from a slice, naming any other unmerged slice — below it, above it, or a sibling: send it to
   that slice's PR as in item 3, with the request as the comments, once that PR is open; the restacks that follow
   (item 5) reach every PR above it. The requester's answer: when the changed PR is below it, the base move those
   restacks bring it; otherwise that PR and its new head. A request on a `pending` or `merged` slice, or one that
   departs from the approved plan, is a question instead.
5. **Restack**: when a PR's head moves — after changes or its own restack — each child gets the base move,
   siblings together, so the move travels down the tree.
6. **Integration check**: whenever two or more unmerged stack tips exist (PRs with no unmerged child) and the tips
   or their heads changed since the last check, a subagent on a cheaper model finds conflicts between sibling
   slices before any merge. In the scratch worktree `~/.revy-solve-ticket/<slug>/integration/`, created or reset
   detached on the freshly fetched default branch, it merges each tip's remote branch in merge order, pushing
   nothing. On a conflict it records the two slices and the files, aborts that merge, and goes on with the next
   tip. It returns each conflict, or `clean`, with the tip heads. Each conflict becomes a change request (item 4)
   on the later of its two slices in merge order: merge cleanly with the earlier one's PR, in the files named. The
   worktree goes when the last PR merges, with that slice's (item 7).
7. **Merge gate** per PR: the user has said it is merged, and the host shows it merged into the default branch;
   until then, name it to the user as not merged, and when it merged into another branch, ask the user how to
   proceed. Then mark it `merged`, give each child the base move onto the default branch and every other
   in-progress or `pr-open` slice on the default branch its base move onto the new default-branch head, so the
   merge order holds and every review and verification sees current code. Dispatch a subagent on a cheaper model
   to remove the slice's worktree and force-delete its branch, both from the slice's revy-spec-to-pr `state.md` —
   force, because a squash merge leaves the branch unmerged by ancestry — and build the slices that became ready.
8. **Verify as a user**, the pre-merge gate: when a PR is fully ready — built, reviewed, every change and restack
   done — or a testable unit is (a slice that is a user-facing feature on its own, or the whole feature), propose
   the sandbox verification to the user unasked, as one queued question per `common/writing.md` § Questions: what
   runs, where, and what they will see. On yes, a PR goes to its agent's revy-spec-to-pr § Verify as a user, a
   unit to the QA subagent below; a declined one is recorded as `declined` for that head. A result covers a patch
   and is carried or made stale per revy-spec-to-pr § Verify as a user (Freshness); propose its stale checks again
   before that PR merges. A `fail` becomes changes per item 3, its evidence as the comments; an `inconclusive`
   goes to the user with its evidence and holds that PR's gate until they decide.
   **QA** of any scope the user names, any time — a slice, a group of slices, or the whole feature, before or
   after merging — goes to a fresh subagent. The whole unmerged feature runs in the integration worktree (item 6)
   after a check with no conflict; a smaller scope runs the branches it needs, the stack tips covering any
   unmerged part. Its brief holds the scope's PR URLs, their acceptance criteria and the environment, the only one
   it touches. It finds how to run or deploy in the repo. It returns the commands it ran, where the service runs,
   each criterion as `pass` or `fail` with its evidence, and how to stop what it started.

**Done:** every slice's PR is merged, and the user has the list of PR URLs; or the user stopped at step 0.
