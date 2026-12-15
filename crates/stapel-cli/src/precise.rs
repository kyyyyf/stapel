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
            return Err(format!("precise {language}: not a SCIP index: {cause}"));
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
struct Stored {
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
fn load_one(top: &Path, store: &Path, language: &'static str) -> Option<Stored> {
    let bytes = std::fs::read(store.join(format!("{language}.scip"))).ok()?;
    let precise = stapel_index::scip::read(&bytes).ok()?;
    let text = std::fs::read_to_string(store.join(format!("{language}.commit"))).ok()?;
    let commit = text.strip_suffix('\n')?;
    let hex = commit.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !(commit.len() == 40 || commit.len() == 64) || !hex {
        return None;
    }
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

/// The precise answer for `name`, or none when no index is stored or no definition has that name.
pub fn refs(top: &Path, name: &str) -> Option<Refs> {
    let store = top.join(".stapel/index/precise");
    let stored: Vec<Stored> = LANGUAGES.iter().filter_map(|l| load_one(top, &store, l)).collect();
    let known = stored.iter().any(|s| {
        s.precise
            .documents
            .iter()
            .any(|d| d.occurrences.iter().any(|o| o.definition && o.name.as_deref() == Some(name)))
    });
    if !known {
        return None;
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
            if files.contains_key(&d.path)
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
    let config = crate::repo::load(top)?;
    let Some(table) = config.precise.as_ref().filter(|t| !t.is_empty()) else {
        return Err(Fail::failed("precise: no [precise] table in .stapel/stapel.toml"));
    };
    let commit = head(top)?;
    let store = top.join(".stapel/index/precise");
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
