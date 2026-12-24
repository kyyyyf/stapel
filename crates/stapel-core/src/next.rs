//! The next action of a ticket, computed from facts (STP-20 AC-5 to AC-9).
//!
//! `decide` is a pure function over facts the command gathered: it reads no file and runs no git.

use crate::config::Config;
use crate::stage::{freshness, latest, provisional};
use crate::state::State;
use crate::ticket::{Lookup, Section, find};
use crate::triage::Blocking;

/// What an action points at: a command to run or a file to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Command(String),
    Path(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub name: &'static str,
    pub subject: Option<String>,
    pub target: Option<Target>,
}

impl Action {
    fn new(name: &'static str, subject: Option<String>, target: Option<Target>) -> Action {
        Action {
            name,
            subject,
            target,
        }
    }

    /// `next: <action>`, then ` <subject>` and ` — <target>` when there are any.
    pub fn line(&self) -> String {
        let mut line = format!("next: {}", self.name);
        if let Some(subject) = &self.subject {
            line.push(' ');
            line.push_str(subject);
        }
        match &self.target {
            Some(Target::Command(t) | Target::Path(t)) => line.push_str(&format!(" — {t}")),
            None => {}
        }
        line
    }
}

/// The blocking facts, in print order, and the one action.
#[derive(Debug, PartialEq, Eq)]
pub struct Decision {
    pub facts: Vec<String>,
    pub action: Action,
    /// Set when no rule before the build applied and `Facts::history` was `None`: the action is a
    /// placeholder, and the caller reads the history and decides again.
    pub needs_history: bool,
}

/// A step with a history outcome that blocks the build (STP-20 AC-12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub label: String,
    pub outcome: String,
    /// The short id of the fault commit.
    pub sha: String,
    pub reason: String,
}

/// What the rules that read history need (STP-20 AC-11 to AC-15).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct History {
    /// The labels of the step commits of the ticket, in history order, each once.
    pub labels: Vec<String>,
    /// The labels that have a GREEN commit.
    pub greens: Vec<String>,
    /// The faults, in history order.
    pub faults: Vec<Fault>,
    /// The subjects of the first-parent history of `HEAD`.
    pub subjects: Vec<String>,
    /// The short id of a current failing check.
    pub check_fail: Option<String>,
    /// Whether that failing check fails only in the pyramid guard and is not accepted yet.
    pub pyramid_accept: bool,
    /// Whether it is such a failure but its run is not at `HEAD`: a new check comes first.
    pub pyramid_rerun: bool,
    /// Whether `[check]` is set in `stapel.toml`.
    pub check_configured: bool,
    /// Whether the newest check record is a pass that is still current: its commit is an ancestor
    /// of `HEAD` and no file outside the machine files has changed since (`CheckLine::Pass`).
    pub check_pass: bool,
    /// The level of that pass (`steps`, `head`, `full`); `None` when there is no current pass.
    pub check_level: Option<String>,
    /// The label of an open RED without a fault: the only step commit of its step, the newest
    /// step commit of the ticket.
    pub open_red: Option<String>,
    /// The paths with uncommitted changes outside the machine files (`worktree::dirty_paths`).
    pub dirty: Vec<String>,
    /// The brief of the step the action names, when the caller has assembled it (STP-21 AC-16):
    /// the label and the refusal text, `None` when the brief assembles.
    pub brief: Option<(String, Option<String>)>,
    /// The base branch when it holds a close that `HEAD` lacks (STP-27 AC-18).
    pub merge_main: Option<String>,
    /// The merge round of `HEAD` that has no code review record yet (STP-27 AC-19).
    pub merge_review: Option<String>,
    /// The labels (`step 2`) of the Stopped steps when every Stop names steps (STP-79 AC-12); empty
    /// when no Stop holds or the whole ticket stops (the caller then replaces the build action).
    pub stopped: Vec<String>,
    /// The earlier ticket of the first Stop while `stopped` is not empty: `wait` names it.
    pub stop_for: Option<String>,
}

/// Whether `subject` is `<KEY> <label> <word>: …` with a word other than `RED:` and `GREEN:`
/// (a coverage or cleanup commit of the step).
pub fn closes_step(key: &str, label: &str, subject: &str) -> bool {
    let rest = subject
        .strip_prefix(key)
        .and_then(|r| r.strip_prefix(' '))
        .and_then(|r| r.strip_prefix(label))
        .and_then(|r| r.strip_prefix(' '));
    rest.and_then(|r| r.split_whitespace().next())
        .is_some_and(|w| w.len() > 1 && w.ends_with(':') && w != "RED:" && w != "GREEN:")
}

/// What the rules before the build read.
pub struct Facts<'a> {
    /// The folder key of the ticket.
    pub key: &'a str,
    pub config: &'a Config,
    pub state: &'a State,
    pub sections: &'a [Section],
    /// The `stage` of each record of `findings.jsonl`.
    pub finding_stages: &'a [String],
    /// The blocking findings of `findings.jsonl` (STP-23).
    pub blocking: &'a [Blocking],
    /// The finding records of `findings.jsonl`, all of them (STP-75): `standing` reads the Criteria records.
    pub records: &'a [serde_json::Map<String, serde_json::Value>],
    /// The code-review round of the ticket (STP-24): 0 when none ran.
    pub review_round: u64,
    /// Whether a patch finding of round 1 exists (STP-24).
    pub patch_finding: bool,
    /// Whether the newest code review round has a patch finding (STP-36).
    pub patch_round: bool,
    /// Whether the page of the waiting sections is fresh (STP-32 AC-9).
    pub page_fresh: bool,
    /// The touched requirements of the Description Delta that changed since the confirmation (STP-72).
    pub stale_spec: &'a [String],
    /// Whether the Description has a Delta with a finding (STP-72 AC-16).
    pub delta_broken: bool,
    /// The history facts; `None` until the caller has read the history.
    pub history: Option<&'a History>,
}

/// The ticket file, relative to the repository root.
pub fn ticket_path(key: &str) -> String {
    format!(".stapel/tickets/{key}/ticket.md")
}

/// A section found once whose body is neither empty nor `TODO`.
fn written(sections: &[Section], title: &str) -> bool {
    find(sections, title)
        .found()
        .is_some_and(|body| !matches!(body.trim(), "" | "TODO"))
}

/// `written` for the Review section, judged on its text without the generated block.
fn review_written(sections: &[Section], title: &str) -> bool {
    find(sections, title).found().is_some_and(|body| {
        !matches!(
            crate::review_block::body_without_block(body).trim(),
            "" | "TODO"
        )
    })
}

/// The label of a Plan step line: digits, at most one lowercase letter, `.` and a space, at the
/// first column. `1c.` gives `step 1c`.
pub fn step_label(line: &str) -> Option<String> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = &line[digits..];
    let letter = if rest.starts_with(|c: char| c.is_ascii_lowercase()) {
        1
    } else {
        0
    };
    rest[letter..].strip_prefix(". ")?;
    Some(format!("step {}{}", &line[..digits], &rest[..letter]))
}

/// The labels of the Plan steps, in Plan order, repeats included.
pub fn plan_steps(plan: &str) -> Vec<String> {
    plan.lines().filter_map(step_label).collect()
}

/// Whether the first line of the Plan that starts with `Route:` has `light` as its first word.
pub fn is_light(plan: &str) -> bool {
    plan.lines()
        .find_map(|line| line.strip_prefix("Route:"))
        .and_then(|rest| rest.split_whitespace().next())
        .is_some_and(|word| {
            word.trim_end_matches([',', '.', ';', ':'])
                .eq_ignore_ascii_case("light")
        })
}

/// The facts about a Plan with no step or with a label twice.
pub fn plan_faults(plan: &str) -> Vec<String> {
    let labels = plan_steps(plan);
    if labels.is_empty() {
        return vec!["the Plan has no steps".into()];
    }
    let mut seen: Vec<&String> = Vec::new();
    let mut twice: Vec<&String> = Vec::new();
    for label in &labels {
        if seen.contains(&label) && !twice.contains(&label) {
            twice.push(label);
        }
        seen.push(label);
    }
    twice
        .into_iter()
        .map(|label| format!("the Plan names {label} twice"))
        .collect()
}

/// The history facts of AC-11 to AC-13 and the action of AC-11 to AC-20.
///
/// `plan` is `None` when no section of id `plan` is configured: no Plan step is read (AC-21).
fn history_action(
    f: &Facts,
    h: &History,
    plan: Option<&str>,
    wait: &[String],
    unsettled: bool,
    facts: &mut Vec<String>,
) -> Action {
    let path = ticket_path(f.key);
    let labels = plan.map(plan_steps).unwrap_or_default();
    let outside: Vec<&String> = if plan.is_some() {
        h.labels.iter().filter(|l| !labels.contains(l)).collect()
    } else {
        Vec::new()
    };
    for label in &outside {
        facts.push(format!("history has {label}, the Plan does not"));
    }
    for fault in &h.faults {
        facts.push(format!(
            "{}: {} at {} — {}",
            fault.label, fault.outcome, fault.sha, fault.reason
        ));
    }
    if let Some(sha) = &h.check_fail {
        facts.push(format!("check fails at {sha}"));
    }
    if !outside.is_empty() {
        let title = f
            .config
            .section("plan")
            .map_or("Plan", |d| d.title.as_str());
        return Action::new(
            "write-section",
            Some(title.to_string()),
            Some(Target::Path(path)),
        );
    }
    if let Some(fault) = h.faults.first() {
        return Action::new(
            "fix-history",
            Some(fault.label.clone()),
            Some(Target::Command(format!("stapel check --history {}", f.key))),
        );
    }
    if h.check_fail.is_some() && h.pyramid_accept {
        return Action::new(
            "accept-pyramid",
            None,
            Some(Target::Command(format!(
                "stapel pyramid accept {} --reason \"<text>\"",
                f.key
            ))),
        );
    }
    if h.check_fail.is_some() && h.pyramid_rerun {
        return Action::new(
            "run-check",
            None,
            Some(Target::Command(format!("stapel check {}", f.key))),
        );
    }
    if h.check_fail.is_some() {
        return Action::new(
            "fix-check",
            None,
            Some(Target::Path(format!(
                ".stapel/tickets/{}/runs.jsonl",
                f.key
            ))),
        );
    }
    // The target of a step action: the brief command once the caller has assembled the brief of a
    // Plan step; a refusing brief is a fact and the action is `write-section` of the Plan.
    let step_action = |name: &'static str, label: &String, facts: &mut Vec<String>| {
        let brief = h.brief.as_ref().filter(|(l, _)| l == label);
        let step = label.strip_prefix("step ");
        match (plan.is_some() && labels.contains(label), brief, step) {
            (true, Some((_, Some(refusal))), _) => {
                facts.push(format!("brief of {label}: {refusal}"));
                let title = f
                    .config
                    .section("plan")
                    .map_or("Plan", |d| d.title.as_str());
                Action::new(
                    "write-section",
                    Some(title.to_string()),
                    Some(Target::Path(path.clone())),
                )
            }
            (true, Some((_, None)), Some(step)) => Action::new(
                name,
                Some(label.clone()),
                Some(Target::Command(format!("stapel brief {} {step}", f.key))),
            ),
            _ => Action::new(name, Some(label.clone()), Some(Target::Path(path.clone()))),
        }
    };
    // A Stopped step is not built: `wait` takes the place of its build action (STP-79 AC-12).
    let stop_wait = || {
        Action::new(
            "wait",
            None,
            Some(Target::Command(h.stop_for.clone().unwrap_or_default())),
        )
    };
    if let Some(label) = &h.open_red {
        if h.stopped.contains(label) {
            return stop_wait();
        }
        return step_action("green-step", label, facts);
    }
    // A word commit closes a step that has no RED and no GREEN (AC-15). A free step comes before a
    // Stopped one.
    let is_open = |l: &&String| {
        !h.greens.contains(*l)
            && (h.labels.contains(*l) || !h.subjects.iter().any(|s| closes_step(f.key, l, s)))
    };
    let open = labels
        .iter()
        .filter(is_open)
        .find(|l| !h.stopped.contains(*l))
        .or_else(|| labels.iter().find(is_open));
    match open {
        Some(label) if h.labels.contains(label) => {
            if h.stopped.contains(label) {
                stop_wait()
            } else {
                step_action("green-step", label, facts)
            }
        }
        Some(label) => {
            // The step point (STP-35 AC-14): after a GREEN, the next step waits for a check of
            // level `steps`; a dirty tree is committed first.
            let step_point = f.config.check.as_ref().is_some_and(|c| {
                c.points
                    .as_ref()
                    .is_none_or(|p| p.iter().any(|w| w == "step"))
            });
            let after_green = h.labels.last().is_some_and(|l| h.greens.contains(l));
            if step_point && after_green && h.check_configured && !h.check_pass {
                if !h.dirty.is_empty() {
                    let first: Vec<&str> = h.dirty.iter().take(5).map(String::as_str).collect();
                    facts.push(format!("uncommitted changes: {}", first.join(", ")));
                    return Action::new(
                        "commit",
                        None,
                        Some(Target::Command("git status".to_string())),
                    );
                }
                return Action::new(
                    "run-check",
                    None,
                    Some(Target::Command(format!(
                        "stapel check {} --level steps",
                        f.key
                    ))),
                );
            }
            if h.stopped.contains(label) {
                stop_wait()
            } else {
                step_action("build-step", label, facts)
            }
        }
        None => {
            let action = after_the_steps(f, h, wait, unsettled, facts);
            // A Stop that names steps still holds the close once every step is done (AC-13).
            if h.stop_for.is_some()
                && matches!(action.name, "run-check" | "code-review" | "close")
            {
                stop_wait()
            } else {
                action
            }
        }
    }
}

/// The rules once every Plan step is done (STP-20 AC-16 to AC-20).
fn after_the_steps(
    f: &Facts,
    h: &History,
    wait: &[String],
    unsettled: bool,
    facts: &mut Vec<String>,
) -> Action {
    if !h.dirty.is_empty() {
        let first: Vec<&str> = h.dirty.iter().take(5).map(String::as_str).collect();
        facts.push(format!("uncommitted changes: {}", first.join(", ")));
        return Action::new(
            "commit",
            None,
            Some(Target::Command("git status".to_string())),
        );
    }
    if let Some(base) = &h.merge_main {
        return Action::new(
            "merge-main",
            None,
            Some(Target::Command(format!("git merge {base}"))),
        );
    }
    // The criteria review (STP-75 AC-12): a Held ticket whose Spec text has no Criteria record yet.
    if unsettled {
        return Action::new(
            "criteria-review",
            None,
            Some(Target::Command(format!(
                "stapel review start {} --stage criteria",
                f.key
            ))),
        );
    }
    // The review point (STP-35 AC-15): a current pass at the level of `[check] level` or higher.
    let rank = |level: &str| match level {
        "steps" => 0,
        "head" => 1,
        _ => 2,
    };
    let pass_rank = h.check_level.as_deref().map(rank);
    if let Some(check) = f.config.check.as_ref()
        && h.check_configured
        && check
            .points
            .as_ref()
            .is_none_or(|p| p.iter().any(|w| w == "review"))
        && pass_rank.is_none_or(|r| r < rank(check.level.as_deref().unwrap_or("head")))
    {
        return Action::new(
            "run-check",
            None,
            Some(Target::Command(format!("stapel check {}", f.key))),
        );
    }
    // The close needs a current pass at `head` or `full` (AC-16), whatever the points.
    let need_head = || {
        (h.check_configured && pass_rank.is_none_or(|r| r < 1)).then(|| {
            Action::new(
                "run-check",
                None,
                Some(Target::Command(format!(
                    "stapel check {} --level head",
                    f.key
                ))),
            )
        })
    };
    let merge_review = || {
        h.merge_review.as_ref().map(|_| {
            Action::new(
                "code-review",
                None,
                Some(Target::Command(format!(
                    "stapel review start {} --round merge",
                    f.key
                ))),
            )
        })
    };
    // A provisional section waits for the `stapel ok` before the Summary and the close (STP-36 AC-4).
    let confirmation = |facts: &mut Vec<String>| {
        facts.extend(wait.iter().cloned());
        if f.page_fresh {
            Action::new(
                "confirm",
                None,
                Some(Target::Command(format!("stapel ok {}", f.key))),
            )
        } else {
            Action::new(
                "write-page",
                None,
                Some(Target::Command(format!("stapel page {}", f.key))),
            )
        }
    };
    // At the level `spec` a written Review is no code review: a record of a whole round must exist
    // (a merge round alone is none), and a HIGH or MEDIUM `patch` finding, of a merge round too, needs
    // a later whole round (STP-75 AC-26).
    let due = crate::contract::is_spec_level(f.config)
        .then(|| crate::review::due_round(f.records))
        .flatten();
    for (id, name) in [("review", "code-review"), ("summary", "write-summary")] {
        if id == "review"
            && let Some(round) = due
            && f.config.section("review").is_some()
        {
            return Action::new(
                name,
                None,
                Some(Target::Command(format!(
                    "stapel review start {} --round {round}",
                    f.key
                ))),
            );
        }
        if id == "summary" {
            if let Some(action) = need_head() {
                return action;
            }
            if let Some(action) = merge_review() {
                return action;
            }
            if !wait.is_empty() {
                return confirmation(facts);
            }
        }
        if let Some(def) = f.config.section(id)
            && !(if id == "review" {
                review_written(f.sections, &def.title)
            } else {
                written(f.sections, &def.title)
            })
        {
            let target = match (id, crate::review::next_round(f.review_round, f.patch_finding)) {
                ("review", Some(round)) => {
                    Target::Command(format!("stapel review start {} --round {round}", f.key))
                }
                _ => Target::Path(ticket_path(f.key)),
            };
            return Action::new(name, None, Some(target));
        }
    }
    if let Some(action) = need_head() {
        return action;
    }
    if let Some(action) = merge_review() {
        return action;
    }
    if !wait.is_empty() {
        return confirmation(facts);
    }
    Action::new(
        "close",
        None,
        Some(Target::Command(format!("stapel close {} --reason \"<text>\"", f.key))),
    )
}

pub fn decide(f: &Facts) -> Decision {
    let path = ticket_path(f.key);
    if f.state.closed.is_some() {
        return Decision {
            facts: Vec::new(),
            action: Action::new("closed", None, None),
            needs_history: false,
        };
    }

    let confirmed: Vec<_> = f
        .config
        .sections
        .iter()
        .filter(|s| s.owner != "generated")
        .collect();
    let mut facts = Vec::new();
    // The first confirmed section that is not written; the Plan also needs steps, each label once.
    let mut unwritten = None;
    for def in &confirmed {
        let mut ok = written(f.sections, &def.title);
        if find(f.sections, &def.title) == Lookup::Duplicated {
            facts.push(format!("{} is duplicated", def.title));
        }
        if ok
            && def.id == "plan"
            && let Some(plan) = find(f.sections, &def.title).found()
        {
            let faults = plan_faults(plan);
            ok = faults.is_empty();
            facts.extend(faults);
        }
        if !ok && unwritten.is_none() {
            unwritten = Some(def.title.clone());
        }
    }

    // The confirmation facts (AC-9); they are printed only with the action `confirm`.
    let mut confirm_facts = Vec::new();
    for def in &confirmed {
        match latest(f.state, &def.id) {
            None => confirm_facts.push(format!("{} not confirmed", def.id)),
            Some(c) => {
                for reason in freshness(f.config, f.sections, c) {
                    confirm_facts.push(format!(
                        "{} confirmation is stale: {}",
                        def.id,
                        reason.describe(c)
                    ));
                }
                if def.id == "description" {
                    confirm_facts.extend(
                        f.stale_spec
                            .iter()
                            .map(|id| format!("description: requirement {id} changed since confirmed")),
                    );
                }
            }
        }
    }
    // The level `spec` (STP-75 AC-4, AC-5): a Held ticket waits for no confirmation and shows no
    // provisional fact; a ticket whose Contract changed waits, with a fact for each part.
    let standing = crate::contract::standing(f.config, f.sections, f.state, f.records);
    let held = matches!(standing, crate::contract::Standing::Held { .. });
    let unsettled = matches!(standing, crate::contract::Standing::Held { settled: false });
    // A Rejected change whose fate is no question for the person: the Spec is to be written (AC-13).
    let criteria_facts: Vec<String> = match &standing {
        crate::contract::Standing::Waits(waits) => waits
            .iter()
            .filter(|w| w.starts_with("criteria finding "))
            .cloned()
            .collect(),
        _ => Vec::new(),
    };
    if held {
        // Only the requirements of the Delta that changed in the tree stay, as at the level `all`.
        confirm_facts.retain(|fact| {
            fact.starts_with("description: requirement ") && fact.ends_with(" changed since confirmed")
        });
    }
    let provisional = !held
        && !matches!(standing, crate::contract::Standing::Waits(_))
        && provisional(f.config, f.sections, f.state, f.patch_round);
    if let crate::contract::Standing::Waits(contract_facts) = standing {
        confirm_facts.extend(contract_facts);
    }
    let unconfirmed = !confirm_facts.is_empty() && !provisional;
    let waiting: Vec<&str> = confirmed
        .iter()
        .filter(|def| match latest(f.state, &def.id) {
            None => !held,
            Some(c) => {
                (!held && !freshness(f.config, f.sections, c).is_empty())
                    || (def.id == "description" && !f.stale_spec.is_empty())
            }
        })
        .map(|def| def.id.as_str())
        .collect();
    let provisional_fact = format!(
        "provisional: {} wait for stapel ok {} before the close",
        waiting.join(", "),
        f.key
    );

    let plan = f
        .config
        .section("plan")
        .and_then(|def| find(f.sections, &def.title).found());
    let plan_is_light = plan.is_some_and(is_light);
    let broken = crate::contract::broken_facts(f.config, f.sections);
    let mut needs_history = false;
    let mut notes: Vec<String> = Vec::new();
    let action = if !written(f.sections, "Description")
        || !find(f.sections, "Description")
            .found()
            .is_some_and(|body| body.lines().any(|l| l.trim_end() == "### Frame"))
    {
        Action::new("write-frame", None, Some(Target::Path(path)))
    } else if let Some(title) = unwritten {
        Action::new("write-section", Some(title), Some(Target::Path(path)))
    } else if f.delta_broken && waiting.contains(&"description") {
        facts.push(format!(
            "description: the spec delta has findings; run stapel lint {}",
            f.key
        ));
        Action::new("write-section", Some("Description".to_string()), Some(Target::Path(path)))
    } else if !broken.is_empty() {
        // A missing or doubled Contract part is written first, before and after the first `stapel ok`
        // (STP-75 AC-5): a confirmation or a page cannot repair it.
        facts.extend(broken);
        Action::new("write-section", Some("Description".to_string()), Some(Target::Path(path)))
    } else if !plan_is_light
        && f.state.confirmations.is_empty()
        && !f.finding_stages.iter().any(|s| s == "spec-review")
    {
        Action::new("spec-review", None, Some(Target::Path(path)))
    } else if !f.blocking.is_empty() {
        facts.extend(f.blocking.iter().take(10).map(|b| b.line.clone()));
        if f.blocking.len() > 10 {
            facts.push(format!("and {} more", f.blocking.len() - 10));
        }
        let name = if f.blocking.iter().any(|b| b.persons) {
            "ask-human"
        } else {
            "triage"
        };
        Action::new(
            name,
            None,
            Some(Target::Path(format!(
                ".stapel/tickets/{}/findings.jsonl",
                f.key
            ))),
        )
    } else if !criteria_facts.is_empty() {
        facts.extend(criteria_facts);
        let title = f.config.section("spec").map_or("Spec", |d| d.title.as_str());
        Action::new(
            "write-section",
            Some(title.to_string()),
            Some(Target::Path(path)),
        )
    } else if unconfirmed {
        facts.extend(confirm_facts);
        if f.page_fresh {
            Action::new(
                "confirm",
                None,
                Some(Target::Command(format!("stapel ok {}", f.key))),
            )
        } else {
            Action::new(
                "write-page",
                None,
                Some(Target::Command(format!("stapel page {}", f.key))),
            )
        }
    } else if let Some(h) = f.history {
        let wait: &[String] = if provisional { &confirm_facts } else { &[] };
        let action = history_action(f, h, plan, wait, unsettled, &mut facts);
        // At the close point the action asks for the confirmation: no provisional fact (AC-4).
        let builds = !matches!(action.name, "write-page" | "confirm");
        notes.extend(
            (provisional && builds && !waiting.is_empty()).then(|| provisional_fact.clone()),
        );
        action
    } else {
        // The rules that read history come next; the caller reads it and decides again.
        needs_history = true;
        let first = plan.and_then(|plan| plan_steps(plan).into_iter().next());
        Action::new("build-step", first, Some(Target::Path(path)))
    };
    let mut facts: Vec<String> = facts.into_iter().map(|s| format!("blocked: {s}")).collect();
    facts.extend(notes);
    Decision {
        facts,
        action,
        needs_history,
    }
}
