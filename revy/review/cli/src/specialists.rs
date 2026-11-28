//! Specialists: `reviewers/<name>.md` in the skill and in `~/.revy-review/`.
//!
//! A file may start with header lines, in any order: `rules: <folder>, …`, the rule folders
//! whose rules the specialist receives (without it, none), and `dispatch: always | when
//! relevant` (without it, always). The rest is its prompt, read on top of `reviewer.md`. The
//! file stem is its name. An owner file of a built-in's name extends it: its topics are added,
//! its prompt follows, its `dispatch:` overrides; header lines alone make a valid extension.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;

use crate::model::{Decision, Diagnostic};

/// Whether every review runs the specialist, or the coordinator decides per review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dispatch {
    Always,
    WhenRelevant,
}

impl Dispatch {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::WhenRelevant => "when relevant",
        }
    }
}

/// One specialist file as written: only what it states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    pub name: String,
    pub path: PathBuf,
    pub rule_folders: Option<BTreeSet<String>>,
    pub dispatch: Option<Dispatch>,
    /// Empty when the file has header lines only.
    pub prompt: String,
}

/// A specialist: its built-in file, extended by the owner's file of the same name if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Specialist {
    pub name: String,
    /// Built-in file first, then the owner's; the first is the one the owner's extends.
    pub paths: Vec<PathBuf>,
    /// The rule folders (topics) whose rules it receives; empty: no rules.
    pub rule_folders: BTreeSet<String>,
    pub dispatch: Dispatch,
    /// Never blank.
    pub prompt: String,
}

impl Specialist {
    /// `<built-in file> + <owner file>`, or the one file there is.
    fn files(&self) -> String {
        self.paths
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join(" + ")
    }
}

fn parse_rules(name: &str, value: &str) -> Result<BTreeSet<String>, String> {
    let folders: BTreeSet<String> = value
        .split(',')
        .map(str::trim)
        .filter(|folder| !folder.is_empty())
        .map(str::to_owned)
        .collect();
    if folders.is_empty() {
        return Err(format!(
            "specialist {name}: `rules:` names no rule folder; list the folders it receives, or drop the line for none"
        ));
    }
    Ok(folders)
}

fn parse_dispatch(name: &str, value: &str) -> Result<Dispatch, String> {
    [Dispatch::Always, Dispatch::WhenRelevant]
        .into_iter()
        .find(|dispatch| dispatch.as_str() == value.trim())
        .ok_or_else(|| {
            format!(
                "specialist {name}: `dispatch: {}` is not `always` or `when relevant`",
                value.trim()
            )
        })
}

/// The lens of the adversarial reviewer, which is no specialist.
pub const ADVERSARY: &str = "adversary";

pub fn parse(name: &str, path: PathBuf, text: &str) -> Result<Parsed, String> {
    if name == ADVERSARY {
        return Err(format!(
            "specialist name `{ADVERSARY}` is reserved for the adversarial reviewer; rename the file"
        ));
    }
    let mut lines = text.lines().peekable();
    let mut rule_folders = None;
    let mut dispatch = None;
    loop {
        while lines.next_if(|line| line.trim().is_empty()).is_some() {}
        let Some(line) =
            lines.next_if(|line| line.starts_with("rules:") || line.starts_with("dispatch:"))
        else {
            break;
        };
        let (key, value) = line.split_once(':').unwrap_or((line, ""));
        let duplicate = match key {
            "rules" => rule_folders.replace(parse_rules(name, value)?).is_some(),
            _ => dispatch.replace(parse_dispatch(name, value)?).is_some(),
        };
        if duplicate {
            return Err(format!(
                "specialist {name}: `{key}:` appears twice; keep one"
            ));
        }
    }
    Ok(Parsed {
        name: name.to_owned(),
        path,
        rule_folders,
        dispatch,
        prompt: lines.collect::<Vec<_>>().join("\n").trim().to_owned(),
    })
}

/// Files of one name, built-in first, become one specialist.
///
/// Owner `rules:` topics are added, the owner prompt follows the built-in's, owner
/// `dispatch:` overrides. Names keep the order of their first file; a name whose files carry
/// no prompt at all is an error.
pub fn merge(files: Vec<Parsed>) -> (Vec<Specialist>, Vec<Diagnostic>) {
    let mut specialists: Vec<Specialist> = Vec::new();
    for file in files {
        if let Some(existing) = specialists.iter_mut().find(|s| s.name == file.name) {
            existing.paths.push(file.path);
            existing
                .rule_folders
                .extend(file.rule_folders.unwrap_or_default());
            existing.dispatch = file.dispatch.unwrap_or(existing.dispatch);
            if !file.prompt.is_empty() {
                if !existing.prompt.is_empty() {
                    existing.prompt.push_str("\n\n");
                }
                existing.prompt.push_str(&file.prompt);
            }
        } else {
            specialists.push(Specialist {
                name: file.name,
                paths: vec![file.path],
                rule_folders: file.rule_folders.unwrap_or_default(),
                dispatch: file.dispatch.unwrap_or(Dispatch::Always),
                prompt: file.prompt,
            });
        }
    }
    let (complete, bare): (Vec<_>, Vec<_>) = specialists
        .into_iter()
        .partition(|specialist| !specialist.prompt.is_empty());
    let errors = bare
        .iter()
        .filter_map(|specialist| {
            Some(Diagnostic::new(
                specialist.paths.first()?.display().to_string(),
                format!(
                    "specialist {} has no prompt; write what it reviews",
                    specialist.name
                ),
            ))
        })
        .collect();
    (complete, errors)
}

/// The specialists `state.json` records as dispatched, in load order, and its disagreements.
///
/// Errors: a decision for no loaded specialist, a specialist without one, a skipped
/// `dispatch: always` one. `reviewed`: some review file exists, so decisions must exist.
pub fn dispatched<'a>(
    specialists: &'a [Specialist],
    decisions: Option<&BTreeMap<String, Decision>>,
    reviewed: bool,
) -> (Vec<&'a Specialist>, Vec<Diagnostic>) {
    let Some(decisions) = decisions else {
        let errors = (reviewed && !specialists.is_empty())
            .then(|| {
                Diagnostic::new(
                    "state.json: specialists",
                    "missing; record a decision for every specialist `revy-review rules` lists before dispatching reviewers: `\"<name>\": \"dispatched\"` or `\"<name>\": {\"skipped\": \"<reason>\"}`",
                )
            })
            .into_iter()
            .collect();
        return (Vec::new(), errors);
    };
    let known: BTreeSet<&str> = specialists.iter().map(|s| s.name.as_str()).collect();
    let unknown = decisions
        .keys()
        .filter(|name| !known.contains(name.as_str()))
        .map(|name| {
            Diagnostic::new(
                format!("state.json: specialists.{name}"),
                "no such specialist; `revy-review rules` lists them",
            )
        });
    let undecided = specialists
        .iter()
        .filter(|specialist| !decisions.contains_key(&specialist.name))
        .map(|specialist| {
            Diagnostic::new(
                "state.json: specialists",
                format!(
                    "no decision for specialist {}; record it as dispatched or skipped",
                    specialist.name
                ),
            )
        });
    let skipped_always = specialists
        .iter()
        .filter(|specialist| specialist.dispatch == Dispatch::Always)
        .filter(|specialist| matches!(decisions.get(&specialist.name), Some(Decision::Skipped(_))))
        .map(|specialist| {
            Diagnostic::new(
                format!("state.json: specialists.{}", specialist.name),
                format!(
                    "skipped, but {} has `dispatch: always`; dispatch it",
                    specialist.files()
                ),
            )
        });
    let errors = unknown.chain(undecided).chain(skipped_always).collect();
    let chosen = specialists
        .iter()
        .filter(|specialist| matches!(decisions.get(&specialist.name), Some(Decision::Dispatched)))
        .collect();
    (chosen, errors)
}

/// A `rules:` folder no rules directory has, which would silently narrow the index to nothing.
pub fn unknown_rule_folders(files: &[Parsed], topics: &BTreeSet<&str>) -> Vec<Diagnostic> {
    files
        .iter()
        .flat_map(|file| {
            file.rule_folders
                .iter()
                .flatten()
                .filter(|folder| !topics.contains(folder.as_str()))
                .map(|folder| {
                    Diagnostic::new(
                        file.path.display().to_string(),
                        format!(
                            "specialist {} names rule folder `{folder}`, which no rules directory has",
                            file.name
                        ),
                    )
                })
        })
        .collect()
}

/// `Specialist: <name> (dispatch: <mode>) — <built-in file> + <owner file>` per specialist, with the rules index of
/// its `rules:` folders, from `index`, indented below (none without them).
pub fn index(specialists: &[Specialist], index: impl Fn(&BTreeSet<String>) -> String) -> String {
    let mut out = String::new();
    for specialist in specialists {
        let _ = writeln!(
            out,
            "Specialist: {} (dispatch: {}) — {}",
            specialist.name,
            specialist.dispatch.as_str(),
            specialist.files()
        );
        if !specialist.rule_folders.is_empty() {
            for line in index(&specialist.rule_folders).lines() {
                let _ = writeln!(out, "  {line}");
            }
        }
    }
    out
}
