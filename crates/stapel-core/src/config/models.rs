//! `[models]` and `[roles]` of `stapel.toml`.

use super::Config;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelBinding {
    pub provider: String,
    pub model: String,
    /// When false, a missing key or subscription is reported and the role is skipped.
    #[serde(default = "required_by_default")]
    pub required: bool,
    /// The `permissionMode` of the role's agent file; absent means the default of the role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
}

fn required_by_default() -> bool {
    true
}

impl Config {
    pub(super) fn check_roles(&self) -> Result<(), String> {
        if let Some(roles) = &self.roles {
            for (key, value) in roles {
                for text in [key, value] {
                    if text.is_empty() || text.len() > 64 || text.chars().any(char::is_control) {
                        return Err(format!(
                            "roles: {key} must be 1 to 64 bytes without control characters"
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}
