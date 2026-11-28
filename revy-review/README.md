# revy-review

A code-review skill for agent harnesses, with a small Rust CLI that validates every step. It reviews a change for
what it breaks: a problem gate that also sets the review's depth, one to four lens reviewers that trace impact
beyond the diff, specialists that each review one focus, at `full` depth an adversary that attacks the reviewers'
`fine` verdicts, parallel investigators for the doubts the reviewers could not settle, one verifier, an editable report, a visual explanation of it (in the fix loop, of the unresolved suspicions only), and a fix loop for
self-review.

- `skill/`: `SKILL.md` (the coordinator's steps), the subagent briefs, `rules/`, `reviewers/` (specialists),
  `examples/`.
- `cli/`: the `revy-review` binary the skill runs.
- `docs/spec.md`: principles, file formats, what `revy-review check` enforces, and why.

## Install
From this folder:
1. CLI: `cargo install --path cli` (puts `revy-review` on PATH).
2. Skill: symlink the skill folder into your harness's skills directory, e.g.
   `ln -s "$PWD/skill" ~/.claude/skills/revy-review`.

## Use
- `/revy-review` reviews the current branch; `/revy-review <PR/MR | commit | A..B>` reviews that target.
- `/revy-review fix` reviews your branch and fixes the findings on its own; nothing waits for you. Fixes land in
  the worktree that has the branch checked out; uncommitted tracked work there is first committed as
  `wip: revy-review snapshot` (undo: `git reset --soft HEAD~1`). Each round
  re-reviews only the previous round's fixes, at a depth that follows their severity, for at most 5 rounds; one
  commit per round, never pushed. It ends with one summary per round and what is left open.

Reviews live in `~/.revy/reviews/<repo>/<target>/<base7>..<head7>/`, `<repo>` being the main worktree's name, so
all worktrees of a repository share them; `report.md` there is the report you edit
before posting. Every finding names its root cause, the decision that makes it possible, and the sibling sites
that share it, so a fix removes the cause everywhere. A finding whose claim rests on runtime behaviour, and outside `fix` every blocking one, comes with
a test that fails at head wherever its code can run here, committed on a local `revy/<head7>/proofs-<n>` branch.
`report.md`'s `## Proofs` names those branches and how to run or drop them. They are never pushed, and in team
mode the PR branch is never touched.

```
revy-review rules     # validate the rules and specialists, print the rules index
revy-review check     # validate every file in a review directory and the accounting across them
revy-review sync      # render report.md from a clean review, or read back your edits; prints the summary
revy-review comments  # print the post-ready comments from report.md
```

## Extending
**Rules** (one question a reviewer must answer where the diff matches a condition) and **specialists** (an extra
reviewer with its own focus) ship in `skill/rules/` and `skill/reviewers/`. Yours go in `~/.revy-review/`, loaded
after the built-ins:

```
~/.revy-review/
├── rules/
│   └── <topic>/<id>.md       # one rule per file; the folder is its topic, the file name its id
└── reviewers/
    └── <name>.md             # one specialist per file; the file name is its name
```

A specialist file with a built-in's name extends that built-in instead of replacing it.

A rule, `~/.revy-review/rules/payments/amount-as-float.md`:

```markdown
# amount-as-float
langs: python, typescript

When: The diff stores, computes or serializes a money amount.
Ask: Is the amount an integer of minor units or a decimal type end to end, including JSON and the database column?
Not when: display-only formatting of an amount that is never stored or summed.
Report as: `<amount>` is a float, so `<operation>` rounds cents; fix: integer minor units or Decimal end to end.
```

Formats: `skill/rules/README.md` for rules, `skill/reviewers/README.md` for specialists. To share a company pack,
keep `~/.revy-review/` in a git repository and clone it there. `revy-review rules` names every broken file; fix it
before reviewing. Your tone for posted comments goes in `skill/voice.md`.

## License
MIT — see `LICENSE`.
