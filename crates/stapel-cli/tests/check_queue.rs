//! STP-79: a second `stapel check` of a repository waits for the first one (AC-17, AC-18, AC-19).
//!
//! A held check lock is a file that the test locks itself. Every child that the tests start ends
//! when its guard is dropped, and each wait of a test ends after 60 seconds with a failure.
#![allow(dead_code)]

mod common;

use common::{commit, write};

use std::io::{BufRead, BufReader, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(60);
const WAITING: &str = "waiting for stapel check: ";
const STALE_MARK: &str = "STAPEL_CHECK_LOCK_HELD";

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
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

/// A repository with a one-crate workspace, ticket ABC-1 and one passing step, all committed, and
/// the fake cargo as its `[check] cargo`. The scripts folder lives as long as the value.
struct Fixture {
    repo: tempfile::TempDir,
    scripts: tempfile::TempDir,
}

impl Fixture {
    fn dir(&self) -> &Path {
        self.repo.path()
    }
}

fn fixture() -> Fixture {
    build(true)
}

/// `fixture` with no step commit: ABC-1 has no steps.
fn fixture_without_steps() -> Fixture {
    build(false)
}

fn build(with_step: bool) -> Fixture {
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
    common::stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    common::stapel(dir).args(["new", "First"]).assert().success();
    commit(dir, "initial");
    if with_step {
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
    }
    let scripts = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(scripts.path().join("real")).unwrap();
    let fake = common::fake_cargo(&scripts.path().join("real"));
    let text = common::read(dir, ".stapel/stapel.toml");
    let text: String = text
        .lines()
        .map(|l| {
            if l.starts_with("timeout_secs = ") {
                format!("{l}\ncargo = \"{fake}\"\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    write(dir, ".stapel/stapel.toml", &text);
    commit(dir, "ABC-1: the check keys");
    Fixture { repo, scripts }
}

/// The path of the fake cargo of a fixture.
fn fake_of(fx: &Fixture) -> String {
    fx.scripts.path().join("real/cargo").to_string_lossy().into_owned()
}

/// A commit that sets `[check] cargo` to `program`.
fn set_cargo(fx: &Fixture, program: &str) {
    let text = common::read(fx.dir(), ".stapel/stapel.toml");
    let text: String = text
        .lines()
        .map(|l| {
            if l.starts_with("cargo = ") {
                format!("cargo = \"{program}\"\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    write(fx.dir(), ".stapel/stapel.toml", &text);
    commit(fx.dir(), "ABC-1: another cargo");
}

/// A second step in a commit pair, so that a check sees it only when it reads `HEAD` again.
fn add_step_two(dir: &Path) {
    write(
        dir,
        "crates/tiny/tests/second.rs",
        "#[test]\nfn needs_three() {\n    // fake: needs pub fn three\n}\n",
    );
    commit(dir, "ABC-1 step 2 RED: three is missing");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        "pub fn one() {}\npub fn two() {}\npub fn three() {}\n",
    );
    commit(dir, "ABC-1 step 2 GREEN: three");
}

/// A commit without the `[check]` section of `stapel.toml`.
fn drop_check_section(dir: &Path) {
    let text = common::read(dir, ".stapel/stapel.toml");
    let without: String = text
        .lines()
        .filter(|l| {
            !(l.starts_with("[check]")
                || l.starts_with("runner")
                || l.starts_with("timeout_secs")
                || l.starts_with("cargo = "))
        })
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(without, text);
    write(dir, ".stapel/stapel.toml", &without);
    commit(dir, "ABC-1: no check section");
}

fn lock_path(dir: &Path) -> PathBuf {
    dir.join(".git/stapel/check.lock")
}

/// The check lock held by the test, with `text` as the line of its holder.
struct Holder {
    file: std::fs::File,
}

fn hold(dir: &Path, text: &str) -> Holder {
    let path = lock_path(dir);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = std::fs::OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&path)
        .unwrap();
    file.try_lock().unwrap();
    let mut holder = Holder { file };
    holder.say(text);
    holder
}

impl Holder {
    /// Replaces the text of the file while the lock stays held.
    fn say(&mut self, text: &str) {
        self.file.set_len(0).unwrap();
        self.file.seek(SeekFrom::Start(0)).unwrap();
        self.file.write_all(text.as_bytes()).unwrap();
    }
}

/// A `stapel check` child. It ends when the value is dropped. Its lines arrive through a channel.
struct Running {
    child: Child,
    lines: mpsc::Receiver<(bool, String)>,
    seen: Vec<(bool, String)>,
    started: Instant,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn spawn(dir: &Path, key: &str, envs: &[(&str, &Path)]) -> Running {
    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("stapel"));
    cmd.args(["check", key, "--level", "head"])
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env(
            "GIT_CEILING_DIRECTORIES",
            std::env::temp_dir().canonicalize().unwrap(),
        )
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .env_remove(STALE_MARK)
        .env_remove("CLAUDE_PROJECT_DIR")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, value) in envs {
        cmd.env(name, value);
    }
    let mut child = cmd.spawn().unwrap();
    let (tx, lines) = mpsc::channel();
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    for (is_err, pipe) in [
        (false, Box::new(out) as Box<dyn std::io::Read + Send>),
        (true, Box::new(err)),
    ] {
        let tx = tx.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(pipe).lines().map_while(Result::ok) {
                if tx.send((is_err, line)).is_err() {
                    break;
                }
            }
        });
    }
    Running {
        child,
        lines,
        seen: Vec::new(),
        started: Instant::now(),
    }
}

impl Running {
    fn text(&self) -> String {
        self.seen
            .iter()
            .map(|(_, l)| format!("{l}\n"))
            .collect::<String>()
    }

    /// Reads lines until `done` holds for the lines seen; a child that ends first or a wait of
    /// more than 60 seconds is a failure.
    fn wait_for(&mut self, what: &str, done: impl Fn(&[(bool, String)]) -> bool) {
        let end = Instant::now() + LIMIT;
        loop {
            if done(&self.seen) {
                return;
            }
            let left = end.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(left) {
                Ok(line) => self.seen.push(line),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    panic!("no {what} in 60 seconds:\n{}", self.text())
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    panic!("the check ended before {what}:\n{}", self.text())
                }
            }
        }
    }

    /// Waits for the line `WAITING` + `rest` on standard error.
    fn wait_for_waiting(&mut self, rest: &str) {
        let want = format!("{WAITING}{rest}");
        self.wait_for(&format!("`{want}`"), |seen| {
            seen.iter().any(|(e, l)| *e && *l == want)
        });
    }

    /// Reads to the end of the output and waits for the exit; the exit code is `None` after a signal.
    fn finish(&mut self) -> Option<i32> {
        let end = Instant::now() + LIMIT;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(left) {
                Ok(line) => self.seen.push(line),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    panic!("the check did not end in 60 seconds:\n{}", self.text())
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status.code();
            }
            assert!(
                Instant::now() < end,
                "the check did not end in 60 seconds:\n{}",
                self.text()
            );
            std::thread::yield_now();
        }
    }

    fn waiting_lines(&self) -> Vec<String> {
        self.seen
            .iter()
            .filter(|(e, l)| *e && l.starts_with(WAITING))
            .map(|(_, l)| l.clone())
            .collect()
    }

    fn stderr_has(&self, text: &str) -> bool {
        self.seen.iter().any(|(e, l)| *e && l.contains(text))
    }

    fn still_waiting(&mut self) -> bool {
        self.child.try_wait().unwrap().is_none()
    }
}

/// Reads the lines that a check may print on its own in `dir`, with the lock free: exit code and text.
fn run_once(dir: &Path, key: &str) -> (Option<i32>, String) {
    let mut run = spawn(dir, key, &[]);
    let code = run.finish();
    (code, run.text())
}

/// The lock file is free and empty: nobody holds it and no text is left.
fn assert_lock_free(dir: &Path) {
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(lock_path(dir))
        .unwrap();
    assert!(file.try_lock().is_ok(), "the lock is still held");
    assert_eq!(std::fs::read_to_string(lock_path(dir)).unwrap(), "");
}

/// The pid of a holder text: `<KEY>, pid <pid>, since <time>` or a bare pid.
fn pid_of(text: &str) -> String {
    let text = text.trim();
    match text.split_once("pid ") {
        Some((_, rest)) => rest.split([',', ' ', '\n']).next().unwrap().to_string(),
        None => text.to_string(),
    }
}

/// A `[check] cargo` that, at its first test run, records the lock text, runs `stapel check` in its
/// own working folder (the copy of the check) and in `other`, then goes on with the fake cargo.
fn nested_cargo(scripts: &Path, fake: &str, lock: &Path, other: &Path, rec: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(rec).unwrap();
    let stapel = assert_cmd::cargo::cargo_bin("stapel");
    let body = format!(
        "#!/bin/sh\n\
         if [ \"$1\" = test ] && [ ! -e '{rec}/done' ]; then\n\
         : > '{rec}/done'\n\
         cat '{lock}' > '{rec}/lock-text'\n\
         '{stapel}' check ABC-1 --level head > '{rec}/own.out' 2>&1\n\
         echo $? > '{rec}/own.code'\n\
         (cd '{other}' && '{stapel}' check ABC-1 --level head > '{rec}/other.out' 2>&1\n\
         echo $? > '{rec}/other.code')\n\
         fi\n\
         exec '{fake}' \"$@\"\n",
        rec = rec.display(),
        lock = lock.display(),
        other = other.display(),
        stapel = stapel.display(),
    );
    let path = scripts.join("cargo");
    std::fs::write(&path, body).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_string_lossy().into_owned()
}

// AC-17: a held check lock is waited for; one line for each holder, as the holder wrote it; the
// judgement and the commit are those of the time the lock is taken.
#[test]
fn second_check_waits() {
    let when = "since 2026-12-01T10:00:00Z";

    // One holder: the text stays as it is, the waiter prints it once and runs after the release.
    let fx = fixture();
    let dir = fx.dir();
    let first = format!("ABC-9, pid 4242, {when}\n");
    let holder = hold(dir, &first);
    let mut run = spawn(dir, "ABC-1", &[]);
    run.wait_for_waiting(&format!("ABC-9, pid 4242, {when}"));
    assert!(run.still_waiting());
    assert_eq!(std::fs::read_to_string(lock_path(dir)).unwrap(), first);
    drop(holder);
    assert_eq!(run.finish(), Some(0), "{}", run.text());
    assert_eq!(run.waiting_lines().len(), 1, "{}", run.text());
    assert!(
        run.seen.iter().all(|(e, l)| *e || !l.starts_with(WAITING)),
        "{}",
        run.text()
    );
    assert!(
        run.seen.iter().any(|(_, l)| l.starts_with("result: pass")),
        "{}",
        run.text()
    );

    // A second holder after the first: two lines, in order.
    let fx = fixture();
    let dir = fx.dir();
    let mut holder = hold(dir, &format!("ABC-9, pid 4242, {when}\n"));
    let mut run = spawn(dir, "ABC-1", &[]);
    run.wait_for_waiting(&format!("ABC-9, pid 4242, {when}"));
    holder.say("ABC-8, pid 4243, since 2026-12-01T10:05:00Z\n");
    run.wait_for_waiting("ABC-8, pid 4243, since 2026-12-01T10:05:00Z");
    drop(holder);
    assert_eq!(run.finish(), Some(0), "{}", run.text());
    assert_eq!(
        run.waiting_lines(),
        [
            format!("{WAITING}ABC-9, pid 4242, {when}"),
            format!("{WAITING}ABC-8, pid 4243, since 2026-12-01T10:05:00Z"),
        ],
        "{}",
        run.text()
    );

    // A file with a pid only gives `pid <pid>`.
    let fx = fixture();
    let dir = fx.dir();
    let holder = hold(dir, "4242\n");
    let mut run = spawn(dir, "ABC-1", &[]);
    run.wait_for_waiting("pid 4242");
    drop(holder);
    assert_eq!(run.finish(), Some(0), "{}", run.text());
    assert_eq!(run.waiting_lines().len(), 1, "{}", run.text());

    // An empty file that stays empty for a second gives `an unknown holder`, not before.
    let fx = fixture();
    let dir = fx.dir();
    let holder = hold(dir, "");
    let mut run = spawn(dir, "ABC-1", &[]);
    run.wait_for_waiting("an unknown holder");
    assert!(
        run.started.elapsed() >= Duration::from_millis(900),
        "{:?}",
        run.started.elapsed()
    );
    drop(holder);
    assert_eq!(run.finish(), Some(0), "{}", run.text());
    assert_eq!(run.waiting_lines().len(), 1, "{}", run.text());

    // An empty file that gets its text at once: one line, with the text.
    let fx = fixture();
    let dir = fx.dir();
    let mut holder = hold(dir, "");
    let mut run = spawn(dir, "ABC-1", &[]);
    holder.say(&format!("ABC-9, pid 4242, {when}\n"));
    run.wait_for_waiting(&format!("ABC-9, pid 4242, {when}"));
    drop(holder);
    assert_eq!(run.finish(), Some(0), "{}", run.text());
    assert_eq!(run.waiting_lines().len(), 1, "{}", run.text());
    assert!(!run.stderr_has("unknown holder"), "{}", run.text());

    // A text of two lines and 300 characters is one line of 200 characters.
    let fx = fixture();
    let dir = fx.dir();
    let long = format!("{}\n{}\n", "a".repeat(150), "b".repeat(150));
    let holder = hold(dir, &long);
    let mut run = spawn(dir, "ABC-1", &[]);
    let want = format!("{} {}", "a".repeat(150), "b".repeat(49));
    run.wait_for_waiting(&want);
    drop(holder);
    assert_eq!(run.finish(), Some(0), "{}", run.text());

    // A commit made during the wait: the check that runs is the one of the new `HEAD`.
    let fx = fixture();
    let dir = fx.dir();
    let holder = hold(dir, &format!("ABC-9, pid 4242, {when}\n"));
    let mut run = spawn(dir, "ABC-1", &[]);
    run.wait_for_waiting(&format!("ABC-9, pid 4242, {when}"));
    add_step_two(dir);
    drop(holder);
    assert_eq!(run.finish(), Some(0), "{}", run.text());
    assert!(
        run.seen.iter().any(|(_, l)| l.starts_with("step 2: pass")),
        "{}",
        run.text()
    );
    assert_lock_free(dir);
}

// AC-18: a refusal of its own comes before the wait; a refusal that is there only at the turn
// exits 2 and frees the lock.
#[test]
fn refusals_do_not_wait() {
    // A dirty tree with a held lock.
    let fx = fixture();
    let dir = fx.dir();
    let holder = hold(dir, "ABC-9, pid 4242, since 2026-12-01T10:00:00Z\n");
    write(dir, "crates/tiny/src/dirty.rs", "// uncommitted\n");
    let mut run = spawn(dir, "ABC-1", &[]);
    assert_eq!(run.finish(), Some(2), "{}", run.text());
    assert!(run.stderr_has("uncommitted changes"), "{}", run.text());
    assert!(run.waiting_lines().is_empty(), "{}", run.text());
    drop(holder);

    // A ticket with no steps with a held lock.
    let fx = fixture_without_steps();
    let dir = fx.dir();
    let holder = hold(dir, "ABC-9, pid 4242, since 2026-12-01T10:00:00Z\n");
    let mut run = spawn(dir, "ABC-1", &[]);
    assert_eq!(run.finish(), Some(2), "{}", run.text());
    assert!(run.stderr_has("has no step commits"), "{}", run.text());
    assert!(run.waiting_lines().is_empty(), "{}", run.text());
    drop(holder);

    // No `[check]` with a held lock.
    let fx = fixture();
    let dir = fx.dir();
    drop_check_section(dir);
    let holder = hold(dir, "ABC-9, pid 4242, since 2026-12-01T10:00:00Z\n");
    let mut run = spawn(dir, "ABC-1", &[]);
    assert_eq!(run.finish(), Some(2), "{}", run.text());
    assert!(run.stderr_has("check is not configured"), "{}", run.text());
    assert!(run.waiting_lines().is_empty(), "{}", run.text());
    drop(holder);

    // A tree that gets dirty during the wait: exit 2 at the turn, the lock is free, a next check runs.
    let fx = fixture();
    let dir = fx.dir();
    let holder = hold(dir, "ABC-9, pid 4242, since 2026-12-01T10:00:00Z\n");
    let mut run = spawn(dir, "ABC-1", &[]);
    run.wait_for_waiting("ABC-9, pid 4242, since 2026-12-01T10:00:00Z");
    write(dir, "crates/tiny/src/dirty.rs", "// uncommitted\n");
    drop(holder);
    assert_eq!(run.finish(), Some(2), "{}", run.text());
    assert!(run.stderr_has("uncommitted changes"), "{}", run.text());
    assert_lock_free(dir);
    std::fs::remove_file(dir.join("crates/tiny/src/dirty.rs")).unwrap();
    let (code, text) = run_once(dir, "ABC-1");
    assert_eq!(code, Some(0), "{text}");

    // A `[check]` that is taken away during the wait: exit 2 at the turn, the lock is free.
    let fx = fixture();
    let dir = fx.dir();
    let holder = hold(dir, "ABC-9, pid 4242, since 2026-12-01T10:00:00Z\n");
    let mut run = spawn(dir, "ABC-1", &[]);
    run.wait_for_waiting("ABC-9, pid 4242, since 2026-12-01T10:00:00Z");
    drop_check_section(dir);
    drop(holder);
    assert_eq!(run.finish(), Some(2), "{}", run.text());
    assert!(run.stderr_has("check is not configured"), "{}", run.text());
    assert_lock_free(dir);
}

// AC-19: the notice of a dead holder names the pid alone, for the new holder text and for a file
// with only a pid.
#[test]
fn dead_holder_is_named_by_its_pid() {
    let notice = "notice: took over the check lock of process 999999999, which is not running";
    let fx = fixture();
    let dir = fx.dir();
    std::fs::create_dir_all(lock_path(dir).parent().unwrap()).unwrap();
    for text in [
        "ABC-9, pid 999999999, since 2026-12-01T10:00:00Z\n",
        "999999999\n",
    ] {
        std::fs::write(lock_path(dir), text).unwrap();
        let mut run = spawn(dir, "ABC-1", &[]);
        assert_eq!(run.finish(), Some(0), "{text}: {}", run.text());
        assert!(
            run.seen.iter().any(|(e, l)| *e && l == notice),
            "{text}: {}",
            run.text()
        );
        assert!(run.waiting_lines().is_empty(), "{text}: {}", run.text());
    }
}

// AC-19: a check that starts inside a run of `stapel check` of the same repository is refused and
// does not wait; one of another repository goes on; the mark of an ended check does not matter.
#[test]
fn nested_check_is_refused() {
    let fx = fixture();
    let other = fixture();
    let dir = fx.dir();
    let rec = fx.scripts.path().join("rec");
    let nested = nested_cargo(
        fx.scripts.path(),
        &fake_of(&fx),
        &lock_path(dir),
        other.dir(),
        &rec,
    );
    set_cargo(&fx, &nested);
    let mut run = spawn(dir, "ABC-1", &[]);
    assert_eq!(run.finish(), Some(0), "{}", run.text());
    let held = std::fs::read_to_string(rec.join("lock-text")).unwrap();
    let pid = pid_of(&held);
    assert!(!pid.is_empty(), "{held:?}");
    let own = std::fs::read_to_string(rec.join("own.out")).unwrap();
    assert_eq!(std::fs::read_to_string(rec.join("own.code")).unwrap().trim(), "2", "{own}");
    assert!(
        own.contains(&format!(
            "another stapel check runs in this repository (pid {pid})"
        )),
        "{own}"
    );
    assert!(!own.contains(WAITING), "{own}");
    let theirs = std::fs::read_to_string(rec.join("other.out")).unwrap();
    assert_eq!(
        std::fs::read_to_string(rec.join("other.code")).unwrap().trim(),
        "0",
        "{theirs}"
    );
    assert!(!theirs.contains("another stapel check"), "{theirs}");
    assert_lock_free(dir);

    // The mark of a check that has ended is of no weight: nothing holds the lock.
    let stale = lock_path(dir);
    let mut run = spawn(dir, "ABC-1", &[(STALE_MARK, &stale)]);
    assert_eq!(run.finish(), Some(0), "{}", run.text());
    assert!(run.waiting_lines().is_empty(), "{}", run.text());
}

// STP-86 AC-11: a check that ends frees all it holds, also when it is refused after the check copy was
// made (no cargo, a target folder that cannot be emptied, a bad or another Node pin) and when a step
// fails: the copy is gone from `git worktree list` and from TMPDIR, the lock of the check and the
// cargo slots are free, and the next check takes the lock and a slot at once. No real build starts:
// the cargo is the fake one and the tests are the stand-in of the junit fixture. The checks run with a
// `HOME` and a `TMPDIR` of their own, so the test holds in an agent shell and in CI.
#[test]
fn late_refusal_frees_all() {
    use std::os::unix::fs::PermissionsExt;

    struct Outcome {
        code: Option<i32>,
        out: String,
        err: String,
    }

    /// Puts the permissions of a folder back when the value is dropped.
    struct Restore(PathBuf);
    impl Drop for Restore {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
        }
    }

    /// One `stapel check ABC-1 --level head` in `dir` that is no agent shell and has no input; it is
    /// killed after 60 seconds, which fails the test.
    fn go(dir: &Path, home: &Path, tmp: &Path, path: Option<&str>) -> Outcome {
        let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("stapel"));
        cmd.args(["check", "ABC-1", "--level", "head"])
            .current_dir(dir)
            .env("HOME", home)
            .env("TMPDIR", tmp)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env(
                "GIT_CEILING_DIRECTORIES",
                std::env::temp_dir().canonicalize().unwrap(),
            )
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .env_remove(STALE_MARK)
            .env_remove("CLAUDE_PROJECT_DIR")
            .env_remove("CLAUDECODE")
            .env_remove("CLAUDE_CODE_ENTRYPOINT")
            .env_remove("CLAUDE_CODE_EXECPATH")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(path) = path {
            cmd.env("PATH", path);
        }
        let mut child = cmd.spawn().unwrap();
        let mut stdout = child.stdout.take().unwrap();
        let mut stderr = child.stderr.take().unwrap();
        let out = std::thread::spawn(move || {
            let mut text = String::new();
            let _ = std::io::Read::read_to_string(&mut stdout, &mut text);
            text
        });
        let err = std::thread::spawn(move || {
            let mut text = String::new();
            let _ = std::io::Read::read_to_string(&mut stderr, &mut text);
            text
        });
        let end = Instant::now() + LIMIT;
        let code = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status.code();
            }
            if Instant::now() > end {
                let _ = child.kill();
                let _ = child.wait();
                panic!("the check did not end in 60 seconds");
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        Outcome {
            code,
            out: out.join().unwrap(),
            err: err.join().unwrap(),
        }
    }

    /// No check copy is left in git or in TMPDIR, the lock of the check is free and empty, and every
    /// cargo lock file of this `HOME` is free and empty. The cargo lock folder is there when
    /// `slots` says so.
    fn freed(dir: &Path, home: &Path, tmp: &Path, slots: bool, what: &str) {
        assert_lock_free(dir);
        let listing = common::git_in(dir, &["worktree", "list"]);
        assert_eq!(listing.lines().count(), 1, "{what}: {listing}");
        let left: Vec<_> = std::fs::read_dir(tmp)
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert!(left.is_empty(), "{what}: left in TMPDIR: {left:?}");
        let folder = home.join(".cache/stapel");
        assert_eq!(folder.exists(), slots, "{what}: the cargo lock folder");
        if let Ok(entries) = std::fs::read_dir(&folder) {
            let mut seen = 0;
            for entry in entries.flatten() {
                let file = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(entry.path())
                    .unwrap();
                assert!(file.try_lock().is_ok(), "{what}: {:?} is held", entry.path());
                assert_eq!(std::fs::read_to_string(entry.path()).unwrap(), "", "{what}");
                seen += 1;
            }
            assert!(seen >= 2, "{what}: the worktree lock and a slot, {seen} files");
        }
    }

    /// The next check: it passes, it never waits for the lock or for a slot, and it frees all too.
    fn next(dir: &Path, home: &Path, tmp: &Path, path: Option<&str>, what: &str) {
        let run = go(dir, home, tmp, path);
        assert_eq!(run.code, Some(0), "{what}: {}{}", run.out, run.err);
        assert!(run.out.lines().any(|l| l.starts_with("result: pass")), "{what}: {}", run.out);
        assert!(!run.err.contains("waiting for"), "{what}: {}", run.err);
        freed(dir, home, tmp, true, what);
    }

    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path();
    let homes = tempfile::tempdir().unwrap();
    let home_of = |name: &str| {
        let home = homes.path().join(name);
        std::fs::create_dir_all(&home).unwrap();
        home
    };
    let only_system = Some("/usr/bin:/bin");

    // A pass, then a refusal 21 (no cargo), then the next check with a cargo on `PATH`.
    let fx = fixture();
    let dir = fx.dir();
    let home = home_of("pass");
    let run = go(dir, &home, tmp, None);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert!(run.out.lines().any(|l| l.starts_with("result: pass")), "{}", run.out);
    freed(dir, &home, tmp, true, "a pass");
    next(dir, &home, tmp, None, "a pass after a pass");

    let text: String = common::read(dir, ".stapel/stapel.toml")
        .lines()
        .filter(|l| !l.starts_with("cargo = "))
        .map(|l| format!("{l}\n"))
        .collect();
    write(dir, ".stapel/stapel.toml", &text);
    commit(dir, "ABC-1: no cargo key");
    let home = home_of("no-cargo");
    let run = go(dir, &home, tmp, only_system);
    assert_eq!(run.code, Some(2), "{}{}", run.out, run.err);
    assert!(
        run.err.lines().any(|l| l == "stapel: no cargo found in an absolute PATH entry"),
        "{}",
        run.err
    );
    assert!(!run.out.contains("ticket:"), "the copy was made, the header was not: {}", run.out);
    freed(dir, &home, tmp, false, "no cargo");
    let with_fake = format!("{}:/usr/bin:/bin", fx.scripts.path().join("real").display());
    next(dir, &home, tmp, Some(&with_fake), "after no cargo");

    // A refusal 21 again: a target folder that cannot be emptied (not for a user that may write
    // into any folder).
    let fx = fixture();
    let dir = fx.dir();
    let home = home_of("target");
    let target = dir.join(".git/stapel/check-target");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("file"), "x").unwrap();
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o555)).unwrap();
    let restore = Restore(target.clone());
    if std::fs::write(target.join("probe"), "").is_err() {
        let run = go(dir, &home, tmp, None);
        assert_eq!(run.code, Some(2), "{}{}", run.out, run.err);
        assert!(
            run.err.contains("stapel: check target folder not removed: "),
            "{}",
            run.err
        );
        freed(dir, &home, tmp, false, "a target folder that is not removed");
        drop(restore);
        next(dir, &home, tmp, None, "after a target folder that is not removed");
    }

    // A step that fails: the check ends with 1, frees all, and the next one does not wait.
    let fx = fixture();
    let dir = fx.dir();
    let home = home_of("fail");
    write(
        dir,
        "crates/tiny/tests/second.rs",
        "#[test]\nfn needs_three() {\n    // fake: needs pub fn three\n}\n",
    );
    commit(dir, "ABC-1 step 2 RED: three is missing");
    commit(dir, "ABC-1 step 2 GREEN: three is still missing");
    for what in ["a failed step", "a failed step after a failed step"] {
        let run = go(dir, &home, tmp, None);
        assert_ne!(run.code, Some(0), "{}{}", run.out, run.err);
        assert!(run.out.lines().any(|l| l.starts_with("result: fail")), "{}", run.out);
        assert!(!run.err.contains("waiting for"), "{}", run.err);
        freed(dir, &home, tmp, true, what);
    }

    // A refusal 23: a pin that is not a version, and a pin of another version than the `node` on `PATH`.
    let bin = tempfile::tempdir().unwrap();
    let node = bin.path().join("node");
    std::fs::write(&node, "#!/bin/sh\necho v20.11.1\n").unwrap();
    std::fs::set_permissions(&node, std::fs::Permissions::from_mode(0o755)).unwrap();
    let with_node = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    for (pin, line) in [
        ("lts/*", "stapel: .nvmrc: not a version: lts/*"),
        ("18", "stapel: node v20.11.1 does not match the pin 18 in .nvmrc"),
    ] {
        let repo = common::junit_repo();
        let dir = repo.dir();
        let home = home_of(&format!("pin-{}", pin.len()));
        write(dir, ".nvmrc", &format!("{pin}\n"));
        commit(dir, "setup: the pin");
        write(
            dir,
            "__tests__/x.test.ts",
            "it(\"one\", () => { /* needs src/ok.ts */ });\n",
        );
        commit(dir, "ABC-1 step 1 RED: one");
        write(dir, "src/ok.ts", "export const ok = 1;\n");
        commit(dir, "ABC-1 step 1 GREEN: one");
        let run = go(dir, &home, tmp, Some(&with_node));
        assert_eq!(run.code, Some(2), "{pin}: {}{}", run.out, run.err);
        assert!(run.err.lines().any(|l| l == line), "{pin}: {}", run.err);
        let lines: Vec<&str> = run.out.lines().collect();
        let ticket = lines.iter().position(|l| l.starts_with("ticket: ABC-1 at "));
        let level = lines.iter().position(|l| *l == "level: head");
        assert!(ticket.is_some() && level > ticket, "{pin}: {}", run.out);
        assert!(!run.out.contains("step 1:"), "no test ran: {}", run.out);
        freed(dir, &home, tmp, true, &format!("the pin {pin}"));
        std::fs::remove_file(dir.join(".nvmrc")).unwrap();
        commit(dir, "ABC-1: no pin");
        next(dir, &home, tmp, Some(&with_node), &format!("after the pin {pin}"));
    }
}

// STP-87 AC-21 (X2-3): a check that is refused after the check copy was made frees the cargo slot first,
// then the copy, then the lock of the check. The order is seen at the moment of the removal: a wrapper
// named `git` is first on `PATH` of the check, and at `worktree remove` it starts this test binary
// again, which tests the lock and the slots with `try_lock`, notes the answer and ends; then the
// wrapper runs the real git. Two refusals: the cargo that fails at `--version` (the locals of the
// preparation decide the order) and a Node pin of another version (the fields of `Prepared` decide it).
// The checks run with a `HOME` and a `TMPDIR` of their own, so the test holds in an agent shell.
#[test]
fn late_refusal_frees_in_order() {
    use std::os::unix::fs::PermissionsExt;

    // The probe: it writes `<removed path> lock=<held|free> slot=<held|free>` to the note file.
    if let Ok(note) = std::env::var("STP87_PROBE_NOTE") {
        let lock = PathBuf::from(std::env::var("STP87_PROBE_LOCK").unwrap());
        let slots = PathBuf::from(std::env::var("STP87_PROBE_SLOTS").unwrap());
        let removed = std::env::var("STP87_PROBE_REMOVED").unwrap();
        let file = std::fs::OpenOptions::new().read(true).write(true).open(&lock).unwrap();
        let lock_free = file.try_lock().is_ok();
        let mut slot_free = true;
        if let Ok(entries) = std::fs::read_dir(&slots) {
            for entry in entries.flatten() {
                let file = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(entry.path())
                    .unwrap();
                slot_free &= file.try_lock().is_ok();
            }
        }
        let mut notes = std::fs::OpenOptions::new().create(true).append(true).open(note).unwrap();
        writeln!(
            notes,
            "{removed} lock={} slot={}",
            if lock_free { "free" } else { "held" },
            if slot_free { "free" } else { "held" }
        )
        .unwrap();
        std::process::exit(0);
    }

    /// One `stapel check ABC-1 --level head` of `dir` with the wrapper first on `PATH`, followed by
    /// `path`. Returns the exit code, the text and the notes of the probe, one line for each removal.
    fn go(dir: &Path, home: &Path, tmp: &Path, path: &str) -> (Option<i32>, String, Vec<String>) {
        let wrapper = tempfile::tempdir().unwrap();
        let note = wrapper.path().join("notes");
        let real = path
            .split(':')
            .map(|p| Path::new(p).join("git"))
            .find(|p| p.is_absolute() && p.is_file())
            .expect("a git on PATH");
        let exe = stapel_testkit::test_binary_path();
        let script = wrapper.path().join("git");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\n\
                 if [ \"$1\" = worktree ] && [ \"$2\" = remove ]; then\n\
                 \tfor last; do :; done\n\
                 \tSTP87_PROBE_REMOVED=\"$last\" '{exe}' --exact late_refusal_frees_in_order --test-threads=1 >/dev/null 2>&1 \
                 || echo \"probe failed\" >> '{note}'\n\
                 fi\n\
                 exec '{real}' \"$@\"\n",
                exe = exe.display(),
                note = note.display(),
                real = real.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let out = Command::new(assert_cmd::cargo::cargo_bin("stapel"))
            .args(["check", "ABC-1", "--level", "head"])
            .current_dir(dir)
            .env("HOME", home)
            .env("TMPDIR", tmp)
            .env("PATH", format!("{}:{path}", wrapper.path().display()))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env(
                "GIT_CEILING_DIRECTORIES",
                std::env::temp_dir().canonicalize().unwrap(),
            )
            .env("STP87_PROBE_NOTE", &note)
            .env("STP87_PROBE_LOCK", lock_path(dir))
            .env("STP87_PROBE_SLOTS", home.join(".cache/stapel"))
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .env_remove(STALE_MARK)
            .env_remove("CLAUDE_PROJECT_DIR")
            .env_remove("CLAUDECODE")
            .env_remove("CLAUDE_CODE_ENTRYPOINT")
            .env_remove("CLAUDE_CODE_EXECPATH")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let notes = std::fs::read_to_string(&note).unwrap_or_default();
        (out.status.code(), text, notes.lines().map(String::from).collect())
    }

    /// At each removal the lock was held and the slot was free, the last removal is that of the check
    /// copy, and the cargo slot was taken at all (its folder is there).
    fn in_order(notes: &[String], tmp: &Path, home: &Path, text: &str, what: &str) {
        assert!(!notes.is_empty(), "{what}: no removal seen: {text}");
        let tmp_canon = tmp.canonicalize().unwrap();
        for note in notes {
            assert!(note.ends_with(" lock=held slot=free"), "{what}: {notes:?}: {text}");
        }
        let (copy, _) = notes.last().unwrap().split_once(' ').unwrap();
        assert!(
            Path::new(copy).starts_with(tmp) || Path::new(copy).starts_with(&tmp_canon),
            "{what}: the last removal is the check copy: {notes:?}"
        );
        assert!(
            Path::new(copy)
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("stapel-check-")),
            "{what}: {notes:?}"
        );
        assert!(home.join(".cache/stapel").is_dir(), "{what}: the slot was never taken");
    }

    let tmp = tempfile::tempdir().unwrap();
    let homes = tempfile::tempdir().unwrap();
    let path = std::env::var("PATH").unwrap_or_default();

    // A cargo that fails at `--version`: refused after the slot and the copy were made.
    let fx = fixture();
    let dir = fx.dir();
    set_cargo(&fx, "/usr/bin/false");
    let home = homes.path().join("cargo");
    std::fs::create_dir_all(&home).unwrap();
    let (code, text, notes) = go(dir, &home, tmp.path(), &path);
    assert_eq!(code, Some(2), "{text}");
    assert!(text.contains("/usr/bin/false"), "{text}");
    in_order(&notes, tmp.path(), &home, &text, "a cargo that fails");
    assert_lock_free(dir);

    // A Node pin of another version: refused after the header lines.
    let bin = tempfile::tempdir().unwrap();
    let node = bin.path().join("node");
    std::fs::write(&node, "#!/bin/sh\necho v20.11.1\n").unwrap();
    std::fs::set_permissions(&node, std::fs::Permissions::from_mode(0o755)).unwrap();
    let repo = common::junit_repo();
    let dir = repo.dir();
    write(dir, ".nvmrc", "18\n");
    commit(dir, "setup: the pin");
    write(
        dir,
        "__tests__/x.test.ts",
        "it(\"one\", () => { /* needs src/ok.ts */ });\n",
    );
    commit(dir, "ABC-1 step 1 RED: one");
    write(dir, "src/ok.ts", "export const ok = 1;\n");
    commit(dir, "ABC-1 step 1 GREEN: one");
    let home = homes.path().join("pin");
    std::fs::create_dir_all(&home).unwrap();
    let with_node = format!("{}:{path}", bin.path().display());
    let (code, text, notes) = go(dir, &home, tmp.path(), &with_node);
    assert_eq!(code, Some(2), "{text}");
    assert!(text.contains("does not match the pin 18"), "{text}");
    in_order(&notes, tmp.path(), &home, &text, "a Node pin");
    assert_lock_free(dir);
}

// AC-11 (X1-4): at the moment when git removes the check copy, the lock of the check is still held and
// the cargo slot is free; afterwards all is free and the copy is gone. A wrapper named `git` is first
// on `PATH` of the check. At `worktree remove` it starts this test binary again, which tests the
// two locks with `try_lock` and notes the answer, and then it runs the real git. Nothing waits for a time.
// Git removes three copies: the old fixed-name one twice when the new copy is made (the slot is not
// taken yet) and the check copy at the end.
#[test]
fn copy_goes_before_the_lock() {
    use std::os::unix::fs::PermissionsExt;

    // The probe: the test binary started by the wrapper. It writes `<removed path> lock=<held|free>
    // slot=<held|free>` to the note file and ends.
    if let Ok(note) = std::env::var("STP86_PROBE_NOTE") {
        let lock = PathBuf::from(std::env::var("STP86_PROBE_LOCK").unwrap());
        let slots = PathBuf::from(std::env::var("STP86_PROBE_SLOTS").unwrap());
        let removed = std::env::var("STP86_PROBE_REMOVED").unwrap();
        let file = std::fs::OpenOptions::new().read(true).write(true).open(&lock).unwrap();
        let lock_free = file.try_lock().is_ok();
        let mut slot_free = true;
        if let Ok(entries) = std::fs::read_dir(&slots) {
            for entry in entries.flatten() {
                let file = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(entry.path())
                    .unwrap();
                slot_free &= file.try_lock().is_ok();
            }
        }
        let mut notes = std::fs::OpenOptions::new().create(true).append(true).open(note).unwrap();
        writeln!(
            notes,
            "{removed} lock={} slot={}",
            if lock_free { "free" } else { "held" },
            if slot_free { "free" } else { "held" }
        )
        .unwrap();
        std::process::exit(0);
    }

    let fx = fixture();
    let dir = fx.dir();
    let tmp = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let wrapper = tempfile::tempdir().unwrap();
    let note = wrapper.path().join("notes");

    // The real git: the first `git` in the `PATH` of the test.
    let path = std::env::var("PATH").unwrap_or_default();
    let real = path
        .split(':')
        .map(|p| Path::new(p).join("git"))
        .find(|p| p.is_absolute() && p.is_file())
        .expect("a git on PATH");
    let exe = stapel_testkit::test_binary_path();
    let script = wrapper.path().join("git");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\n\
             if [ \"$1\" = worktree ] && [ \"$2\" = remove ]; then\n\
             \tfor last; do :; done\n\
             \tSTP86_PROBE_REMOVED=\"$last\" '{exe}' --exact copy_goes_before_the_lock --test-threads=1 >/dev/null 2>&1 \
             || echo \"probe failed\" >> '{note}'\n\
             fi\n\
             exec '{real}' \"$@\"\n",
            exe = exe.display(),
            note = note.display(),
            real = real.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

    let out = Command::new(assert_cmd::cargo::cargo_bin("stapel"))
        .args(["check", "ABC-1", "--level", "head"])
        .current_dir(dir)
        .env("HOME", home.path())
        .env("TMPDIR", tmp.path())
        .env("PATH", format!("{}:{path}", wrapper.path().display()))
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env(
            "GIT_CEILING_DIRECTORIES",
            std::env::temp_dir().canonicalize().unwrap(),
        )
        .env("STP86_PROBE_NOTE", &note)
        .env("STP86_PROBE_LOCK", lock_path(dir))
        .env("STP86_PROBE_SLOTS", home.path().join(".cache/stapel"))
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .env_remove(STALE_MARK)
        .env_remove("CLAUDE_PROJECT_DIR")
        .env_remove("CLAUDECODE")
        .env_remove("CLAUDE_CODE_ENTRYPOINT")
        .env_remove("CLAUDE_CODE_EXECPATH")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.lines().any(|l| l.starts_with("result: pass")), "{text}");

    // The wrapper was called for exactly three removals; at each the check lock was held, the slot free.
    let notes = std::fs::read_to_string(&note).unwrap_or_default();
    let lines: Vec<&str> = notes.lines().collect();
    assert_eq!(lines.len(), 3, "the removals seen by the wrapper: {notes:?}");
    // The binary resolves links, so the expected path is built from the resolved folder.
    let old = dir.canonicalize().unwrap().join(".git/stapel/check-worktree");
    for line in &lines[..2] {
        assert_eq!(*line, format!("{} lock=held slot=free", old.display()), "{notes}");
    }
    let (copy, state) = lines[2].split_once(' ').unwrap();
    assert_eq!(state, "lock=held slot=free", "the check copy is removed: {notes}");
    let tmp_canon = tmp.path().canonicalize().unwrap();
    assert!(
        Path::new(copy).starts_with(tmp.path()) || Path::new(copy).starts_with(&tmp_canon),
        "the copy is under TMPDIR: {notes}"
    );
    assert!(
        Path::new(copy)
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("stapel-check-")),
        "{notes}"
    );

    // After the process: the copy is gone and all is free.
    assert_lock_free(dir);
    let listing = common::git_in(dir, &["worktree", "list"]);
    assert_eq!(listing.lines().count(), 1, "{listing}");
    assert!(!Path::new(copy).exists(), "{copy}");
    let left: Vec<_> = std::fs::read_dir(tmp.path())
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert!(left.is_empty(), "left in TMPDIR: {left:?}");
    let mut seen = 0;
    for entry in std::fs::read_dir(home.path().join(".cache/stapel")).unwrap().flatten() {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(entry.path())
            .unwrap();
        assert!(file.try_lock().is_ok(), "{:?} is held", entry.path());
        assert_eq!(std::fs::read_to_string(entry.path()).unwrap(), "");
        seen += 1;
    }
    assert!(seen >= 2, "the worktree lock and a slot, {seen} files");
}
