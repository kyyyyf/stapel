//! A ticket's steps from git history (STP-4 AC-1): step commits, labels and step tests.

use crate::config::glob_matches;
use crate::rust_tests::test_functions;
use crate::ts_tests::test_calls;
use std::collections::BTreeMap;
use std::path::Path;

/// The empty tree of the repository's hash (SHA-1 or SHA-256), the parent of a root commit.
fn empty_tree(root: &Path) -> String {
    git_text(root, &["hash-object", "-t", "tree", "/dev/null"])
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "4b825dc642cb6eb9a060e54bf8d69288fbee4904".to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marker {
    Red,
    Green,
    /// STP-83: a Refactor commit of a refactor ticket.
    Refactor,
}

#[derive(Debug, Clone)]
pub struct StepCommit {
    pub sha: String,
    pub subject: String,
    pub message: String,
    pub label: String,
    pub marker: Marker,
}

#[derive(Debug, Clone)]
pub struct Step {
    pub label: String,
    /// Step commits of this label, oldest first.
    pub commits: Vec<StepCommit>,
}

impl Step {
    pub fn reds(&self) -> impl Iterator<Item = &StepCommit> {
        self.commits.iter().filter(|c| c.marker == Marker::Red)
    }
    pub fn greens(&self) -> impl Iterator<Item = &StepCommit> {
        self.commits.iter().filter(|c| c.marker == Marker::Green)
    }
    pub fn refactors(&self) -> impl Iterator<Item = &StepCommit> {
        self.commits.iter().filter(|c| c.marker == Marker::Refactor)
    }
}

/// A step test: `crates/<dir>/tests/<file>.rs`, function `name`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TestId {
    pub dir: String,
    pub file: String,
    pub name: String,
}

impl std::fmt::Display for TestId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.dir.is_empty() {
            return write!(f, "{}::{}", self.file, self.name);
        }
        write!(f, "{}/{}::{}", self.dir, self.file, self.name)
    }
}

impl TestId {
    /// The repository path of the test's file. A junit test (STP-28) has an empty `dir` and the
    /// repository path as `file`.
    pub fn path(&self) -> String {
        if self.dir.is_empty() {
            return self.file.clone();
        }
        format!("crates/{}/tests/{}.rs", self.dir, self.file)
    }
}

pub fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}

pub fn git_text(root: &Path, args: &[&str]) -> Result<String, String> {
    Ok(String::from_utf8_lossy(&git(root, args)?).into_owned())
}

/// The label and marker of a subject `<KEY> <label> RED: …` or `<KEY> <label> GREEN: …`: the marker
/// is the first ` RED: ` or ` GREEN: ` after the key, the label the trimmed text before it.
pub fn parse_subject(key: &str, subject: &str) -> Option<(String, Marker)> {
    parse_subject_of(key, subject, false)
}

/// `parse_subject`; in a refactor ticket (STP-83) ` refactor: ` is a marker as well.
pub fn parse_subject_of(key: &str, subject: &str, refactor: bool) -> Option<(String, Marker)> {
    let rest = subject.strip_prefix(key)?.strip_prefix(' ')?;
    let mut found = vec![
        rest.find(" RED: ").map(|i| (i, Marker::Red)),
        rest.find(" GREEN: ").map(|i| (i, Marker::Green)),
    ];
    if refactor {
        found.push(rest.find(" refactor: ").map(|i| (i, Marker::Refactor)));
    }
    let (at, marker) = found.into_iter().flatten().min_by_key(|m| m.0)?;
    let label = rest[..at].trim();
    (!label.is_empty()).then(|| (label.to_string(), marker))
}

/// The reason of a commit message's history line (STP-37): the first line that starts with
/// `history: ` followed by a non-empty reason, the reason trimmed. Another case of the key is no
/// line.
pub fn history_reason(message: &str) -> Option<String> {
    message
        .lines()
        .filter_map(|l| l.strip_prefix("history: "))
        .map(str::trim)
        .find(|r| !r.is_empty())
        .map(String::from)
}

/// The Walk: `base..head` with a `base`, else `head` (the history from the root).
pub fn walk_range(base: Option<&str>, head: &str) -> String {
    match base {
        Some(base) => format!("{base}..{head}"),
        None => head.to_string(),
    }
}

/// The ticket's step commits on the Walk (first-parent, after `base` when given), oldest first.
pub fn step_commits(
    root: &Path,
    key: &str,
    head: &str,
    base: Option<&str>,
) -> Result<Vec<StepCommit>, String> {
    // Fields are split on NUL, which a commit message cannot hold.
    let raw = git(
        root,
        &[
            "log",
            "-z",
            "--first-parent",
            "--reverse",
            "--format=%H%x00%s%x00%B",
            &walk_range(base, head),
        ],
    )?;
    let fields: Vec<String> = raw
        .split(|b| *b == 0)
        .map(|f| String::from_utf8_lossy(f).into_owned())
        .collect();
    let refactor = crate::refactor::marks_of(root, key).is_some();
    let mut out = Vec::new();
    for c in fields.chunks(3) {
        let [sha, subject, message] = c else { continue };
        let sha = sha.trim_start_matches('\n');
        if sha.is_empty() {
            continue;
        }
        if let Some((label, marker)) = parse_subject_of(key, subject, refactor) {
            out.push(StepCommit {
                sha: sha.to_string(),
                subject: subject.to_string(),
                message: message.to_string(),
                label,
                marker,
            });
        }
    }
    Ok(out)
}

/// Step commits grouped by label, labels in the order of their first commit.
pub fn steps(commits: Vec<StepCommit>) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    for c in commits {
        match steps.iter_mut().find(|s| s.label == c.label) {
            Some(step) => step.commits.push(c),
            None => steps.push(Step {
                label: c.label.clone(),
                commits: vec![c],
            }),
        }
    }
    steps
}

/// `crates/<dir>/tests/<file>.rs` as (dir, file).
fn test_file(path: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        ["crates", dir, "tests", file] => {
            let file = file.strip_suffix(".rs")?;
            Some((dir.to_string(), file.to_string()))
        }
        _ => None,
    }
}

/// The first parent of a commit, or the empty tree for a root commit.
pub fn parent(root: &Path, sha: &str) -> String {
    if let Some((parent, _, _)) = crate::git_read::parent_and_changes(root, sha) {
        return parent;
    }
    git_text(root, &["rev-parse", "--verify", "-q", &format!("{sha}^1")])
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| empty_tree(root))
}

/// The file at a commit, or `None` when it does not exist there.
pub fn show(root: &Path, commit: &str, path: &str) -> Option<String> {
    let spec = format!("{commit}:{path}");
    let read = match crate::git_read::blob(root, Some(commit), &spec) {
        Some(answer) => answer,
        None => git(root, &["show", &spec]).ok(),
    };
    read.map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// One entry of `git diff --name-status -M -z`: the status letter, the old and the new path.
#[derive(Debug, Clone)]
pub struct Change {
    pub status: char,
    /// Git modes before and after (`000000` for an absent side), e.g. `120000` for a symbolic link.
    pub old_mode: String,
    pub new_mode: String,
    pub old: Option<String>,
    pub new: Option<String>,
}

/// The changes of a commit against its first parent, renames detected, with file modes.
pub fn changes(root: &Path, sha: &str) -> Result<Vec<Change>, String> {
    if let Some((_, raw, _)) = crate::git_read::parent_and_changes(root, sha) {
        return parse_changes(&raw);
    }
    let base = parent(root, sha);
    let raw = git(root, &["diff", "--raw", "-M", "-z", &base, sha])?;
    parse_changes(&raw)
}

/// Parses `git diff --raw -z` output. A record without `:` or one that lacks its paths is an error:
/// the caller must not skip it.
pub fn parse_changes(raw: &[u8]) -> Result<Vec<Change>, String> {
    let mut fields: Vec<String> = raw
        .split(|b| *b == 0)
        .map(|f| String::from_utf8_lossy(f).into_owned())
        .collect();
    if fields.last().is_some_and(|f| f.is_empty()) {
        fields.pop();
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < fields.len() {
        let Some(meta) = fields[i].strip_prefix(':') else {
            return Err(format!("git diff: malformed record {:?}", fields[i]));
        };
        let parts: Vec<&str> = meta.split(' ').collect();
        let Some(status) = parts.get(4).and_then(|s| s.chars().next()) else {
            return Err(format!("git diff: short record {:?}", fields[i]));
        };
        let mode = |n: usize| parts[n].to_string();
        let (old_mode, new_mode) = (mode(0), mode(1));
        let two = status == 'R' || status == 'C';
        let n = if two { 2 } else { 1 };
        if i + n >= fields.len() {
            return Err(format!("git diff: truncated record {:?}", fields[i]));
        }
        let first = fields[i + 1].clone();
        let (old, new) = match status {
            'A' => (None, Some(first)),
            'D' => (Some(first), None),
            _ if two => (Some(first), Some(fields[i + 2].clone())),
            _ => (Some(first.clone()), Some(first)),
        };
        out.push(Change {
            status,
            old_mode,
            new_mode,
            old,
            new,
        });
        i += 1 + n;
    }
    Ok(out)
}

/// The step tests of a RED commit: test functions whose text it adds or changes.
pub fn step_tests(root: &Path, red: &str) -> Result<Vec<TestId>, String> {
    let base = parent(root, red);
    let mut out = Vec::new();
    for change in changes(root, red)? {
        let Some(new) = &change.new else { continue };
        let Some((dir, file)) = test_file(new) else {
            continue;
        };
        let now = show(root, red, new).unwrap_or_default();
        let before: BTreeMap<String, String> = change
            .old
            .as_deref()
            .and_then(|old| show(root, &base, old))
            .map(|src| test_functions(&src).into_iter().collect())
            .unwrap_or_default();
        for (name, text) in test_functions(&now) {
            if before.get(&name) != Some(&text) {
                out.push(TestId {
                    dir: dir.clone(),
                    file: file.clone(),
                    name,
                });
            }
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// Whether a path is a junit test file (STP-28): it matches a test glob and is named `*.ts`,
/// `*.tsx`, `*.js`, `*.jsx`, `*.mts`, `*.cts`, `*.mjs` or `*.cjs`.
pub fn is_test_file(path: &str, globs: &[String]) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let script = name.rsplit_once('.').is_some_and(|(_, ext)| {
        ["ts", "tsx", "js", "jsx", "mts", "cts", "mjs", "cjs"].contains(&ext)
    });
    script && globs.iter().any(|g| glob_matches(g, path))
}

/// The step tests of a RED commit under the junit runner: test calls of test files whose text it
/// adds or changes; identity `<file>::<name>`.
pub fn junit_step_tests(root: &Path, red: &str, globs: &[String]) -> Result<Vec<TestId>, String> {
    let base = parent(root, red);
    let mut out = Vec::new();
    for change in changes(root, red)? {
        let Some(new) = &change.new else { continue };
        if !is_test_file(new, globs) {
            continue;
        }
        let now = show(root, red, new).unwrap_or_default();
        let before: BTreeMap<String, String> = change
            .old
            .as_deref()
            .and_then(|old| show(root, &base, old))
            .map(|src| test_calls(&src).into_iter().collect())
            .unwrap_or_default();
        for (name, text) in test_calls(&now) {
            if before.get(&name) != Some(&text) {
                out.push(TestId {
                    dir: String::new(),
                    file: new.clone(),
                    name,
                });
            }
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// The package name in `crates/<dir>/Cargo.toml` at a commit.
pub fn package_name(root: &Path, commit: &str, dir: &str) -> Result<String, String> {
    let at = &commit[..commit.len().min(7)];
    let manifest = show(root, commit, &format!("crates/{dir}/Cargo.toml"))
        .ok_or_else(|| format!("crates/{dir}/Cargo.toml is missing at {at}"))?;
    let table: toml::Table =
        toml::from_str(&manifest).map_err(|e| format!("crates/{dir}/Cargo.toml at {at}: {e}"))?;
    table
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(|n| n.as_str())
        .map(String::from)
        .ok_or_else(|| format!("crates/{dir}/Cargo.toml at {at} has no package name"))
}
