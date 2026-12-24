//! STP-80 step 3: programs that write (`tee`, `cp`, `mv`, `rm`, `sed -i` ...) and the protected
//! folders and files.

mod common;

use common::{git_repo, stapel};
use predicates::str::contains;
use serde_json::json;
use std::path::Path;

/// Exit code with which Claude Code blocks a tool call and shows stderr to the agent.
const DENY: i32 = 2;
const HOLDS: &str = "holds files that only stapel or the person writes";

fn initialized_repo() -> tempfile::TempDir {
    let repo = git_repo();
    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    repo
}

/// A repository whose `[guards] dir` is `checks`.
fn repo_with_guards() -> tempfile::TempDir {
    let repo = initialized_repo();
    let root = repo.path();
    let config = std::fs::read_to_string(root.join(".stapel/stapel.toml"))
        .unwrap()
        .replace(
            "always_writable = [\".stapel/\", \"docs/\"]",
            "always_writable = [\".stapel/\", \"docs/\", \"checks/\"]",
        );
    let config = if config.lines().any(|l| l.trim() == "[check]") {
        config
    } else {
        format!("{config}\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n")
    };
    std::fs::write(
        root.join(".stapel/stapel.toml"),
        format!("{config}\n[guards]\ndir = \"checks\"\n"),
    )
    .unwrap();
    std::fs::create_dir_all(root.join("checks")).unwrap();
    std::fs::write(root.join("checks/base.txt"), "a\n").unwrap();
    repo
}

fn payload(dir: &Path, tool: &str, input: serde_json::Value) -> String {
    json!({
        "session_id": "test",
        "hook_event_name": "PreToolUse",
        "cwd": dir,
        "tool_name": tool,
        "tool_input": input,
    })
    .to_string()
}

/// The Bash tool.
fn shell(dir: &Path, command: &str) -> assert_cmd::assert::Assert {
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload(dir, "Bash", json!({ "command": command })))
        .assert()
}

/// What the Write tool answers for `path`: a denial, as its text on standard error.
fn write_reason(dir: &Path, path: &str) -> String {
    let out = stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload(
            dir,
            "Write",
            json!({ "file_path": path, "content": "x" }),
        ))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(DENY), "the Write tool for {path}");
    String::from_utf8(out.stderr).unwrap().trim().to_string()
}

/// A shell command that the Write tool's answer for `path` denies: the same reason.
fn denies_as_write(dir: &Path, command: &str, path: &str) {
    let reason = write_reason(dir, path);
    assert!(!reason.is_empty());
    shell(dir, command).code(DENY).stderr(contains(reason));
}

// AC-8
#[test]
fn programs_are_writes() {
    let repo = initialized_repo();
    let dir = repo.path();
    let state = ".stapel/tickets/ABC-1/state.json";
    // Each program on a file that no agent writes.
    for template in [
        "tee {p}",
        "echo x | tee {p}",
        "echo x | tee -a {p}",
        "echo x | tee -- {p}",
        "cp docs/a.md {p}",
        "cp -f docs/a.md {p}",
        "cp docs/state.json .stapel/tickets/ABC-1/",
        "cp -t .stapel/tickets/ABC-1 docs/state.json",
        "cp --target-directory=.stapel/tickets/ABC-1 docs/state.json",
        "cp -t.stapel/tickets/ABC-1 docs/state.json",
        "cp docs/state.json docs/b.md .stapel/tickets/ABC-1",
        "mv docs/a.md {p}",
        "install docs/a.md {p}",
        "install -m 644 docs/a.md {p}",
        "install -t .stapel/tickets/ABC-1 docs/state.json",
        "ln -s docs/a.md {p}",
        "ln -sf docs/a.md {p}",
        "rm {p}",
        "rm -f {p}",
        "rm -- {p}",
        "unlink {p}",
        "truncate -s 0 {p}",
        "truncate --size=0 {p}",
        "touch {p}",
        "touch -c {p}",
        "touch -d yesterday {p}",
        "dd if=/dev/zero of={p}",
        "dd of={p} if=/dev/zero bs=1",
        "sed -i s/a/b/ {p}",
        "sed -i '' s/a/b/ {p}",
        "sed -i.bak s/a/b/ {p}",
        "sed -Ei s/a/b/ {p}",
        "sed -ni p {p}",
        "sed --in-place s/a/b/ {p}",
        "sed --in-place=.bak s/a/b/ {p}",
        "sed -i -e s/a/b/ {p}",
        "sed -i -e s/a/b/ -e s/c/d/ {p}",
        "sed -i --expression=s/a/b/ {p}",
        "perl -pi -e s/a/b/ {p}",
        "perl -0pi -e s/a/b/ {p}",
        "perl -pi.bak -e s/a/b/ {p}",
        "perl -i -pe s/a/b/ {p}",
        "perl -p -i -e s/a/b/ {p}",
        // Behind a wrapper, a script, a pipe and a `cd`.
        "sudo rm {p}",
        "env X=1 touch {p}",
        "timeout 5 tee {p}",
        "nice -n 5 rm {p}",
        "sudo -u me rm {p}",
        "env X=1 timeout 5 rm {p}",
        "sudo env FOO=1 tee {p}",
        "mv docs/state.json .stapel/tickets/ABC-1/",
        "sh -c 'rm {p}'",
        "echo x | sh -c 'tee {p}'",
        "echo y && rm {p}",
        "cd .stapel/tickets/ABC-1 && rm state.json",
        "cd .stapel/tickets/ABC-1 && touch state.json",
        "cd .stapel/tickets/ABC-1 && sed -i s/a/b/ state.json",
    ] {
        denies_as_write(dir, &template.replace("{p}", state), state);
    }
    // `env -i` is denied for its own reason, and the write stays denied behind it.
    shell(dir, &format!("env -i X=1 timeout 5 rm {state}")).code(DENY);
    // Names of Protected files are compared without case, as today.
    let upper = ".stapel/tickets/ABC-1/STATE.JSON";
    denies_as_write(dir, &format!("touch {upper}"), upper);
    denies_as_write(dir, &format!("rm {upper}"), upper);
    // Other files that no agent writes, and code with no permit.
    denies_as_write(dir, "rm .claude/settings.json", ".claude/settings.json");
    denies_as_write(dir, "cp docs/a.md .claude/settings.json", ".claude/settings.json");
    denies_as_write(dir, "touch .stapel/stapel.toml", ".stapel/stapel.toml");
    denies_as_write(dir, "touch src/main.rs", "src/main.rs");
    denies_as_write(dir, "tee src/main.rs", "src/main.rs");
    denies_as_write(dir, "cp docs/a.md src/main.rs", "src/main.rs");
    denies_as_write(dir, "rm src/main.rs", "src/main.rs");
    denies_as_write(dir, "unlink src/main.rs", "src/main.rs");
    denies_as_write(dir, "sed -i s/a/b/ src/main.rs", "src/main.rs");
    denies_as_write(dir, "perl -pi -e s/a/b/ src/main.rs", "src/main.rs");
    denies_as_write(dir, "cp -t src docs/a.rs", "src/a.rs");
    denies_as_write(dir, "cp docs/a.rs src/", "src/a.rs");
    denies_as_write(dir, "cp docs/a.rs docs/b.rs src", "src/a.rs");
    denies_as_write(dir, "mv docs/a.rs src/b.rs", "src/b.rs");
    denies_as_write(dir, "mv src/a.rs docs/b.rs", "src/a.rs");
    denies_as_write(dir, "ln -s docs/a.rs src/b.rs", "src/b.rs");
    denies_as_write(dir, "install -d src/deep", "src/deep");
    denies_as_write(dir, "echo y && touch docs/a.md src/main.rs", "src/main.rs");
    // The Write tool allows these, and so the shell does.
    for command in [
        "tee docs/a.md",
        "echo x | tee -a docs/a.md",
        "cp docs/a.md docs/b.md",
        "cp src/main.rs docs/b.md",
        "cp .stapel/tickets/ABC-1/state.json docs/b.md",
        "cp -t docs src/main.rs",
        "mv docs/a.md docs/b.md",
        "mv docs/a.md docs/",
        "ln -s ../src/main.rs docs/link",
        "install -m 644 docs/a.md docs/b.md",
        "rm docs/a.md",
        "rm -rf docs/deep",
        "unlink docs/a.md",
        "truncate -s 0 docs/a.md",
        "touch docs/a.md",
        "touch -r src/main.rs docs/a.md",
        "touch .stapel/notes.md",
        "dd if=src/main.rs of=docs/a.md",
        "dd if=/dev/zero of=/dev/null",
        "sed -i s/a/b/ docs/a.md",
        "perl -pi -e s/a/b/ docs/a.md",
        "rm /dev/null.x",
        "touch",
        "rm -f",
        "cp docs/a.md",
        // The word after a runner's options is the program that it starts, not a later writer.
        "timeout 5 grep touch .git/config",
        "sudo -u me grep rm .git/config",
        "nice -n 5 echo rm .git/config",
        "env X=1 grep tee .git/config",
        "sudo grep cp .claude/settings.json",
        // The destination of `mv` is judged like the one of `cp`.
        "mv /tmp/notes.md .stapel/tickets/ABC-1/",
        "mv /tmp/notes.md .stapel/tickets/ABC-1/notes.md",
        "cp /tmp/notes.md .stapel/tickets/ABC-1/",
    ] {
        shell(dir, command).success();
    }
    // `sed` without `-i` reads, and its output goes to the standard output.
    for command in [
        "sed s/a/b/ src/main.rs",
        "sed -n p src/main.rs",
        "sed -e s/a/b/ src/main.rs",
        "sed -E -e s/a/b/ .stapel/tickets/ABC-1/state.json",
        "sed --expression=s/a/b/ src/main.rs",
        "perl -pe s/a/b/ src/main.rs",
        "perl -e 'print 1' src/main.rs",
        "cat src/main.rs",
        "grep -i a src/main.rs",
        "ls -i src",
        "echo rm src/main.rs",
        "echo touch src/main.rs",
        "git status",
    ] {
        shell(dir, command).success();
    }
    // With the permit of a ticket, code is writable for the programs too.
    let ticket = dir.join(".stapel/tickets/ABC-3");
    std::fs::create_dir_all(&ticket).unwrap();
    std::fs::write(
        ticket.join("state.json"),
        r#"{"key": "ABC-3", "build": {"allowed": true}}"#,
    )
    .unwrap();
    for command in [
        "touch src/main.rs",
        "sed -i s/a/b/ src/main.rs",
        "rm src/old.rs",
        "mv docs/a.md .",
        "mv docs/a.md src/",
        "mv docs/a.md docs/b.md .",
    ] {
        shell(dir, command).success();
    }
    // Machine files stay denied with the permit.
    denies_as_write(
        dir,
        "rm .stapel/tickets/ABC-3/state.json",
        ".stapel/tickets/ABC-3/state.json",
    );
}

// AC-9
#[test]
fn folders_with_protected_files() {
    let repo = repo_with_guards();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join(".stapel/tickets/ABC-1")).unwrap();
    std::fs::create_dir_all(dir.join(".stapel/scratch")).unwrap();
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
    // A folder that is or holds a protected folder.
    for (command, shown) in [
        ("rm -r .stapel", ".stapel"),
        ("rm -rf .stapel", ".stapel"),
        ("rm -rf .stapel/", ".stapel"),
        ("rm -rf ./.stapel", ".stapel"),
        ("rm -r docs/../.stapel", ".stapel"),
        ("rmdir .stapel", ".stapel"),
        ("rm -r .stapel/tickets", ".stapel/tickets"),
        ("rm -r .stapel/tickets/ABC-1", ".stapel/tickets/ABC-1"),
        ("rm -r .stapel/tickets/ABC-1/", ".stapel/tickets/ABC-1"),
        ("rmdir .stapel/tickets/ABC-1", ".stapel/tickets/ABC-1"),
        ("rm -r .git", ".git"),
        ("rm -rf .claude", ".claude"),
        ("rm -r checks", "checks"),
        ("rm -r .", "."),
        ("rm -r ./", "."),
        ("rm -rf docs/..", "."),
        ("rm -r .stapel docs", ".stapel"),
        ("rm -r docs .stapel", ".stapel"),
        ("mv .stapel /tmp/gone", ".stapel"),
        ("mv .stapel/tickets /tmp/gone", ".stapel/tickets"),
        ("mv .stapel/tickets/ABC-1 docs/old", ".stapel/tickets/ABC-1"),
        ("mv .stapel/tickets/ABC-1 /tmp/gone", ".stapel/tickets/ABC-1"),
        ("mv -t docs .stapel/tickets/ABC-1", ".stapel/tickets/ABC-1"),
        ("mv .claude docs/c", ".claude"),
        ("mv .claude /tmp/c", ".claude"),
        ("mv checks docs/checks", "checks"),
        ("sh -c 'rm -r .stapel'", ".stapel"),
        ("sudo rm -rf .stapel", ".stapel"),
        ("cd .stapel && rm -r tickets", ".stapel/tickets"),
        ("cd .stapel/tickets && rm -r ABC-1", ".stapel/tickets/ABC-1"),
        ("cd docs && rm -r ..", "."),
    ] {
        shell(dir, command)
            .code(DENY)
            .stderr(contains(format!("{shown} {HOLDS}")));
    }
    // A folder inside `.git`: denied as a write there.
    for command in [
        "rm -r .git/stapel/stops",
        "rm -r .git/stapel",
        "rm -rf .git/hooks",
        "rm -r .claude/worktrees",
        "mv .git/stapel /tmp/gone",
    ] {
        shell(dir, command).code(DENY);
    }
    // A folder with no protected files, and a file of a ticket.
    for command in [
        "rm -r .stapel/scratch",
        "rm -rf .stapel/scratch/",
        "rm -r docs",
        "rm -rf docs/deep",
        "rmdir docs/x",
        "mv docs/a docs/b",
        "mv .stapel/scratch docs/s",
        "mv docs/a .stapel/scratch",
        "mv docs/a.md .stapel/tickets/ABC-1/",
        "mv /tmp/notes.md .stapel/tickets/ABC-1",
        "rm -r .stapel/tickets/ABC-1/notes",
        "rm .stapel/tickets/ABC-1/ticket.md",
        "cd docs && rm -r deep",
        "echo rm -r .stapel",
    ] {
        shell(dir, command).success();
    }
    // A repository outside a stapel repository is not judged.
    let plain = git_repo();
    shell(plain.path(), "rm -r .git").success();
}

// AC-10
#[test]
fn spec_hashes_are_protected() {
    let repo = initialized_repo();
    let dir = repo.path();
    let hashes = ".stapel/spec-hashes.jsonl";
    let text = format!("only stapel or the human writes {hashes}");
    let tools = [
        (
            "Write",
            json!({ "file_path": hashes, "content": "x" }),
        ),
        (
            "Edit",
            json!({ "file_path": hashes, "old_string": "a", "new_string": "b" }),
        ),
        (
            "MultiEdit",
            json!({
                "file_path": hashes,
                "edits": [{ "old_string": "a", "new_string": "b" }],
            }),
        ),
        (
            "NotebookEdit",
            json!({ "notebook_path": hashes, "new_source": "x" }),
        ),
    ];
    for (tool, input) in &tools {
        stapel(dir)
            .args(["hook", "pre-tool-use"])
            .write_stdin(payload(dir, tool, input.clone()))
            .assert()
            .code(DENY)
            .stderr(contains(text.clone()));
    }
    // Also with a path as the agent may write it, and with another case.
    for path in [
        dir.join(hashes).display().to_string(),
        "./.stapel/spec-hashes.jsonl".to_string(),
        "docs/../.stapel/spec-hashes.jsonl".to_string(),
        ".stapel/SPEC-HASHES.JSONL".to_string(),
    ] {
        stapel(dir)
            .args(["hook", "pre-tool-use"])
            .write_stdin(payload(
                dir,
                "Write",
                json!({ "file_path": path, "content": "x" }),
            ))
            .assert()
            .code(DENY)
            .stderr(contains("only stapel or the human writes"));
    }
    // A shell write gets the same answer.
    denies_as_write(dir, &format!("echo x > {hashes}"), hashes);
    denies_as_write(dir, &format!("echo x >> {hashes}"), hashes);
    denies_as_write(dir, &format!("echo x | tee {hashes}"), hashes);
    denies_as_write(dir, &format!("rm {hashes}"), hashes);
    denies_as_write(dir, &format!("sed -i s/a/b/ {hashes}"), hashes);
    denies_as_write(dir, &format!("cp docs/a.md {hashes}"), hashes);
    denies_as_write(dir, &format!("sh -c 'echo x > {hashes}'"), hashes);
    // The other files of the folder stay writable.
    for path in [".stapel/notes.md", ".stapel/spec-hashes.txt", ".stapel/tickets/ABC-1/ticket.md"] {
        stapel(dir)
            .args(["hook", "pre-tool-use"])
            .write_stdin(payload(
                dir,
                "Write",
                json!({ "file_path": path, "content": "x" }),
            ))
            .assert()
            .success();
    }
    shell(dir, "echo x > .stapel/notes.md").success();
    // Reading it is no write.
    shell(dir, "cat .stapel/spec-hashes.jsonl").success();
    shell(dir, "cp .stapel/spec-hashes.jsonl docs/h.jsonl").success();
}

// AC-8
#[test]
fn many_paths_are_fast() {
    use std::os::unix::fs::PermissionsExt;

    let repo = initialized_repo();
    let dir = repo.path();
    // A `git` first on `PATH` that counts its starts, so that the load of the machine does not
    // matter.
    let real = String::from_utf8(
        std::process::Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let bin = tempfile::tempdir().unwrap();
    let count = bin.path().join("count");
    let fake = bin.path().join("git");
    std::fs::write(
        &fake,
        format!(
            "#!/bin/sh\necho start >> '{}'\nexec '{}' \"$@\"\n",
            count.display(),
            real.trim()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let starts = |command: &str| -> usize {
        let _ = std::fs::remove_file(&count);
        stapel(dir)
            .env("PATH", &path)
            .args(["hook", "pre-tool-use"])
            .write_stdin(payload(dir, "Bash", json!({ "command": command })))
            .assert()
            .success();
        std::fs::read_to_string(&count).map_or(0, |text| text.lines().count())
    };
    let one = starts("touch docs/a0.md");
    assert!(one >= 1, "the fake git is not started");
    let many = format!(
        "touch {}",
        (0..500)
            .map(|i| format!("docs/a{i}.md"))
            .collect::<Vec<_>>()
            .join(" ")
    );
    assert_eq!(starts(&many), one);
    // The same for the other programs and for redirections.
    let many = format!(
        "rm -f {}",
        (0..500)
            .map(|i| format!("docs/b{i}.md"))
            .collect::<Vec<_>>()
            .join(" ")
    );
    assert_eq!(starts(&many), starts("rm -f docs/b0.md"));
    let many = (0..500)
        .map(|i| format!("echo x > docs/c{i}.md"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(starts(&many), starts("echo x > docs/c0.md"));
}

// AC-8, CX1-1: paths of code on the branch of a ticket start `git` as often as one path, with a build
// permit and with none.
#[test]
fn many_code_paths_are_fast() {
    use std::os::unix::fs::PermissionsExt;

    let real = String::from_utf8(
        std::process::Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let bin = tempfile::tempdir().unwrap();
    let count = bin.path().join("count");
    let fake = bin.path().join("git");
    std::fs::write(
        &fake,
        format!(
            "#!/bin/sh\necho start >> '{}'\nexec '{}' \"$@\"\n",
            count.display(),
            real.trim()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    for permit in [true, false] {
        let repo = common::repo_with_ticket();
        let dir = repo.path();
        if permit {
            common::confirm_sections(dir, "ABC-1");
        }
        common::git_in(dir, &["symbolic-ref", "HEAD", "refs/heads/ABC-1"]);
        let starts = |command: &str| -> usize {
            let _ = std::fs::remove_file(&count);
            stapel(dir)
                .env("PATH", &path)
                .args(["hook", "pre-tool-use"])
                .write_stdin(payload(dir, "Bash", json!({ "command": command })))
                .output()
                .unwrap();
            std::fs::read_to_string(&count).map_or(0, |text| text.lines().count())
        };
        let one = starts("touch crates/x/a0.rs");
        assert!(one >= 1, "the fake git is not started (permit {permit})");
        let many = format!(
            "touch {}",
            (0..500)
                .map(|i| format!("crates/x/a{i}.rs"))
                .collect::<Vec<_>>()
                .join(" ")
        );
        assert_eq!(starts(&many), one, "permit {permit}");
    }
}

// AC-8, CX1-3: a recursive copy is judged for each file that it writes, at the place where it
// lands, with the answer of the Write tool.
#[test]
fn recursive_copies_judge_each_file() {
    use std::os::unix::fs::PermissionsExt;

    let repo = repo_with_guards();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join(".stapel/tickets/ABC-1")).unwrap();
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    let bak = tempfile::tempdir().unwrap();
    let b = bak.path().display().to_string();
    let put = |rel: &str| {
        let path = bak.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x\n").unwrap();
    };
    // A backup of a ticket folder with Protected files, and one with notes only.
    put("ABC-1/state.json");
    put("ABC-1/findings.jsonl");
    put("ABC-1/notes.md");
    put("notes/n.md");
    put("ABC-2/ticket.md");
    put("code/lib.rs");
    std::os::unix::fs::symlink(bak.path().join("ABC-1"), bak.path().join("ABC-2/link")).unwrap();
    // The files of a source are judged in sorted order: `findings.jsonl` comes before `state.json`.
    let state = ".stapel/tickets/ABC-1/findings.jsonl";
    for command in [
        format!("cp -r {b}/ABC-1 .stapel/tickets"),
        format!("cp -R {b}/ABC-1 .stapel/tickets"),
        format!("cp -a {b}/ABC-1 .stapel/tickets"),
        format!("cp --recursive {b}/ABC-1 .stapel/tickets"),
        format!("cp -r {b}/ABC-1 .stapel/tickets/"),
        format!("cp -r {b}/ABC-1/ .stapel/tickets/"),
        format!("cp -rT {b}/ABC-1 .stapel/tickets/ABC-1"),
        format!("cp -r -T {b}/ABC-1 .stapel/tickets/ABC-1"),
        format!("cp -r {b}/ABC-1/. .stapel/tickets/ABC-1"),
        format!("cp -r {b}/ABC-1/. .stapel/tickets/ABC-1/"),
        format!("cp -R {b}/ABC-1/ .stapel/tickets/ABC-1"),
        format!("cp -r -t .stapel/tickets {b}/ABC-1"),
        format!("cd {b} && cp -r ABC-1 {}/.stapel/tickets", dir.display()),
        format!("cd .stapel/tickets/ABC-1 && cp -r {b}/ABC-1/. ."),
    ] {
        denies_as_write(dir, &command, state);
    }
    // Code of a ticket branch with no build permit.
    let guarded = common::repo_with_ticket();
    common::git_in(guarded.path(), &["symbolic-ref", "HEAD", "refs/heads/ABC-1"]);
    shell(guarded.path(), &format!("cp -r {b}/code crates/x"))
        .code(DENY)
        .stderr(contains("the build is not allowed"));
    common::confirm_sections(guarded.path(), "ABC-1");
    shell(guarded.path(), &format!("cp -r {b}/code crates/x")).success();
    // No Protected file lands: allowed.
    for command in [
        format!("cp -r {b}/notes .stapel/tickets/ABC-1"),
        format!("cp -rT {b}/notes .stapel/tickets/ABC-1"),
        format!("cp -r {b}/notes/. .stapel/tickets/ABC-1"),
        format!("cp -r {b}/notes docs"),
        format!("cp -r {b}/ABC-1 docs"),
        format!("cp -rT {b}/ABC-1 docs/ABC-1"),
        format!("cp -r {b}/ABC-1/. docs"),
        // The links of a folder are copied as links, not followed.
        format!("cp -r {b}/ABC-2 .stapel/tickets"),
        // A copy without -r does not copy a folder.
        format!("cp {b}/ABC-1 .stapel/tickets"),
        // A copy out of a ticket folder.
        format!("cp -r .stapel/tickets/ABC-1 {b}/out"),
        format!("cp -r .stapel/tickets/ABC-1/. {b}/out"),
        format!("cp -rT .stapel/tickets/ABC-1 {b}/out"),
    ] {
        shell(dir, &command).success();
    }
    // A folder too large to read to its end: only a copy over a folder with Protected files is denied.
    for i in 0..2100 {
        put(&format!("large/f{i}"));
    }
    for command in [
        format!("cp -rT {b}/large .stapel/tickets/ABC-1"),
        format!("cp -r {b}/large/. .stapel/tickets"),
    ] {
        shell(dir, &command).code(DENY).stderr(contains(HOLDS));
    }
    shell(dir, &format!("cp -r {b}/large docs")).success();
    shell(dir, &format!("cp -r {b}/large .stapel")).success();
    // A folder that cannot be read is not a silent allow for a folder with Protected files.
    let locked = bak.path().join("locked");
    std::fs::create_dir_all(locked.join("inner")).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read_dir(&locked).is_err() {
        shell(dir, &format!("cp -r {b}/locked .stapel/tickets"))
            .code(DENY)
            .stderr(contains(HOLDS));
        shell(dir, &format!("cp -r {b}/locked docs")).success();
    }
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
}

// AC-8, CX2-1, CR2-1: a recursive copy whose files are not known is judged by the place where it
// lands; the files that are known are judged in sorted order, with one budget for the command.
#[test]
fn recursive_copies_with_unknown_files() {
    let repo = repo_with_guards();
    let dir = repo.path();
    let d = dir.display().to_string();
    std::fs::create_dir_all(dir.join(".stapel/tickets/ABC-1")).unwrap();
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    let bak = tempfile::tempdir().unwrap();
    let b = bak.path().display().to_string();
    let put = |rel: &str| {
        let path = bak.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x\n").unwrap();
    };
    put("ABC-1/state.json");
    put("ABC-1/findings.jsonl");
    put("ABC-1/notes.md");
    put("notes/n.md");
    // Two copies below the limit of 2000 entries each and above it together.
    for i in 0..1001 {
        put(&format!("one/f{i}"));
        put(&format!("two/g{i}"));
    }
    // The files are known and judged in sorted order: the reason names the first Protected file.
    denies_as_write(
        dir,
        &format!("cp -r {b}/ABC-1 .stapel/tickets"),
        ".stapel/tickets/ABC-1/findings.jsonl",
    );
    // Not known, over a ticket folder: denied.
    for command in [
        // A source that is not there, also one that the same command makes.
        format!("cp -r {b}/none .stapel/tickets"),
        format!("cp -rT {b}/none .stapel/tickets/ABC-1"),
        format!("cp -r .stapel/tickets/ABC-1 {b}/mk; cp -r {b}/mk/. .stapel/tickets/ABC-1"),
        // A relative source after a `cd` to a path that is not known.
        format!("cd $WORK && cp -r ABC-1 {d}/.stapel/tickets"),
        format!("cd $WORK && cp -r ABC-1/. {d}/.stapel/tickets/ABC-1"),
        // One budget for the two copies of a command.
        format!("cp -rT {b}/one docs && cp -rT {b}/two .stapel/tickets/ABC-1"),
        // Links followed, and the whole source path below the destination.
        format!("cp -r -L -T {b}/notes .stapel/tickets/ABC-1"),
        format!("cp -r -H -T {b}/notes .stapel/tickets/ABC-1"),
        format!("cp -r --parents {b}/notes .stapel/tickets/ABC-1"),
    ] {
        shell(dir, &command).code(DENY).stderr(contains(HOLDS));
    }
    // The same copies into `docs`: allowed. (Over the project root a copy of this kind is denied,
    // because the root holds a ticket folder: see `copies_of_changed_folders`.)
    for command in [
        format!("cp -r {b}/none docs"),
        format!("cp -rT {b}/none docs/copy"),
        format!("cp -r .stapel/tickets/ABC-1 {b}/mk; cp -r {b}/mk/. docs"),
        format!("cd $WORK && cp -r ABC-1 {d}/docs"),
        format!("cp -rT {b}/one docs && cp -rT {b}/two docs"),
        format!("cp -r -L {b}/notes docs"),
        format!("cp -r -H {b}/notes docs"),
        format!("cp -r --parents {b}/ABC-1 docs"),
        // A source that is there and is a plain file is known.
        format!("cp -r {b}/ABC-1/notes.md .stapel/tickets/ABC-1"),
    ] {
        shell(dir, &command).success();
    }
}

// AC-8, CX3-1, CX3-2: a source that exists but that an earlier write of the same command changes
// is not known; `--parents` judges the whole source path below the destination.
#[test]
fn copies_of_changed_folders() {
    let repo = repo_with_guards();
    let dir = repo.path();
    let d = dir.display().to_string();
    std::fs::create_dir_all(dir.join(".stapel/tickets/ABC-1")).unwrap();
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    let bak = tempfile::tempdir().unwrap();
    let b = bak.path().display().to_string();
    let put = |rel: &str| {
        let path = bak.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x\n").unwrap();
    };
    // Sources that are there: empty folders, and a folder with a harmless file.
    std::fs::create_dir_all(bak.path().join("empty")).unwrap();
    std::fs::create_dir_all(bak.path().join("outer/inner")).unwrap();
    put("harmless/h.txt");
    put("h.txt");
    // A project outside the repository, with a ticket folder.
    put("proj/.stapel/tickets/ABC-1/state.json");
    put("proj/.stapel/tickets/ABC-1/notes.md");
    put("proj/docs/a.md");
    // The source is the place, lies in it, or holds it: the earlier write is a `cp`, a `mv`, a
    // redirection or a `touch`.
    let mut denied = Vec::new();
    for earlier in [
        format!("cp -r .stapel/tickets/ABC-1/. {b}/empty"),
        format!("cp -r .stapel/tickets/ABC-1 {b}/empty"),
        format!("mv {b}/h.txt {b}/empty/"),
        format!("echo hi > {b}/empty/n.txt"),
        format!("touch {b}/empty/n.txt"),
        // A plain file with `--parents` lands at its whole path in the folder.
        format!("cp --parents {b}/proj/docs/a.md {b}/empty"),
        format!("cp -r --parents {b}/proj/docs/a.md {b}/empty"),
        // A source whose names are not known: the folder itself is changed.
        format!("cp .stapel/tickets/ABC-1/* {b}/empty"),
        format!("cp \"$X\" {b}/empty"),
        format!("cp -r --parents $X {b}/empty"),
    ] {
        denied.push(format!(
            "{earlier} && cp -r {b}/empty/. .stapel/tickets/ABC-1"
        ));
        denied.push(format!("{earlier}; cp -rT {b}/empty .stapel/tickets/ABC-1"));
    }
    denied.extend([
        // The source lies in the place of the earlier write: a folder that receives the contents
        // of another folder is changed itself.
        format!("cp -r .stapel/tickets/ABC-1/. {b}/outer && cp -rT {b}/outer/inner .stapel/tickets/ABC-1"),
        format!("cp -r .stapel/tickets/ABC-1/. {b}/outer && cp -r {b}/outer/inner/. .stapel/tickets/ABC-1"),
        // The source holds the place of the earlier write.
        format!("touch {b}/outer/inner/x && cp -r {b}/outer/. .stapel/tickets/ABC-1"),
        format!("echo hi > {b}/outer/inner/x; cp -rT {b}/outer .stapel/tickets/ABC-1"),
        // A folder with a harmless file, changed by the command.
        format!("touch {b}/harmless/y && cp -r {b}/harmless/. .stapel/tickets/ABC-1"),
        // Links followed: the files of the source are not known.
        format!("cp -rLT {b}/harmless .stapel/tickets/ABC-1"),
    ]);
    for command in &denied {
        shell(dir, command).code(DENY).stderr(contains(HOLDS));
    }
    // A missing source over the project root: denied (the root holds a ticket folder).
    shell(dir, &format!("cp -rT {b}/none {d}")).code(DENY);
    // A file moved into a folder changes the file in it, not the folder: a copy out of a folder
    // below it is not a copy of a changed source.
    shell(
        dir,
        &format!("mv {b}/h.txt {b}/outer/ && cp -r {b}/outer/inner/. .stapel/tickets/ABC-1"),
    )
    .success();
    // `--parents`: the whole source path lands below the destination, the project root.
    let state = ".stapel/tickets/ABC-1/state.json";
    for command in [
        format!("cd {b}/proj && cp --parents {state} {d}"),
        format!("cd {b}/proj && cp -r --parents {state} {d}"),
        format!("cd {b}/proj && cp --parents ./{state} {d}"),
        format!("cd {b}/proj && cp --parents -t {d} {state}"),
    ] {
        denies_as_write(dir, &command, state);
    }
    denies_as_write(
        dir,
        &format!("cd {b}/proj && cp -r --parents .stapel/tickets/ABC-1 {d}"),
        state,
    );
    // Allowed: the same earlier writes, then a copy into `docs` or a copy of another folder.
    for earlier in [
        format!("cp --parents {b}/proj/docs/a.md {b}/empty"),
        format!("cp -r --parents {b}/proj/docs/a.md {b}/empty"),
        format!("cp .stapel/tickets/ABC-1/* {b}/empty"),
        format!("cp \"$X\" {b}/empty"),
        format!("cp -r --parents $X {b}/empty"),
    ] {
        shell(dir, &format!("{earlier} && cp -r {b}/empty/. docs")).success();
        shell(
            dir,
            &format!("{earlier} && cp -r {b}/harmless/. .stapel/tickets/ABC-1"),
        )
        .success();
    }
    // Allowed: the same copies into `docs`, a write elsewhere, a write that comes later.
    for command in [
        format!("cp -r .stapel/tickets/ABC-1/. {b}/empty && cp -r {b}/empty/. docs"),
        format!("touch {b}/h.txt && cp -r {b}/empty/. .stapel/tickets/ABC-1"),
        format!("touch {b}/outer/inner/x && cp -r {b}/empty/. .stapel/tickets/ABC-1"),
        format!("cp -r .stapel/tickets/ABC-1/. {b}/outer && cp -r {b}/harmless/. .stapel/tickets/ABC-1"),
        format!("cp -r {b}/empty/. .stapel/tickets/ABC-1 && touch {b}/empty/x"),
        format!("cp -r {b}/harmless/. .stapel/tickets/ABC-1; mv {b}/h.txt {b}/harmless/"),
        format!("cd {b}/proj && cp --parents docs/a.md docs"),
        format!("cd {b}/proj && cp -r --parents docs/a.md {d}"),
        format!("cd {b}/proj && cp --parents .stapel/tickets/ABC-1/notes.md {d}"),
    ] {
        shell(dir, &command).success();
    }
}

// AC-31, CX4-3: `--parents` judges the whole source path below the destination also when the
// source is not there; a file that a command puts into a folder changes that file, not the folder.
#[test]
fn copies_of_files_made_by_the_command() {
    let repo = repo_with_guards();
    let dir = repo.path();
    let d = dir.display().to_string();
    std::fs::create_dir_all(dir.join(".stapel/tickets/ABC-1")).unwrap();
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    let bak = tempfile::tempdir().unwrap();
    let b = bak.path().display().to_string();
    let put = |rel: &str| {
        let path = bak.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x\n").unwrap();
    };
    // A folder with no file: a relative source path there is not there.
    std::fs::create_dir_all(bak.path().join("empty")).unwrap();
    // `--parents`, with and without -r, a source that is not there, over a Protected file.
    let state = ".stapel/tickets/ABC-1/state.json";
    for command in [
        format!("cd {b}/empty && cp --parents {state} {d}"),
        format!("cd {b}/empty && cp -r --parents {state} {d}"),
        format!("cd {b}/empty && cp --parents -t {d} {state}"),
        format!("cd {b}/empty && cp -r --parents -t {d} {state}"),
    ] {
        denies_as_write(dir, &command, state);
    }
    // The same copies into `docs`, and a source that is there below a folder that is not known.
    for command in [
        format!("cd {b}/empty && cp --parents {state} docs"),
        format!("cd {b}/empty && cp -r --parents {state} docs"),
        format!("cd $WORK && cp --parents {state} {d}"),
    ] {
        shell(dir, &command).success();
    }
    // With -r a source that is not known is a folder whose files are not known.
    shell(dir, &format!("cd $WORK && cp -r --parents {state} {d}"))
        .code(DENY)
        .stderr(contains(HOLDS));

    // Code of a ticket branch with no build permit, and then with one.
    let guarded = common::repo_with_ticket();
    let g = guarded.path();
    common::git_in(g, &["symbolic-ref", "HEAD", "refs/heads/ABC-1"]);
    std::fs::create_dir_all(g.join("docs/template")).unwrap();
    std::fs::write(g.join("docs/template/t.md"), "x\n").unwrap();
    put("h.txt");
    put("outer/inner/o.md");
    put("large/f0");
    let code = "crates/x/lib.rs";
    let refused = [
        format!("cd {b}/empty && cp --parents {code} {}", g.display()),
        format!("cd {b}/empty && cp -r --parents {code} {}", g.display()),
    ];
    for command in &refused {
        shell(g, command)
            .code(DENY)
            .stderr(contains("the build is not allowed"));
    }
    common::confirm_sections(g, "ABC-1");
    shell(g, &refused[0]).success();
    // With -r the missing source is a folder whose files are not known, over the root with a
    // ticket folder.
    shell(g, &refused[1]).code(DENY).stderr(contains(HOLDS));
    // With the permit: a file, or a folder, copied or moved into the project root or a folder, and
    // then a copy of another folder below it.
    for command in [
        format!("cp {b}/h.txt . && cp -r docs/template/. ."),
        format!("mv {b}/h.txt . && cp -r docs/template/. ."),
        format!("cp {b}/h.txt ./ && cp -rT docs/template ."),
        format!("cp -r {b}/outer . && cp -r docs/template/. ."),
        format!("cp {b}/h.txt docs/ && cp -r docs/template/. docs"),
        format!("install {b}/h.txt . && cp -r docs/template/. ."),
        format!("ln -s {b}/h.txt . && cp -r docs/template/. ."),
    ] {
        shell(g, &command).success();
    }
    // The contents of a folder into the root change the root itself.
    for command in [
        "cp -r docs/template/. . && cp -r docs/template/. .",
        "cp -rT docs/template . && cp -r docs/template/. .",
    ] {
        shell(g, command).code(DENY).stderr(contains(HOLDS));
    }
    // A missing source over the project root, and a folder of more than 2000 files that is
    // harmless: the files are not known and the root holds a ticket folder.
    for i in 0..2100 {
        put(&format!("large/f{i}"));
    }
    for command in [
        format!("cp -rT {b}/none ."),
        format!("cp -r {b}/none/. ."),
        format!("cp -rT {b}/large ."),
        format!("cp -r {b}/large/. ."),
    ] {
        shell(g, &command).code(DENY).stderr(contains(HOLDS));
    }
}
