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

/// The `[check] cargo` stand-in in `folder`: in a run, each name after `--exact` gets a line
/// `test <name> ... ok`. Returns its path.
fn standin(folder: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(folder).unwrap();
    let script = "#!/bin/sh\n\
                  S=0\n\
                  for a in \"$@\"; do\n\
                  \x20 if [ \"$S\" = 1 ]; then echo \"test $a ... ok\"; fi\n\
                  \x20 if [ \"$a\" = --exact ]; then S=1; fi\n\
                  done\n\
                  exit 0\n";
    let path = folder.join("cargo");
    std::fs::write(&path, script).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// The golden file `name`.
fn golden(name: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name);
    std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

// AC-11: the release suite ends with the flag lines of the golden file.
#[test]
fn release_flags() {
    let scratch = tempfile::tempdir().unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/main.rs", "fn main() {}\n");
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n#[test]\nfn v() {}\n");
    write(
        dir,
        "tests/sys.rs",
        "fn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n#[test]\nfn sys() {}\n",
    );
    // The shipped rule file, read at run time so that the asset is no build input of this test.
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    write(
        dir,
        ".stapel/config/test-kinds/cargo.toml",
        &std::fs::read_to_string(shipped).unwrap(),
    );
    let path = fake_cargo_path(&scratch.path().join("bin"));
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let cargo = standin(&scratch.path().join("standin"));
    let mut config = read(dir, ".stapel/stapel.toml");
    config.push_str(&format!(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ncargo = \"{}\"\njobs = 3\ntest_threads = 2\n\n\
         [suites.release]\nlevels = [\"unit\"]\n\n\
         [guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [0, 100]\nsystem = [0, 100]\n",
        cargo.display()
    ));
    write(dir, ".stapel/stapel.toml", &config);

    // Three closed tickets: the no-level share rises from 1 of 4 to 3 of 7, the count of `system`
    // stays at 1, and two tickets hold a departure Decision of the level `unit`.
    let mut ledger =
        std::fs::read_to_string(dir.join(".stapel/process-ledger.jsonl")).unwrap_or_default();
    let counts = [(2, 1, 1), (2, 1, 2), (3, 1, 3)];
    for (i, (unit, system, no_level)) in counts.iter().enumerate() {
        let key = format!("ABC-{}", i + 1);
        ledger.push_str(&format!(
            "{{\"v\":1,\"at\":\"2026-12-09\",\"kind\":\"catches\",\"ticket\":\"{key}\",\"note\":\"At the close: counted findings: none\"}}\n"
        ));
        // An older record without `no_level`, then the newest one that counts.
        let older = "{\"v\":1,\"kind\":\"check\",\"pyramid\":{\"outcome\":\"pass\",\"counts\":{\"unit\":9},\"worse\":[]}}\n";
        let newest = format!(
            "{{\"v\":1,\"kind\":\"check\",\"pyramid\":{{\"outcome\":\"pass\",\"counts\":{{\"unit\":{unit},\"component\":0,\"library-api\":0,\"system\":{system},\"e2e\":0}},\"no_level\":{no_level},\"worse\":[]}}}}\n"
        );
        write(
            dir,
            &format!(".stapel/tickets/{key}/runs.jsonl"),
            &format!("{newest}{older}"),
        );
        let decision = match i {
            0 => "- 2026-12-09: Decision (pyramid, unit): reason one\n",
            1 => "- 2026-12-09: Decision (pyramid, unit): reason two\n",
            _ => "",
        };
        write(
            dir,
            &format!(".stapel/tickets/{key}/ticket.md"),
            &format!("# {key}\n\n## Decisions\n\n{decision}"),
        );
    }
    write(dir, ".stapel/process-ledger.jsonl", &ledger);

    let out = stapel(dir)
        .args(["suite", "release"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .code(0);
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.ends_with(&golden("suite_release_flags.txt")),
        "stdout does not end with the flag lines:\n{stdout}"
    );
}

// AC-12: each condition of AC-11 alone prints only its flag line and the review line; with none, the
// review line is the only line after the report.
#[test]
fn each_flag() {
    let scratch = tempfile::tempdir().unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/main.rs", "fn main() {}\n");
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n#[test]\nfn v() {}\n");
    write(
        dir,
        "tests/sys.rs",
        "fn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n#[test]\nfn sys() {}\n",
    );
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    write(
        dir,
        ".stapel/config/test-kinds/cargo.toml",
        &std::fs::read_to_string(shipped).unwrap(),
    );
    let path = fake_cargo_path(&scratch.path().join("bin"));
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let cargo = standin(&scratch.path().join("standin"));
    let mut config = read(dir, ".stapel/stapel.toml");
    config.push_str(&format!(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ncargo = \"{}\"\njobs = 3\ntest_threads = 2\n\n\
         [suites.release]\nlevels = [\"unit\"]\n\n\
         [guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [0, 100]\nsystem = [0, 100]\n",
        cargo.display()
    ));
    write(dir, ".stapel/stapel.toml", &config);

    // One release run over the tickets `(key, unit, system, no_level, departure reason)`, each closed
    // once per entry of `closes`; returns the failure text of the case when the lines differ.
    let run = |name: &str,
               tickets: &[(&str, i64, i64, i64, &str)],
               closes: &[&str],
               expected: &[&str]|
     -> Option<String> {
        let mut ledger = String::new();
        for key in closes {
            ledger.push_str(&format!(
                "{{\"v\":1,\"at\":\"2026-12-09\",\"kind\":\"catches\",\"ticket\":\"{key}\",\"note\":\"At the close: counted findings: none\"}}\n"
            ));
        }
        write(dir, ".stapel/process-ledger.jsonl", &ledger);
        for (key, unit, system, no_level, reason) in tickets {
            write(
                dir,
                &format!(".stapel/tickets/{key}/runs.jsonl"),
                &format!(
                    "{{\"v\":1,\"kind\":\"check\",\"pyramid\":{{\"outcome\":\"pass\",\"counts\":{{\"unit\":{unit},\"component\":0,\"library-api\":0,\"system\":{system},\"e2e\":0}},\"no_level\":{no_level},\"worse\":[]}}}}\n"
                ),
            );
            let decision = if reason.is_empty() {
                String::new()
            } else {
                format!("- 2026-12-09: Decision (pyramid, unit): {reason}\n")
            };
            write(
                dir,
                &format!(".stapel/tickets/{key}/ticket.md"),
                &format!("# {key}\n\n## Decisions\n\n{decision}"),
            );
        }
        let out = stapel(dir)
            .args(["suite", "release"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(0);
        let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        let lines: Vec<&str> = stdout
            .lines()
            .filter(|l| l.starts_with("pyramid: flag") || l.starts_with("pyramid: review"))
            .collect();
        let tail = format!("{}\n", expected.join("\n"));
        if lines == expected && stdout.ends_with(&tail) {
            None
        } else {
            Some(format!("{name}: expected {expected:?}, got:\n{stdout}"))
        }
    };

    let review = "pyramid: review the target with the person: stapel pyramid propose";
    let share = "pyramid: flag: no-level share 25.0 to 37.5 over 2 tickets";
    let none_new = "pyramid: flag: level system got no new test in 2 tickets";
    let departures =
        "pyramid: flag: departures from unit in 2 tickets: ABC-1: reason one; ABC-2: reason two";
    let mut failed: Vec<String> = Vec::new();
    let mut check = |result: Option<String>| failed.extend(result);

    // Only the share of tests with no level grows: 1 of 4 to 3 of 8; both levels get new tests.
    check(run(
        "share alone",
        &[("ABC-1", 2, 1, 1, ""), ("ABC-2", 3, 2, 3, "")],
        &["ABC-1", "ABC-2"],
        &[share, review],
    ));
    // Only `system` gets no new test: the share falls from 1 of 4 to 1 of 5.
    check(run(
        "no new test alone",
        &[("ABC-1", 2, 1, 1, ""), ("ABC-2", 3, 1, 1, "")],
        &["ABC-1", "ABC-2"],
        &[none_new, review],
    ));
    // Only the departures: both levels grow, the share falls from 1 of 4 to 1 of 6.
    check(run(
        "departures alone",
        &[
            ("ABC-1", 2, 1, 1, "reason one"),
            ("ABC-2", 3, 2, 1, "reason two"),
        ],
        &["ABC-1", "ABC-2"],
        &[departures, review],
    ));
    // None of the three: the review line only.
    check(run(
        "none",
        &[("ABC-1", 2, 1, 1, ""), ("ABC-2", 3, 2, 1, "")],
        &["ABC-1", "ABC-2"],
        &[review],
    ));
    // A ticket closed twice counts once: the window holds two tickets, not three.
    check(run(
        "a ticket closed twice",
        &[("ABC-1", 2, 1, 1, ""), ("ABC-2", 3, 1, 1, "")],
        &["ABC-1", "ABC-1", "ABC-2"],
        &[none_new, review],
    ));
    // No tests of no level at both ends: no share flag.
    check(run(
        "0 of no level at both ends",
        &[("ABC-1", 2, 1, 0, ""), ("ABC-2", 3, 2, 0, "")],
        &["ABC-1", "ABC-2"],
        &[review],
    ));
    assert!(failed.is_empty(), "failing cases:\n{}", failed.join("\n"));
}

// AC-13: with fewer than two closed tickets with counts, the release run prints the history line, still
// prints a departure flag, and exits 0.
#[test]
fn short_history() {
    let scratch = tempfile::tempdir().unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/main.rs", "fn main() {}\n");
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n#[test]\nfn v() {}\n");
    write(
        dir,
        "tests/sys.rs",
        "fn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n#[test]\nfn sys() {}\n",
    );
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    write(
        dir,
        ".stapel/config/test-kinds/cargo.toml",
        &std::fs::read_to_string(shipped).unwrap(),
    );
    let path = fake_cargo_path(&scratch.path().join("bin"));
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let cargo = standin(&scratch.path().join("standin"));
    let mut config = read(dir, ".stapel/stapel.toml");
    config.push_str(&format!(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ncargo = \"{}\"\njobs = 3\ntest_threads = 2\n\n\
         [suites.release]\nlevels = [\"unit\"]\n\n\
         [guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [0, 100]\nsystem = [0, 100]\n",
        cargo.display()
    ));
    write(dir, ".stapel/stapel.toml", &config);

    // One release run; `closes` are the closed tickets of the ledger (with a record of another kind
    // first), `with_counts` the tickets with a check record that counts, `with_text` the tickets with a
    // `ticket.md` and the reason of their departure from `unit`. Returns the failure text of the case.
    let run = |name: &str,
               closes: &[&str],
               with_counts: &[&str],
               with_text: &[(&str, &str)],
               expected: &[&str]|
     -> Option<String> {
        let mut ledger = String::from(
            "{\"v\":1,\"at\":\"2026-12-09\",\"kind\":\"decision\",\"ticket\":\"ABC-9\",\"note\":\"pyramid target: other\"}\n",
        );
        for key in closes {
            ledger.push_str(&format!(
                "{{\"v\":1,\"at\":\"2026-12-09\",\"kind\":\"catches\",\"ticket\":\"{key}\",\"note\":\"At the close: counted findings: none\"}}\n"
            ));
        }
        write(dir, ".stapel/process-ledger.jsonl", &ledger);
        for key in with_counts {
            write(
                dir,
                &format!(".stapel/tickets/{key}/runs.jsonl"),
                "{\"v\":1,\"kind\":\"check\",\"pyramid\":{\"outcome\":\"pass\",\"counts\":{\"unit\":2,\"component\":0,\"library-api\":0,\"system\":1,\"e2e\":0},\"no_level\":1,\"worse\":[]}}\n\
                 {\"v\":1,\"kind\":\"check\",\"pyramid\":{\"outcome\":\"pass\",\"counts\":{\"unit\":9},\"worse\":[]}}\n",
            );
        }
        for (key, reason) in with_text {
            write(
                dir,
                &format!(".stapel/tickets/{key}/ticket.md"),
                &format!("# {key}\n\n## Decisions\n\n- 2026-12-09: Decision (pyramid, unit): {reason}\n"),
            );
        }
        let out = stapel(dir)
            .args(["suite", "release"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(0);
        let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        let lines: Vec<&str> = stdout
            .lines()
            .filter(|l| l.starts_with("pyramid: flag") || l.starts_with("pyramid: review"))
            .collect();
        let tail = format!("{}\n", expected.join("\n"));
        if lines == expected && stdout.ends_with(&tail) {
            None
        } else {
            Some(format!("{name}: expected {expected:?}, got:\n{stdout}"))
        }
    };

    let review = "pyramid: review the target with the person: stapel pyramid propose";
    let mut failed: Vec<String> = Vec::new();
    let mut check = |result: Option<String>| failed.extend(result);

    // One closed ticket with counts and two departures (the second ticket has no counts).
    check(run(
        "one with counts, two departures",
        &["ABC-1", "ABC-2"],
        &["ABC-1"],
        &[("ABC-1", "reason one"), ("ABC-2", "reason two")],
        &[
            "pyramid: flags: 1 of 2 closed tickets with counts",
            "pyramid: flag: departures from unit in 2 tickets: ABC-1: reason one; ABC-2: reason two",
            review,
        ],
    ));
    // No closed ticket.
    check(run(
        "no closed ticket",
        &[],
        &[],
        &[],
        &["pyramid: flags: 0 of 2 closed tickets with counts", review],
    ));
    // A closed ticket with counts and no `ticket.md` gives no departure.
    check(run(
        "closed ticket with no ticket.md",
        &["ABC-3"],
        &["ABC-3"],
        &[],
        &["pyramid: flags: 1 of 2 closed tickets with counts", review],
    ));
    assert!(failed.is_empty(), "failing cases:\n{}", failed.join("\n"));
}

// AC-14: `review_every = 2` gives a window of two tickets; 0, 1001 and "ten" refuse `suite release` and
// `next` with a target; with no target, and in the other commands, the key is not read.
#[test]
fn review_every() {
    let scratch = tempfile::tempdir().unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/main.rs", "fn main() {}\n");
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n#[test]\nfn v() {}\n");
    write(
        dir,
        "tests/sys.rs",
        "fn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n#[test]\nfn sys() {}\n",
    );
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    write(
        dir,
        ".stapel/config/test-kinds/cargo.toml",
        &std::fs::read_to_string(shipped).unwrap(),
    );
    let path = fake_cargo_path(&scratch.path().join("bin"));
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let cargo = standin(&scratch.path().join("standin"));
    let base = read(dir, ".stapel/stapel.toml");
    let mut ledger = String::new();
    for key in ["ABC-1", "ABC-2", "ABC-3", "ABC-4"] {
        ledger.push_str(&format!(
            "{{\"v\":1,\"at\":\"2026-12-09\",\"kind\":\"catches\",\"ticket\":\"{key}\",\"note\":\"At the close: counted findings: none\"}}\n"
        ));
    }
    write(dir, ".stapel/process-ledger.jsonl", &ledger);
    // The two oldest tickets have counts, the two newest none: only a window of two shows no counts.
    for key in ["ABC-1", "ABC-2"] {
        write(
            dir,
            &format!(".stapel/tickets/{key}/runs.jsonl"),
            "{\"v\":1,\"kind\":\"check\",\"pyramid\":{\"outcome\":\"pass\",\"counts\":{\"unit\":2,\"component\":0,\"library-api\":0,\"system\":1,\"e2e\":0},\"no_level\":1,\"worse\":[]}}\n",
        );
    }
    // The project's config: a target when `target`, and `review_every = value` when there is a value.
    let configure = |target: bool, value: Option<&str>| {
        let mut config = base.clone();
        config.push_str(&format!(
            "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ncargo = \"{}\"\njobs = 3\ntest_threads = 2\n\n\
             [suites.release]\nlevels = [\"unit\"]\n\n[suites.push]\nlevels = [\"unit\"]\n\n\
             [guards]\ndir = \"guards\"\n",
            cargo.display()
        ));
        if target {
            config.push_str("\n[pyramid.target]\nunit = [0, 100]\nsystem = [0, 100]\n");
        }
        if let Some(v) = value {
            config.push_str(&format!("\n[pyramid]\nreview_every = {v}\n"));
        }
        write(dir, ".stapel/stapel.toml", &config);
    };
    let run = |args: &[&str]| {
        let out = stapel(dir)
            .args(args)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let mut failed: Vec<String> = Vec::new();

    // A window of two: the two newest tickets have no counts.
    configure(true, Some("2"));
    let (code, stdout, stderr) = run(&["suite", "release"]);
    let line = "pyramid: flags: 0 of 2 closed tickets with counts";
    if code != Some(0) || !stdout.contains(line) {
        failed.push(format!("review_every = 2: code {code:?}, want {line:?}:\n{stdout}{stderr}"));
    }
    // Absent: ten, so the two tickets with counts are in the window.
    configure(true, None);
    let (code, stdout, stderr) = run(&["suite", "release"]);
    if code != Some(0) || stdout.contains("flags: 0 of 2") {
        failed.push(format!("review_every absent: code {code:?}:\n{stdout}{stderr}"));
    }

    // A bad value with a target refuses `suite release` and `next` with the cause.
    for value in ["0", "1001", "\"ten\""] {
        configure(true, Some(value));
        for args in [&["suite", "release"][..], &["next"][..]] {
            let (code, stdout, stderr) = run(args);
            if code != Some(2) || !stderr.contains("pyramid.review_every") {
                failed.push(format!(
                    "review_every = {value}, {args:?}: code {code:?}, want 2 and the cause:\n{stdout}{stderr}"
                ));
            }
        }
    }

    // With no target the key is not read.
    configure(false, Some("0"));
    for args in [&["suite", "release"][..], &["next"][..]] {
        let (code, stdout, stderr) = run(args);
        if code != Some(0) || stderr.contains("review_every") {
            failed.push(format!(
                "no target, review_every = 0, {args:?}: code {code:?}:\n{stdout}{stderr}"
            ));
        }
    }

    // With a target and a bad value the other commands do not read the key.
    configure(true, Some("0"));
    for args in [
        &["suite", "push"][..],
        &["suite", "ticket"][..],
        &["pyramid"][..],
        &["check", "ABC-1"][..],
    ] {
        let (code, stdout, stderr) = run(args);
        if stderr.contains("review_every") || stdout.contains("review_every") {
            failed.push(format!(
                "review_every = 0, {args:?}: code {code:?}, the key was read:\n{stdout}{stderr}"
            ));
        }
    }
    assert!(failed.is_empty(), "failing cases:\n{}", failed.join("\n"));
}

// AC-21: `schedule` prints the flag lines of `release`; `push` and `ticket` print no flag and no review
// line; `release` with no target prints none.
#[test]
fn suite_modes() {
    let scratch = tempfile::tempdir().unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/main.rs", "fn main() {}\n");
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n#[test]\nfn v() {}\n");
    write(
        dir,
        "tests/sys.rs",
        "fn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n#[test]\nfn sys() {}\n",
    );
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    write(
        dir,
        ".stapel/config/test-kinds/cargo.toml",
        &std::fs::read_to_string(shipped).unwrap(),
    );
    let path = fake_cargo_path(&scratch.path().join("bin"));
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let cargo = standin(&scratch.path().join("standin"));
    let base = read(dir, ".stapel/stapel.toml");
    let configure = |target: bool| {
        let mut config = base.clone();
        config.push_str(&format!(
            "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ncargo = \"{}\"\njobs = 3\ntest_threads = 2\n\n\
             [suites.release]\nlevels = [\"unit\"]\n\n[suites.schedule]\nlevels = [\"unit\"]\n\n\
             [suites.push]\nlevels = [\"unit\"]\n\n[suites.ticket]\nlevels = [\"unit\"]\n\n\
             [guards]\ndir = \"guards\"\n",
            cargo.display()
        ));
        if target {
            config.push_str("\n[pyramid.target]\nunit = [0, 100]\nsystem = [0, 100]\n");
        }
        write(dir, ".stapel/stapel.toml", &config);
    };

    // The fixture of AC-11: three closed tickets, all three flags.
    let mut ledger = String::new();
    let counts = [(2, 1, 1), (2, 1, 2), (3, 1, 3)];
    for (i, (unit, system, no_level)) in counts.iter().enumerate() {
        let key = format!("ABC-{}", i + 1);
        ledger.push_str(&format!(
            "{{\"v\":1,\"at\":\"2026-12-09\",\"kind\":\"catches\",\"ticket\":\"{key}\",\"note\":\"At the close: counted findings: none\"}}\n"
        ));
        write(
            dir,
            &format!(".stapel/tickets/{key}/runs.jsonl"),
            &format!("{{\"v\":1,\"kind\":\"check\",\"pyramid\":{{\"outcome\":\"pass\",\"counts\":{{\"unit\":{unit},\"component\":0,\"library-api\":0,\"system\":{system},\"e2e\":0}},\"no_level\":{no_level},\"worse\":[]}}}}\n"),
        );
        let decision = match i {
            0 => "- 2026-12-09: Decision (pyramid, unit): reason one\n",
            1 => "- 2026-12-09: Decision (pyramid, unit): reason two\n",
            _ => "",
        };
        write(
            dir,
            &format!(".stapel/tickets/{key}/ticket.md"),
            &format!("# {key}\n\n## Decisions\n\n{decision}"),
        );
    }
    write(dir, ".stapel/process-ledger.jsonl", &ledger);

    let run = |args: &[&str]| {
        let out = stapel(dir)
            .args(args)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
        )
    };
    let mut failed: Vec<String> = Vec::new();

    configure(true);
    let (code, stdout) = run(&["suite", "schedule"]);
    if code != Some(0) || !stdout.ends_with(&golden("suite_release_flags.txt")) {
        failed.push(format!(
            "schedule: code {code:?}, want the flag lines of release:\n{stdout}"
        ));
    }
    for mode in ["push", "ticket"] {
        let (code, stdout) = run(&["suite", mode]);
        if code != Some(0) || stdout.contains("pyramid: flag") || stdout.contains("pyramid: review") {
            failed.push(format!(
                "{mode}: code {code:?}, want no flag and no review line:\n{stdout}"
            ));
        }
    }
    configure(false);
    let (code, stdout) = run(&["suite", "release"]);
    if code != Some(0) || stdout.contains("pyramid: flag") || stdout.contains("pyramid: review") {
        failed.push(format!(
            "release, no target: code {code:?}, want no flag and no review line:\n{stdout}"
        ));
    }
    assert!(failed.is_empty(), "failing cases:\n{}", failed.join("\n"));
}

// AC-24: a level whose range starts at 0 has no level flag; a level whose range starts above 0 keeps it.
#[test]
fn optional_level() {
    let scratch = tempfile::tempdir().unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/main.rs", "fn main() {}\n");
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n#[test]\nfn v() {}\n");
    write(
        dir,
        "tests/sys.rs",
        "fn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n#[test]\nfn sys() {}\n",
    );
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    write(
        dir,
        ".stapel/config/test-kinds/cargo.toml",
        &std::fs::read_to_string(shipped).unwrap(),
    );
    let path = fake_cargo_path(&scratch.path().join("bin"));
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let cargo = standin(&scratch.path().join("standin"));
    let mut config = read(dir, ".stapel/stapel.toml");
    config.push_str(&format!(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ncargo = \"{}\"\njobs = 3\ntest_threads = 2\n\n\
         [suites.release]\nlevels = [\"unit\"]\n\n\
         [guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [1, 100]\nsystem = [5, 20]\ne2e = [0, 10]\n",
        cargo.display()
    ));
    write(dir, ".stapel/stapel.toml", &config);

    // Three closed tickets: `unit` grows, `system` and `e2e` get no new test.
    let mut ledger = String::new();
    for (i, unit) in [2, 3, 4].iter().enumerate() {
        let key = format!("ABC-{}", i + 1);
        ledger.push_str(&format!(
            "{{\"v\":1,\"at\":\"2026-12-09\",\"kind\":\"catches\",\"ticket\":\"{key}\",\"note\":\"At the close: counted findings: none\"}}\n"
        ));
        write(
            dir,
            &format!(".stapel/tickets/{key}/runs.jsonl"),
            &format!(
                "{{\"v\":1,\"kind\":\"check\",\"pyramid\":{{\"outcome\":\"pass\",\"counts\":{{\"unit\":{unit},\"component\":0,\"library-api\":0,\"system\":1,\"e2e\":0}},\"no_level\":1,\"worse\":[]}}}}\n"
            ),
        );
        write(
            dir,
            &format!(".stapel/tickets/{key}/ticket.md"),
            &format!("# {key}\n\n## Decisions\n\n"),
        );
    }
    write(dir, ".stapel/process-ledger.jsonl", &ledger);

    let out = stapel(dir)
        .args(["suite", "release"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .code(0);
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let lines: Vec<&str> = stdout
        .lines()
        .filter(|l| l.starts_with("pyramid: flag") || l.starts_with("pyramid: review"))
        .collect();
    assert_eq!(
        lines,
        [
            "pyramid: flag: level system got no new test in 3 tickets",
            "pyramid: review the target with the person: stapel pyramid propose"
        ],
        "{stdout}"
    );
}
