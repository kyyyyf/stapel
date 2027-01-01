//! STP-75: the Contract of a Description (the risk tags, the non-goals, the promise, the not promised and
//! the Delta) and the changes between two texts of it.

use crate::config::Config;
use crate::hash::NORMAL_FORM;
use crate::stage::{Reason, freshness, latest};
use crate::state::State;
use crate::ticket::{Lookup, Section, find, scan};

/// How a Contract part differs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Changed,
    Missing,
    Twice,
}

/// A Contract part that changed, is missing or stands twice; `part` is `risk tags`, `non-goals`, `promise`,
/// `not promised` or `spec delta`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub part: &'static str,
    pub kind: Kind,
}

/// The parts, with the label that starts each and whether the part is required.
const PARTS: [(&str, &str, bool); 4] = [
    ("risk tags", "**Risk tags", true),
    ("non-goals", "**Non-goals", true),
    ("promise", "**Promise", true),
    ("not promised", "**Not promised", false),
];

/// The other Frame labels; they end a part but start none.
const OTHER_LABELS: [&str; 4] = ["**Problem", "**Plan item", "**Prior art", "**Size"];

/// The part `kind` (STP-83): the line `**Kind:** refactor`; it is no entry of `PARTS`, so a Frame without it
/// has no fact and no block in the pack.
const KIND: (&str, &str) = ("kind", "**Kind");

/// A kind line: `**Kind` and then `:` or `*`; `**Kinds:` and `**Kind of change:` are other words.
fn is_kind_line(line: &str) -> bool {
    line.strip_prefix(KIND.1).is_some_and(|rest| rest.starts_with([':', '*']))
}

const PLACES_BEGIN: &str = "<!-- stapel:places:begin -->";

fn normal(lines: &[&str]) -> String {
    lines.join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The normal form of each place where a part stands, in text order.
pub fn part_texts(description: &str, part: &str) -> Vec<String> {
    let label = match PARTS.iter().find(|p| p.0 == part) {
        Some((_, label, _)) => *label,
        None if part == KIND.0 => KIND.1,
        None => return Vec::new(),
    };
    let scanned = scan(description);
    let starts_part = |line: &str| {
        if part == KIND.0 {
            is_kind_line(line)
        } else {
            line.starts_with(label)
        }
    };
    let is_label = |s: &crate::ticket::Scanned| {
        !s.in_block
            && (PARTS.iter().any(|p| s.line.starts_with(p.1))
                || is_kind_line(&s.line)
                || OTHER_LABELS.iter().any(|l| s.line.starts_with(l)))
    };
    // A part is read only in the Frame: from `### Frame` to the next heading.
    let mut in_frame = false;
    let frame: Vec<bool> = scanned
        .iter()
        .map(|s| {
            if let Some((n, title)) = &s.heading {
                in_frame = *n == 3 && title == "Frame";
            }
            in_frame
        })
        .collect();
    let mut found = Vec::new();
    let mut at = 0;
    while at < scanned.len() {
        let s = &scanned[at];
        if !frame[at] || s.in_block || !starts_part(&s.line) {
            at += 1;
            continue;
        }
        // The label line is part of the text: a change inside the label is a change of the part.
        let mut lines = vec![s.line.as_str()];
        let mut next = at + 1;
        while next < scanned.len() {
            let t = &scanned[next];
            if t.heading.is_some() || t.line.trim() == PLACES_BEGIN || is_label(t) {
                break;
            }
            // The kind ends at a blank line or at the next line that starts with `**`.
            if part == KIND.0 && (t.line.trim().is_empty() || t.line.starts_with("**")) {
                break;
            }
            lines.push(t.line.as_str());
            next += 1;
        }
        found.push(normal(&lines));
        at = next;
    }
    found
}

/// The normal form of the Delta (`### Spec delta` up to the next heading of level 3 or less), if any.
pub fn delta_text(description: &str) -> Option<String> {
    let scanned = scan(description);
    let start = scanned
        .iter()
        .position(|s| s.heading.as_ref().is_some_and(|(n, t)| *n == 3 && t == "Spec delta"))?;
    let mut lines = Vec::new();
    for s in &scanned[start..] {
        if !lines.is_empty() && s.heading.as_ref().is_some_and(|(n, _)| *n <= 3) {
            break;
        }
        lines.push(s.line.as_str());
    }
    Some(normal(&lines))
}

/// The Contract parts of `current` that differ from `confirmed`, are missing there or stand twice, then
/// `spec delta` when the Delta differs.
pub fn changes(confirmed: &str, current: &str) -> Vec<Change> {
    let mut out = Vec::new();
    for (part, _, required) in PARTS {
        let now = part_texts(current, part);
        let kind = match now.len() {
            0 if required => Some(Kind::Missing),
            0 | 1 => (part_texts(confirmed, part) != now).then_some(Kind::Changed),
            _ => Some(Kind::Twice),
        };
        if let Some(kind) = kind {
            out.push(Change { part, kind });
        }
    }
    let kind_now = part_texts(current, KIND.0);
    let kind = match kind_now.len() {
        0 | 1 => (part_texts(confirmed, KIND.0) != kind_now).then_some(Kind::Changed),
        _ => Some(Kind::Twice),
    };
    if let Some(kind) = kind {
        out.push(Change {
            part: KIND.0,
            kind,
        });
    }
    if delta_text(confirmed) != delta_text(current) {
        out.push(Change {
            part: "spec delta",
            kind: Kind::Changed,
        });
    }
    out
}

/// The facts of the Description in `sections` about the required parts that are missing or the parts that
/// stand twice, at the level `spec` only; none when the Description is not there once.
pub fn broken_facts(config: &Config, sections: &[Section]) -> Vec<String> {
    let Some(Lookup::Found(description)) = config.section("description").map(|d| find(sections, &d.title))
    else {
        return Vec::new();
    };
    // A kind line that is not allowed counts at every level (STP-83 AC-2).
    let mut out: Vec<String> = crate::refactor::fact(&crate::refactor::kind_of(description))
        .into_iter()
        .collect();
    if !is_spec_level(config) {
        return out;
    }
    for (part, _, required) in PARTS {
        let kind = match part_texts(description, part).len() {
            0 if required => Kind::Missing,
            0 | 1 => continue,
            _ => Kind::Twice,
        };
        out.push(fact(&Change { part, kind }));
    }
    out
}

/// The one judgment of the level `spec` that every reader asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// The level is not `spec`, or a section has no usable confirmation: the rules of the level `all`.
    NotSpec,
    /// The level is `spec` and the Contract is not the confirmed one; one fact for each part.
    Waits(Vec<String>),
    /// The level is `spec` and the Contract is the confirmed one; `settled` when the Spec needs no review.
    Held { settled: bool },
}

/// The fact line of a changed part.
fn fact(change: &Change) -> String {
    let what = match change.kind {
        Kind::Changed => "changed since confirmed".to_string(),
        Kind::Missing => {
            let label = PARTS.iter().find(|p| p.0 == change.part).map_or("", |p| p.1);
            format!("missing: a line of the Frame must start with {label}")
        }
        Kind::Twice => "stands twice".to_string(),
    };
    format!("contract: {} {what}", change.part)
}

fn one_space(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The `AC-<n>` row of a line outside fenced code blocks and HTML comments: its number and its text with
/// each run of blanks as one space.
fn criterion_row(line: &crate::ticket::Scanned) -> Option<(u64, String)> {
    if line.in_block || !crate::brief::within_three_blanks(&line.line) {
        return None;
    }
    let text = one_space(&line.line);
    crate::brief::row_number(&text).map(|n| (n, text))
}

/// The `AC-<n>` rows of a Spec in order of first appearance, each id once, with the text of all its rows
/// in order, one on each line; a row inside a code fence or an HTML comment is no criterion.
fn criterion_rows(spec: &str) -> Vec<(u64, String)> {
    let mut out: Vec<(u64, String)> = Vec::new();
    for line in scan(spec) {
        if let Some((n, text)) = criterion_row(&line) {
            match out.iter_mut().find(|(m, _)| *m == n) {
                Some((_, all)) => {
                    all.push('\n');
                    all.push_str(&text);
                }
                None => out.push((n, text)),
            }
        }
    }
    out
}

/// The numbers of the `AC-<n>` rows of a Spec, in order of first appearance.
fn criterion_numbers(spec: &str) -> Vec<u64> {
    criterion_rows(spec).into_iter().map(|(n, _)| n).collect()
}

/// Whether `[process] dialogs` is `spec`.
pub fn is_spec_level(config: &Config) -> bool {
    config.process.as_ref().map(|p| p.dialogs.as_str()) == Some("spec")
}

/// The Confirmed and the current text of the section Spec, when both exist.
fn spec_texts<'a>(config: &Config, sections: &'a [Section], state: &'a State) -> Option<(&'a str, &'a str)> {
    let spec = config.section("spec")?;
    let confirmed = latest(state, &spec.id).and_then(|c| c.text.as_deref())?;
    match find(sections, &spec.title) {
        Lookup::Found(new) => Some((confirmed, new)),
        _ => None,
    }
}

/// The Confirmed and the current Spec when they differ, each run of blanks and line ends counting as one
/// space (a Spec change).
pub fn spec_change<'a>(config: &Config, sections: &'a [Section], state: &'a State) -> Option<(&'a str, &'a str)> {
    spec_texts(config, sections, state).filter(|(old, new)| one_space(old) != one_space(new))
}

/// The Contract of a Description in one text: the Contract parts in their order, one on each line, then
/// the Delta.
pub fn contract_text(description: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for (part, _, _) in PARTS {
        lines.extend(part_texts(description, part));
    }
    lines.extend(delta_text(description));
    lines.extend(part_texts(description, KIND.0));
    lines.join("\n")
}

/// The Criteria round: `c-` and the first 12 hex digits of the SHA-256 of the Contract, the Confirmed Spec
/// and the current Spec, each Spec with every run of blanks and line ends as one space, the three parts
/// joined by an empty line.
pub fn criteria_round(description: &str, confirmed_spec: &str, current_spec: &str) -> String {
    use sha2::{Digest, Sha256};
    let text = format!(
        "{}\n\n{}\n\n{}",
        contract_text(description),
        one_space(confirmed_spec),
        one_space(current_spec)
    );
    let hex: String = Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    format!("c-{}", &hex[..12])
}

/// The lines of the Spec that are no criterion row, one line for each block: a blank line, a criterion
/// row and a line that starts a list item, a table row or a heading end a block, so that a rewrapped
/// block is the same line.
fn rest_blocks(spec: &str) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let flush = |current: &mut Vec<String>, blocks: &mut Vec<String>| {
        if !current.is_empty() {
            blocks.push(one_space(&current.join(" ")));
            current.clear();
        }
    };
    for line in scan(spec) {
        let start = line.line.trim_start();
        if criterion_row(&line).is_some() || start.is_empty() {
            flush(&mut current, &mut blocks);
            continue;
        }
        if ["- ", "* ", "|", "#"].iter().any(|p| start.starts_with(p)) {
            flush(&mut current, &mut blocks);
        }
        current.push(line.line.clone());
    }
    flush(&mut current, &mut blocks);
    blocks
}

/// The pack of the criteria review from its round line on (the caller puts the ticket line before it):
/// the Contract parts and the Delta of `description`, the old and new row of each changed or added
/// criterion, and the line diff of the rest of the Spec.
pub fn criteria_pack(description: &str, confirmed_spec: &str, current_spec: &str) -> String {
    let mut blocks = vec![
        format!("round: {}", criteria_round(description, confirmed_spec, current_spec)),
        "## Contract".to_string(),
    ];
    for (part, _, _) in PARTS {
        blocks.push(format!("### {part}"));
        blocks.push(part_texts(description, part).first().cloned().unwrap_or_else(|| "none".into()));
    }
    blocks.push("### spec delta".to_string());
    blocks.push(delta_text(description).unwrap_or_else(|| "none".into()));
    if let Some(kind) = part_texts(description, KIND.0).first() {
        blocks.push(format!("### {}", KIND.0));
        blocks.push(kind.clone());
    }
    blocks.push("## Changed criteria".to_string());
    let (_, changed, rest) = spec_blocks(confirmed_spec, current_spec);
    blocks.push(changed.unwrap_or_else(|| "none".to_string()));
    blocks.push("## Rest of the Spec".to_string());
    blocks.push(rest.unwrap_or_else(|| "none".to_string()));
    format!("{}\n", blocks.join("\n\n"))
}

/// The numbers of the changed criteria, the text of the pack block `## Changed criteria` and the text
/// of the block `## Rest of the Spec`; each text is `None` when the pack says `none`. The one place
/// that writes them, so that the pack and the Changes of a round cannot disagree.
fn spec_blocks(
    confirmed_spec: &str,
    current_spec: &str,
) -> (Vec<u64>, Option<String>, Option<String>) {
    let old_rows = criterion_rows(confirmed_spec);
    let mut changed: Vec<String> = Vec::new();
    let mut numbers: Vec<u64> = Vec::new();
    for (n, new) in criterion_rows(current_spec) {
        let old = old_rows.iter().find(|(m, _)| *m == n).map(|(_, text)| text.as_str());
        if old != Some(new.as_str()) {
            numbers.push(n);
            changed.push(format!("AC-{n} old: {}", old.unwrap_or("none")));
            changed.push(format!("AC-{n} new: {new}"));
        }
    }
    let (old, new) = (rest_blocks(confirmed_spec), rest_blocks(current_spec));
    let old: Vec<&str> = old.iter().map(String::as_str).collect();
    let new: Vec<&str> = new.iter().map(String::as_str).collect();
    let mut diff: Vec<String> = Vec::new();
    for change in similar::TextDiff::from_slices(&old, &new).iter_all_changes() {
        match change.tag() {
            similar::ChangeTag::Delete => diff.push(format!("- {}", change.value())),
            similar::ChangeTag::Insert => diff.push(format!("+ {}", change.value())),
            similar::ChangeTag::Equal => {}
        }
    }
    let join = |lines: Vec<String>| (!lines.is_empty()).then(|| lines.join("\n"));
    (numbers, join(changed), join(diff))
}

/// The Changes of a round: `AC-<n>` of each criterion of the pack block `## Changed criteria`, in the
/// order of the pack, then `AC-<n>` of each removed criterion, then `rest` when the block
/// `## Rest of the Spec` is not `none`.
pub fn round_changes(confirmed_spec: &str, current_spec: &str) -> Vec<String> {
    let (numbers, _, rest) = spec_blocks(confirmed_spec, current_spec);
    let mut out: Vec<String> = numbers.iter().map(|n| format!("AC-{n}")).collect();
    out.extend(
        removed_criteria(confirmed_spec, current_spec)
            .iter()
            .map(|n| format!("AC-{n}")),
    );
    if rest.is_some() {
        out.push("rest".to_string());
    }
    out
}

/// The `n` of each `AC-<n>` row of the `confirmed` Spec whose number has no row in the `current` one.
pub fn removed_criteria(confirmed: &str, current: &str) -> Vec<u64> {
    let now = criterion_numbers(current);
    criterion_numbers(confirmed)
        .into_iter()
        .filter(|n| !now.contains(n))
        .collect()
}

/// The current Criteria round of a ticket: `None` when the Spec did not change since confirmed.
pub fn current_round(config: &Config, sections: &[Section], state: &State) -> Option<Round> {
    let (old, new) = spec_change(config, sections, state)?;
    let description = match config.section("description").map(|d| find(sections, &d.title)) {
        Some(Lookup::Found(body)) => body,
        _ => "",
    };
    let spec = config.section("spec")?;
    Some(Round {
        id: criteria_round(description, old, new),
        confirmed_spec: latest(state, &spec.id)?.hash.clone(),
        changes: round_changes(old, new),
        spec_confirmation: state
            .confirmations
            .iter()
            .filter(|c| c.section.eq_ignore_ascii_case(&spec.id))
            .count() as u64,
    })
}

/// The current Criteria round with the `hash` of the latest confirmation of the Spec. The one value that
/// every reader of the unanswered records takes, so that none can forget the hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    /// The Criteria round, `c-` and 12 hex digits.
    pub id: String,
    /// The hash of the latest confirmation of the section `spec`.
    pub confirmed_spec: String,
    /// The count of the confirmations of the section `spec` in `state.json`.
    pub spec_confirmation: u64,
    /// The Changes of the round: `AC-<n>` of each changed or added criterion, then `rest` when the
    /// rest of the Spec changed.
    pub changes: Vec<String>,
}

/// The standing of a ticket; `records` are the finding records of its `findings.jsonl`. A Rejected change
/// of the current Criteria round stops Held, and a Criteria record of that round settles it.
pub fn standing(
    config: &Config,
    sections: &[Section],
    state: &State,
    records: &[serde_json::Map<String, serde_json::Value>],
) -> Standing {
    if !is_spec_level(config) {
        return Standing::NotSpec;
    }
    for def in config.sections.iter().filter(|s| s.owner != "generated") {
        let Some(c) = latest(state, &def.id) else {
            return Standing::NotSpec;
        };
        if c.text.is_none() || c.normal_form != NORMAL_FORM {
            return Standing::NotSpec;
        }
        let only_text = freshness(config, sections, c)
            .iter()
            .all(|r| matches!(r, Reason::Changed | Reason::DependencyChanged(_)));
        if !only_text {
            return Standing::NotSpec;
        }
    }
    let Some(description) = config.section("description") else {
        return Standing::NotSpec;
    };
    let confirmed = latest(state, &description.id).and_then(|c| c.text.as_deref());
    let (Some(confirmed), Lookup::Found(current)) = (confirmed, find(sections, &description.title)) else {
        return Standing::NotSpec;
    };
    let mut facts: Vec<String> = changes(confirmed, current).iter().map(fact).collect();
    if let Some((old, new)) = spec_texts(config, sections, state) {
        facts.extend(
            removed_criteria(old, new)
                .iter()
                .map(|n| format!("criterion AC-{n} removed since confirmed")),
        );
    }
    let round = current_round(config, sections, state);
    if facts.is_empty()
        && let Some(round) = &round
    {
        facts.extend(
            crate::triage::rejected_changes(records, round)
                .iter()
                .map(|(id, fate)| format!("criteria finding {id}: {fate}")),
        );
    }
    if !facts.is_empty() {
        return Standing::Waits(facts);
    }
    Standing::Held {
        settled: round
            .as_ref()
            .is_none_or(|round| crate::triage::has_criteria_record(records, &round.id)),
    }
}
