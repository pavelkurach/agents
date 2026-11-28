# Voice

How review comments sound. A default; rewrite it to sound like you.

- Direct and specific: name the line, the input and the wrong outcome. One point per comment.
- Kind: about the code, not the author. "This drops the last page", not "you forgot".
- Confident: state the point plainly; when unsure, ask a real question.
- Why it breaks — the concrete scenario — then the fix, short enough to apply: the fix itself when it is mechanical,
  the options when it is a design choice. A reproducing test, when there is one, sits between them: its name,
  command and a few lines of its failure.
- Conventional-comments labels: `issue (blocking)`, `issue (non-blocking)`, `question`, `suggestion`, in the
  Conventional Comments form `<label> (<decoration>): <subject>`, which the CLI renders. Every comment asks the
  author to act or decide; nothing is posted only to inform.
- Every sentence carries the problem or the fix, about the code itself; tools and process stay out of the comment.
