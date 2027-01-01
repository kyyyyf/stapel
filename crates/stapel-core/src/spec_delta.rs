//! The spec delta of a ticket: the reader of `### Spec delta`, its faults against the tree, its merge
//! into the tree files and the hashes of requirements (STP-72).

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use crate::hash::section_hash;
use crate::markdown::Blocks;
use crate::spec_tree::{self, Tree};

/// The kind of a block of the Delta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    NewCapability,
    Added,
    Modified,
    Removed,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Kind::NewCapability => "new capability",
            Kind::Added => "ADDED",
            Kind::Modified => "MODIFIED",
            Kind::Removed => "REMOVED",
        }
    }
}

/// A block of the Delta: its heading fields, its text and the line of its heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub kind: Kind,
    /// A capability id for a New capability, a requirement id otherwise.
    pub id: String,
    /// Empty for a REMOVED block.
    pub title: String,
    /// The path of a New capability.
    pub path: Option<String>,
    pub text: String,
    pub line: usize,
}

/// A fault of the Delta at a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub line: usize,
    pub message: String,
}

/// The Delta of a Description; lines count from 1 in the text that was read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Delta {
    /// The line of `### Spec delta`, if the text has one.
    pub line: Option<usize>,
    pub blocks: Vec<Block>,
    /// The faults of the form and the placement, in line order.
    pub faults: Vec<Fault>,
}

/// The level and title of each line that is a Heading by the Markdown rule (`markdown::Blocks`).
fn headings(lines: &[&str]) -> Vec<Option<(usize, String)>> {
    let mut blocks = Blocks::default();
    lines.iter().map(|line| blocks.next(line).heading).collect()
}

/// The level of a Heading of `headings`.
fn level_at(headings: &[Option<(usize, String)>], i: usize) -> Option<usize> {
    headings[i].as_ref().map(|(n, _)| *n)
}

/// The title of a Heading of `headings` when it has the level `level`.
fn title_at(headings: &[Option<(usize, String)>], i: usize, level: usize) -> Option<&str> {
    headings[i].as_ref().filter(|(n, _)| *n == level).map(|(_, t)| t.as_str())
}

fn is_id(id: &str) -> bool {
    let Some((prefix, n)) = id.split_once('-') else {
        return false;
    };
    is_prefix(prefix) && !n.is_empty() && !n.starts_with('0') && n.chars().all(|c| c.is_ascii_digit())
}

fn is_prefix(id: &str) -> bool {
    let mut chars = id.chars();
    chars.next().is_some_and(|c| c.is_ascii_uppercase())
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

const SEP: &str = " — ";

/// The fields of a block heading (the text after `#### `), or `None` for no Block form.
fn parse_heading(rest: &str) -> Option<(Kind, String, String, Option<String>)> {
    if let Some(r) = rest.strip_prefix("New capability ") {
        let parts: Vec<&str> = r.split(SEP).collect();
        if let [id, path, title] = parts[..] {
            if is_prefix(id) && !path.is_empty() && !path.contains(' ') && !title.trim().is_empty() {
                return Some((
                    Kind::NewCapability,
                    id.to_string(),
                    title.to_string(),
                    Some(path.to_string()),
                ));
            }
        }
        return None;
    }
    for (word, kind) in [("ADDED ", Kind::Added), ("MODIFIED ", Kind::Modified)] {
        if let Some(r) = rest.strip_prefix(word) {
            let (id, title) = r.split_once(SEP)?;
            return (is_id(id) && !title.trim().is_empty())
                .then(|| (kind, id.to_string(), title.to_string(), None));
        }
    }
    let id = rest.strip_prefix("REMOVED ")?;
    is_id(id).then(|| (Kind::Removed, id.to_string(), String::new(), None))
}

/// The ADDED ids and the REMOVED ids of the Delta in the Description of a whole ticket text, for the link
/// rules (STP-72 AC-19); both are empty when the ticket has no Delta. A Delta with a form finding still
/// counts its ids.
pub fn link_ids(ticket_text: &str, description_title: &str) -> (Vec<String>, Vec<String>) {
    use crate::ticket::{Lookup, find, parse};
    let sections = parse(ticket_text);
    let Lookup::Found(body) = find(&sections, description_title) else {
        return (Vec::new(), Vec::new());
    };
    let delta = read(&crate::hash::normal_form(body));
    let ids = |kind: Kind| -> Vec<String> {
        delta
            .blocks
            .iter()
            .filter(|b| b.kind == kind)
            .map(|b| b.id.clone())
            .collect()
    };
    (ids(Kind::Added), ids(Kind::Removed))
}

/// Reads the Delta of a Description text.
pub fn read(description: &str) -> Delta {
    // Lines and block state come from one source, `ticket::scan`, so line numbers stay right.
    let scanned = crate::ticket::scan(description);
    let lines: Vec<&str> = scanned.iter().map(|s| s.line.as_str()).collect();
    let level: Vec<Option<usize>> = scanned
        .iter()
        .map(|s| s.heading.as_ref().map(|(n, _)| *n))
        .collect();
    let mut delta = Delta::default();
    let mut start: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        let Some((3, title)) = scanned[i].heading.as_ref().map(|(n, t)| (*n, t.as_str())) else {
            continue;
        };
        if line.trim_end() == "### Spec delta" {
            if start.is_none() {
                start = Some(i);
                delta.line = Some(i + 1);
            } else {
                delta.faults.push(Fault {
                    line: i + 1,
                    message: "second spec delta".to_string(),
                });
            }
        } else {
            let words: Vec<String> = title.split_whitespace().map(str::to_lowercase).collect();
            if words == ["spec", "delta"] {
                delta.faults.push(Fault {
                    line: i + 1,
                    message: format!("bad spec delta heading: {line}"),
                });
            }
        }
    }
    let Some(start) = start else {
        return delta;
    };
    let end = (start + 1..lines.len())
        .find(|i| level[*i].is_some_and(|n| n <= 3))
        .unwrap_or(lines.len());
    let mut at = start + 1;
    while at < end {
        if level[at] != Some(4) {
            at += 1;
            continue;
        }
        let heading = lines[at];
        let stop = (at + 1..end).find(|i| level[*i].is_some()).unwrap_or(end);
        let mut body: Vec<&str> = (at + 1..stop)
            .filter(|i| !scanned[*i].comment)
            .map(|i| lines[i])
            .collect();
        while body.first().is_some_and(|l| l.trim().is_empty()) {
            body.remove(0);
        }
        while body.last().is_some_and(|l| l.trim().is_empty()) {
            body.pop();
        }
        match scanned[at].heading.as_ref().and_then(|(_, title)| parse_heading(title)) {
            Some((kind, id, title, path)) => delta.blocks.push(Block {
                kind,
                id,
                title,
                path,
                text: body.join("\n"),
                line: at + 1,
            }),
            None => delta.faults.push(Fault {
                line: at + 1,
                message: format!("bad delta block: {heading}"),
            }),
        }
        at = stop;
    }
    let mut ids: HashSet<&str> = HashSet::new();
    let mut paths: HashSet<&str> = HashSet::new();
    let mut twice = Vec::new();
    for b in &delta.blocks {
        if !ids.insert(b.id.as_str()) {
            twice.push(Fault {
                line: b.line,
                message: format!("{} is in two delta blocks", b.id),
            });
        }
        if let Some(p) = b.path.as_deref() {
            if !paths.insert(p) {
                twice.push(Fault {
                    line: b.line,
                    message: format!("{p} is in two delta blocks"),
                });
            }
        }
    }
    delta.faults.extend(twice);
    if delta.blocks.is_empty() && !delta.faults.iter().any(|f| f.message.starts_with("bad delta block")) {
        delta.faults.push(Fault {
            line: start + 1,
            message: "spec delta has no block".to_string(),
        });
    }
    delta.faults.sort_by_key(|f| f.line);
    delta
}

fn is_capability_path(path: &str, dir: &str) -> bool {
    let Some(rest) = path.strip_prefix(dir).and_then(|r| r.strip_prefix('/')) else {
        return false;
    };
    !path.split('/').any(|c| c.is_empty() || c == "." || c == "..")
        && rest.ends_with(".md")
        && rest != "README.md"
        && rest != "glossary.md"
        && !rest.starts_with("nfr/")
        && !rest.ends_with("/README.md")
}

fn prefix_of(id: &str) -> &str {
    id.rsplit_once('-').map_or(id, |(p, _)| p)
}

/// The faults of the blocks against the tree: touched ids, ADDED ids and New capability blocks. `exists`
/// asks the file system whether a path (a file or a folder) is there.
pub fn faults(delta: &Delta, tree: &Tree, dir: &str, exists: &dyn Fn(&str) -> bool) -> Vec<Fault> {
    let known = tree.known();
    let new_ids: HashSet<&str> = delta
        .blocks
        .iter()
        .filter(|b| b.kind == Kind::NewCapability)
        .map(|b| b.id.as_str())
        .collect();
    let mut out = Vec::new();
    let mut fault = |line: usize, message: String| out.push(Fault { line, message });
    for b in &delta.blocks {
        match b.kind {
            Kind::Modified | Kind::Removed => {
                if !known.contains(b.id.as_str()) {
                    let word = b.kind.word();
                    match tree.removed_key(&b.id) {
                        Some(key) => fault(b.line, format!("{word} {}: removed in {key}", b.id)),
                        None => fault(b.line, format!("{word} {}: no such requirement", b.id)),
                    }
                }
            }
            Kind::Added => {
                let taken = tree.capabilities.iter().find_map(|c| {
                    c.requirements
                        .iter()
                        .find(|r| r.id == b.id)
                        .map(|r| (c.path.as_str(), r.line))
                        .or_else(|| {
                            c.removed
                                .iter()
                                .find(|r| r.id == b.id)
                                .map(|r| (c.path.as_str(), r.line))
                        })
                });
                let prefix = prefix_of(&b.id);
                if let Some((path, line)) = taken {
                    fault(b.line, format!("ADDED {}: id taken at {path}:{line}", b.id));
                } else if !new_ids.contains(prefix) && !tree.capabilities.iter().any(|c| c.id == prefix) {
                    fault(b.line, format!("ADDED {}: no capability {prefix}", b.id));
                }
            }
            Kind::NewCapability => {
                let path = b.path.as_deref().unwrap_or_default();
                if let Some(cap) = tree.capabilities.iter().find(|c| c.id == b.id) {
                    fault(b.line, format!("new capability {}: id taken in {}", b.id, cap.path));
                } else if exists(path) {
                    fault(b.line, format!("new capability {}: {path} exists", b.id));
                } else if !is_capability_path(path, dir) {
                    fault(
                        b.line,
                        format!("new capability {}: {path} is not a capability file of {dir}", b.id),
                    );
                } else if !exists(&format!("{dir}/README.md")) {
                    fault(b.line, format!("new capability {}: no map {dir}/README.md", b.id));
                }
            }
        }
    }
    out
}

/// The range of the requirement `id` in `lines`: its heading line and the line of the next heading.
fn requirement_range(lines: &[&str], id: &str) -> Option<(usize, usize)> {
    let heads = headings(lines);
    let head = format!("{id}{SEP}");
    let start = (0..lines.len()).find(|i| title_at(&heads, *i, 2).is_some_and(|t| t.starts_with(&head)))?;
    let end = (start + 1..lines.len())
        .find(|i| heads[*i].is_some())
        .unwrap_or(lines.len());
    Some((start, end))
}

/// The text of the requirement `id` in a capability file: its heading line and the lines after it up
/// to the next heading, without trailing blank lines.
pub fn requirement_text(file: &str, id: &str) -> Option<String> {
    let lines: Vec<&str> = file.lines().collect();
    let (start, end) = requirement_range(&lines, id)?;
    Some(trimmed(&lines, start, end).join("\n"))
}

fn trimmed<'a>(lines: &[&'a str], start: usize, mut end: usize) -> Vec<&'a str> {
    while end > start + 1 && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    lines[start..end].to_vec()
}

/// The hash of a requirement text.
pub fn requirement_hash(text: &str) -> String {
    section_hash(text)
}

fn utf8(bytes: &[u8]) -> Option<&str> {
    std::str::from_utf8(bytes).ok()
}

/// The touched ids (MODIFIED and REMOVED, in Delta order) whose requirement in `files` has another
/// hash than the Base record `base`, or is no longer a requirement heading. An id the record lacks is
/// not listed.
pub fn stale(delta: &Delta, base: &BTreeMap<String, String>, files: &[(String, Vec<u8>)]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for b in &delta.blocks {
        if !matches!(b.kind, Kind::Modified | Kind::Removed) || out.contains(&b.id) {
            continue;
        }
        let Some(recorded) = base.get(&b.id) else {
            continue;
        };
        let now = files
            .iter()
            .filter_map(|(_, bytes)| utf8(bytes))
            .find_map(|text| requirement_text(text, &b.id))
            .map(|t| requirement_hash(&t));
        if now.as_ref() != Some(recorded) {
            out.push(b.id.clone());
        }
    }
    out
}

fn block_lines(b: &Block) -> Vec<String> {
    let mut lines = vec![format!("## {}{SEP}{}", b.id, b.title)];
    if !b.text.is_empty() {
        lines.push(String::new());
        lines.extend(b.text.lines().map(str::to_string));
    }
    lines
}

fn split(text: &str) -> Vec<String> {
    text.strip_suffix('\n')
        .unwrap_or(text)
        .split('\n')
        .map(str::to_string)
        .collect()
}

fn join(lines: &[String]) -> String {
    format!("{}\n", lines.join("\n"))
}

fn refs(lines: &[String]) -> Vec<&str> {
    lines.iter().map(String::as_str).collect()
}

fn strip_trailing_blanks(lines: &mut Vec<String>) {
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
}

/// The title after the id in the Heading of level 2 at line `at`, as the merge and the page write it.
fn removed_title(lines: &[&str], at: usize) -> String {
    title_at(&headings(lines), at, 2)
        .and_then(|t| t.split_once(SEP))
        .map_or(String::new(), |(_, t)| t.to_string())
}

/// Applies one block to the lines of its capability file.
fn apply(lines: &mut Vec<String>, b: &Block, key: &str) {
    match b.kind {
        Kind::Modified => {
            let Some((start, end)) = requirement_range(&refs(lines), &b.id) else {
                return;
            };
            let mut stop = end;
            while stop > start + 1 && lines[stop - 1].trim().is_empty() {
                stop -= 1;
            }
            lines.splice(start..stop, block_lines(b));
        }
        Kind::Removed => {
            let Some((start, end)) = requirement_range(&refs(lines), &b.id) else {
                return;
            };
            let title = removed_title(&refs(lines), start);
            lines.drain(start..end);
            if start >= lines.len() {
                strip_trailing_blanks(lines);
            }
            let entry = format!("- {}{SEP}{title}{SEP}removed in {key}", b.id);
            strip_trailing_blanks(lines);
            let heads = headings(&refs(lines));
            if !(0..lines.len()).any(|i| title_at(&heads, i, 2) == Some("Removed")) {
                lines.push(String::new());
                lines.push("## Removed".to_string());
                lines.push(String::new());
            }
            lines.push(entry);
        }
        Kind::Added => {
            let heads = headings(&refs(lines));
            let last = (0..lines.len())
                .filter(|i| {
                    title_at(&heads, *i, 2)
                        .and_then(|t| t.split_once(SEP))
                        .is_some_and(|(id, _)| is_id(id) && prefix_of(id) == prefix_of(&b.id))
                })
                .last();
            match last {
                Some(start) => {
                    let id = title_at(&heads, start, 2)
                        .and_then(|t| t.split_once(SEP))
                        .map(|(i, _)| i.to_string())
                        .unwrap_or_default();
                    let (start, end) = requirement_range(&refs(lines), &id).unwrap_or((start, start + 1));
                    let mut stop = end;
                    while stop > start + 1 && lines[stop - 1].trim().is_empty() {
                        stop -= 1;
                    }
                    let mut put = vec![String::new()];
                    put.extend(block_lines(b));
                    lines.splice(stop..stop, put);
                }
                None => match (0..lines.len()).find(|i| level_at(&heads, *i) == Some(2)) {
                    Some(at) => {
                        let mut put = block_lines(b);
                        put.push(String::new());
                        lines.splice(at..at, put);
                    }
                    None => {
                        strip_trailing_blanks(lines);
                        lines.push(String::new());
                        lines.extend(block_lines(b));
                    }
                },
            }
        }
        Kind::NewCapability => {}
    }
}

fn new_file(b: &Block) -> Vec<String> {
    let mut lines = vec![
        "---".to_string(),
        format!("id: {}", b.id),
        "---".to_string(),
        String::new(),
        format!("# {}", b.title),
        String::new(),
        "## Out of scope".to_string(),
    ];
    if !b.text.is_empty() {
        lines.push(String::new());
        lines.extend(b.text.lines().map(str::to_string));
    }
    lines
}

/// Adds the line of a New capability to the `## Capabilities` section of the map.
fn map_line(lines: &mut Vec<String>, entry: String) {
    let heads = headings(&refs(lines));
    let Some(head) = (0..lines.len()).find(|i| title_at(&heads, *i, 2) == Some("Capabilities")) else {
        strip_trailing_blanks(lines);
        lines.push(String::new());
        lines.push("## Capabilities".to_string());
        lines.push(String::new());
        lines.push(entry);
        return;
    };
    let end = (head + 1..lines.len()).find(|i| heads[*i].is_some()).unwrap_or(lines.len());
    if let Some(none) = (head + 1..end).find(|i| lines[*i] == "None yet.") {
        lines[none] = entry;
        return;
    }
    let mut at = end;
    while at > head + 1 && lines[at - 1].trim().is_empty() {
        at -= 1;
    }
    lines.insert(at, entry);
}

/// The Merged tree: the path and the new text of each changed file, in path order, for the Delta of
/// the ticket `key` over the tree files `files`. A block that names no file of the tree is skipped.
pub fn merge(delta: &Delta, files: &[(String, Vec<u8>)], dir: &str, key: &str) -> Vec<(String, String)> {
    let tree = spec_tree::read(files, dir);
    let mut texts: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut changed: HashSet<String> = HashSet::new();
    let mut origin: BTreeMap<String, String> = BTreeMap::new();
    for (path, bytes) in files {
        if let Some(text) = utf8(bytes) {
            origin.insert(path.clone(), text.to_string());
            texts.insert(path.clone(), split(text));
        }
    }
    let mut news: BTreeMap<String, String> = BTreeMap::new();
    let map_path = format!("{dir}/README.md");
    for b in &delta.blocks {
        match b.kind {
            Kind::NewCapability => {
                let path = b.path.clone().unwrap_or_default();
                texts.insert(path.clone(), new_file(b));
                changed.insert(path.clone());
                news.insert(b.id.clone(), path.clone());
                let rel = path.strip_prefix(&format!("{dir}/")).unwrap_or(&path);
                if let Some(map) = texts.get_mut(&map_path) {
                    map_line(map, format!("- `{rel}` — {}", b.title));
                    changed.insert(map_path.clone());
                }
            }
            Kind::Added => {
                let prefix = prefix_of(&b.id);
                let path = news.get(prefix).cloned().or_else(|| {
                    tree.capabilities.iter().find(|c| c.id == prefix).map(|c| c.path.clone())
                });
                if let Some(lines) = path.as_ref().and_then(|p| texts.get_mut(p)) {
                    apply(lines, b, key);
                    changed.insert(path.unwrap_or_default());
                }
            }
            Kind::Modified | Kind::Removed => {
                let path = tree
                    .capabilities
                    .iter()
                    .find(|c| c.requirements.iter().any(|r| r.id == b.id))
                    .map(|c| c.path.clone());
                if let Some(lines) = path.as_ref().and_then(|p| texts.get_mut(p)) {
                    apply(lines, b, key);
                    changed.insert(path.unwrap_or_default());
                }
            }
        }
    }
    texts
        .into_iter()
        .filter(|(p, _)| changed.contains(p))
        .map(|(p, lines)| (p, join(&lines)))
        .collect()
}

/// The listed files of `dir` in the working tree: tracked and untracked, not ignored, with their bytes, in
/// path order. Links and files missing on disk are skipped.
pub fn working_files(root: &Path, dir: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let raw = crate::steps::git(
        root,
        &["ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", dir],
    )?;
    let mut paths: Vec<String> = raw
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect();
    paths.sort();
    paths.dedup();
    let mut files = Vec::new();
    for path in paths {
        let full = root.join(&path);
        if !std::fs::symlink_metadata(&full).is_ok_and(|m| m.is_file()) {
            continue;
        }
        if let Ok(bytes) = std::fs::read(&full) {
            files.push((path, bytes));
        }
    }
    Ok(files)
}

/// A tree finding message with every `:<digits>` removed, so that a moved line is the same finding.
fn without_lines(message: &str) -> String {
    let mut out = String::new();
    let mut rest = message;
    while let Some(at) = rest.find(':') {
        out.push_str(&rest[..at]);
        let digits = rest[at + 1..].chars().take_while(char::is_ascii_digit).count();
        if digits > 0 {
            rest = &rest[at + 1 + digits..];
        } else {
            out.push(':');
            rest = &rest[at + 1..];
        }
    }
    out.push_str(rest);
    out
}

/// True when the Delta has a finding of the form, of the blocks against the tree, or of the Merged tree.
pub fn has_findings(delta: &Delta, files: &[(String, Vec<u8>)], root: &Path, dir: &str, key: &str) -> bool {
    first_finding(delta, files, root, dir, key).is_some()
}

/// The first finding of the Delta, as a message: a fault of the form or of the blocks in line order, else
/// the first new finding of the Merged tree as `merged tree: <path>:<line>: <message>`.
pub fn first_finding(delta: &Delta, files: &[(String, Vec<u8>)], root: &Path, dir: &str, key: &str) -> Option<String> {
    let tree = spec_tree::read(files, dir);
    let exists = |p: &str| std::fs::symlink_metadata(root.join(p)).is_ok();
    let mut found = delta.faults.clone();
    found.extend(faults(delta, &tree, dir, &exists));
    found.sort_by_key(|f| f.line);
    if let Some(f) = found.into_iter().next() {
        return Some(f.message);
    }
    let changed = merge(delta, files, dir, key);
    let mut merged: Vec<(String, Vec<u8>)> = files
        .iter()
        .filter(|(p, _)| !changed.iter().any(|(c, _)| c == p))
        .cloned()
        .collect();
    merged.extend(changed.into_iter().map(|(p, t)| (p, t.into_bytes())));
    merged.sort_by(|a, b| a.0.cmp(&b.0));
    let known: HashSet<(String, String)> = tree
        .findings
        .iter()
        .map(|f| (f.path.clone(), without_lines(&f.message)))
        .collect();
    spec_tree::read(&merged, dir)
        .findings
        .iter()
        .find(|f| !known.contains(&(f.path.clone(), without_lines(&f.message))))
        .map(|f| match f.line {
            Some(n) => format!("merged tree: {}:{n}: {}", f.path, f.message),
            None => format!("merged tree: {}: {}", f.path, f.message),
        })
}

/// What `stapel ok` reads of the Description text of the ticket `key`: `None` when the text has no Delta;
/// else whether the Delta has a finding (also without `[spec]`) and the Base record, the hash of each
/// touched requirement in the working tree.
pub fn base_of(text: &str, root: &Path, dir: Option<&str>, key: &str) -> Option<(bool, BTreeMap<String, String>)> {
    let delta = read(text);
    delta.line?;
    let Some(dir) = dir else {
        return Some((true, BTreeMap::new()));
    };
    let Ok(files) = working_files(root, dir) else {
        return Some((true, BTreeMap::new()));
    };
    if has_findings(&delta, &files, root, dir, key) {
        return Some((true, BTreeMap::new()));
    }
    let mut base = BTreeMap::new();
    for b in &delta.blocks {
        if !matches!(b.kind, Kind::Modified | Kind::Removed) {
            continue;
        }
        let hash = files
            .iter()
            .filter_map(|(_, bytes)| utf8(bytes))
            .find_map(|t| requirement_text(t, &b.id))
            .map(|t| requirement_hash(&t));
        if let Some(hash) = hash {
            base.insert(b.id.clone(), hash);
        }
    }
    Some((false, base))
}

/// The touched ids of the Delta of a Description text that differ from the Base record `base` (the
/// `spec_base` of the latest confirmation) in the working tree; empty without a Delta, a record or `[spec]`.
pub fn stale_ids(text: &str, base: Option<&serde_json::Value>, root: &Path, dir: Option<&str>) -> Vec<String> {
    let delta = read(text);
    let (Some(_), Some(dir), Some(serde_json::Value::Object(map))) = (delta.line, dir, base) else {
        return Vec::new();
    };
    let record: BTreeMap<String, String> = map
        .iter()
        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
        .collect();
    let Ok(files) = working_files(root, dir) else {
        return Vec::new();
    };
    stale(&delta, &record, &files)
}

/// The marked lines of the Delta part of the page of the ticket `key` for a Description text (STP-72): empty
/// when the text has no `### Spec delta`; one line when the Delta has a finding; else, for each touched
/// capability file in Delta order, its path and the marked lines of its blocks.
pub fn page_lines(text: &str, root: &Path, dir: Option<&str>, key: &str) -> Vec<String> {
    let delta = read(text);
    if delta.line.is_none() {
        return Vec::new();
    }
    let found = vec![format!("  the spec delta has findings; run stapel lint {key}")];
    let Some(dir) = dir else {
        return found;
    };
    let Ok(files) = working_files(root, dir) else {
        return found;
    };
    if has_findings(&delta, &files, root, dir, key) {
        return found;
    }
    let tree = spec_tree::read(&files, dir);
    let mut news: BTreeMap<&str, &str> = BTreeMap::new();
    for b in &delta.blocks {
        if let (Kind::NewCapability, Some(path)) = (b.kind, b.path.as_deref()) {
            news.insert(b.id.as_str(), path);
        }
    }
    let content = |path: &str| {
        files
            .iter()
            .find(|(p, _)| p == path)
            .and_then(|(_, bytes)| utf8(bytes))
    };
    let mut parts: Vec<(String, Vec<String>)> = Vec::new();
    for b in &delta.blocks {
        let path = match b.kind {
            Kind::NewCapability => b.path.clone(),
            Kind::Added => news.get(prefix_of(&b.id)).map(|p| p.to_string()).or_else(|| {
                tree.capabilities
                    .iter()
                    .find(|c| c.id == prefix_of(&b.id))
                    .map(|c| c.path.clone())
            }),
            Kind::Modified | Kind::Removed => tree
                .capabilities
                .iter()
                .find(|c| c.requirements.iter().any(|r| r.id == b.id))
                .map(|c| c.path.clone()),
        };
        let Some(path) = path else {
            continue;
        };
        let old: Vec<String> = content(&path)
            .and_then(|t| requirement_text(t, &b.id))
            .map(|t| t.lines().map(str::to_string).collect())
            .unwrap_or_default();
        let mut lines = Vec::new();
        match b.kind {
            Kind::NewCapability => lines.extend(new_file(b).into_iter().map(|l| format!("+ {l}"))),
            Kind::Added => lines.extend(block_lines(b).into_iter().map(|l| format!("+ {l}"))),
            Kind::Modified => {
                let new = block_lines(b);
                let (o, n): (Vec<&str>, Vec<&str>) =
                    (old.iter().map(String::as_str).collect(), new.iter().map(String::as_str).collect());
                for c in similar::TextDiff::from_slices(&o, &n).iter_all_changes() {
                    let mark = match c.tag() {
                        similar::ChangeTag::Equal => ' ',
                        similar::ChangeTag::Insert => '+',
                        similar::ChangeTag::Delete => '-',
                    };
                    lines.push(format!("{mark} {}", c.value()));
                }
            }
            Kind::Removed => {
                lines.extend(old.iter().map(|l| format!("- {l}")));
                let title = removed_title(&refs(&old), 0);
                lines.push(format!("+ - {}{SEP}{title}{SEP}removed in {key}", b.id));
            }
        }
        match parts.iter_mut().find(|(p, _)| *p == path) {
            Some((_, l)) => l.extend(lines),
            None => parts.push((path, lines)),
        }
    }
    parts
        .into_iter()
        .flat_map(|(path, lines)| std::iter::once(format!("  {path}")).chain(lines))
        .collect()
}

/// The path of the Hashes file, from the repository root.
pub const HASHES: &str = ".stapel/spec-hashes.jsonl";

/// What the close of a ticket writes for its Delta: the new text of each changed tree file and, when it
/// changes, the new text of the Hashes file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Writes {
    pub files: Vec<(String, String)>,
    pub hashes: Option<String>,
    /// The paths of `files` that a New capability makes: the close always links them, never replaces.
    pub created: Vec<String>,
}

/// Makes the new file `rel` under `root` with its folders: the bytes go to a temporary file in the same
/// folder, which is linked to the path; the link fails when a file is there, so a file is never replaced.
pub fn create_new(root: &Path, rel: &str, bytes: &[u8]) -> Result<(), String> {
    let cannot = |e: &std::io::Error| format!("close: cannot write {rel}: {e}; nothing changed");
    let path = root.join(rel);
    let tmp = root.join(format!("{rel}.close-tmp"));
    crate::safe_write::check(root, &path)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| cannot(&e))?;
    }
    std::fs::write(&tmp, bytes).map_err(|e| cannot(&e))?;
    let linked = std::fs::hard_link(&tmp, &path);
    let _ = std::fs::remove_file(&tmp);
    linked.map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            format!("close: {rel} exists")
        } else {
            cannot(&e)
        }
    })
}

/// The id of a hash line, or `None` when the line is no hash line.
fn hash_line_id(line: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    let map = value.as_object()?;
    let ok = map.len() == 3 && ["id", "hash", "ticket"].iter().all(|k| map.get(*k).is_some_and(|v| v.is_string()));
    ok.then(|| map["id"].as_str().unwrap_or_default().to_string())
}

/// The writes of the close of the ticket `key` for a Description text; `None` when the text has no Delta.
/// A Delta with a finding, or a Hashes file with a line that is no hash line, is an error that names it.
pub fn close_writes(
    text: &str,
    base: Option<&serde_json::Value>,
    root: &Path,
    dir: Option<&str>,
    key: &str,
) -> Result<Option<Writes>, String> {
    let delta = read(text);
    if delta.line.is_none() {
        return Ok(None);
    }
    let Some(dir) = dir else {
        return Err(format!(
            "close needs a clean spec delta: spec delta needs [spec] in .stapel/stapel.toml; run stapel lint {key}"
        ));
    };
    for b in delta.blocks.iter().filter(|b| b.kind == Kind::NewCapability) {
        if let Some(path) = b.path.as_deref() {
            if std::fs::symlink_metadata(root.join(path)).is_ok() {
                return Err(format!("close: {path} exists"));
            }
        }
    }
    let files = working_files(root, dir)?;
    if let Some(finding) = first_finding(&delta, &files, root, dir, key) {
        return Err(format!("close needs a clean spec delta: {finding}; run stapel lint {key}"));
    }
    if let Some(serde_json::Value::Object(map)) = base {
        let record: BTreeMap<String, String> = map
            .iter()
            .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
            .collect();
        let changed = |id: &str| {
            !record.contains_key(id) || stale(&delta, &record, &files).iter().any(|s| s == id)
        };
        if let Some(b) = delta
            .blocks
            .iter()
            .filter(|b| matches!(b.kind, Kind::Modified | Kind::Removed))
            .find(|b| changed(&b.id))
        {
            return Err(format!(
                "close: requirement {} changed since the spec delta was confirmed; run stapel page {key} and stapel ok {key}",
                b.id
            ));
        }
    }
    let merged = merge(&delta, &files, dir, key);
    let mut kept: Vec<(String, String)> = Vec::new();
    let path = root.join(HASHES);
    let existing = path.exists();
    if existing {
        let body = std::fs::read_to_string(&path).map_err(|e| format!("{HASHES}: {e}"))?;
        for (n, line) in body.lines().enumerate() {
            let id = hash_line_id(line)
                .filter(|id| !kept.iter().any(|(k, _)| k == id))
                .ok_or_else(|| format!("{HASHES}:{}: not a hash line; fix or remove the line", n + 1))?;
            kept.push((id, line.to_string()));
        }
    }
    let touched: Vec<&Block> = delta
        .blocks
        .iter()
        .filter(|b| matches!(b.kind, Kind::Added | Kind::Modified | Kind::Removed))
        .collect();
    let before = kept.len();
    kept.retain(|(id, _)| !touched.iter().any(|b| &b.id == id));
    let mut changed = kept.len() != before;
    for b in touched.iter().filter(|b| matches!(b.kind, Kind::Added | Kind::Modified)) {
        let found = merged
            .iter()
            .find_map(|(_, t)| requirement_text(t, &b.id))
            .or_else(|| {
                files
                    .iter()
                    .filter_map(|(_, bytes)| utf8(bytes))
                    .find_map(|t| requirement_text(t, &b.id))
            });
        if let Some(req) = found {
            let line = format!(
                "{{\"id\":\"{}\",\"hash\":\"{}\",\"ticket\":\"{key}\"}}",
                b.id,
                requirement_hash(&req)
            );
            kept.push((b.id.clone(), line));
            changed = true;
        }
    }
    kept.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let hashes = changed.then(|| kept.iter().map(|(_, l)| format!("{l}\n")).collect::<String>());
    let mut created: Vec<String> = delta
        .blocks
        .iter()
        .filter(|b| b.kind == Kind::NewCapability)
        .filter_map(|b| b.path.clone())
        .filter(|p| merged.iter().any(|(m, _)| m == p))
        .collect();
    created.sort();
    Ok(Some(Writes { files: merged, hashes, created }))
}
