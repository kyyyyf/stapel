//! STP-57: the pyramid guard of `stapel check`. No test runs a nested cargo build (STP-4).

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

/// A repository with the ticket ABC-1 and one passing step, the fake cargo as its `[check] cargo` and a
/// built grammar library, all committed. It holds `units` tests of the level `unit` and `systems` tests of
/// the level `system` (the test of the step is a unit test; with `failing` a unit test fails the suite),
/// the baseline file `guards/pyramid.toml` when `baseline` names the counts of `unit` and `system`, and
/// `tail` after the `[guards]` table of `stapel.toml`.
struct Fixture {
    repo: tempfile::TempDir,
    _scratch: tempfile::TempDir,
    home: PathBuf,
}

fn fixture(
    tail: &str,
    baseline: Option<(usize, usize)>,
    units: usize,
    systems: usize,
    failing: bool,
) -> Fixture {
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
    commit(dir, "initial");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "// stapel: level=unit\n#[test]\nfn needs_two() {\n    // fake: needs pub fn two\n}\n",
    );
    // A later test file would be a changed build input of the step, so these are in the RED.
    let mut sys = String::new();
    for i in 0..systems {
        sys.push_str(&format!(
            "// stapel: level=system\n#[test]\nfn system_{i}() {{\n    // fake: needs pub fn two\n}}\n"
        ));
    }
    write(dir, "crates/tiny/tests/sys.rs", &sys);
    if failing {
        write(
            dir,
            "crates/tiny/tests/bad.rs",
            "// stapel: level=unit\n#[test]\nfn bad() {\n    // fake: needs pub fn nothere\n}\n",
        );
    }
    commit(dir, "ABC-1 step 1 RED: two is missing");
    let mut lib = String::from("pub fn one() {}\npub fn two() {}\n");
    let from_lib = units - 1 - usize::from(failing);
    for i in 0..from_lib {
        lib.push_str(&format!("#[test]\nfn unit_{i}() {{}}\n"));
    }
    write(dir, "crates/tiny/src/lib.rs", &lib);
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
    config.push_str(&format!("\n[guards]\ndir = \"guards\"\n\n{tail}\n"));
    write(dir, ".stapel/stapel.toml", &config);
    if let Some((unit, system)) = baseline {
        write(
            dir,
            "guards/pyramid.toml",
            &format!(
                "[levels]\nunit = {unit}\ncomponent = 0\nlibrary-api = 0\nsystem = {system}\ne2e = 0\n"
            ),
        );
    }
    commit(dir, "ABC-1: the tests, the target and the baseline");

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

/// Exit code and the text of stdout and stderr of `stapel check ABC-1 --level <level>`.
fn check(fixture: &Fixture, level: &str) -> (i32, String) {
    let out = stapel(fixture.repo.path())
        .args(["check", "ABC-1", "--level", level])
        .env("HOME", &fixture.home)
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

/// The last `check` record of ticket ABC-1.
fn last_record(dir: &Path) -> serde_json::Value {
    let text = read(dir, ".stapel/tickets/ABC-1/runs.jsonl");
    let line = text
        .lines()
        .rfind(|l| l.contains("\"kind\":\"check\""))
        .unwrap();
    serde_json::from_str(line).unwrap()
}

// AC-3: a worse level fails the check, with a line for it and the field of the record.
#[test]
fn worse_fails() {
    let f = fixture("[pyramid.target]\nunit = [70, 100]\n", Some((8, 2)), 5, 5, false);
    for level in ["head", "full"] {
        let (code, text) = check(&f, level);
        assert_eq!(code, 1, "{level}: {text}");
        assert!(text.contains("pyramid: fail"), "{level}: {text}");
        let lines: Vec<&str> = text
            .lines()
            .filter(|l| l.starts_with("pyramid: ") && l.contains("distance"))
            .collect();
        assert_eq!(
            lines,
            ["pyramid: unit distance 20.0 baseline 0.0 tolerance 5"],
            "{level}: {text}"
        );
        assert!(text.contains("result: fail"), "{level}: {text}");
        let record = last_record(f.repo.path());
        assert_eq!(record["result"], "fail", "{level}");
        assert_eq!(record["pyramid"]["outcome"], "worse", "{level}");
        assert_eq!(
            record["pyramid"]["counts"],
            serde_json::json!({
                "unit": 5, "component": 0, "library-api": 0, "system": 5, "e2e": 0
            }),
            "{level}"
        );
        assert_eq!(record["pyramid"]["worse"], serde_json::json!(["unit"]), "{level}");
    }
}

// AC-4: growth of exactly the tolerance passes, more fails; the default is 5; 0 fails on any growth.
#[test]
fn tolerance() {
    // (the config, the baseline, the units and systems now, whether it passes, the line of the failure)
    let cases: [(&str, (usize, usize), (usize, usize), Option<&str>); 5] = [
        // 45 % against a range from 50: growth of exactly 5 points.
        ("[pyramid.target]\nunit = [50, 100]\n", (10, 10), (9, 11), None),
        // 44 %: growth of 6 points.
        (
            "[pyramid.target]\nunit = [50, 100]\n",
            (10, 10),
            (11, 14),
            Some("pyramid: unit distance 6.0 baseline 0.0 tolerance 5"),
        ),
        // The tolerance of 0: 49 %, growth of 1 point.
        (
            "[pyramid]\ntolerance = 0\n\n[pyramid.target]\nunit = [50, 100]\n",
            (10, 10),
            (49, 51),
            Some("pyramid: unit distance 1.0 baseline 0.0 tolerance 0"),
        ),
        // The tolerance of 0 and no growth.
        (
            "[pyramid]\ntolerance = 0\n\n[pyramid.target]\nunit = [50, 100]\n",
            (10, 10),
            (10, 10),
            None,
        ),
        // The tolerance of 1: growth of 1 point passes.
        (
            "[pyramid]\ntolerance = 1\n\n[pyramid.target]\nunit = [50, 100]\n",
            (10, 10),
            (49, 51),
            None,
        ),
    ];
    for (tail, base, now, fails) in cases {
        let f = fixture(tail, Some(base), now.0, now.1, false);
        let (code, text) = check(&f, "head");
        let record = last_record(f.repo.path());
        match fails {
            None => {
                assert_eq!(code, 0, "{tail} {now:?}: {text}");
                assert_eq!(record["pyramid"]["outcome"], "pass", "{tail} {now:?}: {text}");
                assert!(!text.contains("pyramid: fail"), "{tail} {now:?}: {text}");
            }
            Some(line) => {
                assert_eq!(code, 1, "{tail} {now:?}: {text}");
                assert!(text.lines().any(|l| l == line), "{tail} {now:?}: {text}");
                assert_eq!(record["pyramid"]["outcome"], "worse", "{tail} {now:?}: {text}");
            }
        }
    }
}

// AC-8: no guard at the level steps and with no target; a failing suite does not stop it.
#[test]
fn when_it_runs() {
    let target = "[pyramid.target]\nunit = [70, 100]\n";
    // Worse than its baseline, yet skipped at the level steps.
    let f = fixture(target, Some((8, 2)), 5, 5, false);
    let (code, text) = check(&f, "steps");
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("pyramid: skipped: level steps"), "{text}");
    assert!(!text.contains("pyramid: fail"), "{text}");
    assert!(last_record(f.repo.path()).get("pyramid").is_none());

    // No target: no line and no field, at `head` and at `full`.
    let f = fixture("", Some((8, 2)), 5, 5, false);
    for level in ["head", "full", "steps"] {
        let (code, text) = check(&f, level);
        assert_eq!(code, 0, "{level}: {text}");
        assert!(
            !text.lines().any(|l| l.starts_with("pyramid:")),
            "{level}: {text}"
        );
        assert!(last_record(f.repo.path()).get("pyramid").is_none(), "{level}");
    }

    // A failing suite and a pyramid that passes: both are told, the result is fail.
    let f = fixture(target, Some((5, 5)), 5, 5, true);
    let (code, text) = check(&f, "head");
    assert_eq!(code, 1, "{text}");
    assert!(text.lines().any(|l| l == "pyramid: pass"), "{text}");
    let record = last_record(f.repo.path());
    assert_eq!(record["result"], "fail");
    assert_eq!(record["pyramid"]["outcome"], "pass");
    assert_eq!(record["pyramid"]["worse"], serde_json::json!([]));
}

// AC-5: no baseline at HEAD and no base commit: the check writes it, passes, and writes it again.
#[test]
fn no_baseline() {
    let f = fixture("[pyramid.target]\nunit = [70, 100]\n", None, 5, 5, false);
    let dir = f.repo.path();
    assert!(!dir.join("guards/pyramid.toml").exists());
    let want = "pyramid: pass, baseline written to guards/pyramid.toml; commit it";
    for round in 0..2 {
        if round == 1 {
            // The check refuses a tree with an uncommitted file, so the baseline is dropped unseen.
            std::fs::remove_file(dir.join("guards/pyramid.toml")).unwrap();
        }
        let (code, text) = check(&f, "head");
        assert_eq!(code, 0, "round {round}: {text}");
        assert!(text.lines().any(|l| l == want), "round {round}: {text}");
        let table: toml::Table = read(dir, "guards/pyramid.toml").parse().unwrap();
        let levels = table["levels"].as_table().unwrap();
        assert_eq!(levels["unit"].as_integer(), Some(5), "round {round}");
        assert_eq!(levels["system"].as_integer(), Some(5), "round {round}");
        assert_eq!(levels["component"].as_integer(), Some(0), "round {round}");
        assert_eq!(last_record(dir)["pyramid"]["outcome"], "pass", "round {round}");
    }
}

// AC-16: the base commit has the baseline, a ticket commit removes it: the guard fails and says why.
#[test]
fn removed_baseline() {
    let f = fixture(
        "[pyramid.target]\nunit = [50, 100]\n",
        Some((5, 5)),
        5,
        5,
        false,
    );
    let dir = f.repo.path();
    let rev = |spec: &str| -> String {
        let out = std::process::Command::new("git")
            .args(["rev-parse", spec])
            .current_dir(dir)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    let (red, green, tests) = (rev("HEAD~2"), rev("HEAD~1"), rev("HEAD"));
    // The history is made again: a base commit that holds the baseline, then the ticket commits.
    // The base commit holds the target too, so the ticket does not change it (STP-64).
    let config = read(dir, ".stapel/stapel.toml");
    git(dir, &["checkout", "-q", "-b", "ticket", &rev("HEAD~3")]);
    write(dir, ".stapel/stapel.toml", &config);
    write(
        dir,
        "guards/pyramid.toml",
        "[levels]\nunit = 5\ncomponent = 0\nlibrary-api = 0\nsystem = 5\ne2e = 0\n",
    );
    commit(dir, "the base");
    let base = rev("HEAD");
    for sha in [&red, &green, &tests] {
        git(dir, &["cherry-pick", "--keep-redundant-commits", sha]);
    }
    let path = dir.join(".stapel/tickets/ABC-1/state.json");
    let mut state = common::state_json(dir, "ABC-1");
    state["base"] = serde_json::Value::String(base);
    std::fs::write(&path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
    commit(dir, "ABC-1: the base of the ticket");
    // With the baseline still at HEAD the guard passes.
    let (code, text) = check(&f, "head");
    assert_eq!(code, 0, "{text}");
    assert!(!text.contains("baseline removed"), "{text}");
    git(dir, &["rm", "-q", "guards/pyramid.toml"]);
    commit(dir, "ABC-1: drop the baseline");
    for level in ["head", "full"] {
        let (code, text) = check(&f, level);
        assert_eq!(code, 1, "{level}: {text}");
        assert!(
            text.lines().any(
                |l| l == "pyramid: fail: baseline removed in this ticket: guards/pyramid.toml"
            ),
            "{level}: {text}"
        );
        assert!(!dir.join("guards/pyramid.toml").exists(), "{level}");
        let record = last_record(dir);
        assert_eq!(record["result"], "fail", "{level}");
        assert_eq!(record["pyramid"]["outcome"], "removed", "{level}");
        assert_eq!(record["target"]["outcome"], "same", "{level}");
        assert_eq!(
            record["pyramid"]["counts"],
            serde_json::json!({
                "unit": 5, "component": 0, "library-api": 0, "system": 5, "e2e": 0
            }),
            "{level}"
        );
        assert_eq!(record["pyramid"]["worse"], serde_json::json!([]), "{level}");
    }
}

// AC-6: a pass with no level worse and one better writes the pyramid as the baseline; the tree at another
// commit than the checked one writes nothing, with a baseline and with none (AC-5).
#[test]
fn tightened_baseline() {
    let target = "[pyramid.target]\nunit = [70, 100]\n";
    let f = fixture(target, Some((5, 5)), 7, 3, false);
    let dir = f.repo.path();
    let (code, text) = check(&f, "head");
    assert_eq!(code, 0, "{text}");
    let want = "pyramid: pass, baseline tightened in guards/pyramid.toml; commit it";
    assert!(text.lines().any(|l| l == want), "{text}");
    let table: toml::Table = read(dir, "guards/pyramid.toml").parse().unwrap();
    let levels = table["levels"].as_table().unwrap();
    assert_eq!(levels["unit"].as_integer(), Some(7));
    assert_eq!(levels["system"].as_integer(), Some(3));
    assert_eq!(last_record(dir)["pyramid"]["outcome"], "pass");

    // A guard commits in the working tree while the check runs, so HEAD is no more the checked commit.
    let mover = "[[guards.check]]\nname = \"mover\"\ncommand = 'R=$(git rev-parse --path-format=absolute --git-common-dir); git -C \"${R%/.git}\" -c user.name=mover -c user.email=mover.invalid commit -q --allow-empty -m moved'\n";
    for baseline in [Some((5, 5)), None] {
        let f = fixture(&format!("{target}\n{mover}"), baseline, 7, 3, false);
        let dir = f.repo.path();
        let rev = std::process::Command::new("git")
            .args(["rev-parse", "--short=7", "HEAD"])
            .current_dir(dir)
            .output()
            .unwrap();
        let checked = String::from_utf8_lossy(&rev.stdout).trim().to_string();
        let (code, text) = check(&f, "head");
        assert_eq!(code, 0, "{baseline:?}: {text}");
        let want = format!("pyramid: pass; baseline not written: checked {checked} is not HEAD");
        assert!(text.lines().any(|l| l == want), "{baseline:?}: {text}");
        let path = dir.join("guards/pyramid.toml");
        if baseline.is_some() {
            let kept = "[levels]\nunit = 5\ncomponent = 0\nlibrary-api = 0\nsystem = 5\ne2e = 0\n";
            assert_eq!(std::fs::read_to_string(path).unwrap(), kept);
        } else {
            assert!(!path.exists());
        }
    }
}

// AC-15: one level 3 points closer and one 2 points further, within the tolerance: nothing is written.
#[test]
fn no_creep() {
    let f = fixture(
        "[pyramid.target]\nunit = [0, 45]\nsystem = [0, 51]\n",
        Some((50, 50)),
        47,
        53,
        false,
    );
    let dir = f.repo.path();
    let before = read(dir, "guards/pyramid.toml");
    let (code, text) = check(&f, "head");
    assert_eq!(code, 0, "{text}");
    assert!(text.lines().any(|l| l == "pyramid: pass"), "{text}");
    assert!(!text.contains("baseline tightened"), "{text}");
    assert_eq!(read(dir, "guards/pyramid.toml"), before);
    assert_eq!(last_record(dir)["pyramid"]["outcome"], "pass");
}

// AC-7: a level outside its range that fails nothing prints a warning, and the check passes.
#[test]
fn outside_target_warns() {
    let f = fixture("[pyramid.target]\nunit = [70, 100]\n", Some((5, 5)), 5, 5, false);
    let (code, text) = check(&f, "head");
    assert_eq!(code, 0, "{text}");
    let warnings: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("warning: pyramid:"))
        .collect();
    assert_eq!(
        warnings,
        ["warning: pyramid: unit share 50.0 outside 70-100"],
        "{text}"
    );
    assert!(text.lines().any(|l| l == "pyramid: pass"), "{text}");
    assert_eq!(last_record(f.repo.path())["pyramid"]["outcome"], "pass");
}

// AC-10: a baseline that is not TOML, has a key that is no level, a count that is not a whole number of
// 0 or more, or is a folder or a symbolic link fails the guard with the path and a reason.
#[test]
fn bad_baseline() {
    let f = fixture("[pyramid.target]\nunit = [50, 100]\n", Some((5, 5)), 5, 5, false);
    let dir = f.repo.path();
    let prefix = "pyramid: fail: bad baseline guards/pyramid.toml: ";
    let reason = |text: &str| -> String {
        text.lines()
            .find_map(|l| l.strip_prefix(prefix))
            .unwrap_or_default()
            .to_string()
    };
    let texts = [
        ("not toml", "this is = = not toml\n"),
        ("huge", "[levels]\nunit = 5\nhuge = 1\n"),
        ("negative", "[levels]\nunit = -1\n"),
        ("float", "[levels]\nunit = 1.5\n"),
    ];
    for (name, text) in texts {
        write(dir, "guards/pyramid.toml", text);
        commit(dir, "ABC-1: a bad baseline");
        for level in ["head", "full"] {
            let (code, out) = check(&f, level);
            assert_eq!(code, 1, "{name} {level}: {out}");
            assert!(!reason(&out).is_empty(), "{name} {level}: {out}");
            let record = last_record(dir);
            assert_eq!(record["pyramid"]["outcome"], "bad-baseline", "{name} {level}");
        }
        if name == "huge" {
            assert_eq!(reason(&check(&f, "head").1), "huge is no level");
        }
        assert_eq!(read(dir, "guards/pyramid.toml"), text, "{name}");
    }
    // A folder.
    git(dir, &["rm", "-q", "-f", "guards/pyramid.toml"]);
    write(dir, "guards/pyramid.toml/inner.toml", "[levels]\nunit = 5\n");
    commit(dir, "ABC-1: a folder");
    for level in ["head", "full"] {
        let (code, out) = check(&f, level);
        assert_eq!(code, 1, "folder {level}: {out}");
        assert_eq!(reason(&out), "a folder", "folder {level}: {out}");
        assert_eq!(last_record(dir)["pyramid"]["outcome"], "bad-baseline", "folder {level}");
    }
    // A symbolic link to a good baseline.
    git(dir, &["rm", "-q", "-r", "-f", "guards/pyramid.toml"]);
    let _ = std::fs::remove_dir_all(dir.join("guards/pyramid.toml"));
    write(dir, "guards/real.toml", "[levels]\nunit = 5\nsystem = 5\n");
    std::os::unix::fs::symlink("real.toml", dir.join("guards/pyramid.toml")).unwrap();
    commit(dir, "ABC-1: a symbolic link");
    for level in ["head", "full"] {
        let (code, out) = check(&f, level);
        assert_eq!(code, 1, "symlink {level}: {out}");
        assert_eq!(reason(&out), "a symbolic link", "symlink {level}: {out}");
        assert_eq!(last_record(dir)["pyramid"]["outcome"], "bad-baseline", "symlink {level}");
    }
    assert!(std::fs::symlink_metadata(dir.join("guards/pyramid.toml"))
        .unwrap()
        .file_type()
        .is_symlink());
}

// AC-10 (fix XR1-6): a baseline with no `[levels]` table is a bad baseline, not all zeros.
#[test]
fn baseline_without_levels() {
    let f = fixture("[pyramid.target]\nunit = [50, 100]\n", Some((5, 5)), 5, 5, false);
    let dir = f.repo.path();
    for (name, text) in [("empty", ""), ("no levels", "x = 1\n")] {
        write(dir, "guards/pyramid.toml", text);
        commit(dir, "ABC-1: a baseline with no levels");
        for level in ["head", "full"] {
            let (code, out) = check(&f, level);
            assert_eq!(code, 1, "{name} {level}: {out}");
            assert!(
                out.lines()
                    .any(|l| l.starts_with("pyramid: fail: bad baseline guards/pyramid.toml: ")),
                "{name} {level}: {out}"
            );
            assert_eq!(
                last_record(dir)["pyramid"]["outcome"],
                "bad-baseline",
                "{name} {level}"
            );
        }
        assert_eq!(read(dir, "guards/pyramid.toml"), text, "{name}");
    }
}

// AC-9: the written baseline, committed alone, keeps the check current; another count or another file
// in the same commit makes it stale.
#[test]
fn baseline_commit_keeps_check() {
    let f = fixture("[pyramid.target]\nunit = [70, 100]\n", None, 5, 5, false);
    let dir = f.repo.path();
    let status = || {
        let out = stapel(dir)
            .arg("status")
            .env("HOME", &f.home)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let (code, text) = check(&f, "head");
    assert_eq!(code, 0, "{text}");
    let written = read(dir, "guards/pyramid.toml");
    // The written baseline, committed alone: current.
    commit(dir, "ABC-1: the baseline");
    let now = status();
    assert!(now.contains("check: pass at"), "{now}");
    // Another count in the baseline: stale.
    write(dir, "guards/pyramid.toml", &written.replace("unit = 5", "unit = 4"));
    commit(dir, "ABC-1: another count");
    let now = status();
    assert!(now.contains("check: stale"), "{now}");
    // The right baseline with another file in the same commit: stale.
    write(dir, "guards/pyramid.toml", &written);
    write(dir, "other.txt", "other\n");
    commit(dir, "ABC-1: the baseline and another file");
    let now = status();
    assert!(now.contains("check: stale"), "{now}");
}

// AC-9 (fix XR1-4, CR1-2, DR-1): a pass within the tolerance writes no baseline; a later commit of only
// the baseline, set to the record's counts, makes the check stale.
#[test]
fn baseline_commit_needs_write() {
    let f = fixture("[pyramid.target]\nunit = [50, 100]\n", Some((10, 10)), 9, 11, false);
    let dir = f.repo.path();
    let (code, text) = check(&f, "head");
    assert_eq!(code, 0, "{text}");
    let before = read(dir, "guards/pyramid.toml");
    assert!(before.contains("unit = 10"), "{before}");
    let counts = last_record(dir)["pyramid"]["counts"].clone();
    assert_eq!(counts["unit"], 9, "{counts}");
    assert_eq!(counts["system"], 11, "{counts}");
    // The run wrote nothing; the baseline set to its counts, committed alone, is a change.
    write(
        dir,
        "guards/pyramid.toml",
        &before
            .replace("unit = 10", "unit = 9")
            .replace("system = 10", "system = 11"),
    );
    commit(dir, "ABC-1: the loosened baseline");
    let out = stapel(dir)
        .arg("status")
        .env("HOME", &f.home)
        .output()
        .unwrap();
    let now = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(now.contains("check: stale"), "{now}");
}

// AC-3, AC-8 (fix XR1-1): the `pyramid:` lines are on stdout and none is on stderr; the AC-7 warning is on
// stderr only.
#[test]
fn guard_lines_on_stdout() {
    // Exit code, stdout and stderr, apart, of `stapel check ABC-1 --level <level>`.
    let streams = |f: &Fixture, level: &str| -> (i32, String, String) {
        let out = stapel(f.repo.path())
            .args(["check", "ABC-1", "--level", level])
            .env("HOME", &f.home)
            .output()
            .unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let target = "[pyramid.target]\nunit = [70, 100]\n";

    // A worse level.
    let f = fixture(target, Some((8, 2)), 5, 5, false);
    let (code, out, err) = streams(&f, "head");
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.lines().any(|l| l == "pyramid: fail"), "{out}");
    assert!(
        out.lines()
            .any(|l| l == "pyramid: unit distance 20.0 baseline 0.0 tolerance 5"),
        "{out}"
    );
    assert!(!err.contains("pyramid:"), "{err}");

    // The level steps.
    let (code, out, err) = streams(&f, "steps");
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.lines().any(|l| l == "pyramid: skipped: level steps"),
        "{out}"
    );
    assert!(!err.contains("pyramid:"), "{err}");

    // The warning of a level outside its range: on stderr only.
    let f = fixture(target, Some((5, 5)), 5, 5, false);
    let (code, out, err) = streams(&f, "head");
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        err.lines()
            .any(|l| l == "warning: pyramid: unit share 50.0 outside 70-100"),
        "{err}"
    );
    assert!(!out.contains("warning: pyramid:"), "{out}");
    assert!(out.lines().any(|l| l == "pyramid: pass"), "{out}");
}

// AC-18 (fix XR1-2): a committed baseline whose counts sum to 0 is no baseline: the check writes the
// pyramid and passes, though the tests of a level are far from their range.
#[test]
fn empty_baseline() {
    let f = fixture("[pyramid.target]\nunit = [30, 60]\n", Some((0, 0)), 1, 10, false);
    let (code, text) = check(&f, "head");
    assert_eq!(code, 0, "{text}");
    assert!(
        text.lines()
            .any(|l| l == "pyramid: pass, baseline written to guards/pyramid.toml; commit it"),
        "{text}"
    );
    assert!(!text.contains("pyramid: fail"), "{text}");
    let table: toml::Table = read(f.repo.path(), "guards/pyramid.toml").parse().unwrap();
    let levels = table["levels"].as_table().unwrap();
    assert_eq!(levels["unit"].as_integer(), Some(1));
    assert_eq!(levels["system"].as_integer(), Some(10));
    let record = last_record(f.repo.path());
    assert_eq!(record["result"], "pass");
    assert_eq!(record["pyramid"]["outcome"], "pass");
}

// AC-18 (fix XR2-1, XR2-4): a baseline of sum 0 at HEAD is no baseline only when the base commit has none
// or one of sum 0; against a base baseline above 0 it fails as removed; a pyramid of sum 0 never tightens.
#[test]
fn emptied_baseline() {
    // Remakes the history on a base commit that holds `base` as its baseline, then the ticket commits.
    fn remade(f: &Fixture, base: &str) {
        let dir = f.repo.path();
        let rev = |spec: &str| -> String {
            let out = std::process::Command::new("git")
                .args(["rev-parse", spec])
                .current_dir(dir)
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        };
        let (red, green, tests) = (rev("HEAD~2"), rev("HEAD~1"), rev("HEAD"));
        // The base commit holds the target too, so the ticket does not change it (STP-64).
        let config = read(dir, ".stapel/stapel.toml");
        git(dir, &["checkout", "-q", "-b", "ticket", &rev("HEAD~3")]);
        write(dir, ".stapel/stapel.toml", &config);
        write(dir, "guards/pyramid.toml", base);
        commit(dir, "the base");
        let base_sha = rev("HEAD");
        for sha in [&red, &green, &tests] {
            git(dir, &["cherry-pick", "--keep-redundant-commits", "-X", "theirs", sha]);
        }
        let path = dir.join(".stapel/tickets/ABC-1/state.json");
        let mut state = common::state_json(dir, "ABC-1");
        state["base"] = serde_json::Value::String(base_sha);
        std::fs::write(&path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
        commit(dir, "ABC-1: the base of the ticket");
    }
    let real = "[levels]\nunit = 10\ncomponent = 0\nlibrary-api = 0\nsystem = 10\ne2e = 0\n";
    let zeros = "[levels]\nunit = 0\ncomponent = 0\nlibrary-api = 0\nsystem = 0\ne2e = 0\n";
    let target = "[pyramid.target]\nunit = [30, 60]\n";

    // The base commit has a real baseline; the ticket empties it (no keys, then all zeros): removed.
    for emptied in ["[levels]\n", zeros] {
        let f = fixture(target, Some((0, 0)), 1, 10, false);
        remade(&f, real);
        let dir = f.repo.path();
        write(dir, "guards/pyramid.toml", emptied);
        commit(dir, "ABC-1: empty the baseline");
        let (code, text) = check(&f, "head");
        assert_eq!(code, 1, "{emptied}: {text}");
        assert!(
            text.lines().any(
                |l| l == "pyramid: fail: baseline removed in this ticket: guards/pyramid.toml"
            ),
            "{emptied}: {text}"
        );
        assert_eq!(read(dir, "guards/pyramid.toml"), emptied, "{emptied}");
        let record = last_record(dir);
        assert_eq!(record["pyramid"]["outcome"], "removed", "{emptied}");
        assert_eq!(record["target"]["outcome"], "same", "{emptied}");
    }

    // The base commit has a baseline of all zeros: the empty baseline is none, the pyramid is written.
    let f = fixture(target, Some((0, 0)), 1, 10, false);
    remade(&f, zeros);
    let (code, text) = check(&f, "head");
    assert_eq!(code, 0, "{text}");
    assert!(
        text.lines()
            .any(|l| l == "pyramid: pass, baseline written to guards/pyramid.toml; commit it"),
        "{text}"
    );
    let table: toml::Table = read(f.repo.path(), "guards/pyramid.toml").parse().unwrap();
    assert_eq!(table["levels"]["system"].as_integer(), Some(10));

    // A ticket whose tests lose every level against a baseline above 0: the baseline stays.
    let f = fixture(target, Some((10, 10)), 1, 10, false);
    let dir = f.repo.path();
    git(
        dir,
        &["rm", "-q", "crates/tiny/tests/basic.rs", "crates/tiny/tests/sys.rs"],
    );
    write(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\npub fn two() {}\n");
    commit(dir, "ABC-1: the tests are gone");
    let before = read(dir, "guards/pyramid.toml");
    let (_, text) = check(&f, "head");
    assert!(!text.contains("baseline tightened"), "{text}");
    assert_eq!(read(dir, "guards/pyramid.toml"), before, "{text}");
}
