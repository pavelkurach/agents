#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]

mod support;

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use support::{CALC_BASE, Fixture, fixture, read, write};

/// Round `round`'s review directory, `<dir>/feature/<base7>..<head7>/`, holding what a
/// finished round leaves: state.json with its specialists, and the files `next` copies.
fn finished_round(fx: &Fixture, round: u64) -> PathBuf {
    let dir = fx
        .dir
        .path()
        .join("feature")
        .join(format!("{}..{}", &fx.base[..7], &fx.head[..7]));
    let mut state: Value = serde_json::from_str(&read(fx.dir.path(), "state.json")).unwrap();
    state["round"] = json!(round);
    state["specialists"] = json!({"security": {"skipped": "no auth code"}});
    write(&dir, "state.json", &state.to_string());
    write(&dir, "capabilities.md", "- runtime execution: cargo test\n");
    write(&dir, "rules.txt", "Rule files: rules/<topic>/<id>.md\n");
    write(
        &dir,
        "problem.json",
        "{\"statement\": \"Invoices total every line item.\"}\n",
    );
    write(&dir, "fix-suite.md", "cargo test — 12 passed\n");
    dir
}

/// The fixer's commit on main, on top of the fixture's head.
fn fix_commit(fx: &Fixture) -> String {
    fx.commit(&[("src/calc.rs", CALC_BASE)], &[])
}

fn next(fx: &Fixture, dir: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    fx.revy_review()
        .current_dir(dir)
        .arg("next")
        .args(args)
        .assert()
}

fn focused(commit: &str) -> Vec<&str> {
    vec![
        commit,
        "--depth",
        "focused",
        "--why",
        "blocking fixed: total drops the last item",
    ]
}

fn next_dir(dir: &Path, fix: &str, fx: &Fixture) -> PathBuf {
    dir.parent()
        .unwrap()
        .join(format!("{}..{}", &fx.head[..7], &fix[..7]))
}

#[test]
fn next_creates_the_fix_range_directory_beside_the_round_and_prints_it() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);
    let fix = fix_commit(&fx);

    let assert = next(&fx, &dir, &focused(&fix));

    let expected = next_dir(&dir.canonicalize().unwrap(), &fix, &fx);
    assert.success().stdout(format!("{}\n", expected.display()));
}

#[test]
fn next_copies_the_round_inputs_and_the_fix_suite_as_baseline() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);
    let fix = fix_commit(&fx);

    next(&fx, &dir, &focused(&fix)).success();

    let created = next_dir(&dir, &fix, &fx);
    let copied: Vec<String> = [
        "capabilities.md",
        "rules.txt",
        "problem.json",
        "baseline.md",
    ]
    .iter()
    .map(|file| read(&created, file))
    .collect();
    assert_eq!(
        copied,
        [
            "- runtime execution: cargo test\n",
            "Rule files: rules/<topic>/<id>.md\n",
            "{\"statement\": \"Invoices total every line item.\"}\n",
            "cargo test — 12 passed\n",
        ]
    );
}

#[test]
fn next_state_reviews_the_fix_range_one_round_later_with_round_1s_specialists() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);
    let fix = fix_commit(&fx);

    next(&fx, &dir, &focused(&fix)).success();

    let state: Value =
        serde_json::from_str(&read(&next_dir(&dir, &fix, &fx), "state.json")).unwrap();
    assert_eq!(
        state,
        json!({
            "repo": fx.repo.path(),
            "target": "feature",
            "base": fx.head,
            "head": fix,
            "mode": "team",
            "round": 2,
            "skill": fx.skill.path(),
            "specialists": {"security": {"skipped": "no auth code"}},
            "depth": {"level": "focused", "why": "blocking fixed: total drops the last item"},
        })
    );
}

#[test]
fn next_resolves_the_round_commit_to_its_full_sha() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);
    let fix = fix_commit(&fx);

    next(
        &fx,
        &dir,
        &["main", "--why", "only minor fixes", "--depth", "light"],
    )
    .success();

    let state: Value =
        serde_json::from_str(&read(&next_dir(&dir, &fix, &fx), "state.json")).unwrap();
    assert_eq!(state["head"], json!(fix));
}

#[test]
fn next_directory_passes_check_once_the_round_has_no_reviews() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);
    let fix = fix_commit(&fx);
    write(&dir, "problem.json", &support::valid_problem().to_string());
    write(
        fx.skill.path(),
        "reviewers/security.md",
        "dispatch: when relevant\n\nAuth code.\n",
    );
    next(&fx, &dir, &focused(&fix)).success();

    let assert = fx
        .revy_review()
        .current_dir(next_dir(&dir, &fix, &fx))
        .arg("check")
        .assert();

    assert.success();
}

#[test]
fn round_4_starts_round_5() {
    let fx = fixture();
    let dir = finished_round(&fx, 4);
    let fix = fix_commit(&fx);

    next(&fx, &dir, &focused(&fix)).success();

    let state: Value =
        serde_json::from_str(&read(&next_dir(&dir, &fix, &fx), "state.json")).unwrap();
    assert_eq!(state["round"], json!(5));
}

#[test]
fn round_5_has_no_next_round() {
    let fx = fixture();
    let dir = finished_round(&fx, 5);
    let fix = fix_commit(&fx);

    let assert = next(&fx, &dir, &focused(&fix));

    assert.failure().code(1).stderr(
        "state.json: round: 5 is the last round; the loop stops there, so start no next round\n",
    );
}

#[test]
fn missing_inputs_are_each_named_and_nothing_is_created() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);
    std::fs::remove_file(dir.join("rules.txt")).unwrap();
    std::fs::remove_file(dir.join("fix-suite.md")).unwrap();
    let fix = fix_commit(&fx);

    let assert = next(&fx, &dir, &focused(&fix));

    assert.failure().code(1).stderr(
        "rules.txt: missing; the next round copies it from this round's directory\n\
         fix-suite.md: missing; the next round copies it from this round's directory\n",
    );
    assert!(!next_dir(&dir, &fix, &fx).exists());
}

#[test]
fn unknown_round_commit_is_an_actionable_error() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);

    let assert = next(&fx, &dir, &focused("deadbeef"));

    assert.failure().code(1).stderr(format!(
        "`deadbeef` is not a commit in {}; pass the sha on the fixer's `commit:` line\n",
        fx.repo.path().display()
    ));
}

#[test]
fn round_commit_not_on_top_of_head_is_rejected() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);

    let assert = next(&fx, &dir, &focused(&fx.base));

    assert.failure().code(1).stderr(format!(
        "commit {} does not descend from head {}: the next round reviews head..commit, so pass the \
         fixer's commit on the reviewed branch\n",
        fx.base, fx.head
    ));
}

#[test]
fn round_commit_equal_to_head_is_rejected() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);

    let assert = next(&fx, &dir, &focused(&fx.head));

    assert.failure().code(1).stderr(format!(
        "commit {} does not descend from head {}: the next round reviews head..commit, so pass the \
         fixer's commit on the reviewed branch\n",
        fx.head, fx.head
    ));
}

#[test]
fn state_without_specialists_is_rejected() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);
    let mut state: Value = serde_json::from_str(&read(&dir, "state.json")).unwrap();
    state.as_object_mut().unwrap().remove("specialists");
    write(&dir, "state.json", &state.to_string());
    let fix = fix_commit(&fx);

    let assert = next(&fx, &dir, &focused(&fix));

    assert
        .failure()
        .code(1)
        .stderr("state.json: specialists: missing; the next round carries round 1's decisions\n");
}

#[test]
fn existing_next_directory_is_not_overwritten() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);
    let fix = fix_commit(&fx);
    let existing = next_dir(&dir, &fix, &fx);
    write(&existing, "report.md", "curated\n");

    let assert = next(&fx, &dir, &focused(&fix));

    assert.failure().code(1).stderr(format!(
        "{} already exists; resume that round instead\n",
        next_dir(&dir.canonicalize().unwrap(), &fix, &fx).display()
    ));
}

#[test]
fn unknown_depth_is_a_usage_error() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);

    let assert = next(&fx, &dir, &["HEAD", "--depth", "deep", "--why", "w"]);

    assert.code(2).stderr(predicates::str::starts_with(
        "error: --depth `deep` is not one of full, focused, light\n\nUsage:",
    ));
}

#[test]
fn blank_why_is_a_usage_error() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);

    let assert = next(&fx, &dir, &["HEAD", "--depth", "light", "--why", " "]);

    assert.code(2).stderr(predicates::str::starts_with(
        "error: --why: text must not be blank\n\nUsage:",
    ));
}

#[test]
fn missing_why_is_a_usage_error() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);

    let assert = next(&fx, &dir, &["HEAD", "--depth", "light"]);

    assert.code(2).stderr(predicates::str::starts_with(
        "error: next needs --why <why>\n\nUsage:",
    ));
}

#[test]
fn missing_round_commit_is_a_usage_error() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);

    let assert = next(&fx, &dir, &["--depth", "light", "--why", "w"]);

    assert.code(2).stderr(predicates::str::starts_with(
        "error: next needs <round commit>\n\nUsage:",
    ));
}

#[test]
fn a_second_round_commit_is_a_usage_error() {
    let fx = fixture();
    let dir = finished_round(&fx, 1);

    let assert = next(
        &fx,
        &dir,
        &["HEAD", "main", "--depth", "light", "--why", "w"],
    );

    assert.code(2).stderr(predicates::str::starts_with(
        "error: unexpected argument `main`\n\nUsage:",
    ));
}
