//! STP-64: the upkeep of the pyramid target. `stapel pyramid propose` prints the target that fits the
//! kind of project; it writes no file. The ranges and the signals of each kind are the target data
//! `.stapel/config/test-kinds/targets.toml`.

use crate::fail::Fail;
use crate::{pyramid, test_kinds};
use std::path::Path;

/// The kinds of project.
const KINDS: [&str; 4] = ["program", "library", "service", "ui"];

/// The target data, relative to the top folder of the repository.
const TARGET_DATA: &str = ".stapel/config/test-kinds/targets.toml";

/// One kind of the proposal and where it came from.
pub struct Proposal {
    pub kind: String,
    pub source: &'static str,
    pub tolerance: i64,
    /// Per level of the rule file, in its order: the range `[low, high]`.
    pub ranges: Vec<(String, i64, i64)>,
}

fn fault(reason: impl std::fmt::Display) -> Fail {
    Fail::refused(format!("pyramid: {TARGET_DATA}: {reason}"))
}

/// The tracked files of the repository.
fn tracked(top: &Path) -> Result<Vec<String>, Fail> {
    let out = std::process::Command::new("git")
        .args(["ls-files", "-z", "--cached"])
        .current_dir(top)
        .output()
        .map_err(|e| Fail::failed(format!("git did not start: {e}")))?;
    if !out.status.success() {
        return Err(Fail::failed("git ls-files failed"));
    }
    Ok(out
        .stdout
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .filter_map(|p| String::from_utf8(p.to_vec()).ok())
        .filter(|p| top.join(p).is_file())
        .collect())
}

/// Whether one signal of a runner holds in the tracked files.
fn holds(top: &Path, files: &[String], runner: &str, signal: &toml::Table) -> bool {
    let names: Vec<&str> = signal
        .get("dependency")
        .and_then(|d| d.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();
    let flag = |key: &str| signal.get(key).and_then(|v| v.as_bool()) == Some(true);
    if runner == "junit" {
        let Ok(text) = std::fs::read_to_string(top.join("package.json")) else {
            return false;
        };
        if !files.iter().any(|f| f == "package.json") {
            return false;
        }
        if flag("package") {
            return true;
        }
        let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else {
            return false;
        };
        if flag("bin") {
            return json.get("bin").is_some();
        }
        return json
            .get("dependencies")
            .and_then(|d| d.as_object())
            .is_some_and(|d| names.iter().any(|n| d.contains_key(*n)));
    }
    files
        .iter()
        .filter(|f| *f == "Cargo.toml" || f.ends_with("/Cargo.toml"))
        .any(|manifest| {
            let folder = manifest.strip_suffix("Cargo.toml").unwrap_or("");
            let beside = |name: &str| files.iter().any(|f| *f == format!("{folder}{name}"));
            let Ok(text) = std::fs::read_to_string(top.join(manifest)) else {
                return false;
            };
            let Ok(table) = text.parse::<toml::Table>() else {
                return false;
            };
            if flag("binary") {
                return table.contains_key("bin") || beside("src/main.rs");
            }
            if flag("lib") {
                return beside("src/lib.rs");
            }
            table
                .get("dependencies")
                .and_then(|d| d.as_table())
                .is_some_and(|d| names.iter().any(|n| d.contains_key(*n)))
        })
}

/// A range of the data: two whole numbers from 0 to 100, low not above high.
fn range_of(kind: &str, level: &str, value: &toml::Value) -> Result<(i64, i64), Fail> {
    let key = format!("kind.{kind}.{level}");
    let pair = value
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or_else(|| fault(format!("{key}: not a list of two bounds [low, high]")))?;
    let mut bounds = [0i64; 2];
    for (slot, bound) in bounds.iter_mut().zip(pair) {
        match bound.as_integer() {
            Some(n) if (0..=100).contains(&n) => *slot = n,
            _ => return Err(fault(format!("{key}: not a whole number from 0 to 100"))),
        }
    }
    if bounds[0] > bounds[1] {
        return Err(fault(format!("{key}: low above high")));
    }
    Ok((bounds[0], bounds[1]))
}

/// The proposal of `kind_option`, else of the detected kind, with the levels in the order of the rule file.
pub fn proposal(
    top: &Path,
    kind_option: Option<&str>,
    levels: &[String],
    runner: &str,
) -> Result<Proposal, Fail> {
    if let Some(kind) = kind_option {
        if !KINDS.contains(&kind) {
            return Err(Fail::refused(format!(
                "pyramid: --kind {kind}: not a kind of project; one of {}",
                KINDS.join(", ")
            )));
        }
    }
    let text = std::fs::read_to_string(top.join(TARGET_DATA)).map_err(|e| fault(e))?;
    let data: toml::Table = text.parse().map_err(|e: toml::de::Error| fault(e.message()))?;
    let (kind, source) = match kind_option {
        Some(kind) => (kind.to_string(), "--kind"),
        None => {
            let files = tracked(top)?;
            let signals = data
                .get("signal")
                .and_then(|s| s.as_array())
                .cloned()
                .unwrap_or_default();
            let found = signals.iter().filter_map(|s| s.as_table()).find(|s| {
                s.get("runner").and_then(|r| r.as_str()) == Some(runner)
                    && holds(top, &files, runner, s)
            });
            let Some(kind) = found.and_then(|s| s.get("kind")?.as_str()) else {
                return Err(Fail::refused(
                    "pyramid: no kind of project detected; give --kind",
                ));
            };
            (kind.to_string(), "detected")
        }
    };
    let tolerance = match data.get("tolerance") {
        None => 5,
        Some(v) => v
            .as_integer()
            .filter(|n| (0..=100).contains(n))
            .ok_or_else(|| fault("tolerance: not a whole number from 0 to 100"))?,
    };
    let table = data
        .get("kind")
        .and_then(|k| k.get(&kind))
        .and_then(|k| k.as_table())
        .ok_or_else(|| fault(format!("no ranges for the kind {kind}")))?;
    if let Some(name) = table.keys().find(|k| !levels.contains(k)) {
        return Err(fault(format!("kind.{kind}.{name}: unknown level")));
    }
    let mut ranges = Vec::new();
    for level in levels {
        match table.get(level) {
            Some(value) => {
                let (low, high) = range_of(&kind, level, value)?;
                ranges.push((level.clone(), low, high));
            }
            None => ranges.push((level.clone(), 0, 100)),
        }
    }
    if ranges.iter().map(|r| r.1).sum::<i64>() > 100 {
        return Err(fault(format!("kind.{kind}: lows sum above 100")));
    }
    if ranges.iter().map(|r| r.2).sum::<i64>() < 100 {
        return Err(fault(format!("kind.{kind}: highs sum below 100")));
    }
    Ok(Proposal {
        kind,
        source,
        tolerance,
        ranges,
    })
}

/// The proposal for the permission dialog of `pyramid set`: kind, tolerance and ranges.
pub fn dialog_proposal(
    root: &Path,
    kind_option: Option<&str>,
) -> Result<stapel_core::dialog::SetProposal, String> {
    let junit = pyramid::runner_of(root).map_err(|f| f.message)? == "junit";
    let runner = if junit { "junit" } else { "cargo" };
    let kinds = test_kinds::load(root, runner).map_err(|f| f.message)?;
    let found = proposal(root, kind_option, &kinds.levels, runner).map_err(|f| f.message)?;
    Ok((found.kind, found.tolerance, found.ranges))
}

/// `stapel pyramid set [--kind K] --reason R`: writes the tolerance and the ranges of the proposal into
/// `.stapel/stapel.toml`, then appends the decision that names the target. Every check runs first.
pub fn set(kind_option: Option<&str>, reason: &str, grant: Option<&str>) -> Result<(), Fail> {
    if stapel_core::identity::in_agent_shell() && grant.is_none() {
        return Err(Fail::failed(crate::fail::AGENT_SHELL_SET));
    }
    let (root, _config) = crate::repo::open().map_err(Fail::failed)?;
    let junit = pyramid::runner_of(&root)? == "junit";
    let runner = if junit { "junit" } else { "cargo" };
    let kinds = test_kinds::load(&root, runner)?;
    let found = proposal(&root, kind_option, &kinds.levels, runner)?;
    let plan = stapel_core::records::plan_set(&root, reason, found.tolerance, &found.ranges)
        .map_err(Fail::refused)?;
    // Every check runs before the grant is used, so a refusal leaves the grant to expire.
    if let Some(token) = grant {
        stapel_core::grant::consume_with(
            &root,
            token,
            &stapel_core::dialog::set_facts(&plan),
            crate::fail::MISMATCH,
        )
        .map_err(Fail::failed)?;
    }
    stapel_core::safe_write::write(&root, &root.join(".stapel/stapel.toml"), &plan.file).map_err(|e| {
        if e.ends_with(" is a symbolic link") {
            Fail::refused(e)
        } else {
            Fail::refused(format!(".stapel/stapel.toml: {e}"))
        }
    })?;
    stapel_core::journal::append_all(
        &root.join(stapel_core::records::LEDGER),
        std::slice::from_ref(&plan.record.line),
    )
    .map_err(|e| {
        Fail::refused(format!(
            "{e}; .stapel/stapel.toml is written, record it: stapel ledger add --kind decision \
             --note \"pyramid target: {}: <reason>\" {}",
            plan.form, plan.key
        ))
    })?;
    say!(
        "recorded: pyramid target of {} ({}); commit .stapel/stapel.toml and .stapel/process-ledger.jsonl",
        plan.key,
        plan.form
    );
    Ok(())
}

/// `[pyramid] review_every`: a whole number from 1 to 1000, 10 when absent.
pub fn review_every(project: &toml::Table) -> Result<usize, Fail> {
    match project.get("pyramid").and_then(|p| p.get("review_every")) {
        None => Ok(10),
        Some(v) => v
            .as_integer()
            .filter(|n| (1..=1000).contains(n))
            .map(|n| n as usize)
            .ok_or_else(|| {
                Fail::refused("stapel.toml: pyramid.review_every: not a whole number from 1 to 1000")
            }),
    }
}

/// The refusal of `stapel next` for a bad `[pyramid] review_every`, read only when the project has a
/// target; a project table that cannot be read is no refusal here.
pub fn next_review_every(top: &Path) -> Result<(), Fail> {
    let Ok(Some(project)) = test_kinds::project_table(top) else {
        return Ok(());
    };
    let has_target = project
        .get("pyramid")
        .and_then(|p| p.get("target"))
        .is_some();
    if has_target {
        review_every(&project)?;
    }
    Ok(())
}

/// The closed tickets: the tickets of the `catches` records of the ledger, each once, in the order of
/// their first record.
pub fn closed_tickets(top: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(top.join(stapel_core::records::LEDGER)).unwrap_or_default();
    let mut keys: Vec<String> = Vec::new();
    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if value["kind"] != "catches" {
            continue;
        }
        if let Some(key) = value["ticket"].as_str() {
            if !keys.iter().any(|k| k == key) {
                keys.push(key.to_string());
            }
        }
    }
    keys
}

/// The newest closed ticket when the project is at a review point (STP-64): it has a target, and
/// either `review_every` tickets closed after the newest review decision, or a new flag holds (a flag
/// that did not hold at that decision) and at least one ticket closed after it. A project that cannot be read is at no review point.
pub fn review_point(top: &Path) -> Option<String> {
    let project = test_kinds::project_table(top).ok()??;
    project.get("pyramid").and_then(|p| p.get("target"))?;
    let every = review_every(&project).ok()?;
    let text = std::fs::read_to_string(top.join(stapel_core::records::LEDGER)).unwrap_or_default();
    let mut seen: Vec<String> = Vec::new();
    let mut since = 0usize;
    let mut at_decision: Option<Vec<String>> = None;
    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        match value["kind"].as_str() {
            Some("catches") => {
                if let Some(key) = value["ticket"].as_str() {
                    if !seen.iter().any(|k| k == key) {
                        seen.push(key.to_string());
                        since += 1;
                    }
                }
            }
            Some("decision") => {
                let note = value["note"].as_str().unwrap_or_default();
                if note.starts_with("pyramid reviewed: ") || note.starts_with("pyramid target: ") {
                    since = 0;
                    at_decision = Some(seen.clone());
                }
            }
            _ => {}
        }
    }
    let newest = seen.last()?.clone();
    if since == 0 {
        return None;
    }
    if since >= every {
        return Some(newest);
    }
    let runner = pyramid::runner_of(top).ok()?;
    let kinds = test_kinds::load(top, &runner).ok()?;
    let flags = flag_lines(top, &kinds).ok()?;
    // A flag that held at the newest review decision makes no review point (AC-26).
    let held: Vec<String> = match &at_decision {
        Some(closed) => flag_lines_at(top, &kinds, closed)
            .unwrap_or_default()
            .iter()
            .filter_map(|l| flag_identity(l))
            .collect(),
        None => Vec::new(),
    };
    flags
        .iter()
        .filter_map(|l| flag_identity(l))
        .any(|id| !held.contains(&id))
        .then_some(newest)
}

/// What a flag line is about, without its numbers: `no-level share`, `level L` or `departures from L`.
fn flag_identity(line: &str) -> Option<String> {
    let rest = line.strip_prefix("pyramid: flag: ")?;
    let words = if rest.starts_with("departures from") { 3 } else { 2 };
    Some(rest.split_whitespace().take(words).collect::<Vec<_>>().join(" "))
}

/// The counts of a closed ticket: the per-level counts in the order of `levels` and the count of tests
/// with no level, from the newest check record that has both; none when there is none.
fn counts_of_ticket(top: &Path, key: &str, levels: &[String]) -> Option<(Vec<i128>, i128)> {
    let path = stapel_core::tickets::tickets_dir(top).join(key).join("runs.jsonl");
    let text = std::fs::read_to_string(path).ok()?;
    text.lines().rev().find_map(|line| {
        let value: serde_json::Value = serde_json::from_str(line).ok()?;
        if value["kind"] != "check" {
            return None;
        }
        let counts = value["pyramid"]["counts"].as_object()?;
        let no_level = value["pyramid"]["no_level"].as_i64()?;
        let per = levels
            .iter()
            .map(|l| counts.get(l).and_then(|c| c.as_i64()).unwrap_or(0) as i128)
            .collect();
        Some((per, no_level as i128))
    })
}

/// Whether the range of `level` in `[pyramid.target]` starts at 0.
fn starts_at_zero(project: &toml::Table, level: &str) -> bool {
    project
        .get("pyramid")
        .and_then(|p| p.get("target"))
        .and_then(|t| t.get(level))
        .and_then(|r| r.as_array())
        .and_then(|a| a.first())
        .and_then(|v| v.as_integer())
        == Some(0)
}

/// The flag lines of the release and schedule suites (STP-64): only when the project has a target.
pub fn flag_lines(top: &Path, kinds: &test_kinds::Kinds) -> Result<Vec<String>, Fail> {
    flag_lines_at(top, kinds, &closed_tickets(top))
}

/// The flag lines as they stood when exactly the tickets `closed` were closed.
fn flag_lines_at(top: &Path, kinds: &test_kinds::Kinds, closed: &[String]) -> Result<Vec<String>, Fail> {
    if pyramid::read_target(top, kinds)?.is_none() {
        return Ok(Vec::new());
    }
    let project = test_kinds::project_table(top)?.unwrap_or_default();
    let every = review_every(&project)?;
    let named: Vec<String> = project
        .get("pyramid")
        .and_then(|p| p.get("target"))
        .and_then(|t| t.as_table())
        .map(|t| t.keys().cloned().collect())
        .unwrap_or_default();
    let window = &closed[closed.len().saturating_sub(every)..];
    let counted: Vec<(&String, (Vec<i128>, i128))> = window
        .iter()
        .filter_map(|k| counts_of_ticket(top, k, &kinds.levels).map(|c| (k, c)))
        .collect();
    let mut lines = Vec::new();
    if counted.len() < 2 {
        lines.push(format!(
            "pyramid: flags: {} of 2 closed tickets with counts",
            counted.len()
        ));
    } else {
        let k = counted.len();
        // The share of tests with no level as an exact fraction and as a percentage.
        let share = |c: &(Vec<i128>, i128)| -> (i128, i128) {
            let den = c.1 + c.0.iter().sum::<i128>();
            if den == 0 { (0, 1) } else { (c.1, den) }
        };
        let (oldest, newest) = (&counted[0].1, &counted[k - 1].1);
        let (a, b) = (share(oldest), share(newest));
        if b.0 * a.1 > a.0 * b.1 {
            lines.push(format!(
                "pyramid: flag: no-level share {:.1} to {:.1} over {k} tickets",
                100.0 * a.0 as f64 / a.1 as f64,
                100.0 * b.0 as f64 / b.1 as f64
            ));
        }
        for (at, level) in kinds.levels.iter().enumerate() {
            // A level whose range starts at 0 is optional: it has no level flag (AC-24).
            if named.contains(level) && !starts_at_zero(&project, level) && newest.0[at] <= oldest.0[at] {
                lines.push(format!(
                    "pyramid: flag: level {level} got no new test in {k} tickets"
                ));
            }
        }
    }
    let texts: Vec<(&String, String)> = window
        .iter()
        .map(|k| {
            let path = stapel_core::tickets::tickets_dir(top).join(k).join("ticket.md");
            (k, std::fs::read_to_string(path).unwrap_or_default())
        })
        .collect();
    for level in &kinds.levels {
        let found: Vec<String> = texts
            .iter()
            .filter_map(|(k, text)| {
                crate::plan_kinds::decision_reason(text, level).map(|r| format!("{k}: {r}"))
            })
            .collect();
        if found.len() >= 2 {
            lines.push(format!(
                "pyramid: flag: departures from {level} in {} tickets: {}",
                found.len(),
                found.join("; ")
            ));
        }
    }
    lines.push("pyramid: review the target with the person: stapel pyramid propose".to_string());
    Ok(lines)
}

/// `stapel pyramid propose [--kind K]`: prints the proposal and the command that writes it.
pub fn propose(kind_option: Option<&str>) -> Result<(), Fail> {
    let top = crate::index::toplevel()?;
    let junit = pyramid::runner_of(&top)? == "junit";
    let kinds = test_kinds::load(&top, if junit { "junit" } else { "cargo" })?;
    let found = proposal(
        &top,
        kind_option,
        &kinds.levels,
        if junit { "junit" } else { "cargo" },
    )?;
    let tests = pyramid::counted_tests(&top, junit, false)?;
    let counts = pyramid::counts_of(&kinds, &tests);
    let sum: i128 = counts.iter().sum();
    say!("kind: {} ({})", found.kind, found.source);
    say!("tolerance {}", found.tolerance);
    for ((level, low, high), count) in found.ranges.iter().zip(&counts) {
        let share = if sum == 0 {
            0.0
        } else {
            100.0 * *count as f64 / sum as f64
        };
        say!("propose {level} {low}-{high} share {share:.1}");
    }
    say!(
        "write it: stapel pyramid set --kind {} --reason \"<why this target fits>\"",
        found.kind
    );
    Ok(())
}
