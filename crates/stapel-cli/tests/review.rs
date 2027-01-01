//! STP-24: `stapel review start KEY --round N` and its refusals (step 1).

mod common;

use common::{repo_with_ticket, snapshot, stapel, state_json};
use predicates::str::contains;
use std::path::Path;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(["-c", "user.email=none", "-c", "user.name=test-user"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap()
}

fn write_state(dir: &Path, key: &str, v: &serde_json::Value) {
    std::fs::write(
        dir.join(format!(".stapel/tickets/{key}/state.json")),
        serde_json::to_string_pretty(v).unwrap(),
    )
    .unwrap();
}

/// A ticket ABC-1 with a base commit and one later commit; the tree is clean.
fn built() -> tempfile::TempDir {
    let repo = repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Spec", SPEC_TWO);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "initial"]);
    let base = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let mut state = state_json(dir, "ABC-1");
    state["base"] = serde_json::json!(base);
    write_state(dir, "ABC-1", &state);
    std::fs::write(dir.join("code.txt"), "one\n").unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: code"]);
    repo
}

fn findings(dir: &Path, lines: &[&str]) {
    let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(dir.join(".stapel/tickets/ABC-1/findings.jsonl"), text).unwrap();
}

const ROUND_ONE: &str = r#"{"v":1,"stage":"code-review","round":"1","id":"R-1"}"#;

fn start(dir: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    stapel(dir).args(["review", "start"]).args(args).assert()
}

/// The command refuses with `code` and `text` after `stapel: `, and writes nothing.
fn refused(dir: &Path, args: &[&str], code: i32, text: &str) {
    let before = snapshot(dir);
    start(dir, args)
        .code(code)
        .stderr(format!("stapel: {text}\n"));
    assert_eq!(snapshot(dir), before, "{text}: files changed");
    no_review_folder(dir);
}

fn no_review_folder(dir: &Path) {
    assert!(
        !dir.join(".stapel/scratch/review").exists(),
        "a review folder was written"
    );
}

fn close(dir: &Path) {
    let mut state = state_json(dir, "ABC-1");
    state["closed"] =
        serde_json::json!({"by": "test-user", "at": "2026-10-19T10:00:00Z", "reason": "done"});
    write_state(dir, "ABC-1", &state);
}

#[test]
fn refuses_tickets() {
    let repo = built();
    let dir = repo.path();
    refused(
        dir,
        &["ABC-9", "--round", "1"],
        2,
        "no ticket ABC-9 in .stapel/tickets",
    );

    // The key is case-insensitive.
    start(dir, &["abc-1", "--round", "1"]).code(0);
    std::fs::remove_dir_all(dir.join(".stapel/scratch")).unwrap();

    let mut state = state_json(dir, "ABC-1");
    close(dir);
    refused(
        dir,
        &["ABC-1", "--round", "1"],
        2,
        "ticket ABC-1 is closed; it has no review round",
    );

    state.as_object_mut().unwrap().remove("schema_version");
    write_state(dir, "ABC-1", &state);
    refused(
        dir,
        &["ABC-1", "--round", "1"],
        1,
        "ticket ABC-1 is in the STP-1 format; it has no review pack",
    );
}

#[test]
fn refuses_a_dirty_tree() {
    let repo = built();
    let dir = repo.path();
    let run = |dir: &Path| start(dir, &["ABC-1", "--round", "1"]);
    let dirty =
        |path: &str| format!("uncommitted changes: {path}; commit them before a review round");
    let args = ["ABC-1", "--round", "1"];

    std::fs::write(dir.join("stray.txt"), "x").unwrap();
    refused(dir, &args, 2, &dirty("stray.txt"));
    std::fs::remove_file(dir.join("stray.txt")).unwrap();

    std::fs::write(dir.join("code.txt"), "two\n").unwrap();
    git(dir, &["add", "code.txt"]);
    refused(dir, &args, 2, &dirty("code.txt"));
    git(dir, &["restore", "--staged", "--worktree", "code.txt"]);

    let ticket = dir.join(".stapel/tickets/ABC-1/ticket.md");
    let text = std::fs::read_to_string(&ticket).unwrap();
    std::fs::write(&ticket, format!("{text}\nmore\n")).unwrap();
    refused(dir, &args, 2, &dirty(".stapel/tickets/ABC-1/ticket.md"));
    git(dir, &["restore", ".stapel/tickets/ABC-1/ticket.md"]);

    // Seven dirty paths: the text names the first five.
    for n in 1..=7 {
        std::fs::write(dir.join(format!("d{n}.txt")), "x").unwrap();
    }
    refused(
        dir,
        &args,
        2,
        &dirty("d1.txt, d2.txt, d3.txt, d4.txt, d5.txt"),
    );
    for n in 1..=7 {
        std::fs::remove_file(dir.join(format!("d{n}.txt"))).unwrap();
    }

    // An ignored file and a machine file do not count.
    std::fs::write(dir.join(".git/info/exclude"), "ignored.txt\n").unwrap();
    std::fs::write(dir.join("ignored.txt"), "x").unwrap();
    findings(dir, &[ROUND_ONE]);
    run(dir).code(0);
}

#[test]
fn refuses_bad_rounds() {
    let repo = built();
    let dir = repo.path();
    for round in ["0", "x", "-1"] {
        refused(
            dir,
            &["ABC-1", "--round", round],
            2,
            "--round must be a whole number of 1 or more, or merge",
        );
    }
    start(dir, &["ABC-1"]).code(2).stderr(contains("error:"));
    no_review_folder(dir);
}

#[test]
fn refuses_a_bad_base() {
    let repo = built();
    let dir = repo.path();
    let good = state_json(dir, "ABC-1");

    let mut state = good.clone();
    state.as_object_mut().unwrap().remove("base");
    write_state(dir, "ABC-1", &state);
    refused(
        dir,
        &["ABC-1", "--round", "1"],
        1,
        "state.json of ABC-1 has no base commit",
    );

    let bad = |base: &str| {
        format!(
            "state.json has base {base}, which is not a full commit id on the first-parent history of HEAD"
        )
    };
    let mut state = good.clone();
    let unknown = "0".repeat(40);
    state["base"] = serde_json::json!(unknown);
    write_state(dir, "ABC-1", &state);
    refused(dir, &["ABC-1", "--round", "1"], 1, &bad(&unknown));

    // A base that exists but lies off the first-parent history: the second parent of a merge.
    let first = good["base"].as_str().unwrap().to_string();
    let tree = git(dir, &["rev-parse", &format!("{first}^{{tree}}")])
        .trim()
        .to_string();
    let side = git(dir, &["commit-tree", &tree, "-p", &first, "-m", "side"])
        .trim()
        .to_string();
    git(dir, &["merge", "-q", "--no-ff", "-m", "merge", &side]);
    let mut state = good;
    state["base"] = serde_json::json!(side);
    write_state(dir, "ABC-1", &state);
    refused(dir, &["ABC-1", "--round", "1"], 1, &bad(&side));
}

#[test]
fn round_two_needs_round_one() {
    let repo = built();
    let dir = repo.path();
    let text = "stapel: round 2 needs the code review findings of round 1 in .stapel/tickets/ABC-1/findings.jsonl";
    let refuse = |dir: &Path| {
        start(dir, &["ABC-1", "--round", "2"])
            .code(2)
            .stderr(contains(text));
        no_review_folder(dir);
    };
    refuse(dir);
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"spec-review","round":"1","id":"S-1"}"#,
            r#"{"v":1,"stage":"step-drift","round":"1","id":"D-1"}"#,
        ],
    );
    refuse(dir);
    findings(
        dir,
        &[r#"{"v":1,"stage":"code-review","round":"2","id":"R-1"}"#],
    );
    refuse(dir);
    findings(dir, &[ROUND_ONE]);
    start(dir, &["ABC-1", "--round", "2"]).code(0);
}

#[test]
fn refusal_order() {
    let repo = built();
    let dir = repo.path();
    let good = state_json(dir, "ABC-1");
    std::fs::write(dir.join("stray.txt"), "x").unwrap();

    close(dir);
    refused(
        dir,
        &["ABC-1", "--round", "3"],
        2,
        "ticket ABC-1 is closed; it has no review round",
    );

    // Legacy and closed in one state.json, with a dirty tree and a bad round: legacy wins.
    let mut legacy = state_json(dir, "ABC-1");
    legacy.as_object_mut().unwrap().remove("schema_version");
    write_state(dir, "ABC-1", &legacy);
    refused(
        dir,
        &["ABC-1", "--round", "3"],
        1,
        "ticket ABC-1 is in the STP-1 format; it has no review pack",
    );

    std::fs::remove_file(dir.join("stray.txt")).unwrap();
    let mut state = good;
    let unknown = "0".repeat(40);
    state["base"] = serde_json::json!(unknown);
    write_state(dir, "ABC-1", &state);
    refused(
        dir,
        &["ABC-1", "--round", "2"],
        1,
        &format!(
            "state.json has base {unknown}, which is not a full commit id on the first-parent history of HEAD"
        ),
    );
}

#[test]
fn refusal_order_of_the_later_cases() {
    let repo = built();
    let dir = repo.path();
    let good = state_json(dir, "ABC-1");
    let dirty = "uncommitted changes: stray.txt; commit them before a review round";

    // An unknown key wins over a bad round.
    refused(
        dir,
        &["ABC-9", "--round", "3"],
        2,
        "no ticket ABC-9 in .stapel/tickets",
    );

    // A bad round wins over a dirty tree.
    std::fs::write(dir.join("stray.txt"), "x").unwrap();
    refused(
        dir,
        &["ABC-1", "--round", "0"],
        2,
        "--round must be a whole number of 1 or more, or merge",
    );

    // A dirty tree wins over a missing base and over a bad base.
    let mut no_base = good.clone();
    no_base.as_object_mut().unwrap().remove("base");
    write_state(dir, "ABC-1", &no_base);
    refused(dir, &["ABC-1", "--round", "1"], 2, dirty);

    let mut bad_base = good;
    bad_base["base"] = serde_json::json!("0".repeat(40));
    write_state(dir, "ABC-1", &bad_base);
    refused(dir, &["ABC-1", "--round", "1"], 2, dirty);
}

fn tree(dir: &Path, round: u32) -> std::path::PathBuf {
    dir.join(format!(".stapel/scratch/review/ABC-1-r{round}/tree"))
}

fn commit_all(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", message]);
}

#[test]
fn copies_head() {
    use std::os::unix::fs::PermissionsExt;
    let repo = built();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join("dir")).unwrap();
    std::fs::write(dir.join("a b.txt"), "spaced\n").unwrap();
    std::fs::write(dir.join("dir/é.rs"), "fn main() {}\n").unwrap();
    std::fs::write(dir.join("run.sh"), "#!/bin/sh\necho hi\n").unwrap();
    std::fs::set_permissions(dir.join("run.sh"), std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(dir.join("empty"), "").unwrap();
    std::fs::write(dir.join("gone.txt"), "x\n").unwrap();
    commit_all(dir, "more files");
    git(dir, &["rm", "-q", "gone.txt"]);
    git(dir, &["commit", "-q", "-m", "delete"]);

    start(dir, &["ABC-1", "--round", "1"]).code(0);
    let t = tree(dir, 1);
    assert_eq!(std::fs::read(t.join("a b.txt")).unwrap(), b"spaced\n");
    assert_eq!(std::fs::read(t.join("dir/é.rs")).unwrap(), b"fn main() {}\n");
    assert_eq!(std::fs::read(t.join("empty")).unwrap(), b"");
    assert_eq!(std::fs::read(t.join("code.txt")).unwrap(), b"one\n");
    let mode = std::fs::metadata(t.join("run.sh")).unwrap().permissions().mode();
    assert_eq!(mode & 0o111, 0o111, "the executable bit");
    assert!(!t.join(".git").exists());
    assert!(!t.join("gone.txt").exists());
}

#[test]
fn copy_ignores_autocrlf() {
    let repo = built();
    let dir = repo.path();
    common::git_config(dir, "core.autocrlf", "true");
    std::fs::write(dir.join("lf.txt"), "one\ntwo\n").unwrap();
    git(dir, &["-c", "core.autocrlf=false", "add", "-A"]);
    git(dir, &["commit", "-q", "-m", "lf"]);

    start(dir, &["ABC-1", "--round", "1"]).code(0);
    assert_eq!(
        std::fs::read(tree(dir, 1).join("lf.txt")).unwrap(),
        b"one\ntwo\n"
    );
}

#[test]
fn rerun_replaces_the_copy() {
    let repo = built();
    let dir = repo.path();
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    std::fs::write(tree(dir, 1).join("stray.txt"), "x").unwrap();
    std::fs::write(dir.join("new.txt"), "new\n").unwrap();
    commit_all(dir, "new");

    start(dir, &["ABC-1", "--round", "1"]).code(0);
    assert!(!tree(dir, 1).join("stray.txt").exists());
    assert_eq!(std::fs::read(tree(dir, 1).join("new.txt")).unwrap(), b"new\n");
}

#[test]
fn copy_keeps_the_index() {
    let repo = built();
    let dir = repo.path();
    let index = || std::fs::read(dir.join(".git/index")).unwrap();
    // `review start` may rewrite the generated Review block of `ticket.md`, and nothing else of it.
    let ticket = ".stapel/tickets/ABC-1/ticket.md";
    let state = || {
        let status: String = git(dir, &["status", "--porcelain"])
            .lines()
            .filter(|l| !l.ends_with(ticket))
            .map(|l| format!("{l}\n"))
            .collect();
        (status, git(dir, &["rev-parse", "HEAD"]))
    };
    let (before_index, before_state) = (index(), state());

    start(dir, &["ABC-1", "--round", "1"]).code(0);
    assert!(tree(dir, 1).join("code.txt").exists(), "the copy");
    assert!(index() == before_index, ".git/index changed");
    assert_eq!(state(), before_state);
    assert_eq!(
        common::without_review_block(&std::fs::read_to_string(dir.join(ticket)).unwrap()),
        common::without_review_block(&git(dir, &["show", &format!("HEAD:{ticket}")])),
    );
    assert!(!dir.join(".stapel/scratch/review/ABC-1-r1/index").exists());
    assert!(!tree(dir, 1).join("index").exists());
    assert_eq!(
        std::fs::read(dir.join(".stapel/scratch/review/.gitignore")).unwrap(),
        b"*\n"
    );
    assert!(
        !dir.join(".stapel/scratch/review/ABC-1-r1/.gitignore").exists(),
        "the round folder has a .gitignore of its own"
    );
}

#[test]
fn copy_needs_no_tar() {
    let repo = built();
    let dir = repo.path();
    let git_path = String::from_utf8(
        std::process::Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let only_git = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(git_path.trim(), only_git.path().join("git")).unwrap();

    stapel(dir)
        .env("PATH", only_git.path())
        .args(["review", "start", "ABC-1", "--round", "1"])
        .assert()
        .code(0);
    assert_eq!(std::fs::read(tree(dir, 1).join("code.txt")).unwrap(), b"one\n");
}

/// `stapel new` makes a branch and a worktree; this moves the new ticket into the checkout at
/// `dir` and drops the worktree and the branch, so a ticket here stands beside the others.
fn new_here(dir: &Path, title: &str) {
    let before: Vec<_> = std::fs::read_dir(dir.join(".stapel/tickets"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    stapel(dir).args(["new", title]).assert().success();
    let worktrees = dir.join(".claude/worktrees");
    for entry in std::fs::read_dir(&worktrees).unwrap() {
        let key = entry.unwrap().file_name();
        let wt = worktrees.join(&key);
        let folder = wt.join(".stapel/tickets").join(&key);
        if before.contains(&key) || !folder.is_dir() {
            continue;
        }
        std::fs::rename(&folder, dir.join(".stapel/tickets").join(&key)).unwrap();
        let git = |args: &[&str]| {
            let st = std::process::Command::new("git")
                .args(args)
                .current_dir(dir)
                .status()
                .unwrap();
            assert!(st.success(), "{args:?}");
        };
        git(&["worktree", "remove", "--force", wt.to_str().unwrap()]);
        git(&["branch", "-D", key.to_str().unwrap()]);
        commit_all(dir, "new ticket");
    }
}

#[test]
fn removes_old_copies() {
    let repo = built();
    let dir = repo.path();
    for title in ["Second", "Third"] {
        new_here(dir, title);
    }
    let mut state = state_json(dir, "ABC-2");
    state["closed"] =
        serde_json::json!({"by": "test-user", "at": "2026-10-19T10:00:00Z", "reason": "done"});
    write_state(dir, "ABC-2", &state);
    commit_all(dir, "more tickets");
    findings(dir, &[ROUND_ONE]);

    let review = dir.join(".stapel/scratch/review");
    for name in ["ABC-1-r1", "ABC-2-r1", "ABC-3-r1", "ABC-2-rx", "notes"] {
        std::fs::create_dir_all(review.join(name)).unwrap();
        std::fs::write(review.join(name).join("file"), "x").unwrap();
    }
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("keep"), "x").unwrap();
    std::os::unix::fs::symlink(outside.path(), review.join("ABC-2-r2")).unwrap();
    std::fs::write(review.join(".gitignore"), "*\n").unwrap();

    start(dir, &["ABC-1", "--round", "2"]).code(0);
    assert!(review.join("ABC-1-r2/tree/code.txt").exists());
    assert!(!review.join("ABC-1-r1").exists(), "another round of the ticket");
    assert!(!review.join("ABC-2-r1").exists(), "a closed ticket");
    assert!(
        review.join("ABC-2-r2").symlink_metadata().is_err(),
        "the symlink"
    );
    assert!(outside.path().join("keep").exists(), "the symlink target");
    assert!(review.join("ABC-3-r1/file").exists(), "an open ticket");
    assert!(review.join("ABC-2-rx/file").exists(), "not a round name");
    assert!(review.join("notes/file").exists(), "another name");
}

#[test]
fn copy_follows_attributes() {
    let repo = built();
    let dir = repo.path();
    std::fs::write(dir.join(".gitattributes"), "*.txt text eol=crlf\n").unwrap();
    std::fs::write(dir.join("a.txt"), "one\ntwo\n").unwrap();
    commit_all(dir, "attributes");
    assert_eq!(
        git(dir, &["cat-file", "blob", "HEAD:a.txt"]),
        "one\ntwo\n",
        "the blob has LF endings"
    );

    start(dir, &["ABC-1", "--round", "1"]).code(0);
    assert_eq!(
        std::fs::read(tree(dir, 1).join("a.txt")).unwrap(),
        b"one\r\ntwo\r\n"
    );
}

#[test]
fn copy_keeps_plain_modes() {
    use std::os::unix::fs::PermissionsExt;
    let repo = built();
    let dir = repo.path();
    std::fs::write(dir.join("plain.txt"), "plain\n").unwrap();
    std::fs::set_permissions(dir.join("plain.txt"), std::fs::Permissions::from_mode(0o644))
        .unwrap();
    std::os::unix::fs::symlink("code.txt", dir.join("link")).unwrap();
    commit_all(dir, "plain and link");
    let refs_before = git(dir, &["for-each-ref"]);

    start(dir, &["ABC-1", "--round", "1"]).code(0);
    let t = tree(dir, 1);
    let mode = std::fs::metadata(t.join("plain.txt")).unwrap().permissions().mode();
    assert_eq!(mode & 0o111, 0, "a plain file stays non-executable");
    let link = t.join("link");
    assert!(
        link.symlink_metadata().unwrap().file_type().is_symlink(),
        "a symlink stays a symlink"
    );
    assert_eq!(std::fs::read_link(&link).unwrap(), Path::new("code.txt"));
    assert_eq!(git(dir, &["for-each-ref"]), refs_before, "the refs");
}

#[test]
fn copy_is_searchable() {
    let repo = built();
    let dir = repo.path();
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    let ignore = dir.join(".stapel/scratch/review/.ignore");
    assert_eq!(std::fs::read_to_string(&ignore).unwrap(), "!*\n");
    let gitignore = dir.join(".stapel/scratch/review/.gitignore");
    assert_eq!(std::fs::read_to_string(&gitignore).unwrap(), "*\n");
    let rg = std::process::Command::new("rg").arg("--version").output();
    if rg.is_ok_and(|o| o.status.success()) {
        let out = std::process::Command::new("rg")
            .args(["-l", "one"])
            .arg(tree(dir, 1))
            .output()
            .unwrap();
        let listed = String::from_utf8_lossy(&out.stdout);
        assert!(listed.contains("code.txt"), "{listed}");
    }
}

#[test]
fn removes_old_copies_edges() {
    let repo = built();
    let dir = repo.path();
    new_here(dir, "Second");
    let odd = dir.join(".stapel/tickets/AB-r1-1");
    std::fs::create_dir_all(&odd).unwrap();
    for entry in std::fs::read_dir(dir.join(".stapel/tickets/ABC-2")).unwrap() {
        let path = entry.unwrap().path();
        std::fs::copy(&path, odd.join(path.file_name().unwrap())).unwrap();
    }
    let mut state = state_json(dir, "AB-r1-1");
    state["key"] = serde_json::json!("AB-r1-1");
    write_state(dir, "AB-r1-1", &state);
    commit_all(dir, "more tickets");

    let review = dir.join(".stapel/scratch/review");
    for name in ["ABC-1-r02", "AB-r1-1", "ABC-1-r1"] {
        std::fs::create_dir_all(review.join(name)).unwrap();
        std::fs::write(review.join(name).join("file"), "x").unwrap();
    }
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("keep"), "x").unwrap();
    std::os::unix::fs::symlink(outside.path(), review.join("ABC-1-r3")).unwrap();
    std::fs::write(review.join(".gitignore"), "*\n").unwrap();

    start(dir, &["ABC-1", "--round", "1"]).code(0);
    assert!(review.join("ABC-1-r1/tree/code.txt").exists(), "the current round");
    assert!(!review.join("ABC-1-r1/file").exists(), "the current folder is replaced");
    assert!(
        review.join("ABC-1-r3").symlink_metadata().is_err(),
        "the symlink"
    );
    assert!(outside.path().join("keep").exists(), "the symlink target");
    assert!(!review.join("ABC-1-r02").exists(), "a whole number");
    assert!(review.join("AB-r1-1/file").exists(), "an open ticket with -r in its key");
}

const SPEC_TWO: &str = "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
| AC-1 | first criterion | `t::a` |\n| AC-2 | second criterion | `t::b` |\n\n**Guarantees**\n\n- A widget stays whole.";

/// Like `built()`, with a Spec of two criteria and an extra tracked `files` before the base.
fn built_with_spec(files: &[(&str, &str)]) -> tempfile::TempDir {
    let repo = repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Spec", SPEC_TWO);
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
    }
    commit_all(dir, "initial");
    let base = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let mut state = state_json(dir, "ABC-1");
    state["base"] = serde_json::json!(base);
    write_state(dir, "ABC-1", &state);
    std::fs::write(dir.join("code.txt"), "one\n").unwrap();
    commit_all(dir, "ABC-1 step 1 GREEN: code");
    repo
}

/// `pack.md` of a round with the base and HEAD commits replaced by `<base>` and `<head>`.
fn pack_of(dir: &Path, round: u32) -> String {
    let base = state_json(dir, "ABC-1")["base"].as_str().unwrap().to_string();
    let head = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let text = std::fs::read_to_string(
        dir.join(format!(".stapel/scratch/review/ABC-1-r{round}/pack.md")),
    )
    .unwrap();
    text.replace(&base, "<base>").replace(&head, "<head>")
}

fn golden(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden").join(name);
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn pack_of_round_one() {
    assert!(golden("review_pack_r1.md").contains("## Spec"), "the golden file holds the Spec section");
    let repo = built_with_spec(&[]);
    let dir = repo.path();
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    assert_eq!(pack_of(dir, 1), golden("review_pack_r1.md"));
}

#[test]
fn diff_file() {
    let repo = built_with_spec(&[("old.txt", "a\nb\nc\nd\n")]);
    let dir = repo.path();
    git(dir, &["mv", "old.txt", "é.txt"]);
    commit_all(dir, "rename");
    for (key, value) in [
        ("diff.external", "echo external"),
        ("color.diff", "always"),
        ("diff.noprefix", "true"),
        ("diff.renames", "false"),
        ("core.quotepath", "true"),
    ] {
        common::git_config(dir, key, value);
    }
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    for key in [
        "diff.external",
        "color.diff",
        "diff.noprefix",
        "diff.renames",
        "core.quotepath",
    ] {
        git(dir, &["config", "--unset", key]);
    }
    let base = state_json(dir, "ABC-1")["base"].as_str().unwrap().to_string();
    let range = format!("{base}..HEAD");
    let expected = git(
        dir,
        &[
            "-c",
            "core.quotepath=false",
            "diff",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--find-renames",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            &range,
        ],
    );
    assert!(expected.contains("rename to é.txt"), "{expected}");
    let written =
        std::fs::read_to_string(dir.join(".stapel/scratch/review/ABC-1-r1/diff.patch")).unwrap();
    assert_eq!(written, expected);
}

#[test]
fn pack_of_round_two() {
    assert!(golden("review_pack_r2.md").contains("## Spec"), "the golden file holds the Spec section");
    let repo = built_with_spec(&[]);
    let dir = repo.path();
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-1","severity":"HIGH","claim":"first claim"}"#,
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-2","severity":"LOW","claim":"second claim"}"#,
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-3","severity":"HIGH","claim":"third claim"}"#,
            r#"{"v":1,"stage":"step-drift","round":"1","id":"R-4","severity":"HIGH","claim":"fourth claim"}"#,
            r#"{"v":1,"kind":"triage","id":"R-1","fate":"patch","verdict":"medium"}"#,
            r#"{"v":1,"kind":"triage","id":"R-2","fate":"defer"}"#,
            r#"{"v":1,"kind":"triage","id":"R-3","fate":"patch"}"#,
            r#"{"v":1,"kind":"triage","id":"R-4","fate":"patch"}"#,
            r#"{"v":1,"kind":"triage","id":"R-3","fate":"patch","verdict":"false"}"#,
        ],
    );
    start(dir, &["ABC-1", "--round", "2"]).code(0);
    assert_eq!(pack_of(dir, 2), golden("review_pack_r2.md"));

    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-2","severity":"LOW","claim":"second claim"}"#,
            r#"{"v":1,"kind":"triage","id":"R-2","fate":"defer"}"#,
        ],
    );
    start(dir, &["ABC-1", "--round", "2"]).code(0);
    let pack = pack_of(dir, 2);
    assert!(pack.contains("\n- none\n"), "{pack}");
    assert!(!pack.contains("R-2"), "{pack}");
}

#[test]
fn pack_flattens_a_claim() {
    let repo = built_with_spec(&[]);
    let dir = repo.path();
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-1","severity":"MEDIUM","claim":"a\nb\r\nc"}"#,
            r#"{"v":1,"kind":"triage","id":"R-1","fate":"patch"}"#,
        ],
    );
    start(dir, &["ABC-1", "--round", "2"]).code(0);
    let pack = pack_of(dir, 2);
    assert!(pack.contains("\n- R-1 (MEDIUM): a b c\n"), "{pack}");
}

#[test]
fn pack_stat_and_order() {
    let repo = built_with_spec(&[]);
    let dir = repo.path();
    let long = format!("{}.txt", "p".repeat(86));
    assert_eq!(long.len(), 90);
    std::fs::write(dir.join(&long), "x\n").unwrap();
    let many: String = (0..60).map(|i| format!("line {i}\n")).collect();
    std::fs::write(dir.join("many.txt"), many).unwrap();
    commit_all(dir, "more files");
    // The file order of the findings is R-5 then R-2.
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-5","severity":"HIGH","claim":"five claim"}"#,
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-2","severity":"LOW","claim":"two claim"}"#,
            r#"{"v":1,"kind":"triage","id":"R-2","fate":"patch"}"#,
            r#"{"v":1,"kind":"triage","id":"R-5","fate":"patch"}"#,
        ],
    );
    start(dir, &["ABC-1", "--round", "2"]).code(0);
    let base = state_json(dir, "ABC-1")["base"].as_str().unwrap().to_string();
    let range = format!("{base}..HEAD");
    let stat = git(
        dir,
        &[
            "-c",
            "core.quotepath=false",
            "diff",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--find-renames",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            "--stat=120",
            "--stat-graph-width=20",
            &range,
        ],
    );
    assert!(stat.contains(&long), "{stat}");
    let pack = std::fs::read_to_string(dir.join(".stapel/scratch/review/ABC-1-r2/pack.md")).unwrap();
    for line in stat.lines() {
        assert!(pack.contains(&format!("{line}\n")), "stat line {line:?} not in\n{pack}");
    }
    let five = pack.find("- R-5 (HIGH): five claim").expect(&pack);
    let two = pack.find("- R-2 (LOW): two claim").expect(&pack);
    assert!(five < two, "file order: {pack}");
    let mtime = |name: &str| {
        std::fs::metadata(dir.join(".stapel/scratch/review/ABC-1-r2").join(name))
            .unwrap()
            .modified()
            .unwrap()
    };
    assert!(mtime("pack.md") >= mtime("diff.patch"), "pack.md written before diff.patch");
}

/// The stdout of `review start ABC-1 --round 1` for a ticket with this Frame text and Plan text.
fn reviewer_output(frame: &str, plan: &str) -> String {
    let repo = built_with_spec(&[]);
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Description", &format!("### Frame\n\n{frame}"));
    common::set_section(dir, "ABC-1", "Plan", plan);
    commit_all(dir, "frame");
    let out = start(dir, &["ABC-1", "--round", "1"]).code(0).get_output().clone();
    let head = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    String::from_utf8(out.stdout).unwrap().replace(&head[..12], "<head12>")
}

#[test]
fn reviewers_by_route_and_tags() {
    let top = "copy: .stapel/scratch/review/ABC-1-r1/tree (HEAD <head12>)\n\
               pack: .stapel/scratch/review/ABC-1-r1/pack.md\n";
    let one = format!(
        "{top}reviewer: stapel-reviewer, model claude-sonnet-5-5 (role reviewer)\n"
    );
    let three = format!(
        "{one}reviewer: stapel-external-reviewer, model claude-opus-5-5 (role external)\n\
         reviewer: stapel-drift, model claude-sonnet-5-5 (role drift), on the whole ticket\n"
    );
    let full = "Route: full, auto.";
    assert_eq!(reviewer_output("**Problem.** none.", full), one);
    assert_eq!(
        reviewer_output("**Risk tags:** `unknown`, `Data`.\n", full),
        one
    );
    assert_eq!(
        reviewer_output("**Risk tags:** `interface` (a new\ncommand).\n", full),
        three
    );
    assert_eq!(
        reviewer_output("**Risk tags:** `security` and\nthe `interface`.\n", full),
        three
    );
    assert_eq!(reviewer_output("**Risk tags:** guard only.\n", full), one);
    assert_eq!(
        reviewer_output("**Risk tags:** `data`.\n", "Route: light, pinned."),
        one
    );
    assert_eq!(
        reviewer_output("**Risk tags:** none.\n**Non-goals.** a `data` change.\n", full),
        one
    );
}

#[test]
fn reviewer_without_a_model() {
    let repo = built_with_spec(&[]);
    let dir = repo.path();
    common::set_section(
        dir,
        "ABC-1",
        "Description",
        "### Frame\n\n**Risk tags:** `data`.\n",
    );
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let kept: String = text
        .lines()
        .filter(|l| !l.starts_with("external"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(text, kept);
    std::fs::write(&toml, kept).unwrap();
    commit_all(dir, "no external model");
    let out = start(dir, &["ABC-1", "--round", "1"]).code(0).get_output().clone();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 5, "{stdout}");
    assert_eq!(lines[3], "reviewer: stapel-external-reviewer, no model (role external)");
    assert!(lines[2].ends_with("(role reviewer)"), "{stdout}");
    assert!(lines[4].ends_with("(role drift), on the whole ticket"), "{stdout}");
}

#[test]
fn refuses_a_ticket_without_criteria() {
    let text = "the Spec of ABC-1 has no criteria; a review pack needs them";
    let rewrite = |dir: &Path, f: &dyn Fn(&str) -> String| {
        let path = dir.join(".stapel/tickets/ABC-1/ticket.md");
        let old = std::fs::read_to_string(&path).unwrap();
        let new = f(&old);
        assert_ne!(old, new);
        std::fs::write(&path, new).unwrap();
        commit_all(dir, "edit the ticket");
    };
    let original = |dir: &Path| {
        std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/ticket.md")).unwrap()
    };

    let repo = built();
    let dir = repo.path();
    let good = original(dir);

    // No Spec section.
    rewrite(dir, &|t| t.replace("## Spec\n", "## Notes\n"));
    refused(dir, &["ABC-1", "--round", "1"], 2, text);

    // Two Spec sections.
    rewrite(dir, &|_| format!("{good}\n## Spec\n\n{SPEC_TWO}\n"));
    refused(dir, &["ABC-1", "--round", "1"], 2, text);

    // A Spec without an AC row.
    rewrite(dir, &|_| good.replace(SPEC_TWO, "The spec."));
    refused(dir, &["ABC-1", "--round", "1"], 2, text);

    // The other refusals come first: a dirty tree and round 2 without round 1.
    refused(
        dir,
        &["ABC-1", "--round", "2"],
        2,
        "round 2 needs the code review findings of round 1 in .stapel/tickets/ABC-1/findings.jsonl",
    );
    std::fs::write(dir.join("stray.txt"), "x").unwrap();
    refused(
        dir,
        &["ABC-1", "--round", "1"],
        2,
        "uncommitted changes: stray.txt; commit them before a review round",
    );
}

#[test]
fn tags_paragraph_ends() {
    let full = "Route: full, auto.";
    let reviewers = |frame: &str| {
        reviewer_output(frame, full)
            .lines()
            .filter(|l| l.starts_with("reviewer:"))
            .count()
    };
    // The paragraph ends at a blank line.
    assert_eq!(
        reviewers("**Risk tags:** none.\n\nThe `interface` changes.\n"),
        1
    );
    // The paragraph ends at a line that starts with `#`.
    assert_eq!(
        reviewers("**Risk tags:** none.\n### Decisions `interface`\n"),
        1
    );
    // A tag alone in the paragraph.
    for tag in ["data", "guard", "migration"] {
        assert_eq!(reviewers(&format!("**Risk tags:** `{tag}`.\n")), 3, "{tag}");
    }
}

const TICKET_PATH: &str = ".stapel/tickets/ABC-1/ticket.md";

/// A confirmed ticket ABC-1 whose one step has its RED and GREEN committed; the tree is clean and
/// `next` names the code review.
fn after_the_steps() -> tempfile::TempDir {
    let repo = repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Description", "### Frame\n\nThe problem.");
    common::set_section(dir, "ABC-1", "Spec", SPEC_TWO);
    common::set_section(dir, "ABC-1", "Plan", "Route: full, auto.\n\n1. One (AC-1).");
    for id in ["spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", id]).assert().success();
    }
    commit_all(dir, "initial");
    std::fs::create_dir_all(dir.join("crates/tiny/tests")).unwrap();
    std::fs::write(dir.join("crates/tiny/tests/t1.rs"), "#[test]\nfn t() {}\n").unwrap();
    commit_all(dir, "ABC-1 step 1 RED: test");
    std::fs::create_dir_all(dir.join("crates/tiny/src")).unwrap();
    std::fs::write(dir.join("crates/tiny/src/lib.rs"), "// one\n").unwrap();
    commit_all(dir, "ABC-1 step 1 GREEN: code");
    repo
}

/// The action line of `stapel next`.
fn next_line(dir: &Path) -> String {
    let out = stapel(dir).arg("next").assert().code(0).get_output().stdout.clone();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().filter(|l| l.starts_with("next: ")).collect();
    assert_eq!(lines.len(), 1, "one action line in: {text}");
    lines[0].to_string()
}

/// A `pack.md` of `round`, with the folder ignored as `review start` leaves it.
fn pack_file(dir: &Path, round: u32) {
    let review = dir.join(".stapel/scratch/review");
    std::fs::create_dir_all(review.join(format!("ABC-1-r{round}"))).unwrap();
    std::fs::write(review.join(".gitignore"), "*\n").unwrap();
    std::fs::write(review.join(format!("ABC-1-r{round}/pack.md")), "pack\n").unwrap();
}

#[test]
fn next_names_round_one() {
    let repo = after_the_steps();
    let dir = repo.path();
    let round_one = "next: code-review — stapel review start ABC-1 --round 1";
    assert_eq!(next_line(dir), round_one);

    let out = stapel(dir).args(["next", "--json"]).assert().code(0).get_output().stdout.clone();
    let json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(json["action"], "code-review");
    assert_eq!(json["command"], "stapel review start ABC-1 --round 1");
    assert!(json["path"].is_null(), "{json}");

    // Findings of other stages and rounds do not move the round.
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"spec-review","round":"1","id":"S-1"}"#,
            r#"{"v":1,"stage":"step-drift","round":"1","id":"D-1"}"#,
        ],
    );
    assert_eq!(next_line(dir), round_one);
}

#[test]
fn next_names_round_two() {
    let repo = after_the_steps();
    let dir = repo.path();
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-1","severity":"MEDIUM","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"R-1","fate":"patch"}"#,
        ],
    );
    assert_eq!(
        next_line(dir),
        "next: code-review — stapel review start ABC-1 --round 2"
    );
    let out = stapel(dir).args(["next", "--json"]).assert().code(0).get_output().stdout.clone();
    let json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(json["command"], "stapel review start ABC-1 --round 2");

    // A round written as a number counts as a whole round.
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":1,"id":"R-1","severity":"MEDIUM","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"R-1","fate":"patch"}"#,
        ],
    );
    assert_eq!(
        next_line(dir),
        "next: code-review — stapel review start ABC-1 --round 2"
    );
}

#[test]
fn next_after_the_rounds() {
    let repo = after_the_steps();
    let dir = repo.path();
    let path_line = format!("next: code-review — {TICKET_PATH}");

    // Round 1 findings that are all `defer`.
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-1","severity":"LOW","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"R-1","fate":"defer"}"#,
        ],
    );
    assert_eq!(next_line(dir), path_line);

    // A round 2 finding: the rounds are over.
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-1","severity":"LOW","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"R-1","fate":"patch"}"#,
            r#"{"v":1,"stage":"code-review","round":"2","id":"R-2","severity":"LOW","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"R-2","fate":"defer"}"#,
        ],
    );
    assert_eq!(next_line(dir), path_line);

    // A round 1 `patch` finding with the verdict `false` is no patch finding.
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-1","severity":"HIGH","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"R-1","fate":"patch"}"#,
            r#"{"v":1,"kind":"triage","id":"R-1","fate":"patch","verdict":"false"}"#,
        ],
    );
    assert_eq!(next_line(dir), path_line);

    // A patch finding of another stage or a round that is not whole is not counted.
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"step-drift","round":"1","id":"D-1","severity":"LOW","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"D-1","fate":"patch"}"#,
            r#"{"v":1,"stage":"code-review","round":"1.5","id":"R-3","severity":"LOW","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"R-3","fate":"patch"}"#,
        ],
    );
    assert_eq!(
        next_line(dir),
        "next: code-review — stapel review start ABC-1 --round 1"
    );

    // The Review section written: the Summary is next.
    findings(dir, &[]);
    common::set_section(dir, "ABC-1", "Review", "Reviewed: no findings.");
    commit_all(dir, "ABC-1: review");
    assert_eq!(next_line(dir), format!("next: write-summary — {TICKET_PATH}"));
}

#[test]
fn next_after_a_clean_round() {
    let path_line = format!("next: code-review — {TICKET_PATH}");

    // No findings and a pack of round 1: the round ran and found nothing.
    let repo = after_the_steps();
    let dir = repo.path();
    pack_file(dir, 1);
    assert_eq!(next_line(dir), path_line);

    // A round 1 `patch` finding and a pack of round 2.
    let repo = after_the_steps();
    let dir = repo.path();
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-1","severity":"MEDIUM","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"R-1","fate":"patch"}"#,
        ],
    );
    pack_file(dir, 1);
    assert_eq!(
        next_line(dir),
        "next: code-review — stapel review start ABC-1 --round 2"
    );
    pack_file(dir, 2);
    assert_eq!(next_line(dir), path_line);
}

#[test]
fn next_counts_only_real_rounds() {
    let path_line = format!("next: code-review — {TICKET_PATH}");
    let review_file = |dir: &Path, folder: &str, name: &str| {
        let review = dir.join(".stapel/scratch/review");
        std::fs::create_dir_all(review.join(folder)).unwrap();
        std::fs::write(review.join(".gitignore"), "*\n").unwrap();
        std::fs::write(review.join(folder).join(name), "x\n").unwrap();
    };

    // A whole round 1 finding triaged `defer` beside patch findings of other stages and rounds.
    let repo = after_the_steps();
    let dir = repo.path();
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-1","severity":"LOW","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"R-1","fate":"defer"}"#,
            r#"{"v":1,"stage":"step-drift","round":"1","id":"D-1","severity":"LOW","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"D-1","fate":"patch"}"#,
        ],
    );
    assert_eq!(next_line(dir), path_line);
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-1","severity":"LOW","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"R-1","fate":"defer"}"#,
            r#"{"v":1,"stage":"step-drift","round":"1","id":"D-1","severity":"LOW","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"D-1","fate":"patch"}"#,
            r#"{"v":1,"stage":"code-review","round":"1.5","id":"R-3","severity":"LOW","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"R-3","fate":"patch"}"#,
        ],
    );
    assert_eq!(next_line(dir), path_line);

    // Folders that are not the pack of round 2 of this ticket do not close round 2.
    let repo = after_the_steps();
    let dir = repo.path();
    findings(
        dir,
        &[
            r#"{"v":1,"stage":"code-review","round":"1","id":"R-1","severity":"MEDIUM","claim":"c"}"#,
            r#"{"v":1,"kind":"triage","id":"R-1","fate":"patch"}"#,
        ],
    );
    let round_two = "next: code-review — stapel review start ABC-1 --round 2";
    review_file(dir, "ABC-1-r2", "diff.patch");
    assert_eq!(next_line(dir), round_two);
    review_file(dir, "ABC-12-r2", "pack.md");
    assert_eq!(next_line(dir), round_two);
    review_file(dir, "ABC-1-r01", "pack.md");
    assert_eq!(next_line(dir), round_two);
}

#[test]
fn refusals_write_nothing() {
    let repo = built();
    let dir = repo.path();
    let before = snapshot(dir);
    let ignores = |dir: &Path| {
        [".gitignore", ".ignore", ".stapel/scratch/.gitignore"]
            .iter()
            .map(|p| dir.join(p).exists())
            .collect::<Vec<_>>()
    };
    let ignores_before = ignores(dir);
    // Round 2 without round 1 findings.
    start(dir, &["ABC-1", "--round", "2"]).code(2);
    refused(
        dir,
        &["ABC-1", "--round", "x"],
        2,
        "--round must be a whole number of 1 or more, or merge",
    );
    start(dir, &["ABC-1"]).code(2).stderr(contains("error:"));
    assert_eq!(snapshot(dir), before, "a refusal changed files");
    assert_eq!(ignores(dir), ignores_before, "an ignore file was written");
    no_review_folder(dir);
}

#[test]
fn any_round_number() {
    let repo = built();
    let dir = repo.path();
    let pack = |n: u64| {
        std::fs::read_to_string(dir.join(format!(".stapel/scratch/review/ABC-1-r{n}/pack.md")))
            .unwrap()
    };
    let finding = |round: u64, id: &str, claim: &str| {
        format!(
            r#"{{"v":1,"stage":"code-review","round":"{round}","id":"{id}","severity":"HIGH","claim":"{claim}"}}"#
        )
    };
    let patch = |id: &str| format!(r#"{{"v":1,"kind":"triage","id":"{id}","fate":"patch"}}"#);

    // Round 3 after round 2 findings: the pack carries the patch findings of round 2 only.
    let lines = [
        finding(1, "R-1", "first round claim"),
        patch("R-1"),
        finding(2, "R-2", "second round claim"),
        patch("R-2"),
        finding(2, "R-3", "deferred claim"),
        r#"{"v":1,"kind":"triage","id":"R-3","fate":"defer"}"#.to_string(),
    ];
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    findings(dir, &refs);
    start(dir, &["ABC-1", "--round", "3"]).code(0);
    let text = pack(3);
    assert!(text.contains("# Review pack ABC-1, round 3"), "{text}");
    assert!(text.contains("## Findings of round 2 with the fate patch\n"), "{text}");
    assert!(text.contains("\n- R-2 (HIGH): second round claim\n"), "{text}");
    assert!(!text.contains("R-1"), "{text}");
    assert!(!text.contains("R-3"), "{text}");

    // Round 7 after round 6; the other round folders go.
    let lines = [finding(6, "R-9", "sixth round claim"), patch("R-9")];
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    findings(dir, &refs);
    start(dir, &["ABC-1", "--round", "7"]).code(0);
    let text = pack(7);
    assert!(text.contains("## Findings of round 6 with the fate patch\n"), "{text}");
    assert!(text.contains("\n- R-9 (HIGH): sixth round claim\n"), "{text}");
    assert!(!dir.join(".stapel/scratch/review/ABC-1-r3").exists());

    // The largest u64 is a round.
    let max = u64::MAX;
    let lines = [finding(max - 1, "R-8", "late claim"), patch("R-8")];
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    findings(dir, &refs);
    start(dir, &["ABC-1", "--round", &max.to_string()]).code(0);

    std::fs::remove_dir_all(dir.join(".stapel/scratch")).unwrap();
    for round in ["0", "-1", "x", "1.5", "18446744073709551616"] {
        refused(
            dir,
            &["ABC-1", "--round", round],
            2,
            "--round must be a whole number of 1 or more, or merge",
        );
    }
}

#[test]
fn a_round_needs_the_previous_round() {
    let repo = built();
    let dir = repo.path();
    let text = |n: u64| {
        format!(
            "round {n} needs the code review findings of round {} in .stapel/tickets/ABC-1/findings.jsonl",
            n - 1
        )
    };
    refused(dir, &["ABC-1", "--round", "3"], 2, &text(3));

    // Round 1 findings do not serve round 3.
    findings(dir, &[ROUND_ONE]);
    refused(dir, &["ABC-1", "--round", "3"], 2, &text(3));
    refused(dir, &["ABC-1", "--round", "4"], 2, &text(4));

    // A finding of another stage does not serve it either.
    findings(
        dir,
        &[r#"{"v":1,"stage":"step-drift","round":"2","id":"D-1"}"#],
    );
    refused(dir, &["ABC-1", "--round", "3"], 2, &text(3));

    findings(
        dir,
        &[r#"{"v":1,"stage":"code-review","round":"2","id":"R-2"}"#],
    );
    start(dir, &["ABC-1", "--round", "3"]).code(0);
}

#[test]
fn pack_base_after_a_main_merge() {
    let repo = built_with_spec(&[]);
    let dir = repo.path();
    let main = git(dir, &["branch", "--show-current"]).trim().to_string();
    let ticket_base = state_json(dir, "ABC-1")["base"].as_str().unwrap().to_string();
    git(dir, &["checkout", "-q", "-b", "work"]);
    git(dir, &["checkout", "-q", &main]);
    std::fs::write(dir.join("other.txt"), "other\n").unwrap();
    commit_all(dir, "a later main commit");
    let pack_base = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    git(dir, &["checkout", "-q", "work"]);
    std::fs::write(dir.join("mine.txt"), "mine\n").unwrap();
    commit_all(dir, "ABC-1 step 2 GREEN: mine");
    git(dir, &["merge", "-q", "--no-edit", &main]);
    let read = |name: &str| {
        std::fs::read_to_string(dir.join(format!(".stapel/scratch/review/ABC-1-r1/{name}")))
            .unwrap()
    };

    // No base branch in state.json: the ticket base, no `ticket base` line.
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    let pack = read("pack.md");
    assert!(pack.contains(&format!("\n- base: {ticket_base}\n")), "{pack}");
    assert!(!pack.contains("ticket base"), "{pack}");
    assert!(read("diff.patch").contains("other.txt"));

    // A base branch that does not exist: the same.
    let mut state = state_json(dir, "ABC-1");
    state["base_branch"] = serde_json::json!("gone");
    write_state(dir, "ABC-1", &state);
    commit_all(dir, "state with a missing base branch");
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    let pack = read("pack.md");
    assert!(pack.contains(&format!("\n- base: {ticket_base}\n")), "{pack}");
    assert!(!pack.contains("ticket base"), "{pack}");

    // The base branch after a merge of main: the merge base, and both base lines.
    state["base_branch"] = serde_json::json!(main);
    write_state(dir, "ABC-1", &state);
    commit_all(dir, "state with the base branch");
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    let pack = read("pack.md");
    assert!(pack.contains(&format!("\n- base: {pack_base}\n")), "{pack}");
    assert!(pack.contains(&format!("\n- ticket base: {ticket_base}\n")), "{pack}");
    let patch = read("diff.patch");
    assert!(patch.contains("mine.txt"), "{patch}");
    assert!(!patch.contains("other.txt"), "{patch}");
    assert!(pack.contains("mine.txt"), "{pack}");
    assert!(!pack.contains("other.txt"), "{pack}");
}

// STP-42 AC-7 (DR1-3): a base branch whose merge base is the ticket base, and one with no common
// history, both give the ticket base on one base line and no `ticket base` line.
#[test]
fn pack_base_edges() {
    let repo = built_with_spec(&[]);
    let dir = repo.path();
    let ticket_base = state_json(dir, "ABC-1")["base"].as_str().unwrap().to_string();
    let sibling = git(
        dir,
        &[
            "commit-tree",
            &format!("{ticket_base}^{{tree}}"),
            "-p",
            &ticket_base,
            "-m",
            "a sibling commit",
        ],
    )
    .trim()
    .to_string();
    git(dir, &["branch", "sibling", &sibling]);
    let unrelated = git(dir, &["commit-tree", "HEAD^{tree}", "-m", "a root commit"])
        .trim()
        .to_string();
    git(dir, &["branch", "unrelated", &unrelated]);
    let read = |name: &str| {
        std::fs::read_to_string(dir.join(format!(".stapel/scratch/review/ABC-1-r1/{name}")))
            .unwrap()
    };

    let mut state = state_json(dir, "ABC-1");
    for branch in ["sibling", "unrelated"] {
        state["base_branch"] = serde_json::json!(branch);
        write_state(dir, "ABC-1", &state);
        commit_all(dir, &format!("state with base branch {branch}"));
        start(dir, &["ABC-1", "--round", "1"]).code(0);
        let pack = read("pack.md");
        assert!(
            pack.contains(&format!("\n- base: {ticket_base}\n")),
            "{branch}: {pack}"
        );
        assert_eq!(pack.matches("- base:").count(), 1, "{branch}: {pack}");
        assert!(!pack.contains("ticket base"), "{branch}: {pack}");
        let patch = read("diff.patch");
        assert!(patch.contains("code.txt"), "{branch}: {patch}");
    }
}

#[test]
fn pack_lists_open_patches() {
    let repo = built();
    let dir = repo.path();
    let pack = |n: u64| {
        std::fs::read_to_string(dir.join(format!(".stapel/scratch/review/ABC-1-r{n}/pack.md")))
            .unwrap()
    };
    let finding = |round: &str, id: &str, claim: &str| {
        format!(
            r#"{{"v":1,"stage":"code-review","round":"{round}","id":"{id}","severity":"HIGH","claim":"{claim}"}}"#
        )
    };
    let triage = |id: &str| format!(r#"{{"v":1,"kind":"triage","id":"{id}","fate":"patch"}}"#);

    // The finding of a merge round after a clean round 1: the pack of round 2 lists it.
    let lines = [
        finding("1", "R-1", "clean"),
        r#"{"v":1,"stage":"code-review","round":"1","id":"R-0","severity":"LOW","claim":"low"}"#
            .to_string(),
        finding("merge:abc1234", "M-1", "merge claim"),
        triage("M-1"),
    ];
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    findings(dir, &refs);
    start(dir, &["ABC-1", "--round", "2"]).code(0);
    let text = pack(2);
    assert!(text.contains("## Findings of round 1 with the fate patch\n"), "{text}");
    assert!(
        text.contains("\n- M-1 (HIGH, round merge:abc1234): merge claim\n"),
        "{text}"
    );
    assert!(!text.contains("\n- none\n"), "{text}");

    // Round 1 is due after merge records only: its pack lists the open patch too.
    let lines = [finding("merge:abc1234", "M-1", "merge claim"), triage("M-1")];
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    findings(dir, &refs);
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    let text = pack(1);
    assert!(
        text.contains("\n- M-1 (HIGH, round merge:abc1234): merge claim\n"),
        "{text}"
    );

    // A patch of round 1 decided after round 2: the pack of round 3 lists it with its round, once.
    let lines = [
        finding("1", "R-1", "old claim"),
        r#"{"v":1,"kind":"triage","id":"R-1","fate":"defer"}"#.to_string(),
        r#"{"v":1,"stage":"code-review","round":"2","id":"R-2","severity":"LOW","claim":"two"}"#
            .to_string(),
        triage("R-1"),
    ];
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    findings(dir, &refs);
    start(dir, &["ABC-1", "--round", "3"]).code(0);
    let text = pack(3);
    assert!(text.contains("## Findings of round 2 with the fate patch\n"), "{text}");
    assert!(text.contains("\n- R-1 (HIGH, round 1): old claim\n"), "{text}");
    assert_eq!(text.matches("R-1").count(), 1, "{text}");

    // A finding that round N-1 lists is not listed twice.
    let lines = [finding("1", "R-1", "one claim"), triage("R-1")];
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    findings(dir, &refs);
    start(dir, &["ABC-1", "--round", "2"]).code(0);
    let text = pack(2);
    assert!(text.contains("\n- R-1 (HIGH): one claim\n"), "{text}");
    assert_eq!(text.matches("R-1").count(), 1, "{text}");
}

const REFACTOR_FRAME: &str = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                              **Kind:** refactor\n\n**Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                              **Promise (closed list).** One item.\n\n**Size.** Small.";

/// A file of 21 tests `t00` to `t20`; the first `changed` of them have another text.
fn many_tests(changed: usize) -> String {
    (0..21)
        .map(|i| {
            let expr = if i < changed { "1 + 0" } else { "1" };
            format!("#[test]\nfn t{i:02}() {{\n    assert_eq!({expr}, 1);\n}}\n\n")
        })
        .collect()
}

/// A ticket ABC-1 with `frame` as its Description and a file of 21 old tests, committed as the base;
/// the tree is clean.
fn tests_ticket(frame: &str) -> tempfile::TempDir {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let entry = "[[sections]]\nid = \"spec\"";
    assert!(text.contains(entry), "no spec section in: {text}");
    let text = text
        .replacen(
            entry,
            &format!(
                "[[sections]]\nid = \"description\"\ntitle = \"Description\"\nowner = \"product\"\n\n{entry}"
            ),
            1,
        )
        .replacen("[\"spec\", \"design\"", "[\"description\", \"spec\", \"design\"", 1);
    std::fs::write(&toml, text).unwrap();
    common::set_section(dir, "ABC-1", "Description", frame);
    common::set_section(dir, "ABC-1", "Spec", SPEC_TWO);
    common::set_section(dir, "ABC-1", "Plan", "Route: full, auto.\n\n1. Refactor: tidy it (AC-1).");
    std::fs::create_dir_all(dir.join("crates/tiny/tests")).unwrap();
    std::fs::write(dir.join("crates/tiny/tests/many.rs"), many_tests(0)).unwrap();
    commit_all(dir, "initial");
    let base = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let mut state = state_json(dir, "ABC-1");
    state["base"] = serde_json::json!(base);
    write_state(dir, "ABC-1", &state);
    commit_all(dir, "the base");
    repo
}

fn short_head(dir: &Path) -> String {
    git(dir, &["rev-parse", "--short=7", "HEAD"]).trim().to_string()
}

/// The lines of the section `## Changed old tests` of `pack`, without the blank after the heading;
/// `None` when the pack has no such section.
fn old_tests_section(pack: &str) -> Option<Vec<String>> {
    let lines: Vec<&str> = pack.lines().collect();
    let at = lines.iter().position(|l| *l == "## Changed old tests")?;
    Some(
        lines[at + 1..]
            .iter()
            .take_while(|l| !l.starts_with("## "))
            .filter(|l| !l.is_empty())
            .map(|l| l.to_string())
            .collect(),
    )
}

// AC-24
#[test]
fn pack_lists_old_tests() {
    const MANY: &str = "crates/tiny/tests/many.rs";
    let change = |dir: &Path, count: usize, message: &str| {
        std::fs::write(dir.join(MANY), many_tests(count)).unwrap();
        commit_all(dir, message);
        short_head(dir)
    };

    // Two commits, each with a Reason: all entries, oldest first.
    let repo = tests_ticket(REFACTOR_FRAME);
    let dir = repo.path();
    let first = change(dir, 2, "ABC-1 step 1 refactor: tidy\n\nhistory: the first reason");
    let second = change(dir, 3, "ABC-1 step 1 refactor: tidy more\n\nhistory: the second reason");
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    let pack = pack_of(dir, 1);
    assert_eq!(
        old_tests_section(&pack).unwrap_or_else(|| panic!("no section in: {pack}")),
        vec![
            "old tests: 3 changed".to_string(),
            format!("  {MANY}::t00 by {first}: the first reason"),
            format!("  {MANY}::t01 by {first}: the first reason"),
            format!("  {MANY}::t02 by {second}: the second reason"),
        ],
        "{pack}"
    );

    // 21 changed tests: the pack lists all of them, not 20 and a count.
    let repo = tests_ticket(REFACTOR_FRAME);
    let dir = repo.path();
    let sha = change(dir, 21, "ABC-1 step 1 refactor: tidy\n\nhistory: tidy");
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    let pack = pack_of(dir, 1);
    let section = old_tests_section(&pack).unwrap_or_else(|| panic!("no section in: {pack}"));
    assert_eq!(section.len(), 22, "{pack}");
    assert_eq!(section[0], "old tests: 21 changed", "{pack}");
    assert_eq!(section[21], format!("  {MANY}::t20 by {sha}: tidy"), "{pack}");
    assert!(!pack.contains(" more"), "{pack}");

    // None changed: the word `none`.
    let repo = tests_ticket(REFACTOR_FRAME);
    let dir = repo.path();
    std::fs::write(dir.join("code.txt"), "one\n").unwrap();
    commit_all(dir, "ABC-1 step 1 refactor: tidy");
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    let pack = pack_of(dir, 1);
    assert_eq!(old_tests_section(&pack), Some(vec!["none".to_string()]), "{pack}");

    // A ticket without the kind: the pack has no such section.
    let frame = REFACTOR_FRAME.replace("**Kind:** refactor\n\n", "");
    let repo = tests_ticket(&frame);
    let dir = repo.path();
    change(dir, 2, "ABC-1 step 1 GREEN: tidy\n\nhistory: a reason");
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    let pack = pack_of(dir, 1);
    assert!(!pack.contains("Changed old tests"), "{pack}");
}

// AC-20 (STP-87): the criteria of a pack (the review pack and the pack of `stapel depends` share them) are
// the rows `| AC-<n> |` after at most three blanks, outside a Fence and a Comment, with their cells by the
// Table rule; the paragraph of the risk tags ends at a Heading, not at each line that starts with `#`.
#[test]
fn criteria_by_the_one_rule() {
    use stapel_core::review::criteria;
    let head = "| № | Criterion | Test |\n|---|---|---|\n";
    let mut failed = Vec::new();

    let cases: [(&str, String, Vec<&str>); 8] = [
        (
            "a bar in backticks",
            format!("{head}| AC-1 | The `a|b` bar holds. | `t::a` |\n"),
            vec!["AC-1: The `a|b` bar holds."],
        ),
        (
            "an escaped bar",
            format!("{head}| AC-1 | A \\| B. | `t::a` |\n"),
            vec!["AC-1: A \\| B."],
        ),
        (
            "three blanks",
            format!("{head}   | AC-2 | Three. | t |\n"),
            vec!["AC-2: Three."],
        ),
        (
            "four blanks",
            format!("{head}    | AC-3 | Four. | t |\n"),
            vec![],
        ),
        (
            "a row in a Fence",
            format!("{head}```\n| AC-4 | Fenced. | t |\n```\n| AC-5 | Real. | t |\n"),
            vec!["AC-5: Real."],
        ),
        (
            "a row in a Comment",
            format!("{head}<!--\n| AC-4 | Hidden. | t |\n-->\n| AC-5 | Real. | t |\n"),
            vec!["AC-5: Real."],
        ),
        (
            "a row in a Fence that no line closes",
            format!("| AC-1 | Real. | t |\n```\n| AC-2 | Fenced. | t |\n"),
            vec!["AC-1: Real."],
        ),
        (
            "plain rows",
            format!("{head}| AC-1 | One. | t |\n| AC-2 | Two. | t |\n"),
            vec!["AC-1: One.", "AC-2: Two."],
        ),
    ];
    for (name, spec, want) in &cases {
        let got = criteria(spec);
        if got != *want {
            failed.push(format!("{name}:\n  got  {got:?}\n  want {want:?}"));
        }
    }

    // The review pack refuses a Spec whose only row is in a Fence.
    let repo = built_with_spec(&[]);
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Spec", "```\n| AC-1 | Fenced. | t |\n```");
    commit_all(dir, "a fenced row");
    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--round", "1"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let refusal = "stapel: the Spec of ABC-1 has no criteria; a review pack needs them\n";
    if out.status.code() != Some(2) || stderr != refusal {
        failed.push(format!(
            "the review pack of a fenced row: code {:?}, stderr {stderr:?}",
            out.status.code()
        ));
    }

    // The risk tags: a line `#tag` does not end the paragraph; a Heading ends it, with or without blanks
    // before it.
    let full = "Route: full, auto.";
    let reviewers = |frame: &str| {
        reviewer_output(frame, full)
            .lines()
            .filter(|l| l.starts_with("reviewer:"))
            .count()
    };
    for (frame, want) in [
        ("**Risk tags:** none.\n#tag `interface`\n", 3),
        ("**Risk tags:** none.\n  ### Decisions `interface`\n", 1),
        ("**Risk tags:** none.\n### Decisions `interface`\n", 1),
    ] {
        let got = reviewers(frame);
        if got != want {
            failed.push(format!("risk tags {frame:?}: {got} reviewers, want {want}"));
        }
    }
    assert!(failed.is_empty(), "{} cases differ:\n{}", failed.len(), failed.join("\n"));
}

// AC-24
#[test]
fn pack_marks_a_missing_reason() {
    const MANY: &str = "crates/tiny/tests/many.rs";
    let repo = tests_ticket(REFACTOR_FRAME);
    let dir = repo.path();
    std::fs::write(dir.join(MANY), many_tests(1)).unwrap();
    commit_all(dir, "ABC-1 step 1 refactor: tidy");
    let bare = short_head(dir);
    std::fs::write(dir.join(MANY), many_tests(2)).unwrap();
    commit_all(dir, "ABC-1 step 1 refactor: tidy more\n\nhistory: the reason");
    let reasoned = short_head(dir);
    start(dir, &["ABC-1", "--round", "1"]).code(0);
    let pack = pack_of(dir, 1);
    assert_eq!(
        old_tests_section(&pack).unwrap_or_else(|| panic!("no section in: {pack}")),
        vec![
            "old tests: 2 changed".to_string(),
            format!("  {MANY}::t00 by {bare}: no reason"),
            format!("  {MANY}::t01 by {reasoned}: the reason"),
        ],
        "{pack}"
    );
}

// AC-7 (STP-87): the risk tags are the paragraph of the label outside a Fence and a Comment, between the
// Heading `Frame` and the next Heading.
#[test]
fn risk_tags_as_in_the_contract() {
    use stapel_core::review::frame_tags;
    let cases: [(&str, &str, Vec<&str>); 6] = [
        (
            "a first Frame with no label and a second one with it",
            "### Frame\n\nThe problem.\n\n### Frame\n\n**Risk tags:** `data`.\n",
            vec!["data"],
        ),
        (
            "the label in both Frames",
            "### Frame\n\n**Risk tags:** `data`.\n\n### Frame\n\n**Risk tags:** `guard`.\n",
            vec!["data", "guard"],
        ),
        (
            "a label in a Fence before the real one",
            "### Frame\n\n```\n**Risk tags:** `security`.\n```\n\n**Risk tags:** `data`.\n",
            vec!["data"],
        ),
        (
            "a label in a Comment before the real one",
            "### Frame\n\n<!--\n**Risk tags:** `security`.\n-->\n\n**Risk tags:** `data`.\n",
            vec!["data"],
        ),
        (
            "a label only below the next Heading",
            "### Frame\n\nThe problem.\n\n### Decisions\n\n**Risk tags:** `data`.\n",
            vec![],
        ),
        (
            "a label only in a Fence",
            "### Frame\n\n```\n**Risk tags:** `data`.\n```\n",
            vec![],
        ),
    ];
    let mut failed = Vec::new();
    for (name, text, want) in &cases {
        let got = frame_tags(text);
        if got != *want {
            failed.push(format!("{name}:\n  got  {got:?}\n  want {want:?}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
