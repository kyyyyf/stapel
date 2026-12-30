//! The runners of `stapel check`: one module for each, behind the trait `ProjectRunner`. This
//! file holds the only `match` on the runner name; other files name no runner.

pub mod cargo;
pub mod junit;

use crate::config::Check;
use crate::steps::TestId;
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

    /// The names a test file goes by in a ticket, when it is a test file of this runner.
    fn test_file_forms(&self, _path: &str) -> Option<Vec<String>> {
        None
    }

    /// The names a file goes by at the start of a test name of a ticket.
    fn file_names(&self, path: &str) -> Vec<String>;
}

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

/// The runner of a name of the raw TOML: an unknown name takes the rules of cargo, and keeps the
/// name for its mark file.
pub fn for_name(runner: &str) -> Box<dyn ProjectRunner> {
    match runner {
        junit::NAME => Box::new(junit::Junit::of_globs(Vec::new(), Vec::new())),
        other => Box::new(cargo::Cargo::new(other)),
    }
}
