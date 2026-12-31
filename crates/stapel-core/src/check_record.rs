//! The check record: a line of `runs.jsonl` whose field `kind` is `check` (STP-86).
//!
//! This file is the one place that knows the field names of the record on the writing side. The
//! writer calls `CheckRecord::new` and then one method for each other part, in the order of the
//! fields; the stages give the part types below and write no field name. The order of the fields is
//! the order of the calls: `serde_json` keeps it when its feature `preserve_order` is on, as it is
//! in the binary of `stapel-cli`.

use crate::journal::Entry;
use serde_json::{Map, Value, json};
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

    pub fn set_level(&mut self, level: &str) {
        self.put("level", json!(level));
    }

    pub fn set_lock(&mut self, lock: &str) {
        self.put("lock", json!(lock));
    }

    pub fn set_toolchain(&mut self, toolchain: &str) {
        self.put("toolchain", json!(toolchain));
    }

    pub fn set_plan_hash(&mut self, hash: &str) {
        self.put("plan_hash", json!(hash));
    }

    pub fn suite_exclude(&mut self, excluded: &[String]) {
        self.put("suite_exclude", json!(excluded));
    }

    pub fn set_result(&mut self, pass: bool) {
        self.put("result", json!(if pass { "pass" } else { "fail" }));
    }

    pub fn set_steps(&mut self, steps: Vec<StepRecord>) {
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

/// A field of a record as a reader sees it: not there, there with another type than the writer
/// gives, or there with a usable value.
#[derive(Debug, PartialEq)]
pub enum Field<T> {
    Missing,
    Wrong,
    Has(T),
}

/// A step of a record that was read, as a view into the record.
pub struct StepView<'a>(&'a Value);

impl<'a> StepView<'a> {
    pub fn outcome(&self) -> Option<&'a str> {
        self.0.get("outcome").and_then(Value::as_str)
    }

    pub fn red(&self) -> Option<&'a str> {
        self.0.get("red").and_then(Value::as_str)
    }

    pub fn green(&self) -> Option<&'a str> {
        self.0.get("green").and_then(Value::as_str)
    }

    pub fn tests_hash(&self) -> Option<&'a str> {
        self.0.get("tests_hash").and_then(Value::as_str)
    }

    /// The id of the record that ran a cached step.
    pub fn from(&self) -> Option<&'a str> {
        self.0.get("from").and_then(Value::as_str)
    }
}

/// The three ways to read the check records of a ticket folder. A reader that cannot read the file
/// decides alone what that means; the strict ways give the error text of the journal reader.
impl CheckRecord {
    fn of(map: Map<String, Value>) -> Option<CheckRecord> {
        let record = CheckRecord {
            value: Value::Object(map),
        };
        (record.text("kind") == Some("check")).then_some(record)
    }

    /// The record of a map that is already read: none when its `kind` is not `check`.
    pub fn from_map(map: &Map<String, Value>) -> Option<CheckRecord> {
        CheckRecord::of(map.clone())
    }

    /// Strict: the check records of the folder `dir` in file order, from the lines the journal reader
    /// takes with `v` equal to 1.
    pub fn strict(dir: &Path) -> Result<Vec<CheckRecord>, String> {
        Ok(crate::journal::read(&path_in(dir))?
            .into_iter()
            .filter_map(|(_, e)| match e {
                Entry::V1(m) => CheckRecord::of(m),
                _ => None,
            })
            .collect())
    }

    /// Strict with legacy lines: the same, and the lines with no `v` too.
    pub fn strict_and_legacy(dir: &Path) -> Result<Vec<CheckRecord>, String> {
        Ok(crate::journal::read(&path_in(dir))?
            .into_iter()
            .filter_map(|(_, e)| match e {
                Entry::V1(m) | Entry::Legacy(m) => CheckRecord::of(m),
                Entry::Problem(_) => None,
            })
            .collect())
    }

    /// Loose: the check records of the folder `dir` in file order, from every line that is a JSON
    /// object, whatever its `v` and its length. A file that cannot be read as UTF-8 text has none.
    pub fn loose(dir: &Path) -> Vec<CheckRecord> {
        let Ok(text) = std::fs::read_to_string(path_in(dir)) else {
            return Vec::new();
        };
        text.lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter_map(|value| match value {
                Value::Object(map) => CheckRecord::of(map),
                _ => None,
            })
            .collect()
    }

    /// The newest record of the strict way that is well formed, the one `current` judges.
    pub fn newest_well_formed(dir: &Path) -> Option<CheckRecord> {
        CheckRecord::strict(dir)
            .unwrap_or_default()
            .into_iter()
            .rev()
            .find(CheckRecord::well_formed)
    }

    fn text(&self, name: &str) -> Option<&str> {
        self.value.get(name).and_then(Value::as_str)
    }

    pub fn id(&self) -> Option<&str> {
        self.text("id")
    }

    pub fn at(&self) -> Option<&str> {
        self.text("at")
    }

    pub fn ticket(&self) -> Option<&str> {
        self.text("ticket")
    }

    pub fn head(&self) -> Option<&str> {
        self.text("head")
    }

    pub fn tool(&self) -> Option<&str> {
        self.text("tool")
    }

    pub fn result(&self) -> Option<&str> {
        self.text("result")
    }

    /// The word of the field `level`, whatever it is; none when the field is missing or no text.
    /// Each reader fills in its own word.
    pub fn level(&self) -> Option<&str> {
        self.text("level")
    }

    pub fn lock(&self) -> Option<&str> {
        self.text("lock")
    }

    pub fn toolchain(&self) -> Option<&str> {
        self.text("toolchain")
    }

    pub fn plan_hash(&self) -> Option<&str> {
        self.text("plan_hash")
    }

    /// Whether the record has a full commit id in `head` and a `result` of pass or fail.
    pub fn well_formed(&self) -> bool {
        let head = self.head();
        let result = self.result();
        head.is_some_and(|h| {
            (h.len() == 40 || h.len() == 64) && h.bytes().all(|b| b.is_ascii_hexdigit())
        }) && matches!(result, Some("pass" | "fail"))
    }

    /// The steps, when the field `steps` is a list.
    pub fn steps(&self) -> Option<Vec<StepView<'_>>> {
        self.value
            .get("steps")
            .and_then(Value::as_array)
            .map(|steps| steps.iter().map(StepView).collect())
    }

    /// The seconds of the suite run, `times.suite_run`.
    pub fn suite_run_secs(&self) -> Option<u64> {
        self.value
            .get("times")
            .and_then(|t| t.get("suite_run"))
            .and_then(Value::as_u64)
    }

    /// The outcome of the field `suite`.
    pub fn suite_outcome(&self) -> Option<&str> {
        self.value
            .get("suite")
            .and_then(|s| s.get("outcome"))
            .and_then(Value::as_str)
    }

    /// The outcome of the pyramid guard.
    pub fn pyramid_outcome(&self) -> Option<&str> {
        self.value
            .get("pyramid")?
            .get("outcome")?
            .as_str()
    }

    /// The counts of the pyramid by level, in the order of the record, that are whole numbers from 0;
    /// none when `pyramid.counts` is no object.
    pub fn pyramid_counts(&self) -> Option<Vec<(String, u64)>> {
        self.value
            .get("pyramid")
            .and_then(|p| p.get("counts"))
            .and_then(Value::as_object)
            .map(|c| {
                c.iter()
                    .filter_map(|(k, v)| v.as_u64().map(|n| (k.clone(), n)))
                    .collect()
            })
    }

    /// Whether the run wrote the baseline of the pyramid.
    pub fn pyramid_wrote(&self) -> bool {
        self.value
            .get("pyramid")
            .and_then(|p| p.get("wrote"))
            .and_then(Value::as_bool)
            == Some(true)
    }

    /// The levels that the pyramid made worse; those that are text.
    pub fn pyramid_worse(&self) -> Vec<String> {
        self.value
            .get("pyramid")
            .and_then(|p| p.get("worse"))
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect())
            .unwrap_or_default()
    }

    /// The counts of the flags of `stapel suite`: the count of each of `levels`, as it is, 0 for a
    /// level that is missing or no whole number, and the count of tests with no level. None when
    /// `pyramid.counts` is no object or `pyramid.no_level` is no whole number.
    pub fn flag_counts(&self, levels: &[String]) -> Option<(Vec<i128>, i128)> {
        let counts = self.value["pyramid"]["counts"].as_object()?;
        let no_level = self.value["pyramid"]["no_level"].as_i64()?;
        let per = levels
            .iter()
            .map(|l| counts.get(l).and_then(|c| c.as_i64()).unwrap_or(0) as i128)
            .collect();
        Some((per, no_level as i128))
    }

    fn outcomes(&self, name: &str) -> Field<Vec<Option<&str>>> {
        match self.value.get(name) {
            None => Field::Missing,
            Some(Value::Array(items)) => Field::Has(
                items
                    .iter()
                    .map(|i| i.get("outcome").and_then(Value::as_str))
                    .collect(),
            ),
            Some(_) => Field::Wrong,
        }
    }

    /// The outcome of each entry of `steps`; an entry with no outcome gives none.
    pub fn steps_outcomes(&self) -> Field<Vec<Option<&str>>> {
        self.outcomes("steps")
    }

    /// The outcome of each entry of `project`.
    pub fn project_outcomes(&self) -> Field<Vec<Option<&str>>> {
        self.outcomes("project")
    }

    /// The outcome of each entry of `guards`.
    pub fn guards_outcomes(&self) -> Field<Vec<Option<&str>>> {
        self.outcomes("guards")
    }

    /// Whether `steps_truncated`, `project_truncated` or `guards_truncated` is there and is not `false`.
    pub fn truncated(&self) -> bool {
        ["steps_truncated", "project_truncated", "guards_truncated"]
            .iter()
            .any(|k| self.value.get(*k).is_some_and(|v| v != &Value::Bool(false)))
    }

    /// Whether the before run of a Refactor ticket passed: `Missing` with no `before`.
    pub fn before_passed(&self) -> Field<bool> {
        match self.value.get("before") {
            None => Field::Missing,
            Some(before) => Field::Has(matches!(
                before.get("outcome").and_then(Value::as_str),
                Some("pass" | "cached")
            )),
        }
    }

    /// The number of lost tests, when `lost` is a list.
    pub fn lost_count(&self) -> Field<usize> {
        match self.value.get("lost") {
            None => Field::Missing,
            Some(Value::Array(items)) => Field::Has(items.len()),
            Some(_) => Field::Wrong,
        }
    }

    /// The count of changed old tests with no reason, `old_tests.unexplained`.
    pub fn old_tests_unexplained(&self) -> Field<u64> {
        match self.value.get("old_tests") {
            None => Field::Missing,
            Some(old) => match old.get("unexplained").and_then(Value::as_u64) {
                Some(n) => Field::Has(n),
                None => Field::Wrong,
            },
        }
    }

    /// The outcome of the pyramid guard of a check record whose only failed part is that guard with the
    /// outcome `worse` or `removed` (STP-57 AC-13); none for any other record.
    pub fn pyramid_only(&self) -> Option<&str> {
        if self.result() != Some("fail") {
            return None;
        }
        if self.level() == Some("steps") {
            return None;
        }
        if self.truncated() {
            return None;
        }
        let all = |field: Field<Vec<Option<&str>>>, good: &dyn Fn(&str) -> bool| match field {
            Field::Missing => true,
            Field::Has(items) => items.iter().all(|o| o.is_some_and(good)),
            Field::Wrong => false,
        };
        let suite = self.suite_outcome();
        if !suite.is_some_and(|s| s == "pass" || s == "skipped")
            || !all(self.steps_outcomes(), &crate::outcomes::passing)
            || !all(self.project_outcomes(), &|o| o == "pass" || o == "skipped")
            || !all(self.guards_outcomes(), &|o| o == "pass")
        {
            return None;
        }
        // A Refactor ticket (STP-83 AC-28): the before run passed, the Lost tests were compared and
        // none is lost, and no changed old test lacks a Reason.
        match self.before_passed() {
            Field::Has(passed) => {
                if !passed || self.lost_count() != Field::Has(0) {
                    return None;
                }
            }
            _ => {
                if !matches!(self.lost_count(), Field::Missing | Field::Has(0)) {
                    return None;
                }
            }
        }
        if !matches!(self.old_tests_unexplained(), Field::Missing | Field::Has(0)) {
            return None;
        }
        match self.pyramid_outcome()? {
            o @ ("worse" | "removed") => Some(o),
            _ => None,
        }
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
