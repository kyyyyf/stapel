//! STP-79 AC-12, AC-13 and AC-15: a Stop that names steps leaves the free steps to `stapel next`;
//! a Stop without steps, and a stop file that cannot be read, stop the whole ticket.

mod common;

use common::{Pair, git_in, set_section, stapel, two_ticket_worktrees};
use std::path::{Path, PathBuf};

const TEST: &str = "#[test]\nfn t() {\n    assert!(true);\n}\n";

/// A Plan of three steps that each name a file.
const PLAN3: &str = "Route: light, auto.\n\n\
1. One (AC-1): GREEN in `src/one.rs`.\n\
2. Two (AC-1): GREEN in `src/two.rs`.\n\
3. Three (AC-1): GREEN in `src/three.rs`.";

/// The same Plan, the second step without a file.
const PLAN3_NO_FILE: &str = "Route: light, auto.\n\n\
1. One (AC-1): GREEN in `src/one.rs`.\n\
2. Two (AC-1): the code of the earlier ticket.\n\
3. Three (AC-1): GREEN in `src/three.rs`.";

const STEP2_LINE: &str = "blocked: ABC-2 step 2 waits for ABC-1 (needs its code)";
const WHOLE_LINE: &str = "blocked: ABC-2 waits for ABC-1 (needs its code)";
const WHOLE_THIRD: &str = "blocked: ABC-2 waits for ABC-3 (needs its code)";
const UNREADABLE: &str = "blocked: ABC-2 waits for ABC-1 (unreadable stop file)";
const WAIT: &str = "next: wait — ABC-1";
const RUN_STEPS: &str = "next: run-check — stapel check ABC-2 --level steps";
const COMMIT: &str = "next: commit — git status";
const BUILD_1: &str = "next: build-step step 1 — stapel brief ABC-2 1";
const BUILD_3: &str = "next: build-step step 3 — stapel brief ABC-2 3";
const GREEN_1: &str = "next: green-step step 1 — stapel brief ABC-2 1";
const GREEN_3: &str = "next: green-step step 3 — stapel brief ABC-2 3";

/// `stapel next` in `dir`: its stdout.
fn said(dir: &Path) -> String {
    let out = stapel(dir)
        .arg("next")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8_lossy(&out).into_owned()
}

/// The action line of a `stapel next` text.
fn action(said: &str) -> &str {
    said.lines()
        .rev()
        .find(|l| l.starts_with("next: "))
        .unwrap_or_else(|| panic!("no action line in: {said}"))
}

/// Writes `text` to `rel`, commits everything with `subject` and returns the new `HEAD`.
fn commit(dir: &Path, rel: &str, text: &str, subject: &str) -> String {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "--allow-empty", "-m", subject]);
    git_in(dir, &["rev-parse", "HEAD"]).trim().to_string()
}

/// The RED commit of step `n` of ABC-2.
fn red(dir: &Path, n: u32) {
    commit(
        dir,
        &format!("crates/tiny/tests/t{n}.rs"),
        TEST,
        &format!("ABC-2 step {n} RED: test"),
    );
}

/// The GREEN commit of step `n` of ABC-2; the new `HEAD`.
fn green(dir: &Path, n: u32) -> String {
    commit(
        dir,
        &format!("crates/tiny/src/s{n}.rs"),
        "// code\n",
        &format!("ABC-2 step {n} GREEN: code"),
    )
}

/// The RED and the GREEN of step `n`; the new `HEAD`.
fn built(dir: &Path, n: u32) -> String {
    red(dir, n);
    green(dir, n)
}

/// A passing check record of ABC-2 at `head` and `level`.
fn pass_record(dir: &Path, head: &str, level: &str) {
    let record = serde_json::json!({
        "v": 1, "kind": "check", "id": "c1", "at": "2026-10-19T10:00:00Z",
        "ticket": "ABC-2", "head": head, "result": "pass", "steps": [], "level": level,
    });
    std::fs::write(
        dir.join(".stapel/tickets/ABC-2/runs.jsonl"),
        format!("{record}\n"),
    )
    .unwrap();
}

/// The dependency round of ABC-2 against ABC-1: asked for by `stapel next`, then done with one LOW
/// record `no dependency found`.
fn dependency_done(pair: &Pair) {
    let b = pair.b.as_path();
    let first = said(b);
    assert!(
        first
            .lines()
            .any(|l| l == "next: dependency-review — stapel depends ABC-2"),
        "{first}"
    );
    let out = stapel(b)
        .arg("depends")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    let round = text
        .lines()
        .find_map(|l| l.strip_prefix("round: "))
        .unwrap_or_else(|| panic!("no round line: {text}"))
        .to_string();
    let record = serde_json::json!({
        "id": format!("D-{round}"),
        "ticket": "ABC-2",
        "stage": "dependency",
        "round": round,
        "role": "depends",
        "severity": "LOW",
        "promise": "inside",
        "claim": "no dependency found",
        "catchable_at": "spec",
        "fate": "no-change",
    });
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("in.jsonl");
    std::fs::write(&file, format!("{record}\n")).unwrap();
    stapel(b)
        .args(["findings", "import"])
        .arg(&file)
        .assert()
        .success();
}

/// Two ticket worktrees whose ABC-2 has the Plan `plan`, `[check]` with the step point (`points` is
/// `None`) or with the given `points` line, a done dependency round and a clean tree.
fn ticket(plan: &str, points: Option<&str>) -> Pair {
    let pair = two_ticket_worktrees();
    let b = pair.b.as_path();
    set_section(b, "ABC-2", "Description", "### Frame\n\nThe problem.");
    set_section(
        b,
        "ABC-2",
        "Spec",
        "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | The spec. | t |",
    );
    set_section(b, "ABC-2", "Design", "The design.");
    set_section(b, "ABC-2", "Proof", "The proof.");
    set_section(b, "ABC-2", "Plan", plan);
    let toml = b.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 900\n");
    if let Some(points) = points {
        text.push_str(&format!("points = {points}\n"));
    }
    std::fs::write(&toml, text).unwrap();
    for section in ["spec", "design", "proof", "plan"] {
        stapel(b).args(["ok", section]).assert().success();
    }
    dependency_done(&pair);
    commit(b, "src/note.txt", "note\n", "ABC-2: ready");
    pair
}

/// The stop file `ABC-2/<earlier>-dependency.json` with `body`.
fn put_stop(pair: &Pair, earlier: &str, body: &str) -> PathBuf {
    let path = pair
        .repo
        .path()
        .join(format!(".git/stapel/stops/ABC-2/{earlier}-dependency.json"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, body).unwrap();
    path
}

/// A stop file of the kind `code`; `steps` is the list of its `steps`, none when the entry names
/// none.
fn code_stop(steps: Option<&[&str]>) -> String {
    let mut entry = serde_json::json!({"kind": "code", "claim": "it needs the code"});
    if let Some(steps) = steps {
        entry["steps"] = serde_json::json!(steps);
    }
    serde_json::json!({
        "kind": "code",
        "files": [],
        "at": "2026-01-01T10:00:00Z",
        "stops": [entry],
    })
    .to_string()
}

/// A third ticket ABC-3 with a worktree, an earlier ticket for ABC-2 that the dependency review does
/// not know.
fn third_ticket(pair: &Pair) {
    stapel(pair.repo.path())
        .args(["new", "Third"])
        .assert()
        .success();
}

fn base_name(pair: &Pair) -> String {
    git_in(pair.repo.path(), &["symbolic-ref", "--short", "HEAD"])
        .trim()
        .to_string()
}

/// ABC-`n` closed on the base branch only.
fn close_on_base(pair: &Pair, key: &str) {
    let dir = pair.repo.path();
    let rel = format!(".stapel/tickets/{key}/state.json");
    let closed = serde_json::json!({
        "key": key,
        "closed": {"by": "test-user", "at": "2026-01-02T10:00:00Z", "reason": "done"},
    })
    .to_string();
    std::fs::create_dir_all(dir.join(&rel).parent().unwrap()).unwrap();
    std::fs::write(dir.join(&rel), closed).unwrap();
    git_in(dir, &["add", &rel]);
    git_in(dir, &["commit", "-q", "-m", "base work"]);
}

/// A step with a Stop is passed over; the facts and the action name the free step.
#[test]
fn next_gives_the_free_step() {
    // A stop of step 2 of three, the step point off: step 1 open, with its RED open, done.
    let pair = ticket(PLAN3, Some("[\"close\"]"));
    let b = pair.b.as_path();
    put_stop(&pair, "ABC-1", &code_stop(Some(&["2"])));
    let text = said(b);
    assert!(text.lines().any(|l| l == STEP2_LINE), "{text}");
    assert_eq!(action(&text), BUILD_1, "{text}");
    red(b, 1);
    let text = said(b);
    assert!(text.lines().any(|l| l == STEP2_LINE), "{text}");
    assert_eq!(action(&text), GREEN_1, "{text}");
    green(b, 1);
    let text = said(b);
    assert!(text.lines().any(|l| l == STEP2_LINE), "{text}");
    assert_eq!(action(&text), BUILD_3, "{text}");
    red(b, 3);
    assert_eq!(action(&said(b)), GREEN_3);
    // All free steps are done: only the stopped step is left, so `wait` takes the place of a build.
    green(b, 3);
    let text = said(b);
    assert!(text.lines().any(|l| l == STEP2_LINE), "{text}");
    assert_eq!(action(&text), WAIT, "{text}");
    // The same with `--json`: the action is `wait`.
    let out = stapel(b)
        .args(["next", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let json = String::from_utf8(out).unwrap();
    assert!(json.contains("\"action\":\"wait\""), "{json}");
    assert!(json.contains("ABC-2 step 2 waits for ABC-1"), "{json}");

    // A Stopped step with its RED open: `wait`, no `green-step`.
    let pair = ticket(PLAN3, Some("[\"close\"]"));
    let b = pair.b.as_path();
    put_stop(&pair, "ABC-1", &code_stop(Some(&["2"])));
    built(b, 1);
    red(b, 2);
    let text = said(b);
    assert!(text.lines().any(|l| l == STEP2_LINE), "{text}");
    assert_eq!(action(&text), WAIT, "{text}");
    assert!(!text.contains("green-step"), "{text}");

    // A Stopped step that is already GREEN: the Stop passes it over; step 1 is built, and when all
    // are done the Stop still holds the close.
    let pair = ticket(PLAN3, Some("[\"close\"]"));
    let b = pair.b.as_path();
    put_stop(&pair, "ABC-1", &code_stop(Some(&["2"])));
    built(b, 2);
    let text = said(b);
    assert!(text.lines().any(|l| l == STEP2_LINE), "{text}");
    assert_eq!(action(&text), BUILD_1, "{text}");
    built(b, 1);
    assert_eq!(action(&said(b)), BUILD_3);
    built(b, 3);
    let text = said(b);
    assert_eq!(action(&text), WAIT, "{text}");

    // Two stops of two earlier tickets, both of step 2: `wait` names the first earlier ticket.
    let pair = ticket(PLAN3, Some("[\"close\"]"));
    third_ticket(&pair);
    let b = pair.b.as_path();
    put_stop(&pair, "ABC-1", &code_stop(Some(&["2"])));
    put_stop(&pair, "ABC-3", &code_stop(Some(&["2"])));
    built(b, 1);
    built(b, 3);
    let text = said(b);
    assert!(text.lines().any(|l| l == STEP2_LINE), "{text}");
    assert!(
        text.lines()
            .any(|l| l == "blocked: ABC-2 step 2 waits for ABC-3 (needs its code)"),
        "{text}"
    );
    assert_eq!(action(&text), WAIT, "{text}");
    // One close is on the base branch: `merge-main` takes the place of `wait`.
    close_on_base(&pair, "ABC-3");
    let text = said(b);
    assert!(text.lines().any(|l| l == STEP2_LINE), "{text}");
    assert_eq!(
        action(&text),
        format!("next: merge-main — git merge {}", base_name(&pair)),
        "{text}"
    );

    // The step point on, the stop of step 2: after the GREEN of step 1 the check of the step point
    // comes first, a dirty tree is committed first, and then step 3 is built.
    let pair = ticket(PLAN3, None);
    let b = pair.b.as_path();
    put_stop(&pair, "ABC-1", &code_stop(Some(&["2"])));
    let head = built(b, 1);
    let text = said(b);
    assert!(text.lines().any(|l| l == STEP2_LINE), "{text}");
    assert_eq!(action(&text), RUN_STEPS, "{text}");
    std::fs::write(b.join("f1.txt"), "x\n").unwrap();
    assert_eq!(action(&said(b)), COMMIT);
    std::fs::remove_file(b.join("f1.txt")).unwrap();
    pass_record(b, &head, "steps");
    assert_eq!(action(&said(b)), BUILD_3);
    // The last free step is GREEN: a dirty tree is committed, not `wait`; then the check; then `wait`.
    let head = built(b, 3);
    std::fs::write(b.join("f2.txt"), "x\n").unwrap();
    let text = said(b);
    assert_eq!(action(&text), COMMIT, "{text}");
    assert!(!text.contains("next: wait"), "{text}");
    std::fs::remove_file(b.join("f2.txt")).unwrap();
    assert_eq!(action(&said(b)), RUN_STEPS);
    pass_record(b, &head, "steps");
    let text = said(b);
    assert_eq!(action(&text), WAIT, "{text}");
}

/// A Stop that names no usable step stops the whole ticket.
#[test]
fn whole_ticket_stops() {
    // A stop of step 2 and a second one without steps: both lines, the first with its step; `wait`
    // takes the place of the build, and of the open RED.
    let pair = ticket(PLAN3, Some("[\"close\"]"));
    let b = pair.b.as_path();
    third_ticket(&pair);
    put_stop(&pair, "ABC-1", &code_stop(Some(&["2"])));
    put_stop(&pair, "ABC-3", &code_stop(None));
    let text = said(b);
    let first = text.lines().position(|l| l == STEP2_LINE);
    let second = text.lines().position(|l| l == WHOLE_THIRD);
    assert!(
        first.is_some() && second.is_some() && first < second,
        "{text}"
    );
    assert_eq!(action(&text), WAIT, "{text}");
    red(b, 1);
    assert_eq!(action(&said(b)), WAIT);

    // Stops that give no step the Plan can use, each alone.
    let cases: [(&str, &str, String); 4] = [
        ("no steps", PLAN3, code_stop(None)),
        ("a step that left the Plan", PLAN3, code_stop(Some(&["9"]))),
        (
            "a step without a file",
            PLAN3_NO_FILE,
            code_stop(Some(&["2"])),
        ),
        ("an empty list", PLAN3, code_stop(Some(&[]))),
    ];
    for (name, plan, body) in cases {
        let pair = ticket(plan, Some("[\"close\"]"));
        let b = pair.b.as_path();
        put_stop(&pair, "ABC-1", &body);
        // Nothing built, a step open, an open RED: `wait` each time.
        let text = said(b);
        assert!(text.lines().any(|l| l == WHOLE_LINE), "{name}: {text}");
        assert!(!text.contains(" step 2 waits"), "{name}: {text}");
        assert_eq!(action(&text), WAIT, "{name}: {text}");
        red(b, 1);
        let text = said(b);
        assert!(text.lines().any(|l| l == WHOLE_LINE), "{name}: {text}");
        assert_eq!(action(&text), WAIT, "{name}: {text}");
        // The GREEN of step 1 changes nothing: the whole ticket waits.
        green(b, 1);
        assert_eq!(action(&said(b)), WAIT, "{name}");
    }

    // Every step is done and a stop of step 1 holds: `wait` takes the place of `run-check` (the
    // review point) and of `code-review`.
    for (points, free) in [
        (None, "next: run-check — stapel check ABC-2"),
        (
            Some("[\"close\"]"),
            "next: code-review — stapel review start ABC-2 --round 1",
        ),
    ] {
        let pair = ticket(PLAN3, points);
        let b = pair.b.as_path();
        built(b, 1);
        built(b, 2);
        built(b, 3);
        let text = said(b);
        assert_eq!(action(&text), free, "{text}");
        put_stop(&pair, "ABC-1", &code_stop(Some(&["1"])));
        let text = said(b);
        assert!(
            text.lines()
                .any(|l| l == "blocked: ABC-2 step 1 waits for ABC-1 (needs its code)"),
            "{text}"
        );
        assert_eq!(action(&text), WAIT, "{text}");
    }
}

/// The stop file that cannot be read, is too large or has an unknown kind stops the whole ticket;
/// a file of an earlier version counts by its `kind`.
#[test]
fn unreadable_and_old_stop_files() {
    // A valid file of 10 KiB, and one just under 64 KiB: their steps count.
    for size in [10 * 1024, 60 * 1024] {
        let pair = ticket(PLAN3, Some("[\"close\"]"));
        let b = pair.b.as_path();
        let mut body: serde_json::Value = serde_json::from_str(&code_stop(Some(&["2"]))).unwrap();
        body["pad"] = serde_json::json!("x".repeat(size));
        let path = put_stop(&pair, "ABC-1", &body.to_string());
        assert!(std::fs::metadata(&path).unwrap().len() > size as u64);
        let text = said(b);
        assert!(text.lines().any(|l| l == STEP2_LINE), "{size}: {text}");
        assert_eq!(action(&text), BUILD_1, "{size}: {text}");
    }

    // A file over 64 KiB, one that is not JSON, one with an unknown kind: the whole ticket stops.
    let mut big: serde_json::Value = serde_json::from_str(&code_stop(Some(&["2"]))).unwrap();
    big["pad"] = serde_json::json!("x".repeat(65 * 1024));
    let unknown = serde_json::json!({
        "kind": "other",
        "files": [],
        "stops": [{"kind": "other", "steps": ["2"]}],
    })
    .to_string();
    let old_unknown = serde_json::json!({"kind": "other", "files": []}).to_string();
    for (name, body) in [
        ("over 64 KiB", big.to_string()),
        ("not JSON", "{".to_string()),
        ("an unknown kind", unknown),
        ("an unknown old kind", old_unknown),
    ] {
        let pair = ticket(PLAN3, Some("[\"close\"]"));
        let b = pair.b.as_path();
        put_stop(&pair, "ABC-1", &body);
        let text = said(b);
        assert!(text.lines().any(|l| l == UNREADABLE), "{name}: {text}");
        assert_eq!(action(&text), WAIT, "{name}: {text}");
    }

    // Not JSON, the close on the base branch, the worktree and the branch of the earlier ticket
    // gone: the stop stays and names the merge.
    let pair = ticket(PLAN3, Some("[\"close\"]"));
    let b = pair.b.as_path();
    let stop = put_stop(&pair, "ABC-1", "{");
    close_on_base(&pair, "ABC-1");
    let merge_main = format!("next: merge-main — git merge {}", base_name(&pair));
    let text = said(b);
    assert!(text.lines().any(|l| l == UNREADABLE), "{text}");
    assert_eq!(action(&text), merge_main, "{text}");
    git_in(
        pair.repo.path(),
        &["worktree", "remove", "--force", pair.a.to_str().unwrap()],
    );
    git_in(pair.repo.path(), &["branch", "-D", "ABC-1"]);
    let text = said(b);
    assert!(text.lines().any(|l| l == UNREADABLE), "{text}");
    assert_eq!(action(&text), merge_main, "{text}");
    assert!(stop.is_file(), "the stop was removed");
    // `HEAD` holds the close: the stop is gone.
    git_in(b, &["merge", "-q", "--no-edit", &base_name(&pair)]);
    let text = said(b);
    assert!(!text.contains("waits for"), "{text}");
    assert!(!stop.exists(), "the stop stayed after the merge");

    // A file of an earlier version, the kind `merge`: a Warning, the action of the stage.
    let pair = ticket(PLAN3, Some("[\"close\"]"));
    let b = pair.b.as_path();
    let old_merge = serde_json::json!({
        "kind": "merge", "files": ["src/shared.txt"], "at": "2026-01-01T10:00:00Z",
    })
    .to_string();
    put_stop(&pair, "ABC-1", &old_merge);
    let text = said(b);
    assert!(
        text.lines()
            .any(|l| l == "warning: ABC-2 and ABC-1: (no text)"),
        "{text}"
    );
    assert!(!text.contains("waits for"), "{text}");
    assert_eq!(action(&text), BUILD_1, "{text}");

    // The kind `spec`, the earlier Spec stale: the whole ticket.
    put_stop(
        &pair,
        "ABC-1",
        &serde_json::json!({"kind": "spec", "files": [], "at": "2026-01-01T10:00:00Z"}).to_string(),
    );
    let text = said(b);
    assert!(
        text.lines()
            .any(|l| l == "blocked: ABC-2 waits for ABC-1 (spec of ABC-1 is stale)"),
        "{text}"
    );
    assert_eq!(action(&text), WAIT, "{text}");

    // The kind `code` of an earlier version names no step: the whole ticket.
    put_stop(
        &pair,
        "ABC-1",
        &serde_json::json!({"kind": "code", "files": [], "at": "2026-01-01T10:00:00Z"}).to_string(),
    );
    let text = said(b);
    assert!(text.lines().any(|l| l == WHOLE_LINE), "{text}");
    assert_eq!(action(&text), WAIT, "{text}");
}
