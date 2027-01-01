//! `stapel hook pre-tool-use`: reads a Claude Code PreToolUse payload from stdin.
//! `stapel hook post-tool-use`: the history check after an agent's commit (STP-14).

use stapel_core::guard::{Decision, HookInput, decide, holds_git_commit, stapel_root};
use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

/// Hook entry points called by Claude Code; not meant to be run by hand.
#[derive(clap::Args)]
pub struct Args {
    #[command(subcommand)]
    action: Action,
}

#[derive(clap::Subcommand)]
enum Action {
    /// Decide on a tool call: exit 0 allows it, exit 2 blocks it with the reason on stderr.
    PreToolUse,
    /// After a commit in a Bash call: exit 2 with the history faults on stderr, else silent.
    PostToolUse,
    /// At session start: the skill line and `stapel next` in a stapel repository, else silent.
    SessionStart,
    /// When a subagent stops: its token records into the ticket's journal; silent, exit 0.
    SubagentStop,
    /// When a turn ends: the main transcript's token records, at most every 10 minutes; silent, exit 0.
    Stop,
    /// When a session ends: the rest of the main transcript's token records; silent, exit 0.
    SessionEnd,
}

/// Runs `stapel hook`.
pub fn command(args: Args) -> ExitCode {
    match args.action {
        Action::PreToolUse => pre_tool_use(),
        Action::PostToolUse => post_tool_use(),
        Action::SessionStart => session_start(),
        Action::SubagentStop => subagent_stop(),
        Action::Stop => stop(),
        Action::SessionEnd => session_end(),
    }
}

/// Claude Code blocks the tool call on this exit code and shows stderr to the agent.
const DENY: u8 = 2;

/// The time the decision of `stapel hook pre-tool-use` may take, input and `git` included.
const PRE_LIMIT: std::time::Duration = std::time::Duration::from_secs(8);

/// The decision runs in a thread; the call is denied when it is not there within `PRE_LIMIT`.
/// The thread may live on until the process ends.
pub fn pre_tool_use() -> ExitCode {
    let (sender, receiver) = std::sync::mpsc::channel();
    let spawned = std::thread::Builder::new().spawn(move || {
        let _ = sender.send(pre_tool_use_run());
    });
    if spawned.is_err() {
        return deny("the check could not start; the call is denied");
    }
    match receiver.recv_timeout(PRE_LIMIT) {
        Ok(code) => code,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            deny("the check took longer than 8 seconds; the call is denied")
        }
        Err(_) => deny("internal error in the check; the call is denied"),
    }
}

fn pre_tool_use_run() -> ExitCode {
    let mut text = String::new();
    let input = std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|e| format!("hook input could not be read: {e}"))
        .and_then(|_| HookInput::parse(&text));
    let input = match input {
        Ok(input) => input,
        Err(reason) => return deny(&reason),
    };

    let cwd = std::env::current_dir().unwrap_or_default();
    let project_dir = std::env::var_os("CLAUDE_PROJECT_DIR").map(std::path::PathBuf::from);
    let _ = stapel_core::dialog::SET_PROPOSER.set(crate::upkeep::dialog_proposal);
    let _ = stapel_core::dialog::NEXT_ACTION.set(crate::next::action_of);
    // Claude Code lets the call through on any exit code but 2, so a panic must not escape.
    std::panic::set_hook(Box::new(|_| {}));
    let decision = std::panic::catch_unwind(|| decide(&input, &cwd, project_dir.as_deref()));
    match decision {
        Ok(Decision::Allow) => ExitCode::SUCCESS,
        Ok(Decision::Ask { reason, command }) => {
            let mut updated = input.tool_input.clone();
            updated["command"] = serde_json::Value::String(command);
            let answer = serde_json::json!({
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "ask",
                    "permissionDecisionReason": reason,
                    "updatedInput": updated,
                }
            });
            say!("{answer}");
            ExitCode::SUCCESS
        }
        Ok(Decision::AllowAs(command)) => {
            // The word of the command comes right after the program, before any free text of it.
            let first = |word: &str| command.find(word).unwrap_or(usize::MAX);
            let reason = if first(" ledger add ") < first(" close ") {
                "stapel: the person's answer permits this record"
            } else {
                "stapel: the close needs no dialog"
            };
            let mut updated = input.tool_input.clone();
            updated["command"] = serde_json::Value::String(command);
            let answer = serde_json::json!({
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "allow",
                    "permissionDecisionReason": reason,
                    "updatedInput": updated,
                }
            });
            say!("{answer}");
            ExitCode::SUCCESS
        }
        Ok(Decision::AskEdit(reason)) => {
            let answer = serde_json::json!({
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "ask",
                    "permissionDecisionReason": reason,
                }
            });
            say!("{answer}");
            ExitCode::SUCCESS
        }
        Ok(Decision::Deny(reason)) => deny(&reason),
        Err(_) => deny("internal error in the check; the call is denied"),
    }
}

/// `stapel hook session-start` (STP-22): in a stapel repository, the skill line and, when
/// `stapel next` succeeds there, `stapel next:` and its text. Stdin is read for the payload's
/// `cwd` (the hook root); a run from a terminal waits for input. Everything else, a panic
/// included, prints nothing more and exits 0.
pub fn session_start() -> ExitCode {
    std::panic::set_hook(Box::new(|_| {}));
    let root = std::panic::catch_unwind(|| {
        let mut text = String::new();
        let _ = std::io::stdin().read_to_string(&mut text);
        let payload = serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);
        token_root(&payload)
    });
    let Ok(Some(root)) = root else {
        return ExitCode::SUCCESS;
    };
    say!("This repository follows the stapel process: load the skill stapel and follow it.");
    if let Ok(Ok(lines)) = std::panic::catch_unwind(|| crate::next::text_at(&root)) {
        say!("stapel next:");
        for line in lines {
            say!("{line}");
        }
    }
    ExitCode::SUCCESS
}

/// The hook events `stapel hook post-tool-use` answers (STP-14 AC-11, AC-19).
const POST_EVENTS: [&str; 2] = ["PostToolUse", "PostToolUseFailure"];

/// `stapel hook post-tool-use` (STP-14): after a commit command in a Bash call, the hook faults
/// of the ticket that `HEAD` names, as `additionalContext` in JSON on stdout with exit 0. Every
/// other case, an error or a panic included, prints nothing and exits 0: advice, not a guard.
pub fn post_tool_use() -> ExitCode {
    std::panic::set_hook(Box::new(|_| {}));
    let answer = std::panic::catch_unwind(|| {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).ok()?;
        let (event, root) = hook_repository(&text)?;
        let mut lines = crate::check::hook_faults(&root).unwrap_or_default();
        stapel_core::parallel::prune_stops(&root);
        let trials = if stapel_core::parallel::operation_in_progress(&root) {
            Vec::new()
        } else {
            stapel_core::parallel::trial_merges(&root)
        };
        for trial in trials {
            match trial {
                stapel_core::parallel::Trial::Conflict {
                    later,
                    earlier,
                    files,
                } => lines.push(format!(
                    "stapel: {later} conflicts with {earlier} in {}; the one merged second solves it",
                    files.join(", ")
                )),
                stapel_core::parallel::Trial::StopNotWritten(why) => {
                    lines.push(format!("stop not written: {why}"));
                }
                _ => {}
            }
        }
        if lines.is_empty() {
            return None;
        }
        Some(serde_json::json!({
            "hookSpecificOutput": {
                "hookEventName": event,
                "additionalContext": lines.join("\n"),
            }
        }))
    });
    if let Ok(Some(answer)) = answer {
        say!("{answer}");
    }
    ExitCode::SUCCESS
}

/// The payload's hook event and the stapel root of the hook repository when the payload is a
/// PostToolUse or PostToolUseFailure payload of a Bash call with a commit command: the hook root
/// of the payload (`token_root`).
fn hook_repository(text: &str) -> Option<(String, PathBuf)> {
    let payload: serde_json::Value = serde_json::from_str(text).ok()?;
    let event = payload.get("hook_event_name")?.as_str()?;
    if !POST_EVENTS.contains(&event) {
        return None;
    }
    if payload.get("tool_name")?.as_str()? != "Bash" {
        return None;
    }
    let command = payload.get("tool_input")?.get("command")?.as_str()?;
    if !holds_git_commit(command) {
        return None;
    }
    Some((event.to_string(), token_root(&payload)?))
}

fn deny(reason: &str) -> ExitCode {
    warn!("stapel: {reason}");
    ExitCode::from(DENY)
}

/// The default `[roles]` rows, used when `stapel.toml` has no table (STP-26).
const DEFAULT_ROLES: [(&str, &str); 5] = [
    ("stapel-builder", "builder"),
    ("stapel-drift", "drift"),
    ("stapel-external-reviewer", "external"),
    ("stapel-reviewer", "reviewer"),
    ("stapel-spec-reviewer", "reviewer"),
];

/// The root of the hook repository: the stapel root of the input's `cwd`, else of
/// `CLAUDE_PROJECT_DIR`, else of the working directory. An empty source is absent; a `cwd`
/// outside a stapel repository gives way to the next source, the other sources do not.
fn token_root(payload: &serde_json::Value) -> Option<PathBuf> {
    let here = std::env::current_dir().ok()?;
    let from_cwd = payload
        .get("cwd")
        .and_then(|c| c.as_str())
        .filter(|c| !c.is_empty())
        .and_then(|c| stapel_root(&here.join(c)));
    if from_cwd.is_some() {
        return from_cwd;
    }
    let source = match std::env::var_os("CLAUDE_PROJECT_DIR").filter(|d| !d.is_empty()) {
        Some(dir) => here.join(dir),
        None => here,
    };
    stapel_root(&source)
}

/// The agent type as shown in a note: each control character as one space, cut to 64 characters.
fn shown_type(agent_type: &str) -> String {
    agent_type
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(64)
        .collect()
}

/// `stapel hook subagent-stop` (STP-26): one `measured` record per model for the subagent
/// transcript, into the one open ticket. Prints nothing and exits 0 in every case.
pub fn subagent_stop() -> ExitCode {
    std::panic::set_hook(Box::new(|_| {}));
    let _ = std::panic::catch_unwind(|| -> Option<()> {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).ok()?;
        let payload: serde_json::Value = serde_json::from_str(&text).ok()?;
        let agent_type = payload.get("agent_type")?.as_str()?;
        let path = PathBuf::from(payload.get("agent_transcript_path")?.as_str()?);
        let root = token_root(&payload)?;
        let config = crate::repo::load(&root).ok()?;
        let (role, note) = match &config.roles {
            Some(table) => table.get(agent_type).map(|r| (r.as_str(), false)),
            None => DEFAULT_ROLES
                .iter()
                .find(|(t, _)| *t == agent_type)
                .map(|(_, r)| (*r, false)),
        }
        .unwrap_or(("research", true));
        let note = note.then(|| format!("agent type {}", shown_type(agent_type)));
        let tokens = crate::tokens::hook_records(
            &root,
            &path,
            role,
            note.as_deref(),
            "subagent-stop",
            crate::tokens::Reach::All,
        );
        // The Seen reviews come after the token record, and a fault of the one does not stop the other
        // (STP-80 AC-23).
        let seen = stapel_core::seen::record(&root, agent_type, &path);
        tokens.or(seen)
    });
    ExitCode::SUCCESS
}

/// `stapel hook stop` and `stapel hook session-end` (STP-26): the main transcript's unrecorded
/// part with the role `orchestrator`. `stop` waits 10 minutes after the transcript's last record
/// and ends at the last complete message; `session-end` takes everything. Prints nothing and
/// exits 0 in every case.
fn main_transcript_hook(name: &str, reach: crate::tokens::Reach) -> ExitCode {
    std::panic::set_hook(Box::new(|_| {}));
    let _ = std::panic::catch_unwind(|| -> Option<()> {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).ok()?;
        let payload: serde_json::Value = serde_json::from_str(&text).ok()?;
        let path = PathBuf::from(payload.get("transcript_path")?.as_str()?);
        let root = token_root(&payload)?;
        crate::repo::load(&root).ok()?;
        crate::tokens::hook_records(&root, &path, "orchestrator", None, name, reach)
    });
    ExitCode::SUCCESS
}

pub fn stop() -> ExitCode {
    main_transcript_hook("stop", crate::tokens::Reach::Stop)
}

pub fn session_end() -> ExitCode {
    main_transcript_hook("session-end", crate::tokens::Reach::All)
}
