//! The Commands of `.stapel/stapel.toml` and their trust (STP-80 AC-18 to AC-21).
//!
//! A foreign repository can name programs in its `stapel.toml` that `stapel` runs. The person trusts the
//! Commands of one clone once: the file `stapel/trusted` in the common git folder then has a line with the
//! SHA-256 of their list. A changed command has another hash and asks again.

use crate::config::Config;
use crate::grant::Facts;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// The most characters that the lines of the Commands may have in the permission dialog.
pub const DIALOG_MAX_CHARS: usize = 4000;

/// The text of the denial of a list that is too long for the dialog.
pub const TOO_LONG: &str =
    "the commands are too long for the dialog; run stapel trust in your own terminal";

/// The Commands: pairs of key and value of `worktree.setup`, `check.cargo`, `check.command`, each
/// `check.project`, each `guards.check` as `guards.check.<name>`, `editor.open`, `precise.rust` and
/// `precise.typescript`, in this order, those that the configuration has.
pub fn commands(config: &Config) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut add = |key: String, value: &str| out.push((key, value.to_string()));
    if let Some(setup) = config.worktree.as_ref().and_then(|w| w.setup.as_deref()) {
        add("worktree.setup".into(), setup);
    }
    if let Some(check) = &config.check {
        if let Some(cargo) = &check.cargo {
            add("check.cargo".into(), cargo);
        }
        if let Some(command) = &check.command {
            add("check.command".into(), command);
        }
        for project in check.project.iter().flatten() {
            add("check.project".into(), project);
        }
    }
    if let Some(guards) = &config.guards {
        for entry in &guards.check {
            add(format!("guards.check.{}", entry.name), &entry.command);
        }
    }
    if let Some(open) = config
        .editor
        .as_ref()
        .and_then(|e| e.open.as_ref())
        .and_then(|v| v.as_str())
    {
        add("editor.open".into(), open);
    }
    for language in ["rust", "typescript"] {
        if let Some(command) = config
            .precise
            .as_ref()
            .and_then(|p| p.get(language))
            .and_then(|v| v.as_str())
        {
            add(format!("precise.{language}"), command);
        }
    }
    out
}

/// Whether `c` is of the Unicode class Cc, Cf, Zl or Zp.
fn hidden(c: char) -> bool {
    const FORMAT: [(u32, u32); 20] = [
        (0x00AD, 0x00AD),
        (0x0600, 0x0605),
        (0x061C, 0x061C),
        (0x06DD, 0x06DD),
        (0x070F, 0x070F),
        (0x0890, 0x0891),
        (0x08E2, 0x08E2),
        (0x180E, 0x180E),
        (0x200B, 0x200F),
        (0x202A, 0x202E),
        (0x2060, 0x2064),
        (0x2066, 0x206F),
        (0xFEFF, 0xFEFF),
        (0xFFF9, 0xFFFB),
        (0x110BD, 0x110BD),
        (0x110CD, 0x110CD),
        (0x13430, 0x1343F),
        (0x1BCA0, 0x1BCA3),
        (0x1D173, 0x1D17A),
        (0xE0001, 0xE007F),
    ];
    let n = c as u32;
    c.is_control() || n == 0x2028 || n == 0x2029 || FORMAT.iter().any(|(a, b)| (*a..=*b).contains(&n))
}

/// The Commands as Shown: the lines `<key>: <value>`, each character of the classes Cc, Cf, Zl and Zp
/// as an escape `\u{…}`.
pub fn shown(commands: &[(String, String)]) -> Vec<String> {
    commands
        .iter()
        .map(|(key, value)| {
            let mut line = String::new();
            for c in format!("{key}: {value}").chars() {
                if hidden(c) {
                    line.extend(c.escape_unicode());
                } else {
                    line.push(c);
                }
            }
            line
        })
        .collect()
}

/// The SHA-256 of the Commands, written as a JSON list of pairs of key and value.
pub fn hash(commands: &[(String, String)]) -> String {
    let list: Vec<[&str; 2]> = commands.iter().map(|(k, v)| [k.as_str(), v.as_str()]).collect();
    let text = serde_json::to_string(&list).unwrap_or_default();
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The facts of the grant of `stapel trust`: the number of the Commands and their hash.
pub fn facts(commands: &[(String, String)]) -> Facts {
    Facts {
        key: String::new(),
        action: "trust".into(),
        detail: commands.len().to_string(),
        hash: hash(commands),
        dependencies: Vec::new(),
    }
}

/// The file `stapel/trusted` in the common git folder of the repository at `root`.
pub fn trust_file(root: &Path) -> Result<PathBuf, String> {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("could not run git: {e}"))?;
    if !out.status.success() {
        return Err("git did not report the common git folder".into());
    }
    let common = String::from_utf8_lossy(&out.stdout);
    Ok(PathBuf::from(common.trim_end()).join("stapel/trusted"))
}

/// Whether the Commands are Trusted: none, or a line of the trust file has their hash.
pub fn is_trusted(root: &Path, commands: &[(String, String)]) -> bool {
    if commands.is_empty() {
        return true;
    }
    let Ok(file) = trust_file(root) else {
        return false;
    };
    let want = hash(commands);
    std::fs::read_to_string(file).is_ok_and(|text| text.lines().any(|l| l == want))
}

/// Makes the Commands Trusted: appends their hash to the trust file unless it has it.
pub fn trust(root: &Path, commands: &[(String, String)]) -> Result<(), String> {
    use std::io::Write;
    if is_trusted(root, commands) {
        return Ok(());
    }
    let file = trust_file(root)?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .map_err(|e| format!("{}: {e}", file.display()))?;
    writeln!(f, "{}", hash(commands)).map_err(|e| format!("{}: {e}", file.display()))
}
