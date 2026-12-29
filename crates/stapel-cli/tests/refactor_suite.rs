//! STP-83 AC-13 to AC-20, AC-28: the suite before and after a refactoring, run by `stapel check`.
//! The fixtures are temporary git repositories; the cargo of `[check]` is a recording stand-in
//! around the fake cargo of `tests/common`, so no real build starts.

mod common;

use common::{repo_with_ticket, set_section, stapel};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const FRAME: &str = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                     **Kind:** refactor\n\n**Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                     **Promise (closed list).** One item.\n\n**Size.** Small.";

const SPEC: &str = "| № | Criterion | Test |\n|---|---|---|\n\
                    | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |";

const LIB: &str = "pub fn add(a: u32, b: u32) -> u32 {\n    a + b\n}\n";

const BASIC: &str = "#[test]\nfn starts() {\n    assert_eq!(tiny::add(1, 1), 2);\n}\n";

const LOCK: &str = "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n";

/// A plan with one marked step.
const ONE_STEP: &str = "Route: full, auto.\n\n1. Refactor: split it (AC-1).";

fn git(dir: &Path, args: &[&str]) -> String {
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
    String::from_utf8_lossy(&out.stdout).trim().to_string()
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

/// The full id of `rev`.
fn sha_of(dir: &Path, rev: &str) -> String {
    git(dir, &["rev-parse", rev])
}

/// A `[check] cargo` stand-in that appends `<commit> <arguments>` of every run to `log`, then runs
/// the fake cargo. The commit is the HEAD of the check copy the run happens in.
fn recording_fake(scripts: &Path, log: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(scripts.join("real")).unwrap();
    let real = common::fake_cargo(&scripts.join("real"));
    let path = scripts.join("cargo");
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\necho \"$(git rev-parse HEAD) $*\" >> {}\nexec {real} \"$@\"\n",
            log.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_string_lossy().into_owned()
}

/// A refactor ticket ABC-1 with the Plan `plan`, in a one-crate workspace whose cargo is the
/// recording stand-in; every section is confirmed and all is written, nothing committed. `check`
/// holds extra `[check]` lines; `files` are written last and replace the usual ones.
struct Fixture {
    repo: TempDir,
    _scripts: TempDir,
    log: PathBuf,
}

fn scaffold(plan: &str, check: &str, files: &[(&str, &str)]) -> Fixture {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let log = scripts.path().join("log");
    let cargo = recording_fake(scripts.path(), &log);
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
    text.push_str(&format!(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ncargo = \"{cargo}\"\n{check}\n"
    ));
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
    write(dir, "crates/tiny/tests/basic.rs", BASIC);
    write(dir, "Cargo.lock", LOCK);
    write(dir, ".gitignore", "/target\n");
    for (rel, text) in files {
        write(dir, rel, text);
    }
    Fixture {
        repo,
        _scripts: scripts,
        log,
    }
}

/// `scaffold`, committed as `initial`: the Start commit of the tests.
fn fixture(plan: &str, check: &str, files: &[(&str, &str)]) -> Fixture {
    let f = scaffold(plan, check, files);
    commit(f.repo.path(), "initial");
    f
}

/// A commit with the subject `subject` that writes `files`; with no file it changes the library.
fn change(dir: &Path, subject: &str, files: &[(&str, &str)]) {
    if files.is_empty() {
        let lib = std::fs::read_to_string(dir.join("crates/tiny/src/lib.rs")).unwrap();
        let n = lib.lines().filter(|l| l.starts_with("//")).count();
        write(dir, "crates/tiny/src/lib.rs", &format!("{lib}// {n}\n"));
    }
    for (rel, text) in files {
        write(dir, rel, text);
    }
    commit(dir, subject);
}

/// Exit code and the text of both streams of `stapel check ABC-1` with `args`. The log of the
/// stand-in is emptied first.
fn check(f: &Fixture, args: &[&str]) -> (i32, String) {
    std::fs::write(&f.log, "").unwrap();
    let out = stapel(f.repo.path())
        .args(["check", "ABC-1"])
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

/// The runs of the whole suite that the stand-in logged: the commit and the arguments of each
/// (`--no-run` builds left out), in order.
fn suite_runs(f: &Fixture) -> Vec<(String, String)> {
    runs_with(f, |l| l.contains("--workspace") && !l.contains("--no-run"))
}

/// The builds before a suite run (`--no-run`).
fn suite_builds(f: &Fixture) -> Vec<(String, String)> {
    runs_with(f, |l| l.contains("--workspace") && l.contains("--no-run"))
}

fn runs_with(f: &Fixture, keep: impl Fn(&str) -> bool) -> Vec<(String, String)> {
    std::fs::read_to_string(&f.log)
        .unwrap_or_default()
        .lines()
        .filter(|l| keep(l))
        .map(|l| {
            let (sha, args) = l.split_once(' ').unwrap();
            (sha.to_string(), args.to_string())
        })
        .collect()
}

/// The line of `text` that starts with `prefix`.
fn line_with<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.lines().find(|l| l.starts_with(prefix))
}

fn position(text: &str, prefix: &str) -> Option<usize> {
    text.lines().position(|l| l.starts_with(prefix))
}

/// Whether `line` is `<head> at <sha>` with `<sha>` an abbreviation (7 characters or more) of
/// `full`; gives `<head>`.
fn head_of_line<'a>(line: &'a str, full: &str) -> Option<&'a str> {
    let (head, sha) = line.rsplit_once(" at ")?;
    (sha.len() >= 7 && full.starts_with(sha)).then_some(head)
}

// AC-13
#[test]
fn before_and_after() {
    // At `head` the before run comes first, at the Start commit, with the arguments of the after
    // run; the line comes before the line of the after run.
    let f = fixture(ONE_STEP, "", &[]);
    let dir = f.repo.path();
    let start = sha_of(dir, "HEAD");
    change(dir, "ABC-1 step 1 refactor: split the add function", &[]);
    let end = sha_of(dir, "HEAD");
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    let head = head_of_line(line, &start).unwrap_or_else(|| panic!("not at the start: {line}"));
    assert_eq!(
        head,
        "suite before: pass: 1 passed, 0 failed, 0 ignored",
        "{text}"
    );
    assert!(
        position(&text, "suite before: ") < position(&text, "suite: "),
        "{text}"
    );
    let runs = suite_runs(&f);
    assert_eq!(runs.len(), 2, "{text}");
    assert_eq!(runs[0].0, start, "{text}");
    assert_eq!(runs[1].0, end, "{text}");
    assert_eq!(runs[0].1, runs[1].1, "{text}");
    let builds = suite_builds(&f);
    assert_eq!(builds.len(), 2, "{text}");
    assert_eq!(builds[0].0, start, "{text}");
    assert_eq!(builds[1].0, end, "{text}");

    // At `full` too.
    let (code, text) = check(&f, &["--level", "full"]);
    assert_eq!(code, 0, "{text}");
    assert!(line_with(&text, "suite before: pass: ").is_some(), "{text}");
    let runs = suite_runs(&f);
    assert_eq!(runs.len(), 2, "{text}");
    assert_eq!(runs[0].0, start, "{text}");

    // At `steps` no suite runs: the before line says so.
    let (code, text) = check(&f, &["--level", "steps"]);
    assert_eq!(code, 0, "{text}");
    assert!(
        text.lines().any(|l| l == "suite before: skipped: level steps"),
        "{text}"
    );
    assert!(suite_runs(&f).is_empty(), "{text}");

    // `suite_exclude` holds for both runs.
    let f = fixture(
        ONE_STEP,
        "suite_exclude = [\"slow_one\", \"tests::slow_two\"]",
        &[],
    );
    let dir = f.repo.path();
    change(dir, "ABC-1 step 1 refactor: split the add function", &[]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let runs = suite_runs(&f);
    assert_eq!(runs.len(), 2, "{text}");
    for (_, args) in &runs {
        assert!(
            args.contains("--skip slow_one --skip tests::slow_two"),
            "{args}"
        );
    }
    assert_eq!(runs[0].1, runs[1].1, "{text}");

    // No Refactor commit yet: a step of RED and GREEN only starts no before run.
    let f = fixture("Route: full, auto.\n\n1. Add the function (AC-1).", "", &[]);
    let dir = f.repo.path();
    change(
        dir,
        "ABC-1 step 1 RED: two is missing",
        &[(
            "crates/tiny/tests/two.rs",
            "#[test]\nfn two() {\n    // fake: needs pub fn two\n}\n",
        )],
    );
    change(
        dir,
        "ABC-1 step 1 GREEN: two",
        &[(
            "crates/tiny/src/lib.rs",
            &format!("{LIB}pub fn two() -> u32 {{\n    2\n}}\n"),
        )],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert!(!text.contains("suite before"), "{text}");
    assert_eq!(suite_runs(&f).len(), 1, "{text}");
    // Also here the Plan has no Refactor step, and a Refactor commit is the only trigger: the
    // same ticket without one stays as it was.
    assert!(!text.contains("lost tests"), "{text}");
}

// AC-14
#[test]
fn before_must_pass() {
    // A test fails at the Start commit.
    let failing = "#[test]\nfn starts() {\n    assert_eq!(tiny::add(1, 1), 2);\n}\n\n\
                   #[test]\nfn needs() {\n    // fake: needs FIXED\n}\n";
    let f = fixture(ONE_STEP, "", &[("crates/tiny/tests/basic.rs", failing)]);
    let dir = f.repo.path();
    let start = sha_of(dir, "HEAD");
    change(
        dir,
        "ABC-1 step 1 refactor: fix it",
        &[("crates/tiny/src/lib.rs", &format!("{LIB}// FIXED\n"))],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_ne!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: fail: 1 passed, 1 failed, 0 ignored"),
        "{text}"
    );
    assert!(
        position(&text, "suite before: ") < position(&text, "lost tests: not compared"),
        "{text}"
    );
    assert!(!text.contains("lost tests: none"), "{text}");

    // The workspace does not compile at the Start commit.
    let f = fixture(
        ONE_STEP,
        "",
        &[("crates/tiny/src/lib.rs", "this does not compile\n")],
    );
    let dir = f.repo.path();
    let start = sha_of(dir, "HEAD");
    change(
        dir,
        "ABC-1 step 1 refactor: make it build",
        &[("crates/tiny/src/lib.rs", LIB)],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_ne!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some(
            "suite before: fail: 0 passed, 0 failed, 0 ignored; the workspace does not compile"
        ),
        "{text}"
    );
    assert!(text.lines().any(|l| l == "lost tests: not compared"), "{text}");

    // An old lock file at the Start commit.
    let f = fixture(
        ONE_STEP,
        "",
        &[("Cargo.lock", &format!("{LOCK}# fake: stale lock\n"))],
    );
    let dir = f.repo.path();
    let start = sha_of(dir, "HEAD");
    change(
        dir,
        "ABC-1 step 1 refactor: update the lock\n\nhistory: the lock file is current again",
        &[("Cargo.lock", LOCK)],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_ne!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: unverified: Cargo.lock is out of date"),
        "{text}"
    );
    assert!(text.lines().any(|l| l == "lost tests: not compared"), "{text}");

    // The time limit runs out in the before run.
    let slow = format!("// fake: sleeps 30\n{BASIC}");
    let f = scaffold(ONE_STEP, "", &[("crates/tiny/tests/basic.rs", &slow)]);
    let dir = f.repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml)
        .unwrap()
        .replace("timeout_secs = 3600", "timeout_secs = 10");
    std::fs::write(&toml, text).unwrap();
    commit(dir, "initial");
    let start = sha_of(dir, "HEAD");
    change(
        dir,
        "ABC-1 step 1 refactor: speed it up\n\nhistory: the test file does not sleep",
        &[("crates/tiny/tests/basic.rs", BASIC)],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_ne!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: unverified: the time limit of 10 s for the check ran out"),
        "{text}"
    );
    assert!(text.lines().any(|l| l == "lost tests: not compared"), "{text}");

    // The first commit of the ticket is the root commit: no Start commit.
    let f = scaffold(ONE_STEP, "", &[]);
    let dir = f.repo.path();
    commit(dir, "ABC-1 step 1 refactor: the first commit");
    let (code, text) = check(&f, &["--level", "head"]);
    assert_ne!(code, 0, "{text}");
    assert!(
        text.lines()
            .any(|l| l == "suite before: unverified: no start commit"),
        "{text}"
    );
    assert!(text.lines().any(|l| l == "lost tests: not compared"), "{text}");
}
