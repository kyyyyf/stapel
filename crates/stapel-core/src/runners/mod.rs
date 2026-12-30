//! The runners of `stapel check`: one module for each, and the functions that ask them by the
//! runner word of `[check]`. Other files name no runner.

pub mod cargo;
pub mod junit;

use crate::config::Check;

/// Checks the keys of a `[check]` against its runner; an unknown runner is refused.
pub fn validate_keys(check: &Check) -> Result<(), String> {
    match check.runner.as_str() {
        cargo::NAME => cargo::validate_keys(check),
        junit::NAME => junit::validate_keys(check),
        other => Err(format!(
            "check.runner \"{other}\" is not supported: use cargo or junit"
        )),
    }
}

/// Fills the defaults the runner of a loaded `[check]` has.
pub fn fill_defaults(check: &mut Check) {
    if check.runner == junit::NAME {
        junit::fill_defaults(check);
    }
}

/// Whether the runner takes the keys of the cargo runner (`suite_exclude`, `jobs`, `test_threads`,
/// `progress_secs`).
pub fn takes_cargo_keys(check: &Check) -> bool {
    check.runner != junit::NAME
}

/// Whether the runner of this name reads a report and has no `cargo` keys and no suites; an unknown
/// name counts as cargo, as the readers of the raw TOML do.
pub fn reads_report(runner: &str) -> bool {
    runner == junit::NAME
}

/// The runner whose rules a name of the raw TOML takes: an unknown name counts as cargo.
pub fn known_name(runner: &str) -> &'static str {
    if reads_report(runner) {
        junit::NAME
    } else {
        cargo::NAME
    }
}

/// The rule file of the test kinds of the runner, relative to the top folder of the repository.
pub fn rule_file(runner: &str) -> &'static str {
    if reads_report(runner) {
        junit::RULE_FILE
    } else {
        cargo::RULE_FILE
    }
}

/// The data file of the test marks of the runner, relative to the top folder of the repository.
pub fn mark_file(runner: &str) -> String {
    format!(".stapel/config/test-marks/{runner}.toml")
}

/// The key of `[check]` that a run of the runner must have trusted.
pub fn trusted_key(runner: &str) -> &'static str {
    if reads_report(runner) {
        junit::TRUSTED_KEY
    } else {
        cargo::TRUSTED_KEY
    }
}

/// Whether the check workflow of the runner has the setup step of its own and no suite workflows.
pub fn has_setup_step(runner: &str) -> bool {
    reads_report(runner)
}

/// The globs of the test files and build inputs that name a path under the runner, as the
/// config holds them; none for a runner that has no globs.
pub fn globs(check: &Check) -> Vec<&String> {
    if check.runner == junit::NAME {
        check.tests.iter().chain(check.inputs.iter()).flatten().collect()
    } else {
        Vec::new()
    }
}
