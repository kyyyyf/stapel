//! `stapel page [KEY]`: writes `.stapel/tickets/<KEY>/page.md`, the page of the waiting sections
//! (STP-32 AC-1).

use crate::repo;
use stapel_core::confirm::prepare_waiting;
use stapel_core::page::{page_hash, page_text};
use stapel_core::tickets::resolve;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::Command;

/// True when git ignores `rel` in the repository at `root`.
fn ignored(root: &Path, rel: &str) -> Result<bool, String> {
    let status = Command::new("git")
        .args(["check-ignore", "-q", "--no-index", "--", rel])
        .current_dir(root)
        .status()
        .map_err(|e| format!("could not run git: {e}"))?;
    match status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err("git could not tell whether the page is ignored".into()),
    }
}

/// Write the page of the waiting sections of a ticket to `.stapel/tickets/<KEY>/page.md`.
#[derive(clap::Args)]
pub struct Args {
    /// The ticket key; without it, the only open ticket.
    key: Option<String>,
}

/// Runs `stapel page`; a plain error text exits 1 through `fail::finish`.
pub fn command(args: Args) -> std::process::ExitCode {
    let Args { key } = args;
    if let Some(refusal) = crate::fail::branch_refusal(key.as_deref(), false) {
        return refusal;
    }
    crate::fail::finish(run(key.as_deref()).map_err(crate::fail::Fail::from))
}

pub fn run(key: Option<&str>) -> Result<(), String> {
    let (root, config) = repo::open()?;
    let ticket = resolve(&root, key)?;
    let waiting = prepare_waiting(&root, &config, &ticket.key)?;
    let Some(first) = waiting.first() else {
        say!("nothing to confirm: {}", ticket.key);
        return Ok(());
    };
    let rel = format!(".stapel/tickets/{}/page.md", first.key);
    if !ignored(&root, &rel)? {
        return Err(format!(
            "{rel} is not ignored by git; add /.stapel/tickets/*/page.md to the ignore lines \
             or run stapel init"
        ));
    }
    let text = page_text(&config, &waiting);
    stapel_core::safe_write::write(&root, &root.join(&rel), &text)?;
    let hash = page_hash(text.as_bytes());
    let short = &hash[..hash.len().min("sha256:".len() + 12)];
    say!("page: {rel} ({short})");
    if let Some(open) = config
        .editor
        .as_ref()
        .and_then(|e| e.open.as_ref())
        .and_then(|v| v.as_str())
    {
        let full = root.join(&rel);
        let full = full.canonicalize().unwrap_or(full);
        // The page is written either way; a failure of the editor is a warning.
        let name = program_name(open);
        if crate::pyramid::waits_for_trust(&root, &["editor.open"]) {
            warn!("warning: editor: not started: {}", crate::pyramid::NOT_TRUSTED);
            return Ok(());
        }
        match spawn_editor(open, &full) {
            Err(e) => warn!("warning: editor: {name}: cannot start: {e}"),
            Ok(mut child) => match wait_window(&mut child) {
                Some(status) if status.success() => say!("editor: started {name}"),
                Some(status) => match (status.code(), status.signal()) {
                    (Some(code), _) => {
                        warn!("warning: editor: {name}: exited with code {code}")
                    }
                    (None, Some(sig)) => warn!("warning: editor: {name}: ended by signal {sig}"),
                    _ => warn!("warning: editor: {name}: ended abnormally"),
                },
                None => say!("editor: started {name}"),
            },
        }
    }
    Ok(())
}

/// The program word of `open` with each control character as one space.
fn program_name(open: &str) -> String {
    open.split_whitespace()
        .next()
        .unwrap_or_default()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// Waits up to one second for the editor to end; `None` when it still runs.
fn wait_window(child: &mut std::process::Child) -> Option<std::process::ExitStatus> {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(1);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) => {}
            Err(_) => return None,
        }
        if std::time::Instant::now() >= end {
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// Starts the editor command `open` (`[editor] open`) with `{path}` replaced by `page`, without a
/// shell, in a process group of its own, and does not wait for it.
fn spawn_editor(open: &str, page: &Path) -> std::io::Result<std::process::Child> {
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;
    let page = page.to_string_lossy();
    let mut words = open.split_whitespace();
    let program = words.next().unwrap_or_default();
    Command::new(program)
        .args(words.map(|w| w.replace("{path}", &page)))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
}
