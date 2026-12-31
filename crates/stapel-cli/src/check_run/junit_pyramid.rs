//! The counted and the timed tests of `stapel pyramid` under the `junit` runner: the run of the command
//! and the tests that the cases of its report add to the parsed ones.

use crate::fail::Fail;
use crate::index::FoundTest;
use crate::pyramid::{Runs, level_for, technique_for, wait_or_kill};
use crate::test_kinds;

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
pub(super) fn with_report(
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
pub(super) fn case_runs(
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
                .push((level, technique, format!("{} {}", crate::pyramid::shown(test), case.name))),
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

/// The run of a junit project (STP-53): the old report is removed and the command of `[check] command`
/// runs once with the word `{file}` left out. The cases of the report come later, from `with_report`.
pub(super) fn run_junit(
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
