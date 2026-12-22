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

/// STP-73 step 1: the test of the lines `lines` (the attribute lines, then the definition line) under a
/// mark, read with the Entries `attributes` and `definitions`.
fn found(attributes: &[&str], definitions: &[&str], lines: &[&str]) -> Option<String> {
    let data = stapel_core::spec_links::RunnerData {
        files: vec!["**/*.rs".to_string()],
        comment: "//".to_string(),
        between: vec!["//".to_string(), "#[".to_string()],
        attributes: attributes.iter().map(|s| s.to_string()).collect(),
        definitions: definitions.iter().map(|s| s.to_string()).collect(),
    };
    let mut source = vec![mark("A-1")];
    source.extend(lines.iter().map(|l| l.to_string()));
    let got = marks(&source.join("\n"), &data);
    assert_eq!(got.len(), 1, "{got:?}");
    got[0].test.clone()
}

// AC-4: `*` matches a run of characters that holds no blank, quote or bracket (also none); `(...)` matches
// a bracket pair with nested brackets and strings; an Entry matches the Attribute text as a whole; a
// definition Entry matches the start of the line and a name follows.
#[test]
fn entry_patterns() {
    let star = ["#[*test]"];
    let def = ["fn "];
    let one = |attrs: &[&str], attr: &str| found(attrs, &def, &[attr, "fn t() {}"]);
    assert_eq!(one(&star, "#[test]").as_deref(), Some("t"));
    assert_eq!(one(&star, "#[tokio::test]").as_deref(), Some("t"));
    assert_eq!(one(&star, "#[rstest]").as_deref(), Some("t"));
    assert_eq!(one(&star, "#[a test]"), None);
    assert_eq!(one(&star, "#[a\"test]"), None);
    assert_eq!(one(&star, "#[a'test]"), None);
    assert_eq!(one(&star, "#[a(test]"), None);
    assert_eq!(one(&star, "#[a]test]"), None);
    assert_eq!(one(&star, "#[cfg(test)]"), None);
    assert_eq!(one(&star, "#[tested]"), None);

    let paren = ["#[test_case(...)]"];
    assert_eq!(one(&paren, "#[test_case(1)]").as_deref(), Some("t"));
    assert_eq!(one(&paren, "#[test_case(f(1, (2)), [3])]").as_deref(), Some("t"));
    assert_eq!(one(&paren, "#[test_case(\"a)\", 1)]").as_deref(), Some("t"));
    assert_eq!(one(&paren, "#[test_case()]").as_deref(), Some("t"));
    assert_eq!(one(&paren, "#[test_case]"), None);
    assert_eq!(one(&paren, "#[test_case(1]"), None);
    assert_eq!(one(&paren, "#[test_case(1)] // x").as_deref(), Some("t"));
    // The `)` that closes the list is the first one that makes the text Balanced.
    assert_eq!(one(&paren, "#[test_case(1)(2)]"), None);

    // A part of the Attribute text is no match.
    assert_eq!(one(&["#[test"], "#[test]"), None);
    assert_eq!(one(&["test]"], "#[test]"), None);
    assert_eq!(one(&["#[test]"], "#[test]").as_deref(), Some("t"));

    // Definitions: a start with `(...)`, and a name after it.
    let defs = ["fn ", "pub(...) fn ", "pub(...) async fn "];
    let two = |line: &str| found(&["#[test]"], &defs, &["#[test]", line]);
    assert_eq!(two("pub(crate) fn a() {}").as_deref(), Some("a"));
    assert_eq!(two("pub(in crate::a) async fn b() {}").as_deref(), Some("b"));
    assert_eq!(two("pub(crate) struct T;"), None);
    assert_eq!(two("fn () {}"), None);
    assert_eq!(two("fn "), None);

    // The line comment is the `comment` marker of the runner data.
    let other = |lines: &[&str]| {
        let data = stapel_core::spec_links::RunnerData {
            files: vec!["**/*.rs".to_string()],
            comment: "--".to_string(),
            between: vec!["--".to_string(), "#[".to_string()],
            attributes: vec!["#[test]".to_string(), "-- ok".to_string()],
            definitions: vec!["fn ".to_string()],
        };
        let mut source = vec![format!("-- {}: A-1", ["R", "eq"].concat())];
        source.extend(lines.iter().map(|l| l.to_string()));
        marks(&source.join("\n"), &data)[0].test.clone()
    };
    assert_eq!(other(&["#[test] -- slow", "fn t() {}"]).as_deref(), Some("t"));
    assert_eq!(other(&["#[test] // slow", "fn t() {}"]), None);
    assert_eq!(other(&["#[cfg_attr(", "  a, -- )", "  b", ")]", "#[test]", "fn t() {}"]).as_deref(), Some("t"));
    // A line of another string of `between` is compared as it is, with no comment dropped and no joining.
    assert_eq!(other(&["-- ok", "fn t() {}"]).as_deref(), Some("t"));
    assert_eq!(other(&["-- (", "#[test]", "fn t() {}"]).as_deref(), Some("t"));
    assert_eq!(other(&["-- no", "fn t() {}"]), None);

    // A line that starts with any prefix of `between` that ends in a bracket is an attribute, in any order.
    let order = |between: [&str; 2]| {
        let data = stapel_core::spec_links::RunnerData {
            files: vec!["**/*.rs".to_string()],
            comment: "//".to_string(),
            between: between.iter().map(|s| s.to_string()).collect(),
            attributes: vec!["#[test]".to_string()],
            definitions: vec!["fn ".to_string()],
        };
        let source = [mark("A-1"), "#[a(".to_string(), "  b".to_string(), ")]".to_string(), "#[test]".to_string(), "fn t() {}".to_string()];
        marks(&source.join("\n"), &data)[0].test.clone()
    };
    assert_eq!(order(["#[", "#"]).as_deref(), Some("t"));
    assert_eq!(order(["#", "#["]).as_deref(), Some("t"));

    // Ten `*` against 5000 characters that do not match end.
    let ten = ["#[*a*a*a*a*a*a*a*a*a*a*b]"];
    let long = format!("#[{}]", "a".repeat(5000));
    assert_eq!(one(&ten, &long), None);
}

// AC-5: the data file of STP-71 (no `*`, no `(...)`) keeps its meaning: `#[tokio::test]` and `pub(crate) fn`
// link nothing; an attribute over several lines and a line comment after an attribute read as in AC-3.
#[test]
fn old_data_keeps_its_meaning() {
    let data = parse(RUNNER).expect("runner data");
    let test_of = |lines: &[&str]| {
        let mut source = vec![mark("A-1")];
        source.extend(lines.iter().map(|l| l.to_string()));
        let got = marks(&source.join("\n"), &data);
        assert_eq!(got.len(), 1, "{got:?}");
        got[0].test.clone()
    };
    for attribute in ["#[tokio::test]", "#[tokio::test(flavor = \"x\")]", "#[rstest]", "#[sqlx::test]", "#[test_case(1)]"] {
        assert_eq!(test_of(&[attribute, "fn t() {}"]), None, "{attribute}");
    }
    for definition in ["pub(crate) fn t() {}", "pub(super) fn t() {}", "pub(in a::b) fn t() {}", "pub async fn t() {}"] {
        assert_eq!(test_of(&["#[test]", definition]), None, "{definition}");
    }
    for definition in ["fn t() {}", "pub fn t() {}", "async fn t() {}"] {
        assert_eq!(test_of(&["#[test]", definition]).as_deref(), Some("t"), "{definition}");
    }
    assert_eq!(test_of(&["#[cfg_attr(", "    a,", "    b", ")]", "#[test]", "fn t() {}"]).as_deref(), Some("t"));
    assert_eq!(test_of(&["#[test] // slow", "fn t() {}"]).as_deref(), Some("t"));
}

// AC-5 (XR1-1, XR1-3): the data file that the earlier `stapel init` wrote, word for word, keeps its meaning;
// the same file with an empty `comment` is refused.
#[test]
fn data_file_of_the_earlier_init() {
    let first = format!("# Test marks of a cargo project: where tests live and how a `{}` comment finds its test.", mark("<id>"));
    let text = [
        first.as_str(),
        "# `files`: globs of the test files. `comment`: the comment marker of a mark.",
        "# `between`: prefixes of the lines allowed between a mark and its test (comments, doc comments, attributes).",
        "# `attributes`: the lines that make a definition a test. `definitions`: prefixes of the line that defines a test.",
        "",
        "files = [\"**/*.rs\"]",
        "comment = \"//\"",
        "between = [\"//\", \"#[\"]",
        "attributes = [\"#[test]\"]",
        "definitions = [\"fn \", \"pub fn \", \"async fn \", \"pub async fn \"]",
        "",
    ]
    .join("\n");
    let empty = text.replace("comment = \"//\"", "comment = \"\"");
    let data = parse(&text).expect("runner data");
    let test_of = |lines: &[&str]| {
        let mut source = vec![mark("A-1")];
        source.extend(lines.iter().map(|l| l.to_string()));
        let got = marks(&source.join("\n"), &data);
        assert_eq!(got.len(), 1, "{got:?}");
        got[0].test.clone()
    };
    for definition in ["fn t() {}", "pub fn t() {}", "async fn t() {}", "pub async fn t() {}"] {
        assert_eq!(test_of(&["#[test]", definition]).as_deref(), Some("t"), "{definition}");
    }
    assert_eq!(test_of(&["#[tokio::test]", "fn t() {}"]), None);
    assert_eq!(test_of(&["#[test]", "pub(crate) fn t() {}"]), None);
    let refused = parse(&empty).err().expect("an empty comment is refused");
    assert!(refused.contains("comment is not a text"), "{refused}");
}
