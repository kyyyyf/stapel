//! STP-75 AC-18: the text of `report.md` that a close at the level `spec` writes (when every section has
//! a usable confirmation, AC-7): the Decisions of the agent, the Spec changed since the confirmation and
//! the deferred findings.

use crate::config::Config;
use crate::state::State;
use crate::ticket::{Lookup, Section, find, scan};
use serde_json::{Map, Value};

/// The folder file name of the report, beside `ticket.md`.
pub const FILE: &str = "report.md";

/// Whether the text after the date of a Decisions bullet starts with a mark of the agent.
fn is_agent_mark(rest: &str) -> bool {
    rest.starts_with("Decision (agent") || rest.starts_with("Assumption (agent")
}

/// The text of a bullet after its `- ` and its date (`YYYY-MM-DD: `), when it has one.
fn after_the_date(bullet: &str) -> &str {
    let rest = bullet.strip_prefix("- ").unwrap_or(bullet);
    let bytes = rest.as_bytes();
    let dated = bytes.len() >= 12
        && bytes[..10]
            .iter()
            .enumerate()
            .all(|(i, b)| if i == 4 || i == 7 { *b == b'-' } else { b.is_ascii_digit() })
        && rest[10..].starts_with(": ");
    if dated { &rest[12..] } else { rest }
}

/// The bullets of `### Decisions` of a Description whose text after the date starts with `Decision (agent`
/// or `Assumption (agent`, each whole with its continuation lines; a line inside a code fence or an HTML
/// comment is no bullet.
pub fn agent_bullets(description: &str) -> Vec<String> {
    let scanned = scan(description);
    let Some(start) = scanned
        .iter()
        .position(|s| s.heading.as_ref().is_some_and(|(n, t)| *n == 3 && t == "Decisions"))
    else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    let mut current: Option<Vec<&str>> = None;
    let flush = |current: &mut Option<Vec<&str>>, out: &mut Vec<String>| {
        if let Some(lines) = current.take() {
            out.push(lines.join("\n"));
        }
    };
    for s in &scanned[start + 1..] {
        if s.heading.as_ref().is_some_and(|(n, _)| *n <= 3) {
            break;
        }
        let line = s.line.trim_end();
        if s.in_block || s.comment || line.trim().is_empty() {
            flush(&mut current, &mut out);
            continue;
        }
        if line.starts_with("- ") {
            flush(&mut current, &mut out);
            if is_agent_mark(after_the_date(line)) {
                current = Some(vec![line]);
            }
        } else if let Some(lines) = current.as_mut() {
            lines.push(line);
        }
    }
    flush(&mut current, &mut out);
    out
}

fn one_space(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The line diff of the Confirmed Spec and the current one in a `diff` fence, or `none` when the Spec is
/// not changed (a difference in runs of blanks only is no change) or has no confirmation.
fn spec_diff(config: &Config, sections: &[Section], state: &State) -> String {
    let Some((old, new)) = crate::contract::spec_change(config, sections, state) else {
        return "none".into();
    };
    let (old, new) = (crate::hash::normal_form(old), crate::hash::normal_form(new));
    let mut lines: Vec<String> = Vec::new();
    for change in similar::TextDiff::from_lines(old.as_str(), new.as_str()).iter_all_changes() {
        let sign = match change.tag() {
            similar::ChangeTag::Delete => '-',
            similar::ChangeTag::Insert => '+',
            similar::ChangeTag::Equal => continue,
        };
        lines.push(format!("{sign} {}", change.value().trim_end_matches(['\n', '\r'])));
    }
    format!("```diff\n{}\n```", lines.join("\n"))
}

fn text<'a>(m: &'a Map<String, Value>, name: &str) -> &'a str {
    m.get(name).and_then(Value::as_str).unwrap_or("")
}

/// One line for each finding whose current fate is `defer`, each id once, in order of first appearance:
/// id, severity, promise and claim on one line.
fn deferred(records: &[Map<String, Value>]) -> Vec<String> {
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for m in records.iter().filter(|m| !m.contains_key("kind")) {
        let id = text(m, "id");
        if id.is_empty() || seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let state = crate::triage::state_of(records, id);
        let Some(finding) = state.finding.as_ref() else {
            continue;
        };
        if state.fate.as_deref() != Some("defer") {
            continue;
        }
        let claim: String = text(finding, "claim")
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        out.push(format!(
            "- {id} {} {}: {}",
            state.severity.as_deref().unwrap_or(""),
            text(finding, "promise"),
            one_space(&claim)
        ));
    }
    out
}

fn part(lines: Vec<String>) -> String {
    if lines.is_empty() { "none".into() } else { lines.join("\n") }
}

/// The text of `report.md` of ticket `key`; `records` are the finding records of its `findings.jsonl`.
pub fn text_of(
    key: &str,
    config: &Config,
    sections: &[Section],
    state: &State,
    records: &[Map<String, Value>],
    old_tests: Option<&str>,
) -> String {
    let description = match config.section("description").map(|d| find(sections, &d.title)) {
        Some(Lookup::Found(body)) => body,
        _ => "",
    };
    let mut out = format!(
        "# Report {key}\n\n## Decisions\n\n{}\n\n## Spec changes\n\n{}\n\n## Deferred findings\n\n{}\n",
        part(agent_bullets(description)),
        spec_diff(config, sections, state),
        part(deferred(records)),
    );
    if let Some(old_tests) = old_tests {
        out.push_str(&format!("\n## Changed old tests\n\n{}\n", old_tests.trim_end()));
    }
    out
}
