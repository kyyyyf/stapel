//! `stapel review start KEY --round N` (STP-24): refuses an unknown, closed or legacy ticket, a bad
//! round, a dirty tree, a bad base commit, an unreadable `state.json` and a round 2 without round 1
//! findings (AC-1, AC-2). A success removes the review folders of other rounds and of
//! closed tickets, writes the copy of HEAD under `tree/` with the `.gitignore` and `.ignore` of the
//! review folder (AC-3), writes `diff.patch` and `pack.md` (AC-4, AC-5), and prints one line per
//! reviewer (AC-6).

use crate::check::read_head;
use crate::fail::Fail;
use crate::repo;
use stapel_core::build_inputs::check_base;
use stapel_core::journal::{self, Entry};
use stapel_core::tickets::{Status, resolve};
use stapel_core::triage::whole_round;
use stapel_core::worktree::dirty_paths;
use std::path::Path;
use std::process::{Command, ExitCode};

/// The code review rounds of a ticket.
#[derive(clap::Args)]
pub struct Args {
    #[command(subcommand)]
    action: Action,
}

#[derive(clap::Subcommand)]
enum Action {
    /// Prepare one code review round of a ticket, or the pack of its spec review.
    Start {
        /// The round: a whole number of 1 or more, or `merge`; needed with `--stage code`.
        #[arg(
            long,
            allow_hyphen_values = true,
            required_unless_present = "stage",
            required_if_eq("stage", "code")
        )]
        round: Option<Round>,
        /// `code` (the default), `spec` or `criteria`.
        #[arg(long, value_enum)]
        stage: Option<Stage>,
        /// The ticket key; without it the ticket of the current branch.
        key: Option<String>,
    },
}

/// Runs `stapel review`.
pub fn command(args: Args) -> ExitCode {
    match args.action {
        Action::Start { key, round, stage } => crate::fail::finish(start(
            key.as_deref(),
            stage.unwrap_or(Stage::Code),
            round,
        )),
    }
}

/// The stage of `review start`: a code review round or the pack of the spec review.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Stage {
    Code,
    Spec,
    Criteria,
}

/// The section `## Pyramid` of the spec pack (STP-61): the numbers come from `plan_kinds::moves` and
/// `departures`, as the lint has them.
fn pyramid_section(top: &Path, text: &str) -> String {
    use crate::plan_kinds::{self, MovesFault};
    use crate::pyramid::{distance_of, shown_distance};
    let planned: Vec<String> = plan_kinds::kinds_table(text)
        .unwrap_or_default()
        .iter()
        .map(|row| {
            format!("planned {} {}: {}", row.level, row.technique, row.tests.join(", "))
                .trim_end()
                .to_string()
        })
        .collect();
    let mut lines: Vec<String> = Vec::new();
    match plan_kinds::moves(top, text, false) {
        Ok(None) => return "## Pyramid\n\nno target in stapel.toml\n".to_string(),
        Err(MovesFault::Count(reason)) => {
            lines.push(format!("pyramid not counted: {reason}"));
            lines.extend(planned);
        }
        Err(MovesFault::Baseline { path, reason }) => {
            lines.push(format!("pyramid not counted: bad baseline {path}: {reason}"));
            lines.extend(planned);
        }
        Ok(Some(moves)) => {
            let sum_after: i128 = moves.after.iter().sum();
            let sum_ref: i128 = moves.reference.iter().sum();
            let share = |count: i128, sum: i128| {
                shown_distance(if sum == 0 { (0, 1) } else { (100 * count, sum) })
            };
            for (at, (level, low, high)) in moves.ranges.iter().enumerate() {
                let (after, reference) = (moves.after[at], moves.reference[at]);
                lines.push(format!(
                    "{level} {low}-{high} reference {} distance {} after {} distance {}",
                    share(reference, sum_ref),
                    shown_distance(distance_of(reference, sum_ref, *low, *high)),
                    share(after, sum_after),
                    shown_distance(distance_of(after, sum_after, *low, *high)),
                ));
            }
            let departs: Vec<String> = plan_kinds::departures(&moves)
                .into_iter()
                .map(|d| d.level)
                .collect();
            lines.push(if departs.is_empty() {
                "departs: none".to_string()
            } else {
                format!("departs: {}", departs.join(", "))
            });
            lines.extend(planned);
        }
    }
    format!("## Pyramid\n\n{}\n", lines.join("\n"))
}

/// A refusal for a symbolic link on the path of a write (STP-80 AC-22), a failure for another cause.
fn safe(message: String) -> Fail {
    if message.ends_with(" is a symbolic link") {
        Fail::refused(message)
    } else {
        Fail::failed(message)
    }
}

/// `review start --stage spec` (STP-61): writes only `.stapel/scratch/review/<KEY>-spec/pack.md`; it
/// needs no base commit and no clean tree.
fn start_spec(key: Option<&str>) -> Result<(), Fail> {
    let (root, _config) = repo::open().map_err(Fail::failed)?;
    let ticket = resolve(&root, key).map_err(Fail::refused)?;
    match &ticket.status {
        Status::Open(_) => {}
        Status::Closed(_) => {
            return Err(Fail::refused(format!(
                "ticket {} is closed; it has no review round",
                ticket.key
            )));
        }
        Status::Legacy(_) => {
            return Err(Fail::failed(format!(
                "ticket {} is in the STP-1 format; it has no review pack",
                ticket.key
            )));
        }
        Status::Unreadable(reason) => return Err(Fail::failed(reason.clone())),
    }
    let ticket_text =
        stapel_core::ticket::read(&ticket.dir.join("ticket.md")).map_err(Fail::failed)?;
    let ticket_sections = stapel_core::ticket::parse(&ticket_text);
    let has_criteria = match stapel_core::ticket::find(&ticket_sections, "Spec") {
        stapel_core::ticket::Lookup::Found(spec) => !stapel_core::review::criteria(spec).is_empty(),
        _ => false,
    };
    if !has_criteria {
        return Err(Fail::refused(format!(
            "the Spec of {} has no criteria; a review pack needs them",
            ticket.key
        )));
    }
    let rel = format!(".stapel/scratch/review/{}-spec", ticket.key);
    let folder = root.join(&rel);
    stapel_core::safe_write::create_dir_all(&root, &folder).map_err(safe)?;
    let pack = format!(
        "ticket: .stapel/tickets/{}/ticket.md\n\n{}",
        ticket.key,
        pyramid_section(&root, &ticket_text)
    );
    stapel_core::safe_write::write(&root, &folder.join("pack.md"), pack).map_err(safe)?;
    say!("pack: {rel}/pack.md");
    Ok(())
}

/// `review start --stage criteria` (STP-75): writes only
/// `.stapel/scratch/review/<KEY>-criteria/pack.md`, for a Held ticket with a Spec change at the level
/// `spec`; it needs no base commit and no clean tree.
fn start_criteria(key: Option<&str>) -> Result<(), Fail> {
    use stapel_core::contract::{self, Standing};
    let (root, config) = repo::open().map_err(Fail::failed)?;
    let ticket = resolve(&root, key).map_err(Fail::refused)?;
    let state = match &ticket.status {
        Status::Open(state) => state,
        Status::Closed(_) => {
            return Err(Fail::refused(format!(
                "ticket {} is closed; it has no review round",
                ticket.key
            )));
        }
        Status::Legacy(_) => {
            return Err(Fail::failed(format!(
                "ticket {} is in the STP-1 format; it has no review pack",
                ticket.key
            )));
        }
        Status::Unreadable(reason) => return Err(Fail::failed(reason.clone())),
    };
    if !contract::is_spec_level(&config) {
        return Err(Fail::refused(
            "the criteria review needs [process] dialogs = \"spec\"",
        ));
    }
    let text = stapel_core::ticket::read(&ticket.dir.join("ticket.md")).map_err(Fail::failed)?;
    let sections = stapel_core::ticket::parse(&text);
    if !matches!(
        contract::standing(
            &config,
            &sections,
            state,
            &stapel_core::triage::ticket_records(&ticket.dir)
        ),
        Standing::Held { .. }
    ) {
        return Err(Fail::refused(format!(
            "{key} waits for stapel ok {key}; the criteria review comes after it",
            key = ticket.key
        )));
    }
    let Some((old, new)) = contract::spec_change(&config, &sections, state) else {
        return Err(Fail::refused(format!(
            "the Spec of {} did not change since confirmed",
            ticket.key
        )));
    };
    let description = match config
        .section("description")
        .map(|d| stapel_core::ticket::find(&sections, &d.title))
    {
        Some(stapel_core::ticket::Lookup::Found(body)) => body,
        _ => "",
    };
    let rel = format!(".stapel/scratch/review/{}-criteria", ticket.key);
    let folder = root.join(&rel);
    stapel_core::safe_write::create_dir_all(&root, &folder).map_err(safe)?;
    let pack = format!(
        "ticket: .stapel/tickets/{}/ticket.md\nfirst id: CR{}\n{}",
        ticket.key,
        first_free_number(&stapel_core::triage::ticket_records(&ticket.dir)),
        contract::criteria_pack(description, old, new)
    );
    stapel_core::safe_write::write(&root, &folder.join("pack.md"), pack).map_err(safe)?;
    say!("pack: {rel}/pack.md");
    let model = match config.models.get("reviewer") {
        Some(binding) => format!("model {}", binding.model),
        None => "no model".to_string(),
    };
    say!("reviewer: stapel-spec-reviewer, {model} (role reviewer)");
    Ok(())
}

/// 1 more than the highest number below 1000000 of an id `CR<digits>` among the finding records; 1 when
/// there is none. Ids of another form and numbers of 1000000 or more are passed over.
fn first_free_number(records: &[serde_json::Map<String, serde_json::Value>]) -> u64 {
    records
        .iter()
        .filter(|m| !m.contains_key("kind"))
        .filter_map(|m| m.get("id").and_then(|v| v.as_str()))
        .filter_map(|id| id.strip_prefix("CR"))
        .filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .filter_map(|n| n.parse::<u64>().ok())
        .filter(|n| *n < 1_000_000)
        .max()
        .map_or(1, |n| n + 1)
}

/// The round of `review start`: a number or the review of the merge of the base branch.
#[derive(Clone, Copy, Debug)]
pub enum Round {
    Number(u64),
    Merge,
    /// Not a whole number of 1 or more; `start` refuses it after the ticket checks.
    Invalid,
}

impl std::str::FromStr for Round {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        if s == "merge" {
            return Ok(Round::Merge);
        }
        Ok(match s.parse::<u64>() {
            Ok(n) if n >= 1 => Round::Number(n),
            _ => Round::Invalid,
        })
    }
}

pub fn start(key: Option<&str>, stage: Stage, round: Option<Round>) -> Result<(), Fail> {
    if stage == Stage::Spec && round.is_some() {
        return Err(Fail::refused("--round is not used with --stage spec"));
    }
    if stage == Stage::Criteria && round.is_some() {
        return Err(Fail::refused("--round is not used with --stage criteria"));
    }
    if stage == Stage::Spec {
        return start_spec(key);
    }
    if stage == Stage::Criteria {
        return start_criteria(key);
    }
    let round = round.unwrap_or(Round::Invalid);
    let number = match round {
        Round::Number(n) => Some(n),
        _ => None,
    };
    let (root, config) = repo::open().map_err(Fail::failed)?;
    let ticket = resolve(&root, key).map_err(Fail::refused)?;
    let state = match &ticket.status {
        Status::Open(state) => state,
        Status::Closed(_) => {
            return Err(Fail::refused(format!(
                "ticket {} is closed; it has no review round",
                ticket.key
            )));
        }
        Status::Legacy(_) => {
            return Err(Fail::failed(format!(
                "ticket {} is in the STP-1 format; it has no review pack",
                ticket.key
            )));
        }
        Status::Unreadable(reason) => return Err(Fail::failed(reason.clone())),
    };
    if matches!(round, Round::Invalid) {
        return Err(Fail::refused(
            "--round must be a whole number of 1 or more, or merge",
        ));
    }
    let dirty = dirty_paths(&root).map_err(Fail::failed)?;
    if !dirty.is_empty() {
        let first: Vec<&str> = dirty.iter().take(5).map(String::as_str).collect();
        return Err(Fail::refused(format!(
            "uncommitted changes: {}; commit them before a review round",
            first.join(", ")
        )));
    }
    let head = read_head(&root).map_err(Fail::failed)?;
    let Some(base) = &state.base else {
        return Err(Fail::failed(format!(
            "state.json of {} has no base commit",
            ticket.key
        )));
    };
    check_base(&root, base, &head).map_err(Fail::failed)?;
    if let Some(n) = number.filter(|n| *n >= 2) {
        let path = ticket.dir.join("findings.jsonl");
        let entries = journal::read(&path).map_err(Fail::failed)?;
        let has_previous = entries.into_iter().any(|(_, entry)| match entry {
            Entry::V1(map) | Entry::Legacy(map) => {
                map.get("stage").and_then(|s| s.as_str()) == Some("code-review")
                    && map.get("round").and_then(whole_round) == Some(n - 1)
            }
            Entry::Problem(_) => false,
        });
        if !has_previous {
            return Err(Fail::refused(format!(
                "round {n} needs the code review findings of round {} in \
                 .stapel/tickets/{}/findings.jsonl",
                n - 1,
                ticket.key
            )));
        }
    }
    crate::findings::guard_block(&ticket.dir)?;
    let ticket_text =
        stapel_core::ticket::read(&ticket.dir.join("ticket.md")).map_err(Fail::failed)?;
    let ticket_sections = stapel_core::ticket::parse(&ticket_text);
    let has_criteria = match stapel_core::ticket::find(&ticket_sections, "Spec") {
        stapel_core::ticket::Lookup::Found(spec) => !stapel_core::review::criteria(spec).is_empty(),
        _ => false,
    };
    // AC-10 prints `stapel: the Spec of <KEY> has no criteria; a review pack needs them`; `Fail` adds
    // the `stapel: ` prefix.
    if !has_criteria {
        return Err(Fail::refused(format!(
            "the Spec of {} has no criteria; a review pack needs them",
            ticket.key
        )));
    }
    let label = match number {
        Some(n) => format!("r{n}"),
        None => "rmerge".to_string(),
    };
    if let Some(n) = number {
        remove_old_copies(&root, &ticket.key, n)?;
        copy_head(&root, &ticket.key, &label)?;
        write_pack(
            &root,
            &ticket.key,
            &ticket.dir,
            n,
            base,
            state.base_branch.as_deref(),
            &head,
            config.radius_lines(),
        )?;
    } else {
        let Some(base_branch) = &state.base_branch else {
            return Err(Fail::failed(format!(
                "state.json of {} has no base branch",
                ticket.key
            )));
        };
        let Some(merge) = stapel_core::parallel::merge_commit(&root) else {
            return Err(Fail::refused(format!(
                "HEAD holds no merge of {base_branch} that brought a close; \
                 a merge review needs one"
            )));
        };
        copy_head(&root, &ticket.key, &label)?;
        write_merge_pack(&root, &ticket.key, &ticket.dir, base_branch, &merge, &head)?;
    }
    if let Err(e) = stapel_core::review_block::write(&ticket.dir) {
        warn!("stapel: review block not updated: {e}");
    }
    let folder = format!(".stapel/scratch/review/{}-{label}/", ticket.key);
    say!("copy: {folder}tree (HEAD {})", &head[..head.len().min(12)]);
    say!("pack: {folder}pack.md");
    let text = stapel_core::ticket::read(&ticket.dir.join("ticket.md")).map_err(Fail::failed)?;
    let sections = stapel_core::ticket::parse(&text);
    let body_of = |title: &str| match stapel_core::ticket::find(&sections, title) {
        stapel_core::ticket::Lookup::Found(body) => body,
        _ => "",
    };
    let light = stapel_core::next::is_light(body_of("Plan"));
    let tags = stapel_core::review::frame_tags(body_of("Description"));
    for r in stapel_core::review::reviewers(light, &tags) {
        let model = match config.models.get(r.role) {
            Some(binding) => format!("model {}", binding.model),
            None => "no model".to_string(),
        };
        let tail = if r.whole_ticket {
            ", on the whole ticket"
        } else {
            ""
        };
        say!("reviewer: {}, {model} (role {}){tail}", r.agent, r.role);
    }
    Ok(())
}

/// The output of `git diff` of `base..head` in the form AC-4 pins, with `extra` flags.
fn diff(root: &Path, extra: &[&str], base: &str, head: &str) -> Result<Vec<u8>, Fail> {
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
        .args(extra)
        .arg(format!("{base}..{head}"))
        .current_dir(root)
        .output()
        .map_err(|e| Fail::failed(format!("git diff: {e}")))?;
    if !out.status.success() {
        return Err(Fail::failed(format!(
            "git diff failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(out.stdout)
}

/// The paths that `base..head` changes with rename detection off, in byte order: the paths that still
/// exist, and the removed ones.
pub(crate) fn changed_paths(
    root: &Path,
    base: &str,
    head: &str,
) -> Result<(Vec<String>, Vec<String>), Fail> {
    let out = Command::new("git")
        .args([
            "diff",
            "--name-status",
            "-z",
            "--no-renames",
            &format!("{base}..{head}"),
        ])
        .current_dir(root)
        .output()
        .map_err(|e| Fail::failed(format!("git diff: {e}")))?;
    if !out.status.success() {
        return Err(Fail::failed(format!(
            "git diff failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    let mut fields = out.stdout.split(|b| *b == 0).filter(|p| !p.is_empty());
    let (mut kept, mut removed) = (Vec::new(), Vec::new());
    while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
        let path = String::from_utf8_lossy(path).into_owned();
        if status == b"D" {
            removed.push(path);
        } else {
            kept.push(path);
        }
    }
    kept.sort();
    removed.sort();
    Ok((kept, removed))
}

/// The lines of the section `## Blast radius` and the text of `radius.md` of the round (STP-55).
fn radius_texts(
    root: &Path,
    relative: &str,
    base: &str,
    head: &str,
    limit: usize,
    names: &std::collections::BTreeSet<String>,
) -> Result<(String, String, Option<String>), Fail> {
    let (changed, removed) = changed_paths(root, base, head)?;
    let radius = crate::index::radius(root, &changed);
    if let Some(reason) = &radius.unavailable {
        let line = format!("- radius unknown: {reason}\n");
        warn!("stapel: review: radius unknown: {reason}");
        return Ok((line.clone(), line, None));
    }
    let unknown_line = radius
        .reason
        .as_ref()
        .map(|reason| format!("- radius unknown for {} paths: {reason}\n", radius.unknown));
    if let Some(reason) = &radius.reason {
        warn!(
            "stapel: review: radius unknown for {} paths: {reason}",
            radius.unknown
        );
    }
    let mut section = format!(
        "- changed: {} indexed, {} unknown, {} removed, {} not indexed\n",
        radius.indexed,
        radius.unknown,
        removed.len(),
        radius.not_indexed
    );
    for path in &removed {
        section.push_str(&format!("- removed: {path}\n"));
    }
    section.push_str(unknown_line.as_deref().unwrap_or(""));
    let file;
    if radius.indexed == 0 {
        file = "- no changed path is indexed\n".to_string();
        section.push_str(&file);
    } else if radius.lines.is_empty() {
        file = "- nothing depends on the changed paths\n".to_string();
        section.push_str(&file);
    } else {
        file = radius.lines.iter().map(|l| format!("{l}\n")).collect::<String>();
        let [d, u, t, s] = radius.kinds;
        section.push_str(&format!(
            "- radius: {d} dependent, {u} unit, {t} test, {s} system\n\
             - full list: {relative}/radius.md\n\n```\n"
        ));
        let (dependents, tests) = radius.lines.split_at(d);
        for line in tests.iter().chain(dependents).take(limit) {
            section.push_str(line);
            section.push('\n');
        }
        section.push_str("```\n");
        let total = radius.lines.len();
        if total > limit {
            section.push_str(&format!("- left out: {} of {total} lines\n", total - limit));
        }
    }
    let mut unnamed_file = None;
    if let Some((lines, file)) = crate::unnamed::texts(relative, limit, &radius.lines, names) {
        section.push_str(&lines);
        unnamed_file = file;
    }
    let file = format!("{}{file}", unknown_line.as_deref().unwrap_or(""));
    Ok((section, file, unnamed_file))
}

/// The pack base: the merge base of `head` with the base branch, else the ticket base. `write_pack` and
/// `stapel lint` both take their diff from it.
pub(crate) fn pack_base(
    root: &Path,
    ticket_base: &str,
    base_branch: Option<&str>,
    head: &str,
) -> String {
    base_branch
        .and_then(|branch| {
            // The local branch first, then the remote one (a clone that has only `origin/<branch>`).
            [
                format!("refs/heads/{branch}"),
                format!("refs/remotes/origin/{branch}"),
            ]
            .iter()
            .find_map(|reference| {
                let out = Command::new("git")
                    .args(["merge-base", reference, head])
                    .current_dir(root)
                    .output()
                    .ok()?;
                let found = String::from_utf8_lossy(&out.stdout).trim().to_string();
                (out.status.success() && !found.is_empty()).then_some(found)
            })
        })
        .unwrap_or_else(|| ticket_base.to_string())
}

/// Writes `diff.patch` and then `pack.md` into the review folder of the round.
fn write_pack(
    root: &Path,
    key: &str,
    ticket_dir: &Path,
    round: u64,
    ticket_base: &str,
    base_branch: Option<&str>,
    head: &str,
    radius_lines: usize,
) -> Result<(), Fail> {
    let relative = format!(".stapel/scratch/review/{key}-r{round}");
    let folder = root.join(&relative);
    let write = |name: &str, bytes: &[u8]| {
        stapel_core::safe_write::write(root, &folder.join(name), bytes).map_err(safe)
    };
    // The pack base is the merge base with the base branch, so a later base commit stays out.
    let base = pack_base(root, ticket_base, base_branch, head);
    let base = base.as_str();
    let differs = (base != ticket_base).then_some(ticket_base);
    write("diff.patch", &diff(root, &[], base, head)?)?;
    let stat = diff(root, &["--stat=120", "--stat-graph-width=20"], base, head)?;
    let ticket_md = ticket_dir.join("ticket.md");
    let text = stapel_core::ticket::read(&ticket_md).map_err(Fail::failed)?;
    let names = crate::lint::plan_names(&text, |_| true);
    let (radius_section, radius_file, unnamed_file) =
        radius_texts(root, &relative, base, head, radius_lines, &names)?;
    write("radius.md", radius_file.as_bytes())?;
    if let Some(file) = unnamed_file {
        write("unnamed.md", file.as_bytes())?;
    }
    let sections = stapel_core::ticket::parse(&text);
    let spec = match stapel_core::ticket::find(&sections, "Spec") {
        stapel_core::ticket::Lookup::Found(body) => body,
        _ => "",
    };
    // The findings of round N-1 with the fate patch, and each open patch that is not among them (merge
    // rounds and older rounds), with its round (STP-75 AC-26).
    let findings = {
        let entries = journal::read(&ticket_dir.join("findings.jsonl")).map_err(Fail::failed)?;
        let records: Vec<_> = entries
            .into_iter()
            .filter_map(|(_, entry)| match entry {
                Entry::V1(map) | Entry::Legacy(map) => Some(map),
                Entry::Problem(_) => None,
            })
            .collect();
        let mut list = if round >= 2 {
            stapel_core::review::patch_findings_of(&records, round - 1)
        } else {
            Vec::new()
        };
        let listed = list.len();
        for open in stapel_core::review::open_patches(&records) {
            if !list.iter().any(|f| f.id == open.id) {
                list.push(stapel_core::review::PatchFinding {
                    id: open.id,
                    severity: open.severity,
                    claim: open.claim,
                    round: Some(open.round),
                });
            }
        }
        (round >= 2 || list.len() > listed).then_some(list)
    };
    // A Refactor ticket lists its Changed old tests, all of them.
    let bounds = stapel_core::build_inputs::Bounds {
        base: Some(ticket_base),
        base_branch,
        closed: false,
    };
    let old_tests = stapel_core::refactor::old_tests_of(root, key, head, bounds)
        .map_err(Fail::failed)?
        .map(|old| old.section());
    let pack = stapel_core::review::pack_text(&stapel_core::review::Pack {
        old_tests: old_tests.as_deref(),
        key,
        round,
        base,
        ticket_base: differs,
        head,
        folder: &relative,
        stat: &String::from_utf8_lossy(&stat),
        radius: &radius_section,
        spec,
        findings: findings.as_deref(),
    });
    write("pack.md", pack.as_bytes())
}

/// Writes `diff.patch` (the ticket against the base branch), `merge.patch` (the merge diff) and
/// `pack.md` into the review folder of the merge round (STP-27 AC-19).
fn write_merge_pack(
    root: &Path,
    key: &str,
    ticket_dir: &Path,
    base_branch: &str,
    merge: &str,
    head: &str,
) -> Result<(), Fail> {
    let relative = format!(".stapel/scratch/review/{key}-rmerge");
    let folder = root.join(&relative);
    let write = |name: &str, bytes: &[u8]| {
        stapel_core::safe_write::write(root, &folder.join(name), bytes).map_err(safe)
    };
    // The ticket's diff from its merge base with the base branch, so a later base commit stays out.
    let base_ref = format!("refs/heads/{base_branch}");
    let found = Command::new("git")
        .args(["merge-base", &base_ref, head])
        .current_dir(root)
        .output()
        .map_err(|e| Fail::failed(format!("git merge-base: {e}")))?;
    if !found.status.success() {
        return Err(Fail::failed(format!(
            "git merge-base failed: {}",
            String::from_utf8_lossy(&found.stderr).trim()
        )));
    }
    let base_ref = String::from_utf8_lossy(&found.stdout).trim().to_string();
    write("diff.patch", &diff(root, &[], &base_ref, head)?)?;
    let stat = diff(root, &["--stat=120", "--stat-graph-width=20"], &base_ref, head)?;
    write("merge.patch", &diff(root, &[], &format!("{merge}^1"), merge)?)?;
    let text = stapel_core::ticket::read(&ticket_dir.join("ticket.md")).map_err(Fail::failed)?;
    let sections = stapel_core::ticket::parse(&text);
    let spec = match stapel_core::ticket::find(&sections, "Spec") {
        stapel_core::ticket::Lookup::Found(body) => body,
        _ => "",
    };
    let pack = stapel_core::review::merge_pack_text(&stapel_core::review::MergePack {
        key,
        round: &stapel_core::parallel::merge_round(merge),
        base_branch,
        head,
        folder: &relative,
        stat: &String::from_utf8_lossy(&stat),
        spec,
    });
    write("pack.md", pack.as_bytes())
}

/// Removes the folders `<KEY>-r<n>` directly under `.stapel/scratch/review/` of this ticket with
/// another round, the folder `<KEY>-spec` of this ticket, and the round and spec folders of closed
/// tickets. A symlink is removed itself, never followed.
fn remove_old_copies(root: &Path, key: &str, round: u64) -> Result<(), Fail> {
    let review = root.join(".stapel/scratch/review");
    // Nothing goes from the target of a link on the way; a link that is an entry of the folder is removed.
    stapel_core::safe_write::check(root, &review).map_err(safe)?;
    let Ok(entries) = std::fs::read_dir(&review) else {
        return Ok(());
    };
    let tickets = stapel_core::tickets::list(root);
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        // The spec pack of this ticket and of a closed ticket goes with the old round copies.
        let spec_owner = name.strip_suffix("-spec");
        if spec_owner.is_some_and(|owner| {
            owner == key
                || tickets
                    .iter()
                    .any(|t| t.key == owner && matches!(t.status, Status::Closed(_)))
        }) {
            let path = entry.path();
            let is_dir = std::fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_dir());
            let removed = if is_dir {
                std::fs::remove_dir_all(&path)
            } else {
                std::fs::remove_file(&path)
            };
            removed.map_err(|e| Fail::failed(format!("{}: {e}", path.display())))?;
            continue;
        }
        let Some((owner, n)) = name.rsplit_once("-r") else {
            continue;
        };
        if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let closed = tickets
            .iter()
            .any(|t| t.key == owner && matches!(t.status, Status::Closed(_)));
        if !(closed || (owner == key && n.parse::<u64>().ok() != Some(round))) {
            continue;
        }
        let path = entry.path();
        let is_dir = std::fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_dir());
        let removed = if is_dir {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        removed.map_err(|e| Fail::failed(format!("{}: {e}", path.display())))?;
    }
    Ok(())
}

/// Replaces `.stapel/scratch/review/<KEY>-r<N>/tree/` with the files of HEAD as a checkout with
/// `core.autocrlf=false` writes them: a temporary index of the folder, `read-tree`, `checkout-index`.
/// The index of the repository is not touched.
fn copy_head(root: &Path, key: &str, label: &str) -> Result<(), Fail> {
    let review = root.join(".stapel/scratch/review");
    let folder = review.join(format!("{key}-{label}"));
    let tree = folder.join("tree");
    let io = |path: &Path, e: std::io::Error| Fail::failed(format!("{}: {e}", path.display()));
    // No link on the way, the round folder included: the old copy goes only when it is a folder.
    stapel_core::safe_write::check(root, &tree).map_err(safe)?;
    if folder.exists() {
        std::fs::remove_dir_all(&folder).map_err(|e| io(&folder, e))?;
    }
    std::fs::create_dir_all(&tree).map_err(|e| io(&tree, e))?;
    // One ignore file for every copy, so a review copy never makes the tree dirty.
    let ignore = review.join(".gitignore");
    stapel_core::safe_write::write(root, &ignore, "*\n").map_err(safe)?;
    // Search tools that read `.ignore` (ripgrep) let `.ignore` override the `.gitignore` above.
    let search = review.join(".ignore");
    stapel_core::safe_write::write(root, &search, "!*\n").map_err(safe)?;
    let index = folder.join("index");
    let mut prefix = tree.clone().into_os_string();
    prefix.push("/");
    let steps: [(&str, Vec<&std::ffi::OsStr>); 2] = [
        ("read-tree", vec!["read-tree".as_ref(), "HEAD".as_ref()]),
        (
            "checkout-index",
            vec![
                "checkout-index".as_ref(),
                "-a".as_ref(),
                "--prefix".as_ref(),
                prefix.as_os_str(),
            ],
        ),
    ];
    // `--prefix <value>` as two arguments keeps a path with spaces whole.
    for (name, args) in steps {
        let out = Command::new("git")
            .args(["-c", "core.autocrlf=false"])
            .args(args)
            .env("GIT_INDEX_FILE", &index)
            .current_dir(root)
            .output()
            .map_err(|e| Fail::failed(format!("git {name}: {e}")))?;
        if !out.status.success() {
            return Err(Fail::failed(format!(
                "git {name} failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
    }
    std::fs::remove_file(&index).map_err(|e| io(&index, e))?;
    Ok(())
}
