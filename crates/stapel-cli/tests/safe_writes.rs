//! STP-80 step 8: `stapel` writes no file of the working tree through a symbolic link (AC-22). A link
//! on the path of a page, a pack, `ticket.md`, `inbox.md` or the worktree folder makes the command
//! fail with `<path> is a symbolic link`, and the target of the link stays as it was.

mod common;

use common::{git_in, repo_with_ticket, set_section, stapel, stapel_repo};
use std::os::unix::fs::symlink;
use std::path::Path;

/// The Spec of one criterion, which a review pack needs.
const SPEC: &str = "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | WHEN a THE b does c. | `x::y` |\n";

/// What `path` holds: the bytes of a file, or the names and bytes of a folder, in order.
fn look(path: &Path) -> Vec<(String, Vec<u8>)> {
    if path.is_dir() {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(path).unwrap() {
            let entry = entry.unwrap().path();
            for (rel, bytes) in look(&entry) {
                let name = entry.file_name().unwrap().to_string_lossy().into_owned();
                out.push((format!("{name}/{rel}"), bytes));
            }
        }
        out.sort();
        out
    } else {
        vec![(String::new(), std::fs::read(path).unwrap())]
    }
}

/// The folder of an outside target: a file `kept` that holds `keep`, or a folder that holds `keep.txt`.
fn outside(folder: bool) -> tempfile::TempDir {
    let out = tempfile::tempdir().unwrap();
    if folder {
        std::fs::write(out.path().join("keep.txt"), "keep\n").unwrap();
    } else {
        std::fs::write(out.path().join("kept"), "keep\n").unwrap();
    }
    out
}

/// Makes `rel` in `dir` a link to `target`; a file or a folder that is there goes first.
fn link(dir: &Path, rel: &str, target: &Path) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    if std::fs::symlink_metadata(&path).is_ok() {
        if path.is_dir() && !path.is_symlink() {
            std::fs::remove_dir_all(&path).unwrap();
        } else {
            std::fs::remove_file(&path).unwrap();
        }
    }
    symlink(target, path).unwrap();
}

/// `stapel args` in `dir` fails, names `link_rel` as a symbolic link, and leaves `target` as it was.
fn blocked(dir: &Path, args: &[&str], link_rel: &str, target: &Path) {
    let before = look(target);
    let out = stapel(dir).args(args).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(
        look(target),
        before,
        "{args:?} wrote through {link_rel}\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(
        !out.status.success(),
        "{args:?} wrote through {link_rel}\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(
        stderr.contains(&format!("{link_rel} is a symbolic link")),
        "{args:?}: {link_rel} is not named\nstderr: {stderr}"
    );
}

/// A ticket ABC-1 at the level `all` with a Spec of one criterion, a base commit and one later commit.
fn built() -> tempfile::TempDir {
    let repo = repo_with_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", SPEC);
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "initial"]);
    let base = git_in(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let path = dir.join(".stapel/tickets/ABC-1/state.json");
    let mut state = common::state_json(dir, "ABC-1");
    state["base"] = serde_json::json!(base);
    std::fs::write(path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
    std::fs::write(dir.join("code.txt"), "one\n").unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: code"]);
    repo
}

#[test]
fn links_are_not_followed() {
    // The page, as a link and as a folder on the way.
    let repo = repo_with_ticket();
    let dir = repo.path();
    let out = outside(false);
    link(dir, ".stapel/tickets/ABC-1/page.md", &out.path().join("kept"));
    blocked(
        dir,
        &["page", "ABC-1"],
        ".stapel/tickets/ABC-1/page.md",
        &out.path().join("kept"),
    );

    // The spec pack: its file, and `.stapel/scratch` as a link.
    let repo = repo_with_ticket();
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", SPEC);
    std::fs::create_dir_all(dir.join(".stapel/scratch/review/ABC-1-spec")).unwrap();
    let out = outside(false);
    let pack = ".stapel/scratch/review/ABC-1-spec/pack.md";
    link(dir, pack, &out.path().join("kept"));
    blocked(
        dir,
        &["review", "start", "ABC-1", "--stage", "spec"],
        pack,
        &out.path().join("kept"),
    );
    let out = outside(true);
    link(dir, ".stapel/scratch", out.path());
    blocked(
        dir,
        &["review", "start", "ABC-1", "--stage", "spec"],
        ".stapel/scratch",
        out.path(),
    );

    // The code pack: the round folder as a link, and a file of the review folder as a link.
    let repo = built();
    let dir = repo.path();
    // The scratch folder is local, so that a link in it does not make the tree dirty.
    std::fs::write(dir.join(".git/info/exclude"), "/.stapel/scratch/\n").unwrap();
    let out = outside(true);
    link(dir, ".stapel/scratch/review/ABC-1-r1", out.path());
    blocked(
        dir,
        &["review", "start", "ABC-1", "--round", "1"],
        ".stapel/scratch/review/ABC-1-r1",
        out.path(),
    );
    let out = outside(false);
    std::fs::remove_file(dir.join(".stapel/scratch/review/ABC-1-r1")).unwrap();
    link(
        dir,
        ".stapel/scratch/review/.gitignore",
        &out.path().join("kept"),
    );
    blocked(
        dir,
        &["review", "start", "ABC-1", "--round", "1"],
        ".stapel/scratch/review/.gitignore",
        &out.path().join("kept"),
    );

    // The review folder as a link: the old copies in its target are not removed.
    let out = outside(true);
    std::fs::create_dir_all(out.path().join("ABC-1-r7")).unwrap();
    std::fs::write(out.path().join("ABC-1-r7/keep"), "keep\n").unwrap();
    std::fs::create_dir_all(out.path().join("ABC-1-spec")).unwrap();
    std::fs::write(out.path().join("ABC-1-spec/keep"), "keep\n").unwrap();
    link(dir, ".stapel/scratch/review", out.path());
    blocked(
        dir,
        &["review", "start", "ABC-1", "--round", "1"],
        ".stapel/scratch/review",
        out.path(),
    );

    // The dependency pack, of the later ticket of a pair: its file and the shared ignore file.
    let pair = common::two_ticket_worktrees();
    let b = pair.b.as_path();
    let out = outside(false);
    std::fs::create_dir_all(b.join(".stapel/scratch/depends/ABC-2-ABC-1")).unwrap();
    let pack = ".stapel/scratch/depends/ABC-2-ABC-1/pack.md";
    link(b, pack, &out.path().join("kept"));
    blocked(b, &["depends"], pack, &out.path().join("kept"));
    std::fs::remove_file(b.join(pack)).unwrap();
    link(
        b,
        ".stapel/scratch/depends/.gitignore",
        &out.path().join("kept"),
    );
    blocked(
        b,
        &["depends"],
        ".stapel/scratch/depends/.gitignore",
        &out.path().join("kept"),
    );

    // `ticket.md` by `stapel places`.
    let repo = repo_with_ticket();
    let dir = repo.path();
    set_section(
        dir,
        "ABC-1",
        "Spec",
        &format!("### Frame\n\n**Problem.** The thing.\n\n{SPEC}"),
    );
    std::fs::write(dir.join("src.txt"), "x\n").unwrap();
    let out = outside(false);
    let ticket = dir.join(".stapel/tickets/ABC-1/ticket.md");
    std::fs::copy(&ticket, out.path().join("kept")).unwrap();
    link(dir, ".stapel/tickets/ABC-1/ticket.md", &out.path().join("kept"));
    blocked(
        dir,
        &["places", "ABC-1", "src.txt"],
        ".stapel/tickets/ABC-1/ticket.md",
        &out.path().join("kept"),
    );

    // `inbox.md`.
    let repo = repo_with_ticket();
    let dir = repo.path();
    let out = outside(false);
    link(dir, ".stapel/inbox.md", &out.path().join("kept"));
    blocked(dir, &["inbox"], ".stapel/inbox.md", &out.path().join("kept"));

    // `.claude` as a link, tracked, for `stapel new`: no worktree is made in the target.
    let repo = stapel_repo();
    let dir = repo.path();
    let out = outside(true);
    link(dir, ".claude", out.path());
    git_in(dir, &["config", "user.email", "test-user.invalid"]);
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    blocked(dir, &["new", "First"], ".claude", out.path());
    assert!(
        git_in(dir, &["branch", "--list", "ABC-1"]).trim().is_empty(),
        "a branch was made"
    );

    // A top folder reached through a link is written.
    let repo = repo_with_ticket();
    let dir = repo.path();
    std::fs::write(dir.join(".gitignore"), "/.stapel/tickets/*/page.md\n").unwrap();
    let holder = tempfile::tempdir().unwrap();
    let top = holder.path().join("top");
    symlink(dir, &top).unwrap();
    stapel(&top).args(["page", "ABC-1"]).assert().success();
    assert!(dir.join(".stapel/tickets/ABC-1/page.md").is_file());
}
