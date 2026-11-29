#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]

use std::collections::BTreeMap;

use revy_review::diff::{Change, HeadFiles};
use revy_review::model::{RepoPath, Site};
use revy_review::proof::{self, Proof};
use revy_review::report;
use revy_review::rules;
use revy_review::specialists;
use revy_review::verified::Verified;

fn site(raw: &str) -> Site {
    raw.parse().unwrap()
}

const DIFF: &str = "diff --git a/a.rs b/a.rs
--- a/a.rs
+++ b/a.rs
@@ -1,3 +10,4 @@ fn f() {
@@ -40 +50 @@
diff --git a/gone.rs b/gone.rs
--- a/gone.rs
+++ /dev/null
@@ -1,2 +0,0 @@
";

#[test]
fn hunk_lines_including_context_are_shown_by_the_forge() {
    let change = Change::parse("a.rs\n", DIFF);

    let shown: Vec<bool> = ["a.rs:9", "a.rs:10", "a.rs:13", "a.rs:14", "a.rs:50"]
        .iter()
        .map(|raw| change.shows(&site(raw)))
        .collect();

    assert_eq!(shown, [false, true, true, false, true]);
}

#[test]
fn deleted_files_are_not_changed_files_at_head() {
    let change = Change::parse("a.rs\n", DIFF);

    let files: Vec<&str> = change.files().map(RepoPath::as_str).collect();

    assert_eq!(files, ["a.rs"]);
}

#[test]
fn site_without_a_line_number_is_rejected() {
    let parsed = "src/a.rs".parse::<Site>();

    assert_eq!(
        parsed,
        Err("site `src/a.rs` is not `path:line` (repo-relative path, line from 1)".to_owned())
    );
}

#[test]
fn site_at_line_zero_is_rejected() {
    let parsed = "src/a.rs:0".parse::<Site>();

    assert!(parsed.is_err());
}

#[test]
fn absolute_site_path_is_rejected() {
    let parsed = "/etc/passwd:1".parse::<Site>();

    assert!(parsed.is_err());
}

#[test]
fn site_path_escaping_the_repository_is_rejected() {
    let parsed = "src/../../etc/passwd:1".parse::<Site>();

    assert!(parsed.is_err());
}

fn five_lines() -> HeadFiles {
    HeadFiles::new(BTreeMap::from([(
        "a.rs".parse().unwrap(),
        Some("one\ntwo\nthree\nfour\nfive\n".to_owned()),
    )]))
}

#[test]
fn quote_three_lines_away_is_near_enough() {
    let found = five_lines().quote_near(&site("a.rs:1"), "four");

    assert_eq!(found, Ok(()));
}

#[test]
fn quote_four_lines_away_is_too_far() {
    let found = five_lines().quote_near(&site("a.rs:1"), "five");

    assert_eq!(
        found,
        Err("quote `five` is not within ±3 lines of a.rs:1 at head".to_owned())
    );
}

#[test]
fn quote_spanning_lines_is_rejected() {
    let found = five_lines().quote_near(&site("a.rs:1"), "one\ntwo");

    assert_eq!(
        found,
        Err("quote spans several lines; copy the one line at the first site".to_owned())
    );
}

#[test]
fn rule_reads_langs_and_when_and_leaves_the_rest_to_the_reviewer() {
    let text = "# x\nlangs: Python, rust\n\nWhen: w\nAsk: a\nExample:\n  bad:  # not a heading\n";

    let rule = rules::parse("python", "x", text).unwrap();

    assert_eq!(
        (rule.langs.as_deref(), rule.when.as_str()),
        (Some("Python, rust"), "w")
    );
}

#[test]
fn rendered_report_parses_back_to_the_verified_findings() {
    let verified: Verified = serde_json::from_str(
        r#"{"findings": [{"id": "F1", "title": "t", "severity": "suggestion", "sites": ["a.rs:1"],
             "quote": "q", "breaks": "b\n\n- more b", "fix": "f", "cause": "c", "rule": null, "merged_from": []}],
            "dropped": []}"#,
    )
    .unwrap();
    let rendered = report::render(
        &"feature".parse().unwrap(),
        &[],
        &verified,
        &BTreeMap::new(),
        &[],
        None,
        &[],
    );

    let parsed = report::parse(&rendered).unwrap();

    let posted = &parsed.posted[0];
    assert_eq!(
        (
            posted.title.as_str(),
            posted.breaks.as_str(),
            posted.fix.as_str()
        ),
        ("t", "b\n\n- more b", "f")
    );
}

#[test]
fn owner_prompt_is_appended_after_the_built_ins_separated_by_a_blank_line() {
    let built_in =
        specialists::parse("security", "skill/security.md".into(), "Built-in focus.\n").unwrap();
    let owner = specialists::parse(
        "security",
        "owner/security.md".into(),
        "rules: rust\n\nThe company's focus.\n",
    )
    .unwrap();

    let (merged, errors) = specialists::merge(vec![built_in, owner]);

    assert_eq!(
        (merged[0].prompt.as_str(), errors.len()),
        ("Built-in focus.\n\nThe company's focus.", 0)
    );
}

#[test]
fn reproduction_without_test_source_still_labels_the_head_output() {
    let proof: Proof = serde_json::from_str(
        r#"{"test": "tests/a.rs::42", "commit": "abc1234", "cmd": "cargo test",
            "head": "panicked", "base": "ok"}"#,
    )
    .unwrap();

    let rendered = proof::render(&proof, None);

    assert_eq!(
        rendered,
        "Reproduced by `tests/a.rs::42` — `cargo test`:\n\nAt head:\n\n    panicked\n\nAt base:\n\n    ok"
    );
}
