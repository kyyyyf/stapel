//! `stapel ledger add --kind KIND --note TEXT [KEY]`: one record appended to the process ledger
//! (STP-18 AC-5, AC-6, AC-11, AC-12).

use crate::fail::{AGENT_SHELL, Fail, MISMATCH};
use crate::repo;
use stapel_core::answer::{BAD_NUMBER, ONLY_DECISION, answer_number};
use stapel_core::dialog::{answer_facts, ledger_facts};
use stapel_core::grant::{consume_payload, consume_with};
use stapel_core::identity::{in_agent_shell, user_name};
use stapel_core::journal::append_all;
use stapel_core::records::{
    AnswerRef, LEDGER, answer_used, check_ledger_with, importer_json, plan_ledger,
};
use std::process::ExitCode;

/// The process ledger kept in .stapel/process-ledger.jsonl.
#[derive(clap::Args)]
pub struct Args {
    #[command(subcommand)]
    action: Action,
}

#[derive(clap::Subcommand)]
enum Action {
    /// Append one record to the process ledger.
    Add {
        /// `finding`, `catches` or `decision`.
        #[arg(long, allow_hyphen_values = true)]
        kind: String,
        /// The note; not empty.
        #[arg(long, allow_hyphen_values = true)]
        note: String,
        /// The ticket key; without it, the only open ticket.
        key: Option<String>,
        /// The number of a question the person answered in a question dialog; `--kind decision` only.
        #[arg(long, allow_hyphen_values = true)]
        answer: Option<String>,
        /// One-time grant from the permission dialog; set by the guard, never by hand.
        #[arg(long, hide = true)]
        grant: Option<String>,
    },
    /// Count, per rule and ticket, the findings inside the promise; writes nothing.
    Rules {
        /// How many of the newest tickets get a column; default 5.
        #[arg(long, allow_hyphen_values = true)]
        last: Option<String>,
    },
}

/// Runs `stapel ledger`.
pub fn command(args: Args) -> ExitCode {
    match args.action {
        Action::Add {
            kind,
            note,
            key,
            answer,
            grant,
        } => crate::fail::finish(add(
            &kind,
            &note,
            key.as_deref(),
            grant.as_deref(),
            answer.as_deref(),
        )),
        Action::Rules { last } => crate::fail::finish(rules(last.as_deref())),
    }
}

pub fn add(
    kind: &str,
    note: &str,
    key: Option<&str>,
    grant: Option<&str>,
    answer: Option<&str>,
) -> Result<(), Fail> {
    if let Some(n) = answer {
        return add_answered(kind, note, key, grant, n);
    }
    if kind == "decision" && in_agent_shell() && grant.is_none() {
        return Err(Fail::failed(AGENT_SHELL));
    }
    let (root, _config) = repo::open().map_err(Fail::failed)?;
    // A finding or catches record carries its importer; a decision does not (STP-23).
    let importer = if kind == "finding" || kind == "catches" {
        let user = user_name(&root).map_err(Fail::failed)?;
        Some(importer_json(in_agent_shell(), &user))
    } else {
        None
    };
    // Every check runs before the grant is used, so a refusal leaves the grant to expire.
    let plan = plan_ledger(&root, kind, note, key, importer.as_deref()).map_err(Fail::refused)?;
    if let Some(token) = grant {
        consume_with(&root, token, &ledger_facts(&plan), MISMATCH).map_err(Fail::failed)?;
    }
    append_all(&root.join(LEDGER), &[plan.record.line]).map_err(Fail::refused)?;
    say!("recorded: {kind} for {}", plan.key);
    Ok(())
}

/// `ledger add --kind decision --answer N` with the grant of the guard (STP-76): the grant carries the
/// answer that the guard judged; the record holds it.
fn add_answered(
    kind: &str,
    note: &str,
    key: Option<&str>,
    grant: Option<&str>,
    n: &str,
) -> Result<(), Fail> {
    if kind != "decision" {
        return Err(Fail::refused(ONLY_DECISION));
    }
    let n = answer_number(n).ok_or_else(|| Fail::refused(BAD_NUMBER))?;
    let Some(token) = grant else {
        return Err(Fail::failed("--answer works only in Claude Code; leave it out"));
    };
    let (root, _config) = repo::open().map_err(Fail::failed)?;
    let plan = plan_ledger(&root, kind, note, key, None).map_err(Fail::refused)?;
    let payload = consume_payload(&root, token, &answer_facts(&plan, n), MISMATCH)
        .map_err(Fail::failed)?;
    let answer = payload
        .as_deref()
        .and_then(AnswerRef::from_json)
        .filter(|a| a.n == n)
        .ok_or_else(|| Fail::failed(MISMATCH))?;
    if answer_used(&root, &answer.id, n) {
        return Err(Fail::failed(format!(
            "question {n} is already recorded; run the command again without --answer"
        )));
    }
    let record = check_ledger_with(&root, kind, &plan.key, note, None, Some(&answer))
        .map_err(Fail::refused)?;
    append_all(&root.join(LEDGER), &[record.line]).map_err(Fail::refused)?;
    say!("recorded: {kind} for {}", plan.key);
    Ok(())
}

/// The number of a ticket key and its prefix, for ordering: `ABC-12` is `(12, "ABC")`.
fn key_order(key: &str) -> (u64, String) {
    match key.rsplit_once('-') {
        Some((prefix, n)) => (n.parse().unwrap_or(0), prefix.to_string()),
        None => (0, key.to_string()),
    }
}

/// `stapel ledger rules [--last N]` (STP-38 AC-8): the counted findings per rule and ticket.
pub fn rules(last: Option<&str>) -> Result<(), Fail> {
    use stapel_core::triage::state_of;
    use std::collections::BTreeMap;
    let last = match last {
        None => 5,
        Some(text) => match text.parse::<u32>() {
            Ok(n) if n >= 1 => n as usize,
            _ => return Err(Fail::refused("--last: must be a whole number of 1 or more")),
        },
    };
    let (root, _config) = repo::open().map_err(Fail::failed)?;
    let rules_file = stapel_core::process_rules::load(&root).map_err(Fail::refused)?;
    const FREE: &str = "(free text)";
    // Per ticket with findings: the counts per rule.
    let mut tickets: Vec<(String, BTreeMap<String, u64>)> = Vec::new();
    let mut skipped = 0;
    for (key, dir) in crate::tokens::ticket_folders(&root) {
        let Ok(text) = std::fs::read_to_string(dir.join("findings.jsonl")) else {
            continue;
        };
        let mut records = Vec::new();
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            match serde_json::from_str::<serde_json::Value>(line) {
                Ok(serde_json::Value::Object(m)) => records.push(m),
                _ => skipped += 1,
            }
        }
        let mut counts: BTreeMap<String, u64> = BTreeMap::new();
        let mut seen: Vec<&str> = Vec::new();
        for m in records.iter().filter(|m| !m.contains_key("kind")) {
            let Some(id) = m.get("id").and_then(|v| v.as_str()) else {
                continue;
            };
            if seen.contains(&id) {
                continue;
            }
            seen.push(id);
            let rule = match m.get("rule").and_then(|v| v.as_str()).map(str::trim) {
                Some(r) if !r.is_empty() => r.to_string(),
                _ => "none".to_string(),
            };
            // With a Rules file: an id, `none` or all other text as one row.
            let rule = match &rules_file {
                Some(file) if rule != "none" && !file.iter().any(|r| r.id == rule) => {
                    FREE.to_string()
                }
                _ => rule,
            };
            let state = state_of(&records, id);
            let inside = state
                .finding
                .as_ref()
                .is_some_and(|f| f.get("promise").and_then(|v| v.as_str()) == Some("inside"));
            let counted = inside
                && matches!(state.severity.as_deref(), Some("HIGH" | "MEDIUM"))
                && state.verdict.as_deref() != Some("false")
                && state.fate.as_deref() != Some("no-change");
            *counts.entry(rule).or_insert(0) += u64::from(counted);
        }
        if !counts.is_empty() {
            tickets.push((key, counts));
        }
    }
    if skipped > 0 {
        warn!("notice: {skipped} lines of findings.jsonl skipped");
    }
    if tickets.is_empty() {
        say!("rules: no findings");
        return Ok(());
    }
    tickets.sort_by_key(|(k, _)| key_order(k));
    let total_of =
        |rule: &str| -> u64 { tickets.iter().map(|(_, c)| c.get(rule).copied().unwrap_or(0)).sum() };
    // The rows: the name and whether the row is a retired id.
    let mut rules: Vec<(String, bool)> = Vec::new();
    // With a Rules file: the newest three tickets with findings judge the quiet rows.
    let mut judged = true;
    let mut note = String::new();
    match &rules_file {
        None => {
            let mut names: Vec<&String> = tickets.iter().flat_map(|(_, c)| c.keys()).collect();
            names.sort();
            names.dedup();
            rules.extend(names.into_iter().map(|n| (n.clone(), false)));
        }
        Some(file) => {
            rules.extend(file.iter().filter(|r| !r.retired).map(|r| (r.id.clone(), false)));
            rules.extend(
                file.iter()
                    .filter(|r| r.retired && total_of(&r.id) > 0)
                    .map(|r| (r.id.clone(), true)),
            );
            rules.push(("none".to_string(), false));
            rules.push((FREE.to_string(), false));
            let newest = &tickets[tickets.len().saturating_sub(3)..];
            if tickets.len() < 3 {
                judged = false;
                note = "quiet: not judged, fewer than three tickets with findings".to_string();
            } else if let Some((key, _)) = newest
                .iter()
                .rev()
                .find(|(_, c)| c.get(FREE).copied().unwrap_or(0) > 0)
            {
                judged = false;
                note = format!("quiet: not judged, {key} has free-text rules");
            }
        }
    }
    let shown = &tickets[tickets.len().saturating_sub(last)..];
    let mut header = vec!["rule".to_string()];
    header.extend(shown.iter().map(|(k, _)| k.clone()));
    header.push("total".to_string());
    let mut rows = vec![header];
    for (rule, retired) in &rules {
        let cell = |c: &BTreeMap<String, u64>| c.get(rule).copied().unwrap_or(0);
        let mut row = vec![rule.clone()];
        row.extend(shown.iter().map(|(_, c)| cell(c).to_string()));
        row.push(total_of(rule).to_string());
        if rules_file.is_some() {
            if *retired {
                row.push("retired".to_string());
            } else if judged
                && rule != "none"
                && rule != FREE
                && tickets[tickets.len() - 3..].iter().all(|(_, c)| cell(c) == 0)
            {
                row.push("quiet".to_string());
            }
        } else if shown.len() >= 3
            && rule != "none"
            && shown[shown.len() - 3..].iter().all(|(_, c)| cell(c) == 0)
        {
            // Quiet: no count in any of the newest three columns (needs three columns).
            row.push("quiet".to_string());
        }
        rows.push(row);
    }
    let widths: Vec<usize> = (0..rows[0].len())
        .map(|i| rows.iter().map(|r| r[i].chars().count()).max().unwrap_or(0))
        .collect();
    let lines: Vec<String> = rows
        .iter()
        .map(|r| {
            r.iter()
                .enumerate()
                .map(|(i, c)| {
                    if i >= widths.len() {
                        return c.clone();
                    }
                    let pad = " ".repeat(widths[i] - c.chars().count());
                    if i == 0 {
                        format!("{c}{pad}")
                    } else {
                        format!("{pad}{c}")
                    }
                })
                .collect::<Vec<_>>()
                .join("  ")
        })
        .collect();
    say!("{}", lines.join("\n"));
    if !note.is_empty() {
        say!("{note}");
    }
    Ok(())
}
