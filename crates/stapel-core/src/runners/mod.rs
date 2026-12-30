//! The runners of `stapel check`: one module for each, behind the trait `ProjectRunner`. This
//! file holds the only `match` on the runner name; other files name no runner.

pub mod cargo;
pub mod junit;

use crate::config::Check;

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
