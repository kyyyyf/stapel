//! The PreToolUse guard behind `stapel hook pre-tool-use`.
//!
//! The push check reads only the literal command text. It is the first layer; the second is the
//! git `pre-push` hook that `stapel init` installs, which refuses any push from a shell where
//! Claude Code has set `CLAUDECODE`, however the push was started.

use crate::config::Config;
use crate::shell_writes::{Dir, Nested, NestedKind, cd_target, is_open_path, runs_shell};
use serde::Deserialize;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

/// The part of a Claude Code PreToolUse payload the guard looks at.
#[derive(Debug, Deserialize)]
pub struct HookInput {
    pub tool_name: String,
    #[serde(default)]
    pub tool_input: serde_json::Value,
    pub cwd: Option<PathBuf>,
    /// Claude Code's permission mode, e.g. `default`, `acceptEdits`, `auto`, `plan`.
    #[serde(default)]
    pub permission_mode: Option<String>,
    /// Present only inside a subagent (Claude Code); absent in the main session.
    #[serde(default)]
    pub agent_id: Option<String>,
    /// The session record of the main agent (STP-76: the guard reads the person's answer there).
    #[serde(default)]
    pub transcript_path: Option<PathBuf>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Deny(String),
    /// Show the person the permission dialog with `reason`; on "yes" run `command` instead.
    Ask {
        reason: String,
        command: String,
    },
    /// Show the person the permission dialog with `reason`; the tool input stays as it came.
    AskEdit(String),
    /// Let the call run with no dialog, with `command` instead of the original one (STP-75 AC-14).
    AllowAs(String),
}

const TOML_ASK_REASON: &str =
    "an edit of .stapel/stapel.toml: the person confirms it in this dialog";

/// The text `.stapel/stapel.toml` would have after the tool call, or `None` when the call does
/// not apply (an Edit whose `old_string` is not found once, or once with `replace_all`).
fn edited_text(tool: &str, input: &serde_json::Value, current: &str) -> Option<String> {
    fn replace(
        text: &str,
        old: &serde_json::Value,
        new: &serde_json::Value,
        all: &serde_json::Value,
    ) -> Option<String> {
        let (old, new) = (old.as_str()?, new.as_str()?);
        let found = if old.is_empty() {
            0
        } else {
            text.matches(old).count()
        };
        let all = all.as_bool().unwrap_or(false);
        if found == 0 || (found > 1 && !all) {
            return None;
        }
        Some(text.replace(old, new))
    }
    match tool {
        "Write" => input["content"].as_str().map(str::to_string),
        "Edit" => replace(
            current,
            &input["old_string"],
            &input["new_string"],
            &input["replace_all"],
        ),
        "MultiEdit" => {
            let mut text = current.to_string();
            for edit in input["edits"].as_array()? {
                text = replace(
                    &text,
                    &edit["old_string"],
                    &edit["new_string"],
                    &edit["replace_all"],
                )?;
            }
            Some(text)
        }
        _ => None,
    }
}

/// The dialog for an edit of `.stapel/stapel.toml` by the main agent in a dialog mode, when the
/// file it would leave loads. Every other case is `None`: the denial stands.
fn toml_edit_ask(input: &HookInput, target: &Path, shell: bool) -> Option<Decision> {
    let root = stapel_root(target)?;
    let rel = target.strip_prefix(&root).ok()?;
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    if parts != [".stapel", "stapel.toml"] {
        return None;
    }
    // The same file, not only the same name without case: a case variant is another file on a
    // case-sensitive file system.
    let own = std::fs::metadata(root.join(".stapel/stapel.toml")).ok()?;
    let named = std::fs::metadata(target).ok()?;
    if (own.dev(), own.ino()) != (named.dev(), named.ino()) {
        return None;
    }
    if input.agent_id.as_deref().is_some_and(|id| !id.is_empty()) {
        return Some(Decision::Deny(
            "only the main agent edits .stapel/stapel.toml, through the person's dialog".into(),
        ));
    }
    let mode = input.permission_mode.as_deref().unwrap_or("");
    if !crate::dialog::DIALOG_MODES.contains(&mode) {
        return Some(Decision::Deny(format!(
            "an edit of .stapel/stapel.toml needs the permission dialog, which Claude Code \
             does not show in permission mode \"{mode}\""
        )));
    }
    // A shell command writes whatever it writes: the person asks in the dialog of the Edit tool.
    if shell {
        return Some(Decision::AskEdit(TOML_ASK_REASON.into()));
    }
    let current = std::fs::read_to_string(root.join(".stapel/stapel.toml")).ok()?;
    let Some(result) = edited_text(&input.tool_name, &input.tool_input, &current) else {
        return Some(Decision::Deny(
            "the edit of .stapel/stapel.toml does not apply".into(),
        ));
    };
    if let Err(error) = Config::parse_at(&result, &root) {
        return Some(Decision::Deny(format!(
            ".stapel/stapel.toml would not load: {error}"
        )));
    }
    Some(Decision::AskEdit(TOML_ASK_REASON.into()))
}

/// The dialog for a write into the guards folder `[guards] dir` (STP-41 AC-12): the main agent in
/// a dialog mode is asked, a subagent or another mode is denied. A write outside the folder, or a
/// repository without `[guards]`, is `None`: the other write rules stand.
fn guards_write_ask(
    input: &HookInput,
    written: &Path,
    target: &Path,
    hook_root: Option<&Path>,
) -> Option<Decision> {
    // The root comes from the written path as given, then from the resolved target: a guards
    // folder linked outside the root resolves the target out of it (STP-41 XR2-4). The hook root
    // comes last: the real target of a linked folder, written directly, has no root of its own
    // (STP-41 XR3-1).
    let mut roots: Vec<PathBuf> = stapel_root(written).into_iter().collect();
    for root in [stapel_root(target), hook_root.map(Path::to_path_buf)]
        .into_iter()
        .flatten()
    {
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    roots
        .iter()
        .find_map(|root| guards_write_ask_in(input, root, target))
}

fn guards_write_ask_in(input: &HookInput, root: &Path, target: &Path) -> Option<Decision> {
    let config = std::fs::read_to_string(root.join(".stapel/stapel.toml")).ok()?;
    let guards = Config::parse(&config).ok()?.guards?;
    let dir = guards
        .dir
        .strip_suffix('/')
        .unwrap_or(&guards.dir)
        .to_string();
    let lower = |path: &Path| -> Vec<String> {
        path.components()
            .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
            .collect()
    };
    let rel = lower(target);
    let folder = lower(&resolve(&root.join(&dir)));
    if rel.len() < folder.len() || rel[..folder.len()] != folder[..] {
        return None;
    }
    if input.agent_id.as_deref().is_some_and(|id| !id.is_empty()) {
        return Some(Decision::Deny(format!(
            "only the main agent writes into the guards folder {dir}, through the person's dialog"
        )));
    }
    let mode = input.permission_mode.as_deref().unwrap_or("");
    if !crate::dialog::DIALOG_MODES.contains(&mode) {
        return Some(Decision::Deny(format!(
            "a write into the guards folder {dir} needs the permission dialog, which Claude \
             Code does not show in permission mode \"{mode}\""
        )));
    }
    Some(Decision::AskEdit(format!(
        "a write into the guards folder {dir}: the person confirms it in this dialog"
    )))
}

impl HookInput {
    pub fn parse(text: &str) -> Result<HookInput, String> {
        serde_json::from_str(text).map_err(|e| format!("hook input could not be parsed: {e}"))
    }
}

/// The repository root at or above `start` that has `.stapel/stapel.toml`, if any.
pub fn stapel_root(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.join(".stapel/stapel.toml").is_file())
        .map(Path::to_path_buf)
}

/// Files under `.stapel/tickets/<key>/` that only `stapel` itself writes.
const MACHINE_FILES: [&str; 7] = [
    "merge-request.md",
    "report.md",
    "state.json",
    "decisions.jsonl",
    "findings.jsonl",
    "runs.jsonl",
    "tokens.jsonl",
];

const PUSH_REASON: &str =
    "git push is not allowed for agents: the human or the orchestrator pushes after review";
const BYPASS_REASON: &str = "the command may switch off a second layer of protection (the git \
                             pre-push hook, or the Claude Code variables the hooks rely on); agents may \
                             not do that. To read a hook, use the Read tool";
const UNREADABLE_REASON: &str = "the command is too long, too deeply nested or too costly to \
                                 check for git push; the call is denied";

const INJECT_REASON: &str = "the command can type into the terminal where the permission dialog \
                             is answered; only a person answers it";
const GRANT_REASON: &str = "a --grant comes only from the permission dialog; stapel ok, stapel \
                            close, stapel findings import, stapel ledger add and stapel tokens \
                            import-records may not carry one of their own or words filled in \
                            at run time";
const CARGO_REASON: &str =
    "cargo runs only through `stapel cargo`, which waits for the machine-wide cargo lock";
/// The variable with which `stapel cargo` marks a held lock; an agent may not set it.
const CARGO_LOCK_HELD_WORD: &str = "STAPEL_CARGO_LOCK_HELD";
const ANSWER_REASON: &str = "stapel answer records a person's answer; an agent asks the person in \
                             the chat and runs stapel findings triage";
const HOOK_SELF_REASON: &str = "stapel hook is run only by Claude Code; an agent may not run the \
                                hook entry point itself";

/// Longer commands are denied rather than parsed.
const MAX_COMMAND_LEN: usize = 64 * 1024;
/// Deeper nesting of `$( )`, backticks, `eval` and `sh -c` is denied rather than parsed.
pub(crate) const MAX_DEPTH: usize = 16;

/// Decides on a tool call. `cwd` is where the agent runs; `project_dir` is the Claude Code
/// project (`CLAUDE_PROJECT_DIR`), which still counts when the agent has `cd`-ed elsewhere.
pub fn decide(input: &HookInput, cwd: &Path, project_dir: Option<&Path>) -> Decision {
    let decision = decide_tool(input, cwd, project_dir);
    // The tools Monitor and PowerShell are judged as Bash, but a grant comes only from the
    // dialog of a Bash call, whose command the hook replaces.
    if matches!(input.tool_name.as_str(), "Monitor" | "PowerShell")
        && matches!(decision, Decision::Ask { .. } | Decision::AllowAs(_))
    {
        return Decision::Deny("run it with the Bash tool".into());
    }
    decision
}

fn decide_tool(input: &HookInput, cwd: &Path, project_dir: Option<&Path>) -> Decision {
    HOOKS.with(|h| h.borrow_mut().clear());
    GATES.with(|g| g.borrow_mut().clear());
    let working_dir = cwd;
    let cwd = input.cwd.as_deref().unwrap_or(cwd);
    // The Hook root, computed once: the stapel root of the input `cwd`, else of the project dir,
    // else of the working directory.
    let hook_root = input
        .cwd
        .as_deref()
        .and_then(stapel_root)
        .or_else(|| project_dir.and_then(stapel_root))
        .or_else(|| stapel_root(working_dir));
    match input.tool_name.as_str() {
        "Bash" | "Monitor" | "PowerShell" => {
            let in_stapel_repo = hook_root.is_some();
            let command = match &input.tool_input["command"] {
                serde_json::Value::String(command) => command.as_str(),
                serde_json::Value::Null => "",
                _ => {
                    return Decision::Deny("hook input has a non-string tool_input.command".into());
                }
            };
            if !in_stapel_repo {
                return Decision::Allow;
            }
            if let Some(reason) = check_command(command) {
                return Decision::Deny(reason.into());
            }
            if input.agent_id.as_deref().is_some_and(|id| !id.is_empty())
                && !subagent_git_ok(command, cwd, hook_root.as_deref())
            {
                return Decision::Deny(format!(
                    "subagents run only these git commands in their own worktree: {}",
                    SUBAGENT_GIT.join(", ")
                ));
            }
            if let Some(denial) = shell_write_denial(input, cwd, hook_root.as_deref(), command) {
                return denial;
            }
            match plain_invocation(command) {
                Some(invocation) => {
                    crate::dialog::ask(
                        &invocation,
                        cwd,
                        input.permission_mode.as_deref(),
                        input.agent_id.as_deref(),
                        input.transcript_path.as_deref(),
                    )
                }
                None => Decision::Allow,
            }
        }
        "Write" | "Edit" | "MultiEdit" | "NotebookEdit" => {
            let field = if input.tool_name == "NotebookEdit" {
                "notebook_path"
            } else {
                "file_path"
            };
            let Some(path) = input.tool_input[field].as_str() else {
                return Decision::Deny(format!("hook input has no tool_input.{field}"));
            };
            write_decision(input, hook_root.as_deref(), &cwd.join(path), false)
        }
        _ => Decision::Allow,
    }
}

/// The answer for a write of `written` (an absolute path, links not yet resolved): the answer of
/// the Write tool. With `shell` set, a shell command writes it, and an edit of `.stapel/stapel.toml`
/// is not read: the dialog of the Edit tool is `AskEdit`.
fn write_decision(
    input: &HookInput,
    hook_root: Option<&Path>,
    written: &Path,
    shell: bool,
) -> Decision {
    let target = resolve(written);
    if hook_root.is_some() && is_global_config(&target) {
        return Decision::Deny(format!(
            "only stapel or the human writes {}, not an agent's write tool \
             (global git or Claude Code configuration)",
            target.display()
        ));
    }
    // D12-2: a hook rooted in a ticket worktree writes only inside that worktree.
    if let Some(hook_root) = hook_root {
        let hook_root = resolve(hook_root);
        let key = hook_root.file_name().and_then(|n| n.to_str());
        let in_worktrees = hook_root
            .parent()
            .is_some_and(|p| p.ends_with(".claude/worktrees"));
        if let (true, Some(key)) = (in_worktrees, key)
            && stapel_root(&target).is_some()
            && !in_own_worktree(&target, &hook_root)
        {
            return Decision::Deny(format!(
                "{} is outside the worktree of {key}",
                target.display()
            ));
        }
    }
    if let Some(ask) = toml_edit_ask(input, &target, shell) {
        return ask;
    }
    if let Some(root) = stapel_root(&target)
        && let Some(deny) = hard_denial(&root, &target)
    {
        return deny;
    }
    if let Some(ask) = guards_write_ask(input, written, &target, hook_root) {
        return ask;
    }
    decide_write(&target)
}

/// The denial for the Shell writes of `command` (STP-80), or `None` when each of them is allowed:
/// a path is asked once, as the Write tool is, and where that tool asks the person, the shell write
/// is denied.
fn shell_write_denial(
    input: &HookInput,
    cwd: &Path,
    hook_root: Option<&Path>,
    command: &str,
) -> Option<Decision> {
    let mut seen: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
    // One budget of entries and time for the source folders of the whole command.
    let started = std::time::Instant::now();
    let mut left = TREE_ENTRIES;
    // The resolved places that the Shell writes before the current one write or land in, also the
    // allowed ones.
    let mut earlier: Vec<PathBuf> = Vec::new();
    for write in crate::shell_writes::shell_writes(command) {
        if write.path.is_empty() || is_open_path(&write.path) {
            continue;
        }
        // A device (`/dev/null`, `/dev/fd/3`), also after `..` is resolved.
        if Path::new(&write.path).is_absolute() && resolve(Path::new(&write.path)).starts_with("/dev")
        {
            continue;
        }
        let folder = match &write.dir {
            Dir::Here => cwd.to_path_buf(),
            Dir::Moved(folder) => cwd.join(folder),
            // A relative path after a `cd` to a folder that is not known is not judged.
            Dir::Open if Path::new(&write.path).is_relative() => continue,
            Dir::Open => cwd.to_path_buf(),
        };
        let named = folder.join(&write.path);
        if write.folder
            && let Some(reason) = folder_denial(hook_root, &named)
        {
            return Some(Decision::Deny(reason));
        }
        // A copy into a folder writes a file of the folder for each source.
        let parents = write.tree.as_ref().is_some_and(|tree| tree.parents);
        // With `--parents` the destination is a folder that is not written itself, and the names
        // are not the written files: the whole source paths below it are.
        let mut judged = if parents { Vec::new() } else { vec![named.clone()] };
        let mut receives_names = false;
        if !write.into.is_empty()
            && !parents
            && (write.is_folder || write.path.ends_with('/') || resolve(&named).is_dir())
        {
            receives_names = true;
            judged = write
                .into
                .iter()
                .filter(|name| !is_open_path(name))
                .map(|name| named.join(name))
                .collect();
        }
        // The destination itself is changed only when it is written itself or receives the
        // contents of a folder (added below); a folder that receives a file or a named folder
        // changes that file or folder in it.
        let mut landed: Vec<PathBuf> = Vec::new();
        if !receives_names && !parents {
            landed.push(named.clone());
        }
        // A source that is open or has no known name: the names that land are not known, so the
        // destination itself is changed (also with `--parents`).
        let unknown_names = write.into.iter().any(|name| is_open_path(name))
            || write.tree.as_ref().is_some_and(|tree| {
                tree.sources.iter().any(|s| !s.is_empty() && is_open_path(s))
            });
        if unknown_names {
            landed.push(named.clone());
        }
        // Every place that is judged as written, also those taken early.
        let mut every_judged: Vec<PathBuf> = Vec::new();
        // A recursive copy writes each file of its source folders, where the copy lands.
        if let Some(tree) = &write.tree {
            let dest_is_folder = !tree.no_target_folder
                && (write.is_folder || write.path.ends_with('/') || resolve(&named).is_dir());
            for source in tree.sources.iter().filter(|s| !s.is_empty() && !is_open_path(s)) {
                let from = folder.join(source);
                let mut files = Vec::new();
                let open_source = matches!(write.dir, Dir::Open) && Path::new(source).is_relative();
                if !tree.recursive {
                    // Only `--parents`: a folder is not copied, a plain file lands at its whole path.
                    if !open_source && !from.is_dir() {
                        judged.push(named.join(source.trim_start_matches('/')));
                    }
                    continue;
                }
                // Whether the files of the source are all known.
                let complete = if open_source {
                    false
                } else if from.is_dir() {
                    let read = tree_files(&from, started, &mut left, &mut files);
                    // A source that an earlier write of the command is, lies in or holds is
                    // changed by the command: its files are not known.
                    let resolved = resolve(&from);
                    let changed = earlier
                        .iter()
                        .any(|place| resolved.starts_with(place) || place.starts_with(&resolved));
                    read && !tree.follow_links && !tree.parents && !changed
                } else if from.symlink_metadata().is_ok() {
                    // A plain file or a link: it lands as one file (at its whole path with
                    // `--parents`), judged as a copy with no -r.
                    if tree.parents {
                        judged.push(named.join(source.trim_start_matches('/')));
                    }
                    continue;
                } else {
                    // Not there at hook time: a folder whose files are not known; with
                    // `--parents` its whole path still lands below the destination.
                    if tree.parents {
                        judged.push(named.join(source.trim_start_matches('/')));
                    }
                    false
                };
                let lands_here = tree.no_target_folder || file_name_of(source).is_none();
                let mut bases = Vec::new();
                let mut places = Vec::new();
                if tree.parents {
                    // The whole source path lands below the destination, which is a place too.
                    let below = named.join(source.trim_start_matches('/'));
                    places.push(named.clone());
                    places.push(below.clone());
                    bases.push(below);
                } else {
                    if lands_here || !dest_is_folder {
                        bases.push(named.clone());
                    } else if let Some(name) = file_name_of(source) {
                        bases.push(named.join(name));
                    }
                    // `cp -R src/ dest` copies the contents on macOS and the folder on GNU: both.
                    if !lands_here && dest_is_folder && source.ends_with('/') {
                        bases.push(named.clone());
                    }
                    places.clone_from(&bases);
                }
                // With `--parents` only the whole source path is changed, not the destination.
                landed.extend(bases.iter().cloned());
                // Not known to its end: a copy over a folder that is or holds a folder with
                // Protected files is denied, after the files that were read.
                for base in &bases {
                    judged.extend(files.iter().map(|rel| base.join(rel)));
                }
                if !complete {
                    for written in std::mem::take(&mut judged) {
                        every_judged.push(written.clone());
                        if let Some(deny) = judge_written(input, hook_root, &written, &mut seen) {
                            return Some(deny);
                        }
                    }
                    for place in &places {
                        if let Some(reason) = folder_denial(hook_root, place) {
                            return Some(Decision::Deny(reason));
                        }
                    }
                }
            }
        }
        every_judged.extend(judged.iter().cloned());
        for written in judged {
            if let Some(deny) = judge_written(input, hook_root, &written, &mut seen) {
                return Some(deny);
            }
        }
        landed.extend(every_judged);
        earlier.extend(landed.iter().map(|place| resolve(place)));
    }
    None
}

/// The denial for one written path, asked once: where the Write tool asks the person, a shell
/// write is denied.
fn judge_written(
    input: &HookInput,
    hook_root: Option<&Path>,
    written: &Path,
    seen: &mut std::collections::HashSet<PathBuf>,
) -> Option<Decision> {
    if !seen.insert(written.to_path_buf()) {
        return None;
    }
    match write_decision(input, hook_root, written, true) {
        Decision::Allow => None,
        Decision::AskEdit(_) => {
            let target = resolve(written);
            let shown = stapel_root(&target)
                .and_then(|root| target.strip_prefix(root).ok().map(Path::to_path_buf))
                .unwrap_or(target);
            Some(Decision::Deny(format!(
                "a shell command writes {}; use the Edit tool, which asks the person",
                shown.display()
            )))
        }
        other => Some(other),
    }
}

/// The most entries that the guard reads in the source folders of the whole command (one budget
/// for all its recursive copies), and the time it takes for it; the hook has 8 seconds in all.
const TREE_ENTRIES: usize = 2000;
const TREE_SECONDS: u64 = 2;

/// The last part of `path` as a name; `None` for `.`, `..` and the root.
fn file_name_of(path: &str) -> Option<&str> {
    let name = path.trim_end_matches('/').rsplit('/').next()?;
    (!name.is_empty() && name != "." && name != "..").then_some(name)
}

/// Adds to `out` the paths (relative to `root`) of the files and links below the folder `root`;
/// links to folders are not followed. `false` when a folder cannot be read or the limits `left`
/// entries and `TREE_SECONDS` end the walk.
fn tree_files(root: &Path, started: std::time::Instant, left: &mut usize, out: &mut Vec<PathBuf>) -> bool {
    let mut todo = vec![PathBuf::new()];
    while let Some(rel) = todo.pop() {
        let Ok(entries) = std::fs::read_dir(root.join(&rel)) else {
            return false;
        };
        // The entries of a folder in sorted order, so that the files come out in one order.
        let mut names = Vec::new();
        let mut complete = true;
        for entry in entries {
            let spent = *left == 0 || started.elapsed().as_secs() >= TREE_SECONDS;
            let known = entry.and_then(|e| e.file_type().map(|kind| (e, kind)));
            let (false, Ok((entry, kind))) = (spent, known) else {
                complete = false;
                break;
            };
            *left -= 1;
            names.push((entry.file_name(), kind.is_dir()));
        }
        names.sort();
        // The last folder pushed is read first: push in reverse to read the folders in order.
        let mut folders = Vec::new();
        for (name, is_dir) in names {
            let path = rel.join(name);
            if is_dir {
                folders.push(path);
            } else {
                out.push(path);
            }
        }
        // The files of this folder that were read are still judged.
        if !complete {
            return false;
        }
        todo.extend(folders.into_iter().rev());
    }
    true
}

/// The reason to deny the removal or the move of `named` (an absolute path, links not resolved):
/// it is, or holds, `.git`, `.claude`, `.stapel/tickets`, a ticket folder or the guards folder
/// (STP-80 AC-9). Compared without case, as the names of Protected files are.
fn folder_denial(hook_root: Option<&Path>, named: &Path) -> Option<String> {
    let target = resolve(named);
    let mut roots: Vec<PathBuf> = hook_root.map(Path::to_path_buf).into_iter().collect();
    for root in [stapel_root(named), stapel_root(&target)].into_iter().flatten() {
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    let lower = |path: &Path| -> Vec<String> {
        path.components()
            .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
            .collect()
    };
    let wanted = lower(&target);
    for root in roots {
        let root = resolve(&root);
        let mut protected = vec![
            root.join(".git"),
            root.join(".claude"),
            root.join(".stapel/tickets"),
        ];
        if let Some(guards) = std::fs::read_to_string(root.join(".stapel/stapel.toml"))
            .ok()
            .and_then(|text| Config::parse(&text).ok())
            .and_then(|config| config.guards)
        {
            protected.push(resolve(&root.join(guards.dir.trim_end_matches('/'))));
        }
        let tickets = lower(&root.join(".stapel/tickets"));
        let holds = protected.iter().any(|p| lower(p).starts_with(&wanted))
            || (wanted.len() == tickets.len() + 1 && wanted.starts_with(&tickets));
        if holds {
            let shown = match target.strip_prefix(&root) {
                Ok(rel) if rel.as_os_str().is_empty() => ".".to_string(),
                Ok(rel) => rel.display().to_string(),
                Err(_) => target.display().to_string(),
            };
            return Some(format!(
                "{shown} holds files that only stapel or the person writes"
            ));
        }
    }
    None
}

/// The user's global git and Claude Code configuration: changing it can switch off both layers
/// for every repository at once.
fn is_global_config(target: &Path) -> bool {
    let env_path = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let mut files = Vec::new();
    if let Some(home) = env_path("HOME") {
        files.push(home.join(".gitconfig"));
        files.push(home.join(".config/git/config"));
        files.push(home.join(".claude/settings.json"));
        files.push(home.join(".claude/settings.local.json"));
    }
    if let Some(xdg) = env_path("XDG_CONFIG_HOME") {
        files.push(xdg.join("git/config"));
    }
    if let Some(global) = env_path("GIT_CONFIG_GLOBAL") {
        files.push(global);
    }
    files.iter().any(|f| resolve(f) == target)
}

/// The hard denials of the write rules: machine files, `.git`, `.claude`, the git hooks folder.
/// They come before the guards dialog (STP-41 XR2-3).
fn hard_denial(root: &Path, target: &Path) -> Option<Decision> {
    let rel = target.strip_prefix(root).ok()?;
    if is_machine_file(rel) || is_git_or_claude_config(rel) || in_hooks_dir(root, target) {
        return Some(Decision::Deny(format!(
            "only stapel or the human writes {}, not an agent's write tool \
             (a stapel, git or Claude Code file)",
            rel.display()
        )));
    }
    None
}

/// `target` is absolute with symlinks resolved; the repository is the one that contains it.
fn decide_write(target: &Path) -> Decision {
    let Some(root) = stapel_root(target) else {
        return Decision::Allow;
    };
    let rel = target
        .strip_prefix(&root)
        .expect("root is an ancestor of target");

    if let Some(deny) = hard_denial(&root, target) {
        return deny;
    }
    let config = std::fs::read_to_string(root.join(".stapel/stapel.toml"))
        .ok()
        .and_then(|text| Config::parse(&text).ok());
    let writable = match &config {
        Some(config) => config.guard.always_writable.clone(),
        // A broken config must stay fixable, and must not open anything else.
        None => vec![".stapel/".to_string()],
    };
    if writable
        .iter()
        .any(|prefix| rel.starts_with(prefix.trim_end_matches('/')))
    {
        return Decision::Allow;
    }
    let gate = gate_of(&root, config.as_ref());
    if let Some(open) = gate.pending.first() {
        return Decision::Deny(format!(
            "writing {} is denied: {}; run stapel depends {} first",
            rel.display(),
            open.line(),
            open.later
        ));
    }
    if !gate.waits.is_empty()
        && let Some(deny) = wait_denial(rel, &gate.waits, gate.plan.as_deref())
    {
        return Decision::Deny(deny);
    }
    if gate.permit {
        return Decision::Allow;
    }
    let report = match &config {
        Some(config) => crate::stage::permit_report(&root, config),
        None => ".stapel/stapel.toml is invalid, so no confirmation counts".into(),
    };
    Decision::Deny(format!(
        "writing {} is denied: the build is not allowed, because the required sections are \
         not confirmed or are stale — {report}; `stapel status` shows what is waiting",
        rel.display()
    ))
}

/// The reason to deny the write of `rel` while the Stops `waits` hold (STP-79 AC-14); none when the
/// file is judged as without them. A Stop of the whole ticket, or a Plan that cannot be read, denies
/// every file; otherwise only a file that a Stopped step names and no free step names.
fn wait_denial(
    rel: &Path,
    waits: &[crate::parallel::Wait],
    plan: Option<&str>,
) -> Option<String> {
    let shown = rel.display();
    let whole = |w: &crate::parallel::Wait| {
        let ending = match &w.close_on_base {
            Some(base) => format!("merge {base} into the branch first"),
            None => "code waits until the earlier ticket is merged".to_string(),
        };
        Some(format!("writing {shown} is denied: {}; {ending}", w.line()))
    };
    if let Some(w) = waits.iter().find(|w| w.steps.is_empty()) {
        return whole(w);
    }
    let Some(plan) = plan else {
        return whole(&waits[0]);
    };
    // A name without `/` stands for each file of that name; a word with `/` also covers the files
    // below it, by path parts; the words are the same for a Folder, one on disk or not there yet.
    let names = |name: &str| crate::depends::word_names(name, rel);
    let stopped: Vec<&String> = waits.iter().flat_map(|w| w.steps.iter()).collect();
    let free_names = crate::next::plan_steps(plan)
        .iter()
        .filter_map(|l| l.strip_prefix("step ").map(str::to_string))
        .filter(|l| !stopped.contains(&l))
        .flat_map(|l| crate::depends::step_names(&plan, &l))
        .any(|f| names(&f));
    if free_names {
        return None;
    }
    let wait = waits.iter().find(|w| {
        w.steps
            .iter()
            .any(|s| crate::depends::step_names(&plan, s).iter().any(|f| names(f)))
    })?;
    let ending = match &wait.close_on_base {
        Some(base) => format!("merge {base} into the branch first"),
        None => "code of these steps waits".to_string(),
    };
    Some(format!("writing {shown} is denied: {}; {ending}", wait.line()))
}

/// Machine files, compared without case so that case-insensitive file systems are covered.
fn is_machine_file(rel: &Path) -> bool {
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    match parts.as_slice() {
        [a, b] => {
            (a == ".stapel"
                && (b == "stapel.toml" || b == "process-ledger.jsonl" || b == "spec-hashes.jsonl"))
                || (a == ".claude" && b == "settings.json")
        }
        [a, b, _, f] => a == ".stapel" && b == "tickets" && MACHINE_FILES.contains(&f.as_str()),
        _ => false,
    }
}

/// Anything under `.git/` or `.claude/`: git config and hooks, Claude Code settings and hooks.
fn is_git_or_claude_config(rel: &Path) -> bool {
    rel.components().next().is_some_and(|c| {
        let first = c.as_os_str().to_string_lossy().to_lowercase();
        first == ".git" || first == ".claude"
    })
}

/// What the write gate reads for one repository: the open dependency rounds, the Stops, the Plan of
/// the branch ticket and the build permit.
#[derive(Clone)]
struct Gate {
    pending: Vec<crate::depends::Pending>,
    waits: Vec<crate::parallel::Wait>,
    plan: Option<String>,
    permit: bool,
}

thread_local! {
    /// The gate of each root, read once for a decision and bound to the root it was read for;
    /// `decide` empties it.
    static GATES: std::cell::RefCell<Vec<(PathBuf, Gate)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

fn gate_of(root: &Path, config: Option<&Config>) -> Gate {
    if let Some(gate) = GATES.with(|g| {
        g.borrow()
            .iter()
            .find(|(r, _)| r == root)
            .map(|(_, gate)| gate.clone())
    }) {
        return gate;
    }
    let waits = crate::parallel::waits(root);
    let plan = if waits.is_empty() {
        None
    } else {
        crate::tickets::branch_ticket(root).and_then(|own| own.plan_body())
    };
    let gate = Gate {
        pending: crate::depends::pending(root),
        waits,
        plan,
        permit: crate::stage::build_permit(root, config).is_some(),
    };
    GATES.with(|g| g.borrow_mut().push((root.to_path_buf(), gate.clone())));
    gate
}

thread_local! {
    /// The hooks folder of each root, read once for a decision: a command with many paths starts
    /// `git` as often as one with a single path (STP-80). `decide` empties it.
    static HOOKS: std::cell::RefCell<Vec<(PathBuf, Option<PathBuf>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// True when `target` is inside the hooks directory git uses, `core.hooksPath` included.
fn in_hooks_dir(root: &Path, target: &Path) -> bool {
    let cached = HOOKS.with(|h| {
        h.borrow()
            .iter()
            .find(|(r, _)| r == root)
            .map(|(_, hooks)| hooks.clone())
    });
    let hooks = match cached {
        Some(hooks) => hooks,
        None => {
            let hooks = std::process::Command::new("git")
                .args(["rev-parse", "--git-path", "hooks"])
                .current_dir(root)
                .output()
                .ok()
                .filter(|out| out.status.success())
                .map(|out| {
                    let hooks = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim_end());
                    resolve(&root.join(hooks))
                });
            HOOKS.with(|h| h.borrow_mut().push((root.to_path_buf(), hooks.clone())));
            hooks
        }
    };
    hooks.is_some_and(|hooks| target.starts_with(&hooks))
}

/// Follows every symlink on the way, dangling ones included, and resolves `.` and `..` in
/// order, so the result is where a write to `path` would land.
fn resolve(path: &Path) -> PathBuf {
    resolve_hops(path, 0)
}

fn resolve_hops(path: &Path, hops: usize) -> PathBuf {
    const MAX_HOPS: usize = 40;
    let components: Vec<Component> = path.components().collect();
    let mut out = PathBuf::new();
    for (i, component) in components.iter().enumerate() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => {
                out.push(other);
                let is_link =
                    std::fs::symlink_metadata(&out).is_ok_and(|m| m.file_type().is_symlink());
                if is_link
                    && hops < MAX_HOPS
                    && let Ok(target) = std::fs::read_link(&out)
                {
                    out.pop();
                    let mut next = out.join(target);
                    for rest in &components[i + 1..] {
                        next.push(rest);
                    }
                    return resolve_hops(&next, hops + 1);
                }
            }
        }
    }
    out
}

/// Long git options a subagent may not use, also as an abbreviation git accepts (R-5).
const GIT_BANNED_LONG: [&str; 10] = [
    "--output",
    "--git-dir",
    "--work-tree",
    "--open-files-in-pager",
    "--ext-diff",
    "--textconv",
    "--config-env",
    "--namespace",
    "--super-prefix",
    "--exec-path",
];

/// Real git options that are also a prefix of a banned name; git takes the exact match first (D48-1).
const GIT_EXACT_LONG: [&str; 1] = ["text"];

/// True when `arg` is a long option (or `--name=value`) whose name is a prefix of one of `names`
/// and is not the exact name of a real git option.
fn abbreviates_any(arg: &str, names: &[&str]) -> bool {
    let Some(name) = arg.strip_prefix("--") else {
        return false;
    };
    let name = name.split('=').next().unwrap_or("");
    !name.is_empty()
        && !GIT_EXACT_LONG.contains(&name)
        && names.iter().any(|full| full[2..].starts_with(name))
}

/// The git subcommands a subagent may run (STP-27 AC-14).
const SUBAGENT_GIT: [&str; 12] = [
    "status",
    "diff",
    "log",
    "show",
    "add",
    "commit",
    "rev-parse",
    "ls-files",
    "grep",
    "blame",
    "merge-base",
    "cat-file",
];

/// True when every `git`, `cd` and `GIT_*` word of a subagent's command stays within the
/// rules: allowed subcommands, no config or location options, paths inside the worktree.
/// Text the parser cannot read is refused.
fn subagent_git_ok(command: &str, cwd: &Path, hook_root: Option<&Path>) -> bool {
    if command.len() > MAX_COMMAND_LEN {
        return false;
    }
    // The Hook root of the call, else `cwd`.
    let root = resolve(hook_root.unwrap_or(cwd));
    let mut at = resolve(cwd);
    let mut budget = WORK_BUDGET;
    subagent_scan(command, &root, &mut at, 0, &mut budget)
}

/// True when `path` is in the worktree `root` and not in a worktree nested under it.
fn in_own_worktree(path: &Path, root: &Path) -> bool {
    let path = resolve(path);
    path.starts_with(root) && !path.starts_with(root.join(".claude/worktrees"))
}

fn subagent_scan(
    text: &str,
    root: &Path,
    at: &mut PathBuf,
    depth: usize,
    budget: &mut usize,
) -> bool {
    if depth > MAX_DEPTH || *budget < text.len() + 1 {
        return false;
    }
    *budget -= text.len() + 1;
    let lexed = lex(text);
    for words in &lexed.commands {
        if !subagent_simple(words, root, at, depth, budget) {
            return false;
        }
    }
    lexed
        .nested
        .iter()
        .all(|script| subagent_scan(script, root, &mut at.clone(), depth + 1, budget))
}

fn subagent_simple(
    words: &[String],
    root: &Path,
    at: &mut PathBuf,
    depth: usize,
    budget: &mut usize,
) -> bool {
    let mut start = 0;
    while let Some(w) = words.get(start) {
        if RESERVED.contains(&w.as_str()) || is_assignment(w) {
            if w.starts_with("GIT_") && is_assignment(w) {
                return false;
            }
            start += 1;
        } else {
            break;
        }
    }
    let Some((program, args)) = words[start.min(words.len())..].split_first() else {
        return true;
    };
    let name = base_name(program);
    if name == "cd" || name == "pushd" {
        return match args.iter().find(|a| !a.starts_with('-')) {
            Some(dir) if !dir.contains('$') && !dir.starts_with('~') && dir != "-" => {
                let target = at.join(dir);
                if !in_own_worktree(&target, root) {
                    return false;
                }
                *at = resolve(&target);
                true
            }
            _ => false,
        };
    }
    if name == "git" {
        return subagent_git_args(args, root, at);
    }
    if matches!(
        name,
        "export" | "declare" | "typeset" | "local" | "readonly"
    ) && args
        .iter()
        .any(|a| a.starts_with("GIT_") && is_assignment(a))
    {
        return false;
    }
    if WRAPPERS.contains(&name) || name == "eval" {
        // Any later word may start the wrapped program, and a word with a space may be a command line.
        let mut here = at.clone();
        for (i, arg) in args.iter().enumerate() {
            if arg.contains(char::is_whitespace)
                && !subagent_scan(arg, root, &mut at.clone(), depth + 1, budget)
            {
                return false;
            }
            if name == "env" {
                let dir = match arg.as_str() {
                    "-C" | "--chdir" => Some(args.get(i + 1).map(String::as_str)),
                    _ => arg
                        .strip_prefix("--chdir=")
                        .or_else(|| arg.strip_prefix("-C").filter(|d| !d.is_empty()))
                        .map(Some),
                };
                if let Some(dir) = dir {
                    let Some(dir) = dir else {
                        return false;
                    };
                    if dir.contains('$') || dir.starts_with('~') {
                        return false;
                    }
                    let target = here.join(dir);
                    if !in_own_worktree(&target, root) {
                        return false;
                    }
                    here = resolve(&target);
                }
            }
            if is_assignment(arg) && arg.starts_with("GIT_") {
                return false;
            }
            if base_name(arg) == "git" && !subagent_git_args(&args[i + 1..], root, &here) {
                return false;
            }
        }
        if name == "eval" {
            return subagent_scan(&args.join(" "), root, &mut at.clone(), depth + 1, budget);
        }
        return true;
    }
    if SHELLS.contains(&name) {
        return match shell_script(args) {
            Some(script) => subagent_scan(script, root, &mut at.clone(), depth + 1, budget),
            None => true,
        };
    }
    true
}

/// The arguments after `git`: global options, the subcommand, and its own options.
fn subagent_git_args(args: &[String], root: &Path, at: &Path) -> bool {
    let mut i = 0;
    while let Some(arg) = args.get(i) {
        if arg == "-C" {
            let Some(path) = args.get(i + 1) else {
                return false;
            };
            if path.contains('$') || path.starts_with('~') || !in_own_worktree(&at.join(path), root)
            {
                return false;
            }
            // A later `-C` is relative to this one; keep it simple and refuse a chain.
            return args[i + 2..].first().is_some_and(|a| !a.starts_with('-'))
                && subagent_git_args(&args[i + 2..], root, &at.join(path));
        } else if arg.starts_with("-C")
            || arg.starts_with("-c")
            || arg.starts_with("--git-dir")
            || arg.starts_with("--work-tree")
            || arg.starts_with("--output")
            || arg.starts_with("--config-env")
            || arg.starts_with("--namespace")
            || arg.starts_with("--super-prefix")
            || arg.starts_with("--exec-path")
            || abbreviates_any(arg, &GIT_BANNED_LONG)
        {
            return false;
        } else if arg.starts_with('-') {
            i += 1;
        } else {
            break;
        }
    }
    let Some(sub) = args.get(i) else {
        return true;
    };
    SUBAGENT_GIT.contains(&sub.as_str())
        && !args[i + 1..].iter().any(|a| {
            a.starts_with("--output")
                || a.starts_with("--git-dir")
                || a.starts_with("--work-tree")
                || a.starts_with("-O")
                || a.starts_with("--open-files-in-pager")
                || a.starts_with("--ext-diff")
                || a.starts_with("--textconv")
                || abbreviates_any(a, &GIT_BANNED_LONG)
        })
}

/// The reason to deny a shell command, if any.
pub fn check_command(command: &str) -> Option<&'static str> {
    if command.len() > MAX_COMMAND_LEN {
        return Some(UNREADABLE_REASON);
    }
    let mut found = Found {
        budget: WORK_BUDGET,
        ..Found::default()
    };
    scan(command, command, 0, &mut found);
    if found.too_deep {
        Some(UNREADABLE_REASON)
    } else if found.bypass {
        Some(BYPASS_REASON)
    } else if found.hook {
        Some(HOOK_SELF_REASON)
    } else if found.answer {
        Some(ANSWER_REASON)
    } else if found.inject {
        Some(INJECT_REASON)
    } else if found.grant {
        Some(GRANT_REASON)
    } else if found.push {
        Some(PUSH_REASON)
    } else if found.cargo {
        Some(CARGO_REASON)
    } else {
        None
    }
}

/// True when the guard's shell parser finds a `git` call whose subcommand is `commit` (STP-14);
/// false for text it cannot read.
pub fn holds_git_commit(command: &str) -> bool {
    if command.len() > MAX_COMMAND_LEN {
        return false;
    }
    let mut found = Found {
        budget: WORK_BUDGET,
        ..Found::default()
    };
    scan(command, command, 0, &mut found);
    found.commit && !found.too_deep
}

/// True when the shell text pushes with git or cannot be checked.
pub fn is_git_push(command: &str) -> bool {
    check_command(command).is_some()
}

#[derive(Default)]
struct Found {
    push: bool,
    bypass: bool,
    too_deep: bool,
    /// Typing into the terminal, where the permission dialog is answered (AC-17).
    inject: bool,
    /// A `--grant` written by the agent rather than by the dialog (AC-15).
    grant: bool,
    /// The agent runs the hook entry point itself.
    hook: bool,
    /// `stapel answer`, the person's answer to a finding (STP-40 AC-9).
    answer: bool,
    /// Bare `cargo`, or a word that sets the cargo lock mark (STP-27 AC-13).
    cargo: bool,
    /// A `git … commit` call (STP-14); it decides nothing for PreToolUse.
    commit: bool,
    /// Units of work left; nested scripts can multiply the work, so it is capped.
    budget: usize,
}

impl Found {
    /// Spends `cost` units; false (and a denial) once the budget is gone.
    fn spend(&mut self, cost: usize) -> bool {
        if self.budget < cost {
            self.budget = 0;
            self.too_deep = true;
            false
        } else {
            self.budget -= cost;
            true
        }
    }
}

/// Roughly a millisecond of work per million units; far above any real command.
pub(crate) const WORK_BUDGET: usize = 1_000_000;

/// Reserved words that may stand before the program of a simple command.
pub(crate) const RESERVED: [&str; 13] = [
    "{", "}", "!", "if", "then", "elif", "else", "fi", "do", "done", "while", "until", "coproc",
];
/// Programs that run another program given later on their command line, here or elsewhere
/// (a container, a remote host, a terminal multiplexer). Any later word may start that
/// program, and any argument with a space may be a whole command line, so wrapper options and
/// their values need no special knowledge.
pub(crate) const WRAPPERS: [&str; 35] = [
    "env",
    "rustup",
    "command",
    "builtin",
    "exec",
    "nohup",
    "time",
    "sudo",
    "doas",
    "su",
    "nice",
    "ionice",
    "timeout",
    "stdbuf",
    "setsid",
    "chronic",
    "xargs",
    "unbuffer",
    "find",
    "watch",
    "parallel",
    "busybox",
    "ssh",
    "tmux",
    "screen",
    "script",
    "flock",
    "strace",
    "ltrace",
    "chroot",
    "unshare",
    "nsenter",
    "systemd-run",
    "docker",
    "podman",
];
pub(crate) const SHELLS: [&str; 10] = [
    "sh", "bash", "zsh", "dash", "ksh", "mksh", "ash", "fish", "csh", "tcsh",
];
/// Git global options that take the next word as their value.
const GIT_VALUE_OPTIONS: [&str; 7] = [
    "-C",
    "-c",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--super-prefix",
    "--config-env",
];
/// Git subcommands, and their `git-<name>` programs, that send objects to a remote.
const PUSH_SUBCOMMANDS: [&str; 3] = ["push", "send-pack", "http-push"];
/// Words that push without the pre-push hook, or skip it, in any program: an interpreter's
/// `-c` string is one word, so this catches them inside python, perl and the like too.
const HOOKLESS_PUSH_WORDS: [&str; 3] = ["no-verify", "send-pack", "http-push"];
/// Paths and settings of git hooks; changing them switches off the second layer.
const HOOK_WORDS: [&str; 3] = [".git/hooks", "hooks/pre-push", "core.hookspath"];
/// Git subcommands whose arguments are command lines that git runs.
const RUNS_ARGUMENTS: [&str; 5] = ["submodule", "rebase", "bisect", "filter-branch", "difftool"];

/// `full` is the whole top-level command, used when a shell reads its script from stdin.
fn scan(text: &str, full: &str, depth: usize, found: &mut Found) {
    if depth > MAX_DEPTH {
        found.too_deep = true;
        return;
    }
    if !found.spend(text.len() + 1) {
        return;
    }
    let lexed = lex(text);
    for target in &lexed.targets {
        check_words(std::slice::from_ref(target), found);
    }
    for words in &lexed.commands {
        check_simple(words, full, depth, found);
    }
    for script in &lexed.nested {
        scan(script, full, depth + 1, found);
    }
}

/// Word-level checks that do not depend on where the word stands.
fn check_words(words: &[String], found: &mut Found) {
    for word in words {
        let lower = word.to_ascii_lowercase();
        if HOOK_WORDS.iter().any(|w| lower.contains(w)) {
            found.bypass = true;
        }
        if word
            .strip_prefix(CARGO_LOCK_HELD_WORD)
            .is_some_and(|rest| rest.starts_with('='))
        {
            found.cargo = true;
        }
        if HOOKLESS_PUSH_WORDS.iter().any(|w| lower.contains(w)) {
            found.push = true;
        }
        if word.contains("TIOCSTI")
            || word.contains("0x5412")
            || word.contains("21522")
            || word.starts_with("/dev/pts/")
            || word == "/dev/tty"
        {
            found.inject = true;
        }
    }
}

/// True when the words after `cargo` name the `run` subcommand, after cargo's global options
/// (`-q`, `--offline`, `--color auto`, `-Z flag`, ...) and a `+toolchain` word.
fn cargo_runs(words: &[String]) -> bool {
    let mut i = 0;
    while let Some(w) = words.get(i) {
        if w == "run" {
            return true;
        }
        if w.starts_with('+') {
            i += 1;
        } else if w.starts_with('-') && w != "--" {
            let takes_value = matches!(w.as_str(), "--color" | "--config" | "-C" | "-Z");
            i += if takes_value { 2 } else { 1 };
        } else {
            return false;
        }
    }
    false
}

/// `stapel hook ...` run by an agent, and `stapel ok|close|findings import|ledger add|tokens
/// import-records` with a `--grant` or a run-time word (`$`) after the action, whether as
/// `stapel` or `cargo run ... --`.
/// The action and the sub-action are compared in any case.
fn check_stapel(name: &str, args: &[String], found: &mut Found) {
    // A case-insensitive file system runs `STAPEL` as `stapel`.
    let lower = name.to_ascii_lowercase();
    let name = lower.as_str();
    // `stapel cargo run [options] -- <action>` runs that action (STP-27 R-4); a bare
    // `cargo run ... -- <action>` is denied as cargo, but its hook or grant reason comes first.
    let wrapped = match name {
        "stapel" => args.first().is_some_and(|a| a == "cargo") && cargo_runs(&args[1..]),
        "cargo" => cargo_runs(args),
        _ => return,
    };
    let rest = if wrapped {
        match args.iter().position(|a| a == "--") {
            Some(sep) => &args[sep + 1..],
            None => return,
        }
    } else if name == "stapel" {
        args
    } else {
        return;
    };
    let Some(at) = rest.iter().position(|w| !w.starts_with('-')) else {
        return;
    };
    match rest[at].to_ascii_lowercase().as_str() {
        "hook" => found.hook = true,
        "answer" => found.answer = true,
        "ok" | "close" => {
            if rest[at + 1..]
                .iter()
                .any(|w| w.starts_with("--grant") || w.contains('$'))
            {
                found.grant = true;
            }
        }
        "findings" | "ledger" => {
            let record_action = rest
                .get(at + 1)
                .is_some_and(|w| w.eq_ignore_ascii_case("import") || w.eq_ignore_ascii_case("add"));
            if record_action
                && rest[at + 2..]
                    .iter()
                    .any(|w| w.starts_with("--grant") || w.contains('$'))
            {
                found.grant = true;
            }
        }
        "trust" => {
            if rest[at + 1..]
                .iter()
                .any(|w| w.starts_with("--grant") || w.contains('$'))
            {
                found.grant = true;
            }
        }
        "tokens" | "pyramid" => {
            let subs: &[&str] = if rest[at].eq_ignore_ascii_case("tokens") {
                &["import-records"]
            } else {
                &["accept", "set"]
            };
            if rest
                .get(at + 1)
                .is_some_and(|w| subs.iter().any(|s| w.eq_ignore_ascii_case(s)))
                && rest[at + 2..]
                    .iter()
                    .any(|w| w.starts_with("--grant") || w.contains('$'))
            {
                found.grant = true;
            }
        }
        _ => {}
    }
}

/// Programs and arguments that type into a terminal (AC-17).
fn injects_input(name: &str, args: &[String]) -> bool {
    match name {
        "xdotool" | "ydotool" | "wtype" => true,
        "tmux" => args.iter().any(|a| {
            a.starts_with("send")
                || [
                    "paste-buffer",
                    "pasteb",
                    "load-buffer",
                    "loadb",
                    "set-buffer",
                    "setb",
                ]
                .contains(&a.as_str())
        }),
        "screen" => args.iter().any(|a| a == "-X") && args.iter().any(|a| a == "stuff"),
        _ => false,
    }
}

fn check_simple(words: &[String], full: &str, depth: usize, found: &mut Found) {
    check_words(words, found);

    let mut start = 0;
    while let Some(w) = words.get(start) {
        if w == "function" {
            // `function name { ... }`: the body follows the name.
            start += 2;
        } else if RESERVED.contains(&w.as_str()) {
            start += 1;
        } else if is_assignment(w) {
            if is_alias_config(w) {
                found.push = true;
            }
            if moves_config(w) {
                found.bypass = true;
            }
            start += 1;
        } else {
            break;
        }
    }
    if start < words.len() {
        check_program(&words[start..], full, depth, false, found);
    }
}

/// `words[0]` is the program. Wrappers make every later word a candidate program.
fn check_program(words: &[String], full: &str, depth: usize, under_xargs: bool, found: &mut Found) {
    let Some((program, args)) = words.split_first() else {
        return;
    };
    if !found.spend(words.len()) {
        return;
    }
    let name = base_name(program);

    if clears_claudecode(name, args) {
        found.bypass = true;
    }
    if injects_input(name, args) {
        found.inject = true;
    }
    check_stapel(name, args, found);
    if name == "cargo" {
        found.cargo = true;
    }
    if WRAPPERS.contains(&name) {
        for arg in args.iter().filter(|a| a.contains(char::is_whitespace)) {
            scan(arg, full, depth + 1, found);
        }
        let under_xargs = name == "xargs";
        for i in 0..args.len() {
            // The word after `stapel` is its subcommand, not a program; but only when `stapel`
            // is the program the wrapper runs, not the value of a wrapper option.
            if i > 0
                && base_name(&args[i - 1]) == "stapel"
                && base_name(&args[i]) == "cargo"
                && !(i > 1 && takes_value(&args[i - 2]))
            {
                continue;
            }
            // Later wrappers are covered by this loop, so they are not expanded again.
            if !WRAPPERS.contains(&base_name(&args[i])) {
                check_program(&args[i..], full, depth, under_xargs, found);
            } else {
                if clears_claudecode(base_name(&args[i]), &args[i + 1..]) {
                    found.bypass = true;
                }
                if injects_input(base_name(&args[i]), &args[i + 1..]) {
                    found.inject = true;
                }
            }
            if found.too_deep {
                return;
            }
        }
    } else if name == "eval" {
        scan(&args.join(" "), full, depth + 1, found);
    } else if SHELLS.contains(&name) {
        match shell_script(args) {
            Some(script) => scan(script, full, depth + 1, found),
            // A shell with no -c and no script file reads its script from stdin: a pipe or a
            // here-string, whose text is somewhere in the full command.
            None if !args.iter().any(|a| !a.starts_with('-')) => {
                if full.contains("push") {
                    found.push = true;
                }
            }
            None => {}
        }
    } else if let Some(sub) = name.strip_prefix("git-") {
        if PUSH_SUBCOMMANDS.contains(&sub) {
            found.push = true;
        }
    } else if name == "git" {
        check_git(args, full, depth, under_xargs, found);
    }
}

/// Wrapper options that take the next word as their value (`env -u NAME`, `xargs -I STR`,
/// `env -C DIR`): the word after one is not the wrapper's program.
fn takes_value(option: &str) -> bool {
    matches!(
        option,
        "-u" | "-C"
            | "-I"
            | "-n"
            | "-L"
            | "-P"
            | "-s"
            | "-d"
            | "-E"
            | "-a"
            | "-S"
            | "-U"
            | "-g"
            | "--unset"
            | "--chdir"
            | "--split-string"
            | "--max-args"
            | "--max-procs"
            | "--max-lines"
            | "--max-chars"
            | "--delimiter"
            | "--arg-file"
            | "--eof"
            | "--user"
            | "--group"
    )
}

/// Commands that remove CLAUDECODE from what child processes see.
fn clears_claudecode(name: &str, args: &[String]) -> bool {
    // Any Claude Code variable: CLAUDECODE and CLAUDE_CODE_ENTRYPOINT mark the agent's shell for
    // `ok`, `close` and pre-push; CLAUDE_CODE_EXECPATH tells a forged hook call from a real one.
    let names_it = args.iter().any(|a| a.contains("CLAUDE"));
    match name {
        "unset" => names_it,
        "export" | "declare" | "typeset" | "local" => {
            names_it && args.iter().any(|a| a == "-n" || a.starts_with('+'))
                || args.iter().any(|a| moves_config(a))
        }
        "env" => {
            // Only env's own options and assignments, before the program it runs.
            let mut i = 0;
            while let Some(a) = args.get(i) {
                if a == "-u" || a == "--unset" {
                    if args.get(i + 1).is_some_and(|v| v.contains("CLAUDE")) {
                        return true;
                    }
                    i += 2;
                    continue;
                }
                let clears = a == "-"
                    || (a.len() > 3 && "--ignore-environment".starts_with(a.as_str()))
                    || (a.starts_with('-') && !a.starts_with("--") && a.contains('i'))
                    || a.contains("CLAUDE")
                    || moves_config(a);
                if clears {
                    return true;
                }
                if a.starts_with('-') || is_assignment(a) {
                    i += 1;
                } else {
                    return false;
                }
            }
            false
        }
        "exec" => args
            .iter()
            .take_while(|a| a.starts_with('-'))
            .any(|a| !a.starts_with("--") && a.contains('c')),
        _ => false,
    }
}

/// Assignments that take CLAUDECODE away or move where git reads its config and hooks.
fn moves_config(word: &str) -> bool {
    const NAMES: [&str; 9] = [
        "CLAUDECODE",
        "CLAUDE_CODE_ENTRYPOINT",
        "CLAUDE_CODE_EXECPATH",
        "HOME",
        "XDG_CONFIG_HOME",
        "GIT_CONFIG_GLOBAL",
        "GIT_CONFIG_SYSTEM",
        "GIT_DIR",
        "GIT_COMMON_DIR",
    ];
    word.split_once('=')
        .is_some_and(|(name, _)| NAMES.contains(&name))
}

/// The script after `-c` (or a flag cluster with `c`, like `-lc`), skipping a `--`.
pub(crate) fn shell_script(args: &[String]) -> Option<&str> {
    let i = args
        .iter()
        .position(|a| a.starts_with('-') && !a.starts_with("--") && a.contains('c'))?;
    let mut rest = args[i + 1..].iter().map(String::as_str);
    match rest.next()? {
        "--" => rest.next(),
        script => Some(script),
    }
}

fn check_git(args: &[String], full: &str, depth: usize, under_xargs: bool, found: &mut Found) {
    let mut i = 0;
    while let Some(arg) = args.get(i) {
        if let Some(spec) = arg.strip_prefix("--config-env=") {
            if spec.to_ascii_lowercase().starts_with("alias.") {
                found.push = true;
            }
            i += 1;
        } else if arg.len() > 2 && arg.starts_with("-c") {
            check_git_config(&arg[2..], full, depth, found);
            i += 1;
        } else if GIT_VALUE_OPTIONS.contains(&arg.as_str()) {
            let value = args.get(i + 1).map(String::as_str).unwrap_or_default();
            if arg == "--config-env" && value.to_ascii_lowercase().starts_with("alias.") {
                found.push = true;
            }
            if arg == "-c" {
                check_git_config(value, full, depth, found);
            }
            i += 2;
        } else if arg.starts_with('-') {
            i += 1;
        } else {
            check_subcommand(arg, &args[i + 1..], full, depth, found);
            return;
        }
    }
    // `xargs git` takes the subcommand from its input.
    if under_xargs {
        found.push = true;
    }
}

/// A `-c key=value`: a push alias, or a value git may run (pager, editor, ssh command).
fn check_git_config(config: &str, full: &str, depth: usize, found: &mut Found) {
    if config.to_ascii_lowercase().starts_with("alias.") && is_push_alias(config) {
        found.push = true;
    }
    if let Some((_, value)) = config.split_once('=') {
        scan(value.trim_start_matches('!'), full, depth + 1, found);
    }
}

fn check_subcommand(sub: &str, rest: &[String], full: &str, depth: usize, found: &mut Found) {
    if sub == "commit" {
        found.commit = true;
    }
    // A `$` or `{}` in the subcommand is only filled in at run time.
    if PUSH_SUBCOMMANDS.contains(&sub) || sub.contains('$') || sub.contains("{}") {
        found.push = true;
        return;
    }
    if sub == "subtree" {
        if rest
            .iter()
            .find(|a| !a.starts_with('-'))
            .is_some_and(|a| a == "push")
        {
            found.push = true;
        }
    } else if RUNS_ARGUMENTS.contains(&sub) {
        // Each argument may be a command line, and any later word may start one
        // (`git submodule foreach git push`, `git bisect run git push`).
        for (i, arg) in rest.iter().enumerate() {
            scan(arg.trim_start_matches('-'), full, depth + 1, found);
            check_program(&rest[i..], full, depth + 1, false, found);
        }
    }
}

/// `alias.<name>=<value>` whose value pushes, e.g. `alias.p=push` or `alias.p=!git push`.
fn is_push_alias(config: &str) -> bool {
    let Some((_, value)) = config.split_once('=') else {
        return false;
    };
    match value.strip_prefix('!') {
        Some(script) => is_git_push(script),
        None => value
            .split_whitespace()
            .next()
            .is_some_and(|sub| PUSH_SUBCOMMANDS.contains(&sub)),
    }
}

/// `GIT_CONFIG_PARAMETERS`, `GIT_CONFIG_KEY_<n>` and similar that define an alias: what the
/// alias runs is not visible here.
fn is_alias_config(assignment: &str) -> bool {
    let (name, value) = assignment.split_once('=').unwrap_or_default();
    name.starts_with("GIT_CONFIG") && value.to_ascii_lowercase().contains("alias.")
}

pub(crate) fn base_name(program: &str) -> &str {
    program.rsplit('/').next().unwrap_or(program)
}

pub(crate) fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && name.chars().all(|c| c == '_' || c.is_ascii_alphanumeric())
            && !name.starts_with(|c: char| c.is_ascii_digit())
    })
}

type Chars<'a> = std::iter::Peekable<std::str::Chars<'a>>;

/// Reads a `( ... )` group after its opening parenthesis and adds its text to `nested`. When the
/// end is not found, the text is also added in forms that hide nothing (line by line, and with
/// the quotes taken out), so that the call fails towards a denial.
fn take_group(chars: &mut Chars, nested: &mut Vec<String>) {
    let (body, closed) = take_balanced(chars, 0);
    if !closed {
        nested.extend(body.lines().map(str::to_string));
        nested.push(body.replace(['\'', '"', '`'], " "));
    }
    nested.push(body);
}

/// The nesting of groups that is read exactly; deeper text is taken to the end unread.
const MAX_GROUP_DEPTH: usize = 32;

/// Collects the body of a `( ... )` group after its opening parenthesis, up to the parenthesis
/// that closes it as Bash finds it: parentheses in quotes, in `$'...'`, in a comment, after a
/// backslash and in heredoc bodies do not count. The flag tells whether the end was found.
fn take_balanced(chars: &mut Chars, level: usize) -> (String, bool) {
    let mut body = String::new();
    if level > MAX_GROUP_DEPTH {
        body.extend(chars.by_ref());
        return (body, false);
    }
    let mut depth = 1;
    let mut word_start = true;
    let mut heredocs: Vec<(String, bool)> = Vec::new();
    while let Some(c) = chars.next() {
        let was_start = word_start;
        word_start = false;
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return (body, true);
                }
            }
            '\\' => {
                body.push(c);
                if let Some(e) = chars.next() {
                    body.push(e);
                }
                continue;
            }
            '\'' => {
                body.push(c);
                for q in chars.by_ref() {
                    body.push(q);
                    if q == '\'' {
                        break;
                    }
                }
                continue;
            }
            '"' => {
                body.push(c);
                while let Some(q) = chars.next() {
                    body.push(q);
                    match q {
                        '"' => break,
                        '\\' => {
                            if let Some(e) = chars.next() {
                                body.push(e);
                            }
                        }
                        '$' if chars.peek() == Some(&'(') => {
                            chars.next();
                            body.push('(');
                            let (inner, closed) = take_balanced(chars, level + 1);
                            body.push_str(&inner);
                            if !closed {
                                return (body, false);
                            }
                            body.push(')');
                        }
                        _ => {}
                    }
                }
                continue;
            }
            '$' if chars.peek() == Some(&'\'') => {
                chars.next();
                body.push_str("$'");
                while let Some(q) = chars.next() {
                    body.push(q);
                    match q {
                        '\'' => break,
                        '\\' => {
                            if let Some(e) = chars.next() {
                                body.push(e);
                            }
                        }
                        _ => {}
                    }
                }
                continue;
            }
            '$' if chars.peek() == Some(&'(') => {
                chars.next();
                body.push_str("$(");
                let (inner, closed) = take_balanced(chars, level + 1);
                body.push_str(&inner);
                if !closed {
                    return (body, false);
                }
                body.push(')');
                continue;
            }
            '#' if was_start => {
                body.push(c);
                while let Some(&n) = chars.peek() {
                    if n == '\n' {
                        break;
                    }
                    body.push(n);
                    chars.next();
                }
                continue;
            }
            '<' if chars.peek() == Some(&'<') => {
                chars.next();
                if chars.peek() == Some(&'<') {
                    // `<<<` is a here-string, no heredoc.
                    chars.next();
                    body.push_str("<<<");
                    continue;
                }
                let strip = chars.peek() == Some(&'-');
                if strip {
                    chars.next();
                }
                let delimiter = read_heredoc_delimiter(chars);
                body.push_str(if strip { "<<-" } else { "<<" });
                if delimiter.is_empty() {
                    continue;
                }
                body.push_str(" '");
                body.push_str(&delimiter);
                body.push('\'');
                heredocs.push((delimiter, strip));
                continue;
            }
            '\n' => {
                body.push(c);
                for (delimiter, strip) in std::mem::take(&mut heredocs) {
                    body.push_str(&read_heredoc_body(chars, &delimiter, strip));
                    body.push('\n');
                    body.push_str(&delimiter);
                    body.push('\n');
                }
                word_start = true;
                continue;
            }
            c if c.is_whitespace() || matches!(c, ';' | '&' | '|') => word_start = true,
            _ => {}
        }
        body.push(c);
    }
    (body, false)
}

/// Reads the body of a `$'...'` word after its opening quote into `word`, with the escapes
/// Bash knows: one letter, `\'`, `\"`, `\\`, `\?`, octal, `\xHH`, `\uHHHH` and `\UHHHHHHHH`. An
/// open quote reads to the end of the text.
fn read_ansi_quoted(chars: &mut Chars, word: &mut String) {
    fn number(chars: &mut Chars, radix: u32, most: usize) -> Option<u32> {
        let mut value: Option<u32> = None;
        for _ in 0..most {
            let Some(d) = chars.peek().and_then(|c| c.to_digit(radix)) else {
                break;
            };
            chars.next();
            value = Some(value.unwrap_or(0).wrapping_mul(radix).wrapping_add(d));
        }
        value
    }
    while let Some(q) = chars.next() {
        match q {
            '\'' => break,
            '\\' => {
                let Some(e) = chars.next() else { break };
                let pushed = match e {
                    'a' => Some('\u{7}'),
                    'b' => Some('\u{8}'),
                    'e' | 'E' => Some('\u{1b}'),
                    'f' => Some('\u{c}'),
                    'n' => Some('\n'),
                    'r' => Some('\r'),
                    't' => Some('\t'),
                    'v' => Some('\u{b}'),
                    '\\' | '\'' | '"' | '?' => Some(e),
                    '0'..='7' => {
                        let mut value = e.to_digit(8).unwrap_or(0);
                        for _ in 0..2 {
                            let Some(d) = chars.peek().and_then(|c| c.to_digit(8)) else {
                                break;
                            };
                            chars.next();
                            value = value * 8 + d;
                        }
                        char::from_u32(value & 0xff)
                    }
                    'x' => match number(chars, 16, 2) {
                        Some(v) => char::from_u32(v),
                        None => {
                            word.push_str("\\x");
                            continue;
                        }
                    },
                    'u' | 'U' => match number(chars, 16, if e == 'u' { 4 } else { 8 }) {
                        Some(v) => char::from_u32(v),
                        None => {
                            word.push('\\');
                            word.push(e);
                            continue;
                        }
                    },
                    _ => {
                        word.push('\\');
                        word.push(e);
                        continue;
                    }
                };
                // A value that is no character (a surrogate) keeps its place as `?`.
                word.push(pushed.unwrap_or('?'));
            }
            _ => word.push(q),
        }
    }
}

/// Reads the delimiter word after `<<` or `<<-`, without its quotes and backslashes.
fn read_heredoc_delimiter(chars: &mut Chars) -> String {
    while chars.peek().is_some_and(|&c| c == ' ' || c == '\t') {
        chars.next();
    }
    let mut delimiter = String::new();
    while let Some(&c) = chars.peek() {
        match c {
            '\'' => {
                chars.next();
                for q in chars.by_ref() {
                    if q == '\'' {
                        break;
                    }
                    delimiter.push(q);
                }
            }
            '"' => {
                chars.next();
                while let Some(q) = chars.next() {
                    match q {
                        '"' => break,
                        '\\' => {
                            if let Some(e) = chars.next() {
                                delimiter.push(e);
                            }
                        }
                        _ => delimiter.push(q),
                    }
                }
            }
            '\\' => {
                chars.next();
                if let Some(e) = chars.next() {
                    delimiter.push(e);
                }
            }
            c if c.is_whitespace() || ";&|()<>".contains(c) => break,
            _ => {
                chars.next();
                delimiter.push(c);
            }
        }
    }
    delimiter
}

/// Reads the lines of a heredoc body up to its end line (not returned); without an end line the
/// rest of the text is the body.
fn read_heredoc_body(chars: &mut Chars, delimiter: &str, strip_tabs: bool) -> String {
    let mut body = String::new();
    loop {
        let mut line = String::new();
        let mut ended = true;
        for c in chars.by_ref() {
            if c == '\n' {
                ended = false;
                break;
            }
            line.push(c);
        }
        let compared = if strip_tabs {
            line.trim_start_matches('\t')
        } else {
            line.as_str()
        };
        if compared == delimiter {
            return body;
        }
        if !body.is_empty() || !line.is_empty() || !ended {
            if !body.is_empty() {
                body.push('\n');
            }
            body.push_str(&line);
        }
        if ended {
            return body;
        }
    }
}

/// Splits shell text into simple commands of unquoted words, plus the nested scripts found in
/// `$( )`, backticks and process substitution `<( )`, and the targets of redirections. A command substitution leaves the word
/// `$` in its place, since its value is only known at run time. Not a full shell parser: it
/// knows quotes, backslashes and line continuation, the separators `; & | ( )` and newline,
/// and drops redirections, which is enough to find each program and its arguments. Heredoc
/// bodies are read as commands, which can only deny more, never less.
/// What `lex` found: simple commands, nested scripts, and redirection targets.
pub(crate) struct Lexed {
    pub(crate) commands: Vec<Vec<String>>,
    pub(crate) nested: Vec<String>,
    pub(crate) targets: Vec<String>,
    /// The folder each command runs in, as `cd` left it (STP-80); one for each of `commands`.
    pub(crate) command_dirs: Vec<Dir>,
    /// What each of `nested` is and the folder it starts in (STP-80).
    pub(crate) nested_info: Vec<Nested>,
    /// The targets of the redirections that write, with the folder they are relative to (STP-80).
    pub(crate) writes: Vec<(String, Dir)>,
}

// The two macros end a word and a command at the end of the text too, where they set state that
// no later step reads.
#[allow(unused_assignments)]
pub(crate) fn lex(text: &str) -> Lexed {
    let mut commands = Vec::new();
    let mut nested: Vec<String> = Vec::new();
    let mut targets = Vec::new();
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut skip_next_word = false;
    // The word after the operator is the path of a write, not of a read.
    let mut write_next_word = false;
    // Heredocs opened on the current line: the delimiter and whether `<<-` strips tabs.
    let mut heredocs: Vec<(String, bool)> = Vec::new();
    let mut chars = text.chars().peekable();
    let mut command_dirs: Vec<Dir> = Vec::new();
    let mut nested_info: Vec<Nested> = Vec::new();
    let mut writes: Vec<(String, Dir)> = Vec::new();
    // The folder of the next command, the folders outside the open `( )` groups, the first command
    // of the current line, and the depth of an open `[[ ]]` and `(( ))`.
    let mut dir = Dir::Here;
    let mut dir_stack: Vec<Dir> = Vec::new();
    let mut line_start = 0;
    let mut in_test = false;
    let mut arith = 0usize;

    macro_rules! end_word {
        () => {
            if in_word {
                let w = std::mem::take(&mut word);
                if skip_next_word {
                    skip_next_word = false;
                    if write_next_word {
                        write_next_word = false;
                        writes.push((w.clone(), dir.clone()));
                    }
                    targets.push(w);
                } else {
                    if w == "]]" {
                        in_test = false;
                    }
                    if w == "[[" && words.iter().all(|r| RESERVED.contains(&r.as_str())) {
                        in_test = true;
                    }
                    words.push(w);
                }
                in_word = false;
            }
        };
    }
    macro_rules! end_command {
        () => {
            if !words.is_empty() {
                let done = std::mem::take(&mut words);
                command_dirs.push(dir.clone());
                if let Some(target) = cd_target(&done) {
                    dir = dir.after_cd(target);
                }
                commands.push(done);
            }
        };
    }

    // After `$(`: the nested script of the substitution. Written `$((`, it is arithmetic, and its
    // signs `<` and `>` write nothing.
    macro_rules! substitution {
        () => {
            let arithmetic = chars.peek() == Some(&'(');
            let before = nested.len();
            take_group(&mut chars, &mut nested);
            if arithmetic {
                while nested_info.len() < before {
                    nested_info.push(Nested {
                        dir: dir.clone(),
                        kind: NestedKind::Script,
                    });
                }
                while nested_info.len() < nested.len() {
                    nested_info.push(Nested {
                        dir: dir.clone(),
                        kind: NestedKind::Arithmetic,
                    });
                }
            }
        };
    }

    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                in_word = true;
                for q in chars.by_ref() {
                    if q == '\'' {
                        break;
                    }
                    word.push(q);
                }
            }
            '"' => {
                in_word = true;
                while let Some(q) = chars.next() {
                    match q {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('\n') | None => {}
                            Some(e) => word.push(e),
                        },
                        '$' if chars.peek() == Some(&'(') => {
                            chars.next();
                            substitution!();
                            word.push('$');
                        }
                        '`' => {
                            nested.push(chars.by_ref().take_while(|&s| s != '`').collect());
                            word.push('$');
                        }
                        _ => word.push(q),
                    }
                }
            }
            '\\' => match chars.next() {
                // Line continuation: the pair disappears.
                Some('\n') | None => {}
                Some(e) => {
                    in_word = true;
                    word.push(e);
                }
            },
            '$' if chars.peek() == Some(&'(') => {
                chars.next();
                substitution!();
                in_word = true;
                word.push('$');
            }
            // `$'...'`: Bash reads the escapes; the `$` is no part of the word.
            '$' if chars.peek() == Some(&'\'') => {
                chars.next();
                in_word = true;
                read_ansi_quoted(&mut chars, &mut word);
            }
            // `$"..."` is read as `"..."`.
            '$' if chars.peek() == Some(&'"') => {}
            // A word that starts with `#` is a comment up to the end of the line.
            '#' if !in_word => {
                while chars.peek().is_some_and(|&n| n != '\n') {
                    chars.next();
                }
            }
            '`' => {
                nested.push(chars.by_ref().take_while(|&s| s != '`').collect());
                in_word = true;
                word.push('$');
            }
            // In `[[ ... ]]` and `(( ... ))` the signs are comparisons, no redirections.
            '>' | '<' if in_test || arith > 0 => {
                in_word = true;
                word.push(c);
            }
            '>' | '<' if chars.peek() == Some(&'(') => {
                // Process substitution: a nested script, no redirection target.
                chars.next();
                end_word!();
                take_group(&mut chars, &mut nested);
            }
            '>' | '<' => {
                // `2>&1`, `>log`, `<<EOF`, `<<<word`: drop a leading fd number and the target.
                if in_word && word.chars().all(|d| d.is_ascii_digit()) {
                    word.clear();
                    in_word = false;
                }
                end_word!();
                let mut op = String::from(c);
                while let Some(&n) = chars.peek().filter(|&&n| n == '>' || n == '<') {
                    op.push(n);
                    chars.next();
                }
                // `>`, `>>`, `>|`, `&>` and `<>` write; `>&word` writes when the word is no number.
                let writes_file = op.starts_with('>') || op == "<>";
                if op == "<<" && chars.peek() != Some(&'&') {
                    let strip = chars.peek() == Some(&'-');
                    if strip {
                        chars.next();
                    }
                    let delimiter = read_heredoc_delimiter(&mut chars);
                    if !delimiter.is_empty() {
                        heredocs.push((delimiter, strip));
                    }
                } else if chars.peek() == Some(&'&') {
                    chars.next();
                    let mut moved = false;
                    while chars
                        .peek()
                        .is_some_and(|n| n.is_ascii_digit() || *n == '-')
                    {
                        moved = true;
                        chars.next();
                    }
                    if !moved && op.starts_with('>') {
                        skip_next_word = true;
                        write_next_word = true;
                    }
                } else {
                    skip_next_word = true;
                    write_next_word = writes_file;
                    if op.ends_with('>') && chars.peek() == Some(&'|') {
                        chars.next();
                    }
                }
            }
            // `((` at the start of a command opens an arithmetic command.
            '(' if arith == 0
                && !in_word
                && chars.peek() == Some(&'(')
                && words.iter().all(|r| RESERVED.contains(&r.as_str())) =>
            {
                chars.next();
                end_command!();
                arith = 2;
            }
            '(' if arith > 0 => {
                end_word!();
                arith += 1;
            }
            ')' if arith > 0 => {
                end_word!();
                arith -= 1;
                if arith == 0 {
                    end_command!();
                }
            }
            ';' | '&' | '|' | '(' | ')' | '\n' => {
                end_word!();
                skip_next_word = false;
                write_next_word = false;
                end_command!();
                if c == ';' || c == '\n' {
                    in_test = false;
                }
                if c == '(' {
                    dir_stack.push(dir.clone());
                } else if c == ')'
                    && let Some(outer) = dir_stack.pop()
                {
                    dir = outer;
                }
                if c == '\n' {
                    for (delimiter, strip) in std::mem::take(&mut heredocs) {
                        let body = read_heredoc_body(&mut chars, &delimiter, strip);
                        let shell = commands[line_start..].iter().any(|w| runs_shell(w));
                        while nested_info.len() < nested.len() {
                            nested_info.push(Nested {
                                dir: dir.clone(),
                                kind: NestedKind::Script,
                            });
                        }
                        // The body whole, and line by line, so that a quote in one line hides
                        // no later line; the commands in it are checked as in any script.
                        if body.contains('\n') {
                            for line in body.lines() {
                                nested.push(line.to_string());
                                nested_info.push(Nested {
                                    dir: dir.clone(),
                                    kind: NestedKind::BodyLine(shell),
                                });
                            }
                        }
                        nested.push(body);
                        nested_info.push(Nested {
                            dir: dir.clone(),
                            kind: NestedKind::Body(shell),
                        });
                    }
                    line_start = commands.len();
                }
            }
            c if c.is_whitespace() => end_word!(),
            c => {
                in_word = true;
                word.push(c);
            }
        }
        // What a nested script found in this step starts in: the folder as `cd` left it.
        while nested_info.len() < nested.len() {
            nested_info.push(Nested {
                dir: dir.clone(),
                kind: NestedKind::Script,
            });
        }
    }
    end_word!();
    end_command!();
    Lexed {
        commands,
        nested,
        targets,
        command_dirs,
        nested_info,
        writes,
    }
}

/// A Bash command that is exactly one `stapel ok|close|findings import|ledger add|tokens
/// import-records` call (STP-2 AC-15).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    /// `stapel` (as written) or `cargo run [options] --`.
    pub program: Vec<String>,
    /// `ok`, `close`, `findings import`, `ledger add` or `tokens import-records`.
    pub action: String,
    /// The words after the action, assignments and redirections dropped.
    pub args: Vec<String>,
}

/// The `stapel ok|close|findings import|ledger add|tokens import-records` call when `command` is
/// exactly one simple command, else `None`.
pub fn plain_invocation(command: &str) -> Option<Invocation> {
    let lexed = lex(command);
    if lexed.commands.len() != 1 || !lexed.nested.is_empty() {
        return None;
    }
    let words: Vec<String> = lexed.commands[0]
        .iter()
        .skip_while(|w| is_assignment(w))
        .cloned()
        .collect();
    let (program, rest) = match words.first().map(|w| base_name(w)) {
        Some("stapel") if words.get(1).is_some_and(|w| w == "cargo") && cargo_runs(&words[2..]) => {
            let sep = words.iter().position(|w| w == "--")?;
            (words[..=sep].to_vec(), &words[sep + 1..])
        }
        Some("stapel") => (words[..1].to_vec(), &words[1..]),
        _ => return None,
    };
    let at = rest.iter().position(|w| !w.starts_with('-'))?;
    let action = rest[at].to_ascii_lowercase();
    let (action, from) = match action.as_str() {
        "ok" | "close" | "trust" => (action, at + 1),
        "findings" | "ledger" => {
            let sub = rest.get(at + 1)?.to_ascii_lowercase();
            if (action == "findings") != (sub == "import") || (action == "ledger") != (sub == "add")
            {
                return None;
            }
            (format!("{action} {sub}"), at + 2)
        }
        "tokens" => {
            // Only `tokens import-records`; `tokens import`, `tokens add` and `tokens` alone
            // are not read.
            if !rest.get(at + 1)?.eq_ignore_ascii_case("import-records") {
                return None;
            }
            ("tokens import-records".to_string(), at + 2)
        }
        "pyramid" => {
            // Only `pyramid accept` and `pyramid set`; `pyramid`, `pyramid propose`, `--list` and
            // `--time` run freely.
            let sub = rest.get(at + 1)?.to_ascii_lowercase();
            if sub != "accept" && sub != "set" {
                return None;
            }
            (format!("pyramid {sub}"), at + 2)
        }
        _ => return None,
    };
    Some(Invocation {
        program,
        action,
        args: rest[from..].to_vec(),
    })
}
