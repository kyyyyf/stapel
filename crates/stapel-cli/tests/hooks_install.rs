//! STP-1 AC-6: `stapel init` installs Claude Code hooks into `.claude/settings.json`.

mod common;

use common::{git_repo, read, stapel};
use predicates::str::contains;
use serde_json::{Value, json};
use std::path::Path;

const HOOK_COMMAND: &str = "stapel hook pre-tool-use";
const SETTINGS: &str = ".claude/settings.json";

fn settings(dir: &Path) -> Value {
    serde_json::from_str(&read(dir, SETTINGS)).unwrap()
}

fn stapel_entries(settings: &Value) -> Vec<&Value> {
    settings["hooks"]["PreToolUse"]
        .as_array()
        .map(|a| a.iter().collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter(|e| {
            e["hooks"].as_array().is_some_and(|hs| {
                hs.iter().any(|h| {
                    h["command"]
                        .as_str()
                        .is_some_and(|c| c.contains(HOOK_COMMAND))
                })
            })
        })
        .collect()
}

#[test]
fn hooks_into_missing_settings() {
    let repo = git_repo();
    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success()
        .stdout(contains(SETTINGS));

    let s = settings(repo.path());
    let entries = stapel_entries(&s);
    assert_eq!(entries.len(), 1, "{s:#}");
    let matcher = entries[0]["matcher"].as_str().unwrap();
    for tool in ["Bash", "Write", "Edit", "MultiEdit", "NotebookEdit"] {
        assert!(
            matcher.split('|').any(|m| m == tool),
            "{tool} not in {matcher}"
        );
    }
    assert_eq!(entries[0]["hooks"][0]["type"], "command");
}

// R-2
#[test]
fn hooks_merge_with_foreign_settings() {
    let repo = git_repo();
    let dir = repo.path();
    let foreign = json!({
        "permissions": { "allow": ["Bash(ls:*)"] },
        "model": "opus",
        "hooks": {
            "PreToolUse": [
                { "matcher": "Bash", "hooks": [{ "type": "command", "command": "other-guard" }] }
            ],
            "Stop": [ { "hooks": [{ "type": "command", "command": "notify" }] } ]
        }
    });
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
    std::fs::write(
        dir.join(SETTINGS),
        serde_json::to_string_pretty(&foreign).unwrap(),
    )
    .unwrap();

    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();

    let s = settings(dir);
    assert_eq!(
        s["permissions"]["allow"],
        json!([
            "Bash(ls:*)",
            "Bash(stapel findings import:*)",
            "Bash(stapel findings triage:*)",
            "Bash(stapel ledger add --kind finding:*)",
            "Bash(stapel ledger add --kind catches:*)"
        ])
    );
    assert_eq!(s["model"], foreign["model"]);
    assert_eq!(s["hooks"]["Stop"][0], foreign["hooks"]["Stop"][0]);
    assert_eq!(s["hooks"]["Stop"].as_array().unwrap().len(), 2);
    assert_eq!(
        s["hooks"]["Stop"][1]["hooks"][0]["command"],
        "command -v stapel >/dev/null 2>&1 || exit 0; stapel hook stop 2>/dev/null || exit 0"
    );
    let pre = s["hooks"]["PreToolUse"].as_array().unwrap();
    assert!(pre.contains(&foreign["hooks"]["PreToolUse"][0]), "{s:#}");
    assert_eq!(pre.len(), 2);
    assert_eq!(stapel_entries(&s).len(), 1);
}

#[test]
fn hooks_not_duplicated() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    // Force a second pass that has work to do elsewhere.
    std::fs::remove_file(dir.join(".stapel/allowlist.toml")).unwrap();
    stapel(dir).arg("init").assert().success();

    assert_eq!(stapel_entries(&settings(dir)).len(), 1);
}

// R-2: a settings file that is not JSON is never overwritten.
#[test]
fn refuses_broken_settings() {
    let repo = git_repo();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
    std::fs::write(dir.join(SETTINGS), "{ not json").unwrap();

    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .code(1)
        .stderr(contains(SETTINGS));

    assert_eq!(read(dir, SETTINGS), "{ not json");
    assert!(
        !dir.join(".stapel").exists(),
        "init wrote files before failing"
    );
    assert!(!dir.join(".gitignore").exists());
}

// Question 3: the hook silently does nothing when `stapel` is not on PATH, so init warns.
#[test]
fn warns_when_stapel_missing_from_path() {
    let repo = git_repo();
    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .env("PATH", "/usr/bin:/bin")
        .assert()
        .success()
        .stderr(contains("PATH"));
}

#[test]
fn no_warning_when_stapel_on_path() {
    let repo = git_repo();
    let bin = tempfile::tempdir().unwrap();
    let fake = bin.path().join("stapel");
    std::fs::write(&fake, "#!/bin/sh\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!("{}:/usr/bin:/bin", bin.path().display());

    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .env("PATH", path)
        .assert()
        .success()
        // STP-33 AC-7: the missing build commit is the only warning on stderr; STP-64 AC-5 adds the
        // note of a project with no pyramid target.
        .stderr("warning: this stapel has no build commit, so .github/workflows/stapel-check.yml was not written; reinstall stapel from a clean checkout as docs/install.md says\nnote: no pyramid target; see stapel pyramid propose\n");
}

fn installed_command(dir: &Path) -> String {
    let s = settings(dir);
    stapel_entries(&s)[0]["hooks"][0]["command"]
        .as_str()
        .unwrap()
        .to_string()
}

fn fake_stapel(script: &str) -> tempfile::TempDir {
    let bin = tempfile::tempdir().unwrap();
    let fake = bin.path().join("stapel");
    std::fs::write(&fake, script).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    bin
}

fn run_line(command: &str, path: &str) -> std::process::Output {
    std::process::Command::new("/bin/sh")
        .args(["-c", command])
        .env("PATH", path)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap()
}

// E-4: without `stapel` on PATH the installed hook line blocks the call instead of passing it.
#[test]
fn hook_command_fails_closed_without_stapel() {
    let repo = git_repo();
    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();

    let out = run_line(&installed_command(repo.path()), "/usr/bin:/bin");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("PATH"));
}

// E-4: with `stapel` on PATH the line hands over to `stapel hook pre-tool-use`.
#[test]
fn hook_command_runs_stapel_when_present() {
    let repo = git_repo();
    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let bin = fake_stapel("#!/bin/sh\necho \"$@\" >&2\nexit 7\n");

    let out = run_line(
        &installed_command(repo.path()),
        &format!("{}:/usr/bin:/bin", bin.path().display()),
    );
    // A failing `stapel` is a denial: the line ends with `|| exit 2`.
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("hook pre-tool-use"));
}

// F2-6, E2-4: an old fail-open hook line is replaced by the current one.
#[test]
fn upgrades_old_hook_line() {
    let repo = git_repo();
    let dir = repo.path();
    let old = json!({
        "hooks": { "PreToolUse": [
            { "matcher": "Bash|Write", "hooks": [{ "type": "command", "command": HOOK_COMMAND }] }
        ] }
    });
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
    std::fs::write(
        dir.join(SETTINGS),
        serde_json::to_string_pretty(&old).unwrap(),
    )
    .unwrap();

    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success()
        .stdout(contains("updated: .claude/settings.json"));

    let s = settings(dir);
    assert_eq!(stapel_entries(&s).len(), 1);
    assert_ne!(installed_command(dir), HOOK_COMMAND);
    assert!(installed_command(dir).contains("command -v stapel"));
}

fn pre_push_path(dir: &Path) -> std::path::PathBuf {
    dir.join(".git/hooks/pre-push")
}

fn run_pre_push(dir: &Path, claudecode: Option<&str>) -> std::process::Output {
    let mut cmd = std::process::Command::new(pre_push_path(dir));
    cmd.current_dir(dir)
        .env_remove("CLAUDECODE")
        .env_remove("CLAUDE_CODE_ENTRYPOINT")
        .stdin(std::process::Stdio::null());
    if let Some(v) = claudecode {
        cmd.env("CLAUDECODE", v);
    }
    cmd.output().unwrap()
}

// AC-13: init installs a git pre-push hook that refuses pushes from an agent's environment.
#[test]
fn installs_pre_push_hook() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success()
        .stdout(contains("pre-push"));

    let blocked = run_pre_push(dir, Some("1"));
    assert_ne!(blocked.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&blocked.stderr).contains("agent"));
    assert_eq!(run_pre_push(dir, None).status.code(), Some(0));

    // A second run leaves the hook as it is.
    let before = std::fs::read(pre_push_path(dir)).unwrap();
    stapel(dir)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("already set up"));
    assert_eq!(std::fs::read(pre_push_path(dir)).unwrap(), before);
}

// AC-13: a pre-push hook that is not ours is kept and reported.
#[test]
fn keeps_foreign_pre_push() {
    let repo = git_repo();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join(".git/hooks")).unwrap();
    std::fs::write(pre_push_path(dir), "#!/bin/sh\nexit 0\n").unwrap();

    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success()
        .stderr(contains("pre-push"));

    assert_eq!(read(dir, ".git/hooks/pre-push"), "#!/bin/sh\nexit 0\n");
}

// D2-4: settings.json that is not UTF-8 is refused like broken JSON.
#[test]
fn refuses_non_utf8_settings() {
    let repo = git_repo();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
    std::fs::write(dir.join(SETTINGS), b"\xff\xfe{}").unwrap();

    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .code(1)
        .stderr(contains(SETTINGS));
    assert!(!dir.join(".stapel").exists());
}

fn git_in(dir: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

// E3-8: the hook also recognises Claude Code by CLAUDE_CODE_ENTRYPOINT.
#[test]
fn pre_push_blocks_entrypoint_env() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();

    let out = std::process::Command::new(pre_push_path(dir))
        .current_dir(dir)
        .env_remove("CLAUDECODE")
        .env("CLAUDE_CODE_ENTRYPOINT", "cli")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_ne!(out.status.code(), Some(0));
}

// E3-7, F3-8: a hooks directory outside the repository is left alone, with a warning.
#[test]
fn skips_hooks_dir_outside_repo() {
    let repo = git_repo();
    let dir = repo.path();
    let outside = tempfile::tempdir().unwrap();
    git_in(
        dir,
        &[
            "config",
            "core.hooksPath",
            &outside.path().display().to_string(),
        ],
    );

    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success()
        .stderr(contains("outside the repository"));
    assert!(!outside.path().join("pre-push").exists());
}

// F3-8: our pre-push hook that lost its executable bit gets it back.
#[cfg(unix)]
#[test]
fn repairs_pre_push_exec_bit() {
    use std::os::unix::fs::PermissionsExt;
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    std::fs::set_permissions(pre_push_path(dir), std::fs::Permissions::from_mode(0o644)).unwrap();

    stapel(dir)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("pre-push"));
    let mode = std::fs::metadata(pre_push_path(dir))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o111, 0o111);
}

/// The installed line of both commit-hook entries (STP-14 AC-17).
const POST_LINE: &str =
    "command -v stapel >/dev/null 2>&1 || exit 0; stapel hook post-tool-use 2>/dev/null || exit 0";
/// The hook events of the commit hook.
const POST_EVENTS: [&str; 2] = ["PostToolUse", "PostToolUseFailure"];

/// The entries of `hooks.<event>` that run `stapel hook post-tool-use`.
fn post_entries(s: &Value, event: &str) -> Vec<Value> {
    s["hooks"][event]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|e| {
            e["hooks"].as_array().is_some_and(|hs| {
                hs.iter().any(|h| {
                    h["command"]
                        .as_str()
                        .is_some_and(|c| c.contains("stapel hook post-tool-use"))
                })
            })
        })
        .collect()
}

// STP-14 AC-17: init installs the PostToolUse hook next to the PreToolUse hook, once.
#[test]
fn installs_the_post_tool_use_hook() {
    // Fresh init: one PostToolUse and one PostToolUseFailure entry next to the PreToolUse entry.
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let s = settings(dir);
    assert_eq!(stapel_entries(&s).len(), 1, "{s:#}");
    for event in POST_EVENTS {
        let post = post_entries(&s, event);
        assert_eq!(post.len(), 1, "{event}\n{s:#}");
        assert_eq!(post[0]["matcher"], "Bash", "{event}");
        assert_eq!(post[0]["hooks"].as_array().unwrap().len(), 1, "{event}");
        assert_eq!(post[0]["hooks"][0]["type"], "command", "{event}");
        assert_eq!(post[0]["hooks"][0]["command"], POST_LINE, "{event}");
        assert_eq!(post[0]["hooks"][0]["timeout"], 10, "{event}");
    }

    // A second init changes nothing in the settings.
    let before = read(dir, SETTINGS);
    std::fs::remove_file(dir.join(".stapel/allowlist.toml")).unwrap();
    let out = stapel(dir).arg("init").assert().success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).into_owned();
    assert!(!stdout.contains(SETTINGS), "{stdout}");
    assert_eq!(read(dir, SETTINGS), before);

    // A foreign PostToolUse hook is kept.
    let repo = git_repo();
    let dir = repo.path();
    let foreign = json!({
        "hooks": { "PostToolUse": [
            { "matcher": "Write", "hooks": [{ "type": "command", "command": "formatter" }] }
        ] }
    });
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
    std::fs::write(
        dir.join(SETTINGS),
        serde_json::to_string_pretty(&foreign).unwrap(),
    )
    .unwrap();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let s = settings(dir);
    let all = s["hooks"]["PostToolUse"].as_array().unwrap();
    assert!(all.contains(&foreign["hooks"]["PostToolUse"][0]), "{s:#}");
    assert_eq!(all.len(), 2, "{s:#}");
    for event in POST_EVENTS {
        assert_eq!(post_entries(&s, event).len(), 1, "{event}\n{s:#}");
    }
    assert_eq!(
        s["hooks"]["PostToolUseFailure"].as_array().unwrap().len(),
        1
    );
    assert_eq!(stapel_entries(&s).len(), 1, "{s:#}");
}

// STP-14 AC-17: an existing install gets the PostToolUse entry, with a label per case.
#[test]
fn adds_the_post_hook_to_an_existing_install() {
    const PRE_LINE: &str = "command -v stapel >/dev/null 2>&1 || { echo 'stapel: the stapel binary is not on PATH; the call is denied' >&2; exit 2; }; stapel hook pre-tool-use || exit 2";
    let foreign_pre =
        json!({ "matcher": "Bash", "hooks": [{ "type": "command", "command": "other-guard" }] });
    let foreign_stop = json!([{ "hooks": [{ "type": "command", "command": "notify" }] }]);
    let post_entry = json!({
        "matcher": "Bash",
        "hooks": [{ "type": "command", "command": POST_LINE, "timeout": 10 }]
    });
    // (PreToolUse command, whether the PostToolUse entry is there, label)
    let cases = [
        (
            None,
            false,
            "appended: .claude/settings.json (stapel hooks)",
        ),
        (
            Some(PRE_LINE),
            false,
            "appended: .claude/settings.json (stapel commit hooks)",
        ),
        (
            Some(PRE_LINE),
            true,
            "appended: .claude/settings.json (stapel commit hooks)",
        ),
        (
            Some(HOOK_COMMAND),
            false,
            "updated: .claude/settings.json (stapel hook line)",
        ),
    ];
    for (pre, with_post, label) in cases {
        let repo = git_repo();
        let dir = repo.path();
        let mut pre_list = vec![foreign_pre.clone()];
        if let Some(command) = pre {
            pre_list.push(json!({
                "matcher": "Bash|Monitor|PowerShell|Write|Edit|MultiEdit|NotebookEdit",
                "hooks": [{ "type": "command", "command": command, "timeout": 10, "onFailure": "block" }]
            }));
        }
        let mut start = json!({
            "model": "opus",
            "hooks": { "PreToolUse": pre_list, "Stop": foreign_stop }
        });
        if with_post {
            start["hooks"]["PostToolUse"] = json!([post_entry]);
        }
        std::fs::create_dir_all(dir.join(".claude")).unwrap();
        std::fs::write(
            dir.join(SETTINGS),
            serde_json::to_string_pretty(&start).unwrap(),
        )
        .unwrap();

        let out = stapel(dir)
            .args(["init", "--prefix", "ABC"])
            .assert()
            .success();
        let stdout = String::from_utf8_lossy(&out.get_output().stdout).into_owned();
        assert!(stdout.lines().any(|l| l == label), "{label}\n{stdout}");

        let s = settings(dir);
        assert_eq!(s["model"], "opus", "{s:#}");
        let mut stop_expected = foreign_stop.as_array().unwrap().clone();
        stop_expected.push(json!({
            "hooks": [{
                "type": "command",
                "command": "command -v stapel >/dev/null 2>&1 || exit 0; stapel hook stop 2>/dev/null || exit 0",
                "timeout": 30
            }]
        }));
        assert_eq!(s["hooks"]["Stop"], json!(stop_expected), "{s:#}");
        for event in ["SubagentStop", "SessionEnd"] {
            assert_eq!(s["hooks"][event].as_array().unwrap().len(), 1, "{event}");
        }
        let pre_all = s["hooks"]["PreToolUse"].as_array().unwrap();
        assert!(pre_all.contains(&foreign_pre), "{s:#}");
        assert_eq!(pre_all.len(), 2, "{s:#}");
        assert_eq!(stapel_entries(&s).len(), 1, "{s:#}");
        assert_eq!(installed_command(dir), PRE_LINE);
        for event in POST_EVENTS {
            let post = s["hooks"][event].as_array().unwrap();
            assert_eq!(post.len(), 1, "{label} {event}\n{s:#}");
            assert_eq!(post[0]["matcher"], "Bash", "{event}");
            assert_eq!(post[0]["hooks"][0]["command"], POST_LINE, "{event}");
            assert_eq!(post[0]["hooks"][0]["timeout"], 10, "{event}");
        }
    }
}

// STP-14 AC-17: an older or failing binary behind the commit-hook line reaches no agent.
#[test]
fn hook_line_is_silent_with_an_old_binary() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let s = settings(dir);
    let bin = fake_stapel(
        "#!/bin/sh\necho \"error: unrecognized subcommand 'post-tool-use'\" >&2\nexit 2\n",
    );
    let path = format!("{}:/usr/bin:/bin", bin.path().display());
    for event in POST_EVENTS {
        let entries = post_entries(&s, event);
        assert_eq!(entries.len(), 1, "{event}\n{s:#}");
        let line = entries[0]["hooks"][0]["command"].as_str().unwrap();
        for (what, path) in [
            ("an old binary", path.as_str()),
            ("no binary", "/usr/bin:/bin"),
        ] {
            let out = run_line(line, path);
            assert_eq!(out.status.code(), Some(0), "{event}, {what}: {out:?}");
            assert!(out.stdout.is_empty(), "{event}, {what}: {out:?}");
            assert!(out.stderr.is_empty(), "{event}, {what}: {out:?}");
        }
    }
}

// STP-14 AC-21: a hook event that is not an array is refused and no file changes.
#[test]
fn refuses_a_non_array_hook_event() {
    for event in ["PreToolUse", "PostToolUse", "PostToolUseFailure"] {
        let repo = git_repo();
        let dir = repo.path();
        let mut value = json!({ "hooks": {} });
        value["hooks"][event] = json!({ "matcher": "Bash", "hooks": [] });
        let start = serde_json::to_string_pretty(&value).unwrap();
        std::fs::create_dir_all(dir.join(".claude")).unwrap();
        std::fs::write(dir.join(SETTINGS), &start).unwrap();

        stapel(dir)
            .args(["init", "--prefix", "ABC"])
            .assert()
            .code(1)
            .stderr(contains(format!(
                ".claude/settings.json: the hooks.{event} field must be an array"
            )));
        assert_eq!(read(dir, SETTINGS), start, "{event}");
        assert!(!dir.join(".stapel").exists(), "{event}: init wrote files");
        assert!(!dir.join(".gitignore").exists(), "{event}");
        assert!(!dir.join(".git/hooks/pre-push").exists(), "{event}");
    }
}

// STP-26 AC-11: init installs the three token hooks once, without a matcher.
#[test]
fn token_hooks_installed() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let first = settings(dir);
    stapel(dir).arg("init").assert().success();
    let s = settings(dir);
    assert_eq!(s, first, "a second run changed the settings");
    for (event, name) in [
        ("SubagentStop", "subagent-stop"),
        ("Stop", "stop"),
        ("SessionEnd", "session-end"),
    ] {
        let entries = s["hooks"][event].as_array().unwrap_or_else(|| panic!("{event}: {s:#}"));
        assert_eq!(entries.len(), 1, "{event}: {s:#}");
        assert!(entries[0].get("matcher").is_none(), "{event}");
        assert_eq!(entries[0]["hooks"].as_array().unwrap().len(), 1);
        let hook = &entries[0]["hooks"][0];
        assert_eq!(hook["type"], "command");
        assert_eq!(
            hook["command"],
            format!(
                "command -v stapel >/dev/null 2>&1 || exit 0; stapel hook {name} 2>/dev/null || exit 0"
            )
        );
        assert_eq!(hook["timeout"], 30, "{event}");
    }
    for event in ["PreToolUse", "PostToolUse", "PostToolUseFailure", "SessionStart"] {
        assert!(s["hooks"][event].is_array(), "{event}");
    }
    assert_eq!(s["hooks"]["PreToolUse"].as_array().unwrap().len(), 1);
}

// AC-12: the new entry names seven tools, blocks on every failure and has the field `onFailure`.
#[test]
fn pre_entry_blocks_on_failure() {
    let repo = git_repo();
    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();

    let s = settings(repo.path());
    let entries = stapel_entries(&s);
    assert_eq!(entries.len(), 1, "{s:#}");
    let matcher = entries[0]["matcher"].as_str().unwrap();
    for tool in [
        "Bash",
        "Monitor",
        "PowerShell",
        "Write",
        "Edit",
        "MultiEdit",
        "NotebookEdit",
    ] {
        assert!(
            matcher.split('|').any(|m| m == tool),
            "{tool} not in {matcher}"
        );
    }
    assert_eq!(entries[0]["hooks"][0]["onFailure"], "block");
    let line = installed_command(repo.path());
    assert!(line.trim_end().ends_with("exit 2"), "{line}");

    for script in [
        "#!/bin/sh\nexit 1\n",
        "#!/bin/sh\nexit 134\n",
        "#!/bin/sh\nkill -9 $$\n",
    ] {
        let bin = fake_stapel(script);
        let out = run_line(
            &line,
            &format!("{}:/usr/bin:/bin", bin.path().display()),
        );
        assert_eq!(out.status.code(), Some(2), "{script:?}");
    }
}

// AC-13: an earlier line gets the new line and field; the earlier matcher is replaced, a matcher
// of the person and a changed line stay.
#[test]
fn earlier_pre_entry_is_upgraded() {
    let repo = git_repo();
    let dir = repo.path();
    let earlier_matcher = "Bash|Write|Edit|MultiEdit|NotebookEdit";
    let v010 = "command -v stapel >/dev/null 2>&1 || { echo 'stapel: the stapel binary is not on PATH; the call is denied' >&2; exit 2; }; stapel hook pre-tool-use";
    let changed = "stapel hook pre-tool-use --my-flag";
    let old = json!({
        "hooks": { "PreToolUse": [
            { "matcher": earlier_matcher, "hooks": [{ "type": "command", "command": HOOK_COMMAND }] },
            { "matcher": earlier_matcher, "hooks": [{ "type": "command", "command": v010, "timeout": 10 }] },
            { "matcher": "Bash|Task", "hooks": [{ "type": "command", "command": v010, "timeout": 10 }] },
            { "matcher": earlier_matcher, "hooks": [{ "type": "command", "command": changed }] }
        ] }
    });
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
    std::fs::write(
        dir.join(SETTINGS),
        serde_json::to_string_pretty(&old).unwrap(),
    )
    .unwrap();

    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();

    let s = settings(dir);
    let entries = stapel_entries(&s);
    assert_eq!(entries.len(), 4, "{s:#}");
    let new_line = entries[0]["hooks"][0]["command"].as_str().unwrap();
    assert_ne!(new_line, HOOK_COMMAND);
    assert_ne!(new_line, v010);
    assert!(new_line.trim_end().ends_with("exit 2"), "{new_line}");
    let new_matcher = entries[0]["matcher"].as_str().unwrap();
    for tool in ["Monitor", "PowerShell"] {
        assert!(new_matcher.split('|').any(|m| m == tool), "{new_matcher}");
    }
    assert_eq!(entries[0]["hooks"][0]["onFailure"], "block");

    assert_eq!(entries[1]["hooks"][0]["command"], new_line);
    assert_eq!(entries[1]["matcher"], entries[0]["matcher"]);
    assert_eq!(entries[1]["hooks"][0]["onFailure"], "block");

    assert_eq!(entries[2]["hooks"][0]["command"], new_line);
    assert_eq!(entries[2]["matcher"], "Bash|Task");
    assert_eq!(entries[2]["hooks"][0]["onFailure"], "block");

    assert_eq!(entries[3]["hooks"][0]["command"], changed);
    assert_eq!(entries[3]["matcher"], earlier_matcher);
    assert!(entries[3]["hooks"][0].get("onFailure").is_none());

    let before = read(dir, SETTINGS);
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    assert_eq!(read(dir, SETTINGS), before);
}
