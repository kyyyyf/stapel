//! STP-72: the spec delta `### Spec delta` of an open ticket: its form and its place, read by `stapel lint`.

mod common;

use common::{git_config, git_in, stapel, stapel_repo};
use std::path::Path;

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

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

    let (repo, text) = delta_repo(&format!("### Spec delta\n\n{block}"));
    let toml = repo.path().join(".stapel/stapel.toml");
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
