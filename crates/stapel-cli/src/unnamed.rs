//! The test lines of a blast radius that no Plan step names (STP-59).

use std::collections::BTreeSet;

/// The kind and the path of a test line (`unit`, `test` or `system`); a `unit` path has no `:<line>`.
fn test_line(line: &str) -> Option<(&str, &str)> {
    let (kind, rest) = line.split_once(' ')?;
    match kind {
        "unit" => Some((kind, rest.rsplit_once(':').map_or(rest, |(path, _)| path))),
        "test" | "system" => Some((kind, rest)),
        _ => None,
    }
}

/// The file name of `path` without its extension.
fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// Whether a Plan name starts with a form of `path` and `::`: the path of a script test, the stem, or
/// a cargo form of `crates/<dir>/tests/<stem>.rs`.
fn names_file(name: &str, path: &str) -> bool {
    let mut forms = Vec::new();
    if crate::lint::is_script(path) {
        forms.push(path.to_string());
    } else {
        forms.push(stem(path).to_string());
    }
    if let Some((dir, file)) = crate::lint::cargo_file(path) {
        forms.extend(crate::lint::cargo_forms(dir, file));
    }
    forms.iter().any(|form| {
        name.strip_prefix(form.as_str())
            .is_some_and(|rest| rest.starts_with("::"))
    })
}

/// Whether the segment of a Plan name just before its last one, with one `tests` segment skipped, is
/// the stem of `path`.
fn names_unit(name: &str, path: &str) -> bool {
    let segments: Vec<&str> = name.split("::").collect();
    let mut before = &segments[..segments.len() - 1];
    if before.last() == Some(&"tests") {
        before = &before[..before.len() - 1];
    }
    before.last() == Some(&stem(path))
}

/// Whether a Plan name has a `tests` segment just before its last segment.
fn has_tests_segment(name: &str) -> bool {
    let segments: Vec<&str> = name.split("::").collect();
    segments.len() >= 2 && segments[segments.len() - 2] == "tests"
}

/// The unnamed test lines of `lines` in order, and the number of test lines.
pub(crate) fn unnamed(lines: &[String], names: &BTreeSet<String>) -> (Vec<String>, usize) {
    let tests: Vec<(&str, &str, &String)> = lines
        .iter()
        .filter_map(|l| test_line(l).map(|(kind, path)| (kind, path, l)))
        .collect();
    let named_by_file = |name: &String| {
        tests
            .iter()
            .any(|(kind, path, _)| *kind != "unit" && names_file(name, path))
    };
    let out = tests
        .iter()
        .filter(|(kind, path, _)| {
            if *kind == "unit" {
                !names
                    .iter()
                    .any(|name| {
                        (!named_by_file(name) || has_tests_segment(name)) && names_unit(name, path)
                    })
            } else {
                !names.iter().any(|name| names_file(name, path))
            }
        })
        .map(|(_, _, line)| (*line).clone())
        .collect();
    (out, tests.len())
}

/// The lines of the section after the radius block (blank line first), and the text of `unnamed.md`
/// when some line is unnamed.
pub(crate) fn texts(
    relative: &str,
    limit: usize,
    lines: &[String],
    names: &BTreeSet<String>,
) -> Option<(String, Option<String>)> {
    let (unnamed, total) = unnamed(lines, names);
    if total == 0 {
        return None;
    }
    let count = format!(
        "- not named by a Plan step: {} of {total} test lines\n",
        unnamed.len()
    );
    let mut section = format!("\n{count}");
    if unnamed.is_empty() {
        return Some((section, None));
    }
    section.push_str(&format!("- full list: {relative}/unnamed.md\n\n```\n"));
    for line in unnamed.iter().take(limit) {
        section.push_str(line);
        section.push('\n');
    }
    section.push_str("```\n");
    if unnamed.len() > limit {
        section.push_str(&format!(
            "- left out: {} of {} lines\n",
            unnamed.len() - limit,
            unnamed.len()
        ));
    }
    let file = format!("{count}{}", unnamed.iter().map(|l| format!("{l}\n")).collect::<String>());
    Some((section, Some(file)))
}
