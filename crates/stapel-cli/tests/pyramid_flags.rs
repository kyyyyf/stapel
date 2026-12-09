//! STP-64: the flags of the pyramid and the record of the pyramid guard. No test runs a nested cargo
//! build (STP-4).

mod common;

use common::{read, stapel};
use std::path::{Path, PathBuf};

/// A fake cargo in `bin` that copies the library cargo built next to the test executable for the crate
/// of the manifest it runs in into the target folder of the build; returns the `PATH` that has it first.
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

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

/// A repository with the ticket ABC-1 and one passing step, a target, and tests of three kinds: the test
/// of the step and one more of the level `unit`, one of the level `system`, and two with no level (a
/// test file with no mark under a folder no level rule names).
struct Fixture {
    repo: tempfile::TempDir,
    _scratch: tempfile::TempDir,
    home: PathBuf,
}

fn fixture() -> Fixture {
    use std::os::unix::fs::PermissionsExt;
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
    // The project's rules name no rule for `library-api`, so a test file with no mark has no level.
    write(
        dir,
        ".stapel/config/test-kinds/cargo.toml",
        "levels = [\"unit\", \"component\", \"library-api\", \"system\", \"e2e\"]\n\
         techniques = [\"example\", \"golden\", \"property-based\"]\n\n\
         [[level]]\nname = \"unit\"\nplace = \"src\"\n\n\
         [[level]]\nname = \"system\"\nplace = \"tests\"\nbinary_mention = true\n\n\
         [[technique]]\nname = \"example\"\n",
    );
    commit(dir, "initial");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "// stapel: level=unit\n#[test]\nfn needs_two() {\n    // fake: needs pub fn two\n}\n",
    );
    write(
        dir,
        "crates/tiny/tests/sys.rs",
        "// stapel: level=system\n#[test]\nfn system_0() {\n    // fake: needs pub fn two\n}\n",
    );
    write(
        dir,
        "crates/tiny/tests/loose.rs",
        "#[test]\nfn loose_0() {\n    // fake: needs pub fn two\n}\n\n#[test]\nfn loose_1() {\n    // fake: needs pub fn two\n}\n",
    );
    commit(dir, "ABC-1 step 1 RED: two is missing");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        "pub fn one() {}\npub fn two() {}\n",
    );
    commit(dir, "ABC-1 step 1 GREEN: two");

    let scratch = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(scratch.path().join("real")).unwrap();
    let real = common::fake_cargo(&scratch.path().join("real"));
    let cargo = scratch.path().join("cargo");
    std::fs::write(&cargo, format!("#!/bin/sh\nexec {real} \"$@\"\n")).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut config: String = read(dir, ".stapel/stapel.toml")
        .lines()
        .map(|l| {
            if l.starts_with("timeout_secs = ") {
                format!("timeout_secs = 3600\ncargo = \"{}\"\n", cargo.display())
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    config.push_str("\n[guards]\ndir = \"guards\"\n\n[pyramid.target]\nunit = [0, 100]\n");
    write(dir, ".stapel/stapel.toml", &config);
    commit(dir, "ABC-1: the target");

    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    Fixture {
        repo,
        _scratch: scratch,
        home,
    }
}

/// The last `check` record of ticket ABC-1.
fn last_record(dir: &Path) -> serde_json::Value {
    let text = read(dir, ".stapel/tickets/ABC-1/runs.jsonl");
    let line = text
        .lines()
        .rfind(|l| l.contains("\"kind\":\"check\""))
        .unwrap();
    serde_json::from_str(line).unwrap()
}

// AC-10: the pyramid field of the check record holds the count of tests with no level next to `counts`.
#[test]
fn record_no_level() {
    let f = fixture();
    let out = stapel(f.repo.path())
        .args(["check", "ABC-1", "--level", "head"])
        .env("HOME", &f.home)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let record = last_record(f.repo.path());
    assert_eq!(record["pyramid"]["outcome"], "pass", "{text}");
    assert_eq!(
        record["pyramid"]["counts"],
        serde_json::json!({
            "unit": 1, "component": 0, "library-api": 0, "system": 1, "e2e": 0
        }),
        "{text}"
    );
    assert_eq!(record["pyramid"]["no_level"], 2, "{text}");
}
