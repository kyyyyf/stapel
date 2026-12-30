//! Machine records that stapel appends for a person (STP-18): the checks of a findings file, the
//! lines to append and their hash. The CLI and the guard's dialog call the same functions, so the
//! dialog refuses what the command refuses.

use crate::journal::{self, Entry, MAX_LINE};
use crate::tickets::{Status, Ticket, resolve};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// A findings file has at most this many records.
pub const MAX_RECORDS: usize = 100;
/// A findings file is at most this many bytes.
pub const MAX_BYTES: u64 = 256 * 1024;

pub const STAGES: [&str; 4] = ["spec-review", "step-drift", "code-review", "after-close"];
const ROLES: [&str; 7] = [
    "external",
    "drift",
    "reviewer",
    "fresh-code",
    "builder",
    "orchestrator",
    "human",
];
const SEVERITIES: [&str; 3] = ["HIGH", "MEDIUM", "LOW"];
const PROMISES: [&str; 2] = ["inside", "outside"];
const CATCHABLE: [&str; 4] = ["spec", "design", "test-plan", "code"];
/// The fate list of a finding.
pub const FATES: [&str; 6] = ["open", "patch", "bad_plan", "intent_gap", "defer", "no-change"];
/// The verdict list of a triage.
pub const VERDICTS: [&str; 5] = ["high", "medium", "low", "false", "maybe-false"];

/// The records of a findings file that passed every check.
#[derive(Debug)]
pub struct Findings {
    /// The exact lines the command appends, without newlines, in file order.
    pub lines: Vec<String>,
    /// The `id` of each record.
    pub ids: Vec<String>,
}

/// A ticket that accepts records: open or closed, not legacy or unreadable.
pub fn journal_ticket(root: &Path, key: Option<&str>) -> Result<Ticket, String> {
    let ticket = resolve(root, key)?;
    match &ticket.status {
        Status::Open(_) | Status::Closed(_) => Ok(ticket),
        Status::Legacy(_) => Err(format!(
            "ticket {} has a legacy (STP-1) state.json; its journal is kept by hand",
            ticket.key
        )),
        Status::Unreadable(reason) => Err(reason.clone()),
    }
}

/// The first 8 hex digits of the hash of the last confirmation of the section `spec`.
pub(crate) fn spec_hash8(state: &crate::state::State) -> Option<String> {
    let c = state.confirmations.iter().rfind(|c| c.section == "spec")?;
    let hex = c.hash.strip_prefix("sha256:").unwrap_or(&c.hash);
    Some(hex.chars().take(8).collect())
}

/// The current dependency rounds of `own` (STP-27 AC-21), one per earlier parallel ticket:
/// `<EARLIER>:<8 hex of the earlier spec hash>:<8 hex of the own spec hash>`.
pub fn dependency_rounds(root: &Path, own: &Ticket) -> Vec<String> {
    crate::depends::earlier_pairs(root, own)
        .into_iter()
        .map(|pair| pair.round)
        .collect()
}

/// The current Criteria round of `own` (STP-75), the round of the pack of `review start --stage criteria`:
/// `None` when the level is not `spec` or the Spec did not change since confirmed.
pub fn criteria_round_now(root: &Path, own: &Ticket) -> Option<crate::contract::Round> {
    use crate::contract;
    use crate::ticket::parse;
    let Status::Open(state) = &own.status else {
        return None;
    };
    let text = std::fs::read_to_string(root.join(".stapel/stapel.toml")).ok()?;
    let config = crate::config::Config::parse_at(&text, root).ok()?;
    if !contract::is_spec_level(&config) {
        return None;
    }
    let ticket_text = crate::ticket::read(&own.dir.join("ticket.md")).ok()?;
    let sections = parse(&ticket_text);
    contract::current_round(&config, &sections, state)
}

/// The labels of the steps of the Plan of `own` at the `HEAD` of its checkout (STP-81 AC-19), as the Plan
/// shows them (`5`, `5a`); none when the ticket has no readable Plan.
fn plan_labels(own: &Ticket) -> Vec<String> {
    match own.plan_body_at_head() {
        Some(body) => crate::next::plan_steps(&body)
            .into_iter()
            .map(|l| l.strip_prefix("step ").unwrap_or(&l).to_string())
            .collect(),
        None => Vec::new(),
    }
}

/// A findings import that passed every check.
#[derive(Debug)]
pub struct FindingsPlan {
    pub key: String,
    pub closed: bool,
    pub target: PathBuf,
    pub findings: Findings,
}

/// The importer of a record: `{"by":"agent"|"person","user":<name>}` as JSON text.
pub fn importer_json(agent: bool, user: &str) -> String {
    format!(
        "{{\"by\":\"{}\",\"user\":{}}}",
        if agent { "agent" } else { "person" },
        serde_json::to_string(user).expect("a string is JSON")
    )
}

/// The importer of a record that `stapel` writes itself, with no agent and no person behind it: `by` and
/// `user` are both `stapel`.
pub const STAPEL_IMPORTER: &str = "{\"by\":\"stapel\",\"user\":\"stapel\"}";

/// `line` with `,"imported_by":<importer>` put before its last `}`, after trailing whitespace is
/// removed; the rest stays byte for byte. `None` when the line does not end in `}`.
pub fn with_importer(line: &str, importer: &str) -> Option<String> {
    let body = line.trim_end().strip_suffix('}')?;
    Some(format!("{body},\"imported_by\":{importer}}}"))
}

/// `line` with `,"<name>":<text as JSON>` put before its last `}`, as `with_importer` does. `None` when
/// the line does not end in `}`.
fn with_field(line: &str, name: &str, value: &str) -> Option<String> {
    let body = line.trim_end().strip_suffix('}')?;
    let value = serde_json::to_string(value).expect("a string is JSON");
    Some(format!("{body},\"{name}\":{value}}}"))
}

/// Every check of `findings import FILE [KEY]`; `base` is the directory that a relative `FILE`
/// is read from.
pub fn plan_findings(
    root: &Path,
    base: &Path,
    file: &str,
    key: Option<&str>,
    importer: &str,
) -> Result<FindingsPlan, String> {
    let ticket = journal_ticket(root, key)?;
    let text = read_input(root, base, file)?;
    plan_findings_text(root, ticket, file, &text, importer)
}

/// Every check of an import of `text`, the records of the ticket `ticket`; `file` is the name that the
/// refusals show. `plan_findings` reads `text` from its file and calls this; `stapel depends` calls it
/// with the record it writes itself.
pub fn plan_findings_text(
    root: &Path,
    ticket: Ticket,
    file: &str,
    text: &str,
    importer: &str,
) -> Result<FindingsPlan, String> {
    let target = ticket.dir.join("findings.jsonl");
    let label = format!(".stapel/tickets/{}/findings.jsonl", ticket.key);
    let rounds = dependency_rounds(root, &ticket);
    let criteria = criteria_round_now(root, &ticket);
    let rules = crate::process_rules::load(root)?;
    let plan = plan_labels(&ticket);
    let findings = check_findings(
        file,
        text,
        &ticket.key,
        &target,
        &label,
        importer,
        &rounds,
        &plan,
        criteria.as_ref(),
        rules.as_deref(),
    )?;
    Ok(FindingsPlan {
        closed: matches!(ticket.status, Status::Closed(_)),
        key: ticket.key,
        target,
        findings,
    })
}

/// The largest count one token record may carry (the rule of `tokens add`).
pub const MAX_COUNT: u64 = 1_000_000_000_000_000;

const COUNT_FIELDS: [&str; 5] = ["input", "output", "cache_read", "cache_write", "estimate"];
const TOKEN_FIELDS: [&str; 13] = [
    "v",
    "id",
    "ticket",
    "role",
    "model",
    "source",
    "input",
    "output",
    "cache_read",
    "cache_write",
    "estimate",
    "step",
    "note",
];
const SHORT_TEXT: &str = "must be a non-blank string of at most 256 bytes with no control character";

/// One token record of a file that passed the field rules (STP-19 AC-2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenRecord {
    pub id: String,
    pub role: String,
    pub model: String,
    /// `measured` or `estimate`.
    pub source: String,
    /// `input`, `output`, `cache_read`, `cache_write`; absent counts are `None`.
    pub counts: [Option<u64>; 4],
    pub estimate: Option<u64>,
    pub step: Option<String>,
    pub note: Option<String>,
}

/// The records of a token file that passed every check.
#[derive(Debug)]
pub struct Tokens {
    pub records: Vec<TokenRecord>,
    /// The `id` of each record.
    pub ids: Vec<String>,
    /// SHA-256 of the base name and `\n`, then each record line as read and `\n`, as lowercase hex.
    pub hash: String,
}

/// A token import that passed every check.
#[derive(Debug)]
pub struct TokensPlan {
    pub key: String,
    pub closed: bool,
    pub target: PathBuf,
    /// The last component of `FILE` as typed.
    pub base_name: String,
    pub tokens: Tokens,
}

impl TokensPlan {
    /// The exact lines to append, without newlines, in file order; `at` is the time of the run.
    pub fn lines(&self, at: &str) -> Vec<String> {
        let text = |s: &str| serde_json::to_string(s).expect("a string is JSON");
        self.tokens
            .records
            .iter()
            .map(|r| {
                let mut line = format!(
                    "{{\"v\":1,\"id\":{},\"at\":{},\"ticket\":{},\"role\":{},\"model\":{},\"source\":{}",
                    text(&r.id),
                    text(at),
                    text(&self.key),
                    text(&r.role),
                    text(&r.model),
                    text(&r.source)
                );
                let counts = r.counts.iter().chain([&r.estimate]);
                for (name, count) in COUNT_FIELDS.iter().zip(counts) {
                    if let Some(n) = count {
                        line.push_str(&format!(",\"{name}\":{n}"));
                    }
                }
                if let Some(step) = &r.step {
                    line.push_str(&format!(",\"step\":{}", text(step)));
                }
                if let Some(note) = &r.note {
                    line.push_str(&format!(",\"note\":{}", text(note)));
                }
                line.push_str(&format!(",\"imported_from\":{}}}", text(&self.base_name)));
                line
            })
            .collect()
    }
}

/// Every check of `tokens import-records FILE [KEY]`; `base` is the directory that a relative
/// `FILE` is read from.
pub fn plan_tokens(
    root: &Path,
    base: &Path,
    file: &str,
    key: Option<&str>,
) -> Result<TokensPlan, String> {
    let ticket = journal_ticket(root, key)?;
    let text = read_input(root, base, file)?;
    // `read_input` refused `.`, `..` and `/` already; a regular file has a base name.
    let base_name = Path::new(file)
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("{file}: not a regular file"))?
        .to_string();
    let target = ticket.dir.join("tokens.jsonl");
    let label = format!(".stapel/tickets/{}/tokens.jsonl", ticket.key);
    let tokens = check_tokens(file, &base_name, &text, &ticket.key, &target, &label)?;
    Ok(TokensPlan {
        closed: matches!(ticket.status, Status::Closed(_)),
        key: ticket.key,
        target,
        base_name,
        tokens,
    })
}

fn short_text_field(m: &Map<String, Value>, name: &str) -> Result<String, String> {
    match m.get(name) {
        None => Err(format!("{name}: missing")),
        Some(Value::String(s))
            if !s.trim().is_empty() && s.len() <= 256 && !s.chars().any(char::is_control) =>
        {
            Ok(s.clone())
        }
        Some(_) => Err(format!("{name}: {SHORT_TEXT}")),
    }
}

/// The first rule a token record breaks, as `<field>: <reason>`.
fn check_token_record(m: &Map<String, Value>, key: &str) -> Result<TokenRecord, String> {
    text_field(m, "id")?;
    let Some(Value::String(id)) = m.get("id") else {
        unreachable!("text_field needs a text id");
    };
    if id.chars().count() > 64 || id.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(
            "id: must be 1 to 64 characters with no whitespace or control character".into(),
        );
    }
    if let Some(ticket) = m.get("ticket")
        && ticket.as_str() != Some(key)
    {
        return Err(format!("ticket: must be {key}"));
    }
    let role = short_text_field(m, "role")?;
    let model = short_text_field(m, "model")?;
    let source = match m.get("source") {
        None => return Err("source: missing".into()),
        Some(Value::String(s)) if s == "measured" || s == "estimate" => s.clone(),
        Some(_) => return Err("source: must be one of measured, estimate".into()),
    };
    if source == "measured" {
        for name in ["input", "output"] {
            if !m.contains_key(name) {
                return Err(format!("{name}: missing"));
            }
        }
        if m.contains_key("estimate") {
            return Err("estimate: not allowed in a measured record".into());
        }
    } else {
        if !m.contains_key("estimate") {
            return Err("estimate: missing".into());
        }
        for name in ["input", "output", "cache_read", "cache_write"] {
            if m.contains_key(name) {
                return Err(format!("{name}: not allowed in an estimate record"));
            }
        }
    }
    let mut values = [None; 5];
    for (slot, name) in values.iter_mut().zip(COUNT_FIELDS) {
        if let Some(value) = m.get(name) {
            match value.as_u64() {
                Some(n) if n <= MAX_COUNT => *slot = Some(n),
                _ => {
                    return Err(format!(
                        "{name}: must be a whole number from 0 to 10^15"
                    ));
                }
            }
        }
    }
    let step = if m.contains_key("step") {
        Some(short_text_field(m, "step")?)
    } else {
        None
    };
    let note = match m.get("note") {
        None => None,
        Some(Value::String(s))
            if s.len() <= 4096 && !s.chars().any(|c| c.is_control() && c != '\n') =>
        {
            Some(s.clone())
        }
        Some(_) => {
            return Err(
                "note: must be a string of at most 4096 bytes with no control character but newline"
                    .into(),
            );
        }
    };
    if m.get("v").is_some_and(|v| v != 1) {
        return Err("v: must be 1".into());
    }
    // "First" follows line order: serde_json `preserve_order`, enabled by stapel-cli.
    if let Some(other) = m.keys().find(|k| !TOKEN_FIELDS.contains(&k.as_str())) {
        return Err(format!("{other}: not allowed in a token record"));
    }
    Ok(TokenRecord {
        id: id.clone(),
        role,
        model,
        source,
        counts: [values[0], values[1], values[2], values[3]],
        estimate: values[4],
        step,
        note,
    })
}

/// Checks the text of `file` against the token record rules and the target file. `file` is the name
/// as typed, `base_name` its last component, `key` the folder key of the ticket and `target` its
/// `tokens.jsonl`, shown as `target_label`. Reasons start with a place (`file:line` or a path).
pub fn check_tokens(
    file: &str,
    base_name: &str,
    text: &str,
    key: &str,
    target: &Path,
    target_label: &str,
) -> Result<Tokens, String> {
    let mut records: Vec<TokenRecord> = Vec::new();
    let mut numbers: Vec<usize> = Vec::new();
    let mut raws: Vec<&str> = Vec::new();
    let mut known: Vec<String> = Vec::new();
    // The target is read first as a set of ids; its own defects are reported after the records.
    let existing = journal::read(target)?;
    for (_, entry) in &existing {
        let map = match entry {
            Entry::V1(m) | Entry::Legacy(m) => m,
            Entry::Problem(_) => continue,
        };
        if let Some(Value::String(id)) = map.get("id") {
            known.push(id.clone());
        }
    }
    for (i, raw) in text.split('\n').enumerate() {
        let n = i + 1;
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if raw.trim().is_empty() {
            continue;
        }
        if raw.len() + 1 > MAX_LINE {
            return Err(format!("{file}:{n}: longer than 64 KiB"));
        }
        let map = match serde_json::from_str::<Value>(raw) {
            Ok(Value::Object(m)) => m,
            Ok(_) => return Err(format!("{file}:{n}: not a JSON object")),
            Err(e) => return Err(format!("{file}:{n}: not JSON: {e}")),
        };
        if records.len() == MAX_RECORDS {
            return Err(format!(
                "{file}:{n}: more than {MAX_RECORDS} records; split the file"
            ));
        }
        let record =
            check_token_record(&map, key).map_err(|reason| format!("{file}:{n}: {reason}"))?;
        if let Some(at) = records.iter().position(|r| r.id == record.id) {
            return Err(format!(
                "{file}:{n}: id {} repeats line {}",
                record.id, numbers[at]
            ));
        }
        if known.contains(&record.id) {
            return Err(format!(
                "{file}:{n}: id {} is already in {target_label}",
                record.id
            ));
        }
        numbers.push(n);
        raws.push(raw);
        records.push(record);
    }
    if records.is_empty() {
        return Err(format!("{file}: no records"));
    }
    for (n, entry) in &existing {
        if let Entry::Problem(reason) = entry
            && !journal::is_unknown_version(reason)
        {
            return Err(format!("{target_label}:{n}: {reason}"));
        }
    }
    let mut digest = Sha256::new();
    digest.update(base_name.as_bytes());
    digest.update(b"\n");
    for raw in raws {
        digest.update(raw.as_bytes());
        digest.update(b"\n");
    }
    let hash = digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok(Tokens {
        ids: records.iter().map(|r| r.id.clone()).collect(),
        records,
        hash,
    })
}

/// A ledger record that passed every check.
#[derive(Debug)]
pub struct LedgerPlan {
    pub key: String,
    pub closed: bool,
    pub kind: String,
    pub note: String,
    pub record: LedgerRecord,
}

/// Every check of `ledger add --kind KIND --note TEXT [KEY]`.
pub fn plan_ledger(
    root: &Path,
    kind: &str,
    note: &str,
    key: Option<&str>,
    importer: Option<&str>,
) -> Result<LedgerPlan, String> {
    plan_ledger_with(root, kind, note, key, importer, None)
}

/// As `plan_ledger`, with the answer that the record holds.
pub fn plan_ledger_with(
    root: &Path,
    kind: &str,
    note: &str,
    key: Option<&str>,
    importer: Option<&str>,
    answer: Option<&AnswerRef>,
) -> Result<LedgerPlan, String> {
    if kind == "decision" && note.starts_with("pyramid accepted:") {
        return Err(
            "a note that starts with `pyramid accepted:` is written only by `stapel pyramid accept`"
                .into(),
        );
    }
    let ticket = journal_ticket(root, key)?;
    let record = check_ledger_with(root, kind, &ticket.key, note, importer, answer)?;
    Ok(LedgerPlan {
        closed: matches!(ticket.status, Status::Closed(_)),
        key: ticket.key,
        kind: kind.to_string(),
        note: note.to_string(),
        record,
    })
}

/// What `stapel pyramid accept KEY --reason R` is asked to accept (STP-57 AC-14).
#[derive(Debug)]
pub struct AcceptPlan {
    pub key: String,
    pub closed: bool,
    pub reason: String,
    /// The id of the newest check run of the ticket.
    pub run: String,
    /// The levels the pyramid of that run made worse.
    pub worse: Vec<String>,
    /// SHA-256 of the run, the worse levels and the reason, as lowercase hex.
    pub hash: String,
    /// The baseline file to write, relative to the repository root.
    pub baseline: String,
    /// The text of the baseline file: the counts of the run.
    pub file: String,
    /// The accept decision to append.
    pub record: LedgerRecord,
}

/// The outcome of the pyramid guard of a check record whose only failed part is that guard with the
/// outcome `worse` or `removed` (STP-57 AC-13); none for any other record.
pub fn pyramid_only(run: &Map<String, Value>) -> Option<&str> {
    if run.get("result").and_then(Value::as_str) != Some("fail") {
        return None;
    }
    if run.get("level").and_then(Value::as_str) == Some("steps") {
        return None;
    }
    if ["steps_truncated", "project_truncated", "guards_truncated"]
        .iter()
        .any(|k| run.get(*k).is_some_and(|v| v != &Value::Bool(false)))
    {
        return None;
    }
    let outcome_of = |v: &Value| v.get("outcome").and_then(Value::as_str).map(String::from);
    let all = |field: &str, good: &dyn Fn(&str) -> bool| match run.get(field) {
        None => true,
        Some(Value::Array(items)) => items
            .iter()
            .all(|i| outcome_of(i).is_some_and(|o| good(&o))),
        Some(_) => false,
    };
    let suite = run.get("suite").and_then(outcome_of);
    if !suite.is_some_and(|s| s == "pass" || s == "skipped")
        || !all("steps", &crate::outcomes::passing)
        || !all("project", &|o| o == "pass" || o == "skipped")
        || !all("guards", &|o| o == "pass")
    {
        return None;
    }
    // A Refactor ticket (STP-83 AC-28): the before run passed, the Lost tests were compared and
    // none is lost, and no changed old test lacks a Reason.
    let empty_list = |v: Option<&Value>| v.and_then(Value::as_array).is_some_and(Vec::is_empty);
    if let Some(before) = run.get("before") {
        let passed = matches!(
            before.get("outcome").and_then(Value::as_str),
            Some("pass" | "cached")
        );
        if !passed || !empty_list(run.get("lost")) {
            return None;
        }
    } else if run.get("lost").is_some_and(|l| !empty_list(Some(l))) {
        return None;
    }
    if let Some(old) = run.get("old_tests")
        && old.get("unexplained").and_then(Value::as_u64) != Some(0)
    {
        return None;
    }
    match run.get("pyramid")?.get("outcome")?.as_str()? {
        o @ ("worse" | "removed") => Some(o),
        _ => None,
    }
}

/// Whether the ledger has an accept decision of `key` for the check run `id` (STP-57 AC-12): kind
/// `decision`, the ticket, and a note that starts byte for byte with `pyramid accepted: check <id>: `.
pub fn accepted(root: &Path, key: &str, id: &str) -> bool {
    let prefix = format!("pyramid accepted: check {id}: ");
    journal::read(&root.join(LEDGER))
        .unwrap_or_default()
        .iter()
        .any(|(_, e)| match e {
            Entry::V1(m) => {
                m.get("kind").and_then(Value::as_str) == Some("decision")
                    && m.get("ticket").and_then(Value::as_str) == Some(key)
                    && m.get("note")
                        .and_then(Value::as_str)
                        .is_some_and(|n| n.starts_with(&prefix))
            }
            _ => false,
        })
}

/// Every check of `pyramid accept`, shared by the dialog and the command: the ticket is the branch
/// ticket, the reason, the newest check run, its failure, its commit, the ledger and its line.
pub fn plan_accept(root: &Path, key: Option<&str>, reason: &str) -> Result<AcceptPlan, String> {
    crate::tickets::match_branch(root, key)?;
    let ticket = journal_ticket(root, key)?;
    if reason.trim().is_empty() {
        return Err("--reason must not be empty".into());
    }
    journal::read(&ticket.dir.join("runs.jsonl"))?;
    let newest = crate::checkstate::newest_record(&ticket.dir.join("runs.jsonl"));
    let Some(run) = newest else {
        return Err(format!("no check run of {} to accept", ticket.key));
    };
    let id = run
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("the newest check run of {} has no id", ticket.key))?
        .to_string();
    let Some(outcome) = pyramid_only(&run) else {
        return Err(format!(
            "check {id} of {} does not fail only in the pyramid guard with the outcome worse or \
             removed; there is nothing to accept",
            ticket.key
        ));
    };
    let mut worse: Vec<String> = run
        .get("pyramid")
        .and_then(|p| p.get("worse"))
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect())
        .unwrap_or_default();
    if outcome == "removed" {
        worse = vec!["baseline removed".to_string()];
    }
    if accepted(root, &ticket.key, &id) {
        return Err(format!("check {id} of {} is accepted already", ticket.key));
    }
    let head = run.get("head").and_then(Value::as_str).unwrap_or_default();
    let now = crate::steps::git_text(root, &["rev-parse", "HEAD"]).unwrap_or_default();
    if now.trim() != head {
        let short = |s: &str| s.chars().take(7).collect::<String>();
        return Err(format!(
            "HEAD {} is not the commit {} of check {id}; run stapel check {} again",
            short(now.trim()),
            short(head),
            ticket.key
        ));
    }
    let text = std::fs::read_to_string(root.join(".stapel/stapel.toml"))
        .map_err(|e| format!(".stapel/stapel.toml: {e}"))?;
    let config = crate::config::Config::parse_at(&text, root)
        .map_err(|e| format!(".stapel/stapel.toml: {e}"))?;
    let counts: Vec<(String, u64)> = run
        .get("pyramid")
        .and_then(|p| p.get("counts"))
        .and_then(Value::as_object)
        .map(|c| {
            c.iter()
                .filter_map(|(k, v)| v.as_u64().map(|n| (k.clone(), n)))
                .collect()
        })
        .unwrap_or_default();
    if counts.is_empty() {
        return Err(format!("check {id} of {} has no pyramid counts", ticket.key));
    }
    let Some(guards) = &config.guards else {
        return Err("stapel.toml has no [guards] dir for the baseline".into());
    };
    let baseline = format!(
        "{}/pyramid.toml",
        guards.dir.strip_suffix('/').unwrap_or(&guards.dir)
    );
    // The run must be a current failure as `stapel status` reads it (AC-19); the baseline that a
    // failed earlier attempt wrote does not count.
    if !matches!(
        crate::checkstate::current_skipping(root, &config, &ticket.dir, Some(&baseline)),
        crate::checkstate::CheckLine::Fail(_)
    ) {
        return Err(format!(
            "check {id} of {} is not a current failure; run stapel check {} again",
            ticket.key, ticket.key
        ));
    }
    let mut file = String::from("[levels]\n");
    for (level, count) in &counts {
        file.push_str(&format!("{level} = {count}\n"));
    }
    let note = format!("pyramid accepted: check {id}: {}: {reason}", worse.join(", "));
    let record = check_ledger(root, "decision", &ticket.key, &note, None)?;
    let mut h = Sha256::new();
    for part in [id.as_str(), &worse.join(","), reason] {
        h.update(part.as_bytes());
        h.update([0u8]);
    }
    let hash = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    Ok(AcceptPlan {
        closed: matches!(ticket.status, Status::Closed(_)),
        key: ticket.key,
        reason: reason.to_string(),
        run: id,
        worse,
        hash,
        baseline,
        file,
        record,
    })
}

/// What `stapel pyramid set --reason R` writes (STP-64 AC-6): the new text of `.stapel/stapel.toml` and
/// the decision that names the target.
#[derive(Debug)]
pub struct SetPlan {
    pub key: String,
    pub reason: String,
    /// The target form: `tolerance <t>; <level> <low>-<high>, ...`.
    pub form: String,
    /// The new text of `.stapel/stapel.toml`.
    pub file: String,
    /// The target decision to append.
    pub record: LedgerRecord,
}

/// The target form of a tolerance and ranges in the order of the rule file.
pub fn target_form(tolerance: i64, ranges: &[(String, i64, i64)]) -> String {
    let levels: Vec<String> = ranges
        .iter()
        .map(|(level, low, high)| format!("{level} {low}-{high}"))
        .collect();
    format!("tolerance {tolerance}; {}", levels.join(", "))
}

/// The table header a line opens, if it is one: `[name]` with no array-of-tables form.
fn header_of(line: &str) -> Option<&str> {
    let t = line.trim();
    if t.starts_with("[[") {
        return Some("[[");
    }
    t.strip_prefix('[')?.split(']').next().map(str::trim)
}

/// The line end of the first line of `text`: `\r\n` or `\n`.
fn line_end_of(text: &str) -> &'static str {
    match text.split_inclusive('\n').next() {
        Some(first) if first.ends_with("\r\n") => "\r\n",
        _ => "\n",
    }
}

/// The text of `old` with only the `tolerance` line of `[pyramid]` and the key lines of
/// `[pyramid.target]` replaced (STP-64 AC-7). Every other line stays byte for byte. A form it does not
/// rewrite is an error, and so is a result that does not read back as the target.
fn rewrite_pyramid(old: &str, tolerance: i64, target_lines: &[String]) -> Result<String, String> {
    let refuse = || "stapel.toml has a [pyramid] form that set does not rewrite".to_string();
    let eol = line_end_of(old);
    let lines: Vec<&str> = old.split_inclusive('\n').collect();
    // Whether the file has a `[pyramid]` header and a `tolerance` line in it, before any edit.
    let (mut has_header, mut has_tolerance, mut at) = (false, false, String::new());
    let mut has_target_key = false;
    for line in &lines {
        if let Some(name) = header_of(line) {
            at = name.to_string();
            has_header |= at == "pyramid";
        } else if at == "pyramid" && line.trim_start().starts_with("tolerance") {
            has_tolerance = true;
        } else if at == "pyramid.target" {
            let t = line.trim();
            has_target_key |= !t.is_empty() && !t.starts_with('#');
        }
    }
    let mut out = String::new();
    let mut section = String::new();
    let (mut tolerance_done, mut target_done, mut target_seen) = (false, false, false);
    for line in lines {
        let body = line.strip_suffix('\n').unwrap_or(line);
        let body = body.strip_suffix('\r').unwrap_or(body);
        // A last line with no line end gets one.
        let kept = if line.ends_with('\n') {
            line.to_string()
        } else {
            format!("{body}{eol}")
        };
        if let Some(name) = header_of(line) {
            section = name.to_string();
            target_seen |= section == "pyramid.target";
            if section == "pyramid.target" && !has_header && !tolerance_done {
                tolerance_done = true;
                out.push_str(&format!("[pyramid]{eol}tolerance = {tolerance}{eol}{eol}"));
            }
            out.push_str(&kept);
            if section == "pyramid" && !has_tolerance && !tolerance_done {
                tolerance_done = true;
                out.push_str(&format!("tolerance = {tolerance}{eol}"));
            }
            if section == "pyramid.target" && !has_target_key && !target_done {
                target_done = true;
                for l in target_lines {
                    out.push_str(&l.replace('\n', eol));
                }
            }
            continue;
        }
        let t = line.trim_start();
        let is_key = !t.trim().is_empty() && !t.starts_with('#');
        if section == "pyramid" && is_key && t.starts_with("tolerance") {
            if tolerance_done {
                return Err(refuse());
            }
            tolerance_done = true;
            out.push_str(&format!("tolerance = {tolerance}{eol}"));
        } else if section == "pyramid.target" && is_key {
            if !target_done {
                target_done = true;
                for l in target_lines {
                    out.push_str(&l.replace('\n', eol));
                }
            }
        } else {
            out.push_str(&kept);
        }
    }
    if !target_seen {
        // No target table: the tolerance (and a `[pyramid]` header if missing) and the table go last.
        if !has_header {
            out.push_str(&format!("{eol}[pyramid]{eol}tolerance = {tolerance}{eol}"));
            tolerance_done = true;
        }
        out.push_str(&format!("{eol}[pyramid.target]{eol}"));
        for l in target_lines {
            out.push_str(&l.replace('\n', eol));
        }
        target_seen = true;
        target_done = true;
    }
    if !tolerance_done || !target_seen || !target_done {
        return Err(refuse());
    }
    let read: toml::Table = out.parse().map_err(|_| refuse())?;
    let pyramid = read.get("pyramid").ok_or_else(refuse)?;
    let same = pyramid.get("tolerance").and_then(|v| v.as_integer()) == Some(tolerance)
        && pyramid
            .get("target")
            .and_then(|t| t.as_table())
            .is_some_and(|t| t.len() == target_lines.len());
    if same { Ok(out) } else { Err(refuse()) }
}

/// Every check of `pyramid set`, shared by the dialog and the command: the branch ticket, the reason,
/// `[guards] dir`, `[check]`, the form of the file, the new text and the decision line.
pub fn plan_set(
    root: &Path,
    reason: &str,
    tolerance: i64,
    ranges: &[(String, i64, i64)],
) -> Result<SetPlan, String> {
    let ticket = journal_ticket(root, None)?;
    if reason.trim().is_empty() {
        return Err("--reason must not be empty".into());
    }
    let old = std::fs::read_to_string(root.join(".stapel/stapel.toml"))
        .map_err(|e| format!(".stapel/stapel.toml: {e}"))?;
    let table: toml::Table = old
        .parse()
        .map_err(|e: toml::de::Error| format!(".stapel/stapel.toml: {}", e.message()))?;
    if !table.contains_key("check") {
        return Err("stapel.toml has no [check]; a target needs it".into());
    }
    let has_dir = table
        .get("guards")
        .and_then(|g| g.get("dir"))
        .is_some_and(|d| d.as_str().is_some_and(|s| !s.is_empty()));
    if !has_dir {
        return Err("stapel.toml has no [guards] dir; a target needs it".into());
    }
    let target_lines: Vec<String> = ranges
        .iter()
        .map(|(level, low, high)| format!("{level} = [{low}, {high}]\n"))
        .collect();
    let file = if table.contains_key("pyramid") {
        rewrite_pyramid(&old, tolerance, &target_lines)?
    } else {
        let eol = line_end_of(&old);
        let mut file = old;
        if !file.is_empty() && !file.ends_with('\n') {
            file.push_str(eol);
        }
        file.push_str(&format!(
            "{eol}[pyramid]{eol}tolerance = {tolerance}{eol}{eol}[pyramid.target]{eol}"
        ));
        for l in &target_lines {
            file.push_str(&l.replace('\n', eol));
        }
        file
    };
    let form = target_form(tolerance, ranges);
    let note = format!("pyramid target: {form}: {reason}");
    let record = check_ledger(root, "decision", &ticket.key, &note, None)?;
    Ok(SetPlan {
        key: ticket.key,
        reason: reason.to_string(),
        form,
        file,
        record,
    })
}

/// The process ledger, relative to the repository root.
pub const LEDGER: &str = ".stapel/process-ledger.jsonl";

/// The kinds a ledger record may have.
pub const KINDS: [&str; 3] = ["finding", "catches", "decision"];

/// A ledger record that passed every check.
#[derive(Debug)]
pub struct LedgerRecord {
    /// The exact line to append, without its newline.
    pub line: String,
    /// SHA-256 of `kind`, `ticket` and `note`, without `at`, as lowercase hex.
    pub hash: String,
}

/// Checks a ledger record and the ledger file of the repository at `root`, and returns the line to
/// append; `at` is today's UTC date. The line, with its newline, is at most `MAX_LINE` bytes.
pub fn check_ledger(
    root: &Path,
    kind: &str,
    key: &str,
    note: &str,
    importer: Option<&str>,
) -> Result<LedgerRecord, String> {
    check_ledger_with(root, kind, key, note, importer, None)
}

/// The answer of a question dialog that a decision record holds (STP-76).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerRef {
    /// The `tool_use_id` of the Question record.
    pub id: String,
    /// The number of the question, from 1.
    pub n: u32,
    pub question: String,
    pub answer: String,
}

impl AnswerRef {
    /// The object of the ledger line: `{"id":..,"n":..,"question":..,"answer":..}`.
    pub fn json(&self) -> String {
        let text = |s: &str| serde_json::to_string(s).expect("a string is JSON");
        format!(
            "{{\"id\":{},\"n\":{},\"question\":{},\"answer\":{}}}",
            text(&self.id),
            self.n,
            text(&self.question),
            text(&self.answer)
        )
    }

    /// The answer of an object as `json` writes it.
    pub fn from_json(text: &str) -> Option<AnswerRef> {
        let v: Value = serde_json::from_str(text).ok()?;
        Some(AnswerRef {
            id: v.get("id")?.as_str()?.to_string(),
            n: u32::try_from(v.get("n")?.as_u64()?).ok()?,
            question: v.get("question")?.as_str()?.to_string(),
            answer: v.get("answer")?.as_str()?.to_string(),
        })
    }
}

/// Whether the ledger of `root` has a record of question `n` of the dialog `id`.
pub fn answer_used(root: &Path, id: &str, n: u32) -> bool {
    let Ok(text) = std::fs::read_to_string(root.join(LEDGER)) else {
        return false;
    };
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .any(|v| {
            let a = &v["answer"];
            a["id"].as_str() == Some(id) && a["n"].as_u64() == Some(u64::from(n))
        })
}

/// As `check_ledger`; the line has, after `note`, the object of `answer`.
pub fn check_ledger_with(
    root: &Path,
    kind: &str,
    key: &str,
    note: &str,
    importer: Option<&str>,
    answer: Option<&AnswerRef>,
) -> Result<LedgerRecord, String> {
    if !KINDS.contains(&kind) {
        return Err(format!("--kind must be one of {}", KINDS.join(", ")));
    }
    if note.trim().is_empty() {
        return Err("--note must not be empty".into());
    }
    for (n, entry) in &journal::read(&root.join(LEDGER))? {
        if let Entry::Problem(reason) = entry
            && !journal::is_unknown_version(reason)
        {
            return Err(format!("{LEDGER}:{n}: {reason}"));
        }
    }
    let at = &crate::time::now_rfc3339()[..10];
    let text = |s: &str| serde_json::to_string(s).expect("a string is JSON");
    let imported = importer.map_or(String::new(), |i| format!(",\"imported_by\":{i}"));
    let answered = answer.map_or(String::new(), |a| format!(",\"answer\":{}", a.json()));
    let line = format!(
        "{{\"v\":1,\"at\":\"{at}\",\"kind\":{},\"ticket\":{},\"note\":{}{answered}{imported}}}",
        text(kind),
        text(key),
        text(note)
    );
    if line.len() + 1 > MAX_LINE {
        return Err(format!(
            "a journal line is at most 64 KiB; this one is {} bytes",
            line.len() + 1
        ));
    }
    let mut digest = Sha256::new();
    for part in [kind, key, note] {
        digest.update(part.as_bytes());
        digest.update([0u8]);
    }
    let hash = digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok(LedgerRecord { line, hash })
}

/// The text of `file` when it may be imported: a regular UTF-8 file of at most 256 KiB that is not
/// a machine file. Reasons start with `file` as the person typed it.
pub fn read_input(root: &Path, base: &Path, file: &str) -> Result<String, String> {
    if file == "-" {
        return Err("-: stdin is not accepted; give a file".into());
    }
    let path = base.join(file);
    let meta = std::fs::metadata(&path).map_err(|e| format!("{file}: {e}"))?;
    if !meta.is_file() {
        return Err(format!("{file}: not a regular file"));
    }
    if is_machine_path(root, &path) {
        return Err(format!("{file}: a machine file; it cannot be imported"));
    }
    if meta.len() > MAX_BYTES {
        return Err(format!(
            "{file}: more than {} KiB; split the file",
            MAX_BYTES / 1024
        ));
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("{file}: {e}"))?;
    String::from_utf8(bytes).map_err(|_| format!("{file}: not UTF-8"))
}

/// Whether the resolved `path` is a machine file of a ticket folder or the ledger, compared
/// without case.
fn is_machine_path(root: &Path, path: &Path) -> bool {
    let (Ok(path), Ok(root)) = (path.canonicalize(), root.canonicalize()) else {
        return false;
    };
    let Ok(rel) = path.strip_prefix(&root) else {
        return false;
    };
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    match parts.as_slice() {
        [a, b, _, f] if a == ".stapel" && b == "tickets" => crate::worktree::MACHINE_FILES
            .iter()
            .any(|m| m.to_lowercase() == *f),
        [a, f] => a == ".stapel" && f == "process-ledger.jsonl",
        _ => false,
    }
}

pub(crate) fn text_field(m: &Map<String, Value>, name: &str) -> Result<(), String> {
    match m.get(name) {
        None => Err(format!("{name}: missing")),
        Some(Value::String(s)) if !s.is_empty() => Ok(()),
        Some(_) => Err(format!("{name}: must be a non-empty string")),
    }
}

pub(crate) fn listed(m: &Map<String, Value>, name: &str, list: &[&str]) -> Result<(), String> {
    match m.get(name) {
        None => Err(format!("{name}: missing")),
        Some(Value::String(s)) if list.contains(&s.as_str()) => Ok(()),
        Some(_) => Err(format!("{name}: must be one of {}", list.join(", "))),
    }
}

/// The optional triage fields of a finding or a triage record: `verdict`, `evidence`, `root`,
/// `note`.
pub fn check_triage_fields(m: &Map<String, Value>) -> Result<(), String> {
    if m.contains_key("verdict") {
        listed(m, "verdict", &VERDICTS)?;
    }
    if let Some(Value::String(v)) = m.get("verdict")
        && (v == "false" || v == "maybe-false")
        && !m.contains_key("evidence")
    {
        return Err(format!("evidence: missing; the verdict {v} needs it"));
    }
    for name in ["evidence", "note"] {
        if m.contains_key(name) {
            text_field(m, name)?;
        }
    }
    if let Some(root) = m.get("root") {
        match root {
            Value::String(s)
                if !s.is_empty()
                    && s.chars().count() <= 64
                    && !s.chars().any(|c| c.is_whitespace() || c.is_control()) => {}
            _ => {
                return Err(
                    "root: must be 1 to 64 characters with no whitespace or control character"
                        .into(),
                );
            }
        }
    }
    Ok(())
}

/// The first rule a record breaks, as `<field>: <reason>`.
fn check_record(
    m: &Map<String, Value>,
    key: &str,
    rounds: &[String],
    plan: &[String],
    criteria: Option<&crate::contract::Round>,
    rules: Option<&[crate::process_rules::Rule]>,
) -> Result<(), String> {
    if m.contains_key("imported_by") {
        return Err("imported_by: written by stapel, not by the file".into());
    }
    if m.contains_key("confirmed_spec") {
        return Err("confirmed_spec: written by stapel, not by the file".into());
    }
    if m.contains_key("spec_confirmation") {
        return Err("spec_confirmation: written by stapel, not by the file".into());
    }
    text_field(m, "id")?;
    if let Some(Value::String(id)) = m.get("id")
        && (id.chars().count() > 64 || id.chars().any(|c| c.is_whitespace() || c.is_control()))
    {
        return Err(
            "id: must be 1 to 64 characters with no whitespace or control character".into(),
        );
    }
    match m.get("ticket") {
        None => return Err("ticket: missing".into()),
        Some(Value::String(s)) if s == key => {}
        Some(_) => return Err(format!("ticket: must be {key}")),
    }
    let dependency = m.get("stage").and_then(Value::as_str) == Some("dependency");
    let criteria_stage = m.get("stage").and_then(Value::as_str) == Some("criteria-review");
    if !dependency && !criteria_stage {
        listed(m, "stage", &STAGES)?;
    }
    match m.get("round") {
        None => return Err("round: missing".into()),
        Some(Value::String(s)) if !s.is_empty() => {
            if s.chars().count() > 32 || s.chars().any(|c| c.is_control()) {
                return Err(
                    "round: a string must be 1 to 32 characters with no control character".into(),
                );
            }
        }
        Some(Value::Number(n)) if n.as_u64().is_some() => {}
        Some(_) => {
            return Err("round: must be a non-negative whole number or a non-empty string".into());
        }
    }
    if dependency {
        if m.get("role").and_then(Value::as_str) != Some("depends") {
            return Err("role: must be depends for the stage dependency".into());
        }
        match m.get("round") {
            Some(Value::String(s)) if rounds.contains(s) => {}
            _ => {
                return Err(
                    "round: must be the current dependency round of an earlier parallel ticket"
                        .into(),
                );
            }
        }
    } else if criteria_stage {
        if m.get("role").and_then(Value::as_str) != Some("external") {
            return Err("role: must be external for the stage criteria-review".into());
        }
        let Some(current) = criteria else {
            return Err("round: the Spec did not change since confirmed".into());
        };
        let current = current.id.as_str();
        if m.get("round").and_then(Value::as_str) != Some(current) {
            return Err(format!("round: must be the current criteria round {current}"));
        }
        if m.get("fate").is_some_and(|f| f.as_str() != Some("open")) {
            return Err("fate: must be open for the stage criteria-review".into());
        }
        if m.contains_key("verdict") {
            return Err("verdict: not allowed in an import of the stage criteria-review".into());
        }
    } else {
        listed(m, "role", &ROLES)?;
    }
    if let Some(changes) = m.get("changes") {
        let Some(round) = criteria.filter(|_| criteria_stage) else {
            return Err("changes: only the stage criteria-review has it".into());
        };
        let form = "changes: must be a list of AC-<n> or rest";
        let Value::Array(items) = changes else {
            return Err(form.into());
        };
        let mut seen: Vec<&str> = Vec::new();
        for item in items {
            let name = item.as_str().filter(|s| {
                *s == "rest"
                    || s.strip_prefix("AC-").is_some_and(|n| {
                        !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
                    })
            });
            match name {
                Some(name) if !seen.contains(&name) => seen.push(name),
                _ => return Err(form.into()),
            }
        }
        if seen.is_empty() {
            return Err(form.into());
        }
        if let Some(name) = seen.iter().find(|n| !round.changes.iter().any(|c| c == *n)) {
            return Err(format!("changes: {name} did not change in this round"));
        }
    }
    listed(m, "severity", &SEVERITIES)?;
    let low = m.get("severity").and_then(Value::as_str) == Some("LOW");
    if dependency && low {
        if m.get("claim").and_then(Value::as_str) != Some("no dependency found") {
            return Err("claim: a LOW dependency record must say `no dependency found`".into());
        }
        if m.contains_key("waits") {
            return Err("waits: a LOW dependency record has none".into());
        }
    }
    match m.get("waits") {
        None if dependency && !low => {
            return Err("waits: missing; HIGH and MEDIUM need spec, code or merge".into());
        }
        None => {}
        Some(Value::String(s)) if dependency && (s == "spec" || s == "code" || s == "merge") => {}
        Some(_) if dependency => return Err("waits: must be spec, code or merge".into()),
        Some(_) => return Err("waits: only the stage dependency has it".into()),
    }
    if let Some(steps) = m.get("steps") {
        if !(dependency && !low) {
            return Err(
                "steps: only a HIGH or MEDIUM record of the stage dependency has it".into(),
            );
        }
        let each_once = "steps: must be a list of step labels, each once";
        let Value::Array(items) = steps else {
            return Err(each_once.into());
        };
        let mut seen: Vec<&str> = Vec::new();
        for item in items {
            match item.as_str() {
                Some(label) if !seen.contains(&label) => seen.push(label),
                _ => return Err(each_once.into()),
            }
        }
        if seen.is_empty() {
            return Err(each_once.into());
        }
        if let Some(label) = seen.iter().find(|l| !plan.iter().any(|p| p == *l)) {
            return Err(format!("steps: the Plan has no step {label}"));
        }
    }
    listed(m, "promise", &PROMISES)?;
    text_field(m, "claim")?;
    listed(m, "catchable_at", &CATCHABLE)?;
    listed(m, "fate", &FATES)?;
    if m.contains_key("rule") {
        text_field(m, "rule")?;
    }
    if let Some(rules) = rules {
        // The project has a Rules file: `rule` is a known id or `none`, `rule_note` a short text.
        if let Some(Value::String(rule)) = m.get("rule")
            && rule != "none"
        {
            match rules.iter().find(|r| r.id == *rule) {
                Some(r) if r.retired => return Err(format!("rule: {rule} is retired")),
                Some(_) => {}
                None => {
                    return Err(format!(
                        "rule: unknown id {rule}; the ids are in {}",
                        crate::process_rules::RULES_FILE
                    ));
                }
            }
        }
        match m.get("rule_note") {
            None => {}
            Some(Value::String(s)) if !s.is_empty() && s.chars().count() <= 500 => {}
            Some(_) => {
                return Err("rule_note: must be a text of at most 500 characters".into());
            }
        }
    }
    if m.contains_key("kind") {
        return Err(
            "kind: a finding has no kind; triage records go through stapel findings triage"
                .into(),
        );
    }
    check_triage_fields(m)?;
    if m.get("v").is_some_and(|v| v != 1) {
        return Err("v: must be 1".into());
    }
    Ok(())
}

/// Checks the text of `file` against the findings rules and the target file, and returns the lines
/// to append. `file` is the name as typed, `key` the folder key of the ticket and `target` its
/// `findings.jsonl`, shown as `target_label`. Reasons start with a place (`file:line` or a path).
pub fn check_findings(
    file: &str,
    text: &str,
    key: &str,
    target: &Path,
    target_label: &str,
    importer: &str,
    rounds: &[String],
    plan: &[String],
    criteria: Option<&crate::contract::Round>,
    rules: Option<&[crate::process_rules::Rule]>,
) -> Result<Findings, String> {
    let mut lines: Vec<String> = Vec::new();
    let mut ids: Vec<String> = Vec::new();
    let mut numbers: Vec<usize> = Vec::new();
    let mut known: Vec<(String, usize)> = Vec::new();
    // The target is read first as a set of ids; its own defects are reported after the records.
    let existing = journal::read(target)?;
    for (n, entry) in &existing {
        let map = match entry {
            Entry::V1(m) | Entry::Legacy(m) => m,
            Entry::Problem(_) => continue,
        };
        if let Some(Value::String(id)) = map.get("id") {
            known.push((id.clone(), *n));
        }
    }
    for (i, raw) in text.split('\n').enumerate() {
        let n = i + 1;
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if raw.trim().is_empty() {
            continue;
        }
        if raw.len() + 1 > MAX_LINE {
            return Err(format!("{file}:{n}: longer than 64 KiB"));
        }
        let map = match serde_json::from_str::<Value>(raw) {
            Ok(Value::Object(m)) => m,
            Ok(_) => return Err(format!("{file}:{n}: not a JSON object")),
            Err(e) => return Err(format!("{file}:{n}: not JSON: {e}")),
        };
        if lines.len() == MAX_RECORDS {
            return Err(format!(
                "{file}:{n}: more than {MAX_RECORDS} records; split the file"
            ));
        }
        check_record(&map, key, rounds, plan, criteria, rules).map_err(|reason| format!("{file}:{n}: {reason}"))?;
        // A Criteria record carries the hash of the Confirmed Spec it was imported under.
        let marked = match criteria {
            Some(round) if map.get("stage").and_then(Value::as_str) == Some("criteria-review") => {
                with_field(raw, "confirmed_spec", &round.confirmed_spec).and_then(|l| {
                    let body = l.trim_end().strip_suffix('}')?;
                    Some(format!(
                        "{body},\"spec_confirmation\":{}}}",
                        round.spec_confirmation
                    ))
                })
            }
            _ => Some(raw.to_string()),
        };
        let line = marked
            .and_then(|l| with_importer(&l, importer))
            .ok_or_else(|| format!("{file}:{n}: not a JSON object"))?;
        if line.len() + 1 > MAX_LINE {
            return Err(format!("{file}:{n}: longer than 64 KiB"));
        }
        let Some(Value::String(id)) = map.get("id") else {
            unreachable!("check_record needs a text id");
        };
        if let Some(at) = ids.iter().position(|e| e == id) {
            return Err(format!("{file}:{n}: id {id} repeats line {}", numbers[at]));
        }
        if known.iter().any(|(e, _)| e == id) {
            return Err(format!("{file}:{n}: id {id} is already in {target_label}"));
        }
        ids.push(id.clone());
        numbers.push(n);
        lines.push(line);
    }
    if lines.is_empty() {
        return Err(format!("{file}: no records"));
    }
    for (n, entry) in &existing {
        if let Entry::Problem(reason) = entry
            && !journal::is_unknown_version(reason)
        {
            return Err(format!("{target_label}:{n}: {reason}"));
        }
    }
    Ok(Findings { lines, ids })
}
