//! The brief of one Plan step (STP-21): the parts a builder reads, assembled from `ticket.md`.

use crate::markdown::{Scanned, is_row, is_table_separator, row_run_end, scan, table_cells, tables};
use crate::next::step_label;
use crate::ticket::{Lookup, find, parse};

/// The lines of `text` by the Markdown rule, as `str::lines` counts them (no empty last line after
/// the last line break).
fn scanned(text: &str) -> Vec<Scanned> {
    let mut lines = scan(text);
    if lines.last().is_some_and(|l| l.line.is_empty()) {
        lines.pop();
    }
    lines
}

/// The cells of a row by the Table rule, trimmed; empty when the line is no row.
fn row_cells(line: &str) -> Vec<&str> {
    table_cells(line)
        .map(|cells| cells.into_iter().map(str::trim).collect())
        .unwrap_or_default()
}

/// Whether the line has at most three blanks before its first other character.
pub fn within_three_blanks(line: &str) -> bool {
    line.len() - line.trim_start_matches(' ').len() <= 3
}

/// The `n` of a criterion row `| AC-<n> |` after at most three blanks.
fn criterion_row(line: &str) -> Option<u64> {
    if !within_three_blanks(line) {
        return None;
    }
    row_number(line.trim_start_matches(' '))
}

/// The brief of step `step` (`2`, `2c`) of ticket `key`, from the text of its `ticket.md`.
/// `plan_title` is the title of the configured `plan` section; `base` is the base of `state.json`.
///
/// The size limit (AC-15): a brief of more than 1600 estimated tokens is an error that lists the
/// size of each part. The parts, in print order, split the bytes of the brief without a rest:
/// `header` is the `# Brief:` line and the header lines (each with its newline); every other part
/// is its blank separator line, its `## <Title>` line and its body with the final newline, and is
/// named by its title in lower case. Parts left out are not listed.
pub fn assemble(
    text: &str,
    key: &str,
    step: &str,
    base: Option<&str>,
    plan_title: &str,
    findings: &str,
    extensions: &[&str],
) -> Result<String, String> {
    let sections = parse(text);
    let plan = match find(&sections, plan_title) {
        Lookup::Found(body) => body,
        _ => return Err(format!("the Plan of {key} has no step {step}")),
    };
    let item = step_item(plan, key, step)?;

    let spec = match find(&sections, "Spec") {
        Lookup::Found(body) => body,
        _ => "",
    };
    let criteria = criteria_part(&item, spec, step)?;
    if named_criteria(&item).is_empty() && !names_a_finding(&item, findings) {
        return Err(format!("step {step} names no criterion and no finding"));
    }

    let findings_part = findings_part(&item, findings, step)?;
    let test_plan = match find(&sections, "Test plan") {
        Lookup::Found(body) => body,
        _ => "",
    };
    let known = known_tests(spec, test_plan);
    let tests = explicit_tests(&item, &known).unwrap_or_else(|| criteria.tests.clone());

    let mut out = format!("# Brief: {key} step {step}\n");
    out.push_str(&format!("ticket: .stapel/tickets/{key}/ticket.md\n"));
    out.push_str(&format!("base: {}\n", base.unwrap_or("none")));
    if let Lookup::Found(description) = find(&sections, "Description") {
        let marked = crate::refactor::marked_labels(plan).contains(&format!("step {step}"));
        if marked && crate::refactor::kind_of(description) == crate::refactor::KindLine::Refactor {
            out.push_str("kind: refactor\n");
        }
    }
    if !tests.is_empty() {
        out.push_str(&format!("tests: {}\n", tests.join(", ")));
    }
    let mut sizes = vec![("header".to_string(), out.len())];
    let mut part = |out: &mut String, title: &str, body: &str| {
        let before = out.len();
        out.push_str(&format!("\n## {title}\n{body}\n"));
        sizes.push((title.to_lowercase(), out.len() - before));
    };
    if let Lookup::Found(description) = find(&sections, "Description") {
        let frame = frame_of(description);
        if !frame.is_empty() {
            part(&mut out, "Frame", &frame);
        }
    }
    part(&mut out, "Step", &item);
    if let Lookup::Found(description) = find(&sections, "Description") {
        if let Some(places) = places_part(description, &item, extensions) {
            part(&mut out, "Places", &places);
        }
    }
    if !criteria.text.is_empty() {
        part(&mut out, "Criteria", &criteria.text);
        let terms = terms_part(spec, &criteria.text);
        if !terms.is_empty() {
            part(&mut out, "Terms", &terms);
        }
    }
    if let Lookup::Found(test_plan) = find(&sections, "Test plan") {
        let lines = scanned(test_plan);
        let parts = [
            ("Cases", cases_part(&lines, step, &tests)),
            ("Inputs", subsection_part(&lines, "Inputs", &tests)),
            (
                "External states",
                subsection_part(&lines, "External states", &tests),
            ),
        ];
        for (title, body) in parts {
            if !body.is_empty() {
                part(&mut out, title, &body);
            }
        }
    }
    if !findings_part.is_empty() {
        part(&mut out, "Findings", &findings_part);
    }
    let tokens = estimated_tokens(out.len());
    if tokens > MAX_TOKENS {
        let list: Vec<String> = sizes
            .iter()
            .map(|(name, bytes)| format!("{name} {}", estimated_tokens(*bytes)))
            .collect();
        return Err(format!(
            "the brief of step {step} has {tokens} tokens, more than {MAX_TOKENS}: {}",
            list.join(", ")
        ));
    }
    Ok(out)
}

/// The backticked names of `text`, trimmed.
fn backticked(text: &str) -> impl Iterator<Item = &str> {
    text.split('`')
        .enumerate()
        .filter_map(|(k, part)| (k % 2 == 1).then_some(part.trim()))
}

/// The test names a criterion row (its last cell) or a row of the cases table names.
fn known_tests(spec: &str, test_plan: &str) -> Vec<String> {
    let mut known: Vec<String> = Vec::new();
    for line in scanned(spec).iter().filter(|l| is_row(l)) {
        if let Some(last) = row_cells(&line.line).last() {
            known.extend(backticked(last).map(str::to_string));
        }
    }
    let lines = scanned(test_plan);
    let table = table_part(&lines, 0, true, |_| true);
    known.extend(backticked(&table).map(str::to_string));
    known
}

/// The backticked `<module>::<name>` names of the step item that a criterion row or the cases
/// table names (`known`), in step order, each once; `None` when it holds none (the step tests are
/// then those of the named criteria).
fn explicit_tests(item: &str, known: &[String]) -> Option<Vec<String>> {
    let mut tests: Vec<String> = Vec::new();
    for name in backticked(item) {
        if name.contains("::")
            && !name.contains(char::is_whitespace)
            && known.iter().any(|k| k == name)
            && !tests.iter().any(|t| t == name)
        {
            tests.push(name.to_string());
        }
    }
    (!tests.is_empty()).then_some(tests)
}

/// The most estimated tokens a brief may have.
const MAX_TOKENS: usize = 1600;

/// The estimated tokens of a text of `bytes` bytes: bytes divided by 4, rounded up.
fn estimated_tokens(bytes: usize) -> usize {
    bytes.div_ceil(4)
}

/// The well-formed records (a JSON line with a string `id`) of `findings`, in file order.
fn records(findings: &str) -> Vec<(String, serde_json::Value)> {
    findings
        .lines()
        .filter_map(|l| {
            let value: serde_json::Value = serde_json::from_str(l).ok()?;
            let id = value.get("id")?.as_str()?.to_string();
            Some((id, value))
        })
        .collect()
}

/// The ids the step item names, in step order: words `<prefix>-<digits>` (not `AC`) of a recorded
/// prefix, and the ids of a range `<prefix>-<n> to <prefix>-<m>`; a range with n > m is one `Err`
/// that holds its text `<id> to <id>`. Each id is taken lazily, so a huge range costs nothing until
/// it is walked.
fn named_findings<'a>(
    item: &'a str,
    prefixes: &'a [String],
) -> impl Iterator<Item = Result<String, String>> + 'a {
    let words: Vec<&str> = item
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .filter(|w| !w.is_empty())
        .collect();
    fn recorded<'w>(w: &'w str, prefixes: &[String]) -> Option<(&'w str, &'w str)> {
        finding_split(w).filter(|(p, _)| *p != "AC" && prefixes.iter().any(|q| q == p))
    }
    let mut ids: Vec<Box<dyn Iterator<Item = Result<String, String>> + 'a>> = Vec::new();
    let mut k = 0;
    while k < words.len() {
        let Some((prefix, digits)) = recorded(words[k], prefixes) else {
            k += 1;
            continue;
        };
        let upper = if words.get(k + 1) == Some(&"to") {
            words
                .get(k + 2)
                .and_then(|w| recorded(w, prefixes))
                .filter(|(q, _)| *q == prefix)
        } else {
            None
        };
        match (digits.parse::<u64>(), upper.map(|(_, m)| m.parse::<u64>())) {
            (Ok(n), Some(Ok(m))) if n > m => {
                let text = format!("{} to {}", words[k], words[k + 2]);
                ids.push(Box::new(std::iter::once(Err(text))));
                k += 3;
            }
            (Ok(n), Some(Ok(m))) => {
                ids.push(Box::new((n..=m).map(move |i| Ok(format!("{prefix}-{i}")))));
                k += 3;
            }
            _ => {
                ids.push(Box::new(std::iter::once(Ok(words[k].to_string()))));
                k += 1;
            }
        }
    }
    ids.into_iter().flatten()
}

/// The Findings part: one line per named finding in step order, each once, from the last
/// well-formed record of the id; an error for the first named finding without a record.
fn findings_part(item: &str, findings: &str, step: &str) -> Result<String, String> {
    let records = records(findings);
    let maps: Vec<serde_json::Map<String, serde_json::Value>> = records
        .iter()
        .filter_map(|(_, v)| v.as_object().cloned())
        .collect();
    let prefixes: Vec<String> = records
        .iter()
        .filter_map(|(id, _)| finding_split(id).map(|(p, _)| p.to_string()))
        .collect();
    let mut seen: Vec<String> = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    for id in named_findings(item, &prefixes) {
        let id = id.map_err(|range| format!("step {step} names {range}, which is not a range"))?;
        if seen.contains(&id) {
            continue;
        }
        if !records.iter().any(|(r, _)| *r == id) {
            return Err(format!(
                "step {step} names {id}, which findings.jsonl does not have"
            ));
        }
        let state = crate::triage::state_of(&maps, &id);
        // Every run of whitespace is one space; a missing or non-string field is `none`.
        let flat = |text: Option<&str>| match text {
            Some(text) => text.split_whitespace().collect::<Vec<_>>().join(" "),
            None => "none".to_string(),
        };
        let claim = state
            .finding
            .as_ref()
            .and_then(|m| m.get("claim"))
            .and_then(|v| v.as_str());
        let mut line = format!(
            "- {id} ({}): {} Fate: {}",
            flat(state.severity.as_deref()),
            flat(claim),
            flat(state.fate.as_deref())
        );
        if let Some(v) = state
            .verdict
            .as_deref()
            .filter(|v| ["false", "maybe-false"].contains(v))
        {
            line.push_str(&format!(" Verdict: {v}"));
        }
        lines.push(line);
        seen.push(id);
    }
    Ok(lines.join("\n"))
}

/// The cells of a table row, trimmed.
pub fn cells(line: &str) -> Vec<&str> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let line = line.strip_suffix('|').unwrap_or(line);
    line.split('|').map(str::trim).collect()
}

/// Whether the cell holds a backticked name equal to one of `tests`.
fn names_a_test(cell: &str, tests: &[String]) -> bool {
    cell.split('`')
        .enumerate()
        .any(|(k, part)| k % 2 == 1 && tests.iter().any(|t| t == part.trim()))
}

/// Whether `text` has `step <step>` as whole words.
fn has_step_label(text: &str, step: &str) -> bool {
    let label = format!("step {step}");
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let bytes = text.as_bytes();
    text.match_indices(&label).any(|(at, _)| {
        (at == 0 || !word(bytes[at - 1])) && bytes.get(at + label.len()).is_none_or(|b| !word(*b))
    })
}

/// The table that starts at the first `|` line from `from` (before a heading when
/// `stop_at_heading`): its header row, its
/// separator and the rows that `take` accepts; empty when there is no table or no row is taken.
fn table_part(
    lines: &[Scanned],
    from: usize,
    stop_at_heading: bool,
    take: impl Fn(&str) -> bool,
) -> String {
    let Some(first) = (from..lines.len())
        .take_while(|&i| !(stop_at_heading && lines[i].heading.is_some()))
        .find(|&i| is_row(&lines[i]))
    else {
        return String::new();
    };
    let end = row_run_end(lines, first);
    if end - first < 2 || !is_table_separator(&lines[first + 1].line) {
        return String::new();
    }
    let rows: Vec<&str> = lines[first + 2..end]
        .iter()
        .map(|l| l.line.as_str())
        .filter(|l| take(l))
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let mut out = vec![lines[first].line.as_str(), lines[first + 1].line.as_str()];
    out.extend(rows);
    out.join("\n")
}

/// The Cases part: the first table of the Test plan before its first `###` heading, the rows that name a step test or whose first
/// cell has `step <step>` as whole words.
fn cases_part(lines: &[Scanned], step: &str, tests: &[String]) -> String {
    table_part(lines, 0, true, |row| {
        let cells = row_cells(row);
        cells.iter().any(|c| names_a_test(c, tests))
            || cells.first().is_some_and(|c| has_step_label(c, step))
    })
}

/// The part of the table under the heading `### <title>`: the rows whose last cell names a step test.
fn subsection_part(lines: &[Scanned], title: &str, tests: &[String]) -> String {
    let Some(heading) = lines.iter().position(|l| {
        l.heading
            .as_ref()
            .is_some_and(|(level, t)| *level == 3 && t.eq_ignore_ascii_case(title))
    }) else {
        return String::new();
    };
    table_part(lines, heading + 1, true, |row| {
        row_cells(row)
            .last()
            .is_some_and(|c| names_a_test(c, tests))
    })
}

/// The finding prefix of an id: the part before its last `-<digits>`.
fn finding_split(word: &str) -> Option<(&str, &str)> {
    let (prefix, digits) = word.rsplit_once('-')?;
    (!prefix.is_empty() && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .then_some((prefix, digits))
}

/// Whether the step item has a word `<prefix>-<digits>` (not `AC`) whose prefix is the finding
/// prefix of a well-formed record (a JSON line with a string `id`) of `findings`.
fn names_a_finding(item: &str, findings: &str) -> bool {
    let prefixes: Vec<String> = findings
        .lines()
        .filter_map(|l| {
            let value: serde_json::Value = serde_json::from_str(l).ok()?;
            let id = value.get("id")?.as_str()?;
            finding_split(id).map(|(p, _)| p.to_string())
        })
        .collect();
    item.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .filter_map(finding_split)
        .any(|(p, _)| p != "AC" && prefixes.iter().any(|q| q == p))
}

/// One term of the Spec: its lines, and its name and text in the normal form of a match.
struct Term {
    first_line: usize,
    last_line: usize,
    name: String,
    text: String,
}

/// The text with every run of whitespace as one space and ASCII letters in lower case.
fn normal(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

/// Whether `name` occurs in `text` as whole words, the last word also with `s` or `es` added.
fn uses(text: &str, name: &str) -> bool {
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let bytes = text.as_bytes();
    let mut from = 0;
    while let Some(i) = text[from..].find(name) {
        let at = from + i;
        let end = at + name.len();
        if (at == 0 || !word(bytes[at - 1])) && !name.is_empty() {
            let boundary = |e: usize| bytes.get(e).is_none_or(|b| !word(*b));
            if boundary(end)
                || (text[end..].starts_with('s') && boundary(end + 1))
                || (text[end..].starts_with("es") && boundary(end + 2))
            {
                return true;
            }
        }
        from = at + 1;
        while !text.is_char_boundary(from) {
            from += 1;
        }
    }
    false
}

/// The terms of the Spec: each `**<name>**:` of the list between the line `Terms:` and the first
/// table line, with its text up to the next such name.
fn spec_terms(lines: &[&str], rows: &[bool]) -> Vec<Term> {
    let Some(start) = lines.iter().position(|l| l.trim() == "Terms:") else {
        return Vec::new();
    };
    let end = (start + 1..lines.len())
        .find(|&i| rows[i])
        .unwrap_or(lines.len());
    // Each name with its line, the start of its text and the start of its mark.
    let mut marks: Vec<(usize, String, usize, usize)> = Vec::new();
    for (i, line) in lines.iter().enumerate().take(end).skip(start + 1) {
        let mut at = 0;
        while let Some(open) = line[at..].find("**").map(|p| at + p) {
            let Some(close) = line[open + 2..].find("**").map(|p| open + 2 + p) else {
                break;
            };
            let name = &line[open + 2..close];
            if line[close + 2..].starts_with(':') && !name.trim().is_empty() {
                marks.push((i, normal(name), close + 3, open));
                at = close + 3;
            } else {
                at = close + 2;
            }
        }
    }
    let mut terms = Vec::new();
    for (k, (line, name, text_from, _)) in marks.iter().enumerate() {
        let mut text = String::new();
        // The text ends where the next name starts; the term holds that line too when some text
        // of it comes before the name (not only a list marker), so it shares the line (AC-6).
        let (last_line, text_to_line, text_to) = match marks.get(k + 1) {
            Some((l, _, _, open)) => {
                let before = lines[*l][..*open].trim();
                let shared = before.trim_start_matches(['-', '*', '+']).trim();
                (
                    if l == line || !shared.is_empty() {
                        *l
                    } else {
                        l - 1
                    },
                    *l,
                    *open,
                )
            }
            None => (end - 1, end - 1, lines[end - 1].len()),
        };
        for (i, l) in lines.iter().enumerate().take(text_to_line + 1).skip(*line) {
            let from = if i == *line { *text_from } else { 0 };
            let to = if i == text_to_line { text_to } else { l.len() };
            text.push_str(&l[from.min(to)..to]);
            text.push(' ');
        }
        let mut last = last_line;
        while last > *line && lines[last].trim().is_empty() {
            last -= 1;
        }
        terms.push(Term {
            first_line: *line,
            last_line: last,
            name: name.clone(),
            text: normal(&text),
        });
    }
    terms
}

/// The Terms part: the terms the printed criterion rows use, and the terms those terms use,
/// printed as written in the Spec, in Spec order, each line once; empty when no term is used.
fn terms_part(spec: &str, rows: &str) -> String {
    let scanned = scanned(spec);
    let lines: Vec<&str> = scanned.iter().map(|l| l.line.as_str()).collect();
    let row_at: Vec<bool> = scanned.iter().map(is_row).collect();
    let terms = spec_terms(&lines, &row_at);
    let mut used = vec![false; terms.len()];
    let row_lines: Vec<&str> = rows
        .lines()
        .filter(|l| criterion_row(l).is_some())
        .collect();
    let mut texts = vec![normal(&row_lines.join("\n"))];
    // Terms that count as printed whose text and lines are not followed yet.
    let mut pending: Vec<usize> = Vec::new();
    loop {
        if let Some(text) = texts.pop() {
            for i in 0..terms.len() {
                if !used[i] && uses(&text, &terms[i].name) {
                    used[i] = true;
                    pending.push(i);
                }
            }
            continue;
        }
        let Some(i) = pending.pop() else { break };
        texts.push(terms[i].text.clone());
        // Each term on a line that is printed counts as printed, along a chain of lines.
        for (j, other) in terms.iter().enumerate() {
            if !used[j]
                && other.first_line <= terms[i].last_line
                && terms[i].first_line <= other.last_line
            {
                used[j] = true;
                pending.push(j);
            }
        }
    }
    let mut printed = vec![false; lines.len()];
    for (term, _) in terms.iter().zip(&used).filter(|(_, u)| **u) {
        for flag in &mut printed[term.first_line..=term.last_line] {
            *flag = true;
        }
    }
    let kept: Vec<&str> = lines
        .iter()
        .zip(&printed)
        .filter(|(_, p)| **p)
        .map(|(l, _)| *l)
        .collect();
    kept.join("\n")
}

/// The `## Criteria` text of a step and its step tests.
struct Criteria {
    text: String,
    tests: Vec<String>,
}

/// The `n` of a Spec line that starts with `| AC-<n> |`.
pub fn row_number(line: &str) -> Option<u64> {
    let rest = line.strip_prefix("| AC-")?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 || !rest[digits..].starts_with(" |") {
        return None;
    }
    rest[..digits].parse().ok()
}

/// The named criteria of a step item as inclusive ranges in the order of the item. Every run of
/// whitespace counts as one space. A range with n > m is kept as it is.
fn named_criteria(item: &str) -> Vec<(u64, u64)> {
    let text = item.split_whitespace().collect::<Vec<_>>().join(" ");
    let bytes = text.as_bytes();
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'-';
    // `AC-<digits>` as a whole word at `at`: the number and the end of the id.
    let id_at = |at: usize| -> Option<(u64, usize)> {
        if at > 0 && word(bytes[at - 1]) {
            return None;
        }
        let rest = text.get(at..)?.strip_prefix("AC-")?;
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        let end = at + 3 + digits;
        if digits == 0 || bytes.get(end).is_some_and(|b| word(*b)) {
            return None;
        }
        Some((rest[..digits].parse().ok()?, end))
    };
    let mut named = Vec::new();
    let mut at = 0;
    while at < text.len() {
        if let Some((n, end)) = id_at(at) {
            let mut range = (n, n);
            let mut next = end;
            let upper = if text[end..].starts_with(" to ") {
                id_at(end + 4)
            } else {
                None
            };
            if let Some((m, end2)) = upper {
                range = (n, m);
                next = end2;
            }
            named.push(range);
            at = next;
        } else {
            at += 1;
        }
    }
    named
}

/// The Criteria part and the step tests for the criteria the step item names; empty when none.
fn criteria_part(item: &str, spec: &str, step: &str) -> Result<Criteria, String> {
    let named = named_criteria(item);
    if named.is_empty() {
        return Ok(Criteria {
            text: String::new(),
            tests: Vec::new(),
        });
    }
    let lines = scanned(spec);
    let rows: Vec<(u64, usize)> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| is_row(l))
        .filter_map(|(i, l)| criterion_row(&l.line).map(|n| (n, i)))
        .collect();
    for &(n, m) in &named {
        if n > m {
            return Err(format!(
                "step {step} names AC-{n} to AC-{m}, which is not a range"
            ));
        }
        let mut i = n;
        while i <= m {
            if !rows.iter().any(|(r, _)| *r == i) {
                return Err(format!(
                    "step {step} names AC-{i}, which the Spec does not have"
                ));
            }
            i += 1;
        }
    }
    let mut out: Vec<&str> = Vec::new();
    // The table that holds the criterion rows: its header and separator, when the first row
    // stands under them.
    if let Some(&(_, first)) = rows.first() {
        if let Some(table) = tables(&lines)
            .into_iter()
            .find(|t| t.start + 2 <= first && first < t.end)
        {
            out.push(&lines[table.start].line);
            out.push(&lines[table.start + 1].line);
        }
    }
    let mut seen: Vec<u64> = Vec::new();
    let mut tests: Vec<String> = Vec::new();
    for (n, at) in &rows {
        if seen.contains(n) || !named.iter().any(|&(a, b)| a <= *n && *n <= b) {
            continue;
        }
        seen.push(*n);
        let line = lines[*at].line.as_str();
        out.push(line);
        let cell = table_cells(line).and_then(|cells| cells.last().copied());
        for (k, part) in cell.unwrap_or("").split('`').enumerate() {
            let name = part.trim();
            if k % 2 == 1 && name.contains("::") && !tests.iter().any(|t| t == name) {
                tests.push(name.to_string());
            }
        }
    }
    Ok(Criteria {
        text: out.join("\n"),
        tests,
    })
}

/// The step line of the label `step <step>` and the lines after it up to the next step line, a
/// blank line or the end of the Plan.
fn step_item(plan: &str, key: &str, step: &str) -> Result<String, String> {
    let label = format!("step {step}");
    let lines: Vec<&str> = plan.lines().collect();
    let starts: Vec<usize> = (0..lines.len())
        .filter(|&i| step_label(lines[i]).as_deref() == Some(label.as_str()))
        .collect();
    let start = match starts.as_slice() {
        [one] => *one,
        [] => return Err(format!("the Plan of {key} has no step {step}")),
        _ => return Err(format!("the Plan of {key} names step {step} twice")),
    };
    let item: Vec<&str> = std::iter::once(lines[start])
        .chain(
            lines[start + 1..]
                .iter()
                .copied()
                .take_while(|l| !l.trim().is_empty() && step_label(l).is_none()),
        )
        .collect();
    Ok(item.join("\n"))
}

/// The lines of the `### Frame` subsection of a Description up to the next heading, without each
/// paragraph that starts with `**Prior art.**` or `**Size.**`, trimmed; empty when there is none.
pub fn frame_of(description: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut skipping = false;
    let mut paragraph_start = true;
    let owned = frame_lines(description);
    let frame: Vec<&str> = owned.iter().map(String::as_str).collect();
    let blocks = block_ranges(&frame);
    let mut hidden = vec![false; frame.len()];
    for (begin, end) in blocks {
        for h in &mut hidden[begin..=end] {
            *h = true;
        }
    }
    for (line, hide) in frame.into_iter().zip(hidden) {
        if hide {
            continue;
        }
        if line.trim().is_empty() {
            paragraph_start = true;
            if skipping {
                skipping = false;
                continue;
            }
        } else {
            if paragraph_start
                && (line.starts_with("**Prior art.**") || line.starts_with("**Size.**"))
            {
                skipping = true;
            }
            paragraph_start = false;
        }
        if !skipping {
            kept.push(line);
        }
    }
    kept.join("\n").trim().to_string()
}

/// The lines of the `### Frame` subsection of a Description up to the next heading.
fn frame_lines(description: &str) -> Vec<String> {
    let lines = scanned(description);
    let Some(start) = lines.iter().position(|l| {
        l.heading
            .as_ref()
            .is_some_and(|(_, title)| title.eq_ignore_ascii_case("frame"))
    }) else {
        return Vec::new();
    };
    lines[start + 1..]
        .iter()
        .take_while(|l| l.heading.is_none())
        .map(|l| l.line.clone())
        .collect()
}

/// The places the brief names (STP-62): the place lines of the one block of the Frame that the step
/// names, with the command line; `None` when the brief has no part. `extensions` are the extensions
/// that a language adapter owns.
fn places_part(description: &str, item: &str, extensions: &[&str]) -> Option<String> {
    let owned = frame_lines(description);
    let frame: Vec<&str> = owned.iter().map(String::as_str).collect();
    let blocks = block_ranges(&frame);
    let [(begin, end)] = blocks[..] else {
        return None;
    };
    let inner = &frame[begin + 1..end];
    let places: Vec<(&str, &str)> = inner
        .iter()
        .filter_map(|l| {
            l.strip_prefix("- place: ")
                .map(|p| (*l, p))
                .or_else(|| l.strip_prefix("- new: ").map(|p| (*l, p)))
        })
        .collect();
    if places.is_empty() {
        return None;
    }
    let words: Vec<&str> = backticked(item).filter(|w| !w.is_empty()).collect();
    let file_name = |p: &str| p.rsplit('/').next().unwrap_or(p).to_string();
    let named: Vec<(&str, &str)> = places
        .iter()
        .copied()
        .filter(|(_, p)| words.iter().any(|w| *w == *p || *w == file_name(p)))
        .collect();
    let mut lines: Vec<String> = Vec::new();
    let shown: Vec<(&str, &str)> = if named.is_empty() {
        lines.push("- the step names no place; the first places of the block:".to_string());
        let first: Vec<(&str, &str)> = places.iter().copied().take(10).collect();
        lines.extend(first.iter().map(|(l, _)| l.to_string()));
        if places.len() > 10 {
            lines.push(format!(
                "- left out: {} of {} places",
                places.len() - 10,
                places.len()
            ));
        }
        first
    } else {
        lines.extend(named.iter().map(|(l, _)| l.to_string()));
        named
    };
    if let Some(unknown) = inner.iter().find(|l| l.starts_with("- radius unknown")) {
        lines.push(unknown.to_string());
    }
    let indexed: Vec<&str> = shown
        .iter()
        .filter(|(l, p)| {
            l.starts_with("- place: ")
                && extensions
                    .iter()
                    .any(|e| file_name(p).ends_with(&format!(".{e}")))
        })
        .map(|(_, p)| *p)
        .collect();
    if !indexed.is_empty() {
        let mut command = String::from("- impact: stapel q impact");
        if indexed.iter().any(|p| p.starts_with('-')) {
            command.push_str(" --");
        }
        for p in indexed {
            command.push(' ');
            command.push_str(&quoted(p));
        }
        lines.push(command);
    }
    Some(lines.join("\n"))
}

/// A path for a shell command line: as it is when it has only `A-Z a-z 0-9 . _ / -`, else in single quotes.
fn quoted(path: &str) -> String {
    let plain = !path.is_empty()
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_/".contains(&b));
    if plain {
        path.to_string()
    } else {
        format!("'{}'", path.replace('\'', "'\\''"))
    }
}

/// The blocks of `frame`: pairs of the begin line and the end line index. A block is whole unindented
/// markers, the begin first and an end after it; other marker lines stay.
fn block_ranges(frame: &[&str]) -> Vec<(usize, usize)> {
    // A marker line inside a code fence is no marker.
    let mut open: Option<(u8, usize)> = None;
    let fenced: Vec<bool> = frame
        .iter()
        .map(|line| {
            let rest = line.trim_start_matches(' ');
            let ch = rest.bytes().next().unwrap_or(0);
            let run = rest.bytes().take_while(|b| *b == ch).count();
            let marks = line.len() - rest.len() <= 3 && (ch == b'`' || ch == b'~') && run >= 3;
            match open {
                None if marks && !(ch == b'`' && rest[run..].contains('`')) => {
                    open = Some((ch, run));
                    true
                }
                None => false,
                Some((c, n)) => {
                    if marks && ch == c && run >= n && rest[run..].trim().is_empty() {
                        open = None;
                    }
                    true
                }
            }
        })
        .collect();
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < frame.len() {
        if frame[i] == "<!-- stapel:places:begin -->" && !fenced[i] {
            if let Some(k) = (i + 1..frame.len())
                .find(|&k| frame[k] == "<!-- stapel:places:end -->" && !fenced[k])
            {
                blocks.push((i, k));
                i = k + 1;
                continue;
            }
        }
        i += 1;
    }
    blocks
}
