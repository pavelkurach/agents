# Writing

What revy-explain adds to `common/writing.md`, whose rules and markup contract every line of
`explanation.md` follows.

## explanation.md

Content only — diagrams as Mermaid, since their nodes and edges are claims the verifier checks. How the
markdown becomes the page is § Presentation.

Sections, in order:

1. **Title + Answer** — a noun-phrase title (≤ 60 chars), the request verbatim, then `Answer:` and the answer in
   one or two sentences. A reader who stops here leaves with the gist. Then the trust line, per § Trust.
2. **Map** — one C4 context diagram: the system, its neighbours, the user, and where the subject sits among
   them. Draw it `flowchart TD`, or with at most about four nodes per row, so it fits the page width.
3. **First principles** — the mental model, built per `common/writing.md` § Shape (First principles).
4. **Glossary** — every term the cold reader would look up — domain words, internal names, acronyms — each
   linking the section or diagram that explains it in full, when one does.
5. **Body** — the mode's Body sections, each detail hung on the model from First principles.
6. **Owner's view** — the rows of `common/evidence.md` § Owner's depth, each a table or diagram, each row cited.
7. **Gaps** — every open item; `none` when there are none.
8. **Separately** — the out-of-scope issues, per `common/writing.md` § Text; left out when there are none.
9. **Start here** — the one first step to take with this knowledge, doable in minutes: a file to open, a
   command to run, a question to settle with someone.
10. **FAQ** — present once the user has asked a question: the entries of `common/faq.md`.

## Trust

A **claim** is a sentence, table row, or list item that cites an evidence id, plus each diagram edge.

`log.md` § `Claims` holds one line per section of `explanation.md`, named by its heading (`Answer` for the title
block): `<section> — claims N · verified V · wrong W · unsettled U · corrected C`. Each verifier replaces the line
of every section it checked, with exact counts. `corrected` carries over: the replaced line's `corrected` plus its
`wrong`, since every `wrong` claim is fixed before the next round. After round three, each self-checked fix moves
its claim from `wrong` to `corrected`.

The **trust line** sums the latest lines: `Trust: N claims · V verified · C corrected by verification · G open`,
the open count linking to Gaps. G counts the Gaps entries, every `unsettled` claim among them. The trust line is
outside every count, never a claim itself: it is written last, from the final lines of `log.md` § `Claims`.

## Presentation

Ask the renderer for what is specific to an explanation:
- the sections in the order written;
- Title, Answer, the `Trust:` line, and Map on the first screen.
