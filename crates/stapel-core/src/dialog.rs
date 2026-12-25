//! The permission dialog for `stapel ok`, `stapel close`, `stapel ledger add --kind decision`
//! and `stapel tokens import-records` run by an agent (STP-2 AC-15, AC-16; STP-18
//! AC-9, AC-13; STP-19).
//!
//! The guard runs the same checks the command will run, so a "yes" does not end in a refusal,
//! issues a one-time grant, and asks Claude Code to show the person what they approve.

use crate::config::Config;
use crate::confirm::{Prepared, Target, prepare, prepare_waiting, target};
use crate::grant::{Facts, MAX_PAYLOAD, issue, issue_with};
use crate::guard::{Decision, Invocation, stapel_root};
use crate::hash::normal_form;
use crate::identity::user_name;
use crate::records::{
    AcceptPlan, AnswerRef, LedgerPlan, TokenRecord, TokensPlan, answer_used, plan_accept,
    plan_ledger, plan_ledger_with, plan_set, plan_tokens,
};
use crate::ticket::{find, parse};
use crate::tickets::{Status, resolve};
use std::path::Path;

/// Permission modes in which Claude Code shows the dialog for an `ask` answer.
pub const DIALOG_MODES: [&str; 4] = ["default", "acceptEdits", "auto", "plan"];

/// The permission dialog of `tokens import-records` shows at most this many records (STP-19).
pub const DIALOG_MAX_TOKEN_RECORDS: usize = 30;

pub fn ok_facts(p: &Prepared) -> Facts {
    Facts {
        key: p.key.clone(),
        action: "ok".into(),
        detail: p.section.clone(),
        hash: p.hash.clone(),
        dependencies: p
            .depends_on
            .iter()
            .map(|(id, hash)| format!("{id}={hash}"))
            .collect(),
    }
}

/// The grant facts of the key form: action `ok-key`, the waiting ids, their hashes and the
/// dependencies of every one (`id:dep=hash`), all in `stapel.toml` order (STP-17 AC-8), and the
/// item `page=<page hash>` or `page=missing` (STP-32 AC-8).
pub fn ok_key_facts(key: &str, waiting: &[Prepared], page: &str) -> Facts {
    Facts {
        key: key.into(),
        action: "ok-key".into(),
        detail: waiting
            .iter()
            .map(|p| p.section.as_str())
            .collect::<Vec<_>>()
            .join(","),
        hash: waiting
            .iter()
            .map(|p| p.hash.as_str())
            .collect::<Vec<_>>()
            .join(","),
        dependencies: waiting
            .iter()
            .flat_map(|p| {
                p.depends_on
                    .iter()
                    .map(|(dep, hash)| format!("{}:{dep}={hash}", p.section))
            })
            .chain(std::iter::once(format!("page={page}")))
            .collect(),
    }
}

pub fn close_facts(key: &str, reason: &str) -> Facts {
    Facts {
        key: key.into(),
        action: "close".into(),
        detail: reason.into(),
        hash: String::new(),
        dependencies: Vec::new(),
    }
}

/// The grant facts of a close with no dialog (STP-75 AC-14): the action `close-agent`.
pub fn close_agent_facts(key: &str, reason: &str) -> Facts {
    Facts {
        action: "close-agent".into(),
        ..close_facts(key, reason)
    }
}

/// The judgment of a close of an open ticket (STP-75 AC-14 to AC-16).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct CloseJudgment {
    /// The ticket is Settled, has no Open finding, and the project has `[check]`: no dialog is needed.
    pub quiet: bool,
    /// The Open findings as `<id> (<severity>, <fate>)`, in file order.
    pub open: Vec<String>,
    /// The step labels of the Confirmed Plan that the Plan has not, at the level `spec` (STP-75 AC-28).
    pub gone: Vec<String>,
    /// The ticket is Held at the level `spec`: the work left is judged for it (STP-75 AC-15).
    pub held: bool,
    /// The review folders of the Counted reviews that no reviewer agent read, at the level `spec`
    /// (STP-80 AC-24).
    pub unseen: Vec<String>,
}

/// The function that gives the action line of `stapel next KEY` without `next: `; the binary registers
/// it, because the facts of the history are gathered there. No function, or an error of it, means that
/// the ticket is not Finished.
pub static NEXT_ACTION: std::sync::OnceLock<fn(&Path, &str) -> Result<String, String>> =
    std::sync::OnceLock::new();

/// The work left on the ticket `key`: `None` when `stapel next` names the action `close` (the ticket is
/// Finished), else its action line, or `unknown` when it cannot be asked, so that the reason has
/// `work left: unknown` (STP-75 AC-15).
pub fn work_left(root: &Path, key: &str) -> Option<String> {
    match NEXT_ACTION.get().map(|f| f(root, key)) {
        Some(Ok(line)) if line.split_whitespace().next() == Some("close") => None,
        Some(Ok(line)) => Some(line),
        Some(Err(_)) | None => Some("unknown".into()),
    }
}

/// The records of `findings.jsonl` in `dir`, or `None` when the file exists and cannot be read, or has a
/// line that is no record: the quiet close does not trust such a file.
fn strict_records(dir: &Path) -> Option<Vec<serde_json::Map<String, serde_json::Value>>> {
    let entries = crate::journal::read(&dir.join("findings.jsonl")).ok()?;
    let mut out = Vec::new();
    for (_, entry) in entries {
        match entry {
            crate::journal::Entry::V1(m) | crate::journal::Entry::Legacy(m) => out.push(m),
            crate::journal::Entry::Problem(_) => return None,
        }
    }
    Some(out)
}

/// The Open findings of `records`: any stage but `dependency`, promise `inside`, current severity HIGH or
/// MEDIUM, verdict not `false`, current fate `open`, `intent_gap` or `defer`; as `<id> (<severity>, <fate>)`.
fn open_findings(records: &[serde_json::Map<String, serde_json::Value>]) -> Vec<String> {
    let text = |m: &serde_json::Map<String, serde_json::Value>, name: &str| {
        m.get(name).and_then(serde_json::Value::as_str).map(str::to_string)
    };
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for m in records.iter().filter(|m| !m.contains_key("kind")) {
        let Some(id) = text(m, "id") else { continue };
        if seen.contains(&id) {
            continue;
        }
        seen.push(id.clone());
        let state = crate::triage::state_of(records, &id);
        let (Some(finding), Some(severity), Some(fate)) =
            (&state.finding, state.severity.as_deref(), state.fate.as_deref())
        else {
            continue;
        };
        if text(finding, "stage").as_deref() != Some("dependency")
            && text(finding, "promise").as_deref() == Some("inside")
            && matches!(severity, "HIGH" | "MEDIUM")
            && state.verdict.as_deref() != Some("false")
            && matches!(fate, "open" | "intent_gap" | "defer")
        {
            out.push(format!("{id} ({severity}, {fate})"));
        }
    }
    out
}

/// The one judgment of a close: the dialog and `stapel close` both ask it.
pub fn judge_close(
    root: &Path,
    config: &Config,
    sections: &[crate::ticket::Section],
    state: &crate::state::State,
    dir: &Path,
) -> CloseJudgment {
    let Some(records) = strict_records(dir) else {
        return CloseJudgment::default();
    };
    let round = crate::contract::current_round(config, sections, state);
    let current = crate::triage::without_old_criteria(&records, round.as_ref());
    let open = open_findings(&current);
    let standing = crate::contract::standing(config, sections, state, &records);
    let settled = matches!(standing, crate::contract::Standing::Held { settled: true });
    let gone = if crate::contract::is_spec_level(config) {
        gone_steps(config, sections, state)
    } else {
        Vec::new()
    };
    let key = dir.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let criteria = round
        .as_ref()
        .filter(|r| crate::triage::has_criteria_record(&records, &r.id))
        .map(|r| r.id.as_str());
    let unseen = crate::seen::missing(root, config, key, criteria, &records);
    CloseJudgment {
        quiet: settled && open.is_empty() && gone.is_empty() && unseen.is_empty() && config.check.is_some(),
        open,
        gone,
        held: matches!(standing, crate::contract::Standing::Held { .. }),
        unseen,
    }
}

/// `<head>: <item>, …`: at most five items, then ` and <n> more`.
fn listed(head: &str, items: &[String]) -> String {
    let mut text = format!("{head}: {}", items[..items.len().min(5)].join(", "));
    if items.len() > 5 {
        text.push_str(&format!(" and {} more", items.len() - 5));
    }
    text
}

/// `open findings: <id> (<severity>, <fate>), …`: at most five, then ` and <n> more`.
fn open_findings_text(open: &[String]) -> String {
    listed("open findings", open)
}

/// `steps gone from the plan: <label>, …` (STP-75 AC-28).
fn gone_steps_text(gone: &[String]) -> String {
    listed("steps gone from the plan", gone)
}

/// The step labels of the Confirmed Plan that the current Plan has not, as the Plan shows them (`4`, not
/// `step 4`). No confirmation of the Plan, or one with no text, gives none (STP-75 AC-28).
fn gone_steps(config: &Config, sections: &[crate::ticket::Section], state: &crate::state::State) -> Vec<String> {
    let Some(def) = config.section("plan") else {
        return Vec::new();
    };
    let Some(confirmed) = crate::stage::latest(state, &def.id).and_then(|c| c.text.as_deref()) else {
        return Vec::new();
    };
    let current = match find(sections, &def.title) {
        crate::ticket::Lookup::Found(body) => crate::next::plan_steps(body),
        _ => Vec::new(),
    };
    let mut gone: Vec<String> = Vec::new();
    for label in crate::next::plan_steps(confirmed) {
        if !current.contains(&label) && !gone.contains(&label) {
            gone.push(label);
        }
    }
    gone.into_iter()
        .map(|l| l.strip_prefix("step ").unwrap_or(&l).to_string())
        .collect()
}

pub fn ask(
    inv: &Invocation,
    cwd: &Path,
    mode: Option<&str>,
    agent_id: Option<&str>,
    transcript: Option<&Path>,
) -> Decision {
    match prepare_ask(inv, cwd, mode, agent_id, transcript) {
        Ok(decision) => decision,
        Err(reason) => Decision::Deny(reason),
    }
}

fn prepare_ask(
    inv: &Invocation,
    cwd: &Path,
    mode: Option<&str>,
    agent_id: Option<&str>,
    transcript: Option<&Path>,
) -> Result<Decision, String> {
    // `findings import` needs no dialog (STP-23): the command records who imported.
    if inv.action == "findings import" {
        return Ok(Decision::Allow);
    }
    // So does a `finding` or `catches` ledger record (STP-23): exactly one `--kind` with that value.
    if inv.action == "ledger add" && has_plain_record_kind(&inv.args) {
        return Ok(Decision::Allow);
    }
    if crate::identity::in_agent_tool_shell() {
        return Err(format!(
            "this hook call comes from an agent's shell ({} is set), not from Claude Code's hook \
             runner; only Claude Code asks the person",
            crate::identity::TOOL_SHELL_MARKER
        ));
    }
    let mode = mode.unwrap_or("");
    if !DIALOG_MODES.contains(&mode) {
        return Err(format!(
            "stapel {} needs the permission dialog, which Claude Code does not show in permission \
             mode \"{mode}\"; switch to one of: {}",
            inv.action,
            DIALOG_MODES.join(", ")
        ));
    }
    let root = stapel_root(cwd).ok_or("not inside a stapel repository")?;
    if inv.action == "trust" {
        return prepare_trust(inv, &root);
    }
    if inv.action == "pyramid accept" || inv.action == "pyramid set" {
        let path = root.join(".stapel/stapel.toml");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Config::parse_at(&text, &root).map_err(|e| format!(".stapel/stapel.toml: {e}"))?;
        if inv.action == "pyramid set" {
            return prepare_set(inv, &root);
        }
        return prepare_accept(inv, &root);
    }
    if inv.action == "ledger add" || inv.action == "tokens import-records" {
        // The command reads the configuration first (`repo::open`); so does the dialog, with the
        // same reasons.
        let path = root.join(".stapel/stapel.toml");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Config::parse_at(&text, &root).map_err(|e| format!(".stapel/stapel.toml: {e}"))?;
        let answering = Answering {
            agent: agent_id.is_some_and(|id| !id.is_empty()),
            transcript,
        };
        return prepare_records(inv, cwd, &root, &answering);
    }
    let text = std::fs::read_to_string(root.join(".stapel/stapel.toml"))
        .map_err(|e| format!(".stapel/stapel.toml: {e}"))?;
    let config = Config::parse_at(&text, &root).map_err(|e| format!(".stapel/stapel.toml: {e}"))?;
    user_name(&root)?;

    let (facts, reason, tail) = if inv.action == "ok" {
        let positional = only_positional(inv)?;
        let (key, section) = match positional.as_slice() {
            [arg] => match target(&root, &config, arg)? {
                Target::Key(key) => {
                    let waiting = prepare_waiting(&root, &config, &key)?;
                    let folder = match waiting.first() {
                        Some(p) => p.key.clone(),
                        None => resolve(&root, Some(&key))?.key,
                    };
                    if waiting.is_empty() {
                        return Err(format!("nothing to confirm: {folder}"));
                    }
                    let fresh = crate::page::page_text(&config, &waiting);
                    let page_path = format!(".stapel/tickets/{folder}/page.md");
                    match std::fs::read(root.join(&page_path)) {
                        Err(_) => {
                            return Err(format!(
                                "the page of {folder} is missing; run stapel page {folder} and \
                                 read {page_path}"
                            ));
                        }
                        Ok(bytes) if bytes != fresh.as_bytes() => {
                            return Err(format!(
                                "the page of {folder} is stale; run stapel page {folder} and \
                                 read {page_path} again"
                            ));
                        }
                        Ok(_) => {}
                    }
                    let page = crate::page::page_hash(fresh.as_bytes());
                    let reason = crate::page::summary(
                        &config,
                        &folder,
                        &program(inv).join(" "),
                        &waiting,
                    );
                    let tail = format!("ok {}", quote(&folder));
                    let facts = ok_key_facts(&folder, &waiting, &page);
                    return finish(inv, &root, facts, reason, tail);
                }
                Target::Section(section) => (None, section),
            },
            [key, section] => (Some(key.as_str()), section.clone()),
            _ => return Err("usage: stapel ok [KEY] <section>".into()),
        };
        let section = section.as_str();
        let p = prepare(&root, &config, key, section)?;
        let reason = format!(
            "stapel: confirm section `{}` of {} — {}…, {}, {}; runs: {}. Answer Yes or No; do \
             not choose \"don't ask again\".",
            p.section,
            p.key,
            &p.hash[..p.hash.len().min("sha256:".len() + 12)],
            lines(&p.text),
            against_head(&root, &config, &p),
            program(inv).join(" ")
        );
        let tail = format!("ok {} {}", quote(&p.key), quote(&p.section));
        (ok_facts(&p), reason, tail)
    } else {
        let (key, reason_text) = close_args(inv)?;
        crate::tickets::match_branch(&root, key.as_deref())?;
        let ticket = resolve(&root, key.as_deref())?;
        let Status::Open(state) = &ticket.status else {
            return Err(format!("ticket {} is not open", ticket.key));
        };
        let text = std::fs::read_to_string(ticket.dir.join("ticket.md"))
            .map_err(|e| format!("{}: ticket.md: {e}", ticket.key))?;
        let sections = parse(&text);
        if let Some(r) =
            crate::stage::close_refusal(&config, &sections, state, &ticket.key, &ticket.dir)
        {
            return Err(r);
        }
        // The refusal of `stapel close` over `findings.jsonl` comes before the dialog and any grant.
        crate::close_ledger::findings_records(&ticket.dir, &ticket.key)?;
        let judged = judge_close(&root, &config, &sections, state, &ticket.dir);
        let check = crate::checkstate::current(&root, &config, &ticket.dir);
        let open = if crate::contract::is_spec_level(&config) && !judged.open.is_empty() {
            format!("{}; ", open_findings_text(&judged.open))
        } else {
            String::new()
        };
        let open = if !judged.gone.is_empty() {
            format!("{open}{}; ", gone_steps_text(&judged.gone))
        } else {
            open
        };
        let open = if !judged.unseen.is_empty() {
            format!("{open}no reviewer agent read the pack of {}; ", judged.unseen.join(", "))
        } else {
            open
        };
        // The work left, asked of `stapel next` before the grant is written (STP-75 AC-15).
        // Only with a current pass of `head` or `full`: without one the reason names the check.
        let passing = matches!(&check, crate::checkstate::CheckLine::Pass(_, level) if level != "steps");
        let left = if crate::contract::is_spec_level(&config) && judged.held && passing {
            work_left(&root, &ticket.key)
        } else {
            None
        };
        let open = match &left {
            Some(action) => format!("{open}work left: {action}; "),
            None => open,
        };
        let reason = format!(
            "stapel: close ticket {} with the reason \"{reason_text}\"; its confirmations stop \
             permitting code writes; {check}; {open}runs: {}. Answer Yes or No; do not choose \
             \"don't ask again\".",
            ticket.key,
            program(inv).join(" ")
        );
        let tail = format!(
            "close {} {}",
            quote(&ticket.key),
            quote(&format!("--reason={reason_text}"))
        );
        if judged.quiet && passing && left.is_none() && agent_id.is_none_or(str::is_empty) {
            let facts = close_agent_facts(&ticket.key, &reason_text);
            return finish_quiet(inv, &root, facts, tail);
        }
        (close_facts(&ticket.key, &reason_text), reason, tail)
    };
    finish(inv, &root, facts, reason, tail)
}

/// The grant facts of `tokens import-records`: the ids, and the records hash.
pub fn tokens_facts(plan: &TokensPlan) -> Facts {
    Facts {
        key: plan.key.clone(),
        action: "tokens-import-records".into(),
        detail: plan.tokens.ids.join(","),
        hash: plan.tokens.hash.clone(),
        dependencies: Vec::new(),
    }
}

/// One record in the dialog of `tokens import-records`.
fn token_entry(r: &TokenRecord) -> String {
    let count = |n: Option<u64>| n.map_or("—".to_string(), |n| n.to_string());
    let counts = if r.source == "measured" {
        format!(
            "input {} output {} cache read {} cache write {}",
            count(r.counts[0]),
            count(r.counts[1]),
            count(r.counts[2]),
            count(r.counts[3])
        )
    } else {
        format!("estimate {}", count(r.estimate))
    };
    format!(
        "{} {} {} {} {counts} step {} note {}",
        r.id,
        shown(&r.role, 40),
        shown(&r.model, 40),
        r.source,
        r.step.as_deref().map_or("—".to_string(), |s| shown(s, 40)),
        r.note.as_deref().map_or("—".to_string(), |s| shown(s, 40)),
    )
}

/// The grant facts of `ledger add`: the kind, and the hash of kind, ticket and note.
pub fn ledger_facts(plan: &LedgerPlan) -> Facts {
    Facts {
        key: plan.key.clone(),
        action: "ledger-add".into(),
        detail: plan.kind.clone(),
        hash: plan.record.hash.clone(),
        dependencies: Vec::new(),
    }
}

/// The grant facts of `ledger add --answer N`: the kind and the number, and the hash of kind, ticket
/// and note; the answer itself is the payload of the grant (STP-76).
pub fn answer_facts(plan: &LedgerPlan, n: u32) -> Facts {
    Facts {
        key: plan.key.clone(),
        action: "ledger-answer".into(),
        detail: format!("{}:{n}", plan.kind),
        hash: plan.record.hash.clone(),
        dependencies: Vec::new(),
    }
}

/// What the guard knows about the person's answers when it judges `ledger add --answer`.
struct Answering<'a> {
    /// A subagent runs the command.
    agent: bool,
    /// The `transcript_path` of the hook payload.
    transcript: Option<&'a Path>,
}

/// What the guard made of `ledger add --kind decision --answer N`.
enum Answered {
    /// The answer permits the record: the command runs with no dialog.
    Permitted(Decision),
    /// The answer does not permit it, for this reason: the dialog of today comes.
    Unmet(String),
}

/// The judgment of `ledger add --kind decision --answer N`: the command runs with no dialog when the
/// answer permits it, else the reason why it does not (STP-76).
fn answer_decision(
    inv: &Invocation,
    root: &Path,
    answering: &Answering,
    (kind, note, key, n): (&str, &str, Option<&str>, &str),
) -> Result<Answered, String> {
    use crate::answer::{BAD_NUMBER, NoAnswer, ONLY_DECISION, answer_number};
    if kind != "decision" {
        return Err(ONLY_DECISION.into());
    }
    let n = answer_number(n).ok_or(BAD_NUMBER)?;
    let unmet = |reason: String| Ok(Answered::Unmet(reason));
    if answering.agent {
        return unmet("a subagent runs it".into());
    }
    let Some(path) = answering.transcript else {
        return unmet(NoAnswer::Unreadable.to_string());
    };
    let record = match crate::answer::newest_answer(path) {
        Ok(record) => record,
        Err(e) => return unmet(e.to_string()),
    };
    let Some(question) = record.questions.get(n as usize - 1) else {
        return unmet(format!("question {n} does not exist"));
    };
    let Some(answer) = question.chosen.clone() else {
        return unmet(format!(
            "question {n} was answered in the person's own words: {}",
            question.answer.as_deref().unwrap_or("")
        ));
    };
    let ticket = crate::records::journal_ticket(root, key)?;
    if !crate::answer::names_ticket(&question.question, &ticket.key) {
        return unmet(format!("question {n} does not name {}", ticket.key));
    }
    if crate::answer::declines(&answer) {
        return unmet(format!("the answer declines: {answer}"));
    }
    if matches!(ticket.status, Status::Closed(_)) {
        return unmet(format!("{} is closed", ticket.key));
    }
    if answer_used(root, &record.id, n) {
        return unmet(format!("question {n} is already recorded"));
    }
    let answer = AnswerRef {
        id: record.id.clone(),
        n,
        question: question.question.clone(),
        answer,
    };
    let object = answer.json();
    if object.len() > MAX_PAYLOAD {
        return unmet("the answer is longer than 16 KiB".into());
    }
    let plan = plan_ledger_with(root, kind, note, key, None, Some(&answer))?;
    let tail = format!(
        "ledger add --kind {} --answer {n} --note {} {}",
        quote(&plan.kind),
        quote(&plan.note),
        quote(&plan.key)
    );
    finish_quiet_with(inv, root, answer_facts(&plan, n), tail, Some(&object)).map(Answered::Permitted)
}

/// The grant facts of `pyramid accept`: the check run, and the hash of run, worse levels and reason.
pub fn accept_facts(plan: &AcceptPlan) -> Facts {
    Facts {
        key: plan.key.clone(),
        action: "pyramid-accept".into(),
        detail: plan.run.clone(),
        hash: plan.hash.clone(),
        dependencies: Vec::new(),
    }
}

/// The grant facts of `pyramid set`: the target form, and the hash of the decision record (kind, key
/// and note, which holds the target and the reason).
pub fn set_facts(plan: &crate::records::SetPlan) -> Facts {
    Facts {
        key: plan.key.clone(),
        action: "pyramid-set".into(),
        detail: plan.form.clone(),
        hash: plan.record.hash.clone(),
        dependencies: Vec::new(),
    }
}

/// The proposal of `pyramid set`: the kind, the tolerance and the ranges per level.
pub type SetProposal = (String, i64, Vec<(String, i64, i64)>);

/// The function that makes the proposal of a project for `--kind` or the detected kind; the binary
/// registers it, because the signals and the rule file are read there.
pub static SET_PROPOSER: std::sync::OnceLock<fn(&Path, Option<&str>) -> Result<SetProposal, String>> =
    std::sync::OnceLock::new();

/// The dialog of `pyramid set`: the same checks as the command, then the grant.
fn prepare_set(inv: &Invocation, root: &Path) -> Result<Decision, String> {
    const USAGE: &str = "usage: stapel pyramid set [--kind K] --reason TEXT";
    let (mut reason, mut kind) = (None, None);
    let mut it = inv.args.iter();
    while let Some(a) = it.next() {
        if a == "--reason" {
            reason = it.next().cloned();
        } else if let Some(v) = a.strip_prefix("--reason=") {
            reason = Some(v.to_string());
        } else if a == "--kind" {
            kind = it.next().cloned();
        } else if let Some(v) = a.strip_prefix("--kind=") {
            kind = Some(v.to_string());
        } else if a.starts_with('-') {
            return Err(format!("unexpected option {a} for stapel pyramid set"));
        } else {
            return Err(USAGE.into());
        }
    }
    let Some(reason) = reason else {
        return Err(USAGE.into());
    };
    let proposer = SET_PROPOSER
        .get()
        .ok_or("no proposal of the pyramid target is available here")?;
    let (kind, tolerance, ranges) = proposer(root, kind.as_deref())?;
    let plan = plan_set(root, &reason, tolerance, &ranges)?;
    let program = program(inv).join(" ");
    let text = format!(
        "stapel: set the pyramid target of {}: kind {kind}, {}; reason: {}; runs: {program}. \
         Answer Yes or No; do not choose \"don't ask again\".",
        plan.key,
        plan.form,
        shown(&plan.reason, 200),
    );
    let tail = format!(
        "pyramid set --kind {} --reason {}",
        quote(&kind),
        quote(&plan.reason)
    );
    finish(inv, root, set_facts(&plan), text, tail)
}

/// The dialog of `stapel trust` (STP-80 AC-19, AC-20): the reason has every line of the Commands as
/// Shown; a list of more than 4000 characters is denied; the grant is bound to the hash of the list.
fn prepare_trust(inv: &Invocation, root: &Path) -> Result<Decision, String> {
    use crate::trust;
    if let Some(arg) = inv.args.first() {
        return Err(format!("unexpected argument {arg} for stapel trust"));
    }
    let path = root.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let config = Config::parse_at(&text, root).map_err(|e| format!(".stapel/stapel.toml: {e}"))?;
    let commands = trust::commands(&config);
    if commands.is_empty() {
        return Err("nothing to trust: .stapel/stapel.toml names no commands".into());
    }
    let lines = trust::shown(&commands);
    if lines.iter().map(|l| l.chars().count()).sum::<usize>() > trust::DIALOG_MAX_CHARS {
        return Err(trust::TOO_LONG.into());
    }
    let reason = format!(
        "stapel: trust these {} commands of .stapel/stapel.toml in this clone; stapel then runs them \
         with no question until one changes:\n{}\nAnswer Yes or No; do not choose \"don't ask again\".",
        commands.len(),
        lines.join("\n")
    );
    finish(inv, root, trust::facts(&commands), reason, "trust".into())
}

/// The dialog of `pyramid accept`: the same checks as the command, then the grant.
fn prepare_accept(inv: &Invocation, root: &Path) -> Result<Decision, String> {
    const USAGE: &str = "usage: stapel pyramid accept [KEY] --reason TEXT";
    let (mut reason, mut key) = (None, None);
    let mut it = inv.args.iter();
    while let Some(a) = it.next() {
        if a == "--reason" {
            reason = it.next().cloned();
        } else if let Some(v) = a.strip_prefix("--reason=") {
            reason = Some(v.to_string());
        } else if a.starts_with('-') {
            return Err(format!("unexpected option {a} for stapel pyramid accept"));
        } else if key.is_none() {
            key = Some(a.as_str());
        } else {
            return Err(USAGE.into());
        }
    }
    let Some(reason) = reason else {
        return Err(USAGE.into());
    };
    let plan = plan_accept(root, key, &reason)?;
    let program = program(inv).join(" ");
    let text = format!(
        "stapel: accept the pyramid of {}{}: check {}, worse levels: {}; reason: {}; runs: \
         {program}. Answer Yes or No; do not choose \"don't ask again\".",
        plan.key,
        if plan.closed { " (closed)" } else { "" },
        plan.run,
        plan.worse.join(", "),
        shown(&plan.reason, 200),
    );
    let tail = format!(
        "pyramid accept {} --reason {}",
        quote(&plan.key),
        quote(&plan.reason)
    );
    finish(inv, root, accept_facts(&plan), text, tail)
}

/// `text` with every control character shown as one space, cut to `max` characters and ended by
/// `…` when it was longer.
fn shown(text: &str, max: usize) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if flat.chars().count() > max {
        format!("{}…", flat.chars().take(max).collect::<String>())
    } else {
        flat
    }
}

/// Whether the words of `ledger add` hold exactly one `--kind` (as `--kind X` or `--kind=X`) and
/// its value is `finding` or `catches`.
fn has_plain_record_kind(args: &[String]) -> bool {
    let mut kinds = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--kind" {
            kinds.push(it.next().map(String::as_str));
        } else if let Some(v) = a.strip_prefix("--kind=") {
            kinds.push(Some(v));
        }
    }
    matches!(kinds.as_slice(), [Some("finding" | "catches")])
}

/// The dialog of `ledger add` (a decision) and `tokens import-records`: the same checks as
/// the command, then the grant over the records.
fn prepare_records(
    inv: &Invocation,
    cwd: &Path,
    root: &Path,
    answering: &Answering,
) -> Result<Decision, String> {
    let program = program(inv).join(" ");
    let (facts, reason, tail) = if inv.action == "tokens import-records" {
        let mut positional = Vec::new();
        for a in &inv.args {
            if a.starts_with('-') && a != "-" {
                return Err(format!(
                    "unexpected option {a} for stapel tokens import-records"
                ));
            }
            positional.push(a.as_str());
        }
        let (file, key) = match positional.as_slice() {
            [file] => (*file, None),
            [file, key] => (*file, Some(*key)),
            _ => return Err("usage: stapel tokens import-records FILE [KEY]".into()),
        };
        let plan = plan_tokens(root, cwd, file, key)?;
        let records = &plan.tokens.records;
        if records.len() > DIALOG_MAX_TOKEN_RECORDS {
            return Err(format!(
                "the permission dialog shows at most {DIALOG_MAX_TOKEN_RECORDS} token records; \
                 split the file into parts of at most {DIALOG_MAX_TOKEN_RECORDS} records"
            ));
        }
        let measured = |pick: fn(&TokenRecord) -> Option<u64>| -> u64 {
            records
                .iter()
                .filter(|r| r.source == "measured")
                .filter_map(pick)
                .sum()
        };
        let estimate: u64 = records
            .iter()
            .filter(|r| r.source == "estimate")
            .filter_map(|r| r.estimate)
            .sum();
        let reason = format!(
            "stapel: import {} token records from {} into {}{}: measured input {}, output {}, \
             cache read {}, cache write {}; estimate {estimate} | {}; runs: {program}. Answer \
             Yes or No; do not choose \"don't ask again\".",
            records.len(),
            shown(&plan.base_name, usize::MAX),
            plan.key,
            if plan.closed { " (closed)" } else { "" },
            measured(|r| r.counts[0]),
            measured(|r| r.counts[1]),
            measured(|r| r.counts[2]),
            measured(|r| r.counts[3]),
            records
                .iter()
                .map(token_entry)
                .collect::<Vec<_>>()
                .join(" | "),
        );
        let tail = format!("tokens import-records {} {}", quote(file), quote(&plan.key));
        (tokens_facts(&plan), reason, tail)
    } else {
        let (mut kind, mut note, mut key, mut answer) = (None, None, None, None);
        let mut it = inv.args.iter();
        while let Some(a) = it.next() {
            if a == "--kind" {
                kind = it.next().cloned();
            } else if let Some(v) = a.strip_prefix("--kind=") {
                kind = Some(v.to_string());
            } else if a == "--answer" {
                answer = Some(it.next().cloned().unwrap_or_default());
            } else if let Some(v) = a.strip_prefix("--answer=") {
                answer = Some(v.to_string());
            } else if a == "--note" {
                note = it.next().cloned();
            } else if let Some(v) = a.strip_prefix("--note=") {
                note = Some(v.to_string());
            } else if a.starts_with('-') {
                return Err(format!("unexpected option {a} for stapel ledger add"));
            } else if key.is_none() {
                key = Some(a.as_str());
            } else {
                return Err("usage: stapel ledger add --kind KIND --note TEXT [KEY]".into());
            }
        }
        let (Some(kind), Some(note)) = (kind, note) else {
            return Err("usage: stapel ledger add --kind KIND --note TEXT [KEY]".into());
        };
        let mut unmet = None;
        if let Some(n) = &answer {
            match answer_decision(inv, root, answering, (&kind, &note, key, n))? {
                Answered::Permitted(decision) => return Ok(decision),
                Answered::Unmet(why) => unmet = Some(why),
            }
        }
        let plan = plan_ledger(root, &kind, &note, key, None)?;
        let mut reason = format!(
            "stapel: add a ledger record for {}{}: {}: {}; runs: {program}. Answer Yes or No; do \
             not choose \"don't ask again\".",
            plan.key,
            if plan.closed { " (closed)" } else { "" },
            plan.kind,
            shown(&plan.note, 200),
        );
        if let Some(why) = unmet {
            reason.push_str(&format!("; the answer does not permit it: {why}"));
        }
        let tail = format!(
            "ledger add --kind {} --note {} {}",
            quote(&plan.kind),
            quote(&plan.note),
            quote(&plan.key)
        );
        (ledger_facts(&plan), reason, tail)
    };
    finish(inv, root, facts, reason, tail)
}

/// The command without its grant; refuses when an allow rule would skip the dialog.
fn command_without_grant(inv: &Invocation, root: &Path, tail: &str) -> Result<String, String> {
    let command_without_grant = format!("{} {tail}", program(inv).join(" "));
    let command_without_grant = command_without_grant.trim_end().to_string();
    let with_placeholder = format!("{command_without_grant} --grant {}", "0".repeat(32));
    let rule =
        allow_rule(root, &command_without_grant).or_else(|| allow_rule(root, &with_placeholder));
    if let Some(rule) = rule {
        return Err(format!(
            "the permission allow rule \"{rule}\" would let stapel {} run without the dialog; \
             remove it from the Claude Code settings",
            inv.action
        ));
    }
    Ok(command_without_grant)
}

/// Refuses when an allow rule would skip the dialog; else issues the grant and asks.
fn finish(
    inv: &Invocation,
    root: &Path,
    facts: Facts,
    reason: String,
    tail: String,
) -> Result<Decision, String> {
    let command_without_grant = command_without_grant(inv, root, &tail)?;
    let token = issue(root, &facts)?;
    Ok(Decision::Ask {
        reason,
        command: format!("{command_without_grant} --grant {token}"),
    })
}

/// As `finish`, with no dialog: the call runs with the command that carries the grant (STP-75 AC-14).
fn finish_quiet(
    inv: &Invocation,
    root: &Path,
    facts: Facts,
    tail: String,
) -> Result<Decision, String> {
    finish_quiet_with(inv, root, facts, tail, None)
}

/// As `finish_quiet`, and the grant carries `payload`.
fn finish_quiet_with(
    inv: &Invocation,
    root: &Path,
    facts: Facts,
    tail: String,
    payload: Option<&str>,
) -> Result<Decision, String> {
    let command_without_grant = command_without_grant(inv, root, &tail)?;
    let token = issue_with(root, &facts, payload)?;
    Ok(Decision::AllowAs(format!("{command_without_grant} --grant {token}")))
}

fn only_positional(inv: &Invocation) -> Result<Vec<String>, String> {
    if let Some(flag) = inv.args.iter().find(|a| a.starts_with('-')) {
        return Err(format!(
            "unexpected option {flag} for stapel {}",
            inv.action
        ));
    }
    Ok(inv.args.clone())
}

fn close_args(inv: &Invocation) -> Result<(Option<String>, String), String> {
    let mut key = None;
    let mut reason = None;
    let mut it = inv.args.iter();
    while let Some(a) = it.next() {
        if a == "--reason" {
            reason = it.next().cloned();
        } else if let Some(v) = a.strip_prefix("--reason=") {
            reason = Some(v.to_string());
        } else if a.starts_with('-') {
            return Err(format!("unexpected option {a} for stapel close"));
        } else if key.is_none() {
            key = Some(a.clone());
        } else {
            return Err("usage: stapel close [KEY] --reason <text>".into());
        }
    }
    let reason = reason.map(|r| r.trim().to_string()).unwrap_or_default();
    if reason.is_empty() {
        return Err("a closing reason is required: --reason \"<why the ticket is done>\"".into());
    }
    Ok((key, reason))
}

fn lines(text: &str) -> String {
    match text.lines().count() {
        1 => "1 line".into(),
        n => format!("{n} lines"),
    }
}

/// `same as HEAD`, `differs from HEAD (+a -b lines)` or `not in HEAD`.
fn against_head(root: &Path, config: &Config, p: &Prepared) -> String {
    let rel = p
        .dir
        .strip_prefix(root)
        .map(|d| d.join("ticket.md"))
        .unwrap_or_default();
    let out = std::process::Command::new("git")
        .arg("show")
        .arg(format!("HEAD:{}", rel.display()))
        .current_dir(root)
        .output();
    let Some(out) = out.ok().filter(|o| o.status.success()) else {
        return "not in HEAD".into();
    };
    let head = String::from_utf8_lossy(&out.stdout).into_owned();
    let title = &config.section(&p.section).expect("validated").title;
    let Some(old) = find(&parse(&head), title).found().map(normal_form) else {
        return "not in HEAD".into();
    };
    if old == p.text {
        return "same as HEAD".into();
    }
    let diff = similar::TextDiff::from_lines(&old, &p.text);
    let (mut added, mut removed) = (0, 0);
    for change in diff.iter_all_changes() {
        match change.tag() {
            similar::ChangeTag::Insert => added += 1,
            similar::ChangeTag::Delete => removed += 1,
            similar::ChangeTag::Equal => {}
        }
    }
    format!("differs from HEAD (+{added} -{removed} lines)")
}

/// A word for `sh`: unchanged when it is plain, else single-quoted.
fn quote(word: &str) -> String {
    let plain = !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_./:=@%+-".contains(c));
    if plain {
        word.to_string()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

/// The program words of the replaced command: the installed `stapel` (the build that ran these
/// checks), or the `cargo run ... --` form as written.
fn program(inv: &Invocation) -> Vec<String> {
    let first = inv.program.first().map(String::as_str).unwrap_or("stapel");
    if first.rsplit('/').next() == Some("stapel") {
        vec!["stapel".into()]
    } else {
        inv.program.iter().map(|w| quote(w)).collect()
    }
}

/// A Bash permission allow rule, in the project or user settings, that matches `command` and so
/// would let it run without the dialog. Rules follow Claude Code's forms: `Bash`, `Bash(*)`,
/// `Bash(prefix:*)`, and patterns with `*`.
fn allow_rule(root: &Path, command: &str) -> Option<String> {
    let mut files = vec![
        root.join(".claude/settings.json"),
        root.join(".claude/settings.local.json"),
    ];
    if let Some(home) = std::env::var_os("HOME").filter(|h| !h.is_empty()) {
        let home = std::path::PathBuf::from(home);
        files.push(home.join(".claude/settings.json"));
        files.push(home.join(".claude/settings.local.json"));
    }
    for file in files {
        let Some(text) = crate::stage::read_bounded(&file) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        for rule in v["permissions"]["allow"].as_array().into_iter().flatten() {
            let Some(rule) = rule.as_str() else { continue };
            if bash_rule_matches(rule.trim(), command) {
                return Some(rule.to_string());
            }
        }
    }
    None
}

fn bash_rule_matches(rule: &str, command: &str) -> bool {
    if rule == "Bash" {
        return true;
    }
    let Some(pattern) = rule.strip_prefix("Bash(").and_then(|r| r.strip_suffix(')')) else {
        return false;
    };
    let pattern = pattern.trim();
    if pattern.is_empty() || pattern == "*" {
        return true;
    }
    if let Some(prefix) = pattern.strip_suffix(":*") {
        return command == prefix || command.starts_with(&format!("{prefix} "));
    }
    glob(pattern, command)
}

/// `*` matches any run of characters; everything else matches itself.
fn glob(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == text;
    }
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !text.starts_with(first) || !text[first.len()..].ends_with(last) {
        return false;
    }
    let mut rest = &text[first.len()..text.len() - last.len()];
    for part in &parts[1..parts.len() - 1] {
        match rest.find(part) {
            Some(i) => rest = &rest[i + part.len()..],
            None => return false,
        }
    }
    true
}
