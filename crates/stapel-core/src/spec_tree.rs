//! The tree of capabilities and requirements under `docs/spec` (STP-69).

/// How sure a requirement is: no `Mark:` line means verified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Verified,
    Read,
    Assumption,
}

/// A requirement: `## <id> — <title>` at a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirement {
    pub id: String,
    pub title: String,
    pub line: usize,
    pub mark: Mark,
}

/// A Removed line: `- <id> — <title> — removed in <KEY>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removed {
    pub id: String,
    pub title: String,
    pub key: String,
    pub line: usize,
}

/// A capability file with its id, requirements and Removed lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capability {
    pub path: String,
    pub id: String,
    pub requirements: Vec<Requirement>,
    pub removed: Vec<Removed>,
}

/// A fault of the tree at a path and a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub path: String,
    pub line: Option<usize>,
    pub message: String,
}

/// The result of reading a tree.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tree {
    pub capabilities: Vec<Capability>,
    pub findings: Vec<Finding>,
}

/// Reads the listed files (path and bytes, in path order) of the tree `dir`.
pub fn read(files: &[(String, Vec<u8>)], dir: &str) -> Tree {
    let mut tree = Tree::default();
    for (path, bytes) in files {
        if !is_capability_file(path, dir) {
            continue;
        }
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        if let Some(cap) = read_capability(path, text) {
            tree.capabilities.push(cap);
        }
    }
    tree
}

fn is_capability_file(path: &str, dir: &str) -> bool {
    let Some(rest) = path
        .strip_prefix(dir)
        .and_then(|r| r.strip_prefix('/'))
    else {
        return false;
    };
    if !rest.ends_with(".md") || rest == "README.md" || rest == "glossary.md" {
        return false;
    }
    if rest.starts_with("nfr/") || rest.ends_with("/README.md") {
        return false;
    }
    true
}

/// True when `id` is `<ID>-<n>`: an upper-case letter, upper-case letters or digits, a dash, a
/// whole number from 1 with no leading zero.
fn is_id(id: &str) -> bool {
    let Some((prefix, n)) = id.split_once('-') else {
        return false;
    };
    let mut chars = prefix.chars();
    let first_ok = chars.next().is_some_and(|c| c.is_ascii_uppercase());
    first_ok
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && !n.is_empty()
        && !n.starts_with('0')
        && n.chars().all(|c| c.is_ascii_digit())
}

fn is_prefix(id: &str) -> bool {
    let mut chars = id.chars();
    chars.next().is_some_and(|c| c.is_ascii_uppercase())
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

fn read_capability(path: &str, text: &str) -> Option<Capability> {
    let lines: Vec<&str> = text.lines().collect();
    if lines.first() != Some(&"---") {
        return None;
    }
    let close = lines.iter().skip(1).position(|l| *l == "---")? + 1;
    let id = lines[1..close]
        .iter()
        .find_map(|l| l.strip_prefix("id:"))
        .map(|v| v.trim().to_string())
        .filter(|v| is_prefix(v))?;
    let mut cap = Capability {
        path: path.to_string(),
        id,
        requirements: Vec::new(),
        removed: Vec::new(),
    };
    let mut fence: Option<char> = None;
    let mut in_removed = false;
    for (i, line) in lines.iter().enumerate().skip(close + 1) {
        let number = i + 1;
        let marker = line
            .strip_prefix("```")
            .map(|_| '`')
            .or_else(|| line.strip_prefix("~~~").map(|_| '~'));
        if let Some(m) = marker {
            fence = match fence {
                None => Some(m),
                Some(open) if open == m => None,
                other => other,
            };
            continue;
        }
        if fence.is_some() {
            continue;
        }
        if let Some(heading) = line.strip_prefix("## ") {
            in_removed = heading == "Removed";
            if let Some((id, title)) = heading.split_once(" — ") {
                if is_id(id) {
                    cap.requirements.push(Requirement {
                        id: id.to_string(),
                        title: title.to_string(),
                        line: number,
                        mark: Mark::Verified,
                    });
                }
            }
        } else if in_removed {
            if let Some(item) = line.strip_prefix("- ") {
                if let Some(r) = removed_line(item, number) {
                    cap.removed.push(r);
                }
            }
        }
    }
    Some(cap)
}

fn removed_line(item: &str, line: usize) -> Option<Removed> {
    let (id, rest) = item.split_once(" — ")?;
    let (title, key) = rest.rsplit_once(" — removed in ")?;
    (is_id(id) && is_id(key)).then(|| Removed {
        id: id.to_string(),
        title: title.to_string(),
        key: key.to_string(),
        line,
    })
}

/// The summary line of a clean tree.
pub fn summary(dir: &str, tree: &Tree) -> String {
    let requirements: usize = tree.capabilities.iter().map(|c| c.requirements.len()).sum();
    format!(
        "spec: {dir}: clean, {} capabilities, {requirements} requirements",
        tree.capabilities.len()
    )
}

/// The finding lines, sorted: `spec: <path>[:<line>]: <message>`.
pub fn lines(findings: &[Finding]) -> Vec<String> {
    let mut out: Vec<String> = findings
        .iter()
        .map(|f| match f.line {
            Some(n) => format!("spec: {}:{n}: {}", f.path, f.message),
            None => format!("spec: {}: {}", f.path, f.message),
        })
        .collect();
    out.sort();
    out
}
