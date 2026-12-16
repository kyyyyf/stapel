//! STP-69: the spec tree in `stapel check`: the tree at `HEAD`, before any test runs.

mod common;

use common::{JunitRepo, git_in, junit_repo, stapel};
use std::path::Path;

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn commit(dir: &Path, message: &str) {
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

/// A capability file of one requirement.
fn capability(id: &str) -> String {
    format!(
        "---\nid: {id}\n---\n\n# {id} title\n\n## {id}-1 — Does a thing\n\nWhen asked, the tool does a thing.\n\n## Out of scope\n\nNothing.\n"
    )
}

/// A junit repository whose `stapel.toml` has `[spec]` with `spec`, a map and a glossary, and a step 1
/// with a RED and a GREEN commit.
fn spec_repo(spec: &str) -> JunitRepo {
    let repo = junit_repo();
    let dir = repo.dir();
    let path = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("\n[spec]\n");
    text.push_str(spec);
    text.push('\n');
    std::fs::write(&path, text).unwrap();
    write(dir, "docs/spec/README.md", "# Map\n");
    write(dir, "docs/spec/glossary.md", "# Glossary\n");
    commit(dir, "the spec tree");
    write(
        dir,
        "__tests__/step.test.ts",
        "it(\"adds\", () => { /* needs src/add.ts */ });\n",
    );
    commit(dir, "ABC-1 step 1 RED: add");
    write(dir, "src/add.ts", "export const add = 1;\n");
    commit(dir, "ABC-1 step 1 GREEN: add");
    repo
}

/// The exit code, stdout and stderr of `stapel check ABC-1`.
fn check(dir: &Path) -> (i32, String, String) {
    let out = stapel(dir).args(["check", "ABC-1"]).output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// One full `stapel check` at a time on the machine.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

// AC-18: a finding at `HEAD` fails the check before any test runs, also when the working tree has
// the fix; a malformed `[spec]` exits 2.
#[test]
fn tree_finding_fails_the_check() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/bad.md", "not a capability\n");
    commit(dir, "a broken file");
    // The fix is only in the working tree.
    write(dir, "docs/spec/bad.md", &capability("BAD"));
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.lines()
            .any(|l| l == "spec: docs/spec/bad.md:1: no front matter"),
        "{out}{err}"
    );
    assert!(!out.contains("clean"), "{out}");
    assert!(!out.contains("step 1"), "{out}");
    assert!(repo.runs().is_empty(), "{:?}", repo.runs());

    let broken = spec_repo("colour = 'red'");
    let (code, out, err) = check(broken.dir());
    assert_eq!(code, 2, "{out}{err}");
    assert!(!out.contains("spec:"), "{out}");
    assert!(broken.runs().is_empty(), "{:?}", broken.runs());
}

// AC-18: a valid tree with a Cyrillic file name gives the summary line and the check goes on.
#[test]
fn valid_tree_passes() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/область/файл.md", &capability("OBL"));
    commit(dir, "a Cyrillic file");
    let (code, out, err) = check(dir);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.lines()
            .any(|l| l == "spec: docs/spec: clean, 1 capabilities, 1 requirements"),
        "{out}{err}"
    );
    assert!(
        out.lines().any(|l| l.starts_with("step 1: pass")),
        "{out}{err}"
    );
    assert!(!repo.runs().is_empty());
}
