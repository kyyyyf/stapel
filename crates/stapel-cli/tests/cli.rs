//! STP-1 AC-1: the workspace layout and the `stapel` binary.

use assert_cmd::Command;
use std::path::Path;

// STP-44 adds the grammar wrapper crate.
// STP-77 adds the crate for tests.
const MEMBERS: [&str; 8] = [
    "stapel-testkit",
    "stapel-core",
    "stapel-index",
    "stapel-mcp",
    "stapel-lsp",
    "stapel-cli",
    "stapel-grammar-rust",
    "stapel-grammar-typescript",
];

// STP-39 AC-15: the two empty crates are removed.
#[test]
fn no_empty_crates() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for name in ["agent", "forge"] {
        assert!(
            !root.join(format!("crates/stapel-{name}")).exists(),
            "crates/stapel-{name} still exists"
        );
    }
}

#[test]
fn workspace_has_seven_members() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = std::process::Command::new(env!("CARGO"))
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(&root)
        .output()
        .expect("cargo metadata runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    // STP-77 AC-5: only `dev-dependencies` name the crate for tests; it is not published.
    for p in meta["packages"].as_array().unwrap() {
        for d in p["dependencies"].as_array().unwrap() {
            if d["name"] == "stapel-testkit" {
                assert_eq!(d["kind"], "dev", "{} uses stapel-testkit", p["name"]);
            }
        }
        if p["name"] == "stapel-testkit" {
            assert_eq!(p["publish"], serde_json::json!([]));
        }
    }
    let mut names: Vec<&str> = meta["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    names.sort();
    let mut expected = MEMBERS.to_vec();
    expected.sort();
    assert_eq!(names, expected);
}

#[test]
fn version_prints_package_version() {
    Command::cargo_bin("stapel")
        .unwrap()
        .arg("--version")
        .assert()
        .success()
        .stdout(format!("stapel {}\n", env!("CARGO_PKG_VERSION")));
}

// AC-1: the five packages beyond core and cli are stubs with a doc comment only.
#[test]
fn stub_packages_are_empty() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // STP-44 fills stapel-index.
    for name in ["mcp"] {
        let lib = root.join(format!("crates/stapel-{name}/src/lib.rs"));
        let text = std::fs::read_to_string(&lib).unwrap();
        assert!(
            text.lines()
                .all(|l| l.trim().is_empty() || l.starts_with("//")),
            "{} has code",
            lib.display()
        );
    }
}

// STP-86 AC-9: the `--help` text of `stapel`, of each command and of each subcommand, in the order of
// `main.rs`, is one golden file. The commands are found from the help text itself and compared with
// the list of `main.rs`, so that no command of today is missing from either side.
#[test]
fn help_of_every_command() {
    use std::process::Output;

    /// Runs `stapel` with `args` in the bare folder `dir`, with a private `HOME`, no colour, no width
    /// and no mark of an agent shell.
    fn stapel(dir: &Path, home: &Path, args: &[&str]) -> Output {
        Command::cargo_bin("stapel")
            .unwrap()
            .args(args)
            .current_dir(dir)
            .env("HOME", home)
            .env("NO_COLOR", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CEILING_DIRECTORIES", dir.parent().unwrap())
            .env_remove("COLUMNS")
            .env_remove("LINES")
            .env_remove("CLICOLOR_FORCE")
            .env_remove("STAPEL_ASSUME_TTY")
            .env_remove("CLAUDE_PROJECT_DIR")
            .env_remove("CLAUDECODE")
            .env_remove("CLAUDE_CODE_ENTRYPOINT")
            .env_remove("CLAUDE_CODE_EXECPATH")
            .write_stdin("")
            .output()
            .unwrap()
    }

    /// The names under `Commands:` of a help text, without the generated `help`.
    fn names_in(help: &str) -> Vec<String> {
        let mut names = Vec::new();
        let mut inside = false;
        for line in help.lines() {
            if line == "Commands:" {
                inside = true;
                continue;
            }
            if inside {
                if line.trim().is_empty() {
                    break;
                }
                let name = line.split_whitespace().next().unwrap();
                if name != "help" {
                    names.push(name.to_string());
                }
            }
        }
        names
    }

    /// Every command path below `path`, depth first, in the order of the help text.
    fn crawl(dir: &Path, home: &Path, path: &[String], found: &mut Vec<(Vec<String>, String)>) {
        let mut args: Vec<&str> = path.iter().map(String::as_str).collect();
        args.push("--help");
        let out = stapel(dir, home, &args);
        let help = String::from_utf8(out.stdout).unwrap();
        assert_eq!(out.status.code(), Some(0), "{path:?}");
        assert!(out.stderr.is_empty(), "{path:?}: {}", String::from_utf8_lossy(&out.stderr));
        found.push((path.to_vec(), help.clone()));
        for name in names_in(&help) {
            let mut next = path.to_vec();
            next.push(name);
            crawl(dir, home, &next, found);
        }
    }

    // The commands of `main.rs`, with their subcommands; a command that is hidden would be named here
    // too (today none is: only some arguments are hidden).
    // The generated command `help` is no command of `main.rs`; its output is compared below.
    let expected: Vec<&str> = vec![
        "",
        "init",
        "new",
        "ok",
        "page",
        "status",
        "trust",
        "next",
        "inbox",
        "answer",
        "brief",
        "places",
        "depends",
        "export",
        "close",
        "tokens",
        "tokens add",
        "tokens import-records",
        "tokens session",
        "tokens measure",
        "tokens import",
        "check",
        "lint",
        "cargo",
        "grammar",
        "grammar build",
        "index",
        "pyramid",
        "pyramid propose",
        "pyramid set",
        "pyramid accept",
        "q",
        "q symbol",
        "q refs",
        "q tests",
        "q impact",
        "lsp",
        "suite",
        "findings",
        "findings import",
        "findings triage",
        "review",
        "review start",
        "ledger",
        "ledger add",
        "ledger rules",
        "hook",
        "hook pre-tool-use",
        "hook post-tool-use",
        "hook session-start",
        "hook subagent-stop",
        "hook stop",
        "hook session-end",
    ];
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let mut found = Vec::new();
    crawl(dir.path(), home.path(), &[], &mut found);
    let paths: Vec<String> = found.iter().map(|(p, _)| p.join(" ")).collect();
    assert_eq!(
        paths, expected,
        "the commands found by the help text and the list of main.rs differ"
    );

    // `stapel help` and `stapel help <command>` print the help that `--help` prints.
    let top = &found[0].1;
    let out = stapel(dir.path(), home.path(), &["help"]);
    assert_eq!(String::from_utf8(out.stdout).unwrap(), *top);
    let out = stapel(dir.path(), home.path(), &["help", "tokens", "add"]);
    let add = &found.iter().find(|(p, _)| p.join(" ") == "tokens add").unwrap().1;
    assert_eq!(String::from_utf8(out.stdout).unwrap(), *add);

    let mut text = String::new();
    for (path, help) in &found {
        text.push_str(&format!("=== stapel {}--help ===\n", {
            let mut head = path.join(" ");
            if !head.is_empty() {
                head.push(' ');
            }
            head
        }));
        // Clap pads a row with no description to the width of the table; the golden file holds no
        // blanks at the end of a line, so the padding is cut here.
        for line in help.lines() {
            text.push_str(line.trim_end());
            text.push('\n');
        }
    }
    let golden = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/help_of_every_command.txt"),
    )
    .unwrap();
    assert_eq!(text, golden, "actual:\n{text}");
    // The hidden grants are named in no help text of a command that hides them.
    for (path, help) in &found {
        let name = path.join(" ");
        if !["pyramid set"].contains(&name.as_str()) {
            assert!(!help.contains("--grant"), "{name}: {help}");
        }
    }
    // Nothing was written.
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), 0);
}

// STP-86 AC-9: calls that go wrong or are odd, with the stream, the exit code and the text of today
// as one golden file. Every call runs in a bare temporary folder with its own `HOME` and no input; a
// call that clap accepts ends there with the error of a folder that is no repository. The two folders
// stay empty.
#[test]
fn wrong_calls() {
    use std::process::Output;

    fn stapel(dir: &Path, home: &Path, args: &[&str]) -> Output {
        Command::cargo_bin("stapel")
            .unwrap()
            .args(args)
            .current_dir(dir)
            .env("HOME", home)
            .env("NO_COLOR", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CEILING_DIRECTORIES", dir.parent().unwrap())
            .env_remove("COLUMNS")
            .env_remove("LINES")
            .env_remove("CLICOLOR_FORCE")
            .env_remove("STAPEL_ASSUME_TTY")
            .env_remove("CLAUDE_PROJECT_DIR")
            .env_remove("CLAUDECODE")
            .env_remove("CLAUDE_CODE_ENTRYPOINT")
            .env_remove("CLAUDE_CODE_EXECPATH")
            .write_stdin("")
            .output()
            .unwrap()
    }

    let calls: &[&[&str]] = &[
        // No command, an unknown one, an unknown option, a near miss.
        &[],
        &["bogus"],
        &["--bogus"],
        &["statu"],
        &["tokes"],
        // A command with a needed argument, called without it.
        &["new"],
        &["ok"],
        &["answer"],
        &["answer", "ABC-1", "f1", "patch"],
        &["brief"],
        &["brief", "ABC-1"],
        &["places"],
        &["places", "ABC-1"],
        &["close"],
        &["close", "ABC-1"],
        &["check", "--level"],
        &["tokens", "add"],
        &["tokens", "add", "ABC-1"],
        &["tokens", "import-records"],
        &["tokens", "session"],
        &["tokens", "measure"],
        &["tokens", "import"],
        &["tokens", "import", "t.jsonl"],
        &["grammar"],
        &["pyramid", "set"],
        &["pyramid", "set", "--kind", "program"],
        &["pyramid", "accept"],
        &["q"],
        &["q", "symbol"],
        &["q", "refs"],
        &["q", "tests"],
        &["q", "impact"],
        &["suite"],
        &["findings"],
        &["findings", "import"],
        &["findings", "triage"],
        &["review"],
        &["ledger"],
        &["ledger", "add"],
        &["ledger", "add", "--kind", "finding"],
        &["ledger", "add", "--note", "x"],
        &["hook"],
        // One argument too many.
        &["init", "x"],
        &["new", "a", "b"],
        &["ok", "a", "b", "c"],
        &["page", "a", "b"],
        &["status", "a", "b"],
        &["trust", "x"],
        &["next", "a", "b"],
        &["inbox", "x"],
        &["answer", "a", "b", "c", "d", "e"],
        &["brief", "a", "b", "c"],
        &["depends", "a", "b"],
        &["export", "a", "b"],
        &["close", "a", "b", "--reason", "r"],
        &["tokens", "a", "b"],
        &["tokens", "add", "a", "b", "--role", "r"],
        &["tokens", "import-records", "f", "k", "x"],
        &["tokens", "session", "a", "b"],
        &["tokens", "measure", "a", "b"],
        &["tokens", "import", "t", "k", "x", "--role", "r"],
        &["check", "a", "b"],
        &["lint", "a", "b"],
        &["grammar", "build", "x"],
        &["index", "x"],
        &["pyramid", "x"],
        &["pyramid", "propose", "x"],
        &["pyramid", "accept", "a", "b", "--reason", "r"],
        &["q", "symbol", "a", "b"],
        &["q", "refs", "a", "b"],
        &["q", "tests", "a", "b"],
        &["lsp", "x"],
        &["suite", "a", "b"],
        &["findings", "import", "f", "k", "x"],
        &["findings", "triage", "f", "k", "x"],
        &["review", "start", "a", "b"],
        &["ledger", "add", "--kind", "k", "--note", "n", "a", "b"],
        &["ledger", "rules", "x"],
        &["hook", "stop", "x"],
        &["hook", "pre-tool-use", "x"],
        // The rest of the table: a key after the subcommand, two flags that exclude each other, a
        // round that is missing or no round, and a note that starts with a dash.
        &["tokens", "ABC-1", "add"],
        &["check", "--list", "--history"],
        &["check", "--history", "--list"],
        &["review", "start"],
        &["review", "start", "--stage", "code"],
        &["review", "start", "--round", "x"],
        &["review", "start", "--round", "0", "--stage", "bogus"],
        &["ledger", "add", "--kind", "finding", "--note", "-x"],
        &["ledger", "add", "--kind", "finding", "--note", "-x", "ABC-1"],
        &["ledger", "add", "--kind", "finding", "--note"],
        &["ledger", "rules", "--last", "-1"],
        &["answer", "ABC-1", "f1", "patch", "-x"],
    ];

    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let shown = [
        (dir.path().canonicalize().unwrap().to_string_lossy().into_owned(), "<dir>"),
        (dir.path().to_string_lossy().into_owned(), "<dir>"),
        (home.path().canonicalize().unwrap().to_string_lossy().into_owned(), "<home>"),
        (home.path().to_string_lossy().into_owned(), "<home>"),
    ];
    let mut text = String::new();
    for args in calls {
        let out = stapel(dir.path(), home.path(), args);
        let mut stdout = String::from_utf8(out.stdout).unwrap();
        let mut stderr = String::from_utf8(out.stderr).unwrap();
        for (path, name) in &shown {
            stdout = stdout.replace(path.as_str(), name);
            stderr = stderr.replace(path.as_str(), name);
        }
        text.push_str(&format!(
            "=== stapel{} ===\nexit: {}\n--- stdout ---\n{stdout}--- stderr ---\n{stderr}\n",
            args.iter().map(|a| format!(" {a}")).collect::<String>(),
            out.status.code().map_or("signal".to_string(), |c| c.to_string()),
        ));
    }
    let golden = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/wrong_calls.txt"),
    )
    .unwrap();
    assert_eq!(text, golden, "actual:\n{text}");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), 0);
}

// STP-86 AC-9 (X2-5, R2-2): one argument too many for every command and subcommand, and the calls of
// the commands that refuse by themselves, with the stream, the exit code and the text of today as one
// golden file. The commands come from the help text, so that a new one cannot be left out: the call of
// each is the `Usage:` line with a word for each key, folder and value, and one more word at the end.
// A command that takes any number of words still gets one; `cargo` is left out, it runs the cargo of
// the machine. The calls of the second part run in a bare folder and in a stapel repository that has
// no ticket.
#[test]
fn wrong_calls_of_every_command() {
    use std::process::Output;

    fn stapel(dir: &Path, home: &Path, args: &[String]) -> Output {
        Command::cargo_bin("stapel")
            .unwrap()
            .args(args)
            .current_dir(dir)
            .env("HOME", home)
            .env("NO_COLOR", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CEILING_DIRECTORIES", dir.parent().unwrap())
            .env_remove("COLUMNS")
            .env_remove("LINES")
            .env_remove("CLICOLOR_FORCE")
            .env_remove("STAPEL_ASSUME_TTY")
            .env_remove("CLAUDE_PROJECT_DIR")
            .env_remove("CLAUDECODE")
            .env_remove("CLAUDE_CODE_ENTRYPOINT")
            .env_remove("CLAUDE_CODE_EXECPATH")
            .write_stdin("")
            .output()
            .unwrap()
    }

    /// The names under `Commands:` of a help text, without the generated `help`.
    fn names_in(help: &str) -> Vec<String> {
        let mut names = Vec::new();
        let mut inside = false;
        for line in help.lines() {
            if line == "Commands:" {
                inside = true;
                continue;
            }
            if inside {
                if line.trim().is_empty() {
                    break;
                }
                let name = line.split_whitespace().next().unwrap();
                if name != "help" {
                    names.push(name.to_string());
                }
            }
        }
        names
    }

    /// The call with one argument too many that the `Usage:` line of `help` gives for `path`.
    fn call_of(path: &[String], help: &str) -> Vec<String> {
        let usage = help
            .lines()
            .find_map(|l| l.strip_prefix("Usage: stapel"))
            .unwrap_or_else(|| panic!("no Usage line for {path:?}: {help}"));
        let mut words: Vec<&str> = usage.split_whitespace().skip(path.len()).collect();
        let mut call = path.to_vec();
        if words.contains(&"<COMMAND>") {
            // A command with subcommands gets a word that is none of them.
            call.push("extra".to_string());
            return call;
        }
        words.reverse();
        while let Some(word) = words.pop() {
            if word == "[OPTIONS]" {
                continue;
            }
            if word.starts_with('-') {
                // A needed option and its value.
                call.push(word.to_string());
                let value = words.pop().unwrap_or_else(|| panic!("no value for {word}: {usage}"));
                assert!(value.starts_with('<'), "{word} {value}: {usage}");
                call.push("v".to_string());
                continue;
            }
            call.push("a".to_string());
        }
        call.push("extra".to_string());
        call
    }

    /// Every command path below `path`, depth first, in the order of the help text.
    fn crawl(dir: &Path, home: &Path, path: &[String], found: &mut Vec<(Vec<String>, String)>) {
        let mut args = path.to_vec();
        args.push("--help".to_string());
        let out = stapel(dir, home, &args);
        assert_eq!(out.status.code(), Some(0), "{path:?}");
        let help = String::from_utf8(out.stdout).unwrap();
        found.push((path.to_vec(), help.clone()));
        for name in names_in(&help) {
            let mut next = path.to_vec();
            next.push(name);
            crawl(dir, home, &next, found);
        }
    }

    let bare = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let repo = tempfile::tempdir().unwrap();
    let git = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(repo.path())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(git.status.success());
    // `ok` and `close` name the person from the git configuration of the repository.
    let name = std::process::Command::new("git")
        .args(["config", "user.name", "test-user"])
        .current_dir(repo.path())
        .output()
        .unwrap();
    assert!(name.status.success());
    let init = stapel(repo.path(), home.path(), &["init".into(), "--prefix".into(), "ABC".into()]);
    assert_eq!(init.status.code(), Some(0), "{}", String::from_utf8_lossy(&init.stderr));
    let before = std::fs::read_dir(repo.path()).unwrap().count();
    let home_before = std::fs::read_dir(home.path()).unwrap().count();

    // Part one: one argument too many for every command and subcommand of the help text.
    let mut found = Vec::new();
    crawl(bare.path(), home.path(), &[], &mut found);
    let mut calls: Vec<(&Path, Vec<String>)> = Vec::new();
    let mut skipped = 0;
    for (path, help) in &found {
        if path.is_empty() || path == &["cargo".to_string()] {
            skipped += 1;
            continue;
        }
        calls.push((bare.path(), call_of(path, help)));
    }
    assert_eq!(skipped, 2, "the top command and `cargo` are the only ones left out");
    assert!(calls.len() >= 50, "{} calls", calls.len());

    // Part two: the commands that refuse by themselves get a key that is no ticket, a bare folder and a
    // file that is not there.
    let words = |line: &str| -> Vec<String> { line.split_whitespace().map(String::from).collect() };
    let refusals = [
        "ok ABC-1 spec",
        "ok spec",
        "page ABC-1",
        "page",
        "status ABC-1",
        "status",
        "close ABC-1 --reason r",
        "close --reason r",
        "tokens",
        "tokens ABC-1",
        "tokens add ABC-1 --role builder --input 1 --output 1",
        "tokens add --role builder --input 1 --output 1",
        "tokens import-records nofile.jsonl",
        "tokens import-records nofile.jsonl ABC-1",
        "tokens session nofile.jsonl",
        "tokens measure nofile.jsonl",
        "tokens import nofile.jsonl --role builder",
        "tokens import nofile.jsonl ABC-1 --role builder",
    ];
    for dir in [bare.path(), repo.path()] {
        for line in refusals {
            calls.push((dir, words(line)));
        }
    }

    let shown = [
        (bare.path().canonicalize().unwrap().to_string_lossy().into_owned(), "<bare>"),
        (bare.path().to_string_lossy().into_owned(), "<bare>"),
        (repo.path().canonicalize().unwrap().to_string_lossy().into_owned(), "<repo>"),
        (repo.path().to_string_lossy().into_owned(), "<repo>"),
        (home.path().canonicalize().unwrap().to_string_lossy().into_owned(), "<home>"),
        (home.path().to_string_lossy().into_owned(), "<home>"),
    ];
    let mut text = String::new();
    for (dir, args) in &calls {
        let out = stapel(dir, home.path(), args);
        let mut stdout = String::from_utf8(out.stdout).unwrap();
        let mut stderr = String::from_utf8(out.stderr).unwrap();
        for (path, name) in &shown {
            stdout = stdout.replace(path.as_str(), name);
            stderr = stderr.replace(path.as_str(), name);
        }
        text.push_str(&format!(
            "=== {}stapel {} ===\nexit: {}\n--- stdout ---\n{stdout}--- stderr ---\n{stderr}\n",
            if *dir == repo.path() { "[repo] " } else { "" },
            args.join(" "),
            out.status.code().map_or("signal".to_string(), |c| c.to_string()),
        ));
    }
    let golden = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/wrong_calls_of_every_command.txt"),
    )
    .unwrap_or_default();
    assert_eq!(text, golden, "actual:\n{text}");
    // Nothing was written outside the stapel repository that `init` made.
    assert_eq!(std::fs::read_dir(bare.path()).unwrap().count(), 0);
    assert_eq!(std::fs::read_dir(repo.path()).unwrap().count(), before);
    assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), home_before);
}
