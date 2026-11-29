# pull-request

The context a reader needs to review and understand the PR themselves: what changed, why, and what it reaches.

Fetch the PR from its host — title, body, branches, files, commits, diff — and its linked issue. Check out the
head and the base per [evidence.md](evidence.md) § Worktrees, so symbols resolve on both sides.

## Enumerate

| Enumerate | Scope |
|---|---|
| Purpose | the PR description, the linked issue, commit messages; each claim the description makes that the diff does not bear out, and each behaviour the diff adds that the description omits (facts with ids, no verdict) |
| Changed files | every file, grouped by purpose; which carries the most logic change |
| Contracts | signatures, types, schemas, APIs, config, migrations whose shape changed — base → head |
| Flows | every flow whose behaviour differs — its entry points, actors, stages, and branches per [how-it-works.md](how-it-works.md) § Enumerate, at base and at head |
| Reach | consumers one hop out from every changed symbol, at head, and whether the PR touches each |
| Tests | added, changed, removed — what each asserts, each way it can skip or pass vacuously, and its result at head, run locally or read from CI per [evidence.md](evidence.md) § Runtime evidence |
| Hunks | every hunk of the diff: what it does, why, and the flow or contract it belongs to |

## Body

The overview first, then the walk through the code. Depth follows the familiarity level in `Request`:
- `new` — every part the PR touches goes to the bottom, from first principles, as SKILL.md asks;
- `familiar` — everything the PR adds, alters, or removes, and every part whose internals its behaviour depends
  on, goes to the bottom; unchanged surroundings get one level of context, what they do for this change, in a line
  or a small diagram, linked to their code.

When unsure whether a part is needed, include it: a fact the reader already knows costs a glance, a missing one
costs a follow-up. A part the user asks to deep-dive, in `Request` or a follow-up, goes to the bottom at either
level.

1. **Why** — the problem from its source, quoted, then restated plainly; a trailing `Mismatch:` line lists the
   description-versus-diff facts, omitted when there are none.
2. **At a glance** — the file map grouped by purpose: added, modified, removed, with line counts. It ends with
   `Start here:` naming the file or symbol carrying the most logic change and why, and the test that states the
   intent; the Walkthrough order stays foundations-first.
3. **Before → after** — per changed flow, the base and head diagrams side by side, or one diagram marked with
   `new`, `changed`, `removed`; behaviour as given / when / then rows, base vs head.
4. **Contracts** — base → head as code blocks.
5. **Reach** — a table: consumer, the changed symbol it uses, whether the PR touches it.
6. **Tests** — a table: test, status (added / changed / removed), what it asserts.
7. **Walkthrough** — the diff itself, every hunk, in reading order: grouped by purpose, foundations first
   (types, contracts), then the logic built on them, then its callers, tests last. Each stop:
   - a heading `### <what it does> — path::symbol`;
   - the hunk verbatim as a located diff (`common/writing.md` § Code references), its `@@` headers kept so line
     numbers resolve;
   - a note per cohesive chunk worth explaining (`common/writing.md` § Code) — a hunk often holds several — each
     saying what changed, why, and what it means for the flows above, linking back to them.

   Generated, vendored, and lockfile hunks get one line each instead of a stop. Every changed file appears as a
   stop or on that list.

## Re-run

When the PR head has moved since the explanation was rendered, update only the delta:
1. Diff the explained head against the new one.
2. Re-gather evidence for each ledger item whose cited file changed and for each file the delta adds.
3. Update the sections citing them and the Walkthrough stops the delta touches.
4. Record the new head in `Request` and the delta in `Status`.
5. Verify the changed sections (SKILL.md step 4) and re-render (step 5).
