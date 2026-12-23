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
    pub path: Option<String>,
    /// `component = true`: the component folders the test file must be in; empty holds for no test.
    pub component: Option<Vec<String>>,
}

/// Why `glob` is bad as the term Glob says, none when it is good.
fn glob_fault(glob: &str) -> Option<&'static str> {
    if glob.is_empty() {
        return Some("path is empty");
    }
    if glob.starts_with('/') || glob.starts_with("./") || glob.ends_with('/') {
        return Some("path starts with / or ./ or ends with /");
    }
    if glob.contains(['[', ']', '{', '}']) {
        return Some("path holds [, ], { or }");
    }
    for segment in glob.split('/') {
        if segment.is_empty() || segment == ".." {
            return Some("path holds an empty or .. segment");
        }
        if segment.contains("**") && segment != "**" {
            return Some("path holds ** that is not a whole segment");
        }
    }
    None
}

fn segment_matches(glob: &[u8], text: &[u8]) -> bool {
    match glob.split_first() {
        None => text.is_empty(),
        Some((b'*', rest)) => (0..=text.len()).any(|n| segment_matches(rest, &text[n..])),
        Some((b'?', rest)) => {
            let Some(first) = std::str::from_utf8(text).ok().and_then(|s| s.chars().next()) else {
                return false;
            };
            segment_matches(rest, &text[first.len_utf8()..])
        }
        Some((byte, rest)) => text.first() == Some(byte) && segment_matches(rest, &text[1..]),
    }
}

fn segments_match(glob: &[&str], path: &[&str]) -> bool {
    match glob.split_first() {
        None => path.is_empty(),
        Some((&"**", [])) => !path.is_empty(),
        Some((&"**", rest)) => (0..=path.len()).any(|n| segments_match(rest, &path[n..])),
        Some((segment, rest)) => path
            .split_first()
            .is_some_and(|(first, tail)| {
                segment_matches(segment.as_bytes(), first.as_bytes()) && segments_match(rest, tail)
            }),
    }
}

/// Whether the path `path` from the top folder matches the good glob `glob`.
pub fn glob_matches(glob: &str, path: &str) -> bool {
    let glob: Vec<&str> = glob.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    segments_match(&glob, &path)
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

/// The rule file of the junit runner, relative to the top folder of the repository.
pub const JUNIT_RULE_FILE: &str = ".stapel/config/test-kinds/junit.toml";

/// The raw TOML table of the project's `stapel.toml`; `None` when the repository has none, a refusal
/// when the file cannot be read or is not TOML.
pub fn project_table(top: &Path) -> Result<Option<toml::Table>, Fail> {
    let Some(root) = stapel_core::guard::stapel_root(top) else {
        return Ok(None);
    };
    let text = std::fs::read_to_string(root.join(".stapel/stapel.toml"))
        .map_err(|e| Fail::refused(format!("stapel.toml: {e}")))?;
    let table = text
        .parse::<toml::Table>()
        .map_err(|e| Fail::refused(format!("stapel.toml: {}", e.message())))?;
    Ok(Some(table))
}

/// Reads and checks the rule file of the runner (`junit` or else `cargo`) of the repository whose top
/// folder is `top`; no other rule file is read.
pub fn load(top: &Path, runner: &str) -> Result<Kinds, Fail> {
    load_with(top, runner, None)
}

/// Like `load`, but `shipped` is the text of the rule file when the file is not on disk yet: `stapel init`
/// passes the text it is about to write. A file on disk wins.
pub fn load_with(top: &Path, runner: &str, shipped: Option<&str>) -> Result<Kinds, Fail> {
    let file = if runner == "junit" {
        JUNIT_RULE_FILE
    } else {
        RULE_FILE
    };
    // A refusal of `parse` names `cargo.toml`; it names the file that was read instead.
    let named = |fail: Fail| Fail::refused(fail.message.replacen(RULE_FILE, file, 1));
    let text = match (std::fs::read_to_string(top.join(file)), shipped) {
        (Ok(text), _) => text,
        (Err(e), None) => return Err(named(refuse(e))),
        (Err(e), Some(text)) => {
            if top.join(file).exists() {
                return Err(named(refuse(e)));
            }
            text.to_string()
        }
    };
    let junit = runner == "junit";
    let mut kinds = parse(&text, junit).map_err(named)?;
    let project = match project_table(top)?.and_then(|mut table| table.remove("pyramid")) {
        Some(toml::Value::Table(pyramid)) => Some(pyramid),
        Some(_) => {
            return Err(Fail::refused(
                "stapel.toml: pyramid: is not a table".to_string(),
            ))
        }
        None => None,
    };
    if let Some(mut pyramid) = project {
        let project_fault = |key: &str, reason: &str| {
            Fail::refused(format!("stapel.toml: pyramid.{key}: {reason}"))
        };
        if let Some(key) = pyramid
            .keys()
            .find(|k| !matches!(k.as_str(), "level" | "technique" | "components" | "target" | "tolerance" | "review_every"))
        {
            return Err(project_fault(key, "unknown key of [pyramid]"));
        }
        let mut folders: Vec<String> = Vec::new();
        if let Some(value) = pyramid.remove("components") {
            let list = value
                .as_array()
                .ok_or_else(|| project_fault("components", "is not an array of folders"))?;
            for item in list {
                let entry = item
                    .as_str()
                    .ok_or_else(|| project_fault("components", "holds a value that is not a string"))?;
                // `./` and a trailing `/` are dropped.
                let f = entry.strip_prefix("./").unwrap_or(entry);
                let f = f.strip_suffix('/').unwrap_or(f);
                if f.is_empty() {
                    return Err(project_fault("components", "a folder is empty"));
                }
                if f.starts_with('/') {
                    return Err(project_fault("components", &format!("{entry:?} is an absolute path")));
                }
                if f.split('/').any(|s| s.is_empty() || s == "..") {
                    return Err(project_fault(
                        "components",
                        &format!("{entry:?} holds an empty or .. segment"),
                    ));
                }
                if !top.join(f).is_dir() {
                    return Err(project_fault(
                        "components",
                        &format!("{entry:?} is not a folder of the repository"),
                    ));
                }
                folders.push(f.to_string());
            }
        }
        for rule in kinds
            .level_rules
            .iter_mut()
            .chain(kinds.technique_rules.iter_mut())
        {
            if rule.conditions.component.is_some() {
                rule.conditions.component = Some(folders.clone());
            }
        }
        for (key, value, own, out) in [
            (
                "level",
                pyramid.remove("level"),
                &kinds.levels,
                &mut kinds.level_rules,
            ),
            (
                "technique",
                pyramid.remove("technique"),
                &kinds.techniques,
                &mut kinds.technique_rules,
            ),
        ] {
            let Some(value) = value else { continue };
            let named = |fail: Fail| {
                Fail::refused(fail.message.replacen(
                    &format!("test kinds: {RULE_FILE}:"),
                    &format!("stapel.toml: pyramid.{key}:"),
                    1,
                ))
            };
            let mut table = toml::Table::new();
            table.insert(key.to_string(), value);
            let mut first = rules(&table, key, own, junit).map_err(named)?;
            for rule in &mut first {
                if rule.conditions.component.is_some() {
                    rule.conditions.component = Some(folders.clone());
                }
            }
            first.append(out);
            *out = first;
        }
    }
    Ok(kinds)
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
    if array.is_empty() {
        return Err(refuse(format!("{key} is empty")));
    }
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

fn rules(table: &toml::Table, key: &str, own: &[String], junit: bool) -> Result<Vec<Rule>, Fail> {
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
                "name" | "place" | "binary_mention" | "in_macro" | "call_prefix" | "string_contains" | "path" | "component"
            ) {
                return Err(refuse(format!(
                    "the [[{key}]] rule {name} has the unknown condition {k}"
                )));
            }
        }
        if junit {
            if let Some(k) = ["place", "in_macro", "binary_mention"]
                .into_iter()
                .find(|k| rule.contains_key(*k))
            {
                return Err(refuse(format!(
                    "the [[{key}]] rule {name} has the condition {k}, which the junit runner does not know"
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
        match rule.get("component") {
            None => {}
            Some(toml::Value::Boolean(true)) => conditions.component = Some(Vec::new()),
            Some(_) => return Err(refuse("component is not true")),
        }
        conditions.in_macro = text_condition(rule, "in_macro")?;
        conditions.call_prefix = text_condition(rule, "call_prefix")?;
        conditions.string_contains = text_condition(rule, "string_contains")?;
        conditions.path = text_condition(rule, "path")?;
        if let Some(fault) = conditions.path.as_deref().and_then(glob_fault) {
            return Err(refuse(fault));
        }
        out.push(Rule {
            name: name.to_string(),
            conditions,
        });
    }
    Ok(out)
}

/// Checks the text of a rule file; `junit` is whether it is the rule file of the junit runner.
pub fn parse(text: &str, junit: bool) -> Result<Kinds, Fail> {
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
    let level_rules = rules(&table, "level", &levels, junit)?;
    let technique_rules = rules(&table, "technique", &techniques, junit)?;
    Ok(Kinds {
        levels,
        techniques,
        level_rules,
        technique_rules,
    })
}
