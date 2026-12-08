//! STP-61 step 10: `stapel review start [KEY] --stage spec` writes the spec pack with the ticket path.

mod common;

use common::{repo_with_ticket, snapshot, stapel};
use std::path::Path;

const TICKET: &str = ".stapel/tickets/ABC-1/ticket.md";
const FINDINGS: &str = ".stapel/tickets/ABC-1/findings.jsonl";

fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A Spec with one criterion, which a review pack needs.
const SPEC: &str = "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | WHEN a THE b does c. | `x::y` |\n";

#[test]
fn writes_spec_pack() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Spec", SPEC);
    // The review folder of round 1 stays; the ticket has an uncommitted change and no base commit.
    put(dir, ".stapel/scratch/review/ABC-1-r1/pack.md", "round one\n");
    put(dir, ".stapel/scratch/review/ABC-1-r1/tree/a.txt", "a\n");
    put(dir, FINDINGS, "");
    let ticket = std::fs::read(dir.join(TICKET)).unwrap();
    std::fs::write(dir.join(TICKET), [ticket.as_slice(), b"\nan edit\n"].concat()).unwrap();
    let before = snapshot(dir);

    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "spec"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(0), "stdout: {stdout}\nstderr: {stderr}");
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        vec!["pack: .stapel/scratch/review/ABC-1-spec/pack.md"]
    );
    let pack = common::read(dir, ".stapel/scratch/review/ABC-1-spec/pack.md");
    assert!(
        pack.lines().any(|l| l == "ticket: .stapel/tickets/ABC-1/ticket.md"),
        "{pack}"
    );
    assert!(!dir.join(".stapel/scratch/review/ABC-1-spec/tree").exists());

    // Nothing but the new folder changed.
    let after = snapshot(dir);
    let kept: Vec<_> = after
        .iter()
        .filter(|(rel, _, _)| !rel.starts_with(".stapel/scratch/review/ABC-1-spec"))
        .collect();
    assert_eq!(kept.len(), before.len());
    for (b, a) in before.iter().zip(kept) {
        assert_eq!((&b.0, &b.1), (&a.0, &a.1));
    }
}

#[test]
fn round_with_spec_refused() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let before = snapshot(dir);

    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "spec", "--round", "1"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).trim_end(),
        "stapel: --round is not used with --stage spec"
    );
    assert!(out.stdout.is_empty());
    assert!(!dir.join(".stapel/scratch/review").exists());

    // Another value of --stage is refused by the argument parser.
    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "x", "--round", "1"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());

    // `--stage code` is the same as no `--stage`: it needs --round, and with one it works as before.
    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "code"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(!dir.join(".stapel/scratch/review").exists());

    let plain = stapel(dir)
        .args(["review", "start", "ABC-1", "--round", "1"])
        .output()
        .unwrap();
    let coded = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "code", "--round", "1"])
        .output()
        .unwrap();
    assert_eq!(plain.status.code(), coded.status.code());
    assert_eq!(plain.stdout, coded.stdout);
    assert_eq!(plain.stderr, coded.stderr);
    assert_eq!(snapshot(dir).len(), before.len());
}

#[test]
fn ticket_refusals() {
    fn git(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(["-c", "user.email=none", "-c", "user.name=test-user"])
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8(out.stdout).unwrap()
    }
    fn write_state(dir: &Path, v: &serde_json::Value) {
        std::fs::write(
            dir.join(".stapel/tickets/ABC-1/state.json"),
            serde_json::to_string_pretty(v).unwrap(),
        )
        .unwrap();
    }
    // The spec pack is refused with the line and the code of `--round 1`, and writes nothing.
    fn same_as_round(dir: &Path, what: &str) {
        let before = snapshot(dir);
        let round = stapel(dir)
            .args(["review", "start", "ABC-1", "--round", "1"])
            .output()
            .unwrap();
        let spec = stapel(dir)
            .args(["review", "start", "ABC-1", "--stage", "spec"])
            .output()
            .unwrap();
        assert_ne!(round.status.code(), Some(0), "{what}: round 1 must refuse");
        assert_eq!(spec.status.code(), round.status.code(), "{what}");
        assert_eq!(spec.stderr, round.stderr, "{what}");
        assert!(spec.stdout.is_empty(), "{what}");
        assert!(!dir.join(".stapel/scratch/review").exists(), "{what}");
        assert_eq!(snapshot(dir), before, "{what}: files changed");
    }

    // A clean tree with a base commit, and a Spec with no criteria.
    let repo = repo_with_ticket();
    let dir = repo.path();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "initial"]);
    let base = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let mut state = common::state_json(dir, "ABC-1");
    state["base"] = serde_json::json!(base);
    write_state(dir, &state);
    std::fs::write(dir.join("code.txt"), "one\n").unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: code"]);
    same_as_round(dir, "no criteria");

    // A closed ticket.
    let open = state.clone();
    state["closed"] =
        serde_json::json!({"by": "test-user", "at": "2026-10-19T10:00:00Z", "reason": "done"});
    write_state(dir, &state);
    same_as_round(dir, "closed");

    // A legacy ticket.
    state = open;
    state.as_object_mut().unwrap().remove("schema_version");
    write_state(dir, &state);
    same_as_round(dir, "legacy");
}
