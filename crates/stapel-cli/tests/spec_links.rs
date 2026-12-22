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

/// A capability file of one requirement `<id>-1`, marked `read` so that it needs no linked test
/// (STP-71 step 4).
fn capability(id: &str) -> String {
    format!(
        "---\nid: {id}\n---\n\n# {id} title\n\n## {id}-1 — Does a thing\n\nWhen asked, the tool does a thing.\nMark: read\n\n## Out of scope\n\nNothing.\n"
    )
}

/// STP-71 step 8: a Proof section after the Spec section, with a table `| Criterion | Test |` and an AC
/// row; it is not a criteria table.
const PROOF: &str = "\n## Proof\n\n| № | Criterion | Test |\n|---|---|---|\n| AC-1 | one | `x::a` |\n";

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
        "# ABC-1\n\n## Spec\n\n| № | Criterion | Test |\n|---|---|---|\n| AC-1 | one | `x::a` |\n",
    );
    let dir = repo.path();
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 1, "{all}");
    assert_eq!(
        lines,
        [format!("spec: {TICKET}:5: criteria table has no Req column")],
        "{all}"
    );

    // A Spec table with a Req column and a Proof table `| Criterion | Test |` with AC rows: no finding.
    write(
        dir,
        TICKET,
        &format!("# ABC-1\n\n## Spec\n\n| № | Criterion | Req |\n|---|---|---|\n| AC-1 | one | AAA-1 |\n{PROOF}"),
    );
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 0, "{all}");
    assert!(lines.is_empty(), "{all}");

    // A bad cell of the Spec table is reported once, also when the Proof table has a Req column.
    write(
        dir,
        TICKET,
        "# ABC-1\n\n## Spec\n\n| № | Criterion | Req |\n|---|---|---|\n| AC-1 | one | NOPE-1 |\n\n\
         ## Proof\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-1 | one | `x::a` | NOPE-1 |\n",
    );
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 1, "{all}");
    assert_eq!(
        lines,
        [format!("spec: {TICKET}:7: AC-1: unknown requirement NOPE-1")],
        "{all}"
    );

    // A table in a code fence of Spec is not read; an indented criterion row is.
    write(
        dir,
        TICKET,
        "# ABC-1\n\n## Spec\n\n```\n| № | Criterion | Test |\n|---|---|---|\n| AC-1 | one | `x::a` |\n```\n",
    );
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 0, "{all}");
    assert!(lines.is_empty(), "{all}");
    write(
        dir,
        TICKET,
        "# ABC-1\n\n## Spec\n\n| № | Criterion | Req |\n|---|---|---|\n  | AC-1 | one | NOPE-1 |\n",
    );
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 1, "{all}");
    assert_eq!(
        lines,
        [format!("spec: {TICKET}:7: AC-1: unknown requirement NOPE-1")],
        "{all}"
    );

    // A table inside an HTML comment is not read; a row indented by four spaces is not read.
    write(
        dir,
        TICKET,
        "# ABC-1\n\n## Spec\n\n<!--\n| № | Criterion | Test |\n|---|---|---|\n| AC-1 | one | `x::a` |\n-->\n",
    );
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 0, "{all}");
    assert!(lines.is_empty(), "{all}");
    write(
        dir,
        TICKET,
        "# ABC-1\n\n## Spec\n\n| № | Criterion | Req |\n|---|---|---|\n    | AC-1 | one | NOPE-1 |\n",
    );
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 0, "{all}");
    assert!(lines.is_empty(), "{all}");

    // A second table with a Req column is judged on its own; the first still has the finding.
    write(
        dir,
        TICKET,
        "# ABC-1\n\n## Spec\n\n| № | Criterion | Test |\n|---|---|---|\n| AC-1 | one | `x::a` |\n\n\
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
        "# ABC-1\n\n## Spec\n\n| № | Criterion | Test |\n|---|---|---|\n\n\
         | Item | Req |\n|---|---|\n| one | |\n",
    );
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 0, "{all}");
    assert!(lines.is_empty(), "{all}");

    // A table with a Req column and a good cell is clean.
    write(
        dir,
        TICKET,
        "# ABC-1\n\n## Spec\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-1 | one | `x::a` | AAA-1 |\n",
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
    let mut text = String::from("# ABC-1\n\n## Spec\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n");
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
    // A `|` inside a backticked span of the Criterion cell does not split the cell: the Req cell is
    // still the fourth, and it is good.
    text.push_str(&format!("| AC-{} | `a|b` | `x::a` | AAA-1 |\n", short + 1));
    text.push_str(PROOF);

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
    let mut text = String::from("# ABC-1\n\n## Spec\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n");
    let mut want = Vec::new();
    for (i, (cell, fault)) in cells.iter().enumerate() {
        let n = i + 1;
        text.push_str(&format!("| AC-{n} | row | `x::a` | {cell} |\n"));
        if let Some(fault) = fault {
            want.push(format!("spec: {TICKET}:{}: AC-{n}: {fault}", 7 + i));
        }
    }
    text.push_str(PROOF);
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
            "# ABC-1\n\n## Description\n\n{line}\n\n## Spec\n\n{spec}\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-1 | one | `x::a` | none |\n{PROOF}"
        )
    }
    let repo = linking_repo("# ABC-1\n");
    let dir = repo.path();
    let good = "- 2026-12-21: Decision (the person): AC-1 covers no requirement: it checks only a message.";
    let wrapped = "- 2026-12-21: Decision (the person): AC-1\n  covers no requirement: it checks only a message.";
    let fence = "`".repeat(3);
    let fenced = format!("{fence}\n{good}\n{fence}");
    let bad_date = good.replace("2026-12-21", "2026-99-99");
    let bad = [
        (bad_date.as_str(), ""),
        (fenced.as_str(), ""),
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
        let row = 13 + line.matches('\n').count();
        let want = vec![format!(
            "spec: {TICKET}:{row}: AC-1: Req none needs a dated Decision line"
        )];
        write(dir, TICKET, &ticket(line, spec));
        let (code, lines, all) = lint(dir);
        assert_eq!(code, 1, "{line:?} {spec:?}: {all}");
        assert_eq!(lines, want, "{line:?} {spec:?}: {all}");
    }

    for line in [good, wrapped] {
        write(dir, TICKET, &ticket(line, ""));
        let (code, lines, all) = lint(dir);
        assert_eq!(code, 0, "{line:?}: {all}");
        assert!(lines.is_empty(), "{line:?}: {all}");
    }
}

// AC-6 (STP-73): the Decision line of a `none` cell in a fenced block or in an HTML comment, by the rules of
// the sections of `ticket.md`, does not count.
#[test]
fn none_line_in_a_block() {
    fn ticket(line: &str) -> String {
        format!(
            "# ABC-1\n\n## Description\n\n{line}\n\n## Spec\n\n\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-1 | one | `x::a` | none |\n{PROOF}"
        )
    }
    let repo = linking_repo("# ABC-1\n");
    let dir = repo.path();
    let good = "- 2026-12-21: Decision (the person): AC-1 covers no requirement: it checks only a message.";
    let three = "`".repeat(3);
    let four = "`".repeat(4);
    let comment = format!("<!--\nnotes\n{good}\n-->");
    let long_fence = format!("{four}\n{three}\n{good}\n{four}");
    let tilde_fence = format!("~~~~\n~~~\n{good}\n~~~~");
    for line in [comment, long_fence, tilde_fence] {
        let row = 13 + line.matches('\n').count();
        let want = vec![format!(
            "spec: {TICKET}:{row}: AC-1: Req none needs a dated Decision line"
        )];
        write(dir, TICKET, &ticket(&line));
        let (code, lines, all) = lint(dir);
        assert_eq!(code, 1, "{line:?}: {all}");
        assert_eq!(lines, want, "{line:?}: {all}");
    }
    // The same line outside a block counts.
    write(dir, TICKET, &ticket(good));
    let (code, lines, all) = lint(dir);
    assert_eq!(code, 0, "{all}");
    assert!(lines.is_empty(), "{all}");
}

// AC-6 (STP-73): bad dates, a reason on a continuation line, a tab, and a plain `~~~` fence.
#[test]
fn none_line_forms() {
    fn ticket(line: &str) -> String {
        format!(
            "# ABC-1\n\n## Description\n\n{line}\n\n## Spec\n\n\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-1 | one | `x::a` | none |\n{PROOF}"
        )
    }
    let repo = linking_repo("# ABC-1\n");
    let dir = repo.path();
    let good = "- 2026-12-21: Decision (the person): AC-1 covers no requirement: it checks only a message.";
    let tail = "Decision (the person): AC-1 covers no requirement: it checks only a message.";
    let tilde = format!("~~~\n{good}\n~~~");
    let bad = [
        format!("- 2026-13-01: {tail}"),
        format!("- 2026-00-01: {tail}"),
        format!("- 2026-12-32: {tail}"),
        format!("- 2026-12-00: {tail}"),
        tilde,
    ];
    for line in &bad {
        let row = 13 + line.matches('\n').count();
        let want = vec![format!(
            "spec: {TICKET}:{row}: AC-1: Req none needs a dated Decision line"
        )];
        write(dir, TICKET, &ticket(line));
        let (code, lines, all) = lint(dir);
        assert_eq!(code, 1, "{line:?}: {all}");
        assert_eq!(lines, want, "{line:?}: {all}");
    }
    let good_lines = [
        "- 2026-12-21: Decision (the person): AC-1 covers no requirement:\n  it checks only a message.".to_string(),
        "- 2026-12-21: Decision (the person): AC-1 covers no requirement:\n\tit checks only a message.".to_string(),
    ];
    for line in &good_lines {
        write(dir, TICKET, &ticket(line));
        let (code, lines, all) = lint(dir);
        assert_eq!(code, 0, "{line:?}: {all}");
        assert!(lines.is_empty(), "{line:?}: {all}");
    }
}

// AC-6: a closed ticket, an open ticket with no criterion rows and a second open ticket give no link
// finding for `stapel lint ABC-1`.
#[test]
fn only_the_open_ticket() {
    let bad = "| № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-1 | one | `x::a` | NOPE-1 |\n| AC-2 | two | `x::b` | none |\n";
    let repo = linking_repo(&format!("# ABC-1\n\n## Spec\n\n{bad}{PROOF}"));
    let dir = repo.path();

    // The second open ticket has bad cells and is not the ticket of the run.
    write(dir, ".stapel/tickets/ABC-2/ticket.md", &format!("# ABC-2\n\n## Spec\n\n{bad}{PROOF}"));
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
    write(dir, TICKET, &format!("# ABC-1\n\n## Spec\n\n{bad}{PROOF}"));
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

    // The lint of the closed ticket still gives the findings of the verified rule and of the marks.
    write(dir, "docs/spec/aaa.md", &unmarked_capability(1));
    let mark = format!("// {}: NOPE-1\n", "Req");
    write(dir, "crates/x/tests/x.rs", &format!("{mark}#[test]\nfn t() {{}}\n"));
    let (code, _, all) = lint(dir);
    assert_eq!(code, 1, "{all}");
    assert!(all.contains("requirement AAA-1 is verified but no test links to it"), "{all}");
    assert!(all.contains("mark names unknown requirement NOPE-1"), "{all}");
    assert!(!all.contains("ABC-2/ticket.md"), "{all}");
}

// AC-7: a requirement with no `Mark:` line needs a linked test: a criterion of a closed ticket or of the
// open ticket of the run, whose Req cell names it and whose test exists; no other ticket, missing test,
// test that cannot be judged or `none` cell links one.
#[test]
fn verified_needs_a_test() {
    /// The capability file `V`: requirements `V-1` to `V-8` with no mark (4 lines each, from line 7),
    /// `V-9` marked read and `V-10` marked assumption.
    fn tree() -> String {
        let mut text = String::from("---\nid: V\n---\n\n# V title\n\n");
        for k in 1..=10 {
            let mark = match k {
                9 => "Mark: read\n",
                10 => "Mark: assumption\n",
                _ => "",
            };
            text.push_str(&format!(
                "## V-{k} — Title\n\nWhen asked, it works.\n{mark}\n"
            ));
        }
        text.push_str("## Out of scope\n\nNothing.\n");
        text
    }
    fn state(key: &str, closed: bool) -> String {
        let mut state = serde_json::json!({
            "schema_version": 1,
            "key": key,
            "title": "t",
            "confirmations": [],
        });
        if closed {
            state["closed"] =
                serde_json::json!({ "by": "test-user", "at": "2026-01-01T00:00:00Z", "reason": "done" });
        }
        state.to_string()
    }
    const HEAD: &str = "\n## Spec\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n";

    let run = format!("# ABC-1\n{HEAD}| AC-1 | one | `x::present` | V-8 |\n{PROOF}");
    let repo = linking_repo(&run);
    let dir = repo.path();
    write(dir, "docs/spec/aaa.md", &tree());
    write(dir, "crates/x/tests/x.rs", "#[test]\nfn present() {}\n");

    // A closed ticket: a missing test, a name that cannot be judged, a `none` cell, a present test and
    // a cell of two tests with one present.
    write(
        dir,
        ".stapel/tickets/ABC-2/ticket.md",
        &format!(
            "# ABC-2\n{HEAD}| AC-1 | a | `x::absent` | V-3 |\n| AC-2 | b | `not a test` | V-4 |\n| AC-3 | c | `x::present` | none |\n| AC-4 | d | `x::present` | V-6 |\n| AC-5 | e | `x::absent`, `x::present` | V-7 |\n"
        ),
    );
    write(dir, ".stapel/tickets/ABC-2/state.json", &state("ABC-2", true));
    // Another open ticket with an existing test.
    write(
        dir,
        ".stapel/tickets/ABC-3/ticket.md",
        &format!("# ABC-3\n{HEAD}| AC-1 | a | `x::present` | V-2 |\n"),
    );
    write(dir, ".stapel/tickets/ABC-3/state.json", &state("ABC-3", false));
    commit(dir, "tickets");

    let (code, _, all) = lint(dir);
    let found: Vec<&str> = all.lines().filter(|l| l.starts_with("spec: docs/spec/aaa.md")).collect();
    let want: Vec<String> = [(1, 7), (2, 11), (3, 15), (4, 19), (5, 23)]
        .iter()
        .map(|(k, line)| {
            format!("spec: docs/spec/aaa.md:{line}: requirement V-{k} is verified but no test links to it")
        })
        .collect();
    assert_eq!(code, 1, "{all}");
    assert_eq!(found, want, "{all}");
    // The Proof table of the open ticket is not a criteria table.
    assert!(spec_lines_of(&all, TICKET).is_empty(), "{all}");
}

/// STP-71 step 6: a capability file `AAA` of requirements `AAA-1` to `AAA-<count>` with no `Mark:`
/// line (4 lines each, `AAA-k` at line `7 + 4 * (k - 1)`), and a Removed line `AAA-90`.
fn unmarked_capability(count: usize) -> String {
    let mut text = String::from("---\nid: AAA\n---\n\n# AAA title\n\n");
    for k in 1..=count {
        text.push_str(&format!("## AAA-{k} — Title\n\nWhen asked, it works.\n\n"));
    }
    text.push_str("## Out of scope\n\nNothing.\n\n## Removed\n\n- AAA-90 — Old thing — removed in ABC-9\n");
    text
}

/// The `spec:` lines of the output that name `path`.
fn spec_lines_of(all: &str, path: &str) -> Vec<String> {
    all.lines()
        .filter(|l| l.starts_with(&format!("spec: {path}:")))
        .map(String::from)
        .collect()
}

// AC-8: a good mark above a test of the runner data links the test to its ids, so a requirement that
// only a mark links gives no AC-7 finding; two marks above one test both link it; untracked files are
// read, ignored files are not, and a path with a space and a non-ASCII character is read.
#[test]
fn mark_links_a_test() {
    let req = |ids: &str| format!("// {}: {ids}\n", "Req");
    let repo = linking_repo("# ABC-1\n");
    let dir = repo.path();
    write(dir, "docs/spec/aaa.md", &unmarked_capability(9));
    write(dir, "crates/x/ignored/.gitignore", "*.rs\n");
    commit(dir, "tree");

    // AAA-1: above #[test] and fn. AAA-2: docs and #[ignore] between. AAA-3 and AAA-4: two marks.
    // AAA-5: a unit test module of src/. AAA-6 and AAA-7: a mark with two ids.
    write(
        dir,
        "crates/x/tests/a.rs",
        &format!(
            "{}#[test]\nfn t() {{}}\n\n{}/// docs\n#[test]\n#[ignore]\nfn u() {{}}\n\n{}{}#[test]\nfn v() {{}}\n\n{}#[test]\nfn two() {{}}\n",
            req("AAA-1"),
            req("AAA-2"),
            req("AAA-3"),
            req("AAA-4"),
            req("AAA-6, AAA-7"),
        ),
    );
    write(
        dir,
        "crates/x/src/lib.rs",
        &format!(
            "pub fn f() {{}}\n\n#[cfg(test)]\nmod tests {{\n    {}    #[test]\n    fn w() {{}}\n}}\n",
            req("AAA-5")
        ),
    );
    // An untracked file with a space and a non-ASCII character in its path (AAA-9).
    write(
        dir,
        "crates/x/tests/süß dir/b.rs",
        &format!("{}#[test]\nfn spaced() {{}}\n", req("AAA-9")),
    );
    // An ignored file does not link (AAA-8).
    write(
        dir,
        "crates/x/ignored/c.rs",
        &format!("{}#[test]\nfn hidden() {{}}\n", req("AAA-8")),
    );

    let (_, _, all) = lint(dir);
    let found: Vec<&str> = all.lines().filter(|l| l.starts_with("spec: docs/spec/aaa.md")).collect();
    assert_eq!(
        found,
        ["spec: docs/spec/aaa.md:35: requirement AAA-8 is verified but no test links to it"],
        "{all}"
    );
}

// AC-9: a mark that is not good, a mark with an unknown or a Removed id and a mark above no test are
// findings at the mark line; a block comment and a doc comment are not marks.
#[test]
fn mark_faults() {
    let mark = |comment: &str, word: &str, sep: &str, ids: &str| format!("{comment} {word}{sep} {ids}");
    let repo = linking_repo("# ABC-1\n");
    let dir = repo.path();
    write(dir, "docs/spec/aaa.md", &unmarked_capability(1));
    // AAA-1 is linked by the good mark below.
    let path = "crates/x/tests/f.rs";

    // Each case: the lines of the file and the finding of its mark line (the first line).
    let mut lines: Vec<String> = Vec::new();
    let mut want: Vec<String> = Vec::new();
    let mut case = |first: String, rest: &[&str], fault: Option<&str>| {
        if let Some(fault) = fault {
            want.push(format!("spec: {path}:{}: {fault}", lines.len() + 1));
        }
        lines.push(first);
        lines.extend(rest.iter().map(|l| l.to_string()));
        lines.push(String::new());
    };
    let test = ["#[test]", "fn t() {}"];
    case(format!("// {}:", "Req"), &test, Some("bad mark"));
    case(mark("//", "Req", ":", "a-1"), &test, Some("bad mark"));
    case(mark("//", "Req", ":", "none"), &test, Some("bad mark"));
    case(format!("//{}: AAA-1", "Req"), &test, Some("bad mark"));
    case(format!("//  {}: AAA-1", "Req"), &test, Some("bad mark"));
    case(mark("//", "req", ":", "AAA-1"), &test, Some("bad mark"));
    case(mark("//", "Req", " :", "AAA-1"), &test, Some("bad mark"));
    case(
        mark("//", "Req", ":", "AAA-9"),
        &test,
        Some("mark names unknown requirement AAA-9"),
    );
    case(
        mark("//", "Req", ":", "AAA-90"),
        &test,
        Some("mark names requirement AAA-90 removed in ABC-9"),
    );
    case(mark("//", "Req", ":", "AAA-1"), &test, None);
    case(format!("/* {}: AAA-9 */", "Req"), &test, None);
    case(mark("///", "Req", ":", "AAA-9"), &test, None);
    case(
        mark("//", "Req", ":", "AAA-1"),
        &["", "#[test]", "fn blank() {}"],
        Some("mark stands above no test"),
    );
    case(
        mark("//", "Req", ":", "AAA-1"),
        &["let x = 1;"],
        Some("mark stands above no test"),
    );
    case(
        mark("//", "Req", ":", "AAA-1"),
        &["fn plain() {}"],
        Some("mark stands above no test"),
    );
    // The last line of the file.
    want.push(format!("spec: {path}:{}: mark stands above no test", lines.len() + 1));
    lines.push(mark("//", "Req", ":", "AAA-1"));
    write(dir, path, &(lines.join("\n") + "\n"));

    let (code, _, all) = lint(dir);
    assert_eq!(code, 1, "{all}");
    assert_eq!(spec_lines_of(&all, path), want, "{all}");
    assert!(!all.contains("is verified but no test links"), "{all}");
}

// AC-10: a missing runner data file means no marks are read; a file that is not TOML, lacks a key, has
// an unknown key or a bad glob is a refusal (exit 2) with no `spec:` line; the runner of `[check]` names
// the file.
#[test]
fn runner_data() {
    const VALID: &str = "files = [\"**/*.rs\"]\ncomment = \"//\"\nbetween = [\"//\", \"#[\"]\nattributes = [\"#[test]\"]\ndefinitions = [\"fn \"]\n";
    const PATH: &str = ".stapel/config/test-marks/cargo.toml";
    let mark = format!("// {}: AAA-1\n", "Req");
    let repo = linking_repo("# ABC-1\n");
    let dir = repo.path();
    write(dir, "docs/spec/aaa.md", &unmarked_capability(1));
    write(dir, "crates/x/tests/x.rs", &format!("{mark}#[test]\nfn t() {{}}\n"));
    let run = |dir: &Path| {
        let out = stapel(dir).args(["lint", "ABC-1"]).output().unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };

    // A valid file links the test.
    write(dir, PATH, VALID);
    let (code, out, err) = run(dir);
    assert_eq!(code, 0, "{out}{err}");

    // A missing file: no mark is read, so the requirement has no link.
    std::fs::remove_file(dir.join(PATH)).unwrap();
    let (code, out, err) = run(dir);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("requirement AAA-1 is verified but no test links to it"), "{out}");
    assert!(!err.contains("test marks"), "{err}");

    // A bad file is a refusal, also when the tree has a finding; nothing is judged.
    let bad: [(&str, String, &str); 5] = [
        ("not TOML", "this is = not [ toml\n".to_string(), ""),
        ("no definitions", VALID.replace("definitions = [\"fn \"]\n", ""), "definitions"),
        ("unknown key", format!("{VALID}extra = 1\n"), "extra"),
        ("absolute glob", VALID.replace("**/*.rs", "/x"), "/x"),
        ("not a list", VALID.replace("[\"//\", \"#[\"]", "\"//\""), "between"),
    ];
    for finding in [false, true] {
        if finding {
            write(
                dir,
                TICKET,
                "# ABC-1\n\n## Proof\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-1 | one | `x::a` | NOPE-1 |\n",
            );
        }
        for (name, text, word) in &bad {
            write(dir, PATH, text);
            let (code, out, err) = run(dir);
            assert_eq!(code, 2, "{name}: {out}{err}");
            assert!(
                err.contains(&format!("stapel: test marks: {PATH}: ")),
                "{name}: {err}"
            );
            assert!(err.contains(word), "{name}: {err}");
            assert!(!out.contains("spec:"), "{name}: {out}");
        }
    }
    write(dir, TICKET, "# ABC-1\n");

    // With `[check] runner = "junit"` the file is `junit.toml`; `cargo.toml` is not read.
    let path = dir.join(".stapel/stapel.toml");
    let config = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        format!("{config}\n[check]\nrunner = \"junit\"\ncommand = \"sh run.sh {{file}}\"\nreport = \"junit.xml\"\n"),
    )
    .unwrap();
    write(dir, PATH, "this is = not [ toml\n");
    let junit = "files = [\"**/*.test.ts\"]\ncomment = \"//\"\nbetween = [\"//\", \"@\"]\nattributes = [\"@test\"]\ndefinitions = [\"function \"]\n";
    write(dir, ".stapel/config/test-marks/junit.toml", junit);
    write(
        dir,
        "src/x.test.ts",
        &format!("{mark}@test\nfunction t() {{}}\n"),
    );
    std::fs::remove_file(dir.join("crates/x/tests/x.rs")).unwrap();
    let (code, out, err) = run(dir);
    assert_eq!(code, 0, "{out}{err}");
    write(dir, ".stapel/config/test-marks/junit.toml", "this is = not [ toml\n");
    let (code, out, err) = run(dir);
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.contains("stapel: test marks: .stapel/config/test-marks/junit.toml: "),
        "{err}"
    );
}

// AC-12: a link fault of each kind of AC-2 to AC-9 in the ticket, two test files and two capability
// files gives the stdout of the golden file `spec_links.txt`.
#[test]
fn findings_of_broken_links() {
    let ticket = "# ABC-1\n\n## Description\n\n\
        - 2026-12-21: AC-5 covers no requirement: only a refusal\n\n\
        ## Spec\n\n\
        | № | Criterion | Test |\n|---|---|---|\n| AC-1 | one | `x::a` |\n\n\
        | № | Criterion | Test | Req |\n|---|---|---|---|\n\
        | AC-2 | two | `x::a` |  |\n\
        | AC-3 | three | `x::a` | AAA-1,AAA-2 |\n\
        | AC-4 | four | `x::a` | AAA-9, AAA-1 |\n\
        | AC-5 | five | `x::a` | none |\n\
        | AC-6 | six | `x::a` | none |\n\
        | AC-7 | seven | `x::a` | AAA-90 |\n\
        \n## Proof\n\n| № | Criterion | Test |\n|---|---|---|\n| AC-1 | one | `x::a` |\n";
    let repo = linking_repo(ticket);
    let dir = repo.path();
    write(dir, "docs/spec/aaa.md", &unmarked_capability(2));
    write(
        dir,
        "docs/spec/bbb.md",
        "---\nid: BBB\n---\n\n# BBB title\n\n## BBB-1 — Title\n\nWhen asked, it works.\n\n## Out of scope\n\nNothing.\n",
    );
    let mark = |ids: &str| format!("// {}: {ids}\n", "Req");
    write(
        dir,
        "crates/x/tests/f.rs",
        &format!(
            "{}#[test]\nfn one() {{}}\n\n{}#[test]\nfn two() {{}}\n\n{}#[test]\nfn three() {{}}\n\n{}let x = 1;\n",
            format!("// {}:\n", "Req"),
            mark("AAA-9"),
            mark("AAA-1"),
            mark("AAA-1"),
        ),
    );
    write(
        dir,
        "crates/x/tests/g.rs",
        &format!("{}#[test]\nfn four() {{}}\n\n{}", mark("AAA-90"), mark("AAA-1")),
    );
    commit(dir, "a broken tree");
    let out = stapel(dir).args(["lint", "ABC-1"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8(out.stdout).unwrap();
    let golden = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/spec_links.txt"),
    )
    .unwrap();
    assert_eq!(text, golden);
}

/// STP-73 step 1: the lines of the test file `path` and the ids that the lint finds unlinked. Each case
/// is a mark with id `AAA-<n>`, the lines under it, and whether it links a test.
fn wider_run(path: &str, cases: &[(&[&str], bool)]) -> (Vec<String>, String) {
    let repo = linking_repo("# ABC-1\n");
    let dir = repo.path();
    write(dir, "docs/spec/aaa.md", &unmarked_capability(cases.len()));
    commit(dir, "tree");
    let mut lines: Vec<String> = Vec::new();
    let mut want: Vec<String> = Vec::new();
    for (n, (rest, links)) in cases.iter().enumerate() {
        if !links {
            want.push(format!("spec: {path}:{}: mark stands above no test", lines.len() + 1));
        }
        lines.push(format!("// {}: AAA-{}", "Req", n + 1));
        lines.extend(rest.iter().map(|l| l.to_string()));
        lines.push(String::new());
    }
    write(dir, path, &(lines.join("\n") + "\n"));
    let (_, _, all) = lint(dir);
    // The unlinked requirements are exactly those of the cases that must not link.
    let mut got = spec_lines_of(&all, path);
    got.sort();
    want.sort();
    let unlinked: Vec<String> = all
        .lines()
        .filter(|l| l.contains("is verified but no test links to it"))
        .map(String::from)
        .collect();
    let expected: Vec<String> = cases
        .iter()
        .enumerate()
        .filter(|(_, (_, links))| !links)
        .map(|(n, _)| format!("requirement AAA-{} is verified but no test links to it", n + 1))
        .collect();
    let all_unlinked_ok = expected.len() == unlinked.len()
        && expected.iter().all(|e| unlinked.iter().any(|u| u.ends_with(e.as_str())));
    let summary = if got == want && all_unlinked_ok {
        Vec::new()
    } else {
        vec![format!("want {want:?} and {expected:?}"), format!("got {got:?} and {unlinked:?}")]
    };
    (summary, all)
}

// AC-1: a mark above a function with a test attribute of the wider forms links the test; `#[cfg(test)]`,
// `#[doc = "a test"]` and `#[tested]` are no test attribute.
#[test]
fn wider_test_attributes() {
    let cases: [(&[&str], bool); 10] = [
        (&["#[tokio::test]", "async fn a() {}"], true),
        (&["#[tokio::test(flavor = \"multi_thread\")]", "async fn b() {}"], true),
        (&["#[rstest]", "fn c() {}"], true),
        (&["#[sqlx::test]", "async fn d() {}"], true),
        (&["#[test_case(1)]", "fn e() {}"], true),
        (&["#[case(1)]", "#[test]", "fn f() {}"], true),
        (&["#[tokio::test]", "#[should_panic]", "async fn g() {}"], true),
        (&["#[cfg(test)]", "fn h() {}"], false),
        (&["#[doc = \"a test\"]", "fn i() {}"], false),
        (&["#[tested]", "fn j() {}"], false),
    ];
    let (diff, all) = wider_run("crates/x/tests/w.rs", &cases);
    assert!(diff.is_empty(), "{diff:?}\n{all}");
}

// AC-1 (CR1-3): a mark above `#[test_case]` without arguments links the test with the data of `stapel init`.
#[test]
fn test_case_without_arguments() {
    let cases: [(&[&str], bool); 2] = [
        (&["#[test_case]", "fn a() {}"], true),
        (&["#[test_case]", "async fn b() {}"], true),
    ];
    let (diff, all) = wider_run("crates/x/tests/n.rs", &cases);
    assert!(diff.is_empty(), "{diff:?}\n{all}");
}

// AC-2: a mark above a test with any visibility and `async` links the test; a `pub(crate) struct` under
// `#[test]` is no test.
#[test]
fn wider_definitions() {
    let cases: [(&[&str], bool); 6] = [
        (&["#[test]", "pub(crate) fn a() {}"], true),
        (&["#[test]", "pub(super) async fn b() {}"], true),
        (&["#[test]", "pub(in crate::a) fn c() {}"], true),
        (&["#[test]", "pub async fn d() {}"], true),
        (&["#[test]", "pub(crate) async fn e() {}"], true),
        (&["#[test]", "pub(crate) struct T;"], false),
    ];
    let (diff, all) = wider_run("crates/x/tests/d.rs", &cases);
    assert!(diff.is_empty(), "{diff:?}\n{all}");
}

// AC-3: an attribute between a mark and its test may span several lines, also the test attribute, and
// also with the data file of STP-71; an attribute that never closes leaves the mark above no test.
#[test]
fn attribute_over_lines() {
    let cases: [(&[&str], bool); 10] = [
        (&["#[cfg_attr(", "    feature = \"a\",", "    ignore", ")]", "#[test]", "fn a() {}"], true),
        (&["#[tokio::test(", "    flavor = \"multi_thread\",", "    worker_threads = 2", ")]", "async fn b() {}"], true),
        (&["#[cfg_attr(feature = \"a)]\",", "    ignore)]", "#[test]", "fn c() {}"], true),
        (&["#[cfg_attr(", "    // ) ] \" bracket and quote", "    ignore", ")]", "#[test]", "fn d() {}"], true),
        (&["#[doc = \"a", "b\"]", "#[test]", "fn e() {}"], true),
        (&["#[test] // slow", "fn f() {}"], true),
        (&["#[cfg_attr(", "#[test]", "fn g() {}"], false),
        (&["/// see (", "#[test]", "fn h() {}"], true),
        (&["#[test_case(", "    1,", "    2", ")]", "fn i() {}"], true),
        (&["#[test]", "#[cfg_attr(", "    a,", "    b", ")]", "fn j() {}"], true),
    ];
    let (diff, all) = wider_run("crates/x/tests/o.rs", &cases);
    assert!(diff.is_empty(), "{diff:?}\n{all}");

    // The data file of STP-71 reads a multi-line attribute too.
    const OLD: &str = "files = [\"**/*.rs\"]\ncomment = \"//\"\nbetween = [\"//\", \"#[\"]\nattributes = [\"#[test]\"]\ndefinitions = [\"fn \", \"pub fn \", \"async fn \"]\n";
    let repo = linking_repo("# ABC-1\n");
    let dir = repo.path();
    write(dir, "docs/spec/aaa.md", &unmarked_capability(1));
    write(dir, ".stapel/config/test-marks/cargo.toml", OLD);
    let mark = format!("// {}: AAA-1\n", "Req");
    write(
        dir,
        "crates/x/tests/old.rs",
        &format!("{mark}#[cfg_attr(\n    a,\n    b\n)]\n#[test]\nfn t() {{}}\n"),
    );
    let (code, _, all) = lint(dir);
    assert_eq!(code, 0, "{all}");
    assert!(!all.contains("no test"), "{all}");
}

// STP-73 AC-7: the cells of a criteria row follow the Row rule: an escaped bar and a lone backtick do not
// split the Criterion cell, a last `\|` is text of the last cell, `\\|` splits.
#[test]
fn escaped_bars() {
    let text = "# ABC-1\n\n## Spec\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n\
        | AC-1 | a\\|b ` c | x | AAA-1 |\n\
        | AC-2 | row | `x::a` | AAA-1 | text \\|\n\
        | AC-3 | a\\\\|b | AAA-9 | AAA-1 |\n";
    let text = format!("{text}{PROOF}");
    let repo = linking_repo(&text);
    let (code, lines, all) = lint(repo.path());
    assert_eq!(code, 1, "{all}");
    assert_eq!(
        lines,
        [format!("spec: {TICKET}:9: AC-3: unknown requirement AAA-9")],
        "{all}"
    );

    // A line `|` or `|:|` under the header is no separator: the criteria header has no table, so its
    // row names no unknown requirement.
    for under in ["|", "|:|"] {
        let text = format!(
            "# ABC-1\n\n## Spec\n\n| № | Criterion | Test | Req |\n{under}\n| AC-1 | row | `x::a` | AAA-9 |\n{PROOF}"
        );
        let repo = linking_repo(&text);
        let (_, lines, all) = lint(repo.path());
        assert_eq!(lines, Vec::<String>::new(), "{under}: {all}");
    }
}
