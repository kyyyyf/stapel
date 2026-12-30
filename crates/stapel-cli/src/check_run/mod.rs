//! The runs of a check that depend on the runner of `[check]`: one implementation for cargo and one
//! for junit. What both share (the deadline, the log, the judgment of a step) stays in `check.rs`.

mod cargo;
mod junit;

use crate::check::{At, Runner, Suite};
use stapel_core::steps::TestId;
use std::path::Path;

pub(crate) trait CheckRun {
    /// The lines before `ticket:`.
    fn header(&self, copy_secs: u64, clean_secs: u64, slot_wait: u64);
    /// The line of the program after `ticket:`.
    fn tool_line(&self);
    /// The toolchain part of the step cache key and of the record.
    fn toolchain(&self) -> String;
    /// Sets the check copy to HEAD for the project commands and the guards.
    fn prepare(&self, r: &Runner<'_>) -> Result<(), String>;
    /// The environment of a project command or a guard.
    fn env(&self, target: &Path) -> Vec<(&'static str, String)>;
    /// The command in the key of a kept before run.
    fn before_command(&self, r: &Runner<'_>) -> String;
    /// Runs `tests` at `commit`, once the copy is there with the test files of the step.
    fn steps(
        &self,
        r: &Runner<'_>,
        stage: &str,
        commit: &str,
        tests: &[TestId],
        at_red: bool,
    ) -> At;
    /// The whole suite at `commit`.
    fn suite(
        &self,
        r: &Runner<'_>,
        commit: &str,
        skip: &[String],
        chosen: Option<&[String]>,
    ) -> Suite;
}

/// The runs of the runner of a check.
pub(crate) fn for_check(
    junit: bool,
    command: Option<&String>,
    cargo_text: &str,
) -> Box<dyn CheckRun> {
    if junit {
        Box::new(junit::JunitCheck {
            command: command.cloned(),
        })
    } else {
        Box::new(cargo::CargoRun {
            text: cargo_text.to_string(),
        })
    }
}
