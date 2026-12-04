//! The import edges of the TypeScript and JavaScript files of a working tree: which indexed TS file an
//! import string names.

use std::collections::{BTreeMap, BTreeSet};

/// The extensions that are added to a path to make a candidate, in order.
const ADDED: [&str; 9] = [
    ".ts", ".tsx", ".d.ts", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs",
];

/// Whether `path` has the extension of a TS file (`typescript` or `tsx`).
pub fn is_ts_path(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    match name.rsplit_once('.') {
        Some((stem, ext)) => {
            !stem.is_empty()
                && matches!(ext, "ts" | "mts" | "cts" | "tsx" | "js" | "jsx" | "mjs" | "cjs")
        }
        None => false,
    }
}

/// Whether `path` is a TS test file by the default `testMatch` of jest: a file of a folder named
/// `__tests__`, or one named `test.<ext>`, `spec.<ext>`, `<name>.test.<ext>` or `<name>.spec.<ext>`,
/// with `<ext>` one of `js`, `jsx`, `ts` and `tsx`.
pub fn is_test_file(path: &str) -> bool {
    let mut parts: Vec<&str> = path.split('/').collect();
    let name = parts.pop().unwrap_or("");
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    if !matches!(ext, "js" | "jsx" | "ts" | "tsx") {
        return false;
    }
    parts.contains(&"__tests__")
        || stem == "test"
        || stem == "spec"
        || stem.ends_with(".test")
        || stem.ends_with(".spec")
}

/// `dir` and `rel` joined with `.` and `..` folded; none when the path leaves the tree.
pub fn fold(dir: &str, rel: &str) -> Option<String> {
    let mut parts: Vec<&str> = dir.split('/').filter(|s| !s.is_empty()).collect();
    for segment in rel.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

/// The candidates of the path `p`, in order.
pub fn candidates(p: &str) -> Vec<String> {
    if p.is_empty() {
        return index_candidates(p);
    }
    let mut list = Vec::new();
    for (from, to) in [
        (".js", [".ts", ".tsx"]),
        (".jsx", [".tsx", ""]),
        (".mjs", [".mts", ""]),
        (".cjs", [".cts", ""]),
    ] {
        if let Some(stem) = p.strip_suffix(from) {
            for new in to.iter().filter(|n| !n.is_empty()) {
                list.push(format!("{stem}{new}"));
            }
            break;
        }
    }
    list.push(p.to_string());
    for ext in ADDED {
        list.push(format!("{p}{ext}"));
    }
    list.extend(index_candidates(p));
    list
}

/// The `index` files of the folder `p`; the folder is the root when `p` is empty.
fn index_candidates(p: &str) -> Vec<String> {
    ADDED
        .iter()
        .map(|ext| {
            if p.is_empty() {
                format!("index{ext}")
            } else {
                format!("{p}/index{ext}")
            }
        })
        .collect()
}

/// The first `index` file of the folder `p` that is an indexed TS file.
pub fn target_folder(files: &BTreeSet<&str>, p: &str) -> Option<String> {
    index_candidates(p)
        .into_iter()
        .find(|c| files.contains(c.as_str()))
}

/// The first candidate of `p` that is an indexed TS file.
pub fn target(files: &BTreeSet<&str>, p: &str) -> Option<String> {
    candidates(p)
        .into_iter()
        .find(|c| files.contains(c.as_str()))
}

/// The largest tsconfig text that is read, in bytes.
pub const MAX_TSCONFIG: u64 = 1_048_576;

/// The deepest nesting of arrays and objects the reader follows.
const MAX_DEPTH: usize = 64;

/// A JSON value as far as the tsconfig reader needs it.
enum Json {
    Object(Vec<(String, Json)>),
    Array(Vec<Json>),
    Text(String),
    Other,
}

impl Json {
    /// The value of the last member `key` of an object.
    fn member(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(members) => members.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

/// A reader of JSON with `//` and `/* */` comments, trailing commas and a leading BOM. It never panics:
/// every access to the bytes is checked.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    /// Skips white space and comments; false for an unterminated block comment.
    fn skip(&mut self) -> bool {
        loop {
            match self.peek() {
                Some(b' ' | b'\t' | b'\r' | b'\n') => self.at += 1,
                Some(b'/') => match self.bytes.get(self.at + 1) {
                    Some(b'/') => {
                        while let Some(c) = self.peek() {
                            if c == b'\n' {
                                break;
                            }
                            self.at += 1;
                        }
                    }
                    Some(b'*') => {
                        self.at += 2;
                        loop {
                            match (self.peek(), self.bytes.get(self.at + 1)) {
                                (Some(b'*'), Some(b'/')) => {
                                    self.at += 2;
                                    break;
                                }
                                (Some(_), _) => self.at += 1,
                                (None, _) => return false,
                            }
                        }
                    }
                    _ => return true,
                },
                _ => return true,
            }
        }
    }

    fn hex4(&mut self) -> Option<u32> {
        let mut value = 0u32;
        for _ in 0..4 {
            let digit = (self.peek()? as char).to_digit(16)?;
            value = value * 16 + digit;
            self.at += 1;
        }
        Some(value)
    }

    /// A string; the opening quote is the current byte.
    fn string(&mut self) -> Option<String> {
        self.at += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let c = self.peek()?;
            self.at += 1;
            match c {
                b'"' => return String::from_utf8(out).ok(),
                0..=0x1f => return None,
                b'\\' => {
                    let e = self.peek()?;
                    self.at += 1;
                    let ch = match e {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => char::from_u32(self.hex4()?).unwrap_or('\u{fffd}'),
                        _ => return None,
                    };
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                }
                other => out.push(other),
            }
        }
    }

    fn value(&mut self, depth: usize) -> Option<Json> {
        if depth > MAX_DEPTH || !self.skip() {
            return None;
        }
        match self.peek()? {
            b'{' => {
                self.at += 1;
                let mut members = Vec::new();
                loop {
                    if !self.skip() {
                        return None;
                    }
                    match self.peek()? {
                        b'}' => {
                            self.at += 1;
                            return Some(Json::Object(members));
                        }
                        b'"' => {}
                        _ => return None,
                    }
                    let key = self.string()?;
                    if !self.skip() || self.peek()? != b':' {
                        return None;
                    }
                    self.at += 1;
                    members.push((key, self.value(depth + 1)?));
                    if !self.skip() {
                        return None;
                    }
                    match self.peek()? {
                        b',' => self.at += 1,
                        b'}' => {}
                        _ => return None,
                    }
                }
            }
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                loop {
                    if !self.skip() {
                        return None;
                    }
                    if self.peek()? == b']' {
                        self.at += 1;
                        return Some(Json::Array(items));
                    }
                    items.push(self.value(depth + 1)?);
                    if !self.skip() {
                        return None;
                    }
                    match self.peek()? {
                        b',' => self.at += 1,
                        b']' => {}
                        _ => return None,
                    }
                }
            }
            b'"' => self.string().map(Json::Text),
            _ => {
                let start = self.at;
                while let Some(c) = self.peek() {
                    if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'+' | b'.') {
                        self.at += 1;
                    } else {
                        break;
                    }
                }
                let word = std::str::from_utf8(self.bytes.get(start..self.at)?).ok()?;
                let valid = matches!(word, "true" | "false" | "null") || is_json_number(word);
                valid.then_some(Json::Other)
            }
        }
    }
}

/// Whether `word` is a number of the JSON grammar: `-? (0 | [1-9][0-9]*) (. [0-9]+)? ([eE] [+-]? [0-9]+)?`.
fn is_json_number(word: &str) -> bool {
    let b = word.as_bytes();
    let digits = |at: &mut usize| {
        let start = *at;
        while b.get(*at).is_some_and(|c| c.is_ascii_digit()) {
            *at += 1;
        }
        *at - start
    };
    let mut at = 0;
    if b.first() == Some(&b'-') {
        at += 1;
    }
    match b.get(at) {
        Some(b'0') => at += 1,
        Some(c) if c.is_ascii_digit() => {
            digits(&mut at);
        }
        _ => return false,
    }
    if b.get(at) == Some(&b'.') {
        at += 1;
        if digits(&mut at) == 0 {
            return false;
        }
    }
    if matches!(b.get(at), Some(b'e' | b'E')) {
        at += 1;
        if matches!(b.get(at), Some(b'+' | b'-')) {
            at += 1;
        }
        if digits(&mut at) == 0 {
            return false;
        }
    }
    at == b.len()
}

/// Parses `text` as JSON with comments; none when it is not, or when it is larger than the limit.
fn parse_json(text: &str) -> Option<Json> {
    if text.len() as u64 > MAX_TSCONFIG {
        return None;
    }
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut reader = Reader {
        bytes: text.as_bytes(),
        at: 0,
    };
    let value = reader.value(0)?;
    (reader.skip() && reader.peek().is_none()).then_some(value)
}

/// The `compilerOptions` of a tsconfig that the import edges use.
#[derive(Debug, Default, PartialEq)]
pub struct Tsconfig {
    /// `baseUrl`, as written.
    pub base_url: Option<String>,
    /// The `paths` entries with a valid key, each with its valid string targets, in file order.
    pub paths: Vec<(String, Vec<String>)>,
}

/// Reads the text of a tsconfig; none when the file gives no aliases at all.
pub fn read_tsconfig(text: &str) -> Option<Tsconfig> {
    let root = parse_json(text)?;
    let options = match root.member("compilerOptions")? {
        options @ Json::Object(_) => options,
        _ => return None,
    };
    let base_url = match options.member("baseUrl") {
        None => None,
        Some(Json::Text(s)) if !s.starts_with('/') => Some(s.clone()),
        Some(_) => return None,
    };
    let mut paths = Vec::new();
    match options.member("paths") {
        None => {}
        Some(Json::Object(entries)) => {
            for (key, value) in entries {
                if key.matches('*').count() > 1 {
                    continue;
                }
                let Json::Array(items) = value else {
                    continue;
                };
                if items.iter().any(|i| !matches!(i, Json::Text(_))) {
                    continue;
                }
                let targets: Vec<String> = items
                    .iter()
                    .filter_map(|i| match i {
                        Json::Text(t) if t.matches('*').count() <= 1 && !t.starts_with('/') => {
                            Some(t.clone())
                        }
                        _ => None,
                    })
                    .collect();
                paths.retain(|(k, _): &(String, Vec<String>)| k != key);
                paths.push((key.clone(), targets));
            }
        }
        Some(_) => return None,
    }
    Some(Tsconfig { base_url, paths })
}

/// The target of the import string `string` through the tsconfig at `dir`, if any.
fn alias_target(files: &BTreeSet<&str>, dir: &str, config: &Tsconfig, string: &str) -> Option<String> {
    let base = match &config.base_url {
        Some(b) => fold(dir, b)?,
        None => dir.to_string(),
    };
    // The match with the longest prefix: a key with no `*` matches the whole string.
    let mut best: Option<(usize, &Vec<String>, &str)> = None;
    for (key, targets) in &config.paths {
        let (prefix_len, captured) = match key.split_once('*') {
            None => {
                if key == string {
                    (string.len(), "")
                } else {
                    continue;
                }
            }
            Some((prefix, suffix)) => {
                if string.len() < prefix.len() + suffix.len()
                    || !string.starts_with(prefix)
                    || !string.ends_with(suffix)
                {
                    continue;
                }
                let Some(middle) = string.get(prefix.len()..string.len() - suffix.len()) else {
                    continue;
                };
                (prefix.len(), middle)
            }
        };
        if best.as_ref().is_none_or(|(len, _, _)| prefix_len > *len) {
            best = Some((prefix_len, targets, captured));
        }
    }
    if let Some((_, targets, captured)) = best {
        for t in targets {
            let text = t.replace('*', captured);
            let Some(joined) = fold(&base, &text) else {
                continue;
            };
            if let Some(found) = target_of(files, &joined, text.ends_with('/')) {
                return Some(found);
            }
        }
    }
    if config.base_url.is_some() {
        let joined = fold(&base, string)?;
        return target_of(files, &joined, string.ends_with('/'));
    }
    None
}

/// The target of `p`; only the `index` files of the folder `p` when `folder` is set.
fn target_of(files: &BTreeSet<&str>, p: &str, folder: bool) -> Option<String> {
    if folder {
        target_folder(files, p)
    } else {
        target(files, p)
    }
}

/// The import edges: for each TS file with import strings, the TS files its strings name. `strings`
/// holds the import strings of each indexed file; `files` the indexed files; `tsconfigs` the text of each
/// `tsconfig.json` of the file list, none for one that cannot be read (a symlink, too large).
pub fn import_edges(
    files: &BTreeSet<&str>,
    strings: &BTreeMap<String, Vec<String>>,
    tsconfigs: &BTreeMap<String, Option<String>>,
) -> BTreeMap<String, BTreeSet<String>> {
    let ts_files: BTreeSet<&str> = files.iter().copied().filter(|f| is_ts_path(f)).collect();
    let configs: BTreeMap<&str, Option<Tsconfig>> = tsconfigs
        .iter()
        .filter_map(|(path, text)| {
            let dir = if path == "tsconfig.json" {
                ""
            } else {
                path.strip_suffix("/tsconfig.json")?
            };
            Some((dir, text.as_deref().and_then(read_tsconfig)))
        })
        .collect();
    let mut edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (file, list) in strings {
        if !ts_files.contains(file.as_str()) {
            continue;
        }
        let dir = file.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
        // The owning tsconfig: the nearest one in the folder or above; no fall back past it.
        let owner = {
            let mut folder = dir;
            loop {
                if let Some(config) = configs.get(folder) {
                    break config.as_ref().map(|c| (folder, c));
                }
                match folder.rsplit_once('/') {
                    Some((up, _)) => folder = up,
                    None if folder.is_empty() => break None,
                    None => folder = "",
                }
            }
        };
        for string in list {
            if string.starts_with('/') || string.is_empty() {
                continue;
            }
            let relative = string == "." || string == ".." || string.starts_with("./") || string.starts_with("../");
            let found = if relative {
                // A string that ends with `/`, `/.` or `/..`, or is `.` or `..`, names a folder.
                let folder = string.ends_with('/')
                    || string.ends_with("/.")
                    || string.ends_with("/..")
                    || string == "."
                    || string == "..";
                fold(dir, string).and_then(|joined| {
                    if folder {
                        target_folder(&ts_files, &joined)
                    } else {
                        target(&ts_files, &joined)
                    }
                })
            } else {
                owner.and_then(|(at, config)| alias_target(&ts_files, at, config, string))
            };
            if let Some(found) = found {
                if found != *file {
                    edges.entry(file.clone()).or_default().insert(found);
                }
            }
        }
    }
    edges
}
