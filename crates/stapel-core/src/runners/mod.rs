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

/// The globs of the test files and build inputs that name a path under the runner, as the
/// config holds them; none for a runner that has no globs.
pub fn globs(check: &Check) -> Vec<&String> {
    if check.runner == junit::NAME {
        check.tests.iter().chain(check.inputs.iter()).flatten().collect()
    } else {
        Vec::new()
    }
}
