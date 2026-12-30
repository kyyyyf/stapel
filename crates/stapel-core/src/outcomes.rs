//! Outcomes of a step that come from git history alone (STP-4 AC-2), in their order:
//! `unpaired`, `duplicate`, `no-tests`, `red-changes-code`, `tests-changed`; and the notes
//! `superseded by <label>` and `retired by <label>`.

use crate::build_inputs::{base_merge_parent, merge_base_had, same_as_parent, target_files};
use crate::includes::Includes;
use crate::steps::{
    Change, Marker, Step, StepCommit, TestId, changes, git, git_text, parent, show,
};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

/// The runner whose rules judge a step (STP-28): cargo, or junit with the test globs.
#[derive(Debug, Clone, Copy)]
pub enum Mode<'a> {
    Cargo,
    Junit(&'a [String]),
}

impl Mode<'_> {
    /// The runner of this mode: the thin cover of `ProjectRunner` until `Mode` goes.
    pub fn runner(&self) -> Box<dyn crate::runners::ProjectRunner> {
        match self {
            Mode::Cargo => Box::new(crate::runners::cargo::Cargo::new(crate::runners::cargo::NAME)),
            Mode::Junit(globs) => Box::new(crate::runners::junit::Junit::of_globs(
                globs.to_vec(),
                Vec::new(),
            )),
        }
    }
}

/// At most this many paths or names are named in one reason.
pub const MAX_NAMED: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub kind: &'static str,
    pub by: String,
    /// A step test or a protected path.
    pub what: String,
}

#[derive(Debug, Clone)]
pub struct Analysis {
    pub label: String,
    pub red: Option<StepCommit>,
    pub green: Option<StepCommit>,
    pub tests: Vec<TestId>,
    /// The outcome from history alone, with its reason; `None` when the tests must run.
    pub fixed: Option<(String, String)>,
    /// The label of another step's RED that lies between this step's RED and GREEN (STP-6 AC-12):
    /// the step reads `unverified: interleaved: <label>` unless a build-input outcome comes first.
    pub interleaved: Option<String>,
    pub notes: Vec<Note>,
    /// Step tests that still run: not retired.
    pub to_run: Vec<TestId>,
    /// The full id of the commit that made the fixed outcome, or of the `interleaved` RED
    /// (STP-14). `None` for a passing outcome and for a RED with no step commit after it.
    pub fault: Option<String>,
    /// STP-37 AC-10: the test files in which a history commit changed a step test, each with the
    /// newest such commit; the RED run takes the step's tests from that file. A history commit that
    /// also changes the file outside the step's tests is not listed: it excuses nothing there.
    pub red_files: Vec<(String, String)>,
}

/// What a RED commit's own changes say: its step tests, its parent and its changes, and
/// `no-tests` or `red-changes-code` when they fail it.
struct RedVerdict {
    tests: Vec<TestId>,
    base: String,
    changed: Vec<Change>,
    fixed: Option<(String, String)>,
}

/// Judges a RED by its changes (STP-4 AC-2, STP-6 AC-5). `later_greens` are the GREEN commits of
/// the ticket after the RED; a file that a source file includes at the RED, its parent, one of
/// them or `head` counts as code.
fn judge_red(
    files: &mut Files,
    includes: &mut Includes,
    red: &str,
    head: &str,
    later_greens: Vec<String>,
    mode: Mode,
) -> Result<RedVerdict, String> {
    let root = files.root;
    let runner = mode.runner();
    let tests = runner.step_tests(root, red)?;
    if tests.is_empty() {
        return Ok(RedVerdict {
            tests,
            base: String::new(),
            changed: Vec::new(),
            fixed: Some((
                "no-tests".into(),
                "the RED commit adds or changes no test".into(),
            )),
        });
    }
    let base = parent(root, red);
    let changed = changes(root, red)?;
    let code = runner.red_code(files, includes, red, &base, head, later_greens, &changed)?;
    let fixed = (!code.is_empty()).then(|| ("red-changes-code".to_string(), named(&code)));
    Ok(RedVerdict {
        tests,
        base,
        changed,
        fixed,
    })
}

/// `no-tests` or `red-changes-code` for a RED with no step commit after it (STP-14 AC-18), by the
/// same code as a paired step's RED; `None` when the RED is correct.
pub fn open_red(
    root: &Path,
    red: &str,
    head: &str,
    mode: Mode,
) -> Result<Option<(String, String)>, String> {
    let mut files = Files::new(root);
    let mut includes = Includes::new(root);
    Ok(judge_red(&mut files, &mut includes, red, head, Vec::new(), mode)?.fixed)
}

/// Contents of files at commits, read once.
pub struct Files<'a> {
    pub(crate) root: &'a Path,
    cache: HashMap<(String, String), Option<String>>,
    /// The files that the manifests of a commit name, per commit (STP-13 AC-8).
    named: HashMap<String, Option<HashSet<String>>>,
}

impl<'a> Files<'a> {
    pub(crate) fn new(root: &'a Path) -> Files<'a> {
        Files {
            root,
            cache: HashMap::new(),
            named: HashMap::new(),
        }
    }

    pub(crate) fn get(&mut self, commit: &str, path: &str) -> Option<String> {
        let key = (commit.to_string(), path.to_string());
        if let Some(v) = self.cache.get(&key) {
            return v.clone();
        }
        let v = show(self.root, commit, path);
        self.cache.insert(key, v.clone());
        v
    }

    /// The files named by `build` and target `path` keys of every manifest at a commit; `None` when
    /// the listing or a manifest cannot be read: the caller counts the commit as code (D4-1).
    pub(crate) fn named_files(&mut self, commit: &str) -> Option<&HashSet<String>> {
        if !self.named.contains_key(commit) {
            let set = self.read_named(commit);
            self.named.insert(commit.to_string(), set);
        }
        self.named[commit].as_ref()
    }

    fn read_named(&mut self, commit: &str) -> Option<HashSet<String>> {
        let mut set = HashSet::new();
        let listed = crate::git_read::tree_listing(self.root, commit, true).ok()?;
        for path in listed.split(|b| *b == 0) {
            let path = String::from_utf8_lossy(path).into_owned();
            if path.rsplit('/').next() == Some("Cargo.toml") {
                set.extend(target_files(&path, &self.get(commit, &path)?));
            }
        }
        Some(set)
    }
}

pub fn named(items: &[String]) -> String {
    let mut text = items
        .iter()
        .take(MAX_NAMED)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if items.len() > MAX_NAMED {
        text.push_str(&format!(" and {} more", items.len() - MAX_NAMED));
    }
    text
}

pub fn under_tests(path: &str) -> bool {
    crate::runners::cargo::under_tests(path)
}

pub use crate::runners::cargo::red_changes_code;

/// A part of a step's protected content.
#[derive(Debug, Clone)]
pub enum Unit {
    Test(TestId),
    /// A test file's text without its tests.
    Rest(String),
    /// Any other file, byte for byte.
    File(String),
}

impl Unit {
    fn path(&self) -> String {
        match self {
            Unit::Test(t) => t.path(),
            Unit::Rest(p) | Unit::File(p) => p.clone(),
        }
    }
    fn name(&self) -> String {
        match self {
            Unit::Test(t) => t.to_string(),
            Unit::Rest(p) | Unit::File(p) => p.clone(),
        }
    }
    fn value(
        &self,
        files: &mut Files,
        commit: &str,
        runner: &dyn crate::runners::ProjectRunner,
    ) -> Option<String> {
        let src = files.get(commit, &self.path())?;
        match self {
            Unit::Test(t) => runner.test_text(&src, &t.name),
            Unit::Rest(_) => Some(runner.rest_text(&src)),
            Unit::File(_) => Some(src),
        }
    }
}

/// Commits after `from` up to `head` on the first-parent history that touch `path`, oldest first.
/// Fields are split on NUL, which a commit message cannot hold; the path is given literally.
fn touching(
    root: &Path,
    from: &str,
    head: &str,
    path: &str,
) -> Result<Vec<(String, String)>, String> {
    if let Some(found) = crate::git_read::touching(root, from, head, path) {
        return Ok(found);
    }
    let raw = git(
        root,
        &[
            "log",
            "-z",
            "--first-parent",
            "--reverse",
            "--format=%H%x00%B",
            &format!("{from}..{head}"),
            "--",
            &format!(":(literal){path}"),
        ],
    )?;
    let fields: Vec<String> = raw
        .split(|b| *b == 0)
        .map(|f| String::from_utf8_lossy(f).into_owned())
        .collect();
    Ok(fields
        .chunks(2)
        .filter(|c| c.len() == 2 && !c[0].is_empty())
        .map(|c| (c[0].trim_start_matches('\n').to_string(), c[1].clone()))
        .collect())
}

pub fn analyse(
    root: &Path,
    key: &str,
    head: &str,
    steps: &[Step],
) -> Result<Vec<Analysis>, String> {
    analyse_in(root, key, head, steps, None, None, Mode::Cargo)
}

/// `analyse` under a runner. Under junit the protected content is each step test call, the rest of
/// each test file the RED changed and its other changed files that match a test glob.
pub fn analyse_in(
    root: &Path,
    key: &str,
    head: &str,
    steps: &[Step],
    base: Option<&str>,
    base_branch: Option<&str>,
    mode: Mode,
) -> Result<Vec<Analysis>, String> {
    let mut files = Files::new(root);
    let mut includes = Includes::new(root);
    let runner = mode.runner();
    let marks = crate::refactor::marks_of(root, key).unwrap_or_default();
    // Every step commit of the ticket by sha: its label and marker.
    let mut by_sha: BTreeMap<String, (String, Marker)> = BTreeMap::new();
    let mut position: BTreeMap<String, usize> = BTreeMap::new();
    let mut all: Vec<&StepCommit> = steps.iter().flat_map(|s| s.commits.iter()).collect();
    all.sort_by_key(|c| c.sha.clone());
    for c in &all {
        by_sha.insert(c.sha.clone(), (c.label.clone(), c.marker));
    }
    let order = git_text(
        root,
        &[
            "rev-list",
            "--first-parent",
            "--reverse",
            &crate::steps::walk_range(base, head),
        ],
    )?;
    for (i, sha) in order.lines().enumerate() {
        position.insert(sha.to_string(), i);
    }
    let pos_of = |sha: &str| position.get(sha).copied().unwrap_or(usize::MAX);
    let pos = |c: &StepCommit| pos_of(&c.sha);

    let mut out = Vec::new();
    for step in steps {
        let reds: Vec<&StepCommit> = step.reds().collect();
        let greens: Vec<&StepCommit> = step.greens().collect();
        let mut a = Analysis {
            label: step.label.clone(),
            red: reds.first().map(|c| (*c).clone()),
            green: greens.first().map(|c| (*c).clone()),
            tests: Vec::new(),
            fixed: None,
            interleaved: None,
            notes: Vec::new(),
            to_run: Vec::new(),
            fault: None,
            red_files: Vec::new(),
        };
        let fix = |a: &mut Analysis, o: &str, r: String| a.fixed = Some((o.to_string(), r));
        // STP-83: a step with Refactor commits has no RED and GREEN to pair.
        let refactors: Vec<&StepCommit> = step.refactors().collect();
        if let Some(first) = refactors.first() {
            a.fault = Some(first.sha.clone());
            if !reds.is_empty() || !greens.is_empty() {
                // The fault is the first commit that makes the mix: the first commit of the
                // other sort after the first commit of its own sort.
                let mut ordered: Vec<&StepCommit> = step.commits.iter().collect();
                ordered.sort_by_key(|c| pos(c));
                let (mut seen_refactor, mut seen_other) = (false, false);
                for c in ordered {
                    if c.marker == Marker::Refactor {
                        seen_refactor = true;
                    } else {
                        seen_other = true;
                    }
                    if seen_refactor && seen_other {
                        a.fault = Some(c.sha.clone());
                        break;
                    }
                }
                fix(
                    &mut a,
                    "mixed",
                    format!(
                        "{} refactor, {} RED and {} GREEN commits",
                        refactors.len(),
                        reds.len(),
                        greens.len()
                    ),
                );
            } else if marks.contains(&step.label) {
                fix(&mut a, "refactor", String::new());
                a.fault = None;
            } else {
                fix(
                    &mut a,
                    "not-refactor",
                    format!("the Plan does not mark {} with Refactor:", step.label),
                );
            }
            out.push(a);
            continue;
        }
        if reds.is_empty() || greens.is_empty() || pos(greens[0]) < pos(reds[0]) {
            let (reason, fault) = if reds.is_empty() {
                ("no RED commit", Some(greens[0].sha.clone()))
            } else if greens.is_empty() {
                // The first step commit of the ticket after the RED; none for an open RED.
                let after = all
                    .iter()
                    .filter(|c| pos(c) > pos(reds[0]))
                    .min_by_key(|c| pos(c))
                    .map(|c| c.sha.clone());
                ("no GREEN commit", after)
            } else {
                (
                    "the GREEN commit comes before the RED commit",
                    Some(reds[0].sha.clone()),
                )
            };
            fix(&mut a, "unpaired", reason.into());
            a.fault = fault;
            out.push(a);
            continue;
        }
        if reds.len() > 1 || greens.len() > 1 {
            fix(
                &mut a,
                "duplicate",
                format!("{} RED and {} GREEN commits", reds.len(), greens.len()),
            );
            a.fault = [reds.get(1), greens.get(1)]
                .into_iter()
                .flatten()
                .min_by_key(|c| pos(c))
                .map(|c| c.sha.clone());
            out.push(a);
            continue;
        }
        let red = reds[0].sha.clone();
        let later_greens = all
            .iter()
            .filter(|c| c.marker == Marker::Green && pos(c) > pos(reds[0]))
            .map(|c| c.sha.clone())
            .collect();
        let verdict = judge_red(&mut files, &mut includes, &red, head, later_greens, mode)?;
        a.tests = verdict.tests;
        if let Some(fixed) = verdict.fixed {
            a.fixed = Some(fixed);
            a.fault = Some(red);
            out.push(a);
            continue;
        }
        let (base, changed) = (verdict.base, verdict.changed);

        // Protected content: the step tests and the other test files the RED changed.
        let mut units: Vec<Unit> = a.tests.iter().cloned().map(Unit::Test).collect();
        let by_value = runner.files_by_value();
        runner.protected_units(&mut files, &red, head, &base, &changed, &a.tests, &mut units)?;
        let mut changed_units = Vec::new();
        // The commits where the walk of a changed unit stopped.
        let mut stops: Vec<String> = Vec::new();
        let mut retired = Vec::new();
        for unit in &units {
            let mut current = unit.value(&mut files, &red, &*runner);
            let at_head = unit.value(&mut files, head, &*runner);
            for (sha, message) in touching(root, &red, head, &unit.path())? {
                let value = unit.value(&mut files, &sha, &*runner);
                if value == current {
                    continue;
                }
                // STP-30 AC-1: a Base merge whose value equals its second parent's brings no
                // change; later commits are compared with the value at the merge (AC-16).
                // A unit absent at the merge takes the deletion path below. Under cargo a file
                // unit is Equal by content and mode; under junit, as any other unit, by its value.
                // A file unit absent at the merge and at the second parent is Equal as well, when
                // the merge base of the two parents had it (the base branch deleted it).
                if (value.is_some() || matches!(unit, Unit::File(_)))
                    && let Some(second) = base_merge_parent(root, &sha, base_branch)
                    && match unit {
                        Unit::File(_) if value.is_none() => {
                            unit.value(&mut files, &second, &*runner).is_none()
                                && merge_base_had(root, &sha, &second, &unit.path())
                        }
                        Unit::File(p) if !by_value => same_as_parent(root, &sha, &second, p),
                        _ => value == unit.value(&mut files, &second, &*runner),
                    }
                {
                    current = value;
                    continue;
                }
                let step_of = by_sha.get(&sha);
                let label = step_of
                    .map(|(l, _)| l.clone())
                    .unwrap_or_else(|| sha[..7.min(sha.len())].to_string());
                if value.is_none() {
                    // A deletion by a commit of the ticket with `spec change:` retires a test that
                    // stays gone; otherwise the walk goes on, so a later re-add is compared with
                    // the protected text.
                    let of_ticket = message.starts_with(&format!("{key} "))
                        || message.starts_with(&format!("{key}:"));
                    if let Unit::Test(t) = unit
                        && at_head.is_none()
                        && of_ticket
                        && message.contains("spec change:")
                    {
                        a.notes.push(Note {
                            kind: "retired by",
                            by: label,
                            what: t.to_string(),
                        });
                        retired.push(t.clone());
                        break;
                    }
                    if at_head.is_none() {
                        // STP-28 AC-42: under junit a protected file that is gone is changed.
                        if by_value && matches!(unit, Unit::File(_)) && current.is_some() {
                            changed_units.push(unit.name());
                            stops.push(sha.clone());
                        }
                        break;
                    }
                    continue;
                }
                match step_of {
                    Some((l, Marker::Red)) => {
                        a.notes.push(Note {
                            kind: "superseded by",
                            by: l.clone(),
                            what: unit.name(),
                        });
                        current = value;
                    }
                    // STP-37 AC-9: a history commit may change a protected test; its text is the
                    // protected text from here on.
                    // A history commit that also changes the rest of the test file (a helper, an
                    // import) excuses nothing in that file.
                    _ if matches!(unit, Unit::Test(_))
                        && crate::steps::history_reason(&message).is_some()
                        && !runner.changes_outside_tests(&mut files, &sha, &unit.path()) =>
                    {
                        let note = Note {
                            kind: "history by",
                            by: label,
                            what: crate::steps::history_reason(&message).unwrap_or_default(),
                        };
                        if !a.notes.contains(&note) {
                            a.notes.push(note);
                        }
                        let path = unit.path();
                        match a.red_files.iter_mut().find(|(p, _)| *p == path) {
                            Some(old) if pos_of(&old.1) > pos_of(&sha) => {}
                            Some(old) => old.1 = sha.clone(),
                            None => a.red_files.push((path, sha.clone())),
                        }
                        current = value;
                    }
                    _ => {
                        if at_head.is_some() {
                            changed_units.push(unit.name());
                            stops.push(sha.clone());
                        }
                        break;
                    }
                }
            }
        }
        if !changed_units.is_empty() {
            changed_units.sort();
            changed_units.dedup();
            fix(&mut a, "tests-changed", named(&changed_units));
            a.fault = stops.into_iter().min_by_key(|s| pos_of(s));
            out.push(a);
            continue;
        }
        let own = pos(greens[0]);
        let inside = all
            .iter()
            .filter(|c| c.marker == Marker::Red && pos(c) > pos(reds[0]) && pos(c) < own)
            .min_by_key(|c| pos(c));
        a.interleaved = inside.map(|c| c.label.clone());
        a.fault = inside.map(|c| c.sha.clone());
        a.to_run = a
            .tests
            .iter()
            .filter(|t| !retired.contains(t))
            .cloned()
            .collect();
        if a.to_run.is_empty() {
            fix(
                &mut a,
                "retired",
                "every step test was retired by a spec change".into(),
            );
            a.fault = None;
        }
        out.push(a);
    }
    Ok(out)
}

/// The outcome of a step that needs no cargo run (STP-14), in the full check's order: the fixed
/// outcome; else `unverified: <blocked>` when a build input blocks the run; else
/// `unverified: interleaved: <label>`. `None` when the step's tests must run.
pub fn history_outcome(a: &Analysis, blocked: Option<&str>) -> Option<(String, String)> {
    if let Some(fixed) = &a.fixed {
        return Some(fixed.clone());
    }
    if let Some(why) = blocked {
        return Some(("unverified".into(), why.to_string()));
    }
    a.interleaved
        .as_ref()
        .map(|label| ("unverified".into(), format!("interleaved: {label}")))
}

/// Whether an outcome counts as passing.
pub fn passing(outcome: &str) -> bool {
    outcome == "pass" || outcome == "retired" || outcome == "cached" || outcome == "refactor"
}
