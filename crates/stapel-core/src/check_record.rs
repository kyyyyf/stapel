//! The check record: a line of `runs.jsonl` whose field `kind` is `check` (STP-86).
//!
//! This file is the one place that knows the field names of the record on the writing side. The
//! writer calls `CheckRecord::new` and then one method for each other part, in the order of the
//! fields; the stages give the part types below and write no field name. The order of the fields is
//! the order of the calls: `serde_json` keeps it when its feature `preserve_order` is on, as it is
//! in the binary of `stapel-cli`.

use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// The journal file of a ticket that holds the check records.
pub const FILE: &str = "runs.jsonl";

/// The path of the journal file in the folder of a ticket.
pub fn path_in(dir: &Path) -> PathBuf {
    dir.join(FILE)
}

/// A check record under construction: a JSON object with its fields in the order they were put.
pub struct CheckRecord {
    value: Value,
}

impl CheckRecord {
    /// The fields that every check has: `v`, `kind`, `id`, `at`, `ticket`, `head` and `tool`.
    pub fn new(id: &str, at: &str, ticket: &str, head: &str, tool: &str) -> CheckRecord {
        CheckRecord {
            value: json!({
                "v": 1,
                "kind": "check",
                "id": id,
                "at": at,
                "ticket": ticket,
                "head": head,
                "tool": tool,
            }),
        }
    }

    fn put(&mut self, key: &str, value: Value) {
        self.value[key] = value;
    }

    /// The name of a runner other than the default one.
    pub fn runner(&mut self, name: &str) {
        self.put("runner", json!(name));
    }

    /// The toolchain text of the default runner.
    pub fn cargo(&mut self, toolchain: &str) {
        self.put("cargo", json!(toolchain));
    }

    /// The times of the check: the copy, and the build and run of the suite when they were made.
    pub fn times(&mut self, copy: u64, suite_build: Option<u64>, suite_run: Option<u64>) {
        self.put("times", json!({"copy": copy}));
        if let Some(secs) = suite_build {
            self.value["times"]["suite_build"] = json!(secs);
        }
        if let Some(secs) = suite_run {
            self.value["times"]["suite_run"] = json!(secs);
        }
    }

    /// The seconds that the check waited for a cargo slot.
    pub fn slot_wait(&mut self, secs: u64) {
        self.put("slot_wait", json!(secs));
    }

    /// The slowest targets of the suite run.
    pub fn slowest(&mut self, list: Vec<SlowTarget>) {
        self.put("slowest", json!(list));
    }

    /// The path of the log of the check.
    pub fn log(&mut self, path: &Path) {
        self.put("log", json!(path.display().to_string()));
    }

    pub fn level(&mut self, level: &str) {
        self.put("level", json!(level));
    }

    pub fn lock(&mut self, lock: &str) {
        self.put("lock", json!(lock));
    }

    pub fn toolchain(&mut self, toolchain: &str) {
        self.put("toolchain", json!(toolchain));
    }

    pub fn plan_hash(&mut self, hash: &str) {
        self.put("plan_hash", json!(hash));
    }

    pub fn suite_exclude(&mut self, excluded: &[String]) {
        self.put("suite_exclude", json!(excluded));
    }

    pub fn result(&mut self, pass: bool) {
        self.put("result", json!(if pass { "pass" } else { "fail" }));
    }

    pub fn steps(&mut self, steps: Vec<StepRecord>) {
        self.put("steps", json!(steps));
    }

    pub fn suite(&mut self, suite: SuiteRecord) {
        self.put("suite", json!(suite));
    }

    pub fn project_truncated(&mut self) {
        self.put("project_truncated", json!(true));
    }

    pub fn project(&mut self, commands: Vec<ProjectCommand>) {
        self.put("project", json!(commands));
    }

    pub fn guards_truncated(&mut self) {
        self.put("guards_truncated", json!(true));
    }

    pub fn guards(&mut self, guards: Vec<GuardRecord>) {
        self.put("guards", json!(guards));
    }

    pub fn pyramid(&mut self, pyramid: PyramidRecord) {
        self.put("pyramid", json!(pyramid));
    }

    /// Marks the record of a Refactor ticket.
    pub fn ticket_kind_refactor(&mut self) {
        self.put("ticket_kind", json!("refactor"));
    }

    pub fn before(&mut self, before: BeforeRecord) {
        self.put("before", json!(before));
    }

    pub fn lost(&mut self, lost: &[String]) {
        self.put("lost", json!(lost));
    }

    pub fn old_tests(&mut self, old: OldTestsRecord) {
        self.put("old_tests", json!(old));
    }

    pub fn target(&mut self, outcome: &str) {
        self.put("target", json!({"outcome": outcome}));
    }

    pub fn history(&mut self, entries: Vec<HistoryEntry>) {
        self.put("history", json!(entries));
    }

    pub fn history_truncated(&mut self) {
        self.put("history_truncated", json!(true));
    }

    pub fn end(&mut self, end: &str) {
        self.put("end", json!(end));
    }

    pub fn steps_truncated(&mut self) {
        self.put("steps_truncated", json!(true));
    }

    /// The length in bytes of the record as one compact JSON text.
    pub fn text_len(&self) -> usize {
        self.value.to_string().len()
    }

    /// Drops the last step and marks the record `steps_truncated`; false when there is no step left.
    pub fn drop_last_step(&mut self) -> bool {
        let Some(steps) = self.value["steps"].as_array_mut() else {
            return false;
        };
        if steps.pop().is_none() {
            return false;
        }
        self.steps_truncated();
        true
    }

    /// Appends the record as one line to the journal file at `path`.
    pub fn append(&self, path: &Path) -> Result<(), String> {
        crate::journal::append(path, &self.value)
    }
}

/// The first `max` bytes of `text`, cut at a character boundary.
fn cut_bytes(text: &str, max: usize) -> String {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_string()
}

/// The first `max` characters of `text`.
fn cut_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// A target of the slowest list of the suite run.
#[derive(serde::Serialize)]
pub struct SlowTarget {
    pub target: String,
    pub secs: f64,
}

/// The times of a step that ran cargo, in seconds.
#[derive(serde::Serialize, Default, Clone)]
pub struct StepTimes {
    #[serde(skip_serializing_if = "Option::is_none")]
    red: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    green: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    head: Option<u64>,
}

impl StepTimes {
    /// Sets the time of the run `RED`, `GREEN` or `HEAD`.
    pub fn set(&mut self, kind: &str, secs: u64) {
        match kind {
            "RED" => self.red = Some(secs),
            "GREEN" => self.green = Some(secs),
            "HEAD" => self.head = Some(secs),
            _ => {}
        }
    }
}

/// An entry of the field `steps`.
#[derive(serde::Serialize)]
pub struct StepRecord {
    label: String,
    red: Option<String>,
    green: Option<String>,
    outcome: String,
    reason: String,
    tests: usize,
    tests_hash: String,
    names: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    times: Option<StepTimes>,
}

impl StepRecord {
    /// `commits` are the RED and the GREEN commit of the step.
    pub fn new(
        label: &str,
        commits: (Option<String>, Option<String>),
        outcome: &str,
        reason: &str,
        tests: usize,
        tests_hash: &str,
        names: Vec<String>,
    ) -> StepRecord {
        StepRecord {
            label: label.to_string(),
            red: commits.0,
            green: commits.1,
            outcome: outcome.to_string(),
            reason: reason.to_string(),
            tests,
            tests_hash: tests_hash.to_string(),
            names,
            from: None,
            times: None,
        }
    }

    /// A cached step: the id of the record that ran it, and no reason.
    pub fn cached_from(&mut self, from: &str) {
        self.from = Some(from.to_string());
        self.reason = String::new();
    }

    pub fn times(&mut self, times: StepTimes) {
        self.times = Some(times);
    }

    /// Cuts the label and the reason to at most that many bytes each.
    pub fn cut(&mut self, label: usize, reason: usize) {
        self.label = cut_bytes(&self.label, label);
        self.reason = cut_bytes(&self.reason, reason);
    }
}

/// The field `suite`.
#[derive(serde::Serialize)]
pub struct SuiteRecord {
    outcome: String,
    passed: u64,
    failed: u64,
    ignored: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    selection: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    members: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    failing: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    failing_more: Option<usize>,
}

impl SuiteRecord {
    pub fn new(outcome: &str, counts: (u64, u64, u64)) -> SuiteRecord {
        SuiteRecord {
            outcome: outcome.to_string(),
            passed: counts.0,
            failed: counts.1,
            ignored: counts.2,
            selection: None,
            members: None,
            failing: None,
            failing_more: None,
        }
    }

    /// The suite was the members of the ticket suite.
    pub fn ticket(&mut self, members: usize) {
        self.selection = Some("ticket");
        self.members = Some(members);
    }

    /// The failing names and how many more there are; nothing when there is no name.
    pub fn failing(&mut self, names: &[String], more: usize) {
        if !names.is_empty() {
            self.failing = Some(names.to_vec());
            self.failing_more = Some(more);
        }
    }
}

/// An entry of the field `project`.
#[derive(serde::Serialize)]
pub struct ProjectCommand {
    command: String,
    outcome: String,
}

impl ProjectCommand {
    pub fn new(command: &str, outcome: &str) -> ProjectCommand {
        ProjectCommand {
            command: command.to_string(),
            outcome: outcome.to_string(),
        }
    }

    /// Cuts the command to at most that many characters.
    pub fn cut(&mut self, max: usize) {
        self.command = cut_chars(&self.command, max);
    }
}

/// An entry of the field `guards`.
#[derive(serde::Serialize)]
pub struct GuardRecord {
    name: String,
    outcome: String,
    new: usize,
    removed: usize,
}

impl GuardRecord {
    pub fn new(name: &str, outcome: &str, new: usize, removed: usize) -> GuardRecord {
        GuardRecord {
            name: name.to_string(),
            outcome: outcome.to_string(),
            new,
            removed,
        }
    }

    /// Cuts the name to at most that many characters.
    pub fn cut(&mut self, max: usize) {
        self.name = cut_chars(&self.name, max);
    }
}

/// The counts of the pyramid by level, in the order of the levels.
struct LevelCounts(Vec<(String, u64)>);

impl serde::Serialize for LevelCounts {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (level, count) in &self.0 {
            map.serialize_entry(level, count)?;
        }
        map.end()
    }
}

/// The field `pyramid`.
#[derive(serde::Serialize)]
pub struct PyramidRecord {
    outcome: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    counts: Option<LevelCounts>,
    #[serde(skip_serializing_if = "Option::is_none")]
    no_level: Option<u64>,
    worse: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wrote: Option<bool>,
}

impl PyramidRecord {
    /// An outcome with no counts and no worse level.
    pub fn bare(outcome: &str) -> PyramidRecord {
        PyramidRecord {
            outcome: outcome.to_string(),
            counts: None,
            no_level: None,
            worse: Vec::new(),
            wrote: None,
        }
    }

    /// The counts by level and the count of tests with no level.
    pub fn with_counts(mut self, counts: Vec<(String, u64)>, no_level: u64) -> PyramidRecord {
        // A level named twice keeps its first place and takes the last count, as a JSON object does.
        let mut list: Vec<(String, u64)> = Vec::new();
        for (level, count) in counts {
            match list.iter_mut().find(|(known, _)| *known == level) {
                Some(entry) => entry.1 = count,
                None => list.push((level, count)),
            }
        }
        self.counts = Some(LevelCounts(list));
        self.no_level = Some(no_level);
        self
    }

    /// The levels that got worse.
    pub fn with_worse(mut self, worse: Vec<String>) -> PyramidRecord {
        self.worse = worse;
        self
    }

    /// Whether the baseline file was written.
    pub fn with_wrote(mut self, wrote: bool) -> PyramidRecord {
        self.wrote = Some(wrote);
        self
    }
}

/// The field `before`.
#[derive(serde::Serialize)]
pub struct BeforeRecord {
    outcome: String,
    passed: u64,
    failed: u64,
    ignored: u64,
    cached: bool,
    commit: Option<String>,
}

impl BeforeRecord {
    pub fn new(
        outcome: &str,
        counts: (u64, u64, u64),
        cached: bool,
        commit: Option<&str>,
    ) -> BeforeRecord {
        BeforeRecord {
            outcome: outcome.to_string(),
            passed: counts.0,
            failed: counts.1,
            ignored: counts.2,
            cached,
            commit: commit.map(String::from),
        }
    }
}

/// The field `old_tests`.
#[derive(serde::Serialize)]
pub struct OldTestsRecord {
    changed: usize,
    unexplained: usize,
}

impl OldTestsRecord {
    pub fn new(changed: usize, unexplained: usize) -> OldTestsRecord {
        OldTestsRecord { changed, unexplained }
    }
}

/// An entry of the field `history`.
#[derive(serde::Serialize)]
pub struct HistoryEntry {
    commit: String,
    reason: String,
}

impl HistoryEntry {
    pub fn new(commit: &str, reason: &str) -> HistoryEntry {
        HistoryEntry {
            commit: commit.to_string(),
            reason: reason.to_string(),
        }
    }

    /// Cuts the reason to at most that many characters.
    pub fn cut(&mut self, max: usize) {
        self.reason = cut_chars(&self.reason, max);
    }
}
