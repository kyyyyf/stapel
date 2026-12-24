//! STP-80 step 6: `stapel trust`. The Commands of `.stapel/stapel.toml` are Trusted by the person in
//! their own terminal, or by an agent after a permission dialog that shows every one of them.

mod common;

use common::stapel;
use sha2::{Digest, Sha256};
use std::path::Path;

/// A repository with `stapel init` done and `toml` appended to `.stapel/stapel.toml`.
fn fixture(toml: &str) -> tempfile::TempDir {
    let repo = common::stapel_repo();
    let path = repo.path().join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push('\n');
    text.push_str(toml);
    std::fs::write(&path, text).unwrap();
    repo
}

/// Two Commands.
const TWO: &str = "[worktree]\nsetup = \"make setup\"\n\n[editor]\nopen = \"zed {path}\"\n";

/// Every key of the Commands but `check.command`, which belongs to the other runner.
const ALL: &str = r#"[worktree]
setup = "make setup"

[check]
runner = "cargo"
timeout_secs = 3600
cargo = "/bin/sh"
project = ["npx prettier --check {files}", "echo done"]

[guards]
dir = "guards"

[[guards.check]]
name = "no-todo"
command = "grep -rn TODO src"

[editor]
open = "zed {path}"

[precise]
rust = "rust-analyzer scip . --output {output}"
typescript = "scip-typescript index --output {output}"
"#;

/// The lines of `ALL` as Shown, in the order of the Commands.
const ALL_SHOWN: [&str; 8] = [
    "worktree.setup: make setup",
    "check.cargo: /bin/sh",
    "check.project: npx prettier --check {files}",
    "check.project: echo done",
    "guards.check.no-todo: grep -rn TODO src",
    "editor.open: zed {path}",
    "precise.rust: rust-analyzer scip . --output {output}",
    "precise.typescript: scip-typescript index --output {output}",
];

/// The SHA-256 of the Commands: a JSON list of pairs of key and value.
fn digest(pairs: &[(&str, &str)]) -> String {
    let list: Vec<[&str; 2]> = pairs.iter().map(|(k, v)| [*k, *v]).collect();
    let text = serde_json::to_string(&list).unwrap();
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The lines of the trust file; none when the file is not there.
fn trusted(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(dir.join(".git/stapel/trusted"))
        .map(|t| t.lines().map(String::from).collect())
        .unwrap_or_default()
}

fn grants(dir: &Path) -> usize {
    std::fs::read_dir(common::grants_dir(dir)).map_or(0, |d| d.count())
}

/// The answer of the PreToolUse hook to a Bash command: (exit code, stdout, stderr).
fn hook(dir: &Path, command: &str, mode: &str) -> (Option<i32>, String, String) {
    let payload = serde_json::json!({
        "tool_name": "Bash",
        "cwd": dir,
        "permission_mode": mode,
        "tool_input": { "command": command, "description": "test" },
    });
    let out = stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The reason and the replaced command of an `ask` answer; a panic with the answer otherwise.
fn asked(dir: &Path, command: &str) -> (String, String) {
    let (code, stdout, stderr) = hook(dir, command, "auto");
    let answer: serde_json::Value = serde_json::from_str(&stdout).unwrap_or_default();
    let h = &answer["hookSpecificOutput"];
    assert!(
        code == Some(0) && h["permissionDecision"] == "ask",
        "{command}: exit {code:?}, stdout `{}`, stderr `{}`",
        stdout.trim(),
        stderr.trim()
    );
    (
        h["permissionDecisionReason"].as_str().unwrap().to_string(),
        h["updatedInput"]["command"].as_str().unwrap().to_string(),
    )
}

/// Runs the replaced command in an agent's shell: (exit code, stdout, stderr).
fn run_replaced(dir: &Path, replaced: &str) -> (Option<i32>, String, String) {
    let words: Vec<&str> = replaced.split_whitespace().skip(1).collect();
    let out = stapel(dir)
        .args(&words)
        .env("CLAUDECODE", "1")
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

// AC-18: outside an agent's shell `stapel trust` prints the Commands as Shown, makes them Trusted and
// prints `trusted: <n> commands`; with no Commands it prints `nothing to trust` and writes nothing.
#[test]
fn person_trusts() {
    let repo = fixture(TWO);
    let dir = repo.path();
    let want = "worktree.setup: make setup\neditor.open: zed {path}\ntrusted: 2 commands\n";
    let line = digest(&[("worktree.setup", "make setup"), ("editor.open", "zed {path}")]);
    for round in ["first", "second"] {
        let out = stapel(dir).arg("trust").output().unwrap();
        assert!(
            out.status.success(),
            "{round} run: {:?} {}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&out.stdout), want, "{round} run");
        // The second run adds no line.
        assert_eq!(trusted(dir), vec![line.clone()], "{round} run");
    }

    let empty = fixture("");
    let out = stapel(empty.path()).arg("trust").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "nothing to trust\n");
    assert!(
        !empty.path().join(".git/stapel/trusted").exists(),
        "nothing to trust writes no file"
    );
}

// AC-19: an agent that runs `stapel trust` as one plain command gets a dialog whose reason has every
// line of the Commands as Shown, and the replaced command runs with a grant bound to their SHA-256.
#[test]
fn dialog_shows_every_command() {
    let repo = fixture(ALL);
    let dir = repo.path();
    let (reason, replaced) = asked(dir, "stapel trust");
    for line in ALL_SHOWN {
        assert!(reason.contains(line), "reason lacks `{line}`: {reason}");
    }
    assert!(
        replaced.starts_with("stapel trust --grant ")
            && replaced.split_whitespace().last().is_some_and(|t| t.len() == 32),
        "replaced command: {replaced}"
    );
    assert_eq!(grants(dir), 1);
    let (code, stdout, stderr) = run_replaced(dir, &replaced);
    assert_eq!(code, Some(0), "stderr `{stderr}`");
    assert!(stdout.ends_with("trusted: 8 commands\n"), "stdout `{stdout}`");
    let pairs: Vec<(&str, &str)> = ALL_SHOWN
        .iter()
        .map(|l| l.split_once(": ").unwrap())
        .collect();
    assert_eq!(trusted(dir), vec![digest(&pairs)]);
    assert_eq!(grants(dir), 0, "the grant is used");

    // `check.command` of the junit runner.
    let junit = fixture(
        "[check]\nrunner = \"junit\"\ncommand = \"npx jest {file}\"\nreport = \"junit.xml\"\n",
    );
    let (reason, _) = asked(junit.path(), "stapel trust");
    assert!(reason.contains("check.command: npx jest {file}"), "{reason}");

    // An escape character, a line end and U+202E are shown as escapes, never raw.
    let hostile = fixture(
        r#"[worktree]
setup = "echo a\u001b[2Jb\nrm -rf x\u202ec"
"#,
    );
    let (reason, _) = asked(hostile.path(), "stapel trust");
    assert!(
        reason.contains(r"worktree.setup: echo a\u{1b}[2Jb\u{a}rm -rf x\u{202e}c"),
        "{reason}"
    );
    assert!(!reason.contains('\u{1b}') && !reason.contains('\u{202e}'), "{reason}");
    assert!(!reason.contains("\nrm -rf x"), "{reason}");

    // The same for the key: a guard name with a line end and U+202E forges no line of the dialog.
    let named = fixture(
        r#"[check]
runner = "cargo"
timeout_secs = 3600

[guards]
dir = "guards"

[[guards.check]]
name = "a\nworktree.setup: make\u202e"
command = "grep x"
"#,
    );
    let (reason, _) = asked(named.path(), "stapel trust");
    assert!(
        reason.contains(r"guards.check.a\u{a}worktree.setup: make\u{202e}: grep x"),
        "{reason}"
    );
    assert!(!reason.contains("\nworktree.setup: make"), "{reason}");
    assert!(!reason.contains('\u{202e}'), "{reason}");

    // A compound command gets no dialog and no grant, and the run in an agent's shell exits 1.
    let fresh = fixture(TWO);
    let dir = fresh.path();
    let (code, stdout, stderr) = hook(dir, "stapel trust; echo hi", "auto");
    assert!(
        code == Some(0) && stdout.is_empty() && grants(dir) == 0,
        "compound: exit {code:?}, stdout `{}`, stderr `{}`",
        stdout.trim(),
        stderr.trim()
    );
    let out = stapel(dir).arg("trust").env("CLAUDECODE", "1").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(trusted(dir).is_empty());

    // A mode without dialogs is denied, and no grant is issued.
    for mode in ["bypassPermissions", "dontAsk"] {
        let (code, _, stderr) = hook(dir, "stapel trust", mode);
        assert!(
            code == Some(2) && stderr.contains("permission dialog") && stderr.contains(mode),
            "{mode}: exit {code:?}, stderr `{}`",
            stderr.trim()
        );
        assert_eq!(grants(dir), 0, "{mode}");
    }
}

// AC-20: when the lines of the Commands as Shown have more than 4000 characters the guard denies
// `stapel trust`; the person's terminal still trusts them.
#[test]
fn long_commands_need_a_terminal() {
    let denial = "the commands are too long for the dialog; run stapel trust in your own terminal";
    // The line `worktree.setup: ` has 16 characters; the value of each case fills the rest.
    let cases = [
        ("4000 characters", "a".repeat(3984), true),
        ("4001 characters", "a".repeat(3985), false),
        // An escape of one character has 6 characters when shown.
        ("4000 characters of escapes", r"\u001b".repeat(664), true),
        ("4006 characters of escapes", r"\u001b".repeat(665), false),
        // Fewer raw characters than the limit; the escapes pass it.
        ("700 raw characters of escapes", r"\u001b".repeat(700), false),
    ];
    for (name, value, fits) in cases {
        let repo = fixture(&format!("[worktree]\nsetup = \"{value}\"\n"));
        let dir = repo.path();
        let (code, stdout, stderr) = hook(dir, "stapel trust", "auto");
        if fits {
            let answer: serde_json::Value = serde_json::from_str(&stdout).unwrap_or_default();
            assert!(
                code == Some(0)
                    && answer["hookSpecificOutput"]["permissionDecision"] == "ask"
                    && grants(dir) == 1,
                "{name}: exit {code:?}, stdout `{}`, stderr `{}`",
                stdout.trim(),
                stderr.trim()
            );
        } else {
            assert!(
                code == Some(2) && stderr.contains(denial) && grants(dir) == 0,
                "{name}: exit {code:?}, stderr `{}`, {} grants",
                stderr.trim(),
                grants(dir)
            );
            // The person's own terminal has no limit.
            let out = stapel(dir).arg("trust").output().unwrap();
            assert!(
                out.status.success()
                    && String::from_utf8_lossy(&out.stdout).ends_with("trusted: 1 commands\n"),
                "{name}: terminal: {:?} {}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(trusted(dir).len(), 1, "{name}");
        }
    }
}

// AC-21: in an agent's shell `stapel trust` with no grant, with a grant of the agent's own, with a grant
// of a dialog whose Commands changed since, or with a used grant exits 1 and Trusts nothing.
#[test]
fn grant_is_needed() {
    let repo = fixture(TWO);
    let dir = repo.path();
    let agent = |extra: &[&str]| {
        let out = stapel(dir)
            .arg("trust")
            .args(extra)
            .env("CLAUDECODE", "1")
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };

    // No grant, under both variables; a grant of the agent's own.
    for var in ["CLAUDECODE", "CLAUDE_CODE_ENTRYPOINT"] {
        let out = stapel(dir).arg("trust").env(var, "1").output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{var}: no grant");
        assert!(trusted(dir).is_empty(), "{var}: no grant");
    }
    let (code, stderr) = agent(&["--grant", "abc"]);
    assert_eq!(code, Some(1), "own grant: {stderr}");
    assert!(stderr.contains("the grant does not match"), "own grant: {stderr}");
    assert!(trusted(dir).is_empty(), "own grant");

    // The file changed after the dialog.
    let (_, replaced) = asked(dir, "stapel trust");
    let toml = dir.join(".stapel/stapel.toml");
    let original = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(&toml, original.replace("make setup", "make other")).unwrap();
    let (code, _, stderr) = run_replaced(dir, &replaced);
    assert_eq!(code, Some(1), "changed after the dialog: {stderr}");
    assert!(
        stderr.contains("the grant does not match"),
        "changed after the dialog: {stderr}"
    );
    assert!(trusted(dir).is_empty(), "changed after the dialog");
    std::fs::write(&toml, &original).unwrap();

    // A grant works once.
    let (_, replaced) = asked(dir, "stapel trust");
    let (code, _, stderr) = run_replaced(dir, &replaced);
    assert_eq!(code, Some(0), "first use: {stderr}");
    assert_eq!(trusted(dir).len(), 1);
    let (code, _, _) = run_replaced(dir, &replaced);
    assert_eq!(code, Some(1), "second use");
    assert_eq!(trusted(dir).len(), 1, "second use adds no line");
}
