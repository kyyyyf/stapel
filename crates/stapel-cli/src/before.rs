//! The before run of a Refactor ticket (STP-83 AC-13, AC-14): the suite at the Start commit, its
//! line and the verdict. `check.rs` starts the run; this file holds what is said about it.

use stapel_core::build_inputs::Bounds;
use stapel_core::steps::Step;
use std::path::Path;

/// What the before run found.
pub(crate) struct Before {
    outcome: String,
    detail: String,
    /// The Start commit; `None` when the ticket has none.
    sha: Option<String>,
    /// The Run name of each passing result of the run, one entry for each result.
    passing: Vec<String>,
}

/// What one suite run gave: the outcome, the detail, and the Run names of its passing results.
pub(crate) struct Ran {
    pub(crate) outcome: String,
    pub(crate) detail: String,
    pub(crate) passing: Vec<String>,
    /// The output reached its limit and was cut: the names are not all known.
    pub(crate) cut: bool,
}

/// The Run name of a libtest name: the part after its last `::`; of a doc test the same part of its
/// item, without the line number.
pub(crate) fn run_name(name: &str) -> String {
    let item = match name.split_once(" - ") {
        Some((_, item)) => item.rsplit_once(" (line ").map_or(item, |(i, _)| i),
        None => name,
    };
    item.rsplit("::").next().unwrap_or(item).trim().to_string()
}

/// The Run name of each passing result of the libtest output `stdout`.
pub(crate) fn passing_names(stdout: &str) -> Vec<String> {
    stapel_core::runner::own_lines(stdout)
        .filter_map(crate::suites::result_line)
        .filter(|(_, result)| *result == "ok")
        .map(|(name, _)| run_name(name))
        .collect()
}

/// The Lost tests: each Run name with more passing results in `before` than in `after`, except the
/// `explained` ones; sorted, each once.
pub(crate) fn lost(before: &[String], after: &[String], explained: &[String]) -> Vec<String> {
    let count = |names: &[String], name: &str| names.iter().filter(|n| *n == name).count();
    let mut out: Vec<String> = before
        .iter()
        .filter(|n| !explained.contains(n) && count(before, n) > count(after, n))
        .cloned()
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The line that follows a passing before run: the Lost tests of the after run against it. The
/// second value says whether the check goes on.
pub(crate) fn lost_line(lost: &[String]) -> (String, bool) {
    if lost.is_empty() {
        ("lost tests: none".to_string(), true)
    } else {
        (format!("lost tests: {}", stapel_core::outcomes::named(lost)), false)
    }
}

/// Whether the steps hold a Refactor commit: only then a before run belongs to the check.
pub(crate) fn wanted(steps: &[Step]) -> bool {
    steps.iter().any(|s| s.refactors().next().is_some())
}

/// The Start commit of the ticket.
pub(crate) fn start(root: &Path, key: &str, at: &str, bounds: Bounds) -> Result<Option<String>, String> {
    stapel_core::refactor::start_commit(root, key, at, bounds)
}

/// The before run: nothing at the level `steps`, no run without a Start commit, else `suite` at
/// `start` gives the outcome and the detail.
pub(crate) fn run(
    start: Option<&str>,
    level: &str,
    suite: impl FnOnce(&str) -> Ran,
) -> Before {
    if level == "steps" {
        return Before {
            outcome: "skipped".into(),
            detail: "level steps".into(),
            sha: None,
            passing: Vec::new(),
        };
    }
    match start {
        None => Before {
            outcome: "unverified".into(),
            detail: "no start commit".into(),
            sha: None,
            passing: Vec::new(),
        },
        Some(sha) => {
            let ran = suite(sha);
            // A cut output does not hold every name: the run is not verified.
            let (outcome, detail) = if ran.cut {
                ("unverified".to_string(), "the output was cut".to_string())
            } else {
                (ran.outcome, ran.detail)
            };
            Before {
                outcome,
                detail,
                sha: Some(sha.to_string()),
                passing: ran.passing,
            }
        }
    }
}

impl Before {
    /// The line `suite before: <outcome>: <detail> at <sha>`.
    pub(crate) fn line(&self) -> String {
        match &self.sha {
            Some(sha) => format!(
                "suite before: {}: {} at {}",
                self.outcome,
                self.detail,
                crate::check::short(sha)
            ),
            None => format!("suite before: {}: {}", self.outcome, self.detail),
        }
    }

    /// Whether the run does not stop the check: it passed, or it was skipped at the level `steps`.
    pub(crate) fn passed(&self) -> bool {
        self.outcome == "pass" || self.outcome == "skipped"
    }

    /// Whether the before run was made and passed: only then the Lost tests are compared.
    pub(crate) fn compares(&self) -> bool {
        self.outcome == "pass"
    }

    /// The Run names of the passing results of the before run.
    pub(crate) fn passing(&self) -> &[String] {
        &self.passing
    }

    /// The line that follows a before run that did not pass: no comparison is made.
    pub(crate) fn not_compared(&self) -> Option<&'static str> {
        (!self.passed()).then_some("lost tests: not compared")
    }
}
