//! The runs of a check that depend on the runner of `[check]`: one implementation for cargo and one
//! for junit. What both share stays in `check.rs` and the files of `check/`: the deadline and the
//! `Runner` in `check.rs`, the log in `check/log.rs` and the judgment of a step in `check/steps.rs`.

mod cargo;
mod cargo_pyramid;
mod junit;
mod junit_pyramid;

use crate::check::{At, Runner, Suite};
use crate::fail::Fail;
use crate::index::{FoundTest, MarkComment};
use crate::pyramid::Runs;
use crate::test_kinds::Kinds;
use stapel_core::build_inputs::BuildInputs;
use stapel_core::check_record::CheckRecord;
use stapel_core::config::Check;
use stapel_core::outcomes::Analysis;
use stapel_core::runners::ProjectRunner;
use stapel_core::steps::TestId;
use stapel_core::worktree::Worktree;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// What a runner puts into the record of a check besides the fields that every runner has.
pub(crate) struct RecordFacts<'a> {
    pub(crate) toolchain: &'a str,
    pub(crate) copy_secs: u64,
    pub(crate) slot_wait: u64,
    pub(crate) suite_build: Option<Duration>,
    pub(crate) suite_run: Option<Duration>,
    pub(crate) slowest: &'a [(String, String)],
}

pub(crate) trait CheckRun {
    /// Adds the fields of the runner to the record of a check.
    fn record(&self, record: &mut CheckRecord, facts: &RecordFacts<'_>);
    /// The lines before `ticket:`.
    fn header(&self, copy_secs: u64, clean_secs: u64, slot_wait: u64);
    /// The line of the program after `ticket:`.
    fn tool_line(&self);
    /// The toolchain part of the step cache key and of the record.
    fn toolchain(&self) -> String;
    /// The program of the runner, found and validated before the check copy is cleaned; empty when
    /// the runner has none.
    fn find_program(&self, key: Option<&str>, root: &Path) -> Result<PathBuf, String>;
    /// Empties the target folder of the check.
    fn clean(&self, folder: &Path) -> Result<(), String>;
    /// Looks for a reason that blocks every run before it starts: a build input changed by a commit
    /// of the ticket (`changed`) or one above the copy. Keeps the toolchain text.
    fn start(
        &self,
        wt: &Worktree,
        cargo: &Path,
        target: &Path,
        timeout: Duration,
        changed: Option<String>,
    ) -> Result<Option<String>, String>;
    /// Compares the toolchain pin of the checked commit with the program; prints its line.
    fn pin(&self, r: &Runner<'_>) -> Result<(), String>;
    /// The reason of `unverified` that holds a step before any run of it.
    fn blocked(
        &self,
        r: &Runner<'_>,
        a: &Analysis,
        inputs: &BuildInputs,
        walk: &[String],
    ) -> Option<String>;
    /// Whether the runner has a ticket suite of `[suites.ticket]`.
    fn ticket_suite(&self) -> bool;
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
    /// The tests of the index of the tree at `top` and the `// stapel:` line comments of their files.
    fn indexed_tests(&self, top: &Path, store: bool) -> Result<(Vec<FoundTest>, Vec<MarkComment>), Fail>;
    /// The tests that `stapel pyramid` counts in the tree at `top`. With `store` false the index cache
    /// is not written.
    fn counted_tests(&self, top: &Path, store: bool) -> Result<Vec<FoundTest>, Fail>;
    /// Adds the tests of the cases of the report of the run to `tests`, and their times, failures and
    /// skips to `runs`; the tests of a runner with no report stay as they are.
    fn add_report_cases(
        &self,
        top: &Path,
        kinds: &Kinds,
        tests: Vec<FoundTest>,
        runs: Option<&mut Runs>,
    ) -> Result<Vec<FoundTest>, Fail>;
    /// Whether a run stopped by the time limit leaves every kind with no known time.
    fn limit_opens_every_kind(&self) -> bool;
    /// The timed runs of `stapel pyramid --time`: the slot of cargo is taken here, and the time limit
    /// counts from after the wait for it.
    fn timed_runs(
        &self,
        top: &Path,
        check: &Check,
        kinds: &Kinds,
        tests: &[FoundTest],
    ) -> Result<Runs, Fail>;
}

/// The runs of the runner called `name` (a raw name of the TOML: an unknown one has the rules of cargo).
pub(crate) fn for_runner(
    name: &str,
    command: Option<&String>,
    report: Option<&String>,
) -> Box<dyn CheckRun> {
    for_check(&*stapel_core::runners::for_name(name), command, report)
}

/// The runs of a runner: the only place that chooses between the two implementations.
pub(crate) fn for_check(
    runner: &dyn ProjectRunner,
    command: Option<&String>,
    report: Option<&String>,
) -> Box<dyn CheckRun> {
    if runner.reads_report() {
        Box::new(junit::JunitCheck {
            command: command.cloned().unwrap_or_default(),
            report: report.cloned().unwrap_or_default(),
        })
    } else {
        Box::new(cargo::CargoRun {
            text: std::cell::RefCell::new(String::new()),
        })
    }
}
