# Design

What the plan's Decisions, Changes, Delivery, and Acceptance and tests sections decide, at the depth that leaves
the implementer no design decision.

## Decisions

One table row per decision. A decision needs at least two real alternatives; a single option is a constraint.

| Decision | Reversibility | Chosen | Cost paid — by whom | Rejected — and why it loses |
|---|---|---|---|---|
| Priority representation | one-way | `enum Priority` | stored tasks need a migration | *String*: no migration, admits invalid values at 6 call sites |

- Steelman each rejected option, then name the specific cost that kills it.
- `one-way`: wire formats, public ids, schema shape, auth boundaries — anything a consumer encodes against.
  Decide every one-way decision now; sort them first.
- **Owner**: the user owns every one-way decision and every decision that changes scope, user-visible behavior,
  or who pays a cost; you own the rest.
- The bar: types carry the invariants and parse at the boundary; the domain's words are the code's words; each
  rule lives in one place; reuse an existing seam, type, or module that meets this bar before adding one.
- **Plan the best form.** Existing code is no precedent: a pattern that misses the bar is replaced in the code the
  change edits, never copied; consistency decides only between options that both meet the bar. A decision that
  misses the bar says why in its cost cell.
- Improving code the change does not edit is a scope change: it takes a Scope line the user confirmed, or goes
  under Separately.
- Solve the problem in `Problem`, now: generality, options, and extension points no requirement needs are cut; a
  decision that adds one names the requirement that needs it.
- A decision that contradicts an ADR or documented convention says so in its row.

## Regime

**known-domain** (a variation on what the codebase already does — model types exhaustively) or **exploratory**
(the shape is uncertain — the first slice is a tracer bullet with minimal types). Known-domain is the default and
goes unstated; an exploratory plan says so in its Delivery section.

## Contracts

| Planned | Left to the implementer |
|---|---|
| every new or changed type — all fields, the full error taxonomy | internal helpers |
| signatures of public seams and changed APIs, before → after as code | private decomposition |
| the to-be call flow — happy path and every failure path | local control flow |

Type model, in the target language's real syntax, signatures only:
- the invariant each type closes, and where parsing happens
- every error variant (without typed errors: every message a caller can receive)
- where exhaustiveness is enforced
- what is load-bearing beyond the shape: derives, ownership, dispatch, `Send`, `#[non_exhaustive]`

Language forks that are decisions, not details:

| Language | Fork |
|---|---|
| Rust | where a bound is enforced — a `NonZero*` newtype deletes the failure *and* any criterion observing it |
| Go | no sum types: interface + switch vs `Kind` + nilable fields vs `Kind` + `(T, bool)` accessors; is the zero value valid |
| Python | exceptions vs `T \| Failure`; is the boundary library's model the domain type |
| TypeScript | the error carrier — thrown, `Result`, Effect — it changes every signature |

To-be flow: every failure path, with the compensating action wherever a failure follows a mutation. When the
change touches concurrent or transactional code, state locks, ordering, and what is atomic with what; otherwise
write `no concurrency surface`.

## Test seams

1. An existing seam first — this wins.
2. Then the highest one, closest to the public interface.
3. As few as possible.

Prove the seam, at the smallest cost that proves it:
- **Reaches the code** — a passing test that already exercises this code through the seam is the proof; cite it.
  Otherwise run a probe through the seam.
- **Guards the constraint** — for each constraint the plan exists to protect, show a test at the seam goes red
  on a build that violates it: a throwaway prototype of just enough of the change for the test to run, then the
  same prototype with the constraint broken — the smallest that shows it, never the full implementation. The plan
  stays the design: where the prototype departs from it, its evidence line names the departure. A seam
  that stays green against the violation does not guard it.

Every probe and prototype runs inside the project's own test harness, in a worktree of the snapshot under
`scratch/`, per `common/evidence.md` § Runtime evidence. Record each run as evidence.

## Acceptance criteria

Criteria restate the behavior change and its edge cases as checks: every given / when / then example maps to a
criterion, or the plan says why it has none. Each criterion is a plain-English sentence that is:
- **falsifiable** — name the observation that would fail it
- **observable** — an outcome a caller or user sees; an internal mechanism only when it *is* the feature (a
  cache), saying why
- **not true by construction** — ask what implementation would fail it

Its `verify` is a command that fails when the work is absent (it asserts on the runner's report of *that* test,
since filter-based runners pass on a filter matching nothing), or a manual check naming what a person observes.
`verify` runs at implementation; checks you run while planning are evidence.

Every user-visible criterion also carries an **as a user** check, tagged by what it proves — `adds` or
`changes` (must fail on the base and pass on the head) or `keeps` (must pass on both): what the user does in a sandbox and what they
see — a command and its output, a page and what it shows — run against the slice's own code: its PR worktree at
the recorded head, never the main checkout. Tests in the code prove the code; this proves the
change works from the user's side before merge. When no sandbox exists for it, the plan proposes one: what it
gives — its launch command and ready signal, a read-only health check before driving it, how to drive each
criterion through the interface a user touches, the side effects to record beside what is visible, where the
evidence goes, and its teardown — and the slice that adds it if it needs code. A repo-local verification recipe,
when one exists, is the starting point. Propose it to the user in step 4.

## Tests

Be pragmatic: full coverage of the change with the fewest tests that give it. Coverage is every behavior
branch, failure path, and contract the change adds or alters. Every test **earns its place** by protecting
something the rest of the set does not: it catches a realistic bug, pins a contract a consumer relies on, or
locks a regression. Name what each test protects; a test whose only protection is a coverage number, a
no-crash assertion, or a restatement of the implementation gets a sharper assertion or is dropped.

- **Reuse first**: an existing test that already covers a criterion is cited as-is; an existing test whose
  assertion moves is changed in place; a new test is the last resort.
- **One behavior per test**, readable top to bottom — arrange, act, assert — with the expected value inline.
- **Variations of one behavior are rows** of one parametrized test (`rstest`, `pytest.mark.parametrize`, or the
  project's equivalent), so each body stays linear.
- **Each test sits at its cheapest seam**: unit for pure logic, the existing CLI or integration harness for
  wiring — one wiring test per path.

Each planned test carries a status:

| Status | Means |
|---|---|
| `new` | a test written for this change |
| `changed` | an existing test whose setup or assertion this change edits |
| `existing` | an existing test that already covers a criterion, unchanged — cited by its path and name |

## Slices

The plan ships as a graph of independently mergeable slices.

- **Vertical by default**: each slice makes a caller- or user-visible behavior work and carries its proof.
  A behaviorless foundation slice is justified only when several slices share it or a compile-compat change
  has nowhere else to go.
- **Smallest atomic**: split only where a reviewer could reject one slice and approve its neighbour; after each
  merge the tree is shippable.
- **Size**: one concern a reviewer holds in one sitting — about 100 changed lines is typical, about 1000 is too
  large, and files count too (200 lines across 50 files is too large). Between two cuts, take the smaller.
  Deleting whole files and output of a trusted automated refactoring tool are exempt, each its own slice.
- **Cuts**, preferred in order:
  1. vertical — one caller-visible behavior per slice;
  2. by owner — files needing different reviewers (schema, config or flag, code) each in their own slice;
  3. horizontal — only for a contract several slices share, defined once;
  4. a layer × feature grid when both repeat, each cell a slice.
- **First caller**: a new API, type, or flag lands in the slice with its first real caller.
- **Refactor apart**: a move, rename, extraction, or reformat a behavior change needs ships as its own
  `backward-compatible` slice ahead of it, with no behavior change; a local rename inside code the slice already
  edits stays. When the code to refactor is untested, the slice before it adds tests for its current behavior.
- **Mergeability label**: `backward-compatible` · `feature-flag <name>` · `scaffolding (consumed by <slice>)` ·
  `breaking — <what changes for whom>`.
- **Data migrations** are their own slice, compatible both ways, ahead of their consumer: expand → migrate →
  contract, dropping the old form only after a zero-reader check.
- **Wide fan-out** of one contract change: expand → migrate caller groups → contract.

Each slice carries:
- its name — what it delivers for a caller, in plain English (*Add the `--json` flag*);
- what works once it merges, in concrete terms (*`check --json` prints one error per file*);
- its files;
- `needs` — real ordering edges, including "its verify needs that slice's harness";
- its verify, its as-a-user check (or the sandbox it needs), and its mergeability label;
- the exact signatures it consumes and provides, each named and defined once in the plan's Changes section;
- the binding constraints it must keep.

Checks before the draft is done:
- every `consumes` is `provides`d by a slice reachable through `needs`
- every user-visible criterion has an as-a-user check a person can run in a named sandbox
- every changed file appears in some slice's files; an edit several slices need in one shared spot (a parser
  table, a registry, a config map) belongs to one slice the others `need`; any other shared file is a `Risk:`
  naming the slices and the spot, since a probe on prototypes does not predict the real merge
- every criterion names its one owning slice; a slice's review checks only the criteria it owns
- every `provides` is consumed by a later slice or is user-visible
- no slice mixes a behavior change with a move, rename, or reformat of other code
- every slice is within the size guide, or says why it cannot be cut smaller
