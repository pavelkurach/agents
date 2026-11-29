//! The imperative edge: git subprocesses and file reads and writes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::diff::{Change, HeadFiles};
use crate::model::{RepoPath, Sha};
use crate::proof::{self, Found, Proof, ProofObjects, Query, TestSource};

#[derive(Debug, thiserror::Error)]
pub enum ShellError {
    #[error("cannot read {}: {source}", path.display())]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("cannot write {}: {source}", path.display())]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("`git {args}` failed in {}: {stderr}", repo.display())]
    Git {
        repo: PathBuf,
        args: String,
        stderr: String,
    },
    #[error("{0}")]
    Usage(String),
}

/// stdout on success, stderr on failure.
fn git(repo: &Path, args: &[&str]) -> Result<Result<String, String>, ShellError> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "core.quotePath=false"])
        .args(args)
        .output()
        .map_err(|source| ShellError::Read {
            path: PathBuf::from("git"),
            source,
        })?;
    Ok(if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    })
}

fn git_ok(repo: &Path, args: &[&str]) -> Result<String, ShellError> {
    git(repo, args)?.map_err(|stderr| ShellError::Git {
        repo: repo.to_path_buf(),
        args: args.join(" "),
        stderr,
    })
}

pub fn change(repo: &Path, base: &Sha, head: &Sha) -> Result<Change, ShellError> {
    let (base, head) = (base.as_str(), head.as_str());
    let names = git_ok(
        repo,
        &[
            "diff",
            "--name-only",
            "--diff-filter=d",
            "--no-ext-diff",
            base,
            head,
        ],
    )?;
    let unified = git_ok(
        repo,
        &["diff", "--no-color", "--no-ext-diff", "-U3", base, head],
    )?;
    Ok(Change::parse(&names, &unified))
}

/// The contents at `head` of `paths`; a path git cannot show is absent at head.
pub fn head_files(
    repo: &Path,
    head: &Sha,
    paths: BTreeSet<RepoPath>,
) -> Result<HeadFiles, ShellError> {
    let mut files = BTreeMap::new();
    for path in paths {
        let object = format!("{}:{}", head.as_str(), path.as_str());
        let text = git(repo, &["show", &object])?.ok();
        files.insert(path, text);
    }
    Ok(HeadFiles::new(files))
}

/// For each query: whether its commit exists and holds its test file.
pub fn proof_objects(repo: &Path, queries: BTreeSet<Query>) -> Result<ProofObjects, ShellError> {
    let mut found = BTreeMap::new();
    for query in queries {
        let commit = query.commit.as_str();
        let succeeds = |args: &[&str]| git(repo, args).map(|result| result.is_ok());
        let state = if !succeeds(&["cat-file", "-e", &format!("{commit}^{{commit}}")])? {
            Found::NoCommit
        } else if !succeeds(&[
            "cat-file",
            "-e",
            &format!("{commit}:{}", query.path.as_str()),
        ])? {
            Found::NoFile
        } else {
            Found::Present
        };
        found.insert(query, state);
    }
    Ok(ProofObjects::new(found))
}

/// The local branches that contain any of `commits`, in name order.
pub fn branches_containing(
    repo: &Path,
    commits: &BTreeSet<&Sha>,
) -> Result<Vec<String>, ShellError> {
    let mut branches = BTreeSet::new();
    for commit in commits {
        let names = git_ok(
            repo,
            &[
                "for-each-ref",
                "--format=%(refname:short)",
                "--contains",
                commit.as_str(),
                "refs/heads",
            ],
        )?;
        branches.extend(names.lines().map(str::to_owned));
    }
    Ok(branches.into_iter().collect())
}

/// The proof's test as its commit holds it, read with `git show`.
pub fn test_source(repo: &Path, proof: &Proof) -> Result<Option<TestSource>, ShellError> {
    let (commit, path) = (proof.commit.as_str(), proof.test.path.as_str());
    let file = git(repo, &["show", &format!("{commit}:{path}")])?.ok();
    let diff = git_ok(
        repo,
        &[
            "show",
            "--format=",
            "--no-color",
            "--no-ext-diff",
            commit,
            "--",
            path,
        ],
    )?;
    Ok(proof::source(&proof.test, file.as_deref(), &diff))
}

/// The full sha of the commit `rev` names, or `None` when it names no commit.
pub fn commit(repo: &Path, rev: &str) -> Result<Option<Sha>, ShellError> {
    let peeled = format!("{rev}^{{commit}}");
    git(repo, &["rev-parse", "--verify", "--quiet", &peeled])?
        .ok()
        .map(|sha| sha.trim().parse().map_err(ShellError::Usage))
        .transpose()
}

/// Whether `ancestor` is `descendant` or one of its ancestors.
pub fn is_ancestor(repo: &Path, ancestor: &Sha, descendant: &Sha) -> Result<bool, ShellError> {
    let args = [
        "merge-base",
        "--is-ancestor",
        ancestor.as_str(),
        descendant.as_str(),
    ];
    match git(repo, &args)? {
        Ok(_) => Ok(true),
        // `--is-ancestor` answers no with a bare exit 1; anything on stderr is a real failure.
        Err(stderr) if stderr.is_empty() => Ok(false),
        Err(stderr) => Err(ShellError::Git {
            repo: repo.to_path_buf(),
            args: args.join(" "),
            stderr,
        }),
    }
}

pub fn read(path: &Path) -> Result<String, ShellError> {
    std::fs::read_to_string(path).map_err(|source| ShellError::Read {
        path: path.to_path_buf(),
        source,
    })
}

pub fn write(path: &Path, text: &str) -> Result<(), ShellError> {
    std::fs::write(path, text).map_err(|source| ShellError::Write {
        path: path.to_path_buf(),
        source,
    })
}

pub fn copy(from: &Path, to: &Path) -> Result<(), ShellError> {
    std::fs::copy(from, to)
        .map(drop)
        .map_err(|source| ShellError::Write {
            path: to.to_path_buf(),
            source,
        })
}

/// Creates `dir`, failing when it already exists.
pub fn create_dir(dir: &Path) -> Result<(), ShellError> {
    std::fs::create_dir(dir).map_err(|source| ShellError::Write {
        path: dir.to_path_buf(),
        source,
    })
}

pub fn canonical(path: &Path) -> Result<PathBuf, ShellError> {
    std::fs::canonicalize(path).map_err(|source| ShellError::Read {
        path: path.to_path_buf(),
        source,
    })
}

/// Sorted files with `extension` directly in `dir`; none when `dir` does not exist.
pub fn files(dir: &Path, extension: &str) -> Result<Vec<PathBuf>, ShellError> {
    entries(dir, |path| {
        path.is_file() && path.extension().is_some_and(|ext| ext == extension)
    })
}

pub fn subdirectories(dir: &Path) -> Result<Vec<PathBuf>, ShellError> {
    entries(dir, Path::is_dir)
}

fn entries(dir: &Path, keep: impl Fn(&Path) -> bool) -> Result<Vec<PathBuf>, ShellError> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let unreadable = |source| ShellError::Read {
        path: dir.to_path_buf(),
        source,
    };
    let mut paths = std::fs::read_dir(dir)
        .map_err(unreadable)?
        .map(|entry| entry.map(|entry| entry.path()).map_err(unreadable))
        .collect::<Result<Vec<_>, _>>()?;
    paths.retain(|path| keep(path));
    paths.sort();
    Ok(paths)
}
