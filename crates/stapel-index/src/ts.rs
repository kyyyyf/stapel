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
    for ext in ADDED {
        list.push(format!("{p}/index{ext}"));
    }
    list
}

/// The first candidate of `p` that is an indexed TS file.
pub fn target(files: &BTreeSet<&str>, p: &str) -> Option<String> {
    candidates(p)
        .into_iter()
        .find(|c| files.contains(c.as_str()))
}

/// The import edges: for each TS file with import strings, the TS files its relative strings name.
/// `strings` holds the import strings of each indexed file; `files` the indexed files.
pub fn import_edges(
    files: &BTreeSet<&str>,
    strings: &BTreeMap<String, Vec<String>>,
) -> BTreeMap<String, BTreeSet<String>> {
    let ts_files: BTreeSet<&str> = files.iter().copied().filter(|f| is_ts_path(f)).collect();
    let mut edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (file, list) in strings {
        if !ts_files.contains(file.as_str()) {
            continue;
        }
        let dir = file.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
        for string in list {
            if string.starts_with('/') {
                continue;
            }
            if !(string.starts_with("./") || string.starts_with("../")) {
                continue;
            }
            let Some(joined) = fold(dir, string) else {
                continue;
            };
            if let Some(found) = target(&ts_files, &joined) {
                if found != *file {
                    edges.entry(file.clone()).or_default().insert(found);
                }
            }
        }
    }
    edges
}
