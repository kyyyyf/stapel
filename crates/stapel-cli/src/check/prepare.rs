//! The preparation of `stapel check`: the refusals in their order, the lock and its wait, the check
//! copy, the program and its version, the cargo slot, the header lines and the Node pin (STP-4,
//! STP-86).

use super::history::{print_history, print_list};
use super::{Runner, changed_reason, refuse, runner_of, short};
use crate::repo;
use stapel_core::build_inputs;
use stapel_core::build_inputs::{Bounds, BuildInputs};
use stapel_core::config::{Check, Config};
use stapel_core::journal::new_id;
use stapel_core::outcomes::{Analysis, analyse_in, named};
use stapel_core::runner::CHECK_LOCK_MARK;
use stapel_core::runners::ProjectRunner;
use stapel_core::steps::{Step, git_text, step_commits, steps};
use stapel_core::tickets::{Status, Ticket, resolve};
use stapel_core::time::now_rfc3339;
use stapel_core::worktree::{
    Lock, LockError, Worktree, dirty_paths, holder_line, holder_pid, resolve_tmpdir, stapel_dir,
};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

// The refusals both modes share (STP-14); each mode calls them in its own order.

/// A legacy or unreadable ticket cannot be checked.
pub(crate) fn status_refusal(ticket: &Ticket) -> Result<(), String> {
    match &ticket.status {
        Status::Open(_) | Status::Closed(_) => Ok(()),
        Status::Legacy(_) => Err(format!(
            "ticket {} has a legacy (STP-1) state.json; it cannot be checked",
            ticket.key
        )),
        Status::Unreadable(r) => Err(r.clone()),
    }
}

/// The full id of `HEAD`.
pub(crate) fn read_head(root: &Path) -> Result<String, String> {
    git_text(root, &["rev-parse", "--verify", "HEAD"]).map(|h| h.trim().to_string())
}

/// A shallow clone hides history the check reads.
pub(crate) fn shallow_refusal(root: &Path) -> Result<(), String> {
    if git_text(root, &["rev-parse", "--is-shallow-repository"])
        .map(|s| s.trim() == "true")
        .unwrap_or(false)
    {
        return Err(
            "this is a shallow clone; the check reads the whole history (git fetch --unshallow)"
                .into(),
        );
    }
    Ok(())
}

/// The `base` of the ticket's `state.json`, which must lie on the first-parent history of `HEAD`.
pub(crate) fn base_of(root: &Path, ticket: &Ticket, head: &str) -> Result<Option<String>, String> {
    let base = match &ticket.status {
        Status::Open(s) | Status::Closed(s) => s.base.clone(),
        _ => None,
    };
    if let Some(base) = &base {
        build_inputs::check_base(root, base, head)?;
    }
    Ok(base)
}

/// The `base_branch` of the ticket's `state.json`.
pub(crate) fn base_branch_of(ticket: &Ticket) -> Option<String> {
    match &ticket.status {
        Status::Open(s) | Status::Closed(s) => s.base_branch.clone(),
        _ => None,
    }
}

/// The steps of the ticket on the first-parent history of `head`.
fn read_steps(root: &Path, key: &str, head: &str, base: Option<&str>) -> Result<Vec<Step>, String> {
    step_commits(root, key, head, base).map(steps)
}

fn no_steps(key: &str) -> String {
    format!(
        "ticket {key} has no step commits (subjects `{key} <label> RED: …` and \
         `{key} <label> GREEN: …` on the first-parent history of HEAD)"
    )
}

/// The end of a closed ticket's range: a closed ticket is checked there, not at HEAD
/// (STP-6 AC-16). `None` for an open ticket.
fn range_end(root: &Path, key: &str, head: &str, bounds: Bounds) -> Result<Option<String>, String> {
    if !bounds.closed {
        return Ok(None);
    }
    match build_inputs::range(root, key, head, bounds)?.last() {
        Some(e) => Ok(Some(e.clone())),
        None => Err(format!(
            "ticket {key} is closed and has no commit whose subject starts with `{key} ` or `{key}:`"
        )),
    }
}

/// How a try for the check lock ended.
enum Turn {
    /// The lock was free at the first try.
    Now(Lock),
    /// The lock was taken after a wait: everything is judged again with it held.
    Later(Lock),
    /// The check ends with this code.
    Refused(ExitCode),
}

/// Reads the holder text again for up to a second while it is empty.
const EMPTY_HOLDER_SECS: u64 = 1;

/// The canonical path of `path`, or the path as it is when it cannot be resolved.
fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Takes the check lock. A held lock is waited for with no time limit, with one line on standard
/// error for each holder (AC-17), unless the check runs inside a run of the check that holds it:
/// that is refused (AC-19). The holder file is read only; this process writes its own line after the
/// lock is its own.
fn take_lock(dir: &Path, key: &str) -> Turn {
    let mut printed: Option<String> = None;
    let mut empty_since: Option<std::time::Instant> = None;
    let mut waited = false;
    loop {
        let line = format!(
            "{key}, pid {}, since {}",
            std::process::id(),
            now_rfc3339()
        );
        match Lock::take(dir, &line) {
            Ok((lock, previous)) => {
                if let Some(text) = previous {
                    warn!(
                        "notice: took over the check lock of process {}, which is not running",
                        holder_pid(&text)
                    );
                }
                return if waited { Turn::Later(lock) } else { Turn::Now(lock) };
            }
            Err(LockError::Io(e)) => return Turn::Refused(refuse(e)),
            Err(LockError::Held(text)) => {
                let mark = std::env::var_os(CHECK_LOCK_MARK).filter(|v| !v.is_empty());
                if mark.is_some_and(|m| canonical(Path::new(&m)) == canonical(&dir.join("check.lock")))
                {
                    let pid = holder_pid(&text);
                    return Turn::Refused(refuse(format!(
                        "another stapel check runs in this repository (pid {})",
                        if pid.is_empty() { "unknown" } else { &pid }
                    )));
                }
                waited = true;
                let name = if text.trim().is_empty() {
                    let since = *empty_since.get_or_insert_with(std::time::Instant::now);
                    if since.elapsed() < Duration::from_secs(EMPTY_HOLDER_SECS) {
                        std::thread::sleep(Duration::from_millis(20));
                        continue;
                    }
                    "an unknown holder".to_string()
                } else {
                    empty_since = None;
                    let one = holder_line(&text);
                    if one.chars().all(|c| c.is_ascii_digit()) {
                        format!("pid {one}")
                    } else {
                        one
                    }
                };
                if printed.as_deref() != Some(name.as_str()) {
                    warn!("waiting for stapel check: {name}");
                    printed = Some(name);
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

/// What the preparation gives to the stages. The fields that free something stand in the order of
/// their release: a struct frees its fields in the order of their declaration, and the locals of the
/// check freed in the reverse order of their making, the cargo slot first, then the check copy, the
/// lock of the check last (STP-86 F-7). Whatever borrows from the copy ends before it, because a
/// `Runner` is made from a `&Prepared` and dropped before the `Prepared`.
pub(super) struct Prepared {
    /// The cargo slot; `None` when an outer holder has it.
    pub(super) _slot: Option<crate::cargo::CargoLock>,
    /// The check copy of the commit that is checked.
    pub(super) copy: Worktree,
    pub(super) root: PathBuf,
    pub(super) config: Config,
    /// The `[check]` of `config`.
    pub(super) check: Check,
    pub(super) ticket: Ticket,
    pub(super) steps: Vec<Step>,
    pub(super) head: String,
    /// The commit that is checked: the end of the range of a closed ticket, else `head`.
    pub(super) at: String,
    pub(super) end: Option<String>,
    pub(super) base: Option<String>,
    pub(super) base_branch: Option<String>,
    pub(super) closed: bool,
    pub(super) refactor_kind: bool,
    pub(super) dir: PathBuf,
    pub(super) rules: Box<dyn ProjectRunner>,
    pub(super) run: Box<dyn crate::check_run::CheckRun>,
    pub(super) inputs: BuildInputs,
    pub(super) analyses: Vec<Analysis>,
    pub(super) walk: Vec<String>,
    pub(super) cargo: PathBuf,
    pub(super) target: PathBuf,
    pub(super) timeout: Duration,
    pub(super) deadline: std::time::Instant,
    pub(super) check_started: std::time::Instant,
    pub(super) check_id: String,
    /// Why no cargo runs, when a build input lies above the copy.
    pub(super) blocked: Option<String>,
    pub(super) copy_secs: u64,
    pub(super) clean_secs: u64,
    pub(super) slot_wait: u64,
    pub(super) level_now: String,
    /// The lock of the check, freed last.
    pub(super) _lock: Lock,
}

impl Prepared {
    /// The bounds of the range of the ticket.
    pub(super) fn bounds(&self) -> Bounds<'_> {
        Bounds {
            base: self.base.as_deref(),
            base_branch: self.base_branch.as_deref(),
            closed: self.closed,
        }
    }
}

/// One judgement of the check up to the steps. `turn` is the lock taken after a wait; `waited` gets
/// the lock when the first judgement had to wait for it. An `Err` is the exit code of the check.
pub(super) fn prepare(
    key: Option<&str>,
    list: bool,
    history: bool,
    level: Option<&str>,
    turn: Option<Lock>,
    waited: &mut Option<Lock>,
) -> Result<Prepared, ExitCode> {
    let second = turn.is_some();
    if let Some(level) = level {
        if list || history {
            return Err(refuse("--level does not go with --list or --history"));
        }
        if !matches!(level, "steps" | "head" | "full") {
            return Err(refuse(format!("--level must be steps, head or full: {level}")));
        }
    }
    // A bad target comes before every other fault of `stapel.toml` (AC-2), as in `stapel pyramid`.
    if let Some(top) = std::env::current_dir()
        .ok()
        .and_then(|cwd| stapel_core::guard::stapel_root(&cwd))
    {
        if let Err(e) = crate::pyramid::refuse_bad_target(&top) {
            return Err(refuse(e.message));
        }
        // A bad suite table is refused at every level, before any cargo run (STP-63 AC-12).
        if !list && !history {
            if let Err(e) = crate::suites::refuse_bad(&top) {
                return Err(refuse(e.message));
            }
        }
    }
    let (root, config) = match repo::open() {
        Ok(v) => v,
        Err(e) => return Err(refuse(e)),
    };
    // A run that starts a Command that is not Trusted is refused before any run and any wait (STP-80 AC-16).
    if !list && !history {
        let keys = ["check.cargo", "check.command", "check.project", "guards.check."];
        if crate::pyramid::waits_for_trust(&root, &keys) {
            return Err(refuse(crate::pyramid::NOT_TRUSTED));
        }
    }
    if let Err(e) = stapel_core::tickets::match_branch(&root, key) {
        return Err(refuse(e));
    }
    let ticket = match resolve(&root, key) {
        Ok(t) => t,
        Err(e) => return Err(refuse(e)),
    };
    if let Err(e) = status_refusal(&ticket) {
        return Err(refuse(e));
    }
    // A kind line that is not allowed is refused at every level (STP-83 AC-2).
    let mut refactor_kind = false;
    if let Ok(text) = stapel_core::ticket::read(&ticket.dir.join("ticket.md")) {
        let sections = stapel_core::ticket::parse(&text);
        if let Some(fact) = stapel_core::refactor::broken_fact(&config, &sections) {
            return Err(refuse(fact));
        }
        // The kind of the ticket goes into the record as `ticket_kind` (AC-20).
        if let Some(def) = config.section("description") {
            if let stapel_core::ticket::Lookup::Found(description) =
                stapel_core::ticket::find(&sections, &def.title)
            {
                refactor_kind = stapel_core::refactor::kind_of(description)
                    == stapel_core::refactor::KindLine::Refactor;
            }
        }
    }
    let head = match read_head(&root) {
        Ok(h) => h,
        Err(e) => return Err(refuse(e)),
    };
    if let Err(e) = shallow_refusal(&root) {
        return Err(refuse(e));
    }
    let base = match base_of(&root, &ticket, &head) {
        Ok(b) => b,
        Err(e) => return Err(refuse(e)),
    };
    let steps = match read_steps(&root, &ticket.key, &head, base.as_deref()) {
        Ok(s) => s,
        Err(e) => return Err(refuse(e)),
    };
    if list {
        if steps.is_empty() {
            return Err(refuse(no_steps(&ticket.key)));
        }
        return Err(
            match print_list(&root, &ticket.key, &steps, &*runner_of(config.check.as_ref())) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => refuse(e),
            },
        );
    }
    let base_branch = base_branch_of(&ticket);
    let bounds = Bounds {
        base: base.as_deref(),
        base_branch: base_branch.as_deref(),
        closed: matches!(ticket.status, Status::Closed(_)),
    };
    let end = match range_end(&root, &ticket.key, &head, bounds) {
        Ok(e) => e,
        Err(e) => return Err(refuse(e)),
    };
    // The history check needs no `[check]`, no clean tree and no lock (STP-14 AC-5).
    if history {
        if steps.is_empty() {
            return Err(refuse(no_steps(&ticket.key)));
        }
        return Err(print_history(&root, &ticket.key, &head, end.as_deref(), &steps, bounds));
    }
    // The spec tree at the checked commit (HEAD, or the last commit of a closed ticket), read with the
    // `[spec]` of that commit, comes before the dirty-tree refusal and every test run (STP-69 AC-18).
    let checked = end.as_deref().unwrap_or(&head);
    let spec_dir = match crate::spec_check::dir_at(&root, checked) {
        Ok(d) => d,
        Err(e) => return Err(refuse(e)),
    };
    if let Some(dir) = spec_dir {
        // The key of the ticket is always passed: its `state.json` at the checked commit decides whether
        // it is open there and its criteria are read (STP-71 AC-11), whatever its state in the working tree.
        let open_key = ticket.key.as_str();
        match crate::spec_check::findings_at(&root, &dir, checked, base.as_deref(), open_key) {
            Ok((lines, clean)) => {
                // After a wait the lines of the first judgement are printed already.
                if !second || !clean {
                    for line in &lines {
                        say!("{line}");
                    }
                }
                if !clean {
                    return Err(ExitCode::from(1));
                }
            }
            Err(e) => return Err(refuse(e)),
        }
    }
    if let Err(f) = crate::findings::guard_block(&ticket.dir) {
        return Err(refuse(f.message));
    }
    let Some(check) = config.check.clone() else {
        return Err(refuse(
            "check is not configured: add `[check]` with `runner = \"cargo\"` to .stapel/stapel.toml",
        ));
    };
    match dirty_paths(&root) {
        Ok(d) if !d.is_empty() => {
            let first: Vec<&str> = d.iter().take(5).map(String::as_str).collect();
            return Err(refuse(format!(
                "the working tree has uncommitted changes outside the machine files: {}; commit them first",
                first.join(", ")
            )));
        }
        Ok(_) => {}
        Err(e) => return Err(refuse(e)),
    }
    if steps.is_empty() {
        return Err(refuse(no_steps(&ticket.key)));
    }
    let dir = match stapel_dir(&root) {
        Ok(d) => d,
        Err(e) => return Err(refuse(e)),
    };
    let _lock = match turn {
        Some(lock) => lock,
        None => match take_lock(&dir, &ticket.key) {
            Turn::Now(lock) => lock,
            Turn::Later(lock) => {
                *waited = Some(lock);
                return Err(ExitCode::SUCCESS);
            }
            Turn::Refused(code) => return Err(code),
        },
    };
    // The mark of the held lock reaches every process of this check, the cargo runs and `stapel cargo`
    // among them; a check started inside is refused (AC-19).
    // SAFETY: the check is still single-threaded here; no cargo run or reader thread has started.
    unsafe {
        std::env::set_var(CHECK_LOCK_MARK, canonical(&dir.join("check.lock")));
    }
    let at = end.clone().unwrap_or_else(|| head.clone());
    let rules = runner_of(Some(&check));
    let analyses = match analyse_in(
        &root,
        &ticket.key,
        &at,
        &steps,
        bounds.base,
        bounds.base_branch,
        &*rules,
    ) {
        Ok(a) => a,
        Err(e) => return Err(refuse(e)),
    };
    let inputs = match rules.build_inputs(&root, &ticket.key, &at, &steps, bounds) {
        Ok(i) => i,
        Err(e) => return Err(refuse(e)),
    };
    // Under junit a change blocks the steps whose GREEN is at or after it (AC-24).
    let walk = match rules.walk(&root, &ticket.key, &at, bounds) {
        Ok(w) => w,
        Err(e) => return Err(refuse(e)),
    };
    let tmp = match resolve_tmpdir(&root) {
        Ok(t) => t,
        Err(e) => return Err(refuse(e)),
    };
    let copy_started = std::time::Instant::now();
    let wt = match Worktree::create(&root, &dir, &at, &tmp) {
        Ok(w) => w,
        Err(e) => return Err(refuse(e)),
    };
    let copy_secs = copy_started.elapsed().as_secs();
    let run = crate::check_run::for_check(&*rules, check.command.as_ref(), check.report.as_ref());
    // Under junit no cargo is found or checked; the lock is taken as under cargo (AC-40).
    let cargo = match run.find_program(check.cargo.as_deref(), &root) {
        Ok(c) => c,
        Err(e) => return Err(refuse(e)),
    };
    let clean_started = std::time::Instant::now();
    if let Err(e) = run.clean(&dir.join("check-target")) {
        return Err(refuse(e));
    }
    let clean_secs = clean_started.elapsed().as_secs();
    // One cargo run at a time on the machine; the lock lives until the check ends (STP-27 AC-11).
    let slot_started = std::time::Instant::now();
    let _cargo_lock = match crate::cargo::take("stapel check") {
        Ok(l) => l,
        Err(e) => return Err(refuse(e)),
    };
    let slot_wait = slot_started.elapsed().as_secs();
    // The start of the check for the progress lines (STP-45 AC-9).
    let check_started = std::time::Instant::now();
    if _cargo_lock.is_some() {
        // SAFETY: the check is still single-threaded here; no cargo run or reader thread has started.
        unsafe { std::env::set_var(crate::cargo::HELD_MARK, std::process::id().to_string()) };
    }
    // The id of the record is made at the start; the log is named after it (STP-45 AC-1).
    let check_id = new_id("c");
    let target = dir.join("check-target");
    let timeout = Duration::from_secs(check.timeout_secs);
    // The limit bounds the whole check (STP-35 AC-3), not each program run.
    let deadline = std::time::Instant::now() + timeout;
    let blocked = match run.start(
        &wt,
        &cargo,
        &target,
        timeout,
        inputs.changed.as_ref().map(changed_reason),
    ) {
        Ok(b) => b,
        Err(e) => return Err(refuse(e)),
    };
    let closed = bounds.closed;
    let level_now = level
        .or(check.level.as_deref())
        .unwrap_or("head")
        .to_string();
    let p = Prepared {
        _slot: _cargo_lock,
        copy: wt,
        root,
        config,
        check,
        ticket,
        steps,
        head,
        at,
        end,
        base,
        base_branch,
        closed,
        refactor_kind,
        dir,
        rules,
        run,
        inputs,
        analyses,
        walk,
        cargo,
        target,
        timeout,
        deadline,
        check_started,
        check_id,
        blocked,
        copy_secs,
        clean_secs,
        slot_wait,
        level_now,
        _lock,
    };
    // A refusal below frees the temporary runner first, then the fields of `p` in their order.
    let runner = Runner::of(&p);
    runner.run.header(p.copy_secs, p.clean_secs, p.slot_wait);
    if p.end.is_some() {
        say!("ticket: {} at {} (closed)", p.ticket.key, short(&p.at));
    } else {
        say!("ticket: {} at {}", p.ticket.key, short(&p.head));
    }
    runner.run.tool_line();
    // The level follows the `cargo:` line (AC-11).
    say!("level: {}", p.level_now);
    if let Err(e) = runner.run.pin(&runner) {
        return Err(refuse(e));
    }
    if !p.inputs.unchanged.is_empty() {
        say!("build inputs: {}", named(&p.inputs.unchanged));
    }
    drop(runner);
    Ok(p)
}
