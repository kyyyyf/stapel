//! STP-65: three e2e tests that run the built `stapel` with the real cargo on a toy cargo project in a
//! temporary folder. Only the grammar library is built with a fake cargo (as `pyramid_guard.rs` does), so
//! the real cargo never builds a grammar. The tests share one lock and run one at a time.

mod common;

use common::{git_in, read, set_section, stapel};
use std::path::{Path, PathBuf};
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

/// A fake cargo in `bin` that copies the library cargo built next to the test executable for the crate of
/// the manifest it runs in into the target folder of the build; returns the `PATH` that has it first.
fn fake_cargo_path(bin: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let deps: PathBuf = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    std::fs::create_dir_all(bin).unwrap();
    let script = format!(
        "#!/bin/sh\n\
         L=$(sed -n 's/^name = \"\\(.*\\)\"$/\\1/p' Cargo.toml | head -n 1 | tr - _)\n\
         T=target\n\
         while [ $# -gt 0 ]; do\n\
         \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
         \x20 shift\n\
         done\n\
         mkdir -p \"$T/release\"\n\
         cp '{deps}/lib'\"$L\".{ext} \"$T/release/lib$L.{ext}\" || exit 1\n\
         exit 0\n",
        deps = deps.display()
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    format!("{}:{}", bin.display(), std::env::var("PATH").unwrap())
}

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
