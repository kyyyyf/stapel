//! The one start of a program and the one way to stop what it started (STP-87).
//!
//! A program started here stays in the process group of `stapel` unless the caller asks for a
//! group of its own with `own_group`. Git starts through `crate::git`, which starts through
//! `command`; the runner starts its program and the tools `kill` and `ps` the same way.

use std::ffi::OsStr;
use std::process::Command;
#[cfg(unix)]
use std::process::Stdio;

/// A command for `program`, in the group of `stapel`, with no argument, folder or variable set.
pub fn command(program: impl AsRef<OsStr>) -> Command {
    Command::new(program)
}

/// Puts the program that `cmd` starts in a process group of its own.
#[cfg(unix)]
pub fn own_group(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    cmd.process_group(0);
}

#[cfg(not(unix))]
pub fn own_group(_cmd: &mut Command) {}

/// Sends the kill signal to the process group `pid`.
#[cfg(unix)]
pub fn kill_group(pid: u32) {
    let _ = command("kill")
        .args(["-KILL", "--", &format!("-{pid}")])
        .stderr(Stdio::null())
        .status();
}

#[cfg(not(unix))]
pub fn kill_group(_pid: u32) {}

/// Kills `pid` and every process it started, nested process groups included, except stapel's own
/// group (STP-35 AC-3). The table of processes is read again until no new descendant shows up,
/// since a process may fork while it is killed.
#[cfg(unix)]
pub fn kill_tree(pid: u32) {
    let own = std::process::id();
    let mut seen: Vec<(u32, u32)> = Vec::new();
    for _ in 0..5 {
        let Ok(out) = command("ps")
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
            let _ = command("kill")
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
pub fn kill_tree(_pid: u32) {}
