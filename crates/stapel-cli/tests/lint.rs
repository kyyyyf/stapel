//! STP-28: `stapel lint [KEY]`: a test a ticket names does not exist, a step test no ticket names.

mod common;

use common::{commit_in as commit, git_config, git_in, junit_repo, stapel, stapel_repo, write};
use std::path::Path;

/// A ticket folder by hand: the text and a `state.json` without a base, closed or open.
fn ticket(dir: &Path, key: &str, text: &str, closed: bool) {
    write(dir, &format!(".stapel/tickets/{key}/ticket.md"), text);
    let mut state = serde_json::json!({
        "schema_version": 1,
        "key": key,
        "title": "t",
        "confirmations": [],
    });
    if closed {
        state["closed"] = serde_json::json!({
            "by": "test-user",
            "at": "2026-01-01T00:00:00Z",
            "reason": "done",
        });
    }
    write(
        dir,
        &format!(".stapel/tickets/{key}/state.json"),
        &state.to_string(),
    );
}

/// The exit code, the lines of stdout and the text of stderr of `stapel lint <args>`; the summary line
/// of the spec tree, which a new project has on by default (STP-69), must be there once and is left out.
fn lint(dir: &Path, args: &[&str]) -> (i32, Vec<String>, String) {
    let out = stapel(dir).arg("lint").args(args).output().unwrap();
    let all: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(String::from)
        .collect();
    let spec = "spec: docs/spec: clean, 0 capabilities, 0 requirements";
    // A refusal (exit 2) prints no summary.
    let want = if out.status.code() == Some(2) { 0 } else { 1 };
    assert_eq!(all.iter().filter(|l| *l == spec).count(), want, "{all:?}");
    let lines = all.into_iter().filter(|l| l != spec).collect();
    (
        out.status.code().unwrap_or(-1),
        lines,
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A stapel repository with a git identity and the test file `crates/stapel-core/tests/x.rs`
/// holding the tests `names`, not yet committed.
fn cargo_repo(names: &[&str]) -> tempfile::TempDir {
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
    write(dir, "crates/stapel-core/tests/x.rs", &x_source(names));
    repo
}

fn x_source(names: &[&str]) -> String {
    names
        .iter()
        .map(|n| format!("#[test]\nfn {n}() {{}}\n\n"))
        .collect()
}

// AC-29: a Checked test that does not exist at HEAD is reported.
#[test]
fn names_a_missing_test() {
    let repo = cargo_repo(&["here"]);
    let dir = repo.path();
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n## Proof\n\n| Criterion | Claim | Tests |\n|---|---|---|\n| AC-1 | one | `x::here`, `x::gone` |\n\n\
         | AC-9 | no header | `x::hdrless_gone` |\n",
        true,
    );
    ticket(
        dir,
        "ABC-2",
        "# ABC-2\n\n## Spec\n\n| Criterion | Claim | Tests |\n|---|---|---|\n| AC-1 | rows of an open ticket are plans | `x::row_gone` |\n\n\
         ## Plan\n\n1. First (tests `x::here`, `x::gone_one`): `a.rs`.\n\
         2. Second (test `x::gone_two`): `b.rs`.\n",
        false,
    );
    commit(dir, "base");
    commit(dir, "ABC-2 step 1 RED: first");
    commit(dir, "ABC-2 step 1 GREEN: first");
    commit(dir, "ABC-2 step 2 RED: second");

    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1 names x::gone, which does not exist"]);

    // Step 1 has a GREEN, step 2 has none, and the rows of an open ticket are plans.
    let (code, lines, err) = lint(dir, &["ABC-2"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-2 names x::gone_one, which does not exist"]);
}

// AC-30, AC-31: a step test of the ticket's RED commits that exists and that no ticket names in a
// table row is reported; the three cargo forms of a name count.
#[test]
fn step_test_named_by_no_ticket() {
    let repo = cargo_repo(&[]);
    let dir = repo.path();
    ticket(dir, "ABC-1", "# ABC-1\n", false);
    ticket(dir, "ABC-2", "# ABC-2\n", false);
    commit(dir, "base");
    write(
        dir,
        "crates/stapel-core/tests/x.rs",
        &x_source(&["by_stem", "by_suffix", "by_dir", "by_plan", "nobody"]),
    );
    commit(dir, "ABC-1 step 1 RED: five tests");
    // Named in a table row by the ticket (`x::t`, `stapel-core/x::t`), by another ticket
    // (`core::x::t`); a Plan step is no table row.
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n## Spec\n\n| Criterion | Claim | Tests |\n|---|---|---|\n| AC-1 | a | `x::by_stem`, `stapel-core/x::by_dir` |\n\n\
         ## Plan\n\n1. Five (tests `x::by_plan`): `x.rs`.\n",
        false,
    );
    ticket(
        dir,
        "ABC-2",
        "# ABC-2\n\n| Criterion | Claim | Tests |\n|---|---|---|\n| AC-1 | b | `core::x::by_suffix` |\n\n\
         | AC-9 | no header | `x::by_plan` |\n",
        false,
    );

    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(
        lines,
        [
            "stapel-core/x::by_plan is a step test of ABC-1 and no ticket names it",
            "stapel-core/x::nobody is a step test of ABC-1 and no ticket names it",
        ]
    );

    // Naming the rest in a row of any ticket makes it clean.
    ticket(
        dir,
        "ABC-2",
        "# ABC-2\n\n| Criterion | Claim | Tests |\n|---|---|---|\n| AC-1 | b | `core::x::by_suffix`, `x::by_plan`, `x::nobody` |\n",
        false,
    );
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(
        (code, lines),
        (0, vec!["lint: ABC-1 clean".to_string()]),
        "{err}"
    );
}

// AC-31: the junit name is `<test file>::<name>`.
#[test]
fn lint_under_junit() {
    let repo = junit_repo();
    let dir = repo.dir();
    ticket(dir, "ABC-1", "# ABC-1\n", false);
    write(
        dir,
        "src/a.test.ts",
        "describe(\"a\", () => {});\nit(\"a b\", () => {});\n",
    );
    commit(dir, "ABC-1 step 1 RED: a b");

    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(
        lines,
        ["src/a.test.ts::a b is a step test of ABC-1 and no ticket names it"]
    );

    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n| Criterion | Claim | Tests |\n|---|---|---|\n| AC-1 | x | `src/a.test.ts::a b` |\n",
        false,
    );
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(
        (code, lines),
        (0, vec!["lint: ABC-1 clean".to_string()]),
        "{err}"
    );

    // A closed ticket's Named tests are all checked, by file and by name.
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n| Criterion | Claim | Tests |\n|---|---|---|\n| AC-1 | x | `src/a.test.ts::a b`, `src/missing.test.ts::x`, \
         `src/a.test.ts::gone` |\n\n\
         | AC-9 | no header | `src/nohdr.test.ts::nope` |\n",
        true,
    );
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(
        lines,
        [
            "ABC-1 names src/a.test.ts::gone, which does not exist",
            "ABC-1 names src/missing.test.ts::x, which does not exist",
        ]
    );
}

// AC-28, AC-32: the ticket, the order of the report and the exit codes.
#[test]
fn lint_exit_codes_and_order() {
    // No ticket at all: a refusal.
    let empty = stapel_repo();
    let (code, lines, err) = lint(empty.path(), &[]);
    assert_eq!(code, 2, "{lines:?} {err}");
    assert!(lines.is_empty(), "{lines:?}");
    assert!(err.contains("no open ticket"), "{err}");

    let repo = cargo_repo(&["named_ok"]);
    let dir = repo.path();
    ticket(
        dir,
        "ABC-3",
        "# ABC-3\n\n| Criterion | Claim | Tests |\n|---|---|---|\n| AC-1 | c | `x::named_ok` |\n",
        true,
    );
    ticket(dir, "ABC-2", "# ABC-2\n", false);
    ticket(
        dir,
        "ABC-4",
        "# ABC-4\n\n## Plan\n\n1. Planned (test `x::planned_gone`): `x.rs`.\n",
        false,
    );
    commit(dir, "base");
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n| Criterion | Claim | Tests |\n|---|---|---|\n| AC-1 | a | `x::zzz_gone`, `x::aaa_gone`, `x::named_ok` |\n\n\
         | AC-9 | no header | `x::hdrless_gone` |\n",
        true,
    );
    write(
        dir,
        "crates/stapel-core/tests/x.rs",
        &x_source(&["named_ok", "b_unnamed", "a_unnamed"]),
    );
    commit(dir, "ABC-1 step 1 RED: tests");
    commit(dir, "ABC-4 step 1 RED: planned");
    commit(dir, "ABC-4 step 1 GREEN: planned");
    let main = git_in(dir, &["rev-parse", "--abbrev-ref", "HEAD"]);

    // Two missing, then two unnamed, each sorted by name.
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(
        lines,
        [
            "ABC-1 names x::aaa_gone, which does not exist",
            "ABC-1 names x::zzz_gone, which does not exist",
            "stapel-core/x::a_unnamed is a step test of ABC-1 and no ticket names it",
            "stapel-core/x::b_unnamed is a step test of ABC-1 and no ticket names it",
        ]
    );

    // A test named in a Plan step only, once the step has a GREEN.
    let (code, lines, err) = lint(dir, &["ABC-4"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-4 names x::planned_gone, which does not exist"]);

    // Clean: exit 0.
    let (code, lines, err) = lint(dir, &["ABC-3"]);
    assert_eq!(
        (code, lines),
        (0, vec!["lint: ABC-3 clean".to_string()]),
        "{err}"
    );

    // Unknown key, and two open tickets on the base branch without a key: refusals.
    let (code, lines, err) = lint(dir, &["ABC-9"]);
    assert_eq!(code, 2, "{lines:?} {err}");
    assert!(lines.is_empty() && err.contains("ABC-9"), "{lines:?} {err}");
    let (code, lines, err) = lint(dir, &[]);
    assert_eq!(code, 2, "{lines:?} {err}");
    assert!(lines.is_empty() && err.contains("ABC-2"), "{lines:?} {err}");

    // On the branch ABC-2 the ticket is the branch ticket.
    git_in(dir, &["checkout", "-q", "-b", "ABC-2"]);
    let (code, lines, err) = lint(dir, &[]);
    assert_eq!(
        (code, lines),
        (0, vec!["lint: ABC-2 clean".to_string()]),
        "{err}"
    );
    let (code, lines, err) = lint(dir, &["ABC-9"]);
    assert_eq!(code, 2, "{lines:?} {err}");
    git_in(dir, &["checkout", "-q", main.trim()]);
}

// AC-29: a Named test stands in a column headed `Test` or `Tests`, or in a Plan step's test list;
// a name whose file is missing is reported; code names in other cells are ignored.
#[test]
fn named_tests_from_test_columns() {
    let repo = cargo_repo(&["t"]);
    let dir = repo.path();
    commit(dir, "base");
    std::fs::remove_file(dir.join("crates/stapel-core/tests/x.rs")).unwrap();
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n## Proof\n\n| Criterion | Tests |\n|---|---|\n| AC-1 | `x::t` |\n\n\
         ## Design\n\n| Part | Design |\n|---|---|\n| a | `check::run_check` |\n",
        true,
    );
    ticket(
        dir,
        "ABC-2",
        "# ABC-2\n\n## Design\n\n| Part | Design |\n|---|---|\n| a | `check::run_check` |\n\n\
         ## Plan\n\n1. First (tests `y::planned`): `a.rs`, see `check::run_check`.\n",
        false,
    );
    commit(dir, "ABC-2 step 1 RED: first");
    commit(dir, "ABC-2 step 1 GREEN: first");

    // The file `x.rs` is gone; the code name in a `Design` cell is no test.
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1 names x::t, which does not exist"]);

    // A Plan step's test list counts, and only it.
    let (code, lines, err) = lint(dir, &["ABC-2"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-2 names y::planned, which does not exist"]);
}

// AC-31: the file part of a Named test is a known cargo form with `::` (`core::config`), else
// the first segment; the rest is the name and may hold `::`.
#[test]
fn module_path_names() {
    let repo = cargo_repo(&[]);
    let dir = repo.path();
    commit(dir, "base");
    write(
        dir,
        "crates/stapel-core/tests/x.rs",
        &format!(
            "{}mod m {{\n    #[test]\n    fn t() {{}}\n}}\n",
            x_source(&["top"])
        ),
    );
    write(
        dir,
        "crates/stapel-core/tests/config.rs",
        &x_source(&["real"]),
    );
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n| Criterion | Tests |\n|---|---|\n\
         | AC-1 | `x::top`, `x::m::t`, `core::config::real` |\n",
        true,
    );
    commit(dir, "ABC-1 step 1 RED: module tests");

    // `x::m::t` is test `m::t` of file `x`; as a step test it is named and no fault.
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(
        (code, lines),
        (0, vec!["lint: ABC-1 clean".to_string()]),
        "{err}"
    );

    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n| Criterion | Tests |\n|---|---|\n\
         | AC-1 | `x::top`, `x::m::t`, `core::config::real`, `x::m::gone`, \
         `core::config::gone`, `x::nomod::t` |\n",
        true,
    );
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(
        lines,
        [
            "ABC-1 names core::config::gone, which does not exist",
            "ABC-1 names x::m::gone, which does not exist",
            "ABC-1 names x::nomod::t, which does not exist",
        ]
    );
}

// AC-29: a table whose block has no separator line has no header: its rows name no test, for a
// closed ticket as for the step-test check.
#[test]
fn rows_without_header_name_no_test() {
    let repo = cargo_repo(&["here"]);
    let dir = repo.path();
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n| AC-1 | one | `x::here`, `x::gone` |\n",
        true,
    );
    commit(dir, "base");
    commit(dir, "ABC-1 step 1 RED: here");
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(
        (code, lines),
        (0, vec!["lint: ABC-1 clean".to_string()]),
        "{err}"
    );
}

// STP-73 AC-7: the cells of a table line follow the Row rule: a bar in a backticked span and an escaped bar
// do not split a cell, a lone backtick opens no span, a line has at most three leading blanks.
#[test]
fn table_cells_by_one_rule() {
    let repo = cargo_repo(&["here"]);
    let dir = repo.path();
    let text = "# ABC-1\n\n## Proof\n\n| Criterion | Claim | Tests |\n|---|---|---|\n\
        | AC-1 | `a|b` | `x::m1` |\n\
        | AC-2 | a\\|b | `x::m2` |\n\
        | AC-3 | a\\|b `` | `x::m3` |\n\
        \x20   | AC-4 | four blanks | `x::m4` |\n\n\
        \x20  | Criterion | Claim | Tests |\n\
        \x20  |---|---|---|\n\
        \x20  | AC-5 | three blanks | `x::m5` |\n";
    ticket(dir, "ABC-1", text, true);
    commit(dir, "base");
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(
        lines,
        [
            "ABC-1 names x::m1, which does not exist",
            "ABC-1 names x::m2, which does not exist",
            "ABC-1 names x::m3, which does not exist",
            "ABC-1 names x::m5, which does not exist",
        ]
    );
}

// STP-83 AC-23: a Refactor step with a commit has its named tests checked, as a step with a GREEN.
#[test]
fn refactor_step_is_built() {
    let repo = cargo_repo(&["here"]);
    let dir = repo.path();
    // The ticket has the kind refactor: the Description section is configured and its Frame has the line.
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let entry = "[[sections]]\nid = \"spec\"";
    assert!(text.contains(entry), "no spec section in: {text}");
    std::fs::write(
        &toml,
        text.replacen(
            entry,
            &format!(
                "[[sections]]\nid = \"description\"\ntitle = \"Description\"\nowner = \"product\"\n\n{entry}"
            ),
            1,
        ),
    )
    .unwrap();
    ticket(
        dir,
        "ABC-1",
        "# ABC-1\n\n## Description\n\n### Frame\n\n**Problem.** A problem.\n\n**Kind:** refactor\n\n\
         ## Plan\n\n1. Refactor: first (test `x::gone_one`).\n\
         2. Refactor: second (test `x::here`).\n\
         3. Refactor: third (test `x::gone_three`).\n",
        false,
    );
    commit(dir, "base");

    // Before any commit of a step nothing is checked.
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(code, 0, "{lines:?} {err}");
    assert_eq!(lines, ["lint: ABC-1 clean"]);

    // After the commit of step 1 its missing test is reported; step 3 has no commit.
    commit(dir, "ABC-1 step 1 refactor: first");
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1 names x::gone_one, which does not exist"]);

    // A step whose test exists adds nothing.
    commit(dir, "ABC-1 step 2 refactor: second");
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1 names x::gone_one, which does not exist"]);
}

/// The lint of an open ticket `ABC-1` with the text `text` and a RED and a GREEN of its step 1.
fn open_step_lint(text: &str) -> (i32, Vec<String>, String) {
    let repo = cargo_repo(&["here"]);
    let dir = repo.path();
    ticket(dir, "ABC-1", text, false);
    commit(dir, "base");
    commit(dir, "ABC-1 step 1 RED: first");
    commit(dir, "ABC-1 step 1 GREEN: first");
    lint(dir, &["ABC-1"])
}

// STP-87 AC-4: a table, a line `## Plan` and a line `## Description` in a Fence or a Comment are Block
// lines: they name no test, open no section Plan and start no line count. `## Plan ##` is the Heading.
#[test]
fn block_lines_name_no_test() {
    // A closed ticket: the tables in a Fence and in a Comment name no test, the real one does.
    let repo = cargo_repo(&["here"]);
    let dir = repo.path();
    let text = "# ABC-1\n\n## Proof\n\n```\n| Criterion | Claim | Tests |\n|---|---|---|\n| AC-1 | a | `x::fenced_gone` |\n```\n\n\
        <!--\n| Criterion | Claim | Tests |\n|---|---|---|\n| AC-2 | b | `x::commented_gone` |\n-->\n\n\
        | Criterion | Claim | Tests |\n|---|---|---|\n| AC-3 | c | `x::real_gone` |\n";
    ticket(dir, "ABC-1", text, true);
    commit(dir, "base");
    let (code, lines, err) = lint(dir, &["ABC-1"]);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1 names x::real_gone, which does not exist"]);

    // An open ticket: a `## Plan` in a Fence and in a Comment is no section; the real one is read.
    let text = "# ABC-1\n\n```\n## Plan\n\n1. Fake (test `x::fenced_gone`): `a.rs`.\n```\n\n\
        <!--\n## Plan\n\n1. Fake (test `x::commented_gone`): `a.rs`.\n-->\n\n\
        ## Plan\n\n1. Real (test `x::here`): `a.rs`.\n";
    let (code, lines, err) = open_step_lint(text);
    assert_eq!((code, lines), (0, vec!["lint: ABC-1 clean".to_string()]), "{err}");

    // `## Plan ##` is the Heading of level 2 `Plan`.
    let text = "# ABC-1\n\n## Plan ##\n\n1. First (test `x::gone_closed`): `a.rs`.\n";
    let (code, lines, err) = open_step_lint(text);
    assert_eq!(code, 1, "{lines:?} {err}");
    assert_eq!(lines, ["ABC-1 names x::gone_closed, which does not exist"]);

    // The line of a delta finding counts from the Heading, not from a line in a Fence.
    let repo = cargo_repo(&["here"]);
    let dir = repo.path();
    let text = "# ABC-1\n\n```\n## Description\n```\n\n## Description\n\n### Spec delta\n\n#### x\n";
    ticket(dir, "ABC-1", text, false);
    commit(dir, "base");
    let out = stapel(dir).args(["lint", "ABC-1"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let want = "spec: .stapel/tickets/ABC-1/ticket.md:11: bad delta block: #### x";
    assert!(stdout.lines().any(|l| l == want), "{stdout}");
}

// STP-87 AC-4: a Fence or a Comment that no line closes hides the rest of its own section: the table of
// tests after it names no test.
#[test]
fn open_block_hides_its_section() {
    for open in ["```", "<!--"] {
        let repo = cargo_repo(&["here"]);
        let dir = repo.path();
        let text = format!(
            "# ABC-1\n\n## Proof\n\n{open}\n\n\
             | Criterion | Claim | Tests |\n|---|---|---|\n| AC-1 | a | `x::real_gone` |\n"
        );
        ticket(dir, "ABC-1", &text, true);
        commit(dir, "base");
        let (code, lines, err) = lint(dir, &["ABC-1"]);
        assert_eq!(
            (code, lines),
            (0, vec!["lint: ABC-1 clean".to_string()]),
            "{open} {err}"
        );
    }
}
