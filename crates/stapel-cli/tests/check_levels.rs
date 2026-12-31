//! STP-35: the levels of `stapel check` and the points where `stapel next` demands one.

mod common;

use common::{read, stapel, stapel_repo};
use std::path::Path;

/// Adds a `[check]` section with the lines to the repository's `stapel.toml`.
fn add_to_check(dir: &Path, lines: &str) {
    let text = format!(
        "{}\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n{lines}\n",
        read(dir, ".stapel/stapel.toml")
    );
    std::fs::write(dir.join(".stapel/stapel.toml"), text).unwrap();
}

/// Exit code and the text of stderr of `stapel check` with the args.
fn check(dir: &Path, args: &[&str]) -> (i32, String) {
    let out = stapel(dir).arg("check").args(args).output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

// AC-13: `points` holds `close` and only `step`, `review`, `close`; absent means all three.
#[test]
fn points_need_close() {
    let refusal = "check.points must hold close and only step, review, close";
    for bad in [
        "points = []",
        "points = [\"review\"]",
        "points = [\"step\", \"review\"]",
        "points = [\"close\", \"deploy\"]",
        "points = [\"Close\"]",
    ] {
        let repo = stapel_repo();
        add_to_check(repo.path(), bad);
        let (code, err) = check(repo.path(), &[]);
        assert_eq!(code, 2, "{bad}: {err}");
        assert!(err.contains(refusal), "{bad}: {err}");
    }
    for good in [
        "",
        "points = [\"close\"]",
        "points = [\"step\", \"close\"]",
        "points = [\"close\", \"close\", \"review\"]",
        "points = [\"step\", \"review\", \"close\"]",
    ] {
        let repo = stapel_repo();
        if !good.is_empty() {
            add_to_check(repo.path(), good);
        }
        let (_, err) = check(repo.path(), &[]);
        assert!(!err.contains("stapel.toml"), "{good}: {err}");
    }
}

// AC-7: the key `level` and the flag `--level` take `steps`, `head` or `full`, nothing else.
#[test]
fn refuses_an_unknown_level() {
    for bad in ["fast", "", "HEAD", "Full"] {
        let repo = stapel_repo();
        add_to_check(repo.path(), &format!("level = \"{bad}\""));
        let (code, err) = check(repo.path(), &[]);
        assert_eq!(code, 2, "key {bad:?}: {err}");
        assert!(
            err.contains(&format!(
                "check.level must be steps, head or full: {bad}"
            )),
            "key {bad:?}: {err}"
        );
    }
    let repo = stapel_repo();
    for good in ["steps", "head", "full"] {
        let repo = stapel_repo();
        add_to_check(repo.path(), &format!("level = \"{good}\""));
        let (_, err) = check(repo.path(), &[]);
        assert!(!err.contains("stapel.toml"), "key {good}: {err}");
    }
    for bad in ["fast", "", "HEAD"] {
        let (code, err) = check(repo.path(), &["--level", bad]);
        assert_eq!(code, 2, "flag {bad:?}: {err}");
        assert!(
            err.contains(&format!("stapel: --level must be steps, head or full: {bad}")),
            "flag {bad:?}: {err}"
        );
    }
    for other in ["--list", "--history"] {
        let (code, err) = check(repo.path(), &["--level", "head", other]);
        assert_eq!(code, 2, "{other}: {err}");
        assert!(
            err.contains("stapel: --level does not go with --list or --history"),
            "{other}: {err}"
        );
    }
}

fn git(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "test-user")
        .env("GIT_AUTHOR_EMAIL", "test-user.invalid")
        .env("GIT_COMMITTER_NAME", "test-user")
        .env("GIT_COMMITTER_EMAIL", "test-user.invalid")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

/// A repository with a one-crate workspace, ticket ABC-1 and one passing step (a RED, then its
/// GREEN), all committed. The fake cargo compiles nothing.
fn repo_with_a_step() -> tempfile::TempDir {
    let repo = common::git_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n",
    );
    write(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
    write(
        dir,
        "Cargo.lock",
        "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n",
    );
    write(dir, ".gitignore", "/target\n");
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    stapel(dir).args(["new", "First"]).assert().success();
    commit(dir, "initial");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn needs_two() {\n    // fake: needs pub fn two\n}\n",
    );
    commit(dir, "ABC-1 step 1 RED: two is missing");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        "pub fn one() {}\npub fn two() {}\n",
    );
    commit(dir, "ABC-1 step 1 GREEN: two");
    repo
}

/// The last record of the ticket's `runs.jsonl`.
fn last_record(dir: &Path) -> serde_json::Value {
    let text = read(dir, ".stapel/tickets/ABC-1/runs.jsonl");
    let line = text
        .lines()
        .rfind(|l| l.contains("\"kind\":\"check\""))
        .unwrap();
    serde_json::from_str(line).unwrap()
}

/// A `[check] cargo` stand-in that appends the arguments of every run to `log`, then runs the fake.
fn recording_fake(scripts: &Path, log: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(scripts.join("real")).unwrap();
    let real = common::fake_cargo(&scripts.join("real"));
    let path = scripts.join("cargo");
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\necho \"$@\" >> {}\nexec {real} \"$@\"\n",
            log.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_string_lossy().into_owned()
}

/// Sets `[check] cargo` to `cargo` and adds the `extra` lines to `[check]`; commits it.
fn configure(dir: &Path, cargo: &str, extra: &str) {
    let text = read(dir, ".stapel/stapel.toml");
    let text: String = text
        .lines()
        .map(|l| {
            if l.starts_with("timeout_secs = ") {
                format!("{l}\ncargo = \"{cargo}\"\n{extra}\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    write(dir, ".stapel/stapel.toml", &text);
    commit(dir, "ABC-1: the check keys");
}

/// What one `stapel check ABC-1` did: its output, the cargo runs of a step's tests (`--exact`)
/// and the cargo runs of the whole suite (`--workspace`). The log is emptied first.
struct Run {
    text: String,
    step_runs: usize,
    suite_runs: usize,
    /// The `--no-run` builds that precede a suite run (STP-45 AC-6).
    suite_builds: usize,
}

/// Runs `stapel check ABC-1` with the args (exit 0 expected).
fn run_level(dir: &Path, log: &Path, args: &[&str]) -> Run {
    std::fs::write(log, "").unwrap();
    let out = stapel(dir)
        .args(["check", "ABC-1"])
        .args(args)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{args:?}: {text}");
    let log = std::fs::read_to_string(log).unwrap();
    Run {
        step_runs: log.lines().filter(|l| l.contains("--exact")).count(),
        suite_builds: log.lines().filter(|l| l.contains("--no-run")).count(),
        suite_runs: log
            .lines()
            .filter(|l| l.contains("--workspace") && !l.contains("--no-run"))
            .count(),
        text,
    }
}

/// A repository with the recording fake as its cargo and the extra `[check]` lines.
fn logged_repo(extra: &str) -> (tempfile::TempDir, tempfile::TempDir, std::path::PathBuf) {
    let repo = repo_with_a_step();
    let scripts = tempfile::tempdir().unwrap();
    let log = scripts.path().join("log");
    configure(
        repo.path(),
        &recording_fake(scripts.path(), &log),
        extra,
    );
    (repo, scripts, log)
}

// AC-8: at `steps` an uncached step runs at RED, GREEN and HEAD; a cached one runs nothing; no
// suite runs; the suite outcome is `skipped`.
#[test]
fn steps_level() {
    let (repo, _scripts, log) = logged_repo("");
    let dir = repo.path();

    let first = run_level(dir, &log, &["--level", "steps"]);
    assert_eq!(first.step_runs, 3, "{}", first.text);
    assert_eq!(first.suite_runs, 0, "{}", first.text);
    assert!(first.text.contains("suite: skipped: level steps"), "{}", first.text);
    assert!(first.text.contains("result: pass"), "{}", first.text);
    let record = last_record(dir);
    assert_eq!(record["suite"]["outcome"], "skipped", "{record}");
    assert_eq!(record["result"], "pass", "{record}");
    assert_eq!(record["steps"][0]["outcome"], "pass", "{record}");

    // The step passed, so the next check finds it cached and runs nothing of it.
    let second = run_level(dir, &log, &["--level", "steps"]);
    assert_eq!(second.step_runs, 0, "{}", second.text);
    assert_eq!(second.suite_runs, 0, "{}", second.text);
    assert!(second.text.contains("cached from"), "{}", second.text);
    assert!(second.text.contains("suite: skipped: level steps"), "{}", second.text);
    let record = last_record(dir);
    assert_eq!(record["steps"][0]["outcome"], "cached", "{record}");
    assert_eq!(record["suite"]["outcome"], "skipped", "{record}");
    assert_eq!(record["result"], "pass", "{record}");
    assert_eq!(record["level"], "steps", "{record}");
}

// AC-9: at `head` a cached step runs its tests at HEAD only, and the suite runs.
#[test]
fn head_level() {
    let (repo, _scripts, log) = logged_repo("");
    let dir = repo.path();

    let first = run_level(dir, &log, &["--level", "head"]);
    assert_eq!(first.step_runs, 3, "{}", first.text);
    assert_eq!(first.suite_runs, 1, "{}", first.text);
    assert_eq!(first.suite_builds, 1, "{}", first.text);

    let second = run_level(dir, &log, &["--level", "head"]);
    assert_eq!(second.step_runs, 1, "{}", second.text);
    assert_eq!(second.suite_runs, 1, "{}", second.text);
    assert_eq!(second.suite_builds, 1, "{}", second.text);
    assert!(second.text.contains("cached from"), "{}", second.text);
    assert!(!second.text.contains("skipped: level"), "{}", second.text);
    assert_eq!(line_after_cargo(&second.text), "level: head", "{}", second.text);
    let record = last_record(dir);
    assert_eq!(record["steps"][0]["outcome"], "cached", "{record}");
    assert_eq!(record["suite"]["outcome"], "pass", "{record}");
    assert_eq!(record["level"], "head", "{record}");
}

// AC-10: at `full` every step runs at RED, GREEN and HEAD, and the suite runs; no cache.
#[test]
fn full_level() {
    let (repo, _scripts, log) = logged_repo("");
    let dir = repo.path();
    let first = run_level(dir, &log, &["--level", "head"]);
    assert_eq!(first.step_runs, 3, "{}", first.text);

    let full = run_level(dir, &log, &["--level", "full"]);
    assert_eq!(full.step_runs, 3, "{}", full.text);
    assert_eq!(full.suite_runs, 1, "{}", full.text);
    assert_eq!(full.suite_builds, 1, "{}", full.text);
    assert!(!full.text.contains("cached"), "{}", full.text);
    assert_eq!(line_after_cargo(&full.text), "level: full", "{}", full.text);
    let record = last_record(dir);
    assert_eq!(record["steps"][0]["outcome"], "pass", "{record}");
    assert_eq!(record["suite"]["outcome"], "pass", "{record}");
    assert_eq!(record["level"], "full", "{record}");
}

/// The line that follows the `cargo:` line of the report.
fn line_after_cargo(text: &str) -> String {
    let mut lines = text.lines();
    lines.find(|l| l.starts_with("cargo: ")).expect(text);
    lines.next().unwrap_or("").to_string()
}

// AC-11: the default is `head`; the flag wins over the key; `level: <level>` follows `cargo:`.
#[test]
fn flag_wins_over_the_key() {
    // No key, no flag.
    let (repo, _scripts, log) = logged_repo("");
    let run = run_level(repo.path(), &log, &[]);
    assert_eq!(line_after_cargo(&run.text), "level: head", "{}", run.text);
    assert_eq!(run.suite_runs, 1, "{}", run.text);
    assert_eq!(run.suite_builds, 1, "{}", run.text);
    assert_eq!(last_record(repo.path())["level"], "head");

    // Key `steps`, no flag.
    let (repo, _scripts, log) = logged_repo("level = \"steps\"");
    let run = run_level(repo.path(), &log, &[]);
    assert_eq!(line_after_cargo(&run.text), "level: steps", "{}", run.text);
    assert_eq!(run.suite_runs, 0, "{}", run.text);
    assert_eq!(run.suite_builds, 0, "{}", run.text);
    assert_eq!(last_record(repo.path())["level"], "steps");

    // Key `steps`, flag `head`: the flag wins.
    let run = run_level(repo.path(), &log, &["--level", "head"]);
    assert_eq!(line_after_cargo(&run.text), "level: head", "{}", run.text);
    assert_eq!(run.suite_runs, 1, "{}", run.text);
    assert_eq!(run.suite_builds, 1, "{}", run.text);
    assert_eq!(last_record(repo.path())["level"], "head");

    // Key `head`, flag `full`.
    let (repo, _scripts, log) = logged_repo("level = \"head\"");
    let run = run_level(repo.path(), &log, &["--level", "full"]);
    assert_eq!(line_after_cargo(&run.text), "level: full", "{}", run.text);
    assert_eq!(last_record(repo.path())["level"], "full");
}

// AC-12: below `full` the suite runs with `--skip <entry>` for each entry and its line ends with
// `(left out: ...)`; at `full` nothing is left out; bad keys fail at load.
#[test]
fn suite_exclude() {
    let keys = "suite_exclude = [\"slow_one\", \"tests::slow_two\"]";
    let (repo, _scripts, log) = logged_repo(keys);
    let dir = repo.path();

    let head = run_level(dir, &log, &["--level", "head"]);
    let cargo_log = std::fs::read_to_string(&log).unwrap();
    let suite_run = cargo_log
        .lines()
        .find(|l| l.contains("--workspace") && !l.contains("--no-run"))
        .unwrap();
    assert_eq!(head.suite_builds, 1, "{}", head.text);
    assert!(
        suite_run.contains("--skip slow_one --skip tests::slow_two"),
        "{suite_run}"
    );
    let suite_line = head.text.lines().find(|l| l.starts_with("suite: ")).unwrap();
    let (detail, end) = suite_line
        .split_once("; run ")
        .unwrap_or_else(|| panic!("no run end: {suite_line}"));
    assert!(
        detail.ends_with("(left out: slow_one, tests::slow_two)"),
        "{suite_line}"
    );
    assert!(end.contains(" s, last pass "), "{suite_line}");
    assert_eq!(
        last_record(dir)["suite_exclude"],
        serde_json::json!(["slow_one", "tests::slow_two"])
    );

    let full = run_level(dir, &log, &["--level", "full"]);
    let cargo_log = std::fs::read_to_string(&log).unwrap();
    assert!(!cargo_log.contains("--skip"), "{cargo_log}");
    let suite_line = full.text.lines().find(|l| l.starts_with("suite: ")).unwrap();
    assert!(!suite_line.contains("left out"), "{suite_line}");
    assert_eq!(last_record(dir)["suite_exclude"], serde_json::json!([]));

    let junit = "runner = \"junit\"\ncommand = \"sh run.sh {file}\"\nreport = \"out.xml\"";
    let bare = |extra: &str| {
        let repo = stapel_repo();
        let text = format!(
            "{}\n[check]\ntimeout_secs = 3600\n{junit}\n{extra}\n",
            read(repo.path(), ".stapel/stapel.toml")
        );
        std::fs::write(repo.path().join(".stapel/stapel.toml"), text).unwrap();
        check(repo.path(), &[])
    };
    let (code, err) = bare("suite_exclude = [\"a\"]");
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("check.suite_exclude needs the cargo runner"), "{err}");
    let (_, err) = bare("suite_exclude = []");
    assert!(!err.contains("suite_exclude"), "{err}");

    for bad in ["\"\"", "\" \""] {
        let repo = stapel_repo();
        add_to_check(repo.path(), &format!("suite_exclude = [\"ok\", {bad}]"));
        let (code, err) = check(repo.path(), &[]);
        assert_eq!(code, 2, "{bad}: {err}");
        assert!(
            err.contains("check.suite_exclude has an empty entry"),
            "{bad}: {err}"
        );
    }
}

// STP-86 AC-4: when `stapel check` has two reasons to refuse, the reason that comes first in the list
// of refusals wins, with its stream and its exit code, and no record is written. Each case builds one
// repository with both faults; each fault is also run alone, so that a fault that does nothing cannot
// make a pair pass. The fault `11` and `12` change the repository itself and come first.
#[test]
fn first_refusal_wins() {
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    #[derive(Clone, Copy, PartialEq)]
    enum Base {
        Normal,
        Unborn,
        Shallow,
    }
    #[derive(Clone, Copy, PartialEq)]
    enum Program {
        Fake,
        Missing,
        Inside,
    }
    struct Fx {
        base: Base,
        _origin: tempfile::TempDir,
        _clone: Option<tempfile::TempDir>,
        dir: PathBuf,
        scripts: tempfile::TempDir,
        toml: String,
        key: Option<String>,
        level: Option<String>,
        list: bool,
        env: Vec<(String, String)>,
        program: Program,
        no_version: bool,
        late: Vec<String>,
        restore: Vec<PathBuf>,
        skipped: bool,
    }
    struct Out {
        code: i32,
        stdout: String,
        stderr: String,
        record: bool,
    }

    /// A copy of the ticket ABC-1 under the key `key`, open or closed.
    fn ticket_copy(fx: &Fx, key: &str, closed: bool) {
        let from = fx.dir.join(".stapel/tickets/ABC-1");
        let mut state: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(from.join("state.json")).unwrap())
                .unwrap();
        state["key"] = serde_json::json!(key);
        if closed {
            state["closed"] = serde_json::json!(
                {"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"}
            );
        }
        write(
            &fx.dir,
            &format!(".stapel/tickets/{key}/state.json"),
            &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
        );
        let text = std::fs::read_to_string(from.join("ticket.md")).unwrap();
        write(&fx.dir, &format!(".stapel/tickets/{key}/ticket.md"), &text);
    }

    /// What the refusal `n` looks like: the exit code, whether its text is on standard output, the text.
    fn want(n: &str) -> (i32, bool, &'static str) {
        match n {
            "1" => (2, false, "stapel: --level does not go with --list or --history"),
            "2" => (2, false, "stapel: --level must be steps, head or full: fast"),
            "3" => (2, false, "stapel: stapel.toml: pyramid.target.nolevel: unknown level"),
            "4" => (2, false, "stapel: suite bogus: not one of ticket, push, release, schedule"),
            "5" => (2, false, "check.level must be steps, head or full: fast"),
            "6" => (
                2,
                false,
                "stapel: the commands of .stapel/stapel.toml are not trusted in this clone; run stapel trust",
            ),
            "7" => (2, false, "stapel: ABC-1 is not the ticket of branch ABC-2; run it in .claude/worktrees/ABC-1"),
            "7b" => (2, false, "stapel: ABC-9 is not the ticket of branch ABC-2; run it in .claude/worktrees/ABC-9"),
            "8" => (2, false, "stapel: no ticket ABC-9 in .stapel/tickets"),
            "8b" => (2, false, "stapel: several open tickets, name one: ABC-1, ABC-2"),
            "9" => (2, false, "stapel: ticket ABC-1 has a legacy (STP-1) state.json; it cannot be checked"),
            "9b" => (2, false, "/.stapel/tickets/ABC-1/state.json is not valid JSON: expected ident at line 1 column 2"),
            "10" => (2, false, "stapel: contract: kind unknown: bogus"),
            "11" => (2, false, "stapel: git rev-parse --verify HEAD: fatal: Needed a single revision"),
            "12" => (2, false, "stapel: this is a shallow clone; the check reads the whole history (git fetch --unshallow)"),
            "13a" => (2, false, "stapel: state.json has base 1111111111111111111111111111111111111111, which is not a full commit id on the first-parent history of HEAD"),
            "13b" => (2, false, "stapel: ticket ABC-5 is closed and has no commit whose subject starts with `ABC-5 ` or `ABC-5:`"),
            "14" => (1, true, "spec: docs/spec/bad.md:1: no front matter"),
            "15" => (2, false, "/.stapel/tickets/ABC-1/ticket.md: has two Review sections"),
            "16" => (2, false, "stapel: check is not configured: add `[check]` with `runner = \"cargo\"` to .stapel/stapel.toml"),
            "17" => (2, false, "stapel: the working tree has uncommitted changes outside the machine files: crates/tiny/src/dirty.rs; commit them first"),
            "18" => (2, false, "stapel: ticket ABC-2 has no step commits"),
            "20a" => (2, false, "stapel: TMPDIR "),
            "20b" => (2, false, "is inside the repository"),
            "21a" => (2, false, "stapel: no cargo found in an absolute PATH entry"),
            "21b" => (2, false, "found on PATH lies inside the repository"),
            "21c" => (2, false, "stapel: check target folder not removed: "),
            "22" => (2, false, "/cargo: cargo --version failed (exit Some(1))"),
            _ => panic!("no fault {n}"),
        }
    }

    fn make(faults: &[&str]) -> Fx {
        let base = if faults.contains(&"11") {
            Base::Unborn
        } else if faults.contains(&"12") {
            Base::Shallow
        } else {
            Base::Normal
        };
        let scripts = tempfile::tempdir().unwrap();
        let (origin, dir) = if base == Base::Unborn {
            let repo = common::git_repo();
            let dir = repo.path().to_path_buf();
            stapel(&dir)
                .args(["init", "--prefix", "ABC"])
                .assert()
                .success();
            stapel(&dir).args(["new", "First"]).assert().success();
            (repo, dir)
        } else {
            let repo = repo_with_a_step();
            let dir = repo.path().to_path_buf();
            (repo, dir)
        };
        let (clone, dir) = if base == Base::Shallow {
            let holder = tempfile::tempdir().unwrap();
            let target = holder.path().join("clone");
            git(
                holder.path(),
                &[
                    "clone",
                    "-q",
                    "--depth",
                    "1",
                    &format!("file://{}", dir.display()),
                    target.to_str().unwrap(),
                ],
            );
            (Some(holder), target)
        } else {
            (None, dir)
        };
        let toml = std::fs::read_to_string(dir.join(".stapel/stapel.toml")).unwrap();
        Fx {
            base,
            _origin: origin,
            _clone: clone,
            dir,
            scripts,
            toml,
            key: Some("ABC-1".to_string()),
            level: None,
            list: false,
            env: Vec::new(),
            program: Program::Fake,
            no_version: false,
            late: Vec::new(),
            restore: Vec::new(),
            skipped: false,
        }
    }

    fn pre(n: &str, fx: &mut Fx) {
        match n {
            "1" => {
                fx.list = true;
                fx.level.get_or_insert("head".to_string());
            }
            "2" => fx.level = Some("fast".to_string()),
            "3" => fx.toml.push_str("\n[pyramid.target]\nnolevel = [1, 2]\n"),
            "4" => fx.toml.push_str("\n[suites.bogus]\nlevels = [\"unit\"]\n"),
            "5" => {
                fx.toml = fx
                    .toml
                    .lines()
                    .map(|l| {
                        if l.starts_with("timeout_secs = ") {
                            format!("{l}\nlevel = \"fast\"\n")
                        } else {
                            format!("{l}\n")
                        }
                    })
                    .collect()
            }
            "6" => fx.env.push(("CLAUDECODE".into(), "1".into())),
            "7" => {
                ticket_copy(fx, "ABC-2", false);
                fx.late.push("7".into());
            }
            "8" => fx.key = Some("ABC-9".to_string()),
            "8b" => {
                fx.key = None;
                ticket_copy(fx, "ABC-2", false);
            }
            "9" => write(&fx.dir, ".stapel/tickets/ABC-1/state.json", "{\"stage\": \"build\"}\n"),
            "9b" => write(&fx.dir, ".stapel/tickets/ABC-1/state.json", "not json\n"),
            "10" => common::set_section(
                &fx.dir,
                "ABC-1",
                "Description",
                "### Frame\n\n**Kind:** bogus",
            ),
            "11" | "12" => {}
            "13a" => {
                let key = fx.key.clone().unwrap_or_else(|| "ABC-1".to_string());
                let path = format!(".stapel/tickets/{key}/state.json");
                let mut state: serde_json::Value =
                    serde_json::from_str(&std::fs::read_to_string(fx.dir.join(&path)).unwrap())
                        .unwrap();
                state["base"] = serde_json::json!("1".repeat(40));
                write(
                    &fx.dir,
                    &path,
                    &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
                );
            }
            "13b" => {
                fx.key = Some("ABC-5".to_string());
                ticket_copy(fx, "ABC-5", true);
            }
            "14" => {
                fx.toml = common::replace_spec_table(&fx.toml, Some(""));
                write(&fx.dir, "docs/spec/README.md", "# Map\n");
                write(&fx.dir, "docs/spec/glossary.md", "# Glossary\n");
                write(&fx.dir, "docs/spec/bad.md", "not a capability\n");
            }
            "15" => {
                let path = fx.dir.join(".stapel/tickets/ABC-1/ticket.md");
                let mut text = std::fs::read_to_string(&path).unwrap();
                text.push_str("\n## Review\n\n<!-- stapel:review:begin -->\n");
                std::fs::write(path, text).unwrap();
            }
            "16" => {
                fx.toml = fx
                    .toml
                    .lines()
                    .filter(|l| {
                        !(l.starts_with("[check]")
                            || l.starts_with("runner")
                            || l.starts_with("timeout_secs")
                            || l.starts_with("cargo = "))
                    })
                    .map(|l| format!("{l}\n"))
                    .collect();
            }
            "17" => fx.late.push("17".into()),
            "18" => {
                fx.key = Some("ABC-2".to_string());
                ticket_copy(fx, "ABC-2", false);
            }
            "20a" => fx.env.push((
                "TMPDIR".into(),
                format!("{}/missing", fx.scripts.path().display()),
            )),
            "20b" => {
                let inside = fx.dir.join("tmp-inside");
                std::fs::create_dir_all(&inside).unwrap();
                fx.env.push(("TMPDIR".into(), inside.display().to_string()));
            }
            "21a" => fx.program = Program::Missing,
            "21b" => fx.program = Program::Inside,
            "21c" => fx.late.push("21c".into()),
            "22" => fx.no_version = true,
            _ => panic!("no fault {n}"),
        }
    }

    /// Writes the program, the configuration and one commit with every fault that lives in a commit.
    fn settle(fx: &mut Fx) {
        // The key `[check] cargo` is checked when the configuration loads; a cargo that the check
        // finds on `PATH` is checked when it starts. So `Missing` and `Inside` have no key.
        let path = match fx.program {
            Program::Fake | Program::Missing => fx.scripts.path().join("cargo"),
            Program::Inside => fx.dir.join("tools/cargo"),
        };
        if fx.program != Program::Missing {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            if fx.no_version {
                std::fs::write(&path, "#!/bin/sh\nexit 1\n").unwrap();
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            } else {
                common::fake_cargo(path.parent().unwrap());
            }
        }
        match fx.program {
            Program::Fake => {
                fx.toml = fx
                    .toml
                    .lines()
                    .map(|l| {
                        if l.starts_with("timeout_secs = ") {
                            format!("{l}\ncargo = \"{}\"\n", path.display())
                        } else {
                            format!("{l}\n")
                        }
                    })
                    .collect();
            }
            Program::Missing => fx.env.push(("PATH".into(), "/usr/bin:/bin".into())),
            Program::Inside => fx.env.push((
                "PATH".into(),
                format!("{}:/usr/bin:/bin", fx.dir.join("tools").display()),
            )),
        }
        write(&fx.dir, ".stapel/stapel.toml", &fx.toml);
        if fx.base != Base::Unborn {
            commit(&fx.dir, "the faults");
        }
        for n in fx.late.clone() {
            match n.as_str() {
                "7" => git(&fx.dir, &["branch", "-m", "ABC-2"]),
                "17" => write(&fx.dir, "crates/tiny/src/dirty.rs", "// uncommitted\n"),
                "21c" => {
                    let target = fx.dir.join(".git/stapel/check-target");
                    std::fs::create_dir_all(&target).unwrap();
                    std::fs::write(target.join("file"), "x").unwrap();
                    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o555))
                        .unwrap();
                    fx.restore.push(target.clone());
                    if std::fs::write(target.join("probe"), "").is_ok() {
                        fx.skipped = true;
                    }
                }
                _ => panic!("no late fault {n}"),
            }
        }
    }

    /// One `stapel check` on a repository with the faults; the loser is applied before the winner.
    fn run(faults: &[&str]) -> Option<Out> {
        let mut fx = make(faults);
        for n in faults.iter().rev() {
            pre(n, &mut fx);
        }
        settle(&mut fx);
        let mut cmd = stapel(&fx.dir);
        cmd.arg("check");
        if let Some(key) = &fx.key {
            cmd.arg(key);
        }
        if let Some(level) = &fx.level {
            cmd.args(["--level", level]);
        }
        if fx.list {
            cmd.arg("--list");
        }
        for (k, v) in &fx.env {
            cmd.env(k, v);
        }
        let out = cmd.output().unwrap();
        for path in &fx.restore {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        if fx.skipped {
            return None;
        }
        let record = std::fs::read_dir(fx.dir.join(".stapel/tickets"))
            .unwrap()
            .flatten()
            .any(|t| t.path().join("runs.jsonl").exists());
        Some(Out {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            record,
        })
    }

    let mut failed: Vec<String> = Vec::new();
    // Each fault alone: its code, its stream and its text.
    let mut judge = |label: &str, faults: &[&str], first: &str, absent: &[&str]| {
        let Some(out) = run(faults) else { return };
        let (code, on_stdout, text) = want(first);
        let (here, other) = if on_stdout {
            (&out.stdout, &out.stderr)
        } else {
            (&out.stderr, &out.stdout)
        };
        let mut bad = Vec::new();
        if out.code != code {
            bad.push(format!("exit {} instead of {code}", out.code));
        }
        if !here.contains(text) {
            bad.push(format!("no `{text}` on the expected stream"));
        }
        if code == 2 && here.lines().filter(|l| l.starts_with("stapel: ")).count() != 1 {
            bad.push("not exactly one `stapel: ` line".to_string());
        }
        if on_stdout && other.lines().any(|l| l.starts_with("stapel: ")) {
            bad.push("a `stapel: ` line on the other stream".to_string());
        }
        for lost in absent {
            let (_, _, lost_text) = want(lost);
            if out.stdout.contains(lost_text) || out.stderr.contains(lost_text) {
                bad.push(format!("the text of {lost} is there"));
            }
        }
        if out.record {
            bad.push("a runs.jsonl was written".to_string());
        }
        if !bad.is_empty() {
            failed.push(format!(
                "{label}: {}\nstdout: {}\nstderr: {}",
                bad.join("; "),
                out.stdout,
                out.stderr
            ));
        }
    };
    for n in [
        "1", "2", "3", "4", "5", "6", "7", "8", "8b", "9", "9b", "10", "11", "12", "13a", "13b",
        "14", "15", "16", "17", "18", "20a", "20b", "21a", "21b", "21c", "22",
    ] {
        judge(&format!("{n} alone"), &[n], n, &[]);
    }
    // Neighbouring pairs; the first fault of a pair must win.
    for (a, b) in [
        ("1", "2"),
        ("2", "3"),
        ("3", "4"),
        ("4", "5"),
        ("5", "6"),
        ("6", "7"),
        ("7b", "8"),
        ("8", "10"),
        ("8b", "10"),
        ("9", "10"),
        ("9b", "10"),
        ("10", "11"),
        ("11", "15"),
        ("12", "13a"),
        ("13a", "13b"),
        ("13a", "14"),
        ("14", "15"),
        ("15", "16"),
        ("16", "17"),
        ("17", "18"),
        ("20a", "21a"),
        ("20b", "21a"),
        ("21b", "21c"),
        ("21c", "22"),
        ("21b", "22"),
    ] {
        // The fault `7b` is the fault `7` with the key of fault `8`.
        let faults: Vec<&str> = [a, b]
            .iter()
            .map(|n| if *n == "7b" { "7" } else { *n })
            .collect();
        judge(&format!("{a} before {b}"), &faults, a, &[b]);
    }

    // 23: under junit a bad Node pin comes before another Node version, after the lines `ticket:` and
    // `level:`. The refusals 22 and 23 belong to two runners and no repository has both.
    let fake_node = tempfile::tempdir().unwrap();
    let node = fake_node.path().join("node");
    std::fs::write(&node, "#!/bin/sh\necho v20.11.1\n").unwrap();
    std::fs::set_permissions(&node, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut pinned = |label: &str, files: &[(&str, &str)], text: &str, absent: &str| {
        let repo = common::junit_repo();
        let dir = repo.dir();
        for (name, body) in files {
            write(dir, name, body);
        }
        commit(dir, "setup: the pins");
        write(
            dir,
            "__tests__/x.test.ts",
            "it(\"one\", () => { /* needs src/ok.ts */ });\n",
        );
        commit(dir, "ABC-1 step 1 RED: one");
        write(dir, "src/ok.ts", "export const ok = 1;\n");
        commit(dir, "ABC-1 step 1 GREEN: one");
        let old = std::env::var("PATH").unwrap_or_default();
        let out = stapel(dir)
            .env("PATH", format!("{}:{old}", fake_node.path().display()))
            .args(["check", "ABC-1"])
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let lines: Vec<&str> = stdout.lines().collect();
        let mut bad = Vec::new();
        if out.status.code() != Some(2) {
            bad.push(format!("exit {:?} instead of 2", out.status.code()));
        }
        if stderr.lines().filter(|l| l.starts_with("stapel: ")).count() != 1
            || !stderr.contains(text)
        {
            bad.push(format!("no `{text}` as the one refusal"));
        }
        if !absent.is_empty() && stderr.contains(absent) {
            bad.push(format!("the text `{absent}` is there"));
        }
        let level = lines.iter().position(|l| *l == "level: head");
        if !lines.iter().any(|l| l.starts_with("ticket: ABC-1 at ")) || level.is_none() {
            bad.push("the lines `ticket:` and `level:` are not on standard output".to_string());
        }
        if lines.iter().any(|l| l.starts_with("node: ") || l.starts_with("step ")) {
            bad.push("a line of the pin or of a step".to_string());
        }
        if dir.join(".stapel/tickets/ABC-1/runs.jsonl").exists() {
            bad.push("a runs.jsonl was written".to_string());
        }
        if !bad.is_empty() {
            failed.push(format!(
                "{label}: {}\nstdout: {stdout}\nstderr: {stderr}",
                bad.join("; ")
            ));
        }
    };
    pinned(
        "23 other version alone",
        &[(".nvmrc", "18\n")],
        "stapel: node v20.11.1 does not match the pin 18 in .nvmrc",
        "",
    );
    pinned(
        "23 bad pin alone",
        &[(".nvmrc", "lts/*\n")],
        "stapel: .nvmrc: not a version: lts/*",
        "",
    );
    pinned(
        "23 bad pin before another version",
        &[(".nvmrc", "lts/*\n"), (".node-version", "18\n")],
        "stapel: .nvmrc: not a version: lts/*",
        "does not match the pin",
    );
    pinned(
        "23 two pins that disagree",
        &[(".nvmrc", "20\n"), (".node-version", "18\n")],
        "stapel: .nvmrc and .node-version disagree: 20, 18",
        "does not match the pin",
    );
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

// STP-86 AC-4 (X1-7): one repository with a closed ticket that has no commit of its key and a finding in
// the spec tree. The refusal of the closed ticket (13b) comes before the spec tree (14): its stream, its
// text and its exit code win, and no record is written. Each fault alone gives its own refusal, so that
// the pair proves something.
#[test]
fn closed_ticket_before_the_spec_tree() {
    struct Out {
        code: i32,
        stdout: String,
        stderr: String,
        record: bool,
    }

    /// One `stapel check` on a repository with the faults wanted; the key is the closed ticket ABC-5 or ABC-1.
    fn run(closed: bool, spec: bool) -> Out {
        let repo = repo_with_a_step();
        let dir = repo.path();
        let key = if closed { "ABC-5" } else { "ABC-1" };
        if closed {
            let from = dir.join(".stapel/tickets/ABC-1");
            let mut state: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(from.join("state.json")).unwrap())
                    .unwrap();
            state["key"] = serde_json::json!("ABC-5");
            state["closed"] = serde_json::json!(
                {"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"}
            );
            write(
                dir,
                ".stapel/tickets/ABC-5/state.json",
                &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
            );
            let text = std::fs::read_to_string(from.join("ticket.md")).unwrap();
            write(dir, ".stapel/tickets/ABC-5/ticket.md", &text);
        }
        if spec {
            let toml = std::fs::read_to_string(dir.join(".stapel/stapel.toml")).unwrap();
            write(
                dir,
                ".stapel/stapel.toml",
                &common::replace_spec_table(&toml, Some("")),
            );
            write(dir, "docs/spec/README.md", "# Map\n");
            write(dir, "docs/spec/glossary.md", "# Glossary\n");
            write(dir, "docs/spec/bad.md", "not a capability\n");
        }
        commit(dir, "the faults");
        let out = stapel(dir).args(["check", key]).output().unwrap();
        let record = std::fs::read_dir(dir.join(".stapel/tickets"))
            .unwrap()
            .flatten()
            .any(|t| t.path().join("runs.jsonl").exists());
        Out {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            record,
        }
    }

    let closed_text = "stapel: ticket ABC-5 is closed and has no commit whose subject starts with `ABC-5 ` or `ABC-5:`";
    let spec_text = "spec: docs/spec/bad.md:1: no front matter";

    // The closed ticket alone: exit 2, one `stapel: ` line on standard error, nothing from the spec tree.
    let alone = run(true, false);
    assert_eq!(alone.code, 2, "{}{}", alone.stdout, alone.stderr);
    assert!(alone.stderr.contains(closed_text), "{}", alone.stderr);
    assert!(!alone.record);
    // The spec finding alone: exit 1, the line on standard output, no `stapel: ` line.
    let spec_alone = run(false, true);
    assert_eq!(spec_alone.code, 1, "{}{}", spec_alone.stdout, spec_alone.stderr);
    assert!(spec_alone.stdout.contains(spec_text), "{}", spec_alone.stdout);
    assert!(!spec_alone.stderr.lines().any(|l| l.starts_with("stapel: ")), "{}", spec_alone.stderr);
    assert!(!spec_alone.record);

    // Both faults: the refusal of the closed ticket wins.
    let both = run(true, true);
    assert_eq!(both.code, 2, "{}{}", both.stdout, both.stderr);
    assert!(both.stderr.contains(closed_text), "{}", both.stderr);
    assert_eq!(
        both.stderr.lines().filter(|l| l.starts_with("stapel: ")).count(),
        1,
        "{}",
        both.stderr
    );
    assert!(!both.stdout.contains(spec_text), "{}", both.stdout);
    assert!(!both.stdout.lines().any(|l| l.starts_with("spec: ")), "{}", both.stdout);
    assert!(!both.stderr.contains(spec_text), "{}", both.stderr);
    assert!(!both.record, "a runs.jsonl was written");
}
