//! STP-71: the links of the criteria of an open ticket to the requirements of the spec tree, read by
//! `stapel lint`.

mod common;

use common::{git_config, git_in, stapel, stapel_repo};
use std::path::Path;

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn commit(dir: &Path, message: &str) {
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

/// A capability file of one requirement `<id>-1`.
fn capability(id: &str) -> String {
    format!(
        "---\nid: {id}\n---\n\n# {id} title\n\n## {id}-1 — Does a thing\n\nWhen asked, the tool does a thing.\n\n## Out of scope\n\nNothing.\n"
    )
}

/// The path of the ticket `ABC-1` as a finding names it.
const TICKET: &str = ".stapel/tickets/ABC-1/ticket.md";

/// A stapel repository whose spec tree has one requirement `AAA-1` and an open ticket `ABC-1` with
/// `text`, committed.
fn linking_repo(text: &str) -> tempfile::TempDir {
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
    write(dir, "docs/spec/aaa.md", &capability("AAA"));
    write(dir, TICKET, text);
    let state = serde_json::json!({
        "schema_version": 1,
        "key": "ABC-1",
        "title": "t",
        "confirmations": [],
    });
    write(dir, ".stapel/tickets/ABC-1/state.json", &state.to_string());
    commit(dir, "base");
    repo
}

/// The exit code and the `spec:` lines that name the ticket, of `stapel lint ABC-1`.
fn lint(dir: &Path) -> (i32, Vec<String>, String) {
    let out = stapel(dir).args(["lint", "ABC-1"]).output().unwrap();
    let lines = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.starts_with(&format!("spec: {TICKET}")))
        .map(String::from)
        .collect();
    (
        out.status.code().unwrap_or(-1),
        lines,
        String::from_utf8_lossy(&out.stdout).into_owned()
            + &String::from_utf8_lossy(&out.stderr),
    )
}

// AC-2: a criteria table with criterion rows and no Req column is a finding at its header line; a
// table with a Req column, a table with no rows and a Req column of another table are not.
#[test]
fn missing_req_column() {
    let repo = linking_repo(
        "# ABC-1\n\n## Proof\n\n| № | Criterion | Test |\n|---|---|---|\n| AC-1 | one | `x::a` |\n",
    );
    let dir = repo.path();
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 1, "{all}");
    assert_eq!(
        lines,
        [format!("spec: {TICKET}:5: criteria table has no Req column")],
        "{all}"
    );

    // A second table with a Req column is judged on its own; the first still has the finding.
    write(
        dir,
        TICKET,
        "# ABC-1\n\n## Proof\n\n| № | Criterion | Test |\n|---|---|---|\n| AC-1 | one | `x::a` |\n\n\
         | № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-2 | two | `x::b` | AAA-1 |\n",
    );
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 1, "{all}");
    assert_eq!(
        lines,
        [format!("spec: {TICKET}:5: criteria table has no Req column")],
        "{all}"
    );

    // A table with a Criterion header and no rows, and a Req column of a table with no Criterion
    // header, are not read.
    write(
        dir,
        TICKET,
        "# ABC-1\n\n## Proof\n\n| № | Criterion | Test |\n|---|---|---|\n\n\
         | Item | Req |\n|---|---|\n| one | |\n",
    );
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 0, "{all}");
    assert!(lines.is_empty(), "{all}");

    // A table with a Req column and a good cell is clean.
    write(
        dir,
        TICKET,
        "# ABC-1\n\n## Proof\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-1 | one | `x::a` | AAA-1 |\n",
    );
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 0, "{all}");
    assert!(lines.is_empty(), "{all}");
}

// AC-3: an empty Req cell, and a cell that is neither `none` nor items joined by `, `, are findings at
// the row line.
#[test]
fn bad_req_cells() {
    let cells: [(&str, Vec<&str>); 16] = [
        ("", vec!["empty Req cell"]),
        ("   ", vec!["empty Req cell"]),
        ("A-1,A-2", vec!["bad Req cell A-1,A-2"]),
        ("A-1 , A-2", vec!["bad Req cell A-1 , A-2"]),
        ("a-1", vec!["bad Req cell a-1"]),
        ("A-01", vec!["bad Req cell A-01"]),
        ("none, A-1", vec!["bad Req cell none, A-1"]),
        ("`A-1`", vec!["unknown requirement A-1"]),
        ("``A-1``", vec!["bad Req cell ``A-1``"]),
        ("None", vec!["bad Req cell None"]),
        ("A-1, ", vec!["bad Req cell A-1,"]),
        ("A-1, A-2", vec!["unknown requirement A-1", "unknown requirement A-2"]),
        ("none", vec!["Req none needs a dated Decision line"]),
        ("`A-1`, A-2", vec!["unknown requirement A-1", "unknown requirement A-2"]),
        ("A-1,  A-2", vec!["bad Req cell A-1,  A-2"]),
        ("A-1; A-2", vec!["bad Req cell A-1; A-2"]),
    ];
    let mut text = String::from("# ABC-1\n\n## Proof\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n");
    let mut want = Vec::new();
    for (i, (cell, fault)) in cells.iter().enumerate() {
        let n = i + 1;
        text.push_str(&format!("| AC-{n} | row | `x::a` | {cell} |\n"));
        for fault in fault {
            want.push(format!("spec: {TICKET}:{}: AC-{n}: {fault}", 7 + i));
        }
    }
    // A row with fewer cells than the header has an empty Req cell.
    let short = cells.len() + 1;
    text.push_str(&format!("| AC-{short} | row |\n"));
    want.push(format!(
        "spec: {TICKET}:{}: AC-{short}: empty Req cell",
        7 + cells.len()
    ));

    let repo = linking_repo(&text);
    let (code, lines, all) = lint(repo.path());
    assert_eq!(code, 1, "{all}");
    assert_eq!(lines, want, "{all}");
}

// AC-1: with no `[spec]`, or a tree with no requirement, a criteria table without a Req column, a mark
// that names an unknown id and a runner data file that is not TOML change nothing.
#[test]
fn no_table_no_links() {
    /// The exit code, stdout and stderr of `stapel lint ABC-1` in a repository with the three traps.
    fn trapped(with_spec: bool) -> (i32, String, String) {
        let repo = stapel_repo();
        let dir = repo.path();
        git_config(dir, "user.email", "test-user.invalid");
        if !with_spec {
            let path = dir.join(".stapel/stapel.toml");
            let text = std::fs::read_to_string(&path).unwrap();
            std::fs::write(&path, common::replace_spec_table(&text, None)).unwrap();
        }
        write(
            dir,
            TICKET,
            "# ABC-1\n\n## Proof\n\n| № | Criterion | Test |\n|---|---|---|\n| AC-1 | one | `x::a` |\n",
        );
        let state = serde_json::json!({
            "schema_version": 1,
            "key": "ABC-1",
            "title": "t",
            "confirmations": [],
        });
        write(dir, ".stapel/tickets/ABC-1/state.json", &state.to_string());
        let mark = format!("// {}: NOPE-1\n", "Req");
        write(dir, "crates/x/tests/x.rs", &format!("{mark}#[test]\nfn a() {{}}\n"));
        write(dir, ".stapel/config/test-marks/cargo.toml", "this is = not [ toml\n");
        commit(dir, "base");
        let out = stapel(dir).args(["lint", "ABC-1"]).output().unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    let (code, out, err) = trapped(false);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(out, "lint: ABC-1 clean\n", "{err}");
    assert!(!err.contains("test marks"), "{err}");

    // The starter tree has a map, a glossary and no requirement.
    let (code, out, err) = trapped(true);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        out,
        "spec: docs/spec: clean, 0 capabilities, 0 requirements\nlint: ABC-1 clean\n",
        "{err}"
    );
    assert!(!err.contains("test marks"), "{err}");
}

// AC-4: a Req cell with an id that is not a Known id is a finding at the row line: `unknown requirement`
// for an unknown id, a capability id with no such requirement and one bad id beside a good one;
// `removed in <KEY>` for a Removed id.
#[test]
fn unknown_and_removed_ids() {
    let repo = linking_repo("# ABC-1\n");
    let dir = repo.path();
    write(
        dir,
        "docs/spec/aaa.md",
        &format!(
            "{}\n## Removed\n\n- AAA-2 — Old thing — removed in ABC-9\n",
            capability("AAA")
        ),
    );
    write(dir, "docs/spec/bbb.md", &capability("BBB"));
    let cells: [(&str, Option<&str>); 7] = [
        ("AAA-9", Some("unknown requirement AAA-9")),
        ("AAA-2", Some("requirement AAA-2 removed in ABC-9")),
        ("AAA-1, AAA-8", Some("unknown requirement AAA-8")),
        ("AAA-1", None),
        ("`AAA-9`", Some("unknown requirement AAA-9")),
        ("BBB-2", Some("unknown requirement BBB-2")),
        ("BBB-1, AAA-1", None),
    ];
    let mut text = String::from("# ABC-1\n\n## Proof\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n");
    let mut want = Vec::new();
    for (i, (cell, fault)) in cells.iter().enumerate() {
        let n = i + 1;
        text.push_str(&format!("| AC-{n} | row | `x::a` | {cell} |\n"));
        if let Some(fault) = fault {
            want.push(format!("spec: {TICKET}:{}: AC-{n}: {fault}", 7 + i));
        }
    }
    write(dir, TICKET, &text);
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 1, "{all}");
    assert_eq!(lines, want, "{all}");
}

// AC-5: a `none` cell needs a None line of the Description section for its own criterion with a date
// and a reason; each other form of the line leaves the finding at the row line.
#[test]
fn none_needs_a_decision() {
    /// A ticket with a Description holding `line` (and a Spec section holding `spec`) and one row
    /// `AC-1 | none`; the row is at line `row`.
    fn ticket(line: &str, spec: &str) -> String {
        format!(
            "# ABC-1\n\n## Description\n\n{line}\n\n## Spec\n\n{spec}\n\n## Proof\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-1 | one | `x::a` | none |\n"
        )
    }
    let repo = linking_repo("# ABC-1\n");
    let dir = repo.path();
    let row = 15;
    let want = vec![format!(
        "spec: {TICKET}:{row}: AC-1: Req none needs a dated Decision line"
    )];
    let good = "- 2026-12-21: Decision (the person): AC-1 covers no requirement: it checks only a message.";
    let bad = [
        ("", ""),
        (
            "- Decision (the person): AC-1 covers no requirement: it checks a message.",
            "",
        ),
        (
            "- 2026-12-21: Decision (the person): AC-10 covers no requirement: it checks a message.",
            "",
        ),
        ("- 2026-12-21: Decision (the person): AC-1 covers no requirement: ", ""),
        ("- 2026-12-21: Decision (the person): AC-1 covers no requirement:   ", ""),
        ("", good),
    ];
    for (line, spec) in bad {
        write(dir, TICKET, &ticket(line, spec));
        let (code, lines, all) = lint(dir);
        assert_eq!(code, 1, "{line:?} {spec:?}: {all}");
        assert_eq!(lines, want, "{line:?} {spec:?}: {all}");
    }

    write(dir, TICKET, &ticket(good, ""));
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 0, "{all}");
    assert!(lines.is_empty(), "{all}");
}

// AC-6: a closed ticket, an open ticket with no criterion rows and a second open ticket give no link
// finding for `stapel lint ABC-1`.
#[test]
fn only_the_open_ticket() {
    let bad = "| № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-1 | one | `x::a` | NOPE-1 |\n| AC-2 | two | `x::b` | none |\n";
    let repo = linking_repo(&format!("# ABC-1\n\n## Proof\n\n{bad}"));
    let dir = repo.path();

    // The second open ticket has bad cells and is not the ticket of the run.
    write(dir, ".stapel/tickets/ABC-2/ticket.md", &format!("# ABC-2\n\n## Proof\n\n{bad}"));
    let state = serde_json::json!({
        "schema_version": 1,
        "key": "ABC-2",
        "title": "t",
        "confirmations": [],
    });
    write(dir, ".stapel/tickets/ABC-2/state.json", &state.to_string());

    // The open ticket with no Spec and no criterion rows gives no finding.
    write(dir, TICKET, "# ABC-1\n\n## Description\n\nNothing yet.\n");
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 0, "{all}");
    assert!(lines.is_empty(), "{all}");
    assert!(!all.contains("ABC-2/ticket.md"), "{all}");

    // The open ticket with the bad cells has findings, so the reading is on.
    write(dir, TICKET, &format!("# ABC-1\n\n## Proof\n\n{bad}"));
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 1, "{all}");
    assert_eq!(lines.len(), 2, "{all}");
    assert!(!all.contains("ABC-2/ticket.md"), "{all}");

    // The same ticket closed is not read for links.
    let state = serde_json::json!({
        "schema_version": 1,
        "key": "ABC-1",
        "title": "t",
        "confirmations": [],
        "closed": { "by": "test-user", "at": "2026-01-01T00:00:00Z", "reason": "done" },
    });
    write(dir, ".stapel/tickets/ABC-1/state.json", &state.to_string());
    let (_, lines, all) = lint(dir);
    assert!(lines.is_empty(), "{all}");
    assert!(all.contains("ABC-1"), "{all}");
}
