//! STP-4: `stapel check`, the RED to GREEN check of a ticket's steps.

mod common;

use common::{read, stapel};
use predicates::str::contains;
use std::path::Path;
use tempfile::TempDir;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Commits everything with fixed author, committer and dates, so commit ids repeat.
fn commit(dir: &Path, message: &str) {
    let n = std::process::Command::new("git")
        .args(["rev-list", "--count", "--all"])
        .current_dir(dir)
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .trim()
                .parse::<u32>()
                .unwrap_or(0)
        })
        .unwrap_or(0);
    let date = format!("2026-01-01T00:{:02}:{:02}Z", n / 60, n % 60);
    git(dir, &["add", "-A"]);
    let out = std::process::Command::new("git")
        .args(["commit", "-q", "--allow-empty", "-m", message])
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "test-user")
        .env("GIT_AUTHOR_EMAIL", "test-user.invalid")
        .env("GIT_COMMITTER_NAME", "test-user")
        .env("GIT_COMMITTER_EMAIL", "test-user.invalid")
        .env("GIT_AUTHOR_DATE", &date)
        .env("GIT_COMMITTER_DATE", &date)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

const LIB: &str = "pub fn add(a: u32, b: u32) -> u32 {\n    a + b\n}\n";

/// A stapel repository with a one-crate cargo workspace (`crates/tiny`) and ticket ABC-1, all
/// committed.
fn cargo_repo() -> TempDir {
    fill_cargo_repo(common::git_repo())
}

/// The cargo repository of `cargo_repo` in an existing git repository.
fn fill_cargo_repo(repo: TempDir) -> TempDir {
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
    write(dir, "crates/tiny/src/lib.rs", LIB);
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn starts() {\n    assert_eq!(tiny::add(1, 1), 2);\n}\n",
    );
    write(dir, ".gitignore", "/target\n");
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    common::keep_level_all(dir);
    stapel(dir).args(["new", "First"]).assert().success();
    // `stapel check` runs cargo with `--locked`, so the lock file is part of the repository.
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

fn list(dir: &Path) -> String {
    let out = stapel(dir)
        .args(["check", "ABC-1", "--list"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(out).unwrap()
}

/// The lines of the `--list` output under one label.
fn step_block(text: &str, label: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if !line.starts_with(' ') {
            inside = line == label;
            continue;
        }
        if inside {
            out.push(line.trim().to_string());
        }
    }
    out
}

// STP-4 AC-1: steps are paired by label, in history order; merged side commits are not read.
#[test]
fn list_pairs_red_and_green_by_label() {
    let repo = cargo_repo();
    let dir = repo.path();
    let basic = read(dir, "crates/tiny/tests/basic.rs");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        &format!("{basic}\n#[test]\nfn first() {{\n    assert_eq!(tiny::add(2, 2), 4);\n}}\n"),
    );
    commit(dir, "ABC-1 step 1 RED: first test");
    commit(dir, "ABC-1 step 1 GREEN: first code");
    let basic = read(dir, "crates/tiny/tests/basic.rs");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        &format!("{basic}\n#[test]\nfn second() {{\n    assert_eq!(tiny::add(3, 3), 6);\n}}\n"),
    );
    commit(dir, "ABC-1 code review round 1 RED: second test");
    commit(dir, "ABC-1 code review round 1 GREEN: second code");

    let main = git(dir, &["branch", "--show-current"]).trim().to_string();
    git(dir, &["checkout", "-q", "-b", "side"]);
    write(dir, "crates/tiny/tests/side.rs", "#[test]\nfn side() {}\n");
    commit(dir, "ABC-1 step 9 RED: on a side branch");
    git(dir, &["checkout", "-q", &main]);
    git(
        dir,
        &[
            "-c",
            "user.email=test-user.invalid",
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "merge side",
            "side",
        ],
    );

    let text = list(dir);
    let labels: Vec<&str> = text.lines().filter(|l| !l.starts_with(' ')).collect();
    assert_eq!(
        labels,
        ["ticket: ABC-1", "step 1", "code review round 1"],
        "{text}"
    );
    let first = step_block(&text, "step 1");
    assert!(
        first
            .iter()
            .any(|l| l.starts_with("red: ") && l.ends_with("ABC-1 step 1 RED: first test")),
        "{text}"
    );
    assert!(
        first
            .iter()
            .any(|l| l.starts_with("green: ") && l.ends_with("ABC-1 step 1 GREEN: first code")),
        "{text}"
    );
    assert!(first.contains(&"tiny/basic::first".to_string()), "{text}");
    assert!(
        step_block(&text, "code review round 1").contains(&"tiny/basic::second".to_string()),
        "{text}"
    );
    assert!(!text.contains("step 9"), "{text}");
}

// STP-4 AC-1: only `<KEY> <label> RED: ` and `… GREEN: ` subjects of this key are step commits.
#[test]
fn list_ignores_other_keys_and_prose() {
    let repo = cargo_repo();
    let dir = repo.path();
    let basic = read(dir, "crates/tiny/tests/basic.rs");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        &format!("{basic}\n#[test]\nfn real() {{}}\n"),
    );
    commit(dir, "ABC-1 step 1 RED: real");
    for subject in [
        "ABC-10 step 1 RED: another ticket",
        "ABC-1: notes about step 2 RED: prose",
        "ABC-1 RED: no label",
        "ABC-1  GREEN: blank label",
        "abc-1 step 3 RED: lower case key",
        "ABC-1 step 1 green: lower case marker",
    ] {
        commit(dir, subject);
    }
    commit(dir, "ABC-1 step 1 GREEN: fix RED: notes");

    let text = list(dir);
    let labels: Vec<&str> = text.lines().filter(|l| !l.starts_with(' ')).collect();
    assert_eq!(labels, ["ticket: ABC-1", "step 1"], "{text}");
    let block = step_block(&text, "step 1");
    assert_eq!(
        block.iter().filter(|l| l.starts_with("red: ")).count(),
        1,
        "{text}"
    );
    let greens: Vec<&String> = block.iter().filter(|l| l.starts_with("green: ")).collect();
    assert_eq!(greens.len(), 1, "{text}");
    assert!(
        greens[0].ends_with("ABC-1 step 1 GREEN: fix RED: notes"),
        "{text}"
    );
}

// STP-4 AC-1: step tests are those whose text the RED adds or changes; comments, whitespace and
// helpers do not count, and literals are kept byte for byte.
#[test]
fn list_finds_added_and_changed_tests() {
    let repo = cargo_repo();
    let dir = repo.path();
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn starts() {\n    assert_eq!(tiny::add(1, 1), 2);\n}\n\n\
         #[test]\nfn same() {\n    assert_eq!(tiny::add(0, 0), 0);\n}\n\n\
         #[test]\nfn changed() {\n    assert_eq!(tiny::add(1, 2), 3);\n}\n\n\
         #[test]\nfn literal() {\n    let s = \"a } // b\";\n    assert_eq!(s.len(), 8);\n}\n",
    );
    commit(dir, "ABC-1: more tests before the ticket's steps");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "// A comment that changes nothing.\n#[test]\nfn starts() {\n    assert_eq!(tiny::add(1, 1), 2); // why\n}\n\n\
         #[test]\nfn same() {\n        assert_eq!( tiny::add(0, 0),\n 0 );\n}\n\n\
         #[test]\nfn changed() {\n    assert_eq!(tiny::add(1, 2), 4);\n}\n\n\
         #[test]\nfn literal() {\n    let s = \"a  } // b\";\n    assert_eq!(s.len(), 8);\n}\n\n\
         fn helper() -> u32 {\n    7\n}\n\n\
         #[test]\nfn added() {\n    assert_eq!(helper(), 7);\n}\n\n\
         mod nested {\n    #[test]\n    fn inner() {}\n}\n",
    );
    commit(dir, "ABC-1 step 1 RED: added and changed");
    let text = list(dir);
    let tests: Vec<String> = step_block(&text, "step 1")
        .into_iter()
        .filter(|l| l.starts_with("tiny/"))
        .collect();
    assert_eq!(
        tests,
        [
            "tiny/basic::added",
            "tiny/basic::changed",
            "tiny/basic::literal"
        ],
        "{text}"
    );
}

// STP-4 AC-1: a renamed test file keeps its tests; only a changed text makes a step test.
#[test]
fn list_keeps_renamed_and_reformatted_tests() {
    let repo = cargo_repo();
    let dir = repo.path();
    // A file large enough that git's rename detection (50 % similarity) sees the move.
    let mut big = read(dir, "crates/tiny/tests/basic.rs");
    for n in 0..12 {
        big.push_str(&format!(
            "\n#[test]\nfn kept_{n}() {{\n    assert_eq!(tiny::add({n}, 0), {n});\n}}\n"
        ));
    }
    write(dir, "crates/tiny/tests/basic.rs", &big);
    commit(dir, "ABC-1: tests before the ticket's steps");
    git(
        dir,
        &[
            "mv",
            "crates/tiny/tests/basic.rs",
            "crates/tiny/tests/moved.rs",
        ],
    );
    let moved = read(dir, "crates/tiny/tests/moved.rs");
    write(
        dir,
        "crates/tiny/tests/moved.rs",
        &format!("{moved}\n#[test]\nfn fresh() {{\n    assert_eq!(tiny::add(5, 5), 10);\n}}\n"),
    );
    commit(dir, "ABC-1 step 1 RED: rename and add");
    let text = list(dir);
    let tests: Vec<String> = step_block(&text, "step 1")
        .into_iter()
        .filter(|l| l.starts_with("tiny/"))
        .collect();
    assert_eq!(tests, ["tiny/moved::fresh"], "{text}");
}

/// Commit ids replaced by `<sha>`, so golden files hold no ids.
fn without_ids(text: &str) -> String {
    text.lines()
        .map(|line| format!("{}\n", line_without_ids(line)))
        .collect()
}

fn line_without_ids(text: &str) -> String {
    text.split(' ')
        .map(|w| {
            if w.len() == 7
                && w.chars()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            {
                "<sha>"
            } else {
                w
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// STP-4 AC-1: the layout of `--list`; it works without `[check]` and refuses with exit 2 for an
// unknown key or a ticket without step commits.
#[test]
fn list_matches_golden() {
    let repo = cargo_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["check", "ABC-1", "--list"])
        .assert()
        .code(2)
        .stderr(contains("no step commits"));
    stapel(dir)
        .args(["check", "ABC-7", "--list"])
        .assert()
        .code(2);

    let basic = read(dir, "crates/tiny/tests/basic.rs");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        &format!("{basic}\n#[test]\nfn adds_two() {{\n    assert_eq!(tiny::add(2, 2), 4);\n}}\n"),
    );
    commit(dir, "ABC-1 step 1 RED: first test");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{LIB}\npub fn one() -> u32 {{\n    1\n}}\n"),
    );
    commit(dir, "ABC-1 step 1 GREEN: first code");
    let basic = read(dir, "crates/tiny/tests/basic.rs");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        &format!("{basic}\n#[test]\nfn one() {{\n    assert_eq!(tiny::one(), 1);\n}}\n"),
    );
    commit(dir, "ABC-1 step 2 RED: second test");

    // Without [check] the list still works.
    let config = read(dir, ".stapel/stapel.toml");
    let without: String = config
        .lines()
        .filter(|l| {
            !(l.starts_with("[check]") || l.starts_with("runner") || l.starts_with("timeout_secs"))
        })
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::write(dir.join(".stapel/stapel.toml"), without).unwrap();

    let text = list(dir);
    let golden = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/check_list.txt"),
    )
    .unwrap();
    assert_eq!(without_ids(&text), golden, "actual:\n{text}");
}

// ---- STP-4 AC-2: outcomes from history alone ----

/// Appends a test function to `crates/tiny/tests/<file>.rs`.
fn add_test(dir: &Path, file: &str, name: &str, body: &str) {
    let rel = format!("crates/tiny/tests/{file}.rs");
    let old = std::fs::read_to_string(dir.join(&rel)).unwrap_or_default();
    let marker = fake_marker(body);
    write(
        dir,
        &rel,
        &format!("{old}\n#[test]\nfn {name}() {{\n    {marker}{body}\n}}\n"),
    );
}

/// The `// fake:` comment (see `common/fake_cargo.sh`) for the library calls that the fixtures
/// of this file get wrong at first, so that the fake cargo fails the same tests as the real
/// one: `triple` is `x * 2` until it is `x * 3`; `half`, `quarter` and `one` do not exist.
fn fake_marker(body: &str) -> String {
    if body.contains("assert!(false)") || body.contains("tiny::add(1, 1), 3") {
        "// fake: needs a text that no source has\n    ".to_string()
    } else if body.contains("tiny::triple(2), 6") {
        "// fake: needs x * 3\n    ".to_string()
    } else if body.contains("tiny::half(") {
        "// fake: item pub fn half\n    ".to_string()
    } else if body.contains("tiny::quarter(") {
        "// fake: item pub fn quarter\n    ".to_string()
    } else if body.contains("tiny::one(") {
        "// fake: item pub fn one\n    ".to_string()
    } else {
        String::new()
    }
}

/// Replaces text in a file.
fn edit(dir: &Path, rel: &str, from: &str, to: &str) {
    let old = read(dir, rel);
    assert!(old.contains(from), "{rel} has no {from:?}");
    write(dir, rel, &old.replacen(from, to, 1));
}

/// One full `stapel check` at a time, with two build jobs: every run builds with cargo, and many
/// at once exhaust the machine's memory.
static CARGO: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The cargo a `stapel check` run finds first (STP-35 AC-2): the fake cargo of `common` compiles
/// nothing; the real one builds the fixture.
#[derive(Clone, Copy, PartialEq)]
enum Cargo {
    Fake,
    Real,
}

/// The tests that run `stapel check` with the real cargo: the tests of the cargo boundary (the
/// program, its environment, the build inputs, the real build). Every other test of this file
/// runs the fake cargo. `check::real_cargo_only_at_the_boundary` keeps the list exact.
const REAL_CARGO: &[&str] = &[
    "cargo_error_is_not_a_red",
    "cargo_runs_see_every_allowed_variable_and_one_cargo",
    "cargo_runs_with_the_allow_list_only",
    "child_output_cannot_fake_a_result",
    "closed_ticket_is_checked_at_its_last_commit",
    "config_planted_during_a_run_is_seen",
    "detached_grandchild_does_not_hang_the_check",
    "fake_cargo_matches_real_cargo",
    "no_run_after_a_build_input_hit",
    "outcome_pass_with_assert_and_compile_reds",
    "outcome_removed_or_ignored_at_head",
    "outcome_unverified_on_ignored_or_unmatched_test",
    "outcome_unverified_on_timeout_and_stale_lock",
    "worktree_is_outside_the_repository",
];

/// A folder with the fake cargo, made once; the process ends it with the temporary folder.
fn fake_cargo_dir() -> &'static Path {
    static DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap().keep();
        common::fake_cargo(&dir);
        dir
    })
}

/// The path of the fake cargo, for a stand-in script that runs a cargo after its own work.
fn fake_cargo_program() -> String {
    fake_cargo_dir().join("cargo").to_string_lossy().into_owned()
}

/// The one command that runs `stapel check ABC-1`, with two build jobs. With `Cargo::Fake` the fake
/// cargo comes first in `PATH`, so a `[check] cargo` key, if set, still wins.
fn check_command(dir: &Path, cargo: Cargo) -> assert_cmd::Command {
    let mut cmd = stapel(dir);
    cmd.args(["check", "ABC-1"]).env("CARGO_BUILD_JOBS", "2");
    if cargo == Cargo::Fake {
        let path = std::env::var_os("PATH").unwrap();
        let mut paths = vec![fake_cargo_dir().to_path_buf()];
        paths.extend(std::env::split_paths(&path));
        cmd.env("PATH", std::env::join_paths(paths).unwrap());
    }
    cmd
}

/// Runs `stapel check ABC-1` with extra environment variables. Real runs go one at a time: every
/// run builds with cargo, and many at once exhaust the machine's memory.
fn run_check(dir: &Path, cargo: Cargo, envs: &[(&str, &Path)]) -> std::process::Output {
    let _one = (cargo == Cargo::Real).then(|| CARGO.lock().unwrap_or_else(|e| e.into_inner()));
    let mut cmd = check_command(dir, cargo);
    for (n, v) in envs {
        cmd.env(n, v);
    }
    cmd.output().unwrap()
}

fn report(out: &std::process::Output) -> (i32, String) {
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code().unwrap_or(-1), text)
}

fn full_check(dir: &Path) -> std::process::Output {
    run_check(dir, Cargo::Fake, &[])
}

/// `stapel check ABC-1` with the fake cargo: exit code and output.
fn check(dir: &Path) -> (i32, String) {
    report(&full_check(dir))
}

/// `stapel check ABC-1` with the given cargo: exit code and output.
fn check_with(dir: &Path, cargo: Cargo) -> (i32, String) {
    report(&run_check(dir, cargo, &[]))
}

/// The outcome printed for a label: the word after `<label>: `.
fn outcome<'a>(text: &'a str, label: &str) -> &'a str {
    let prefix = format!("{label}: ");
    text.lines()
        .find_map(|l| l.strip_prefix(&prefix))
        .unwrap_or_else(|| panic!("no line for {label}:\n{text}"))
        .split([' ', ':'])
        .next()
        .unwrap()
}

#[test]
fn outcome_unpaired_and_duplicate() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "one", "assert!(true);");
    commit(dir, "ABC-1 step 1 RED: only a red");
    commit(dir, "ABC-1 step 2 GREEN: only a green");
    commit(dir, "ABC-1 step 3 GREEN: green first");
    add_test(dir, "basic", "three", "assert!(true);");
    commit(dir, "ABC-1 step 3 RED: then red");
    add_test(dir, "basic", "four", "assert!(true);");
    commit(dir, "ABC-1 step 4 RED: red");
    add_test(dir, "basic", "four_b", "assert!(true);");
    commit(dir, "ABC-1 step 4 RED: red again");
    commit(dir, "ABC-1 step 4 GREEN: green");
    add_test(dir, "basic", "five", "assert!(true);");
    commit(dir, "ABC-1 step 5 RED: red");
    commit(dir, "ABC-1 step 5 GREEN: green");
    commit(dir, "ABC-1 step 5 GREEN: green again");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    for (label, want) in [
        ("step 1", "unpaired"),
        ("step 2", "unpaired"),
        ("step 3", "unpaired"),
        ("step 4", "duplicate"),
        ("step 5", "duplicate"),
    ] {
        assert_eq!(outcome(&text, label), want, "{label}\n{text}");
    }
}

#[test]
fn outcome_no_tests_for_delete_only_red() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "doomed", "assert!(true);");
    write(dir, "crates/tiny/tests/golden/out.txt", "old\n");
    write(
        dir,
        "crates/tiny/tests/common/mod.rs",
        "pub fn helper() -> u32 {\n    1\n}\n",
    );
    commit(dir, "ABC-1: tests before the steps");
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn doomed() {\n    assert!(true);\n}\n",
        "",
    );
    commit(dir, "ABC-1 step 1 RED: delete a test");
    commit(dir, "ABC-1 step 1 GREEN: code");
    write(dir, "crates/tiny/tests/golden/out.txt", "new\n");
    commit(dir, "ABC-1 step 2 RED: golden file only");
    commit(dir, "ABC-1 step 2 GREEN: code");
    edit(dir, "crates/tiny/tests/common/mod.rs", "1", "2");
    commit(dir, "ABC-1 step 3 RED: helper only");
    commit(dir, "ABC-1 step 3 GREEN: code");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    for label in ["step 1", "step 2", "step 3"] {
        assert_eq!(outcome(&text, label), "no-tests", "{label}\n{text}");
    }
}

#[test]
fn outcome_red_changes_code() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "a", "assert_eq!(tiny::add(1, 2), 3);");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{LIB}\npub fn more() {{}}\n"),
    );
    commit(dir, "ABC-1 step 1 RED: test and code");
    commit(dir, "ABC-1 step 1 GREEN: code");
    add_test(dir, "basic", "b", "assert!(true);");
    write(dir, "docs/impl.rs", "pub fn hidden() {}\n");
    commit(dir, "ABC-1 step 2 RED: code under docs");
    commit(dir, "ABC-1 step 2 GREEN: code");
    add_test(dir, "basic", "c", "assert!(true);");
    write(dir, "crates/tiny/build.rs", "fn main() {}\n");
    commit(dir, "ABC-1 step 3 RED: a build script");
    commit(dir, "ABC-1 step 3 GREEN: code");
    add_test(dir, "basic", "d", "assert!(true);");
    edit(
        dir,
        "crates/tiny/Cargo.toml",
        "edition = \"2021\"\n",
        "edition = \"2021\"\nbuild = \"build.rs\"\n",
    );
    commit(dir, "ABC-1 step 4 RED: a manifest change");
    commit(dir, "ABC-1 step 4 GREEN: code");
    add_test(dir, "basic", "e", "assert!(true);");
    write(dir, "docs/notes.md", "Notes.\n");
    edit(
        dir,
        "crates/tiny/Cargo.toml",
        "build = \"build.rs\"\n",
        "build = \"build.rs\"\n\n[dev-dependencies]\n",
    );
    commit(
        dir,
        "ABC-1 step 5 RED: notes and an empty dev-dependencies table",
    );
    commit(dir, "ABC-1 step 5 GREEN: code");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    for label in ["step 1", "step 2", "step 3", "step 4"] {
        assert_eq!(outcome(&text, label), "red-changes-code", "{label}\n{text}");
    }
    assert!(text.contains("crates/tiny/src/lib.rs"), "{text}");
    assert!(text.contains("docs/impl.rs"), "{text}");
    assert_ne!(outcome(&text, "step 5"), "red-changes-code", "{text}");
}

#[test]
fn outcome_tests_changed_after_red() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "weakened", "assert_eq!(tiny::add(2, 2), 5);");
    commit(dir, "ABC-1 step 1 RED: a test");
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "assert_eq!(tiny::add(2, 2), 5);",
        "assert!(true);",
    );
    commit(dir, "ABC-1 step 1 GREEN: weakens the test");

    write(dir, "crates/tiny/tests/golden/out.txt", "expected\n");
    add_test(
        dir,
        "golden",
        "reads_golden",
        "assert_eq!(include_str!(\"golden/out.txt\"), \"expected\\n\");",
    );
    commit(dir, "ABC-1 step 2 RED: a golden file");
    commit(dir, "ABC-1 step 2 GREEN: code");
    write(
        dir,
        "crates/tiny/tests/golden/out.txt",
        "whatever the code prints\n",
    );
    commit(dir, "ABC-1: fix the golden");

    write(
        dir,
        "crates/tiny/tests/common/mod.rs",
        "pub fn expected() -> u32 {\n    7\n}\n",
    );
    add_test(
        dir,
        "helper",
        "uses_helper",
        "assert_eq!(tiny::add(3, 4), common::expected());",
    );
    edit(
        dir,
        "crates/tiny/tests/helper.rs",
        "\n#[test]",
        "mod common;\n\n#[test]",
    );
    commit(dir, "ABC-1 step 3 RED: a helper");
    commit(dir, "ABC-1 step 3 GREEN: code");
    edit(dir, "crates/tiny/tests/common/mod.rs", "7", "8");
    commit(dir, "ABC-1 step 3 follow-up: the helper changes");

    add_test(dir, "basic", "spaces", "assert_eq!(\"a b\".len(), 3);");
    commit(dir, "ABC-1 step 4 RED: a literal");
    edit(dir, "crates/tiny/tests/basic.rs", "\"a b\"", "\"ab\"");
    commit(dir, "ABC-1 step 4 GREEN: the literal changes");

    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    for label in ["step 1", "step 2", "step 3", "step 4"] {
        assert_eq!(outcome(&text, label), "tests-changed", "{label}\n{text}");
    }
}

#[test]
fn superseded_tests_are_shown() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "evolves", "assert_eq!(tiny::add(1, 1), 3);");
    commit(dir, "ABC-1 step 1 RED: first version");
    commit(dir, "ABC-1 step 1 GREEN: code");
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "assert_eq!(tiny::add(1, 1), 3);",
        "assert_eq!(tiny::add(1, 1), 4);",
    );
    commit(dir, "ABC-1 step 2 RED: second version");
    commit(dir, "ABC-1 step 2 GREEN: code");
    let (_, text) = check(dir);
    assert_ne!(outcome(&text, "step 1"), "tests-changed", "{text}");
    assert!(
        text.lines()
            .any(|l| l.trim() == "superseded by step 2: tiny/basic::evolves"),
        "{text}"
    );
}

#[test]
fn retired_tests_need_a_spec_change() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "kept", "assert!(true);");
    add_test(dir, "basic", "wrong_rule", "assert!(true);");
    commit(dir, "ABC-1 step 1 RED: two tests");
    commit(dir, "ABC-1 step 1 GREEN: code");
    add_test(dir, "basic", "only_one", "assert!(true);");
    commit(dir, "ABC-1 step 2 RED: one test");
    commit(dir, "ABC-1 step 2 GREEN: code");
    add_test(dir, "basic", "silently_gone", "assert!(true);");
    commit(dir, "ABC-1 step 3 RED: one test");
    commit(dir, "ABC-1 step 3 GREEN: code");
    add_test(dir, "basic", "new_rule", "assert!(true);");
    commit(dir, "ABC-1 step 4 RED: the new rule");
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn wrong_rule() {\n    assert!(true);\n}\n",
        "",
    );
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn only_one() {\n    assert!(true);\n}\n",
        "",
    );
    commit(
        dir,
        "ABC-1 step 4 GREEN: code\n\nspec change: AC-1, the old rules were wrong",
    );
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn silently_gone() {\n    assert!(true);\n}\n",
        "",
    );
    commit(dir, "ABC-1: tidy up");
    let (_, text) = check(dir);
    assert!(
        text.lines()
            .any(|l| l.trim() == "retired by step 4: tiny/basic::wrong_rule"),
        "{text}"
    );
    assert_eq!(outcome(&text, "step 2"), "retired", "{text}");
    assert!(
        !text.contains("retired by step 4: tiny/basic::silently_gone"),
        "{text}"
    );
    assert!(!text.contains("retired by ABC-1: tidy up"), "{text}");
}

#[test]
fn outcome_order_and_static_outcomes() {
    let repo = cargo_repo();
    let dir = repo.path();
    let marker = dir.join("a-step-test-ran");
    // A step test that would leave a marker if it ran: static outcomes run nothing.
    // Each run appends the commit it ran at; the suite runs at HEAD, so only HEAD may appear.
    let body = format!(
        "let h = std::process::Command::new(\"git\").args([\"rev-parse\", \"HEAD\"]).output().unwrap().stdout;\n    \
         use std::io::Write;\n    \
         std::fs::OpenOptions::new().create(true).append(true).open({:?}).unwrap().write_all(&h).unwrap();",
        marker.display().to_string()
    );
    add_test(dir, "basic", "leaves_a_marker", &body);
    commit(dir, "ABC-1 step 1 RED: two reds and no green");
    add_test(dir, "basic", "leaves_a_marker_too", &body);
    commit(dir, "ABC-1 step 1 RED: again");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{LIB}\npub fn x() {{}}\n"),
    );
    commit(dir, "ABC-1 step 2 RED: code and no test");
    commit(dir, "ABC-1 step 2 GREEN: code");
    add_test(dir, "basic", "marker_and_code", &body);
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{LIB}\npub fn y() {{}}\n"),
    );
    commit(dir, "ABC-1 step 3 RED: test and code");
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "fn marker_and_code() {\n",
        "fn marker_and_code() {\n    let _changed = 1;\n",
    );
    commit(dir, "ABC-1 step 3 GREEN: also changes the test");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 1"), "unpaired", "{text}");
    assert_eq!(outcome(&text, "step 2"), "no-tests", "{text}");
    assert_eq!(outcome(&text, "step 3"), "red-changes-code", "{text}");
    let head = git(dir, &["rev-parse", "HEAD"]);
    let ran = std::fs::read_to_string(&marker).unwrap_or_default();
    assert!(
        ran.lines().all(|l| l == head.trim()),
        "a step test ran at a step commit:\n{ran}\n{text}"
    );
}
// ---- STP-4 step 3 drift review D3-4 ----

// A rename below git's similarity threshold is an added file: all its tests are step tests.
#[test]
fn list_counts_a_dissimilar_rename_as_added() {
    let repo = cargo_repo();
    let dir = repo.path();
    git(
        dir,
        &[
            "mv",
            "crates/tiny/tests/basic.rs",
            "crates/tiny/tests/other.rs",
        ],
    );
    add_test(dir, "other", "new_one", "assert_eq!(tiny::add(4, 4), 8);");
    add_test(dir, "other", "new_two", "assert_eq!(tiny::add(5, 4), 9);");
    commit(dir, "ABC-1 step 1 RED: rename and rewrite");
    let text = list(dir);
    let tests: Vec<String> = step_block(&text, "step 1")
        .into_iter()
        .filter(|l| l.starts_with("tiny/"))
        .collect();
    assert_eq!(
        tests,
        [
            "tiny/other::new_one",
            "tiny/other::new_two",
            "tiny/other::starts"
        ],
        "{text}"
    );
}

// The first commit of a repository can be a RED commit; `--list` ignores a dirty tree.
#[test]
fn list_reads_a_root_commit_and_ignores_a_dirty_tree() {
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
    write(dir, "crates/tiny/src/lib.rs", LIB);
    add_test(dir, "basic", "first", "assert!(true);");
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    stapel(dir).args(["new", "First"]).assert().success();
    commit(dir, "ABC-1 step 1 RED: everything at once");
    write(dir, "crates/tiny/src/lib.rs", "uncommitted change\n");
    let text = list(dir);
    assert!(
        step_block(&text, "step 1").contains(&"tiny/basic::first".to_string()),
        "{text}"
    );
}

// ---- STP-4 step 4 drift review ----

// D4-1: only a commit of the ticket (its subject starts with the key) retires a test.
#[test]
fn retirement_needs_a_ticket_commit() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "foreign", "assert!(true);");
    add_test(dir, "basic", "ours", "assert!(true);");
    commit(dir, "ABC-1 step 1 RED: two tests");
    commit(dir, "ABC-1 step 1 GREEN: code");
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn foreign() {\n    assert!(true);\n}\n",
        "",
    );
    commit(dir, "XYZ-9: other work\n\nspec change: not this ticket's");
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn ours() {\n    assert!(true);\n}\n",
        "",
    );
    commit(
        dir,
        "ABC-1: drop a rule\n\nspec change: AC-1, the rule was wrong",
    );
    let (_, text) = check(dir);
    assert!(
        !text
            .lines()
            .any(|l| l.contains("retired by") && l.contains("tiny/basic::foreign")),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|l| l.contains("retired by") && l.contains("tiny/basic::ours")),
        "{text}"
    );
}

// D4-2: a test deleted and added again in a weaker form is still `tests-changed`.
#[test]
fn deleted_and_readded_tests_stay_protected() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "phoenix", "assert_eq!(tiny::add(2, 2), 4);");
    commit(dir, "ABC-1 step 1 RED: a test");
    commit(dir, "ABC-1 step 1 GREEN: code");
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn phoenix() {\n    assert_eq!(tiny::add(2, 2), 4);\n}\n",
        "",
    );
    commit(dir, "ABC-1: remove it");
    add_test(dir, "basic", "phoenix", "assert!(true);");
    commit(dir, "ABC-1: bring it back weaker");
    let (_, text) = check(dir);
    assert_eq!(outcome(&text, "step 1"), "tests-changed", "{text}");
}

// D4-7: the paths a RED may change, and at most 20 named code paths.
#[test]
fn red_paths_allowed_and_capped() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "allowed", "assert!(true);");
    write(dir, "README.md", "Read me.\n");
    write(dir, ".stapel/notes.txt", "notes\n");
    write(dir, "docs/plan.txt", "plan\n");
    write(dir, "crates/tiny/tests/golden/new.txt", "golden\n");
    edit(
        dir,
        "crates/tiny/Cargo.toml",
        "edition = \"2021\"\n",
        "edition = \"2021\"\n\n[target.'cfg(unix)'.dev-dependencies]\n",
    );
    commit(dir, "ABC-1 step 1 RED: only allowed paths");
    commit(dir, "ABC-1 step 1 GREEN: code");
    add_test(dir, "basic", "many", "assert!(true);");
    for n in 0..25 {
        write(dir, &format!("crates/tiny/src/m{n:02}.rs"), "\n");
    }
    commit(dir, "ABC-1 step 2 RED: many code paths");
    commit(dir, "ABC-1 step 2 GREEN: code");
    let (_, text) = check(dir);
    assert_ne!(outcome(&text, "step 1"), "red-changes-code", "{text}");
    assert_eq!(outcome(&text, "step 2"), "red-changes-code", "{text}");
    assert!(text.contains("crates/tiny/src/m19.rs and 5 more"), "{text}");
    assert!(!text.contains("m20.rs"), "{text}");
}

// ---- STP-4 AC-3 and AC-4: runs in a worktree ----

/// Sets `[check] timeout_secs` and commits it.
fn set_timeout(dir: &Path, secs: u32) {
    let text: String = read(dir, ".stapel/stapel.toml")
        .lines()
        .map(|l| {
            if l.starts_with("timeout_secs = ") {
                format!("timeout_secs = {secs}\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    write(dir, ".stapel/stapel.toml", &text);
    commit(dir, "ABC-1: a shorter time limit");
}

/// A library function `triple` that is wrong at first, committed before the steps.
fn with_wrong_triple(dir: &Path) {
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{LIB}\npub fn triple(x: u32) -> u32 {{\n    x * 2\n}}\n"),
    );
    commit(dir, "ABC-1: a library function to fix");
}

fn fix_triple(dir: &Path) {
    edit(dir, "crates/tiny/src/lib.rs", "x * 2", "x * 3");
}

#[test]
fn outcome_pass_with_assert_and_compile_reds() {
    let repo = cargo_repo();
    let dir = repo.path();
    with_wrong_triple(dir);
    add_test(dir, "basic", "triples", "assert_eq!(tiny::triple(2), 6);");
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    add_test(dir, "basic", "halves", "assert_eq!(tiny::half(8), 4);");
    commit(dir, "ABC-1 step 2 RED: half is missing");
    let lib = read(dir, "crates/tiny/src/lib.rs");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{lib}\npub fn half(x: u32) -> u32 {{\n    x / 2\n}}\n"),
    );
    commit(dir, "ABC-1 step 2 GREEN: half");
    let (code, text) = check_with(dir, Cargo::Real);
    assert_eq!(code, 0, "{text}");
    assert_eq!(outcome(&text, "step 1"), "pass", "{text}");
    assert_eq!(outcome(&text, "step 2"), "pass", "{text}");
    assert!(
        text.lines()
            .any(|l| l.starts_with("step 1: pass") && l.contains("1 assert")),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|l| l.starts_with("step 2: pass") && l.contains("1 compile")),
        "{text}"
    );
    assert!(text.lines().any(|l| l.starts_with("suite: pass")), "{text}");
    assert!(text.lines().any(|l| l == "result: pass"), "{text}");
}

#[test]
fn outcome_no_red() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(
        dir,
        "basic",
        "already_true",
        "assert_eq!(tiny::add(1, 1), 2);",
    );
    commit(dir, "ABC-1 step 1 RED: a test that passes from the start");
    commit(dir, "ABC-1 step 1 GREEN: nothing to do");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 1"), "no-red", "{text}");
    assert!(text.contains("tiny/basic::already_true"), "{text}");
}

#[test]
fn outcome_not_green() {
    let repo = cargo_repo();
    let dir = repo.path();
    with_wrong_triple(dir);
    add_test(dir, "basic", "triples", "assert_eq!(tiny::triple(2), 6);");
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    edit(dir, "crates/tiny/src/lib.rs", "x * 2", "x * 4");
    commit(dir, "ABC-1 step 1 GREEN: still wrong");
    edit(dir, "crates/tiny/src/lib.rs", "x * 4", "x * 3");
    commit(dir, "ABC-1: fixed later");
    add_test(dir, "basic", "halves", "assert_eq!(tiny::half(8), 4);");
    commit(dir, "ABC-1 step 2 RED: half is missing");
    write(dir, "crates/tiny/src/lib.rs", "this does not compile\n");
    commit(dir, "ABC-1 step 2 GREEN: a broken library");
    let lib = format!(
        "{LIB}\npub fn triple(x: u32) -> u32 {{\n    x * 3\n}}\n\npub fn half(x: u32) -> u32 {{\n    x / 2\n}}\n"
    );
    write(dir, "crates/tiny/src/lib.rs", &lib);
    commit(dir, "ABC-1: the library repaired");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 1"), "not-green", "{text}");
    assert_eq!(outcome(&text, "step 2"), "not-green", "{text}");
}

#[test]
fn outcome_removed_or_ignored_at_head() {
    let repo = cargo_repo();
    let dir = repo.path();
    with_wrong_triple(dir);
    add_test(
        dir,
        "basic",
        "gone_later",
        "assert_eq!(tiny::triple(1), 3);",
    );
    commit(dir, "ABC-1 step 1 RED: a test");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: code");
    add_test(
        dir,
        "basic",
        "ignored_later",
        "assert_eq!(tiny::half(2), 1);",
    );
    commit(dir, "ABC-1 step 2 RED: a test");
    let lib = read(dir, "crates/tiny/src/lib.rs");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{lib}\npub fn half(x: u32) -> u32 {{\n    x / 2\n}}\n"),
    );
    commit(dir, "ABC-1 step 2 GREEN: code");
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn gone_later() {\n    assert_eq!(tiny::triple(1), 3);\n}\n",
        "",
    );
    commit(dir, "ABC-1: delete a test without a spec change");
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn ignored_later()",
        "#[test]\n#[ignore]\nfn ignored_later()",
    );
    add_test(dir, "basic", "third", "assert_eq!(tiny::quarter(8), 2);");
    commit(
        dir,
        "ABC-1 step 3 RED: ignores the step 2 test and adds one",
    );
    let lib = read(dir, "crates/tiny/src/lib.rs");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{lib}\npub fn quarter(x: u32) -> u32 {{\n    x / 4\n}}\n"),
    );
    commit(dir, "ABC-1 step 3 GREEN: code");
    let (code, text) = check_with(dir, Cargo::Real);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 1"), "removed", "{text}");
    assert_eq!(outcome(&text, "step 2"), "removed", "{text}");
}

#[test]
fn outcome_unverified_on_timeout_and_stale_lock() {
    let repo = cargo_repo();
    let dir = repo.path();
    set_timeout(dir, 10);
    // The test starts a child that would outlive it; the whole process group is killed.
    add_test(
        dir,
        "slow",
        "hangs",
        "std::process::Command::new(\"sleep\").arg(\"301\").spawn().unwrap();\n    std::thread::sleep(std::time::Duration::from_secs(120));",
    );
    commit(dir, "ABC-1 step 1 RED: a test that hangs");
    commit(dir, "ABC-1 step 1 GREEN: code");
    edit(
        dir,
        "crates/tiny/Cargo.toml",
        "version = \"0.1.0\"",
        "version = \"0.2.0\"",
    );
    commit(dir, "ABC-1: a version bump without the lock file");
    add_test(
        dir,
        "basic",
        "after_bump",
        "assert_eq!(tiny::add(1, 1), 3);",
    );
    commit(dir, "ABC-1 step 2 RED: a test");
    commit(dir, "ABC-1 step 2 GREEN: code");
    let started = std::time::Instant::now();
    let (code, text) = check_with(dir, Cargo::Real);
    assert_eq!(code, 1, "{text}");
    assert!(
        started.elapsed() < std::time::Duration::from_secs(110),
        "{text}"
    );
    assert_eq!(outcome(&text, "step 1"), "unverified", "{text}");
    assert!(
        text.lines()
            .any(|l| l.starts_with("step 1: unverified") && l.contains("time")),
        "{text}"
    );
    assert_eq!(outcome(&text, "step 2"), "unverified", "{text}");
    // The limit of the whole check ran out in step 1: step 2 was not judged.
    assert!(
        text.lines().any(|l| l
            .starts_with("step 2: unverified: the time limit of 10 s for the check ran out")),
        "{text}"
    );
    let left = std::process::Command::new("pgrep")
        .args(["-f", "sleep 301"])
        .output()
        .unwrap();
    assert!(
        left.stdout.is_empty(),
        "a child survived: {}",
        String::from_utf8_lossy(&left.stdout)
    );
    // Without the hanging step the stale lock file is still the reason of step 2.
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(
        dir,
        "basic",
        "before_bump",
        "assert_eq!(tiny::add(1, 1), 3);",
    );
    commit(dir, "ABC-1 step 1 RED: a test");
    commit(dir, "ABC-1 step 1 GREEN: code");
    edit(
        dir,
        "crates/tiny/Cargo.toml",
        "version = \"0.1.0\"",
        "version = \"0.2.0\"",
    );
    commit(dir, "ABC-1: a version bump without the lock file");
    add_test(
        dir,
        "basic",
        "after_bump",
        "assert_eq!(tiny::add(1, 1), 3);",
    );
    commit(dir, "ABC-1 step 2 RED: a test");
    commit(dir, "ABC-1 step 2 GREEN: code");
    let (code, text) = check_with(dir, Cargo::Real);
    assert_eq!(code, 1, "{text}");
    assert!(
        text.lines()
            .any(|l| l.starts_with("step 2: unverified") && l.contains("Cargo.lock")),
        "{text}"
    );
}

#[test]
fn outcome_unverified_on_ignored_or_unmatched_test() {
    let repo = cargo_repo();
    let dir = repo.path();
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        &format!(
            "{}\n#[test]\n#[ignore]\nfn skipped() {{\n    assert!(false);\n}}\n",
            read(dir, "crates/tiny/tests/basic.rs")
        ),
    );
    commit(dir, "ABC-1 step 1 RED: an ignored test");
    commit(dir, "ABC-1 step 1 GREEN: code");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        &format!(
            "{}\n#[test]\n#[cfg(any())]\nfn never_built() {{\n    assert!(false);\n}}\n",
            read(dir, "crates/tiny/tests/basic.rs")
        ),
    );
    commit(dir, "ABC-1 step 2 RED: a test that is not compiled");
    commit(dir, "ABC-1 step 2 GREEN: code");
    let (code, text) = check_with(dir, Cargo::Real);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 1"), "unverified", "{text}");
    assert!(
        text.lines()
            .any(|l| l.starts_with("step 1: unverified") && l.contains("ignored")),
        "{text}"
    );
    assert_eq!(outcome(&text, "step 2"), "unverified", "{text}");
}

#[test]
fn cargo_error_is_not_a_red() {
    let repo = cargo_repo();
    let dir = repo.path();
    write(dir, "crates/tiny/src/lib.rs", "not rust at all\n");
    commit(dir, "ABC-1: the library is broken before the step");
    add_test(dir, "basic", "needs_lib", "assert_eq!(tiny::add(2, 2), 4);");
    commit(
        dir,
        "ABC-1 step 1 RED: fails only because the library does not build",
    );
    write(dir, "crates/tiny/src/lib.rs", LIB);
    commit(dir, "ABC-1 step 1 GREEN: the library builds");
    let (code, text) = check_with(dir, Cargo::Real);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 1"), "unverified", "{text}");
}

#[test]
fn child_output_cannot_fake_a_result() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(
        dir,
        "basic",
        "fake",
        "std::process::Command::new(\"sh\").args([\"-c\", \"echo 'test fake ... ok'\"]).status().unwrap();\n    assert_eq!(tiny::add(1, 1), 2);",
    );
    commit(dir, "ABC-1 step 1 RED: a test that prints a result line");
    commit(dir, "ABC-1 step 1 GREEN: code");
    let (code, text) = check_with(dir, Cargo::Real);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 1"), "unverified", "{text}");
}

#[test]
fn parse_skips_captured_output() {
    let out = "running 1 test\n\
test t ... FAILED\n\
\n\
failures:\n\
\n\
---- t stdout ----\n\
running 1 test\n\
test inner_a ... ok\n\
\n\
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\
\n\
running 1 test\n\
test inner_b ... ok\n\
\n\
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\
\n\
thread 't' panicked at src/lib.rs:1:1:\n\
boom\n\
\n\
failures:\n\
    t\n\
\n\
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let names = vec!["t".to_string()];
    for at_red in [true, false] {
        let parsed = stapel_core::runner::parse_run(out, &names, Some(101), "basic", at_red);
        let want = std::collections::BTreeMap::from([(
            "t".to_string(),
            stapel_core::runner::TestState::Failed,
        )]);
        assert_eq!(parsed, stapel_core::runner::Parsed::Counted(want));
    }
}

#[test]
fn captured_output_holds_a_failures_line() {
    let out = "running 1 test\n\
test t ... FAILED\n\
\n\
failures:\n\
\n\
---- t stdout ----\n\
== step 1 RED: cargo test -p tiny --test basic -- --exact inner\n\
running 1 test\n\
test inner ... FAILED\n\
\n\
failures:\n\
    inner\n\
\n\
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\
\n\
thread 't' panicked at src/lib.rs:1:1:\n\
boom\n\
\n\
failures:\n\
    t\n\
\n\
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let names = vec!["t".to_string()];
    for at_red in [true, false] {
        let parsed = stapel_core::runner::parse_run(out, &names, Some(101), "basic", at_red);
        let want = std::collections::BTreeMap::from([(
            "t".to_string(),
            stapel_core::runner::TestState::Failed,
        )]);
        assert_eq!(parsed, stapel_core::runner::Parsed::Counted(want));
    }
}

#[test]
fn captured_output_and_stderr_do_not_judge() {
    let stdout = "running 1 test\n\
test t ... FAILED\n\
\n\
failures:\n\
\n\
---- t stdout ----\n\
error: the lock file needs to be updated but --locked was passed, because --locked was passed\n\
thread 't' panicked at src/lib.rs:1:1:\n\
boom\n\
\n\
failures:\n\
    t\n\
\n\
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let stderr = "note: run with `RUST_BACKTRACE=1`\n\
failures:\n";
    let names = vec!["t".to_string()];
    for at_red in [true, false] {
        let parsed = stapel_core::runner::parse_run_streams(
            stdout, stderr, &names, Some(101), "basic", at_red,
        );
        let want = std::collections::BTreeMap::from([(
            "t".to_string(),
            stapel_core::runner::TestState::Failed,
        )]);
        assert_eq!(parsed, stapel_core::runner::Parsed::Counted(want));
    }
}

proptest::proptest! {
    #[test]
    fn output_parser_never_panics(out in "\\PC{0,400}", n in 0usize..4, exit in proptest::option::of(-2i32..300)) {
        let names: Vec<String> = (0..n).map(|i| format!("t{i}")).collect();
        let started = std::time::Instant::now();
        let _ = stapel_core::runner::parse_run(&out, &names, exit, "basic", true);
        let _ = stapel_core::runner::parse_run(&out, &names, exit, "basic", false);
        proptest::prop_assert!(started.elapsed() < std::time::Duration::from_secs(1));
    }
}

#[test]
fn runs_in_a_worktree_and_leaves_the_tree_alone() {
    let repo = cargo_repo();
    let dir = repo.path();
    with_wrong_triple(dir);
    add_test(dir, "basic", "triples", "assert_eq!(tiny::triple(2), 6);");
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    // A leftover worktree folder from a killed check.
    let common = dir.join(".git/stapel");
    write(&common, "check-worktree/junk.txt", "left over\n");
    let machine = |p: &str| p.contains("runs.jsonl");
    // A check rewrites only the generated Review block of `ticket.md`; that file's time is left out.
    let view = |dir: &std::path::Path| -> Vec<(String, Vec<u8>, std::time::SystemTime)> {
        common::snapshot(dir)
            .into_iter()
            .filter(|(p, _, _)| !machine(p))
            .map(|(p, bytes, time)| {
                let time = if p.ends_with("ticket.md") {
                    std::time::UNIX_EPOCH
                } else {
                    time
                };
                let bytes = common::without_review_block_of(&p, bytes);
                (p, bytes, time)
            })
            .collect()
    };
    let before = view(dir);
    let (code, text) = check(dir);
    assert_eq!(code, 0, "{text}");
    let after = view(dir);
    assert_eq!(before, after, "the working tree changed");
    assert!(!common.join("check-worktree").exists());
    let worktrees = git(dir, &["worktree", "list"]);
    assert_eq!(worktrees.lines().count(), 1, "{worktrees}");
}

#[test]
fn refuses_a_dirty_tree() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "x", "assert!(false);");
    commit(dir, "ABC-1 step 1 RED: x");
    commit(dir, "ABC-1 step 1 GREEN: x");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{LIB}\n// uncommitted\n"),
    );
    let (code, text) = check(dir);
    assert_eq!(code, 2, "{text}");
    assert!(text.contains("crates/tiny/src/lib.rs"), "{text}");
    git(dir, &["checkout", "--", "crates/tiny/src/lib.rs"]);
    write(dir, "crates/tiny/tests/new_file.rs", "\n");
    let (code, text) = check(dir);
    assert_eq!(code, 2, "{text}");
    std::fs::remove_file(dir.join("crates/tiny/tests/new_file.rs")).unwrap();
    // A machine file does not make the tree dirty.
    let state = dir.join(".stapel/tickets/ABC-1/state.json");
    let text_state = std::fs::read_to_string(&state).unwrap();
    std::fs::write(&state, format!("{text_state}\n")).unwrap();
    let (code, text) = check(dir);
    assert_ne!(code, 2, "{text}");
}

#[test]
fn refuses_ticket_without_steps() {
    let repo = cargo_repo();
    let dir = repo.path();
    let (code, text) = check(dir);
    assert_eq!(code, 2, "{text}");
    assert!(text.contains("no step commits"), "{text}");
    stapel(dir).args(["check", "ABC-7"]).assert().code(2);
}

#[test]
fn refuses_without_configuration() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "x", "assert!(false);");
    commit(dir, "ABC-1 step 1 RED: x");
    commit(dir, "ABC-1 step 1 GREEN: x");
    let config = read(dir, ".stapel/stapel.toml");
    let without: String = config
        .lines()
        .filter(|l| {
            !(l.starts_with("[check]") || l.starts_with("runner") || l.starts_with("timeout_secs"))
        })
        .map(|l| format!("{l}\n"))
        .collect();
    write(dir, ".stapel/stapel.toml", &without);
    commit(dir, "ABC-1: no check section");
    let (code, text) = check(dir);
    assert_eq!(code, 2, "{text}");
    assert!(text.contains("check is not configured"), "{text}");
}

#[test]
fn refuses_a_second_check_and_takes_over_a_dead_lock() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "x", "assert_eq!(tiny::add(1, 1), 3);");
    commit(dir, "ABC-1 step 1 RED: x");
    commit(dir, "ABC-1 step 1 GREEN: x");
    let lock_path = dir.join(".git/stapel/check.lock");
    std::fs::create_dir_all(lock_path.parent().unwrap()).unwrap();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(&lock_path)
        .unwrap();
    held.try_lock().unwrap();
    // A second check waits (STP-79 AC-17): it prints the waiting line and does not exit. The guard
    // ends the child at the end of the block, also when an assertion fails; the wait ends after 60 s.
    {
        struct Guard(std::process::Child);
        impl Drop for Guard {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        let mut cmd = std::process::Command::new(assert_cmd::cargo::cargo_bin("stapel"));
        // Not through `check_command`: the child must be a std `Child` with a piped standard error.
        let ticket = "ABC-1";
        cmd.args(["check", ticket])
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env_remove("STAPEL_CHECK_LOCK_HELD")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped());
        let mut guard = Guard(cmd.spawn().unwrap());
        let err = guard.0.stderr.take().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            use std::io::BufRead;
            for line in std::io::BufReader::new(err).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        let end = std::time::Instant::now() + std::time::Duration::from_secs(60);
        let mut seen = String::new();
        loop {
            let left = end.saturating_duration_since(std::time::Instant::now());
            match rx.recv_timeout(left) {
                Ok(line) if line.starts_with("waiting for stapel check: ") => break,
                Ok(line) => seen.push_str(&format!("{line}\n")),
                Err(e) => panic!("no waiting line ({e}):\n{seen}"),
            }
        }
        assert!(guard.0.try_wait().unwrap().is_none(), "{seen}");
    }
    held.unlock().unwrap();
    drop(held);
    std::fs::write(&lock_path, "999999999\n").unwrap();
    let (code, text) = check(dir);
    assert_ne!(code, 2, "{text}");
    assert!(text.contains("999999999"), "{text}");
}

#[test]
fn suite_failure_fails_the_check() {
    let repo = cargo_repo();
    let dir = repo.path();
    // The failing file exists before the ticket: a helper added by a commit of the ticket is
    // unverified (STP-6 AC-3).
    add_test(dir, "other", "unrelated_failure", "assert!(false);");
    commit(dir, "setup: a failing test outside the steps");
    with_wrong_triple(dir);
    add_test(dir, "basic", "triples", "assert_eq!(tiny::triple(2), 6);");
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 1"), "pass", "{text}");
    assert!(text.lines().any(|l| l.starts_with("suite: fail")), "{text}");
    assert!(text.lines().any(|l| l == "result: fail"), "{text}");
    add_test(dir, "third", "added_by_the_ticket", "assert!(true);");
    commit(dir, "ABC-1: a helper file added by the ticket");
    let (_, text) = check(dir);
    assert!(
        text.lines().any(|l| l
            .starts_with("step 1: unverified: build-input-changed: crates/tiny/tests/third.rs")),
        "{text}"
    );
}

#[test]
fn report_matches_golden() {
    let repo = cargo_repo();
    let dir = repo.path();
    with_wrong_triple(dir);
    add_test(dir, "basic", "triples", "assert_eq!(tiny::triple(2), 6);");
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    add_test(
        dir,
        "basic",
        "already_true",
        "assert_eq!(tiny::add(1, 1), 2);",
    );
    commit(dir, "ABC-1 step 2 RED: passes from the start");
    commit(dir, "ABC-1 step 2 GREEN: nothing");
    let out = full_check(dir);
    let text = String::from_utf8(out.stdout).unwrap();
    let golden = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/check_report.txt"),
    )
    .unwrap();
    assert_eq!(
        without_cargo_line(&without_ids(&text)),
        golden,
        "actual:\n{text}"
    );
}

// ---- STP-4 AC-5: run records ----

fn run_records(dir: &Path) -> Vec<serde_json::Value> {
    std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/runs.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["kind"] == "check")
        .collect()
}

#[test]
fn appends_a_run_record() {
    let repo = cargo_repo();
    let dir = repo.path();
    with_wrong_triple(dir);
    add_test(dir, "basic", "triples", "assert_eq!(tiny::triple(2), 6);");
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    let (code, text) = check(dir);
    assert_eq!(code, 0, "{text}");
    let head = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let records = run_records(dir);
    assert_eq!(records.len(), 1, "{records:?}");
    let r = &records[0];
    assert_eq!(r["v"], 1);
    assert!(r["id"].as_str().unwrap().starts_with("c-"), "{r}");
    assert!(r["at"].as_str().unwrap().ends_with('Z'), "{r}");
    assert_eq!(r["ticket"], "ABC-1");
    assert_eq!(r["head"], head.as_str());
    assert!(r["tool"].as_str().unwrap().starts_with("stapel "), "{r}");
    assert_eq!(r["result"], "pass");
    let step = &r["steps"][0];
    assert_eq!(step["label"], "step 1");
    assert_eq!(step["outcome"], "pass");
    assert_eq!(step["tests"], 1);
    assert_eq!(step["red"].as_str().unwrap().len(), 40, "{step}");
    assert_eq!(step["green"].as_str().unwrap().len(), 40, "{step}");
    assert_eq!(r["suite"]["outcome"], "pass");
    assert_eq!(r["suite"]["passed"], 2);
    assert_eq!(r["suite"]["failed"], 0);

    // A second check appends a second record.
    let (code, _) = check(dir);
    assert_eq!(code, 0);
    let records = run_records(dir);
    assert_eq!(records.len(), 2);
    assert_ne!(records[0]["id"], records[1]["id"]);
}

#[test]
fn record_caps_long_lists() {
    let repo = cargo_repo();
    let dir = repo.path();
    // 250 static steps (a RED without a GREEN), one with a 300-byte label.
    for n in 0..250 {
        add_test(dir, "many", &format!("t{n}"), "assert!(false);");
        let label = if n == 0 {
            "x".repeat(300)
        } else {
            format!("step {n}")
        };
        commit(dir, &format!("ABC-1 {label} RED: test {n}"));
    }
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    let r = &run_records(dir)[0];
    assert_eq!(
        r["steps"].as_array().unwrap().len(),
        200,
        "{}",
        r["steps"].as_array().unwrap().len()
    );
    assert_eq!(r["steps_truncated"], true);
    assert!(r["steps"][0]["label"].as_str().unwrap().len() <= 200);
    assert!(r.to_string().len() < 64 * 1024);
}

#[test]
fn record_names_at_most_twenty() {
    let repo = cargo_repo();
    let dir = repo.path();
    for n in 0..25 {
        add_test(
            dir,
            "wide",
            &format!("w{n:02}"),
            "assert_eq!(tiny::add(1, 1), 3);",
        );
    }
    commit(dir, "ABC-1 step 1 RED: 25 tests");
    let wide = read(dir, "crates/tiny/tests/wide.rs");
    write(
        dir,
        "crates/tiny/tests/wide.rs",
        &wide.replace("assert_eq!(tiny::add(1, 1), 3);", "assert!(true);"),
    );
    commit(dir, "ABC-1 step 1 GREEN: weakens them all");
    let (_, text) = check(dir);
    let r = &run_records(dir)[0];
    let step = &r["steps"][0];
    assert_eq!(step["outcome"], "tests-changed", "{text}");
    assert_eq!(step["names"].as_array().unwrap().len(), 20, "{step}");
}

#[test]
fn other_run_lines_are_ignored() {
    let repo = cargo_repo();
    let dir = repo.path();
    with_wrong_triple(dir);
    add_test(dir, "basic", "triples", "assert_eq!(tiny::triple(2), 6);");
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    let path = dir.join(".stapel/tickets/ABC-1/runs.jsonl");
    let before = "{\"v\": 1, \"step\": \"7\", \"result\": \"pass\"}\nnot json\n";
    std::fs::write(&path, before).unwrap();
    let (code, text) = check(dir);
    assert_eq!(code, 0, "{text}");
    let after = std::fs::read_to_string(&path).unwrap();
    assert!(after.starts_with(before), "{after}");
    assert_eq!(run_records(dir).len(), 1);
}

// ---- STP-4 step 5 drift review ----

// D5-2: a grandchild in its own session that keeps the output open does not hang the check.
#[test]
fn detached_grandchild_does_not_hang_the_check() {
    let repo = cargo_repo();
    let dir = repo.path();
    set_timeout(dir, 10);
    add_test(
        dir,
        "basic",
        "detaches",
        "std::process::Command::new(\"sh\").args([\"-c\", \"setsid sleep 302 &\"]).status().unwrap();\n    assert_eq!(tiny::add(1, 1), 3);",
    );
    commit(dir, "ABC-1 step 1 RED: a test that leaves a detached child");
    commit(dir, "ABC-1 step 1 GREEN: code");
    let started = std::time::Instant::now();
    // The check is stopped after 90 s, so a hang fails this test instead of blocking it.
    let out = {
        let _one = CARGO.lock().unwrap_or_else(|e| e.into_inner());
        check_command(dir, Cargo::Real)
            .timeout(std::time::Duration::from_secs(90))
            .output()
    };
    let took = started.elapsed();
    // The detached child is not this check's to kill (Guarantees); the test ends it.
    let _ = std::process::Command::new("pkill")
        .args(["-x", "-f", "sleep 302"])
        .status();
    let out = out.unwrap_or_else(|e| panic!("the check did not finish: {e}"));
    assert!(
        out.status.code().is_some(),
        "the check was stopped after {took:?}"
    );
    assert!(took < std::time::Duration::from_secs(90), "took {took:?}");
}
#[test]
fn refusal_appends_no_record() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "x", "assert!(false);");
    commit(dir, "ABC-1 step 1 RED: x");
    commit(dir, "ABC-1 step 1 GREEN: x");
    write(dir, "crates/tiny/src/lib.rs", "dirty\n");
    let (code, _) = check(dir);
    assert_eq!(code, 2);
    assert!(!dir.join(".stapel/tickets/ABC-1/runs.jsonl").exists());
}

// ---- STP-4 AC-6: status, close and the dialog ----

fn status_check_line(dir: &Path) -> String {
    let out = stapel(dir).args(["status", "ABC-1"]).output().unwrap();
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find(|l| l.starts_with("check: "))
        .unwrap_or("(no check line)")
        .to_string()
}

/// A repository whose ticket has one passing step.
fn passing_repo() -> TempDir {
    let repo = cargo_repo();
    add_step_one(repo.path());
    repo
}

/// Step 1 of a passing ticket: a RED and its GREEN.
fn add_step_one(dir: &Path) {
    with_wrong_triple(dir);
    add_test(dir, "basic", "triples", "assert_eq!(tiny::triple(2), 6);");
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
}

fn short_head(dir: &Path) -> String {
    git(dir, &["rev-parse", "--short=7", "HEAD"])
        .trim()
        .to_string()
}

#[test]
fn status_shows_the_check_line() {
    let repo = passing_repo();
    let dir = repo.path();
    assert_eq!(status_check_line(dir), "check: none");
    let (code, text) = check(dir);
    assert_eq!(code, 0, "{text}");
    assert_eq!(
        status_check_line(dir),
        format!("check: pass at {}", short_head(dir))
    );

    add_test(dir, "basic", "breaks", "assert_eq!(tiny::add(1, 1), 3);");
    commit(dir, "ABC-1: a failing test outside the steps");
    let line = status_check_line(dir);
    assert!(
        line.starts_with("check: stale") && line.contains("crates/tiny/tests/basic.rs"),
        "{line}"
    );
    let (code, _) = check(dir);
    assert_eq!(code, 1);
    assert_eq!(
        status_check_line(dir),
        format!("check: fail at {}", short_head(dir))
    );

    let config = read(dir, ".stapel/stapel.toml");
    let without: String = config
        .lines()
        .filter(|l| {
            !(l.starts_with("[check]") || l.starts_with("runner") || l.starts_with("timeout_secs"))
        })
        .map(|l| format!("{l}\n"))
        .collect();
    write(dir, ".stapel/stapel.toml", &without);
    assert_eq!(status_check_line(dir), "check: not configured");
}

#[test]
fn machine_files_keep_a_check_current() {
    let repo = passing_repo();
    let dir = repo.path();
    let (code, text) = check(dir);
    assert_eq!(code, 0, "{text}");
    let pass = format!("check: pass at {}", short_head(dir));
    commit(dir, "ABC-1: the check record");
    let state = dir.join(".stapel/tickets/ABC-1/state.json");
    let text_state = std::fs::read_to_string(&state).unwrap();
    std::fs::write(&state, format!("{text_state}\n")).unwrap();
    write(dir, ".stapel/tickets/ABC-1/tokens.jsonl", "{\"v\":1}\n");
    assert_eq!(status_check_line(dir), pass);
    // A file of this ticket's folder keeps the check too (STP-35 AC-17); one of another ticket's
    // folder does not.
    write(
        dir,
        ".stapel/tickets/ABC-1/notes.txt",
        "not a machine file\n",
    );
    assert_eq!(status_check_line(dir), pass);
    write(
        dir,
        ".stapel/tickets/ABC-2/notes.txt",
        "not a machine file\n",
    );
    assert!(
        status_check_line(dir).starts_with("check: stale"),
        "{}",
        status_check_line(dir)
    );
}

#[test]
fn unknown_head_is_stale() {
    let repo = passing_repo();
    let dir = repo.path();
    let record = format!(
        "{{\"v\":1,\"kind\":\"check\",\"id\":\"c-000000000000\",\"at\":\"2026-01-01T00:00:00Z\",\"ticket\":\"ABC-1\",\"head\":\"{}\",\"result\":\"pass\",\"steps\":[]}}\n",
        "0".repeat(40)
    );
    write(dir, ".stapel/tickets/ABC-1/runs.jsonl", &record);
    let line = status_check_line(dir);
    assert!(
        line.starts_with("check: stale") && line.contains("unknown commit"),
        "{line}"
    );
}

#[test]
fn close_needs_a_current_passing_check() {
    let repo = passing_repo();
    let dir = repo.path();
    common::confirm_these(dir, "ABC-1", &["description", "spec", "design", "proof", "plan"]);
    stapel(dir)
        .args(["close", "ABC-1", "--reason", "done"])
        .assert()
        .code(1)
        .stderr(contains("stapel check"))
        .stderr(contains("check: none"));
    let (code, text) = check(dir);
    assert_eq!(code, 0, "{text}");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{}\n// later\n", read(dir, "crates/tiny/src/lib.rs")),
    );
    stapel(dir)
        .args(["close", "ABC-1", "--reason", "done"])
        .assert()
        .code(1)
        .stderr(contains("check: stale"));
    git(dir, &["checkout", "--", "crates/tiny/src/lib.rs"]);
    stapel(dir)
        .args(["close", "ABC-1", "--reason", "done"])
        .assert()
        .success()
        .stdout(contains("closed: ABC-1"));
}

#[test]
fn close_dialog_shows_the_check() {
    let repo = passing_repo();
    let dir = repo.path();
    common::confirm_these(dir, "ABC-1", &["description", "spec", "design", "proof", "plan"]);
    let (code, text) = check(dir);
    assert_eq!(code, 0, "{text}");
    let (reason, _) = common::ask(dir, "stapel close ABC-1 --reason done");
    assert!(
        reason.contains(&format!("check: pass at {}", short_head(dir))),
        "{reason}"
    );

    let plain = common::stapel_repo();
    let pdir = plain.path();
    stapel(pdir).args(["new", "Plain"]).assert().success();
    common::confirm_sections(pdir, "ABC-1");
    let (reason, _) = common::ask(pdir, "stapel close ABC-1 --reason done");
    assert!(reason.contains("check: not configured"), "{reason}");
}

// ---- STP-4 step 6 drift review ----

// D6-1, D6-2: many steps with long reasons still give one record within the journal's line limit.
#[test]
fn record_fits_the_journal_line() {
    let repo = cargo_repo();
    let dir = repo.path();
    for n in 0..70 {
        add_test(dir, "fit", &format!("f{n}"), "assert!(false);");
        for k in 0..20 {
            write(
                dir,
                &format!(
                    "crates/tiny/src/a_rather_long_module_name_for_step_{n:03}_and_path_{k:02}.rs"
                ),
                "\n",
            );
        }
        commit(dir, &format!("ABC-1 step {n} RED: test and code"));
        commit(dir, &format!("ABC-1 step {n} GREEN: code"));
    }
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    let records = run_records(dir);
    assert_eq!(
        records.len(),
        1,
        "no record: {}",
        text.lines().last().unwrap_or("")
    );
    let r = &records[0];
    assert!(r.to_string().len() < 64 * 1024);
    assert_eq!(
        r["steps_truncated"],
        true,
        "{}",
        r["steps"].as_array().unwrap().len()
    );
}

// ---- STP-4 step 7 drift review ----

// D7-3: a record counts only with a full commit id; a ref name such as `HEAD` is not one.
#[test]
fn a_record_needs_a_full_commit_id() {
    let repo = passing_repo();
    let dir = repo.path();
    write(
        dir,
        ".stapel/tickets/ABC-1/runs.jsonl",
        "{\"v\":1,\"kind\":\"check\",\"id\":\"c-000000000000\",\"at\":\"2026-01-01T00:00:00Z\",\"ticket\":\"ABC-1\",\"head\":\"HEAD\",\"result\":\"pass\",\"steps\":[]}\n",
    );
    let line = status_check_line(dir);
    assert!(!line.starts_with("check: pass"), "{line}");
}

// D7-2: a current but failing check does not let a ticket close.
#[test]
fn close_refuses_a_failing_check() {
    let repo = passing_repo();
    let dir = repo.path();
    common::confirm_these(dir, "ABC-1", &["description", "spec", "design", "proof", "plan"]);
    add_test(dir, "other", "fails", "assert!(false);");
    commit(dir, "ABC-1: a failing test outside the steps");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    stapel(dir)
        .args(["close", "ABC-1", "--reason", "done"])
        .assert()
        .code(1)
        .stderr(contains("check: fail at"));
}

// ---- STP-4 code review round 1 ----

// F-1: a squashed or amended history with the same tree is stale.
#[test]
fn rewritten_history_is_stale() {
    let repo = passing_repo();
    let dir = repo.path();
    let (code, text) = check(dir);
    assert_eq!(code, 0, "{text}");
    commit(dir, "ABC-1: a commit to squash");
    git(dir, &["reset", "-q", "--soft", "HEAD~3"]);
    commit(dir, "ABC-1: everything squashed");
    let line = status_check_line(dir);
    assert!(line.starts_with("check: stale"), "{line}");
}

// F-2: a committed rename into a machine file still names the code it removed.
#[test]
fn a_rename_after_the_check_is_stale() {
    let repo = passing_repo();
    let dir = repo.path();
    let (code, text) = check(dir);
    assert_eq!(code, 0, "{text}");
    git(
        dir,
        &[
            "mv",
            "crates/tiny/src/lib.rs",
            ".stapel/tickets/ABC-1/tokens.jsonl",
        ],
    );
    commit(dir, "ABC-1: code moved into a machine file");
    let line = status_check_line(dir);
    assert!(
        line.starts_with("check: stale") && line.contains("crates/tiny/src/lib.rs"),
        "{line}"
    );
}

// E-3: a golden file the RED only reads is protected too.
#[test]
fn untouched_golden_files_are_protected() {
    let repo = cargo_repo();
    let dir = repo.path();
    write(dir, "crates/tiny/tests/golden/out.txt", "four\n");
    commit(dir, "ABC-1: a golden file before the steps");
    add_test(
        dir,
        "golden",
        "renders",
        "assert_eq!(tiny::render(), include_str!(\"golden/out.txt\"));",
    );
    commit(dir, "ABC-1 step 1 RED: compare with the golden file");
    let lib = read(dir, "crates/tiny/src/lib.rs");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{lib}\npub fn render() -> &'static str {{\n    \"five\\n\"\n}}\n"),
    );
    write(dir, "crates/tiny/tests/golden/out.txt", "five\n");
    commit(
        dir,
        "ABC-1 step 1 GREEN: code, and the golden file follows it",
    );
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 1"), "tests-changed", "{text}");
}

// E-9: bytes inside a commit body cannot add a step commit.
#[test]
fn commit_bodies_cannot_inject_steps() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "real", "assert!(true);");
    commit(dir, "ABC-1 step 1 RED: real");
    let head = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    commit(
        dir,
        &format!("ABC-1: notes\n\nbody\x1e{head}\x1fABC-1 step 9 RED: injected\x1fbody"),
    );
    let text = list(dir);
    assert!(!text.contains("step 9"), "{text}");
}

// F-5: a test that passes at RED in either run is no RED.
#[test]
fn a_single_pass_at_red_is_no_red() {
    let repo = cargo_repo();
    let dir = repo.path();
    let counter = dir.join("runs-of-the-flaky-test");
    let body = format!(
        "let first = !std::path::Path::new({0:?}).exists();\n    std::fs::write({0:?}, \"x\").unwrap();\n    assert!(first);",
        counter.display().to_string()
    );
    add_test(dir, "basic", "flaky", &body);
    commit(dir, "ABC-1 step 1 RED: passes once, then fails");
    commit(dir, "ABC-1 step 1 GREEN: code");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 1"), "no-red", "{text}");
}

// E-6: a later RED that rewrites an earlier step's golden file is named in the report.
#[test]
fn superseded_golden_files_are_shown() {
    let repo = cargo_repo();
    let dir = repo.path();
    write(dir, "crates/tiny/tests/golden/out.txt", "one\n");
    add_test(
        dir,
        "golden",
        "first",
        "assert_eq!(include_str!(\"golden/out.txt\"), tiny::out());",
    );
    commit(dir, "ABC-1 step 1 RED: a golden file");
    let lib = read(dir, "crates/tiny/src/lib.rs");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{lib}\npub fn out() -> &'static str {{\n    \"one\\n\"\n}}\n"),
    );
    commit(dir, "ABC-1 step 1 GREEN: code");
    write(dir, "crates/tiny/tests/golden/out.txt", "two\n");
    add_test(
        dir,
        "basic",
        "second",
        "assert_eq!(tiny::out(), \"two\\n\");",
    );
    commit(dir, "ABC-1 step 2 RED: the golden file changes");
    edit(dir, "crates/tiny/src/lib.rs", "\"one\\n\"", "\"two\\n\"");
    commit(dir, "ABC-1 step 2 GREEN: code");
    let (_, text) = check(dir);
    assert!(
        text.lines()
            .any(|l| l.trim() == "superseded by step 2: crates/tiny/tests/golden/out.txt"),
        "{text}"
    );
}

// E-11: a check does not prune other worktrees, even when their folders are missing.
#[test]
fn other_worktrees_survive_a_check() {
    let repo = passing_repo();
    let dir = repo.path();
    let away = tempfile::tempdir().unwrap();
    let other = away.path().join("other");
    git(
        dir,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &other.display().to_string(),
            "HEAD",
        ],
    );
    std::fs::remove_dir_all(&other).unwrap();
    let (code, text) = check(dir);
    assert_eq!(code, 0, "{text}");
    let list = git(dir, &["worktree", "list"]);
    assert!(list.contains("other"), "{list}");
}

// E-12: a SHA-256 repository gets a current check.
#[test]
fn sha256_repositories_work() {
    let dir = tempfile::tempdir().unwrap();
    let init = std::process::Command::new("git")
        .args(["init", "-q", "--object-format=sha256"])
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert!(init.success());
    common::git_config(dir.path(), "user.name", "test-user");
    let repo = fill_cargo_repo(dir);
    let dir = repo.path();
    with_wrong_triple(dir);
    add_test(dir, "basic", "triples", "assert_eq!(tiny::triple(2), 6);");
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    let (code, text) = check(dir);
    assert_eq!(code, 0, "{text}");
    assert!(
        status_check_line(dir).starts_with("check: pass at"),
        "{}",
        status_check_line(dir)
    );
}

// E-14: a shallow clone is refused.
#[test]
fn shallow_clones_are_refused() {
    let repo = passing_repo();
    let dir = repo.path();
    let away = tempfile::tempdir().unwrap();
    let clone = away.path().join("clone");
    git(
        away.path(),
        &[
            "clone",
            "-q",
            "--depth",
            "1",
            &format!("file://{}", dir.display()),
            "clone",
        ],
    );
    common::git_config(&clone, "user.name", "test-user");
    let (code, text) = check(&clone);
    assert_eq!(code, 2, "{text}");
    assert!(text.contains("shallow"), "{text}");
}
// E-8: paths are given to git literally, so glob characters in a file name do not hide a change.
#[test]
fn glob_characters_in_paths_are_literal() {
    let repo = cargo_repo();
    let dir = repo.path();
    write(dir, "crates/tiny/tests/golden/out[1].txt", "expected\n");
    add_test(
        dir,
        "golden",
        "reads",
        "assert_eq!(include_str!(\"golden/out[1].txt\"), tiny::shown());",
    );
    commit(dir, "ABC-1 step 1 RED: a golden file with brackets");
    let lib = read(dir, "crates/tiny/src/lib.rs");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{lib}\npub fn shown() -> &'static str {{\n    \"other\\n\"\n}}\n"),
    );
    write(dir, "crates/tiny/tests/golden/out[1].txt", "other\n");
    commit(
        dir,
        "ABC-1 step 1 GREEN: code, and the golden file follows it",
    );
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 1"), "tests-changed", "{text}");
}

// ---- STP-6 AC-8 to AC-11: the environment and the cargo program ----

/// The report with its `cargo: <path> (<version>)` line (STP-6 AC-9) replaced by a fixed one.
fn without_cargo_line(text: &str) -> String {
    text.lines()
        .map(|l| {
            if l.starts_with("cargo: ") {
                "cargo: <cargo>\n".to_string()
            } else if l.starts_with("log: ") {
                "log: <log>\n".to_string()
            } else if l.starts_with("copy: ") {
                "copy: <n> s\n".to_string()
            } else if l.starts_with("clean: ") {
                "clean: <n> s\n".to_string()
            } else if l.starts_with("cargo slot: waited ") {
                "cargo slot: waited <n> s\n".to_string()
            } else if l.starts_with("suite build: ") {
                "suite build: <n> s\n".to_string()
            } else if l.starts_with("suite: ") && l.contains("; run ") {
                let (head, end) = l.split_once("; run ").unwrap();
                let (secs, rest) = end.split_once(" s, ").unwrap_or((end, ""));
                assert!(
                    !secs.is_empty() && secs.chars().all(|c| c.is_ascii_digit()),
                    "{l}"
                );
                format!("{head}; run <n> s, {rest}\n")
            } else if l.starts_with("  times: ") {
                let words: Vec<String> = l
                    .split(' ')
                    .map(|w| {
                        if w.chars().all(|c| c.is_ascii_digit()) && !w.is_empty() {
                            "<n>".to_string()
                        } else {
                            w.to_string()
                        }
                    })
                    .collect();
                format!("{}\n", words.join(" "))
            } else {
                format!("{l}\n")
            }
        })
        .collect()
}

/// An executable shell script `name` in `dir`.
fn script(dir: &Path, name: &str, body: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_string_lossy().into_owned()
}

/// The first `cargo` in an absolute entry of this test's `PATH`.
fn real_cargo() -> String {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .filter(|p| p.is_absolute())
        .map(|p| p.join("cargo"))
        .find(|p| p.is_file())
        .unwrap()
        .to_string_lossy()
        .into_owned()
}

/// Sets `[check] cargo` and commits the change.
fn set_cargo_key(dir: &Path, cargo: &str) {
    let text = read(dir, ".stapel/stapel.toml");
    let text: String = text
        .lines()
        .filter(|l| !l.starts_with("cargo = "))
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

fn cargo_line(text: &str) -> String {
    text.lines()
        .find(|l| l.starts_with("cargo: "))
        .unwrap_or("(no cargo line)")
        .to_string()
}

#[test]
fn cargo_runs_with_the_allow_list_only() {
    let repo = passing_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let dumps = scripts.path().join("dumps");
    std::fs::create_dir(&dumps).unwrap();
    let fake = script(
        scripts.path(),
        "cargo",
        &format!(
            "env > {}/env.$$\nexec {} \"$@\"",
            dumps.display(),
            real_cargo()
        ),
    );
    set_cargo_key(dir, &fake);
    let out = {
        let _one = CARGO.lock().unwrap_or_else(|e| e.into_inner());
        check_command(dir, Cargo::Real)
            .env("RUSTC_WRAPPER", "/nonexistent")
            .env("RUSTFLAGS", "--cfg=fake")
            .env("RUSTC", "/nonexistent")
            .env("CARGO_ALIAS_TEST", "x")
            .env("STAPEL_TEST_SECRET", "1")
            .output()
            .unwrap()
    };
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert_eq!(outcome(&text, "step 1"), "pass", "{text}");
    let allowed = [
        "HOME",
        "USER",
        "PATH",
        "LANG",
        "TMPDIR",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "RUSTUP_TOOLCHAIN",
        "CARGO_BUILD_JOBS",
        "CARGO_TARGET_DIR",
        "CARGO_TERM_COLOR",
        "STAPEL_CARGO_LOCK_HELD",
        "STAPEL_CHECK_LOCK_HELD",
        // set by the shell itself
        "PWD",
        "OLDPWD",
        "SHLVL",
        "_",
    ];
    let mut seen = 0;
    for entry in std::fs::read_dir(&dumps).unwrap() {
        let dump = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        seen += 1;
        let names: Vec<&str> = dump
            .lines()
            .filter_map(|l| l.split_once('=').map(|(k, _)| k))
            .collect();
        for n in &names {
            assert!(allowed.contains(n), "{n} reached cargo: {dump}");
        }
        for must in [
            "PATH",
            "CARGO_TARGET_DIR",
            "CARGO_TERM_COLOR",
            "STAPEL_CARGO_LOCK_HELD",
            "STAPEL_CHECK_LOCK_HELD",
        ] {
            assert!(names.contains(&must), "{must} is missing: {dump}");
        }
        assert!(
            dump.lines().any(|l| l == "CARGO_BUILD_JOBS=2"),
            "CARGO_BUILD_JOBS did not reach cargo: {dump}"
        );
    }
    assert!(seen >= 3, "cargo ran {seen} times");
}

#[test]
fn cargo_runs_see_every_allowed_variable_and_one_cargo() {
    let repo = passing_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let dumps = scripts.path().join("dumps");
    std::fs::create_dir(&dumps).unwrap();
    // The program that a `PATH` search would find after the real cargo; it must never run.
    let late = scripts.path().join("late");
    std::fs::create_dir(&late).unwrap();
    script(
        &late,
        "cargo",
        &format!("echo wrong > {}/late.$$\nexit 1", dumps.display()),
    );
    let fake = script(
        scripts.path(),
        "cargo",
        &format!(
            "env > {d}/env.$$\nprintf '%s\\n' \"$*\" > {d}/argv.$$\nexec {r} \"$@\"",
            d = dumps.display(),
            r = real_cargo()
        ),
    );
    set_cargo_key(dir, &fake);
    // Every allow-listed name is set in the caller; the toolchain names keep the values of this
    // process so that the real cargo still works, the others get known values.
    let mut sent: Vec<(&str, String)> = Vec::new();
    for name in ["HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN"] {
        if let Some(v) = std::env::var_os(name) {
            sent.push((name, v.to_string_lossy().into_owned()));
        }
    }
    if !sent.iter().any(|(n, _)| *n == "HOME") {
        sent.push(("HOME", scripts.path().to_string_lossy().into_owned()));
    }
    let path = format!("{}:{}", std::env::var("PATH").unwrap(), late.display());
    sent.push(("PATH", path));
    sent.push(("USER", "stapel-test-user".into()));
    sent.push(("LANG", "C".into()));
    sent.push(("TMPDIR", scripts.path().to_string_lossy().into_owned()));
    sent.push(("CARGO_BUILD_JOBS", "2".into()));
    let out = {
        let _one = CARGO.lock().unwrap_or_else(|e| e.into_inner());
        let mut cmd = check_command(dir, Cargo::Real);
        cmd.env("RUSTC_WRAPPER", "/nonexistent")
            .env("RUSTFLAGS", "--cfg=fake")
            .env("RUSTC", "/nonexistent")
            .env("CARGO_ALIAS_TEST", "x")
            .env("STAPEL_TEST_SECRET", "1");
        for (n, v) in &sent {
            cmd.env(n, v);
        }
        cmd.output().unwrap()
    };
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert_eq!(outcome(&text, "step 1"), "pass", "{text}");
    // set by the shell itself
    let shell = ["PWD", "OLDPWD", "SHLVL", "_"];
    let mut expected: Vec<&str> = sent.iter().map(|(n, _)| *n).collect();
    expected.extend([
        "CARGO_TARGET_DIR",
        "CARGO_TERM_COLOR",
        "STAPEL_CARGO_LOCK_HELD",
        "STAPEL_CHECK_LOCK_HELD",
    ]);
    expected.sort_unstable();
    let mut seen = 0;
    let mut versions = 0;
    let mut tests = 0;
    for entry in std::fs::read_dir(&dumps).unwrap() {
        let path = entry.unwrap().path();
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let body = std::fs::read_to_string(&path).unwrap();
        assert!(!file.starts_with("late."), "a PATH cargo ran: {body}");
        if file.starts_with("argv.") {
            if body.trim() == "--version" {
                versions += 1;
            } else if body.starts_with("test ") {
                tests += 1;
            } else {
                panic!("an unexpected cargo run: {body}");
            }
            continue;
        }
        seen += 1;
        let mut names: Vec<&str> = body
            .lines()
            .filter_map(|l| l.split_once('=').map(|(k, _)| k))
            .filter(|n| !shell.contains(n))
            .collect();
        names.sort_unstable();
        assert_eq!(names, expected, "the environment of a run: {body}");
        for (n, v) in &sent {
            assert!(
                body.lines().any(|l| l == format!("{n}={v}")),
                "{n} did not arrive with {v}: {body}"
            );
        }
    }
    assert!(seen >= 3, "cargo ran {seen} times");
    // Every run, the `--version` run included, went through the configured program: one version
    // run, and one test run for each of the RED, GREEN and HEAD commits.
    assert_eq!(versions, 1, "version runs");
    assert_eq!(tests, seen - 1, "test runs of {seen} runs");
}

// ---- STP-35 AC-1: the fake cargo ----

/// A ticket of three steps, a passing one, one with no RED and one that is not green. Each test
/// has a `// fake: needs` marker for the fake cargo; the real cargo reads the code.
fn fake_fixture(dir: &Path) {
    let lib = format!(
        "{LIB}\npub fn triple(x: u32) -> u32 {{\n    x + x\n}}\n\npub fn quad(x: u32) -> u32 {{\n    x * 3\n}}\n"
    );
    write(dir, "crates/tiny/src/lib.rs", &lib);
    commit(dir, "ABC-1: library functions to fix");
    add_test(
        dir,
        "basic",
        "triples",
        "// fake: needs x + x + x\n    assert_eq!(tiny::triple(2), 6);",
    );
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    edit(dir, "crates/tiny/src/lib.rs", "x + x", "x + x + x");
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    add_test(
        dir,
        "basic",
        "already_true",
        "assert_eq!(tiny::add(1, 1), 2);",
    );
    commit(dir, "ABC-1 step 2 RED: passes from the start");
    commit(dir, "ABC-1 step 2 GREEN: nothing");
    add_test(
        dir,
        "basic",
        "quads",
        "// fake: needs x * 4\n    assert_eq!(tiny::quad(2), 8);",
    );
    commit(dir, "ABC-1 step 3 RED: quad is wrong");
    edit(dir, "crates/tiny/src/lib.rs", "x * 3", "x * 5");
    commit(dir, "ABC-1 step 3 GREEN: still wrong");
}

#[test]
fn fake_cargo_matches_real_cargo() {
    let real = cargo_repo();
    fake_fixture(real.path());
    let (real_code, real_text) = check_with(real.path(), Cargo::Real);

    let scripts = tempfile::tempdir().unwrap();
    let fake_repo = cargo_repo();
    set_cargo_key(fake_repo.path(), &common::fake_cargo(scripts.path()));
    fake_fixture(fake_repo.path());
    let (fake_code, fake_text) = check(fake_repo.path());

    // The fixture is not vacuous: every case shows in the real report.
    assert_eq!(outcome(&real_text, "step 1"), "pass", "{real_text}");
    assert_eq!(outcome(&real_text, "step 2"), "no-red", "{real_text}");
    assert_eq!(outcome(&real_text, "step 3"), "not-green", "{real_text}");
    assert_eq!(real_code, 1, "{real_text}");

    assert_eq!(fake_code, real_code, "{fake_text}");
    assert!(
        cargo_line(&fake_text).ends_with("(cargo 0.0.0 (fake))"),
        "{fake_text}"
    );
    assert_eq!(
        without_cargo_line(&without_ids(&fake_text)),
        without_cargo_line(&without_ids(&real_text)),
        "fake:\n{fake_text}\nreal:\n{real_text}"
    );
}

#[test]
fn cargo_path_and_version_are_reported() {
    let repo = passing_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let real = fake_cargo_program();
    let versioned = |print: &str| {
        script(
            scripts.path(),
            "cargo",
            &format!("if [ \"$1\" = --version ]; then {print}; exit 0; fi\nexec {real} \"$@\""),
        )
    };
    let reported = |dir: &Path| {
        let (code, text) = check(dir);
        assert_eq!(code, 0, "{text}");
        let records = run_records(dir);
        let last = records.last().unwrap()["cargo"]
            .as_str()
            .unwrap_or("(no cargo field)")
            .to_string();
        (cargo_line(&text), last)
    };

    // The key names the program; the first line of `--version` is the version.
    let fake = versioned("printf 'cargo 9.9.9 (fake)\\nsecond line\\n'");
    set_cargo_key(dir, &fake);
    let (line, field) = reported(dir);
    assert_eq!(line, format!("cargo: {fake} (cargo 9.9.9 (fake))"));
    assert_eq!(field, format!("{fake} (cargo 9.9.9 (fake))"));

    // A long, non-UTF-8 line is read lossily and cut to 200 bytes.
    let long = "a".repeat(300);
    versioned(&format!("printf '\\377{long}\\n'"));
    let (line, field) = reported(dir);
    let version = field.strip_prefix(&format!("{fake} (")).unwrap();
    let version = version.strip_suffix(')').unwrap();
    assert_eq!(version.len(), 200, "{field}");
    assert_eq!(version.chars().next(), Some('\u{FFFD}'));
    assert!(version.chars().skip(1).all(|c| c == 'a'), "{field}");
    assert_eq!(line, format!("cargo: {field}"));

    // An empty version reads `?`.
    versioned("printf ''");
    let (line, field) = reported(dir);
    assert_eq!(line, format!("cargo: {fake} (?)"));
    assert_eq!(field, format!("{fake} (?)"));

    // Without the key: the first `cargo` in an absolute `PATH` entry.
    let text = read(dir, ".stapel/stapel.toml");
    write(
        dir,
        ".stapel/stapel.toml",
        &text
            .lines()
            .filter(|l| !l.starts_with("cargo = "))
            .map(|l| format!("{l}\n"))
            .collect::<String>(),
    );
    commit(dir, "ABC-1: no cargo key");
    let (line, field) = reported(dir);
    assert!(
        line.starts_with(&format!("cargo: {real} (cargo ")) && line.ends_with(')'),
        "{line}"
    );
    assert_eq!(line, format!("cargo: {field}"));
}

#[test]
fn refuses_without_a_working_cargo() {
    let repo = passing_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let refused = |dir: &Path, what: &str| {
        let (code, text) = check(dir);
        assert_eq!(code, 2, "{what}: {text}");
        assert!(text.contains("cargo"), "{what}: {text}");
        assert!(
            !dir.join(".stapel/tickets/ABC-1/runs.jsonl").exists(),
            "{what}: a record was written"
        );
    };

    // `cargo --version` fails.
    let broken = script(scripts.path(), "broken", "echo broken >&2\nexit 1");
    set_cargo_key(dir, &broken);
    refused(dir, "version fails");

    // `cargo --version` runs past `timeout_secs`.
    let slow = script(scripts.path(), "slow", "exec sleep 60");
    set_cargo_key(dir, &slow);
    set_timeout(dir, 10);
    let started = std::time::Instant::now();
    refused(dir, "version times out");
    assert!(started.elapsed().as_secs() < 50, "the limit did not apply");

    // No `cargo` in an absolute `PATH` entry; a relative entry does not count.
    let text = read(dir, ".stapel/stapel.toml");
    write(
        dir,
        ".stapel/stapel.toml",
        &text
            .lines()
            .filter(|l| !l.starts_with("cargo = "))
            .map(|l| format!("{l}\n"))
            .collect::<String>(),
    );
    // `bin/cargo` in the repository is reachable only through a relative `PATH` entry.
    std::fs::create_dir(dir.join("bin")).unwrap();
    script(&dir.join("bin"), "cargo", "exec true");
    commit(dir, "ABC-1: a cargo in a relative folder");
    let git_bin = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .find(|p| p.join("git").is_file())
        .unwrap();
    let only_git = scripts.path().join("only-git");
    std::fs::create_dir(&only_git).unwrap();
    std::os::unix::fs::symlink(git_bin.join("git"), only_git.join("git")).unwrap();
    let out = check_command(dir, Cargo::Fake)
        .env("PATH", format!("bin:{}", only_git.display()))
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(2), "{text}");
    assert!(text.contains("cargo"), "{text}");
    assert!(!dir.join(".stapel/tickets/ABC-1/runs.jsonl").exists());
}

#[test]
fn cargo_key_is_validated_through_the_cli() {
    let repo = passing_repo();
    let dir = repo.path();
    // A program inside the repository.
    std::fs::create_dir(dir.join("tools")).unwrap();
    let inside = script(&dir.join("tools"), "cargo", "exec true");
    for (what, value) in [
        ("inside the repository", inside.as_str()),
        ("relative", "cargo"),
    ] {
        set_cargo_key(dir, value);
        let (code, text) = check(dir);
        assert_eq!(code, 2, "{what}: {text}");
        assert!(text.contains("check.cargo"), "{what}: {text}");
        assert!(
            !dir.join(".stapel/tickets/ABC-1/runs.jsonl").exists(),
            "{what}: a record was written"
        );
    }
}

#[test]
fn cargo_key_is_checked_again_before_the_run() {
    use std::os::unix::fs::PermissionsExt;
    let repo = passing_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    // The key names a link to a program outside the repository; the link is valid at load.
    let outside = script(scripts.path(), "outside", "exec true");
    let link = scripts.path().join("link");
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    std::fs::create_dir(dir.join("tools")).unwrap();
    let inside = script(&dir.join("tools"), "cargo", "exec true");
    set_cargo_key(dir, link.to_str().unwrap());
    // `git worktree add` runs this script after the key is loaded: the link then points into
    // the repository.
    let after_checkout = dir.join(".git").join("hooks").join("post-checkout");
    std::fs::write(
        &after_checkout,
        format!("#!/bin/sh\nln -sfn '{inside}' '{}'\n", link.display()),
    )
    .unwrap();
    std::fs::set_permissions(&after_checkout, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (code, text) = check(dir);
    assert_eq!(code, 2, "{text}");
    assert!(text.contains("check.cargo"), "{text}");
    assert!(text.contains("inside the repository"), "{text}");
    assert!(
        !dir.join(".stapel/tickets/ABC-1/runs.jsonl").exists(),
        "a record was written"
    );
}

#[test]
fn path_cargo_must_be_executable() {
    let repo = passing_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let real = fake_cargo_program();
    // A `cargo` that is not executable comes first in `PATH`; the working one comes later.
    let plain = scripts.path().join("plain");
    std::fs::create_dir(&plain).unwrap();
    std::fs::write(plain.join("cargo"), "not a program\n").unwrap();
    let path = format!(
        "{}:{}:{}",
        plain.display(),
        fake_cargo_dir().display(),
        std::env::var("PATH").unwrap()
    );
    let out = check_command(dir, Cargo::Fake)
        .env("PATH", path)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(
        cargo_line(&text).starts_with(&format!("cargo: {real} (cargo ")),
        "{text}"
    );
}

/// `stapel check ABC-1` with extra environment variables: exit code and output.
fn check_env(dir: &Path, envs: &[(&str, &Path)]) -> (i32, String) {
    report(&run_check(dir, Cargo::Fake, envs))
}

/// `check_env` with the given cargo.
fn check_env_with(dir: &Path, cargo: Cargo, envs: &[(&str, &Path)]) -> (i32, String) {
    report(&run_check(dir, cargo, envs))
}

/// A cargo that records the folder of every run in `dumps`, then runs the fake cargo.
fn recording_cargo(scripts: &Path, dumps: &Path) -> String {
    recording_cargo_of(scripts, dumps, &fake_cargo_program())
}

/// A cargo that records the folder of every run in `dumps`, then runs `program`.
fn recording_cargo_of(scripts: &Path, dumps: &Path, program: &str) -> String {
    std::fs::create_dir_all(dumps).unwrap();
    script(
        scripts,
        "cargo",
        &format!(
            "pwd -P > {d}/pwd.$$\nexec {r} \"$@\"",
            d = dumps.display(),
            r = program
        ),
    )
}

#[test]
fn worktree_is_outside_the_repository() {
    let repo = passing_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let dumps = scripts.path().join("dumps");
    let fake = recording_cargo_of(scripts.path(), &dumps, &real_cargo());
    set_cargo_key(dir, &fake);
    let tmp = tempfile::tempdir().unwrap();
    let tmp_real = tmp.path().canonicalize().unwrap();
    let repo_real = dir.canonicalize().unwrap();
    let (code, text) = check_env_with(dir, Cargo::Real, &[("TMPDIR", tmp.path())]);
    assert_eq!(code, 0, "{text}");
    let mut seen = 0;
    let mut folders = std::collections::BTreeSet::new();
    for entry in std::fs::read_dir(&dumps).unwrap() {
        let body = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let folder = Path::new(body.trim()).to_path_buf();
        assert_eq!(folder.parent(), Some(tmp_real.as_path()), "{folder:?}");
        assert!(!folder.starts_with(&repo_real), "{folder:?}");
        folders.insert(folder);
        seen += 1;
    }
    assert!(seen >= 3, "cargo ran {seen} times");
    assert_eq!(folders.len(), 1, "one worktree folder: {folders:?}");
    // Removed when done; the lock and the target folder stay under `.git/stapel/`.
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 0);
    assert!(dir.join(".git/stapel/check.lock").exists());
    assert!(dir.join(".git/stapel/check-target").is_dir());
    assert_eq!(git(dir, &["worktree", "list"]).lines().count(), 1);
    // A leftover folder of an earlier run stays; the next check does not break on it.
    std::fs::create_dir(tmp.path().join("stapel-check-leftover")).unwrap();
    let (code, text) = check_env_with(dir, Cargo::Real, &[("TMPDIR", tmp.path())]);
    assert_eq!(code, 0, "{text}");
    assert!(tmp.path().join("stapel-check-leftover").is_dir());
}

#[test]
fn config_above_the_worktree_is_unverified() {
    let repo = passing_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let dumps = scripts.path().join("dumps");
    let fake = recording_cargo(scripts.path(), &dumps);
    set_cargo_key(dir, &fake);
    for file in [
        ".cargo/config",
        ".cargo/config.toml",
        "rust-toolchain",
        "rust-toolchain.toml",
    ] {
        let tmp = tempfile::tempdir().unwrap();
        write(tmp.path(), file, "");
        let held = tmp.path().canonicalize().unwrap().join(file);
        let (code, text) = check_env(dir, &[("TMPDIR", tmp.path())]);
        assert_eq!(code, 1, "{file}: {text}");
        let want = format!("build-input-outside: {}", held.display());
        assert!(
            text.contains(&format!("step 1: unverified: {want}")),
            "{file}: {text}"
        );
        assert!(
            text.contains(&format!("suite: unverified: {want}")),
            "{file}: {text}"
        );
        // Found before `cargo --version` runs.
        assert_eq!(std::fs::read_dir(&dumps).unwrap().count(), 0, "{file}");
    }
    // The configuration of `CARGO_HOME` is not promised and does not count.
    let tmp = tempfile::tempdir().unwrap();
    write(tmp.path(), ".cargo/config.toml", "");
    let home = tmp.path().join(".cargo");
    let (code, text) = check_env(dir, &[("TMPDIR", tmp.path()), ("CARGO_HOME", &home)]);
    assert_eq!(code, 0, "{text}");
}

#[test]
fn refuses_a_tmpdir_inside_the_repository() {
    let repo = passing_repo();
    let dir = repo.path();
    let runs = dir.join(".stapel/tickets/ABC-1/runs.jsonl");
    let inside = dir.join("scratch");
    std::fs::create_dir(&inside).unwrap();
    let away = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(&inside, away.path().join("link")).unwrap();
    let missing = away.path().join("missing");
    let cases: [(&str, &Path); 3] = [
        ("inside", &inside),
        ("link", &away.path().join("link")),
        ("missing", &missing),
    ];
    for (what, tmp) in cases {
        let (code, text) = check_env(dir, &[("TMPDIR", tmp)]);
        assert_eq!(code, 2, "{what}: {text}");
        assert!(text.contains("TMPDIR"), "{what}: {text}");
        assert!(!runs.exists(), "{what}: a record was written");
    }
    // A relative `TMPDIR` is resolved against the current folder, here the repository.
    let (code, text) = check_env(dir, &[("TMPDIR", Path::new("scratch"))]);
    assert_eq!(code, 2, "relative: {text}");
    assert!(!runs.exists(), "relative: a record was written");
}

#[test]
fn history_outcomes_come_before_build_input_outside() {
    let repo = passing_repo();
    let dir = repo.path();
    add_test(dir, "basic", "lonely", "assert!(true);");
    commit(dir, "ABC-1 step 2 RED: only a red");
    let tmp = tempfile::tempdir().unwrap();
    write(tmp.path(), "rust-toolchain.toml", "");
    let (code, text) = check_env(dir, &[("TMPDIR", tmp.path())]);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 2"), "unpaired", "{text}");
    assert_eq!(outcome(&text, "step 1"), "unverified", "{text}");
    assert!(
        text.contains("step 1: unverified: build-input-outside:"),
        "{text}"
    );
}

#[test]
fn unwritable_tmpdir_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let repo = passing_repo();
    let dir = repo.path();
    let runs = dir.join(".stapel/tickets/ABC-1/runs.jsonl");
    let tmp = tempfile::tempdir().unwrap();
    std::fs::set_permissions(tmp.path(), std::fs::Permissions::from_mode(0o555)).unwrap();
    let writable = std::fs::File::create(tmp.path().join("probe")).is_ok();
    if !writable {
        let (code, text) = check_env(dir, &[("TMPDIR", tmp.path())]);
        assert_eq!(code, 2, "{text}");
        assert!(text.contains("TMPDIR"), "{text}");
        assert!(!runs.exists(), "a record was written");
        assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 0);
    }
    std::fs::set_permissions(tmp.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn cargo_home_cannot_hide_a_config_above() {
    let repo = passing_repo();
    let dir = repo.path();
    // `CARGO_HOME` is the `TMPDIR` itself, with a planted configuration in it.
    let tmp = tempfile::tempdir().unwrap();
    write(tmp.path(), ".cargo/config.toml", "");
    let home = tmp.path().canonicalize().unwrap();
    let (code, text) = check_env(dir, &[("TMPDIR", tmp.path()), ("CARGO_HOME", &home)]);
    assert_eq!(code, 1, "same folder: {text}");
    let want = format!("build-input-outside: {}", home.display());
    assert!(
        text.contains(&format!("step 1: unverified: {want}")),
        "{text}"
    );
    // `CARGO_HOME` is a folder above `TMPDIR` and holds a `rust-toolchain.toml`.
    let up = tempfile::tempdir().unwrap();
    write(up.path(), "rust-toolchain.toml", "");
    let inner = up.path().join("inner");
    std::fs::create_dir(&inner).unwrap();
    let home = up.path().canonicalize().unwrap();
    let (code, text) = check_env(dir, &[("TMPDIR", &inner), ("CARGO_HOME", &home)]);
    assert_eq!(code, 1, "ancestor: {text}");
    let want = format!("build-input-outside: {}", home.display());
    assert!(
        text.contains(&format!("step 1: unverified: {want}")),
        "{text}"
    );
    // `rust-toolchain` directly in a `.cargo` folder that is `CARGO_HOME`'s parent still counts.
    let top = tempfile::tempdir().unwrap();
    write(top.path(), "rust-toolchain", "");
    write(top.path(), ".cargo/config.toml", "");
    let home = top.path().join(".cargo");
    let (code, text) = check_env(dir, &[("TMPDIR", top.path()), ("CARGO_HOME", &home)]);
    assert_eq!(code, 1, "toolchain: {text}");
    let held = top.path().canonicalize().unwrap().join("rust-toolchain");
    assert!(
        text.contains(&format!("build-input-outside: {}", held.display())),
        "{text}"
    );
}

#[test]
fn relative_tmpdir_is_resolved() {
    let repo = passing_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let dumps = scripts.path().join("dumps");
    let fake = recording_cargo(scripts.path(), &dumps);
    set_cargo_key(dir, &fake);
    let sibling = tempfile::tempdir_in(dir.parent().unwrap()).unwrap();
    let rel = Path::new("..").join(sibling.path().file_name().unwrap());
    let (code, text) = check_env(dir, &[("TMPDIR", &rel)]);
    assert_eq!(code, 0, "{text}");
    let real = sibling.path().canonicalize().unwrap();
    let mut seen = 0;
    for entry in std::fs::read_dir(&dumps).unwrap() {
        let body = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        assert_eq!(Path::new(body.trim()).parent(), Some(real.as_path()));
        seen += 1;
    }
    assert!(seen >= 1, "cargo did not run");
}

#[test]
fn stale_check_worktrees_are_pruned() {
    let repo = passing_repo();
    let dir = repo.path();
    let tmp = tempfile::tempdir().unwrap();
    let stale = tmp.path().join("stapel-check-crashed");
    let other = tmp.path().join("other-gone");
    let live = tmp.path().join("live-one");
    for p in [&stale, &other, &live] {
        git(
            dir,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                p.to_str().unwrap(),
                "HEAD",
            ],
        );
    }
    std::fs::remove_dir_all(&stale).unwrap();
    std::fs::remove_dir_all(&other).unwrap();
    let (code, text) = check_env(dir, &[("TMPDIR", tmp.path())]);
    assert_eq!(code, 0, "{text}");
    let list = git(dir, &["worktree", "list", "--porcelain"]);
    assert!(!list.contains("stapel-check-crashed"), "{list}");
    // Other worktrees are not touched, a missing folder or not.
    assert!(list.contains("other-gone"), "{list}");
    assert!(list.contains("live-one"), "{list}");
}

#[test]
fn unreadable_ancestor_counts_as_found() {
    use std::os::unix::fs::PermissionsExt;
    let repo = passing_repo();
    let dir = repo.path();
    let top = tempfile::tempdir().unwrap();
    let cargo = top.path().join(".cargo");
    std::fs::create_dir(&cargo).unwrap();
    let inner = top.path().join("inner");
    std::fs::create_dir(&inner).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o000)).unwrap();
    let readable = std::fs::symlink_metadata(cargo.join("config"))
        .map_or_else(|e| e.kind() == std::io::ErrorKind::NotFound, |_| true);
    if !readable {
        let (code, text) = check_env(dir, &[("TMPDIR", &inner)]);
        assert_eq!(code, 1, "{text}");
        assert!(
            text.contains("step 1: unverified: build-input-outside:"),
            "{text}"
        );
    }
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
}

// ---- STP-6 AC-1, AC-2, AC-6: build inputs changed by a commit of the ticket ----

fn head7(dir: &Path) -> String {
    git(dir, &["rev-parse", "HEAD"]).trim()[..7].to_string()
}

/// A check with a recording cargo: the build-input outcome runs no cargo (AC-1, AC-2).
/// Asserts both lines for step 1 and the suite, and returns the output.
fn expect_changed(dir: &Path, dumps: &Path, what: &str, path: &str, sha: &str) -> String {
    let (code, text) = check_env(dir, &[]);
    assert_eq!(code, 1, "{what}: {text}");
    let want = format!("unverified: build-input-changed: {path} at {sha}");
    assert!(
        text.lines().any(|l| l == format!("step 1: {want}")),
        "{what}: {text}"
    );
    assert!(
        text.lines().any(|l| l == format!("suite: {want}")),
        "{what}: {text}"
    );
    assert_eq!(std::fs::read_dir(dumps).unwrap().count(), 0, "{what}");
    text
}

/// Commits the working tree as a commit of the ticket, checks, and drops the commit again.
fn changed_case(dir: &Path, dumps: &Path, what: &str, path: &str) {
    commit(dir, &format!("ABC-1: {what}"));
    expect_changed(dir, dumps, what, path, &head7(dir));
    git(dir, &["reset", "-q", "--hard", "HEAD~1"]);
}

/// A cargo repository with ticket commits after `setup` and a recording cargo.
fn build_input_repo(setup: impl Fn(&Path)) -> (TempDir, TempDir, std::path::PathBuf) {
    let repo = cargo_repo();
    let dir = repo.path();
    setup(dir);
    commit(dir, "setup: files that exist before the ticket");
    add_step_one(dir);
    let scripts = tempfile::tempdir().unwrap();
    let dumps = scripts.path().join("dumps");
    let fake = recording_cargo(scripts.path(), &dumps);
    set_cargo_key(dir, &fake);
    (repo, scripts, dumps)
}

#[test]
fn manifest_target_change_is_unverified() {
    let (repo, _scripts, dumps) = build_input_repo(|_| {});
    let dir = repo.path();
    let member = "crates/tiny/Cargo.toml";
    // Target tables of a member manifest.
    for table in [
        "[lib]\npath = \"src/other.rs\"\n",
        "[[bin]]\nname = \"x\"\npath = \"src/x.rs\"\n",
        "[[test]]\nname = \"basic\"\npath = \"tests/basic.rs\"\nharness = false\n",
        "[[example]]\nname = \"e\"\npath = \"src/e.rs\"\n",
        "[[bench]]\nname = \"b\"\npath = \"src/b.rs\"\n",
    ] {
        let old = read(dir, member);
        write(dir, member, &format!("{old}\n{table}"));
        changed_case(dir, &dumps, table.lines().next().unwrap(), member);
    }
    // Workspace members, exclude and default-members.
    for (key, value) in [
        ("members", "[\"crates/tiny\", \"crates/other\"]"),
        ("exclude", "[\"crates/other\"]"),
        ("default-members", "[\"crates/tiny\"]"),
    ] {
        let old = read(dir, "Cargo.toml");
        let new = if key == "members" {
            old.replacen("[\"crates/tiny\"]", value, 1)
        } else {
            old.replacen("resolver", &format!("{key} = {value}\nresolver"), 1)
        };
        write(dir, "Cargo.toml", &new);
        changed_case(dir, &dumps, key, "Cargo.toml");
    }
    // Package keys that change which targets exist.
    for key in [
        "build = \"gen.rs\"",
        "autolib = false",
        "autobins = false",
        "autotests = false",
        "autoexamples = false",
        "autobenches = false",
    ] {
        edit(
            dir,
            member,
            "edition = \"2021\"\n",
            &format!("edition = \"2021\"\n{key}\n"),
        );
        changed_case(dir, &dumps, key, member);
    }
    // An added or a deleted manifest, a manifest that does not parse.
    write(
        dir,
        "crates/extra/Cargo.toml",
        "[package]\nname = \"extra\"\nversion = \"0.1.0\"\n",
    );
    changed_case(dir, &dumps, "added manifest", "crates/extra/Cargo.toml");
    git(dir, &["rm", "-q", member]);
    changed_case(dir, &dumps, "deleted manifest", member);
    write(dir, member, "[package\n");
    changed_case(dir, &dumps, "unparsable manifest", member);
    // The first commit and path in range order, and before the first RED.
    write(dir, member, &format!("{}\n[lib]\n", read(dir, member)));
    commit(dir, "ABC-1: first");
    let first = head7(dir);
    write(dir, ".cargo/config.toml", "");
    commit(dir, "ABC-1: second");
    expect_changed(dir, &dumps, "range order", member, &first);
    git(dir, &["reset", "-q", "--hard", "HEAD~2"]);
    // A step that STP-4's history rules fail keeps its outcome.
    write(dir, member, &format!("{}\n[lib]\n", read(dir, member)));
    commit(dir, "ABC-1: before the second step");
    add_test(dir, "basic", "lonely", "assert!(true);");
    commit(dir, "ABC-1 step 2 RED: only a red");
    let (code, text) = check_env(dir, &[]);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 2"), "unpaired", "{text}");
    assert!(
        text.contains("step 1: unverified: build-input-changed:"),
        "{text}"
    );
    // A manifest that did not parse before the ticket is a change when it is repaired.
    let (repo, _scripts, dumps) = build_input_repo(|d| write(d, member, "[package\n"));
    let dir = repo.path();
    write(
        dir,
        member,
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    changed_case(dir, &dumps, "repaired manifest", member);
    // A change before the first RED counts (Decision 11).
    let repo = cargo_repo();
    let dir = repo.path();
    write(dir, member, &format!("{}\n[lib]\n", read(dir, member)));
    commit(dir, "ABC-1: early manifest change");
    let early = head7(dir);
    add_step_one(dir);
    let scripts = tempfile::tempdir().unwrap();
    let dumps = scripts.path().join("dumps");
    let fake = recording_cargo(scripts.path(), &dumps);
    set_cargo_key(dir, &fake);
    expect_changed(dir, &dumps, "before the first RED", member, &early);
}

fn link(dir: &Path, target: &str, name: &str) {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(target, path).unwrap();
}

#[test]
fn config_toolchain_build_script_and_links_are_unverified() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        edit(
            dir,
            "crates/tiny/Cargo.toml",
            "edition = \"2021\"\n",
            "edition = \"2021\"\nbuild = \"gen.rs\"\n",
        );
        write(dir, "crates/tiny/gen.rs", "fn main() {}\n");
        write(dir, ".cargo/keep", "kept\n");
        write(dir, "plain.txt", "plain\n");
        write(dir, "notes.txt", "notes\n");
        link(dir, "crates/tiny/src", "lnk");
        link(dir, "crates", "rename-me");
    });
    let dir = repo.path();
    // The report with the build-input outcome (golden file).
    write(dir, ".cargo/config.toml", "");
    commit(dir, "ABC-1: a cargo configuration");
    let (code, text) = check_env(dir, &[]);
    assert_eq!(code, 1, "{text}");
    let golden = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/check_report_build_inputs.txt"),
    )
    .unwrap();
    assert_eq!(
        without_cargo_line(&without_ids(&text)),
        golden,
        "actual:\n{text}"
    );
    git(dir, &["reset", "-q", "--hard", "HEAD~1"]);
    // Added files.
    for path in [
        ".cargo/config",
        "crates/tiny/.cargo/config.toml",
        "other/.cargo",
        "sub/.cargo/deep/x.txt",
        "rust-toolchain",
        "rust-toolchain.toml",
        "crates/tiny/rust-toolchain.toml",
        "build.rs",
        "crates/tiny/build.rs",
    ] {
        write(dir, path, "x\n");
        changed_case(dir, &dumps, path, path);
    }
    // The file that a `build` key names, changed or deleted.
    write(dir, "crates/tiny/gen.rs", "fn main() { /* edited */ }\n");
    changed_case(dir, &dumps, "build file changed", "crates/tiny/gen.rs");
    git(dir, &["rm", "-q", "crates/tiny/gen.rs"]);
    changed_case(dir, &dumps, "build file deleted", "crates/tiny/gen.rs");
    // Paths that hold no glob or space surprises: literal names.
    for path in ["we ird[1]", "a*b?", "quote\"d"] {
        link(dir, "crates", path);
        changed_case(dir, &dumps, path, path);
    }
    // Symbolic links: added, retargeted, deleted, renamed, and a file turned into a link.
    link(dir, "crates", "new-link");
    changed_case(dir, &dumps, "link added", "new-link");
    std::fs::remove_file(dir.join("lnk")).unwrap();
    link(dir, "crates/tiny", "lnk");
    changed_case(dir, &dumps, "link retargeted", "lnk");
    git(dir, &["rm", "-q", "lnk"]);
    changed_case(dir, &dumps, "link deleted", "lnk");
    git(dir, &["mv", "rename-me", "renamed"]);
    changed_case(dir, &dumps, "link renamed", "rename-me");
    std::fs::remove_file(dir.join("plain.txt")).unwrap();
    link(dir, "notes.txt", "plain.txt");
    changed_case(dir, &dumps, "file became a link", "plain.txt");
    // A rename changes both paths: out of a `.cargo` folder, and into one.
    git(dir, &["mv", ".cargo/keep", "elsewhere.txt"]);
    changed_case(dir, &dumps, "moved out", ".cargo/keep");
    git(dir, &["mv", "notes.txt", ".cargo/notes.txt"]);
    changed_case(dir, &dumps, "moved in", ".cargo/notes.txt");
    // A RED that is code does not count as a RED: its build input marks the other steps.
    write(dir, "crates/tiny/build.rs", "fn main() {}\n");
    add_test(dir, "basic", "second", "assert!(false);");
    commit(dir, "ABC-1 step 2 RED: a test and a build script");
    let sha = head7(dir);
    let text = expect_changed(dir, &dumps, "RED with code", "crates/tiny/build.rs", &sha);
    assert_eq!(outcome(&text, "step 2"), "unpaired", "{text}");
}

#[test]
fn unchanged_build_inputs_are_named() {
    let (repo, _scripts, _dumps) = build_input_repo(|dir| {
        write(dir, ".cargo/config.toml", "");
        write(dir, "crates/tiny/build.rs", "fn main() {}\n");
        write(dir, "crates/tiny/rust-toolchain.toml", "");
        link(dir, "crates", "latest");
    });
    let dir = repo.path();
    // Changes that are no build inputs: other keys, other paths, a reordered manifest.
    let member = "crates/tiny/Cargo.toml";
    write(
        dir,
        member,
        "[package]\nedition = \"2021\"\nname = \"tiny\"\nversion = \"0.1.0\"\ndescription = \"d\"\n\n[package.metadata]\nnote = \"n\"\n\n[dev-dependencies]\n",
    );
    write(dir, "docs/note.md", "note\n");
    write(dir, "notes/build.rs.bak", "x\n");
    write(dir, "notes/xrust-toolchain", "x\n");
    write(dir, "notes/golden/g.txt", "g\n");
    commit(dir, "ABC-1: changes that are no build inputs");
    // The plain cargo again: the report must show the line and the steps keep their outcomes.
    let plain = fake_cargo_program();
    set_cargo_key(dir, &plain);
    let (code, text) = check_env(dir, &[]);
    assert_eq!(code, 0, "{text}");
    let want = "build inputs: .cargo/config.toml, crates/tiny/build.rs, crates/tiny/rust-toolchain.toml, latest";
    let lines: Vec<&str> = text.lines().collect();
    let at = lines.iter().position(|l| *l == want).expect(&text);
    let step = lines
        .iter()
        .position(|l| l.starts_with("step 1: "))
        .unwrap();
    assert!(at < step, "{text}");
    assert_eq!(lines[at - 1], "level: head", "{text}");
    assert!(lines[at - 2].starts_with("cargo: "), "{text}");
    assert_eq!(outcome(&text, "step 1"), "pass", "{text}");
    // A path that a commit of the ticket changes is not named, and the outcome follows.
    write(dir, "crates/tiny/build.rs", "fn main() { /* edited */ }\n");
    commit(dir, "ABC-1: edits the build script");
    let sha = head7(dir);
    let (code, text) = check_env(dir, &[]);
    assert_eq!(code, 1, "{text}");
    let want = "build inputs: .cargo/config.toml, crates/tiny/rust-toolchain.toml, latest";
    let lines: Vec<&str> = text.lines().collect();
    let at = lines.iter().position(|l| *l == want).expect(&text);
    let step = lines
        .iter()
        .position(|l| l.starts_with("step 1: "))
        .unwrap();
    assert!(at < step, "{text}");
    assert!(
        text.contains(&format!(
            "step 1: unverified: build-input-changed: crates/tiny/build.rs at {sha}"
        )),
        "{text}"
    );
    // STP-13 AC-5: the same data file under the tests folder is a build input.
    git(dir, &["reset", "-q", "--hard", "HEAD~1"]);
    write(dir, "crates/tiny/tests/golden/g.txt", "g\n");
    commit(dir, "ABC-1: a data file under the tests folder");
    let sha = head7(dir);
    let (code, text) = check_env(dir, &[]);
    assert_eq!(code, 1, "{text}");
    assert!(
        text.contains(&format!(
            "step 1: unverified: build-input-changed: crates/tiny/tests/golden/g.txt at {sha}"
        )),
        "{text}"
    );
}

// ---- STP-6 step 3 drift review: build-input REDs, unkeyed commits, dotted TOML, other keys ----

#[test]
fn red_with_only_a_build_input_changes_code() {
    /// Commits a step 2 RED made of `setup` and a new test, then its GREEN, and returns the RED id.
    fn red_with_input(dir: &Path, what: &str, name: &str, setup: impl Fn(&Path)) -> String {
        add_test(dir, "basic", name, "assert!(true);");
        setup(dir);
        commit(dir, &format!("ABC-1 step 2 RED: {what}"));
        let red = head7(dir);
        commit(dir, "ABC-1 step 2 GREEN: code");
        red
    }

    let (repo, _scripts, dumps) = build_input_repo(|dir| write(dir, "notes.txt", "notes\n"));
    let dir = repo.path();
    let member = "crates/tiny/Cargo.toml";
    let cases: [(&str, &str, Box<dyn Fn(&Path)>); 4] = [
        (
            "a cargo configuration",
            ".cargo/config.toml",
            Box::new(|d| write(d, ".cargo/config.toml", "")),
        ),
        (
            "a symbolic link",
            "lnk-out",
            Box::new(|d| link(d, "crates", "lnk-out")),
        ),
        (
            "a toolchain file",
            "rust-toolchain.toml",
            Box::new(|d| write(d, "rust-toolchain.toml", "")),
        ),
        (
            "a lib table",
            member,
            Box::new(|d| {
                let old = read(d, "crates/tiny/Cargo.toml");
                write(d, "crates/tiny/Cargo.toml", &format!("{old}\n[lib]\n"));
            }),
        ),
    ];
    for (i, (what, path, setup)) in cases.iter().enumerate() {
        let red = red_with_input(dir, what, &format!("input_{i}"), setup);
        let text = expect_changed(dir, &dumps, what, path, &red);
        assert_eq!(
            outcome(&text, "step 2"),
            "red-changes-code",
            "{what}\n{text}"
        );
        git(dir, &["reset", "-q", "--hard", "HEAD~2"]);
    }
}

#[test]
fn unkeyed_commit_in_the_range_is_seen() {
    let (repo, _scripts, dumps) = build_input_repo(|_| {});
    let dir = repo.path();
    write(dir, ".cargo/config.toml", "");
    commit(dir, "fix typo");
    expect_changed(dir, &dumps, "unkeyed", ".cargo/config.toml", &head7(dir));
}

#[test]
fn dotted_and_inline_toml_targets_are_seen() {
    let member = "crates/tiny/Cargo.toml";
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        write(
            dir,
            member,
            "package.name = \"tiny\"\npackage.version = \"0.1.0\"\npackage.edition = \"2021\"\n",
        );
        write(
            dir,
            "Cargo.toml",
            "workspace.members = [\"crates/tiny\"]\nworkspace.resolver = \"2\"\n",
        );
    });
    let dir = repo.path();
    let old = read(dir, member);
    write(
        dir,
        member,
        &format!("{old}lib = {{ path = \"src/other.rs\" }}\n"),
    );
    changed_case(dir, &dumps, "inline lib", member);
    write(dir, member, &format!("{old}lib.path = \"src/other.rs\"\n"));
    changed_case(dir, &dumps, "dotted lib", member);
    write(dir, member, &format!("{old}package.build = \"gen.rs\"\n"));
    changed_case(dir, &dumps, "dotted build", member);
    let old = read(dir, "Cargo.toml");
    write(
        dir,
        "Cargo.toml",
        &format!("{old}workspace.exclude = [\"crates/other\"]\n"),
    );
    changed_case(dir, &dumps, "dotted exclude", "Cargo.toml");
}

#[test]
fn other_workspace_keys_are_not_build_inputs() {
    let (repo, _scripts, _dumps) = build_input_repo(|_| {});
    let dir = repo.path();
    let old = read(dir, "Cargo.toml");
    write(
        dir,
        "Cargo.toml",
        &format!("{old}\n[workspace.dependencies]\n"),
    );
    commit(dir, "ABC-1: workspace dependencies");
    edit(dir, "Cargo.toml", "resolver = \"2\"", "resolver = \"1\"");
    commit(dir, "ABC-1: resolver");
    let (_, text) = check_env(dir, &[]);
    assert!(!text.contains("build-input"), "{text}");
}

// ---- STP-13 AC-1, AC-2: dependency sources ----

const DEP_MEMBER: &str = "crates/tiny/Cargo.toml";
const DEP_BASE: &str = "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
    [dependencies]\nmovedpath = { path = \"../../libs/a\" }\n\
    movedgit = { git = \"https://example.invalid/g\" }\nplain = \"1\"\n\n\
    [dev-dependencies]\ndevdep = \"1\"\n\n[build-dependencies]\nbd = \"1\"\n";

/// A repository whose root is a package and a workspace with members `crates/tiny`, `crates/other`
/// and `libs/*` without `libs/skip`; `tiny` has dependencies of every kind before the ticket.
fn dep_repo() -> (TempDir, TempDir, std::path::PathBuf) {
    build_input_repo(|dir| {
        write(
            dir,
            "Cargo.toml",
            "[package]\nname = \"rootpkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
             [workspace]\nmembers = [\"crates/tiny\", \"crates/other\", \"libs/*\"]\n\
             exclude = [\"libs/skip\"]\nresolver = \"2\"\n",
        );
        write(dir, "src/lib.rs", "");
        for name in ["crates/other", "libs/a", "libs/b", "libs/skip"] {
            let short = name.rsplit('/').next().unwrap();
            write(
                dir,
                &format!("{name}/Cargo.toml"),
                &format!(
                    "[package]\nname = \"{short}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
                ),
            );
            write(dir, &format!("{name}/src/lib.rs"), "");
        }
        write(dir, DEP_MEMBER, DEP_BASE);
    })
}

/// Applies one edit of `path` as a ticket commit and checks that the build-input outcome names it.
fn dep_redirect(dir: &Path, dumps: &Path, path: &str, from: &str, to: &str) {
    edit(dir, path, from, to);
    changed_case(dir, dumps, &format!("{from:?} -> {to:?}"), path);
}

#[test]
fn dependency_redirect_is_unverified() {
    let (repo, _scripts, dumps) = dep_repo();
    let dir = repo.path();
    let m = DEP_MEMBER;
    let plain = "plain = \"1\"\n";
    // Each source key, in an inline table, dotted, and as a `[dependencies.x]` table.
    for entry in [
        "x = { path = \"../../fake\" }\n",
        "x = { git = \"https://example.invalid/x\" }\n",
        "x = { git = \"https://example.invalid/x\", branch = \"b\" }\n",
        "x = { git = \"https://example.invalid/x\", tag = \"t\" }\n",
        "x = { git = \"https://example.invalid/x\", rev = \"abc\" }\n",
        "x = { version = \"1\", branch = \"b\" }\n",
        "x = { version = \"1\", package = \"serde\" }\n",
        "x = { version = \"1\", registry = \"r\" }\n",
        "x = { version = \"1\", registry-index = \"https://example.invalid/i\" }\n",
        "x.path = \"../../fake\"\n",
        "x.git = \"https://example.invalid/x\"\n",
        "x.package = \"serde\"\n",
        "x = { path = \"../../libs/skip\" }\n",
        "x = { path = \"../../libs\" }\n",
        "x = { path = \"../tiny/src\" }\n",
        "x = { path = \"../../../outside\" }\n",
        // An entry that is not a string or a table.
        "x = 5\n",
        "x = true\n",
        "x = [\"1\"]\n",
    ] {
        dep_redirect(dir, &dumps, m, plain, &format!("{plain}{entry}"));
    }
    for table in [
        "[dependencies.x]\npath = \"../../fake\"\n",
        "[dependencies.x]\nversion = \"1\"\ngit = \"https://example.invalid/x\"\n",
        "[dev-dependencies.x]\npath = \"../../fake\"\n",
        "[build-dependencies.x]\npackage = \"serde\"\n",
        "[target.'cfg(unix)'.dependencies]\nx = { path = \"../../fake\" }\n",
        "[target.\"cfg(unix)\".dependencies]\nx = { git = \"https://example.invalid/x\" }\n",
        "[target.x86_64-unknown-linux-gnu.dependencies]\nx = { path = \"../../fake\" }\n",
        "[target.'cfg(unix)'.dev-dependencies]\nx = { path = \"../../fake\" }\n",
        "[target.'cfg(unix)'.build-dependencies]\nx = { path = \"../../fake\" }\n",
        "[target.'cfg(unix)'.dependencies.x]\npath = \"../../fake\"\n",
        // The underscore aliases.
        "[dev_dependencies]\nx = { path = \"../../fake\" }\n",
        "[build_dependencies]\nx = { git = \"https://example.invalid/x\" }\n",
        "[target.'cfg(unix)'.dev_dependencies]\nx = { path = \"../../fake\" }\n",
        "[target.'cfg(unix)'.build_dependencies]\nx = { path = \"../../fake\" }\n",
    ] {
        let old = read(dir, m);
        write(dir, m, &format!("{old}\n{table}"));
        changed_case(dir, &dumps, table.lines().next().unwrap(), m);
    }
    // A source change of an entry that exists.
    dep_redirect(
        dir,
        &dumps,
        m,
        plain,
        "plain = { version = \"1\", git = \"https://example.invalid/x\" }\n",
    );
    dep_redirect(dir, &dumps, m, plain, "plain = { path = \"../../fake\" }\n");
    dep_redirect(
        dir,
        &dumps,
        m,
        plain,
        "plain = { version = \"1\", package = \"serde\" }\n",
    );
    dep_redirect(
        dir,
        &dumps,
        m,
        "movedgit = { git = \"https://example.invalid/g\" }",
        "movedgit = { git = \"https://example.invalid/other\" }",
    );
    dep_redirect(
        dir,
        &dumps,
        m,
        "movedpath = { path = \"../../libs/a\" }",
        "movedpath = { path = \"../../fake\" }",
    );
    dep_redirect(
        dir,
        &dumps,
        m,
        "bd = \"1\"",
        "bd = { path = \"../../fake\" }",
    );
    dep_redirect(
        dir,
        &dumps,
        m,
        "devdep = \"1\"",
        "devdep = { git = \"https://example.invalid/x\" }",
    );
    // An entry that is a string or a table turned into something else.
    dep_redirect(dir, &dumps, m, plain, "plain = 5\n");
    // A `path` or `git` entry moved to crates.io.
    dep_redirect(
        dir,
        &dumps,
        m,
        "movedpath = { path = \"../../libs/a\" }",
        "movedpath = \"1\"",
    );
    dep_redirect(
        dir,
        &dumps,
        m,
        "movedpath = { path = \"../../libs/a\" }",
        "movedpath = { version = \"1\" }",
    );
    dep_redirect(
        dir,
        &dumps,
        m,
        "movedgit = { git = \"https://example.invalid/g\" }",
        "movedgit = \"1\"",
    );
    dep_redirect(
        dir,
        &dumps,
        m,
        "movedgit = { git = \"https://example.invalid/g\" }",
        "movedgit = { workspace = true }",
    );
    // A dev-dependency moved to a member path, and one added with a member path.
    dep_redirect(
        dir,
        &dumps,
        m,
        "devdep = \"1\"",
        "devdep = { path = \"../../libs/a\" }",
    );
    dep_redirect(
        dir,
        &dumps,
        m,
        "devdep = \"1\"\n",
        "devdep = \"1\"\nnewdev = { path = \"../../libs/a\" }\n",
    );
    let old = read(dir, m);
    write(
        dir,
        m,
        &format!("{old}\n[target.'cfg(unix)'.dev-dependencies]\nx = {{ path = \"../other\" }}\n"),
    );
    changed_case(dir, &dumps, "target dev-dependency to a member", m);
    // The workspace table of the root manifest.
    let root = "Cargo.toml";
    for table in [
        "[workspace.dependencies]\nw = { path = \"fake\" }\n",
        "[workspace.dependencies]\nw = { git = \"https://example.invalid/x\" }\n",
        "[workspace.dependencies]\nw = { version = \"1\", package = \"serde\" }\n",
        "[workspace.dependencies]\nw = { path = \"libs/skip\" }\n",
        "[workspace.dependencies.w]\npath = \"fake\"\n",
        "[workspace.dependencies]\nw = 1\n",
    ] {
        let old = read(dir, root);
        write(dir, root, &format!("{old}\n{table}"));
        changed_case(dir, &dumps, table.lines().next().unwrap(), root);
    }
    // The root manifest's own tables and a manifest of another member.
    let old = read(dir, root);
    write(
        dir,
        root,
        &format!("{old}\n[dependencies]\nx = {{ path = \"fake\" }}\n"),
    );
    changed_case(dir, &dumps, "root dependencies", root);
    let other = "libs/a/Cargo.toml";
    let old = read(dir, other);
    write(
        dir,
        other,
        &format!("{old}\n[dependencies]\nx = {{ git = \"https://example.invalid/x\" }}\n"),
    );
    changed_case(dir, &dumps, "other member", other);
}

#[test]
fn crates_io_and_member_dependencies_are_allowed() {
    let (repo, _scripts, dumps) = dep_repo();
    let dir = repo.path();
    let m = DEP_MEMBER;
    let plain = "plain = \"1\"\n";
    // One commit per group: a run of cargo costs a build. The GREEN's dependency may not resolve
    // offline, so the check only must not name a build input.
    let allowed = |dir: &Path, what: &str| {
        commit(dir, &format!("ABC-1: {what}"));
        let (_, text) = check_env(dir, &[("CARGO_NET_OFFLINE", Path::new("true"))]);
        assert!(!text.contains("build-input"), "{what}: {text}");
        assert!(
            std::fs::read_dir(&dumps).unwrap().count() > 0,
            "{what}: {text}"
        );
        git(dir, &["reset", "-q", "--hard", "HEAD~1"]);
    };
    // Added entries: crates.io with the keys that are no source, a member by an explicit entry, by a
    // glob with `exclude`, and the root package.
    let entries = [
        "x = \"2\"",
        "x = { version = \"2\" }",
        "x = { version = \"2\", features = [\"f\"], optional = true, default-features = false }",
        "x = { workspace = true }",
        "x.workspace = true",
        "x = { path = \"../other\" }",
        "x = { path = \"../../libs/a\" }",
        "x = { path = \"../../libs/b\", package = \"b\" }",
        "x = { path = \"../../libs/./b/\" }",
        "x = { path = \"../..\" }",
        "x.path = \"../../libs/a\"",
    ];
    let lines: String = entries
        .iter()
        .enumerate()
        .map(|(i, e)| format!("{}\n", e.replacen('x', &format!("x{i}"), 1)))
        .collect();
    edit(dir, m, plain, &format!("{plain}{lines}"));
    allowed(dir, "added entries");
    let old = read(dir, m);
    write(
        dir,
        m,
        &format!(
            "{old}\n[dependencies.t1]\npath = \"../../libs/a\"\n\n\
             [build-dependencies.t2]\npath = \"../../libs/a\"\n\n\
             [build_dependencies]\nt3 = \"1\"\n\n\
             [target.'cfg(unix)'.dependencies]\nt4 = {{ path = \"../../libs/b\" }}\n\n\
             [target.'cfg(unix)'.build-dependencies]\nt5 = \"1\"\n"
        ),
    );
    allowed(dir, "added tables");
    // Existing entries: moved between members, a version bump. A changed dev-dependency is a build
    // input (Open question 8), asserted below.
    edit(
        dir,
        m,
        "movedpath = { path = \"../../libs/a\" }",
        "movedpath = { path = \"../other\" }",
    );
    edit(
        dir,
        m,
        plain,
        "plain = { version = \"2\", features = [\"f\"] }\n",
    );
    allowed(dir, "changed entries");
    let mut missed = Vec::new();
    let text = read(dir, m).replacen(
        "devdep = \"1\"",
        "devdep = { version = \"2\", features = [\"f\"] }",
        1,
    );
    probe(dir, m, &text, "changed dev entry", &mut missed);
    assert!(missed.is_empty(), "no build-input outcome: {missed:?}");
    // The workspace table of the root manifest.
    let root = "Cargo.toml";
    let old = read(dir, root);
    write(
        dir,
        root,
        &format!(
            "{old}\n[workspace.dependencies]\nw1 = \"1\"\nw2 = {{ path = \"libs/a\" }}\n\
             w3 = {{ path = \"crates/other\", package = \"other\" }}\n"
        ),
    );
    allowed(dir, "workspace dependencies");
    // Deleted entries, from each kind of table.
    for gone in [
        plain,
        "movedpath = { path = \"../../libs/a\" }\n",
        "movedgit = { git = \"https://example.invalid/g\" }\n",
        "devdep = \"1\"\n",
        "bd = \"1\"\n",
    ] {
        edit(dir, m, gone, "");
    }
    allowed(dir, "deleted entries");
}
// ---- STP-13 AC-3, AC-4: other manifest tables, dev-dependencies added ----

const TBL_ROOT: &str = "[package]\nname = \"rootpkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
    [features]\nf1 = []\nf2 = [\"f1\"]\n\n[lints.rust]\nunused = \"warn\"\n\n\
    [workspace]\nmembers = [\"crates/tiny\", \"crates/old\", \"crates/bare\"]\nresolver = \"2\"\n\n\
    [workspace.package]\nedition = \"2018\"\n\n[workspace.lints.rust]\nunused = \"warn\"\n\
    dead_code = \"warn\"\n\n[patch.crates-io]\npa = { path = \"libs/pa\" }\n\
    pa2 = { path = \"libs/pa2\" }\n\n[patch.\"https://example.invalid/reg\"]\n\
    pb = { path = \"libs/pb\" }\n\n[replace]\n\"pc:1.0.0\" = { path = \"libs/pc\" }\n\n\
    [profile.dev]\nopt-level = 0\n\n[profile.test]\ndebug-assertions = true\noverflow-checks = true\n\n\
    [profile.dev.build-override]\nopt-level = 1\n";
const TBL_TINY: &str = "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
    [features]\nf = []\ng = [\"f\"]\n\n[lints]\nworkspace = true\n\n\
    [patch.crates-io]\npm = { path = \"../../libs/pm\" }\n\n[profile.release]\nlto = false\n\n\
    [dependencies]\nplain = \"1\"\n\n[dev-dependencies]\ndevdep = \"1\"\n";
const TBL_OLD: &str = "[project]\nname = \"old\"\nversion = \"0.1.0\"\nedition = \"2015\"\n";
const TBL_BARE: &str = "[package]\nname = \"bare\"\nversion = \"0.1.0\"\n";

/// A repository whose manifests hold every table of STP-13 AC-3 before the ticket.
fn table_repo() -> (TempDir, TempDir, std::path::PathBuf) {
    build_input_repo(|dir| {
        write(dir, "Cargo.toml", TBL_ROOT);
        write(dir, "src/lib.rs", "");
        write(dir, DEP_MEMBER, TBL_TINY);
        write(dir, "crates/old/Cargo.toml", TBL_OLD);
        write(dir, "crates/old/src/lib.rs", "");
        write(dir, "crates/bare/Cargo.toml", TBL_BARE);
        write(dir, "crates/bare/src/lib.rs", "");
    })
}

/// Commits `text` as `path` and records `what` in `missed` unless the check gives the build-input
/// outcome naming `path`; the commit is dropped afterwards.
fn probe(dir: &Path, path: &str, text: &str, what: &str, missed: &mut Vec<String>) {
    write(dir, path, text);
    commit(dir, &format!("ABC-1: {what}"));
    let (code, out) = check_env(dir, &[]);
    let want = format!(
        "step 1: unverified: build-input-changed: {path} at {}",
        head7(dir)
    );
    if code != 1 || !out.lines().any(|l| l == want) {
        missed.push(format!("{path}: {what}"));
    }
    git(dir, &["reset", "-q", "--hard", "HEAD~1"]);
}

#[test]
fn patch_profile_features_lints_and_edition_are_unverified() {
    let (repo, _scripts, dumps) = table_repo();
    let dir = repo.path();
    let (root, tiny, old, bare) = (
        "Cargo.toml",
        DEP_MEMBER,
        "crates/old/Cargo.toml",
        "crates/bare/Cargo.toml",
    );
    // Each case edits `from` to `to` in `path` and expects the build-input outcome naming it.
    let mut cases: Vec<(&str, &str, &str)> = Vec::new();
    let mut case = |path: &'static str, from: &'static str, to: &'static str| {
        cases.push((path, from, to));
    };
    // `[patch]`: a key changed, added and deleted; a table added and deleted; a URL table.
    case(
        root,
        "pa = { path = \"libs/pa\" }",
        "pa = { path = \"libs/x\" }",
    );
    case(
        root,
        "pa2 = { path = \"libs/pa2\" }\n",
        "pa2 = { path = \"libs/pa2\" }\npa3 = \"1\"\n",
    );
    case(root, "pa2 = { path = \"libs/pa2\" }\n", "");
    case(
        root,
        "pb = { path = \"libs/pb\" }",
        "pb = { path = \"libs/other\" }",
    );
    case(
        root,
        "pb = { path = \"libs/pb\" }\n",
        "pb = { path = \"libs/pb\" }\npb2 = \"1\"\n",
    );
    case(
        root,
        "[patch.\"https://example.invalid/reg\"]\npb = { path = \"libs/pb\" }\n\n",
        "",
    );
    case(
        root,
        "[replace]\n",
        "[patch.\"https://example.invalid/new\"]\npn = \"1\"\n\n[replace]\n",
    );
    case(
        root,
        "[patch.crates-io]\npa = { path = \"libs/pa\" }\npa2 = { path = \"libs/pa2\" }\n\n",
        "",
    );
    // `[replace]`.
    case(root, "{ path = \"libs/pc\" }", "{ path = \"libs/pd\" }");
    case(
        root,
        "[replace]\n\"pc:1.0.0\" = { path = \"libs/pc\" }\n",
        "[replace]\n\"pc:1.0.0\" = { path = \"libs/pc\" }\n\"pe:1.0.0\" = { path = \"libs/pe\" }\n",
    );
    case(
        root,
        "[replace]\n\"pc:1.0.0\" = { path = \"libs/pc\" }\n\n",
        "",
    );
    // A `[patch]` in a member manifest: cargo ignores it, the check still counts it.
    case(
        tiny,
        "pm = { path = \"../../libs/pm\" }",
        "pm = { path = \"../../libs/other\" }",
    );
    case(
        tiny,
        "[patch.crates-io]\npm = { path = \"../../libs/pm\" }\n\n",
        "",
    );
    case(
        bare,
        "version = \"0.1.0\"\n",
        "version = \"0.1.0\"\n\n[patch.crates-io]\npx = \"1\"\n",
    );
    // `[profile]`: `[profile.test]`, a build override, a new profile, a deleted one, a member's.
    case(root, "debug-assertions = true", "debug-assertions = false");
    case(root, "overflow-checks = true\n", "");
    case(
        root,
        "overflow-checks = true\n",
        "overflow-checks = true\nlto = true\n",
    );
    case(
        root,
        "[profile.dev.build-override]\nopt-level = 1\n",
        "[profile.dev.build-override]\nopt-level = 3\n",
    );
    case(root, "\n[profile.dev.build-override]\nopt-level = 1\n", "");
    case(
        root,
        "[profile.test]\ndebug-assertions = true\noverflow-checks = true\n\n",
        "",
    );
    case(
        root,
        "[profile.dev]\nopt-level = 0\n",
        "[profile.dev]\nopt-level = 0\n\n[profile.bench]\nlto = true\n",
    );
    case(root, "[profile.dev]\nopt-level = 0\n\n", "");
    case(tiny, "lto = false", "lto = true");
    case(
        bare,
        "version = \"0.1.0\"\n",
        "version = \"0.1.0\"\n\n[profile.test]\nopt-level = 3\n",
    );
    // `[features]`: a feature added, changed and deleted; the table added and deleted.
    case(root, "f2 = [\"f1\"]\n", "f2 = [\"f1\"]\nf3 = []\n");
    case(root, "f2 = [\"f1\"]\n", "f2 = []\n");
    case(root, "f2 = [\"f1\"]\n", "");
    case(root, "[features]\nf1 = []\nf2 = [\"f1\"]\n\n", "");
    case(tiny, "g = [\"f\"]\n", "");
    case(
        bare,
        "version = \"0.1.0\"\n",
        "version = \"0.1.0\"\n\n[features]\nz = []\n",
    );
    // `[lints]` and `[workspace.lints]`.
    case(
        root,
        "[lints.rust]\nunused = \"warn\"\n",
        "[lints.rust]\nunused = \"allow\"\n",
    );
    case(root, "[lints.rust]\nunused = \"warn\"\n\n", "");
    case(tiny, "workspace = true", "workspace = false");
    case(tiny, "[lints]\nworkspace = true\n\n", "");
    case(
        bare,
        "version = \"0.1.0\"\n",
        "version = \"0.1.0\"\n\n[lints.clippy]\nall = \"allow\"\n",
    );
    case(root, "dead_code = \"warn\"", "dead_code = \"allow\"");
    case(root, "dead_code = \"warn\"\n", "");
    case(
        root,
        "dead_code = \"warn\"\n",
        "dead_code = \"warn\"\n\n[workspace.lints.clippy]\nall = \"warn\"\n",
    );
    case(
        root,
        "[workspace.lints.rust]\nunused = \"warn\"\ndead_code = \"warn\"\n\n",
        "",
    );
    case(
        tiny,
        "[lints]\nworkspace = true\n",
        "[lints]\nworkspace = true\n\n[workspace.lints.rust]\nunused = \"allow\"\n",
    );
    // `edition` of `[package]`, `[project]` and `[workspace.package]`.
    case(root, "edition = \"2021\"", "edition = \"2015\"");
    case(root, "edition = \"2021\"\n", "");
    case(tiny, "edition = \"2021\"", "edition.workspace = true");
    case(tiny, "edition = \"2021\"", "edition = \"2018\"");
    case(old, "edition = \"2015\"", "edition = \"2018\"");
    case(old, "edition = \"2015\"\n", "");
    case(
        bare,
        "version = \"0.1.0\"\n",
        "version = \"0.1.0\"\nedition = \"2021\"\n",
    );
    case(
        root,
        "[workspace.package]\nedition = \"2018\"",
        "[workspace.package]\nedition = \"2015\"",
    );
    case(
        root,
        "[workspace.package]\nedition = \"2018\"\n",
        "[workspace.package]\n",
    );
    case(
        tiny,
        "[features]",
        "[workspace.package]\nedition = \"2021\"\n\n[features]",
    );
    let mut missed = Vec::new();
    for (path, from, to) in cases {
        let old = read(dir, path);
        assert!(old.contains(from), "{path} has no {from:?}");
        probe(
            dir,
            path,
            &old.replacen(from, to, 1),
            &format!("{from:?} -> {to:?}"),
            &mut missed,
        );
    }
    assert!(
        missed.is_empty(),
        "no build-input outcome for:\n{}",
        missed.join("\n")
    );
    assert_eq!(std::fs::read_dir(&dumps).unwrap().count(), 0);
}

#[test]
fn green_adding_a_dev_dependency_is_unverified() {
    let (repo, _scripts, dumps) = dep_repo();
    let dir = repo.path();
    let m = DEP_MEMBER;
    let base = read(dir, m);
    let mut missed = Vec::new();
    // An entry without a source that a non-RED commit adds to a `dev-dependencies` table.
    let dev = "devdep = \"1\"\n";
    for entry in [
        "newdev = \"1\"\n",
        "newdev = { version = \"1\" }\n",
        "newdev = { version = \"1\", features = [\"f\"], default-features = false }\n",
        "newdev = { workspace = true }\n",
        "newdev.workspace = true\n",
        "newdev.version = \"1\"\n",
    ] {
        let text = base.replacen(dev, &format!("{dev}{entry}"), 1);
        probe(dir, m, &text, entry, &mut missed);
    }
    for table in [
        "[dev-dependencies.newdev]\nversion = \"1\"\n",
        "[dev_dependencies]\nnewdev = \"1\"\n",
        "[target.'cfg(unix)'.dev-dependencies]\nnewdev = \"1\"\n",
        "[target.\"cfg(unix)\".dev-dependencies]\nnewdev = \"1\"\n",
        "[target.x86_64-unknown-linux-gnu.dev-dependencies]\nnewdev = \"1\"\n",
        "[target.'cfg(unix)'.dev_dependencies]\nnewdev = \"1\"\n",
        "[target.'cfg(unix)'.dev-dependencies.newdev]\nversion = \"1\"\n",
    ] {
        probe(dir, m, &format!("{base}\n{table}"), table, &mut missed);
    }
    // A dependency moved from `[dependencies]` to `[dev-dependencies]` is a new dev-dependency.
    let moved =
        base.replacen("plain = \"1\"\n", "", 1)
            .replacen(dev, &format!("{dev}plain = \"1\"\n"), 1);
    probe(dir, m, &moved, "moved to dev-dependencies", &mut missed);
    // An existing dev entry whose source stays: a version bump, `features`, another key, in a
    // target table, under the other spelling (Open question 8). A move between the spellings with
    // an equal value is no change.
    let target = "[target.'cfg(unix)'.dev-dependencies]\ntd = \"1\"\n";
    for (from, to) in [
        (dev, "devdep = \"2\"\n"),
        (dev, "devdep = { version = \"2\", features = [\"f\"] }\n"),
        (
            dev,
            "devdep = { version = \"1\", default-features = false }\n",
        ),
        (dev, "devdep = { version = \"1\", optional = true }\n"),
    ] {
        let text = base.replacen(from, to, 1);
        probe(dir, m, &text, &format!("changed {to}"), &mut missed);
    }
    // A target table that exists before the ticket: its own repository, since the first commit
    // that adds a dev entry would be the one the check names.
    let with_target = format!("{DEP_BASE}\n{target}");
    let (repo2, _scripts2, dumps2) = build_input_repo(|d| {
        write(
            d,
            "Cargo.toml",
            "[package]\nname = \"rootpkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
             [workspace]\nmembers = [\"crates/tiny\"]\n",
        );
        write(d, "src/lib.rs", "");
        write(d, DEP_MEMBER, &with_target);
        write(d, "crates/tiny/src/lib.rs", "");
    });
    let dir2 = repo2.path();
    for to in [
        "td = { version = \"1\", features = [\"f\"] }\n",
        "td = \"2\"\n",
    ] {
        let text = with_target.replacen("td = \"1\"\n", to, 1);
        probe(dir2, m, &text, &format!("changed target {to}"), &mut missed);
    }
    assert_eq!(std::fs::read_dir(&dumps2).unwrap().count(), 0);
    // The root manifest and the manifest of another member.
    for path in ["Cargo.toml", "libs/a/Cargo.toml"] {
        let old = read(dir, path);
        let text = format!("{old}\n[dev-dependencies]\nnewdev = \"1\"\n");
        probe(
            dir,
            path,
            &text,
            "added dev-dependencies table",
            &mut missed,
        );
    }
    assert!(
        missed.is_empty(),
        "no build-input outcome for:\n{}",
        missed.join("\n")
    );
    assert_eq!(std::fs::read_dir(&dumps).unwrap().count(), 0);
}

#[test]
fn build_input_reading_fails_closed() {
    // A manifest that does not parse hides its `build` key: a change to a file next to it counts
    // as a build-input change and names that file. A change deeper in the crate does not.
    let member = "crates/tiny/Cargo.toml";
    let (repo, _scripts, dumps) = build_input_repo(|d| {
        write(d, member, "[package\n");
        write(d, "crates/tiny/gen.rs", "fn main() {}\n");
    });
    let dir = repo.path();
    write(dir, "crates/tiny/gen.rs", "fn main() { /* edited */ }\n");
    changed_case(
        dir,
        &dumps,
        "file next to a broken manifest",
        "crates/tiny/gen.rs",
    );
}

// ---- STP-6 AC-3, AC-4, AC-5, AC-12: helpers, included files, interleaved REDs ----

#[test]
fn helper_change_is_unverified() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        write(dir, "crates/tiny/tests/common/mod.rs", "pub fn one() {}\n");
        write(dir, "crates/tiny/tests/helper.rs", "pub fn help() {}\n");
        write(dir, "crates/tiny/tests/a/b/c.rs", "pub fn deep() {}\n");
    });
    let dir = repo.path();
    // Changed at any depth, added, deleted and renamed.
    for path in [
        "crates/tiny/tests/common/mod.rs",
        "crates/tiny/tests/helper.rs",
        "crates/tiny/tests/a/b/c.rs",
    ] {
        write(dir, path, "pub fn changed() {}\n");
        changed_case(dir, &dumps, path, path);
    }
    write(
        dir,
        "crates/tiny/tests/sub/new_helper.rs",
        "pub fn added() {}\n",
    );
    changed_case(
        dir,
        &dumps,
        "added helper",
        "crates/tiny/tests/sub/new_helper.rs",
    );
    git(dir, &["rm", "-q", "crates/tiny/tests/helper.rs"]);
    changed_case(dir, &dumps, "deleted helper", "crates/tiny/tests/helper.rs");
    git(
        dir,
        &[
            "mv",
            "crates/tiny/tests/common/mod.rs",
            "crates/tiny/tests/common/other.rs",
        ],
    );
    changed_case(
        dir,
        &dumps,
        "renamed helper",
        "crates/tiny/tests/common/mod.rs",
    );
    // Not helpers: a file that holds a step test, and a `tests` folder below `src`.
    add_test(dir, "basic", "extra", "assert!(true);");
    write(dir, "crates/tiny/src/tests/mod.rs", "// unit tests\n");
    commit(dir, "ABC-1: another test and a source folder");
    let (_, text) = check_env(dir, &[]);
    assert!(!text.contains("build-input"), "{text}");
}

#[test]
fn included_test_data_change_is_unverified() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        for name in [
            "plain",
            "commented",
            "raw",
            "base",
            "helper",
            "other",
            "late",
            "spaced",
        ] {
            write(dir, &format!("crates/tiny/data/{name}.txt"), "data\n");
        }
        let old = read(dir, "crates/tiny/tests/basic.rs");
        write(
            dir,
            "crates/tiny/tests/basic.rs",
            &format!(
                "{old}\nconst _A: &str = include_str!(\"../data/plain.txt\");\n\
                 // include_bytes!(\"../data/commented.txt\")\n\
                 const _B: &[u8] = std::include_bytes!( r#\"./../data/raw.txt\"# );\n\
                 const _C: &str = include_str!(\"../data/base.txt\");\n\
                 const _D: &str = include_str! (\n    \"../data/spaced.txt\"\n);\n"
            ),
        );
        write(
            dir,
            "crates/tiny/tests/common/mod.rs",
            "pub const H: &str = include_str!(\"../../data/helper.txt\");\n",
        );
    });
    let dir = repo.path();
    // A literal in a step test file or a helper, plain, raw, in a comment, over several lines.
    for name in ["plain", "commented", "raw", "helper", "spaced"] {
        let path = format!("crates/tiny/data/{name}.txt");
        write(dir, &path, "changed\n");
        changed_case(dir, &dumps, name, &path);
    }
    // The relation at the range's base: the include is gone in the same commit.
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "const _C: &str = include_str!(\"../data/base.txt\");\n",
        "",
    );
    write(dir, "crates/tiny/data/base.txt", "changed\n");
    changed_case(dir, &dumps, "at the base", "crates/tiny/data/base.txt");
    // The relation at HEAD: the include comes in the same commit.
    let old = read(dir, "crates/tiny/tests/basic.rs");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        &format!("{old}\nconst _E: &str = include_str!(\"../data/late.txt\");\n"),
    );
    write(dir, "crates/tiny/data/late.txt", "changed\n");
    changed_case(dir, &dumps, "at HEAD", "crates/tiny/data/late.txt");
    // A file that nothing includes is no build input.
    write(dir, "crates/tiny/data/other.txt", "changed\n");
    commit(dir, "ABC-1: data that no test includes");
    let (_, text) = check_env(dir, &[]);
    assert!(!text.contains("build-input"), "{text}");
}

#[test]
fn red_changing_an_included_file_changes_code() {
    let (repo, _scripts, _dumps) = build_input_repo(|dir| {
        // Not compiled: the text search reads any `.rs` file outside `crates/*/tests/`.
        write(
            dir,
            "crates/tiny/src/seed.rs",
            &format!(
                "pub const SEED: &str = include_str!(\"../tests/data/seed.txt\");\n\
                 // include_str!(\"../../../docs/comment.md\")\n"
            ),
        );
        write(dir, "crates/tiny/tests/data/seed.txt", "seed\n");
        write(dir, "docs/comment.md", "comment\n");
    });
    let dir = repo.path();
    let lib = "crates/tiny/src/lib.rs";
    let include =
        |name: &str| format!("\npub const _X: &str = include_str!(\"../../../docs/{name}.md\");\n");
    // The RED changes a file that the library includes at its parent, or in a comment.
    for (what, path) in [
        ("at the parent", "crates/tiny/tests/data/seed.txt"),
        ("in a comment", "docs/comment.md"),
    ] {
        add_test(dir, "basic", "second", "assert!(true);");
        write(dir, path, "changed\n");
        commit(dir, "ABC-1 step 2 RED: a changed data file");
        commit(dir, "ABC-1 step 2 GREEN: code");
        let (_, text) = check_env(dir, &[]);
        assert!(
            text.lines()
                .any(|l| l == format!("step 2: red-changes-code: {path}")),
            "{what}: {text}"
        );
        git(dir, &["reset", "-q", "--hard", "HEAD~2"]);
    }
    // The include comes with a later GREEN, or with a later commit that is neither.
    for (what, name, in_green) in [("later GREEN", "later", true), ("HEAD", "head", false)] {
        add_test(dir, "basic", "second", "assert!(true);");
        write(dir, &format!("docs/{name}.md"), "text\n");
        commit(dir, "ABC-1 step 2 RED: a new document");
        let old = read(dir, lib);
        if in_green {
            write(dir, lib, &format!("{old}{}", include(name)));
        }
        commit(dir, "ABC-1 step 2 GREEN: code");
        if !in_green {
            write(dir, lib, &format!("{old}{}", include(name)));
            commit(dir, "ABC-1: use the document");
        }
        let (_, text) = check_env(dir, &[]);
        assert!(
            text.lines()
                .any(|l| l == format!("step 2: red-changes-code: docs/{name}.md")),
            "{what}: {text}"
        );
        git(
            dir,
            &[
                "reset",
                "-q",
                "--hard",
                if in_green { "HEAD~2" } else { "HEAD~3" },
            ],
        );
    }
    // A file that no source file includes stays data.
    add_test(dir, "basic", "second", "assert!(true);");
    write(dir, "docs/free.md", "free\n");
    commit(dir, "ABC-1 step 2 RED: a free document");
    commit(dir, "ABC-1 step 2 GREEN: code");
    let (_, text) = check_env(dir, &[]);
    assert_ne!(outcome(&text, "step 2"), "red-changes-code", "{text}");
}

#[test]
fn interleaved_red_is_unverified() {
    let repo = cargo_repo();
    let dir = repo.path();
    with_wrong_triple(dir);
    add_test(dir, "basic", "triples", "assert_eq!(tiny::triple(2), 6);");
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    add_test(dir, "basic", "halves", "assert_eq!(tiny::half(8), 4);");
    commit(dir, "ABC-1 step 2 RED: half is missing");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    let lib = read(dir, "crates/tiny/src/lib.rs");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{lib}\npub fn half(x: u32) -> u32 {{\n    x / 2\n}}\n"),
    );
    commit(dir, "ABC-1 step 2 GREEN: half");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    assert!(
        text.lines()
            .any(|l| l == "step 1: unverified: interleaved: step 2"),
        "{text}"
    );
    assert_eq!(outcome(&text, "step 2"), "pass", "{text}");
    // STP-4's history outcomes come first.
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "assert_eq!(tiny::triple(2), 6);",
        "assert_eq!(tiny::triple(2), 3 + 3);",
    );
    commit(dir, "ABC-1: edits the first step's test");
    let (_, text) = check(dir);
    assert_eq!(outcome(&text, "step 1"), "tests-changed", "{text}");
}

#[test]
fn helper_turned_step_file_stays_protected() {
    // D4-2: a RED adds a test to `tests/common/mod.rs`, so the file holds a step test and is no
    // longer a helper. A later GREEN edits a non-test function of that file.
    let repo = cargo_repo();
    let dir = repo.path();
    write(
        dir,
        "crates/tiny/tests/common/mod.rs",
        "pub fn one() -> u32 {\n    1\n}\n",
    );
    edit(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]",
        "mod common;\n\n#[test]",
    );
    commit(dir, "setup: a shared test module");
    with_wrong_triple(dir);
    add_test(dir, "basic", "triples", "assert_eq!(tiny::triple(2), 6);");
    let old = read(dir, "crates/tiny/tests/common/mod.rs");
    write(
        dir,
        "crates/tiny/tests/common/mod.rs",
        &format!("{old}\n#[test]\nfn trivial() {{\n    assert!(true);\n}}\n"),
    );
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    fix_triple(dir);
    edit(dir, "crates/tiny/tests/common/mod.rs", "    1\n", "    2\n");
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    assert_ne!(outcome(&text, "step 1"), "pass", "{text}");
    // The code gives the build-input outcome: the step test list does not make the file a step
    // file, so it stays a helper and the GREEN edit counts as a helper change.
    assert!(
        text.contains(
            "step 1: unverified: build-input-changed: crates/tiny/tests/common/mod.rs at "
        ),
        "{text}"
    );
}

#[test]
fn include_reading_fails_closed() {
    // D4-5: a `.rs` file that no commit of the ticket changes is read for its includes at every
    // commit; when git cannot read it, the check fails and does not skip the file.
    let (repo, _scripts, _dumps) = build_input_repo(|dir| {
        write(dir, "crates/tiny/src/extra.rs", "pub const X: u32 = 7;\n");
    });
    let dir = repo.path();
    let id = git(dir, &["rev-parse", "HEAD:crates/tiny/src/extra.rs"])
        .trim()
        .to_string();
    let object = dir.join(".git/objects").join(&id[..2]).join(&id[2..]);
    let mut perms = std::fs::metadata(&object).unwrap().permissions();
    perms.set_readonly(false);
    std::fs::set_permissions(&object, perms).unwrap();
    std::fs::write(&object, b"not a git object").unwrap();
    let (code, text) = check_env(dir, &[]);
    assert_ne!(code, 0, "{text}");
    assert!(!text.lines().any(|l| l == "step 1: pass"), "{text}");
}

#[test]
fn interleaving_with_three_steps() {
    let repo = cargo_repo();
    let dir = repo.path();
    with_wrong_triple(dir);
    add_test(dir, "basic", "triples", "assert_eq!(tiny::triple(2), 6);");
    commit(dir, "ABC-1 step 1 RED: triple is wrong");
    add_test(dir, "second", "halves", "assert_eq!(tiny::half(8), 4);");
    commit(dir, "ABC-1 step 2 RED: half is missing");
    add_test(dir, "third", "quarters", "assert_eq!(tiny::quarter(8), 2);");
    commit(dir, "ABC-1 step 3 RED: quarter is missing");
    let lib = read(dir, "crates/tiny/src/lib.rs");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{lib}\npub fn quarter(x: u32) -> u32 {{\n    x / 4\n}}\n"),
    );
    commit(dir, "ABC-1 step 3 GREEN: quarter");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    let lib = read(dir, "crates/tiny/src/lib.rs");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{lib}\npub fn half(x: u32) -> u32 {{\n    x / 2\n}}\n"),
    );
    commit(dir, "ABC-1 step 2 GREEN: half");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    // Two REDs lie inside step 1: the earliest is named.
    assert!(
        text.lines()
            .any(|l| l == "step 1: unverified: interleaved: step 2"),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|l| l == "step 2: unverified: interleaved: step 3"),
        "{text}"
    );
    // A step with no RED inside stays `pass`.
    assert_eq!(outcome(&text, "step 3"), "pass", "{text}");
    // A duplicate label gives `duplicate`, not `interleaved`.
    add_test(dir, "basic", "again", "assert!(true);");
    commit(dir, "ABC-1 step 2 RED: again");
    let (_, text) = check(dir);
    assert_eq!(outcome(&text, "step 2"), "duplicate", "{text}");
    assert!(!text.contains("step 2: unverified"), "{text}");
}

#[test]
fn include_escapes_are_decoded() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        for name in ["x", "y", "z", "w", "v"] {
            write(dir, &format!("crates/tiny/data/{name}.txt"), "data\n");
        }
        let old = read(dir, "crates/tiny/tests/basic.rs");
        write(
            dir,
            "crates/tiny/tests/basic.rs",
            &format!(
                "{old}\nconst _A: &str = include_str!(\"\\x2e./data/x.txt\");\n\
                 const _B: &str = include_str!(\"..\\u{{2f}}data/y.txt\");\n\
                 const _C: &str = include_str!(\"../data/\\u{{7a}}.txt\");\n\
                 const _D: &str = include_str!(\"../data/\\\n        w.txt\");\n\
                 const _E: &str = include_str!(\"../d\\x61ta/v.txt\");\n"
            ),
        );
    });
    let dir = repo.path();
    // Hex, Unicode and line-continuation escapes name the included file.
    for name in ["x", "y", "z", "w", "v"] {
        let path = format!("crates/tiny/data/{name}.txt");
        write(dir, &path, "changed\n");
        changed_case(dir, &dumps, name, &path);
    }
    // A literal that cannot be decoded counts as a change of its includer.
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        let old = read(dir, "crates/tiny/tests/basic.rs");
        write(
            dir,
            "crates/tiny/tests/basic.rs",
            &format!("{old}\nconst _A: &str = include_str!(\"../data/\\q.txt\");\n"),
        );
    });
    let dir = repo.path();
    let old = read(dir, "crates/tiny/tests/basic.rs");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        &format!("{old}// edited\n"),
    );
    changed_case(
        dir,
        &dumps,
        "undecodable literal",
        "crates/tiny/tests/basic.rs",
    );
}

#[test]
fn include_seen_in_a_middle_commit() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        write(dir, "crates/tiny/data/mid.txt", "data\n");
    });
    let dir = repo.path();
    let include = "const _M: &str = include_str!(\"../data/mid.txt\");\n";
    let old = read(dir, "crates/tiny/tests/basic.rs");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        &format!("{old}\n{include}"),
    );
    commit(dir, "ABC-1: adds an include");
    // AC-17 (step 9a): adding the include changes the step file's text outside its tests, which is caught
    // first, at the commit that adds it.
    let added = head7(dir);
    write(dir, "crates/tiny/data/mid.txt", "changed\n");
    commit(dir, "ABC-1: changes the data");
    edit(dir, "crates/tiny/tests/basic.rs", include, "");
    commit(dir, "ABC-1: removes the include");
    expect_changed(
        dir,
        &dumps,
        "middle commit",
        "crates/tiny/tests/basic.rs",
        &added,
    );
}

#[test]
fn range_starts_after_the_base() {
    /// Sets one field of the ticket's `state.json`.
    fn set_state(dir: &Path, field: &str, value: serde_json::Value) {
        let mut state = common::state_json(dir, "ABC-1");
        state[field] = value;
        write(
            dir,
            ".stapel/tickets/ABC-1/state.json",
            &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
        );
    }
    fn head(dir: &Path) -> String {
        git(dir, &["rev-parse", "HEAD"]).trim().to_string()
    }

    // An unkeyed commit after `base`, before the first keyed commit, is inside the range.
    let repo = cargo_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let dumps = scripts.path().join("dumps");
    set_state(dir, "base", serde_json::json!(head(dir)));
    write(dir, ".cargo/config.toml", "");
    commit(dir, "fix typo");
    let unkeyed = head7(dir);
    add_step_one(dir);
    let fake = recording_cargo(scripts.path(), &dumps);
    set_cargo_key(dir, &fake);
    expect_changed(dir, &dumps, "after base", ".cargo/config.toml", &unkeyed);

    // A keyed commit at `base` is outside the range.
    let repo = cargo_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let dumps = scripts.path().join("dumps");
    write(dir, ".cargo/config.toml", "");
    commit(dir, "ABC-1: early config");
    set_state(dir, "base", serde_json::json!(head(dir)));
    commit(dir, "ABC-1: records the base");
    add_step_one(dir);
    let fake = recording_cargo(scripts.path(), &dumps);
    set_cargo_key(dir, &fake);
    let (_, text) = check_env(dir, &[]);
    assert!(!text.contains("build-input-changed"), "{text}");

    // A base that is not a full id, is unknown, or is off the first-parent line: exit 2 naming it.
    let side = {
        git(dir, &["checkout", "-q", "-b", "side"]);
        commit(dir, "side work");
        let side = head(dir);
        git(dir, &["checkout", "-q", "-"]);
        git(
            dir,
            &[
                "-c",
                "user.name=test-user",
                "-c",
                "user.email=test-user.invalid",
                "merge",
                "-q",
                "--no-ff",
                "-m",
                "ABC-1: merge",
                "side",
            ],
        );
        side
    };
    let full = head(dir);
    for (what, bad) in [
        ("short id", full[..12].to_string()),
        ("not hex", "x".repeat(40)),
        ("unknown", "0".repeat(40)),
        ("second parent", side),
        ("empty", String::new()),
    ] {
        set_state(dir, "base", serde_json::json!(bad));
        commit(dir, "ABC-1: bad base");
        let (code, text) = check_env(dir, &[]);
        assert_eq!(code, 2, "{what}: {text}");
        assert!(text.contains(&format!("base {bad}")), "{what}: {text}");
    }
}

#[test]
fn closed_ticket_range_ends_at_its_last_commit() {
    let (repo, _scripts, _dumps) = build_input_repo(|_| {});
    let dir = repo.path();
    let mut state = common::state_json(dir, "ABC-1");
    state["closed"] =
        serde_json::json!({"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"});
    write(
        dir,
        ".stapel/tickets/ABC-1/state.json",
        &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
    );
    commit(dir, "ABC-1: close");
    write(dir, ".cargo/config.toml", "");
    commit(dir, "later: config after the close");
    let (_, text) = check_env(dir, &[]);
    assert!(!text.contains("build-input-changed"), "{text}");
}

#[test]
fn range_edges() {
    fn set_state(dir: &Path, field: &str, value: serde_json::Value) {
        let mut state = common::state_json(dir, "ABC-1");
        state[field] = value;
        write(
            dir,
            ".stapel/tickets/ABC-1/state.json",
            &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
        );
    }
    fn head(dir: &Path) -> String {
        git(dir, &["rev-parse", "HEAD"]).trim().to_string()
    }
    fn fresh() -> (TempDir, TempDir, std::path::PathBuf) {
        let repo = cargo_repo();
        let dir = repo.path();
        let scripts = tempfile::tempdir().unwrap();
        let dumps = scripts.path().join("dumps");
        add_step_one(dir);
        let fake = recording_cargo(scripts.path(), &dumps);
        set_cargo_key(dir, &fake);
        (repo, scripts, dumps)
    }

    // Keys `ABC-1` and `ABC-10` in one history: `ABC-10:` commits are not commits of `ABC-1`.
    let (repo, _scripts, _dumps) = fresh();
    let dir = repo.path();
    set_state(
        dir,
        "closed",
        serde_json::json!({"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"}),
    );
    commit(dir, "ABC-1: close");
    write(dir, ".cargo/config.toml", "");
    commit(dir, "ABC-10: config of another ticket");
    let (_, text) = check_env(dir, &[]);
    assert!(!text.contains("build-input-changed"), "prefix key: {text}");

    // A keyed commit of another ticket before the first `ABC-1` commit is outside the range.
    let repo = cargo_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let dumps = scripts.path().join("dumps");
    write(dir, ".cargo/config.toml", "");
    commit(dir, "ABC-10: early config");
    add_step_one(dir);
    let fake = recording_cargo(scripts.path(), &dumps);
    set_cargo_key(dir, &fake);
    let (_, text) = check_env(dir, &[]);
    assert!(
        !text.contains("build-input-changed"),
        "early prefix: {text}"
    );

    // A closed ticket's range ends at its last commit: a later commit of another key is outside.
    let (repo, _scripts, _dumps) = fresh();
    let dir = repo.path();
    set_state(
        dir,
        "closed",
        serde_json::json!({"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"}),
    );
    commit(dir, "ABC-1: close");
    write(dir, ".cargo/config.toml", "");
    commit(dir, "XYZ-2: after the close");
    let (_, text) = check_env(dir, &[]);
    assert!(!text.contains("build-input-changed"), "after close: {text}");

    // `base` equal to HEAD: the range is empty.
    let (repo, _scripts, _dumps) = fresh();
    let dir = repo.path();
    write(dir, ".cargo/config.toml", "");
    commit(dir, "ABC-1: config");
    set_state(dir, "base", serde_json::json!(head(dir)));
    let (_, text) = check_env(dir, &[]);
    assert!(
        !text.contains("build-input-changed"),
        "base at HEAD: {text}"
    );
    assert!(!text.contains("base "), "base at HEAD: {text}");

    // A merge commit in the range: only the first-parent line counts.
    let (repo, _scripts, dumps) = fresh();
    let dir = repo.path();
    git(dir, &["checkout", "-q", "-b", "side"]);
    write(dir, ".cargo/config.toml", "");
    commit(dir, "side work");
    let side = head7(dir);
    git(dir, &["checkout", "-q", "-"]);
    git(
        dir,
        &[
            "-c",
            "user.name=test-user",
            "-c",
            "user.email=test-user.invalid",
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "ABC-1: merge",
            "side",
        ],
    );
    let merge = head7(dir);
    let text = expect_changed(dir, &dumps, "merge", ".cargo/config.toml", &merge);
    assert!(!text.contains(&side), "merge: {text}");
}

#[test]
fn bad_base_is_refused_exactly() {
    fn head(dir: &Path) -> String {
        git(dir, &["rev-parse", "HEAD"]).trim().to_string()
    }
    let repo = cargo_repo();
    let dir = repo.path();
    add_step_one(dir);
    git(dir, &["checkout", "-q", "-b", "side"]);
    commit(dir, "side work");
    let side = head(dir);
    git(dir, &["checkout", "-q", "-"]);
    git(
        dir,
        &[
            "-c",
            "user.name=test-user",
            "-c",
            "user.email=test-user.invalid",
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "ABC-1: merge",
            "side",
        ],
    );
    let full = head(dir);
    let runs = dir.join(".stapel/tickets/ABC-1/runs.jsonl");
    for (what, bad) in [
        ("empty", String::new()),
        ("short id", full[..12].to_string()),
        ("uppercase", full.to_uppercase()),
        ("off the first-parent line", side),
    ] {
        let mut state = common::state_json(dir, "ABC-1");
        state["base"] = serde_json::json!(bad);
        write(
            dir,
            ".stapel/tickets/ABC-1/state.json",
            &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
        );
        commit(dir, "ABC-1: bad base");
        let before = std::fs::read_to_string(&runs).ok();
        let (code, text) = check_env(dir, &[]);
        assert_eq!(code, 2, "{what}: {text}");
        assert_eq!(
            text.trim_end(),
            format!(
                "stapel: state.json has base {bad}, which is not a full commit id on the first-parent history of HEAD"
            ),
            "{what}"
        );
        assert_eq!(std::fs::read_to_string(&runs).ok(), before, "{what}");
    }
}

#[test]
fn closed_ticket_is_checked_at_its_last_commit() {
    // One history: a golden file read by the step test, the ticket's close commit when `closed`,
    // then a commit of another ticket that changes the golden file.
    fn history(closed: bool) -> (TempDir, String) {
        let repo = cargo_repo();
        let dir = repo.path();
        write(dir, "crates/tiny/tests/golden/out.txt", "four\n");
        commit(dir, "setup: a golden file before the ticket");
        add_test(
            dir,
            "golden",
            "renders",
            "assert_eq!(tiny::render(), include_str!(\"golden/out.txt\"));",
        );
        commit(dir, "ABC-1 step 1 RED: compare with the golden file");
        let lib = read(dir, "crates/tiny/src/lib.rs");
        write(
            dir,
            "crates/tiny/src/lib.rs",
            &format!("{lib}\npub fn render() -> &'static str {{\n    \"four\\n\"\n}}\n"),
        );
        commit(dir, "ABC-1 step 1 GREEN: render");
        if closed {
            let mut state = common::state_json(dir, "ABC-1");
            state["closed"] = serde_json::json!(
                {"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"}
            );
            write(
                dir,
                ".stapel/tickets/ABC-1/state.json",
                &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
            );
            commit(dir, "ABC-1: close");
        }
        let end = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
        write(dir, "crates/tiny/tests/golden/out.txt", "four\nmore\n");
        commit(dir, "XYZ-2: another ticket changes the golden file");
        (repo, end)
    }

    let (repo, end) = history(true);
    let dir = repo.path();
    let (code, text) = check_with(dir, Cargo::Real);
    assert_eq!(code, 0, "{text}");
    let first: Vec<&str> = text.lines().take(5).collect();
    assert_eq!(
        first[0], "spec: docs/spec: clean, 0 capabilities, 0 requirements",
        "{text}"
    );
    assert!(first[1].starts_with("copy: "), "{text}");
    assert!(first[2].starts_with("clean: "), "{text}");
    assert!(first[3].starts_with("cargo slot: waited "), "{text}");
    assert_eq!(
        first[4],
        format!("ticket: ABC-1 at {} (closed)", &end[..7]),
        "{text}"
    );
    assert_eq!(outcome(&text, "step 1"), "pass", "{text}");
    let record = &run_records(dir)[0];
    assert_eq!(record["end"], end.as_str(), "{record}");
    assert_eq!(
        record["head"],
        git(dir, &["rev-parse", "HEAD"]).trim(),
        "{record}"
    );

    let (repo, _) = history(false);
    let dir = repo.path();
    let (code, text) = check_with(dir, Cargo::Real);
    assert_eq!(code, 1, "{text}");
    let first: Vec<&str> = text.lines().take(5).collect();
    assert_eq!(
        first[0], "spec: docs/spec: clean, 0 capabilities, 0 requirements",
        "{text}"
    );
    assert!(first[1].starts_with("copy: "), "{text}");
    assert!(first[2].starts_with("clean: "), "{text}");
    assert!(first[3].starts_with("cargo slot: waited "), "{text}");
    assert_eq!(
        first[4],
        format!("ticket: ABC-1 at {}", short_head(dir)),
        "{text}"
    );
    assert_eq!(outcome(&text, "step 1"), "tests-changed", "{text}");
    assert!(run_records(dir)[0].get("end").is_none());
}

// ---- STP-6 AC-17, AC-18: step file helper text, later RED ----

#[test]
fn step_file_helper_text_is_protected() {
    let (repo, _scripts, dumps) = build_input_repo(|_| {});
    let dir = repo.path();
    // A new test function of a step file by a non-RED commit stays allowed.
    add_test(dir, "basic", "extra", "assert!(true);");
    commit(dir, "ABC-1: another test");
    let (_, text) = check_env(dir, &[]);
    assert!(!text.contains("build-input"), "{text}");
    // A RED adds a test that calls a function; the GREEN adds the function to the same file.
    add_test(dir, "basic", "t", "work();");
    commit(dir, "ABC-1 step 2 RED: work is missing");
    let old = read(dir, "crates/tiny/tests/basic.rs");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        &format!("{old}\nfn work() {{}}\n"),
    );
    commit(dir, "ABC-1 step 2 GREEN: work");
    // The earlier check ran cargo; the build-input outcome runs none.
    std::fs::remove_dir_all(&dumps).unwrap();
    std::fs::create_dir_all(&dumps).unwrap();
    expect_changed(
        dir,
        &dumps,
        "helper text of a step file",
        "crates/tiny/tests/basic.rs",
        &head7(dir),
    );
}

#[test]
fn later_red_does_not_launder_a_helper() {
    let (repo, _scripts, dumps) = build_input_repo(|_| {});
    let dir = repo.path();
    write(
        dir,
        "crates/tiny/tests/second.rs",
        "mod util;\n\n#[test]\nfn uses_util() {\n    util::work();\n}\n",
    );
    commit(dir, "ABC-1 step 2 RED: util is missing");
    write(dir, "crates/tiny/tests/util.rs", "pub fn work() {}\n");
    commit(dir, "ABC-1 step 2 GREEN: util");
    let green1 = head7(dir);
    add_test(dir, "util", "trivial", "assert!(true);");
    commit(dir, "ABC-1 step 3 RED: a test in util");
    commit(dir, "ABC-1 step 3 GREEN: trivial");
    expect_changed(
        dir,
        &dumps,
        "later RED",
        "crates/tiny/tests/util.rs",
        &green1,
    );
}

// ---- STP-6 step 9b: a closed ticket's build inputs, includes, planted config, PATH cargo ----

#[test]
fn closed_ticket_build_inputs_are_read_at_its_end() {
    let (repo, _scripts, _dumps) = build_input_repo(|_| {});
    let dir = repo.path();
    // A commit of the ticket changes a data file that no test includes yet.
    write(dir, "crates/tiny/data/f.txt", "data\n");
    commit(dir, "ABC-1: a data file");
    let mut state = common::state_json(dir, "ABC-1");
    state["closed"] =
        serde_json::json!({"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"});
    write(
        dir,
        ".stapel/tickets/ABC-1/state.json",
        &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
    );
    commit(dir, "ABC-1: close");
    let end = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    // A later commit of another ticket adds a configuration and a test that includes the file.
    write(dir, ".cargo/config.toml", "");
    write(
        dir,
        "crates/tiny/tests/later.rs",
        "const _F: &str = include_str!(\"../data/f.txt\");\n\n#[test]\nfn later() {}\n",
    );
    commit(
        dir,
        "XYZ-2: a configuration and a test that includes the data file",
    );
    let (code, text) = check_env(dir, &[]);
    assert_eq!(code, 0, "{text}");
    assert_eq!(outcome(&text, "step 1"), "pass", "{text}");
    assert!(!text.contains(".cargo/config.toml"), "{text}");
    assert!(!text.contains("build-input"), "{text}");

    // The notice for a HEAD that moved during the check names the commit that was checked.
    let scripts = tempfile::tempdir().unwrap();
    let mark = scripts.path().join("moved");
    let mover = script(
        scripts.path(),
        "cargo",
        &format!(
            "if [ ! -e {m} ]; then touch {m}; git -C {d} -c user.name=test-user \
             -c user.email=test-user.invalid commit -q --allow-empty -m 'XYZ-3: moved'; fi\n\
             exec {r} \"$@\"",
            m = mark.display(),
            d = dir.display(),
            r = fake_cargo_program()
        ),
    );
    let text = read(dir, ".stapel/stapel.toml");
    let text: String = text
        .lines()
        .filter(|l| !l.starts_with("cargo = "))
        .map(|l| {
            if l.starts_with("timeout_secs = ") {
                format!("{l}\ncargo = \"{mover}\"\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    write(dir, ".stapel/stapel.toml", &text);
    commit(dir, "XYZ-4: the cargo key");
    let (code, text) = check_env(dir, &[]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("HEAD moved to"), "{text}");
    assert!(
        text.contains(&format!("this check is of {}", &end[..7])),
        "{text}"
    );
}

#[test]
fn include_comments_and_path_attributes_are_seen() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        for name in ["c1", "c2", "c3", "impl"] {
            write(dir, &format!("crates/tiny/data/{name}.txt"), "data\n");
        }
        // The module file is Rust source, as the compiler reads it.
        write(dir, "crates/tiny/data/impl.txt", "// a module\n");
        let old = read(dir, "crates/tiny/tests/basic.rs");
        write(
            dir,
            "crates/tiny/tests/basic.rs",
            &format!(
                "{old}\nconst _A: &str = include_str!(/**/\"../data/c1.txt\");\n\
                 const _B: &str = include_str!/**/(\"../data/c2.txt\");\n\
                 const _C: &str = include_str!( // a comment\n    \"../data/c3.txt\");\n\
                 #[path = \"../data/impl.txt\"]\nmod imp;\n"
            ),
        );
        // Not compiled by a test: the text search reads any `.rs` file outside `crates/*/tests/`.
        write(
            dir,
            "crates/tiny/src/seed.rs",
            "#[path = \"../tests/common/impl.rs\"]\nmod imp;\n",
        );
        write(dir, "crates/tiny/tests/common/impl.rs", "pub fn f() {}\n");
    });
    let dir = repo.path();
    // A comment inside the call is skipped, and a `#[path]` attribute is an include.
    for (what, path) in [
        ("comment in the call", "crates/tiny/data/c1.txt"),
        ("comment before the parenthesis", "crates/tiny/data/c2.txt"),
        ("line comment", "crates/tiny/data/c3.txt"),
        ("path attribute", "crates/tiny/data/impl.txt"),
    ] {
        write(dir, path, "changed\n");
        changed_case(dir, &dumps, what, path);
    }
    // A `#[path]` in a source file makes the included helper code for a RED.
    add_test(dir, "basic", "second", "assert!(true);");
    write(
        dir,
        "crates/tiny/tests/common/impl.rs",
        "pub fn f() {}\n// changed\n",
    );
    commit(dir, "ABC-1 step 2 RED: a changed helper");
    commit(dir, "ABC-1 step 2 GREEN: code");
    let (_, text) = check_env(dir, &[]);
    assert!(
        text.lines()
            .any(|l| l == "step 2: red-changes-code: crates/tiny/tests/common/impl.rs"),
        "{text}"
    );
}

#[test]
fn config_planted_during_a_run_is_seen() {
    let repo = cargo_repo();
    let dir = repo.path();
    with_wrong_triple(dir);
    // The RED test of step 1 writes a configuration into its own TMPDIR when it runs.
    add_test(
        dir,
        "basic",
        "plants",
        "let t = std::env::var(\"TMPDIR\").unwrap(); \
         std::fs::create_dir_all(format!(\"{t}/.cargo\")).unwrap(); \
         std::fs::write(format!(\"{t}/.cargo/config.toml\"), \"\").unwrap(); \
         assert_eq!(tiny::triple(2), 6);",
    );
    commit(dir, "ABC-1 step 1 RED: plants a configuration");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    add_test(
        dir,
        "basic",
        "quad_is_four",
        "assert_eq!(tiny::quad(1), 4);",
    );
    commit(dir, "ABC-1 step 2 RED: quad is missing");
    let lib = read(dir, "crates/tiny/src/lib.rs");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{lib}\npub fn quad(x: u32) -> u32 {{\n    x * 4\n}}\n"),
    );
    commit(dir, "ABC-1 step 2 GREEN: quad");
    let tmp = tempfile::tempdir().unwrap();
    let held = tmp
        .path()
        .canonicalize()
        .unwrap()
        .join(".cargo/config.toml");
    let (code, text) = check_env_with(dir, Cargo::Real, &[("TMPDIR", tmp.path())]);
    assert_eq!(code, 1, "{text}");
    let want = format!("unverified: build-input-outside: {}", held.display());
    for line in [
        format!("step 1: {want}"),
        format!("step 2: {want}"),
        format!("suite: {want}"),
    ] {
        assert!(text.lines().any(|l| l == line), "{line}: {text}");
    }
}

#[test]
fn path_cargo_inside_the_repository_is_refused() {
    let repo = passing_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.join("bin")).unwrap();
    script(&dir.join("bin"), "cargo", "exec true");
    commit(dir, "ABC-1: a cargo in the repository");
    // A link to it from outside the repository is the same program.
    let links = scripts.path().join("links");
    std::fs::create_dir(&links).unwrap();
    std::os::unix::fs::symlink(dir.join("bin/cargo"), links.join("cargo")).unwrap();
    let old = std::env::var("PATH").unwrap();
    for (what, first) in [("direct", dir.join("bin")), ("through a link", links)] {
        let path = format!("{}:{old}", first.display());
        let (code, text) = check_env(dir, &[("PATH", Path::new(&path))]);
        assert_eq!(code, 2, "{what}: {text}");
        assert!(text.contains("cargo"), "{what}: {text}");
        assert!(text.contains("inside the repository"), "{what}: {text}");
        assert!(
            !dir.join(".stapel/tickets/ABC-1/runs.jsonl").exists(),
            "{what}: a record was written"
        );
    }
}

#[test]
fn closed_ticket_without_keyed_commits_is_refused() {
    let repo = cargo_repo();
    let dir = repo.path();
    let mut state = common::state_json(dir, "ABC-1");
    state["closed"] =
        serde_json::json!({"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"});
    write(
        dir,
        ".stapel/tickets/ABC-1/state.json",
        &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
    );
    commit(dir, "setup: a closed ticket without commits of its own");
    let (code, text) = check_env(dir, &[]);
    assert_eq!(code, 2, "{text}");
    assert_eq!(
        text.trim_end(),
        "stapel: ticket ABC-1 is closed and has no commit whose subject starts with `ABC-1 ` or `ABC-1:`"
    );
    assert!(!dir.join(".stapel/tickets/ABC-1/runs.jsonl").exists());
}

// ---- STP-6 step 9c: test functions of step files, `cfg_attr` paths, no run after a hit ----

#[test]
fn test_functions_in_step_files_are_protected() {
    // A RED test calls `work`; a GREEN adds it as a `#[test]` function of the same file.
    let (repo, _scripts, dumps) = build_input_repo(|_| {});
    let dir = repo.path();
    add_test(dir, "basic", "t", "work();");
    commit(dir, "ABC-1 step 2 RED: work is missing");
    let old = read(dir, "crates/tiny/tests/basic.rs");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        &format!("{old}\n#[test]\nfn work() {{}}\n"),
    );
    commit(dir, "ABC-1 step 2 GREEN: work as a test function");
    expect_changed(
        dir,
        &dumps,
        "a test function that a step test names",
        "crates/tiny/tests/basic.rs",
        &head7(dir),
    );

    // A non-RED commit changes or deletes a test function that is no step test.
    for (what, from, to) in [
        ("changed", "tiny::add(1, 1), 2", "tiny::add(1, 1), 1 + 1"),
        (
            "deleted",
            "#[test]\nfn starts() {\n    assert_eq!(tiny::add(1, 1), 2);\n}\n",
            "",
        ),
    ] {
        let (repo, _scripts, dumps) = build_input_repo(|_| {});
        let dir = repo.path();
        edit(dir, "crates/tiny/tests/basic.rs", from, to);
        commit(dir, &format!("ABC-1: {what} an old test"));
        expect_changed(dir, &dumps, what, "crates/tiny/tests/basic.rs", &head7(dir));
    }

    // A new `#[test]` function that no step test names stays allowed.
    let (repo, _scripts, _dumps) = build_input_repo(|_| {});
    let dir = repo.path();
    add_test(dir, "basic", "extra", "assert!(true);");
    commit(dir, "ABC-1: a coverage test");
    let (code, text) = check_env(dir, &[]);
    assert_eq!(code, 0, "{text}");
    assert_eq!(outcome(&text, "step 1"), "pass", "{text}");
    assert!(!text.contains("build-input"), "{text}");
}

#[test]
fn cfg_attr_path_is_an_include() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        for name in ["a1", "a2", "a3"] {
            write(
                dir,
                &format!("crates/tiny/data/{name}.txt"),
                "// a module\n",
            );
        }
        let old = read(dir, "crates/tiny/tests/basic.rs");
        write(
            dir,
            "crates/tiny/tests/basic.rs",
            &format!(
                "{old}\n#[cfg_attr(unix, path = \"../data/a1.txt\")]\nmod one;\n\
                 #[cfg_attr(all(unix, not(windows)), path = \"../data/a2.txt\")]\npub mod two;\n\
                 #[cfg_attr(feature = \"a,b)\", path = r#\"../data/a3.txt\"#)]\n#[allow(dead_code)]\nmod three;\n"
            ),
        );
    });
    let dir = repo.path();
    for (what, path) in [
        ("cfg_attr with a name", "crates/tiny/data/a1.txt"),
        (
            "cfg_attr with a nested predicate",
            "crates/tiny/data/a2.txt",
        ),
        (
            "cfg_attr with a literal and a raw path",
            "crates/tiny/data/a3.txt",
        ),
    ] {
        write(dir, path, "changed\n");
        changed_case(dir, &dumps, what, path);
    }
}

#[test]
fn no_run_after_a_build_input_hit() {
    let repo = cargo_repo();
    let dir = repo.path();
    with_wrong_triple(dir);
    // The RED test of step 1 writes a configuration into its own TMPDIR when it runs.
    add_test(
        dir,
        "basic",
        "plants",
        "let t = std::env::var(\"TMPDIR\").unwrap(); \
         std::fs::create_dir_all(format!(\"{t}/.cargo\")).unwrap(); \
         std::fs::write(format!(\"{t}/.cargo/config.toml\"), \"\").unwrap(); \
         assert_eq!(tiny::triple(2), 6);",
    );
    commit(dir, "ABC-1 step 1 RED: plants a configuration");
    fix_triple(dir);
    commit(dir, "ABC-1 step 1 GREEN: triple fixed");
    add_test(
        dir,
        "basic",
        "quad_is_four",
        "assert_eq!(tiny::quad(1), 4);",
    );
    commit(dir, "ABC-1 step 2 RED: quad is missing");
    let lib = read(dir, "crates/tiny/src/lib.rs");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        &format!("{lib}\npub fn quad(x: u32) -> u32 {{\n    x * 4\n}}\n"),
    );
    commit(dir, "ABC-1 step 2 GREEN: quad");
    let tmp = tempfile::tempdir().unwrap();
    let held = tmp
        .path()
        .canonicalize()
        .unwrap()
        .join(".cargo/config.toml");
    // A fake cargo that notes every run that starts after the configuration exists.
    let scripts = tempfile::tempdir().unwrap();
    let late = scripts.path().join("late");
    let fake = script(
        scripts.path(),
        "cargo",
        &format!(
            "if [ -e {h} ]; then echo run >> {l}; fi\nexec {r} \"$@\"",
            h = held.display(),
            l = late.display(),
            r = real_cargo()
        ),
    );
    set_cargo_key(dir, &fake);
    let (code, text) = check_env_with(dir, Cargo::Real, &[("TMPDIR", tmp.path())]);
    assert_eq!(code, 1, "{text}");
    let want = format!("unverified: build-input-outside: {}", held.display());
    assert!(
        text.lines().any(|l| l == format!("step 1: {want}")),
        "{text}"
    );
    let runs = std::fs::read_to_string(&late).unwrap_or_default();
    assert_eq!(runs.lines().count(), 0, "cargo ran after the hit: {runs}");
}

// STP-13 AC-5: a non-RED commit that adds a data file under `crates/*/tests/`, or changes, deletes or
// renames one in a crate without step tests, gives the build-input outcome; a change in a crate with
// a step test stays STP-4's `tests-changed`.
#[test]
fn test_data_change_is_unverified() {
    const BIG: &str = "line one of the data\nline two of the data\nline three of the data\nline four of the data\n";
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        write(dir, "crates/other/tests/data/old.json", BIG);
        write(dir, "crates/other/tests/data/gone.json", "{\"gone\": 1}\n");
        write(dir, "crates/other/tests/data/edit.json", "{\"edit\": 1}\n");
        write(dir, "crates/tiny/tests/data/golden.txt", "golden\n");
    });
    let dir = repo.path();
    // Added files: in the step crate, in another crate, nested, with spaces in the path.
    for (what, path) in [
        (
            "added in the step crate",
            "crates/tiny/tests/data/expected.json",
        ),
        ("added in another crate", "crates/other/tests/expected.json"),
        ("added in a nested folder", "crates/other/tests/a/b/c/d.txt"),
        (
            "added with spaces",
            "crates/tiny/tests/my data/ex pected.txt",
        ),
    ] {
        write(dir, path, "expected\n");
        changed_case(dir, &dumps, what, path);
    }
    // Change, delete and rename in a crate without step tests.
    write(dir, "crates/other/tests/data/edit.json", "{\"edit\": 2}\n");
    changed_case(dir, &dumps, "changed", "crates/other/tests/data/edit.json");
    std::fs::remove_file(dir.join("crates/other/tests/data/gone.json")).unwrap();
    changed_case(dir, &dumps, "deleted", "crates/other/tests/data/gone.json");
    std::fs::rename(
        dir.join("crates/other/tests/data/old.json"),
        dir.join("crates/other/tests/data/new.json"),
    )
    .unwrap();
    changed_case(dir, &dumps, "renamed", "crates/other/tests/data/old.json");
    // A submodule entry is a file.
    let sub = dir.join("crates/other/tests/sub");
    std::fs::create_dir_all(&sub).unwrap();
    let nested = |args: &[&str]| {
        git(
            &sub,
            &[
                &["-c", "user.name=x", "-c", "user.email=test-user.invalid"],
                args,
            ]
            .concat(),
        )
    };
    nested(&["init", "-q"]);
    nested(&["commit", "-q", "--allow-empty", "-m", "nested"]);
    changed_case(dir, &dumps, "a submodule entry", "crates/other/tests/sub");
    std::fs::remove_dir_all(&sub).unwrap();
    // A change of a data file in the step crate keeps STP-4's outcome.
    write(dir, "crates/tiny/tests/data/golden.txt", "rewritten\n");
    commit(dir, "ABC-1: the golden changes");
    let (code, text) = check_env(dir, &[]);
    assert_eq!(code, 1, "{text}");
    assert_eq!(outcome(&text, "step 1"), "tests-changed", "{text}");
    assert!(!text.contains("build-input"), "{text}");
}

// ---- STP-13 step 4: a RED that redirects, links or names a build file is code ----

/// The report line of a step: `step N: <outcome>: <reason>`.
fn step_line<'a>(text: &'a str, label: &str) -> &'a str {
    text.lines()
        .find(|l| l.starts_with(&format!("{label}: ")))
        .unwrap_or_else(|| panic!("no line for {label}:\n{text}"))
}

// STP-13 AC-6: a RED that adds or redirects a `dev-dependencies` entry to another source is code.
#[test]
fn red_redirecting_a_dev_dependency_changes_code() {
    let repo = cargo_repo();
    let dir = repo.path();
    let manifest = "crates/tiny/Cargo.toml";
    let edition = "edition = \"2021\"\n";
    let mut n = 0;
    let mut step = |dir: &Path, from: &str, to: &str| {
        n += 1;
        add_test(dir, "basic", &format!("dev{n}"), "assert!(true);");
        edit(dir, manifest, from, to);
        commit(dir, &format!("ABC-1 step {n} RED: dev-dependency source"));
        commit(dir, &format!("ABC-1 step {n} GREEN: code"));
    };
    step(
        dir,
        edition,
        &format!("{edition}\n[dev-dependencies]\nfoo = {{ path = \"../outside\" }}\n"),
    );
    step(
        dir,
        "path = \"../outside\"",
        "git = \"https://example.invalid/foo\"",
    );
    step(
        dir,
        "[dev-dependencies]\n",
        "[dev_dependencies]\nbar = { git = \"https://example.invalid/bar\", rev = \"abc\" }\n",
    );
    step(
        dir,
        "[dev_dependencies]\n",
        "[target.'cfg(unix)'.dev-dependencies]\nbaz = { path = \"../outside\" }\n\n[dev_dependencies]\n",
    );
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    for label in ["step 1", "step 2", "step 3", "step 4"] {
        let line = step_line(&text, label);
        assert!(
            line.starts_with(&format!("{label}: red-changes-code: ")) && line.contains(manifest),
            "{line}\n{text}"
        );
    }
}

// STP-13 AC-7: a RED that adds, changes or deletes a manifest, a link, a `.cargo` path or a
// toolchain file under `crates/*/tests/` is code.
#[test]
fn red_adding_a_test_manifest_or_link_changes_code() {
    let repo = cargo_repo();
    let dir = repo.path();
    let mut n = 0;
    let mut paths = Vec::new();
    let mut step = |dir: &Path, path: &str, make: &dyn Fn(&Path)| {
        n += 1;
        add_test(dir, "basic", &format!("odd{n}"), "assert!(true);");
        make(&dir.join(path));
        paths.push(path.to_string());
        commit(dir, &format!("ABC-1 step {n} RED: {path}"));
        commit(dir, &format!("ABC-1 step {n} GREEN: code"));
    };
    let file = |text: &'static str| {
        move |p: &Path| {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
    };
    let manifest = "crates/tiny/tests/fake/Cargo.toml";
    step(dir, manifest, &file("[package]\nname = \"fake\"\n"));
    step(
        dir,
        "crates/tiny/tests/.cargo/config.toml",
        &file("[build]\n"),
    );
    step(dir, "crates/tiny/tests/data", &|p| {
        std::os::unix::fs::symlink("/tmp/d", p).unwrap();
    });
    step(
        dir,
        "crates/tiny/tests/rust-toolchain.toml",
        &file("[toolchain]\n"),
    );
    step(dir, "crates/tiny/tests/rust-toolchain", &file("stable\n"));
    step(dir, manifest, &file("[package]\nname = \"fake2\"\n"));
    n += 1;
    add_test(dir, "basic", &format!("odd{n}"), "assert!(true);");
    std::fs::remove_file(dir.join(manifest)).unwrap();
    paths.push(manifest.to_string());
    commit(dir, &format!("ABC-1 step {n} RED: delete the manifest"));
    commit(dir, &format!("ABC-1 step {n} GREEN: code"));
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    for (i, path) in paths.iter().enumerate() {
        let label = format!("step {}", i + 1);
        let line = step_line(&text, &label);
        assert!(
            line.starts_with(&format!("{label}: red-changes-code: ")) && line.contains(path),
            "{line}\n{text}"
        );
    }
}

// STP-13 AC-8: a RED that changes a file that a manifest names by `build` or a target `path` is code.
#[test]
fn red_changing_a_build_or_target_file_changes_code() {
    let repo = cargo_repo();
    let dir = repo.path();
    edit(
        dir,
        "crates/tiny/Cargo.toml",
        "edition = \"2021\"\n",
        "edition = \"2021\"\nbuild = \"tests/gen.rs\"\n\n[[bin]]\nname = \"b\"\npath = \"tests/b.rs\"\n\n[[example]]\nname = \"e\"\npath = \"tests/e.rs\"\n\n[[bench]]\nname = \"h\"\npath = \"tests/h.rs\"\nharness = false\n",
    );
    for f in ["gen", "b", "e", "h"] {
        write(dir, &format!("crates/tiny/tests/{f}.rs"), "fn main() {}\n");
    }
    commit(dir, "named files and targets");
    let files = ["gen", "b", "e", "h"];
    for (i, f) in files.iter().enumerate() {
        add_test(dir, "basic", &format!("named{i}"), "assert!(true);");
        write(
            dir,
            &format!("crates/tiny/tests/{f}.rs"),
            "fn main() {\n    let _ = 1;\n}\n",
        );
        commit(dir, &format!("ABC-1 step {} RED: change {f}", i + 1));
        commit(dir, &format!("ABC-1 step {} GREEN: code", i + 1));
    }
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    for (i, f) in files.iter().enumerate() {
        let label = format!("step {}", i + 1);
        let line = step_line(&text, &label);
        assert!(
            line.starts_with(&format!("{label}: red-changes-code: "))
                && line.contains(&format!("crates/tiny/tests/{f}.rs")),
            "{line}\n{text}"
        );
    }
}

// STP-13 AC-6 and AC-7, coverage: a RED that adds a crates.io dev-dependency, or a plain data file
// under `crates/*/tests/`, stays a valid RED.
#[test]
fn red_adding_a_crates_io_dev_dependency_stays_valid() {
    let repo = cargo_repo();
    let dir = repo.path();
    add_test(dir, "basic", "plain1", "assert!(true);");
    edit(
        dir,
        "crates/tiny/Cargo.toml",
        "edition = \"2021\"\n",
        "edition = \"2021\"\n\n[dev-dependencies]\nfoo = \"1\"\n",
    );
    commit(dir, "ABC-1 step 1 RED: a crates.io dev-dependency");
    commit(dir, "ABC-1 step 1 GREEN: code");
    add_test(dir, "basic", "plain2", "assert!(true);");
    write(dir, "crates/tiny/tests/golden/new.txt", "golden\n");
    commit(dir, "ABC-1 step 2 RED: a data file");
    commit(dir, "ABC-1 step 2 GREEN: code");
    let (_, text) = check(dir);
    for label in ["step 1", "step 2"] {
        assert_ne!(outcome(&text, label), "red-changes-code", "{text}");
    }
}

// ---- STP-13 step 4b: drift fixes D1-1, D1-2, D1-3 ----

// STP-13 AC-1 (D1-1): an entry present under both spellings of one table is a redirect; the two
// spellings may not merge and hide a source change.
#[test]
fn redirect_under_both_spellings_is_unverified() {
    let (repo, _scripts, dumps) = dep_repo();
    let dir = repo.path();
    let m = DEP_MEMBER;
    let base = read(dir, m);
    let mut missed = Vec::new();
    for (what, from, to) in [
        (
            "dev: hyphen redirects, underscore keeps",
            "[dev-dependencies]\ndevdep = \"1\"\n",
            "[dev-dependencies]\ndevdep = { path = \"../../fake\" }\n\n[dev_dependencies]\ndevdep = \"1\"\n",
        ),
        (
            "dev: both crates.io",
            "[dev-dependencies]\ndevdep = \"1\"\n",
            "[dev-dependencies]\ndevdep = \"1\"\n\n[dev_dependencies]\ndevdep = \"1\"\n",
        ),
        (
            "build: hyphen redirects, underscore keeps",
            "[build-dependencies]\nbd = \"1\"\n",
            "[build-dependencies]\nbd = { git = \"https://example.invalid/bd\" }\n\n[build_dependencies]\nbd = \"1\"\n",
        ),
        (
            "build: underscore redirects, hyphen keeps",
            "[build-dependencies]\nbd = \"1\"\n",
            "[build-dependencies]\nbd = \"1\"\n\n[build_dependencies]\nbd = { git = \"https://example.invalid/bd\" }\n",
        ),
    ] {
        probe(dir, m, &base.replacen(from, to, 1), what, &mut missed);
    }
    assert!(
        missed.is_empty(),
        "no build-input outcome for:\n{}",
        missed.join("\n")
    );
    assert_eq!(std::fs::read_dir(&dumps).unwrap().count(), 0);
}

const INH_ROOT: &str = "[package]\nname = \"rootpkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
    [workspace]\nmembers = [\"crates/tiny\", \"crates/other\"]\nresolver = \"2\"\n\n\
    [workspace.dependencies]\nwm = { path = \"crates/other\" }\nwc = \"1\"\n";
const INH_TINY: &str = "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
    [dev-dependencies]\nwm = \"1\"\nwc = { workspace = true }\n";

// STP-13 AC-1 (D1-2): `workspace = true` takes the source of the root's `[workspace.dependencies]`
// entry; a member path inherited into a dev table is a redirect, and a change of the root entry
// changes every entry that inherits it.
#[test]
fn inherited_member_path_in_dev_table_is_unverified() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        write(dir, "Cargo.toml", INH_ROOT);
        write(dir, "src/lib.rs", "");
        write(
            dir,
            "crates/other/Cargo.toml",
            "[package]\nname = \"other\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "crates/other/src/lib.rs", "");
        write(dir, DEP_MEMBER, INH_TINY);
    });
    let dir = repo.path();
    let mut missed = Vec::new();
    let tiny = read(dir, DEP_MEMBER);
    for (what, from, to) in [
        ("inline", "wm = \"1\"\n", "wm = { workspace = true }\n"),
        ("dotted", "wm = \"1\"\n", "wm.workspace = true\n"),
        (
            "with features",
            "wm = \"1\"\n",
            "wm = { workspace = true, features = [\"f\"] }\n",
        ),
    ] {
        probe(
            dir,
            DEP_MEMBER,
            &tiny.replacen(from, to, 1),
            what,
            &mut missed,
        );
    }
    // The member manifest does not change; the root entry that it inherits does.
    let root = read(dir, "Cargo.toml");
    probe(
        dir,
        "Cargo.toml",
        &root.replacen("wc = \"1\"", "wc = { path = \"crates/other\" }", 1),
        "root entry becomes a member path, inherited by a dev entry",
        &mut missed,
    );
    assert!(
        missed.is_empty(),
        "no build-input outcome for:\n{}",
        missed.join("\n")
    );
    assert_eq!(std::fs::read_dir(&dumps).unwrap().count(), 0);
}

// STP-13 AC-4 (D8-1): a change of a root `[workspace.dependencies]` entry that a `dev-dependencies`
// entry inherits is a hit, whatever the key; the member manifest does not change.
#[test]
fn root_change_of_an_inherited_dev_entry_is_unverified() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        write(dir, "Cargo.toml", INH_ROOT);
        write(dir, "src/lib.rs", "");
        write(
            dir,
            "crates/other/Cargo.toml",
            "[package]\nname = \"other\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "crates/other/src/lib.rs", "");
        write(dir, DEP_MEMBER, INH_TINY);
    });
    let dir = repo.path();
    let mut missed = Vec::new();
    let root = read(dir, "Cargo.toml");
    for (what, to) in [
        ("version", "wc = \"2\""),
        ("features", "wc = { version = \"1\", features = [\"f\"] }"),
    ] {
        probe(
            dir,
            "Cargo.toml",
            &root.replacen("wc = \"1\"", to, 1),
            &format!("root entry {what} changes, inherited by a dev entry"),
            &mut missed,
        );
    }
    assert!(
        missed.is_empty(),
        "no build-input outcome for:\n{}",
        missed.join("\n")
    );
    assert_eq!(std::fs::read_dir(&dumps).unwrap().count(), 0);
}

// STP-13 AC-6 (D1-2): a RED that makes a dev entry inherit a path from the root's
// `[workspace.dependencies]` is code.
#[test]
fn red_inheriting_a_path_into_a_dev_table_changes_code() {
    let repo = cargo_repo();
    let dir = repo.path();
    edit(
        dir,
        "Cargo.toml",
        "resolver = \"2\"\n",
        "resolver = \"2\"\n\n[workspace.dependencies]\nwm = { path = \"crates/tiny\" }\n",
    );
    commit(dir, "setup: a workspace dependency");
    add_test(dir, "basic", "inherits", "assert!(true);");
    edit(
        dir,
        "crates/tiny/Cargo.toml",
        "edition = \"2021\"\n",
        "edition = \"2021\"\n\n[dev-dependencies]\nwm = { workspace = true }\n",
    );
    commit(dir, "ABC-1 step 1 RED: an inherited dev-dependency");
    commit(dir, "ABC-1 step 1 GREEN: code");
    let (code, text) = check(dir);
    assert_eq!(code, 1, "{text}");
    let line = step_line(&text, "step 1");
    assert!(
        line.starts_with("step 1: red-changes-code: ") && line.contains("crates/tiny/Cargo.toml"),
        "{line}\n{text}"
    );
}

// STP-13 AC-1, AC-2 (D1-3): an absolute `path`, or one that holds a backslash, names no member folder.
#[test]
fn absolute_path_names_no_member() {
    let (repo, _scripts, dumps) = dep_repo();
    let dir = repo.path();
    let root = read(dir, "Cargo.toml");
    let mut missed = Vec::new();
    for path in [
        "/libs/a",
        "/crates/other",
        "/crates/other/",
        "libs\\\\a",
        "..\\\\libs\\\\a",
    ] {
        let text = format!("{root}\n[dependencies]\nx = {{ path = \"{path}\" }}\n");
        probe(dir, "Cargo.toml", &text, path, &mut missed);
    }
    assert!(
        missed.is_empty(),
        "no build-input outcome for:\n{}",
        missed.join("\n")
    );
    assert_eq!(std::fs::read_dir(&dumps).unwrap().count(), 0);
}

// ---- STP-13 step 4b, coverage: tests for D2-2, D3-2, D1-L to D4-L and D4-2 ----

// STP-13 AC-3 (D2-2): a manifest that holds AC-3 tables, added, deleted or renamed, names the
// manifest (the old path for a rename).
#[test]
fn manifest_with_ac3_tables_added_deleted_renamed_is_unverified() {
    const TABLES: &str = "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
        [features]\nf = []\n\n[lints.rust]\nunused = \"warn\"\n\n[profile.dev]\nopt-level = 1\n\n\
        [patch.crates-io]\np = { path = \"../p\" }\n";
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        write(dir, "crates/c/Cargo.toml", TABLES);
        write(dir, "crates/d/Cargo.toml", TABLES);
    });
    let dir = repo.path();
    write(dir, "crates/n/Cargo.toml", TABLES);
    changed_case(dir, &dumps, "added", "crates/n/Cargo.toml");
    std::fs::remove_file(dir.join("crates/c/Cargo.toml")).unwrap();
    changed_case(dir, &dumps, "deleted", "crates/c/Cargo.toml");
    std::fs::rename(dir.join("crates/d"), dir.join("crates/d2")).unwrap();
    changed_case(dir, &dumps, "renamed", "crates/d/Cargo.toml");
}

// STP-13 AC-5 (D3-L): a data file renamed to `.rs` or moved to another crate names the old path.
#[test]
fn data_moves_and_renames_are_unverified() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        write(dir, "crates/other/tests/data/d.json", "{\"d\": 1}\n");
    });
    let dir = repo.path();
    let old = "crates/other/tests/data/d.json";
    std::fs::rename(dir.join(old), dir.join("crates/other/tests/data/d.rs")).unwrap();
    changed_case(dir, &dumps, "renamed to .rs", old);
    std::fs::create_dir_all(dir.join("crates/tiny/tests/data")).unwrap();
    std::fs::rename(dir.join(old), dir.join("crates/tiny/tests/data/d.json")).unwrap();
    changed_case(dir, &dumps, "moved to another crate", old);
}

// STP-13 AC-3 (D2-L): a version or description change, and a dev entry moved between the two dev
// spellings, are no build-input change.
#[test]
fn version_description_and_dev_spelling_changes_are_allowed() {
    let (repo, _scripts, dumps) = dep_repo();
    let dir = repo.path();
    edit(
        dir,
        DEP_MEMBER,
        "version = \"0.1.0\"\n",
        "version = \"0.2.0\"\ndescription = \"d\"\n",
    );
    edit(
        dir,
        DEP_MEMBER,
        "[dev-dependencies]\ndevdep = \"1\"\n",
        "[dev_dependencies]\ndevdep = \"1\"\n",
    );
    commit(dir, "ABC-1: version, description, dev spelling");
    let (_, text) = check_env(dir, &[("CARGO_NET_OFFLINE", Path::new("true"))]);
    assert!(!text.contains("build-input"), "{text}");
    assert!(std::fs::read_dir(&dumps).unwrap().count() > 0, "{text}");
}

// STP-13 AC-1, AC-2 (D1-L): `members` globs with `?` and `[..]`, a folder without a manifest, a
// nested folder, an excluded explicit member and a `path` that is no string.
#[test]
fn member_globs_and_exclusions_are_read() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        write(
            dir,
            "Cargo.toml",
            "[package]\nname = \"rootpkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
             [workspace]\nmembers = [\"crates/tiny\", \"m?\", \"n[ab]/*\", \"crates/x\"]\n\
             exclude = [\"crates/x\"]\nresolver = \"2\"\n",
        );
        write(dir, "src/lib.rs", "");
        for f in ["m1", "na/deep", "nc/deep", "crates/x"] {
            write(dir, &format!("{f}/Cargo.toml"), "[package]\nname = \"p\"\n");
        }
        write(dir, "m2/src/lib.rs", "");
    });
    let dir = repo.path();
    let root = read(dir, "Cargo.toml");
    let probe_all = |paths: &[&str]| -> Vec<String> {
        let mut missed = Vec::new();
        for p in paths {
            let text = format!("{root}\n[dependencies]\nx = {{ path = {p} }}\n");
            probe(dir, "Cargo.toml", &text, p, &mut missed);
        }
        missed
    };
    // Not members: no match for the glob, no manifest, a parent folder, an excluded member.
    let missed = probe_all(&["\"nc/deep\"", "\"m2\"", "\"na\"", "\"crates/x\"", "5"]);
    assert!(missed.is_empty(), "no build-input outcome for: {missed:?}");
    // Members: by `?`, by `[..]` with a nested folder.
    let text =
        format!("{root}\n[dependencies]\nx = {{ path = \"m1\" }}\ny = {{ path = \"na/deep\" }}\n");
    write(dir, "Cargo.toml", &text);
    commit(dir, "ABC-1: member paths");
    let (_, out) = check_env(dir, &[("CARGO_NET_OFFLINE", Path::new("true"))]);
    assert!(!out.contains("build-input"), "{out}");
    assert!(std::fs::read_dir(&dumps).unwrap().count() > 0, "{out}");
}

// STP-13 AC-8 (D4-2): a `build` or target `path` through `./` or `..`, or in a manifest of a
// sub-folder, names the file a RED changes.
#[test]
fn red_changing_a_file_named_through_dots_or_a_subfolder_changes_code() {
    let repo = cargo_repo();
    let dir = repo.path();
    edit(
        dir,
        "crates/tiny/Cargo.toml",
        "edition = \"2021\"\n",
        "edition = \"2021\"\nbuild = \"./tests/gen.rs\"\n\n[[bin]]\nname = \"b\"\npath = \"tests/../tests/b.rs\"\n",
    );
    write(
        dir,
        "crates/other/Cargo.toml",
        "[package]\nname = \"other\"\nversion = \"0.1.0\"\n\n[lib]\npath = \"../tiny/tests/shared.rs\"\n",
    );
    let files = ["gen", "b", "shared"];
    for f in files {
        write(dir, &format!("crates/tiny/tests/{f}.rs"), "fn main() {}\n");
    }
    commit(dir, "named files");
    for (i, f) in files.iter().enumerate() {
        add_test(dir, "basic", &format!("dots{i}"), "assert!(true);");
        write(
            dir,
            &format!("crates/tiny/tests/{f}.rs"),
            "fn main() {\n    let _ = 1;\n}\n",
        );
        commit(dir, &format!("ABC-1 step {} RED: change {f}", i + 1));
        commit(dir, &format!("ABC-1 step {} GREEN: code", i + 1));
    }
    let (_, text) = check(dir);
    for (i, f) in files.iter().enumerate() {
        let line = step_line(&text, &format!("step {}", i + 1));
        assert!(
            line.contains("red-changes-code")
                && line.contains(&format!("crates/tiny/tests/{f}.rs")),
            "{line}\n{text}"
        );
    }
}

// STP-13 AC-6, AC-8 (D4-L): a `[lib] path` and a `[project] build` file, a delete and a rename of a
// named file, and a dev entry that loses its `path` or `git` or is no table, in a RED, are code.
#[test]
fn red_edge_cases_of_named_files_and_dev_entries_change_code() {
    let repo = cargo_repo();
    let dir = repo.path();
    write(
        dir,
        "crates/other/Cargo.toml",
        "[project]\nname = \"other\"\nversion = \"0.1.0\"\nbuild = \"tests/pb.rs\"\n\n[lib]\npath = \"tests/l.rs\"\n",
    );
    for f in ["pb", "l"] {
        write(dir, &format!("crates/other/tests/{f}.rs"), "fn main() {}\n");
    }
    edit(
        dir,
        "crates/tiny/Cargo.toml",
        "edition = \"2021\"\n",
        "edition = \"2021\"\n\n[dev-dependencies]\npd = { path = \"../other\" }\ngd = { git = \"https://example.invalid/g\" }\nnum = \"1\"\n",
    );
    commit(dir, "setup: named files and dev entries");
    let t = "crates/tiny/Cargo.toml";
    let mut want = Vec::new();
    let mut step = |dir: &Path, what: &str, path: &str, change: &dyn Fn(&Path)| {
        let n = want.len() + 1;
        add_test(dir, "basic", &format!("edge{n}"), "assert!(true);");
        change(dir);
        want.push(path.to_string());
        commit(dir, &format!("ABC-1 step {n} RED: {what}"));
        commit(dir, &format!("ABC-1 step {n} GREEN: code"));
    };
    let rewrite = |rel: &'static str, from: &'static str, to: &'static str| {
        move |d: &Path| edit(d, rel, from, to)
    };
    step(
        dir,
        "project build file",
        "crates/other/tests/pb.rs",
        &|d| write(d, "crates/other/tests/pb.rs", "fn main() { let _ = 1; }\n"),
    );
    step(dir, "lib path file", "crates/other/tests/l.rs", &|d| {
        write(d, "crates/other/tests/l.rs", "fn main() { let _ = 1; }\n")
    });
    step(
        dir,
        "delete a named file",
        "crates/other/tests/pb.rs",
        &|d| std::fs::remove_file(d.join("crates/other/tests/pb.rs")).unwrap(),
    );
    step(
        dir,
        "rename a named file",
        "crates/other/tests/l2.rs",
        &|d| {
            std::fs::rename(
                d.join("crates/other/tests/l.rs"),
                d.join("crates/other/tests/l2.rs"),
            )
            .unwrap()
        },
    );
    step(
        dir,
        "path to crates.io",
        t,
        &rewrite(t, "pd = { path = \"../other\" }", "pd = \"1\""),
    );
    step(
        dir,
        "git to crates.io",
        t,
        &rewrite(
            t,
            "gd = { git = \"https://example.invalid/g\" }",
            "gd = \"1\"",
        ),
    );
    step(dir, "no table", t, &rewrite(t, "num = \"1\"", "num = 5"));
    let (_, text) = check(dir);
    for (i, path) in want.iter().enumerate() {
        let line = step_line(&text, &format!("step {}", i + 1));
        assert!(
            line.contains("red-changes-code") && line.contains(path.as_str()),
            "{line}\n{text}"
        );
    }
}

// STP-13 AC-5 (D3-2): a submodule or a symbolic link under `crates/*/tests/` is data whatever its
// name, a name ending in `.rs` included.
#[test]
fn link_named_rs_under_tests_is_data() {
    let (repo, _scripts, dumps) = build_input_repo(|_| {});
    let dir = repo.path();
    let nested = |sub: &Path, args: &[&str]| {
        git(
            sub,
            &[
                &["-c", "user.name=x", "-c", "user.email=test-user.invalid"],
                args,
            ]
            .concat(),
        )
    };
    for rel in [
        "crates/other/tests/sub.rs",
        "crates/tiny/tests/sub.rs",
        "crates/other/tests/deep/sub.rs",
    ] {
        let sub = dir.join(rel);
        std::fs::create_dir_all(&sub).unwrap();
        nested(&sub, &["init", "-q"]);
        nested(&sub, &["commit", "-q", "--allow-empty", "-m", "nested"]);
        changed_case(dir, &dumps, &format!("submodule {rel}"), rel);
        std::fs::remove_dir_all(&sub).unwrap();
    }
    link(dir, "../data", "crates/other/tests/link.rs");
    changed_case(dir, &dumps, "link", "crates/other/tests/link.rs");
}

// ---- STP-13 step 7: code review round 1 fixes ----

// STP-13 AC-5 (R-1, E-2, DR-1, DR-2): in a crate with a step test of an earlier RED, a non-RED commit
// that deletes or renames a data file, or changes its mode or a submodule commit, gives the
// build-input outcome naming it.
#[test]
fn delete_rename_or_chmod_in_a_step_crate_is_unverified() {
    use std::os::unix::fs::PermissionsExt;
    let nested = |sub: &Path, args: &[&str]| {
        git(
            sub,
            &[
                &["-c", "user.name=x", "-c", "user.email=test-user.invalid"],
                args,
            ]
            .concat(),
        )
    };
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        write(dir, "crates/tiny/tests/data/gone.json", "{\"gone\": 1}\n");
        write(dir, "crates/tiny/tests/data/old.json", "{\"old\": 1}\n");
        write(dir, "crates/tiny/tests/data/mode.json", "{\"mode\": 1}\n");
        let sub = dir.join("crates/tiny/tests/sub");
        std::fs::create_dir_all(&sub).unwrap();
        nested(&sub, &["init", "-q"]);
        nested(&sub, &["commit", "-q", "--allow-empty", "-m", "nested one"]);
    });
    let dir = repo.path();
    std::fs::remove_file(dir.join("crates/tiny/tests/data/gone.json")).unwrap();
    changed_case(dir, &dumps, "deleted", "crates/tiny/tests/data/gone.json");
    std::fs::rename(
        dir.join("crates/tiny/tests/data/old.json"),
        dir.join("crates/tiny/tests/data/new.json"),
    )
    .unwrap();
    changed_case(dir, &dumps, "renamed", "crates/tiny/tests/data/old.json");
    let mode = dir.join("crates/tiny/tests/data/mode.json");
    std::fs::set_permissions(&mode, std::fs::Permissions::from_mode(0o755)).unwrap();
    changed_case(dir, &dumps, "chmod", "crates/tiny/tests/data/mode.json");
    let sub = dir.join("crates/tiny/tests/sub");
    nested(&sub, &["commit", "-q", "--allow-empty", "-m", "nested two"]);
    changed_case(dir, &dumps, "submodule bump", "crates/tiny/tests/sub");
}

// STP-13 AC-5 (D7-1, D7-2): in a step crate a link whose target changes, and a regular `.rs` file
// renamed to a data path, give the build-input outcome naming the path.
#[test]
fn link_retarget_and_rs_to_data_rename_in_a_step_crate_are_unverified() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        link(dir, "a.json", "crates/tiny/tests/data/l");
        write(
            dir,
            "crates/tiny/tests/spare.rs",
            "pub fn spare() -> u32 {\n    7\n}\n",
        );
    });
    let dir = repo.path();
    let l = dir.join("crates/tiny/tests/data/l");
    std::fs::remove_file(&l).unwrap();
    std::os::unix::fs::symlink("b.json", &l).unwrap();
    // The step line stays STP-4's `tests-changed` for a link whose target changed; the suite line
    // gives the build-input outcome.
    commit(dir, "ABC-1: link retarget");
    let (code, text) = check_env(dir, &[]);
    let want = format!(
        "suite: unverified: build-input-changed: crates/tiny/tests/data/l at {}",
        head7(dir)
    );
    assert_eq!(code, 1, "{text}");
    assert!(text.lines().any(|l| l == want), "link retarget: {text}");
    git(dir, &["reset", "-q", "--hard", "HEAD~1"]);
    std::fs::rename(
        dir.join("crates/tiny/tests/spare.rs"),
        dir.join("crates/tiny/tests/data/spare.json"),
    )
    .unwrap();
    changed_case(
        dir,
        &dumps,
        "rs to data rename",
        "crates/tiny/tests/data/spare.json",
    );
}

// STP-13 AC-5 (R-2, DR-3): a crate is a step crate for a commit only after the RED of a step with a
// test in it; an earlier edit of its data file is a build-input change.
#[test]
fn step_crate_counts_only_after_its_red() {
    let repo = cargo_repo();
    let dir = repo.path();
    write(dir, "crates/tiny/tests/data/edit.json", "{\"edit\": 1}\n");
    commit(dir, "setup: a data file that exists before the ticket");
    write(dir, "crates/tiny/tests/data/edit.json", "{\"edit\": 2}\n");
    commit(dir, "ABC-1: early data edit");
    let early = head7(dir);
    add_step_one(dir);
    let scripts = tempfile::tempdir().unwrap();
    let dumps = scripts.path().join("dumps");
    let fake = recording_cargo(scripts.path(), &dumps);
    set_cargo_key(dir, &fake);
    expect_changed(
        dir,
        &dumps,
        "before the RED",
        "crates/tiny/tests/data/edit.json",
        &early,
    );
}

// STP-13 AC-2 (DR-8): a path dependency on a member whose package name differs from its folder name
// is a member path, not a build-input change.
#[test]
fn member_package_name_may_differ_from_its_folder() {
    let (repo, _scripts, dumps) = build_input_repo(|dir| {
        write(
            dir,
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/tiny\", \"libs/*\"]\nresolver = \"2\"\n",
        );
        write(
            dir,
            "libs/a/Cargo.toml",
            "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "libs/a/src/lib.rs", "");
    });
    let dir = repo.path();
    let manifest = read(dir, "crates/tiny/Cargo.toml");
    write(
        dir,
        "crates/tiny/Cargo.toml",
        &format!(
            "{manifest}\n[dependencies]\nx = {{ path = \"../../libs/a\", package = \"alpha\" }}\n"
        ),
    );
    commit(dir, "ABC-1: a dependency on a renamed member");
    let (_, text) = check_env(dir, &[("CARGO_NET_OFFLINE", Path::new("true"))]);
    assert!(!text.contains("build-input"), "{text}");
    assert!(std::fs::read_dir(&dumps).unwrap().count() > 0, "{text}");
}

// STP-13 AC-5 (DR-8): a data path with glob characters under `crates/*/tests/` is named as it is.
#[test]
fn data_path_with_glob_characters_is_unverified() {
    let (repo, _scripts, dumps) = build_input_repo(|_| {});
    let dir = repo.path();
    for name in ["a[1].json", "a*b.json", "a?.json"] {
        let path = format!("crates/other/tests/data/{name}");
        write(dir, &path, "data\n");
        changed_case(dir, &dumps, name, &path);
    }
}

// STP-28 AC-3: commits that touch only `docs/`, the ledger or a ticket's machine files keep a
// check current.
#[test]
fn docs_commits_keep_a_check_current() {
    fn status_line(dir: &Path) -> String {
        let out = stapel(dir).args(["status", "ABC-1"]).output().unwrap();
        String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .find(|l| l.starts_with("check:"))
            .unwrap_or_default()
            .to_string()
    }
    let repo = cargo_repo();
    let dir = repo.path();
    let head = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let record = format!(
        "{{\"v\":1,\"kind\":\"check\",\"id\":\"c-000000000000\",\"at\":\"2026-01-01T00:00:00Z\",\"ticket\":\"ABC-1\",\"head\":\"{head}\",\"result\":\"pass\",\"steps\":[]}}\n"
    );
    write(dir, ".stapel/tickets/ABC-1/runs.jsonl", &record);
    let pass = format!("check: pass at {}", &head[..7]);
    assert_eq!(status_line(dir), pass);
    write(dir, "docs/a.md", "notes\n");
    commit(dir, "docs only");
    assert_eq!(status_line(dir), pass);
    write(dir, ".stapel/process-ledger.jsonl", "{\"v\":1}\n");
    write(dir, ".stapel/tickets/ABC-1/tokens.jsonl", "{\"v\":1}\n");
    commit(dir, "ledger and tokens");
    assert_eq!(status_line(dir), pass);
    // An uncommitted docs file keeps it current as well.
    write(dir, "docs/b.md", "more\n");
    assert_eq!(status_line(dir), pass);
    // Another path makes it stale, alone or with a docs path.
    write(dir, "crates/tiny/src/x.rs", "pub fn x() {}\n");
    commit(dir, "source with docs");
    let line = status_line(dir);
    assert!(line.starts_with("check: stale"), "{line}");
    assert!(line.contains("crates/tiny/src/x.rs"), "{line}");
}

// ---- STP-35 AC-2: real cargo only at the boundary ----

/// The names of the test functions of this file and the text of each body.
fn test_bodies() -> Vec<(String, String)> {
    let source = include_str!("check.rs");
    let mut out = Vec::new();
    let mut parts = source.split("#[test]\nfn ");
    parts.next();
    for part in parts {
        let name = part.split('(').next().unwrap().to_string();
        let body = part.split("\n}\n").next().unwrap().to_string();
        out.push((name, body));
    }
    out
}

#[test]
fn real_cargo_only_at_the_boundary() {
    let real = ["Cargo", "::Real"].concat();
    let direct = ["\"check\", ", "\"ABC-1\"]"].concat();
    let tests = test_bodies();
    let mut found: Vec<&str> = tests
        .iter()
        .filter(|(name, body)| name != "real_cargo_only_at_the_boundary" && body.contains(&real))
        .map(|(name, _)| name.as_str())
        .collect();
    found.sort_unstable();
    let mut listed = REAL_CARGO.to_vec();
    listed.sort_unstable();
    assert_eq!(
        found, listed,
        "the tests that pass the real cargo are not the list REAL_CARGO"
    );
    assert!(REAL_CARGO.len() <= 30, "{} boundary tests", REAL_CARGO.len());
    for name in REAL_CARGO {
        assert!(
            tests.iter().any(|(n, _)| n == name),
            "{name} in REAL_CARGO is not a test"
        );
    }
    // No test starts a check on its own: every run goes through `check_command`.
    let own: Vec<&str> = tests
        .iter()
        .filter(|(name, body)| name != "real_cargo_only_at_the_boundary" && body.contains(&direct))
        .map(|(name, _)| name.as_str())
        .collect();
    assert!(own.is_empty(), "tests that bypass check_command: {own:?}");
}

// ---- STP-35 AC-3: the time limit bounds the whole check ----

#[test]
fn time_limit_bounds_the_whole_check() {
    let repo = cargo_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    // Every `cargo test` takes 6 s: three steps need 36 s, the limit is 10 s.
    let slow = script(
        scripts.path(),
        "cargo",
        &format!(
            "if [ \"$1\" = test ]; then sleep 6; fi\nexec {} \"$@\"",
            fake_cargo_program()
        ),
    );
    set_cargo_key(dir, &slow);
    set_timeout(dir, 10);
    for n in 1..=3 {
        add_test(
            dir,
            "basic",
            &format!("slow_{n}"),
            "assert_eq!(tiny::add(1, 1), 3);",
        );
        commit(dir, &format!("ABC-1 step {n} RED: a test"));
        commit(dir, &format!("ABC-1 step {n} GREEN: code"));
    }
    let started = std::time::Instant::now();
    let (code, text) = check_with(dir, Cargo::Fake);
    assert_eq!(code, 1, "{text}");
    assert!(
        started.elapsed() < std::time::Duration::from_secs(20),
        "took {:?}\n{text}",
        started.elapsed()
    );
    let reason = "unverified: the time limit of 10 s for the check ran out";
    for label in ["step 3", "suite"] {
        assert!(
            text.lines().any(|l| l.starts_with(&format!("{label}: {reason}"))),
            "{label}:\n{text}"
        );
    }
    let last = run_records(dir).pop().unwrap();
    assert_eq!(last["result"], "fail", "{last}");
}

#[test]
fn time_limit_kills_nested_groups() {
    let repo = cargo_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    // The sleeps run under a path of this test only, so another run's leftovers are not counted, and
    // the guard kills them on every exit, a failed assertion too.
    let nap = scripts.path().join("nap");
    std::os::unix::fs::symlink("/bin/sleep", &nap).unwrap();
    let nap = nap.display().to_string();
    struct Reap(String);
    impl Drop for Reap {
        fn drop(&mut self) {
            let _ = std::process::Command::new("pkill")
                .args(["-f", &self.0])
                .status();
        }
    }
    let _reap = Reap(nap.clone());
    // Job control puts the background sleep into a process group of its own; it stays a child.
    let nested = script(
        scripts.path(),
        "cargo",
        &format!(
            "if [ \"$1\" = test ]; then\n  set -m\n  '{nap}' 303 &\n  '{nap}' 200\nfi\nexec {} \"$@\"",
            fake_cargo_program()
        ),
    );
    set_cargo_key(dir, &nested);
    set_timeout(dir, 10);
    add_test(dir, "basic", "nested", "assert_eq!(tiny::add(1, 1), 3);");
    commit(dir, "ABC-1 step 1 RED: a test");
    commit(dir, "ABC-1 step 1 GREEN: code");
    let started = std::time::Instant::now();
    let (code, text) = check_with(dir, Cargo::Fake);
    assert_eq!(code, 1, "{text}");
    assert!(
        started.elapsed() < std::time::Duration::from_secs(20),
        "took {:?}\n{text}",
        started.elapsed()
    );
    let left = std::process::Command::new("pgrep")
        .args(["-f", &nap])
        .output()
        .unwrap();
    assert!(
        left.stdout.is_empty(),
        "a process of another group survived: {}",
        String::from_utf8_lossy(&left.stdout)
    );
}

// STP-35 AC-3 (XR2-4): after the limit no step is checked out; a post-checkout hook that sleeps
// after the limit makes every checkout after it slow.
#[test]
fn time_limit_stops_the_checkouts() {
    use std::os::unix::fs::PermissionsExt;
    let repo = cargo_repo();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    // The hook sleeps under a path of this test only; the guard kills it on every exit.
    let nap = scripts.path().join("nap");
    std::os::unix::fs::symlink("/bin/sleep", &nap).unwrap();
    let nap = nap.display().to_string();
    struct Reap(String);
    impl Drop for Reap {
        fn drop(&mut self) {
            let _ = std::process::Command::new("pkill")
                .args(["-f", &self.0])
                .status();
        }
    }
    let _reap = Reap(nap.clone());
    // Every `cargo test` takes 6 s: three steps need 36 s, the limit is 10 s.
    let slow = script(
        scripts.path(),
        "cargo",
        &format!(
            "if [ \"$1\" = test ]; then sleep 6; fi\nexec {} \"$@\"",
            fake_cargo_program()
        ),
    );
    set_cargo_key(dir, &slow);
    set_timeout(dir, 10);
    for n in 1..=3 {
        add_test(
            dir,
            "basic",
            &format!("slow_{n}"),
            "assert_eq!(tiny::add(1, 1), 3);",
        );
        commit(dir, &format!("ABC-1 step {n} RED: a test"));
        commit(dir, &format!("ABC-1 step {n} GREEN: code"));
    }
    let started = std::time::Instant::now();
    let begin = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    // From 10 s after the start of the check every checkout takes 5 s.
    let hook = dir.join(".git").join("hooks").join("post-checkout");
    std::fs::write(
        &hook,
        format!(
            "#!/bin/sh\nif [ $(( $(date +%s) - {begin} )) -ge 10 ]; then '{nap}' 5; fi\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (code, text) = check_with(dir, Cargo::Fake);
    let took = started.elapsed();
    assert_eq!(code, 1, "{text}");
    assert!(
        took < std::time::Duration::from_secs(20),
        "took {took:?}\n{text}"
    );
    let reason = "unverified: the time limit of 10 s for the check ran out";
    assert!(
        text.lines().any(|l| l.starts_with(&format!("step 3: {reason}"))),
        "step 3:\n{text}"
    );
}

// STP-35 AC-17: changes under this ticket's folder keep a check current while its Plan section is
// unchanged; any other path, another ticket's folder or a Plan change does not.
#[test]
fn tickets_folder_keeps_the_check() {
    fn line(dir: &Path) -> String {
        let out = stapel(dir).args(["status", "ABC-1"]).output().unwrap();
        String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .find(|l| l.starts_with("check:"))
            .unwrap_or_default()
            .to_string()
    }
    let repo = passing_repo();
    let dir = repo.path();
    let (code, text) = report(&check_command(dir, Cargo::Fake).output().unwrap());
    assert_eq!(code, 0, "{text}");
    let pass = format!("check: pass at {}", short_head(dir));
    assert_eq!(line(dir), pass);
    let checked = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let ticket = ".stapel/tickets/ABC-1/ticket.md";

    // The ticket text outside the Plan, committed.
    edit(dir, ticket, "## Description\n", "## Description\n\nA note.\n");
    commit(dir, "ABC-1: a note in the description");
    assert_eq!(line(dir), pass, "a change outside the Plan");
    // The run log and a new file of this ticket's folder.
    let runs = read(dir, ".stapel/tickets/ABC-1/runs.jsonl");
    write(
        dir,
        ".stapel/tickets/ABC-1/runs.jsonl",
        &format!("{runs}{{\"v\":1,\"kind\":\"other\"}}\n"),
    );
    write(dir, ".stapel/tickets/ABC-1/notes.txt", "a note\n");
    commit(dir, "ABC-1: the run log and a note file");
    assert_eq!(line(dir), pass, "this ticket's folder");
    // Uncommitted as well.
    edit(dir, ticket, "A note.\n", "A longer note.\n");
    assert_eq!(line(dir), pass, "an uncommitted change outside the Plan");

    // A changed Plan section makes the check stale; the same text again makes it current.
    edit(dir, ticket, "## Plan\n", "## Plan\n\nstep 9: a new step\n");
    commit(dir, "ABC-1: a new Plan step");
    let stale = line(dir);
    assert!(stale.starts_with("check: stale"), "{stale}");
    edit(dir, ticket, "step 9: a new step\n", "");
    commit(dir, "ABC-1: the Plan step is gone");
    assert_eq!(line(dir), pass, "the Plan is back");

    // Another ticket's folder.
    write(dir, ".stapel/tickets/ABC-2/ticket.md", "## Description\n\nOther.\n");
    commit(dir, "ABC-2: a ticket");
    let stale = line(dir);
    assert!(
        stale.starts_with("check: stale") && stale.contains(".stapel/tickets/ABC-2/ticket.md"),
        "{stale}"
    );
    std::fs::remove_file(dir.join(".stapel/tickets/ABC-2/ticket.md")).unwrap();
    commit(dir, "ABC-2: gone");
    assert_eq!(line(dir), pass);

    // Source code.
    edit(dir, "crates/tiny/src/lib.rs", "a + b", "b + a");
    commit(dir, "ABC-1: source");
    let stale = line(dir);
    assert!(
        stale.starts_with("check: stale") && stale.contains("crates/tiny/src/lib.rs"),
        "{stale}"
    );
    edit(dir, "crates/tiny/src/lib.rs", "b + a", "a + b");
    commit(dir, "ABC-1: source back");
    assert_eq!(line(dir), pass);

    // Under junit a path of this ticket's folder that a test glob matches makes it stale.
    edit(
        dir,
        ".stapel/stapel.toml",
        "runner = \"cargo\"",
        "runner = \"junit\"\ncommand = \"sh x {file}\"\nreport = \"junit.xml\"\ntests = [\".stapel/tickets/ABC-1/golden/**\"]",
    );
    commit(dir, "ABC-1: junit");
    let new_head = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let runs = read(dir, ".stapel/tickets/ABC-1/runs.jsonl");
    let runs = runs
        .lines()
        .filter(|l| l.contains("\"kind\":\"check\""))
        .map(|l| l.replace(&checked, &new_head))
        .collect::<Vec<_>>()
        .join("\n");
    write(dir, ".stapel/tickets/ABC-1/runs.jsonl", &format!("{runs}\n"));
    assert_eq!(line(dir), format!("check: pass at {}", short_head(dir)));
    write(dir, ".stapel/tickets/ABC-1/notes2.txt", "still a note\n");
    assert_eq!(line(dir), format!("check: pass at {}", short_head(dir)));
    write(dir, ".stapel/tickets/ABC-1/golden/a.txt", "golden\n");
    let stale = line(dir);
    assert!(
        stale.starts_with("check: stale") && stale.contains("golden/a.txt"),
        "{stale}"
    );
}

// STP-85 AC-12: with RED tests in the folders `crates/a` and `crates/a-b`, whose package names differ
// from their folders, `stapel check --list` prints the tests of `a` first (the order of the folders;
// the order of the paths would put `a-b` first).
#[test]
fn list_order_of_folders() {
    let repo = cargo_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/tiny\", \"crates/a\", \"crates/a-b\"]\nresolver = \"2\"\n",
    );
    for (folder, package) in [("a", "zeta"), ("a-b", "alpha")] {
        write(
            dir,
            &format!("crates/{folder}/Cargo.toml"),
            &format!("[package]\nname = \"{package}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        write(dir, &format!("crates/{folder}/src/lib.rs"), "");
    }
    commit(dir, "ABC-1: two more crates");
    write(dir, "crates/a/tests/one.rs", "#[test]\nfn in_a() {}\n");
    write(dir, "crates/a-b/tests/one.rs", "#[test]\nfn in_a_b() {}\n");
    commit(dir, "ABC-1 step 1 RED: tests in two folders");
    let text = list(dir);
    let tests: Vec<String> = step_block(&text, "step 1")
        .into_iter()
        .filter(|l| l.contains("::"))
        .collect();
    assert_eq!(tests, ["a/one::in_a", "a-b/one::in_a_b"], "{text}");
}

// STP-85 AC-13: a Closing list with the name of the test, with the counts of its own file and with more
// text after it, inside the captured output of that test, does not end the output: the state is `Failed`
// at RED and at GREEN.
#[test]
fn captured_list_of_the_same_name() {
    let out = "running 1 test\n\
test t ... FAILED\n\
\n\
failures:\n\
\n\
---- t stdout ----\n\
running 1 test\n\
test t ... FAILED\n\
\n\
failures:\n\
    t\n\
\n\
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\
\n\
more text of the test after the nested list\n\
thread 't' panicked at src/lib.rs:1:1:\n\
boom\n\
\n\
failures:\n\
    t\n\
\n\
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let names = vec!["t".to_string()];
    for at_red in [true, false] {
        let parsed = stapel_core::runner::parse_run(out, &names, Some(101), "basic", at_red);
        let want = std::collections::BTreeMap::from([(
            "t".to_string(),
            stapel_core::runner::TestState::Failed,
        )]);
        assert_eq!(parsed, stapel_core::runner::Parsed::Counted(want));
    }
}

// STP-85 X1-1, X1-2, R1-1: a step run reads the output of one test file, by the rule of the old
// `own_lines`: from the first heading to the last line `failures:` no line is an Own line. The wanted
// results are those of the code of 8be4bbcd, the last commit before the table of ends.
#[test]
fn nested_failures_in_a_step_run() {
    let summary = |failed: usize| {
        format!("test result: FAILED. 0 passed; {failed} failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s")
    };
    let join = |lines: Vec<String>| format!("{}\n", lines.join("\n"));
    let s = |t: &str| t.to_string();
    let counted = |names: &[&str]| {
        let want = names
            .iter()
            .map(|n| (n.to_string(), stapel_core::runner::TestState::Failed))
            .collect();
        stapel_core::runner::Parsed::Counted(want)
    };
    let two = vec!["a".to_string(), "b".to_string()];
    let one = vec!["t".to_string()];

    // X1-1: the captured output of `a` holds a run in which `a` and `b` fail, with the heading of `b`.
    let out = join(vec![
        s("running 2 tests"),
        s("test a ... FAILED"),
        s("test b ... FAILED"),
        s(""),
        s("failures:"),
        s(""),
        s("---- a stdout ----"),
        s("running 2 tests"),
        s("test a ... FAILED"),
        s("test b ... FAILED"),
        s(""),
        s("failures:"),
        s(""),
        s("---- b stdout ----"),
        s("nested boom"),
        s(""),
        s("failures:"),
        s("    a"),
        s("    b"),
        s(""),
        summary(2),
        s(""),
        s("thread 'a' panicked at src/lib.rs:1:1:"),
        s("boom"),
        s(""),
        s("---- b stdout ----"),
        s("thread 'b' panicked at src/lib.rs:2:1:"),
        s("boom"),
        s(""),
        s("failures:"),
        s("    a"),
        s("    b"),
        s(""),
        summary(2),
    ]);
    for at_red in [true, false] {
        let parsed = stapel_core::runner::parse_run(&out, &two, Some(101), "basic", at_red);
        assert_eq!(parsed, counted(&["a", "b"]), "X1-1 at_red {at_red}");
    }

    // X1-2: a finished nested run in which `t` fails, then a nested run of a killed child.
    let out = join(vec![
        s("running 1 test"),
        s("test t ... FAILED"),
        s(""),
        s("failures:"),
        s(""),
        s("---- t stdout ----"),
        s("running 1 test"),
        s("test t ... FAILED"),
        s(""),
        s("failures:"),
        s("    t"),
        s(""),
        summary(1),
        s(""),
        s("running 1 test"),
        s("test t ... "),
        s("thread 't' panicked at src/lib.rs:1:1:"),
        s("boom"),
        s(""),
        s("failures:"),
        s("    t"),
        s(""),
        summary(1),
    ]);
    for at_red in [true, false] {
        let parsed = stapel_core::runner::parse_run(&out, &one, Some(101), "basic", at_red);
        assert_eq!(parsed, counted(&["t"]), "X1-2 at_red {at_red}");
    }

    // R1-1: no closing list ends the Message, and a last `failures:` with the name has no result line.
    // The old code kept the lines before the heading only (and the last `failures:`), so there is no summary.
    let unverified = stapel_core::runner::Parsed::Unverified(
        "the output has 1 running lines and 0 result summaries".to_string(),
    );
    let stops = join(vec![
        s("running 1 test"),
        s("test t ... FAILED"),
        s(""),
        s("failures:"),
        s(""),
        s("---- t stdout ----"),
        s("thread 't' panicked at src/lib.rs:1:1:"),
        s("boom"),
    ]);
    let no_result = join(vec![
        s("running 1 test"),
        s("test t ... FAILED"),
        s(""),
        s("failures:"),
        s(""),
        s("---- t stdout ----"),
        s("boom"),
        s(""),
        s("failures:"),
        s("    t"),
    ]);
    for (what, out) in [("stops in the Message", stops), ("no result line", no_result)] {
        for at_red in [true, false] {
            let parsed = stapel_core::runner::parse_run(&out, &one, Some(101), "basic", at_red);
            assert_eq!(parsed, unverified, "R1-1 {what} at_red {at_red}");
        }
    }
}

// STP-85 AC-16, X1-4: a Message holds 20000 captured Closing lists with the open name and one other name,
// then an exact list whose counts do not fit the file (3 tests, 1 failed). No list agrees, so row 2 ends the
// Message at the exact list. The reader finds the next exact list once, so the time stays small: the
// quadratic code took 32 s in the debug build, the bound is 5 s.
#[test]
fn many_captured_lists() {
    let mut out = String::from("running 3 tests\ntest t ... FAILED\n\nfailures:\n\n---- t stdout ----\nboom\n");
    for _ in 0..20000 {
        out.push_str("failures:\n    t\n    x\n\ntest result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n");
    }
    out.push_str("failures:\n    t\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n");
    let started = std::time::Instant::now();
    let reading = stapel_core::libtest::read(&out);
    let took = started.elapsed();
    let messages: Vec<_> = reading.messages().collect();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].0, "t");
    assert_eq!(messages[0].1.len(), 1 + 20000 * 5);
    assert!(took < std::time::Duration::from_secs(5), "the reader took {took:?}");
}
