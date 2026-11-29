# revy-review — spec

The steps and roles live in `skill/SKILL.md` (the coordinator) and the briefs it dispatches (`problem.md`,
`setup.md`, `reviewer.md`, `adversary.md`, `investigator.md`, `verifier.md`, `fixer.md`). This spec holds the
principles, the file formats with what `revy-review check` enforces, and why the design is the way it is.

## Principles
1. **Floor, never ceiling.** Prompts set the minimum a review must cover and never cap the agent: lenses add depth,
   never narrow scope; no lead or step limits, no named model or harness tool. Better models and harnesses improve
   the tool for free.
2. **Owner-curated rules.** The rules floor is the owner's knowledge base: topic folders, one rule per file with
   `When` / `Ask` / `Not when` / `Report as`.
3. **Understandable and maintainable by the owner.** Prompts in Markdown; code only where determinism matters
   (schemas, quotes at head, accounting, report round-trip, comment text). Rust only.
4. **Any harness.** A skill in the open Agent Skills format; dispatch uses whatever subagent mechanism the harness
   has. No code ever calls a harness or a forge.
5. **Impact beyond the diff is the core.** Every reviewer traces every touched contract outward to all callers and
   consumers and every new assumption inward to all producers, with the best code intelligence available.
6. **Recall beats speed on every tie.** Depth, probes and proofs scale with risk, never the edge-case matrix, the
   impact trace or the rules floor; an unsettled doubt is a suspicion, never a `fine`.

## Why the pipeline looks like this
- **The coordinator only coordinates.** It never reads code or runs tests, so its context holds state and results
  and survives long reviews and fix loops. It routes `check` errors and relays `sync`'s summary instead of reading
  reviews.
- **Depth by risk.** The gate sets `full` (4 lens reviewers: two lens pairs, each drawn twice), `focused` (2) or
  `light` (1, with a `focus` note). Two independent draws per lens pair is where `full` buys recall; a change whose
  behaviour reaches no consumer outside the diff does not need it. Unsure → the deeper level. report.md renders the
  depth so a wrong call is visible.
- **Separate subagents.** Each reviewer starts from a clean context; that is what makes verdicts independent and
  a disagreement (one reviewer's finding against another's `fine`) a signal the verifier runs a test on.
- **Probes and proofs where reading cannot decide.** A run probe is a new test of the riskiest cells; it runs for
  concurrency, cost at scale, dependency/runtime/OS behaviour, precision, parsing, doubted cells and vs_base cost or
  ordering claims, and otherwise the unit records why reading settles it. A reviewer commits a proof only for a
  claim the code alone does not show; the verifier proves disputed findings, and kept blocking ones unless the fix
  loop reproduces them test-first anyway.
- **An adversary at `full`.** After the reviewers, lens and specialist, it attacks their riskiest `fine` verdicts
  and weakest causes: nothing else checks a `fine` again, so a wrong one is a missed bug.
- **Root cause on every finding.** A finding names the decision that makes its failure possible and every sibling
  site sharing it; the verifier merges by cause and the fixer removes it at every sibling, so a round fixes a class
  of defect rather than one instance.
- **Severity is urgency, not a filter.** `reviewer.md` "Severity": the bar is the best code for the problem, not
  code no worse than base, so every improvement is raised; a preference nothing backs is a `suggestion`, never
  blocking or dropped; the verifier sets the final level from its walk.
- **Answers go in the code.** In the fix loop a question answered by a fact the code does not show goes to the
  fixer as a comment where the code relies on it; an answer only in a report helps no later reader.
- **Suspicions go to the strongest model.** One investigator per independent group of suspicions, in parallel.
- **Tiers, harness-neutral.** `top` / `strong` / `fast` (SKILL.md) instead of model names (principle 1). A cheaper
  tier for reviewers waits for eval evidence that it keeps recall.
- **Fix-loop depth follows severity, not categories.** Round 1's depth comes from the gate; later rounds review
  only the fix range at `full` (contract change), `focused` (a blocking fix) or `light`, so the loop converges
  instead of re-running `full` on every persistence fix. A finding identical at the original base that no
  criterion covers is listed, not fixed: fixing it would grow the change and feed the next round. So is a
  non-blocking finding whose fix would change a contract base already had, since that forces a `full` round.
- **Isolation.** Parallel subagents run tests at once; setup's `workspace` recipe gives each its own worktree and
  per-`<n>` instance of everything a test run writes, and never touches the repo's own checkout. The recipe keeps
  head and the review directory as placeholders, so later reviews of the change copy it.

## Rules and specialists
- Two rules folders, in load order: the skill's `rules/` (required) and `~/.revy-review/rules/` (optional). Each
  subfolder is a topic, one rule per file `<topic>/<id>.md`; the file name is the id, unique across both. Format:
  `skill/rules/README.md`. No rule topic is known to the code.
- `langs` is a hint printed in the index; reviewers skip rules by it themselves. A path-based filter missed
  languages that only content shows (`go.mod`, `.npmrc`, SQL in strings), and the index is read by path, so its
  size never reaches the coordinator.
- Specialists: `reviewers/<name>.md` in the skill, then in `~/.revy-review/reviewers/`, file-name order within each; the
  stem is the name. Format, extension and the reserved name `adversary`: `skill/reviewers/README.md`. A `when relevant`
  specialist is dispatched only when the diff adds or alters what its prompt reviews, and the gate names that file; no
  path matching. Fix rounds carry round 1's decisions. Start a concern as a rule; promote it to a specialist when it
  needs its own context.

## Review directory
`~/.revy/reviews/<repo name>/<slug>/<base7>..<head7>/` (SKILL.md, "Target and state"), named by the main worktree so
every worktree of a repository shares it. A PR's slug is its number (`pr-<number>`, `mr-<number>`), so its URL and its
bare number find the same reviews; a range's comes from its branch (`<B>`, the branch checked out at `<B>`, or `<B>`'s
short sha), never the range, so `<base>..HEAD` nests no range in the path. New revisions get a new directory, so nothing
is overwritten or renamed. It holds `state.json`, `rules.txt`, `capabilities.md`, `baseline.md`, `fix-suite.md`,
`problem.json`, `reviews/<n>.json`, `investigations/<n>.json`, `verified.json`, `report.md`, `questions-<n>.md` (owner
questions too long for chat), `summary.md` (fix mode's final summary, in round 1's directory) and `scratch/` (worktrees
and builds, deleted when the review is done). The helper parses none of `rules.txt`, `capabilities.md`, `baseline.md` or
`fix-suite.md`; `next` only copies them.

Every command but `next` takes an optional `[dir]`, default the current directory, and reads `<dir>/state.json`.
`skill` in it is the skill's directory: the helper resolves the rules and specialist folders from it, so the layout
lives in one place and `rules` and `check` see the same sources.

## Formats and what `check` enforces
All JSON, UTF-8. `site` = `"path:line"`, repo-relative, line at head; `check` rejects a site that names no line of its
file at head (a fix round's `problem.json` excepted). Each shape lives in the brief that writes it; below is what
`check` adds. Every finding, in `reviews/*.json`, an investigation item's `finding` and `verified.json`, needs a
non-blank `cause`.

- **`state.json`** (SKILL.md): `round` ≥ 1 decides gate-item accounting and how `problem.json` is checked. `depth`
  (`level`, non-blank `why`) is required once any `reviews/*.json` or `investigations/*.json` exists, or `verified.json`
  outside a gate stop; its level sets L (`full` 4, `focused` 2, `light` 1). `specialists` is required once any review
  exists: exactly one decision per loaded specialist, no unknown name, a non-blank reason per skip, no skip of an
  `always` one. `mode` (`self` | `team`) steers only the skill.
- **`problem.json`** (`problem.md`): at least one criterion, unique `C<k>` ids, and evidence on every `met` or `partly`
  one; `check` recomputes `blocks` (any core criterion, one with a quote, `not_met`, or every criterion `not_met` or
  `partly`; `unverifiable` never blocks) and rejects a mismatch; `scope_creep` ids are `S<k>`, unique, each with
  non-empty `sites`. In fix rounds (`round` > 1) it is a copy whose sites point at an older head: its sites and `blocks`
  go unchecked.
- **`reviews/<n>.json`** (`reviewer.md`): `n` is only a file and isolation key, unique across `reviews/` and
  `investigations/`. A file whose `lens` is a dispatched specialist's name is that specialist; every other file is
  a lens reviewer, except `lens: "adversary"`: the adversary's file owes no coverage and does not count toward L,
  but is otherwise checked like any review, and its suspicions need investigations.
  - Schema; the quote found within ±3 lines of the first site at head; every `finding` verdict names a finding in
    the file; every cited rule id is a rule file.
  - A lens reviewer's file has, per changed file, at least one `unit` entry sited in it or a `no_logic` entry
    naming it (a generated or vendored file: one `no_logic` naming what produced it, its input reviewed instead);
    the error names the file and both ways. A specialist owes no coverage: the helper cannot know its
    focus.
  - A `unit` carries `cases` answering every floor dimension (`size`, `boundaries`, `absence`, `shape`,
    `variants`, `state`, `failure`, `concurrency`, `vs_base`) with non-blank text, and a `probe`: `{cmd, output}`,
    `{why_not_run}` or `{settled_by_reading}`, all non-blank. `cases` or `probe` on another kind is rejected.
    `fine` with `why_not_run` is rejected (an unrun probe leaves the verdict `suspect`), and so is `suspect` with
    `settled_by_reading` (a doubt reading did not settle needs a run).
  - `suspect` needs `suspicion` (`id` = `<n>.s<k>`, unique, `claim`, `evidence`, `open_question`, `tried`, all
    non-blank) and `finding: null`; `suspicion` on any other verdict is rejected.
  - A `proof` is optional and checked strictly: every field non-blank, `test` splits at its first `::` into a
    repo-relative path and a name, `commit` is a commit in the repository and `test`'s path exists in it.
- **`investigations/<n>.json`** (`investigator.md`): the union of all shards resolves every reviewer suspicion
  exactly once (an id in two files is an error naming both), every id exists, and a self-raised id (`<n>.s<k>`,
  with `raised`) belongs to its own file; `raised` appears only on self-raised items. `confirmed` needs a
  `finding`, validated like a review finding; `unresolved` needs `check`; `finding` is null unless confirmed,
  `check` null unless unresolved.
- **`verified.json`** (`verifier.md`): every review finding, confirmed investigator finding and, in round 1 only,
  gate item (`C<k>` for `not_met` / `partly`, `S<k>` per scope-creep entry) appears exactly once in some
  `merged_from` or in `dropped`; `refuted_by` exists at head; a kept proof's commit exists. Once it exists, only
  its proofs are checked against git, since the verifier deletes the other proofs branches. It also requires at
  least L lens-reviewer files, one file per dispatched specialist and, when any review holds a suspicion,
  investigations covering each; exempt in round 1 when `problem.json` has `blocks: true` and no review exists (a
  gate stop).

`check` prints, after the per-file ok lines and without failing, what the coordinator needs to decide without
reading files: per review file `ok (<lens>: <c> contracts, <u> units, <f> findings, <s> suspicions; probes <r> ran
/ <b> by reading / <x> not run)`, then `open suspicions:` with one line per suspicion that has no investigation
item (`<id> <site> — <claim> | open: <open_question>`), and in round 1 `gate items: …`. The counts make a shallow
review visible.

## report.md and comments
- `sync` refuses a review that does not check clean; renders `report.md` from `verified.json` when absent, otherwise
  reads back the owner's edits; then prints a counts line (`[wrote ]report.md: <n> findings (<p> to post), <o> own
  findings`) and the owner summary: the verdict line, counts by severity, blocking titles, `questions:` (each question
  finding with its id), `scope questions:` (`<id> [<severity>] <title> — <why>` per finding merged only from `S<k>`
  items, kept out of `questions:` because only the owner settles them), criteria verdicts, unresolved suspicions
  each with its check, and proof branches.
- `verdict: <v>`, `<v>` exactly one of `not ready` (a blocking finding, or a core criterion `not_met`), `ready after
  minor fixes` (else a non-blocking finding) or `ready`. Findings count as report.md holds them: posted blocks, at
  the owner's severity, and own findings, so a retraction (`post: no`) moves the verdict. Fix mode's `summary.md`
  starts with the same line, over what the loop left open (SKILL.md 4a); other skills parse it, so the three strings
  are fixed.
- One block per kept finding: `### F<k> — <title>`, `- post: yes | no`, `- severity: …`, `- where: site, site`, a
  blank line, the body (why it breaks, then `Cause: …`, then `Fix: …`) up to the next `##`/`###` heading. A proven
  finding's body holds, between why and cause, ``Reproduced by `<test>` — `<cmd>`:``, the test's code fenced (info
  string: the test file's extension), `At head:` and its failing excerpt, then `At base:` unless `base` is `n/a`.
  The code comes from the proof commit: the test named by the last `::` segment (parameters and subtests cut) with
  the attributes or decorators above it, through its end; when none is found, the test file's diff in that commit,
  fenced as `diff`.
- After the findings: `## Proofs` lists the local branches that contain kept proof commits, with how to run or
  drop them; `## Suspicions (unconfirmed)` renders each unresolved suspicion as `### U<k> — <claim>` with `- where:`,
  `- evidence:`, `- open question:`, `- check:`; `## Review depth` as `- <level>: <why>`; `## Specialists skipped`
  as `- <name>: <reason>`. Last, `## My findings` takes `- site [severity] — text`.
- Read-back skips headings inside a code fence and reads only `post: yes` blocks and own findings: a bad post flag,
  severity or site, or a posted block without its fix, is an error at `report.md:line`; a site outside the diff is a
  warning (it would post as a general comment). The owner may edit or delete `Cause:`. Everything else, notes
  included, is ignored and never posted. `post: no` is also the fix loop's exclusion.
- `comments` prints, per `post: yes` finding and own finding, separated by `---`: the first site, `<label>
  (<blocking|non-blocking>): <title>` (conventional comments: issue / question / suggestion), the body with its
  reproduction, `Also at <other sites>.`, the cause, the fix. No ids, rule ids, review-directory paths or tool mentions;
  `## Proofs` and suspicions are never printed.

## CLI (`cli/`)
One standalone `revy-review` binary, pure and file-based except reading git objects for quotes, the diff and
proofs.
- `rules [dir]`: validates both rules folders and the specialists (a `When:` line per rule, unique ids and names,
  known `rules:` topics, a prompt (an extension may be header-only), a valid `dispatch:`, no specialist named
  `adversary`; each error names the file) and prints the index: per folder `Rule files: <dir>/<topic>/<id>.md`,
  then `<id> (<topic>) [<langs>] — <When>`; then per specialist `Specialist: <name> (dispatch: <mode>) — <file>`
  (extended: `<built-in file> + <owner file>`) with its own index indented two spaces below it.
- `check [dir]`: validates every file present and the accounting across them (Formats above).
- `sync [dir]`, `comments [dir]`: as in report.md and comments above.
- `next <round commit> --depth <full|focused|light> --why "<why>"`, run from a round's directory: creates the next
  fix round's directory `<head7>..<fix7>` beside it, with `capabilities.md`, `rules.txt` and `problem.json` (reviewers
  use its statement and criteria) copied in, `fix-suite.md` as `baseline.md`, and `state.json` = this one's `repo`,
  `target`, `mode`, `skill` and `specialists`, `base` = its `head`, `head` = the commit's full sha, `round` + 1 and the
  given `depth`; prints its path. It refuses a missing file, a commit that is unknown or does not descend from
  `head`, a `round` of 5 (the loop's last), state without `specialists`, and an existing target directory.

Errors are precise and actionable; the skill routes each to the subagent that wrote its file.
