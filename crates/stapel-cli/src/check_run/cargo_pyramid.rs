//! The counted and the timed tests of `stapel pyramid` under the `cargo` runner: the build of the tests,
//! one run per pair of level and technique and per target, and the reading of their libtest lines.

use crate::fail::Fail;
use crate::index::{FoundTest, Target};
use crate::pyramid::{Runs, plan, spawn_in_group, wait_or_kill};
use crate::test_kinds;

/// The build of the tests with `--no-run`, under the cargo slot `lock`; the output of cargo goes to stderr.
pub(super) fn build(
    top: &std::path::Path,
    check: &stapel_core::config::Check,
    cargo: &std::path::Path,
    lock: &Option<crate::cargo::CargoLock>,
    deadline: std::time::Instant,
) -> Result<bool, Fail> {
    let mut cmd = std::process::Command::new(cargo);
    cmd.args(["test", "--workspace", "--locked", "--no-run"])
        .current_dir(top);
    if let Some(jobs) = check.jobs {
        cmd.arg("-j").arg(jobs.to_string());
    }
    if lock.is_some() {
        cmd.env(crate::cargo::HELD_MARK, std::process::id().to_string());
    }
    let to_stderr = crate::out::stderr_duplicate()
        .map_err(|e| Fail::failed(format!("pyramid: standard error: {e}")))?;
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::from(to_stderr));
    let mut child = spawn_in_group(&mut cmd)?;
    match wait_or_kill(&mut child, deadline) {
        None => Ok(false),
        Some(status) if status.success() => Ok(true),
        Some(_) => Err(Fail::failed("pyramid: the build of the tests failed")),
    }
}

/// One run per pair of level and technique and per cargo target that holds tests of the pair, with their
/// libtest names and `--exact`, each name in one run only; the settings `jobs` and `test_threads` of
/// `[check]` are passed as `stapel check` does. Returns the time of each run with the indexes of its pair
/// (level, technique; the list length for none): the seconds of the libtest lines `finished in <x>s`,
/// the wall time of the run when it prints none; the failed tests and the runs that exited non-zero.
pub(super) fn run_targets(
    top: &std::path::Path,
    check: &stapel_core::config::Check,
    cargo: &std::path::Path,
    lock: &Option<crate::cargo::CargoLock>,
    kinds: &test_kinds::Kinds,
    tests: &[FoundTest],
    deadline: std::time::Instant,
) -> Result<Runs, Fail> {
    let mut times = Vec::new();
    let mut failed = Vec::new();
    let mut not_run = Vec::new();
    let mut exits = Vec::new();
    let runs = plan(kinds, tests);
    let keys: Vec<(usize, usize)> = runs.keys().map(|k| (k.0, k.1)).collect();
    let mut limit = None;
    let mut pending = Vec::new();
    for (at, ((level, technique, package, target), mut members)) in runs.into_iter().enumerate() {
        members.sort_by(|a, b| a.libtest.cmp(&b.libtest));
        let shown = |list: &[String], at: usize, none: &str| {
            list.get(at).map_or(none.to_string(), |n| n.clone())
        };
        let label = match target {
            Target::Lib => "lib".to_string(),
            Target::Bin(name) => format!("bin {name}"),
            Target::Test(name) => format!("test {name}"),
        };
        let place = format!(
            "{} {} {label}",
            shown(&kinds.levels, level, "no-level"),
            shown(&kinds.techniques, technique, "no-technique"),
        );
        if std::time::Instant::now() >= deadline {
            limit = Some(format!("the run of {place}"));
            pending = keys[at..].to_vec();
            break;
        }
        let names: Vec<&str> = members.iter().map(|t| t.libtest.as_str()).collect();
        let mut cmd = std::process::Command::new(cargo);
        cmd.args(["test", "--locked"]).current_dir(top);
        if let Some(jobs) = check.jobs {
            cmd.arg("-j").arg(jobs.to_string());
        }
        cmd.args(["-p", package]);
        match target {
            Target::Lib => cmd.arg("--lib"),
            Target::Bin(name) => cmd.arg("--bin").arg(name),
            Target::Test(name) => cmd.arg("--test").arg(name),
        };
        cmd.arg("--");
        if let Some(threads) = check.test_threads {
            cmd.arg(format!("--test-threads={threads}"));
        }
        cmd.arg("--exact").args(&names);
        if lock.is_some() {
            cmd.env(crate::cargo::HELD_MARK, std::process::id().to_string());
        }
        cmd.stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null());
        let started = std::time::Instant::now();
        let mut child = spawn_in_group(&mut cmd)?;
        let mut pipe = child.stdout.take().expect("piped");
        let reader = std::thread::spawn(move || {
            use std::io::Read;
            let mut bytes = Vec::new();
            let _ = pipe.read_to_end(&mut bytes);
            bytes
        });
        let status = wait_or_kill(&mut child, deadline);
        let bytes = reader.join().unwrap_or_default();
        let Some(status) = status else {
            limit = Some(format!("the run of {place}"));
            pending = keys[at..].to_vec();
            break;
        };
        let wall = started.elapsed().as_secs_f64();
        let output = std::process::Output {
            status,
            stdout: bytes,
            stderr: Vec::new(),
        };
        let stdout = String::from_utf8_lossy(&output.stdout);
        let reading = stapel_core::libtest::read_one_file(&stdout);
        let seconds = finished_in(&reading).unwrap_or(wall);
        times.push((level, technique, seconds));
        // The tests with a `FAILED` line failed; in a run that exits non-zero so did each test with no
        // line at all.
        let exited_ok = output.status.success();
        let (reported, failed_names, ignored_names) = test_lines(&reading);
        for test in &members {
            let name = test.libtest.as_str();
            if failed_names.contains(name) || (!exited_ok && !reported.contains(name)) {
                failed.push((
                    level,
                    technique,
                    format!("{}:{} {}", test.path, test.line, test.libtest),
                ));
            } else if ignored_names.contains(name) || (exited_ok && !reported.contains(name)) {
                // Ignored, or not reported by a run that exits 0: not run, which is no failure.
                not_run.push((level, technique));
            }
        }
        if !exited_ok {
            let code = output
                .status
                .code()
                .map_or_else(|| "by a signal".to_string(), |c| c.to_string());
            exits.push(format!("pyramid: the run of {place} exited {code}"));
        }
    }
    Ok(Runs {
        times,
        failed,
        not_run,
        exits,
        limit,
        pending,
    })
}

/// The libtest lines `test <name> ... <status>` of `output`: the names that have such a line, and those
/// whose status is `FAILED`. Any other line, whatever words it holds, is no such line, and the captured
/// output of failing tests is left out.
fn test_lines(
    reading: &stapel_core::libtest::Reading,
) -> (
    std::collections::BTreeSet<&str>,
    std::collections::BTreeSet<&str>,
    std::collections::BTreeSet<&str>,
) {
    let mut reported = std::collections::BTreeSet::new();
    let mut failed = std::collections::BTreeSet::new();
    let mut ignored = std::collections::BTreeSet::new();
    for line in reading.own_lines() {
        let Some(rest) = line.strip_prefix("test ") else {
            continue;
        };
        let Some((name, status)) = rest.split_once(" ... ") else {
            continue;
        };
        // libtest prints `<name> - should panic` for a `#[should_panic]` test.
        let name = name.strip_suffix(" - should panic").unwrap_or(name);
        reported.insert(name);
        if status.trim_end() == "FAILED" {
            failed.insert(name);
        }
        // `ignored` may carry a reason: `ignored, reason`.
        let status = status.trim_end();
        if status == "ignored" || status.starts_with("ignored, ") {
            ignored.insert(name);
        }
    }
    (reported, failed, ignored)
}

/// The seconds of the last libtest line `test result: … finished in <x>s` of `output`, with the captured
/// output of failing tests left out; none when it has no such line.
fn finished_in(reading: &stapel_core::libtest::Reading) -> Option<f64> {
    reading
        .own_lines()
        .filter(|l| l.starts_with("test result:"))
        .filter_map(|line| {
            let (_, tail) = line.rsplit_once("finished in ")?;
            tail.trim().strip_suffix('s')?.parse::<f64>().ok()
        })
        .last()
}
