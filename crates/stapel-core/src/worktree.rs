//! Where `stapel check` runs (STP-4 AC-4): the lock, the worktree, and the dirty-tree test.

use crate::steps::{git, git_text};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Files of a ticket that tools write; their changes do not make a tree dirty or a check stale.
pub const MACHINE_FILES: [&str; 7] = [
    "merge-request.md",
    "report.md",
    "state.json",
    "decisions.jsonl",
    "findings.jsonl",
    "runs.jsonl",
    "tokens.jsonl",
];

/// Removes the target folder of a check (STP-48): a folder with its content, a link or a file as such;
/// a missing path is done. A link is never followed.
pub fn clean_target(path: &Path) -> Result<(), String> {
    let fail = |e: std::io::Error| {
        format!(
            "check target folder not removed: {}: {e}",
            path.display()
        )
    };
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(fail(e)),
        Ok(m) if m.is_dir() => std::fs::remove_dir_all(path).map_err(fail),
        Ok(_) => std::fs::remove_file(path).map_err(fail),
    }
}

pub fn is_machine_file(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    matches!(parts.as_slice(), [".stapel", "process-ledger.jsonl"])
        || matches!(parts.as_slice(), [".stapel", "tickets", _, f] if MACHINE_FILES.contains(f))
}

/// `<git common dir>/stapel`, created when missing.
pub fn stapel_dir(root: &Path) -> Result<PathBuf, String> {
    let common = git_text(root, &["rev-parse", "--git-common-dir"])?;
    let common = root.join(common.trim());
    let dir = common.join("stapel");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

/// Paths with uncommitted changes, tracked or untracked and not ignored, other than machine
/// files; both sides of a rename.
pub fn dirty_paths(root: &Path) -> Result<Vec<String>, String> {
    let raw = git(
        root,
        &[
            "--no-optional-locks",
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
        ],
    )?;
    let fields: Vec<String> = raw
        .split(|b| *b == 0)
        .map(|f| String::from_utf8_lossy(f).into_owned())
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < fields.len() {
        let f = &fields[i];
        if f.len() < 4 {
            i += 1;
            continue;
        }
        let status = &f[..2];
        out.push(f[3..].to_string());
        if status.contains('R') || status.contains('C') {
            if let Some(old) = fields.get(i + 1) {
                out.push(old.clone());
            }
            i += 1;
        }
        i += 1;
    }
    out.retain(|p| !is_machine_file(p) && !block_only(root, "HEAD", p));
    Ok(out)
}

/// Whether `path` is the `ticket.md` of a ticket whose only difference from the commit `rev` lies
/// in the generated block (STP-38 AC-6). A file `rev` cannot show or the disk cannot read is not.
pub fn block_only(root: &Path, rev: &str, path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    if !matches!(parts.as_slice(), [".stapel", "tickets", _, "ticket.md"]) {
        return false;
    }
    let Ok(head) = git(root, &["show", &format!("{rev}:{path}")]) else {
        return false;
    };
    let Ok(now) = std::fs::read(root.join(path)) else {
        return false;
    };
    let (Ok(head), Ok(now)) = (String::from_utf8(head), String::from_utf8(now)) else {
        return false;
    };
    match (
        crate::review_block::without_block(&head),
        crate::review_block::without_block(&now),
    ) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// The OS lock on `check.lock`; the file holds the line of its holder, `<KEY>, pid <pid>, since <time>`
/// (an older file holds the pid alone).
pub struct Lock {
    file: File,
}

pub enum LockError {
    /// The lock is held; the text of the holder file, trimmed (empty while the holder writes it).
    Held(String),
    Io(String),
}

/// The pid in a holder text: the digits after `pid `, else the text as it is (a file with the pid alone).
pub fn holder_pid(text: &str) -> String {
    let text = text.trim();
    if let Some((_, rest)) = text.split_once("pid ") {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if !digits.is_empty() {
            return digits;
        }
    }
    text.to_string()
}

/// The text of a holder file as one line of at most 200 characters: control characters (line
/// breaks too) become spaces.
pub fn holder_line(text: &str) -> String {
    text.trim()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(200)
        .collect()
}

impl Lock {
    /// Takes the lock without waiting and writes `holder` into the file once the lock is held; returns
    /// the text a previous holder left in the file, if any. A held lock leaves the file as it is.
    pub fn take(dir: &Path, holder: &str) -> Result<(Lock, Option<String>), LockError> {
        let path = dir.join("check.lock");
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .map_err(|e| LockError::Io(format!("{}: {e}", path.display())))?;
        let read_pid = |file: &mut File| {
            let mut text = String::new();
            let _ = file.seek(SeekFrom::Start(0));
            let _ = file.read_to_string(&mut text);
            text.trim().to_string()
        };
        match file.try_lock() {
            Ok(()) => {}
            Err(std::fs::TryLockError::WouldBlock) => {
                return Err(LockError::Held(read_pid(&mut file)));
            }
            Err(std::fs::TryLockError::Error(e)) => {
                return Err(LockError::Io(format!("{}: {e}", path.display())));
            }
        }
        // Read only once the lock is held, so a holder that just left is not named.
        let previous = read_pid(&mut file);
        let own = std::process::id().to_string();
        let _ = file.set_len(0);
        let _ = file.seek(SeekFrom::Start(0));
        let _ = file.write_all(format!("{holder}\n").as_bytes());
        let previous = (!previous.is_empty() && holder_pid(&previous) != own).then_some(previous);
        Ok((Lock { file }, previous))
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = self.file.set_len(0);
        let _ = self.file.unlock();
    }
}

/// The folder under which the check's worktree is made (STP-6 AC-14): `TMPDIR` (unset: `/tmp`;
/// relative: against the current folder), links resolved. Refused when it is missing or lies
/// under the repository folder.
pub fn resolve_tmpdir(root: &Path) -> Result<PathBuf, String> {
    let raw = std::env::var_os("TMPDIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    let tmp = std::fs::canonicalize(&raw).map_err(|e| format!("TMPDIR {}: {e}", raw.display()))?;
    if !tmp.is_dir() {
        return Err(format!("TMPDIR {} is not a folder", tmp.display()));
    }
    let root = std::fs::canonicalize(root).map_err(|e| format!("{}: {e}", root.display()))?;
    if tmp.starts_with(&root) {
        return Err(format!(
            "TMPDIR {} is inside the repository {}; the check's worktree must be outside it",
            tmp.display(),
            root.display()
        ));
    }
    Ok(tmp)
}

/// The first build input in a folder above `path` (STP-6 AC-7): `.cargo/config`,
/// `.cargo/config.toml`, `rust-toolchain` or `rust-toolchain.toml`. Only `config` and `config.toml`
/// directly in `CARGO_HOME` (the caller's, else `$HOME/.cargo`, links resolved) are left out. A
/// `CARGO_HOME` that is a folder above `path` counts as found, and so does a file that cannot be
/// examined for any reason other than being absent.
pub fn build_input_outside(path: &Path) -> Option<PathBuf> {
    let cargo_home = std::env::var_os("CARGO_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")))
        .and_then(|p| std::fs::canonicalize(p).ok());
    let resolves_to_home = |p: &Path| {
        cargo_home
            .as_deref()
            .is_some_and(|h| std::fs::canonicalize(p).is_ok_and(|c| c == h))
    };
    let present = |c: &Path| match std::fs::symlink_metadata(c) {
        Ok(_) => true,
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    };
    for folder in path.ancestors().skip(1) {
        if resolves_to_home(folder) {
            return cargo_home;
        }
        let mut candidates = Vec::new();
        if !resolves_to_home(&folder.join(".cargo")) {
            candidates.push(folder.join(".cargo/config"));
            candidates.push(folder.join(".cargo/config.toml"));
        }
        candidates.push(folder.join("rust-toolchain"));
        candidates.push(folder.join("rust-toolchain.toml"));
        if let Some(found) = candidates.into_iter().find(|c| present(c)) {
            return Some(found);
        }
    }
    None
}

/// Removes the git registration of every `stapel-check-*` worktree whose folder is gone (a check
/// that crashed). Other worktrees are not touched.
fn prune_stale_checks(common: &Path) {
    let Ok(entries) = std::fs::read_dir(common.join("worktrees")) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(text) = std::fs::read_to_string(entry.path().join("gitdir")) else {
            continue;
        };
        let folder = Path::new(text.trim()).parent().map(Path::to_path_buf);
        let Some(folder) = folder else { continue };
        let ours = folder
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("stapel-check-"));
        let gone = matches!(
            std::fs::symlink_metadata(&folder),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound
        );
        if ours && gone {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// The detached worktree in a new, uniquely named folder under `TMPDIR`, removed when dropped.
pub struct Worktree {
    root: PathBuf,
    pub path: PathBuf,
}

impl Worktree {
    /// `tmp` is the resolved `TMPDIR`; `dir` is `.git/stapel/`, where the old fixed-name worktree
    /// of earlier versions is cleaned up. Only this call's own folder is ever removed.
    pub fn create(root: &Path, dir: &Path, commit: &str, tmp: &Path) -> Result<Worktree, String> {
        let old = Worktree {
            root: root.to_path_buf(),
            path: dir.join("check-worktree"),
        };
        old.remove();
        if let Some(common) = dir.parent() {
            prune_stale_checks(common);
        }
        let mut path = None;
        for n in 0..100u32 {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let candidate = tmp.join(format!("stapel-check-{}-{nanos}-{n}", std::process::id()));
            match std::fs::create_dir(&candidate) {
                Ok(()) => {
                    path = Some(candidate);
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => {
                    return Err(format!(
                        "TMPDIR {}: the worktree folder cannot be created: {e}",
                        tmp.display()
                    ));
                }
            }
        }
        let path = path
            .ok_or_else(|| format!("TMPDIR {}: no unused worktree folder name", tmp.display()))?;
        let wt = Worktree {
            root: root.to_path_buf(),
            path,
        };
        let p = wt.path.to_string_lossy().into_owned();
        // `--force` re-uses a registration of its own path whose folder is gone; no other
        // worktree is pruned.
        git(
            root,
            &["worktree", "add", "-q", "--force", "--detach", &p, commit],
        )?;
        Ok(wt)
    }

    pub fn checkout(&self, commit: &str) -> Result<(), String> {
        git(
            &self.path,
            &["checkout", "-q", "--detach", "--force", commit],
        )?;
        git(&self.path, &["clean", "-q", "-fdx"])?;
        Ok(())
    }

    /// Sets the tracked files to `commit`, discarding their changes; untracked files stay.
    pub fn reset_tracked(&self, commit: &str) -> Result<(), String> {
        git(
            &self.path,
            &["checkout", "-q", "--detach", "--force", commit],
        )?;
        Ok(())
    }

    fn remove(&self) {
        let p = self.path.to_string_lossy().into_owned();
        let _ = git(&self.root, &["worktree", "remove", "--force", &p]);
        if self.path.exists() {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}

impl Drop for Worktree {
    fn drop(&mut self) {
        self.remove();
    }
}
