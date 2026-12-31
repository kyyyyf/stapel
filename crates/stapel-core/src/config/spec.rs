//! `[spec]` of `stapel.toml`.

use super::Config;
use serde::{Deserialize, Serialize};

pub(super) const SPEC_TABLE: &str = "\n[spec]\ndir = \"docs/spec\"\n";

/// The folder of the spec tree when `[spec] dir` is absent.
pub const DEFAULT_SPEC_DIR: &str = "docs/spec";

/// `[spec]`: the spec tree settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecSettings {
    /// Kept as read, so a non-string value is refused by `Config::validate` with one message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dir: Option<toml::Value>,
}

impl Config {
    /// The folder of the spec tree by the `[spec]` of a `stapel.toml` text alone: no other table is
    /// read or validated. `None` without `[spec]`; a malformed `[spec]` or text that is not TOML is an
    /// error.
    pub fn spec_dir_of(text: &str) -> Result<Option<String>, String> {
        let table: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        let Some(spec) = table.get("spec") else {
            return Ok(None);
        };
        let settings: SpecSettings = spec.clone().try_into().map_err(|e| e.to_string())?;
        if let Some(dir) = &settings.dir {
            if !dir.as_str().is_some_and(valid_spec_dir) {
                return Err("spec.dir must be a relative folder inside the repository".into());
            }
        }
        Ok(Some(
            settings
                .dir
                .as_ref()
                .and_then(|v| v.as_str())
                .unwrap_or(DEFAULT_SPEC_DIR)
                .to_string(),
        ))
    }

    /// The folder of the spec tree: `None` without `[spec]`, else `dir` or `docs/spec`.
    pub fn spec_dir(&self) -> Option<String> {
        let spec = self.spec.as_ref()?;
        Some(
            spec.dir
                .as_ref()
                .and_then(|v| v.as_str())
                .unwrap_or(DEFAULT_SPEC_DIR)
                .to_string(),
        )
    }

    pub(super) fn check_spec(&self) -> Result<(), String> {
        if let Some(dir) = self.spec.as_ref().and_then(|s| s.dir.as_ref()) {
            if !dir.as_str().is_some_and(valid_spec_dir) {
                return Err("spec.dir must be a relative folder inside the repository".into());
            }
        }
        Ok(())
    }
}

/// `[spec] dir` is one or more names joined by `/`, none of them empty, `.`, `..` or with a backslash,
/// and the first is not `.git` or `.stapel`.
fn valid_spec_dir(dir: &str) -> bool {
    !dir.contains('\\')
        && dir
            .split('/')
            .all(|n| !n.is_empty() && n != "." && n != "..")
        && !matches!(dir.split('/').next(), Some(".git" | ".stapel"))
}
