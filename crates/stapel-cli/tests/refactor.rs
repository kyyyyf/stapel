//! STP-83 AC-3, AC-4, AC-5: the Refactor step of a refactor ticket, judged by `stapel check` from
//! the history alone.

mod common;

use common::{repo_with_ticket, set_section, stapel};
use std::path::Path;
use tempfile::TempDir;

const FRAME: &str = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                     **Kind:** refactor\n\n**Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                     **Promise (closed list).** One item.\n\n**Size.** Small.";

const SPEC: &str = "| № | Criterion | Test |\n|---|---|---|\n\
                    | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |";

const LIB: &str = "pub fn add(a: u32, b: u32) -> u32 {\n    a + b\n}\n";

fn git(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "test-user")
        .env("GIT_AUTHOR_EMAIL", "test-user.invalid")
        .env("GIT_COMMITTER_NAME", "test-user")
        .env("GIT_COMMITTER_EMAIL", "test-user.invalid")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A refactor ticket ABC-1 with the Plan `plan`, in a one-crate cargo workspace, all committed and
/// every section confirmed.
fn refactor_repo(plan: &str) -> TempDir {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let entry = "[[sections]]\nid = \"spec\"";
    assert!(text.contains(entry), "no spec section in: {text}");
    let mut text = text.replacen(
        entry,
        &format!(
            "[[sections]]\nid = \"description\"\ntitle = \"Description\"\nowner = \"product\"\n\n{entry}"
        ),
        1,
    );
    text = text.replacen("[\"spec\", \"design\"", "[\"description\", \"spec\", \"design\"", 1);
    text.push_str("\n[process]\ndialogs = \"spec\"\n");
    text.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n");
    std::fs::write(&toml, text).unwrap();
    set_section(dir, "ABC-1", "Description", FRAME);
    set_section(dir, "ABC-1", "Spec", SPEC);
    set_section(dir, "ABC-1", "Plan", plan);
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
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
    write(dir, "crates/tiny/src/lib.rs", LIB);
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn starts() {\n    assert_eq!(tiny::add(1, 1), 2);\n}\n",
    );
    write(dir, ".gitignore", "/target\n");
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        lock.status.success(),
        "{}",
        String::from_utf8_lossy(&lock.stderr)
    );
    commit(dir, "initial");
    repo
}

/// A commit that changes the library: a refactoring with the subject `subject`.
fn refactor_commit(dir: &Path, subject: &str) {
    let lib = std::fs::read_to_string(dir.join("crates/tiny/src/lib.rs")).unwrap();
    let n = lib.lines().filter(|l| l.starts_with("//")).count();
    write(dir, "crates/tiny/src/lib.rs", &format!("{lib}// {n}\n"));
    commit(dir, subject);
}

/// A RED and a GREEN commit for `label`: a test that fails and the function it needs.
fn pair(dir: &Path, label: &str, name: &str) {
    write(
        dir,
        &format!("crates/tiny/tests/{name}.rs"),
        &format!("#[test]\nfn {name}() {{\n    assert_eq!(tiny::{name}(), 1);\n}}\n"),
    );
    commit(dir, &format!("ABC-1 {label} RED: {name} is missing"));
    let lib = std::fs::read_to_string(dir.join("crates/tiny/src/lib.rs")).unwrap();
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{lib}\npub fn {name}() -> u32 {{\n    1\n}}\n"),
    );
    commit(dir, &format!("ABC-1 {label} GREEN: {name}"));
}

/// Exit code and the text of both streams of `stapel` with `args`.
fn run(dir: &Path, args: &[&str]) -> (i32, String) {
    let out = stapel(dir)
        .args(args)
        .env("CARGO_BUILD_JOBS", "2")
        .output()
        .unwrap();
    (
        out.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

fn history(dir: &Path) -> (i32, String) {
    run(dir, &["check", "ABC-1", "--history"])
}

fn has_line(text: &str, line: &str) -> bool {
    text.lines().any(|l| l == line)
}

// AC-3
#[test]
fn step_without_red_and_green() {
    // Only Refactor steps: one commit in the first, two in the second.
    let repo = refactor_repo(
        "Route: full, auto.\n\n1. Refactor: split it (AC-1).\n2. Refactor: join it (AC-1).",
    );
    let dir = repo.path();
    refactor_commit(dir, "ABC-1 step 1 refactor: split the add function");
    refactor_commit(dir, "ABC-1 step 2 refactor: join the parts");
    refactor_commit(dir, "ABC-1 step 2 refactor: name the parts");
    let (code, text) = history(dir);
    assert_eq!(code, 0, "{text}");
    assert!(has_line(&text, "step 1: refactor"), "{text}");
    assert!(has_line(&text, "step 2: refactor"), "{text}");
    assert!(has_line(&text, "result: no history faults"), "{text}");
    assert!(!text.contains("no step commits"), "{text}");
    for level in ["steps", "head"] {
        let (code, text) = run(dir, &["check", "ABC-1", "--level", level]);
        assert_eq!(code, 0, "level {level}: {text}");
        assert!(has_line(&text, "step 1: refactor"), "level {level}: {text}");
        assert!(has_line(&text, "step 2: refactor"), "level {level}: {text}");
    }

    // A RED and GREEN step and a Refactor step in one ticket; a subject with another case is no
    // step commit.
    let repo = refactor_repo(
        "Route: full, auto.\n\n1. Add the function (AC-1).\n2. Refactor: split it (AC-1).",
    );
    let dir = repo.path();
    pair(dir, "step 1", "one");
    refactor_commit(dir, "ABC-1 step 2 refactor: split the add function");
    refactor_commit(dir, "ABC-1 step 3 Refactor: another case");
    let (code, text) = history(dir);
    assert_eq!(code, 0, "{text}");
    assert!(has_line(&text, "step 1: needs-run"), "{text}");
    assert!(has_line(&text, "step 2: refactor"), "{text}");
    assert!(!text.contains("step 3"), "{text}");
}

// AC-4
#[test]
fn only_a_marked_step() {
    let repo = refactor_repo(
        "Route: full, auto.\n\n1. Refactor: split it (AC-1).\n2. Plain step (AC-1).\n\
         3. refactor: lower case (AC-1).",
    );
    let dir = repo.path();
    refactor_commit(dir, "ABC-1 step 1 refactor: split the add function");
    refactor_commit(dir, "ABC-1 step 2 refactor: not marked");
    refactor_commit(dir, "ABC-1 step 3 refactor: lower case in the Plan");
    let (code, text) = history(dir);
    assert_eq!(code, 1, "{text}");
    assert!(has_line(&text, "step 1: refactor"), "{text}");
    for n in [2, 3] {
        let line =
            format!("step {n}: not-refactor: the Plan does not mark step {n} with Refactor:");
        assert!(has_line(&text, &line), "{text}");
    }
    assert!(has_line(&text, "result: fail"), "{text}");
    let (_, next) = run(dir, &["next"]);
    assert!(
        has_line(&next, "next: fix-history step 2 — stapel check --history ABC-1"),
        "{next}"
    );

    // A label that the Plan does not have is not marked either.
    let repo = refactor_repo("Route: full, auto.\n\n1. Refactor: split it (AC-1).");
    let dir = repo.path();
    refactor_commit(dir, "ABC-1 step 9 refactor: not in the Plan");
    let (code, text) = history(dir);
    assert_eq!(code, 1, "{text}");
    assert!(
        has_line(
            &text,
            "step 9: not-refactor: the Plan does not mark step 9 with Refactor:"
        ),
        "{text}"
    );
}

// AC-5
#[test]
fn mixed_step() {
    // A Refactor commit after a GREEN, in a marked and in an unmarked step.
    for plan in [
        "Route: full, auto.\n\n1. Refactor: split it (AC-1).",
        "Route: full, auto.\n\n1. Add the function (AC-1).",
    ] {
        let repo = refactor_repo(plan);
        let dir = repo.path();
        pair(dir, "step 1", "one");
        refactor_commit(dir, "ABC-1 step 1 refactor: split the add function");
        let (code, text) = history(dir);
        assert_eq!(code, 1, "{plan}: {text}");
        assert!(
            has_line(&text, "step 1: mixed: 1 refactor, 1 RED and 1 GREEN commits"),
            "{plan}: {text}"
        );
    }

    // A RED after two Refactor commits.
    let repo = refactor_repo("Route: full, auto.\n\n1. Refactor: split it (AC-1).");
    let dir = repo.path();
    refactor_commit(dir, "ABC-1 step 1 refactor: split the add function");
    refactor_commit(dir, "ABC-1 step 1 refactor: join the parts");
    write(
        dir,
        "crates/tiny/tests/two.rs",
        "#[test]\nfn two() {\n    assert_eq!(tiny::two(), 1);\n}\n",
    );
    commit(dir, "ABC-1 step 1 RED: two is missing");
    let (code, text) = history(dir);
    assert_eq!(code, 1, "{text}");
    assert!(
        has_line(&text, "step 1: mixed: 2 refactor, 1 RED and 0 GREEN commits"),
        "{text}"
    );
}

// AC-21
#[test]
fn ordinary_ticket_as_before() {
    // The fake cargo behind a wrapper that logs each call.
    fn wrapped_cargo(bin: &Path, log: &Path) {
        use std::os::unix::fs::PermissionsExt;
        let real = bin.join("real");
        std::fs::create_dir_all(&real).unwrap();
        common::fake_cargo(&real);
        let script = format!(
            "#!/bin/sh\necho \"$@\" >> {}\nexec {} \"$@\"\n",
            log.display(),
            real.join("cargo").display()
        );
        let path = bin.join("cargo");
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    // A ticket without a `**Kind` line: a RED and GREEN step, then a commit `step 1 refactor:`.
    let repo = common::git_repo();
    let dir = repo.path();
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
    write(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
    write(
        dir,
        "Cargo.lock",
        "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n",
    );
    write(dir, ".gitignore", "/target\n");
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    stapel(dir).args(["new", "First"]).assert().success();
    commit(dir, "initial");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn needs_two() {\n    // fake: needs pub fn two\n}\n",
    );
    commit(dir, "ABC-1 step 1 RED: two is missing");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        "pub fn one() {}\npub fn two() {}\n",
    );
    commit(dir, "ABC-1 step 1 GREEN: two");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        "pub fn one() {}\npub fn two() {}\n// tidy\n",
    );
    commit(dir, "ABC-1 step 1 refactor: tidy the library");

    let bin = tempfile::tempdir().unwrap();
    let log = bin.path().join("calls.log");
    wrapped_cargo(bin.path(), &log);
    let path = std::env::var_os("PATH").unwrap();
    let mut paths = vec![bin.path().to_path_buf()];
    paths.extend(std::env::split_paths(&path));
    let out = stapel(dir)
        .args(["check", "ABC-1"])
        .env("PATH", std::env::join_paths(paths).unwrap())
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.lines().any(|l| l.starts_with("step 1: pass: ")), "{text}");
    assert!(!text.contains("refactor"), "{text}");

    // One suite run: one `cargo test --workspace` that is no build only.
    let calls = std::fs::read_to_string(&log).unwrap();
    let suite_runs = calls
        .lines()
        .filter(|l| l.contains("--workspace") && !l.contains("--no-run"))
        .count();
    assert_eq!(suite_runs, 1, "{calls}");

    // The record has no new field.
    let record = std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/runs.jsonl")).unwrap();
    assert!(!record.contains("refactor"), "{record}");
    assert!(!record.contains("before"), "{record}");
}

fn next_line(dir: &Path) -> String {
    let (code, text) = run(dir, &["next"]);
    assert_eq!(code, 0, "{text}");
    text.lines().last().unwrap_or("").to_string()
}

// AC-6
#[test]
fn next_goes_on() {
    let plan = "Route: full, auto.\n\n1. Refactor: split it (AC-1).\n\
                2. Add the function (AC-1).\n3. Refactor: join it (AC-1).";
    let repo = refactor_repo(plan);
    let dir = repo.path();
    // The Marked step first, with no commit: a step to build.
    assert_eq!(
        next_line(dir),
        "next: build-step step 1 — stapel brief ABC-1 1"
    );
    // After its commit the step is done: the point `step` asks for a check of level steps.
    refactor_commit(dir, "ABC-1 step 1 refactor: split the add function");
    assert_eq!(
        next_line(dir),
        "next: run-check — stapel check ABC-1 --level steps"
    );
    // The check without the point goes straight to the next open step.
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(
        &toml,
        text.replace("timeout_secs = 3600", "timeout_secs = 3600\npoints = [\"close\"]"),
    )
    .unwrap();
    commit(dir, "points off");
    assert_eq!(
        next_line(dir),
        "next: build-step step 2 — stapel brief ABC-1 2"
    );
    // A RED and GREEN step in the middle, then the last Marked step.
    pair(dir, "step 2", "one");
    assert_eq!(
        next_line(dir),
        "next: build-step step 3 — stapel brief ABC-1 3"
    );
    refactor_commit(dir, "ABC-1 step 3 refactor: join the parts");
    let last = next_line(dir);
    assert!(
        !last.starts_with("next: build-step") && !last.starts_with("next: green-step"),
        "{last}"
    );
    assert!(!last.starts_with("next: fix-"), "{last}");

    // The Marked step last of a ticket that starts with a RED and GREEN step.
    let repo = refactor_repo("Route: full, auto.\n\n1. Add the function (AC-1).\n2. Refactor: join it (AC-1).");
    let dir = repo.path();
    pair(dir, "step 1", "one");
    let line = next_line(dir);
    assert!(
        line == "next: run-check — stapel check ABC-1 --level steps"
            || line == "next: build-step step 2 — stapel brief ABC-1 2",
        "{line}"
    );
}

// AC-29
#[test]
fn red_helper_stays_protected() {
    const PLAN: &str = "Route: full, auto.\n\n1. Add the function (AC-1).\n2. Refactor: tidy it (AC-1).";

    // The helper file and the golden file as the RED adds them: the helper of its test and its data.
    fn support(dir: &Path, helper: &str, golden: &str) {
        write(
            dir,
            "crates/tiny/tests/support/mod.rs",
            &format!("pub fn shared() -> u32 {{\n    {helper}\n}}\n"),
        );
        write(dir, "crates/tiny/tests/golden/out.txt", golden);
    }

    // A RED whose test uses a helper and a golden file; a Refactor commit with a Reason changes the
    // helper or the golden file before the RED (`before_red`) or after its GREEN.
    fn ticket_with(changed: &str, before_red: bool) -> (TempDir, String) {
        let repo = refactor_repo(PLAN);
        let dir = repo.path();
        let (helper, golden) = match (changed, before_red) {
            ("helper", true) => ("1 + 0", "one\n"),
            ("golden", true) => ("1", "one\nmore\n"),
            _ => ("1", "one\n"),
        };
        support(dir, helper, golden);
        if before_red {
            commit(
                dir,
                "ABC-1 step 2 refactor: move the shared part\n\nhistory: the shared part moves",
            );
        }
        write(
            dir,
            "crates/tiny/tests/one.rs",
            "mod support;\n\n#[test]\nfn one() {\n    assert_eq!(support::shared(), tiny::one());\n    \
             assert!(!include_str!(\"golden/out.txt\").is_empty());\n}\n",
        );
        commit(dir, "ABC-1 step 1 RED: one is missing");
        let lib = std::fs::read_to_string(dir.join("crates/tiny/src/lib.rs")).unwrap();
        write(
            dir,
            "crates/tiny/src/lib.rs",
            &format!("{lib}\npub fn one() -> u32 {{\n    1\n}}\n"),
        );
        commit(dir, "ABC-1 step 1 GREEN: one");
        if !before_red {
            let (helper, golden) = if changed == "helper" {
                ("1 + 0", "one\n")
            } else {
                ("1", "one\nmore\n")
            };
            support(dir, helper, golden);
            commit(
                dir,
                "ABC-1 step 2 refactor: move the shared part\n\nhistory: the shared part moves",
            );
        }
        let (_, text) = history(dir);
        (repo, text)
    }

    for what in ["helper", "golden"] {
        let (_repo, text) = ticket_with(what, false);
        assert!(
            text.lines().any(|l| l.starts_with("step 1: tests-changed")),
            "{what}: {text}"
        );
        // The Refactor commit has its Reason and still does not lift the protection.
        assert!(has_line(&text, "result: fail"), "{what}: {text}");

        // The same change before the RED is no change of the RED's tests.
        let (_repo, text) = ticket_with(what, true);
        assert!(!text.contains("tests-changed"), "{what}: {text}");
    }
}
