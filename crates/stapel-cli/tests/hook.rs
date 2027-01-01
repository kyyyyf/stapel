//! STP-1: `stapel hook pre-tool-use`, the Claude Code PreToolUse guard.

mod common;

use common::{bare_dir, git_repo, initialized_repo, stapel};
use predicates::prelude::*;
use predicates::str::contains;
use serde_json::json;
use std::path::Path;

/// Exit code with which Claude Code blocks a tool call and shows stderr to the agent.
const DENY: i32 = 2;

/// The reason the guard gives for bare cargo (STP-27 AC-13).
const CARGO_TEXT: &str =
    "cargo runs only through `stapel cargo`, which waits for the machine-wide cargo lock";

fn hook(dir: &Path, tool: &str, input: serde_json::Value) -> assert_cmd::assert::Assert {
    let payload = json!({
        "session_id": "test",
        "hook_event_name": "PreToolUse",
        "cwd": dir,
        "tool_name": tool,
        "tool_input": input,
    });
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .assert()
}

fn bash(dir: &Path, command: &str) -> assert_cmd::assert::Assert {
    hook(dir, "Bash", json!({ "command": command }))
}

// AC-7, R-1
#[test]
fn denies_git_push_variants() {
    let repo = initialized_repo();
    for command in [
        "git push",
        "git push origin main --force",
        "git -C some/dir push",
        "git -c user.name=x push",
        "git --git-dir=.git push",
        "git --git-dir .git --work-tree . push",
        "/usr/bin/git push",
        "cd sub && git push",
        "cd sub&&git push",
        "FOO=1 git push",
        "env FOO=1 git push",
        "git status; git push",
        "false || git push",
        "git fetch | git push",
        "git status\ngit push",
        "(git push)",
        "bash -c 'git push'",
        "sh -c \"cd x && git push\"",
    ] {
        bash(repo.path(), command)
            .code(DENY)
            .stderr(contains("git push"));
    }
}

// AC-7
#[test]
fn allows_non_push_commands() {
    let repo = initialized_repo();
    for command in [
        "git status",
        "git log --grep push",
        "echo \"git push\"",
        "echo 'git push' > docs/notes.txt",
        "git commit -m 'push later'",
        "git stash push -m wip",
        "ls pushd",
    ] {
        bash(repo.path(), command).success();
    }
    // STP-80 AC-4: a redirection is a write, and no permit is there yet for code.
    bash(repo.path(), "echo 'git push' > notes.txt")
        .code(DENY)
        .stderr(contains("writing notes.txt is denied"))
        .stderr(contains("build is not allowed"));
    // STP-27 AC-13: bare cargo is denied, with the cargo reason and not the push reason.
    bash(repo.path(), "cargo test push")
        .code(DENY)
        .stderr(contains(CARGO_TEXT));
}

// AC-10
#[test]
fn rejects_garbage_input() {
    let repo = initialized_repo();
    for garbage in ["", "not json", "{\"tool_input\": {}}", "[1, 2]"] {
        stapel(repo.path())
            .args(["hook", "pre-tool-use"])
            .write_stdin(garbage)
            .assert()
            .code(DENY)
            .stderr(contains("hook input"));
    }
}

// AC-10
#[test]
fn passes_outside_stapel_repo() {
    let plain = git_repo();
    bash(plain.path(), "git push").success();
    let bare = bare_dir();
    bash(bare.path(), "git push").success();
}

fn write_call(dir: &Path, tool: &str, path: &str) -> assert_cmd::assert::Assert {
    let input = match tool {
        "NotebookEdit" => json!({ "notebook_path": path, "new_source": "x" }),
        "MultiEdit" => json!({ "file_path": path, "edits": [] }),
        _ => json!({ "file_path": path, "content": "x", "old_string": "a", "new_string": "b" }),
    };
    hook(dir, tool, input)
}

const WRITE_TOOLS: [&str; 4] = ["Write", "Edit", "MultiEdit", "NotebookEdit"];

fn set_state(dir: &Path, ticket: &str, state: &str) {
    let path = dir.join(".stapel/tickets").join(ticket);
    std::fs::create_dir_all(&path).unwrap();
    std::fs::write(path.join("state.json"), state).unwrap();
}

// AC-8
#[test]
fn denies_code_write_without_build() {
    let repo = initialized_repo();
    let root = repo.path();
    for tool in WRITE_TOOLS {
        for path in [
            root.join("src/main.rs").display().to_string(),
            root.join("docs/../src/main.rs").display().to_string(),
            root.join("docs-old/notes.md").display().to_string(),
            "src/relative.rs".to_string(),
        ] {
            write_call(root, tool, &path)
                .code(DENY)
                .stderr(contains("build is not allowed"));
        }
    }
}

// AC-8
#[test]
fn allows_stapel_and_docs_writes() {
    let repo = initialized_repo();
    let root = repo.path();
    for tool in WRITE_TOOLS {
        for rel in [
            ".stapel/tickets/ABC-1/ticket.md",
            "docs/PLAN.md",
            "docs/deep/x.md",
        ] {
            write_call(root, tool, &root.join(rel).display().to_string()).success();
        }
        write_call(root, tool, "docs/relative.md").success();
    }
}

// AC-8: the list comes from stapel.toml.
#[test]
fn always_writable_comes_from_config() {
    let repo = initialized_repo();
    let root = repo.path();
    let config = root.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&config).unwrap().replace(
        "always_writable = [\".stapel/\", \"docs/\"]",
        "always_writable = [\".stapel/\", \"scripts/\"]",
    );
    std::fs::write(&config, text).unwrap();

    write_call(
        root,
        "Write",
        &root.join("scripts/a.sh").display().to_string(),
    )
    .success();
    write_call(
        root,
        "Write",
        &root.join("docs/PLAN.md").display().to_string(),
    )
    .code(DENY);
}

// AC-8: files outside the repository are not this repository's code.
#[test]
fn allows_writes_outside_repo() {
    let repo = initialized_repo();
    let elsewhere = bare_dir();
    write_call(
        repo.path(),
        "Write",
        &elsewhere.path().join("x.rs").display().to_string(),
    )
    .success();
}

// AC-9
#[test]
fn allows_code_write_when_build_allowed() {
    let repo = initialized_repo();
    let root = repo.path();
    let target = root.join("src/main.rs").display().to_string();

    set_state(root, "ABC-1", r#"{"build": {"allowed": false}}"#);
    set_state(root, "ABC-2", "{ broken");
    write_call(root, "Write", &target).code(DENY);

    set_state(
        root,
        "ABC-3",
        r#"{"key": "ABC-3", "build": {"allowed": true}}"#,
    );
    for tool in WRITE_TOOLS {
        write_call(root, tool, &target).success();
    }
}

// AC-7, R-1 (F-1, F-2, E-2, E-3, D-1): review round 1.
#[test]
fn denies_git_push_in_compound_forms() {
    let repo = initialized_repo();
    for command in [
        "{ git push; }",
        "if true; then git push; fi",
        "if false; then :; else git push; fi",
        "! git push",
        "for r in origin; do git push $r; done",
        "while true; do git push; done",
        "echo `git push`",
        "echo \"$(git push)\"",
        "x=$(git push)",
        "eval \"git push\"",
        "eval git push",
        "echo origin | xargs git push",
        "nice git push",
        "nice -n 5 git push",
        "timeout 30 git push",
        "env -u FOO git push",
        "sudo -u me git push",
        "2>&1 git push",
        ">log git push",
        "git send-pack origin HEAD",
        "git http-push url",
        "/usr/lib/git-core/git-push origin main",
        "git-push origin",
        "git -c alias.p=push p",
        "git -c alias.p='!git push' p",
    ] {
        bash(repo.path(), command)
            .code(DENY)
            .stderr(contains("git push"));
    }
}

#[test]
fn allows_lookalikes_after_round_one() {
    let repo = initialized_repo();
    for command in [
        "nice git status",
        "echo '$(git push)'",
        "echo '`git push`'",
        "git log --format=%s | grep push",
        "if git diff --quiet; then echo clean; fi",
        "git -c color.ui=never log",
    ] {
        bash(repo.path(), command).success();
    }
    // STP-27 AC-13: bare cargo is denied, with the cargo reason.
    bash(repo.path(), "timeout 30 cargo test")
        .code(DENY)
        .stderr(contains(CARGO_TEXT));
}

// E-1, F-5: machine files are written only by stapel, never by an agent's write tool.
#[test]
fn denies_machine_file_writes_even_with_build() {
    let repo = initialized_repo();
    let root = repo.path();
    set_state(root, "ABC-1", r#"{"build": {"allowed": true}}"#);
    for rel in [
        ".stapel/stapel.toml",
        ".stapel/tickets/ABC-1/state.json",
        ".stapel/tickets/ABC-9/state.json",
        ".stapel/tickets/ABC-1/decisions.jsonl",
        ".stapel/tickets/ABC-1/findings.jsonl",
        ".stapel/tickets/ABC-1/runs.jsonl",
        ".stapel/tickets/ABC-1/tokens.jsonl",
    ] {
        // STP-36 AC-9: `.stapel/stapel.toml` is refused for the missing dialog mode.
        let text = if rel == ".stapel/stapel.toml" {
            "needs the permission dialog"
        } else {
            "only stapel"
        };
        for tool in WRITE_TOOLS {
            write_call(root, tool, &root.join(rel).display().to_string())
                .code(DENY)
                .stderr(contains(text));
        }
    }
    for rel in [".stapel/tickets/ABC-1/ticket.md", ".stapel/allowlist.toml"] {
        write_call(root, "Write", &root.join(rel).display().to_string()).success();
    }
}

// STP-38 R2-3: `merge-request.md` is written by `stapel export` only, never by an agent's write tool.
#[test]
fn denies_merge_request_writes() {
    let repo = initialized_repo();
    let root = repo.path();
    set_state(root, "ABC-1", r#"{"build": {"allowed": true}}"#);
    let rel = ".stapel/tickets/ABC-1/merge-request.md";
    for tool in WRITE_TOOLS {
        write_call(root, tool, &root.join(rel).display().to_string())
            .code(DENY)
            .stderr(contains("only stapel"));
    }
}

// F-3, E-6: the repository is found from the target path and from CLAUDE_PROJECT_DIR too.
#[test]
fn finds_repo_from_target_and_project_dir() {
    let repo = initialized_repo();
    let root = repo.path();
    let elsewhere = bare_dir();

    write_call(
        elsewhere.path(),
        "Write",
        &root.join("src/x.rs").display().to_string(),
    )
    .code(DENY);

    let payload = json!({
        "tool_name": "Bash",
        "cwd": elsewhere.path(),
        "tool_input": { "command": format!("git -C {} push", root.display()) },
    });
    stapel(elsewhere.path())
        .args(["hook", "pre-tool-use"])
        .env("CLAUDE_PROJECT_DIR", root)
        .write_stdin(payload.to_string())
        .assert()
        .code(DENY);
}

// F-4, E-7: symlinks are resolved before the path is matched.
#[cfg(unix)]
#[test]
fn resolves_symlinks_before_matching() {
    let repo = initialized_repo();
    let root = repo.path();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::os::unix::fs::symlink("../src", root.join("docs/link")).unwrap();

    write_call(
        root,
        "Write",
        &root.join("docs/link/x.rs").display().to_string(),
    )
    .code(DENY);
    write_call(
        root,
        "Write",
        &root.join("docs/link/new/x.rs").display().to_string(),
    )
    .code(DENY);

    // The same checkout reached through a symlinked path.
    let alias_dir = bare_dir();
    let alias = alias_dir.path().join("alias");
    std::os::unix::fs::symlink(root, &alias).unwrap();
    write_call(
        &alias,
        "Write",
        &alias.join("src/x.rs").display().to_string(),
    )
    .code(DENY);
    write_call(root, "Write", &alias.join("src/x.rs").display().to_string()).code(DENY);
    write_call(
        &alias,
        "Write",
        &alias.join("docs/a.md").display().to_string(),
    )
    .success();
}

// E-8: a config with a bad always_writable entry falls back to .stapel/ only.
#[test]
fn bad_always_writable_does_not_open_everything() {
    let repo = initialized_repo();
    let root = repo.path();
    let config = root.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&config).unwrap().replace(
        "always_writable = [\".stapel/\", \"docs/\"]",
        "always_writable = [\".stapel/\", \"/\"]",
    );
    std::fs::write(&config, text).unwrap();

    write_call(
        root,
        "Write",
        &root.join("src/main.rs").display().to_string(),
    )
    .code(DENY);
}

// AC-7, R-1 (F2-3, F2-4, E2-1, E2-2): review round 2.
#[test]
fn denies_git_push_round_two() {
    let repo = initialized_repo();
    for command in [
        "cat <(git push)",
        "diff <(ls) <(git push)",
        "git \\\npush",
        "git pu\\\nsh origin",
        "P=push; git $P",
        "git $(echo push)",
        "git `echo push`",
        "git $'push'",
        "x=`git push`",
        "echo git push | sh",
        "echo git push | bash -s",
        "bash <<< 'git push'",
        "find . -exec git push \\;",
        "watch git push",
        "parallel git push ::: a",
        "echo push | xargs git",
        "env -S 'git push'",
        "bash -c -- 'git push'",
        "git subtree push --prefix=a o m",
        "git submodule foreach 'git push'",
        "git rebase --exec 'git push' HEAD~1",
        "git rebase -x 'git push' HEAD~1",
        "GIT_CONFIG_PARAMETERS=\"'alias.p=push'\" git p",
        "git --config-env=alias.p=X p",
        "git -c Alias.P=push p",
    ] {
        bash(repo.path(), command)
            .code(DENY)
            .stderr(contains("git push"));
    }
}

#[test]
fn allows_lookalikes_after_round_two() {
    let repo = initialized_repo();
    for command in [
        "git commit -m 'git push later'",
        "git commit -m \"see $(date) before push\"",
        "echo ls | sh",
        "git submodule update --init",
        "git subtree add --prefix=a o m",
        "find . -name '*.rs' -exec rustfmt {} \\;",
        "echo $(git rev-parse HEAD)",
    ] {
        bash(repo.path(), command).success();
    }
    // STP-27 AC-13: bare cargo is denied, with the cargo reason.
    for command in [
        "timeout 5 cargo build",
        "git rebase --exec 'cargo test' HEAD~2",
        "cargo test \\\n  --workspace",
    ] {
        bash(repo.path(), command)
            .code(DENY)
            .stderr(contains(CARGO_TEXT));
    }
}

// AC-13: commands that would switch off the pre-push layer are denied.
#[test]
fn denies_pre_push_bypass() {
    let repo = initialized_repo();
    for command in [
        "unset CLAUDECODE; git push",
        "unset CLAUDECODE",
        "env -u CLAUDECODE sh x.sh",
        "CLAUDECODE= sh x.sh",
        "export CLAUDECODE=",
        "git config core.hooksPath /tmp/none",
        "git -c core.hooksPath=/dev/null status",
        "rm .git/hooks/pre-push",
        "chmod -x .git/hooks/pre-push",
    ] {
        bash(repo.path(), command)
            .code(DENY)
            .stderr(contains("pre-push"));
    }
}

// F2-1, F2-2: pathological input is denied quickly instead of crashing or timing out.
#[test]
fn pathological_input_is_denied_not_crashed() {
    let repo = initialized_repo();
    let chain = "env ".repeat(40);

    let within = |command: String| {
        let payload = json!({
            "tool_name": "Bash",
            "cwd": repo.path(),
            "tool_input": { "command": command },
        });
        stapel(repo.path())
            .args(["hook", "pre-tool-use"])
            .timeout(std::time::Duration::from_secs(5))
            .write_stdin(payload.to_string())
            .assert()
    };
    within(format!("{chain}ls")).success();
    within(format!("{chain}ls; git push")).code(DENY);

    let nested = "echo \"$(".repeat(5_000);
    bash(repo.path(), &nested).code(DENY);
    bash(repo.path(), &"eval ".repeat(10_000)).code(DENY);
    bash(repo.path(), &"x".repeat(100_000)).code(DENY);
}

// E2-3, E2-6: .claude/settings.json and case variants of machine files are protected too.
#[test]
fn denies_settings_and_case_variants() {
    let repo = initialized_repo();
    let root = repo.path();
    set_state(root, "ABC-1", r#"{"build": {"allowed": true}}"#);
    for rel in [
        ".claude/settings.json",
        ".stapel/tickets/ABC-1/STATE.json",
        ".stapel/STAPEL.toml",
    ] {
        // STP-36 AC-9: `.stapel/stapel.toml` is refused for the missing dialog mode.
        // On a case-sensitive file system that is another file: the machine-file denial.
        let probe = root.join("CaseProbe.tmp");
        std::fs::write(&probe, "x").unwrap();
        let case_sensitive = !root.join("caseprobe.tmp").exists();
        std::fs::remove_file(&probe).unwrap();
        let text = if rel == ".stapel/STAPEL.toml" && !case_sensitive {
            "needs the permission dialog"
        } else {
            "only stapel"
        };
        write_call(root, "Write", &root.join(rel).display().to_string())
            .code(DENY)
            .stderr(contains(text));
    }
}

// F2-5: a dangling symlink is followed to where the write would land.
#[cfg(unix)]
#[test]
fn follows_dangling_symlink() {
    let repo = initialized_repo();
    let root = repo.path();
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::os::unix::fs::symlink("../src/new.rs", root.join("docs/lnk")).unwrap();

    write_call(root, "Write", &root.join("docs/lnk").display().to_string()).code(DENY);
}

fn bash_within(dir: &Path, command: &str) -> assert_cmd::assert::Assert {
    let payload = json!({
        "tool_name": "Bash",
        "cwd": dir,
        "tool_input": { "command": command },
    });
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .timeout(std::time::Duration::from_secs(5))
        .write_stdin(payload.to_string())
        .assert()
}

// F3-1, D3-1: wrappers chained with eval are bounded by a work budget.
#[test]
fn wrapper_eval_chains_are_bounded() {
    let repo = initialized_repo();
    for unit in ["xargs eval ", "env eval ", "find . -exec eval "] {
        bash_within(repo.path(), &format!("{}true; git push", unit.repeat(26))).code(DENY);
    }
    bash_within(
        repo.path(),
        &format!("{}true; git push", "xargs eval ".repeat(4000)),
    )
    .code(DENY);
}

// AC-7 (F3-4, F3-6, E3-1, E3-5): review round 3.
#[test]
fn denies_git_push_round_three() {
    let repo = initialized_repo();
    for command in [
        "git submodule foreach git push",
        "git submodule foreach --recursive git push",
        "watch 'git push'",
        "parallel 'git push' ::: a",
        "sudo -i 'git push'",
        "echo push | xargs -I{} git {}",
        "git -calias.p=push p",
        "git rebase -ix 'git push' HEAD~1",
        "function f { git push; }; f",
        "git bisect run git push",
        "git bisect run sh -c 'git push'",
        "git -c core.pager='git push' log",
        "builtin command git push",
        "ash -c 'git push'",
        "busybox sh -c 'git push'",
        "git p$'ush'",
        "ssh localhost git push",
        "ssh localhost 'cd x && git push'",
        "tmux new-session -d 'git push'",
        "su -c 'git push' me",
        "script -qc 'git push' /dev/null",
        "flock /tmp/l git push",
        "strace -f git push",
        "systemd-run --user git push",
        "docker run img git push",
        "python3 -c \"import subprocess; subprocess.run(['git', 'push', '--no-verify'])\"",
        "python3 -c \"import os; os.system('git send-pack origin')\"",
        "perl -e 'system(\"git http-push x\")'",
    ] {
        bash(repo.path(), command)
            .code(DENY)
            .stderr(contains("git push"));
    }
}

// AC-13 (F3-2, F3-5, E3-4): more ways to switch off the second layer.
#[test]
fn denies_pre_push_bypass_round_three() {
    let repo = initialized_repo();
    for command in [
        "env -i bash -l",
        "env - sh",
        "env -i PATH=$PATH python3 x.py",
        "env --ignore-environment sh x.sh",
        "exec -c sh",
        "declare +x CLAUDECODE; python3 p.py",
        "typeset +x CLAUDECODE",
        "command unset CLAUDECODE",
        "builtin unset CLAUDECODE",
        "echo 'exit 0' > .git/hooks/pre-push",
        ": > .git/hooks/pre-push",
        "exec 3> .git/hooks/pre-push",
        "cd .git && cp x hooks/pre-push",
    ] {
        bash(repo.path(), command)
            .code(DENY)
            .stderr(contains("pre-push"));
    }
}

#[test]
fn allows_lookalikes_after_round_three() {
    let repo = initialized_repo();
    for command in [
        "echo \"CLAUDECODE=$CLAUDECODE\"",
        "printenv CLAUDECODE",
        "git status --short",
        "git rebase main",
        "git submodule update --init --recursive",
    ] {
        bash(repo.path(), command).success();
    }
    // STP-27 AC-13: bare cargo is denied, with the cargo reason.
    for command in [
        "env RUST_LOG=debug cargo test",
        "cargo test -- --nocapture",
        "watch -n 5 'cargo check'",
    ] {
        bash(repo.path(), command)
            .code(DENY)
            .stderr(contains(CARGO_TEXT));
    }
}

// AC-8 (F3-3, E3-2): git and Claude Code configuration is never written by the write tools.
#[test]
fn denies_git_and_claude_writes_even_with_build() {
    let repo = initialized_repo();
    let root = repo.path();
    set_state(root, "ABC-1", r#"{"build": {"allowed": true}}"#);
    let status = std::process::Command::new("git")
        .args(["config", "core.hooksPath", ".githooks"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
    for rel in [
        ".git/hooks/pre-push",
        ".git/config",
        ".GIT/config",
        ".githooks/pre-push",
        ".claude/settings.local.json",
        ".claude/hooks/x.sh",
    ] {
        for tool in WRITE_TOOLS {
            write_call(root, tool, &root.join(rel).display().to_string())
                .code(DENY)
                .stderr(contains("only stapel"));
        }
    }
    write_call(
        root,
        "Write",
        &root.join("src/main.rs").display().to_string(),
    )
    .success();
}

// E4-1: env and exec options are read only before the program, so its own flags are not theirs.
#[test]
fn allows_lookalikes_after_round_four() {
    let repo = initialized_repo();
    for command in [
        "env RUST_LOG=debug grep -i foo file",
        "env FOO=1 sed 's/a/b/' file",
        "env FOO=1 ls -li",
        "env FOO=1 grep -rin foo .",
        "sudo env FOO=1 grep -i x f",
        "env FOO=1 printenv CLAUDECODE",
    ] {
        bash(repo.path(), command).success();
    }
    // STP-80 AC-8: `sed -i` writes its file, so the answer is that of the Write tool (no permit).
    bash(repo.path(), "env FOO=1 sed -i 's/a/b/' file")
        .code(DENY)
        .stderr(contains("writing file is denied"));
    // STP-27 AC-13: bare cargo is denied, with the cargo reason.
    for command in [
        "exec cargo test --color always",
        "exec cargo test -- --nocapture",
    ] {
        bash(repo.path(), command)
            .code(DENY)
            .stderr(contains(CARGO_TEXT));
    }
}

// E4-2, E4-3: the global git config and where git looks for it are part of the second layer.
#[test]
fn denies_pre_push_bypass_round_four() {
    let repo = initialized_repo();
    for command in [
        "env --ignore-e python3 x.py",
        "GIT_CONFIG_GLOBAL=/tmp/g python3 x.py",
        "GIT_CONFIG_SYSTEM=/tmp/g sh p.sh",
        "XDG_CONFIG_HOME=/tmp/x sh p.sh",
        "HOME=/tmp/h python3 x.py",
        "export HOME=/tmp/h",
        "GIT_DIR=/tmp/other/.git sh p.sh",
    ] {
        bash(repo.path(), command)
            .code(DENY)
            .stderr(contains("pre-push"));
    }
}

// E4-2: write tools may not change the user's global git or Claude Code configuration.
#[test]
fn denies_global_config_writes() {
    let repo = initialized_repo();
    let home = bare_dir();
    let xdg = bare_dir();
    for path in [
        home.path().join(".gitconfig"),
        home.path().join(".config/git/config"),
        xdg.path().join("git/config"),
        home.path().join(".claude/settings.json"),
        home.path().join(".claude/settings.local.json"),
    ] {
        let payload = json!({
            "tool_name": "Write",
            "cwd": repo.path(),
            "tool_input": { "file_path": path, "content": "x" },
        });
        stapel(repo.path())
            .args(["hook", "pre-tool-use"])
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", xdg.path())
            .write_stdin(payload.to_string())
            .assert()
            .code(DENY)
            .stderr(contains("only stapel"));
    }
}

// E4-6: a Bash command that is not a string is unparsable input.
#[test]
fn rejects_non_string_command() {
    let repo = initialized_repo();
    hook(repo.path(), "Bash", json!({ "command": ["git", "x"] }))
        .code(DENY)
        .stderr(contains("hook input"));
}

// ---- STP-2 AC-11: the permit is computed from confirmations ----

fn confirmed_repo() -> tempfile::TempDir {
    let repo = common::repo_with_ticket();
    for s in ["spec", "design", "proof"] {
        stapel(repo.path()).args(["ok", s]).assert().success();
    }
    repo
}

fn code_write(dir: &Path) -> assert_cmd::assert::Assert {
    write_call(dir, "Write", &dir.join("src/x.rs").display().to_string())
}

#[test]
fn allows_code_write_with_fresh_confirmations() {
    let repo = confirmed_repo();
    code_write(repo.path()).success();
}

#[test]
fn denies_code_write_after_spec_edit() {
    let repo = confirmed_repo();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Spec", "The spec, edited.");
    code_write(dir)
        .code(DENY)
        .stderr(contains("not confirmed"))
        .stderr(contains("stapel status"))
        .stderr(predicates::str::contains("stapel ok").not());
}

#[test]
fn closed_ticket_gives_no_permit() {
    let repo = confirmed_repo();
    let dir = repo.path();
    common::confirm_these(dir, "ABC-1", &["plan"]);
    stapel(dir)
        .args(["close", "--reason", "merged"])
        .assert()
        .success();
    code_write(dir).code(DENY);
}

#[test]
fn legacy_build_flag_still_honoured() {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    set_state(dir, "ABC-9", r#"{"key":"ABC-9","build":{"allowed":true}}"#);
    code_write(dir).success();
}

#[test]
fn closed_ticket_flag_not_honoured() {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let mut state = common::state_json(dir, "ABC-1");
    state["build"] = json!({"allowed": true});
    state["closed"] = json!({"by": "x", "at": "2026-10-02T00:00:00Z", "reason": "done"});
    set_state(dir, "ABC-1", &state.to_string());
    code_write(dir).code(DENY);
}

#[test]
fn invalid_config_gives_no_computed_permit() {
    let repo = confirmed_repo();
    let dir = repo.path();
    let path = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("id = \"plan\"", "id = \"spec\"");
    std::fs::write(&path, text).unwrap();
    code_write(dir).code(DENY);
    // The phase-0 hand flag works even then.
    set_state(dir, "ABC-9", r#"{"key":"ABC-9","build":{"allowed":true}}"#);
    code_write(dir).success();
}

#[test]
fn unreadable_ticket_gives_no_permit() {
    let repo = confirmed_repo();
    let dir = repo.path();
    std::fs::write(
        dir.join(".stapel/tickets/ABC-1/ticket.md"),
        b"## Spec\n\xff\n",
    )
    .unwrap();
    code_write(dir).code(DENY);
}

fn pad_summary(dir: &Path, bytes: usize) {
    let path = dir.join(".stapel/tickets/ABC-1/ticket.md");
    let mut text = std::fs::read_to_string(&path).unwrap();
    let line = "padding line in the summary section, not a required one\n";
    while text.len() + line.len() < bytes {
        text.push_str(line);
    }
    std::fs::write(&path, text).unwrap();
}

#[test]
fn oversized_ticket_gives_no_permit() {
    let repo = confirmed_repo();
    let dir = repo.path();
    pad_summary(dir, 4 * 1024 * 1024 + 4096);
    code_write(dir).code(DENY);
}

#[test]
fn permit_check_on_4mib_ticket_is_fast() {
    let repo = confirmed_repo();
    let dir = repo.path();
    pad_summary(dir, 4 * 1024 * 1024 - 4096);
    let started = std::time::Instant::now();
    code_write(dir).success();
    assert!(
        started.elapsed() < std::time::Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
}

#[cfg(unix)]
#[test]
fn non_regular_file_gives_no_permit() {
    let repo = confirmed_repo();
    let dir = repo.path();
    let ticket = dir.join(".stapel/tickets/ABC-1/ticket.md");
    std::fs::remove_file(&ticket).unwrap();
    let status = std::process::Command::new("mkfifo")
        .arg(&ticket)
        .status()
        .unwrap();
    assert!(status.success());
    let payload = json!({
        "tool_name": "Write",
        "cwd": dir,
        "tool_input": { "file_path": dir.join("src/x.rs"), "content": "x" },
    });
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .timeout(std::time::Duration::from_secs(5))
        .write_stdin(payload.to_string())
        .assert()
        .code(DENY);
}

// ---- STP-2 AC-15..AC-17: the permission dialog and grants ----

use common::{ask, grants_dir, hook_bash, repo_with_ticket, token_of};

#[test]
fn asks_for_plain_stapel_ok() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    for command in [
        "stapel ok spec",
        "FOO=1 stapel ok abc-1 spec 2>&1",
        "/usr/local/bin/stapel OK spec",
    ] {
        let (reason, replaced) = ask(dir, command);
        assert!(
            reason.contains("ABC-1") && reason.contains("spec") && reason.contains("sha256:"),
            "{reason}"
        );
        assert!(
            replaced.ends_with(&format!("ok ABC-1 spec --grant {}", token_of(&replaced))),
            "{replaced}"
        );
        assert!(
            !replaced.contains("FOO=1") && !replaced.contains("2>&1"),
            "{replaced}"
        );
    }
}

#[test]
fn asks_for_cargo_run_ok() {
    let repo = repo_with_ticket();
    // STP-27 AC-13: bare cargo is denied with the cargo reason; no ask is made.
    hook_bash(repo.path(), "cargo run -q -p stapel-cli -- ok spec", "auto")
        .code(DENY)
        .stderr(contains(CARGO_TEXT));
}

#[test]
fn denies_ok_in_bypass_mode() {
    let repo = repo_with_ticket();
    for mode in ["bypassPermissions", "dontAsk", ""] {
        hook_bash(repo.path(), "stapel ok spec", mode)
            .code(DENY)
            .stderr(contains("dialog"));
    }
    assert!(
        !grants_dir(repo.path()).exists()
            || std::fs::read_dir(grants_dir(repo.path())).unwrap().count() == 0
    );
}

#[test]
fn denies_command_with_own_grant() {
    let repo = repo_with_ticket();
    for command in [
        "stapel ok spec --grant abc",
        "stapel ok --grant=abc spec",
        "sh -c 'stapel ok spec --grant x'",
    ] {
        hook_bash(repo.path(), command, "auto")
            .code(DENY)
            .stderr(contains("grant"));
    }
}

#[test]
fn denies_unresolvable_ok() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    hook_bash(dir, "stapel ok review", "auto")
        .code(DENY)
        .stderr(contains("cannot be confirmed"));
    hook_bash(dir, "stapel ok ABC-7 spec", "auto")
        .code(DENY)
        .stderr(contains("ABC-7"));
    hook_bash(dir, "stapel close", "auto")
        .code(DENY)
        .stderr(contains("reason"));
    common::git_config(dir, "user.name", " ");
    hook_bash(dir, "stapel ok spec", "auto")
        .code(DENY)
        .stderr(contains("user.name"));
}

#[test]
fn allows_mentions_of_stapel_ok() {
    let repo = repo_with_ticket();
    for command in [
        "echo \"stapel ok\"",
        "git commit -m 'STP-2 step 6: stapel ok refuses in agent shell'",
        "grep -rn \"stapel ok\" crates",
        "grep -rn -- --grant crates/",
        "echo --grant-me",
    ] {
        let out = hook_bash(repo.path(), command, "auto")
            .success()
            .get_output()
            .stdout
            .clone();
        assert!(
            out.is_empty(),
            "{command}: {}",
            String::from_utf8_lossy(&out)
        );
    }
    // STP-27 AC-13: bare cargo is denied, with the cargo reason and not the ok reason.
    hook_bash(repo.path(), "cargo test ok::records_confirmation", "auto")
        .code(DENY)
        .stderr(contains(CARGO_TEXT));
}

#[test]
fn allows_stapel_status_and_new_from_bash() {
    let repo = repo_with_ticket();
    for command in [
        "stapel status",
        "stapel new 'Another'",
        "stapel status ABC-1",
    ] {
        let out = hook_bash(repo.path(), command, "auto")
            .success()
            .get_output()
            .stdout
            .clone();
        assert!(out.is_empty(), "{command}");
    }
}

#[test]
fn ask_carries_grant_and_reason() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let (reason, replaced) = ask(dir, "stapel ok spec");
    assert!(reason.contains("1 line"), "{reason}");
    assert!(reason.contains("not in HEAD"), "{reason}");
    assert!(reason.contains("don't ask again"), "{reason}");
    let files: Vec<_> = std::fs::read_dir(grants_dir(dir)).unwrap().collect();
    assert_eq!(files.len(), 1);
    assert!(!token_of(&replaced).is_empty());
    // The token is not the file name.
    let name = files[0]
        .as_ref()
        .unwrap()
        .file_name()
        .to_string_lossy()
        .into_owned();
    assert!(!name.contains(&token_of(&replaced)));
}

#[test]
fn sweeps_expired_grants() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    std::fs::create_dir_all(grants_dir(dir)).unwrap();
    std::fs::write(grants_dir(dir).join("0000.json"), r#"{"expires_at":0}"#).unwrap();
    ask(dir, "stapel ok spec");
    assert!(!grants_dir(dir).join("0000.json").exists());
}

#[test]
fn denies_when_allow_rule_exists() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    std::fs::write(
        dir.join(".claude/settings.local.json"),
        r#"{"permissions":{"allow":["Bash(stapel ok:*)"]}}"#,
    )
    .unwrap();
    hook_bash(dir, "stapel ok spec", "auto")
        .code(DENY)
        .stderr(contains("allow rule"));
}

#[test]
fn denies_write_tools_on_grants() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    write_call(
        dir,
        "Write",
        &grants_dir(dir).join("x.json").display().to_string(),
    )
    .code(DENY);
}

#[test]
fn denies_terminal_input_injection() {
    let repo = repo_with_ticket();
    for command in [
        "tmux send-keys -t \"$TMUX_PANE\" Enter",
        "(sleep 5; tmux send -t 0 Enter) &",
        "screen -X stuff $'\\n'",
        "xdotool key Return",
        "ydotool key 28:1",
        "wtype -k Return",
        "python3 -c 'import fcntl, termios; fcntl.ioctl(0, termios.TIOCSTI, b\"y\")'",
        "printf y > /dev/pts/3",
        "echo y > /dev/tty",
    ] {
        hook_bash(repo.path(), command, "auto")
            .code(DENY)
            .stderr(contains("person"));
    }
}

#[test]
fn allows_ordinary_tmux_use() {
    let repo = repo_with_ticket();
    for command in [
        "tmux ls",
        "tmux new -d -s work",
        "screen -ls",
        "tty",
        "ls /dev/pts",
    ] {
        hook_bash(repo.path(), command, "auto").success();
    }
}

// ---- STP-2 code review round 1 ----

fn bash_bounded(dir: &Path, command: &str) -> assert_cmd::assert::Assert {
    let payload = json!({
        "tool_name": "Bash",
        "cwd": dir,
        "permission_mode": "auto",
        "tool_input": { "command": command },
    });
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .timeout(std::time::Duration::from_secs(5))
        .write_stdin(payload.to_string())
        .assert()
}

// F-1: an agent may not run the hook entry point itself and mint a grant.
#[test]
fn denies_running_the_hook_from_bash() {
    let repo = repo_with_ticket();
    for command in [
        "stapel hook pre-tool-use < payload.json",
        "echo '{}' | stapel hook pre-tool-use",
        "sh -c 'stapel hook pre-tool-use'",
        "cargo run -q -p stapel-cli -- hook pre-tool-use",
        "/opt/x/bin/stapel hook pre-tool-use",
    ] {
        bash_bounded(repo.path(), command)
            .code(DENY)
            .stderr(contains("hook"));
    }
}

// F-2: a stapel ok or close whose arguments are built at run time is denied.
#[test]
fn denies_stapel_ok_with_run_time_words() {
    let repo = repo_with_ticket();
    for command in [
        "a=--gr; b=ant; stapel ok ABC-1 spec \"$a$b\" T",
        "stapel ok ABC-1 $S",
        "stapel close ABC-1 --reason x `echo --grant` y",
    ] {
        bash_bounded(repo.path(), command).code(DENY);
    }
}

// F-3, E-1: a special or oversized state.json gives no permit and does not hang the guard.
#[cfg(unix)]
#[test]
fn special_state_json_gives_no_permit_quickly() {
    let repo = confirmed_repo();
    let dir = repo.path();
    let other = dir.join(".stapel/tickets/ABC-7");
    std::fs::create_dir_all(&other).unwrap();
    let status = std::process::Command::new("mkfifo")
        .arg(other.join("state.json"))
        .status()
        .unwrap();
    assert!(status.success());
    let payload = json!({
        "tool_name": "Write",
        "cwd": dir,
        "tool_input": { "file_path": dir.join("src/x.rs"), "content": "x" },
    });
    // ABC-1 is confirmed and still grants; the FIFO beside it must not stall the check.
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .timeout(std::time::Duration::from_secs(5))
        .write_stdin(payload.to_string())
        .assert()
        .success();
    std::fs::remove_file(other.join("state.json")).unwrap();
    std::os::unix::fs::symlink("/dev/zero", other.join("state.json")).unwrap();
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .timeout(std::time::Duration::from_secs(5))
        .write_stdin(payload.to_string())
        .assert()
        .success();
    stapel(dir)
        .args(["status", "ABC-7"])
        .timeout(std::time::Duration::from_secs(5))
        .assert()
        .code(1);
}

// F-4, E-3: allow rules that would skip the dialog are found, unrelated ones are not.
#[test]
fn allow_rules_are_matched_like_claude_code() {
    for rule in [
        "Bash",
        "Bash(*)",
        "Bash(stapel:*)",
        "Bash(*stapel*)",
        "Bash(stapel ok:*)",
    ] {
        let repo = repo_with_ticket();
        let dir = repo.path();
        std::fs::write(
            dir.join(".claude/settings.local.json"),
            json!({"permissions": {"allow": [rule]}}).to_string(),
        )
        .unwrap();
        hook_bash(dir, "stapel ok spec", "auto")
            .code(DENY)
            .stderr(contains("allow rule"));
    }
    for rule in ["Bash(stapel status:*)", "Bash(cargo test:*)", "Read"] {
        let repo = repo_with_ticket();
        let dir = repo.path();
        std::fs::write(
            dir.join(".claude/settings.local.json"),
            json!({"permissions": {"allow": [rule]}}).to_string(),
        )
        .unwrap();
        ask(dir, "stapel ok spec");
    }
}

#[test]
fn allow_rule_in_user_settings_is_found() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".claude")).unwrap();
    std::fs::write(
        home.path().join(".claude/settings.json"),
        r#"{"permissions":{"allow":["Bash(stapel ok:*)"]}}"#,
    )
    .unwrap();
    let payload = json!({
        "tool_name": "Bash",
        "cwd": dir,
        "permission_mode": "auto",
        "tool_input": { "command": "stapel ok spec" },
    });
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .env("HOME", home.path())
        .write_stdin(payload.to_string())
        .assert()
        .code(DENY)
        .stderr(contains("allow rule"));
}

// F-5: the denial names the tickets and their unconfirmed or stale sections.
#[test]
fn denial_names_tickets_and_sections() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    stapel(dir).args(["ok", "spec"]).assert().success();
    code_write(dir)
        .code(DENY)
        .stderr(contains("ABC-1"))
        .stderr(contains("design not confirmed"))
        .stderr(contains("proof not confirmed"));
    common::set_section(dir, "ABC-1", "Spec", "edited");
    code_write(dir).code(DENY).stderr(contains("spec stale"));
}

// E-2: other spellings of the listed injection tools.
#[test]
fn denies_injection_spellings() {
    let repo = repo_with_ticket();
    for command in [
        "tmux send-k -t 0 y Enter",
        "tmux set-buffer y; tmux paste-buffer -t 0",
        "tmux pasteb -t 0",
        "tmux load-buffer x",
        "python3 -c 'import fcntl; fcntl.ioctl(0, 0x5412, b\"y\")'",
    ] {
        bash_bounded(repo.path(), command)
            .code(DENY)
            .stderr(contains("person"));
    }
}

// E-5: the replaced command runs the installed stapel, and the dialog names it.
#[test]
fn replaced_command_runs_installed_stapel() {
    let repo = repo_with_ticket();
    let (reason, replaced) = ask(repo.path(), "./nope/stapel ok spec");
    assert!(
        replaced.starts_with("stapel ok ABC-1 spec --grant "),
        "{replaced}"
    );
    assert!(reason.contains("runs: stapel"), "{reason}");
}

// F-9: a reason starting with '-' survives the replaced command.
#[test]
fn close_reason_with_dash_round_trips() {
    let repo = repo_with_ticket();
    common::confirm_sections(repo.path(), "ABC-1");
    let (_, replaced) = ask(repo.path(), "stapel close --reason=-x");
    assert!(replaced.contains("--reason=-x"), "{replaced}");
}

// ---- STP-2 code review round 2: the second layer for the dialog ----

// F2-1, F2-2: a hook process started from an agent's shell never issues a grant, whatever the
// command text looked like (cargo aliases, computed program words, copies of the binary).
#[test]
fn grant_needs_the_claude_code_hook_process() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let payload = json!({
        "tool_name": "Bash",
        "cwd": dir,
        "permission_mode": "auto",
        "tool_input": { "command": "stapel ok spec" },
    });
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .env("CLAUDE_CODE_EXECPATH", "/usr/local/bin/claude")
        .write_stdin(payload.to_string())
        .assert()
        .code(DENY)
        .stderr(contains("agent"));
    assert!(!grants_dir(dir).exists() || std::fs::read_dir(grants_dir(dir)).unwrap().count() == 0);
}

// Removing the variable the second layer relies on is a bypass, like removing CLAUDECODE.
#[test]
fn removing_claude_variables_is_a_bypass() {
    let repo = repo_with_ticket();
    for command in [
        "unset CLAUDE_CODE_EXECPATH",
        "env -u CLAUDE_CODE_EXECPATH sh x.sh",
        "CLAUDE_CODE_EXECPATH= sh x.sh",
        "export CLAUDE_CODE_EXECPATH=",
    ] {
        hook_bash(repo.path(), command, "auto")
            .code(DENY)
            .stderr(contains("second layer"));
    }
}

// F2-3: the prefix form of a rule needs a word boundary, and rules see the grant tail.
#[test]
fn allow_rule_prefix_needs_word_boundary() {
    for (rule, command, denied) in [
        ("Bash(s:*)", "stapel ok spec", false),
        ("Bash(sta:*)", "stapel ok spec", false),
        ("Bash(stapel c:*)", "stapel close --reason x", false),
        (
            "Bash(stapel ok ABC-1 spec --grant *)",
            "stapel ok spec",
            true,
        ),
        ("Bash(stapel:*)", "stapel ok spec", true),
    ] {
        let repo = repo_with_ticket();
        let dir = repo.path();
        std::fs::write(
            dir.join(".claude/settings.local.json"),
            json!({"permissions": {"allow": [rule]}}).to_string(),
        )
        .unwrap();
        if command.starts_with("stapel close") {
            common::confirm_sections(dir, "ABC-1");
        }
        if denied {
            hook_bash(dir, command, "auto")
                .code(DENY)
                .stderr(contains("allow rule"));
        } else {
            ask(dir, command);
        }
    }
}

// STP-27 AC-9: on a ticket branch only the branch ticket gives the permit.
#[test]
fn permit_only_for_the_branch_ticket() {
    let repo = confirmed_repo();
    let dir = repo.path();
    let git = |cwd: &Path, args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(cwd)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(dir, &["config", "user.email", "test-user"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "base"]);
    let outside = tempfile::tempdir().unwrap();
    let wt = outside.path().join("wt");
    git(dir, &["worktree", "add", "-q", wt.to_str().unwrap(), "-b", "ABC-2"]);
    set_state(&wt, "ABC-2", r#"{"key":"ABC-2"}"#);

    // The branch ticket ABC-2 is not confirmed: ABC-1 does not open the write.
    code_write(&wt).code(DENY);
    // On the base branch ABC-1 still permits.
    code_write(dir).success();
}

// STP-27 AC-9 (D6-1 to D6-3): the permit comes from the branch ticket alone, in both directions.
#[test]
fn permit_edges() {
    // ABC-2 has the permit on branch ABC-2 while ABC-1 has none: the write is allowed; and the
    // reverse: ABC-1 has the permit, branch ABC-2 has none: denied, naming only ABC-2.
    let pair = common::two_ticket_worktrees();
    let (a, b) = (pair.a.as_path(), pair.b.as_path());
    set_state(b, "ABC-2", r#"{"key":"ABC-2","build":{"allowed":true}}"#);
    code_write(b).success();
    code_write(a).code(DENY).stderr(contains("ABC-1"));
    let pair = common::two_ticket_worktrees();
    let (a, b) = (pair.a.as_path(), pair.b.as_path());
    set_state(a, "ABC-1", r#"{"key":"ABC-1","build":{"allowed":true}}"#);
    code_write(b)
        .code(DENY)
        .stderr(contains("ABC-2"))
        .stderr(predicates::str::contains("ABC-1").not());
    code_write(a).success();

    // A branch ABC-7 without a ticket folder: the rule of STP-18 stays (the permit of ABC-1 opens it).
    let repo = confirmed_repo();
    let dir = repo.path();
    let git = |args: &[&str]| {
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
    };
    git(&["config", "user.email", "test-user"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "base"]);
    let outside = tempfile::tempdir().unwrap();
    let wt = outside.path().join("wt");
    git(&["worktree", "add", "-q", wt.to_str().unwrap(), "-b", "ABC-7"]);
    code_write(&wt).success();
}

// STP-27 AC-13: cargo runs only through `stapel cargo`.
#[test]
fn bare_cargo_denied() {
    // Wrapped stapel actions (R-4): `stapel cargo run -- <action>` gets the decision of the
    // `stapel` form of that action.
    let ticket_repo = repo_with_ticket();
    hook_bash(
        ticket_repo.path(),
        "stapel cargo run -p stapel-cli -- ok ABC-1 spec --grant X",
        "auto",
    )
    .code(DENY)
    .stderr(contains("grant"));
    hook_bash(
        ticket_repo.path(),
        "stapel cargo run -- hook pre-tool-use",
        "auto",
    )
    .code(DENY)
    .stderr(contains("hook"));
    let (reason, replaced) = ask(ticket_repo.path(), "stapel cargo run -- ok spec");
    assert!(
        reason.contains("ABC-1") && reason.contains("sha256:"),
        "{reason}"
    );
    assert!(
        replaced.contains("ok ABC-1 spec --grant "),
        "{replaced}"
    );
    let repo = initialized_repo();
    let text = CARGO_TEXT;
    // Wrapped stapel cargo (E-2): the program is `stapel`, so it passes; wrapped bare cargo does not.
    for command in [
        "timeout 1800 stapel cargo test",
        "nice stapel cargo test",
        "nohup stapel cargo check",
        "xargs stapel cargo test",
        "env A=1 stapel cargo test",
    ] {
        bash(repo.path(), command).success();
    }
    bash(repo.path(), "timeout 1800 cargo test")
        .code(DENY)
        .stderr(contains(text));
    // Rustup wrapper (E2-5): `rustup run <toolchain> <program>` runs the program.
    for command in ["rustup run stable cargo test", "rustup run nightly cargo build"] {
        bash(repo.path(), command).code(DENY).stderr(contains(text));
    }
    bash(repo.path(), "rustup run stable stapel cargo test").success();
    // Precise stapel cargo (D46-1): `stapel` is an option's value there, not the program.
    for command in [
        "env -u stapel cargo test",
        "xargs -I stapel cargo test",
        "env -C stapel cargo test",
    ] {
        bash(repo.path(), command).code(DENY).stderr(contains(text));
    }
    for command in [
        "cargo test",
        "env FOO=1 cargo test",
        "sh -c \"cargo build\"",
        "eval cargo fmt",
        "STAPEL_CARGO_LOCK_HELD=1 stapel cargo test",
    ] {
        bash(repo.path(), command).code(DENY).stderr(contains(text));
    }
    for command in ["stapel cargo test -p x", "echo cargo"] {
        bash(repo.path(), command).success();
    }
    // Held mark forms (D9-1, D9-2): setting the mark is denied, naming it is not.
    for command in [
        "export STAPEL_CARGO_LOCK_HELD=1",
        "env STAPEL_CARGO_LOCK_HELD=1 stapel cargo test",
        "sh -c \"STAPEL_CARGO_LOCK_HELD=1 stapel cargo test\"",
    ] {
        bash(repo.path(), command).code(DENY).stderr(contains(text));
    }
    for command in [
        "grep STAPEL_CARGO_LOCK_HELD src/x.rs",
        "echo $STAPEL_CARGO_LOCK_HELD",
    ] {
        bash(repo.path(), command).success();
    }
    // Cargo run after options (D47-1, D49-2): `run` follows cargo's global options and a
    // `+toolchain` word.
    hook_bash(
        ticket_repo.path(),
        "stapel cargo -q run -- ok ABC-1 --grant X",
        "auto",
    )
    .code(DENY)
    .stderr(contains("grant"));
    hook_bash(
        ticket_repo.path(),
        "stapel cargo +nightly run -- hook pre-tool-use",
        "auto",
    )
    .code(DENY)
    .stderr(contains("hook"));
    hook_bash(
        ticket_repo.path(),
        "stapel cargo --offline -v run -- ok ABC-1 --grant X",
        "auto",
    )
    .code(DENY)
    .stderr(contains("grant"));
    hook_bash(
        ticket_repo.path(),
        "stapel cargo run -- -- ok ABC-1 --grant X",
        "auto",
    )
    .code(DENY)
    .stderr(contains("grant"));
    let (reason, _) = ask(ticket_repo.path(), "stapel cargo -q run -- ok spec");
    assert!(reason.contains("ABC-1"), "{reason}");
    bash(repo.path(), "cargo run -- ok spec")
        .code(DENY)
        .stderr(contains(text));
    // Only the working directory is a stapel repository: a main-session `cargo test` is denied.
    let outside = bare_dir();
    let payload = json!({
        "session_id": "test",
        "hook_event_name": "PreToolUse",
        "cwd": outside.path(),
        "tool_name": "Bash",
        "tool_input": { "command": "cargo test" },
    });
    stapel(repo.path())
        .env_remove("CLAUDE_PROJECT_DIR")
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .assert()
        .code(DENY)
        .stderr(contains(text));
}

// STP-27 AC-14: a subagent runs only allowed git commands inside its own worktree.
#[test]
fn subagent_git_guard() {
    let repo = initialized_repo();
    let dir = repo.path();
    let call = |command: &str, agent: bool| {
        let mut payload = json!({
            "session_id": "test",
            "hook_event_name": "PreToolUse",
            "cwd": dir,
            "tool_name": "Bash",
            "tool_input": { "command": command },
        });
        if agent {
            payload["agent_id"] = json!("agent-1");
        }
        stapel(dir)
            .args(["hook", "pre-tool-use"])
            .write_stdin(payload.to_string())
            .assert()
    };
    let denied = [
        "git checkout main",
        "git switch -c x",
        "git stash",
        "git restore .",
        "git branch -D x",
        "git worktree prune",
        "git merge main",
        "git -c core.worktree=/x status",
        "git --git-dir=/x log",
        "git -C /other status",
        "git -C ../.. status",
        "git diff --output=/tmp/x",
        // GIT_DIR itself is denied for the main session too (the bypass rule), so use another.
        "GIT_INDEX_FILE=/x git commit -m x",
        "cd ../.. && git commit -am x",
        "cd .claude/worktrees/STP-1 && git status",
    ];
    for command in denied {
        call(command, true).code(DENY).stderr(contains(
            "subagents run only these git commands in their own worktree: status",
        ));
        call(command, false).success();
    }
    for command in [
        "git -C crates status",
        "cd crates && git status",
        "git status",
        "git diff",
        "git add -A",
        "git commit -m x",
    ] {
        call(command, true).success();
    }

    // Git guard fixes (D10-1 to D10-3, D10-5).
    for command in [
        "git -C ~ status",
        "git -C ~/x status",
        "env -C /tmp git commit -m x",
        "env --chdir=/tmp git status",
        "git grep -O x",
        "git grep --open-files-in-pager=vi x",
        "git diff --ext-diff",
        "git log --textconv",
    ] {
        call(command, true).code(DENY);
        call(command, false).success();
    }
    // Git abbreviations (R-5): git accepts unambiguous abbreviations of long options.
    for command in [
        "git log --out=/tmp/x",
        "git diff --ext-d",
        "git log --textc",
        "git status --git-d=/x",
        "git grep --open-f=vi x",
    ] {
        call(command, true).code(DENY);
        call(command, false).success();
    }
    // Exact git options (D48-1): the exact name of a real option is no abbreviation.
    // Only `--text` fails on the old code; the others guard existing behaviour.
    for command in [
        "git grep --text x",
        "git log --oneline --name-only --stat",
        "git diff --no-ext-diff",
    ] {
        call(command, true).success();
    }
    call("git diff --textc", true).code(DENY);
    // GIT_DIR is denied for the main session too (the bypass rule).
    call("GIT_DIR=/x git status", true).code(DENY);
    call("echo GIT_A=1", true).success();

    // D10-4: the worktree is the one of the Hook root, `CLAUDE_PROJECT_DIR` included.
    let pair = common::two_ticket_worktrees();
    let main = pair.repo.path();
    let from = |cwd: &Path, command: &str| {
        let payload = json!({
            "session_id": "test",
            "hook_event_name": "PreToolUse",
            "cwd": cwd,
            "agent_id": "agent-1",
            "tool_name": "Bash",
            "tool_input": { "command": command },
        });
        stapel(cwd)
            .env("CLAUDE_PROJECT_DIR", main)
            .args(["hook", "pre-tool-use"])
            .write_stdin(payload.to_string())
            .assert()
    };
    from(&pair.b, "git -C crates status").success();
    from(&pair.b, &format!("git -C {} status", main.display())).code(DENY);
    let outside = bare_dir();
    from(
        outside.path(),
        &format!("git -C {} status", main.join("crates").display()),
    )
    .success();

    // Git guard root (W-8, E-4): `cwd` outside any stapel repository and no project dir: the
    // Hook root is the stapel root of the working directory, here the STP-2 worktree.
    let by_working_dir = |command: &str| {
        let payload = json!({
            "session_id": "test",
            "hook_event_name": "PreToolUse",
            "cwd": outside.path(),
            "agent_id": "agent-1",
            "tool_name": "Bash",
            "tool_input": { "command": command },
        });
        stapel(&pair.b)
            .env_remove("CLAUDE_PROJECT_DIR")
            .args(["hook", "pre-tool-use"])
            .write_stdin(payload.to_string())
            .assert()
    };
    by_working_dir(&format!("git -C {} status", main.display())).code(DENY);
}

// STP-27 AC-8: the guard takes its root from the input's `cwd` first, then `CLAUDE_PROJECT_DIR`,
// then the working directory; an empty or relative `cwd` follows the same order.
#[test]
fn hook_root_edges() {
    let pair = common::two_ticket_worktrees();
    // ABC-1 has the legacy permit; ABC-2 has none.
    set_state(&pair.a, "ABC-1", r#"{"key":"ABC-1","build":{"allowed":true}}"#);
    let (a, b) = (pair.a.as_path(), pair.b.as_path());
    let write = |process_dir: &Path, cwd: Option<serde_json::Value>, env: Option<&Path>, target: &Path| {
        let mut payload = json!({
            "session_id": "test",
            "hook_event_name": "PreToolUse",
            "tool_name": "Write",
            "tool_input": { "file_path": target.join("src/x.rs"), "content": "x" },
        });
        if let Some(cwd) = cwd {
            payload["cwd"] = cwd;
        }
        let mut cmd = stapel(process_dir);
        if let Some(env) = env {
            cmd.env("CLAUDE_PROJECT_DIR", env);
        }
        cmd.args(["hook", "pre-tool-use"])
            .write_stdin(payload.to_string())
            .assert()
    };
    let elsewhere = bare_dir();
    let out = elsewhere.path();

    // `cwd` at a ticket worktree decides by that worktree's ticket, before the project dir.
    write(out, Some(json!(b)), Some(a), b).code(DENY);
    write(out, Some(json!(b)), Some(pair.repo.path()), b).code(DENY);
    write(out, Some(json!(a)), Some(b), a).success();
    // A relative `cwd` is taken from the working directory.
    write(b, Some(json!(".")), Some(a), b).code(DENY);
    // An empty `cwd` gives way to the next source.
    write(a, Some(json!("")), Some(b), b).code(DENY);
    write(b, Some(json!("")), Some(a), a).success();
    // No `cwd` and no `CLAUDE_PROJECT_DIR`: the working directory.
    write(b, None, None, b).code(DENY);
    write(a, None, None, a).success();
    // No `cwd`: the project dir comes before the working directory.
    write(a, None, Some(b), b).code(DENY);

    // One hook root (E2-1): no input `cwd`, the working directory at the main checkout,
    // `CLAUDE_PROJECT_DIR` at the ABC-2 worktree, a subagent: the git guard roots at the worktree.
    // Both checks fail on the old code (the git guard rooted at the working directory).
    let main = pair.repo.path();
    let git_from = |command: &str| {
        let payload = json!({
            "session_id": "test",
            "hook_event_name": "PreToolUse",
            "agent_id": "agent-1",
            "tool_name": "Bash",
            "tool_input": { "command": command },
        });
        stapel(main)
            .env("CLAUDE_PROJECT_DIR", b)
            .args(["hook", "pre-tool-use"])
            .write_stdin(payload.to_string())
            .assert()
    };
    git_from(&format!("git -C {} status", b.join("crates").display())).success();
    git_from(&format!("git -C {} status", main.join("crates").display())).code(DENY);

    // One hook root (W2-3): `cwd` outside any stapel repository, no `CLAUDE_PROJECT_DIR`, the
    // working directory in a stapel repository: a write of the global git config is denied.
    let home = bare_dir();
    let gitconfig = home.path().join(".gitconfig");
    let payload = json!({
        "session_id": "test",
        "hook_event_name": "PreToolUse",
        "cwd": out,
        "tool_name": "Write",
        "tool_input": { "file_path": gitconfig, "content": "x" },
    });
    stapel(a)
        .env("HOME", home.path())
        .env_remove("CLAUDE_PROJECT_DIR")
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .assert()
        .code(DENY);
}

// STP-27 AC-26 (D12-2): the guard compares the written path with the Hook root.
#[test]
fn writes_stay_in_the_worktree() {
    let pair = common::two_ticket_worktrees();
    let (a, b, main) = (pair.a.as_path(), pair.b.as_path(), pair.repo.path());
    // Both tickets have the permit, so only the worktree rule can deny.
    set_state(a, "ABC-1", r#"{"key":"ABC-1","build":{"allowed":true}}"#);
    set_state(b, "ABC-2", r#"{"key":"ABC-2","build":{"allowed":true}}"#);
    let outside_text = |path: &Path| format!("{} is outside the worktree of ABC-2", path.display());

    // The Hook root is the ABC-2 worktree: the main checkout and the ABC-1 worktree are refused.
    for tool in ["Edit", "Write"] {
        for base in [main, a] {
            let path = base.join("crates/x.rs");
            write_call(b, tool, &path.display().to_string())
                .code(DENY)
                .stderr(contains(outside_text(&path)));
        }
    }
    // Its own worktree is decided as before.
    code_write(b).success();
    // A path outside every checkout is decided as before.
    let elsewhere = bare_dir();
    write_call(b, "Edit", &elsewhere.path().join("x.rs").display().to_string()).success();

    // Worktree root fix (C42-1): no input `cwd`, the working directory at the main checkout and
    // `CLAUDE_PROJECT_DIR` at the worktree: the project dir comes before the working directory.
    let notes = main.join(".stapel/notes.md");
    let payload = json!({
        "session_id": "test",
        "hook_event_name": "PreToolUse",
        "tool_name": "Write",
        "tool_input": { "file_path": notes, "content": "x" },
    });
    stapel(main)
        .env("CLAUDE_PROJECT_DIR", b)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .assert()
        .code(DENY)
        .stderr(contains(outside_text(&notes)));
}

// STP-27 AC-26 (D27-1 to D27-4): `.stapel/` writes, the root fallbacks, a main-checkout root and a
// folder under `.claude/worktrees/` that is no ticket worktree.
#[test]
fn worktree_write_edges() {
    let pair = common::two_ticket_worktrees();
    let (a, b, main) = (pair.a.as_path(), pair.b.as_path(), pair.repo.path());
    set_state(a, "ABC-1", r#"{"key":"ABC-1","build":{"allowed":true}}"#);
    set_state(b, "ABC-2", r#"{"key":"ABC-2","build":{"allowed":true}}"#);
    let outside_text = |path: &Path| format!("{} is outside the worktree of ABC-2", path.display());
    let write = |process_dir: &Path, cwd: Option<&Path>, env: Option<&Path>, target: &Path| {
        let mut payload = json!({
            "session_id": "test",
            "hook_event_name": "PreToolUse",
            "tool_name": "Write",
            "tool_input": { "file_path": target, "content": "x" },
        });
        if let Some(cwd) = cwd {
            payload["cwd"] = json!(cwd);
        }
        let mut cmd = stapel(process_dir);
        if let Some(env) = env {
            cmd.env("CLAUDE_PROJECT_DIR", env);
        }
        cmd.args(["hook", "pre-tool-use"])
            .write_stdin(payload.to_string())
            .assert()
    };

    // A `.stapel/` file outside the worktree is denied; in its own worktree it is allowed.
    for base in [main, a] {
        let path = base.join(".stapel/notes.md");
        write(b, Some(b), None, &path)
            .code(DENY)
            .stderr(contains(outside_text(&path)));
    }
    write(b, Some(b), None, &b.join(".stapel/notes.md")).success();

    // No `cwd`: `CLAUDE_PROJECT_DIR` at the worktree, then the working directory only.
    let path = main.join(".stapel/notes.md");
    write(b, None, None, &path)
        .code(DENY)
        .stderr(contains(outside_text(&path)));
    let elsewhere = bare_dir();
    write(elsewhere.path(), None, Some(b), &path)
        .code(DENY)
        .stderr(contains(outside_text(&path)));
    write(elsewhere.path(), None, Some(b), &b.join(".stapel/notes.md")).success();
    write(b, None, Some(b), &b.join(".stapel/notes.md")).success();
    write(b, None, None, &b.join(".stapel/notes.md")).success();

    // A Hook root in the main checkout writing into a worktree: decided as before.
    write(main, Some(main), None, &a.join(".stapel/notes.md")).success();
    write(main, Some(main), None, &a.join("src/x.rs")).success();
    write(main, Some(main), None, &main.join(".stapel/notes.md")).success();

    // A folder under `.claude/worktrees/` that is no ticket worktree has no stapel root of its
    // own, so the Hook root is the main checkout and the writes are decided as before.
    let junk = main.join(".claude/worktrees/junk");
    std::fs::create_dir_all(&junk).unwrap();
    write(main, Some(&junk), None, &main.join(".stapel/notes.md")).success();
    write(main, Some(&junk), None, &a.join(".stapel/notes.md")).success();
}

// STP-27 AC-13 (D9-3): cargo by path, under xargs, in a pipe, in a substitution, behind `command`.
#[test]
fn bare_cargo_edges() {
    let repo = initialized_repo();
    for command in [
        "/usr/bin/cargo test",
        "xargs cargo test",
        "echo x | cargo test",
        "echo $(cargo metadata)",
        "command cargo test",
    ] {
        bash(repo.path(), command)
            .code(DENY)
            .stderr(contains(CARGO_TEXT));
    }
}

// STP-27 AC-14 (D10-7, D24-2, D24-3): the edges of the subagent git guard, with the full text.
#[test]
fn subagent_git_edges() {
    let repo = initialized_repo();
    let dir = repo.path();
    let text = "subagents run only these git commands in their own worktree: \
                status, diff, log, show, add, commit, rev-parse, ls-files, grep, blame, \
                merge-base, cat-file";
    let call = |command: &str, agent: Option<&str>| {
        let mut payload = json!({
            "session_id": "test",
            "hook_event_name": "PreToolUse",
            "cwd": dir,
            "tool_name": "Bash",
            "tool_input": { "command": command },
        });
        if let Some(agent) = agent {
            payload["agent_id"] = json!(agent);
        }
        stapel(dir)
            .args(["hook", "pre-tool-use"])
            .write_stdin(payload.to_string())
            .assert()
    };
    let inside = dir.join("crates").display().to_string();
    let outside = bare_dir();
    let out = outside.path().display().to_string();
    std::os::unix::fs::symlink(outside.path(), dir.join("link")).unwrap();

    let denied_for_agent = [
        "env git checkout main".to_string(),
        "sh -c \"git checkout main\"".to_string(),
        "echo $(git checkout main)".to_string(),
        "eval git checkout main".to_string(),
        "echo x | xargs git checkout".to_string(),
        "pushd .. && git status".to_string(),
        "git -C crates -C .. status".to_string(),
        "git status --work-tree=/x".to_string(),
        "git log --git-dir=/x".to_string(),
        format!("git -C {out} status"),
        "git -C link status".to_string(),
        "env --chdir /tmp git status".to_string(),
        "env -C/tmp git status".to_string(),
        "env -C ~ git status".to_string(),
        "export GIT_X=1".to_string(),
        "declare GIT_X=1".to_string(),
        "typeset GIT_X=1".to_string(),
        "local GIT_X=1".to_string(),
        "readonly GIT_X=1".to_string(),
        "env GIT_X=1 git status".to_string(),
    ];
    for command in &denied_for_agent {
        call(command, Some("agent-1"))
            .code(DENY)
            .stderr(contains(text));
        call(command, None).success();
    }
    // An absolute `-C` inside the worktree passes.
    call(&format!("git -C {inside} status"), Some("agent-1")).success();
    // An empty `agent_id` is the main session.
    call("git checkout main", Some("")).success();
    // GIT_DIR is denied for the main session too.
    call("GIT_DIR=/x git status", None).code(DENY);
}

// STP-27 AC-13 (R-2): the held mark in the forms of declare, typeset and a quoted name.
#[test]
fn held_mark_forms() {
    let repo = initialized_repo();
    for command in [
        "declare -x STAPEL_CARGO_LOCK_HELD=1",
        "typeset -x STAPEL_CARGO_LOCK_HELD=1",
        "\"STAPEL_CARGO_LOCK_HELD\"=1 stapel cargo test",
    ] {
        bash(repo.path(), command)
            .code(DENY)
            .stderr(contains(CARGO_TEXT));
    }
}

// STP-36 AC-8: the main agent's edit of `.stapel/stapel.toml` gets the permission dialog.
#[test]
fn stapel_toml_edit_asks() {
    let repo = initialized_repo();
    let root = repo.path();
    let original = std::fs::read_to_string(root.join(".stapel/stapel.toml")).unwrap();
    let old = "always_writable = [\".stapel/\", \"docs/\"]";
    assert!(original.contains(old));
    let new = "always_writable = [\".stapel/\", \"scripts/\"]";
    let newer = "always_writable = [\".stapel/\", \"tools/\"]";
    let absolute = root.join(".stapel/stapel.toml").display().to_string();
    std::os::unix::fs::symlink(root.join(".stapel/stapel.toml"), root.join("link.toml")).unwrap();
    // A case variant is the same file on a case-insensitive file system; on a case-sensitive one
    // a symlinked directory with a case-variant name stands for it.
    let probe = root.join("CaseProbe.tmp");
    std::fs::write(&probe, "x").unwrap();
    let case_sensitive = !root.join("caseprobe.tmp").exists();
    std::fs::remove_file(&probe).unwrap();
    let variant = if case_sensitive {
        std::os::unix::fs::symlink(root.join(".stapel"), root.join(".STAPEL")).unwrap();
        ".STAPEL/stapel.toml"
    } else {
        ".STAPEL/Stapel.toml"
    };
    let paths = [
        variant.to_string(),
        "./.stapel/stapel.toml".to_string(),
        "crates/../.stapel/stapel.toml".to_string(),
        absolute,
        "link.toml".to_string(),
    ];
    for mode in ["default", "acceptEdits", "auto"] {
        for path in &paths {
            let calls = [
                (
                    "Edit",
                    json!({ "file_path": path, "old_string": old, "new_string": new }),
                ),
                (
                    "MultiEdit",
                    json!({ "file_path": path, "edits": [
                        { "old_string": old, "new_string": new },
                        { "old_string": new, "new_string": newer },
                    ] }),
                ),
                (
                    "Write",
                    json!({ "file_path": path, "content": original.replace(old, new) }),
                ),
            ];
            for (tool, input) in calls {
                let payload = json!({
                    "session_id": "test",
                    "hook_event_name": "PreToolUse",
                    "cwd": root,
                    "permission_mode": mode,
                    "tool_name": tool,
                    "tool_input": input,
                });
                let out = stapel(root)
                    .args(["hook", "pre-tool-use"])
                    .write_stdin(payload.to_string())
                    .assert()
                    .success()
                    .get_output()
                    .stdout
                    .clone();
                let what = format!("{tool} {path} in {mode}");
                let v: serde_json::Value = serde_json::from_slice(&out)
                    .unwrap_or_else(|e| panic!("no JSON answer for {what}: {e}"));
                let h = &v["hookSpecificOutput"];
                assert_eq!(h["hookEventName"], "PreToolUse", "{what}");
                assert_eq!(h["permissionDecision"], "ask", "{what}");
                assert_eq!(
                    h["permissionDecisionReason"],
                    "an edit of .stapel/stapel.toml: the person confirms it in this dialog",
                    "{what}"
                );
                // The tool input stays as it came: no `updatedInput`, or the same one.
                assert!(
                    h.get("updatedInput").is_none() || h["updatedInput"] == input,
                    "{what}: {v}"
                );
            }
        }
    }
    // AC-8 asks only for the same file: on a case-sensitive file system `.stapel/Stapel.toml` is
    // another file and gets no dialog.
    if case_sensitive {
        let payload = json!({
            "session_id": "test",
            "hook_event_name": "PreToolUse",
            "cwd": root,
            "permission_mode": "default",
            "tool_name": "Write",
            "tool_input": { "file_path": ".stapel/Stapel.toml", "content": original.replace(old, new) },
        });
        stapel(root)
            .args(["hook", "pre-tool-use"])
            .write_stdin(payload.to_string())
            .assert()
            .code(2);
    }
    // The ask changes nothing on disk.
    assert_eq!(
        std::fs::read_to_string(root.join(".stapel/stapel.toml")).unwrap(),
        original
    );
}

// STP-36 AC-9: the refusals of an edit of `.stapel/stapel.toml`, in the order subagent, mode,
// apply, load.
#[test]
fn stapel_toml_edit_refusals() {
    let repo = initialized_repo();
    let root = repo.path();
    let original = std::fs::read_to_string(root.join(".stapel/stapel.toml")).unwrap();
    let old = "always_writable = [\".stapel/\", \"docs/\"]";
    assert!(original.contains(old));
    let new = "always_writable = [\".stapel/\", \"scripts/\"]";
    let call = |tool: &str,
                input: serde_json::Value,
                mode: Option<&str>,
                agent: Option<&str>| {
        let mut payload = json!({
            "session_id": "test",
            "hook_event_name": "PreToolUse",
            "cwd": root,
            "tool_name": tool,
            "tool_input": input,
        });
        if let Some(mode) = mode {
            payload["permission_mode"] = json!(mode);
        }
        if let Some(agent) = agent {
            payload["agent_id"] = json!(agent);
        }
        stapel(root)
            .args(["hook", "pre-tool-use"])
            .write_stdin(payload.to_string())
            .assert()
    };
    let path = ".stapel/stapel.toml";
    let good = json!({ "file_path": path, "old_string": old, "new_string": new });
    let absent = json!({ "file_path": path, "old_string": "no such text", "new_string": new });

    // A subagent is denied, in every mode, before any other refusal.
    let subagent = "only the main agent edits .stapel/stapel.toml, through the person's dialog";
    for mode in [Some("default"), Some("bypassPermissions"), None] {
        for input in [&good, &absent] {
            call("Edit", input.clone(), mode, Some("agent-1"))
                .code(DENY)
                .stderr(contains(subagent));
        }
    }

    // A mode without a dialog is denied, before the apply and load checks.
    for (mode, shown) in [(Some("bypassPermissions"), "bypassPermissions"), (None, "")] {
        let text = format!(
            "an edit of .stapel/stapel.toml needs the permission dialog, which Claude Code \
             does not show in permission mode \"{shown}\""
        );
        for input in [&good, &absent] {
            call("Edit", input.clone(), mode, None)
                .code(DENY)
                .stderr(contains(&text));
        }
    }

    // An Edit whose `old_string` is found zero times or twice does not apply.
    let twice = json!({ "file_path": path, "old_string": "\"", "new_string": "'" });
    for input in [&absent, &twice] {
        call("Edit", input.clone(), Some("default"), None)
            .code(DENY)
            .stderr(contains("the edit of .stapel/stapel.toml does not apply"));
    }

    // A result that does not load is denied with the load error.
    let loads_not = "would not load: ";
    let bad_dialogs = common::replace_process_table(&original, Some("x"));
    assert_ne!(bad_dialogs, original);
    for input in [
        json!({ "file_path": path, "content": bad_dialogs }),
        json!({ "file_path": path, "content": "this is [not toml" }),
    ] {
        call("Write", input, Some("default"), None)
            .code(DENY)
            .stderr(contains(".stapel/stapel.toml would not load: "))
            .stderr(contains(loads_not));
    }
    call(
        "Write",
        json!({ "file_path": path, "content": bad_dialogs }),
        Some("default"),
        None,
    )
    .code(DENY)
    .stderr(contains("dialogs"));

    // The other machine files stay denied.
    for file in [".stapel/process-ledger.jsonl", ".claude/settings.json"] {
        call(
            "Write",
            json!({ "file_path": file, "content": "x" }),
            Some("default"),
            None,
        )
        .code(DENY)
        .stderr(contains("only stapel or the human writes"));
    }

    // On a case-sensitive file system a case variant is another file: today's denial, no dialog.
    let probe = root.join("CaseProbe.tmp");
    std::fs::write(&probe, "x").unwrap();
    let case_sensitive = !root.join("caseprobe.tmp").exists();
    std::fs::remove_file(&probe).unwrap();
    if case_sensitive {
        assert!(!root.join(".STAPEL/Stapel.toml").exists());
        for tool_input in [
            json!({ "file_path": ".STAPEL/Stapel.toml", "content": original.replace(old, new) }),
            json!({ "file_path": ".stapel/Stapel.toml", "content": original.replace(old, new) }),
        ] {
            call("Write", tool_input, Some("default"), None)
                .code(DENY)
                .stderr(contains("only stapel or the human writes"));
        }
    } else {
        println!("skipped: the file system is case-insensitive, a case variant is the same file");
    }

    // Nothing changed on disk.
    assert_eq!(
        std::fs::read_to_string(root.join(path)).unwrap(),
        original
    );
}

// STP-40 AC-9: `stapel answer` records a person's answer; the guard denies it for an agent.
#[test]
fn denies_stapel_answer() {
    let repo = initialized_repo();
    for command in [
        "stapel answer STP-1 F-1 patch x",
        "cd a && stapel answer STP-1 F-1 patch x",
        "STAPEL answer STP-1 F-1 patch x",
        "stapel ANSWER STP-1 F-1 patch x",
        "stapel cargo run -- answer STP-1 F-1 patch x",
        "stapel cargo run -p stapel-cli -- answer STP-1 F-1 patch x",
        "echo `stapel answer STP-1 F-1 patch x`",
    ] {
        bash(repo.path(), command).code(DENY).stderr(contains(
            "stapel answer records a person's answer; an agent asks the person in the chat and runs stapel findings triage",
        ));
    }
    bash(repo.path(), "stapel findings triage f").success();
}

// STP-87 AC-17: the seven machine files of a ticket folder are read by the guard, the dirty tree of a
// check, `stapel new` and the file of an import, each with its own rule around the one list.
#[test]
fn machine_files_of_each_reader() {
    use common::{add_to_check, commit};

    fn probe(dir: &Path, rel: &str, body: impl FnOnce()) {
        let path = dir.join(rel);
        let before = std::fs::read(&path).ok();
        // A file that is there keeps valid JSON with one more blank; a new file gets a line.
        let text = match &before {
            Some(bytes) => format!("{} ", String::from_utf8_lossy(bytes)),
            None => "x\n".to_string(),
        };
        common::write(dir, rel, &text);
        body();
        match before {
            Some(bytes) => std::fs::write(&path, bytes).unwrap(),
            None => std::fs::remove_file(&path).unwrap(),
        }
    }
    fn guard_denies(dir: &Path, rel: &str) -> bool {
        let out = write_call(dir, "Write", &dir.join(rel).display().to_string()).get_output().clone();
        out.status.code() == Some(DENY)
    }
    fn import_refused(dir: &Path, rel: &str) -> bool {
        let mut refused = false;
        probe(dir, rel, || {
            let out = stapel(dir).args(["findings", "import", rel]).output().unwrap();
            refused = String::from_utf8_lossy(&out.stderr).contains("a machine file; it cannot be imported");
        });
        refused
    }
    fn check_sees_dirty(dir: &Path, rel: &str) -> bool {
        let mut dirty = false;
        probe(dir, rel, || {
            let out = stapel(dir).args(["check", "ABC-1"]).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            dirty = text.contains("uncommitted changes outside the machine files");
        });
        dirty
    }
    fn new_sees_dirty(dir: &Path, rel: &str) -> bool {
        let mut dirty = false;
        probe(dir, rel, || {
            let out = stapel(dir).args(["new", "Probe"]).output().unwrap();
            dirty = String::from_utf8_lossy(&out.stderr).contains("commit the changes of");
        });
        dirty
    }

    let repo = common::stapel_repo();
    let dir = repo.path();
    add_to_check(dir, "");
    stapel(dir).args(["new", "First"]).assert().success();
    commit(dir, "base");

    // (path, guard denies, check sees a dirty tree, `new` sees a dirty tree, import refuses)
    let t = ".stapel/tickets/ABC-1";
    let mut rows: Vec<(String, bool, bool, bool, bool)> = Vec::new();
    for f in ["merge-request.md", "report.md", "state.json", "decisions.jsonl", "findings.jsonl", "runs.jsonl", "tokens.jsonl"] {
        rows.push((format!("{t}/{f}"), true, false, false, true));
    }
    // A folder with no `state.json`, so that the upper-case name is its own file on any file system.
    rows.push((".stapel/tickets/ABC-7/STATE.json".into(), true, true, false, true));
    rows.push((".stapel/spec-hashes.jsonl".into(), true, true, false, false));
    rows.push((".stapel/process-ledger.jsonl".into(), true, false, false, true));
    rows.push((format!("{t}/notes.json"), false, true, false, false));
    for (rel, guard, check, _, import) in &rows {
        assert_eq!(guard_denies(dir, rel), *guard, "guard: {rel}");
        assert_eq!(import_refused(dir, rel), *import, "import: {rel}");
        assert_eq!(check_sees_dirty(dir, rel), *check, "check: {rel}");
    }
    for (rel, _, _, new, _) in &rows {
        assert_eq!(new_sees_dirty(dir, rel), *new, "new: {rel}");
    }
}
