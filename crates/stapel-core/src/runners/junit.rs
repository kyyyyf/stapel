//! The junit runner: its keys of `[check]`, their defaults and the globs that name its test files
//! and build inputs.

use super::ProjectRunner;
use crate::build_inputs::{Bounds, BuildInputs, Change as InputChange};
use crate::config::{Check, glob_matches};
use crate::includes::Includes;
use crate::outcomes::{Analysis, Files, Unit};
use crate::steps::{Change, Step, TestId, changes, parent, show};
use crate::ts_tests::{rest_text, test_calls};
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
    /// The `command` of the `[check]`, whose script is a build input.
    command: Option<String>,
}

impl Junit {
    pub fn of_check(check: &Check) -> Junit {
        Junit {
            command: check.command.clone(),
            ..Junit::of_globs(
                check.tests.clone().unwrap_or_default(),
                check.inputs.clone().unwrap_or_default(),
            )
        }
    }

    pub fn of_globs(tests: Vec<String>, inputs: Vec<String>) -> Junit {
        Junit {
            tests,
            inputs,
            command: None,
        }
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

    fn test_text(&self, src: &str, name: &str) -> Option<String> {
        test_calls(src)
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, text)| text)
    }

    fn rest_text(&self, src: &str) -> String {
        rest_text(src)
    }

    fn files_by_value(&self) -> bool {
        true
    }

    fn red_code(
        &self,
        _files: &mut Files,
        _includes: &mut Includes,
        _red: &str,
        _base: &str,
        _head: &str,
        _later_greens: Vec<String>,
        changed: &[Change],
    ) -> Result<Vec<String>, String> {
        let mut code: Vec<String> = changed
            .iter()
            .flat_map(|c| [c.old.clone(), c.new.clone()])
            .flatten()
            .filter(|p| is_code(p, &self.tests))
            .collect();
        code.sort();
        code.dedup();
        Ok(code)
    }

    fn protected_units(
        &self,
        files: &mut Files,
        red: &str,
        head: &str,
        base: &str,
        changed: &[Change],
        tests: &[TestId],
        units: &mut Vec<Unit>,
    ) -> Result<(), String> {
        let globs = &self.tests;
        let root = files.root;
        for c in changed {
            let Some(new) = c.new.as_deref() else {
                continue;
            };
            // STP-28 AC-27: the rest of a test file the RED changed, and any other file of
            // it that matches a test glob.
            if is_test_file(new, globs) {
                let rest = |s: String| rest_text(&s);
                let now = files.get(red, new).map(rest).unwrap_or_default();
                let before = c
                    .old
                    .as_deref()
                    .and_then(|o| files.get(base, o))
                    .map(rest)
                    .unwrap_or_default();
                // Blank space and the `;` after a test call are no helper text.
                let bare = |s: &str| s.replace(|c: char| c.is_whitespace() || c == ';', "");
                if bare(&now) != bare(&before) {
                    units.push(Unit::Rest(new.to_string()));
                }
            } else if globs.iter().any(|g| glob_matches(g, new)) {
                units.push(Unit::File(new.to_string()));
            }
        }
        // STP-28 AC-42: each non-test file matching a test glob in the folder of a step test's
        // file, as at the RED.
        let mut folders: Vec<String> = tests
            .iter()
            .map(|t| {
                let p = t.path();
                p.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default()
            })
            .collect();
        folders.sort();
        folders.dedup();
        for folder in folders {
            let prefix = if folder.is_empty() {
                String::new()
            } else {
                format!("{folder}/")
            };
            let mut listed = crate::git_read::tree_children(root, red, &folder)?;
            // A file a later commit adds or deletes in the folder is protected as well.
            let touched = crate::git_read::touched_names(root, red, head)?;
            for path in touched.split(|b| *b == 0).filter(|p| !p.is_empty()) {
                let direct = std::str::from_utf8(path)
                    .ok()
                    .and_then(|p| p.strip_prefix(prefix.as_str()))
                    .is_some_and(|rest| !rest.contains('/'));
                if direct {
                    listed.push(0);
                    listed.extend_from_slice(path);
                }
            }
            for path in listed.split(|b| *b == 0).filter(|p| !p.is_empty()) {
                let path = String::from_utf8_lossy(path).into_owned();
                let known = units
                    .iter()
                    .any(|u| matches!(u, Unit::File(p) | Unit::Rest(p) if *p == path));
                if !known
                    && !is_test_file(&path, globs)
                    && globs.iter().any(|g| glob_matches(g, &path))
                {
                    units.push(Unit::File(path));
                }
            }
        }
        Ok(())
    }

    fn changes_outside_tests(&self, files: &mut Files, sha: &str, path: &str) -> bool {
        if !is_test_file(path, &self.tests) {
            return false;
        }
        let parent = format!("{sha}^");
        let bare = |s: String| rest_text(&s).replace(|c: char| c.is_whitespace() || c == ';', "");
        files.get(sha, path).map(bare) != files.get(&parent, path).map(bare)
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

    /// The Walk of the input globs, the configuration, and the first word of `command` when it is
    /// a repository path (STP-28 AC-24, AC-25).
    fn build_inputs(
        &self,
        root: &Path,
        key: &str,
        at: &str,
        _steps: &[Step],
        bounds: Bounds,
    ) -> Result<BuildInputs, String> {
        let mut fixed = vec![".stapel/stapel.toml".to_string()];
        let first = self
            .command
            .as_deref()
            .and_then(|c| c.split(' ').find(|w| !w.is_empty()));
        if let Some(word) = first {
            if Path::new(word).is_absolute() {
                if let Some(rel) = input_under(root, word) {
                    fixed.push(rel);
                }
            } else if word.contains('/') {
                fixed.push(word.trim_start_matches("./").to_string());
            }
        }
        crate::build_inputs::analyse_junit(root, key, at, bounds, &self.inputs, &fixed)
    }

    fn walk(&self, root: &Path, key: &str, at: &str, bounds: Bounds) -> Result<Vec<String>, String> {
        crate::build_inputs::range(root, key, at, bounds)
    }

    /// The change that blocks a step (AC-24, AC-25, AC-39), the first one in the Walk:
    /// an input change at or before the step's GREEN commit; a change of `.stapel/stapel.toml` after
    /// the step's RED commit, wherever it falls (a configuration in place at or before the ticket's
    /// first RED blocks no step, as that RED is not after it); a change of the command's script after
    /// the step's RED up to its GREEN commit.
    fn blocking_change<'a>(
        &self,
        a: &Analysis,
        inputs: &'a BuildInputs,
        walk: &[String],
    ) -> Option<&'a InputChange> {
        let place = |c: Option<&crate::steps::StepCommit>| {
            c.and_then(|c| walk.iter().position(|s| *s == c.sha))
        };
        let (red, green) = (place(a.red.as_ref()), place(a.green.as_ref()));
        inputs.walk_changes.iter().find_map(|(change, fixed)| {
            let at = walk.iter().position(|s| *s == change.sha)?;
            let after_green = green.is_some_and(|g| g < at);
            let after_red = red.is_some_and(|r| r < at);
            let blocks = if !*fixed {
                !after_green
            } else if change.path == ".stapel/stapel.toml" {
                after_red
            } else {
                after_red && !after_green
            };
            blocks.then_some(change)
        })
    }

    /// Every `package-lock.json`, `yarn.lock` and `pnpm-lock.yaml` of the commit.
    fn lock_files(&self, root: &Path, commit: &str) -> Vec<String> {
        let listing =
            crate::steps::git_text(root, &["ls-tree", "-r", "--name-only", commit]).unwrap_or_default();
        let mut paths: Vec<String> = Vec::new();
        for path in listing.lines() {
            let name = path.rsplit('/').next().unwrap_or(path);
            if matches!(name, "package-lock.json" | "yarn.lock" | "pnpm-lock.yaml") {
                paths.push(path.to_string());
            }
        }
        paths.sort();
        paths
    }

    /// A `.only` call in a test file.
    fn file_refused(&self, root: &Path, commit: &str, path: &str) -> bool {
        show(root, commit, path).is_some_and(|s| crate::ts_tests::has_only_call(&s))
    }

    fn with_tests_from(&self, base: &str, newer: &str, names: &[String]) -> String {
        crate::ts_tests::with_calls_from(base, newer, names)
    }

    fn reads_tests(&self, path: &str) -> bool {
        is_test_file(path, &self.tests)
    }

    /// Each file that matches one of the test globs.
    fn is_test_support(&self, path: &str) -> bool {
        self.tests.iter().any(|g| glob_matches(g, path))
    }

    fn split_tests(&self, text: &str) -> (Vec<(String, String)>, String) {
        crate::ts_tests::tests_and_rest(text)
    }

    /// The whole name.
    fn run_name(&self, name: &str) -> String {
        name.trim().to_string()
    }

    fn test_key(&self, test: &(String, String)) -> (String, String) {
        test.clone()
    }

    /// No call with `.skip`.
    fn is_live(&self, words: &str) -> bool {
        let mut it = words.split(' ');
        let skipped = it.next().is_some_and(|w| w == "test" || w == "it")
            && it.next() == Some(".")
            && it.next() == Some("skip");
        !skipped
    }

    fn is_cfg_only(&self, _words: &str) -> bool {
        false
    }
}

/// The repository path of the absolute `word` under `root`, with `.` and empty parts dropped and
/// `..` parts resolved: a fixed build input whatever its spelling (STP-28 AC-25, STP-30 CR1-E4).
fn input_under(root: &Path, word: &str) -> Option<String> {
    let rel = Path::new(word).strip_prefix(root).ok()?;
    let mut parts: Vec<&str> = Vec::new();
    for c in rel.components() {
        match c {
            std::path::Component::Normal(p) => parts.push(p.to_str()?),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                parts.pop()?;
            }
            _ => return None,
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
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

/// Whether a path a junit RED changes is code (STP-28 AC-13): it matches no test glob, is not under
/// `docs/` or `.stapel/` and is not a `.md` file.
fn is_code(path: &str, globs: &[String]) -> bool {
    !(globs.iter().any(|g| glob_matches(g, path))
        || path.starts_with("docs/")
        || path.starts_with(".stapel/")
        || path.ends_with(".md"))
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
