//! The runs of a check under the `cargo` runner: the step tests of one commit, the suite, the
//! environment of the project commands and the lines of the header.

use super::CheckRun;
use crate::check::{
    At, MAX_FAILING, Runner, Suite, cargo_failing_names, cargo_slowest, short,
};
use stapel_core::build_inputs::BuildInputs;
use stapel_core::check_record::{CheckRecord, SlowTarget};
use stapel_core::config::{validate_cargo, validate_path_cargo};
use stapel_core::outcomes::Analysis;
use stapel_core::runner::{Parsed, cargo_version, parse_run_streams, resolve_cargo, summary_counts};
use stapel_core::steps::TestId;
use stapel_core::worktree::{Worktree, build_input_outside};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The `cargo` runner of a check; `text` is the program with its version, as the header shows it.
/// It is set by `start`.
pub(crate) struct CargoRun {
    pub(crate) text: std::cell::RefCell<String>,
}

impl CheckRun for CargoRun {
    fn record(&self, record: &mut CheckRecord, facts: &super::RecordFacts<'_>) {
        record.cargo(facts.toolchain);
        record.times(
            facts.copy_secs,
            facts.suite_build.map(|d| d.as_secs()),
            facts.suite_run.map(|d| d.as_secs()),
        );
        record.slot_wait(facts.slot_wait);
        if !facts.slowest.is_empty() {
            let list: Vec<SlowTarget> = facts
                .slowest
                .iter()
                .filter_map(|(t, x)| {
                    let secs: f64 = x.parse().ok()?;
                    Some(SlowTarget {
                        target: t.clone(),
                        secs,
                    })
                })
                .collect();
            record.slowest(list);
        }
    }

    fn header(&self, copy_secs: u64, clean_secs: u64, slot_wait: u64) {
        say!("copy: {copy_secs} s");
        say!("clean: {clean_secs} s");
        say!("cargo slot: waited {slot_wait} s");
    }

    fn tool_line(&self) {
        say!("cargo: {}", self.text.borrow());
    }

    fn toolchain(&self) -> String {
        self.text.borrow().clone()
    }

    fn find_program(&self, key: Option<&str>, root: &Path) -> Result<PathBuf, String> {
        let cargo = resolve_cargo(key)?;
        match key {
            Some(key) => validate_cargo(key, root)?,
            None => validate_path_cargo(&cargo, root)?,
        }
        Ok(cargo)
    }

    /// A cargo check starts from an empty target folder (STP-48 AC-1).
    fn clean(&self, folder: &Path) -> Result<(), String> {
        stapel_core::worktree::clean_target(folder)
    }

    fn start(
        &self,
        wt: &Worktree,
        cargo: &Path,
        target: &Path,
        timeout: Duration,
        changed: Option<String>,
    ) -> Result<Option<String>, String> {
        // A configuration above the worktree is found before any cargo run (AC-7).
        let outside = build_input_outside(&wt.path);
        // A build input changed by a commit of the ticket comes first (STP-6 AC-1, AC-2); no cargo runs.
        let mut blocked =
            changed.or(outside.map(|p| format!("build-input-outside: {}", p.display())));
        let text = if blocked.is_some() {
            cargo.display().to_string()
        } else {
            match cargo_version(cargo, &wt.path, target, timeout) {
                Ok(v) => format!("{} ({v})", cargo.display()),
                Err(e) => return Err(format!("{}: {e}", cargo.display())),
            }
        };
        *self.text.borrow_mut() = text;
        // The search is repeated after every cargo run, `cargo --version` included (AC-7).
        if blocked.is_none() {
            blocked = build_input_outside(&wt.path)
                .map(|p| format!("build-input-outside: {}", p.display()));
        }
        Ok(blocked)
    }

    fn pin(&self, _r: &Runner<'_>) -> Result<(), String> {
        Ok(())
    }

    /// A build input found above the worktree after a cargo run blocks every later step (AC-7).
    fn blocked(
        &self,
        r: &Runner<'_>,
        _a: &Analysis,
        _inputs: &BuildInputs,
        _walk: &[String],
    ) -> Option<String> {
        r.outside.borrow().clone()
    }

    fn ticket_suite(&self) -> bool {
        true
    }

    fn prepare(&self, r: &Runner<'_>) -> Result<(), String> {
        r.wt.checkout(r.head)
    }

    fn env(&self, target: &Path) -> Vec<(&'static str, String)> {
        let target = target.to_string_lossy().into_owned();
        vec![("CARGO_TARGET_DIR", target), ("CARGO_TERM_COLOR", "never".into())]
    }

    fn before_command(&self, r: &Runner<'_>) -> String {
        r.cargo.display().to_string()
    }

    /// Runs `tests` at `commit`, one cargo run per test file.
    /// `stage` names the runs in the log (`step 1 RED`).
    fn steps(
        &self,
        r: &Runner<'_>,
        stage: &str,
        commit: &str,
        tests: &[TestId],
        at_red: bool,
    ) -> At {
        let mut groups: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        for t in tests {
            groups
                .entry((t.dir.clone(), t.file.clone()))
                .or_default()
                .push(t.name.clone());
        }
        let mut out = BTreeMap::new();
        for ((dir, file), names) in groups {
            let package = r.package(commit, &dir)?;
            let mut args: Vec<String> = ["test", "--locked"]
                .iter()
                .map(|s| s.to_string())
                .collect();
            if let Some(j) = r.jobs {
                args.push("-j".into());
                args.push(j.to_string());
            }
            args.extend(["-p", &package, "--test", &file, "--"].map(String::from));
            if let Some(t) = r.test_threads {
                args.push(format!("--test-threads={t}"));
            }
            args.push("--exact".into());
            args.extend(names.iter().cloned());
            let left = r.left()?;
            r.log.begin();
            let started = std::time::Instant::now();
            let ran = r.cargo_run(stage, Some(&format!("{dir}/{file}")), &args, left);
            let kind = ["RED", "GREEN", "HEAD"]
                .into_iter()
                .find(|k| stage.ends_with(&format!(" {k}")));
            if let Some(kind) = kind {
                *r.times.borrow_mut().entry(kind).or_default() += started.elapsed();
            }
            let run = ran?;
            r.log.write_run(stage, r.cargo, &args, &run);
            if let Some(why) = r.found_outside() {
                return Err(why);
            }
            if run.timed_out {
                r.report_limit(stage, Some(&format!("{dir}/{file}")), &run);
                return Err(r.limit_reason());
            }
            match parse_run_streams(&run.stdout, &run.stderr, &names, run.exit, &file, at_red) {
                Parsed::Unverified(why) => return Err(format!("{why} (at {})", short(commit))),
                Parsed::Counted(states) => {
                    for (name, state) in states {
                        out.insert(
                            TestId {
                                dir: dir.clone(),
                                file: file.clone(),
                                name,
                            },
                            state,
                        );
                    }
                }
            }
        }
        Ok(out)
    }

    /// With `chosen`, the libtest names of a ticket suite, the run has `--exact` and them in place of
    /// `--skip`; `skip` then only says what was left out.
    fn suite(
        &self,
        r: &Runner<'_>,
        commit: &str,
        skip: &[String],
        chosen: Option<&[String]>,
    ) -> Suite {
        *r.run_names.borrow_mut() = (Vec::new(), false);
        let unverified = |reason: String| Suite {
            outcome: "unverified".into(),
            detail: reason,
            counts: (0, 0, 0),
            failing: Vec::new(),
            failing_more: 0,
        };
        if let Some(why) = r.outside.borrow().clone() {
            return unverified(why);
        }
        if let Err(e) = r.wt.checkout(commit) {
            return unverified(e);
        }
        let mut args: Vec<String> = ["test", "--workspace", "--locked"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        if let Some(j) = r.jobs {
            args.push("-j".into());
            args.push(j.to_string());
        }
        // The runs of a ticket suite hold at most 500 names each (STP-63); the first is `args`.
        let mut later_runs: Vec<Vec<String>> = Vec::new();
        if let Some(names) = chosen {
            let base = args.clone();
            let mut runs: Vec<Vec<String>> = Vec::new();
            for chunk in names.chunks(500) {
                let mut run = base.clone();
                run.push("--".into());
                if let Some(t) = r.test_threads {
                    run.push(format!("--test-threads={t}"));
                }
                run.push("--exact".into());
                run.extend(chunk.iter().cloned());
                runs.push(run);
            }
            if runs.is_empty() {
                let mut run = base;
                run.push("--".into());
                run.push("--exact".into());
                runs.push(run);
            }
            args = runs.remove(0);
            later_runs = runs;
        } else if r.test_threads.is_some() || !skip.is_empty() {
            args.push("--".into());
            if let Some(t) = r.test_threads {
                args.push(format!("--test-threads={t}"));
            }
            for entry in skip {
                args.push("--skip".into());
                args.push(entry.clone());
            }
        }
        let left = match r.left() {
            Ok(l) => l,
            Err(e) => return unverified(e),
        };
        // The build first (STP-45 AC-6); the run follows whatever the build gave, unless the limit
        // ran out in it.
        let mut build_args: Vec<String> = args
            .iter()
            .take_while(|a| a.as_str() != "--")
            .cloned()
            .collect();
        build_args.push("--no-run".into());
        r.log.begin();
        let started = std::time::Instant::now();
        let built = r.cargo_run("suite build", None, &build_args, left);
        r.suite_times.borrow_mut().0 = Some(started.elapsed());
        let built = match built {
            Ok(b) => b,
            Err(e) => return unverified(e),
        };
        r.log.write_run("suite build", r.cargo, &build_args, &built);
        if let Some(why) = r.found_outside() {
            return unverified(why);
        }
        if built.timed_out {
            r.report_limit("suite build", None, &built);
            return unverified(r.limit_reason());
        }
        // A build that fails is judged by its own output and no run starts (STP-45 AC-14): the
        // suite gets `fail: … the workspace does not compile` or `unverified: Cargo.lock is out
        // of date`; a build input above the copy was found above.
        let build_failed = built.exit != Some(0)
            || built.output.contains("because --locked was passed")
            || built
                .output
                .lines()
                .any(|l| l.starts_with("error: could not compile"));
        // The reading of the standard output and the standard error of each run, made on its own
        // (STP-85 AC-17). The output is read once for each run; the counts, the failing names, the
        // slowest targets and the passing names all take this reading.
        let mut pairs: Vec<(stapel_core::libtest::Reading, String)> = Vec::new();
        let keep = |stdout: &str, stderr: &str| {
            (crate::check::reading_of_run(stdout), stderr.to_string())
        };
        let run = if build_failed {
            pairs.push(keep(&built.stdout, &built.stderr));
            built
        } else {
            let left = match r.left() {
                Ok(l) => l,
                Err(e) => return unverified(e),
            };
            let started = std::time::Instant::now();
            let mut all: Option<stapel_core::runner::RunResult> = None;
            let mut left = left;
            for (n, args) in std::iter::once(&args).chain(later_runs.iter()).enumerate() {
                if n > 0 {
                    left = match r.left() {
                        Ok(l) => l,
                        Err(e) => return unverified(e),
                    };
                }
                let ran = r.cargo_run("suite run", None, args, left);
                r.suite_times.borrow_mut().1 = Some(started.elapsed());
                let run = match ran {
                    Ok(x) => x,
                    Err(e) => return unverified(e),
                };
                r.log.write_run("suite run", r.cargo, args, &run);
                if let Some(why) = r.found_outside() {
                    return unverified(why);
                }
                if run.timed_out {
                    r.report_limit("suite run", None, &run);
                    return unverified(r.limit_reason());
                }
                pairs.push(keep(&run.stdout, &run.stderr));
                all = Some(match all {
                    None => run,
                    Some(mut sum) => {
                        sum.exit = match (sum.exit, run.exit) {
                            (Some(0), e) => e,
                            (e, _) => e,
                        };
                        sum.stdout.push_str(&run.stdout);
                        sum.stderr.push_str(&run.stderr);
                        sum.output = format!("{}{}", sum.stdout, sum.stderr);
                        sum.stdout_cut |= run.stdout_cut;
                        sum
                    }
                });
            }
            all.expect("one run at least")
        };
        if run.output.contains("because --locked was passed") {
            return unverified("Cargo.lock is out of date".into());
        }
        let (mut p, mut f, mut i) = (0u64, 0u64, 0u64);
        // Only the Own lines of each standard output count: no summary in a Message or on the standard error.
        for (reading, _) in &pairs {
            for (a, b, c) in reading.own_lines().filter_map(summary_counts) {
                p = p.saturating_add(a);
                f = f.saturating_add(b);
                i = i.saturating_add(c);
            }
        }
        let mut detail = format!("{p} passed, {f} failed, {i} ignored");
        let compiles = !run
            .output
            .lines()
            .any(|l| l.starts_with("error: could not compile"));
        if !skip.is_empty() {
            detail = format!("{detail} (left out: {})", skip.join(", "));
        }
        let (outcome, detail) = if !compiles {
            ("fail", format!("{detail}; the workspace does not compile"))
        } else if run.exit == Some(0) && f == 0 {
            ("pass", detail)
        } else {
            ("fail", detail)
        };
        // A member on no result line did not run; a passing suite is then unverified (STP-63 AC-22).
        let (outcome, detail) = match chosen {
            Some(names) if outcome == "pass" => {
                let seen: std::collections::HashSet<&str> = run
                    .output
                    .lines()
                    .filter_map(crate::suites::result_line)
                    .map(|(n, _)| n)
                    .collect();
                let missing: Vec<&str> = names
                    .iter()
                    .map(|n| n.as_str())
                    .filter(|n| !seen.contains(n))
                    .collect();
                if missing.is_empty() {
                    (outcome, detail)
                } else {
                    (
                        "unverified",
                        format!(
                            "{} members of the ticket suite did not run: {}",
                            missing.len(),
                            missing.join(", ")
                        ),
                    )
                }
            }
            _ => (outcome, detail),
        };
        *r.slowest.borrow_mut() = cargo_slowest(&pairs);
        *r.run_names.borrow_mut() = (passing_names(&pairs), run.stdout_cut);
        let mut failing = cargo_failing_names(&pairs);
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
        crate::index::compiled_tests(top, store)
    }

    fn counted_tests(
        &self,
        top: &Path,
        store: bool,
    ) -> Result<Vec<crate::index::FoundTest>, crate::fail::Fail> {
        crate::index::compiled_tests(top, store).map(|(found, _)| found)
    }

    fn add_report_cases(
        &self,
        _top: &Path,
        _kinds: &crate::test_kinds::Kinds,
        tests: Vec<crate::index::FoundTest>,
        _runs: Option<&mut crate::pyramid::Runs>,
    ) -> Result<Vec<crate::index::FoundTest>, crate::fail::Fail> {
        Ok(tests)
    }

    fn limit_opens_every_kind(&self) -> bool {
        false
    }

    fn timed_runs(
        &self,
        top: &Path,
        check: &stapel_core::config::Check,
        kinds: &crate::test_kinds::Kinds,
        tests: &[crate::index::FoundTest],
    ) -> Result<crate::pyramid::Runs, crate::fail::Fail> {
        use crate::fail::Fail;
        use super::cargo_pyramid::{build, run_targets};
        let cargo = resolve_cargo(check.cargo.as_deref())
            .map_err(|e| Fail::refused(format!("pyramid: cargo did not start: {e}")))?;
        // One slot for the build and all runs.
        let lock = crate::cargo::take("stapel pyramid --time").map_err(Fail::refused)?;
        // The time limit counts from here, so the wait for the slot is outside it.
        let deadline =
            std::time::Instant::now() + std::time::Duration::from_secs(check.timeout_secs);
        Ok(if build(top, check, &cargo, &lock, deadline)? {
            run_targets(top, check, &cargo, &lock, kinds, tests, deadline)?
        } else {
            crate::pyramid::Runs {
                times: Vec::new(),
                failed: Vec::new(),
                not_run: Vec::new(),
                exits: Vec::new(),
                limit: Some("the build".to_string()),
                pending: crate::pyramid::plan(kinds, tests)
                    .keys()
                    .map(|k| (k.0, k.1))
                    .collect(),
            }
        })
    }
}

/// The Run name of each passing result of the libtest outputs of the runs `pairs`, each read on its own.
fn passing_names(pairs: &[(stapel_core::libtest::Reading, String)]) -> Vec<String> {
    let mut names = Vec::new();
    for (reading, _) in pairs {
        names.extend(
            reading
                .own_lines()
                .filter_map(crate::suites::result_line)
                .filter(|(_, result)| *result == "ok")
                .map(|(name, _)| crate::before::run_name(name)),
        );
    }
    names
}
