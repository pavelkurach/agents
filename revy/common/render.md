# Render

Shared by revy-explain and revy-plan: the hand-off of a finished document to its renderer.

## Renderer

Read `renderer` from the skill's config file. When the file or key is absent, ask the user which installed skill
renders the documents, recommending `revy-render`, which implements every form of [writing.md](writing.md)
§ Markup contract, and save the answer as `renderer = "<skill>"`.

## Lint

With `revy-render`, lint the document before the hand-off and fix every warning it prints on the document — a
path or symbol not found, a line range off, a diagram that fails to draw. A `file is not committed at HEAD`
warning names a file the snapshot holds uncommitted; it is expected, and the page links that file locally:

```sh
node ~/.claude/skills/revy-render/render/render.mjs --lint --plan <document> --evidence <dir>/log.md
```

With another renderer, run its lint when it has one, else parse each diagram with `mmdc`.

## Hand-off

Dispatch a subagent to invoke the `renderer` skill, writing into `<dir>/render/`. When its Skill tool does not
list the renderer, it reads `~/.claude/skills/<renderer>/SKILL.md` and follows it. Give it:
- the document;
- `<dir>/log.md` as the evidence ledger (§ `Evidence`);
- each repository root, with its alias when there are several, and its link base as `<web-url>@<link-commit>`
  ([evidence.md](evidence.md) § Recording);
- each FAQ entry collapsed;
- the look requests the skill names.

Tell it the document is the content, rendered verbatim: every section, item, and diagram node and edge as written;
it decides only the look. When the skill is missing or fails, report the error and ask the user for another.

## Page check

When the renderer returns, confirm every section, item, and diagram node and edge of the document appears in the
page, and that the renderer's own checks passed or it reported each remaining problem. Give the user the page path
plus what the skill names.
