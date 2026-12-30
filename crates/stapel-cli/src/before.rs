//! The before run of a Refactor ticket (STP-83 AC-13, AC-14): the suite at the Start commit, its
//! line and the verdict. `check.rs` starts the run; this file holds what is said about it.

use stapel_core::build_inputs::Bounds;
use stapel_core::steps::Step;
use std::path::Path;

/// What the before run found.
pub(crate) struct Before {
    outcome: String,
    detail: String,
    /// The Start commit; `None` when the ticket has none.
    sha: Option<String>,
    /// The Run name of each passing result of the run, one entry for each result.
    passing: Vec<String>,
    /// The counts of passed, failed and ignored tests.
    counts: (u64, u64, u64),
    /// The result was read from the kept file.
    cached: bool,
    /// A warning to print after the line.
    warning: Option<String>,
}

/// What one suite run gave: the outcome, the detail, and the Run names of its passing results.
pub(crate) struct Ran {
    pub(crate) outcome: String,
    pub(crate) detail: String,
    pub(crate) passing: Vec<String>,
    /// The counts of passed, failed and ignored tests.
    pub(crate) counts: (u64, u64, u64),
    /// The output reached its limit and was cut: the names are not all known.
    pub(crate) cut: bool,
    /// The result was read from the kept file; no suite ran.
    pub(crate) cached: bool,
    /// A warning for the check to print (the kept result could not be written).
    pub(crate) warning: Option<String>,
}

/// The file that keeps the before run at `start`: `<git common dir>/stapel/before/<start>`.
fn kept_path(root: &Path, start: &str) -> Option<std::path::PathBuf> {
    let common = stapel_core::steps::git_text(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .ok()?;
    Some(std::path::PathBuf::from(common.trim()).join("stapel/before").join(start))
}

/// The hash of the first line of a kept file: the key and the names.
fn kept_hash(key: &[&str], ignored: u64, names: &[String]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for part in key {
        h.update(part.as_bytes());
        h.update([0u8]);
    }
    h.update([1u8]);
    h.update(ignored.to_string().as_bytes());
    h.update([2u8]);
    for name in names {
        h.update(name.as_bytes());
        h.update([b'\n']);
    }
    crate::grammar::hex(&h.finalize())
}

/// The names and the number of ignored tests of a kept before run at `start` for `key`; `None`
/// when the file is missing, cut, changed, of the old form (no number), or made under another key.
pub(crate) fn read_kept(root: &Path, start: &str, key: &[&str]) -> Option<(Vec<String>, u64)> {
    let text = std::fs::read_to_string(kept_path(root, start)?).ok()?;
    if !text.ends_with('\n') {
        return None;
    }
    let mut lines = text.lines();
    let hash = lines.next()?;
    let ignored: u64 = lines.next()?.parse().ok()?;
    let names: Vec<String> = lines.map(str::to_string).collect();
    (hash == kept_hash(key, ignored, &names)).then_some((names, ignored))
}

/// Keeps the passing names and the number of ignored tests of a before run at `start` under `key`.
pub(crate) fn write_kept(
    root: &Path,
    start: &str,
    key: &[&str],
    names: &[String],
    ignored: u64,
) -> Result<(), String> {
    if names.iter().any(|n| n.contains('\n')) {
        return Ok(());
    }
    let path = kept_path(root, start).ok_or("no git directory")?;
    let folder = path.parent().ok_or("no folder")?;
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut text = format!("{}\n{ignored}\n", kept_hash(key, ignored, names));
    for name in names {
        text.push_str(name);
        text.push('\n');
    }
    crate::grammar::write_replacing(&path, text.as_bytes()).map_err(|e| e.message)
}

/// The Run name of a libtest name: the part after its last `::`; of a doc test the same part of its
/// item, without the line number.
pub(crate) fn run_name(name: &str) -> String {
    let item = match name.split_once(" - ") {
        Some((_, item)) => item.rsplit_once(" (line ").map_or(item, |(i, _)| i),
        None => name,
    };
    item.rsplit("::").next().unwrap_or(item).trim().to_string()
}

/// The Run name of each passing result of the libtest output `stdout`.
pub(crate) fn passing_names(stdout: &str) -> Vec<String> {
    stapel_core::runner::own_lines(stdout)
        .filter_map(crate::suites::result_line)
        .filter(|(_, result)| *result == "ok")
        .map(|(name, _)| run_name(name))
        .collect()
}

/// The Lost tests: each Run name with more passing results in `before` than in `after`, except the
/// `explained` ones: each explained test (one entry of `explained`) takes one result off the before
/// run of its name; sorted, each once.
pub(crate) fn lost(before: &[String], after: &[String], explained: &[String]) -> Vec<String> {
    use std::collections::HashMap;
    fn counts(names: &[String]) -> HashMap<&str, usize> {
        let mut map: HashMap<&str, usize> = HashMap::new();
        for n in names {
            *map.entry(n.as_str()).or_insert(0) += 1;
        }
        map
    }
    let (before_n, after_n, explained_n) = (counts(before), counts(after), counts(explained));
    let mut out: Vec<String> = before_n
        .iter()
        .filter(|(name, n)| {
            let left = n.saturating_sub(explained_n.get(*name).copied().unwrap_or(0));
            left > after_n.get(*name).copied().unwrap_or(0)
        })
        .map(|(name, _)| name.to_string())
        .collect();
    out.sort();
    out
}

/// The line that follows a passing before run: the Lost tests of the after run against it. The
/// second value says whether the check goes on.
pub(crate) fn lost_line(lost: &[String]) -> (String, bool) {
    if lost.is_empty() {
        ("lost tests: none".to_string(), true)
    } else {
        (format!("lost tests: {}", stapel_core::outcomes::named(lost)), false)
    }
}

/// Whether the steps hold a Refactor commit: only then a before run belongs to the check.
pub(crate) fn wanted(steps: &[Step]) -> bool {
    steps.iter().any(|s| s.refactors().next().is_some())
}

/// The Start commit of the ticket.
pub(crate) fn start(root: &Path, key: &str, at: &str, bounds: Bounds) -> Result<Option<String>, String> {
    stapel_core::refactor::start_commit(root, key, at, bounds)
}

/// The before run: nothing at the level `steps`, no run without a Start commit, else `suite` at
/// `start` gives the outcome and the detail.
pub(crate) fn run(
    start: Option<&str>,
    level: &str,
    suite: impl FnOnce(&str) -> Ran,
) -> Before {
    if level == "steps" {
        return Before {
            outcome: "skipped".into(),
            detail: "level steps".into(),
            sha: None,
            passing: Vec::new(),
            counts: (0, 0, 0),
            cached: false,
            warning: None,
        };
    }
    match start {
        None => Before {
            outcome: "unverified".into(),
            detail: "no start commit".into(),
            sha: None,
            passing: Vec::new(),
            counts: (0, 0, 0),
            cached: false,
            warning: None,
        },
        Some(sha) => {
            let ran = suite(sha);
            // A cut output does not hold every name: the run is not verified.
            let counts = if ran.cached {
                (ran.passing.len() as u64, 0, ran.counts.2)
            } else {
                ran.counts
            };
            let cached = ran.cached && !ran.cut;
            let (outcome, detail) = if ran.cut {
                ("unverified".to_string(), "the output was cut".to_string())
            } else if ran.cached {
                ("cached".to_string(), format!("{} passed", ran.passing.len()))
            } else {
                (ran.outcome, ran.detail)
            };
            Before {
                outcome,
                detail,
                sha: Some(sha.to_string()),
                passing: ran.passing,
                counts,
                cached,
                warning: ran.warning,
            }
        }
    }
}

impl Before {
    /// The line `suite before: <outcome>: <detail> at <sha>`.
    pub(crate) fn line(&self) -> String {
        match &self.sha {
            Some(sha) => format!(
                "suite before: {}: {} at {}",
                self.outcome,
                self.detail,
                crate::check::short(sha)
            ),
            None => format!("suite before: {}: {}", self.outcome, self.detail),
        }
    }

    /// Whether the run does not stop the check: it passed, or it was skipped at the level `steps`.
    pub(crate) fn passed(&self) -> bool {
        self.outcome == "pass" || self.outcome == "skipped" || self.outcome == "cached"
    }

    /// Whether the before run was made (or kept) and passed: only then the Lost tests are compared.
    pub(crate) fn compares(&self) -> bool {
        self.outcome == "pass" || self.outcome == "cached"
    }

    /// The field `before` of the check record (STP-83 AC-20).
    pub(crate) fn json(&self) -> serde_json::Value {
        let mut value = serde_json::json!({
            "outcome": self.outcome,
            "passed": self.counts.0,
            "failed": self.counts.1,
            "ignored": self.counts.2,
            "cached": self.cached,
        });
        value["commit"] = serde_json::json!(self.sha);
        value
    }

    /// The warning to print after the line, if any.
    pub(crate) fn warning(&self) -> Option<&str> {
        self.warning.as_deref()
    }

    /// The Start commit of the before run, when there is one.
    pub(crate) fn start_sha(&self) -> Option<&str> {
        self.sha.as_deref()
    }

    /// The Run names of the passing results of the before run.
    pub(crate) fn passing(&self) -> &[String] {
        &self.passing
    }

    /// The line that follows a before run that did not pass: no comparison is made.
    pub(crate) fn not_compared(&self) -> Option<&'static str> {
        (!self.passed()).then_some("lost tests: not compared")
    }
}
