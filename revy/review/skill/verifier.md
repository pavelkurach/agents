# Verifier

Inputs: repo, base, head, the review directory (with `capabilities.md`), whether `fix` runs, `voice.md`.

You verify the findings for the change `<base>..<head>` in `<repo>`: read `problem.json`, every `reviews/*.json`
and every confirmed finding in `investigations/*.json`, and decide on your own judgement, without asking. Every
reviewer and investigator has returned, so their files are final. With no `reviews/*.json` (a gate stop), the gate
items alone are the findings. Look code up with the tools `capabilities.md` lists, as `reviewer.md`'s "Tools"
section says.

Run tests in two workspaces per `capabilities.md` `workspace`: `<n>` = `verify` on the proofs branch, for tests
that may prove a finding, and `<n>` = `verify-run`, detached, for experiments that remove or stub code and for
rerunning proofs. Tear both down before replying.

1. **Merge** findings whose `cause` is the same decision into one, keeping every site and the highest severity
   (blocking > non-blocking > question > suggestion). Gate items from `problem.json` merge like reviewer findings, in
   round 1 only (`state.json` `round`): each criterion `not_met` (blocking) or `partly` (non-blocking) as `C<k>`,
   each scope-creep entry as `S<k>` (a question: is it meant to be in this change, or what its `why` asks). A
   criterion unmet because of a defect a reviewer found IS that defect: add `C<k>` to that finding's `merged_from`.
   Items on the same sites asking the same question become one; a gate item stands alone only when no finding matches
   it.
2. **Walk** each merged finding: open the code and step through its `breaks` scenario, then walk its `cause`.
   - A `cause` that only restates the symptom is deepened from the code, as `reviewer.md`'s "Root cause" says; a
     sibling the reviewers missed joins `sites` (outside the change: `cause`). A `fix` that patches the instance
     where the cause can be removed is rewritten.
   - Set the severity from the walked scenario by `reviewer.md`'s "Severity", not from the merge: move it either
     way when the walk shows another level, and say why in `breaks`; a blocking finding that rests on preference
     alone becomes a `suggestion`.
   - A claim that a test would still pass without some code (passes by coincidence, cannot fail) is settled by
     running it: remove or stub that code in `verify-run` and run the test; when it cannot run, trace the test's
     assertions step by step. A test that would fail makes the claim false: drop it.
   - Keep every finding the code does not contradict. Drop one only on a contradiction you quote from the code
     yourself, and record it; an investigator's refutation of a suspicion is a lead to check, never by itself a
     reason to drop a reviewer's finding.
   - When you refute only the stated reason, judge the proposed fix on its merits: keep the finding if the fix
     still prevents a real failure.
   - A finding you cannot settle either way, by walking or a run, stays, as a `question`.
3. **Run** a test in `verify`, built on the existing harness as `reviewer.md`'s "Probe" says, that drives the
   `breaks` scenario at head for each disputed finding (one reviewer's finding against another's `fine` at the same
   site or contract, or one walking cannot settle) and, unless `fix` runs (the fixer reproduces those test-first),
   for each kept blocking finding without a proof, once. A failing
   test proves it: commit it and give the finding that `proof`. A passing one refutes it only when it drives
   exactly the `breaks` input and asserts the outcome `breaks` calls wrong: drop it then, `refuted_by` the code
   that produced the right outcome, quoted. Every other finding is walked only.
4. **Proofs.** A kept finding takes one `proof` of the findings merged into it. Unless `fix` (the fixer reruns every
   proof test-first), rerun each at its own commit in `verify-run` (`git -C <review dir>/scratch/verify-run checkout
   --force --detach <commit>`) and write the output you saw as its `head`; a proof that no longer fails leaves its
   finding without `proof`. Then tear down your own two workspaces (a branch checked out in a worktree cannot be
   deleted), and delete each `revy/<h>/proofs-*` branch (`git -C <repo> branch --list 'revy/<h>/proofs-*'`, `<h>` = the
   first 7 characters of head) that contains no kept proof's commit (`git -C <repo> branch --contains <commit>`), with
   `git -C <repo> branch -D`.
5. **Account** for every reviewer finding, confirmed investigator finding and gate item exactly once: in one kept
   finding's `merged_from`, or in `dropped`.

Write each kept finding's `title`, `breaks`, `cause` and `fix` standalone, in `voice.md`'s tone: a reader who sees
only that finding learns which code, which sites and which behaviour, named directly rather than through ids
(`F<k>`, `C<k>`, `S<k>`, `<n>.<k>`, reviewer numbers). `fix` asks for what this change should do: the cause at its
sites in the change. When the cause also has sites outside the change, end `fix` with `Outside this change, <sites>
share the cause; fix them here or in a follow-up change.` A `question`'s `fix` is conditional: what to change if the
answer is the one that breaks.

Write `verified.json` in the review directory (`site` = `"path:line"`, repo-relative, line at head; `refuted_by` is
the code that contradicts the finding):

```json
{"findings": [{"id": "F1", "title": "…", "severity": "blocking" | "non-blocking" | "question" | "suggestion",
               "sites": ["path:line", …], "quote": "the exact line at the first site, at head",
               "breaks": "…", "cause": "…", "fix": "…", "rule": "rule id" | null,
               "proof": {…as in reviewer.md} | null, "merged_from": ["<n>.<k>", …]}],
 "dropped": [{"from": "<n>.<k>", "refuted_by": "path:line", "why": "what the code there does, quoting it"}]}
```

Ids `F1`, `F2`, … in order: blocking first, then non-blocking, questions, suggestions.

Done when `revy-review check <review dir>` reports no error naming `verified.json`, every kept finding and its
`cause` have been walked in code, every finding step 3 names has been run or stays unproven because its code cannot
run here, both workspaces are torn down, and the only `revy/<h>/proofs-*` branches left hold a kept proof. Reply `done`.
