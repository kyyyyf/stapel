//! STP-71: the links of a requirement to the code. Pure readers of the `Req` column of a criteria
//! table, the None lines of a ticket and the marks of a test file; no file or git access.

use crate::brief;
use crate::ticket::{self, Lookup};

/// The Req cell of a criterion row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReqCell {
    /// One or more ids, in the order of the cell.
    Ids(Vec<String>),
    /// The cell `none`.
    None,
    /// An empty or blank cell, or a row with no such cell.
    Empty,
    /// Any other text, trimmed.
    Bad(String),
}

/// A criterion row of a criteria table with a `Req` column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CriterionRow {
    /// The number of `AC-<n>`.
    pub n: u64,
    /// The line of the row, counted from 1.
    pub line: usize,
    pub req: ReqCell,
    /// The backticked names of the `Test` cell.
    pub tests: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Criteria {
    /// The header lines of criteria tables with criterion rows and no `Req` column.
    pub no_req_headers: Vec<usize>,
    /// The rows of the criteria tables that have a `Req` column.
    pub rows: Vec<CriterionRow>,
}

/// A true id is `<ID>-<n>`: an upper-case letter, upper-case letters or digits, a dash, a whole
/// number from 1 with no leading zero.
fn is_id(id: &str) -> bool {
    let Some((prefix, n)) = id.split_once('-') else {
        return false;
    };
    let mut chars = prefix.chars();
    chars.next().is_some_and(|c| c.is_ascii_uppercase())
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && !n.is_empty()
        && !n.starts_with('0')
        && n.chars().all(|c| c.is_ascii_digit())
}

/// The ids of `text`, items joined by `, `, each an id inside at most one pair of backticks.
fn items(text: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    for item in text.split(", ") {
        let inner = item
            .strip_prefix('`')
            .and_then(|s| s.strip_suffix('`'))
            .unwrap_or(item);
        if !is_id(inner) {
            return None;
        }
        out.push(inner.to_string());
    }
    Some(out)
}

fn req_cell(cell: &str) -> ReqCell {
    let cell = cell.trim();
    if cell.is_empty() {
        ReqCell::Empty
    } else if cell == "none" {
        ReqCell::None
    } else {
        match items(cell) {
            Some(ids) => ReqCell::Ids(ids),
            None => ReqCell::Bad(cell.to_string()),
        }
    }
}

fn test_names(cell: &str) -> Vec<String> {
    cell.split('`')
        .enumerate()
        .filter(|(k, part)| k % 2 == 1 && !part.trim().is_empty())
        .map(|(_, part)| part.trim().to_string())
        .collect()
}

/// The cells of a table line, trimmed; a `|` inside a backticked span does not split a cell.
fn split_cells(line: &str) -> Vec<&str> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let line = line.strip_suffix('|').unwrap_or(line);
    let mut out = Vec::new();
    let mut start = 0;
    let mut in_code = false;
    for (at, ch) in line.char_indices() {
        match ch {
            '`' => in_code = !in_code,
            '|' if !in_code => {
                out.push(line[start..at].trim());
                start = at + 1;
            }
            _ => {}
        }
    }
    out.push(line[start..].trim());
    out
}

/// Whether the line starts a table line: at most three blanks, then `|`.
fn is_table_line(line: &str) -> bool {
    let rest = line.trim_start_matches(' ');
    line.len() - rest.len() <= 3 && rest.starts_with('|')
}

fn is_separator(line: &str) -> bool {
    is_table_line(line)
        && split_cells(line)
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':'))
}

/// The criteria tables of a ticket text: a table whose header row has a cell `Criterion` and a
/// separator line under it. A line inside a fenced code block or an HTML comment, and a line of the
/// section `Proof`, is not read.
pub fn criteria(text: &str) -> Criteria {
    let lines: Vec<&str> = text.lines().collect();
    let mut readable = Vec::with_capacity(lines.len());
    let mut in_proof = false;
    for scanned in ticket::scan(text) {
        if let Some((2, title)) = &scanned.heading {
            in_proof = title.trim().eq_ignore_ascii_case("Proof");
        }
        readable.push(!in_proof && !scanned.in_block && scanned.heading.is_none());
    }
    let readable = |k: usize| readable.get(k).copied().unwrap_or(false);
    let mut out = Criteria::default();
    let mut i = 0;
    while i < lines.len() {
        let header = split_cells(lines[i]);
        let is_header = readable(i)
            && is_table_line(lines[i])
            && header.contains(&"Criterion")
            && lines.get(i + 1).is_some_and(|l| is_separator(l));
        if !is_header {
            i += 1;
            continue;
        }
        let req_at = header.iter().position(|c| *c == "Req");
        let test_at = header.iter().position(|c| *c == "Test");
        let mut rows = Vec::new();
        let mut j = i + 2;
        while j < lines.len() && readable(j) && is_table_line(lines[j]) {
            if let Some(n) = brief::row_number(lines[j].trim_start()) {
                let cells = split_cells(lines[j]);
                let req = req_at
                    .map(|k| cells.get(k).map_or(ReqCell::Empty, |c| req_cell(c)))
                    .unwrap_or(ReqCell::Empty);
                let tests = test_at
                    .and_then(|k| cells.get(k))
                    .map(|c| test_names(c))
                    .unwrap_or_default();
                rows.push(CriterionRow {
                    n,
                    line: j + 1,
                    req,
                    tests,
                });
            }
            j += 1;
        }
        match req_at {
            Some(_) => out.rows.extend(rows),
            None if !rows.is_empty() => out.no_req_headers.push(i + 1),
            None => {}
        }
        i = j;
    }
    out
}

fn is_date(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b.iter()
            .enumerate()
            .all(|(k, c)| if k == 4 || k == 7 { *c == b'-' } else { c.is_ascii_digit() })
        && matches!(text[5..7].parse::<u32>(), Ok(1..=12))
        && matches!(text[8..10].parse::<u32>(), Ok(1..=31))
}

/// The criterion numbers of the None lines of the Description section: a line that starts with
/// `- <YYYY-MM-DD>: ` and holds `AC-<n> covers no requirement: ` and then a character that is not blank.
pub fn none_lines(text: &str) -> Vec<u64> {
    let sections = ticket::parse(text);
    let Lookup::Found(body) = ticket::find(&sections, "Description") else {
        return Vec::new();
    };
    const TAIL: &str = " covers no requirement: ";
    let mut out = Vec::new();
    // Bullets outside code fences, each with its indented continuation lines joined by one space.
    let mut bullets: Vec<String> = Vec::new();
    let mut fence: Option<char> = None;
    let mut open = false;
    for line in body.lines() {
        let t = line.trim_start();
        let mark = if t.starts_with("```") {
            Some('`')
        } else if t.starts_with("~~~") {
            Some('~')
        } else {
            None
        };
        if let Some(f) = fence {
            if mark == Some(f) {
                fence = None;
            }
            open = false;
            continue;
        }
        if mark.is_some() {
            fence = mark;
            open = false;
            continue;
        }
        if line.starts_with("- ") {
            bullets.push(line.to_string());
            open = true;
        } else if open && line.starts_with(|c: char| c == ' ' || c == '\t') && !t.is_empty() {
            if let Some(last) = bullets.last_mut() {
                last.push(' ');
                last.push_str(t.trim_end());
            }
        } else {
            open = false;
        }
    }
    for line in &bullets {
        let Some(rest) = line.strip_prefix("- ") else {
            continue;
        };
        let Some((date, rest)) = rest.split_once(": ") else {
            continue;
        };
        if !is_date(date) {
            continue;
        }
        for (at, _) in rest.match_indices("AC-") {
            let before_ok = at == 0
                || !rest.as_bytes()[at - 1].is_ascii_alphanumeric() && rest.as_bytes()[at - 1] != b'_';
            let digits = rest[at + 3..].bytes().take_while(u8::is_ascii_digit).count();
            if !before_ok || digits == 0 {
                continue;
            }
            let after = &rest[at + 3 + digits..];
            if let Some(reason) = after.strip_prefix(TAIL) {
                if !reason.trim().is_empty() {
                    if let Ok(n) = rest[at + 3..at + 3 + digits].parse() {
                        out.push(n);
                    }
                }
            }
        }
    }
    out
}

/// The data of a runner: where its tests are and how a test definition reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerData {
    pub files: Vec<String>,
    pub comment: String,
    pub between: Vec<String>,
    pub attributes: Vec<String>,
    pub definitions: Vec<String>,
}

fn glob_fault(glob: &str) -> Option<&'static str> {
    if glob.is_empty() {
        return Some("path is empty");
    }
    if glob.starts_with('/') || glob.starts_with("./") || glob.ends_with('/') {
        return Some("path starts with / or ./ or ends with /");
    }
    if glob.contains(['[', ']', '{', '}']) {
        return Some("path holds [, ], { or }");
    }
    for segment in glob.split('/') {
        if segment.is_empty() || segment == ".." {
            return Some("path holds an empty or .. segment");
        }
        if segment.contains("**") && segment != "**" {
            return Some("path holds ** that is not a whole segment");
        }
    }
    None
}

fn strings(table: &toml::Table, key: &str) -> Result<Vec<String>, String> {
    let value = table.get(key).ok_or_else(|| format!("missing key {key}"))?;
    let array = value
        .as_array()
        .ok_or_else(|| format!("{key} is not a list of strings"))?;
    array
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_string)
                .ok_or_else(|| format!("{key} is not a list of strings"))
        })
        .collect()
}

/// Reads the text of a runner data file; the error is the reason.
pub fn parse(text: &str) -> Result<RunnerData, String> {
    let table: toml::Table = text.parse().map_err(|e: toml::de::Error| e.message().to_string())?;
    for key in table.keys() {
        if !matches!(
            key.as_str(),
            "files" | "comment" | "between" | "attributes" | "definitions"
        ) {
            return Err(format!("unknown key {key}"));
        }
    }
    let files = strings(&table, "files")?;
    for glob in &files {
        if let Some(fault) = glob_fault(glob) {
            return Err(format!("bad glob {glob}: {fault}"));
        }
    }
    let comment = table
        .get("comment")
        .ok_or_else(|| "missing key comment".to_string())?
        .as_str()
        .filter(|c| !c.is_empty())
        .ok_or_else(|| "comment is not a text".to_string())?
        .to_string();
    Ok(RunnerData {
        files,
        comment,
        between: strings(&table, "between")?,
        attributes: strings(&table, "attributes")?,
        definitions: strings(&table, "definitions")?,
    })
}

/// A mark of a test file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    /// The line of the mark, counted from 1.
    pub line: usize,
    /// The ids of a good mark; `Err` when the mark is not good.
    pub ids: Result<Vec<String>, ()>,
    /// The name of the test the mark stands above; none for a mark that is not good or stands above no test.
    pub test: Option<String>,
}

/// The marks of a test file: the lines that read as `<comment> req:` in any case.
pub fn marks(text: &str, data: &RunnerData) -> Vec<Mark> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (k, raw) in lines.iter().enumerate() {
        let line = raw.trim_start_matches([' ', '\t']);
        let Some(rest) = line.strip_prefix(data.comment.as_str()) else {
            continue;
        };
        let rest = rest.trim_start_matches([' ', '\t']);
        let Some(head) = rest.get(..3).filter(|h| h.eq_ignore_ascii_case("req")) else {
            continue;
        };
        let after = rest[head.len()..].trim_start_matches([' ', '\t']);
        if !after.starts_with(':') {
            continue;
        }
        let good_prefix = format!("{} Req: ", data.comment);
        let ids = line
            .strip_prefix(good_prefix.as_str())
            .and_then(|r| items(r.trim()))
            .ok_or(());
        let test = if ids.is_ok() {
            marked_test(&lines[k + 1..], data)
        } else {
            None
        };
        out.push(Mark {
            line: k + 1,
            ids,
            test,
        });
    }
    out
}

fn marked_test(after: &[&str], data: &RunnerData) -> Option<String> {
    let mut attribute = false;
    let mut k = 0;
    while k < after.len() {
        let line = after[k].trim();
        k += 1;
        if let Some(prefix) = data.between.iter().find(|p| line.starts_with(p.as_str())) {
            let text = if prefix.ends_with(['(', '[', '{']) {
                let (text, used) = attribute_text(&after[k - 1..], &data.comment)?;
                k += used - 1;
                text
            } else {
                line.to_string()
            };
            let whole = text.chars().count();
            attribute |= data.attributes.iter().any(|a| entry_ends(a, &text).contains(&whole));
            continue;
        }
        if !attribute {
            return None;
        }
        let chars: Vec<char> = line.chars().collect();
        for entry in &data.definitions {
            for end in entry_ends(entry, line) {
                let name: String = chars[end..]
                    .iter()
                    .take_while(|c| c.is_alphanumeric() || **c == '_')
                    .collect();
                if !name.is_empty() {
                    return Some(name);
                }
            }
        }
        return None;
    }
    None
}

/// The text of the attribute that starts at the first of `lines` and the number of lines it takes: the
/// lines up to the one where its brackets are balanced, each without its line comment and blanks at its
/// end, joined by one space. A string may go over a line end. None when the brackets are not balanced
/// before the end of the lines.
fn attribute_text(lines: &[&str], comment: &str) -> Option<(String, usize)> {
    let comment: Vec<char> = comment.chars().collect();
    let mut text = String::new();
    let mut depth = 0i64;
    let mut in_string = false;
    for (n, raw) in lines.iter().enumerate() {
        let chars: Vec<char> = raw.trim().chars().collect();
        let end = scan(&chars, &comment, &mut depth, &mut in_string, false).0;
        if !text.is_empty() {
            text.push(' ');
        }
        text.extend(&chars[..end]);
        text.truncate(text.trim_end().len());
        if depth <= 0 && !in_string {
            return Some((text, n + 1));
        }
    }
    None
}

/// The one counting rule of the term Balanced. Scans `chars` with the open `depth` (opening brackets
/// minus closing ones, of any kind) and `in_string`: brackets in a double-quoted string do not count and a
/// `\` in a string escapes the next character. The scan stops at the `comment` marker outside a string
/// (an empty marker is none), or, when `stop`, after the first `)` that leaves the text Balanced. The
/// result is the end of the scanned part, and whether it stopped at a `)`.
fn scan(chars: &[char], comment: &[char], depth: &mut i64, in_string: &mut bool, stop: bool) -> (usize, bool) {
    let mut k = 0;
    while k < chars.len() {
        let c = chars[k];
        if *in_string {
            if c == '\\' {
                k += 1;
            } else if c == '"' {
                *in_string = false;
            }
        } else if !comment.is_empty() && chars[k..].starts_with(comment) {
            return (k, false);
        } else {
            match c {
                '"' => *in_string = true,
                '(' | '[' | '{' => *depth += 1,
                ')' | ']' | '}' => {
                    *depth -= 1;
                    if stop && c == ')' && *depth <= 0 {
                        return (k + 1, true);
                    }
                }
                _ => {}
            }
        }
        k += 1;
    }
    (chars.len(), false)
}

/// The end of the balanced bracket pair that starts at `at`, after its closing bracket; brackets in a
/// string (with `\` escapes) do not count.
fn paren_end(text: &[char], at: usize) -> Option<usize> {
    let (end, closed) = scan(&text[at..], &[], &mut 0, &mut false, true);
    closed.then_some(at + end)
}

/// The ends (in characters, ascending) of the matches of the Entry `entry` that start at the start of
/// `text`. In an Entry `*` is a run of characters that holds no blank, quote or bracket, also an empty
/// run, and `(...)` is a balanced bracket pair; any other character stands for itself.
fn entry_ends(entry: &str, text: &str) -> Vec<usize> {
    let text: Vec<char> = text.chars().collect();
    let mut at = vec![false; text.len() + 1];
    at[0] = true;
    let mut rest = entry;
    while !rest.is_empty() {
        let mut next = vec![false; text.len() + 1];
        if let Some(r) = rest.strip_prefix("(...)") {
            rest = r;
            for i in (0..text.len()).filter(|&i| at[i] && text[i] == '(') {
                if let Some(end) = paren_end(&text, i) {
                    next[end] = true;
                }
            }
        } else if let Some(r) = rest.strip_prefix('*') {
            rest = r;
            let mut open = false;
            for j in 0..=text.len() {
                open |= at[j];
                next[j] = open;
                if j < text.len() && (text[j].is_whitespace() || "\"'()[]{}".contains(text[j])) {
                    open = false;
                }
            }
        } else {
            let c = rest.chars().next().unwrap_or_default();
            rest = &rest[c.len_utf8()..];
            for i in (0..text.len()).filter(|&i| at[i] && text[i] == c) {
                next[i + 1] = true;
            }
        }
        at = next;
    }
    (0..=text.len()).filter(|&i| at[i]).collect()
}
