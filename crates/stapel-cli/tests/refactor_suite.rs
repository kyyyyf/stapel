//! STP-83 AC-13 to AC-20, AC-28: the suite before and after a refactoring, run by `stapel check`.
//! The fixtures are temporary git repositories; the cargo of `[check]` is a recording stand-in
//! around the fake cargo of `tests/common`, so no real build starts.

mod common;

use common::{commit, repo_with_ticket, set_section, stapel, write};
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

/// One block of libtest output: the `running` line, a line for each `(name, result)` and the result
/// line, as a test binary prints them.
fn block(results: &[(&str, &str)]) -> String {
    let count = |word: &str| results.iter().filter(|(_, r)| *r == word).count();
    let (passed, failed, ignored) = (count("ok"), count("FAILED"), count("ignored"));
    let plural = if results.len() == 1 { "" } else { "s" };
    let mut text = format!("running {} test{plural}\n", results.len());
    for (name, result) in results {
        text.push_str(&format!("test {name} ... {result}\n"));
    }
    let word = if failed == 0 { "ok" } else { "FAILED" };
    text.push_str(&format!(
        "\ntest result: {word}. {passed} passed; {failed} failed; {ignored} ignored; \
         0 measured; 0 filtered out; finished in 0.00s\n\n"
    ));
    text
}

/// A `[check] cargo` stand-in for the lost-test fixtures: a run of the whole workspace prints the
/// files `out/*.txt` of the checked-out commit, so each commit says what its suite prints; a
/// non-empty file `cut.flag` adds 17 MB of output after them, more than a run keeps. Every other call
/// goes to the recording stand-in. Gives its path.
fn scripted(f: &Fixture) -> String {
    use std::os::unix::fs::PermissionsExt;
    let scripts = f._scripts.path();
    let recording = scripts.join("cargo");
    let path = scripts.join("scripted");
    let body = [
        "#!/bin/sh".to_string(),
        "case \"$*\" in".to_string(),
        "  *--workspace*) ;;".to_string(),
        format!("  *) exec {} \"$@\" ;;", recording.display()),
        "esac".to_string(),
        "case \"$*\" in".to_string(),
        "  *--no-run*) echo \"    Finished \\`test\\` profile\" >&2; exit 0 ;;".to_string(),
        "esac".to_string(),
        "echo \"     Running tests/out.rs (target/debug/deps/out-0000000000000000)\" >&2".to_string(),
        "cat out/*.txt 2>/dev/null".to_string(),
        "if [ -s cut.flag ]; then head -c 17000000 /dev/zero | tr '\\0' x; fi".to_string(),
        "if cat out/*.txt 2>/dev/null | grep -q FAILED; then exit 101; fi".to_string(),
        "exit 0".to_string(),
        String::new(),
    ]
    .join("\n");
    std::fs::write(&path, body).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_string_lossy().into_owned()
}

/// `fixture` whose `[check] cargo` is `scripted`; `files` are the first suite output and more.
fn lost_fixture(files: &[(&str, &str)]) -> Fixture {
    let f = scaffold(ONE_STEP, "", files);
    let toml = f.repo.path().join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let old = format!("cargo = \"{}\"", f._scripts.path().join("cargo").display());
    assert!(text.contains(&old), "no cargo entry in: {text}");
    let new = format!("cargo = \"{}\"", scripted(&f));
    std::fs::write(&toml, text.replace(&old, &new)).unwrap();
    commit(f.repo.path(), "initial");
    f
}

/// The name of the checked-out branch.
fn branch_of(dir: &Path) -> String {
    git(dir, &["rev-parse", "--abbrev-ref", "HEAD"])
}

const REFACTOR_COMMIT: &str = "ABC-1 step 1 refactor: split the add function";

// AC-15
#[test]
fn lost_test() {
    // A target that is taken out loses its tests; a moved test and the same names under other
    // modules are no loss. The names are Run names: the part after the last `::`.
    let a = block(&[("old::a_one", "ok")]);
    let b = block(&[("m::b_two", "ok")]);
    let c = block(&[("c_three", "ok")]);
    let f = lost_fixture(&[("out/a.txt", &a), ("out/b.txt", &b), ("out/c.txt", &c)]);
    let dir = f.repo.path();
    change(
        dir,
        REFACTOR_COMMIT,
        &[
            ("out/a.txt", &block(&[("new::a_one", "ok")])),
            ("out/b.txt", &block(&[])),
        ],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    assert!(line_with(&text, "suite: pass: ").is_some(), "{text}");
    assert_eq!(line_with(&text, "lost tests: "), Some("lost tests: b_two"), "{text}");
    assert!(
        position(&text, "suite before: ") < position(&text, "lost tests: "),
        "{text}"
    );

    // No test is lost: a doc test whose line moved, a test in another module.
    let doc = block(&[("src/lib.rs - util::add (line 5)", "ok")]);
    let f = lost_fixture(&[("out/a.txt", &a), ("out/doc.txt", &doc), ("out/c.txt", &c)]);
    let dir = f.repo.path();
    change(
        dir,
        REFACTOR_COMMIT,
        &[
            ("out/a.txt", &block(&[("new::a_one", "ok")])),
            ("out/doc.txt", &block(&[("src/lib.rs - util::add (line 9)", "ok")])),
        ],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");

    // One of two results with the same Run name is lost.
    let one = block(&[("a::same", "ok")]);
    let two = block(&[("b::same", "ok")]);
    let f = lost_fixture(&[("out/one.txt", &one), ("out/two.txt", &two)]);
    let dir = f.repo.path();
    change(dir, REFACTOR_COMMIT, &[("out/two.txt", &block(&[]))]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    assert_eq!(line_with(&text, "lost tests: "), Some("lost tests: same"), "{text}");

    // 21 names: 20 are printed, then the count of the rest.
    let names: Vec<String> = (1..=21).map(|n| format!("n{n:02}")).collect();
    let many = block(&names.iter().map(|n| (n.as_str(), "ok")).collect::<Vec<_>>());
    let f = lost_fixture(&[("out/many.txt", &many)]);
    let dir = f.repo.path();
    change(dir, REFACTOR_COMMIT, &[("out/many.txt", &block(&[]))]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    let want = format!("lost tests: {} and 1 more", names[..20].join(", "));
    assert_eq!(line_with(&text, "lost tests: "), Some(want.as_str()), "{text}");

    // The output of the before run was cut: its names are not known.
    let f = lost_fixture(&[("out/a.txt", &a), ("cut.flag", "x")]);
    let dir = f.repo.path();
    let start = sha_of(dir, "HEAD");
    change(dir, REFACTOR_COMMIT, &[("cut.flag", "")]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: unverified: the output was cut"),
        "{text}"
    );
    assert!(text.lines().any(|l| l == "lost tests: not compared"), "{text}");
    assert!(!text.contains("lost tests: none"), "{text}");

    // The output of the after run was cut: the comparison is not a passing one.
    let f = lost_fixture(&[("out/a.txt", &a), ("cut.flag", "")]);
    let dir = f.repo.path();
    change(dir, REFACTOR_COMMIT, &[("cut.flag", "x")]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_ne!(code, 0, "{text}");
    assert!(line_with(&text, "suite before: pass: ").is_some(), "{text}");
    let line = line_with(&text, "lost tests: ").unwrap_or_else(|| panic!("no lost line: {text}"));
    assert_ne!(line, "lost tests: none", "{text}");
}

// AC-16
#[test]
fn explained_names() {
    // A removed test with a Reason is no loss; a name that vanishes with no reason is.
    const TWO: &str = "#[test]\nfn starts() {\n    assert_eq!(tiny::add(1, 1), 2);\n}\n\n\
                       #[test]\nfn extra() {\n    assert_eq!(tiny::add(2, 2), 4);\n}\n";
    let both = block(&[("starts", "ok"), ("extra", "ok")]);
    let vanish = block(&[("vanish", "ok")]);
    let f = lost_fixture(&[
        ("crates/tiny/tests/basic.rs", TWO),
        ("out/basic.txt", &both),
        ("out/vanish.txt", &vanish),
    ]);
    let dir = f.repo.path();
    change(
        dir,
        &format!("{REFACTOR_COMMIT}\n\nhistory: extra repeats starts"),
        &[
            ("crates/tiny/tests/basic.rs", BASIC),
            ("out/basic.txt", &block(&[("starts", "ok")])),
            ("out/vanish.txt", &block(&[])),
        ],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    assert!(text.lines().any(|l| l == "old tests: 1 changed"), "{text}");
    assert_eq!(line_with(&text, "lost tests: "), Some("lost tests: vanish"), "{text}");

    // A renamed test with a Reason is no loss.
    let starts = block(&[("starts", "ok")]);
    let f = lost_fixture(&[("out/basic.txt", &starts)]);
    let dir = f.repo.path();
    change(
        dir,
        &format!("{REFACTOR_COMMIT}\n\nhistory: the test has a better name"),
        &[
            ("crates/tiny/tests/basic.rs", &BASIC.replace("starts", "begins")),
            ("out/basic.txt", &block(&[("begins", "ok")])),
        ],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert!(text.lines().any(|l| l == "old tests: 1 changed"), "{text}");
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");

    // A test that is ignored in the before run is no loss; one that passed is.
    let slow = block(&[("slow", "ignored")]);
    let gone = block(&[("gone", "ok")]);
    let f = lost_fixture(&[("out/slow.txt", &slow), ("out/gone.txt", &gone)]);
    let dir = f.repo.path();
    change(
        dir,
        REFACTOR_COMMIT,
        &[("out/slow.txt", &block(&[])), ("out/gone.txt", &block(&[]))],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    assert_eq!(line_with(&text, "lost tests: "), Some("lost tests: gone"), "{text}");
}

// AC-18
#[test]
fn base_merge_moves_the_start() {
    let keep = block(&[("keep", "ok")]);
    let (gone_a, gone_b, gone_c) = (
        block(&[("gone_a", "ok")]),
        block(&[("gone_b", "ok")]),
        block(&[("gone_c", "ok")]),
    );
    let f = lost_fixture(&[
        ("out/keep.txt", &keep),
        ("out/gone_a.txt", &gone_a),
        ("out/gone_b.txt", &gone_b),
        ("out/gone_c.txt", &gone_c),
    ]);
    let dir = f.repo.path();
    let main = branch_of(dir);
    let mut state = common::state_json(dir, "ABC-1");
    state["base_branch"] = serde_json::json!(main);
    write(
        dir,
        ".stapel/tickets/ABC-1/state.json",
        &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
    );
    commit(dir, "ABC-1: base branch");
    git(dir, &["checkout", "-q", "-b", "ticket"]);

    // No merge: the ticket drops `gone_a` itself.
    change(dir, REFACTOR_COMMIT, &[("out/gone_a.txt", &block(&[]))]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    assert_eq!(line_with(&text, "lost tests: "), Some("lost tests: gone_a"), "{text}");

    // One Base merge: the base branch dropped `gone_b`, which is no loss; `gone_a` still is.
    for (n, gone) in [("gone_b", "out/gone_b.txt"), ("gone_c", "out/gone_c.txt")] {
        git(dir, &["checkout", "-q", &main]);
        change(dir, &format!("the base branch drops {n}"), &[(gone, &block(&[]))]);
        git(dir, &["checkout", "-q", "ticket"]);
        git(dir, &["merge", "--no-ff", "-q", "-m", "Merge the base branch", &main]);
        let (code, text) = check(&f, &["--level", "head"]);
        assert_eq!(code, 1, "{n}: {text}");
        assert_eq!(
            line_with(&text, "lost tests: "),
            Some("lost tests: gone_a"),
            "{n}: {text}"
        );
    }

    // A closed ticket: the Range ends at its last commit, a later commit of the branch changes nothing.
    let mut state = common::state_json(dir, "ABC-1");
    state["closed"] = serde_json::json!({
        "by": "test-user",
        "at": "2026-12-29T00:00:00Z",
        "reason": "done",
        "via": "agent"
    });
    write(
        dir,
        ".stapel/tickets/ABC-1/state.json",
        &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
    );
    commit(dir, "ABC-1: close");
    change(dir, "later work", &[("out/later.txt", &block(&[("later", "ok")]))]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        line_with(&text, "lost tests: "),
        Some("lost tests: gone_a"),
        "{text}"
    );
}

/// The file in which the before run at `start` is kept: `<git common dir>/stapel/before/<start>`.
fn kept_file(dir: &Path, start: &str) -> PathBuf {
    let common = git(dir, &["rev-parse", "--path-format=absolute", "--git-common-dir"]);
    PathBuf::from(common).join("stapel/before").join(start)
}

// AC-17
#[test]
fn before_is_kept() {
    // A second check at `head` uses the result of the first one.
    let f = fixture(ONE_STEP, "", &[]);
    let dir = f.repo.path();
    let start = sha_of(dir, "HEAD");
    change(dir, REFACTOR_COMMIT, &[]);
    let end = sha_of(dir, "HEAD");
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: pass: 1 passed, 0 failed, 0 ignored"),
        "{text}"
    );
    assert_eq!(suite_runs(&f).len(), 2, "{text}");
    let kept = kept_file(dir, &start);
    assert!(kept.is_file(), "no kept result at {}: {text}", kept.display());

    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(head_of_line(line, &start), Some("suite before: cached: 1 passed"), "{text}");
    let runs = suite_runs(&f);
    assert_eq!(runs.len(), 1, "only the after run starts: {text}");
    assert_eq!(runs[0].0, end, "{text}");
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");

    // At `full` the before run starts, and it does not spoil the kept result.
    let (code, text) = check(&f, &["--level", "full"]);
    assert_eq!(code, 0, "{text}");
    assert!(line_with(&text, "suite before: pass: ").is_some(), "{text}");
    assert_eq!(suite_runs(&f).len(), 2, "{text}");
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert!(line_with(&text, "suite before: cached: ").is_some(), "{text}");
    assert_eq!(suite_runs(&f).len(), 1, "{text}");

    // A cut, changed, empty or missing file: the run starts anew and keeps its result again.
    let whole = std::fs::read_to_string(&kept).unwrap();
    for (what, text_of) in [
        ("cut", whole[..whole.len() / 2].to_string()),
        ("changed", format!("{whole}extra_name\n")),
        ("empty", String::new()),
    ] {
        std::fs::write(&kept, text_of).unwrap();
        let (code, text) = check(&f, &["--level", "head"]);
        assert_eq!(code, 0, "{what}: {text}");
        assert!(line_with(&text, "suite before: pass: ").is_some(), "{what}: {text}");
        assert_eq!(suite_runs(&f).len(), 2, "{what}: {text}");
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), whole, "{what}: kept again");
    }
    std::fs::remove_file(&kept).unwrap();
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert!(line_with(&text, "suite before: pass: ").is_some(), "missing: {text}");
    assert_eq!(suite_runs(&f).len(), 2, "missing: {text}");

    // Another exclusion: the key differs, the run starts anew.
    let toml = std::fs::read_to_string(dir.join(".stapel/stapel.toml")).unwrap();
    change(
        dir,
        "ABC-1: exclude a test",
        &[(
            ".stapel/stapel.toml",
            &toml.replace("timeout_secs = 3600", "timeout_secs = 3600\nsuite_exclude = [\"slow_one\"]"),
        )],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert!(line_with(&text, "suite before: pass: ").is_some(), "{text}");
    let runs = suite_runs(&f);
    assert_eq!(runs.len(), 2, "{text}");
    assert!(runs[0].1.contains("--skip slow_one"), "{text}");
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert!(line_with(&text, "suite before: cached: ").is_some(), "{text}");
    assert_eq!(suite_runs(&f).len(), 1, "{text}");

    // The result of a failing before run is not kept.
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
    for _ in 0..2 {
        let (code, text) = check(&f, &["--level", "head"]);
        assert_ne!(code, 0, "{text}");
        assert!(line_with(&text, "suite before: fail: ").is_some(), "{text}");
        assert!(!kept_file(dir, &start).exists(), "{text}");
    }

    // A kept result that cannot be written is a warning; the check goes on.
    use std::os::unix::fs::PermissionsExt;
    let f = fixture(ONE_STEP, "", &[]);
    let dir = f.repo.path();
    let start = sha_of(dir, "HEAD");
    change(dir, REFACTOR_COMMIT, &[]);
    let folder = kept_file(dir, &start).parent().unwrap().to_path_buf();
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o500)).unwrap();
    let (code, text) = check(&f, &["--level", "head"]);
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(code, 0, "{text}");
    assert!(
        line_with(&text, "warning: the before result is not kept").is_some(),
        "{text}"
    );
    assert_eq!(suite_runs(&f).len(), 2, "{text}");
}

/// A junit refactor ticket ABC-1: one Refactor step, `files` written, and a suite command that
/// prints the files `out/*.xml` of the checked-out commit as the report and logs every run in
/// `runs.log` of the tools folder. Committed as `initial`.
fn junit_fixture(files: &[(&str, &str)]) -> common::JunitRepo {
    let repo = common::junit_repo();
    let dir = repo.dir();
    let script = repo.tools.path().join("report.sh");
    std::fs::write(
        &script,
        format!(
            "echo run >> '{}'\nprintf '<testsuites><testsuite name=\"s\">' > junit.xml\n\
             cat out/*.xml >> junit.xml 2>/dev/null\nprintf '</testsuite></testsuites>' >> junit.xml\n",
            repo.tools.path().join("runs.log").display()
        ),
    )
    .unwrap();
    let toml = dir.join(".stapel/stapel.toml");
    let mut text: String = std::fs::read_to_string(&toml)
        .unwrap()
        .lines()
        .map(|l| {
            if l.starts_with("command = ") {
                format!("command = \"sh {} {{file}}\"\n", script.display())
            } else {
                format!("{l}\n")
            }
        })
        .collect();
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
    set_section(dir, "ABC-1", "Plan", ONE_STEP);
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    for (rel, text) in files {
        write(dir, rel, text);
    }
    commit(dir, "initial");
    repo
}

/// Exit code and the text of both streams of `stapel check ABC-1 --level head` in a junit fixture.
fn junit_check(repo: &common::JunitRepo) -> (i32, String) {
    let out = stapel(repo.dir())
        .args(["check", "ABC-1", "--level", "head"])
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

/// The report cases of passing tests with the names `names`, named with a leading space as
/// jest-junit names a top-level test.
fn cases(names: &[&str]) -> String {
    names
        .iter()
        .map(|n| format!("<testcase classname=\"\" name=\" {n}\"/>"))
        .collect()
}

/// How many times the suite command ran.
fn junit_runs(repo: &common::JunitRepo) -> usize {
    std::fs::read_to_string(repo.tools.path().join("runs.log"))
        .unwrap_or_default()
        .lines()
        .count()
}

// AC-19, AC-17
#[test]
fn junit_before_and_after() {
    const TESTS: &str = "__tests__/x.test.ts";
    const OUT: &str = "out/all.xml";
    const SOURCE: &str = "it(\"a::b\", () => {});\n\
                          describe(\"outer\", () => {\n  it(\"inner\", () => {});\n});\n\
                          it(\"keep\", () => {});\n";
    let all = cases(&["a::b", "outer inner", "keep", "c"]);

    // Both pass: the before run is at the Start commit, nothing is lost.
    let repo = junit_fixture(&[(TESTS, SOURCE), (OUT, &all)]);
    let dir = repo.dir();
    let start = sha_of(dir, "HEAD");
    change(
        dir,
        REFACTOR_COMMIT,
        &[("src/index.ts", "export const one = 2;\n")],
    );
    let (code, text) = junit_check(&repo);
    assert_eq!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: pass: 4 passed, 0 failed, 0 ignored"),
        "{text}"
    );
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");
    assert_eq!(junit_runs(&repo), 2, "{text}");

    // The kept result: the second check runs the suite once.
    let (code, text) = junit_check(&repo);
    assert_eq!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(head_of_line(line, &start), Some("suite before: cached: 4 passed"), "{text}");
    assert_eq!(junit_runs(&repo), 3, "{text}");
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");

    // A test case that vanishes with no reason is lost.
    let repo = junit_fixture(&[(TESTS, SOURCE), (OUT, &all)]);
    let dir = repo.dir();
    change(dir, REFACTOR_COMMIT, &[(OUT, &cases(&["a::b", "outer inner", "c"]))]);
    let (code, text) = junit_check(&repo);
    assert_eq!(code, 1, "{text}");
    assert_eq!(line_with(&text, "lost tests: "), Some("lost tests: keep"), "{text}");

    // Test calls that are removed with a Reason are no loss: a name with `::` is one name, and the
    // name of a call in a `describe` joins the titles. A case with no reason is still lost.
    let repo = junit_fixture(&[(TESTS, SOURCE), (OUT, &all)]);
    let dir = repo.dir();
    change(
        dir,
        &format!("{REFACTOR_COMMIT}\n\nhistory: the two tests are covered elsewhere"),
        &[
            (TESTS, "it(\"keep\", () => {});\n"),
            (OUT, &cases(&["keep"])),
        ],
    );
    let (code, text) = junit_check(&repo);
    assert_eq!(code, 1, "{text}");
    // The two calls and the lines around the removed `describe` (the file's support text).
    assert!(text.lines().any(|l| l == "old tests: 3 changed"), "{text}");
    assert_eq!(line_with(&text, "lost tests: "), Some("lost tests: c"), "{text}");
}

// AC-20
#[test]
fn kept_ignored_count() {
    let slow = block(&[("slow", "ignored"), ("fast", "ok")]);
    let f = lost_fixture(&[("out/slow.txt", &slow)]);
    let dir = f.repo.path();
    let start = sha_of(dir, "HEAD");
    change(dir, REFACTOR_COMMIT, &[]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let record = newest_record(dir);
    assert_eq!(record["before"]["cached"], false, "{record}");
    assert_eq!(record["before"]["ignored"], 1, "{record}");

    // The kept result gives the same number.
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let record = newest_record(dir);
    assert_eq!(record["before"]["cached"], true, "{record}");
    assert_eq!(record["before"]["ignored"], 1, "{record}");
    assert_eq!(record["before"]["passed"], 1, "{record}");

    // The second line of the kept file is the number of ignored tests.
    let kept = kept_file(dir, &start);
    let whole = std::fs::read_to_string(&kept).unwrap();
    let lines: Vec<&str> = whole.lines().collect();
    assert_eq!(lines.get(1), Some(&"1"), "{whole}");

    // The old form (no number) and a number changed by hand: not used; the suite runs anew and
    // the file is written again.
    let old_form = format!("{}\n{}\n", lines[0], lines[2..].join("\n"));
    let by_hand = whole.replacen("\n1\n", "\n0\n", 1);
    for (what, text_of) in [("old form", old_form), ("by hand", by_hand)] {
        std::fs::write(&kept, text_of).unwrap();
        let (code, text) = check(&f, &["--level", "head"]);
        assert_eq!(code, 0, "{what}: {text}");
        let record = newest_record(dir);
        assert_eq!(record["before"]["cached"], false, "{what}: {record}");
        assert_eq!(record["before"]["ignored"], 1, "{what}: {record}");
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), whole, "{what}: kept again");
    }
}

/// The newest record of `runs.jsonl` of ABC-1.
fn newest_record(dir: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/runs.jsonl")).unwrap();
    serde_json::from_str(text.lines().last().expect("a record")).unwrap()
}

// AC-20
#[test]
fn record_fields() {
    use serde_json::json;

    // A pass: the before run, no Lost test, no changed old test.
    let f = fixture(ONE_STEP, "", &[]);
    let dir = f.repo.path();
    let start = sha_of(dir, "HEAD");
    change(dir, REFACTOR_COMMIT, &[]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let record = newest_record(dir);
    assert_eq!(record["kind"], "check", "{record}");
    assert_eq!(record["result"], "pass", "{record}");
    assert_eq!(
        record["before"],
        json!({"commit": start, "outcome": "pass", "passed": 1, "failed": 0, "ignored": 0, "cached": false}),
        "{record}"
    );
    assert_eq!(record["lost"], json!([]), "{record}");
    assert_eq!(record["old_tests"], json!({"changed": 0, "unexplained": 0}), "{record}");

    // A kept result: the same fields with `cached`.
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let record = newest_record(dir);
    assert_eq!(
        record["before"],
        json!({"commit": start, "outcome": "cached", "passed": 1, "failed": 0, "ignored": 0, "cached": true}),
        "{record}"
    );
    assert_eq!(record["lost"], json!([]), "{record}");

    // A failing before run: its counts, and no `lost` because nothing was compared.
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
    let record = newest_record(dir);
    assert_eq!(record["result"], "fail", "{record}");
    assert_eq!(
        record["before"],
        json!({"commit": start, "outcome": "fail", "passed": 1, "failed": 1, "ignored": 0, "cached": false}),
        "{record}"
    );
    assert!(record.get("lost").is_none(), "{record}");
    assert_eq!(record["old_tests"], json!({"changed": 0, "unexplained": 0}), "{record}");

    // A Lost test: its Run name is in `lost`.
    let b = block(&[("m::b_two", "ok")]);
    let f = lost_fixture(&[("out/b.txt", &b)]);
    let dir = f.repo.path();
    change(dir, REFACTOR_COMMIT, &[("out/b.txt", &block(&[]))]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    let record = newest_record(dir);
    assert_eq!(record["before"]["outcome"], "pass", "{record}");
    assert_eq!(record["lost"], json!(["b_two"]), "{record}");

    // A changed old test: with a Reason it is counted, with no Reason it is counted as failing.
    let starts = block(&[("starts", "ok")]);
    let changed = BASIC.replace("(1, 1), 2", "(2, 2), 4");
    let f = lost_fixture(&[("out/basic.txt", &starts)]);
    let dir = f.repo.path();
    change(
        dir,
        &format!("{REFACTOR_COMMIT}\n\nhistory: the sum is another one"),
        &[("crates/tiny/tests/basic.rs", &changed)],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let record = newest_record(dir);
    assert_eq!(record["old_tests"], json!({"changed": 1, "unexplained": 0}), "{record}");
    let f = lost_fixture(&[("out/basic.txt", &starts)]);
    let dir = f.repo.path();
    change(dir, REFACTOR_COMMIT, &[("crates/tiny/tests/basic.rs", &changed)]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_ne!(code, 0, "{text}");
    let record = newest_record(dir);
    assert_eq!(record["old_tests"], json!({"changed": 1, "unexplained": 1}), "{record}");

    // A ticket whose steps have no Refactor commit has no before run and no `before` field.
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
    let record = newest_record(dir);
    assert!(record.get("before").is_none() && record.get("lost").is_none(), "{record}");
}

// AC-20
#[test]
fn record_names_the_kind() {
    // A pass: the record names the kind of the ticket, and `kind` stays the journal kind.
    let f = fixture(ONE_STEP, "", &[]);
    let dir = f.repo.path();
    change(dir, REFACTOR_COMMIT, &[]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let record = newest_record(dir);
    assert_eq!(record["kind"], "check", "{record}");
    assert_eq!(record["ticket_kind"], "refactor", "{record}");

    // A fail: the same field.
    let f = fixture(ONE_STEP, "", &[]);
    let dir = f.repo.path();
    change(
        dir,
        REFACTOR_COMMIT,
        &[("crates/tiny/tests/basic.rs", &BASIC.replace("(1, 1), 2", "(2, 2), 5"))],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_ne!(code, 0, "{text}");
    let record = newest_record(dir);
    assert_eq!(record["result"], "fail", "{record}");
    assert_eq!(record["kind"], "check", "{record}");
    assert_eq!(record["ticket_kind"], "refactor", "{record}");

    // No Refactor commit yet: only a RED and a GREEN commit; the kind is still named.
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
    let record = newest_record(dir);
    assert_eq!(record["ticket_kind"], "refactor", "{record}");

    // A ticket without the kind line: no field. The Frame is written again and confirmed again.
    let f = scaffold("Route: full, auto.\n\n1. Add the function (AC-1).", "", &[]);
    let dir = f.repo.path();
    let plain = FRAME.replace("**Kind:** refactor\n\n", "");
    assert!(!plain.contains("Kind"), "{plain}");
    set_section(dir, "ABC-1", "Description", &plain);
    stapel(dir).args(["ok", "description"]).assert().success();
    commit(dir, "initial");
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
    let record = newest_record(dir);
    assert_eq!(record["kind"], "check", "{record}");
    assert!(record.get("ticket_kind").is_none(), "{record}");
}

/// A check record of ABC-1 at HEAD of `dir` that fails only in the pyramid guard, with the
/// Refactor fields `before`, `lost` and `old_tests` set by `tweak`.
fn pyramid_run(dir: &Path, tweak: impl Fn(&mut serde_json::Value)) -> String {
    let mut record = serde_json::json!({
        "v": 1,
        "kind": "check",
        "id": "run-1",
        "at": "2026-12-01T10:00:00Z",
        "ticket": "ABC-1",
        "head": sha_of(dir, "HEAD"),
        "result": "fail",
        "level": "head",
        "steps": [],
        "suite": {"outcome": "pass", "passed": 1, "failed": 0, "ignored": 0},
        "before": {"commit": sha_of(dir, "HEAD"), "outcome": "pass", "passed": 1, "failed": 0,
                   "ignored": 0, "cached": false},
        "lost": [],
        "old_tests": {"changed": 1, "unexplained": 0},
        "pyramid": {
            "outcome": "worse",
            "counts": {"unit": 5, "component": 0, "library-api": 0, "system": 5, "e2e": 0},
            "worse": ["unit"],
        },
    });
    tweak(&mut record);
    record.to_string()
}

// AC-28
#[test]
fn not_only_the_pyramid() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n");
    std::fs::write(&toml, text).unwrap();
    common::set_section(dir, "ABC-1", "Description", "### Frame\n\nThe problem.");
    common::set_section(dir, "ABC-1", "Spec", SPEC);
    common::set_section(dir, "ABC-1", "Plan", "Route: full, auto.\n\n1. One (AC-1).\n2. Two (AC-1).");
    common::confirm_sections(dir, "ABC-1");
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "ABC-1: sections"]);

    let action = |tweak: &dyn Fn(&mut serde_json::Value)| -> String {
        std::fs::write(
            dir.join(".stapel/tickets/ABC-1/runs.jsonl"),
            format!("{}\n", pyramid_run(dir, tweak)),
        )
        .unwrap();
        let out = stapel(dir).arg("next").output().unwrap();
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .find(|l| l.starts_with("next: "))
            .unwrap_or_default()
            .to_string()
    };
    let accept = "next: accept-pyramid — stapel pyramid accept ABC-1 --reason \"<text>\"";
    let fix = "next: fix-check — .stapel/tickets/ABC-1/runs.jsonl";

    // The pyramid is worse and nothing else is: a changed old test with a Reason is no fault.
    assert_eq!(action(&|_| {}), accept);

    // Beside it the before run fails, is unverified, or the output was cut.
    for outcome in ["fail", "unverified"] {
        assert_eq!(
            action(&|r| r["before"]["outcome"] = outcome.into()),
            fix,
            "before {outcome}"
        );
    }
    assert_eq!(
        action(&|r| {
            r.as_object_mut().unwrap().remove("lost");
        }),
        fix,
        "not compared"
    );
    // A test is lost.
    assert_eq!(action(&|r| r["lost"] = serde_json::json!(["gone"])), fix, "lost");
    // An old test has no Reason.
    assert_eq!(
        action(&|r| r["old_tests"]["unexplained"] = 1.into()),
        fix,
        "old tests"
    );
}

// AC-13
#[test]
fn members_at_the_start() {
    // A ticket suite whose members differ at the two commits: the before run holds the members of
    // the Start commit, the after run those of the checked commit. The grammar library comes from
    // the fake cargo of the testkit, so no real build starts.
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = stapel_testkit::fake_cargo_path(&scratch.path().join("bin"));
    let rules = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    let rules = std::fs::read_to_string(&rules).unwrap_or_else(|e| panic!("{}: {e}", rules.display()));
    let unit = |names: &[&str]| -> String {
        let tests: String = names
            .iter()
            .map(|n| format!("#[test]\nfn {n}() {{}}\n"))
            .collect();
        format!("{LIB}{tests}")
    };
    let f = scaffold(
        ONE_STEP,
        "[suites.ticket]\nlevels = [\"unit\"]\n",
        &[
            ("crates/tiny/src/lib.rs", &unit(&["u", "v"])),
            (".stapel/config/test-kinds/cargo.toml", &rules),
        ],
    );
    let dir = f.repo.path();
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    // The stand-in names each test after `--exact` as passing; the builds go to the fake cargo.
    let script_path = f._scripts.path().join("cargo");
    let script = std::fs::read_to_string(&script_path).unwrap();
    let exact = "case \" $* \" in\n\
                 *\" --no-run \"*) ;;\n\
                 *\" --exact \"*)\n\
                 S=0; N=0\n\
                 for a in \"$@\"; do\n\
                 if [ \"$S\" = 1 ]; then echo \"test $a ... ok\"; N=$((N+1)); fi\n\
                 if [ \"$a\" = --exact ]; then S=1; fi\n\
                 done\n\
                 echo \"test result: ok. $N passed; 0 failed; 0 ignored; 0 measured\"\n\
                 exit 0 ;;\n\
                 esac\n\
                 exec ";
    assert!(script.contains("exec "), "{script}");
    std::fs::write(&script_path, script.replacen("exec ", exact, 1)).unwrap();
    commit(dir, "initial");
    let start = sha_of(dir, "HEAD");
    change(
        dir,
        REFACTOR_COMMIT,
        &[("crates/tiny/src/lib.rs", &unit(&["u", "v", "w"]))],
    );
    let end = sha_of(dir, "HEAD");

    std::fs::write(&f.log, "").unwrap();
    let out = stapel(dir)
        .args(["check", "ABC-1", "--level", "head"])
        .env("CARGO_BUILD_JOBS", "2")
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: pass: 2 passed, 0 failed, 0 ignored"),
        "{text}"
    );
    assert!(text.lines().any(|l| l == "ticket suite: 3 tests"), "{text}");
    let runs = suite_runs(&f);
    assert_eq!(runs.len(), 2, "{text}");
    assert_eq!(runs[0].0, start, "{text}");
    assert!(runs[0].1.ends_with("--exact u v"), "{}", runs[0].1);
    assert_eq!(runs[1].0, end, "{text}");
    assert!(runs[1].1.ends_with("--exact u v w"), "{}", runs[1].1);
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");
}

// AC-17
#[test]
fn kept_key() {
    let f = fixture(ONE_STEP, "", &[]);
    let dir = f.repo.path();
    let main = branch_of(dir);
    let start = sha_of(dir, "HEAD");
    change(dir, REFACTOR_COMMIT, &[]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert_eq!(suite_runs(&f).len(), 2, "{text}");
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert!(line_with(&text, "suite before: cached: ").is_some(), "{text}");
    assert_eq!(suite_runs(&f).len(), 1, "{text}");

    // Another toolchain: the result is not used, and the new one is kept.
    let real = f._scripts.path().join("real/cargo");
    let script = std::fs::read_to_string(&real).unwrap();
    assert!(script.contains("cargo 0.0.0 (fake)"), "{script}");
    std::fs::write(&real, script.replace("cargo 0.0.0 (fake)", "cargo 0.0.1 (fake)")).unwrap();
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: pass: 1 passed, 0 failed, 0 ignored"),
        "{text}"
    );
    assert_eq!(suite_runs(&f).len(), 2, "{text}");
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert!(line_with(&text, "suite before: cached: ").is_some(), "{text}");
    assert_eq!(suite_runs(&f).len(), 1, "{text}");

    // Another Start commit: the ticket starts after a commit of its own branch.
    commit(dir, "journal");
    git(dir, &["checkout", "-q", "-b", "other", &start]);
    change(dir, "prep", &[]);
    let prep = sha_of(dir, "HEAD");
    change(dir, REFACTOR_COMMIT, &[]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &prep),
        Some("suite before: pass: 1 passed, 0 failed, 0 ignored"),
        "{text}"
    );
    assert_eq!(suite_runs(&f).len(), 2, "{text}");
    commit(dir, "journal");
    git(dir, &["checkout", "-q", &main]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(head_of_line(line, &start), Some("suite before: cached: 1 passed"), "{text}");
    assert_eq!(suite_runs(&f).len(), 1, "{text}");

    // A second ticket with the same Start commit uses the kept result: the key names no ticket.
    commit(dir, "journal");
    git(dir, &["checkout", "-q", "-b", "second", &start]);
    // `stapel new` makes the branch and the worktree of the ticket from the commit it is run at.
    stapel(dir).args(["new", "Second"]).assert().success();
    let wt = dir.join(".claude/worktrees/ABC-2");
    set_section(&wt, "ABC-2", "Description", FRAME);
    set_section(&wt, "ABC-2", "Spec", SPEC);
    set_section(&wt, "ABC-2", "Design", "The design.");
    set_section(&wt, "ABC-2", "Proof", "The proof.");
    set_section(&wt, "ABC-2", "Plan", ONE_STEP);
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(&wt).args(["ok", "ABC-2", s]).assert().success();
    }
    commit(&wt, "ABC-2: the ticket");
    change(&wt, "ABC-2 step 1 refactor: split the add function", &[]);
    std::fs::write(&f.log, "").unwrap();
    let out = stapel(&wt)
        .args(["check", "ABC-2", "--level", "head"])
        .env("CARGO_BUILD_JOBS", "2")
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(head_of_line(line, &start), Some("suite before: cached: 1 passed"), "{text}");
    assert_eq!(suite_runs(&f).len(), 1, "{text}");
}

// AC-13
#[test]
fn rules_of_the_checked_commit() {
    // The ticket adds, removes or changes `[suites.ticket]`: both runs take the table and the kinds
    // of the checked commit, so no test is called lost. The unit test `u` is in src, the test
    // `starts` is in tests/.
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = stapel_testkit::fake_cargo_path(&scratch.path().join("bin"));
    let rules = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    let rules = std::fs::read_to_string(&rules).unwrap_or_else(|e| panic!("{}: {e}", rules.display()));
    let lib = format!("{LIB}#[test]\nfn u() {{}}\n");
    // Runs one case: the table text at the Start commit and at the checked one. Gives the check
    // output, the Start commit, the checked commit and the suite runs.
    let run_case = |first: &str, last: &str| -> (String, String, String, Vec<(String, String)>) {
        let f = scaffold(
            ONE_STEP,
            first,
            &[
                ("crates/tiny/src/lib.rs", &lib),
                (".stapel/config/test-kinds/cargo.toml", &rules),
            ],
        );
        let dir = f.repo.path();
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        // The stand-in names each test after `--exact` as passing, and prints both tests for a
        // run of the whole workspace; the builds go to the fake cargo.
        let script_path = f._scripts.path().join("cargo");
        let script = std::fs::read_to_string(&script_path).unwrap();
        let named = "case \" $* \" in\n\
                     *\" --no-run \"*) ;;\n\
                     *\" --exact \"*)\n\
                     S=0; N=0\n\
                     for a in \"$@\"; do\n\
                     if [ \"$S\" = 1 ]; then echo \"test $a ... ok\"; N=$((N+1)); fi\n\
                     if [ \"$a\" = --exact ]; then S=1; fi\n\
                     done\n\
                     echo \"test result: ok. $N passed; 0 failed; 0 ignored; 0 measured\"\n\
                     exit 0 ;;\n\
                     *\" --workspace \"*)\n\
                     echo \"test u ... ok\"; echo \"test starts ... ok\"\n\
                     echo \"test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured\"\n\
                     exit 0 ;;\n\
                     esac\n\
                     exec ";
        assert!(script.contains("exec "), "{script}");
        std::fs::write(&script_path, script.replacen("exec ", named, 1)).unwrap();
        commit(dir, "initial");
        let start = sha_of(dir, "HEAD");
        let toml = dir.join(".stapel/stapel.toml");
        let text = std::fs::read_to_string(&toml).unwrap();
        assert!(text.contains(first), "no table text in: {text}");
        let changed = if first.is_empty() {
            format!("{text}{last}")
        } else {
            text.replacen(first, last, 1)
        };
        change(
            dir,
            REFACTOR_COMMIT,
            &[
                (".stapel/stapel.toml", &changed),
                ("crates/tiny/src/lib.rs", &format!("{lib}// changed\n")),
            ],
        );
        let end = sha_of(dir, "HEAD");
        std::fs::write(&f.log, "").unwrap();
        let out = stapel(dir)
            .args(["check", "ABC-1", "--level", "head"])
            .env("CARGO_BUILD_JOBS", "2")
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.code(), Some(0), "{text}");
        (text, start, end, suite_runs(&f))
    };
    let unit = "\n[suites.ticket]\nlevels = [\"unit\"]\n";
    let api = "\n[suites.ticket]\nlevels = [\"library-api\"]\n";

    // The ticket adds the table: the before run has only the members of the new table.
    let (text, start, end, runs) = run_case("", unit);
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: pass: 1 passed, 0 failed, 0 ignored"),
        "{text}"
    );
    assert!(text.lines().any(|l| l == "ticket suite: 1 tests"), "{text}");
    assert_eq!(runs.len(), 2, "{text}");
    assert_eq!((runs[0].0.as_str(), runs[1].0.as_str()), (start.as_str(), end.as_str()), "{text}");
    assert!(runs[0].1.ends_with("--exact u"), "{}", runs[0].1);
    assert!(runs[1].1.ends_with("--exact u"), "{}", runs[1].1);
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");

    // The ticket removes the table: both runs have the whole suite.
    let (text, start, _end, runs) = run_case(unit, "");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: pass: 2 passed, 0 failed, 0 ignored"),
        "{text}"
    );
    assert!(line_with(&text, "ticket suite: ").is_none(), "{text}");
    assert_eq!(runs.len(), 2, "{text}");
    assert!(!runs[0].1.contains("--exact"), "{}", runs[0].1);
    assert!(!runs[1].1.contains("--exact"), "{}", runs[1].1);
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");

    // The ticket changes the levels of the table: both runs have the new members.
    let (text, start, _end, runs) = run_case(unit, api);
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: pass: 1 passed, 0 failed, 0 ignored"),
        "{text}"
    );
    assert!(text.lines().any(|l| l == "ticket suite: 1 tests"), "{text}");
    assert_eq!(runs.len(), 2, "{text}");
    assert!(runs[0].1.ends_with("--exact starts"), "{}", runs[0].1);
    assert!(runs[1].1.ends_with("--exact starts"), "{}", runs[1].1);
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");
}

// AC-14
#[test]
fn one_limit_for_both_runs() {
    // Each suite run sleeps 6 s, inside the limit of 10 s; the two together are not. The limit
    // holds for both runs together, so the check does not pass.
    let slow = format!("// fake: sleeps 6\n{BASIC}");
    let f = scaffold(ONE_STEP, "", &[("crates/tiny/tests/basic.rs", &slow)]);
    let dir = f.repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml)
        .unwrap()
        .replace("timeout_secs = 3600", "timeout_secs = 10");
    assert!(text.contains("timeout_secs = 10"), "{text}");
    std::fs::write(&toml, text).unwrap();
    commit(dir, "initial");
    change(dir, REFACTOR_COMMIT, &[]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_ne!(code, 0, "{text}");
    assert!(
        text.lines()
            .any(|l| l.contains("the time limit of 10 s for the check ran out")),
        "{text}"
    );
    assert!(!text.lines().any(|l| l == "result: pass"), "{text}");
}

// AC-16
#[test]
fn explained_by_count() {
    // Two tests with one Run name in two packages: an explained one does not hide the loss of the
    // other.
    const SAME_A: &str = "#[test]\nfn same() {\n    assert_eq!(tiny::add(1, 1), 2);\n}\n";
    const SAME_B: &str = "#[test]\nfn same() {\n    assert_eq!(tiny::add(2, 2), 4);\n}\n";
    let one = block(&[("a::same", "ok")]);
    let two = block(&[("b::same", "ok")]);
    let files = [
        ("crates/tiny/tests/a.rs", SAME_A),
        ("crates/tiny/tests/b.rs", SAME_B),
        ("out/one.txt", one.as_str()),
        ("out/two.txt", two.as_str()),
    ];
    let reason = format!("{REFACTOR_COMMIT}\n\nhistory: the test has a better name");

    // One is renamed with a Reason, the other is gone: the name is lost.
    let f = lost_fixture(&files);
    let dir = f.repo.path();
    change(
        dir,
        &reason,
        &[
            ("crates/tiny/tests/a.rs", &SAME_A.replace("same", "other")),
            ("out/one.txt", &block(&[("a::other", "ok")])),
            ("out/two.txt", &block(&[])),
        ],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    assert_eq!(line_with(&text, "lost tests: "), Some("lost tests: same"), "{text}");

    // The other one is still there: nothing is lost.
    let f = lost_fixture(&files);
    let dir = f.repo.path();
    change(
        dir,
        &reason,
        &[
            ("crates/tiny/tests/a.rs", &SAME_A.replace("same", "other")),
            ("out/one.txt", &block(&[("a::other", "ok")])),
        ],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");

    // One test changed in two commits counts once: the other one that is gone is lost.
    let f = lost_fixture(&files);
    let dir = f.repo.path();
    change(
        dir,
        &reason,
        &[
            ("crates/tiny/tests/a.rs", &SAME_A.replace("1, 1", "0, 2")),
        ],
    );
    change(
        dir,
        &reason,
        &[
            ("crates/tiny/tests/a.rs", &SAME_A.replace("same", "other")),
            ("out/one.txt", &block(&[("a::other", "ok")])),
            ("out/two.txt", &block(&[])),
        ],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    assert_eq!(line_with(&text, "lost tests: "), Some("lost tests: same"), "{text}");
}

// AC-20
#[test]
fn record_without_a_run() {
    // The level `steps` makes no before run: `commit` stands in the record and is null.
    let f = fixture(ONE_STEP, "", &[]);
    let dir = f.repo.path();
    change(dir, REFACTOR_COMMIT, &[]);
    let (_, text) = check(&f, &["--level", "steps"]);
    let record = newest_record(dir);
    assert_eq!(record["kind"], "check", "{record}\n{text}");
    let before = record.get("before").unwrap_or_else(|| panic!("no before: {record}\n{text}"));
    let object = before.as_object().unwrap_or_else(|| panic!("not an object: {record}"));
    assert!(object.contains_key("commit"), "{record}");
    assert!(object["commit"].is_null(), "{record}");
    for key in ["outcome", "passed", "failed", "ignored", "cached"] {
        assert!(object.contains_key(key), "{key}: {record}");
    }
}

// AC-30
#[test]
fn after_must_pass() {
    // The before run passes in each case; the after run does not. Each case prints the line
    // `lost tests: not compared` and never `lost tests: none`, and fails.
    fn assert_not_compared(f: &Fixture, start: &str) {
        let (code, text) = check(f, &["--level", "head"]);
        assert_ne!(code, 0, "{text}");
        let line = line_with(&text, "suite before: ")
            .unwrap_or_else(|| panic!("no before line: {text}"));
        let head = head_of_line(line, start).unwrap_or_else(|| panic!("not at the start: {line}"));
        assert!(
            head.starts_with("suite before: pass") || head.starts_with("suite before: cached"),
            "{text}"
        );
        assert!(text.lines().any(|l| l == "lost tests: not compared"), "{text}");
        assert!(!text.contains("lost tests: none"), "{text}");
        assert!(!text.lines().any(|l| l == "result: pass"), "{text}");
    }

    // A test fails in the after run.
    let passing = block(&[("old::a_one", "ok")]);
    let f = lost_fixture(&[("out/a.txt", &passing)]);
    let dir = f.repo.path();
    let start = sha_of(dir, "HEAD");
    change(
        dir,
        REFACTOR_COMMIT,
        &[("out/a.txt", &block(&[("old::a_one", "FAILED")]))],
    );
    assert_not_compared(&f, &start);

    // The workspace does not compile in the after run.
    let f = fixture(ONE_STEP, "", &[]);
    let dir = f.repo.path();
    let start = sha_of(dir, "HEAD");
    change(
        dir,
        REFACTOR_COMMIT,
        &[("crates/tiny/src/lib.rs", "this does not compile\n")],
    );
    assert_not_compared(&f, &start);

    // The output of the after run is cut.
    let a = block(&[("old::a_one", "ok")]);
    let f = lost_fixture(&[("out/a.txt", &a), ("cut.flag", "")]);
    let dir = f.repo.path();
    let start = sha_of(dir, "HEAD");
    change(dir, REFACTOR_COMMIT, &[("cut.flag", "x")]);
    assert_not_compared(&f, &start);
}

// AC-17
#[test]
fn kept_key_parts() {
    // At one Start commit: another selection of the ticket suite, and under junit another command,
    // each starts the before run anew and keeps its own result.
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = stapel_testkit::fake_cargo_path(&scratch.path().join("bin"));
    let rules = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    let rules = std::fs::read_to_string(&rules).unwrap_or_else(|e| panic!("{}: {e}", rules.display()));
    let lib = format!("{LIB}#[test]\nfn u() {{}}\n");
    let f = scaffold(
        ONE_STEP,
        "",
        &[
            ("crates/tiny/src/lib.rs", &lib),
            (".stapel/config/test-kinds/cargo.toml", &rules),
        ],
    );
    let dir = f.repo.path();
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let script_path = f._scripts.path().join("cargo");
    let script = std::fs::read_to_string(&script_path).unwrap();
    let named = "case \" $* \" in\n\
                 *\" --no-run \"*) ;;\n\
                 *\" --exact \"*)\n\
                 S=0; N=0\n\
                 for a in \"$@\"; do\n\
                 if [ \"$S\" = 1 ]; then echo \"test $a ... ok\"; N=$((N+1)); fi\n\
                 if [ \"$a\" = --exact ]; then S=1; fi\n\
                 done\n\
                 echo \"test result: ok. $N passed; 0 failed; 0 ignored; 0 measured\"\n\
                 exit 0 ;;\n\
                 *\" --workspace \"*)\n\
                 echo \"test u ... ok\"; echo \"test starts ... ok\"\n\
                 echo \"test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured\"\n\
                 exit 0 ;;\n\
                 esac\n\
                 exec ";
    assert!(script.contains("exec "), "{script}");
    std::fs::write(&script_path, script.replacen("exec ", named, 1)).unwrap();
    commit(dir, "initial");
    let start = sha_of(dir, "HEAD");
    let toml = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&toml).unwrap();
    let unit = "\n[suites.ticket]\nlevels = [\"unit\"]\n";
    let api = "\n[suites.ticket]\nlevels = [\"library-api\"]\n";
    let run_check = || -> String {
        std::fs::write(&f.log, "").unwrap();
        let out = stapel(dir)
            .args(["check", "ABC-1", "--level", "head"])
            .env("CARGO_BUILD_JOBS", "2")
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.code(), Some(0), "{text}");
        text
    };

    // The table `unit`: the before run has the member `u`; the second check uses it again.
    change(
        dir,
        REFACTOR_COMMIT,
        &[
            (".stapel/stapel.toml", &format!("{base}{unit}")),
            ("crates/tiny/src/lib.rs", &format!("{lib}// changed\n")),
        ],
    );
    let text = run_check();
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: pass: 1 passed, 0 failed, 0 ignored"),
        "{text}"
    );
    let runs = suite_runs(&f);
    assert_eq!(runs.len(), 2, "{text}");
    assert!(runs[0].1.ends_with("--exact u"), "{}", runs[0].1);
    let text = run_check();
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(head_of_line(line, &start), Some("suite before: cached: 1 passed"), "{text}");
    assert_eq!(suite_runs(&f).len(), 1, "{text}");

    // Another selection at the same Start commit: the before run starts anew, with the new member.
    change(dir, "ABC-1: another table", &[(".stapel/stapel.toml", &format!("{base}{api}"))]);
    let text = run_check();
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: pass: 1 passed, 0 failed, 0 ignored"),
        "{text}"
    );
    let runs = suite_runs(&f);
    assert_eq!(runs.len(), 2, "{text}");
    assert!(runs[0].1.ends_with("--exact starts"), "{}", runs[0].1);
    let text = run_check();
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(head_of_line(line, &start), Some("suite before: cached: 1 passed"), "{text}");
    assert_eq!(suite_runs(&f).len(), 1, "{text}");

    // Under junit: another command at the same Start commit starts the before run anew.
    let all = cases(&["a", "b"]);
    let repo = junit_fixture(&[("out/all.xml", &all)]);
    let dir = repo.dir();
    let start = sha_of(dir, "HEAD");
    change(dir, REFACTOR_COMMIT, &[("src/index.ts", "export const one = 2;\n")]);
    let (code, text) = junit_check(&repo);
    assert_eq!(code, 0, "{text}");
    assert_eq!(junit_runs(&repo), 2, "{text}");
    let (code, text) = junit_check(&repo);
    assert_eq!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(head_of_line(line, &start), Some("suite before: cached: 2 passed"), "{text}");
    assert_eq!(junit_runs(&repo), 3, "{text}");
    let first = repo.tools.path().join("report.sh");
    let second = repo.tools.path().join("report2.sh");
    std::fs::write(&second, std::fs::read_to_string(&first).unwrap()).unwrap();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    assert!(text.contains(&first.display().to_string()), "no command in: {text}");
    change(
        dir,
        "ABC-1: another command",
        &[(
            ".stapel/stapel.toml",
            &text.replace(&first.display().to_string(), &second.display().to_string()),
        )],
    );
    let (code, text) = junit_check(&repo);
    assert_eq!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(
        head_of_line(line, &start),
        Some("suite before: pass: 2 passed, 0 failed, 0 ignored"),
        "{text}"
    );
    assert_eq!(junit_runs(&repo), 5, "{text}");
    let (code, text) = junit_check(&repo);
    assert_eq!(code, 0, "{text}");
    let line = line_with(&text, "suite before: ").unwrap_or_else(|| panic!("no before line: {text}"));
    assert_eq!(head_of_line(line, &start), Some("suite before: cached: 2 passed"), "{text}");
    assert_eq!(junit_runs(&repo), 6, "{text}");
}

// AC-16
#[test]
fn edited_test_hides_nothing() {
    // Two tests with one Run name. A test that a commit only edits (still there, still on) takes no
    // result off the before run: the other one that is gone is lost. A test that is switched off takes
    // one off.
    const SAME_A: &str = "#[test]\nfn same() {\n    assert_eq!(tiny::add(1, 1), 2);\n}\n";
    const SAME_B: &str = "#[test]\nfn same() {\n    assert_eq!(tiny::add(2, 2), 4);\n}\n";
    let one = block(&[("a::same", "ok")]);
    let two = block(&[("b::same", "ok")]);
    let files = [
        ("crates/tiny/tests/a.rs", SAME_A),
        ("crates/tiny/tests/b.rs", SAME_B),
        ("out/one.txt", one.as_str()),
        ("out/two.txt", two.as_str()),
    ];
    let reason = format!("{REFACTOR_COMMIT}\n\nhistory: the test is simpler");

    // One is edited and still there, the other is gone: the name is lost.
    let f = lost_fixture(&files);
    let dir = f.repo.path();
    change(
        dir,
        &reason,
        &[
            ("crates/tiny/tests/a.rs", &SAME_A.replace("1, 1", "0, 2")),
            ("out/two.txt", &block(&[])),
        ],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    assert_eq!(line_with(&text, "lost tests: "), Some("lost tests: same"), "{text}");

    // One is switched off by an attribute, the other is there: nothing is lost.
    let f = lost_fixture(&files);
    let dir = f.repo.path();
    change(
        dir,
        &reason,
        &[
            (
                "crates/tiny/tests/a.rs",
                &SAME_A.replace("#[test]\n", "#[test]\n#[ignore]\n"),
            ),
            ("out/one.txt", &block(&[("a::same", "ignored")])),
        ],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");

    // The same under junit: an edited call still there hides nothing.
    const X: &str = "__tests__/x.test.ts";
    const Y: &str = "__tests__/y.test.ts";
    let call = "it(\"same\", () => {});\n";
    let junit_files = [
        (X, call),
        (Y, call),
        ("out/x.xml", &cases(&["same"])),
        ("out/y.xml", &cases(&["same"])),
    ];
    let repo = junit_fixture(&junit_files);
    let dir = repo.dir();
    change(
        dir,
        &reason,
        &[
            (X, "it(\"same\", () => { const a = 1; });\n"),
            ("out/y.xml", ""),
        ],
    );
    let (code, text) = junit_check(&repo);
    assert_eq!(code, 1, "{text}");
    assert_eq!(line_with(&text, "lost tests: "), Some("lost tests: same"), "{text}");

    // A call switched off with `.skip` takes one result off.
    let repo = junit_fixture(&junit_files);
    let dir = repo.dir();
    change(
        dir,
        &reason,
        &[
            (X, "it.skip(\"same\", () => {});\n"),
            ("out/x.xml", ""),
        ],
    );
    let (code, text) = junit_check(&repo);
    assert_eq!(code, 0, "{text}");
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");
}

// AC-16
#[test]
fn live_tests_decide() {
    // Two tests with one Run name, `a::same` and `b::same`. The second one is gone from the after
    // run with no word and its file is not touched; what the first one went through decides whether
    // the name is lost.
    const SAME_A: &str = "#[test]\nfn same() {\n    assert_eq!(tiny::add(1, 1), 2);\n}\n";
    const SAME_B: &str = "#[test]\nfn same() {\n    assert_eq!(tiny::add(2, 2), 4);\n}\n";
    const A: &str = "crates/tiny/tests/a.rs";
    const B: &str = "crates/tiny/tests/b.rs";
    const C: &str = "crates/tiny/tests/c.rs";

    /// A fixture of `start` files, then a commit for each of `steps`, each with a Reason. Gives the exit code and the text of the check.
    fn run(start: &[(&str, &str)], steps: &[&[(&str, &str)]]) -> (i32, String) {
        let f = lost_fixture(start);
        let reason = format!("{REFACTOR_COMMIT}\n\nhistory: the test is simpler");
        for step in steps {
            change(f.repo.path(), &reason, step);
        }
        check(&f, &["--level", "head"])
    }

    let ok = |name: &str| block(&[(name, "ok")]);
    let none = block(&[]);
    let one = ok("a::same");
    let two = ok("b::same");
    let ignored_one = block(&[("a::same", "ignored")]);
    let lost = |code: i32, text: &str| {
        assert_eq!(code, 1, "{text}");
        assert_eq!(line_with(text, "lost tests: "), Some("lost tests: same"), "{text}");
    };

    // The first is ignored before the ticket and removed with a Reason: it explains nothing, the
    // other one is lost.
    let ignored_a = SAME_A.replace("#[test]\n", "#[test]\n#[ignore]\n");
    let (code, text) = run(
        &[(A, &ignored_a), (B, SAME_B), ("out/one.txt", &ignored_one), ("out/two.txt", &two)],
        &[&[(A, ""), ("out/one.txt", &none), ("out/two.txt", &none)]],
    );
    lost(code, &text);

    let start = [(A, SAME_A), (B, SAME_B), ("out/one.txt", one.as_str()), ("out/two.txt", two.as_str())];

    // The first is edited and moved to another file.
    let moved = SAME_A.replace("1, 1", "0, 2");
    let (code, text) = run(
        &start,
        &[&[(A, ""), (C, &moved), ("out/one.txt", &ok("c::same")), ("out/two.txt", &none)]],
    );
    lost(code, &text);

    // The first is edited and moved to another module of its file.
    let inner = format!("mod inner {{\n{}}}\n", SAME_A.replace("1, 1", "0, 2"));
    let (code, text) = run(
        &start,
        &[&[(A, &inner), ("out/one.txt", &ok("a::inner::same")), ("out/two.txt", &none)]],
    );
    lost(code, &text);

    // The first is added by the ticket and removed with a Reason.
    let (code, text) = run(
        &[(B, SAME_B), ("out/two.txt", &two)],
        &[
            &[(A, SAME_A), ("out/one.txt", &one)],
            &[(A, ""), ("out/one.txt", &none), ("out/two.txt", &none)],
        ],
    );
    lost(code, &text);

    // The first is given `#[cfg_attr(miri, ignore)]`: it is still live.
    let miri = SAME_A.replace("#[test]\n", "#[test]\n#[cfg_attr(miri, ignore)]\n");
    let (code, text) = run(&start, &[&[(A, &miri), ("out/two.txt", &none)]]);
    lost(code, &text);

    // The first is given `#[cfg(any())]` and the second is still there: nothing is lost.
    let off = SAME_A.replace("#[test]\n", "#[test]\n#[cfg(any())]\n");
    let (code, text) = run(&start, &[&[(A, &off), ("out/one.txt", &none)]]);
    assert_eq!(code, 0, "{text}");
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");

    // The same under junit with `.todo`.
    const X: &str = "__tests__/x.test.ts";
    const Y: &str = "__tests__/y.test.ts";
    let call = "it(\"same\", () => {});\n";
    let repo = junit_fixture(&[
        (X, call),
        (Y, call),
        ("out/x.xml", &cases(&["same"])),
        ("out/y.xml", &cases(&["same"])),
    ]);
    change(
        repo.dir(),
        &format!("{REFACTOR_COMMIT}\n\nhistory: the test is simpler"),
        &[(X, "it.todo(\"same\");\n"), ("out/x.xml", "")],
    );
    let (code, text) = junit_check(&repo);
    assert_eq!(code, 0, "{text}");
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");
}

// AC-16
#[test]
fn platform_test_is_removed() {
    // A test with `#[cfg(unix)]` that was there before the ticket is live at the Start commit; a
    // `cfg` that the ticket adds switches a test off, and one that was there does not.
    const SAME_A: &str = "#[test]\n#[cfg(unix)]\nfn same() {\n    assert_eq!(tiny::add(1, 1), 2);\n}\n";
    const SAME_B: &str = "#[test]\nfn same() {\n    assert_eq!(tiny::add(2, 2), 4);\n}\n";
    const A: &str = "crates/tiny/tests/a.rs";
    const B: &str = "crates/tiny/tests/b.rs";
    const C: &str = "crates/tiny/tests/c.rs";

    let one = block(&[("a::same", "ok")]);
    let two = block(&[("b::same", "ok")]);
    let none = block(&[]);
    let reason = format!("{REFACTOR_COMMIT}\n\nhistory: the test is simpler");

    // The only test of its name is removed with a Reason: it is not lost.
    let f = lost_fixture(&[(A, SAME_A), ("out/one.txt", &one)]);
    change(f.repo.path(), &reason, &[(A, ""), ("out/one.txt", &none)]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    assert!(text.lines().any(|l| l == "lost tests: none"), "{text}");

    // It is edited and moved to another file beside another test of its name that is gone: lost.
    let f = lost_fixture(&[(A, SAME_A), (B, SAME_B), ("out/one.txt", &one), ("out/two.txt", &two)]);
    let moved = SAME_A.replace("1, 1", "0, 2");
    change(
        f.repo.path(),
        &reason,
        &[
            (A, ""),
            (C, &moved),
            ("out/one.txt", &block(&[("c::same", "ok")])),
            ("out/two.txt", &none),
        ],
    );
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 1, "{text}");
    assert_eq!(line_with(&text, "lost tests: "), Some("lost tests: same"), "{text}");
}

// AC-1 (X1-2): the order of the fields in the text of the last line of `runs.jsonl`, not in the
// parsed object. The order is Design F-2 of STP-86.
#[test]
fn record_order() {
    const ORDER: &[&str] = &[
        "v", "kind", "id", "at", "ticket", "head", "tool", "runner", "cargo", "times", "slot_wait",
        "slowest", "log", "level", "lock", "toolchain", "plan_hash", "suite_exclude", "result",
        "steps", "suite", "project_truncated", "project", "guards_truncated", "guards", "pyramid",
        "ticket_kind", "before", "lost", "old_tests", "target", "history", "history_truncated",
        "end", "steps_truncated",
    ];

    /// The end of the JSON value that starts at `from` (an object or an array), as an index.
    fn span_end(text: &str, from: usize) -> usize {
        let (mut depth, mut in_str, mut escaped) = (0usize, false, false);
        for (i, c) in text[from..].char_indices() {
            if in_str {
                match (escaped, c) {
                    (true, _) => escaped = false,
                    (false, '\\') => escaped = true,
                    (false, '"') => in_str = false,
                    _ => {}
                }
                continue;
            }
            match c {
                '"' => in_str = true,
                '{' | '[' => depth += 1,
                '}' | ']' => {
                    depth -= 1;
                    if depth == 0 {
                        return from + i + 1;
                    }
                }
                _ => {}
            }
        }
        panic!("no end of the value in: {text}");
    }

    /// The names of the fields of the object `text`, in the order of its text.
    fn keys(text: &str) -> Vec<String> {
        assert!(text.starts_with('{') && text.ends_with('}'), "{text}");
        let mut names = Vec::new();
        let mut at = 1;
        while at < text.len() - 1 {
            assert_eq!(&text[at..at + 1], "\"", "a field name at {at} of {text}");
            let close = at + 1 + text[at + 1..].find('"').expect("a name");
            names.push(text[at + 1..close].to_string());
            assert_eq!(&text[close + 1..close + 2], ":", "{text}");
            let value = close + 2;
            let end = match text.as_bytes()[value] {
                b'{' | b'[' => span_end(text, value),
                b'"' => {
                    let mut i = value + 1;
                    while text.as_bytes()[i] != b'"' {
                        i += if text.as_bytes()[i] == b'\\' { 2 } else { 1 };
                    }
                    i + 1
                }
                _ => value + text[value..].find([',', '}']).expect("an end"),
            };
            at = end + 1;
        }
        names
    }

    /// The text of the object that is the value of `name` in the object `text`.
    fn object_of<'a>(text: &'a str, name: &str) -> &'a str {
        let key = format!("\"{name}\":{{");
        let from = text.find(&key).unwrap_or_else(|| panic!("no {name} in: {text}")) + key.len() - 1;
        &text[from..span_end(text, from)]
    }

    fn last_line(dir: &Path) -> String {
        let text = std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/runs.jsonl")).unwrap();
        text.lines().last().expect("a record").to_string()
    }

    /// The names of the record in the order of `ORDER`, and the names that the record has.
    fn in_order(line: &str, must: &[&str]) -> Vec<String> {
        let names = keys(line);
        for name in must {
            assert!(names.iter().any(|n| n == name), "no {name} in: {line}");
        }
        for name in &names {
            assert!(ORDER.contains(&name.as_str()), "a field {name} is not in Design F-2: {line}");
        }
        let expected: Vec<String> = ORDER
            .iter()
            .filter(|o| names.iter().any(|n| n == *o))
            .map(|o| o.to_string())
            .collect();
        assert_eq!(names, expected, "{line}");
        names
    }

    // Case 1: a refactor ticket with a before run, a lost list and the old tests.
    let f = fixture(ONE_STEP, "", &[]);
    let dir = f.repo.path();
    change(dir, REFACTOR_COMMIT, &[]);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let line = last_line(dir);
    let names = in_order(&line, &["ticket_kind", "before", "lost", "old_tests", "steps", "suite"]);
    assert!(names.iter().any(|n| n == "cargo"), "{line}");
    assert!(!names.iter().any(|n| n.ends_with("_truncated")), "{line}");
    assert_eq!(
        keys(object_of(&line, "before")),
        ["outcome", "passed", "failed", "ignored", "cached", "commit"],
        "{line}"
    );
    assert_eq!(
        keys(object_of(&line, "old_tests")),
        ["changed", "unexplained"],
        "{line}"
    );

    // Case 2: past the limits: 21 project commands, 21 guards, 21 history entries and 201 steps.
    let mut extra = format!(
        "project = [{}]\n",
        (0..21).map(|i| format!("'true # {i}'")).collect::<Vec<_>>().join(", ")
    );
    extra.push_str("\n[guards]\ndir = \"guards\"\n");
    for i in 0..21 {
        extra.push_str(&format!(
            "\n[[guards.check]]\nname = \"g{i}\"\ncommand = 'true'\n"
        ));
    }
    let mut plan = String::from("Route: full, auto.\n");
    for n in 1..=201 {
        plan.push_str(&format!("\n{n}. Refactor: part {n} (AC-1)."));
    }
    let f = fixture(&plan, &extra, &[]);
    let dir = f.repo.path();
    for n in 1..=201 {
        let subject = if n <= 21 {
            format!("ABC-1 step {n} refactor: part {n}\n\nhistory: reason {n}")
        } else {
            format!("ABC-1 step {n} refactor: part {n}")
        };
        change(dir, &subject, &[]);
    }
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let line = last_line(dir);
    let names = in_order(
        &line,
        &[
            "project_truncated",
            "project",
            "guards_truncated",
            "guards",
            "ticket_kind",
            "before",
            "lost",
            "old_tests",
            "history",
            "history_truncated",
            "steps_truncated",
        ],
    );
    assert_eq!(names.last().map(String::as_str), Some("steps_truncated"), "{line}");
}

// AC-22 (X2-6, R2-1): the order of the fields that `record_order` does not put side by side:
// `pyramid` before `ticket_kind`, `history` before `end`, `end` before each `_truncated` field that
// a closed ticket can have, and the fields of a Refactor record under junit.
#[test]
fn record_order_of_rare_fields() {
    const ORDER: &[&str] = &[
        "v", "kind", "id", "at", "ticket", "head", "tool", "runner", "cargo", "times", "slot_wait",
        "slowest", "log", "level", "lock", "toolchain", "plan_hash", "suite_exclude", "result",
        "steps", "suite", "project_truncated", "project", "guards_truncated", "guards", "pyramid",
        "ticket_kind", "before", "lost", "old_tests", "target", "history", "history_truncated",
        "end", "steps_truncated",
    ];

    /// The end of the JSON value that starts at `from` (an object or an array), as an index.
    fn span_end(text: &str, from: usize) -> usize {
        let (mut depth, mut in_str, mut escaped) = (0usize, false, false);
        for (i, c) in text[from..].char_indices() {
            if in_str {
                match (escaped, c) {
                    (true, _) => escaped = false,
                    (false, '\\') => escaped = true,
                    (false, '"') => in_str = false,
                    _ => {}
                }
                continue;
            }
            match c {
                '"' => in_str = true,
                '{' | '[' => depth += 1,
                '}' | ']' => {
                    depth -= 1;
                    if depth == 0 {
                        return from + i + 1;
                    }
                }
                _ => {}
            }
        }
        panic!("no end of the value in: {text}");
    }

    /// The names of the fields of the object `text`, in the order of its text.
    fn keys(text: &str) -> Vec<String> {
        assert!(text.starts_with('{') && text.ends_with('}'), "{text}");
        let mut names = Vec::new();
        let mut at = 1;
        while at < text.len() - 1 {
            assert_eq!(&text[at..at + 1], "\"", "a field name at {at} of {text}");
            let close = at + 1 + text[at + 1..].find('"').expect("a name");
            names.push(text[at + 1..close].to_string());
            assert_eq!(&text[close + 1..close + 2], ":", "{text}");
            let value = close + 2;
            let end = match text.as_bytes()[value] {
                b'{' | b'[' => span_end(text, value),
                b'"' => {
                    let mut i = value + 1;
                    while text.as_bytes()[i] != b'"' {
                        i += if text.as_bytes()[i] == b'\\' { 2 } else { 1 };
                    }
                    i + 1
                }
                _ => value + text[value..].find([',', '}']).expect("an end"),
            };
            at = end + 1;
        }
        names
    }

    fn last_line(dir: &Path) -> String {
        let text = std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/runs.jsonl")).unwrap();
        text.lines().last().expect("a record").to_string()
    }

    /// The fields of the record in the order of `ORDER`; the record must have the fields `must`.
    fn in_order(line: &str, must: &[&str]) -> Vec<String> {
        let names = keys(line);
        for name in must {
            assert!(names.iter().any(|n| n == name), "no {name} in: {line}");
        }
        for name in &names {
            assert!(ORDER.contains(&name.as_str()), "a field {name} is not in Design F-2: {line}");
        }
        let expected: Vec<String> = ORDER
            .iter()
            .filter(|o| names.iter().any(|n| n == *o))
            .map(|o| o.to_string())
            .collect();
        assert_eq!(names, expected, "{line}");
        names
    }

    /// Closes ABC-1 in `dir` with a commit, as `stapel close` leaves `state.json`.
    fn close(dir: &Path) {
        let mut state = common::state_json(dir, "ABC-1");
        state["closed"] =
            serde_json::json!({"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"});
        write(
            dir,
            ".stapel/tickets/ABC-1/state.json",
            &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
        );
        commit(dir, "ABC-1: close");
    }

    // Case 1: the pyramid guard beside `ticket_kind`, and `history` beside `end` of a closed ticket.
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = stapel_testkit::fake_cargo_path(&scratch.path().join("bin"));
    let rules = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    let rules = std::fs::read_to_string(&rules).unwrap_or_else(|e| panic!("{}: {e}", rules.display()));
    let f = scaffold(
        ONE_STEP,
        "\n[guards]\ndir = \"guards\"\n\n[pyramid.target]\nunit = [0, 100]\n",
        &[(".stapel/config/test-kinds/cargo.toml", &rules)],
    );
    let dir = f.repo.path();
    common::build_grammar(dir, &path, &home);
    commit(dir, "initial");
    change(
        dir,
        &format!("{REFACTOR_COMMIT}\n\nhistory: the split is a tidy"),
        &[],
    );
    close(dir);
    std::fs::write(&f.log, "").unwrap();
    let out = stapel(dir)
        .args(["check", "ABC-1", "--level", "head"])
        .env("CARGO_BUILD_JOBS", "2")
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{text}");
    let line = last_line(dir);
    let names = in_order(&line, &["pyramid", "ticket_kind", "history", "end"]);
    assert_eq!(names.last().map(String::as_str), Some("end"), "{line}");

    // Case 2: a closed ticket past the limits: `end` stands before `steps_truncated` and after
    // `history_truncated`; `project_truncated` and `guards_truncated` stand far before it.
    let mut extra = format!(
        "project = [{}]\n",
        (0..21).map(|i| format!("'true # {i}'")).collect::<Vec<_>>().join(", ")
    );
    extra.push_str("\n[guards]\ndir = \"guards\"\n");
    for i in 0..21 {
        extra.push_str(&format!(
            "\n[[guards.check]]\nname = \"g{i}\"\ncommand = 'true'\n"
        ));
    }
    let mut plan = String::from("Route: full, auto.\n");
    for n in 1..=201 {
        plan.push_str(&format!("\n{n}. Refactor: part {n} (AC-1)."));
    }
    let f = fixture(&plan, &extra, &[]);
    let dir = f.repo.path();
    for n in 1..=201 {
        let subject = if n <= 21 {
            format!("ABC-1 step {n} refactor: part {n}\n\nhistory: reason {n}")
        } else {
            format!("ABC-1 step {n} refactor: part {n}")
        };
        change(dir, &subject, &[]);
    }
    close(dir);
    let (code, text) = check(&f, &["--level", "head"]);
    assert_eq!(code, 0, "{text}");
    let line = last_line(dir);
    let names = in_order(
        &line,
        &[
            "project_truncated",
            "guards_truncated",
            "ticket_kind",
            "history",
            "history_truncated",
            "end",
            "steps_truncated",
        ],
    );
    assert_eq!(&names[names.len() - 3..], ["history_truncated", "end", "steps_truncated"], "{line}");

    // Case 3: the record of a Refactor ticket under junit.
    let repo = junit_fixture(&[
        ("__tests__/x.test.ts", "it(\"keep\", () => {});\n"),
        ("out/all.xml", &cases(&["keep"])),
    ]);
    change(
        repo.dir(),
        &format!("{REFACTOR_COMMIT}\n\nhistory: the split is a tidy"),
        &[("src/index.ts", "export const one = 2;\n")],
    );
    let (code, text) = junit_check(&repo);
    assert_eq!(code, 0, "{text}");
    let line = last_line(repo.dir());
    let names = in_order(&line, &["runner", "ticket_kind", "before", "lost", "old_tests", "history"]);
    assert!(!names.iter().any(|n| n == "cargo"), "{line}");
}
