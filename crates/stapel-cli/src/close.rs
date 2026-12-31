//! `stapel close [KEY] --reason <text>`: a person closes a ticket (STP-2 AC-14).

use crate::repo;
use stapel_core::dialog::{close_agent_facts, close_facts, judge_close};
use stapel_core::grant::consume;
use stapel_core::identity::{in_agent_shell, user_name};
use stapel_core::state::{Closed, save};
use stapel_core::tickets::{Status, resolve};
use stapel_core::time::now_rfc3339;

/// What the Delta of the Description writes at the close (STP-72); nothing without a Delta.
fn delta_writes(
    root: &std::path::Path,
    config: &stapel_core::config::Config,
    ticket_text: &str,
    state: &stapel_core::state::State,
    key: &str,
) -> Result<stapel_core::spec_delta::Writes, String> {
    let sections = stapel_core::ticket::parse(ticket_text);
    let Some(def) = config.section("description") else {
        return Ok(Default::default());
    };
    let stapel_core::ticket::Lookup::Found(body) = stapel_core::ticket::find(&sections, &def.title) else {
        return Ok(Default::default());
    };
    let body = stapel_core::hash::normal_form(body);
    let base = state
        .confirmations
        .iter()
        .rfind(|c| c.section.eq_ignore_ascii_case("description"))
        .and_then(|c| c.extra.get("spec_base"));
    let writes = stapel_core::spec_delta::close_writes(&body, base, root, config.spec_dir().as_deref(), key)?;
    Ok(writes.unwrap_or_default())
}

/// A file of the repository as it was before the close: its path and its bytes, `None` when it was missing.
type Undo = Vec<(String, Option<Vec<u8>>)>;

fn cannot_write(rel: &str, e: &std::io::Error) -> String {
    format!("close: cannot write {rel}: {e}; nothing changed")
}

fn put(root: &std::path::Path, rel: &str, text: &str, new: bool) -> Result<(), String> {
    let path = root.join(rel);
    stapel_core::safe_write::check(root, &path)?;
    if new || !path.exists() {
        // A new file: a link of the temporary file fails when a file came to the path meanwhile.
        return stapel_core::spec_delta::create_new(root, rel, text.as_bytes());
    }
    let tmp = root.join(format!("{rel}.close-tmp"));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| cannot_write(rel, &e))?;
    }
    std::fs::write(&tmp, text).map_err(|e| cannot_write(rel, &e))?;
    std::fs::rename(&tmp, &path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        cannot_write(rel, &e)
    })
}

/// Writes the tree files and the Hashes file through temporary files and renames; a failure puts the
/// written files back.
fn apply_writes(root: &std::path::Path, writes: &stapel_core::spec_delta::Writes) -> Result<Undo, String> {
    let mut all: Vec<(&str, &str)> = writes.files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    if let Some(h) = &writes.hashes {
        all.push((stapel_core::spec_delta::HASHES, h.as_str()));
    }
    let mut undo: Undo = Vec::new();
    for (rel, text) in all {
        let old = std::fs::read(root.join(rel)).ok();
        let new = writes.created.iter().any(|c| c == rel);
        if let Err(e) = put(root, rel, text, new) {
            restore(root, &undo);
            return Err(e);
        }
        undo.push((rel.to_string(), old));
    }
    Ok(undo)
}

fn restore(root: &std::path::Path, undo: &Undo) {
    for (rel, bytes) in undo.iter().rev() {
        let path = root.join(rel);
        match bytes {
            Some(b) => {
                let _ = std::fs::write(&path, b);
            }
            None => {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
}

/// Close a ticket: its confirmations stop permitting code writes. Only a person closes.
#[derive(clap::Args)]
pub struct Args {
    /// The ticket key; without it, the only open ticket.
    key: Option<String>,
    /// Why the ticket is done.
    #[arg(long)]
    reason: String,
    /// One-time grant from the permission dialog; set by the guard, never by hand.
    #[arg(long, hide = true)]
    grant: Option<String>,
}

/// Runs `stapel close`; a plain error text exits 1 through `fail::finish`.
pub fn command(args: Args) -> std::process::ExitCode {
    let Args { key, reason, grant } = args;
    if let Some(refusal) = crate::fail::branch_refusal(key.as_deref(), false) {
        return refusal;
    }
    crate::fail::finish(run(key.as_deref(), &reason, grant.as_deref()).map_err(crate::fail::Fail::from))
}

pub fn run(key: Option<&str>, reason: &str, grant: Option<&str>) -> Result<(), String> {
    if in_agent_shell() && grant.is_none() {
        return Err(
            "only a person closes a ticket: this shell belongs to an agent (CLAUDECODE or \
             CLAUDE_CODE_ENTRYPOINT is set); ask the agent to run `stapel close` so that Claude \
             Code shows you the permission dialog, or, from a Zed task started from a Claude Code \
             shell, run `env -u CLAUDECODE -u CLAUDE_CODE_ENTRYPOINT stapel close`"
                .into(),
        );
    }
    let _ = stapel_core::dialog::NEXT_ACTION.set(crate::next::action_of);
    let reason = reason.trim();
    if reason.is_empty() {
        return Err("a closing reason is required: --reason \"<why the ticket is done>\"".into());
    }
    let (root, config) = repo::open()?;
    let by = user_name(&root)?;
    stapel_core::tickets::match_branch(&root, key)?;
    let ticket = resolve(&root, key)?;
    let mut state = match ticket.status {
        Status::Open(state) => state,
        Status::Closed(state) => {
            let c = state.closed.expect("closed");
            return Err(format!(
                "ticket {} is already closed by {} at {}: {}",
                ticket.key, c.by, c.at, c.reason
            ));
        }
        Status::Legacy(_) => {
            return Err(format!(
                "ticket {} has a legacy (STP-1) state.json; close it by hand",
                ticket.key
            ));
        }
        Status::Unreadable(r) => return Err(r),
    };
    let text = std::fs::read_to_string(ticket.dir.join("ticket.md"))
        .map_err(|e| format!("{}: ticket.md: {e}", ticket.key))?;
    let sections = stapel_core::ticket::parse(&text);
    // The action of a grant comes from the grant itself: a grant of a close with no dialog is judged
    // again here, before the refusals whose text would hide that the person is needed (STP-75 AC-16).
    let agent_grant = grant.is_some_and(|token| {
        stapel_core::grant::present(&root, token, &close_agent_facts(&ticket.key, reason))
    });
    if agent_grant && !judge_close(&root, &config, &sections, &state, &ticket.dir).quiet {
        return Err(format!(
            "the close of {} needs the person now; run the command again",
            ticket.key
        ));
    }
    if let Some(r) =
        stapel_core::stage::close_refusal(&config, &sections, &state, &ticket.key, &ticket.dir)
    {
        return Err(r);
    }
    if let Some(base) = stapel_core::parallel::merge_main_needed(&root) {
        return Err(format!(
            "close needs {base} merged: run git merge {base} and stapel check {} first",
            ticket.key
        ));
    }
    if config.check.is_some() {
        let line = stapel_core::checkstate::current(&root, &config, &ticket.dir);
        match &line {
            stapel_core::checkstate::CheckLine::Pass(_, level) if level == "steps" => {
                return Err(format!(
                    "the close needs a check of level head or full; run stapel check {} --level head",
                    ticket.key
                ));
            }
            stapel_core::checkstate::CheckLine::Pass(..) => {}
            _ => {
                return Err(format!(
                    "close needs a current passing check ({line}); run `stapel check {}` first",
                    ticket.key
                ));
            }
        }
    }
    if let Some(round) = stapel_core::parallel::merge_review_due(&root, &ticket.dir) {
        return Err(format!(
            "close needs the merge review of {round}: run stapel review start {} --round merge \
             and import its findings first",
            ticket.key
        ));
    }
    // The second part of the judgment of a close with no dialog: the ticket is Finished, which only
    // `stapel next` knows. It is asked after every check above, so that each keeps its own text, and
    // before the grant is used (STP-75 AC-16).
    if agent_grant && stapel_core::dialog::work_left(&root, &ticket.key).is_some() {
        return Err(format!(
            "the close of {} needs the person now; run the command again",
            ticket.key
        ));
    }
    let ledger = stapel_core::close_ledger::close_records(&root, &ticket.dir, &ticket.key)?;
    let writes = delta_writes(&root, &config, &text, &state, &ticket.key)?;
    if let Some(token) = grant {
        let facts = if agent_grant {
            close_agent_facts(&ticket.key, reason)
        } else {
            close_facts(&ticket.key, reason)
        };
        consume(&root, token, &facts)?;
    }
    let mut undo = apply_writes(&root, &writes)?;
    // At the level `spec` a close writes the report with the other files (STP-75 AC-18, AC-19), except
    // when a section has no usable confirmation (`Standing::NotSpec`): AC-7 says that close is as at the
    // level `all`, so it writes and prints nothing more.
    let report_rel = format!(".stapel/tickets/{}/{}", ticket.key, stapel_core::report::FILE);
    let records = stapel_core::triage::ticket_records(&ticket.dir);
    let report = if stapel_core::contract::standing(&config, &sections, &state, &records)
        != stapel_core::contract::Standing::NotSpec
    {
        // A Refactor ticket lists its Changed old tests, all of them.
        let bounds = stapel_core::build_inputs::Bounds {
            base: state.base.as_deref(),
            base_branch: state.base_branch.as_deref(),
            closed: false,
        };
        let old_tests = stapel_core::refactor::old_tests_of(&root, &ticket.key, "HEAD", bounds)
            .map_err(|e| {
                restore(&root, &undo);
                e
            })?
            .map(|old| old.section());
        Some(stapel_core::report::text_of(
            &ticket.key,
            &config,
            &sections,
            &state,
            &records,
            old_tests.as_deref(),
        ))
    } else {
        None
    };
    if let Some(report) = &report {
        let old = std::fs::read(root.join(&report_rel)).ok();
        if let Err(e) = put(&root, &report_rel, report, false) {
            restore(&root, &undo);
            return Err(e);
        }
        undo.push((report_rel.clone(), old));
    }
    if let Err(e) = stapel_core::journal::append_all(&root.join(stapel_core::records::LEDGER), &ledger) {
        restore(&root, &undo);
        return Err(e);
    }
    state.closed = Some(Closed {
        by,
        at: now_rfc3339(),
        reason: reason.to_string(),
        via: agent_grant.then(|| "agent".to_string()),
    });
    let dropped_flag = state.extra.remove("build").is_some();
    if let Err(e) = save(&ticket.dir.join("state.json"), &state) {
        restore(&root, &undo);
        return Err(e);
    }
    let mut added: Option<Result<(), String>> = None;
    if report.is_some() {
        // Intent to add: the close commit that `stapel next` names (`git commit <ticket folder>`) takes
        // the new file in. Nothing is undone after this point; a failure of git is a warning.
        added = Some(
            match std::process::Command::new("git")
                .args(["add", "--intent-to-add", "--"])
                .arg(&report_rel)
                .current_dir(&root)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::piped())
                .output()
            {
                Ok(out) if out.status.success() => Ok(()),
                Ok(out) => Err(String::from_utf8_lossy(&out.stderr)
                    .lines()
                    .map(str::trim)
                    .find(|l| !l.is_empty())
                    .unwrap_or("git add failed")
                    .to_string()),
                Err(_) => Err("git add failed".to_string()),
            },
        );
    }
    say!("closed: {}", ticket.key);
    say!("ledger: {} records", ledger.len());
    match added {
        Some(Ok(())) => say!("report: {report_rel}"),
        Some(Err(error)) => say!(
            "warning: report: {report_rel} is not in the close commit: {error}; run git add -f {report_rel}"
        ),
        None => {}
    }
    if dropped_flag {
        say!("removed: build.allowed (phase 0 hand permit)");
    }
    let c = state.closed.as_ref().expect("just set");
    let mut record = serde_json::json!({ "by": c.by, "action": "close", "reason": c.reason });
    if let Some(via) = &c.via {
        record["via"] = serde_json::Value::String(via.clone());
    }
    stapel_core::journal::record_decision(&ticket.dir, record)
}
