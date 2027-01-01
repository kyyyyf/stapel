//! STP-69: the spec tree under `docs/spec/`: the `[spec]` table and the format checks.

mod common;

use common::{capability, git_config, git_in, stapel, stapel_repo};

// AC-1: without `[spec]` a broken file in `docs/spec/` changes nothing.
#[test]
fn no_table_no_check() {
    fn lint(dir: &std::path::Path) -> (i32, String, String) {
        let out = stapel(dir).arg("lint").output().unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
    let plain = stapel_repo();
    let broken = stapel_repo();
    for repo in [&plain, &broken] {
        let toml = repo.path().join(".stapel/stapel.toml");
        let text = std::fs::read_to_string(&toml).unwrap();
        std::fs::write(&toml, common::replace_spec_table(&text, None)).unwrap();
    }
    let path = broken.path().join("docs/spec/x.md");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "no front matter\n## nonsense\n").unwrap();
    assert_eq!(lint(plain.path()), lint(broken.path()));
}

/// A stapel repository without the starter spec tree (`docs/spec`) that `stapel init` writes, so that a
/// test decides which files the tree has.
fn bare_tree_repo() -> tempfile::TempDir {
    let repo = stapel_repo();
    let tree = repo.path().join("docs/spec");
    if tree.exists() {
        std::fs::remove_dir_all(tree).unwrap();
    }
    repo
}

/// The exit code, stdout and stderr of `stapel lint` in a repository whose `stapel.toml` ends with `spec`.
fn lint_with_table(spec: &str) -> (i32, String, String) {
    let repo = stapel_repo();
    stapel(repo.path()).args(["new", "First"]).assert().success();
    git_config(repo.path(), "user.email", "test-user.invalid");
    git_in(repo.path(), &["add", "-A"]);
    git_in(repo.path(), &["commit", "-q", "-m", "base"]);
    let path = repo.path().join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, common::replace_spec_table(&text, Some(spec))).unwrap();
    let out = stapel(repo.path()).arg("lint").output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

// AC-2: a malformed `[spec]` is refused at load with exit 2 and no `spec:` line.
#[test]
fn bad_table_is_refused() {
    let (code, out, _) = lint_with_table("colour = 'red'");
    assert_eq!(code, 2, "unknown key");
    assert!(!out.contains("spec:"), "unknown key: {out}");
    for dir in [
        "dir = 7",
        "dir = ''",
        "dir = '/abs'",
        "dir = 'a/'",
        "dir = 'a//b'",
        "dir = '.'",
        "dir = './a'",
        "dir = 'a/../b'",
        "dir = 'a\\b'",
        "dir = '.git/x'",
        "dir = '.stapel'",
    ] {
        let (code, out, err) = lint_with_table(dir);
        assert_eq!(code, 2, "{dir}: {err}");
        assert!(!out.contains("spec:"), "{dir}: {out}");
        assert!(
            err.contains("spec.dir must be a relative folder inside the repository"),
            "{dir}: {err}"
        );
    }
}

fn put(dir: &std::path::Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A repository with a ticket and a committed base; `spec` is appended to the `stapel.toml` of the
/// working tree after the base commit.
fn spec_repo(spec: &str) -> tempfile::TempDir {
    let repo = bare_tree_repo();
    stapel(repo.path()).args(["new", "First"]).assert().success();
    git_config(repo.path(), "user.email", "test-user.invalid");
    git_in(repo.path(), &["add", "-A"]);
    git_in(repo.path(), &["commit", "-q", "-m", "base"]);
    let path = repo.path().join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, common::replace_spec_table(&text, Some(spec))).unwrap();
    repo
}

/// The exit code and stdout lines of `stapel lint` in `dir`.
fn lint_lines(dir: &std::path::Path) -> (i32, Vec<String>) {
    let out = stapel(dir).arg("lint").output().unwrap();
    let lines = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(String::from)
        .collect();
    (out.status.code().unwrap_or(-1), lines)
}

/// A capability file `VER` whose one requirement has no `Mark:` line and no linked test (STP-71 AC-7).
fn verified_capability() -> String {
    "---\nid: VER\n---\n\n# Ver\n\n## VER-1 — Verified\n\nWhen asked, it works.\n\n## Out of scope\n\nNothing.\n"
        .to_string()
}

/// The finding of the requirement of `verified_capability` placed in `zz-verified.md`.
const VERIFIED_FINDING: &str =
    "spec: docs/spec/zz-verified.md:7: requirement VER-1 is verified but no test links to it";

/// STP-71 AC-7: the tree of `files` with `zz-verified.md` added gives that one finding and exit 1.
fn assert_new_finding(files: &[(&str, &str)]) {
    let verified = verified_capability();
    let mut all: Vec<(&str, &str)> = files.to_vec();
    all.push(("zz-verified.md", &verified));
    let (code, lines) = spec_lines_of(&all);
    assert_eq!(code, 1, "{lines:?}");
    assert_eq!(lines, [VERIFIED_FINDING], "{lines:?}");
}

// AC-3: the default folder is `docs/spec`; `dir` names another one and the old folder is not read.
#[test]
fn reads_the_folder_of_dir() {
    let repo = spec_repo("");
    let d = repo.path();
    put(d, "docs/spec/README.md", "# Map\n");
    put(d, "docs/spec/glossary.md", "# Glossary\n");
    put(d, "docs/spec/a.md", &capability("A"));
    let (_, lines) = lint_lines(d);
    assert!(
        lines.contains(&"spec: docs/spec: clean, 1 capabilities, 1 requirements".to_string()),
        "{lines:?}"
    );

    let repo = spec_repo("dir = 'specs/product'");
    let d = repo.path();
    put(d, "docs/spec/x.md", "no front matter\n## nonsense\n");
    put(d, "specs/product/README.md", "# Map\n");
    put(d, "specs/product/glossary.md", "# Glossary\n");
    put(d, "specs/product/b.md", &capability("B"));
    let (_, lines) = lint_lines(d);
    assert!(
        lines.contains(&"spec: specs/product: clean, 1 capabilities, 1 requirements".to_string()),
        "{lines:?}"
    );
    assert!(
        !lines.iter().any(|l| l.starts_with("spec: docs/spec")),
        "{lines:?}"
    );

    // A requirement with no Mark line and no linked test is a finding of the tree of `dir`.
    let repo = spec_repo("");
    let d = repo.path();
    put(d, "docs/spec/README.md", "# Map\n");
    put(d, "docs/spec/glossary.md", "# Glossary\n");
    put(d, "docs/spec/zz-verified.md", &verified_capability());
    let (code, lines) = lint_lines(d);
    assert_eq!(code, 1, "{lines:?}");
    assert!(lines.contains(&VERIFIED_FINDING.to_string()), "{lines:?}");
}

// AC-4: a missing folder, map or glossary is one finding line and exit 1.
#[test]
fn missing_map_and_glossary() {
    let check = |setup: &dyn Fn(&std::path::Path), want: &str| {
        let repo = spec_repo("");
        setup(repo.path());
        let (code, lines) = lint_lines(repo.path());
        assert_eq!(code, 1, "{want}: {lines:?}");
        assert!(lines.contains(&want.to_string()), "{want}: {lines:?}");
        assert!(
            !lines.iter().any(|l| l.contains(": clean,")),
            "{want}: {lines:?}"
        );
    };
    check(&|_| {}, "spec: docs/spec: no such folder");
    check(
        &|d| put(d, "docs/spec", "a file\n"),
        "spec: docs/spec: no such folder",
    );
    check(
        &|d| put(d, "docs/spec/glossary.md", "# Glossary\n"),
        "spec: docs/spec/README.md: missing map",
    );
    check(
        &|d| put(d, "docs/spec/README.md", "# Map\n"),
        "spec: docs/spec/glossary.md: missing glossary",
    );
}

// AC-4: a missing map or glossary stands in path order with the other finding lines.
#[test]
fn missing_map_in_path_order() {
    let position = |lines: &[String], prefix: &str| {
        lines
            .iter()
            .position(|l| l.starts_with(prefix))
            .unwrap_or_else(|| panic!("no line {prefix}: {lines:?}"))
    };
    let repo = spec_repo("");
    let d = repo.path();
    put(d, "docs/spec/README.md", "# Map\n");
    put(d, "docs/spec/a.md", "not a capability file\n");
    let (code, lines) = lint_lines(d);
    assert_eq!(code, 1, "{lines:?}");
    assert!(
        position(&lines, "spec: docs/spec/a.md") < position(&lines, "spec: docs/spec/glossary.md: missing glossary"),
        "{lines:?}"
    );

    let repo = spec_repo("");
    let d = repo.path();
    put(d, "docs/spec/glossary.md", "# Glossary\n");
    put(d, "docs/spec/API.md", "not a capability file\n");
    let (code, lines) = lint_lines(d);
    assert_eq!(code, 1, "{lines:?}");
    assert!(
        position(&lines, "spec: docs/spec/API.md") < position(&lines, "spec: docs/spec/README.md: missing map"),
        "{lines:?}"
    );
}

// AC-5: a valid tree gives the summary line and leaves the exit code to the ticket checks.
#[test]
fn valid_tree_passes() {
    let repo = spec_repo("");
    let d = repo.path();
    let without = {
        // The same repository before the tree exists is not a tree; take the ticket checks alone
        // from a run with the table removed.
        let path = d.join(".stapel/stapel.toml");
        let with = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, with.replace("\n[spec]\n\n", "\n")).unwrap();
        let baseline = lint_lines(d);
        std::fs::write(&path, with).unwrap();
        baseline
    };
    assert!(
        !without.1.iter().any(|l| l.starts_with("spec:")),
        "{without:?}"
    );
    put(d, "docs/spec/README.md", "# Map\n");
    put(d, "docs/spec/glossary.md", "# Glossary\n");
    let export = "---\nid: EXPORT\n---\n\n# Export\n\n## EXPORT-1 — Writes a file\n\nWhen asked, the tool writes a file.\nMark: read\n\n### Detail\n\nMore.\n\n## EXPORT-2 — Refuses\n\nThe tool refuses.\nMark: assumption\n\n## Out of scope\n\nNothing.\n\n## Removed\n\n- EXPORT-9 — Old — removed in ABC-1\n\n- EXPORT-8 — Older — removed in ABC-1\n";
    put(d, "docs/spec/export.md", export);
    put(d, "docs/spec/area/import.md", &capability("IMPORT"));
    put(d, "docs/spec/area/README.md", &capability("AREA"));
    put(d, "docs/spec/nfr/x.md", &capability("NFR"));
    put(d, ".gitignore", "ignored.md\n");
    put(d, "docs/spec/ignored.md", &capability("IGN"));
    git_in(d, &["add", "-A"]);
    git_in(d, &["commit", "-q", "-m", "tree"]);
    put(d, "docs/spec/my area/untracked.md", &capability("UNTRACKED"));
    let (code, lines) = lint_lines(d);
    assert!(
        lines.contains(&"spec: docs/spec: clean, 3 capabilities, 4 requirements".to_string()),
        "{lines:?}"
    );
    assert_eq!(code, without.0, "{lines:?}");
    assert_eq!(
        lines
            .iter()
            .filter(|l| !l.starts_with("spec:"))
            .cloned()
            .collect::<Vec<_>>(),
        without.1
    );

    // A requirement with no Mark line and no linked test is a finding.
    put(d, "docs/spec/zz-verified.md", &verified_capability());
    let (code, lines) = lint_lines(d);
    assert_eq!(code, 1, "{lines:?}");
    assert!(lines.contains(&VERIFIED_FINDING.to_string()), "{lines:?}");
}

/// The `spec:` lines of `stapel lint` for a tree of the given files (path under `docs/spec`, text).
fn spec_lines_of(files: &[(&str, &str)]) -> (i32, Vec<String>) {
    let repo = spec_repo("");
    let d = repo.path();
    put(d, "docs/spec/README.md", "# Map\n");
    put(d, "docs/spec/glossary.md", "# Glossary\n");
    for (rel, text) in files {
        put(d, &format!("docs/spec/{rel}"), text);
    }
    let (code, lines) = lint_lines(d);
    (
        code,
        lines.into_iter().filter(|l| l.starts_with("spec:")).collect(),
    )
}

// AC-6: each fault of the front matter is one finding at its line.
#[test]
fn front_matter_faults() {
    let (code, lines) = spec_lines_of(&[
        ("empty.md", ""),
        ("open.md", "---\nid: OPEN\n\n# Open\n"),
        ("status.md", "---\nid: STATUS\nstatus: x\n---\n\n# Status\n"),
        ("lower.md", "---\nid: export\n---\n\n# Lower\n"),
        ("digit.md", "---\nid: 1A\n---\n\n# Digit\n"),
        ("blank.md", "---\nid:\n---\n\n# Blank\n"),
        ("a.md", "---\nid: EXPORT\n---\n\n# A\n"),
        ("b.md", "---\nid: EXPORT\n---\n\n# B\n"),
    ]);
    assert_eq!(code, 1, "{lines:?}");
    let want = [
        "spec: docs/spec/a.md:5: no Out of scope",
        "spec: docs/spec/b.md:2: capability id EXPORT also in docs/spec/a.md",
        "spec: docs/spec/b.md:5: no Out of scope",
        "spec: docs/spec/blank.md:2: bad capability id ",
        "spec: docs/spec/digit.md:2: bad capability id 1A",
        "spec: docs/spec/empty.md:1: no front matter",
        "spec: docs/spec/lower.md:2: bad capability id export",
        "spec: docs/spec/open.md:1: front matter not closed",
        "spec: docs/spec/status.md:3: unknown front matter key status",
    ];
    assert_eq!(lines, want, "{lines:?}");
}

// AC-7: a file needs one title, before every level-2 heading.
#[test]
fn title_faults() {
    let (code, lines) = spec_lines_of(&[
        (
            "none.md",
            "---\nid: NONE\n---\n\n## NONE-1 — A\n\nWhen asked, it works.\n",
        ),
        ("two.md", "---\nid: TWO\n---\n\n# One\n\n# Two\n"),
        (
            "late.md",
            "---\nid: LATE\n---\n\n## LATE-1 — A\n\nWhen asked, it works.\n\n# Late\n",
        ),
        (
            "fenced.md",
            "---\nid: FENCED\n---\n\n# Fenced\n\n```\n# not a title\n```\n",
        ),
    ]);
    assert_eq!(code, 1, "{lines:?}");
    let want = [
        "spec: docs/spec/fenced.md:9: no Out of scope",
        "spec: docs/spec/late.md:5: requirement LATE-1 is verified but no test links to it",
        "spec: docs/spec/late.md:9: no Out of scope",
        "spec: docs/spec/late.md:9: title after a section",
        "spec: docs/spec/none.md:1: no title",
        "spec: docs/spec/none.md:5: requirement NONE-1 is verified but no test links to it",
        "spec: docs/spec/none.md:7: no Out of scope",
        "spec: docs/spec/two.md:7: no Out of scope",
        "spec: docs/spec/two.md:7: second title",
    ];
    assert_eq!(lines, want, "{lines:?}");
}

// AC-8: a heading that is no section, a bad requirement heading and a requirement after Out of scope.
#[test]
fn section_faults() {
    let sections = "---\nid: SEC\n---\n\n# Sec\n\nIntro one.\n\nIntro two.\n\n## Notes\n\n## SEC-01 — x\n\n## SEC-0 — x\n\n## SEC-3\n\n## SEC-3 - x\n\n## SEC-3 — x \n\n## SEC-4 — a — b\n\n## Out of scope\n";
    let after = "---\nid: AFTER\n---\n\n# After\n\n## Out of scope\n\n## AFTER-1 — A\n";
    let (code, lines) = spec_lines_of(&[("sections.md", sections), ("after.md", after)]);
    assert_eq!(code, 1, "{lines:?}");
    let want = [
        "spec: docs/spec/after.md:9: requirement AFTER-1 is verified but no test links to it",
        "spec: docs/spec/after.md:9: requirement after Out of scope",
        "spec: docs/spec/after.md:9: requirement has no text",
        "spec: docs/spec/sections.md:11: unknown section Notes",
        "spec: docs/spec/sections.md:13: bad requirement heading",
        "spec: docs/spec/sections.md:15: bad requirement heading",
        "spec: docs/spec/sections.md:17: bad requirement heading",
        "spec: docs/spec/sections.md:19: bad requirement heading",
        "spec: docs/spec/sections.md:21: requirement SEC-3 is verified but no test links to it",
        "spec: docs/spec/sections.md:21: requirement has no text",
        "spec: docs/spec/sections.md:23: requirement SEC-4 is verified but no test links to it",
        "spec: docs/spec/sections.md:23: requirement has no text",
    ];
    assert_eq!(lines, want, "{lines:?}");
}

// AC-9: Out of scope is needed once; Removed is once and last.
#[test]
fn order_faults() {
    let head = |id: &str| format!("---\nid: {id}\n---\n\n# T\n\n");
    let none = "---\nid: NONE\n---\n\n# None\n".to_string();
    let two = format!("{}## Out of scope\n\n## Out of scope\n", head("TWO"));
    let removed2 = format!("{}## Out of scope\n\n## Removed\n\n## Removed\n", head("RTWO"));
    let after = format!("{}## Out of scope\n\n## Removed\n\n## Notes\n", head("AFTER"));
    let before = format!("{}## Removed\n\n## Out of scope\n", head("BEFORE"));
    let (code, lines) = spec_lines_of(&[
        ("none.md", &none),
        ("two.md", &two),
        ("removed2.md", &removed2),
        ("after.md", &after),
        ("before.md", &before),
    ]);
    assert_eq!(code, 1, "{lines:?}");
    let want = [
        "spec: docs/spec/after.md:11: section after Removed",
        "spec: docs/spec/before.md:9: section after Removed",
        "spec: docs/spec/none.md:5: no Out of scope",
        "spec: docs/spec/removed2.md:11: second Removed",
        "spec: docs/spec/two.md:9: second Out of scope",
    ];
    assert_eq!(lines, want, "{lines:?}");
}

// AC-10: a non-blank line of Removed that is no Removed line is a finding; blank lines are not.
#[test]
fn removed_line_faults() {
    let removed = "---\nid: REM\n---\n\n# Rem\n\n## Out of scope\n\n## Removed\n\n- REM-1 — Old — removed in ABC-1\n- REM-2 — Old\n- REM-3 — Old — removed in stp-3\n- rem-4 — Old — removed in ABC-1\nfree text\n\n- REM-5 — Old — removed in ABC-1\n";
    let empty = "---\nid: EMPTY\n---\n\n# Empty\n\n## Out of scope\n\n## Removed\n\n";
    let (code, lines) = spec_lines_of(&[("removed.md", removed), ("empty.md", empty)]);
    assert_eq!(code, 1, "{lines:?}");
    let want = [
        "spec: docs/spec/removed.md:12: bad removed line",
        "spec: docs/spec/removed.md:13: bad removed line",
        "spec: docs/spec/removed.md:14: bad removed line",
        "spec: docs/spec/removed.md:15: bad removed line",
    ];
    assert_eq!(lines, want, "{lines:?}");
}

// AC-11: fenced lines give no finding; a fence that is not closed is a finding at its first line.
#[test]
fn fenced_code() {
    let fenced = "---\nid: FEN\n---\n\n# Fen\n\n## FEN-1 — A\n\nWhen asked, it works.\n```\n# x\n## FEN-1 — y\nMark: read\n---\n```\n\n~~~\n# z\n~~~\nMark: read\n\n## Out of scope\n";
    let (_, lines) = spec_lines_of(&[("fenced.md", fenced)]);
    assert!(lines.iter().all(|l| l.contains(": clean,")), "{lines:?}");
    assert_new_finding(&[("fenced.md", fenced)]);

    let open = "---\nid: OPEN\n---\n\n# Open\n\n## Out of scope\n\n```\n## Removed\n";
    let tilde = "---\nid: TIL\n---\n\n# Til\n\n## Out of scope\n\n~~~\n```\n## Removed\n";
    let (code, lines) = spec_lines_of(&[("open.md", open), ("tilde.md", tilde)]);
    assert_eq!(code, 1, "{lines:?}");
    let want = [
        "spec: docs/spec/open.md:9: fence not closed",
        "spec: docs/spec/tilde.md:9: fence not closed",
    ];
    assert_eq!(lines, want, "{lines:?}");
}

// AC-11, AC-2: only a marker of the same character, at least as long as the opening one and with only
// spaces or tabs after it, closes a fence.
#[test]
fn longer_fence() {
    let closed = "---\nid: LON\n---\n\n# Lon\n\n## LON-1 — A\n\nWhen asked, it works.\n````\n```\n## LON-2 — x\n```rust\n## LON-3 — y\n~~~~\n````\nMark: read\n\n## Out of scope\n";
    let (_, lines) = spec_lines_of(&[("closed.md", closed)]);
    assert!(lines.iter().all(|l| l.contains(": clean,")), "{lines:?}");
    assert_new_finding(&[("closed.md", closed)]);

    let open = "---\nid: OPN\n---\n\n# Opn\n\n## Out of scope\n\n````\n```\n```rust\n";
    let (code, lines) = spec_lines_of(&[("open.md", open)]);
    assert_eq!(code, 1, "{lines:?}");
    assert_eq!(lines, ["spec: docs/spec/open.md:9: fence not closed"], "{lines:?}");
}

// AC-1: a marker line indented by one to three spaces opens and closes a fence as one at column 0
// does; the lines between give no finding.
#[test]
fn indented_fence() {
    for (n, indent) in [" ", "  ", "   "].into_iter().enumerate() {
        for run in ["```", "~~~"] {
            let text = format!(
                "---\nid: IN{n}\n---\n\n# In\n\n## IN{n}-1 — A\n\nWhen asked, it works.\n{indent}{run}\n## IN{n}-2 — y\n# x\n{indent}{run}\nMark: read\n\n## Out of scope\n"
            );
            let (code, lines) = spec_lines_of(&[("in.md", &text)]);
            assert!(
                lines.iter().all(|l| l.contains(": clean,")),
                "{indent:?} {run}: {code} {lines:?}"
            );
            assert_new_finding(&[("in.md", &text)]);
        }
    }

    // a column-0 fence closed by an indented marker
    let closed = "---\nid: CLO\n---\n\n# Clo\n\n## CLO-1 — A\n\nWhen asked, it works.\n```\n## CLO-2 — y\n   ```\nMark: read\n\n## Out of scope\n";
    let (_, lines) = spec_lines_of(&[("clo.md", closed)]);
    assert!(lines.iter().all(|l| l.contains(": clean,")), "{lines:?}");

    // a fence opened with two spaces closed at column 0
    let opened = "---\nid: OPD\n---\n\n# Opd\n\n## OPD-1 — A\n\nWhen asked, it works.\n  ~~~\n## OPD-2 — y\n~~~\nMark: read\n\n## Out of scope\n";
    let (_, lines) = spec_lines_of(&[("opd.md", opened)]);
    assert!(lines.iter().all(|l| l.contains(": clean,")), "{lines:?}");

    // four backticks are not closed by three indented ones
    let longer = "---\nid: LNG\n---\n\n# Lng\n\n## Out of scope\n\n````\n   ```\n";
    let (code, lines) = spec_lines_of(&[("lng.md", longer)]);
    assert_eq!(code, 1, "{lines:?}");
    assert_eq!(lines, ["spec: docs/spec/lng.md:9: fence not closed"], "{lines:?}");
}

// AC-2: a closing marker followed only by spaces or tabs closes the fence; any other rest closes nothing.
#[test]
fn closing_fence_with_trailing_blanks() {
    for (n, (open, close)) in [
        ("```", "``` "),
        ("```", "```  \t"),
        ("   ```", "   ``` "),
        ("~~~", "~~~\t"),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!(
            "---\nid: TB{n}\n---\n\n# Tb\n\n## TB{n}-1 — A\n\nWhen asked, it works.\n{open}\n## TB{n}-2 — y\n{close}\nMark: read\n\n## Out of scope\n"
        );
        let (code, lines) = spec_lines_of(&[("tb.md", &text)]);
        assert!(
            lines.iter().all(|l| l.contains(": clean,")),
            "{close:?}: {code} {lines:?}"
        );
        assert_new_finding(&[("tb.md", &text)]);
    }

    for close in ["```x", "``` x"] {
        let text = format!("---\nid: TBX\n---\n\n# Tbx\n\n## Out of scope\n\n```\n{close}\n");
        let (code, lines) = spec_lines_of(&[("tbx.md", &text)]);
        assert_eq!(code, 1, "{close:?}: {lines:?}");
        assert_eq!(lines, ["spec: docs/spec/tbx.md:9: fence not closed"], "{close:?}: {lines:?}");
    }
}

// AC-3: a run after four or more spaces, or after a tab, is no marker: it opens no fence outside one
// and closes none inside one.
#[test]
fn deep_indent_is_no_fence() {
    for (n, indent) in ["    ", "\t", " \t"].into_iter().enumerate() {
        let text = format!(
            "---\nid: DE{n}\n---\n\n# De\n\n## Out of scope\n\n{indent}```\n## Bad\n"
        );
        let (code, lines) = spec_lines_of(&[("de.md", &text)]);
        assert_eq!(code, 1, "{indent:?}: {lines:?}");
        assert_eq!(lines, ["spec: docs/spec/de.md:10: unknown section Bad"], "{indent:?}: {lines:?}");
    }

    let inside = "---\nid: INS\n---\n\n# Ins\n\n## Out of scope\n\n```\n    ```\n";
    let (code, lines) = spec_lines_of(&[("ins.md", inside)]);
    assert_eq!(code, 1, "{lines:?}");
    assert_eq!(lines, ["spec: docs/spec/ins.md:9: fence not closed"], "{lines:?}");
}

/// The capability file of `id` with the text `body` after its title; its first line after the title is line 7.
fn tree_file(id: &str, body: &str) -> String {
    format!("---\nid: {id}\n---\n\n# T\n\n{body}")
}

/// Puts each case (file name, capability id, body, findings of the file) in one tree, lints it once and
/// lists the cases whose findings differ from the wanted ones, each with both lists.
fn findings_differ(cases: &[(&str, &str, &str, &[&str])]) -> Vec<String> {
    let texts: Vec<(String, String)> = cases
        .iter()
        .map(|(name, id, body, _)| (format!("{name}.md"), tree_file(id, body)))
        .collect();
    let files: Vec<(&str, &str)> = texts.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
    let (_, lines) = spec_lines_of(&files);
    let mut failed = Vec::new();
    for (name, _, _, want) in cases {
        let prefix = format!("spec: docs/spec/{name}.md");
        let got: Vec<&str> = lines
            .iter()
            .filter(|l| l.starts_with(&prefix))
            .map(String::as_str)
            .collect();
        if got != *want {
            failed.push(format!("{name}:\n  got  {got:?}\n  want {want:?}"));
        }
    }
    failed
}

// AC-8 (STP-87): a tree file reads its headings, Fences and Comments by the one rule: a heading after up to
// three blanks or with a tab, a line of backticks with a backtick after the opening run opens no Fence, a
// Fence closes with any white space after it, and a Comment is no text, no mark and no line of Removed.
#[test]
fn lines_by_the_one_rule() {
    let failed = findings_differ(&[
        (
            "indent",
            "IND",
            "## IND-1 — A\n\nWhen asked, it works.\nMark: read\n\n  ## IND-2 — B\n\nThe tool works.\nMark: read\n\n## Out of scope\n",
            &[],
        ),
        (
            "cmthead",
            "CMH",
            "## CMH-1 — A\n\nWhen asked, it works.\n<!--\n## CMH-2 — hidden\n-->\nMark: read\n\n## Out of scope\n",
            &[],
        ),
        (
            "cmtext",
            "CMT",
            "## CMT-1 — A\n\n<!-- When asked, it works. -->\n\n## Out of scope\n",
            &[
                "spec: docs/spec/cmtext.md:7: requirement CMT-1 is verified but no test links to it",
                "spec: docs/spec/cmtext.md:7: requirement has no text",
            ],
        ),
        (
            "cmmark",
            "CMM",
            "## CMM-1 — A\n\nWhen asked, it works.\n<!--\nMark: read\n-->\n\n## Out of scope\n",
            &["spec: docs/spec/cmmark.md:7: requirement CMM-1 is verified but no test links to it"],
        ),
        (
            "cmrem",
            "CMR",
            "## Out of scope\n\n## Removed\n\n<!--\n- junk\n-->\n- CMR-1 — Old — removed in ABC-1\n",
            &[],
        ),
        (
            "fenceinfo",
            "FIN",
            "## FIN-1 — A\n\nWhen asked, it works.\n```a `b`\nMark: read\n\n## FIN-2 — B\n\nThe tool works.\nMark: read\n\n## Out of scope\n",
            &[],
        ),
        (
            "nbsp",
            "NBS",
            "## NBS-1 — A\n\nWhen asked, it works.\n```\n## NBS-2 — y\n```\u{a0}\nMark: read\n\n## Out of scope\n",
            &[],
        ),
        (
            "tab",
            "TAB",
            "## Out of scope\n\n#\tLate\n",
            &["spec: docs/spec/tab.md:9: title after a section"],
        ),
        // Guards: the old and the new rule agree.
        ("deep", "DEP", "## Out of scope\n\n    ## Bad\n", &[]),
        (
            "closedcm",
            "CCM",
            "## CCM-1 — A\n\nWhen asked, it works.\n<!-- note -->\nMark: read\n\n## Out of scope\n",
            &[],
        ),
    ]);
    assert!(failed.is_empty(), "{} cases differ:\n{}", failed.len(), failed.join("\n"));
}

// AC-9 (STP-87): a Comment that no line closes is a finding at the line that opens it; a `<!--` in a Fence opens none.
#[test]
fn comment_not_closed() {
    let failed = findings_differ(&[
        (
            "inreq",
            "CNA",
            "## CNA-1 — A\n\nWhen asked, it works.\n<!--\nMark: read\n\n## Out of scope\n",
            &[
                "spec: docs/spec/inreq.md:7: requirement CNA-1 is verified but no test links to it",
                "spec: docs/spec/inreq.md:10: comment not closed",
                "spec: docs/spec/inreq.md:13: no Out of scope",
            ],
        ),
        (
            "afterout",
            "CNB",
            "## Out of scope\n\n<!-- open\n\n## Bad\n",
            &["spec: docs/spec/afterout.md:9: comment not closed"],
        ),
        (
            "lastline",
            "CNC",
            "## Out of scope\n\n<!--",
            &["spec: docs/spec/lastline.md:9: comment not closed"],
        ),
        // Guards: no finding.
        ("infence", "CND", "## Out of scope\n\n```\n<!--\n```\n", &[]),
        ("closed", "CNE", "## Out of scope\n\n<!-- a\nb -->\n", &[]),
    ]);
    assert!(failed.is_empty(), "{} cases differ:\n{}", failed.len(), failed.join("\n"));
}

// AC-12: the first word of a requirement is `When`, `If`, `While` or `The`; a requirement needs text.
#[test]
fn sentence_faults() {
    let text = "---\nid: SEN\n---\n\n# Sen\n\n## SEN-1 — Export\n\nExport writes a file.\n\n## SEN-2 — Lower\n\nwhen asked, it works.\n\n## SEN-3 — Then\n\nThen it works.\n\n## SEN-4 — Theory\n\nTheory of things.\n\n## SEN-5 — Empty\n\n## SEN-6 — Only mark\n\nMark: read\n\n## SEN-7 — List\n\n- When asked, it works.\n\n## SEN-8 — If\n\nIf asked, it works.\n\n## SEN-9 — While\n\nWhile busy, the tool waits.\n\n## SEN-10 — The\n\nThe tool works.\n\n## Out of scope\n";
    let (code, lines) = spec_lines_of(&[("sen.md", text)]);
    assert_eq!(code, 1, "{lines:?}");
    let first = "first sentence must start with When, If, While or The";
    let verified = |k: usize, line: usize| {
        format!("spec: docs/spec/sen.md:{line}: requirement SEN-{k} is verified but no test links to it")
    };
    let want = [
        format!("spec: docs/spec/sen.md:7: {first}"),
        verified(1, 7),
        format!("spec: docs/spec/sen.md:11: {first}"),
        verified(2, 11),
        format!("spec: docs/spec/sen.md:15: {first}"),
        verified(3, 15),
        format!("spec: docs/spec/sen.md:19: {first}"),
        verified(4, 19),
        verified(5, 23),
        "spec: docs/spec/sen.md:23: requirement has no text".to_string(),
        "spec: docs/spec/sen.md:25: requirement has no text".to_string(),
        format!("spec: docs/spec/sen.md:29: {first}"),
        verified(7, 29),
        verified(8, 33),
        verified(9, 37),
        verified(10, 41),
    ];
    assert_eq!(lines, want, "{lines:?}");
}

// AC-14: a file that is not UTF-8, has a byte order mark or holds a carriage return is one finding;
// the other files are still checked.
#[test]
fn bytes_faults() {
    let repo = spec_repo("");
    let d = repo.path();
    put(d, "docs/spec/README.md", "# Map\n");
    put(d, "docs/spec/glossary.md", "# Glossary\n");
    let good = "---\nid: GOOD\n---\n\n# Good\n";
    let valid = capability("OK");
    let bytes = [
        ("bom.md", format!("\u{feff}{valid}")),
        ("crlf.md", valid.replace('\n', "\r\n")),
        ("good.md", good.to_string()),
    ];
    for (name, text) in &bytes {
        put(d, &format!("docs/spec/{name}"), text);
    }
    let mut invalid = b"---\nid: INV\n---\n\n# ".to_vec();
    invalid.extend_from_slice(&[0xff, 0xfe]);
    invalid.extend_from_slice(b"\n\n## INV-1 \xe2\x80\x94 A\n");
    std::fs::write(d.join("docs/spec/invalid.md"), invalid).unwrap();
    let (_, lines) = lint_lines(d);
    let lines: Vec<String> = lines.into_iter().filter(|l| l.starts_with("spec:")).collect();
    let want = [
        "spec: docs/spec/bom.md:1: byte order mark",
        "spec: docs/spec/crlf.md:1: carriage return",
        "spec: docs/spec/good.md:5: no Out of scope",
        "spec: docs/spec/invalid.md:5: not UTF-8",
    ];
    assert_eq!(lines, want, "{lines:?}");
    let (code, _) = lint_lines(d);
    assert_eq!(code, 1);
}

// AC-14 (XR1-4): the map and the glossary are tree files too; a byte fault in them is a finding.
#[test]
fn map_and_glossary_bytes() {
    let repo = spec_repo("");
    let d = repo.path();
    put(d, "docs/spec/README.md", "# Map\r\n\r\nText.\r\n");
    std::fs::write(d.join("docs/spec/glossary.md"), b"# Glossary\n\nTerm \xff\n").unwrap();
    put(d, "docs/spec/a.md", &capability("A"));
    put(d, "docs/spec/zz-verified.md", &verified_capability());
    let (code, lines) = lint_lines(d);
    let lines: Vec<String> = lines.into_iter().filter(|l| l.starts_with("spec:")).collect();
    let want = [
        "spec: docs/spec/README.md:1: carriage return",
        "spec: docs/spec/glossary.md:3: not UTF-8",
        VERIFIED_FINDING,
    ];
    assert_eq!(lines, want, "{lines:?}");
    assert_eq!(code, 1);
}

// AC-13: a `Mark:` line is `Mark: read` or `Mark: assumption`, once, and the last line of the text.
#[test]
fn mark_faults() {
    let text = "---\nid: MK\n---\n\n# Mark\n\n## MK-1 — Done\n\nWhen asked, it works.\nMark: done\n\n## MK-2 — Nospace\n\nWhen asked, it works.\nMark:read\n\n## MK-3 — Lower\n\nWhen asked, it works.\nmark: read\n\n## MK-4 — Two\n\nWhen asked, it works.\nMark: read\nMark: assumption\n\n## MK-5 — Followed\n\nWhen asked, it works.\nMark: read\nMore text.\n\n## MK-6 — Fine\n\nWhen asked, it works.\nMark: assumption\n\n## Out of scope\n";
    let (code, lines) = spec_lines_of(&[("mk.md", text)]);
    assert_eq!(code, 1, "{lines:?}");
    let want = [
        "spec: docs/spec/mk.md:7: requirement MK-1 is verified but no test links to it",
        "spec: docs/spec/mk.md:10: bad mark",
        "spec: docs/spec/mk.md:12: requirement MK-2 is verified but no test links to it",
        "spec: docs/spec/mk.md:15: bad mark",
        "spec: docs/spec/mk.md:17: requirement MK-3 is verified but no test links to it",
        "spec: docs/spec/mk.md:20: bad mark",
        "spec: docs/spec/mk.md:26: second mark",
        "spec: docs/spec/mk.md:31: mark not on the last line",
    ];
    assert_eq!(lines, want, "{lines:?}");
}

/// A capability file `id` with one requirement per heading id, an `## Out of scope` and, when
/// `removed` is not empty, a `## Removed` with one line per id. The first heading is at line 7, each
/// requirement takes 5 lines and is marked `read` (STP-71 step 4).
fn cap_file(id: &str, headings: &[&str], removed: &[&str]) -> String {
    let mut text = format!("---\nid: {id}\n---\n\n# {id} title\n\n");
    for h in headings {
        text.push_str(&format!("## {h} — Title\n\nWhen asked, it works.\nMark: read\n\n"));
    }
    text.push_str("## Out of scope\n\nNothing.\n");
    if !removed.is_empty() {
        text.push_str("\n## Removed\n\n");
        for r in removed {
            text.push_str(&format!("- {r} — Gone — removed in K-1\n"));
        }
    }
    text
}

// AC-15: an id in two places is one finding at the second place, naming the first.
#[test]
fn duplicate_ids() {
    let files = [
        ("x.md", cap_file("X", &["X-1", "X-1"], &[])),
        ("a.md", cap_file("A", &["A-1"], &[])),
        ("b.md", cap_file("B", &["A-1"], &[])),
        ("c.md", cap_file("C", &["C-1"], &["C-1"])),
        ("d.md", cap_file("D", &[], &["D-1", "D-1"])),
        ("e.md", cap_file("E", &[], &["Z-1"])),
        ("f.md", cap_file("F", &["Z-1"], &[])),
    ];
    let verified = verified_capability();
    let mut borrowed: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
    borrowed.push(("zz-verified.md", &verified));
    let (code, lines) = spec_lines_of(&borrowed);
    assert_eq!(code, 1, "{lines:?}");
    let want = [
        "spec: docs/spec/b.md:7: id A-1 also at docs/spec/a.md:7",
        "spec: docs/spec/c.md:18: id C-1 also at docs/spec/c.md:7",
        "spec: docs/spec/d.md:14: id D-1 also at docs/spec/d.md:13",
        "spec: docs/spec/f.md:7: id Z-1 also at docs/spec/e.md:13",
        "spec: docs/spec/x.md:12: id X-1 also at docs/spec/x.md:7",
        VERIFIED_FINDING,
    ];
    assert_eq!(lines, want, "{lines:?}");
}

/// A repository whose base commit holds the given files (full paths) and, with `base_spec`, a
/// `[spec]` table with that text; the `state.json` of its ticket names the base commit.
fn based_repo(base_spec: Option<&str>, files: &[(&str, String)]) -> tempfile::TempDir {
    let repo = bare_tree_repo();
    let d = repo.path();
    stapel(d).args(["new", "First"]).assert().success();
    git_config(d, "user.email", "test-user.invalid");
    let path = d.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, common::replace_spec_table(&text, base_spec)).unwrap();
    for (rel, text) in files {
        put(d, rel, text);
    }
    git_in(d, &["add", "-A"]);
    git_in(d, &["commit", "-q", "-m", "base"]);
    let sha = git_in(d, &["rev-parse", "HEAD"]).trim().to_string();
    let path = d.join(".stapel/tickets/ABC-1/state.json");
    let mut state = common::state_json(d, "ABC-1");
    state["base"] = serde_json::Value::String(sha);
    std::fs::write(&path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
    repo
}

/// The base tree of the `disappeared_ids` cases: two capability files, a map and a glossary.
fn base_files() -> Vec<(&'static str, String)> {
    vec![
        ("docs/spec/README.md", "# Map\n".to_string()),
        ("docs/spec/glossary.md", "# Glossary\n".to_string()),
        (
            "docs/spec/a.md",
            cap_file("A", &["A-1", "A-2"], &["A-9"]),
        ),
        ("docs/spec/b.md", cap_file("B", &["B-1"], &[])),
    ]
}

/// The exit code and the `spec:` lines of `stapel lint` in `d`.
fn spec_lines_in(d: &std::path::Path) -> (i32, Vec<String>) {
    let (code, lines) = lint_lines(d);
    (
        code,
        lines.into_iter().filter(|l| l.starts_with("spec:")).collect(),
    )
}

// AC-16: an id of the base tree that is gone is one finding at its place in the base tree.
#[test]
fn disappeared_ids() {
    let no_finding = |repo: &tempfile::TempDir, what: &str| {
        let (code, lines) = spec_lines_in(repo.path());
        assert_eq!(code, 0, "{what}: {lines:?}");
        assert!(lines.iter().all(|l| l.contains(": clean, ")), "{what}: {lines:?}");
    };
    let one_finding = |repo: &tempfile::TempDir, what: &str, want: &str| {
        let (code, lines) = spec_lines_in(repo.path());
        assert_eq!(code, 1, "{what}: {lines:?}");
        assert_eq!(lines, [want.to_string()], "{what}");
    };
    let rewrite = |repo: &tempfile::TempDir, rel: &str, text: String| {
        put(repo.path(), &format!("docs/spec/{rel}"), &text);
    };

    // no change
    let repo = based_repo(Some(""), &base_files());
    no_finding(&repo, "unchanged");

    // an id deleted
    let repo = based_repo(Some(""), &base_files());
    rewrite(&repo, "a.md", cap_file("A", &["A-1"], &["A-9"]));
    one_finding(&repo, "deleted", "spec: docs/spec/a.md:12: id A-2 disappeared since the base");

    // an id renumbered
    let repo = based_repo(Some(""), &base_files());
    rewrite(&repo, "a.md", cap_file("A", &["A-1", "A-3"], &["A-9"]));
    one_finding(&repo, "renumbered", "spec: docs/spec/a.md:12: id A-2 disappeared since the base");

    // an id moved to another file
    let repo = based_repo(Some(""), &base_files());
    rewrite(&repo, "a.md", cap_file("A", &["A-1"], &["A-9"]));
    rewrite(&repo, "b.md", cap_file("B", &["B-1", "A-2"], &[]));
    no_finding(&repo, "moved to a file");

    // an id moved to Removed
    let repo = based_repo(Some(""), &base_files());
    rewrite(&repo, "a.md", cap_file("A", &["A-1"], &["A-9", "A-2"]));
    no_finding(&repo, "moved to Removed");

    // a whole file deleted
    let repo = based_repo(Some(""), &base_files());
    std::fs::remove_file(repo.path().join("docs/spec/b.md")).unwrap();
    one_finding(&repo, "file deleted", "spec: docs/spec/b.md:7: id B-1 disappeared since the base");

    // a file renamed
    let repo = based_repo(Some(""), &base_files());
    std::fs::rename(
        repo.path().join("docs/spec/b.md"),
        repo.path().join("docs/spec/c.md"),
    )
    .unwrap();
    no_finding(&repo, "file renamed");

    // a Removed line deleted
    let repo = based_repo(Some(""), &base_files());
    rewrite(&repo, "a.md", cap_file("A", &["A-1", "A-2"], &[]));
    one_finding(
        &repo,
        "removed line deleted",
        "spec: docs/spec/a.md:23: removed id A-9 left Removed since the base",
    );

    // a removed id back as a heading
    let repo = based_repo(Some(""), &base_files());
    rewrite(&repo, "a.md", cap_file("A", &["A-1", "A-2", "A-9"], &[]));
    one_finding(
        &repo,
        "removed id back",
        "spec: docs/spec/a.md:23: removed id A-9 left Removed since the base",
    );

    // a requirement with no Mark line and no linked test
    let repo = based_repo(Some(""), &base_files());
    rewrite(&repo, "zz-verified.md", verified_capability());
    one_finding(&repo, "verified", VERIFIED_FINDING);

    // `dir` changed with the files moved: the base is read with its own `dir`
    let repo = based_repo(Some(""), &base_files());
    let d = repo.path();
    for name in ["README.md", "glossary.md", "a.md", "b.md"] {
        let text = std::fs::read_to_string(d.join("docs/spec").join(name)).unwrap();
        put(d, &format!("specs/new/{name}"), &text);
        std::fs::remove_file(d.join("docs/spec").join(name)).unwrap();
    }
    let toml = d.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(&toml, text.replace("\n[spec]\n", "\n[spec]\ndir = 'specs/new'\n")).unwrap();
    no_finding(&repo, "dir changed");

    // no `[spec]` at the base
    let repo = based_repo(None, &base_files());
    let toml = repo.path().join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(&toml, common::replace_spec_table(&text, Some(""))).unwrap();
    rewrite(&repo, "a.md", cap_file("A", &["A-1"], &[]));
    no_finding(&repo, "no table at the base");

    // `[spec]` at the base and no tree there
    let repo = based_repo(Some(""), &[]);
    let d = repo.path();
    put(d, "docs/spec/README.md", "# Map\n");
    put(d, "docs/spec/glossary.md", "# Glossary\n");
    rewrite(&repo, "a.md", cap_file("A", &["A-1"], &[]));
    no_finding(&repo, "no tree at the base");
}

// AC-16: a checked file that is not read for a fault of its own keeps its base ids: only its own finding.
#[test]
fn unreadable_file_keeps_its_ids() {
    let one_finding = |repo: &tempfile::TempDir, what: &str, want: &str| {
        let (code, lines) = spec_lines_in(repo.path());
        assert_eq!(code, 1, "{what}: {lines:?}");
        assert_eq!(lines, [want.to_string()], "{what}");
    };

    // a carriage return
    let repo = based_repo(Some(""), &base_files());
    let crlf = cap_file("A", &["A-1", "A-2"], &["A-9"]).replace('\n', "\r\n");
    put(repo.path(), "docs/spec/a.md", &crlf);
    one_finding(&repo, "carriage return", "spec: docs/spec/a.md:1: carriage return");

    // a front matter fault
    let repo = based_repo(Some(""), &base_files());
    let text = cap_file("A", &["A-1", "A-2"], &["A-9"]).replace("id: A\n", "id: A\nstatus: x\n");
    put(repo.path(), "docs/spec/a.md", &text);
    one_finding(
        &repo,
        "front matter",
        "spec: docs/spec/a.md:3: unknown front matter key status",
    );

    // A requirement with no Mark line and no linked test is still found beside an unread file.
    let repo = based_repo(Some(""), &base_files());
    put(repo.path(), "docs/spec/a.md", &crlf);
    put(repo.path(), "docs/spec/zz-verified.md", &verified_capability());
    let (code, lines) = spec_lines_in(repo.path());
    assert_eq!(code, 1, "{lines:?}");
    assert_eq!(
        lines,
        [
            "spec: docs/spec/a.md:1: carriage return".to_string(),
            VERIFIED_FINDING.to_string()
        ]
    );
}

// AC-16: a base file renamed into a checked file that is not read gives no id finding, only its own.
#[test]
fn renamed_unreadable_file() {
    let repo = based_repo(Some(""), &base_files());
    std::fs::remove_file(repo.path().join("docs/spec/a.md")).unwrap();
    let crlf = cap_file("A", &["A-1", "A-2"], &["A-9"]).replace('\n', "\r\n");
    put(repo.path(), "docs/spec/c.md", &crlf);
    let (code, lines) = spec_lines_in(repo.path());
    assert_eq!(code, 1, "{lines:?}");
    assert_eq!(lines, ["spec: docs/spec/c.md:1: carriage return".to_string()]);

    // A requirement with no Mark line and no linked test is still found beside it.
    put(repo.path(), "docs/spec/zz-verified.md", &verified_capability());
    let (code, lines) = spec_lines_in(repo.path());
    assert_eq!(code, 1, "{lines:?}");
    assert_eq!(
        lines,
        [
            "spec: docs/spec/c.md:1: carriage return".to_string(),
            VERIFIED_FINDING.to_string()
        ]
    );
}

// AC-17: a fault of each kind in three files; the stdout of `stapel lint` is the golden file. Lines
// are sorted by path, then by line number (7 before 11).
#[test]
fn findings_of_a_broken_tree() {
    // file 1: a byte fault; file 2: a front matter fault (it stops the file); file 3: the other kinds
    let crlf = capability("CR").replace('\n', "\r\n");
    let front = "---\nid: FRONT\nstatus: x\n---\n\n# Front\n\n## Out of scope\n";
    let all = [
        "---", "id: ALL", "---", "", "# All", "", "# Again", "",
        "## ALL-1 — Lower", "", "when asked, it works.", "Mark: done", "",
        "## ALL-2 — Twice", "", "When asked, it works.", "Mark: read", "Mark: assumption", "",
        "## ALL-3 — Follow", "", "When asked, it works.", "Mark: read", "More text.", "",
        "## ALL-4 — Empty", "",
        "## ALL-1 — Again", "", "The tool works.", "",
        "## ALL-05 — Bad", "",
        "## Notes", "",
        "# Late", "",
        "## Out of scope", "",
        "## ALL-6 — After", "", "The tool works.", "",
        "## Out of scope", "",
        "## Removed", "",
        "- bad", "",
        "## Removed", "",
        "## Extra", "",
        "```", "text", "",
    ]
    .join("\n");
    let repo = spec_repo("");
    let d = repo.path();
    put(d, "docs/spec/README.md", "# Map\n");
    put(d, "docs/spec/glossary.md", "# Glossary\n");
    put(d, "docs/spec/a-crlf.md", &crlf);
    put(d, "docs/spec/b-front.md", front);
    put(d, "docs/spec/c-all.md", &all);
    let out = stapel(d).arg("lint").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let golden = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/spec_findings.txt"),
    )
    .unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), golden);
}
