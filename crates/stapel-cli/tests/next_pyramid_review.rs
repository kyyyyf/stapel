//! STP-64 AC-15: `stapel next` names the action `review-pyramid` at a review point.

mod common;

use common::{read, repo_with_ticket, stapel, stapel_repo};
use std::path::Path;

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The action line of `stapel next` in `dir`.
fn action(dir: &Path) -> String {
    let out = stapel(dir).arg("next").assert().success().get_output().stdout.clone();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().filter(|l| l.starts_with("next: ")).collect();
    assert_eq!(lines.len(), 1, "one action line in: {text}");
    lines[0].to_string()
}

fn catches(key: &str) -> String {
    format!(
        "{{\"v\":1,\"at\":\"2026-12-09\",\"kind\":\"catches\",\"ticket\":\"{key}\",\"note\":\"At the close: counted findings: none\"}}\n"
    )
}

fn decision(note: &str) -> String {
    format!(
        "{{\"v\":1,\"at\":\"2026-12-09\",\"kind\":\"decision\",\"ticket\":\"ABC-9\",\"note\":\"{note}\"}}\n"
    )
}

/// The check record of a closed ticket with `unit` tests of the level `unit`.
fn counts(dir: &Path, key: &str, unit: u32) {
    write(
        dir,
        &format!(".stapel/tickets/{key}/runs.jsonl"),
        &format!(
            "{{\"v\":1,\"kind\":\"check\",\"pyramid\":{{\"outcome\":\"pass\",\"counts\":{{\"unit\":{unit},\"component\":0,\"library-api\":0,\"system\":0,\"e2e\":0}},\"no_level\":0,\"worse\":[]}}}}\n"
        ),
    );
}

fn configure(dir: &Path, target: bool) {
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    write(
        dir,
        ".stapel/config/test-kinds/cargo.toml",
        &std::fs::read_to_string(shipped).unwrap(),
    );
    if target {
        let mut config = read(dir, ".stapel/stapel.toml");
        config.push_str("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n[pyramid.target]\nunit = [1, 100]\n");
        write(dir, ".stapel/stapel.toml", &config);
    }
}

fn keys(from: u32, to: u32) -> String {
    (from..=to).map(|n| catches(&format!("ABC-{n}"))).collect()
}

// AC-15: ten closes with no review decision; a flag with one close; a review decision after the last
// close; an open ticket; no target.
#[test]
fn names_review() {
    let review = |line: &str, key: &str| {
        assert!(line.starts_with("next: review-pyramid"), "{line}");
        assert!(line.contains("stapel pyramid propose"), "{line}");
        assert!(
            line.contains(&format!(
                "stapel ledger add --kind decision --note \"pyramid reviewed: <text>\" {key}"
            )),
            "{line}"
        );
    };
    let new_ticket = "next: new-ticket — stapel new \"<title>\"";

    // Ten closes and no review decision (a decision about the target of another kind of note is no
    // review decision).
    let repo = stapel_repo();
    let dir = repo.path();
    configure(dir, true);
    write(dir, ".stapel/process-ledger.jsonl", &keys(1, 9));
    assert_eq!(action(dir), new_ticket, "nine closes");
    write(dir, ".stapel/process-ledger.jsonl", &keys(1, 10));
    review(&action(dir), "ABC-10");

    // A review decision after the last close ends it; a close after it, with fewer than ten, does not
    // start it.
    write(
        dir,
        ".stapel/process-ledger.jsonl",
        &format!("{}{}", keys(1, 10), decision("pyramid reviewed: fits")),
    );
    assert_eq!(action(dir), new_ticket, "reviewed");
    write(
        dir,
        ".stapel/process-ledger.jsonl",
        &format!("{}{}{}", keys(1, 10), decision("pyramid target: library: fits"), keys(11, 12)),
    );
    assert_eq!(action(dir), new_ticket, "two closes after a target decision");

    // A flag and one close after the review decision: the level `unit` got no new test.
    write(
        dir,
        ".stapel/process-ledger.jsonl",
        &format!(
            "{}{}{}",
            keys(1, 2),
            decision("pyramid reviewed: fits"),
            catches("ABC-3")
        ),
    );
    counts(dir, "ABC-1", 1);
    counts(dir, "ABC-2", 1);
    counts(dir, "ABC-3", 1);
    // The flag held at the review decision (AC-26): one more close makes no review point.
    assert_eq!(action(dir), new_ticket, "flag held at the review decision");
    // The same flag with the review decision after the last close.
    write(
        dir,
        ".stapel/process-ledger.jsonl",
        &format!("{}{}", keys(1, 3), decision("pyramid reviewed: fits")),
    );
    assert_eq!(action(dir), new_ticket, "flag, reviewed after the last close");
    // One close after the decision and no flag: the tests of the level grew.
    write(
        dir,
        ".stapel/process-ledger.jsonl",
        &format!("{}{}{}", keys(1, 2), decision("pyramid reviewed: fits"), catches("ABC-3")),
    );
    counts(dir, "ABC-3", 2);
    assert_eq!(action(dir), new_ticket, "no flag");

    // No target: ten closes name nothing new.
    let repo = stapel_repo();
    let dir = repo.path();
    configure(dir, false);
    write(dir, ".stapel/process-ledger.jsonl", &keys(1, 10));
    assert_eq!(action(dir), new_ticket, "no target");

    // An open ticket on the branch: the action is the one of the ticket.
    let repo = repo_with_ticket();
    let dir = repo.path();
    configure(dir, true);
    write(dir, ".stapel/process-ledger.jsonl", &keys(1, 10));
    assert!(!action(dir).starts_with("next: review-pyramid"), "open ticket");
}

// AC-26: a flag that held at the newest review decision makes no review point; a new flag or N closes
// after the decision do.
#[test]
fn held_flag() {
    let new_ticket = "next: new-ticket — stapel new \"<title>\"";
    let ledger = |dir: &Path, text: &str| write(dir, ".stapel/process-ledger.jsonl", text);
    let reviewed = decision("pyramid reviewed: fits");

    // A level flag held at the decision, one more close: no review point.
    let repo = stapel_repo();
    let dir = repo.path();
    configure(dir, true);
    ledger(dir, &format!("{}{reviewed}{}", keys(1, 2), catches("ABC-3")));
    counts(dir, "ABC-1", 1);
    counts(dir, "ABC-2", 1);
    counts(dir, "ABC-3", 1);
    assert_eq!(action(dir), new_ticket, "level flag held, one close");

    // A new level flag after the decision: the level grew over the first two, then fell back.
    ledger(dir, &format!("{}{reviewed}{}", keys(1, 2), catches("ABC-3")));
    counts(dir, "ABC-1", 3);
    counts(dir, "ABC-2", 4);
    counts(dir, "ABC-3", 3);
    let line = action(dir);
    assert!(line.starts_with("next: review-pyramid"), "new level flag: {line}");

    // N closes after the decision with the old flag: review_every is 2.
    let repo = stapel_repo();
    let dir = repo.path();
    configure(dir, true);
    let mut config = read(dir, ".stapel/stapel.toml");
    config = config.replace("[pyramid.target]", "[pyramid]\nreview_every = 2\n\n[pyramid.target]");
    write(dir, ".stapel/stapel.toml", &config);
    for n in 1..=4 {
        counts(dir, &format!("ABC-{n}"), 1);
    }
    ledger(dir, &format!("{}{reviewed}{}", keys(1, 2), catches("ABC-3")));
    assert_eq!(action(dir), new_ticket, "old flag, one close of two");
    ledger(dir, &format!("{}{reviewed}{}", keys(1, 2), keys(3, 4)));
    let line = action(dir);
    assert!(line.starts_with("next: review-pyramid"), "old flag, two closes: {line}");

    // A departure flag held at the decision: the level grows, two tickets hold a departure Decision.
    let repo = stapel_repo();
    let dir = repo.path();
    configure(dir, true);
    for n in 1..=3 {
        let key = format!("ABC-{n}");
        counts(dir, &key, n);
        let text = if n < 3 {
            format!("# {key}\n\n## Decisions\n\n- 2026-12-09: Decision (pyramid, unit): reason {n}\n")
        } else {
            format!("# {key}\n\n## Decisions\n\n")
        };
        write(dir, &format!(".stapel/tickets/{key}/ticket.md"), &text);
    }
    ledger(dir, &format!("{}{reviewed}{}", keys(1, 2), catches("ABC-3")));
    assert_eq!(action(dir), new_ticket, "departure flag held, one close");
}
