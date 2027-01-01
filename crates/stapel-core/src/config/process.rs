//! `[process]`, `[worktree]`, `[repository]` and `[review]` of `stapel.toml`.

use super::Config;
use serde::{Deserialize, Serialize};

pub(super) const PROCESS_COMMENT: &str = "\n[process]\ndialogs = \"spec\"   # \"spec\": one stapel ok, after the spec review; \"close\": a light ticket asks for one stapel ok before the close; \"all\": the default when the key is absent\n\n# [worktree]\n# setup = \"...\"   # a shell command that `stapel new` runs in the new worktree\n";

/// The lines of the blast radius block when `[review] radius_lines` is absent.
pub const DEFAULT_RADIUS_LINES: usize = 40;

/// `[review]`: the review pack settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewSettings {
    /// Kept as read, so a float or a string is refused by `Config::validate` with one message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_lines: Option<toml::Value>,
}

impl Config {
    /// The lines of the blast radius block, 40 when `[review] radius_lines` is absent.
    pub fn radius_lines(&self) -> usize {
        self.review
            .as_ref()
            .and_then(|r| r.radius_lines.as_ref())
            .and_then(|v| v.as_integer())
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(DEFAULT_RADIUS_LINES)
    }

    pub(super) fn check_review(&self) -> Result<(), String> {
        if let Some(lines) = self.review.as_ref().and_then(|r| r.radius_lines.as_ref()) {
            if !lines.as_integer().is_some_and(|n| (0..=10000).contains(&n)) {
                return Err("review.radius_lines must be a whole number from 0 to 10000".into());
            }
        }
        Ok(())
    }

    pub(super) fn check_process(&self) -> Result<(), String> {
        if let Some(process) = &self.process {
            if !matches!(process.dialogs.as_str(), "all" | "close" | "spec") {
                return Err(format!(
                    "process.dialogs must be all, close or spec: {}",
                    process.dialogs
                ));
            }
        }
        Ok(())
    }

    pub(super) fn check_worktree(&self) -> Result<(), String> {
        if let Some(setup) = self.worktree.as_ref().and_then(|w| w.setup.as_ref()) {
            if setup.trim().is_empty() {
                return Err("worktree.setup is empty: name a shell command".into());
            }
        }
        Ok(())
    }
}

/// `[worktree]`: what `stapel new` does in a new worktree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Worktree {
    /// A shell command run in the new worktree; absent means none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup: Option<String>,
}

/// `[process]`: how often the process turns to the person.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Process {
    /// The dialog level: `all` (the default), `close` or `spec`.
    #[serde(default = "default_dialogs")]
    pub dialogs: String,
}

fn default_dialogs() -> String {
    "all".to_string()
}

/// `[repository]`: where the process files live in git history.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repository {
    pub history: History,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum History {
    Local,
    Shared,
}
