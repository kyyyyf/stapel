//! STP-78: reads the standard output of one cargo Run of `stapel suite` into result lines and Messages.
//! A Message is the captured output that libtest prints for a failing test under `---- <name> stdout ----`.

/// What a Run printed: its result lines and its Messages, both in the order of the output.
#[derive(Default)]
pub(crate) struct Parsed {
    /// The libtest name and the result word of each result line outside a Message.
    pub results: Vec<(String, String)>,
    /// The name of a failing test and its Message, one entry for each heading.
    pub messages: Vec<(String, Message)>,
}

/// A Message after the limits: the last 50 lines at most, each of 1000 characters at most.
#[derive(Default, Debug, PartialEq)]
pub(crate) struct Message {
    /// The number of earlier lines that the cut left out; 0 when nothing was cut.
    pub left_out: usize,
    /// The lines that stay.
    pub lines: Vec<String>,
}

impl Message {
    /// The line `<n> earlier lines left out`, when lines were left out.
    pub fn cut_line(&self) -> Option<String> {
        (self.left_out > 0).then(|| format!("{} earlier lines left out", self.left_out))
    }
}

const MAX_LINES: usize = 50;
const MAX_CHARS: usize = 1000;

/// Where the reader is in the output of one test file.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    /// The result lines, before the first `failures:` of the file.
    Results,
    /// After that `failures:`: the headings and the closing list.
    Failures,
}

/// The name of a heading `---- <name> stdout ----`.
fn heading(line: &str) -> Option<&str> {
    line.strip_prefix("---- ")?.strip_suffix(" stdout ----")
}

/// Whether the lines after a line `failures:` are the closing list of exactly the names `failed`, then
/// the line `test result: FAILED`.
fn closing_list(rest: &[&str], failed: &[String]) -> bool {
    let listed = listed_names(rest);
    if listed.len() != failed.len() || !failed.iter().all(|f| listed.contains(&f.as_str())) {
        return false;
    }
    result_follows(&rest[listed.len()..])
}

/// The indented names at the start of `rest`, the lines after a line `failures:`.
fn listed_names<'a>(rest: &[&'a str]) -> Vec<&'a str> {
    rest.iter()
        .take_while(|l| l.starts_with("    "))
        .map(|l| l.trim_start())
        .collect()
}

/// Whether the first line that is not empty in `after` is `test result: FAILED`.
fn result_follows(after: &[&str]) -> bool {
    after
        .iter()
        .find(|l| !l.is_empty())
        .is_some_and(|l| l.starts_with("test result: FAILED"))
}

/// Whether the lines after a line `failures:` are a list that holds `name`, then `test result: FAILED`:
/// the closing list of a file in which a result line was lost, so that its names are not all known.
fn list_with(rest: &[&str], name: &str) -> bool {
    let listed = listed_names(rest);
    listed.contains(&name) && result_follows(&rest[listed.len()..])
}

/// Whether a line opens a test file: `running <n> test` or `running <n> tests`.
fn running_line(line: &str) -> bool {
    line.starts_with("running ") && (line.ends_with(" tests") || line.ends_with(" test"))
}

/// Whether an exact closing list of `failed` follows in `rest`, at a line `failures:`. The search stops
/// with the answer no at the heading of `open` after a line `running <n> test(s)`: an exact list after
/// that heading belongs to a later test file in which a test with the same name failed.
fn exact_list_follows(rest: &[&str], failed: &[String], open: &str) -> bool {
    let mut later_file = false;
    for (j, l) in rest.iter().enumerate() {
        if running_line(l) {
            later_file = true;
        } else if later_file && heading(l) == Some(open) {
            return false;
        } else if *l == "failures:" && closing_list(&rest[j + 1..], failed) {
            return true;
        }
    }
    false
}

/// Applies the limits to a Message: control characters other than the tab go first, then the blank
/// lines at both ends, then a line over 1000 characters is cut, then only the last 50 lines stay.
fn trimmed(lines: Vec<String>) -> Message {
    let mut lines: Vec<String> = lines
        .into_iter()
        .map(|l| l.chars().filter(|c| *c == '\t' || !c.is_control()).collect())
        .collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    let blank = lines.iter().take_while(|l| l.trim().is_empty()).count();
    lines.drain(..blank);
    for line in &mut lines {
        if let Some((end, _)) = line.char_indices().nth(MAX_CHARS) {
            line.truncate(end);
            line.push('…');
        }
    }
    let left_out = lines.len().saturating_sub(MAX_LINES);
    lines.drain(..left_out);
    Message { left_out, lines }
}

/// Reads the standard output `stdout` of a Run.
///
/// A line `running <n> test` opens a test file. Result lines count when no Message is open. In the
/// part `failures:` of a file, the heading of a name that failed in that file opens a Message. libtest
/// prints the headings in the order of the result lines, which is the order in which the tests end, and
/// only the closing list in the order of the names. So only the heading of a name whose result line
/// came later than the one of the open name ends a Message, and so does a `failures:` followed by exactly
/// the failing names of the file and `test result: FAILED`. When a result line was lost (the text of a
/// child process before it, or a line that libtest did not capture), no such exact list exists: then the
/// first `failures:` with a list that holds the name of the open Message and `test result: FAILED` after it
/// ends the Message, unless an exact list of the failing names follows later in the output of the same
/// test file; the search for that list stops at the heading of the open name after a line `running <n>
/// test(s)`, because the list after it belongs to a later test file. Everything else, nested test output included, is part of the Message.
pub(crate) fn parse(stdout: &str) -> Parsed {
    let lines: Vec<&str> = stdout.lines().collect();
    let mut parsed = Parsed::default();
    let mut part = Part::Results;
    // The names that failed in the file that is read.
    let mut failed: Vec<String> = Vec::new();
    let mut open: Option<(String, Vec<String>)> = None;
    for (i, line) in lines.iter().enumerate() {
        if let Some((name, text)) = &mut open {
            let at = failed.iter().position(|f| f == name.as_str());
            let later = heading(line).is_some_and(|h| {
                at.is_some_and(|at| failed.iter().skip(at + 1).any(|f| f == h))
            });
            // The check of the rest of the output runs only at a `failures:` that a list with the open
            // name follows, so an ordinary line costs nothing.
            let closes = *line == "failures:" && {
                let rest = &lines[i + 1..];
                closing_list(rest, &failed)
                    || (list_with(rest, name) && !exact_list_follows(rest, &failed, name))
            };
            if !later && !closes {
                text.push((*line).to_string());
                continue;
            }
            let (name, text) = open.take().expect("a Message is open");
            parsed.messages.push((name, trimmed(text)));
            if closes {
                continue;
            }
        }
        if part == Part::Failures {
            if let Some(name) = heading(line).filter(|h| failed.iter().any(|f| f == h)) {
                open = Some((name.to_string(), Vec::new()));
                continue;
            }
        } else if *line == "failures:" {
            part = Part::Failures;
            continue;
        }
        if running_line(line) {
            part = Part::Results;
            failed.clear();
        } else if let Some((name, result)) = crate::suites::result_line(line) {
            if result.starts_with("FAILED") && !failed.iter().any(|f| f == name) {
                failed.push(name.to_string());
            }
            parsed.results.push((name.to_string(), result.to_string()));
        }
    }
    if let Some((name, text)) = open {
        parsed.messages.push((name, trimmed(text)));
    }
    parsed.messages.retain(|(_, message)| !message.lines.is_empty());
    parsed
}
