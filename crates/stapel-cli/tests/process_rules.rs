//! STP-76 step 4: the Rules file `.stapel/config/process-rules.toml` and the Id marks of the skill.

mod common;

use common::{git_repo, read, stapel};
use predicates::str::contains;

const RULES: &str = ".stapel/config/process-rules.toml";
const SKILL: &str = ".claude/skills/stapel/SKILL.md";

/// The ids of the first Rules file, in file order.
const IDS: [&str; 36] = [
    "frame-one-page",
    "frame-non-goal",
    "frame-closed-promise",
    "frame-size-split",
    "frame-places",
    "questions-coverage-map",
    "decisions-dated",
    "prior-art",
    "criterion-one-behaviour",
    "criterion-form",
    "exact-output-golden",
    "inputs-table",
    "external-states-table",
    "review-focus",
    "kinds-table",
    "abuse-table",
    "requirement-link",
    "step-names-tests",
    "step-names-files",
    "step-size",
    "sections-agree",
    "outside-deferred",
    "change-listed",
    "criterion-change-confirmed",
    "design-as-built",
    "drift-review",
    "browser-stand",
    "ticket-lint",
    "private-data-test",
    "red-green-pair",
    "history-line",
    "deletion-check",
    "claims-check",
    "verification-gap",
    "radius-tests",
    "measures-after-close",
];

/// One rule of the file: its id, its text and whether it is retired.
struct Rule {
    id: String,
    text: String,
    retired: bool,
}

/// Reads the Rules file text by the form of the term `Rules file`; panics on each fault.
fn parse_rules(text: &str) -> Vec<Rule> {
    let value: toml::Table = text.parse().unwrap_or_else(|e| panic!("not TOML: {e}"));
    let list = value
        .get("rule")
        .and_then(|v| v.as_array())
        .expect("no [[rule]] list");
    let mut out: Vec<Rule> = Vec::new();
    for item in list {
        let t = item.as_table().expect("a rule is a table");
        let id = t.get("id").and_then(|v| v.as_str()).expect("id").to_string();
        let body = t.get("text").and_then(|v| v.as_str()).expect("text");
        assert!((2..=40).contains(&id.len()), "{id}: length");
        assert!(id.chars().next().unwrap().is_ascii_lowercase(), "{id}: first");
        assert!(
            id.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "{id}: characters"
        );
        assert_ne!(id, "none");
        assert!(out.iter().all(|r| r.id != id), "{id} twice");
        assert!(!body.trim().is_empty(), "{id}: empty text");
        assert!(!body.contains('\n'), "{id}: text has several lines");
        let retired = match t.get("retired") {
            None => false,
            Some(v) => v.as_bool().expect("retired is a boolean"),
        };
        for key in t.keys() {
            assert!(["id", "text", "retired"].contains(&key.as_str()), "{key}");
        }
        out.push(Rule {
            id,
            text: body.to_string(),
            retired,
        });
    }
    out
}

// STP-76 AC-7: `init` writes a valid Rules file when it is missing and keeps an edited one.
#[test]
fn init_writes_the_file() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success()
        .stdout(contains(format!("created: {RULES}")));
    let rules = parse_rules(&read(dir, RULES));
    let ids: Vec<&str> = rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, IDS);
    assert!(rules.iter().all(|r| !r.retired));

    std::fs::write(
        dir.join(RULES),
        "[[rule]]\nid = \"mine\"\ntext = \"An edited rule.\"\n",
    )
    .unwrap();
    let out = stapel(dir).arg("init").assert().success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).into_owned();
    assert!(!stdout.contains("process-rules"), "{stdout}");
    assert_eq!(
        read(dir, RULES),
        "[[rule]]\nid = \"mine\"\ntext = \"An edited rule.\"\n"
    );
}

// STP-76 AC-8: the skill has the Id mark of each known id exactly once and no other Id mark; the
// table names `[spec]` and `[process]` are no marks.
#[test]
fn skill_names_each_id() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let rules = parse_rules(&read(dir, RULES));
    let skill = read(dir, SKILL);
    for rule in rules.iter().filter(|r| !r.retired) {
        let mark = format!("[rule: {}]", rule.id);
        assert_eq!(skill.matches(&mark).count(), 1, "{mark}");
    }
    let mut marks: Vec<&str> = Vec::new();
    let mut rest = skill.as_str();
    while let Some(at) = rest.find("[rule: ") {
        rest = &rest[at + "[rule: ".len()..];
        let end = rest.find(']').expect("a mark is closed");
        marks.push(&rest[..end]);
    }
    for id in &marks {
        let rule = rules.iter().find(|r| r.id == *id);
        assert!(
            rule.is_some_and(|r| !r.retired),
            "mark of an id that is retired or not in the file: {id}"
        );
    }
    assert_eq!(marks.len(), rules.iter().filter(|r| !r.retired).count());
    // The text of a rule is a sentence for the reviewer, with no mark of its own.
    assert!(rules.iter().all(|r| !r.text.contains("[rule:")));
}
