//! `[tickets]`, `[[sections]]` and `[build]` of `stapel.toml`.

use super::Config;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Build {
    /// Sections whose fresh confirmations together permit code writes.
    #[serde(default = "default_requires")]
    pub requires: Vec<String>,
}

impl Default for Build {
    fn default() -> Self {
        Build {
            requires: default_requires(),
        }
    }
}

fn default_requires() -> Vec<String> {
    ["spec", "design", "proof"].map(String::from).to_vec()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tickets {
    /// Key pattern for new tickets; `{n}` is replaced by the next number.
    pub key: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub id: String,
    pub title: String,
    pub owner: String,
    /// Sections whose change makes a confirmation of this one stale.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
}

impl Config {
    pub(super) fn check_tickets(&self) -> Result<(), String> {
        if !self.tickets.key.contains("{n}") {
            return Err(format!(
                "tickets.key \"{}\" has no {{n}} for the ticket number",
                self.tickets.key
            ));
        }
        Ok(())
    }

    pub(super) fn check_sections(&self) -> Result<(), String> {
        let mut ids = std::collections::HashSet::new();
        let mut titles = std::collections::HashSet::new();
        for section in &self.sections {
            if !ids.insert(section.id.to_lowercase()) {
                return Err(format!("sections: duplicate id \"{}\"", section.id));
            }
            if section.title.trim().eq_ignore_ascii_case("description")
                && !section.id.eq_ignore_ascii_case("description")
            {
                return Err(
                    "sections: the title Description is reserved for the ticket description".into(),
                );
            }
            if !titles.insert(section.title.trim().to_lowercase()) {
                return Err(format!("sections: duplicate title \"{}\"", section.title));
            }
        }
        for section in &self.sections {
            for dep in &section.depends_on {
                if dep.eq_ignore_ascii_case(&section.id) {
                    return Err(format!("sections: {} depends_on itself", section.id));
                }
                if self.section(dep).is_none() {
                    return Err(format!(
                        "sections: {} depends_on unknown section \"{dep}\"",
                        section.id
                    ));
                }
            }
        }
        Ok(())
    }

    pub(super) fn check_build(&self) -> Result<(), String> {
        if self.build.requires.is_empty() {
            return Err("build.requires is empty: name the sections the build needs".into());
        }
        for id in &self.build.requires {
            match self.section(id) {
                None => return Err(format!("build.requires names unknown section \"{id}\"")),
                Some(s) if s.owner == "generated" => {
                    return Err(format!(
                        "build.requires names \"{id}\", which is generated and cannot be confirmed"
                    ));
                }
                Some(_) => {}
            }
        }
        Ok(())
    }
}

/// A ticket key prefix is 2 to 8 uppercase Latin letters.
pub fn validate_prefix(prefix: &str) -> Result<(), String> {
    let ok = (2..=8).contains(&prefix.len()) && prefix.bytes().all(|b| b.is_ascii_uppercase());
    if ok {
        Ok(())
    } else {
        Err(format!(
            "ticket key prefix \"{prefix}\" is not valid: use 2 to 8 uppercase Latin letters, e.g. STP"
        ))
    }
}
