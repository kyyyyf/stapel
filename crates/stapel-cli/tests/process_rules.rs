//! STP-76 step 4: the Rules file `.stapel/config/process-rules.toml` and the Id marks of the skill.

mod common;

use common::{git_repo, read, repo_with_ticket, stapel};
use predicates::str::contains;
use serde_json::{Value, json};
use std::path::Path;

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

const TARGET: &str = ".stapel/tickets/ABC-1/findings.jsonl";
const FILE_PLACE: &str = "the ids are in .stapel/config/process-rules.toml";

/// A valid finding of ABC-1.
fn finding(id: &str) -> Value {
    json!({
        "id": id,
        "ticket": "ABC-1",
        "stage": "code-review",
        "round": 1,
        "role": "reviewer",
        "severity": "HIGH",
        "promise": "inside",
        "claim": "a claim",
        "catchable_at": "code",
        "fate": "patch",
    })
}

fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The lines as the file text.
fn text_of(records: &[Value]) -> String {
    records.iter().map(|r| format!("{r}\n")).collect()
}

fn target_text(dir: &Path) -> Option<String> {
    std::fs::read_to_string(dir.join(TARGET)).ok()
}

/// Imports `in.jsonl` and returns the stderr of the exit 2; nothing is on stdout or in the target.
fn import_refused(dir: &Path) -> String {
    let before = target_text(dir);
    let out = stapel(dir)
        .args(["findings", "import", "in.jsonl"])
        .assert()
        .code(2)
        .get_output()
        .clone();
    assert!(out.stdout.is_empty());
    assert_eq!(target_text(dir), before, "wrote something");
    String::from_utf8(out.stderr).unwrap()
}

/// Imports `in.jsonl` and expects success.
fn import_ok(dir: &Path) {
    stapel(dir)
        .args(["findings", "import", "in.jsonl"])
        .assert()
        .success();
}

// STP-76 AC-9: with the Rules file the `rule` is a known id, `none` or absent; `rule_note` is
// absent or 1 to 500 characters; the refusal names the place of today and imports nothing.
#[test]
fn import_checks_the_id() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    put(
        dir,
        RULES,
        "[[rule]]\nid = \"first-rule\"\ntext = \"One.\"\n\n\
         [[rule]]\nid = \"old-rule\"\ntext = \"Two.\"\nretired = true\n",
    );
    // The accepted forms, one file: a known id, `none`, no rule, a note of 500 characters.
    let mut a = finding("F-1");
    a["rule"] = json!("first-rule");
    let mut b = finding("F-2");
    b["rule"] = json!("none");
    b["rule_note"] = json!("é".repeat(500));
    let c = finding("F-3");
    let mut d = finding("F-4");
    d["rule"] = json!("first-rule");
    d["rule_note"] = json!("a note");
    let all = text_of(&[a, b, c, d]);
    put(dir, "in.jsonl", &all);
    import_ok(dir);
    let stored = target_text(dir).unwrap();
    assert_eq!(stored.lines().count(), 4);
    // The note is kept as it was given.
    let second: Value = serde_json::from_str(stored.lines().nth(1).unwrap()).unwrap();
    assert_eq!(second["rule_note"], json!("é".repeat(500)));
    assert_eq!(second["rule"], json!("none"));
    std::fs::remove_file(dir.join(TARGET)).unwrap();

    // Each refusal: the record, the reason after `in.jsonl:2: `.
    let refusals: Vec<(String, Value, String)> = {
        let with = |name: &str, value: Value| {
            let mut v = finding("F-2");
            v[name] = value;
            v
        };
        let mut out = vec![
            (
                "free words".to_string(),
                with("rule", json!("rule 3")),
                format!("rule: unknown id rule 3; {FILE_PLACE}"),
            ),
            (
                "another case".to_string(),
                with("rule", json!("First-Rule")),
                format!("rule: unknown id First-Rule; {FILE_PLACE}"),
            ),
            (
                "retired".to_string(),
                with("rule", json!("old-rule")),
                "rule: old-rule is retired".to_string(),
            ),
        ];
        let note = "rule_note: must be a text of at most 500 characters";
        for (name, value) in [
            ("note of 501", json!("é".repeat(501))),
            ("note a number", json!(7)),
            ("note empty", json!("")),
            ("note null", Value::Null),
        ] {
            out.push((name.to_string(), with("rule_note", value), note.to_string()));
        }
        out
    };
    for (name, record, reason) in &refusals {
        // The first record is good: a refusal of the second imports nothing.
        put(dir, "in.jsonl", &text_of(&[finding("F-1"), record.clone()]));
        let err = import_refused(dir);
        assert_eq!(err, format!("stapel: in.jsonl:2: {reason}\n"), "{name}");
    }
    // A mark of the rule is judged by the exact text: spaces count.
    let mut spaced = finding("F-1");
    spaced["rule"] = json!(" first-rule");
    put(dir, "in.jsonl", &text_of(&[spaced]));
    assert!(import_refused(dir).contains("rule: unknown id  first-rule; "));

    // Finding that stand in the file already do not stop an import of valid records.
    let mut old = finding("F-0");
    old["rule"] = json!("a free text of the old days");
    put(dir, TARGET, &text_of(&[old]));
    let mut good = finding("F-1");
    good["rule"] = json!("first-rule");
    put(dir, "in.jsonl", &text_of(&[good]));
    import_ok(dir);
    assert_eq!(target_text(dir).unwrap().lines().count(), 2);

    // No `[[rule]]` at all: only `none` is allowed.
    put(dir, RULES, "");
    let mut none = finding("F-5");
    none["rule"] = json!("none");
    put(dir, "in.jsonl", &text_of(&[none]));
    import_ok(dir);
    let mut free = finding("F-6");
    free["rule"] = json!("first-rule");
    put(dir, "in.jsonl", &text_of(&[free]));
    assert!(import_refused(dir).contains("rule: unknown id first-rule; "));
}

// STP-76 AC-10: no Rules file: as before; a bad file: exit 2 for the import and `ledger rules`.
#[test]
fn missing_and_bad_file() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    // No file: any text is the `rule`, `rule_note` is not judged.
    std::fs::remove_file(dir.join(RULES)).unwrap();
    let mut free = finding("F-1");
    free["rule"] = json!("rule 3");
    free["rule_note"] = json!(7);
    let mut long = finding("F-2");
    long["rule_note"] = json!("x".repeat(600));
    put(dir, "in.jsonl", &text_of(&[free, long]));
    import_ok(dir);
    assert_eq!(target_text(dir).unwrap().lines().count(), 2);
    std::fs::remove_file(dir.join(TARGET)).unwrap();

    let ok_rule = "[[rule]]\nid = \"first-rule\"\ntext = \"One.\"\n";
    let bad: Vec<(&str, String)> = vec![
        ("not toml", "this is [ not toml".to_string()),
        (
            "id twice",
            format!("{ok_rule}\n{ok_rule}"),
        ),
        (
            "id none",
            "[[rule]]\nid = \"none\"\ntext = \"One.\"\n".to_string(),
        ),
        (
            "id with a blank",
            "[[rule]]\nid = \"a b\"\ntext = \"One.\"\n".to_string(),
        ),
        (
            "empty text",
            "[[rule]]\nid = \"first-rule\"\ntext = \"\"\n".to_string(),
        ),
        (
            "text with a carriage return",
            "[[rule]]\nid = \"first-rule\"\ntext = \"one\\rtwo\"\n".to_string(),
        ),
        (
            "unknown key",
            "[[rule]]\nid = \"first-rule\"\ntext = \"One.\"\nextra = 1\n".to_string(),
        ),
    ];
    let mut good = finding("F-1");
    good["rule"] = json!("none");
    put(dir, "in.jsonl", &text_of(&[good]));
    let place = format!("stapel: {RULES}: ");
    for (name, text) in &bad {
        put(dir, RULES, text);
        let err = import_refused(dir);
        assert!(err.starts_with(&place), "{name}: {err}");
        assert!(err.ends_with('\n') && err.matches('\n').count() == 1, "{name}: {err}");
        let out = stapel(dir)
            .args(["ledger", "rules"])
            .assert()
            .code(2)
            .get_output()
            .clone();
        assert!(out.stdout.is_empty(), "{name}");
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.starts_with(&place), "{name}: {err}");
    }
    // A path that cannot be read as a file is a bad file, not a missing one.
    std::fs::remove_file(dir.join(RULES)).unwrap();
    std::fs::create_dir(dir.join(RULES)).unwrap();
    assert!(import_refused(dir).starts_with(&place));
    stapel(dir).args(["ledger", "rules"]).assert().code(2);
    std::fs::remove_dir(dir.join(RULES)).unwrap();
    std::os::unix::fs::symlink("no-such-target.toml", dir.join(RULES)).unwrap();
    assert!(import_refused(dir).starts_with(&place));
    stapel(dir).args(["ledger", "rules"]).assert().code(2);
}
