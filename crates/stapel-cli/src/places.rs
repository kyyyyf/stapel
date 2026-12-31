//! `stapel places KEY PATH...`: writes the places a ticket changes and their blast radius into the Frame of
//! `ticket.md`, between two marker lines (STP-60).

use crate::fail::Fail;
use crate::places_block::{BEGIN, END, place};
use crate::repo;
use std::path::Path;
use stapel_core::tickets::{Status, resolve};

/// The places from `paths`: each as a path relative to the top of the tree, in the order given, with the
/// empty and `.` parts removed and repeats dropped. A PATH is read from the current folder.
fn places_of(top: &Path, paths: &[String]) -> Result<Vec<String>, Fail> {
    let top = std::fs::canonicalize(top).map_err(|e| Fail::failed(e.to_string()))?;
    let cwd = std::env::current_dir()
        .and_then(std::fs::canonicalize)
        .map_err(|e| Fail::failed(e.to_string()))?;
    let base: Vec<String> = match cwd.strip_prefix(&top) {
        Ok(rel) => rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect(),
        Err(_) => Vec::new(),
    };
    let mut places: Vec<String> = Vec::new();
    for path in paths {
        if path.chars().any(char::is_control) {
            return Err(Fail::refused(format!(
                "path {path:?} holds a control character"
            )));
        }
        if path.starts_with('/') {
            return Err(Fail::refused(format!("path {path} is absolute")));
        }
        if path.split('/').any(|p| p == "..") {
            return Err(Fail::refused(format!("path {path} has a '..' part")));
        }
        if path.split('/').all(|p| p.is_empty() || p == ".") {
            return Err(Fail::refused(format!("path {path:?} is '.' or empty")));
        }
        let mut parts = base.clone();
        parts.extend(path.split('/').filter(|p| !p.is_empty() && *p != ".").map(str::to_string));
        let place = parts.join("/");
        if top.join(&place).is_dir() {
            return Err(Fail::refused(format!("path {path} names a folder")));
        }
        if !places.contains(&place) {
            places.push(place);
        }
    }
    Ok(places)
}

/// The block text: the lines from the begin marker to the end marker.
fn block_of(top: &Path, places: &[String], limit: usize, loud: bool) -> String {
    let new = places.iter().filter(|p| !top.join(p).exists()).count();
    let existing_paths: Vec<String> = places
        .iter()
        .filter(|p| top.join(p).exists())
        .cloned()
        .collect();
    let radius = crate::index::radius(top, &existing_paths);
    let mut text = format!(
        "{BEGIN}\n- places: {} indexed, {} unknown, {} new, {} not indexed\n",
        radius.indexed,
        radius.unknown,
        new,
        radius.not_indexed
    );
    for p in places {
        let kind = if top.join(p).exists() { "place" } else { "new" };
        text.push_str(&format!("- {kind}: {p}\n"));
    }
    let plain = |reason: &str| reason.replace('\n', "; ");
    if let Some(reason) = &radius.unavailable {
        let reason = plain(reason);
        if loud {
            warn!("stapel: places: radius unknown: {reason}");
        }
        text.push_str(&format!("- radius unknown: {reason}\n{END}\n"));
        return text;
    }
    if let Some(reason) = &radius.reason {
        let reason = plain(reason);
        if loud {
            warn!(
                "stapel: places: radius unknown for {} paths: {reason}",
                radius.unknown
            );
        }
        text.push_str(&format!(
            "- radius unknown for {} paths: {reason}\n",
            radius.unknown
        ));
    }
    if radius.indexed == 0 {
        text.push_str("- no place is indexed\n");
    } else if radius.lines.is_empty() {
        text.push_str("- nothing depends on the places\n");
    } else {
        let [d, u, t, s] = radius.kinds;
        text.push_str(&format!(
            "- radius: {d} dependent, {u} unit, {t} test, {s} system\n\n```\n"
        ));
        let (dependents, tests) = radius.lines.split_at(d);
        for line in tests.iter().chain(dependents).take(limit) {
            text.push_str(line);
            text.push('\n');
        }
        text.push_str("```\n");
        let total = radius.lines.len();
        if total > limit {
            text.push_str(&format!("- left out: {} of {total} lines\n", total - limit));
        }
    }
    text.push_str(END);
    text.push('\n');
    text
}

/// The warning `stapel lint` prints for the block of `text`: none when the ticket has no block or the block
/// equals a new computation of its places; the stale warning when it differs; the unreadable warning when
/// its markers are broken or it holds no place line.
pub fn lint_warning(top: &Path, radius_lines: usize, text: &str) -> Option<String> {
    if !crate::places_block::has_marker_line(text) {
        return None;
    }
    let unreadable = |cause: &str| {
        Some(format!(
            "stapel: lint: the places block cannot be read: {cause}"
        ))
    };
    if let Err(cause) = crate::places_block::check_markers(text) {
        return unreadable(&cause);
    }
    let (from, to) = crate::places_block::block_range(text)?;
    let block = text[from..to].replace("\r\n", "\n");
    let block = block.as_str();
    let places: Vec<String> = block
        .lines()
        .filter_map(|l| {
            l.strip_prefix("- place: ")
                .or_else(|| l.strip_prefix("- new: "))
        })
        .map(str::to_string)
        .collect();
    if places.is_empty() {
        return unreadable("it holds no place line");
    }
    // A block at the end of the file may have no newline after the end marker.
    let computed = block_of(top, &places, radius_lines, false);
    let last_newline = |s: &str| s.strip_suffix('\n').map(str::len);
    let same = computed[..last_newline(&computed).unwrap_or(computed.len())]
        == block[..last_newline(block).unwrap_or(block.len())];
    if same {
        None
    } else {
        Some(
            "stapel: lint: the places block differs from the index; run stapel places again"
                .to_string(),
        )
    }
}

/// Write the places a ticket changes and their blast radius into the Frame.
#[derive(clap::Args)]
pub struct Args {
    /// The ticket key.
    key: String,
    /// The paths the ticket changes, from the current folder; a path that starts with `-` needs `--`.
    #[arg(required = true, value_name = "PATH")]
    paths: Vec<String>,
}

/// Runs `stapel places`; a plain error text exits 1 through `fail::finish`.
pub fn command(args: Args) -> std::process::ExitCode {
    let Args { key, paths } = args;
    crate::fail::finish(run(&key, &paths))
}

pub fn run(key: &str, paths: &[String]) -> Result<(), Fail> {
    let (root, config) = repo::open().map_err(Fail::failed)?;
    let ticket = resolve(&root, Some(key)).map_err(Fail::refused)?;
    stapel_core::tickets::match_branch(&root, Some(key)).map_err(Fail::refused)?;
    match &ticket.status {
        Status::Open(_) => {}
        Status::Closed(_) => {
            return Err(Fail::refused(format!("ticket {} is closed", ticket.key)));
        }
        Status::Legacy(_) => {
            return Err(Fail::refused(format!(
                "ticket {} is in the STP-1 format",
                ticket.key
            )));
        }
        Status::Unreadable(reason) => return Err(Fail::refused(reason.clone())),
    }
    let file = ticket.dir.join("ticket.md");
    let text = std::fs::read_to_string(&file)
        .map_err(|e| Fail::failed(format!("cannot read {}: {e}", file.display())))?;
    if crate::places_block::frame_range(&text).is_none() {
        return Err(Fail::refused(format!("ticket {} has no Frame", ticket.key)));
    }
    crate::places_block::check_markers(&text).map_err(Fail::refused)?;
    let places = places_of(&root, paths)?;
    let block = block_of(&root, &places, config.radius_lines(), true);
    let Some(new_text) = place(&text, &block) else {
        return Err(Fail::refused(format!("ticket {} has no Frame", ticket.key)));
    };
    stapel_core::safe_write::write(&root, &file, new_text).map_err(Fail::failed)?;
    let shown = file.strip_prefix(&root).unwrap_or(&file);
    say!(
        "places: {} places written to {}",
        places.len(),
        shown.display()
    );
    Ok(())
}
