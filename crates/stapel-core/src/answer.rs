//! The reader of the answer (STP-76): the newest Question record of a Transcript, or the reason why
//! there is none.
//!
//! A Transcript is the session record of the main agent (`transcript_path` of the hook payload), one
//! JSON object a line. The newest Person's input counts: a Question record, a typed message (a
//! `user` line, a local command of a `system` line, a queued message) or a refusal. The file is read from its end, block by block, over at most `MAX_READ` bytes.

use serde_json::Value;
use std::collections::HashSet;
use std::fmt;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// The refusal of `--answer` with another kind than `decision`.
pub const ONLY_DECISION: &str = "--answer: only --kind decision has it";

/// The refusal of a value of `--answer` that is no whole number from 1 to 99.
pub const BAD_NUMBER: &str = "--answer: must be a whole number from 1 to 99";

/// The number of `--answer`: 1 to 99 in digits, with no sign and no leading zero.
pub fn answer_number(text: &str) -> Option<u32> {
    if text.is_empty() || text.len() > 2 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok().filter(|n| (1..=99).contains(n)).filter(|n| n.to_string() == text)
}

/// Whether `question` holds `key` as a whole word, in any case: the characters around it are no letters,
/// digits, `-` or `_` (STP-80 AC-25).
pub fn names_ticket(question: &str, key: &str) -> bool {
    if key.is_empty() {
        return false;
    }
    let text = question.to_lowercase();
    let key = key.to_lowercase();
    let word = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    text.match_indices(&key).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + key.len()..].chars().next();
        !before.is_some_and(word) && !after.is_some_and(word)
    })
}

/// Whether `label` starts with a declining word as a whole word, in any case: `no`, `not`, `do not`,
/// `don't`, `cancel`, `skip`, `нет`, `не` or `отмена`; `’` counts as `'` (STP-80 AC-26).
pub fn declines(label: &str) -> bool {
    let text = label.to_lowercase().replace('\u{2019}', "'");
    let mut words = text
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty());
    match words.next() {
        Some("do") => words.next() == Some("not"),
        Some(w) => matches!(
            w,
            "no" | "not" | "don't" | "cancel" | "skip" | "\u{43d}\u{435}\u{442}" | "\u{43d}\u{435}" | "\u{43e}\u{442}\u{43c}\u{435}\u{43d}\u{430}"
        ),
        None => false,
    }
}

/// The most that is read from the end of a Transcript: 64 MiB.
pub const MAX_READ: u64 = 64 * 1024 * 1024;

const BLOCK: u64 = 1024 * 1024;

/// One question of a Question record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub question: String,
    /// The labels of the options it offered, in their order.
    pub options: Vec<String>,
    pub multi_select: bool,
    /// The text of `answers` for it, word for word.
    pub answer: Option<String>,
    /// The Chosen answer: `answer` when it is the label of an option (with `multi_select`, labels of
    /// its options in their order joined by `, `).
    pub chosen: Option<String>,
}

/// A Question record of a Transcript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionRecord {
    /// The `tool_use_id` of the record.
    pub id: String,
    pub questions: Vec<Question>,
}

/// Why there is no Question record that can permit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoAnswer {
    NoDialog,
    TypedAfter,
    RefusedAfter,
    Unreadable,
}

impl fmt::Display for NoAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            NoAnswer::NoDialog => "no question dialog in this session",
            NoAnswer::TypedAfter => "the person wrote a message after the question dialog",
            NoAnswer::RefusedAfter => "the person refused a dialog after the question dialog",
            NoAnswer::Unreadable => "the transcript cannot be read",
        })
    }
}

impl std::error::Error for NoAnswer {}

enum Input {
    Question(QuestionRecord),
    Typed,
    Refusal,
}

fn labels_chosen(answer: &str, labels: &[String], from: usize) -> bool {
    if answer.is_empty() {
        return false;
    }
    for (i, label) in labels.iter().enumerate().skip(from) {
        let Some(rest) = answer.strip_prefix(label.as_str()) else {
            continue;
        };
        if rest.is_empty() {
            return true;
        }
        if let Some(rest) = rest.strip_prefix(", ") {
            if labels_chosen(rest, labels, i + 1) {
                return true;
            }
        }
    }
    false
}

fn chosen_of(answer: &str, labels: &[String], multi: bool) -> bool {
    if multi {
        labels_chosen(answer, labels, 0)
    } else {
        labels.iter().any(|l| l == answer)
    }
}

fn tool_result_id(v: &Value) -> Option<&str> {
    v.pointer("/message/content")?
        .as_array()?
        .iter()
        .find(|i| i.get("type").and_then(Value::as_str) == Some("tool_result"))?
        .get("tool_use_id")?
        .as_str()
}

/// Whether a `user` line is a typed line of the person: no meta line, no compaction summary, an
/// `origin.kind` that is `human` or absent, content that is not empty, and a first text that does
/// not start like a notice or an output of a command. Commands, interruptions and pictures count.
fn is_typed_line(v: &Value) -> bool {
    let flag = |k: &str| v.get(k).and_then(Value::as_bool) == Some(true);
    if flag("isMeta") || flag("isSidechain") || flag("isCompactSummary") {
        return false;
    }
    if v.pointer("/origin/kind").is_some_and(|k| k.as_str() != Some("human")) {
        return false;
    }
    let text = match v.pointer("/message/content") {
        Some(Value::String(s)) if s.is_empty() => return false,
        Some(Value::String(s)) => Some(s.as_str()),
        Some(Value::Array(items)) if items.is_empty() => return false,
        Some(Value::Array(items)) => items
            .iter()
            .find(|i| i.get("type").and_then(Value::as_str) == Some("text"))
            .and_then(|i| i.get("text").and_then(Value::as_str)),
        _ => return false,
    };
    const EXCLUDED: [&str; 5] = [
        "<task-notification>",
        "<local-command-stdout>",
        "<local-command-stderr>",
        "<bash-stdout>",
        "<bash-stderr>",
    ];
    text.map_or(true, |t| !EXCLUDED.iter().any(|e| t.starts_with(e)))
}

/// A message the person typed while the agent worked: a queued command of any mode but
/// `task-notification` (an absent mode counts, the safe side) whose origin is human or absent.
fn is_queued_prompt(v: &Value) -> bool {
    let a = &v["attachment"];
    a.get("type").and_then(Value::as_str) == Some("queued_command")
        && a.get("commandMode").and_then(Value::as_str) != Some("task-notification")
        && a.pointer("/origin/kind")
            .map_or(true, |k| k.as_str() == Some("human"))
}

/// A local command of the person: a `system` line, no meta line, of the subtype `local_command`,
/// whose content starts with `<command-name>` or `<command-message>`.
fn is_local_command(v: &Value) -> bool {
    v.get("isMeta").and_then(Value::as_bool) != Some(true)
        && v.get("subtype").and_then(Value::as_str) == Some("local_command")
        && v.get("content")
            .and_then(Value::as_str)
            .is_some_and(|c| c.starts_with("<command-name>") || c.starts_with("<command-message>"))
}

fn classify(v: &Value, pending: &mut HashSet<String>) -> Option<Input> {
    if !v.is_object() {
        return None;
    }
    if v.get("isSidechain").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    match v.get("type").and_then(Value::as_str) {
        Some("assistant") => {
            let asked = v
                .pointer("/message/content")
                .and_then(Value::as_array)
                .is_some_and(|items| {
                    items.iter().any(|i| {
                        i.get("type").and_then(Value::as_str) == Some("tool_use")
                            && i.get("name").and_then(Value::as_str) == Some("AskUserQuestion")
                            && i.get("id")
                                .and_then(Value::as_str)
                                .is_some_and(|id| pending.contains(id))
                    })
                });
            return asked.then_some(Input::Refusal);
        }
        Some("attachment") => return is_queued_prompt(v).then_some(Input::Typed),
        Some("system") => return is_local_command(v).then_some(Input::Typed),
        Some("user") => {}
        _ => return None,
    }
    let from_person = v
        .pointer("/permissionDecision/source")
        .and_then(Value::as_str)
        .is_some_and(|s| s.starts_with("user"));
    let result = tool_result_id(v);
    if let (Some(id), true) = (result, from_person) {
        let tr = v.get("toolUseResult");
        let questions = tr.and_then(|t| t.get("questions")).and_then(Value::as_array);
        let answers = tr.and_then(|t| t.get("answers")).and_then(Value::as_object);
        if let (Some(questions), Some(answers)) = (questions, answers) {
            let questions = questions
                .iter()
                .map(|q| {
                    let text = q.get("question").and_then(Value::as_str).unwrap_or("");
                    let options: Vec<String> = q
                        .get("options")
                        .and_then(Value::as_array)
                        .map(|a| {
                            a.iter()
                                .filter_map(|o| o.get("label").and_then(Value::as_str))
                                .map(str::to_string)
                                .collect()
                        })
                        .unwrap_or_default();
                    let multi_select =
                        q.get("multiSelect").and_then(Value::as_bool) == Some(true);
                    let answer = answers.get(text).and_then(Value::as_str).map(str::to_string);
                    let chosen = answer
                        .as_deref()
                        .filter(|a| chosen_of(a, &options, multi_select))
                        .map(str::to_string);
                    Question {
                        question: text.to_string(),
                        options,
                        multi_select,
                        answer,
                        chosen,
                    }
                })
                .collect();
            return Some(Input::Question(QuestionRecord {
                id: id.to_string(),
                questions,
            }));
        }
        let rejected = v.pointer("/permissionDecision/decision").and_then(Value::as_str)
            == Some("reject");
        if rejected || tr.is_some_and(|t| t.get("questions").is_some()) {
            return Some(Input::Refusal);
        }
        pending.insert(id.to_string());
        return None;
    }
    if let Some(id) = result {
        // The result of a call the person may have dismissed: its call decides.
        pending.insert(id.to_string());
        return None;
    }
    if is_typed_line(v) {
        return Some(Input::Typed);
    }
    None
}

/// Read the newest Person's input of the Transcript at `path`: the Question record, or the reason.
pub fn newest_answer(path: &Path) -> Result<QuestionRecord, NoAnswer> {
    let mut file = std::fs::File::open(path).map_err(|_| NoAnswer::Unreadable)?;
    let len = file
        .metadata()
        .map_err(|_| NoAnswer::Unreadable)?
        .len();
    let floor = len.saturating_sub(MAX_READ);
    let mut pos = len;
    // The start of a line whose beginning is not read yet.
    let mut carry: Vec<u8> = Vec::new();
    let mut after_bad = false;
    // Ids of results that no rule above took; a question dialog among their calls is a refusal.
    let mut pending: HashSet<String> = HashSet::new();
    while pos > floor {
        let start = pos.saturating_sub(BLOCK).max(floor);
        let mut data = vec![0u8; usize::try_from(pos - start).map_err(|_| NoAnswer::Unreadable)?];
        file.seek(SeekFrom::Start(start))
            .and_then(|_| file.read_exact(&mut data))
            .map_err(|_| NoAnswer::Unreadable)?;
        data.extend_from_slice(&carry);
        pos = start;
        // Without the start of the file the first line is partial: keep it for the next block.
        let body_from = if pos > 0 {
            match data.iter().position(|&b| b == b'\n') {
                Some(i) => {
                    carry = data[..i].to_vec();
                    i + 1
                }
                None => {
                    carry = data;
                    continue;
                }
            }
        } else {
            carry = Vec::new();
            0
        };
        for line in data[body_from..].split(|&b| b == b'\n').rev() {
            if line.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            let Ok(v) = serde_json::from_slice::<Value>(line) else {
                after_bad = true;
                continue;
            };
            match classify(&v, &mut pending) {
                Some(Input::Question(r)) => {
                    return if after_bad {
                        Err(NoAnswer::Unreadable)
                    } else {
                        Ok(r)
                    };
                }
                Some(Input::Typed) => return Err(NoAnswer::TypedAfter),
                Some(Input::Refusal) => return Err(NoAnswer::RefusedAfter),
                None => {}
            }
        }
    }
    if floor == 0 {
        Err(NoAnswer::NoDialog)
    } else {
        Err(NoAnswer::Unreadable)
    }
}
