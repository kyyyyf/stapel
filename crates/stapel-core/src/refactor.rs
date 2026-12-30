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
            let label = crate::next::step_label(line)?;
            let (_, text) = line.split_once(". ")?;
            text.starts_with("Refactor:").then_some(label)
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
    /// The runner is junit: the Run name of a test is its whole name.
    pub junit: bool,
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

    /// The Run names of the Explained tests, one entry for each: for each Run name the smaller of two
    /// counts. The first is the distinct `<path>::<name>` entries with a Reason that have this Run name
    /// (the part after the last `::`, under junit the whole `<name>`), with no look at the file; Test
    /// support has no name and gives none. The second is the live tests of the Run name at `start` minus
    /// those at `at`, never below 0, over the files that differ between the two commits (both sides of a
    /// rename). A live test has no attribute `ignore` or `cfg`, under junit no `.skip`; the tests with
    /// `cfg` and no `ignore` are counted apart for each Run name, at `start` (cs) and at `at` (ca): the
    /// live number is the plain tests plus cs at `start`, plus min(cs, ca) at `at`. One diff and each
    /// blob once.
    pub fn explained(&self, root: &Path, start: &str, at: &str) -> Vec<String> {
        use std::collections::{HashMap, HashSet};
        let run_name = |name: &str| -> String {
            if self.junit { name.trim() } else { name.rsplit("::").next().unwrap_or(name) }.to_string()
        };
        let mut given: HashMap<String, usize> = HashMap::new();
        let mut seen: HashSet<&str> = HashSet::new();
        for c in self.changes.iter().filter(|c| c.reason.is_some()) {
            if !seen.insert(c.what.as_str()) {
                continue;
            }
            if let Some((_, name)) = c.what.split_once("::") {
                *given.entry(run_name(name)).or_insert(0) += 1;
            }
        }
        if given.is_empty() {
            return Vec::new();
        }
        let raw = match crate::steps::git(
            root,
            &["diff-tree", "-r", "-z", "--raw", "--no-renames", "--no-ext-diff", start, at],
        ) {
            Ok(raw) => raw,
            Err(_) => return Vec::new(),
        };
        let lang = Lang::of(root);
        let mut before: HashMap<String, usize> = HashMap::new();
        let mut after: HashMap<String, usize> = HashMap::new();
        let mut cfg_before: HashMap<String, usize> = HashMap::new();
        let mut cfg_after: HashMap<String, usize> = HashMap::new();
        let count = |id: &str, into: &mut HashMap<String, usize>, cfg: &mut HashMap<String, usize>| {
            let text = String::from_utf8(blob(root, id)).unwrap_or_default();
            for (name, words) in lang.split(&text).0 {
                if is_live(&words, self.junit) {
                    *into.entry(run_name(&name)).or_insert(0) += 1;
                } else if is_cfg_only(&words, self.junit) {
                    *cfg.entry(run_name(&name)).or_insert(0) += 1;
                }
            }
        };
        for r in raw_changes(&raw) {
            if !lang.parses(&r.path) {
                continue;
            }
            if r.status != 'A' {
                count(&r.old, &mut before, &mut cfg_before);
            }
            if r.status != 'D' {
                count(&r.new, &mut after, &mut cfg_after);
            }
        }
        let mut out = Vec::new();
        for (name, given) in given {
            // A `cfg` that was there before the ticket does not switch a test off: the tests with `cfg`
            // are live at the start and, as far as the checked commit still has them, after.
            let cs = cfg_before.get(&name).copied().unwrap_or(0);
            let ca = cfg_after.get(&name).copied().unwrap_or(0);
            let live_before = before.get(&name).copied().unwrap_or(0) + cs;
            let live_after = after.get(&name).copied().unwrap_or(0) + cs.min(ca);
            let gone = live_before.saturating_sub(live_after);
            out.extend(std::iter::repeat_n(name, given.min(gone)));
        }
        out
    }

    /// The body of the section `## Changed old tests` of the review pack and the report: the count and
    /// every entry of `lines`, with no cut after 20 entries, else `none`.
    pub fn section(&self) -> String {
        if self.changes.is_empty() {
            return "none".to_string();
        }
        let mut lines = vec![format!("old tests: {} changed", self.changes.len())];
        lines.extend(self.changes.iter().map(Self::entry));
        lines.join("\n")
    }

    /// The line of one entry; `no reason` stands where a Reason is not there.
    fn entry(c: &OldChange) -> String {
        let reason: String = c
            .reason
            .as_deref()
            .unwrap_or("no reason")
            .chars()
            .take(200)
            .map(|ch| if ch.is_control() { ' ' } else { ch })
            .collect();
        format!("  {} by {}: {reason}", c.what, short(&c.sha))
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
        lines.extend(self.changes.iter().take(SHOWN).map(Self::entry));
        if self.changes.len() > SHOWN {
            lines.push(format!("  and {} more", self.changes.len() - SHOWN));
        }
        lines
    }
}

/// The Reason of a commit message: a RED has `RED`, else the text of its `history:` line, else
/// `spec change` when the message holds `spec change:`.
fn reason_of(key: &str, message: &str) -> Option<String> {
    use crate::steps::{Marker, history_reason};
    let subject = message.lines().next().unwrap_or("");
    // The first marker of the subject decides: `refactor:` before a later `RED:` is no RED.
    if matches!(crate::steps::parse_subject_of(key, subject, true), Some((_, Marker::Red))) {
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
    let mut split = false;
    while let Some(meta) = fields.next() {
        let Some(path) = fields.next() else { break };
        let meta = String::from_utf8_lossy(meta);
        let parts: Vec<&str> = meta.trim_start_matches(['\n', ':']).split(' ').collect();
        if parts.len() < 5 {
            continue;
        }
        let status = parts[4].chars().next().unwrap_or('M');
        // A rename of the form `-M` is a removal and an addition, as `--no-renames` gives them.
        if status == 'R' || status == 'C' {
            let Some(new_path) = fields.next() else { break };
            if status == 'R' {
                out.push(Raw {
                    old_mode: parts[0].to_string(),
                    new_mode: "000000".to_string(),
                    old: parts[2].to_string(),
                    new: "0".repeat(parts[3].len()),
                    status: 'D',
                    path: String::from_utf8_lossy(path).into_owned(),
                });
            }
            out.push(Raw {
                old_mode: "000000".to_string(),
                new_mode: parts[1].to_string(),
                old: "0".repeat(parts[2].len()),
                new: parts[3].to_string(),
                status: 'A',
                path: String::from_utf8_lossy(new_path).into_owned(),
            });
            split = true;
            continue;
        }
        out.push(Raw {
            old_mode: parts[0].to_string(),
            new_mode: parts[1].to_string(),
            old: parts[2].to_string(),
            new: parts[3].to_string(),
            status,
            path: String::from_utf8_lossy(path).into_owned(),
        });
    }
    if split {
        // `git` lists the changes by path.
        out.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    }
    out
}

/// Whether `path` is under `crates/<package>/tests/`: Test support when it is no test.
fn under_crate_tests(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() >= 4 && parts[0] == "crates" && parts[2] == "tests"
}

fn blob(root: &Path, id: &str) -> Vec<u8> {
    match crate::git_read::blob(root, None, id) {
        Some(found) => found.unwrap_or_default(),
        None => crate::steps::git(root, &["cat-file", "blob", id]).unwrap_or_default(),
    }
}

/// Whether the words of a test leave it live: no attribute `ignore` or `cfg` (these names exactly)
/// before its `fn`, under junit no call with `.skip`.
fn is_live(words: &str, junit: bool) -> bool {
    if junit {
        let mut it = words.split(' ');
        let skipped = it.next().is_some_and(|w| w == "test" || w == "it")
            && it.next() == Some(".")
            && it.next() == Some("skip");
        return !skipped;
    }
    let head = words.split(" fn ").next().unwrap_or(words);
    let parts: Vec<&str> = head.split(' ').collect();
    !parts
        .windows(3)
        .any(|w| w[0] == "#" && w[1] == "[" && (w[2] == "ignore" || w[2] == "cfg"))
}

/// Whether a test has an attribute `cfg` and no `ignore` (Rust only): it is counted apart.
fn is_cfg_only(words: &str, junit: bool) -> bool {
    if junit {
        return false;
    }
    let head = words.split(" fn ").next().unwrap_or(words);
    let parts: Vec<&str> = head.split(' ').collect();
    let has = |name: &str| parts.windows(3).any(|w| w[0] == "#" && w[1] == "[" && w[2] == name);
    has("cfg") && !has("ignore")
}

/// The language of the tests of a project: what a test and Test support are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lang {
    /// Test functions of `.rs` files; Test support under `crates/*/tests/`.
    Cargo,
    /// Test calls of test files; Test support is each file that matches one of the test globs.
    Junit(Vec<String>),
}

impl Lang {
    /// The language of the `[check]` of the project at `root`.
    pub fn of(root: &Path) -> Lang {
        let check = std::fs::read_to_string(root.join(".stapel/stapel.toml"))
            .ok()
            .and_then(|text| Config::parse_at(&text, root).ok())
            .and_then(|config| config.check)
            .filter(|check| check.runner == "junit");
        match check {
            Some(check) => Lang::Junit(check.tests.unwrap_or_else(|| {
                crate::config::DEFAULT_TEST_GLOBS.iter().map(|g| g.to_string()).collect()
            })),
            None => Lang::Cargo,
        }
    }

    /// Whether the file holds tests that are read.
    fn parses(&self, path: &str) -> bool {
        match self {
            Lang::Cargo => path.ends_with(".rs"),
            Lang::Junit(globs) => crate::steps::is_test_file(path, globs),
        }
    }

    /// Whether the file is Test support (the tests in it apart).
    fn support(&self, path: &str) -> bool {
        match self {
            Lang::Cargo => under_crate_tests(path),
            Lang::Junit(globs) => globs.iter().any(|g| crate::config::glob_matches(g, path)),
        }
    }

    /// The tests of a file and the words of the rest.
    fn split(&self, text: &str) -> (Vec<(String, String)>, String) {
        match self {
            Lang::Cargo => crate::rust_tests::tests_and_rest(text),
            Lang::Junit(_) => crate::ts_tests::tests_and_rest(text),
        }
    }

    /// A test as the judgment compares it: under cargo the last part of its name, so that a move into a
    /// module or another file keeps it, and its words.
    fn key_of(&self, test: &(String, String)) -> TestKey {
        match self {
            Lang::Cargo => (test.0.rsplit("::").next().unwrap_or("").to_string(), test.1.clone()),
            Lang::Junit(_) => test.clone(),
        }
    }
}

type TestKey = (String, String);

/// What one changed file of a commit leaves for the judgment of the whole commit.
#[derive(Default)]
struct Judged {
    path: String,
    /// Test support that changed.
    support_changed: bool,
    /// The words of the rest of a removed Rust file under `tests/`, that an added file may hold again.
    removed_rest: Option<String>,
    /// The old tests that the file lost, with their full names.
    lost: Vec<(String, TestKey)>,
    /// The tests that the file gained.
    gained: Vec<TestKey>,
    /// The words of the rest of an added Rust file.
    added_rest: Option<String>,
}

/// The change `raw` of one commit: each file is compared with itself first.
fn judge_file(root: &Path, lang: &Lang, raw: &Raw) -> Judged {
    let support = lang.support(&raw.path);
    let rust = lang.parses(&raw.path);
    let mut out = Judged { path: raw.path.clone(), ..Judged::default() };
    let mode_changed = raw.old_mode != raw.new_mode;
    if raw.status == 'A' {
        if rust && let Ok(text) = String::from_utf8(blob(root, &raw.new)) {
            let (tests, rest) = lang.split(&text);
            out.gained = tests.iter().map(|t| lang.key_of(t)).collect();
            out.added_rest = Some(rest);
        }
        return out;
    }
    if !rust {
        out.support_changed = support && (raw.old != raw.new || mode_changed);
        return out;
    }
    let old_bytes = blob(root, &raw.old);
    let new_bytes = if raw.status == 'D' { Vec::new() } else { blob(root, &raw.new) };
    let (Ok(old_text), Ok(new_text)) = (String::from_utf8(old_bytes.clone()), String::from_utf8(new_bytes.clone()))
    else {
        out.support_changed = support && (old_bytes != new_bytes || mode_changed);
        return out;
    };
    let (old_tests, old_rest) = lang.split(&old_text);
    let (new_tests, new_rest) = lang.split(&new_text);
    if support {
        if raw.status == 'D' {
            if old_rest != new_rest {
                out.removed_rest = Some(old_rest);
            }
        } else if old_rest != new_rest || mode_changed {
            out.support_changed = true;
        }
    }
    let mut new_keys: Vec<TestKey> = new_tests.iter().map(|t| lang.key_of(t)).collect();
    for test in &old_tests {
        let key = lang.key_of(test);
        match new_keys.iter().position(|t| *t == key) {
            Some(at) => {
                new_keys.remove(at);
            }
            None => out.lost.push((format!("{}::{}", raw.path, test.0), key)),
        }
    }
    out.gained = new_keys;
    out
}

/// The Changed old tests of one commit, as names, from its changes against its first parent. The commit is
/// compared as a whole: a test or a file that comes back with the same text in another changed file is moved.
fn changed_in(root: &Path, lang: &Lang, raws: &[Raw]) -> Vec<String> {
    // A removed file whose content an added file has again is a rename.
    let mut skip = vec![false; raws.len()];
    for i in 0..raws.len() {
        if raws[i].status != 'D' {
            continue;
        }
        if let Some(j) = (0..raws.len()).find(|&j| !skip[j] && raws[j].status == 'A' && raws[j].new == raws[i].old) {
            skip[i] = true;
            skip[j] = true;
        }
    }
    let files: Vec<Judged> = raws
        .iter()
        .zip(&skip)
        .filter(|(_, skipped)| !**skipped)
        .map(|(raw, _)| judge_file(root, lang, raw))
        .collect();
    let mut gained: Vec<TestKey> = files.iter().flat_map(|f| f.gained.iter().cloned()).collect();
    let mut rests: Vec<String> = files.iter().filter_map(|f| f.added_rest.clone()).collect();
    let mut names = Vec::new();
    for file in &files {
        let rest_lost = match &file.removed_rest {
            Some(rest) => match rests.iter().position(|r| r == rest) {
                Some(at) => {
                    rests.remove(at);
                    false
                }
                None => true,
            },
            None => false,
        };
        if file.support_changed || rest_lost {
            names.push(file.path.clone());
        }
        for (name, key) in &file.lost {
            match gained.iter().position(|k| k == key) {
                Some(at) => {
                    gained.remove(at);
                }
                None => names.push(name.clone()),
            }
        }
    }
    names
}

/// The Start commit of the ticket `key` at `at`: the second parent of the newest Base merge of the
/// Range, else the base of `state.json`, else the first parent of the oldest commit of the ticket;
/// `None` when the ticket has none (its first commit is the root commit).
pub fn start_commit(
    root: &Path,
    key: &str,
    at: &str,
    bounds: crate::build_inputs::Bounds,
) -> Result<Option<String>, String> {
    let range = crate::build_inputs::range(root, key, at, bounds)?;
    for sha in range.iter().rev() {
        if let Some(second) = crate::build_inputs::base_merge_parent(root, sha, bounds.base_branch) {
            return Ok(Some(second));
        }
    }
    if let Some(base) = bounds.base {
        return Ok(Some(base.to_string()));
    }
    let Some(oldest) = range.first() else {
        return Ok(None);
    };
    let parents = crate::steps::git_text(root, &["log", "-1", "--format=%P", oldest])?;
    Ok(parents.split_whitespace().next().map(str::to_string))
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
    let lang = Lang::of(root);
    let mut changes = Vec::new();
    for sha in crate::build_inputs::range(root, key, at, bounds)? {
        let (parent, message) = match crate::git_read::parent_and_changes(root, &sha) {
            Some((parent, _, message)) => (parent, message),
            None => {
                let text = crate::steps::git_text(root, &["log", "-1", "--format=%P%x00%B", &sha])?;
                let (parents, message) = text.split_once('\0').unwrap_or(("", ""));
                let Some(parent) = parents.split_whitespace().next() else {
                    continue;
                };
                (parent.to_string(), message.to_string())
            }
        };
        let message = message.as_str();
        // A Base merge is not judged; another merge is judged against its first parent.
        if crate::build_inputs::base_merge_parent(root, &sha, bounds.base_branch).is_some() {
            continue;
        }
        let raw = match crate::git_read::plain_changes(root, &sha) {
            Some(raw) => raw,
            None => crate::steps::git(
                root,
                &["diff-tree", "-r", "-z", "--raw", "--no-renames", "--no-ext-diff", &parent, &sha],
            )?,
        };
        let reason = reason_of(key, message);
        let subject = message.lines().next().unwrap_or("");
        let label = crate::steps::parse_subject_of(key, subject, true).map(|(label, _)| label);
        for what in changed_in(root, &lang, &raw_changes(&raw)) {
            changes.push(OldChange {
                sha: sha.clone(),
                label: label.clone(),
                what,
                reason: reason.clone(),
            });
        }
    }
    Ok(Some(OldTests {
        changes,
        junit: matches!(lang, Lang::Junit(_)),
    }))
}
