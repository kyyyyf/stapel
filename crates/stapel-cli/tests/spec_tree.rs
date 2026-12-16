//! STP-69: the spec tree under `docs/spec/`: the `[spec]` table and the format checks.

mod common;

use common::{git_config, git_in, stapel, stapel_repo};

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
    let path = broken.path().join("docs/spec/x.md");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "no front matter\n## nonsense\n").unwrap();
    assert_eq!(lint(plain.path()), lint(broken.path()));
}

/// The exit code, stdout and stderr of `stapel lint` in a repository whose `stapel.toml` ends with `spec`.
fn lint_with_table(spec: &str) -> (i32, String, String) {
    let repo = stapel_repo();
    stapel(repo.path()).args(["new", "First"]).assert().success();
    git_config(repo.path(), "user.email", "test-user.invalid");
    git_in(repo.path(), &["add", "-A"]);
    git_in(repo.path(), &["commit", "-q", "-m", "base"]);
    let path = repo.path().join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("\n[spec]\n");
    text.push_str(spec);
    text.push('\n');
    std::fs::write(&path, text).unwrap();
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
    let repo = stapel_repo();
    stapel(repo.path()).args(["new", "First"]).assert().success();
    git_config(repo.path(), "user.email", "test-user.invalid");
    git_in(repo.path(), &["add", "-A"]);
    git_in(repo.path(), &["commit", "-q", "-m", "base"]);
    let path = repo.path().join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("\n[spec]\n");
    text.push_str(spec);
    text.push('\n');
    std::fs::write(&path, text).unwrap();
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

/// A capability file of one requirement.
fn capability(id: &str) -> String {
    format!(
        "---\nid: {id}\n---\n\n# {id} title\n\n## {id}-1 — Does a thing\n\nWhen asked, the tool does a thing.\n\n## Out of scope\n\nNothing.\n"
    )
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
        "spec: docs/spec/late.md:9: no Out of scope",
        "spec: docs/spec/late.md:9: title after a section",
        "spec: docs/spec/none.md:1: no title",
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
        "spec: docs/spec/after.md:9: requirement after Out of scope",
        "spec: docs/spec/after.md:9: requirement has no text",
        "spec: docs/spec/sections.md:11: unknown section Notes",
        "spec: docs/spec/sections.md:13: bad requirement heading",
        "spec: docs/spec/sections.md:15: bad requirement heading",
        "spec: docs/spec/sections.md:17: bad requirement heading",
        "spec: docs/spec/sections.md:19: bad requirement heading",
        "spec: docs/spec/sections.md:21: requirement has no text",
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
    let fenced = "---\nid: FEN\n---\n\n# Fen\n\n## FEN-1 — A\n\nWhen asked, it works.\n```\n# x\n## FEN-1 — y\nMark: read\n---\n```\n\n~~~\n# z\n~~~\n\n## Out of scope\n";
    let (_, lines) = spec_lines_of(&[("fenced.md", fenced)]);
    assert!(lines.iter().all(|l| l.contains(": clean,")), "{lines:?}");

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

// AC-12: the first word of a requirement is `When`, `If`, `While` or `The`; a requirement needs text.
#[test]
fn sentence_faults() {
    let text = "---\nid: SEN\n---\n\n# Sen\n\n## SEN-1 — Export\n\nExport writes a file.\n\n## SEN-2 — Lower\n\nwhen asked, it works.\n\n## SEN-3 — Then\n\nThen it works.\n\n## SEN-4 — Theory\n\nTheory of things.\n\n## SEN-5 — Empty\n\n## SEN-6 — Only mark\n\nMark: read\n\n## SEN-7 — List\n\n- When asked, it works.\n\n## SEN-8 — If\n\nIf asked, it works.\n\n## SEN-9 — While\n\nWhile busy, the tool waits.\n\n## SEN-10 — The\n\nThe tool works.\n\n## Out of scope\n";
    let (code, lines) = spec_lines_of(&[("sen.md", text)]);
    assert_eq!(code, 1, "{lines:?}");
    let first = "first sentence must start with When, If, While or The";
    let want = [
        format!("spec: docs/spec/sen.md:11: {first}"),
        format!("spec: docs/spec/sen.md:15: {first}"),
        format!("spec: docs/spec/sen.md:19: {first}"),
        "spec: docs/spec/sen.md:23: requirement has no text".to_string(),
        "spec: docs/spec/sen.md:25: requirement has no text".to_string(),
        format!("spec: docs/spec/sen.md:29: {first}"),
        format!("spec: docs/spec/sen.md:7: {first}"),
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

// AC-13: a `Mark:` line is `Mark: read` or `Mark: assumption`, once, and the last line of the text.
#[test]
fn mark_faults() {
    let text = "---\nid: MK\n---\n\n# Mark\n\n## MK-1 — Done\n\nWhen asked, it works.\nMark: done\n\n## MK-2 — Nospace\n\nWhen asked, it works.\nMark:read\n\n## MK-3 — Lower\n\nWhen asked, it works.\nmark: read\n\n## MK-4 — Two\n\nWhen asked, it works.\nMark: read\nMark: assumption\n\n## MK-5 — Followed\n\nWhen asked, it works.\nMark: read\nMore text.\n\n## MK-6 — Fine\n\nWhen asked, it works.\nMark: assumption\n\n## Out of scope\n";
    let (code, lines) = spec_lines_of(&[("mk.md", text)]);
    assert_eq!(code, 1, "{lines:?}");
    let want = [
        "spec: docs/spec/mk.md:10: bad mark",
        "spec: docs/spec/mk.md:15: bad mark",
        "spec: docs/spec/mk.md:20: bad mark",
        "spec: docs/spec/mk.md:26: second mark",
        "spec: docs/spec/mk.md:31: mark not on the last line",
    ];
    assert_eq!(lines, want, "{lines:?}");
}
