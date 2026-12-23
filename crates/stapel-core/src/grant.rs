//! One-time grants that carry a person's "yes" from the Claude Code permission dialog to `ok` and
//! `close` (STP-2 AC-16).
//!
//! The guard issues a grant when it asks; the replaced command carries the token. The grant file's
//! name is a hash of the token and of everything the person was asked about, so a file cannot be
//! reused for other content and rewriting its content changes nothing. Files live in the git
//! directory, which git never tracks and the write tools may not touch.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Seconds a grant stays valid after the dialog appears.
pub const LIFETIME: u64 = 24 * 60 * 60;

/// What the person is asked to approve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    pub key: String,
    /// `ok`, `ok-key`, `close`, `findings import`, `ledger add` or `tokens import-records`.
    pub action: String,
    /// The section id for `ok`, the waiting section ids joined by `,` for `ok-key`, the reason
    /// for `close`.
    pub detail: String,
    /// The section hash for `ok`, the waiting hashes joined by `,` for `ok-key`, empty for `close`.
    pub hash: String,
    /// `id=hash` of each dependency for `ok`, `section:dep=hash` for `ok-key`.
    pub dependencies: Vec<String>,
}

pub fn grants_dir(root: &Path) -> Result<PathBuf, String> {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--git-path", "stapel/grants"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("could not run git: {e}"))?;
    if !out.status.success() {
        return Err("git did not report the repository's git directory".into());
    }
    let path = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim_end());
    Ok(if path.is_absolute() {
        path
    } else {
        root.join(path)
    })
}

fn file_name(token: &str, facts: &Facts) -> String {
    let mut h = Sha256::new();
    for part in [
        token,
        &facts.key,
        &facts.action,
        &facts.detail,
        &facts.hash,
        &facts.dependencies.join(","),
        env!("CARGO_PKG_VERSION"),
    ] {
        h.update(part.as_bytes());
        h.update([0u8]);
    }
    let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    format!("{hex}.json")
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// The most a grant file holds: the times, and a payload of at most `MAX_PAYLOAD` bytes (STP-76), which
/// JSON may write in up to six bytes for one.
const MAX_FILE: u64 = 4096 + 6 * MAX_PAYLOAD as u64;

/// The most a payload of a grant holds: 16 KiB.
pub const MAX_PAYLOAD: usize = 16 * 1024;

fn read_grant(path: &Path) -> Option<serde_json::Value> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.file_type().is_file() || meta.len() > MAX_FILE {
        return None;
    }
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

fn expires_at(path: &Path) -> Option<u64> {
    read_grant(path)?["expires_at"].as_u64()
}

fn sha_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Removes grants that expired or cannot be read.
fn sweep(dir: &Path) {
    let now = now();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if expires_at(&path).is_none_or(|t| t <= now) {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Writes a grant for `facts` and returns its token.
pub fn issue(root: &Path, facts: &Facts) -> Result<String, String> {
    issue_with(root, facts, None)
}

/// As `issue`, with a payload of at most `MAX_PAYLOAD` bytes that the grant carries to the command
/// (STP-76: the answer). The file holds the payload and its hash, so a changed payload does not match.
pub fn issue_with(root: &Path, facts: &Facts, payload: Option<&str>) -> Result<String, String> {
    if payload.is_some_and(|p| p.len() > MAX_PAYLOAD) {
        return Err("the payload of a grant is at most 16 KiB".into());
    }
    let dir = grants_dir(root)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    sweep(&dir);
    let mut bytes = [0u8; 16];
    getrandom::getrandom(&mut bytes).map_err(|e| format!("no randomness for a grant: {e}"))?;
    let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let mut content = serde_json::json!({ "expires_at": now() + LIFETIME });
    if let Some(p) = payload {
        content["payload"] = serde_json::json!(p);
        content["payload_sha256"] = serde_json::json!(sha_hex(p));
    }
    let content = content.to_string();
    let path = dir.join(file_name(&token, facts));
    std::fs::write(&path, content).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(token)
}

/// Whether a grant file for `token` and `facts` exists; nothing is removed (STP-75 AC-16: the close finds
/// out the action of a grant from the grant itself).
pub fn present(root: &Path, token: &str, facts: &Facts) -> bool {
    grants_dir(root).is_ok_and(|dir| std::fs::symlink_metadata(dir.join(file_name(token, facts))).is_ok())
}

/// Checks and removes the grant for `token` and `facts`; it is removed whatever the outcome.
pub fn consume(root: &Path, token: &str, facts: &Facts) -> Result<(), String> {
    consume_with(
        root,
        token,
        facts,
        "the grant does not match: the section, a dependency or the stapel build changed \
         since the dialog, or the grant was used already; ask the agent to run the command \
         again",
    )
}

/// As `consume`, with the text of the refusal when no grant matches `facts`.
pub fn consume_with(root: &Path, token: &str, facts: &Facts, mismatch: &str) -> Result<(), String> {
    consume_payload(root, token, facts, mismatch).map(|_| ())
}

/// As `consume_with`, and gives the payload of the grant. A payload whose hash is not the one in
/// the file is a mismatch; the grant is removed whatever the outcome.
pub fn consume_payload(
    root: &Path,
    token: &str,
    facts: &Facts,
    mismatch: &str,
) -> Result<Option<String>, String> {
    let path = grants_dir(root)?.join(file_name(token, facts));
    if std::fs::symlink_metadata(&path).is_err() {
        return Err(mismatch.into());
    }
    let content = read_grant(&path);
    let _ = std::fs::remove_file(&path);
    sweep(path.parent().expect("grants dir"));
    let expires = content.as_ref().and_then(|v| v["expires_at"].as_u64());
    let payload = content
        .as_ref()
        .and_then(|v| v["payload"].as_str())
        .map(str::to_string);
    if let Some(p) = &payload {
        let stored = content.as_ref().and_then(|v| v["payload_sha256"].as_str());
        if stored != Some(sha_hex(p).as_str()) {
            return Err(mismatch.into());
        }
    }
    match expires {
        Some(t) if t > now() => Ok(payload),
        _ => Err("the grant expired; ask the agent to run the command again".into()),
    }
}
