//! STP-1 AC-3: the starter `stapel.toml` written by `init` is readable by the core.

use stapel_core::config::{Config, default_toml, starter_toml};

#[test]
fn default_config_roundtrips() {
    let text = default_toml("ABC");
    let config = Config::parse(&text).expect("starter config parses");
    assert_eq!(config.tickets.key, "ABC-{n}");

    let again = Config::parse(&config.to_toml()).expect("serialized config parses");
    assert_eq!(again, config);
}

#[test]
fn default_config_has_roles_and_sections() {
    let config = Config::parse(&default_toml("STP")).unwrap();

    let sections: Vec<&str> = config.sections.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        sections,
        [
            "description",
            "spec",
            "design",
            "proof",
            "plan",
            "review",
            "summary"
        ]
    );

    let roles: Vec<&str> = config.models.keys().map(String::as_str).collect();
    let mut expected = [
        "author", "builder", "reviewer", "external", "drift", "cheap",
    ];
    expected.sort();
    assert_eq!(roles, expected);

    let external = &config.models["external"];
    assert_eq!(external.model, "claude-opus-5-5");
    assert!(!external.required);
    assert!(config.models["builder"].required);
    assert_eq!(config.models["author"].model, "claude-opus-5-5");

    for path in [".stapel/", "docs/"] {
        assert!(
            config.guard.always_writable.iter().any(|p| p == path),
            "{path} must be always writable"
        );
    }
}

#[test]
fn config_rejects_missing_ticket_key() {
    let text = default_toml("ABC").replace("key = \"ABC-{n}\"", "");
    let err = Config::parse(&text).unwrap_err();
    assert!(err.to_string().contains("key"), "{err}");
}

// E-8: an always_writable entry that would cover the whole repository or leave it is refused.
#[test]
fn config_rejects_bad_always_writable() {
    for bad in ["", "/", "/etc/", "../x/", "docs/../", "./"] {
        let text = default_toml("ABC").replace(
            "always_writable = [\".stapel/\", \"docs/\"]",
            &format!("always_writable = [\".stapel/\", {bad:?}]"),
        );
        let err = Config::parse(&text).expect_err(bad);
        assert!(
            err.to_string().contains("always_writable"),
            "{bad:?}: {err}"
        );
    }
}

// STP-2 AC-13: sections, dependencies, the key pattern and build.requires are validated.
#[test]
fn rejects_bad_sections() {
    let base = default_toml("ABC");
    let cases: [(&str, String); 9] = [
        (
            "duplicate",
            base.replace("id = \"design\"", "id = \"SPEC\""),
        ),
        (
            "duplicate",
            base.replace("title = \"Design\"", "title = \"spec\""),
        ),
        (
            "Description",
            base.replace("title = \"Design\"", "title = \"Description\""),
        ),
        (
            "depends_on",
            base.replace("depends_on = [\"spec\"]", "depends_on = [\"nope\"]"),
        ),
        (
            "depends_on",
            base.replace("depends_on = [\"spec\"]", "depends_on = [\"design\"]"),
        ),
        ("{n}", base.replace("key = \"ABC-{n}\"", "key = \"ABC\"")),
        (
            "build.requires",
            base.replace(
                "requires = [\"description\", \"spec\", \"design\", \"proof\"]",
                "requires = []",
            ),
        ),
        (
            "build.requires",
            base.replace(
                "requires = [\"description\", \"spec\", \"design\", \"proof\"]",
                "requires = [\"nope\"]",
            ),
        ),
        (
            "build.requires",
            base.replace(
                "requires = [\"description\", \"spec\", \"design\", \"proof\"]",
                "requires = [\"review\"]",
            ),
        ),
    ];
    for (word, text) in cases {
        assert_ne!(text, base, "case for {word} did not change the config");
        let err = Config::parse(&text).expect_err(word);
        assert!(err.contains(word), "{word}: {err}");
    }
    // STP-25 AC-1: the title Description is accepted for the id description only.
    let config = Config::parse(&base).unwrap();
    assert!(config.section("description").is_some());
}

// STP-2 AC-13: without a [build] table the permit needs spec, design and proof.
#[test]
fn build_requires_defaults() {
    let base = default_toml("ABC");
    let start = base
        .find("[build]")
        .expect("starter config has a [build] table");
    let end = base[start..]
        .find("\n\n")
        .map(|i| start + i)
        .unwrap_or(base.len());
    let without = format!("{}{}", &base[..start], &base[end..]);
    let config = Config::parse(&without).unwrap();
    assert_eq!(config.build.requires, ["spec", "design", "proof"]);
    assert_eq!(
        Config::parse(&base).unwrap().build.requires,
        ["description", "spec", "design", "proof"]
    );
}

/// STP-4 AC-7: `[check]` has one runner, a bounded time limit and no other keys.
#[test]
fn check_section_is_validated() {
    let base = default_toml("ABC");
    assert!(Config::parse(&base).unwrap().check.is_none());

    let with = |body: &str| Config::parse(&format!("{base}\n[check]\n{body}\n"));
    let check = with("runner = \"cargo\"").unwrap().check.unwrap();
    assert_eq!(check.runner, "cargo");
    assert_eq!(check.timeout_secs, 3600);
    assert_eq!(with("").unwrap().check.unwrap().runner, "cargo");
    for ok in ["10", "86400"] {
        let c = with(&format!("timeout_secs = {ok}"))
            .unwrap()
            .check
            .unwrap();
        assert_eq!(c.timeout_secs.to_string(), ok);
    }
    for bad in [
        "runner = \"npm\"",
        "timeout_secs = 9",
        "timeout_secs = 86401",
        "timeout_secs = 0",
        "timeout_secs = -1",
        "timeout_secs = \"900\"",
        "timeout_secs = 1.5",
        "command = \"cargo test\"",
    ] {
        assert!(with(bad).is_err(), "{bad} was accepted");
    }

    let cargo = starter_toml("ABC", true);
    assert_eq!(
        Config::parse(&cargo).unwrap().check.unwrap().runner,
        "cargo"
    );
    let other = starter_toml("ABC", false);
    assert!(Config::parse(&other).unwrap().check.is_none());
    assert!(other.lines().any(|l| l.starts_with("# [check]")), "{other}");
}

/// STP-6 AC-10: `[check] cargo` is an absolute path to an executable regular file outside the
/// repository folder (links resolved); a bad value fails the load and names the key.
#[test]
fn check_cargo_key_is_validated() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let repo = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let root = repo.path().canonicalize().unwrap();
    let out = outside.path().canonicalize().unwrap();
    let make = |path: &std::path::Path, mode: u32| {
        std::fs::write(path, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    make(&out.join("cargo"), 0o755);
    make(&out.join("plain"), 0o644);
    make(&root.join("cargo"), 0o755);
    std::fs::create_dir(out.join("folder")).unwrap();
    symlink(root.join("cargo"), out.join("link-into-repo")).unwrap();
    symlink(out.join("cargo"), out.join("link-ok")).unwrap();

    let base = default_toml("ABC");
    let load = |value: &str| {
        let value = value.replace('\\', "\\\\").replace('"', "\\\"");
        Config::parse_at(&format!("{base}\n[check]\ncargo = \"{value}\"\n"), &root)
    };
    let path = |p: std::path::PathBuf| p.to_string_lossy().into_owned();

    for ok in [path(out.join("cargo")), path(out.join("link-ok"))] {
        let config = load(&ok).unwrap_or_else(|e| panic!("{ok} was refused: {e}"));
        assert_eq!(config.check.unwrap().cargo.as_deref(), Some(ok.as_str()));
    }
    // Without the key nothing changes.
    let none = Config::parse_at(&format!("{base}\n[check]\n"), &root).unwrap();
    assert_eq!(none.check.unwrap().cargo, None);

    for bad in [
        "cargo".to_string(),
        "./cargo".to_string(),
        "~/cargo".to_string(),
        String::new(),
        path(out.join("missing")),
        path(out.join("folder")),
        path(out.join("plain")),
        path(root.join("cargo")),
        path(out.join("link-into-repo")),
        path(
            root.join("..")
                .join(root.file_name().unwrap())
                .join("cargo"),
        ),
    ] {
        let e = load(&bad).expect_err(&format!("{bad:?} was accepted"));
        assert!(e.contains("check.cargo"), "{bad:?}: {e}");
    }
}

// STP-26 AC-3: a `[roles]` key or value of 1 to 64 bytes without control characters is accepted.
#[test]
fn rejects_bad_roles() {
    let base = default_toml("STP");
    // The starter file has the `[roles]` table (AC-12); the rows under test join its rows.
    let parse =
        |rows: &str| Config::parse(&base.replace("[roles]\n", &format!("[roles]\n{rows}\n")));
    let long = "k".repeat(65);
    for rows in [
        "\"\" = \"x\"".to_string(),
        "a = \"\"".to_string(),
        format!("\"{long}\" = \"x\""),
        "a = \"x\\ty\"".to_string(),
    ] {
        let e = parse(&rows).expect_err(&format!("{rows:?} was accepted"));
        assert!(
            e.contains("must be 1 to 64 bytes without control characters") && e.contains("roles:"),
            "{rows:?}: {e}"
        );
    }
    let ok = "k".repeat(64);
    parse(&format!("\"{ok}\" = \"{ok}\"")).expect("64 bytes are accepted");
}

fn with_check(rows: &str) -> Result<Config, String> {
    Config::parse(&format!("{}\n[check]\n{rows}\n", default_toml("STP")))
}

// STP-28 AC-4: the junit `[check]` keys and their defaults; a cargo `[check]` reads as before.
#[test]
fn junit_check_keys() {
    let minimal =
        with_check("runner = \"junit\"\ncommand = \"npx jest {file}\"\nreport = \"junit.xml\"")
            .unwrap();
    let check = minimal.check.unwrap();
    assert_eq!(check.runner, "junit");
    assert_eq!(check.command.as_deref(), Some("npx jest {file}"));
    assert_eq!(check.report.as_deref(), Some("junit.xml"));
    assert_eq!(check.timeout_secs, 3600);
    assert_eq!(
        check.tests.as_deref().unwrap(),
        ["**/*.test.*", "**/*.spec.*", "**/__tests__/**"]
    );
    assert_eq!(
        check.inputs.as_deref().unwrap(),
        [
            "**/package.json",
            "**/package-lock.json",
            "**/yarn.lock",
            "**/pnpm-lock.yaml",
            "**/jest.config.*",
            "**/tsconfig*.json",
            "**/babel.config.*",
            "**/.babelrc",
            "**/.swcrc",
            "**/jest.setup.*",
        ]
    );

    let full = with_check(
        "runner = \"junit\"\ncommand = \"jest {file}\"\nreport = \"out/r.xml\"\ntimeout_secs = 60\n\
         tests = [\"t/**\"]\ninputs = []",
    )
    .unwrap()
    .check
    .unwrap();
    assert_eq!(full.timeout_secs, 60);
    assert_eq!(full.tests.as_deref().unwrap(), ["t/**"]);
    assert_eq!(full.inputs.as_deref().unwrap(), &[] as &[String]);

    let cargo = with_check("runner = \"cargo\"\ntimeout_secs = 900")
        .unwrap()
        .check
        .unwrap();
    assert_eq!(
        (&cargo.command, &cargo.report, &cargo.tests, &cargo.inputs),
        (&None, &None, &None, &None)
    );
}

// STP-28 AC-5: a bad junit `[check]` fails the load with a message that names the key.
#[test]
fn rejects_bad_junit_keys() {
    let junit = |extra: &str| {
        let mut rows = String::from("runner = \"junit\"\n");
        for key in ["command", "report"] {
            if !extra.contains(&format!("{key} =")) {
                let v = if key == "command" {
                    "jest {file}"
                } else {
                    "r.xml"
                };
                rows.push_str(&format!("{key} = \"{v}\"\n"));
            }
        }
        with_check(&format!("{rows}{extra}"))
    };
    junit("").expect("the base case loads");

    for (extra, key) in [
        ("command = \"jest\"", "check.command"),
        ("command = \"jest {file} {file}\"", "check.command"),
        ("command = \"jest x{file}\"", "check.command"),
        ("command = \"jest {file}y\"", "check.command"),
        ("command = \"jest --x={file}\"", "check.command"),
        (
            "command = \"jest --testPathPattern {file}\"",
            "check.command",
        ),
        ("report = \"\"", "check.report"),
        ("report = \"/x\"", "check.report"),
        ("report = \"../x\"", "check.report"),
        ("tests = []", "check.tests"),
        ("tests = [\"a/../b\"]", "check.tests"),
        ("tests = [\"\"]", "check.tests"),
        ("tests = [\"/a\"]", "check.tests"),
        ("tests = [\"{a,b}\"]", "check.tests"),
        ("tests = [\"[ab]\"]", "check.tests"),
        ("tests = [\"!x\"]", "check.tests"),
        ("tests = [\"a\\\\b\"]", "check.tests"),
        ("inputs = [\"a/../b\"]", "check.inputs"),
        ("inputs = [\"x}\"]", "check.inputs"),
        ("cargo = \"/usr/bin/cargo\"", "check.cargo"),
    ] {
        let e = junit(extra).expect_err(&format!("{extra} was accepted"));
        assert!(e.contains(key), "{extra}: {e}");
    }
    let e = junit("command = \"jest --testPathPattern {file}\"").unwrap_err();
    assert!(e.contains("right after the program"), "{e}");

    for rows in [
        "runner = \"cargo\"\ncommand = \"jest {file}\"",
        "runner = \"cargo\"\nreport = \"r.xml\"",
        "runner = \"cargo\"\ntests = [\"a\"]",
        "runner = \"cargo\"\ninputs = [\"a\"]",
        "runner = \"cargo\"\ncargo = \"/usr/bin/cargo\"\ncommand = \"x {file}\"",
        "command = \"jest {file}\"",
    ] {
        let e = with_check(rows).expect_err(&format!("{rows:?} was accepted"));
        assert!(
            [
                "check.command",
                "check.report",
                "check.tests",
                "check.inputs"
            ]
            .iter()
            .any(|k| e.contains(k)),
            "{rows:?}: {e}"
        );
    }
    let e = with_check("runner = \"junit\"\ncommand = \"jest {file}\"\nreport = \"r.xml\"\ncargo = \"/usr/bin/cargo\"")
        .unwrap_err();
    assert!(e.contains("check.cargo"), "{e}");
    let e = with_check("runner = \"jest\"").unwrap_err();
    assert!(e.contains("check.runner"), "{e}");
    // The junit runner needs both keys.
    assert!(
        with_check("runner = \"junit\"\ncommand = \"jest {file}\"")
            .unwrap_err()
            .contains("check.report")
    );
    assert!(
        with_check("runner = \"junit\"\nreport = \"r.xml\"")
            .unwrap_err()
            .contains("check.command")
    );
}

// STP-28 AC-5: a `command` with no program before `{file}` is refused, naming `command`.
#[test]
fn rejects_command_without_program() {
    for command in ["{file}", " {file}"] {
        let e = with_check(&format!(
            "runner = \"junit\"\ncommand = \"{command}\"\nreport = \"r.xml\""
        ))
        .expect_err(&format!("{command:?} was accepted"));
        assert!(e.contains("check.command"), "{command:?}: {e}");
    }
}

// STP-28 AC-6: the glob matcher.
#[test]
fn globs_match_paths() {
    use stapel_core::config::glob_matches as m;
    assert!(m("**/package.json", "package.json"));
    assert!(m("**/package.json", "a/b/package.json"));
    assert!(!m("**/package.json", "a/xpackage.json"));
    assert!(!m("*.ts", "a/b.ts"));
    assert!(m("*.ts", "b.ts"));
    assert!(m("**/*.test.*", "a/b.test.ts"));
    assert!(m("**/__tests__/**", "__tests__/a.ts"));
    assert!(m("**/__tests__/**", "x/__tests__/y/z.json"));
    assert!(!m("**/__tests__/**", "x/__tests__"));
    assert!(!m("a/**", "a"));
    assert!(m("a/**", "a/b"));
    assert!(m("a/**", "a/b/c/d"));
    assert!(m("a/**/b", "a/b"));
    assert!(m("a/**/b", "a/x/y/b"));
    assert!(!m("a/**/b", "a/xb"));
    assert!(m("a?c", "abc"));
    assert!(!m("a?c", "a/c"));
    assert!(!m("a*c", "a/c"));
    assert!(m("tsconfig*.json", "tsconfig.json"));
    assert!(m("tsconfig*.json", "tsconfig.build.json"));
}

/// STP-31 AC-4: `[repository] history` is `local` or `shared`; anything else names the key.
#[test]
fn repository_history_key() {
    use stapel_core::config::History;

    let base = default_toml("ABC");
    let with = |table: &str| format!("{base}\n{table}\n");

    let absent = Config::parse(&base).expect("no [repository] parses");
    assert_eq!(absent.repository, None);

    let local = Config::parse(&with("[repository]\nhistory = \"local\"")).unwrap();
    assert_eq!(local.repository.unwrap().history, History::Local);
    let shared = Config::parse(&with("[repository]\nhistory = \"shared\"")).unwrap();
    assert_eq!(shared.repository.unwrap().history, History::Shared);

    for bad in ["\"Local\"", "\"\"", "1"] {
        let err = Config::parse(&with(&format!("[repository]\nhistory = {bad}")))
            .expect_err("a bad history value is refused");
        assert!(err.contains("history"), "{bad}: {err}");
    }
    let err = Config::parse(&with("[repository]\nhistory = \"local\"\nmode = \"x\""))
        .expect_err("an extra key is refused");
    assert!(err.contains("mode"), "{err}");
}

// STP-85 AC-1: the whole text of each refusal of a `[check]` key, for both runners.
#[test]
fn messages_of_the_runner_keys() {
    let junit = "runner = \"junit\"\ncommand = \"jest {file}\"\nreport = \"r.xml\"";
    for (rows, message) in [
        (
            "runner = \"jest\"".to_string(),
            "check.runner \"jest\" is not supported: use cargo or junit",
        ),
        (
            "runner = \"cargo\"\ntimeout_secs = 9".to_string(),
            "check.timeout_secs 9 is out of range: use 10 to 86400 seconds",
        ),
        (
            "runner = \"cargo\"\ncommand = \"jest {file}\"".to_string(),
            "check.command is a junit key: set runner = \"junit\" or remove it",
        ),
        (
            "runner = \"cargo\"\nreport = \"r.xml\"".to_string(),
            "check.report is a junit key: set runner = \"junit\" or remove it",
        ),
        (
            "runner = \"cargo\"\ntests = [\"a\"]".to_string(),
            "check.tests is a junit key: set runner = \"junit\" or remove it",
        ),
        (
            "runner = \"cargo\"\ninputs = [\"a\"]".to_string(),
            "check.inputs is a junit key: set runner = \"junit\" or remove it",
        ),
        (
            "command = \"jest {file}\"".to_string(),
            "check.command is a junit key: set runner = \"junit\" or remove it",
        ),
        (
            "runner = \"junit\"\nreport = \"r.xml\"".to_string(),
            "check.command is needed for the junit runner",
        ),
        (
            "runner = \"junit\"\ncommand = \"jest {file}\"".to_string(),
            "check.report is needed for the junit runner",
        ),
        (
            format!("{junit}\ncargo = \"/usr/bin/cargo\""),
            "check.cargo belongs to the cargo runner: remove it for junit",
        ),
        (
            "runner = \"junit\"\ncommand = \"jest\"\nreport = \"r.xml\"".to_string(),
            "check.command \"jest\" has no word {file}",
        ),
        (
            "runner = \"junit\"\ncommand = \"jest {file} {file}\"\nreport = \"r.xml\"".to_string(),
            "check.command \"jest {file} {file}\" holds {file} twice",
        ),
        (
            "runner = \"junit\"\ncommand = \"jest --x {file}\"\nreport = \"r.xml\"".to_string(),
            "check.command \"jest --x {file}\" puts {file} after a word that starts with -: put {file} right after the program",
        ),
        (
            "runner = \"junit\"\ncommand = \"{file}\"\nreport = \"r.xml\"".to_string(),
            "check.command \"{file}\" has no program before {file}",
        ),
        (
            "runner = \"junit\"\ncommand = \"jest {file}\"\nreport = \"/x\"".to_string(),
            "check.report \"/x\" is absolute: use a path relative to the check copy",
        ),
        (
            "runner = \"junit\"\ncommand = \"jest {file}\"\nreport = \"\"".to_string(),
            "check.report \"\" is empty",
        ),
        (
            format!("{junit}\ntests = []"),
            "check.tests is empty: name at least one glob",
        ),
        (
            format!("{junit}\ntests = [\"/a\"]"),
            "check.tests \"/a\" is absolute: use a path relative to the repository",
        ),
        (
            format!("{junit}\ninputs = [\"a/../b\"]"),
            "check.inputs \"a/../b\" holds ..",
        ),
    ] {
        let e = with_check(&rows).expect_err(&format!("{rows:?} was accepted"));
        assert_eq!(e, message, "{rows:?}");
    }
}

// STP-86 AC-8: when two sections have a fault, the message names the one that the checks reach first:
// `guard.always_writable`, then `editor`, `precise`, `ci`, `cargo`, `spec`, `review`, `process`,
// `guards`, `worktree`, `tickets`, `sections`, `build`, `roles`, `check`, and last `[check] cargo`
// against the disk. Every pair of faults gives the message of the earlier one; each fault alone gives
// its whole message; a wrong type in each section gives its whole message.
#[test]
fn first_fault_of_two() {
    struct Fault {
        name: &'static str,
        /// Text of the starter file that is replaced, once, by the new text.
        swaps: Vec<(&'static str, &'static str)>,
        /// A row that is added to the table of this name at the end of the file.
        rows: Vec<(&'static str, &'static str)>,
        message: &'static str,
    }

    fn fault(
        name: &'static str,
        swaps: &[(&'static str, &'static str)],
        rows: &[(&'static str, &'static str)],
        message: &'static str,
    ) -> Fault {
        Fault {
            name,
            swaps: swaps.to_vec(),
            rows: rows.to_vec(),
            message,
        }
    }

    /// The starter file of the prefix ABC with the faults put in.
    fn render(faults: &[&Fault]) -> String {
        let mut text = default_toml("ABC");
        let mut tables: Vec<(&str, Vec<&str>)> = Vec::new();
        for f in faults {
            for (from, to) in &f.swaps {
                assert!(text.contains(from), "{}: the starter file has no `{from}`", f.name);
                text = text.replacen(from, to, 1);
            }
            for (table, row) in &f.rows {
                match tables.iter_mut().find(|(t, _)| t == table) {
                    Some((_, rows)) => rows.push(row),
                    None => tables.push((table, vec![row])),
                }
            }
        }
        for (table, rows) in tables {
            text.push_str(&format!("\n[{table}]\n{}\n", rows.join("\n")));
        }
        text
    }

    let root = std::path::Path::new("/");
    let load = |faults: &[&Fault]| Config::parse_at(&render(faults), root).expect_err("a fault was accepted");

    // The faults in the order of the checks; the last one lives on the disk, not in the text.
    let order = [
        fault(
            "guard.always_writable",
            &[("always_writable = [\".stapel/\", \"docs/\"]", "always_writable = [\".stapel/\", \"/etc/\"]")],
            &[],
            "guard.always_writable: \"/etc/\" is not valid: use a relative path inside the repository without . and .., e.g. docs/",
        ),
        fault(
            "editor",
            &[],
            &[("editor", "open = \"zed\"")],
            "editor.open must be a command with {path} in an argument",
        ),
        fault(
            "precise",
            &[],
            &[("precise", "cobol = \"x\"")],
            "precise.cobol is not a language: use rust or typescript",
        ),
        fault(
            "ci",
            &[],
            &[("ci", "install = \"\"")],
            "ci.install must be a non-empty command on one line",
        ),
        fault(
            "cargo",
            &[],
            &[("cargo", "slots = 0")],
            "cargo.slots must be a whole number from 1 to 16",
        ),
        fault(
            "spec",
            &[],
            &[("spec", "dir = \"/abs\"")],
            "spec.dir must be a relative folder inside the repository",
        ),
        fault(
            "review",
            &[],
            &[("review", "radius_lines = 20000")],
            "review.radius_lines must be a whole number from 0 to 10000",
        ),
        fault(
            "process",
            &[],
            &[("process", "dialogs = \"x\"")],
            "process.dialogs must be all, close or spec: x",
        ),
        fault(
            "guards",
            &[],
            &[("guards", "dir = \"src\"")],
            "guards.dir src is a folder that agents write: name a folder of its own, such as guards",
        ),
        fault(
            "worktree",
            &[],
            &[("worktree", "setup = \" \"")],
            "worktree.setup is empty: name a shell command",
        ),
        fault(
            "tickets",
            &[("key = \"ABC-{n}\"", "key = \"ABC\"")],
            &[],
            "tickets.key \"ABC\" has no {n} for the ticket number",
        ),
        fault(
            "sections",
            &[("id = \"design\"", "id = \"SPEC\"")],
            &[],
            "sections: duplicate id \"SPEC\"",
        ),
        fault(
            "build",
            &[(
                "requires = [\"description\", \"spec\", \"design\", \"proof\"]",
                "requires = []",
            )],
            &[],
            "build.requires is empty: name the sections the build needs",
        ),
        fault(
            "roles",
            &[("[roles]\n", "[roles]\n\"\" = \"x\"\n")],
            &[],
            "roles:  must be 1 to 64 bytes without control characters",
        ),
        fault(
            "check",
            &[],
            &[("check", "level = \"fast\"")],
            "check.level must be steps, head or full: fast",
        ),
        fault(
            "check.cargo on the disk",
            &[],
            &[("check", "cargo = \"relative\"")],
            "check.cargo \"relative\" is not an absolute path",
        ),
    ];

    let mut bad: Vec<String> = Vec::new();
    for f in &order {
        let got = load(&[f]);
        if got != f.message {
            bad.push(format!("{} alone: got `{got}`, want `{}`", f.name, f.message));
        }
    }
    for (i, first) in order.iter().enumerate() {
        for second in &order[i + 1..] {
            let got = load(&[second, first]);
            if got != first.message {
                bad.push(format!(
                    "{} with {}: got `{got}`, want `{}`",
                    first.name, second.name, first.message
                ));
            }
            let got = load(&[first, second]);
            if got != first.message {
                bad.push(format!(
                    "{} then {}: got `{got}`, want `{}`",
                    first.name, second.name, first.message
                ));
            }
        }
    }

    // A wrong type in each section: the whole message of today.
    let kinds = [
        fault(
            "tickets",
            &[("key = \"ABC-{n}\"", "key = 5")],
            &[],
            "TOML parse error at line 5, column 7\n  |\n5 | key = 5\n  |       ^\ninvalid type: integer `5`, expected a string\n",
        ),
        fault(
            "sections",
            &[("[[sections]]\nid = \"description\"", "[[sections]]\nid = 5")],
            &[],
            "TOML parse error at line 10, column 6\n   |\n10 | id = 5\n   |      ^\ninvalid type: integer `5`, expected a string\n",
        ),
        fault(
            "models",
            &[("author   = { provider = \"claude-code\", model = \"claude-opus-5-5\" }", "author = 5")],
            &[],
            "TOML parse error at line 49, column 10\n   |\n49 | author = 5\n   |          ^\ninvalid type: integer `5`, expected struct ModelBinding\n",
        ),
        fault(
            "guard",
            &[("always_writable = [\".stapel/\", \"docs/\"]", "always_writable = \".stapel/\"")],
            &[],
            "TOML parse error at line 71, column 19\n   |\n71 | always_writable = \".stapel/\"\n   |                   ^^^^^^^^^^\ninvalid type: string \".stapel/\", expected a sequence\n",
        ),
        fault(
            "build",
            &[(
                "requires = [\"description\", \"spec\", \"design\", \"proof\"]",
                "requires = \"spec\"",
            )],
            &[],
            "TOML parse error at line 67, column 12\n   |\n67 | requires = \"spec\"\n   |            ^^^^^^\ninvalid type: string \"spec\", expected a sequence\n",
        ),
        fault(
            "roles",
            &[("stapel-drift = \"drift\"", "stapel-drift = 5")],
            &[],
            "TOML parse error at line 60, column 16\n   |\n60 | stapel-drift = 5\n   |                ^\ninvalid type: integer `5`, expected a string\n",
        ),
        fault(
            "check",
            &[],
            &[("check", "timeout_secs = \"900\"")],
            "TOML parse error at line 74, column 16\n   |\n74 | timeout_secs = \"900\"\n   |                ^^^^^\ninvalid type: string \"900\", expected u64\n",
        ),
        fault(
            "repository",
            &[],
            &[("repository", "history = 5")],
            "TOML parse error at line 74, column 11\n   |\n74 | history = 5\n   |           ^\nwanted string or table\n",
        ),
        fault(
            "process",
            &[],
            &[("process", "dialogs = 5")],
            "TOML parse error at line 74, column 11\n   |\n74 | dialogs = 5\n   |           ^\ninvalid type: integer `5`, expected a string\n",
        ),
        fault(
            "worktree",
            &[],
            &[("worktree", "setup = 5")],
            "TOML parse error at line 74, column 9\n   |\n74 | setup = 5\n   |         ^\ninvalid type: integer `5`, expected a string\n",
        ),
        fault(
            "review",
            &[],
            &[("review", "radius_lines = \"x\"")],
            "review.radius_lines must be a whole number from 0 to 10000",
        ),
        fault(
            "guards",
            &[],
            &[("guards", "dir = 5")],
            "TOML parse error at line 74, column 7\n   |\n74 | dir = 5\n   |       ^\ninvalid type: integer `5`, expected a string\n",
        ),
        fault(
            "cargo",
            &[],
            &[("cargo", "slots = \"x\"")],
            "cargo.slots must be a whole number from 1 to 16",
        ),
        fault(
            "pyramid",
            &[("# The stapel process", "pyramid = 5\n# The stapel process")],
            &[],
            "TOML parse error at line 1, column 11\n  |\n1 | pyramid = 5\n  |           ^\ninvalid type: integer `5`, expected struct Pyramid\n",
        ),
        fault(
            "editor",
            &[],
            &[("editor", "open = 5")],
            "editor.open must be a command with {path} in an argument",
        ),
        fault(
            "precise",
            &[],
            &[("precise", "rust = 5")],
            "precise.rust must be a string",
        ),
        fault(
            "spec",
            &[],
            &[("spec", "dir = 5")],
            "spec.dir must be a relative folder inside the repository",
        ),
        fault(
            "ci",
            &[],
            &[("ci", "install = 5")],
            "ci.install must be a non-empty command on one line",
        ),
        fault(
            "ci check_install",
            &[],
            &[("ci", "install = \"sh i.sh\"\ncheck_install = 5")],
            "ci.check_install must be a non-empty command on one line",
        ),
    ];
    for f in &kinds {
        let got = load(&[f]);
        if got != f.message {
            bad.push(format!("type {}: got `{got}`", f.name));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

// STP-86 AC-8: the starter text for a repository with cargo and for one without it, whole, and the
// plain default text, are as today.
#[test]
fn starter_text() {
    let golden = |name: &str| {
        std::fs::read_to_string(format!(
            "{}/tests/golden/{name}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap()
    };
    let cargo = starter_toml("ABC", true);
    assert_eq!(cargo, golden("starter_cargo.txt"), "actual:\n{cargo}");
    let other = starter_toml("ABC", false);
    assert_eq!(other, golden("starter_no_cargo.txt"), "actual:\n{other}");

    // The default text is the start of both; the prefix is put in each place of the key.
    let plain = default_toml("ABC");
    assert!(cargo.starts_with(&plain) && other.starts_with(&plain));
    assert!(plain.contains("key = \"ABC-{n}\"") && !plain.contains("@PREFIX@"));
    assert_eq!(default_toml("QX"), plain.replace("ABC-{n}", "QX-{n}"));

    // Each starter text loads; the one with cargo has the `[check]`, the other has none.
    let config = Config::parse(&cargo).unwrap();
    let check = config.check.unwrap();
    assert_eq!((check.runner.as_str(), check.timeout_secs), ("cargo", 3600));
    assert_eq!(config.process.unwrap().dialogs, "spec");
    assert_eq!(config.spec.and_then(|s| s.dir).unwrap().as_str(), Some("docs/spec"));
    let config = Config::parse(&other).unwrap();
    assert!(config.check.is_none());
    assert_eq!(config.process.unwrap().dialogs, "spec");
}
