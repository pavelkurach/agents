---
name: revy-render
description: Render a markdown plan or document into one polished, self-contained HTML page — highlighted code, linked file paths, colour-coded status, diagrams. Use when a skill hands you a `plan.md` (with an optional `presentation.md`) to render, or when the user asks to render a markdown file visually.
---

# revy-render

Present software-engineering information in the form that makes it easiest to understand: every item in the visual
that carries it best, colour that always means the same thing, every word of the document kept as written. Judge each
visual by one question — does it make this easier to understand than any alternative? — and let that decide its kind
and size; [visuals.md](references/visuals.md) holds that judgement.

Inputs: the markdown file, an optional presentation file (how it should look), an output directory, and the
repository root(s) its paths refer to.

The content is the markdown, verbatim. You decide only the look, and the look has no ceiling: when a figure would
carry information better than the markdown's own shape, add it. The renderer handles markdown, code
highlighting, path links, status colours, and Mermaid on its own; [components.md](references/components.md) is
everything it can draw.

## Steps

### 1. Plan the look

Read the markdown and the presentation file. For each section, pick its best form per
[visuals.md](references/visuals.md); for each request in the presentation file, decide how to meet it. A request
to redraw an existing diagram is met by restyling it — kind classes, caption — keeping its nodes and edges. A request
for a form the renderer lacks (a slice card, a before/after pair, test badges) is met by the nearest component or an
inserted figure, and the substitution goes in your report.

**Done:** every section and every presentation request is mapped to a named form — substitutions named — and you
know whether any figure is to be inserted.

### 2. Look file

Write `look.json` in the output directory (fields in components.md § Look file): section order, folds, emphasis,
the list-tail fold, and `watermark` — `"DRAFT"` when the caller says the document is not final. The title and its
lead always open the page; `order` places the `##` sections after them.

**Done:** every placement, fold, and emphasis the presentation file asks for is in `look.json`.

### 3. Figures — only when step 1 chose figures to insert

Copy the markdown to `render.md` in the output directory. Insert each figure from step 1 there, beside the
content it draws, as a fenced block from components.md, derived only from data already in the document. Change
nothing else in the copy. A document with no inserted figures needs no copy: skip this step.

**Done:** every node, edge, and number in a figure traces to the document.

### 4. Render

With figures, the copy is `--plan` and the original `--source`, which fails the render when the copy differs from
the original anywhere outside the inserted figures. Without figures, the original is `--plan` and there is no
`--source`.

```
node <this skill>/render/render.mjs --plan <plan> [--source <original.md>] --look <look.json> --out <dir> --repo <root> [--repo <alias>=<root>] [--local-root <checkout>] [--local-root <alias>=<checkout>] [--link <web-url>@<sha>] [--link <alias>=<web-url>@<sha>] [--evidence <log.md>]
```

`--local-root` is where local file links open, the reader's own checkout, when `--repo` is a scratch worktree that
goes away (default: the `--repo` root). A cited dependency source — a crate in the cargo registry, a toolchain's
std — is one more `--repo <alias>=`, and an aliased repo with its own forge commit takes `--link <alias>=`
(components.md § Other repos). `--lint` in place of `--out <dir>`, with every other flag the same, runs the
same render without writing and ends with `✓ lint clean` or `✗ lint: <N> errors, <M> warnings`. On first use run
`npm install --prefix <this skill>/render` (once, needs network).

**Done:** it printed `wrote <path>`, and every `warn:` line is fixed or reported.

### 5. Look at it

```
node <this skill>/render/check.mjs <dir>/<original name>.html --full <dir>/shots
```

It renders 1440, 1024, and 390 px in light and dark, prints one `✗` line per defect — page overflow, diagram
text under 12 px, code text under 10 px (a code block's Fit shrinks its text to fit, never below 10 px), text
overflowing its shape or overlapping, clipped boxes, headings touching what follows — and writes a
contact sheet and full-page shots. Look at them too: a section in the wrong place, a figure that does not make
its claim. Fix and repeat, at most twice. The last line is always `✓ check passed: no problems` or
`✗ check failed: <N> problems` (`1 problem` for one), and the exit code is 0, 1 or 2 (no browser found; say so); no
such line means the check did not run.

A defect in the document or your figures you fix there. A defect in the renderer's own CSS or script — the page
breaks on content it is documented to handle — you report as is: the `✗` line and the page path. The page and the
document stay as the renderer made them.

**Done:** the check prints ✓, or each remaining problem is reported; the caller has the page path.
