//! The Shell writes of a command (STP-80): the paths that a shell command writes through a
//! redirection, with the folder where the command runs, as `cd` left it.
//!
//! The guard reads the words of the command (`guard::lex`), asks the function behind the Write tool
//! for each path once and gives the Write tool's answer for the path.

use crate::guard::{
    MAX_DEPTH, RESERVED, SHELLS, WORK_BUDGET, WRAPPERS, base_name, is_assignment, lex,
    shell_script,
};
use std::path::PathBuf;

/// The folder where a command runs: where the agent runs, a folder that `cd` named (relative to
/// that place, or absolute), or one that is not known.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Dir {
    #[default]
    Here,
    Moved(PathBuf),
    Open,
}

impl Dir {
    /// The folder of a command inside a script that runs in `self` and has its own folder `inner`.
    pub fn then(&self, inner: &Dir) -> Dir {
        match (self, inner) {
            (_, Dir::Here) => self.clone(),
            (_, Dir::Open) => Dir::Open,
            (Dir::Here, Dir::Moved(p)) => Dir::Moved(p.clone()),
            (Dir::Moved(base), Dir::Moved(p)) => Dir::Moved(base.join(p)),
            (Dir::Open, Dir::Moved(p)) if p.is_absolute() => Dir::Moved(p.clone()),
            (Dir::Open, Dir::Moved(_)) => Dir::Open,
        }
    }

    /// The folder after `cd <target>`; `None` is a `cd` with no folder, which goes home.
    pub fn after_cd(&self, target: Option<&str>) -> Dir {
        match target {
            None => Dir::Open,
            Some(t) if t == "-" || is_open_path(t) => Dir::Open,
            Some(t) => self.then(&Dir::Moved(PathBuf::from(t))),
        }
    }
}

/// What a script that `lex` found inside a command is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NestedKind {
    /// Text that the shell runs: `$( )`, backticks, `<( )`.
    Script,
    /// The text of `$(( ... ))`: arithmetic, which writes nothing.
    Arithmetic,
    /// The whole body of a heredoc; `true` when a program of its pipeline is a shell.
    Body(bool),
    /// A line of a body, read apart so that a quote in one line hides no later line; `true` when
    /// the body is read by a shell.
    BodyLine(bool),
}

/// A script that `lex` found inside a command, and the folder it starts in.
#[derive(Debug, Clone)]
pub struct Nested {
    pub dir: Dir,
    pub kind: NestedKind,
}

/// A path with `$`, `*`, `?`, `[`, `{` or a first `~`: a word that the shell fills in at run time.
pub fn is_open_path(path: &str) -> bool {
    path.contains(['$', '*', '?', '[', '{']) || path.starts_with('~')
}

/// A path that a command writes, and the folder it is relative to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellWrite {
    pub path: String,
    pub dir: Dir,
}

/// The Shell writes of `command`, in the order of the text; the scripts of `sh -c`, `eval`, `$( )`
/// and the bodies of heredocs that a shell reads come after the ones of the text they stand in.
pub fn shell_writes(command: &str) -> Vec<ShellWrite> {
    let mut found = Vec::new();
    let mut budget = WORK_BUDGET;
    collect(command, &Dir::Here, 0, &mut budget, &mut found);
    found
}

fn collect(text: &str, base: &Dir, depth: usize, budget: &mut usize, found: &mut Vec<ShellWrite>) {
    if depth > MAX_DEPTH || *budget < text.len() + 1 {
        return;
    }
    *budget -= text.len() + 1;
    let lexed = lex(text);
    for (path, dir) in &lexed.writes {
        found.push(ShellWrite {
            path: path.clone(),
            dir: base.then(dir),
        });
    }
    for (words, dir) in lexed.commands.iter().zip(&lexed.command_dirs) {
        let dir = base.then(dir);
        for script in scripts_of(words) {
            collect(&script, &dir, depth + 1, budget, found);
        }
    }
    for (script, info) in lexed.nested.iter().zip(&lexed.nested_info) {
        let runs = match info.kind {
            NestedKind::Script => true,
            NestedKind::Arithmetic => false,
            NestedKind::Body(shell) | NestedKind::BodyLine(shell) => shell,
        };
        if runs {
            collect(script, &base.then(&info.dir), depth + 1, budget, found);
        }
    }
}

/// The texts that a simple command runs as shell scripts: the words after `-c` of a shell, the
/// words of `eval`, also behind a wrapper such as `env` or `timeout`.
fn scripts_of(words: &[String]) -> Vec<String> {
    let mut start = 0;
    while let Some(w) = words.get(start) {
        if w == "function" {
            start += 2;
        } else if RESERVED.contains(&w.as_str()) || is_assignment(w) {
            start += 1;
        } else {
            break;
        }
    }
    let mut out = Vec::new();
    let Some((program, args)) = words.get(start..).and_then(|w| w.split_first()) else {
        return out;
    };
    if WRAPPERS.contains(&base_name(program)) {
        for i in 0..args.len() {
            if !WRAPPERS.contains(&base_name(&args[i])) {
                leaf_scripts(&args[i..], &mut out);
            }
        }
    } else {
        leaf_scripts(&words[start..], &mut out);
    }
    out
}

fn leaf_scripts(words: &[String], out: &mut Vec<String>) {
    let Some((program, args)) = words.split_first() else {
        return;
    };
    let name = base_name(program);
    if name == "eval" {
        out.push(args.join(" "));
    } else if SHELLS.contains(&name)
        && let Some(script) = shell_script(args)
    {
        out.push(script.to_string());
    }
}

/// True when a command of a line runs a shell that reads a heredoc body: a shell, also behind a
/// wrapper such as `env` or `sudo`.
pub fn runs_shell(words: &[String]) -> bool {
    let mut start = 0;
    while let Some(w) = words.get(start) {
        if RESERVED.contains(&w.as_str()) || is_assignment(w) {
            start += 1;
        } else {
            break;
        }
    }
    let Some((program, args)) = words.get(start..).and_then(|w| w.split_first()) else {
        return false;
    };
    let name = base_name(program);
    SHELLS.contains(&name)
        || (WRAPPERS.contains(&name) && args.iter().any(|a| SHELLS.contains(&base_name(a))))
}

/// The folder that the simple command `words` moves to, when it is a `cd`: `Some(None)` for a bare
/// `cd`, `Some(Some(folder))` for `cd folder`.
pub fn cd_target(words: &[String]) -> Option<Option<&str>> {
    let mut start = 0;
    while let Some(w) = words.get(start) {
        if RESERVED.contains(&w.as_str()) || is_assignment(w) {
            start += 1;
        } else {
            break;
        }
    }
    let rest = words.get(start..)?;
    if rest.first().map(String::as_str) != Some("cd") {
        return None;
    }
    let mut args = rest[1..].iter();
    let mut folder = None;
    while let Some(arg) = args.next() {
        if arg == "--" {
            folder = args.next();
            break;
        }
        if arg.starts_with('-') && arg != "-" {
            continue;
        }
        folder = Some(arg);
        break;
    }
    Some(folder.map(String::as_str))
}
