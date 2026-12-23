//! STP-72: `stapel close` merges the spec delta of the ticket into the tree and writes the hashes.

mod common;

use common::{git_config, stapel};
use std::path::Path;

const HASHES: &str = ".stapel/spec-hashes.jsonl";

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const FILES: [&str; 5] = [
    "docs/spec/README.md",
    "docs/spec/aaa.md",
    "docs/spec/bbb.md",
    "docs/spec/ccc.md",
    "docs/spec/ddd.md",
];

/// A repository whose tree has the capabilities `AAA` (`AAA-1`, `AAA-2`), `BBB` (`BBB-1`, `BBB-2`, a Removed
/// line) and `DDD` (`DDD-1`, a Removed line) with a map, and the open ticket `ABC-1` whose Description holds
/// `delta`.
fn close_repo(delta: &str) -> tempfile::TempDir {
    let repo = common::git_repo();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user.invalid");
    stapel(dir).args(["init", "--prefix", "ABC"]).assert().success();
    common::keep_level_all(dir);
    stapel(dir).args(["new", "First"]).assert().success();
    common::set_section(dir, "ABC-1", "Description", &format!("### Frame\n\nThe problem.\n\n{delta}"));
    common::set_section(dir, "ABC-1", "Spec", "The spec.");
    common::set_section(dir, "ABC-1", "Design", "The design.");
    common::set_section(dir, "ABC-1", "Proof", "The proof.");
    write(
        dir,
        "docs/spec/README.md",
        "# Map\n\n## Capabilities\n\n- `aaa.md` — AAA title\n- `bbb.md` — BBB title\n- `ddd.md` — DDD title\n",
    );
    write(
        dir,
        "docs/spec/aaa.md",
        "---\nid: AAA\n---\n\n# AAA title\n\n## AAA-1 — First\n\nWhen asked, the tool does one.\nMark: read\n\n## AAA-2 — Second\n\nWhen asked, the tool does two.\nMark: read\n\n## Out of scope\n\nNothing.\n",
    );
    write(
        dir,
        "docs/spec/bbb.md",
        "---\nid: BBB\n---\n\n# BBB title\n\n## BBB-1 — Old one\n\nWhen asked, the tool does old.\nMark: read\n\n## BBB-2 — Kept\n\nWhen asked, the tool keeps.\nMark: read\n\n## Out of scope\n\nNothing.\n\n## Removed\n\n- BBB-9 — Older — removed in ABC-5\n",
    );
    write(
        dir,
        "docs/spec/ddd.md",
        "---\nid: DDD\n---\n\n# DDD title\n\n## DDD-1 — One\n\nWhen asked, the tool does d one.\nMark: read\n\n## Out of scope\n\nNothing.\n\n## Removed\n\n- DDD-3 — Gone — removed in ABC-5\n",
    );
    repo
}

const ALL: &str = "### Spec delta\n\n#### New capability CCC — docs/spec/ccc.md — Third\n\nNothing else.\n\n#### ADDED CCC-1 — Third thing\n\nWhen asked, the tool does a third thing.\nMark: read\n\n#### ADDED AAA-3 — Third A\n\nWhen asked, the tool does three.\nMark: read\n\n#### ADDED AAA-4 — Fourth A\n\nWhen asked, the tool does four.\nMark: read\n\n#### MODIFIED AAA-1 — First\n\nWhen asked, the tool does one better.\nMark: read\n\n```\n# x\n```\n\n#### REMOVED AAA-2\n\n#### REMOVED BBB-1\n\n#### ADDED DDD-2 — Two\n\nWhen asked, the tool does d two.\nMark: read\n";

fn close(dir: &Path) -> std::process::Output {
    stapel(dir).args(["close", "ABC-1", "--reason", "done"]).output().unwrap()
}

fn close_ok(dir: &Path) {
    let out = close(dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

fn tree_text(dir: &Path) -> String {
    FILES
        .iter()
        .filter_map(|f| Some(format!("=== {f} ===\n{}", std::fs::read_to_string(dir.join(f)).ok()?)))
        .collect()
}

/// The hash of the requirement `id` in the file `rel` of the tree, as the Hashes file holds it.
fn hash_of(dir: &Path, rel: &str, id: &str) -> String {
    let text = std::fs::read_to_string(dir.join(rel)).unwrap();
    let req = stapel_core::spec_delta::requirement_text(&text, id).unwrap();
    stapel_core::spec_delta::requirement_hash(&req)
}

fn line(id: &str, hash: &str, ticket: &str) -> String {
    format!("{{\"id\":\"{id}\",\"hash\":\"{hash}\",\"ticket\":\"{ticket}\"}}\n")
}

// AC-10: the files of the tree after the close are the Merged tree.
#[test]
fn close_merges_the_delta() {
    let repo = close_repo(ALL);
    let dir = repo.path();
    close_ok(dir);
    let golden = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/close_delta.txt")).unwrap();
    assert_eq!(tree_text(dir), golden);

    // A ticket with no Delta leaves the tree and the Hashes file as they were.
    let repo = close_repo("Nothing to change.");
    let dir = repo.path();
    let before = tree_text(dir);
    close_ok(dir);
    assert_eq!(tree_text(dir), before);
    assert!(!dir.join(HASHES).exists());
}

const NEW_CAP: &str = "### Spec delta\n\n#### New capability CCC — docs/spec/sub/c.md — Third\n\nNothing else.\n\n#### ADDED CCC-1 — Third thing\n\nWhen asked, the tool does a third thing.\nMark: read\n";

/// A repository with the delta `NEW_CAP` whose tree has only the map `map`.
fn capability_repo(map: &str) -> tempfile::TempDir {
    let repo = close_repo(NEW_CAP);
    let dir = repo.path();
    for f in ["aaa.md", "bbb.md", "ddd.md"] {
        std::fs::remove_file(dir.join("docs/spec").join(f)).unwrap();
    }
    write(dir, "docs/spec/README.md", map);
    repo
}

fn capability_text(dir: &Path) -> String {
    ["docs/spec/README.md", "docs/spec/sub/c.md"]
        .iter()
        .filter_map(|f| Some(format!("=== {f} ===\n{}", std::fs::read_to_string(dir.join(f)).ok()?)))
        .collect()
}

// AC-17: the file of a New capability is made, its map line is added, a file at the path refuses the close.
#[test]
fn close_adds_a_capability() {
    let golden = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/close_capability.txt")).unwrap();

    // `None yet.` is replaced, the folder is made.
    let repo = capability_repo("# Map\n\n## Capabilities\n\nNone yet.\n");
    close_ok(repo.path());
    assert_eq!(capability_text(repo.path()), golden);

    // A map with lines: the line ends the section.
    let repo = capability_repo("# Map\n\n## Capabilities\n\n- `a.md` — A\n\n## Notes\n\nText.\n");
    write(repo.path(), "docs/spec/a.md", "---\nid: AAA\n---\n\n# A\n\n## Out of scope\n\nNothing.\n");
    close_ok(repo.path());
    let map = std::fs::read_to_string(repo.path().join("docs/spec/README.md")).unwrap();
    assert_eq!(map, "# Map\n\n## Capabilities\n\n- `a.md` — A\n- `sub/c.md` — Third\n\n## Notes\n\nText.\n");

    // A map with no `## Capabilities`: the section is made at the end.
    let repo = capability_repo("# Map\n");
    close_ok(repo.path());
    let map = std::fs::read_to_string(repo.path().join("docs/spec/README.md")).unwrap();
    assert_eq!(map, "# Map\n\n## Capabilities\n\n- `sub/c.md` — Third\n");

    // A file at the path: the close is refused and nothing is written.
    let repo = capability_repo("# Map\n\n## Capabilities\n\nNone yet.\n");
    let dir = repo.path();
    write(dir, "docs/spec/sub/c.md", "mine\n");
    let out = close(dir);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("stapel: close: docs/spec/sub/c.md exists"), "{err}");
    assert_eq!(std::fs::read_to_string(dir.join("docs/spec/sub/c.md")).unwrap(), "mine\n");
    assert_eq!(std::fs::read_to_string(dir.join("docs/spec/README.md")).unwrap(), "# Map\n\n## Capabilities\n\nNone yet.\n");
    assert!(!dir.join(HASHES).exists());
}

// AC-11: one hash line for each ADDED and MODIFIED id, none for a REMOVED id, the other lines kept, sorted.
#[test]
fn close_writes_the_hashes() {
    let repo = close_repo(ALL);
    let dir = repo.path();
    let zzz = "{\"hash\":\"sha256:aa\",\"id\":\"ZZZ-1\",\"ticket\":\"XYZ-3\"}\n";
    let bbb = "{\"id\":\"BBB-2\",\"hash\":\"sha256:bb\",\"ticket\":\"XYZ-4\"}\n";
    let old = |id: &str| line(id, "sha256:old", "XYZ-1");
    write(dir, HASHES, &format!("{zzz}{}{}{bbb}{}", old("AAA-2"), old("AAA-1"), old("BBB-1")));
    close_ok(dir);
    let hash = |rel: &str, id: &str| hash_of(dir, rel, id);
    let want = [
        line("AAA-1", &hash("docs/spec/aaa.md", "AAA-1"), "ABC-1"),
        line("AAA-3", &hash("docs/spec/aaa.md", "AAA-3"), "ABC-1"),
        line("AAA-4", &hash("docs/spec/aaa.md", "AAA-4"), "ABC-1"),
        bbb.to_string(),
        line("CCC-1", &hash("docs/spec/ccc.md", "CCC-1"), "ABC-1"),
        line("DDD-2", &hash("docs/spec/ddd.md", "DDD-2"), "ABC-1"),
        zzz.to_string(),
    ]
    .concat();
    assert_eq!(std::fs::read_to_string(dir.join(HASHES)).unwrap(), want);

    // No file and a Delta of REMOVED only: no file is made.
    let repo = close_repo("### Spec delta\n\n#### REMOVED AAA-2\n");
    let dir = repo.path();
    close_ok(dir);
    assert!(!dir.join(HASHES).exists());

    // No file and an ADDED: the file is made.
    let added = "### Spec delta\n\n#### ADDED AAA-3 — Third A\n\nWhen asked, the tool does three.\nMark: read\n";
    let repo = close_repo(added);
    let dir = repo.path();
    close_ok(dir);
    let want = line("AAA-3", &hash_of(dir, "docs/spec/aaa.md", "AAA-3"), "ABC-1");
    assert_eq!(std::fs::read_to_string(dir.join(HASHES)).unwrap(), want);

    // Sorted by the bytes of the id: `AAA-10` before `AAA-2`.
    let ten = "### Spec delta\n\n#### ADDED AAA-10 — Tenth\n\nWhen asked, the tool does ten.\nMark: read\n";
    let repo = close_repo(ten);
    let dir = repo.path();
    let two = line("AAA-2", "sha256:old", "XYZ-1");
    write(dir, HASHES, &two);
    close_ok(dir);
    let want = format!("{}{two}", line("AAA-10", &hash_of(dir, "docs/spec/aaa.md", "AAA-10"), "ABC-1"));
    assert_eq!(std::fs::read_to_string(dir.join(HASHES)).unwrap(), want);
}

const REFUSED: &str = "### Spec delta\n\n#### MODIFIED AAA-1 — First\n\nWhen asked, the tool does one better.\nMark: read\n\n#### REMOVED BBB-1\n\n#### ADDED AAA-3 — Third A\n\nWhen asked, the tool does three.\nMark: read\n";

/// `close_repo` whose Description is confirmed with the Base record, so that the close reaches the Delta.
fn confirmed_repo(delta: &str) -> tempfile::TempDir {
    let repo = close_repo(delta);
    let dir = repo.path();
    let ignore = dir.join(".gitignore");
    let mut lines = std::fs::read_to_string(&ignore).unwrap_or_default();
    lines.push_str("\n/.stapel/tickets/*/page.md\n");
    std::fs::write(&ignore, lines).unwrap();
    common::set_section(dir, "ABC-1", "Plan", "Route: full, auto.\n\n1. One (AC-1).");
    common::set_section(
        dir,
        "ABC-1",
        "Spec",
        "| № | Criterion | Req | Test |\n|---|---|---|---|\n| AC-1 | WHEN a thing happens THE command does it. | AAA-2 | `next::t_one` |",
    );
    std::fs::write(dir.join(".stapel/tickets/ABC-1/findings.jsonl"), "{\"v\":1,\"stage\":\"spec-review\"}\n").unwrap();
    stapel(dir).args(["page", "ABC-1"]).assert().success();
    stapel(dir).args(["ok", "ABC-1"]).assert().success();
    repo
}

/// Everything the close may write: the tree, the Hashes file and `state.json`.
fn written(dir: &Path) -> (String, Option<String>, String) {
    (
        tree_text(dir),
        std::fs::read_to_string(dir.join(HASHES)).ok(),
        std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/state.json")).unwrap(),
    )
}

/// The close of `dir` exits 1 with the line `want` as its error and writes nothing.
fn refused(dir: &Path, want: &str) {
    let before = written(dir);
    let out = close(dir);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert_eq!(err.trim_end(), want);
    assert_eq!(written(dir), before);
}

// AC-12: a Delta finding, a changed or unrecorded touched requirement and a bad hash line refuse the close.
#[test]
fn close_refusals() {
    // The clean case closes.
    let repo = confirmed_repo(REFUSED);
    close_ok(repo.path());

    // A Delta finding: the first one is named.
    let repo = confirmed_repo(REFUSED);
    let dir = repo.path();
    write(dir, "docs/spec/aaa.md", "---\nid: AAA\n---\n\n# AAA title\n\n## AAA-2 — Second\n\nWhen asked, the tool does two.\nMark: read\n\n## Out of scope\n\nNothing.\n");
    refused(dir, "stapel: close needs a clean spec delta: MODIFIED AAA-1: no such requirement; run stapel lint ABC-1");

    // A Delta in a project without `[spec]`: its finding of AC-15 is named.
    let repo = confirmed_repo(REFUSED);
    let dir = repo.path();
    let config = std::fs::read_to_string(dir.join(".stapel/stapel.toml")).unwrap();
    write(dir, ".stapel/stapel.toml", &common::replace_spec_table(&config, None));
    refused(
        dir,
        "stapel: close needs a clean spec delta: spec delta needs [spec] in .stapel/stapel.toml; run stapel lint ABC-1",
    );

    // A Base record that differs from the tree.
    let repo = confirmed_repo(REFUSED);
    let dir = repo.path();
    let aaa = std::fs::read_to_string(dir.join("docs/spec/aaa.md")).unwrap();
    write(dir, "docs/spec/aaa.md", &aaa.replace("does one.", "does one thing."));
    refused(dir, "stapel: close: requirement AAA-1 changed since the spec delta was confirmed; run stapel page ABC-1 and stapel ok ABC-1");

    // A touched id that the Base record lacks.
    let repo = confirmed_repo(REFUSED);
    let dir = repo.path();
    let path = dir.join(".stapel/tickets/ABC-1/state.json");
    let mut state: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    for c in state["confirmations"].as_array_mut().unwrap() {
        if let Some(base) = c.get_mut("spec_base").and_then(|b| b.as_object_mut()) {
            base.remove("BBB-1");
        }
    }
    std::fs::write(&path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
    refused(dir, "stapel: close: requirement BBB-1 changed since the spec delta was confirmed; run stapel page ABC-1 and stapel ok ABC-1");

    // A line of the Hashes file that is no hash line.
    let good = line("ZZZ-1", "sha256:aa", "XYZ-3");
    let bad = [
        format!("{good}{{\"id\":1}}\n"),
        format!("{good}not json\n"),
        format!("{good}\n"),
        format!("{good}{{\"id\":\"ZZZ-2\",\"hash\":\"h\",\"ticket\":\"T-1\",\"x\":\"y\"}}\n"),
        format!("{good}{good}"),
    ];
    for body in bad {
        let repo = confirmed_repo(REFUSED);
        let dir = repo.path();
        write(dir, HASHES, &body);
        refused(dir, "stapel: .stapel/spec-hashes.jsonl:2: not a hash line; fix or remove the line");
    }
}

const FAILING: &str = "### Spec delta\n\n#### MODIFIED AAA-1 — First\n\nWhen asked, the tool does one better.\nMark: read\n\n#### New capability CCC — docs/spec/sub/c.md — Third\n\nNothing else.\n\n#### ADDED CCC-1 — Third thing\n\nWhen asked, the tool does a third thing.\nMark: read\n";

/// The ledger of the repository, or nothing.
fn ledger_text(dir: &Path) -> String {
    std::fs::read_to_string(dir.join(".stapel/process-ledger.jsonl")).unwrap_or_default()
}

// AC-18: a failed write puts back each file already written, and a new close can run.
#[test]
fn close_write_failure() {
    let repo = close_repo(FAILING);
    let dir = repo.path();
    // `docs/spec/sub` is a regular file, so the folder of the new capability cannot be made.
    write(dir, "docs/spec/sub", "in the way\n");
    let before = written(dir);
    let ledger = ledger_text(dir);
    let out = close(dir);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains("stapel: close: cannot write docs/spec/"), "{err}");
    assert!(err.trim_end().ends_with("; nothing changed"), "{err}");
    assert_eq!(written(dir), before);
    assert_eq!(ledger_text(dir), ledger);
    assert!(!dir.join(HASHES).exists());
    assert_eq!(std::fs::read_to_string(dir.join("docs/spec/sub")).unwrap(), "in the way\n");

    // A new close succeeds once the file is removed.
    std::fs::remove_file(dir.join("docs/spec/sub")).unwrap();
    close_ok(dir);
    assert!(dir.join("docs/spec/sub/c.md").exists());
    assert!(std::fs::read_to_string(dir.join(HASHES)).unwrap().contains("CCC-1"));
}

// AC-10 (STP-73): a heading in an HTML comment changes no requirement at the close, and no line of the
// comment is in the tree.
#[test]
fn commented_block_changes_nothing() {
    let delta = "### Spec delta\n\n#### ADDED AAA-3 — Third A\n\nWhen asked, the tool does three.\nMark: read\n\n<!--\n#### REMOVED AAA-1\n-->\n";
    let repo = close_repo(delta);
    let dir = repo.path();
    close_ok(dir);
    let text = std::fs::read_to_string(dir.join("docs/spec/aaa.md")).unwrap();
    assert!(text.contains("## AAA-1 — First\n"), "{text}");
    assert!(text.contains("## AAA-2 — Second\n"), "{text}");
    assert!(text.contains("## AAA-3 — Third A\n\nWhen asked, the tool does three.\nMark: read\n"), "{text}");
    assert!(!text.contains("## Removed"), "{text}");
    assert!(!text.contains("AAA-1 — First — removed"), "{text}");
    for part in ["<!--", "-->", "REMOVED"] {
        assert!(!text.contains(part), "{part}: {text}");
    }
    let hashes = std::fs::read_to_string(dir.join(HASHES)).unwrap();
    assert!(hashes.contains("AAA-3") && !hashes.contains("AAA-1"), "{hashes}");
}

// AC-11 (STP-73): a fenced requirement text goes to its end at the close: the next ADDED stands after the
// closing fence, a commented `### Notes` between the two blocks is no part of the tree, and each hash
// covers the whole text.
#[test]
fn fenced_text_stays_whole() {
    let three = "`".repeat(3);
    let four = "`".repeat(4);
    let fenced = format!("\n{four}\n{three}\n## Inside\n{four}\n\nAfter the fence.\nMark: read");
    let delta = format!(
        "### Spec delta\n\n#### ADDED AAA-3 — Third A\n\nWhen asked, the tool does three.\n{fenced}\n\n<!--\n### Notes\n\nA note.\n-->\n\n#### ADDED AAA-4 — Fourth A\n\nWhen asked, the tool does four.\nMark: read\n"
    );
    let repo = close_repo(&delta);
    let dir = repo.path();
    close_ok(dir);
    let text = std::fs::read_to_string(dir.join("docs/spec/aaa.md")).unwrap();
    let third = format!("## AAA-3 — Third A\n\nWhen asked, the tool does three.\n{fenced}");
    let fourth = "## AAA-4 — Fourth A\n\nWhen asked, the tool does four.\nMark: read";
    assert!(text.contains(&format!("{third}\n\n{fourth}\n")), "{text}");
    for part in ["<!--", "-->", "### Notes", "A note."] {
        assert!(!text.contains(part), "{part}: {text}");
    }
    let hashes = std::fs::read_to_string(dir.join(HASHES)).unwrap();
    let want = [
        line("AAA-3", &stapel_core::hash::section_hash(&third), "ABC-1"),
        line("AAA-4", &stapel_core::hash::section_hash(fourth), "ABC-1"),
    ]
    .concat();
    assert_eq!(hashes, want);
}
