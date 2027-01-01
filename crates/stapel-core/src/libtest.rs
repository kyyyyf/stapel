//! STP-85: the one reader of the standard output of libtest.
//!
//! The output is a row of File outputs. Each File output holds the Own lines of one test file (its result
//! lines and its summaries) and the Messages of its failing tests. A Message is the captured output of a
//! failing test, after its heading `---- <name> stdout ----`. Where a Message ends is the table of ends
//! of the ticket STP-85, read in the order of its rows:
//!
//! 1. the first Agreeing list with the open name: a Closing list outside every Nested run whose result
//!    line has as many failed tests as the list has names, whose tests add up to the `<n>` of the File
//!    output, that holds every name with a line `FAILED` and at most as many other names as result lines
//!    are lost;
//! 2. the rule of STP-78: the first list with exactly the failed names of the file, or the first list with
//!    the open name when no exact list follows before the next heading of that name in a later file;
//! 3. the end of the output.
//!
//! A heading of a name that failed later in the same File output ends the Message before any list.
//! All Closing lists and all lines `running` and `test result:` are read once before the walk.

use std::collections::{HashMap, HashSet};

/// The numbers of a line `test result:`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    /// Whether the status word is `ok`; otherwise it is `FAILED`.
    pub ok: bool,
    pub passed: usize,
    pub failed: usize,
    pub ignored: usize,
    pub measured: usize,
    pub filtered: usize,
}

impl Counts {
    /// The tests of the result line: passed, failed, ignored and measured; the filtered ones are not in it.
    pub fn sum(&self) -> usize {
        self.passed + self.failed + self.ignored + self.measured
    }
}

/// What libtest printed for one test file.
#[derive(Debug, Default, PartialEq)]
pub struct FileOutput {
    /// The `<n>` of its line `running <n> tests`; none for the lines before the first such line.
    pub tests: Option<usize>,
    /// The libtest name and the result word of each result line that is an Own line.
    pub results: Vec<(String, String)>,
    /// The name of a failing test and the lines of its Message, one entry for each heading.
    pub messages: Vec<(String, Vec<String>)>,
    /// The lines `test result:` that are Own lines.
    pub summaries: Vec<Counts>,
    /// Every Own line of the File output, in order: its line `running`, and every line that is in no Message.
    pub own: Vec<String>,
}

/// The File outputs of a standard output, in order. The first one holds the lines before the first line
/// `running <n> tests`.
#[derive(Debug, Default, PartialEq)]
pub struct Reading {
    pub files: Vec<FileOutput>,
}

impl Reading {
    /// Every Own result line of every File output, in the order of the output.
    pub fn results(&self) -> impl Iterator<Item = &(String, String)> {
        self.files.iter().flat_map(|f| f.results.iter())
    }

    /// Every Own line of the output, in order: no line of a Message.
    pub fn own_lines(&self) -> impl Iterator<Item = &str> {
        self.files.iter().flat_map(|f| f.own.iter().map(String::as_str))
    }

    /// Every Message of every File output, in the order of the output.
    pub fn messages(&self) -> impl Iterator<Item = &(String, Vec<String>)> {
        self.files.iter().flat_map(|f| f.messages.iter())
    }
}

/// The libtest name and the result word of a line `test <name> ... <result>`.
pub fn result_line(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("test ")?;
    let (name, result) = rest.rsplit_once(" ... ")?;
    Some((name.strip_suffix(" - should panic").unwrap_or(name), result))
}

/// The name of a heading `---- <name> stdout ----`.
fn heading(line: &str) -> Option<&str> {
    line.strip_prefix("---- ")?.strip_suffix(" stdout ----")
}

/// The `<n>` of a line `running <n> test` or `running <n> tests`.
fn running_tests(line: &str) -> Option<usize> {
    let rest = line.strip_prefix("running ")?;
    let (number, word) = rest.split_once(' ')?;
    if word != "test" && word != "tests" {
        return None;
    }
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    number.parse().ok()
}

/// The numbers of a line `test result: <ok|FAILED>. <p> passed; <f> failed; <i> ignored; <m> measured; ...`.
fn counts(line: &str) -> Option<Counts> {
    let rest = line.strip_prefix("test result: ")?;
    let (status, rest) = rest.split_once(". ")?;
    if status != "ok" && status != "FAILED" {
        return None;
    }
    let mut found: [Option<usize>; 5] = [None; 5];
    for part in rest.split("; ") {
        let Some((number, label)) = part.split_once(' ') else {
            continue;
        };
        let slot = match label {
            "passed" => 0,
            "failed" => 1,
            "ignored" => 2,
            "measured" => 3,
            "filtered out" => 4,
            _ => continue,
        };
        if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        found[slot] = Some(number.parse().ok()?);
    }
    Some(Counts {
        ok: status == "ok",
        passed: found[0]?,
        failed: found[1]?,
        ignored: found[2]?,
        measured: found[3]?,
        filtered: found[4].unwrap_or(0),
    })
}

/// A Closing list: the line `failures:`, indented names, then the line `test result: FAILED`.
struct List<'a> {
    /// The index of the line `failures:`.
    at: usize,
    names: Vec<&'a str>,
    /// The numbers of the result line that follows, none when that line is broken.
    counts: Option<Counts>,
}

/// A line `running <n> tests` or `test result:` of the output, wherever it stands.
enum Event {
    Run(usize),
    Done(usize),
}

/// What the walk knows of the File output that it reads.
#[derive(Default)]
struct Current {
    tests: Option<usize>,
    /// The names with a line `FAILED`, in the order of the lines, and the place of each in that order.
    failed: Vec<String>,
    place: HashMap<String, usize>,
    /// The lines with the result `ok`, `FAILED` or `ignored`.
    lines: usize,
    /// For each list (by the index of its line `failures:`): whether it is an Agreeing list by its
    /// numbers, and whether it holds exactly the failed names.
    facts: HashMap<usize, (bool, bool)>,
    /// The last search for an exact list: the list index it started from, and the first exact list found
    /// from there on. It answers every later search that starts at or after the same place, so the lists
    /// are searched once for a file.
    exact_from: Option<(usize, Option<usize>)>,
}

struct Reader<'a> {
    lines: Vec<&'a str>,
    lists: Vec<List<'a>>,
    events: Vec<(usize, Event)>,
    /// The index of each line `running <n> tests`.
    runs: Vec<usize>,
    /// The index of each heading.
    headings: Vec<(usize, &'a str)>,
    by_name: HashMap<&'a str, Vec<usize>>,
}

impl<'a> Reader<'a> {
    fn new(stdout: &'a str) -> Self {
        let lines: Vec<&str> = stdout.lines().collect();
        let mut lists = Vec::new();
        let mut events = Vec::new();
        let mut runs = Vec::new();
        let mut headings = Vec::new();
        let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, line) in lines.iter().enumerate() {
            if let Some(n) = running_tests(line) {
                events.push((i, Event::Run(n)));
                runs.push(i);
            } else if let Some(c) = counts(line) {
                events.push((i, Event::Done(c.sum())));
            } else if let Some(name) = heading(line) {
                headings.push((i, name));
                by_name.entry(name).or_default().push(i);
            } else if *line == "failures:" {
                let names: Vec<&str> = lines[i + 1..]
                    .iter()
                    .take_while(|l| l.starts_with("    "))
                    .map(|l| l.trim_start())
                    .collect();
                let after = i + 1 + names.len();
                let result = lines[after..].iter().position(|l| !l.is_empty());
                if let Some(q) = result.map(|p| after + p).filter(|q| lines[*q].starts_with("test result: FAILED")) {
                    lists.push(List {
                        at: i,
                        names,
                        counts: counts(lines[q]),
                    });
                }
            }
        }
        Reader {
            lines,
            lists,
            events,
            runs,
            headings,
            by_name,
        }
    }

    /// The facts of a list against the file that is read: (agrees by its numbers, holds exactly the failed names).
    fn facts(&self, index: usize, file: &mut Current) -> (bool, bool) {
        if let Some(known) = file.facts.get(&index) {
            return *known;
        }
        let list = &self.lists[index];
        let names: HashSet<&str> = list.names.iter().copied().collect();
        let exact = list.names.len() == file.failed.len() && file.failed.iter().all(|f| names.contains(f.as_str()));
        let agrees = match (list.counts, file.tests) {
            (Some(c), Some(n)) if file.lines <= n => {
                let others = list.names.iter().filter(|name| !file.place.contains_key(**name)).count();
                c.sum() == n
                    && c.failed == list.names.len()
                    && file.failed.iter().all(|f| names.contains(f.as_str()))
                    && others <= n - file.lines
            }
            _ => false,
        };
        file.facts.insert(index, (agrees, exact));
        (agrees, exact)
    }

    /// The index of the line that ends the Message that opens at the heading `at` of `name`: the line
    /// `failures:` of a list, the heading of a name that failed later, or the end of the output.
    fn message_end(&self, at: usize, name: &str, file: &mut Current) -> usize {
        let end = self.lines.len();
        let place = file.place[name];
        let cut = self.headings[self.headings.partition_point(|(i, _)| *i <= at)..]
            .iter()
            .find(|(_, h)| file.place.get(*h).is_some_and(|p| *p > place))
            .map_or(end, |(i, _)| *i);
        let first = self.lists.partition_point(|l| l.at <= at);
        let last = self.lists.partition_point(|l| l.at < cut);
        // Row 1: the first Agreeing list with the open name, outside every Nested run.
        let mut stack: Vec<usize> = Vec::new();
        let mut next = self.events.partition_point(|(i, _)| *i <= at);
        for index in first..last {
            while next < self.events.len() && self.events[next].0 < self.lists[index].at {
                match self.events[next].1 {
                    Event::Run(n) => stack.push(n),
                    Event::Done(sum) => {
                        if let Some(open) = stack.iter().rposition(|n| *n == sum) {
                            stack.truncate(open);
                        }
                    }
                }
                next += 1;
            }
            let list = &self.lists[index];
            let nested = list.counts.is_some_and(|c| stack.contains(&c.sum()));
            if !nested && list.names.contains(&name) && self.facts(index, file).0 {
                return list.at;
            }
        }
        // Row 2: the rule of STP-78.
        for index in first..last {
            let list = &self.lists[index];
            if self.facts(index, file).1 || (list.names.contains(&name) && !self.exact_follows(index, name, file)) {
                return list.at;
            }
        }
        // Row 3.
        cut
    }

    /// Whether an exact list follows the list `index`, before a heading of `name` that comes after a
    /// line `running <n> tests`: that heading belongs to a later test file in which a test with the name failed.
    fn exact_follows(&self, index: usize, name: &str, file: &mut Current) -> bool {
        let after = self.lists[index].at;
        let start = index + 1;
        let found = match file.exact_from {
            Some((from, found)) if from <= start && found.is_none_or(|f| f >= start) => found,
            _ => {
                let found = (start..self.lists.len()).find(|later| self.facts(*later, file).1);
                file.exact_from = Some((start, found));
                found
            }
        };
        let Some(exact) = found.map(|f| self.lists[f].at) else {
            return false;
        };
        let run = self.runs.partition_point(|r| *r <= after);
        let Some(run) = self.runs.get(run) else {
            return true;
        };
        let at = self.by_name.get(name).map_or(&[][..], |v| v.as_slice());
        let heading = at.get(at.partition_point(|h| h <= run));
        heading.is_none_or(|h| exact < *h)
    }
}

/// Reads a standard output that holds the failures of one test file at most: a step run or one run of
/// `stapel pyramid --time`. A cargo run of the suite of `stapel check` has no `--no-fail-fast`, but its
/// output is not always of one file: a real run of cargo 1.100.1 printed two failing outputs for one
/// `Doc-tests` line, and a target with `harness = false` prints no line `running`. The suite therefore
/// starts with this rule and takes `read` when the reading lost a failing output (`reading_of_run` in
/// `check/suite.rs`).
/// The output can hold passing files before the failing one. The rule is that of the old `own_lines`: from
/// the first heading `---- <name> stdout ----`, also of a name with no line `FAILED`, up to the last line
/// `failures:` of the output no line is an Own line. The result is one File output with no Messages; its
/// `tests` is the first `<n>` of a line `running <n> tests`.
pub fn read_one_file(stdout: &str) -> Reading {
    let last = stdout.lines().enumerate().filter(|(_, l)| *l == "failures:").map(|(i, _)| i).last();
    let mut file = FileOutput::default();
    let mut skipping = false;
    for (i, line) in stdout.lines().enumerate() {
        if line.starts_with("---- ") && line.ends_with(" stdout ----") {
            skipping = true;
            continue;
        }
        if skipping && Some(i) == last {
            skipping = false;
        }
        if skipping {
            continue;
        }
        if let Some(n) = running_tests(line) {
            file.tests.get_or_insert(n);
        } else if let Some((name, result)) = result_line(line) {
            file.results.push((name.to_string(), result.to_string()));
        } else if let Some(c) = counts(line) {
            file.summaries.push(c);
        }
        file.own.push(line.to_string());
    }
    Reading { files: vec![file] }
}

/// Reads the standard output `stdout` of a run of libtest.
///
/// A line `running <n> tests` that is no part of a Message opens a File output. In the part `failures:`
/// of a File output, the heading of a name with a line `FAILED` in it opens a Message. Every other line
/// that is no part of a Message is an Own line: its result line or summary belongs to the File output.
pub fn read(stdout: &str) -> Reading {
    let reader = Reader::new(stdout);
    let mut reading = Reading {
        files: vec![FileOutput::default()],
    };
    let mut file = Current::default();
    let mut failures = false;
    let mut i = 0;
    while i < reader.lines.len() {
        let line = reader.lines[i];
        let out = reading.files.last_mut().expect("a File output");
        if failures {
            if let Some(name) = heading(line).filter(|h| file.place.contains_key(*h)) {
                let end = reader.message_end(i, name, &mut file);
                let text = reader.lines[i + 1..end].iter().map(|l| l.to_string()).collect();
                out.messages.push((name.to_string(), text));
                i = end;
                continue;
            }
        } else if line == "failures:" {
            failures = true;
            out.own.push(line.to_string());
            i += 1;
            continue;
        }
        if let Some(n) = running_tests(line) {
            file = Current {
                tests: Some(n),
                ..Current::default()
            };
            failures = false;
            reading.files.push(FileOutput {
                tests: Some(n),
                ..FileOutput::default()
            });
        } else if let Some((name, result)) = result_line(line) {
            let mut changed = false;
            if result == "ok" || result.starts_with("FAILED") || result == "ignored" || result.starts_with("ignored,") {
                file.lines += 1;
                changed = true;
            }
            if result.starts_with("FAILED") && !file.place.contains_key(name) {
                file.place.insert(name.to_string(), file.failed.len());
                file.failed.push(name.to_string());
                changed = true;
            }
            if changed {
                // The facts of a list depend on `failed` and `lines`: a later result line makes them stale.
                file.facts.clear();
                file.exact_from = None;
            }
            out.results.push((name.to_string(), result.to_string()));
        } else if let Some(c) = counts(line) {
            out.summaries.push(c);
        }
        reading.files.last_mut().expect("a File output").own.push(line.to_string());
        i += 1;
    }
    reading
}
