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
    suite: impl FnOnce(&str) -> (String, String),
) -> Before {
    if level == "steps" {
        return Before {
            outcome: "skipped".into(),
            detail: "level steps".into(),
            sha: None,
        };
    }
    match start {
        None => Before {
            outcome: "unverified".into(),
            detail: "no start commit".into(),
            sha: None,
        },
        Some(sha) => {
            let (outcome, detail) = suite(sha);
            Before {
                outcome,
                detail,
                sha: Some(sha.to_string()),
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

    /// The line that follows a before run that did not pass: no comparison is made.
    pub(crate) fn not_compared(&self) -> Option<&'static str> {
        (!self.passed()).then_some("lost tests: not compared")
    }
}
