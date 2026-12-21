//! STP-71 step 1: the reader of criterion links and test marks.

use stapel_core::spec_links::{criteria, marks, none_lines, parse, ReqCell};

const RUNNER: &str = "files = [\"**/*.rs\"]\ncomment = \"//\"\nbetween = [\"//\", \"#[\"]\nattributes = [\"#[test]\"]\ndefinitions = [\"fn \", \"pub fn \", \"async fn \"]\n";

/// A mark line built from pieces, so that no source line of this file reads as a mark.
fn mark(rest: &str) -> String {
    let slashes = ["/", "/"].concat();
    let word = ["R", "eq"].concat();
    format!("{slashes} {word}: {rest}")
}

#[test]
fn reads_links() {
    let ticket = [
        "# STP-9: Example".to_string(),
        String::new(),
        "## Description".to_string(),
        String::new(),
        "- 2026-12-21: AC-2 covers no requirement: it is a refusal of the tool.".to_string(),
        String::new(),
        "| № | Criterion | Req | Test |".to_string(),
        "|---|---|---|---|".to_string(),
        "| AC-1 | One | A-1, A-2 | `a::first`, `b::second` |".to_string(),
        "| AC-2 | Two | none | `a::third` |".to_string(),
        "| AC-3 | Three |  | `a::fourth` |".to_string(),
        "| AC-4 | Four | A-1,A-2 | `a::fifth` |".to_string(),
        String::new(),
        "| № | Criterion | Test |".to_string(),
        "|---|---|---|".to_string(),
        "| AC-5 | Five | `a::sixth` |".to_string(),
        String::new(),
    ]
    .join("\n");

    let got = criteria(&ticket);
    assert_eq!(got.no_req_headers, vec![14], "{got:?}");
    let rows: Vec<(u64, usize)> = got.rows.iter().map(|r| (r.n, r.line)).collect();
    assert_eq!(rows, vec![(1, 9), (2, 10), (3, 11), (4, 12)], "{got:?}");
    assert_eq!(
        got.rows[0].req,
        ReqCell::Ids(vec!["A-1".to_string(), "A-2".to_string()])
    );
    assert_eq!(
        got.rows[0].tests,
        vec!["a::first".to_string(), "b::second".to_string()]
    );
    assert_eq!(got.rows[1].req, ReqCell::None);
    assert_eq!(got.rows[1].tests, vec!["a::third".to_string()]);
    assert_eq!(got.rows[2].req, ReqCell::Empty);
    assert_eq!(got.rows[3].req, ReqCell::Bad("A-1,A-2".to_string()));

    assert_eq!(none_lines(&ticket), vec![2]);

    let data = parse(RUNNER).expect("runner data");
    assert_eq!(data.files, vec!["**/*.rs".to_string()]);
    assert_eq!(data.comment, "//");
    assert!(parse("files = [\"**/*.rs\"]\n").is_err());

    let source = [
        mark("A-1, A-2"),
        "#[test]".to_string(),
        "fn first() {}".to_string(),
        String::new(),
        mark("A-3"),
        "/// docs".to_string(),
        "#[ignore]".to_string(),
        "#[test]".to_string(),
        "pub fn second() {}".to_string(),
        String::new(),
        mark("a-1").replace(" R", "R"),
        "fn third() {}".to_string(),
    ]
    .join("\n");
    let found = marks(&source, &data);
    let got: Vec<(usize, Option<Vec<&str>>, Option<&str>)> = found
        .iter()
        .map(|m| {
            (
                m.line,
                m.ids
                    .as_ref()
                    .ok()
                    .map(|ids| ids.iter().map(String::as_str).collect()),
                m.test.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            (1, Some(vec!["A-1", "A-2"]), Some("first")),
            (5, Some(vec!["A-3"]), Some("second")),
            (11, None, None),
        ],
        "{found:?}"
    );
}
