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

/// A Seen review of the review folder `name` with the `round:` value `round`, as a reviewer agent that read
/// its pack leaves it in `stapel/reviews.jsonl` of the common git folder (STP-80 AC-23).
fn see(dir: &Path, name: &str, round: &str) {
    let folder = dir.join(".git/stapel");
    std::fs::create_dir_all(&folder).unwrap();
    let line = serde_json::json!({
        "v": 1, "name": name, "agent": "stapel-reviewer", "round": round, "head": "0".repeat(40)
    });
    let path = folder.join("reviews.jsonl");
    let mut text = std::fs::read_to_string(&path).unwrap_or_default();
    text.push_str(&format!("{line}\n"));
    std::fs::write(path, text).unwrap();
}

/// The Seen reviews of the code rounds 1 to 3 and of the merge round `merge:abc1234` of ABC-1.
fn see_code_rounds(dir: &Path) {
    see(dir, "ABC-1-r1", "1");
    see(dir, "ABC-1-r2", "2");
    see(dir, "ABC-1-r3", "3");
    see(dir, "ABC-1-rmerge", "merge:abc1234");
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

    // A Description confirmed without a required part, or with the promise twice: the ticket waits
    // with every section fresh, and the refusal names the Description.
    let broken = [
        ("no risk tags", FRAME.replace("**Risk tags:** `guard`.\n\n", "")),
        ("the promise twice", format!("{FRAME}\n\n**Promise (closed list).** Again.")),
    ];
    for (name, body) in broken {
        let repo = spec_ticket();
        let dir = repo.path();
        set_section(dir, "ABC-1", "Description", &body);
        for s in ["description", "spec", "design", "proof", "plan"] {
            stapel(dir).args(["ok", s]).assert().success();
        }
        commit(dir, "the broken Description");
        refused(dir, "stapel: description wait for stapel ok ABC-1", name);
    }

    // A reviewed change (a LOW record): Held and Settled, past this refusal to the dialog.
    let repo = spec_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    commit(dir, "the Spec change");
    let round = round_of(dir);
    put_record(dir, &round, "LOW");
    see(dir, "ABC-1-criteria", &round);
    let (reason, replaced) = common::ask(dir, "stapel close --reason merged");
    assert!(reason.contains("ABC-1"), "{reason}");
    assert!(replaced.contains("--grant "), "{replaced}");
    stapel(dir)
        .args(["close", "ABC-1", "--reason", "merged"])
        .assert()
        .success();
    assert!(common::state_json(dir, "ABC-1").get("closed").is_some());
}

const FINDINGS: &str = ".stapel/tickets/ABC-1/findings.jsonl";
const DECISIONS: &str = ".stapel/tickets/ABC-1/decisions.jsonl";
const NEEDS_PERSON: &str =
    "stapel: the close of ABC-1 needs the person now; run the command again";

/// A finding record of the stage `code-review`.
fn finding(id: &str, severity: &str, promise: &str, fate: &str) -> serde_json::Value {
    serde_json::json!({
        "v": 1, "id": id, "ticket": "ABC-1", "stage": "code-review", "round": 1,
        "role": "reviewer", "severity": severity, "promise": promise,
        "claim": format!("claim of {id}"), "catchable_at": "code", "fate": fate
    })
}

/// Writes `lines` as the `findings.jsonl` of ABC-1.
fn put_findings(dir: &Path, lines: &[serde_json::Value]) {
    let mut text: String = lines.iter().map(|l| format!("{l}\n")).collect();
    // A code review round 1 ran (STP-75 AC-26): with no finding, one LOW record stands for it.
    if lines.is_empty() {
        text.push_str(&format!("{}\n", finding("R1", "LOW", "inside", "open")));
    }
    // A `patch` finding of round 1 is repaired by a code review round 2 (STP-75 AC-26): a LOW
    // record of round 2 stands for it.
    if lines.iter().any(|l| l["fate"] == "patch") {
        let mut second = finding("R2", "LOW", "inside", "open");
        second["round"] = serde_json::json!(2);
        text.push_str(&format!("{second}\n"));
    }
    std::fs::write(dir.join(FINDINGS), text).unwrap();
}

/// Writes a check record of `result` for the HEAD of `dir`, at the level `head`.
fn check_record(dir: &Path, result: &str) {
    let head = common::git_in(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let record = serde_json::json!({
        "v": 1, "kind": "check", "id": "c1", "at": "2026-12-22T10:00:00Z",
        "ticket": "ABC-1", "head": head, "result": result, "steps": [], "level": "head",
    });
    std::fs::write(
        dir.join(".stapel/tickets/ABC-1/runs.jsonl"),
        format!("{record}\n"),
    )
    .unwrap();
}

/// A Settled and Finished ticket at the level `spec` in a project with `[check]`: its step is built as
/// RED and GREEN, the Review and the Summary are written, everything is committed, and a passing check
/// stands at HEAD.
fn quiet_ticket() -> tempfile::TempDir {
    ticket_without(None)
}

/// The ticket of `quiet_ticket` with one piece of work left: `what` is `green` (the step has no GREEN),
/// `review` (no Review), `summary` (no Summary) or `commit` (a file that is not committed); `None`
/// leaves nothing.
fn ticket_without(what: Option<&str>) -> tempfile::TempDir {
    ticket_with_tests(what, 1)
}

/// The one LOW record of a clean code review round 1 of ABC-1 (STP-75 AC-26).
fn put_round_one(dir: &Path) {
    let line = finding("R1", "LOW", "inside", "open");
    std::fs::write(dir.join(FINDINGS), format!("{line}\n")).unwrap();
}

/// `ticket_without` whose RED step changes `tests` test files.
fn ticket_with_tests(what: Option<&str>, tests: usize) -> tempfile::TempDir {
    let repo = spec_ticket();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 900\n");
    std::fs::write(&toml, text).unwrap();
    commit(dir, "the check");
    let folder = dir.join("crates/tiny/tests");
    std::fs::create_dir_all(&folder).unwrap();
    for n in 1..=tests {
        std::fs::write(
            folder.join(format!("t{n}.rs")),
            "#[test]\nfn t() {\n    assert!(true);\n}\n",
        )
        .unwrap();
    }
    commit(dir, "ABC-1 step 1 RED: test");
    if what != Some("green") {
        let src = dir.join("crates/tiny/src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("lib.rs"), "// one\n").unwrap();
        commit(dir, "ABC-1 step 1 GREEN: code");
    }
    if what != Some("review") {
        set_section(dir, "ABC-1", "Review", "Reviewed: no findings.");
    }
    if what != Some("summary") {
        set_section(dir, "ABC-1", "Summary", "Done.");
    }
    // A code review round 1 ran (STP-75 AC-26): its record stands, unless the work left is the review.
    if what != Some("review") {
        put_round_one(dir);
    }
    commit(dir, "ABC-1: review and summary");
    see_code_rounds(dir);
    check_record(dir, "pass");
    if what == Some("commit") {
        std::fs::write(dir.join("notes.txt"), "work\n").unwrap();
    }
    repo
}

/// The PreToolUse hook on a Bash command in `mode`, from a subagent when `agent` is set.
fn hook(dir: &Path, command: &str, mode: &str, agent: Option<&str>) -> std::process::Output {
    let mut payload = serde_json::json!({
        "tool_name": "Bash",
        "cwd": dir,
        "permission_mode": mode,
        "tool_input": { "command": command, "description": "test" },
    });
    if let Some(agent) = agent {
        payload["agent_id"] = serde_json::json!(agent);
    }
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .output()
        .unwrap()
}

/// The `hookSpecificOutput` of a hook answer that is JSON.
fn answer(out: &std::process::Output) -> serde_json::Value {
    let text = String::from_utf8_lossy(&out.stdout);
    let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| {
        panic!(
            "no JSON answer ({e}): {text}: {}",
            String::from_utf8_lossy(&out.stderr)
        )
    });
    v["hookSpecificOutput"].clone()
}

const CLOSE: &str = "stapel close --reason merged";

/// The hook answers `allow` for the close; returns the token of the replaced command.
fn quiet_grant(dir: &Path) -> String {
    let out = hook(dir, CLOSE, "default", None);
    let h = answer(&out);
    assert_eq!(h["permissionDecision"], "allow", "{h}: {}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(h["updatedInput"]["description"], "test", "{h}");
    let command = h["updatedInput"]["command"].as_str().unwrap().to_string();
    assert!(command.starts_with("stapel close ABC-1 --reason=merged --grant "), "{command}");
    common::token_of(&command)
}

/// The hook asks for the close; returns the reason and the token.
fn asked_grant(dir: &Path, agent: Option<&str>) -> (String, String) {
    let out = hook(dir, CLOSE, "default", agent);
    let h = answer(&out);
    assert_eq!(h["permissionDecision"], "ask", "{h}: {}", String::from_utf8_lossy(&out.stderr));
    let command = h["updatedInput"]["command"].as_str().unwrap().to_string();
    (
        h["permissionDecisionReason"].as_str().unwrap().to_string(),
        common::token_of(&command),
    )
}

/// `stapel close` of ABC-1 with `token`.
fn close_with(dir: &Path, token: &str, reason: &str) -> std::process::Output {
    stapel(dir)
        .args(["close", "ABC-1"])
        .arg(format!("--reason={reason}"))
        .args(["--grant", token])
        .output()
        .unwrap()
}

/// The records of the decisions of ABC-1 whose action is `close`.
fn close_decisions(dir: &Path) -> Vec<serde_json::Value> {
    let path = dir.join(DECISIONS);
    if !path.exists() {
        return Vec::new();
    }
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|r| r["action"] == "close")
        .collect()
}

// AC-14
#[test]
fn closes_without_a_dialog() {
    // The hook answer, the close and the two records.
    let repo = quiet_ticket();
    let dir = repo.path();
    let token = quiet_grant(dir);
    let out = close_with(dir, &token, "merged");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    let state = common::state_json(dir, "ABC-1");
    assert_eq!(state["closed"]["via"], "agent", "{state}");
    assert_eq!(state["closed"]["reason"], "merged", "{state}");
    let decisions = close_decisions(dir);
    assert_eq!(decisions.len(), 1, "{decisions:?}");
    assert_eq!(decisions[0]["via"], "agent", "{decisions:?}");

    // A finding that is no Open finding leaves the close quiet: a LOW finding open, a `patch`
    // MEDIUM, a deferred MEDIUM outside the promise.
    let cases = [
        ("a LOW finding open", finding("F1", "LOW", "inside", "open")),
        ("a patch MEDIUM", finding("F1", "MEDIUM", "inside", "patch")),
        ("a deferred MEDIUM outside", finding("F1", "MEDIUM", "outside", "defer")),
    ];
    for (name, record) in cases {
        let repo = quiet_ticket();
        let dir = repo.path();
        put_findings(dir, &[record]);
        let token = quiet_grant(dir);
        let out = close_with(dir, &token, "merged");
        assert!(out.status.success(), "{name}: {}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(common::state_json(dir, "ABC-1")["closed"]["via"], "agent", "{name}");
    }
}

// AC-15
#[test]
fn asks_the_person() {
    // A deferred MEDIUM inside the promise is an Open finding: the dialog names it, and the close
    // after the dialog records no `via`.
    let repo = quiet_ticket();
    let dir = repo.path();
    put_findings(dir, &[finding("F1", "MEDIUM", "inside", "defer")]);
    let (reason, token) = asked_grant(dir, None);
    assert!(reason.contains("open findings: F1 (MEDIUM, defer)"), "{reason}");
    let out = close_with(dir, &token, "merged");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let state = common::state_json(dir, "ABC-1");
    assert!(state["closed"].get("via").is_none(), "{state}");
    let decisions = close_decisions(dir);
    assert_eq!(decisions.len(), 1, "{decisions:?}");
    assert!(decisions[0].get("via").is_none(), "{decisions:?}");

    // An open HIGH.
    let repo = quiet_ticket();
    let dir = repo.path();
    put_findings(dir, &[finding("F1", "HIGH", "inside", "open")]);
    let (reason, _) = asked_grant(dir, None);
    assert!(reason.contains("open findings: F1 (HIGH, open)"), "{reason}");

    // Seven Open findings: five named, then the rest counted.
    let repo = quiet_ticket();
    let dir = repo.path();
    let seven: Vec<_> = (1..=7)
        .map(|n| finding(&format!("F{n}"), "HIGH", "inside", "open"))
        .collect();
    put_findings(dir, &seven);
    let (reason, _) = asked_grant(dir, None);
    assert!(
        reason.contains(
            "open findings: F1 (HIGH, open), F2 (HIGH, open), F3 (HIGH, open), F4 (HIGH, open), \
             F5 (HIGH, open) and 2 more"
        ),
        "{reason}"
    );
    assert!(!reason.contains("F6"), "{reason}");

    // A dialog grant stays a dialog grant: the finding is gone when it is used, and the close
    // records no `via`.
    let repo = quiet_ticket();
    let dir = repo.path();
    put_findings(dir, &[finding("F1", "HIGH", "inside", "open")]);
    let (_, token) = asked_grant(dir, None);
    put_findings(dir, &[]);
    let out = close_with(dir, &token, "merged");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(common::state_json(dir, "ABC-1")["closed"].get("via").is_none());

    // No `[check]`: asks, though nothing is open.
    let repo = spec_ticket();
    let dir = repo.path();
    let (reason, token) = asked_grant(dir, None);
    assert!(!reason.contains("open findings"), "{reason}");
    let out = close_with(dir, &token, "merged");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(common::state_json(dir, "ABC-1")["closed"].get("via").is_none());

    // A subagent gets the dialog of today.
    let repo = quiet_ticket();
    let dir = repo.path();
    let (reason, _) = asked_grant(dir, Some("agent-1"));
    assert!(reason.contains("ABC-1"), "{reason}");

    // The mode `bypassPermissions` is denied as today.
    let repo = quiet_ticket();
    let dir = repo.path();
    let out = hook(dir, CLOSE, "bypassPermissions", None);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("bypassPermissions"));
    assert!(!grants_dir(dir).exists() || std::fs::read_dir(grants_dir(dir)).unwrap().count() == 0);

    // An allow rule in the settings refuses the quiet close as it refuses the dialog.
    let repo = quiet_ticket();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
    std::fs::write(
        dir.join(".claude/settings.json"),
        r#"{"permissions":{"allow":["Bash(stapel close:*)"]}}"#,
    )
    .unwrap();
    let out = hook(dir, CLOSE, "default", None);
    assert_eq!(out.status.code(), Some(2), "{}", String::from_utf8_lossy(&out.stdout));
    assert!(String::from_utf8_lossy(&out.stderr).contains("allow rule"));

    // Only the level `spec` names Open findings in the reason.
    let repo = common::confirmed_repo_with_ticket();
    let dir = repo.path();
    put_findings(dir, &[finding("F1", "HIGH", "inside", "open")]);
    let (reason, _) = asked_grant(dir, None);
    assert!(!reason.contains("open findings"), "{reason}");

    // A findings file that cannot be read or has a broken line never leads to `allow`.
    let repo = quiet_ticket();
    let dir = repo.path();
    std::fs::write(dir.join(FINDINGS), "this is not json\n").unwrap();
    let out = hook(dir, CLOSE, "default", None);
    assert!(!String::from_utf8_lossy(&out.stdout).contains("\"allow\""), "broken line");
    let repo = quiet_ticket();
    let dir = repo.path();
    put_findings(dir, &[finding("F1", "HIGH", "inside", "open")]);
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.join(FINDINGS), std::fs::Permissions::from_mode(0o000)).unwrap();
    }
    let out = hook(dir, CLOSE, "default", None);
    assert!(!String::from_utf8_lossy(&out.stdout).contains("\"allow\""), "unreadable file");
}

// AC-16
#[test]
fn judged_again() {
    // A finding imported between the hook and the command.
    let repo = quiet_ticket();
    let dir = repo.path();
    let token = quiet_grant(dir);
    put_findings(dir, &[finding("F1", "HIGH", "inside", "open")]);
    let out = close_with(dir, &token, "merged");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains(NEEDS_PERSON), "{err}");
    assert!(!err.contains("stapel: stapel:"), "{err}");
    assert!(common::state_json(dir, "ABC-1").get("closed").is_none());
    assert!(close_decisions(dir).is_empty());
    assert!(!dir.join(".stapel/process-ledger.jsonl").exists());

    // A criterion changed between the hook and the command: the text is not the review refusal.
    let repo = quiet_ticket();
    let dir = repo.path();
    let token = quiet_grant(dir);
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    let out = close_with(dir, &token, "merged");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains(NEEDS_PERSON), "{err}");
    assert!(common::state_json(dir, "ABC-1").get("closed").is_none());
    assert!(close_decisions(dir).is_empty());

    // A failing check keeps its own text.
    let repo = quiet_ticket();
    let dir = repo.path();
    let token = quiet_grant(dir);
    check_record(dir, "fail");
    let out = close_with(dir, &token, "merged");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains("close needs a current passing check"), "{err}");
    assert!(common::state_json(dir, "ABC-1").get("closed").is_none());
    assert!(close_decisions(dir).is_empty());

    // An unknown grant, and a grant of another reason, are refused as today.
    let repo = quiet_ticket();
    let dir = repo.path();
    let token = quiet_grant(dir);
    for (name, token, reason) in [
        ("unknown", "0".repeat(32), "merged"),
        ("another reason", token.clone(), "something else"),
    ] {
        let out = close_with(dir, &token, reason);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{name}: {err}");
        assert!(err.contains("the grant does not match"), "{name}: {err}");
        assert!(common::state_json(dir, "ABC-1").get("closed").is_none(), "{name}");
    }

    // A used grant: the second close is refused and the first record stands.
    let out = close_with(dir, &token, "merged");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let first = common::state_json(dir, "ABC-1");
    let out = close_with(dir, &token, "merged");
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("already closed"));
    assert_eq!(common::state_json(dir, "ABC-1"), first);
    assert_eq!(close_decisions(dir).len(), 1);
}

/// The action line of `stapel next ABC-1`, without `next: `.
fn next_action(dir: &Path) -> String {
    let out = stapel(dir).args(["next", "ABC-1"]).output().unwrap();
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("next: ").map(str::to_string))
        .expect("no action line")
}

// AC-15, AC-16
#[test]
fn unfinished_work_asks() {
    // Each piece of work left: the dialog names it, and the close after the dialog records no `via`.
    let cases = [
        ("a step with no GREEN", "green", "green-step"),
        ("no code review", "review", "code-review"),
        ("no Summary", "summary", "write-summary"),
    ];
    for (name, what, action) in cases {
        let repo = ticket_without(Some(what));
        let dir = repo.path();
        let left = next_action(dir);
        assert!(left.starts_with(action), "{name}: next names {left}");
        let (reason, token) = asked_grant(dir, None);
        assert!(reason.contains(&format!("work left: {left}")), "{name}: {reason}");
        let out = close_with(dir, &token, "merged");
        assert!(out.status.success(), "{name}: {}", String::from_utf8_lossy(&out.stderr));
        let state = common::state_json(dir, "ABC-1");
        assert!(state["closed"].get("via").is_none(), "{name}: {state}");
        let decisions = close_decisions(dir);
        assert_eq!(decisions.len(), 1, "{name}: {decisions:?}");
        assert!(decisions[0].get("via").is_none(), "{name}: {decisions:?}");
    }

    // A file that is not committed makes the check stale: the dialog names the check and no work
    // left, and the close refuses with the text of the check.
    let repo = ticket_without(Some("commit"));
    let dir = repo.path();
    let (reason, token) = asked_grant(dir, None);
    assert!(reason.contains("check: stale"), "{reason}");
    assert!(!reason.contains("work left"), "{reason}");
    let out = close_with(dir, &token, "merged");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains("close needs a current passing check"), "{err}");
    assert!(common::state_json(dir, "ABC-1").get("closed").is_none());

    // With a current pass the hook does not judge the history of the steps again: the git processes
    // of the hook do not grow with the changed test files of the steps.
    let git_processes = |tests: usize| {
        let repo = ticket_with_tests(None, tests);
        let dir = repo.path();
        let outside = tempfile::tempdir().unwrap();
        let trace = outside.path().join("git-trace.txt");
        let payload = serde_json::json!({
            "tool_name": "Bash", "cwd": dir, "permission_mode": "default",
            "tool_input": { "command": CLOSE, "description": "test" },
        });
        let out = stapel(dir)
            .args(["hook", "pre-tool-use"])
            .env("GIT_TRACE", &trace)
            .write_stdin(payload.to_string())
            .output()
            .unwrap();
        assert_eq!(answer(&out)["permissionDecision"], "allow");
        std::fs::read_to_string(&trace)
            .unwrap()
            .lines()
            .filter(|l| l.contains("trace: built-in:") || l.contains("trace: exec:"))
            .count()
    };
    let (small, large) = (git_processes(1), git_processes(8));
    assert!(small > 0, "the hook ran no git");
    assert_eq!(small, large, "git processes of the hook: {small} and {large}");

    // A Finished ticket has no work left in the reason.
    let repo = quiet_ticket();
    let dir = repo.path();
    assert!(next_action(dir).starts_with("close"), "{}", next_action(dir));
    let (reason, _) = asked_grant(dir, Some("agent-1"));
    assert!(!reason.contains("work left"), "{reason}");

    // The level `all` does not compute the action: no `work left` there.
    let repo = common::confirmed_repo_with_ticket();
    let dir = repo.path();
    let (reason, _) = asked_grant(dir, None);
    assert!(!reason.contains("work left"), "{reason}");

    // Work added between the hook and the command: refused, nothing written.
    let repo = quiet_ticket();
    let dir = repo.path();
    let token = quiet_grant(dir);
    // An unanswered finding outside the promise: no Open finding, the check stays current, and
    // `stapel next` asks the person.
    put_findings(dir, &[finding("F1", "MEDIUM", "outside", "open")]);
    assert!(next_action(dir).starts_with("ask-human"), "{}", next_action(dir));
    let out = close_with(dir, &token, "merged");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains(NEEDS_PERSON), "{err}");
    assert!(!err.contains("stapel: stapel:"), "{err}");
    assert!(common::state_json(dir, "ABC-1").get("closed").is_none());
    assert!(close_decisions(dir).is_empty());
    assert!(!dir.join(".stapel/process-ledger.jsonl").exists());
    assert!(!dir.join(".stapel/tickets/ABC-1/report.md").exists());

    // A failing check keeps its own text, though the ticket is also unfinished.
    let repo = ticket_without(Some("commit"));
    let dir = repo.path();
    check_record(dir, "fail");
    let (_, token) = asked_grant(dir, None);
    let out = close_with(dir, &token, "merged");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("close needs a current passing check"), "{err}");
}

// AC-26
#[test]
fn review_text_is_no_review() {
    // A finding record of code review round `round`.
    let record = |id: &str, severity: &str, fate: &str, round: u64| {
        let mut r = finding(id, severity, "inside", fate);
        r["round"] = serde_json::json!(round);
        r
    };
    let write = |dir: &Path, lines: &[serde_json::Value]| {
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(dir.join(FINDINGS), text).unwrap();
        commit(dir, "the findings");
        check_record(dir, "pass");
    };
    // The ticket has a written Review and a Summary, no record and no pack.
    let bare = || {
        let repo = quiet_ticket();
        let dir = repo.path();
        std::fs::remove_file(dir.join(FINDINGS)).unwrap();
        commit(dir, "no record");
        check_record(dir, "pass");
        repo
    };
    // `stapel next` names the code review of `round`, and the dialog of the close names the work left.
    let due = |name: &str, dir: &Path, round: u64| {
        let left = next_action(dir);
        assert!(left.starts_with("code-review"), "{name}: next names {left}");
        assert!(
            left.contains(&format!("stapel review start ABC-1 --round {round}")),
            "{name}: {left}"
        );
        let (reason, token) = asked_grant(dir, None);
        assert!(reason.contains("work left: code-review"), "{name}: {reason}");
        let out = close_with(dir, &token, "merged");
        assert!(out.status.success(), "{name}: {}", String::from_utf8_lossy(&out.stderr));
        assert!(
            common::state_json(dir, "ABC-1")["closed"].get("via").is_none(),
            "{name}"
        );
    };
    // `stapel next` names the close, and the close needs no dialog.
    let finished = |name: &str, dir: &Path| {
        let left = next_action(dir);
        assert!(left.starts_with("close"), "{name}: next names {left}");
        let token = quiet_grant(dir);
        let out = close_with(dir, &token, "merged");
        assert!(out.status.success(), "{name}: {}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(common::state_json(dir, "ABC-1")["closed"]["via"], "agent", "{name}");
    };

    // A written Review with no record and no pack: round 1 is due.
    let repo = bare();
    due("no record and no pack", repo.path(), 1);

    // A pack with no finding is no review: round 1 is due.
    let repo = bare();
    let folder = repo.path().join(".stapel/scratch/review/ABC-1-r1");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("pack.md"), "round: 1\n").unwrap();
    commit(repo.path(), "a pack");
    check_record(repo.path(), "pass");
    due("a pack with no finding", repo.path(), 1);

    // One LOW record of round 1: finished.
    let repo = quiet_ticket();
    finished("one LOW record of round 1", repo.path());

    // Round 1 with a MEDIUM `patch` and no round 2: round 2 is due.
    let repo = quiet_ticket();
    write(repo.path(), &[record("F1", "MEDIUM", "patch", 1)]);
    due("a MEDIUM patch in round 1", repo.path(), 2);

    // Round 2 after it: finished.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[record("F1", "MEDIUM", "patch", 1), record("F2", "LOW", "open", 2)],
    );
    finished("round 2 after the patch", repo.path());

    // Round 2 with a HIGH `patch` and no round 3: round 3 is due.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[record("F1", "MEDIUM", "patch", 1), record("F2", "HIGH", "patch", 2)],
    );
    due("a HIGH patch in round 2", repo.path(), 3);

    // A LOW `patch` in round 2: finished.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[record("F1", "MEDIUM", "patch", 1), record("F2", "LOW", "patch", 2)],
    );
    finished("a LOW patch in round 2", repo.path());

    // A finding record of round 1 with no pack stands for the round: a LOW one is finished.
    let repo = bare();
    write(repo.path(), &[record("F1", "LOW", "open", 1)]);
    finished("a LOW record of round 1", repo.path());

    // The level `all` as before: a written Review with no round does not name the code review.
    let repo = bare();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    assert!(text.contains("dialogs = \"spec\""), "{text}");
    std::fs::write(&toml, text.replace("dialogs = \"spec\"", "dialogs = \"all\"")).unwrap();
    commit(dir, "the level all");
    let left = next_action(dir);
    assert!(!left.starts_with("code-review"), "level all: next names {left}");
}

// AC-26
#[test]
fn newest_round_decides() {
    // A finding record of code review round `round` (a whole round or a merge round name).
    let record = |id: &str, severity: &str, fate: &str, round: serde_json::Value| {
        let mut r = finding(id, severity, "inside", fate);
        r["round"] = round;
        r
    };
    let write = |dir: &Path, lines: &[serde_json::Value]| {
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(dir.join(FINDINGS), text).unwrap();
        commit(dir, "the findings");
        check_record(dir, "pass");
    };
    let merge =|| serde_json::json!("merge:abc1234");
    // `stapel next` names the code review of `round`, and the dialog of the close names the work left.
    let due = |name: &str, dir: &Path, round: u64| {
        let left = next_action(dir);
        assert!(left.starts_with("code-review"), "{name}: next names {left}");
        assert!(
            left.contains(&format!("stapel review start ABC-1 --round {round}")),
            "{name}: {left}"
        );
        let (reason, _) = asked_grant(dir, None);
        assert!(reason.contains("work left: code-review"), "{name}: {reason}");
    };
    // `stapel next` names the close, and the close needs no dialog.
    let finished = |name: &str, dir: &Path| {
        let left = next_action(dir);
        assert!(left.starts_with("close"), "{name}: next names {left}");
        let token = quiet_grant(dir);
        let out = close_with(dir, &token, "merged");
        assert!(out.status.success(), "{name}: {}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(common::state_json(dir, "ABC-1")["closed"]["via"], "agent", "{name}");
    };

    // A pack of round 2 with no record after a HIGH `patch` of round 1: round 2 is due.
    let repo = quiet_ticket();
    let dir = repo.path();
    write(dir, &[record("F1", "HIGH", "patch", serde_json::json!(1))]);
    let folder = dir.join(".stapel/scratch/review/ABC-1-r2");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("pack.md"), "round: 2\n").unwrap();
    commit(dir, "a pack");
    check_record(dir, "pass");
    due("a pack of round 2", dir, 2);

    // A merge round with a HIGH `patch` after a clean round 1: round 2 is due.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[
            record("R1", "LOW", "open", serde_json::json!(1)),
            record("M1", "HIGH", "patch", merge()),
        ],
    );
    due("a merge round with a HIGH patch", repo.path(), 2);

    // A record of round 2 after it: finished.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[
            record("R1", "LOW", "open", serde_json::json!(1)),
            record("M1", "HIGH", "patch", merge()),
            record("R2", "LOW", "open", serde_json::json!(2)),
        ],
    );
    finished("a record of round 2 after the merge round", repo.path());

    // A clean merge round after a HIGH `patch` of round 1 ends no duty: round 2 is due.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[
            record("F1", "HIGH", "patch", serde_json::json!(1)),
            record("M1", "LOW", "open", merge()),
        ],
    );
    due("a clean merge round after a HIGH patch", repo.path(), 2);

    // A clean merge round and no whole round: a merge record is no round 1, so round 1 is due.
    let repo = quiet_ticket();
    write(repo.path(), &[record("M1", "LOW", "open", merge())]);
    due("a clean merge round and no whole round", repo.path(), 1);
}

// AC-26
#[test]
fn late_patch_is_due() {
    let record = |id: &str, severity: &str, fate: &str, round: u64| {
        let mut r = finding(id, severity, "inside", fate);
        r["round"] = serde_json::json!(round);
        r
    };
    let triage = |id: &str, fate: &str| {
        serde_json::json!({"v": 1, "kind": "triage", "id": id, "ticket": "ABC-1", "fate": fate})
    };
    let write = |dir: &Path, lines: &[serde_json::Value]| {
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(dir.join(FINDINGS), text).unwrap();
        commit(dir, "the findings");
        check_record(dir, "pass");
    };
    let due = |name: &str, dir: &Path, round: u64| {
        let left = next_action(dir);
        assert!(left.starts_with("code-review"), "{name}: next names {left}");
        assert!(
            left.contains(&format!("stapel review start ABC-1 --round {round}")),
            "{name}: {left}"
        );
        let (reason, _) = asked_grant(dir, None);
        assert!(reason.contains("work left: code-review"), "{name}: {reason}");
    };
    let finished = |name: &str, dir: &Path| {
        let left = next_action(dir);
        assert!(left.starts_with("close"), "{name}: next names {left}");
        let token = quiet_grant(dir);
        let out = close_with(dir, &token, "merged");
        assert!(out.status.success(), "{name}: {}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(common::state_json(dir, "ABC-1")["closed"]["via"], "agent", "{name}");
    };

    // A HIGH of round 1 deferred, round 2 clean, then the finding triaged to `patch`: round 3 is due.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[
            record("F1", "HIGH", "defer", 1),
            record("R2", "LOW", "open", 2),
            triage("F1", "patch"),
        ],
    );
    due("a patch decided after round 2", repo.path(), 3);

    // A late record of round 1 after a HIGH `patch` of round 2: round 3 is due.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[
            record("F2", "HIGH", "patch", 2),
            record("R1", "LOW", "open", 1),
        ],
    );
    due("a late record of round 1", repo.path(), 3);

    // A patch triaged twice in a row after round 2 does not ask again.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[
            record("F1", "HIGH", "patch", 1),
            record("R2", "LOW", "open", 2),
            triage("F1", "patch"),
        ],
    );
    finished("a repeated triage to patch", repo.path());

    // A patch decided after round 2, and round 3 after the decision: finished.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[
            record("F1", "HIGH", "defer", 1),
            record("R2", "LOW", "open", 2),
            triage("F1", "patch"),
            record("R3", "LOW", "open", 3),
        ],
    );
    finished("round 3 after the decision", repo.path());
}

/// The Plan text with the steps `1` to `n`.
fn plan_of(n: usize) -> String {
    let steps: Vec<String> = (1..=n).map(|i| format!("{i}. Step {i} (AC-1).")).collect();
    format!("Route: full, auto.\n\n{}", steps.join("\n"))
}

/// Writes `plan` as the Plan, commits, and writes a passing check for the new HEAD.
fn edit_plan(dir: &Path, plan: &str) {
    set_section(dir, "ABC-1", "Plan", plan);
    commit(dir, "the Plan");
    check_record(dir, "pass");
}

/// A Finished ticket whose confirmed Plan has the steps 1 and 2, both done.
fn two_step_ticket() -> tempfile::TempDir {
    let repo = quiet_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Plan", &plan_of(2));
    stapel(dir).args(["ok", "plan"]).assert().success();
    commit(dir, "the Plan of two steps");
    // A word commit closes step 2 with no RED and no GREEN, so that no step history names it.
    commit(dir, "ABC-1 step 2 coverage: done");
    check_record(dir, "pass");
    assert!(next_action(dir).starts_with("close"), "{}", next_action(dir));
    repo
}

// AC-28
#[test]
fn removed_steps_ask() {
    // A step that the confirmed Plan has and the Plan has not: the dialog names it, and the close
    // after the dialog records no `via`.
    let repo = two_step_ticket();
    let dir = repo.path();
    edit_plan(dir, &plan_of(1));
    assert!(next_action(dir).starts_with("close"), "{}", next_action(dir));
    let (reason, token) = asked_grant(dir, None);
    assert!(reason.contains("steps gone from the plan: 2; "), "{reason}");
    assert!(!reason.contains("step 2"), "{reason}");
    let out = close_with(dir, &token, "merged");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(common::state_json(dir, "ABC-1")["closed"].get("via").is_none());

    // Six steps gone: five labels, then ` and 1 more`.
    let repo = quiet_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Plan", &plan_of(7));
    stapel(dir).args(["ok", "plan"]).assert().success();
    edit_plan(dir, &plan_of(1));
    let (reason, _) = asked_grant(dir, None);
    assert!(
        reason.contains("steps gone from the plan: 2, 3, 4, 5, 6 and 1 more; "),
        "{reason}"
    );

    // A changed text of a step: quiet, and the agent closes.
    let repo = two_step_ticket();
    let dir = repo.path();
    edit_plan(dir, "Route: full, auto.\n\n1. One (AC-1).\n2. Two, reworded (AC-1).");
    let token = quiet_grant(dir);
    let out = close_with(dir, &token, "merged");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(common::state_json(dir, "ABC-1")["closed"]["via"], "agent");

    // An added step is no gone step.
    let repo = two_step_ticket();
    let dir = repo.path();
    edit_plan(dir, &plan_of(3));
    let (reason, _) = asked_grant(dir, None);
    assert!(!reason.contains("steps gone"), "{reason}");

    // The step removed and `stapel ok` given: the confirmed Plan is the new one, quiet.
    let repo = two_step_ticket();
    let dir = repo.path();
    edit_plan(dir, &plan_of(1));
    stapel(dir).args(["ok", "plan"]).assert().success();
    commit(dir, "the Plan confirmed");
    check_record(dir, "pass");
    let token = quiet_grant(dir);
    let out = close_with(dir, &token, "merged");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(common::state_json(dir, "ABC-1")["closed"]["via"], "agent");

    // A step removed after the grant: refused as in AC-16, nothing written.
    let repo = two_step_ticket();
    let dir = repo.path();
    let token = quiet_grant(dir);
    edit_plan(dir, &plan_of(1));
    let out = close_with(dir, &token, "merged");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains(NEEDS_PERSON), "{err}");
    assert!(common::state_json(dir, "ABC-1").get("closed").is_none());
    assert!(close_decisions(dir).is_empty());

    // The level `all` has no such text.
    let repo = common::confirmed_repo_with_ticket();
    let dir = repo.path();
    let (reason, _) = asked_grant(dir, None);
    assert!(!reason.contains("steps gone"), "{reason}");
}

// AC-4
#[test]
fn step_after_the_check() {
    /// The ticket of `ticket_with_tests` with `tests` test files in its step 1, and a step 2 RED
    /// that changes only `docs/` after the passing check.
    fn ticket_with_new_step(tests: usize) -> tempfile::TempDir {
        let repo = ticket_with_tests(None, tests);
        let dir = repo.path();
        std::fs::create_dir_all(dir.join("docs")).unwrap();
        std::fs::write(dir.join("docs/note.md"), "a note\n").unwrap();
        commit(dir, "ABC-1 step 2 RED: docs");
        repo
    }

    // The hook asks with the work left, and the git processes of the hook do not grow with the test
    // files of the steps before the new step.
    let git_processes = |tests: usize| {
        let repo = ticket_with_new_step(tests);
        let dir = repo.path();
        let left = next_action(dir);
        let outside = tempfile::tempdir().unwrap();
        let trace = outside.path().join("git-trace.txt");
        let payload = serde_json::json!({
            "tool_name": "Bash", "cwd": dir, "permission_mode": "default",
            "tool_input": { "command": CLOSE, "description": "test" },
        });
        let out = stapel(dir)
            .args(["hook", "pre-tool-use"])
            .env("GIT_TRACE", &trace)
            .write_stdin(payload.to_string())
            .output()
            .unwrap();
        let h = answer(&out);
        assert_eq!(h["permissionDecision"], "ask", "{h}");
        let reason = h["permissionDecisionReason"].as_str().unwrap();
        assert!(reason.contains(&format!("work left: {left}")), "{left}: {reason}");
        std::fs::read_to_string(&trace)
            .unwrap()
            .lines()
            .filter(|l| l.contains("trace: built-in:") || l.contains("trace: exec:"))
            .count()
    };
    let (small, large) = (git_processes(1), git_processes(8));
    assert!(small > 0, "the hook ran no git");
    assert_eq!(small, large, "git processes of the hook: {small} and {large}");
}

// AC-12
#[test]
fn late_record_answers_no_merge_finding() {
    let record = |id: &str, severity: &str, fate: &str, round: serde_json::Value| {
        let mut r = finding(id, severity, "inside", fate);
        r["round"] = round;
        r
    };
    let triage = |id: &str, fate: &str| {
        serde_json::json!({"v": 1, "kind": "triage", "id": id, "ticket": "ABC-1", "fate": fate})
    };
    let merge = || serde_json::json!("merge:abc1234");
    let write = |dir: &Path, lines: &[serde_json::Value]| {
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(dir.join(FINDINGS), text).unwrap();
        commit(dir, "the findings");
        check_record(dir, "pass");
    };
    // `stapel next` names the code review of `round`, and the dialog of the close names the work left.
    let due = |name: &str, dir: &Path, round: u64| {
        let left = next_action(dir);
        assert!(left.starts_with("code-review"), "{name}: next names {left}");
        assert!(
            left.contains(&format!("stapel review start ABC-1 --round {round}")),
            "{name}: {left}"
        );
        let (reason, _) = asked_grant(dir, None);
        assert!(reason.contains("work left: code-review"), "{name}: {reason}");
    };
    // `stapel next` names the close, and the close needs no dialog.
    let finished = |name: &str, dir: &Path| {
        let left = next_action(dir);
        assert!(left.starts_with("close"), "{name}: next names {left}");
        let token = quiet_grant(dir);
        let out = close_with(dir, &token, "merged");
        assert!(out.status.success(), "{name}: {}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(common::state_json(dir, "ABC-1")["closed"]["via"], "agent", "{name}");
    };
    let one = || serde_json::json!(1);
    let two = || serde_json::json!(2);

    // R1, M, `patch` of M, R1 (late): no answer, round 2.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[
            record("R1", "LOW", "open", one()),
            record("M1", "HIGH", "open", merge()),
            triage("M1", "patch"),
            record("R1b", "LOW", "open", one()),
        ],
    );
    due("a late record of round 1", repo.path(), 2);

    // R1, M, `patch` of M, R2: R2 answers, no round.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[
            record("R1", "LOW", "open", one()),
            record("M1", "HIGH", "open", merge()),
            triage("M1", "patch"),
            record("R2", "LOW", "open", two()),
        ],
    );
    finished("a higher round after the patch", repo.path());

    // R1, M, R2, `patch` of M, R2 (late): no answer, round 3.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[
            record("R1", "LOW", "open", one()),
            record("M1", "HIGH", "open", merge()),
            record("R2", "LOW", "open", two()),
            triage("M1", "patch"),
            record("R2b", "LOW", "open", two()),
        ],
    );
    due("a late record of round 2", repo.path(), 3);

    // M, `patch` of M, R1: R1 answers, no round.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[
            record("M1", "HIGH", "open", merge()),
            triage("M1", "patch"),
            record("R1", "LOW", "open", one()),
        ],
    );
    finished("round 1 after the patch", repo.path());

    // R1, M imported with the fate `patch`, R1 (late): no answer, round 2.
    let repo = quiet_ticket();
    write(
        repo.path(),
        &[
            record("R1", "LOW", "open", one()),
            record("M1", "HIGH", "patch", merge()),
            record("R1b", "LOW", "open", one()),
        ],
    );
    due("a late record after an imported patch", repo.path(), 2);
}

// AC-5
#[test]
fn broken_findings_ask_nobody() {
    let good = || finding("R1", "LOW", "inside", "open").to_string();
    // The text of a refusal without its `stapel: ` prefix.
    let bare = |bytes: &[u8]| {
        let text = String::from_utf8_lossy(bytes).trim().to_string();
        text.strip_prefix("stapel: ").unwrap_or(&text).to_string()
    };
    let no_grant = |name: &str, dir: &Path| {
        assert!(
            !grants_dir(dir).exists() || std::fs::read_dir(grants_dir(dir)).unwrap().count() == 0,
            "{name}: no grant"
        );
    };
    let broken: [(&str, Box<dyn Fn(&Path)>); 3] = [
        (
            "a cut line",
            Box::new(|dir| {
                std::fs::write(dir.join(FINDINGS), format!("{}\n{{\"v\":1,\"id\":\n", good())).unwrap();
            }),
        ),
        (
            "a line that is no object",
            Box::new(|dir| {
                std::fs::write(dir.join(FINDINGS), format!("{}\n[1]\n", good())).unwrap();
            }),
        ),
        (
            "a folder in place of the file",
            Box::new(|dir| {
                std::fs::remove_file(dir.join(FINDINGS)).unwrap();
                std::fs::create_dir_all(dir.join(FINDINGS)).unwrap();
                std::fs::write(dir.join(FINDINGS).join("x"), "x\n").unwrap();
            }),
        ),
    ];
    for level in ["spec", "all"] {
        for (what, prepare) in &broken {
            let name = format!("{what} at the level {level}");
            let repo = quiet_ticket();
            let dir = repo.path();
            let toml = dir.join(".stapel/stapel.toml");
            let text = std::fs::read_to_string(&toml).unwrap();
            std::fs::write(&toml, text.replace("dialogs = \"spec\"", &format!("dialogs = \"{level}\""))).unwrap();
            prepare(dir);
            commit(dir, "the broken findings");
            check_record(dir, "pass");
            // The text that `stapel close` prints for the same file.
            let out = stapel(dir).args(["close", "ABC-1", "--reason", "merged"]).output().unwrap();
            assert_eq!(out.status.code(), Some(1), "{name}: {}", String::from_utf8_lossy(&out.stderr));
            let wanted = bare(&out.stderr);
            assert!(wanted.contains("findings.jsonl"), "{name}: {wanted}");
            let denied = hook_bash(dir, "stapel close --reason merged", "default")
                .code(2)
                .get_output()
                .clone();
            let err = bare(&denied.stderr);
            assert!(err.contains(&wanted), "{name}: wanted {wanted}, got {err}");
            no_grant(&name, dir);
            // A stale check does not hide the denial.
            std::fs::write(dir.join("notes.txt"), "work\n").unwrap();
            commit(dir, "more work");
            let denied = hook_bash(dir, "stapel close --reason merged", "default")
                .code(2)
                .get_output()
                .clone();
            let err = bare(&denied.stderr);
            assert!(err.contains(&wanted), "{name}: stale: wanted {wanted}, got {err}");
            no_grant(&name, dir);
        }
    }

    // A section that waits: the refusal of today comes first.
    let repo = spec_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", NEW_SPEC);
    std::fs::write(dir.join(FINDINGS), format!("{}\n{{\"v\":1,\"id\":\n", good())).unwrap();
    commit(dir, "the Spec change and broken findings");
    let denied = hook_bash(dir, "stapel close --reason merged", "default")
        .code(2)
        .get_output()
        .clone();
    let err = bare(&denied.stderr);
    assert!(err.contains("close needs the criteria review"), "waiting: {err}");
    no_grant("waiting", dir);

    // A line of an unknown version is passed over: the dialog of today.
    let repo = quiet_ticket();
    let dir = repo.path();
    std::fs::write(dir.join(FINDINGS), "{\"v\":2,\"id\":\"R1\"}\n").unwrap();
    commit(dir, "a line of version 2");
    check_record(dir, "pass");
    let (reason, _) = asked_grant(dir, None);
    assert!(reason.contains("ABC-1"), "{reason}");
}
