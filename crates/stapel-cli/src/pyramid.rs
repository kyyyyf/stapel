//! `stapel pyramid` (STP-51): the count of the tests of the repository per level and per technique.

use crate::fail::Fail;
use crate::index::{FoundTest, Target};
use crate::test_kinds::{self, Rule};

/// `stapel pyramid accept [KEY] --reason R [--grant TOKEN]` (STP-57 AC-14). Step 10: the refusal in an
/// agent's shell and the use of the grant; step 11: the baseline of the run is written first, then the
/// decision is appended (AC-12, AC-13).
pub fn accept(key: Option<&str>, reason: &str, grant: Option<&str>) -> Result<(), Fail> {
    use crate::fail::{AGENT_SHELL_ACCEPT, MISMATCH};
    if stapel_core::identity::in_agent_shell() && grant.is_none() {
        return Err(Fail::failed(AGENT_SHELL_ACCEPT));
    }
    let (root, _config) = crate::repo::open().map_err(Fail::failed)?;
    // Every check runs before the grant is used, so a refusal leaves the grant to expire.
    let plan = stapel_core::records::plan_accept(&root, key, reason).map_err(Fail::refused)?;
    if let Some(token) = grant {
        stapel_core::grant::consume_with(
            &root,
            token,
            &stapel_core::dialog::accept_facts(&plan),
            MISMATCH,
        )
        .map_err(Fail::failed)?;
    }
    // The baseline first: when the append fails, a repeat writes the same baseline and the decision.
    store(&root.join(&plan.baseline), &plan.file).map_err(|e| {
        if e.ends_with(" is a symbolic link") {
            Fail::refused(e)
        } else {
            Fail::refused(format!("{}: {e}", plan.baseline))
        }
    })?;
    stapel_core::journal::append_all(
        &root.join(stapel_core::records::LEDGER),
        std::slice::from_ref(&plan.record.line),
    )
    .map_err(|e| {
        Fail::refused(format!(
            "{e}; the baseline is written ({}), repeat: stapel pyramid accept {} --reason \"<text>\"",
            plan.baseline, plan.key
        ))
    })?;
    say!(
        "recorded: pyramid accepted for {}; commit {}",
        plan.key,
        plan.baseline
    );
    Ok(())
}

/// Whether the conditions of `rule` hold for `test`; all of them must.
fn holds(rule: &Rule, test: &FoundTest) -> bool {
    let c = &rule.conditions;
    // A test with no file holds for no rule that asks for a place or a path.
    (test.path.as_str() != "" || (c.place.is_none() && c.path.is_none()))
        && c.place.is_none_or(|place| place == test.place)
        && c.binary_mention.is_none_or(|want| want == test.binary_mention)
        && c.in_macro.as_ref().is_none_or(|m| test.macros.contains(m))
        && c
            .call_prefix
            .as_ref()
            .is_none_or(|p| test.calls.iter().any(|call| call.starts_with(p.as_str())))
        && c.path
            .as_ref()
            .is_none_or(|glob| test_kinds::glob_matches(glob, &test.path))
        && c.component.as_ref().is_none_or(|folders| {
            folders
                .iter()
                .any(|f| test.path.strip_prefix(f.as_str()).is_some_and(|r| r.starts_with('/')))
        })
        && c
            .string_contains
            .as_ref()
            .is_none_or(|s| test.strings.iter().any(|lit| lit.contains(s.as_str())))
}

/// The file of a report case as the term File of a case says: `\` read as `/`, a leading `./` dropped, an
/// absolute path under the top folder made relative to it; none when the case has no file or its absolute
/// path is outside the top folder.
fn case_file(top: &std::path::Path, file: Option<&str>) -> Option<String> {
    let file = file?.replace('\\', "/");
    let file = file.strip_prefix("./").unwrap_or(&file);
    let relative = if file.starts_with('/') {
        let canonical = top.canonicalize().ok();
        [Some(top), canonical.as_deref()]
            .into_iter()
            .flatten()
            .find_map(|root| std::path::Path::new(file).strip_prefix(root).ok())
            .and_then(|rest| rest.to_str())
            .map(str::to_string)
    } else {
        Some(file.to_string())
    };
    relative.filter(|f| !f.is_empty())
}

/// `tests` and then the report-only tests of the cases of the report of `[check] report` (STP-54): the
/// cases with a file and then the others, each in report order, match the first free test of equal name
/// (of their file when they have one); an unmatched case is a test of its own. A missing report adds
/// nothing, an unreadable one adds a warning. The second list holds, for each returned test, the case it
/// counts for (none for a parsed test with no case).
fn with_report(
    top: &std::path::Path,
    tests: Vec<FoundTest>,
) -> Result<(Vec<FoundTest>, Vec<Option<stapel_core::junit::Case>>), Fail> {
    let alone = |tests: Vec<FoundTest>| {
        let none = vec![None; tests.len()];
        (tests, none)
    };
    let mut tests = tests;
    let report = test_kinds::project_table(top)?
        .and_then(|mut table| table.remove("check"))
        .and_then(|check| check.get("report").and_then(|r| r.as_str().map(str::to_string)));
    let Some(report) = report else {
        return Ok(alone(tests));
    };
    let path = top.join(&report);
    let read = std::fs::File::open(&path).map_err(|e| (e.kind(), e.to_string())).and_then(|mut f| {
        stapel_core::junit::read_open_report(&mut f)
            .map_err(|e| (std::io::ErrorKind::InvalidData, e))
    });
    let bytes = match read {
        Ok(bytes) => bytes,
        Err((std::io::ErrorKind::NotFound, _)) => return Ok(alone(tests)),
        Err((_, e)) => {
            warn!("warning: {report}: {e}; the report adds no tests");
            return Ok(alone(tests));
        }
    };
    let suites = match stapel_core::junit::read_report(&bytes) {
        Ok(suites) => suites,
        Err(e) => {
            warn!("warning: {report}: {e}; the report adds no tests");
            return Ok(alone(tests));
        }
    };
    let cases: Vec<(Option<String>, &stapel_core::junit::Case)> = suites
        .iter()
        .flat_map(|s| s.cases.iter())
        .map(|c| (case_file(top, c.file.as_deref()), c))
        .collect();
    let parsed = tests.len();
    let mut taken = vec![false; parsed];
    let mut matched = vec![false; parsed];
    let mut case_of: Vec<Option<stapel_core::junit::Case>> = vec![None; parsed];
    let mut extra = Vec::new();
    let mut own = Vec::new();
    let with_file = cases.iter().filter(|c| c.0.is_some());
    let without = cases.iter().filter(|c| c.0.is_none());
    for (file, case) in with_file.chain(without) {
        let name = case.name.as_str();
        let in_file = |i: usize| file.as_ref().is_none_or(|f| tests[i].path == *f);
        let plain = (0..parsed)
            .find(|&i| !taken[i] && !tests[i].template && tests[i].name == name && in_file(i));
        let template = || {
            (0..parsed)
                .find(|&i| tests[i].template && in_file(i) && template_matches(&tests[i].name, name))
        };
        if let Some(i) = plain {
            taken[i] = true;
            case_of[i] = Some((*case).clone());
        } else if let Some(i) = template() {
            // A template test counts once per matched case; the first match is the test itself.
            if matched[i] {
                extra.push((tests[i].clone(), (*case).clone()));
            } else {
                case_of[i] = Some((*case).clone());
            }
            matched[i] = true;
        } else {
            own.push((FoundTest {
                path: file.clone().unwrap_or_default(),
                line: 0,
                name: name.to_string(),
                place: test_kinds::Place::Src,
                binary_mention: false,
                macros: Vec::new(),
                calls: Vec::new(),
                strings: Vec::new(),
                template: false,
                mark: None,
                mark_line: None,
                package: String::new(),
                target: None,
                libtest: name.to_string(),
            }, (*case).clone()));
        }
    }
    for (test, case) in extra.into_iter().chain(own) {
        tests.push(test);
        case_of.push(Some(case));
    }
    Ok((tests, case_of))
}

/// The pair of a test: the index of its level (the list length for no level) and that of its technique.
fn pair_of(kinds: &test_kinds::Kinds, test: &FoundTest) -> (usize, usize) {
    let index = |list: &[String], found: Option<&str>| {
        found
            .and_then(|f| list.iter().position(|n| n == f))
            .unwrap_or(list.len())
    };
    (
        index(&kinds.levels, level_for(kinds, test)),
        index(&kinds.techniques, technique_for(kinds, test)),
    )
}

/// The time, failures and skips of the cases of the report, each for the pair of its test (STP-54).
fn case_runs(
    kinds: &test_kinds::Kinds,
    tests: &[FoundTest],
    cases: &[Option<stapel_core::junit::Case>],
    runs: &mut Runs,
) {
    for (test, case) in tests.iter().zip(cases) {
        let Some(case) = case else { continue };
        let (level, technique) = pair_of(kinds, test);
        runs.times.push((level, technique, case.time));
        match case.outcome {
            stapel_core::junit::Outcome::Failed => runs
                .failed
                .push((level, technique, format!("{} {}", shown(test), case.name))),
            stapel_core::junit::Outcome::Skipped => runs.not_run.push((level, technique)),
            stapel_core::junit::Outcome::Passed => {}
        }
    }
}

/// Whether `text` matches the template title `name`: `%s`, `%d`, `%i`, `%p`, `%j`, `%o`, `%#`, `$a`,
/// `$a.b` and `${…}` match one or more characters, `%%` matches `%`, every other character itself. The
/// match keeps two positions and the last wildcard, so its time is at most the product of the lengths.
fn template_matches(name: &str, text: &str) -> bool {
    enum Piece {
        Char(char),
        One,
        Star,
    }
    let chars: Vec<char> = name.chars().collect();
    let mut pieces = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let wildcard = match chars[at] {
            '%' => match chars.get(at + 1) {
                Some('%') => {
                    pieces.push(Piece::Char('%'));
                    at += 2;
                    continue;
                }
                Some('s' | 'd' | 'i' | 'p' | 'j' | 'o' | '#') => Some(2),
                _ => None,
            },
            '$' => match chars.get(at + 1) {
                Some('{') => chars[at..]
                    .iter()
                    .position(|c| *c == '}')
                    .map(|end| end + 1),
                Some(c) if c.is_alphabetic() || *c == '_' || *c == '$' => {
                    let mut end = at + 1;
                    while end < chars.len()
                        && (chars[end].is_alphanumeric()
                            || chars[end] == '_'
                            || chars[end] == '$'
                            || (chars[end] == '.'
                                && chars
                                    .get(end + 1)
                                    .is_some_and(|c| c.is_alphanumeric() || *c == '_' || *c == '$')))
                    {
                        end += 1;
                    }
                    Some(end - at)
                }
                _ => None,
            },
            _ => None,
        };
        match wildcard {
            Some(len) => {
                pieces.push(Piece::One);
                pieces.push(Piece::Star);
                at += len;
            }
            None => {
                pieces.push(Piece::Char(chars[at]));
                at += 1;
            }
        }
    }
    let text: Vec<char> = text.chars().collect();
    let (mut p, mut t) = (0, 0);
    let mut last: Option<(usize, usize)> = None;
    while t < text.len() {
        match pieces.get(p) {
            Some(Piece::Star) => {
                last = Some((p, t));
                p += 1;
            }
            Some(Piece::One) => {
                p += 1;
                t += 1;
            }
            Some(Piece::Char(c)) if *c == text[t] => {
                p += 1;
                t += 1;
            }
            _ => match last {
                Some((star, from)) => {
                    p = star + 1;
                    t = from + 1;
                    last = Some((star, from + 1));
                }
                None => return false,
            },
        }
    }
    pieces[p..].iter().all(|piece| matches!(piece, Piece::Star))
}

/// The `<path>:<line>` of `test` as the term Report-only test says: `-` for no file and for no line.
pub(crate) fn shown(test: &FoundTest) -> String {
    let path = if test.path.is_empty() { "-" } else { &test.path };
    if test.line == 0 {
        format!("{path}:-")
    } else {
        format!("{path}:{}", test.line)
    }
}

/// The level and the technique that a mark line `// stapel: level=<name> technique=<name>` gives: one
/// pair or both, in any order, each key once, pairs apart by spaces; the white space at both ends of the
/// line is trimmed; none for any other text.
fn mark_kinds(mark: &str) -> Option<(Option<&str>, Option<&str>)> {
    let rest = mark.trim().strip_prefix("// stapel: ")?;
    let (mut level, mut technique) = (None, None);
    let mut any = false;
    for pair in rest.split(' ').filter(|p| !p.is_empty()) {
        let (key, value) = pair.split_once('=')?;
        let slot = match key {
            "level" => &mut level,
            "technique" => &mut technique,
            _ => return None,
        };
        if value.is_empty()
            || value.contains(char::is_whitespace)
            || slot.replace(value).is_some()
        {
            return None;
        }
        any = true;
    }
    any.then_some((level, technique))
}

/// The lines `unknown-mark <path>:<line> <text>` for each `// stapel:` comment that gives no kind: one
/// above no test, one of another form, one that names a level or technique `kinds` does not know. In
/// path and line order.
fn unknown_marks(
    kinds: &test_kinds::Kinds,
    tests: &[FoundTest],
    comments: &[crate::index::MarkComment],
) -> Vec<String> {
    let mut sorted: Vec<&crate::index::MarkComment> = comments.iter().collect();
    sorted.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()).then(a.line.cmp(&b.line)));
    sorted
        .into_iter()
        .filter(|c| {
            let above_test = tests
                .iter()
                .any(|t| t.path == c.path && t.mark_line == Some(c.line));
            let known = |list: &[String], name: Option<&str>| {
                name.is_none_or(|n| list.iter().any(|k| k == n))
            };
            let good = mark_kinds(&c.text).is_some_and(|(level, technique)| {
                known(&kinds.levels, level) && known(&kinds.techniques, technique)
            });
            !(above_test && good)
        })
        .map(|c| format!("unknown-mark {}:{} {}", c.path, c.line, c.text.trim()))
        .collect()
}

/// The kinds of the mark of `test` when it gives some and `kinds` knows every name it gives.
fn known_mark<'a>(
    kinds: &test_kinds::Kinds,
    test: &'a FoundTest,
) -> Option<(Option<&'a str>, Option<&'a str>)> {
    let (level, technique) = test.mark.as_deref().and_then(mark_kinds)?;
    let known = |list: &[String], name: Option<&str>| name.is_none_or(|n| list.iter().any(|k| k == n));
    (known(&kinds.levels, level) && known(&kinds.techniques, technique)).then_some((level, technique))
}

/// The level of `test`: the one its mark names when `kinds` knows every name of the mark, else the first
/// level rule that holds.
pub(crate) fn level_for<'a>(kinds: &'a test_kinds::Kinds, test: &'a FoundTest) -> Option<&'a str> {
    known_mark(kinds, test)
        .and_then(|(level, _)| level)
        .or_else(|| level_of(&kinds.level_rules, test))
}

/// The technique of `test`: the one its mark names when `kinds` knows every name of the mark, else the
/// first technique rule that holds.
pub(crate) fn technique_for<'a>(kinds: &'a test_kinds::Kinds, test: &'a FoundTest) -> Option<&'a str> {
    known_mark(kinds, test)
        .and_then(|(_, technique)| technique)
        .or_else(|| level_of(&kinds.technique_rules, test))
}

/// The level of `test`: the first level rule that holds, in file order.
fn level_of<'a>(rules: &'a [Rule], test: &FoundTest) -> Option<&'a str> {
    rules
        .iter()
        .find(|rule| holds(rule, test))
        .map(|rule| rule.name.as_str())
}

/// Parses and validates the project's `stapel.toml` with the config load of the other commands; it runs
/// after the refusals of the `[pyramid]` tables and before the index is read; nothing happens when the
/// project has no such file.
fn validate_config(top: &std::path::Path) -> Result<(), Fail> {
    let Some(root) = stapel_core::guard::stapel_root(top) else {
        return Ok(());
    };
    let path = root.join(".stapel/stapel.toml");
    if !path.exists() {
        return Ok(());
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|e| Fail::failed(format!("{}: {e}", path.display())))?;
    stapel_core::config::Config::parse(&text)
        .map_err(|e| Fail::failed(format!(".stapel/stapel.toml: {e}")))?;
    Ok(())
}

/// The `[check]` section of the project's `stapel.toml`; the default one when the project has none.
pub(crate) fn check_settings(top: &std::path::Path) -> Result<stapel_core::config::Check, Fail> {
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

/// The refusal of a run that would start a Command that is not Trusted (STP-80 AC-15, AC-16).
pub(crate) const NOT_TRUSTED: &str =
    "the commands of .stapel/stapel.toml are not trusted in this clone; run stapel trust";

/// Whether, in an agent's shell, the Commands of the repository at `top` are not Trusted and one of them
/// has a key that starts with one of `prefixes`. A `stapel.toml` that does not load is no case: the
/// caller reports it as before.
pub(crate) fn waits_for_trust(top: &std::path::Path, prefixes: &[&str]) -> bool {
    if !stapel_core::identity::in_agent_shell() {
        return false;
    }
    let Ok(config) = crate::repo::load(top) else {
        return false;
    };
    let all = stapel_core::trust::commands(&config);
    all.iter().any(|(key, _)| prefixes.iter().any(|p| key.starts_with(p)))
        && !stapel_core::trust::is_trusted(top, &all)
}

/// `Err` with the refusal (exit 2) when `waits_for_trust`.
pub(crate) fn require_trust(top: &std::path::Path, prefixes: &[&str]) -> Result<(), Fail> {
    if waits_for_trust(top, prefixes) {
        return Err(Fail::refused(NOT_TRUSTED));
    }
    Ok(())
}

/// The `[check] runner` of the raw TOML of the project's `stapel.toml`; `cargo` when it has none. A
/// `stapel.toml` that is not TOML is refused.
pub(crate) fn runner_of(top: &std::path::Path) -> Result<String, Fail> {
    let runner = test_kinds::project_table(top)?
        .and_then(|mut table| table.remove("check"))
        .and_then(|check| check.get("runner").and_then(|r| r.as_str().map(str::to_string)));
    Ok(runner.unwrap_or_else(|| "cargo".to_string()))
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

/// Starts `cmd` in its own process group, so that a kill reaches what cargo started.
pub(crate) fn spawn_in_group(cmd: &mut std::process::Command) -> Result<std::process::Child, Fail> {
    use std::os::unix::process::CommandExt;
    cmd.process_group(0)
        .spawn()
        .map_err(|e| Fail::refused(format!("pyramid: cargo did not start: {e}")))
}

/// Waits for `child` until `deadline`; at the deadline the whole group of the child is killed and the
/// result is none.
pub(crate) fn wait_or_kill(
    child: &mut std::process::Child,
    deadline: std::time::Instant,
) -> Option<std::process::ExitStatus> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            _ => {
                let _ = std::process::Command::new("kill")
                    .args(["-KILL", "--", &format!("-{}", child.id())])
                    .stderr(std::process::Stdio::null())
                    .status();
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

/// One run per pair of level and technique and per cargo target that holds tests of the pair, with their
/// libtest names and `--exact`, each name in one run only; the settings `jobs` and `test_threads` of
/// `[check]` are passed as `stapel check` does. Returns the time of each run with the indexes of its pair
/// (level, technique; the list length for none): the seconds of the libtest lines `finished in <x>s`,
/// the wall time of the run when it prints none; the failed tests and the runs that exited non-zero.
/// The runs of the tests, in run order: the key is the indexes of the pair, the package and the target.
type Plan<'a> = std::collections::BTreeMap<(usize, usize, &'a str, &'a Target), Vec<&'a FoundTest>>;

fn plan<'a>(kinds: &test_kinds::Kinds, tests: &'a [FoundTest]) -> Plan<'a> {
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
    let mut runs: Plan<'a> = Default::default();
    for test in sorted {
        let Some(target) = &test.target else { continue };
        // A libtest name of a target is named in the run of the pair of its first test only.
        if !taken.insert((test.package.as_str(), target, test.libtest.as_str())) {
            continue;
        }
        let level = index(&kinds.levels, level_for(kinds, test));
        let technique = index(&kinds.techniques, technique_for(kinds, test));
        runs.entry((level, technique, test.package.as_str(), target))
            .or_default()
            .push(test);
    }
    runs
}

fn run_targets(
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
        let seconds = finished_in(&stdout).unwrap_or(wall);
        times.push((level, technique, seconds));
        // The tests with a `FAILED` line failed; in a run that exits non-zero so did each test with no
        // line at all.
        let exited_ok = output.status.success();
        let (reported, failed_names, ignored_names) = test_lines(&stdout);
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
    output: &str,
) -> (
    std::collections::BTreeSet<&str>,
    std::collections::BTreeSet<&str>,
    std::collections::BTreeSet<&str>,
) {
    let mut reported = std::collections::BTreeSet::new();
    let mut failed = std::collections::BTreeSet::new();
    let mut ignored = std::collections::BTreeSet::new();
    for line in stapel_core::runner::own_lines(output) {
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

/// What the runs of `run_targets` found.
struct Runs {
    /// The time of each run with the indexes of its pair.
    times: Vec<(usize, usize, f64)>,
    /// Each failed test with the indexes of its pair and its `failed:` text, `<path>:<line> <name>`.
    failed: Vec<(usize, usize, String)>,
    /// The pair of each test that was not run (ignored, or not reported by a run that exits 0).
    not_run: Vec<(usize, usize)>,
    /// The line for each run that exited non-zero.
    exits: Vec<String>,
    /// Where the time limit stopped the work (`the build`, `the run of <place>`), none when it did not.
    limit: Option<String>,
    /// The pairs of the runs that did not finish or did not start.
    pending: Vec<(usize, usize)>,
}

/// The run of a junit project (STP-53): the old report is removed and the command of `[check] command`
/// runs once with the word `{file}` left out. The cases of the report come later, from `with_report`.
fn run_junit(
    top: &std::path::Path,
    check: &stapel_core::config::Check,
    lock: &Option<crate::cargo::CargoLock>,
    deadline: std::time::Instant,
) -> Result<Runs, Fail> {
    let (Some(command), Some(report)) = (check.command.as_deref(), check.report.as_deref()) else {
        return Err(Fail::refused(
            "pyramid: [check] command and report are needed for the junit runner",
        ));
    };
    let mut runs = Runs {
        times: Vec::new(),
        failed: Vec::new(),
        not_run: Vec::new(),
        exits: Vec::new(),
        limit: None,
        pending: Vec::new(),
    };
    let path = top.join(report);
    stapel_core::safe_write::check(top, &path).map_err(Fail::failed)?;
    match std::fs::remove_file(&path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(Fail::failed(format!("pyramid: {report}: {e}"))),
    }
    let words: Vec<&str> = command
        .split(' ')
        .filter(|w| !w.is_empty() && *w != "{file}")
        .collect();
    let Some((program, rest)) = words.split_first() else {
        return Err(Fail::refused("pyramid: check.command is empty"));
    };
    let mut cmd = std::process::Command::new(program);
    cmd.args(rest)
        .current_dir(top)
        .env("JEST_JUNIT_REPORT_TEST_SUITE_ERRORS", "true");
    if lock.is_some() {
        cmd.env(crate::cargo::HELD_MARK, std::process::id().to_string());
    }
    let to_stderr = crate::out::stderr_duplicate()
        .map_err(|e| Fail::failed(format!("pyramid: standard error: {e}")))?;
    let to_stderr_too = to_stderr
        .try_clone()
        .map_err(|e| Fail::failed(format!("pyramid: standard error: {e}")))?;
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::from(to_stderr))
        .stderr(std::process::Stdio::from(to_stderr_too));
    let mut child = {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0)
            .spawn()
            .map_err(|e| Fail::refused(format!("pyramid: the command did not start: {e}")))?
    };
    let Some(status) = wait_or_kill(&mut child, deadline) else {
        runs.limit = Some("the junit run".to_string());
        return Ok(runs);
    };
    let suites = match std::fs::read(&path) {
        Ok(bytes) => stapel_core::junit::read_report(&bytes)
            .map_err(|e| format!("pyramid: the report {report}: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(format!("pyramid: {report}: no report"))
        }
        Err(e) => Err(format!("pyramid: the report {report}: {e}")),
    };
    let has_failure = suites.as_ref().is_ok_and(|suites| {
        suites
            .iter()
            .flat_map(|s| s.cases.iter())
            .any(|c| c.outcome == stapel_core::junit::Outcome::Failed)
    });
    if !status.success() && !has_failure {
        let code = status
            .code()
            .map_or_else(|| "by a signal".to_string(), |c| c.to_string());
        runs.exits
            .push(format!("pyramid: the junit command exited {code}"));
    }
    if let Err(e) = suites {
        runs.exits.push(e);
    }
    Ok(runs)
}

/// The seconds of the last libtest line `test result: … finished in <x>s` of `output`, with the captured
/// output of failing tests left out; none when it has no such line.
fn finished_in(output: &str) -> Option<f64> {
    stapel_core::runner::own_lines(output)
        .filter(|l| l.starts_with("test result:"))
        .filter_map(|line| {
            let (_, tail) = line.rsplit_once("finished in ")?;
            tail.trim().strip_suffix('s')?.parse::<f64>().ok()
        })
        .last()
}

/// The target of `[pyramid.target]`: per level of the rule file, in its order, the range `[low, high]` in
/// whole percents; a level not named has `[0, 100]`. `None` when the project names no target.
pub fn read_target(
    top: &std::path::Path,
    kinds: &test_kinds::Kinds,
) -> Result<Option<Vec<(String, i64, i64)>>, Fail> {
    let Some(project) = test_kinds::project_table(top)? else {
        return Ok(None);
    };
    read_target_in(&project, kinds)
}

/// The target form (STP-64) of a project table: `tolerance <t>; <level> <low>-<high>, ...`, or `none`
/// when it names no target.
pub fn form_in(
    project: &toml::Table,
    kinds: &test_kinds::Kinds,
) -> Result<String, Fail> {
    let Some(ranges) = read_target_in(project, kinds)? else {
        return Ok("none".into());
    };
    let tolerance = project
        .get("pyramid")
        .and_then(|p| p.get("tolerance"))
        .and_then(|t| t.as_integer())
        .unwrap_or(5);
    Ok(stapel_core::records::target_form(tolerance, &ranges))
}

/// `read_target` for a project table that is already read.
pub fn read_target_in(
    project: &toml::Table,
    kinds: &test_kinds::Kinds,
) -> Result<Option<Vec<(String, i64, i64)>>, Fail> {
    let Some(pyramid) = project.get("pyramid") else {
        return Ok(None);
    };
    let Some(pyramid) = pyramid.as_table() else {
        return Ok(None);
    };
    let fault = |key: &str, reason: &str| Fail::refused(format!("stapel.toml: pyramid.{key}: {reason}"));
    const WHOLE: &str = "not a whole number from 0 to 100";
    if let Some(tolerance) = pyramid.get("tolerance") {
        match tolerance.as_integer() {
            Some(n) if (0..=100).contains(&n) => {}
            _ => return Err(fault("tolerance", WHOLE)),
        }
    }
    let Some(target) = pyramid.get("target") else {
        return Ok(None);
    };
    let table = target
        .as_table()
        .ok_or_else(|| fault("target", "is not a table"))?;
    if table.is_empty() {
        return Ok(None);
    }
    if let Some(name) = table.keys().find(|k| !kinds.levels.contains(k)) {
        return Err(fault(&format!("target.{name}"), "unknown level"));
    }
    let mut ranges = Vec::new();
    for level in &kinds.levels {
        let Some(value) = table.get(level) else {
            ranges.push((level.clone(), 0, 100));
            continue;
        };
        let key = format!("target.{level}");
        let pair = value
            .as_array()
            .filter(|a| a.len() == 2)
            .ok_or_else(|| fault(&key, "not a list of two bounds [low, high]"))?;
        let mut bounds = [0i64; 2];
        for (slot, bound) in bounds.iter_mut().zip(pair) {
            match bound.as_integer() {
                Some(n) if (0..=100).contains(&n) => *slot = n,
                _ => return Err(fault(&key, WHOLE)),
            }
        }
        let (low, high) = (bounds[0], bounds[1]);
        if low > high {
            return Err(fault(&key, "low above high"));
        }
        ranges.push((level.clone(), low, high));
    }
    let lows: i64 = ranges.iter().map(|r| r.1).sum();
    let highs: i64 = ranges.iter().map(|r| r.2).sum();
    if lows > 100 {
        return Err(fault("target", "lows sum above 100"));
    }
    if highs < 100 {
        return Err(fault("target", "highs sum below 100"));
    }
    let has_dir = project
        .get("guards")
        .and_then(|g| g.get("dir"))
        .is_some_and(|d| d.as_str().is_some_and(|s| !s.is_empty()));
    if !has_dir {
        return Err(fault("target", "a target needs [guards] dir"));
    }
    if !project.contains_key("check") {
        return Err(fault("target", "a target needs [check]"));
    }
    Ok(Some(ranges))
}

/// The refusals of the `[pyramid]` tables for `stapel check`, before any run; nothing when the project
/// has no `[pyramid]` table.
pub fn refuse_bad_target(top: &std::path::Path) -> Result<(), Fail> {
    if !test_kinds::project_table(top)?.is_some_and(|t| t.contains_key("pyramid")) {
        return Ok(());
    }
    let junit = runner_of(top)? == "junit";
    let kinds = test_kinds::load(top, if junit { "junit" } else { "cargo" })?;
    read_target(top, &kinds).map(|_| ())
}

/// The known level and technique names of the project's runner, with the project's additions; `None`
/// when the rule file cannot be read.
pub fn known_names(top: &std::path::Path) -> Option<(Vec<String>, Vec<String>)> {
    let junit = runner_of(top).ok()? == "junit";
    let kinds = test_kinds::load(top, if junit { "junit" } else { "cargo" }).ok()?;
    Some((kinds.levels, kinds.techniques))
}

/// Whether the project names a target, so that `stapel check` has a pyramid guard; false for a project with
/// no valid target (the refusals come before).
pub fn has_target(top: &std::path::Path) -> bool {
    let Ok(junit) = runner_of(top).map(|r| r == "junit") else {
        return false;
    };
    test_kinds::load(top, if junit { "junit" } else { "cargo" })
        .ok()
        .and_then(|kinds| read_target(top, &kinds).ok())
        .is_some_and(|target| target.is_some())
}

/// The note of a project with no `[pyramid.target]` table (STP-64 AC-5), on stderr.
pub fn note_no_target(top: &std::path::Path) {
    let named = std::fs::read_to_string(top.join(".stapel/stapel.toml"))
        .ok()
        .and_then(|text| text.parse::<toml::Table>().ok())
        .is_some_and(|t| t.get("pyramid").and_then(|p| p.get("target")).is_some());
    if !named {
        warn!("note: no pyramid target; see stapel pyramid propose");
    }
}

/// Like `has_target`, but a bad target is a refusal (STP-57 AC-2), not "no target".
pub fn target_or_refusal(top: &std::path::Path) -> Result<bool, Fail> {
    // "No target" is decided first: a bad tolerance or a bad rule alone changes nothing.
    let has_table = test_kinds::project_table(top)?
        .and_then(|t| t.get("pyramid")?.get("target").cloned())
        .is_some();
    if !has_table {
        return Ok(false);
    }
    // With a target, a runner or a rule file that cannot be read is the refusal of `stapel check`.
    let junit = runner_of(top)? == "junit";
    let kinds = test_kinds::load(top, if junit { "junit" } else { "cargo" })?;
    read_target(top, &kinds).map(|target| target.is_some())
}

/// The tests that `stapel pyramid` counts in the tree at `top`.
///
/// With `store` false the index cache is not written (the spec pack of STP-61 changes no file but its pack).
pub(crate) fn counted_tests(
    top: &std::path::Path,
    junit: bool,
    store: bool,
) -> Result<Vec<FoundTest>, Fail> {
    if junit {
        crate::index::junit_tests(top, store)
            .and_then(|(found, _)| with_report(top, found))
            .map(|(tests, _)| tests)
    } else {
        crate::index::compiled_tests(top, store).map(|(found, _)| found)
    }
}

/// The count of the tests of each level of `kinds`, in its order.
pub(crate) fn counts_of(kinds: &test_kinds::Kinds, tests: &[FoundTest]) -> Vec<i128> {
    kinds
        .levels
        .iter()
        .map(|level| {
            tests
                .iter()
                .filter(|t| level_for(kinds, t) == Some(level.as_str()))
                .count() as i128
        })
        .collect()
}

/// The distance of a level with `count` tests of `sum` from its range, in points, as a fraction
/// `(numerator, denominator)` so that comparisons are exact.
pub(crate) fn distance_of(count: i128, sum: i128, low: i64, high: i64) -> (i128, i128) {
    if sum == 0 {
        return (0, 1);
    }
    let below = i128::from(low) * sum - 100 * count;
    let above = 100 * count - i128::from(high) * sum;
    (below.max(above).max(0), sum)
}

/// A warning line on stderr for each level whose share is outside its range (AC-7).
fn warn_outside(ranges: &[(String, i64, i64)], counts: &[i128]) {
    let sum: i128 = counts.iter().sum();
    for (at, (level, low, high)) in ranges.iter().enumerate() {
        if distance_of(counts[at], sum, *low, *high).0 > 0 {
            let share = counts[at] as f64 * 100.0 / sum as f64;
            warn!("warning: pyramid: {level} share {share:.1} outside {low}-{high}");
        }
    }
}

pub(crate) fn shown_distance(d: (i128, i128)) -> String {
    format!("{:.1}", d.0 as f64 / d.1 as f64)
}

/// The counts of the baseline file text: one count for each level of `kinds`, an absent level 0.
pub(crate) fn read_baseline(text: &str, kinds: &test_kinds::Kinds) -> Result<Vec<i128>, String> {
    let table: toml::Table = text.parse().map_err(|e: toml::de::Error| {
        e.message().to_string()
    })?;
    let levels = match table.get("levels") {
        None => return Err("no [levels] table".to_string()),
        Some(v) => v.as_table().ok_or("levels is not a table")?,
    };
    if let Some(name) = levels.keys().find(|k| !kinds.levels.contains(k)) {
        return Err(format!("{name} is no level"));
    }
    kinds
        .levels
        .iter()
        .map(|level| match levels.get(level) {
            None => Ok(0),
            Some(v) => match v.as_integer() {
                Some(n) if n >= 0 => Ok(i128::from(n)),
                _ => Err(format!("{level} is not a whole number of 0 or more")),
            },
        })
        .collect()
}

/// Writes the baseline file; a symbolic link on its path is refused.
fn store(target: &std::path::Path, file: &str) -> Result<(), String> {
    stapel_core::safe_write::check_here(target)?;
    target
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(target, file))
        .map_err(|e| e.to_string())
}

/// The pyramid guard of `stapel check` (STP-57): counts the tests of the check copy at `copy`, compares
/// them with the baseline text of HEAD (none: no baseline) and prints its lines. Returns whether the guard
/// passes and the record field `pyramid`. With no baseline at HEAD, `in_base` tells that the base commit
/// has one, which the ticket removed.
pub fn guard(
    copy: &std::path::Path,
    path: &str,
    baseline: Option<String>,
    odd: Option<&str>,
    base: Option<String>,
    write: Option<&std::path::Path>,
    head: &str,
) -> (bool, serde_json::Value) {
    let error = |why: String| {
        say!("pyramid: fail: {why}");
        (false, serde_json::json!({"outcome": "error", "worse": []}))
    };
    let junit = match runner_of(copy) {
        Ok(r) => r == "junit",
        Err(e) => return error(e.message),
    };
    let kinds = match test_kinds::load(copy, if junit { "junit" } else { "cargo" }) {
        Ok(k) => k,
        Err(e) => return error(e.message),
    };
    let ranges = match read_target(copy, &kinds) {
        Ok(Some(r)) => r,
        Ok(None) => return (true, serde_json::json!({"outcome": "pass", "worse": []})),
        Err(e) => return error(e.message),
    };
    let tests = match counted_tests(copy, junit, true) {
        Ok(t) => t,
        Err(e) => return error(e.message),
    };
    let counts = counts_of(&kinds, &tests);
    let mut counts_json = serde_json::Map::new();
    for (level, count) in kinds.levels.iter().zip(&counts) {
        counts_json.insert(level.clone(), serde_json::json!(*count as u64));
    }
    // The tests with no level (STP-64): the flag of a growing share of them reads this field.
    let no_level = tests.iter().filter(|t| level_for(&kinds, t).is_none()).count() as u64;
    let tolerance = test_kinds::project_table(copy)
        .ok()
        .flatten()
        .and_then(|t| t.get("pyramid")?.get("tolerance")?.as_integer())
        .unwrap_or(5);
    if let Some(reason) = odd {
        say!("pyramid: fail: bad baseline {path}: {reason}");
        return (
            false,
            serde_json::json!({"outcome": "bad-baseline", "worse": []}),
        );
    }
    let in_base = base.is_some();
    // The base commit's baseline with counts above 0 (an unreadable one counts as none).
    let base_live = base
        .as_deref()
        .and_then(|t| read_baseline(t, &kinds).ok())
        .is_some_and(|b| b.iter().sum::<i128>() > 0);
    if baseline.is_none() && in_base {
        say!("pyramid: fail: baseline removed in this ticket: {path}");
        return (
            false,
            serde_json::json!({"outcome": "removed", "counts": counts_json, "no_level": no_level, "worse": []}),
        );
    }
    // No baseline, or a baseline of no tests with a level (AC-18): the pass of AC-5, with the first
    // baseline written when the tree is at HEAD.
    let first_baseline = || {
        let mut file = String::from("[levels]\n");
        for (level, count) in kinds.levels.iter().zip(&counts) {
            file.push_str(&format!("{level} = {count}\n"));
        }
        let mut wrote = false;
        match write {
            Some(target) => match store(target, &file) {
                Ok(()) => {
                    wrote = true;
                    say!("pyramid: pass, baseline written to {path}; commit it")
                }
                Err(e) => say!("pyramid: pass; baseline not written: {e}"),
            },
            None if head.is_empty() => say!("pyramid: pass"),
            None => say!("pyramid: pass; baseline not written: checked {head} is not HEAD"),
        }
        warn_outside(&ranges, &counts);
        (
            true,
            serde_json::json!({"outcome": "pass", "counts": counts_json, "no_level": no_level, "worse": [], "wrote": wrote}),
        )
    };
    let Some(text) = baseline else {
        return first_baseline();
    };
    let before = match read_baseline(&text, &kinds) {
        Ok(b) => b,
        Err(reason) => {
            say!("pyramid: fail: bad baseline {path}: {reason}");
            return (
                false,
                serde_json::json!({"outcome": "bad-baseline", "worse": []}),
            );
        }
    };
    let (sum_now, sum_then): (i128, i128) = (counts.iter().sum(), before.iter().sum());
    if sum_then == 0 && base_live {
        // The ticket emptied a baseline that the base commit has (AC-18): removed, as AC-16.
        say!("pyramid: fail: baseline removed in this ticket: {path}");
        return (
            false,
            serde_json::json!({"outcome": "removed", "counts": counts_json, "no_level": no_level, "worse": []}),
        );
    }
    if sum_then == 0 {
        return first_baseline();
    }
    let mut worse: Vec<String> = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    let (mut grew, mut shrank) = (false, false);
    for (at, (level, low, high)) in ranges.iter().enumerate() {
        let now = distance_of(counts[at], sum_now, *low, *high);
        let then = distance_of(before[at], sum_then, *low, *high);
        grew |= now.0 * then.1 > then.0 * now.1;
        shrank |= now.0 * then.1 < then.0 * now.1;
        // now > then + tolerance, with the fractions made equal.
        if now.0 * then.1 > then.0 * now.1 + i128::from(tolerance) * now.1 * then.1 {
            worse.push(level.clone());
            lines.push(format!(
                "pyramid: {level} distance {} baseline {} tolerance {tolerance}",
                shown_distance(now),
                shown_distance(then)
            ));
        }
    }
    let mut wrote = false;
    if worse.is_empty() {
        warn_outside(&ranges, &counts);
        if grew || !shrank || sum_now == 0 {
            say!("pyramid: pass");
        } else {
            let mut file = String::from("[levels]\n");
            for (level, count) in kinds.levels.iter().zip(&counts) {
                file.push_str(&format!("{level} = {count}\n"));
            }
            match write {
                Some(target) => match store(target, &file) {
                    Ok(()) => {
                        wrote = true;
                        say!("pyramid: pass, baseline tightened in {path}; commit it")
                    }
                    Err(e) => say!("pyramid: pass; baseline not tightened: {e}"),
                },
                None if head.is_empty() => say!("pyramid: pass"),
                None => say!("pyramid: pass; baseline not written: checked {head} is not HEAD"),
            }
        }
    } else {
        say!("pyramid: fail");
        for line in &lines {
            say!("{line}");
        }
    }
    let outcome = if worse.is_empty() { "pass" } else { "worse" };
    (
        worse.is_empty(),
        serde_json::json!({"outcome": outcome, "counts": counts_json, "no_level": no_level, "worse": worse, "wrote": wrote}),
    )
}

/// The guard run of `stapel suite` (STP-63): the pyramid guard on the working tree at `top` with the
/// baseline file `<guards dir>/pyramid.toml` of the working tree and no write. Prints the guard lines,
/// nothing when the project names no target; returns whether the guard passes.
pub fn guard_run(top: &std::path::Path) -> bool {
    if !has_target(top) {
        return true;
    }
    let dir = test_kinds::project_table(top)
        .ok()
        .flatten()
        .and_then(|t| Some(t.get("guards")?.get("dir")?.as_str()?.to_string()))
        .unwrap_or_default();
    let path = format!("{}/pyramid.toml", dir.strip_suffix('/').unwrap_or(&dir));
    let (baseline, odd) = match std::fs::symlink_metadata(top.join(&path)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            say!("pyramid: no baseline at {path}");
            return true;
        }
        Err(e) => (None, Some(e.to_string())),
        Ok(m) if m.is_dir() => (None, Some("a folder".to_string())),
        Ok(m) if m.file_type().is_symlink() => (None, Some("a symbolic link".to_string())),
        Ok(_) => match std::fs::read_to_string(top.join(&path)) {
            Ok(text) => (Some(text), None),
            Err(e) => (None, Some(e.to_string())),
        },
    };
    guard(top, &path, baseline, odd.as_deref(), None, None, "").0
}

/// The guard run in the warning form (STP-63): each guard line but `pyramid: pass` gets `warning: `
/// before it. The result of the guard is dropped.
pub fn guard_run_warned(top: &std::path::Path) {
    let (_, text) = crate::out::capture(|| guard_run(top));
    for line in text.lines() {
        if line == "pyramid: pass" {
            say!("{line}");
        } else {
            say!("warning: {line}");
        }
    }
}

/// Reads the rule file, which comes before the index, and prints the counts; with `time` the tests
/// are built first (STP-53).
pub fn run(list: bool, time: bool) -> Result<(), Fail> {
    let top = crate::index::toplevel()?;
    let junit = runner_of(&top)? == "junit";
    if time {
        require_trust(&top, &[if junit { "check.command" } else { "check.cargo" }])?;
    }
    let kinds = test_kinds::load(&top, if junit { "junit" } else { "cargo" })?;
    // After the refusals of the `[pyramid]` tables, before the index is read.
    let target = read_target(&top, &kinds)?;
    validate_config(&top)?;
    if target.is_none() {
        note_no_target(&top);
    }
    let (found, comments) = if junit {
        crate::index::junit_tests(&top, true)?
    } else {
        crate::index::compiled_tests(&top, true)?
    };
    let unknown = unknown_marks(&kinds, &found, &comments);
    let mut tests = found;
    let mut runs = None;
    let mut limit_secs = 0;
    if time {
        let check = check_settings(&top)?;
        if check.runner == "junit" {
            // One slot for the command; no cargo runs.
            let lock = crate::cargo::take("stapel pyramid --time").map_err(Fail::refused)?;
            let deadline =
                std::time::Instant::now() + std::time::Duration::from_secs(check.timeout_secs);
            runs = Some(run_junit(&top, &check, &lock, deadline)?);
        } else {
            let cargo = stapel_core::runner::resolve_cargo(check.cargo.as_deref())
                .map_err(|e| Fail::refused(format!("pyramid: cargo did not start: {e}")))?;
            // One slot for the build and all runs.
            let lock = crate::cargo::take("stapel pyramid --time").map_err(Fail::refused)?;
            // The time limit counts from here, so the wait for the slot is outside it.
            let deadline =
                std::time::Instant::now() + std::time::Duration::from_secs(check.timeout_secs);
            runs = Some(if build(&top, &check, &cargo, &lock, deadline)? {
                run_targets(&top, &check, &cargo, &lock, &kinds, &tests, deadline)?
            } else {
                Runs {
                    times: Vec::new(),
                    failed: Vec::new(),
                    not_run: Vec::new(),
                    exits: Vec::new(),
                    limit: Some("the build".to_string()),
                    pending: plan(&kinds, &tests).keys().map(|k| (k.0, k.1)).collect(),
                }
            });
        }
        limit_secs = check.timeout_secs;
    }
    if junit {
        // After the run, which writes the report.
        let (merged, cases) = with_report(&top, tests)?;
        tests = merged;
        if let Some(runs) = runs.as_mut() {
            case_runs(&kinds, &tests, &cases, runs);
        }
    }
    let times: &[(usize, usize, f64)] = runs.as_ref().map_or(&[], |r| &r.times);
    // The text after a count: the summed time of the runs of the kind and the count of its failed tests,
    // with `--time`.
    let spent = |pick: &dyn Fn(&(usize, usize)) -> bool| -> String {
        if time {
            let sum = times
                .iter()
                .filter(|t| pick(&(t.0, t.1)))
                .fold(0.0_f64, |acc, t| acc + t.2);
            let count = runs
                .as_ref()
                .map_or(0, |r| r.failed.iter().filter(|f| pick(&(f.0, f.1))).count());
            // A stopped junit run leaves no kind with a known time: every kind line is incomplete.
            let open = runs.as_ref().is_some_and(|r| {
                r.pending.iter().any(|p| pick(p)) || (junit && r.limit.is_some())
            });
            let skipped = runs
                .as_ref()
                .map_or(0, |r| r.not_run.iter().filter(|p| pick(p)).count());
            let tail = if open { " incomplete" } else { "" };
            let mut text = format!(" {sum:.1}s");
            if count > 0 {
                text.push_str(&format!(" failed {count}"));
            }
            if skipped > 0 {
                text.push_str(&format!(" not-run {skipped}"));
            }
            text.push_str(tail);
            text
        } else {
            String::new()
        }
    };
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
                level_for(&kinds, test),
                technique_for(&kinds, test),
            )
        })
        .collect();
    if list {
        for (test, level, technique) in &levelled {
            say!(
                "{} {} {} {}",
                level.unwrap_or("-"),
                technique.unwrap_or("-"),
                shown(test),
                test.name
            );
        }
    }
    for (at, level) in kinds.levels.iter().enumerate() {
        let count = levelled
            .iter()
            .filter(|(_, l, _)| *l == Some(level.as_str()))
            .count();
        say!("level {level} {count}{}", spent(&|t| t.0 == at));
    }
    for (at, technique) in kinds.techniques.iter().enumerate() {
        let count = levelled
            .iter()
            .filter(|(_, _, t)| *t == Some(technique.as_str()))
            .count();
        say!("technique {technique} {count}{}", spent(&|t| t.1 == at));
    }
    let unlevelled: Vec<&FoundTest> = levelled
        .iter()
        .filter(|(_, l, _)| l.is_none())
        .map(|(test, _, _)| *test)
        .collect();
    say!(
        "no-level {}{}",
        unlevelled.len(),
        spent(&|t| t.0 == kinds.levels.len())
    );
    say!(
        "no-technique {}{}",
        levelled.iter().filter(|(_, _, t)| t.is_none()).count(),
        spent(&|t| t.1 == kinds.techniques.len())
    );
    if let Some(ranges) = &target {
        let counts: Vec<usize> = kinds
            .levels
            .iter()
            .map(|level| {
                levelled
                    .iter()
                    .filter(|(_, l, _)| *l == Some(level.as_str()))
                    .count()
            })
            .collect();
        let sum: usize = counts.iter().sum();
        for ((level, low, high), count) in ranges.iter().zip(&counts) {
            let share = if sum == 0 {
                0.0
            } else {
                100.0 * *count as f64 / sum as f64
            };
            let distance = if sum == 0 {
                0.0
            } else if share < *low as f64 {
                *low as f64 - share
            } else if share > *high as f64 {
                share - *high as f64
            } else {
                0.0
            };
            say!("target {level} {low}-{high} share {share:.1} distance {distance:.1}");
        }
    }
    for test in unlevelled {
        say!("unlevelled {} {}", shown(test), test.name);
    }
    for line in &unknown {
        say!("{line}");
    }
    if let Some(runs) = &runs {
        for (_, _, text) in &runs.failed {
            warn!("failed: {text}");
        }
        for line in &runs.exits {
            warn!("stapel: {line}");
        }
        if let Some(place) = &runs.limit {
            warn!("stapel: pyramid: time limit of {limit_secs} s reached in {place}");
        }
        if !runs.failed.is_empty()
            || !runs.exits.is_empty()
            || runs.limit.is_some()
        {
            return Err(Fail::failed(format!(
                "pyramid: {} tests failed, {} runs failed",
                runs.failed.len(),
                runs.exits.len()
            )));
        }
    }
    Ok(())
}
