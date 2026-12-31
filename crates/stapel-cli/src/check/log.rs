//! The log of a check and the progress lines of its cargo runs (STP-45).

use super::{Runner, cargo_targets, printable};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The log of a check: the full output of every cargo run (STP-45 AC-1, AC-3).
/// The logs of the ticket beyond the newest 10 are removed when the log is made (AC-2), with the
/// warning `warning: old check log not removed: <path>: <error>` for one that stays.
pub(crate) struct CheckLog {
    key: String,
    path: PathBuf,
    state: std::cell::RefCell<LogState>,
}

enum LogState {
    /// No cargo run has started yet.
    Fresh,
    Open(std::fs::File),
    /// The file was made but a write failed.
    Broken,
    /// The file could not be made.
    Off,
}

impl CheckLog {
    pub(super) fn new(dir: &Path, key: &str, id: &str) -> CheckLog {
        let folder = std::path::absolute(dir.join("check-logs")).unwrap_or(dir.join("check-logs"));
        CheckLog {
            key: key.to_string(),
            path: folder.join(format!("{key}-{id}.log")),
            state: std::cell::RefCell::new(LogState::Fresh),
        }
    }

    /// Makes the file at the first cargo run and prints its path; later calls do nothing.
    pub(crate) fn begin(&self) {
        let mut state = self.state.borrow_mut();
        if !matches!(*state, LogState::Fresh) {
            return;
        }
        let made = stapel_core::safe_write::check_here(&self.path)
            .map_err(std::io::Error::other)
            .and_then(|()| self.path.parent().map_or(Ok(()), std::fs::create_dir_all))
            .and_then(|()| {
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&self.path)
            });
        match made {
            Ok(file) => {
                *state = LogState::Open(file);
                say!("log: {}", self.path.display());
                self.remove_old();
            }
            Err(e) => {
                *state = LogState::Off;
                warn!("warning: no check log: {e}");
            }
        }
    }

    /// Removes the logs of this ticket beyond the newest 10 (modification time, ties by name).
    fn remove_old(&self) {
        const KEEP: usize = 10;
        let Some(folder) = self.path.parent() else {
            return;
        };
        let Ok(entries) = std::fs::read_dir(folder) else {
            return;
        };
        let prefix = format!("{}-c-", self.key);
        let mut logs: Vec<(std::time::SystemTime, String)> = entries
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let id = name.strip_prefix(&prefix)?.strip_suffix(".log")?;
                let hex = id.len() == 12
                    && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
                if !hex {
                    return None;
                }
                let time = e.metadata().and_then(|m| m.modified()).ok()?;
                Some((time, name))
            })
            .collect();
        logs.sort();
        let excess = logs.len().saturating_sub(KEEP);
        for (_, name) in logs.into_iter().take(excess) {
            let path = folder.join(&name);
            if path == self.path {
                continue;
            }
            if let Err(e) = std::fs::remove_file(&path) {
                warn!("warning: old check log not removed: {}: {e}", path.display());
            }
        }
    }

    /// The path, when the log was made.
    pub(super) fn made(&self) -> Option<&Path> {
        match *self.state.borrow() {
            LogState::Open(_) | LogState::Broken => Some(&self.path),
            _ => None,
        }
    }

    /// Appends the header and the kept output of one cargo run.
    pub(crate) fn write_run(
        &self,
        stage: &str,
        cargo: &Path,
        args: &[String],
        run: &stapel_core::runner::RunResult,
    ) {
        use std::io::Write;
        let mut state = self.state.borrow_mut();
        let LogState::Open(file) = &mut *state else {
            return;
        };
        let mut text = format!("== {stage}: {} {}\n", cargo.display(), args.join(" "));
        for part in [&run.stdout, &run.stderr] {
            text.push_str(part);
            if !part.is_empty() && !part.ends_with('\n') {
                text.push('\n');
            }
        }
        if let Err(e) = file.write_all(text.as_bytes()) {
            *state = LogState::Broken;
            warn!("warning: check log write failed: {e}");
        }
    }
}

impl Runner<'_> {
    /// One cargo run with the progress watcher (STP-45 AC-9). `file` is the running file of a step
    /// run; a suite run reads it from its standard error.
    pub(crate) fn cargo_run(
        &self,
        stage: &str,
        file: Option<&str>,
        args: &[String],
        left: Duration,
    ) -> Result<stapel_core::runner::RunResult, String> {
        let report = |stderr: &str| {
            let running = match file {
                Some(f) => f.to_string(),
                None => {
                    let whole = stderr.rfind('\n').map_or("", |at| &stderr[..at + 1]);
                    cargo_targets(whole)
                        .pop()
                        .filter(|t| !t.is_empty())
                        .unwrap_or_else(|| "-".into())
                }
            };
            say!(
                "progress: {stage}, {running}, {} s",
                self.check_started.elapsed().as_secs()
            );
        };
        let watch = stapel_core::runner::Watch {
            every: self.progress_every,
            last: &self.last_progress,
            report: &report,
        };
        stapel_core::runner::run_cargo_watched(
            self.cargo,
            &self.wt.path,
            args,
            &self.target,
            left,
            &watch,
        )
    }

    /// What a cargo run that the time limit stopped printed last (STP-45 AC-10): the stage, the
    /// running file, then the last 20 lines of each kept stream.
    pub(crate) fn report_limit(&self, stage: &str, file: Option<&str>, run: &stapel_core::runner::RunResult) {
        let running = match file {
            Some(f) => f.to_string(),
            None => {
                let whole = run.stderr.rfind('\n').map_or("", |at| &run.stderr[..at + 1]);
                cargo_targets(whole)
                    .pop()
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| "-".into())
            }
        };
        say!("time limit: {stage}, {running}");
        for (mark, text) in [("out", &run.stdout), ("err", &run.stderr)] {
            let lines: Vec<&str> = text.lines().collect();
            for line in &lines[lines.len().saturating_sub(20)..] {
                let shown: String = printable(line).chars().take(500).collect();
                say!("  {mark} | {shown}");
            }
        }
    }
}
