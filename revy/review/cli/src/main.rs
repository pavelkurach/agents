//! `revy-review <command> [dir]`: the commands the revy-review skill runs.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use revy_review::cli;
use revy_review::model::{Depth, Level, Text};

const USAGE: &str = "\
Usage: revy-review <command> [dir]
       revy-review next <round commit> --depth <full|focused|light> --why <why>

Commands (dir: the review directory holding state.json; default: current directory):
  rules     validate the rules and specialists, print their index
  check     validate every file in the review directory and the accounting across them
  sync      render report.md from a clean review, or read back the owner's edits
  comments  print the post-ready comments from report.md
  next      from a round's review directory: create the next fix round's, print its path
";

#[derive(Debug, Clone, Copy)]
enum Command {
    Rules,
    Check,
    Sync,
    Comments,
}

#[derive(Debug)]
enum Invocation {
    Run(Command, PathBuf),
    Next { fixes: String, depth: Depth },
    Help,
    Version,
}

fn parse(args: &[OsString]) -> Result<Invocation, String> {
    let (name, rest) = match args {
        [] => return Err("missing command".to_owned()),
        [name, rest @ ..] => (name.to_string_lossy(), rest),
    };
    let command = match name.as_ref() {
        "-h" | "--help" | "help" => return Ok(Invocation::Help),
        "-V" | "--version" => return Ok(Invocation::Version),
        "rules" => Command::Rules,
        "check" => Command::Check,
        "sync" => Command::Sync,
        "comments" => Command::Comments,
        "next" => return parse_next(rest),
        other => return Err(format!("unknown command `{other}`")),
    };
    match rest {
        [] => Ok(Invocation::Run(command, PathBuf::from("."))),
        [dir] => Ok(Invocation::Run(command, PathBuf::from(dir))),
        [_, extra, ..] => Err(format!("unexpected argument `{}`", extra.to_string_lossy())),
    }
}

/// `next <round commit> --depth <level> --why <why>`, flags in any order.
fn parse_next(args: &[OsString]) -> Result<Invocation, String> {
    let mut fixes = None;
    let mut level = None;
    let mut why = None;
    let mut args = args.iter().map(|arg| arg.to_string_lossy());
    while let Some(arg) = args.next() {
        let (slot, flag) = match arg.as_ref() {
            "--depth" => (&mut level, "--depth"),
            "--why" => (&mut why, "--why"),
            _ if fixes.is_none() && !arg.starts_with('-') => {
                fixes = Some(arg.into_owned());
                continue;
            }
            other => return Err(format!("unexpected argument `{other}`")),
        };
        if slot.is_some() {
            return Err(format!("{flag} given twice"));
        }
        let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
        *slot = Some(value.into_owned());
    }
    let fixes = fixes.ok_or("next needs <round commit>")?;
    let level: Level = level
        .ok_or("next needs --depth <full|focused|light>")?
        .parse()
        .map_err(|message| format!("--depth {message}"))?;
    let why: Text = why
        .ok_or("next needs --why <why>")?
        .parse()
        .map_err(|message| format!("--why: {message}"))?;
    Ok(Invocation::Next {
        fixes,
        depth: Depth { level, why },
    })
}

fn run(command: Command, dir: &Path) -> ExitCode {
    match command {
        Command::Rules => cli::rules(dir),
        Command::Check => cli::check(dir),
        Command::Sync => cli::sync(dir),
        Command::Comments => cli::comments(dir),
    }
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match parse(&args) {
        Ok(Invocation::Run(command, dir)) => run(command, &dir),
        Ok(Invocation::Next { fixes, depth }) => cli::next(Path::new("."), &fixes, depth),
        Ok(Invocation::Help) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Invocation::Version) => {
            println!("revy-review {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprint!("error: {message}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
