//! `stapel next [KEY]`: the next action of a ticket, from the facts on disk (STP-20). It changes only the stops of the trial merge (STP-27).

use crate::check::{base_of, history_report, read_head, runner_at, shallow_refusal};
use crate::fail::Fail;
use crate::repo;
use stapel_core::brief::assemble;
use stapel_core::build_inputs::Bounds;
use stapel_core::checkstate::{self, CheckLine};
use stapel_core::config::{Config, History as Mode};
use stapel_core::confirm::prepare_waiting;
use stapel_core::page::page_text;
use stapel_core::journal::{self, Entry};
use stapel_core::next::{Action, Facts, Fault, History, Target, decide};
use stapel_core::outcomes::{open_red, passing};
use stapel_core::review::{finding_round, pack_round, patch_findings, patch_round};
use stapel_core::steps::{Marker, git_text, step_commits, steps, walk_range};
use stapel_core::ticket::{parse, read};
use stapel_core::tickets::{Status, Ticket, list, resolve};
use stapel_core::triage::blocking_findings;
use stapel_core::worktree::dirty_paths;
use std::path::Path;

/// The `--json` line: the keys of AC-2 in order, `facts` without the `blocked: ` prefix.
fn json_line(ticket: Option<&str>, action: &Action, facts: &[String]) -> String {
    let (mut command, mut path) = (None, None);
    match &action.target {
        Some(Target::Command(c)) => command = Some(c.clone()),
        Some(Target::Path(p)) => path = Some(p.clone()),
        None => {}
    }
    let facts: Vec<&str> = facts
        .iter()
        .map(|f| f.strip_prefix("blocked: ").unwrap_or(f))
        .collect();
    serde_json::json!({
        "v": 1,
        "ticket": ticket,
        "action": action.name,
        "subject": action.subject,
        "command": command,
        "path": path,
        "facts": facts,
    })
    .to_string()
}

/// Whether `page.md` holds the bytes `stapel page` would write now. A refusal of the section
/// preparation counts as fresh: `stapel ok KEY` reports it itself.
fn page_fresh(root: &Path, config: &Config, key: &str) -> bool {
    let Ok(waiting) = prepare_waiting(root, config, key) else {
        return true;
    };
    if waiting.is_empty() {
        return true;
    }
    let path = root.join(format!(".stapel/tickets/{key}/page.md"));
    std::fs::read(path).is_ok_and(|b| b == page_text(config, &waiting).as_bytes())
}

fn short(sha: &str) -> String {
    sha.chars().take(7).collect()
}

/// The history facts of an open ticket: its steps, their faults, the subjects of the first-parent
/// history and a failing current check. The refusals are those of `stapel check`, with exit 1.
fn gather(root: &Path, config: &Config, ticket: &Ticket) -> Result<History, Fail> {
    let key = &ticket.key;
    let head = match read_head(root) {
        Ok(head) => head,
        // A repository with no commit has no history.
        Err(_) if git_text(root, &["rev-parse", "--git-dir"]).is_ok() => {
            return Ok(History::default());
        }
        Err(e) => return Err(Fail::failed(e)),
    };
    shallow_refusal(root).map_err(Fail::failed)?;
    let base = base_of(root, ticket, &head).map_err(Fail::failed)?;
    let commits = step_commits(root, key, &head, base.as_deref()).map_err(Fail::failed)?;
    let last = commits.last().map(|c| c.sha.clone());
    let steps = steps(commits);
    let base_branch = crate::check::base_branch_of(ticket);
    let bounds = Bounds {
        base: base.as_deref(),
        base_branch: base_branch.as_deref(),
        closed: false,
    };
    let line = checkstate::current(root, config, &ticket.dir);
    // A current pass covers the history of the steps when the newest step commit is the commit of the
    // record or its ancestor: `stapel check` judges the history of every step at each level, so the
    // history is not judged again (STP-75 AC-15).
    let covered = match (&line, &last) {
        (CheckLine::Pass(at, _), Some(last)) => git_text(root, &["rev-parse", "--verify", at])
            .is_ok_and(|full| {
                std::process::Command::new("git")
                    .args(["merge-base", "--is-ancestor", last, full.trim()])
                    .current_dir(root)
                    .output()
                    .is_ok_and(|o| o.status.success())
            }),
        _ => false,
    };
    let report = if covered {
        None
    } else {
        Some(history_report(root, key, &head, &steps, bounds).map_err(Fail::failed)?)
    };

    let mut faults = Vec::new();
    let mut open_red_label = None;
    let judged = report.as_ref().map_or(&[][..], |r| r.steps.as_slice());
    for (step, s) in steps.iter().zip(judged) {
        let a = &s.analysis;
        // An open RED is the only commit of its step and the newest step commit: it is judged by
        // its own changes, and its `unpaired` is no fault.
        let open = match step.commits.as_slice() {
            [only] if only.marker == Marker::Red && Some(&only.sha) == last.as_ref() => {
                Some(only.sha.clone())
            }
            _ => None,
        };
        let found = match open {
            Some(red) => {
                let runner = runner_at(root).map_err(Fail::failed)?;
                let judged = open_red(root, &red, &head, &*runner).map_err(Fail::failed)?;
                if judged.is_none() {
                    open_red_label = Some(a.label.clone());
                }
                judged.map(|(outcome, reason)| (outcome, reason, red))
            }
            None => match &s.outcome {
                // `unverified: interleaved: …` is no fault; a changed build input is (AC-12).
                Some((outcome, reason))
                    if !passing(outcome)
                        && !(outcome == "unverified" && reason.starts_with("interleaved: ")) =>
                {
                    let changed = s.changed.clone();
                    let sha = a
                        .fault
                        .clone()
                        .or_else(|| if a.fixed.is_none() { changed } else { None })
                        .or_else(|| a.red.as_ref().map(|c| c.sha.clone()))
                        .or_else(|| a.green.as_ref().map(|c| c.sha.clone()))
                        .unwrap_or_default();
                    Some((outcome.clone(), reason.clone(), sha))
                }
                _ => None,
            },
        };
        if let Some((outcome, reason, sha)) = found {
            faults.push(Fault {
                label: a.label.clone(),
                outcome,
                sha: short(&sha),
                reason,
            });
        }
    }

    // A commit that changes an old test of a Refactor ticket and gives no Reason is a fault (STP-83 AC-7).
    if let Some(old) = report.as_ref().and_then(|r| r.old_tests.as_ref()) {
        for u in old.unexplained() {
            faults.push(Fault {
                label: u.label.clone().unwrap_or_else(|| short(&u.sha)),
                outcome: "old-tests".to_string(),
                sha: short(&u.sha),
                reason: stapel_core::refactor::OldTests::fail_text(&u),
            });
        }
    }

    let walk = walk_range(base.as_deref(), &head);
    let subjects = git_text(root, &["log", "--first-parent", "--format=%s", &walk])
        .map_err(Fail::failed)?
        .lines()
        .map(String::from)
        .collect();
    let check_configured = line != CheckLine::NotConfigured;
    let check_pass = matches!(line, CheckLine::Pass(..));
    let check_level = match &line {
        CheckLine::Pass(_, level) => Some(level.clone()),
        _ => None,
    };
    let check_fail = match line {
        CheckLine::Fail(sha) => Some(sha),
        _ => None,
    };
    // The newest check run fails only in the pyramid guard and no accept decision names it.
    let pyramid_only_open = check_fail.is_some()
        && checkstate::newest_record(&ticket.dir).is_some_and(|run| {
                run.pyramid_only().is_some()
                    && !run
                        .id()
                        .is_some_and(|id| stapel_core::records::accepted(root, &ticket.key, id))
            });
    // Accept needs the run at HEAD; a run at an ancestor gets a new check (STP-57 AC-19).
    let at_head = check_fail.as_ref().is_some_and(|sha| {
        git_text(root, &["rev-parse", "HEAD"]).is_ok_and(|h| short(h.trim()) == *sha)
    });
    let pyramid_accept = pyramid_only_open && at_head;
    let pyramid_rerun = pyramid_only_open && !at_head;
    let dirty = dirty_paths(root).map_err(Fail::failed)?;
    let own = stapel_core::tickets::branch_ticket(root)
        .is_some_and(|t| t.key.eq_ignore_ascii_case(&ticket.key));
    // When every Stop names steps, `decide` passes over the Stopped steps; a Stop without a usable
    // step stops the whole ticket, and the caller replaces the build action (STP-79 AC-12, AC-13).
    let (stopped, stop_for) = if own {
        stapel_core::parallel::prune_stops(root);
        let waits = stapel_core::parallel::waits(root);
        match waits.first() {
            Some(first) if waits.iter().all(|w| !w.steps.is_empty()) => {
                let mut labels: Vec<String> = Vec::new();
                for label in waits.iter().flat_map(|w| w.steps.iter()) {
                    let label = format!("step {label}");
                    if !labels.contains(&label) {
                        labels.push(label);
                    }
                }
                (labels, Some(first.earlier.clone()))
            }
            _ => (Vec::new(), None),
        }
    } else {
        (Vec::new(), None)
    };
    Ok(History {
        stopped,
        stop_for,
        labels: steps.iter().map(|s| s.label.clone()).collect(),
        greens: steps
            .iter()
            // A Refactor step with its commit is done as a step with a GREEN (STP-83 AC-6).
            .filter(|s| s.greens().next().is_some() || s.refactors().next().is_some())
            .map(|s| s.label.clone())
            .collect(),
        faults,
        subjects,
        check_fail,
        pyramid_accept,
        pyramid_rerun,
        check_configured,
        check_pass,
        check_level,
        open_red: open_red_label,
        dirty,
        brief: None,
        // Both read the branch ticket of the checkout: only its own ticket shows them (W-7).
        merge_main: own.then(|| stapel_core::parallel::merge_main_needed(root)).flatten(),
        merge_review: own
            .then(|| stapel_core::parallel::merge_review_due(root, &ticket.dir))
            .flatten(),
    })
}

/// Name the next action of a ticket from the facts on disk. Writes nothing.
#[derive(clap::Args)]
pub struct Args {
    /// The ticket key; without it, the only open ticket.
    key: Option<String>,
    /// Print the action as one JSON line.
    #[arg(long)]
    json: bool,
}

/// Runs `stapel next`; a plain error text exits 1 through `fail::finish`.
pub fn command(args: Args) -> std::process::ExitCode {
    let Args { key, json } = args;
    crate::fail::finish(run(key.as_deref(), json))
}

pub fn run(key: Option<&str>, json: bool) -> Result<(), Fail> {
    let (root, config) = repo::open().map_err(Fail::failed)?;
    let (out, refusal) = lines_parts(&root, &config, key, json);
    for line in out {
        say!("{line}");
    }
    refusal.map_or(Ok(()), Err)
}

/// The action line of `stapel next KEY` without `next: `, from the code that prints it (STP-75 AC-15);
/// `dialog::NEXT_ACTION` is this function.
pub fn action_of(root: &Path, key: &str) -> Result<String, String> {
    let config = repo::load(root)?;
    match lines_parts(root, &config, Some(key), false) {
        (_, Some(fail)) => Err(fail.message),
        (out, None) => out
            .iter()
            .rev()
            .find_map(|l| l.strip_prefix("next: ").map(String::from))
            .ok_or_else(|| "stapel next printed no action".to_string()),
    }
}

/// The text of `stapel next` for the repository at `root`, one string per output line.
pub fn text_at(root: &Path) -> Result<Vec<String>, Fail> {
    let config = repo::load(root).map_err(Fail::failed)?;
    // A refusal that still carries the AC-20 fact and action prints them (STP-31 ER2-2).
    match lines_parts(root, &config, None, false) {
        (out, None) => Ok(out),
        (out, Some(_)) if !out.is_empty() => Ok(out),
        (_, Some(fail)) => Err(fail),
    }
}

/// In Local mode a missing or stale pre-push hook is the first fact and `init` the action, in every
/// case of `next` (STP-31 AC-20).

/// The output lines and, when `next` refuses, the refusal; a refusal still prints the AC-20 fact.
fn lines_parts(
    root: &Path,
    config: &Config,
    key: Option<&str>,
    json: bool,
) -> (Vec<String>, Option<Fail>) {
    let (mut out, refusal) = match lines_inner(root, config, key, json) {
        Ok(out) => (out, None),
        Err(fail) => (Vec::new(), Some(fail)),
    };
    let local = config
        .repository
        .as_ref()
        .is_some_and(|r| r.history == Mode::Local);
    let Some(path) = local
        .then(|| crate::init::stale_local_pre_push(root))
        .flatten()
    else {
        return (out, refusal);
    };
    let fact = format!("the stapel pre-push hook is missing or stale at {path}; run stapel init");
    let action = Action {
        name: "init",
        subject: None,
        target: Some(Target::Command("stapel init".to_string())),
    };
    if refusal.is_some() {
        // Nothing was computed: the fact and the action stand alone.
        let line = if json {
            json_line(None, &action, &[fact])
        } else {
            format!("blocked: {fact}\n{}", action.line())
        };
        return (line.lines().map(String::from).collect(), refusal);
    }
    if json {
        let Some(mut v) = out
            .last()
            .and_then(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        else {
            let fail = Fail::failed("stapel next produced no JSON line".to_string());
            return (out, Some(fail));
        };
        if let Some(facts) = v["facts"].as_array_mut() {
            facts.insert(0, serde_json::json!(fact));
        }
        v["action"] = serde_json::json!(action.name);
        v["subject"] = serde_json::Value::Null;
        v["command"] = serde_json::json!("stapel init");
        v["path"] = serde_json::Value::Null;
        *out.last_mut().expect("checked above") = v.to_string();
    } else {
        // After the ticket line; else before the first fact; else before the action line.
        let at = out
            .iter()
            .position(|l| l.starts_with("ticket: "))
            .map(|i| i + 1)
            .or_else(|| out.iter().position(|l| l.starts_with("blocked: ")))
            .unwrap_or(out.len().saturating_sub(1));
        out.insert(at, format!("blocked: {fact}"));
        *out.last_mut().expect("an action line") = action.line();
    }
    (out, None)
}

/// One line `open: <KEY> — <title> — <worktree path> — next: <action>` per open ticket on the branch
/// of another live worktree, sorted by key (STP-36 AC-12). A ticket or action that cannot be read
/// gives `open: <branch> — <path> — next: unreadable`.
fn open_lines(root: &Path) -> Vec<String> {
    let here = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut found: Vec<(String, String)> = Vec::new();
    for wt in stapel_core::parallel::worktrees(root) {
        if wt.prunable || !wt.path.is_dir() {
            continue;
        }
        if wt.path.canonicalize().unwrap_or_else(|_| wt.path.clone()) == here {
            continue;
        }
        let Some(ticket) = stapel_core::tickets::branch_ticket(&wt.path) else {
            continue;
        };
        let path = wt.path.display();
        let line = match &ticket.status {
            Status::Closed(_) => continue,
            Status::Open(state) => {
                let action = text_at(&wt.path)
                    .ok()
                    .and_then(|lines| lines.last()?.strip_prefix("next: ").map(String::from));
                match action {
                    Some(action) => {
                        format!("open: {} — {} — {path} — next: {action}", ticket.key, state.title)
                    }
                    None => format!("open: {} — {path} — next: unreadable", ticket.key),
                }
            }
            Status::Legacy(_) | Status::Unreadable(_) => {
                let branch = stapel_core::parallel::current_branch(&wt.path)
                    .unwrap_or_else(|| ticket.key.clone());
                format!("open: {branch} — {path} — next: unreadable")
            }
        };
        found.push((ticket.key.to_lowercase(), line));
    }
    found.sort();
    found.into_iter().map(|(_, line)| line).collect()
}

fn lines_inner(
    root: &Path,
    config: &Config,
    key: Option<&str>,
    json: bool,
) -> Result<Vec<String>, Fail> {
    let (root, config) = (root.to_path_buf(), config.clone());
    crate::upkeep::next_review_every(&root)?;
    let mut out = Vec::new();
    // A checkout without a branch ticket names the tickets that can go on (STP-27 AC-24).
    if key.is_none() && !json {
        out.extend(stapel_core::parallel::go_on_notices(&root));
    }
    // A closed branch ticket still has its close to commit or its branch to merge (AC-23).
    let closing = match (key, stapel_core::tickets::branch_ticket(&root)) {
        (own, Some(t))
            if matches!(t.status, Status::Closed(_))
                && own.is_none_or(|k| k.eq_ignore_ascii_case(&t.key)) =>
        {
            stapel_core::parallel::branch_close(&root, &t)
        }
        _ => None,
    };
    // A branch ticket whose own state cannot be read waits; it is not a checkout without a ticket
    // (STP-27 AC-17).
    if key.is_none()
        && let Some(own) = stapel_core::tickets::branch_ticket(&root)
        && matches!(own.status, Status::Unreadable(_))
    {
        let waits = stapel_core::parallel::waits(&root);
        let facts: Vec<String> = waits.iter().map(|w| format!("blocked: {}", w.line())).collect();
        let action = Action {
            name: "wait",
            subject: None,
            target: Some(Target::Command(
                waits
                    .first()
                    .map_or_else(|| "unknown".to_string(), |w| w.earlier.clone()),
            )),
        };
        if json {
            out.push(json_line(Some(&own.key), &action, &facts));
        } else {
            out.extend(facts);
            out.push(action.line());
        }
        return Ok(out);
    }
    if closing.is_none()
        && key.is_none()
        && !list(&root)
            .iter()
            .any(|t| matches!(t.status, Status::Open(_)))
    {
        let action = match crate::upkeep::review_point(&root) {
            Some(newest) => Action {
                name: "review-pyramid",
                subject: None,
                target: Some(Target::Command(format!(
                    "stapel pyramid propose; stapel ledger add --kind decision --note \
                     \"pyramid reviewed: <text>\" {newest}"
                ))),
            },
            None => Action {
                name: "new-ticket",
                subject: None,
                target: Some(Target::Command("stapel new \"<title>\"".to_string())),
            },
        };
        if !json {
            out.extend(open_lines(&root));
        }
        out.push(if json {
            json_line(None, &action, &[])
        } else {
            action.line()
        });
        return Ok(out);
    }
    let ticket = resolve(&root, key).map_err(Fail::refused)?;
    let state = match &ticket.status {
        Status::Open(state) | Status::Closed(state) => state,
        Status::Legacy(_) => {
            return Err(Fail::failed(format!(
                "ticket {} is in the STP-1 format; it has no stage to compute",
                ticket.key
            )));
        }
        Status::Unreadable(reason) => return Err(Fail::failed(reason.clone())),
    };
    let text = read(&ticket.dir.join("ticket.md")).map_err(Fail::failed)?;
    let sections = parse(&text);
    let entries = journal::read(&ticket.dir.join("findings.jsonl")).map_err(Fail::failed)?;
    let records: Vec<_> = entries
        .into_iter()
        .filter_map(|(_, entry)| match entry {
            Entry::V1(map) | Entry::Legacy(map) => Some(map),
            Entry::Problem(_) => None,
        })
        .collect();
    let finding_stages: Vec<String> = records
        .iter()
        .filter_map(|map| map.get("stage")?.as_str().map(String::from))
        .collect();
    // A Criteria record of an older round stops nothing (STP-75).
    let current = stapel_core::triage::without_old_criteria(
        &records,
        stapel_core::contract::current_round(&config, &sections, state).as_ref(),
    );
    let blocking = blocking_findings(&current);

    let packs = pack_round(&root, &ticket.key);
    let review_round = finding_round(&records).max(packs);
    let patch_finding = !patch_findings(&records).is_empty();
    let patch_round = patch_round(&records, packs);

    let stale_spec = stapel_core::confirm::stale_ids(&root, &config, state, &sections);
    let mut facts = Facts {
        stale_spec: &stale_spec,
        delta_broken: stapel_core::confirm::delta_broken(&root, &config, &ticket.key, &sections),
        key: &ticket.key,
        config: &config,
        state,
        sections: &sections,
        finding_stages: &finding_stages,
        blocking: &blocking,
        records: &records,
        review_round,
        patch_finding,
        patch_round,
        page_fresh: page_fresh(&root, &config, &ticket.key),
        history: None,
    };
    let mut decision = decide(&facts);
    // The history is read only when no rule before the build applies (AC-10).
    let (gathered, with_brief);
    let at_build = decision.needs_history;
    if decision.needs_history {
        gathered = gather(&root, &config, &ticket)?;
        facts.history = Some(&gathered);
        decision = decide(&facts);
        // The brief of the step the action names, and only of that step (STP-21 AC-16, AC-17).
        let label = match (decision.action.name, &decision.action.subject) {
            ("build-step" | "green-step", Some(label)) => label.strip_prefix("step "),
            _ => None,
        };
        if let (Some(step), Some(def)) = (label, config.section("plan")) {
            let path = ticket.dir.join("findings.jsonl");
            let findings = match std::fs::read_to_string(&path) {
                Ok(text) => text,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
                Err(e) => {
                    return Err(Fail::failed(format!("cannot read {}: {e}", path.display())));
                }
            };
            let refusal = assemble(
                &text,
                &ticket.key,
                step,
                state.base.as_deref(),
                &def.title,
                &findings,
                &stapel_index::adapters()
                    .iter()
                    .flat_map(|a| a.extensions.iter().copied())
                    .collect::<Vec<&str>>(),
            )
            .err();
            with_brief = History {
                brief: Some((format!("step {step}"), refusal)),
                ..gathered.clone()
            };
            facts.history = Some(&with_brief);
            decision = decide(&facts);
        }
    }
    match closing {
        Some(stapel_core::parallel::BranchClose::Commit) => {
            decision.action = Action {
                name: "commit-close",
                subject: None,
                target: Some(Target::Command(format!(
                    "git commit .stapel/tickets/{}",
                    ticket.key
                ))),
            };
        }
        Some(stapel_core::parallel::BranchClose::Merge { main, not_ready }) => {
            if let Some(reason) = not_ready {
                decision
                    .facts
                    .insert(0, format!("main checkout not ready: {reason}"));
            }
            decision.action = Action {
                name: "merge-branch",
                subject: None,
                target: Some(Target::Command(format!(
                    "git merge --no-ff {} (in {})",
                    ticket.key,
                    main.display()
                ))),
            };
        }
        None => {}
    }
    // The trial merge with each parallel ticket writes or removes the stops (STP-27 AC-16).
    // A foreign KEY runs none (D11-2).
    let own_key = stapel_core::tickets::branch_ticket(&root).map(|t| t.key);
    let foreign = key.is_some()
        && own_key
            .as_deref()
            .is_none_or(|own| !own.eq_ignore_ascii_case(&ticket.key));
    let trials = if foreign {
        Vec::new()
    } else {
        stapel_core::parallel::trial_merges(&root)
    };
    for trial in trials {
        match trial {
            stapel_core::parallel::Trial::NotRun(reason) => {
                decision.facts.push(format!("trial merge not run: {reason}"));
            }
            stapel_core::parallel::Trial::StopNotWritten(why) => {
                decision.facts.push(format!("stop not written: {why}"));
            }
            _ => {}
        }
    }
    // The dependency review of each earlier parallel ticket comes first (STP-27 AC-20).
    let mut reviewing = false;
    if at_build {
        let pending = stapel_core::depends::pending_for(&root, &ticket);
        if !pending.is_empty() {
            reviewing = true;
            decision
                .facts
                .extend(pending.iter().map(|p| format!("blocked: {}", p.line())));
            decision.action = Action {
                name: "dependency-review",
                subject: None,
                target: Some(Target::Command(format!("stapel depends {}", ticket.key))),
            };
        }
    }
    // A stopped ticket shows the wait in every stage; it takes the place of a build action only
    // (STP-27 AC-17). `next` removes the stops that are obsolete.
    if !foreign {
        stapel_core::parallel::prune_stops(&root);
        // A warning stops nothing; it only names the pair (STP-79 AC-7, AC-8).
        decision.facts.extend(
            stapel_core::parallel::warnings(&root)
                .iter()
                .map(stapel_core::parallel::Warning::line),
        );
        let waits = stapel_core::parallel::waits(&root);
        if let Some(first) = waits.first() {
            decision
                .facts
                .extend(waits.iter().map(|w| format!("blocked: {}", w.line())));
            let build = matches!(
                decision.action.name,
                "build-step" | "green-step" | "run-check" | "code-review" | "close"
            );
            // Stops that all name steps were handled by `decide`: its `wait` is the only action
            // that this turns into `merge-main` (STP-79 AC-12).
            let by_steps = waits.iter().all(|w| !w.steps.is_empty());
            let replace = if by_steps {
                decision.action.name == "wait"
            } else {
                build
            };
            if replace && !reviewing {
                // A close on the base branch ends the wait with a merge of that branch (AC-11).
                decision.action = match waits.iter().find_map(|w| w.close_on_base.as_ref()) {
                    Some(base) => Action {
                        name: "merge-main",
                        subject: None,
                        target: Some(Target::Command(format!("git merge {base}"))),
                    },
                    None => Action {
                        name: "wait",
                        subject: None,
                        target: Some(Target::Command(first.earlier.clone())),
                    },
                };
            }
        }
    }
    // A merge in progress that lifts a Stop is committed before anything else (STP-79 AC-21).
    if !foreign
        && matches!(
            decision.action.name,
            "build-step"
                | "green-step"
                | "run-check"
                | "code-review"
                | "close"
                | "merge-main"
                | "wait"
        )
        && stapel_core::parallel::merge_lifts_stop(&root)
    {
        decision.action = Action {
            name: "commit",
            subject: None,
            target: Some(Target::Command("git status".to_string())),
        };
    }
    if json {
        out.push(json_line(
            Some(&ticket.key),
            &decision.action,
            &decision.facts,
        ));
        return Ok(out);
    }
    out.push(format!("ticket: {} — {}", ticket.key, state.title));
    out.extend(decision.facts.iter().cloned());
    out.push(decision.action.line());
    Ok(out)
}
