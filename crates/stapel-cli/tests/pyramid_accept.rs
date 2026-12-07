//! STP-57 steps 10 and 11: the permission dialog and the writes of `stapel pyramid accept KEY --reason R`.

mod common;

use common::{git_in, stapel};
use predicates::prelude::PredicateBooleanExt;
use std::path::Path;

const DENY: i32 = 2;
const TAIL: &str = "Answer Yes or No; do not choose \"don't ask again\".";

fn grant_files(dir: &Path) -> usize {
    std::fs::read_dir(common::grants_dir(dir)).map_or(0, |d| d.count())
}

/// A repository with ticket ABC-1 whose sections are confirmed, a guards folder named in
/// `stapel.toml`, and everything committed.
fn repo_with_ticket() -> tempfile::TempDir {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    common::confirm_sections(dir, "ABC-1");
    let path = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n",
    );
    std::fs::write(&path, text).unwrap();
    common::git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    repo
}

fn head_of(dir: &Path) -> String {
    git_in(dir, &["rev-parse", "HEAD"]).trim().to_string()
}

/// A check record of ABC-1 at HEAD of `dir` whose pyramid has the `worse` levels.
fn check_line(dir: &Path, id: &str, worse: &[&str]) -> String {
    serde_json::json!({
        "v": 1,
        "kind": "check",
        "id": id,
        "at": "2026-12-01T10:00:00Z",
        "ticket": "ABC-1",
        "head": head_of(dir),
        "result": "fail",
        "level": "head",
        "steps": [],
        "suite": {"outcome": "pass", "passed": 1, "failed": 0, "ignored": 0},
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
            check_line(dir, "run-old", &["component"]),
            check_line(dir, "run-new", &["unit", "system"])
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
    // The run is accepted now: the repeat is refused by the checks, which run before the grant.
    stapel(dir)
        .args(&words)
        .env("CLAUDECODE", "1")
        .assert()
        .code(DENY)
        .stdout("")
        .stderr(predicates::str::contains("accepted"));
}

fn put_runs(dir: &Path, lines: &[String]) {
    std::fs::write(
        dir.join(".stapel/tickets/ABC-1/runs.jsonl"),
        format!("{}\n", lines.join("\n")),
    )
    .unwrap();
}

fn ledger_text(dir: &Path) -> String {
    std::fs::read_to_string(dir.join(".stapel/process-ledger.jsonl")).unwrap_or_default()
}

fn put_ledger(dir: &Path, text: &str) {
    std::fs::write(dir.join(".stapel/process-ledger.jsonl"), text).unwrap();
}

/// A repository whose only check run, `run-1`, is `check_line` changed by `tweak`.
fn with_run(tweak: impl Fn(&mut serde_json::Value)) -> tempfile::TempDir {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let mut record: serde_json::Value =
        serde_json::from_str(&check_line(dir, "run-1", &["unit"])).unwrap();
    tweak(&mut record);
    put_runs(dir, &[record.to_string()]);
    repo
}

/// The arguments of the command that the dialog of `stapel pyramid accept ABC-1 --reason agreed` makes,
/// with a grant; without the key when `keyed` is false.
fn granted(dir: &Path, keyed: bool) -> Vec<String> {
    let (_, replaced) = common::ask(dir, "stapel pyramid accept ABC-1 --reason agreed");
    let mut words: Vec<String> = replaced
        .split_whitespace()
        .skip(1)
        .map(String::from)
        .collect();
    if !keyed {
        assert_eq!(words[2], "ABC-1");
        words.remove(2);
    }
    words
}

fn accept_with(dir: &Path, words: &[String]) -> assert_cmd::assert::Assert {
    stapel(dir).args(words).env("CLAUDECODE", "1").assert()
}

fn status_line(dir: &Path) -> String {
    let out = stapel(dir).args(["status", "ABC-1"]).output().unwrap();
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find(|l| l.starts_with("check:"))
        .unwrap_or_default()
        .to_string()
}

const COUNTS: [(&str, u64); 5] = [
    ("unit", 5),
    ("component", 0),
    ("library-api", 0),
    ("system", 5),
    ("e2e", 0),
];

/// The `[levels]` of the baseline file `guards/pyramid.toml` of `dir`.
fn baseline_levels(dir: &Path) -> Vec<(String, i64)> {
    let text = std::fs::read_to_string(dir.join("guards/pyramid.toml")).unwrap();
    let table: toml::Table = text.parse().unwrap();
    let mut levels: Vec<(String, i64)> = table["levels"]
        .as_table()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_integer().unwrap()))
        .collect();
    levels.sort();
    levels
}

fn expected_levels() -> Vec<(String, i64)> {
    let mut levels: Vec<(String, i64)> = COUNTS.iter().map(|(k, n)| (k.to_string(), *n as i64)).collect();
    levels.sort();
    levels
}

// AC-12: the grant, the baseline, the decision and the pass.
#[test]
fn accept_writes_records() {
    let repo = with_run(|_| {});
    let dir = repo.path();
    assert!(status_line(dir).starts_with("check: fail at"), "{}", status_line(dir));
    // Decisions that do not count: another ticket, another kind, a leading space, another run.
    let note = "pyramid accepted: check run-1: unit: x";
    let decoys = [
        ("decision", "ABC-2", note.to_string()),
        ("finding", "ABC-1", note.to_string()),
        ("decision", "ABC-1", format!(" {note}")),
        ("decision", "ABC-1", "pyramid accepted: check run-9: unit: x".to_string()),
        ("decision", "ABC-1", "pyramid accepted later".to_string()),
    ];
    let decoy_lines: String = decoys
        .iter()
        .map(|(kind, ticket, note)| {
            format!(
                "{}\n",
                serde_json::json!({
                    "v": 1, "at": "2026-12-01", "kind": kind, "ticket": ticket, "note": note
                })
            )
        })
        .collect();
    put_ledger(dir, &decoy_lines);
    assert!(status_line(dir).starts_with("check: fail at"), "{}", status_line(dir));
    stapel(dir)
        .args(["close", "ABC-1", "--reason", "merged"])
        .assert()
        .code(1)
        .stderr(predicates::str::contains("check"));

    // A grant from the dialog, no key: the branch ticket is the only open ticket here.
    let words = granted(dir, false);
    accept_with(dir, &words)
        .success()
        .stdout("recorded: pyramid accepted for ABC-1; commit guards/pyramid.toml\n");
    assert_eq!(baseline_levels(dir), expected_levels());
    let ledger = ledger_text(dir);
    assert!(ledger.starts_with(&decoy_lines), "{ledger}");
    let added: Vec<&str> = ledger[decoy_lines.len()..].lines().collect();
    assert_eq!(added.len(), 1, "{ledger}");
    let record: serde_json::Value = serde_json::from_str(added[0]).unwrap();
    assert_eq!(record["kind"], "decision");
    assert_eq!(record["ticket"], "ABC-1");
    assert_eq!(record["note"], "pyramid accepted: check run-1: unit: agreed");
    assert!(status_line(dir).starts_with("check: pass at"), "{}", status_line(dir));
    let next = stapel(dir).arg("next").output().unwrap();
    assert!(!String::from_utf8_lossy(&next.stdout).contains("fix-check"));

    // The baseline committed alone: the check stays a pass.
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1: the baseline"]);
    assert!(status_line(dir).starts_with("check: pass at"), "{}", status_line(dir));
    stapel(dir)
        .args(["close", "ABC-1", "--reason", "merged"])
        .assert()
        .success()
        .stdout(predicates::str::contains("closed: ABC-1"));
    removed_baseline_is_accepted();
}

// AC-12: a `removed` run, accepted with the key; its note names the baseline.
fn removed_baseline_is_accepted() {
    let repo = with_run(|r| {
        r["pyramid"] = serde_json::json!({
            "outcome": "removed",
            "counts": {"unit": 5, "component": 0, "library-api": 0, "system": 5, "e2e": 0},
            "worse": [],
        });
    });
    let dir = repo.path();
    let words = granted(dir, true);
    accept_with(dir, &words)
        .success()
        .stdout("recorded: pyramid accepted for ABC-1; commit guards/pyramid.toml\n");
    assert_eq!(baseline_levels(dir), expected_levels());
    let last = ledger_text(dir).lines().last().unwrap().to_string();
    let record: serde_json::Value = serde_json::from_str(&last).unwrap();
    assert_eq!(record["note"], "pyramid accepted: check run-1: baseline removed: agreed");
    assert!(status_line(dir).starts_with("check: pass at"), "{}", status_line(dir));
}

/// The names under `guards/` of `dir`, sorted.
fn guards_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir.join("guards"))
        .map(|d| {
            d.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Runs `stapel pyramid accept ARGS` in `dir` with no agent variable: it exits 2, appends nothing to the
/// ledger and adds nothing to the guards folder; returns its stderr.
fn refused(dir: &Path, args: &[&str]) -> String {
    let ledger = ledger_text(dir);
    let names = guards_names(dir);
    let out = stapel(dir)
        .args(["pyramid", "accept"])
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
    assert!(out.stdout.is_empty(), "{args:?}: {out:?}");
    assert_eq!(ledger_text(dir), ledger, "{args:?}");
    assert_eq!(guards_names(dir), names, "{args:?}");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

// AC-13: every refusal exits 2 and writes nothing; the append failure leaves the baseline and a repeat
// finishes; an agent shell with no grant is refused first.
#[test]
fn accept_refusals() {
    let ok = ["--reason", "agreed"];

    // No check run.
    let repo = repo_with_ticket();
    refused(repo.path(), &ok);

    // A newest run that is not a pyramid failure of the right kind.
    let tweaks: Vec<(&str, Box<dyn Fn(&mut serde_json::Value)>)> = vec![
        ("passed", Box::new(|r| {
            r["result"] = "pass".into();
            r["pyramid"]["outcome"] = "pass".into();
            r["pyramid"]["worse"] = serde_json::json!([]);
        })),
        ("suite", Box::new(|r| r["suite"]["outcome"] = "fail".into())),
        ("step", Box::new(|r| {
            r["steps"] = serde_json::json!([{"label": "step 1", "outcome": "fail"}]);
        })),
        ("project", Box::new(|r| {
            r["project"] = serde_json::json!([{"command": "x", "outcome": "fail"}]);
        })),
        ("guard", Box::new(|r| {
            r["guards"] = serde_json::json!([{"name": "x", "outcome": "fail"}]);
        })),
        ("steps level", Box::new(|r| r["level"] = "steps".into())),
        ("bad baseline", Box::new(|r| {
            r["pyramid"] = serde_json::json!({"outcome": "bad-baseline", "worse": []});
        })),
        ("error", Box::new(|r| {
            r["pyramid"] = serde_json::json!({"outcome": "error", "worse": []});
        })),
    ];
    for (name, tweak) in &tweaks {
        let repo = with_run(tweak);
        refused(repo.path(), &ok);
        let _ = name;
    }
    // The dialog shows the refusal of a run at the level `steps`, and gives no grant.
    let repo = with_run(|r| r["level"] = "steps".into());
    common::hook_bash(repo.path(), "stapel pyramid accept ABC-1 --reason agreed", "auto")
        .code(DENY)
        .stderr(predicates::str::is_empty().not());
    assert_eq!(grant_files(repo.path()), 0);

    // An older pyramid failure under a newer run that passed.
    let repo = repo_with_ticket();
    let dir = repo.path();
    let mut newer: serde_json::Value =
        serde_json::from_str(&check_line(dir, "run-2", &[])).unwrap();
    newer["result"] = "pass".into();
    newer["pyramid"]["outcome"] = "pass".into();
    put_runs(dir, &[check_line(dir, "run-1", &["unit"]), newer.to_string()]);
    refused(dir, &ok);

    // A run accepted already.
    let repo = with_run(|_| {});
    let dir = repo.path();
    put_ledger(
        dir,
        &format!(
            "{}\n",
            serde_json::json!({
                "v": 1, "at": "2026-12-01", "kind": "decision", "ticket": "ABC-1",
                "note": "pyramid accepted: check run-1: unit: earlier"
            })
        ),
    );
    let text = refused(dir, &ok);
    assert!(text.contains("accepted"), "{text}");

    // HEAD moved after the run.
    let repo = with_run(|_| {});
    let dir = repo.path();
    git_in(dir, &["commit", "-q", "--allow-empty", "-m", "later"]);
    let text = refused(dir, &ok);
    assert!(text.contains("HEAD"), "{text}");

    // An empty reason, white space, a reason past the ledger line limit.
    let repo = with_run(|_| {});
    let dir = repo.path();
    refused(dir, &["--reason", ""]);
    refused(dir, &["--reason", "  "]);
    refused(dir, &["--reason", &"x".repeat(70_000)]);

    // A foreign key, on the branch of the ticket.
    std::fs::create_dir_all(dir.join(".stapel/tickets/ABC-2")).unwrap();
    std::fs::copy(
        dir.join(".stapel/tickets/ABC-1/state.json"),
        dir.join(".stapel/tickets/ABC-2/state.json"),
    )
    .unwrap();
    git_in(dir, &["checkout", "-q", "-b", "ABC-1"]);
    let text = refused(dir, &["ABC-2", "--reason", "agreed"]);
    assert!(text.contains("not the ticket of branch"), "{text}");

    // A baseline that is a folder, and one that is a symbolic link.
    let repo = with_run(|_| {});
    let dir = repo.path();
    std::fs::create_dir_all(dir.join("guards/pyramid.toml")).unwrap();
    refused(dir, &ok);
    std::fs::remove_dir_all(dir.join("guards/pyramid.toml")).unwrap();
    std::fs::write(dir.join("guards/real.toml"), "[levels]\nunit = 1\n").unwrap();
    std::os::unix::fs::symlink("real.toml", dir.join("guards/pyramid.toml")).unwrap();
    refused(dir, &ok);
    assert_eq!(
        std::fs::read_to_string(dir.join("guards/real.toml")).unwrap(),
        "[levels]\nunit = 1\n"
    );

    // A malformed ledger.
    let repo = with_run(|_| {});
    let dir = repo.path();
    put_ledger(dir, "this is not json\n");
    refused(dir, &ok);

    // A decision append that fails: the baseline stays, and a repeat writes the same baseline and the
    // decision. Skipped when the process may write a read-only file (root).
    let repo = with_run(|_| {});
    let dir = repo.path();
    put_ledger(dir, "");
    let ledger = dir.join(".stapel/process-ledger.jsonl");
    let mut perms = std::fs::metadata(&ledger).unwrap().permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&ledger, perms.clone()).unwrap();
    if std::fs::OpenOptions::new().append(true).open(&ledger).is_err() {
        let words = granted(dir, true);
        accept_with(dir, &words).code(2);
        assert_eq!(baseline_levels(dir), expected_levels());
        assert_eq!(ledger_text(dir), "");
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        std::fs::set_permissions(&ledger, perms).unwrap();
        let words = granted(dir, true);
        accept_with(dir, &words)
            .success()
            .stdout("recorded: pyramid accepted for ABC-1; commit guards/pyramid.toml\n");
        assert_eq!(baseline_levels(dir), expected_levels());
        assert_eq!(ledger_text(dir).lines().count(), 1);
    }

    // An agent shell with no grant is refused with exit 1 before any other check, with or without a run.
    let repo = repo_with_ticket();
    stapel(repo.path())
        .args(["pyramid", "accept", "ABC-1", "--reason", ""])
        .env("CLAUDECODE", "1")
        .assert()
        .code(1)
        .stderr(predicates::str::contains("only a person accepts the pyramid"));
    let repo = with_run(|_| {});
    stapel(repo.path())
        .args(["pyramid", "accept", "ABC-1", "--reason", "agreed"])
        .env("CLAUDECODE", "1")
        .assert()
        .code(1)
        .stderr(predicates::str::contains("only a person accepts the pyramid"));
    assert!(!repo.path().join("guards/pyramid.toml").exists());
}

// AC-17: `stapel ledger add --kind decision` refuses a note that starts with `pyramid accepted:`, also
// before the dialog; a note that only contains the words is written.
#[test]
fn ledger_refuses_accept_note() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let bad = "pyramid accepted: check x: unit: y";
    let command = format!("stapel ledger add --kind decision --note \"{bad}\" ABC-1");

    // The dialog refuses before it asks.
    common::hook_bash(dir, &command, "auto")
        .code(DENY)
        .stderr(predicates::str::contains("stapel pyramid accept"));
    assert_eq!(grant_files(dir), 0);

    // The command itself refuses, with no grant and with no agent variable.
    let out = stapel(dir)
        .args(["ledger", "add", "--kind", "decision", "--note", bad, "ABC-1"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("stapel pyramid accept"));
    assert_eq!(ledger_text(dir), "");

    // A note that does not start with the prefix is written.
    let ok = "pyramid accepted later";
    let command = format!("stapel ledger add --kind decision --note \"{ok}\" ABC-1");
    let (_, replaced) = common::ask(dir, &command);
    assert!(replaced.contains("--grant"), "{replaced}");
    stapel(dir)
        .args(["ledger", "add", "--kind", "decision", "--note", ok, "ABC-1"])
        .assert()
        .success();
    assert_eq!(ledger_text(dir).lines().count(), 1);
    assert!(ledger_text(dir).contains(ok));
}

// AC-11: `stapel next` names `accept-pyramid` when the pyramid guard is the only failed part of the
// newest check run, and `fix-check` for any other failure; the skill names the action.
#[test]
fn next_names_accept() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Description", "### Frame\n\nThe problem.");
    let spec = "| № | Criterion | Test |\n|---|---|---|\n\
                | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |";
    common::set_section(dir, "ABC-1", "Spec", spec);
    common::set_section(
        dir,
        "ABC-1",
        "Plan",
        "Route: full, auto.\n\n1. One (AC-1).\n2. Two (AC-1).",
    );
    common::confirm_sections(dir, "ABC-1");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1: sections"]);

    let action = |dir: &Path| -> String {
        let out = stapel(dir).arg("next").output().unwrap();
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .find(|l| l.starts_with("next: "))
            .unwrap_or_default()
            .to_string()
    };
    let accept = "next: accept-pyramid — stapel pyramid accept ABC-1 --reason \"<text>\"";
    let fix = "next: fix-check — .stapel/tickets/ABC-1/runs.jsonl";

    // Only the pyramid failed: worse and removed.
    put_runs(dir, &[check_line(dir, "run-1", &["unit"])]);
    assert_eq!(action(dir), accept);
    let mut removed: serde_json::Value =
        serde_json::from_str(&check_line(dir, "run-1", &[])).unwrap();
    removed["pyramid"]["outcome"] = "removed".into();
    put_runs(dir, &[removed.to_string()]);
    assert_eq!(action(dir), accept);

    // A bad baseline, an error, and a failed suite beside the pyramid.
    for (name, tweak) in [
        ("bad-baseline", None),
        ("error", None),
        ("suite", Some("fail")),
    ] {
        let mut run: serde_json::Value =
            serde_json::from_str(&check_line(dir, "run-1", &["unit"])).unwrap();
        match tweak {
            None => run["pyramid"]["outcome"] = name.into(),
            Some(o) => run["suite"]["outcome"] = o.into(),
        }
        put_runs(dir, &[run.to_string()]);
        assert_eq!(action(dir), fix, "{name}");
    }

    // An accepted run is a pass: no accept and no fix.
    put_runs(dir, &[check_line(dir, "run-1", &["unit"])]);
    let words = granted(dir, true);
    accept_with(dir, &words).success();
    let next = action(dir);
    assert!(next != accept && next != fix, "{next}");

    // The skill names the action and says that the person gives the reason.
    let skill =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/skill.md"))
            .unwrap();
    let line = skill
        .lines()
        .find(|l| l.contains("`accept-pyramid`"))
        .expect("the skill names accept-pyramid");
    assert!(line.contains("reason") && line.contains("person"), "{line}");
}

// AC-19 (fix XR1-3, XR1-9): a pyramid-only failure that is not at HEAD gets `stapel check`, and accept
// refuses it; accept refuses a run that status does not read as a current failure too.
#[test]
fn accept_needs_run_at_head() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Description", "### Frame\n\nThe problem.");
    let spec = "| № | Criterion | Test |\n|---|---|---|\n\
                | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |";
    common::set_section(dir, "ABC-1", "Spec", spec);
    common::set_section(
        dir,
        "ABC-1",
        "Plan",
        "Route: full, auto.\n\n1. One (AC-1).\n2. Two (AC-1).",
    );
    common::confirm_sections(dir, "ABC-1");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1: sections"]);
    let action = |dir: &Path| -> String {
        let out = stapel(dir).arg("next").output().unwrap();
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .find(|l| l.starts_with("next: "))
            .unwrap_or_default()
            .to_string()
    };
    let accept = "next: accept-pyramid — stapel pyramid accept ABC-1 --reason \"<text>\"";

    // The run, then a commit of runs.jsonl: the run is not at HEAD.
    put_runs(dir, &[check_line(dir, "run-1", &["unit"])]);
    assert_eq!(action(dir), accept);
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1: the run"]);
    assert!(status_line(dir).starts_with("check: fail at"), "{}", status_line(dir));
    let next = action(dir);
    assert!(next.contains("stapel check ABC-1") && next != accept, "{next}");
    let why = refused(dir, &["ABC-1", "--reason", "agreed"]);
    assert!(why.contains("stapel check ABC-1"), "{why}");

    // A run at HEAD is accepted; an uncommitted Plan edit makes it stale and accept refuses it.
    put_runs(dir, &[check_line(dir, "run-2", &["unit"])]);
    assert_eq!(action(dir), accept);
    common::set_section(
        dir,
        "ABC-1",
        "Plan",
        "Route: full, auto.\n\n1. One (AC-1).\n2. Two (AC-1).\n3. Three (AC-1).",
    );
    assert!(status_line(dir).starts_with("check: stale"), "{}", status_line(dir));
    let why = refused(dir, &["ABC-1", "--reason", "agreed"]);
    assert!(why.contains("current"), "{why}");
}

// AC-20 (fix XR2-3): a decision append that fails after the baseline write names the repeat command and
// says that the baseline is written.
#[test]
fn failed_append_names_repeat() {
    let repo = with_run(|_| {});
    let dir = repo.path();
    put_ledger(dir, "");
    let ledger = dir.join(".stapel/process-ledger.jsonl");
    let mut perms = std::fs::metadata(&ledger).unwrap().permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&ledger, perms.clone()).unwrap();
    // Skipped when the process may write a read-only file (root).
    if std::fs::OpenOptions::new().append(true).open(&ledger).is_ok() {
        return;
    }
    let words = granted(dir, true);
    let out = accept_with(dir, &words).code(2).get_output().clone();
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(
        err.contains("stapel pyramid accept ABC-1 --reason \"<text>\""),
        "{err}"
    );
    assert!(err.contains("baseline is written"), "{err}");
    assert_eq!(baseline_levels(dir), expected_levels());
    assert_eq!(ledger_text(dir), "");
}

// AC-13 (fix CR2-3): a granted accept whose baseline write fails has used the grant; a repeat with no
// new dialog is refused with the dialog message (exit 1).
#[test]
fn failed_write_needs_new_dialog() {
    let repo = with_run(|_| {});
    let dir = repo.path();
    std::fs::create_dir_all(dir.join("guards/pyramid.toml")).unwrap();
    let words = granted(dir, true);
    accept_with(dir, &words).code(2);
    assert_eq!(ledger_text(dir), "");
    let out = accept_with(dir, &words).code(1).get_output().clone();
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(!out.stderr.is_empty(), "{out:?}");
    assert_eq!(ledger_text(dir), "");
}

// AC-11 (fix XR2-5): a newest check record with no result or no full head is skipped as `stapel status`
// skips it; `stapel next` and `accept` judge the older run.
#[test]
fn malformed_newest_record() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Description", "### Frame\n\nThe problem.");
    let spec = "| № | Criterion | Test |\n|---|---|---|\n\
                | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |";
    common::set_section(dir, "ABC-1", "Spec", spec);
    common::set_section(
        dir,
        "ABC-1",
        "Plan",
        "Route: full, auto.\n\n1. One (AC-1).\n2. Two (AC-1).",
    );
    common::confirm_sections(dir, "ABC-1");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1: sections"]);
    let action = |dir: &Path| -> String {
        let out = stapel(dir).arg("next").output().unwrap();
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .find(|l| l.starts_with("next: "))
            .unwrap_or_default()
            .to_string()
    };
    let accept = "next: accept-pyramid — stapel pyramid accept ABC-1 --reason \"<text>\"";

    for field in ["result", "head"] {
        let mut bad: serde_json::Value =
            serde_json::from_str(&check_line(dir, "run-2", &["unit"])).unwrap();
        bad.as_object_mut().unwrap().remove(field);
        put_runs(dir, &[check_line(dir, "run-1", &["unit"]), bad.to_string()]);
        assert!(status_line(dir).starts_with("check: fail at"), "{field}: {}", status_line(dir));
        assert_eq!(action(dir), accept, "{field}");
    }

    // Accept judges the older run and names it.
    let words = granted(dir, true);
    accept_with(dir, &words).success();
    assert!(ledger_text(dir).contains("run-1"), "{}", ledger_text(dir));
}
