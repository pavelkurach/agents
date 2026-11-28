//! `reviews/<n>.json`: one reviewer's impact ledger and findings.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use serde::Deserialize;

use crate::diff::{Change, HeadFiles};
use crate::model::{
    Diagnostic, FindingId, RepoPath, Severity, Site, Sites, SuspicionId, Text, repeats,
};
use crate::proof::Proof;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub id: FindingId,
    pub title: Text,
    pub severity: Severity,
    pub sites: Sites,
    pub quote: String,
    pub breaks: Text,
    pub fix: Text,
    pub cause: Text,
    pub rule: Option<String>,
    pub proof: Option<Proof>,
}

const FLOOR: [&str; 9] = [
    "size",
    "boundaries",
    "absence",
    "shape",
    "variants",
    "state",
    "failure",
    "concurrency",
    "vs_base",
];

/// A unit's edge-case matrix: every floor dimension answered, plus any the reviewer added.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "BTreeMap<String, Text>")]
pub struct Cases(BTreeMap<String, Text>);

impl TryFrom<BTreeMap<String, Text>> for Cases {
    type Error = String;
    fn try_from(cases: BTreeMap<String, Text>) -> Result<Self, String> {
        let missing: Vec<&str> = FLOOR
            .into_iter()
            .filter(|dimension| !cases.contains_key(*dimension))
            .collect();
        if missing.is_empty() {
            Ok(Self(cases))
        } else {
            Err(format!(
                "cases missing floor dimensions: {} \u{2014} answer each with the case walked and its outcome, or n/a and why",
                missing.join(", ")
            ))
        }
    }
}

/// What a reviewer could not prove: all four parts tell the investigator what to settle.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Suspicion {
    pub id: SuspicionId,
    pub claim: Text,
    pub evidence: Text,
    pub open_question: Text,
    pub tried: Text,
}

/// What the reviewer ran against a unit's riskiest cells, why it could not run them here,
/// or why reading alone settles them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "RawProbe")]
pub enum Probe {
    Ran { cmd: Text, output: Text },
    NotRun { why: Text },
    SettledByReading { why: Text },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProbe {
    cmd: Option<Text>,
    output: Option<Text>,
    why_not_run: Option<Text>,
    settled_by_reading: Option<Text>,
}

impl TryFrom<RawProbe> for Probe {
    type Error = String;
    fn try_from(raw: RawProbe) -> Result<Self, String> {
        match (raw.cmd, raw.output, raw.why_not_run, raw.settled_by_reading) {
            (Some(cmd), Some(output), None, None) => Ok(Self::Ran { cmd, output }),
            (None, None, Some(why), None) => Ok(Self::NotRun { why }),
            (None, None, None, Some(why)) => Ok(Self::SettledByReading { why }),
            _ => Err(
                "probe is one of {\"cmd\", \"output\"} (what ran and what it printed), {\"why_not_run\"} or {\"settled_by_reading\"}"
                    .to_owned(),
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subject {
    Contract(Text),
    Unit(Text, Cases, Probe),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Fine,
    Finding(FindingId),
    Suspect(Suspicion),
}

/// A contract or unit the reviewer walked at a site, and what it found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Walked {
    pub subject: Subject,
    pub site: Site,
    pub verdict: Verdict,
}

/// One ledger line: something walked at a site, or a changed file the reviewer declares
/// free of logic, which then needs no unit.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "RawEntry")]
pub enum LedgerEntry {
    Walked(Walked),
    NoLogic { file: RepoPath, why: Text },
}

impl LedgerEntry {
    pub const fn walked(&self) -> Option<&Walked> {
        match self {
            Self::Walked(walked) => Some(walked),
            Self::NoLogic { .. } => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Contract,
    Unit,
    NoLogic,
}

#[derive(Debug, Clone, Copy)]
enum WalkedKind {
    Contract,
    Unit,
}

impl WalkedKind {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Contract => "contract",
            Self::Unit => "unit",
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum RawVerdict {
    Fine,
    Finding,
    Suspect,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEntry {
    kind: Kind,
    subject: Option<Text>,
    site: Option<Site>,
    verdict: Option<RawVerdict>,
    finding: Option<FindingId>,
    cases: Option<Cases>,
    probe: Option<Probe>,
    suspicion: Option<Suspicion>,
    file: Option<RepoPath>,
    why: Option<Text>,
}

impl TryFrom<RawEntry> for LedgerEntry {
    type Error = String;
    fn try_from(raw: RawEntry) -> Result<Self, String> {
        match raw.kind {
            Kind::NoLogic => no_logic(raw),
            Kind::Contract => walked(WalkedKind::Contract, raw).map(Self::Walked),
            Kind::Unit => walked(WalkedKind::Unit, raw).map(Self::Walked),
        }
    }
}

fn no_logic(raw: RawEntry) -> Result<LedgerEntry, String> {
    let walked_fields: Vec<&str> = [
        ("subject", raw.subject.is_some()),
        ("site", raw.site.is_some()),
        ("verdict", raw.verdict.is_some()),
        ("finding", raw.finding.is_some()),
        ("cases", raw.cases.is_some()),
        ("probe", raw.probe.is_some()),
        ("suspicion", raw.suspicion.is_some()),
    ]
    .into_iter()
    .filter_map(|(field, present)| present.then_some(field))
    .collect();
    if !walked_fields.is_empty() {
        return Err(format!(
            "a no_logic entry takes only file and why; drop {}",
            walked_fields.join(", ")
        ));
    }
    match (raw.file, raw.why) {
        (Some(file), Some(why)) => Ok(LedgerEntry::NoLogic { file, why }),
        _ => Err(
            "a no_logic entry needs file (a changed file's repo-relative path) and why (what makes it free of logic)"
                .to_owned(),
        ),
    }
}

fn walked(kind: WalkedKind, raw: RawEntry) -> Result<Walked, String> {
    if raw.file.is_some() || raw.why.is_some() {
        return Err("file and why are only valid on a no_logic entry".to_owned());
    }
    let (subject, site, verdict) = match (raw.subject, raw.site, raw.verdict) {
        (Some(subject), Some(site), Some(verdict)) => (subject, site, verdict),
        (subject, site, verdict) => {
            let missing: Vec<&str> = [
                ("subject", subject.is_none()),
                ("site", site.is_none()),
                ("verdict", verdict.is_none()),
            ]
            .into_iter()
            .filter_map(|(field, absent)| absent.then_some(field))
            .collect();
            return Err(format!(
                "a {} entry needs {}",
                kind.as_str(),
                missing.join(", ")
            ));
        }
    };
    let subject = match (kind, raw.cases, raw.probe) {
        (WalkedKind::Contract, None, None) => Subject::Contract(subject),
        (WalkedKind::Unit, Some(_), Some(Probe::NotRun { .. }))
            if matches!(verdict, RawVerdict::Fine) =>
        {
            return Err(
                "verdict `fine` needs a probe that ran; with probe.why_not_run the verdict is `suspect`"
                    .to_owned(),
            );
        }
        (WalkedKind::Unit, Some(_), Some(Probe::SettledByReading { .. }))
            if matches!(verdict, RawVerdict::Suspect) =>
        {
            return Err(
                "verdict `suspect` with probe.settled_by_reading: a doubt reading did not settle needs a probe that ran ({\"cmd\", \"output\"}) or {\"why_not_run\"}"
                    .to_owned(),
            );
        }
        (WalkedKind::Unit, Some(cases), Some(probe)) => Subject::Unit(subject, cases, probe),
        (WalkedKind::Unit, None, _) => return Err("a unit entry needs cases".to_owned()),
        (WalkedKind::Unit, Some(_), None) => {
            return Err(
                "a unit entry needs probe: {\"cmd\", \"output\"} of what ran, {\"why_not_run\"}, or {\"settled_by_reading\"}"
                    .to_owned(),
            );
        }
        (WalkedKind::Contract, Some(_), _) => {
            return Err("cases is only valid on a unit entry".to_owned());
        }
        (WalkedKind::Contract, None, Some(_)) => {
            return Err("probe is only valid on a unit entry".to_owned());
        }
    };
    let verdict = match (verdict, raw.finding, raw.suspicion) {
        (RawVerdict::Fine, None, None) => Verdict::Fine,
        (RawVerdict::Finding, Some(id), None) => Verdict::Finding(id),
        (RawVerdict::Suspect, None, Some(suspicion)) => Verdict::Suspect(suspicion),
        (RawVerdict::Finding, None, _) => {
            return Err("verdict `finding` needs the finding id it produced".to_owned());
        }
        (RawVerdict::Suspect, _, None) => {
            return Err("verdict `suspect` needs the suspicion it raised".to_owned());
        }
        (RawVerdict::Fine | RawVerdict::Suspect, Some(id), _) => {
            return Err(format!(
                "finding {id} is only valid with verdict `finding`; set it to null"
            ));
        }
        (RawVerdict::Fine | RawVerdict::Finding, _, Some(_)) => {
            return Err("suspicion is only valid with verdict `suspect`".to_owned());
        }
    };
    Ok(Walked {
        subject,
        site,
        verdict,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub reviewer: NonZeroU32,
    pub lens: Option<Text>,
    pub ledger: Vec<LedgerEntry>,
    pub findings: Vec<Finding>,
}

impl Review {
    /// Every suspicion this reviewer raised, with the site it was raised at.
    pub fn suspicions(&self) -> impl Iterator<Item = (&Site, &Suspicion)> {
        self.ledger
            .iter()
            .filter_map(LedgerEntry::walked)
            .filter_map(|entry| match &entry.verdict {
                Verdict::Suspect(suspicion) => Some((&entry.site, suspicion)),
                Verdict::Fine | Verdict::Finding(_) => None,
            })
    }

    pub fn cited_paths(&self) -> impl Iterator<Item = &RepoPath> {
        let finding_sites = self.findings.iter().flat_map(|finding| finding.sites.all());
        let ledger_sites = self
            .ledger
            .iter()
            .filter_map(LedgerEntry::walked)
            .map(|entry| &entry.site);
        finding_sites.chain(ledger_sites).map(|site| &site.path)
    }
}

/// Sites that resolve at head, a quote near the first one, and a rule that exists.
pub fn check_finding(
    at: &str,
    sites: &Sites,
    quote: &str,
    rule: Option<&str>,
    rules: &BTreeSet<String>,
    head: &HeadFiles,
) -> Vec<Diagnostic> {
    let unresolved = sites.all().enumerate().filter_map(|(index, site)| {
        let message = head.resolve(site).err()?;
        Some(Diagnostic::new(format!("{at}.sites[{index}]"), message))
    });
    let misquoted = head
        .quote_near(sites.first(), quote)
        .err()
        .map(|message| Diagnostic::new(at, message));
    let unknown_rule = rule.filter(|rule| !rules.contains(*rule)).map(|rule| {
        Diagnostic::new(
            at,
            format!("rule {rule} does not exist; cite an id from `revy-review rules`"),
        )
    });
    unresolved.chain(misquoted).chain(unknown_rule).collect()
}

/// Everything one review file must satisfy beyond its schema.
pub fn check(
    file: &str,
    stem: &str,
    review: &Review,
    owes_coverage: bool,
    rules: &BTreeSet<String>,
    change: &Change,
    head: &HeadFiles,
) -> Vec<Diagnostic> {
    let n = review.reviewer;
    let mut errors = Vec::new();
    if stem != n.to_string() {
        errors.push(Diagnostic::new(
            format!("{file}: reviewer"),
            format!("reviewer {n} does not match the file name {stem}.json; reviewer n writes reviews/<n>.json"),
        ));
    }
    for (index, finding) in review.findings.iter().enumerate() {
        let at = format!("{file}: findings[{index}]");
        if finding.id.reviewer != n {
            errors.push(Diagnostic::new(
                &at,
                format!(
                    "id {} does not belong to reviewer {n}; use {n}.<k>",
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
    for (index, first) in repeats(&review.findings, |finding| finding.id) {
        errors.push(Diagnostic::new(
            format!("{file}: findings[{index}]"),
            format!("id is already used by findings[{first}]"),
        ));
    }
    let ids: BTreeSet<FindingId> = review.findings.iter().map(|finding| finding.id).collect();
    let mut raised: BTreeMap<SuspicionId, usize> = BTreeMap::new();
    for (index, entry) in review.ledger.iter().enumerate() {
        let LedgerEntry::Walked(entry) = entry else {
            continue;
        };
        let at = format!("{file}: ledger[{index}]");
        let mut error = |message: String| errors.push(Diagnostic::new(&at, message));
        if let Err(message) = head.resolve(&entry.site) {
            error(message);
        }
        match &entry.verdict {
            Verdict::Finding(id) if !ids.contains(id) => {
                error(format!(
                    "verdict `finding` names {id}, which is not a finding in this file"
                ));
            }
            Verdict::Suspect(Suspicion { id, .. }) => {
                if id.reviewer != n {
                    error(format!(
                        "suspicion id {id} does not belong to reviewer {n}; use {n}.s<k>"
                    ));
                }
                if let Some(first) = raised.insert(*id, index) {
                    error(format!(
                        "suspicion id {id} is already used by ledger[{first}]"
                    ));
                }
            }
            Verdict::Fine | Verdict::Finding(_) => {}
        }
    }
    if owes_coverage {
        errors.extend(coverage(file, &review.ledger, change));
    }
    errors
}

/// A lens reviewer walks a unit in, or records `no_logic` for, every changed file.
fn coverage(file: &str, ledger: &[LedgerEntry], change: &Change) -> Vec<Diagnostic> {
    let covered: BTreeSet<&RepoPath> = ledger
        .iter()
        .filter_map(|entry| match entry {
            LedgerEntry::Walked(Walked {
                subject: Subject::Unit(..),
                site,
                ..
            }) => Some(&site.path),
            LedgerEntry::Walked(_) => None,
            LedgerEntry::NoLogic { file, .. } => Some(file),
        })
        .collect();
    change
        .files()
        .filter(|path| !covered.contains(path))
        .map(|path| {
            Diagnostic::new(
                format!("{file}: ledger"),
                format!(
                    "changed file {path} has no unit entry: walk its logic as a `unit` entry sited in it, or, when it has none, record one {{\"kind\": \"no_logic\", \"file\": \"{path}\", \"why\": \"…\"}}"
                ),
            )
        })
        .collect()
}
