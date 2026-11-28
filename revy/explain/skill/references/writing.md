# Writing

What revy-explain adds to `common/writing.md`, whose rules and markup contract every line of
`explanation.md` follows.

## explanation.md

Content only — diagrams as Mermaid, since their nodes and edges are claims the verifier checks. How the
markdown becomes the page is § Presentation.

Sections, in order:

1. **Title + Answer** — a noun-phrase title (≤ 60 chars), the request verbatim, then `Answer:` and the answer in
   one or two sentences. A reader who stops here leaves with the gist. Then the **trust line**, from the last verify:
   `Trust: N claims · V verified · C corrected by verification · G open`, the open count linking to Gaps. Count
   the final explanation: N its claims, C those fixed in any round, G its Gaps entries, V the rest.
2. **Map** — one C4 context diagram: the system, its neighbours, the user, and where the subject sits among
   them. Draw it `flowchart TD`, or with at most about four nodes per row, so it fits the page width.
3. **First principles** — the mental model, built per `common/writing.md` § Rules (First principles).
4. **Glossary** — every term the cold reader would look up — domain words, internal names, acronyms — each
   linking the section or diagram that explains it in full, when one does.
5. **Body** — the mode's Body sections, each detail hung on the model from First principles.
6. **Owner's view** — the rows of `common/evidence.md` § Owner's depth, each a table or diagram, each row cited.
7. **Gaps** — every open item; `none` when there are none.
8. **Separately** — the out-of-scope issues, per `common/writing.md` § Rules; left out when there are none.
9. **Start here** — the one first step to take with this knowledge, doable in minutes: a file to open, a
   command to run, a question to settle with someone.
10. **FAQ** — the follow-up entries, per `common/faq.md`.

## Presentation

Ask the renderer for what is specific to an explanation:
- the sections in the order written;
- Title, Answer, the `Trust:` line, and Map on the first screen.
