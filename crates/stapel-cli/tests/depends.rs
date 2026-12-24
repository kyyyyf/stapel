//! STP-27 AC-20 and AC-22: the dependency review of parallel tickets and the stops it writes.

mod common;

use common::{Pair, git_in, set_section, set_spec_time, stapel, two_ticket_worktrees};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Writes `text` to `rel` in `dir` and commits it with git, outside any hook.
fn write_commit(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "wip"]);
}

/// `stapel next` in `dir`: its stdout.
fn next(dir: &Path) -> String {
    let out = stapel(dir).arg("next").assert().success().get_output().stdout.clone();
    String::from_utf8_lossy(&out).into_owned()
}

/// The pre-tool-use hook for a Write of `rel` in `dir`: the assertion on its answer.
fn write_hook(dir: &Path, rel: &str) -> assert_cmd::assert::Assert {
    let payload = json!({
        "tool_name": "Write",
        "cwd": dir,
        "permission_mode": "auto",
        "tool_input": { "file_path": dir.join(rel), "content": "x" },
    });
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .assert()
}

/// Writes the five sections of `key` in `dir`, confirms them, sets `[check]` and commits a Plan step
/// closed by a word commit: the next action is then `run-check`.
fn build_ready(dir: &Path, key: &str) {
    set_section(dir, key, "Description", "### Frame\n\nThe problem.");
    set_section(dir, key, "Spec", "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | The spec. | t |");
    set_section(dir, key, "Design", "The design.");
    set_section(dir, key, "Proof", "The proof.");
    set_section(dir, key, "Plan", "Route: light, auto.\n\n1. One.");
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 900\n");
    std::fs::write(&toml, text).unwrap();
    for section in ["spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", section]).assert().success();
    }
    write_commit(dir, "src/note.txt", "note\n");
    git_in(
        dir,
        &["commit", "-q", "--allow-empty", "-m", &format!("{key} step 1 skip: nothing")],
    );
}

const DEPEND_B: &str = "next: dependency-review — stapel depends ABC-2";
const RUN_CHECK_B: &str = "next: run-check — stapel check ABC-2";

/// The stop file of the pair: ABC-2 waits for ABC-1.
fn stop_file(pair: &Pair) -> PathBuf {
    pair.repo
        .path()
        .join(".git/stapel/stops/ABC-2/ABC-1-dependency.json")
}

/// The `round:` line of `stapel depends` in `dir`, without its label.
fn round_of(dir: &Path) -> String {
    let out = stapel(dir).arg("depends").assert().success().get_output().stdout.clone();
    let text = String::from_utf8(out).unwrap();
    text.lines()
        .find_map(|l| l.strip_prefix("round: "))
        .unwrap_or_else(|| panic!("no round line: {text}"))
        .to_string()
}

/// A dependency record of ABC-2.
fn record(id: &str, round: &str, severity: &str, waits: Option<&str>, claim: &str) -> Value {
    let mut v = json!({
        "id": id,
        "ticket": "ABC-2",
        "stage": "dependency",
        "round": round,
        "role": "depends",
        "severity": severity,
        "promise": "inside",
        "claim": claim,
        "catchable_at": "spec",
        "fate": "defer",
    });
    if let Some(waits) = waits {
        v["waits"] = json!(waits);
    }
    v
}

/// `stapel findings <verb> FILE` in `dir` with the lines of `records`, the file outside the tree.
fn put_records(dir: &Path, verb: &str, records: &[Value]) {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("in.jsonl");
    let text: String = records.iter().map(|r| format!("{r}\n")).collect();
    std::fs::write(&file, text).unwrap();
    stapel(dir)
        .args(["findings", verb])
        .arg(&file)
        .assert()
        .success();
}

/// The review of the pair's current round returned `records`.
fn review_returns(pair: &Pair, records: &[Value]) {
    put_records(&pair.b, "import", records);
}

/// A LOW record that finds no dependency.
fn nothing_found(id: &str, round: &str) -> Value {
    record(id, round, "LOW", None, "no dependency found")
}

fn stop_kind(pair: &Pair) -> String {
    let text = std::fs::read_to_string(stop_file(pair)).expect("the stop file");
    let v: Value = serde_json::from_str(&text).unwrap();
    assert!(v["files"].is_array(), "{text}");
    assert!(v["at"].is_string(), "{text}");
    v["kind"].as_str().unwrap().to_string()
}

/// The `stops` list of the stop file of the pair as sorted (kind, claim) pairs.
fn stop_entries(pair: &Pair) -> Vec<(String, String)> {
    let text = std::fs::read_to_string(stop_file(pair)).expect("the stop file");
    let v: Value = serde_json::from_str(&text).unwrap();
    let mut out: Vec<(String, String)> = v["stops"]
        .as_array()
        .unwrap_or_else(|| panic!("no stops list: {text}"))
        .iter()
        .map(|e| {
            (
                e["kind"].as_str().unwrap().to_string(),
                e["claim"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    out.sort();
    out
}

/// Replaces the hash of the `spec` confirmation of `key` in `dir`.
fn set_hash(dir: &Path, key: &str, hash: &str) {
    let path = dir.join(format!(".stapel/tickets/{key}/state.json"));
    let mut state: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    state["confirmations"][0]["hash"] = json!(hash);
    std::fs::write(&path, state.to_string()).unwrap();
}

#[test]
fn dependency_review_named() {
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let b = pair.b.as_path();

    // No record of the round: the action, and a denied code write; `.stapel/` stays open.
    let said = next(b);
    assert!(said.lines().any(|l| l == DEPEND_B), "{said}");
    assert!(!said.contains("run-check"), "{said}");
    write_hook(b, "crates/x.rs")
        .code(2)
        .stderr(predicates::str::contains("dependency review"));
    write_hook(b, ".stapel/note.md").success();

    // `stapel depends` without KEY takes the branch ticket and prints the pack and the round.
    let out = stapel(b).arg("depends").assert().success().get_output().stdout.clone();
    let text = String::from_utf8(out).unwrap();
    assert!(
        text.lines()
            .any(|l| l == "pack: .stapel/scratch/depends/ABC-2-ABC-1/pack.md"),
        "{text}"
    );
    let state = common::state_json(b, "ABC-2");
    let hash = state["confirmations"]
        .as_array()
        .unwrap()
        .iter()
        .rfind(|c| c["section"] == "spec")
        .unwrap()["hash"]
        .as_str()
        .unwrap()
        .to_string();
    let hex: String = hash
        .trim_start_matches("sha256:")
        .chars()
        .take(8)
        .collect();
    assert!(
        text.lines().any(|l| l == format!("round: ABC-1:h:{hex}")),
        "{text}"
    );
    assert!(b.join(".stapel/scratch/depends/ABC-2-ABC-1/pack.md").is_file());

    // A record of the round: the action goes away and the write passes.
    let round = round_of(b);
    review_returns(&pair, &[nothing_found("D-1", &round)]);
    let said = next(b);
    assert!(said.lines().any(|l| l == RUN_CHECK_B), "{said}");
    assert!(!said.contains("dependency-review"), "{said}");
    write_hook(b, "crates/x.rs").success();

    // The earlier ticket has no earlier parallel ticket: the refusal, exit 2.
    stapel(&pair.a)
        .arg("depends")
        .assert()
        .code(2)
        .stderr(predicates::str::contains("ABC-1 has no earlier parallel ticket"));
    stapel(&pair.a)
        .args(["depends", "ABC-1"])
        .assert()
        .code(2)
        .stderr(predicates::str::contains("ABC-1 has no earlier parallel ticket"));

    // A KEY of another ticket than the branch ticket is refused.
    stapel(b).args(["depends", "ABC-1"]).assert().code(2);
}

#[test]
fn pack_holds_both_tickets() {
    let pair = two_ticket_worktrees();
    let (a, b) = (pair.a.as_path(), pair.b.as_path());
    set_section(a, "ABC-1", "Description", "### Frame\n\nProblem of the first.");
    set_section(
        a,
        "ABC-1",
        "Spec",
        "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | WHEN a THE first criterion holds. | `t::a` |",
    );
    set_section(
        a,
        "ABC-1",
        "Plan",
        "Route: light, auto.\n\n1. Change `src/shared.txt` and `crates/zzz/lib.rs` (AC-1; test `t::a`).",
    );
    set_section(b, "ABC-2", "Description", "### Frame\n\nProblem of the second.");
    set_section(
        b,
        "ABC-2",
        "Spec",
        "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | WHEN b THE second criterion holds. | `t::b` |",
    );
    set_section(
        b,
        "ABC-2",
        "Plan",
        "Route: light, auto.\n\n1. Change `src/main.rs` and `src/shared.txt` (AC-1).",
    );
    write_commit(
        a,
        "src/shared.txt",
        &(1..=10)
            .map(|i| if i == 2 { "from a\n".to_string() } else { format!("line {i}\n") })
            .collect::<String>(),
    );
    write_commit(
        b,
        "src/main.rs",
        &(1..=20)
            .map(|i| if i == 1 { "from b\n".to_string() } else { format!("line {i}\n") })
            .collect::<String>(),
    );

    let out = stapel(b).arg("depends").assert().success().get_output().stdout.clone();
    let text = String::from_utf8(out).unwrap();
    let path = text
        .lines()
        .find_map(|l| l.strip_prefix("pack: "))
        .unwrap_or_else(|| panic!("no pack line: {text}"));
    assert!(text.contains("round: ABC-1:h:h"), "{text}");
    let pack = std::fs::read_to_string(b.join(path)).unwrap();

    // Both Frames, criteria and Plans.
    for needle in [
        "Problem of the first.",
        "Problem of the second.",
        "WHEN a THE first criterion holds.",
        "WHEN b THE second criterion holds.",
        "Change `src/shared.txt` and `crates/zzz/lib.rs`",
        "Change `src/main.rs`",
    ] {
        assert!(pack.contains(needle), "{needle}: {pack}");
    }
    // The named files of both Plans, each from its own checkout; a test name is no file.
    assert!(pack.contains("from a"), "{pack}");
    assert!(pack.contains("from b"), "{pack}");
    assert!(pack.contains("src/shared.txt"), "{pack}");
    assert!(pack.contains("src/main.rs"), "{pack}");
    assert!(pack.contains("crates/zzz/lib.rs"), "{pack}");
    // The earlier ticket's diff against the base branch.
    assert!(pack.contains("diff --git a/src/shared.txt b/src/shared.txt"), "{pack}");
    assert!(pack.contains("+from a"), "{pack}");
    assert!(!pack.contains("+from b"), "{pack}");

    // The pack folder leaves no change in the tree.
    let status = git_in(b, &["status", "--porcelain", "--untracked-files=all"]);
    assert!(!status.contains("scratch"), "{status}");
}

#[test]
fn confirmed_dependency_stops() {
    // A MEDIUM record with `waits`: the kind of the stop is that of its waits; the strongest one of
    // several wins: `code`, then `spec`, then `merge`. The file lists each record with its claim.
    for (waits, kind) in [
        (vec!["spec"], "spec"),
        (vec!["merge"], "merge"),
        (vec!["code"], "code"),
        (vec!["spec", "merge"], "spec"),
        (vec!["merge", "code", "spec"], "code"),
    ] {
        let pair = two_ticket_worktrees();
        build_ready(&pair.b, "ABC-2");
        let round = round_of(&pair.b);
        assert!(!stop_file(&pair).exists());
        let records: Vec<Value> = waits
            .iter()
            .enumerate()
            .map(|(i, w)| record(&format!("D-{i}"), &round, "MEDIUM", Some(w), "a dependency"))
            .collect();
        review_returns(&pair, &records);
        assert_eq!(stop_kind(&pair), kind, "{waits:?}");
        let listed: Vec<(String, String)> = stop_entries(&pair);
        let mut want: Vec<(String, String)> = waits
            .iter()
            .map(|w| (w.to_string(), "a dependency".to_string()))
            .collect();
        want.sort();
        assert_eq!(listed, want, "{waits:?}");
    }

    // A verdict of the triage grades the record: `medium` keeps the stop.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let round = round_of(&pair.b);
    review_returns(&pair, &[record("D-1", &round, "HIGH", Some("spec"), "a dependency")]);
    put_records(
        &pair.b,
        "triage",
        &[json!({"id": "D-1", "ticket": "ABC-2", "fate": "defer", "verdict": "medium"})],
    );
    assert_eq!(stop_kind(&pair), "spec");

    // A HIGH record whose `waits` a triage edit lost: the stop has the kind `code` (D14-4).
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let round = round_of(&pair.b);
    review_returns(&pair, &[record("D-1", &round, "HIGH", Some("spec"), "a dependency")]);
    assert_eq!(stop_kind(&pair), "spec");
    let findings = pair.b.join(".stapel/tickets/ABC-2/findings.jsonl");
    let lost: String = std::fs::read_to_string(&findings)
        .unwrap()
        .lines()
        .map(|l| {
            let mut v: Value = serde_json::from_str(l).unwrap();
            v.as_object_mut().unwrap().remove("waits");
            format!("{v}\n")
        })
        .collect();
    std::fs::write(&findings, lost).unwrap();
    put_records(
        &pair.b,
        "triage",
        &[json!({"id": "D-1", "ticket": "ABC-2", "fate": "defer", "verdict": "high"})],
    );
    assert_eq!(stop_kind(&pair), "code");

    // Only LOW records: no stop.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let round = round_of(&pair.b);
    review_returns(&pair, &[nothing_found("D-1", &round)]);
    assert!(!stop_file(&pair).exists());
    let said = next(&pair.b);
    assert!(said.lines().any(|l| l == RUN_CHECK_B), "{said}");

    // The earlier spec confirmed again: a new round, and the review is asked again.
    set_hash(&pair.a, "ABC-1", "feedfacefeedface");
    let said = next(&pair.b);
    assert!(said.lines().any(|l| l == DEPEND_B), "{said}");
    assert_ne!(round_of(&pair.b), round);
    write_hook(&pair.b, "crates/x.rs").code(2);
}

#[test]
fn false_verdict_lifts_the_stop() {
    // A triage with the verdict `false` and a refutation removes the stop.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let round = round_of(&pair.b);
    review_returns(&pair, &[record("D-1", &round, "MEDIUM", Some("merge"), "a dependency")]);
    assert_eq!(stop_kind(&pair), "merge");
    put_records(
        &pair.b,
        "triage",
        &[json!({
            "id": "D-1",
            "ticket": "ABC-2",
            "fate": "no-change",
            "verdict": "false",
            "evidence": "the two tickets touch no common file",
        })],
    );
    assert!(!stop_file(&pair).exists());
    let said = next(&pair.b);
    assert!(said.lines().any(|l| l == RUN_CHECK_B), "{said}");

    // One false and one kept record: the stop stays, with the kind of the kept record.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let round = round_of(&pair.b);
    review_returns(
        &pair,
        &[
            record("D-1", &round, "MEDIUM", Some("merge"), "a dependency"),
            record("D-2", &round, "MEDIUM", Some("spec"), "another dependency"),
        ],
    );
    assert_eq!(stop_kind(&pair), "spec");
    put_records(
        &pair.b,
        "triage",
        &[json!({
            "id": "D-1",
            "ticket": "ABC-2",
            "fate": "no-change",
            "verdict": "false",
            "evidence": "the two tickets touch no common file",
        })],
    );
    assert_eq!(stop_kind(&pair), "spec");
    assert_eq!(
        stop_entries(&pair),
        vec![("spec".to_string(), "another dependency".to_string())]
    );

    // A new round with only `no dependency found`: the stop is removed.
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let round = round_of(&pair.b);
    review_returns(&pair, &[record("D-1", &round, "HIGH", Some("merge"), "a dependency")]);
    assert_eq!(stop_kind(&pair), "merge");
    set_hash(&pair.a, "ABC-1", "feedfacefeedface");
    let new_round = round_of(&pair.b);
    assert_ne!(new_round, round);
    review_returns(&pair, &[nothing_found("D-2", &new_round)]);
    assert!(!stop_file(&pair).exists());
}

#[test]
fn merge_review_after_merge_main() {
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let b = pair.b.as_path();
    let main = pair.repo.path();
    let round = round_of(b);
    review_returns(&pair, &[nothing_found("D-1", &round)]);

    // The base branch gains a close of ABC-1; ABC-2 merges it.
    let base = git_in(main, &["symbolic-ref", "--short", "HEAD"]).trim().to_string();
    let close_on_base = |key: &str| {
        let rel = format!(".stapel/tickets/{key}/state.json");
        let path = main.join(&rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let closed = json!({
            "key": key,
            "closed": {"by": "test-user", "at": "2026-01-02T10:00:00Z", "reason": "done"},
        });
        std::fs::write(&path, closed.to_string()).unwrap();
        git_in(main, &["add", &rel]);
        git_in(main, &["commit", "-q", "-m", "close"]);
    };
    let pass_at_head = || {
        let head = git_in(b, &["rev-parse", "HEAD"]).trim().to_string();
        let rec = json!({
            "v": 1, "kind": "check", "id": "c1", "at": "2026-10-19T10:00:00Z",
            "ticket": "ABC-2", "head": head, "result": "pass", "steps": [],
        });
        std::fs::write(b.join(".stapel/tickets/ABC-2/runs.jsonl"), format!("{rec}\n")).unwrap();
    };
    let merge_round = || {
        let merge = git_in(b, &["rev-list", "--merges", "-n", "1", "HEAD"]);
        format!("merge:{}", &merge.trim()[..8])
    };
    close_on_base("ABC-1");
    git_in(b, &["merge", "-q", "--no-edit", &base]);
    let first = merge_round();

    // The code review was done before the merge and stays valid.
    set_section(b, "ABC-2", "Review", "Reviewed: no findings.");
    set_section(b, "ABC-2", "Summary", "Done.");
    git_in(b, &["add", "-A"]);
    git_in(b, &["commit", "-q", "-m", "ABC-2: review and summary"]);
    pass_at_head();
    let ask = |round: &str| format!("next: code-review — stapel review start ABC-2 --round {round}");
    let said = next(b);
    assert!(said.lines().any(|l| l == ask("merge")), "{said}");

    // `close` refuses until the merge round has an import.
    stapel(b)
        .args(["close", "ABC-2", "--reason", "done"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("merge review"));

    // The pack holds the ticket diff against the base branch and the merge diff.
    stapel(b)
        .args(["review", "start", "ABC-2", "--round", "merge"])
        .assert()
        .success();
    let folder = b.join(".stapel/scratch/review/ABC-2-rmerge");
    let pack = std::fs::read_to_string(folder.join("pack.md")).unwrap();
    assert!(pack.contains(&first), "{pack}");
    let ticket_diff = std::fs::read_to_string(folder.join("diff.patch")).unwrap();
    assert!(ticket_diff.contains("src/note.txt"), "{ticket_diff}");
    assert!(!ticket_diff.contains("tickets/ABC-1/state.json"), "{ticket_diff}");
    let merge_diff = std::fs::read_to_string(folder.join("merge.patch")).unwrap();
    assert!(merge_diff.contains("tickets/ABC-1/state.json"), "{merge_diff}");
    assert!(!merge_diff.contains("src/note.txt"), "{merge_diff}");
    assert!(std::fs::read_to_string(b.join(".stapel/scratch/review/ABC-2-rmerge/pack.md")).is_ok());
    let said = next(b);
    assert!(said.lines().any(|l| l == ask("merge")), "{said}");

    // An import of that merge round: the close is allowed.
    let mut found = nothing_found("M-1", &first);
    found["stage"] = json!("code-review");
    found["role"] = json!("reviewer");
    put_records(b, "import", &[found]);
    let said = next(b);
    assert!(
        said.lines().any(|l| l.starts_with("next: close — ")),
        "{said}"
    );
    assert!(!said.contains("--round merge"), "{said}");

    // A second merge of main with a third ticket's close asks again.
    close_on_base("ABC-3");
    git_in(b, &["merge", "-q", "--no-edit", &base]);
    let second = merge_round();
    assert_ne!(first, second);
    pass_at_head();
    let said = next(b);
    assert!(said.lines().any(|l| l == ask("merge")), "{said}");
    stapel(b)
        .args(["close", "ABC-2", "--reason", "done"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("merge review"));
    stapel(b)
        .args(["review", "start", "ABC-2", "--round", "merge"])
        .assert()
        .success();
    let pack = std::fs::read_to_string(folder.join("pack.md")).unwrap();
    assert!(pack.contains(&second), "{pack}");
    let mut found = nothing_found("M-2", &second);
    found["stage"] = json!("code-review");
    found["role"] = json!("reviewer");
    put_records(b, "import", &[found]);
    stapel(b)
        .args(["close", "ABC-2", "--reason", "done"])
        .assert()
        .success();

    // Merge round bound (E-1): main holds a `--no-ff` merge of a closed ticket before `stapel new`;
    // the new ticket never merges main, so it has no merge round.
    let side = tempfile::tempdir().unwrap();
    let side_dir = side.path().join("side");
    git_in(
        main,
        &["worktree", "add", "-q", "-b", "side", side_dir.to_str().unwrap()],
    );
    let rel = ".stapel/tickets/ABC-9/state.json";
    let path = side_dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let closed = json!({
        "key": "ABC-9",
        "closed": {"by": "test-user", "at": "2026-01-02T10:00:00Z", "reason": "done"},
    });
    std::fs::write(&path, closed.to_string()).unwrap();
    git_in(&side_dir, &["add", rel]);
    git_in(&side_dir, &["commit", "-q", "-m", "close ABC-9"]);
    git_in(main, &["merge", "-q", "--no-ff", "-m", "merge ABC-9", "side"]);
    stapel(main).args(["new", "Third"]).assert().success();
    let c = main.join(".claude/worktrees/ABC-10");
    assert!(c.is_dir(), "no worktree {}", c.display());
    set_section(&c, "ABC-10", "Spec", "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | The spec. | t |");
    git_in(&c, &["add", "-A"]);
    git_in(&c, &["commit", "-q", "-m", "ABC-10: ticket"]);
    stapel(&c)
        .args(["review", "start", "ABC-10", "--round", "merge"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("no merge of"));
    let said = next(&c);
    assert!(!said.contains("--round merge"), "{said}");
    let out = stapel(&c)
        .args(["close", "ABC-10", "--reason", "done"])
        .assert()
        .get_output()
        .stderr
        .clone();
    let err = String::from_utf8_lossy(&out);
    assert!(!err.contains("merge review"), "{err}");
}

#[test]
fn stop_edges() {
    // A pending round and a stop at once: `dependency-review` comes before `wait`, in next and in
    // the guard; the older round's stop stays until the new round has a record (D14-1, D14-2).
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let round = round_of(&pair.b);
    review_returns(&pair, &[record("D-1", &round, "MEDIUM", Some("spec"), "a dependency")]);
    assert_eq!(stop_kind(&pair), "spec");
    set_hash(&pair.a, "ABC-1", "feedfacefeedface");
    let new_round = round_of(&pair.b);
    assert_ne!(new_round, round);
    assert!(stop_file(&pair).exists());
    let said = next(&pair.b);
    assert!(said.lines().any(|l| l == DEPEND_B), "{said}");
    assert!(!said.lines().any(|l| l.starts_with("next: wait")), "{said}");
    write_hook(&pair.b, "crates/x.rs")
        .code(2)
        .stderr(predicates::str::contains("stapel depends"));
    // The stop of the older round stays while the new round has no record.
    assert_eq!(stop_kind(&pair), "spec");

    // Records in the old and in the new round: only the new round counts.
    review_returns(&pair, &[record("D-2", &new_round, "MEDIUM", Some("merge"), "again")]);
    assert_eq!(stop_kind(&pair), "merge");
    let said = next(&pair.b);
    assert!(!said.lines().any(|l| l == DEPEND_B), "{said}");

    // A triage that grades the only record down to LOW lifts the stop (D14-6).
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let round = round_of(&pair.b);
    review_returns(&pair, &[record("D-1", &round, "HIGH", Some("merge"), "a dependency")]);
    assert_eq!(stop_kind(&pair), "merge");
    put_records(
        &pair.b,
        "triage",
        &[json!({"id": "D-1", "ticket": "ABC-2", "fate": "defer", "verdict": "low"})],
    );
    assert!(!stop_file(&pair).exists());
    let said = next(&pair.b);
    assert!(said.lines().any(|l| l == RUN_CHECK_B), "{said}");
}

#[test]
fn pack_cut() {
    let pair = two_ticket_worktrees();
    let (a, b) = (pair.a.as_path(), pair.b.as_path());
    set_section(
        a,
        "ABC-1",
        "Plan",
        "Route: light, auto.\n\n1. Change `src/big.txt`, `src/gone.txt` and `src/blob.bin` (AC-1).",
    );
    set_section(b, "ABC-2", "Description", "### Frame\n\nProblem of the second.");
    set_section(
        b,
        "ABC-2",
        "Plan",
        "Route: light, auto.\n\n1. Change `src/main.rs` and `src/big.txt` (AC-1).",
    );
    // 70 KiB: the head is kept, the tail after 64 KiB is not.
    let mut big = String::from("HEADMARK\n");
    while big.len() < 70 * 1024 - 9 {
        big.push_str("0123456789012345678901234567890123456789012345678901234567890123\n");
    }
    big.push_str("TAILMARK\n");
    assert!(big.len() > 70 * 1024 - 100);
    write_commit(a, "src/big.txt", &big);
    // Not UTF-8.
    /// A small file that is not UTF-8.
    fn dir_blob() -> Vec<u8> {
        vec![0xff, 0xfe, 0x00, 0xc3, 0x28, 0x41]
    }
    let blob = dir_blob();
    std::fs::write(a.join("src/blob.bin"), &blob).unwrap();
    git_in(a, &["add", "-A"]);
    git_in(a, &["commit", "-q", "-m", "blob"]);
    write_commit(b, "src/main.rs", "fn main() {}\n");

    let out = stapel(b).arg("depends").assert().success().get_output().stdout.clone();
    let text = String::from_utf8(out).unwrap();
    let path = text
        .lines()
        .find_map(|l| l.strip_prefix("pack: "))
        .unwrap_or_else(|| panic!("no pack line: {text}"));
    let pack = std::fs::read_to_string(b.join(path)).unwrap();

    let big_part = pack
        .split("#### src/big.txt")
        .nth(1)
        .unwrap_or_else(|| panic!("no big.txt part: {pack}"));
    let big_part = big_part.split("\n#### ").next().unwrap();
    assert!(big_part.contains("HEADMARK"), "{big_part}");
    assert!(!big_part.contains("TAILMARK"), "{big_part}");
    assert!(big_part.contains("(cut after 65536 bytes)"), "{big_part}");
    assert!(big_part.len() < 66 * 1024 + 200, "{}", big_part.len());

    let gone = pack.split("#### src/gone.txt").nth(1).unwrap_or_else(|| panic!("{pack}"));
    let gone = gone.split("\n#### ").next().unwrap();
    assert!(gone.contains("(no such file in this checkout)"), "{gone}");

    let blob_part = pack.split("#### src/blob.bin").nth(1).unwrap_or_else(|| panic!("{pack}"));
    let blob_part = blob_part.split("\n#### ").next().unwrap();
    assert!(blob_part.contains("(not UTF-8 text)"), "{blob_part}");
}

#[test]
fn merge_review_edges() {
    // The merge ask comes before the summary; round-1 findings imported before the merge stay
    // valid; `close` with a grant still refuses; a stale first-round import does not satisfy a
    // later merge round (D15-1, D15-3).
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let b = pair.b.as_path();
    let main = pair.repo.path();
    let round = round_of(b);
    review_returns(&pair, &[nothing_found("D-1", &round)]);

    // A numeric code review round is imported before the merge.
    let mut r1 = nothing_found("R-1", "1");
    r1["stage"] = json!("code-review");
    r1["role"] = json!("reviewer");
    put_records(b, "import", &[r1]);

    let base = git_in(main, &["symbolic-ref", "--short", "HEAD"]).trim().to_string();
    let close_on_base = |key: &str| {
        let rel = format!(".stapel/tickets/{key}/state.json");
        let path = main.join(&rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let closed = json!({
            "key": key,
            "closed": {"by": "test-user", "at": "2026-01-02T10:00:00Z", "reason": "done"},
        });
        std::fs::write(&path, closed.to_string()).unwrap();
        git_in(main, &["add", &rel]);
        git_in(main, &["commit", "-q", "-m", "close"]);
    };
    let pass_at_head = || {
        let head = git_in(b, &["rev-parse", "HEAD"]).trim().to_string();
        let rec = json!({
            "v": 1, "kind": "check", "id": "c1", "at": "2026-10-19T10:00:00Z",
            "ticket": "ABC-2", "head": head, "result": "pass", "steps": [],
        });
        std::fs::write(b.join(".stapel/tickets/ABC-2/runs.jsonl"), format!("{rec}\n")).unwrap();
    };
    let merge_round = || {
        let merge = git_in(b, &["rev-list", "--merges", "-n", "1", "HEAD"]);
        format!("merge:{}", &merge.trim()[..8])
    };
    let ask = "next: code-review — stapel review start ABC-2 --round merge";
    close_on_base("ABC-1");
    git_in(b, &["merge", "-q", "--no-edit", &base]);
    let first = merge_round();
    set_section(b, "ABC-2", "Review", "Reviewed: no findings.");
    git_in(b, &["add", "-A"]);
    git_in(b, &["commit", "-q", "-m", "ABC-2: review"]);
    pass_at_head();

    // No summary yet: the merge ask comes first, and the round-1 import is not asked again.
    let said = next(b);
    assert!(said.lines().any(|l| l == ask), "{said}");
    assert!(!said.contains("write-summary"), "{said}");
    assert!(!said.contains("--round 1"), "{said}");

    // `close` with a grant refuses on the merge review before it looks at the grant.
    stapel(b)
        .args(["close", "ABC-2", "--reason", "done", "--grant", "bogus"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("merge review"));

    // The base branch gains a commit after the merge: the merge pack does not show it (W-6).
    std::fs::write(main.join("later.txt"), "LATERMARK\n").unwrap();
    git_in(main, &["add", "later.txt"]);
    git_in(main, &["commit", "-q", "-m", "later"]);
    stapel(b)
        .args(["review", "start", "ABC-2", "--round", "merge"])
        .assert()
        .success();
    let folder = b.join(".stapel/scratch/review/ABC-2-rmerge");
    let ticket_diff = std::fs::read_to_string(folder.join("diff.patch")).unwrap();
    assert!(ticket_diff.contains("src/note.txt"), "{ticket_diff}");
    assert!(!ticket_diff.contains("later.txt"), "{ticket_diff}");
    let merge_diff = std::fs::read_to_string(folder.join("merge.patch")).unwrap();
    assert!(merge_diff.contains("tickets/ABC-1/state.json"), "{merge_diff}");
    assert!(!merge_diff.contains("later.txt"), "{merge_diff}");

    // The import of the first merge round satisfies it; the summary is asked next.
    let mut m1 = nothing_found("M-1", &first);
    m1["stage"] = json!("code-review");
    m1["role"] = json!("reviewer");
    put_records(b, "import", &[m1]);
    let said = next(b);
    assert!(!said.contains("--round merge"), "{said}");
    assert!(said.contains("write-summary"), "{said}");

    // A second merge round: the import of the first one does not satisfy it.
    close_on_base("ABC-3");
    git_in(b, &["merge", "-q", "--no-edit", &base]);
    let second = merge_round();
    assert_ne!(first, second);
    pass_at_head();
    let said = next(b);
    assert!(said.lines().any(|l| l == ask), "{said}");
    stapel(b)
        .args(["close", "ABC-2", "--reason", "done", "--grant", "bogus"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("merge review"));
}

// STP-27 AC-18, D53-2: with the merge round due, `next ABC-1` names no merge review.
#[test]
fn foreign_key_no_merge_review() {
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let b = pair.b.as_path();
    let main = pair.repo.path();
    let round = round_of(b);
    review_returns(&pair, &[nothing_found("D-1", &round)]);

    // The ABC-1 folder is present in the ABC-2 worktree.
    let folder = b.join(".stapel/tickets/ABC-1");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::copy(
        pair.a.join(".stapel/tickets/ABC-1/ticket.md"),
        folder.join("ticket.md"),
    )
    .unwrap();
    git_in(b, &["add", "-A"]);
    git_in(b, &["commit", "-q", "-m", "ABC-1 folder"]);

    // The base branch gains a close of ABC-1; ABC-2 merges it.
    let base = git_in(main, &["symbolic-ref", "--short", "HEAD"]).trim().to_string();
    let rel = ".stapel/tickets/ABC-1/state.json";
    let mut closed: Value =
        serde_json::from_str(&std::fs::read_to_string(pair.a.join(rel)).unwrap()).unwrap();
    closed["closed"] =
        json!({"by": "test-user", "at": "2026-01-02T10:00:00Z", "reason": "done"});
    std::fs::create_dir_all(main.join(".stapel/tickets/ABC-1")).unwrap();
    std::fs::write(main.join(rel), closed.to_string()).unwrap();
    git_in(main, &["add", rel]);
    git_in(main, &["commit", "-q", "-m", "close"]);
    git_in(b, &["merge", "-q", "--no-edit", &base]);

    // The code review was done and the check passes at HEAD: the merge round is due.
    set_section(b, "ABC-2", "Review", "Reviewed: no findings.");
    set_section(b, "ABC-2", "Summary", "Done.");
    git_in(b, &["add", "-A"]);
    git_in(b, &["commit", "-q", "-m", "ABC-2: review and summary"]);
    let head = git_in(b, &["rev-parse", "HEAD"]).trim().to_string();
    let rec = json!({
        "v": 1, "kind": "check", "id": "c1", "at": "2026-10-19T10:00:00Z",
        "ticket": "ABC-2", "head": head, "result": "pass", "steps": [],
    });
    std::fs::write(b.join(".stapel/tickets/ABC-2/runs.jsonl"), format!("{rec}\n")).unwrap();

    let said = next(b);
    assert!(said.contains("--round merge"), "the merge round is due: {said}");

    let out = stapel(b).args(["next", "ABC-1"]).assert().success().get_output().stdout.clone();
    let said = String::from_utf8_lossy(&out).into_owned();
    assert!(!said.contains("--round merge"), "{said}");
    assert!(!said.contains("merge-review"), "{said}");
    assert!(!said.contains("merge-main"), "{said}");
    assert!(!said.contains("ABC-2"), "{said}");
}

/// The Frame of a Description with `promise` as the closed list.
fn frame(promise: &str) -> String {
    format!(
        "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n**Risk tags:** `guard`.\n\n\
         **Non-goals.** None.\n\n**Promise (closed list).** {promise}\n\n**Size.** Small."
    )
}

/// Gives the `stapel.toml` of `dir` a Description section, as the starter has it.
fn with_description(dir: &Path) {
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
}

/// Confirms the sections of `dir` that the Description does not stand for, and commits the tree.
fn reconfirm(dir: &Path) {
    for section in ["spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", section]).assert().success();
    }
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "--allow-empty", "-m", "wip"]);
}

/// Confirms the Description of `dir`, then the sections that wait for it.
fn confirm_description(dir: &Path) {
    stapel(dir).args(["ok", "description"]).assert().success();
    reconfirm(dir);
}

/// Sets a section of `key` in `dir`, confirms the others and commits.
fn change(dir: &Path, key: &str, title: &str, body: &str) {
    set_section(dir, key, title, body);
    reconfirm(dir);
}

/// The Half of the earlier ticket and that of the later ticket in the round of ABC-2.
fn halves(dir: &Path) -> (String, String) {
    let round = round_of(dir);
    let parts: Vec<&str> = round.split(':').collect();
    assert_eq!(parts.len(), 3, "{round}");
    (parts[1].to_string(), parts[2].to_string())
}

// AC-1
#[test]
fn round_follows_contract_and_files() {
    let pair = two_ticket_worktrees();
    let (a, b) = (pair.a.as_path(), pair.b.as_path());
    for (dir, key) in [(a, "ABC-1"), (b, "ABC-2")] {
        with_description(dir);
        set_section(dir, key, "Description", &frame("One item."));
        set_section(dir, key, "Spec", "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | The spec. | t |");
        set_section(dir, key, "Design", "The design.");
        set_section(dir, key, "Proof", "The proof.");
        set_section(dir, key, "Plan", "Route: light, auto.\n\n1. One.");
    }
    let toml = b.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 900\n");
    std::fs::write(&toml, text).unwrap();
    for dir in [a, b] {
        stapel(dir).args(["ok", "description"]).assert().success();
    }
    for dir in [a, b] {
        reconfirm(dir);
    }
    git_in(b, &["commit", "-q", "--allow-empty", "-m", "ABC-2 step 1 skip: nothing"]);

    // A round with a record of the review: no new review is asked.
    let (half_a, half_b) = halves(b);
    let round = round_of(b);
    review_returns(&pair, &[nothing_found("D-1", &round)]);
    let said = next(b);
    assert!(said.lines().any(|l| l == RUN_CHECK_B), "{said}");

    // Round stays: a changed criterion, Design, Proof and Plan words, in the later and in the earlier
    // ticket, and a promise that is edited and not confirmed.
    let table = "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | Another criterion. | t |";
    change(b, "ABC-2", "Spec", table);
    change(b, "ABC-2", "Design", "Another design.");
    change(b, "ABC-2", "Proof", "Another proof.");
    change(b, "ABC-2", "Plan", "Route: light, auto.\n\n1. Other words.");
    change(a, "ABC-1", "Spec", table);
    change(a, "ABC-1", "Design", "Another design.");
    set_section(b, "ABC-2", "Description", &frame("An edited promise."));
    git_in(b, &["add", "-A"]);
    git_in(b, &["commit", "-q", "--allow-empty", "-m", "wip"]);
    assert_eq!(halves(b), (half_a.clone(), half_b.clone()), "the round stays");

    // Round changes: a new promise, confirmed, in the later and in the earlier ticket.
    confirm_description(b);
    let (_, new_b) = halves(b);
    assert_ne!(new_b, half_b, "a new promise of the later ticket");
    let said = next(b);
    assert!(said.lines().any(|l| l == DEPEND_B), "{said}");
    review_returns(&pair, &[nothing_found("D-2", &round_of(b))]);
    set_section(a, "ABC-1", "Description", &frame("An earlier promise."));
    confirm_description(a);
    let (new_a, same_b) = halves(b);
    assert_ne!(new_a, half_a, "a new promise of the earlier ticket");
    assert_eq!(same_b, new_b);
    let said = next(b);
    assert!(said.lines().any(|l| l == DEPEND_B), "{said}");

    // Files: a file in the Plan changes the round, the same set in another order and with a file
    // named twice does not, a file taken out or added does.
    let before = halves(b);
    change(b, "ABC-2", "Plan", "Route: light, auto.\n\n1. Edit `src/a.rs` and `src/b.rs`.");
    let two = halves(b);
    assert_ne!(two, before, "a file added to a Plan");
    change(b, "ABC-2", "Plan", "Route: light, auto.\n\n1. Edit `src/b.rs`, `src/a.rs`, `src/b.rs`.");
    assert_eq!(halves(b), two, "the same files in another order, one twice");
    change(b, "ABC-2", "Plan", "Route: light, auto.\n\n1. Edit `src/a.rs`.");
    let one = halves(b);
    assert_ne!(one, two, "a file taken out of a Plan");
    change(b, "ABC-2", "Plan", "Route: light, auto.\n\n1. Edit `src/a.rs` and `src/c.rs`.");
    assert_ne!(halves(b), one, "a file added to a Plan");
    let (_, files_b) = halves(b);
    let (files_a, _) = halves(b);
    let said = next(b);
    assert!(said.lines().any(|l| l == DEPEND_B), "{said}");

    // Another title of the Plan in `stapel.toml`: the files are read from that section, so the round
    // stays with a new title and changes when a file is added to it.
    let retitle = |from: &str, to: &str| {
        let toml = b.join(".stapel/stapel.toml");
        let config = std::fs::read_to_string(&toml).unwrap();
        let old = format!("title = \"{from}\"");
        assert!(config.contains(&old), "{config}");
        std::fs::write(&toml, config.replacen(&old, &format!("title = \"{to}\""), 1)).unwrap();
        let ticket = b.join(".stapel/tickets/ABC-2/ticket.md");
        let text = std::fs::read_to_string(&ticket).unwrap();
        std::fs::write(&ticket, text.replacen(&format!("## {from}\n"), &format!("## {to}\n"), 1))
            .unwrap();
        reconfirm(b);
    };
    let kept = halves(b);
    retitle("Plan", "Delivery");
    assert_eq!(halves(b), kept, "the same files under another title");
    change(b, "ABC-2", "Delivery", "Route: light, auto.\n\n1. Edit `src/a.rs`, `src/c.rs` and `src/d.rs`.");
    assert_ne!(halves(b), kept, "a file added to a Plan with another title");
    change(b, "ABC-2", "Delivery", "Route: light, auto.\n\n1. Edit `src/a.rs` and `src/c.rs`.");
    assert_eq!(halves(b), kept, "the same files again");
    retitle("Delivery", "Plan");
    assert_eq!(halves(b), kept, "the title is back");

    // A Folder with a final `/` counts as it stands; a `.` part of a word does not count.
    change(b, "ABC-2", "Plan", "Route: light, auto.\n\n1. Edit `src/./a.rs` and `./src/c.rs`.");
    assert_eq!(halves(b), kept, "the same files in another spelling");
    change(b, "ABC-2", "Plan", "Route: light, auto.\n\n1. Edit `src/a.rs`, `src/c.rs` and `src/d/`.");
    assert_ne!(halves(b), kept, "a Folder added to a Plan");
    change(b, "ABC-2", "Plan", "Route: light, auto.\n\n1. Edit `src/a.rs` and `src/c.rs`.");
    assert_eq!(halves(b), kept, "the Folder taken out");

    // A Description with no Frame labels: its whole text is the Contract.
    set_section(b, "ABC-2", "Description", "Plain words.");
    confirm_description(b);
    let plain = halves(b);
    assert_ne!(plain.1, files_b, "a Description with no labels");
    assert_eq!(plain.0, files_a);
    set_section(b, "ABC-2", "Description", "Other plain words.");
    confirm_description(b);
    assert_ne!(halves(b).1, plain.1, "the whole text changed");

    // A confirmation with no text: the Half is the Spec hash of today.
    let path = b.join(".stapel/tickets/ABC-2/state.json");
    let mut state: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    for c in state["confirmations"].as_array_mut().unwrap() {
        if c["section"] == "description" {
            c.as_object_mut().unwrap().remove("text");
        }
    }
    std::fs::write(&path, state.to_string()).unwrap();
    let state = common::state_json(b, "ABC-2");
    let hash = state["confirmations"]
        .as_array()
        .unwrap()
        .iter()
        .rfind(|c| c["section"] == "spec")
        .unwrap()["hash"]
        .as_str()
        .unwrap()
        .trim_start_matches("sha256:")
        .to_string();
    assert_eq!(halves(b).1, hash[..8], "the Spec hash");
}

// AC-5, AC-6
#[test]
fn waits_and_steps_are_checked() {
    let pair = two_ticket_worktrees();
    build_ready(&pair.b, "ABC-2");
    let b = pair.b.as_path();
    set_section(
        b,
        "ABC-2",
        "Plan",
        "Route: light, auto.\n\n1. One.\n\n5. Five.\n\n5a. Five a.",
    );
    git_in(b, &["add", "-A"]);
    git_in(b, &["commit", "-q", "-m", "plan"]);
    let round = round_of(b);

    let imported = |records: &[Value]| {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("in.jsonl");
        let text: String = records.iter().map(|r| format!("{r}\n")).collect();
        std::fs::write(&file, text).unwrap();
        let mut cmd = stapel(b);
        cmd.args(["findings", "import"]).arg(&file);
        cmd.assert()
    };
    let refused = |records: &[Value], reason: &str| {
        let said = imported(records).code(2).get_output().stderr.clone();
        let said = String::from_utf8_lossy(&said).into_owned();
        assert!(said.contains(reason), "{reason}: {said}");
    };
    let with = |id: &str, severity: &str, waits: Option<&str>, steps: Option<Value>| {
        let mut v = record(id, &round, severity, waits, "A claim.");
        if let Some(steps) = steps {
            v["steps"] = steps;
        }
        v
    };

    // Every refusal first: nothing was imported, so no id is taken.
    refused(
        &[with("R-1", "MEDIUM", Some("other"), None)],
        "waits: must be spec, code or merge",
    );
    refused(
        &[with("R-2", "HIGH", None, None)],
        "waits: missing; HIGH and MEDIUM need spec, code or merge",
    );
    let each_once = "steps: must be a list of step labels, each once";
    refused(&[with("R-3", "HIGH", Some("code"), Some(json!([])))], each_once);
    refused(&[with("R-4", "HIGH", Some("code"), Some(json!(5)))], each_once);
    refused(&[with("R-5", "HIGH", Some("code"), Some(json!([5])))], each_once);
    refused(&[with("R-6", "HIGH", Some("code"), Some(json!(["5", "5"])))], each_once);
    refused(
        &[with("R-7", "HIGH", Some("code"), Some(json!(["5", "9"])))],
        "steps: the Plan has no step 9",
    );
    let only = "steps: only a HIGH or MEDIUM record of the stage dependency has it";
    let mut low = nothing_found("R-8", &round);
    low["steps"] = json!(["5"]);
    refused(&[low], only);
    let mut other = record("R-9", &round, "MEDIUM", None, "A claim.");
    other["stage"] = json!("code-review");
    other["role"] = json!("reviewer");
    other["steps"] = json!(["5"]);
    refused(&[other], only);

    // Each kind, with and without steps.
    imported(&[
        with("K-1", "MEDIUM", Some("spec"), None),
        with("K-2", "HIGH", Some("code"), None),
        with("K-3", "MEDIUM", Some("merge"), Some(json!(["5", "5a"]))),
        with("K-4", "HIGH", Some("code"), Some(json!(["1"]))),
    ])
    .success();
}

/// The text of a Plan with one numbered step for each of `steps`.
fn plan(steps: &[&str]) -> String {
    let mut text = String::from("Route: light, auto.\n\n");
    for (i, step) in steps.iter().enumerate() {
        text.push_str(&format!("{}. {step}\n", i + 1));
    }
    text
}

/// Gives ABC-1 and ABC-2 of `pair` a Plan of one step each, naming `first` and `second`.
fn name_files(pair: &Pair, first: &[&str], second: &[&str]) {
    let step = |files: &[&str]| {
        let named: Vec<String> = files.iter().map(|f| format!("`{f}`")).collect();
        format!("Change {} (AC-1).", named.join(" and "))
    };
    set_section(&pair.a, "ABC-1", "Plan", &plan(&[&step(first)]));
    set_section(&pair.b, "ABC-2", "Plan", &plan(&[&step(second)]));
    for dir in [&pair.a, &pair.b] {
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "plan"]);
    }
}

/// The lines that `stapel depends` prints in `dir`.
fn depends_lines(dir: &Path) -> Vec<String> {
    let out = stapel(dir).arg("depends").assert().success().get_output().stdout.clone();
    String::from_utf8(out).unwrap().lines().map(String::from).collect()
}

/// The records of the `findings.jsonl` of `key` in `dir`.
fn journal_of(dir: &Path, key: &str) -> Vec<Value> {
    let path = dir.join(format!(".stapel/tickets/{key}/findings.jsonl"));
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// The pack of ABC-2 against ABC-1 in `dir`.
fn pack_of(dir: &Path) -> PathBuf {
    dir.join(".stapel/scratch/depends/ABC-2-ABC-1/pack.md")
}

/// The part of `lines` after the `round:` line.
fn after_round(lines: &[String]) -> Vec<String> {
    let at = lines.iter().position(|l| l.starts_with("round: ")).expect("a round line");
    lines[at + 1..].to_vec()
}

/// The single record that `stapel` wrote for `round` in `dir`: LOW, `no dependency found`, no `waits`,
/// the id `D-<round>`, an importer that is no agent.
fn assert_recorded(dir: &Path, key: &str, round: &str) {
    let records = journal_of(dir, key);
    let found: Vec<&Value> = records.iter().filter(|r| r["round"] == json!(round)).collect();
    assert_eq!(found.len(), 1, "{records:?}");
    let r = found[0];
    assert_eq!(r["stage"], "dependency", "{r}");
    assert_eq!(r["role"], "depends", "{r}");
    assert_eq!(r["severity"], "LOW", "{r}");
    assert_eq!(r["claim"], "no dependency found", "{r}");
    assert_eq!(r["id"], json!(format!("D-{round}")), "{r}");
    assert!(r.get("waits").is_none(), "{r}");
    assert_eq!(r["imported_by"]["by"], "stapel", "{r}");
}

/// The text after `round: ` in the `round:` line of `lines`.
fn round_in(lines: &[String]) -> String {
    lines
        .iter()
        .find_map(|l| l.strip_prefix("round: "))
        .unwrap_or_else(|| panic!("no round line: {lines:?}"))
        .to_string()
}

/// Writes `plan` as the Plan of `key` in `dir`, confirms the sections, sets `[check]` and commits a
/// file and a Plan step closed by a word commit, as `build_ready` does: a ticket in the middle of its
/// build with committed files.
fn build_with_plan(dir: &Path, key: &str, plan: &str) {
    set_section(dir, key, "Description", "### Frame\n\nThe problem.");
    set_section(dir, key, "Spec", "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | The spec. | t |");
    set_section(dir, key, "Design", "The design.");
    set_section(dir, key, "Proof", "The proof.");
    set_section(dir, key, "Plan", plan);
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 900\n");
    std::fs::write(&toml, text).unwrap();
    for section in ["spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", section]).assert().success();
    }
    write_commit(dir, "docs/note.txt", "note\n");
    git_in(
        dir,
        &["commit", "-q", "--allow-empty", "-m", &format!("{key} step 1 skip: nothing")],
    );
}

/// Two ticket worktrees whose base branch holds a small Rust package, with the grammar library built:
/// `src/c.rs` uses its module `src/c/b.rs`; `src/m.rs` uses its modules `src/m/x.rs` and `src/m/y.rs`; `src/e.rs` and
/// `src/f.rs` are leaves; `src/bin/one.rs` and `src/bin/two.rs` are two binaries that the one test
/// `tests/s.rs` runs.
fn crate_pair() -> Pair {
    let pair = two_ticket_worktrees();
    let dir = pair.repo.path();
    let write = |rel: &str, text: &str| {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write("src/lib.rs", "mod c;\nmod m;\n");
    write("src/c.rs", "mod b;\nuse self::b::f;\n");
    write("src/c/b.rs", "pub fn f() {}\n");
    write("src/m.rs", "mod x;\nmod y;\nuse self::x::g;\nuse self::y::h;\n");
    write("src/m/x.rs", "pub fn g() {}\n");
    write("src/m/y.rs", "pub fn h() {}\n");
    write("src/e.rs", "fn e() {}\n");
    write("src/f.rs", "fn f() {}\n");
    write("src/bin/one.rs", "fn main() {}\n");
    write("src/bin/two.rs", "fn main() {}\n");
    write(
        "tests/s.rs",
        "fn s() { let _ = cargo_bin!(\"one\"); let _ = cargo_bin!(\"two\"); }\n",
    );
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "package"]);
    let base = git_in(dir, &["branch", "--show-current"]).trim().to_string();
    for worktree in [&pair.a, &pair.b] {
        git_in(worktree, &["merge", "-q", "--no-edit", &base]);
    }
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = stapel_testkit::fake_cargo_path(&scratch.path().join("bin"));
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    pair
}

/// `stapel depends` of ABC-2 asks the agent: the pack, the round and `agent` as the last line; no record.
#[track_caller]
fn assert_agent(pair: &Pair, agent: &str) {
    let lines = depends_lines(&pair.b);
    assert_eq!(
        lines.first().map(String::as_str),
        Some("pack: .stapel/scratch/depends/ABC-2-ABC-1/pack.md"),
        "{lines:?}"
    );
    assert_eq!(after_round(&lines), vec![agent.to_string()], "{lines:?}");
    assert!(pack_of(&pair.b).is_file());
    assert!(journal_of(&pair.b, "ABC-2").is_empty());
}

/// The text of a Plan with one step that names `files` (each in backticks).
fn plan_naming(files: &[&str]) -> String {
    let named: Vec<String> = files.iter().map(|f| format!("`{f}`")).collect();
    plan(&[&format!("Change {} (AC-1).", named.join(" and "))])
}

/// Adds and commits the whole tree of `dir`.
fn commit_all(dir: &Path) {
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "--allow-empty", "-m", "plan"]);
}

/// ABC-1 and ABC-2 with a confirmed Description, a Plan of one step without a file and `[check]` in
/// ABC-2; with `commit` the tree of each is committed and ABC-2 has a Plan step closed by a word
/// commit, so that `stapel next` judges its Round. Without it nothing is committed.
fn described_pair(commit: bool) -> Pair {
    let pair = two_ticket_worktrees();
    for (dir, key) in [(pair.a.as_path(), "ABC-1"), (pair.b.as_path(), "ABC-2")] {
        with_description(dir);
        set_section(dir, key, "Description", &frame("One item."));
        set_section(dir, key, "Spec", "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | The spec. | t |");
        set_section(dir, key, "Design", "The design.");
        set_section(dir, key, "Proof", "The proof.");
        set_section(dir, key, "Plan", &plan(&["One."]));
    }
    let toml = pair.b.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 900\n");
    std::fs::write(&toml, text).unwrap();
    for dir in [&pair.a, &pair.b] {
        stapel(dir).args(["ok", "description"]).assert().success();
        for section in ["spec", "design", "proof", "plan"] {
            stapel(dir).args(["ok", section]).assert().success();
        }
        if commit {
            commit_all(dir);
        }
    }
    if commit {
        git_in(&pair.b, &["commit", "-q", "--allow-empty", "-m", "ABC-2 step 1 skip: nothing"]);
    }
    pair
}

/// AC-17: an edit of a Plan that is not committed starts no Round; a commit does.
#[test]
fn draft_starts_no_round() {
    /// Sets the Plan and confirms it again, so that its confirmation is no stale one.
    fn set_section(dir: &Path, key: &str, title: &str, body: &str) {
        common::set_section(dir, key, title, body);
        stapel(dir).args(["ok", "plan"]).assert().success();
    }
    let pair = described_pair(true);
    let (a, b) = (pair.a.as_path(), pair.b.as_path());
    let committed = plan(&["One."]);
    let first = round_of(b);
    review_returns(&pair, &[nothing_found("D-1", &first)]);

    // The Round stays and `stapel next` asks for no review: for each state of a draft. The tree of
    // ABC-2 with a draft of its own is dirty, so `stapel next` asks to commit it and names no review.
    let stays = |why: &str, round: &str, dirty: bool| {
        let said = next(b);
        assert!(!said.contains("dependency-review"), "{why}: {said}");
        assert!(!said.contains("dependency review of"), "{why}: {said}");
        if !dirty {
            assert!(said.lines().any(|l| l == RUN_CHECK_B), "{why}: {said}");
        }
        assert_eq!(round_of(b), round, "{why}");
    };
    stays("no draft", &first, false);

    // A draft that adds a file: in the later ticket, staged, taken back; then in the earlier ticket.
    set_section(b, "ABC-2", "Plan", &plan_naming(&["src/a.rs"]));
    stays("a draft in the later ticket", &first, true);
    git_in(b, &["add", "-A"]);
    stays("the draft staged", &first, true);
    set_section(b, "ABC-2", "Plan", &committed);
    git_in(b, &["add", "-A"]);
    stays("the draft taken back", &first, false);
    set_section(a, "ABC-1", "Plan", &plan_naming(&["src/a.rs"]));
    stays("a draft in the earlier ticket", &first, false);
    git_in(a, &["add", "-A"]);
    stays("the draft of the earlier ticket staged", &first, false);
    set_section(a, "ABC-1", "Plan", &committed);
    git_in(a, &["add", "-A"]);
    stays("the draft of the earlier ticket taken back", &first, false);

    // A commit brings another set of Named files: a new Round.
    set_section(b, "ABC-2", "Plan", &plan_naming(&["src/a.rs"]));
    commit_all(b);
    let said = next(b);
    assert!(said.lines().any(|l| l == DEPEND_B), "{said}");
    let second = round_of(b);
    assert_ne!(second, first, "a committed file");
    review_returns(&pair, &[nothing_found("D-2", &second)]);
    stays("the Round of the commit", &second, false);

    // The draft on top of a commit: it adds a file and takes it back.
    set_section(b, "ABC-2", "Plan", &plan_naming(&["src/a.rs", "src/c.rs"]));
    stays("a second file as a draft", &second, true);
    set_section(b, "ABC-2", "Plan", &plan_naming(&["src/a.rs"]));
    stays("the second file taken back", &second, false);

    // A Folder: a draft starts no Round, the commit does, in the earlier ticket too.
    set_section(a, "ABC-1", "Plan", &plan_naming(&["docs/"]));
    stays("a Folder as a draft", &second, false);
    commit_all(a);
    let said = next(b);
    assert!(said.lines().any(|l| l == DEPEND_B), "{said}");
    assert_ne!(round_of(b), second, "a committed Folder");

    // A `ticket.md` in no commit: each edit starts a Round, as today.
    let pair = described_pair(false);
    let b = pair.b.as_path();
    let start = round_of(b);
    set_section(b, "ABC-2", "Plan", &plan_naming(&["src/a.rs"]));
    let one = round_of(b);
    assert_ne!(one, start, "a file of a ticket.md in no commit");
    set_section(b, "ABC-2", "Plan", &plan_naming(&["src/a.rs", "src/c.rs"]));
    assert_ne!(round_of(b), one, "another file of a ticket.md in no commit");
}

/// The part of the pack of ABC-2 that holds the Plan and the Named files of the ticket `key`.
fn pack_part(dir: &Path, key: &str) -> String {
    let text = std::fs::read_to_string(pack_of(dir)).expect("the pack");
    let start = text.find(&format!("## {key} (")).unwrap_or_else(|| panic!("no part of {key}: {text}"));
    let rest = &text[start + 3..];
    let end = rest.find("\n## ").map_or(text.len(), |i| start + 3 + i);
    text[start..end].to_string()
}

/// The Plan and the Named files of the pack follow the commit.
fn assert_part_names(dir: &Path, key: &str, present: &[&str], absent: &[&str]) {
    let part = pack_part(dir, key);
    for word in present {
        assert!(part.contains(word), "{key}: {word} is not in {part}");
    }
    for word in absent {
        assert!(!part.contains(word), "{key}: {word} is in {part}");
    }
}

const RECORDED_DISJOINT: &str = "recorded: no dependency found (no common file, no common blast radius)";

/// AC-18: the judgment and the pack use the Plan at `HEAD`; the checkout stands in when `HEAD` lacks a file.
#[test]
fn pack_has_the_committed_plan() {
    // A draft that names a common file: the Plan at `HEAD` is disjoint, the record of `stapel`, no pack.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["docs/a.txt"], &["docs/b.txt"]);
    set_section(&pair.b, "ABC-2", "Plan", &plan_naming(&["docs/a.txt", "docs/b.txt"]));
    let lines = depends_lines(&pair.b);
    assert_eq!(lines.len(), 2, "a common file in a draft of the later ticket: {lines:?}");
    assert_eq!(lines[1], RECORDED_DISJOINT, "{lines:?}");
    assert_recorded(&pair.b, "ABC-2", &round_in(&lines));
    assert!(!pack_of(&pair.b).exists());
    let pair = two_ticket_worktrees();
    name_files(&pair, &["docs/a.txt"], &["docs/b.txt"]);
    set_section(&pair.a, "ABC-1", "Plan", &plan_naming(&["docs/a.txt", "docs/b.txt"]));
    let lines = depends_lines(&pair.b);
    assert_eq!(lines.len(), 2, "a common file in a draft of the earlier ticket: {lines:?}");
    assert_eq!(lines[1], RECORDED_DISJOINT, "{lines:?}");
    assert!(!pack_of(&pair.b).exists());

    // A committed common file that the draft takes out: the agent, and the pack shows the committed Plan.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["src/shared.txt"], &["src/shared.txt"]);
    set_section(&pair.b, "ABC-2", "Plan", &plan_naming(&["docs/b.txt"]));
    assert_agent(&pair, "agent: in common: src/shared.txt");
    assert_part_names(&pair.b, "ABC-2", &["`src/shared.txt`", "#### src/shared.txt"], &["docs/b.txt"]);
    let pair = two_ticket_worktrees();
    name_files(&pair, &["src/shared.txt"], &["src/shared.txt"]);
    set_section(&pair.a, "ABC-1", "Plan", &plan_naming(&["docs/a.txt"]));
    assert_agent(&pair, "agent: in common: src/shared.txt");
    assert_part_names(&pair.b, "ABC-1", &["`src/shared.txt`", "#### src/shared.txt"], &["docs/a.txt"]);

    // A draft with another title of the Plan in `stapel.toml`: the title at `HEAD` is the one.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["src/shared.txt"], &["src/shared.txt"]);
    let toml = pair.b.join(".stapel/stapel.toml");
    let config = std::fs::read_to_string(&toml).unwrap();
    assert!(config.contains("title = \"Plan\""), "{config}");
    std::fs::write(&toml, config.replacen("title = \"Plan\"", "title = \"Delivery\"", 1)).unwrap();
    assert_agent(&pair, "agent: in common: src/shared.txt");
    assert_part_names(&pair.b, "ABC-2", &["`src/shared.txt`"], &[]);

    // A `ticket.md` in no commit: the file of the checkout stands in.
    let pair = two_ticket_worktrees();
    set_section(&pair.a, "ABC-1", "Plan", &plan_naming(&["src/shared.txt"]));
    set_section(&pair.b, "ABC-2", "Plan", &plan_naming(&["src/shared.txt"]));
    assert_agent(&pair, "agent: in common: src/shared.txt");

    // A `stapel.toml` in no commit: the committed `ticket.md` counts with the config of the checkout,
    // so the draft that names `docs/a.txt` stays unseen and the pair is recorded as disjoint.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["docs/a.txt"], &["docs/b.txt"]);
    git_in(&pair.b, &["rm", "-q", "--cached", ".stapel/stapel.toml"]);
    git_in(&pair.b, &["commit", "-q", "-m", "no config"]);
    set_section(&pair.b, "ABC-2", "Plan", &plan_naming(&["docs/a.txt"]));
    let lines = depends_lines(&pair.b);
    assert_eq!(lines.len(), 2, "a draft with a stapel.toml in no commit: {lines:?}");
    assert_eq!(lines[1], RECORDED_DISJOINT, "{lines:?}");
    assert!(!pack_of(&pair.b).exists());

    // A committed `ticket.md` with no Plan section: no Plan step, whatever the draft says.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["docs/a.txt"], &["docs/b.txt"]);
    let ticket = pair.b.join(".stapel/tickets/ABC-2/ticket.md");
    let original = std::fs::read_to_string(&ticket).unwrap();
    assert!(original.contains("## Plan\n"), "{original}");
    std::fs::write(&ticket, original.replacen("## Plan\n", "## Delivery plan\n", 1)).unwrap();
    commit_all(&pair.b);
    std::fs::write(&ticket, &original).unwrap();
    set_section(&pair.b, "ABC-2", "Plan", &plan_naming(&["docs/a.txt"]));
    assert_agent(&pair, "agent: ABC-2 has no Plan step");
}

/// AC-18: a file that `HEAD` lacks is replaced by the file of the checkout, alone; a failing
/// `git cat-file` leaves the files of the checkout, not an empty Plan.
#[test]
fn one_missing_file_is_replaced() {
    /// A directory with a `git` that exits 128 for `cat-file` and runs the real git for the rest;
    /// the value for `PATH` that puts it first.
    fn failing_cat_file_path(dir: &Path) -> std::ffi::OsString {
        use std::os::unix::fs::PermissionsExt;
        let path = std::env::var_os("PATH").unwrap();
        let real = std::env::split_paths(&path)
            .map(|p| p.join("git"))
            .find(|p| p.is_file())
            .expect("a real git");
        let script = dir.join("git");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\nif [ \"$1\" = cat-file ]; then exit 128; fi\nexec \"{}\" \"$@\"\n",
                real.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut dirs = vec![dir.to_path_buf()];
        dirs.extend(std::env::split_paths(&path));
        std::env::join_paths(dirs).unwrap()
    }

    // A `stapel.toml` in no commit and a draft of the committed `ticket.md`: the Plan of the commit counts.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["src/shared.txt"], &["src/shared.txt"]);
    git_in(&pair.b, &["rm", "-q", "--cached", ".stapel/stapel.toml"]);
    git_in(&pair.b, &["commit", "-q", "-m", "no config"]);
    set_section(&pair.b, "ABC-2", "Plan", &plan_naming(&["docs/b.txt"]));
    assert_agent(&pair, "agent: in common: src/shared.txt");

    // A `ticket.md` in no commit and a draft of the title in the committed `stapel.toml`: the title
    // of the commit counts.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["src/shared.txt"], &["src/shared.txt"]);
    git_in(&pair.b, &["rm", "-q", "--cached", ".stapel/tickets/ABC-2/ticket.md"]);
    git_in(&pair.b, &["commit", "-q", "-m", "no ticket"]);
    let toml = pair.b.join(".stapel/stapel.toml");
    let config = std::fs::read_to_string(&toml).unwrap();
    assert!(config.contains("title = \"Plan\""), "{config}");
    std::fs::write(&toml, config.replacen("title = \"Plan\"", "title = \"Delivery\"", 1)).unwrap();
    assert_agent(&pair, "agent: in common: src/shared.txt");

    // A `git cat-file` that fails: the files of the checkout count, the Round is not that of an empty Plan.
    let pair = described_pair(true);
    let (a, b) = (pair.a.as_path(), pair.b.as_path());
    set_section(a, "ABC-1", "Plan", &plan_naming(&["docs/a.txt"]));
    set_section(b, "ABC-2", "Plan", &plan_naming(&["docs/b.txt"]));
    commit_all(a);
    commit_all(b);
    let normal = round_of(b);
    let bin = tempfile::tempdir().unwrap();
    let path = failing_cat_file_path(bin.path());
    let out = stapel(b)
        .arg("depends")
        .env("PATH", path)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let lines: Vec<String> = String::from_utf8(out).unwrap().lines().map(String::from).collect();
    assert_eq!(round_in(&lines), normal, "{lines:?}");
}

/// AC-19: the labels of the `steps` of a record are those of the Plan at `HEAD`.
#[test]
fn steps_are_of_the_committed_plan() {
    let pair = two_ticket_worktrees();
    let b = pair.b.as_path();
    build_ready(b, "ABC-2");
    set_section(b, "ABC-2", "Plan", "Route: light, auto.\n\n1. One.\n\n5. Five.");
    commit_all(b);
    // The draft has step 9 and lacks step 5.
    set_section(b, "ABC-2", "Plan", "Route: light, auto.\n\n1. One.\n\n9. Nine.");
    let round = round_of(b);

    let imported = |id: &str, step: &str| {
        let mut v = record(id, &round, "HIGH", Some("code"), "A claim.");
        v["steps"] = json!([step]);
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("in.jsonl");
        std::fs::write(&file, format!("{v}\n")).unwrap();
        let mut cmd = stapel(b);
        cmd.args(["findings", "import"]).arg(&file);
        cmd.assert()
    };

    // A step that only the draft has is refused, with the text of today; nothing is imported.
    let said = imported("S-1", "9").code(2).get_output().stderr.clone();
    let said = String::from_utf8_lossy(&said).into_owned();
    assert!(said.contains("steps: the Plan has no step 9"), "{said}");
    assert!(journal_of(b, "ABC-2").iter().all(|r| r["id"] != json!("S-1")));

    // A step that only the draft lacks is taken.
    imported("S-2", "5").success();
    assert!(journal_of(b, "ABC-2").iter().any(|r| r["id"] == json!("S-2")));
}

/// AC-2: no common file and no common blast radius; the record of `stapel`, no pack.
#[test]
fn disjoint_pair_needs_no_agent() {
    const RECORDED: &str = "recorded: no dependency found (no common file, no common blast radius)";

    // Other files, a ticket in the middle of its build with committed files, a stop file of an older
    // round: the record, the stop gone, no pack, and `stapel next` asks for no review.
    let pair = two_ticket_worktrees();
    let (a, b) = (pair.a.as_path(), pair.b.as_path());
    set_section(a, "ABC-1", "Plan", &plan(&["Change `docs/a.txt` (AC-1)."]));
    write_commit(a, "docs/a.txt", "from a\n");
    build_with_plan(b, "ABC-2", &plan(&["Change `docs/b.txt` (AC-1)."]));
    let said = next(b);
    assert!(said.lines().any(|l| l == DEPEND_B), "{said}");
    let stop = stop_file(&pair);
    std::fs::create_dir_all(stop.parent().unwrap()).unwrap();
    std::fs::write(
        &stop,
        json!({
            "kind": "code",
            "files": [],
            "at": "2026-01-01T00:00:00Z",
            "stops": [{ "kind": "code", "steps": [], "claim": "an older round" }],
        })
        .to_string(),
    )
    .unwrap();
    let lines = depends_lines(b);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[1], RECORDED, "{lines:?}");
    let round = round_in(&lines);
    assert_eq!(lines[0], format!("round: {round}"), "{lines:?}");
    assert_recorded(b, "ABC-2", &round);
    assert_eq!(journal_of(b, "ABC-2").len(), 1);
    assert!(!stop.exists());
    assert!(!b.join(".stapel/scratch/depends/ABC-2-ABC-1").exists());
    let said = next(b);
    assert!(!said.contains("dependency-review"), "{said}");
    assert!(!said.contains("blocked"), "{said}");

    // A file that the branch of ABC-2 has only in its worktree does not count.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["docs/u.txt"], &["docs/b.txt"]);
    std::fs::create_dir_all(pair.b.join("docs")).unwrap();
    std::fs::write(pair.b.join("docs/u.txt"), "not committed\n").unwrap();
    let lines = depends_lines(&pair.b);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[1], RECORDED, "{lines:?}");
    assert_recorded(&pair.b, "ABC-2", &round_in(&lines));

    // Two earlier tickets, one disjoint and one not: one record, one pack.
    let pair = two_ticket_worktrees();
    let repo = pair.repo.path();
    stapel(repo).args(["new", "Third"]).assert().success();
    let c = repo.join(".claude/worktrees/ABC-3");
    set_spec_time(&c, "ABC-3", Some("2026-01-01T12:00:00Z"));
    set_section(&pair.a, "ABC-1", "Plan", &plan(&["Change `docs/one.txt` (AC-1)."]));
    set_section(&pair.b, "ABC-2", "Plan", &plan(&["Change `docs/two.txt` (AC-1)."]));
    set_section(
        &c,
        "ABC-3",
        "Plan",
        &plan(&["Change `docs/two.txt` and `docs/three.txt` (AC-1)."]),
    );
    let lines = depends_lines(&c);
    let count = |prefix: &str| lines.iter().filter(|l| l.starts_with(prefix)).count();
    assert_eq!(count("round: "), 2, "{lines:?}");
    assert_eq!(count("recorded: "), 1, "{lines:?}");
    assert_eq!(count("pack: "), 1, "{lines:?}");
    assert!(lines.iter().any(|l| l == "agent: in common: docs/two.txt"), "{lines:?}");
    let records = journal_of(&c, "ABC-3");
    assert_eq!(records.len(), 1, "{records:?}");
    assert!(records[0]["round"].as_str().unwrap().starts_with("ABC-1:"), "{records:?}");
    assert!(!c.join(".stapel/scratch/depends/ABC-3-ABC-1").exists());
    assert!(c.join(".stapel/scratch/depends/ABC-3-ABC-2/pack.md").is_file());

    // Files of the package that no file uses in common: the leaves of a blast radius; then two binaries
    // whose only common test is a `system` test.
    let pair = crate_pair();
    name_files(&pair, &["src/e.rs"], &["src/f.rs"]);
    let lines = depends_lines(&pair.b);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[1], RECORDED, "{lines:?}");
    assert_recorded(&pair.b, "ABC-2", &round_in(&lines));
    let pair = crate_pair();
    name_files(&pair, &["src/bin/one.rs"], &["src/bin/two.rs"]);
    let lines = depends_lines(&pair.b);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[1], RECORDED, "{lines:?}");
    assert_recorded(&pair.b, "ABC-2", &round_in(&lines));
    assert_eq!(journal_of(&pair.b, "ABC-2").len(), 1);
}

/// AC-3: the pack as today and the reason in the line `agent:` after the round; no record.
#[test]
fn agent_for_a_common_area() {
    // One file in both Plans.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["src/shared.txt"], &["src/shared.txt"]);
    assert_agent(&pair, "agent: in common: src/shared.txt");

    // A bare name in one Plan and the full path in the other.
    let pair = crate_pair();
    name_files(&pair, &["e.rs"], &["src/e.rs"]);
    assert_agent(&pair, "agent: in common: src/e.rs");

    // A file changed on the branch of ABC-2 and in no Plan of it.
    let pair = two_ticket_worktrees();
    write_commit(&pair.b, "notes/n.txt", "n\n");
    name_files(&pair, &["notes/n.txt"], &["docs/b.txt"]);
    assert_agent(&pair, "agent: in common: notes/n.txt");

    // A ticket in the middle of its build with committed files; a file of the earlier ticket.
    let pair = two_ticket_worktrees();
    set_section(&pair.a, "ABC-1", "Plan", &plan(&["Change `docs/a.txt` and `docs/note.txt` (AC-1)."]));
    build_with_plan(&pair.b, "ABC-2", &plan(&["Change `docs/b.txt` (AC-1)."]));
    assert_agent(&pair, "agent: in common: docs/note.txt");

    // A step without a file.
    let pair = two_ticket_worktrees();
    set_section(
        &pair.a,
        "ABC-1",
        "Plan",
        &plan(&["Change `docs/a.txt` (AC-1).", "Review it (AC-1)."]),
    );
    set_section(&pair.b, "ABC-2", "Plan", &plan(&["Change `docs/b.txt` (AC-1)."]));
    assert_agent(&pair, "agent: ABC-1 step 2 names no file");

    // The same for the later ticket.
    let pair = two_ticket_worktrees();
    set_section(&pair.a, "ABC-1", "Plan", &plan(&["Change `docs/a.txt` (AC-1)."]));
    set_section(&pair.b, "ABC-2", "Plan", &plan(&["Review it (AC-1)."]));
    assert_agent(&pair, "agent: ABC-2 step 1 names no file");

    // A step with a file and a folder.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["docs/a.txt", "docs/"], &["docs/b.txt"]);
    assert_agent(&pair, "agent: ABC-1 step 1 names docs/, which is no file");

    // A bare name that no file has, in one Plan; in both Plans it is the same new file.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["fresh.txt"], &["docs/b.txt"]);
    assert_agent(&pair, "agent: ABC-1 step 1 names fresh.txt, which is no file");
    let pair = two_ticket_worktrees();
    name_files(&pair, &["fresh.txt"], &["fresh.txt"]);
    assert_agent(&pair, "agent: in common: fresh.txt");

    // No Plan steps.
    let pair = two_ticket_worktrees();
    set_section(&pair.a, "ABC-1", "Plan", "Nothing planned yet.");
    set_section(&pair.b, "ABC-2", "Plan", &plan(&["Change `docs/b.txt` (AC-1)."]));
    assert_agent(&pair, "agent: ABC-1 has no Plan step");
    let pair = two_ticket_worktrees();
    set_section(&pair.a, "ABC-1", "Plan", &plan(&["Change `docs/a.txt` (AC-1)."]));
    set_section(&pair.b, "ABC-2", "Plan", "Nothing planned yet.");
    assert_agent(&pair, "agent: ABC-2 has no Plan step");

    // Six common files: five, then the count of the rest.
    let pair = two_ticket_worktrees();
    let six = ["docs/f1.txt", "docs/f2.txt", "docs/f3.txt", "docs/f4.txt", "docs/f5.txt", "docs/f6.txt"];
    name_files(&pair, &six, &six);
    assert_agent(
        &pair,
        "agent: in common: docs/f1.txt, docs/f2.txt, docs/f3.txt, docs/f4.txt, docs/f5.txt and 1 more",
    );

    // No grammar library: a Rust file of the Plan has no answer.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["src/main.rs"], &["docs/b.txt"]);
    let lines = depends_lines(&pair.b);
    let rest = after_round(&lines);
    assert_eq!(rest.len(), 1, "{lines:?}");
    assert!(rest[0].starts_with("agent: the index cannot answer: "), "{lines:?}");
    assert!(rest[0].contains("grammar library"), "{lines:?}");
    assert!(pack_of(&pair.b).is_file());
    assert!(journal_of(&pair.b, "ABC-2").is_empty());

    // A file of one in the blast radius of the other.
    let pair = crate_pair();
    name_files(&pair, &["src/c/b.rs"], &["src/c.rs"]);
    assert_agent(&pair, "agent: in common: src/c.rs");

    // Two files with one common dependent.
    let pair = crate_pair();
    name_files(&pair, &["src/m/x.rs"], &["src/m/y.rs"]);
    assert_agent(&pair, "agent: in common: src/m.rs");

    // A Folder without a final `/` that is a directory in the checkout: alone it is no file; beside a
    // file it is named as no file. The same for the later ticket.
    let pair = crate_pair();
    name_files(&pair, &["src/m"], &["src/e.rs"]);
    assert_agent(&pair, "agent: ABC-1 step 1 names no file");
    let pair = crate_pair();
    name_files(&pair, &["src/e.rs"], &["src/m"]);
    assert_agent(&pair, "agent: ABC-2 step 1 names no file");
    let pair = crate_pair();
    name_files(&pair, &["src/e.rs", "src/m"], &["src/f.rs"]);
    assert_agent(&pair, "agent: ABC-1 step 1 names src/m, which is no file");
    let pair = crate_pair();
    name_files(&pair, &["src/e.rs"], &["src/f.rs", "./src/m"]);
    assert_agent(&pair, "agent: ABC-2 step 1 names src/m, which is no file");

    // A Folder that is no directory in the checkout, with a file that a branch changed: the one of
    // the earlier ticket, and the one of the later ticket.
    let pair = crate_pair();
    write_commit(&pair.a, "lib/inner/f.txt", "f\n");
    name_files(&pair, &["lib/inner"], &["src/e.rs"]);
    assert_agent(&pair, "agent: ABC-1 step 1 names no file");
    let pair = crate_pair();
    write_commit(&pair.b, "lib/inner/f.txt", "f\n");
    name_files(&pair, &["src/e.rs"], &["src/f.rs", "lib/inner"]);
    assert_agent(&pair, "agent: ABC-2 step 1 names lib/inner, which is no file");

    // A leading `./` is dropped: the same file by two spellings is a common file.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["./src/shared.txt"], &["src/shared.txt"]);
    assert_agent(&pair, "agent: in common: src/shared.txt");
}

/// AC-4: a Round that has a record gets the pack and no second record.
#[test]
fn second_run_records_nothing() {
    // After the record of `stapel`.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["docs/a.txt"], &["docs/b.txt"]);
    let first = depends_lines(&pair.b);
    let round = round_in(&first);
    assert_recorded(&pair.b, "ABC-2", &round);
    let again = depends_lines(&pair.b);
    assert_eq!(
        again,
        vec![
            "pack: .stapel/scratch/depends/ABC-2-ABC-1/pack.md".to_string(),
            format!("round: {round}"),
        ]
    );
    assert!(pack_of(&pair.b).is_file());
    assert_eq!(journal_of(&pair.b, "ABC-2").len(), 1);

    // After a record of the agent.
    let pair = two_ticket_worktrees();
    name_files(&pair, &["src/shared.txt"], &["src/shared.txt"]);
    let first = depends_lines(&pair.b);
    let round = round_in(&first);
    assert!(journal_of(&pair.b, "ABC-2").is_empty());
    review_returns(&pair, &[nothing_found("D-1", &round)]);
    let again = depends_lines(&pair.b);
    assert_eq!(
        again,
        vec![
            "pack: .stapel/scratch/depends/ABC-2-ABC-1/pack.md".to_string(),
            format!("round: {round}"),
        ]
    );
    assert_eq!(journal_of(&pair.b, "ABC-2").len(), 1);
}
