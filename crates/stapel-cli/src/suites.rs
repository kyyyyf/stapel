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

/// Reads the list of names under `key` that `known` holds, none when the key is absent. An empty list,
/// a value that is no list of strings, or a name that is not known is refused.
fn names_of(
    name: &str,
    table: &toml::Table,
    key: &str,
    known: &[String],
) -> Result<Option<Vec<String>>, Fail> {
    let Some(value) = table.get(key) else {
        return Ok(None);
    };
    let bad = || Fail::refused(format!("suite {name}: {key} must be a non-empty list of names"));
    let list = value.as_array().filter(|l| !l.is_empty()).ok_or_else(bad)?;
    let mut names = Vec::new();
    for item in list {
        let item = item.as_str().ok_or_else(bad)?;
        if !known.iter().any(|k| k == item) {
            let axis = if key == "levels" { "level" } else { "technique" };
            return Err(Fail::refused(format!("suite {name}: unknown {axis} {item}")));
        }
        names.push(item.to_string());
    }
    Ok(Some(names))
}

/// Whether `cron` is five fields of `0-9 * , - /` separated by one space.
fn cron_ok(cron: &str) -> bool {
    let fields: Vec<&str> = cron.split(' ').collect();
    fields.len() == 5
        && fields
            .iter()
            .all(|f| !f.is_empty() && f.chars().all(|c| c.is_ascii_digit() || "*,-/".contains(c)))
}

/// Checks the table `[suites.<name>]` and reads it.
fn parse_table(name: &str, value: &toml::Value, kinds: &crate::test_kinds::Kinds) -> Result<Table, Fail> {
    let Some(table) = value.as_table() else {
        return Err(Fail::refused(format!("suite {name}: not a table")));
    };
    for (key, value) in table {
        match key.as_str() {
            "levels" | "techniques" => {}
            "unkinded" if value.is_bool() => {}
            "unkinded" => {
                return Err(Fail::refused(format!("suite {name}: unkinded must be a boolean")));
            }
            "cron" if name != "schedule" => {
                return Err(Fail::refused(format!(
                    "suite {name}: cron is only for [suites.schedule]"
                )));
            }
            "cron" => match value.as_str() {
                None => return Err(Fail::refused(format!("suite {name}: cron must be a string"))),
                Some(cron) if !cron_ok(cron) => {
                    return Err(Fail::refused(format!(
                        "suite {name}: cron must be five fields of 0-9 * , - / separated by one space"
                    )));
                }
                Some(_) => {}
            },
            other => return Err(Fail::refused(format!("suite {name}: unknown key {other}"))),
        }
    }
    Ok(Table {
        levels: names_of(name, table, "levels", &kinds.levels)?,
        techniques: names_of(name, table, "techniques", &kinds.techniques)?,
        unkinded: table.get("unkinded").and_then(|b| b.as_bool()).unwrap_or(false),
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

/// The tables `[suites]` of the project's `stapel.toml` when `[suites.<name>]` is there, and the runner
/// is not junit.
fn read_tables(top: &Path, name: &str) -> Result<toml::Table, Fail> {
    if !NAMES.contains(&name) {
        return Err(Fail::refused(format!(
            "suite {name}: not one of {}",
            NAMES.join(", ")
        )));
    }
    let suites = crate::test_kinds::project_table(top)?
        .and_then(|mut t| t.remove("suites"))
        .and_then(|s| match s {
            toml::Value::Table(t) => Some(t),
            _ => None,
        });
    let Some(suites) = suites.filter(|s| s.contains_key(name)) else {
        return Err(Fail::refused(format!("suite {name}: no [suites.{name}] table")));
    };
    let runner = stapel_core::runners::for_name(&crate::pyramid::runner_of(top)?);
    if runner.reads_report() {
        return Err(Fail::refused(format!(
            "suite {name}: the {} runner is not supported",
            runner.name()
        )));
    }
    Ok(suites)
}

/// Checks every table of `suites`: another name is a bad table too. Returns the table `name`.
fn read_table(
    suites: &toml::Table,
    name: &str,
    kinds: &crate::test_kinds::Kinds,
) -> Result<Table, Fail> {
    let mut found = None;
    for (key, value) in suites {
        if !NAMES.contains(&key.as_str()) {
            return Err(Fail::refused(format!(
                "suite {key}: not one of {}",
                NAMES.join(", ")
            )));
        }
        let table = parse_table(key, value, kinds)?;
        if key == name {
            found = Some(table);
        }
    }
    Ok(found.expect("the table of the suite is there"))
}

/// Refuses a bad `[suites]` of the project at `top`, with the cause of `stapel suite`; no `[suites]`
/// is no fault. It runs before any cargo run of `stapel check`.
pub(crate) fn refuse_bad(top: &Path) -> Result<(), Fail> {
    refuse_bad_with(top, None)
}

/// Like `refuse_bad`; `rules` is the text of the cargo rule file that `stapel init` is about to write
/// when the file is not on disk yet.
pub(crate) fn refuse_bad_with(top: &Path, rules: Option<&str>) -> Result<(), Fail> {
    let Some(suites) = crate::test_kinds::project_table(top)?.and_then(|mut t| t.remove("suites"))
    else {
        return Ok(());
    };
    let toml::Value::Table(table) = &suites else {
        return Err(Fail::refused("suites: must be a table of suites"));
    };
    let Some(first) = table.keys().next() else {
        return Ok(());
    };
    let runner = stapel_core::runners::for_name(&crate::pyramid::runner_of(top)?);
    if runner.reads_report() {
        let named = table.keys().find(|k| NAMES.contains(&k.as_str())).unwrap_or(first);
        return Err(Fail::refused(format!(
            "suite {named}: the {} runner is not supported",
            runner.name()
        )));
    }
    let kinds = crate::test_kinds::load_with(top, stapel_core::runners::cargo::NAME, rules)?;
    // `read_table` checks every table and refuses an unknown name; `first` is a key, so it is found.
    read_table(table, first, &kinds).map(|_| ())
}

/// The list file of the suite `name`: in the git dir of the working tree at `top`.
fn list_path(top: &Path, name: &str) -> Result<PathBuf, Fail> {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--git-dir"])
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
pub(crate) fn result_line(line: &str) -> Option<(&str, &str)> {
    stapel_core::libtest::result_line(line)
}

/// A member: the test, its level and its technique.
type Member<'a> = (&'a FoundTest, Option<&'a str>, Option<&'a str>);

/// The members of `table` among `found`, in path and line order.
fn select<'a>(
    found: &'a [FoundTest],
    kinds: &'a crate::test_kinds::Kinds,
    table: &Table,
) -> Vec<Member<'a>> {
    let mut sorted: Vec<&FoundTest> = found.iter().collect();
    sorted.sort_by(|a, b| {
        a.path
            .as_bytes()
            .cmp(b.path.as_bytes())
            .then(a.line.cmp(&b.line))
    });
    sorted
        .into_iter()
        .map(|t| {
            (
                t,
                crate::pyramid::level_for(kinds, t),
                crate::pyramid::technique_for(kinds, t),
            )
        })
        .filter(|(_, level, technique)| {
            passes(&table.levels, *level, table.unkinded)
                && passes(&table.techniques, *technique, table.unkinded)
        })
        .collect()
}

/// The text of the list file: one line per member.
fn list_text(members: &[Member]) -> String {
    members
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
        .collect()
}

/// The ticket suite of a check: the libtest names of the members, each once, and the list file.
pub(crate) struct Chosen {
    pub names: Vec<String>,
    pub count: usize,
    pub list: PathBuf,
}

/// Whether the project at `top` has the table `[suites.ticket]`.
pub(crate) fn has_ticket_table(top: &Path) -> Result<bool, Fail> {
    Ok(crate::test_kinds::project_table(top)?
        .and_then(|mut t| t.remove("suites"))
        .is_some_and(|s| s.as_table().is_some_and(|t| t.contains_key("ticket"))))
}

/// The table `[suites.ticket]` and the test kinds of one commit of the project.
pub(crate) struct Rules {
    table: Table,
    kinds: crate::test_kinds::Kinds,
}

/// The rules of `[suites.ticket]` in the check copy `copy`; none when it has no such table.
pub(crate) fn ticket_rules(copy: &Path) -> Result<Option<Rules>, Fail> {
    if !has_ticket_table(copy)? {
        return Ok(None);
    }
    let suites = read_tables(copy, "ticket")?;
    let kinds = crate::test_kinds::load(copy, stapel_core::runners::cargo::NAME)?;
    let table = read_table(&suites, "ticket", &kinds)?;
    Ok(Some(Rules { table, kinds }))
}

/// The members of `[suites.ticket]` by `rules` among the tests of the check copy `copy`, less those
/// whose libtest name holds an entry of `excluded`. The list file of the check is written in the git
/// dir of `root`.
pub(crate) fn ticket_members(
    copy: &Path,
    root: &Path,
    key: &str,
    excluded: &[String],
    rules: &Rules,
) -> Result<Chosen, Fail> {
    let (kinds, table) = (&rules.kinds, &rules.table);
    let (found, _) = crate::index::compiled_tests(copy, true)?;
    let members: Vec<Member> = select(&found, kinds, table)
        .into_iter()
        .filter(|(t, _, _)| !excluded.iter().any(|e| t.libtest.contains(e.as_str())))
        .collect();
    let list = list_path(root, &format!("{key}-ticket"))?;
    write_list(&list, &list_text(&members))?;
    let mut names: Vec<String> = Vec::new();
    for (t, _, _) in &members {
        if !names.contains(&t.libtest) {
            names.push(t.libtest.clone());
        }
    }
    Ok(Chosen {
        names,
        count: members.len(),
        list,
    })
}

/// The text of an annotation on one line: `%` first, then CR and LF.
fn escape_data(text: &str) -> String {
    text.replace('%', "%25").replace('\r', "%0D").replace('\n', "%0A")
}

/// A `file` or `title` value of an annotation: as the text, and `:` and `,` too.
fn escape_property(text: &str) -> String {
    escape_data(text).replace(':', "%3A").replace(',', "%2C")
}

/// Run the member tests of a named suite of `.stapel/stapel.toml` (`[suites.<name>]`).
#[derive(clap::Args)]
pub struct Args {
    /// One of `ticket`, `push`, `release`, `schedule`.
    name: String,
}

/// Runs `stapel suite`; a plain error text exits 1 through `fail::finish`.
pub fn command(args: Args) -> std::process::ExitCode {
    let Args { name } = args;
    crate::fail::finish(run(&name))
}

/// Runs the suite `name`.
pub fn run(name: &str) -> Result<(), Fail> {
    let top = crate::index::toplevel().map_err(|e| Fail::refused(format!("suite: {}", e.message)))?;
    crate::pyramid::require_trust(&top, &["check.cargo"])?;
    // A bad target is refused as `stapel check` does, before any cargo run.
    crate::pyramid::refuse_bad_target(&top)?;
    let suites = read_tables(&top, name)?;
    let kinds = crate::test_kinds::load(&top, stapel_core::runners::cargo::NAME)?;
    let table = read_table(&suites, name, &kinds)?;
    let (found, _) = crate::index::compiled_tests(&top, true)?;
    let members = select(&found, &kinds, &table);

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
    let list = list_path(&top, name)?;
    write_list(&list, &list_text(&members))?;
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
    // The time limit counts from here, so the wait for the slot is outside it.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(check.timeout_secs);
    // Each result line of a member name, in the order of the lines.
    let mut results: Vec<(String, String)> = Vec::new();
    // Each Message of a failing test, in the order of the output.
    let mut messages: Vec<(String, crate::libtest_output::Message)> = Vec::new();
    // The words for the first Run that had results and a status other than 0.
    let mut odd_status: Option<String> = None;
    for chunk in names.chunks(NAMES_PER_RUN) {
        let mut cmd = std::process::Command::new(&cargo);
        cmd.args(["test", "--workspace", "--locked", "--no-fail-fast"])
            .current_dir(&top);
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
            .stderr(std::process::Stdio::piped());
        let mut child = crate::pyramid::spawn_in_group(&mut cmd)
            .map_err(|e| Fail::refused(e.message.replace("pyramid:", "suite:")))?;
        let drain = |pipe: Option<Box<dyn std::io::Read + Send>>| {
            std::thread::spawn(move || {
                let mut bytes = Vec::new();
                if let Some(mut pipe) = pipe {
                    let _ = pipe.read_to_end(&mut bytes);
                }
                String::from_utf8_lossy(&bytes).into_owned()
            })
        };
        let out_reader = drain(child.stdout.take().map(|p| Box::new(p) as _));
        let err_reader = drain(child.stderr.take().map(|p| Box::new(p) as _));
        let status = crate::pyramid::wait_or_kill(&mut child, deadline);
        let stdout = out_reader.join().unwrap_or_default();
        let stderr = err_reader.join().unwrap_or_default();
        let Some(status) = status else {
            say!("result: time limit after {} s", check.timeout_secs);
            return Err(Fail::failed(format!("suite {name}: time limit")));
        };
        let reading = stapel_core::libtest::read(&stdout);
        let before = results.len();
        results.extend(reading.results().cloned());
        let ran = results.len() > before;
        messages.extend(
            reading
                .messages()
                .map(|(name, lines)| (name.clone(), crate::libtest_output::trimmed(lines.clone())))
                .filter(|(_, message)| !message.lines.is_empty()),
        );
        if !status.success() {
            let both = format!("{stdout}\n{stderr}");
            // A Run with a result line is a Run of tests: the texts of cargo may come from a test.
            let cause = if ran {
                None
            } else if both.contains("--locked was passed") {
                Some("Cargo.lock is out of date".to_string())
            } else if both.lines().any(|l| l.starts_with("error: could not compile")) {
                Some("the workspace does not compile".to_string())
            } else {
                Some(match status.code() {
                    Some(code) => format!("cargo exited with status {code}"),
                    None => "cargo was stopped by a signal".to_string(),
                })
            };
            if let Some(cause) = cause {
                say!("result: cargo failed: {cause}");
                return Err(Fail::failed(format!("suite {name}: cargo failed")));
            }
            if odd_status.is_none() {
                odd_status = Some(match status.code() {
                    Some(code) => format!("cargo exited with status {code}, but no test failed"),
                    None => "cargo was stopped by a signal, but no test failed".to_string(),
                });
            }
        }
    }
    // Each result line of a member name counts once; a name with a failed line is failing.
    let lines_of = |pick: &dyn Fn(&str) -> bool| {
        results
            .iter()
            .filter(|(n, r)| names.contains(&n.as_str()) && pick(r))
            .count()
    };
    let passed = lines_of(&|r| r == "ok");
    let failed = lines_of(&|r| r.starts_with("FAILED"));
    let ignored = lines_of(&|r| r.starts_with("ignored"));
    let named = |pick: &dyn Fn(&[&str]) -> bool| {
        names
            .iter()
            .filter(|n| {
                let own: Vec<&str> = results
                    .iter()
                    .filter(|(t, _)| t == **n)
                    .map(|(_, r)| r.as_str())
                    .collect();
                pick(&own)
            })
            .copied()
            .collect::<Vec<&str>>()
    };
    let failing = named(&|own| own.iter().any(|r| r.starts_with("FAILED")));
    let missing = named(&|own| own.is_empty());
    let not_run = missing.len();
    // The Messages of the failing Members, in Member order: a name that no other test of the
    // repository has shows its place, a Shared name shows the name only.
    // The annotation lines of GitHub Actions: one for each of the first 10 failing names.
    let on_github = std::env::var("GITHUB_ACTIONS").is_ok_and(|v| v == "true");
    let mut annotations: Vec<String> = Vec::new();
    for name in &failing {
        let shared = found.iter().filter(|t| t.libtest == *name).count() > 1;
        let place = match members.iter().find(|m| m.0.libtest == *name) {
            Some((test, _, _)) if !shared => Some(test),
            _ => None,
        };
        let head = match place {
            Some(test) => format!("failed: {} {name}", crate::pyramid::shown(test)),
            None => format!("failed: {name}"),
        };
        if on_github && annotations.len() < 10 {
            let text = match messages.iter().find(|(n, _)| n.as_str() == *name) {
                Some((_, message)) => message
                    .cut_line()
                    .into_iter()
                    .chain(message.lines.iter().cloned())
                    .collect::<Vec<String>>()
                    .join("\n"),
                None => "no output".to_string(),
            };
            let place = match place {
                Some(test) if !test.path.is_empty() && test.line != 0 => {
                    format!("file={},line={},", escape_property(&test.path), test.line)
                }
                _ => String::new(),
            };
            annotations.push(format!(
                "::error {place}title={}::{}",
                escape_property(name),
                escape_data(&text)
            ));
        }
        for (_, message) in messages.iter().filter(|(n, _)| n.as_str() == *name) {
            say!("{head}");
            if let Some(cut) = message.cut_line() {
                say!("{cut}");
            }
            for line in &message.lines {
                say!("| {line}");
            }
        }
    }
    for line in &annotations {
        say!("{line}");
    }
    say!("result: {passed} passed, {failed} failed, {ignored} ignored, {not_run} not run");
    if failed > 0 {
        say!("failing: {}", failing.join(", "));
    }
    if not_run > 0 {
        say!("not run: {}", missing.join(", "));
    }
    // No Member failed, yet cargo ended a Run with a status other than 0: the suite fails.
    let odd_status = odd_status.filter(|_| failing.is_empty());
    if let Some(words) = &odd_status {
        say!("{words}");
    }
    if name == "release" || name == "schedule" {
        crate::pyramid::run(false, false)?;
        crate::pyramid::guard_run_warned(&top);
        for line in crate::upkeep::flag_lines(&top, &kinds)? {
            say!("{line}");
        }
    }
    let guard_passes = name != "push" || crate::pyramid::guard_run(&top);
    if failed == 0 && not_run == 0 && guard_passes && odd_status.is_none() {
        Ok(())
    } else {
        Err(Fail::failed(format!("suite {name}: not every member passed")))
    }
}
