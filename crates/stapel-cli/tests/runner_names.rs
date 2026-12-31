//! STP-85 AC-9: the rules of a runner stand in the runner modules; other source files name no runner.
//!
//! A line of `crates/*/src` outside the runner modules and the test helpers of `crates/stapel-testkit`
//! must not hold the word junit (in any case) or the text `"cargo"` in its code, that is, outside a line
//! comment, unless it is on the list of allowed lines below.

use std::path::{Path, PathBuf};

/// An allowed line: the file, a text that the line holds, and the reason. Each entry allows exactly one
/// line; a second line with the same text in the same file is not allowed, and an entry that matches no
/// line fails the test.
struct Allowed {
    file: &'static str,
    text: &'static str,
    reason: &'static str,
}

const ALLOWED: &[Allowed] = &[
    // The module of the reader of the junit report; its callers name it through the runner modules.
    Allowed {
        file: "crates/stapel-core/src/lib.rs",
        text: "pub mod junit;",
        reason: "the mod line of the reader of the report",
    },
    // The text of a comment that `stapel init` writes into `stapel.toml`.
    Allowed {
        file: "crates/stapel-core/src/config/check.rs",
        text: "# runner = \\\"junit\\\"",
        reason: "the example text of a [check] block that init writes",
    },
    // The files that `stapel init` writes.
    Allowed {
        file: "crates/stapel-cli/src/init.rs",
        text: "\".stapel/config/test-kinds/junit.toml\",",
        reason: "the path of a file that init writes",
    },
    Allowed {
        file: "crates/stapel-cli/src/init.rs",
        text: "include_str!(\"../assets/config/test-kinds/junit.toml\").into(),",
        reason: "the content of a file that init writes",
    },
    Allowed {
        file: "crates/stapel-cli/src/init.rs",
        text: "include_str!(\"../assets/stapel-check-junit.yml\")",
        reason: "the content of a file that init writes",
    },
    // The field of the check record that holds the toolchain text of the default runner.
    Allowed {
        file: "crates/stapel-core/src/check_record.rs",
        text: "self.put(\"cargo\", json!(toolchain));",
        reason: "the name of a field of the check record",
    },
    // The lines that start or find the program cargo.
    Allowed {
        file: "crates/stapel-core/src/runner.rs",
        text: ".map(|p| p.join(\"cargo\"))",
        reason: "finds the program cargo on the path",
    },
    Allowed {
        file: "crates/stapel-core/src/runner.rs",
        text: "run_child(cmd, \"cargo\", timeout)",
        reason: "starts the program cargo",
    },
    Allowed {
        file: "crates/stapel-core/src/runner.rs",
        text: "run_child_watched(cmd, \"cargo\", timeout, Some(watch))",
        reason: "starts the program cargo",
    },
    Allowed {
        file: "crates/stapel-cli/src/cargo.rs",
        text: "Command::new(\"cargo\")",
        reason: "starts the program cargo for `stapel cargo`",
    },
    Allowed {
        file: "crates/stapel-cli/src/grammar.rs",
        text: "Command::new(\"cargo\")",
        reason: "starts the program cargo to build a grammar",
    },
    Allowed {
        file: "crates/stapel-core/src/guard.rs",
        text: "\"stapel\" => args.first().is_some_and(|a| a == \"cargo\") && cargo_runs(&args[1..]),",
        reason: "the guard reads a command line that starts the program cargo",
    },
    Allowed {
        file: "crates/stapel-core/src/guard.rs",
        text: "\"cargo\" => cargo_runs(args),",
        reason: "the guard reads a command line that starts the program cargo",
    },
    Allowed {
        file: "crates/stapel-core/src/guard.rs",
        text: "if name == \"cargo\" {",
        reason: "the guard reads a command line that starts the program cargo",
    },
    Allowed {
        file: "crates/stapel-core/src/guard.rs",
        text: "&& base_name(&args[i]) == \"cargo\"",
        reason: "the guard reads a command line that starts the program cargo",
    },
    Allowed {
        file: "crates/stapel-core/src/guard.rs",
        text: "Some(\"stapel\") if words.get(1).is_some_and(|w| w == \"cargo\")",
        reason: "the guard reads a command line that starts the program cargo",
    },
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The text of the line outside a line comment: `//` inside a string does not start a comment.
fn code_of(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut in_string = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if in_string {
            out.push(c);
            if c == '\\' && i + 1 < chars.len() {
                out.push(chars[i + 1]);
                i += 1;
            } else if c == '"' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
            out.push(c);
        } else if c == '/' && chars.get(i + 1) == Some(&'/') {
            break;
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

/// The files and lines that name a runner and are not allowed, and the allowed lines the files lack.
fn problems(files: &[(String, String)], allowed: &[Allowed]) -> Vec<String> {
    let mut used = vec![false; allowed.len()];
    let mut out = Vec::new();
    for (file, text) in files {
        for (n, line) in text.lines().enumerate() {
            let code = code_of(line);
            if !(code.to_lowercase().contains("junit") || code.contains("\"cargo\"")) {
                continue;
            }
            let hit = allowed
                .iter()
                .enumerate()
                .find(|(i, a)| !used[*i] && a.file == file && code.contains(a.text));
            match hit {
                Some((i, _)) => used[i] = true,
                None => out.push(format!("{file}:{}: {}", n + 1, line.trim())),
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

/// The files of `crates/*/src` outside the runner modules and the test helpers, by path from the top.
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
        let name = krate.file_name().to_string_lossy().into_owned();
        let src = krate.path().join("src");
        if name == "stapel-testkit" || !src.is_dir() {
            continue;
        }
        walk(&src, top, &mut out);
    }
    out.retain(|(rel, _)| {
        !rel.starts_with("crates/stapel-core/src/runners/")
            && !rel.starts_with("crates/stapel-cli/src/check_run/")
    });
    out
}

#[test]
fn only_runner_modules_name_junit() {
    let file = |text: &str| vec![("crates/x/src/a.rs".to_string(), text.to_string())];
    let none: &[Allowed] = &[];

    // Made-up files: a clean file and the comments are fine.
    assert!(problems(&file(""), none).is_empty());
    assert!(problems(&file("fn a() {}\nlet cargo = 1;\nlet s = \"cargo-x\";\n"), none).is_empty());
    assert!(problems(&file("// junit\n/// junit docs\nlet a = 1; // junit and \"cargo\"\n"), none).is_empty());

    // Junit in code, in a string, in another case, and after `//` inside a string.
    for text in [
        "let a = junit;",
        "let a = \"x junit y\";",
        "let a = Junit::new();",
        "const JUNIT: u8 = 1;",
        "let u = \"http://junit\";",
    ] {
        assert_eq!(problems(&file(text), none).len(), 1, "{text}");
    }
    // A branch on the text "cargo".
    assert_eq!(problems(&file("if r == \"cargo\" {"), none).len(), 1);
    // The message names the file and the line.
    let named = problems(&file("fn a() {}\nlet a = junit;\n"), none);
    assert_eq!(named, vec!["crates/x/src/a.rs:2: let a = junit;".to_string()]);

    // An allowed line passes; a second line of the same file does not; a gone line fails.
    let one = [Allowed { file: "crates/x/src/a.rs", text: "junit.toml", reason: "a file" }];
    assert!(problems(&file("let a = \"junit.toml\";"), &one).is_empty());
    assert_eq!(problems(&file("let a = \"junit.toml\";\nlet b = \"junit.toml\";"), &one).len(), 1);
    assert_eq!(problems(&file("let a = 1;"), &one).len(), 1);
    let other = vec![("crates/x/src/b.rs".to_string(), "let a = \"junit.toml\";".to_string())];
    assert_eq!(problems(&other, &one).len(), 2);

    // The source of this repository.
    let found = problems(&source(&root()), ALLOWED);
    assert!(
        found.is_empty(),
        "{} lines name a runner outside the runner modules:\n{}",
        found.len(),
        found.join("\n")
    );
}
