//! STP-38: `stapel ledger rules`. Step 6: the counts per rule and ticket.

mod common;

use common::{repo_with_ticket, snapshot, stapel};
use serde_json::{Value, json};
use std::path::Path;

const RULES: &str = ".stapel/config/process-rules.toml";

/// The fixture of the tests of the table before STP-76: a project without the Rules file.
fn repo_without_rules() -> tempfile::TempDir {
    let repo = repo_with_ticket();
    std::fs::remove_file(repo.path().join(RULES)).unwrap();
    repo
}

/// The rows of a table as words, so that a test does not depend on padding.
fn words(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(|l| l.split_whitespace().map(String::from).collect())
        .collect()
}

fn row(cells: &[&str]) -> Vec<String> {
    cells.iter().map(|c| c.to_string()).collect()
}

fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn lines(items: &[Value]) -> String {
    items.iter().map(|l| format!("{l}\n")).collect()
}

/// A finding of `key`; `extra` fields replace or add to the base ones.
fn finding(key: &str, id: &str, severity: &str, extra: Value) -> Value {
    let mut v = json!({
        "id": id,
        "ticket": key,
        "stage": "code-review",
        "round": 1,
        "role": "reviewer",
        "severity": severity,
        "promise": "inside",
        "claim": "a claim",
        "catchable_at": "code",
        "fate": "open",
    });
    for (k, value) in extra.as_object().unwrap() {
        v[k] = value.clone();
    }
    v
}

fn rules_output(dir: &Path) -> String {
    let out = stapel(dir).args(["ledger", "rules"]).assert().success();
    let out = out.get_output();
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    String::from_utf8(out.stdout.clone()).unwrap()
}

#[test]
fn counts_per_rule_and_ticket() {
    let repo = repo_without_rules();
    let dir = repo.path();
    let file = |key: &str| format!(".stapel/tickets/{key}/findings.jsonl");

    put(
        dir,
        &file("ABC-1"),
        &lines(&[
            finding("ABC-1", "F-1", "HIGH", json!({})),
            finding("ABC-1", "F-2", "MEDIUM", json!({"rule": ""})),
            finding("ABC-1", "F-3", "HIGH", json!({"rule": 7})),
            finding("ABC-1", "F-4", "LOW", json!({"rule": "rule 3"})),
        ]),
    );
    put(
        dir,
        &file("ABC-2"),
        &lines(&[
            finding("ABC-2", "F-1", "HIGH", json!({"rule": "rule 3"})),
            finding("ABC-2", "F-2", "HIGH", json!({"rule": " rule 3 "})),
            finding(
                "ABC-2",
                "F-3",
                "HIGH",
                json!({"rule": "rule 9", "promise": "outside"}),
            ),
            finding(
                "ABC-2",
                "F-4",
                "HIGH",
                json!({"rule": "rule 5", "verdict": "false", "evidence": "the code does it"}),
            ),
            finding(
                "ABC-2",
                "F-5",
                "HIGH",
                json!({"rule": "rule 6", "fate": "no-change"}),
            ),
            finding("ABC-2", "F-6", "HIGH", json!({"rule": "rule 7"})),
            finding("ABC-2", "F-7", "LOW", json!({"rule": "rule 8"})),
            json!({"kind": "triage", "id": "F-6", "ticket": "ABC-2", "fate": "open", "verdict": "low"}),
            json!({"kind": "triage", "id": "F-7", "ticket": "ABC-2", "fate": "open", "verdict": "high"}),
        ]),
    );
    put(
        dir,
        &file("ABC-3"),
        &lines(&[
            finding("ABC-3", "F-1", "MEDIUM", json!({"rule": "rule 3"})),
            finding("ABC-3", "F-2", "HIGH", json!({"rule": "Rule 3"})),
        ]),
    );

    let before = snapshot(dir);
    assert_eq!(
        rules_output(dir),
        "rule    ABC-1  ABC-2  ABC-3  total\n\
         Rule 3      0      0      1      1\n\
         none        3      0      0      3\n\
         rule 3      0      2      1      3\n\
         rule 5      0      0      0      0  quiet\n\
         rule 6      0      0      0      0  quiet\n\
         rule 7      0      0      0      0  quiet\n\
         rule 8      0      1      0      1\n\
         rule 9      0      0      0      0  quiet\n"
    );
    assert_eq!(snapshot(dir), before, "ledger rules writes nothing");

    // Seven tickets with findings: the newest five get a column, `total` counts all seven.
    for n in 1..=7 {
        let key = format!("ABC-{n}");
        put(
            dir,
            &file(&key),
            &lines(&[finding(&key, "F-1", "HIGH", json!({"rule": "r"}))]),
        );
    }
    assert_eq!(
        rules_output(dir),
        "rule  ABC-3  ABC-4  ABC-5  ABC-6  ABC-7  total\n\
         r         1      1      1      1      1      7\n"
    );
}

#[test]
fn bad_lines_and_last() {
    fn words(text: &str) -> Vec<Vec<String>> {
        text.lines()
            .map(|l| l.split_whitespace().map(String::from).collect())
            .collect()
    }
    let repo = repo_without_rules();
    let dir = repo.path();
    let file = ".stapel/tickets/ABC-1/findings.jsonl";

    // No ticket with findings.
    assert_eq!(rules_output(dir), "rules: no findings\n");

    // A broken line is skipped, with one notice.
    let mut text = lines(&[finding("ABC-1", "F-1", "HIGH", json!({"rule": "r"}))]);
    text.push_str("{not json\n");
    put(dir, file, &text);
    let out = stapel(dir).args(["ledger", "rules"]).assert().success();
    let out = out.get_output();
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "notice: 1 lines of findings.jsonl skipped\n"
    );
    assert_eq!(
        words(&String::from_utf8_lossy(&out.stdout))[1],
        ["r", "1", "1"]
    );

    // `--last` that is not a whole number of 1 or more.
    for bad in ["0", "x", "-1", "1.5", ""] {
        stapel(dir)
            .args(["ledger", "rules", "--last", bad])
            .assert()
            .code(2);
    }
}

#[test]
fn marks_quiet_rules() {
    // The rows as words, so the test does not depend on padding.
    fn words(text: &str) -> Vec<Vec<String>> {
        text.lines()
            .map(|l| l.split_whitespace().map(String::from).collect())
            .collect()
    }
    let repo = repo_without_rules();
    let dir = repo.path();
    let file = |key: &str| format!(".stapel/tickets/{key}/findings.jsonl");
    let one = |key: &str, rule: &str, severity: &str| {
        lines(&[finding(key, "F-1", severity, json!({"rule": rule}))])
    };
    // a: counted only in the oldest of four tickets. b: only LOW findings.
    // c: counted in the third. none: no count.
    put(dir, &file("ABC-1"), &one("ABC-1", "a", "HIGH"));
    put(dir, &file("ABC-2"), &one("ABC-2", "b", "LOW"));
    put(dir, &file("ABC-3"), &one("ABC-3", "c", "MEDIUM"));
    put(dir, &file("ABC-4"), &one("ABC-4", "", "LOW"));

    let all = words(&rules_output(dir));
    assert_eq!(all[0], ["rule", "ABC-1", "ABC-2", "ABC-3", "ABC-4", "total"]);
    assert_eq!(all[1], ["a", "1", "0", "0", "0", "1", "quiet"]);
    assert_eq!(all[2], ["b", "0", "0", "0", "0", "0", "quiet"]);
    assert_eq!(all[3], ["c", "0", "0", "1", "0", "1"]);
    assert_eq!(all[4], ["none", "0", "0", "0", "0", "0"]);
    assert_eq!(all.len(), 5);

    // `--last 2` shows two columns: no row is marked.
    let out = stapel(dir)
        .args(["ledger", "rules", "--last", "2"])
        .assert()
        .success();
    let text = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(!text.contains("quiet"), "{text}");

    // Two tickets: no row is marked.
    std::fs::remove_dir_all(dir.join(".stapel/tickets/ABC-3")).unwrap();
    std::fs::remove_dir_all(dir.join(".stapel/tickets/ABC-4")).unwrap();
    assert!(!rules_output(dir).contains("quiet"));
}

// STP-38 AC-8: the columns come in key-number order, then prefix order, not lexical order.
#[test]
fn orders_keys_by_number() {
    let repo = repo_without_rules();
    let dir = repo.path();
    for key in ["ABC-10", "XYZ-9", "ABC-9"] {
        put(
            dir,
            &format!(".stapel/tickets/{key}/findings.jsonl"),
            &lines(&[finding(key, "F-1", "HIGH", json!({"rule": "r"}))]),
        );
    }
    let text = rules_output(dir);
    let head: Vec<&str> = text.lines().next().unwrap().split_whitespace().collect();
    assert_eq!(head, ["rule", "ABC-9", "XYZ-9", "ABC-10", "total"], "{text}");
}

const RULES_TEXT: &str = "[[rule]]\nid = \"alpha-one\"\ntext = \"One.\"\n\n\
    [[rule]]\nid = \"beta-two\"\ntext = \"Two.\"\n\n\
    [[rule]]\nid = \"gamma-three\"\ntext = \"Three.\"\n\n\
    [[rule]]\nid = \"delta-four\"\ntext = \"Four.\"\n\n\
    [[rule]]\nid = \"old-one\"\ntext = \"Old one.\"\nretired = true\n\n\
    [[rule]]\nid = \"old-two\"\ntext = \"Old two.\"\nretired = true\n";

// STP-76 AC-11: known ids in file order (also with 0), retired ids with a count, `none`, `(free text)`.
#[test]
fn rows_by_id() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let file = |key: &str| format!(".stapel/tickets/{key}/findings.jsonl");
    put(dir, RULES, RULES_TEXT);
    put(
        dir,
        &file("ABC-1"),
        &lines(&[
            finding("ABC-1", "F-1", "HIGH", json!({"rule": "alpha-one"})),
            finding("ABC-1", "F-2", "HIGH", json!({"rule": "old-one"})),
            finding("ABC-1", "F-3", "HIGH", json!({"rule": ""})),
            finding("ABC-1", "F-4", "HIGH", json!({"rule": "some free words"})),
        ]),
    );
    put(
        dir,
        &file("ABC-2"),
        &lines(&[
            finding("ABC-2", "F-1", "HIGH", json!({"rule": "alpha-one"})),
            finding("ABC-2", "F-2", "HIGH", json!({"rule": "some free words"})),
            finding("ABC-2", "F-3", "MEDIUM", json!({"rule": "other words"})),
            finding("ABC-2", "F-4", "LOW", json!({"rule": "casual words"})),
            finding("ABC-2", "F-5", "HIGH", json!({"rule": "beta-two"})),
        ]),
    );
    put(
        dir,
        &file("ABC-3"),
        &lines(&[
            finding("ABC-3", "F-1", "MEDIUM", json!({"rule": "gamma-three"})),
            finding("ABC-3", "F-2", "HIGH", json!({"rule": "old-one"})),
            finding("ABC-3", "F-3", "HIGH", json!({"rule": "none"})),
        ]),
    );
    let before = snapshot(dir);
    assert_eq!(rules_output(dir), include_str!("golden/ledger_rules.txt"));
    assert_eq!(snapshot(dir), before, "ledger rules writes nothing");
}

// STP-76 AC-12: the newest three tickets with findings judge, whatever `--last` shows.
#[test]
fn quiet_needs_ids() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let file = |key: &str| format!(".stapel/tickets/{key}/findings.jsonl");
    put(dir, RULES, RULES_TEXT);
    // Four tickets; `extra` adds findings to a ticket.
    let build = |extra: &[(&str, &str, &str)]| {
        let base = [
            ("ABC-1", "alpha-one", "HIGH"),
            ("ABC-1", "old-one", "HIGH"),
            ("ABC-2", "beta-two", "HIGH"),
            ("ABC-3", "beta-two", "MEDIUM"),
            ("ABC-4", "none", "HIGH"),
        ];
        for key in ["ABC-1", "ABC-2", "ABC-3", "ABC-4"] {
            let mut items = Vec::new();
            for (n, (_, rule, severity)) in base
                .iter()
                .chain(extra.iter())
                .filter(|(k, _, _)| *k == key)
                .enumerate()
            {
                items.push(finding(key, &format!("F-{n}"), severity, json!({"rule": rule})));
            }
            put(dir, &file(key), &lines(&items));
        }
    };
    let quiet_ids = |text: &str| -> Vec<String> {
        words(text)
            .iter()
            .filter(|r| r.last().is_some_and(|c| c == "quiet"))
            .map(|r| r[0].clone())
            .collect()
    };

    // Three tickets with ids only.
    build(&[]);
    let all = words(&rules_output(dir));
    assert_eq!(all.len(), 8, "{all:?}");
    assert_eq!(all[0], row(&["rule", "ABC-1", "ABC-2", "ABC-3", "ABC-4", "total"]));
    assert_eq!(all[1], row(&["alpha-one", "1", "0", "0", "0", "1", "quiet"]));
    assert_eq!(all[2], row(&["beta-two", "0", "1", "1", "0", "2"]));
    assert_eq!(all[3], row(&["gamma-three", "0", "0", "0", "0", "0", "quiet"]));
    assert_eq!(all[4], row(&["delta-four", "0", "0", "0", "0", "0", "quiet"]));
    assert_eq!(all[5], row(&["old-one", "1", "0", "0", "0", "1", "retired"]));
    assert_eq!(all[6], row(&["none", "0", "0", "0", "1", "1"]));
    assert_eq!(all[7], row(&["(free", "text)", "0", "0", "0", "0", "0"]));

    // `--last 1` shows one column; the three newest tickets still judge.
    let out = stapel(dir)
        .args(["ledger", "rules", "--last", "1"])
        .assert()
        .success();
    let all = words(&String::from_utf8(out.get_output().stdout.clone()).unwrap());
    assert_eq!(all.len(), 8, "{all:?}");
    assert_eq!(all[0], row(&["rule", "ABC-4", "total"]));
    assert_eq!(all[1], row(&["alpha-one", "0", "1", "quiet"]));
    assert_eq!(all[2], row(&["beta-two", "0", "2"]));
    assert_eq!(all[3], row(&["gamma-three", "0", "0", "quiet"]));
    assert_eq!(all[5], row(&["old-one", "0", "1", "retired"]));

    // Free text in the newest ticket, in the third and in the fourth newest.
    build(&[("ABC-4", "free words", "HIGH")]);
    let text = rules_output(dir);
    assert!(quiet_ids(&text).is_empty(), "{text}");
    assert_eq!(
        text.lines().last().unwrap(),
        "quiet: not judged, ABC-4 has free-text rules"
    );
    build(&[("ABC-2", "free words", "MEDIUM")]);
    let text = rules_output(dir);
    assert!(quiet_ids(&text).is_empty(), "{text}");
    assert_eq!(
        text.lines().last().unwrap(),
        "quiet: not judged, ABC-2 has free-text rules"
    );
    build(&[("ABC-1", "free words", "HIGH")]);
    let text = rules_output(dir);
    assert_eq!(quiet_ids(&text), ["alpha-one", "gamma-three", "delta-four"]);
    assert!(!text.contains("not judged"), "{text}");
    assert_eq!(words(&text)[7], row(&["(free", "text)", "1", "0", "0", "0", "1"]));

    // Free words in a LOW finding are no Free text.
    build(&[("ABC-4", "casual words", "LOW")]);
    let text = rules_output(dir);
    assert_eq!(quiet_ids(&text), ["alpha-one", "gamma-three", "delta-four"]);
    assert!(!text.contains("not judged"), "{text}");

    // Two tickets with findings: nobody is judged.
    build(&[]);
    std::fs::remove_dir_all(dir.join(".stapel/tickets/ABC-3")).unwrap();
    std::fs::remove_dir_all(dir.join(".stapel/tickets/ABC-4")).unwrap();
    let text = rules_output(dir);
    assert!(quiet_ids(&text).is_empty(), "{text}");
    assert_eq!(
        text.lines().last().unwrap(),
        "quiet: not judged, fewer than three tickets with findings"
    );
}
