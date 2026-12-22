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

const PLACES_BEGIN: &str = "<!-- stapel:places:begin -->";

fn normal(lines: &[&str]) -> String {
    lines.join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The normal form of each place where a part stands, in text order.
pub fn part_texts(description: &str, part: &str) -> Vec<String> {
    let Some((_, label, _)) = PARTS.iter().find(|p| p.0 == part) else {
        return Vec::new();
    };
    let scanned = scan(description);
    let is_label = |s: &crate::ticket::Scanned| {
        !s.in_block
            && (PARTS.iter().any(|p| s.line.starts_with(p.1))
                || OTHER_LABELS.iter().any(|l| s.line.starts_with(l)))
    };
    let mut found = Vec::new();
    let mut at = 0;
    while at < scanned.len() {
        let s = &scanned[at];
        if s.in_block || !s.line.starts_with(label) {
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
            if !t.comment {
                lines.push(t.line.as_str());
            }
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
        if !s.comment {
            lines.push(s.line.as_str());
        }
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
    if delta_text(confirmed) != delta_text(current) {
        out.push(Change {
            part: "spec delta",
            kind: Kind::Changed,
        });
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
        Kind::Changed => "changed since confirmed",
        Kind::Missing => "missing",
        Kind::Twice => "stands twice",
    };
    format!("contract: {} {what}", change.part)
}

fn one_space(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The numbers of the `AC-<n>` rows of a Spec, in order of first appearance; each run of blanks counts as
/// one space.
fn criterion_numbers(spec: &str) -> Vec<u64> {
    let mut out = Vec::new();
    for line in spec.lines() {
        if let Some(n) = crate::brief::row_number(&one_space(line))
            && !out.contains(&n)
        {
            out.push(n);
        }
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

/// The standing of a ticket. Held leaves out the Rejected changes until the step that reads them.
pub fn standing(config: &Config, sections: &[Section], state: &State) -> Standing {
    if config.process.as_ref().map(|p| p.dialogs.as_str()) != Some("spec") {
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
    let spec = config.section("spec").and_then(|spec| {
        let confirmed = latest(state, &spec.id).and_then(|c| c.text.as_deref())?;
        match find(sections, &spec.title) {
            Lookup::Found(new) => Some((confirmed, new)),
            _ => None,
        }
    });
    if let Some((old, new)) = spec {
        facts.extend(
            removed_criteria(old, new)
                .iter()
                .map(|n| format!("criterion AC-{n} removed since confirmed")),
        );
    }
    if !facts.is_empty() {
        return Standing::Waits(facts);
    }
    let spec_changed = spec.is_some_and(|(old, new)| one_space(old) != one_space(new));
    Standing::Held {
        settled: !spec_changed,
    }
}
