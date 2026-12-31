//! `[ci]`, `[editor]` and `[precise]` of `stapel.toml`.

use super::Config;
use serde::{Deserialize, Serialize};

pub(super) const CI_COMMENT: &str = "\n# [ci]\n# install = \"sh ci/install-stapel.sh\"   # the command of the step Install stapel in the CI workflows of `stapel init`, on one line; without it they install a pinned commit\n# check_install = \"sh ci/install-stapel-main.sh\"   # the same for the check workflow only, on one line; without it the check workflow uses install\n";

pub(super) const PRECISE_COMMENT: &str = "\n# [precise]\n# rust = \"rust-analyzer scip . --output {output}\"   # `stapel index --precise` runs each indexer in the top folder, with no shell; {output} is the SCIP file\n# typescript = \"scip-typescript index --output {output}\"\n";

pub(super) const EDITOR_COMMENT: &str = "\n# [editor]\n# open = \"zed {path}\"   # `stapel page` runs this after it writes the page, with no shell: words split at white space, {path} is the page\n";

/// `[ci]` (STP-74 AC-1): the command that installs `stapel` in CI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CiSettings {
    /// Kept as read, so a number or a string with a line end is refused by `Config::validate`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install: Option<toml::Value>,
    /// STP-78 AC-4: the Install command of the check workflow only; kept as read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check_install: Option<toml::Value>,
}

/// `[ci] install` and `[ci] check_install` are a non-empty command on one line.
fn valid_ci_command(value: &toml::Value) -> bool {
    value.as_str().is_some_and(|s| {
        !s.trim().is_empty() && !s.chars().any(|c| c.is_control() || c == '\u{2028}' || c == '\u{2029}')
    })
}

/// `[editor]`: the command that opens `page.md`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditorSettings {
    /// Kept as read, so a missing or non-string value is refused by `Config::validate` with one message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<toml::Value>,
}

impl Config {
    pub(super) fn check_editor(&self) -> Result<(), String> {
        if let Some(editor) = &self.editor {
            let ok = editor
                .open
                .as_ref()
                .and_then(|v| v.as_str())
                .is_some_and(|s| s.split_whitespace().skip(1).any(|w| w.contains("{path}")));
            if !ok {
                return Err("editor.open must be a command with {path} in an argument".into());
            }
        }
        Ok(())
    }

    pub(super) fn check_precise(&self) -> Result<(), String> {
        if let Some(precise) = &self.precise {
            for (language, value) in precise {
                if language != "rust" && language != "typescript" {
                    return Err(format!(
                        "precise.{language} is not a language: use rust or typescript"
                    ));
                }
                let Some(command) = value.as_str() else {
                    return Err(format!("precise.{language} must be a string"));
                };
                let words: Vec<&str> = command.split_whitespace().collect();
                if words.is_empty() || !words.iter().skip(1).any(|w| w.contains("{output}")) {
                    return Err(format!(
                        "precise.{language} must be a command with {{output}} in an argument"
                    ));
                }
            }
        }
        Ok(())
    }

    pub(super) fn check_ci(&self) -> Result<(), String> {
        if let Some(ci) = &self.ci {
            if !ci.install.as_ref().is_some_and(valid_ci_command) {
                return Err("ci.install must be a non-empty command on one line".into());
            }
            if ci.check_install.as_ref().is_some_and(|v| !valid_ci_command(v)) {
                return Err("ci.check_install must be a non-empty command on one line".into());
            }
        }
        Ok(())
    }
}
