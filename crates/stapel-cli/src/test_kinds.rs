//! The rule file of `stapel pyramid` (STP-51): `.stapel/config/test-kinds/cargo.toml`, the levels and the
//! techniques of the tests of a cargo project and the rules that give each test its kinds.

use crate::fail::Fail;
use std::path::Path;

/// The rule file, relative to the top folder of the repository.
pub const RULE_FILE: &str = ".stapel/config/test-kinds/cargo.toml";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Src,
    Tests,
}

/// The conditions of one rule; a rule with no condition always holds.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Conditions {
    pub place: Option<Place>,
    pub binary_mention: Option<bool>,
    pub in_macro: Option<String>,
    pub call_prefix: Option<String>,
    pub string_contains: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub name: String,
    pub conditions: Conditions,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kinds {
    pub levels: Vec<String>,
    pub techniques: Vec<String>,
    pub level_rules: Vec<Rule>,
    pub technique_rules: Vec<Rule>,
}

/// The line a refusal prints, up to the reason; `fail::finish` writes it with the `stapel: ` first.
const REFUSAL: &str = "stapel: test kinds: .stapel/config/test-kinds/cargo.toml:";

/// The refusal that names the rule file.
fn refuse(reason: impl std::fmt::Display) -> Fail {
    let head = REFUSAL.trim_start_matches("stapel: ");
    Fail::refused(format!("{head} {reason}"))
}

/// Reads and checks the rule file of the repository whose top folder is `top`.
pub fn load(top: &Path) -> Result<Kinds, Fail> {
    let text = std::fs::read_to_string(top.join(RULE_FILE)).map_err(|e| refuse(e))?;
    parse(&text)
}

fn check_name(name: &str) -> Result<(), Fail> {
    let mut chars = name.chars();
    let form = !name.is_empty()
        && name.len() <= 32
        && chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !form {
        return Err(refuse(format!(
            "name {name:?} is not 1 to 32 characters of a-z, 0-9 and -, starting with a letter"
        )));
    }
    if name == "no-level" {
        return Err(refuse("the name no-level is reserved"));
    }
    Ok(())
}

fn names(table: &toml::Table, key: &str) -> Result<Vec<String>, Fail> {
    let value = table
        .get(key)
        .ok_or_else(|| refuse(format!("no array {key}")))?;
    let array = value
        .as_array()
        .ok_or_else(|| refuse(format!("{key} is not an array")))?;
    let mut out = Vec::new();
    for item in array {
        let name = item
            .as_str()
            .ok_or_else(|| refuse(format!("{key} holds a value that is not a string")))?;
        check_name(name)?;
        out.push(name.to_string());
    }
    Ok(out)
}

fn text_condition(table: &toml::Table, key: &str) -> Result<Option<String>, Fail> {
    match table.get(key) {
        None => Ok(None),
        Some(toml::Value::String(s)) if !s.is_empty() => Ok(Some(s.clone())),
        Some(toml::Value::String(_)) => Err(refuse(format!("{key} is empty"))),
        Some(_) => Err(refuse(format!("{key} is not a string"))),
    }
}

fn rules(table: &toml::Table, key: &str, own: &[String]) -> Result<Vec<Rule>, Fail> {
    let Some(value) = table.get(key) else {
        return Ok(Vec::new());
    };
    let array = value
        .as_array()
        .ok_or_else(|| refuse(format!("{key} is not an array of tables")))?;
    let mut out = Vec::new();
    for item in array {
        let rule = item
            .as_table()
            .ok_or_else(|| refuse(format!("{key} is not an array of tables")))?;
        let name = rule
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| refuse(format!("a [[{key}]] rule has no name")))?;
        if !own.iter().any(|n| n == name) {
            return Err(refuse(format!(
                "a [[{key}]] rule is named {name}, which is not in {}",
                if key == "level" { "levels" } else { "techniques" }
            )));
        }
        let mut conditions = Conditions::default();
        for k in rule.keys() {
            if !matches!(
                k.as_str(),
                "name" | "place" | "binary_mention" | "in_macro" | "call_prefix" | "string_contains"
            ) {
                return Err(refuse(format!(
                    "the [[{key}]] rule {name} has the unknown condition {k}"
                )));
            }
        }
        conditions.place = match rule.get("place") {
            None => None,
            Some(toml::Value::String(s)) if s == "src" => Some(Place::Src),
            Some(toml::Value::String(s)) if s == "tests" => Some(Place::Tests),
            Some(other) => {
                return Err(refuse(format!(
                    "place {other} is not \"src\" or \"tests\""
                )))
            }
        };
        conditions.binary_mention = match rule.get("binary_mention") {
            None => None,
            Some(toml::Value::Boolean(b)) => Some(*b),
            Some(_) => return Err(refuse("binary_mention is not true or false")),
        };
        conditions.in_macro = text_condition(rule, "in_macro")?;
        conditions.call_prefix = text_condition(rule, "call_prefix")?;
        conditions.string_contains = text_condition(rule, "string_contains")?;
        out.push(Rule {
            name: name.to_string(),
            conditions,
        });
    }
    Ok(out)
}

/// Checks the text of a rule file.
pub fn parse(text: &str) -> Result<Kinds, Fail> {
    let table: toml::Table = text.parse().map_err(|e| refuse(e))?;
    for key in table.keys() {
        if !matches!(key.as_str(), "levels" | "techniques" | "level" | "technique") {
            return Err(refuse(format!("unknown key {key}")));
        }
    }
    let levels = names(&table, "levels")?;
    let techniques = names(&table, "techniques")?;
    let mut seen: Vec<&String> = Vec::new();
    for name in levels.iter().chain(techniques.iter()) {
        if seen.contains(&name) {
            return Err(refuse(format!(
                "the name {name} stands twice, in one list or in both"
            )));
        }
        seen.push(name);
    }
    let level_rules = rules(&table, "level", &levels)?;
    let technique_rules = rules(&table, "technique", &techniques)?;
    Ok(Kinds {
        levels,
        techniques,
        level_rules,
        technique_rules,
    })
}
