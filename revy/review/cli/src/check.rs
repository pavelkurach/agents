//! `revy-review check`: every file in the review directory, the accounting across them, and
//! the counts and open items the coordinator acts on.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::num::NonZeroU32;

use crate::diff::{Change, HeadFiles};
use crate::investigations::{self, Shard};
use crate::model::{Diagnostic, RepoPath, Round, State, Text};
use crate::problem::{self, CriterionVerdict, Problem};
use crate::proof::{self, Cited, ProofObjects};
use crate::review::{self, LedgerEntry, Probe, Review, Subject, Verdict};
use crate::specialists::{self, Specialist};
use crate::verified::{self, Verified};

/// How much of an open suspicion's claim and question the counts line shows.
const CLIP: usize = 120;

/// The parsed files of one review directory; absent files are `None` or empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewDir {
    pub state: State,
    pub problem: Option<Problem>,
    /// `(reviews/<n>.json, review)` in file-name order.
    pub reviews: Vec<(String, Review)>,
    /// In investigator-number order.
    pub investigations: Vec<Shard>,
    pub verified: Option<Verified>,
}

impl ReviewDir {
    pub fn cited_paths(&self) -> BTreeSet<RepoPath> {
        let problem = self.problem.iter().flat_map(Problem::cited_paths);
        let reviews = self
            .reviews
            .iter()
            .flat_map(|(_, review)| review.cited_paths());
        let confirmed = self
            .investigations
            .iter()
            .flat_map(Shard::findings)
            .flat_map(|(_, finding)| finding.sites.all().map(|site| &site.path));
        let verified = self.verified.iter().flat_map(Verified::cited_paths);
        problem
            .chain(reviews)
            .chain(confirmed)
            .chain(verified)
            .cloned()
            .collect()
    }

    /// Every proof git must hold. Once `verified.json` exists only its proofs count: the
    /// verifier deletes the branches of the proofs it did not keep.
    pub fn proofs(&self) -> Vec<Cited<'_>> {
        let Some(verified) = &self.verified else {
            let reviews = self.reviews.iter().flat_map(|(file, review)| {
                review
                    .findings
                    .iter()
                    .enumerate()
                    .map(move |(index, finding)| (format!("{file}: findings[{index}]"), finding))
            });
            let confirmed = self.investigations.iter().flat_map(Shard::findings);
            return reviews
                .chain(confirmed)
                .filter_map(|(at, finding)| {
                    Some(Cited {
                        at: format!("{at}.proof"),
                        proof: finding.proof.as_ref()?,
                    })
                })
                .collect();
        };
        verified
            .findings
            .iter()
            .enumerate()
            .filter_map(|(index, finding)| {
                Some(Cited {
                    at: format!("verified.json: findings[{index}].proof"),
                    proof: finding.proof.as_ref()?,
                })
            })
            .collect()
    }

    /// One `<file>: ok (…)` line per file checked, then the suspicions no investigation
    /// resolves yet and, in round 1, the gate items.
    pub fn summary(&self) -> String {
        let mut out = String::new();
        if let Some(problem) = &self.problem {
            let _ = writeln!(
                out,
                "problem.json: ok ({} criteria, blocks: {})",
                problem.criteria.len(),
                problem.blocks
            );
        }
        for (file, review) in &self.reviews {
            let _ = writeln!(out, "{file}: ok ({})", counts(review));
        }
        for shard in &self.investigations {
            let _ = writeln!(out, "{}: ok ({} items)", shard.file, shard.items.len());
        }
        if let Some(verified) = &self.verified {
            let _ = writeln!(
                out,
                "verified.json: ok ({} kept, {} dropped)",
                verified.findings.len(),
                verified.dropped.len()
            );
        }
        let open = investigations::open(&self.reviews, &self.investigations);
        if !open.is_empty() {
            out.push_str("open suspicions:\n");
        }
        for (id, doubt) in open {
            let _ = writeln!(
                out,
                "  {id} {} — {} | open: {}",
                doubt.site,
                clip(doubt.claim.as_str()),
                clip(doubt.open_question.as_str())
            );
        }
        let gate = self.gate_items();
        if !gate.is_empty() {
            let _ = writeln!(out, "gate items: {}", gate.join(", "));
        }
        out
    }

    /// `C<k> <verdict>` per criterion not met or partly met, then `S<k>` per scope creep;
    /// a fix round has none, round 1 accounted them.
    fn gate_items(&self) -> Vec<String> {
        let Some(problem) = self
            .problem
            .as_ref()
            .filter(|_| self.state.round == Round::First)
        else {
            return Vec::new();
        };
        let criteria = problem
            .criteria
            .iter()
            .filter(|c| {
                matches!(
                    c.verdict,
                    CriterionVerdict::NotMet | CriterionVerdict::Partly
                )
            })
            .map(|c| format!("{} {}", c.id, c.verdict.as_str()));
        let creep = problem.scope_creep.iter().map(|creep| creep.id.to_string());
        criteria.chain(creep).collect()
    }
}

/// `<lens>: <c> contracts, <u> units, <f> findings, <s> suspicions; probes <r> ran / <b> by
/// reading / <x> not run`, so a shallow review shows at a glance.
fn counts(review: &Review) -> String {
    let walked: Vec<_> = review
        .ledger
        .iter()
        .filter_map(LedgerEntry::walked)
        .collect();
    let probes: Vec<&Probe> = walked
        .iter()
        .filter_map(|entry| match &entry.subject {
            Subject::Unit(_, _, probe) => Some(probe),
            Subject::Contract(_) => None,
        })
        .collect();
    let count = |keep: fn(&Probe) -> bool| probes.iter().filter(|probe| keep(probe)).count();
    format!(
        "{}: {} contracts, {} units, {} findings, {} suspicions; probes {} ran / {} by reading / {} not run",
        review.lens.as_ref().map_or("no lens", |lens| lens.as_str()),
        walked
            .iter()
            .filter(|entry| matches!(entry.subject, Subject::Contract(_)))
            .count(),
        probes.len(),
        review.findings.len(),
        walked
            .iter()
            .filter(|entry| matches!(entry.verdict, Verdict::Suspect(_)))
            .count(),
        count(|probe| matches!(probe, Probe::Ran { .. })),
        count(|probe| matches!(probe, Probe::SettledByReading { .. })),
        count(|probe| matches!(probe, Probe::NotRun { .. })),
    )
}

/// `text` on one line, cut to `CLIP` characters.
fn clip(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= CLIP {
        line
    } else {
        line.chars().take(CLIP - 1).chain(['…']).collect()
    }
}

/// Checks every file; a review's `Role` decides whether it owes coverage of the change.
pub fn check(
    dir: &ReviewDir,
    rules: &BTreeSet<String>,
    specialists: &[Specialist],
    change: &Change,
    head: &HeadFiles,
    proofs: &ProofObjects,
) -> Vec<Diagnostic> {
    let (dispatched, mut errors) = specialists::dispatched(
        specialists,
        dir.state.specialists.as_ref(),
        !dir.reviews.is_empty(),
    );
    let dispatched: BTreeSet<&str> = dispatched
        .iter()
        .map(|specialist| specialist.name.as_str())
        .collect();
    if let Some(problem) = &dir.problem {
        errors.extend(problem::check(
            "problem.json",
            problem,
            dir.state.round,
            head,
        ));
    }
    if dir.state.depth.is_none() && needs_depth(dir) {
        errors.push(Diagnostic::new(
            "state.json: depth",
            "missing; record the review depth before dispatching reviewers: `\"depth\": {\"level\": \"light\" | \"focused\" | \"full\", \"why\": \"<one line>\"}`",
        ));
    }
    for (file, review) in &dir.reviews {
        let stem = file
            .strip_prefix("reviews/")
            .and_then(|name| name.strip_suffix(".json"))
            .unwrap_or(file);
        let owes_coverage = Role::of(review, &dispatched) == Role::Lens;
        errors.extend(review::check(
            file,
            stem,
            review,
            owes_coverage,
            rules,
            change,
            head,
        ));
    }
    errors.extend(shared_numbers(dir));
    errors.extend(
        dir.proofs()
            .iter()
            .filter_map(|cited| proof::check(cited, proofs)),
    );
    // Until an investigator writes its file, suspicions are open; `complete` demands them
    // resolved once the verifier ran.
    if !dir.investigations.is_empty() {
        errors.extend(investigations::check(
            &dir.investigations,
            &dir.reviews,
            rules,
            head,
        ));
    }
    if let Some(verified) = &dir.verified {
        errors.extend(complete(dir, &dispatched));
        let expected = verified::expected(
            &dir.reviews,
            &dir.investigations,
            dir.problem.as_ref(),
            dir.state.round,
        );
        errors.extend(verified::check(
            verified,
            &expected,
            dir.state.round,
            rules,
            head,
        ));
    }
    errors
}

/// What a review is, from its `lens`; classified once, here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Lens,
    Specialist,
    Adversary,
}

impl Role {
    fn of(review: &Review, dispatched: &BTreeSet<&str>) -> Self {
        match review.lens.as_ref().map(Text::as_str) {
            Some(specialists::ADVERSARY) => Self::Adversary,
            Some(lens) if dispatched.contains(lens) => Self::Specialist,
            _ => Self::Lens,
        }
    }
}

/// Reviewers or investigators ran, or the verifier did without a blocking gate stopping
/// the review first: the coordinator chose a depth before any of them.
fn needs_depth(dir: &ReviewDir) -> bool {
    !dir.reviews.is_empty()
        || !dir.investigations.is_empty()
        || (dir.verified.is_some() && !gate_blocks(dir))
}

/// The gate may stop a review only in round 1: a fix round neither reruns it nor
/// recomputes `blocks`, so a stale `blocks: true` must not excuse missing reviews.
fn gate_blocks(dir: &ReviewDir) -> bool {
    dir.state.round == Round::First && dir.problem.as_ref().is_some_and(|problem| problem.blocks)
}

/// `n` keys each subagent's files and workspace, so no two files share one.
fn shared_numbers(dir: &ReviewDir) -> Vec<Diagnostic> {
    let numbered = dir
        .reviews
        .iter()
        .map(|(file, review)| (review.reviewer, file))
        .chain(
            dir.investigations
                .iter()
                .map(|shard| (shard.n, &shard.file)),
        );
    let mut first: BTreeMap<NonZeroU32, &String> = BTreeMap::new();
    let mut errors = Vec::new();
    for (n, file) in numbered {
        if let Some(earlier) = first.get(&n) {
            errors.push(Diagnostic::new(
                file,
                format!("number {n} is also {earlier}; every subagent takes its own n"),
            ));
        } else {
            first.insert(n, file);
        }
    }
    errors
}

/// What the verifier needs before it runs (unless a blocking gate stopped the review before
/// any reviewer ran): the depth's lens reviewers, a file per dispatched specialist and, when
/// there are suspicions, their investigations.
fn complete(dir: &ReviewDir, dispatched: &BTreeSet<&str>) -> Vec<Diagnostic> {
    if gate_blocks(dir) && dir.reviews.is_empty() {
        return Vec::new();
    }
    let mut errors = Vec::new();
    let lenses: BTreeSet<&str> = dir
        .reviews
        .iter()
        .filter_map(|(_, review)| review.lens.as_ref().map(Text::as_str))
        .collect();
    if let Some(depth) = &dir.state.depth {
        let needed = depth.level.lens_reviewers();
        let found = dir
            .reviews
            .iter()
            .filter(|(_, review)| Role::of(review, dispatched) == Role::Lens)
            .count();
        if u32::try_from(found).unwrap_or(u32::MAX) < needed {
            errors.push(Diagnostic::new(
                "reviews",
                format!(
                    "depth {} needs {needed} lens reviewer files, found {found} (a lens reviewer is any review whose lens is neither a dispatched specialist nor adversary)",
                    depth.level.as_str()
                ),
            ));
        }
    }
    errors.extend(
        dispatched
            .iter()
            .filter(|name| !lenses.contains(*name))
            .map(|name| {
                Diagnostic::new(
                    "reviews",
                    format!(
                        "no review has lens `{name}`, a specialist state.json records as dispatched"
                    ),
                )
            }),
    );
    let suspicions: Vec<String> = investigations::raised(&dir.reviews)
        .keys()
        .map(ToString::to_string)
        .collect();
    if dir.investigations.is_empty() && !suspicions.is_empty() {
        errors.push(Diagnostic::new(
            investigations::DIR,
            format!(
                "missing; reviews hold suspicions ({}) that investigators must resolve in {}/<n>.json (n: a number no other file uses)",
                suspicions.join(", "),
                investigations::DIR,
            ),
        ));
    }
    errors
}
