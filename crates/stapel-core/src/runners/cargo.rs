//! The cargo runner: its keys of `[check]`, where its tests are and what they are called.

use super::ProjectRunner;
use crate::config::Check;
use crate::build_inputs::{Bounds, BuildInputs, Change as InputChange, dev_redirect};
use crate::includes::Includes;
use crate::outcomes::{Analysis, Files, Unit};
use crate::rust_tests::{helper_text, test_functions};
use crate::steps::{Change, Step, TestId, changes, parent, show};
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

    fn test_text(&self, src: &str, name: &str) -> Option<String> {
        test_functions(src)
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, text)| text)
    }

    fn rest_text(&self, src: &str) -> String {
        helper_text(src)
    }

    fn files_by_value(&self) -> bool {
        false
    }

    fn red_code(
        &self,
        files: &mut Files,
        includes: &mut Includes,
        red: &str,
        base: &str,
        head: &str,
        later_greens: Vec<String>,
        changed: &[Change],
    ) -> Result<Vec<String>, String> {
        let mut code: Vec<String> = changed
            .iter()
            .filter(|c| is_code(files, red, base, c))
            .map(|c| c.new.clone().or(c.old.clone()).unwrap_or_default())
            .collect();
        let mut seen: Vec<String> = vec![red.to_string(), base.to_string(), head.to_string()];
        seen.extend(later_greens);
        let included = includes.included(&seen, |f| !under_tests(f))?;
        for c in changed {
            for p in [c.old.as_ref(), c.new.as_ref()].into_iter().flatten() {
                if included.contains(p) && !code.contains(p) {
                    code.push(p.clone());
                }
            }
        }
        Ok(code)
    }

    fn protected_units(
        &self,
        files: &mut Files,
        red: &str,
        _head: &str,
        base: &str,
        changed: &[Change],
        tests: &[TestId],
        units: &mut Vec<Unit>,
    ) -> Result<(), String> {
        for c in changed {
            let Some(new) = c.new.as_deref() else {
                continue;
            };
            if !under_tests(new) {
                continue;
            }
            if new.ends_with(".rs") {
                let now = files
                    .get(red, new)
                    .map(|s| helper_text(&s))
                    .unwrap_or_default();
                let before = c
                    .old
                    .as_deref()
                    .and_then(|o| files.get(base, o))
                    .map(|s| helper_text(&s))
                    .unwrap_or_default();
                if now != before {
                    units.push(Unit::Rest(new.to_string()));
                }
            } else {
                units.push(Unit::File(new.to_string()));
            }
        }
        // Every other file under the tests folder of a crate that holds a step test, as at the RED.
        let mut dirs: Vec<&str> = tests.iter().map(|t| t.dir.as_str()).collect();
        dirs.sort();
        dirs.dedup();
        for dir in dirs.into_iter().filter(|d| !d.is_empty()) {
            let listed = crate::git_read::tree_names_under(
                files.root,
                red,
                &format!("crates/{dir}/tests"),
            )?;
            for path in listed.split(|b| *b == 0).filter(|p| !p.is_empty()) {
                let path = String::from_utf8_lossy(path).into_owned();
                let known = units
                    .iter()
                    .any(|u| matches!(u, Unit::File(p) if *p == path));
                if !path.ends_with(".rs") && !known {
                    units.push(Unit::File(path));
                }
            }
        }
        Ok(())
    }

    fn changes_outside_tests(&self, files: &mut Files, sha: &str, path: &str) -> bool {
        if !(under_tests(path) && path.ends_with(".rs")) {
            return false;
        }
        let parent = format!("{sha}^");
        files.get(sha, path).map(|s| helper_text(&s))
            != files.get(&parent, path).map(|s| helper_text(&s))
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

    fn build_inputs(
        &self,
        root: &Path,
        key: &str,
        at: &str,
        steps: &[Step],
        bounds: Bounds,
    ) -> Result<BuildInputs, String> {
        crate::build_inputs::analyse(root, key, at, steps, bounds)
    }

    fn walk(&self, _root: &Path, _key: &str, _at: &str, _bounds: Bounds) -> Result<Vec<String>, String> {
        Ok(Vec::new())
    }

    fn blocking_change<'a>(
        &self,
        _a: &Analysis,
        inputs: &'a BuildInputs,
        _walk: &[String],
    ) -> Option<&'a InputChange> {
        inputs.changed.as_ref()
    }

    fn lock_files(&self, _root: &Path, _commit: &str) -> Vec<String> {
        vec!["Cargo.lock".to_string()]
    }

    fn file_refused(&self, _root: &Path, _commit: &str, _path: &str) -> bool {
        false
    }

    fn with_tests_from(&self, base: &str, newer: &str, names: &[String]) -> String {
        crate::rust_tests::with_tests_from(base, newer, names)
    }

    fn reads_tests(&self, path: &str) -> bool {
        path.ends_with(".rs")
    }

    fn is_test_support(&self, path: &str) -> bool {
        under_tests(path)
    }

    fn split_tests(&self, text: &str) -> (Vec<(String, String)>, String) {
        crate::rust_tests::tests_and_rest(text)
    }

    /// The part after the last `::`.
    fn run_name(&self, name: &str) -> String {
        name.rsplit("::").next().unwrap_or(name).to_string()
    }

    /// The last part of its name, so that a move into a module or another file keeps it, and its
    /// words.
    fn test_key(&self, test: &(String, String)) -> (String, String) {
        (test.0.rsplit("::").next().unwrap_or("").to_string(), test.1.clone())
    }

    /// No attribute `ignore` or `cfg` (these names exactly) before its `fn`.
    fn is_live(&self, words: &str) -> bool {
        let head = words.split(" fn ").next().unwrap_or(words);
        let parts: Vec<&str> = head.split(' ').collect();
        !parts
            .windows(3)
            .any(|w| w[0] == "#" && w[1] == "[" && (w[2] == "ignore" || w[2] == "cfg"))
    }

    /// An attribute `cfg` and no `ignore`.
    fn is_cfg_only(&self, words: &str) -> bool {
        let head = words.split(" fn ").next().unwrap_or(words);
        let parts: Vec<&str> = head.split(' ').collect();
        let has = |name: &str| parts.windows(3).any(|w| w[0] == "#" && w[1] == "[" && w[2] == name);
        has("cfg") && !has("ignore")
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

/// A manifest without its `dev-dependencies` tables, for comparison.
fn manifest_without_dev(text: &str) -> Option<toml::Table> {
    let mut t: toml::Table = toml::from_str(text).ok()?;
    t.remove("dev-dependencies");
    t.remove("dev_dependencies");
    if let Some(toml::Value::Table(targets)) = t.get_mut("target") {
        for (_, v) in targets.iter_mut() {
            if let toml::Value::Table(target) = v {
                target.remove("dev-dependencies");
                target.remove("dev_dependencies");
            }
        }
        // A target table that held only dev-dependencies is gone with them.
        targets.retain(|_, v| !matches!(v, toml::Value::Table(t) if t.is_empty()));
        if targets.is_empty() {
            t.remove("target");
        }
    }
    Some(t)
}

/// Whether a path a RED commit changes is code: a `.rs` file outside `crates/*/tests/`, a
/// `build.rs`, a manifest change outside `dev-dependencies`, or any path outside the test, docs,
/// ticket and markdown paths.
fn is_code_stp4(
    files: &mut Files,
    red: &str,
    base: &str,
    old: Option<&str>,
    new: Option<&str>,
) -> bool {
    let path = new.or(old).unwrap_or("");
    let name = path.rsplit('/').next().unwrap_or(path);
    if name == "build.rs" {
        return true;
    }
    if path.ends_with(".rs") {
        return !under_tests(path);
    }
    if under_tests(path) || name == "Cargo.lock" || path.ends_with(".md") {
        return false;
    }
    if path.starts_with(".stapel/") || path.starts_with("docs/") {
        return false;
    }
    if name == "Cargo.toml" {
        let before = old.and_then(|o| files.get(base, o));
        let after = new.and_then(|n| files.get(red, n));
        return match (before, after) {
            (Some(b), Some(a)) => {
                let (b, a) = (manifest_without_dev(&b), manifest_without_dev(&a));
                b.is_none() || a.is_none() || b != a
            }
            _ => true,
        };
    }
    true
}

/// `is_code_stp4` and the STP-13 rules (AC-6, AC-7, AC-8): a dev-dependency redirect in a manifest, a
/// symbolic link, manifest, `.cargo` path or toolchain file under `crates/*/tests/`, and a file that a
/// manifest at the RED or its parent names by `build` or a target `path`.
fn is_code(files: &mut Files, red: &str, base: &str, c: &Change) -> bool {
    let (old, new) = (c.old.as_deref(), c.new.as_deref());
    if is_code_stp4(files, red, base, old, new) {
        return true;
    }
    let paths: Vec<&str> = [old, new].into_iter().flatten().collect();
    let link = c.old_mode == "120000" || c.new_mode == "120000";
    for path in &paths {
        let name = path.rsplit('/').next().unwrap_or(path);
        if under_tests(path)
            && (link
                || name == "Cargo.toml"
                || name == "rust-toolchain"
                || name == "rust-toolchain.toml"
                || path.split('/').any(|p| p == ".cargo"))
        {
            return true;
        }
        // A commit whose manifests cannot be listed counts as code (D4-1).
        let at_red = files.named_files(red).map(|s| s.contains(*path));
        let at_base = files.named_files(base).map(|s| s.contains(*path));
        if at_red != Some(false) || at_base != Some(false) {
            return true;
        }
    }
    let manifest = paths
        .iter()
        .any(|p| p.rsplit('/').next() == Some("Cargo.toml"));
    if manifest && let (Some(o), Some(n)) = (old, new) {
        let before = files.get(base, o);
        let after = files.get(red, n);
        if let (Some(b), Some(a)) = (before, after) {
            let roots = (files.get(base, "Cargo.toml"), files.get(red, "Cargo.toml"));
            return dev_redirect(&b, &a, n, (roots.0.as_deref(), roots.1.as_deref()));
        }
    }
    false
}

/// Whether a RED commit changes code (STP-4 AC-2); such a commit is no RED for the build-input
/// outcome.
pub fn red_changes_code(root: &Path, red: &str) -> Result<bool, String> {
    let mut files = Files::new(root);
    let base = parent(root, red);
    Ok(changes(root, red)?
        .iter()
        .any(|c| is_code(&mut files, red, &base, c)))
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
