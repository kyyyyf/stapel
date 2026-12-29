//! STP-83: the kind of a ticket, the line `**Kind:** refactor` of the Frame.

use crate::config::Config;
use crate::contract::part_texts;
use crate::ticket::{Lookup, Section, find};
use std::path::Path;

/// What the Frame says about the kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KindLine {
    /// No `**Kind` line.
    None,
    /// The line `**Kind:** refactor`.
    Refactor,
    /// A line with another value; the value, as the line has it with each run of blanks as one space.
    Unknown(String),
    /// Two or more `**Kind` lines.
    Twice,
}

/// The value of a `**Kind` line in its normal form.
fn value_of(text: &str) -> String {
    let rest = text.strip_prefix("**Kind").unwrap_or(text);
    let rest = rest.trim_start_matches([':', '*']);
    rest.trim().to_string()
}

/// The kind line of a Description.
pub fn kind_of(description: &str) -> KindLine {
    let lines = part_texts(description, "kind");
    match lines.as_slice() {
        [] => KindLine::None,
        [one] => match value_of(one).as_str() {
            "refactor" => KindLine::Refactor,
            other => KindLine::Unknown(other.to_string()),
        },
        _ => KindLine::Twice,
    }
}

/// The fact of a kind line that is not allowed, at every level of `[process] dialogs`.
pub fn fact(kind: &KindLine) -> Option<String> {
    match kind {
        KindLine::None | KindLine::Refactor => None,
        KindLine::Unknown(value) => Some(format!("contract: kind unknown: {value}").trim_end().to_string()),
        KindLine::Twice => Some("contract: kind stands twice".to_string()),
    }
}

/// The fact about the kind line of the Description in `sections`, if it is not allowed.
pub fn broken_fact(config: &Config, sections: &[Section]) -> Option<String> {
    let def = config.section("description")?;
    let Lookup::Found(description) = find(sections, &def.title) else {
        return None;
    };
    fact(&kind_of(description))
}

/// The labels (`step <n>`) of the Marked steps of the Plan text: a line `<n>. Refactor: …` at the start of
/// a line. Another case of the word is no mark.
pub fn marked_labels(plan: &str) -> Vec<String> {
    plan.lines()
        .filter_map(|line| {
            let (number, text) = line.split_once(". ")?;
            if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            text.starts_with("Refactor:")
                .then(|| format!("step {}", number.trim_start_matches('0')))
        })
        .collect()
}

/// The Marked steps of a Refactor ticket, as its `ticket.md` in the working tree has them; `None` when the
/// ticket is no Refactor ticket or its files cannot be read.
pub fn marks_of(root: &Path, key: &str) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(root.join(".stapel/stapel.toml")).ok()?;
    let config = Config::parse_at(&text, root).ok()?;
    let ticket = crate::ticket::read(&crate::tickets::tickets_dir(root).join(key).join("ticket.md")).ok()?;
    let sections = crate::ticket::parse(&ticket);
    let Lookup::Found(description) = find(&sections, &config.section("description")?.title) else {
        return None;
    };
    if kind_of(description) != KindLine::Refactor {
        return None;
    }
    let plan = match find(&sections, &config.section("plan")?.title) {
        Lookup::Found(plan) => plan,
        _ => "",
    };
    Some(marked_labels(plan))
}
