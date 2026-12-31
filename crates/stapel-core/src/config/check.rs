//! `[check]` of `stapel.toml`, and the globs of its test files.

use super::Config;
use serde::{Deserialize, Serialize};

pub(super) const CHECK_COMMENT: &str = "\n# RED to GREEN check of ticket steps (STP-4): `stapel check` runs each step's tests at its\n# RED and GREEN commits and at HEAD; with this section, `stapel close` needs a passing check.\n";

/// The `[check]` block of the starter text with the cargo runner.
pub(super) const CHECK_CARGO: &str = "[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n";

/// The commented `[check]` example of the starter text with no cargo.
pub(super) const CHECK_EXAMPLE: &str = "# [check]\n# runner = \"junit\"\n# command = \"npx jest {file} --ci --reporters=jest-junit\"\n# report = \"junit.xml\"\n# tests = [\"**/*.test.*\"]\n";

pub(super) const PROJECT_COMMENT: &str = "# project = [\"npx prettier --check {files}\"]   # shell commands run after the suite; {files} is the ticket's changed files\n";

/// `[check]`: how `stapel check` runs a ticket's tests (STP-4 AC-7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    #[serde(default = "default_runner")]
    pub runner: String,
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
    /// The cargo program (STP-6 AC-9): an absolute path outside the repository; absent means the
    /// first `cargo` in an absolute `PATH` entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cargo: Option<String>,
    /// The junit runner (STP-28 AC-4): the command template with one word `{file}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// The junit runner: the XML report path, relative to the check copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report: Option<String>,
    /// The junit runner: test file globs; the default is filled in at load.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tests: Option<Vec<String>>,
    /// The junit runner: build input globs; the default is filled in at load.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<Vec<String>>,
    /// The level of `stapel check` (STP-35 AC-7): `steps`, `head` or `full`; absent means `head`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    /// Where `stapel next` demands a check (STP-35 AC-13): `step`, `review`, `close`; absent means
    /// all three.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<Vec<String>>,
    /// The cargo runner (STP-35 AC-12): `--skip` filters for the local suite below `full`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suite_exclude: Option<Vec<String>>,
    /// The cargo runner (STP-45 AC-11): `-j <n>` for every cargo test run of the check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jobs: Option<i64>,
    /// The cargo runner (STP-45 AC-11): `--test-threads=<n>` for every run that runs tests.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_threads: Option<i64>,
    /// The cargo runner (STP-45 AC-9): seconds between the progress lines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress_secs: Option<i64>,
    /// Project commands (STP-37 AC-1): shell commands run in the check copy after the suite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<Vec<String>>,
}

impl Config {
    /// The runner of a `stapel.toml` text as `Config` reads it: `cargo` without `[check]` or without
    /// `runner`. A malformed `[check]` or text that is not TOML is an error; no other table is read.
    pub fn runner_of(text: &str) -> Result<String, String> {
        let table: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        let Some(check) = table.get("check") else {
            return Ok(default_runner());
        };
        let check: Check = check.clone().try_into().map_err(|e| e.to_string())?;
        Ok(check.runner)
    }

    pub(super) fn check_check(&self) -> Result<(), String> {
        if let Some(check) = &self.check {
            crate::runners::for_check(check)?.validate_keys(check)?;
            if let Some(level) = &check.level {
                if !matches!(level.as_str(), "steps" | "head" | "full") {
                    return Err(format!("check.level must be steps, head or full: {level}"));
                }
            }
            if let Some(points) = &check.points {
                let known = points
                    .iter()
                    .all(|p| matches!(p.as_str(), "step" | "review" | "close"));
                if !known || !points.iter().any(|p| p == "close") {
                    return Err("check.points must hold close and only step, review, close".into());
                }
            }
            if let Some(exclude) = &check.suite_exclude {
                if crate::runners::for_name(&check.runner).reads_report() && !exclude.is_empty() {
                    return Err("check.suite_exclude needs the cargo runner".into());
                }
                if exclude.iter().any(|e| e.trim().is_empty()) {
                    return Err("check.suite_exclude has an empty entry".into());
                }
            }
            for (key, value, max) in [
                ("jobs", check.jobs, 1024),
                ("test_threads", check.test_threads, 1024),
                ("progress_secs", check.progress_secs, 86_400),
            ] {
                if let Some(n) = value {
                    if crate::runners::for_name(&check.runner).reads_report() {
                        return Err(format!("check.{key} needs the cargo runner"));
                    }
                    if !(1..=max).contains(&n) {
                        return Err(format!(
                            "check.{key} must be a whole number from 1 to {max}"
                        ));
                    }
                }
            }
            if let Some(project) = &check.project {
                if project.iter().any(|c| c.trim().is_empty()) {
                    return Err("check.project entries must not be empty".into());
                }
            }
            if !TIMEOUT_RANGE.contains(&check.timeout_secs) {
                return Err(format!(
                    "check.timeout_secs {} is out of range: use {} to {} seconds",
                    check.timeout_secs,
                    TIMEOUT_RANGE.start(),
                    TIMEOUT_RANGE.end()
                ));
            }
        }
        Ok(())
    }
}

/// Whether the glob matches the repository path (STP-28 AC-6): `*` and `?` stay inside one part;
/// `**` as a part matches any parts, none included, but a trailing `/**` needs at least one.
pub fn glob_matches(glob: &str, path: &str) -> bool {
    let g: Vec<&str> = glob.split('/').collect();
    let p: Vec<&str> = path.split('/').collect();
    parts_match(&g, &p)
}

fn parts_match(g: &[&str], p: &[&str]) -> bool {
    match g.split_first() {
        None => p.is_empty(),
        Some((&"**", rest)) => {
            if rest.is_empty() {
                return !p.is_empty();
            }
            (0..=p.len()).any(|n| parts_match(rest, &p[n..]))
        }
        Some((head, rest)) => match p.split_first() {
            Some((part, tail)) => part_matches(head, part) && parts_match(rest, tail),
            None => false,
        },
    }
}

fn part_matches(glob: &str, part: &str) -> bool {
    let g: Vec<char> = glob.chars().collect();
    let s: Vec<char> = part.chars().collect();
    // reach[j]: the first i glob chars match the first j part chars.
    let mut reach = vec![false; s.len() + 1];
    reach[0] = true;
    for c in &g {
        let mut next = vec![false; s.len() + 1];
        if *c == '*' {
            let mut any = false;
            for j in 0..=s.len() {
                any |= reach[j];
                next[j] = any;
            }
        } else {
            for j in 1..=s.len() {
                next[j] = reach[j - 1] && (*c == '?' || *c == s[j - 1]);
            }
        }
        reach = next;
    }
    reach[s.len()]
}

fn default_runner() -> String {
    crate::runners::cargo::NAME.into()
}

fn default_timeout() -> u64 {
    3600
}

pub const TIMEOUT_RANGE: std::ops::RangeInclusive<u64> = 10..=86_400;

/// `[check] cargo`: an absolute path to an executable regular file outside `root`.
/// Tests `[check] cargo` against the repository folder `root`; `check` runs it again before the
/// first run, since a link may change after the load.
pub fn validate_cargo(cargo: &str, root: &std::path::Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let bad = |why: &str| Err(format!("check.cargo \"{cargo}\" {why}"));
    let path = std::path::Path::new(cargo);
    if !path.is_absolute() {
        return bad("is not an absolute path");
    }
    let Ok(real) = path.canonicalize() else {
        return bad("does not exist");
    };
    let Ok(meta) = std::fs::metadata(&real) else {
        return bad("cannot be read");
    };
    if !meta.is_file() {
        return bad("is not a regular file");
    }
    if meta.permissions().mode() & 0o111 == 0 {
        return bad("is not executable");
    }
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    if real.starts_with(&root) {
        return bad("lies inside the repository");
    }
    Ok(())
}

/// A `cargo` found on `PATH` must not lie under the repository folder once links are resolved
/// (STP-6 AC-9).
pub fn validate_path_cargo(cargo: &std::path::Path, root: &std::path::Path) -> Result<(), String> {
    let real = cargo.canonicalize().unwrap_or_else(|_| cargo.to_path_buf());
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    if real.starts_with(&root) {
        return Err(format!(
            "cargo {} found on PATH lies inside the repository",
            cargo.display()
        ));
    }
    Ok(())
}
