//! `[cargo]` of `stapel.toml`.

use super::Config;
use serde::{Deserialize, Serialize};

/// The slots of the cargo lock when `[cargo] slots` is absent.
pub const DEFAULT_CARGO_SLOTS: u32 = 3;

/// `[cargo]`: the cargo lock settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CargoSettings {
    /// Kept as read, so a float or a string is refused by `Config::validate` with one message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slots: Option<toml::Value>,
}

impl Config {
    /// N: the number of cargo lock slots, 3 when `[cargo] slots` is absent.
    pub fn cargo_slots(&self) -> u32 {
        self.cargo
            .as_ref()
            .and_then(|c| c.slots.as_ref())
            .and_then(|v| v.as_integer())
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(DEFAULT_CARGO_SLOTS)
    }

    pub(super) fn check_cargo_slots(&self) -> Result<(), String> {
        if let Some(slots) = self.cargo.as_ref().and_then(|c| c.slots.as_ref()) {
            if !slots.as_integer().is_some_and(|n| (1..=16).contains(&n)) {
                return Err("cargo.slots must be a whole number from 1 to 16".into());
            }
        }
        Ok(())
    }
}
