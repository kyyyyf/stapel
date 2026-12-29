//! STP-80 step 1: how the guard reads a shell command (comments, heredocs, `$'...'` words).

mod common;

use common::{git_repo, stapel};
use predicates::str::contains;
use serde_json::json;
use std::path::Path;

/// Exit code with which Claude Code blocks a tool call and shows stderr to the agent.
const DENY: i32 = 2;
const PUSH_TEXT: &str = "git push is not allowed for agents";
const CARGO_TEXT: &str = "cargo runs only through `stapel cargo`";
const SUBAGENT_TEXT: &str = "subagents run only these git commands";

fn initialized_repo() -> tempfile::TempDir {
    let repo = git_repo();
    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    repo
}

fn bash(dir: &Path, command: &str, agent: Option<&str>) -> assert_cmd::assert::Assert {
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
}

fn denies_push(dir: &Path, command: &str) {
    bash(dir, command, None)
        .code(DENY)
        .stderr(contains(PUSH_TEXT));
}

// AC-1
#[test]
fn comments_hide_nothing() {
    let repo = initialized_repo();
    let dir = repo.path();
    // An apostrophe or a double quote in a comment hides nothing after it.
    for command in [
        "# it's\ngit push",
        "echo hi # don't\ngit push",
        "git status # it's here\ngit push",
        "# say \"hi\ngit push",
        "echo hi # a \"quote\ngit push",
        "ls # it's; git push\ngit push",
    ] {
        denies_push(dir, command);
    }
    bash(dir, "# it's\ncargo test", None)
        .code(DENY)
        .stderr(contains(CARGO_TEXT));
    bash(dir, "echo hi # don't\ncargo test", None)
        .code(DENY)
        .stderr(contains(CARGO_TEXT));
    bash(dir, "# it's\ngit reset --hard", Some("agent-1"))
        .code(DENY)
        .stderr(contains(SUBAGENT_TEXT));
    // `a#b` and a quoted `#` are no comment.
    for command in [
        "echo a#b; git push",
        "echo '#'; git push",
        "echo \"#\"; git push",
        "echo \\# ; git push",
    ] {
        denies_push(dir, command);
    }
    // A parenthesis or a quote in a comment inside `$( ... )` hides nothing after it.
    denies_push(dir, "echo \"$(echo hi # (\n)\" && git push");
    denies_push(dir, "echo \"$(echo hi # it's\n)\"\ngit push");
    // Text in a comment runs nothing.
    bash(dir, "# git push", None).success();
    bash(dir, "echo hi # git push", None).success();
    bash(dir, "# it's\ngit status", None).success();
}

// AC-2
#[test]
fn heredoc_hides_nothing() {
    let repo = initialized_repo();
    let dir = repo.path();
    for command in [
        "cat <<EOF\nit's\nEOF\ngit push",
        "cat <<'EOF'\nit's\nEOF\ngit push",
        "cat <<\"EOF\"\nit's\nEOF\ngit push",
        "cat <<-EOF\n\tit's\n\tEOF\ngit push",
        "cat <<EOF\na \"quote\nEOF\ngit push",
        "cat <<A <<B\na's\nA\nb's\nB\ngit push",
        "cat <<EOF > notes.txt\nit's\nEOF\ngit push",
        "cat <<EOF; git push\nit's\nEOF",
    ] {
        denies_push(dir, command);
    }
    bash(dir, "cat <<EOF\nit's\nEOF\ncargo test", None)
        .code(DENY)
        .stderr(contains(CARGO_TEXT));
    bash(dir, "cat <<EOF\nit's\nEOF\ngit reset --hard", Some("agent-1"))
        .code(DENY)
        .stderr(contains(SUBAGENT_TEXT));
    // No end line: the rest is the body, and its commands are checked as today.
    denies_push(dir, "cat <<EOF\nit's\ngit push");
    // A push in the body is denied as today.
    denies_push(dir, "cat <<EOF\ngit push\nEOF");
    denies_push(dir, "cat <<'EOF'\ngit push\nEOF\necho done");
    // `<<<` is no heredoc.
    denies_push(dir, "cat <<<x; git push");
    denies_push(dir, "cat <<< \"it's\"\ngit push");
    // The end of `$( ... )` is found as Bash finds it: a parenthesis in a heredoc body, in a
    // quote, or after a backslash does not count.
    for command in [
        "git commit -m \"$(cat <<'EOF'\nsad :( face\nEOF\n)\" && git push",
        "git commit -m \"$(cat <<'EOF'\nsad :( face\nEOF\n)\"\ngit push",
        "git commit -m \"$(cat <<'EOF'\n1) it's \"a\nEOF\n)\"\ngit push",
        "git commit -m \"$(echo '(')\" && git push",
        "git commit -m \"$(echo \"(\")\" && git push",
        "git commit -m \"$(echo \\()\" && git push",
        "echo <(cat <<'EOF'\nsad :( face\nEOF\n); git push",
        "echo \"$(echo \"$(echo '(')\")\" && git push",
        // The end is not found: nothing is hidden.
        "echo \"$(echo '('\ngit push",
        // Arithmetic is no heredoc, and the push after it is seen.
        "echo $(( 1 << 2 )) && git push",
        "(( x = 1 << 2 )) && git push",
        "(( x = 1 << 2 ))\ngit push",
    ] {
        denies_push(dir, command);
    }
    // A harmless commit with such a message passes.
    bash(
        dir,
        "git commit -m \"$(cat <<'EOF'\nsad :( face\nEOF\n)\"",
        None,
    )
    .success();
    bash(dir, "git commit -m \"$(echo '(')\" && git status", None).success();
    bash(dir, "echo $(( 1 << 2 )) && git status", None).success();
    // A body with no command that runs anything.
    bash(dir, "cat <<EOF\nit's fine\nEOF\ngit status", None).success();
    bash(dir, "cat <<-EOF\n\tit's fine\n\tEOF\ngit status", None).success();
}

// AC-3
#[test]
fn ansi_quotes() {
    let repo = initialized_repo();
    let dir = repo.path();
    for command in [
        "$'git' push",
        "$'\\147it' push",
        "$'\\x67it' push",
        "$'\\x67\\x69t' push",
        "$'\\u0067it' push",
        "$'\\U00000067it' push",
        "$'g\\151t' push",
        "git $'push'",
        "git $'pu\\x73h'",
        "$\"git\" push",
        "git $\"push\"",
        "$'it\\'s'; git push",
        "echo $'it\\'s' && git push",
        "echo $'a\\\\'; git push",
    ] {
        denies_push(dir, command);
    }
    bash(dir, "$'ca\\x72go' test", None)
        .code(DENY)
        .stderr(contains(CARGO_TEXT));
    bash(dir, "$'\\143argo' test", None)
        .code(DENY)
        .stderr(contains(CARGO_TEXT));
    // A parenthesis in a `$'...'` word inside `$( ... )` does not count.
    denies_push(dir, "echo \"$(echo $'(')\" && git push");
    denies_push(dir, "echo \"$(echo $'\\')(')\" && git push");
    bash(dir, "echo \"$(echo $'(')\" && git status", None).success();
    bash(dir, "echo $'it\\'s'", None).success();
    bash(dir, "echo $\"fine\"", None).success();
}

/// The Bash tool with a permission mode and an agent.
fn shell(
    dir: &Path,
    command: &str,
    mode: Option<&str>,
    agent: Option<&str>,
) -> assert_cmd::assert::Assert {
    let mut payload = json!({
        "session_id": "test",
        "hook_event_name": "PreToolUse",
        "cwd": dir,
        "tool_name": "Bash",
        "tool_input": { "command": command },
    });
    if let Some(mode) = mode {
        payload["permission_mode"] = json!(mode);
    }
    if let Some(agent) = agent {
        payload["agent_id"] = json!(agent);
    }
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .assert()
}

/// What the Write tool answers for `path`, with the same mode and agent: a denial, as its text on
/// standard error.
fn write_reason(dir: &Path, path: &str, mode: Option<&str>, agent: Option<&str>) -> String {
    let mut payload = json!({
        "session_id": "test",
        "hook_event_name": "PreToolUse",
        "cwd": dir,
        "tool_name": "Write",
        "tool_input": { "file_path": path, "content": "x" },
    });
    if let Some(mode) = mode {
        payload["permission_mode"] = json!(mode);
    }
    if let Some(agent) = agent {
        payload["agent_id"] = json!(agent);
    }
    let out = stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(DENY), "the Write tool for {path}");
    String::from_utf8(out.stderr).unwrap().trim().to_string()
}

/// A shell command that the Write tool's answer for `path` denies: the same reason.
fn denies_as_write(dir: &Path, command: &str, path: &str) {
    let reason = write_reason(dir, path, None, None);
    assert!(!reason.is_empty());
    shell(dir, command, None, None)
        .code(DENY)
        .stderr(contains(reason));
}

// AC-4
#[test]
fn redirections_are_writes() {
    let repo = initialized_repo();
    let dir = repo.path();
    let state = ".stapel/tickets/ABC-1/state.json";
    // Each operator, with and without a space, with a number before it.
    for op in [
        ">", ">>", ">|", "&>", "&>>", "<>", ">&", "2>", "1>>", "2>|",
    ] {
        denies_as_write(dir, &format!("echo x {op} {state}"), state);
        denies_as_write(dir, &format!("echo x {op}{state}"), state);
    }
    denies_as_write(dir, &format!("echo x > {state} 2>&1"), state);
    denies_as_write(dir, &format!("2>&1 echo x > {state}"), state);
    denies_as_write(dir, &format!("echo x; echo y > {state}"), state);
    // Files that no agent writes, and code with no permit.
    denies_as_write(dir, "echo x > .claude/settings.json", ".claude/settings.json");
    denies_as_write(dir, "echo x >> .claude/settings.json", ".claude/settings.json");
    denies_as_write(dir, "cat > src/main.rs", "src/main.rs");
    // A path that starts with `/dev/` and leaves it with `..` is judged as the path it names.
    let config = dir.join(".git/config").display().to_string();
    denies_as_write(dir, &format!("echo x > /dev/..{config}"), ".git/config");
    // The way up from `/dev/fd` is the depth of its real folder: a folder on macOS, on Linux a link to
    // `/proc/<pid>/fd` (STP-84).
    let depth = std::fs::canonicalize("/dev/fd").unwrap().components().count() - 1;
    let up = "/..".repeat(depth);
    denies_as_write(dir, &format!("echo x > /dev/fd{up}{config}"), ".git/config");
    denies_as_write(dir, "echo x >| src/main.rs", "src/main.rs");
    assert!(write_reason(dir, "src/main.rs", None, None).contains("build is not allowed"));
    // A quoted path is one path, with spaces and with a line end.
    denies_as_write(dir, "echo x > 'src/a b.rs'", "src/a b.rs");
    shell(dir, "echo x > 'src/a b.rs'", None, None)
        .code(DENY)
        .stderr(contains("src/a b.rs"));
    denies_as_write(dir, "echo x > $'src/a\\nb.rs'", "src/a\nb.rs");
    denies_as_write(dir, "echo x > \"src/a b.rs\"", "src/a b.rs");
    // The same in the nested scripts that the guard reads.
    for command in [
        "sh -c 'echo x > src/main.rs'",
        "bash -lc \"echo x > src/main.rs\"",
        "eval 'echo x > src/main.rs'",
        "echo $(echo x > src/main.rs)",
        "echo \"$(echo x > src/main.rs)\"",
        "echo `echo x > src/main.rs`",
        "diff <(echo x > src/main.rs) /dev/null",
        "env sh -c 'echo x > src/main.rs'",
        "timeout 5 bash -c 'echo x > src/main.rs'",
        "bash <<EOF\necho x > src/main.rs\nEOF",
        "bash <<'EOF'\necho x > src/main.rs\nEOF",
        "sh <<-EOF\n\techo x > src/main.rs\n\tEOF",
        "env sh <<EOF\necho x > src/main.rs\nEOF",
        "sudo -u me bash <<EOF\necho x > src/main.rs\nEOF",
        "cat <<EOF | bash\necho x > src/main.rs\nEOF",
        "cat <<'EOF' | sh -s\necho x > src/main.rs\nEOF",
        "bash <<EOF\necho it's\necho x > src/main.rs\nEOF",
    ] {
        denies_as_write(dir, command, "src/main.rs");
    }
    denies_as_write(
        dir,
        &format!("bash <<EOF\necho x > {state}\nEOF"),
        state,
    );
    // The body of another program is text, and it writes nothing.
    shell(dir, "cat <<EOF\necho x > src/main.rs\nEOF", None, None).success();
    shell(dir, "cat <<EOF > docs/n.md\necho x > src/main.rs\nEOF", None, None).success();
    shell(dir, "tee docs/n.md <<EOF\necho x > src/main.rs\nEOF", None, None).success();
    // A command that writes under `docs/` and then code is denied for the code.
    denies_as_write(dir, "echo x > docs/a.md && echo y > src/main.rs", "src/main.rs");

    // A ticket whose steps a Stop holds: the write is denied as the Write tool denies it.
    let main_repo = common::stapel_repo();
    let main = main_repo.path();
    common::git_in(main, &["config", "user.email", "test-user.invalid"]);
    common::git_in(main, &["add", "-A"]);
    common::git_in(main, &["commit", "-q", "-m", "base"]);
    stapel(main).args(["new", "First"]).assert().success();
    let b = main.join(".claude/worktrees/ABC-1");
    let b = b.as_path();
    let stop = main.join(".git/stapel/stops/ABC-1/ABC-0-code.json");
    std::fs::create_dir_all(stop.parent().unwrap()).unwrap();
    std::fs::write(
        &stop,
        json!({"kind": "code", "files": [], "at": "2026-01-01T10:00:00Z"}).to_string(),
    )
    .unwrap();
    let held = write_reason(b, "crates/x.rs", None, None);
    assert!(held.contains("ABC-1 waits for ABC-0"), "{held}");
    shell(b, "echo x > crates/x.rs", None, None)
        .code(DENY)
        .stderr(contains(held.clone()));
    shell(b, "sh -c 'echo x > crates/x.rs'", None, None)
        .code(DENY)
        .stderr(contains(held));
    shell(b, "echo x > docs/note.md", None, None).success();
    // A file of another checkout of the repository is outside the worktree.
    let elsewhere = main.join("crates/x.rs").display().to_string();
    let outside = write_reason(b, &elsewhere, None, None);
    assert!(outside.contains("is outside the worktree of ABC-1"), "{outside}");
    shell(b, &format!("echo x > {elsewhere}"), None, None)
        .code(DENY)
        .stderr(contains(outside));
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

// AC-5
#[test]
fn asked_paths_need_the_edit_tool() {
    let repo = repo_with_guards();
    let dir = repo.path();
    let before = std::fs::read_to_string(dir.join(".stapel/stapel.toml")).unwrap();
    // The main agent, in each mode with a dialog: the text of the Edit tool, whatever the content.
    for mode in ["default", "acceptEdits", "auto", "plan"] {
        for (command, path) in [
            ("echo x > .stapel/stapel.toml", ".stapel/stapel.toml"),
            (": > .stapel/stapel.toml", ".stapel/stapel.toml"),
            ("echo '[' >> .stapel/stapel.toml", ".stapel/stapel.toml"),
            ("echo x >| .stapel/stapel.toml", ".stapel/stapel.toml"),
            ("echo x > ./docs/../.stapel/stapel.toml", ".stapel/stapel.toml"),
            ("sh -c 'echo x > .stapel/stapel.toml'", ".stapel/stapel.toml"),
            ("echo x > checks/new.sh", "checks/new.sh"),
            ("echo x >> checks/base.txt", "checks/base.txt"),
            ("cat > ./checks/sub/new.sh", "checks/sub/new.sh"),
        ] {
            shell(dir, command, Some(mode), None)
                .code(DENY)
                .stderr(contains(format!(
                    "a shell command writes {path}; use the Edit tool, which asks the person"
                )));
        }
    }
    // A subagent and a mode without dialogs get the reason of the Write tool.
    for (mode, agent) in [
        (Some("default"), Some("agent-1")),
        (Some("auto"), Some("agent-1")),
        (Some("bypassPermissions"), None),
        (Some("dontAsk"), None),
        (None, None),
    ] {
        for (command, path) in [
            ("echo x > .stapel/stapel.toml", ".stapel/stapel.toml"),
            (": > .stapel/stapel.toml", ".stapel/stapel.toml"),
            ("echo x > checks/new.sh", "checks/new.sh"),
        ] {
            let reason = write_reason(dir, path, mode, agent);
            assert!(!reason.contains("use the Edit tool"), "{reason}");
            shell(dir, command, mode, agent)
                .code(DENY)
                .stderr(contains(reason));
        }
    }
    // Files that are no asked paths keep their own reasons.
    shell(dir, "echo x > .stapel/tickets/ABC-1/ticket.md", Some("default"), None).success();
    shell(dir, "echo x > docs/a.md", Some("default"), None).success();
    shell(dir, "echo x > .stapel/tickets/ABC-1/state.json", Some("default"), None)
        .code(DENY)
        .stderr(contains("only stapel or the human writes"));
    // The command writes nothing here.
    assert_eq!(
        std::fs::read_to_string(dir.join(".stapel/stapel.toml")).unwrap(),
        before
    );
    assert_eq!(std::fs::read_to_string(dir.join("checks/base.txt")).unwrap(), "a\n");
}

// AC-6
#[test]
fn cd_moves_the_paths() {
    let repo = initialized_repo();
    let dir = repo.path();
    let state = ".stapel/tickets/ABC-1/state.json";
    // A relative path is judged from the folder of `cd`.
    for command in [
        "cd .stapel/tickets/ABC-1 && echo x > state.json",
        "cd .stapel/tickets/ABC-1; echo x > state.json",
        "cd .stapel/tickets/ABC-1\necho x > state.json",
        "cd .stapel && cd tickets/ABC-1 && echo x > state.json",
        "cd .stapel; cd tickets; cd ABC-1; echo x > state.json",
        "cd docs && cd ../.stapel/tickets/ABC-1 && echo x > state.json",
        "cd -- .stapel/tickets/ABC-1 && echo x > state.json",
        "cd -P .stapel/tickets/ABC-1 && echo x > state.json",
        "cd '.stapel/tickets/ABC-1' && echo x > state.json",
        "cd .stapel/tickets/ABC-1 && sh -c 'echo x > state.json'",
        "cd .stapel/tickets/ABC-1 && echo $(echo x > state.json)",
    ] {
        denies_as_write(dir, command, state);
    }
    denies_as_write(dir, "cd docs && echo x > ../src/a.rs", "src/a.rs");
    denies_as_write(dir, "cd docs && cd .. && echo x > a.rs", "a.rs");
    denies_as_write(
        dir,
        &format!("cd docs && echo x > {}", dir.join("src/a.rs").display()),
        "src/a.rs",
    );
    // Without the folder, the same file name is another file.
    shell(dir, "cd docs && echo x > a.md", None, None).success();
    shell(dir, "cd docs && cd sub && echo x > a.md", None, None).success();
    shell(dir, "cd .stapel && echo x > notes.md", None, None).success();
    // A folder outside the repository: its files are no files of the repository.
    shell(dir, "cd /tmp && echo x > src/main.rs", None, None).success();
    // A folder that is an Open path: a relative path is not judged; an absolute one is.
    for command in [
        "cd \"$D\" && echo x > src/main.rs",
        "cd $D && echo x > src/main.rs",
        "cd ~/w && echo x > src/main.rs",
        "cd ~ && echo x > src/main.rs",
        "cd - && echo x > src/main.rs",
        "cd && echo x > src/main.rs",
        "cd $(mktemp -d) && echo x > src/main.rs",
        "cd /tmp/*/x && echo x > src/main.rs",
        "cd d? && echo x > src/main.rs",
        "cd \"$D\" && echo x > .stapel/tickets/ABC-1/state.json",
    ] {
        shell(dir, command, None, None).success();
    }
    denies_as_write(
        dir,
        &format!("cd \"$D\" && echo x > {}", dir.join(state).display()),
        state,
    );
    // A group ends the folder with its closing parenthesis.
    shell(dir, "(cd docs && echo x > b.md)", None, None).success();
    shell(dir, "cd docs; (echo x > a.md)", None, None).success();
    shell(dir, "(cd docs; (cd sub; echo x > a.md); echo y > b.md)", None, None).success();
    for command in [
        "(cd docs && echo x > b.md); echo x > a.md",
        "(cd docs); echo x > a.md",
        "(cd docs; (cd sub); echo x > b.md); echo x > a.md",
        "(cd docs)\necho x > a.md",
    ] {
        denies_as_write(dir, command, "a.md");
    }
    denies_as_write(
        dir,
        "(cd docs; (cd sub); echo x > ../a.rs)",
        "a.rs",
    );
}

// AC-7
#[test]
fn allowed_shell_writes() {
    let repo = initialized_repo();
    let dir = repo.path();
    // Folders that are always writable, and a file of the ticket.
    for command in [
        "echo x > docs/a.md",
        "echo x >> docs/deep/a.md",
        "echo x > ./docs/../docs/a.md",
        "echo x > .stapel/tickets/ABC-1/ticket.md",
        "echo x > .stapel/notes.md",
        "cd docs && echo x > a.md",
        "sh -c 'echo x > docs/a.md'",
        "bash <<EOF\necho x > docs/a.md\nEOF",
    ] {
        shell(dir, command, None, None).success();
    }
    // Files that are no files of the repository.
    let elsewhere = common::bare_dir();
    let outside = elsewhere.path().join("x.rs").display().to_string();
    for command in [
        "echo x > /dev/null".to_string(),
        "echo x 2> /dev/null".to_string(),
        "echo x &> /dev/null".to_string(),
        "echo x > /dev/stderr".to_string(),
        "cat /dev/null > /dev/stdout".to_string(),
        "echo x > /dev/fd/3".to_string(),
        "echo x > /dev/./null".to_string(),
        // The arguments of a wrapper are no scripts, whatever their text.
        "timeout 5 grep \"a -> .git/config\" x".to_string(),
        "ssh host \"echo x > .git/config\"".to_string(),
        "env X=1 echo \"a > .git/config\"".to_string(),
        "nice -n 5 echo 'x > src/main.rs'".to_string(),
        format!("echo x > {outside}"),
        format!("echo x >> '{outside}'"),
        format!("cd {} && echo x > x.rs", elsewhere.path().display()),
    ] {
        shell(dir, &command, None, None).success();
    }
    // Redirections that move a descriptor or read.
    for command in [
        "ls 2>&1",
        "echo x >&2",
        "echo x 1>&2",
        "echo x >&-",
        "echo x 2>&1 | cat",
        "cat < src/main.rs",
        "cat <<< x",
        "sort < src/in.txt > /dev/null",
        "diff <(ls) <(ls)",
        "echo x > ''",
    ] {
        shell(dir, command, None, None).success();
    }
    // A path that the shell fills in at run time is not judged.
    for command in [
        "echo x > $F",
        "echo x > \"$F\"",
        "echo x > ${F}.rs",
        "echo x > *.rs",
        "echo x > src/*.rs",
        "echo x > src/?.rs",
        "echo x > src/[ab].rs",
        "echo x > {a,b}.rs",
        "echo x > ~/x",
        "echo x > ~",
        "echo x > $(mktemp)",
        "echo x > `mktemp`",
        "echo x > \"$HOME/x\"",
    ] {
        shell(dir, command, None, None).success();
    }
    // Signs of a comparison and an arrow in a text are no redirections.
    for command in [
        "[[ a > b ]]",
        "[[ a < b ]] && echo yes",
        "[[ -f x && a > b ]]",
        "if [[ a > b ]]; then echo yes; fi",
        "(( a > 3 ))",
        "(( a < 3 || b > 4 ))",
        "if (( a > 3 )); then echo yes; fi",
        "echo $(( 3 > 2 ))",
        "echo \"a > b\"",
        "echo 'src/main.rs > src/lib.rs'",
        "echo a \\> src/main.rs",
        "echo $'a > src/main.rs'",
        "cat <<EOF\na -> b\nEOF",
        "cat <<EOF\nx > src/main.rs\nEOF",
        "git commit -m \"$(cat <<'EOF'\nmove a -> b\nEOF\n)\"",
    ] {
        shell(dir, command, None, None).success();
    }
    // A code write with the permit of a ticket.
    let state = dir.join(".stapel/tickets/ABC-3");
    std::fs::create_dir_all(&state).unwrap();
    std::fs::write(
        state.join("state.json"),
        r#"{"key": "ABC-3", "build": {"allowed": true}}"#,
    )
    .unwrap();
    for command in [
        "echo x > src/main.rs",
        "cat >> src/lib.rs <<EOF\nx\nEOF",
        "sh -c 'echo x > src/main.rs'",
        "cd crates && echo x > a.rs",
    ] {
        shell(dir, command, None, None).success();
    }
    // No stapel repository: nothing is judged.
    let plain = git_repo();
    shell(plain.path(), "echo x > src/main.rs", None, None).success();
    shell(plain.path(), "echo x > .claude/settings.json", None, None).success();
    shell(elsewhere.path(), "echo x > state.json", None, None).success();
}
