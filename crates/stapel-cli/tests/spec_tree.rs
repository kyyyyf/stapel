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
        "spec: docs/spec/b.md:2: capability id EXPORT also in docs/spec/a.md",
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
        "spec: docs/spec/late.md:9: title after a section",
        "spec: docs/spec/none.md:1: no title",
        "spec: docs/spec/two.md:7: second title",
    ];
    assert_eq!(lines, want, "{lines:?}");
}
