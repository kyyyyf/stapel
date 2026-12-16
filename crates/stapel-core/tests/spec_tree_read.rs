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
