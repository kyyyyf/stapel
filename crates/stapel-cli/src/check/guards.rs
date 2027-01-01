//! The guards of `stapel check`: the project commands, the guards with their reach lines, the pyramid
//! guard and the target point (STP-86).

use super::{Prepared, Runner, printable, short};
use stapel_core::build_inputs;
use stapel_core::check_record::{GuardRecord, ProjectCommand, PyramidRecord};
use stapel_core::runner::run_program;
use stapel_core::steps::git_text;
use std::path::Path;

/// A failing project command prints this many lines of its output.
const PROJECT_TAIL: usize = 20;

/// What the guards stage gives to the record and to the result.
pub(super) struct Done {
    /// Whether the project commands, the guards, the pyramid guard and the target point pass.
    pub(super) ok: bool,
    pub(super) project: Vec<ProjectCommand>,
    pub(super) guards: Vec<GuardRecord>,
    pub(super) pyramid: Option<PyramidRecord>,
    pub(super) target: &'static str,
}

/// Runs the project commands, the guards, the pyramid guard and the target point and prints their
/// lines.
pub(super) fn run(p: &Prepared, runner: &Runner<'_>) -> Done {
    let (root, ticket, at) = (&p.root, &p.ticket, &p.at);
    let (config, check, bounds) = (&p.config, &p.check, p.bounds());
    let level_now = &p.level_now;
    let mut ok = true;
    // The project commands run after the suite, at `head` and `full` (STP-37 AC-2, AC-4, AC-5).
    let project_commands: &[String] = check.project.as_deref().unwrap_or(&[]);
    let mut project_json: Vec<ProjectCommand> = Vec::new();
    if !project_commands.is_empty() {
        if level_now == "steps" {
            say!("project: skipped: level steps");
        } else {
            for (command, outcome) in runner.project(project_commands) {
                ok &= outcome == "pass" || outcome == "skipped";
                project_json.push(ProjectCommand::new(&command, outcome));
            }
        }
    }
    // The guards run after the project commands, at `head` and `full` (STP-41 AC-3 to AC-5).
    let guard_entries: &[stapel_core::config::GuardEntry] = config
        .guards
        .as_ref()
        .map(|g| g.check.as_slice())
        .unwrap_or(&[]);
    let mut guards_json: Vec<GuardRecord> = Vec::new();
    if !guard_entries.is_empty() {
        if level_now == "steps" {
            say!("guards: skipped: level steps");
        } else {
            let guards_dir = config.guards.as_ref().map_or("", |g| g.dir.as_str());
            for line in guard_reach(&root, guards_dir, guard_entries) {
                warn!("{line}");
            }
            for (entry, (outcome, new, removed)) in guard_entries
                .iter()
                .zip(runner.guards(guards_dir, guard_entries))
            {
                ok &= outcome == "pass";
                guards_json.push(GuardRecord::new(&entry.name, outcome, new, removed));
            }
        }
    }
    // The pyramid guard runs after the guards, at `head` and `full`, when the project names a target
    // (STP-57).
    let mut pyramid_json: Option<PyramidRecord> = None;
    if crate::pyramid::has_target(&root) {
        if level_now == "steps" {
            say!("pyramid: skipped: level steps");
        } else {
            let guards_dir = config.guards.as_ref().map_or("", |g| g.dir.as_str());
            let (passes, json) = runner.pyramid(guards_dir);
            ok &= passes;
            pyramid_json = Some(json);
        }
    }
    // The target point (STP-64): a changed target needs a decision, at every level.
    // The reference commit is the merge base with the base branch, else the ticket base (AC-18).
    let reference = bounds
        .base
        .map(|base| crate::review::pack_base(&root, base, bounds.base_branch, &at));
    let target_outcome = target_point(&root, &ticket.key, &at, reference.as_deref());
    ok &= target_outcome != "undecided";
    Done {
        ok,
        project: project_json,
        guards: guards_json,
        pyramid: pyramid_json,
        target: target_outcome,
    }
}

/// The command words of a guard's command, each with whether it starts a command (STP-43 AC-3): the
/// command is split at white space and at `; | & ( ) < >` and a backtick, then each `'` and `"` goes.
/// A newline separates commands like `;` (STP-46 AC-3), so the first word after it starts a command. A
/// newline right after an odd run of `\` is a continuation (STP-46 AC-4): the last `\` and the newline
/// go and separate nothing, and the pieces on both sides join into one word when no space is beside them.
fn command_words(command: &str) -> Vec<(String, bool)> {
    let mut words: Vec<(String, bool)> = Vec::new();
    let mut piece = String::new();
    let mut starts = true;
    let mut next_starts = true;
    let mut flush = |piece: &mut String, starts: &mut bool, next_starts: &mut bool| {
        if !piece.is_empty() {
            let word: String = piece.chars().filter(|c| !matches!(c, '\'' | '"')).collect();
            if !word.is_empty() {
                words.push((word, *starts));
                *next_starts = false;
            }
            piece.clear();
        }
        *starts = *next_starts;
    };
    let mut previous = ' ';
    let mut backslashes = 0usize;
    for c in command.chars() {
        let after_redirect = matches!(previous, '<' | '>');
        previous = c;
        let run = backslashes;
        backslashes = if c == '\\' { run + 1 } else { 0 };
        if c == '&' && after_redirect {
            // The `&` of `2>&1` is part of the redirection and starts no word.
            continue;
        }
        if c == '\n' {
            if run % 2 == 1 {
                // A continuation: the `\` and the newline start no command and no word.
                piece.pop();
            } else {
                flush(&mut piece, &mut starts, &mut next_starts);
                next_starts = true;
                starts = true;
            }
        } else if c.is_whitespace() {
            flush(&mut piece, &mut starts, &mut next_starts);
        } else if matches!(c, ';' | '|' | '&' | '(' | '`') {
            flush(&mut piece, &mut starts, &mut next_starts);
            next_starts = true;
            starts = true;
        } else if matches!(c, ')' | '<' | '>') {
            flush(&mut piece, &mut starts, &mut next_starts);
        } else {
            piece.push(c);
        }
    }
    flush(&mut piece, &mut starts, &mut next_starts);
    words
}

/// The reach warnings of the guards: for each guard one line for each distinct script or config of its
/// command that is an existing regular file of the working tree at `root` outside `dir` (STP-43 AC-3).
pub(crate) fn guard_reach(
    root: &Path,
    dir: &str,
    entries: &[stapel_core::config::GuardEntry],
) -> Vec<String> {
    const INTERPRETERS: [&str; 8] = [
        "sh", "bash", "zsh", "node", "python", "python3", "ruby", "perl",
    ];
    let inside = dir.trim_end_matches('/');
    let outside_file = |word: &str| -> Option<String> {
        let rel = word.strip_prefix("./").unwrap_or(word);
        if rel.starts_with('/')
            || rel.contains(['$', '*', '?', '~', '{'])
            || rel.split('/').any(|p| matches!(p, "" | "." | ".."))
        {
            return None;
        }
        let (rel_lower, inside_lower) = (rel.to_lowercase(), inside.to_lowercase());
        let covered = rel_lower == inside_lower
            || rel_lower
                .strip_prefix(&inside_lower)
                .is_some_and(|rest| rest.starts_with('/'));
        if covered || !std::fs::metadata(root.join(rel)).is_ok_and(|m| m.is_file()) {
            return None;
        }
        Some(rel.to_string())
    };
    let mut lines = Vec::new();
    for entry in entries {
        let mut seen: Vec<String> = Vec::new();
        let mut reach: Vec<&str> = Vec::new();
        let words = command_words(&entry.command);
        let mut after_interpreter = false;
        let mut config_next = false;
        for (word, starts) in &words {
            if *starts {
                after_interpreter = false;
                config_next = false;
                reach.push(word);
            } else if config_next {
                config_next = false;
                reach.push(word);
            } else if after_interpreter && !word.starts_with('-') {
                after_interpreter = false;
                reach.push(word);
            }
            if *starts && INTERPRETERS.contains(&word.as_str()) {
                after_interpreter = true;
            }
            if let Some(option) = word.strip_prefix('-') {
                match option.split_once('=') {
                    Some((name, value)) if name.contains("config") => reach.push(value),
                    None if option.contains("config") => config_next = true,
                    _ => {}
                }
            }
        }
        for word in reach {
            if let Some(file) = outside_file(word) {
                if !seen.contains(&file) {
                    lines.push(format!(
                        "warning: guard {} reads {file} outside {dir}; a guard's scripts and configs belong in {dir}",
                        printable(&entry.name)
                    ));
                    seen.push(file);
                }
            }
        }
    }
    lines
}

/// The target form of the committed `.stapel/stapel.toml` at `rev`; `none` when the file is missing or
/// names no readable target.
fn target_form_at(root: &Path, rev: &str, kinds: &crate::test_kinds::Kinds) -> String {
    git_text(root, &["show", &format!("{rev}:.stapel/stapel.toml")])
        .ok()
        .and_then(|text| text.parse::<toml::Table>().ok())
        .and_then(|table| crate::pyramid::form_in(&table, kinds).ok())
        .unwrap_or_else(|| "none".into())
}

/// The target point of the check (STP-64 AC-16): compares the target form at `at` with the one at the
/// reference commit (the merge base with the base branch, else the ticket base) and prints the line to record when it changed. Returns the
/// outcome of the record: `no-base`, `same` or `undecided`.
fn target_point(root: &Path, key: &str, at: &str, reference: Option<&str>) -> &'static str {
    let Some(reference) = reference else {
        return "no-base";
    };
    let Ok(runner) = crate::pyramid::runner_of(root) else {
        return "same";
    };
    let Ok(kinds) = crate::test_kinds::load(root, stapel_core::runners::for_name(&runner).name()) else {
        return "same";
    };
    let (was, now) = (
        target_form_at(root, reference, &kinds),
        target_form_at(root, at, &kinds),
    );
    if was == now {
        return "same";
    }
    let prefix = format!("pyramid target: {now}: ");
    let decided = git_text(root, &["show", &format!("{at}:.stapel/process-ledger.jsonl")])
        .map(|text| {
            text.lines()
                .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
                .any(|r| {
                    r["kind"] == "decision"
                        && r["ticket"] == key
                        && r["note"].as_str().is_some_and(|n| n.starts_with(&prefix))
                })
        })
        .unwrap_or(false);
    if decided {
        return "decided";
    }
    say!(
        "pyramid target: changed with no decision; record: stapel ledger add --kind decision \
         --note \"pyramid target: {now}: <reason>\" {key}"
    );
    "undecided"
}

/// One path as one shell word: single-quoted, with `./` before a path that starts with `-`.
fn shell_word(path: &str) -> String {
    let path = if path.starts_with('-') {
        format!("./{path}")
    } else {
        path.to_string()
    };
    format!("'{}'", path.replace('\'', "'\\''"))
}

/// Whether a whitespace-separated word of the command is exactly `{files}`.
fn has_files_word(command: &str) -> bool {
    command.split_whitespace().any(|w| w == "{files}")
}

/// The command with each whole word `{files}` replaced by `list`, joined by spaces.
fn replace_files_word(command: &str, list: &[String]) -> String {
    let joined = list.join(" ");
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if word == "{files}" {
            out.push_str(&joined);
        } else {
            out.push_str(word);
        }
        word.clear();
    };
    for c in command.chars() {
        if c.is_whitespace() {
            flush(&mut word, &mut out);
            out.push(c);
        } else {
            word.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

impl Runner<'_> {
    /// Runs the project commands in order with `sh -c` in the check copy at HEAD, with the
    /// environment of the other runs and under the time limit of the check; prints a line for each
    /// and returns the command with its outcome. After the limit ran out, the running command is
    /// killed with its group and it and the rest are `unverified` (STP-37 AC-2, AC-4).
    fn project(&self, commands: &[String]) -> Vec<(String, &'static str)> {
        let mut done: Vec<(String, &'static str)> = Vec::new();
        let mut stop: Option<String> = None;
        let mut prepared = false;
        let mut files: Option<Result<Vec<String>, String>> = None;
        for command in commands {
            let mut command_run = command.clone();
            let shown = printable(command);
            // The limit comes first: before the checkout and before the `{files}` skip.
            if stop.is_none() && self.left().is_err() {
                stop = Some("time limit".to_string());
            }
            if stop.is_none() && has_files_word(command) {
                let list = files.get_or_insert_with(|| self.changed_files());
                match list {
                    Ok(list) if list.is_empty() => {
                        say!("project: {shown}: skipped: no changed files");
                        done.push((command.clone(), "skipped"));
                        continue;
                    }
                    Ok(list) => command_run = replace_files_word(command, list),
                    Err(e) => stop = Some(e.clone()),
                }
            }
            if stop.is_none() && !prepared {
                let result = self.run.prepare(self);
                match result {
                    Ok(()) => {
                        prepared = true;
                        self.prepared.set(true);
                    }
                    Err(e) => stop = Some(e),
                }
            }
            if stop.is_none() && self.left().is_err() {
                stop = Some("time limit".to_string());
            }
            if let Some(why) = &stop {
                say!("project: {shown}: unverified: {why}");
                done.push((command.clone(), "unverified"));
                continue;
            }
            let left = self.left().unwrap_or_default();
            // Under the cargo runner the command gets the environment of the cargo runs.
            let env_owned = self.run.env(&self.target);
            let env: Vec<(&str, &str)> = env_owned.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let run = run_program(
                Path::new("/bin/sh"),
                &self.wt.path,
                &["-c".to_string(), command_run],
                &env,
                left,
            );
            match run {
                Err(e) => {
                    say!("project: {shown}: unverified: {e}");
                    done.push((command.clone(), "unverified"));
                }
                Ok(run) if run.timed_out => {
                    stop = Some("time limit".to_string());
                    say!("project: {shown}: unverified: time limit");
                    done.push((command.clone(), "unverified"));
                }
                Ok(run) => match run.exit {
                    Some(0) => {
                        say!("project: {shown}: pass");
                        done.push((command.clone(), "pass"));
                    }
                    Some(code) => {
                        say!("project: {shown}: fail (exit {code})");
                        let text = run.output.trim_end();
                        let lines: Vec<&str> = text.lines().collect();
                        for l in &lines[lines.len().saturating_sub(PROJECT_TAIL)..] {
                            say!("{}", printable(l));
                        }
                        done.push((command.clone(), "fail"));
                    }
                    None => {
                        say!("project: {shown}: unverified: ended by a signal");
                        done.push((command.clone(), "unverified"));
                    }
                },
            }
        }
        done
    }

    /// The pyramid guard (STP-57): sets the check copy to HEAD like a guard does, counts its tests and
    /// compares them with the baseline file of HEAD in `dir`; prints its lines and returns whether it
    /// passes and the record field.
    fn pyramid(&self, dir: &str) -> (bool, PyramidRecord) {
        let failed = |why: String| {
            say!("pyramid: fail: {why}");
            (false, PyramidRecord::bare("error"))
        };
        if self.left().is_err() {
            return failed("time limit".to_string());
        }
        let result = if self.prepared.get() {
            self.wt.reset_tracked(self.head)
        } else {
            self.run.prepare(self).and_then(|()| {
                self.prepared.set(true);
                Ok(())
            })
        };
        if let Err(e) = result {
            return failed(e);
        }
        let path = format!("{}/pyramid.toml", dir.strip_suffix('/').unwrap_or(dir));
        // A folder or a symbolic link at the path is a bad baseline; `cat-file blob` refuses a folder.
        let odd = git_text(self.root, &["ls-tree", self.head, "--", &path])
            .ok()
            .and_then(|line| match line.split_whitespace().next() {
                Some("040000") => Some("a folder"),
                Some("120000") => Some("a symbolic link"),
                _ => None,
            });
        let baseline = git_text(self.root, &["cat-file", "blob", &format!("{}:{path}", self.head)]).ok();
        let at_head = git_text(self.root, &["rev-parse", "HEAD"])
            .is_ok_and(|h| h.trim() == self.head);
        let target = self.root.join(&path);
        let in_base = self.bounds.base.and_then(|base| {
            git_text(self.root, &["cat-file", "blob", &format!("{base}:{path}")]).ok()
        });
        crate::pyramid::guard(
            &self.wt.path,
            &path,
            baseline,
            odd,
            in_base,
            at_head.then_some(target.as_path()),
            short(self.head),
        )
    }

    /// Runs the guards in order with `sh -c` in the check copy, each after its tracked files were set
    /// to HEAD (untracked files stay), with the environment of the project commands, under the time
    /// limit; prints a line for each and returns the outcomes (STP-41 AC-3, AC-5).
    fn guards(
        &self,
        dir: &str,
        entries: &[stapel_core::config::GuardEntry],
    ) -> Vec<(&'static str, usize, usize)> {
        let mut done: Vec<(&'static str, usize, usize)> = Vec::new();
        let lines_of = |text: &str| -> std::collections::BTreeSet<String> {
            text.lines()
                .map(|l| l.trim_end().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        };
        let mut stop: Option<String> = None;
        for entry in entries {
            let shown = printable(&entry.name);
            if stop.is_none() && self.left().is_err() {
                stop = Some("time limit".to_string());
            }
            if stop.is_none() {
                let result = if self.prepared.get() {
                    self.wt.reset_tracked(self.head)
                } else {
                    self.run.prepare(self).and_then(|()| {
                        self.prepared.set(true);
                        Ok(())
                    })
                };
                if let Err(e) = result {
                    stop = Some(e);
                }
            }
            if stop.is_none() && self.left().is_err() {
                stop = Some("time limit".to_string());
            }
            if let Some(why) = &stop {
                say!("guard: {shown}: unverified: {why}");
                done.push(("unverified", 0, 0));
                continue;
            }
            // The baseline of a ratchet guard is the file at HEAD, read before the command runs.
            let baseline: Option<Option<String>> = entry.baseline.as_ref().map(|b| {
                let path = format!(
                    "{}:{}/{}",
                    self.head,
                    dir.strip_suffix('/').unwrap_or(dir),
                    b
                );
                // `cat-file blob` refuses a folder, which counts as no baseline.
                git_text(self.root, &["cat-file", "blob", &path]).ok()
            });
            let left = self.left().unwrap_or_default();
            let env_owned = self.run.env(&self.target);
            let env: Vec<(&str, &str)> = env_owned.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let run = run_program(
                Path::new("/bin/sh"),
                &self.wt.path,
                &["-c".to_string(), entry.command.clone()],
                &env,
                left,
            );
            match run {
                Err(e) => {
                    say!("guard: {shown}: unverified: {e}");
                    done.push(("unverified", 0, 0));
                }
                Ok(run) if run.timed_out => {
                    stop = Some("time limit".to_string());
                    say!("guard: {shown}: unverified: time limit");
                    done.push(("unverified", 0, 0));
                }
                Ok(run) if baseline.is_some() && matches!(run.exit, Some(0 | 1)) => {
                    if run.stdout_cut {
                        say!("guard: {shown}: unverified: output cut");
                        done.push(("unverified", 0, 0));
                        continue;
                    }
                    let missing = baseline.as_ref().is_some_and(Option::is_none);
                    let base_text = baseline.flatten().unwrap_or_default();
                    let known = lines_of(&base_text);
                    let mut seen = std::collections::BTreeSet::new();
                    let fresh: Vec<String> = run
                        .stdout
                        .lines()
                        .map(|l| l.trim_end().to_string())
                        .filter(|l| !l.is_empty() && !known.contains(l) && seen.insert(l.clone()))
                        .collect();
                    if fresh.is_empty() && !missing {
                        // Tighten: the baseline's lines that are still violations, in order, once.
                        let live: std::collections::BTreeSet<String> = run
                            .stdout
                            .lines()
                            .map(|l| l.trim_end().to_string())
                            .collect();
                        let mut kept: Vec<String> = Vec::new();
                        for l in base_text.lines() {
                            let l = l.trim_end().to_string();
                            if live.contains(&l) && !l.is_empty() && !kept.contains(&l) {
                                kept.push(l);
                            }
                        }
                        let fixed = known.len() - kept.len();
                        if fixed == 0 {
                            say!("guard: {shown}: pass");
                            done.push(("pass", 0, 0));
                            continue;
                        }
                        if !run.stderr.trim().is_empty() {
                            say!("guard: {shown}: pass; baseline not tightened: standard error");
                            done.push(("pass", 0, 0));
                            continue;
                        }
                        if !run.stdout.lines().any(|l| !l.trim().is_empty()) {
                            say!("guard: {shown}: pass; baseline not tightened: no output");
                            done.push(("pass", 0, 0));
                            continue;
                        }
                        let tree_head = git_text(self.root, &["rev-parse", "HEAD"]).ok();
                        if tree_head.as_deref().map(str::trim) != Some(self.head) {
                            say!(
                                "guard: {shown}: pass; baseline not tightened: checked {} is not HEAD",
                                short(self.head)
                            );
                            done.push(("pass", 0, 0));
                            continue;
                        }
                        let base = entry.baseline.as_deref().unwrap_or_default();
                        let rel = format!("{}/{}", dir.strip_suffix('/').unwrap_or(dir), base);
                        let text: String = kept.iter().map(|l| format!("{l}\n")).collect();
                        let target = self.root.join(&rel);
                        let linked = std::fs::symlink_metadata(&target)
                            .map(|m| m.file_type().is_symlink())
                            .unwrap_or(false);
                        if linked {
                            say!("guard: {shown}: pass; baseline not written: a symlink");
                            done.push(("pass", 0, 0));
                            continue;
                        }
                        match stapel_core::safe_write::write(self.root, &target, text) {
                            Ok(()) => {
                                say!(
                                    "guard: {shown}: pass, {fixed} fixed removed from {}; commit it",
                                    printable(&rel)
                                );
                                done.push(("pass", 0, fixed));
                            }
                            Err(e) => {
                                say!("guard: {shown}: pass; baseline not written: {e}");
                                done.push(("pass", 0, 0));
                            }
                        }
                    } else {
                        if missing {
                            let base = entry.baseline.as_deref().unwrap_or_default();
                            let at = format!("{}/{}", dir.strip_suffix('/').unwrap_or(dir), base);
                            say!("guard: {shown}: fail: no baseline {}", printable(&at));
                        } else {
                            say!("guard: {shown}: fail: {} new", fresh.len());
                        }
                        for l in fresh.iter().take(PROJECT_TAIL) {
                            say!("  {}", printable(l));
                        }
                        done.push(("fail", fresh.len(), 0));
                    }
                }
                Ok(run) => match run.exit {
                    Some(0) => {
                        say!("guard: {shown}: pass");
                        done.push(("pass", 0, 0));
                    }
                    Some(code) => {
                        say!("guard: {shown}: fail (exit {code})");
                        let text = run.output.trim_end();
                        let lines: Vec<&str> = text.lines().collect();
                        for l in &lines[lines.len().saturating_sub(PROJECT_TAIL)..] {
                            say!("{}", printable(l));
                        }
                        done.push(("fail", 0, 0));
                    }
                    None => {
                        say!("guard: {shown}: unverified: ended by a signal");
                        done.push(("unverified", 0, 0));
                    }
                },
            }
        }
        done
    }

    /// The changed files of the ticket: the paths of each non-merge commit of the first-parent
    /// range that exist at the checked commit and do not lie under `.stapel/`; sorted, unique, each
    /// one shell-quoted word (STP-37 AC-3).
    fn changed_files(&self) -> Result<Vec<String>, String> {
        let commits = build_inputs::range(self.root, self.key, self.head, self.bounds)?;
        let mut kept = Vec::new();
        for sha in commits {
            let parents = git_text(self.root, &["rev-list", "--parents", "-n", "1", &sha])?;
            if parents.split_whitespace().count() <= 2 {
                kept.push(sha);
            }
        }
        let commits = kept.join("\n");
        let existing = git_text(
            self.root,
            &["ls-tree", "-r", "-z", "--name-only", self.head],
        )?;
        let existing: std::collections::BTreeSet<&str> =
            existing.split('\0').filter(|p| !p.is_empty()).collect();
        let mut files: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for sha in commits.lines() {
            let out = git_text(
                self.root,
                &[
                    "diff-tree",
                    "-z",
                    "--no-renames",
                    "--name-only",
                    "-r",
                    "--root",
                    sha,
                ],
            )?;
            // With a commit argument, the first item is the commit id.
            for path in out.split('\0').filter(|p| !p.is_empty() && *p != sha) {
                if existing.contains(path) && !path.starts_with(".stapel/") {
                    files.insert(path.to_string());
                }
            }
        }
        Ok(files.iter().map(|p| shell_word(p)).collect())
    }
}
