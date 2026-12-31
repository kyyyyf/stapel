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
    let entries = entries_at(root, base, dir)?;
    let mut files = Vec::new();
    for (path, sha) in entries {
        files.push((path, git(root, &["cat-file", "blob", &sha])?));
    }
    Ok(files)
}

/// The files of the commit that one of `globs` matches, with their bytes, in path order.
fn test_files_at(
    root: &Path,
    commit: &str,
    globs: &[String],
) -> Result<Vec<(String, Vec<u8>)>, String> {
    let entries: Vec<(String, String)> = entries_at(root, commit, ".")?
        .into_iter()
        .filter(|(path, _)| globs.iter().any(|g| crate::test_kinds::glob_matches(g, path)))
        .collect();
    let shas: Vec<&str> = entries.iter().map(|(_, sha)| sha.as_str()).collect();
    let blobs = blobs_of(root, &shas)?;
    Ok(entries
        .into_iter()
        .zip(blobs)
        .map(|((path, _), bytes)| (path, bytes))
        .collect())
}

/// The bytes of the blobs `shas`, in that order, from one `git cat-file --batch`. The writer thread is
/// joined and the child is waited for on every path.
fn blobs_of(root: &Path, shas: &[&str]) -> Result<Vec<Vec<u8>>, String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    if shas.is_empty() {
        return Ok(Vec::new());
    }
    let mut child = Command::new("git")
        .args(["cat-file", "--batch"])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("git: {e}"))?;
    let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("git cat-file: no pipe".to_string());
    };
    let input: String = shas.iter().map(|s| format!("{s}\n")).collect();
    // The writer runs apart from the reader, so a full pipe in either direction cannot block both.
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let mut out = std::io::BufReader::new(stdout);
    let blobs = read_blobs(&mut out, shas);
    // The reader closes first, so a writer blocked on a full pipe ends; then the writer is joined and
    // the child is waited for, also after an error.
    drop(out);
    if blobs.is_err() {
        let _ = child.kill();
    }
    let _ = writer.join();
    let _ = child.wait();
    blobs
}

/// The blobs `shas` from the `--batch` output `out`.
fn read_blobs(out: &mut impl std::io::BufRead, shas: &[&str]) -> Result<Vec<Vec<u8>>, String> {
    let mut blobs = Vec::new();
    for sha in shas {
        let mut header = String::new();
        out.read_line(&mut header)
            .map_err(|e| format!("git cat-file: {e}"))?;
        let parts: Vec<&str> = header.split_whitespace().collect();
        let size = match parts.as_slice() {
            [_, "blob", size] => size.parse::<usize>().ok(),
            _ => None,
        }
        .ok_or_else(|| format!("git cat-file blob {sha}: {}", header.trim()))?;
        let mut bytes = vec![0; size];
        out.read_exact(&mut bytes)
            .map_err(|e| format!("git cat-file blob {sha}: {e}"))?;
        let mut newline = [0u8; 1];
        out.read_exact(&mut newline)
            .map_err(|e| format!("git cat-file blob {sha}: {e}"))?;
        blobs.push(bytes);
    }
    Ok(blobs)
}

/// The ids that a linked test exists for: a row of a criteria table in `texts` links its ids when one
/// of its tests exists. `exists` judges one test name; each name is judged once.
pub fn linked_set(
    texts: &[String],
    exists: &mut dyn FnMut(&str) -> Option<bool>,
) -> std::collections::BTreeSet<String> {
    let mut cache: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
    let mut linked = std::collections::BTreeSet::new();
    for text in texts {
        for row in spec_links::criteria(text).rows {
            let ReqCell::Ids(ids) = row.req else {
                continue;
            };
            let mut found = false;
            for name in &row.tests {
                let ok = *cache
                    .entry(name.clone())
                    .or_insert_with(|| exists(name) == Some(true));
                if ok {
                    found = true;
                    break;
                }
            }
            if found {
                linked.extend(ids);
            }
        }
    }
    linked
}

/// Whether the tree of `files` under `dir` has a requirement heading: only then are tickets and test
/// files read for links.
pub fn has_requirement(files: &[(String, Vec<u8>)], dir: &str) -> bool {
    spec_tree::read(files, dir)
        .capabilities
        .iter()
        .any(|c| !c.requirements.is_empty())
}

/// The paths and blob ids of the regular files of `dir` at the commit, in path order.
fn entries_at(root: &Path, base: &str, dir: &str) -> Result<Vec<(String, String)>, String> {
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
    Ok(entries)
}

/// The open ticket of the run, for the link findings (STP-71): its path as a finding names it and its
/// text.
pub struct Links<'a> {
    pub ticket_path: &'a str,
    pub ticket_text: &'a str,
    /// The configured title of the description section, where the Delta is read.
    pub description_title: &'a str,
    /// The ids that a linked test exists for: from the closed tickets and the open ticket of the run.
    pub linked: &'a std::collections::BTreeSet<String>,
    /// The test marks: `None` when the runner data file is missing.
    pub marks: Option<Marks<'a>>,
}

/// The runner data of the test marks and the way to read the test files it lists.
pub struct Marks<'a> {
    /// The path of the runner data file as a refusal names it.
    pub data_path: &'a str,
    /// The data, or the reason it is not good.
    pub data: Result<spec_links::RunnerData, String>,
    /// The files that match any of the globs, with their bytes, in path order.
    pub files: &'a dyn Fn(&[String]) -> Result<Vec<(String, Vec<u8>)>, String>,
}

/// The listed files of the working tree that match one of `globs`, with their bytes: tracked and
/// untracked, not ignored, in path order.
pub fn working_test_files(root: &Path, globs: &[String]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let raw = git(root, &["ls-files", "-z", "--cached", "--others", "--exclude-standard"])?;
    let mut paths: Vec<String> = raw
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .filter(|p| globs.iter().any(|g| crate::test_kinds::glob_matches(g, p)))
        .collect();
    paths.sort();
    paths.dedup();
    let mut files = Vec::new();
    for path in paths {
        let full = root.join(&path);
        if !std::fs::symlink_metadata(&full).is_ok_and(|m| m.is_file()) {
            continue;
        }
        if let Ok(bytes) = std::fs::read(&full) {
            files.push((path, bytes));
        }
    }
    Ok(files)
}

/// The finding lines of the tree `dir` in the working tree (`files`, as `working_tree` read them, read
/// once by the caller), or its summary line; the flag is true
/// for the summary line of a clean tree. The ids of the tree at `base` must still be there.
pub fn findings(
    root: &Path,
    dir: &str,
    base: Option<&str>,
    files: Result<&[(String, Vec<u8>)], String>,
    links: Option<&Links>,
) -> Result<(Vec<String>, bool), String> {
    if !root.join(dir).is_dir() {
        return Ok((vec![format!("spec: {dir}: no such folder")], false));
    }
    let files = files?;
    judge(root, dir, base, files, links)
}

/// The same as `findings` for the tree at the commit `head` (STP-69 step 11).
pub fn findings_at(
    root: &Path,
    dir: &str,
    head: &str,
    base: Option<&str>,
    open_key: &str,
) -> Result<(Vec<String>, bool), String> {
    let files = files_at(root, head, dir)?;
    if files.is_empty() {
        return Ok((vec![format!("spec: {dir}: no such folder")], false));
    }
    // A tree with no requirement has no links: the tickets and the test files are not read.
    if !has_requirement(&files, dir) {
        return judge(root, dir, base, &files, None);
    }
    // The runner of the `[check]` at that commit; a malformed `[check]` there is a refusal, as `dir_at`
    // gives for `[spec]`.
    let config_text = git(root, &["show", &format!("{head}:.stapel/stapel.toml")])
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let runner = Config::runner_of(&config_text).map_err(|e| {
        format!(".stapel/stapel.toml at {}: {e}", &head[..head.len().min(7)])
    })?;
    // The ticket of the check is the open ticket at that commit. A ticket closed at that commit, or
    // whose state or text cannot be read there, gives no criteria text: the verified and mark rules
    // still apply.
    let tickets = ".stapel/tickets";
    let state_closed = |name: &str| -> Option<bool> {
        let bytes = git(root, &["show", &format!("{head}:{tickets}/{name}/state.json")]).ok()?;
        let text = String::from_utf8(bytes).ok()?;
        match stapel_core::state::parse(&text, name) {
            stapel_core::state::Loaded::State(state) => Some(state.closed.is_some()),
            _ => None,
        }
    };
    let text_of = |name: &str| -> Option<String> {
        let bytes = git(root, &["show", &format!("{head}:{tickets}/{name}/ticket.md")]).ok()?;
        String::from_utf8(bytes).ok()
    };
    // A state or a text that cannot be read at the commit gives the same empty text as a closed ticket.
    let key = open_key;
    let ticket_text = match state_closed(key) {
        Some(false) => text_of(key),
        _ => None,
    };
    let mut texts = Vec::new();
    if let Some(text) = &ticket_text {
        texts.push(text.clone());
    }
    let ticket_text = ticket_text.unwrap_or_default();
    let listing = git(root, &["ls-tree", "-z", "--name-only", head, &format!("{tickets}/")])
        .unwrap_or_default();
    for entry in listing.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let entry = String::from_utf8_lossy(entry).into_owned();
        let Some(name) = entry.rsplit('/').next() else {
            continue;
        };
        if state_closed(name) == Some(true) {
            texts.extend(text_of(name));
        }
    }
    let tree_files = crate::lint::tree_files(root, head)?;
    let linked = linked_set(&texts, &mut |n| {
        crate::lint::exists(root, head, &tree_files, n)
    });
    // The runner data of the commit: `<runner>.toml` of the `[check]` runner at that commit.
    let data_path = stapel_core::runners::for_name(&runner).mark_file();
    let data_text = git(root, &["show", &format!("{head}:{data_path}")])
        .ok()
        .map(|b| String::from_utf8(b).map_err(|e| e.to_string()));
    let read_files = |globs: &[String]| test_files_at(root, head, globs);
    let marks = data_text.map(|t| Marks {
        data_path: &data_path,
        data: t.and_then(|t| spec_links::parse(&t)),
        files: &read_files,
    });
    let ticket_path = format!("{tickets}/{key}/ticket.md");
    // The title of the description section at that commit; the default title when the config has none.
    let description_title = Config::parse(&config_text)
        .ok()
        .and_then(|c| c.section("description").map(|d| d.title.clone()))
        .unwrap_or_else(|| "Description".to_string());
    let links = Links {
        ticket_path: &ticket_path,
        ticket_text: &ticket_text,
        description_title: &description_title,
        linked: &linked,
        marks,
    };
    judge(root, dir, base, &files, Some(&links))
}

/// The link findings of the criteria table of the open ticket: only for a tree with a requirement.
fn link_findings(tree: &spec_tree::Tree, links: &Links) -> Result<Vec<spec_tree::Finding>, String> {
    if !tree.capabilities.iter().any(|c| !c.requirements.is_empty()) {
        return Ok(Vec::new());
    }
    let mut linked = links.linked.clone();
    let mut mark_findings = Vec::new();
    // The open ticket's Delta: its ADDED ids are known and its REMOVED ids are removed by the ticket
    // (STP-72 AC-19). The key is the folder of the ticket path.
    let (added, removed) = stapel_core::spec_delta::link_ids(links.ticket_text, links.description_title);
    let ticket_key = links
        .ticket_path
        .strip_suffix("/ticket.md")
        .and_then(|p| p.rsplit('/').next())
        .unwrap_or("");
    let tree_known = tree.known();
    let is_known = |id: &str| {
        !removed.iter().any(|r| r == id)
            && (added.iter().any(|a| a == id) || tree_known.contains(id))
    };
    let removed_key = |id: &str| -> Option<String> {
        if removed.iter().any(|r| r == id) {
            Some(ticket_key.to_string())
        } else {
            tree.removed_key(id).map(str::to_string)
        }
    };
    if let Some(marks) = &links.marks {
        let data = marks
            .data
            .as_ref()
            .map_err(|e| format!("test marks: {}: {e}", marks.data_path))?;
        for (path, bytes) in (marks.files)(&data.files)? {
            let Ok(text) = String::from_utf8(bytes) else {
                continue;
            };
            for mark in spec_links::marks(&text, data) {
                let finding = |message: String| spec_tree::Finding {
                    path: path.clone(),
                    line: Some(mark.line),
                    message,
                };
                let Ok(ids) = &mark.ids else {
                    mark_findings.push(finding("bad mark".to_string()));
                    continue;
                };
                for id in ids {
                    if is_known(id) {
                        continue;
                    }
                    mark_findings.push(finding(match removed_key(id) {
                        Some(key) => format!("mark names requirement {id} removed in {key}"),
                        None => format!("mark names unknown requirement {id}"),
                    }));
                }
                if mark.test.is_none() {
                    mark_findings.push(finding("mark stands above no test".to_string()));
                } else {
                    linked.extend(ids.iter().cloned());
                }
            }
        }
    }
    let criteria = spec_links::criteria(links.ticket_text);
    let finding = |line: usize, message: String| spec_tree::Finding {
        path: links.ticket_path.to_string(),
        line: Some(line),
        message,
    };
    let mut out = mark_findings;
    for line in criteria.no_req_headers {
        out.push(finding(line, "criteria table has no Req column".to_string()));
    }
    let none_lines = spec_links::none_lines(links.ticket_text);
    for row in criteria.rows {
        match row.req {
            ReqCell::Ids(ids) => {
                for id in ids {
                    if is_known(&id) {
                        continue;
                    }
                    let message = match removed_key(&id) {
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
            if req.mark == spec_tree::Mark::Verified && !linked.contains(&req.id) {
                out.push(spec_tree::Finding {
                    path: cap.path.clone(),
                    line: Some(req.line),
                    message: format!("requirement {} is verified but no test links to it", req.id),
                });
            }
        }
    }
    Ok(out)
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
        let found = link_findings(&tree, links)?;
        tree.findings.extend(found);
    }
    let lines = spec_tree::lines(&tree.findings);
    if lines.is_empty() {
        return Ok((vec![spec_tree::summary(dir, &tree)], true));
    }
    Ok((lines, false))
}
