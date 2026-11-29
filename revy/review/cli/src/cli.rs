//! Command shell: reads the review directory, the rules, the specialists and git,
//! calls the pure core, prints. Exit 0 = clean (warnings allowed), 1 = errors.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::check::{self, ReviewDir};
use crate::diff::Change;
use crate::git::{self, ShellError};
use crate::investigations::{self, Investigations, Shard};
use crate::model::{Depth, Diagnostic, State, parse_json};
use crate::proof;
use crate::report;
use crate::rules::{self, RuleSet};
use crate::specialists::{self, Parsed, Specialist};

/// What a command produced: output, warnings, and errors that fail it.
#[derive(Debug, Default)]
struct Outcome {
    stdout: String,
    warnings: Vec<Diagnostic>,
    errors: Vec<Diagnostic>,
}

impl Outcome {
    fn invalid(errors: Vec<Diagnostic>) -> Self {
        Self {
            errors,
            ..Self::default()
        }
    }
}

fn finish(result: Result<Outcome, ShellError>) -> ExitCode {
    match result {
        Ok(outcome) => {
            print!("{}", outcome.stdout);
            for warning in &outcome.warnings {
                eprintln!("{}: warning: {}", warning.at, warning.message);
            }
            for error in &outcome.errors {
                eprintln!("{error}");
            }
            if outcome.errors.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(1)
        }
    }
}

/// Validates every rule and specialist file and prints their index.
pub fn rules(dir: &Path) -> ExitCode {
    finish(run_rules(dir))
}

/// Validates every file in the review directory and the accounting across them.
pub fn check(dir: &Path) -> ExitCode {
    finish(checked(dir).map(|result| match result {
        Ok((review_dir, _)) => Outcome {
            stdout: review_dir.summary(),
            ..Outcome::default()
        },
        Err(errors) => Outcome::invalid(errors),
    }))
}

/// Renders report.md from a clean review directory, or reads back the owner's edits.
pub fn sync(dir: &Path) -> ExitCode {
    finish(run_sync(dir))
}

/// Prints the post-ready comments from report.md.
pub fn comments(dir: &Path) -> ExitCode {
    finish(run_comments(dir))
}

/// Creates the next fix round's review directory beside this round's, for the fix range
/// `<head>..<fixes>`, and prints its path.
pub fn next(dir: &Path, fixes: &str, depth: Depth) -> ExitCode {
    finish(run_next(dir, fixes, depth))
}

/// Unwraps a parse or check result, or returns the command's failing outcome.
macro_rules! valid {
    ($result:expr) => {
        match $result {
            Ok(value) => value,
            Err(errors) => return Ok(Outcome::invalid(errors)),
        }
    };
}

fn read_json<T: serde::de::DeserializeOwned>(
    dir: &Path,
    file: &str,
) -> Result<Option<Result<T, Diagnostic>>, ShellError> {
    let path = dir.join(file);
    if !path.is_file() {
        return Ok(None);
    }
    Ok(Some(parse_json(file, &git::read(&path)?)))
}

fn read_state(dir: &Path) -> Result<Result<State, Vec<Diagnostic>>, ShellError> {
    let parsed = read_json(dir, "state.json")?.ok_or_else(|| {
        ShellError::Usage(format!(
            "{} has no state.json; run from the review directory or pass it",
            dir.display()
        ))
    })?;
    Ok(parsed.map_err(|error| vec![error]))
}

/// The parsed document, or `None` with its error recorded.
fn keep<T>(errors: &mut Vec<Diagnostic>, parsed: Option<Result<T, Diagnostic>>) -> Option<T> {
    parsed?.map_err(|error| errors.push(error)).ok()
}

/// Every file of the review directory, parsed; the parse errors of all that fail.
fn load(dir: &Path) -> Result<Result<ReviewDir, Vec<Diagnostic>>, ShellError> {
    let mut errors = Vec::new();
    let state = read_state(dir)?
        .map_err(|mut found| errors.append(&mut found))
        .ok();
    let problem = keep(&mut errors, read_json(dir, "problem.json")?);
    let investigations = load_investigations(dir, &mut errors)?;
    let verified = keep(&mut errors, read_json(dir, "verified.json")?);
    let mut reviews = Vec::new();
    for path in git::files(&dir.join("reviews"), "json")? {
        let file = format!("reviews/{}", lossy(path.file_name()));
        if let Some(review) = keep(&mut errors, read_json(dir, &file)?) {
            reviews.push((file, review));
        }
    }
    Ok(match state {
        Some(state) if errors.is_empty() => Ok(ReviewDir {
            state,
            problem,
            reviews,
            investigations,
            verified,
        }),
        _ => Err(errors),
    })
}

/// `investigations/<n>.json`, in investigator-number order.
fn load_investigations(dir: &Path, errors: &mut Vec<Diagnostic>) -> Result<Vec<Shard>, ShellError> {
    let mut shards = Vec::new();
    for path in git::files(&dir.join(investigations::DIR), "json")? {
        let file = format!("{}/{}", investigations::DIR, lossy(path.file_name()));
        match investigations::number(&lossy(path.file_stem())) {
            Ok(n) => {
                let parsed: Option<Investigations> = keep(errors, read_json(dir, &file)?);
                if let Some(doc) = parsed {
                    shards.push(Shard {
                        file,
                        n,
                        items: doc.items,
                    });
                }
            }
            Err(message) => errors.push(Diagnostic::new(file, message)),
        }
    }
    shards.sort_by_key(|shard| shard.n);
    Ok(shards)
}

fn lossy(name: Option<&OsStr>) -> String {
    name.map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Where rules and specialists load from, in order: the skill, then the owner's
/// plug-in folder `~/.revy-review/` when it exists; each may hold `rules/` and `reviewers/`.
fn sources(state: &State) -> Vec<PathBuf> {
    let plugin = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join(".revy-review"))
        .filter(|dir| dir.is_dir());
    std::iter::once(state.skill.as_path().to_path_buf())
        .chain(plugin)
        .collect()
}

/// Every rules directory, in load order; the skill's must exist.
fn rule_dirs(state: &State) -> Result<Vec<PathBuf>, ShellError> {
    let skill = state.skill.as_path();
    if !skill.join("rules").is_dir() {
        return Err(ShellError::Usage(format!(
            "skill directory {} (state.json `skill`) has no rules/ folder",
            skill.display()
        )));
    }
    Ok(sources(state)
        .into_iter()
        .map(|source| source.join("rules"))
        .filter(|dir| dir.is_dir())
        .collect())
}

/// `(topic, id, path)` of every `<topic>/<id>.md` in a rules directory.
fn rule_files(dir: &Path) -> Result<Vec<(String, String, PathBuf)>, ShellError> {
    let mut found = Vec::new();
    for topic in git::subdirectories(dir)? {
        for file in git::files(&topic, "md")? {
            found.push((lossy(topic.file_name()), lossy(file.file_stem()), file));
        }
    }
    Ok(found)
}

/// Merged specialists, the files they come from, and the errors of the rest.
type LoadedSpecialists = (Vec<Specialist>, Vec<Parsed>, Vec<Diagnostic>);

/// Every specialist file that parses, in load order (file-name order within a source), the
/// specialists they merge into and the errors of files and names that define none.
fn specialists(state: &State) -> Result<LoadedSpecialists, ShellError> {
    let mut files = Vec::new();
    let mut errors = Vec::new();
    for source in sources(state) {
        // README.md documents the folder; it is not a specialist.
        for path in git::files(&source.join("reviewers"), "md")?
            .into_iter()
            .filter(|p| p.file_name() != Some("README.md".as_ref()))
        {
            let text = git::read(&path)?;
            match specialists::parse(&lossy(path.file_stem()), path.clone(), &text) {
                Ok(file) => files.push(file),
                Err(message) => errors.push(Diagnostic::new(path.display().to_string(), message)),
            }
        }
    }
    let (merged, merge_errors) = specialists::merge(files.clone());
    errors.extend(merge_errors);
    Ok((merged, files, errors))
}

/// The review directory, loaded and checked clean, with the change it reviews.
fn checked(dir: &Path) -> Result<Result<(ReviewDir, Change), Vec<Diagnostic>>, ShellError> {
    let review_dir = match load(dir)? {
        Ok(review_dir) => review_dir,
        Err(errors) => return Ok(Err(errors)),
    };
    let state = &review_dir.state;
    let repo = state.repo.as_path();
    let mut rules = BTreeSet::new();
    for rules_dir in rule_dirs(state)? {
        rules.extend(rule_files(&rules_dir)?.into_iter().map(|(_, id, _)| id));
    }
    // A broken specialist file is `revy-review rules`'s to report; nobody dispatches it.
    let (specialists, _, _) = specialists(state)?;
    let change = git::change(repo, &state.base, &state.head)?;
    let head = git::head_files(repo, &state.head, review_dir.cited_paths())?;
    let queries = review_dir
        .proofs()
        .iter()
        .map(proof::Cited::query)
        .collect();
    let proofs = git::proof_objects(repo, queries)?;
    let errors = check::check(&review_dir, &rules, &specialists, &change, &head, &proofs);
    Ok(if errors.is_empty() {
        Ok((review_dir, change))
    } else {
        Err(errors)
    })
}

fn run_rules(dir: &Path) -> Result<Outcome, ShellError> {
    let state = valid!(read_state(dir)?);
    let mut sets = Vec::new();
    let mut errors = Vec::new();
    for rules_dir in rule_dirs(&state)? {
        let mut set = RuleSet {
            dir: rules_dir,
            rules: Vec::new(),
        };
        for (topic, id, path) in rule_files(&set.dir)? {
            match rules::parse(&topic, &id, &git::read(&path)?) {
                Ok(rule) => set.rules.push(rule),
                Err(message) => errors.push(Diagnostic::new(path.display().to_string(), message)),
            }
        }
        sets.push(set);
    }
    errors.extend(rules::duplicates(&sets));
    let (found, files, specialist_errors) = specialists(&state)?;
    errors.extend(specialist_errors);
    let topics: BTreeSet<&str> = sets
        .iter()
        .flat_map(|set| &set.rules)
        .map(|rule| rule.topic.as_str())
        .collect();
    errors.extend(specialists::unknown_rule_folders(&files, &topics));
    let specialist_index = specialists::index(&found, |folders| rules::index(&sets, Some(folders)));
    Ok(Outcome {
        stdout: rules::index(&sets, None) + &specialist_index,
        warnings: Vec::new(),
        errors,
    })
}

fn run_sync(dir: &Path) -> Result<Outcome, ShellError> {
    let (review_dir, change) = valid!(checked(dir)?);
    let Some(verified) = &review_dir.verified else {
        return Err(ShellError::Usage(
            "verified.json does not exist; sync renders the verifier's findings".to_owned(),
        ));
    };
    let path = dir.join(report::FILE);
    let rendered = !path.is_file();
    let repo = review_dir.state.repo.as_path();
    let commits = verified
        .findings
        .iter()
        .filter_map(|finding| Some(&finding.proof.as_ref()?.commit))
        .collect();
    let branches = git::branches_containing(repo, &commits)?;
    let unresolved = investigations::unresolved(&review_dir.reviews, &review_dir.investigations);
    if rendered {
        let mut sources = BTreeMap::new();
        for finding in &verified.findings {
            if let Some(proof) = &finding.proof
                && let Some(source) = git::test_source(repo, proof)?
            {
                sources.insert(finding.id, source);
            }
        }
        git::write(
            &path,
            &report::render(
                &review_dir.state.target,
                &branches,
                verified,
                &sources,
                &unresolved,
                review_dir.state.depth.as_ref(),
                &review_dir.state.skipped(),
            ),
        )?;
    }
    let report = valid!(report::parse(&git::read(&path)?));
    let counts = format!(
        "{} findings ({} to post), {} own findings",
        report.posted.len() + report.held,
        report.posted.len(),
        report.own.len()
    );
    let written = if rendered { "wrote " } else { "" };
    Ok(Outcome {
        stdout: format!(
            "{written}{}: {counts}\n{}",
            report::FILE,
            report::summary(
                &report,
                verified,
                review_dir.problem.as_ref(),
                &unresolved,
                &branches
            )
        ),
        warnings: report::outside_diff(&report, &change),
        errors: Vec::new(),
    })
}

/// This round's files the next round starts from, and the name each takes there.
const CARRIED: [(&str, &str); 4] = [
    ("capabilities.md", "capabilities.md"),
    ("rules.txt", "rules.txt"),
    ("problem.json", "problem.json"),
    ("fix-suite.md", "baseline.md"),
];

fn run_next(dir: &Path, fixes: &str, depth: Depth) -> Result<Outcome, ShellError> {
    let state = valid!(read_state(dir)?);
    let missing: Vec<Diagnostic> = CARRIED
        .iter()
        .filter(|(from, _)| !dir.join(from).is_file())
        .map(|(from, _)| {
            Diagnostic::new(
                *from,
                "missing; the next round copies it from this round's directory",
            )
        })
        .collect();
    if !missing.is_empty() {
        return Ok(Outcome::invalid(missing));
    }
    let repo = state.repo.as_path();
    let fixes = git::commit(repo, fixes)?.ok_or_else(|| {
        ShellError::Usage(format!(
            "`{fixes}` is not a commit in {}; pass the sha on the fixer's `commit:` line",
            repo.display()
        ))
    })?;
    if fixes == state.head || !git::is_ancestor(repo, &state.head, &fixes)? {
        return Err(ShellError::Usage(format!(
            "commit {} does not descend from head {}: the next round reviews head..commit, so pass the \
             fixer's commit on the reviewed branch",
            fixes.as_str(),
            state.head.as_str()
        )));
    }
    let next = valid!(
        state
            .next(fixes, depth)
            .map_err(|(field, message)| vec![Diagnostic::new(
                format!("state.json: {field}"),
                message
            )])
    );
    let here = git::canonical(dir)?;
    let target = here.with_file_name(next.dir_name());
    if target.exists() {
        return Err(ShellError::Usage(format!(
            "{} already exists; resume that round instead",
            target.display()
        )));
    }
    git::create_dir(&target)?;
    for (from, to) in CARRIED {
        git::copy(&dir.join(from), &target.join(to))?;
    }
    let state_json = serde_json::to_string_pretty(&next).map_err(|error| {
        ShellError::Usage(format!(
            "cannot serialize the next round's state.json: {error}"
        ))
    })?;
    git::write(&target.join("state.json"), &(state_json + "\n"))?;
    Ok(Outcome {
        stdout: format!("{}\n", target.display()),
        ..Outcome::default()
    })
}

fn run_comments(dir: &Path) -> Result<Outcome, ShellError> {
    let path = dir.join(report::FILE);
    if !path.is_file() {
        return Err(ShellError::Usage(format!(
            "{} does not exist; run `revy-review sync` first",
            path.display()
        )));
    }
    let report = valid!(report::parse(&git::read(&path)?));
    Ok(Outcome {
        stdout: report::comments(&report),
        ..Outcome::default()
    })
}
