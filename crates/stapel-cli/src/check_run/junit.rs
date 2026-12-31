//! The runs of a check under the `junit` runner: the Per-file runs of the step tests, the suite run,
//! the Node pin and the link of `node_modules`.

use super::CheckRun;
use crate::check::{At, MAX_FAILING, Runner, Suite, short};
use stapel_core::build_inputs::BuildInputs;
use stapel_core::check_record::CheckRecord;
use stapel_core::junit::{
    MAX_REPORT, OVER_SIZE, Outcome as CaseOutcome, read_open_report, read_report,
};
use stapel_core::outcomes::Analysis;
use stapel_core::runner::{TestState, run_program};
use stapel_core::steps::TestId;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The `junit` runner of a check; `command` and `report` are its `[check]` keys.
pub(crate) struct JunitCheck {
    pub(crate) command: String,
    pub(crate) report: String,
}

impl CheckRun for JunitCheck {
    fn record(&self, record: &mut CheckRecord, _facts: &super::RecordFacts<'_>) {
        record.runner("junit");
    }

    fn header(&self, _copy_secs: u64, _clean_secs: u64, _slot_wait: u64) {}

    fn tool_line(&self) {}

    fn toolchain(&self) -> String {
        self.command.clone()
    }

    fn find_program(&self, _key: Option<&str>, _root: &Path) -> Result<PathBuf, String> {
        // Under junit no cargo is found or checked.
        Ok(PathBuf::new())
    }

    fn clean(&self, _folder: &Path) -> Result<(), String> {
        Ok(())
    }

    fn start(
        &self,
        _wt: &stapel_core::worktree::Worktree,
        _cargo: &Path,
        _target: &Path,
        _timeout: Duration,
        _changed: Option<String>,
    ) -> Result<Option<String>, String> {
        Ok(None)
    }

    fn pin(&self, r: &Runner<'_>) -> Result<(), String> {
        // A Node pin of the checked commit is compared with `node --version` (STP-37 AC-6, AC-7).
        let Some((file, pin, numbers)) = node_pin(r.root, r.head)? else {
            return Ok(());
        };
        let run = r.left().and_then(|left| {
            run_program(
                Path::new("node"),
                &r.wt.path,
                &["--version".to_string()],
                &[],
                left,
            )
        });
        let version = match run {
            Ok(run) if run.timed_out => Err(r.limit_reason()),
            Ok(run) if run.exit == Some(0) => node_version_of(&run.output)
                .ok_or_else(|| format!("no version in the output: {}", run.output.trim())),
            Ok(run) => Err(format!("exit {:?}: {}", run.exit, run.output.trim())),
            Err(e) => Err(e),
        };
        match version {
            Err(e) => Err(format!("node --version failed: {e}")),
            Ok((version, have)) => {
                if have[..numbers.len()] != numbers[..] {
                    return Err(format!(
                        "node {version} does not match the pin {pin} in {file}"
                    ));
                }
                say!("node: {version} (pin {pin} in {file})");
                Ok(())
            }
        }
    }

    fn blocked(
        &self,
        r: &Runner<'_>,
        a: &Analysis,
        inputs: &BuildInputs,
        walk: &[String],
    ) -> Option<String> {
        // Under junit a change blocks the steps whose GREEN is at or after it (AC-24).
        r.rules
            .blocking_change(a, inputs, walk)
            .map(crate::check::changed_reason)
    }

    fn ticket_suite(&self) -> bool {
        false
    }

    fn prepare(&self, r: &Runner<'_>) -> Result<(), String> {
        r.wt.checkout(r.head).and_then(|()| self.link_modules(r))
    }

    fn env(&self, _target: &Path) -> Vec<(&'static str, String)> {
        Vec::new()
    }

    fn before_command(&self, _r: &Runner<'_>) -> String {
        format!("{} {}", self.command, self.report)
    }

    /// Runs `tests` at `commit` (STP-28 AC-10, AC-11): one Per-file run per test file in the
    /// checked-out copy, with the working tree's `node_modules` linked in and the old report
    /// removed; each test takes the state of its one test case.
    fn steps(
        &self,
        r: &Runner<'_>,
        _stage: &str,
        commit: &str,
        tests: &[TestId],
        _at_red: bool,
    ) -> At {
        self.link_modules(r)?;
        let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for t in tests {
            groups
                .entry(t.file.clone())
                .or_default()
                .push(t.name.clone());
        }
        let words: Vec<&str> = self.command.split(' ').filter(|w| !w.is_empty()).collect();
        let Some((program, rest)) = words.split_first() else {
            return Err("check.command is empty".into());
        };
        let at = short(commit);
        let mut out = BTreeMap::new();
        for (file, names) in groups {
            let report = r.wt.path.join(&self.report);
            match std::fs::remove_file(&report) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("{}: {e}", self.report)),
            }
            let args: Vec<String> = rest
                .iter()
                .map(|w| {
                    if *w == "{file}" {
                        file.clone()
                    } else {
                        w.to_string()
                    }
                })
                .collect();
            let left = r.left()?;
            let run = run_program(
                &script_path(r, program),
                &r.wt.path,
                &args,
                &[("JEST_JUNIT_REPORT_TEST_SUITE_ERRORS", "true")],
                left,
            )?;
            if run.timed_out {
                return Err(r.limit_reason());
            }
            let Some(code) = run.exit else {
                return Err(format!("the run of {file} ended by a signal (at {at})"));
            };
            let bytes = read_report_file(&report, &self.report, &file)
                .map_err(|e| format!("{e} (at {at})"))?;
            let suites =
                read_report(&bytes).map_err(|e| format!("report of {file}: {e} (at {at})"))?;
            if suites.len() != 1 {
                return Err(if suites.is_empty() {
                    format!("the report of {file} holds no test suite (at {at})")
                } else {
                    format!(
                        "the report of {file} holds {} test suites (at {at})",
                        suites.len()
                    )
                });
            }
            let failed = suites[0]
                .cases
                .iter()
                .filter(|c| c.outcome == CaseOutcome::Failed)
                .count();
            if (code == 0) != (failed == 0) {
                return Err(format!(
                    "exit code {code} with {failed} failed test case{} in the report of {file} (at {at})",
                    if failed == 1 { "" } else { "s" }
                ));
            }
            // A file that does not load: every case has the classname jest gives a failed suite.
            let cases = &suites[0].cases;
            if !cases.is_empty()
                && cases
                    .iter()
                    .all(|c| c.classname == "Test suite failed to run")
            {
                for name in names {
                    out.insert(
                        TestId {
                            dir: String::new(),
                            file: file.clone(),
                            name,
                        },
                        TestState::Compile,
                    );
                }
                continue;
            }
            for name in names {
                let cases: Vec<_> = suites
                    .iter()
                    .flat_map(|s| s.cases.iter())
                    .filter(|c| c.name.trim() == name.trim())
                    .collect();
                let [case] = cases.as_slice() else {
                    return Err(format!(
                        "{} test cases named {name} in the report of {file} (at {at})",
                        cases.len()
                    ));
                };
                let state = match case.outcome {
                    CaseOutcome::Failed => TestState::Failed,
                    CaseOutcome::Skipped => TestState::Ignored,
                    CaseOutcome::Passed => TestState::Passed,
                };
                out.insert(
                    TestId {
                        dir: String::new(),
                        file: file.clone(),
                        name,
                    },
                    state,
                );
            }
        }
        Ok(out)
    }

    /// The whole suite at HEAD (STP-28 AC-26, AC-34): the old report removed, `command` run once
    /// with only the word `{file}` left out, every test suite of the report summed.
    fn suite(
        &self,
        r: &Runner<'_>,
        commit: &str,
        _skip: &[String],
        _chosen: Option<&[String]>,
    ) -> Suite {
        let unverified = |reason: String| Suite {
            outcome: "unverified".into(),
            detail: reason,
            counts: (0, 0, 0),
            failing: Vec::new(),
            failing_more: 0,
        };
        if let Err(e) = r.wt.checkout(commit) {
            return unverified(e);
        }
        if let Err(e) = self.link_modules(r) {
            return unverified(e);
        }
        let report = r.wt.path.join(&self.report);
        match std::fs::remove_file(&report) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return unverified(format!("{}: {e}", self.report)),
        }
        let words: Vec<&str> = self
            .command
            .split(' ')
            .filter(|w| !w.is_empty() && *w != "{file}")
            .collect();
        let Some((program, rest)) = words.split_first() else {
            return unverified("check.command is empty".into());
        };
        let args: Vec<String> = rest.iter().map(|w| w.to_string()).collect();
        let left = match r.left() {
            Ok(l) => l,
            Err(e) => return unverified(e),
        };
        let run = match run_program(
            &script_path(r, program),
            &r.wt.path,
            &args,
            &[("JEST_JUNIT_REPORT_TEST_SUITE_ERRORS", "true")],
            left,
        ) {
            Ok(x) => x,
            Err(e) => return unverified(e),
        };
        if run.timed_out {
            return unverified(r.limit_reason());
        }
        let Some(code) = run.exit else {
            return unverified("the suite run ended by a signal".into());
        };
        let bytes = match read_report_file(&report, &self.report, "the suite") {
            Ok(b) => b,
            Err(e) => return unverified(e),
        };
        let suites = match read_report(&bytes) {
            Ok(s) => s,
            Err(e) => return unverified(format!("report of the suite: {e}")),
        };
        *r.run_names.borrow_mut() = (
            suites
                .iter()
                .flat_map(|s| s.cases.iter())
                .filter(|c| c.outcome == CaseOutcome::Passed)
                .map(|c| c.name.trim().to_string())
                .collect(),
            false,
        );
        let (mut p, mut f, mut i) = (0u64, 0u64, 0u64);
        for case in suites.iter().flat_map(|s| s.cases.iter()) {
            match case.outcome {
                CaseOutcome::Passed => p += 1,
                CaseOutcome::Failed => f += 1,
                CaseOutcome::Skipped => i += 1,
            }
        }
        let detail = format!("{p} passed, {f} failed, {i} ignored");
        let outcome = if code == 0 && f == 0 && p + i > 0 {
            "pass"
        } else {
            "fail"
        };
        let mut failing: Vec<String> = Vec::new();
        for suite in &suites {
            for case in suite.cases.iter().filter(|c| c.outcome == CaseOutcome::Failed) {
                let name = format!("{} {}", suite.name, case.name.trim());
                if !failing.contains(&name) {
                    failing.push(name);
                }
            }
        }
        let failing_more = failing.len().saturating_sub(MAX_FAILING);
        failing.truncate(MAX_FAILING);
        Suite {
            outcome: outcome.into(),
            detail,
            counts: (p, f, i),
            failing,
            failing_more,
        }
    }

    fn indexed_tests(
        &self,
        top: &Path,
        store: bool,
    ) -> Result<(Vec<crate::index::FoundTest>, Vec<crate::index::MarkComment>), crate::fail::Fail>
    {
        crate::index::script_tests(top, store)
    }

    fn counted_tests(
        &self,
        top: &Path,
        store: bool,
    ) -> Result<Vec<crate::index::FoundTest>, crate::fail::Fail> {
        crate::index::script_tests(top, store)
            .and_then(|(found, _)| super::junit_pyramid::with_report(top, found))
            .map(|(tests, _)| tests)
    }

    fn add_report_cases(
        &self,
        top: &Path,
        kinds: &crate::test_kinds::Kinds,
        tests: Vec<crate::index::FoundTest>,
        runs: Option<&mut crate::pyramid::Runs>,
    ) -> Result<Vec<crate::index::FoundTest>, crate::fail::Fail> {
        let (merged, cases) = super::junit_pyramid::with_report(top, tests)?;
        if let Some(runs) = runs {
            super::junit_pyramid::case_runs(kinds, &merged, &cases, runs);
        }
        Ok(merged)
    }

    fn limit_opens_every_kind(&self) -> bool {
        true
    }

    fn timed_runs(
        &self,
        top: &Path,
        check: &stapel_core::config::Check,
        _kinds: &crate::test_kinds::Kinds,
        _tests: &[crate::index::FoundTest],
    ) -> Result<crate::pyramid::Runs, crate::fail::Fail> {
        // One slot for the command; no cargo runs.
        let lock = crate::cargo::take("stapel pyramid --time").map_err(crate::fail::Fail::refused)?;
        let deadline =
            std::time::Instant::now() + std::time::Duration::from_secs(check.timeout_secs);
        super::junit_pyramid::run_junit(top, check, &lock, deadline)
    }
}

impl JunitCheck {
    /// Links the working tree's `node_modules` into the check copy (STP-28 AC-23).
    fn link_modules(&self, r: &Runner<'_>) -> Result<(), String> {
        let modules = r.root.join("node_modules");
        if !modules.exists() {
            return Err("node_modules is missing in the working tree".into());
        }
        let modules = std::path::absolute(&modules).map_err(|e| format!("node_modules: {e}"))?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(&modules, r.wt.path.join("node_modules"))
            .map_err(|e| format!("node_modules: {e}"))?;
        Ok(())
    }
}

/// The part of the absolute `word` below `root`, when it has no `.`, `..` or empty part (STP-30 AC-6).
fn script_under<'a>(root: &Path, word: &'a str) -> Option<&'a str> {
    let rel = word
        .strip_prefix(root.to_str()?.trim_end_matches('/'))?
        .strip_prefix('/')?;
    rel.split('/')
        .all(|p| !p.is_empty() && p != "." && p != "..")
        .then_some(rel)
}

/// The program of a junit run: an absolute path under the root is the same path in the check copy
/// (STP-30 AC-6); any other path or name runs as given.
fn script_path(r: &Runner<'_>, program: &str) -> PathBuf {
    if Path::new(program).is_absolute()
        && let Some(rel) = script_under(r.root, program)
    {
        return r.wt.path.join(rel);
    }
    PathBuf::from(program)
}

/// The numbers of a version: one to three dot-separated numbers with an optional leading `v`.
fn version_numbers(text: &str) -> Option<Vec<u64>> {
    let text = text.strip_prefix('v').unwrap_or(text);
    let parts: Vec<&str> = text.split('.').collect();
    if parts.len() > 3 {
        return None;
    }
    parts
        .iter()
        .map(|p| {
            if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) {
                p.parse().ok()
            } else {
                None
            }
        })
        .collect()
}

/// The Node pin at a commit: the file, the trimmed text and its numbers, for the first of `.nvmrc`
/// and `.node-version` whose text is one line that is a version (STP-37 AC-6).
/// A pin that is not a version, or two pins that disagree, is an error (STP-37 AC-8).
type Pin = (&'static str, String, Vec<u64>);
fn node_pin(root: &Path, at: &str) -> Result<Option<Pin>, String> {
    let mut pins: Vec<Pin> = Vec::new();
    for file in [".nvmrc", ".node-version"] {
        let Some(text) = stapel_core::steps::show(root, at, file) else {
            continue;
        };
        let text = text.trim();
        let numbers = if text.contains('\n') {
            None
        } else {
            version_numbers(text)
        };
        let Some(numbers) = numbers else {
            return Err(format!("{file}: not a version: {text}"));
        };
        pins.push((file, text.to_string(), numbers));
    }
    if pins.len() == 2 && pins[0].2 != pins[1].2 {
        return Err(format!(
            ".nvmrc and .node-version disagree: {}, {}",
            pins[0].1, pins[1].1
        ));
    }
    Ok(pins.into_iter().next())
}

/// The first `v<n>.<n>.<n>` word of the output of `node --version`: the word and its numbers.
fn node_version_of(output: &str) -> Option<(String, Vec<u64>)> {
    output.split_whitespace().find_map(|w| {
        let numbers = version_numbers(w)?;
        (w.starts_with('v') && numbers.len() == 3).then(|| (w.to_string(), numbers))
    })
}

/// Reads the report of a Per-file run (`what` is the test file) or of the suite (`what` is
/// `the suite`). The kind and the size are checked before the read, so a FIFO does not block it.
fn read_report_file(path: &Path, name: &str, what: &str) -> Result<Vec<u8>, String> {
    use std::os::unix::fs::FileTypeExt;
    let meta =
        std::fs::symlink_metadata(path).map_err(|e| format!("no report {name} for {what}: {e}"))?;
    let kind = meta.file_type();
    let not_regular = if kind.is_symlink() {
        Some("a symbolic link")
    } else if kind.is_dir() {
        Some("a folder")
    } else if kind.is_fifo() {
        Some("a FIFO")
    } else if kind.is_socket() {
        Some("a socket")
    } else if kind.is_block_device() {
        Some("a block device")
    } else if kind.is_char_device() {
        Some("a character device")
    } else if !kind.is_file() {
        Some("of an unknown kind")
    } else {
        None
    };
    if let Some(what_it_is) = not_regular {
        return Err(format!("the report {name} of {what} is {what_it_is}"));
    }
    if meta.len() > MAX_REPORT as u64 {
        return Err(format!(
            "the report of {what} is over {} MiB",
            MAX_REPORT / 1024 / 1024
        ));
    }
    // One open decides: no link is followed and a FIFO swapped in after the check does not block;
    // the open file must be regular and its read is bounded.
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|e| format!("no report {name} for {what}: {e}"))?;
    let open_meta = file
        .metadata()
        .map_err(|e| format!("no report {name} for {what}: {e}"))?;
    if !open_meta.file_type().is_file() {
        return Err(format!("the report {name} of {what} is not a regular file"));
    }
    read_open_report(&mut file).map_err(|e| {
        if e == OVER_SIZE {
            format!(
                "the report of {what} is over {} MiB",
                MAX_REPORT / 1024 / 1024
            )
        } else {
            format!("no report {name} for {what}: {e}")
        }
    })
}
