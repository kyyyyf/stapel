//! Ticket folders under `.stapel/tickets/` and their keys (STP-2 AC-1, AC-4).

use crate::config::Config;
use std::path::{Path, PathBuf};

pub fn tickets_dir(root: &Path) -> PathBuf {
    root.join(".stapel/tickets")
}

/// The number in a folder name that matches `tickets.key`, compared without case; leading zeros
/// are ignored.
pub fn key_number(config: &Config, name: &str) -> Option<u64> {
    let (prefix, suffix) = config.tickets.key.split_once("{n}")?;
    let lower = name.to_lowercase();
    let rest = lower.strip_prefix(&prefix.to_lowercase())?;
    let digits = rest.strip_suffix(&suffix.to_lowercase())?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn largest_in_folder(config: &Config, dir: &Path) -> u64 {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| key_number(config, &e.file_name().to_string_lossy()))
        .max()
        .unwrap_or(0)
}

/// The key of the next ticket: one more than the largest number among the ticket folders here, in
/// each worktree that is not prunable, in each local and remote-tracking branch, and in the names
/// of those branches.
pub fn next_key(config: &Config, root: &Path) -> String {
    let mut largest = largest_in_folder(config, &tickets_dir(root));
    for wt in crate::parallel::worktrees(root) {
        if !wt.prunable {
            largest = largest.max(largest_in_folder(config, &tickets_dir(&wt.path)));
        }
    }
    for branch in crate::parallel::branches(root) {
        let names = crate::parallel::branch_ticket_names(root, &branch.full_ref);
        largest = names
            .iter()
            .chain(std::iter::once(&branch.name))
            .filter_map(|n| key_number(config, n))
            .fold(largest, u64::max);
    }
    config
        .tickets
        .key
        .replace("{n}", &(largest + 1).to_string())
}

use crate::state::{Loaded, State, load};

/// What a ticket folder's `state.json` says about the ticket.
#[derive(Debug)]
pub enum Status {
    Open(State),
    Closed(State),
    /// STP-1 format, without `schema_version`.
    Legacy(serde_json::Value),
    Unreadable(String),
}

#[derive(Debug)]
pub struct Ticket {
    /// The folder name, which is the key.
    pub key: String,
    pub dir: PathBuf,
    pub status: Status,
}

impl Ticket {
    /// The text of the Plan section of this ticket, under the title that the `stapel.toml` of its own
    /// checkout gives the section `plan`. None when the config or `ticket.md` cannot be read, or the
    /// section is missing or twice there: a reader then stays on the safe side.
    pub fn plan_body(&self) -> Option<String> {
        let root = self.dir.parent()?.parent()?.parent()?;
        let text = std::fs::read_to_string(root.join(".stapel/stapel.toml")).ok()?;
        let config = Config::parse_at(&text, root).ok()?;
        let title = config.section("plan")?.title.clone();
        let ticket = crate::ticket::read(&self.dir.join("ticket.md")).ok()?;
        let sections = crate::ticket::parse(&ticket);
        match crate::ticket::find(&sections, &title) {
            crate::ticket::Lookup::Found(body) => Some(body.to_string()),
            _ => None,
        }
    }

    /// The text of the Plan section of this ticket as the `HEAD` of its checkout has it, under the
    /// title that the `stapel.toml` at `HEAD` gives the section `plan` (STP-81 AC-18). When `HEAD` does
    /// not have `stapel.toml` or `ticket.md` (git answers `missing`), the file of the checkout takes
    /// the place of that file alone. When git cannot be started, ends early or answers in another
    /// form, both files of the checkout count, as `plan_body` reads them. None when a file cannot be
    /// read or parsed, or the section is missing or twice there. One `git cat-file --batch` reads
    /// both files.
    pub fn plan_body_at_head(&self) -> Option<String> {
        let root = self.dir.parent()?.parent()?.parent()?;
        let name = self.dir.file_name()?.to_str()?;
        let paths = [
            ".stapel/stapel.toml".to_string(),
            format!(".stapel/tickets/{name}/ticket.md"),
        ];
        let Some((toml, ticket)) = batch_at_head(root, &paths) else {
            return self.plan_body();
        };
        let toml = match toml {
            Some(text) => text,
            None => std::fs::read_to_string(root.join(".stapel/stapel.toml")).ok()?,
        };
        let ticket = match ticket {
            Some(text) => text,
            None => crate::ticket::read(&self.dir.join("ticket.md")).ok()?,
        };
        let config = Config::parse_at(&toml, root).ok()?;
        let title = config.section("plan")?.title.clone();
        let sections = crate::ticket::parse(&ticket);
        match crate::ticket::find(&sections, &title) {
            crate::ticket::Lookup::Found(body) => Some(body.to_string()),
            _ => None,
        }
    }
}

/// The two files `paths` (from `root`) as `HEAD` has them, from one `git cat-file --batch`: each is
/// `None` when git answers `missing`. The outer `None` is any other answer: git did not run, or a
/// path is no UTF-8 text blob.
fn batch_at_head(root: &Path, paths: &[String; 2]) -> Option<(Option<String>, Option<String>)> {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::process::{Command, Stdio};
    let mut child = Command::new("git")
        .args(["cat-file", "--batch"])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdin = child.stdin.take()?;
    let request: String = paths.iter().map(|p| format!("HEAD:./{p}\n")).collect();
    let sent = stdin.write_all(request.as_bytes());
    drop(stdin);
    let answers = (|| {
        sent.ok()?;
        let mut out = BufReader::new(child.stdout.take()?);
        let mut answers: Vec<Option<String>> = Vec::new();
        for _ in paths {
            let mut line = String::new();
            out.read_line(&mut line).ok()?;
            let line = line.trim_end_matches('\n');
            if line.ends_with(" missing") {
                answers.push(None);
                continue;
            }
            let mut parts = line.split(' ');
            let (_, kind, size) = (parts.next()?, parts.next()?, parts.next()?);
            if kind != "blob" || parts.next().is_some() {
                return None;
            }
            let size: usize = size.parse().ok()?;
            let mut bytes = vec![0u8; size];
            out.read_exact(&mut bytes).ok()?;
            let mut end = [0u8; 1];
            out.read_exact(&mut end).ok()?;
            answers.push(Some(String::from_utf8(bytes).ok()?));
        }
        let mut it = answers.into_iter();
        Some((it.next()?, it.next()?))
    })();
    let _ = child.kill();
    let _ = child.wait();
    answers
}

/// Every ticket folder, sorted by name.
pub fn list(root: &Path) -> Vec<Ticket> {
    let mut tickets: Vec<Ticket> = std::fs::read_dir(tickets_dir(root))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| {
            let dir = e.path();
            let status = match load(&dir.join("state.json")) {
                Loaded::State(s) if s.closed.is_some() => Status::Closed(s),
                Loaded::State(s) => Status::Open(s),
                Loaded::Legacy(v) => Status::Legacy(v),
                Loaded::Unreadable(reason) => Status::Unreadable(reason),
            };
            Ticket {
                key: e.file_name().to_string_lossy().into_owned(),
                dir,
                status,
            }
        })
        .collect();
    tickets.sort_by(|a, b| a.key.cmp(&b.key));
    tickets
}

/// The ticket of the current checkout, open or closed, whose key the current branch names
/// (without case); none on a base branch, a detached HEAD or an unborn HEAD (STP-27 AC-6).
pub fn branch_ticket(root: &Path) -> Option<Ticket> {
    let branch = crate::parallel::current_branch(root)?;
    list(root)
        .into_iter()
        .find(|t| t.key.eq_ignore_ascii_case(&branch))
}

/// Refuses `key` when the checkout has a branch ticket and `key` names another ticket (STP-27 AC-7).
pub fn match_branch(root: &Path, key: Option<&str>) -> Result<(), String> {
    let (Some(key), Some(ticket)) = (key, branch_ticket(root)) else {
        return Ok(());
    };
    if ticket.key.eq_ignore_ascii_case(key) {
        return Ok(());
    }
    let branch = crate::parallel::current_branch(root).unwrap_or_default();
    let key = list(root)
        .into_iter()
        .find(|t| t.key.eq_ignore_ascii_case(key))
        .map_or_else(|| key.to_string(), |t| t.key);
    Err(format!(
        "{key} is not the ticket of branch {branch}; run it in .claude/worktrees/{key}"
    ))
}

/// The ticket a command acts on: the given key (without case), the branch ticket, or the only open
/// ticket.
pub fn resolve(root: &Path, key: Option<&str>) -> Result<Ticket, String> {
    if key.is_none() {
        if let Some(ticket) = branch_ticket(root) {
            return Ok(ticket);
        }
    }
    let tickets = list(root);
    match key {
        Some(key) => {
            let mut matching: Vec<Ticket> = tickets
                .into_iter()
                .filter(|t| t.key.eq_ignore_ascii_case(key))
                .collect();
            match matching.len() {
                0 => Err(format!("no ticket {key} in .stapel/tickets")),
                1 => Ok(matching.remove(0)),
                _ => Err(format!(
                    "{key} matches several folders that differ only in case: {}",
                    matching
                        .iter()
                        .map(|t| t.key.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
            }
        }
        None => {
            let mut open: Vec<Ticket> = tickets
                .into_iter()
                .filter(|t| matches!(t.status, Status::Open(_)))
                .collect();
            match open.len() {
                1 => Ok(open.remove(0)),
                0 => Err("no open ticket; name one, e.g. stapel status <KEY>".into()),
                _ => Err(format!(
                    "several open tickets, name one: {}",
                    open.iter()
                        .map(|t| t.key.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
            }
        }
    }
}
