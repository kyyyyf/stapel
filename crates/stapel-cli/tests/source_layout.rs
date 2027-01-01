//! STP-86 AC-10: the shared files stay small, and the name of the check record file stands in one place.
//!
//! The rules read the code of a line, that is, the line without its line comment (`//` inside a string
//! starts none). The test is a pure function from files to problems, tried on made-up files first and
//! then on this repository. Each problem names the file, the line and the rule.

mod common;

use common::root;
use std::path::Path;

const MAIN: &str = "crates/stapel-cli/src/main.rs";
const CONFIG: &str = "crates/stapel-core/src/config.rs";
const CHECK: &str = "crates/stapel-cli/src/check.rs";
const CHECK_RECORD: &str = "crates/stapel-core/src/check_record.rs";

/// The most lines of `check.rs`.
const CHECK_LINES: usize = 600;
/// The `struct` and `enum` names that `main.rs` may hold.
const MAIN_TYPES: &[&str] = &["Cli", "Command"];
/// The `struct` and `enum` names that `config.rs` may hold.
const CONFIG_TYPES: &[&str] = &["Config"];
/// The `const` names of `config.rs`: the two of the starter file.
const CONFIG_CONSTS: &[&str] = &["TEMPLATE", "PREFIX_PLACEHOLDER"];
/// The `fn` names of `config.rs`.
const CONFIG_FNS: &[&str] = &[
    "parse",
    "parse_at",
    "validate",
    "section",
    "to_toml",
    "default_toml",
    "starter_toml",
];
/// The text that only the file of the check record names.
const RECORD_FILE: &str = "runs.jsonl";

/// An allowed line: the file, a text that the line holds, and the reason. Each entry allows exactly one
/// line; a second line with the same text in the same file is not allowed, and an entry that matches no
/// line fails the test.
struct Allowed {
    file: &'static str,
    text: &'static str,
    reason: &'static str,
}

const ALLOWED: &[Allowed] = &[
    Allowed {
        file: "crates/stapel-core/src/machine_files.rs",
        text: "\"runs.jsonl\",",
        reason: "the one list of machine files, read by the guard, the dirty tree and the import",
    },
    Allowed {
        file: "crates/stapel-core/src/next.rs",
        text: "\".stapel/tickets/{}/runs.jsonl\",",
        reason: "the advice of `stapel next` that names the file",
    },
];

/// The text of the line outside a line comment: `//` inside a string does not start a comment. With
/// `keep_strings` false the text inside a string and inside a character literal is left out.
fn code_of(line: &str, keep_strings: bool) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut in_string = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if in_string {
            if c == '\\' && i + 1 < chars.len() {
                if keep_strings {
                    out.push(c);
                    out.push(chars[i + 1]);
                }
                i += 1;
            } else if c == '"' {
                in_string = false;
                out.push(c);
            } else if keep_strings {
                out.push(c);
            }
        } else if c == '"' {
            in_string = true;
            out.push(c);
        } else if c == '\'' && chars.get(i + 2) == Some(&'\'') {
            // A character literal such as '"' or '{'.
            if keep_strings {
                out.extend(&chars[i..i + 3]);
            } else {
                out.push_str("' '");
            }
            i += 2;
        } else if c == '\'' && chars.get(i + 1) == Some(&'\\') && chars.get(i + 3) == Some(&'\'') {
            // An escaped character literal such as '\n' or '\"'.
            if keep_strings {
                out.extend(&chars[i..i + 4]);
            } else {
                out.push_str("' '");
            }
            i += 3;
        } else if c == '/' && chars.get(i + 1) == Some(&'/') {
            break;
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

/// The words of a code line, each with the last character before it that is no space.
fn words(code: &str) -> Vec<(String, char)> {
    let mut out = Vec::new();
    let mut word = String::new();
    let mut before = ' ';
    let mut last = ' ';
    for c in code.chars().chain(std::iter::once(' ')) {
        if c.is_alphanumeric() || c == '_' {
            if word.is_empty() {
                before = last;
            }
            word.push(c);
        } else {
            if !word.is_empty() {
                out.push((std::mem::take(&mut word), before));
            }
            if !c.is_whitespace() {
                last = c;
            }
        }
    }
    out
}

/// The kind (`struct`, `enum`, `const` or `fn`) and the name of each item that a code line declares, with
/// any `pub`, `pub(crate)`, `async`, `unsafe` or indent in front. A `const fn` is a `fn`.
fn items(code: &str) -> Vec<(&'static str, String)> {
    let w = words(code);
    let mut out = Vec::new();
    for (i, (word, before)) in w.iter().enumerate() {
        let Some((name, _)) = w.get(i + 1) else { continue };
        let kind = match word.as_str() {
            "struct" => "struct",
            "enum" => "enum",
            "fn" => "fn",
            "const" => "const",
            _ => continue,
        };
        if kind == "const" && (*before == '*' || ["fn", "unsafe", "async", "extern"].contains(&name.as_str())) {
            continue;
        }
        out.push((kind, name.clone()));
    }
    out
}

/// The brackets of a code line open and close each other on the line.
fn balanced(code: &str) -> bool {
    let mut depth = 0i32;
    for c in code.chars() {
        match c {
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            return false;
        }
    }
    depth == 0
}

/// The indexes of the lines inside the first block whose opening line `start` accepts, the lines of its
/// braces left out.
fn block(lines: &[String], start: impl Fn(&str) -> bool) -> Vec<usize> {
    let Some(open) = lines.iter().position(|l| start(l.trim()) && l.trim_end().ends_with('{')) else {
        return Vec::new();
    };
    let mut depth = 1i32;
    let mut out = Vec::new();
    for (j, line) in lines.iter().enumerate().skip(open + 1) {
        depth += line.matches('{').count() as i32 - line.matches('}').count() as i32;
        if depth <= 0 {
            break;
        }
        out.push(j);
    }
    out
}

/// The problems of one file by its path: the rules of the table Layout for `main.rs`, `config.rs` and
/// `check.rs`. `lines` hold the code of each line with the strings left out.
fn shared_file_problems(file: &str, text: &str, lines: &[String], out: &mut Vec<String>) {
    let mut report = |n: usize, rule: &str| {
        out.push(format!("{file}:{}: {rule}: {}", n + 1, text.lines().nth(n).unwrap_or("").trim()));
    };
    if file == CHECK && text.lines().count() > CHECK_LINES {
        report(CHECK_LINES, &format!("check.rs has more than {CHECK_LINES} lines"));
    }
    if file != MAIN && file != CONFIG {
        return;
    }
    for (n, code) in lines.iter().enumerate() {
        for (kind, name) in items(code) {
            let (types, consts, fns): (&[&str], &[&str], &[&str]) = if file == MAIN {
                (MAIN_TYPES, &[], &["main"])
            } else {
                (CONFIG_TYPES, CONFIG_CONSTS, CONFIG_FNS)
            };
            let allowed = match kind {
                "struct" | "enum" => types,
                "const" => consts,
                _ => fns,
            };
            if !allowed.contains(&name.as_str()) {
                report(n, &format!("no `{kind}` `{name}` in {}", file.rsplit('/').next().unwrap_or(file)));
            }
        }
        if file == MAIN && code.contains("#[arg") {
            report(n, "no `#[arg` in main.rs");
        }
    }
    if file == MAIN {
        let command = block(lines, |l| items(l).iter().any(|(k, n)| *k == "enum" && n == "Command"));
        for n in command {
            let code = lines[n].trim();
            if !code.is_empty() && !(balanced(code) && code.ends_with(',')) {
                report(n, "each command is one line in `Command`");
            }
        }
        let dispatch = block(lines, |l| l.contains("match ") && l.ends_with(".command {"));
        for n in dispatch {
            let code = lines[n].trim();
            if !code.is_empty() && !(code.starts_with("Command::") && balanced(code) && code.ends_with(',')) {
                report(n, "each command is one line in the dispatch");
            }
        }
    }
}

/// The files and lines that break a rule of the table Layout, and the allowed lines the files lack.
fn problems(files: &[(String, String)], allowed: &[Allowed]) -> Vec<String> {
    let mut used = vec![false; allowed.len()];
    let mut out = Vec::new();
    for (file, text) in files {
        let lines: Vec<String> = text.lines().map(|l| code_of(l, false)).collect();
        shared_file_problems(file, text, &lines, &mut out);
        if file == CHECK_RECORD {
            continue;
        }
        for (n, line) in text.lines().enumerate() {
            let code = code_of(line, true);
            if !code.contains(RECORD_FILE) {
                continue;
            }
            let hit = allowed
                .iter()
                .enumerate()
                .find(|(i, a)| !used[*i] && a.file == file && code.contains(a.text));
            match hit {
                Some((i, _)) => used[i] = true,
                None => out.push(format!(
                    "{file}:{}: the text `{RECORD_FILE}` stands only in check_record.rs: {}",
                    n + 1,
                    line.trim()
                )),
            }
        }
    }
    for (i, a) in allowed.iter().enumerate() {
        if !used[i] {
            out.push(format!("{}: the allowed line `{}` ({}) is gone", a.file, a.text, a.reason));
        }
    }
    out
}

/// The files of `crates/*/src`, by path from the top. A file that is not UTF-8 text fails the test.
fn source(top: &Path) -> Vec<(String, String)> {
    fn walk(dir: &Path, top: &Path, out: &mut Vec<(String, String)>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().collect();
        entries.sort_by_key(|e| e.path());
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, top, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let rel = path
                    .strip_prefix(top)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                let text = std::fs::read_to_string(&path)
                    .unwrap_or_else(|e| panic!("{rel}: the file is not UTF-8 text: {e}"));
                out.push((rel, text));
            }
        }
    }
    let mut out = Vec::new();
    let mut crates: Vec<_> = std::fs::read_dir(top.join("crates")).unwrap().flatten().collect();
    crates.sort_by_key(|e| e.path());
    for krate in crates {
        let src = krate.path().join("src");
        if src.is_dir() {
            walk(&src, top, &mut out);
        }
    }
    out
}

#[test]
fn shared_files_stay_small() {
    let one = |file: &str, text: &str| vec![(file.to_string(), text.to_string())];
    let main = |text: &str| one(MAIN, text);
    let config = |text: &str| one(CONFIG, text);
    let none: &[Allowed] = &[];

    // main.rs: a clean file, with one line for each command in both lists.
    let clean_main = "mod init;\n\
        #[derive(Parser)]\n\
        struct Cli {\n    #[command(subcommand)]\n    command: Command,\n}\n\
        #[derive(Subcommand)]\n\
        enum Command {\n    Init(init::Args),\n    New(new::Args),\n    Suite(suites::Args),\n}\n\
        fn main() -> ExitCode {\n    let cli = Cli::parse();\n    match cli.command {\n\
        \x20       Command::Init(args) => init::command(args),\n\
        \x20       Command::New(args) => new::command(args),\n\
        \x20       Command::Suite(args) => suites::command(args),\n    }\n}\n";
    assert!(problems(&main(clean_main), none).is_empty(), "{:?}", problems(&main(clean_main), none));
    assert!(problems(&main(""), none).is_empty());

    // main.rs: each rule broken once.
    for text in [
        "#[arg(long)]\n",
        "    #[arg(long)]\n",
        "struct Other {}\n",
        "pub struct Other;\n",
        "pub(crate) enum Other {}\n",
        "    enum Other {}\n",
        "fn helper() {}\n",
        "pub fn helper() {}\n",
        "pub(crate) fn helper() {}\n",
        "pub(super) fn helper() {}\n",
        "const fn helper() {}\n",
        "async fn helper() {}\n",
        "unsafe fn helper() {}\n",
        "    fn helper() {}\n",
    ] {
        assert_eq!(problems(&main(text), none).len(), 1, "{text}");
    }
    // main.rs: `fn main`, the two types and text in a string or a line comment are fine.
    for text in [
        "fn main() {}\n",
        "pub fn main() {}\n",
        "struct Cli {}\nenum Command {}\n",
        "// #[arg(long)] struct Other; fn helper() {}\n",
        "/// fn helper() {}\nlet a = 1; // enum Other\n",
        "let a = \"#[arg struct Other fn helper\";\n",
        "let a = \"//\"; // fn helper\n",
    ] {
        assert!(problems(&main(text), none).is_empty(), "{text}");
    }
    // A command that takes two lines in `Command`, and one that takes several lines in the dispatch.
    let two = clean_main.replace("Init(init::Args),", "Init(\n        init::Args,\n    ),");
    let found = problems(&main(&two), none);
    assert!(!found.is_empty());
    assert!(found.iter().all(|f| f.contains("one line in `Command`")), "{found:?}");
    let several = clean_main.replace(
        "Command::New(args) => new::command(args),",
        "Command::New(args) => {\n            new::command(args)\n        }",
    );
    let found = problems(&main(&several), none);
    assert!(!found.is_empty());
    assert!(found.iter().all(|f| f.contains("one line in the dispatch")), "{found:?}");
    // The message names the file, the line and the rule.
    let named = problems(&main("fn main() {}\nfn helper() {}\n"), none);
    assert_eq!(
        named,
        vec![format!("{MAIN}:2: no `fn` `helper` in main.rs: fn helper() {{}}")]
    );

    // config.rs: a clean file, then each rule broken once.
    let clean_config = "const TEMPLATE: &str = \"\";\nconst PREFIX_PLACEHOLDER: &str = \"@\";\n\
        pub struct Config {}\nimpl Config {\n    pub fn parse() {}\n    pub fn parse_at() {}\n    fn validate() {}\n\
        \x20   pub fn section() {}\n    pub fn to_toml() {}\n}\npub fn default_toml() {}\npub fn starter_toml() {}\n";
    assert!(problems(&config(clean_config), none).is_empty());
    for text in [
        "struct Other;\n",
        "pub enum Other {}\n",
        "const OTHER: u8 = 1;\n",
        "pub const OTHER: u8 = 1;\n",
        "    const OTHER: u8 = 1;\n",
        "fn other() {}\n",
        "    pub(crate) fn other() {}\n",
        "const fn other() {}\n",
        "pub async fn other() {}\n",
        "unsafe fn other() {}\n",
    ] {
        assert_eq!(problems(&config(text), none).len(), 1, "{text}");
    }
    assert!(problems(&config("// const OTHER: u8 = 1; fn other() {}\n"), none).is_empty());
    // The same text in another file is not a rule of `config.rs`.
    assert!(problems(&one("crates/x/src/a.rs", "struct Other;\nfn other() {}\nconst A: u8 = 1;\n"), none).is_empty());

    // check.rs: 600 lines pass, 601 do not.
    let lines = |n: usize| "let a = 1;\n".repeat(n);
    assert!(problems(&one(CHECK, &lines(600)), none).is_empty());
    assert!(problems(&one(CHECK, ""), none).is_empty());
    let long = problems(&one(CHECK, &lines(601)), none);
    assert_eq!(long.len(), 1, "{long:?}");
    assert!(long[0].starts_with(&format!("{CHECK}:601: ")), "{long:?}");
    assert!(problems(&one("crates/x/src/check.rs", &lines(601)), none).is_empty());

    // The text `runs.jsonl`: in code it is a problem, in a line comment it is not, in check_record.rs it is not.
    let file = |text: &str| one("crates/x/src/a.rs", text);
    assert!(problems(&file("fn a() {}\nlet s = \"x\";\n"), none).is_empty());
    assert_eq!(problems(&file("let a = \"runs.jsonl\";\n"), none).len(), 1);
    assert!(problems(&file("// runs.jsonl\n/// runs.jsonl\nlet a = 1; // runs.jsonl\n"), none).is_empty());
    assert!(problems(&one(CHECK_RECORD, "pub const FILE: &str = \"runs.jsonl\";\n"), none).is_empty());
    let named = problems(&file("fn a() {}\nlet a = \"runs.jsonl\";\n"), none);
    assert_eq!(named.len(), 1);
    assert!(named[0].starts_with("crates/x/src/a.rs:2: "), "{named:?}");
    // An allowed line passes; a second line of the same file does not; a gone line fails.
    let allowed = [Allowed { file: "crates/x/src/a.rs", text: "\"runs.jsonl\",", reason: "a list" }];
    assert!(problems(&file("    \"runs.jsonl\",\n"), &allowed).is_empty());
    assert_eq!(problems(&file("    \"runs.jsonl\",\n    \"runs.jsonl\",\n"), &allowed).len(), 1);
    assert_eq!(problems(&file("let a = 1;\n"), &allowed).len(), 1);
    let other = one("crates/x/src/b.rs", "    \"runs.jsonl\",\n");
    assert_eq!(problems(&other, &allowed).len(), 2);

    // The source of this repository.
    let found = problems(&source(&root()), ALLOWED);
    assert!(
        found.is_empty(),
        "{} lines break a rule of the layout:\n{}",
        found.len(),
        found.join("\n")
    );
}

// STP-86 AC-10 (X1-1): a line of `Command` has the form `Name(module::Type),` and a line of the dispatch
// the form `Command::Name(args) => module::function(args),`. The rule is tried on made-up texts first
// and then on `main.rs` of this repository.
#[test]
fn commands_have_one_form() {
    fn is_ident(s: &str) -> bool {
        !s.is_empty()
            && !s.starts_with(|c: char| c.is_ascii_digit())
            && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    }
    /// `module::Item` with two plain names.
    fn path(s: &str) -> bool {
        matches!(s.split("::").collect::<Vec<_>>().as_slice(), [m, i] if is_ident(m) && is_ident(i))
    }
    /// `Name(module::Type),`
    fn command_form(code: &str) -> bool {
        let Some(body) = code.strip_suffix("),") else { return false };
        let Some((name, inner)) = body.split_once('(') else { return false };
        is_ident(name) && path(inner)
    }
    /// `Command::Name(args) => module::function(args),`
    fn dispatch_form(code: &str) -> bool {
        let Some(rest) = code.strip_prefix("Command::") else { return false };
        let Some((name, rest)) = rest.split_once('(') else { return false };
        let Some((args, rest)) = rest.split_once(") => ") else { return false };
        let Some(call) = rest.strip_suffix(&format!("({args}),")) else { return false };
        is_ident(name) && is_ident(args) && path(call)
    }
    fn found(file: &str, text: &str) -> Vec<String> {
        let lines: Vec<String> = text.lines().map(|l| code_of(l, false)).collect();
        let mut out = Vec::new();
        let mut report = |n: usize, rule: &str| {
            out.push(format!("{file}:{}: {rule}: {}", n + 1, text.lines().nth(n).unwrap_or("").trim()));
        };
        let command = block(&lines, |l| items(l).iter().any(|(k, n)| *k == "enum" && n == "Command"));
        if command.is_empty() {
            report(0, "the list `enum Command` is not found; each command is `Name(module::Type),`");
        }
        for n in command {
            let code = lines[n].trim();
            if !code.is_empty() && !command_form(code) {
                report(n, "each line of `Command` is `Name(module::Type),`");
            }
        }
        let dispatch = block(&lines, |l| l.contains("match ") && l.ends_with(".command {"));
        if dispatch.is_empty() {
            report(
                0,
                "the dispatch `match cli.command {` is not found; each arm is `Command::Name(args) => module::function(args),`",
            );
        }
        for n in dispatch {
            let code = lines[n].trim();
            if !code.is_empty() && !dispatch_form(code) {
                report(n, "each arm of the dispatch is `Command::Name(args) => module::function(args),`");
            }
        }
        out
    }
    let made = |command: &str, arm: &str| {
        format!(
            "enum Command {{\n    Init(init::Args),\n{command}}}\n\
             fn main() {{\n    match cli.command {{\n        Command::Init(args) => init::command(args),\n{arm}    }}\n}}\n"
        )
    };

    // The forms of `main.rs` pass.
    let clean = made("    New(new::Args),\n", "        Command::New(args) => new::command(args),\n");
    assert!(found(MAIN, &clean).is_empty(), "{:?}", found(MAIN, &clean));
    let clean = made("    Q(index::QueryArgs),\n", "        Command::Q(args) => index::query_command(args),\n");
    assert!(found(MAIN, &clean).is_empty(), "{:?}", found(MAIN, &clean));

    // Each made-up form that breaks the rule is one problem, with the file, the line and the rule.
    for (command, arm, line, rule) in [
        ("    New { title: String },\n", "", 3, "each line of `Command`"),
        ("    New(String),\n", "", 3, "each line of `Command`"),
        ("    New(std::path::PathBuf),\n", "", 3, "each line of `Command`"),
        ("    New(new::Args)\n", "", 3, "each line of `Command`"),
        ("", "        Command::New { title } => new::command(title),\n", 7, "each arm of the dispatch"),
        ("", "        Command::New(args) => {\n            new::command(args)\n        }\n", 7, "each arm of the dispatch"),
        ("", "        Command::New(args) => new::command(args).into(),\n", 7, "each arm of the dispatch"),
        ("", "        Command::New(args) => new::command(args, 1),\n", 7, "each arm of the dispatch"),
        ("", "        Command::New(args) => command(args),\n", 7, "each arm of the dispatch"),
        ("", "        Command::New(args) => new::command(other),\n", 7, "each arm of the dispatch"),
        ("", "        New(args) => new::command(args),\n", 7, "each arm of the dispatch"),
    ] {
        let text = made(command, arm);
        let problems = found(MAIN, &text);
        assert!(!problems.is_empty(), "{text}");
        assert!(problems[0].starts_with(&format!("{MAIN}:{line}: ")), "{problems:?}");
        assert!(problems.iter().all(|p| p.contains(rule)), "{problems:?}");
    }
    let named = found(MAIN, &made("    New(String),\n", ""));
    assert_eq!(named.len(), 1, "{named:?}");
    assert!(named[0].starts_with(&format!("{MAIN}:3: ")), "{named:?}");
    assert!(named[0].ends_with(": New(String),"), "{named:?}");

    // A list that is not found is a problem too.
    let no_dispatch = clean.replace("match cli.command {", "match command {");
    let problems = found(MAIN, &no_dispatch);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("the dispatch `match cli.command {` is not found"), "{problems:?}");
    let no_command = clean.replace("enum Command {", "enum Other {");
    let problems = found(MAIN, &no_command);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("the list `enum Command` is not found"), "{problems:?}");
    assert_eq!(found(MAIN, "").len(), 2);

    // `main.rs` of this repository.
    let top = root();
    let text = std::fs::read_to_string(top.join(MAIN)).unwrap();
    let real = found(MAIN, &text);
    assert!(real.is_empty(), "{} lines break the form of a command:\n{}", real.len(), real.join("\n"));
}

// STP-87 AC-25 (X2-4 of STP-86): `fn main` of `main.rs` holds the parse of the command line and the dispatch
// and nothing else, and `struct Cli` holds only the field `command`. The rule is tried on made-up texts first
// and then on `main.rs` of this repository.
#[test]
fn main_only_dispatches() {
    const PARSE: &str = "let cli = Cli::parse();";
    fn found(file: &str, text: &str) -> Vec<String> {
        let lines: Vec<String> = text.lines().map(|l| code_of(l, false)).collect();
        let mut out = Vec::new();
        let mut report = |n: usize, rule: &str| {
            out.push(format!("{file}:{}: {rule}: {}", n + 1, text.lines().nth(n).unwrap_or("").trim()));
        };
        let cli = block(&lines, |l| items(l).iter().any(|(k, n)| *k == "struct" && n == "Cli"));
        for n in cli {
            let code = lines[n].trim();
            if !code.is_empty() && code != "#[command(subcommand)]" && code != "command: Command," {
                report(n, "`struct Cli` holds only the field `command`");
            }
        }
        let body = block(&lines, |l| items(l).iter().any(|(k, n)| *k == "fn" && n == "main"));
        let dispatch = block(&lines, |l| l.contains("match ") && l.ends_with(".command {"));
        // The match line stands just before its arms and its closing brace just after.
        let (open, close) = match (dispatch.first(), dispatch.last()) {
            (Some(first), Some(last)) => (Some(first - 1), Some(last + 1)),
            _ => (None, None),
        };
        for n in body {
            let code = lines[n].trim();
            let inside = dispatch.contains(&n) || Some(n) == open || Some(n) == close;
            if !code.is_empty() && code != PARSE && !inside {
                report(n, "`fn main` holds only the parse and the dispatch");
            }
        }
        out
    }
    let made = |cli: &str, before: &str, after: &str| {
        format!(
            "struct Cli {{\n    #[command(subcommand)]\n    command: Command,\n{cli}}}\n\
             fn main() -> ExitCode {{\n{before}    let cli = Cli::parse();\n    match cli.command {{\n\
             \x20       Command::Init(args) => init::command(args),\n    }}\n{after}}}\n"
        )
    };

    // The form of `main.rs` passes, also with the same text in a line comment.
    let clean = made("", "", "");
    assert!(found(MAIN, &clean).is_empty(), "{:?}", found(MAIN, &clean));
    let comments = made("    // pub verbose: bool,\n", "    // run();\n", "    // after();\n");
    assert!(found(MAIN, &comments).is_empty(), "{:?}", found(MAIN, &comments));
    assert!(found(MAIN, "").is_empty());

    // Each made-up form that breaks the rule is one problem, with the file, the line and the rule.
    for (text, line, rule) in [
        (made("", "    run();\n", ""), 6, "`fn main` holds only"),
        (made("", "", "    run();\n"), 10, "`fn main` holds only"),
        (made("    verbose: bool,\n", "", ""), 4, "`struct Cli` holds only"),
        (made("    #[arg(long)]\n    verbose: bool,\n", "", ""), 4, "`struct Cli` holds only"),
    ] {
        let problems = found(MAIN, &text);
        assert!(!problems.is_empty(), "{text}");
        assert!(problems[0].starts_with(&format!("{MAIN}:{line}: ")), "{problems:?}");
        assert!(problems.iter().all(|p| p.contains(rule)), "{problems:?}");
    }
    let named = found(MAIN, &made("", "    run();\n", ""));
    assert_eq!(named.len(), 1, "{named:?}");
    assert!(named[0].ends_with(": run();"), "{named:?}");

    // `main.rs` of this repository.
    let top = root();
    let text = std::fs::read_to_string(top.join(MAIN)).unwrap();
    let real = found(MAIN, &text);
    assert!(real.is_empty(), "{} lines are code beside the dispatch:\n{}", real.len(), real.join("\n"));
}

// STP-87 AC-18: the table Layout. Each rule names a text that stands in one place of `crates/*/src`, the
// files where it may stand, and the allowed lines. The rules read the code of a line (`code_of`, strings
// kept), so the same text in a line comment breaks none. The test is tried on made-up files first, with
// each rule broken once, and then on this repository. A problem names the file, the line and the rule.
#[test]
fn one_place_for_each_rule() {
    /// A rule: its name, whether a code line holds its text (the second argument says that the file
    /// imports `path_in` from `check_record`), and whether a file may hold it.
    struct Rule {
        name: &'static str,
        text: fn(&str, bool) -> bool,
        home: fn(&str) -> bool,
    }
    /// An allowed line of a rule: its file, the whole text of the code line (trimmed, a line comment
    /// left out), and the reason. Each entry allows one line; an entry that matches no line fails the test.
    struct Line {
        rule: usize,
        file: &'static str,
        text: &'static str,
        reason: &'static str,
    }
    fn no_word_before(code: &str, at: usize) -> bool {
        !code[..at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_')
    }
    fn command_new(code: &str, _: bool) -> bool {
        code.match_indices("Command::new(").any(|(i, _)| no_word_before(code, i))
    }
    fn git_program(code: &str, _: bool) -> bool {
        code.contains("command(\"git\"") || code.contains("new(\"git\"")
    }
    fn bar(code: &str, _: bool) -> bool {
        ["split('|')", "starts_with('|')", "strip_prefix('|')"].iter().any(|t| code.contains(t))
    }
    fn heading_or_fence(code: &str, _: bool) -> bool {
        ["starts_with(", "strip_prefix("].iter().any(|call| {
            code.match_indices(call).any(|(i, _)| {
                let rest = code[i + call.len()..].trim_start_matches('&');
                let Some(rest) = rest.strip_prefix(['"', '\'']) else { return false };
                ["#", "```", "~~~"].iter().any(|t| rest.starts_with(t))
            })
        })
    }
    fn comment_marks(code: &str, _: bool) -> bool {
        code.contains("\"<!--\"") || code.contains("\"-->\"")
    }
    fn report_list(code: &str, _: bool) -> bool {
        matches!(code.trim(), "\"report.md\"," | "\"merge-request.md\",")
    }
    fn step_tests(code: &str, _: bool) -> bool {
        code.contains("fn step_tests")
    }
    fn path_in(code: &str, imports: bool) -> bool {
        code.contains("check_record::path_in(")
            || (imports
                && code.match_indices("path_in(").any(|(i, _)| no_word_before(code, i)))
    }
    const RULES: [Rule; 8] = [
        Rule { name: "`Command::new(` stands only in child.rs", text: command_new, home: |f| f == "crates/stapel-core/src/child.rs" },
        Rule { name: "`\"git\"` as a program stands only in git.rs", text: git_program, home: |f| f == "crates/stapel-core/src/git.rs" },
        Rule { name: "a bar of a table is read only in markdown.rs", text: bar, home: |f| f == "crates/stapel-core/src/markdown.rs" },
        Rule { name: "a heading or a fence is read only in markdown.rs", text: heading_or_fence, home: |f| f == "crates/stapel-core/src/markdown.rs" },
        Rule { name: "the marks of a comment are read only in markdown.rs", text: comment_marks, home: |f| f == "crates/stapel-core/src/markdown.rs" },
        Rule { name: "the list of machine files stands only in machine_files.rs", text: report_list, home: |f| f == "crates/stapel-core/src/machine_files.rs" },
        Rule { name: "`fn step_tests` stands only in the runner modules", text: step_tests, home: |f| f.starts_with("crates/stapel-core/src/runners/") },
        Rule { name: "the check record path is made only in check_record.rs", text: path_in, home: |f| f == "crates/stapel-core/src/check_record.rs" },
    ];
    const READING: &str = "`reading_of_run(` has its definition and one call";

    /// The files and lines that break a rule, and the allowed lines that are gone.
    fn problems(files: &[(String, String)], allowed: &[Line]) -> Vec<String> {
        let mut used = vec![false; allowed.len()];
        let mut out = Vec::new();
        let mut calls = 0;
        for (file, text) in files {
            // A `use` statement, up to its `;`, that names `check_record` and `path_in`.
            let mut imports = false;
            let mut statement = String::new();
            for line in text.lines() {
                let code = code_of(line, true);
                if statement.is_empty() && (code.trim_start().starts_with("use ") || code.trim_start().starts_with("pub use ")) {
                    statement = code.clone();
                } else if !statement.is_empty() {
                    statement.push_str(&code);
                }
                if !statement.is_empty() && code.contains(';') {
                    imports |= statement.contains("check_record") && statement.contains("path_in");
                    statement.clear();
                }
            }
            for (n, line) in text.lines().enumerate() {
                let code = code_of(line, true);
                for (r, rule) in RULES.iter().enumerate() {
                    if !(rule.text)(&code, imports) || (rule.home)(file) {
                        continue;
                    }
                    let hit = allowed
                        .iter()
                        .enumerate()
                        .find(|(i, a)| !used[*i] && a.rule == r && a.file == file && code.trim() == a.text);
                    match hit {
                        Some((i, _)) => used[i] = true,
                        None => out.push(format!("{file}:{}: {}: {}", n + 1, rule.name, line.trim())),
                    }
                }
                if code.contains("reading_of_run(") && !code.contains("fn reading_of_run(") {
                    calls += 1;
                    if calls > 1 {
                        out.push(format!("{file}:{}: {READING}: {}", n + 1, line.trim()));
                    }
                }
            }
        }
        for a in allowed {
            let i = allowed.iter().position(|b| std::ptr::eq(a, b)).unwrap();
            if !used[i] {
                out.push(format!("{}: the allowed line `{}` ({}) of the rule `{}` is gone", a.file, a.text, a.reason, RULES[a.rule].name));
            }
        }
        out
    }

    let file = |name: &str, text: &str| vec![(name.to_string(), text.to_string())];
    let none: &[Line] = &[];
    let plain = "crates/x/src/a.rs";
    // Each rule broken once in a file of no rule, then the same text in a line comment, which is allowed.
    let broken = [
        (0, "let c = Command::new(\"ls\");\n"),
        (0, "let c = std::process::Command::new(\"ls\");\n"),
        (1, "let c = child::command(\"git\");\n"),
        (2, "let cells = line.split('|');\n"),
        (2, "if line.starts_with('|') {}\n"),
        (2, "let r = line.strip_prefix('|');\n"),
        (3, "if line.starts_with(\"# \") {}\n"),
        (3, "let r = line.strip_prefix(\"```\");\n"),
        (3, "if line.starts_with(\"~~~\") {}\n"),
        (3, "if line.starts_with('#') {}\n"),
        (4, "let open = \"<!--\";\n"),
        (4, "let close = \"-->\";\n"),
        (5, "    \"report.md\",\n"),
        (5, "    \"merge-request.md\",\n"),
        (6, "fn step_tests() {}\n"),
    ];
    for (r, text) in broken {
        let found = problems(&file(plain, text), none);
        assert_eq!(found.len(), 1, "{text}: {found:?}");
        assert!(found[0].starts_with(&format!("{plain}:1: {}", RULES[r].name)), "{found:?}");
        let comment = format!("// {text}/// {text}let a = 1; // {text}");
        assert!(problems(&file(plain, &comment), none).is_empty(), "{comment}");
        // The home of the rule may hold the text.
        let home = match r {
            0 => "crates/stapel-core/src/child.rs",
            1 => "crates/stapel-core/src/git.rs",
            2..=4 => "crates/stapel-core/src/markdown.rs",
            5 => "crates/stapel-core/src/machine_files.rs",
            _ => "crates/stapel-core/src/runners/cargo.rs",
        };
        assert!(problems(&file(home, text), none).is_empty(), "{home}: {text}");
    }
    // Text that is no text of a rule.
    for text in [
        "let c = ProjectCommand::new(&a, b);\n",
        "let c = my_Command::new(a);\n",
        "if name == \"git\" {}\n",
        "let g = \"git\";\n",
        "let a = line.split('\\t');\n",
        "let a = line.starts_with(\"x\");\n",
        "let a = x.strip_prefix(\"a#\");\n",
        "let a = \"<!-- x -->\";\n",
        "let a = [\"report.md\", \"b\"];\n",
        "let a = path_in(dir);\n",
    ] {
        assert!(problems(&file(plain, text), none).is_empty(), "{text}");
    }
    // `reading_of_run(`: the definition and one call are fine, a second call is not.
    let def = "fn reading_of_run(s: &str) {}\n";
    let call = "let r = reading_of_run(s);\n";
    assert!(problems(&file(plain, &format!("{def}{call}")), none).is_empty());
    let found = problems(&file(plain, &format!("{def}{call}{call}")), none);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with(&format!("{plain}:3: {READING}")), "{found:?}");
    assert!(problems(&file(plain, &format!("{def}// {call}")), none).is_empty());
    // `path_in(`: a call is no problem until the file imports it from `check_record`.
    let import = "use stapel_core::check_record::{\n    Record,\n    path_in,\n};\n";
    let use_other = "use std::path::Path;\n";
    assert!(problems(&file(plain, &format!("{use_other}let p = path_in(d);\n")), none).is_empty());
    let found = problems(&file(plain, &format!("{import}let p = path_in(d);\n")), none);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with(&format!("{plain}:5: {}", RULES[7].name)), "{found:?}");
    assert_eq!(problems(&file(plain, "let p = check_record::path_in(d);\n"), none).len(), 1);

    // An allowed line passes once; a second line of the same file does not; a line that is gone fails.
    let allowed = [Line { rule: 3, file: plain, text: "if t.starts_with(\"# \") {}", reason: "a comment of TOML" }];
    let line = "if t.starts_with(\"# \") {}\n";
    assert!(problems(&file(plain, line), &allowed).is_empty());
    // A line is named by its whole text: the same call in another line is no allowed line, and a line
    // comment or the blanks around the allowed line change nothing.
    assert!(problems(&file(plain, "    if t.starts_with(\"# \") {} // a comment\n"), &allowed).is_empty());
    let wider = "if t.starts_with(\"# \") {} else if u {}\n";
    let found = problems(&file(plain, wider), &allowed);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].starts_with(&format!("{plain}:1: {}", RULES[3].name)), "{found:?}");
    assert!(found[1].contains("is gone"), "{found:?}");
    let found = problems(&file(plain, &format!("{wider}{line}")), &allowed);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with(&format!("{plain}:1: {}", RULES[3].name)), "{found:?}");
    assert_eq!(problems(&file(plain, &format!("{line}{line}")), &allowed).len(), 1);
    let gone = problems(&file(plain, "let a = 1;\n"), &allowed);
    assert_eq!(gone.len(), 1, "{gone:?}");
    assert!(gone[0].contains("is gone") && gone[0].starts_with(plain), "{gone:?}");
    assert_eq!(problems(&file("crates/x/src/b.rs", line), &allowed).len(), 2);

    // The source of this repository.
    let lines = [
        (3, "crates/stapel-cli/src/init.rs", "let rest = marker.strip_prefix(\"# stapel: \")?;", "the mark of a file that `stapel init` wrote"),
        (3, "crates/stapel-cli/src/init.rs", "if !t.is_empty() && !t.starts_with('#') {", "a comment of a settings file"),
        (3, "crates/stapel-cli/src/init.rs", "if bare.starts_with(\"# stapel:\") {", "the mark of a file that `stapel init` wrote"),
        (3, "crates/stapel-cli/src/init.rs", "let rest = marker?.strip_prefix(\"# stapel: \")?;", "the mark of a file that `stapel init` wrote"),
        (3, "crates/stapel-core/src/records.rs", "has_target_key |= !t.is_empty() && !t.starts_with('#');", "a comment of TOML"),
        (3, "crates/stapel-core/src/records.rs", "let is_key = !t.trim().is_empty() && !t.starts_with('#');", "a comment of TOML"),
        (3, "crates/stapel-core/src/junit.rs", "let (digits, radix) = if let Some(hex) = body.strip_prefix(\"#x\") {", "a character reference of XML"),
        (3, "crates/stapel-core/src/junit.rs", "} else if let Some(dec) = body.strip_prefix('#') {", "a character reference of XML"),
        (3, "crates/stapel-core/src/review_block.rs", ".strip_prefix(\"## Review\\n\")", "the text that the block wrote itself"),
        (3, "crates/stapel-index/src/lib.rs", "let inner = attribute.trim().strip_prefix(\"#[\")?.strip_suffix(']')?;", "a Rust attribute"),
        (4, "crates/stapel-core/src/junit.rs", "return skip_to(r, \"-->\", \"a comment\");", "a comment of XML"),
        (7, "crates/stapel-cli/src/check/record.rs", "if let Err(e) = record.append(&path_in(parts.ticket_dir)) {", "it appends the record"),
    ]
    .map(|(rule, file, text, reason)| Line { rule, file, text, reason });
    let found = problems(&source(&root()), &lines);
    assert!(
        found.is_empty(),
        "{} lines break a rule of the layout:\n{}",
        found.len(),
        found.join("\n")
    );
}

// STP-87 AC-18: the row of the table Layout about a Fence read by its bytes and a list of prefixes:
// `b'~'`, the byte of a backtick, and `"#"` as an item of a list stand only in markdown.rs. The byte
// forms are the rule; a character such as '`' or '#' that a lexer compares is no byte form, and `"#"` in
// a comparison is no item of a list. Tried on made-up files first, then on this repository. The failures
// are collected and asserted once.
#[test]
fn no_fence_read_by_bytes() {
    const HOME: &str = "crates/stapel-core/src/markdown.rs";
    const RULE: &str = "a Fence is read by its bytes, and a list of prefixes is made, only in markdown.rs";
    /// An allowed line: its file, the whole text of the code line (trimmed), and the reason. Each entry allows one line;
    /// an entry that matches no line fails the test.
    struct Line {
        file: &'static str,
        text: &'static str,
        reason: &'static str,
    }
    /// Whether the code holds the byte of a tilde or of a backtick, or `"#"` as an item of a list.
    fn text(code: &str) -> bool {
        let byte = ["b'~'", "b'`'"].iter().any(|t| {
            code.match_indices(t)
                .any(|(i, _)| !code[..i].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_'))
        });
        let item = code.match_indices("\"#\"").any(|(i, _)| {
            let before = code[..i].trim_end();
            let after = code[i + 3..].trim_start();
            (before.ends_with('[') || before.ends_with(','))
                && (after.starts_with(',') || after.starts_with(']'))
        });
        byte || item
    }
    fn problems(files: &[(String, String)], allowed: &[Line]) -> Vec<String> {
        let mut used = vec![false; allowed.len()];
        let mut out = Vec::new();
        for (file, body) in files {
            for (n, line) in body.lines().enumerate() {
                let code = code_of(line, true);
                if !text(&code) || file == HOME {
                    continue;
                }
                let hit = allowed
                    .iter()
                    .enumerate()
                    .find(|(i, a)| !used[*i] && a.file == file && code.trim() == a.text);
                match hit {
                    Some((i, _)) => used[i] = true,
                    None => out.push(format!("{file}:{}: {RULE}: {}", n + 1, line.trim())),
                }
            }
        }
        for (i, a) in allowed.iter().enumerate() {
            if !used[i] {
                out.push(format!("{}: the allowed line `{}` ({}) is gone", a.file, a.text, a.reason));
            }
        }
        out
    }

    let file = |name: &str, body: &str| vec![(name.to_string(), body.to_string())];
    let none: &[Line] = &[];
    let plain = "crates/x/src/a.rs";
    let mut failures: Vec<String> = Vec::new();

    // Each form broken once; the same text in a line comment breaks nothing; the home may hold it.
    for body in [
        "if ch == b'~' {}",
        "if ch == b'`' || x {}",
        "let k = bytes.iter().take_while(|b| **b == b'`').count();",
        "let p = [\"- \", \"* \", \"|\", \"#\"];",
        "let p = [\"#\", \"- \"];",
    ] {
        let found = problems(&file(plain, &format!("{body}\n")), none);
        if found.len() != 1 || !found[0].starts_with(&format!("{plain}:1: {RULE}")) {
            failures.push(format!("{body}: {found:?}"));
        }
        let comment = format!("// {body}\n/// {body}\nlet a = 1; // {body}\n");
        let found = problems(&file(plain, &comment), none);
        if !found.is_empty() {
            failures.push(format!("in a comment {body}: {found:?}"));
        }
        let found = problems(&file(HOME, &format!("{body}\n")), none);
        if !found.is_empty() {
            failures.push(format!("in the home {body}: {found:?}"));
        }
    }
    // Text that is no form of the rule: characters that a lexer compares, a comparison with `"#"`.
    for body in [
        "if c == '`' {}",
        "if c == '~' {}",
        "if c == '#' {}",
        "let b = b'a';",
        "if w[0] == \"#\" && w[1] == \"[\" {}",
        "let a = \"#\";",
        "let a = [\"#x\", \"y\"];",
        "let a = [\"a#\"];",
    ] {
        let found = problems(&file(plain, &format!("{body}\n")), none);
        if !found.is_empty() {
            failures.push(format!("no form {body}: {found:?}"));
        }
    }
    // An allowed line passes once; a second line of the same file does not; a line that is gone fails.
    let allowed = [Line {
        file: plain,
        text: "if [\"- \", \"#\"].iter().any(|p| s.starts_with(p)) {}",
        reason: "the list of the round id",
    }];
    let line = "    if [\"- \", \"#\"].iter().any(|p| s.starts_with(p)) {}\n";
    let found = problems(&file(plain, line), &allowed);
    if !found.is_empty() {
        failures.push(format!("the allowed line: {found:?}"));
    }
    let found = problems(&file(plain, &format!("{line}{line}")), &allowed);
    if found.len() != 1 {
        failures.push(format!("a second line: {found:?}"));
    }
    let found = problems(&file(plain, "let a = 1;\n"), &allowed);
    if found.len() != 1 || !found[0].contains("is gone") || !found[0].starts_with(plain) {
        failures.push(format!("a line that is gone: {found:?}"));
    }
    let found = problems(&file("crates/x/src/b.rs", line), &allowed);
    if found.len() != 2 {
        failures.push(format!("a line of another file: {found:?}"));
    }
    // A longer line that holds the allowed text is not the allowed line: it breaks the rule, and the entry is gone.
    let longer = "if [\"- \", \"#\"].iter().any(|p| s.starts_with(p)) {} else { more() }\n";
    let found = problems(&file(plain, longer), &allowed);
    if found.len() != 2 || !found[0].starts_with(&format!("{plain}:1: {RULE}")) || !found[1].contains("is gone") {
        failures.push(format!("a longer line that holds the allowed text: {found:?}"));
    }

    // The source of this repository.
    let lines = [Line {
        file: "crates/stapel-core/src/contract.rs",
        text: "if [\"- \", \"* \", \"|\", \"#\"].iter().any(|p| start.starts_with(p)) {",
        reason: "the list that cuts the rest of the Spec for the round id",
    }];
    let found = problems(&source(&root()), &lines);
    if !found.is_empty() {
        failures.push(format!("{} lines break the rule:\n{}", found.len(), found.join("\n")));
    }
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}
