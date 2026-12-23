//! The Rules file `.stapel/config/process-rules.toml`: the process rules, each with a fixed id and one
//! sentence (STP-76).

use serde::Deserialize;
use std::path::Path;

/// The path of the Rules file below the project root.
pub const RULES_FILE: &str = ".stapel/config/process-rules.toml";

/// One rule of the Rules file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub retired: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    rule: Vec<Rule>,
}

/// Reads and checks the text of a Rules file; the error is the reason, with no file name.
pub fn parse(text: &str) -> Result<Vec<Rule>, String> {
    let file: File = toml::from_str(text).map_err(|e| e.message().to_string())?;
    let mut seen: Vec<&str> = Vec::new();
    for rule in &file.rule {
        let id = rule.id.as_str();
        let first_letter = id.chars().next().is_some_and(|c| c.is_ascii_lowercase());
        let well_formed = (2..=40).contains(&id.len())
            && first_letter
            && id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !well_formed {
            return Err(format!("rule id {id:?} is not 2 to 40 characters a-z, 0-9 and -, a letter first"));
        }
        if id == "none" {
            return Err("rule id \"none\" is reserved".into());
        }
        if seen.contains(&id) {
            return Err(format!("rule id {id} stands twice"));
        }
        seen.push(id);
        if rule.text.trim().is_empty() || rule.text.contains(['\n', '\r']) {
            return Err(format!("rule {id}: text must be one line and not empty"));
        }
    }
    Ok(file.rule)
}

/// The Rules file of the project at `root`: `Ok(None)` when it is missing.
pub fn load(root: &Path) -> Result<Option<Vec<Rule>>, String> {
    let path = root.join(RULES_FILE);
    // Only a path that does not exist is a missing file; a folder or a broken link is a bad file.
    if let Err(e) = std::fs::symlink_metadata(&path)
        && e.kind() == std::io::ErrorKind::NotFound
    {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{RULES_FILE}: {e}"))?;
    parse(&text).map(Some).map_err(|e| format!("{RULES_FILE}: {e}"))
}

/// The known ids: the ids of the rules that are not retired, in file order.
pub fn known_ids(rules: &[Rule]) -> Vec<&str> {
    rules
        .iter()
        .filter(|r| !r.retired)
        .map(|r| r.id.as_str())
        .collect()
}
