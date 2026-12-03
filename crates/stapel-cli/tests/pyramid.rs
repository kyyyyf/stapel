//! STP-51: `stapel pyramid`. The kinds of the tests come from the rule file
//! `.stapel/config/test-kinds/cargo.toml`; no test runs a nested cargo build (STP-4).

mod common;

use common::{git_repo, stapel};
use std::path::Path;

const RULE_FILE: &str = ".stapel/config/test-kinds/cargo.toml";

fn write_rules(dir: &Path, text: &str) {
    let path = dir.join(RULE_FILE);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// `stapel pyramid` must refuse: exit 2, nothing on stdout, and the message that names the rule file.
fn assert_refused(dir: &Path, case: &str) {
    let out = stapel(dir).arg("pyramid").assert().code(2);
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert_eq!(stdout, "", "{case}: stdout");
    let prefix = format!("stapel: test kinds: {RULE_FILE}: ");
    assert!(
        stderr.starts_with(&prefix) && stderr.trim_end().len() > prefix.len(),
        "{case}: stderr {stderr:?}"
    );
}

#[test]
fn rule_file_refusals() {
    let long = "a".repeat(33);
    let cases: Vec<(&str, String)> = vec![
        ("not toml", "levels = [\n".to_string()),
        (
            "level twice",
            "levels = [\"unit\", \"unit\"]\ntechniques = [\"example\"]\n".to_string(),
        ),
        (
            "in both lists",
            "levels = [\"unit\"]\ntechniques = [\"unit\"]\n".to_string(),
        ),
        (
            "name dash",
            "levels = [\"-\"]\ntechniques = [\"example\"]\n".to_string(),
        ),
        (
            "name no-level",
            "levels = [\"no-level\"]\ntechniques = [\"example\"]\n".to_string(),
        ),
        (
            "name upper",
            "levels = [\"Unit\"]\ntechniques = [\"example\"]\n".to_string(),
        ),
        (
            "name too long",
            format!("levels = [\"{long}\"]\ntechniques = [\"example\"]\n"),
        ),
        (
            "rule of an unknown level",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[level]]\nname = \"huge\"\nplace = \"src\"\n"
                .to_string(),
        ),
        (
            "unknown condition key",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[level]]\nname = \"unit\"\ncolour = \"x\"\n"
                .to_string(),
        ),
        (
            "unknown place",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[level]]\nname = \"unit\"\nplace = \"benches\"\n"
                .to_string(),
        ),
        (
            "empty call_prefix",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[technique]]\nname = \"example\"\ncall_prefix = \"\"\n"
                .to_string(),
        ),
        (
            "level rule named as a technique",
            "levels = [\"unit\"]\ntechniques = [\"golden\"]\n[[level]]\nname = \"golden\"\nplace = \"src\"\n"
                .to_string(),
        ),
        (
            "technique rule with no name",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[technique]]\ncall_prefix = \"golden\"\n"
                .to_string(),
        ),
    ];
    for (case, text) in &cases {
        let repo = git_repo();
        write_rules(repo.path(), text);
        assert_refused(repo.path(), case);
    }

    // The rule file is missing, and so is the grammar library: the rule file message.
    let repo = git_repo();
    std::fs::write(repo.path().join("lib.rs"), "#[test]\nfn a() {}\n").unwrap();
    assert_refused(repo.path(), "missing");

    // A folder at the rule file path.
    let repo = git_repo();
    std::fs::create_dir_all(repo.path().join(RULE_FILE)).unwrap();
    assert_refused(repo.path(), "folder");
}
