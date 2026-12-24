//! `stapel index --precise` (STP-68 AC-4): runs the SCIP indexer of each language of `[precise]` in
//! the top folder under one cargo slot and stores its index with the commit of `HEAD` in
//! `.stapel/index/precise/`.

use crate::fail::Fail;
use std::path::Path;
use std::process::{Command, Stdio};

/// The languages in the order of their runs.
const LANGUAGES: [&str; 2] = ["rust", "typescript"];

/// The full commit id of `HEAD` in `top`.
fn head(top: &Path) -> Result<String, Fail> {
    let out = Command::new("git")
        .args(["rev-parse", "--verify", "-q", "HEAD^{commit}"])
        .current_dir(top)
        .output()
        .map_err(|e| Fail::failed(format!("git did not start: {e}")))?;
    let id = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !out.status.success() || id.is_empty() {
        return Err(Fail::failed("precise: no commit"));
    }
    Ok(id)
}

/// Runs the indexer of `language` and stores its index; returns the counts line.
fn run_one(top: &Path, store: &Path, language: &str, command: &str, commit: &str) -> Result<String, String> {
    let new = store.join(format!("{language}.scip.new"));
    for name in [format!("{language}.scip.new"), format!("{language}.scip"), format!("{language}.commit")] {
        stapel_core::safe_write::check(top, &store.join(name))?;
    }
    let _ = std::fs::remove_file(&new);
    let output = new.to_string_lossy().into_owned();
    let words: Vec<String> = command
        .split_whitespace()
        .map(|w| w.replace("{output}", &output))
        .collect();
    let stderr = crate::out::stderr_duplicate()
        .map_err(|e| format!("precise {language}: cannot reach stderr: {e}"))?;
    let status = Command::new(&words[0])
        .args(&words[1..])
        .current_dir(top)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stderr))
        .status()
        .map_err(|e| format!("precise {language}: cannot start: {e}"))?;
    if !status.success() {
        let _ = std::fs::remove_file(&new);
        return Err(match status.code() {
            Some(code) => format!("precise {language}: exited with code {code}"),
            None => format!("precise {language}: exited with code -1 ({status})"),
        });
    }
    let bytes = std::fs::read(&new).map_err(|_| format!("precise {language}: no index written"))?;
    let precise = match stapel_index::scip::read(&bytes) {
        Ok(p) => p,
        Err(cause) => {
            let _ = std::fs::remove_file(&new);
            return Err(format!("precise {language}: {cause}"));
        }
    };
    let documents = precise.documents.len();
    let occurrences: usize = precise.documents.iter().map(|d| d.occurrences.len()).sum();
    let commit_file = store.join(format!("{language}.commit"));
    let _ = std::fs::remove_file(&commit_file);
    std::fs::rename(&new, store.join(format!("{language}.scip")))
        .map_err(|e| format!("precise {language}: cannot store the index: {e}"))?;
    std::fs::write(&commit_file, format!("{commit}\n"))
        .map_err(|e| format!("precise {language}: cannot store the commit: {e}"))?;
    Ok(format!(
        "precise {language}: {}, {documents} documents, {occurrences} occurrences",
        &commit[..12.min(commit.len())]
    ))
}

/// One stored index with its commit and the files that changed since that commit.
pub struct Stored {
    language: &'static str,
    commit: String,
    precise: stapel_index::scip::Precise,
    /// Every file counts as changed: the commit object is missing.
    all_changed: bool,
    changed: std::collections::BTreeSet<String>,
}

/// The paths that `git` prints with `-z` for `args` in `top`.
fn git_paths(top: &Path, args: &[&str]) -> Option<Vec<String>> {
    let out = Command::new("git").args(args).current_dir(top).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(
        out.stdout
            .split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| String::from_utf8_lossy(p).into_owned())
            .collect(),
    )
}

/// The stored index of `language`, when its files are usable.
/// Nothing is stored for a language with neither file; any other failure is a cause for a warning.
fn load_one(top: &Path, store: &Path, language: &'static str) -> Result<Option<Stored>, String> {
    let scip = store.join(format!("{language}.scip"));
    let commit_file = store.join(format!("{language}.commit"));
    if !scip.exists() && !commit_file.exists() {
        return Ok(None);
    }
    let bytes = std::fs::read(&scip).map_err(|e| format!("{language}.scip: {e}"))?;
    let precise = stapel_index::scip::read(&bytes).map_err(|e| format!("{language}.scip: {e}"))?;
    let text = std::fs::read_to_string(&commit_file).map_err(|e| format!("{language}.commit: {e}"))?;
    let commit = text.strip_suffix('\n').unwrap_or("");
    let hex = commit.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !(commit.len() == 40 || commit.len() == 64) || !hex {
        return Err(format!("{language}.commit is not a commit id"));
    }
    load_changed(top, language, commit, precise)
        .ok_or_else(|| "git could not list the changed files".to_string())
        .map(Some)
}

/// The stored index with the files that changed since `commit`.
fn load_changed(
    top: &Path,
    language: &'static str,
    commit: &str,
    precise: stapel_index::scip::Precise,
) -> Option<Stored> {
    let known = Command::new("git")
        .args(["cat-file", "-e", &format!("{commit}^{{commit}}")])
        .current_dir(top)
        .output()
        .is_ok_and(|o| o.status.success());
    let mut changed = std::collections::BTreeSet::new();
    if known {
        changed.extend(git_paths(top, &["diff", "-z", "--name-only", "--no-renames", commit, "--"])?);
        changed.extend(git_paths(top, &["ls-files", "-z", "--others", "--exclude-standard"])?);
    } else {
        changed.extend(git_paths(top, &["ls-files", "-z", "--cached", "--others", "--exclude-standard"])?);
    }
    Some(Stored {
        language,
        commit: commit.to_string(),
        precise,
        all_changed: !known,
        changed,
    })
}

/// The answer of `stapel q refs` from the stored indexes: the `precise:` lines and, per precise file, the
/// lines of the references; the paths of imprecise files are not in it.
pub struct Refs {
    pub headers: Vec<String>,
    pub files: std::collections::BTreeMap<String, Vec<usize>>,
}

/// The usable stored indexes of `top`; a store that cannot be used is a warning.
pub fn load_all(top: &Path) -> Vec<Stored> {
    let store = top.join(".stapel/index/precise");
    let mut stored: Vec<Stored> = Vec::new();
    for language in LANGUAGES {
        match load_one(top, &store, language) {
            Ok(Some(s)) => stored.push(s),
            Ok(None) => {}
            Err(cause) => warn!("warning: precise {language}: not used: {cause}"),
        }
    }
    stored
}

/// The precise dependents of the files `set` through the symbols of `stored` (STP-68 AC-11): the precise
/// files that reference a symbol defined in a file of `set` or in a file found so, in path order, never a
/// file of `set`. The definitions of a file come from the index even when the file is changed.
pub fn dependents(top: &Path, stored: &[Stored], set: &std::collections::BTreeSet<String>) -> Vec<String> {
    let mut found: std::collections::BTreeSet<String> = set.clone();
    let mut dependents: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    loop {
        let symbols: std::collections::BTreeSet<&str> = stored
            .iter()
            .flat_map(|s| &s.precise.documents)
            .filter(|d| found.contains(&d.path))
            .flat_map(|d| &d.occurrences)
            .filter(|o| o.definition && !o.symbol.starts_with("local ") && !o.symbol.ends_with('/'))
            .map(|o| o.symbol.as_str())
            .collect();
        let mut added = false;
        for s in stored {
            for d in &s.precise.documents {
                if found.contains(&d.path)
                    || s.all_changed
                    || s.changed.contains(&d.path)
                    || !top.join(&d.path).is_file()
                    || !d.occurrences.iter().any(|o| !o.definition && symbols.contains(o.symbol.as_str()))
                {
                    continue;
                }
                found.insert(d.path.clone());
                dependents.insert(d.path.clone());
                added = true;
            }
        }
        if !added {
            return dependents.into_iter().collect();
        }
    }
}

/// The imprecise dependents of the files `set` (STP-68 AC-12), in path order: the structural dependents
/// `structural` that no stored index holds unchanged, and the changed files of an index that reference a
/// symbol defined in `set` or in a precise dependent `precise`. Never a file of `set`.
pub fn imprecise_dependents(
    top: &Path,
    stored: &[Stored],
    set: &std::collections::BTreeSet<String>,
    precise: &[String],
    structural: &[String],
) -> Vec<String> {
    let current = |s: &Stored, path: &str| !s.all_changed && !s.changed.contains(path);
    let mut found: std::collections::BTreeSet<&str> = set.iter().map(|p| p.as_str()).collect();
    found.extend(precise.iter().map(|p| p.as_str()));
    let mut out: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for path in structural {
        let held = stored
            .iter()
            .any(|s| current(s, path) && s.precise.documents.iter().any(|d| &d.path == path));
        if !held && !set.contains(path) {
            out.insert(path.clone());
            found.insert(path.as_str());
        }
    }
    // Walk on through the changed files of an index: their definitions come from the index, and the
    // files behind them are imprecise too, even when unchanged.
    loop {
        let symbols: std::collections::BTreeSet<&str> = stored
            .iter()
            .flat_map(|s| &s.precise.documents)
            .filter(|d| found.contains(d.path.as_str()))
            .flat_map(|d| &d.occurrences)
            .filter(|o| o.definition && !o.symbol.starts_with("local ") && !o.symbol.ends_with('/'))
            .map(|o| o.symbol.as_str())
            .collect();
        let mut added: Vec<&str> = Vec::new();
        for s in stored {
            for d in &s.precise.documents {
                if !found.contains(d.path.as_str())
                    && top.join(&d.path).is_file()
                    && d.occurrences.iter().any(|o| !o.definition && symbols.contains(o.symbol.as_str()))
                {
                    added.push(d.path.as_str());
                }
            }
        }
        if added.is_empty() {
            break;
        }
        for p in added {
            found.insert(p);
            out.insert(p.to_string());
        }
    }
    out.into_iter().collect()
}

/// The precise answer for `name`, or none when no index is stored or no definition has that name.
pub fn refs(top: &Path, name: &str) -> Option<Refs> {
    let stored = load_all(top);
    if stored.is_empty() {
        return None;
    }
    let known = stored.iter().any(|s| {
        s.precise
            .documents
            .iter()
            .any(|d| d.occurrences.iter().any(|o| o.definition && o.name.as_deref() == Some(name)))
    });
    if !known {
        warn!("warning: precise: no definition named {name}");
    }
    let mut headers = Vec::new();
    let mut files: std::collections::BTreeMap<String, Vec<usize>> = std::collections::BTreeMap::new();
    for s in &stored {
        headers.push(format!(
            "precise: {} at {}, {} changed files",
            s.language,
            &s.commit[..12],
            s.changed.len()
        ));
        let symbols: std::collections::BTreeSet<&str> = s
            .precise
            .documents
            .iter()
            .flat_map(|d| &d.occurrences)
            .filter(|o| o.definition && o.name.as_deref() == Some(name))
            .map(|o| o.symbol.as_str())
            .collect();
        for d in &s.precise.documents {
            if !known
                || files.contains_key(&d.path)
                || s.all_changed
                || s.changed.contains(&d.path)
                || !top.join(&d.path).is_file()
            {
                continue;
            }
            let mut lines: Vec<usize> = d
                .occurrences
                .iter()
                .filter(|o| !o.definition && symbols.contains(o.symbol.as_str()))
                .map(|o| o.line as usize)
                .collect();
            lines.sort();
            lines.dedup();
            files.insert(d.path.clone(), lines);
        }
    }
    Some(Refs { headers, files })
}

/// `stapel index --precise`.
pub fn run(top: &Path) -> Result<(), Fail> {
    crate::pyramid::require_trust(top, &["precise."])?;
    let config = crate::repo::load(top)?;
    let Some(table) = config.precise.as_ref().filter(|t| !t.is_empty()) else {
        return Err(Fail::failed("precise: no [precise] table in .stapel/stapel.toml"));
    };
    let commit = head(top)?;
    let store = top.join(".stapel/index/precise");
    stapel_core::safe_write::check(top, &store.join("x")).map_err(Fail::failed)?;
    std::fs::create_dir_all(&store)
        .map_err(|e| Fail::failed(format!("cannot make {}: {e}", store.display())))?;
    let lock = crate::cargo::take("stapel index --precise")?;
    let mut failures: Vec<String> = Vec::new();
    for language in LANGUAGES {
        let Some(command) = table.get(language).and_then(|v| v.as_str()) else {
            continue;
        };
        match run_one(top, &store, language, command, &commit) {
            Ok(line) => say!("{line}"),
            Err(message) => failures.push(message),
        }
    }
    drop(lock);
    match failures.len() {
        0 => Ok(()),
        _ => Err(Fail::failed(failures.join("\nstapel: "))),
    }
}
