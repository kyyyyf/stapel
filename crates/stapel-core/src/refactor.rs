//! STP-83: the kind of a ticket, the line `**Kind:** refactor` of the Frame.

use crate::config::Config;
use crate::contract::part_texts;
use crate::ticket::{Lookup, Section, find};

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
