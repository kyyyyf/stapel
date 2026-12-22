//! STP-72 step 1: the reader and the merge of the spec delta.

use std::collections::BTreeMap;

use stapel_core::hash::section_hash;
use stapel_core::spec_delta::{
    faults, merge, read, requirement_hash, requirement_text, stale, Kind,
};
use stapel_core::spec_tree;

const DIR: &str = "docs/spec";

fn file(path: &str, text: &str) -> (String, Vec<u8>) {
    (path.to_string(), text.as_bytes().to_vec())
}

fn tree_files() -> Vec<(String, Vec<u8>)> {
    vec![
        file(
            "docs/spec/README.md",
            "# Map\n\n## Capabilities\n\nNone yet.\n",
        ),
        file(
            "docs/spec/a.md",
            "---\nid: A\n---\n\n# Alpha\n\n## A-1 — First\n\nWhen asked, it works.\n\n## A-2 — Second\n\nThe tool does two.\n\n## Out of scope\n\nNothing.\n",
        ),
        file(
            "docs/spec/b.md",
            "---\nid: B\n---\n\n# Beta\n\n## B-1 — Gone\n\nThe tool goes.\n\n## B-2 — Stays\n\nThe tool stays.\n\n## Out of scope\n\nNothing.\n",
        ),
    ]
}

fn description() -> String {
    [
        "Intro.",
        "",
        "### Spec delta",
        "",
        "Ignored.",
        "",
        "#### New capability C — docs/spec/c.md — Gamma",
        "",
        "Nothing here.",
        "",
        "#### ADDED A-3 — Third",
        "",
        "When asked, it adds.",
        "",
        "#### MODIFIED A-1 — First changed",
        "",
        "When asked, it works better.",
        "",
        "#### REMOVED B-1",
        "",
        "#### ADDED C-1 — Gamma one",
        "",
        "When asked, gamma runs.",
        "",
        "### Decisions",
        "",
    ]
    .join("\n")
}

#[test]
fn reads_and_merges() {
    // The blocks: kind, id, title, path, text and line.
    let delta = read(&description());
    assert!(delta.faults.is_empty(), "{:?}", delta.faults);
    assert_eq!(delta.line, Some(3));
    let got: Vec<(Kind, &str, &str, Option<&str>, &str, usize)> = delta
        .blocks
        .iter()
        .map(|b| {
            (
                b.kind,
                b.id.as_str(),
                b.title.as_str(),
                b.path.as_deref(),
                b.text.as_str(),
                b.line,
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            (
                Kind::NewCapability,
                "C",
                "Gamma",
                Some("docs/spec/c.md"),
                "Nothing here.",
                7
            ),
            (Kind::Added, "A-3", "Third", None, "When asked, it adds.", 11),
            (
                Kind::Modified,
                "A-1",
                "First changed",
                None,
                "When asked, it works better.",
                15
            ),
            (Kind::Removed, "B-1", "", None, "", 19),
            (
                Kind::Added,
                "C-1",
                "Gamma one",
                None,
                "When asked, gamma runs.",
                21
            ),
        ]
    );

    // The faults of the form.
    let bad = ["### Spec delta", "", "#### Foo", "", "#### REMOVED B-1", "", "#### REMOVED B-1", "", "### Spec delta", ""]
        .join("\n");
    let bad = read(&bad);
    let got: Vec<(usize, &str)> = bad
        .faults
        .iter()
        .map(|f| (f.line, f.message.as_str()))
        .collect();
    assert_eq!(
        got,
        vec![
            (3, "bad delta block: #### Foo"),
            (7, "B-1 is in two delta blocks"),
            (9, "second spec delta"),
        ]
    );

    // The faults against the tree: none for a clean Delta.
    let files = tree_files();
    let tree = spec_tree::read(&files, DIR);
    assert!(tree.findings.is_empty(), "{:?}", tree.findings);
    // `exists` asks the file system: the map is there, a new file is not.
    let map_only = |p: &str| p == "docs/spec/README.md";
    assert!(faults(&delta, &tree, DIR, &map_only).is_empty());

    let broken = [
        "### Spec delta",
        "",
        "#### MODIFIED A-9 — Nine",
        "",
        "Text.",
        "",
        "#### ADDED A-1 — Again",
        "",
        "Text.",
        "",
        "#### New capability B — docs/spec/z.md — Zed",
        "",
        "#### New capability C — docs/spec/c.md — Gamma",
        "",
    ]
    .join("\n");
    let broken = read(&broken);
    assert!(broken.faults.is_empty(), "{:?}", broken.faults);
    let exists = |p: &str| p == "docs/spec/c.md" || p == "docs/spec/README.md";
    let got: Vec<(usize, String)> = faults(&broken, &tree, DIR, &exists)
        .into_iter()
        .map(|f| (f.line, f.message))
        .collect();
    assert_eq!(
        got,
        vec![
            (3, "MODIFIED A-9: no such requirement".to_string()),
            (7, "ADDED A-1: id taken at docs/spec/a.md:7".to_string()),
            (11, "new capability B: id taken in docs/spec/b.md".to_string()),
            (13, "new capability C: docs/spec/c.md exists".to_string()),
        ]
    );

    // The text and the hash of a requirement.
    let a = std::str::from_utf8(&files[1].1).unwrap();
    let b = std::str::from_utf8(&files[2].1).unwrap();
    let first = requirement_text(a, "A-1").expect("A-1 has a text");
    assert_eq!(first, "## A-1 — First\n\nWhen asked, it works.");
    assert_eq!(requirement_text(a, "A-2").as_deref(), Some("## A-2 — Second\n\nThe tool does two."));
    assert_eq!(requirement_text(a, "A-9"), None);
    assert_eq!(requirement_hash(&first), section_hash(&first));
    assert!(requirement_hash(&first).starts_with("sha256:"));

    // The stale ids: none while the files match, the id of an edited or a deleted requirement after.
    let mut base: BTreeMap<String, String> = BTreeMap::new();
    base.insert("A-1".to_string(), requirement_hash(&first));
    let gone = requirement_text(b, "B-1").expect("B-1 has a text");
    base.insert("B-1".to_string(), requirement_hash(&gone));
    assert!(stale(&delta, &base, &files).is_empty());

    let mut edited = tree_files();
    edited[1] = file(
        "docs/spec/a.md",
        &a.replace("When asked, it works.", "When asked, it works well."),
    );
    assert_eq!(stale(&delta, &base, &edited), vec!["A-1".to_string()]);
    let mut deleted = tree_files();
    deleted[2] = file(
        "docs/spec/b.md",
        "---\nid: B\n---\n\n# Beta\n\n## B-2 — Stays\n\nThe tool stays.\n\n## Out of scope\n\nNothing.\n",
    );
    assert_eq!(stale(&delta, &base, &deleted), vec!["B-1".to_string()]);
    let mut other = tree_files();
    other[1] = file("docs/spec/a.md", &a.replace("The tool does two.", "The tool does two things."));
    assert!(stale(&delta, &base, &other).is_empty());

    // The Merged tree: the path and the text of each changed file, in path order.
    let merged = merge(&delta, &files, DIR, "STP-9");
    let paths: Vec<&str> = merged.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        paths,
        vec![
            "docs/spec/README.md",
            "docs/spec/a.md",
            "docs/spec/b.md",
            "docs/spec/c.md"
        ]
    );
    assert_eq!(merged[0].1, "# Map\n\n## Capabilities\n\n- `c.md` — Gamma\n");
    assert_eq!(
        merged[1].1,
        "---\nid: A\n---\n\n# Alpha\n\n## A-1 — First changed\n\nWhen asked, it works better.\n\n## A-2 — Second\n\nThe tool does two.\n\n## A-3 — Third\n\nWhen asked, it adds.\n\n## Out of scope\n\nNothing.\n"
    );
    assert_eq!(
        merged[2].1,
        "---\nid: B\n---\n\n# Beta\n\n## B-2 — Stays\n\nThe tool stays.\n\n## Out of scope\n\nNothing.\n\n## Removed\n\n- B-1 — Gone — removed in STP-9\n"
    );
    assert_eq!(
        merged[3].1,
        "---\nid: C\n---\n\n# Gamma\n\n## C-1 — Gamma one\n\nWhen asked, gamma runs.\n\n## Out of scope\n\nNothing here.\n"
    );

    // The writes of the close mark a New capability file as new; a changed old file is not marked.
    let repo = tempfile::tempdir().unwrap();
    let git = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(repo.path())
        .status()
        .unwrap();
    assert!(git.success());
    for (path, bytes) in tree_files() {
        let full = repo.path().join(&path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, bytes).unwrap();
    }
    let writes = stapel_core::spec_delta::close_writes(&description(), None, repo.path(), Some(DIR), "STP-9")
        .unwrap()
        .expect("the text has a delta");
    assert!(writes.files.iter().any(|(p, _)| p == "docs/spec/a.md"));
    assert_eq!(writes.created, vec!["docs/spec/c.md".to_string()]);

    // A new file is linked: it is made when none is there and never replaces a file at the path.
    let made = stapel_core::spec_delta::create_new(repo.path(), "docs/spec/new/d.md", b"fresh\n");
    assert_eq!(made, Ok(()));
    assert_eq!(std::fs::read(repo.path().join("docs/spec/new/d.md")).unwrap(), b"fresh\n");
    let refused = stapel_core::spec_delta::create_new(repo.path(), "docs/spec/new/d.md", b"other\n");
    assert_eq!(refused, Err("close: docs/spec/new/d.md exists".to_string()));
    assert_eq!(std::fs::read(repo.path().join("docs/spec/new/d.md")).unwrap(), b"fresh\n");

    // The merged tree reads without a finding.
    let mut after = tree_files();
    for (path, text) in &merged {
        match after.iter_mut().find(|(p, _)| p == path) {
            Some(entry) => entry.1 = text.as_bytes().to_vec(),
            None => after.push(file(path, text)),
        }
    }
    after.sort();
    let tree = spec_tree::read(&after, DIR);
    assert!(tree.findings.is_empty(), "{:?}", tree.findings);
}

// AC-10 (STP-73): a heading in a fenced block or an HTML comment, by the rules of the sections of `ticket.md`,
// neither starts nor ends the Delta or a Block, and the lines of a comment are no part of a Block text.
#[test]
fn headings_in_a_block() {
    let three = "`".repeat(3);
    let four = "`".repeat(4);

    // A commented `### Spec delta` is no Delta.
    let delta = read("Intro.\n\n<!--\n### Spec delta\n\n#### ADDED A-3 — Third\n\nText.\n-->\n\nOutro.\n");
    assert_eq!(delta.line, None);
    assert!(delta.blocks.is_empty(), "{:?}", delta.blocks);
    assert!(delta.faults.is_empty(), "{:?}", delta.faults);

    // A commented Block between two live Blocks: the two stay, no comment line is in a text.
    let text = [
        "### Spec delta",
        "",
        "#### ADDED A-3 — Third",
        "",
        "Text three.",
        "",
        "<!--",
        "#### REMOVED A-1",
        "-->",
        "",
        "#### ADDED A-4 — Fourth",
        "",
        "Text four.",
        "",
    ]
    .join("\n");
    let delta = read(&text);
    assert!(delta.faults.is_empty(), "{:?}", delta.faults);
    let got: Vec<(Kind, &str, &str, usize)> = delta
        .blocks
        .iter()
        .map(|b| (b.kind, b.id.as_str(), b.text.as_str(), b.line))
        .collect();
    assert_eq!(
        got,
        vec![(Kind::Added, "A-3", "Text three.", 3), (Kind::Added, "A-4", "Text four.", 11)]
    );

    // A comment of one line in a Block text, and comment lines at its start and end, are left out.
    let text = "### Spec delta\n\n#### ADDED A-3 — Third\n\n<!-- first -->\n\nLine one.\n<!-- note -->\nLine two.\n\n<!-- last\nmore -->\n";
    let delta = read(text);
    assert!(delta.faults.is_empty(), "{:?}", delta.faults);
    assert_eq!(delta.blocks.len(), 1);
    assert_eq!(delta.blocks[0].text, "Line one.\nLine two.");

    // A fence of four backticks with a line of three and a heading, and a `~~~` fence with a line of three
    // backticks and a heading: the heading is text of the Block.
    let long_fence = format!("{four}\n{three}\n#### REMOVED A-1\n{four}");
    let tilde_fence = format!("~~~\n{three}\n#### REMOVED A-1\n~~~");
    for fence in [long_fence, tilde_fence] {
        let text = format!("### Spec delta\n\n#### ADDED A-3 — Third\n\nText.\n\n{fence}\n\nAfter.\n");
        let delta = read(&text);
        assert!(delta.faults.is_empty(), "{fence:?}: {:?}", delta.faults);
        assert_eq!(delta.blocks.len(), 1, "{fence:?}: {:?}", delta.blocks);
        assert_eq!(
            delta.blocks[0].text,
            format!("Text.\n\n{fence}\n\nAfter."),
            "{fence:?}"
        );
    }
}

// AC-11 (STP-73): the text and the hash of a requirement of a tree file go to its end past a fence of
// another length or kind, a MODIFIED replaces all of it, and an ADDED lands after the closing fence.
#[test]
fn fences_of_a_tree_file() {
    let three = "`".repeat(3);
    let four = "`".repeat(4);
    let long_fence = format!("{four}\n{three}\n## Inside\n{four}");
    let tilde_fence = format!("~~~\n{three}\n## Inside\n~~~");
    for fence in [long_fence, tilde_fence] {
        let a = format!(
            "---\nid: A\n---\n\n# Alpha\n\n## A-1 — First\n\nWhen asked, it works.\n\n{fence}\n\nAfter the fence.\n\n## Out of scope\n\nNothing.\n"
        );
        let files = vec![file("docs/spec/a.md", &a)];
        assert!(spec_tree::read(&files, DIR).findings.is_empty(), "{fence:?}");

        // The text and the hash go to the end.
        let whole = format!("## A-1 — First\n\nWhen asked, it works.\n\n{fence}\n\nAfter the fence.");
        assert_eq!(requirement_text(&a, "A-1").as_deref(), Some(whole.as_str()), "{fence:?}");
        assert_eq!(
            requirement_hash(&requirement_text(&a, "A-1").unwrap()),
            section_hash(&whole),
            "{fence:?}"
        );

        // A MODIFIED replaces all of it.
        let delta = read("### Spec delta\n\n#### MODIFIED A-1 — New\n\nNew text.\n");
        assert!(delta.faults.is_empty(), "{:?}", delta.faults);
        let merged = merge(&delta, &files, DIR, "STP-1");
        let want = a.replace(&whole, "## A-1 — New\n\nNew text.");
        assert_eq!(merged, vec![("docs/spec/a.md".to_string(), want)], "{fence:?}");

        // An ADDED after it stands after the closing fence and is a requirement of the tree.
        let delta = read("### Spec delta\n\n#### ADDED A-2 — Second\n\nWhen asked, it adds.\n");
        assert!(delta.faults.is_empty(), "{:?}", delta.faults);
        let merged = merge(&delta, &files, DIR, "STP-1");
        let want = a.replace(
            "After the fence.\n",
            "After the fence.\n\n## A-2 — Second\n\nWhen asked, it adds.\n",
        );
        assert_eq!(merged.len(), 1, "{fence:?}");
        assert_eq!(merged[0].1, want, "{fence:?}");
        let after = vec![file("docs/spec/a.md", &merged[0].1)];
        let tree = spec_tree::read(&after, DIR);
        assert!(tree.findings.is_empty(), "{fence:?}: {:?}", tree.findings);
        assert!(tree.known().contains("A-1") && tree.known().contains("A-2"), "{fence:?}");
    }
}
