//! STP-78: reads the standard output of one cargo Run of `stapel suite` into result lines and Messages.
//! A Message is the captured output that libtest prints for a failing test under `---- <name> stdout ----`.

/// What a Run printed: its result lines and its Messages, both in the order of the output.
#[derive(Default)]
pub(crate) struct Parsed {
    /// The libtest name and the result word of each result line outside a Message.
    pub results: Vec<(String, String)>,
    /// The name of a failing test and its Message, one entry for each heading.
    pub messages: Vec<(String, Vec<String>)>,
}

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
    let listed: Vec<&str> = rest
        .iter()
        .take_while(|l| l.starts_with("    "))
        .map(|l| l.trim_start())
        .collect();
    if listed.len() != failed.len() || !failed.iter().all(|f| listed.contains(&f.as_str())) {
        return false;
    }
    rest[listed.len()..]
        .iter()
        .find(|l| !l.is_empty())
        .is_some_and(|l| l.starts_with("test result: FAILED"))
}

/// Takes the blank lines off both ends of a Message.
fn trimmed(mut lines: Vec<String>) -> Vec<String> {
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    let blank = lines.iter().take_while(|l| l.trim().is_empty()).count();
    lines.drain(..blank);
    lines
}

/// Reads the standard output `stdout` of a Run.
///
/// A line `running <n> test` opens a test file. Result lines count when no Message is open. In the
/// part `failures:` of a file, the heading of a name that failed in that file opens a Message. libtest
/// prints the headings and the closing list in the order of the names, so only the heading of a later
/// failing name ends a Message, and so does a `failures:` followed by exactly the failing names of the
/// file and `test result: FAILED`. Everything else, nested test output included, is part of the Message.
pub(crate) fn parse(stdout: &str) -> Parsed {
    let lines: Vec<&str> = stdout.lines().collect();
    let mut parsed = Parsed::default();
    let mut part = Part::Results;
    // The names that failed in the file that is read.
    let mut failed: Vec<String> = Vec::new();
    let mut open: Option<(String, Vec<String>)> = None;
    for (i, line) in lines.iter().enumerate() {
        if let Some((name, text)) = &mut open {
            let later = heading(line).is_some_and(|h| failed.iter().any(|f| f == h) && h > name.as_str());
            let closes = *line == "failures:" && closing_list(&lines[i + 1..], &failed);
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
        if line.starts_with("running ") && (line.ends_with(" tests") || line.ends_with(" test")) {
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
    parsed.messages.retain(|(_, text)| !text.is_empty());
    parsed
}
