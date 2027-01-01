//! The steps of `stapel check`: the judgment of each step, the cached step, the lines and times of a
//! step, then the lines of the history commits and of the old tests of a Refactor ticket (STP-86).

use super::record::MAX_STEPS;
use super::{At, Prepared, Runner, history_lines, refuse, say_step, sha256_hex, short};
use stapel_core::build_inputs;
use stapel_core::check_record::{CheckRecord, OldTestsRecord, StepRecord, StepTimes};
use stapel_core::outcomes::{Analysis, MAX_NAMED, history_outcome, passing};
use stapel_core::runner::TestState;
use stapel_core::steps::{TestId, show};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

/// What the steps give to the stages after them and to the record.
pub(super) struct Judged {
    /// Whether every step passes and the old tests of a Refactor ticket are explained.
    pub(super) ok: bool,
    /// The record part of each step.
    pub(super) steps: Vec<StepRecord>,
    /// STP-37 AC-13: the history commits of the range as (full id, reason), oldest first.
    pub(super) history: Vec<(String, String)>,
    /// The Changed old tests of a Refactor ticket, held for the lost tests.
    pub(super) old_held: Option<stapel_core::refactor::OldTests>,
    pub(super) old_tests: Option<OldTestsRecord>,
}

/// Judges each step, prints its lines and then the lines of the history commits and of the old
/// tests. An `Err` is the exit code of the check: a git error there ends it after the step lines.
pub(super) fn judge(
    p: &Prepared,
    runner: &Runner<'_>,
    lock_now: &str,
    toolchain_now: &str,
    tool_now: &str,
) -> Result<Judged, ExitCode> {
    let (root, ticket, at) = (&p.root, &p.ticket, &p.at);
    let (bounds, inputs) = (p.bounds(), &p.inputs);
    let (analyses, walk, level_now) = (&p.analyses, &p.walk, &p.level_now);
    let mut ok = true;
    let mut steps_json = Vec::new();
    for a in analyses {
        let blocked = runner.run.blocked(&runner, a, &inputs, &walk);
        runner.times.borrow_mut().clear();
        let (outcome, reason) = match history_outcome(a, blocked.as_deref()) {
            Some(o) => o,
            None => {
                // A cached step skips RED and GREEN below the level `full` (AC-4); one that
                // does not hold at HEAD runs in full.
                let source = if level_now == "full" {
                    None
                } else {
                    cached_from(
                        &ticket.dir,
                        &ticket.key,
                        a,
                        &step_key(&root, a),
                        &lock_now,
                        &toolchain_now,
                        &tool_now,
                    )
                };
                match source {
                    // At the level `steps` a cached step runs nothing (AC-8).
                    Some(from) if level_now == "steps" => ("cached".to_string(), from),
                    Some(from) => match runner.step(a, true) {
                        (o, _) if o == "cached" => (o, from),
                        _ => runner.step(a, false),
                    },
                    None => runner.step(a, false),
                }
            }
        };
        ok &= passing(&outcome);
        let step_times = times_of(&runner.times.borrow());
        // For a cached step the reason is the id of the record that ran it.
        let from = (outcome == "cached").then(|| reason.clone());
        // The record keeps the first steps only and cuts their texts (`record.rs`), so the key is
        // computed for a step that it keeps; a later step only counts in `steps_truncated`.
        let record_key = if steps_json.len() < MAX_STEPS {
            step_key(&root, a)
        } else {
            String::new()
        };
        let mut step_json = StepRecord::new(
            &a.label,
            (
                a.red.as_ref().map(|c| c.sha.clone()),
                a.green.as_ref().map(|c| c.sha.clone()),
            ),
            &outcome,
            &reason,
            a.tests.len(),
            &record_key,
            names_of(&outcome, &reason),
        );
        if let Some(from) = &from {
            step_json.cached_from(from);
        }
        if let Some((_, times)) = &step_times {
            step_json.times(times.clone());
        }
        steps_json.push(step_json);
        say_step(a, &outcome, &reason);
        if let Some((line, _)) = &step_times {
            say!("{line}");
        }
    }
    // The history commits of the range, before the suite line (STP-37 AC-13).
    let history = match build_inputs::history_commits(&root, &ticket.key, &at, bounds) {
        Ok(h) => h,
        Err(e) => return Err(refuse(e)),
    };
    for line in history_lines(&history) {
        say!("{line}");
    }
    // The Changed old tests of a Refactor ticket (STP-83 AC-7, AC-8).
    let mut old_held: Option<stapel_core::refactor::OldTests> = None;
    let mut old_tests_json: Option<OldTestsRecord> = None;
    match stapel_core::refactor::old_tests_of(&root, &ticket.key, &at, bounds) {
        Ok(Some(old)) => {
            old_tests_json = Some(OldTestsRecord::new(
                old.changes.len(),
                old.changes.iter().filter(|c| c.reason.is_none()).count(),
            ));
            for line in old.lines() {
                say!("{line}");
            }
            ok &= old.unexplained().is_empty();
            old_held = Some(old);
        }
        Ok(None) => {}
        Err(e) => return Err(refuse(e)),
    }
    Ok(Judged {
        ok,
        steps: steps_json,
        history,
        old_held,
        old_tests: old_tests_json,
    })
}

/// The test hash of a step: SHA-256 of its sorted test ids, one per line.
fn tests_hash(tests: &[TestId]) -> String {
    let mut ids: Vec<String> = tests.iter().map(ToString::to_string).collect();
    ids.sort();
    let text: String = ids.iter().map(|i| format!("{i}\n")).collect();
    sha256_hex(&[&text])
}

/// The cache key of a step: its test hash; with history commits the hash of the history text of its
/// RED run (path, history commit and text hash) joins it (STP-37 AC-10). A step without history
/// commits keeps the plain test hash.
fn step_key(root: &Path, a: &Analysis) -> String {
    let base = tests_hash(&a.tests);
    if a.red_files.is_empty() {
        return base;
    }
    let mut files: Vec<&(String, String)> = a.red_files.iter().collect();
    files.sort();
    let mut text = format!("{base}\n");
    for (path, commit) in files {
        let body = stapel_core::steps::show(root, commit, path).unwrap_or_default();
        text.push_str(&format!("{path} {commit} {}\n", sha256_hex(&[&body])));
    }
    sha256_hex(&[&text])
}

/// The names in a reason that lists tests or paths, at most 20.
fn names_of(outcome: &str, reason: &str) -> Vec<String> {
    if !["no-red", "not-green", "removed", "tests-changed"].contains(&outcome) {
        return Vec::new();
    }
    let list = reason.split(" and ").next().unwrap_or(reason);
    list.split(", ")
        .filter(|n| !n.is_empty())
        .take(MAX_NAMED)
        .map(String::from)
        .collect()
}

/// The `times:` line of a step and its record object, `None` when the step ran no cargo.
fn times_of(times: &BTreeMap<&'static str, Duration>) -> Option<(String, StepTimes)> {
    if times.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    let mut record = StepTimes::default();
    for kind in ["RED", "GREEN", "HEAD"] {
        if let Some(d) = times.get(kind) {
            parts.push(format!("{kind} {} s", d.as_secs()));
            record.set(kind, d.as_secs());
        }
    }
    Some((format!("  times: {}", parts.join(", ")), record))
}

/// The id of the passing record that ran a step with this key, `None` when no record did (STP-35
/// AC-4, AC-5). A record without a key field, a failing record, a malformed line and a record of
/// another ticket are no source; the source step must be `pass` or `cached`.
fn cached_from(
    dir: &Path,
    ticket: &str,
    a: &Analysis,
    want_tests: &str,
    lock: &str,
    toolchain: &str,
    tool: &str,
) -> Option<String> {
    let (red, green) = (a.red.as_ref()?, a.green.as_ref()?);
    let mut found = None;
    for r in CheckRecord::loose(dir) {
        if r.ticket() != Some(ticket)
            || r.result() != Some("pass")
            || r.lock() != Some(lock)
            || r.toolchain() != Some(toolchain)
            || r.tool() != Some(tool)
        {
            continue;
        }
        let Some(id) = r.id() else { continue };
        let Some(steps) = r.steps() else {
            continue;
        };
        for s in steps {
            let outcome = s.outcome().unwrap_or("");
            if matches!(outcome, "pass" | "cached")
                && s.red() == Some(red.sha.as_str())
                && s.green() == Some(green.sha.as_str())
                && s.tests_hash() == Some(want_tests)
            {
                let from = if outcome == "cached" {
                    s.from().unwrap_or(id)
                } else {
                    id
                };
                found = Some(from.to_string());
            }
        }
    }
    found
}

impl Runner<'_> {
    /// Runs `tests` at `commit`, one cargo run per test file.
    /// `stage` names the runs in the log (`step 1 RED`).
    fn at(
        &self,
        stage: &str,
        commit: &str,
        tests: &[TestId],
        at_red: bool,
        files: &[(String, String)],
    ) -> At {
        // After a build-input hit no further cargo run starts (AC-7).
        if let Some(why) = self.outside.borrow().clone() {
            return Err(why);
        }
        // No checkout runs after the time limit (STP-35 AC-3).
        self.left()?;
        self.wt.checkout(commit)?;
        // STP-37 AC-10: in a test file a history commit changed, the step's own tests come from the
        // newest such commit; the rest of the file stays as at `commit`.
        for (path, from) in files {
            let newer = stapel_core::steps::show(self.root, from, path)
                .ok_or_else(|| format!("{path} is missing at {}", short(from)))?;
            let base = stapel_core::steps::show(self.root, commit, path)
                .ok_or_else(|| format!("{path} is missing at {}", short(commit)))?;
            let names: Vec<String> = tests
                .iter()
                .filter(|t| t.path() == *path)
                .map(|t| t.name.clone())
                .collect();
            let text = self.rules.with_tests_from(&base, &newer, &names);
            std::fs::write(self.wt.path.join(path), text).map_err(|e| format!("{path}: {e}"))?;
        }
        self.run.steps(self, stage, commit, tests, at_red)
    }

    /// The outcome of a step without a history outcome (`history_outcome` comes first).
    fn step(&self, a: &Analysis, cached: bool) -> (String, String) {
        let (Some(red), Some(green)) = (&a.red, &a.green) else {
            return ("unpaired".into(), String::new());
        };
        let tests = &a.to_run;
        let names = |v: Vec<&TestId>| {
            v.iter()
                .take(MAX_NAMED)
                .map(|t| t.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        };
        // A `.only` in a test file at RED or GREEN makes its tests unverified before any run.
        for (commit, when) in [(&red.sha, "RED"), (&green.sha, "GREEN")] {
            let mut files: Vec<String> = tests.iter().map(|t| t.path()).collect();
            files.dedup();
            for path in files {
                if self.rules.file_refused(self.root, commit, &path) {
                    return (
                        "unverified".into(),
                        format!(
                            "{path} holds a .only call at {when} ({}); no command ran for it",
                            short(commit)
                        ),
                    );
                }
            }
        }
        // RED: every test fails; one that passes is no RED.
        // A cached step ran at RED and GREEN in an earlier passing check: only HEAD runs (AC-4).
        let (at_red, at_green) = if cached {
            (Ok(BTreeMap::new()), Ok(BTreeMap::new()))
        } else {
            (
                self.at(&format!("{} RED", a.label), &red.sha, tests, true, &a.red_files),
                self.at(&format!("{} GREEN", a.label), &green.sha, tests, false, &[]),
            )
        };
        // HEAD: tests missing there are removed; the rest run.
        let present: Vec<TestId> = tests
            .iter()
            .filter(|t| {
                show(self.root, self.head, &t.path())
                    .map(|src| self.rules.test_text(&src, &t.name).is_some())
                    .unwrap_or(false)
            })
            .cloned()
            .collect();
        let missing: Vec<&TestId> = tests.iter().filter(|t| !present.contains(t)).collect();
        let at_head = self.at(&format!("{} HEAD", a.label), self.head, &present, false, &[]);

        for (state, when) in [(&at_red, "RED"), (&at_green, "GREEN"), (&at_head, "HEAD")] {
            match state {
                Err(r) => return ("unverified".into(), r.clone()),
                Ok(states) if when != "HEAD" => {
                    let ignored: Vec<&TestId> = states
                        .iter()
                        .filter(|(_, s)| **s == TestState::Ignored)
                        .map(|(t, _)| t)
                        .collect();
                    if !ignored.is_empty() {
                        return (
                            "unverified".into(),
                            format!("ignored at {when}: {}", names(ignored)),
                        );
                    }
                }
                Ok(_) => {}
            }
        }
        let (red_states, green_states, head_states) = (
            at_red.unwrap_or_default(),
            at_green.unwrap_or_default(),
            at_head.unwrap_or_default(),
        );
        let no_red: Vec<&TestId> = red_states
            .iter()
            .filter(|(_, s)| **s == TestState::Passed)
            .map(|(t, _)| t)
            .collect();
        if !no_red.is_empty() {
            return ("no-red".into(), names(no_red));
        }
        let not_green: Vec<&TestId> = green_states
            .iter()
            .filter(|(_, s)| **s != TestState::Passed)
            .map(|(t, _)| t)
            .collect();
        if !not_green.is_empty() {
            return ("not-green".into(), names(not_green));
        }
        let mut removed = missing;
        removed.extend(
            head_states
                .iter()
                .filter(|(_, s)| **s != TestState::Passed)
                .map(|(t, _)| t),
        );
        if !removed.is_empty() {
            return ("removed".into(), names(removed));
        }
        let assert = red_states
            .values()
            .filter(|s| **s == TestState::Failed)
            .count();
        let compile = red_states
            .values()
            .filter(|s| **s == TestState::Compile)
            .count();
        let n = tests.len();
        if cached {
            return ("cached".into(), String::new());
        }
        (
            "pass".into(),
            format!(
                "{n} test{}, RED {assert} assert, {compile} compile",
                if n == 1 { "" } else { "s" }
            ),
        )
    }
}
