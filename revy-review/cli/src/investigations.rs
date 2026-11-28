//! `investigations/<n>.json`: investigator n's resolution of the suspicions it was given,
//! and of the doubts it raised itself; together the files resolve every reviewer suspicion
//! exactly once.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use serde::Deserialize;

use crate::diff::HeadFiles;
use crate::model::{Diagnostic, FindingId, Site, SuspicionId, Text, repeats};
use crate::review::{Finding, Review, check_finding};

pub const DIR: &str = "investigations";

/// The investigator number a file stem names.
pub fn number(stem: &str) -> Result<NonZeroU32, String> {
    stem.parse()
        .map_err(|_| format!("not an investigator number; investigator n writes {DIR}/<n>.json"))
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Outcome {
    Confirmed,
    Refuted,
    Unresolved,
}

/// How a suspicion ended; each variant carries exactly what it needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    /// The defect, as a finding the verifier accounts for like a reviewer's.
    Confirmed(Box<Finding>),
    Refuted,
    /// How a human settles it quickly.
    Unresolved(Text),
}

/// A doubt the investigator raised itself, with what a reviewer's suspicion carries.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raised {
    pub site: Site,
    pub claim: Text,
    pub evidence: Text,
    pub open_question: Text,
    pub tried: Text,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawItem {
    suspicion: SuspicionId,
    outcome: Outcome,
    reason: Text,
    evidence: Text,
    finding: Option<Finding>,
    check: Option<Text>,
    raised: Option<Raised>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "RawItem")]
pub struct Item {
    pub suspicion: SuspicionId,
    pub reason: Text,
    pub evidence: Text,
    pub resolution: Resolution,
    /// Present only on the investigator's own doubts.
    pub raised: Option<Raised>,
}

impl TryFrom<RawItem> for Item {
    type Error = String;
    fn try_from(raw: RawItem) -> Result<Self, String> {
        let id = raw.suspicion;
        let resolution = match (raw.outcome, raw.finding, raw.check) {
            (Outcome::Confirmed, Some(finding), None) => Resolution::Confirmed(Box::new(finding)),
            (Outcome::Refuted, None, None) => Resolution::Refuted,
            (Outcome::Unresolved, None, Some(check)) => Resolution::Unresolved(check),
            (Outcome::Confirmed, None, _) => {
                return Err(format!(
                    "{id}: outcome `confirmed` needs the finding, with an id of this file (<n>.<k>)"
                ));
            }
            (Outcome::Unresolved, None, None) => {
                return Err(format!(
                    "{id}: outcome `unresolved` needs a check a human can run quickly"
                ));
            }
            _ => {
                return Err(format!(
                    "{id}: finding is only valid with `confirmed` and check only with `unresolved`; set the other to null"
                ));
            }
        };
        Ok(Self {
            suspicion: id,
            reason: raw.reason,
            evidence: raw.evidence,
            resolution,
            raised: raw.raised,
        })
    }
}

impl Item {
    pub const fn finding(&self) -> Option<&Finding> {
        match &self.resolution {
            Resolution::Confirmed(finding) => Some(finding),
            Resolution::Refuted | Resolution::Unresolved(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Investigations {
    pub items: Vec<Item>,
}

/// One investigator's file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shard {
    pub file: String,
    pub n: NonZeroU32,
    pub items: Vec<Item>,
}

impl Shard {
    /// `(items[index] location, finding)` of every finding this investigator confirmed.
    pub fn findings(&self) -> impl Iterator<Item = (String, &Finding)> {
        self.items.iter().enumerate().filter_map(|(index, item)| {
            Some((
                format!("{}: items[{index}].finding", self.file),
                item.finding()?,
            ))
        })
    }
}

/// A suspicion as whoever raised it saw it.
#[derive(Debug, Clone, Copy)]
pub struct Doubt<'a> {
    pub site: &'a Site,
    pub claim: &'a Text,
    pub open_question: &'a Text,
}

/// Every suspicion the reviewers raised, in id order.
pub fn raised(reviews: &[(String, Review)]) -> BTreeMap<SuspicionId, Doubt<'_>> {
    reviews
        .iter()
        .flat_map(|(_, review)| review.suspicions())
        .map(|(site, suspicion)| {
            (
                suspicion.id,
                Doubt {
                    site,
                    claim: &suspicion.claim,
                    open_question: &suspicion.open_question,
                },
            )
        })
        .collect()
}

/// The reviewer suspicions no investigation item resolves yet, in id order.
pub fn open<'a>(
    reviews: &'a [(String, Review)],
    shards: &[Shard],
) -> Vec<(SuspicionId, Doubt<'a>)> {
    let resolved: BTreeSet<SuspicionId> = shards
        .iter()
        .flat_map(|shard| &shard.items)
        .map(|item| item.suspicion)
        .collect();
    raised(reviews)
        .into_iter()
        .filter(|(id, _)| !resolved.contains(id))
        .collect()
}

/// Across all files: each reviewer suspicion resolved exactly once, an investigator's own
/// doubts under ids of its file, and every confirmed finding checked like a reviewer's.
pub fn check(
    shards: &[Shard],
    reviews: &[(String, Review)],
    rules: &BTreeSet<String>,
    head: &HeadFiles,
) -> Vec<Diagnostic> {
    let reviewers = raised(reviews);
    let mut errors = Vec::new();
    let mut resolved: BTreeMap<SuspicionId, String> = BTreeMap::new();
    for shard in shards {
        let n = shard.n;
        for (index, item) in shard.items.iter().enumerate() {
            let at = format!("{}: items[{index}]", shard.file);
            let id = item.suspicion;
            if item.raised.is_some() && id.reviewer != n {
                errors.push(Diagnostic::new(
                    &at,
                    format!("a suspicion raised here takes an id of this file: {n}.s<k>"),
                ));
            } else if item.raised.is_none() && !reviewers.contains_key(&id) {
                errors.push(Diagnostic::new(
                    &at,
                    format!("{id} is not a suspicion in any reviews/*.json"),
                ));
            }
            if let Some(first) = resolved.get(&id) {
                errors.push(Diagnostic::new(
                    &at,
                    format!("suspicion {id} is already resolved by {first}"),
                ));
            } else {
                resolved.insert(id, at.clone());
            }
            if let Some(finding) = item.finding() {
                let at = format!("{at}.finding");
                if finding.id.reviewer != n {
                    errors.push(Diagnostic::new(
                        &at,
                        format!(
                            "id {} does not belong to investigator {n}; use {n}.<k>",
                            finding.id
                        ),
                    ));
                }
                errors.extend(check_finding(
                    &at,
                    &finding.sites,
                    &finding.quote,
                    finding.rule.as_deref(),
                    rules,
                    head,
                ));
            }
        }
        let confirmed: Vec<(String, FindingId)> = shard
            .findings()
            .map(|(at, finding)| (at, finding.id))
            .collect();
        for (index, first) in repeats(&confirmed, |(_, id)| *id) {
            if let (Some((at, id)), Some((first, _))) = (confirmed.get(index), confirmed.get(first))
            {
                errors.push(Diagnostic::new(
                    at,
                    format!("id {id} is already used by {first}"),
                ));
            }
        }
    }
    errors.extend(reviewers.keys().filter(|id| !resolved.contains_key(id)).map(|id| {
        Diagnostic::new(
            DIR,
            format!("suspicion {id} has no item in any {DIR}/<n>.json; every suspicion is resolved exactly once"),
        )
    }));
    errors
}

/// A suspicion the investigator could not settle, ready to show the owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unresolved {
    pub claim: Text,
    pub site: Site,
    pub evidence: Text,
    pub open_question: Text,
    pub check: Text,
}

/// Unresolved suspicions in id order, reviewers' and investigators' own alike.
pub fn unresolved(reviews: &[(String, Review)], shards: &[Shard]) -> Vec<Unresolved> {
    let reviewers = raised(reviews);
    let mut open: Vec<(SuspicionId, Unresolved)> = shards
        .iter()
        .flat_map(|shard| &shard.items)
        .filter_map(|item| {
            let Resolution::Unresolved(check) = &item.resolution else {
                return None;
            };
            let doubt = item.raised.as_ref().map_or_else(
                || reviewers.get(&item.suspicion).copied(),
                |raised| {
                    Some(Doubt {
                        site: &raised.site,
                        claim: &raised.claim,
                        open_question: &raised.open_question,
                    })
                },
            )?;
            Some((
                item.suspicion,
                Unresolved {
                    claim: doubt.claim.clone(),
                    site: doubt.site.clone(),
                    evidence: item.evidence.clone(),
                    open_question: doubt.open_question.clone(),
                    check: check.clone(),
                },
            ))
        })
        .collect();
    open.sort_by_key(|(id, _)| *id);
    open.into_iter().map(|(_, unresolved)| unresolved).collect()
}
