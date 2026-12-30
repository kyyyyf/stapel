//! The cargo runner: its keys of `[check]`, where its tests are and what they are called.

use super::ProjectRunner;
use crate::config::Check;
use crate::rust_tests::test_functions;
use crate::steps::{TestId, changes, parent, show};
use std::collections::BTreeMap;
use std::path::Path;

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

    fn step_tests(&self, root: &Path, red: &str) -> Result<Vec<TestId>, String> {
        step_tests(root, red)
    }

    fn test_id(&self, path: &str, name: &str) -> Option<TestId> {
        let (dir, file) = test_file(path)?;
        Some(TestId {
            dir: dir.to_string(),
            file: file.to_string(),
            name: name.to_string(),
        })
    }

    fn test_forms(&self, test: &TestId) -> Option<Vec<String>> {
        if test.dir.is_empty() {
            return None;
        }
        Some(
            file_forms(&test.dir, &test.file)
                .into_iter()
                .map(|f| format!("{f}::{}", test.name))
                .collect(),
        )
    }

    fn test_file_forms(&self, path: &str) -> Option<Vec<String>> {
        let (dir, stem) = test_file(path)?;
        Some(file_forms(dir, stem))
    }

    fn file_names(&self, path: &str) -> Vec<String> {
        let mut names = Vec::new();
        if !super::junit::is_script(path) {
            let name = path.rsplit('/').next().unwrap_or(path);
            names.push(
                name.rsplit_once('.')
                    .map_or(name, |(stem, _)| stem)
                    .to_string(),
            );
        }
        names.extend(self.test_file_forms(path).into_iter().flatten());
        names
    }
}

/// The names a test file `crates/<dir>/tests/<stem>.rs` goes by in a ticket: `<stem>`,
/// `<dir>/<stem>`, and `<suffix>::<stem>` with the crate suffix after any `-` of the folder name.
pub fn file_forms(dir: &str, stem: &str) -> Vec<String> {
    let mut forms = vec![stem.to_string(), format!("{dir}/{stem}")];
    for (i, _) in dir.match_indices('-') {
        forms.push(format!("{}::{stem}", &dir[i + 1..]));
    }
    forms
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

/// The step tests of a RED commit: test functions whose text it adds or changes.
pub fn step_tests(root: &Path, red: &str) -> Result<Vec<TestId>, String> {
    let base = parent(root, red);
    let mut out = Vec::new();
    for change in changes(root, red)? {
        let Some(new) = &change.new else { continue };
        let Some((dir, file)) = test_file(new) else {
            continue;
        };
        let now = show(root, red, new).unwrap_or_default();
        let before: BTreeMap<String, String> = change
            .old
            .as_deref()
            .and_then(|old| show(root, &base, old))
            .map(|src| test_functions(&src).into_iter().collect())
            .unwrap_or_default();
        for (name, text) in test_functions(&now) {
            if before.get(&name) != Some(&text) {
                out.push(TestId {
                    dir: dir.to_string(),
                    file: file.to_string(),
                    name,
                });
            }
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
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
