//! STP-80 step 5: the hook run (the tools Monitor and PowerShell, the limit of 8 seconds).

mod common;

use common::{git_repo, stapel};
use predicates::str::contains;
use serde_json::json;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Exit code with which Claude Code blocks a tool call and shows stderr to the agent.
const DENY: i32 = 2;
const SLOW_TEXT: &str = "stapel: the check took longer than 8 seconds; the call is denied";

fn initialized_repo() -> tempfile::TempDir {
    let repo = git_repo();
    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    repo
}

fn call(dir: &Path, tool: &str, input: serde_json::Value) -> assert_cmd::assert::Assert {
    let payload = json!({
        "session_id": "test",
        "hook_event_name": "PreToolUse",
        "cwd": dir,
        "permission_mode": "auto",
        "tool_name": tool,
        "tool_input": input,
    });
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .assert()
}

// AC-11
#[test]
fn other_shell_tools() {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let state = ".stapel/tickets/ABC-1/state.json";
    // The Bash tool asks for the same command: only that tool shows the dialog.
    call(dir, "Bash", json!({ "command": "stapel ok spec" })).success();
    for tool in ["Monitor", "PowerShell"] {
        call(dir, tool, json!({ "command": "git push" }))
            .code(DENY)
            .stderr(contains("git push is not allowed for agents"));
        call(dir, tool, json!({ "command": format!("echo x > {state}") })).code(DENY);
        call(dir, tool, json!({ "command": "stapel ok spec" }))
            .code(DENY)
            .stderr(contains("run it with the Bash tool"));
        call(dir, tool, json!({ "command": "git status" })).success();
    }
    // A Monitor call without a command, or with an empty one, is allowed.
    call(dir, "Monitor", json!({})).success();
    call(dir, "Monitor", json!({ "command": "" })).success();
    call(dir, "Monitor", json!({ "description": "ws" })).success();
}

/// Runs the hook with `payload` and a `git` first on `PATH` that sleeps 60 seconds. With
/// `keep_open` the standard input stays open after the payload. Returns the exit code, the
/// standard error and the time; kills the hook after 25 seconds.
fn slow_run(dir: &Path, bin: &Path, payload: &str, keep_open: bool) -> (Option<i32>, String, Duration) {
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let mut child = Command::new(assert_cmd::cargo::cargo_bin("stapel"))
        .args(["hook", "pre-tool-use"])
        .current_dir(dir)
        .env("PATH", path)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("CLAUDE_PROJECT_DIR")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let start = Instant::now();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(payload.as_bytes()).unwrap();
    let held = if keep_open {
        Some(stdin)
    } else {
        drop(stdin);
        None
    };
    let mut status = None;
    while start.elapsed() < Duration::from_secs(25) {
        if let Some(s) = child.try_wait().unwrap() {
            status = Some(s);
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let took = start.elapsed();
    if status.is_none() {
        let _ = child.kill();
    }
    drop(held);
    let out = child.wait_with_output().unwrap();
    (
        status.and_then(|s| s.code()),
        String::from_utf8_lossy(&out.stderr).to_string(),
        took,
    )
}

// AC-14
#[test]
fn slow_check_denies() {
    use std::os::unix::fs::PermissionsExt;
    let repo = initialized_repo();
    let dir = repo.path();
    let bin = tempfile::tempdir().unwrap();
    let git = bin.path().join("git");
    std::fs::write(&git, "#!/bin/sh\nsleep 60\n").unwrap();
    std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).unwrap();
    let payload = json!({
        "session_id": "test",
        "hook_event_name": "PreToolUse",
        "cwd": dir,
        "permission_mode": "auto",
        "tool_name": "Bash",
        // A write into the repository asks `git` for the hooks folder.
        "tool_input": { "command": "echo x > notes.txt" },
    })
    .to_string();
    for keep_open in [false, true] {
        let (code, stderr, took) = slow_run(dir, bin.path(), &payload, keep_open);
        assert_eq!(code, Some(DENY), "keep_open {keep_open}: {stderr}");
        assert!(stderr.contains(SLOW_TEXT), "keep_open {keep_open}: {stderr}");
        assert!(took < Duration::from_secs(10), "{took:?}");
    }
}
