//! The record of a check: takes the parts of all stages, builds the Check record, cuts it to the
//! size of one journal line, appends it and writes the Review block. The field names are in
//! `stapel_core::check_record`.

use super::{MAX_COMMAND, Suite, plan_hash};
use crate::check_run::{CheckRun, RecordFacts};
use stapel_core::check_record::{
    BeforeRecord, CheckRecord, GuardRecord, HistoryEntry, OldTestsRecord, ProjectCommand,
    PyramidRecord, StepRecord, SuiteRecord, path_in,
};
use stapel_core::time::now_rfc3339;
use std::path::Path;

/// At most this many steps go into a record, and this many bytes of a label. The stage of the steps
/// (`steps.rs`) computes the key of a step only while the record keeps the step.
pub(super) const MAX_STEPS: usize = 200;
const MAX_LABEL: usize = 200;
const MAX_REASON: usize = 1024;
/// At most this many project commands, guards and history entries are listed.
const MAX_PROJECT: usize = 20;
/// A record stays below the journal's 64 KiB line limit with room to spare.
const MAX_RECORD: usize = 60 * 1024;

/// What the stages give to the record.
pub(super) struct Parts<'a> {
    pub(super) id: &'a str,
    pub(super) ticket: &'a str,
    pub(super) ticket_dir: &'a Path,
    pub(super) head: &'a str,
    pub(super) tool: &'a str,
    pub(super) run: &'a dyn CheckRun,
    pub(super) facts: RecordFacts<'a>,
    pub(super) log: Option<&'a Path>,
    pub(super) level: &'a str,
    pub(super) lock: &'a str,
    pub(super) excluded: &'a [String],
    pub(super) ok: bool,
    pub(super) steps: Vec<StepRecord>,
    pub(super) suite: &'a Suite,
    pub(super) ticket_suite_members: Option<usize>,
    pub(super) project: Vec<ProjectCommand>,
    pub(super) guards: Vec<GuardRecord>,
    pub(super) pyramid: Option<PyramidRecord>,
    pub(super) refactor_kind: bool,
    pub(super) before: Option<BeforeRecord>,
    pub(super) lost: Option<&'a [String]>,
    pub(super) old_tests: Option<OldTestsRecord>,
    pub(super) target: &'a str,
    pub(super) history: &'a [(String, String)],
    pub(super) end: Option<&'a str>,
}

/// Builds the record, appends it and writes the Review block; false when the record was not written.
pub(super) fn write(parts: Parts<'_>) -> bool {
    let mut record = CheckRecord::new(
        parts.id,
        &now_rfc3339(),
        parts.ticket,
        parts.head,
        parts.tool,
    );
    parts.run.record(&mut record, &parts.facts);
    // The fields that a later check reads (STP-35 AC-6).
    if let Some(path) = parts.log {
        record.log(path);
    }
    record.set_level(parts.level);
    record.set_lock(parts.lock);
    record.set_toolchain(parts.facts.toolchain);
    record.set_plan_hash(&plan_hash(parts.ticket_dir));
    record.suite_exclude(parts.excluded);
    record.set_result(parts.ok);
    let steps_cut = parts.steps.len() > MAX_STEPS;
    let steps: Vec<StepRecord> = parts
        .steps
        .into_iter()
        .take(MAX_STEPS)
        .map(|mut step| {
            step.cut(MAX_LABEL, MAX_REASON);
            step
        })
        .collect();
    record.set_steps(steps);
    let mut suite = SuiteRecord::new(&parts.suite.outcome, parts.suite.counts);
    if let Some(members) = parts.ticket_suite_members {
        suite.ticket(members);
    }
    suite.failing(&parts.suite.failing, parts.suite.failing_more);
    record.suite(suite);
    let mut project = parts.project;
    if !project.is_empty() {
        // Past MAX_PROJECT entries the rest are left out; the record says `project_truncated: true`.
        if project.len() > MAX_PROJECT {
            project.truncate(MAX_PROJECT);
            record.project_truncated();
        }
        for command in &mut project {
            command.cut(MAX_COMMAND);
        }
        record.project(project);
    }
    let mut guards = parts.guards;
    if !guards.is_empty() {
        if guards.len() > MAX_PROJECT {
            guards.truncate(MAX_PROJECT);
            record.guards_truncated();
        }
        for guard in &mut guards {
            guard.cut(MAX_COMMAND);
        }
        record.guards(guards);
    }
    if let Some(pyramid) = parts.pyramid {
        record.pyramid(pyramid);
    }
    // The fields of a Refactor ticket (STP-83 AC-20).
    if parts.refactor_kind {
        record.ticket_kind_refactor();
    }
    if let Some(before) = parts.before {
        record.before(before);
    }
    if let Some(lost) = parts.lost {
        record.lost(lost);
    }
    if let Some(old) = parts.old_tests {
        record.old_tests(old);
    }
    record.target(parts.target);
    if !parts.history.is_empty() {
        // The `history` entries (STP-37 AC-14): `{commit, reason}`, at most `MAX_PROJECT` of them.
        let entries: Vec<HistoryEntry> = parts
            .history
            .iter()
            .take(MAX_PROJECT)
            .map(|(sha, reason)| {
                let mut entry = HistoryEntry::new(sha, reason);
                entry.cut(MAX_COMMAND);
                entry
            })
            .collect();
        record.history(entries);
        if parts.history.len() > MAX_PROJECT {
            record.history_truncated();
        }
    }
    if let Some(end) = parts.end {
        record.end(end);
    }
    if steps_cut {
        record.steps_truncated();
    }
    // Steps are dropped from the end until the record fits one journal line.
    while record.text_len() > MAX_RECORD {
        if !record.drop_last_step() {
            break;
        }
    }
    if let Err(e) = record.append(&path_in(parts.ticket_dir)) {
        warn!("stapel: the check record was not written: {e}");
        return false;
    }
    if let Err(e) = stapel_core::review_block::write(parts.ticket_dir) {
        warn!("stapel: review block not updated: {e}");
    }
    true
}
