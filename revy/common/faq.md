# Follow-ups

Shared by revy-explain and revy-plan. Every question the user asks about a rendered document — later in the same
session or in a new one — becomes an FAQ entry in that document.

1. **Drift.** Compare the code in scope now with the studied revision in the log ([evidence.md](evidence.md)
   § Snapshot). When it has moved, tell the user what moved and ask: answer at the studied revision, the
   recommended default (worktrees rebuilt per evidence.md § Worktrees), or refresh the document first, the way the
   skill names. An entry answered at a drifted revision carries a `Drift:` line naming what moved since, each
   change as `commit <sha>`.
2. **Evidence.** Answer from the existing ledger first. For what it lacks, dispatch an explorer for exactly that
   question, and record what it found as new ledger lines, continuing the existing ids.
3. **Entry.** Append a `###` entry to the document's `FAQ` section, oldest first, headed by the question verbatim.
   The entry is the detailed answer, written per [writing.md](writing.md) § Rules, picture first: a Mermaid diagram
   when the answer has steps, branches, or structure; a table when it compares options; a located snippet with
   chunk notes when it is about code; then the fewest words that finish the answer. It cites evidence ids,
   glossary terms, and code references throughout.
4. **Glossary.** When the question is about something the document mentions — a concept, a component, a symbol, a
   behaviour — give it a glossary line ending with a link to the entry, `- term: one-line definition
   [more](#<faq-entry-anchor>)`, or add that link to its existing line. Every mention then shows the short answer
   on hover and links to the detailed one.
5. **Patch.** When the answer corrects, extends, or changes the body — a claim, a decision, a slice, a criterion,
   a contract — change the body the way the skill patches, and end the entry with `Changed:` naming the sections
   it touched.
6. **Render.** Render again per [render.md](render.md), and give the user the answer in one or two lines plus the
   page path.

**Done:** the entry, its glossary line when the question names something in the document, and every body change
appear in the render, and the user has the answer and the page path.
