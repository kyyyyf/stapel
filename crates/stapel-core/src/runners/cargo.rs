//! The cargo runner: its keys of `[check]`, where its tests are and what they are called.

use super::ProjectRunner;
use crate::config::Check;

pub const NAME: &str = "cargo";

/// The rule file of the test kinds, relative to the top folder of the repository.
pub const RULE_FILE: &str = ".stapel/config/test-kinds/cargo.toml";

/// The key of `[check]` a run must have trusted.
pub const TRUSTED_KEY: &str = "check.cargo";

/// The cargo rules, for a loaded `[check]` and for any raw name that is no junit. The raw name
/// stays: the mark file of an unknown name is named after the name itself.
pub struct Cargo {
    raw: String,
}

impl Cargo {
    pub fn new(raw: &str) -> Cargo {
        Cargo {
            raw: raw.to_string(),
        }
    }
}

impl ProjectRunner for Cargo {
    fn name(&self) -> &'static str {
        NAME
    }

    fn rule_file(&self) -> &'static str {
        RULE_FILE
    }

    fn mark_file(&self) -> String {
        format!(".stapel/config/test-marks/{}.toml", self.raw)
    }

    fn trusted_key(&self) -> &'static str {
        TRUSTED_KEY
    }

    fn reads_report(&self) -> bool {
        false
    }

    fn has_setup_step(&self) -> bool {
        false
    }

    fn validate_keys(&self, check: &Check) -> Result<(), String> {
        validate_keys(check)
    }

    fn fill_defaults(&self, _check: &mut Check) {}

    fn globs(&self) -> Vec<String> {
        Vec::new()
    }

}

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
