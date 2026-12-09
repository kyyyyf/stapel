//! `stapel suite NAME` (STP-63): runs the member tests of a named suite of `.stapel/stapel.toml` in one
//! cargo run and prints their counts and the path of the file that lists them.

use crate::fail::Fail;
use crate::index::FoundTest;
use std::path::{Path, PathBuf};

/// The most names one run of cargo gets.
const NAMES_PER_RUN: usize = 500;

/// The four names a suite may have.
const NAMES: [&str; 4] = ["ticket", "push", "release", "schedule"];

/// The table `[suites.<name>]` of the project: the names of the levels it selects, none for no list.
struct Table {
    levels: Option<Vec<String>>,
    techniques: Option<Vec<String>>,
    unkinded: bool,
}

/// Reads the list of names under `key`, none when the key is absent.
fn names_of(table: &toml::Value, key: &str) -> Option<Vec<String>> {
    table.get(key).and_then(|l| l.as_array()).map(|list| {
        list.iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect()
    })
}

/// Whether a test with the name `got` on an axis passes the list `list` of that axis.
fn passes(list: &Option<Vec<String>>, got: Option<&str>, unkinded: bool) -> bool {
    match list {
        None => true,
        Some(list) => match got {
            Some(g) => list.iter().any(|n| n == g),
            None => unkinded,
        },
    }
}

/// Reads `[suites.<name>]` of the project's `stapel.toml`.
fn read_table(top: &Path, name: &str) -> Result<Table, Fail> {
    if !NAMES.contains(&name) {
        return Err(Fail::refused(format!(
            "suite {name}: not one of {}",
            NAMES.join(", ")
        )));
    }
    let table = crate::test_kinds::project_table(top)?
        .and_then(|mut t| t.remove("suites"))
        .and_then(|s| s.as_table().and_then(|s| s.get(name).cloned()));
    let Some(table) = table else {
        return Err(Fail::refused(format!("suite {name}: no [suites.{name}] table")));
    };
    Ok(Table {
        levels: names_of(&table, "levels"),
        techniques: names_of(&table, "techniques"),
        unkinded: table
            .get("unkinded")
            .and_then(|b| b.as_bool())
            .unwrap_or(false),
    })
}

/// The list file of the suite `name`: in the common git dir of the working tree at `top`.
fn list_path(top: &Path, name: &str) -> Result<PathBuf, Fail> {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--git-common-dir"])
        .current_dir(top)
        .output()
        .map_err(|e| Fail::failed(format!("git did not start: {e}")))?;
    if !out.status.success() {
        return Err(Fail::failed("not a git working tree"));
    }
    let dir = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim_end_matches('\n'));
    let dir = if dir.is_absolute() { dir } else { top.join(dir) };
    Ok(dir.join("stapel/suite-lists").join(format!("{name}.txt")))
}

/// Writes `text` to `path` through a temporary file that is renamed.
fn write_list(path: &Path, text: &str) -> Result<(), Fail> {
    let fail = |e: std::io::Error| Fail::failed(format!("suite: {}: {e}", path.display()));
    std::fs::create_dir_all(path.parent().expect("a folder")).map_err(fail)?;
    let temporary = path.with_extension("txt.tmp");
    std::fs::write(&temporary, text).map_err(fail)?;
    std::fs::rename(&temporary, path).map_err(fail)
}

/// The libtest name and the result word of a line `test <name> ... <result>`.
fn result_line(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("test ")?;
    let (name, result) = rest.rsplit_once(" ... ")?;
    Some((name.strip_suffix(" - should panic").unwrap_or(name), result))
}

/// Runs the suite `name`.
pub fn run(name: &str) -> Result<(), Fail> {
    let top = crate::index::toplevel()?;
    let table = read_table(&top, name)?;
    let kinds = crate::test_kinds::load(&top, "cargo")?;
    let (found, _) = crate::index::compiled_tests(&top, true)?;
    let mut sorted: Vec<&FoundTest> = found.iter().collect();
    sorted.sort_by(|a, b| {
        a.path
            .as_bytes()
            .cmp(b.path.as_bytes())
            .then(a.line.cmp(&b.line))
    });
    let members: Vec<(&FoundTest, Option<&str>, Option<&str>)> = sorted
        .into_iter()
        .map(|t| {
            (
                t,
                crate::pyramid::level_for(&kinds, t),
                crate::pyramid::technique_for(&kinds, t),
            )
        })
        .filter(|(_, level, technique)| {
            passes(&table.levels, *level, table.unkinded)
                && passes(&table.techniques, *technique, table.unkinded)
        })
        .collect();

    say!("suite {name}: {} tests", members.len());
    for level in &kinds.levels {
        let count = members.iter().filter(|m| m.1 == Some(level.as_str())).count();
        if count > 0 {
            say!("level {level} {count}");
        }
    }
    for technique in &kinds.techniques {
        let count = members.iter().filter(|m| m.2 == Some(technique.as_str())).count();
        if count > 0 {
            say!("technique {technique} {count}");
        }
    }
    let unkinded = members.iter().filter(|m| m.1.is_none() || m.2.is_none()).count();
    if unkinded > 0 {
        say!("no-kind {unkinded}");
    }
    let lines: String = members
        .iter()
        .map(|(t, level, technique)| {
            format!(
                "{} {} {} {}\n",
                level.unwrap_or("-"),
                technique.unwrap_or("-"),
                crate::pyramid::shown(t),
                t.libtest
            )
        })
        .collect();
    let list = list_path(&top, name)?;
    write_list(&list, &lines)?;
    say!("list: {}", list.display());
    if members.is_empty() {
        say!("result: no member");
        return Err(Fail::failed(format!("suite {name}: no member")));
    }

    let mut names: Vec<&str> = Vec::new();
    for (test, _, _) in &members {
        if !names.contains(&test.libtest.as_str()) {
            names.push(test.libtest.as_str());
        }
    }
    let check = crate::pyramid::check_settings(&top)?;
    let cargo = stapel_core::runner::resolve_cargo(check.cargo.as_deref())
        .map_err(|e| Fail::refused(format!("suite: cargo did not start: {e}")))?;
    let lock = crate::cargo::take(&format!("stapel suite {name}")).map_err(Fail::refused)?;
    let mut results: std::collections::BTreeMap<String, String> = Default::default();
    for chunk in names.chunks(NAMES_PER_RUN) {
        let mut cmd = std::process::Command::new(&cargo);
        cmd.args(["test", "--workspace", "--locked"]).current_dir(&top);
        if let Some(jobs) = check.jobs {
            cmd.arg("-j").arg(jobs.to_string());
        }
        cmd.arg("--");
        if let Some(threads) = check.test_threads {
            cmd.arg(format!("--test-threads={threads}"));
        }
        cmd.arg("--exact").args(chunk);
        if lock.is_some() {
            cmd.env(crate::cargo::HELD_MARK, std::process::id().to_string());
        }
        cmd.stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null());
        let output = cmd
            .output()
            .map_err(|e| Fail::refused(format!("suite: cargo did not start: {e}")))?;
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            if let Some((test, result)) = result_line(line) {
                results.insert(test.to_string(), result.to_string());
            }
        }
    }
    let count = |pick: &dyn Fn(Option<&String>) -> bool| {
        names.iter().filter(|n| pick(results.get(**n))).count()
    };
    let passed = count(&|r| r.is_some_and(|r| r == "ok"));
    let failed = count(&|r| r.is_some_and(|r| r.starts_with("FAILED")));
    let ignored = count(&|r| r.is_some_and(|r| r.starts_with("ignored")));
    let not_run = count(&|r| r.is_none());
    say!("result: {passed} passed, {failed} failed, {ignored} ignored, {not_run} not run");
    let named = |pick: &dyn Fn(Option<&String>) -> bool| {
        names
            .iter()
            .filter(|n| pick(results.get(**n)))
            .copied()
            .collect::<Vec<&str>>()
            .join(", ")
    };
    if failed > 0 {
        say!(
            "failing: {}",
            named(&|r| r.is_some_and(|r| r.starts_with("FAILED")))
        );
    }
    if not_run > 0 {
        say!("not run: {}", named(&|r| r.is_none()));
    }
    if failed == 0 && not_run == 0 {
        Ok(())
    } else {
        Err(Fail::failed(format!("suite {name}: not every member passed")))
    }
}
