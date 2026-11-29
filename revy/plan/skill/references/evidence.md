# Evidence

What revy-plan adds to `common/evidence.md`.

## Bug

Right after the snapshot, make the failure happen: add a test beside the tests that already cover the code, using
their fixtures and helpers, and run it per `common/evidence.md` § Runtime evidence. The red test is the first
evidence item and the first acceptance criterion.

When it does not reproduce, ask the user how to proceed, giving the suspected reason and what would settle it
(`common/evidence.md` § Runtime evidence), with your recommended next move.

Then trace the root cause per `common/evidence.md` § Root cause. The plan fixes that cause.

## Enumerate in full

| Enumerate | Scope |
|---|---|
| Entry points | into the affected behavior |
| Consumers | one hop out from every symbol the change touches — calls, imports, registrations, generated bindings, config links |
| Tests | covering the behavior today |
| Config, flags, env | that alter it |

## Impact lanes

Account for each lane: `affected` (naming what), `unaffected` (with the evidence), or `n/a` (with the reason).

| Lane | Covers |
|---|---|
| API | public interfaces, CLI surface, wire and file formats |
| Data at rest | stored data, schemas, migrations |
| Concurrency | shared state, ordering, locks, async |
| Resource bounds | memory, time, size, rate limits |
| Observability | logs, metrics, traces, error messages |
| Compatibility | old and new versions side by side, rollback |
| Configuration | flags, settings, environment |
| Tests | the suites the change touches |
| Security | trust boundaries, auth, secrets |

These lanes are the floor. Add a lane for any other area the change can affect — performance, cost,
accessibility, localization, a downstream team, a deploy pipeline — and account for it the same way.

## Markers

| Marker | Means |
|---|---|
| `via:prototype` | built the proposed design in `scratch/` and ran it |

## Recording

Ledger lines go under `log.md` § `Evidence`. Below them, under the same heading, record the owner's depth
(`common/evidence.md` § Owner's depth) and the orientation (§ Orientation), each claim citing its ledger ids.

Once the plan is drafted, each ledger line the plan cites ends `| backs: <statement>`, naming the plan statement
it backs.

## Orientation

For a reader who never opened the repo, record:
- `placement`: one line — what the subsystem is, what calls it, what it calls
- `touched flows`: every path the change touches, as-is, failure edges included — the source for the plan's
  to-be flow
- `glossary`: each term a newcomer would look up, with its meaning here
