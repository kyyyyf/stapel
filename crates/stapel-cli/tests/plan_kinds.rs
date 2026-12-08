//! STP-61: the Kinds table of the Test plan and the Kinds rule of `stapel lint`. No test runs a nested
//! cargo build (STP-4).

mod common;

use common::{git_config, git_in, stapel, stapel_repo};
use std::path::Path;

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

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

/// The exit code and the lines of stdout of `stapel lint KEY`.
fn lint(dir: &Path, key: &str) -> (i32, Vec<String>, String) {
    let out = stapel(dir).args(["lint", key]).output().unwrap();
    let lines = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(String::from)
        .collect();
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
