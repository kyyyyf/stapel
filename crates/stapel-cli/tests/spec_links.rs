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
    let cells: [(&str, Option<&str>); 16] = [
        ("", Some("empty Req cell")),
        ("   ", Some("empty Req cell")),
        ("A-1,A-2", Some("bad Req cell A-1,A-2")),
        ("A-1 , A-2", Some("bad Req cell A-1 , A-2")),
        ("a-1", Some("bad Req cell a-1")),
        ("A-01", Some("bad Req cell A-01")),
        ("none, A-1", Some("bad Req cell none, A-1")),
        ("`A-1`", None),
        ("``A-1``", Some("bad Req cell ``A-1``")),
        ("None", Some("bad Req cell None")),
        ("A-1, ", Some("bad Req cell A-1,")),
        ("A-1, A-2", None),
        ("none", None),
        ("`A-1`, A-2", None),
        ("A-1,  A-2", Some("bad Req cell A-1,  A-2")),
        ("A-1; A-2", Some("bad Req cell A-1; A-2")),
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
