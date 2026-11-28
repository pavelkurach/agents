# Writing

What revy-plan adds to `common/writing.md`, whose rules and markup contract every line of `plan.md` follows.

Everything on the page must be understood where it stands, and every line must matter. Write **crystal clear**:
nothing the reader does not need to approve or build the change.

## plan.md

Content only — diagrams included, as Mermaid, since their nodes and edges are claims reviewers check. How the
plan was built lives in `log.md`; how it looks lives in `presentation.md`.

Sections, in order — what the reader needs to decide first, implementation detail next, reference last. Leave
out a section with nothing in it, or write one line where silence would be ambiguous (`no migration`,
`no concurrency surface`).

1. **Title + goal** — a noun-phrase title (≤ 60 chars); the goal in one sentence.
2. **Scope** — what changes and what stays as it is, as two short lists.
3. **Behavior** — current → target, plus concrete examples as given / when / then rows: one row per distinct
   behavior, cases that behave alike merged into one row.
4. **Owner's view** — the rows of `common/evidence.md` § Owner's depth that bear on this change, one table row
   each; an invariant row says what enforces it and how this change keeps it; rationale rows carry the first
   principles (`common/writing.md` § Rules, First principles).
5. **Decisions** — the table from design.md; one-way decisions first; each why argued from first principles
   (`common/writing.md` § Rules, First principles).
6. **Risks and accepted unknowns** — each risk with its mitigation; each unknown with the user's acceptance; the
   blind spot. A question that would change the design goes back to the user before the plan is presented.
7. **Changes** — one row per file: its path, its status (added / modified / removed), what it holds (one clause),
   and what changes in it (one clause); then types and signatures before → after as code,
   and the touched flow drawn once: the to-be flow with new and changed edges marked, every failure path
   included.
8. **Delivery** — the dependency graph of slices, then one block per slice. Order is by wave — `wave 1`, `wave 2`,
   … — never by days or other time estimates.
9. **Acceptance and tests** — one row per criterion: the criterion as a sentence; how it is verified — the test
   that proves it, with its status (`new` / `changed` / `existing`) and name, or a command or manual check; what
   that check protects (the bug, contract, or regression); the slice that delivers it. This column is the only
   link between slices and criteria.
10. **Orientation** — placement, and the glossary under a `Glossary:` label; the renderer explains each term on
   hover wherever it appears.
11. **Impact** — one row per lane: affected / unaffected / n/a, and why.
12. **Start here** — the one first action of the first slice, doable in minutes: a file to open, a test to write,
    a command to run. Starting is the hardest step; make it obvious.
13. **FAQ** — present once the user has asked a question about the plan: the entries of
    `common/faq.md`.
14. **Separately** — the out-of-scope issues, per `common/writing.md` § Rules; left out when there are none.

### Plan lines

- A slice is named by what it delivers (*Add the `--json` flag*), a criterion is its sentence, a decision is its
  question — and that name is how the rest of the plan refers to it.
- Each slice says what works once it merges, in concrete terms (*`check --json` prints one error per file*).
- Each problem states its fix, after its cause and effect.
- Each line passes one test: does the reader need it to approve or build the change? A line about how the plan
  was found, what was considered on the way, or what review changed belongs in `log.md`.
- A group past five items puts the most important first; `presentation.md` folds the rest.

## presentation.md

Instructions for a renderer that knows nothing about the plan, written for any renderer. It decides how the
page looks; `plan.md` decides what it says, and the renderer keeps every item.

Everything it names already exists in `plan.md`; content the look needs goes into `plan.md` first. Write:
- **Reading order** — every `plan.md` section, in the order the reader should meet them, and which open first
  versus fold (orientation, impact, and the tail of any group past five items fold).
- **Per section** — its visual form: table, list, code block, callout, before/after, tree, cards.
- **Diagrams** — per `plan.md` diagram, by section: its preferred drawing (flow, sequence, state, layers, …) and
  what to highlight (new, changed, removed, one-way). Its nodes and edges stay in `plan.md`.
- **Interactivity** — what the reader should be able to explore: steps to walk through, paths to trace, detail to
  reveal on hover. Ask for any visual, colour, or interaction that makes the plan easier to understand.
- **Emphasis** — the one or two things the reader must not miss: the riskiest decision, the accepted unknowns.
- **Test status** — a visible badge per test: `new`, `changed`, `existing`.
