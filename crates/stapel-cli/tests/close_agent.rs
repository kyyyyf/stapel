//! STP-75: the close of a ticket at the level `spec`.

mod common;

use common::{grants_dir, hook_bash, repo_with_ticket, set_section, stapel};
use std::path::Path;

const FRAME: &str = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                     **Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                     **Promise (closed list).** One item.\n\n**Size.** Small.";

const OLD_SPEC: &str = "Terms:\n\n- **Thing**: a thing that\n  happens.\n\n\
    | № | Criterion | Test |\n|---|---|---|\n\
    | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |\n\
    | AC-2 | WHEN another thing happens THE command does that. | `next::t_two` |";

const NEW_SPEC: &str = "Terms:\n\n- **Thing**: a thing that\n  happens.\n\n\
    | № | Criterion | Test |\n|---|---|---|\n\
    | AC-1 | WHEN a thing happens THE command does it, always. | `next::t_one` |\n\
    | AC-2 | WHEN another thing happens THE command does that. | `next::t_two` |";

const PACK: &str = ".stapel/scratch/review/ABC-1-criteria/pack.md";

/// The refusal of a Held ticket whose Spec change has no review.
const REVIEW_REFUSAL: &str =
    "stapel: close needs the criteria review: run stapel review start ABC-1 --stage criteria";

/// A ticket at the level `spec` with the Description `FRAME`, the Spec `OLD_SPEC` and every section
/// confirmed once; committed.
fn spec_ticket() -> tempfile::TempDir {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let entry = "[[sections]]\nid = \"spec\"";
    assert!(text.contains(entry), "no spec section in: {text}");
    let mut text = text.replacen(
        entry,
        &format!(
            "[[sections]]\nid = \"description\"\ntitle = \"Description\"\nowner = \"product\"\n\n{entry}"
        ),
        1,
    );
    text = text.replacen(
        "[\"spec\", \"design\"",
        "[\"description\", \"spec\", \"design\"",
        1,
    );
    text.push_str("\n[process]\ndialogs = \"spec\"\n");
    std::fs::write(&toml, text).unwrap();
    set_section(dir, "ABC-1", "Description", FRAME);
    set_section(dir, "ABC-1", "Spec", OLD_SPEC);
    set_section(dir, "ABC-1", "Plan", "Route: full, auto.\n\n1. One (AC-1).");
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    commit(dir, "initial");
    repo
}

/// Commits everything with `subject`.
fn commit(dir: &Path, subject: &str) {
    common::git_in(dir, &["add", "-A"]);
    common::git_in(dir, &["commit", "-q", "--allow-empty", "-m", subject]);
}

/// The round line of the criteria pack of the ticket, written by `review start --stage criteria`.
fn round_of(dir: &Path) -> String {
    stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "criteria"])
        .assert()
        .success();
    common::read(dir, PACK)
        .lines()
        .find_map(|l| l.strip_prefix("round: "))
        .expect("no round line in the pack")
        .to_string()
}

/// `stapel findings import` of a Criteria record of `round`; then a commit.
fn put_record(dir: &Path, round: &str, severity: &str) {
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("in.jsonl");
    let line = serde_json::json!({
        "id": "CR1-1", "ticket": "ABC-1", "stage": "criteria-review", "round": round,
        "role": "external", "severity": severity, "promise": "inside", "claim": "weaker",
        "catchable_at": "spec", "fate": "open", "rule": "none"
    });
    std::fs::write(&file, format!("{line}\n")).unwrap();
    stapel(dir)
        .args(["findings", "import"])
        .arg(&file)
        .arg("ABC-1")
        .assert()
        .success();
    commit(dir, "findings import");
}

/// The close from a person's terminal and from the guard must refuse with `text` before a grant.
fn refused(dir: &Path, text: &str, what: &str) {
    let out = stapel(dir)
        .args(["close", "ABC-1", "--reason", "merged"])
        .output()
        .unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(1), "{what}: terminal: {err}");
    assert!(err.contains(text), "{what}: terminal: {err}");
    assert!(!err.contains("stapel: stapel:"), "{what}: one prefix: {err}");
    assert!(
        common::state_json(dir, "ABC-1").get("closed").is_none(),
        "{what}: still open"
    );
    let out = hook_bash(dir, "stapel close --reason merged", "auto")
        .code(2)
        .get_output()
        .clone();
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains(text), "{what}: guard: {err}");
    assert!(!err.contains("stapel: stapel:"), "{what}: one prefix: {err}");
    assert!(
        !grants_dir(dir).exists() || std::fs::read_dir(grants_dir(dir)).unwrap().count() == 0,
        "{what}: no grant"
    );
}

// AC-17
#[test]
fn refusals() {
    // An unreviewed change of the Spec: Held and not Settled.
    let repo = spec_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    commit(dir, "the Spec change");
    refused(dir, REVIEW_REFUSAL, "unreviewed");

    // A Rejected change: not Held, the sections wait for the ok as today.
    let repo = spec_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    commit(dir, "the Spec change");
    let round = round_of(dir);
    put_record(dir, &round, "HIGH");
    refused(dir, "stapel: spec, design, proof, plan wait for stapel ok ABC-1", "rejected");

    // A changed Contract: not Held.
    let repo = spec_ticket();
    let dir = repo.path();
    set_section(
        dir,
        "ABC-1",
        "Description",
        &FRAME.replace("One item.", "Two items."),
    );
    commit(dir, "the Frame change");
    refused(
        dir,
        "stapel: description, proof wait for stapel ok ABC-1",
        "contract",
    );

    // A reviewed change (a LOW record): Held and Settled, past this refusal to the dialog.
    let repo = spec_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    commit(dir, "the Spec change");
    let round = round_of(dir);
    put_record(dir, &round, "LOW");
    let (reason, replaced) = common::ask(dir, "stapel close --reason merged");
    assert!(reason.contains("ABC-1"), "{reason}");
    assert!(replaced.contains("--grant "), "{replaced}");
    stapel(dir)
        .args(["close", "ABC-1", "--reason", "merged"])
        .assert()
        .success();
    assert!(common::state_json(dir, "ABC-1").get("closed").is_some());
}
