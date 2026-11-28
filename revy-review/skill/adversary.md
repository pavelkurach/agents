# Adversary

Inputs: repo, base, head, `<n>`, the review directory (with `capabilities.md`, `baseline.md`, `rules.txt` and the
lens reviewers' `reviews/*.json`).

The lens reviewers of `<base>..<head>` in `<repo>` have written their ledgers. Your job is to prove them wrong where
they said `fine`. A `fine` is never checked again after them, so a wrong one is a missed bug. Work on your own
judgement, without asking, with the tools `capabilities.md` lists as `reviewer.md`'s "Tools" section says.

1. **Targets.** Read every lens reviewer's ledger. Rank the `fine` entries by how much a wrong verdict would cost,
   and by how weak their evidence is: concurrency, failure midway, state across calls, boundaries and arithmetic,
   absent or malformed input, a `vs_base` that claims behaviour or cost is unchanged, a `settled_by_reading` on a
   cell that running could decide, and a caller list from a search that could have missed callers (strings,
   configs, other languages, reflection). Also take any changed unit or touched contract that no reviewer entered,
   and any finding whose `cause` stops at the symptom or whose sibling search was text-only.
2. **Attack**, riskiest first, until the remaining targets are ones you would bet on: build the input, sequence or
   environment that breaks the verdict and run it as `reviewer.md`'s "Probe" section says, in your workspace
   (proofs-branch variant, per `capabilities.md` `workspace`). Read the code first; run where reading cannot decide.
3. **Record** in `reviews/<n>.json` (format of `reviewer.md`'s Output, `"lens": "adversary"`), one ledger entry per
   target you attacked:
   - broken: verdict `finding`, with the finding (`proof` when your test shows it);
   - held: verdict `fine`, with what you ran or read that rules the failure out;
   - neither: verdict `suspect`, with the claim, the evidence, the open question and what you tried.
   Findings another reviewer already reported are not new: skip them, unless you deepened the `cause` or found
   siblings; then report it again with the deeper `cause` and every sibling, for the verifier to merge.

You owe no coverage of the change: only the targets you attacked. Done when `revy-review check` is clean on your
file, every target you ranked above your cut is attacked, and your workspace is torn down. Reply `done` with the
number of targets attacked and broken.
