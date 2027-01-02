//! STP-90 AC-1 to AC-10: `stapel check` works on the repository of its folder whatever `GIT_DIR`,
//! `GIT_WORK_TREE`, `GIT_INDEX_FILE` and `GIT_COMMON_DIR` say, and changes nothing of the repository
//! or of the one that a variable names. AC-1 is `same_result`, AC-2 `nothing_moves`, AC-3
//! `another_repository`, AC-4 `list_and_history`, AC-5 `from_a_git_hook`, AC-6 the calls of git (the
//! golden test `git_calls`), AC-7 `only_through_git_dir`, AC-8 `empty_or_missing`, AC-9
//! `refused_in_pre_commit` and AC-10 `git_folder_and_ticket_stay`.
//!
//! STP-91 stands here too: AC-4 (every file of the git folder in `only_through_git_dir`), AC-5 (every file
//! of the git folder of the other repository in `another_repository`), AC-6 (`staged_only_in_pre_commit`)
//! and AC-7 (the own index of the repository in `refused_in_pre_commit`). The `GIT_` variables of the shell
//! that runs the tests are dropped when the test program starts (`common` holds the macro).
//!
//! Each test makes its own repositories in temporary folders, with the fake cargo of `common`, and sets the
//! variables only on the process it starts. Each test that expects a passing check first asserts that the
//! same check without the variables passes, so that a broken fixture fails.

mod common;

use common::{commit, git_config, git_in, read, set_section, stapel, write};
use std::path::{Path, PathBuf};

const VARIABLES: [&str; 4] = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR"];

/// Every file under the git folder `dir` with its bytes, sorted by path. It runs no git command, so that
/// only the program under test can change what it reads.
fn git_files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let rel = path.strip_prefix(root).unwrap().display().to_string();
                out.push((rel, std::fs::read(&path).unwrap_or_default()));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// Fails with the names of the files of two `git_files` snapshots that differ.
#[track_caller]
fn assert_same_files(before: &[(String, Vec<u8>)], after: &[(String, Vec<u8>)], context: &str) {
    let mut diff = String::new();
    for (name, bytes) in before {
        match after.iter().find(|(n, _)| n == name) {
            None => diff.push_str(&format!("gone: {name}\n")),
            Some((_, now)) if now != bytes => diff.push_str(&format!("changed: {name}\n")),
            _ => {}
        }
    }
    for (name, _) in after.iter().filter(|(n, _)| !before.iter().any(|(b, _)| b == n)) {
        diff.push_str(&format!("new: {name}\n"));
    }
    assert!(diff.is_empty(), "{context}: the git folder changed:\n{diff}");
}

/// A repository with ticket ABC-1 (one passing step, a fake cargo), all committed, an ignored file
/// `local.env`, and, when `linked`, a linked worktree `wt` of it that holds the same ignored file.
struct Fixture {
    _repo: tempfile::TempDir,
    _tools: tempfile::TempDir,
    main: PathBuf,
    /// The folder the check runs in: `main`, or the linked worktree.
    top: PathBuf,
}

fn fixture(linked: bool) -> Fixture {
    let repo = common::git_repo();
    common::git_in(repo.path(), &["symbolic-ref", "HEAD", "refs/heads/master"]);
    git_config(repo.path(), "user.email", "test-user@example.invalid");
    let tools = common::bare_dir();
    let dir = repo.path();
    write(dir, "Cargo.toml", "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n");
    write(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
    write(dir, "Cargo.lock", "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n");
    write(dir, ".gitignore", "/target\nlocal.env\n");
    stapel(dir).args(["init", "--prefix", "ABC"]).assert().success();
    stapel(dir).args(["new", "First"]).assert().success();
    commit(dir, "initial");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn needs_two() {\n    // fake: needs pub fn two\n}\n",
    );
    commit(dir, "ABC-1 step 1 RED: two is missing");
    write(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\npub fn two() {}\n");
    commit(dir, "ABC-1 step 1 GREEN: two");
    let base = git_in(dir, &["rev-parse", "HEAD~2"]).trim().to_string();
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
    let text: String = read(dir, ".stapel/stapel.toml")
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
    let main = dir.canonicalize().unwrap();
    write(&main, "local.env", "SECRET=1\n");
    let mut top = main.clone();
    if linked {
        let wt = tools.path().join("wt");
        git_in(&main, &["worktree", "add", "-q", "-b", "side", &wt.display().to_string(), "HEAD"]);
        top = wt.canonicalize().unwrap();
        write(&top, "local.env", "SECRET=2\n");
        // The grammar library is an ignored build product of the repository it was built in.
        let home = tools.path().join("home");
        common::build_grammar(&top, &stapel_testkit::fake_cargo_path(&bin), &home);
    }
    Fixture { _repo: repo, _tools: tools, main, top }
}

/// The value of the Repository variable `name` for the repository whose working folder is `top`.
fn value_of(top: &Path, name: &str) -> String {
    let gitdir = git_in(top, &["rev-parse", "--absolute-git-dir"]).trim().to_string();
    match name {
        "GIT_DIR" => gitdir,
        "GIT_WORK_TREE" => top.display().to_string(),
        "GIT_INDEX_FILE" => format!("{gitdir}/index"),
        "GIT_COMMON_DIR" => git_in(top, &["rev-parse", "--path-format=absolute", "--git-common-dir"])
            .trim()
            .to_string(),
        _ => panic!("not a Repository variable: {name}"),
    }
}

/// The variables `names` with the values of the repository whose working folder is `of`.
fn variables_of(of: &Path, names: &[&str]) -> Vec<(String, String)> {
    names.iter().map(|n| (n.to_string(), value_of(of, n))).collect()
}

struct Done {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Done {
    /// The exit code and the result lines of a check: the step lines and the result line.
    fn results(&self) -> String {
        let lines: Vec<&str> = self
            .stdout
            .lines()
            .filter(|l| l.starts_with("step ") || l.starts_with("result:"))
            .collect();
        format!("exit {}\n{}", self.code, lines.join("\n"))
    }
}

/// `stapel check ABC-1 <args>` in `dir`, with the variables `vars` set on the process.
fn check(dir: &Path, args: &[&str], vars: &[(String, String)]) -> Done {
    let mut cmd = stapel(dir);
    cmd.args(["check", "ABC-1"]).args(args);
    for (key, value) in vars {
        cmd.env(key, value);
    }
    let out = cmd.output().unwrap();
    Done {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// The State of the repository whose working folder is `top` (its git folder must be found from there).
#[derive(PartialEq, Debug)]
struct State {
    files: Vec<String>,
    head: String,
    refs: String,
    index: String,
}

/// Every file under `top` with a checksum of its content (ignored files too, but not `.git` and not the
/// ticket folder), one line each, sorted.
fn files_of(top: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let rel = path.strip_prefix(root).unwrap().display().to_string();
            if rel == ".git" || rel == ".stapel/tickets/ABC-1" {
                continue;
            }
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let bytes = std::fs::read(&path).unwrap();
                let sum = bytes
                    .iter()
                    .fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100000001b3));
                out.push(format!("{rel} {} bytes, sum {sum:x}", bytes.len()));
            }
        }
    }
    let mut files = Vec::new();
    walk(top, top, &mut files);
    files.sort();
    files
}

/// The State of `top`: its files, the `HEAD`, the branches and the index entries.
fn state(top: &Path) -> State {
    let files = files_of(top);
    let sym = std::process::Command::new("git")
        .args(["symbolic-ref", "-q", "HEAD"])
        .current_dir(top)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    let head = format!(
        "{} {}",
        String::from_utf8_lossy(&sym.stdout).trim(),
        git_in(top, &["rev-parse", "HEAD"]).trim()
    );
    State {
        files,
        head,
        refs: git_in(top, &["for-each-ref"]),
        index: git_in(top, &["ls-files", "--stage"]),
    }
}

/// Fails with the parts of the State that differ.
#[track_caller]
fn assert_state(before: &(State, State), after: &(State, State), context: &str) {
    let mut diff = String::new();
    for (name, b, a) in [("checked", &before.0, &after.0), ("main", &before.1, &after.1)] {
        for file in b.files.iter().filter(|f| !a.files.contains(f)) {
            diff.push_str(&format!("{name}: gone or changed: {file}\n"));
        }
        for file in a.files.iter().filter(|f| !b.files.contains(f)) {
            diff.push_str(&format!("{name}: new or changed: {file}\n"));
        }
        for (what, x, y) in [("HEAD", &b.head, &a.head), ("refs", &b.refs, &a.refs), ("index", &b.index, &a.index)] {
            if x != y {
                diff.push_str(&format!("{name}: {what} was {x:?}, is {y:?}\n"));
            }
        }
    }
    assert!(diff.is_empty(), "{context}:\n{diff}");
}

/// A second repository with commits, an ignored file and a staged change.
fn other_repo() -> tempfile::TempDir {
    let other = common::git_repo();
    let dir = other.path();
    git_config(dir, "user.email", "other-user@example.invalid");
    write(dir, ".gitignore", "secret.txt\n");
    write(dir, "a.txt", "one\n");
    commit(dir, "first");
    write(dir, "a.txt", "two\n");
    commit(dir, "second");
    write(dir, "secret.txt", "ignored\n");
    write(dir, "b.txt", "staged\n");
    git_in(dir, &["add", "b.txt"]);
    other
}

/// The fixture in its two places: the main checkout and a linked worktree.
const PLACES: [bool; 2] = [false, true];

/// The sets of variables of the Cases table: each of the two main ones, both, and all four.
fn sets() -> Vec<Vec<&'static str>> {
    vec![
        vec!["GIT_DIR"],
        vec!["GIT_WORK_TREE"],
        vec!["GIT_DIR", "GIT_WORK_TREE"],
        VARIABLES.to_vec(),
    ]
}

// AC-1: the exit code and the results are those of a run without the variables, in the main checkout and
// in a linked worktree, and at each level with all four variables.
#[test]
fn same_result() {
    let mut cases: Vec<(bool, Vec<&str>, Vec<&str>)> = Vec::new();
    for linked in PLACES {
        for names in sets() {
            cases.push((linked, names, vec![]));
        }
    }
    for level in ["steps", "head", "full"] {
        cases.push((false, VARIABLES.to_vec(), vec!["--level", level]));
    }
    for (linked, names, args) in cases {
        let plain = fixture(linked);
        let base = check(&plain.top, &args, &[]);
        assert_eq!(base.code, 0, "a run without the variables must pass: {}{}", base.stdout, base.stderr);
        let set = fixture(linked);
        let vars = variables_of(&set.top, &names);
        let done = check(&set.top, &args, &vars);
        assert_eq!(
            done.results(),
            base.results(),
            "linked {linked}, variables {names:?}, args {args:?}: {}{}",
            done.stdout,
            done.stderr
        );
    }
}

// AC-2: the State of the repository is as it was, in the same cases.
#[test]
fn nothing_moves() {
    for linked in PLACES {
        let plain = fixture(linked);
        let before = (state(&plain.top), state(&plain.main));
        let base = check(&plain.top, &[], &[]);
        assert_eq!(base.code, 0, "a run without the variables must pass: {}{}", base.stdout, base.stderr);
        assert_state(&before, &(state(&plain.top), state(&plain.main)), "a run without the variables moves nothing");
        for names in sets() {
            let set = fixture(linked);
            let before = (state(&set.top), state(&set.main));
            let vars = variables_of(&set.top, &names);
            check(&set.top, &[], &vars);
            let after = (state(&set.top), state(&set.main));
            assert_state(&before, &after, &format!("linked {linked}, variables {names:?}"));
        }
    }
}

// AC-3: a variable that names another repository does not move the check, and nothing changes in either.
#[test]
fn another_repository() {
    let plain = fixture(false);
    let base = check(&plain.top, &[], &[]);
    assert_eq!(base.code, 0, "a run without the variables must pass: {}{}", base.stdout, base.stderr);
    let mut cases: Vec<Vec<&str>> = VARIABLES.iter().map(|v| vec![*v]).collect();
    cases.push(VARIABLES.to_vec());
    for names in cases {
        let f = fixture(false);
        let other = other_repo();
        let other_top = other.path().canonicalize().unwrap();
        let before = (state(&f.top), state(&other_top));
        let vars = variables_of(&other_top, &names);
        // The files of the git folder are read after the last git command of the test before the check and
        // before the first one after it, so that only the check can change them.
        let git_dir = other_top.join(".git");
        let files_before = git_files(&git_dir);
        let done = check(&f.top, &[], &vars);
        let files_after = git_files(&git_dir);
        assert_eq!(done.results(), base.results(), "variables {names:?}: {}{}", done.stdout, done.stderr);
        assert_same_files(&files_before, &files_after, &format!("variables {names:?}"));
        assert_state(&before, &(state(&f.top), state(&other_top)), &format!("variables {names:?}"));
    }
}

// AC-8: a variable that is empty or names a missing path gives the result of a run without it, and the
// path is not created.
#[test]
fn empty_or_missing() {
    let plain = fixture(false);
    let base = check(&plain.top, &[], &[]);
    assert_eq!(base.code, 0, "a run without the variables must pass: {}{}", base.stdout, base.stderr);
    for name in VARIABLES {
        for empty in [true, false] {
            let f = fixture(false);
            let missing = f.top.parent().unwrap().join(format!("missing-{name}"));
            let value = if empty { String::new() } else { missing.display().to_string() };
            let before = (state(&f.top), state(&f.main));
            let done = check(&f.top, &[], &[(name.to_string(), value.clone())]);
            assert_eq!(done.results(), base.results(), "{name}={value:?}: {}{}", done.stdout, done.stderr);
            assert!(!missing.exists(), "{name}={value:?} created {}", missing.display());
            assert_state(&before, &(state(&f.top), state(&f.main)), &format!("{name}={value:?}"));
        }
    }
}

// AC-4: `--list` and `--history` print what they print without the variables.
#[test]
fn list_and_history() {
    let f = fixture(false);
    let other = other_repo();
    let other_top = other.path().canonicalize().unwrap();
    let mut cases: Vec<Vec<&str>> = VARIABLES.iter().map(|v| vec![*v]).collect();
    cases.push(VARIABLES.to_vec());
    for option in ["--list", "--history"] {
        let base = check(&f.top, &[option], &[]);
        assert_eq!(base.code, 0, "{option} without the variables must pass: {}{}", base.stdout, base.stderr);
        for names in &cases {
            let vars = variables_of(&other_top, names);
            let done = check(&f.top, &[option], &vars);
            assert_eq!(
                (done.code, &done.stdout, &done.stderr),
                (base.code, &base.stdout, &base.stderr),
                "{option}, variables {names:?}"
            );
        }
    }
}

/// The hook script: it writes its `GIT_` variables and the State of the repository before and after
/// a check into `out`, and the output and the exit code of the check.
fn hook_script(out: &Path) -> String {
    let stapel = assert_cmd::Command::cargo_bin("stapel").unwrap();
    let stapel = stapel.get_program().to_string_lossy().into_owned();
    let out = out.display();
    format!(
        "#!/bin/sh\n\
         state() {{\n\
           git symbolic-ref -q HEAD; git rev-parse HEAD; git for-each-ref; git ls-files --stage\n\
           find . -path ./.git -prune -o -path ./.stapel/tickets -prune -o -type f -exec cksum {{}} + | sort\n\
         }}\n\
         env | grep '^GIT_' | sort > '{out}/vars'\n\
         state > '{out}/before' 2>&1\n\
         (unset GIT_INDEX_FILE; git ls-files --stage) > '{out}/own_before' 2>&1\n\
         '{stapel}' check ABC-1 --level head > '{out}/stdout' 2> '{out}/stderr'\n\
         echo $? > '{out}/code'\n\
         state > '{out}/after' 2>&1\n\
         (unset GIT_INDEX_FILE; git ls-files --stage) > '{out}/own_after' 2>&1\n\
         exit 0\n"
    )
}

/// Installs the hook `name` in the repository of `f`, runs `start` (a git command that starts the hook)
/// in the folder of the check, and returns the folder of the hook's files.
fn run_hook(f: &Fixture, name: &str, start: &[&str]) -> tempfile::TempDir {
    use std::os::unix::fs::PermissionsExt;
    let out = common::bare_dir();
    let common_dir = value_of(&f.top, "GIT_COMMON_DIR");
    let hooks = Path::new(&common_dir).join("hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let path = hooks.join(name);
    std::fs::write(&path, hook_script(out.path())).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    let done = std::process::Command::new("git")
        .args(start)
        .current_dir(&f.top)
        .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir().canonicalize().unwrap())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        // The hook runs the same inside and outside an agent's shell, like `common::stapel`.
        .env_remove("STAPEL_ASSUME_TTY")
        .env_remove("CLAUDE_PROJECT_DIR")
        .env_remove("CLAUDECODE")
        .env_remove("CLAUDE_CODE_ENTRYPOINT")
        .env_remove("CLAUDE_CODE_EXECPATH")
        .output()
        .unwrap();
    assert!(done.status.success(), "git {start:?}: {}", String::from_utf8_lossy(&done.stderr));
    out
}

// AC-5: a `post-commit` or `pre-push` hook that starts `stapel check` on a clean tree gets a pass and leaves
// the State as it was. The variables that git gives to the hook (F-6) are asserted.
#[test]
fn from_a_git_hook() {
    // (hook, in a linked worktree, variables the hook must get, variables it must not get)
    let cases: [(&str, bool, &[&str], &[&str]); 3] = [
        ("post-commit", false, &["GIT_INDEX_FILE="], &["GIT_DIR="]),
        ("post-commit", true, &["GIT_DIR=", "GIT_INDEX_FILE="], &[]),
        ("pre-push", true, &["GIT_DIR="], &[]),
    ];
    for (hook, linked, must, must_not) in cases {
        // The same start without a hook: the tree is clean and the check passes.
        let plain = fixture(linked);
        git_in(&plain.top, &["commit", "-q", "--allow-empty", "-m", "a clean commit"]);
        let base = check(&plain.top, &["--level", "head"], &[]);
        assert_eq!(base.code, 0, "{hook}: a run without the variables must pass: {}{}", base.stdout, base.stderr);

        let f = fixture(linked);
        let start: Vec<&str> = if hook == "post-commit" {
            vec!["commit", "-q", "--allow-empty", "-m", "a clean commit"]
        } else {
            git_in(&f.main, &["init", "-q", "--bare", &f._tools.path().join("remote.git").display().to_string()]);
            git_in(
                &f.top,
                &["remote", "add", "origin", &f._tools.path().join("remote.git").display().to_string()],
            );
            vec!["push", "-q", "origin", "HEAD:refs/heads/pushed"]
        };
        let out = run_hook(&f, hook, &start);
        let vars = std::fs::read_to_string(out.path().join("vars")).unwrap_or_default();
        for name in must {
            assert!(vars.lines().any(|l| l.starts_with(name)), "{hook} linked {linked}: no {name} in\n{vars}");
        }
        for name in must_not {
            assert!(!vars.lines().any(|l| l.starts_with(name)), "{hook} linked {linked}: {name} in\n{vars}");
        }
        let read_out = |file: &str| std::fs::read_to_string(out.path().join(file)).unwrap_or_default();
        let code = read_out("code");
        assert_eq!(
            code.trim(),
            "0",
            "{hook} linked {linked}: {}{}",
            read_out("stdout"),
            read_out("stderr")
        );
        assert!(read_out("stdout").contains("result: pass"), "{hook}: {}", read_out("stdout"));
        assert_eq!(read_out("before"), read_out("after"), "{hook} linked {linked}");
    }
}

// AC-7: a repository that git finds only through `GIT_DIR` is refused: exit 2, `not a git repository`, and
// nothing changes.
#[test]
fn only_through_git_dir() {
    let f = fixture(false);
    let apart = common::bare_dir();
    let gitdir = apart.path().join("gitdir");
    std::fs::rename(f.main.join(".git"), &gitdir).unwrap();
    let files = files_of(&f.main);
    let git_before = git_files(&gitdir);
    assert!(git_before.iter().any(|(n, _)| n == "index"), "the fixture has no index file");
    let mut cmd = stapel(&f.main);
    cmd.args(["check", "ABC-1"])
        .env("GIT_DIR", &gitdir)
        .env("LC_ALL", "C");
    let out = cmd.output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(2), "{text}");
    assert!(text.contains("not a git repository"), "{text}");
    assert_eq!(files, files_of(&f.main));
    assert_same_files(&git_before, &git_files(&gitdir), "only through GIT_DIR");
}

// AC-9: a `pre-commit` hook of a real `git commit` that starts `stapel check` gets a refusal (exit 2,
// `uncommitted changes`), and the State of the repository is as it was when the check ends.
#[test]
fn refused_in_pre_commit() {
    // (in a linked worktree, `git commit -a` with a changed file instead of a staged change)
    for (linked, all) in [(false, false), (false, true), (true, false), (true, true)] {
        let f = fixture(linked);
        write(&f.top, "crates/tiny/src/lib.rs", "pub fn one() {}\npub fn two() {}\npub fn three() {}\n");
        let start: Vec<&str> = if all {
            vec!["commit", "-q", "-a", "-m", "a change"]
        } else {
            git_in(&f.top, &["add", "crates/tiny/src/lib.rs"]);
            vec!["commit", "-q", "-m", "a change"]
        };
        let out = run_hook(&f, "pre-commit", &start);
        let read_out = |file: &str| std::fs::read_to_string(out.path().join(file)).unwrap_or_default();
        let context = format!("linked {linked}, commit -a {all}");
        assert_eq!(read_out("code").trim(), "2", "{context}: {}{}", read_out("stdout"), read_out("stderr"));
        assert!(read_out("stderr").contains("uncommitted changes"), "{context}: {}", read_out("stderr"));
        let vars = read_out("vars");
        assert!(vars.lines().any(|l| l.starts_with("GIT_INDEX_FILE=")), "{context}: no GIT_INDEX_FILE in\n{vars}");
        assert_eq!(read_out("before"), read_out("after"), "{context}");
        // The index of the repository itself, read without the temporary index of the hook.
        assert!(read_out("own_before").contains("crates/tiny/src/lib.rs"), "{context}: {}", read_out("own_before"));
        assert_eq!(read_out("own_before"), read_out("own_after"), "{context}: the own index changed");
    }
}

// STP-91 AC-6: a `pre-commit` hook of a `git commit` with a change only in the index (the file in the work
// tree equals `HEAD`) gets a refusal (exit 2, `uncommitted changes`), and the State stays.
#[test]
fn staged_only_in_pre_commit() {
    for linked in PLACES {
        let f = fixture(linked);
        let lib = "crates/tiny/src/lib.rs";
        let head_text = read(&f.top, lib);
        write(&f.top, lib, "pub fn one() {}\npub fn two() {}\npub fn three() {}\n");
        git_in(&f.top, &["add", lib]);
        write(&f.top, lib, &head_text);
        assert_eq!(git_in(&f.top, &["diff", "HEAD", "--name-only"]), "", "linked {linked}: the work tree must equal HEAD");
        assert_eq!(read(&f.top, lib), head_text, "linked {linked}: the work tree must equal HEAD");
        assert_eq!(git_in(&f.top, &["diff", "--cached", "--name-only"]).trim(), lib);
        let out = run_hook(&f, "pre-commit", &["commit", "-q", "-m", "a staged change"]);
        let read_out = |file: &str| std::fs::read_to_string(out.path().join(file)).unwrap_or_default();
        let context = format!("linked {linked}");
        assert_eq!(read_out("code").trim(), "2", "{context}: {}{}", read_out("stdout"), read_out("stderr"));
        assert!(read_out("stderr").contains("uncommitted changes"), "{context}: {}", read_out("stderr"));
        assert_eq!(read_out("before"), read_out("after"), "{context}");
        assert_eq!(read_out("own_before"), read_out("own_after"), "{context}: the own index changed");
    }
}

// AC-10: with all four variables naming the own repository, each option of the check leaves the branches,
// `packed-refs`, the `HEAD` files, the settings, the list of worktrees and the files of the ticket folder as
// they were, in the main checkout and in a linked worktree.
#[test]
fn git_folder_and_ticket_stay() {
    /// The files that a check must not change, with their content: everything under `refs/`, `packed-refs`,
    /// the `HEAD` of the repository and of the worktree, `config`, the names in `worktrees/`, and the files
    /// of the ticket folder but its records of a check, with `ticket.md` without its generated block.
    fn kept(top: &Path) -> Vec<(String, Vec<u8>)> {
        fn walk(base: &Path, dir: &Path, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) {
            let Ok(entries) = std::fs::read_dir(dir) else { return };
            for entry in entries {
                let path = entry.unwrap().path();
                let rel = format!("{prefix}{}", path.strip_prefix(base).unwrap().display());
                if path.is_dir() {
                    walk(base, &path, prefix, out);
                } else if !rel.ends_with("runs.jsonl") {
                    let bytes = std::fs::read(&path).unwrap();
                    out.push((rel.clone(), common::without_review_block_of(&rel, bytes)));
                }
            }
        }
        let gitdir = PathBuf::from(value_of(top, "GIT_DIR"));
        let shared = PathBuf::from(value_of(top, "GIT_COMMON_DIR"));
        let mut out = Vec::new();
        walk(&shared, &shared.join("refs"), "git/", &mut out);
        for (name, path) in [
            ("packed-refs", shared.join("packed-refs")),
            ("HEAD", shared.join("HEAD")),
            ("worktree HEAD", gitdir.join("HEAD")),
            ("config", shared.join("config")),
        ] {
            out.push((format!("git/{name}"), std::fs::read(path).unwrap_or_default()));
        }
        if let Ok(entries) = std::fs::read_dir(shared.join("worktrees")) {
            for entry in entries {
                out.push((format!("git/worktrees/{}", entry.unwrap().file_name().to_string_lossy()), Vec::new()));
            }
        }
        let tickets = top.join(".stapel/tickets/ABC-1");
        walk(&tickets, &tickets, "ticket/", &mut out);
        out.sort();
        out
    }
    /// Fails with the names of the entries of `kept` that differ.
    #[track_caller]
    fn same(before: &[(String, Vec<u8>)], after: &[(String, Vec<u8>)], context: &str) {
        let mut diff = String::new();
        for (name, bytes) in before {
            match after.iter().find(|(n, _)| n == name) {
                None => diff.push_str(&format!("gone: {name}\n")),
                Some((_, now)) if now != bytes => diff.push_str(&format!(
                    "changed: {name}: {:?} became {:?}\n",
                    String::from_utf8_lossy(bytes).chars().take(120).collect::<String>(),
                    String::from_utf8_lossy(now).chars().take(120).collect::<String>()
                )),
                _ => {}
            }
        }
        for (name, _) in after.iter().filter(|(n, _)| !before.iter().any(|(b, _)| b == n)) {
            diff.push_str(&format!("new: {name}\n"));
        }
        assert!(diff.is_empty(), "{context}:\n{diff}");
    }
    let every_option: [&[&str]; 6] =
        [&[], &["--level", "steps"], &["--level", "head"], &["--level", "full"], &["--list"], &["--history"]];
    for linked in PLACES {
        let options: &[&[&str]] = if linked { &every_option[..1] } else { &every_option };
        // One repository for all the runs of a place: no run may change what is kept.
        let f = fixture(linked);
        let vars = variables_of(&f.top, &VARIABLES);
        for with_variables in [false, true] {
            for args in options {
                let before = kept(&f.top);
                let done = check(&f.top, args, if with_variables { &vars } else { &[] });
                let context = format!("linked {linked}, variables {with_variables}, args {args:?}");
                assert_eq!(done.code, 0, "{context}: {}{}", done.stdout, done.stderr);
                same(&before, &kept(&f.top), &context);
            }
        }
    }
}
