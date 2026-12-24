//! STP-80, step 11: at the level `spec` an unreadable `findings.jsonl` or a Frame without its required
//! parts gives no build permit.

mod common;

use common::{repo_with_ticket, set_section, stapel};
use std::path::Path;

const FRAME: &str = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                     **Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                     **Promise (closed list).** One item.\n\n**Size.** Small.";

const SPEC: &str = "| № | Criterion | Test |\n|---|---|---|\n\
                    | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |";

const PLAN: &str = "Route: full, auto.\n\n1. One (AC-1).";

/// A ticket at the level `spec` with a Description section holding `frame`; nothing is confirmed.
fn unconfirmed_ticket(frame: &str) -> tempfile::TempDir {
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
    text = text.replacen("[\"spec\", \"design\"", "[\"description\", \"spec\", \"design\"", 1);
    text.push_str("\n[process]\ndialogs = \"spec\"\n");
    std::fs::write(&toml, text).unwrap();
    set_section(dir, "ABC-1", "Description", frame);
    set_section(dir, "ABC-1", "Spec", SPEC);
    set_section(dir, "ABC-1", "Plan", PLAN);
    repo
}

/// The stderr of the hook for a Write of `src/x.rs`, and whether the guard allowed it.
fn write_of(dir: &Path) -> (bool, String) {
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
    (
        out.status.code() == Some(0),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn confirm(dir: &Path, sections: &[&str]) {
    for s in sections {
        stapel(dir).args(["ok", s]).assert().success();
    }
}

const FINDINGS: &str = ".stapel/tickets/ABC-1/findings.jsonl";

// AC-28: at the level `spec` a `findings.jsonl` that cannot be read, or has a line that is no record,
// gives no build permit; the denial names the line or the error.
#[test]
fn broken_findings_stop_the_build() {
    let repo = unconfirmed_ticket(FRAME);
    let dir = repo.path();
    confirm(dir, &["description", "spec", "design", "proof", "plan"]);
    let path = dir.join(FINDINGS);
    let good = "{\"v\":1,\"id\":\"R1\",\"ticket\":\"ABC-1\",\"stage\":\"code-review\"}\n";

    // No file: the permit stays.
    assert!(write_of(dir).0, "no findings.jsonl: the build is allowed");
    // A good record: the permit stays.
    std::fs::write(&path, good).unwrap();
    assert!(write_of(dir).0, "a good record: the build is allowed");

    // A cut line, and a line that is no object.
    for (name, text) in [
        ("cut line", format!("{good}{{\"v\":1,\"id\":\n")),
        ("no object", format!("{good}[1, 2]\n")),
    ] {
        std::fs::write(&path, text).unwrap();
        let (allowed, stderr) = write_of(dir);
        assert!(!allowed, "{name}: the build is allowed");
        assert!(
            stderr.contains("findings.jsonl of ABC-1 cannot be read: line 2: "),
            "{name}: {stderr}"
        );
        assert!(stderr.contains("; the person repairs it"), "{name}: {stderr}");
    }

    // No permission to read.
    std::fs::write(&path, good).unwrap();
    std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o000)).unwrap();
    let (allowed, stderr) = write_of(dir);
    std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o644)).unwrap();
    assert!(!allowed, "no permission: the build is allowed");
    assert!(
        stderr.contains("findings.jsonl of ABC-1 cannot be read: "),
        "no permission: {stderr}"
    );
    assert!(stderr.contains("; the person repairs it"), "{stderr}");

    // The level `all`: as today, the broken file gives no denial.
    let all = repo_with_ticket();
    let dir = all.path();
    for s in ["spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    std::fs::write(dir.join(FINDINGS), "{\"v\":1,\"id\":\n").unwrap();
    let (allowed, stderr) = write_of(dir);
    assert!(allowed, "the level all: {stderr}");
}

// AC-29: at the level `spec` a Description with no promise or two promises gives no build permit, also
// when the Plan has no confirmation; a good Frame and the level `close` keep the permit.
#[test]
fn broken_frame_stops_the_build() {
    let promise = "**Promise (closed list).** One item.\n\n";
    let none = FRAME.replace(promise, "");
    let twice = FRAME.replace(promise, &format!("{promise}{promise}"));
    assert_ne!(none, FRAME);
    assert_ne!(twice, FRAME);
    let before_plan = ["description", "spec", "design", "proof"];

    for (name, frame) in [("no promise", &none), ("two promises", &twice)] {
        let repo = unconfirmed_ticket(frame);
        let dir = repo.path();
        confirm(dir, &before_plan);
        let (allowed, stderr) = write_of(dir);
        assert!(!allowed, "{name}: the Plan is not confirmed, the build is allowed");
        assert!(stderr.contains("ABC-1"), "{name}: {stderr}");

        // The level `close` keeps its rules.
        let toml = dir.join(".stapel/stapel.toml");
        let text = std::fs::read_to_string(&toml).unwrap();
        std::fs::write(&toml, common::replace_process_table(&text, Some("close"))).unwrap();
        let (allowed, stderr) = write_of(dir);
        assert!(allowed, "{name}: the level close: {stderr}");
    }

    // A good Frame with the Plan not confirmed keeps the permit.
    let repo = unconfirmed_ticket(FRAME);
    let dir = repo.path();
    confirm(dir, &before_plan);
    let (allowed, stderr) = write_of(dir);
    assert!(allowed, "a good Frame: {stderr}");
}
