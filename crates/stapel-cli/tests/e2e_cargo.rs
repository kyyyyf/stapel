//! STP-65: three e2e tests that run the built `stapel` with the real cargo on a toy cargo project in a
//! temporary folder. Only the grammar library is built with a fake cargo (as `pyramid_guard.rs` does), so
//! the real cargo never builds a grammar. The tests share one lock and run one at a time.

mod common;

use common::{git_in, read, set_section, stapel};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

static LOCK: Mutex<()> = Mutex::new(());

/// The toy project: a git repository with one cargo package that has no dependency, `.stapel/` written by
/// `stapel init`, the ticket ABC-1 with confirmed sections, and the built grammar library.
struct Toy {
    repo: tempfile::TempDir,
    scratch: tempfile::TempDir,
}

impl Toy {
    fn dir(&self) -> &Path {
        self.repo.path()
    }

    /// `stapel` in the toy project with the real cargo of `PATH`, the `HOME` and `CARGO_HOME` of this test
    /// process and a target folder of the temporary folder. `STAPEL_CARGO_LOCK_HELD` stays as it is, so the
    /// nested run takes no extra slot.
    fn run(&self) -> assert_cmd::Command {
        let mut cmd = stapel(self.dir());
        cmd.env("CARGO_TARGET_DIR", self.scratch.path().join("target"));
        cmd
    }
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn commit(dir: &Path, message: &str) {
    git_in(dir, &["add", "-A"]);
    git_in(
        dir,
        &[
            "-c",
            "user.name=test-user",
            "-c",
            "user.email=test-user.invalid",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            message,
        ],
    );
}

use stapel_testkit::fake_cargo_path;

const LIB_ONE: &str = "pub fn two() -> i32 {\n    1\n}\n";
const LIB_TWO: &str = "pub fn two() -> i32 {\n    2\n}\n";
const TEST_TWO: &str = "// stapel: level=unit technique=golden\n#[test]\nfn two_is_two() {\n    assert_eq!(toy::two(), 2);\n}\n";

/// A toy project at its base commit, with `extra` appended to `stapel.toml`; the grammar library is built.
fn toy(extra: &str) -> Toy {
    let repo = common::git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let dir = repo.path();
    git_in(dir, &["config", "user.email", "test-user.invalid"]);
    write(
        dir,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/toy\"]\nresolver = \"2\"\n",
    );
    write(
        dir,
        "crates/toy/Cargo.toml",
        "[package]\nname = \"toy\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "crates/toy/src/lib.rs", LIB_ONE);
    write(
        dir,
        "Cargo.lock",
        "version = 3\n\n[[package]]\nname = \"toy\"\nversion = \"0.1.0\"\n",
    );
    write(dir, ".gitignore", "/target\n");
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    stapel(dir).args(["new", "First"]).assert().success();
    for (title, body) in [
        ("Spec", "The spec."),
        ("Design", "The design."),
        ("Proof", "The proof."),
    ] {
        set_section(dir, "ABC-1", title, body);
    }
    common::confirm_sections(dir, "ABC-1");
    let mut config = read(dir, ".stapel/stapel.toml");
    config.push('\n');
    config.push_str(extra);
    write(dir, ".stapel/stapel.toml", &config);
    commit(dir, "initial");

    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let out = stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", path)
        .env("HOME", &home)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "grammar build failed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Toy { repo, scratch }
}

/// The newest check record of ticket ABC-1.
fn last_check(dir: &Path) -> serde_json::Value {
    let text = read(dir, ".stapel/tickets/ABC-1/runs.jsonl");
    let line = text
        .lines()
        .rfind(|l| l.contains("\"kind\":\"check\""))
        .unwrap_or_else(|| panic!("no check record: {text}"));
    serde_json::from_str(line).unwrap()
}

// AC-4: a RED/GREEN pair passes the check with the real cargo.
// stapel: level=e2e
#[test]
fn check_passes_on_real_cargo() {
    let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let toy = toy("");
    let dir = toy.dir();
    write(dir, "crates/toy/tests/toy.rs", TEST_TWO);
    commit(dir, "ABC-1 step 1 RED: two is two");
    write(dir, "crates/toy/src/lib.rs", LIB_TWO);
    commit(dir, "ABC-1 step 1 GREEN: two");
    let out = toy.run().args(["check", "ABC-1"]).output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert_eq!(last_check(dir)["result"], "pass", "{text}");
}

// AC-5: a test that passes at its RED commit fails the check with `no-red`.
// stapel: level=e2e
#[test]
fn check_fails_on_real_cargo() {
    let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let toy = toy("");
    let dir = toy.dir();
    write(dir, "crates/toy/src/lib.rs", LIB_TWO);
    commit(dir, "ABC-1: two exists");
    write(dir, "crates/toy/tests/toy.rs", TEST_TWO);
    commit(dir, "ABC-1 step 1 RED: two is two");
    write(dir, "crates/toy/src/extra.rs", "pub fn unused() {}\n");
    commit(dir, "ABC-1 step 1 GREEN: extra");
    let out = toy.run().args(["check", "ABC-1"]).output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(1), "{text}");
    let record = last_check(dir);
    let steps = record["steps"].to_string();
    assert!(steps.contains("no-red"), "{record}: {text}");
}

// AC-6: the release suite prints the report with the real cargo.
// stapel: level=e2e
#[test]
fn release_suite_reports() {
    let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let toy = toy(
        "\n[guards]\ndir = \"guards\"\n\n[pyramid]\ntolerance = 5\n\n[pyramid.target]\nunit = [0, 100]\n\n[suites.release]\n",
    );
    let dir = toy.dir();
    write(dir, "crates/toy/src/lib.rs", LIB_TWO);
    write(dir, "crates/toy/tests/toy.rs", TEST_TWO);
    commit(dir, "ABC-1: the test");
    let out = toy.run().args(["suite", "release"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{text}{err}");
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.contains(&"suite release: 1 tests"), "{text}");
    assert!(
        lines.contains(&"result: 1 passed, 0 failed, 0 ignored, 0 not run"),
        "{text}"
    );
    assert!(lines.contains(&"level unit 1"), "{text}");
    assert!(lines.contains(&"technique golden 1"), "{text}");
}

// AC-5: the entry of step 1 in the check record has the outcome `no-red`.
// stapel: level=e2e
#[test]
fn no_red_is_the_outcome_of_step_one() {
    let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let toy = toy("");
    let dir = toy.dir();
    write(dir, "crates/toy/src/lib.rs", LIB_TWO);
    commit(dir, "ABC-1: two exists");
    write(dir, "crates/toy/tests/toy.rs", TEST_TWO);
    commit(dir, "ABC-1 step 1 RED: two is two");
    write(dir, "crates/toy/src/extra.rs", "pub fn unused() {}\n");
    commit(dir, "ABC-1 step 1 GREEN: extra");
    let out = toy.run().args(["check", "ABC-1"]).output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(1), "{text}");
    let record = last_check(dir);
    let step = record["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["label"] == "step 1")
        .unwrap_or_else(|| panic!("no entry of step 1: {record}"));
    assert_eq!(step["outcome"], "no-red", "{record}: {text}");
}

// AC-6: the release report has one line for each level and each technique.
// stapel: level=e2e
#[test]
fn release_report_has_every_kind_line() {
    let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let toy = toy(
        "\n[guards]\ndir = \"guards\"\n\n[pyramid]\ntolerance = 5\n\n[pyramid.target]\nunit = [0, 100]\n\n[suites.release]\n",
    );
    let dir = toy.dir();
    write(dir, "crates/toy/src/lib.rs", LIB_TWO);
    write(dir, "crates/toy/tests/toy.rs", TEST_TWO);
    commit(dir, "ABC-1: the test");
    let out = toy.run().args(["suite", "release"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{text}{err}");
    for level in ["unit", "component", "library-api", "system", "e2e"] {
        let prefix = format!("level {level} ");
        assert!(
            text.lines().any(|l| l
                .strip_prefix(&prefix)
                .is_some_and(|n| n.parse::<u64>().is_ok())),
            "no line of level {level}: {text}"
        );
    }
    for technique in ["example", "golden", "property-based"] {
        let prefix = format!("technique {technique} ");
        assert!(
            text.lines().any(|l| l
                .strip_prefix(&prefix)
                .is_some_and(|n| n.parse::<u64>().is_ok())),
            "no line of technique {technique}: {text}"
        );
    }
}

// AC-8, AC-11, AC-13: two failing test files and a passing one after them; the Messages of the real
// libtest, one of them with a nested test run.
// stapel: level=e2e
#[test]
fn suite_prints_failures() {
    let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let toy = toy("\n[suites.push]\n");
    let dir = toy.dir();
    write(
        dir,
        "crates/toy/tests/a_fail.rs",
        "#[test]\nfn one_fails() {\n    println!(\"one says hi\");\n    panic!(\"one broke\");\n}\n",
    );
    write(
        dir,
        "crates/toy/tests/b_fail.rs",
        "#[test]\nfn two_fails() {\n    println!(\"running 1 test\");\n    println!(\"test inner_ok ... ok\");\n    println!(\"---- inner_ok stdout ----\");\n    println!(\"test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\");\n    println!(\"nested run done\");\n    panic!(\"two broke\");\n}\n",
    );
    write(dir, "crates/toy/tests/c_pass.rs", "#[test]\nfn three_ok() {}\n");
    commit(dir, "ABC-1: the tests");
    // On GitHub this variable adds the annotation lines; this test reads the blocks only.
    let out = toy
        .run()
        .args(["suite", "push"])
        .env_remove("GITHUB_ACTIONS")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{text}{err}");
    let lines: Vec<&str> = text
        .lines()
        .skip_while(|l| !l.starts_with("list: "))
        .skip(1)
        .collect();
    let at = |prefix: &str| {
        lines
            .iter()
            .position(|l| l.starts_with(prefix))
            .unwrap_or_else(|| panic!("no line {prefix}: {text}"))
    };
    // The test file after the failing ones ran: `three_ok` is counted.
    let result = at("result: ");
    assert_eq!(
        lines[result],
        "result: 1 passed, 2 failed, 0 ignored, 0 not run",
        "{text}{err}"
    );
    assert_eq!(lines[result + 1], "failing: one_fails, two_fails", "{text}");
    // Every line before `result:` is a head of a block or a Message line after a bar.
    for line in &lines[..result] {
        assert!(line.starts_with("failed: ") || line.starts_with("| "), "{line}: {text}");
    }
    let one = at("failed: crates/toy/tests/a_fail.rs:2 one_fails");
    let two = at("failed: crates/toy/tests/b_fail.rs:2 two_fails");
    assert!(one < two && two < result, "{text}");
    let first = &lines[one + 1..two];
    assert!(first.contains(&"| one says hi"), "{text}");
    assert!(first.iter().any(|l| l.contains("one broke")), "{text}");
    // The Message of `two_fails` is whole: the nested run, its result line, and the text after it.
    let second = &lines[two + 1..result];
    let nested = [
        "| running 1 test",
        "| test inner_ok ... ok",
        "| ---- inner_ok stdout ----",
        "| test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s",
        "| nested run done",
    ];
    let start = second
        .iter()
        .position(|l| *l == nested[0])
        .unwrap_or_else(|| panic!("no nested run: {text}"));
    assert_eq!(second[start..start + nested.len()], nested, "{text}");
    assert!(
        second[start + nested.len()..].iter().any(|l| l.contains("two broke")),
        "{text}"
    );
    // The nested result lines are not counted.
    assert!(!text.contains("result: 2 passed"), "{text}");
}

// AC-11: two failing tests of one file end in the reverse order of their names; each has its own block.
// stapel: level=e2e
#[test]
fn failures_of_one_file() {
    let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    // Two test threads, so the slow test ends after the fast one: libtest prints `b_fast` first.
    let toy = toy("\n[suites.push]\n");
    let dir = toy.dir();
    let config = read(dir, ".stapel/stapel.toml");
    assert!(config.contains("timeout_secs = 3600\n"), "{config}");
    write(
        dir,
        ".stapel/stapel.toml",
        &config.replacen("timeout_secs = 3600\n", "timeout_secs = 3600\ntest_threads = 2\n", 1),
    );
    write(
        dir,
        "crates/toy/tests/pair.rs",
        "#[test]\nfn a_slow() {\n    println!(\"slow says hi\");\n    std::thread::sleep(std::time::Duration::from_millis(500));\n    panic!(\"slow broke\");\n}\n#[test]\nfn b_fast() {\n    println!(\"fast says hi\");\n    panic!(\"fast broke\");\n}\n",
    );
    commit(dir, "ABC-1: the tests");
    let out = toy
        .run()
        .args(["suite", "push"])
        .env_remove("GITHUB_ACTIONS")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{text}{err}");
    let lines: Vec<&str> = text
        .lines()
        .skip_while(|l| !l.starts_with("list: "))
        .skip(1)
        .collect();
    let at = |prefix: &str| {
        lines
            .iter()
            .position(|l| l.starts_with(prefix))
            .unwrap_or_else(|| panic!("no line {prefix}: {text}"))
    };
    let slow = at("failed: crates/toy/tests/pair.rs:2 a_slow");
    let fast = at("failed: crates/toy/tests/pair.rs:8 b_fast");
    let result = at("result: ");
    assert!(slow < fast && fast < result, "{text}");
    let first = &lines[slow + 1..fast];
    assert!(first.contains(&"| slow says hi"), "{text}");
    assert!(first.iter().any(|l| l.contains("slow broke")), "{text}");
    assert!(!first.iter().any(|l| l.contains("fast")), "{text}");
    let second = &lines[fast + 1..result];
    assert!(second.contains(&"| fast says hi"), "{text}");
    assert!(second.iter().any(|l| l.contains("fast broke")), "{text}");
    assert!(!second.iter().any(|l| l.contains("slow")), "{text}");
}
