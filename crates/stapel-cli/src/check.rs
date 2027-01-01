//! `stapel check [KEY] [--list | --history]`: the RED to GREEN check of a ticket's steps (STP-4);
//! `--history` prints the outcomes that history alone gives, without cargo (STP-14).

use crate::repo;
use stapel_core::build_inputs::{Bounds, Change};
use stapel_core::config::Check;
use stapel_core::outcomes::Analysis;
use stapel_core::runner::{
    TestState,
};
use stapel_core::runners::ProjectRunner;
use stapel_core::steps::{
    TestId, git_text, package_name,
};
use stapel_core::worktree::{
    Lock, Worktree, build_input_outside,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

mod guards;
mod history;
mod log;
mod prepare;
mod record;
mod steps;
mod suite;

pub(crate) use guards::guard_reach;
pub(crate) use history::{history_report, hook_faults};
pub(crate) use log::CheckLog;
pub(crate) use prepare::{base_branch_of, base_of, read_head, shallow_refusal, status_refusal};
use prepare::Prepared;
pub(crate) use suite::{
    MAX_FAILING, Suite, cargo_failing_names, cargo_slowest, reading_of_run,
};

/// The runner of a loaded `[check]`; the rules of the default runner when there is none.
pub(crate) fn runner_of(check: Option<&Check>) -> Box<dyn ProjectRunner> {
    stapel_core::runners::for_config(check)
        .unwrap_or_else(|_| stapel_core::runners::for_name(stapel_core::runners::cargo::NAME))
}

/// The runner of the repository's `[check]`; a `stapel.toml` that fails to load is its fault, never a
/// check of the default runner.
pub(crate) fn runner_at(root: &Path) -> Result<Box<dyn ProjectRunner>, String> {
    let config = repo::load(root)?;
    Ok(runner_of(config.check.as_ref()))
}

/// A refusal: nothing was run, exit 2.
fn refuse(message: impl std::fmt::Display) -> ExitCode {
    warn!("stapel: {message}");
    ExitCode::from(2)
}

fn sha256_hex(parts: &[&str]) -> String {
    use sha2::Digest;
    let mut digest = sha2::Sha256::new();
    for part in parts {
        digest.update(part.as_bytes());
    }
    digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The lock hash at `commit`: SHA-256 of `Cargo.lock` under cargo, of every `package-lock.json`,
/// `yarn.lock` and `pnpm-lock.yaml` under junit; the word `none` when there is none.
fn lock_hash(root: &Path, commit: &str, rules: &dyn ProjectRunner) -> String {
    let paths = rules.lock_files(root, commit);
    let mut parts: Vec<String> = Vec::new();
    for path in &paths {
        if let Ok(text) = git_text(root, &["show", &format!("{commit}:{path}")]) {
            parts.push(format!("{path}\n{text}\n"));
        }
    }
    if parts.is_empty() {
        return "none".to_string();
    }
    let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
    sha256_hex(&refs)
}

/// The hash of the Plan section of the ticket, or `none` when it has no single Plan section.
fn plan_hash(dir: &Path) -> String {
    let text = std::fs::read_to_string(dir.join("ticket.md")).unwrap_or_default();
    let sections = stapel_core::ticket::parse(&text);
    match stapel_core::ticket::find(&sections, "Plan") {
        stapel_core::ticket::Lookup::Found(body) => stapel_core::hash::section_hash(body),
        _ => "none".to_string(),
    }
}

/// Check that every step's tests failed at its RED commit and pass at its GREEN commit and HEAD.
#[derive(clap::Args)]
pub struct Args {
    /// The ticket key; without it, the only open ticket.
    key: Option<String>,
    /// Print the steps, their commits and their tests without running anything.
    #[arg(long)]
    list: bool,
    /// Print the outcomes history alone gives, without cargo; other steps read `needs-run`.
    #[arg(long, conflicts_with = "list")]
    history: bool,
    /// How much to run: steps, head or full; the flag wins over `[check] level`.
    #[arg(long)]
    level: Option<String>,
}

/// Runs `stapel check`.
pub fn command(args: Args) -> ExitCode {
    let Args { key, list, history, level } = args;
    // SAFETY: `main` has started no thread yet, and no git call has run.
    unsafe { stapel_core::git::drop_repository_variables() };
    run(key.as_deref(), list, history, level.as_deref())
}

pub fn run(key: Option<&str>, list: bool, history: bool, level: Option<&str>) -> ExitCode {
    let mut waited = None;
    let code = run_turn(key, list, history, level, None, &mut waited);
    // A check that waited for the lock judges everything again, with the lock held (AC-17).
    match waited {
        Some(lock) => run_turn(key, list, history, level, Some(lock), &mut None),
        None => code,
    }
}

/// One judgement of the check. `turn` is the lock taken after a wait; `waited` gets the lock when the
/// first judgement had to wait for it, and the call then returns at once.
fn run_turn(
    key: Option<&str>,
    list: bool,
    history: bool,
    level: Option<&str>,
    turn: Option<Lock>,
    waited: &mut Option<Lock>,
) -> ExitCode {
    let p = match prepare::prepare(key, list, history, level, turn, waited) {
        Ok(p) => p,
        Err(code) => return code,
    };
    let (root, ticket, head, at, end) = (&p.root, &p.ticket, &p.head, &p.at, &p.end);
    let level_now = &p.level_now;
    let (refactor_kind, copy_secs, slot_wait, check_id) = (p.refactor_kind, p.copy_secs, p.slot_wait, &p.check_id);
    let runner = Runner::of(&p);
    let lock_now = lock_hash(&root, &at, runner.rules);
    let toolchain_now = runner.run.toolchain();
    let tool_now = format!("stapel {}", env!("CARGO_PKG_VERSION"));
    let judged = match steps::judge(&p, &runner, &lock_now, &toolchain_now, &tool_now) {
        Ok(j) => j,
        Err(code) => return code,
    };
    let mut ok = judged.ok;
    let steps_json = judged.steps;
    let history = judged.history;
    let (old_held, old_tests_json) = (judged.old_held, judged.old_tests);
    let done = match suite::run(&p, &runner, &old_held, &toolchain_now) {
        Ok(d) => d,
        Err(code) => return code,
    };
    ok &= done.ok;
    let (excluded, suite, ticket_suite_members) = (done.excluded, done.suite, done.ticket_suite_members);
    let (before, lost_json) = (done.before, done.lost);
    let (suite_build, suite_run, slowest) = (done.suite_build, done.suite_run, done.slowest);
    let guarded = guards::run(&p, &runner);
    ok &= guarded.ok;
    let (project_json, guards_json) = (guarded.project, guarded.guards);
    let (pyramid_json, target_outcome) = (guarded.pyramid, guarded.target);
    say!("result: {}", if ok { "pass" } else { "fail" });
    let written = record::write(record::Parts {
        id: &check_id,
        ticket: &ticket.key,
        ticket_dir: &ticket.dir,
        head: &head,
        tool: &tool_now,
        run: runner.run,
        facts: crate::check_run::RecordFacts {
            toolchain: &toolchain_now,
            copy_secs,
            slot_wait,
            suite_build,
            suite_run,
            slowest: &slowest,
        },
        log: runner.log.made(),
        level: &level_now,
        lock: &lock_now,
        excluded: &excluded,
        ok,
        steps: steps_json,
        suite: &suite,
        ticket_suite_members,
        project: project_json,
        guards: guards_json,
        pyramid: pyramid_json,
        refactor_kind,
        before: before.as_ref().map(|b| b.record()),
        lost: lost_json.as_deref(),
        old_tests: old_tests_json,
        target: target_outcome,
        history: &history,
        end: end.as_deref(),
    });
    if !written {
        return ExitCode::from(1);
    }
    if let Ok(now) = git_text(&root, &["rev-parse", "--verify", "HEAD"])
        && now.trim() != head
    {
        warn!(
            "notice: HEAD moved to {} while the check ran; this check is of {}",
            short(now.trim()),
            short(&at)
        );
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// The targets of a cargo run in output order, from the `Running` and `Doc-tests` lines of
/// `stderr`; a `Running` line without a name gives an empty string.
fn cargo_targets(stderr: &str) -> Vec<String> {
    stderr
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim_start();
            if let Some(rest) = trimmed.strip_prefix("Running ") {
                let path = match rest.find(" (") {
                    Some(at) if rest.ends_with(')') => &rest[at + 2..rest.len() - 1],
                    _ => rest,
                };
                let file = path.trim().rsplit('/').next().unwrap_or("");
                let name = match file.rsplit_once('-') {
                    Some((head, hash))
                        if !head.is_empty()
                            && !hash.is_empty()
                            && hash.bytes().all(|b| b.is_ascii_hexdigit()) =>
                    {
                        head
                    }
                    _ => file,
                };
                Some(name.to_string())
            } else {
                trimmed
                    .strip_prefix("Doc-tests ")
                    .map(|rest| format!("doc {}", rest.trim()))
            }
        })
        .collect()
}

/// A project command or a history reason is cut to this many characters in a record, and in the
/// history lines.
const MAX_COMMAND: usize = 200;
/// The text with each control character (a newline included) as a space (STP-37 AC-2).
fn printable(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// The first `max` characters of `text`.
fn cut_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// The history lines of a report (STP-37 AC-13): `history: <short id> <reason>`, control
/// characters of the reason each replaced by a space, the reason cut to `MAX_COMMAND` characters.
fn history_lines(history: &[(String, String)]) -> Vec<String> {
    history
        .iter()
        .map(|(sha, reason)| {
            let shown: String = cut_chars(reason, MAX_COMMAND)
                .chars()
                .map(|c| if c.is_control() { ' ' } else { c })
                .collect();
            format!("history: {} {shown}", short(sha))
        })
        .collect()
}

pub(crate) struct Runner<'a> {
    pub(crate) root: &'a Path,
    pub(crate) wt: &'a Worktree,
    pub(crate) cargo: &'a Path,
    pub(crate) target: PathBuf,
    timeout: Duration,
    /// The end of the time limit of the whole check.
    deadline: std::time::Instant,
    pub(crate) head: &'a str,
    /// The ticket key and the bounds of its range, which `{files}` reads.
    key: &'a str,
    bounds: Bounds<'a>,
    /// Set when a build input lies above the worktree: no cargo runs, and every step and the suite
    /// read `unverified: build-input-outside: <path>`.
    pub(crate) outside: std::cell::RefCell<Option<String>>,
    /// The rules of the runner of `[check]`.
    pub(crate) rules: &'a dyn ProjectRunner,
    /// The runs of the runner of `[check]`.
    run: &'a dyn crate::check_run::CheckRun,
    /// Set when the check copy was cleaned and set to HEAD for the project commands.
    prepared: std::cell::Cell<bool>,
    /// `[check] jobs` and `test_threads` (STP-45 AC-11).
    pub(crate) jobs: Option<i64>,
    pub(crate) test_threads: Option<i64>,
    /// The log of the cargo runs (STP-45 AC-1).
    pub(crate) log: CheckLog,
    /// The start of the check, the seconds between progress lines and the instant of the last one
    /// (STP-45 AC-9).
    check_started: std::time::Instant,
    progress_every: Duration,
    last_progress: std::cell::Cell<std::time::Instant>,
    /// The time of the cargo runs of the step that runs now, by commit kind `RED`, `GREEN`, `HEAD`
    /// (STP-45 AC-5).
    pub(crate) times: std::cell::RefCell<BTreeMap<&'static str, Duration>>,
    /// The time of the suite build and of the suite run (STP-45 AC-6); `None` for a run that did not
    /// run.
    pub(crate) suite_times: std::cell::RefCell<(Option<Duration>, Option<Duration>)>,
    /// The slowest targets of the suite run, `(target, time as printed)` (STP-45 AC-8).
    pub(crate) slowest: std::cell::RefCell<Vec<(String, String)>>,
    /// The Run names of the passing results of the last suite run, and whether its output was cut
    /// (STP-83 AC-15).
    pub(crate) run_names: std::cell::RefCell<(Vec<String>, bool)>,
}

impl<'a> Runner<'a> {
    /// The state that the runs share, made from what the preparation gives. `prepare` makes one `Runner`
    /// for the header lines and the pin of the runner, drops it, and the stages make a second one. The
    /// first one must stay free of side effects: `run.header`, `run.tool_line` and `run.pin` may print
    /// and read, and must not set `outside`, `prepared`, the log or any other state of a `Runner`, or the
    /// second `Runner` loses it without a word.
    fn of(p: &'a Prepared) -> Runner<'a> {
        Runner {
            root: &p.root,
            wt: &p.copy,
            cargo: &p.cargo,
            target: p.target.clone(),
            timeout: p.timeout,
            deadline: p.deadline,
            head: &p.at,
            key: &p.ticket.key,
            bounds: p.bounds(),
            outside: std::cell::RefCell::new(p.blocked.clone()),
            rules: &*p.rules,
            run: &*p.run,
            prepared: std::cell::Cell::new(false),
            jobs: p.check.jobs,
            test_threads: p.check.test_threads,
            log: CheckLog::new(&p.dir, &p.ticket.key, &p.check_id),
            check_started: p.check_started,
            progress_every: Duration::from_secs(
                p.check
                    .progress_secs
                    .and_then(|n| u64::try_from(n).ok())
                    .unwrap_or(300),
            ),
            last_progress: std::cell::Cell::new(p.check_started),
            times: std::cell::RefCell::new(BTreeMap::new()),
            suite_times: std::cell::RefCell::new((None, None)),
            slowest: std::cell::RefCell::new(Vec::new()),
            run_names: std::cell::RefCell::new((Vec::new(), false)),
        }
    }
}

/// The state of each test at one commit, or why the run does not count.
pub(crate) type At = Result<BTreeMap<TestId, TestState>, String>;

impl Runner<'_> {
    /// What is left of the time limit of the check, or the reason of `unverified` when it ran out.
    pub(crate) fn left(&self) -> Result<Duration, String> {
        let left = self
            .deadline
            .saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            Err(self.limit_reason())
        } else {
            Ok(left)
        }
    }

    pub(crate) fn limit_reason(&self) -> String {
        format!(
            "the time limit of {} s for the check ran out",
            self.timeout.as_secs()
        )
    }

    /// The search above the worktree, repeated after a cargo run (AC-7): a hit is kept, and every
    /// later run is refused.
    pub(crate) fn found_outside(&self) -> Option<String> {
        let path = build_input_outside(&self.wt.path)?;
        let why = format!("build-input-outside: {}", path.display());
        *self.outside.borrow_mut() = Some(why.clone());
        Some(why)
    }

    pub(crate) fn package(&self, commit: &str, dir: &str) -> Result<String, String> {
        package_name(self.root, commit, dir)
    }
}

pub(crate) fn short(sha: &str) -> &str {
    &sha[..sha.len().min(7)]
}

/// The reason of `unverified` when a commit of the ticket changed a build input.
pub(crate) fn changed_reason(c: &Change) -> String {
    format!("build-input-changed: {} at {}", c.path, short(&c.sha))
}

/// A step's outcome line and its notes, as both modes and the commit hook print them.
fn step_lines(a: &Analysis, outcome: &str, reason: &str) -> Vec<String> {
    let mut lines = vec![if outcome == "cached" {
        format!("{}: cached from {reason}", a.label)
    } else if reason.is_empty() {
        format!("{}: {outcome}", a.label)
    } else {
        format!("{}: {outcome}: {reason}", a.label)
    }];
    for n in &a.notes {
        lines.push(format!("  {} {}: {}", n.kind, n.by, n.what));
    }
    lines
}

fn say_step(a: &Analysis, outcome: &str, reason: &str) {
    for line in step_lines(a, outcome, reason) {
        say!("{line}");
    }
}

