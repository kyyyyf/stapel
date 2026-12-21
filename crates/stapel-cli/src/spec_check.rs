//! The spec tree of a project (STP-69): the files of the tree and the lines of `stapel lint`.

use stapel_core::config::Config;
use stapel_core::spec_links::{self, ReqCell};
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

/// The base tree: the tree at the commit `base` with the `dir` of the `stapel.toml` of that commit.
/// No `[spec]` there, no readable `stapel.toml` or no files give no base tree. Links and submodules
/// are skipped.
fn base_tree(root: &Path, base: &str) -> Result<Option<spec_tree::Tree>, String> {
    let Ok(toml) = git(root, &["show", &format!("{base}:.stapel/stapel.toml")]) else {
        return Ok(None);
    };
    let Ok(Some(dir)) = Config::spec_dir_of(&String::from_utf8_lossy(&toml)) else {
        return Ok(None);
    };
    let files = files_at(root, base, &dir)?;
    Ok(Some(spec_tree::read(&files, &dir)))
}

/// The folder of the spec tree by the `[spec]` of the `stapel.toml` at `commit`: `None` when that
/// commit has no `stapel.toml` or no `[spec]`; a malformed `[spec]` there is an error.
pub fn dir_at(root: &Path, commit: &str) -> Result<Option<String>, String> {
    let Ok(toml) = git(root, &["show", &format!("{commit}:.stapel/stapel.toml")]) else {
        return Ok(None);
    };
    Config::spec_dir_of(&String::from_utf8_lossy(&toml))
        .map_err(|e| format!(".stapel/stapel.toml at {}: {e}", &commit[..commit.len().min(7)]))
}

/// The listed files of `dir` at the commit, with their bytes, in path order. Links and submodules
/// are skipped.
pub fn files_at(root: &Path, base: &str, dir: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let listing = git(root, &["ls-tree", "-r", "-z", base, "--", dir])?;
    let mut entries: Vec<(String, String)> = Vec::new();
    for entry in listing.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let entry = String::from_utf8_lossy(entry).into_owned();
        let Some((meta, path)) = entry.split_once('\t') else {
            continue;
        };
        let mut parts = meta.split(' ');
        let (mode, kind, sha) = (parts.next(), parts.next(), parts.next());
        if !matches!(mode, Some("100644" | "100755")) || kind != Some("blob") {
            continue;
        }
        if let Some(sha) = sha {
            entries.push((path.to_string(), sha.to_string()));
        }
    }
    entries.sort();
    let mut files = Vec::new();
    for (path, sha) in entries {
        files.push((path, git(root, &["cat-file", "blob", &sha])?));
    }
    Ok(files)
}

/// The open ticket of the run, for the link findings (STP-71): its path as a finding names it and its
/// text.
pub struct Links<'a> {
    pub ticket_path: &'a str,
    pub ticket_text: &'a str,
    /// The ids that a linked test exists for: from the closed tickets and the open ticket of the run.
    pub linked: &'a std::collections::BTreeSet<String>,
}

/// The finding lines of the tree `dir` in the working tree, or its summary line; the flag is true
/// for the summary line of a clean tree. The ids of the tree at `base` must still be there.
pub fn findings(
    root: &Path,
    dir: &str,
    base: Option<&str>,
    links: Option<&Links>,
) -> Result<(Vec<String>, bool), String> {
    if !root.join(dir).is_dir() {
        return Ok((vec![format!("spec: {dir}: no such folder")], false));
    }
    let files = working_tree(root, dir)?;
    judge(root, dir, base, &files, links)
}

/// The same as `findings` for the tree at the commit `head` (STP-69 step 11).
pub fn findings_at(
    root: &Path,
    dir: &str,
    head: &str,
    base: Option<&str>,
) -> Result<(Vec<String>, bool), String> {
    let files = files_at(root, head, dir)?;
    if files.is_empty() {
        return Ok((vec![format!("spec: {dir}: no such folder")], false));
    }
    judge(root, dir, base, &files, None)
}

/// The link findings of the criteria table of the open ticket: only for a tree with a requirement.
fn link_findings(tree: &spec_tree::Tree, links: &Links) -> Vec<spec_tree::Finding> {
    if !tree.capabilities.iter().any(|c| !c.requirements.is_empty()) {
        return Vec::new();
    }
    let criteria = spec_links::criteria(links.ticket_text);
    let finding = |line: usize, message: String| spec_tree::Finding {
        path: links.ticket_path.to_string(),
        line: Some(line),
        message,
    };
    let mut out = Vec::new();
    for line in criteria.no_req_headers {
        out.push(finding(line, "criteria table has no Req column".to_string()));
    }
    let known = tree.known();
    let none_lines = spec_links::none_lines(links.ticket_text);
    for row in criteria.rows {
        match row.req {
            ReqCell::Ids(ids) => {
                for id in ids {
                    if known.contains(id.as_str()) {
                        continue;
                    }
                    let message = match tree.removed_key(&id) {
                        Some(key) => format!("AC-{}: requirement {id} removed in {key}", row.n),
                        None => format!("AC-{}: unknown requirement {id}", row.n),
                    };
                    out.push(finding(row.line, message));
                }
            }
            ReqCell::None if !none_lines.contains(&row.n) => out.push(finding(
                row.line,
                format!("AC-{}: Req none needs a dated Decision line", row.n),
            )),
            ReqCell::None => {}
            ReqCell::Empty => out.push(finding(row.line, format!("AC-{}: empty Req cell", row.n))),
            ReqCell::Bad(cell) => out.push(finding(
                row.line,
                format!("AC-{}: bad Req cell {cell}", row.n),
            )),
        }
    }
    for cap in &tree.capabilities {
        for req in &cap.requirements {
            if req.mark == spec_tree::Mark::Verified && !links.linked.contains(&req.id) {
                out.push(spec_tree::Finding {
                    path: cap.path.clone(),
                    line: Some(req.line),
                    message: format!("requirement {} is verified but no test links to it", req.id),
                });
            }
        }
    }
    out
}

fn judge(
    root: &Path,
    dir: &str,
    base: Option<&str>,
    files: &[(String, Vec<u8>)],
    links: Option<&Links>,
) -> Result<(Vec<String>, bool), String> {
    let has = |name: &str| files.iter().any(|(p, _)| *p == format!("{dir}/{name}"));
    let mut tree = spec_tree::read(&files, dir);
    for (name, message) in [("README.md", "missing map"), ("glossary.md", "missing glossary")] {
        if !has(name) {
            tree.findings.push(spec_tree::Finding {
                path: format!("{dir}/{name}"),
                line: None,
                message: message.to_string(),
            });
        }
    }
    if let Some(base) = base {
        if let Some(base_tree) = base_tree(root, base)? {
            let gone = spec_tree::disappeared(&base_tree, &tree);
            tree.findings.extend(gone);
        }
    }
    if let Some(links) = links {
        let found = link_findings(&tree, links);
        tree.findings.extend(found);
    }
    let lines = spec_tree::lines(&tree.findings);
    if lines.is_empty() {
        return Ok((vec![spec_tree::summary(dir, &tree)], true));
    }
    Ok((lines, false))
}
