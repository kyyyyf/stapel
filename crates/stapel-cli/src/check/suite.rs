//! The suite of `stapel check`: the exclusions, the before run, the ticket suite, the suite, the lost
//! tests and the lines of the suite (STP-86).

use super::{Prepared, Runner, cargo_targets, refuse};
use stapel_core::check_record::CheckRecord;
use stapel_core::libtest::Reading;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

/// What the suite stage gives to the stages after it and to the record.
pub(super) struct Done {
    /// Whether the before run, the suite and the lost tests pass.
    pub(super) ok: bool,
    /// The entries left out of the local suite.
    pub(super) excluded: Vec<String>,
    pub(super) suite: Suite,
    pub(super) ticket_suite_members: Option<usize>,
    pub(super) before: Option<crate::before::Before>,
    pub(super) lost: Option<Vec<String>>,
    pub(super) suite_build: Option<Duration>,
    pub(super) suite_run: Option<Duration>,
    pub(super) slowest: Vec<(String, String)>,
}

/// Runs the before run, the ticket suite and the suite and prints their lines. An `Err` is the exit
/// code of the check: a git error of the before run ends it.
pub(super) fn run(
    p: &Prepared,
    runner: &Runner<'_>,
    old_held: &Option<stapel_core::refactor::OldTests>,
    toolchain_now: &str,
) -> Result<Done, ExitCode> {
    let (root, ticket, steps, at) = (&p.root, &p.ticket, &p.steps, &p.at);
    let (check, bounds) = (&p.check, p.bounds());
    let level_now = &p.level_now;
    let mut ok = true;
    let mut lost_json: Option<Vec<String>> = None;
    // The entries left out of the local suite; at `full` nothing is left out (AC-12).
    let excluded: Vec<String> = if level_now == "full" {
        Vec::new()
    } else {
        check.suite_exclude.clone().unwrap_or_default()
    };
    // The before run of a Refactor ticket comes first (STP-83 AC-13, AC-14).
    let before = if crate::before::wanted(&steps) {
        match crate::before::start(&root, &ticket.key, &at, bounds) {
            Ok(start) => Some(crate::before::run(start.as_deref(), &level_now, |commit| {
                runner.before_suite(commit, &at, &ticket.key, &level_now, &excluded, &toolchain_now)
            })),
            Err(e) => return Err(refuse(e)),
        }
    } else {
        None
    };
    if let Some(before) = &before {
        say!("{}", before.line());
        if let Some(line) = before.warning() {
            say!("{line}");
        }
        if let Some(line) = before.not_compared() {
            say!("{line}");
        }
        ok &= before.passed();
    }
    let mut ticket_suite_members: Option<usize> = None;
    let suite = if level_now == "steps" {
        Suite {
            outcome: "skipped".into(),
            detail: "level steps".into(),
            counts: (0, 0, 0),
            failing: Vec::new(),
            failing_more: 0,
        }
    } else {
        // With `[suites.ticket]`, a check at `head` runs only its members (STP-63 AC-9).
        let mut chosen = None;
        let mut unreadable: Option<String> = None;
        if level_now == "head" {
            match runner.ticket_members(&at, &at, &ticket.key, &excluded) {
                Ok(c) => chosen = c,
                Err(e) => unreadable = Some(e),
            }
        }
        if let Some(c) = &chosen {
            say!("ticket suite: {} tests", c.count);
            say!("ticket suite list: {}", c.list.display());
        }
        ticket_suite_members = chosen.as_ref().map(|c| c.count);
        if let Some(cause) = unreadable {
            // No suite run starts when the ticket suite cannot be read (STP-63 AC-21).
            Suite {
                outcome: "unverified".into(),
                detail: format!("the ticket suite cannot be read: {cause}"),
                counts: (0, 0, 0),
                failing: Vec::new(),
                failing_more: 0,
            }
        } else if chosen.as_ref().is_some_and(|c| c.count == 0) {
            // A ticket suite with no member starts no cargo run (STP-63 AC-10).
            Suite {
                outcome: "unverified".into(),
                detail: "the ticket suite selects no test".into(),
                counts: (0, 0, 0),
                failing: Vec::new(),
                failing_more: 0,
            }
        } else {
            runner.suite(&at, &excluded, chosen.as_ref().map(|c| c.names.as_slice()))
        }
    };
    ok &= suite.outcome == "pass" || suite.outcome == "skipped";
    let (suite_build, suite_run) = *runner.suite_times.borrow();
    if let Some(d) = suite_build {
        say!("suite build: {} s", d.as_secs());
    }
    let run_end = match suite_run {
        Some(d) if suite.outcome == "pass" || suite.outcome == "fail" => {
            let last = match last_pass_suite_run(&ticket.dir, &ticket.key) {
                Some(m) => format!("{m} s"),
                None => "none".to_string(),
            };
            format!("; run {} s, last pass {last}", d.as_secs())
        }
        _ => String::new(),
    };
    say!("suite: {}: {}{run_end}", suite.outcome, suite.detail);
    if !suite.failing.is_empty() {
        let more = if suite.failing_more > 0 {
            format!(" and {} more", suite.failing_more)
        } else {
            String::new()
        };
        say!("failing: {}{more}", suite.failing.join(", "));
    }
    // The Lost tests of a passing before run and the after run (STP-83 AC-15, AC-16).
    if let Some(before) = before.as_ref().filter(|b| b.compares()) {
        let (after, cut) = runner.run_names.borrow().clone();
        if suite.outcome != "pass" || cut {
            say!("lost tests: not compared");
            ok = false;
        } else {
            let explained = match (old_held, before.start_sha()) {
                (Some(old), Some(start)) => old.explained(&root, start, &at),
                _ => Vec::new(),
            };
            let names = crate::before::lost(before.passing(), &after, &explained);
            let (line, fine) = crate::before::lost_line(&names);
            lost_json = Some(names);
            say!("{line}");
            ok &= fine;
        }
    }
    let slowest: Vec<(String, String)> = runner.slowest.borrow().clone();
    if !slowest.is_empty() {
        let parts: Vec<String> = slowest.iter().map(|(t, x)| format!("{t} {x} s")).collect();
        say!("slowest: {}", parts.join(", "));
    }
    Ok(Done {
        ok,
        excluded,
        suite,
        ticket_suite_members,
        before,
        lost: lost_json,
        suite_build,
        suite_run,
        slowest,
    })
}

pub(crate) struct Suite {
    pub(crate) outcome: String,
    pub(crate) detail: String,
    pub(crate) counts: (u64, u64, u64),
    /// The first failing names (at most `MAX_FAILING`) and how many more distinct ones there are.
    pub(crate) failing: Vec<String>,
    pub(crate) failing_more: usize,
}

/// At most this many failing names are printed and recorded.
pub(crate) const MAX_FAILING: usize = 20;

/// The distinct failing names of a cargo run, in output order: `<target> <name>` for each
/// `test <name> ... FAILED` line of each run, `doc <crate> <name>` for a doc test. Each run is a pair
/// (the reading of its standard output, its standard error) made on its own: the k-th block of the
/// reading that starts with `running <n> tests` belongs to the k-th `Running` or `Doc-tests` line of the
/// standard error; a block without such a line gives a bare name.
pub(crate) fn cargo_failing_names(runs: &[(Reading, String)]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for (reading, stderr) in runs {
        failing_of_run(reading, stderr, &mut names);
    }
    names
}

fn failing_of_run(reading: &Reading, stderr: &str, names: &mut Vec<String>) {
    let targets = cargo_targets(stderr);
    let mut block: Option<usize> = None;
    for line in reading.own_lines() {
        if stapel_core::runner::running_count(line).is_some() {
            block = Some(block.map_or(0, |b| b + 1));
        } else if let Some(name) = line
            .strip_prefix("test ")
            .and_then(|r| r.strip_suffix(" ... FAILED"))
        {
            let full = match block.and_then(|b| targets.get(b)) {
                Some(target) if !target.is_empty() => format!("{target} {name}"),
                _ => name.to_string(),
            };
            if !names.contains(&full) {
                names.push(full);
            }
        }
    }
}

/// The five slowest targets of a cargo run (STP-45 AC-8): `(target, time as printed)`, largest
/// first, equal ones in output order. A target time is the `finished in <x>s` of the `test result:`
/// line of a block that ran one or more tests; a block without a target name or with a time that is
/// not a number is left out.
pub(crate) fn cargo_slowest(runs: &[(Reading, String)]) -> Vec<(String, String)> {
    let mut found: Vec<(String, String, f64)> = Vec::new();
    for (reading, stderr) in runs {
        slowest_of_run(reading, stderr, &mut found);
    }
    found.sort_by(|a, b| b.2.total_cmp(&a.2));
    found.truncate(5);
    found.into_iter().map(|(t, x, _)| (t, x)).collect()
}

fn slowest_of_run(reading: &Reading, stderr: &str, found: &mut Vec<(String, String, f64)>) {
    let targets = cargo_targets(stderr);
    let mut block: Option<usize> = None;
    let mut ran = false;
    for line in reading.own_lines() {
        if let Some(n) = stapel_core::runner::running_count(line) {
            block = Some(block.map_or(0, |b| b + 1));
            ran = n > 0;
        } else if line.starts_with("test result: ") && ran {
            let Some((_, tail)) = line.split_once("finished in ") else {
                continue;
            };
            let Some(text) = tail.trim_end().strip_suffix('s') else {
                continue;
            };
            let Ok(secs) = text.parse::<f64>() else {
                continue;
            };
            if !secs.is_finite() || secs < 0.0 {
                continue;
            }
            match block.and_then(|b| targets.get(b)) {
                Some(target) if !target.is_empty() => {
                    found.push((target.clone(), text.to_string(), secs));
                }
                _ => {}
            }
        }
    }
}

/// The reading of the standard output of one cargo run of the suite, made once for each run. Cargo stops
/// at the first failing test file, so the rule of `read_one_file` holds for most runs, but not for all:
/// the doc tests of one crate can print two failing outputs for one `Doc-tests` line (cargo 1.100.1), and
/// a target with `harness = false` prints no line `running`. When the last Closing list of that reading
/// names a test with no Own result line `FAILED`, a failing output was lost, and `read` is used.
/// The marks ` - should panic`, ` - compile fail` and ` - compile` of a result line are no part of the name.
pub(crate) fn reading_of_run(stdout: &str) -> Reading {
    let one = stapel_core::libtest::read_one_file(stdout);
    let own: Vec<&str> = one.own_lines().collect();
    let Some(last) = own.iter().rposition(|l| *l == "failures:") else {
        return one;
    };
    let failed: std::collections::HashSet<&str> = one
        .results()
        .filter(|(_, result)| result.starts_with("FAILED"))
        .map(|(name, _)| {
            let name = name.strip_suffix(" - should panic").unwrap_or(name);
            let name = name.strip_suffix(" - compile fail").unwrap_or(name);
            name.strip_suffix(" - compile").unwrap_or(name)
        })
        .collect();
    let lost = own[last + 1..]
        .iter()
        .take_while(|l| l.starts_with("    "))
        .any(|l| !failed.contains(l.trim_start()));
    if lost { stapel_core::libtest::read(stdout) } else { one }
}

/// The `times.suite_run` of the last passing check record of the ticket that has one (STP-45 AC-7);
/// a malformed line is skipped.
fn last_pass_suite_run(dir: &Path, ticket: &str) -> Option<u64> {
    CheckRecord::loose(dir)
        .into_iter()
        .filter(|r| r.ticket() == Some(ticket) && r.result() == Some("pass"))
        .filter_map(|r| r.suite_run_secs())
        .last()
}

impl Runner<'_> {
    /// The whole suite at HEAD.
    /// The whole suite at HEAD: outcome, detail and the summed counts.
    /// The members of `[suites.ticket]` in the check copy at HEAD, none when the project has no such
    /// table or the suite run reports its own fault (outside input); an error is the cause that the
    /// ticket suite cannot be read (a table bad at the commit, a copy that does not check out).
    fn ticket_members(
        &self,
        commit: &str,
        rules_at: &str,
        key: &str,
        excluded: &[String],
    ) -> Result<Option<crate::suites::Chosen>, String> {
        if !self.run.ticket_suite() || self.outside.borrow().is_some() {
            return Ok(None);
        }
        // The table is read from the project first, so that a project with none checks out nothing.
        if !crate::suites::has_ticket_table(self.root).map_err(|e| e.message)? {
            return Ok(None);
        }
        // The table and the kinds are those of `rules_at`; the tests to choose from are those of
        // `commit` (STP-83 AC-13).
        self.wt.checkout(rules_at)?;
        let Some(rules) = crate::suites::ticket_rules(&self.wt.path).map_err(|e| e.message)? else {
            return Ok(None);
        };
        if rules_at != commit {
            self.wt.checkout(commit)?;
        }
        crate::suites::ticket_members(&self.wt.path, self.root, key, excluded, &rules)
            .map(Some)
            .map_err(|e| e.message)
    }

    /// The before run of a Refactor ticket (STP-83 AC-13): the suite at `commit` with the selection
    /// rules and the exclusions of the after run. Its times and slowest targets are not kept.
    fn before_suite(
        &self,
        commit: &str,
        rules_at: &str,
        key: &str,
        level: &str,
        excluded: &[String],
        toolchain: &str,
    ) -> crate::before::Ran {
        let said = |outcome: &str, detail: String| crate::before::Ran {
            outcome: outcome.into(),
            detail,
            passing: Vec::new(),
            counts: (0, 0, 0),
            cut: false,
            cached: false,
            warning: None,
        };
        *self.run_names.borrow_mut() = (Vec::new(), false);
        let mut chosen = None;
        if level == "head" {
            match self.ticket_members(commit, rules_at, key, excluded) {
                Ok(c) => chosen = c,
                Err(e) => return said("unverified", format!("the ticket suite cannot be read: {e}")),
            }
        }
        if chosen.as_ref().is_some_and(|c| c.count == 0) {
            return said("unverified", "the ticket suite selects no test".into());
        }
        // The kept result of an earlier before run: same Start commit, command, selection,
        // exclusions, toolchain and version of stapel; never at `full`.
        let skip_text = excluded.join("\u{1}");
        let names_text = chosen.as_ref().map(|c| c.names.join("\u{1}")).unwrap_or_default();
        let command_text = self.run.before_command(self);
        let kept_key = [
            "stapel",
            env!("CARGO_PKG_VERSION"),
            toolchain,
            &command_text,
            level,
            &skip_text,
            &names_text,
        ];
        if level != "full"
            && let Some((passing, ignored)) = crate::before::read_kept(self.root, commit, &kept_key)
        {
            return crate::before::Ran {
                outcome: "pass".into(),
                detail: String::new(),
                counts: (passing.len() as u64, 0, ignored),
                passing,
                cut: false,
                cached: true,
                warning: None,
            };
        }
        let suite = self.suite(commit, excluded, chosen.as_ref().map(|c| c.names.as_slice()));
        *self.suite_times.borrow_mut() = (None, None);
        self.slowest.borrow_mut().clear();
        let (passing, cut) = std::mem::take(&mut *self.run_names.borrow_mut());
        let mut warning = None;
        if level != "full" && suite.outcome == "pass" && !cut {
            if let Err(e) = crate::before::write_kept(self.root, commit, &kept_key, &passing, suite.counts.2) {
                warning = Some(format!("warning: the before result is not kept: {e}"));
            }
        }
        crate::before::Ran {
            outcome: suite.outcome,
            detail: suite.detail,
            counts: suite.counts,
            passing,
            cut,
            cached: false,
            warning,
        }
    }

    /// The whole suite at `commit` by the runner of the check; with `chosen`, the libtest names of a
    /// ticket suite, `skip` then only says what was left out.
    fn suite(&self, commit: &str, skip: &[String], chosen: Option<&[String]>) -> Suite {
        self.run.suite(self, commit, skip, chosen)
    }
}
