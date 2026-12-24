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
    /// A program that removes or moves it (`rm`, `rmdir`, `mv`): a folder is judged by what it holds.
    pub folder: bool,
    /// The names of the files that go into `path` when it is a folder (`cp a b dir`).
    pub into: Vec<String>,
    /// `path` is a folder whatever the file system says (`cp -t dir`, several sources).
    pub is_folder: bool,
    /// A recursive `cp`, or a `cp` with `--parents`: the sources that it copies into `path`.
    pub tree: Option<Tree>,
}

/// The sources of a recursive `cp`, or of a `cp` with `--parents`: the guard reads each source
/// folder (of a recursive copy) and judges each file at the place where it lands; with `--parents`
/// a source is judged at its whole path below the destination, also when it is not there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    /// `-r`, `-R` or `-a`: a source folder is copied. Without it only `--parents` is a reason for
    /// a `Tree`, and a plain file lands at its whole source path.
    pub recursive: bool,
    pub sources: Vec<String>,
    /// `-T`: the target is the copy itself, never a folder that receives it.
    pub no_target_folder: bool,
    /// `-L`, `-H` or `--dereference`: links in the source are followed, so the files of a source
    /// folder are not known.
    pub follow_links: bool,
    /// `--parents`: the whole source path lands below the destination.
    pub parents: bool,
}

impl ShellWrite {
    fn plain(path: String, dir: Dir) -> ShellWrite {
        ShellWrite {
            path,
            dir,
            folder: false,
            into: Vec::new(),
            is_folder: false,
            tree: None,
        }
    }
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
        found.push(ShellWrite::plain(path.clone(), base.then(dir)));
    }
    for (words, dir) in lexed.commands.iter().zip(&lexed.command_dirs) {
        let dir = base.then(dir);
        for mut write in program_writes(words) {
            write.dir = dir.clone();
            found.push(write);
        }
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

/// Programs whose file arguments are Shell writes.
const WRITERS: [&str; 13] = [
    "tee", "cp", "mv", "ln", "install", "rm", "unlink", "rmdir", "truncate", "touch", "dd", "sed",
    "perl",
];

/// Wrappers that run the program given after their own options, here and now.
const RUNNERS: [&str; 14] = [
    "env", "command", "builtin", "exec", "nohup", "time", "sudo", "doas", "nice", "ionice",
    "timeout", "stdbuf", "setsid", "chronic",
];

/// The options and operands of a command line, as `getopt` splits them.
#[derive(Default)]
struct Opts {
    seen: Vec<String>,
    values: Vec<(String, String)>,
    operands: Vec<String>,
}

impl Opts {
    fn value(&self, names: &[&str]) -> Option<&str> {
        self.values
            .iter()
            .find(|(name, _)| names.contains(&name.as_str()))
            .map(|(_, v)| v.as_str())
    }

    fn has(&self, names: &[&str]) -> bool {
        self.seen.iter().any(|s| names.contains(&s.as_str()))
    }
}

/// Splits `args`: `short_values` are the short options that take a value, `long_values` the long
/// ones that take it as the next word (`--name=value` always carries it).
fn split_args(args: &[String], short_values: &str, long_values: &[&str]) -> Opts {
    let mut opts = Opts::default();
    let mut i = 0;
    let mut ended = false;
    while i < args.len() {
        let arg = &args[i];
        i += 1;
        if ended || arg == "-" || !arg.starts_with('-') {
            opts.operands.push(arg.clone());
            continue;
        }
        if arg == "--" {
            ended = true;
            continue;
        }
        if let Some(long) = arg.strip_prefix("--") {
            let (name, value) = match long.split_once('=') {
                Some((name, value)) => (format!("--{name}"), Some(value.to_string())),
                None => (format!("--{long}"), None),
            };
            let value = match value {
                None if long_values.contains(&name.as_str()) => {
                    i += 1;
                    args.get(i - 1).cloned()
                }
                other => other,
            };
            opts.seen.push(name.clone());
            if let Some(value) = value {
                opts.values.push((name, value));
            }
            continue;
        }
        let cluster: Vec<char> = arg[1..].chars().collect();
        let mut k = 0;
        while k < cluster.len() {
            let c = cluster[k];
            k += 1;
            opts.seen.push(format!("-{c}"));
            if short_values.contains(c) {
                let rest: String = cluster[k..].iter().collect();
                let value = if rest.is_empty() {
                    i += 1;
                    args.get(i - 1).cloned()
                } else {
                    Some(rest)
                };
                if let Some(value) = value {
                    opts.values.push((format!("-{c}"), value));
                }
                break;
            }
        }
    }
    opts
}

/// The last part of a path, as the file name that `cp` gives a copy inside a folder.
fn file_name(path: &str) -> Option<String> {
    let name = path.trim_end_matches('/').rsplit('/').next()?;
    (!name.is_empty() && name != "." && name != "..").then(|| name.to_string())
}

/// The Shell writes of one simple command, apart from its folder (the caller sets it).
fn program_writes(words: &[String]) -> Vec<ShellWrite> {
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
    let Some((program, args)) = words.get(start..).and_then(|w| w.split_first()) else {
        return Vec::new();
    };
    if RUNNERS.contains(&base_name(program)) {
        // The program that the runner starts: after its options and their values, assignments,
        // numbers and durations, and further runners. A word after an option may be its value.
        let mut after_option = false;
        for (at, arg) in args.iter().enumerate() {
            let name = base_name(arg);
            if WRITERS.contains(&name) {
                return writes_of(name, &args[at + 1..]);
            }
            let skipped = RUNNERS.contains(&name)
                || is_assignment(arg)
                || arg.starts_with(|c: char| c.is_ascii_digit());
            if arg.starts_with('-') {
                after_option = true;
            } else if skipped {
                after_option = false;
            } else if after_option {
                after_option = false;
            } else {
                break;
            }
        }
        return Vec::new();
    }
    writes_of(base_name(program), args)
}

fn writes_of(name: &str, args: &[String]) -> Vec<ShellWrite> {
    let plain = |paths: &[String], folder: bool| -> Vec<ShellWrite> {
        paths
            .iter()
            .map(|p| ShellWrite {
                folder,
                ..ShellWrite::plain(p.clone(), Dir::Here)
            })
            .collect()
    };
    match name {
        "tee" => plain(&split_args(args, "", &[]).operands, false),
        "rm" | "rmdir" => plain(&split_args(args, "", &[]).operands, true),
        "unlink" => {
            let opts = split_args(args, "", &[]);
            plain(&opts.operands[..opts.operands.len().min(1)], false)
        }
        "truncate" => plain(
            &split_args(args, "sr", &["--size", "--reference"]).operands,
            false,
        ),
        "touch" => plain(
            &split_args(args, "dtr", &["--date", "--reference", "--time"]).operands,
            false,
        ),
        "dd" => args
            .iter()
            .filter_map(|a| a.strip_prefix("of="))
            .map(|p| ShellWrite::plain(p.to_string(), Dir::Here))
            .collect(),
        "cp" | "mv" | "ln" | "install" => copy_writes(name, args),
        "sed" => plain(&sed_files(args), false),
        "perl" => plain(&perl_files(args), false),
        _ => Vec::new(),
    }
}

/// `cp`, `mv`, `ln` and `install`: the target is written, and for `mv` the sources are removed.
fn copy_writes(name: &str, args: &[String]) -> Vec<ShellWrite> {
    let (short, long): (&str, &[&str]) = if name == "install" {
        (
            "tmogS",
            &["--target-directory", "--mode", "--owner", "--group", "--suffix"],
        )
    } else {
        ("tS", &["--target-directory", "--suffix"])
    };
    let opts = split_args(args, short, long);
    let moves = name == "mv";
    if name == "install" && opts.has(&["-d", "--directory"]) {
        return opts
            .operands
            .iter()
            .map(|p| ShellWrite::plain(p.clone(), Dir::Here))
            .collect();
    }
    let recursive = opts.has(&["-r", "-R", "-a", "--recursive", "--archive"]);
    let mut out = Vec::new();
    let (target, sources): (Option<String>, &[String]) =
        match opts.value(&["-t", "--target-directory"]) {
            Some(dir) => (Some(dir.to_string()), &opts.operands[..]),
            None => match opts.operands.split_last() {
                Some((last, rest)) if !rest.is_empty() => (Some(last.clone()), rest),
                _ => (None, &[]),
            },
        };
    if moves {
        for source in sources {
            out.push(ShellWrite {
                folder: true,
                ..ShellWrite::plain(source.clone(), Dir::Here)
            });
        }
    }
    if let Some(target) = target {
        out.push(ShellWrite {
            // Only what `mv` takes away is a removed folder; the target is judged by the names
            // that land in it, as the one of `cp`.
            folder: false,
            into: sources.iter().filter_map(|s| file_name(s)).collect(),
            is_folder: opts.value(&["-t", "--target-directory"]).is_some() || sources.len() > 1,
            tree: (name == "cp"
                && (recursive || opts.has(&["--parents"])))
            .then(|| Tree {
                recursive,
                sources: sources.to_vec(),
                no_target_folder: opts.has(&["-T", "--no-target-directory"]),
                follow_links: opts.has(&["-L", "-H", "--dereference"]),
                parents: opts.has(&["--parents"]),
            }),
            ..ShellWrite::plain(target, Dir::Here)
        });
    }
    out
}

/// The files that `sed -i` edits; none when it is not an in-place edit.
fn sed_files(args: &[String]) -> Vec<String> {
    let mut in_place = false;
    let mut has_script = false;
    let mut operands = Vec::new();
    let mut ended = false;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        i += 1;
        if ended || arg == "-" || !arg.starts_with('-') {
            operands.push(arg.clone());
        } else if arg == "--" {
            ended = true;
        } else if let Some(long) = arg.strip_prefix("--") {
            let (name, attached) = match long.split_once('=') {
                Some((name, _)) => (name, true),
                None => (long, false),
            };
            match name {
                "in-place" => in_place = true,
                "expression" | "file" => {
                    has_script = true;
                    i += usize::from(!attached);
                }
                "line-length" => i += usize::from(!attached),
                _ => {}
            }
        } else {
            let cluster: Vec<char> = arg[1..].chars().collect();
            for (k, c) in cluster.iter().enumerate() {
                let bare = k + 1 == cluster.len();
                match c {
                    'i' => {
                        in_place = true;
                        // The empty word after a bare `-i` is the suffix of BSD `sed`.
                        if bare && args.get(i).is_some_and(String::is_empty) {
                            i += 1;
                        }
                        break;
                    }
                    'e' | 'f' | 'l' => {
                        has_script |= *c != 'l';
                        i += usize::from(bare);
                        break;
                    }
                    _ => {}
                }
            }
        }
    }
    if !in_place {
        return Vec::new();
    }
    if has_script {
        operands
    } else {
        operands.into_iter().skip(1).collect()
    }
}

/// The files that `perl -i` edits; none when it is not an in-place edit.
fn perl_files(args: &[String]) -> Vec<String> {
    let mut in_place = false;
    let mut has_script = false;
    let mut operands = Vec::new();
    let mut ended = false;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        i += 1;
        if ended || arg == "-" || !arg.starts_with('-') {
            operands.push(arg.clone());
            // After the script file, every word is an argument of the script.
            if !has_script && operands.len() == 1 {
                ended = true;
            }
        } else if arg == "--" {
            ended = true;
        } else if arg.starts_with("--") {
            // Perl has no long options.
        } else {
            let cluster: Vec<char> = arg[1..].chars().collect();
            let mut k = 0;
            while k < cluster.len() {
                let c = cluster[k];
                k += 1;
                match c {
                    '0' => {
                        let hex = k < cluster.len() && matches!(cluster[k], 'x' | 'X');
                        k += usize::from(hex);
                        while k < cluster.len()
                            && (cluster[k].is_ascii_digit() || (hex && cluster[k].is_ascii_hexdigit()))
                        {
                            k += 1;
                        }
                    }
                    'l' => {
                        while k < cluster.len() && cluster[k].is_ascii_digit() {
                            k += 1;
                        }
                    }
                    'i' => {
                        in_place = true;
                        break;
                    }
                    'e' | 'E' => {
                        has_script = true;
                        i += usize::from(k == cluster.len());
                        break;
                    }
                    'I' => {
                        i += usize::from(k == cluster.len());
                        break;
                    }
                    'M' | 'm' | 'F' | 'C' | 'x' | 'd' | 'D' | 'V' => break,
                    _ => {}
                }
            }
        }
    }
    if !in_place {
        return Vec::new();
    }
    if has_script {
        operands
    } else {
        operands.into_iter().skip(1).collect()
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
