//! The process definition stored in `.stapel/stapel.toml`.

mod cargo;
mod check;
mod guard;
mod guards;
mod models;
mod process;
mod pyramid;
mod spec;
mod tickets;
mod tools;

pub use cargo::{CargoSettings, DEFAULT_CARGO_SLOTS};
pub use check::{glob_matches, validate_cargo, validate_path_cargo, Check, TIMEOUT_RANGE};
pub use guard::Guard;
pub use guards::{GuardEntry, Guards};
pub use models::ModelBinding;
pub use process::{
    History, Process, Repository, ReviewSettings, Worktree, DEFAULT_RADIUS_LINES,
};
pub use pyramid::Pyramid;
pub use spec::{SpecSettings, DEFAULT_SPEC_DIR};
pub use tickets::{validate_prefix, Build, Section, Tickets};
pub use tools::{CiSettings, EditorSettings};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const TEMPLATE: &str = include_str!("stapel.toml");
const PREFIX_PLACEHOLDER: &str = "@PREFIX@";

/// The starter `stapel.toml` with ticket keys of the form `<prefix>-<n>`.
pub fn default_toml(prefix: &str) -> String {
    TEMPLATE.replace(PREFIX_PLACEHOLDER, prefix)
}

/// The starter `stapel.toml` for `init`: with `[check]` in a cargo repository, with a commented
/// example otherwise (STP-4 AC-7).
pub fn starter_toml(prefix: &str, cargo: bool) -> String {
    let mut text = default_toml(prefix);
    text.push_str(check::CHECK_COMMENT);
    if cargo {
        text.push_str(check::CHECK_CARGO);
        text.push_str(check::PROJECT_COMMENT);
    } else {
        text.push_str(check::CHECK_EXAMPLE);
        text.push_str(check::PROJECT_COMMENT);
    }
    text.push_str(process::PROCESS_COMMENT);
    text.push_str(guards::GUARDS_COMMENT);
    text.push_str(tools::EDITOR_COMMENT);
    text.push_str(tools::PRECISE_COMMENT);
    text.push_str(tools::CI_COMMENT);
    text.push_str(spec::SPEC_TABLE);
    text
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub tickets: Tickets,
    pub sections: Vec<Section>,
    pub models: BTreeMap<String, ModelBinding>,
    pub guard: Guard,
    #[serde(default)]
    pub build: Build,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<Check>,
    /// `[roles]`: agent type to token role (STP-26); absent means the default rows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<BTreeMap<String, String>>,
    /// `[repository]` (STP-31 AC-4); absent means the shared mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<Repository>,
    /// `[process]` (STP-36 AC-7); absent means the level `all`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process: Option<Process>,
    /// `[worktree]` (STP-36 AC-10); absent means no setup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktree: Option<Worktree>,
    /// `[review]` (STP-55 AC-5): the lines of the blast radius in `pack.md`; absent means 40.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<ReviewSettings>,
    /// `[guards]` (STP-41 AC-1): machine checks in a folder the agent cannot write unseen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guards: Option<Guards>,
    /// `[cargo]` (STP-42 AC-1): the number of cargo lock slots; absent means 3.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cargo: Option<CargoSettings>,
    /// `[pyramid]` (STP-54 AC-13): rules of the project for `stapel pyramid`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pyramid: Option<Pyramid>,
    /// `[editor]` (STP-66 AC-1): the command that `stapel page` runs; absent means none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor: Option<EditorSettings>,
    /// `[precise]` (STP-68 AC-3): language to the SCIP indexer command, kept raw; `validate` checks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub precise: Option<BTreeMap<String, toml::Value>>,
    /// `[spec]` (STP-69 AC-2): the spec tree; absent means the tree is off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec: Option<SpecSettings>,
    /// `[ci]` (STP-74 AC-1): the Install command; absent means the pinned `cargo install`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ci: Option<CiSettings>,
}

impl Config {
    /// Like `parse`, and `[check] cargo` is tested against the repository folder `root`
    /// (STP-6 AC-10): an absolute path to an executable regular file that, with links resolved,
    /// lies outside `root`.
    pub fn parse_at(text: &str, root: &std::path::Path) -> Result<Config, String> {
        let config = Config::parse(text)?;
        if let Some(cargo) = config.check.as_ref().and_then(|c| c.cargo.as_deref()) {
            validate_cargo(cargo, root)?;
        }
        Ok(config)
    }

    pub fn parse(text: &str) -> Result<Config, String> {
        let mut config: Config = toml::from_str(text).map_err(|e| e.to_string())?;
        for entry in &config.guard.always_writable {
            guard::validate_writable(entry)?;
        }
        config.validate()?;
        if let Some(check) = config.check.as_mut() {
            if let Ok(runner) = crate::runners::for_check(check) {
                runner.fill_defaults(check);
            }
        }
        Ok(config)
    }

    /// Checks that sections, dependencies, the key pattern and `build.requires` fit together.
    fn validate(&self) -> Result<(), String> {
        self.check_editor()?;
        self.check_precise()?;
        self.check_ci()?;
        self.check_cargo_slots()?;
        self.check_spec()?;
        self.check_review()?;
        self.check_process()?;
        self.check_guards()?;
        self.check_worktree()?;
        self.check_tickets()?;
        self.check_sections()?;
        self.check_build()?;
        self.check_roles()?;
        self.check_check()
    }

    /// The section with this id, compared without case.
    pub fn section(&self, id: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.id.eq_ignore_ascii_case(id))
    }

    pub fn to_toml(&self) -> String {
        toml::to_string(self).expect("config types always serialize")
    }
}
