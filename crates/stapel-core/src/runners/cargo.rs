//! The cargo runner: its keys of `[check]`.

use crate::config::Check;

pub const NAME: &str = "cargo";

/// The rule file of the test kinds, relative to the top folder of the repository.
pub const RULE_FILE: &str = ".stapel/config/test-kinds/cargo.toml";

/// The key of `[check]` a run must have trusted.
pub const TRUSTED_KEY: &str = "check.cargo";

/// Checks the keys of a `[check]` of this runner.
pub fn validate_keys(check: &Check) -> Result<(), String> {
    for (key, set) in [
        ("command", check.command.is_some()),
        ("report", check.report.is_some()),
        ("tests", check.tests.is_some()),
        ("inputs", check.inputs.is_some()),
    ] {
        if set {
            return Err(format!(
                "check.{key} is a junit key: set runner = \"junit\" or remove it"
            ));
        }
    }
    Ok(())
}
