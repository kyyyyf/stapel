//! The spec tree of a project (STP-69): the files of the tree and the lines of `stapel lint`.

use stapel_core::spec_tree;
use stapel_core::steps::git;
use std::path::Path;

/// The listed files of `dir` in the working tree: tracked and untracked, not ignored, with their
/// bytes, in path order. Links and files missing on disk are skipped.
pub fn working_tree(root: &Path, dir: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let raw = git(
        root,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            dir,
        ],
    )?;
    let mut paths: Vec<String> = raw
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect();
    paths.sort();
    paths.dedup();
    let mut files = Vec::new();
    for path in paths {
        let full = root.join(&path);
        let is_file = std::fs::symlink_metadata(&full).is_ok_and(|m| m.is_file());
        if !is_file {
            continue;
        }
        if let Ok(bytes) = std::fs::read(&full) {
            files.push((path, bytes));
        }
    }
    Ok(files)
}

/// The finding lines of the tree `dir` in the working tree, or its summary line; the flag is true
/// for the summary line of a clean tree.
pub fn findings(root: &Path, dir: &str) -> Result<(Vec<String>, bool), String> {
    if !root.join(dir).is_dir() {
        return Ok((vec![format!("spec: {dir}: no such folder")], false));
    }
    let files = working_tree(root, dir)?;
    let mut lines = Vec::new();
    let has = |name: &str| files.iter().any(|(p, _)| *p == format!("{dir}/{name}"));
    if !has("README.md") {
        lines.push(format!("spec: {dir}/README.md: missing map"));
    }
    if !has("glossary.md") {
        lines.push(format!("spec: {dir}/glossary.md: missing glossary"));
    }
    let tree = spec_tree::read(&files, dir);
    lines.extend(spec_tree::lines(&tree.findings));
    if lines.is_empty() {
        return Ok((vec![spec_tree::summary(dir, &tree)], true));
    }
    Ok((lines, false))
}
