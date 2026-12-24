//! Seen reviews (STP-80 AC-23, AC-24): a review counts at a close with no dialog only when a reviewer agent
//! read its pack. The hook `subagent-stop` writes one line of `stapel/reviews.jsonl` in the common git folder
//! for each pack that the transcript of a reviewer agent reads; the close asks for the Counted reviews that
//! have none.

use crate::config::Config;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// The agent types whose reading of a pack makes a Seen review.
pub const REVIEWER_TYPES: [&str; 3] = ["stapel-reviewer", "stapel-external-reviewer", "stapel-spec-reviewer"];

const REVIEW_FOLDER: &str = ".stapel/scratch/review/";

/// A transcript above this size is passed over.
const MAX_TRANSCRIPT: u64 = 256 * 1024 * 1024;

/// One Seen review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    /// The review folder, such as `STP-80-r1`.
    pub name: String,
    pub agent: String,
    /// The `round:` value of the pack.
    pub round: String,
    /// The `head:` value of the pack, empty when it has none.
    pub head: String,
}

/// The file `stapel/reviews.jsonl` in the common git folder of the repository at `root`.
pub fn seen_file(root: &Path) -> Option<PathBuf> {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let common = String::from_utf8_lossy(&out.stdout);
    let common = common.trim_end();
    (!common.is_empty()).then(|| PathBuf::from(common).join("stapel/reviews.jsonl"))
}

/// The Seen reviews of the repository at `root`; a line that is no record is passed over, and so is a file
/// that cannot be read.
pub fn read(root: &Path) -> Vec<Seen> {
    let Some(text) = seen_file(root).and_then(|p| std::fs::read_to_string(p).ok()) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| {
            let Value::Object(m) = serde_json::from_str::<Value>(line).ok()? else {
                return None;
            };
            let text = |k: &str| m.get(k).and_then(Value::as_str).map(str::to_string);
            Some(Seen {
                name: text("name")?,
                agent: text("agent")?,
                round: text("round")?,
                head: text("head").unwrap_or_default(),
            })
        })
        .collect()
}

/// The review folder and the pack text of a path that a reader opened: the path must end in
/// `.stapel/scratch/review/<name>/pack.md`.
fn folder_of(path: &str) -> Option<&str> {
    let at = path.rfind(REVIEW_FOLDER)?;
    if at > 0 && !path[..at].ends_with('/') {
        return None;
    }
    let rest = path[at + REVIEW_FOLDER.len()..].strip_suffix("/pack.md")?;
    (!rest.is_empty() && !rest.contains('/') && rest != "." && rest != "..").then_some(rest)
}

/// The canonical top folder and the canonical common git folder of the checkout at `dir`.
fn checkout_of(dir: &Path) -> Option<(PathBuf, PathBuf)> {
    let git = |arg: &str| -> Option<PathBuf> {
        let out = std::process::Command::new("git")
            .args(["rev-parse", "--path-format=absolute", arg])
            .current_dir(dir)
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let text = text.trim_end();
        (!text.is_empty()).then(|| PathBuf::from(text).canonicalize().ok())?
    };
    Some((git("--show-toplevel")?, git("--git-common-dir")?))
}

/// The packs that a transcript reads with the tool `Read`, as absolute paths in the order of first reading.
fn packs_read(transcript: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for line in transcript.lines() {
        let Ok(Value::Object(m)) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(content) = m
            .get("message")
            .and_then(|m| m.get("content"))
            .and_then(Value::as_array)
        else {
            continue;
        };
        for item in content {
            if item.get("type").and_then(Value::as_str) != Some("tool_use")
                || item.get("name").and_then(Value::as_str) != Some("Read")
            {
                continue;
            }
            let Some(path) = item
                .get("input")
                .and_then(|i| i.get("file_path"))
                .and_then(Value::as_str)
            else {
                continue;
            };
            let path = PathBuf::from(path);
            if path.is_absolute() && folder_of(&path.to_string_lossy()).is_some() && !out.contains(&path) {
                out.push(path);
            }
        }
    }
    out
}

/// The value of the line `round:` or `head:` of a pack, with or without a leading `- `.
fn pack_value(pack: &str, label: &str) -> Option<String> {
    pack.lines().find_map(|l| {
        let l = l.strip_prefix("- ").unwrap_or(l);
        l.strip_prefix(label)?.strip_prefix(": ").map(|v| v.trim().to_string())
    })
}

/// Adds a Seen review for each pack that the transcript at `transcript` reads, when `agent` is a reviewer
/// agent. Any fault adds none.
pub fn record(root: &Path, agent: &str, transcript: &Path) -> Option<()> {
    if !REVIEWER_TYPES.contains(&agent) {
        return None;
    }
    let meta = std::fs::metadata(transcript).ok()?;
    if !meta.is_file() || meta.len() > MAX_TRANSCRIPT {
        return None;
    }
    let bytes = std::fs::read(transcript).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let (_, common) = checkout_of(root)?;
    let file = seen_file(root)?;
    let existing = std::fs::read_to_string(&file).unwrap_or_default();
    let mut lines = String::new();
    let mut done: Vec<PathBuf> = Vec::new();
    for path in packs_read(&text) {
        // The pack is read at the path of the transcript, when that is a review folder at the top of a
        // Checkout of this clone.
        let Ok(real) = path.canonicalize() else {
            continue;
        };
        if done.contains(&real) {
            continue;
        }
        let Some(name) = folder_of(&real.to_string_lossy()).map(str::to_string) else {
            continue;
        };
        let Some(base) = real.ancestors().nth(5) else {
            continue;
        };
        match checkout_of(base) {
            Some((top, c)) if top == base && c == common => {}
            _ => continue,
        }
        done.push(real.clone());
        let Ok(pack) = std::fs::read_to_string(&real) else {
            continue;
        };
        let Some(round) = pack_value(&pack, "round") else {
            continue;
        };
        let head = pack_value(&pack, "head").unwrap_or_default();
        let line = serde_json::json!({ "v": 1, "name": name, "agent": agent, "round": round, "head": head });
        let line = format!("{line}\n");
        // A line that the file has already is not added again.
        if existing.contains(&line) || lines.contains(&line) {
            continue;
        }
        lines.push_str(&line);
    }
    if lines.is_empty() {
        return None;
    }
    std::fs::create_dir_all(file.parent()?).ok()?;
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(file).ok()?;
    f.write_all(lines.as_bytes()).ok()
}

/// A Counted review: its review folder and the `round:` value of its pack.
type Counted = (String, String);

/// The Counted reviews of a ticket: the current Criteria round when it has a Criteria record, the newest
/// whole code review round with a record, and the newest merge round with a record.
pub fn counted(
    key: &str,
    criteria_round: Option<&str>,
    records: &[Map<String, Value>],
) -> Vec<Counted> {
    let mut out: Vec<Counted> = Vec::new();
    if let Some(round) = criteria_round {
        out.push((format!("{key}-criteria"), round.to_string()));
    }
    let whole = crate::review::finding_round(records);
    if whole > 0 {
        out.push((format!("{key}-r{whole}"), whole.to_string()));
    }
    let merge = records
        .iter()
        .filter(|m| !m.contains_key("kind") && m.get("stage").and_then(Value::as_str) == Some("code-review"))
        .filter_map(|m| m.get("round").and_then(Value::as_str))
        .rfind(|r| r.starts_with("merge:"));
    if let Some(round) = merge {
        out.push((format!("{key}-rmerge"), round.to_string()));
    }
    out
}

/// The folders of the `counted` reviews that have no Seen review in `seen`.
pub fn unseen(counted: &[Counted], seen: &[Seen]) -> Vec<String> {
    counted
        .iter()
        .filter(|(name, round)| !seen.iter().any(|s| &s.name == name && &s.round == round))
        .map(|(name, _)| name.clone())
        .collect()
}

/// The folders of the Counted reviews of `key` that no reviewer agent read; none when the project is not at
/// the level `spec`.
pub fn missing(
    root: &Path,
    config: &Config,
    key: &str,
    criteria_round: Option<&str>,
    records: &[Map<String, Value>],
) -> Vec<String> {
    if !crate::contract::is_spec_level(config) {
        return Vec::new();
    }
    let counted = counted(key, criteria_round, records);
    if counted.is_empty() {
        return Vec::new();
    }
    unseen(&counted, &read(root))
}
