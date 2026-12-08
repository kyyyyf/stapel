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
