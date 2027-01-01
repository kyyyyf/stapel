//! `stapel depends [KEY]` (STP-27 AC-20): the pack of the dependency review of a ticket against
//! each earlier parallel ticket. The agent `stapel-depends` reads only; the pack holds what it needs:
//! the Frame, criteria, Plan and named files of both tickets and the earlier ticket's diff against
//! the base branch. Writes only under `.stapel/scratch/depends/`.

use crate::fail::Fail;
use crate::repo;
use stapel_core::brief::frame_of;
use stapel_core::depends::{Pair, drop_dot, earlier_pairs, is_directory, named_files};
use stapel_core::review::criteria;
use stapel_core::ticket::{Lookup, Section, find, parse, read};
use stapel_core::tickets::{Status, Ticket, match_branch, resolve};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The most bytes of one named file in a pack.
const FILE_LIMIT: u64 = 64 * 1024;

/// Write the dependency review pack of a ticket against each earlier parallel ticket.
#[derive(clap::Args)]
pub struct Args {
    /// The ticket key; without it, the branch ticket.
    key: Option<String>,
}

/// Runs `stapel depends`; a plain error text exits 1 through `fail::finish`.
pub fn command(args: Args) -> std::process::ExitCode {
    let Args { key } = args;
    crate::fail::finish(run(key.as_deref()))
}

pub fn run(key: Option<&str>) -> Result<(), Fail> {
    let (root, _config) = repo::open().map_err(Fail::failed)?;
    match_branch(&root, key).map_err(Fail::refused)?;
    let own = resolve(&root, key).map_err(Fail::refused)?;
    match &own.status {
        Status::Open(_) => {}
        Status::Closed(_) => {
            return Err(Fail::refused(format!(
                "ticket {} is closed; it has no dependency review",
                own.key
            )));
        }
        Status::Legacy(_) => {
            return Err(Fail::failed(format!(
                "ticket {} is in the STP-1 format; it has no dependency review",
                own.key
            )));
        }
        Status::Unreadable(reason) => return Err(Fail::failed(reason.clone())),
    }
    let pairs = earlier_pairs(&root, &own);
    if pairs.is_empty() {
        return Err(Fail::refused(format!(
            "{} has no earlier parallel ticket",
            own.key
        )));
    }
    let open = stapel_core::depends::pending_for(&root, &own);
    for pair in &pairs {
        let relative = format!(".stapel/scratch/depends/{}-{}", own.key, pair.earlier.key);
        // A Round that has a record gets the pack and nothing more.
        let verdict = if open.iter().any(|p| p.round == pair.round) {
            judge(&root, &own, pair)?
        } else {
            Verdict::Agent(None)
        };
        if let Verdict::Disjoint = verdict {
            say!("round: {}", pair.round);
            record(&root, &own, pair)?;
            say!("recorded: no dependency found (no common file, no common blast radius)");
            continue;
        }
        write_pack(&root, &own, pair, &relative)?;
        say!("pack: {relative}/pack.md");
        say!("round: {}", pair.round);
        if let Verdict::Agent(Some(reason)) = verdict {
            say!("agent: {reason}");
        }
    }
    Ok(())
}

/// What the Areas of a pair say.
enum Verdict {
    /// No common file and no common blast radius: `stapel` records `no dependency found`.
    Disjoint,
    /// The agent reviews the pair; the reason, none when the Round has a record already.
    Agent(Option<String>),
}

/// The LOW record `no dependency found` of the Round of `pair`, written through the checks and the
/// writer of `stapel findings import`, with the importer `stapel`.
fn record(root: &Path, own: &Ticket, pair: &Pair) -> Result<(), Fail> {
    let line = serde_json::json!({
        "id": format!("D-{}", pair.round),
        "ticket": own.key,
        "stage": "dependency",
        "round": pair.round,
        "role": "depends",
        "severity": "LOW",
        "promise": "inside",
        "claim": "no dependency found",
        "catchable_at": "spec",
        "fate": "no-change",
    })
    .to_string();
    let ticket = stapel_core::records::journal_ticket(root, Some(&own.key)).map_err(Fail::refused)?;
    let plan = stapel_core::records::plan_findings_text(
        root,
        ticket,
        "stapel depends",
        &line,
        stapel_core::records::STAPEL_IMPORTER,
    )
    .map_err(Fail::refused)?;
    crate::findings::append(root, &plan)
}

/// One Plan step: its label (`step 5`), the Named files, and the words in backticks that are in order.
struct Step {
    label: String,
    files: Vec<String>,
    /// Each backtick word that is a folder or a bare file name, in Plan order.
    words: Vec<String>,
}

/// A ticket for the judgment: its key, its Plan steps and its Named files.
struct Side {
    key: String,
    steps: Vec<Step>,
    named: Vec<String>,
}

fn side(ticket: &Ticket) -> Result<Side, Fail> {
    read(&ticket.dir.join("ticket.md")).map_err(Fail::failed)?;
    let plan = ticket.plan_body_at_head().unwrap_or_default();
    let plan = plan.as_str();
    let mut blocks: Vec<(String, String)> = Vec::new();
    for line in plan.lines() {
        if let Some(label) = stapel_core::next::step_label(line) {
            blocks.push((label, String::new()));
        }
        if let Some((_, block)) = blocks.last_mut() {
            block.push_str(line);
            block.push('\n');
        }
    }
    let steps = blocks
        .into_iter()
        .map(|(label, block)| {
            let words = block
                .split('`')
                .enumerate()
                .filter(|(i, _)| i % 2 == 1)
                .map(|(_, span)| drop_dot(span))
                .filter(|word| folder(word) || named_files(&format!("`{word}`")).len() == 1)
                .collect();
            Step {
                label,
                files: named_files(&block),
                words,
            }
        })
        .collect();
    Ok(Side {
        key: ticket.key.clone(),
        steps,
        named: named_files(plan),
    })
}

/// Whether the backtick word `span` is a folder: a path with a final `/` and no other fault.
fn folder(span: &str) -> bool {
    let Some(inner) = span.strip_suffix('/') else {
        return false;
    };
    !inner.is_empty()
        && !span.contains(char::is_whitespace)
        && !span.contains(':')
        && !span.starts_with('/')
        && !inner.split('/').any(|part| part == ".." || part.is_empty())
}

fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The stdout of `git args` in `root`; any failure is a failure of the command.
fn git_out(root: &Path, args: &[&str]) -> Result<Vec<u8>, Fail> {
    let out = Command::new("git")
        .args(["-c", "core.quotepath=false"])
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .map_err(|e| Fail::failed(format!("git {}: {e}", args[0])))?;
    if !out.status.success() {
        return Err(Fail::failed(format!(
            "git {} failed: {}",
            args[0],
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(out.stdout)
}

fn paths(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect()
}

/// The files that `revs` changed since the merge base, both sides of a rename, without the ticket
/// folders and the ledger.
fn changed(root: &Path, revs: &str) -> Result<Vec<String>, Fail> {
    let out = git_out(
        root,
        &["diff", "--no-renames", "--no-ext-diff", "--name-only", "-z", revs, "--"],
    )?;
    Ok(paths(&out)
        .into_iter()
        .filter(|p| !p.starts_with(".stapel/tickets/") && p != ".stapel/process-ledger.jsonl")
        .collect())
}

/// The Area of a ticket (STP-79): its Touched files and the `dependent`, `unit` and `test` files of
/// their blast radius, read in `root`. An `Err` holds the reason the index cannot answer.
fn area(
    root: &Path,
    named: &[String],
    changed: &[String],
    listing: &[String],
    everything: &std::collections::BTreeSet<String>,
) -> Result<std::collections::BTreeSet<String>, String> {
    let mut touched: std::collections::BTreeSet<String> = changed.iter().cloned().collect();
    for file in named {
        if file.contains('/') {
            touched.insert(file.clone());
            continue;
        }
        let same: Vec<&String> = listing
            .iter()
            .chain(everything.iter())
            .filter(|f| base_name(f) == file)
            .collect();
        if same.is_empty() {
            touched.insert(file.clone());
        }
        touched.extend(same.into_iter().cloned());
    }
    let list: Vec<String> = touched.iter().cloned().collect();
    let radius = crate::index::radius(root, &list);
    if let Some(reason) = radius.unavailable {
        return Err(reason);
    }
    if radius.unknown > 0 {
        return Err(radius
            .reason
            .unwrap_or_else(|| "a grammar library failed".to_string()));
    }
    touched.extend(radius.area);
    Ok(touched)
}

/// Judges the Areas of the pair: `Disjoint` when they share no file; else the agent with the first
/// reason that holds (AC-3). A git or read failure fails the command; it never gives `Disjoint`.
fn judge(root: &Path, own: &Ticket, pair: &Pair) -> Result<Verdict, Fail> {
    let base_of = |t: &Ticket| match &t.status {
        Status::Open(s) | Status::Closed(s) => s.base_branch.clone(),
        _ => None,
    };
    let Some(base) = base_of(own).or_else(|| base_of(&pair.earlier)) else {
        return Err(Fail::failed(format!(
            "state.json of {} has no base branch",
            own.key
        )));
    };
    let sides = [side(&pair.earlier)?, side(own)?];
    let agent = |reason: String| Ok(Verdict::Agent(Some(reason)));
    for s in &sides {
        if s.steps.is_empty() {
            return agent(format!("{} has no Plan step", s.key));
        }
    }
    let theirs = changed(root, &format!("refs/heads/{base}...refs/heads/{}", pair.branch))?;
    let ours = changed(root, &format!("refs/heads/{base}...HEAD"))?;
    let listing = paths(&git_out(
        root,
        &["ls-files", "-z", "--cached", "--others", "--exclude-standard"],
    )?);
    let everything: std::collections::BTreeSet<String> =
        theirs.iter().chain(ours.iter()).cloned().collect();
    let has_file = |name: &str| {
        listing
            .iter()
            .chain(everything.iter())
            .any(|f| base_name(f) == name)
    };
    // A Folder: a word with a final `/`, or a word with a `/` that is a directory in this checkout or
    // the parent of a file that one of the two branches changed.
    let is_folder = |word: &str| {
        word.ends_with('/')
            || is_directory(root, word)
            || (word.contains('/')
                && everything.iter().any(|f| {
                    f.strip_prefix(word).is_some_and(|rest| rest.starts_with('/'))
                }))
    };
    for s in &sides {
        if let Some(step) = s
            .steps
            .iter()
            .find(|st| !st.files.iter().any(|f| !is_folder(f)))
        {
            return agent(format!("{} {} names no file", s.key, step.label));
        }
    }
    for (n, s) in sides.iter().enumerate() {
        let other = &sides[1 - n];
        for step in &s.steps {
            for word in &step.words {
                let no_file = if is_folder(word) {
                    true
                } else if word.contains('/') {
                    false
                } else {
                    !has_file(word) && !other.named.iter().any(|f| f == word)
                };
                if no_file {
                    return agent(format!(
                        "{} {} names {word}, which is no file",
                        s.key, step.label
                    ));
                }
            }
        }
    }
    let first = match area(root, &sides[0].named, &theirs, &listing, &everything) {
        Ok(area) => area,
        Err(reason) => return agent(format!("the index cannot answer: {reason}")),
    };
    let second = match area(root, &sides[1].named, &ours, &listing, &everything) {
        Ok(area) => area,
        Err(reason) => return agent(format!("the index cannot answer: {reason}")),
    };
    let common: Vec<&String> = first.intersection(&second).collect();
    if common.is_empty() {
        return Ok(Verdict::Disjoint);
    }
    let shown: Vec<&str> = common.iter().take(5).map(|f| f.as_str()).collect();
    let mut line = format!("in common: {}", shown.join(", "));
    if common.len() > 5 {
        line.push_str(&format!(" and {} more", common.len() - 5));
    }
    agent(line)
}

/// The checkout of a ticket: the folder above its `.stapel/tickets/<KEY>`.
fn root_of(ticket: &Ticket) -> Option<PathBuf> {
    ticket
        .dir
        .parent()?
        .parent()?
        .parent()
        .map(Path::to_path_buf)
}

fn body<'a>(sections: &'a [Section], title: &str) -> &'a str {
    match find(sections, title) {
        Lookup::Found(body) => body,
        _ => "",
    }
}

/// `text` in a fenced block whose fence is longer than any run of backticks in it.
fn fenced(text: &str, lang: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for c in text.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let fence = "`".repeat(longest.max(2) + 1);
    format!("{fence}{lang}\n{}\n{fence}\n", text.trim_end_matches('\n'))
}

/// The text of the named file `rel` under `checkout`, cut at `FILE_LIMIT` bytes; a note when the file
/// is missing, outside the checkout or not text.
fn named_file(checkout: &Path, rel: &str) -> String {
    let path = checkout.join(rel);
    let inside = match (path.canonicalize(), checkout.canonicalize()) {
        (Ok(p), Ok(c)) => p.starts_with(c) && p.is_file(),
        _ => false,
    };
    if !inside {
        return "(no such file in this checkout)\n".to_string();
    }
    let Ok(file) = std::fs::File::open(&path) else {
        return "(cannot be read)\n".to_string();
    };
    let mut bytes = Vec::new();
    use std::io::Read;
    if file.take(FILE_LIMIT + 1).read_to_end(&mut bytes).is_err() {
        return "(cannot be read)\n".to_string();
    }
    let cut = bytes.len() as u64 > FILE_LIMIT;
    bytes.truncate(FILE_LIMIT as usize);
    let Ok(text) = String::from_utf8(bytes) else {
        return "(not UTF-8 text)\n".to_string();
    };
    let mut out = fenced(&text, "");
    if cut {
        out.push_str(&format!("(cut after {FILE_LIMIT} bytes)\n"));
    }
    out
}

/// The part of the pack that describes one ticket.
fn ticket_part(ticket: &Ticket, heading: &str) -> Result<String, Fail> {
    let text = read(&ticket.dir.join("ticket.md")).map_err(Fail::failed)?;
    let sections = parse(&text);
    let checkout = root_of(ticket);
    let plan = ticket.plan_body_at_head().unwrap_or_default();
    let mut out = format!("## {} ({heading})\n\n", ticket.key);
    if let Some(checkout) = &checkout {
        out.push_str(&format!("- checkout: {}\n\n", checkout.display()));
    }
    out.push_str(&format!(
        "### Frame\n\n{}\n\n",
        frame_of(body(&sections, "Description")).trim()
    ));
    out.push_str("### Criteria\n\n");
    let list = criteria(body(&sections, "Spec"));
    if list.is_empty() {
        out.push_str("- none\n");
    }
    for item in list {
        out.push_str(&format!("- {item}\n"));
    }
    out.push_str(&format!("\n### Plan\n\n{}\n\n### Named files\n\n", plan.trim()));
    let files = named_files(&plan);
    if files.is_empty() {
        out.push_str("- none\n\n");
    }
    for rel in files {
        let content = match &checkout {
            Some(checkout) => named_file(checkout, &rel),
            None => "(no checkout)\n".to_string(),
        };
        out.push_str(&format!("#### {rel}\n\n{content}\n"));
    }
    Ok(out)
}

/// `git diff` of the earlier ticket's branch against the base branch, from the merge base.
fn earlier_diff(root: &Path, own: &Ticket, pair: &Pair) -> Result<(String, String), Fail> {
    let base_of = |t: &Ticket| match &t.status {
        Status::Open(s) | Status::Closed(s) => s.base_branch.clone(),
        _ => None,
    };
    let Some(base) = base_of(own).or_else(|| base_of(&pair.earlier)) else {
        return Err(Fail::failed(format!(
            "state.json of {} has no base branch",
            own.key
        )));
    };
    let range = format!("refs/heads/{base}...refs/heads/{}", pair.branch);
    let out = Command::new("git")
        .args(["-c", "core.quotepath=false", "diff"])
        .args([
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--find-renames",
            "--src-prefix=a/",
            "--dst-prefix=b/",
        ])
        .arg(&range)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .map_err(|e| Fail::failed(format!("git diff: {e}")))?;
    if !out.status.success() {
        return Err(Fail::failed(format!(
            "git diff failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok((base, String::from_utf8_lossy(&out.stdout).into_owned()))
}

/// Writes `pack.md` of the pair into `relative` under `root`.
fn write_pack(root: &Path, own: &Ticket, pair: &Pair, relative: &str) -> Result<(), Fail> {
    let (base, diff) = earlier_diff(root, own, pair)?;
    let mut pack = format!(
        "# Dependency pack {later} after {earlier}\n\n- later: {later}\n- earlier: {earlier}\n\
         - round: {round}\n- base branch: {base}\n- earlier branch: {branch}\n\n\
         Find what {later} needs from {earlier} or what the two change together: a shared file, \
         a changed signature, a changed rule, an order of merges. Return the records of stage \
         `dependency`, role `depends`; a HIGH or MEDIUM record names `waits` as `spec` (the \
         later spec waits until the earlier Spec is confirmed), `code` (a step of the later \
         ticket needs the merged code of the earlier one) or `merge` (only a conflict of text; \
         it warns and stops nothing), and `steps`, the labels of the later Plan that it \
         concerns, each once, with each later step that needs a stopped step; leave `steps` out \
         when the whole ticket depends. With none, return one LOW record with the claim `no dependency found`.\n\n",
        later = own.key,
        earlier = pair.earlier.key,
        round = pair.round,
        branch = pair.branch,
    );
    pack.push_str(&ticket_part(&pair.earlier, "earlier")?);
    pack.push('\n');
    pack.push_str(&ticket_part(own, "later")?);
    pack.push_str(&format!(
        "\n## Diff of {} against {base}\n\n{}",
        pair.earlier.key,
        if diff.trim().is_empty() {
            "(no change)\n".to_string()
        } else {
            fenced(&diff, "diff")
        }
    ));

    let scratch = root.join(".stapel/scratch/depends");
    let folder = root.join(relative);
    // A link on the way is a refusal (STP-80 AC-22).
    let fail = |message: String| {
        if message.ends_with(" is a symbolic link") {
            Fail::refused(message)
        } else {
            Fail::failed(message)
        }
    };
    stapel_core::safe_write::create_dir_all(root, &folder).map_err(fail)?;
    // One ignore file for every pack, so a pack never makes the tree dirty; `.ignore` lets search
    // tools read the packs.
    for (name, text) in [(".gitignore", "*\n"), (".ignore", "!*\n")] {
        stapel_core::safe_write::write(root, &scratch.join(name), text).map_err(fail)?;
    }
    stapel_core::safe_write::write(root, &folder.join("pack.md"), pack).map_err(fail)
}
