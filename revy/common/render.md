# Render

Shared by revy-explain and revy-plan: the hand-off of a finished document to its renderer.

## Renderer

Read `renderer` from the skill's config file. When the file or key is absent, ask the user which installed skill
renders the documents, recommending `revy-render`, which implements every form of [writing.md](writing.md)
§ Markup contract, and save the answer as `renderer = "<skill>"`.

## Lint

With `revy-render`, lint the document before the hand-off and fix every warning it prints on the document — a
path or symbol not found, a line range off, a diagram that fails to draw. Lint takes the render's own `--repo`,
`--link`, and `--evidence` (§ Hand-off), so it prints exactly the warnings the render will:

```sh
node ~/.claude/skills/revy-render/render/render.mjs --lint --plan <document> --evidence <dir>/log.md \
  --repo <worktree> [--repo <alias>=<worktree>] --link <web-url>@<link-commit>
```

A repository with no link base ([evidence.md](evidence.md) § Recording) gets no `--link`; lint's
`unrecognised git host` warning names exactly that case, so it is the one warning left as it is. A clean document
ends the run with `✓ lint clean`. A worktree already removed is rebuilt first, per
[evidence.md](evidence.md) § Worktrees.

With another renderer, run its lint when it has one, else parse each diagram with `mmdc`.

## Hand-off

Dispatch a subagent to invoke the `renderer` skill, writing into `<dir>/render/`. When its Skill tool does not
list the renderer, it reads `~/.claude/skills/<renderer>/SKILL.md` and follows it. Give it:
- the document;
- `<dir>/log.md` as the evidence ledger (§ `Evidence`);
- per repository, the studied revision's worktree as its root (`--repo`; [evidence.md](evidence.md) § Worktrees,
  rebuilt when gone; the checkout itself while no revision is fixed yet), with its alias when there are several,
  and its link base, when it has one, as `<web-url>@<link-commit>` (`--link`; [evidence.md](evidence.md)
  § Recording);
- per repository whose root is a worktree, the user's own checkout as `--local-root [<alias>=]<checkout>`, so
  open-locally links outlive the worktree; with no link base, these local links are the page's only code links;
- each FAQ entry collapsed;
- the look requests the skill names.

Tell it the document is the content, rendered verbatim: every section, item, and diagram node and edge as written;
it decides only the look. When the skill is missing or fails, report the error and ask the user for another.

## Page check

When the renderer returns, confirm every section, item, and diagram node and edge of the document appears in the
page, and that the renderer's own checks passed or it reported each remaining problem. Give the user the page path
plus what the skill names.
