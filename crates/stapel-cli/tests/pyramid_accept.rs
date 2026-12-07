//! STP-57 step 10: the permission dialog of `stapel pyramid accept KEY --reason R`.

mod common;

use common::{repo_with_ticket, stapel};
use std::path::Path;

const DENY: i32 = 2;
const TAIL: &str = "Answer Yes or No; do not choose \"don't ask again\".";

fn grant_files(dir: &Path) -> usize {
    std::fs::read_dir(common::grants_dir(dir)).map_or(0, |d| d.count())
}

/// A check record of ABC-1 whose pyramid has the `worse` levels.
fn check_line(id: &str, worse: &[&str]) -> String {
    serde_json::json!({
        "v": 1,
        "kind": "check",
        "id": id,
        "at": "2026-12-01T10:00:00Z",
        "ticket": "ABC-1",
        "head": "0123456789abcdef0123456789abcdef01234567",
        "result": "fail",
        "level": "head",
        "pyramid": {
            "outcome": "worse",
            "counts": {"unit": 5, "component": 0, "library-api": 0, "system": 5, "e2e": 0},
            "worse": worse,
        },
    })
    .to_string()
}

#[test]
fn accept_dialog() {
    let repo = repo_with_ticket();
    let dir = repo.path();

    // A ticket with no check run: the guard refuses before the dialog.
    common::hook_bash(
        dir,
        "stapel pyramid accept ABC-1 --reason because",
        "auto",
    )
    .code(DENY)
    .stderr(predicates::str::contains("no check run"));
    assert_eq!(grant_files(dir), 0);

    // The newest check run decides.
    let runs = dir.join(".stapel/tickets/ABC-1/runs.jsonl");
    std::fs::write(
        &runs,
        format!(
            "{}\n{}\n",
            check_line("run-old", &["component"]),
            check_line("run-new", &["unit", "system"])
        ),
    )
    .unwrap();

    // One plain command: the dialog shows the ticket, the run, the worse levels and the reason.
    let (reason, replaced) = common::ask(dir, "stapel pyramid accept ABC-1 --reason because");
    assert_eq!(
        reason,
        format!(
            "stapel: accept the pyramid of ABC-1: check run-new, worse levels: unit, system; \
             reason: because; runs: stapel. {TAIL}"
        )
    );
    assert!(
        replaced.starts_with("stapel pyramid accept ABC-1 --reason because --grant "),
        "{replaced}"
    );
    assert_eq!(grant_files(dir), 1);

    // The reason is quoted in the replaced command and cut in the dialog like a ledger note.
    let (reason, replaced) = common::ask(dir, "stapel pyramid accept abc-1 --reason='two words'");
    assert!(
        reason.contains("reason: two words; runs: stapel."),
        "{reason}"
    );
    assert!(
        replaced.starts_with("stapel pyramid accept ABC-1 --reason 'two words' --grant "),
        "{replaced}"
    );
    assert_eq!(grant_files(dir), 2);

    // A pipe and `sh -c` get no dialog and no grant; the agent shell refuses the command.
    for command in [
        "echo x | stapel pyramid accept ABC-1 --reason because",
        "sh -c 'stapel pyramid accept ABC-1 --reason because'",
    ] {
        common::hook_bash(dir, command, "auto").success().stdout("");
    }
    assert_eq!(grant_files(dir), 2);
    let refusal = "stapel: only a person accepts the pyramid: this shell belongs to an agent \
                   (CLAUDECODE or CLAUDE_CODE_ENTRYPOINT is set); run the command as one plain \
                   command so that Claude Code shows the permission dialog, or, from a Zed task \
                   started from a Claude Code shell, run it with env -u CLAUDECODE -u \
                   CLAUDE_CODE_ENTRYPOINT\n";
    for var in ["CLAUDECODE", "CLAUDE_CODE_ENTRYPOINT"] {
        stapel(dir)
            .args(["pyramid", "accept", "ABC-1", "--reason", "because"])
            .env(var, "1")
            .assert()
            .code(1)
            .stdout("")
            .stderr(refusal);
    }

    // A grant of one's own is denied.
    common::hook_bash(
        dir,
        "stapel pyramid accept ABC-1 --reason because --grant abc",
        "auto",
    )
    .code(DENY)
    .stderr(predicates::str::contains("a --grant comes only from the permission dialog"));

    // The command consumes the grant once.
    let (_, replaced) = common::ask(dir, "stapel pyramid accept ABC-1 --reason because");
    let token = common::token_of(&replaced);
    let before = grant_files(dir);
    let words: Vec<&str> = replaced.split_whitespace().skip(1).collect();
    stapel(dir)
        .args(&words)
        .env("CLAUDECODE", "1")
        .assert()
        .success();
    assert_eq!(grant_files(dir), before - 1, "{token}");
    stapel(dir)
        .args(&words)
        .env("CLAUDECODE", "1")
        .assert()
        .code(1)
        .stdout("")
        .stderr(predicates::str::contains("the grant does not match"));
}
