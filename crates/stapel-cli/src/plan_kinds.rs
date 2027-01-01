//! STP-61: the Kinds table of the Test plan, `### Kinds` with the header `| Level | Technique | Tests |`.

use stapel_core::markdown::{Scanned, scan, table_cells, tables};

/// One row of the Kinds table: the level and the technique as written, and the tests in backticks.
#[derive(Debug, PartialEq, Eq)]
pub struct KindsRow {
    pub level: String,
    pub technique: String,
    pub tests: Vec<String>,
}

/// The scanned lines of the Heading of level 2 `Test plan`, up to the next Heading of level 2 (the
/// Markdown rule of `stapel_core::markdown`); a Block line stays in the list and is no row.
fn test_plan_lines(text: &str) -> Vec<Scanned> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in scan(text) {
        if let Some((2, title)) = &line.heading {
            inside = title == "Test plan";
            continue;
        }
        if inside {
            out.push(line);
        }
    }
    out
}

/// The trimmed cells of a table line.
fn cells(line: &str) -> Vec<&str> {
    table_cells(line)
        .unwrap_or_default()
        .into_iter()
        .map(str::trim)
        .collect()
}

fn test_names(cell: &str) -> Vec<String> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .filter(|s| s.contains("::"))
        .map(|s| s.trim().to_string())
        .collect()
}

/// The tests named in the tables of the Test plan other than the Kinds table, in the order of the text.
pub fn planned_tests(text: &str) -> Vec<String> {
    let lines = test_plan_lines(text);
    let mut out: Vec<String> = Vec::new();
    for table in tables(&lines) {
        let head = cells(&lines[table.start].line);
        if head == ["Level", "Technique", "Tests"] {
            continue;
        }
        for row in &lines[table.start + 2..table.end] {
            for (i, cell) in cells(&row.line).into_iter().enumerate() {
                if matches!(head.get(i).copied(), Some("Test" | "Tests")) {
                    for name in test_names(cell) {
                        if !out.contains(&name) {
                            out.push(name);
                        }
                    }
                }
            }
        }
    }
    out
}

/// True when `a` and `b` name the same test: the names are equal byte for byte.
pub fn same_test(a: &str, b: &str) -> bool {
    a == b
}

/// The rows of the Kinds table of the Test plan; `None` when the section has no `### Kinds` heading
/// followed, before the next heading, by a table with the header `Level`, `Technique`, `Tests`.
pub fn kinds_table(text: &str) -> Option<Vec<KindsRow>> {
    let lines = test_plan_lines(text);
    let tables = tables(&lines);
    let mut at = 0;
    while at < lines.len() {
        if !matches!(&lines[at].heading, Some((3, title)) if title == "Kinds") {
            at += 1;
            continue;
        }
        at += 1;
        let stop = lines[at..]
            .iter()
            .position(|l| l.heading.is_some())
            .map_or(lines.len(), |n| at + n);
        let found = tables
            .iter()
            .find(|t| t.start >= at && t.start < stop && cells(&lines[t.start].line) == ["Level", "Technique", "Tests"]);
        if let Some(table) = found {
            let mut rows = Vec::new();
            for row in &lines[table.start + 2..table.end] {
                let c = cells(&row.line);
                rows.push(KindsRow {
                    level: c.first().copied().unwrap_or("").to_string(),
                    technique: c.get(1).copied().unwrap_or("").to_string(),
                    tests: c.get(2).map(|t| test_names(t)).unwrap_or_default(),
                });
            }
            return Some(rows);
        }
        at = stop;
    }
    None
}

/// A level that moves away from its target: its distance as a fraction `(numerator, denominator)`
/// after the ticket and in the reference pyramid.
#[derive(Debug, PartialEq, Eq)]
pub struct Departure {
    pub level: String,
    pub after: (i128, i128),
    pub before: (i128, i128),
}

/// The counts of the pyramid after the ticket and of the reference pyramid, with the target ranges.
pub struct Moves {
    pub ranges: Vec<(String, i64, i64)>,
    pub after: Vec<i128>,
    pub reference: Vec<i128>,
}

/// Why `moves` gives no pyramid: the tests could not be counted, or the baseline is bad.
pub enum MovesFault {
    Count(String),
    Baseline { path: String, reason: String },
}

/// The pyramid after the ticket (the counted tests plus each Kinds test that is not among them) and
/// the reference pyramid (the baseline in the working tree, or the counted tests when there is no
/// baseline or its counts sum to 0). `Ok(None)` when the project has no target.
///
/// With `store` false the index cache is not written.
pub fn moves(top: &std::path::Path, text: &str, store: bool) -> Result<Option<Moves>, MovesFault> {
    use crate::pyramid;
    // "No target" is decided first, as the lint does: a bad tolerance or a bad rule alone changes nothing.
    if !pyramid::target_or_refusal(top).map_err(|e| MovesFault::Count(e.message))? {
        return Ok(None);
    }
    let runner = pyramid::runner_of(top).map_err(|e| MovesFault::Count(e.message))?;
    let kinds = crate::test_kinds::load(top, &runner)
        .map_err(|e| MovesFault::Count(e.message))?;
    let Some(ranges) = pyramid::read_target(top, &kinds).map_err(|e| MovesFault::Count(e.message))?
    else {
        return Ok(None);
    };
    // The baseline of the working tree is read before the count, so a bad one fails in any case.
    let guards = crate::test_kinds::project_table(top)
        .ok()
        .flatten()
        .and_then(|t| Some(t.get("guards")?.get("dir")?.as_str()?.to_string()))
        .unwrap_or_default();
    let file = format!("{}/pyramid.toml", guards.strip_suffix('/').unwrap_or(&guards));
    let bad = |reason: String| MovesFault::Baseline {
        path: file.clone(),
        reason,
    };
    let at = top.join(&file);
    let baseline = match std::fs::symlink_metadata(&at) {
        Err(_) => None,
        Ok(m) if m.file_type().is_symlink() => return Err(bad("a symbolic link".to_string())),
        Ok(m) if m.is_dir() => return Err(bad("a folder".to_string())),
        Ok(_) => {
            let text = std::fs::read_to_string(&at).map_err(|e| bad(e.to_string()))?;
            let counts = pyramid::read_baseline(&text, &kinds).map_err(bad)?;
            Some(counts).filter(|b| b.iter().sum::<i128>() > 0)
        }
    };
    let tests = crate::check_run::for_runner(&runner, None, None)
        .counted_tests(top, store)
        .map_err(|e| MovesFault::Count(e.message))?;
    let counted = pyramid::counts_of(&kinds, &tests);
    // The names under which a counted test stands in a ticket.
    let mut forms: Vec<String> = Vec::new();
    for test in &tests {
        let id = stapel_core::runners::test_id(&test.path, &test.name);
        forms.extend(crate::lint::forms_of(&id));
    }
    let mut after = counted.clone();
    let mut seen: Vec<&str> = Vec::new();
    for row in kinds_table(text).unwrap_or_default().iter() {
        let Some(at) = kinds.levels.iter().position(|l| *l == row.level) else {
            continue;
        };
        for test in &row.tests {
            if seen.contains(&test.as_str()) {
                continue;
            }
            seen.push(test);
            if !forms.iter().any(|f| same_test(f, test)) {
                after[at] += 1;
            }
        }
    }
    let reference = baseline.unwrap_or(counted);
    Ok(Some(Moves {
        ranges,
        after,
        reference,
    }))
}

/// True when the ticket has a line `- YYYY-MM-DD: Decision (pyramid, <level>): <reason>` outside fenced
/// code blocks, with the level byte for byte and a reason that is not only white space.
pub fn has_decision(text: &str, level: &str) -> bool {
    decision_reason(text, level).is_some()
}

/// The trimmed reason of the first departure Decision of `level` in the ticket text that
/// `has_decision` accepts.
pub fn decision_reason(text: &str, level: &str) -> Option<String> {
    let head = format!("Decision (pyramid, {level}):");
    for scanned in scan(text) {
        if scanned.in_block {
            continue;
        }
        let Some(rest) = scanned.line.strip_prefix("- ") else {
            continue;
        };
        let Some((date, rest)) = rest.split_at_checked(10) else {
            continue;
        };
        let b = date.as_bytes();
        let dated = b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            _ => c.is_ascii_digit(),
        });
        if !dated {
            continue;
        }
        let Some(rest) = rest.strip_prefix(": ") else {
            continue;
        };
        if let Some(reason) = rest.strip_prefix(head.as_str()) {
            if !reason.trim().is_empty() {
                return Some(reason.trim().to_string());
            }
        }
    }
    None
}

/// The levels whose distance after the ticket is larger than in the reference pyramid, in the order of
/// the rule file; empty when the project has no target.
pub fn departures(moves: &Moves) -> Vec<Departure> {
    let sum_after: i128 = moves.after.iter().sum();
    let sum_ref: i128 = moves.reference.iter().sum();
    let mut out = Vec::new();
    for (at, (level, low, high)) in moves.ranges.iter().enumerate() {
        let after = crate::pyramid::distance_of(moves.after[at], sum_after, *low, *high);
        let before = crate::pyramid::distance_of(moves.reference[at], sum_ref, *low, *high);
        if after.0 * before.1 > before.0 * after.1 {
            out.push(Departure {
                level: level.clone(),
                after,
                before,
            });
        }
    }
    out
}
