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
`Request` records it out of scope, or when the mode's file scales it to the user's familiarity.

You coordinate; subagents do the tool-heavy work, briefed per `common/evidence.md` § Exploring.

## Shared rules

revy-explain shares its rules with revy-plan in `common/` beside this SKILL.md:
- `common/evidence.md` — before exploring, and in every explorer's and verifier's brief: snapshot, markers,
  citations, the ledger, owner's depth, root cause;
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
| `review-report` | a code review report whose every finding needs explaining, or its unconfirmed suspicions | [review-report.md](references/review-report.md) |
| `code` | a file, module, type, or function — *explain `Session::refresh`* | [code.md](references/code.md) |
| `follow-up` | any question about an existing explanation | § Follow-ups |

`task` and `pull-request` map the **terrain, not the route**: the solution, the fix, and the verdict stay the
reader's. A fact the evidence proves — a cause, a consumer the change breaks — is terrain, shown with its ids.

## Files

Directory: `~/.revy-explain/explanations/<slug>/`. Slug: a kebab-case noun phrase for the subject, ≤ 40 chars.

| File | Holds |
|---|---|
| `explanation.md` | the explanation — content and Mermaid diagrams, citing evidence ids |
| `log.md` | the run's record, in the skeleton below |
| `report.md` | `review-report` only: the report, verbatim; several reports are `report-1.md`, `report-2.md`, … |
| `revision.diff` | the snapshot's uncommitted changes, per `common/evidence.md` § Snapshot |
| `render/` | the renderer's output |
| `scratch/` | subagent outputs, worktrees, probes |

`log.md` keeps these headings, in this order:

```markdown
## Status
step 4 done · next: step 5 · verify: round 1 → 4 must-fix · round 2 → 0 must-fix

## Request
<request verbatim> · mode · scope · the explained revision (snapshot or named shas) · the link base

## Claims
<section> — claims 12 · verified 11 · wrong 0 · unsettled 1 · corrected 1

## Evidence
E1 via:lsp src/auth/session.rs:L40-L52 — <what it showed>
```

Update `Status` after every step. `Claims` holds one line per section, per [writing.md](references/writing.md)
§ Trust. `Evidence` holds the ledger, every `E<n>` line in the form of `common/evidence.md` § Recording; it stays
the last heading, so an appended line lands in it.

## Steps

### 1. Frame

First read the `Request` of every existing explanation. A request naming a slug or path, or a subject one covers,
is a follow-up; ask the user when two fit or the fit is unsure. A match whose `Status` shows step 5 done goes to
§ Follow-ups; any other match resumes from its `Status`.

Pick the mode and write `Request`. Read `renderer` from `~/.revy-explain/config.toml` per `common/render.md`
§ Renderer. When the request leaves something open, ask the user in one batch per `common/writing.md` § Questions,
each question with your recommended default:
- what changes what gets explained — which surface, which repository, which of two features sharing a name;
- when `renderer` is absent: which skill renders explanations, per `common/render.md` § Renderer;
- for `pull-request` mode, when `~/.revy-explain/config.toml` has no `familiarity` entry for the repository: how
  familiar the user is with it — `new` (the recommended default) or `familiar`. Record the answer there, as
  `familiarity."<repository>" = "<answer>"`, so later runs on that repository reuse it; the user changes it any
  time by saying so. Write the level in `Request`.

An unambiguous PR or report with `renderer` and its familiarity set leaves nothing open, and goes straight to
step 2.

**Done:** mode and scope are fixed, every ambiguity that changes the scope has the user's answer, `renderer`
is set, and a `pull-request` run's `Request` records the familiarity level.

### 2. Explore

Fix the explained revision first, before reading any code, per `common/evidence.md` § Snapshot and
[evidence.md](references/evidence.md), recording it in `Request`; the owner may keep editing while you work. Every
explorer and verifier reads the worktree of the explained revision. Then gather evidence per `common/evidence.md`
and [evidence.md](references/evidence.md) against the mode's **Enumerate** table, dispatching explorers per
`common/evidence.md` § Exploring. Merge the explorers' ledger lines into `log.md` § `Evidence`, then lint the
ledger per `common/render.md` § Lint, with `log.md` as both the document and the evidence.

**Done:** every row of the mode's Enumerate table and of `common/evidence.md` § Owner's depth has ledger lines
covering it in full, or a Gaps entry saying what is missing; the ledger lint ran right after the merge, and every
warning it printed on a citation inside a repository root is fixed.

### 3. Draft

Write `explanation.md` per `common/writing.md` and [writing.md](references/writing.md), with the mode's **Body** as
its body. Then list every term a newcomer would look up — acronyms, platforms, tools, general concepts, code
identifiers — and check each against the Glossary or an inline definition at first use (`common/writing.md`
§ Text).

**Done:** every section of [writing.md](references/writing.md) § explanation.md is present (Separately and FAQ only
with entries), or one line says why it is empty; every listed term is in the Glossary or defined inline at first
use; every statement about existing code or behaviour, and every diagram edge, cites an evidence id.

### 4. Verify

Dispatch a fresh verifier with the paths of `explanation.md`, `log.md`, `common/writing.md`, `common/evidence.md`,
[writing.md](references/writing.md), the mode's reference file, and the explained revision's worktree. It:
- checks every claim ([writing.md](references/writing.md) § Trust) against its cited source, and every snippet
  character for character against the explained revision;
- runs `common/render.md` § Lint; a failing diagram and every warning that section says to fix is a must-fix;
  when no lint or parser can run, it reports the diagrams unchecked;
- reads as the cold reader, listing each term in neither the Glossary nor defined inline at first use, each
  skipped step, each passage breaking `common/writing.md` § Rules;
- tags each finding **must-fix** (wrong or unbacked claim, wrong edge, undefined term, skipped step, failing
  diagram, lint warning) or **polish**, and each claim `verified`, `wrong`, or `unsettled`;
- writes the exact counts of each section it checked to `log.md` § `Claims`, per
  [writing.md](references/writing.md) § Trust, and returns them.

Fix every must-fix and each polish item confined to one passage. Treat a verifier's suggested replacement as a
lead: prove it against the explained revision with a new ledger line before the text changes, and put a fix still
unproven under Gaps. Then dispatch a fresh verifier on the changed sections. Rounds continue while a round
returns a must-fix, up to round three. Only after round three do you self-check instead: fix each remaining
must-fix and check it yourself, and show the user any that needs their decision. `Status` records each round's
must-fix count.

**Done:** `Status` shows a round with 0 must-fix, or round three followed by each remaining must-fix fixed and
self-checked or shown to the user; each fix cites the ledger line proving it, or sits under Gaps; every
`unsettled` claim sits under Gaps; the trust line equals the sums of `log.md` § `Claims`.

### 5. Render

Render `explanation.md` per `common/render.md`, with the worktrees as repository roots per
[evidence.md](references/evidence.md) § Worktrees, the link bases in `Request`, and the look requests in
[writing.md](references/writing.md) § Presentation. Remove the worktrees once the page check passes.

**Done:** `common/render.md` § Page check passes, and the user has the page path, the Answer line, and the Gaps.

## Follow-ups

Answer every question the user asks about an explanation per `common/faq.md`. For this skill:
- refreshing is a new explained revision (step 2), fresh evidence for each ledger item whose cited file moved, and
  an update of every section citing it; a pull request refreshes per [pull-request.md](references/pull-request.md)
  § Re-run;
- new evidence covers the Enumerate rows the question touches, gathered per step 2;
- a body patch edits `explanation.md` in place;
- before re-rendering, verify the entry and every changed section (step 4).
