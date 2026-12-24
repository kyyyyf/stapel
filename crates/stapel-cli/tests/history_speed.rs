//! STP-81 3b-8a: the `git` processes of the History judgment do not grow with the files of the commits.

mod common;

use common::stapel;
use std::path::Path;
use tempfile::TempDir;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Commits everything with `message`.
fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

/// A stapel repository with a one-crate cargo workspace and the ticket ABC-1 whose base is the
/// first commit; no check record stands.
fn speed_repo() -> TempDir {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Description", "### Frame\n\nThe problem.");
    common::set_section(
        dir,
        "ABC-1",
        "Spec",
        "| № | Criterion | Test |\n|---|---|---|\n\
         | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |",
    );
    common::set_section(
        dir,
        "ABC-1",
        "Plan",
        "Route: full, auto.\n\n1. One (AC-1).\n2. Two (AC-1).",
    );
    common::confirm_sections(dir, "ABC-1");
    write(
        dir,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n",
    );
    write(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "crates/tiny/src/lib.rs", "// base\n");
    write(dir, ".gitignore", "/target\n");
    commit(dir, "initial");
    let base = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let mut state = common::state_json(dir, "ABC-1");
    state["base"] = serde_json::json!(base);
    write(
        dir,
        ".stapel/tickets/ABC-1/state.json",
        &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
    );
    commit(dir, "ABC-1: base");
    repo
}

/// The steps 1 and 2, each a RED of `files` test files and a GREEN of `files` code files, and a
/// commit with no step that changes `files` files.
fn add_history(dir: &Path, files: usize) {
    for step in 1..=2 {
        for n in 1..=files {
            write(
                dir,
                &format!("crates/tiny/tests/s{step}f{n}.rs"),
                &format!("#[test]\nfn s{step}f{n}() {{\n    assert_eq!(tiny::s{step}f{n}(), 1);\n}}\n"),
            );
        }
        commit(dir, &format!("ABC-1 step {step} RED: tests"));
        let mut lib = std::fs::read_to_string(dir.join("crates/tiny/src/lib.rs")).unwrap();
        for n in 1..=files {
            lib.push_str(&format!("pub fn s{step}f{n}() -> u32 {{\n    1\n}}\n"));
        }
        write(dir, "crates/tiny/src/lib.rs", &lib);
        commit(dir, &format!("ABC-1 step {step} GREEN: code"));
    }
    for n in 1..=files {
        write(dir, &format!("docs/loose{n}.md"), "loose\n");
    }
    commit(dir, "ABC-1: loose notes");
}

/// The number of `git` processes that `args` start in `dir`, counted from `GIT_TRACE`.
fn git_processes(dir: &Path, args: &[&str], stdin: &str) -> usize {
    let outside = tempfile::tempdir().unwrap();
    let trace = outside.path().join("git-trace.txt");
    let out = stapel(dir)
        .args(args)
        .env("GIT_TRACE", &trace)
        .write_stdin(stdin.to_string())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{args:?} ended with {:?}: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::read_to_string(&trace)
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains("trace: built-in:") || l.contains("trace: exec:"))
        .count()
}

/// The exit code of `stapel <args>` in `dir`, its standard output and the number of `git`
/// processes it starts, counted from `GIT_TRACE`.
fn traced_run(dir: &Path, args: &[&str]) -> (Option<i32>, String, usize) {
    let outside = tempfile::tempdir().unwrap();
    let trace = outside.path().join("git-trace.txt");
    let out = stapel(dir).args(args).env("GIT_TRACE", &trace).output().unwrap();
    let count = std::fs::read_to_string(&trace)
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains("trace: built-in:") || l.contains("trace: exec:"))
        .count();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        count,
    )
}

/// `steps` steps, each a RED of one test file and a GREEN of one code function.
fn add_steps(dir: &Path, steps: usize) {
    for step in 1..=steps {
        write(
            dir,
            &format!("crates/tiny/tests/s{step}.rs"),
            &format!("#[test]\nfn s{step}() {{\n    assert_eq!(tiny::s{step}(), 1);\n}}\n"),
        );
        commit(dir, &format!("ABC-1 step {step} RED: tests"));
        let mut lib = std::fs::read_to_string(dir.join("crates/tiny/src/lib.rs")).unwrap();
        lib.push_str(&format!("pub fn s{step}() -> u32 {{\n    1\n}}\n"));
        write(dir, "crates/tiny/src/lib.rs", &lib);
        commit(dir, &format!("ABC-1 step {step} GREEN: code"));
    }
}

/// Merges a branch of `files` new files, made at the current commit, back into the current branch.
fn merge_base_branch(dir: &Path, files: usize) {
    let branch = git(dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    let fork = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    git(dir, &["switch", "-q", "-c", "side-base", &fork]);
    for n in 1..=files {
        write(dir, &format!("docs/from-base{n}.md"), "from the base branch\n");
    }
    commit(dir, "the base branch moves on");
    git(dir, &["switch", "-q", &branch]);
    write(dir, "docs/own.md", "own\n");
    commit(dir, "ABC-1: own notes");
    git(dir, &["merge", "-q", "--no-ff", "-m", "Merge the base branch", "side-base"]);
}

// AC-2
#[test]
fn commits_start_few() {
    let judge = |dir: &Path| {
        let (code, out, count) = traced_run(dir, &["check", "ABC-1", "--history"]);
        assert_eq!(code, Some(0), "check --history: {out}");
        assert!(out.contains("result: no history faults"), "check --history: {out}");
        count
    };
    let steps = |n: usize| {
        let repo = speed_repo();
        add_steps(repo.path(), n);
        judge(repo.path())
    };
    // Four more steps are eight more commits: at most 2 processes for each.
    let (two, six) = (steps(2), steps(6));
    assert!(two > 0, "no git calls traced");
    assert!(six <= two + 8 * 2, "2 steps: {two} processes, 6 steps: {six}");
    // A merge of the base branch costs at most 8 processes, whatever its files.
    let merged = |files: usize| {
        let repo = speed_repo();
        add_steps(repo.path(), 2);
        merge_base_branch(repo.path(), files);
        judge(repo.path())
    };
    let plain = {
        let repo = speed_repo();
        add_steps(repo.path(), 2);
        write(repo.path(), "docs/own.md", "own\n");
        commit(repo.path(), "ABC-1: own notes");
        judge(repo.path())
    };
    let (one, eight) = (merged(1), merged(8));
    assert!(
        one <= plain + 8 && eight <= plain + 8,
        "no merge: {plain} processes, merge of 1 file: {one}, merge of 8 files: {eight}"
    );
}

// AC-1
#[test]
fn files_start_no_git() {
    let payload = |dir: &Path| {
        serde_json::json!({
            "hook_event_name": "PostToolUse",
            "tool_name": "Bash",
            "tool_input": {"command": "git commit -m x"},
            "cwd": dir,
        })
        .to_string()
    };
    let runs: [(&str, &[&str], bool); 4] = [
        ("check --history", &["check", "ABC-1", "--history"], false),
        ("next", &["next", "ABC-1"], false),
        ("post-tool-use", &["hook", "post-tool-use"], true),
        ("session-start", &["hook", "session-start"], false),
    ];
    let mut counts = Vec::new();
    for (label, args, with_payload) in runs {
        let count = |files: usize| {
            let repo = speed_repo();
            let dir = repo.path();
            add_history(dir, files);
            let stdin = if with_payload { payload(dir) } else { String::new() };
            git_processes(dir, args, &stdin)
        };
        counts.push((label, count(1), count(8)));
    }
    let silent: Vec<&str> = counts.iter().filter(|c| c.1 == 0).map(|c| c.0).collect();
    assert!(silent.is_empty(), "no git calls traced: {silent:?}");
    let grown: Vec<String> = counts
        .iter()
        .filter(|c| c.1 != c.2)
        .map(|c| format!("{}: {} and {}", c.0, c.1, c.2))
        .collect();
    assert!(
        grown.is_empty(),
        "git processes grow with the files: {grown:?}; all runs: {counts:?}"
    );
}
