//! STP-80 step 10: a review counts only when a reviewer agent read its pack (AC-23, AC-24). The hook
//! `subagent-stop` adds a Seen review to `stapel/reviews.jsonl` of the common git folder for each pack that the
//! transcript of a reviewer agent reads; `stapel close` asks when a Counted review has none.

mod common;

use common::{repo_with_ticket, set_section, stapel};
use std::path::{Path, PathBuf};

/// The file of the Seen reviews in a test repository.
fn seen_file(dir: &Path) -> PathBuf {
    dir.join(".git/stapel/reviews.jsonl")
}

/// The Seen reviews of the repository at `dir` as `name round agent` lines, in file order.
fn seen_lines(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(seen_file(dir))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .map(|v| {
            format!(
                "{} {} {}",
                v["name"].as_str().unwrap_or(""),
                v["round"].as_str().unwrap_or(""),
                v["agent"].as_str().unwrap_or("")
            )
        })
        .collect()
}

/// A pack of the review folder `name`: the lines of a code pack, or of a criteria pack when `round` has no `- `.
fn put_pack(dir: &Path, name: &str, round: &str, head: &str) {
    let folder = dir.join(format!(".stapel/scratch/review/{name}"));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("pack.md"),
        format!("# Review pack\n\n- ticket: ABC-1\n- round: {round}\n- base: abc\n- head: {head}\n\n## Paths\n"),
    )
    .unwrap();
}

/// One line of a transcript: a call of the tool `tool` with the path `path`.
fn call(tool: &str, key: &str, path: &Path) -> String {
    serde_json::json!({
        "type": "assistant",
        "message": { "role": "assistant", "content": [
            { "type": "text", "text": "reading" },
            { "type": "tool_use", "id": "t1", "name": tool, "input": { key: path } }
        ] }
    })
    .to_string()
}

/// The path of the pack of the review folder `name` as a reviewer agent reads it.
fn pack_path(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!(".stapel/scratch/review/{name}/pack.md"))
}

/// Runs `stapel hook subagent-stop` for an agent of `agent_type` whose transcript has `lines`.
fn stop(dir: &Path, agent_type: &str, lines: &[String]) {
    let outside = tempfile::tempdir().unwrap();
    let transcript = outside.path().join("agent.jsonl");
    std::fs::write(&transcript, format!("{}\n", lines.join("\n"))).unwrap();
    stop_at(dir, agent_type, &transcript);
}

/// The same with the transcript at `transcript`, which may not exist.
fn stop_at(dir: &Path, agent_type: &str, transcript: &Path) {
    let input = serde_json::json!({
        "hook_event_name": "SubagentStop",
        "session_id": "s-seen",
        "cwd": dir,
        "agent_type": agent_type,
        "agent_transcript_path": transcript,
    });
    stapel(dir)
        .args(["hook", "subagent-stop"])
        .write_stdin(input.to_string())
        .assert()
        .success()
        .stdout("");
}

// AC-23
#[test]
fn hook_records_the_pack() {
    // One pack, an agent of each of the three types: one Seen review each, with the round of the pack.
    for agent in ["stapel-reviewer", "stapel-external-reviewer", "stapel-spec-reviewer"] {
        let repo = repo_with_ticket();
        let dir = repo.path();
        put_pack(dir, "ABC-1-r1", "1", "aaaa1111");
        stop(dir, agent, &[call("Read", "file_path", &pack_path(dir, "ABC-1-r1"))]);
        assert_eq!(seen_lines(dir), vec![format!("ABC-1-r1 1 {agent}")], "{agent}");
        let text = std::fs::read_to_string(seen_file(dir)).unwrap();
        assert!(text.contains("aaaa1111"), "{agent}: the head of the pack: {text}");
    }

    // Two packs, one of them read twice: one Seen review for each pack.
    let repo = repo_with_ticket();
    let dir = repo.path();
    put_pack(dir, "ABC-1-r1", "1", "aaaa1111");
    put_pack(dir, "ABC-1-criteria", "c-0123456789ab", "bbbb2222");
    stop(
        dir,
        "stapel-reviewer",
        &[
            call("Read", "file_path", &pack_path(dir, "ABC-1-r1")),
            "this line is no JSON".to_string(),
            call("Read", "file_path", &pack_path(dir, "ABC-1-criteria")),
            call("Read", "file_path", &pack_path(dir, "ABC-1-r1")),
        ],
    );
    let mut seen = seen_lines(dir);
    seen.sort();
    assert_eq!(
        seen,
        vec![
            "ABC-1-criteria c-0123456789ab stapel-reviewer".to_string(),
            "ABC-1-r1 1 stapel-reviewer".to_string()
        ]
    );

    // Another agent type, a Grep of the pack, a file that is no pack, a pack that is gone: none.
    let repo = repo_with_ticket();
    let dir = repo.path();
    put_pack(dir, "ABC-1-r1", "1", "aaaa1111");
    stop(dir, "stapel-builder", &[call("Read", "file_path", &pack_path(dir, "ABC-1-r1"))]);
    stop(dir, "general-purpose", &[call("Read", "file_path", &pack_path(dir, "ABC-1-r1"))]);
    stop(dir, "stapel-reviewer", &[call("Grep", "path", &pack_path(dir, "ABC-1-r1"))]);
    stop(
        dir,
        "stapel-reviewer",
        &[call("Read", "file_path", &dir.join(".stapel/scratch/review/ABC-1-r1/diff.patch"))],
    );
    stop(dir, "stapel-reviewer", &[call("Read", "file_path", &pack_path(dir, "ABC-1-r9"))]);
    assert!(seen_lines(dir).is_empty(), "{:?}", seen_lines(dir));

    // An unreadable transcript, and an empty one: none, and the hook still exits 0.
    stop_at(dir, "stapel-reviewer", &dir.join("no-such-transcript.jsonl"));
    stop(dir, "stapel-reviewer", &[]);
    assert!(seen_lines(dir).is_empty(), "{:?}", seen_lines(dir));

    // A pack at a path outside the clone records nothing (step 14).
    stop(
        dir,
        "stapel-reviewer",
        &[call(
            "Read",
            "file_path",
            Path::new("/elsewhere/.stapel/scratch/review/ABC-1-r1/pack.md"),
        )],
    );
    assert!(seen_lines(dir).is_empty(), "{:?}", seen_lines(dir));
}

/// A commit in the repository at `dir`, so that it can have worktrees.
fn first_commit(dir: &Path) {
    for args in [vec!["add", "-A"], vec!["commit", "-q", "-m", "first", "--allow-empty"]] {
        let status = std::process::Command::new("git")
            .args(["-c", "user.email=t@example.invalid", "-c", "user.name=test-user"])
            .args(args)
            .current_dir(dir)
            .status()
            .unwrap();
        assert!(status.success());
    }
}

// AC-23
#[test]
fn pack_is_read_where_the_reviewer_read_it() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    first_commit(dir);
    let wt = dir.join(".claude/worktrees/W");
    let status = std::process::Command::new("git")
        .args(["worktree", "add", "-q", "-b", "w-branch"])
        .arg(&wt)
        .current_dir(dir)
        .status()
        .unwrap();
    assert!(status.success());

    // The hook in the main checkout, the pack in the worktree: one Seen review.
    put_pack(&wt, "ABC-1-r1", "1", "aaaa1111");
    stop(dir, "stapel-reviewer", &[call("Read", "file_path", &pack_path(&wt, "ABC-1-r1"))]);
    assert_eq!(seen_lines(dir), vec!["ABC-1-r1 1 stapel-reviewer".to_string()]);

    // The hook in the worktree, the pack in the main checkout.
    put_pack(dir, "ABC-1-r2", "2", "bbbb2222");
    stop(&wt, "stapel-reviewer", &[call("Read", "file_path", &pack_path(dir, "ABC-1-r2"))]);
    assert!(seen_lines(dir).contains(&"ABC-1-r2 2 stapel-reviewer".to_string()), "{:?}", seen_lines(dir));

    // A pack of the same name in both: each is read, and the round comes from the pack that was read.
    put_pack(dir, "ABC-1-r3", "3", "cccc3333");
    put_pack(&wt, "ABC-1-r3", "4", "dddd4444");
    stop(dir, "stapel-reviewer", &[call("Read", "file_path", &pack_path(&wt, "ABC-1-r3"))]);
    let seen = seen_lines(dir);
    assert!(seen.contains(&"ABC-1-r3 4 stapel-reviewer".to_string()), "{seen:?}");
    assert!(!seen.contains(&"ABC-1-r3 3 stapel-reviewer".to_string()), "{seen:?}");

    // A decoy under a folder that is no checkout, a pack of another repository, a pack in no repository: none.
    let before = seen_lines(dir).len();
    put_pack(&dir.join("decoy"), "ABC-1-r5", "5", "eeee5555");
    let other = repo_with_ticket();
    put_pack(other.path(), "ABC-1-r6", "6", "ffff6666");
    let bare = tempfile::tempdir().unwrap();
    put_pack(bare.path(), "ABC-1-r7", "7", "gggg7777");
    stop(
        dir,
        "stapel-reviewer",
        &[
            call("Read", "file_path", &pack_path(&dir.join("decoy"), "ABC-1-r5")),
            call("Read", "file_path", &pack_path(other.path(), "ABC-1-r6")),
            call("Read", "file_path", &pack_path(bare.path(), "ABC-1-r7")),
        ],
    );
    assert_eq!(seen_lines(dir).len(), before, "{:?}", seen_lines(dir));
}

const FRAME: &str = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                     **Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                     **Promise (closed list).** One item.\n\n**Size.** Small.";

const OLD_SPEC: &str = "Terms:\n\n- **Thing**: a thing that\n  happens.\n\n\
    | № | Criterion | Test |\n|---|---|---|\n\
    | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |\n\
    | AC-2 | WHEN another thing happens THE command does that. | `next::t_two` |";

const NEW_SPEC: &str = "Terms:\n\n- **Thing**: a thing that\n  happens.\n\n\
    | № | Criterion | Test |\n|---|---|---|\n\
    | AC-1 | WHEN a thing happens THE command does it, always. | `next::t_one` |\n\
    | AC-2 | WHEN another thing happens THE command does that. | `next::t_two` |";

const FINDINGS: &str = ".stapel/tickets/ABC-1/findings.jsonl";

fn commit(dir: &Path, subject: &str) {
    common::git_in(dir, &["add", "-A"]);
    common::git_in(dir, &["commit", "-q", "--allow-empty", "-m", subject]);
}

/// A finding record of the stage `code-review`; `round` is a number or a merge round name.
fn record(id: &str, round: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "v": 1, "id": id, "ticket": "ABC-1", "stage": "code-review", "round": round,
        "role": "reviewer", "severity": "LOW", "promise": "inside",
        "claim": format!("claim of {id}"), "catchable_at": "code", "fate": "open"
    })
}

/// A Settled and Finished ticket at the level `spec` in a project with `[check]`, as the close tests of
/// STP-75 build it. With `criteria` the Spec changed after its confirmation and a LOW Criteria record
/// of the current Criteria round settles it; its round is returned. `records` are the code review records.
fn ticket(criteria: bool, records: &[serde_json::Value]) -> (tempfile::TempDir, Option<String>) {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let entry = "[[sections]]\nid = \"spec\"";
    let mut text = text.replacen(
        entry,
        &format!("[[sections]]\nid = \"description\"\ntitle = \"Description\"\nowner = \"product\"\n\n{entry}"),
        1,
    );
    text = text.replacen("[\"spec\", \"design\"", "[\"description\", \"spec\", \"design\"", 1);
    text.push_str("\n[process]\ndialogs = \"spec\"\n\n[check]\nrunner = \"cargo\"\ntimeout_secs = 900\n");
    std::fs::write(&toml, text).unwrap();
    set_section(dir, "ABC-1", "Description", FRAME);
    set_section(dir, "ABC-1", "Spec", OLD_SPEC);
    set_section(dir, "ABC-1", "Plan", "Route: full, auto.\n\n1. One (AC-1).");
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    commit(dir, "initial");
    let mut round = None;
    if criteria {
        set_section(dir, "ABC-1", "Spec", NEW_SPEC);
        commit(dir, "the Spec change");
        stapel(dir)
            .args(["review", "start", "ABC-1", "--stage", "criteria"])
            .assert()
            .success();
        let pack = common::read(dir, ".stapel/scratch/review/ABC-1-criteria/pack.md");
        let id = pack
            .lines()
            .find_map(|l| l.strip_prefix("round: "))
            .expect("no round line")
            .to_string();
        let outside = tempfile::tempdir().unwrap();
        let file = outside.path().join("in.jsonl");
        let line = serde_json::json!({
            "id": "CR1-1", "ticket": "ABC-1", "stage": "criteria-review", "round": id,
            "role": "external", "severity": "LOW", "promise": "inside", "claim": "weaker",
            "catchable_at": "spec", "fate": "open", "rule": "none"
        });
        std::fs::write(&file, format!("{line}\n")).unwrap();
        stapel(dir).args(["findings", "import"]).arg(&file).arg("ABC-1").assert().success();
        commit(dir, "findings import");
        round = Some(id);
    }
    let folder = dir.join("crates/tiny/tests");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("t1.rs"), "#[test]\nfn t() {\n    assert!(true);\n}\n").unwrap();
    commit(dir, "ABC-1 step 1 RED: test");
    let src = dir.join("crates/tiny/src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("lib.rs"), "// one\n").unwrap();
    commit(dir, "ABC-1 step 1 GREEN: code");
    set_section(dir, "ABC-1", "Review", "Reviewed: no findings.");
    set_section(dir, "ABC-1", "Summary", "Done.");
    let mut text: String = std::fs::read_to_string(dir.join(FINDINGS)).unwrap_or_default();
    for r in records {
        text.push_str(&format!("{r}\n"));
    }
    std::fs::write(dir.join(FINDINGS), text).unwrap();
    commit(dir, "ABC-1: review and summary");
    let head = common::git_in(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let check = serde_json::json!({
        "v": 1, "kind": "check", "id": "c1", "at": "2026-12-22T10:00:00Z",
        "ticket": "ABC-1", "head": head, "result": "pass", "steps": [], "level": "head",
    });
    std::fs::write(dir.join(".stapel/tickets/ABC-1/runs.jsonl"), format!("{check}\n")).unwrap();
    (repo, round)
}

/// A Seen review line, as the hook writes it.
fn see(dir: &Path, name: &str, round: &str) {
    let folder = dir.join(".git/stapel");
    std::fs::create_dir_all(&folder).unwrap();
    let line = serde_json::json!({
        "v": 1, "name": name, "agent": "stapel-reviewer", "round": round, "head": "0".repeat(40)
    });
    let path = folder.join("reviews.jsonl");
    let mut text = std::fs::read_to_string(&path).unwrap_or_default();
    text.push_str(&format!("{line}\n"));
    std::fs::write(path, text).unwrap();
}

/// The PreToolUse answer of the hook for `stapel close --reason merged` in the mode `default`: the decision
/// and the reason.
fn close_answer(dir: &Path) -> (String, String) {
    let payload = serde_json::json!({
        "tool_name": "Bash",
        "cwd": dir,
        "permission_mode": "default",
        "tool_input": { "command": "stapel close --reason merged", "description": "test" },
    });
    let out = stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let v: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("no JSON ({e}): {text}: {}", String::from_utf8_lossy(&out.stderr)));
    let h = &v["hookSpecificOutput"];
    (
        h["permissionDecision"].as_str().unwrap_or("").to_string(),
        h["permissionDecisionReason"].as_str().unwrap_or("").to_string(),
    )
}

/// The close asks and names `names` in `no reviewer agent read the pack of <names>; `.
fn asks(name: &str, dir: &Path, names: &str) {
    let (decision, reason) = close_answer(dir);
    assert_eq!(decision, "ask", "{name}: {reason}");
    assert!(
        reason.contains(&format!("no reviewer agent read the pack of {names}; ")),
        "{name}: {reason}"
    );
}

/// The close needs no dialog, and the grant closes the ticket.
fn closes(name: &str, dir: &Path) {
    let (decision, reason) = close_answer(dir);
    assert_eq!(decision, "allow", "{name}: {reason}");
    assert!(!reason.contains("no reviewer agent read"), "{name}: {reason}");
}

// AC-24
#[test]
fn close_asks_without_a_seen_review() {
    let one = serde_json::json!(1);
    let two = serde_json::json!(2);
    let merge = serde_json::json!("merge:abc1234");

    // The code round has no Seen review: the close asks and names it; with the Seen review it is quiet.
    let (repo, _) = ticket(false, &[record("R1", one.clone())]);
    let dir = repo.path();
    asks("no Seen review", dir, "ABC-1-r1");
    // A bad line, a Seen review of another folder, another round and of the head only: still asks.
    std::fs::create_dir_all(dir.join(".git/stapel")).unwrap();
    std::fs::write(seen_file(dir), "not json\n{\"v\":1}\n").unwrap();
    see(dir, "ABC-1-r2", "1");
    see(dir, "ABC-1-r1", "2");
    see(dir, "OTHER-1-r1", "1");
    asks("wrong lines", dir, "ABC-1-r1");
    see(dir, "ABC-1-r1", "1");
    closes("all seen", dir);

    // Round 1 seen and round 2 not: the newest round is the Counted review.
    let (repo, _) = ticket(false, &[record("R1", one.clone()), record("R2", two.clone())]);
    let dir = repo.path();
    see(dir, "ABC-1-r1", "1");
    asks("round 2 not seen", dir, "ABC-1-r2");
    see(dir, "ABC-1-r2", "2");
    closes("rounds 1 and 2 seen", dir);

    // The merge round counts too, with the pack of its own merge.
    let (repo, _) = ticket(false, &[record("R1", one.clone()), record("M1", merge.clone())]);
    let dir = repo.path();
    see(dir, "ABC-1-r1", "1");
    asks("merge round not seen", dir, "ABC-1-rmerge");
    see(dir, "ABC-1-rmerge", "merge:00000000");
    asks("a merge pack of an older merge", dir, "ABC-1-rmerge");
    see(dir, "ABC-1-rmerge", "merge:abc1234");
    closes("merge seen", dir);

    // Nothing is seen at all: each Counted review is named.
    let (repo, _) = ticket(false, &[record("R1", one.clone()), record("M1", merge.clone())]);
    let (decision, reason) = close_answer(repo.path());
    assert_eq!(decision, "ask", "{reason}");
    assert!(reason.contains("ABC-1-r1") && reason.contains("ABC-1-rmerge"), "{reason}");

    // The Criteria round counts, with the round of its pack.
    let (repo, round) = ticket(true, &[record("R1", one.clone())]);
    let dir = repo.path();
    let round = round.unwrap();
    see(dir, "ABC-1-r1", "1");
    asks("criteria round not seen", dir, "ABC-1-criteria");
    see(dir, "ABC-1-criteria", "c-000000000000");
    asks("another Criteria round", dir, "ABC-1-criteria");
    see(dir, "ABC-1-criteria", &round);
    closes("criteria seen", dir);
}
