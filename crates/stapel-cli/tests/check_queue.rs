//! STP-79: a second `stapel check` of a repository waits for the first one (AC-17, AC-18, AC-19).
//!
//! A held check lock is a file that the test locks itself. Every child that the tests start ends
//! when its guard is dropped, and each wait of a test ends after 60 seconds with a failure.
#![allow(dead_code)]

mod common;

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

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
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
