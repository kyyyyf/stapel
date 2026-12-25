//! STP-23: triage records of findings (`stapel findings triage FILE [KEY]`) and the current state
//! of a finding that they define.

use crate::contract::Round;
use crate::journal::{self, Entry, MAX_LINE};
use crate::records::{
    FATES, Findings, FindingsPlan, MAX_RECORDS, check_triage_fields, journal_ticket, listed,
    read_input, text_field, with_importer,
};
use crate::tickets::Status;
use serde_json::{Map, Value};
use std::path::Path;

/// The fields of a triage line.
const FIELDS: [&str; 7] = [
    "id", "ticket", "fate", "verdict", "evidence", "root", "note",
];

/// The current state of one finding: the records of its id, in file order.
#[derive(Debug, Default)]
pub struct State {
    /// The last finding record (no `kind`) of the id.
    pub finding: Option<Map<String, Value>>,
    /// The `fate` of the last record of the id, when it is a string.
    pub fate: Option<String>,
    /// The uppercase form of the last verdict among `high`, `medium`, `low`, else the finding's own
    /// severity.
    pub severity: Option<String>,
    /// The last verdict that is a string.
    pub verdict: Option<String>,
}

fn text<'a>(m: &'a Map<String, Value>, name: &str) -> Option<&'a str> {
    m.get(name).and_then(Value::as_str)
}

/// The state of `id` among the readable records of a findings file.
pub fn state_of(records: &[Map<String, Value>], id: &str) -> State {
    let mut state = State::default();
    let mut own = None;
    let mut graded = None;
    for m in records.iter().filter(|m| text(m, "id") == Some(id)) {
        let kind = text(m, "kind");
        if !m.contains_key("kind") {
            state.finding = Some(m.clone());
            own = text(m, "severity").map(str::to_string);
        } else if kind != Some("triage") {
            continue;
        }
        state.fate = text(m, "fate").map(str::to_string);
        if let Some(v) = text(m, "verdict") {
            state.verdict = Some(v.to_string());
            if ["high", "medium", "low"].contains(&v) {
                graded = Some(v.to_ascii_uppercase());
            }
        }
    }
    state.severity = graded.or(own);
    state
}

/// The whole number a `round` stands for.
pub fn whole_round(round: &Value) -> Option<u64> {
    match round {
        Value::Number(n) => n.as_u64().or_else(|| {
            n.as_f64()
                .filter(|f| *f >= 0.0 && f.fract() == 0.0)
                .map(|f| f as u64)
        }),
        Value::String(s) if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) => {
            Some(s.parse().unwrap_or(u64::MAX))
        }
        _ => None,
    }
}

impl State {
    /// A finding record, not legacy, not false, whose fate is `intent_gap`, or `open` with a
    /// promise `outside` or a severity `HIGH` or `MEDIUM`.
    pub fn is_blocking(&self) -> bool {
        let Some(finding) = &self.finding else {
            return false;
        };
        let Some(fate) = self.fate.as_deref().filter(|f| FATES.contains(f)) else {
            return false;
        };
        if self.verdict.as_deref() == Some("false") {
            return false;
        }
        fate == "intent_gap"
            || (fate == "open"
                && (text(finding, "promise") == Some("outside")
                    || matches!(self.severity.as_deref(), Some("HIGH" | "MEDIUM"))))
    }

    /// A blocking finding that waits for the person.
    pub fn is_persons(&self) -> bool {
        let (true, Some(finding)) = (self.is_blocking(), &self.finding) else {
            return false;
        };
        self.fate.as_deref() == Some("intent_gap")
            || text(finding, "promise") == Some("outside")
            || text(finding, "stage") == Some("criteria-review")
            || (finding
                .get("round")
                .and_then(whole_round)
                .is_some_and(|r| r >= 2)
                && matches!(text(finding, "stage"), Some("spec-review" | "code-review")))
    }
}

/// A blocking finding as `next` names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocking {
    /// `finding <id> (<severity>, <promise>, <stage> round <round>): <fate>`.
    pub line: String,
    /// Whether it waits for the person.
    pub persons: bool,
}

/// The blocking findings of a findings file, in file order of their ids.
pub fn blocking_findings(records: &[Map<String, Value>]) -> Vec<Blocking> {
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for m in records.iter().filter(|m| !m.contains_key("kind")) {
        let Some(id) = text(m, "id") else { continue };
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let state = state_of(records, id);
        if !state.is_blocking() {
            continue;
        }
        let finding = state.finding.as_ref().expect("a blocking finding exists");
        let round = match finding.get("round") {
            Some(Value::String(s)) => s.clone(),
            Some(v) => v.to_string(),
            None => String::new(),
        };
        out.push(Blocking {
            line: format!(
                "finding {id} ({}, {}, {} round {round}): {}",
                state.severity.as_deref().unwrap_or(""),
                text(finding, "promise").unwrap_or(""),
                text(finding, "stage").unwrap_or(""),
                state.fate.as_deref().unwrap_or(""),
            ),
            persons: state.is_persons(),
        });
    }
    out
}

/// The readable records of the `findings.jsonl` of a ticket folder; none when the file is missing or
/// cannot be read.
pub fn ticket_records(dir: &Path) -> Vec<Map<String, Value>> {
    journal::read(&dir.join("findings.jsonl"))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(_, e)| match e {
            Entry::V1(m) | Entry::Legacy(m) => Some(m),
            Entry::Problem(_) => None,
        })
        .collect()
}

/// A finding record (no `kind`) of the stage `criteria-review`.
fn is_criteria_finding(m: &Map<String, Value>) -> bool {
    !m.contains_key("kind") && text(m, "stage") == Some("criteria-review")
}

/// Whether a Criteria record of the Criteria round `round` exists.
pub fn has_criteria_record(records: &[Map<String, Value>], round: &str) -> bool {
    records
        .iter()
        .any(|m| is_criteria_finding(m) && text(m, "round") == Some(round))
}

/// Whether a Criteria record of an older round, in its current `state`, is unanswered: its severity is
/// `HIGH` or `MEDIUM`, its verdict is not `false` and its fate is `open` or `intent_gap`.
fn is_unanswered(state: &State) -> bool {
    matches!(state.severity.as_deref(), Some("HIGH" | "MEDIUM"))
        && state.verdict.as_deref() != Some("false")
        && matches!(state.fate.as_deref(), Some("open" | "intent_gap"))
}

/// The ids of the unanswered Criteria records of the rounds other than `round`, in file order. The one
/// rule for `rejected_changes`, `without_old_criteria` and so for the standing, `stapel next`, the inbox
/// and the close. With no Spec change (no `round`) no record waits.
/// A record counts only when its `spec_confirmation` is the count of the confirmations of the Spec now
/// (it alone decides when `confirmed_spec` is there too). A record without that count, or with one that
/// is no whole number, counts when its `confirmed_spec` is the hash of the latest confirmation of the
/// Spec now, or when it has none: a later `stapel ok` of the Spec has answered the others.
/// A record whose `changes` name no Change of `round` stops nothing: its criteria were put back.
pub fn unanswered_old(records: &[Map<String, Value>], round: Option<&Round>) -> Vec<String> {
    let Some(round) = round else {
        return Vec::new();
    };
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for m in records.iter().filter(|m| {
        is_criteria_finding(m)
            && text(m, "round") != Some(round.id.as_str())
            && match (
                m.get("spec_confirmation").and_then(Value::as_u64),
                text(m, "confirmed_spec"),
            ) {
                (Some(n), Some(_)) => n == round.spec_confirmation,
                (_, hash) => hash.is_none_or(|h| h == round.confirmed_spec),
            }
    }) {
        let Some(id) = text(m, "id") else { continue };
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        if names_no_change_of(m, round) {
            continue;
        }
        if is_unanswered(&state_of(records, id)) {
            out.push(id.to_string());
        }
    }
    out
}

/// Whether the record `m` names `changes` and none of them is a Change of the round `round`: its
/// criteria were put back, so it stops nothing. A record with no list, or one that is no list of
/// texts, names nothing and waits.
fn names_no_change_of(m: &Map<String, Value>, round: &Round) -> bool {
    let Some(Value::Array(names)) = m.get("changes") else {
        return false;
    };
    !names.is_empty()
        && names
            .iter()
            .all(|n| n.as_str().is_some_and(|n| !round.changes.iter().any(|c| c == n)))
}

/// The Rejected changes of the Criteria round `round` as `(id, fate)`, in file order of their ids: a
/// Criteria record of that round whose current severity is `HIGH` or `MEDIUM`, whose verdict is not
/// `false` and whose current fate is not `no-change`, and an unanswered record of an older round.
pub fn rejected_changes(records: &[Map<String, Value>], round: &Round) -> Vec<(String, String)> {
    let old = unanswered_old(records, Some(round));
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for m in records.iter().filter(|m| is_criteria_finding(m)) {
        let Some(id) = text(m, "id") else { continue };
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let state = state_of(records, id);
        let Some(fate) = state.fate.as_deref() else {
            continue;
        };
        let rejected = if text(m, "round") == Some(round.id.as_str()) {
            matches!(state.severity.as_deref(), Some("HIGH" | "MEDIUM"))
                && state.verdict.as_deref() != Some("false")
                && fate != "no-change"
        } else {
            old.iter().any(|o| o == id)
        };
        if rejected {
            out.push((id.to_string(), fate.to_string()));
        }
    }
    out
}

/// `records` without the Criteria records of any other round than `round` and without the triage
/// records of their ids, except the unanswered ones (`unanswered_old`): any other record of an older
/// round stops nothing. With no round, every Criteria record goes.
pub fn without_old_criteria(
    records: &[Map<String, Value>],
    round: Option<&Round>,
) -> Vec<Map<String, Value>> {
    let unanswered = unanswered_old(records, round);
    let old: Vec<&str> = records
        .iter()
        .filter(|m| {
            is_criteria_finding(m) && round.is_none_or(|r| text(m, "round") != Some(r.id.as_str()))
        })
        .filter_map(|m| text(m, "id"))
        .filter(|id| !unanswered.iter().any(|u| u == id))
        .collect();
    records
        .iter()
        .filter(|m| text(m, "id").is_none_or(|id| !old.contains(&id)))
        .cloned()
        .collect()
}

/// The first rule a triage line breaks before the ticket's file is looked at.
fn check_line(m: &Map<String, Value>, key: &str) -> Result<(), String> {
    if m.contains_key("imported_by") {
        return Err("imported_by: written by stapel, not by the file".into());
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
    listed(m, "fate", &FATES)?;
    if let Some(name) = m.keys().find(|k| !FIELDS.contains(&k.as_str())) {
        return Err(format!("{name}: not a triage field"));
    }
    check_triage_fields(m)
}

/// Every check of `findings triage FILE [KEY]`; `base` is the directory that a relative `FILE` is
/// read from. The lines are the triage records to append.
pub fn plan_triage(
    root: &Path,
    base: &Path,
    file: &str,
    key: Option<&str>,
    importer: &str,
) -> Result<FindingsPlan, String> {
    let ticket = journal_ticket(root, key)?;
    let input = read_input(root, base, file)?;
    let target = ticket.dir.join("findings.jsonl");
    let label = format!(".stapel/tickets/{}/findings.jsonl", ticket.key);
    let existing = journal::read(&target)?;
    let records: Vec<Map<String, Value>> = existing
        .iter()
        .filter_map(|(_, e)| match e {
            Entry::V1(m) | Entry::Legacy(m) => Some(m.clone()),
            Entry::Problem(_) => None,
        })
        .collect();
    let mut lines: Vec<String> = Vec::new();
    let mut ids: Vec<String> = Vec::new();
    let mut numbers: Vec<usize> = Vec::new();
    for (i, raw) in input.split('\n').enumerate() {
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
        check_line(&map, &ticket.key).map_err(|reason| format!("{file}:{n}: {reason}"))?;
        let Some(Value::String(id)) = map.get("id") else {
            unreachable!("check_line needs a text id");
        };
        if let Some(at) = ids.iter().position(|e| e == id) {
            return Err(format!("{file}:{n}: id {id} repeats line {}", numbers[at]));
        }
        let state = state_of(&records, id);
        if state.finding.is_none() {
            return Err(format!("{file}:{n}: id {id} is not a finding in {label}"));
        }
        // A Criteria record imported as HIGH or MEDIUM needs the person's answer, whatever it is now.
        let criteria = state.finding.as_ref().is_some_and(|f| {
            text(f, "stage") == Some("criteria-review")
                && matches!(text(f, "severity"), Some("HIGH" | "MEDIUM"))
        });
        if (state.is_persons() || criteria) && !map.contains_key("note") {
            return Err(format!(
                "{file}:{n}: note: missing; a finding for the person needs the person's answer"
            ));
        }
        let after = &raw[raw.find('{').expect("a JSON object has a brace") + 1..];
        let line = with_importer(&format!("{{\"kind\":\"triage\",{after}"), importer)
            .ok_or_else(|| format!("{file}:{n}: not a JSON object"))?;
        if line.len() + 1 > MAX_LINE {
            return Err(format!("{file}:{n}: longer than 64 KiB"));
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
            return Err(format!("{label}:{n}: {reason}"));
        }
    }
    Ok(FindingsPlan {
        closed: matches!(ticket.status, Status::Closed(_)),
        key: ticket.key,
        target,
        findings: Findings { lines, ids },
    })
}
