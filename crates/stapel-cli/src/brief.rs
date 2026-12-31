//! `stapel brief KEY STEP`: the brief of one Plan step (STP-21). Writes nothing.

use crate::fail::Fail;
use crate::repo;
use stapel_core::brief::assemble;
use stapel_core::ticket::read;
use stapel_core::tickets::{Status, resolve};

/// `STEP` is digits followed by at most one lowercase ASCII letter (`2`, `2c`).
fn step_is_well_formed(step: &str) -> bool {
    let digits = step.trim_end_matches(|c: char| c.is_ascii_lowercase());
    let letters = step.len() - digits.len();
    letters <= 1 && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

/// Print the brief of one Plan step to a builder. Writes nothing.
#[derive(clap::Args)]
pub struct Args {
    /// The ticket key.
    key: String,
    /// The Plan step, such as `2` or `2c`.
    step: String,
}

/// Runs `stapel brief`; a plain error text exits 1 through `fail::finish`.
pub fn command(args: Args) -> std::process::ExitCode {
    let Args { key, step } = args;
    crate::fail::finish(run(&key, &step))
}

pub fn run(key: &str, step: &str) -> Result<(), Fail> {
    if !step_is_well_formed(step) {
        return Err(Fail::refused(format!(
            "STEP must be digits followed by at most one lowercase letter, e.g. 2 or 2c: {step}"
        )));
    }
    let (root, config) = repo::open().map_err(Fail::failed)?;
    let ticket = resolve(&root, Some(key)).map_err(Fail::refused)?;
    let state = match &ticket.status {
        Status::Open(state) | Status::Closed(state) => state,
        Status::Legacy(_) => {
            return Err(Fail::failed(format!(
                "ticket {} is in the STP-1 format; it has no brief",
                ticket.key
            )));
        }
        Status::Unreadable(reason) => return Err(Fail::failed(reason.clone())),
    };
    let text = read(&ticket.dir.join("ticket.md")).map_err(Fail::failed)?;
    let plan_title = match config.section("plan") {
        Some(def) => def.title.clone(),
        None => {
            return Err(Fail::failed(format!(
                "the Plan of {} has no step {step}",
                ticket.key
            )));
        }
    };
    // A missing `findings.jsonl` gives no finding prefix; one that cannot be read as a whole refuses.
    let path = ticket.dir.join("findings.jsonl");
    let findings = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            return Err(Fail::failed(format!("cannot read {}: {e}", path.display())));
        }
    };
    let brief = assemble(
        &text,
        &ticket.key,
        step,
        state.base.as_deref(),
        &plan_title,
        &findings,
        &stapel_index::adapters()
            .iter()
            .flat_map(|a| a.extensions.iter().copied())
            .collect::<Vec<&str>>(),
    )
    .map_err(Fail::failed)?;
    say_raw!("{brief}{}", parallel_part(&root, &ticket.key, step));
    Ok(())
}

/// The last part of the brief (STP-79 AC-16): `## Parallel tickets` with the `warning:` and the
/// `blocked:` lines that concern `step`; one that names no step concerns every step. It is empty
/// when `key` is not the ticket of the branch or no line concerns the step. The size limit of the
/// brief does not count it.
fn parallel_part(root: &std::path::Path, key: &str, step: &str) -> String {
    if stapel_core::tickets::branch_ticket(root).is_none_or(|own| own.key != key) {
        return String::new();
    }
    let concerns = |steps: &[String]| steps.is_empty() || steps.iter().any(|s| s == step);
    let mut lines: Vec<String> = stapel_core::parallel::warnings(root)
        .iter()
        .filter(|w| concerns(&w.steps))
        .map(|w| w.line())
        .collect();
    lines.extend(
        stapel_core::parallel::waits(root)
            .iter()
            .filter(|w| concerns(&w.steps))
            .map(|w| format!("blocked: {}", w.line())),
    );
    if lines.is_empty() {
        return String::new();
    }
    format!("\n## Parallel tickets\n{}\n", lines.join("\n"))
}
