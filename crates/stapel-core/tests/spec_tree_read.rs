//! STP-69 step 2: the reader of the spec tree.

use stapel_core::spec_tree::read;

fn file(path: &str, text: &str) -> (String, Vec<u8>) {
    (path.to_string(), text.as_bytes().to_vec())
}

#[test]
fn reads_a_capability() {
    let export = "---\nid: EXPORT\n---\n\n# Export\n\n## EXPORT-1 — Writes a file\n\nWhen the person runs export, the tool writes a file.\n\n## EXPORT-2 — Refuses a dirty tree\n\nThe tool refuses a dirty tree.\n\n## Out of scope\n\nNothing.\n";
    let files = vec![
        file("docs/spec/README.md", "# Map\n"),
        file("docs/spec/export.md", export),
        file("docs/spec/glossary.md", "# Glossary\n"),
    ];
    let tree = read(&files, "docs/spec");
    assert!(tree.findings.is_empty(), "{:?}", tree.findings);
    assert_eq!(tree.capabilities.len(), 1, "{:?}", tree.capabilities);
    let cap = &tree.capabilities[0];
    assert_eq!(cap.path, "docs/spec/export.md");
    assert_eq!(cap.id, "EXPORT");
    let got: Vec<(&str, &str, usize)> = cap
        .requirements
        .iter()
        .map(|r| (r.id.as_str(), r.title.as_str(), r.line))
        .collect();
    assert_eq!(
        got,
        vec![
            ("EXPORT-1", "Writes a file", 7),
            ("EXPORT-2", "Refuses a dirty tree", 11)
        ]
    );
}

// AC-22: a tree with faults gives findings with path, line and message, and the readable files.
#[test]
fn findings_carry_lines() {
    let good = "---\nid: GOOD\n---\n\n# Good\n\n## GOOD-1 — Works\n\nWhen asked, it works.\n";
    let files = vec![
        file("docs/spec/bad.md", "---\nid: bad\n---\n\n# Bad\n"),
        file("docs/spec/empty.md", ""),
        file("docs/spec/good.md", good),
        file("docs/spec/status.md", "---\nid: S\nstatus: x\n---\n\n# S\n"),
    ];
    let tree = read(&files, "docs/spec");
    let got: Vec<(&str, Option<usize>, &str)> = tree
        .findings
        .iter()
        .map(|f| (f.path.as_str(), f.line, f.message.as_str()))
        .collect();
    assert_eq!(
        got,
        vec![
            ("docs/spec/bad.md", Some(2), "bad capability id bad"),
            ("docs/spec/empty.md", Some(1), "no front matter"),
            ("docs/spec/good.md", Some(9), "no Out of scope"),
            ("docs/spec/status.md", Some(3), "unknown front matter key status"),
        ]
    );
    assert_eq!(tree.capabilities.len(), 1, "{:?}", tree.capabilities);
    assert_eq!(tree.capabilities[0].id, "GOOD");
    assert_eq!(tree.capabilities[0].requirements.len(), 1);
}

// AC-23: the result gives the mark of each requirement and each Removed line.
#[test]
fn reads_marks_and_removed() {
    use stapel_core::spec_tree::Mark;
    let text = "---\nid: MR\n---\n\n# Mr\n\n## MR-1 — Plain\n\nWhen asked, it works.\n\n## MR-2 — Read\n\nWhen asked, it works.\nMark: read\n\n## MR-3 — Assumed\n\nWhen asked, it works.\nMark: assumption\n\n## Out of scope\n\nNothing.\n\n## Removed\n\n- MR-4 — Old thing — removed in STP-3\n\n- MR-5 — A — B — removed in ABC-12\n";
    let files = vec![file("docs/spec/mr.md", text)];
    let tree = read(&files, "docs/spec");
    assert!(tree.findings.is_empty(), "{:?}", tree.findings);
    let cap = &tree.capabilities[0];
    let marks: Vec<(&str, Mark)> = cap
        .requirements
        .iter()
        .map(|r| (r.id.as_str(), r.mark))
        .collect();
    assert_eq!(
        marks,
        vec![
            ("MR-1", Mark::Verified),
            ("MR-2", Mark::Read),
            ("MR-3", Mark::Assumption)
        ]
    );
    let removed: Vec<(&str, &str, &str, usize)> = cap
        .removed
        .iter()
        .map(|r| (r.id.as_str(), r.title.as_str(), r.key.as_str(), r.line))
        .collect();
    assert_eq!(
        removed,
        vec![
            ("MR-4", "Old thing", "STP-3", 27),
            ("MR-5", "A — B", "ABC-12", 29)
        ]
    );
}
