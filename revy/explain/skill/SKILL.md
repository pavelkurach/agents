---
name: revy-explain
description: Explain how something works, a task, a pull request, a review report's findings, or code as an evidence-backed visual document; follow-up questions land in its FAQ. Invoked as /revy-explain <question | task | PR | report | code>.
disable-model-invocation: true
argument-hint: "<question | task | PR | report | code>"
---

# revy-explain

Produce an explanation a **cold reader** understands in full — someone who has never opened this code, this
product, or this conversation: **picture first**, concise in words, exhaustive in coverage (`common/writing.md`
§ Rules). Every claim rests on evidence.

The reader arrives cold and leaves as the system's **owner**: give them every row of `common/evidence.md` § Owner's
depth, so they can decide about the system, not only follow it. Build their model from **first principles**
(`common/writing.md` § Rules). Dive to the bottom of every part the subject touches; a part stays shallow only when
`Request` records it out of scope.

You coordinate; subagents do the tool-heavy work, briefed per `common/evidence.md` § Exploring.

## Shared rules

revy-explain shares its rules with revy-plan in `common/` beside this SKILL.md:
- `common/evidence.md` — before exploring, and in every explorer's and verifier's brief: snapshot, markers, citations,
  the ledger, owner's depth, root cause;
- `common/writing.md` — before drafting, and in the verifier's brief: the content rules and the markup contract;
- `common/faq.md` — when the user asks about an existing explanation;
- `common/render.md` — before rendering.

Their open items go under Gaps.

## Modes

| Mode | Request | Shape |
|---|---|---|
| `how-it-works` | a flow, feature, or concept — *how authentication works in this surface* | [how-it-works.md](references/how-it-works.md) |
| `task` | a feature to build or a bug to fix — a ticket, an issue, a description | [task.md](references/task.md) |
| `pull-request` | a PR/MR number or URL | [pull-request.md](references/pull-request.md) |
| `review-report` | a code review report whose every finding needs explaining | [review-report.md](references/review-report.md) |
| `code` | a file, module, type, or function — *explain `Session::refresh`* | [code.md](references/code.md) |
| `follow-up` | any question about an existing explanation | § Follow-ups |

Every mode also covers `common/evidence.md` § Owner's depth, scoped to what its subject touches.

`task` and `pull-request` map the **terrain, not the route**: the solution, the fix, and the verdict stay the
reader's. A fact the evidence proves — a cause, a consumer the change breaks — is terrain, shown with its ids.

## Files

Directory: `~/.revy-explain/explanations/<slug>/`. Slug: a kebab-case noun phrase for the subject, ≤ 40 chars.

| File | Holds |
|---|---|
| `explanation.md` | the explanation — content and Mermaid diagrams, citing evidence ids |
| `log.md` | `Status` (current step, what remains; update it after every step), `Request` (verbatim, mode, scope, the snapshot, the link base), `Evidence` (the ledger, per `common/evidence.md` § Recording) |
| `report.md` | `review-report` only: the report, verbatim |
| `revision.diff` | the snapshot's uncommitted changes, per `common/evidence.md` § Snapshot |
| `render/` | the renderer's output |
| `scratch/` | subagent outputs, worktrees |

## Steps

### 1. Frame

First read the `Request` of every existing explanation. A request naming a slug or path, or a subject one covers,
is a follow-up; ask the user when two fit or the fit is unsure. A match whose `Status` shows step 5 done goes to
§ Follow-ups; any other match resumes from its `Status`.

Pick the mode and write `Request`. Read `renderer` from `~/.revy-explain/config.toml` per `common/render.md`
§ Renderer. Ask the user, in one batch, each with your recommended default:
- what changes what gets explained — which surface, which repository, which of two features sharing a name;
- when `renderer` is absent: which skill renders explanations, per `common/render.md` § Renderer.

**Done:** mode and scope are fixed, every ambiguity that changes the scope has the user's answer, and
`renderer` is set.

### 2. Explore

Snapshot the working tree first, before reading any code, per `common/evidence.md` § Snapshot, recording it in
`Request`; the owner may keep editing while you work. Every explorer and verifier reads the worktree of the
explained revision. Then gather evidence per `common/evidence.md` and [evidence.md](references/evidence.md) against
the mode's **Enumerate** table, dispatching explorers per `common/evidence.md` § Exploring.

**Done:** every row of the mode's Enumerate table and of `common/evidence.md` § Owner's depth has ledger lines
covering it in full, or a Gaps entry saying what is missing.

### 3. Draft

Write `explanation.md` per `common/writing.md` and [writing.md](references/writing.md), with the mode's **Body** as
its body.

**Done:** every section is present, or one line says why it is empty; every term is defined where first used;
every claim and every diagram edge cites an evidence id.

### 4. Verify

Dispatch a fresh verifier with the paths of `explanation.md`, `log.md`, `common/writing.md`, `common/evidence.md`,
[writing.md](references/writing.md), and the repo root. It:
- checks every claim and diagram edge against its cited source, and every snippet character for character against
  the explained revision;
- runs `common/render.md` § Lint; a failing diagram and every lint warning on `explanation.md` is a must-fix, and
  with no parser it says so;
- reads as the cold reader, listing each term used before its definition, each skipped step, each passage breaking
  `common/writing.md` § Rules;
- tags each finding **must-fix** (wrong or unbacked claim, wrong edge, undefined term, skipped step, failing
  diagram, lint warning) or **polish**, and each claim `verified`, `wrong`, or `unsettled`.

Fix every must-fix and each polish item confined to one passage. A fresh verifier re-checks only the changed
sections; repeat until one returns no must-fix. Round three is the last verifier round: after it, fix and
self-check the remaining mechanical must-fixes and show the user the rest. The trust line (writing.md §
explanation.md) counts the whole document: each claim keeps its latest tag, from whichever round last checked
its section.

**Done:** the last verifier returns no must-fix, or after round three each remaining must-fix is fixed and
self-checked or shown to the user; every `unsettled` claim sits under Gaps; the trust line matches the final tags.

### 5. Render

Render `explanation.md` per `common/render.md`, with the link bases in `Request` and the look requests in
[writing.md](references/writing.md) § Presentation.

**Done:** the page check in `common/render.md` passes, and the user has the page path, the Answer line, and the
Gaps.

## Follow-ups

Answer every question the user asks about an explanation per `common/faq.md`. For this skill:
- refreshing a pull request's explanation is pull-request.md § Re-run;
- new evidence covers the Enumerate rows the question touches, gathered per § Steps 2;
- patching the body is fixing it in place;
- before re-rendering, verify the entry and every changed section (§ Steps 4).
