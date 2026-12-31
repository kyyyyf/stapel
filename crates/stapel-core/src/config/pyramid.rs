//! `[pyramid]` of `stapel.toml`.

use serde::{Deserialize, Serialize};

/// `[pyramid]`: the rule tables of the project, kept as raw TOML; the rule code of `stapel pyramid`
/// checks them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pyramid {
    /// The `[[pyramid.level]]` tables.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<toml::Value>,
    /// The `[[pyramid.technique]]` tables.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technique: Option<toml::Value>,
    /// The folders of the components, kept raw like the rule tables.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub components: Option<toml::Value>,
    /// `[pyramid.target]` (STP-57): level to `[low, high]`, kept raw; `stapel pyramid` checks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<toml::Value>,
    /// `[pyramid] tolerance` (STP-57): whole points, kept raw; `stapel pyramid` checks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<toml::Value>,
    /// `[pyramid] review_every` (STP-64): kept raw; the suite and next code read it only with a target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review_every: Option<toml::Value>,
}
