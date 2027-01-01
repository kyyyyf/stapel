//! STP-61: the Kinds table of the Test plan and the Kinds rule of `stapel lint`. No test runs a nested
//! cargo build (STP-4).

mod common;

use common::{git_config, git_in, stapel, stapel_repo, write};
use std::path::Path;

/// An open ticket by hand: the text and a `state.json` without a base.
fn ticket(dir: &Path, key: &str, text: &str) {
    write(dir, &format!(".stapel/tickets/{key}/ticket.md"), text);
    let state = serde_json::json!({
        "schema_version": 1,
        "key": key,
        "title": "t",
        "confirmations": [],
    });
    write(
        dir,
        &format!(".stapel/tickets/{key}/state.json"),
        &state.to_string(),
    );
}

/// The lines of a `stapel lint` stdout without the summary line of the spec tree that a new project has
/// on by default (STP-69); the line must be there once.
fn without_spec_line(all: Vec<String>, code: Option<i32>) -> Vec<String> {
    let spec = "spec: docs/spec: clean, 0 capabilities, 0 requirements";
    // A refusal (exit 2) prints no summary.
    let want = if code == Some(2) { 0 } else { 1 };
    assert_eq!(all.iter().filter(|l| *l == spec).count(), want, "{all:?}");
    all.into_iter().filter(|l| l != spec).collect()
}

/// The exit code and the lines of stdout of `stapel lint KEY`, without the spec summary line.
fn lint(dir: &Path, key: &str) -> (i32, Vec<String>, String) {
    let out = stapel(dir).args(["lint", key]).output().unwrap();
    let lines = without_spec_line(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(String::from)
            .collect(),
        out.status.code(),
    );
    (
        out.status.code().unwrap_or(-1),
        lines,
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Appends a target and a guards folder to the `stapel.toml` that `stapel init` made in `dir`.
fn set_target(dir: &Path) {
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [0, 100]\n",
    );
    std::fs::write(&toml, text).unwrap();
}

const MISSING: &str = "ABC-1: the Test plan has no Kinds table";

// AC-3: a Test plan with no Kinds table is one fault and no other Kinds check runs.
#[test]
fn kinds_table_missing() {
    let repo = stapel_repo();
    let dir = repo.path();
    set_target(dir);
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    let plan = "## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n| One | a | `x::one` |\n";

    // No `### Kinds` at all: the planned test has no kind, but only the missing table is said.
    ticket(dir, "ABC-1", &format!("# ABC-1\n\n{plan}"));
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, [MISSING]);

    // A `### Kinds` table with another header.
    ticket(
        dir,
        "ABC-1",
        &format!("# ABC-1\n\n{plan}\n### Kinds\n\n| Level | Kind | Tests |\n|---|---|---|\n| unit | example | `x::one` |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, [MISSING]);

    // The Kinds table under another `##` section.
    ticket(
        dir,
        "ABC-1",
        &format!("# ABC-1\n\n{plan}\n## Notes\n\n### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n| unit | example | `x::one` |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, [MISSING]);
}

// AC-1: a planned test in no Kinds row is one line each; two forms of one name are two tests.
#[test]
fn test_without_kind() {
    let repo = stapel_repo();
    let dir = repo.path();
    set_target(dir);
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    let plan = "## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
                | One | a | `x::one`, `x::two` |\n| Two | b | `a::b` |\n\n\
                | Input | Cases | Tests |\n|---|---|---|\n| Three | c | `x::three` |\n\n\
                ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n\
                | unit | example | `x::one` |\n| unit | example | `y::x::three`, `z::a::b` |\n";
    ticket(dir, "ABC-1", &format!("# ABC-1\n\n{plan}"));
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(
        lines,
        [
            "ABC-1: x::two has no kind in the Kinds table",
            "ABC-1: a::b has no kind in the Kinds table",
            "ABC-1: x::three has no kind in the Kinds table",
        ]
    );
}

// AC-2: a Kinds row with a level or a technique that is no known name; a level that only a rule of
// `stapel.toml` adds to the shipped one is known.
#[test]
fn unknown_kind() {
    let repo = stapel_repo();
    let dir = repo.path();
    set_target(dir);
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    let plan = |rows: &str| {
        format!(
            "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
             | One | a | `x::one`, `x::two`, `x::three` |\n\n\
             ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n{rows}"
        )
    };

    ticket(
        dir,
        "ABC-1",
        &plan("| huge | example | `x::one` |\n| unit | example | `x::two`, `x::three` |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1: Kinds row huge example: unknown level huge"]);

    ticket(
        dir,
        "ABC-1",
        &plan("| unit | fuzz | `x::one` |\n| unit | example | `x::two`, `x::three` |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1: Kinds row unit fuzz: unknown technique fuzz"]);

    ticket(
        dir,
        "ABC-1",
        &plan("| huge | fuzz | `x::one` |\n| unit | example | `x::two`, `x::three` |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(
        lines,
        [
            "ABC-1: Kinds row huge fuzz: unknown level huge",
            "ABC-1: Kinds row huge fuzz: unknown technique fuzz",
        ]
    );

    // A level that a project rule adds a rule to is known.
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[[pyramid.level]]\nname = \"component\"\npath = \"tests/guards/**\"\n");
    std::fs::write(&toml, text).unwrap();
    ticket(
        dir,
        "ABC-1",
        &plan("| component | example | `x::one`, `x::two`, `x::three` |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 0, "{lines:?} {err}");
    assert_eq!(lines, ["lint: ABC-1 clean"]);
}

// AC-25: a Kinds row with an empty level or technique cell has its own line, not the AC-2 line.
#[test]
fn empty_kind_cell() {
    let repo = stapel_repo();
    let dir = repo.path();
    set_target(dir);
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    let plan = |rows: &str| {
        format!(
            "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
             | One | a | `x::one`, `x::two` |\n\n\
             ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n{rows}"
        )
    };

    ticket(
        dir,
        "ABC-1",
        &plan("| | example | `x::one` |\n| unit | example | `x::two` |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1: a Kinds row has an empty level"]);

    ticket(
        dir,
        "ABC-1",
        &plan("| unit | | `x::one` |\n| unit | example | `x::two` |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1: a Kinds row has an empty technique"]);
}

// AC-12: a Kinds row that names no test is one line; a name with no `::` is no test.
#[test]
fn row_without_test() {
    let repo = stapel_repo();
    let dir = repo.path();
    set_target(dir);
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    let plan = |rows: &str| {
        format!(
            "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
             | One | a | `x::one` |\n\n\
             ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n{rows}"
        )
    };

    ticket(
        dir,
        "ABC-1",
        &plan("| unit | example | `x::one` |\n| unit | golden | — |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1: Kinds row unit golden names no test"]);

    ticket(
        dir,
        "ABC-1",
        &plan("| unit | example | `x::one` |\n| unit | golden | `plain` |\n| unit | property-based | |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(
        lines,
        [
            "ABC-1: Kinds row unit golden names no test",
            "ABC-1: Kinds row unit property-based names no test",
        ]
    );
}

// AC-13: a test in two Kinds rows is one line, however many rows name it; a test twice in one row is
// no fault.
#[test]
fn test_of_two_kinds() {
    let repo = stapel_repo();
    let dir = repo.path();
    set_target(dir);
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    let plan = |rows: &str| {
        format!(
            "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
             | One | a | `x::one`, `x::two` |\n\n\
             ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n{rows}"
        )
    };

    ticket(
        dir,
        "ABC-1",
        &plan(
            "| unit | example | `x::one`, `x::two` |\n| unit | golden | `x::one` |\n\
             | unit | property-based | `x::one` |\n",
        ),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1: x::one has two kinds"]);

    ticket(
        dir,
        "ABC-1",
        &plan("| unit | example | `x::one`, `x::one`, `x::two` |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 0, "{lines:?} {err}");
    assert_eq!(lines, ["lint: ABC-1 clean"]);
}

// AC-4: with no target, or for a closed ticket, no Kinds rule runs: the output and the exit code are
// those of the same ticket with no Kinds table.
#[test]
fn no_target_no_rule() {
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    let plan = "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
                | One | a | `x::one`, `x::two` |\n";
    // Faults of every Kinds check: a test with no kind, an unknown level and technique, a row with
    // no test, a test of two kinds.
    let faulty = format!(
        "{plan}\n### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n\
         | huge | fuzz | `x::one` |\n| unit | example | `x::one` |\n| unit | golden | — |\n"
    );
    let close = |dir: &Path, text: &str| {
        write(dir, ".stapel/tickets/ABC-1/ticket.md", text);
        let state = serde_json::json!({
            "schema_version": 1,
            "key": "ABC-1",
            "title": "t",
            "confirmations": [],
            "closed": {"by": "test-user", "at": "2026-01-01T00:00:00Z", "reason": "done"},
        });
        write(dir, ".stapel/tickets/ABC-1/state.json", &state.to_string());
    };

    // No target: a Kinds fault is no fault.
    ticket(dir, "ABC-1", &faulty);
    let with = lint(dir, "ABC-1");
    ticket(dir, "ABC-1", plan);
    let without = lint(dir, "ABC-1");
    assert_eq!(with, without, "no target");
    assert!(!with.1.iter().any(|l| l.contains("Kinds")), "{with:?}");

    // A target and a closed ticket with a Kinds fault.
    set_target(dir);
    close(dir, &faulty);
    let with = lint(dir, "ABC-1");
    close(dir, plan);
    let without = lint(dir, "ABC-1");
    assert_eq!(with, without, "closed");
    assert!(!with.1.iter().any(|l| l.contains("Kinds")), "{with:?}");

    // A closed ticket with a Kinds fault and a bad target: the target is not read.
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(&toml, text.replace("unit = [0, 100]", "unit = [60, 40]")).unwrap();
    close(dir, &faulty);
    let with = lint(dir, "ABC-1");
    close(dir, plan);
    let without = lint(dir, "ABC-1");
    assert_eq!(with, without, "closed, bad target");
    assert_ne!(with.0, 2, "{with:?}");
    assert!(!with.1.iter().any(|l| l.contains("Kinds")), "{with:?}");
}

// AC-4 (fix XR1-1): a bad `[pyramid] tolerance` with no `[pyramid.target]` changes nothing.
#[test]
fn tolerance_without_target() {
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    let plan = "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
                | One | a | `x::one` |\n";
    ticket(dir, "ABC-1", plan);
    let before = lint(dir, "ABC-1");
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[pyramid]\ntolerance = 200\n");
    std::fs::write(&toml, text).unwrap();
    let after = lint(dir, "ABC-1");
    assert_eq!(before, after, "bad tolerance, no target");
    assert_ne!(after.0, 2, "{after:?}");
}

use stapel_testkit::fake_cargo_path;

// AC-5: a level that moves away from its target after the ticket needs a Decision; the planned tests
// that the working tree already holds count once; the reference pyramid of a baseline of 0 is the
// counted one.
#[test]
fn departure_needs_decision() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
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
    // 7 unit tests and 3 system tests, the baseline of the same counts.
    let mut units = String::new();
    for i in 0..7 {
        units.push_str(&format!("// stapel: level=unit\n#[test]\nfn unit_{i}() {{}}\n"));
    }
    write(dir, "crates/tiny/tests/u.rs", &units);
    let mut systems = String::new();
    for i in 0..3 {
        systems.push_str(&format!("// stapel: level=system\n#[test]\nfn sys_{i}() {{}}\n"));
    }
    write(dir, "crates/tiny/tests/s.rs", &systems);
    write(
        dir,
        "guards/pyramid.toml",
        "[levels]\nunit = 7\ncomponent = 0\nlibrary-api = 0\nsystem = 3\ne2e = 0\n",
    );
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [70, 100]\n",
    );
    std::fs::write(&toml, text).unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let lint = |dir: &Path| {
        let out = stapel(dir)
            .args(["lint", "ABC-1"])
            .env("HOME", &home)
            .output()
            .unwrap();
        let lines = without_spec_line(
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(String::from)
                .collect(),
            out.status.code(),
        );
        (
            out.status.code().unwrap_or(-1),
            lines,
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let plan = |tests: &str, rows: &str| {
        format!(
            "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
             | One | a | {tests} |\n\n\
             ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n{rows}"
        )
    };
    let departs = |after: &str, before: &str| {
        format!(
            "ABC-1: level unit moves away from its target: distance {after} after the ticket, \
             {before} before; add a dated Decision (pyramid, unit) with its reason"
        )
    };

    // Two planned system tests that no file holds: 7 unit of 12 is 58.3 %, 11.7 points below 70.
    ticket(
        dir,
        "ABC-1",
        &plan(
            "`ghost::s1`, `ghost::s2`",
            "| system | example | `ghost::s1`, `ghost::s2` |\n",
        ),
    );
    let (code, lines, err) = lint(dir);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, [departs("11.7", "0.0")]);

    // Two planned unit tests: 9 unit of 12 is 75 %, inside its range.
    ticket(
        dir,
        "ABC-1",
        &plan(
            "`ghost::u1`, `ghost::u2`",
            "| unit | example | `ghost::u1`, `ghost::u2` |\n",
        ),
    );
    let (code, lines, err) = lint(dir);
    assert_eq!(code, 0, "{lines:?} {err}");
    assert_eq!(lines, ["lint: ABC-1 clean"]);

    // One planned test is written in the working tree and not committed: it counts once. Counted twice,
    // 7 unit of 13 would be 16.2 points below 70.
    write(
        dir,
        "crates/tiny/tests/fresh.rs",
        "// stapel: level=system\n#[test]\nfn fresh_sys() {}\n",
    );
    ticket(
        dir,
        "ABC-1",
        &plan(
            "`fresh::fresh_sys`, `ghost::s2`",
            "| system | example | `fresh::fresh_sys`, `ghost::s2` |\n",
        ),
    );
    let (code, lines, err) = lint(dir);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, [departs("11.7", "0.0")]);

    // A baseline of all 0 counts as the counted tests (7 unit, 4 system): against the range from 80,
    // 16.4 points before and 10.8 after two planned unit tests.
    write(
        dir,
        "guards/pyramid.toml",
        "[levels]\nunit = 0\ncomponent = 0\nlibrary-api = 0\nsystem = 0\ne2e = 0\n",
    );
    let text = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(&toml, text.replace("unit = [70, 100]", "unit = [80, 100]")).unwrap();
    ticket(
        dir,
        "ABC-1",
        &plan(
            "`ghost::u1`, `ghost::u2`",
            "| unit | example | `ghost::u1`, `ghost::u2` |\n",
        ),
    );
    let (code, lines, err) = lint(dir);
    assert_eq!(code, 0, "{lines:?} {err}");
    assert_eq!(lines, ["lint: ABC-1 clean"]);
}

// AC-6: a dated pyramid Decision with a reason, outside a code block, for the level byte for byte, lets
// the level depart; every other form does not, and a Decision of a level that does not depart is no fault.
#[test]
fn decision_allows_departure() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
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
    let mut units = String::new();
    for i in 0..7 {
        units.push_str(&format!("// stapel: level=unit\n#[test]\nfn unit_{i}() {{}}\n"));
    }
    write(dir, "crates/tiny/tests/u.rs", &units);
    let mut systems = String::new();
    for i in 0..3 {
        systems.push_str(&format!("// stapel: level=system\n#[test]\nfn sys_{i}() {{}}\n"));
    }
    write(dir, "crates/tiny/tests/s.rs", &systems);
    write(
        dir,
        "guards/pyramid.toml",
        "[levels]\nunit = 7\ncomponent = 0\nlibrary-api = 0\nsystem = 3\ne2e = 0\n",
    );
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [70, 100]\n",
    );
    std::fs::write(&toml, text).unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let lint = |dir: &Path| {
        let out = stapel(dir)
            .args(["lint", "ABC-1"])
            .env("HOME", &home)
            .output()
            .unwrap();
        let lines = without_spec_line(
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(String::from)
                .collect(),
            out.status.code(),
        );
        (
            out.status.code().unwrap_or(-1),
            lines,
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    // Two planned system tests that no file holds: the unit level departs by 11.7 points.
    let with = |extra: &str| {
        format!(
            "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
             | One | a | `ghost::s1`, `ghost::s2` |\n\n\
             ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n\
             | system | example | `ghost::s1`, `ghost::s2` |\n\n{extra}"
        )
    };
    let departs = "ABC-1: level unit moves away from its target: distance 11.7 after the ticket, \
                   0.0 before; add a dated Decision (pyramid, unit) with its reason";

    // The forms that do not count: the lint still prints the line of AC-5.
    let bad = [
        "- 2026-12-08: Decision (pyramid, system): the system tests are needed\n",
        "- Decision (pyramid, unit): the system tests are needed\n",
        "- 2026-12-08: Decision (pyramid): the system tests are needed\n",
        "- 2026-12-08: Decision (pyramid, Unit): the system tests are needed\n",
        "```\n- 2026-12-08: Decision (pyramid, unit): the system tests are needed\n```\n",
        "- 2026-12-08: Decision (pyramid, unit):   \n",
    ];
    for extra in bad {
        ticket(dir, "ABC-1", &with(extra));
        let (code, lines, err) = lint(dir);
        assert_eq!(code, 1, "{extra:?} {lines:?} {err}");
        assert_eq!(lines, [departs], "{extra:?}");
    }

    // A Decision for the level lets it depart.
    ticket(
        dir,
        "ABC-1",
        &with("- 2026-12-08: Decision (pyramid, unit): the system tests are needed\n"),
    );
    let (code, lines, err) = lint(dir);
    assert_eq!(code, 0, "{lines:?} {err}");
    assert_eq!(lines, ["lint: ABC-1 clean"]);

    // A Decision of a level that does not depart is no fault.
    ticket(
        dir,
        "ABC-1",
        &with(
            "- 2026-12-08: Decision (pyramid, unit): the system tests are needed\n\
             - 2026-12-08: Decision (pyramid, e2e): no e2e test is added\n",
        ),
    );
    let (code, lines, err) = lint(dir);
    assert_eq!(code, 0, "{lines:?} {err}");
    assert_eq!(lines, ["lint: ABC-1 clean"]);
}

// AC-7: tests that cannot be counted give a warning on stderr; the table checks still run and no
// departure is checked.
#[test]
fn count_fault_warns() {
    let repo = stapel_repo();
    let dir = repo.path();
    set_target(dir);
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "pub fn f() {}\n#[test]\nfn u() {}\n");
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    let plan = |rows: &str| {
        format!(
            "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
             | One | a | `x::one`, `x::two` |\n\n\
             ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n{rows}"
        )
    };
    let warned = |err: &str, what: &str| {
        let lines: Vec<&str> = err
            .lines()
            .filter(|l| l.starts_with("warning: ABC-1: pyramid not counted: "))
            .collect();
        assert_eq!(lines.len(), 1, "{what}: {err}");
        assert!(lines[0].contains("grammar library"), "{what}: {err}");
    };

    // The grammar library of Rust is missing; a Kinds fault is still printed.
    ticket(
        dir,
        "ABC-1",
        &plan("| unit | example | `x::one` |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1: x::two has no kind in the Kinds table"]);
    warned(&err, "cargo");

    // A clean table: the warning, and no departure.
    ticket(
        dir,
        "ABC-1",
        &plan("| unit | example | `x::one`, `x::two` |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 0, "{lines:?} {err}");
    assert_eq!(lines, ["lint: ABC-1 clean"]);
    warned(&err, "cargo clean");

    // A junit project with a test file and no report, and no grammar library of TypeScript.
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(
        &toml,
        text.replace(
            "runner = \"cargo\"\ntimeout_secs = 3600",
            "runner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"",
        ),
    )
    .unwrap();
    write(dir, "a.test.ts", "it('works', () => {});\n");
    git_in(dir, &["add", "a.test.ts"]);
    ticket(
        dir,
        "ABC-1",
        &plan("| unit | example | `x::one` |\n"),
    );
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1: x::two has no kind in the Kinds table"]);
    warned(&err, "junit");
}

// AC-14: a bad baseline is one line with its path and reason, exit 1, and no departure check.
#[test]
fn bad_baseline_fails() {
    let repo = stapel_repo();
    let dir = repo.path();
    set_target(dir);
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
         | One | a | `x::one` |\n\n\
         ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n| unit | example | `x::one` |\n",
    );
    for (text, reason) in [
        ("[levels]\nunit = -1\n", "unit is not a whole number of 0 or more"),
        ("this is = = not toml\n", ""),
    ] {
        write(dir, "guards/pyramid.toml", text);
        let (code, lines, err) = lint(dir, "ABC-1");
        assert_eq!(code, 1, "{text:?} {lines:?} {err}");
        assert_eq!(lines.len(), 1, "{text:?} {lines:?} {err}");
        let prefix = "ABC-1: bad baseline guards/pyramid.toml: ";
        assert!(lines[0].starts_with(prefix), "{text:?} {lines:?}");
        assert!(lines[0][prefix.len()..].starts_with(reason), "{text:?} {lines:?}");
        assert!(lines[0].len() > prefix.len(), "{text:?} {lines:?}");
    }
}

// AC-15: a bad target of an open ticket is a refusal: exit 2, the STP-57 line on stderr, no stdout.
#[test]
fn bad_target_refused() {
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
         | One | a | `x::one` |\n",
    );
    let toml = dir.join(".stapel/stapel.toml");
    let original = std::fs::read_to_string(&toml).unwrap();
    for (target, line) in [
        ("unit = [60, 40]\n", "stapel: stapel.toml: pyramid.target.unit: low above high"),
        ("huge = [0, 10]\n", "stapel: stapel.toml: pyramid.target.huge: unknown level"),
    ] {
        let mut text = original.clone();
        text.push_str(
            "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
             [pyramid.target]\n",
        );
        text.push_str(target);
        std::fs::write(&toml, text).unwrap();
        let (code, lines, err) = lint(dir, "ABC-1");
        assert_eq!(code, 2, "{target:?} {lines:?} {err}");
        assert!(lines.is_empty(), "{target:?} {lines:?}");
        assert!(err.lines().any(|l| l == line), "{target:?} {err}");
    }
}

// AC-21 (fix XR1-3, XR2-2, CR3-1, XR3-1): with a target, a rule file or a runner that cannot be read is a
// refusal: exit 2, the line that `stapel pyramid` prints for it, no stdout.
#[test]
fn bad_rules_refused() {
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
         | One | a | `x::one` |\n",
    );
    let toml = dir.join(".stapel/stapel.toml");
    let original = std::fs::read_to_string(&toml).unwrap();
    let rest = "[guards]\ndir = \"guards\"\n\n[pyramid.target]\nunit = [0, 100]\n";
    for (extra, want) in [
        (
            format!("\n[pyramid]\nlevel = 1\n\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n{rest}"),
            Some("stapel: stapel.toml: pyramid.level: "),
        ),
        (
            format!("\n[check]\nrunner = \"junit\"\ncommand = \"true {{file}}\"\nreport = \"junit.xml\"\ntimeout_secs = 3600\n\n{rest}"),
            None,
        ),
    ] {
        let _ = std::fs::remove_file(dir.join(".stapel/config/test-kinds/junit.toml"));
        std::fs::write(&toml, format!("{original}{extra}")).unwrap();
        let reference = stapel(dir).args(["pyramid", "--list"]).output().unwrap();
        assert_eq!(reference.status.code(), Some(2), "{extra}");
        let reference = String::from_utf8_lossy(&reference.stderr).into_owned();
        let line = reference
            .lines()
            .find(|l| l.starts_with("stapel: "))
            .unwrap_or_else(|| panic!("{extra}: {reference}"))
            .to_string();
        if let Some(prefix) = want {
            assert!(line.starts_with(prefix), "{line}");
        }
        let (code, lines, err) = lint(dir, "ABC-1");
        assert_eq!(code, 2, "{extra} {lines:?} {err}");
        assert!(lines.is_empty(), "{extra} {lines:?}");
        assert!(err.lines().any(|l| l == line), "{extra} want {line:?} in {err}");
    }
}

// AC-20: the count of the Kinds rule stores no index cache; an open ticket with a target and no base
// commit leaves `.stapel/index/` absent.
#[test]
fn lint_count_stores_no_index() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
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
    write(
        dir,
        "crates/tiny/tests/u.rs",
        "// stapel: level=unit\n#[test]\nfn unit_0() {}\n",
    );
    set_target(dir);
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
         | One | a | `ghost::u1` |\n\n\
         ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n\
         | unit | example | `ghost::u1` |\n",
    );
    assert!(!dir.join(".stapel/index").exists());
    let out = stapel(dir)
        .args(["lint", "ABC-1"])
        .env("HOME", &home)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{} {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!dir.join(".stapel/index").exists());
}

// AC-24 (fix XR3-2): the AC-20 fixture, and the count succeeded: no `pyramid not counted` line.
#[test]
fn counted_lint_stores_no_index() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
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
    write(
        dir,
        "crates/tiny/tests/u.rs",
        "// stapel: level=unit\n#[test]\nfn unit_0() {}\n",
    );
    set_target(dir);
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
         | One | a | `ghost::u1` |\n\n\
         ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n\
         | unit | example | `ghost::u1` |\n",
    );
    assert!(!dir.join(".stapel/index").exists());
    let out = stapel(dir)
        .args(["lint", "ABC-1"])
        .env("HOME", &home)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{} {err}",
        String::from_utf8_lossy(&out.stdout),
    );
    assert!(
        !err.lines().any(|l| l.contains("pyramid not counted")),
        "{err}"
    );
    assert!(!dir.join(".stapel/index").exists());
}

// AC-23 (fix XR1-4): two departing levels are two AC-5 lines in the order of the rule file.
#[test]
fn two_departing_levels() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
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
    // 14 unit tests and 1 e2e test, no baseline: both levels are inside their ranges now.
    let mut units = String::new();
    for i in 0..14 {
        units.push_str(&format!("// stapel: level=unit\n#[test]\nfn unit_{i}() {{}}\n"));
    }
    write(dir, "crates/tiny/tests/u.rs", &units);
    write(
        dir,
        "crates/tiny/tests/e.rs",
        "// stapel: level=e2e\n#[test]\nfn e2e_0() {}\n",
    );
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [70, 100]\ne2e = [5, 100]\n",
    );
    std::fs::write(&toml, text).unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();

    // Eight planned system tests: 23 tests, 14 unit is 60.9 %, 1 e2e is 4.3 %.
    let names: Vec<String> = (1..=8).map(|i| format!("`ghost::s{i}`")).collect();
    let names = names.join(", ");
    ticket(
        dir,
        "ABC-1",
        &format!(
            "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
             | One | a | {names} |\n\n\
             ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n\
             | system | example | {names} |\n"
        ),
    );
    let out = stapel(dir)
        .args(["lint", "ABC-1"])
        .env("HOME", &home)
        .output()
        .unwrap();
    let lines = without_spec_line(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(String::from)
            .collect(),
        out.status.code(),
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{lines:?} {err}");
    assert_eq!(
        lines,
        [
            "ABC-1: level unit moves away from its target: distance 9.1 after the ticket, \
             0.0 before; add a dated Decision (pyramid, unit) with its reason",
            "ABC-1: level e2e moves away from its target: distance 0.7 after the ticket, \
             0.0 before; add a dated Decision (pyramid, e2e) with its reason",
        ]
    );
}

// STP-87 AC-5: the Test plan, the Kinds table and a pyramid Decision follow the Terms: a bar in backticks
// splits no cell, a table has at most three blanks before it and a separator, and a Block line (a Fence
// of four backticks holding a line of three, a Comment) hides its lines.
#[test]
fn kinds_by_the_one_rule() {
    let repo = stapel_repo();
    let dir = repo.path();
    set_target(dir);
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    let text = "# ABC-1\n\n## Test plan\n\n\
        | Category | Cases | Tests |\n|---|---|---|\n| Bar | `a|b` | `x::bar` |\n| Done | ok | `x::kept` |\n\n\
        \x20  | Category | Cases | Tests |\n\x20  |---|---|---|\n\x20  | Blanks | three | `x::blanks` |\n\n\
        | Category | Cases | Tests |\n| NoSepOne | n | `x::nosepone` |\n| NoSepTwo | n | `x::nosep` |\n\n\
        ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n| unit | example | `x::kept` |\n\n\
        ````\n```\n| Category | Cases | Tests |\n|---|---|---|\n| Fenced | f | `x::fenced` |\n````\n";
    ticket(dir, "ABC-1", text);
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(
        lines,
        [
            "ABC-1: x::bar has no kind in the Kinds table",
            "ABC-1: x::blanks has no kind in the Kinds table",
        ]
    );

    // A Kinds table with no separator is no table.
    let text = "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n| One | a | `x::one` |\n\n\
        ### Kinds\n\n| Level | Technique | Tests |\n| unit | example | `x::one` |\n";
    ticket(dir, "ABC-1", text);
    let (code, lines, err) = lint(dir, "ABC-1");
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, [MISSING]);

    // A Decision in a Comment and in a Fence of four backticks is no Decision.
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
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
    let mut units = String::new();
    for i in 0..7 {
        units.push_str(&format!("// stapel: level=unit\n#[test]\nfn unit_{i}() {{}}\n"));
    }
    write(dir, "crates/tiny/tests/u.rs", &units);
    let mut systems = String::new();
    for i in 0..3 {
        systems.push_str(&format!("// stapel: level=system\n#[test]\nfn sys_{i}() {{}}\n"));
    }
    write(dir, "crates/tiny/tests/s.rs", &systems);
    write(
        dir,
        "guards/pyramid.toml",
        "[levels]\nunit = 7\ncomponent = 0\nlibrary-api = 0\nsystem = 3\ne2e = 0\n",
    );
    let toml = dir.join(".stapel/stapel.toml");
    let mut config = std::fs::read_to_string(&toml).unwrap();
    config.push_str(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [70, 100]\n",
    );
    std::fs::write(&toml, config).unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let departs = "ABC-1: level unit moves away from its target: distance 11.7 after the ticket, \
                   0.0 before; add a dated Decision (pyramid, unit) with its reason";
    let decision = "- 2026-12-08: Decision (pyramid, unit): the system tests are needed\n";
    for extra in [
        format!("<!--\n{decision}-->\n"),
        format!("````\n```\n{decision}````\n"),
    ] {
        let text = format!(
            "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
             | One | a | `ghost::s1`, `ghost::s2` |\n\n\
             ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n\
             | system | example | `ghost::s1`, `ghost::s2` |\n\n{extra}"
        );
        ticket(dir, "ABC-1", &text);
        let out = stapel(dir)
            .args(["lint", "ABC-1"])
            .env("HOME", &home)
            .output()
            .unwrap();
        let lines = without_spec_line(
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(String::from)
                .collect(),
            out.status.code(),
        );
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{extra:?} {lines:?} {err}");
        assert_eq!(lines, [departs], "{extra:?}");
    }
}

// STP-87 AC-5: a Fence or a Comment that no line closes hides the rest of its own section: the Kinds
// table after it is no table, and the Test plan has no Kinds table.
#[test]
fn open_block_hides_its_section() {
    let repo = stapel_repo();
    let dir = repo.path();
    set_target(dir);
    git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    for open in ["```", "<!--"] {
        let text = format!(
            "# ABC-1\n\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n| One | a | `x::one` |\n\n\
             {open}\n\n### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n| unit | example | `x::one` |\n"
        );
        ticket(dir, "ABC-1", &text);
        let (code, lines, err) = lint(dir, "ABC-1");
        assert_eq!(code, 1, "{open} {lines:?} {err}");
        assert_eq!(lines, [MISSING], "{open}");
    }
}
