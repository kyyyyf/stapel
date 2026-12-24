//! STP-80 step 8: `stapel` writes no file of the working tree through a symbolic link (AC-22). A link
//! on the path of a page, a pack, `ticket.md`, `inbox.md` or the worktree folder makes the command
//! fail with `<path> is a symbolic link`, and the target of the link stays as it was.

mod common;

use common::{git_in, repo_with_ticket, set_section, stapel, stapel_repo};
use std::os::unix::fs::symlink;
use std::path::Path;
use assert_cmd::Command;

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

// Step 9: the records and `init`.

/// `cmd` fails, names `link_rel` as a symbolic link, and leaves `target` as it was.
fn blocked_cmd(mut cmd: Command, label: &str, link_rel: &str, target: &Path) {
    let before = look(target);
    let out = cmd.output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(
        look(target),
        before,
        "{label} wrote through {link_rel}\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(
        !out.status.success(),
        "{label} wrote through {link_rel}\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(
        stderr.contains(&format!("{link_rel} is a symbolic link")),
        "{label}: {link_rel} is not named\nstderr: {stderr}"
    );
}

/// An outside file `kept` that holds `content`, and `rel` in `dir` as a link to it.
fn file_link(dir: &Path, rel: &str, content: &str) -> tempfile::TempDir {
    let out = tempfile::tempdir().unwrap();
    std::fs::write(out.path().join("kept"), content).unwrap();
    link(dir, rel, &out.path().join("kept"));
    out
}

/// The record `F-1` that `findings import` takes.
const FINDING: &str = "{\"id\":\"F-1\",\"ticket\":\"ABC-1\",\"stage\":\"code-review\",\"round\":1,\
    \"role\":\"reviewer\",\"severity\":\"HIGH\",\"promise\":\"inside\",\"claim\":\"a claim\",\
    \"catchable_at\":\"code\",\"fate\":\"patch\"}\n";

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A repository whose tree holds the capability `AAA` and the open ticket `ABC-1` whose Description
/// holds `delta`.
fn close_repo(delta: &str) -> tempfile::TempDir {
    let repo = common::git_repo();
    let dir = repo.path();
    common::git_config(dir, "user.email", "test-user.invalid");
    stapel(dir).args(["init", "--prefix", "ABC"]).assert().success();
    common::keep_level_all(dir);
    stapel(dir).args(["new", "First"]).assert().success();
    set_section(dir, "ABC-1", "Description", &format!("### Frame\n\nThe problem.\n\n{delta}"));
    set_section(dir, "ABC-1", "Spec", "The spec.");
    set_section(dir, "ABC-1", "Design", "The design.");
    set_section(dir, "ABC-1", "Proof", "The proof.");
    write(
        dir,
        "docs/spec/README.md",
        "# Map\n\n## Capabilities\n\n- `aaa.md` \u{2014} AAA title\n",
    );
    write(
        dir,
        "docs/spec/aaa.md",
        "---\nid: AAA\n---\n\n# AAA title\n\n## AAA-1 \u{2014} First\n\nWhen asked, the tool does one.\nMark: read\n\n## Out of scope\n\nNothing.\n",
    );
    repo
}

const DELTA: &str = "### Spec delta\n\n#### ADDED AAA-2 \u{2014} Second\n\nWhen asked, the tool does two.\nMark: read\n";

const FRAME: &str = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                     **Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                     **Promise (closed list).** One item.\n\n**Size.** Small.";

/// A repository at the level `spec` whose ticket ABC-1 has the Description `FRAME`, the Spec `SPEC` and
/// every section confirmed once: its close writes `report.md`.
fn report_repo() -> tempfile::TempDir {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let entry = "[[sections]]\nid = \"spec\"";
    assert!(text.contains(entry), "no spec section in: {text}");
    let mut text = text.replacen(
        entry,
        &format!("[[sections]]\nid = \"description\"\ntitle = \"Description\"\nowner = \"product\"\n\n{entry}"),
        1,
    );
    text = text.replacen("[\"spec\", \"design\"", "[\"description\", \"spec\", \"design\"", 1);
    text.push_str("\n[process]\ndialogs = \"spec\"\n");
    std::fs::write(&toml, text).unwrap();
    set_section(dir, "ABC-1", "Description", FRAME);
    set_section(dir, "ABC-1", "Spec", SPEC);
    set_section(dir, "ABC-1", "Plan", "Route: full, auto.\n\n1. One (AC-1).");
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "--allow-empty", "-m", "initial"]);
    repo
}

/// A repository on `main` with the base commit, the branch `ABC-1` with the state of the ticket and
/// one code commit, checked out; the files of `init` stay out of every commit.
fn export_repo() -> tempfile::TempDir {
    let repo = common::stapel_repo();
    let dir = repo.path();
    common::git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    let untracked = git_in(dir, &["ls-files", "--others", "--exclude-standard"]);
    let lines: String = untracked.lines().map(|l| format!("/{l}\n")).collect();
    std::fs::write(dir.join(".git/info/exclude"), lines).unwrap();
    write(dir, "src/a.txt", "a1\n");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    git_in(dir, &["checkout", "-q", "-b", "ABC-1", "main"]);
    write(
        dir,
        ".stapel/tickets/ABC-1/state.json",
        "{\"schema_version\":1,\"key\":\"ABC-1\",\"title\":\"Merge text\",\"base_branch\":\"main\"}\n",
    );
    write(dir, "src/ABC-1.txt", "code\n");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "red"]);
    repo
}

/// A repository with ticket ABC-1 whose sections are confirmed, `[check]` and `[guards]` in
/// `stapel.toml`, one check run `run-1` of a worse pyramid, and everything committed.
fn accept_repo() -> tempfile::TempDir {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    common::confirm_sections(dir, "ABC-1");
    let path = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n");
    std::fs::write(&path, text).unwrap();
    common::git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    let head = git_in(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let run = serde_json::json!({
        "v": 1, "kind": "check", "id": "run-1", "at": "2026-12-01T10:00:00Z", "ticket": "ABC-1",
        "head": head, "result": "fail", "level": "head", "steps": [],
        "suite": {"outcome": "pass", "passed": 1, "failed": 0, "ignored": 0},
        "pyramid": {
            "outcome": "worse",
            "counts": {"unit": 5, "component": 0, "library-api": 0, "system": 5, "e2e": 0},
            "worse": ["unit"],
        },
    });
    write(dir, ".stapel/tickets/ABC-1/runs.jsonl", &format!("{run}\n"));
    repo
}

/// The `stapel pyramid accept` command of `dir` with the grant that its dialog gave.
fn accept_command(dir: &Path) -> Command {
    let (_, replaced) = common::ask(dir, "stapel pyramid accept ABC-1 --reason agreed");
    let words: Vec<String> = replaced.split_whitespace().skip(1).map(String::from).collect();
    let mut cmd = stapel(dir);
    cmd.args(&words).env("CLAUDECODE", "1");
    cmd
}

#[test]
fn records_follow_no_link() {
    // `state.json` by `stapel ok`.
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let state = common::read(dir, ".stapel/tickets/ABC-1/state.json");
    let rel = ".stapel/tickets/ABC-1/state.json";
    let out = file_link(dir, rel, &state);
    blocked(dir, &["ok", "ABC-1", "spec"], rel, &out.path().join("kept"));

    // The folder of the tickets as a link: its target stays as it was. (A link in the place of one
    // ticket folder is no ticket: the list of tickets skips it.)
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let out = tempfile::tempdir().unwrap();
    std::fs::rename(dir.join(".stapel/tickets"), out.path().join("tickets")).unwrap();
    link(dir, ".stapel/tickets", &out.path().join("tickets"));
    blocked(
        dir,
        &["ok", "ABC-1", "spec"],
        ".stapel/tickets",
        &out.path().join("tickets"),
    );

    // `findings.jsonl` by `findings import`, `tokens.jsonl` by `tokens add`, the ledger by `ledger add`.
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    write(dir, "in.jsonl", FINDING);
    let rel = ".stapel/tickets/ABC-1/findings.jsonl";
    let out = file_link(dir, rel, "");
    blocked(
        dir,
        &["findings", "import", "in.jsonl", "ABC-1"],
        rel,
        &out.path().join("kept"),
    );
    let rel = ".stapel/tickets/ABC-1/tokens.jsonl";
    let out = file_link(dir, rel, "");
    blocked(
        dir,
        &["tokens", "add", "--role", "builder", "--model", "m-1", "--input", "1", "--output", "1", "ABC-1"],
        rel,
        &out.path().join("kept"),
    );
    let rel = ".stapel/process-ledger.jsonl";
    let out = file_link(dir, rel, "");
    blocked(
        dir,
        &["ledger", "add", "--kind", "finding", "--note", "x", "ABC-1"],
        rel,
        &out.path().join("kept"),
    );

    // `report.md` and `spec-hashes.jsonl` by `stapel close`.
    let repo = report_repo();
    let dir = repo.path();
    let rel = ".stapel/tickets/ABC-1/report.md";
    let out = file_link(dir, rel, "");
    blocked(
        dir,
        &["close", "ABC-1", "--reason", "done"],
        rel,
        &out.path().join("kept"),
    );
    let repo = close_repo(DELTA);
    let dir = repo.path();
    let rel = ".stapel/spec-hashes.jsonl";
    let out = file_link(dir, rel, "");
    blocked(
        dir,
        &["close", "ABC-1", "--reason", "done"],
        rel,
        &out.path().join("kept"),
    );

    // `merge-request.md` by `stapel export`.
    let repo = export_repo();
    let dir = repo.path();
    let rel = ".stapel/tickets/ABC-1/merge-request.md";
    let out = file_link(dir, rel, "");
    let tmp = common::bare_dir();
    let mut cmd = stapel(dir);
    cmd.env("TMPDIR", tmp.path())
        .args(["export", "ABC-1", "--onto", "main"]);
    blocked_cmd(cmd, "export", rel, &out.path().join("kept"));

    // `stapel.toml` by `stapel pyramid set`.
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let path = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n");
    std::fs::write(&path, &text).unwrap();
    let rel = ".stapel/stapel.toml";
    std::fs::remove_file(&path).unwrap();
    let out = file_link(dir, rel, &text);
    let mut cmd = stapel(dir);
    cmd.args(["pyramid", "set", "--kind", "library", "--reason", "fits"]);
    blocked_cmd(cmd, "pyramid set", rel, &out.path().join("kept"));

    // The baseline by `stapel pyramid accept`: the file, and its folder.
    let repo = accept_repo();
    let dir = repo.path();
    let cmd = accept_command(dir);
    let rel = "guards/pyramid.toml";
    let out = file_link(dir, rel, "[levels]\nunit = 1\n");
    blocked_cmd(cmd, "pyramid accept", rel, &out.path().join("kept"));
    let repo = accept_repo();
    let dir = repo.path();
    let cmd = accept_command(dir);
    std::fs::write(dir.join(".git/info/exclude"), "/guards\n").unwrap();
    let out = outside(true);
    link(dir, "guards", out.path());
    blocked_cmd(cmd, "pyramid accept", "guards", out.path());

    // `index.json` by `stapel index`: the file, and its folder.
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let rel = ".stapel/index/index.json";
    let out = file_link(dir, rel, "{}\n");
    blocked(dir, &["index"], rel, &out.path().join("kept"));
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let out = outside(true);
    link(dir, ".stapel/index", out.path());
    blocked(dir, &["index"], ".stapel/index", out.path());

    // The stored precise index by `stapel index --precise`: the file, and its folder.
    for folder in [false, true] {
        let repo = common::repo_with_ticket();
        let dir = repo.path();
        let aux = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let fixture = aux.path().join("rust.fixture");
        let mut document = scip::types::Document::new();
        document.relative_path = "src/a.rs".to_string();
        let mut index = scip::types::Index::new();
        index.documents = vec![document];
        scip::write_message_to_file(&fixture, index).unwrap();
        let path = dir.join(".stapel/stapel.toml");
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(
            &path,
            format!(
                "{text}\n[cargo]\nslots = 1\n\n[precise]\nrust = \"/bin/cp {} {{output}}\"\n",
                fixture.display()
            ),
        )
        .unwrap();
        common::git_config(dir, "user.email", "test-user.invalid");
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        let (rel, target) = if folder {
            let out = outside(true);
            link(dir, ".stapel/index/precise", out.path());
            (".stapel/index/precise", out)
        } else {
            let rel = ".stapel/index/precise/rust.scip";
            let out = file_link(dir, rel, "keep\n");
            (rel, out)
        };
        let target = if folder { target.path().to_path_buf() } else { target.path().join("kept") };
        let mut cmd = stapel(dir);
        cmd.env("HOME", home.path()).args(["index", "--precise"]);
        blocked_cmd(cmd, "index --precise", rel, &target);
    }
}

#[test]
fn init_follows_no_link() {
    // `.gitignore` and `.claude/settings.json` as links: nothing is written.
    for rel in [".gitignore", ".claude/settings.json"] {
        let repo = common::git_repo();
        let dir = repo.path();
        let out = file_link(dir, rel, "{}\n");
        blocked(dir, &["init", "--prefix", "ABC"], rel, &out.path().join("kept"));
        assert!(!dir.join(".stapel").exists(), "{rel}: .stapel is made");
        assert!(!dir.join(".claude/agents").exists(), "{rel}: .claude/agents is made");
        assert!(!dir.join(".gitattributes").exists(), "{rel}: .gitattributes is made");
    }

    // `.github` as a link to a folder.
    let repo = common::git_repo();
    let dir = repo.path();
    let out = outside(true);
    link(dir, ".github", out.path());
    blocked(dir, &["init", "--prefix", "ABC"], ".github", out.path());
    assert!(!dir.join(".stapel").exists(), ".stapel is made");
    assert!(!dir.join(".claude").exists(), ".claude is made");
}
