//! `stapel check --list`, `stapel check --history`, the history report and the lines of the commit
//! hook (STP-14).

use super::{
    base_branch_of, base_of, changed_reason, history_lines, read_head, refuse, runner_at,
    say_step, shallow_refusal, short, step_lines,
};
use crate::repo;
use stapel_core::build_inputs;
use stapel_core::build_inputs::{Bounds, BuildInputs};
use stapel_core::outcomes::{Analysis, analyse_in, history_outcome, named, open_red, passing};
use stapel_core::runners::ProjectRunner;
use stapel_core::steps::{Marker, Step, git_text, step_commits, steps};
use stapel_core::tickets::{Status, resolve};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

/// One step of the history check: its analysis and its history outcome, `None` for `needs-run`.
pub(crate) struct HistoryStep {
    pub analysis: Analysis,
    pub outcome: Option<(String, String)>,
    /// The commit of the build input or configuration change that blocks the step (AC-41): under
    /// junit the step's own blocking change, under cargo the first change of the range.
    pub changed: Option<String>,
}

/// What the history alone says about a ticket at `at` (STP-14): no cargo, no worktree.
pub(crate) struct HistoryReport {
    pub inputs: BuildInputs,
    pub steps: Vec<HistoryStep>,
    /// STP-37 AC-13: the history commits of the range as (full id, reason), oldest first.
    pub history: Vec<(String, String)>,
    /// STP-83 AC-7, AC-8: the Changed old tests of a Refactor ticket; `None` for any other ticket.
    pub old_tests: Option<stapel_core::refactor::OldTests>,
}

pub(crate) fn history_report(
    root: &Path,
    key: &str,
    at: &str,
    steps: &[Step],
    bounds: Bounds,
) -> Result<HistoryReport, String> {
    // One reader for the whole judgment; it closes when this function ends, also on an error.
    let _reader = stapel_core::git_read::GitRead::open(root);
    // The parents, messages and raw changes of the whole range come from one `git log`.
    if let Some(base) = bounds.base {
        stapel_core::git_read::prefetch(root, base, at);
    }
    let rules = stapel_core::runners::for_config(repo::load(root)?.check.as_ref())?;
    let analyses = analyse_in(
        root,
        key,
        at,
        steps,
        bounds.base,
        bounds.base_branch,
        &*rules,
    )?;
    let inputs = rules.build_inputs(root, key, at, steps, bounds)?;
    let walk = rules.walk(root, key, at, bounds)?;
    let steps = analyses
        .into_iter()
        .map(|analysis| {
            let changed = rules.blocking_change(&analysis, &inputs, &walk);
            let blocked = changed.map(changed_reason);
            HistoryStep {
                outcome: history_outcome(&analysis, blocked.as_deref()),
                changed: changed.map(|c| c.sha.clone()),
                analysis,
            }
        })
        .collect();
    let history = build_inputs::history_commits(root, key, at, bounds)?;
    let old_tests = stapel_core::refactor::old_tests_of(root, key, at, bounds)?;
    Ok(HistoryReport {
        inputs,
        steps,
        history,
        old_tests,
    })
}

/// `stapel check --history`: the full check's lines for the history outcomes, `needs-run` for the
/// rest; exit 1 when an outcome fails. Nothing is written.
pub(super) fn print_history(
    root: &Path,
    key: &str,
    head: &str,
    end: Option<&str>,
    steps: &[Step],
    bounds: Bounds,
) -> ExitCode {
    let at = end.unwrap_or(head);
    let report = match history_report(root, key, at, steps, bounds) {
        Ok(r) => r,
        Err(e) => return refuse(e),
    };
    if end.is_some() {
        say!("ticket: {key} at {} (closed)", short(at));
    } else {
        say!("ticket: {key} at {}", short(head));
    }
    if !report.inputs.unchanged.is_empty() {
        say!("build inputs: {}", named(&report.inputs.unchanged));
    }
    let mut ok = true;
    for s in &report.steps {
        match &s.outcome {
            Some((outcome, reason)) => {
                ok &= passing(outcome);
                say_step(&s.analysis, outcome, reason);
            }
            None => say_step(&s.analysis, "needs-run", ""),
        }
    }
    for line in history_lines(&report.history) {
        say!("{line}");
    }
    if let Some(old) = &report.old_tests {
        for line in old.lines() {
            say!("{line}");
        }
        ok &= old.unexplained().is_empty();
    }
    if ok {
        say!("result: no history faults");
        ExitCode::SUCCESS
    } else {
        say!("result: fail");
        ExitCode::from(1)
    }
}

/// States under the git directory while a rebase, merge, cherry-pick or revert is in progress.
const IN_PROGRESS: [&str; 5] = [
    "rebase-merge",
    "rebase-apply",
    "MERGE_HEAD",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
];

/// The commit hook's lines for the repository at `root` (STP-14 AC-11 to AC-14, AC-18, AC-20):
/// the line of each hook fault, one advice line per fault commit in history order, and the
/// pointer to the history check. `None` when no hook fault has `HEAD` as its fault commit, and
/// for every case where the hook stays silent: an operation in progress, no ticket key in the
/// subject of `HEAD`, a ticket that is not open, no step commits, a refusal of the history check,
/// or any error.
pub(crate) fn hook_faults(root: &Path) -> Option<Vec<String>> {
    let head = read_head(root).ok()?;
    let subject = git_text(root, &["log", "-1", "--format=%s", &head]).ok()?;
    // The key: the subject's prefix up to the first space or colon.
    let word = subject
        .split(|c: char| c.is_whitespace() || c == ':')
        .next()
        .filter(|w| !w.is_empty());
    let ticket = word.and_then(|w| resolve(root, Some(w)).ok());
    // A `stapel.toml` that fails to load: its fault in place of every step line, also during an
    // operation, for a `HEAD` that names an open ticket (STP-30 AC-11).
    if let Err(fault) = repo::load(root) {
        let open = ticket.is_some_and(|t| matches!(t.status, Status::Open(_)));
        return open.then(|| vec![format!("stapel: {fault}")]);
    }
    for name in IN_PROGRESS {
        let path = git_text(root, &["rev-parse", "--git-path", name]).ok()?;
        if root.join(path.trim()).exists() {
            return None;
        }
    }
    let ticket = ticket?;
    if !matches!(ticket.status, Status::Open(_)) {
        return None;
    }
    let key = ticket.key.clone();
    shallow_refusal(root).ok()?;
    let base = base_of(root, &ticket, &head).ok()?;
    let commits = step_commits(root, &key, &head, base.as_deref()).ok()?;
    let last = commits.last().map(|c| c.sha.clone())?;
    let steps = steps(commits);
    let base_branch = base_branch_of(&ticket);
    let bounds = Bounds {
        base: base.as_deref(),
        base_branch: base_branch.as_deref(),
        closed: false,
    };
    let report = history_report(root, &key, &head, &steps, bounds).ok()?;

    let mut lines = Vec::new();
    // Fault commits: id, labels, and whether an amend removes every fault of the commit.
    let mut faults: Vec<(String, Vec<String>, bool)> = Vec::new();
    // Whether `HEAD` is a commit of a step with a hook fault (R2-1).
    let mut seen = false;
    for (step, s) in steps.iter().zip(&report.steps) {
        let a = &s.analysis;
        let open = match step.commits.as_slice() {
            [only] if only.marker == Marker::Red && only.sha == last => Some(only.sha.clone()),
            _ => None,
        };
        let (outcome, reason, fault, amend) = if let Some(red) = open {
            match open_red(root, &red, &head, &*runner_at(root).ok()?).ok()? {
                Some((o, r)) => (o, r, Some(red), true),
                None => continue,
            }
        } else {
            match &s.outcome {
                Some((o, r)) if !passing(o) => {
                    let (fault, amend) = match (&a.fixed, &s.changed) {
                        (Some((fixed, _)), _) => (
                            a.fault.clone(),
                            matches!(
                                fixed.as_str(),
                                "no-tests"
                                    | "red-changes-code"
                                    | "tests-changed"
                                    | "mixed"
                                    | "not-refactor"
                            ),
                        ),
                        (None, Some(changed)) => (Some(changed.clone()), true),
                        (None, None) => (a.fault.clone(), false),
                    };
                    (o.clone(), r.clone(), fault, amend)
                }
                _ => continue,
            }
        };
        lines.extend(step_lines(a, &outcome, &reason));
        seen |= step.commits.iter().any(|c| c.sha == head);
        let Some(sha) = fault else { continue };
        match faults.iter_mut().find(|f| f.0 == sha) {
            Some(f) => {
                f.1.push(a.label.clone());
                f.2 &= amend;
            }
            None => faults.push((sha, vec![a.label.clone()], amend)),
        }
    }
    // STP-83 AC-12: a commit of a Refactor ticket that changes old tests and gives no Reason. An amend
    // fixes it at `HEAD`; below `HEAD` it counts while `HEAD` is a commit of the same step.
    if let Some(old) = &report.old_tests {
        for u in old.unexplained() {
            let label = u.label.clone().unwrap_or_else(|| "old tests".to_string());
            let in_step = steps
                .iter()
                .any(|s| s.label == label && s.commits.iter().any(|c| c.sha == head));
            if u.sha != head && !in_step {
                continue;
            }
            lines.push(format!(
                "old tests: fail: {} {}",
                short(&u.sha),
                stapel_core::refactor::OldTests::fail_text(&u)
            ));
            seen = true;
            match faults.iter_mut().find(|f| f.0 == u.sha) {
                Some(f) => f.1.push(label),
                None => faults.push((u.sha.clone(), vec![label], true)),
            }
        }
    }
    // Faults below `HEAD` of steps without a commit at `HEAD` were reported before (AC-20).
    if lines.is_empty() || !(seen || faults.iter().any(|f| f.0 == head)) {
        return None;
    }
    let walk = stapel_core::steps::walk_range(base.as_deref(), &head);
    let order = git_text(root, &["rev-list", "--first-parent", "--reverse", &walk]).ok()?;
    let position: BTreeMap<&str, usize> = order.lines().enumerate().map(|(i, s)| (s, i)).collect();
    faults.sort_by_key(|f| position.get(f.0.as_str()).copied().unwrap_or(usize::MAX));
    for (sha, labels, amend) in faults {
        let labels = labels.join(", ");
        if sha == head && amend {
            lines.push(format!(
                "stapel: {} is HEAD; fix it with git commit --amend ({labels})",
                short(&sha)
            ));
        } else {
            lines.push(format!(
                "stapel: {} is below HEAD or an amend cannot fix it; stop and ask the human \
                 ({labels})",
                short(&sha)
            ));
        }
    }
    lines.push(format!("details: stapel check {key} --history"));
    Some(lines)
}

pub(super) fn print_list(root: &std::path::Path, key: &str, steps: &[Step], runner: &dyn ProjectRunner) -> Result<(), String> {
    say!("ticket: {key}");
    for step in steps {
        say!("{}", step.label);
        let reds: Vec<_> = step.reds().collect();
        let greens: Vec<_> = step.greens().collect();
        for (name, commits) in [("red", &reds), ("green", &greens)] {
            if commits.is_empty() {
                say!("  {name}: —");
            }
            for c in commits {
                say!("  {name}: {} {}", short(&c.sha), c.subject);
            }
        }
        let tests = match reds.first() {
            Some(red) => runner.step_tests(root, &red.sha)?,
            None => Vec::new(),
        };
        say!("  tests: {}", tests.len());
        for t in tests {
            say!("    {t}");
        }
    }
    Ok(())
}
