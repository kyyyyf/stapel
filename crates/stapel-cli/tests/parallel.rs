//! STP-27 AC-15 and AC-16: the trial merge of parallel tickets and the stops it writes.

mod common;

use common::{Pair, git_in, set_section, set_spec_time, stapel, two_ticket_worktrees};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Writes `text` to `rel` in `dir` and commits it with git, outside any hook.
fn write_commit(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "wip"]);
}

/// The base text of a numbered file with line `n` replaced.
fn lines_with(total: u32, n: u32, text: &str) -> String {
    (1..=total)
        .map(|i| {
            if i == n {
                format!("{text}\n")
            } else {
                format!("line {i}\n")
            }
        })
        .collect()
}

/// The stop file of the pair `later` and `earlier` for `reason`.
fn stop_path(pair: &Pair, later: &str, earlier: &str) -> PathBuf {
    pair.repo
        .path()
        .join(format!(".git/stapel/stops/{later}/{earlier}-conflict.json"))
}

/// Runs the post-tool-use hook for a commit command in `dir`; the hook's additional context.
fn hook(dir: &Path, env: &[(&str, String)]) -> String {
    let payload = serde_json::json!({
        "hook_event_name": "PostToolUse",
        "tool_name": "Bash",
        "cwd": dir,
        "tool_input": { "command": "git commit -m wip" },
    });
    let mut cmd = stapel(dir);
    cmd.args(["hook", "post-tool-use"])
        .write_stdin(payload.to_string());
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.assert().success().get_output().stdout.clone();
    if out.is_empty() {
        return String::new();
    }
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    v["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .to_string()
}

/// Both tickets commit `rel`; returns the hook's text in `b`.
fn both_change(pair: &Pair, rel: &str, a: &str, b: &str, env: &[(&str, String)]) -> String {
    write_commit(&pair.a, rel, a);
    write_commit(&pair.b, rel, b);
    hook(&pair.b, env)
}

fn conflict_line() -> &'static str {
    "stapel: ABC-2 conflicts with ABC-1 in src/shared.txt; the one merged second solves it"
}

#[test]
fn conflict_stops_the_later() {
    // The same line of one file: the stop of the later ticket and the line.
    let pair = two_ticket_worktrees();
    let said = both_change(
        &pair,
        "src/shared.txt",
        &lines_with(10, 2, "from a"),
        &lines_with(10, 2, "from b"),
        &[],
    );
    assert!(said.contains(conflict_line()), "{said}");
    let stop: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(stop_path(&pair, "ABC-2", "ABC-1")).unwrap())
            .unwrap();
    assert_eq!(stop["kind"], "merge");
    assert_eq!(stop["files"], serde_json::json!(["src/shared.txt"]));
    assert!(stop["at"].as_str().unwrap().ends_with('Z'));
    assert!(!stop_path(&pair, "ABC-1", "ABC-2").exists());
    // The earlier ticket's commit gives the same stop and the same line.
    assert!(hook(&pair.a, &[]).contains(conflict_line()));

    // A change in two places of main.rs: no stop.
    let pair = two_ticket_worktrees();
    let said = both_change(
        &pair,
        "src/main.rs",
        &lines_with(20, 1, "from a"),
        &lines_with(20, 20, "from b"),
        &[],
    );
    assert!(!said.contains("conflicts"), "{said}");
    assert!(!stop_path(&pair, "ABC-2", "ABC-1").exists());

    // Both append a line to the ledger: the union merge gives no stop.
    let pair = two_ticket_worktrees();
    let said = both_change(
        &pair,
        ".stapel/process-ledger.jsonl",
        "{\"n\":0}\n{\"n\":1}\n",
        "{\"n\":0}\n{\"n\":2}\n",
        &[],
    );
    assert!(!said.contains("conflicts"), "{said}");
    assert!(!stop_path(&pair, "ABC-2", "ABC-1").exists());

    // One line of Cargo.lock in both: a stop.
    let pair = two_ticket_worktrees();
    let lock = |v: &str| format!("# lock\nname = \"x\"\nversion = \"{v}\"\nchecksum = \"c\"\n");
    let said = both_change(&pair, "Cargo.lock", &lock("2"), &lock("3"), &[]);
    assert!(
        said.contains(
            "stapel: ABC-2 conflicts with ABC-1 in Cargo.lock; the one merged second solves it"
        ),
        "{said}"
    );
    assert!(stop_path(&pair, "ABC-2", "ABC-1").is_file());

    // GIT_DIR and GIT_INDEX_FILE in the hook's environment: the same result.
    let pair = two_ticket_worktrees();
    write_commit(&pair.a, "src/shared.txt", &lines_with(10, 2, "from a"));
    write_commit(&pair.b, "src/shared.txt", &lines_with(10, 2, "from b"));
    let git_dir = git_in(&pair.b, &["rev-parse", "--absolute-git-dir"])
        .trim()
        .to_string();
    let env = [
        ("GIT_DIR", git_dir.clone()),
        ("GIT_INDEX_FILE", format!("{git_dir}/index")),
    ];
    let said = hook(&pair.b, &env);
    assert!(said.contains(conflict_line()), "{said}");
    assert!(stop_path(&pair, "ABC-2", "ABC-1").is_file());

    // A ticket without spec time: no trial merge.
    let pair = two_ticket_worktrees();
    set_spec_time(&pair.b, "ABC-2", None);
    let said = both_change(
        &pair,
        "src/shared.txt",
        &lines_with(10, 2, "from a"),
        &lines_with(10, 2, "from b"),
        &[],
    );
    assert!(!said.contains("conflicts"), "{said}");
    assert!(!stop_path(&pair, "ABC-2", "ABC-1").exists());
    assert!(!stop_path(&pair, "ABC-1", "ABC-2").exists());

    // Order: the later spec time is the later ticket.
    let pair = two_ticket_worktrees();
    set_spec_time(&pair.a, "ABC-1", Some("2026-01-01T11:00:00Z"));
    set_spec_time(&pair.b, "ABC-2", Some("2026-01-01T10:00:00Z"));
    let said = both_change(
        &pair,
        "src/shared.txt",
        &lines_with(10, 2, "from a"),
        &lines_with(10, 2, "from b"),
        &[],
    );
    assert!(
        said.contains(
            "stapel: ABC-1 conflicts with ABC-2 in src/shared.txt; the one merged second solves it"
        ),
        "{said}"
    );
    assert!(stop_path(&pair, "ABC-1", "ABC-2").is_file());
    assert!(!stop_path(&pair, "ABC-2", "ABC-1").exists());

    // The same second: the higher key is the later ticket.
    let pair = two_ticket_worktrees();
    set_spec_time(&pair.a, "ABC-1", Some("2026-01-01T10:00:00Z"));
    set_spec_time(&pair.b, "ABC-2", Some("2026-01-01T10:00:00Z"));
    let said = both_change(
        &pair,
        "src/shared.txt",
        &lines_with(10, 2, "from a"),
        &lines_with(10, 2, "from b"),
        &[],
    );
    assert!(said.contains(conflict_line()), "{said}");
    assert!(stop_path(&pair, "ABC-2", "ABC-1").is_file());

    // A commit during a rebase, a merge and a cherry-pick: no trial merge, no stop (D11-1).
    for (marker, is_dir) in [
        ("rebase-merge", true),
        ("rebase-apply", true),
        ("MERGE_HEAD", false),
        ("CHERRY_PICK_HEAD", false),
    ] {
        let pair = two_ticket_worktrees();
        write_commit(&pair.a, "src/shared.txt", &lines_with(10, 2, "from a"));
        write_commit(&pair.b, "src/shared.txt", &lines_with(10, 2, "from b"));
        let git_dir = git_in(&pair.b, &["rev-parse", "--absolute-git-dir"])
            .trim()
            .to_string();
        let path = format!("{git_dir}/{marker}");
        if is_dir {
            std::fs::create_dir_all(&path).unwrap();
        } else {
            std::fs::write(&path, "0000000000000000000000000000000000000000\n").unwrap();
        }
        let said = hook(&pair.b, &[]);
        assert!(!said.contains("conflicts"), "{marker}: {said}");
        assert!(!stop_path(&pair, "ABC-2", "ABC-1").exists(), "{marker}");
    }

    // A stops folder that cannot be written: the hook says so (D11-3).
    let pair = two_ticket_worktrees();
    let folder = pair.repo.path().join(".git/stapel");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::write(&folder, "not a folder").unwrap();
    let said = both_change(
        &pair,
        "src/shared.txt",
        &lines_with(10, 2, "from a"),
        &lines_with(10, 2, "from b"),
        &[],
    );
    let want = format!(
        "stop not written: {}",
        stop_path(&pair, "ABC-2", "ABC-1").display()
    );
    assert!(said.contains(&want), "{said}");
    assert!(!said.contains("trial merge not run"), "{said}");
}

/// `stapel next` in `dir`: its stdout.
fn next(dir: &Path, path_env: Option<&str>) -> String {
    let mut cmd = stapel(dir);
    cmd.arg("next");
    if let Some(path) = path_env {
        cmd.env("PATH", path);
    }
    let out = cmd.assert().success().get_output().stdout.clone();
    String::from_utf8_lossy(&out).into_owned()
}

fn conflicting_commits(pair: &Pair) {
    write_commit(&pair.a, "src/shared.txt", &lines_with(10, 2, "from a"));
    write_commit(&pair.b, "src/shared.txt", &lines_with(10, 2, "from b"));
}

#[test]
fn next_runs_the_trial_merge() {
    // A conflicting commit made outside the hook: `next` of either ticket writes the stop.
    for run_in_a in [true, false] {
        let pair = two_ticket_worktrees();
        conflicting_commits(&pair);
        assert!(!stop_path(&pair, "ABC-2", "ABC-1").exists());
        next(if run_in_a { &pair.a } else { &pair.b }, None);
        let stop: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(stop_path(&pair, "ABC-2", "ABC-1")).unwrap(),
        )
        .unwrap();
        assert_eq!(stop["kind"], "merge");
        assert_eq!(stop["files"], serde_json::json!(["src/shared.txt"]));
    }

    // A clean pair: no stop file.
    let pair = two_ticket_worktrees();
    write_commit(&pair.a, "src/main.rs", &lines_with(20, 1, "from a"));
    write_commit(&pair.b, "src/main.rs", &lines_with(20, 20, "from b"));
    next(&pair.b, None);
    next(&pair.a, None);
    let stops = pair.repo.path().join(".git/stapel/stops");
    let files = |dir: &Path| -> usize {
        std::fs::read_dir(dir)
            .map(|d| d.flatten().count())
            .unwrap_or(0)
    };
    assert_eq!(files(&stops.join("ABC-1")), 0);
    assert_eq!(files(&stops.join("ABC-2")), 0);

    // The conflict undone by a new commit: the conflict stop is removed.
    let pair = two_ticket_worktrees();
    conflicting_commits(&pair);
    next(&pair.b, None);
    assert!(stop_path(&pair, "ABC-2", "ABC-1").is_file());
    write_commit(&pair.b, "src/shared.txt", &lines_with(10, 2, "from a"));
    next(&pair.b, None);
    assert!(!stop_path(&pair, "ABC-2", "ABC-1").exists());

    // A stand-in git that exits 128 on merge-tree: the fact, and no stop changed.
    let pair = two_ticket_worktrees();
    conflicting_commits(&pair);
    next(&pair.b, None);
    let before = std::fs::read(stop_path(&pair, "ABC-2", "ABC-1")).unwrap();
    // The undo makes the pair clean; the stand-in must keep the stop.
    write_commit(&pair.b, "src/shared.txt", &lines_with(10, 2, "from a"));
    let real = String::from_utf8(
        std::process::Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let bin = tempfile::tempdir().unwrap();
    let script = bin.path().join("git");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\nfor a in \"$@\"; do\n  if [ \"$a\" = merge-tree ]; then\n    \
             echo 'fatal: stand-in refuses merge-tree' >&2\n    exit 128\n  fi\ndone\n\
             exec {} \"$@\"\n",
            real.trim()
        ),
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap()
    );
    let said = next(&pair.b, Some(&path));
    assert!(
        said.contains("trial merge not run: fatal: stand-in refuses merge-tree"),
        "{said}"
    );
    assert_eq!(
        std::fs::read(stop_path(&pair, "ABC-2", "ABC-1")).unwrap(),
        before
    );

    // `next` with a foreign KEY runs no trial merge (D11-2).
    let pair = two_ticket_worktrees();
    conflicting_commits(&pair);
    let _ = stapel(&pair.b).args(["next", "ABC-1"]).output().unwrap();
    assert!(!stop_path(&pair, "ABC-2", "ABC-1").exists());
    assert!(!stop_path(&pair, "ABC-1", "ABC-2").exists());

    // A stops folder that cannot be written: `next` says so (D11-3).
    let pair = two_ticket_worktrees();
    conflicting_commits(&pair);
    let folder = pair.repo.path().join(".git/stapel");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::write(&folder, "not a folder").unwrap();
    let said = next(&pair.b, None);
    let want = format!(
        "stop not written: {}",
        stop_path(&pair, "ABC-2", "ABC-1").display()
    );
    assert!(said.contains(&want), "{said}");
    assert!(!said.contains("trial merge not run"), "{said}");
}

// ---- STP-27 AC-17 and AC-18: a stopped ticket waits; the base branch is merged before close ----

/// Writes the five sections of `key` in `dir`, confirms them, sets `[check]` and commits a Plan step
/// closed by a word commit: the next action is then `run-check`.
fn build_ready(dir: &Path, key: &str) {
    set_section(dir, key, "Description", "### Frame\n\nThe problem.");
    set_section(dir, key, "Spec", "The spec.");
    set_section(dir, key, "Design", "The design.");
    set_section(dir, key, "Proof", "The proof.");
    set_section(dir, key, "Plan", "Route: light, auto.\n\n1. One.");
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 900\n");
    std::fs::write(&toml, text).unwrap();
    for section in ["spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", section]).assert().success();
    }
    write_commit(dir, "src/note.txt", "note\n");
    git_in(
        dir,
        &["commit", "-q", "--allow-empty", "-m", &format!("{key} step 1 skip: nothing")],
    );
}

const RUN_CHECK_B: &str = "next: run-check — stapel check ABC-2";
const DEPEND_B: &str = "next: dependency-review — stapel depends ABC-2";

/// The dependency review of ABC-2 against ABC-1 is asked for and then done: `stapel depends` names
/// the round and one LOW record `no dependency found` of that round is imported (STP-27 AC-20).
fn dependency_done(pair: &Pair) {
    let b = pair.b.as_path();
    let out = stapel(b).arg("depends").assert().success().get_output().stdout.clone();
    let text = String::from_utf8(out).unwrap();
    let round = text
        .lines()
        .find_map(|l| l.strip_prefix("round: "))
        .unwrap_or_else(|| panic!("no round line: {text}"))
        .to_string();
    let record = serde_json::json!({
        "id": format!("D-{round}"),
        "ticket": "ABC-2",
        "stage": "dependency",
        "round": round,
        "role": "depends",
        "severity": "LOW",
        "promise": "inside",
        "claim": "no dependency found",
        "catchable_at": "spec",
        "fate": "no-change",
    });
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("in.jsonl");
    std::fs::write(&file, format!("{record}\n")).unwrap();
    stapel(b).args(["findings", "import"]).arg(&file).assert().success();
}

/// The later ticket first has no record of its dependency round: the action, then the record.
fn dependency_asked_and_done(pair: &Pair) {
    let said = next(&pair.b, None);
    assert!(said.lines().any(|l| l == DEPEND_B), "{said}");
    dependency_done(pair);
}

/// The stop file `ABC-2/ABC-1-dependency.json` with `body`.
fn put_dependency_stop(pair: &Pair, body: &str) -> PathBuf {
    let path = pair
        .repo
        .path()
        .join(".git/stapel/stops/ABC-2/ABC-1-dependency.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, body).unwrap();
    path
}

fn merge_stop_body() -> String {
    serde_json::json!({
        "kind": "merge",
        "files": ["src/shared.txt"],
        "at": "2026-01-01T10:00:00Z",
    })
    .to_string()
}

fn spec_stop_body() -> String {
    serde_json::json!({"kind": "spec", "files": [], "at": "2026-01-01T10:00:00Z"}).to_string()
}

fn code_stop_body() -> String {
    serde_json::json!({"kind": "code", "files": [], "at": "2026-01-01T10:00:00Z"}).to_string()
}

/// The pre-tool-use hook for a Write of `rel` in `dir`: the assertion on its answer.
fn write_hook(dir: &Path, rel: &str) -> assert_cmd::assert::Assert {
    let payload = serde_json::json!({
        "tool_name": "Write",
        "cwd": dir,
        "permission_mode": "auto",
        "tool_input": { "file_path": dir.join(rel), "content": "x" },
    });
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .assert()
}

/// Gives `key` in `dir` a Spec whose confirmation is fresh (`fresh`) or stale.
fn spec_confirmation(dir: &Path, key: &str, fresh: bool) {
    set_section(dir, key, "Spec", "The spec.");
    let digest = Sha256::digest(b"The spec.");
    let hash: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let path = dir.join(format!(".stapel/tickets/{key}/state.json"));
    let mut state: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    state["confirmations"] = serde_json::json!([{
        "section": "spec",
        "by": "test-user",
        "at": "2026-01-01T10:00:00Z",
        "hash": if fresh { format!("sha256:{hash}") } else { "sha256:old".to_string() },
        "normal_form": 1,
    }]);
    std::fs::write(&path, state.to_string()).unwrap();
}

const WAIT_LINE: &str = "blocked: ABC-2 waits for ABC-1 (";

#[test]
fn stopped_ticket_waits() {
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let b = &pair.b;
    dependency_asked_and_done(&pair);

    // Without a stop: no wait, and a code write passes.
    let said = next(b, None);
    assert!(said.contains(RUN_CHECK_B), "{said}");
    assert!(!said.contains("waits for"), "{said}");
    write_hook(b, "crates/x.rs").success();

    // A `code` stop, the earlier ticket not closed on the base branch: the fact and the action.
    put_dependency_stop(&pair, &code_stop_body());
    let said = next(b, None);
    assert!(said.contains("blocked: ABC-2 waits for ABC-1 (needs its code)"), "{said}");
    assert!(said.lines().any(|l| l == "next: wait — ABC-1"), "{said}");
    assert!(!said.contains("run-check"), "{said}");
    let json = {
        let out = stapel(b).args(["next", "--json"]).assert().success();
        String::from_utf8(out.get_output().stdout.clone()).unwrap()
    };
    assert!(json.contains("\"action\":\"wait\""), "{json}");

    // The guard denies a code write and keeps `.stapel/` and `docs/` open.
    write_hook(b, "crates/x.rs")
        .code(2)
        .stderr(predicates::str::contains("ABC-2 waits for ABC-1"));
    write_hook(b, ".stapel/note.md").success();
    write_hook(b, "docs/note.md").success();

    // A stop file that is not JSON, and one over 64 KiB: the same wait, the earlier key from the name.
    let stop_of = |size: usize| {
        serde_json::json!({
            "kind": "merge",
            "files": ["x".repeat(size)],
            "at": "2026-01-01T10:00:00Z",
        })
        .to_string()
    };
    for body in ["{".to_string(), stop_of(65 * 1024)] {
        put_dependency_stop(&pair, &body);
        let said = next(b, None);
        assert!(
            said.contains("blocked: ABC-2 waits for ABC-1 (unreadable stop file)"),
            "{said}"
        );
        assert!(said.lines().any(|l| l == "next: wait — ABC-1"), "{said}");
        write_hook(b, "crates/x.rs").code(2);
    }
    // A valid file of 5 KiB is read: its kind `merge` is a warning (STP-79 AC-15).
    put_dependency_stop(&pair, &stop_of(5 * 1024));
    let said = next(b, None);
    assert!(!said.contains("unreadable stop file"), "{said}");
    assert!(said.lines().any(|l| l == "warning: ABC-2 and ABC-1: (no text)"), "{said}");

    // A real conflict stop and a `spec` dependency stop of one pair, the earlier spec fresh: the
    // conflict is a warning and stops nothing.
    std::fs::remove_file(pair.repo.path().join(".git/stapel/stops/ABC-2/ABC-1-dependency.json"))
        .unwrap();
    spec_confirmation(&pair.a, "ABC-1", true);
    dependency_done(&pair);
    conflicting_commits(&pair);
    put_dependency_stop(&pair, &spec_stop_body());
    let said = next(b, None);
    assert!(stop_path(&pair, "ABC-2", "ABC-1").is_file(), "{said}");
    assert!(
        said.contains(
            "warning: ABC-2 conflicts with ABC-1 in src/shared.txt; the one merged second solves it"
        ),
        "{said}"
    );
    assert_eq!(said.matches(WAIT_LINE).count(), 0, "{said}");
    assert!(!said.contains("next: wait"), "{said}");
    write_hook(b, "crates/x.rs").success();

    // Wait fixes (D12-3): the stops folder of the ticket cannot be read: code writes are denied.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    let folder = pair.repo.path().join(".git/stapel/stops/ABC-2");
    std::fs::create_dir_all(folder.parent().unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::write(&folder, "not a folder").unwrap();
    write_hook(&pair.b, "crates/x.rs")
        .code(2)
        .stderr(predicates::str::contains("ABC-2 waits for"));
    write_hook(&pair.b, ".stapel/note.md").success();

    // Wait fixes (D12-3): the own state.json is not JSON: code writes are denied as a wait.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    let state = pair.b.join(".stapel/tickets/ABC-2/state.json");
    let saved = std::fs::read_to_string(&state).unwrap();
    std::fs::write(&state, "{").unwrap();
    write_hook(&pair.b, "crates/x.rs")
        .code(2)
        .stderr(predicates::str::contains("ABC-2 waits for"));
    // Unreadable own state (C34-1): `next` takes the wait, not `new-ticket`.
    let said = next(&pair.b, None);
    assert!(said.contains("blocked: ABC-2 waits for unknown ("), "{said}");
    assert!(said.lines().any(|l| l == "next: wait — unknown"), "{said}");
    assert!(!said.contains("new-ticket"), "{said}");
    std::fs::write(&state, saved).unwrap();

    // Wait fixes (D12-5): a guard decision keeps an obsolete stop file, `next` removes it. The
    // stop is not JSON, and its earlier ticket is closed in HEAD.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    let closed = serde_json::json!({
        "key": "ABC-1",
        "closed": {"by": "test-user", "at": "2026-01-02T10:00:00Z", "reason": "done"},
    })
    .to_string();
    write_commit(&pair.b, ".stapel/tickets/ABC-1/state.json", &closed);
    let stop = put_dependency_stop(&pair, "{");
    let _ = write_hook(&pair.b, "crates/x.rs").try_success();
    assert!(stop.is_file(), "a guard decision removed the stop");
    next(&pair.b, None);
    assert!(!stop.exists(), "next left the obsolete stop");

    // Wait fixes (D12-6): a stopped ticket with a dirty tree keeps the commit action.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    std::fs::write(pair.b.join("src/dirty.txt"), "dirty\n").unwrap();
    put_dependency_stop(&pair, &code_stop_body());
    let said = next(&pair.b, None);
    assert!(said.contains("blocked: ABC-2 waits for ABC-1 (needs its code)"), "{said}");
    assert!(said.lines().any(|l| l.starts_with("next: commit")), "{said}");
    assert!(!said.contains("next: wait"), "{said}");

    // Wait fixes (D12-6): a stopped ticket in the spec stage shows the blocked line.
    let pair = two_ticket_worktrees();
    put_dependency_stop(&pair, &code_stop_body());
    let said = next(&pair.b, None);
    assert!(said.contains("blocked: ABC-2 waits for ABC-1 (needs its code)"), "{said}");
    assert!(!said.contains("next: wait"), "{said}");
}

#[test]
fn spec_kind_waits_for_the_spec() {
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let b = &pair.b;
    dependency_asked_and_done(&pair);

    // The earlier spec is fresh: no wait. Each new confirmation of the earlier spec is a new
    // dependency round, done before the stop of the test is put in place.
    spec_confirmation(&pair.a, "ABC-1", true);
    dependency_done(&pair);
    put_dependency_stop(&pair, &spec_stop_body());
    let said = next(b, None);
    assert!(said.contains(RUN_CHECK_B), "{said}");
    assert!(!said.contains("waits for"), "{said}");
    write_hook(b, "crates/x.rs").success();

    // The earlier spec is stale: the wait.
    spec_confirmation(&pair.a, "ABC-1", false);
    dependency_done(&pair);
    put_dependency_stop(&pair, &spec_stop_body());
    let said = next(b, None);
    assert!(said.contains(WAIT_LINE), "{said}");
    assert!(said.lines().any(|l| l == "next: wait — ABC-1"), "{said}");
    write_hook(b, "crates/x.rs").code(2);
    write_hook(b, ".stapel/note.md").success();

    // The earlier ticket has no spec confirmation: the wait.
    set_spec_time(&pair.a, "ABC-1", None);
    let said = next(b, None);
    assert!(said.contains(WAIT_LINE), "{said}");

    // Fresh again: no wait.
    spec_confirmation(&pair.a, "ABC-1", true);
    let said = next(b, None);
    assert!(!said.contains("waits for"), "{said}");
}

const CODE_WAIT: &str = "blocked: ABC-2 waits for ABC-1 (needs its code)";

/// The stop file of a `spec` and a `code` record of one pair.
fn spec_and_code_stop_body() -> String {
    serde_json::json!({
        "stops": [{"kind": "spec"}, {"kind": "code"}],
        "files": [],
        "at": "2026-01-01T10:00:00Z",
    })
    .to_string()
}

#[test]
fn code_kind_waits_for_the_merge() {
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let b = &pair.b;
    let base = base_name(&pair);
    dependency_asked_and_done(&pair);

    // The earlier Spec is confirmed, and then stale: the `code` stop stays with its own reason.
    for fresh in [true, false] {
        spec_confirmation(&pair.a, "ABC-1", fresh);
        // Each new confirmation of the earlier Spec is a new dependency round.
        dependency_done(&pair);
        put_dependency_stop(&pair, &code_stop_body());
        let said = next(b, None);
        assert!(said.lines().any(|l| l == CODE_WAIT), "{said}");
        assert!(said.lines().any(|l| l == "next: wait — ABC-1"), "{said}");
        assert_eq!(said.matches("waits for").count(), 1, "{said}");
        write_hook(b, "crates/x.rs").code(2);
    }

    // A `spec` and a `code` record of one pair, the Spec fresh: one wait, the `code` one.
    spec_confirmation(&pair.a, "ABC-1", true);
    put_dependency_stop(&pair, &spec_and_code_stop_body());
    let said = next(b, None);
    assert!(said.lines().any(|l| l == CODE_WAIT), "{said}");
    assert_eq!(said.matches("waits for").count(), 1, "{said}");
    write_hook(b, "crates/x.rs").code(2);

    // The base branch holds the close and `HEAD` does not: the stop stays, `merge-main` takes the
    // place of `wait`; the worktree and the branch of the earlier ticket are there.
    let stop = put_dependency_stop(&pair, &code_stop_body());
    let closed = serde_json::json!({
        "key": "ABC-1",
        "closed": {"by": "test-user", "at": "2026-01-02T10:00:00Z", "reason": "done"},
    })
    .to_string();
    commit_on_base(&pair, ".stapel/tickets/ABC-1/state.json", &closed);
    let merge_main = format!("next: merge-main — git merge {base}");
    let said = next(b, None);
    assert!(said.lines().any(|l| l == CODE_WAIT), "{said}");
    assert!(said.lines().any(|l| l == merge_main), "{said}");
    assert!(!said.contains("next: wait"), "{said}");
    assert!(stop.is_file(), "the stop was removed");
    write_hook(b, "crates/x.rs").code(2);

    // The worktree and the branch of the earlier ticket are removed: the stop stays.
    git_in(pair.repo.path(), &["worktree", "remove", "--force", pair.a.to_str().unwrap()]);
    git_in(pair.repo.path(), &["branch", "-D", "ABC-1"]);
    let said = next(b, None);
    assert!(said.lines().any(|l| l == CODE_WAIT), "{said}");
    assert!(said.lines().any(|l| l == merge_main), "{said}");
    assert!(stop.is_file(), "the stop was removed");
    write_hook(b, "crates/x.rs").code(2);

    // `HEAD` holds the close: the stop is gone.
    git_in(b, &["merge", "-q", "--no-edit", &base]);
    let said = next(b, None);
    assert!(!said.contains("waits for"), "{said}");
    assert!(!said.contains("merge-main"), "{said}");
    assert!(!stop.exists(), "the stop stayed after the merge");
    write_hook(b, "crates/x.rs").success();

    // The close on the base branch and an open step: `merge-main`, not `wait`, also when the
    // worktree and the branch of the earlier ticket are removed; the open step is a `build-step`
    // or, after its RED, a `green-step`.
    for stage in ["build-step", "green-step"] {
        let pair = two_ticket_worktrees();
        at_stage(&pair, "build-step");
        let b = &pair.b;
        let base = base_name(&pair);
        if stage == "green-step" {
            let path = b.join("crates/tiny/tests/t1.rs");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "#[test]\nfn t() {\n    assert!(true);\n}\n").unwrap();
            git_in(b, &["add", "-A"]);
            git_in(b, &["commit", "-q", "-m", "ABC-2 step 1 RED: test"]);
        }
        let said = next(b, None);
        assert!(said.lines().any(|l| l.starts_with(&format!("next: {stage}"))), "{stage}: {said}");
        let stop = put_dependency_stop(&pair, &code_stop_body());
        // Before the close on the base branch: `wait`.
        let said = next(b, None);
        assert!(said.lines().any(|l| l == "next: wait — ABC-1"), "{stage}: {said}");
        commit_on_base(&pair, ".stapel/tickets/ABC-1/state.json", &closed);
        let merge_main = format!("next: merge-main — git merge {base}");
        for removed in [false, true] {
            if removed {
                git_in(
                    pair.repo.path(),
                    &["worktree", "remove", "--force", pair.a.to_str().unwrap()],
                );
                git_in(pair.repo.path(), &["branch", "-D", "ABC-1"]);
            }
            let said = next(b, None);
            assert!(said.lines().any(|l| l == CODE_WAIT), "{stage} {removed}: {said}");
            assert!(said.lines().any(|l| l == merge_main), "{stage} {removed}: {said}");
            assert!(!said.contains("next: wait"), "{stage} {removed}: {said}");
            assert!(stop.is_file(), "{stage} {removed}: the stop was removed");
            write_hook(b, "crates/x.rs").code(2);
        }
    }

    // A `spec` and a `code` entry of one pair, the earlier Spec stale: two Stops, two lines.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    spec_confirmation(&pair.a, "ABC-1", false);
    dependency_done(&pair);
    put_dependency_stop(&pair, &spec_and_code_stop_body());
    let said = next(&pair.b, None);
    assert!(said.lines().any(|l| l == CODE_WAIT), "{said}");
    assert!(
        said.lines().any(|l| l == "blocked: ABC-2 waits for ABC-1 (spec of ABC-1 is stale)"),
        "{said}"
    );
    assert_eq!(said.matches("waits for").count(), 2, "{said}");

    // A `code` entry that names no Plan step (a record without `waits` steps, `import` refuses a
    // record without `waits` itself) stops the whole ticket, in every stage.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    let body = serde_json::json!({
        "stops": [{"kind": "code", "claim": "it needs the code of the earlier ticket"}],
        "files": [],
        "at": "2026-01-01T10:00:00Z",
    })
    .to_string();
    put_dependency_stop(&pair, &body);
    let said = next(&pair.b, None);
    assert!(said.lines().any(|l| l == CODE_WAIT), "{said}");
    write_hook(&pair.b, "crates/x.rs").code(2);
}

// ---- STP-79 AC-7 to AC-9: a Warning stops nothing ----

/// Writes and confirms the five sections of `key` in `dir`; the config has `[check]` when `check`.
fn confirm_plan(dir: &Path, key: &str, check: bool) {
    set_section(dir, key, "Description", "### Frame\n\nThe problem.");
    set_section(
        dir,
        key,
        "Spec",
        "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | The spec. | t |",
    );
    set_section(dir, key, "Design", "The design.");
    set_section(dir, key, "Proof", "The proof.");
    set_section(dir, key, "Plan", "Route: light, auto.\n\n1. One (AC-1).");
    if check {
        let toml = dir.join(".stapel/stapel.toml");
        let mut text = std::fs::read_to_string(&toml).unwrap();
        text.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 900\n");
        std::fs::write(&toml, text).unwrap();
    }
    for section in ["spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", section]).assert().success();
    }
}

/// Puts ABC-2 at the build stage `stage` (`build-step`, `run-check`, `code-review` or `close`) with its
/// dependency round done; the stage names the action of `stapel next`.
fn at_stage(pair: &Pair, stage: &str) {
    let b = pair.b.as_path();
    confirm_plan(b, "ABC-2", matches!(stage, "build-step" | "run-check"));
    if stage != "build-step" {
        write_commit(b, "src/note.txt", "note\n");
        git_in(b, &["commit", "-q", "--allow-empty", "-m", "ABC-2 step 1 skip: nothing"]);
    }
    dependency_asked_and_done(pair);
    if stage == "close" {
        set_section(b, "ABC-2", "Review", "Reviewed: no findings.");
        set_section(b, "ABC-2", "Summary", "Done.");
        git_in(b, &["add", "-A"]);
        git_in(b, &["commit", "-q", "-m", "ABC-2: review and summary"]);
        let record = serde_json::json!({
            "id": "R-1",
            "ticket": "ABC-2",
            "stage": "code-review",
            "round": "1",
            "role": "reviewer",
            "severity": "LOW",
            "promise": "inside",
            "claim": "no finding",
            "catchable_at": "spec",
            "fate": "defer",
        });
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("in.jsonl");
        std::fs::write(&file, format!("{record}\n")).unwrap();
        stapel(b).args(["findings", "import"]).arg(&file).assert().success();
    }
    let said = next(b, None);
    assert!(said.lines().any(|l| l.starts_with(&format!("next: {stage}"))), "{stage}: {said}");
}

/// Imports a MEDIUM record of ABC-2 with `waits: merge` into the current dependency round.
fn merge_record(pair: &Pair, claim: &str) {
    let out = stapel(&pair.b).arg("depends").assert().success().get_output().stdout.clone();
    let text = String::from_utf8(out).unwrap();
    let round = text
        .lines()
        .find_map(|l| l.strip_prefix("round: "))
        .unwrap_or_else(|| panic!("no round line: {text}"))
        .to_string();
    let record = serde_json::json!({
        "id": "D-M1",
        "ticket": "ABC-2",
        "stage": "dependency",
        "round": round,
        "role": "depends",
        "severity": "MEDIUM",
        "promise": "inside",
        "claim": claim,
        "catchable_at": "spec",
        "fate": "defer",
        "waits": "merge",
    });
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("in.jsonl");
    std::fs::write(&file, format!("{record}\n")).unwrap();
    stapel(&pair.b).args(["findings", "import"]).arg(&file).assert().success();
}

const SHARED_WARNING: &str =
    "warning: ABC-2 conflicts with ABC-1 in src/shared.txt; the one merged second solves it";

#[test]
fn warning_stops_nothing() {
    // A `merge` record, a conflict and both, at each stage: the action is the one of the stage, the
    // facts hold no `blocked:` line, and the guard allows a code write.
    for stage in ["build-step", "run-check", "code-review", "close"] {
        for (merge, conflict) in [(true, false), (false, true), (true, true)] {
            let pair = two_ticket_worktrees();
            if conflict {
                conflicting_commits(&pair);
            }
            at_stage(&pair, stage);
            if merge {
                merge_record(&pair, "the code of ABC-1 is useful");
            }
            let said = next(&pair.b, None);
            let label = format!("{stage}, merge {merge}, conflict {conflict}");
            let action = said
                .lines()
                .find(|l| l.starts_with("next: "))
                .unwrap_or_else(|| panic!("{label}: no action: {said}"));
            assert!(action.starts_with(&format!("next: {stage}")), "{label}: {said}");
            assert!(!said.contains("blocked:"), "{label}: {said}");
            assert!(!said.contains("next: wait"), "{label}: {said}");
            assert_eq!(said.contains(SHARED_WARNING), conflict, "{label}: {said}");
            assert_eq!(
                said.contains("warning: ABC-2 and ABC-1: the code of ABC-1 is useful"),
                merge,
                "{label}: {said}"
            );
            write_hook(&pair.b, "crates/x.rs").success();
        }
    }
}

#[test]
fn warning_lines() {
    let warnings = |said: &str| -> Vec<String> {
        said.lines().filter(|l| l.starts_with("warning: ")).map(String::from).collect()
    };

    // One file and two files: the line of the conflict.
    let pair = two_ticket_worktrees();
    conflicting_commits(&pair);
    let said = next(&pair.b, None);
    assert_eq!(warnings(&said), vec![SHARED_WARNING.to_string()], "{said}");
    write_commit(&pair.a, "src/main.rs", &lines_with(20, 2, "from a"));
    write_commit(&pair.b, "src/main.rs", &lines_with(20, 2, "from b"));
    let said = next(&pair.b, None);
    assert_eq!(
        warnings(&said),
        vec![
            "warning: ABC-2 conflicts with ABC-1 in src/main.rs, src/shared.txt; \
             the one merged second solves it"
                .to_string()
        ],
        "{said}"
    );
    // The earlier ticket has no such line.
    let said = next(&pair.a, None);
    assert!(warnings(&said).is_empty(), "{said}");

    // `--json` has the lines in `facts`, with their `warning: `.
    let out = stapel(&pair.b).args(["next", "--json"]).assert().success().get_output().stdout.clone();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let facts: Vec<&str> = v["facts"].as_array().unwrap().iter().filter_map(|f| f.as_str()).collect();
    assert!(
        facts.contains(
            &"warning: ABC-2 conflicts with ABC-1 in src/main.rs, src/shared.txt; \
              the one merged second solves it"
        ),
        "{v}"
    );

    // The claim of a `merge` record: one line of at most 200 characters.
    let pair = two_ticket_worktrees();
    at_stage(&pair, "run-check");
    merge_record(&pair, "the code of ABC-1 is useful");
    let said = next(&pair.b, None);
    assert_eq!(
        warnings(&said),
        vec!["warning: ABC-2 and ABC-1: the code of ABC-1 is useful".to_string()],
        "{said}"
    );
    let pair = two_ticket_worktrees();
    at_stage(&pair, "run-check");
    merge_record(&pair, &format!("{}y\nsecond line", "x".repeat(200)));
    let said = next(&pair.b, None);
    assert_eq!(
        warnings(&said),
        vec![format!("warning: ABC-2 and ABC-1: {}", "x".repeat(200))],
        "{said}"
    );
    assert!(!said.contains("second line"), "{said}");

    // An old stop file with no claim and no list: `(no text)`.
    let pair = two_ticket_worktrees();
    put_dependency_stop(&pair, &merge_stop_body());
    let said = next(&pair.b, None);
    assert_eq!(
        warnings(&said),
        vec!["warning: ABC-2 and ABC-1: (no text)".to_string()],
        "{said}"
    );
    assert!(!said.contains("blocked:"), "{said}");

    // A conflict file that cannot be read: `(unknown files)`. The earlier ticket has no spec time,
    // so no trial merge rewrites the file.
    let pair = two_ticket_worktrees();
    set_spec_time(&pair.a, "ABC-1", None);
    let path = stop_path(&pair, "ABC-2", "ABC-1");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "{").unwrap();
    let said = next(&pair.b, None);
    assert_eq!(
        warnings(&said),
        vec![
            "warning: ABC-2 conflicts with ABC-1 in (unknown files); \
             the one merged second solves it"
                .to_string()
        ],
        "{said}"
    );
    assert!(!said.contains("blocked:"), "{said}");

    // The base branch holds the close of the earlier ticket: the lines are gone.
    let pair = two_ticket_worktrees();
    put_dependency_stop(&pair, &merge_stop_body());
    let said = next(&pair.b, None);
    assert_eq!(warnings(&said).len(), 1, "{said}");
    let closed = serde_json::json!({
        "key": "ABC-1",
        "closed": {"by": "test-user", "at": "2026-01-02T10:00:00Z", "reason": "done"},
    })
    .to_string();
    commit_on_base(&pair, ".stapel/tickets/ABC-1/state.json", &closed);
    let said = next(&pair.b, None);
    assert!(warnings(&said).is_empty(), "{said}");
}

/// The branch checked out in the main checkout.
fn base_name(pair: &Pair) -> String {
    git_in(pair.repo.path(), &["symbolic-ref", "--short", "HEAD"])
        .trim()
        .to_string()
}

/// Commits `rel` with `text` in the main checkout, adding only that file.
fn commit_on_base(pair: &Pair, rel: &str, text: &str) {
    let dir = pair.repo.path();
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    git_in(dir, &["add", rel]);
    git_in(dir, &["commit", "-q", "-m", "base work"]);
}

#[test]
fn merge_main_before_close() {
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let b = &pair.b;
    let base = base_name(&pair);
    let stop = put_dependency_stop(&pair, &merge_stop_body());

    // The base branch gains the earlier ticket's close: `merge-main`, no wait, before the check.
    let closed = serde_json::json!({
        "key": "ABC-1",
        "closed": {"by": "test-user", "at": "2026-01-02T10:00:00Z", "reason": "done"},
    })
    .to_string();
    commit_on_base(&pair, ".stapel/tickets/ABC-1/state.json", &closed);
    let said = next(b, None);
    assert!(
        said.lines().any(|l| l == format!("next: merge-main — git merge {base}")),
        "{said}"
    );
    assert!(!said.contains("waits for"), "{said}");
    assert!(!said.contains("run-check"), "{said}");

    // `close` is refused with the text of AC-18.
    stapel(b)
        .args(["close", "ABC-2", "--reason", "done"])
        .assert()
        .failure()
        .stderr(predicates::str::contains(format!(
            "close needs {base} merged: run git merge {base} and stapel check ABC-2 first"
        )));

    // After the merge: `run-check`, and the stop file is gone.
    git_in(b, &["merge", "-q", "--no-edit", &base]);
    let said = next(b, None);
    assert!(said.contains(RUN_CHECK_B), "{said}");
    assert!(!said.contains("merge-main"), "{said}");
    assert!(!stop.exists(), "the stop of a closed earlier ticket stays");

    // The base branch gains only a `docs/` commit: no `merge-main`.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    commit_on_base(&pair, "docs/note.md", "a note\n");
    let said = next(&pair.b, None);
    assert!(said.contains(RUN_CHECK_B), "{said}");
    assert!(!said.contains("merge-main"), "{said}");
}

// ---- STP-27 AC-23 and AC-24: merge the branch after close; the notice ----

/// Writes `closed` into the `state.json` of `key` in `dir`, without a commit.
fn close_uncommitted(dir: &Path, key: &str) {
    let path = dir.join(format!(".stapel/tickets/{key}/state.json"));
    let mut state: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    state["closed"] = serde_json::json!({
        "by": "test-user",
        "at": "2026-01-02T10:00:00Z",
        "reason": "done",
    });
    std::fs::write(&path, state.to_string()).unwrap();
}

/// Commits the ticket folder of `key` in `dir`.
fn commit_ticket(dir: &Path, key: &str) {
    git_in(dir, &["add", &format!(".stapel/tickets/{key}")]);
    git_in(dir, &["commit", "-q", "-m", &format!("{key} close")]);
}

#[test]
fn merge_branch_after_close() {
    let pair = two_ticket_worktrees();
    let main = pair.repo.path();
    let main_path = git_in(main, &["rev-parse", "--show-toplevel"]).trim().to_string();
    let base = base_name(&pair);
    let merge_line = format!("next: merge-branch — git merge --no-ff ABC-1 (in {main_path})");
    // `stapel next KEY` in `dir`: its stdout.
    let next_key = |dir: &Path, key: &str| -> String {
        let out = stapel(dir).args(["next", key]).assert().success().get_output().stdout.clone();
        String::from_utf8_lossy(&out).into_owned()
    };

    // A foreign KEY shows no `merge-main` of the checkout's own ticket (W-7).
    {
        let other = two_ticket_worktrees();
        build_ready(&other.b, "ABC-2");
        put_dependency_stop(&other, &merge_stop_body());
        // ABC-1 is built in its own worktree and its folder is copied into the ABC-2 worktree with
        // its steps done, so `next ABC-1` can be asked there and would show `merge-main`.
        build_ready(&other.a, "ABC-1");
        let from = other.a.join(".stapel/tickets/ABC-1");
        let to = other.b.join(".stapel/tickets/ABC-1");
        std::fs::create_dir_all(&to).unwrap();
        for name in ["ticket.md", "state.json"] {
            std::fs::copy(from.join(name), to.join(name)).unwrap();
        }
        commit_ticket(&other.b, "ABC-1");
        git_in(
            &other.b,
            &["commit", "-q", "--allow-empty", "-m", "ABC-1 step 1 skip: nothing"],
        );
        let closed = serde_json::json!({
            "key": "ABC-1",
            "closed": {"by": "test-user", "at": "2026-01-02T10:00:00Z", "reason": "done"},
        })
        .to_string();
        commit_on_base(&other, ".stapel/tickets/ABC-1/state.json", &closed);
        let said = next(&other.b, None);
        assert!(said.lines().any(|l| l.starts_with("next: merge-main")), "{said}");
        let said = next_key(&other.b, "ABC-1");
        assert!(!said.contains("merge-main"), "{said}");
        assert!(!said.contains("merge-review"), "{said}");
    }

    // The close is written and not committed: `commit-close`, also with the own KEY (R-10).
    close_uncommitted(&pair.a, "ABC-1");
    let said = next(&pair.a, None);
    assert!(
        said.lines().any(|l| l == "next: commit-close — git commit .stapel/tickets/ABC-1"),
        "{said}"
    );
    assert!(!said.contains("merge-branch"), "{said}");
    let said = next_key(&pair.a, "ABC-1");
    assert!(
        said.lines().any(|l| l == "next: commit-close — git commit .stapel/tickets/ABC-1"),
        "{said}"
    );

    // The close is committed and the base branch lacks it: `merge-branch` with the main path.
    commit_ticket(&pair.a, "ABC-1");
    let said = next(&pair.a, None);
    assert!(said.lines().any(|l| l == merge_line), "{said}");
    assert!(!said.contains("main checkout not ready"), "{said}");
    let said = next_key(&pair.a, "ABC-1");
    assert!(said.lines().any(|l| l == merge_line), "{said}");

    // A ticket that is open asks for no merge of its branch.
    let said = next(&pair.b, None);
    assert!(!said.contains("merge-branch"), "{said}");
    assert!(!said.contains("commit-close"), "{said}");

    // The main checkout on another branch: the fact comes first, the action stays.
    git_in(main, &["checkout", "-q", "-b", "elsewhere"]);
    let said = next(&pair.a, None);
    let lines: Vec<&str> = said.lines().collect();
    assert!(lines[1].starts_with("main checkout not ready: "), "{said}");
    assert!(lines.contains(&merge_line.as_str()), "{said}");
    git_in(main, &["checkout", "-q", &base]);

    // The main checkout with a changed `src/a.rs`: the fact comes first, the action stays.
    std::fs::write(main.join("src/a.rs"), "changed\n").unwrap();
    let said = next(&pair.a, None);
    let lines: Vec<&str> = said.lines().collect();
    assert!(lines[1].starts_with("main checkout not ready: "), "{said}");
    assert!(lines[1].contains("src/a.rs"), "{said}");
    assert!(lines.contains(&merge_line.as_str()), "{said}");
    std::fs::remove_file(main.join("src/a.rs")).unwrap();

    // The base branch holds the close: no merge is asked for.
    git_in(main, &["merge", "-q", "--no-ff", "--no-edit", "ABC-1"]);
    let said = next(&pair.a, None);
    assert!(!said.contains("merge-branch"), "{said}");
    assert!(!said.contains("commit-close"), "{said}");
    assert!(!said.contains("main checkout not ready"), "{said}");

    // A closed, uncommitted ticket without `base_branch` still asks for `commit-close`.
    let pair = two_ticket_worktrees();
    let path = pair.a.join(".stapel/tickets/ABC-1/state.json");
    let mut state: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    state.as_object_mut().unwrap().remove("base_branch");
    std::fs::write(&path, state.to_string()).unwrap();
    close_uncommitted(&pair.a, "ABC-1");
    let said = next(&pair.a, None);
    assert!(
        said.lines().any(|l| l == "next: commit-close — git commit .stapel/tickets/ABC-1"),
        "{said}"
    );
}

#[test]
fn can_go_on_notice() {
    let pair = two_ticket_worktrees();
    let main = pair.repo.path();
    let base = base_name(&pair);
    put_dependency_stop(&pair, &merge_stop_body());
    let notice = format!("can go on: ABC-2 (ABC-1 is merged into {base})");

    // The earlier ticket is not merged into the base branch: no notice.
    let said = next(main, None);
    assert!(!said.contains("can go on"), "{said}");

    // After the merge of the earlier ticket's closed branch: the notice, the `open:` line of the
    // later ticket (STP-36 AC-12), then `new-ticket`.
    close_uncommitted(&pair.a, "ABC-1");
    commit_ticket(&pair.a, "ABC-1");
    git_in(main, &["merge", "-q", "--no-ff", "--no-edit", "ABC-1"]);
    let said = next(main, None);
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines[0], notice, "{said}");
    assert!(lines[1].starts_with("open: ABC-2 — "), "{said}");
    assert!(lines[2].starts_with("next: new-ticket"), "{said}");

    // Inside the worktree of the later ticket there is no notice.
    let said = next(&pair.b, None);
    assert!(!said.contains("can go on"), "{said}");

    // The later ticket is closed itself: no notice.
    close_uncommitted(&pair.b, "ABC-2");
    let said = next(main, None);
    assert!(!said.contains("can go on"), "{said}");
}

#[test]
fn trial_merge_edges() {
    // A stand-in git that fails on merge-tree with the given stderr lines and exit 128.
    fn stand_in(stderr_lines: &[&str]) -> (tempfile::TempDir, String) {
        let real = String::from_utf8(
            std::process::Command::new("sh")
                .args(["-c", "command -v git"])
                .output()
                .unwrap()
                .stdout,
        )
        .unwrap();
        let bin = tempfile::tempdir().unwrap();
        let echoes: String = stderr_lines
            .iter()
            .map(|l| format!("    echo '{l}' >&2\n"))
            .collect();
        let script = bin.path().join("git");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\nfor a in \"$@\"; do\n  if [ \"$a\" = merge-tree ]; then\n{echoes}    \
                 exit 128\n  fi\ndone\nexec {} \"$@\"\n",
                real.trim()
            ),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = format!(
            "{}:{}",
            bin.path().display(),
            std::env::var("PATH").unwrap()
        );
        (bin, path)
    }
    // Every stop file of the repository as (relative name, bytes), sorted.
    fn snapshot(pair: &Pair) -> Vec<(String, Vec<u8>)> {
        let root = pair.repo.path().join(".git/stapel/stops");
        let mut out = Vec::new();
        if let Ok(tickets) = std::fs::read_dir(&root) {
            for t in tickets.flatten() {
                for f in std::fs::read_dir(t.path()).unwrap().flatten() {
                    out.push((
                        format!(
                            "{}/{}",
                            t.file_name().to_string_lossy(),
                            f.file_name().to_string_lossy()
                        ),
                        std::fs::read(f.path()).unwrap(),
                    ));
                }
            }
        }
        out.sort();
        out
    }
    fn stop_files(pair: &Pair, later: &str, earlier: &str) -> serde_json::Value {
        let v: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(stop_path(pair, later, earlier)).unwrap(),
        )
        .unwrap();
        v["files"].clone()
    }

    // A conflict in two files: both are named, in the line and in the stop.
    let pair = two_ticket_worktrees();
    write_commit(&pair.a, "src/shared.txt", &lines_with(10, 2, "from a"));
    write_commit(&pair.a, "src/main.rs", &lines_with(20, 2, "from a"));
    write_commit(&pair.b, "src/shared.txt", &lines_with(10, 2, "from b"));
    write_commit(&pair.b, "src/main.rs", &lines_with(20, 2, "from b"));
    let said = hook(&pair.b, &[]);
    assert!(
        said.contains(
            "stapel: ABC-2 conflicts with ABC-1 in src/main.rs, src/shared.txt; \
             the one merged second solves it"
        ),
        "{said}"
    );
    assert_eq!(
        stop_files(&pair, "ABC-2", "ABC-1"),
        serde_json::json!(["src/main.rs", "src/shared.txt"])
    );

    // Three tickets: each pair gets its own stop.
    let pair = two_ticket_worktrees();
    stapel(pair.repo.path())
        .args(["new", "Third"])
        .assert()
        .success();
    let c = pair.repo.path().join(".claude/worktrees/ABC-3");
    set_spec_time(&c, "ABC-3", Some("2026-01-01T12:00:00Z"));
    write_commit(&pair.a, "src/shared.txt", &lines_with(10, 2, "from a"));
    write_commit(&pair.b, "src/shared.txt", &lines_with(10, 2, "from b"));
    write_commit(&c, "src/shared.txt", &lines_with(10, 2, "from c"));
    let said = hook(&c, &[]);
    assert!(
        said.contains(
            "stapel: ABC-3 conflicts with ABC-1 in src/shared.txt; the one merged second solves it"
        ),
        "{said}"
    );
    assert!(
        said.contains(
            "stapel: ABC-3 conflicts with ABC-2 in src/shared.txt; the one merged second solves it"
        ),
        "{said}"
    );
    next(&pair.b, None);
    assert!(stop_path(&pair, "ABC-3", "ABC-1").is_file());
    assert!(stop_path(&pair, "ABC-3", "ABC-2").is_file());
    assert!(stop_path(&pair, "ABC-2", "ABC-1").is_file());
    assert!(!stop_path(&pair, "ABC-1", "ABC-2").exists());
    assert!(!stop_path(&pair, "ABC-1", "ABC-3").exists());
    assert!(!stop_path(&pair, "ABC-2", "ABC-3").exists());

    // A clean merge of one pair removes only that pair's stop.
    write_commit(&pair.b, "src/shared.txt", &lines_with(10, 2, "from a"));
    next(&pair.b, None);
    assert!(!stop_path(&pair, "ABC-2", "ABC-1").exists());
    assert!(stop_path(&pair, "ABC-3", "ABC-1").is_file());
    assert!(stop_path(&pair, "ABC-3", "ABC-2").is_file());

    // A git failure leaves every stop as it is: `next` and the hook (D11-4).
    let before = snapshot(&pair);
    assert_eq!(before.len(), 2);
    write_commit(&pair.b, "src/main.rs", &lines_with(20, 3, "from b"));
    let (_bin, path) = stand_in(&["fatal: stand-in refuses merge-tree"]);
    let said = next(&pair.b, Some(&path));
    assert!(
        said.contains("trial merge not run: fatal: stand-in refuses merge-tree"),
        "{said}"
    );
    assert_eq!(snapshot(&pair), before);
    let said = hook(&pair.b, &[("PATH", path.clone())]);
    assert!(!said.contains("conflicts"), "{said}");
    assert_eq!(snapshot(&pair), before);

    // Only the first of several stderr lines is in the fact.
    let (_bin2, path2) = stand_in(&["fatal: first line", "hint: second line"]);
    let said = next(&pair.b, Some(&path2));
    assert!(said.contains("trial merge not run: fatal: first line"), "{said}");
    assert!(!said.contains("second line"), "{said}");

    // The same second: `next` makes the higher key the later ticket.
    let pair = two_ticket_worktrees();
    set_spec_time(&pair.a, "ABC-1", Some("2026-01-01T10:00:00Z"));
    set_spec_time(&pair.b, "ABC-2", Some("2026-01-01T10:00:00Z"));
    conflicting_commits(&pair);
    next(&pair.a, None);
    assert!(stop_path(&pair, "ABC-2", "ABC-1").is_file());
    assert!(!stop_path(&pair, "ABC-1", "ABC-2").exists());

    // `next` with the own KEY writes the stop; after its removal a foreign KEY writes none.
    let pair = two_ticket_worktrees();
    conflicting_commits(&pair);
    let out = stapel(&pair.b).args(["next", "ABC-2"]).output().unwrap();
    assert!(out.status.success());
    assert!(stop_path(&pair, "ABC-2", "ABC-1").is_file());
    std::fs::remove_file(stop_path(&pair, "ABC-2", "ABC-1")).unwrap();
    // The folder of ABC-1 exists in this worktree, so the foreign KEY names a known ticket.
    let foreign = pair.b.join(".stapel/tickets/ABC-1");
    std::fs::create_dir_all(&foreign).unwrap();
    for f in std::fs::read_dir(pair.a.join(".stapel/tickets/ABC-1"))
        .unwrap()
        .flatten()
    {
        if f.path().is_file() {
            std::fs::copy(f.path(), foreign.join(f.file_name())).unwrap();
        }
    }
    let out = stapel(&pair.b).args(["next", "ABC-1"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!stop_path(&pair, "ABC-2", "ABC-1").exists());
    assert!(!stop_path(&pair, "ABC-1", "ABC-2").exists());

    // The `stop not written` line holds the path, a colon and an error text (D26-1, D26-2).
    for via_hook in [false, true] {
        let pair = two_ticket_worktrees();
        conflicting_commits(&pair);
        let folder = pair.repo.path().join(".git/stapel");
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::write(&folder, "not a folder").unwrap();
        let said = if via_hook {
            hook(&pair.b, &[])
        } else {
            next(&pair.b, None)
        };
        let prefix = format!(
            "stop not written: {}: ",
            stop_path(&pair, "ABC-2", "ABC-1").display()
        );
        let line = said
            .lines()
            .find(|l| l.starts_with(&prefix))
            .unwrap_or_else(|| panic!("no line {prefix:?} in {said}"));
        assert!(!line[prefix.len()..].trim().is_empty(), "{line}");
    }
}

#[test]
fn wait_edges() {
    fn closed_state(key: &str) -> String {
        serde_json::json!({
            "key": key,
            "closed": {"by": "test-user", "at": "2026-01-02T10:00:00Z", "reason": "done"},
        })
        .to_string()
    }

    // `merge-main` needs no stop: the base branch holds the earlier ticket's close (D12-7).
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let base = base_name(&pair);
    commit_on_base(&pair, ".stapel/tickets/ABC-1/state.json", &closed_state("ABC-1"));
    let said = next(&pair.b, None);
    assert!(
        said.lines().any(|l| l == format!("next: merge-main — git merge {base}")),
        "{said}"
    );
    assert!(!said.contains("waits for"), "{said}");

    // The own key's close on the base branch asks for no merge (D12-7).
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    commit_on_base(&pair, ".stapel/tickets/ABC-2/state.json", &closed_state("ABC-2"));
    let said = next(&pair.b, None);
    assert!(!said.contains("merge-main"), "{said}");
    assert!(said.contains(RUN_CHECK_B), "{said}");

    // `merge-main` comes before the code review (D12-7): no `[check]`, so the review is next.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let toml = pair.b.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let cut = text.find("\n[check]").unwrap();
    std::fs::write(&toml, &text[..cut]).unwrap();
    git_in(&pair.b, &["add", "-A"]);
    git_in(&pair.b, &["commit", "-q", "-m", "ABC-2 step 1 skip: no check"]);
    dependency_asked_and_done(&pair);
    let said = next(&pair.b, None);
    assert!(
        said.lines().any(|l| l.starts_with("next: code-review")),
        "{said}"
    );
    let base = base_name(&pair);
    commit_on_base(&pair, ".stapel/tickets/ABC-1/state.json", &closed_state("ABC-1"));
    let said = next(&pair.b, None);
    assert!(
        said.lines().any(|l| l == format!("next: merge-main — git merge {base}")),
        "{said}"
    );
    assert!(!said.contains("code-review"), "{said}");

    // A `spec` stop whose earlier ticket is closed on the base branch: no wait (D12-8).
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    spec_confirmation(&pair.a, "ABC-1", false);
    dependency_done(&pair);
    put_dependency_stop(&pair, &spec_stop_body());
    let said = next(&pair.b, None);
    assert!(said.contains(WAIT_LINE), "{said}");
    commit_on_base(&pair, ".stapel/tickets/ABC-1/state.json", &closed_state("ABC-1"));
    put_dependency_stop(&pair, &spec_stop_body());
    let said = next(&pair.b, None);
    assert!(!said.contains("waits for"), "{said}");
    write_hook(&pair.b, "crates/x.rs").success();

    // A `spec` stop whose earlier ticket is in no worktree: the wait (D12-8).
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    let path = pair.repo.path().join(".git/stapel/stops/ABC-2/ABC-9-dependency.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, spec_stop_body()).unwrap();
    git_in(&pair.b, &["branch", "ABC-9"]);
    let said = next(&pair.b, None);
    assert!(said.contains("blocked: ABC-2 waits for ABC-9 ("), "{said}");
    assert!(said.lines().any(|l| l == "next: wait — ABC-9"), "{said}");
    write_hook(&pair.b, "crates/x.rs").code(2);

    // An abandoned earlier ticket (no worktree, no branch): `next` removes its stops and gives no
    // wait (R-6).
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    let spec = put_dependency_stop(&pair, &spec_stop_body());
    let conflict = stop_path(&pair, "ABC-2", "ABC-1");
    std::fs::write(&conflict, merge_stop_body()).unwrap();
    git_in(pair.repo.path(), &["worktree", "remove", "--force", pair.a.to_str().unwrap()]);
    git_in(pair.repo.path(), &["branch", "-D", "ABC-1"]);
    let said = next(&pair.b, None);
    assert!(!said.contains("waits for"), "{said}");
    assert!(!spec.exists() && !conflict.exists(), "the abandoned stops stayed");
    write_hook(&pair.b, "crates/x.rs").success();

    // A failed listing removes no stop (E2-3): a stand-in git fails `for-each-ref` and
    // `worktree list`; the earlier ticket is still there, so both stops stay.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    let spec = put_dependency_stop(&pair, &spec_stop_body());
    let conflict = stop_path(&pair, "ABC-2", "ABC-1");
    std::fs::write(&conflict, merge_stop_body()).unwrap();
    let real = String::from_utf8(
        std::process::Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let bin = tempfile::tempdir().unwrap();
    let script = bin.path().join("git");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\nfor a in \"$@\"; do\n  if [ \"$a\" = for-each-ref ] || [ \"$a\" = worktree ]; then\n    \
             echo 'fatal: stand-in refuses listing' >&2\n    exit 128\n  fi\ndone\nexec {} \"$@\"\n",
            real.trim()
        ),
    )
    .unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap()
    );
    next(&pair.b, Some(&path));
    assert!(spec.exists(), "a failed listing removed the spec stop");
    assert!(conflict.exists(), "a failed listing removed the merge stop");

    // The guard text for an unreadable stop (D12-8).
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    put_dependency_stop(&pair, "{");
    write_hook(&pair.b, "crates/x.rs").code(2).stderr(predicates::str::contains(
        "writing crates/x.rs is denied: ABC-2 waits for ABC-1 (unreadable stop file); \
         code waits until the earlier ticket is merged",
    ));

    // A commit through the post-tool-use hook removes a stop whose earlier ticket is closed in
    // HEAD (D28-1).
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    write_commit(&pair.b, ".stapel/tickets/ABC-1/state.json", &closed_state("ABC-1"));
    let stop = put_dependency_stop(&pair, &merge_stop_body());
    hook(&pair.b, &[]);
    assert!(!stop.exists(), "the hook left the obsolete stop");

    // `next` at the build stage with an unreadable stops folder: the blocked line and the wait on
    // `unknown` (D28-3).
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    dependency_asked_and_done(&pair);
    let folder = pair.repo.path().join(".git/stapel/stops/ABC-2");
    std::fs::create_dir_all(folder.parent().unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::write(&folder, "not a folder").unwrap();
    let said = next(&pair.b, None);
    assert!(said.contains("blocked: ABC-2 waits for unknown ("), "{said}");
    assert!(said.lines().any(|l| l == "next: wait — unknown"), "{said}");
}

#[test]
fn merge_branch_edges() {
    let pair = two_ticket_worktrees();
    let main = pair.repo.path();
    let main_path = git_in(main, &["rev-parse", "--show-toplevel"]).trim().to_string();
    let base = base_name(&pair);
    let merge_line = format!("next: merge-branch — git merge --no-ff ABC-1 (in {main_path})");
    close_uncommitted(&pair.a, "ABC-1");
    commit_ticket(&pair.a, "ABC-1");

    // A changed machine file in the main checkout: still ready (D16-2).
    std::fs::write(main.join(".stapel/process-ledger.jsonl"), "{\"n\":1}\n").unwrap();
    std::fs::create_dir_all(main.join(".stapel/tickets/ABC-1")).unwrap();
    std::fs::write(main.join(".stapel/tickets/ABC-1/findings.jsonl"), "{}\n").unwrap();
    let said = next(&pair.a, None);
    assert!(said.lines().any(|l| l == merge_line), "{said}");
    assert!(!said.contains("main checkout not ready"), "{said}");

    // The wrong branch and a changed file at once: both reasons joined by `; ` (D16-4).
    git_in(main, &["checkout", "-q", "-b", "elsewhere"]);
    std::fs::write(main.join("src/a.rs"), "changed\n").unwrap();
    let said = next(&pair.a, None);
    let fact = said
        .lines()
        .position(|l| l.starts_with("main checkout not ready: "))
        .unwrap_or_else(|| panic!("{said}"));
    let merge = said
        .lines()
        .position(|l| l == merge_line)
        .unwrap_or_else(|| panic!("{said}"));
    assert!(fact < merge, "{said}");
    let line = said.lines().nth(fact).unwrap();
    assert_eq!(
        line,
        format!(
            "main checkout not ready: it is on elsewhere, not on {base}; \
             it has changes in src/a.rs"
        ),
        "{said}"
    );
    std::fs::remove_file(main.join("src/a.rs")).unwrap();

    // A detached main checkout.
    git_in(main, &["checkout", "-q", "--detach"]);
    let said = next(&pair.a, None);
    assert!(
        said.lines().any(|l| l == format!("main checkout not ready: it is not on {base}")),
        "{said}"
    );
    assert!(said.lines().any(|l| l == merge_line), "{said}");
    git_in(main, &["checkout", "-q", &base]);

    // An unknown state: the status of the main checkout fails.
    std::fs::write(main.join(".git/index"), "garbage").unwrap();
    let said = next(&pair.a, None);
    assert!(
        said.lines().any(|l| l.starts_with("main checkout not ready: its state is unknown: ")),
        "{said}"
    );
    assert!(said.lines().any(|l| l == merge_line), "{said}");

    // `--json`: the merge step stays and there is no notice.
    let out = stapel(&pair.a).args(["next", "--json"]).assert().success().get_output().stdout.clone();
    let said = String::from_utf8_lossy(&out).into_owned();
    assert!(said.contains("merge-branch"), "{said}");
    assert!(!said.contains("can go on"), "{said}");

    // A closed ticket without `base_branch` whose close is committed: no merge, no commit-close
    // (D30-1).
    let pair = two_ticket_worktrees();
    let path = pair.a.join(".stapel/tickets/ABC-1/state.json");
    let mut state: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    state.as_object_mut().unwrap().remove("base_branch");
    std::fs::write(&path, state.to_string()).unwrap();
    close_uncommitted(&pair.a, "ABC-1");
    commit_ticket(&pair.a, "ABC-1");
    let said = next(&pair.a, None);
    assert!(!said.contains("merge-branch"), "{said}");
    assert!(!said.contains("commit-close"), "{said}");
}

#[test]
fn notice_edges() {
    let pair = two_ticket_worktrees();
    let main = pair.repo.path();
    let base = base_name(&pair);
    let notice = format!("can go on: ABC-2 (ABC-1 is merged into {base})");
    put_dependency_stop(&pair, &merge_stop_body());
    let conflict = pair.repo.path().join(".git/stapel/stops/ABC-2/ABC-1-conflict.json");
    std::fs::write(&conflict, merge_stop_body()).unwrap();
    close_uncommitted(&pair.a, "ABC-1");
    commit_ticket(&pair.a, "ABC-1");
    git_in(main, &["merge", "-q", "--no-ff", "--no-edit", "ABC-1"]);

    // Two stops on one earlier ticket: one notice.
    let said = next(main, None);
    assert_eq!(said.lines().filter(|l| *l == notice).count(), 1, "{said}");
    assert_eq!(said.matches("can go on").count(), 1, "{said}");

    // `--json`: no notice.
    let out = stapel(main).args(["next", "--json"]).assert().success().get_output().stdout.clone();
    let said = String::from_utf8_lossy(&out).into_owned();
    assert!(!said.contains("can go on"), "{said}");

    // A prunable worktree of the later ticket: skipped.
    std::fs::remove_dir_all(&pair.b).unwrap();
    let said = next(main, None);
    assert!(!said.contains("can go on"), "{said}");

    // A detached HEAD: no notice.
    let pair = two_ticket_worktrees();
    let main = pair.repo.path();
    put_dependency_stop(&pair, &merge_stop_body());
    close_uncommitted(&pair.a, "ABC-1");
    commit_ticket(&pair.a, "ABC-1");
    git_in(main, &["merge", "-q", "--no-ff", "--no-edit", "ABC-1"]);
    let said = next(main, None);
    assert!(said.contains("can go on: ABC-2"), "{said}");
    git_in(main, &["checkout", "-q", "--detach"]);
    let said = next(main, None);
    assert!(!said.contains("can go on"), "{said}");
}

/// STP-36 AC-12: the `open:` lines of `stapel next` where no ticket of the branch is open.
#[test]
fn names_open_tickets_of_other_worktrees() {
    let pair = two_ticket_worktrees();
    let main = pair.repo.path();
    let new_ticket = "next: new-ticket — stapel new \"<title>\"";
    // The action of a ticket worktree: the last line of its own `stapel next`.
    let action_of = |dir: &Path| {
        let said = next(dir, None);
        let last = said.lines().last().unwrap().to_string();
        last.strip_prefix("next: ").unwrap().to_string()
    };
    // The `open:` lines and the rest of the output.
    let split = |said: &str| {
        let open: Vec<String> = said
            .lines()
            .filter(|l| l.starts_with("open: "))
            .map(String::from)
            .collect();
        let rest: Vec<String> = said
            .lines()
            .filter(|l| !l.starts_with("open: "))
            .map(String::from)
            .collect();
        (open, rest)
    };
    // The fields of `open: <KEY> — <title> — <path> — next: <action>`.
    let fields = |line: &str| -> Vec<String> {
        line.strip_prefix("open: ")
            .unwrap()
            .splitn(4, " — ")
            .map(String::from)
            .collect()
    };
    let same = |a: &str, b: &Path| {
        Path::new(a).canonicalize().unwrap() == b.canonicalize().unwrap()
    };

    // From main: one line per ticket, sorted by key, before `next:`.
    let said = next(main, None);
    let (open, rest) = split(&said);
    assert_eq!(rest, vec![new_ticket.to_string()], "{said}");
    assert!(said.ends_with(&format!("{new_ticket}\n")), "{said}");
    assert_eq!(open.len(), 2, "{said}");
    for (line, key, title, dir) in [
        (&open[0], "ABC-1", "First", &pair.a),
        (&open[1], "ABC-2", "Second", &pair.b),
    ] {
        let f = fields(line);
        assert_eq!(f[0], key, "{line}");
        assert_eq!(f[1], title, "{line}");
        assert!(same(&f[2], dir), "{line}");
        assert_eq!(f[3], format!("next: {}", action_of(dir)), "{line}");
    }

    // A closed ticket is left out.
    stapel(main).args(["new", "Third"]).assert().success();
    let third = main.join(".claude/worktrees/ABC-3");
    let mut state = common::state_json(&third, "ABC-3");
    state["closed"] =
        serde_json::json!({"by": "test-user", "at": "2026-10-19T10:00:00Z", "reason": "done"});
    std::fs::write(
        third.join(".stapel/tickets/ABC-3/state.json"),
        format!("{state}\n"),
    )
    .unwrap();
    let (open, _) = split(&next(main, None));
    assert_eq!(open.len(), 2, "{open:?}");

    // From a worktree of a branch without a ticket and of a detached HEAD: the same lines; the
    // worktree itself has none.
    let side = main.join(".claude/worktrees/side");
    git_in(
        main,
        &["worktree", "add", "-q", "-b", "side", side.to_str().unwrap()],
    );
    let loose = main.join(".claude/worktrees/loose");
    git_in(
        main,
        &["worktree", "add", "-q", "--detach", loose.to_str().unwrap()],
    );
    let (open_main, _) = split(&next(main, None));
    assert_eq!(open_main.len(), 2, "{open_main:?}");
    for dir in [&side, &loose] {
        let said = next(dir, None);
        let (open, rest) = split(&said);
        assert_eq!(rest, vec![new_ticket.to_string()], "{said}");
        assert_eq!(open.len(), 2, "{said}");
        assert!(open[0].starts_with("open: ABC-1 — First — "), "{said}");
        assert!(open[1].starts_with("open: ABC-2 — Second — "), "{said}");
    }

    // A state that cannot be read: the line of the branch; `next:` still follows.
    let broken = pair.b.join(".stapel/tickets/ABC-2/state.json");
    let good = std::fs::read_to_string(&broken).unwrap();
    std::fs::write(&broken, "{ not json").unwrap();
    let said = next(main, None);
    let (open, rest) = split(&said);
    assert_eq!(rest, vec![new_ticket.to_string()], "{said}");
    assert_eq!(open.len(), 2, "{said}");
    let line = open[1].strip_prefix("open: ").unwrap();
    let parts: Vec<&str> = line.splitn(3, " — ").collect();
    assert_eq!(parts[0], "ABC-2", "{line}");
    assert!(same(parts[1], &pair.b), "{line}");
    assert_eq!(parts[2], "next: unreadable", "{line}");
    std::fs::write(&broken, good).unwrap();

    // A worktree whose folder is gone is skipped.
    std::fs::remove_dir_all(&pair.b).unwrap();
    let said = next(main, None);
    let (open, rest) = split(&said);
    assert_eq!(rest, vec![new_ticket.to_string()], "{said}");
    assert_eq!(open.len(), 1, "{said}");
    assert!(open[0].starts_with("open: ABC-1 — First — "), "{said}");
}
