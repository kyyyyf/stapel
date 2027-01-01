//! The pure parts of `stapel review start` (STP-24): the criteria of a Spec, the patch findings of
//! round 1 and the text of `pack.md`.

use crate::brief::criterion_row;
use crate::markdown::{scan, table_cells};
use crate::triage::{state_of, whole_round};
use serde_json::{Map, Value};

/// The criterion text of every Spec line outside a Fence and a Comment that starts with `| AC-<n> |`
/// after at most three blanks, as `AC-<n>: <text>`; the cells follow the Table rule.
pub fn criteria(spec: &str) -> Vec<String> {
    scan(spec)
        .iter()
        .filter(|s| !s.in_block)
        .filter_map(|s| {
            let n = criterion_row(&s.line)?;
            let text = table_cells(&s.line)
                .and_then(|cells| cells.get(1).map(|c| c.trim()))
                .unwrap_or("");
            Some(format!("AC-{n}: {text}"))
        })
        .collect()
}

/// A patch finding as the pack lists it: id, current severity and claim.
pub struct PatchFinding {
    pub id: String,
    pub severity: String,
    pub claim: String,
    /// The round of a finding that is not of the round before the pack; `None` for the others.
    pub round: Option<String>,
}

fn text<'a>(m: &'a Map<String, Value>, name: &str) -> Option<&'a str> {
    m.get(name).and_then(Value::as_str)
}

/// The finding records with stage `code-review` and whole round 1 whose current state has the fate
/// `patch` and is not false, in the file order of their first record.
pub fn patch_findings(records: &[Map<String, Value>]) -> Vec<PatchFinding> {
    patch_findings_of(records, 1)
}

/// `patch_findings` for the whole round `round`.
pub fn patch_findings_of(records: &[Map<String, Value>], round: u64) -> Vec<PatchFinding> {
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for m in records.iter().filter(|m| !m.contains_key("kind")) {
        let Some(id) = text(m, "id") else { continue };
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let state = state_of(records, id);
        let Some(finding) = &state.finding else {
            continue;
        };
        let is_round = text(finding, "stage") == Some("code-review")
            && finding.get("round").and_then(whole_round) == Some(round);
        if !is_round
            || state.fate.as_deref() != Some("patch")
            || state.verdict.as_deref() == Some("false")
        {
            continue;
        }
        out.push(PatchFinding {
            id: id.to_string(),
            severity: state.severity.clone().unwrap_or_default(),
            claim: text(finding, "claim").unwrap_or("").to_string(),
            round: None,
        });
    }
    out
}

/// The highest whole round of the finding records with stage `code-review`; 0 when there is none.
pub fn finding_round(records: &[Map<String, Value>]) -> u64 {
    records
        .iter()
        .filter(|m| !m.contains_key("kind") && text(m, "stage") == Some("code-review"))
        .filter_map(|m| m.get("round").and_then(whole_round))
        .max()
        .unwrap_or(0)
}

/// The highest round whose review folder holds `pack.md`; 0 when there is none.
pub fn pack_round(root: &std::path::Path, key: &str) -> u64 {
    let Ok(entries) = std::fs::read_dir(root.join(".stapel/scratch/review")) else {
        return 0;
    };
    entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let n = name.strip_prefix(key)?.strip_prefix("-r")?;
            let round: u64 = n.parse().ok()?;
            (round.to_string() == n && e.path().join("pack.md").is_file()).then_some(round)
        })
        .max()
        .unwrap_or(0)
}

/// Whether the newest round, the highest of the review packs (`pack_round`) and of the whole
/// rounds of stage `code-review`, has a pack and a finding whose current fate is `patch` and
/// whose verdict is not `false` (STP-36: a patch round).
pub fn patch_round(records: &[Map<String, Value>], pack_round: u64) -> bool {
    let round = finding_round(records).max(pack_round);
    if round == 0 || pack_round != round {
        return false;
    }
    let mut seen: Vec<&str> = Vec::new();
    for m in records.iter().filter(|m| !m.contains_key("kind")) {
        let Some(id) = text(m, "id") else { continue };
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let state = state_of(records, id);
        let Some(finding) = &state.finding else {
            continue;
        };
        if text(finding, "stage") == Some("code-review")
            && finding.get("round").and_then(whole_round) == Some(round)
            && state.fate.as_deref() == Some("patch")
            && state.verdict.as_deref() != Some("false")
        {
            return true;
        }
    }
    false
}

/// The round that `next` names for a code review: 1 before any round, 2 after round 1 when a patch
/// finding exists, else none.
pub fn next_round(round: u64, patch_finding: bool) -> Option<u64> {
    match (round, patch_finding) {
        (0, _) => Some(1),
        (1, true) => Some(2),
        _ => None,
    }
}

/// The text of a `round` value: the whole number or the merge round name.
fn round_name(round: &Value) -> Option<String> {
    whole_round(round)
        .map(|n| n.to_string())
        .or_else(|| round.as_str().map(str::to_string))
}

/// A code review finding with the fate `patch` that no later whole round answers.
pub struct OpenPatch {
    pub id: String,
    pub severity: String,
    pub claim: String,
    /// The round of the finding: a whole number or a merge round name.
    pub round: String,
}

/// The open patches (STP-75 AC-26): each code review finding, of a whole round or a merge round, with
/// the current severity HIGH or MEDIUM, the current fate `patch` and a verdict other than `false`,
/// for which no finding record of a whole round stands in file order after the line that gave the
/// current fate `patch` (the triage line, or the finding record itself when it was imported with that
/// fate). Of a finding of a whole round only a higher whole round answers; of a finding of a merge
/// round only a whole round higher than every whole round up to that line. Of several triage lines
/// in a row that give `patch`, the first of the last unbroken run counts.
pub fn open_patches(records: &[Map<String, Value>]) -> Vec<OpenPatch> {
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for m in records.iter().filter(|m| !m.contains_key("kind")) {
        let Some(id) = text(m, "id") else { continue };
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let state = state_of(records, id);
        let Some(finding) = &state.finding else {
            continue;
        };
        if text(finding, "stage") != Some("code-review")
            || state.fate.as_deref() != Some("patch")
            || state.verdict.as_deref() == Some("false")
            || !matches!(state.severity.as_deref(), Some("HIGH" | "MEDIUM"))
        {
            continue;
        }
        // The line that began the last unbroken run of `patch`.
        let mut start = 0;
        let mut run = false;
        for (i, r) in records.iter().enumerate() {
            let gives = text(r, "id") == Some(id)
                && (!r.contains_key("kind") || text(r, "kind") == Some("triage"));
            if !gives {
                continue;
            }
            if text(r, "fate") == Some("patch") {
                if !run {
                    start = i;
                    run = true;
                }
            } else {
                run = false;
            }
        }
        // A merge round is answered by a whole round higher than every whole round up to that line.
        let own = finding.get("round").and_then(whole_round).or_else(|| {
            let high = records[..=start]
                .iter()
                .filter(|r| {
                    !r.contains_key("kind") && text(r, "stage") == Some("code-review")
                })
                .filter_map(|r| r.get("round").and_then(whole_round))
                .max();
            Some(high.unwrap_or(0))
        });
        let answered = records[start + 1..].iter().any(|r| {
            !r.contains_key("kind")
                && text(r, "stage") == Some("code-review")
                && r.get("round")
                    .and_then(whole_round)
                    .is_some_and(|n| own.is_none_or(|o| n > o))
        });
        if !answered {
            out.push(OpenPatch {
                id: id.to_string(),
                severity: state.severity.clone().unwrap_or_default(),
                claim: text(finding, "claim").unwrap_or("").to_string(),
                round: finding
                    .get("round")
                    .and_then(round_name)
                    .unwrap_or_default(),
            });
        }
    }
    out
}

/// The code review round that is due at the level `spec` (STP-75 AC-26). Only the finding records of
/// the stage `code-review` count; a pack is no review, and a merge round alone is no round. 1 while
/// there is no record of a whole round. Else, while an open patch (`open_patches`) exists, the
/// highest whole round plus 1; else none.
pub fn due_round(records: &[Map<String, Value>]) -> Option<u64> {
    let round = finding_round(records);
    if round == 0 {
        return Some(1);
    }
    (!open_patches(records).is_empty()).then_some(round + 1)
}

/// What `pack.md` is made of. `folder` is the review folder, relative to the repository root, with
/// no trailing slash; `findings` is `Some` in round 2.
pub struct Pack<'a> {
    pub key: &'a str,
    pub round: u64,
    pub base: &'a str,
    /// The ticket base of `state.json`, when the pack base differs from it.
    pub ticket_base: Option<&'a str>,
    pub head: &'a str,
    pub folder: &'a str,
    pub stat: &'a str,
    /// The lines of the section `## Blast radius`, without the heading (STP-55).
    pub radius: &'a str,
    pub spec: &'a str,
    pub findings: Option<&'a [PatchFinding]>,
    /// The body of the section `## Changed old tests`, for a Refactor ticket.
    pub old_tests: Option<&'a str>,
}

pub fn pack_text(p: &Pack) -> String {
    let ticket_base = match p.ticket_base {
        Some(b) => format!("- ticket base: {b}\n"),
        None => String::new(),
    };
    let mut out = format!(
        "# Review pack {key}, round {round}\n\n- ticket: {key}\n- round: {round}\n- base: {base}\n\
         {ticket_base}- head: {head}\n\n## Paths\n\n- copy: {folder}/tree\n\
         - ticket: {folder}/tree/.stapel/tickets/{key}/ticket.md\n- diff: {folder}/diff.patch\n\n\
         ## Stat\n\n```\n{stat}\n```\n\n## Blast radius\n\n{radius}\n\n## Spec\n\n{spec}\n",
        key = p.key,
        round = p.round,
        base = p.base,
        head = p.head,
        folder = p.folder,
        stat = p.stat.trim_end(),
        radius = p.radius.trim_end(),
        spec = p.spec.trim(),
    );
    if let Some(old_tests) = p.old_tests {
        out.push_str(&format!("\n## Changed old tests\n\n{}\n", old_tests.trim_end()));
    }
    if let Some(findings) = p.findings {
        if p.round >= 2 {
            out.push_str(&format!(
                "\n## Findings of round {} with the fate patch\n\n",
                p.round - 1
            ));
        } else {
            out.push_str("\n## Open findings with the fate patch\n\n");
        }
        if findings.is_empty() {
            out.push_str("- none\n");
        }
        for f in findings {
            let claim = f.claim.replace("\r\n", " ").replace(['\n', '\r'], " ");
            match &f.round {
                Some(round) => out.push_str(&format!(
                    "- {} ({}, round {}): {}\n",
                    f.id, f.severity, round, claim
                )),
                None => out.push_str(&format!("- {} ({}): {}\n", f.id, f.severity, claim)),
            }
        }
    }
    out.push_str(
        "\n## Checks\n\n\
- Deletion check: for each removed line or file, say what it guaranteed and what replaces or retires it.\n\
- Claims check: try to falsify each checkable claim of the criteria and of Design \"as built\" against the code.\n\
- Verification gap: for each behaviour change, say whether an existing test would fail if the change were wrong.\n",
    );
    out
}

/// What `pack.md` of a merge round is made of.
pub struct MergePack<'a> {
    pub key: &'a str,
    pub round: &'a str,
    pub base_branch: &'a str,
    pub head: &'a str,
    pub folder: &'a str,
    pub stat: &'a str,
    pub spec: &'a str,
}

/// The text of `pack.md` of a merge round: the ticket diff against the base branch and the merge diff.
pub fn merge_pack_text(p: &MergePack) -> String {
    format!(
        "# Review pack {key}, round {round}\n\n- ticket: {key}\n- round: {round}\n\
         - base branch: {base}\n- head: {head}\n\n## Paths\n\n- copy: {folder}/tree\n\
         - ticket: {folder}/tree/.stapel/tickets/{key}/ticket.md\n\
         - diff: {folder}/diff.patch (the ticket against {base})\n\
         - merge diff: {folder}/merge.patch (what the merge of {base} brought)\n\n\
         ## Stat\n\n```\n{stat}\n```\n\n## Spec\n\n{spec}\n\n## Checks\n\n\
- Merge check: for each change of the merge diff, say whether it breaks a claim or a test of this ticket.\n\
- Claims check: try to falsify each checkable claim of the criteria against the merged code.\n",
        key = p.key,
        round = p.round,
        base = p.base_branch,
        head = p.head,
        folder = p.folder,
        stat = p.stat.trim_end(),
        spec = p.spec.trim(),
    )
}

/// The label of the Contract part of the risk tags, whatever follows it (`:**`, `.**`, `**`); the same
/// text as in the table of `contract.rs`.
const RISK_TAGS_LABEL: &str = "**Risk tags";

const KNOWN_TAGS: [&str; 5] = ["security", "guard", "data", "migration", "interface"];

/// The known risk tags in the backtick spans of the paragraph of the Frame that starts with
/// `**Risk tags` (the label of the Contract part). The paragraph ends at a blank line, a heading line or a line that starts a
/// new bold label (`**`).
pub fn frame_tags(description: &str) -> Vec<&'static str> {
    let scanned = crate::markdown::scan(description);
    let mut tags = Vec::new();
    // Each Frame is read, as in `contract.rs`; a tag of any of them counts.
    for (frame, _) in scanned
        .iter()
        .enumerate()
        .filter(|(_, s)| s.heading.as_ref().is_some_and(|(n, t)| *n == 3 && t == "Frame"))
    {
        // The label is outside a Block and before the next Heading.
        let below = &scanned[frame + 1..];
        let part = &below[..below.iter().position(|s| s.heading.is_some()).unwrap_or(below.len())];
        let lines = part
            .iter()
            .skip_while(|s| s.in_block || !s.line.starts_with(RISK_TAGS_LABEL));
        let mut first = true;
        for s in lines {
            let line = s.line.as_str();
            if !first && (line.trim().is_empty() || s.heading.is_some() || line.starts_with("**")) {
                break;
            }
            first = false;
            for (i, span) in line.split('`').enumerate() {
                if i % 2 == 1
                    && let Some(tag) = KNOWN_TAGS.iter().find(|t| **t == span)
                    && !tags.contains(tag)
                {
                    tags.push(*tag);
                }
            }
        }
    }
    tags
}

/// One reviewer of a code review round: the agent, the role of `[models]` and whether it reads
/// the whole ticket.
#[derive(Debug, PartialEq)]
pub struct Reviewer {
    pub agent: &'static str,
    pub role: &'static str,
    pub whole_ticket: bool,
}

/// The reviewers of a round: one for a light or untagged ticket, three for a tagged one.
pub fn reviewers(light: bool, tags: &[&str]) -> Vec<Reviewer> {
    let mut out = vec![Reviewer {
        agent: "stapel-reviewer",
        role: "reviewer",
        whole_ticket: false,
    }];
    if !light && !tags.is_empty() {
        out.push(Reviewer {
            agent: "stapel-external-reviewer",
            role: "external",
            whole_ticket: false,
        });
        out.push(Reviewer {
            agent: "stapel-drift",
            role: "drift",
            whole_ticket: true,
        });
    }
    out
}
