//! The `cargo` runner of `stapel check` (STP-4 AC-3): one run with a time limit, and a strict
//! reading of libtest's output.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

/// Output kept per stream; the rest is read and discarded.
pub const MAX_OUTPUT: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestState {
    Passed,
    /// A result line `FAILED`.
    Failed,
    /// The test's target did not compile.
    Compile,
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parsed {
    Counted(BTreeMap<String, TestState>),
    /// The run does not count; the reason.
    Unverified(String),
}

/// `running 1 test` or `running <n> tests`.
pub fn running_count(line: &str) -> Option<usize> {
    let rest = line.strip_prefix("running ")?;
    let (n, word) = rest.split_once(' ')?;
    let n: usize = n.parse().ok()?;
    let ok = (n == 1 && word == "test") || (n != 1 && word == "tests");
    ok.then_some(n)
}

/// A result line: the test name and its state.
fn result_line(line: &str) -> Option<(&str, TestState)> {
    let rest = line.strip_prefix("test ")?;
    let (name, state) = rest.split_once(" ... ")?;
    let name = name.strip_suffix(" - should panic").unwrap_or(name);
    let state = match state {
        "ok" => TestState::Passed,
        "FAILED" => TestState::Failed,
        s if s == "ignored" || s.starts_with("ignored, ") => TestState::Ignored,
        _ => return None,
    };
    Some((name, state))
}

/// `test result: ok. 2 passed; 0 failed; 1 ignored; …` as (passed, failed, ignored).
pub fn summary_counts(line: &str) -> Option<(u64, u64, u64)> {
    let rest = line.strip_prefix("test result: ")?;
    let (_, counts) = rest.split_once(". ")?;
    let get = |word: &str| -> Option<u64> {
        counts
            .split("; ")
            .find_map(|part| part.strip_suffix(&format!(" {word}")))?
            .trim()
            .parse()
            .ok()
    };
    Some((get("passed")?, get("failed")?, get("ignored")?))
}

/// The lines of libtest's own output: the captured output of a failing test, from its heading
/// `---- <name> stdout ----` up to the last `failures:` line of the output, is left out.
pub fn own_lines(output: &str) -> impl Iterator<Item = &str> {
    let last_failures = output
        .lines()
        .enumerate()
        .filter(|(_, l)| *l == "failures:")
        .map(|(i, _)| i)
        .last();
    let mut skipping = false;
    output.lines().enumerate().filter_map(move |(i, l)| {
        if l.starts_with("---- ") && l.ends_with(" stdout ----") {
            skipping = true;
            return None;
        }
        if skipping && Some(i) == last_failures {
            skipping = false;
        }
        if skipping {
            None
        } else {
            Some(l)
        }
    })
}


fn first_error(output: &str) -> String {
    output
        .lines()
        .find(|l| l.starts_with("error"))
        .unwrap_or("no error line")
        .chars()
        .take(200)
        .collect()
}

/// Reads one `cargo test -p <package> --test <target> -- --exact <names>` run. At RED, a compile
/// error of the step's test target fails every name; any other build error does not count. At
/// GREEN and HEAD any compile error fails every name.
pub fn parse_run(
    output: &str,
    names: &[String],
    exit: Option<i32>,
    target: &str,
    at_red: bool,
) -> Parsed {
    parse_run_streams(output, "", names, exit, target, at_red)
}

/// Like `parse_run`, with the two streams apart: libtest's own lines are looked for in the
/// standard output alone, so a `failures:` line on the standard error moves nothing; the lock text
/// counts on the standard error and in libtest's own lines, not in a captured output.
pub fn parse_run_streams(
    stdout: &str,
    stderr: &str,
    names: &[String],
    exit: Option<i32>,
    target: &str,
    at_red: bool,
) -> Parsed {
    let locked = |l: &str| l.contains("because --locked was passed");
    if stderr.lines().any(locked) || own_lines(stdout).any(locked) {
        return Parsed::Unverified("Cargo.lock is out of date".into());
    }
    let both = format!("{stdout}{stderr}");
    let output = both.as_str();
    let running: Vec<usize> = own_lines(stdout).filter_map(running_count).collect();
    if running.is_empty() {
        let compile: Vec<&str> = output
            .lines()
            .filter(|l| l.starts_with("error: could not compile"))
            .collect();
        if compile.is_empty() {
            return Parsed::Unverified(format!("cargo ran no test: {}", first_error(output)));
        }
        let ours = format!("(test \"{target}\")");
        if at_red && !compile.iter().all(|l| l.contains(&ours)) {
            return Parsed::Unverified(format!(
                "another target does not compile: {}",
                compile
                    .iter()
                    .find(|l| !l.contains(&ours))
                    .unwrap_or(&compile[0])
            ));
        }
        return Parsed::Counted(
            names
                .iter()
                .map(|n| (n.clone(), TestState::Compile))
                .collect(),
        );
    }
    let summaries: Vec<(u64, u64, u64)> = own_lines(stdout).filter_map(summary_counts).collect();
    if running.len() != 1 || summaries.len() != 1 {
        return Parsed::Unverified(format!(
            "the output has {} running lines and {} result summaries",
            running.len(),
            summaries.len()
        ));
    }
    if running[0] != names.len() {
        return Parsed::Unverified(format!(
            "cargo ran {} tests for {} names",
            running[0],
            names.len()
        ));
    }
    let mut states: BTreeMap<String, Vec<TestState>> = BTreeMap::new();
    for (name, state) in own_lines(stdout).filter_map(result_line) {
        if names.iter().any(|n| n == name) {
            states.entry(name.to_string()).or_default().push(state);
        }
    }
    let mut out = BTreeMap::new();
    for name in names {
        match states.get(name).map(Vec::as_slice) {
            Some([one]) => {
                out.insert(name.clone(), *one);
            }
            other => {
                return Parsed::Unverified(format!(
                    "{name} has {} result lines",
                    other.map_or(0, <[TestState]>::len)
                ));
            }
        }
    }
    let count = |s: TestState| out.values().filter(|v| **v == s).count() as u64;
    let (p, f, i) = summaries[0];
    if (p, f, i)
        != (
            count(TestState::Passed),
            count(TestState::Failed),
            count(TestState::Ignored),
        )
    {
        return Parsed::Unverified("the result summary does not match the result lines".into());
    }
    let agrees = match exit {
        Some(0) => f == 0,
        Some(101) => f > 0,
        _ => false,
    };
    if !agrees {
        return Parsed::Unverified(format!(
            "the exit code {} does not match {f} failed tests",
            exit.map_or("none".to_string(), |c| c.to_string())
        ));
    }
    Parsed::Counted(out)
}

#[derive(Debug, Clone)]
pub struct RunResult {
    pub exit: Option<i32>,
    pub timed_out: bool,
    /// stdout, then stderr.
    pub output: String,
    /// The standard output alone.
    pub stdout: String,
    /// The standard error alone.
    pub stderr: String,
    /// The standard output reached `MAX_OUTPUT` bytes and was cut.
    pub stdout_cut: bool,
}

/// Reads a stream into a shared buffer, keeping at most `MAX_OUTPUT` bytes; says when done.
fn read_capped(mut r: impl Read + Send + 'static) -> (Arc<Mutex<Vec<u8>>>, mpsc::Receiver<()>) {
    let kept = Arc::new(Mutex::new(Vec::new()));
    let (done, finished) = mpsc::channel();
    let buf_kept = Arc::clone(&kept);
    std::thread::spawn(move || {
        let mut buf = [0u8; 64 * 1024];
        loop {
            match r.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let mut k = buf_kept.lock().unwrap_or_else(|e| e.into_inner());
                    let room = MAX_OUTPUT.saturating_sub(k.len());
                    k.extend_from_slice(&buf[..n.min(room)]);
                }
            }
        }
        let _ = done.send(());
    });
    (kept, finished)
}

/// What a reader has read: it gets until `deadline` to reach the end of its stream, since a
/// process outside the group may hold the stream open for ever.
/// The flag is false when the stream was still open at the deadline.
fn collect(
    reader: (Arc<Mutex<Vec<u8>>>, mpsc::Receiver<()>),
    deadline: Instant,
) -> (Vec<u8>, bool) {
    let (kept, finished) = reader;
    let ended = !matches!(
        finished.recv_timeout(deadline.saturating_duration_since(Instant::now())),
        Err(mpsc::RecvTimeoutError::Timeout)
    );
    (
        kept.lock().unwrap_or_else(|e| e.into_inner()).clone(),
        ended,
    )
}

#[cfg(unix)]
fn own_group(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    cmd.process_group(0);
}

#[cfg(not(unix))]
fn own_group(_cmd: &mut Command) {}

#[cfg(unix)]
fn kill_group(pid: u32) {
    let _ = Command::new("kill")
        .args(["-KILL", "--", &format!("-{pid}")])
        .stderr(Stdio::null())
        .status();
}

#[cfg(not(unix))]
fn kill_group(_pid: u32) {}

/// Kills `pid` and every process it started, nested process groups included, except stapel's own
/// group (STP-35 AC-3). The table of processes is read again until no new descendant shows up,
/// since a process may fork while it is killed.
#[cfg(unix)]
fn kill_tree(pid: u32) {
    let own = std::process::id();
    let mut seen: Vec<(u32, u32)> = Vec::new();
    for _ in 0..5 {
        let Ok(out) = Command::new("ps")
            .args(["-A", "-o", "pid=,ppid=,pgid="])
            .stderr(Stdio::null())
            .output()
        else {
            break;
        };
        let table: Vec<(u32, u32, u32)> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|l| {
                let mut f = l.split_whitespace().map(|w| w.parse::<u32>().ok());
                Some((f.next()??, f.next()??, f.next()??))
            })
            .collect();
        let own_group = table.iter().find(|r| r.0 == own).map(|r| r.2);
        let mut tree = vec![pid];
        let mut i = 0;
        while i < tree.len() {
            let parent = tree[i];
            for r in table.iter().filter(|r| r.1 == parent) {
                if !tree.contains(&r.0) {
                    tree.push(r.0);
                }
            }
            i += 1;
        }
        let found: Vec<(u32, u32)> = table
            .iter()
            .filter(|r| tree.contains(&r.0) && r.0 != own && Some(r.2) != own_group)
            .map(|r| (r.0, r.2))
            .collect();
        let grew = found.iter().any(|f| !seen.contains(f));
        for (p, g) in &found {
            let _ = Command::new("kill")
                .args(["-KILL", "--", &p.to_string(), &format!("-{g}")])
                .stderr(Stdio::null())
                .status();
            if !seen.contains(&(*p, *g)) {
                seen.push((*p, *g));
            }
        }
        if !grew {
            break;
        }
    }
}

#[cfg(not(unix))]
fn kill_tree(_pid: u32) {}

/// The variable that a running `stapel check` sets to the path of its held check lock, so that a
/// check started inside the run is refused and does not wait for it (STP-79 AC-19).
pub const CHECK_LOCK_MARK: &str = "STAPEL_CHECK_LOCK_HELD";

/// Variables of the caller that reach a cargo run (STP-6 AC-8); the check adds its own.
pub const ENV_ALLOW: [&str; 11] = [
    "STAPEL_CARGO_LOCK_HELD",
    CHECK_LOCK_MARK,
    "HOME",
    "USER",
    "PATH",
    "LANG",
    "TMPDIR",
    "CARGO_HOME",
    "RUSTUP_HOME",
    "RUSTUP_TOOLCHAIN",
    "CARGO_BUILD_JOBS",
];

/// The cargo program (STP-6 AC-9): `configured` if set, else the first `cargo` in an absolute
/// `PATH` entry that is an executable regular file; relative entries are skipped.
pub fn resolve_cargo(configured: Option<&str>) -> Result<PathBuf, String> {
    if let Some(path) = configured {
        return Ok(PathBuf::from(path));
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .filter(|p| p.is_absolute())
        .map(|p| p.join("cargo"))
        .find(|p| is_executable_file(p))
        .ok_or_else(|| "no cargo found in an absolute PATH entry".to_string())
}

#[cfg(unix)]
fn is_executable_file(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable_file(p: &Path) -> bool {
    p.is_file()
}

/// The first line of `cargo --version` run in `dir`, cut to 200 bytes; `?` when empty. A failing
/// or slow run is an error (STP-6 AC-9, AC-11).
pub fn cargo_version(
    cargo: &Path,
    dir: &Path,
    target_dir: &Path,
    timeout: Duration,
) -> Result<String, String> {
    let run = run_cargo(cargo, dir, &["--version".to_string()], target_dir, timeout)
        .map_err(|e| format!("cargo --version: {e}"))?;
    if run.timed_out {
        return Err(format!(
            "cargo --version: the time limit of {} s ran out",
            timeout.as_secs()
        ));
    }
    if run.exit != Some(0) {
        return Err(format!("cargo --version failed (exit {:?})", run.exit));
    }
    let line = run.output.lines().next().unwrap_or("");
    let mut end = line.len().min(200);
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    let line = line[..end].trim_end();
    Ok(if line.is_empty() {
        "?".into()
    } else {
        line.into()
    })
}

/// Runs `cargo <args>` in `dir` in its own process group, killed as a group after `timeout`.
/// The run gets an empty environment plus the allow-listed variables of the caller.
pub fn run_cargo(
    cargo: &Path,
    dir: &Path,
    args: &[String],
    target_dir: &Path,
    timeout: Duration,
) -> Result<RunResult, String> {
    let mut cmd = allowed_env_command(cargo);
    cmd.args(args)
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target_dir)
        .env("CARGO_TERM_COLOR", "never");
    run_child(cmd, "cargo", timeout)
}

/// A watcher of one run (STP-45 AC-9): every `every` since `last`, `report` gets the standard error
/// read so far, and `last` is set to the instant of the report.
pub struct Watch<'a> {
    pub every: Duration,
    pub last: &'a std::cell::Cell<Instant>,
    pub report: &'a dyn Fn(&str),
}

/// `run_cargo` with a watcher.
pub fn run_cargo_watched(
    cargo: &Path,
    dir: &Path,
    args: &[String],
    target_dir: &Path,
    timeout: Duration,
    watch: &Watch<'_>,
) -> Result<RunResult, String> {
    let mut cmd = allowed_env_command(cargo);
    cmd.args(args)
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target_dir)
        .env("CARGO_TERM_COLOR", "never");
    run_child_watched(cmd, "cargo", timeout, Some(watch))
}

/// Runs `program args` in `dir` as `run_cargo` runs cargo: the same environment, process group and
/// time limit, plus the variables in `extra` (STP-28 AC-10, the junit Per-file run).
pub fn run_program(
    program: &Path,
    dir: &Path,
    args: &[String],
    extra: &[(&str, &str)],
    timeout: Duration,
) -> Result<RunResult, String> {
    let mut cmd = allowed_env_command(program);
    cmd.args(args).current_dir(dir).envs(extra.iter().copied());
    run_child(cmd, &program.display().to_string(), timeout)
}

/// A command with an empty environment plus the allow-listed variables of the caller.
fn allowed_env_command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.env_clear();
    for name in ENV_ALLOW {
        if let Some(mut value) = std::env::var_os(name) {
            // A relative `TMPDIR` would point elsewhere once the run changes folder.
            if name == "TMPDIR"
                && let Ok(abs) = std::path::absolute(&value)
            {
                value = abs.into_os_string();
            }
            cmd.env(name, value);
        }
    }
    cmd
}

/// Starts `cmd` in its own process group with piped output and no input, and waits for it up to
/// `timeout`; the group is killed after that. `what` names the program in messages.
fn run_child(cmd: Command, what: &str, timeout: Duration) -> Result<RunResult, String> {
    run_child_watched(cmd, what, timeout, None)
}

fn run_child_watched(
    mut cmd: Command,
    what: &str,
    timeout: Duration,
    watch: Option<&Watch<'_>>,
) -> Result<RunResult, String> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    own_group(&mut cmd);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("{what} did not start: {e}"))?;
    let out = child.stdout.take().expect("piped");
    let err = child.stderr.take().expect("piped");
    let out = read_capped(out);
    let err = read_capped(err);
    let err_so_far = Arc::clone(&err.0);
    let deadline = Instant::now() + timeout;
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() >= deadline => {
                timed_out = true;
                kill_tree(child.id());
                kill_group(child.id());
                let _ = child.kill();
                break child.wait().ok();
            }
            Ok(None) => {
                if let Some(w) = watch
                    && w.last.get().elapsed() >= w.every
                {
                    w.last.set(Instant::now());
                    let text = err_so_far.lock().unwrap_or_else(|e| e.into_inner()).clone();
                    (w.report)(&String::from_utf8_lossy(&text));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => return Err(format!("waiting for {what}: {e}")),
        }
    };
    // Children of the test that outlive it would keep the pipes open; the group goes too.
    kill_group(child.id());
    let drain = Instant::now() + Duration::from_secs(2);
    let (out_bytes, out_ended) = collect(out, drain);
    let stdout_cut = out_bytes.len() >= MAX_OUTPUT || !out_ended;
    let stdout = String::from_utf8_lossy(&out_bytes).into_owned();
    let mut output = stdout.clone();
    output.push('\n');
    let stderr = String::from_utf8_lossy(&collect(err, drain).0).into_owned();
    output.push_str(&stderr);
    Ok(RunResult {
        exit: status.and_then(|s| s.code()),
        timed_out,
        output,
        stdout,
        stderr,
        stdout_cut,
    })
}
