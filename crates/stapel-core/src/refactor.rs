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

/// How many entries of the list of changed old tests are shown.
const SHOWN: usize = 20;

/// One Changed old test of a commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldChange {
    /// The full id of the commit.
    pub sha: String,
    /// The step label of the subject, when it has one.
    pub label: Option<String>,
    /// `<path>::<name>` of a test, `<path>` alone of Test support.
    pub what: String,
    /// The Reason; `None` when the commit gives none.
    pub reason: Option<String>,
}

/// A commit that changes old tests and gives no Reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unexplained {
    pub sha: String,
    pub label: Option<String>,
    pub names: Vec<String>,
}

/// The Changed old tests of the Range of a Refactor ticket, oldest commit first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OldTests {
    pub changes: Vec<OldChange>,
}

fn short(sha: &str) -> &str {
    &sha[..sha.len().min(7)]
}

impl OldTests {
    /// The commits with a Changed old test and no Reason, each with the names it changes.
    pub fn unexplained(&self) -> Vec<Unexplained> {
        let mut out: Vec<Unexplained> = Vec::new();
        for c in self.changes.iter().filter(|c| c.reason.is_none()) {
            match out.last_mut() {
                Some(last) if last.sha == c.sha => last.names.push(c.what.clone()),
                _ => out.push(Unexplained {
                    sha: c.sha.clone(),
                    label: c.label.clone(),
                    names: vec![c.what.clone()],
                }),
            }
        }
        out
    }

    /// The text of a failing commit, as `stapel check` prints it after `old tests: fail: <sha> `.
    pub fn fail_text(unexplained: &Unexplained) -> String {
        format!(
            "changes {}; add a line history: <reason>",
            crate::outcomes::named(&unexplained.names)
        )
    }

    /// The lines that `stapel check` prints: a line for each commit with no Reason, else the count and
    /// the entries, else `old tests: unchanged`.
    pub fn lines(&self) -> Vec<String> {
        let failing = self.unexplained();
        if !failing.is_empty() {
            return failing
                .iter()
                .map(|u| format!("old tests: fail: {} {}", short(&u.sha), Self::fail_text(u)))
                .collect();
        }
        if self.changes.is_empty() {
            return vec!["old tests: unchanged".to_string()];
        }
        let mut lines = vec![format!("old tests: {} changed", self.changes.len())];
        for c in self.changes.iter().take(SHOWN) {
            let reason: String = c
                .reason
                .as_deref()
                .unwrap_or("")
                .chars()
                .take(200)
                .map(|ch| if ch.is_control() { ' ' } else { ch })
                .collect();
            lines.push(format!("  {} by {}: {reason}", c.what, short(&c.sha)));
        }
        if self.changes.len() > SHOWN {
            lines.push(format!("  and {} more", self.changes.len() - SHOWN));
        }
        lines
    }
}

/// The Reason of a commit message: a RED has `RED`, else the text of its `history:` line, else
/// `spec change` when the message holds `spec change:`.
fn reason_of(key: &str, message: &str) -> Option<String> {
    use crate::steps::{Marker, history_reason, parse_subject};
    let subject = message.lines().next().unwrap_or("");
    if matches!(parse_subject(key, subject), Some((_, Marker::Red))) {
        return Some("RED".to_string());
    }
    history_reason(message).or_else(|| message.contains("spec change:").then(|| "spec change".to_string()))
}

/// A change of `git diff-tree --raw -z`: the modes and ids before and after, the status letter and the path.
struct Raw {
    old_mode: String,
    new_mode: String,
    old: String,
    new: String,
    status: char,
    path: String,
}

fn raw_changes(bytes: &[u8]) -> Vec<Raw> {
    let mut out = Vec::new();
    let mut fields = bytes.split(|b| *b == 0);
    while let Some(meta) = fields.next() {
        let Some(path) = fields.next() else { break };
        let meta = String::from_utf8_lossy(meta);
        let parts: Vec<&str> = meta.trim_start_matches(':').split(' ').collect();
        if parts.len() < 5 {
            continue;
        }
        out.push(Raw {
            old_mode: parts[0].to_string(),
            new_mode: parts[1].to_string(),
            old: parts[2].to_string(),
            new: parts[3].to_string(),
            status: parts[4].chars().next().unwrap_or('M'),
            path: String::from_utf8_lossy(path).into_owned(),
        });
    }
    out
}

/// Whether `path` is under `crates/<package>/tests/`: Test support when it is no test.
fn under_crate_tests(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() >= 4 && parts[0] == "crates" && parts[2] == "tests"
}

fn blob(root: &Path, id: &str) -> Vec<u8> {
    crate::steps::git(root, &["cat-file", "blob", id]).unwrap_or_default()
}

/// The Changed old tests of the change `raw` of one commit, as names; each file is compared with itself.
fn changed_in(root: &Path, raw: &Raw) -> Vec<String> {
    let support = under_crate_tests(&raw.path);
    let rust = raw.path.ends_with(".rs");
    if raw.status == 'A' {
        return Vec::new();
    }
    let mode_changed = raw.old_mode != raw.new_mode;
    if !rust {
        let changed = raw.old != raw.new || mode_changed;
        return if support && changed { vec![raw.path.clone()] } else { Vec::new() };
    }
    let old_bytes = blob(root, &raw.old);
    let new_bytes = if raw.status == 'D' { Vec::new() } else { blob(root, &raw.new) };
    let (Ok(old_text), Ok(new_text)) = (String::from_utf8(old_bytes.clone()), String::from_utf8(new_bytes.clone()))
    else {
        let changed = old_bytes != new_bytes || mode_changed;
        return if support && changed { vec![raw.path.clone()] } else { Vec::new() };
    };
    let (old_tests, old_rest) = crate::rust_tests::tests_and_rest(&old_text);
    let (mut new_tests, new_rest) = crate::rust_tests::tests_and_rest(&new_text);
    let mut names = Vec::new();
    if support && (old_rest != new_rest || (raw.status != 'D' && mode_changed)) {
        names.push(raw.path.clone());
    }
    for test in old_tests {
        match new_tests.iter().position(|t| *t == test) {
            Some(at) => {
                new_tests.remove(at);
            }
            None => names.push(format!("{}::{}", raw.path, test.0)),
        }
    }
    names
}

/// The Changed old tests of the Range of the ticket `key` at `at`, or `None` when it is no Refactor ticket.
pub fn old_tests_of(
    root: &Path,
    key: &str,
    at: &str,
    bounds: crate::build_inputs::Bounds,
) -> Result<Option<OldTests>, String> {
    if marks_of(root, key).is_none() {
        return Ok(None);
    }
    let mut changes = Vec::new();
    for sha in crate::build_inputs::range(root, key, at, bounds)? {
        let text = crate::steps::git_text(root, &["log", "-1", "--format=%P%x00%B", &sha])?;
        let (parents, message) = text.split_once('\0').unwrap_or(("", ""));
        let Some(parent) = parents.split_whitespace().next() else {
            continue;
        };
        let raw = crate::steps::git(
            root,
            &["diff-tree", "-r", "-z", "--raw", "--no-renames", "--no-ext-diff", parent, &sha],
        )?;
        let reason = reason_of(key, message);
        let subject = message.lines().next().unwrap_or("");
        let label = crate::steps::parse_subject_of(key, subject, true).map(|(label, _)| label);
        for change in raw_changes(&raw) {
            for what in changed_in(root, &change) {
                changes.push(OldChange {
                    sha: sha.clone(),
                    label: label.clone(),
                    what,
                    reason: reason.clone(),
                });
            }
        }
    }
    Ok(Some(OldTests { changes }))
}
