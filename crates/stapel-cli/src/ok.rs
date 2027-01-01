//! `stapel ok [KEY] <section>` and `stapel ok KEY`: a person confirms one section, or every
//! waiting section of a ticket (STP-2 AC-5, AC-16; STP-17 AC-1 to AC-6).

use crate::repo;
use stapel_core::confirm::{Prepared, Target, change_block, prepare, prepare_waiting, target};
use stapel_core::dialog::{ok_facts, ok_key_facts};
use stapel_core::grant::consume;
use stapel_core::identity::{in_agent_shell, user_name};
use stapel_core::state::{Confirmation, State, save};
use stapel_core::time::now_rfc3339;
use std::path::Path;

fn refuse_agent_shell(form: &str) -> String {
    format!(
        "only a person confirms a section: this shell belongs to an agent (CLAUDECODE or \
         CLAUDE_CODE_ENTRYPOINT is set); ask the agent to run `stapel ok` so that Claude Code \
         shows you the permission dialog, or, from a Zed task started from a Claude Code shell, \
         run `env -u CLAUDECODE -u CLAUDE_CODE_ENTRYPOINT {form}`"
    )
}

/// The git identity; a name with spaces is warned about once per command.
fn identity(root: &Path) -> Result<String, String> {
    let by = user_name(root)?;
    if by.contains(char::is_whitespace) {
        warn!(
            "warning: the name \"{by}\" from git config user.name goes into the tracked state.json"
        );
    }
    Ok(by)
}

/// Confirm a section, `stapel ok [KEY] <section>`, or every waiting section, `stapel ok KEY`.
/// Only a person confirms.
#[derive(clap::Args)]
pub struct Args {
    /// One argument: a section id, else a ticket key. Two: the ticket key and the section id.
    #[arg(num_args = 1..=2, required = true, value_names = ["KEY", "SECTION"])]
    args: Vec<String>,
    /// One-time grant from the permission dialog; set by the guard, never by hand.
    #[arg(long, hide = true)]
    grant: Option<String>,
}

/// Runs `stapel ok`; a plain error text exits 1 through `fail::finish`.
pub fn command(args: Args) -> std::process::ExitCode {
    let Args { args, grant } = args;
    let first = args.first().map(String::as_str);
    if let Some(refusal) = crate::fail::branch_refusal(first, args.len() == 1) {
        return refusal;
    }
    let result = match args.as_slice() {
        [arg] => run_one(arg, grant.as_deref()),
        [key, section] => run(Some(key), section, grant.as_deref()),
        _ => unreachable!("clap limits the arguments"),
    };
    crate::fail::finish(result.map_err(crate::fail::Fail::from))
}

/// `stapel ok ARG`: a section id, else a ticket key (STP-17 AC-5).
pub fn run_one(arg: &str, grant: Option<&str>) -> Result<(), String> {
    match repo::open().and_then(|(root, config)| target(&root, &config, arg)) {
        Ok(Target::Key(key)) => run_key(&key, grant),
        Ok(Target::Section(_)) => run(None, arg, grant),
        Err(_) if in_agent_shell() && grant.is_none() => {
            Err(refuse_agent_shell(&format!("stapel ok {arg}")))
        }
        Err(reason) => Err(reason),
    }
}

/// The confirmation a person's `ok` adds for one prepared section.
fn confirmation(p: &Prepared, by: &str, at: &str, via: &str) -> Confirmation {
    let mut extra = serde_json::Map::new();
    if let Some(base) = &p.spec_base {
        extra.insert("spec_base".to_string(), serde_json::json!(base));
    }
    Confirmation {
        section: p.section.clone(),
        by: by.to_string(),
        at: at.to_string(),
        hash: p.hash.clone(),
        normal_form: stapel_core::hash::NORMAL_FORM,
        depends_on: p.depends_on.clone(),
        text: Some(p.text.clone()),
        via: Some(via.to_string()),
        extra,
    }
}

/// The refusal of a Description whose Delta has a finding (STP-72 AC-16).
fn refuse_broken_delta(p: &Prepared) -> Result<(), String> {
    if p.delta_broken {
        return Err(format!(
            "the spec delta of {} has findings; run stapel lint {}",
            p.key, p.key
        ));
    }
    Ok(())
}

/// Drops the stored text of older confirmations of `section` and adds the new one.
fn add(state: &mut State, new: Confirmation) {
    for older in state
        .confirmations
        .iter_mut()
        .filter(|c| c.section == new.section)
    {
        older.text = None;
    }
    state.confirmations.push(new);
}

fn confirmed_line(p: &Prepared) {
    let short = &p.hash[..p.hash.len().min("sha256:".len() + 12)];
    say!("confirmed: {} {} ({short})", p.key, p.section);
}

fn record(p: &Prepared, c: &Confirmation) -> Result<(), String> {
    stapel_core::journal::record_decision(
        &p.dir,
        serde_json::json!({
            "by": c.by,
            "action": "ok",
            "section": c.section,
            "hash": c.hash,
            "via": c.via,
        }),
    )
}

pub fn run(key: Option<&str>, section: &str, grant: Option<&str>) -> Result<(), String> {
    if in_agent_shell() && grant.is_none() {
        return Err(refuse_agent_shell(&format!("stapel ok {section}")));
    }
    let (root, config) = repo::open()?;
    let by = identity(&root)?;
    let mut prepared = prepare(&root, &config, key, section)?;
    refuse_broken_delta(&prepared)?;
    if let Some(token) = grant {
        consume(&root, token, &ok_facts(&prepared))?;
    }
    let block = change_block(&config, &prepared);
    let new = confirmation(
        &prepared,
        &by,
        &now_rfc3339(),
        if grant.is_some() { "grant" } else { "terminal" },
    );
    add(&mut prepared.state, new.clone());
    save(&prepared.dir.join("state.json"), &prepared.state)?;
    say_raw!("{block}");
    confirmed_line(&prepared);
    record(&prepared, &new)
}

/// The ticket folder: that of the first waiting section, else the one under `root`.
fn first_dir(waiting: &[Prepared], root: &Path, folder: &str) -> std::path::PathBuf {
    match waiting.first() {
        Some(p) => p.dir.clone(),
        None => root.join(".stapel/tickets").join(folder),
    }
}

/// `stapel ok KEY`: every waiting section of the ticket, all or nothing (STP-17 AC-1 to AC-4).
/// Prints `to confirm: KEY <ids>` first, or `nothing to confirm: KEY` when no section waits.
fn run_key(key: &str, grant: Option<&str>) -> Result<(), String> {
    if in_agent_shell() && grant.is_none() {
        return Err(refuse_agent_shell("stapel ok KEY"));
    }
    let (root, config) = repo::open()?;
    let by = identity(&root)?;
    let waiting = prepare_waiting(&root, &config, key)?;
    for p in &waiting {
        refuse_broken_delta(p)?;
    }
    let folder = match waiting.first() {
        Some(p) => p.key.clone(),
        None => stapel_core::tickets::resolve(&root, Some(key))?.key,
    };
    if let Some(token) = grant {
        let page = match std::fs::read(first_dir(&waiting, &root, &folder).join("page.md")) {
            Ok(bytes) => stapel_core::page::page_hash(&bytes),
            Err(_) => "missing".to_string(),
        };
        consume(&root, token, &ok_key_facts(&folder, &waiting, &page))?;
    }
    let Some(first) = waiting.first() else {
        say!("nothing to confirm: {folder}");
        return Ok(());
    };
    let via = if grant.is_some() { "grant" } else { "terminal" };
    say!(
        "to confirm: {} {}",
        first.key,
        waiting
            .iter()
            .map(|p| p.section.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    say_raw!("{}", stapel_core::page::terminal_page(&waiting));
    for p in waiting
        .iter()
        .filter(|p| !p.section.eq_ignore_ascii_case("description"))
    {
        say_raw!("{}", change_block(&config, p));
    }
    let at = now_rfc3339();
    let mut state = first.state.clone();
    let new: Vec<Confirmation> = waiting
        .iter()
        .map(|p| confirmation(p, &by, &at, via))
        .collect();
    for c in &new {
        add(&mut state, c.clone());
    }
    save(&first.dir.join("state.json"), &state)?;
    for p in &waiting {
        confirmed_line(p);
    }
    for (p, c) in waiting.iter().zip(&new) {
        record(p, c)?;
    }
    Ok(())
}
