//! STP-65: the pilot of the test pyramid features in this repository. The tests read the working tree
//! that holds this file; no test of this file runs a nested cargo build (STP-4), the suites run with a
//! fake cargo. The e2e tests of `e2e_cargo.rs` run the real cargo on a toy project, under the held cargo mark.

mod common;

use common::{fake_cargo, stapel};
use stapel_testkit::read_note;
use std::path::{Path, PathBuf};

/// This repository: the working tree that holds the test file.
fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn stapel_toml() -> toml::Table {
    let path = repo().join(".stapel/stapel.toml");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .parse::<toml::Table>()
        .unwrap()
}

// AC-1 of STP-84
#[test]
fn a_note_with_brackets_is_read() {
    let want = vec![
        ("unit", 0, 20),
        ("component", 0, 10),
        ("library-api", 5, 30),
        ("system", 50, 95),
        ("e2e", 0, 10),
    ];
    let plain = "pyramid target: unit 0-20, component 0-10, library-api 5-30, system 50-95, e2e 0-10, tolerance 5";
    assert_eq!(read_note(plain), Ok((5, want.clone())));
    // The note of 2026-12-25, in the words of the person.
    let brackets = "pyramid reviewed: 2026-12-25, the person: the target stays (unit 0-20, component 0-10, \
                    library-api 5-30, system 50-95, e2e 0-10, tolerance 5); all shares are inside it.";
    assert_eq!(read_note(brackets), Ok((5, want.clone())));
    let stop = format!("{}.", plain.replace("unit 0-20", "(unit: 0-20)"));
    assert_eq!(read_note(&stop), Ok((5, want)));
    // A note that says less is an error that names what is missing.
    let error = read_note(&plain.replace("tolerance 5", "tolerance none")).unwrap_err();
    assert!(error.starts_with("no tolerance"), "{error}");
    let error = read_note(&brackets.replace("system 50-95", "system as before")).unwrap_err();
    assert!(error.starts_with("no range of system"), "{error}");
}

#[test]
fn target_is_the_program_proposal() {
    let dir = repo();

    // The newest pyramid decision of the ledger: `pyramid target: ` and `pyramid reviewed: ` notes.
    let ledger = std::fs::read_to_string(dir.join(".stapel/process-ledger.jsonl")).unwrap();
    let note = ledger
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|v| v["kind"] == "decision")
        .filter_map(|v| v["note"].as_str().map(str::to_string))
        .filter(|n| n.starts_with("pyramid target: ") || n.starts_with("pyramid reviewed: "))
        .last()
        .expect("no pyramid decision in the ledger");
    let (printed, proposed) = read_note(&note).unwrap_or_else(|e| panic!("{e}"));

    let config = stapel_toml();
    let pyramid = config
        .get("pyramid")
        .and_then(|v| v.as_table())
        .expect("no [pyramid] table in .stapel/stapel.toml");
    let target = pyramid
        .get("target")
        .and_then(|v| v.as_table())
        .expect("no [pyramid.target] table in .stapel/stapel.toml");

    // The tolerance and each range equal the proposal.
    let tolerance = pyramid.get("tolerance").and_then(|v| v.as_integer());
    assert_eq!(tolerance, Some(printed));
    let mut ranges = 0;
    for (level, lo, hi) in proposed {
        let range: Vec<i64> = target
            .get(level)
            .and_then(|v| v.as_array())
            .unwrap_or_else(|| panic!("no range of {level} in [pyramid.target]"))
            .iter()
            .map(|v| v.as_integer().unwrap())
            .collect();
        assert_eq!(range, [lo, hi], "{level}");
        ranges += 1;
    }
    assert_eq!(ranges, 5, "{note}");
    assert_eq!(target.len(), 5);

    // The guards folder.
    let guards = config.get("guards").and_then(|v| v.as_table());
    assert_eq!(
        guards.and_then(|g| g.get("dir")).and_then(|v| v.as_str()),
        Some("guards")
    );
}

/// The level, the technique and the `path:line` of a test line: the name is left out, since the list file
/// gives a unit test its libtest name (`time::tests::x`) and `stapel pyramid --list` its name in the
/// file (`tests::x`).
fn place(line: &str) -> String {
    line.split(' ').take(3).collect::<Vec<_>>().join(" ")
}

/// The lines of the list file named in the line `list: <path>` of `stdout`.
fn list_lines(stdout: &str) -> Vec<String> {
    let path = stdout
        .lines()
        .find_map(|l| l.strip_prefix("list: "))
        .unwrap_or_else(|| panic!("no list line in: {stdout}"));
    let mut lines: Vec<String> = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .lines()
        .map(place)
        .collect();
    lines.sort();
    lines
}

#[test]
fn suites_leave_e2e_to_release() {
    let dir = repo();

    // `[suites.ticket]` is exactly the five-level-less selection with the unkinded tests.
    let config = stapel_toml();
    let suites = config
        .get("suites")
        .and_then(|v| v.as_table())
        .expect("no [suites] table in .stapel/stapel.toml");
    let ticket = suites
        .get("ticket")
        .and_then(|v| v.as_table())
        .expect("no [suites.ticket] table");
    let expected: toml::Table = "levels = [\"unit\", \"component\", \"library-api\", \"system\"]\n\
                                 unkinded = true\n"
        .parse()
        .unwrap();
    assert_eq!(ticket, &expected);
    assert!(suites.get("release").is_some_and(|v| v.is_table()));

    // The counted tests.
    let out = stapel(&dir).args(["pyramid", "--list"]).assert().success();
    let counted = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    // Only the lines of tests (`<level> <technique> <path>:<line> <name>`), not the count lines after them.
    let mut all: Vec<String> = counted
        .lines()
        .filter(|l| l.split(' ').nth(2).is_some_and(|p| p.contains(".rs:")))
        .map(place)
        .collect();
    all.sort();
    let mut no_e2e: Vec<String> = all
        .iter()
        .filter(|l| l.split(' ').next() != Some("e2e"))
        .cloned()
        .collect();
    no_e2e.sort();

    // Each suite runs with a fake cargo first in `PATH`.
    let scratch = tempfile::tempdir().unwrap();
    fake_cargo(scratch.path());
    let path = format!(
        "{}:{}",
        scratch.path().display(),
        std::env::var("PATH").unwrap()
    );
    let run = |name: &str| -> Vec<String> {
        let out = stapel(&dir)
            .args(["suite", name])
            .env("PATH", &path)
            // The held mark of an outer `stapel cargo` stays: without it the suite would wait for the
            // lock of this worktree, which the outer run holds.
            .output()
            .unwrap();
        list_lines(&String::from_utf8(out.stdout).unwrap())
    };
    assert_eq!(run("ticket"), no_e2e);
    assert_eq!(run("release"), all);
}

#[test]
fn every_test_has_a_kind() {
    let dir = repo();
    let out = stapel(&dir).args(["pyramid"]).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    let count = |prefix: &str| -> u64 {
        stdout
            .lines()
            .find_map(|l| l.strip_prefix(prefix))
            .unwrap_or_else(|| panic!("no line {prefix:?} in: {stdout}"))
            .trim()
            .parse()
            .unwrap()
    };
    assert_eq!(count("no-level "), 0, "{stdout}");
    assert_eq!(count("no-technique "), 0, "{stdout}");
    assert!(count("level e2e ") >= 3, "{stdout}");
    assert!(count("technique property-based ") > 5, "{stdout}");
    assert!(
        !stderr
            .lines()
            .any(|l| l == "note: no pyramid target; see stapel pyramid propose"),
        "{stderr}"
    );

    let out = stapel(&dir).args(["pyramid", "--list"]).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let listed = String::from_utf8(out.stdout).unwrap();
    for name in [
        "check_passes_on_real_cargo",
        "check_fails_on_real_cargo",
        "release_suite_reports",
    ] {
        let line = listed
            .lines()
            .find(|l| l.split(' ').nth(3) == Some(name))
            .unwrap_or_else(|| panic!("{name} is not listed: {listed}"));
        assert_eq!(line.split(' ').next(), Some("e2e"), "{line}");
    }
}

#[test]
fn release_workflow_runs_the_release_suite() {
    let path = repo().join(".github/workflows/stapel-release.yml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "the release workflow {} is missing (write it with stapel init): {e}",
            path.display()
        )
    });
    let command = "cargo install --path crates/stapel-cli --locked";
    let install = text
        .lines()
        .position(|l| l.trim() == format!("run: '{command}'"))
        .unwrap_or_else(|| panic!("no step installs stapel with {command}: {text}"));
    let suite = text
        .lines()
        .position(|l| l.trim_end().ends_with("run: stapel suite release"))
        .unwrap_or_else(|| panic!("no step runs stapel suite release: {text}"));
    assert!(suite > install, "the suite runs before the install: {text}");
}

#[test]
fn push_suite_runs_every_test() {
    let table = stapel_toml();
    let ci = table
        .get("ci")
        .and_then(|v| v.as_table())
        .unwrap_or_else(|| panic!("no [ci] table: {table:?}"));
    assert_eq!(
        ci.get("install").and_then(|v| v.as_str()),
        Some("cargo install --path crates/stapel-cli --locked")
    );
    let push = table
        .get("suites")
        .and_then(|v| v.get("push"))
        .and_then(|v| v.as_table())
        .unwrap_or_else(|| panic!("no [suites.push] table: {table:?}"));
    assert!(push.is_empty(), "[suites.push] has keys: {push:?}");
}

#[test]
fn check_installs_from_main() {
    let from_main =
        "cargo install --git https://github.com/kyyyyf/stapel --branch main --locked stapel-cli";
    let own = "cargo install --path crates/stapel-cli --locked";
    let table = stapel_toml();
    let ci = table
        .get("ci")
        .and_then(|v| v.as_table())
        .unwrap_or_else(|| panic!("no [ci] table: {table:?}"));
    assert_eq!(ci.get("check_install").and_then(|v| v.as_str()), Some(from_main));
    assert_eq!(ci.get("install").and_then(|v| v.as_str()), Some(own));

    // The `run` line of the step `Install stapel` of a workflow.
    let install_run = |file: &str| -> String {
        let text = std::fs::read_to_string(repo().join(".github/workflows").join(file))
            .unwrap_or_else(|e| panic!("{file}: {e}"));
        let lines: Vec<&str> = text.lines().collect();
        let step = lines
            .iter()
            .position(|l| l.trim() == "- name: Install stapel")
            .unwrap_or_else(|| panic!("{file} has no step Install stapel: {text}"));
        lines[step + 1..]
            .iter()
            .map(|l| l.trim())
            .find(|l| l.starts_with("run:"))
            .unwrap_or_else(|| panic!("{file}: the step has no run: {text}"))
            .to_string()
    };
    assert_eq!(install_run("stapel-check.yml"), format!("run: '{from_main}'"));
    assert_eq!(install_run("stapel-push.yml"), format!("run: '{own}'"));
    assert_eq!(install_run("stapel-release.yml"), format!("run: '{own}'"));

    let doc = std::fs::read_to_string(repo().join("docs/install.md")).unwrap();
    assert!(doc.contains("check_install"), "docs/install.md does not name check_install");
}

#[test]
fn every_e2e_cargo_test_is_e2e() {
    let dir = repo();
    let out = stapel(&dir).args(["pyramid", "--list"]).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let listed = String::from_utf8(out.stdout).unwrap();
    let file = "crates/stapel-cli/tests/e2e_cargo.rs";
    let lines: Vec<&str> = listed
        .lines()
        .filter(|l| {
            l.split(' ')
                .nth(2)
                .and_then(|p| p.rsplit_once(':'))
                .is_some_and(|(path, _)| path == file)
        })
        .collect();
    for line in &lines {
        assert_eq!(line.split(' ').next(), Some("e2e"), "{line}");
    }
    let source = std::fs::read_to_string(dir.join(file)).unwrap();
    let tests = source.lines().filter(|l| l.trim() == "#[test]").count();
    assert!(tests > 0, "no #[test] in {file}");
    assert_eq!(lines.len(), tests, "{listed}");
}

// STP-66 AC-11: this repository opens the page in Zed.
#[test]
fn editor_opens_zed() {
    let table = stapel_toml();
    let editor = table
        .get("editor")
        .and_then(|v| v.as_table())
        .expect("[editor] table");
    assert_eq!(
        editor.get("open").and_then(|v| v.as_str()),
        Some("open -a Zed {path}")
    );
}

// STP-74 AC-11: the Rust version of this repository is pinned to one exact version.
#[test]
fn toolchain_is_pinned() {
    let path = repo().join("rust-toolchain.toml");
    let table = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .parse::<toml::Table>()
        .unwrap();
    let toolchain = table
        .get("toolchain")
        .and_then(|v| v.as_table())
        .expect("[toolchain] table");
    let channel = toolchain
        .get("channel")
        .and_then(|v| v.as_str())
        .expect("toolchain.channel");
    let parts: Vec<&str> = channel.split('.').collect();
    assert!(
        parts.len() == 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())),
        "channel {channel:?} is not three numbers joined by dots"
    );
    let numbers: Vec<u64> = parts.iter().map(|p| p.parse().unwrap()).collect();
    assert!(
        numbers.as_slice() >= [1u64, 100, 1].as_slice(),
        "channel {channel:?} is older than 1.100.1"
    );
    let components = toolchain
        .get("components")
        .and_then(|v| v.as_array())
        .expect("toolchain.components");
    assert!(
        components.iter().any(|c| c.as_str() == Some("rust-analyzer")),
        "components {components:?} lack rust-analyzer"
    );
}

// STP-68 AC-17: this repository names the Rust SCIP indexer and the catalogue has its section.
#[test]
fn precise_rust() {
    let table = stapel_toml();
    let precise = table
        .get("precise")
        .and_then(|v| v.as_table())
        .expect("[precise] table");
    assert_eq!(
        precise.get("rust").and_then(|v| v.as_str()),
        Some("rust-analyzer scip . --output {output}")
    );
    let yml = std::fs::read_to_string(repo().join(".stapel/config/external-states.yml")).unwrap();
    assert!(
        yml.lines().any(|l| l == "scip-indexer:"),
        "no scip-indexer section"
    );
}
