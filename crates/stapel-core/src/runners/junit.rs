//! The junit runner: its keys of `[check]`, their defaults and the globs that name its test files
//! and build inputs.

use super::ProjectRunner;
use crate::config::{Check, glob_matches};
use crate::steps::{TestId, changes, parent, show};
use crate::ts_tests::test_calls;
use std::collections::BTreeMap;
use std::path::Path;

pub const NAME: &str = "junit";

/// The rule file of the test kinds, relative to the top folder of the repository.
pub const RULE_FILE: &str = ".stapel/config/test-kinds/junit.toml";

/// The key of `[check]` a run must have trusted.
pub const TRUSTED_KEY: &str = "check.command";

pub const DEFAULT_TEST_GLOBS: [&str; 3] = ["**/*.test.*", "**/*.spec.*", "**/__tests__/**"];
pub const DEFAULT_INPUT_GLOBS: [&str; 10] = [
    "**/package.json",
    "**/package-lock.json",
    "**/yarn.lock",
    "**/pnpm-lock.yaml",
    "**/jest.config.*",
    "**/tsconfig*.json",
    "**/babel.config.*",
    "**/.babelrc",
    "**/.swcrc",
    "**/jest.setup.*",
];

/// The junit rules with the test and input globs of a `[check]`.
pub struct Junit {
    tests: Vec<String>,
    inputs: Vec<String>,
}

impl Junit {
    pub fn of_check(check: &Check) -> Junit {
        Junit::of_globs(
            check.tests.clone().unwrap_or_default(),
            check.inputs.clone().unwrap_or_default(),
        )
    }

    pub fn of_globs(tests: Vec<String>, inputs: Vec<String>) -> Junit {
        Junit { tests, inputs }
    }
}

impl ProjectRunner for Junit {
    fn name(&self) -> &'static str {
        NAME
    }

    fn rule_file(&self) -> &'static str {
        RULE_FILE
    }

    fn mark_file(&self) -> String {
        format!(".stapel/config/test-marks/{NAME}.toml")
    }

    fn trusted_key(&self) -> &'static str {
        TRUSTED_KEY
    }

    fn reads_report(&self) -> bool {
        true
    }

    fn has_setup_step(&self) -> bool {
        true
    }

    fn validate_keys(&self, check: &Check) -> Result<(), String> {
        validate_keys(check)
    }

    fn fill_defaults(&self, check: &mut Check) {
        fill_defaults(check);
    }

    fn globs(&self) -> Vec<String> {
        self.tests.iter().chain(self.inputs.iter()).cloned().collect()
    }

    fn step_tests(&self, root: &Path, red: &str) -> Result<Vec<TestId>, String> {
        step_tests(root, red, &self.tests)
    }

    fn test_forms(&self, test: &TestId) -> Option<Vec<String>> {
        test.dir.is_empty().then(|| vec![test.to_string()])
    }

    fn file_names(&self, path: &str) -> Vec<String> {
        if is_script(path) {
            vec![path.to_string()]
        } else {
            Vec::new()
        }
    }
}

/// Whether a path is a script file: `*.ts`, `*.tsx`, `*.js`, `*.jsx`, `*.mts`, `*.cts`, `*.mjs` or
/// `*.cjs`.
pub fn is_script(path: &str) -> bool {
    path.rsplit('/')
        .next()
        .and_then(|n| n.rsplit_once('.'))
        .is_some_and(|(_, ext)| {
            ["ts", "tsx", "js", "jsx", "mts", "cts", "mjs", "cjs"].contains(&ext)
        })
}

/// Whether a path is a junit test file (STP-28): it matches a test glob and is a script file.
pub fn is_test_file(path: &str, globs: &[String]) -> bool {
    is_script(path) && globs.iter().any(|g| glob_matches(g, path))
}

/// The step tests of a RED commit under the junit runner: test calls of test files whose text it
/// adds or changes; identity `<file>::<name>`.
pub fn step_tests(root: &Path, red: &str, globs: &[String]) -> Result<Vec<TestId>, String> {
    let base = parent(root, red);
    let mut out = Vec::new();
    for change in changes(root, red)? {
        let Some(new) = &change.new else { continue };
        if !is_test_file(new, globs) {
            continue;
        }
        let now = show(root, red, new).unwrap_or_default();
        let before: BTreeMap<String, String> = change
            .old
            .as_deref()
            .and_then(|old| show(root, &base, old))
            .map(|src| test_calls(&src).into_iter().collect())
            .unwrap_or_default();
        for (name, text) in test_calls(&now) {
            if before.get(&name) != Some(&text) {
                out.push(TestId {
                    dir: String::new(),
                    file: new.clone(),
                    name,
                });
            }
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// Fills the globs the file leaves out.
pub fn fill_defaults(check: &mut Check) {
    let own = |globs: &[&str]| globs.iter().map(|g| g.to_string()).collect();
    check.tests.get_or_insert_with(|| own(&DEFAULT_TEST_GLOBS));
    check
        .inputs
        .get_or_insert_with(|| own(&DEFAULT_INPUT_GLOBS));
}

/// Checks the keys of a `[check]` of this runner.
pub fn validate_keys(check: &Check) -> Result<(), String> {
    if check.cargo.is_some() {
        return Err("check.cargo belongs to the cargo runner: remove it for junit".into());
    }
    let Some(command) = &check.command else {
        return Err("check.command is needed for the junit runner".into());
    };
    validate_command(command)?;
    let Some(report) = &check.report else {
        return Err("check.report is needed for the junit runner".into());
    };
    validate_report(report)?;
    if check.tests.as_ref().is_some_and(|t| t.is_empty()) {
        return Err("check.tests is empty: name at least one glob".into());
    }
    for (key, globs) in [("tests", &check.tests), ("inputs", &check.inputs)] {
        for glob in globs.iter().flatten() {
            validate_glob(key, glob)?;
        }
    }
    Ok(())
}

fn validate_glob(key: &str, glob: &str) -> Result<(), String> {
    let bad = |why: &str| Err(format!("check.{key} \"{glob}\" {why}"));
    if glob.is_empty() {
        return bad("is empty");
    }
    if glob.starts_with('/') {
        return bad("is absolute: use a path relative to the repository");
    }
    if glob.split('/').any(|part| part == "..") {
        return bad("holds ..");
    }
    if glob.contains(['{', '}', '[', ']', '!', '\\']) {
        return bad("holds one of { } [ ] ! \\, which are not supported: use * ? **");
    }
    Ok(())
}

fn validate_report(report: &str) -> Result<(), String> {
    let bad = |why: &str| Err(format!("check.report \"{report}\" {why}"));
    if report.is_empty() {
        return bad("is empty");
    }
    if report.starts_with('/') {
        return bad("is absolute: use a path relative to the check copy");
    }
    if report.split('/').any(|part| part == "..") {
        return bad("holds ..");
    }
    Ok(())
}

fn validate_command(command: &str) -> Result<(), String> {
    let bad = |why: &str| Err(format!("check.command \"{command}\" {why}"));
    let words: Vec<&str> = command.split(' ').filter(|w| !w.is_empty()).collect();
    let marks = command.matches("{file}").count();
    if marks == 0 {
        return bad("has no word {file}");
    }
    if marks > 1 {
        return bad("holds {file} twice");
    }
    let Some(at) = words.iter().position(|w| *w == "{file}") else {
        return bad("holds {file} inside a longer word: make it a word of its own");
    };
    if at == 0 {
        return bad("has no program before {file}");
    }
    if at > 1 && words[at - 1].starts_with('-') {
        return bad(
            "puts {file} after a word that starts with -: put {file} right after the program",
        );
    }
    Ok(())
}
