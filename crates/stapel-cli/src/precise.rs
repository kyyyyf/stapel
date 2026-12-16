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
        return Err(Fail::failed("no commit: the precise index names the commit of HEAD"));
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
        .map_err(|e| format!("precise {language}: {} did not start: {e}", words[0]))?;
    if !status.success() {
        let _ = std::fs::remove_file(&new);
        return Err(format!("precise {language}: the indexer failed: {status}"));
    }
    let bytes = std::fs::read(&new)
        .map_err(|_| format!("precise {language}: the indexer wrote no index to {}", new.display()))?;
    let precise = match stapel_index::scip::read(&bytes) {
        Ok(p) => p,
        Err(cause) => {
            let _ = std::fs::remove_file(&new);
            return Err(format!("precise {language}: the indexer wrote no SCIP index: {cause}"));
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

/// `stapel index --precise`.
pub fn run(top: &Path) -> Result<(), Fail> {
    let config = crate::repo::load(top)?;
    let Some(table) = config.precise.as_ref().filter(|t| !t.is_empty()) else {
        return Err(Fail::failed(
            "no [precise] table in .stapel/stapel.toml: name an indexer command per language",
        ));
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
