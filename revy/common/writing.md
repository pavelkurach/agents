# Writing

Shared by the revy skills: the content rules every document follows, and the markup contract any
renderer implements. Each skill's own writing file gives its sections and what it asks of the renderer.

## Rules

### Shape

- **Picture first.** Shape carries the meaning: a diagram for anything with steps, branches, layers, states, or
  structure; a table for three or more items sharing fields; every enumeration a list — files, symbols, flags,
  cases, steps — one item per line, even of two. Two things joined by "and" inside a sentence are prose; a comma
  run or a `files:` field is an enumeration. Inside a table cell or a glossary line, separate items with middle
  dots: `a` · `b` · `c`. A flow of
  three or more hops, any branch, a lifecycle, or a layering is a Mermaid diagram, failure edges included; a one-
  or two-step behaviour is a sentence. Prose only for a reason or a trade-off. Any visual, colour, or interaction
  that helps understanding is worth using.
- **Lead with the fact.** Every section opens with the fact it turns on: when a picture opens the section, its
  caption states that fact; otherwise its first line does. A reader who reads only a section's first and last line
  knows what it says and what follows.
- **First principles.** Build the reader's model from the ground up, before any detail hangs on it:
  - the problem the subject solves, stated without the system's own vocabulary;
  - the forces any solution must answer — constraints, failure modes, scale, who can be trusted;
  - the core concepts, each introduced only when the problem needs it, with the one thing it exists to do; a
    general concept the subject rests on (a merge-base, an index, a lease) is explained from scratch too;
  - the design as a consequence: a diagram from forces to concepts to mechanisms, so the reader could re-derive it.

  Claims about this system cite evidence; a general concept cites a `via:doc` source when it is not common
  knowledge. Each skill's writing file names the section the model lands in.

### Diagrams

- **Colour every path** with the classes of § Markup contract, wherever colour carries meaning: the main path
  `ok` and each failure path `failure`, on edges as well as nodes, so the reader sees at a glance which way things
  go wrong; what a change adds, alters, or removes `new` / `changed` / `removed`; the part a task or finding
  touches `focus`. Where the step order is ambiguous, pin it — main path first, then each failure path — so
  stepping through tells the story in order.
- **Zoom like C4.** Each structure diagram stays at one level and its caption names it: *context* (the system, its
  users, outside systems), *container* (each separately run or stored piece — process, CLI, database, queue, file
  store — and the channel between them), *component* (the parts inside one container), *code* (types and
  functions). Zoom in one level at a time, from the widest view down to the subject; a level with nothing new to
  show merges into the next. Draw them as flowcharts — Mermaid's own C4 syntax lays out poorly.
- One diagram, one question, and the question picks the form: who calls whom, in what order → sequence; what
  states, and what moves between them → state; what depends on or contains what → flowchart; what the user goes
  through → journey; how variants differ → one small diagram per case, same layout. Past about 12 nodes, draw an
  overview plus one diagram per stage.
- Every edge label is a verb naming the mechanism: *calls `refresh()`*, *writes `state.json`*, *302 to `/login`*.
- In sequence and journey diagrams, the user is the first participant.

### Text

- **One name per thing.** Name each thing by what it is, in words, and use that one name across diagrams,
  tables, and text; each is a glossary term or a cited symbol, so the page can make it interactive.
- **Plain English.** Refer to things by those names. The ids on the page are evidence ids and the ids a quoted
  source defines (a review report's finding ids); code identifiers, paths, and commands appear as typed. A term a
  newcomer would look up goes in the glossary, is defined inline at first use, or gives way to plain words. A
  glossary term counts as defined wherever it appears, since every mention shows its definition on hover.
- A prose sentence states one thing in under 20 words; a prose paragraph is at most two sentences. A glossary
  definition, a table cell, and a chunk note are each one clause.
- **Standalone lines.** Every line stands alone — a popup, a note, a table row read by itself still makes sense.
  Name the thing again instead of "as above", "keep in mind", or a pronoun pointing out of view.
- Literal words, free of idiom. A hedge appears only where something is genuinely uncertain, and says what.
- A problem is stated as its cause and its effect.
- Name each case concretely: *expired token → `401`, redirect to `/login`*; *empty list returns `[]`*; *adds 2
  files, changes 4*.
- Show the user's side wherever there is one: what they see, click, wait for, and get on failure.
- An issue noticed outside the subject's scope goes under `Separately` at the end, never inline, one line each,
  so the body stays on its subject.
- Say each thing once. Cut words, never an actor, a step, a case, a consumer, a branch, or a failure path.

### Code

**Show the code a claim turns on** — the branch that decides a flow, the type that shapes data, the contract a
caller relies on, the line a finding cites. Each snippet of existing code:
- is copied verbatim from the studied revision, at most about 20 lines, starting and ending at a syntactic
  boundary — a whole statement, block, or item — with elisions marked `…`; a located diff shows its whole hunk
  instead, and a mode that sets its own unit (revy-explain's `code` Walkthrough) follows that unit;
- is fenced with its location and evidence id (§ Markup contract);
- sits beside the claim or diagram stage it backs;
- is followed by notes keyed by cohesive chunk — a guard, a loop, a transformation, a call and its error handling
  — only where the chunk carries a decision, a non-obvious why, a contract, or a trap.

### Claims and references

- Every claim about existing code or behaviour cites its evidence id: *the session lives 24 h (E4)*. A diagram
  cites per edge — in the edge label, or an `Edges:` line beneath it — or once in its caption when one id backs
  every edge.
- **Every reference is a link**, in the forms of § Markup contract — a section, an FAQ entry, a diagram, code,
  evidence, history, an outside document — so the page can make it clickable and hoverable.
- Backtick every identifier, path, and command; a span holding a backtick takes double backticks:
  ``` `` `missing field` `` ```.

## Questions

Every question carries its full context: the user switches between many sessions and remembers nothing of this one.
Name the skill and the task, what is settled so far, why this question is asked now, and what each answer changes.
What an existing explanation already covers is linked to its section, not re-explained; only what it leaves out is
explained, with visuals. A batch goes to chat when each question stands alone this way in a line or two. When a
question needs more than that, the batch becomes a page: `questions-<n>.md` in the skill's working directory,
numbered per batch. Per question it gives the context first — a diagram, table, or code, per § Rules — then the
question, the options with their trade-offs, and the recommended default. Render it per `render.md`, then give the
user the page path plus a one-line list of the questions; the answers come back in chat.

## Markup contract

The forms a renderer turns into meaning on the page. Each document marks meaning only through them, and any
renderer of these documents implements every one.

### Diagrams

Mermaid, with the caption — one sentence, the figure's claim — after `mermaid` on the fence line:
```` ```mermaid Retry and breaker live in the client ````.

Semantic classes, the same names everywhere, instead of colours:

| Class | Marks |
|---|---|
| `ok` | the success path |
| `failure` | a failure path, and the node it ends in |
| `focus` | the part a task, finding, or figure is about |
| `user` | the user, the reader's side |
| `new` · `changed` · `removed` | what a change adds, alters, removes |
| `risk` | a risk |
| `oneway` | a one-way decision or step |
| `accepted` | an accepted unknown |
| `context` | unchanged surroundings, shown for orientation |

- A node takes a class as `A[Parse]:::new` or `class A,B failure`; an edge takes one through its id:
  `B e1@-->|no| E`, then `class e1 failure`.
- In a sequence diagram `focus` is a `rect focus … end` block, and a failure an `alt` branch.
- The step order, where pinned, is a comment listing node ids: `%% steps: A, B, C`.

### Status words

A table cell's whole content or first word, or a bullet's first word:

| Group | Words |
|---|---|
| tests | `new` · `changed` · `existing` |
| files | `added` · `modified` · `removed` |
| decisions | `one-way` · `reversible` |
| impact | `affected` · `unaffected` · `n/a` |
| slices | `backward-compatible` · `feature-flag` · `scaffolding` · `breaking` |

### Callouts

A paragraph, line, or bullet starting with exactly one of:
- `Answer:` — the document's answer;
- `Trust:` — the trust line;
- `Edges:` — a figure's per-edge evidence, `Edges: A→B E3 · B→C E3, E4`, beneath the figure;
- `Risk:` · `Mitigation:` · `Accepted:` · `Blind spot:`.

### Code references

- A backticked path, relative to the repository root: `src/auth/session.rs`.
- Lines: `path:L245-L260`; a symbol: `path::symbol` — `src/auth/session.rs::Session::refresh`; a symbol at its
  lines: `path::symbol:L245-L260`, the lines joined by `:`.
- With several repositories, the alias first: `web:src/login.tsx::LoginForm`.
- A snippet fence carries its language, location — lines of the studied revision — and evidence id:
  ```` ```rust src/rules.rs:240-260 E7 ````. Its notes follow the closing fence directly, each starting with its
  range: `L250-L258 — retries once, then gives up`; one line is written as a range, `L247-L247`.
- A located diff fence carries `diff`, the path, the evidence id, and the PR when there is one:
  ```` ```diff src/rules.rs E7 PR #42 ````; its body is `@@` hunks. Its notes key head lines `L250-L258 — …` and
  removed base lines `-L40-L52 — …`.

### Links

- A section or FAQ entry: a markdown link to its heading, `[Flows](#flows)`.
- A diagram: by its caption, `[the container view](#fig-containers-of-the-fix-loop)` — `#fig-` plus the caption's
  opening words.
- History: `commit <sha>`, `PR #<n>`, `issue #<n>`.
- An outside document: its URL.

### Glossary

`- term: definition` bullets under a `Glossary` heading or a `Glossary:` label: the term's one-line meaning here. A
definition may end with a link to the section or FAQ entry explaining it in full, `[more](#<anchor>)`.

### Evidence ids

`E<n>`, the id of a ledger line ([evidence.md](evidence.md) § Recording), cited inline: *`list` never sorts (E3)*.
