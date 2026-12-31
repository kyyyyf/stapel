//! The runners of `stapel check`: one module for each, behind the trait `ProjectRunner`. This
//! file holds the only `match` on the runner name; other files name no runner.

pub mod cargo;
pub mod junit;

use crate::build_inputs::{Bounds, BuildInputs, Change as InputChange};
use crate::config::Check;
use crate::includes::Includes;
use crate::outcomes::{Analysis, Files, Unit};
use crate::steps::{Change, Step, TestId};
use std::path::Path;

/// What a runner knows about a project: its keys, its files and its names.
pub trait ProjectRunner {
    /// The name of the rules: `cargo` or `junit`; an unknown raw name has the rules of cargo.
    fn name(&self) -> &'static str;

    /// The rule file of the test kinds, relative to the top folder of the repository.
    fn rule_file(&self) -> &'static str;

    /// The data file of the test marks, relative to the top folder of the repository.
    fn mark_file(&self) -> String;

    /// The key of `[check]` that a run of the runner must have trusted.
    fn trusted_key(&self) -> &'static str;

    /// Whether the runner reads a report and has no `cargo` keys and no suites.
    fn reads_report(&self) -> bool;

    /// Whether the check workflow of the runner has the setup step of its own and no suite
    /// workflows.
    fn has_setup_step(&self) -> bool;

    /// Checks the keys of a `[check]` against the runner.
    fn validate_keys(&self, check: &Check) -> Result<(), String>;

    /// Fills the defaults the runner of a loaded `[check]` has.
    fn fill_defaults(&self, check: &mut Check);

    /// The globs of the test files and build inputs that name a path under the runner; none for a
    /// runner that has no globs.
    fn globs(&self) -> Vec<String>;

    /// The step tests of a RED commit: the tests whose text it adds or changes, sorted.
    fn step_tests(&self, root: &Path, red: &str) -> Result<Vec<TestId>, String>;

    /// The test of a path and a name when the path is a test file of this runner.
    fn test_id(&self, _path: &str, _name: &str) -> Option<TestId> {
        None
    }

    /// The names a step test goes by in a ticket, when it is a test of this runner.
    fn test_forms(&self, test: &TestId) -> Option<Vec<String>>;

    /// The text of the test `name` in the source `src`; `None` when the source has no such test.
    fn test_text(&self, src: &str, name: &str) -> Option<String>;

    /// The text of a test file without its tests: helpers, imports and the like.
    fn rest_text(&self, src: &str) -> String;

    /// Whether a protected file is compared by its text only (junit) or by its content and mode.
    fn files_by_value(&self) -> bool;

    /// The paths a RED commit changes that are code: the files that no test or the docs cover.
    /// The paths go in the order of the rule, with no repeat the rule does not remove.
    #[allow(clippy::too_many_arguments)]
    fn red_code(
        &self,
        files: &mut Files,
        includes: &mut Includes,
        red: &str,
        base: &str,
        head: &str,
        later_greens: Vec<String>,
        changed: &[Change],
    ) -> Result<Vec<String>, String>;

    /// Adds to `units` the protected parts of a step beyond its tests: the rest of each test
    /// file and the other files of the tests folders that the RED changed or holds.
    #[allow(clippy::too_many_arguments)]
    fn protected_units(
        &self,
        files: &mut Files,
        red: &str,
        head: &str,
        base: &str,
        changed: &[Change],
        tests: &[TestId],
        units: &mut Vec<Unit>,
    ) -> Result<(), String>;

    /// Whether the commit `sha` changes the file `path` outside its tests (a helper, an import).
    fn changes_outside_tests(&self, files: &mut Files, sha: &str, path: &str) -> bool;

    /// The names a test file goes by in a ticket, when it is a test file of this runner.
    fn test_file_forms(&self, _path: &str) -> Option<Vec<String>> {
        None
    }

    /// The names a file goes by at the start of a test name of a ticket.
    fn file_names(&self, path: &str) -> Vec<String>;

    /// What the range of a ticket says about build inputs.
    fn build_inputs(
        &self,
        root: &Path,
        key: &str,
        at: &str,
        steps: &[Step],
        bounds: Bounds,
    ) -> Result<BuildInputs, String>;

    /// The Walk of the range that the blocked steps are placed in; empty for a runner that judges
    /// the range as a whole.
    fn walk(&self, root: &Path, key: &str, at: &str, bounds: Bounds) -> Result<Vec<String>, String>;

    /// The change of a build input that blocks the step `a`.
    fn blocking_change<'a>(
        &self,
        a: &Analysis,
        inputs: &'a BuildInputs,
        walk: &[String],
    ) -> Option<&'a InputChange>;

    /// The lock files of the project at `commit`, sorted.
    fn lock_files(&self, root: &Path, commit: &str) -> Vec<String>;

    /// Whether the file `path` at `commit` makes the step that holds it unverified before any run
    /// (a `.only` call).
    fn file_refused(&self, root: &Path, commit: &str, path: &str) -> bool;

    /// The text of `base` whose tests `names` come from the text `newer`.
    fn with_tests_from(&self, base: &str, newer: &str, names: &[String]) -> String;

    /// Whether the file holds tests that are read for the old tests of a Refactor ticket.
    fn reads_tests(&self, path: &str) -> bool;

    /// Whether the file is test support (the tests in it apart).
    fn is_test_support(&self, path: &str) -> bool;

    /// The tests of a file with their words, and the words of the rest.
    fn split_tests(&self, text: &str) -> (Vec<(String, String)>, String);

    /// The name of a test in a run.
    fn run_name(&self, name: &str) -> String;

    /// A test as the judgment of the old tests compares it.
    fn test_key(&self, test: &(String, String)) -> (String, String);

    /// Whether the words of a test leave it live.
    fn is_live(&self, words: &str) -> bool;

    /// Whether a test is switched off by a `cfg` alone and counted apart.
    fn is_cfg_only(&self, words: &str) -> bool;
}

/// The name of the runner that reads a report, for the messages of the files that name no runner.
pub const REPORT_RUNNER: &str = junit::NAME;

/// The two runners, to ask for a path or a test whose runner is not known at the place.
fn known() -> [Box<dyn ProjectRunner>; 2] {
    [
        Box::new(cargo::Cargo::new(cargo::NAME)),
        Box::new(junit::Junit::of_globs(Vec::new(), Vec::new())),
    ]
}

/// The test of a path and a name: that of the runner whose test file the path is, else the
/// test of the path itself, with no folder.
pub fn test_id(path: &str, name: &str) -> TestId {
    known()
        .iter()
        .find_map(|r| r.test_id(path, name))
        .unwrap_or_else(|| TestId {
            dir: String::new(),
            file: path.to_string(),
            name: name.to_string(),
        })
}

/// The names under which a step test may stand in a table row of a ticket.
pub fn test_forms(test: &TestId) -> Vec<String> {
    known()
        .iter()
        .find_map(|r| r.test_forms(test))
        .unwrap_or_default()
}

/// The names of a test file that a runner knows by its path, none for a path that is no test file.
pub fn test_file_forms(path: &str) -> Option<Vec<String>> {
    known().iter().find_map(|r| r.test_file_forms(path))
}

/// The names a file goes by at the start of a test name of a ticket.
pub fn file_names(path: &str) -> Vec<String> {
    known().iter().flat_map(|r| r.file_names(path)).collect()
}

/// Whether a path is a script file that a runner of script tests reads: `*.ts`, `*.js` and the like.
pub fn is_script(path: &str) -> bool {
    junit::is_script(path)
}

/// The runner of a loaded `[check]`; an unknown runner is refused with the message of the key check.
pub fn for_check(check: &Check) -> Result<Box<dyn ProjectRunner>, String> {
    match check.runner.as_str() {
        cargo::NAME => Ok(Box::new(cargo::Cargo::new(&check.runner))),
        junit::NAME => Ok(Box::new(junit::Junit::of_check(check))),
        other => Err(format!(
            "check.runner \"{other}\" is not supported: use cargo or junit"
        )),
    }
}

/// The runner of the `[check]` of a repository, cargo when it has none.
pub fn for_config(check: Option<&Check>) -> Result<Box<dyn ProjectRunner>, String> {
    match check {
        Some(check) => for_check(check),
        None => Ok(for_name(cargo::NAME)),
    }
}

/// The runner for the old tests of the project at `root`: a `[check]` that fails to load, or has
/// another runner than junit, gives cargo; a junit `[check]` with no test globs takes the default
/// ones.
pub fn for_root(root: &Path) -> Box<dyn ProjectRunner> {
    let check = std::fs::read_to_string(root.join(".stapel/stapel.toml"))
        .ok()
        .and_then(|text| crate::config::Config::parse_at(&text, root).ok())
        .and_then(|config| config.check)
        .filter(|check| check.runner == junit::NAME);
    match check {
        Some(check) => Box::new(junit::Junit::of_globs(
            check.tests.unwrap_or_else(|| {
                junit::DEFAULT_TEST_GLOBS
                    .iter()
                    .map(|g| g.to_string())
                    .collect()
            }),
            check.inputs.unwrap_or_default(),
        )),
        None => for_name(cargo::NAME),
    }
}

/// The runner of a name of the raw TOML: an unknown name takes the rules of cargo, and keeps the
/// name for its mark file.
pub fn for_name(runner: &str) -> Box<dyn ProjectRunner> {
    match runner {
        junit::NAME => Box::new(junit::Junit::of_globs(Vec::new(), Vec::new())),
        other => Box::new(cargo::Cargo::new(other)),
    }
}
