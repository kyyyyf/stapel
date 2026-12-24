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
