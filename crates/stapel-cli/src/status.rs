//! `stapel status [KEY]`: whose decision is needed and what went stale (STP-2 AC-10). Read-only.

use crate::repo;
use stapel_core::stage::{Permit, build_permit, diff, freshness, latest, waiting_for};
use stapel_core::ticket::{parse, read};
use stapel_core::tickets::{Status, resolve};
use std::process::ExitCode;

/// Show whose decision a ticket waits for and which confirmations went stale.
#[derive(clap::Args)]
pub struct Args {
    /// The ticket key; without it, the only open ticket.
    key: Option<String>,
}

/// Runs `stapel status`; a plain error text exits 1 through `fail::finish`.
pub fn command(args: Args) -> ExitCode {
    let Args { key } = args;
    match run(key.as_deref()) {
        Ok(code) => code,
        Err(message) => crate::fail::finish(Err(crate::fail::Fail::from(message))),
    }
}

pub fn run(key: Option<&str>) -> Result<ExitCode, String> {
    let (root, config) = repo::open()?;
    let ticket = resolve(&root, key)?;
    let mut problem = false;

    match &ticket.status {
        Status::Open(state) | Status::Closed(state) => {
            say!("ticket: {} — {}", ticket.key, state.title);
            match &state.closed {
                Some(c) => say!("state: closed by {} at {}: {}", c.by, c.at, c.reason),
                None => say!("state: open"),
            }
            match read(&ticket.dir.join("ticket.md")) {
                Err(reason) => {
                    say!("problem: {reason}");
                    problem = true;
                }
                Ok(text) => {
                    let sections = parse(&text);
                    if state.closed.is_some() {
                        say!("waiting for: none (closed)");
                    } else {
                        let standing = stapel_core::contract::standing(
                            &config,
                            &sections,
                            state,
                            &stapel_core::triage::ticket_records(&ticket.dir),
                        );
                        if matches!(standing, stapel_core::contract::Standing::Held { .. }) {
                            say!("waiting for: none");
                        } else {
                            match waiting_for(&config, &sections, state) {
                                Some(s) => say!("waiting for: {} (owner: {})", s.id, s.owner),
                                None => say!("waiting for: none"),
                            }
                        }
                        // The facts of a ticket that waits at the level `spec` (STP-75 AC-25).
                        if let stapel_core::contract::Standing::Waits(facts) = standing {
                            for fact in facts {
                                say!("waits: {fact}");
                            }
                        }
                    }
                    for def in &config.sections {
                        let Some(c) = latest(state, &def.id) else {
                            continue;
                        };
                        for reason in freshness(&config, &sections, c) {
                            say!("stale: {} — {}", def.id, reason.describe(c));
                            if reason == stapel_core::stage::Reason::Changed
                                && let (Some(old), Some(current)) = (
                                    c.text.as_deref(),
                                    stapel_core::ticket::find(&sections, &def.title).found(),
                                )
                            {
                                say_raw!("{}", diff(old, current));
                            }
                        }
                    }
                }
            }
        }
        Status::Legacy(v) => {
            say!(
                "ticket: {} — {}",
                ticket.key,
                v["title"].as_str().unwrap_or("(no title)")
            );
            say!("state: legacy (STP-1 format)");
        }
        Status::Unreadable(reason) => {
            say!("ticket: {}", ticket.key);
            say!("problem: {reason}");
            problem = true;
        }
    }

    for name in ["decisions.jsonl", "tokens.jsonl"] {
        for (line, _) in stapel_core::journal::problems(&ticket.dir.join(name)) {
            say!(
                "warning: journal line .stapel/tickets/{}/{name}:{line} cannot be read",
                ticket.key
            );
        }
    }
    if matches!(ticket.status, Status::Open(_) | Status::Closed(_)) {
        say!(
            "{}",
            stapel_core::checkstate::current(&root, &config, &ticket.dir)
        );
    }
    match build_permit(&root, Some(&config)) {
        Some(Permit::Computed(k)) => say!("build: allowed (by {k})"),
        Some(Permit::Provisional(k)) => say!("build: provisional {k}"),
        Some(Permit::Contract(k)) => say!("build: allowed (contract of {k})"),
        Some(Permit::ByHand(k)) => say!("build: allowed by hand (phase 0, {k})"),
        None => say!("build: not allowed"),
    }
    Ok(if problem {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}
