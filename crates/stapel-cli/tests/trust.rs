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

/// The refusal of a command that would start a Command that is not Trusted.
const NOT_TRUSTED: &str =
    "the commands of .stapel/stapel.toml are not trusted in this clone; run stapel trust";

/// `stapel` in an agent's shell.
fn agent(dir: &Path) -> assert_cmd::Command {
    let mut cmd = stapel(dir);
    cmd.env("CLAUDECODE", "1").timeout(std::time::Duration::from_secs(120));
    cmd
}

/// The person trusts the Commands of the clone at `dir` in their own terminal.
fn person_trusts_commands(dir: &Path) {
    stapel(dir).arg("trust").assert().success();
}

fn git_ok(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Commits the repository on the branch `main`, so that `stapel new` makes a worktree.
fn commit_base(dir: &Path) {
    git_ok(dir, &["branch", "-m", "main"]);
    git_ok(dir, &["config", "user.email", "test-user"]);
    git_ok(dir, &["add", "-A"]);
    git_ok(dir, &["commit", "-q", "-m", "base"]);
}

/// The text of a run's stderr and its exit code.
fn refused(out: &std::process::Output) -> (Option<i32>, String) {
    (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned())
}

// AC-15: in an agent's shell `stapel new` with a setup command that is not Trusted exits 2 and makes no
// branch, folder or ticket; a trusted, a changed, another worktree of the clone and no agent.
#[test]
fn new_waits_for_trust() {
    let repo = fixture("[worktree]\nsetup = \"touch setup-ran\"\n");
    let dir = repo.path();
    commit_base(dir);

    // Not Trusted: nothing is made.
    let out = agent(dir).args(["new", "First"]).output().unwrap();
    let (code, stderr) = refused(&out);
    assert!(
        code == Some(2) && stderr.contains(&format!("stapel: {NOT_TRUSTED}")),
        "not trusted: exit {code:?}, stderr `{stderr}`"
    );
    assert!(git_ok(dir, &["branch", "--list", "ABC-1"]).trim().is_empty());
    assert!(!dir.join(".claude/worktrees").exists());
    assert!(!dir.join(".stapel/tickets/ABC-1").exists());

    // Trusted: the setup runs.
    person_trusts_commands(dir);
    let out = agent(dir).args(["new", "First"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(dir.join(".claude/worktrees/ABC-1/setup-ran").exists());

    // Another worktree of the clone shares the trust.
    let outside = tempfile::tempdir().unwrap();
    let other = outside.path().join("other");
    git_ok(dir, &["worktree", "add", "-q", other.to_str().unwrap(), "-b", "side"]);
    let out = agent(&other).args(["new", "Second"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    // Changed after the trust: asks again.
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(&toml, text.replace("touch setup-ran", "touch setup-ran-2")).unwrap();
    git_ok(dir, &["commit", "-q", "-am", "changed"]);
    let out = agent(dir).args(["new", "Third"]).output().unwrap();
    let (code, stderr) = refused(&out);
    assert!(
        code == Some(2) && stderr.contains(NOT_TRUSTED),
        "changed: exit {code:?}, stderr `{stderr}`"
    );
    assert!(!dir.join(".stapel/tickets/ABC-3").exists());

    // No agent: the setup runs with no trust.
    let plain = fixture("[worktree]\nsetup = \"touch setup-ran\"\n");
    commit_base(plain.path());
    stapel(plain.path()).args(["new", "First"]).assert().success();
    assert!(plain.path().join(".claude/worktrees/ABC-1/setup-ran").exists());

    // No setup command, but another Command: runs.
    let editor = fixture("[editor]\nopen = \"zed {path}\"\n");
    commit_base(editor.path());
    let out = agent(editor.path()).args(["new", "First"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

/// A `[check]` table of the cargo runner with `extra` lines.
fn cargo_check(extra: &str) -> String {
    format!("[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n{extra}\n")
}

// AC-16: in an agent's shell `stapel check`, `stapel suite`, `stapel pyramid --time` and `stapel index
// --precise` that would start a Command that is not Trusted exit 2 before any run and any wait.
#[test]
fn runs_wait_for_trust() {
    let guard = "[guards]\ndir = \"guards\"\n\n[[guards.check]]\nname = \"no-todo\"\ncommand = \"grep -rn TODO src\"\n";
    let junit = "[check]\nrunner = \"junit\"\ncommand = \"npx jest {file}\"\nreport = \"junit.xml\"\n";
    let cases: Vec<(&str, String, Vec<&str>)> = vec![
        ("project", cargo_check("project = [\"echo done\"]"), vec!["check"]),
        ("guard", format!("{}\n{guard}", cargo_check("")), vec!["check"]),
        ("junit command", junit.to_string(), vec!["check"]),
        ("check.cargo", cargo_check("cargo = \"/bin/sh\""), vec!["check"]),
        ("junit command, pyramid", junit.to_string(), vec!["pyramid", "--time"]),
        (
            "check.cargo, pyramid",
            cargo_check("cargo = \"/bin/sh\""),
            vec!["pyramid", "--time"],
        ),
        (
            "check.cargo, suite",
            cargo_check("cargo = \"/bin/sh\""),
            vec!["suite", "fast"],
        ),
        (
            "indexer",
            "[precise]\nrust = \"true --output {output}\"\n".to_string(),
            vec!["index", "--precise"],
        ),
    ];
    for (name, toml, args) in &cases {
        let repo = fixture(toml);
        let dir = repo.path();
        let out = agent(dir).args(args).output().unwrap();
        let (code, stderr) = refused(&out);
        assert!(
            code == Some(2) && stderr.contains(&format!("stapel: {NOT_TRUSTED}")),
            "{name}: exit {code:?}, stderr `{stderr}`"
        );
        // Trusted: the text is gone, whatever else the run says.
        person_trusts_commands(dir);
        let out = agent(dir).args(args).output().unwrap();
        let (_, stderr) = refused(&out);
        assert!(!stderr.contains(NOT_TRUSTED), "{name} trusted: `{stderr}`");
        // No agent: no trust is needed.
        let plain = fixture(toml);
        let out = stapel(plain.path()).args(args).output().unwrap();
        let (_, stderr) = refused(&out);
        assert!(!stderr.contains(NOT_TRUSTED), "{name} no agent: `{stderr}`");
    }

    // `--history` starts none of them.
    let repo = fixture(&cargo_check("project = [\"echo done\"]"));
    let out = agent(repo.path()).args(["check", "--history"]).output().unwrap();
    let (_, stderr) = refused(&out);
    assert!(!stderr.contains(NOT_TRUSTED), "history: `{stderr}`");

    // Only an editor command: no refusal.
    let repo = fixture(&format!("{}[editor]\nopen = \"zed {{path}}\"\n", cargo_check("")));
    let out = agent(repo.path()).arg("check").output().unwrap();
    let (_, stderr) = refused(&out);
    assert!(!stderr.contains(NOT_TRUSTED), "editor only: `{stderr}`");

    // A held check lock is not waited for: the refusal comes first.
    let repo = fixture(&cargo_check("project = [\"echo done\"]"));
    let dir = repo.path();
    let lock = dir.join(".git/stapel/check.lock");
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let file = std::fs::OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&lock)
        .unwrap();
    file.try_lock().unwrap();
    let out = agent(dir).arg("check").output().unwrap();
    let (code, stderr) = refused(&out);
    assert!(
        code == Some(2) && stderr.contains(NOT_TRUSTED) && !stderr.contains("waiting for stapel check"),
        "held lock: exit {code:?}, stderr `{stderr}`"
    );
}

// AC-17: in an agent's shell `stapel page` with an editor command that is not Trusted writes the page,
// starts no editor and warns; the exit code stays.
#[test]
fn page_starts_no_editor() {
    let tools = tempfile::tempdir().unwrap();
    let script = tools.path().join("editor.sh");
    std::fs::write(&script, "echo \"$1\" > \"$(dirname \"$0\")/args\"\n").unwrap();
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let ignore = dir.join(".gitignore");
    let mut text = std::fs::read_to_string(&ignore).unwrap_or_default();
    text.push_str("\n/.stapel/tickets/*/page.md\n");
    std::fs::write(&ignore, text).unwrap();
    let path = dir.join(".stapel/stapel.toml");
    let mut config = std::fs::read_to_string(&path).unwrap();
    config.push_str(&format!("\n[editor]\nopen = \"sh {} {{path}}\"\n", script.display()));
    std::fs::write(&path, config).unwrap();
    let page = dir.join(".stapel/tickets/ABC-1/page.md");
    let started = tools.path().join("args");
    let appears = || {
        for _ in 0..100 {
            if started.exists() {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        false
    };

    // Not Trusted: the page is written, no editor starts, the exit code is 0.
    let out = agent(dir).args(["page", "ABC-1"]).output().unwrap();
    let (code, stderr) = refused(&out);
    assert_eq!(code, Some(0), "stderr `{stderr}`");
    assert!(
        stderr.contains(&format!("warning: editor: not started: {NOT_TRUSTED}")),
        "stderr `{stderr}`"
    );
    assert!(page.exists());
    std::thread::sleep(std::time::Duration::from_millis(500));
    assert!(!started.exists(), "the editor started");

    // Trusted: the editor starts.
    person_trusts_commands(dir);
    let out = agent(dir).args(["page", "ABC-1"]).output().unwrap();
    let (code, stderr) = refused(&out);
    assert_eq!(code, Some(0), "stderr `{stderr}`");
    assert!(!stderr.contains(NOT_TRUSTED), "stderr `{stderr}`");
    assert!(appears(), "the editor did not start");
}
