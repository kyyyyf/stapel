//! The runs of a check under the `junit` runner. The bodies stay in `check.rs` until the step that
//! moves them; this module calls them.

use super::CheckRun;
use crate::check::{At, Runner, Suite};
use stapel_core::steps::TestId;
use std::path::Path;

/// The `junit` runner of a check; `command` is its `[check] command`.
pub(crate) struct JunitCheck {
    pub(crate) command: Option<String>,
}

impl CheckRun for JunitCheck {
    fn header(&self, _copy_secs: u64, _clean_secs: u64, _slot_wait: u64) {}

    fn tool_line(&self) {}

    fn toolchain(&self) -> String {
        self.command.clone().unwrap_or_default()
    }

    fn prepare(&self, r: &Runner<'_>) -> Result<(), String> {
        r.wt.checkout(r.head).and_then(|()| r.link_modules())
    }

    fn env(&self, _target: &Path) -> Vec<(&'static str, String)> {
        Vec::new()
    }

    fn before_command(&self, r: &Runner<'_>) -> String {
        match &r.junit {
            Some(j) => format!("{} {}", j.command, j.report),
            None => r.cargo.display().to_string(),
        }
    }

    fn steps(
        &self,
        r: &Runner<'_>,
        _stage: &str,
        commit: &str,
        tests: &[TestId],
        _at_red: bool,
    ) -> At {
        match &r.junit {
            Some(j) => r.at_junit(j, commit, tests),
            None => Err("the junit runner has no command".into()),
        }
    }

    fn suite(
        &self,
        r: &Runner<'_>,
        commit: &str,
        _skip: &[String],
        _chosen: Option<&[String]>,
    ) -> Suite {
        match &r.junit {
            Some(j) => r.suite_junit(commit, j),
            None => Suite {
                outcome: "unverified".into(),
                detail: "the junit runner has no command".into(),
                counts: (0, 0, 0),
                failing: Vec::new(),
                failing_more: 0,
            },
        }
    }
}
