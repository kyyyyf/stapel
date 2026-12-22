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
    /// Paths of capability files not read for a fault of their own (bytes, front matter).
    pub unread: Vec<String>,
}

impl Tree {
    /// The ids of the requirement headings of the tree.
    pub fn known(&self) -> std::collections::HashSet<&str> {
        self.capabilities
            .iter()
            .flat_map(|c| c.requirements.iter().map(|r| r.id.as_str()))
            .collect()
    }

    /// The `<KEY>` of the Removed line of `id`, if the tree has one.
    pub fn removed_key(&self, id: &str) -> Option<&str> {
        self.capabilities
            .iter()
            .flat_map(|c| c.removed.iter())
            .find(|r| r.id == id)
            .map(|r| r.key.as_str())
    }
}

/// The fence state of a tree file: a fence opens with three or more backticks or tildes after at most three
/// blanks and closes with a line of the same character, at least as long, and nothing else after it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Fence {
    open: Option<(char, usize)>,
}

impl Fence {
    /// True while a fence is open.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Feeds the next line; true when the line is a fence line (it opens, closes or stands in a fence
    /// as a line of another kind).
    pub fn feed(&mut self, line: &str) -> bool {
        let indent = line.bytes().take(3).take_while(|b| *b == b' ').count();
        let marked = &line[indent..];
        let marker = ['`', '~']
            .into_iter()
            .find(|m| marked.starts_with(*m))
            .map(|m| (m, marked.chars().take_while(|c| *c == m).count()))
            .filter(|(_, n)| *n >= 3);
        let Some((m, n)) = marker else {
            return false;
        };
        match self.open {
            None => self.open = Some((m, n)),
            Some((open, len))
                if open == m && n >= len && marked[n..].bytes().all(|b| b == b' ' || b == b'\t') =>
            {
                self.open = None;
            }
            Some(_) => {}
        }
        true
    }
}

/// Reads the listed files (path and bytes, in path order) of the tree `dir`.
pub fn read(files: &[(String, Vec<u8>)], dir: &str) -> Tree {
    let mut tree = Tree::default();
    let mut ids: Vec<(String, String)> = Vec::new();
    for (path, bytes) in files {
        let is_map = path
            .strip_prefix(dir)
            .and_then(|r| r.strip_prefix('/'))
            .is_some_and(|r| r == "README.md" || r == "glossary.md");
        if is_map {
            // The map and the glossary get only the byte check (STP-69 step 17).
            match std::str::from_utf8(bytes) {
                Err(e) => {
                    let line = 1 + bytes[..e.valid_up_to()].iter().filter(|b| **b == b'\n').count();
                    tree.findings.push(finding(path, line, "not UTF-8".to_string()));
                }
                Ok(text) if text.starts_with('\u{feff}') => {
                    tree.findings.push(finding(path, 1, "byte order mark".to_string()));
                }
                Ok(text) => {
                    if let Some(at) = text.find('\r') {
                        let line = 1 + text[..at].matches('\n').count();
                        tree.findings
                            .push(finding(path, line, "carriage return".to_string()));
                    }
                }
            }
            continue;
        }
        if !is_capability_file(path, dir) {
            continue;
        }
        let text = match std::str::from_utf8(bytes) {
            Ok(text) => text,
            Err(e) => {
                let line = 1 + bytes[..e.valid_up_to()].iter().filter(|b| **b == b'\n').count();
                tree.findings.push(finding(path, line, "not UTF-8".to_string()));
                tree.unread.push(path.clone());
                continue;
            }
        };
        if text.starts_with('\u{feff}') {
            tree.findings
                .push(finding(path, 1, "byte order mark".to_string()));
            tree.unread.push(path.clone());
            continue;
        }
        if let Some(at) = text.find('\r') {
            let line = 1 + text[..at].matches('\n').count();
            tree.findings
                .push(finding(path, line, "carriage return".to_string()));
            tree.unread.push(path.clone());
            continue;
        }
        match read_capability(path, text, &mut ids, &mut tree.findings) {
            Some(cap) => tree.capabilities.push(cap),
            None => tree.unread.push(path.clone()),
        }
    }
    duplicate_ids(&mut tree);
    tree
}

/// One finding for each id met a second time, headings and Removed lines together, in path and line
/// order; it names the first place.
fn duplicate_ids(tree: &mut Tree) {
    let mut first: std::collections::HashMap<&str, (&str, usize)> = std::collections::HashMap::new();
    let mut found = Vec::new();
    for cap in &tree.capabilities {
        let mut places: Vec<(usize, &str)> = cap
            .requirements
            .iter()
            .map(|r| (r.line, r.id.as_str()))
            .chain(cap.removed.iter().map(|r| (r.line, r.id.as_str())))
            .collect();
        places.sort();
        for (line, id) in places {
            match first.get(id) {
                Some((path, at)) => found.push(finding(
                    &cap.path,
                    line,
                    format!("id {id} also at {path}:{at}"),
                )),
                None => {
                    first.insert(id, (cap.path.as_str(), line));
                }
            }
        }
    }
    tree.findings.extend(found);
}

/// The findings of the ids of the `base` tree that are gone from `tree`, at the paths and lines of
/// the base tree: a heading id must stay a heading or become a Removed line, a Removed id must stay a
/// Removed line.
pub fn disappeared(base: &Tree, tree: &Tree) -> Vec<Finding> {
    let headings: std::collections::HashSet<&str> = tree
        .capabilities
        .iter()
        .flat_map(|c| c.requirements.iter().map(|r| r.id.as_str()))
        .collect();
    let removed: std::collections::HashSet<&str> = tree
        .capabilities
        .iter()
        .flat_map(|c| c.removed.iter().map(|r| r.id.as_str()))
        .collect();
    let mut out = Vec::new();
    // A file that is not read may hold any base id, also under a new name: no id finding then.
    if !tree.unread.is_empty() {
        return out;
    }
    for cap in &base.capabilities {
        for r in &cap.requirements {
            if !headings.contains(r.id.as_str()) && !removed.contains(r.id.as_str()) {
                out.push(finding(
                    &cap.path,
                    r.line,
                    format!("id {} disappeared since the base", r.id),
                ));
            }
        }
        for r in &cap.removed {
            if !removed.contains(r.id.as_str()) {
                out.push(finding(
                    &cap.path,
                    r.line,
                    format!("removed id {} left Removed since the base", r.id),
                ));
            }
        }
    }
    out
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

fn finding(path: &str, line: usize, message: String) -> Finding {
    Finding {
        path: path.to_string(),
        line: Some(line),
        message,
    }
}

/// Reads the front matter: the capability id and the line after its closing `---`, or the faults.
fn read_front_matter(path: &str, lines: &[&str], findings: &mut Vec<Finding>) -> Option<(String, usize)> {
    if lines.first() != Some(&"---") {
        findings.push(finding(path, 1, "no front matter".to_string()));
        return None;
    }
    let Some(close) = lines.iter().skip(1).position(|l| *l == "---").map(|p| p + 1) else {
        findings.push(finding(path, 1, "front matter not closed".to_string()));
        return None;
    };
    let before = findings.len();
    let mut id = None;
    for (i, line) in lines.iter().enumerate().take(close).skip(1) {
        let number = i + 1;
        let (key, value) = line.split_once(':').unwrap_or((line, ""));
        if key.trim() == "id" {
            let value = value.trim();
            if !is_prefix(value) {
                findings.push(finding(path, number, format!("bad capability id {value}")));
            } else {
                id = Some((value.to_string(), number));
            }
        } else {
            findings.push(finding(
                path,
                number,
                format!("unknown front matter key {}", key.trim()),
            ));
        }
    }
    if findings.len() > before {
        return None;
    }
    match id {
        Some((id, _)) => Some((id, close + 1)),
        None => {
            findings.push(finding(path, 1, "bad capability id ".to_string()));
            None
        }
    }
}

fn read_capability(
    path: &str,
    text: &str,
    ids: &mut Vec<(String, String)>,
    findings: &mut Vec<Finding>,
) -> Option<Capability> {
    let lines: Vec<&str> = text.lines().collect();
    let (id, close) = read_front_matter(path, &lines, findings)?;
    let close = close - 1;
    if let Some((_, first)) = ids.iter().find(|(i, _)| *i == id) {
        let line = lines
            .iter()
            .position(|l| l.trim_start().starts_with("id:"))
            .map_or(1, |p| p + 1);
        findings.push(finding(
            path,
            line,
            format!("capability id {id} also in {first}"),
        ));
    } else {
        ids.push((id.clone(), path.to_string()));
    }
    let mut seen_title = false;
    let mut seen_section = false;
    let mut cap = Capability {
        path: path.to_string(),
        id,
        requirements: Vec::new(),
        removed: Vec::new(),
    };
    let mut fence = Fence::default();
    let mut fence_line: Option<usize> = None;
    let mut in_removed = false;
    let mut out_seen = false;
    let mut removed_seen = false;
    let mut body: Option<Body> = None;
    for (i, line) in lines.iter().enumerate().skip(close + 1) {
        let number = i + 1;
        let was_open = fence.is_open();
        if fence.feed(line) {
            if !was_open && fence.is_open() {
                fence_line = Some(number);
            } else if was_open && !fence.is_open() {
                fence_line = None;
            }
            continue;
        }
        if fence.is_open() {
            continue;
        }
        if is_heading(line) {
            flush_body(path, &mut body, &mut cap, findings);
        } else if let Some(b) = body.as_mut() {
            b.lines.push((number, line));
        }
        if line.starts_with("# ") {
            if seen_section {
                findings.push(finding(path, number, "title after a section".to_string()));
            } else if seen_title {
                findings.push(finding(path, number, "second title".to_string()));
            }
            seen_title = true;
        } else if let Some(heading) = line.strip_prefix("## ") {
            seen_section = true;
            in_removed = heading == "Removed";
            if removed_seen {
                if heading == "Removed" {
                    findings.push(finding(path, number, "second Removed".to_string()));
                } else {
                    findings.push(finding(path, number, "section after Removed".to_string()));
                }
                if heading == "Out of scope" {
                    out_seen = true;
                }
                continue;
            }
            if heading == "Out of scope" {
                if out_seen {
                    findings.push(finding(path, number, "second Out of scope".to_string()));
                }
                out_seen = true;
            } else if heading == "Removed" {
                removed_seen = true;
            } else if let Some((id, title)) = heading
                .split_once(" — ")
                .filter(|(id, title)| is_id(id) && !title.is_empty())
            {
                cap.requirements.push(Requirement {
                    id: id.to_string(),
                    title: title.to_string(),
                    line: number,
                    mark: Mark::Verified,
                });
                body = Some(Body {
                    index: cap.requirements.len() - 1,
                    lines: Vec::new(),
                });
                if out_seen {
                    findings.push(finding(
                        path,
                        number,
                        "requirement after Out of scope".to_string(),
                    ));
                }
            } else if looks_like_requirement(heading) {
                findings.push(finding(path, number, "bad requirement heading".to_string()));
            } else {
                findings.push(finding(path, number, format!("unknown section {heading}")));
            }
        } else if in_removed && !line.trim().is_empty() {
            match line
                .strip_prefix("- ")
                .and_then(|item| removed_line(item, number))
            {
                Some(r) => cap.removed.push(r),
                None => findings.push(finding(path, number, "bad removed line".to_string())),
            }
        }
    }
    flush_body(path, &mut body, &mut cap, findings);
    if let Some(open) = fence_line {
        findings.push(finding(path, open, "fence not closed".to_string()));
    }
    if !seen_title {
        findings.push(finding(path, 1, "no title".to_string()));
    }
    if !out_seen {
        findings.push(finding(path, lines.len(), "no Out of scope".to_string()));
    }
    Some(cap)
}

/// The text of a requirement: its lines (number and text) up to the next heading of any level.
struct Body<'a> {
    index: usize,
    lines: Vec<(usize, &'a str)>,
}

/// True for an ATX heading line: one to six `#` and a space.
fn is_heading(line: &str) -> bool {
    let hashes = line.chars().take_while(|c| *c == '#').count();
    (1..=6).contains(&hashes) && line[hashes..].starts_with(' ')
}

/// Checks the text of the open requirement and sets its mark.
fn flush_body(path: &str, body: &mut Option<Body>, cap: &mut Capability, findings: &mut Vec<Finding>) {
    let Some(b) = body.take() else {
        return;
    };
    let heading = cap.requirements[b.index].line;
    let is_mark = |l: &str| l.starts_with("Mark:") || l.starts_with("mark:");
    match b.lines.iter().find(|(_, l)| !l.trim().is_empty() && !is_mark(l)) {
        None => findings.push(finding(path, heading, "requirement has no text".to_string())),
        Some((_, l)) => {
            if !matches!(
                l.split_whitespace().next(),
                Some("When" | "If" | "While" | "The")
            ) {
                findings.push(finding(
                    path,
                    heading,
                    "first sentence must start with When, If, While or The".to_string(),
                ));
            }
        }
    }
    let mut seen_mark = false;
    for (k, (number, l)) in b.lines.iter().enumerate() {
        if !is_mark(l) {
            continue;
        }
        let value = match l.trim_end() {
            "Mark: read" => Some(Mark::Read),
            "Mark: assumption" => Some(Mark::Assumption),
            _ => None,
        };
        if value.is_none() {
            findings.push(finding(path, *number, "bad mark".to_string()));
        } else if seen_mark {
            findings.push(finding(path, *number, "second mark".to_string()));
        } else if b.lines[k + 1..]
            .iter()
            .any(|(_, n)| !n.trim().is_empty() && !is_mark(n))
        {
            findings.push(finding(path, *number, "mark not on the last line".to_string()));
        }
        if let (Some(m), false) = (value, seen_mark) {
            cap.requirements[b.index].mark = m;
        }
        seen_mark = true;
    }
}

/// True when the first word of a level-2 heading looks like an id (`<ID>-<text>`).
fn looks_like_requirement(heading: &str) -> bool {
    let word = heading.split(' ').next().unwrap_or("");
    word.split_once('-').is_some_and(|(prefix, _)| is_prefix(prefix))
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

/// The finding lines, sorted by path, then line number (a finding without a line first), then
/// message: `spec: <path>[:<line>]: <message>`.
pub fn lines(findings: &[Finding]) -> Vec<String> {
    let mut sorted: Vec<&Finding> = findings.iter().collect();
    sorted.sort_by(|a, b| {
        (&a.path, a.line, &a.message).cmp(&(&b.path, b.line, &b.message))
    });
    sorted
        .into_iter()
        .map(|f| match f.line {
            Some(n) => format!("spec: {}:{n}: {}", f.path, f.message),
            None => format!("spec: {}: {}", f.path, f.message),
        })
        .collect()
}
