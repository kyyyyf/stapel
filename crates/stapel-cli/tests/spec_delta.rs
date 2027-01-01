//! STP-72: the spec delta `### Spec delta` of an open ticket: its form and its place, read by `stapel lint`.

mod common;

use common::{git_config, git_in, stapel, stapel_repo, write};
use std::path::Path;

/// The path of the ticket `ABC-1` as a Delta finding names it.
const TICKET: &str = ".stapel/tickets/ABC-1/ticket.md";

/// A stapel repository whose spec tree has the capability `AAA` with the requirement `AAA-1` and an open
/// ticket `ABC-1` whose Description is `description`, committed.
fn delta_repo(description: &str) -> (tempfile::TempDir, String) {
    let repo = stapel_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
    write(
        dir,
        "docs/spec/aaa.md",
        "---\nid: AAA\n---\n\n# AAA title\n\n## AAA-1 — Does a thing\n\nWhen asked, the tool does a thing.\nMark: read\n\n## Out of scope\n\nNothing.\n",
    );
    let text = format!("# ABC-1\n\n## Description\n\n{description}\n## Spec\n\nNone.\n");
    write(dir, TICKET, &text);
    let state = serde_json::json!({
        "schema_version": 1,
        "key": "ABC-1",
        "title": "t",
        "confirmations": [],
    });
    write(dir, ".stapel/tickets/ABC-1/state.json", &state.to_string());
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "--allow-empty", "-m", "base"]);
    (repo, text)
}

/// The exit code and the Delta findings (line, message) of `stapel lint ABC-1`.
fn delta_findings(dir: &Path) -> (i32, Vec<(usize, String)>) {
    let out = stapel(dir).args(["lint", "ABC-1"]).output().unwrap();
    let prefix = format!("spec: {TICKET}:");
    let found = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix(&prefix))
        .filter_map(|rest| {
            let (line, message) = rest.split_once(": ")?;
            Some((line.parse().ok()?, message.to_string()))
        })
        .collect();
    (out.status.code().unwrap_or(-1), found)
}

/// The line number (from 1) of the `n`-th line of `text` that equals `line`.
fn line_of(text: &str, line: &str, n: usize) -> usize {
    text.lines()
        .enumerate()
        .filter(|(_, l)| *l == line)
        .nth(n)
        .unwrap_or_else(|| panic!("no line {line:?} number {n}"))
        .0
        + 1
}

// AC-2: a heading of no Block form and an id or a path in two blocks are Delta findings.
#[test]
fn block_form() {
    let bad = [
        "#### ADDED AAA-2",
        "#### ADDED AAA-3 - t",
        "#### Added AAA-4 — t",
        "#### REMOVED AAA-1 — t",
        "#### MODIFIED aaa-1 — t",
        "#### New capability BBB — docs/spec/bbb.md",
        "#### x",
    ];
    let description = format!(
        "### Spec delta\n\n{}\n#### ADDED AAA-9 — fenced\n\nText.\n\n```\n#### inside the fence\n```\n\n{}\n",
        bad[..6].join("\n\nText.\n\n"),
        bad[6]
    );
    let (repo, text) = delta_repo(&description);
    let (code, found) = delta_findings(repo.path());
    let want: Vec<(usize, String)> = bad
        .iter()
        .map(|h| (line_of(&text, h, 0), format!("bad delta block: {h}")))
        .collect();
    assert_eq!(code, 1, "{found:?}");
    assert_eq!(found, want, "{found:?}");

    let twice = "### Spec delta\n\n#### ADDED AAA-2 — t\n\n#### REMOVED AAA-2\n\n#### New capability BBB — docs/spec/b.md — B\n\n#### New capability BBB — docs/spec/c.md — C\n\n#### New capability CCC — docs/spec/b.md — D\n";
    let (repo, text) = delta_repo(twice);
    let (code, found) = delta_findings(repo.path());
    let found: Vec<(usize, String)> = found
        .into_iter()
        .filter(|(_, m)| m.ends_with("is in two delta blocks"))
        .collect();
    let want = vec![
        (line_of(&text, "#### REMOVED AAA-2", 0), "AAA-2 is in two delta blocks".to_string()),
        (
            line_of(&text, "#### New capability BBB — docs/spec/c.md — C", 0),
            "BBB is in two delta blocks".to_string(),
        ),
        (
            line_of(&text, "#### New capability CCC — docs/spec/b.md — D", 0),
            "docs/spec/b.md is in two delta blocks".to_string(),
        ),
    ];
    assert_eq!(code, 1, "{found:?}");
    assert_eq!(found, want, "{found:?}");
}

// AC-15: a second or a near-miss heading, a Delta with no block and a Delta without `[spec]`.
#[test]
fn delta_placement() {
    let block = "#### ADDED AAA-2 — t\n\nWhen asked, it does more.\n";

    let (repo, text) = delta_repo(&format!(
        "### Spec delta\n\n{block}\n### Spec delta\n\n{block}\n### Spec Delta\n\n{block}\n###  Spec delta\n\n{block}\n### spec delta\n\n{block}"
    ));
    let (code, found) = delta_findings(repo.path());
    let want = vec![
        (line_of(&text, "### Spec delta", 1), "second spec delta".to_string()),
        (
            line_of(&text, "### Spec Delta", 0),
            "bad spec delta heading: ### Spec Delta".to_string(),
        ),
        (
            line_of(&text, "###  Spec delta", 0),
            "bad spec delta heading: ###  Spec delta".to_string(),
        ),
        (
            line_of(&text, "### spec delta", 0),
            "bad spec delta heading: ### spec delta".to_string(),
        ),
    ];
    assert_eq!(code, 1, "{found:?}");
    assert_eq!(found, want, "{found:?}");

    // A Delta after `### Decisions` is read.
    let (repo, _) = delta_repo(&format!(
        "### Decisions\n\n- 2026-12-21: Decision (the person): a decision.\n\n### Spec delta\n\n{block}"
    ));
    let (code, found) = delta_findings(repo.path());
    assert_eq!((code, found), (0, vec![]), "after Decisions");

    let (repo, text) = delta_repo("### Spec delta\n\nOnly words.\n");
    let (code, found) = delta_findings(repo.path());
    let want = vec![(line_of(&text, "### Spec delta", 0), "spec delta has no block".to_string())];
    assert_eq!(code, 1, "{found:?}");
    assert_eq!(found, want, "{found:?}");

    // A trailing blank of the heading is read as the confirmation reads it: no finding.
    let (repo, _) = delta_repo(&format!("### Spec delta \n\n{block}"));
    let (code, found) = delta_findings(repo.path());
    assert_eq!((code, found), (0, vec![]), "a trailing blank");

    // A description section of another title is read: its Delta has the finding of an unknown id.
    let (repo, text) = delta_repo("### Spec delta\n\n#### MODIFIED ZZZ-1 — t\n\nWhen asked, it does more.\n");
    let toml = repo.path().join(".stapel/stapel.toml");
    let config = std::fs::read_to_string(&toml).unwrap();
    let entry = "[[sections]]\nid = \"description\"\ntitle = \"Brief\"\nowner = \"product\"\n\n";
    std::fs::write(&toml, config.replacen("[[sections]]", &format!("{entry}[[sections]]"), 1)).unwrap();
    let text = text.replace("## Description", "## Brief");
    write(repo.path(), TICKET, &text);
    let (code, found) = delta_findings(repo.path());
    let want = vec![(
        line_of(&text, "#### MODIFIED ZZZ-1 — t", 0),
        "MODIFIED ZZZ-1: no such requirement".to_string(),
    )];
    assert_eq!(code, 1, "{found:?}");
    assert_eq!(found, want, "a renamed description section");

    let (repo, text) = delta_repo(&format!("### Spec delta\n\n{block}"));
    let toml =repo.path().join(".stapel/stapel.toml");
    let config = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(&toml, common::replace_spec_table(&config, None)).unwrap();
    let (code, found) = delta_findings(repo.path());
    let want = vec![(
        line_of(&text, "### Spec delta", 0),
        "spec delta needs [spec] in .stapel/stapel.toml".to_string(),
    )];
    assert_eq!(code, 1, "{found:?}");
    assert_eq!(found, want, "{found:?}");
}

// AC-4: an ADDED id that is taken, or whose prefix names no capability.
#[test]
fn added_ids() {
    let description = "### Spec delta\n\n#### ADDED AAA-1 — Again\n\nText.\n\n#### ADDED AAA-9 — Back\n\nText.\n\n#### ADDED ZZZ-1 — Lost\n\nText.\n\n#### ADDED BBB-1 — Fresh\n\nText.\n\n#### New capability BBB — docs/spec/bbb.md — B\n";
    let (repo, text) = delta_repo(description);
    let aaa = "---\nid: AAA\n---\n\n# AAA title\n\n## AAA-1 — Does a thing\n\nWhen asked, the tool does a thing.\nMark: read\n\n## Out of scope\n\nNothing.\n\n## Removed\n\n- AAA-9 — Old — removed in ABC-1\n";
    write(repo.path(), "docs/spec/aaa.md", aaa);
    write(repo.path(), "docs/spec/README.md", "# Map\n");
    let (code, found) = delta_findings(repo.path());
    let want = vec![
        (
            line_of(&text, "#### ADDED AAA-1 — Again", 0),
            format!("ADDED AAA-1: id taken at docs/spec/aaa.md:{}", line_of(aaa, "## AAA-1 — Does a thing", 0)),
        ),
        (
            line_of(&text, "#### ADDED AAA-9 — Back", 0),
            format!("ADDED AAA-9: id taken at docs/spec/aaa.md:{}", line_of(aaa, "- AAA-9 — Old — removed in ABC-1", 0)),
        ),
        (line_of(&text, "#### ADDED ZZZ-1 — Lost", 0), "ADDED ZZZ-1: no capability ZZZ".to_string()),
    ];
    assert_eq!(code, 1, "{found:?}");
    assert_eq!(found, want, "{found:?}");
}

/// The Delta findings of a New capability block `heading` in a repository that has a map, after `setup`.
fn new_capability_findings(heading: &str, map: bool, setup: &dyn Fn(&Path)) -> Vec<String> {
    let description = format!("### Spec delta\n\n{heading}\n\nOut of scope text.\n");
    let (repo, text) = delta_repo(&description);
    if map {
        write(repo.path(), "docs/spec/README.md", "# Map\n");
    } else {
        let _ = std::fs::remove_file(repo.path().join("docs/spec/README.md"));
    }
    setup(repo.path());
    let (code, found) = delta_findings(repo.path());
    let line = line_of(&text, heading, 0);
    assert!(found.iter().all(|(l, _)| *l == line), "{found:?}");
    assert_eq!(code, i32::from(!found.is_empty()), "{found:?}");
    found.into_iter().map(|(_, m)| m).collect()
}

// AC-5: a New capability block names a free id, a free capability file and a tree with a map.
#[test]
fn new_capability() {
    let nothing = |_: &Path| {};
    let head = |id: &str, path: &str| format!("#### New capability {id} — {path} — T");

    assert_eq!(
        new_capability_findings(&head("BBB", "docs/spec/bbb.md"), true, &nothing),
        Vec::<String>::new()
    );
    assert_eq!(
        new_capability_findings(&head("AAA", "docs/spec/bbb.md"), true, &nothing),
        vec!["new capability AAA: id taken in docs/spec/aaa.md".to_string()]
    );
    assert_eq!(
        new_capability_findings(&head("BBB", "docs/spec/aaa.md"), true, &nothing),
        vec!["new capability BBB: docs/spec/aaa.md exists".to_string()]
    );
    let ignored = |d: &Path| {
        write(d, ".gitignore", "docs/spec/bbb.md\n");
        write(d, "docs/spec/bbb.md", "ignored\n");
    };
    assert_eq!(
        new_capability_findings(&head("BBB", "docs/spec/bbb.md"), true, &ignored),
        vec!["new capability BBB: docs/spec/bbb.md exists".to_string()]
    );
    let folder = |d: &Path| std::fs::create_dir_all(d.join("docs/spec/bbb.md")).unwrap();
    assert_eq!(
        new_capability_findings(&head("BBB", "docs/spec/bbb.md"), true, &folder),
        vec!["new capability BBB: docs/spec/bbb.md exists".to_string()]
    );
    // `docs/spec/A.md` beside `docs/spec/a.md`: exists on a file system that ignores case.
    let probe = tempfile::tempdir().unwrap();
    std::fs::write(probe.path().join("a"), "").unwrap();
    let insensitive = probe.path().join("A").exists();
    let beside = |d: &Path| write(d, "docs/spec/a.md", "---\nid: A\n---\n\n# A\n\n## Out of scope\n");
    let want = if insensitive {
        vec!["new capability BBB: docs/spec/A.md exists".to_string()]
    } else {
        Vec::new()
    };
    assert_eq!(new_capability_findings(&head("BBB", "docs/spec/A.md"), true, &beside), want);
    for path in ["docs/other/a.md", "docs/spec/README.md", "docs/spec/nfr/a.md", "docs/spec/a.txt"] {
        let message = if path == "docs/spec/README.md" {
            format!("new capability BBB: {path} exists")
        } else {
            format!("new capability BBB: {path} is not a capability file of docs/spec")
        };
        assert_eq!(new_capability_findings(&head("BBB", path), true, &nothing), vec![message], "{path}");
    }
    for path in [
        "docs/spec/x/../aaa2.md",
        "docs/spec/./b.md",
        "docs/spec//b.md",
        "docs/spec/../../outside.md",
        "/tmp/stapel-outside.md",
    ] {
        assert_eq!(
            new_capability_findings(&head("BBB", path), true, &nothing),
            vec![format!("new capability BBB: {path} is not a capability file of docs/spec")],
            "{path}"
        );
    }
    assert_eq!(
        new_capability_findings(&head("BBB", "docs/spec/bbb.md"), false, &nothing),
        vec!["new capability BBB: no map docs/spec/README.md".to_string()]
    );
}

/// The Delta findings (message only) of `description` over the tree of `delta_repo` after `setup`.
fn merged_findings(description: &str, setup: &dyn Fn(&Path)) -> (Vec<(usize, String)>, usize) {
    let (repo, text) = delta_repo(description);
    setup(repo.path());
    let (_, found) = delta_findings(repo.path());
    (found, line_of(&text, "### Spec delta", 0))
}

// AC-6: a tree finding that the merged tree has and the current tree has not.
#[test]
fn merged_tree_faults() {
    let nothing = |_: &Path| {};
    let delta = |block: &str| format!("### Spec delta\n\n{block}\n");

    // Four sentences, and a first sentence that starts with `The`: the tree has no such fault.
    let four = delta("#### ADDED AAA-2 — t\n\nThe tool does one. It does two. It does three. It does four.\nMark: read\n");
    let (found, _) = merged_findings(&four, &nothing);
    assert_eq!(found, vec![], "four sentences");

    let then = delta("#### ADDED AAA-2 — t\n\nThen it does more.\n");
    let (found, at) = merged_findings(&then, &nothing);
    assert_eq!(
        found,
        vec![(
            at,
            "merged tree: docs/spec/aaa.md:12: first sentence must start with When, If, While or The".to_string()
        )]
    );

    let empty = delta("#### ADDED AAA-2 — t\n");
    let (found, at) = merged_findings(&empty, &nothing);
    assert_eq!(found, vec![(at, "merged tree: docs/spec/aaa.md:12: requirement has no text".to_string())]);

    let mark = delta("#### MODIFIED AAA-1 — t\n\nWhen asked, it does more.\nMark: maybe\n");
    let (found, at) = merged_findings(&mark, &nothing);
    assert_eq!(found, vec![(at, "merged tree: docs/spec/aaa.md:10: bad mark".to_string())]);

    // A duplicate id of the current tree, moved one line down by a longer MODIFIED: not repeated.
    let twice = |d: &Path| {
        write(
            d,
            "docs/spec/aaa.md",
            "---\nid: AAA\n---\n\n# AAA title\n\n## AAA-1 — Does a thing\n\nWhen asked, the tool does a thing.\nMark: read\n\n## AAA-2 — Two\n\nThe tool does two.\n\n## AAA-2 — Two again\n\nThe tool does two.\n\n## Out of scope\n\nNothing.\n",
        );
    };
    let longer = delta("#### MODIFIED AAA-1 — Does a thing\n\nWhen asked, the tool does a thing.\nIt does it well.\nMark: read\n");
    let (found, _) = merged_findings(&longer, &twice);
    assert_eq!(found, vec![], "a finding of the current tree");

    // A tree file that is not UTF-8 is a finding of the current tree too: not repeated.
    let bytes = |d: &Path| std::fs::write(d.join("docs/spec/bbb.md"), [0xff, 0xfe, b'\n']).unwrap();
    let clean = delta("#### ADDED AAA-2 — t\n\nThe tool does one.\nMark: read\n");
    let (found, _) = merged_findings(&clean, &bytes);
    assert_eq!(found, vec![], "not UTF-8 file");
}

// AC-3: a MODIFIED or REMOVED id that is no requirement heading of the tree.
#[test]
fn touched_ids() {
    let description = "### Spec delta\n\n#### MODIFIED ZZZ-1 — t\n\nWhen asked, it does more.\n\n#### REMOVED ZZZ-2\n\n#### MODIFIED AAA-9 — t\n\nWhen asked, it does more.\n\n#### REMOVED AAA-8\n\n#### MODIFIED AAA — t\n\nWhen asked, it does more.\n\n#### MODIFIED BBB-1 — Fresh\n\nWhen asked, it does more.\n\n#### REMOVED AAA-1\n";
    let (repo, text) = delta_repo(description);
    let aaa = "---\nid: AAA\n---\n\n# AAA title\n\n## AAA-1 — Does a thing\n\nWhen asked, the tool does a thing.\nMark: read\n\n## Out of scope\n\nNothing.\n\n## Removed\n\n- AAA-9 — Old — removed in ABC-5\n- AAA-8 — Older — removed in ABC-6\n";
    write(repo.path(), "docs/spec/aaa.md", aaa);
    // An untracked tree file is read as the tree reads it.
    write(
        repo.path(),
        "docs/spec/bbb.md",
        "---\nid: BBB\n---\n\n# BBB title\n\n## BBB-1 — Fresh\n\nWhen asked, the tool does a thing.\nMark: read\n\n## Out of scope\n\nNothing.\n",
    );
    let (code, found) = delta_findings(repo.path());
    let want = vec![
        (line_of(&text, "#### MODIFIED ZZZ-1 — t", 0), "MODIFIED ZZZ-1: no such requirement".to_string()),
        (line_of(&text, "#### REMOVED ZZZ-2", 0), "REMOVED ZZZ-2: no such requirement".to_string()),
        (line_of(&text, "#### MODIFIED AAA-9 — t", 0), "MODIFIED AAA-9: removed in ABC-5".to_string()),
        (line_of(&text, "#### REMOVED AAA-8", 0), "REMOVED AAA-8: removed in ABC-6".to_string()),
        (line_of(&text, "#### MODIFIED AAA — t", 0), "bad delta block: #### MODIFIED AAA — t".to_string()),
    ];
    assert_eq!(code, 1, "{found:?}");
    assert_eq!(found, want, "{found:?}");
}

// AC-13: the stdout of `stapel lint` for a Delta with a fault of each kind of AC-2 to AC-5 and AC-15, and
// for a Delta whose merged tree has a fault (AC-6 holds only for a Delta with no other fault).
#[test]
fn findings_of_broken_deltas() {
    let stdout = |description: &str| {
        let (repo, _) = delta_repo(description);
        let aaa = "---\nid: AAA\n---\n\n# AAA title\n\n## AAA-1 — Does a thing\n\nWhen asked, the tool does a thing.\nMark: read\n\n## Out of scope\n\nNothing.\n\n## Removed\n\n- AAA-8 — Older — removed in ABC-5\n";
        write(repo.path(), "docs/spec/aaa.md", aaa);
        write(repo.path(), "docs/spec/README.md", "# Map\n");
        let out = stapel(repo.path()).args(["lint", "ABC-1"]).output().unwrap();
        assert_eq!(out.status.code(), Some(1));
        String::from_utf8(out.stdout).unwrap()
    };
    let faults = "### Spec delta\n\n#### x\n\n#### MODIFIED ZZZ-1 — t\n\nWhen asked, it does more.\n\n#### REMOVED AAA-8\n\n#### ADDED AAA-1 — Again\n\nText.\n\n#### ADDED ZZZ-2 — Lost\n\nText.\n\n#### New capability AAA — docs/spec/b.md — B\n\n#### REMOVED AAA-1\n\n#### REMOVED AAA-1\n\n### Spec Delta\n\n#### ADDED AAA-3 — t\n\nText.\n";
    let merged = "### Spec delta\n\n#### ADDED AAA-2 — t\n\nThen it does more.\n";
    let text = format!("{}---\n{}", stdout(faults), stdout(merged));
    let golden = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/spec_delta.txt"),
    )
    .unwrap();
    assert_eq!(text, golden);
}

/// A repository with the Description section configured, the ticket `ABC-1` (nothing confirmed) whose
/// Description is `description`, and a tree of the capabilities `AAA` (`AAA-1`) and `BBB` (`BBB-1`) with a map.
fn page_repo(description: &str) -> tempfile::TempDir {
    let repo = common::git_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
    stapel(dir).args(["init", "--prefix", "ABC"]).assert().success();
    common::keep_level_all(dir);
    let ignore = dir.join(".gitignore");
    let mut lines = std::fs::read_to_string(&ignore).unwrap_or_default();
    if !lines.contains("/.stapel/tickets/*/page.md") {
        lines.push_str("\n/.stapel/tickets/*/page.md\n");
        std::fs::write(&ignore, lines).unwrap();
    }
    stapel(dir).args(["new", "First"]).assert().success();
    common::set_section(dir, "ABC-1", "Description", description);
    common::set_section(dir, "ABC-1", "Spec", "The spec.");
    common::set_section(dir, "ABC-1", "Design", "The design.");
    common::set_section(dir, "ABC-1", "Proof", "The proof.");
    write(
        dir,
        "docs/spec/aaa.md",
        "---\nid: AAA\n---\n\n# AAA title\n\n## AAA-1 — Does a thing\n\nWhen asked, the tool does a thing.\nMark: read\n\n## Out of scope\n\nNothing.\n",
    );
    write(
        dir,
        "docs/spec/bbb.md",
        "---\nid: BBB\n---\n\n# BBB title\n\n## BBB-1 — Old one\n\nWhen asked, the tool does old.\nMark: read\n\n## Out of scope\n\nNothing.\n",
    );
    write(dir, "docs/spec/README.md", "# Map\n");
    repo
}

/// The text of `.stapel/tickets/ABC-1/page.md` after `stapel page ABC-1`.
fn page_of(dir: &Path) -> String {
    stapel(dir).args(["page", "ABC-1"]).assert().success();
    std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/page.md")).unwrap()
}

/// The part `## Spec delta` of a page: from its heading to the line before the next `## ` heading.
fn delta_part(page: &str) -> String {
    let at = page.find("## Spec delta\n").unwrap_or_else(|| panic!("no Spec delta part: {page}"));
    let rest = &page[at..];
    let end = rest[3..].find("\n## ").map_or(rest.len(), |i| i + 3);
    rest[..end].to_string()
}

// AC-7: the page shows the Delta as its first part, and the Frame and Decisions parts hold no Delta line.
#[test]
fn page_shows_the_delta() {
    let description = "Source: the chat.\n\n### Frame\n\nFrame line one.\n\n### Spec delta\n\n#### New capability CCC — docs/spec/ccc.md — Third\n\nNothing else.\n\n#### ADDED CCC-1 — Third thing\n\nWhen asked, the tool does a third thing.\nMark: read\n\n#### ADDED AAA-2 — Second thing\n\nWhen asked, the tool does a second thing.\nMark: read\n\n#### MODIFIED AAA-1 — Does a thing\n\nWhen asked, the tool does a changed thing.\nMark: read\n\n#### REMOVED BBB-1\n\n### Decisions\n\n- 2026-12-22: Decision (the person): keep it.";
    let repo = page_repo(description);
    let page = page_of(repo.path());
    let golden = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/page_delta.md")).unwrap();
    assert_eq!(page, golden);

    // A longer fence for a backtick run in a Delta text.
    let ticks = "### Spec delta\n\n#### ADDED AAA-2 — Second thing\n\nWhen asked, the tool writes ```` once.\nMark: read\n";
    let repo = page_repo(ticks);
    let page = page_of(repo.path());
    assert_eq!(
        delta_part(&page),
        "## Spec delta\n`````diff\n  docs/spec/aaa.md\n+ ## AAA-2 — Second thing\n+ \n+ When asked, the tool writes ```` once.\n+ Mark: read\n`````\n"
    );

    // A MODIFIED that changes only the title.
    let title = "### Spec delta\n\n#### MODIFIED AAA-1 — New title\n\nWhen asked, the tool does a thing.\nMark: read\n";
    let repo = page_repo(title);
    let page = page_of(repo.path());
    assert_eq!(
        delta_part(&page),
        "## Spec delta\n```diff\n  docs/spec/aaa.md\n- ## AAA-1 — Does a thing\n+ ## AAA-1 — New title\n  \n  When asked, the tool does a thing.\n  Mark: read\n```\n"
    );

    // A Delta after Decisions: the Decisions part holds no Delta line.
    let after = "### Decisions\n\n- 2026-12-22: Decision (the person): keep it.\n\n### Spec delta\n\n#### REMOVED BBB-1\n";
    let repo = page_repo(after);
    let page = page_of(repo.path());
    assert!(page.contains("\n## Decisions\n```diff\n - 2026-12-22: Decision (the person): keep it.\n```\n"), "{page}");
    assert!(!page.contains("REMOVED BBB-1\n```"), "{page}");
    assert_eq!(page.matches("REMOVED").count(), 0, "{page}");
    assert!(delta_part(&page).contains("+ - BBB-1 — Old one — removed in ABC-1\n"), "{page}");

    // A Delta with a finding: the one line.
    let broken = "### Spec delta\n\n#### MODIFIED ZZZ-1 — t\n\nWhen asked, it does more.\n";
    let repo = page_repo(broken);
    let page = page_of(repo.path());
    assert_eq!(
        delta_part(&page),
        "## Spec delta\n```diff\n  the spec delta has findings; run stapel lint ABC-1\n```\n"
    );
    assert!(!page.contains("ZZZ-1"), "{page}");
}

/// `page_repo` with the other sections written, so that `stapel ok ABC-1` confirms them and `stapel next`
/// reaches the confirmation rules; `aaa.md` holds a second requirement `AAA-3` that no Delta touches.
fn ok_repo(delta: &str) -> tempfile::TempDir {
    let description = format!("### Frame\n\nThe problem.\n\n{delta}");
    let repo = page_repo(&description);
    let dir = repo.path();
    set_plan(dir);
    write(
        dir,
        "docs/spec/aaa.md",
        "---\nid: AAA\n---\n\n# AAA title\n\n## AAA-1 — Does a thing\n\nWhen asked, the tool does a thing.\nMark: read\n\n## AAA-3 — Other thing\n\nWhen asked, the tool does another thing.\nMark: read\n\n## Out of scope\n\nNothing.\n",
    );
    repo
}

fn set_plan(dir: &Path) {
    common::set_section(dir, "ABC-1", "Plan", "Route: full, auto.\n\n1. One (AC-1).");
    common::set_section(
        dir,
        "ABC-1",
        "Spec",
        "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |",
    );
    std::fs::write(
        dir.join(".stapel/tickets/ABC-1/findings.jsonl"),
        "{\"v\":1,\"stage\":\"spec-review\"}\n",
    )
    .unwrap();
}

/// The `spec_base` of the latest confirmation of the Description, `None` when it has none.
fn spec_base(dir: &Path) -> Option<serde_json::Value> {
    let state = common::state_json(dir, "ABC-1");
    let last = state["confirmations"]
        .as_array()
        .unwrap()
        .iter()
        .rfind(|c| c["section"] == "description")?
        .clone();
    Some(last.get("spec_base").cloned().unwrap_or(serde_json::Value::Null))
}

/// The hash of the requirement `id` in the file `rel` of the working tree.
fn hash_of(dir: &Path, rel: &str, id: &str) -> String {
    let text = std::fs::read_to_string(dir.join(rel)).unwrap();
    let req = stapel_core::spec_delta::requirement_text(&text, id).unwrap();
    stapel_core::spec_delta::requirement_hash(&req)
}

const DELTA_BASE: &str = "### Spec delta\n\n#### MODIFIED AAA-1 — Does a thing\n\nWhen asked, the tool does a changed thing.\nMark: read\n\n#### REMOVED BBB-1\n";

// AC-8: the confirmation of the Description records the hash of each touched requirement.
#[test]
fn ok_records_the_base() {
    let repo = ok_repo(DELTA_BASE);
    let dir = repo.path();
    stapel(dir).args(["ok", "ABC-1", "description"]).assert().success();
    let want = serde_json::json!({
        "AAA-1": hash_of(dir, "docs/spec/aaa.md", "AAA-1"),
        "BBB-1": hash_of(dir, "docs/spec/bbb.md", "BBB-1"),
    });
    assert_eq!(spec_base(dir), Some(want));

    // ADDED only: an empty object, written by the ok of the whole ticket too.
    let added = "### Spec delta\n\n#### ADDED AAA-2 — Second thing\n\nWhen asked, the tool does a second thing.\nMark: read\n";
    let repo = ok_repo(added);
    let dir = repo.path();
    stapel(dir).args(["ok", "ABC-1"]).assert().success();
    assert_eq!(spec_base(dir), Some(serde_json::json!({})));
}

// AC-9: a touched requirement that reads differently makes the Description wait again.
#[test]
fn changed_base_waits() {
    let repo = ok_repo(DELTA_BASE);
    let dir = repo.path();
    let aaa = "docs/spec/aaa.md";
    stapel(dir).args(["ok", "ABC-1"]).assert().success();
    let next = |dir: &Path| -> String {
        let out = stapel(dir).arg("next").output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let fact = |id: &str| format!("blocked: description: requirement {id} changed since confirmed");
    assert!(!next(dir).contains("changed since confirmed"), "{}", next(dir));

    // Another requirement of the same file: no wait.
    let file = std::fs::read_to_string(dir.join(aaa)).unwrap();
    write(dir, aaa, &file.replace("does another thing", "does yet another thing"));
    assert!(!next(dir).contains("changed since confirmed"), "{}", next(dir));

    // A MODIFIED requirement edited: write-page, then confirm, then the ok records the new hash.
    write(dir, aaa, &file.replace("When asked, the tool does a thing.", "When asked, the tool does a new thing."));
    let text = next(dir);
    assert!(text.lines().any(|l| l == fact("AAA-1")), "{text}");
    assert_eq!(text.lines().last().unwrap(), "next: write-page — stapel page ABC-1");
    stapel(dir).args(["page", "ABC-1"]).assert().success();
    let text = next(dir);
    assert!(text.lines().any(|l| l == fact("AAA-1")), "{text}");
    assert_eq!(text.lines().last().unwrap(), "next: confirm — stapel ok ABC-1");
    stapel(dir).args(["ok", "ABC-1"]).assert().success();
    assert_eq!(
        spec_base(dir).unwrap()["AAA-1"],
        serde_json::Value::String(hash_of(dir, aaa, "AAA-1"))
    );
    assert!(!next(dir).contains("changed since confirmed"), "{}", next(dir));

    // A REMOVED requirement deleted by hand.
    write(dir, "docs/spec/bbb.md", "---\nid: BBB\n---\n\n# BBB title\n\n## Out of scope\n\nNothing.\n");
    // The Delta has a finding now: write-section of the Description, before and after the page.
    let broken = "blocked: description: the spec delta has findings; run stapel lint ABC-1";
    let write_section = "next: write-section Description — .stapel/tickets/ABC-1/ticket.md";
    let text = next(dir);
    assert!(text.lines().any(|l| l == broken), "{text}");
    assert_eq!(text.lines().last().unwrap(), write_section, "{text}");
    stapel(dir).args(["page", "ABC-1"]).assert().success();
    let text = next(dir);
    assert!(text.lines().any(|l| l == broken), "{text}");
    assert_eq!(text.lines().last().unwrap(), write_section, "{text}");
}

// AC-16: a Delta with a finding is refused by `stapel ok`, and nothing is recorded.
#[test]
fn ok_refuses_a_broken_delta() {
    let broken = "### Spec delta\n\n#### MODIFIED ZZZ-1 — t\n\nWhen asked, it does more.\n";
    let repo = ok_repo(broken);
    let dir = repo.path();
    let before = common::read(dir, ".stapel/tickets/ABC-1/state.json");
    let forms: [&[&str]; 3] = [&["ok", "ABC-1", "description"], &["ok", "description"], &["ok", "ABC-1"]];
    for args in forms {
        let out = stapel(dir).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains("stapel: the spec delta of ABC-1 has findings; run stapel lint ABC-1"),
            "{args:?}: {err}"
        );
        assert_eq!(common::read(dir, ".stapel/tickets/ABC-1/state.json"), before, "{args:?}");
    }

    // `stapel next` names write-section of the Description, before and after the page, never confirm.
    let next = |dir: &Path| -> String {
        let out = stapel(dir).args(["next", "ABC-1"]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let fact = "blocked: description: the spec delta has findings; run stapel lint ABC-1";
    for stage in ["before the page", "after the page"] {
        if stage == "after the page" {
            stapel(dir).args(["page", "ABC-1"]).assert().success();
        }
        let text = next(dir);
        assert!(text.lines().any(|l| l == fact), "{stage}: {text}");
        assert_eq!(
            text.lines().last().unwrap(),
            "next: write-section Description — .stapel/tickets/ABC-1/ticket.md",
            "{stage}: {text}"
        );
        assert!(!text.contains("next: confirm"), "{stage}: {text}");
    }
}

// AC-1: with no Delta in the Description (none at all, a `#### ADDED` heading outside `### Spec delta`, a
// Delta under Spec), with and without `[spec]`, lint, page, ok, next and close have no part of the Delta.
#[test]
fn no_delta_as_before() {
    let outside = "#### ADDED AAA-2 — Outside\n\nWhen asked, it does more.\nMark: read\n\n#### REMOVED AAA-1\n";
    let under_spec = "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |\n\n### Spec delta\n\n#### REMOVED AAA-1\n";
    for spec in [true, false] {
        for variant in ["none", "outside", "under spec"] {
            let case = format!("spec {spec}, {variant}");
            let repo = ok_repo(if variant == "outside" { outside } else { "No change of the spec.\n" });
            let dir = repo.path();
            if variant == "under spec" {
                common::set_section(dir, "ABC-1", "Spec", under_spec);
            }
            if !spec {
                let path = dir.join(".stapel/stapel.toml");
                let text = std::fs::read_to_string(&path).unwrap();
                std::fs::write(&path, common::replace_spec_table(&text, None)).unwrap();
            }
            let tree_before = std::fs::read_to_string(dir.join("docs/spec/aaa.md")).unwrap();

            let out = stapel(dir).args(["lint", "ABC-1"]).output().unwrap();
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            assert!(!text.contains("delta"), "{case}: {text}");
            assert!(!text.contains("removed in"), "{case}: {text}");
            assert!(!String::from_utf8_lossy(&out.stderr).contains("delta"), "{case}");

            let page = page_of(dir);
            assert!(!page.contains("## Spec delta"), "{case}: {page}");

            stapel(dir).args(["ok", "ABC-1", "description"]).assert().success();
            assert_eq!(spec_base(dir), Some(serde_json::Value::Null), "{case}");
            let out = stapel(dir).args(["next", "ABC-1"]).output().unwrap();
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            assert!(!text.contains("changed since confirmed"), "{case}: {text}");
            assert!(!text.contains("delta"), "{case}: {text}");

            common::confirm_sections(dir, "ABC-1");
            let out = stapel(dir).args(["close", "ABC-1", "--reason", "done"]).output().unwrap();
            assert!(out.status.success(), "{case}: {}", String::from_utf8_lossy(&out.stderr));
            assert_eq!(std::fs::read_to_string(dir.join("docs/spec/aaa.md")).unwrap(), tree_before, "{case}");
            assert!(!dir.join(".stapel/spec-hashes.jsonl").exists(), "{case}");
        }
    }
}

// AC-19: the ADDED ids of the Delta are Known ids and its REMOVED ids are Removed ids with the key of
// the open ticket, in a Req cell and in a mark; a Delta with a form finding still counts its ids.
#[test]
fn delta_ids_in_links() {
    const DATA: &str = "files = [\"**/*.rs\"]\ncomment = \"//\"\nbetween = [\"//\", \"#[\"]\nattributes = [\"#[test]\"]\ndefinitions = [\"fn \"]\n";
    let blocks = "### Spec delta\n\n#### ADDED AAA-2 — Does more\n\nWhen asked, it does more.\n\n#### REMOVED AAA-1\n\n";
    for form_fault in [false, true] {
        let description = if form_fault {
            format!("{blocks}#### bogus heading\n\n")
        } else {
            blocks.to_string()
        };
        let (repo, _) = delta_repo(&description);
        let dir = repo.path();
        let ticket = format!(
            "# ABC-1\n\n## Description\n\n{description}\n## Spec\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-1 | added | `x::a` | AAA-2 |\n| AC-2 | removed | `x::b` | AAA-1 |\n| AC-3 | unknown | `x::c` | AAA-3 |\n"
        );
        write(dir, TICKET, &ticket);
        write(dir, ".stapel/config/test-marks/cargo.toml", DATA);
        let mark = |id: &str| format!("// {}: {id}\n#[test]\nfn t_{}() {{}}\n", "Req", id.replace('-', "_"));
        write(
            dir,
            "crates/x/tests/x.rs",
            &format!("{}{}{}", mark("AAA-2"), mark("AAA-1"), mark("AAA-3")),
        );
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "links"]);
        let out = stapel(dir).args(["lint", "ABC-1"]).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let links: Vec<&str> = text
            .lines()
            .filter(|l| l.contains("requirement A") && !l.contains("delta"))
            .collect();
        let row = |n: usize| {
            ticket
                .lines()
                .position(|l| l.starts_with(&format!("| AC-{n} |")))
                .unwrap()
                + 1
        };
        let want = vec![
            format!("spec: {TICKET}:{}: AC-2: requirement AAA-1 removed in ABC-1", row(2)),
            format!("spec: {TICKET}:{}: AC-3: unknown requirement AAA-3", row(3)),
            "spec: crates/x/tests/x.rs:4: mark names requirement AAA-1 removed in ABC-1".to_string(),
            "spec: crates/x/tests/x.rs:7: mark names unknown requirement AAA-3".to_string(),
        ];
        assert_eq!(links, want, "form_fault {form_fault}: {text}");
        assert_eq!(out.status.code(), Some(1), "{text}");
    }
}

// AC-10 (STP-73): a heading of the Delta in an HTML comment writes no finding and links nothing; a live
// ADDED id named by a Req cell after an escaped bar, beside a None line, writes none either.
#[test]
fn commented_delta() {
    let none_line = "- 2026-12-21: Decision (the person): AC-3 covers no requirement: it checks only a message.";
    let description = format!(
        "### Spec delta\n\n#### ADDED AAA-2 — Does more\n\nWhen asked, it does more.\n\n<!--\n#### REMOVED AAA-1\n-->\n\n{none_line}\n"
    );
    let (repo, _) = delta_repo(&description);
    let dir = repo.path();
    let ticket = format!(
        "# ABC-1\n\n## Description\n\n{description}\n## Spec\n\n| № | Criterion | Test | Req |\n|---|---|---|---|\n| AC-1 | removed in a comment | `x::a` | AAA-1 |\n| AC-2 | a \\| b | `x::b` | AAA-2 |\n| AC-3 | none | `x::c` | none |\n"
    );
    write(dir, TICKET, &ticket);
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ticket"]);
    let out = stapel(dir).args(["lint", "ABC-1"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let spec: Vec<&str> = text.lines().filter(|l| l.starts_with("spec:") && !l.starts_with("spec: docs/spec:")).collect();
    assert!(spec.is_empty(), "{text}");
    assert_eq!(out.status.code(), Some(0), "{text}");
}

// AC-11 (STP-87): the line that the page shows for a REMOVED requirement is the line that the close writes
// into `## Removed`, also when the tree heading ends with a run of `#` or with blanks.
#[test]
fn page_of_a_removed_title() {
    let mut failed = Vec::new();
    for (name, heading) in [
        ("a closing run of #", "## BBB-1 — Gone ##"),
        ("trailing blanks", "## BBB-1 — Gone   "),
        ("a run of # and blanks", "##  BBB-1 — Gone ##  "),
    ] {
        let description = "### Spec delta\n\n#### REMOVED BBB-1\n";
        let repo = page_repo(description);
        let dir = repo.path();
        write(
            dir,
            "docs/spec/bbb.md",
            &format!("---\nid: BBB\n---\n\n# BBB title\n\n{heading}\n\nWhen asked, the tool does old.\nMark: read\n\n## Out of scope\n\nNothing.\n"),
        );
        // What the merge really gives.
        let files = stapel_core::spec_delta::working_files(dir, "docs/spec").unwrap();
        let delta = stapel_core::spec_delta::read(description);
        let merged = stapel_core::spec_delta::merge(&delta, &files, "docs/spec", "ABC-1");
        let text = merged
            .iter()
            .find(|(p, _)| p == "docs/spec/bbb.md")
            .map(|(_, t)| t.clone())
            .unwrap_or_default();
        let written = text
            .lines()
            .find(|l| l.starts_with("- BBB-1"))
            .unwrap_or("")
            .to_string();
        if written != "- BBB-1 — Gone — removed in ABC-1" {
            failed.push(format!("{name}: the merge gives {written:?}"));
        }
        let page = delta_part(&page_of(dir));
        let shown = format!("\n+ {written}\n");
        if written.is_empty() || !page.contains(&shown) {
            failed.push(format!("{name}: the page does not show the written line {written:?}:\n{page}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
