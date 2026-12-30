//! STP-75: the report that a close at the level `spec` writes (`report.md`).

mod common;

use common::{repo_with_ticket, set_section, stapel};
use std::path::Path;

const FRAME: &str = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                     **Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                     **Promise (closed list).** One item.\n\n**Size.** Small.";

const DECISIONS: &str = "### Decisions\n\n\
    - 2026-12-22: Decision (agent): the report is written\n  at the close, over\n  three lines.\n\
    - 2026-12-22: Decision (the person): keep the level.\n  A second line of the person.\n\
    - 2026-12-22: Decision (agent, SR1-5): marked with a review id.\n\
    - 2026-12-22: Assumption (agent): the reader is the person.\n  Second line of the assumption.\n\
    - 2026-12-22: Assumption (the person): a bullet of the person.\n\n\
    ```text\n- 2026-12-22: Decision (agent): inside a fence, no bullet.\n```\n\n\
    <!-- - 2026-12-22: Decision (agent): inside a comment, no bullet. -->\n";

const OLD_SPEC: &str = "Terms:\n\n- **Thing**: a thing that\n  happens.\n\n\
    | № | Criterion | Test |\n|---|---|---|\n\
    | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |\n\
    | AC-2 | WHEN another thing happens THE command does that. | `next::t_two` |";

const NEW_SPEC: &str = "Terms:\n\n- **Thing**: a thing that\n  happens.\n\n\
    | № | Criterion | Test |\n|---|---|---|\n\
    | AC-1 | WHEN a thing happens THE command does it, always. | `next::t_one` |\n\
    | AC-2 | WHEN another thing happens THE command does that. | `next::t_two` |";

/// The same text as `OLD_SPEC` with other runs of blanks and line ends.
const SPACED_SPEC: &str = "Terms:\n\n- **Thing**:   a thing that happens.\n\n\
    | № | Criterion | Test |\n|---|---|---|\n\
    | AC-1 |  WHEN a thing happens   THE command does it. | `next::t_one` |\n\
    | AC-2 | WHEN another thing happens THE command does that. | `next::t_two` |";

const PACK: &str = ".stapel/scratch/review/ABC-1-criteria/pack.md";
const REPORT: &str = ".stapel/tickets/ABC-1/report.md";
const FINDINGS: &str = ".stapel/tickets/ABC-1/findings.jsonl";
const LEDGER: &str = ".stapel/process-ledger.jsonl";

/// A ticket whose `stapel.toml` has `dialogs` set to `level` (no `[process]` table when `None`), the
/// Description `description`, the Spec `OLD_SPEC` and every section confirmed once; committed.
fn ticket_at(level: Option<&str>, description: &str) -> tempfile::TempDir {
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
    if let Some(level) = level {
        text.push_str(&format!("\n[process]\ndialogs = \"{level}\"\n"));
    }
    std::fs::write(&toml, text).unwrap();
    set_section(dir, "ABC-1", "Description", description);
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

/// Changes the Spec to `spec` and has the change reviewed (a LOW record of the Criteria round), so that
/// the ticket is Held and Settled.
fn reviewed_spec_change(dir: &Path, spec: &str) {
    set_section(dir, "ABC-1", "Spec", spec);
    commit(dir, "the Spec change");
    stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "criteria"])
        .assert()
        .success();
    let round = common::read(dir, PACK)
        .lines()
        .find_map(|l| l.strip_prefix("round: "))
        .expect("no round line in the pack")
        .to_string();
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("in.jsonl");
    let line = serde_json::json!({
        "id": "CR1-1", "ticket": "ABC-1", "stage": "criteria-review", "round": round,
        "role": "external", "severity": "LOW", "promise": "inside", "claim": "weaker",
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

/// A finding record of the stage `code-review`.
fn finding(id: &str, severity: &str, promise: &str, claim: &str, fate: &str) -> serde_json::Value {
    serde_json::json!({
        "v": 1, "id": id, "ticket": "ABC-1", "stage": "code-review", "round": 1,
        "role": "reviewer", "severity": severity, "promise": promise,
        "claim": claim, "catchable_at": "code", "fate": fate
    })
}

/// A triage record of `id`.
fn triage(id: &str, fate: &str, verdict: Option<&str>) -> serde_json::Value {
    let mut v = serde_json::json!({"kind": "triage", "id": id, "ticket": "ABC-1", "fate": fate});
    if let Some(verdict) = verdict {
        v["verdict"] = serde_json::json!(verdict);
    }
    v
}

/// Appends `lines` to the `findings.jsonl` of ABC-1.
fn add_findings(dir: &Path, lines: &[serde_json::Value]) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(FINDINGS))
        .unwrap();
    for l in lines {
        writeln!(file, "{l}").unwrap();
    }
}

fn close(dir: &Path) -> std::process::Output {
    stapel(dir)
        .args(["close", "ABC-1", "--reason", "merged"])
        .output()
        .unwrap()
}

fn golden(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name);
    std::fs::read_to_string(path).unwrap()
}

// AC-18
#[test]
fn writes_the_report() {
    assert!(
        golden("close_report.md").contains("## Deferred findings"),
        "the golden file exists"
    );
    let description = format!("{FRAME}\n\n{DECISIONS}");

    // Agent bullets whole, the person's left out, a changed criterion, two deferred findings (the fate
    // and the severity from the last triage, each id once, a claim on one line); a report that exists
    // is overwritten.
    let repo = ticket_at(Some("spec"), &description);
    let dir = repo.path();
    reviewed_spec_change(dir, NEW_SPEC);
    add_findings(
        dir,
        &[
            finding("F1", "MEDIUM", "inside", "claim of F1", "open"),
            finding("F2", "LOW", "outside", "line one\nline two\ttabbed", "defer"),
            finding("F3", "HIGH", "inside", "claim of F3", "defer"),
            finding("F4", "MEDIUM", "inside", "claim of F4", "patch"),
            triage("F1", "defer", None),
            triage("F3", "patch", None),
            triage("F2", "defer", Some("high")),
            triage("F1", "defer", None),
        ],
    );
    std::fs::write(dir.join(REPORT), "an old report\n").unwrap();
    let out = close(dir);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    assert_eq!(common::read(dir, REPORT), golden("close_report.md"));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.lines().any(|l| l == format!("report: {REPORT}")),
        "{stdout}"
    );
    assert!(common::state_json(dir, "ABC-1").get("closed").is_some());

    // A ticket with none of them; the Spec as confirmed, with other runs of blanks, is no change.
    let none = "# Report ABC-1\n\n## Decisions\n\nnone\n\n## Spec changes\n\nnone\n\n\
                ## Deferred findings\n\nnone\n";
    let repo = ticket_at(Some("spec"), FRAME);
    let dir = repo.path();
    let out = close(dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(common::read(dir, REPORT), none);
    let repo = ticket_at(Some("spec"), FRAME);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", SPACED_SPEC);
    let out = close(dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(common::read(dir, REPORT), none);
}

// AC-19
#[test]
fn failure_and_other_levels() {
    // A folder at the path of `report.md`: the close fails and nothing changes.
    let repo = ticket_at(Some("spec"), FRAME);
    let dir = repo.path();
    add_findings(dir, &[finding("F1", "MEDIUM", "inside", "claim of F1", "defer")]);
    std::fs::create_dir(dir.join(REPORT)).unwrap();
    let before = common::state_json(dir, "ABC-1");
    let out = close(dir);
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(1), "{err}");
    let head = format!("stapel: close: cannot write {REPORT}: ");
    assert!(err.starts_with(&head), "{err}");
    assert!(err.trim_end().ends_with("; nothing changed"), "{err}");
    assert!(!err.contains("stapel: stapel:"), "{err}");
    assert!(!String::from_utf8_lossy(&out.stdout).contains("closed:"));
    assert_eq!(common::state_json(dir, "ABC-1"), before);
    assert!(common::state_json(dir, "ABC-1").get("closed").is_none());
    assert!(dir.join(REPORT).is_dir());
    assert!(!dir.join(format!("{REPORT}.close-tmp")).exists());
    assert!(!dir.join(LEDGER).exists());

    // The same close without the folder works.
    std::fs::remove_dir(dir.join(REPORT)).unwrap();
    let out = close(dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(dir.join(REPORT).is_file());

    // The levels `all` and `close` and an absent key: no report, no line, a folder at the path is
    // no matter.
    for level in [Some("all"), Some("close"), None] {
        let repo = ticket_at(level, FRAME);
        let dir = repo.path();
        std::fs::create_dir(dir.join(REPORT)).unwrap();
        let out = close(dir);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{level:?}: {}", String::from_utf8_lossy(&out.stderr));
        assert!(!stdout.contains("report:"), "{level:?}: {stdout}");
        assert!(dir.join(REPORT).is_dir(), "{level:?}");
        let repo = ticket_at(level, FRAME);
        let dir = repo.path();
        let out = close(dir);
        assert!(out.status.success(), "{level:?}");
        assert!(!dir.join(REPORT).exists(), "{level:?}: no report");
    }
}

// AC-19
#[test]
fn later_failure_puts_it_back() {
    // The ledger cannot be written (a folder stands at its path), after the report was written: the old
    // report is back, or there is none when there was none, and the ticket stays open.
    for old in [Some("an old report\n"), None] {
        let repo = ticket_at(Some("spec"), FRAME);
        let dir = repo.path();
        add_findings(dir, &[finding("F1", "MEDIUM", "inside", "claim of F1", "defer")]);
        if let Some(text) = old {
            std::fs::write(dir.join(REPORT), text).unwrap();
        }
        std::fs::create_dir_all(dir.join(LEDGER)).unwrap();
        let before = common::state_json(dir, "ABC-1");
        let out = close(dir);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{old:?}: {err}");
        assert!(err.contains("process-ledger.jsonl"), "{old:?}: {err}");
        assert_eq!(std::fs::read_to_string(dir.join(REPORT)).ok().as_deref(), old, "{err}");
        assert!(!dir.join(format!("{REPORT}.close-tmp")).exists(), "{old:?}");
        assert_eq!(common::state_json(dir, "ABC-1"), before, "{old:?}");
    }
}

/// The PreToolUse answer of a write tool for the file `path`: its exit code and stderr.
fn write_tool(dir: &Path, tool: &str, path: &Path) -> (Option<i32>, String) {
    let input = match tool {
        "NotebookEdit" => serde_json::json!({ "notebook_path": path, "new_source": "x" }),
        "MultiEdit" => serde_json::json!({ "file_path": path, "edits": [] }),
        _ => serde_json::json!({ "file_path": path, "content": "x", "old_string": "a", "new_string": "b" }),
    };
    let payload = serde_json::json!({
        "session_id": "test", "hook_event_name": "PreToolUse", "cwd": dir,
        "tool_name": tool, "tool_input": input,
    });
    let out = stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .output()
        .unwrap();
    (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned())
}

// AC-24
#[test]
fn only_stapel_writes_it() {
    let repo = ticket_at(Some("spec"), FRAME);
    let dir = repo.path();
    let tools = ["Write", "Edit", "MultiEdit", "NotebookEdit"];

    // The file `report.md` of the ticket is no dirty path for `stapel next` and `stapel check`.
    let next = |dir: &Path| {
        let out = stapel(dir).arg("next").output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let check = |dir: &Path| {
        let out = stapel(dir).args(["check", "ABC-1"]).output().unwrap();
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    };
    let clean_next = next(dir);
    assert!(!clean_next.contains("report.md"), "{clean_next}");
    std::fs::write(dir.join(REPORT), "a changed report\n").unwrap();
    assert_eq!(next(dir), clean_next, "next as with a clean tree");
    let said = check(dir);
    assert!(
        !said.contains("uncommitted changes") && !said.contains("report.md"),
        "check as with a clean tree: {said}"
    );
    std::fs::remove_file(dir.join(REPORT)).unwrap();

    // The guard denies every write tool, for an open and for a closed ticket, also with other case.
    let denied = |dir: &Path, label: &str| {
        for tool in tools {
            for rel in [REPORT, ".stapel/tickets/ABC-1/REPORT.md", ".stapel/tickets/ABC-9/report.md"] {
                let (code, err) = write_tool(dir, tool, &dir.join(rel));
                assert_eq!(code, Some(2), "{label} {tool} {rel}: {err}");
                assert!(err.contains("only stapel"), "{label} {tool} {rel}: {err}");
            }
        }
    };
    denied(dir, "open");

    // Another `report.md` is an ordinary file.
    for tool in tools {
        for rel in [
            ".stapel/report.md",
            ".stapel/tickets/report.md",
            ".stapel/tickets/ABC-1/notes/report.md",
            ".stapel/tickets/ABC-1/report.md.txt",
        ] {
            let (code, err) = write_tool(dir, tool, &dir.join(rel));
            assert_eq!(code, Some(0), "{tool} {rel}: {err}");
        }
    }

    // `stapel close` still writes it; the guard denies a write of the closed ticket's file too.
    let out = close(dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(dir.join(REPORT).is_file());
    denied(dir, "closed");

    // On a ticket branch: after the close `stapel next` names the close commit with the ticket folder,
    // and after that commit no `report.md` is left in the tree.
    let pair = common::two_ticket_worktrees();
    let dir = pair.a.as_path();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let entry = "[[sections]]\nid = \"spec\"";
    assert!(text.contains(entry), "no spec section in: {text}");
    let text = text
        .replacen(
            entry,
            &format!(
                "[[sections]]\nid = \"description\"\ntitle = \"Description\"\nowner = \"product\"\n\n{entry}"
            ),
            1,
        )
        .replacen("[\"spec\", \"design\"", "[\"description\", \"spec\", \"design\"", 1);
    std::fs::write(&toml, common::replace_process_table(&text, Some("spec"))).unwrap();
    set_section(dir, "ABC-1", "Description", FRAME);
    set_section(dir, "ABC-1", "Spec", OLD_SPEC);
    set_section(dir, "ABC-1", "Design", "The design.");
    set_section(dir, "ABC-1", "Proof", "The proof.");
    set_section(dir, "ABC-1", "Plan", "Route: full, auto.\n\n1. One (AC-1).");
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    commit(dir, "initial");
    let out = close(dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(dir.join(REPORT).is_file());
    let said = next(dir);
    let line = "next: commit-close — git commit .stapel/tickets/ABC-1";
    assert!(said.lines().any(|l| l == line), "{said}");
    common::git_in(dir, &["commit", "-q", "-m", "ABC-1 close", ".stapel/tickets/ABC-1"]);
    let status = common::git_in(dir, &["status", "--porcelain", "--untracked-files=all"]);
    assert!(!status.contains("report.md"), "{status}");
    let files = common::git_in(dir, &["ls-files", ".stapel/tickets/ABC-1"]);
    assert!(files.lines().any(|l| l.ends_with("/report.md")), "{files}");

    // Outside a ticket branch with a committed `report.md`: the close overwrites it, the file stays
    // tracked.
    let repo = ticket_at(Some("spec"), FRAME);
    let dir = repo.path();
    std::fs::write(dir.join(REPORT), "an old report\n").unwrap();
    commit(dir, "an old report");
    let out = close(dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_ne!(common::read(dir, REPORT), "an old report\n");
    let files = common::git_in(dir, &["ls-files", ".stapel/tickets/ABC-1"]);
    assert!(files.lines().any(|l| l == REPORT), "{files}");

    // A git that cannot take the file in (a lock on the index): the close still exits 0 with the
    // report written, and prints no error of git.
    let repo = ticket_at(Some("spec"), FRAME);
    let dir = repo.path();
    std::fs::write(dir.join(".git/index.lock"), "").unwrap();
    let out = close(dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(dir.join(REPORT).is_file());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!err.contains("index.lock") && !err.contains("fatal"), "{err}");
    assert!(common::state_json(dir, "ABC-1").get("closed").is_some());
}

// AC-6
#[test]
fn git_refuses_the_report() {
    let warning = format!("warning: report: {REPORT} is not in the close commit: ");
    let tail = format!("; run git add -f {REPORT}");
    let stdout_of = |name: &str, out: &std::process::Output| {
        assert!(out.status.success(), "{name}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).to_string()
    };

    // A lock file of the index: the warning names the first line of the error of git.
    let repo = ticket_at(Some("spec"), FRAME);
    let dir = repo.path();
    std::fs::write(dir.join(".git/index.lock"), "").unwrap();
    let stdout = stdout_of("lock", &close(dir));
    let line = stdout
        .lines()
        .find(|l| l.starts_with("warning: report: "))
        .unwrap_or_else(|| panic!("lock: no warning: {stdout}"));
    assert!(line.starts_with(&warning) && line.ends_with(&tail), "lock: {line}");
    assert!(line.contains("index.lock"), "lock: {line}");
    assert!(!line.contains('\n') && !stdout.lines().any(|l| l == format!("report: {REPORT}")), "{stdout}");
    assert!(dir.join(REPORT).is_file());
    assert!(common::state_json(dir, "ABC-1").get("closed").is_some());

    // The ticket folder is ignored.
    let repo = ticket_at(Some("spec"), FRAME);
    let dir = repo.path();
    std::fs::write(dir.join(".gitignore"), ".stapel/tickets/ABC-1/\n").unwrap();
    let stdout = stdout_of("ignored", &close(dir));
    let line = stdout
        .lines()
        .find(|l| l.starts_with("warning: report: "))
        .unwrap_or_else(|| panic!("ignored: no warning: {stdout}"));
    assert!(line.starts_with(&warning) && line.ends_with(&tail), "ignored: {line}");
    assert!(line.contains("ignored"), "ignored: {line}");
    assert!(!stdout.lines().any(|l| l == format!("report: {REPORT}")), "{stdout}");
    assert!(common::state_json(dir, "ABC-1").get("closed").is_some());

    // No fault: the line of today, and no warning.
    let repo = ticket_at(Some("spec"), FRAME);
    let dir = repo.path();
    let stdout = stdout_of("no fault", &close(dir));
    assert!(stdout.lines().any(|l| l == format!("report: {REPORT}")), "{stdout}");
    assert!(!stdout.contains("warning: report:"), "{stdout}");
}

const MANY: &str = "crates/tiny/tests/many.rs";

/// A file of 21 tests `t00` to `t20`; the first `changed` of them have another text.
fn many_tests(changed: usize) -> String {
    (0..21)
        .map(|i| {
            let expr = if i < changed { "1 + 0" } else { "1" };
            format!("#[test]\nfn t{i:02}() {{\n    assert_eq!({expr}, 1);\n}}\n\n")
        })
        .collect()
}

/// A ticket at the level `spec` with the Description `frame`, whose old tests are committed before the
/// first commit of the ticket.
fn tests_ticket(frame: &str) -> tempfile::TempDir {
    let repo = ticket_at(Some("spec"), frame);
    let dir = repo.path();
    std::fs::create_dir_all(dir.join("crates/tiny/tests")).unwrap();
    std::fs::write(dir.join(MANY), many_tests(0)).unwrap();
    commit(dir, "the old tests");
    repo
}

/// Changes the first `count` tests and commits with `message`; the short id of the commit.
fn change_tests(dir: &Path, count: usize, message: &str) -> String {
    std::fs::write(dir.join(MANY), many_tests(count)).unwrap();
    commit(dir, message);
    common::git_in(dir, &["rev-parse", "--short=7", "HEAD"]).trim().to_string()
}

/// The lines of the section `## Changed old tests` of a report, without the blank lines.
fn old_tests_part(report: &str) -> Option<Vec<String>> {
    let lines: Vec<&str> = report.lines().collect();
    let at = lines.iter().position(|l| *l == "## Changed old tests")?;
    Some(
        lines[at + 1..]
            .iter()
            .take_while(|l| !l.starts_with("## "))
            .filter(|l| !l.is_empty())
            .map(|l| l.to_string())
            .collect(),
    )
}

// AC-25
#[test]
fn lists_old_tests() {
    let refactor = FRAME.replace("**Risk tags:**", "**Kind:** refactor\n\n**Risk tags:**");
    assert!(refactor.contains("**Kind:** refactor"), "{refactor}");

    // Two changed tests in two commits: all entries, oldest first.
    let repo = tests_ticket(&refactor);
    let dir = repo.path();
    let first = change_tests(dir, 2, "ABC-1 step 1 refactor: tidy\n\nhistory: the first reason");
    let second = change_tests(dir, 3, "ABC-1 step 1 refactor: tidy more\n\nhistory: the second reason");
    let out = close(dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let report = common::read(dir, REPORT);
    assert_eq!(
        old_tests_part(&report).unwrap_or_else(|| panic!("no section in: {report}")),
        vec![
            "old tests: 3 changed".to_string(),
            format!("  {MANY}::t00 by {first}: the first reason"),
            format!("  {MANY}::t01 by {first}: the first reason"),
            format!("  {MANY}::t02 by {second}: the second reason"),
        ],
        "{report}"
    );

    // 21 changed tests: all of them, not 20 and a count.
    let repo = tests_ticket(&refactor);
    let dir = repo.path();
    let sha = change_tests(dir, 21, "ABC-1 step 1 refactor: tidy\n\nhistory: tidy");
    let out = close(dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let report = common::read(dir, REPORT);
    let part = old_tests_part(&report).unwrap_or_else(|| panic!("no section in: {report}"));
    assert_eq!(part.len(), 22, "{report}");
    assert_eq!(part[0], "old tests: 21 changed", "{report}");
    assert_eq!(part[21], format!("  {MANY}::t20 by {sha}: tidy"), "{report}");
    assert!(!report.contains(" more"), "{report}");

    // None changed: the word `none`.
    let repo = tests_ticket(&refactor);
    let dir = repo.path();
    std::fs::write(dir.join("code.txt"), "one\n").unwrap();
    commit(dir, "ABC-1 step 1 refactor: tidy");
    let out = close(dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let report = common::read(dir, REPORT);
    assert_eq!(old_tests_part(&report), Some(vec!["none".to_string()]), "{report}");

    // A ticket without the kind: the report is as today.
    let repo = tests_ticket(FRAME);
    let dir = repo.path();
    change_tests(dir, 2, "ABC-1 step 1 GREEN: tidy\n\nhistory: a reason");
    let out = close(dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let report = common::read(dir, REPORT);
    assert!(!report.contains("Changed old tests"), "{report}");
}
