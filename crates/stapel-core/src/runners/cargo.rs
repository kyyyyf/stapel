//! The cargo runner: its keys of `[check]`.

use crate::config::Check;

pub const NAME: &str = "cargo";

/// The rule file of the test kinds, relative to the top folder of the repository.
pub const RULE_FILE: &str = ".stapel/config/test-kinds/cargo.toml";

/// The key of `[check]` a run must have trusted.
pub const TRUSTED_KEY: &str = "check.cargo";

/// `(dir, stem)` of `crates/<dir>/tests/<stem>.rs`.
pub fn test_file(path: &str) -> Option<(&str, &str)> {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        ["crates", dir, "tests", file] => Some((dir, file.strip_suffix(".rs")?)),
        _ => None,
    }
}

/// The repository path of the test file of a crate folder and a file stem.
pub fn test_path(dir: &str, file: &str) -> String {
    format!("crates/{dir}/tests/{file}.rs")
}

/// Whether a path is under `crates/*/tests/`.
pub fn under_tests(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() >= 4 && parts[0] == "crates" && parts[2] == "tests"
}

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
