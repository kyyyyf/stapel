//! STP-75: the Contract of a Description (the risk tags, the non-goals, the promise, the not promised and
//! the Delta) and the changes between two texts of it.

use crate::ticket::scan;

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
