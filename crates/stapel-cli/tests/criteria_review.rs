//! STP-75: the criteria review at the level `spec`.

mod common;

use common::{repo_with_ticket, set_section, snapshot, stapel};
use std::path::Path;

const FRAME: &str = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                     **Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                     **Promise (closed list).** One item.\n\n**Size.** Small.";

const DELTA: &str = "### Spec delta\n\n#### MODIFIED AAA-1 — Does a thing\n\n\
                     When asked, the tool does a changed thing.\nMark: read\n\n#### REMOVED BBB-1\n";

const OLD_SPEC: &str = "Terms:\n\n- **Thing**: a thing that\n  happens.\n- **Other**: the other thing.\n\n\
    | № | Criterion | Test |\n|---|---|---|\n\
    | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |\n\
    | AC-2 | WHEN another thing happens THE command does that. | `next::t_two` |\n\
    | AC-3 | WHEN a third thing happens THE command does more. | `next::t_three` |";

/// AC-1 changed, AC-2 only rewrapped, AC-4 added, a Term changed and another only rewrapped.
const NEW_SPEC: &str = "Terms:\n\n- **Thing**: a thing that\n  happens twice.\n- **Other**: the other\n  thing.\n\n\
    | № | Criterion | Test |\n|---|---|---|\n\
    | AC-1 | WHEN a thing happens THE command does it, always. | `next::t_one` |\n\
    | AC-2 | WHEN another   thing happens THE command does that. | `next::t_two` |\n\
    | AC-3 | WHEN a third thing happens THE command does more. | `next::t_three` |\n\
    | AC-4 | WHEN a fourth thing happens THE command does it too. | `next::t_four` |";

const REQUIREMENT_A: &str = "---\nid: AAA\n---\n\n# AAA title\n\n## AAA-1 — Does a thing\n\n\
                             When asked, the tool does a thing.\nMark: read\n\n## Out of scope\n\nNothing.\n";

const REQUIREMENT_B: &str = "---\nid: BBB\n---\n\n# BBB title\n\n## BBB-1 — Old one\n\n\
                             When asked, the tool does old.\nMark: read\n\n## Out of scope\n\nNothing.\n";

const PACK: &str = ".stapel/scratch/review/ABC-1-criteria/pack.md";

/// A ticket at the level `spec` with the Description `description`, the Spec `spec` and every section
/// confirmed once.
fn spec_ticket(description: &str, spec: &str) -> tempfile::TempDir {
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
    for (rel, body) in [
        ("docs/spec/aaa.md", REQUIREMENT_A),
        ("docs/spec/bbb.md", REQUIREMENT_B),
    ] {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    set_section(dir, "ABC-1", "Description", description);
    set_section(dir, "ABC-1", "Spec", spec);
    set_section(dir, "ABC-1", "Plan", "Route: full, auto.\n\n1. One (AC-1).");
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    repo
}

fn golden(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name);
    std::fs::read_to_string(path).unwrap()
}

// AC-9
#[test]
fn writes_the_pack() {
    assert!(
        golden("criteria_pack.md").contains("## Changed criteria"),
        "the golden file exists"
    );
    let repo = spec_ticket(&format!("{FRAME}\n\n{DELTA}"), OLD_SPEC);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "criteria"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout: {stdout}\nstderr: {stderr}"
    );
    assert_eq!(
        stdout,
        format!(
            "pack: {PACK}\n\
             reviewer: stapel-spec-reviewer, model claude-sonnet-5-5 (role reviewer)\n"
        )
    );
    assert_eq!(common::read(dir, PACK), golden("criteria_pack.md"));
    // An id twice: both rows, in order, are its text.
    let row_a = "| AC-3 | WHEN a third thing happens THE command does more. | `next::t_three` |";
    let row_b = "| AC-3 | WHEN a third thing happens THE command does yet more. | `next::t_more` |";
    set_section(dir, "ABC-1", "Spec", &format!("{OLD_SPEC}\n{row_b}"));
    stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "criteria"])
        .assert()
        .success();
    let pack = common::read(dir, PACK);
    assert!(
        pack.contains(&format!("AC-3 old: {row_a}\nAC-3 new: {row_a}\n{row_b}\n")),
        "the second row of AC-3 is missing: {pack}"
    );
    assert!(
        !dir.join(".stapel/scratch/review/ABC-1-criteria/tree")
            .exists()
    );
}

/// The result of `review start ABC-1 --stage criteria` with `extra` arguments: the code and the stderr.
fn refusal(dir: &Path, extra: &[&str]) -> (Option<i32>, String) {
    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "criteria"])
        .args(extra)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

// AC-10
#[test]
fn refusals() {
    let level = "stapel: the criteria review needs [process] dialogs = \"spec\"\n";
    let waits = "stapel: ABC-1 waits for stapel ok ABC-1; the criteria review comes after it\n";
    let same = "stapel: the Spec of ABC-1 did not change since confirmed\n";
    // (name, change of the ticket, the arguments, the stderr)
    type Case = (
        &'static str,
        fn(&Path),
        &'static [&'static str],
        &'static str,
    );
    let cases: [Case; 8] = [
        (
            "level all, Spec and contract changed",
            |dir| {
                let text = common::read(dir, ".stapel/stapel.toml")
                    .replace("dialogs = \"spec\"", "dialogs = \"all\"");
                std::fs::write(dir.join(".stapel/stapel.toml"), text).unwrap();
                set_section(dir, "ABC-1", "Spec", NEW_SPEC);
                set_section(
                    dir,
                    "ABC-1",
                    "Description",
                    &FRAME.replace("One item.", "Two items."),
                );
            },
            &[],
            level,
        ),
        (
            "level absent",
            |dir| {
                let text = common::read(dir, ".stapel/stapel.toml")
                    .replace("[process]\ndialogs = \"spec\"\n", "");
                std::fs::write(dir.join(".stapel/stapel.toml"), text).unwrap();
                set_section(dir, "ABC-1", "Spec", NEW_SPEC);
            },
            &[],
            level,
        ),
        (
            "contract changed, Spec changed",
            |dir| {
                set_section(dir, "ABC-1", "Spec", NEW_SPEC);
                set_section(
                    dir,
                    "ABC-1",
                    "Description",
                    &FRAME.replace("One item.", "Two items."),
                );
            },
            &[],
            waits,
        ),
        (
            "contract changed, Spec not changed",
            |dir| {
                set_section(
                    dir,
                    "ABC-1",
                    "Description",
                    &FRAME.replace("None.", "Some."),
                )
            },
            &[],
            waits,
        ),
        ("no Spec change", |_| {}, &[], same),
        (
            "Spec only rewrapped",
            |dir| {
                set_section(
                    dir,
                    "ABC-1",
                    "Spec",
                    &OLD_SPEC.replace("a thing that\n  happens.", "a thing\n  that   happens."),
                );
            },
            &[],
            same,
        ),
        (
            "--round 1",
            |dir| set_section(dir, "ABC-1", "Spec", NEW_SPEC),
            &["--round", "1"],
            "stapel: --round is not used with --stage criteria\n",
        ),
        (
            "closed ticket",
            |dir| {
                set_section(dir, "ABC-1", "Spec", NEW_SPEC);
                let mut state = common::state_json(dir, "ABC-1");
                state["closed"] = serde_json::json!({
                    "by": "test-user", "at": "2026-10-19T10:00:00Z", "reason": "done"
                });
                std::fs::write(
                    dir.join(".stapel/tickets/ABC-1/state.json"),
                    serde_json::to_string_pretty(&state).unwrap(),
                )
                .unwrap();
            },
            &[],
            "stapel: ticket ABC-1 is closed; it has no review round\n",
        ),
    ];
    for (name, change, extra, stderr) in cases {
        let repo = spec_ticket(FRAME, OLD_SPEC);
        let dir = repo.path();
        change(dir);
        let before = snapshot(dir);
        let (code, err) = refusal(dir, extra);
        assert_eq!((code, err.as_str()), (Some(2), stderr), "{name}");
        assert_eq!(snapshot(dir), before, "{name}: files changed");
        assert!(
            !dir.join(".stapel/scratch/review").exists(),
            "{name}: a review folder was written"
        );
    }
}

// AC-11
#[test]
fn import_rules() {
    /// The round line of the pack that `review start --stage criteria` writes.
    fn pack_round(dir: &Path) -> String {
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
    /// The record of the stage `criteria-review` with the given id, role, round, severity and claim.
    fn record(id: &str, role: &str, round: &str, severity: &str, claim: &str) -> String {
        serde_json::json!({
            "id": id, "ticket": "ABC-1", "stage": "criteria-review", "round": round,
            "role": role, "severity": severity, "promise": "inside", "claim": claim,
            "catchable_at": "spec", "fate": "open", "rule": "none"
        })
        .to_string()
    }
    /// `findings import` of one record: the exit code and the stderr.
    fn import(dir: &Path, line: &str) -> (Option<i32>, String) {
        let file = dir.join("criteria-in.jsonl");
        std::fs::write(&file, format!("{line}\n")).unwrap();
        let out = stapel(dir)
            .args(["findings", "import", "criteria-in.jsonl", "ABC-1"])
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
    let target = ".stapel/tickets/ABC-1/findings.jsonl";
    let role = "role: must be external for the stage criteria-review";
    let same = "round: the Spec did not change since confirmed";

    // The current round, a HIGH record with no `waits`: imported.
    let repo = spec_ticket(FRAME, OLD_SPEC);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    let first = pack_round(dir);
    let (code, err) = import(dir, &record("CR1-1", "external", &first, "HIGH", "weaker"));
    assert_eq!((code, err.as_str()), (Some(0), ""), "current round");
    let text = common::read(dir, target);
    assert!(text.contains("\"id\":\"CR1-1\""), "{text}");
    assert!(text.contains("\"stage\":\"criteria-review\""), "{text}");

    // A MEDIUM record and a LOW record `no departure found`: imported.
    let (code, err) = import(dir, &record("CR1-2", "external", &first, "MEDIUM", "outside"));
    assert_eq!((code, err.as_str()), (Some(0), ""), "MEDIUM");
    let low = record("CR1-3", "external", &first, "LOW", "no departure found");
    let (code, err) = import(dir, &low);
    assert_eq!((code, err.as_str()), (Some(0), ""), "LOW");

    // The role `reviewer`: refused, and the role comes before a wrong round.
    let before = common::read(dir, target);
    for (name, round) in [("current round", first.as_str()), ("wrong round", "c-000000000000")] {
        let (code, err) = import(dir, &record("CR1-4", "reviewer", round, "HIGH", "weaker"));
        assert_eq!(code, Some(2), "role reviewer, {name}");
        assert!(err.contains(role), "role reviewer, {name}: {err}");
    }
    assert_eq!(common::read(dir, target), before, "a refusal appends nothing");

    // An old round: the Spec changed again, so the round of the pack changed.
    set_section(
        dir,
        "ABC-1",
        "Spec",
        &NEW_SPEC.replace("does more.", "does much more."),
    );
    // The HIGH and MEDIUM records of the first round wait for an answer before a new round.
    let answers: Vec<String> = ["CR1-1", "CR1-2"]
        .iter()
        .map(|id| {
            serde_json::json!({"id": id, "ticket": "ABC-1", "fate": "no-change", "note": "answered"})
                .to_string()
        })
        .collect();
    std::fs::write(dir.join("criteria-answers.jsonl"), format!("{}\n", answers.join("\n"))).unwrap();
    stapel(dir)
        .args(["findings", "triage", "criteria-answers.jsonl", "ABC-1"])
        .assert()
        .success();
    let second = pack_round(dir);
    assert_ne!(first, second);
    let (code, err) = import(dir, &record("CR2-1", "external", &first, "HIGH", "weaker"));
    assert_eq!(code, Some(2), "old round");
    assert!(
        err.contains(&format!("round: must be the current criteria round {second}")),
        "old round: {err}"
    );
    let (code, err) = import(dir, &record("CR2-2", "external", &second, "HIGH", "weaker"));
    assert_eq!((code, err.as_str()), (Some(0), ""), "new round");

    // No Spec change: refused for any round; the role still comes first.
    let repo = spec_ticket(FRAME, OLD_SPEC);
    let dir = repo.path();
    let (code, err) = import(dir, &record("CR3-1", "external", "c-000000000000", "LOW", "no departure found"));
    assert_eq!(code, Some(2), "no Spec change");
    assert!(err.contains(same), "no Spec change: {err}");
    let (code, err) = import(dir, &record("CR3-2", "reviewer", "c-000000000000", "LOW", "no departure found"));
    assert_eq!(code, Some(2), "no Spec change, role reviewer");
    assert!(err.contains(role), "no Spec change, role reviewer: {err}");

    // The other stages keep their rule: an unknown stage still names the list.
    let line = record("CR4-1", "external", "1", "LOW", "x").replace("criteria-review", "criteria");
    let (code, err) = import(dir, &line);
    assert_eq!(code, Some(2));
    assert!(err.contains("stage: must be one of spec-review"), "{err}");
}

/// A Plan of one step.
const ONE_STEP: &str = "Route: full, auto.\n\n1. One (AC-1).";

/// Commits everything with `subject`; `files` are written first.
fn commit(dir: &Path, files: &[(&str, &str)], subject: &str) {
    for (rel, text) in files {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    common::git_in(dir, &["add", "-A"]);
    common::git_in(dir, &["commit", "-q", "--allow-empty", "-m", subject]);
}

/// A RED and a GREEN commit of the step `n`.
fn build_step(dir: &Path, n: u32) {
    commit(
        dir,
        &[(
            &format!("crates/tiny/tests/t{n}.rs"),
            "#[test]\nfn t() {\n    assert!(true);\n}\n",
        )],
        &format!("ABC-1 step {n} RED: test"),
    );
    commit(
        dir,
        &[("crates/tiny/src/lib.rs", &format!("// step {n}\n"))],
        &format!("ABC-1 step {n} GREEN: code"),
    );
}

/// `spec_ticket` with the Spec `OLD_SPEC` and the Plan of one step, with step 1 built.
fn built_ticket() -> tempfile::TempDir {
    let repo = spec_ticket(FRAME, OLD_SPEC);
    commit(repo.path(), &[], "initial");
    build_step(repo.path(), 1);
    repo
}

fn next_text(dir: &Path) -> String {
    let out = stapel(dir).arg("next").assert().code(0).get_output().stdout.clone();
    String::from_utf8(out).unwrap()
}

/// The one action line of `stapel next`.
fn action_line(text: &str) -> String {
    let lines: Vec<&str> = text.lines().filter(|l| l.starts_with("next: ")).collect();
    assert_eq!(lines.len(), 1, "one action line in: {text}");
    lines[0].to_string()
}

/// Whether the guard allows a Write of `src/x.rs`.
fn write_allowed(dir: &Path) -> bool {
    let payload = serde_json::json!({
        "session_id": "test",
        "hook_event_name": "PreToolUse",
        "cwd": dir,
        "tool_name": "Write",
        "tool_input": { "file_path": dir.join("src/x.rs"), "content": "x" },
    });
    let out = stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .output()
        .unwrap();
    out.status.code() == Some(0)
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

/// `stapel findings <verb>` of the records `lines`, from a file outside the repository; then a commit.
fn put_records(dir: &Path, verb: &str, lines: &[serde_json::Value]) {
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("in.jsonl");
    let text: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    std::fs::write(&file, format!("{}\n", text.join("\n"))).unwrap();
    stapel(dir)
        .args(["findings", verb])
        .arg(&file)
        .arg("ABC-1")
        .assert()
        .success();
    commit(dir, &[], &format!("findings {verb}"));
}

/// A Criteria record of `round` with the given id, severity and claim.
fn criteria_record(id: &str, round: &str, severity: &str, claim: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id, "ticket": "ABC-1", "stage": "criteria-review", "round": round,
        "role": "external", "severity": severity, "promise": "inside", "claim": claim,
        "catchable_at": "spec", "fate": "open", "rule": "none"
    })
}

// AC-12
#[test]
fn asked_once_per_text() {
    let repo = built_ticket();
    let dir = repo.path();
    let ask = "next: criteria-review — stapel review start ABC-1 --stage criteria";

    // A change during the build: not asked before the last step.
    set_section(dir, "ABC-1", "Plan", &format!("{ONE_STEP}\n2. Two (AC-1)."));
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    commit(dir, &[], "the edits");
    let text = next_text(dir);
    assert_eq!(
        action_line(&text),
        "next: build-step step 2 — stapel brief ABC-1 2",
        "{text}"
    );

    // After the last step.
    build_step(dir, 2);
    let text = next_text(dir);
    assert_eq!(action_line(&text), ask, "{text}");

    // After the record: the next action follows.
    let first = round_of(dir);
    put_records(
        dir,
        "import",
        &[criteria_record("CR1-1", &first, "LOW", "no departure found")],
    );
    let text = next_text(dir);
    assert_eq!(
        action_line(&text),
        "next: code-review — stapel review start ABC-1 --round 1",
        "{text}"
    );

    // After a second change: the action comes back.
    set_section(
        dir,
        "ABC-1",
        "Spec",
        &NEW_SPEC.replace("does more.", "does much more."),
    );
    commit(dir, &[], "the second change");
    let text = next_text(dir);
    assert_eq!(action_line(&text), ask, "{text}");

    // A Spec put back to the Confirmed text: not asked.
    set_section(dir, "ABC-1", "Spec", OLD_SPEC);
    commit(dir, &[], "the Spec back");
    let text = next_text(dir);
    assert_eq!(
        action_line(&text),
        "next: code-review — stapel review start ABC-1 --round 1",
        "{text}"
    );
}

// AC-13
#[test]
fn rejected_change_waits() {
    let findings = ".stapel/tickets/ABC-1/findings.jsonl";
    let spec_path = ".stapel/tickets/ABC-1/ticket.md";
    let goes_on = "next: code-review — stapel review start ABC-1 --round 1";
    let asks = format!("next: ask-human — {findings}");
    let edit = format!("next: write-section Spec — {spec_path}");
    let triage = |fate: &str, extra: serde_json::Value| {
        let mut line = serde_json::json!({"id": "CR1-1", "ticket": "ABC-1", "fate": fate});
        for (k, v) in extra.as_object().unwrap() {
            line[k] = v.clone();
        }
        line
    };
    /// A ticket at its last step with a changed Spec and the record `severity` of the current round;
    /// the round and the repository.
    fn ready(severity: &str) -> (tempfile::TempDir, String) {
        let repo = built_ticket();
        let dir = repo.path();
        set_section(dir, "ABC-1", "Spec", NEW_SPEC);
        commit(dir, &[], "the Spec change");
        let round = round_of(dir);
        put_records(dir, "import", &[criteria_record("CR1-1", &round, severity, "weaker")]);
        (repo, round)
    }

    // MEDIUM and HIGH `open`: the person is asked and the guard denies code writes.
    for severity in ["HIGH", "MEDIUM"] {
        let (repo, round) = ready(severity);
        let dir = repo.path();
        let text = next_text(dir);
        assert_eq!(action_line(&text), asks, "{severity}: {text}");
        assert!(
            text.contains(&format!(
                "blocked: finding CR1-1 ({severity}, inside, criteria-review round {round}): open"
            )),
            "{severity}: {text}"
        );
        assert!(!write_allowed(dir), "{severity}: write denied");
    }

    // LOW `open`: the build goes on.
    let (repo, _) = ready("LOW");
    let dir = repo.path();
    let text = next_text(dir);
    assert_eq!(action_line(&text), goes_on, "LOW: {text}");
    assert!(write_allowed(dir), "LOW: write allowed");

    // Verdict `false`: the build goes on.
    let (repo, _) = ready("HIGH");
    let dir = repo.path();
    put_records(
        dir,
        "triage",
        &[triage(
            "open",
            serde_json::json!({"verdict": "false", "evidence": "the row is not weaker", "note": "checked"}),
        )],
    );
    let text = next_text(dir);
    assert_eq!(action_line(&text), goes_on, "verdict false: {text}");
    assert!(write_allowed(dir), "verdict false: write allowed");

    // `no-change` with a note: the build goes on.
    let (repo, _) = ready("HIGH");
    let dir = repo.path();
    put_records(dir, "triage", &[triage("no-change", serde_json::json!({"note": "not weaker"}))]);
    let text = next_text(dir);
    assert_eq!(action_line(&text), goes_on, "no-change: {text}");
    assert!(write_allowed(dir), "no-change: write allowed");

    // `patch`, `bad_plan` and `defer`: the Spec is to be written, the guard denies code writes.
    for fate in ["patch", "bad_plan", "defer"] {
        let (repo, _) = ready("HIGH");
        let dir = repo.path();
        put_records(dir, "triage", &[triage(fate, serde_json::json!({"note": "fix it"}))]);
        let text = next_text(dir);
        assert_eq!(action_line(&text), edit, "{fate}: {text}");
        assert!(
            text.contains(&format!("blocked: criteria finding CR1-1: {fate}")),
            "{fate}: {text}"
        );
        assert!(!write_allowed(dir), "{fate}: write denied");
    }

    // `patch`, then the edit: the round is a new one, the record stops nothing and the review is asked.
    let (repo, _) = ready("HIGH");
    let dir = repo.path();
    put_records(dir, "triage", &[triage("patch", serde_json::json!({"note": "fix it"}))]);
    set_section(dir, "ABC-1", "Spec", &NEW_SPEC.replace("does more.", "does much more."));
    commit(dir, &[], "the repair");
    let text = next_text(dir);
    assert_eq!(
        action_line(&text),
        "next: criteria-review — stapel review start ABC-1 --stage criteria",
        "after the edit: {text}"
    );
    assert!(write_allowed(dir), "after the edit: write allowed");

    // A MEDIUM `open` of an older round: it is unanswered, so the person is still asked.
    let (repo, _) = ready("MEDIUM");
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", &NEW_SPEC.replace("does more.", "does much more."));
    commit(dir, &[], "the second change");
    let text = next_text(dir);
    assert_eq!(action_line(&text), asks, "older round: {text}");
    assert!(!write_allowed(dir), "older round: write denied");

    // `stapel ok` in place of an edit: the Spec is the confirmed one, nothing waits.
    let (repo, _) = ready("HIGH");
    let dir = repo.path();
    put_records(dir, "triage", &[triage("patch", serde_json::json!({"note": "fix it"}))]);
    stapel(dir).args(["ok", "spec"]).assert().success();
    let text = next_text(dir);
    assert_eq!(action_line(&text), goes_on, "after ok: {text}");
    assert!(write_allowed(dir), "after ok: write allowed");
}

// AC-13
#[test]
fn unanswered_change_waits() {
    let findings = ".stapel/tickets/ABC-1/findings.jsonl";
    let asks = format!("next: ask-human — {findings}");
    let review = "next: criteria-review — stapel review start ABC-1 --stage criteria";
    let goes_on = "next: code-review — stapel review start ABC-1 --round 1";
    let again = NEW_SPEC.replace("does more.", "does much more.");
    let triage = |fate: &str| {
        serde_json::json!({"id": "CR1-1", "ticket": "ABC-1", "fate": fate, "note": "answered"})
    };
    /// A ticket at its last step with a changed Spec and the record `severity` of its round; the round
    /// and the repository.
    fn ready(severity: &str) -> (tempfile::TempDir, String) {
        let repo = built_ticket();
        let dir = repo.path();
        set_section(dir, "ABC-1", "Spec", NEW_SPEC);
        commit(dir, &[], "the Spec change");
        let round = round_of(dir);
        put_records(dir, "import", &[criteria_record("CR1-1", &round, severity, "weaker")]);
        (repo, round)
    }

    // A HIGH and a MEDIUM `open` of an older round after another criterion changed: the person is asked,
    // the guard denies, and no new pack is asked.
    for severity in ["HIGH", "MEDIUM"] {
        let (repo, round) = ready(severity);
        let dir = repo.path();
        set_section(dir, "ABC-1", "Spec", &again);
        commit(dir, &[], "the second change");
        let text = next_text(dir);
        assert_eq!(action_line(&text), asks, "{severity}: {text}");
        assert!(
            text.contains(&format!(
                "blocked: finding CR1-1 ({severity}, inside, criteria-review round {round}): open"
            )),
            "{severity}: {text}"
        );
        assert!(!write_allowed(dir), "{severity}: write denied");

        // The triage with a note frees it: the new review is asked.
        put_records(dir, "triage", &[triage("no-change")]);
        let text = next_text(dir);
        assert_eq!(action_line(&text), review, "{severity} answered: {text}");
        assert!(write_allowed(dir), "{severity} answered: write allowed");
    }

    // The Spec put back to the Confirmed text frees it.
    let (repo, _) = ready("HIGH");
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", &again);
    commit(dir, &[], "the second change");
    let text = next_text(dir);
    assert_eq!(action_line(&text), asks, "before the put back: {text}");
    set_section(dir, "ABC-1", "Spec", OLD_SPEC);
    commit(dir, &[], "the Spec back");
    let text = next_text(dir);
    assert_eq!(action_line(&text), goes_on, "put back: {text}");
    assert!(write_allowed(dir), "put back: write allowed");

    // A LOW `open`, a `patch` and a `no-change` of an older round stop nothing.
    let (repo, _) = ready("LOW");
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", &again);
    commit(dir, &[], "the second change");
    let text = next_text(dir);
    assert_eq!(action_line(&text), review, "LOW: {text}");
    assert!(write_allowed(dir), "LOW: write allowed");
    for fate in ["patch", "no-change"] {
        let (repo, _) = ready("HIGH");
        let dir = repo.path();
        put_records(dir, "triage", &[triage(fate)]);
        set_section(dir, "ABC-1", "Spec", &again);
        commit(dir, &[], "the second change");
        let text = next_text(dir);
        assert_eq!(action_line(&text), review, "{fate}: {text}");
        assert!(write_allowed(dir), "{fate}: write allowed");
    }

    // A second triage after `patch` with no note is refused, and nothing is written.
    let (repo, _) = ready("HIGH");
    let dir = repo.path();
    put_records(dir, "triage", &[triage("patch")]);
    let before = common::read(dir, findings);
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("in.jsonl");
    let line = serde_json::json!({"id": "CR1-1", "ticket": "ABC-1", "fate": "no-change"});
    std::fs::write(&file, format!("{line}\n")).unwrap();
    let out = stapel(dir)
        .args(["findings", "triage"])
        .arg(&file)
        .arg("ABC-1")
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "second triage: {err}");
    assert!(
        err.contains("note: missing; a finding for the person needs the person's answer"),
        "second triage: {err}"
    );
    assert_eq!(common::read(dir, findings), before, "a refusal appends nothing");
}

// AC-11
#[test]
fn import_is_unanswered() {
    /// The Criteria record `line` of the current round, as `findings import` of ABC-1 reads it: the code
    /// and the stderr.
    fn import(dir: &Path, line: &serde_json::Value) -> (Option<i32>, String) {
        let outside = tempfile::tempdir().unwrap();
        let file = outside.path().join("in.jsonl");
        std::fs::write(&file, format!("{line}\n")).unwrap();
        let out = stapel(dir)
            .args(["findings", "import"])
            .arg(&file)
            .arg("ABC-1")
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
    let fate = "fate: must be open for the stage criteria-review";
    let verdict = "verdict: not allowed in an import of the stage criteria-review";
    let repo = spec_ticket(FRAME, OLD_SPEC);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    let round = round_of(dir);
    let before = snapshot(dir);
    let with = |key: &str, value: serde_json::Value| {
        let mut line = criteria_record("CR1-1", &round, "HIGH", "weaker");
        line[key] = value;
        line
    };
    let mut line = with("fate", serde_json::json!("no-change"));
    line["note"] = serde_json::json!("not weaker");
    let mut cases = vec![
        ("no-change", line, fate),
        ("defer", with("fate", serde_json::json!("defer")), fate),
    ];
    let mut false_verdict = with("verdict", serde_json::json!("false"));
    false_verdict["evidence"] = serde_json::json!("the row is not weaker");
    cases.push(("verdict false", false_verdict, verdict));
    // The round checks come first.
    let mut wrong = with("fate", serde_json::json!("defer"));
    wrong["round"] = serde_json::json!("c-000000000000");
    cases.push((
        "wrong round and fate",
        wrong,
        "round: must be the current criteria round",
    ));
    for (name, line, text) in cases {
        let (code, err) = import(dir, &line);
        assert_eq!(code, Some(2), "{name}: {err}");
        assert!(err.contains(text), "{name}: {err}");
        assert_eq!(snapshot(dir), before, "{name}: files changed");
    }

    // No Spec change: the round check still comes before the fate.
    let repo = spec_ticket(FRAME, OLD_SPEC);
    let dir = repo.path();
    let mut line = criteria_record("CR2-1", "c-000000000000", "HIGH", "weaker");
    line["fate"] = serde_json::json!("defer");
    let (code, err) = import(dir, &line);
    assert_eq!(code, Some(2), "no Spec change: {err}");
    assert!(
        err.contains("round: the Spec did not change since confirmed"),
        "no Spec change: {err}"
    );
}

// AC-13
#[test]
fn ok_answers_older_records() {
    let findings = ".stapel/tickets/ABC-1/findings.jsonl";
    let asks = format!("next: ask-human — {findings}");
    let review = "next: criteria-review — stapel review start ABC-1 --stage criteria";
    let again = NEW_SPEC.replace("does more.", "does much more.");
    let third = NEW_SPEC.replace("does more.", "does even more.");
    /// A built ticket with the changed Spec, the HIGH `open` record `CR1-1` of its round imported, and
    /// the Spec confirmed by `stapel ok spec` with no other change; the repository.
    fn answered() -> tempfile::TempDir {
        let repo = built_ticket();
        let dir = repo.path();
        set_section(dir, "ABC-1", "Spec", NEW_SPEC);
        commit(dir, &[], "the Spec change");
        let round = round_of(dir);
        put_records(dir, "import", &[criteria_record("CR1-1", &round, "HIGH", "weaker")]);
        stapel(dir).args(["ok", "spec"]).assert().success();
        commit(dir, &[], "ok");
        repo
    }

    // A HIGH `open` record, then `stapel ok`, then another criterion changed: no question, the guard
    // allows, and a new pack is written.
    let repo = answered();
    let dir = repo.path();
    let stored = common::read(dir, findings);
    assert!(
        stored.contains("\"confirmed_spec\":\""),
        "the import marks the Confirmed Spec: {stored}"
    );
    set_section(dir, "ABC-1", "Spec", &again);
    commit(dir, &[], "the second change");
    let text = next_text(dir);
    assert_eq!(action_line(&text), review, "after ok: {text}");
    assert!(write_allowed(dir), "after ok: write allowed");
    let second = round_of(dir);

    // The same with a record imported after the ok: it waits.
    put_records(dir, "import", &[criteria_record("CR2-1", &second, "HIGH", "weaker")]);
    set_section(dir, "ABC-1", "Spec", &third);
    commit(dir, &[], "the third change");
    let text = next_text(dir);
    assert_eq!(action_line(&text), asks, "after the ok: {text}");
    assert!(
        text.contains(&format!(
            "blocked: finding CR2-1 (HIGH, inside, criteria-review round {second}): open"
        )),
        "after the ok: {text}"
    );
    assert!(!write_allowed(dir), "after the ok: write denied");

    // A new confirmation of the Description only: the Spec hash is the same, the record goes on waiting.
    stapel(dir).args(["ok", "description"]).assert().success();
    let text = next_text(dir);
    assert_eq!(action_line(&text), asks, "Description confirmed: {text}");
    assert!(!write_allowed(dir), "Description confirmed: write denied");

    // A record without the mark waits: the mark is taken off the record of the older round.
    let repo = built_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    commit(dir, &[], "the Spec change");
    let round = round_of(dir);
    put_records(dir, "import", &[criteria_record("CR1-1", &round, "HIGH", "weaker")]);
    let stored = common::read(dir, findings);
    let lines: Vec<String> = stored
        .lines()
        .map(|l| {
            let mut v: serde_json::Value = serde_json::from_str(l).unwrap();
            v.as_object_mut().unwrap().remove("confirmed_spec");
            v.to_string()
        })
        .collect();
    commit(dir, &[(findings, &format!("{}\n", lines.join("\n")))], "no mark");
    stapel(dir).args(["ok", "spec"]).assert().success();
    set_section(dir, "ABC-1", "Spec", &again);
    commit(dir, &[], "the second change");
    let text = next_text(dir);
    assert_eq!(action_line(&text), asks, "no mark: {text}");
    assert!(!write_allowed(dir), "no mark: write denied");

    // The field is written by `stapel`, not by the file.
    let repo = built_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    let round = round_of(dir);
    let mut line = criteria_record("CR1-1", &round, "HIGH", "weaker");
    line["confirmed_spec"] = serde_json::json!("0000");
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("in.jsonl");
    std::fs::write(&file, format!("{line}\n")).unwrap();
    let before = snapshot(dir);
    let out = stapel(dir)
        .args(["findings", "import"])
        .arg(&file)
        .arg("ABC-1")
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "input field: {err}");
    assert!(
        err.contains("confirmed_spec: written by stapel, not by the file"),
        "input field: {err}"
    );
    assert_eq!(snapshot(dir), before, "input field: files changed");
}

/// The count of the confirmations of the Spec in the `state.json` of ABC-1.
fn spec_confirmations(dir: &Path) -> u64 {
    common::state_json(dir, "ABC-1")["confirmations"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["section"] == "spec")
        .count() as u64
}

/// Replaces each record of the `findings.jsonl` of ABC-1 by `edit` of it; then a commit.
fn edit_records(dir: &Path, edit: impl Fn(&mut serde_json::Map<String, serde_json::Value>)) {
    let findings = ".stapel/tickets/ABC-1/findings.jsonl";
    let lines: Vec<String> = common::read(dir, findings)
        .lines()
        .map(|l| {
            let mut v: serde_json::Value = serde_json::from_str(l).unwrap();
            edit(v.as_object_mut().unwrap());
            v.to_string()
        })
        .collect();
    commit(dir, &[(findings, &format!("{}\n", lines.join("\n")))], "edited records");
}

/// A built ticket with the Spec changed to `NEW_SPEC` and the HIGH `open` record `CR1-1` of its round
/// imported; the repository, the Spec still not confirmed.
fn imported_ticket() -> tempfile::TempDir {
    let repo = built_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    commit(dir, &[], "the Spec change");
    let round = round_of(dir);
    put_records(dir, "import", &[criteria_record("CR1-1", &round, "HIGH", "weaker")]);
    repo
}

/// `imported_ticket` with `NEW_SPEC` confirmed and then `OLD_SPEC` confirmed again: the texts A, B and A
/// confirmed, the record imported between A and B; the repository.
fn confirmed_again() -> tempfile::TempDir {
    let repo = imported_ticket();
    let dir = repo.path();
    stapel(dir).args(["ok", "spec"]).assert().success();
    commit(dir, &[], "B confirmed");
    set_section(dir, "ABC-1", "Spec", OLD_SPEC);
    commit(dir, &[], "the Spec back");
    stapel(dir).args(["ok", "spec"]).assert().success();
    commit(dir, &[], "A confirmed again");
    repo
}

// AC-10
#[test]
fn earlier_text_confirmed_again() {
    let findings = ".stapel/tickets/ABC-1/findings.jsonl";
    let asks = format!("next: ask-human — {findings}");
    let review = "next: criteria-review — stapel review start ABC-1 --stage criteria";
    let repo = confirmed_again();
    let dir = repo.path();
    assert_eq!(spec_confirmations(dir), 3, "A, B and A confirmed");

    // Another criterion changed: the record of the first text answers nothing more, so no question
    // (fails at RED here: the record carries the hash of A, which is the latest hash again).
    set_section(dir, "ABC-1", "Spec", &NEW_SPEC.replace("does more.", "does much more."));
    commit(dir, &[], "another change");
    let text = next_text(dir);
    assert_ne!(action_line(&text), asks, "asked again: {text}");
    assert_eq!(action_line(&text), review, "{text}");
    assert!(write_allowed(dir), "write allowed");
}

// AC-11
#[test]
fn mark_is_a_count() {
    let findings = ".stapel/tickets/ABC-1/findings.jsonl";
    let asks = format!("next: ask-human — {findings}");
    let review = "next: criteria-review — stapel review start ABC-1 --stage criteria";
    let again = NEW_SPEC.replace("does more.", "does much more.");

    // One confirmation: the record has the count 1 (fails at RED here: no such field) and the hash.
    let repo = imported_ticket();
    let dir = repo.path();
    assert_eq!(spec_confirmations(dir), 1);
    let stored: serde_json::Value =
        serde_json::from_str(common::read(dir, findings).lines().next().unwrap()).unwrap();
    assert_eq!(stored["spec_confirmation"], serde_json::json!(1), "{stored}");
    assert!(stored["confirmed_spec"].is_string(), "{stored}");

    // Three confirmations.
    let repo = built_ticket();
    let dir = repo.path();
    for _ in 0..2 {
        stapel(dir).args(["ok", "spec"]).assert().success();
    }
    assert_eq!(spec_confirmations(dir), 3);
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    let round = round_of(dir);
    put_records(dir, "import", &[criteria_record("CR1-1", &round, "HIGH", "weaker")]);
    let stored: serde_json::Value =
        serde_json::from_str(common::read(dir, findings).lines().next().unwrap()).unwrap();
    assert_eq!(stored["spec_confirmation"], serde_json::json!(3), "{stored}");

    // The field in the file: exit 2 and nothing is written.
    let repo = built_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    let round = round_of(dir);
    let mut line = criteria_record("CR1-1", &round, "HIGH", "weaker");
    line["spec_confirmation"] = serde_json::json!(1);
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("in.jsonl");
    std::fs::write(&file, format!("{line}\n")).unwrap();
    let before = snapshot(dir);
    let out = stapel(dir)
        .args(["findings", "import"])
        .arg(&file)
        .arg("ABC-1")
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "input field: {err}");
    assert!(
        err.contains("spec_confirmation: written by stapel, not by the file"),
        "input field: {err}"
    );
    assert_eq!(snapshot(dir), before, "input field: files changed");

    // The stored mark decides alone when both marks are there; a record without it, or with a value that
    // is no whole number, is judged by `confirmed_spec`. The texts A, B and A confirmed: the hash of the
    // record is the latest hash, the count of the record is 1 and the count now is 3.
    type Edit = fn(&mut serde_json::Map<String, serde_json::Value>);
    let cases: [(&str, Edit, bool); 5] = [
        ("the count of the import", |_| {}, false),
        ("the count now", |m| { m.insert("spec_confirmation".into(), serde_json::json!(3)); }, true),
        ("no count", |m| { m.remove("spec_confirmation"); }, true),
        ("no whole number", |m| { m.insert("spec_confirmation".into(), serde_json::json!("x")); }, true),
        (
            "a count now and another hash",
            |m| {
                m.insert("spec_confirmation".into(), serde_json::json!(3));
                m.insert("confirmed_spec".into(), serde_json::json!("0000"));
            },
            true,
        ),
    ];
    for (name, edit, waits) in cases {
        let repo = confirmed_again();
        let dir = repo.path();
        edit_records(dir, edit);
        set_section(dir, "ABC-1", "Spec", &again);
        commit(dir, &[], "another change");
        let text = next_text(dir);
        let want = if waits { asks.as_str() } else { review };
        assert_eq!(action_line(&text), want, "{name}: {text}");
        assert_eq!(write_allowed(dir), !waits, "{name}: write");
    }
}

/// `findings import` of the records `lines`, from a file outside the repository: the exit code, the
/// stderr and whether any file of the repository changed.
fn import_lines(dir: &Path, lines: &[serde_json::Value]) -> (Option<i32>, String, bool) {
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("in.jsonl");
    let text: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    std::fs::write(&file, format!("{}\n", text.join("\n"))).unwrap();
    let before = snapshot(dir);
    let out = stapel(dir)
        .args(["findings", "import"])
        .arg(&file)
        .arg("ABC-1")
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        snapshot(dir) != before,
    )
}

// AC-8
#[test]
fn changes_are_checked() {
    let form = "changes: must be a list of AC-<n> or rest";
    // Only AC-1 changes, so `rest` and every other criterion did not change in this round.
    let one = OLD_SPEC.replace("THE command does it.", "THE command does it, always.");
    let repo = spec_ticket(FRAME, &one);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", &one.replace("always", "twice"));
    // The ticket holds the Spec `one` as confirmed; the current Spec differs in AC-1 only.
    let round = round_of(dir);
    let with = |id: &str, severity: &str, changes: serde_json::Value| {
        let mut r = criteria_record(id, &round, severity, "weaker");
        r["changes"] = changes;
        r
    };
    let refused = |name: &str, severity: &str, changes: serde_json::Value, want: &str| {
        let (code, err, changed) = import_lines(dir, &[with("CR1-9", severity, changes)]);
        assert_eq!(code, Some(2), "{name}: {err}");
        assert!(err.contains(want), "{name}: {err}");
        assert!(!changed, "{name}: files changed");
    };
    for severity in ["HIGH", "LOW"] {
        // The form of the whole list.
        refused("a text", severity, serde_json::json!("AC-1"), form);
        refused("an empty list", severity, serde_json::json!([]), form);
        refused("AC-x", severity, serde_json::json!(["AC-x"]), form);
        refused("a name twice", severity, serde_json::json!(["AC-1", "AC-1"]), form);
        refused("no text", severity, serde_json::json!([1]), form);
        // The form comes before the first name that did not change.
        refused("AC-x after a change", severity, serde_json::json!(["AC-1", "AC-x"]), form);
        refused("AC-x before an unchanged name", severity, serde_json::json!(["AC-x", "AC-2"]), form);
        // The first name that did not change.
        let none = |name: &str| format!("changes: {name} did not change in this round");
        refused("a criterion with no change", severity, serde_json::json!(["AC-2"]), &none("AC-2"));
        refused("rest with no change", severity, serde_json::json!(["rest"]), &none("rest"));
        refused("a changed and an unchanged name", severity, serde_json::json!(["AC-1", "AC-2"]), &none("AC-2"));
        refused("two unchanged names", severity, serde_json::json!(["rest", "AC-3"]), &none("rest"));
    }

    // A good list: taken, also for a LOW record.
    let (code, err, _) = import_lines(dir, &[with("CR1-1", "HIGH", serde_json::json!(["AC-1"]))]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "a HIGH record with a good list");
    let (code, err, _) = import_lines(dir, &[with("CR1-2", "LOW", serde_json::json!(["AC-1"]))]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "a LOW record with a good list");

    // `rest` and an added criterion are Changes of a round too: NEW_SPEC changes AC-1, adds AC-4 and
    // changes a Term.
    let repo = spec_ticket(FRAME, OLD_SPEC);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    let round = round_of(dir);
    let mut record = criteria_record("CR2-1", &round, "MEDIUM", "outside");
    record["changes"] = serde_json::json!(["AC-1", "AC-4", "rest"]);
    let (code, err, _) = import_lines(dir, &[record]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "AC-1, AC-4 and rest");
}

// AC-16
#[test]
fn changes_are_of_one_stage() {
    let repo = spec_ticket(FRAME, OLD_SPEC);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    let only = "changes: only the stage criteria-review has it";
    for stage in ["code-review", "spec-review"] {
        let record = |id: &str| {
            serde_json::json!({
                "v": 1, "id": id, "ticket": "ABC-1", "stage": stage, "round": 1,
                "role": "reviewer", "severity": "HIGH", "promise": "inside",
                "claim": format!("claim of {id}"), "catchable_at": "code", "fate": "open"
            })
        };
        // The record is good without the field.
        let (code, err, _) = import_lines(dir, &[record(&format!("{stage}-1"))]);
        assert_eq!((code, err.as_str()), (Some(0), ""), "{stage}: no field");
        // With the field, a list that is good for the stage criteria-review or not: refused, nothing written.
        for (name, changes) in [("a good list", serde_json::json!(["AC-1"])), ("a text", serde_json::json!("x"))] {
            let mut bad = record(&format!("{stage}-2"));
            bad["changes"] = changes;
            let (code, err, changed) = import_lines(dir, &[bad]);
            assert_eq!(code, Some(2), "{stage}, {name}: {err}");
            assert!(err.contains(only), "{stage}, {name}: {err}");
            assert!(!changed, "{stage}, {name}: files changed");
        }
    }
}

// AC-13
#[test]
fn pack_names_the_first_id() {
    let findings = ".stapel/tickets/ABC-1/findings.jsonl";
    let repo = spec_ticket(FRAME, OLD_SPEC);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    // The second line of the pack for the ids in `findings.jsonl` (none: no file).
    let first_id_line = |ids: Option<&[(&str, &str)]>| -> String {
        let path = dir.join(findings);
        match ids {
            None => {
                let _ = std::fs::remove_file(&path);
            }
            Some(ids) => {
                let lines: Vec<String> = ids
                    .iter()
                    .map(|(stage, id)| {
                        serde_json::json!({
                            "v": 1, "id": id, "ticket": "ABC-1", "stage": stage, "round": 1,
                            "role": "reviewer", "severity": "LOW", "promise": "inside",
                            "claim": format!("claim of {id}"), "catchable_at": "code",
                            "fate": "open"
                        })
                        .to_string()
                    })
                    .collect();
                std::fs::write(&path, format!("{}\n", lines.join("\n"))).unwrap();
            }
        }
        stapel(dir)
            .args(["review", "start", "ABC-1", "--stage", "criteria"])
            .assert()
            .success();
        common::read(dir, PACK).lines().nth(1).unwrap().to_string()
    };
    let cr = "criteria-review";
    let cases: Vec<(&str, Option<Vec<(&str, &str)>>, &str)> = vec![
        ("no file", None, "CR1"),
        ("CR1 and CR3", Some(vec![(cr, "CR1"), (cr, "CR3")]), "CR4"),
        (
            "other forms only",
            Some(vec![("code-review", "CR1R-1"), ("spec-review", "SR1-2")]),
            "CR1",
        ),
        ("CR9 and CR10", Some(vec![(cr, "CR9"), (cr, "CR10")]), "CR11"),
        (
            "CR999999 and CR1000000",
            Some(vec![(cr, "CR999999"), (cr, "CR1000000")]),
            "CR1000000",
        ),
        (
            "a number above 64 bits",
            Some(vec![(cr, "CR2"), (cr, "CR99999999999999999999999")]),
            "CR3",
        ),
        (
            "only a number of 1000000 or more",
            Some(vec![(cr, "CR1000000"), (cr, "CR99999999999999999999999")]),
            "CR1",
        ),
        (
            "ids of every stage, other forms passed over",
            Some(vec![
                ("code-review", "CR5"),
                (cr, "CR2-1"),
                (cr, "CR7x"),
                (cr, "cr8"),
                (cr, "CR"),
                (cr, "CR+9"),
            ]),
            "CR6",
        ),
    ];
    for (name, ids, want) in cases {
        let line = first_id_line(ids.as_deref());
        assert_eq!(line, format!("first id: {want}"), "{name}");
    }
}

/// `OLD_SPEC` with AC-1 changed to the `word`.
fn ac1(word: &str) -> String {
    OLD_SPEC.replace("THE command does it.", &format!("THE command does it, {word}."))
}

/// `OLD_SPEC` with AC-3 changed.
fn ac3() -> String {
    OLD_SPEC.replace("does more.", "does much more.")
}

/// `OLD_SPEC` with AC-1 and AC-3 changed.
fn ac1_and_ac3(word: &str) -> String {
    ac1(word).replace("does more.", "does much more.")
}

/// A built ticket whose Spec is `first` (not confirmed) with the HIGH `open` record `CR1-1` of its round
/// that names `changes` (none: the field is left out); the repository.
fn reported(first: &str, changes: Option<&[&str]>) -> tempfile::TempDir {
    let repo = built_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", first);
    commit(dir, &[], "the Spec change");
    let round = round_of(dir);
    let mut record = criteria_record("CR1-1", &round, "HIGH", "weaker");
    if let Some(changes) = changes {
        record["changes"] = serde_json::json!(changes);
    }
    put_records(dir, "import", &[record]);
    repo
}

/// Sets the Spec to `spec` and commits.
fn spec_now(dir: &Path, spec: &str) {
    set_section(dir, "ABC-1", "Spec", spec);
    commit(dir, &[], "the Spec edit");
}

/// Asserts that the record `CR1-1` waits: the person is asked, it is named as blocked, the guard denies.
fn assert_waits(dir: &Path, what: &str) {
    let findings = ".stapel/tickets/ABC-1/findings.jsonl";
    let text = next_text(dir);
    assert_eq!(action_line(&text), format!("next: ask-human — {findings}"), "{what}: {text}");
    assert!(text.contains("blocked: finding CR1-1 (HIGH"), "{what}: {text}");
    assert!(!write_allowed(dir), "{what}: write denied");
}

/// Asserts that the record `CR1-1` stops nothing: the new review is asked, the guard allows.
fn assert_asks_nothing(dir: &Path, what: &str) {
    let review = "next: criteria-review — stapel review start ABC-1 --stage criteria";
    let text = next_text(dir);
    assert_eq!(action_line(&text), review, "{what}: {text}");
    assert!(!text.contains("CR1-1"), "{what}: {text}");
    assert!(write_allowed(dir), "{what}: write allowed");
}

// AC-7
#[test]
fn put_back_change_asks_nothing() {
    // AC-1 reported, then put back while AC-3 stays changed: the record asks nothing.
    let repo = reported(&ac1_and_ac3("always"), Some(&["AC-1"]));
    let dir = repo.path();
    assert_waits(dir, "before the put back");
    spec_now(dir, &ac3());
    assert_asks_nothing(dir, "AC-1 put back");

    // AC-1 changed again later: the record waits again.
    spec_now(dir, &ac1_and_ac3("again"));
    assert_waits(dir, "AC-1 changed again");

    // AC-1 worded in a third way at once: it waits.
    let repo = reported(&ac1("always"), Some(&["AC-1"]));
    let dir = repo.path();
    spec_now(dir, &ac1("twice"));
    assert_waits(dir, "AC-1 worded in a third way");

    // The whole Spec put back, AC-3 changed later.
    let repo = reported(&ac1("always"), Some(&["AC-1"]));
    let dir = repo.path();
    spec_now(dir, OLD_SPEC);
    spec_now(dir, &ac3());
    assert_asks_nothing(dir, "the whole Spec put back");

    // Two names, one put back: the record waits while the other one is a change of the round.
    let repo = reported(&ac1_and_ac3("always"), Some(&["AC-1", "AC-3"]));
    let dir = repo.path();
    spec_now(dir, &ac3());
    assert_waits(dir, "two names, one put back");

    // `rest`: reported with a Term change, then put back while AC-3 changed.
    let term = OLD_SPEC.replace("  happens.\n", "  happens twice.\n");
    assert_ne!(term, OLD_SPEC);
    let repo = reported(&term, Some(&["rest"]));
    let dir = repo.path();
    spec_now(dir, &ac3());
    assert_asks_nothing(dir, "rest put back");
    spec_now(dir, &term.replace("does more.", "does much more."));
    assert_waits(dir, "rest changed again");

    // An added criterion reported and taken out again.
    let added = format!(
        "{OLD_SPEC}\n| AC-4 | WHEN a fourth thing happens THE command does it too. | `next::t_four` |"
    );
    let repo = reported(&added, Some(&["AC-4"]));
    let dir = repo.path();
    spec_now(dir, &ac3());
    assert_asks_nothing(dir, "added criterion taken out");

    // A reported criterion that is then removed: it is still a Change of the round.
    let repo = reported(&ac1("always"), Some(&["AC-1"]));
    let dir = repo.path();
    let removed: String = ac3()
        .lines()
        .filter(|l| !l.starts_with("| AC-1 "))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!removed.contains("AC-1"));
    // The unit of the rule: the removed criterion is a Change of the round, so the name stays in it.
    let changes = stapel_core::contract::round_changes(OLD_SPEC, &removed);
    assert!(changes.contains(&"AC-1".to_string()), "round changes: {changes:?}");
    // The record itself: while a confirmed criterion is removed the ticket may wait for `stapel ok`
    // first, but the unanswered record stays named in what `stapel next` prints.
    spec_now(dir, &removed);
    let text = next_text(dir);
    assert!(text.contains("CR1-1"), "removed criterion: {text}");
}

// AC-9
#[test]
fn record_without_changes_waits() {
    // AC-1 reported with no `changes` and put back while AC-3 stays changed: the record waits.
    let repo = reported(&ac1_and_ac3("always"), None);
    let dir = repo.path();
    spec_now(dir, &ac3());
    assert_waits(dir, "no changes, AC-1 put back");

    // The whole Spec put back, AC-3 changed later: the record waits.
    let repo = reported(&ac1("always"), None);
    let dir = repo.path();
    spec_now(dir, OLD_SPEC);
    spec_now(dir, &ac3());
    assert_waits(dir, "no changes, the whole Spec put back");
}
