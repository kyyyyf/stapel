//! STP-87 AC-12, AC-13: each command that starts git keeps the number, the order, the arguments, the folder,
//! the `GIT_` variables and the process group of its calls, and the text, the stream and the exit code of
//! its failure, when the starts of git move behind one wrapper.
//!
//! A script `git` stands first on `PATH`. It writes one record for each call (its arguments, its folder, its
//! `GIT_` variables and whether it is in the process group of the test, which is the group of `stapel`), then
//! starts the real git. The paths, the commit ids and the random names of the temporary folders are replaced
//! by fixed marks, so the golden files do not depend on the machine.

mod common;

use common::{commit, git_config, read, set_section, write};
use std::path::{Path, PathBuf};

/// `common::stapel` with the `GIT_` variables of the shell that runs the test taken away, and `GIT_EDITOR`
/// set to `true` (the golden files were made with it), so the result is the same in an agent shell, in CI
/// and in a plain terminal. The two variables that `common::stapel` sets stay.
fn stapel(dir: &Path) -> assert_cmd::Command {
    let mut cmd = common::stapel(dir);
    for (key, _) in std::env::vars() {
        if key.starts_with("GIT_") && key != "GIT_CEILING_DIRECTORIES" && key != "GIT_CONFIG_GLOBAL" {
            cmd.env_remove(key);
        }
    }
    cmd.env("GIT_EDITOR", "true");
    cmd
}

/// The script `git`: appends one record to `$SPY_LOG`; with `$SPY_FAIL` it fails with two lines and the
/// code 128, else it starts the real git `$SPY_REAL` with the same arguments.
const SPY: &str = r#"#!/bin/sh
line="git"
for a in "$@"; do
  case "$a" in
    ""|*[!A-Za-z0-9_./=:@%+,~^-]*) line="$line '$a'" ;;
    *) line="$line $a" ;;
  esac
done
vars=$(env | grep '^GIT_' | sort | tr '\n' ' ')
pg=$(ps -o pgid= -p $$ | tr -d ' ')
if [ "$pg" = "$SPY_PGID" ]; then g=stapel; else g=own; fi
printf '%s\n' "$line | cwd $(pwd -P) | group $g | env $vars" >> "$SPY_LOG"
if [ -n "$SPY_FAIL" ]; then
  printf 'fatal: the spy fails one\nsecond line of the spy\n' >&2
  exit 128
fi
exec "$SPY_REAL" "$@"
"#;

/// The commands of the test, each with its label: every command of the Cases table that starts git.
const COMMANDS: &[(&str, &[&str])] = &[
    ("init", &["init", "--prefix", "ABC"]),
    ("new", &["new", "Second"]),
    ("ok", &["ok", "ABC-1", "spec"]),
    ("status", &["status"]),
    ("next", &["next", "ABC-1"]),
    ("brief", &["brief", "ABC-1", "1"]),
    ("places", &["places", "ABC-1", "crates/tiny/src/lib.rs"]),
    ("lint", &["lint", "ABC-1"]),
    ("depends", &["depends"]),
    ("review start", &["review", "start", "ABC-1", "--round", "1"]),
    ("export", &["export", "ABC-1", "--onto", "onto"]),
    ("check --list", &["check", "ABC-1", "--list"]),
    ("check", &["check", "ABC-1", "--level", "head"]),
    ("suite", &["suite", "ticket"]),
    ("pyramid", &["pyramid"]),
    ("q symbol", &["q", "symbol", "one"]),
    ("inbox", &["inbox"]),
    ("page", &["page", "ABC-1"]),
    ("close", &["close", "ABC-1", "--reason", "done"]),
];

/// The first `git` on the `PATH` of the test.
fn real_git() -> String {
    let path = std::env::var("PATH").unwrap();
    for dir in path.split(':') {
        let candidate = Path::new(dir).join("git");
        if candidate.is_file() {
            return candidate.display().to_string();
        }
    }
    panic!("no git on PATH");
}

/// The process group of the process `pid`.
fn group_of(pid: u32) -> String {
    let out = std::process::Command::new("ps")
        .args(["-o", "pgid=", "-p", &pid.to_string()])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// The folder with the script `git`.
fn spy_dir() -> tempfile::TempDir {
    use std::os::unix::fs::PermissionsExt;
    let dir = common::bare_dir();
    let path = dir.path().join("git");
    std::fs::write(&path, SPY).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    dir
}

/// A new repository on the branch `master` whatever the global configuration of the machine says, with an
/// e-mail address for the commits.
fn repo_on_master() -> tempfile::TempDir {
    let repo = common::git_repo();
    common::git_in(repo.path(), &["symbolic-ref", "HEAD", "refs/heads/master"]);
    git_config(repo.path(), "user.email", "test-user@example.invalid");
    repo
}

/// A repository with a one-crate workspace, ticket ABC-1 with a spec, a design and a proof, one passing step,
/// a fake cargo and a suite `ticket`, all committed.
fn fixture() -> Repo {
    let repo = repo_on_master();
    let tools = common::bare_dir();
    let dir = repo.path();
    git_config(dir, "user.email", "test-user@example.invalid");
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
    let empty = common::git_in(dir, &["hash-object", "-t", "tree", "-w", "--stdin"]);
    let initial = common::git_in(dir, &["rev-parse", "HEAD"]);
    let onto = common::git_in(dir, &["commit-tree", empty.trim(), "-p", initial.trim(), "-m", "onto"]);
    common::git_in(dir, &["branch", "onto", onto.trim()]);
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
    let base = common::git_in(dir, &["rev-parse", "HEAD~2"]).trim().to_string();
    let mut state = common::state_json(dir, "ABC-1");
    state["base"] = serde_json::json!(base);
    write(dir, ".stapel/tickets/ABC-1/state.json", &state.to_string());
    set_section(
        dir,
        "ABC-1",
        "Description",
        "### Frame\n\n**Problem.** The thing.\n\n**Risk tags:** none\n\n**Non-goals.** Nothing.\n\n**Promise.**\n\n1. One item.\n\n**Not promised.** Nothing.",
    );
    set_section(
        dir,
        "ABC-1",
        "Spec",
        "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | Two exists. | `basic::needs_two` |",
    );
    set_section(dir, "ABC-1", "Design", "The design.");
    set_section(dir, "ABC-1", "Proof", "The proof.");
    set_section(dir, "ABC-1", "Plan", "1. One. Names AC-1 and changes `crates/tiny/src/lib.rs`.");
    let bin = tools.path().join("bin");
    let home = tools.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    common::build_grammar(dir, &stapel_testkit::fake_cargo_path(&bin), &home);
    write(dir, ".stapel/config/test-kinds/cargo.toml", &common::shipped_rules());
    let cargo = common::fake_cargo(tools.path());
    let text = read(dir, ".stapel/stapel.toml");
    let text: String = text
        .lines()
        .map(|l| {
            if l.starts_with("timeout_secs = ") {
                format!("{l}\ncargo = \"{cargo}\"\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    write(dir, ".stapel/stapel.toml", &text);
    let mut text = read(dir, ".stapel/stapel.toml");
    if !text.contains("[suites.ticket]") {
        text.push_str("\n[suites.ticket]\nlevels = [\"unit\", \"library-api\"]\n");
    }
    write(dir, ".stapel/stapel.toml", &text);
    commit(dir, "ABC-1: the spec and the check keys");
    Repo { repo, _tools: tools, start: None }
}

/// A repository and the folder of its fake cargo, which must lie outside it.
struct Repo {
    repo: tempfile::TempDir,
    _tools: tempfile::TempDir,
    /// The folder the command runs in, when it is not the top of the repository.
    start: Option<PathBuf>,
}

impl Repo {
    fn path(&self) -> &Path {
        self.repo.path()
    }

    /// The folder that the command runs in.
    fn start(&self) -> PathBuf {
        self.start.clone().unwrap_or_else(|| self.repo.path().to_path_buf())
    }
}

/// The repository that the command `label` runs in.
fn repo_for(label: &str) -> Repo {
    if label == "init" {
        return Repo { repo: repo_on_master(), _tools: common::bare_dir(), start: None };
    }
    if label == "depends" {
        return depends_repo();
    }
    let repo = fixture();
    let dir = repo.path().to_path_buf();
    match label {
        "close" => {
            stapel(&dir).args(["ok", "ABC-1"]).assert().success();
            stapel(&dir).args(["check", "ABC-1", "--level", "head"]).assert().success();
        }
        "export" => {
            common::git_in(&dir, &["branch", "ABC-1"]);
        }
        _ => {}
    }
    repo
}

/// Two tickets that have their own worktrees, ABC-1 confirmed before ABC-2; the command runs in the
/// worktree of ABC-2.
fn depends_repo() -> Repo {
    let repo = repo_on_master();
    let dir = repo.path();
    stapel(dir).args(["init", "--prefix", "ABC"]).assert().success();
    write(dir, "src/main.rs", "fn main() {}\n");
    commit(dir, "base");
    stapel(dir).args(["new", "First"]).assert().success();
    stapel(dir).args(["new", "Second"]).assert().success();
    let first = dir.join(".claude/worktrees/ABC-1");
    let second = dir.join(".claude/worktrees/ABC-2");
    common::set_spec_time(&first, "ABC-1", Some("2026-01-01T10:00:00Z"));
    common::set_spec_time(&second, "ABC-2", Some("2026-01-01T11:00:00Z"));
    Repo { repo, _tools: common::bare_dir(), start: Some(second) }
}

/// `text` with the machine-dependent parts replaced by fixed marks: the folder of the repository and the
/// temporary folder (in the form of the link and in the real one), the random names of temporary folders,
/// commit ids of 40 and of 7 characters, and the runs of digits of a duration or a date.
fn normalized(text: &str, dir: &Path) -> String {
    let real = dir.canonicalize().unwrap();
    let tmp = std::env::temp_dir();
    let tmp_real = tmp.canonicalize().unwrap();
    let mut out = text.to_string();
    for (from, to) in [
        (real.display().to_string(), "<repo>"),
        (dir.display().to_string(), "<repo>"),
        (tmp_real.display().to_string(), "<tmp>"),
        (tmp.display().to_string().trim_end_matches('/').to_string(), "<tmp>"),
    ] {
        out = out.replace(&from, to);
    }
    let mut marked = String::new();
    let mut rest = out.as_str();
    while let Some(at) = rest.find("/.tmp") {
        let (head, tail) = rest.split_at(at + "/.tmp".len());
        marked.push_str(head);
        let name: usize = tail
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .map(char::len_utf8)
            .sum();
        marked.push_str("<id>");
        rest = &tail[name..];
    }
    marked.push_str(rest);
    // The folders of a check and of an export carry the process id and the time of the run.
    for prefix in ["stapel-check-", "stapel-export-"] {
        let mut runs = String::new();
        let mut rest = marked.as_str();
        while let Some(at) = rest.find(prefix) {
            let (head, tail) = rest.split_at(at + prefix.len());
            runs.push_str(head);
            let name: usize = tail
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '-')
                .map(char::len_utf8)
                .sum();
            runs.push_str("<run>");
            rest = &tail[name..];
        }
        runs.push_str(rest);
        marked = runs;
    }
    shortened(&marked)
}

/// The records of the spy, one line for each call: the arguments, then ` | cwd <folder>` when the folder is
/// not the top of the repository, ` | own` when the call is not in the process group of `stapel`, and
/// ` | env` with the `GIT_` variables that differ from those that `stapel` passes on by default; a default
/// variable that is missing is written with a `-`.
fn compact(calls: &str) -> Vec<Call> {
    const DEFAULT: [&str; 3] = [
        "GIT_CEILING_DIRECTORIES=<tmp>",
        "GIT_CONFIG_GLOBAL=/dev/null",
        "GIT_EDITOR=true",
    ];
    let mut out = Vec::new();
    for line in calls.lines() {
        let (args, rest) = line.rsplit_once(" | cwd ").expect("a record of the spy");
        let (cwd, rest) = rest.split_once(" | group ").unwrap();
        let (group, vars) = rest.split_once(" | env ").unwrap();
        let mut base = args.to_string();
        if cwd != "<repo>" {
            base.push_str(&format!(" | cwd {cwd}"));
        }
        if group != "stapel" {
            base.push_str(&format!(" | {group}"));
        }
        let vars: Vec<&str> = vars.split_whitespace().collect();
        let mut env: Vec<String> = DEFAULT
            .iter()
            .filter(|d| !vars.contains(d))
            .map(|d| format!("-{}", d.split('=').next().unwrap()))
            .collect();
        env.extend(vars.iter().filter(|v| !DEFAULT.contains(v)).map(|v| v.to_string()));
        out.push(Call { base, env });
    }
    out
}

/// One call of git as the spy saw it: the arguments with the folder and the group when they are not the usual
/// ones, and the `GIT_` variables that differ from the usual ones.
#[derive(PartialEq)]
struct Call {
    base: String,
    env: Vec<String>,
}

impl Call {
    fn line(&self) -> String {
        if self.env.is_empty() {
            self.base.clone()
        } else {
            format!("{} | env {}", self.base, self.env.join(" "))
        }
    }

    /// The variable `name` of the call, with its value.
    fn var(&self, name: &str) -> Option<&str> {
        self.env
            .iter()
            .find_map(|v| v.strip_prefix(name).and_then(|r| r.strip_prefix('=')))
    }

    /// Whether this call of the run with the variables set is the call `plain` of the run without them, with
    /// the variables passed on (a call that names its own index keeps it); `tree` is the value of
    /// `GIT_WORK_TREE` that the run sets.
    fn passes_on(&self, plain: &Call, tree: Option<&str>) -> bool {
        let others = |c: &Call| -> Vec<String> {
            c.env
                .iter()
                .filter(|v| {
                    !v.starts_with("GIT_DIR=") && !v.starts_with("GIT_WORK_TREE=") && !v.starts_with("GIT_INDEX_FILE=")
                })
                .cloned()
                .collect()
        };
        self.base == plain.base
            && others(self) == others(plain)
            && self.var("GIT_DIR") == Some("<repo>/.git")
            && self.var("GIT_WORK_TREE") == tree
            && self.var("GIT_INDEX_FILE") == Some(plain.var("GIT_INDEX_FILE").unwrap_or("<repo>/.git/index"))
    }

    /// Whether this call of the run with the variables set is the call `plain` of the run without them, and
    /// it has none of the four Repository variables (STP-90 AC-6).
    fn equals_without_variables(&self, plain: &Call) -> bool {
        const FOUR: [&str; 4] = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR"];
        self.base == plain.base && self.env == plain.env && FOUR.iter().all(|name| self.var(name).is_none())
    }
}

/// `text` with each run of 7 to 40 hexadecimal digits that holds a digit and a letter, and each run of
/// exactly 40 digits, replaced by `<sha>`.
fn shortened(text: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        let hex = word.len() >= 7 && word.len() <= 40 && word.chars().all(|c| c.is_ascii_hexdigit());
        let mixed = word.chars().any(|c| c.is_ascii_digit()) && word.chars().any(|c| c.is_ascii_alphabetic());
        if hex && (mixed || word.len() == 40) {
            out.push_str("<sha>");
        } else {
            out.push_str(word);
        }
        word.clear();
    };
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

/// One run of `stapel args` in `dir` with the spy first on `PATH`. `env` is a list of variables to set;
/// returns the output of the command and the records of the calls, in order.
struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
    calls: String,
}

fn run(dir: &Path, args: &[&str], spy: &Path, env: &[(&str, String)]) -> Run {
    let log = spy.join("calls.log");
    let _ = std::fs::remove_file(&log);
    let path = format!("{}:{}", spy.display(), std::env::var("PATH").unwrap());
    let mut cmd = stapel(dir);
    cmd.args(args)
        .env("PATH", path)
        .env("SPY_LOG", &log)
        .env("SPY_REAL", real_git())
        .env("SPY_PGID", group_of(std::process::id()));
    for (key, value) in env {
        cmd.env(key, value);
    }
    let out = cmd.output().unwrap();
    Run {
        code: out.status.code(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        calls: std::fs::read_to_string(&log).unwrap_or_default(),
    }
}

/// The text of the golden file `name` is compared with `actual`; with `STAPEL_GOLDEN_ACTUAL` set to a folder,
/// `actual` is written there first, so that a golden file can be made from it.
fn compare_golden(name: &str, actual: &str) {
    if let Ok(folder) = std::env::var("STAPEL_GOLDEN_ACTUAL") {
        std::fs::write(Path::new(&folder).join(name), actual).unwrap();
    }
    let golden = common::golden_checked(name);
    assert_eq!(actual, golden, "the golden file {name}");
}

// AC-12: the calls of git of each command, with `GIT_DIR` and `GIT_INDEX_FILE` set and not set, and
// `GIT_WORK_TREE` with them. STP-90 AC-6: `check` and `check --list` run with all four Repository variables, and
// each of their calls is compared with the call of the same place of the run without them.
#[test]
fn calls_match_the_golden() {
    let spy = spy_dir();
    let mut text = String::new();
    text.push_str(
        "Each command runs with `GIT_DIR` and `GIT_INDEX_FILE` not set, then set. A call is written as its\n\
         arguments; `| cwd` is a folder other than the top of the repository, `| own` a call outside the process\n\
         group of `stapel`, `| env` the `GIT_` variables other than the usual three (`-NAME`: one of them is\n\
         missing). In a run with the variables set, a call that has the arguments of the call of the same place\n\
         above and both variables is only counted; every other call is written with its place. `check` and\n\
         `check --list` run with `GIT_WORK_TREE` and `GIT_COMMON_DIR` too; there a call that is equal to the call of\n\
         the same place above and has none of the four variables is only counted.\n",
    );
    for (label, args) in COMMANDS {
        let mut plain: Vec<Call> = Vec::new();
        for set in [false, true] {
            let repo = repo_for(label);
            let dir = repo.path();
            let start = repo.start();
            let real = dir.canonicalize().unwrap();
            let all_four = args.first() == Some(&"check");
            let mut env: Vec<(&str, String)> = if set {
                vec![
                    ("GIT_DIR", real.join(".git").display().to_string()),
                    ("GIT_INDEX_FILE", real.join(".git/index").display().to_string()),
                    ("GIT_WORK_TREE", real.display().to_string()),
                ]
            } else {
                Vec::new()
            };
            if set && all_four {
                env.push(("GIT_COMMON_DIR", real.join(".git").display().to_string()));
            }
            let tree = Some("<repo>");
            let done = run(&start, args, spy.path(), &env);
            let calls = compact(&normalized(&done.calls, dir));
            let code = done.code.map_or("none".to_string(), |c| c.to_string());
            if !set {
                text.push_str(&format!("=== {label} | not set | exit {code} | {} calls ===\n", calls.len()));
                for call in &calls {
                    text.push_str(&format!("{}\n", call.line()));
                }
                plain = calls;
                continue;
            }
            let equal = |i: usize, c: &Call| {
                plain.get(i).is_some_and(|p| {
                    if all_four {
                        c.equals_without_variables(p)
                    } else {
                        c.passes_on(p, tree)
                    }
                })
            };
            let same = calls.iter().enumerate().filter(|(i, c)| equal(*i, c)).count();
            let what = if all_four { "with none of the variables" } else { "like the calls above" };
            text.push_str(&format!(
                "=== {label} | set | exit {code} | {} calls, {same} {what} ===\n",
                calls.len()
            ));
            for (i, call) in calls.iter().enumerate() {
                if !equal(i, call) {
                    text.push_str(&format!("#{} {}\n", i + 1, call.line()));
                }
            }
        }
    }
    compare_golden("git_calls.txt", &text);
}

// AC-13: the text, the stream and the exit code of each command when git is missing, when git exits with 128
// and two lines, and when the folder is outside a repository.
#[test]
fn failure_texts() {
    let spy = spy_dir();
    let empty = common::bare_dir();
    let mut text = String::new();
    for (label, args) in COMMANDS {
        let cases = ["git is missing", "git exits 128 with two lines", "the folder is outside a repository"];
        for case in cases {
            let (repo, outside);
            let (root, start, env): (PathBuf, PathBuf, Vec<(&str, String)>) = match case {
                "git is missing" => {
                    repo = repo_for(label);
                    (
                        repo.path().to_path_buf(),
                        repo.start(),
                        vec![("PATH", empty.path().display().to_string())],
                    )
                }
                "git exits 128 with two lines" => {
                    repo = repo_for(label);
                    (repo.path().to_path_buf(), repo.start(), vec![("SPY_FAIL", "1".to_string())])
                }
                _ => {
                    outside = common::bare_dir();
                    (outside.path().to_path_buf(), outside.path().to_path_buf(), Vec::new())
                }
            };
            let done = run_failing(&start, args, spy.path(), &env);
            text.push_str(&format!(
                "=== {label} | {case} | exit {} ===\n",
                done.code.map_or("none".to_string(), |c| c.to_string())
            ));
            text.push_str("--- stdout\n");
            text.push_str(&normalized(&done.stdout, &root));
            text.push_str("--- stderr\n");
            text.push_str(&normalized(&done.stderr, &root));
        }
    }
    compare_golden("git_failures.txt", &text);
}

/// Like `run`, but a `PATH` in `env` is the whole `PATH` of the command, without the spy.
fn run_failing(dir: &Path, args: &[&str], spy: &Path, env: &[(&str, String)]) -> Run {
    if env.iter().any(|(k, _)| *k == "PATH") {
        let mut cmd = stapel(dir);
        cmd.args(args);
        for (key, value) in env {
            cmd.env(key, value);
        }
        let out = cmd.output().unwrap();
        return Run {
            code: out.status.code(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            calls: String::new(),
        };
    }
    run(dir, args, spy, env)
}
