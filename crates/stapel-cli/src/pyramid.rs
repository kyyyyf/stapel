//! `stapel pyramid` (STP-51): the count of the tests of the repository per level and per technique.

use crate::fail::Fail;
use crate::index::{FoundTest, Target};
use crate::test_kinds::{self, Rule};

/// Whether the conditions of `rule` hold for `test`; all of them must.
fn holds(rule: &Rule, test: &FoundTest) -> bool {
    let c = &rule.conditions;
    c.place.is_none_or(|place| place == test.place)
        && c.binary_mention.is_none_or(|want| want == test.binary_mention)
        && c.in_macro.as_ref().is_none_or(|m| test.macros.contains(m))
        && c
            .call_prefix
            .as_ref()
            .is_none_or(|p| test.calls.iter().any(|call| call.starts_with(p.as_str())))
        && c
            .string_contains
            .as_ref()
            .is_none_or(|s| test.strings.iter().any(|lit| lit.contains(s.as_str())))
}

/// The level of `test`: the first level rule that holds, in file order.
fn level_of<'a>(rules: &'a [Rule], test: &FoundTest) -> Option<&'a str> {
    rules
        .iter()
        .find(|rule| holds(rule, test))
        .map(|rule| rule.name.as_str())
}

/// The `[check]` section of the project's `stapel.toml`; the default one when the project has none.
fn check_settings(top: &std::path::Path) -> Result<stapel_core::config::Check, Fail> {
    let Some(root) = stapel_core::guard::stapel_root(top) else {
        return Ok(default_check());
    };
    let path = root.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&path)
        .map_err(|e| Fail::failed(format!("{}: {e}", path.display())))?;
    let config = stapel_core::config::Config::parse(&text)
        .map_err(|e| Fail::failed(format!(".stapel/stapel.toml: {e}")))?;
    let check = config.check.unwrap_or_else(default_check);
    if let Some(cargo) = check.cargo.as_deref() {
        stapel_core::config::validate_cargo(cargo, &root)
            .map_err(|e| Fail::refused(format!("pyramid: cargo did not start: {e}")))?;
    }
    Ok(check)
}

fn default_check() -> stapel_core::config::Check {
    stapel_core::config::Check {
        runner: "cargo".into(),
        timeout_secs: 3600,
        cargo: None,
        command: None,
        report: None,
        tests: None,
        inputs: None,
        level: None,
        points: None,
        suite_exclude: None,
        jobs: None,
        test_threads: None,
        progress_secs: None,
        project: None,
    }
}

/// The build of the tests with `--no-run`, under the cargo slot `lock`; the output of cargo goes to stderr.
fn build(
    top: &std::path::Path,
    check: &stapel_core::config::Check,
    cargo: &std::path::Path,
    lock: &Option<crate::cargo::CargoLock>,
) -> Result<(), Fail> {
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
    let status = cmd
        .status()
        .map_err(|e| Fail::refused(format!("pyramid: cargo did not start: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(Fail::failed("pyramid: the build of the tests failed"))
    }
}

/// One run per pair of level and technique and per cargo target that holds tests of the pair, with their
/// libtest names and `--exact`, each name in one run only; the settings `jobs` and `test_threads` of
/// `[check]` are passed as `stapel check` does. The output of a run is not
/// read yet and its status is not judged (later steps of STP-53).
fn run_targets(
    top: &std::path::Path,
    check: &stapel_core::config::Check,
    cargo: &std::path::Path,
    lock: &Option<crate::cargo::CargoLock>,
    kinds: &test_kinds::Kinds,
    tests: &[FoundTest],
) -> Result<(), Fail> {
    let mut sorted: Vec<&FoundTest> = tests.iter().collect();
    sorted.sort_by(|a, b| {
        a.path
            .as_bytes()
            .cmp(b.path.as_bytes())
            .then(a.line.cmp(&b.line))
    });
    // A pair is the index of its level (the list length for no level) and that of its technique.
    let index = |list: &[String], found: Option<&str>| {
        found
            .and_then(|f| list.iter().position(|n| n == f))
            .unwrap_or(list.len())
    };
    let mut taken: std::collections::BTreeSet<(&str, &Target, &str)> = Default::default();
    let mut runs: std::collections::BTreeMap<(usize, usize, &str, &Target), Vec<&str>> =
        Default::default();
    for test in sorted {
        let Some(target) = &test.target else { continue };
        // A libtest name of a target is named in the run of the pair of its first test only.
        if !taken.insert((test.package.as_str(), target, test.libtest.as_str())) {
            continue;
        }
        let level = index(&kinds.levels, level_of(&kinds.level_rules, test));
        let technique = index(&kinds.techniques, level_of(&kinds.technique_rules, test));
        runs.entry((level, technique, test.package.as_str(), target))
            .or_default()
            .push(test.libtest.as_str());
    }
    for ((_, _, package, target), mut names) in runs {
        names.sort_unstable();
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
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        cmd.status()
            .map_err(|e| Fail::refused(format!("pyramid: cargo did not start: {e}")))?;
    }
    Ok(())
}

/// Reads the rule file, which comes before the index, and prints the counts; with `time` the tests
/// are built first (STP-53).
pub fn run(list: bool, time: bool) -> Result<(), Fail> {
    let top = crate::index::toplevel()?;
    let kinds = test_kinds::load(&top)?;
    let tests = crate::index::compiled_tests(&top)?;
    if time {
        let check = check_settings(&top)?;
        let cargo = stapel_core::runner::resolve_cargo(check.cargo.as_deref())
            .map_err(|e| Fail::refused(format!("pyramid: cargo did not start: {e}")))?;
        // One slot for the build and all runs.
        let lock = crate::cargo::take("stapel pyramid --time").map_err(Fail::refused)?;
        build(&top, &check, &cargo, &lock)?;
        run_targets(&top, &check, &cargo, &lock, &kinds, &tests)?;
    }
    let mut sorted: Vec<&FoundTest> = tests.iter().collect();
    sorted.sort_by(|a, b| {
        a.path
            .as_bytes()
            .cmp(b.path.as_bytes())
            .then(a.line.cmp(&b.line))
    });
    let levelled: Vec<(&FoundTest, Option<&str>, Option<&str>)> = sorted
        .into_iter()
        .map(|test| {
            (
                test,
                level_of(&kinds.level_rules, test),
                level_of(&kinds.technique_rules, test),
            )
        })
        .collect();
    if list {
        for (test, level, technique) in &levelled {
            say!(
                "{} {} {}:{} {}",
                level.unwrap_or("-"),
                technique.unwrap_or("-"),
                test.path,
                test.line,
                test.name
            );
        }
    }
    for level in &kinds.levels {
        let count = levelled
            .iter()
            .filter(|(_, l, _)| *l == Some(level.as_str()))
            .count();
        say!("level {level} {count}");
    }
    for technique in &kinds.techniques {
        let count = levelled
            .iter()
            .filter(|(_, _, t)| *t == Some(technique.as_str()))
            .count();
        say!("technique {technique} {count}");
    }
    let unlevelled: Vec<&FoundTest> = levelled
        .iter()
        .filter(|(_, l, _)| l.is_none())
        .map(|(test, _, _)| *test)
        .collect();
    say!("no-level {}", unlevelled.len());
    say!("no-technique {}", levelled.iter().filter(|(_, _, t)| t.is_none()).count());
    for test in unlevelled {
        say!("unlevelled {}:{} {}", test.path, test.line, test.name);
    }
    Ok(())
}
