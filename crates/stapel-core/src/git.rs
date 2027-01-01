//! The one start of git (STP-87). A `Git` holds the folder, the arguments and the variables of a
//! call; it gives the raw result, and each caller writes its own error text.

use crate::child;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};

/// The variables that point git at another repository, folder of files or index.
const GIT_VARIABLES: [&str; 3] = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"];

/// The variables that name the repository: the three of `GIT_VARIABLES` and the common git folder.
const REPOSITORY_VARIABLES: [&str; 4] = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR"];

/// Removes `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` and `GIT_COMMON_DIR` from the environment of the
/// process, so that every later git call works on the repository of its folder (STP-90).
///
/// # Safety
/// The caller must have no other thread that reads or writes the environment.
pub unsafe fn drop_repository_variables() {
    for name in REPOSITORY_VARIABLES {
        // SAFETY: the caller has one thread, as the contract of this function says.
        unsafe { std::env::remove_var(name) };
    }
}

/// A call of git that is not started yet.
#[derive(Debug, Clone, Default)]
pub struct Git {
    dir: Option<PathBuf>,
    args: Vec<OsString>,
    envs: Vec<(OsString, OsString)>,
    without_git_variables: bool,
    quiet: bool,
}

impl Git {
    /// A call that runs in `folder`.
    pub fn at(folder: &Path) -> Git {
        Git {
            dir: Some(folder.to_path_buf()),
            ..Git::default()
        }
    }

    /// A call that runs in the folder of `stapel`.
    pub fn here() -> Git {
        Git::default()
    }

    pub fn args<I, S>(mut self, args: I) -> Git
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.args
            .extend(args.into_iter().map(|a| a.as_ref().to_os_string()));
        self
    }

    /// Sets a variable for the call.
    pub fn env(mut self, key: impl AsRef<OsStr>, value: impl AsRef<OsStr>) -> Git {
        self.envs
            .push((key.as_ref().to_os_string(), value.as_ref().to_os_string()));
        self
    }

    /// Removes `GIT_DIR`, `GIT_WORK_TREE` and `GIT_INDEX_FILE` from the call.
    pub fn without_git_variables(mut self) -> Git {
        self.without_git_variables = true;
        self
    }

    /// Sends the standard error of the call to nothing.
    pub fn quiet(mut self) -> Git {
        self.quiet = true;
        self
    }

    /// The command of the call, for a caller that sets its own streams.
    pub fn command(&self) -> Command {
        let mut cmd = child::command("git");
        cmd.args(&self.args);
        if let Some(dir) = &self.dir {
            cmd.current_dir(dir);
        }
        if self.without_git_variables {
            for name in GIT_VARIABLES {
                cmd.env_remove(name);
            }
        }
        for (key, value) in &self.envs {
            cmd.env(key, value);
        }
        if self.quiet {
            cmd.stderr(Stdio::null());
        }
        cmd
    }

    /// Runs git and collects its output; no input.
    pub fn output(&self) -> io::Result<Output> {
        self.command().output()
    }

    /// Runs git with the streams of `stapel`.
    pub fn status(&self) -> io::Result<ExitStatus> {
        self.command().status()
    }

    /// Starts git with a pipe for its input and its output and no standard error, for
    /// `cat-file --batch`; the caller owns the child.
    pub fn batch(&self) -> io::Result<Child> {
        self.command()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
    }
}
