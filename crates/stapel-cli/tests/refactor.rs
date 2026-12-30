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

// AC-3
#[test]
fn lettered_step_is_marked() {
    let repo = refactor_repo(
        "Route: full, auto.\n\n4. Plain step (AC-1).\n4a. Refactor: split it (AC-1).\n\
         4b. Plain repair (AC-1).",
    );
    let dir = repo.path();
    refactor_commit(dir, "ABC-1 step 4a refactor: split the add function");
    refactor_commit(dir, "ABC-1 step 4b refactor: not marked");
    refactor_commit(dir, "ABC-1 step 4 refactor: the mark of 4a does not count");
    let (code, text) = history(dir);
    assert_eq!(code, 1, "{text}");
    assert!(has_line(&text, "step 4a: refactor"), "{text}");
    for n in ["4b", "4"] {
        let line =
            format!("step {n}: not-refactor: the Plan does not mark step {n} with Refactor:");
        assert!(has_line(&text, &line), "{text}");
    }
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

const SECOND: &str = "#[test]\nfn one_a() {\n    assert_eq!(1, 1);\n}\n\n\
                      #[test]\nfn one_b() {\n    assert_eq!(2, 2);\n}\n";

const INLINE: &str = "\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn inner() {\n        \
                      assert_eq!(super::add(1, 1), 2);\n    }\n}\n";

/// A file of 21 tests `t00` to `t20`; the first `changed` of them have another text.
fn many(changed: usize) -> String {
    (0..21)
        .map(|i| {
            let expr = if i < changed { "1 + 0" } else { "1" };
            format!("#[test]\nfn t{i:02}() {{\n    assert_eq!({expr}, 1);\n}}\n\n")
        })
        .collect()
}

/// A refactor ticket whose Range already holds a Refactor commit that adds the tests and the test
/// support that the cases change. Adding a file changes no old test.
fn old_tests_repo() -> TempDir {
    let repo = refactor_repo(
        "Route: full, auto.\n\n1. Refactor: tidy it (AC-1).\n2. Change the old test (AC-1).",
    );
    let dir = repo.path();
    write(dir, "crates/tiny/tests/second.rs", SECOND);
    write(dir, "crates/tiny/tests/many.rs", &many(0));
    write(dir, "crates/tiny/tests/support/mod.rs", "pub fn shared() -> u32 {\n    1\n}\n");
    write(dir, "crates/tiny/tests/golden/out.txt", "one\n");
    let lib = std::fs::read_to_string(dir.join("crates/tiny/src/lib.rs")).unwrap();
    write(dir, "crates/tiny/src/lib.rs", &format!("{lib}{INLINE}"));
    commit(dir, "ABC-1 step 1 refactor: add tests and support");
    repo
}

fn head_sha(dir: &Path) -> String {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--short=7", "HEAD"])
        .current_dir(dir)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// The lines under the line `header`: the entries, each with two blanks in front.
fn entries<'a>(text: &'a str, header: &str) -> Vec<&'a str> {
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == header)
        .unwrap_or_else(|| panic!("no line {header:?} in: {text}"));
    lines[at + 1..]
        .iter()
        .copied()
        .take_while(|l| l.starts_with("  "))
        .collect()
}

// AC-7
#[test]
fn changed_old_test_needs_a_reason() {
    const SECOND_PATH: &str = "crates/tiny/tests/second.rs";
    let both = format!("{SECOND_PATH}::one_a, {SECOND_PATH}::one_b");
    let one_a = format!("{SECOND_PATH}::one_a");
    let one_b = format!("{SECOND_PATH}::one_b");
    let reasonless = "ABC-1 step 1 refactor: tidy the tests";
    let changed = |dir: &Path| {
        write(
            dir,
            SECOND_PATH,
            &SECOND.replacen("assert_eq!(1, 1)", "assert_eq!(1 + 0, 1)", 1),
        )
    };

    // (what, commit message, change, the names of the line, whether the names are exact)
    type Case<'a> = (&'a str, &'a str, &'a dyn Fn(&Path), &'a str, bool);
    let cases: Vec<Case> = vec![
        ("a changed test", reasonless, &changed, &one_a, true),
        (
            "a removed test",
            reasonless,
            &|dir| write(dir, SECOND_PATH, SECOND.split_once("\n#[test]\nfn one_b").unwrap().0),
            &one_b,
            true,
        ),
        (
            "a removed file",
            reasonless,
            &|dir| std::fs::remove_file(dir.join(SECOND_PATH)).unwrap(),
            &both,
            true,
        ),
        (
            "ignore added",
            reasonless,
            &|dir| write(dir, SECOND_PATH, &SECOND.replacen("fn one_a", "#[ignore]\nfn one_a", 1)),
            &one_a,
            true,
        ),
        (
            "a test in an inline module of src",
            reasonless,
            &|dir| {
                let lib = std::fs::read_to_string(dir.join("crates/tiny/src/lib.rs")).unwrap();
                write(dir, "crates/tiny/src/lib.rs", &lib.replacen("add(1, 1), 2", "add(2, 0), 2", 1));
            },
            "crates/tiny/src/lib.rs::",
            false,
        ),
        (
            "a helper",
            reasonless,
            &|dir| write(dir, "crates/tiny/tests/support/mod.rs", "pub fn shared() -> u32 {\n    2\n}\n"),
            "crates/tiny/tests/support/mod.rs",
            true,
        ),
        (
            "a golden file",
            reasonless,
            &|dir| write(dir, "crates/tiny/tests/golden/out.txt", "two\n"),
            "crates/tiny/tests/golden/out.txt",
            true,
        ),
        (
            "a changed file mode",
            reasonless,
            &|dir| {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(
                    dir.join("crates/tiny/tests/golden/out.txt"),
                    std::fs::Permissions::from_mode(0o755),
                )
                .unwrap();
            },
            "crates/tiny/tests/golden/out.txt",
            true,
        ),
        (
            "an empty history line",
            "ABC-1 step 1 refactor: tidy the tests\n\nhistory:",
            &changed,
            &one_a,
            true,
        ),
        (
            "a history line with another case",
            "ABC-1 step 1 refactor: tidy the tests\n\nHistory: the answer moves",
            &changed,
            &one_a,
            true,
        ),
        (
            "a step with another word",
            "ABC-1 step 1 cleanup: tidy the tests",
            &changed,
            &one_a,
            true,
        ),
        ("a commit with no step", "tidy the tests", &changed, &one_a, true),
    ];

    for (what, message, change, names, exact) in cases {
        let repo = old_tests_repo();
        let dir = repo.path();
        // The setup commit alone changes no old test.
        let (_, text) = history(dir);
        assert!(has_line(&text, "old tests: unchanged"), "{what}: {text}");

        change(dir);
        commit(dir, message);
        let sha = head_sha(dir);
        let (code, text) = history(dir);
        assert_eq!(code, 1, "{what}: {text}");
        let line = text
            .lines()
            .find(|l| l.starts_with("old tests: fail: "))
            .unwrap_or_else(|| panic!("{what}: no failing line in: {text}"));
        let middle = line
            .strip_prefix(&format!("old tests: fail: {sha} changes "))
            .and_then(|rest| rest.strip_suffix("; add a line history: <reason>"))
            .unwrap_or_else(|| panic!("{what}: wrong line {line:?}, commit {sha}"));
        if exact {
            assert_eq!(middle, names, "{what}: {text}");
        } else {
            assert!(middle.contains(names) && middle.contains("inner"), "{what}: {text}");
        }
        assert!(has_line(&text, "result: fail"), "{what}: {text}");
    }

    // The other check command says the same, and `next` names the fix.
    let repo = old_tests_repo();
    let dir = repo.path();
    changed(dir);
    commit(dir, reasonless);
    let sha = head_sha(dir);
    let (code, text) = run(dir, &["check", "ABC-1", "--level", "steps"]);
    assert_eq!(code, 1, "{text}");
    let want = format!("old tests: fail: {sha} changes {one_a}; add a line history: <reason>");
    assert!(has_line(&text, &want), "{text}");
    assert_eq!(
        next_line(dir),
        "next: fix-history step 1 — stapel check --history ABC-1"
    );

    // A commit that adds a Reason lifts the failure for itself, not for the commit before.
    write(dir, SECOND_PATH, &SECOND.replacen("assert_eq!(1, 1)", "assert_eq!(3 - 2, 1)", 1));
    commit(dir, "ABC-1 step 1 refactor: again\n\nhistory: the sum is written another way");
    let (code, text) = history(dir);
    assert_eq!(code, 1, "{text}");
    assert!(has_line(&text, &want), "{text}");
}

// AC-8
#[test]
fn reasons_are_listed() {
    const SECOND_PATH: &str = "crates/tiny/tests/second.rs";
    let change = |dir: &Path, to: &str| {
        write(dir, SECOND_PATH, &SECOND.replacen("assert_eq!(1, 1)", to, 1));
    };

    // None: both check commands.
    let repo = old_tests_repo();
    let dir = repo.path();
    let (code, text) = history(dir);
    assert_eq!(code, 0, "{text}");
    assert!(has_line(&text, "old tests: unchanged"), "{text}");
    assert!(!text.contains("old tests: fail"), "{text}");
    let (code, text) = run(dir, &["check", "ABC-1", "--level", "steps"]);
    assert_eq!(code, 0, "{text}");
    assert!(has_line(&text, "old tests: unchanged"), "{text}");

    // One changed test with a Reason.
    change(dir, "assert_eq!(1 + 0, 1)");
    commit(dir, "ABC-1 step 1 refactor: tidy\n\nhistory: the sum is written another way");
    let sha = head_sha(dir);
    let line = format!("  {SECOND_PATH}::one_a by {sha}: the sum is written another way");
    for (code, text) in [history(dir), run(dir, &["check", "ABC-1", "--level", "steps"])] {
        assert_eq!(code, 0, "{text}");
        assert_eq!(entries(&text, "old tests: 1 changed"), vec![line.as_str()], "{text}");
    }

    // A second commit that changes the same test: two entries, oldest first.
    change(dir, "assert_eq!(0 + 1, 1)");
    commit(dir, "ABC-1 step 1 refactor: tidy again\n\nhistory: the order of the sum");
    let second = head_sha(dir);
    let (code, text) = history(dir);
    assert_eq!(code, 0, "{text}");
    assert_eq!(
        entries(&text, "old tests: 2 changed"),
        vec![
            line.as_str(),
            format!("  {SECOND_PATH}::one_a by {second}: the order of the sum").as_str()
        ],
        "{text}"
    );

    // A removed support file is listed by its path alone; the reason of `spec change:`.
    let repo = old_tests_repo();
    let dir = repo.path();
    std::fs::remove_file(dir.join("crates/tiny/tests/support/mod.rs")).unwrap();
    commit(dir, "ABC-1 step 1 refactor: drop it\n\nspec change: AC-1 is worded anew");
    let sha = head_sha(dir);
    let (code, text) = history(dir);
    assert_eq!(code, 0, "{text}");
    assert_eq!(
        entries(&text, "old tests: 1 changed"),
        vec![format!("  crates/tiny/tests/support/mod.rs by {sha}: spec change").as_str()],
        "{text}"
    );

    // A RED that changes an old test has the Reason RED.
    let repo = old_tests_repo();
    let dir = repo.path();
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn starts() {\n    assert_eq!(tiny::add(1, 1), 3);\n}\n",
    );
    commit(dir, "ABC-1 step 2 RED: the sum is three");
    let sha = head_sha(dir);
    let (_, text) = history(dir);
    assert_eq!(
        entries(&text, "old tests: 1 changed"),
        vec![format!("  crates/tiny/tests/basic.rs::starts by {sha}: RED").as_str()],
        "{text}"
    );
    assert!(!text.contains("old tests: fail"), "{text}");

    // 20 and 21 changed tests of one commit: the 21st test is named by a count.
    for count in [20, 21] {
        let repo = old_tests_repo();
        let dir = repo.path();
        write(dir, "crates/tiny/tests/many.rs", &many(count));
        commit(dir, "ABC-1 step 1 refactor: tidy\n\nhistory: tidy");
        let sha = head_sha(dir);
        let (code, text) = history(dir);
        assert_eq!(code, 0, "{count}: {text}");
        let shown = entries(&text, &format!("old tests: {count} changed"));
        let mut want: Vec<String> = (0..count.min(20))
            .map(|i| format!("  crates/tiny/tests/many.rs::t{i:02} by {sha}: tidy"))
            .collect();
        if count > 20 {
            want.push("  and 1 more".to_string());
        }
        assert_eq!(shown, want, "{count}: {text}");
    }
}

// AC-9
#[test]
fn moved_test_is_unchanged() {
    const SECOND_PATH: &str = "crates/tiny/tests/second.rs";
    const ONE_B: &str = "#[test]\nfn one_b() {\n    assert_eq!(2, 2);\n}\n";
    const LIB_PATH: &str ="crates/tiny/src/lib.rs";
    fn without_b() -> String {
        SECOND.split_once("\n#[test]\nfn one_b").unwrap().0.to_string()
    }

    // (what, the change, the names of the failing line; `None` when no old test changes)
    type Case<'a> = (&'a str, &'a dyn Fn(&Path), Option<&'a str>);
    let cases: Vec<Case> = vec![
        (
            "a test moved to another file",
            &|dir| {
                write(dir, SECOND_PATH, &without_b());
                write(dir, "crates/tiny/tests/moved.rs", ONE_B);
            },
            None,
        ),
        (
            "a test moved into an inline module",
            &|dir| {
                write(dir, SECOND_PATH, &without_b());
                let lib = std::fs::read_to_string(dir.join(LIB_PATH)).unwrap();
                let lib = lib.strip_suffix("}\n").unwrap();
                write(
                    dir,
                    LIB_PATH,
                    &format!("{lib}\n    #[test]\n    fn one_b() {{\n        assert_eq!(2, 2);\n    }}\n}}\n"),
                );
            },
            None,
        ),
        (
            "a test moved to another crate",
            &|dir| {
                write(dir, SECOND_PATH, &without_b());
                write(dir, "crates/other/tests/moved.rs", ONE_B);
            },
            None,
        ),
        (
            "a renamed test file",
            &|dir| {
                std::fs::remove_file(dir.join(SECOND_PATH)).unwrap();
                write(dir, "crates/tiny/tests/third.rs", SECOND);
            },
            None,
        ),
        (
            "a renamed golden file",
            &|dir| {
                std::fs::remove_file(dir.join("crates/tiny/tests/golden/out.txt")).unwrap();
                write(dir, "crates/tiny/tests/golden/renamed.txt", "one\n");
            },
            None,
        ),
        (
            "comments and blanks only",
            &|dir| {
                write(
                    dir,
                    SECOND_PATH,
                    &format!(
                        "// A note.\n{}",
                        SECOND.replacen("    assert_eq!(1, 1);", "\n    // Why.\n    assert_eq!(1, 1);\n", 1)
                    ),
                );
            },
            None,
        ),
        (
            "a moved test with another text",
            &|dir| {
                write(dir, SECOND_PATH, &without_b());
                write(
                    dir,
                    "crates/tiny/tests/moved.rs",
                    &ONE_B.replacen("assert_eq!(2, 2)", "assert_eq!(2 + 0, 2)", 1),
                );
            },
            Some("crates/tiny/tests/second.rs::one_b"),
        ),
        (
            "a renamed and changed test file",
            &|dir| {
                std::fs::remove_file(dir.join(SECOND_PATH)).unwrap();
                write(
                    dir,
                    "crates/tiny/tests/third.rs",
                    &SECOND.replacen("assert_eq!(1, 1)", "assert_eq!(1 + 0, 1)", 1),
                );
            },
            Some("crates/tiny/tests/second.rs::one_a"),
        ),
        (
            "a renamed and changed golden file",
            &|dir| {
                std::fs::remove_file(dir.join("crates/tiny/tests/golden/out.txt")).unwrap();
                write(dir, "crates/tiny/tests/golden/renamed.txt", "one\ntwo\n");
            },
            Some("crates/tiny/tests/golden/out.txt"),
        ),
    ];

    for (what, change, names) in cases {
        let repo = old_tests_repo();
        let dir = repo.path();
        change(dir);
        commit(dir, "ABC-1 step 1 refactor: move it");
        let sha = head_sha(dir);
        let (code, text) = history(dir);
        match names {
            None => {
                assert_eq!(code, 0, "{what}: {text}");
                assert!(has_line(&text, "old tests: unchanged"), "{what}: {text}");
            }
            Some(names) => {
                assert_eq!(code, 1, "{what}: {text}");
                let want = format!("old tests: fail: {sha} changes {names}; add a line history: <reason>");
                assert!(has_line(&text, &want), "{what}: {text}");
            }
        }
    }

    // One of two equal tests removed: the removed one is a Changed old test.
    let repo = old_tests_repo();
    let dir = repo.path();
    write(dir, "crates/tiny/tests/dup.rs", SECOND);
    commit(dir, "ABC-1 step 1 refactor: a copy");
    let (code, text) = history(dir);
    assert_eq!(code, 0, "{text}");
    std::fs::remove_file(dir.join("crates/tiny/tests/dup.rs")).unwrap();
    commit(dir, "ABC-1 step 1 refactor: drop the copy");
    let sha = head_sha(dir);
    let (code, text) = history(dir);
    assert_eq!(code, 1, "{text}");
    let line = text
        .lines()
        .find(|l| l.starts_with(&format!("old tests: fail: {sha} changes ")))
        .unwrap_or_else(|| panic!("no failing line in: {text}"));
    assert!(line.contains("::one_a") && line.contains("::one_b"), "{text}");
}

// AC-10
#[test]
fn red_and_base_merge() {
    const SECOND_PATH: &str = "crates/tiny/tests/second.rs";
    let one_a = format!("{SECOND_PATH}::one_a");

    // A subject whose first marker is `refactor:` is no RED, whatever it says later.
    let repo = old_tests_repo();
    let dir = repo.path();
    write(
        dir,
        SECOND_PATH,
        &SECOND.replacen("assert_eq!(1, 1)", "assert_eq!(1 + 0, 1)", 1),
    );
    commit(dir, "ABC-1 step 1 refactor: drop the RED: marker");
    let sha = head_sha(dir);
    let (code, text) = history(dir);
    assert_eq!(code, 1, "{text}");
    let want = format!("old tests: fail: {sha} changes {one_a}; add a line history: <reason>");
    assert!(has_line(&text, &want), "{text}");

    // A RED that changes an old test needs no line.
    let repo = old_tests_repo();
    let dir = repo.path();
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn starts() {\n    assert_eq!(tiny::add(1, 1), 3);\n}\n",
    );
    commit(dir, "ABC-1 step 2 RED: the sum is three");
    let sha = head_sha(dir);
    let (_, text) = history(dir);
    assert!(!text.contains("old tests: fail"), "{text}");
    assert!(
        has_line(&text, &format!("  crates/tiny/tests/basic.rs::starts by {sha}: RED")),
        "{text}"
    );

    // A merge brings a commit that changes `basic.rs`: from the base branch it is not judged, from
    // another branch it is judged against the first parent.
    for from_base in [true, false] {
        let repo = old_tests_repo();
        let dir = repo.path();
        let main = {
            let out = std::process::Command::new("git")
                .args(["rev-parse", "--abbrev-ref", "HEAD"])
                .current_dir(dir)
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        };
        let mut state = common::state_json(dir, "ABC-1");
        state["base_branch"] = serde_json::json!(main);
        write(
            dir,
            ".stapel/tickets/ABC-1/state.json",
            &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
        );
        commit(dir, "ABC-1: base branch");
        git(dir, &["checkout", "-q", "-b", "ticket"]);
        refactor_commit(dir, "ABC-1 step 1 refactor: tidy");
        git(dir, &["checkout", "-q", &main]);
        let side = if from_base { main.clone() } else { "other".to_string() };
        if !from_base {
            git(dir, &["checkout", "-q", "-b", "other"]);
        }
        write(
            dir,
            "crates/tiny/tests/basic.rs",
            "#[test]\nfn starts() {\n    assert_eq!(tiny::add(2, 0), 2);\n}\n",
        );
        commit(dir, "bring a changed test");
        git(dir, &["checkout", "-q", "ticket"]);
        git(dir, &["merge", "--no-ff", "-q", "-m", "Merge a branch", &side]);
        let sha = head_sha(dir);
        let (code, text) = history(dir);
        if from_base {
            assert_eq!(code, 0, "{text}");
            assert!(has_line(&text, "old tests: unchanged"), "{text}");
        } else {
            assert_eq!(code, 1, "{text}");
            let want = format!(
                "old tests: fail: {sha} changes crates/tiny/tests/basic.rs::starts; add a line history: <reason>"
            );
            assert!(has_line(&text, &want), "{text}");
        }
    }
}

// AC-11
#[test]
fn junit_old_tests() {
    const BASE: &str = "__tests__/base.test.ts";
    const BASE_TEXT: &str = "const helper = 1;\nit(\"base\", () => {});\n\
                             it(\"keeps\", () => { /* needs src/index.ts */ });\n";
    const KEEPS: &str = "it(\"keeps\", () => { /* needs src/index.ts */ });\n";
    const STR: &str = "__tests__/str.test.ts";
    const HELPER: &str = "__tests__/helper.ts";
    const SNAP: &str = "__tests__/__snapshots__/base.test.ts.snap";

    /// A junit refactor ticket whose Range holds one Refactor commit that adds test support.
    fn junit_refactor_repo() -> common::JunitRepo {
        let repo = common::junit_repo();
        let dir = repo.dir();
        let toml = dir.join(".stapel/stapel.toml");
        let mut text = std::fs::read_to_string(&toml).unwrap();
        if !text.contains("id = \"description\"") {
            let entry = "[[sections]]\nid = \"spec\"";
            assert!(text.contains(entry), "no spec section in: {text}");
            text = text.replacen(
                entry,
                &format!(
                    "[[sections]]\nid = \"description\"\ntitle = \"Description\"\nowner = \"product\"\n\n{entry}"
                ),
                1,
            );
            text = text.replacen("[\"spec\", \"design\"", "[\"description\", \"spec\", \"design\"", 1);
        }
        std::fs::write(&toml, text).unwrap();
        set_section(dir, "ABC-1", "Description", FRAME);
        set_section(dir, "ABC-1", "Spec", SPEC);
        set_section(dir, "ABC-1", "Design", "The design.");
        set_section(dir, "ABC-1", "Proof", "The proof.");
        set_section(
            dir,
            "ABC-1",
            "Plan",
            "Route: full, auto.\n\n1. Refactor: tidy it (AC-1).\n2. Change the old test (AC-1).",
        );
        for s in ["description", "spec", "design", "proof", "plan"] {
            stapel(dir).args(["ok", s]).assert().success();
        }
        commit(dir, "ABC-1: the ticket");
        write(dir, STR, "it(\"str\", () => { const s = \"a b\"; });\n");
        write(dir, HELPER, "export const h = 1;\n");
        write(dir, SNAP, "exports[`base`] = `one`;\n");
        commit(dir, "ABC-1 step 1 refactor: add support");
        repo
    }

    // (what, the change, the names of the failing line; `None` when no old test changes)
    type Case<'a> = (&'a str, &'a dyn Fn(&Path), Option<&'a str>);
    let cases: Vec<Case> = vec![
        (
            "a changed call",
            &|dir| write(dir, BASE, &BASE_TEXT.replacen("() => {}", "() => { const a = 1; }", 1)),
            Some("__tests__/base.test.ts::base"),
        ),
        (
            "a removed call",
            &|dir| write(dir, BASE, &BASE_TEXT.replacen(KEEPS, "", 1)),
            Some("__tests__/base.test.ts::keeps"),
        ),
        (
            "a moved call",
            &|dir| {
                write(dir, BASE, &BASE_TEXT.replacen(KEEPS, "", 1));
                write(dir, "__tests__/moved.test.ts", KEEPS);
            },
            None,
        ),
        (
            "a changed comment in a call",
            &|dir| write(dir, BASE, &BASE_TEXT.replacen("src/index.ts */", "src/index.ts, again */", 1)),
            None,
        ),
        (
            "changed blanks in a call",
            &|dir| write(dir, BASE, &BASE_TEXT.replacen("it(\"base\", () => {});", "it( \"base\",\n   () => {  }\n);", 1)),
            None,
        ),
        (
            "changed blanks in a string",
            &|dir| write(dir, STR, "it(\"str\", () => { const s = \"a  b\"; });\n"),
            Some("__tests__/str.test.ts::str"),
        ),
        (
            "a helper line of a test file",
            &|dir| write(dir, BASE, &BASE_TEXT.replacen("helper = 1", "helper = 2", 1)),
            Some("__tests__/base.test.ts"),
        ),
        (
            "a helper file",
            &|dir| write(dir, HELPER, "export const h = 2;\n"),
            Some("__tests__/helper.ts"),
        ),
        (
            "a snapshot",
            &|dir| write(dir, SNAP, "exports[`base`] = `two`;\n"),
            Some("__tests__/__snapshots__/base.test.ts.snap"),
        ),
        (
            "a renamed snapshot",
            &|dir| {
                std::fs::remove_file(dir.join(SNAP)).unwrap();
                write(dir, "__tests__/__snapshots__/moved.test.ts.snap", "exports[`base`] = `one`;\n");
            },
            None,
        ),
        (
            "a source file",
            &|dir| write(dir, "src/index.ts", "export const one = 2;\n"),
            None,
        ),
    ];

    for (what, change, names) in cases {
        let repo = junit_refactor_repo();
        let dir = repo.dir();
        let (_, text) = history(dir);
        assert!(has_line(&text, "old tests: unchanged"), "{what}: {text}");
        change(dir);
        commit(dir, "ABC-1 step 1 refactor: move it");
        let sha = head_sha(dir);
        let (code, text) = history(dir);
        match names {
            None => {
                assert_eq!(code, 0, "{what}: {text}");
                assert!(has_line(&text, "old tests: unchanged"), "{what}: {text}");
            }
            Some(names) => {
                assert_eq!(code, 1, "{what}: {text}");
                let want = format!("old tests: fail: {sha} changes {names}; add a line history: <reason>");
                assert!(has_line(&text, &want), "{what}: {text}");
            }
        }
    }

    // A Reason lifts the failure and is listed.
    let repo = junit_refactor_repo();
    let dir = repo.dir();
    write(dir, BASE, &BASE_TEXT.replacen("() => {}", "() => { const a = 1; }", 1));
    commit(dir, "ABC-1 step 1 refactor: tidy\n\nhistory: the body changes");
    let sha = head_sha(dir);
    let line = format!("  __tests__/base.test.ts::base by {sha}: the body changes");
    let (code, text) = history(dir);
    assert_eq!(code, 0, "{text}");
    assert_eq!(entries(&text, "old tests: 1 changed"), vec![line.as_str()], "{text}");
}

// AC-3
#[test]
fn refactor_step_starts_no_run() {
    // The `[check] cargo` is a stand-in that logs each call, then runs the fake cargo. A Marked step
    // with its commit starts no call at the level `steps`; a step with a RED and a GREEN does.
    let tools = tempfile::tempdir().unwrap();
    let log = tools.path().join("log");
    std::fs::create_dir_all(tools.path().join("real")).unwrap();
    let real = common::fake_cargo(&tools.path().join("real"));
    let wrapper = tools.path().join("cargo");
    std::fs::write(
        &wrapper,
        format!("#!/bin/sh\necho \"$*\" >> {}\nexec {real} \"$@\"\n", log.display()),
    )
    .unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    // The check asks for the version of cargo; that is no run.
    let calls = || {
        std::fs::read_to_string(&log)
            .unwrap_or_default()
            .lines()
            .filter(|l| *l != "--version")
            .collect::<Vec<_>>()
            .join("\n")
    };
    let with_stand_in = |plan: &str| -> TempDir {
        let repo = refactor_repo(plan);
        let dir = repo.path();
        let toml = dir.join(".stapel/stapel.toml");
        let text = std::fs::read_to_string(&toml).unwrap();
        let old = "timeout_secs = 3600\n";
        assert!(text.contains(old), "no check table in: {text}");
        std::fs::write(
            &toml,
            text.replacen(old, &format!("{old}cargo = \"{}\"\n", wrapper.display()), 1),
        )
        .unwrap();
        commit(dir, "the stand-in");
        repo
    };

    // Only a Marked step.
    let repo = with_stand_in("Route: full, auto.\n\n1. Refactor: split it (AC-1).");
    let dir = repo.path();
    refactor_commit(dir, "ABC-1 step 1 refactor: split the add function");
    std::fs::write(&log, "").unwrap();
    let (code, text) = run(dir, &["check", "ABC-1", "--level", "steps"]);
    assert_eq!(code, 0, "{text}");
    assert!(has_line(&text, "step 1: refactor"), "{text}");
    assert_eq!(calls(), "", "no call for a Marked step: {text}");

    // The same ticket at the level `head` does run the suite: the log sees the calls.
    std::fs::write(&log, "").unwrap();
    let (_, text) = run(dir, &["check", "ABC-1", "--level", "head"]);
    assert!(!calls().is_empty(), "the stand-in is called at head: {text}");
}

// AC-21
#[test]
fn ordinary_ticket_has_no_new_line() {
    // A ticket without a `**Kind` line, with a RED, a GREEN and a commit `step 1 refactor:`: the
    // output and the record have nothing of a refactor ticket.
    let repo = common::git_repo();
    let dir = repo.path();
    write(dir, "Cargo.toml", "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n");
    write(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
    write(dir, "Cargo.lock", "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n");
    write(dir, ".gitignore", "/target\n");
    stapel(dir).args(["init", "--prefix", "ABC"]).assert().success();
    stapel(dir).args(["new", "First"]).assert().success();
    commit(dir, "initial");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn needs_two() {\n    // fake: needs pub fn two\n}\n",
    );
    commit(dir, "ABC-1 step 1 RED: two is missing");
    write(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\npub fn two() {}\n");
    commit(dir, "ABC-1 step 1 GREEN: two");
    write(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\npub fn two() {}\n// tidy\n");
    commit(dir, "ABC-1 step 1 refactor: tidy the library");

    let bin = tempfile::tempdir().unwrap();
    common::fake_cargo(bin.path());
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
    for prefix in ["step 1: refactor", "old tests:", "suite before:", "lost tests:"] {
        assert!(!text.lines().any(|l| l.starts_with(prefix)), "line {prefix}: {text}");
    }
    let record = std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/runs.jsonl")).unwrap();
    assert!(!record.trim().is_empty(), "no record");
    for field in ["ticket_kind", "before", "lost", "old_tests"] {
        assert!(!record.contains(&format!("\"{field}\"")), "field {field}: {record}");
    }
}
