//! STP-35: the step cache of `stapel check` and the fields of the record that it reads.

mod common;

use common::{commit, last_record, read, recording_fake, stapel, write};
use std::path::Path;
use tempfile::TempDir;

/// A repository with a one-crate workspace, ticket ABC-1 and one passing step (a RED, then its
/// GREEN), all committed. The fake cargo compiles nothing.
fn repo_with_a_step() -> TempDir {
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
    repo
}

/// `stapel check ABC-1` with the fake cargo first on the path; the exit code must be 0.
fn check(dir: &Path, args: &[&str]) {
    let bin = tempfile::tempdir().unwrap();
    common::fake_cargo(bin.path());
    let path = std::env::var_os("PATH").unwrap();
    let mut paths = vec![bin.path().to_path_buf()];
    paths.extend(std::env::split_paths(&path));
    let out = stapel(dir)
        .args(["check", "ABC-1"])
        .args(args)
        .env("PATH", std::env::join_paths(paths).unwrap())
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn is_hash(v: &serde_json::Value) -> bool {
    v.as_str()
        .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
}

// AC-6: the record has the fields that a later check reads.
#[test]
fn record_fields() {
    let repo = repo_with_a_step();
    let dir = repo.path();
    check(dir, &[]);
    let record = last_record(dir);
    assert_eq!(record["level"], "head", "{record}");
    assert!(is_hash(&record["lock"]), "lock: {record}");
    let toolchain = record["toolchain"].as_str().unwrap_or("");
    assert!(toolchain.contains("cargo"), "toolchain: {record}");
    let plan = record["plan_hash"].as_str().unwrap_or("");
    assert!(
        plan.strip_prefix("sha256:").is_some_and(|h| h.len() == 64),
        "plan_hash: {record}"
    );
    assert_eq!(record["suite_exclude"], serde_json::json!([]), "{record}");
    let steps = record["steps"].as_array().unwrap();
    assert!(!steps.is_empty(), "{record}");
    for step in steps {
        assert!(is_hash(&step["tests_hash"]), "tests_hash: {step}");
    }

    check(dir, &["--level", "full"]);
    assert_eq!(last_record(dir)["level"], "full");
    check(dir, &["--level", "steps"]);
    assert_eq!(last_record(dir)["level"], "steps");
}

/// Sets `[check] cargo` to `cargo` and commits it.
fn set_cargo_key(dir: &Path, cargo: &str) {
    let text = read(dir, ".stapel/stapel.toml");
    let text: String = text
        .lines()
        .map(|l| {
            if l.starts_with("timeout_secs = ") {
                format!("{l}\ncargo = \"{cargo}\"\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    write(dir, ".stapel/stapel.toml", &text);
    commit(dir, "ABC-1: the cargo key");
}

/// Runs `stapel check ABC-1` (exit 0 expected); returns its output and the number of cargo runs
/// of a step's tests (`--exact`) that the log holds, after emptying the log first.
fn run_logged(dir: &Path, log: &Path) -> (String, usize) {
    std::fs::write(log, "").unwrap();
    let out = stapel(dir).args(["check", "ABC-1"]).output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{text}");
    let runs = std::fs::read_to_string(log)
        .unwrap()
        .lines()
        .filter(|l| l.contains("--exact"))
        .count();
    (text, runs)
}

// AC-4: a second check runs no test of the step at RED and GREEN; a third keeps the first `from`.
#[test]
fn reuses_a_passing_step() {
    let repo = repo_with_a_step();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let log = scripts.path().join("log");
    set_cargo_key(dir, &recording_fake(scripts.path(), &log));

    let (text, runs) = run_logged(dir, &log);
    assert_eq!(runs, 3, "RED, GREEN and HEAD run at the first check: {text}");
    let first_id = last_record(dir)["id"].as_str().unwrap().to_string();

    let (text, runs) = run_logged(dir, &log);
    assert_eq!(runs, 1, "only HEAD runs: {text}");
    assert!(text.contains(&format!("cached from {first_id}")), "{text}");
    let second = last_record(dir);
    assert_eq!(second["steps"][0]["outcome"], "cached", "{second}");
    assert_eq!(second["steps"][0]["from"], first_id.as_str(), "{second}");

    let (text, runs) = run_logged(dir, &log);
    assert_eq!(runs, 1, "{text}");
    let third = last_record(dir);
    assert_ne!(third["id"], second["id"]);
    assert_eq!(third["steps"][0]["outcome"], "cached", "{third}");
    assert_eq!(third["steps"][0]["from"], first_id.as_str(), "{third}");
}

// AC-5: one part of the key differs, or the record is no source: the step runs at RED, GREEN, HEAD.
#[test]
fn a_changed_key_runs_the_step() {
    let repo = repo_with_a_step();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let log = scripts.path().join("log");
    set_cargo_key(dir, &recording_fake(scripts.path(), &log));
    let (text, runs) = run_logged(dir, &log);
    assert_eq!(runs, 3, "{text}");
    let original = last_record(dir);
    let path = dir.join(".stapel/tickets/ABC-1/runs.jsonl");
    let zeros = "0".repeat(64);

    type Edit = Box<dyn Fn(&mut serde_json::Value)>;
    let z = zeros.clone();
    let z2 = zeros.clone();
    let variants: Vec<(&str, Option<Edit>)> = vec![
        ("unchanged", None),
        ("green", Some(Box::new(|r| r["steps"][0]["green"] = "1".repeat(40).into()))),
        ("red", Some(Box::new(|r| r["steps"][0]["red"] = "2".repeat(40).into()))),
        ("tests_hash", Some(Box::new(move |r| r["steps"][0]["tests_hash"] = z.clone().into()))),
        ("lock", Some(Box::new(move |r| r["lock"] = z2.clone().into()))),
        ("toolchain", Some(Box::new(|r| r["toolchain"] = "another cargo".into()))),
        ("tool", Some(Box::new(|r| r["tool"] = "stapel 0.0.0-other".into()))),
        ("fail", Some(Box::new(|r| r["result"] = "fail".into()))),
        ("no-red", Some(Box::new(|r| r["steps"][0]["outcome"] = "no-red".into()))),
        (
            "no tests_hash",
            Some(Box::new(|r| {
                r["steps"][0].as_object_mut().unwrap().remove("tests_hash");
            })),
        ),
        (
            "no lock",
            Some(Box::new(|r| {
                r.as_object_mut().unwrap().remove("lock");
            })),
        ),
        ("ticket", Some(Box::new(|r| r["ticket"] = "ABC-2".into()))),
    ];

    for (name, edit) in &variants {
        let mut record = original.clone();
        if let Some(edit) = edit {
            edit(&mut record);
        }
        std::fs::write(&path, format!("{record}\n")).unwrap();
        let (text, runs) = run_logged(dir, &log);
        if edit.is_none() {
            assert_eq!(runs, 1, "{name}: {text}");
            assert!(text.contains("cached from"), "{name}: {text}");
        } else {
            assert_eq!(runs, 3, "{name}: {text}");
            assert!(!text.contains("cached from"), "{name}: {text}");
            assert_ne!(last_record(dir)["steps"][0]["outcome"], "cached", "{name}");
        }
    }

    // A malformed line is no source and does not stop the check.
    std::fs::write(&path, format!("not json\n{original}\n")).unwrap();
    let (text, runs) = run_logged(dir, &log);
    assert_eq!(runs, 1, "{text}");
    // No record at all: nothing is cached.
    std::fs::write(&path, "").unwrap();
    let (text, runs) = run_logged(dir, &log);
    assert_eq!(runs, 3, "{text}");
}

// AC-5, XR2-1: a later RED that changes the lock file at HEAD makes the earlier steps run again:
// `Cargo.lock` under cargo, a nested `package-lock.json` under junit.
#[test]
fn a_changed_lock_file_runs_the_step() {
    // cargo
    let repo = repo_with_a_step();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let log = scripts.path().join("log");
    set_cargo_key(dir, &recording_fake(scripts.path(), &log));
    let (text, runs) = run_logged(dir, &log);
    assert_eq!(runs, 3, "{text}");

    // Control: a second step that leaves the lock file alone keeps step 1 cached.
    write(
        dir,
        "crates/tiny/tests/second.rs",
        "#[test]\nfn needs_three() {\n    // fake: needs pub fn three\n}\n",
    );
    commit(dir, "ABC-1 step 2 RED: three is missing");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        "pub fn one() {}\npub fn two() {}\npub fn three() {}\n",
    );
    commit(dir, "ABC-1 step 2 GREEN: three");
    let (text, _) = run_logged(dir, &log);
    assert_eq!(last_record(dir)["steps"][0]["outcome"], "cached", "{text}");

    // A third step whose RED changes `Cargo.lock`: steps 1 and 2 run again.
    write(
        dir,
        "crates/tiny/tests/third.rs",
        "#[test]\nfn needs_four() {\n    // fake: needs pub fn four\n}\n",
    );
    write(
        dir,
        "Cargo.lock",
        "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.1\"\n",
    );
    commit(dir, "ABC-1 step 3 RED: four is missing");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        "pub fn one() {}\npub fn two() {}\npub fn three() {}\npub fn four() {}\n",
    );
    commit(dir, "ABC-1 step 3 GREEN: four");
    let (text, _) = run_logged(dir, &log);
    let record = last_record(dir);
    assert_eq!(record["steps"][0]["outcome"], "pass", "{text}");
    assert_eq!(record["steps"][1]["outcome"], "pass", "{text}");
    assert!(!text.contains("cached from"), "{text}");

    // junit
    let repo = common::junit_repo();
    let dir = repo.dir();
    let ok = |repo: &common::JunitRepo| {
        let out = stapel(repo.dir()).args(["check", "ABC-1"]).output().unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.code(), Some(0), "{text}");
        (text, last_record(repo.dir()))
    };
    write(
        dir,
        "__tests__/x.test.ts",
        "it(\"one\", () => { /* needs src/ok1.ts */ });\n",
    );
    commit(dir, "ABC-1 step 1 RED: one");
    write(dir, "src/ok1.ts", "export const ok = 1;\n");
    commit(dir, "ABC-1 step 1 GREEN: one");
    let (text, record) = ok(&repo);
    assert_eq!(record["steps"][0]["outcome"], "pass", "{text}");

    write(
        dir,
        "__tests__/y.test.ts",
        "it(\"two\", () => { /* needs src/ok2.ts */ });\n",
    );
    commit(dir, "ABC-1 step 2 RED: two");
    write(dir, "src/ok2.ts", "export const ok = 2;\n");
    commit(dir, "ABC-1 step 2 GREEN: two");
    let (text, record) = ok(&repo);
    assert_eq!(record["steps"][0]["outcome"], "cached", "{text}");
    assert_eq!(record["steps"][1]["outcome"], "pass", "{text}");

    // The lock file is no test: step 3 itself ends `red-changes-code`; steps 1 and 2 are the subject.
    write(
        dir,
        "__tests__/z.test.ts",
        "it(\"three\", () => { /* needs src/ok3.ts */ });\n",
    );
    write(dir, "web/package-lock.json", "{\"lockfileVersion\": 3}\n");
    commit(dir, "ABC-1 step 3 RED: three");
    write(dir, "src/ok3.ts", "export const ok = 3;\n");
    commit(dir, "ABC-1 step 3 GREEN: three");
    let out = stapel(dir).args(["check", "ABC-1"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let record = last_record(dir);
    assert_eq!(record["steps"][0]["outcome"], "pass", "{text}");
    assert_eq!(record["steps"][1]["outcome"], "pass", "{text}");
    assert!(!text.contains("cached from"), "{text}");
}

// STP-86 AC-1: the whole record that `stapel check` appends, field by field in order, with its ids,
// times and folders replaced: a pass and a fail under cargo (a cached step, project commands, guards, a
// pyramid target and a `history:` line), a pass under junit and the check of a closed ticket.
#[test]
fn record_text() {
    use stapel_testkit::fake_cargo_path;

    /// The newest check record of ABC-1 as one line of text; `folders` are `(path, name)`.
    fn normal(dir: &Path, folders: &[(&Path, &str)]) -> String {
        fn walk(v: &mut serde_json::Value, zero: bool, folders: &[(String, String)]) {
            match v {
                serde_json::Value::Object(map) => {
                    for (k, item) in map.iter_mut() {
                        walk(item, zero || k == "times" || k == "slot_wait", folders);
                    }
                }
                serde_json::Value::Array(items) => {
                    for item in items {
                        walk(item, zero, folders);
                    }
                }
                serde_json::Value::Number(_) if zero => *v = serde_json::json!(0),
                serde_json::Value::String(s) => {
                    for (path, name) in folders {
                        *s = s.replace(path.as_str(), name);
                    }
                    let hex = |t: &str| t.bytes().all(|b| b.is_ascii_hexdigit());
                    if s.len() == 40 && hex(s) {
                        *s = "<sha>".to_string();
                    } else if s.len() == 14 && s.starts_with("c-") && hex(&s[2..]) {
                        *s = "<id>".to_string();
                    }
                }
                _ => {}
            }
        }
        let mut names: Vec<(String, String)> = Vec::new();
        for (path, name) in folders {
            names.push((path.display().to_string(), name.to_string()));
            if let Ok(real) = path.canonicalize() {
                names.push((real.display().to_string(), name.to_string()));
            }
        }
        names.sort_by_key(|(p, _)| std::cmp::Reverse(p.len()));
        let mut record = last_record(dir);
        walk(&mut record, false, &names);
        let map = record.as_object_mut().unwrap();
        for (key, text) in [("id", "<id>"), ("at", "<at>"), ("tool", "<tool>"), ("log", "<log>")] {
            if let Some(v) = map.get_mut(key) {
                *v = serde_json::json!(text);
            }
        }
        // The hash of the Plan section is a fact of the ticket template, not of the record.
        if let Some(v) = map.get_mut("plan_hash") {
            let whole = v.as_str().is_some_and(|h| h.len() == 71 && h.starts_with("sha256:"));
            assert!(whole, "plan_hash: {v}");
            *v = serde_json::json!("sha256:<hash>");
        }
        record.to_string()
    }

    let mut actual = String::new();

    // Cargo: a pass with a cached step, then a fail.
    {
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
            "#[test]\nfn loose_0() {\n    // fake: needs pub fn two\n}\n",
        );
        commit(dir, "ABC-1 step 1 RED: two is missing");
        write(
            dir,
            "crates/tiny/src/lib.rs",
            "pub fn one() {}\npub fn two() {}\n",
        );
        commit(dir, "ABC-1 step 1 GREEN: two");
        commit(dir, "ABC-1: tidy\n\nhistory: tidy the names");

        let scratch = tempfile::tempdir().unwrap();
        let cargo = common::fake_cargo(scratch.path());
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let config: String = read(dir, ".stapel/stapel.toml")
            .lines()
            .map(|l| {
                if l.starts_with("timeout_secs = ") {
                    format!("timeout_secs = 3600\ncargo = \"{cargo}\"\nproject = ['true', 'echo done']\n")
                } else {
                    format!("{l}\n")
                }
            })
            .collect();
        write(
            dir,
            ".stapel/stapel.toml",
            &format!(
                "{config}\n[guards]\ndir = \"guards\"\n\n[[guards.check]]\nname = \"good\"\ncommand = 'true'\n\n\
                 [pyramid.target]\nunit = [0, 100]\n"
            ),
        );
        commit(dir, "ABC-1: the check keys");
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", fake_cargo_path(&scratch.path().join("bin")))
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        let run = |dir: &Path| {
            let out = stapel(dir)
                .args(["check", "ABC-1", "--level", "head"])
                .env("HOME", &home)
                .env_remove("STAPEL_CARGO_LOCK_HELD")
                .output()
                .unwrap();
            (
                out.status.code(),
                format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                ),
            )
        };
        // The first check writes the baseline of the pyramid; it is committed, and the next check caches.
        let (code, text) = run(dir);
        assert_eq!(code, Some(0), "{text}");
        commit(dir, "ABC-1: the baseline");
        let (code, text) = run(dir);
        assert_eq!(code, Some(0), "{text}");
        let folders: [(&Path, &str); 2] = [(dir, "<repo>"), (scratch.path(), "<tools>")];
        actual.push_str(&format!("== cargo pass ==\n{}\n", normal(dir, &folders)));

        // A guard that fails.
        let text = read(dir, ".stapel/stapel.toml");
        write(
            dir,
            ".stapel/stapel.toml",
            &format!("{text}\n[[guards.check]]\nname = \"bad\"\ncommand = 'exit 3'\n"),
        );
        commit(dir, "ABC-1: a failing guard");
        let (code, text) = run(dir);
        assert_eq!(code, Some(1), "{text}");
        actual.push_str(&format!("== cargo fail ==\n{}\n", normal(dir, &folders)));
    }

    // Cargo, a closed ticket: the record has the end of its range.
    {
        let repo = repo_with_a_step();
        let dir = repo.path();
        let scratch = tempfile::tempdir().unwrap();
        set_cargo_key(dir, &common::fake_cargo(scratch.path()));
        let path = dir.join(".stapel/tickets/ABC-1/state.json");
        let mut state: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        state["closed"] =
            serde_json::json!({"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"});
        std::fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&state).unwrap()))
            .unwrap();
        commit(dir, "ABC-1: closed");
        let out = stapel(dir).args(["check", "ABC-1"]).output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
        let folders: [(&Path, &str); 2] = [(dir, "<repo>"), (scratch.path(), "<tools>")];
        actual.push_str(&format!("== closed ==\n{}\n", normal(dir, &folders)));
    }

    // Cargo, a step that fails at HEAD: the failing tests of the suite are in the record.
    {
        let repo = repo_with_a_step();
        let dir = repo.path();
        let scratch = tempfile::tempdir().unwrap();
        set_cargo_key(dir, &common::fake_cargo(scratch.path()));
        write(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
        commit(dir, "ABC-1: drop two");
        let out = stapel(dir).args(["check", "ABC-1"]).output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(1),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
        let folders: [(&Path, &str); 2] = [(dir, "<repo>"), (scratch.path(), "<tools>")];
        actual.push_str(&format!("== cargo step fail ==\n{}\n", normal(dir, &folders)));
    }

    // Junit: a pass.
    {
        let repo = common::junit_repo();
        let dir = repo.dir();
        write(
            dir,
            "__tests__/x.test.ts",
            "it(\"one\", () => { /* needs src/ok1.ts */ });\n",
        );
        commit(dir, "ABC-1 step 1 RED: one");
        write(dir, "src/ok1.ts", "export const ok = 1;\n");
        commit(dir, "ABC-1 step 1 GREEN: one");
        let out = stapel(dir).args(["check", "ABC-1"]).output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
        let folders: [(&Path, &str); 2] = [(dir, "<repo>"), (repo.tools.path(), "<tools>")];
        actual.push_str(&format!("== junit pass ==\n{}\n", normal(dir, &folders)));
    }

    let golden = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/check_record.txt"),
    )
    .unwrap_or_default();
    assert_eq!(actual, golden, "actual:\n{actual}");
}

// STP-86 AC-2: each reader of `runs.jsonl` takes the records that it takes today and nothing else, and
// reads from a record what it reads today. Every case builds the lines of the file, runs the command of
// the reader and compares what the command says with a record that is taken and one that is not.
#[test]
fn odd_records() {
    use serde_json::json;

    let mut failed: Vec<String> = Vec::new();
    let mut same = |label: &str, got: &str, want: &str| {
        if got != want {
            failed.push(format!("{label}:\n  got:  {got}\n  want: {want}"));
        }
    };
    /// The bytes of a file of these lines.
    fn text_of(lines: &[Vec<u8>]) -> Vec<u8> {
        let mut out = Vec::new();
        for line in lines {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
        out
    }
    fn json_line(v: &serde_json::Value) -> Vec<u8> {
        v.to_string().into_bytes()
    }
    /// A line of 70000 bytes.
    fn long_line(v: &serde_json::Value) -> Vec<u8> {
        let mut v = v.clone();
        v["pad"] = serde_json::json!("x".repeat(70_000));
        v.to_string().into_bytes()
    }
    /// A line of exactly `n` bytes, without its newline.
    fn sized(v: &serde_json::Value, n: usize) -> Vec<u8> {
        let mut v = v.clone();
        v["pad"] = serde_json::json!("");
        let have = v.to_string().len();
        v["pad"] = serde_json::json!("x".repeat(n - have));
        let line = v.to_string().into_bytes();
        assert_eq!(line.len(), n);
        line
    }
    /// A line that is no UTF-8.
    fn bytes_line() -> Vec<u8> {
        vec![b'{', 0xff, 0xfe, b'}']
    }
    fn put(dir: &Path, lines: &[Vec<u8>]) {
        std::fs::write(dir.join(".stapel/tickets/ABC-1/runs.jsonl"), text_of(lines)).unwrap();
    }
    fn put_at(path: &Path, lines: &[Vec<u8>]) {
        std::fs::write(path, text_of(lines)).unwrap();
    }
    fn head_of(dir: &Path) -> String {
        common::git_in(dir, &["rev-parse", "HEAD"]).trim().to_string()
    }

    // ---- stapel status: the line `check:` ----
    {
        let repo = repo_with_a_step();
        let dir = repo.path();
        let head = head_of(dir);
        let status = |dir: &Path| -> String {
            let out = stapel(dir).args(["status", "ABC-1"]).output().unwrap();
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .find(|l| l.starts_with("check:"))
                .unwrap_or("(no check line)")
                .to_string()
        };
        let rec = |id: &str, extra: serde_json::Value| -> serde_json::Value {
            let mut v = json!({"v": 1, "kind": "check", "id": id, "ticket": "ABC-1",
                "head": head, "result": "pass", "level": "head"});
            for (k, x) in extra.as_object().unwrap() {
                if x.is_null() && k.starts_with('-') {
                    v.as_object_mut().unwrap().remove(&k[1..]);
                } else {
                    v[k] = x.clone();
                }
            }
            v
        };
        let ok = format!("check: pass at {}", &head[..7]);
        let unknown = |sha: &str| format!("check: stale (unknown commit {})", &sha[..7]);
        let a40 = "a".repeat(40);
        let older = rec("c-old", json!({}));
        let gone = |extra: serde_json::Value| {
            let mut m = json!({"head": a40});
            for (k, x) in extra.as_object().unwrap() {
                m[k] = x.clone();
            }
            rec("c-new", m)
        };
        type Case = (&'static str, Vec<Vec<u8>>, String);
        let cases: Vec<Case> = vec![
            ("no file", vec![], "check: none".to_string()),
            (
                "no v: not taken",
                vec![json_line(&older), json_line(&gone(json!({"-v": null})))],
                ok.clone(),
            ),
            (
                "v 2: not taken",
                vec![json_line(&older), json_line(&gone(json!({"v": 2})))],
                ok.clone(),
            ),
            (
                "v 1 as text: not taken",
                vec![json_line(&older), json_line(&gone(json!({"v": "1"})))],
                ok.clone(),
            ),
            (
                "70000 bytes: not taken",
                vec![json_line(&older), long_line(&gone(json!({})))],
                ok.clone(),
            ),
            (
                "65535 bytes: taken",
                vec![json_line(&older), sized(&gone(json!({})), 65_535)],
                unknown(&a40),
            ),
            (
                "65536 bytes: not taken",
                vec![json_line(&older), sized(&gone(json!({})), 65_536)],
                ok.clone(),
            ),
            (
                "a byte that is no UTF-8 after: the line before is taken",
                vec![json_line(&older), json_line(&gone(json!({}))), bytes_line()],
                unknown(&a40),
            ),
            (
                "a byte that is no UTF-8 before",
                vec![bytes_line(), json_line(&older), json_line(&gone(json!({})))],
                unknown(&a40),
            ),
            (
                "an id of 64 digits is taken",
                vec![json_line(&older), json_line(&gone(json!({"head": "b".repeat(64)})))],
                unknown(&"b".repeat(64)),
            ),
            (
                "an id of 41 digits is not",
                vec![json_line(&older), json_line(&gone(json!({"head": "b".repeat(41)})))],
                ok.clone(),
            ),
            (
                "an id of 39 digits is not",
                vec![json_line(&older), json_line(&gone(json!({"head": "b".repeat(39)})))],
                ok.clone(),
            ),
            (
                "an id with a letter that is no digit is not",
                vec![json_line(&older), json_line(&gone(json!({"head": format!("{}g", "b".repeat(39))})))],
                ok.clone(),
            ),
            (
                "head that is no text: not taken",
                vec![json_line(&older), json_line(&gone(json!({"head": 5})))],
                ok.clone(),
            ),
            (
                "result that is no pass or fail: not taken",
                vec![
                    json_line(&older),
                    json_line(&gone(json!({"result": "PASS"}))),
                ],
                ok.clone(),
            ),
            (
                "result that is no text: not taken",
                vec![json_line(&older), json_line(&gone(json!({"result": 1})))],
                ok.clone(),
            ),
            (
                "no result: not taken",
                vec![json_line(&older), json_line(&gone(json!({"-result": null})))],
                ok.clone(),
            ),
            (
                "a fail is taken",
                vec![json_line(&older), json_line(&rec("c-new", json!({"result": "fail"})))],
                format!("check: fail at {}", &head[..7]),
            ),
            (
                "another kind: not taken",
                vec![json_line(&older), json_line(&gone(json!({"kind": "decision"})))],
                ok.clone(),
            ),
            (
                "another ticket field: taken",
                vec![json_line(&older), json_line(&gone(json!({"ticket": "ABC-2"})))],
                unknown(&a40),
            ),
            (
                "no id: taken",
                vec![json_line(&older), json_line(&gone(json!({"-id": null})))],
                unknown(&a40),
            ),
            (
                "no level: full",
                vec![json_line(&rec("c-new", json!({"-level": null})))],
                ok.clone(),
            ),
            (
                "level steps",
                vec![json_line(&rec("c-new", json!({"level": "steps"})))],
                format!("{ok} (level steps)"),
            ),
            (
                "an unknown level: full",
                vec![json_line(&rec("c-new", json!({"level": "Steps"})))],
                ok.clone(),
            ),
            (
                "an empty level: full",
                vec![json_line(&rec("c-new", json!({"level": ""})))],
                ok.clone(),
            ),
            (
                "a level that is no text: full",
                vec![json_line(&rec("c-new", json!({"level": 1})))],
                ok.clone(),
            ),
            (
                "level head, full",
                vec![
                    json_line(&rec("c-new", json!({"level": "full"}))),
                ],
                ok.clone(),
            ),
            (
                "a plan hash that is no text: as no hash",
                vec![json_line(&rec("c-new", json!({"plan_hash": 5})))],
                ok.clone(),
            ),
        ];
        for (name, lines, want) in cases {
            put(dir, &lines);
            same(&format!("status: {name}"), &status(dir), &want);
        }
        // `runs.jsonl` is a folder: as with no record.
        let runs = dir.join(".stapel/tickets/ABC-1/runs.jsonl");
        std::fs::remove_file(&runs).unwrap();
        std::fs::create_dir(&runs).unwrap();
        same("status: a folder", &status(dir), "check: none");
        std::fs::remove_dir(&runs).unwrap();
    }

    // ---- stapel status: the counts of the baseline of the pyramid ----
    {
        let repo = repo_with_a_step();
        let dir = repo.path();
        let toml = read(dir, ".stapel/stapel.toml");
        write(dir, ".stapel/stapel.toml", &format!("{toml}\n[guards]\ndir = \"guards\"\n"));
        write(dir, "guards/pyramid.toml", "[levels]\nunit = 9\nsystem = 9\n");
        commit(dir, "ABC-1: the guards folder");
        let head = head_of(dir);
        let status = |dir: &Path| -> String {
            let out = stapel(dir).args(["status", "ABC-1"]).output().unwrap();
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .find(|l| l.starts_with("check:"))
                .unwrap_or("(no check line)")
                .to_string()
        };
        let ok = format!("check: pass at {}", &head[..7]);
        let stale = "check: stale (changed: guards/pyramid.toml)".to_string();
        let record = |pyramid: serde_json::Value| {
            json_line(&json!({"v": 1, "kind": "check", "id": "c-1", "ticket": "ABC-1", "head": head,
                "result": "pass", "level": "head", "pyramid": pyramid}))
        };
        // The baseline file that the check wrote: its levels differ from the committed ones.
        let cases: Vec<(&str, serde_json::Value, &str, &String)> = vec![
            ("equal counts", json!({"wrote": true, "counts": {"unit": 1, "system": 1}}), "unit = 1\nsystem = 1\n", &ok),
            ("a count that differs", json!({"wrote": true, "counts": {"unit": 2, "system": 1}}), "unit = 1\nsystem = 1\n", &stale),
            ("an absent level is 0", json!({"wrote": true, "counts": {"system": 1}}), "unit = 0\nsystem = 1\n", &ok),
            ("a negative count is left out", json!({"wrote": true, "counts": {"unit": -1, "system": 1}}), "unit = 0\nsystem = 1\n", &ok),
            ("a negative count is left out, the level has a count", json!({"wrote": true, "counts": {"unit": -1, "system": 1}}), "unit = 1\nsystem = 1\n", &stale),
            ("a count that is no whole number is left out", json!({"wrote": true, "counts": {"unit": 1.5, "system": 1}}), "unit = 0\nsystem = 1\n", &ok),
            ("a count that is no whole number, the level has a count", json!({"wrote": true, "counts": {"unit": 1.5, "system": 1}}), "unit = 1\nsystem = 1\n", &stale),
            ("a whole count written with a point is left out", json!({"wrote": true, "counts": {"unit": 1.0, "system": 1}}), "unit = 1\nsystem = 1\n", &stale),
            ("a count that is text is left out", json!({"wrote": true, "counts": {"unit": "1", "system": 1}}), "unit = 0\nsystem = 1\n", &ok),
            ("counts that are no object", json!({"wrote": true, "counts": [1, 1]}), "unit = 1\nsystem = 1\n", &stale),
            ("no wrote", json!({"counts": {"unit": 1, "system": 1}}), "unit = 1\nsystem = 1\n", &stale),
            ("wrote false", json!({"wrote": false, "counts": {"unit": 1, "system": 1}}), "unit = 1\nsystem = 1\n", &stale),
            ("wrote as text", json!({"wrote": "true", "counts": {"unit": 1, "system": 1}}), "unit = 1\nsystem = 1\n", &stale),
            ("a pyramid that is no object", json!("x"), "unit = 1\nsystem = 1\n", &stale),
        ];
        for (name, pyramid, file, want) in cases {
            write(dir, "guards/pyramid.toml", &format!("[levels]\n{file}"));
            put(dir, &[record(pyramid)]);
            same(&format!("status baseline: {name}"), &status(dir), want);
        }
    }

    // ---- stapel pyramid accept (the dialog and the command) and stapel next ----
    {
        let repo = common::repo_with_ticket();
        let dir = repo.path();
        common::set_section(dir, "ABC-1", "Description", "### Frame\n\nThe problem.");
        let spec = "| № | Criterion | Test |\n|---|---|---|\n\
                    | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |";
        common::set_section(dir, "ABC-1", "Spec", spec);
        common::set_section(
            dir,
            "ABC-1",
            "Plan",
            "Route: full, auto.\n\n1. One (AC-1).\n2. Two (AC-1).",
        );
        common::confirm_sections(dir, "ABC-1");
        let toml = read(dir, ".stapel/stapel.toml");
        write(
            dir,
            ".stapel/stapel.toml",
            &format!(
                "{toml}\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n"
            ),
        );
        common::git_config(dir, "user.email", "test-user.invalid");
        commit(dir, "base");
        let head = head_of(dir);
        let rec = |id: &str| -> serde_json::Value {
            json!({"v": 1, "kind": "check", "id": id, "at": "2026-12-01T10:00:00Z",
                "ticket": "ABC-1", "head": head, "result": "fail", "level": "head", "steps": [],
                "suite": {"outcome": "pass", "passed": 1, "failed": 0, "ignored": 0},
                "pyramid": {"outcome": "worse",
                    "counts": {"unit": 5, "component": 0, "library-api": 0, "system": 5, "e2e": 0},
                    "worse": ["unit", "system"]}})
        };
        let older = {
            let mut v = rec("run-old");
            v["pyramid"]["worse"] = json!(["component"]);
            v
        };
        let with = |f: &dyn Fn(&mut serde_json::Value)| -> serde_json::Value {
            let mut v = rec("run-new");
            f(&mut v);
            v
        };
        let gone = |v: &mut serde_json::Value, key: &str| {
            v.as_object_mut().unwrap().remove(key);
        };
        let accept = "next: accept-pyramid — stapel pyramid accept ABC-1 --reason \"<text>\"";
        let dialog = |dir: &Path| -> (String, Option<Vec<String>>) {
            let out = common::hook_bash(dir, "stapel pyramid accept ABC-1 --reason because", "auto")
                .get_output()
                .clone();
            if out.status.code() == Some(0) {
                let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
                let h = &v["hookSpecificOutput"];
                let command = h["updatedInput"]["command"].as_str().unwrap_or("");
                let words = command.split_whitespace().skip(1).map(String::from).collect();
                (
                    format!("{}: {}", h["permissionDecision"], h["permissionDecisionReason"]),
                    Some(words),
                )
            } else {
                (
                    format!("exit {:?}: {}", out.status.code(), String::from_utf8_lossy(&out.stderr)),
                    None,
                )
            }
        };
        let next_line = |dir: &Path| -> String {
            let out = stapel(dir).arg("next").output().unwrap();
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .find(|l| l.starts_with("next: "))
                .unwrap_or("(no next line)")
                .to_string()
        };
        let not_only = "does not fail only in the pyramid guard with the outcome worse or removed";
        type Case = (&'static str, Vec<Vec<u8>>, String, bool);
        let new_ok = |name: &'static str, v: serde_json::Value| -> Case {
            (name, vec![json_line(&older), json_line(&v)], "check run-new,".to_string(), true)
        };
        let new_no = |name: &'static str, v: serde_json::Value| -> Case {
            (
                name,
                vec![json_line(&older), json_line(&v)],
                format!("check run-new of ABC-1 {not_only}"),
                false,
            )
        };
        let old_ok = |name: &'static str, line: Vec<u8>| -> Case {
            (name, vec![json_line(&older), line], "check run-old,".to_string(), true)
        };
        let cases: Vec<Case> = vec![
            new_ok("the newest", with(&|_| {})),
            old_ok("no v: not taken", json_line(&with(&|v| gone(v, "v")))),
            old_ok("v 2: not taken", json_line(&with(&|v| v["v"] = json!(2)))),
            old_ok("v as text: not taken", json_line(&with(&|v| v["v"] = json!("1")))),
            old_ok("70000 bytes: not taken", long_line(&with(&|_| {}))),
            old_ok("an id of 41 digits: not taken", json_line(&with(&|v| v["head"] = json!("c".repeat(41))))),
            old_ok("no result: not taken", json_line(&with(&|v| gone(v, "result")))),
            old_ok("no head: not taken", json_line(&with(&|v| gone(v, "head")))),
            old_ok("another kind: not taken", json_line(&with(&|v| v["kind"] = json!("decision")))),
            (
                "a byte that is no UTF-8 after the newest",
                vec![json_line(&older), json_line(&with(&|_| {})), bytes_line()],
                "check run-new,".to_string(),
                true,
            ),
            (
                "an id of 64 digits is taken: it is not HEAD",
                vec![json_line(&older), json_line(&with(&|v| v["head"] = json!("c".repeat(64))))],
                format!("is not the commit {} of check run-new", &"c".repeat(7)),
                false,
            ),
            (
                "no id: refused, never an older one",
                vec![json_line(&older), json_line(&with(&|v| gone(v, "id")))],
                "the newest check run of ABC-1 has no id".to_string(),
                true,
            ),
            (
                "an id that is no text: as no id",
                vec![json_line(&older), json_line(&with(&|v| v["id"] = json!(5)))],
                "the newest check run of ABC-1 has no id".to_string(),
                true,
            ),
            new_ok("no level", with(&|v| gone(v, "level"))),
            new_ok("an unknown level", with(&|v| v["level"] = json!("fast"))),
            new_ok("a level that is no text", with(&|v| v["level"] = json!(5))),
            new_ok("level full", with(&|v| v["level"] = json!("full"))),
            new_no("level steps", with(&|v| v["level"] = json!("steps"))),
            new_ok("another field with another type", with(&|v| v["at"] = json!(5))),
            // Wrong types.
            new_ok("no steps", with(&|v| gone(v, "steps"))),
            new_no("steps that is no list", with(&|v| v["steps"] = json!("x"))),
            new_no("steps that is an object", with(&|v| v["steps"] = json!({}))),
            new_no("a step with no outcome", with(&|v| v["steps"] = json!([{}]))),
            new_no("a step with an outcome that is no text", with(&|v| v["steps"] = json!([{"outcome": 5}]))),
            new_no("a step that fails", with(&|v| v["steps"] = json!([{"outcome": "fail"}]))),
            new_ok("a step that passes", with(&|v| v["steps"] = json!([{"outcome": "pass"}, {"outcome": "cached"}]))),
            new_no("project that is no list", with(&|v| v["project"] = json!("x"))),
            new_no("project that is an object", with(&|v| v["project"] = json!({}))),
            new_no("a command with no outcome", with(&|v| v["project"] = json!([{"command": "x"}]))),
            new_no("a command that fails", with(&|v| v["project"] = json!([{"outcome": "fail"}]))),
            new_ok("commands that pass or are skipped", with(&|v| v["project"] = json!([{"outcome": "pass"}, {"outcome": "skipped"}]))),
            new_no("guards that is no list", with(&|v| v["guards"] = json!(5))),
            new_no("a guard with no outcome", with(&|v| v["guards"] = json!([{"name": "g"}]))),
            new_no("a guard that is skipped", with(&|v| v["guards"] = json!([{"outcome": "skipped"}]))),
            new_ok("guards that pass", with(&|v| v["guards"] = json!([{"outcome": "pass"}]))),
            new_ok("steps_truncated false", with(&|v| v["steps_truncated"] = json!(false))),
            new_no("steps_truncated true", with(&|v| v["steps_truncated"] = json!(true))),
            new_no("steps_truncated null", with(&|v| v["steps_truncated"] = json!(null))),
            new_no("steps_truncated as text", with(&|v| v["steps_truncated"] = json!("false"))),
            new_no("steps_truncated 0", with(&|v| v["steps_truncated"] = json!(0))),
            new_ok("project_truncated false", with(&|v| v["project_truncated"] = json!(false))),
            new_no("project_truncated true", with(&|v| v["project_truncated"] = json!(true))),
            new_no("project_truncated null", with(&|v| v["project_truncated"] = json!(null))),
            new_ok("guards_truncated false", with(&|v| v["guards_truncated"] = json!(false))),
            new_no("guards_truncated true", with(&|v| v["guards_truncated"] = json!(true))),
            new_no("guards_truncated null", with(&|v| v["guards_truncated"] = json!(null))),
            new_no("suite with no outcome", with(&|v| v["suite"] = json!({"passed": 1}))),
            new_no("suite that is no object", with(&|v| v["suite"] = json!("pass"))),
            new_no("no suite", with(&|v| gone(v, "suite"))),
            new_no("a suite that fails", with(&|v| v["suite"]["outcome"] = json!("fail"))),
            new_ok("a suite that is skipped", with(&|v| v["suite"]["outcome"] = json!("skipped"))),
            new_no("a pass", with(&|v| v["result"] = json!("pass"))),
            new_no("no pyramid", with(&|v| gone(v, "pyramid"))),
            new_no("a pyramid that passes", with(&|v| v["pyramid"]["outcome"] = json!("pass"))),
            new_no("a pyramid outcome that is no text", with(&|v| v["pyramid"]["outcome"] = json!(1))),
            new_ok("a pyramid that lost its baseline", with(&|v| v["pyramid"]["outcome"] = json!("removed"))),
            // The kind of a Refactor ticket.
            new_ok("before that passes, lost empty", with(&|v| {
                v["before"] = json!({"outcome": "pass"});
                v["lost"] = json!([]);
            })),
            new_ok("before that is cached, lost empty", with(&|v| {
                v["before"] = json!({"outcome": "cached"});
                v["lost"] = json!([]);
            })),
            new_no("before that is no object", with(&|v| {
                v["before"] = json!("x");
                v["lost"] = json!([]);
            })),
            new_no("before with no outcome", with(&|v| {
                v["before"] = json!({});
                v["lost"] = json!([]);
            })),
            new_no("before that fails", with(&|v| {
                v["before"] = json!({"outcome": "fail"});
                v["lost"] = json!([]);
            })),
            new_no("before that passes, lost not there", with(&|v| v["before"] = json!({"outcome": "pass"}))),
            new_no("before that passes, lost with a name", with(&|v| {
                v["before"] = json!({"outcome": "pass"});
                v["lost"] = json!(["a"]);
            })),
            new_no("before that passes, lost that is no list", with(&|v| {
                v["before"] = json!({"outcome": "pass"});
                v["lost"] = json!("x");
            })),
            new_ok("lost empty, no before", with(&|v| v["lost"] = json!([]))),
            new_no("lost with a name, no before", with(&|v| v["lost"] = json!(["a"]))),
            new_no("lost that is no list, no before", with(&|v| v["lost"] = json!("x"))),
            new_no("lost null, no before", with(&|v| v["lost"] = json!(null))),
            new_ok("old tests all explained", with(&|v| v["old_tests"] = json!({"changed": 2, "unexplained": 0}))),
            new_no("old tests not explained", with(&|v| v["old_tests"] = json!({"changed": 2, "unexplained": 1}))),
            new_no("old tests unexplained as text", with(&|v| v["old_tests"] = json!({"unexplained": "0"}))),
            new_no("old tests with no count", with(&|v| v["old_tests"] = json!({"changed": 2}))),
            new_no("old tests that are no object", with(&|v| v["old_tests"] = json!("x"))),
        ];
        let ledger_path = dir.join(".stapel/process-ledger.jsonl");
        let ledger_before = std::fs::read(&ledger_path).unwrap_or_default();
        for (name, lines, want, taken) in cases {
            put(dir, &lines);
            let (got, words) = dialog(dir);
            let label = format!("accept dialog: {name}");
            if !got.contains(&want) {
                same(&label, &got, &format!("... {want} ..."));
            }
            let next = next_line(dir);
            if (next == accept) != taken {
                same(&format!("next: {name}"), &next, if taken { accept } else { "not accept-pyramid" });
            }
            // The command: with a grant it writes the decision of the run that the dialog named; refused
            // by the same checks without one.
            match words {
                Some(words) => {
                    let out = stapel(dir).args(&words).env("CLAUDECODE", "1").output().unwrap();
                    let ledger = std::fs::read_to_string(&ledger_path).unwrap_or_default();
                    let run = want.trim_end_matches(',').trim_start_matches("check ");
                    let wrote = ledger.contains(&format!("pyramid accepted: check {run}:"));
                    if out.status.code() != Some(0) || !wrote {
                        same(
                            &format!("accept command: {name}"),
                            &format!("exit {:?}, wrote {wrote}", out.status.code()),
                            "exit Some(0), wrote true",
                        );
                    }
                    std::fs::write(&ledger_path, &ledger_before).unwrap();
                    let _ = std::fs::remove_file(dir.join("guards/pyramid.toml"));
                }
                None => {
                    let out = stapel(dir)
                        .args(["pyramid", "accept", "ABC-1", "--reason", "because", "--grant", "abc"])
                        .env("CLAUDECODE", "1")
                        .output()
                        .unwrap();
                    let err = String::from_utf8_lossy(&out.stderr).into_owned();
                    if out.status.code() != Some(2) || !err.contains(&want) {
                        same(
                            &format!("accept command: {name}"),
                            &format!("exit {:?}: {err}", out.status.code()),
                            &format!("exit Some(2): ... {want} ..."),
                        );
                    }
                }
            }
        }
        // A file that cannot be read: the dialog and the command refuse with the error; `next` goes on
        // as with no record.
        let runs = dir.join(".stapel/tickets/ABC-1/runs.jsonl");
        std::fs::remove_file(&runs).unwrap();
        std::fs::create_dir(&runs).unwrap();
        let (got, _) = dialog(dir);
        if !got.contains("runs.jsonl: Is a directory") {
            same("accept dialog: a folder", &got, "... runs.jsonl: Is a directory ...");
        }
        let out = stapel(dir)
            .args(["pyramid", "accept", "ABC-1", "--reason", "because", "--grant", "abc"])
            .env("CLAUDECODE", "1")
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        if out.status.code() != Some(2) || !err.contains("runs.jsonl: Is a directory") {
            same("accept command: a folder", &err, "... runs.jsonl: Is a directory ...");
        }
        let next = next_line(dir);
        if next == accept {
            same("next: a folder", &next, "not accept-pyramid");
        }
        std::fs::remove_dir(&runs).unwrap();
    }

    // ---- stapel check: the cached step, the end of the suite line and the block of the Review section ----
    {
        let repo = repo_with_a_step();
        let dir = repo.path();
        let scripts = tempfile::tempdir().unwrap();
        let log = scripts.path().join("log");
        set_cargo_key(dir, &recording_fake(scripts.path(), &log));
        let (text, runs) = run_logged(dir, &log);
        assert_eq!(runs, 3, "{text}");
        let original = last_record(dir);
        let first_id = original["id"].as_str().unwrap().to_string();
        let runs_path = dir.join(".stapel/tickets/ABC-1/runs.jsonl");
        let ticket_path = dir.join(".stapel/tickets/ABC-1/ticket.md");
        // `stapel check ABC-1` with the args: the exit code, the output and the cargo runs of steps.
        let run = |args: &[&str]| -> (Option<i32>, String, usize) {
            std::fs::write(&log, "").unwrap();
            let out = stapel(dir).args(["check", "ABC-1"]).args(args).output().unwrap();
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            let runs = std::fs::read_to_string(&log)
                .unwrap()
                .lines()
                .filter(|l| l.contains("--exact"))
                .count();
            (out.status.code(), text, runs)
        };
        let with_id = |id: &str, f: &dyn Fn(&mut serde_json::Value)| -> serde_json::Value {
            let mut v = original.clone();
            v["id"] = json!(id);
            f(&mut v);
            v
        };
        let first = || original.clone();

        // The cached step: a record that is no source runs the step at RED, GREEN and HEAD.
        type Cached = (&'static str, Vec<Vec<u8>>, Option<&'static str>);
        let from_first: Option<&'static str> = Some("FIRST");
        let cases: Vec<Cached> = vec![
            ("the record", vec![json_line(&first())], from_first),
            ("no v", vec![json_line(&with_id("c-src", &|v| { v.as_object_mut().unwrap().remove("v"); }))], Some("c-src")),
            ("v 2", vec![json_line(&with_id("c-src", &|v| v["v"] = json!(2)))], Some("c-src")),
            ("v as text", vec![json_line(&with_id("c-src", &|v| v["v"] = json!("1")))], Some("c-src")),
            ("70000 bytes", vec![long_line(&with_id("c-src", &|_| {}))], Some("c-src")),
            ("no level", vec![json_line(&with_id("c-src", &|v| { v.as_object_mut().unwrap().remove("level"); }))], Some("c-src")),
            ("an unknown level", vec![json_line(&with_id("c-src", &|v| v["level"] = json!("fast")))], Some("c-src")),
            ("a level that is no text", vec![json_line(&with_id("c-src", &|v| v["level"] = json!(5)))], Some("c-src")),
            ("an id of 64 digits in head", vec![json_line(&with_id("c-src", &|v| v["head"] = json!("d".repeat(64))))], Some("c-src")),
            ("no head", vec![json_line(&with_id("c-src", &|v| { v.as_object_mut().unwrap().remove("head"); }))], Some("c-src")),
            ("a byte that is no UTF-8 before", vec![bytes_line(), json_line(&first())], None),
            ("a byte that is no UTF-8 after", vec![json_line(&first()), bytes_line()], None),
            ("a line that is no JSON", vec![b"not json".to_vec(), json_line(&first())], from_first),
            ("another kind", vec![json_line(&with_id("c-src", &|v| v["kind"] = json!("decision")))], None),
            ("no kind", vec![json_line(&with_id("c-src", &|v| { v.as_object_mut().unwrap().remove("kind"); }))], None),
            ("another ticket", vec![json_line(&with_id("c-src", &|v| v["ticket"] = json!("ABC-2")))], None),
            ("a ticket that is no text", vec![json_line(&with_id("c-src", &|v| v["ticket"] = json!(1)))], None),
            ("a fail", vec![json_line(&with_id("c-src", &|v| v["result"] = json!("fail")))], None),
            ("a result in capitals", vec![json_line(&with_id("c-src", &|v| v["result"] = json!("PASS")))], None),
            ("a result that is no text", vec![json_line(&with_id("c-src", &|v| v["result"] = json!(1)))], None),
            ("no id", vec![json_line(&with_id("c-src", &|v| { v.as_object_mut().unwrap().remove("id"); }))], None),
            ("an id that is no text", vec![json_line(&with_id("c-src", &|v| v["id"] = json!(5)))], None),
            ("a lock that is no text", vec![json_line(&with_id("c-src", &|v| v["lock"] = json!(5)))], None),
            ("a toolchain that is no text", vec![json_line(&with_id("c-src", &|v| v["toolchain"] = json!(5)))], None),
            ("a tool that is no text", vec![json_line(&with_id("c-src", &|v| v["tool"] = json!(5)))], None),
            ("steps that is no list", vec![json_line(&with_id("c-src", &|v| v["steps"] = json!("x")))], None),
            ("a step that fails", vec![json_line(&with_id("c-src", &|v| v["steps"][0]["outcome"] = json!("fail")))], None),
            ("an outcome that is no text", vec![json_line(&with_id("c-src", &|v| v["steps"][0]["outcome"] = json!(5)))], None),
            ("a red that is no text", vec![json_line(&with_id("c-src", &|v| v["steps"][0]["red"] = json!(5)))], None),
            ("a green that is no text", vec![json_line(&with_id("c-src", &|v| v["steps"][0]["green"] = json!(5)))], None),
            ("a tests hash that is no text", vec![json_line(&with_id("c-src", &|v| v["steps"][0]["tests_hash"] = json!(5)))], None),
            (
                "a cached step: the from of it",
                vec![json_line(&with_id("c-src", &|v| {
                    v["steps"][0]["outcome"] = json!("cached");
                    v["steps"][0]["from"] = json!("c-far");
                }))],
                Some("c-far"),
            ),
            (
                "a cached step with a from that is no text: the id of the record",
                vec![json_line(&with_id("c-src", &|v| {
                    v["steps"][0]["outcome"] = json!("cached");
                    v["steps"][0]["from"] = json!(5);
                }))],
                Some("c-src"),
            ),
            (
                "a cached step with no from: the id of the record",
                vec![json_line(&with_id("c-src", &|v| v["steps"][0]["outcome"] = json!("cached")))],
                Some("c-src"),
            ),
            (
                "the last of two sources",
                vec![json_line(&with_id("c-one", &|_| {})), json_line(&with_id("c-two", &|_| {}))],
                Some("c-two"),
            ),
            (
                "the last that is a source",
                vec![
                    json_line(&with_id("c-one", &|_| {})),
                    json_line(&with_id("c-two", &|v| v["result"] = json!("fail"))),
                ],
                Some("c-one"),
            ),
            (
                "a later record with another key",
                vec![
                    json_line(&with_id("c-one", &|_| {})),
                    json_line(&with_id("c-two", &|v| v["steps"][0]["tests_hash"] = json!("0".repeat(64)))),
                ],
                Some("c-one"),
            ),
        ];
        for (name, lines, from) in cases {
            put(dir, &lines);
            let (code, text, runs) = run(&[]);
            let label = format!("cached step: {name}");
            if code != Some(0) {
                same(&label, &format!("exit {code:?}: {text}"), "exit Some(0)");
                continue;
            }
            match from {
                Some(from) => {
                    let from = if from == "FIRST" { first_id.as_str() } else { from };
                    if runs != 1 || !text.contains(&format!("cached from {from}")) {
                        same(&label, &format!("{runs} runs: {text}"), &format!("1 run, cached from {from}"));
                    }
                }
                None => {
                    if runs != 3 || text.contains("cached from") {
                        same(&label, &format!("{runs} runs: {text}"), "3 runs, no cached step");
                    }
                }
            }
        }

        // The end of the suite line: `last pass` is the time of the last passing record that has one.
        let end_of = |text: &str| -> String {
            let line = text.lines().find(|l| l.starts_with("suite: ")).unwrap_or("(no suite line)");
            match line.split_once(", last pass ") {
                Some((_, end)) => end.to_string(),
                None => line.to_string(),
            }
        };
        let pass = |ticket: &str, result: &str, times: serde_json::Value| -> serde_json::Value {
            json!({"v": 1, "kind": "check", "ticket": ticket, "result": result, "times": times})
        };
        let seven = || pass("ABC-1", "pass", json!({"suite_run": 7}));
        let tweaked = |f: &dyn Fn(&mut serde_json::Value)| {
            let mut v = seven();
            f(&mut v);
            v
        };
        let cases: Vec<(&str, Vec<Vec<u8>>, &str)> = vec![
            ("no record", vec![], "none"),
            ("a record", vec![json_line(&seven())], "7 s"),
            ("no v", vec![json_line(&tweaked(&|v| { v.as_object_mut().unwrap().remove("v"); }))], "7 s"),
            ("v 2", vec![json_line(&tweaked(&|v| v["v"] = json!(2)))], "7 s"),
            ("70000 bytes", vec![long_line(&seven())], "7 s"),
            ("a byte that is no UTF-8 after", vec![json_line(&seven()), bytes_line()], "none"),
            ("a byte that is no UTF-8 before", vec![bytes_line(), json_line(&seven())], "none"),
            ("a line that is no JSON", vec![b"{ no".to_vec(), json_line(&seven())], "7 s"),
            ("the last of two", vec![json_line(&seven()), json_line(&pass("ABC-1", "pass", json!({"suite_run": 8})))], "8 s"),
            ("a later fail", vec![json_line(&seven()), json_line(&pass("ABC-1", "fail", json!({"suite_run": 9})))], "7 s"),
            ("a later pass with no time", vec![json_line(&seven()), json_line(&pass("ABC-1", "pass", json!({"copy": 1})))], "7 s"),
            ("a later pass of another ticket", vec![json_line(&seven()), json_line(&pass("ABC-2", "pass", json!({"suite_run": 5})))], "7 s"),
            ("a later ticket that is no text", vec![json_line(&seven()), json_line(&tweaked(&|v| { v["ticket"] = json!(1); v["times"]["suite_run"] = json!(5); }))], "7 s"),
            ("a later time that is text", vec![json_line(&seven()), json_line(&pass("ABC-1", "pass", json!({"suite_run": "9"})))], "7 s"),
            ("a later time that is negative", vec![json_line(&seven()), json_line(&pass("ABC-1", "pass", json!({"suite_run": -9})))], "7 s"),
            ("a later time that is no whole number", vec![json_line(&seven()), json_line(&pass("ABC-1", "pass", json!({"suite_run": 9.5})))], "7 s"),
            ("a later time that is null", vec![json_line(&seven()), json_line(&pass("ABC-1", "pass", json!({"suite_run": null})))], "7 s"),
            ("a later times that is text", vec![json_line(&seven()), json_line(&pass("ABC-1", "pass", json!("x")))], "7 s"),
            ("a later result in capitals", vec![json_line(&seven()), json_line(&pass("ABC-1", "PASS", json!({"suite_run": 9})))], "7 s"),
            ("a later record of another kind", vec![json_line(&seven()), json_line(&tweaked(&|v| { v["kind"] = json!("decision"); v["times"]["suite_run"] = json!(9); }))], "7 s"),
            ("a later record with no kind", vec![json_line(&seven()), json_line(&tweaked(&|v| { v.as_object_mut().unwrap().remove("kind"); v["times"]["suite_run"] = json!(9); }))], "7 s"),
            ("a later record with no ticket", vec![json_line(&seven()), json_line(&tweaked(&|v| { v.as_object_mut().unwrap().remove("ticket"); v["times"]["suite_run"] = json!(9); }))], "7 s"),
            ("a later record with a level and no v", vec![json_line(&seven()), json_line(&tweaked(&|v| { v["level"] = json!("fast"); v["times"]["suite_run"] = json!(9); v.as_object_mut().unwrap().remove("v"); }))], "9 s"),
        ];
        for (name, lines, want) in cases {
            put(dir, &lines);
            let (code, text, _) = run(&[]);
            let label = format!("last pass: {name}");
            if code != Some(0) {
                same(&label, &format!("exit {code:?}: {text}"), "exit Some(0)");
                continue;
            }
            same(&label, &end_of(&text), want);
        }

        // The block of the Review section: the newest record of each level, strict and legacy lines.
        let rows = |dir: &Path| -> Vec<String> {
            read(dir, ".stapel/tickets/ABC-1/ticket.md")
                .lines()
                .filter(|l| l.starts_with("| steps |") || l.starts_with("| head |") || l.starts_with("| full |"))
                .map(String::from)
                .collect()
        };
        let row = |level: Option<&str>, head: &str, extra: serde_json::Value| -> serde_json::Value {
            let mut v = json!({"v": 1, "kind": "check", "ticket": "ABC-1", "result": "pass", "head": head,
                "at": "2026-01-01T00:00:00Z", "steps": [{"outcome": "pass"}]});
            if let Some(level) = level {
                v["level"] = json!(level);
            }
            for (k, x) in extra.as_object().unwrap() {
                v[k] = x.clone();
            }
            v
        };
        let no_v = |mut v: serde_json::Value| {
            v.as_object_mut().unwrap().remove("v");
            v
        };
        let steps_row = "| steps | fail | 1111111 | 2026-01-02T00:00:00Z | fail 1 |";
        let head_row = "| head | pass | 4444444 | 2026-01-04T00:00:00Z | pass 1 |";
        let block_cases: Vec<(&str, Vec<Vec<u8>>, Vec<&str>)> = vec![
            (
                "legacy and strict lines, odd lines around",
                vec![
                    json_line(&no_v(row(Some("steps"), &"1".repeat(40), json!({"result": "fail", "at": "2026-01-02T00:00:00Z", "steps": [{"outcome": "fail"}]})))),
                    json_line(&row(Some("steps"), &"2".repeat(40), json!({"v": 2}))),
                    long_line(&row(Some("head"), &"3".repeat(40), json!({}))),
                    json_line(&row(None, &"4".repeat(64), json!({"at": "2026-01-04T00:00:00Z"}))),
                    json_line(&row(Some("fast"), &"5".repeat(40), json!({}))),
                    bytes_line(),
                    json_line(&row(Some("full"), &"6".repeat(40), json!({"kind": "decision"}))),
                ],
                vec![steps_row, head_row],
            ),
            (
                "a level that is no text is a record with no level",
                vec![
                    json_line(&row(None, &"4".repeat(64), json!({"at": "2026-01-04T00:00:00Z"}))),
                    json_line(&row(Some("steps"), &"7".repeat(40), json!({"level": 5, "at": "2026-01-05T00:00:00Z"}))),
                ],
                vec!["| head | pass | 7777777 | 2026-01-05T00:00:00Z | pass 1 |"],
            ),
            (
                "a result and a head that are no text, and steps of other types",
                vec![json_line(&row(Some("head"), &"8".repeat(40), json!({"result": 5, "head": 6, "steps": [{"outcome": 7}, "x", {"outcome": "pass"}]})))],
                vec!["| head |  |  | 2026-01-01T00:00:00Z |  2, pass 1 |"],
            ),
            (
                "steps that are no list",
                vec![json_line(&row(Some("head"), &"8".repeat(40), json!({"steps": "x"})))],
                vec!["| head | pass | 8888888 | 2026-01-01T00:00:00Z | — |"],
            ),
            (
                "the same level twice: the newest",
                vec![
                    json_line(&row(Some("head"), &"8".repeat(40), json!({}))),
                    json_line(&row(Some("head"), &"9".repeat(40), json!({}))),
                    json_line(&row(Some("head"), &"a".repeat(40), json!({"v": 2}))),
                ],
                vec!["| head | pass | 9999999 | 2026-01-01T00:00:00Z | pass 1 |"],
            ),
        ];
        for (name, lines, want) in block_cases {
            put(dir, &lines);
            let (code, text, _) = run(&["--level", "full"]);
            let label = format!("block: {name}");
            if code != Some(0) {
                same(&label, &format!("exit {code:?}: {text}"), "exit Some(0)");
                continue;
            }
            let got = rows(dir);
            let (full, others): (Vec<String>, Vec<String>) = got.into_iter().partition(|r| r.starts_with("| full |"));
            same(&label, &others.join("\n"), &want.join("\n"));
            if full.len() != 1 || !full[0].starts_with("| full | pass | ") {
                same(&format!("{label}: the row of the check itself"), &full.join("\n"), "| full | pass | ...");
            }
        }

        // `runs.jsonl` is a folder. The check runs the step (no source), ends its suite line with `none`, and
        // cannot write its record: exit 1. The block stays and the writer of the block names the error.
        std::fs::remove_file(&runs_path).unwrap();
        std::fs::create_dir(&runs_path).unwrap();
        let before = std::fs::read(&ticket_path).unwrap();
        let (code, text, runs) = run(&[]);
        if code != Some(1) || runs != 3 || end_of(&text) != "none" || !text.contains("the check record was not written") {
            same("a folder: the check", &format!("exit {code:?}, {runs} runs, {}: {text}", end_of(&text)), "exit Some(1), 3 runs, none, the check record was not written");
        }
        let written = stapel_core::review_block::write(&dir.join(".stapel/tickets/ABC-1"));
        match written {
            Err(e) if e.contains("runs.jsonl: Is a directory") => {}
            other => same("a folder: the block", &format!("{other:?}"), "Err(... runs.jsonl: Is a directory ...)"),
        }
        if std::fs::read(&ticket_path).unwrap() != before {
            same("a folder: the block stays", "ticket.md changed", "ticket.md as it was");
        }
        std::fs::remove_dir(&runs_path).unwrap();
    }

    // ---- stapel suite release: the counts of the closed tickets (the flags) ----
    {
        use std::os::unix::fs::PermissionsExt;
        use stapel_testkit::fake_cargo_path;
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
        // A `[check] cargo` stand-in: each name after `--exact` gets a line `test <name> ... ok`.
        let standin = scratch.path().join("standin/cargo");
        std::fs::create_dir_all(standin.parent().unwrap()).unwrap();
        std::fs::write(
            &standin,
            "#!/bin/sh\nS=0\nfor a in \"$@\"; do\n  if [ \"$S\" = 1 ]; then echo \"test $a ... ok\"; fi\n  if [ \"$a\" = --exact ]; then S=1; fi\ndone\nexit 0\n",
        )
        .unwrap();
        std::fs::set_permissions(&standin, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut config = read(dir, ".stapel/stapel.toml");
        config.push_str(&format!(
            "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ncargo = \"{}\"\njobs = 3\ntest_threads = 2\n\n\
             [suites.release]\nlevels = [\"unit\"]\n\n\
             [guards]\ndir = \"guards\"\n\n\
             [pyramid.target]\nunit = [1, 100]\nsystem = [1, 100]\n",
            standin.display()
        ));
        write(dir, ".stapel/stapel.toml", &config);
        let mut ledger = String::new();
        for key in ["ABC-1", "ABC-2"] {
            ledger.push_str(&format!(
                "{{\"v\":1,\"at\":\"2026-12-09\",\"kind\":\"catches\",\"ticket\":\"{key}\",\"note\":\"At the close: counted findings: none\"}}\n"
            ));
            write(
                dir,
                &format!(".stapel/tickets/{key}/ticket.md"),
                &format!("# {key}\n\n## Decisions\n\n"),
            );
        }
        write(dir, ".stapel/process-ledger.jsonl", &ledger);
        let counts = |unit: serde_json::Value, system: i64, no_level: serde_json::Value| -> serde_json::Value {
            json!({"v": 1, "kind": "check", "pyramid": {"outcome": "pass",
                "counts": {"unit": unit, "component": 0, "library-api": 0, "system": system, "e2e": 0},
                "no_level": no_level, "worse": []}})
        };
        // The oldest of two closed tickets: a share of 1 in 4.
        write(
            dir,
            ".stapel/tickets/ABC-1/runs.jsonl",
            &format!("{}\n", counts(json!(2), 1, json!(1))),
        );
        let flags = |dir: &Path| -> String {
            let out = stapel(dir)
                .args(["suite", "release"])
                .env("HOME", &home)
                .env_remove("STAPEL_CARGO_LOCK_HELD")
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|l| l.starts_with("pyramid: flag") || l.starts_with("pyramid: review"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let review = "pyramid: review the target with the person: stapel pyramid propose";
        let share_37 = "pyramid: flag: no-level share 25.0 to 37.5 over 2 tickets";
        let none_new = "pyramid: flag: level system got no new test in 2 tickets";
        // The second ticket: an older record that passes over to `none_new`, then a newest one.
        let older = counts(json!(3), 1, json!(1));
        let newest = |f: &dyn Fn(&mut serde_json::Value)| {
            let mut v = counts(json!(3), 2, json!(3));
            f(&mut v);
            v
        };
        let taken = format!("{share_37}\n{review}");
        let older_taken = format!("{none_new}\n{review}");
        let short = format!("pyramid: flags: 1 of 2 closed tickets with counts\n{review}");
        let cases: Vec<(&str, Vec<Vec<u8>>, String)> = vec![
            ("the newest", vec![json_line(&older), json_line(&newest(&|_| {}))], taken.clone()),
            ("no v", vec![json_line(&older), json_line(&newest(&|v| { v.as_object_mut().unwrap().remove("v"); }))], taken.clone()),
            ("v 2", vec![json_line(&older), json_line(&newest(&|v| v["v"] = json!(2)))], taken.clone()),
            ("an unknown level, not read", vec![json_line(&older), json_line(&newest(&|v| v["level"] = json!("fast")))], taken.clone()),
            ("70000 bytes", vec![json_line(&older), long_line(&newest(&|_| {}))], taken.clone()),
            ("a line that is no JSON after", vec![json_line(&older), json_line(&newest(&|_| {})), b"{ no".to_vec()], taken.clone()),
            ("a byte that is no UTF-8 after: no line is read", vec![json_line(&older), json_line(&newest(&|_| {})), bytes_line()], short.clone()),
            ("a byte that is no UTF-8 before: no line is read", vec![bytes_line(), json_line(&older), json_line(&newest(&|_| {}))], short.clone()),
            ("another kind: passed over", vec![json_line(&older), json_line(&newest(&|v| v["kind"] = json!("decision")))], older_taken.clone()),
            ("no kind: passed over", vec![json_line(&older), json_line(&newest(&|v| { v.as_object_mut().unwrap().remove("kind"); }))], older_taken.clone()),
            ("no counts: passed over", vec![json_line(&older), json_line(&newest(&|v| { v["pyramid"].as_object_mut().unwrap().remove("counts"); }))], older_taken.clone()),
            ("counts that are a list: passed over", vec![json_line(&older), json_line(&newest(&|v| v["pyramid"]["counts"] = json!([1, 2])))], older_taken.clone()),
            ("a pyramid that is text: passed over", vec![json_line(&older), json_line(&newest(&|v| v["pyramid"] = json!("x")))], older_taken.clone()),
            ("no no_level: passed over", vec![json_line(&older), json_line(&newest(&|v| { v["pyramid"].as_object_mut().unwrap().remove("no_level"); }))], older_taken.clone()),
            ("no_level as text: passed over", vec![json_line(&older), json_line(&newest(&|v| v["pyramid"]["no_level"] = json!("3")))], older_taken.clone()),
            ("no_level that is no whole number: passed over", vec![json_line(&older), json_line(&newest(&|v| v["pyramid"]["no_level"] = json!(3.5)))], older_taken.clone()),
            ("no_level null: passed over", vec![json_line(&older), json_line(&newest(&|v| v["pyramid"]["no_level"] = json!(null)))], older_taken.clone()),
            (
                "a count that is negative is taken as it is",
                vec![json_line(&older), json_line(&newest(&|v| v["pyramid"]["counts"]["unit"] = json!(-3)))],
                format!("pyramid: flag: no-level share 25.0 to 150.0 over 2 tickets\npyramid: flag: level unit got no new test in 2 tickets\n{review}"),
            ),
            (
                "a count that is no whole number is 0",
                vec![json_line(&older), json_line(&newest(&|v| v["pyramid"]["counts"]["unit"] = json!(3.5)))],
                format!("pyramid: flag: no-level share 25.0 to 60.0 over 2 tickets\npyramid: flag: level unit got no new test in 2 tickets\n{review}"),
            ),
            (
                "a count that is text is 0",
                vec![json_line(&older), json_line(&newest(&|v| v["pyramid"]["counts"]["unit"] = json!("3")))],
                format!("pyramid: flag: no-level share 25.0 to 60.0 over 2 tickets\npyramid: flag: level unit got no new test in 2 tickets\n{review}"),
            ),
            (
                "a count that is missing is 0",
                vec![json_line(&older), json_line(&newest(&|v| { v["pyramid"]["counts"].as_object_mut().unwrap().remove("unit"); }))],
                format!("pyramid: flag: no-level share 25.0 to 60.0 over 2 tickets\npyramid: flag: level unit got no new test in 2 tickets\n{review}"),
            ),
        ];
        let second = dir.join(".stapel/tickets/ABC-2/runs.jsonl");
        for (name, lines, want) in cases {
            put_at(&second, &lines);
            same(&format!("flags: {name}"), &flags(dir), &want);
        }
        // No file for the second ticket, and a folder in its place: one ticket with counts.
        let _ = std::fs::remove_file(&second);
        same("flags: no file", &flags(dir), &short);
        std::fs::create_dir(&second).unwrap();
        same("flags: a folder", &flags(dir), &short);
        std::fs::remove_dir(&second).unwrap();
    }

    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

// AC-9, XR2-2: a cached step whose test fails at HEAD runs whole and is not `cached`.
#[test]
fn a_cached_step_failing_at_head_runs_whole() {
    let repo = repo_with_a_step();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let log = scripts.path().join("log");
    set_cargo_key(dir, &recording_fake(scripts.path(), &log));
    let (text, runs) = run_logged(dir, &log);
    assert_eq!(runs, 3, "{text}");

    // A later commit takes `two` away: the test of step 1 fails at HEAD.
    write(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
    commit(dir, "ABC-1: drop two");

    std::fs::write(&log, "").unwrap();
    let out = stapel(dir).args(["check", "ABC-1"]).output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(!text.contains("cached from"), "{text}");
    let record = last_record(dir);
    assert_eq!(record["result"], "fail", "{record}");
    assert_ne!(record["steps"][0]["outcome"], "cached", "{record}");
    let runs = std::fs::read_to_string(&log)
        .unwrap()
        .lines()
        .filter(|l| l.contains("--exact"))
        .count();
    assert_eq!(runs, 4, "the HEAD probe, then RED, GREEN and HEAD: {text}");
}

// STP-86 AC-2 (R2-4): `stapel next` and `stapel close` read the check line as `stapel status` does.
// Each odd record of `odd_records` is put into a ticket whose steps are done, with the Review text
// written; the line of `stapel status` is the one that the record gives, and `next` and `close`
// must act on it: a pass at HEAD lets the close through, any other line refuses it with the line.
#[test]
fn odd_records_for_next_and_close() {
    use serde_json::json;

    const SUMMARY: &str = "next: write-summary — .stapel/tickets/ABC-1/ticket.md";
    const RUN_HEAD: &str = "next: run-check — stapel check ABC-1 --level head";
    const FIX: &str = "next: fix-check — .stapel/tickets/ABC-1/runs.jsonl";
    const GATE: &str =
        "stapel: the close needs a check of level head or full; run stapel check ABC-1 --level head";

    /// A confirmed ticket with both steps done, the Review text written and the check configured,
    /// all committed; returns the repository and its HEAD.
    fn done() -> (TempDir, String) {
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
        let toml = read(dir, ".stapel/stapel.toml");
        write(
            dir,
            ".stapel/stapel.toml",
            &format!(
                "{toml}\n[check]\nrunner = \"cargo\"\ntimeout_secs = 900\npoints = [\"close\"]\n"
            ),
        );
        for s in ["spec", "design", "proof", "plan"] {
            stapel(dir).args(["ok", s]).assert().success();
        }
        commit(dir, "initial");
        for n in [1, 2] {
            write(
                dir,
                &format!("crates/tiny/tests/t{n}.rs"),
                "#[test]\nfn t() {\n    assert!(true);\n}\n",
            );
            commit(dir, &format!("ABC-1 step {n} RED: test"));
            write(dir, &format!("crates/tiny/src/s{n}.rs"), "// code\n");
            commit(dir, &format!("ABC-1 step {n} GREEN: code"));
        }
        common::set_section(dir, "ABC-1", "Review", "Reviewed: no findings.");
        commit(dir, "ABC-1: review");
        let head = common::git_in(dir, &["rev-parse", "HEAD"]).trim().to_string();
        (repo, head)
    }
    /// The bytes of a file of these lines.
    fn text_of(lines: &[Vec<u8>]) -> Vec<u8> {
        let mut out = Vec::new();
        for line in lines {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
        out
    }
    fn json_line(v: &serde_json::Value) -> Vec<u8> {
        v.to_string().into_bytes()
    }
    fn long_line(v: &serde_json::Value) -> Vec<u8> {
        let mut v = v.clone();
        v["pad"] = serde_json::json!("x".repeat(70_000));
        v.to_string().into_bytes()
    }
    fn sized(v: &serde_json::Value, n: usize) -> Vec<u8> {
        let mut v = v.clone();
        v["pad"] = serde_json::json!("");
        let have = v.to_string().len();
        v["pad"] = serde_json::json!("x".repeat(n - have));
        v.to_string().into_bytes()
    }
    fn bytes_line() -> Vec<u8> {
        vec![b'{', 0xff, 0xfe, b'}']
    }
    fn lines_of(dir: &Path, args: &[&str]) -> (Option<i32>, String, String) {
        let out = stapel(dir).args(args).output().unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    let mut failed: Vec<String> = Vec::new();
    let a40 = "a".repeat(40);
    let rec_in = |head: &str, id: &str, extra: serde_json::Value| -> serde_json::Value {
        let mut v = json!({"v": 1, "kind": "check", "id": id, "ticket": "ABC-1",
            "head": head, "result": "pass", "level": "head"});
        for (k, x) in extra.as_object().unwrap() {
            if x.is_null() && k.starts_with('-') {
                v.as_object_mut().unwrap().remove(&k[1..]);
            } else {
                v[k] = x.clone();
            }
        }
        v
    };
    // The kinds of the outcome that a record gives: a pass at HEAD, a pass of level `steps`, a fail
    // at HEAD, no record and a stale or unknown record.
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Line {
        Pass,
        Steps,
        Fail,
        None,
        Stale,
    }
    // Each case: its name, a builder of the lines from the HEAD, and the line that it gives.
    let cases: Vec<(&'static str, Box<dyn Fn(&str) -> Vec<Vec<u8>>>, Line)> = {
        let a = a40.clone();
        let older = move |h: &str| rec_in(h, "c-old", json!({}));
        let gone = {
            let a = a.clone();
            move |h: &str, extra: serde_json::Value| {
                let mut m = json!({"head": a});
                for (k, x) in extra.as_object().unwrap() {
                    m[k] = x.clone();
                }
                rec_in(h, "c-new", m)
            }
        };
        let rec = move |h: &str, extra: serde_json::Value| rec_in(h, "c-new", extra);
        let mut v: Vec<(&'static str, Box<dyn Fn(&str) -> Vec<Vec<u8>>>, Line)> = Vec::new();
        macro_rules! case {
            ($name:expr, $line:expr, |$h:ident| $lines:expr) => {
                v.push(($name, Box::new(move |$h: &str| $lines), $line));
            };
        }
        let (o, g, r) = (older.clone(), gone.clone(), rec.clone());
        case!("no file", Line::None, |_h| vec![]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("no v: not taken", Line::Pass, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"-v": null})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("v 2: not taken", Line::Pass, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"v": 2})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("v 1 as text: not taken", Line::Pass, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"v": "1"})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("70000 bytes: not taken", Line::Pass, |h| vec![json_line(&o2(h)), long_line(&g2(h, json!({})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("65535 bytes: taken", Line::Stale, |h| vec![json_line(&o2(h)), sized(&g2(h, json!({})), 65_535)]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("65536 bytes: not taken", Line::Pass, |h| vec![json_line(&o2(h)), sized(&g2(h, json!({})), 65_536)]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("a byte that is no UTF-8 after: the line before is taken", Line::Stale, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({}))), bytes_line()]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("a byte that is no UTF-8 before", Line::Stale, |h| vec![bytes_line(), json_line(&o2(h)), json_line(&g2(h, json!({})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("an id of 64 digits is taken", Line::Stale, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"head": "b".repeat(64)})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("an id of 41 digits is not", Line::Pass, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"head": "b".repeat(41)})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("an id of 39 digits is not", Line::Pass, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"head": "b".repeat(39)})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("an id with a letter that is no digit is not", Line::Pass, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"head": format!("{}g", "b".repeat(39))})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("head that is no text: not taken", Line::Pass, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"head": 5})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("result that is no pass or fail: not taken", Line::Pass, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"result": "PASS"})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("result that is no text: not taken", Line::Pass, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"result": 1})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("no result: not taken", Line::Pass, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"-result": null})))]);
        let (o2, r2) = (o.clone(), r.clone());
        case!("a fail is taken", Line::Fail, |h| vec![json_line(&o2(h)), json_line(&r2(h, json!({"result": "fail"})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("another kind: not taken", Line::Pass, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"kind": "decision"})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("another ticket field: taken", Line::Stale, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"ticket": "ABC-2"})))]);
        let (o2, g2) = (o.clone(), g.clone());
        case!("no id: taken", Line::Stale, |h| vec![json_line(&o2(h)), json_line(&g2(h, json!({"-id": null})))]);
        let r2 = r.clone();
        case!("no level: full", Line::Pass, |h| vec![json_line(&r2(h, json!({"-level": null})))]);
        let r2 = r.clone();
        case!("level steps", Line::Steps, |h| vec![json_line(&r2(h, json!({"level": "steps"})))]);
        let r2 = r.clone();
        case!("an unknown level: full", Line::Pass, |h| vec![json_line(&r2(h, json!({"level": "Steps"})))]);
        let r2 = r.clone();
        case!("an empty level: full", Line::Pass, |h| vec![json_line(&r2(h, json!({"level": ""})))]);
        let r2 = r.clone();
        case!("a level that is no text: full", Line::Pass, |h| vec![json_line(&r2(h, json!({"level": 1})))]);
        let r2 = r.clone();
        case!("level full", Line::Pass, |h| vec![json_line(&r2(h, json!({"level": "full"})))]);
        let r2 = r.clone();
        case!("a plan hash that is no text: as no hash", Line::Pass, |h| vec![json_line(&r2(h, json!({"plan_hash": 5})))]);
        v
    };

    for (name, build, line) in &cases {
        let (repo, head) = done();
        let dir = repo.path();
        // The bytes go to the file as they are: a byte that is no UTF-8 stays in it.
        let bytes = text_of(&build(&head));
        std::fs::write(dir.join(".stapel/tickets/ABC-1/runs.jsonl"), &bytes).unwrap();
        if name.contains("no UTF-8") {
            assert!(std::str::from_utf8(&std::fs::read(dir.join(".stapel/tickets/ABC-1/runs.jsonl")).unwrap()).is_err(), "{name}");
        }
        let (code, out, err) = lines_of(dir, &["next"]);
        let next = out.lines().find(|l| l.starts_with("next: ")).unwrap_or("(no next line)");
        let want_next = match line {
            Line::Pass => SUMMARY,
            Line::Fail => FIX,
            _ => RUN_HEAD,
        };
        if code != Some(0) || next != want_next {
            failed.push(format!("next: {name}: exit {code:?}, {next}: {err}\n  want: {want_next}"));
        }
        let (code, out, err) = lines_of(dir, &["close", "ABC-1", "--reason", "merged"]);
        let status = lines_of(dir, &["status", "ABC-1"]).1;
        let status_line = status.lines().find(|l| l.starts_with("check:")).unwrap_or("").to_string();
        match line {
            Line::Pass => {
                if code != Some(0) {
                    failed.push(format!("close: {name}: exit {code:?}: {out}{err}"));
                }
            }
            Line::Steps => {
                if code != Some(1) || !err.contains(GATE) {
                    failed.push(format!("close: {name}: exit {code:?}: {err}\n  want: {GATE}"));
                }
            }
            _ => {
                let want = format!("close needs a current passing check ({status_line})");
                if code != Some(1) || !err.contains(&want) {
                    failed.push(format!("close: {name}: exit {code:?}: {err}\n  want: {want}"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{} cases differ:\n{}", failed.len(), failed.join("\n"));
}
