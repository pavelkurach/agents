#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]

mod support;

use predicates::prelude::PredicateBooleanExt;
use support::{
    Fixture, PROOF_TEST, fixture, proof, read, review_with_two_findings, valid_problem,
    valid_verified, write,
};

const RENDERED: &str = "# Review: feature

### F1 — total drops the last item
- post: yes
- severity: blocking
- where: src/calc.rs:2

total(&[1, 2]) returns 1, so every invoice is short by its last line.

Cause: total slices off the last element before summing; no sibling sites.

Fix: Sum every item: items.iter().sum().

### F2 — first panics on an empty list
- post: yes
- severity: question
- where: src/util.py:2, src/calc.rs:1

first([]) raises IndexError.

Cause: first indexes without checking for an empty list; no sibling sites.

Fix: Return None for an empty list.

## Review depth

- full: changes a public signature

## My findings
";

fn with_verified() -> Fixture {
    let fx = fixture();
    fx.write_json("verified.json", &valid_verified());
    fx.write_json("reviews/1.json", &review_with_two_findings());
    fx.write_empty_reviews_2_to_4();
    fx
}

fn with_report(edited: &str) -> Fixture {
    let fx = with_verified();
    write(fx.dir.path(), "report.md", edited);
    fx
}

fn sync(fx: &Fixture) -> assert_cmd::assert::Assert {
    fx.revy_review().arg("sync").assert()
}

fn comments(fx: &Fixture) -> assert_cmd::assert::Assert {
    fx.revy_review().arg("comments").assert()
}

// --- sync ----------------------------------------------------------------------

#[test]
fn sync_without_report_renders_it_from_verified() {
    let fx = with_verified();

    let assert = sync(&fx);

    assert.success().stdout(predicates::str::starts_with(
        "wrote report.md: 2 findings (2 to post), 0 own findings\n",
    ));
    assert_eq!(read(fx.dir.path(), "report.md"), RENDERED);
}

#[test]
fn sync_takes_the_review_directory_as_an_argument() {
    let fx = with_verified();
    let elsewhere = tempfile::tempdir().unwrap();

    let assert = fx
        .revy_review()
        .current_dir(elsewhere.path())
        .arg("sync")
        .arg(fx.dir.path())
        .assert();

    assert.success();
    assert_eq!(read(fx.dir.path(), "report.md"), RENDERED);
}

#[test]
fn sync_never_overwrites_the_owners_edits() {
    let edited = RENDERED.replace(
        "- post: yes\n- severity: question",
        "- post: no\n- severity: question",
    );
    let fx = with_report(&edited);

    let assert = sync(&fx);

    assert.success().stdout(predicates::str::starts_with(
        "report.md: 2 findings (1 to post), 0 own findings\n",
    ));
    assert_eq!(read(fx.dir.path(), "report.md"), edited);
}

#[test]
fn sync_refuses_a_review_directory_that_does_not_check_clean() {
    let fx = with_verified();
    std::fs::remove_file(fx.dir.path().join("reviews/2.json")).unwrap();

    let assert = sync(&fx);

    assert.failure().stderr(
        "reviews: depth full needs 4 lens reviewer files, found 3 (a lens reviewer is any review whose lens is neither a dispatched specialist nor adversary)\n",
    );
    assert!(!fx.dir.path().join("report.md").exists());
}

#[test]
fn sync_without_verified_asks_for_the_verifier() {
    let fx = fixture();

    let assert = sync(&fx);

    assert
        .failure()
        .code(1)
        .stderr("verified.json does not exist; sync renders the verifier's findings\n");
}

#[test]
fn sync_rejects_a_bad_severity_at_its_line() {
    let fx = with_report(&RENDERED.replace("- severity: blocking", "- severity: major"));

    let assert = sync(&fx);

    assert.failure().stderr(
        "report.md:5: severity `major` is not one of blocking, non-blocking, question, suggestion\n",
    );
}

#[test]
fn sync_rejects_a_post_value_other_than_yes_or_no() {
    let fx = with_report(&RENDERED.replacen("- post: yes", "- post: maybe", 1));

    let assert = sync(&fx);

    assert
        .failure()
        .stderr("report.md:4: post must be yes or no, not `maybe`\n");
}

#[test]
fn sync_rejects_a_posted_block_without_where() {
    let fx = with_report(&RENDERED.replace("- where: src/calc.rs:2\n", ""));

    let assert = sync(&fx);

    assert
        .failure()
        .stderr("report.md:3: finding block has no `- where:` line\n");
}

#[test]
fn sync_rejects_a_posted_body_without_fix() {
    let fx = with_report(&RENDERED.replace(
        "Fix: Sum every item: items.iter().sum().",
        "Sum every item.",
    ));

    let assert = sync(&fx);

    assert
        .failure()
        .stderr("report.md:3: finding body needs why it breaks, then a `Fix: …` line\n");
}

#[test]
fn sync_skips_the_rest_of_a_block_not_posted() {
    let fx = with_report(&RENDERED.replacen(
        "- post: yes\n- severity: blocking",
        "- post: no\n- severity: major",
        1,
    ));

    let assert = sync(&fx);

    assert.success().stdout(predicates::str::starts_with(
        "report.md: 2 findings (1 to post), 0 own findings\n",
    ));
}

#[test]
fn sync_rejects_a_malformed_own_finding() {
    let fx = with_report(&format!("{RENDERED}- src/util.py:1 — no severity\n"));

    let assert = sync(&fx);

    assert.failure().stderr(
        "report.md:30: expected `- path:line [severity] — text`, found `- src/util.py:1 — no severity`\n",
    );
}

#[test]
fn sync_warns_about_a_site_outside_the_diff() {
    let fx = with_report(&format!(
        "{RENDERED}- README.md:1 [question] — is the readme current?\n"
    ));

    let assert = sync(&fx);

    assert
        .success()
        .stdout(predicates::str::starts_with("report.md: 2 findings (2 to post), 1 own findings\n"))
        .stderr("report.md:30: warning: README.md:1 is outside the diff; it would post as a general comment\n");
}

#[test]
fn sync_ignores_sections_it_does_not_post() {
    let fx = with_report(&format!(
        "{RENDERED}\n## Notes\nChecked with the owner.\n### not a block\n- not an own finding\n\n## Extras\nfree text\n"
    ));

    let assert = sync(&fx);

    assert
        .success()
        .stdout(predicates::str::starts_with(
            "report.md: 2 findings (2 to post), 0 own findings\n",
        ))
        .stderr("");
}

#[test]
fn sync_lists_each_skipped_specialist_with_its_reason() {
    let fx = with_verified();
    write(
        &fx.plugin(),
        "reviewers/migrations.md",
        "dispatch: when relevant\n\nSchema migrations on live tables.\n",
    );
    fx.record_specialists(
        &serde_json::json!({"migrations": {"skipped": "the change adds no migration"}}),
    );

    let assert = sync(&fx);

    assert.success();
    assert_eq!(
        read(fx.dir.path(), "report.md"),
        RENDERED.replace(
            "## My findings\n",
            "## Specialists skipped\n\n- migrations: the change adds no migration\n\n## My findings\n"
        )
    );
}

#[test]
fn sync_renders_the_coordinators_depth_and_why() {
    let fx = fixture();
    fx.write_json("verified.json", &valid_verified());
    fx.write_json("reviews/1.json", &review_with_two_findings());
    fx.record_depth("light", "adds only a test");

    let assert = sync(&fx);

    assert.success();
    assert_eq!(
        read(fx.dir.path(), "report.md"),
        RENDERED.replace(
            "- full: changes a public signature",
            "- light: adds only a test"
        )
    );
}

#[test]
fn sync_renders_no_depth_when_the_gate_stopped_the_review_before_one_was_chosen() {
    let fx = fixture();
    fx.forget_depth();
    fx.write_json("problem.json", &valid_problem());
    fx.write_json(
        "verified.json",
        &serde_json::json!({"findings": [], "dropped": [
            {"from": "C1", "refuted_by": "src/calc.rs:2", "why": "stopped at the gate"},
            {"from": "S1", "refuted_by": "src/util.py:1", "why": "stopped at the gate"}
        ]}),
    );

    let assert = sync(&fx);

    assert.success();
    assert_eq!(
        read(fx.dir.path(), "report.md"),
        "# Review: feature\n\n## My findings\n"
    );
}

#[test]
fn sync_reads_back_a_report_whose_depth_the_owner_edited() {
    let fx = with_report(&RENDERED.replace(
        "- full: changes a public signature",
        "- full: [owner] agreed\n- not: a field",
    ));

    let assert = sync(&fx);

    assert
        .success()
        .stdout(predicates::str::starts_with(
            "report.md: 2 findings (2 to post), 0 own findings\n",
        ))
        .stderr("");
}

#[test]
fn comments_never_print_the_review_depth() {
    let fx = with_verified();
    sync(&fx).success();

    let assert = comments(&fx);

    assert.success().stdout(
        predicates::str::contains("Review depth")
            .not()
            .and(predicates::str::contains("changes a public signature").not()),
    );
}

// --- the owner summary ------------------------------------------------------------

#[test]
fn sync_summarises_what_posts_by_severity_with_the_blocking_titles() {
    let fx = with_verified();

    let assert = sync(&fx);

    assert.success().stdout(
        "wrote report.md: 2 findings (2 to post), 0 own findings\nverdict: not ready\nto post: 1 blocking, 0 non-blocking, 1 question, 0 suggestion\nblocking:\n  total drops the last item\nquestions:\n  F2 first panics on an empty list\n",
    );
}

#[test]
fn sync_summary_follows_the_owners_edits() {
    let fx = with_report(&format!(
        "{}- src/util.py:1 [suggestion] — name it head\n",
        RENDERED.replacen("- post: yes", "- post: no", 1)
    ));

    let assert = sync(&fx);

    assert.success().stdout(
        "report.md: 2 findings (1 to post), 1 own findings\nverdict: ready\nto post: 0 blocking, 0 non-blocking, 1 question, 1 suggestion\nquestions:\n  F2 first panics on an empty list\n",
    );
}

#[test]
fn sync_summary_lists_a_question_the_owner_holds_back() {
    let fx = with_report(&RENDERED.replace(
        "- post: yes\n- severity: question",
        "- post: no\n- severity: question",
    ));

    let assert = sync(&fx);

    assert.success().stdout(
        "report.md: 2 findings (1 to post), 0 own findings\nverdict: not ready\nto post: 1 blocking, 0 non-blocking, 0 question, 0 suggestion\nblocking:\n  total drops the last item\nquestions:\n  F2 first panics on an empty list\n",
    );
}

#[test]
fn sync_summary_has_no_questions_line_without_question_findings() {
    let mut verified = valid_verified();
    verified["findings"][1]["severity"] = serde_json::json!("suggestion");
    let fx = with_verified();
    fx.write_json("verified.json", &verified);

    let assert = sync(&fx);

    assert.success().stdout(
        "wrote report.md: 2 findings (2 to post), 0 own findings\nverdict: not ready\nto post: 1 blocking, 0 non-blocking, 0 question, 1 suggestion\nblocking:\n  total drops the last item\n",
    );
}

#[test]
fn sync_summary_lists_the_criteria_verdicts() {
    let fx = with_verified();
    fx.write_json("problem.json", &valid_problem());
    let mut verified = valid_verified();
    verified["findings"][0]["merged_from"] = serde_json::json!(["1.1", "C1"]);
    verified["findings"][1]["merged_from"] = serde_json::json!(["1.2", "S1"]);
    fx.write_json("verified.json", &verified);

    let assert = sync(&fx);

    assert
        .success()
        .stdout(predicates::str::ends_with("criteria: C1 not_met, C2 met\n"));
}

#[test]
fn sync_summary_lists_a_finding_merged_only_from_scope_creep_as_a_scope_question_with_its_why() {
    let fx = with_verified();
    fx.write_json("problem.json", &valid_problem());
    let mut verified = valid_verified();
    verified["findings"][0]["merged_from"] = serde_json::json!(["1.1", "1.2", "C1"]);
    verified["findings"][1]["merged_from"] = serde_json::json!(["S1"]);
    fx.write_json("verified.json", &verified);

    let assert = sync(&fx);

    assert.success().stdout(
        "wrote report.md: 2 findings (2 to post), 0 own findings\nverdict: not ready\nto post: 1 blocking, 0 non-blocking, 1 question, 0 suggestion\nblocking:\n  total drops the last item\nscope questions:\n  F2 [question] first panics on an empty list — first() serves no criterion\ncriteria: C1 not_met, C2 met\n",
    );
}

#[test]
fn sync_summary_keeps_a_question_merged_from_a_reviewer_finding_and_scope_creep_in_questions() {
    let fx = with_verified();
    fx.write_json("problem.json", &valid_problem());
    let mut verified = valid_verified();
    verified["findings"][0]["merged_from"] = serde_json::json!(["1.1", "C1"]);
    verified["findings"][1]["merged_from"] = serde_json::json!(["1.2", "S1"]);
    fx.write_json("verified.json", &verified);

    let assert = sync(&fx);

    assert.success().stdout(predicates::str::contains(
        "questions:\n  F2 first panics on an empty list\ncriteria:",
    ));
}

// --- the verdict line ----------------------------------------------------------------

/// The review with `verified.json`'s two findings at these severities.
fn with_severities(first: &str, second: &str) -> Fixture {
    let mut verified = valid_verified();
    verified["findings"][0]["severity"] = serde_json::json!(first);
    verified["findings"][1]["severity"] = serde_json::json!(second);
    let fx = with_verified();
    fx.write_json("verified.json", &verified);
    fx
}

/// `problem.json` with criterion C1 replaced by `c1` and `blocks` as given; F1 merges
/// `f1_merged_from`, F2 the scope-creep item.
fn with_criterion(
    fx: &Fixture,
    c1: serde_json::Value,
    blocks: bool,
    f1_merged_from: serde_json::Value,
) {
    let mut problem = valid_problem();
    problem["criteria"][0] = c1;
    problem["blocks"] = serde_json::json!(blocks);
    fx.write_json("problem.json", &problem);
    let mut verified: serde_json::Value =
        serde_json::from_str(&read(fx.dir.path(), "verified.json")).unwrap();
    verified["findings"][0]["merged_from"] = f1_merged_from;
    verified["findings"][1]["merged_from"] = serde_json::json!(["1.2", "S1"]);
    fx.write_json("verified.json", &verified);
}

#[test]
fn sync_verdict_is_not_ready_with_a_blocking_finding() {
    let fx = with_severities("blocking", "suggestion");

    let assert = sync(&fx);

    assert.success().stdout(predicates::str::starts_with(
        "wrote report.md: 2 findings (2 to post), 0 own findings\nverdict: not ready\n",
    ));
}

#[test]
fn sync_verdict_is_not_ready_with_a_core_criterion_not_met_and_no_blocking_finding() {
    let fx = with_severities("non-blocking", "suggestion");
    with_criterion(
        &fx,
        serde_json::json!({"id": "C1", "text": "total sums every item", "quote": "Totals must include every line",
                           "implied": false, "verdict": "not_met", "evidence": ["src/calc.rs:2"]}),
        true,
        serde_json::json!(["1.1", "C1"]),
    );

    let assert = sync(&fx);

    assert
        .success()
        .stdout(predicates::str::contains("\nverdict: not ready\n"));
}

#[test]
fn sync_verdict_is_ready_after_minor_fixes_with_an_implied_criterion_not_met() {
    let fx = with_severities("non-blocking", "suggestion");
    with_criterion(
        &fx,
        serde_json::json!({"id": "C1", "text": "total sums every item", "quote": null,
                           "implied": true, "verdict": "not_met", "evidence": ["src/calc.rs:2"]}),
        false,
        serde_json::json!(["1.1", "C1"]),
    );

    let assert = sync(&fx);

    assert.success().stdout(predicates::str::contains(
        "\nverdict: ready after minor fixes\n",
    ));
}

#[test]
fn sync_verdict_is_ready_after_minor_fixes_with_a_core_criterion_partly_met() {
    let fx = with_severities("non-blocking", "suggestion");
    with_criterion(
        &fx,
        serde_json::json!({"id": "C1", "text": "total sums every item", "quote": "Totals must include every line",
                           "implied": false, "verdict": "partly", "evidence": ["src/calc.rs:2"]}),
        false,
        serde_json::json!(["1.1", "C1"]),
    );

    let assert = sync(&fx);

    assert.success().stdout(predicates::str::contains(
        "\nverdict: ready after minor fixes\n",
    ));
}

#[test]
fn sync_verdict_is_ready_after_minor_fixes_with_only_a_non_blocking_finding_open() {
    let fx = with_severities("non-blocking", "question");

    let assert = sync(&fx);

    assert.success().stdout(predicates::str::contains(
        "\nverdict: ready after minor fixes\n",
    ));
}

#[test]
fn sync_verdict_is_ready_with_only_questions_and_suggestions_open() {
    let fx = with_severities("suggestion", "question");
    with_criterion(
        &fx,
        serde_json::json!({"id": "C1", "text": "total sums every item", "quote": "Totals must include every line",
                           "implied": false, "verdict": "met", "evidence": ["src/calc.rs:2"]}),
        false,
        serde_json::json!(["1.1"]),
    );

    let assert = sync(&fx);

    assert
        .success()
        .stdout(predicates::str::contains("\nverdict: ready\n"));
}

#[test]
fn sync_verdict_follows_the_owners_severity_edit() {
    let fx = with_report(&RENDERED.replacen("- severity: blocking", "- severity: non-blocking", 1));

    let assert = sync(&fx);

    assert.success().stdout(predicates::str::contains(
        "\nverdict: ready after minor fixes\n",
    ));
}

#[test]
fn sync_verdict_ignores_a_blocking_finding_the_owner_holds_back() {
    let fx = with_report(&RENDERED.replacen(
        "- post: yes\n- severity: blocking",
        "- post: no\n- severity: blocking",
        1,
    ));

    let assert = sync(&fx);

    assert
        .success()
        .stdout(predicates::str::contains("\nverdict: ready\n"));
}

#[test]
fn sync_verdict_counts_the_owners_own_blocking_finding() {
    let fx = with_report(&format!(
        "{}- src/util.py:1 [blocking] — first() is unused\n",
        RENDERED.replacen("- severity: blocking", "- severity: suggestion", 1)
    ));

    let assert = sync(&fx);

    assert
        .success()
        .stdout(predicates::str::contains("\nverdict: not ready\n"));
}

#[test]
fn sync_summary_lists_each_unresolved_suspicion_with_its_check() {
    let fx = with_unresolved_suspicion();

    let assert = sync(&fx);

    assert.success().stdout(predicates::str::ends_with(
        "unresolved suspicions:\n  first() may be called with an empty list — check: call first([]) from the billing job\n",
    ));
}

#[test]
fn sync_summary_names_the_branches_holding_kept_proofs() {
    let (fx, branch) = with_proven_finding();

    let assert = sync(&fx);

    assert.success().stdout(predicates::str::ends_with(format!(
        "proof branches: {branch}\n"
    )));
}

#[test]
fn sync_lists_every_local_branch_holding_a_kept_proof() {
    let (fx, branch) = with_proven_finding();
    support::git(fx.repo.path(), &["branch", "keep-proofs", &branch]);

    let assert = sync(&fx);

    assert.success();
    assert!(read(fx.dir.path(), "report.md").contains(&format!(
        "## Proofs\n\nThe reproducing tests are on local branches `keep-proofs`, `{branch}`, never pushed: check one out to run them; `git branch -D <branch>` drops it.\n"
    )));
}

// --- proofs --------------------------------------------------------------------

/// The total finding proven by `test` in `content`, committed at `path` on the merged proofs
/// branch.
fn with_proof_in(path: &str, content: &str, test: &str) -> Fixture {
    let fx = with_verified();
    let commit = fx.commit_on_branch(&fx.proofs_branch(), path, content);
    let mut verified = valid_verified();
    verified["findings"][0]["proof"] = proof(&commit);
    verified["findings"][0]["proof"]["test"] = serde_json::json!(test);
    fx.write_json("verified.json", &verified);
    fx
}

/// The total finding proven by `PROOF_TEST` on the merged proofs branch; returns the branch.
fn with_proven_finding() -> (Fixture, String) {
    let fx = with_proof_in(
        "tests/calc_test.rs",
        PROOF_TEST,
        "tests/calc_test.rs::total_counts_the_last_item",
    );
    let branch = fx.proofs_branch();
    (fx, branch)
}

#[test]
fn sync_renders_a_proven_findings_reproduction_and_the_proofs_branch() {
    let (fx, branch) = with_proven_finding();

    let assert = sync(&fx);

    assert.success();
    assert_eq!(
        read(fx.dir.path(), "report.md"),
        RENDERED
            .replace(
                "short by its last line.\n\nCause:",
                "short by its last line.\n\nReproduced by `tests/calc_test.rs::total_counts_the_last_item` — `cargo test --test calc_test`:\n\n```rs\n#[test]\nfn total_counts_the_last_item() {\n    assert_eq!(calc::total(&[1, 2]), 3);\n}\n```\n\nAt head:\n\n    assertion `left == right` failed\n      left: 1\n     right: 3\n\nAt base:\n\n    test total_counts_the_last_item ... ok\n\nCause:",
            )
            .replace(
                "## Review depth\n",
                &format!("## Proofs\n\nThe reproducing tests are on local branch `{branch}`, never pushed: check it out to run them; `git branch -D {branch}` drops it.\n\n## Review depth\n"),
            )
    );
}

#[test]
fn sync_omits_the_base_result_of_a_proof_that_cannot_run_at_base() {
    let (fx, _) = with_proven_finding();
    let mut verified: serde_json::Value =
        serde_json::from_str(&read(fx.dir.path(), "verified.json")).unwrap();
    verified["findings"][0]["proof"]["base"] = serde_json::json!("n/a");
    fx.write_json("verified.json", &verified);

    let assert = sync(&fx);

    assert.success();
    assert!(
        read(fx.dir.path(), "report.md")
            .contains("     right: 3\n\nCause: total slices off the last element before summing; no sibling sites.\n\nFix: Sum every item: items.iter().sum().")
    );
}

#[test]
fn comments_carry_a_proven_findings_test_code_and_reproduction() {
    let (fx, _) = with_proven_finding();
    sync(&fx).success();

    let assert = comments(&fx);

    assert.success().stdout(predicates::str::starts_with(
        "src/calc.rs:2
issue (blocking): total drops the last item

total(&[1, 2]) returns 1, so every invoice is short by its last line.

Reproduced by `tests/calc_test.rs::total_counts_the_last_item` — `cargo test --test calc_test`:

```rs
#[test]
fn total_counts_the_last_item() {
    assert_eq!(calc::total(&[1, 2]), 3);
}
```

At head:

    assertion `left == right` failed
      left: 1
     right: 3

At base:

    test total_counts_the_last_item ... ok

Cause: total slices off the last element before summing; no sibling sites.

Fix: Sum every item: items.iter().sum().
---
",
    ));
}

#[test]
fn comments_never_print_the_proofs_branch() {
    let (fx, branch) = with_proven_finding();
    sync(&fx).success();

    let assert = comments(&fx);

    assert
        .success()
        .stdout(predicates::str::contains(branch).not());
}

const TWO_TESTS: &str = "use calc::total;

#[test]
fn total_of_nothing_is_zero() {
    assert_eq!(total(&[]), 0);
}

#[test]
#[should_panic]
fn total_counts_the_last_item() {
    let items = [1, 2];
    assert_eq!(total(&items), 3);
}

#[test]
fn total_of_one_is_that_item() {
    assert_eq!(total(&[7]), 7);
}
";

#[test]
fn sync_cuts_the_proof_test_from_its_file_by_name() {
    let fx = with_proof_in(
        "tests/calc_test.rs",
        TWO_TESTS,
        "tests/calc_test.rs::tests::total_counts_the_last_item",
    );

    sync(&fx).success();

    assert!(read(fx.dir.path(), "report.md").contains(
        "```rs\n#[test]\n#[should_panic]\nfn total_counts_the_last_item() {\n    let items = [1, 2];\n    assert_eq!(total(&items), 3);\n}\n```\n\nAt head:"
    ));
}

const PY_TESTS: &str = "import calc


class TestTotal:
    @pytest.mark.slow
    def test_counts_the_last_item(self):
        items = [1, 2]

        assert calc.total(items) == 3

    def test_of_nothing_is_zero(self):
        assert calc.total([]) == 0
";

#[test]
fn sync_cuts_an_indented_proof_test_through_its_body() {
    let fx = with_proof_in(
        "tests/test_calc.py",
        PY_TESTS,
        "tests/test_calc.py::TestTotal::test_counts_the_last_item[1-2]",
    );

    sync(&fx).success();

    assert!(read(fx.dir.path(), "report.md").contains(
        "```py\n    @pytest.mark.slow\n    def test_counts_the_last_item(self):\n        items = [1, 2]\n\n        assert calc.total(items) == 3\n```\n"
    ));
}

#[test]
fn sync_shows_the_test_files_diff_when_the_test_name_is_not_in_it() {
    let fx = with_proof_in("tests/calc_test.rs", PROOF_TEST, "tests/calc_test.rs::42");

    sync(&fx).success();

    assert!(read(fx.dir.path(), "report.md").contains(
        "```diff\ndiff --git a/tests/calc_test.rs b/tests/calc_test.rs\nnew file mode 100644\n"
    ));
}

#[test]
fn comments_keep_a_test_line_that_looks_like_a_heading() {
    let fx = with_proof_in(
        "tests/calc_test.rs",
        "#[test]\nfn total_counts_the_last_item() {\n    let doc = \"\n## not a heading\n\";\n    assert_eq!(calc::total(&[doc.len() as u32]), 18);\n}\n",
        "tests/calc_test.rs::total_counts_the_last_item",
    );
    sync(&fx).success();

    let assert = comments(&fx);

    assert.success().stdout(predicates::str::contains(
        "    let doc = \"\n## not a heading\n\";\n",
    ));
}

// --- suspicions ----------------------------------------------------------------

fn with_unresolved_suspicion() -> Fixture {
    let fx = with_verified();
    let mut review = review_with_two_findings();
    review["ledger"].as_array_mut().unwrap().push(serde_json::json!(
        {"kind": "contract", "subject": "first never sees an empty list", "site": "src/util.py:2",
         "verdict": "suspect", "finding": null,
         "suspicion": {"id": "1.s1", "claim": "first() may be called with an empty list",
                       "evidence": "no caller in the diff guards the list",
                       "open_question": "does any caller outside the diff pass an empty list",
                       "tried": "grepped the diff for callers of first"}}
    ));
    fx.write_json("reviews/1.json", &review);
    fx.write_json(
        "investigations/5.json",
        &serde_json::json!({"items": [{"suspicion": "1.s1", "outcome": "unresolved",
            "reason": "callers live outside the repo", "evidence": "only in-repo caller passes two items",
            "finding": null, "check": "call first([]) from the billing job"}]}),
    );
    fx
}

#[test]
fn sync_renders_an_unresolved_suspicion_after_the_findings() {
    let fx = with_unresolved_suspicion();

    let assert = sync(&fx);

    assert.success();
    assert_eq!(
        read(fx.dir.path(), "report.md"),
        RENDERED.replace(
            "## Review depth\n",
            "## Suspicions (unconfirmed)\n\n### U1 — first() may be called with an empty list\n- where: src/util.py:2\n- evidence: only in-repo caller passes two items\n- open question: does any caller outside the diff pass an empty list\n- check: call first([]) from the billing job\n\n## Review depth\n"
        )
    );
}

#[test]
fn sync_renders_an_unresolved_suspicion_an_investigator_raised() {
    let fx = with_verified();
    fx.write_json(
        "investigations/5.json",
        &serde_json::json!({"items": [{"suspicion": "5.s1", "outcome": "unresolved",
            "reason": "the filter's input lives in production data", "evidence": "the filter has no default",
            "finding": null, "check": "run the job against an empty day",
            "raised": {"site": "src/util.py:2", "claim": "the billing job may pass an empty list",
                       "evidence": "the job builds xs from a filter",
                       "open_question": "can the filter return nothing",
                       "tried": "read the job's filter"}}]}),
    );

    let assert = sync(&fx);

    assert.success();
    assert_eq!(
        read(fx.dir.path(), "report.md"),
        RENDERED.replace(
            "## Review depth\n",
            "## Suspicions (unconfirmed)\n\n### U1 — the billing job may pass an empty list\n- where: src/util.py:2\n- evidence: the filter has no default\n- open question: can the filter return nothing\n- check: run the job against an empty day\n\n## Review depth\n"
        )
    );
}

#[test]
fn comments_omit_suspicions() {
    let fx = with_unresolved_suspicion();
    sync(&fx).success();

    let assert = comments(&fx);

    assert.success().stdout(
        predicates::str::contains("first() may be called")
            .not()
            .and(predicates::str::contains("billing job").not()),
    );
}

// --- comments ------------------------------------------------------------------

#[test]
fn comments_follow_the_owners_edits_to_post_severity_and_body() {
    let edited = RENDERED
        .replace("- severity: blocking", "- severity: question")
        .replace(
            "total(&[1, 2]) returns 1, so every invoice is short by its last line.",
            "An invoice of [1, 2] totals 1.",
        )
        .replace(
            "- post: yes\n- severity: question\n- where: src/util.py:2",
            "- post: no\n- severity: question\n- where: src/util.py:2",
        )
        + "- src/util.py:1 [suggestion] — `first` could say in its name that it may fail\n";
    let fx = with_report(&edited);

    let assert = comments(&fx);

    assert.success().stdout(
        "src/calc.rs:2
question (non-blocking): total drops the last item

An invoice of [1, 2] totals 1.

Cause: total slices off the last element before summing; no sibling sites.

Fix: Sum every item: items.iter().sum().
---
src/util.py:1
suggestion (non-blocking): `first` could say in its name that it may fail
",
    );
}

#[test]
fn comments_place_a_multi_site_finding_at_its_first_site() {
    let fx = with_report(&RENDERED.replacen("- post: yes", "- post: no", 1));

    let assert = comments(&fx);

    assert.success().stdout(
        "src/util.py:2
question (non-blocking): first panics on an empty list

first([]) raises IndexError.

Also at src/calc.rs:1.

Cause: first indexes without checking for an empty list; no sibling sites.

Fix: Return None for an empty list.
",
    );
}

#[test]
fn comments_label_blocking_findings_as_blocking_issues() {
    let fx = with_report(&RENDERED.replace(
        "- post: yes\n- severity: question",
        "- post: no\n- severity: question",
    ));

    let assert = comments(&fx);

    assert.success().stdout(predicates::str::starts_with(
        "src/calc.rs:2\nissue (blocking): total drops the last item\n",
    ));
}

#[test]
fn comments_need_only_report_md() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "report.md",
        &RENDERED.replacen("- post: yes", "- post: no", 2),
    );

    let assert = fixture()
        .revy_review()
        .arg("comments")
        .arg(dir.path())
        .assert();

    assert.success().stdout("");
}

#[test]
fn comments_never_print_the_notes_section() {
    let fx = with_report(&format!("{RENDERED}\n## Notes\nprivate remark\n"));

    let assert = comments(&fx);

    assert
        .success()
        .stdout(predicates::str::contains("private remark").not());
}

#[test]
fn comments_without_a_report_ask_for_sync_first() {
    let fx = with_verified();

    let assert = comments(&fx);

    assert
        .failure()
        .code(1)
        .stderr("./report.md does not exist; run `revy-review sync` first\n");
}

#[test]
fn comments_refuse_a_report_with_errors() {
    let fx = with_report(&RENDERED.replace("- severity: blocking", "- severity: major"));

    let assert = comments(&fx);

    assert.failure().code(1).stdout("");
}

#[test]
fn comments_print_the_cause_on_its_own_line_before_the_fix() {
    let fx = with_report(&RENDERED.replacen("- post: yes", "- post: no", 1));

    let assert = comments(&fx);

    assert.success().stdout(
        "src/util.py:2
question (non-blocking): first panics on an empty list

first([]) raises IndexError.

Also at src/calc.rs:1.

Cause: first indexes without checking for an empty list; no sibling sites.

Fix: Return None for an empty list.
",
    );
}

#[test]
fn comments_follow_the_owners_edit_to_the_cause() {
    let fx = with_report(&RENDERED.replacen("- post: yes", "- post: no", 1).replace(
        "first indexes without checking for an empty list; no sibling sites.",
        "every caller of first assumes a non-empty list.",
    ));

    let assert = comments(&fx);

    assert.success().stdout(predicates::str::contains(
        "\n\nCause: every caller of first assumes a non-empty list.\n\nFix: Return None",
    ));
}

#[test]
fn sync_accepts_a_report_whose_owner_deleted_the_cause_line() {
    let edited = RENDERED.replace(
        "Cause: total slices off the last element before summing; no sibling sites.\n\n",
        "",
    );
    let fx = with_report(&edited);

    let assert = sync(&fx);

    assert.success().stdout(predicates::str::starts_with(
        "report.md: 2 findings (2 to post), 0 own findings\n",
    ));
    assert_eq!(read(fx.dir.path(), "report.md"), edited);
}

#[test]
fn comments_omit_the_cause_line_the_owner_deleted() {
    let fx = with_report(&RENDERED.replacen("- post: yes", "- post: no", 1).replace(
        "Cause: first indexes without checking for an empty list; no sibling sites.\n\n",
        "",
    ));

    let assert = comments(&fx);

    assert
        .success()
        .stdout(predicates::str::contains("Cause:").not());
}
