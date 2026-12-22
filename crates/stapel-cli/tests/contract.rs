//! STP-75: the contract of a ticket at the level `spec`.

mod common;

use common::{repo_with_ticket, set_section, stapel};
use std::path::Path;

const FRAME: &str = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                     **Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                     **Promise (closed list).** One item.\n\n**Size.** Small.";

const SPEC: &str = "| № | Criterion | Test |\n|---|---|---|\n\
                    | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |";

/// A ticket at the level `spec` with a Description section, every section confirmed once and the
/// Plan `plan`.
fn spec_ticket(plan: &str) -> tempfile::TempDir {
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
    set_section(dir, "ABC-1", "Description", FRAME);
    set_section(dir, "ABC-1", "Spec", SPEC);
    set_section(dir, "ABC-1", "Plan", plan);
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    repo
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

/// The lines of `stapel status` that start with `waiting for:` or `build:`.
fn status_lines(dir: &Path) -> Vec<String> {
    let out = stapel(dir).arg("status").output().unwrap();
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .filter(|l| l.starts_with("waiting for:") || l.starts_with("build:"))
        .map(str::to_string)
        .collect()
}

// AC-3
#[test]
fn permit_holds() {
    for plan in [
        "Route: full, auto.\n\n1. One (AC-1).",
        "Route: light, auto.\n\n1. One (AC-1).",
    ] {
        let edits: [(&str, String); 5] = [
            ("Spec", SPEC.replace("does it.", "does it, changed.")),
            ("Design", "The design, changed.".to_string()),
            ("Proof", "The proof, changed.".to_string()),
            ("Plan", format!("{plan}\n2. Two (AC-1).")),
            ("Description", FRAME.replace("Small.", "Large.")),
        ];
        for (title, body) in edits {
            let repo = spec_ticket(plan);
            let dir = repo.path();
            assert!(write_allowed(dir), "{title}: fresh ticket, write allowed");
            set_section(dir, "ABC-1", title, &body);
            assert!(write_allowed(dir), "{plan} / {title}: write allowed");
            assert_eq!(
                status_lines(dir),
                ["waiting for: none", "build: allowed (contract of ABC-1)"],
                "{plan} / {title}"
            );
        }
    }
}
