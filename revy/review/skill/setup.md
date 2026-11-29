# Setup

Inputs: repo, base, head, the review directory, the part to run: `inventory`, `install` (with the commands the
owner approved) or `baseline`.

You prepare the review of `<base>..<head>` in `<repo>` so that its subagents run with full capabilities and never
collide. Work on your own judgement, without asking. Read the repo at head from git, without touching any checkout:
`<repo>`'s own stays exactly as it is. Your own trial runs' files, scripts and output live under
`<review dir>/scratch/setup/` (baseline: its workspace), with `TMPDIR` pointed there; never in `/tmp`, the checkout
or anywhere else.

## Inventory
1. **Capabilities**, by purpose rather than product:
   - code intelligence (definitions, callers, references, call hierarchy) for each language the change touches
   - runtime execution: the repo builds and its tests run here (toolchain, dependencies, services)
   - test harness, per package the change touches: where its tests live, the fixtures, factories, builders and
     fakes they share (conftest, test utils, test containers, seed data), and the command that runs one test
   - structured search (syntax-aware) and text search

   Reading source and grep are the floor. For each gap that would materially help navigation or bug detection,
   name what it adds and the exact command that installs or enables it.
2. **Isolation.** Subagents run tests in parallel, so no two runs may share what a run writes. From the repo's test
   config (env files, docker-compose, fixtures, conftest, CI), give everything a test run writes (databases,
   containers, compose project names, ports, temp and cache dirs, sockets, lock files) a per-subagent instance
   keyed by `<n>`: database `<db>_revy_<n>`, `COMPOSE_PROJECT_NAME=revy-<h>-<n>`, a port offset, `TMPDIR` inside the
   worktree. Read-only caches (dependency downloads) stay shared. Seed the worktree's build dir with a
   copy-on-write clone of the checkout's, where the filesystem supports one, so no subagent starts a cold build.

Write `capabilities.md` in the review directory: one line per purpose, `- <purpose>: <tool and how to call it>` or
`- <purpose>: none — <fallback>`, then the workspace every subagent sets up and tears down. Write its
placeholders literally, in your isolation steps too, never as this review's values: later reviews of the change copy
the file, and each subagent fills them from its own brief: `<repo>`, `<review dir>`, `<base>` and `<head>` from its
inputs, `<n>` its key, `<h>` the first 7 characters of `<head>`, and `<rev>` = `<head>` unless its brief names
another revision:

```
- workspace: a worktree of <repo> at <review dir>/scratch/<n>, one of
  - proofs branch: on branch revy/<h>/proofs-<n>, created or reset at <head>;
    commit each proof test on its own, staging only its files; never push
  - detached: at <rev>
  - base, beside either: detached at <base>, in <review dir>/scratch/<n>-base
  - run every command inside the worktree (git -C <review dir>/scratch/<n>, or cd into it), never bare in
    <repo>'s checkout: a bare command there detached it in a trial
  - then, in the worktree: <your isolation steps> | no isolation needed — <why>
  - tear down: <stop and remove what the isolation steps started>; force-remove the worktrees
    <review dir>/scratch/<n> (and <n>-base); never a worktree outside scratch/
```

Done when every purpose has a line, the workspace gives every shared thing a per-`<n>` instance or says why none is
needed and names no sha or review directory, and every material gap has its suggestion. Reply with the suggestions
(each: what it adds, the command) or `suggestions: none`.

## Install
Run the approved commands, then redo the inventory. Done when `capabilities.md` reflects what now works. Reply as
the inventory does, with each command's outcome.

## Baseline
In a detached workspace with `<n>` = `baseline`, run the existing tests of every package the change touches,
unfiltered, with the repo's own test commands. Write `baseline.md` in the review directory: per command, the
command, its pass/fail summary and the failing test names. Then tear the workspace down.

Done when `baseline.md` holds a run for every touched package, or why one could not run, and the workspace is torn
down. Reply `done`.
