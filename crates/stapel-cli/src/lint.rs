//! `stapel lint [KEY]`: the two test-name checks of one ticket, for the cargo and the junit runner
//! (STP-28): a test the ticket names does not exist, and a step test no ticket names.

use crate::check::{base_of, junit_globs_at, read_head, shallow_refusal, status_refusal};
use crate::repo;
use stapel_core::rust_tests::test_functions;
use stapel_core::steps::{TestId, git, junit_step_tests, show, step_commits, step_tests, steps};
use stapel_core::tickets::{Status, list, match_branch, resolve};
use stapel_core::ts_tests::test_calls;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;

/// A refusal: nothing was judged, exit 2.
fn refuse(message: impl std::fmt::Display) -> ExitCode {
    warn!("stapel: {message}");
    ExitCode::from(2)
}

/// Backticked spans of a text.
fn spans(text: &str) -> Vec<&str> {
    text.split('`').skip(1).step_by(2).collect()
}

/// The cells of a table line.
fn cells(line: &str) -> Vec<&str> {
    stapel_core::ticket::table_cells(line).unwrap_or_default()
}

/// Named tests in table rows: backtick text holding `::`, trimmed, in a column headed `Test` or
/// `Tests`. A block of rows without a separator line has no header and names no test.
fn table_names(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut block: Vec<&str> = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if stapel_core::ticket::is_table_line(line) {
            block.push(line);
        }
        if stapel_core::ticket::is_table_line(line) && lines.get(i + 1).is_some_and(|l| stapel_core::ticket::is_table_line(l)) {
            continue;
        }
        if block.is_empty() {
            continue;
        }
        let headed = block.get(1).is_some_and(|l| stapel_core::ticket::is_table_separator(l));
        if !headed {
            block.clear();
            continue;
        }
        let columns: Vec<usize> = cells(block[0])
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c.trim(), "Test" | "Tests"))
            .map(|(i, _)| i)
            .collect();
        for row in &block[2..] {
            for (at, cell) in cells(row).into_iter().enumerate() {
                if !columns.contains(&at) {
                    continue;
                }
                out.extend(
                    spans(cell)
                        .into_iter()
                        .filter(|s| s.contains("::"))
                        .map(|s| s.trim().to_string()),
                );
            }
        }
        block.clear();
    }
    out
}

/// The test lists of a Plan item: the text from `test ` or `tests ` to the next `)`.
fn test_lists(item: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for word in ["tests", "test"] {
        for (i, _) in item.match_indices(word) {
            let before_ok = item[..i]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_alphanumeric() && c != '_');
            let after = &item[i + word.len()..];
            if before_ok && after.starts_with([' ', '\n']) {
                out.push(&after[..after.find(')').unwrap_or(after.len())]);
            }
        }
    }
    out
}

/// The items of the Plan section as (step label, text): an item starts with `<n>. ` at the start of
/// a line and runs to the next one; its label is `step <n>`.
fn plan_items(text: &str) -> Vec<(String, String)> {
    let Some(at) = text
        .match_indices("## Plan\n")
        .find(|(i, _)| *i == 0 || text.as_bytes()[i - 1] == b'\n')
        .map(|(i, m)| i + m.len())
    else {
        return Vec::new();
    };
    let rest = &text[at..];
    let body = &rest[..rest.find("\n## ").map(|i| i + 1).unwrap_or(rest.len())];
    let mut items: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        let number = line.split_once(". ").map(|(n, _)| n).filter(|n| {
            let digits = n.trim_end_matches(|c: char| c.is_ascii_lowercase());
            !digits.is_empty()
                && n.len() - digits.len() <= 1
                && digits.bytes().all(|b| b.is_ascii_digit())
        });
        match (number, items.last_mut()) {
            (Some(n), _) => items.push((format!("step {n}"), line.to_string())),
            (None, Some(item)) => {
                item.1.push('\n');
                item.1.push_str(line);
            }
            (None, None) => {}
        }
    }
    items
}

/// Named tests in the items of the Plan section that `keep` accepts.
pub(crate) fn plan_names(text: &str, keep: impl Fn(&str) -> bool) -> BTreeSet<String> {
    plan_items(text)
        .into_iter()
        .filter(|(label, _)| keep(label))
        .flat_map(|(_, item)| {
            test_lists(&item)
                .into_iter()
                .flat_map(spans)
                .filter(|s| s.contains("::"))
                .map(|s| s.trim().to_string())
                .collect::<Vec<_>>()
        })
        .collect()
}

pub(crate) fn is_script(path: &str) -> bool {
    path.rsplit('/')
        .next()
        .and_then(|n| n.rsplit_once('.'))
        .is_some_and(|(_, ext)| {
            ["ts", "tsx", "js", "jsx", "mts", "cts", "mjs", "cjs"].contains(&ext)
        })
}

/// The names a cargo test file `crates/<dir>/tests/<stem>.rs` goes by in a ticket: `<stem>`,
/// `<dir>/<stem>`, and `<suffix>::<stem>` with the crate suffix after any `-` of the folder name.
pub(crate) fn cargo_forms(dir: &str, stem: &str) -> Vec<String> {
    let mut forms = vec![stem.to_string(), format!("{dir}/{stem}")];
    for (i, _) in dir.match_indices('-') {
        forms.push(format!("{}::{stem}", &dir[i + 1..]));
    }
    forms
}

/// `(dir, stem)` of `crates/<dir>/tests/<stem>.rs`.
pub(crate) fn cargo_file(path: &str) -> Option<(&str, &str)> {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        ["crates", dir, "tests", file] => Some((dir, file.strip_suffix(".rs")?)),
        _ => None,
    }
}

/// Whether the test a ticket names exists at `head`; `None` when the text names no test, as a
/// name whose segments are no identifiers. A missing file is a missing test.
pub(crate) fn exists(
    root: &Path,
    head: &str,
    files: &BTreeSet<String>,
    name: &str,
) -> Option<bool> {
    if let Some((path, test)) = name.split_once("::")
        && is_script(path)
        && !path.contains(char::is_whitespace)
    {
        let test = test.trim();
        return Some(
            files.contains(path)
                && show(root, head, path)
                    .is_some_and(|src| test_calls(&src).iter().any(|(n, _)| n.trim() == test)),
        );
    }
    // The file part is a known cargo form with `::` (`core::config`), else the first segment.
    let cargo: Vec<(&str, Vec<String>)> = files
        .iter()
        .filter_map(|p| cargo_file(p).map(|(d, s)| (p.as_str(), cargo_forms(d, s))))
        .collect();
    let known = cargo
        .iter()
        .flat_map(|(_, forms)| forms)
        .filter(|f| f.contains("::"))
        .find(|f| {
            name.strip_prefix(f.as_str())
                .is_some_and(|r| r.starts_with("::"))
        });
    let (module, rest) = match known {
        Some(form) => (form.as_str(), &name[form.len() + 2..]),
        None => name.split_once("::")?,
    };
    let segments: Vec<&str> = rest.split("::").collect();
    if segments
        .iter()
        .any(|s| s.is_empty() || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
    {
        return None;
    }
    let (test, mods) = segments.split_last()?;
    for (path, forms) in &cargo {
        if !forms.iter().any(|f| f == module) {
            continue;
        }
        let defined = show(root, head, path).is_some_and(|src| {
            if mods.is_empty() {
                test_functions(&src).iter().any(|(n, _)| n == test)
            } else {
                nested_test(&src, mods, test)
            }
        });
        if defined {
            return Some(true);
        }
    }
    // No test file of that name defines it, or there is no such file: the test does not exist.
    Some(false)
}

/// The end of the first whole-word `word` after `from` that `next` accepts.
fn word_after(
    src: &str,
    from: usize,
    word: &str,
    next: impl Fn(&str) -> Option<usize>,
) -> Option<usize> {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    for (i, _) in src[from..].match_indices(word) {
        let at = from + i;
        let end = at + word.len();
        if src[..at].chars().next_back().is_some_and(ident) || src[end..].starts_with(ident) {
            continue;
        }
        if let Some(n) = next(&src[end..]) {
            return Some(end + n);
        }
    }
    None
}

/// The text after whitespace and the identifier `name`, as an offset into `rest`.
fn named_next(rest: &str, name: &str) -> Option<usize> {
    let trimmed = rest.trim_start();
    let after = trimmed.strip_prefix(name)?;
    if after.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
        return None;
    }
    Some(rest.len() - after.len())
}

/// Whether a `#[test]` function `test` stands in the nested `mod`s `mods` of a source, found by
/// text: each `mod <name>` after the one before, then `fn <test>` under a `#[test]` attribute.
fn nested_test(src: &str, mods: &[&str], test: &str) -> bool {
    let mut from = 0;
    for m in mods {
        let Some(end) = word_after(src, from, "mod", |r| named_next(r, m)) else {
            return false;
        };
        from = end;
    }
    let mut at = from;
    while let Some(end) = word_after(src, at, "fn", |r| named_next(r, test)) {
        let head = src[..end - test.len()].trim_end().len() - "fn".len();
        let item_start = src[..head].rfind(['}', '{', ';']).map_or(0, |i| i + 1);
        if src[item_start..head].contains("#[test]") {
            return true;
        }
        at = end;
    }
    false
}

/// Every path of the tree at `head`.
pub(crate) fn tree_files(root: &Path, head: &str) -> Result<BTreeSet<String>, String> {
    let raw = git(root, &["ls-tree", "-r", "-z", "--name-only", head])?;
    Ok(raw
        .split(|b| *b == 0)
        .filter(|f| !f.is_empty())
        .map(|f| String::from_utf8_lossy(f).into_owned())
        .collect())
}

/// The names under which a step test may stand in a table row of a ticket.
pub(crate) fn forms_of(test: &TestId) -> Vec<String> {
    if test.dir.is_empty() {
        return vec![test.to_string()];
    }
    cargo_forms(&test.dir, &test.file)
        .into_iter()
        .map(|f| format!("{f}::{}", test.name))
        .collect()
}

/// The warnings of the test lines of the radius of `base..HEAD` that no Plan step names (STP-59), cut at
/// `limit` lines; an unknown radius gives one line.
fn radius_warnings(root: &Path, base: &str, head: &str, limit: usize, text: &str) {
    let radius = match crate::review::changed_paths(root, base, head) {
        Ok((changed, _)) => crate::index::radius(root, &changed),
        Err(e) => {
            warn!("stapel: lint: radius unknown: {}", e.message);
            return;
        }
    };
    if let Some(reason) = &radius.unavailable {
        warn!("stapel: lint: radius unknown: {reason}");
        return;
    }
    if let Some(reason) = &radius.reason {
        warn!(
            "stapel: lint: radius unknown for {} paths: {reason}",
            radius.unknown
        );
    }
    let names = plan_names(text, |_| true);
    let (lines, total) = crate::unnamed::unnamed(&radius.lines, &names);
    if lines.is_empty() {
        return;
    }
    warn!(
        "stapel: lint: not named by a Plan step: {} of {total} test lines",
        lines.len()
    );
    for line in lines.iter().take(limit) {
        warn!("stapel: lint: {line}");
    }
    if lines.len() > limit {
        warn!(
            "stapel: lint: left out: {} of {} lines",
            lines.len() - limit,
            lines.len()
        );
    }
}

/// A tree finding message with every `:<digits>` removed, so that a moved line is the same finding.
fn without_lines(message: &str) -> String {
    let mut out = String::new();
    let mut rest = message;
    while let Some(at) = rest.find(':') {
        out.push_str(&rest[..at]);
        let digits = rest[at + 1..].chars().take_while(char::is_ascii_digit).count();
        if digits > 0 {
            rest = &rest[at + 1 + digits..];
        } else {
            out.push(':');
            rest = &rest[at + 1..];
        }
    }
    out.push_str(rest);
    out
}

/// The tree findings of the Merged tree that the current tree has not, as `merged tree: <path>:<line>:
/// <message>`, compared by path and by message without line numbers (STP-72 AC-6).
fn merged_findings(
    delta: &stapel_core::spec_delta::Delta,
    files: &[(String, Vec<u8>)],
    tree: &stapel_core::spec_tree::Tree,
    dir: &str,
    key: &str,
) -> Vec<String> {
    let changed = stapel_core::spec_delta::merge(delta, files, dir, key);
    if changed.is_empty() {
        return Vec::new();
    }
    let mut merged: Vec<(String, Vec<u8>)> = files
        .iter()
        .filter(|(p, _)| !changed.iter().any(|(c, _)| c == p))
        .cloned()
        .collect();
    merged.extend(changed.into_iter().map(|(p, t)| (p, t.into_bytes())));
    merged.sort_by(|a, b| a.0.cmp(&b.0));
    let known: BTreeSet<(String, String)> = tree
        .findings
        .iter()
        .map(|f| (f.path.clone(), without_lines(&f.message)))
        .collect();
    let mut out = Vec::new();
    for f in stapel_core::spec_tree::read(&merged, dir).findings {
        if known.contains(&(f.path.clone(), without_lines(&f.message))) {
            continue;
        }
        out.push(match f.line {
            Some(n) => format!("merged tree: {}:{n}: {}", f.path, f.message),
            None => format!("merged tree: {}: {}", f.path, f.message),
        });
    }
    out
}

/// The Delta findings of an open ticket text as `spec: <path>:<line>: <message>` lines (STP-72). The
/// Delta is read from the Description section; its lines are counted in `ticket.md`. Without `[spec]` a
/// Delta is the one finding that the table is missing.
fn delta_lines(
    ticket_path: &str,
    text: &str,
    title: &str,
    spec: Option<(&Path, &str, Option<&[(String, Vec<u8>)]>)>,
) -> Vec<String> {
    let has_spec = spec.is_some();
    use stapel_core::ticket::{Lookup, find, parse};
    let sections = parse(text);
    let Lookup::Found(body) = find(&sections, title) else {
        return Vec::new();
    };
    // The Delta is read from the normal form of the body, as the ok and the close read it; the body
    // starts on the line after the heading of the section, and the normal form drops its leading blanks.
    let heading = format!("## {}", title.trim().to_lowercase());
    let leading = body.lines().take_while(|l| l.trim().is_empty()).count();
    let offset = text
        .lines()
        .position(|l| l.trim().to_lowercase() == heading)
        .map_or(0, |i| i + 1)
        + leading;
    let body = stapel_core::hash::normal_form(body);
    let delta = stapel_core::spec_delta::read(&body);
    let at = |line: usize, message: &str| format!("spec: {ticket_path}:{}: {message}", offset + line);
    if !has_spec {
        return match delta.line {
            Some(line) => vec![at(line, "spec delta needs [spec] in .stapel/stapel.toml")],
            None => Vec::new(),
        };
    }
    let mut faults = delta.faults.clone();
    if let Some((root, dir, files)) = spec {
        if let Some(files) = files {
            let tree = stapel_core::spec_tree::read(files, dir);
            let exists = |p: &str| std::fs::symlink_metadata(root.join(p)).is_ok();
            faults.extend(stapel_core::spec_delta::faults(&delta, &tree, dir, &exists));
            if faults.is_empty() {
                if let Some(line) = delta.line {
                    let key = ticket_path
                        .strip_suffix("/ticket.md")
                        .and_then(|p| p.rsplit('/').next())
                        .unwrap_or_default();
                    for message in merged_findings(&delta, files, &tree, dir, key) {
                        faults.push(stapel_core::spec_delta::Fault { line, message });
                    }
                }
            }
            faults.sort_by_key(|f| f.line);
        }
    }
    faults.iter().map(|f| at(f.line, &f.message)).collect()
}

/// The sort key of a finding line `spec: <path>[:<line>]: <message>`: path, line (none first), message.
fn finding_key(line: &str) -> (String, Option<usize>, String) {
    let rest = line.strip_prefix("spec: ").unwrap_or(line);
    let Some((loc, message)) = rest.split_once(": ") else {
        return (rest.to_string(), None, String::new());
    };
    match loc.rsplit_once(':') {
        Some((path, n)) if n.parse::<usize>().is_ok() => {
            (path.to_string(), n.parse().ok(), message.to_string())
        }
        _ => (loc.to_string(), None, message.to_string()),
    }
}

pub fn run(key: Option<&str>) -> ExitCode {
    let (root, config) = match repo::open() {
        Ok(v) => v,
        Err(e) => return refuse(e),
    };
    if let Err(e) = match_branch(&root, key) {
        return refuse(e);
    }
    let ticket = match resolve(&root, key) {
        Ok(t) => t,
        Err(e) => return refuse(e),
    };
    if let Err(e) = status_refusal(&ticket) {
        return refuse(e);
    }
    let closed = matches!(ticket.status, Status::Closed(_));
    // A closed ticket does not read the target; a bad target of an open one is a refusal.
    let has_target = if closed {
        false
    } else {
        match crate::pyramid::target_or_refusal(&root) {
            Ok(v) => v,
            Err(e) => return refuse(e.message),
        }
    };
    let head = match read_head(&root) {
        Ok(h) => h,
        Err(e) => return refuse(e),
    };
    if let Err(e) = shallow_refusal(&root) {
        return refuse(e);
    }
    let base = match base_of(&root, &ticket, &head) {
        Ok(b) => b,
        Err(e) => return refuse(e),
    };
    let text = match std::fs::read_to_string(ticket.dir.join("ticket.md")) {
        Ok(t) => t,
        Err(e) => return refuse(format!("{}/ticket.md: {e}", ticket.dir.display())),
    };
    let commits = match step_commits(&root, &ticket.key, &head, base.as_deref()) {
        Ok(c) => steps(c),
        Err(e) => return refuse(e),
    };
    let files = match tree_files(&root, &head) {
        Ok(f) => f,
        Err(e) => return refuse(e),
    };

    // The tests the ticket names that must exist: all of a closed ticket, the Plan steps with a
    // GREEN of an open one.
    let checked = if closed {
        let mut all = table_names(&text);
        all.extend(plan_names(&text, |_| true));
        all
    } else {
        plan_names(&text, |label| {
            commits
                .iter()
                .any(|s| {
                    s.label == label
                        && (s.greens().next().is_some() || s.refactors().next().is_some())
                })
        })
    };
    let missing: BTreeSet<String> = checked
        .into_iter()
        .filter(|n| exists(&root, &head, &files, n) == Some(false))
        .collect();

    // The step tests of the RED commits that exist at HEAD and that no ticket names in a table row.
    let globs = match junit_globs_at(&root) {
        Ok(g) => g,
        Err(e) => return refuse(e),
    };
    let mut step_tests_of = BTreeSet::new();
    for red in commits.iter().flat_map(|s| s.reds()) {
        let found = match &globs {
            Some(g) => junit_step_tests(&root, &red.sha, g),
            None => step_tests(&root, &red.sha),
        };
        match found {
            Ok(t) => step_tests_of.extend(t),
            Err(e) => return refuse(e),
        }
    }
    let mut named = BTreeSet::new();
    for t in list(&root) {
        if let Ok(t) = std::fs::read_to_string(t.dir.join("ticket.md")) {
            named.extend(table_names(&t));
        }
    }
    let unnamed: BTreeSet<String> = step_tests_of
        .iter()
        .filter(|t| exists(&root, &head, &files, &t.to_string()) == Some(true))
        .filter(|t| !forms_of(t).iter().any(|f| named.contains(f)))
        .map(|t| t.to_string())
        .collect();

    if !closed && commits.is_empty() {
        if let Some(message) = crate::places::lint_warning(&root, config.radius_lines(), &text) {
            warn!("{message}");
        }
    }
    for name in &missing {
        say!("{} names {name}, which does not exist", ticket.key);
    }
    for name in &unnamed {
        say!(
            "{name} is a step test of {} and no ticket names it",
            ticket.key
        );
    }
    if let (false, Some(base)) = (closed, base.as_deref()) {
        let branch = match &ticket.status {
            Status::Open(state) => state.base_branch.as_deref(),
            _ => None,
        };
        let base = crate::review::pack_base(&root, base, branch, &head);
        radius_warnings(&root, &base, &head, config.radius_lines(), &text);
    }
    // The Kinds rule (STP-61): only for a project with a target and an open ticket.
    let mut kinds_faults = 0;
    if !closed && has_target {
        match crate::plan_kinds::kinds_table(&text) {
            None => {
                say!("{}: the Test plan has no Kinds table", ticket.key);
                kinds_faults += 1;
            }
            Some(rows) => {
                let planned = crate::plan_kinds::planned_tests(&text);
                let known = crate::pyramid::known_names(&root);
                for test in planned {
                    let kinded = rows
                        .iter()
                        .flat_map(|r| &r.tests)
                        .any(|k| crate::plan_kinds::same_test(&test, k));
                    if !kinded {
                        say!("{}: {test} has no kind in the Kinds table", ticket.key);
                        kinds_faults += 1;
                    }
                }
                if let Some((levels, techniques)) = known {
                    for row in &rows {
                        let at = format!("Kinds row {} {}", row.level, row.technique);
                        if row.level.is_empty() {
                            say!("{}: a Kinds row has an empty level", ticket.key);
                            kinds_faults += 1;
                        } else if !levels.contains(&row.level) {
                            say!("{}: {at}: unknown level {}", ticket.key, row.level);
                            kinds_faults += 1;
                        }
                        if row.technique.is_empty() {
                            say!("{}: a Kinds row has an empty technique", ticket.key);
                            kinds_faults += 1;
                        } else if !techniques.contains(&row.technique) {
                            say!("{}: {at}: unknown technique {}", ticket.key, row.technique);
                            kinds_faults += 1;
                        }
                    }
                }
                for row in rows.iter().filter(|r| r.tests.is_empty()) {
                    say!(
                        "{}: Kinds row {} {} names no test",
                        ticket.key,
                        row.level,
                        row.technique
                    );
                    kinds_faults += 1;
                }
                let mut seen: Vec<&str> = Vec::new();
                for (i, row) in rows.iter().enumerate() {
                    for test in &row.tests {
                        if seen.contains(&test.as_str()) {
                            continue;
                        }
                        let other = rows[i + 1..]
                            .iter()
                            .any(|r| r.tests.iter().any(|t| crate::plan_kinds::same_test(t, test)));
                        if other {
                            say!("{}: {test} has two kinds", ticket.key);
                            kinds_faults += 1;
                            seen.push(test);
                        }
                    }
                }
                // A count or baseline fault gives no departure.
                match crate::plan_kinds::moves(&root, &text, false) {
                    Err(crate::plan_kinds::MovesFault::Count(reason)) => {
                        warn!("warning: {}: pyramid not counted: {reason}", ticket.key);
                    }
                    Err(crate::plan_kinds::MovesFault::Baseline { path, reason }) => {
                        say!("{}: bad baseline {path}: {reason}", ticket.key);
                        kinds_faults += 1;
                    }
                    Ok(None) => {}
                    Ok(Some(moves)) => {
                        for d in crate::plan_kinds::departures(&moves) {
                            if crate::plan_kinds::has_decision(&text, &d.level) {
                                continue;
                            }
                            say!(
                                "{}: level {} moves away from its target: distance {} after the ticket, {} before; add a dated Decision (pyramid, {}) with its reason",
                                ticket.key,
                                d.level,
                                crate::pyramid::shown_distance(d.after),
                                crate::pyramid::shown_distance(d.before),
                                d.level
                            );
                            kinds_faults += 1;
                        }
                    }
                }
            }
        }
    }
    let mut spec_faults = false;
    let description_title = config.section("description").map_or("Description", |d| d.title.as_str());
    if let Some(dir) = config.spec_dir() {
        // The criteria links are read for an open ticket only (STP-71).
        let ticket_path = format!(
            "{}/ticket.md",
            ticket
                .dir
                .strip_prefix(&root)
                .unwrap_or(&ticket.dir)
                .display()
        );
        // A test of a criterion links its ids when the criterion is of a closed ticket or of the open
        // ticket of the run and the test exists at HEAD.
        // Tickets and test files are read only for a tree with a requirement.
        let spec_files = crate::spec_check::working_tree(&root, &dir);
        let linking = spec_files
            .as_ref()
            .is_ok_and(|f| crate::spec_check::has_requirement(f, &dir));
        let mut linked = BTreeSet::new();
        if linking {
            let mut texts = Vec::new();
            if !closed {
                texts.push(text.clone());
            }
            for other in list(&root) {
                if matches!(other.status, Status::Closed(_)) {
                    if let Ok(t) = std::fs::read_to_string(other.dir.join("ticket.md")) {
                        texts.push(t);
                    }
                }
            }
            linked = crate::spec_check::linked_set(&texts, &mut |n| {
                exists(&root, &head, &files, n)
            });
        }
        // The runner data of the test marks: `<runner>.toml`, not read when missing.
        let runner = config
            .check
            .as_ref()
            .map_or("cargo", |c| c.runner.as_str())
            .to_string();
        let data_path = format!(".stapel/config/test-marks/{runner}.toml");
        let data_text = match std::fs::read_to_string(root.join(&data_path)) {
            _ if !linking => None,
            Ok(t) => Some(Ok(t)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => Some(Err(e.to_string())),
        };
        let read_files = |globs: &[String]| crate::spec_check::working_test_files(&root, globs);
        let marks = data_text.map(|t| crate::spec_check::Marks {
            data_path: &data_path,
            data: t.and_then(|t| stapel_core::spec_links::parse(&t)),
            files: &read_files,
        });
        // A closed ticket gives no criteria text, so only the verified and mark rules apply.
        let links = linking.then_some(crate::spec_check::Links {
            ticket_path: &ticket_path,
            ticket_text: if closed { "" } else { &text },
            description_title,
            linked: &linked,
            marks,
        });
        match crate::spec_check::findings(
            &root,
            &dir,
            base.as_deref(),
            spec_files.as_deref().map_err(Clone::clone),
            links.as_ref(),
        ) {
            Ok((lines, clean)) => {
                let delta = if closed {
                    Vec::new()
                } else {
                    delta_lines(
                        &ticket_path,
                        &text,
                        description_title,
                        Some((&root, &dir, spec_files.as_deref().ok())),
                    )
                };
                // The summary line of a clean tree does not stand beside a Delta finding; the Delta
                // findings are sorted into the tree findings.
                let mut all: Vec<String> = Vec::new();
                if delta.is_empty() || !clean {
                    all.extend(lines);
                }
                all.extend(delta.iter().cloned());
                if !delta.is_empty() {
                    all.sort_by_cached_key(|l| finding_key(l));
                }
                for line in &all {
                    say!("{line}");
                }
                spec_faults = !clean || !delta.is_empty();
            }
            Err(e) => return refuse(e),
        }
    } else if !closed {
        let ticket_path = format!(
            "{}/ticket.md",
            ticket
                .dir
                .strip_prefix(&root)
                .unwrap_or(&ticket.dir)
                .display()
        );
        let delta = delta_lines(&ticket_path, &text, description_title, None);
        for line in &delta {
            say!("{line}");
        }
        spec_faults = !delta.is_empty();
    }
    if missing.is_empty() && unnamed.is_empty() && kinds_faults == 0 && !spec_faults {
        say!("lint: {} clean", ticket.key);
        return ExitCode::SUCCESS;
    }
    ExitCode::from(1)
}
