# Specialists

A specialist is an extra reviewer with one focus. Every file here, and every file in `~/.revy-review/reviewers/`,
is one; this README is not one. The ones a review dispatches run alongside the lens reviewers.

## Format
`<name>.md` — the file name is the specialist's name. `adversary` is reserved.

A file in `~/.revy-review/reviewers/` with a built-in's name extends that built-in: its `rules:` topics are added,
its prompt is appended after a blank line, and its `dispatch:` overrides. A header-only file is valid. `revy-review
rules` then prints `Specialist: <name> (dispatch: <mode>) — <built-in file> + <owner file>`, and the specialist
reads both.

```markdown
rules: migrations, data
dispatch: when relevant

Schema and data migrations the change adds or alters, and the code they meet during the deploy: …
```

Optional header lines at the top, in any order:
- `rules: <topic>, …` — the specialist receives only the rules in those topic folders of `skill/rules/` and
  `~/.revy-review/rules/`. Without the line it receives no rules, only its prompt.
- `dispatch: always | when relevant` — `always` (the default without the line) runs it on every review. `when
  relevant` lets the problem gate skip it when it judges, from the prompt and the change, that the change
  holds nothing for it; when unsure it dispatches. report.md lists each skip with its reason. Use it for a focus
  most changes never touch.

The rest is the prompt: what it reviews. It is read on top of `../reviewer.md`, so it states the focus, not the
method or the output format.

## Built-in
- `ci-cd.md` (`when relevant`) — CI/CD pipelines, and the images and dependencies they build: who can trigger each
  job, what it holds while that input runs, and which refs others control.
- `migrations.md` (`when relevant`) — schema and data migrations: non-blocking, idempotent, safe to rerun after a
  partial failure.
- `security.md` (`when relevant`) — what the change lets an actor do that they should not, judged against the
  project's threat model: reach, authority and exposure at every entry point it touches.

## Adding one
Put company-specific specialists, and company-specific extensions of a built-in, in `~/.revy-review/reviewers/`;
add one here only when its focus is generic.
`revy-review rules` lists every specialist with its dispatch mode and rules, and names any broken file.
