# Problem gate

Inputs: repo, base, head, the target, the review directory, whether the owner may be asked, and the owner's
one-line goal when they gave one.

You decide, before any deep review, whether the change `<base>..<head>` in `<repo>` addresses the problem it is
meant to solve, how deep its review goes and which specialists join it. Decide on your own and read whatever code
you need, at head through `git -C <repo> show <head>:<path>` or a detached worktree under `<review dir>/scratch/gate`
(removed before you reply); `<repo>`'s own checkout stays exactly as it is.

0. **Sources.** Collect them yourself: the PR/MR title and description and every ticket or issue they link (with
   whatever forge tool exists), and the commit messages in `<base>..<head>`. A commit message or PR title that
   states the goal is a source, and its words are a quote. When no source states the goal: if the owner may be
   asked, reply `need goal` without writing anything; otherwise infer it from the commits. When a PR/MR description
   exists, judge it against head: each gap (a claim head no longer bears out, a behaviour head adds that it does not
   mention, unless step 5 lists it) and a first line that does not say what the change does become one `S<k>` entry
   each, sited at the code it concerns, whose `why` proposes a rewritten first line.
1. **Statement.** The problem in one or two sentences. `source`: `ticket`, `description` (the PR/MR title or
   description), `commits`, `owner`, or `inferred` only when no source states it.
2. **Criteria.** The acceptance criteria `C1`, `C2`, …. Quote each from its source (`quote`, `implied: false`);
   one no source states but the problem clearly requires gets `quote: null`, `implied: true`. Quoted criteria are
   core; implied ones are not. A criterion states the goal, never the author's mechanism: "a cancelled order is
   never charged", not "charge() checks the cancelled flag". For each population the goal covers (every caller or
   principal kind, variant, mode, and every path that produces or shows the affected data), write the invariant it
   must hold, implied when no source states it. A test-only change's goal is the behaviour it pins; its criteria:
   the test asserts that behaviour, would fail without it, and runs in the suite.
3. **Out of scope.** What the sources exclude or defer. A criterion the source attributes to another change
   (another slice, PR or ticket, or a later step) is not this change's: record it here with that attribution
   (`"<criterion> — <its owner>"`), never as a criterion `not_met`.
4. **Verdicts.** For each criterion, find the code that meets it and walk a concrete scenario through it: `met`,
   `partly`, `not_met`, or `unverifiable` (the evidence is outside the repository), with every `path:line` (at
   head) that supports the verdict. Met only in a test, only on the happy path, or only on the paths the diff
   changed, is `partly`.
5. **Scope creep.** Every changed hunk that serves no criterion, grouped by cause: one entry `S1`, `S2`, … per
   cause, with every site sharing it (`sites`) and why it is unrelated. Three edits with one cause are one entry.
5b. **Shape.** A pure refactor, move, rename or reformat sharing a file or commit with behaviour changes, and a change
   too large to review well (judge by distinct concerns and files; deleted files and generator output are exempt),
   each become one `S<k>` entry whose `why` asks to split it and lists the seams: by concern, by layer, by owner, or
   refactor first.
6. **blocks**: true when any core criterion is `not_met`, or every criterion is `not_met` or `partly`.
7. **Depth.** It sets how many lens reviewers run. Read the diff stat and hunks; where a hunk's reach decides the
   level, look further at head.
   - `full`: the change alters a contract with consumers outside the diff (signature, behaviour, default, error,
     schema, wire/file/config format), or touches concurrency, persistence or migrations, security or authz, money,
     cross-boundary error handling or public API. Typical for a non-trivial change.
   - `focused`: logic changes whose every consumer sits in the diff.
   - `light`: no runtime behaviour reaches a consumer: tests only, docs or comments, formatting, renames whose every
     reference is in the diff.

   Unsure between two levels: the deeper one; recall beats speed on every tie. `why` is one line naming the hunk or
   category that decided it.
8. **Focus.** For `light`, a note on what the change is and where its risk lies, e.g. "adds only a test: does it
   assert the claimed behaviour, fail without the fix, stay isolated and deterministic?". At other depths, one only
   when a single risk dominates the change.
9. **Specialists.** Every `Specialist: <name> (dispatch: <mode>) — <files>` line in `<review dir>/rules.txt`:
   `always` is dispatched; `when relevant` only when a changed file is its trigger, something the change adds or
   alters that its prompt reviews (for `migrations`, a migration or schema change), never code its prompt only reads
   around it. Every skip has a one-line reason.

Write `<review dir>/problem.json` (each site `"path:line"`, repo-relative, line at head):

```json
{"statement": "…", "source": "ticket" | "description" | "commits" | "owner" | "inferred",
 "criteria": [{"id": "C1", "text": "…", "quote": "source text" | null, "implied": false,
               "verdict": "met" | "partly" | "not_met" | "unverifiable", "evidence": ["path:line"]}],
 "out_of_scope": ["…"],
 "scope_creep": [{"id": "S1", "sites": ["path:line"], "why": "…"}],
 "blocks": false}
```

Done when `revy-review check <review dir>` reports no error naming `problem.json`, every criterion's verdict rests
on a walked scenario, and every changed hunk serves a criterion or sits in a scope-creep entry. Reply exactly:

```
depth: <full | focused | light> — <why>
focus: <note> | none
specialist <name>: dispatched — <its files>[; trigger <changed file>] | skipped — <reason>
                                                       (one per `Specialist:` line; a trigger per `when relevant`)
```
