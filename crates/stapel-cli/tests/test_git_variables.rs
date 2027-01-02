//! STP-91 AC-1 and AC-2: the tests of this workspace start their programs without the `GIT_` variables
//! of the shell or the hook that started the tests (`no_variable_arrives`, `helpers_stay_in_their_folder`).
//! AC-3: every Starting test file has a Drop line (`every_file_has_the_drop`). AC-8: every `common`
//! module has the Drop line with the macro (`common_modules_have_the_drop`).
//!
//! A test starts its own test program again (`--exact`, its own name) with the variables
//! set and with the marker `STAPEL_TEST_PROBE`, whose value is a file. The second process sees the marker,
//! does the work of the probe and writes what it saw into that file; the first process judges. All
//! repositories are temporary.

mod common;

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const MARKER: &str = "STAPEL_TEST_PROBE";

/// The file named by the marker, when this process is the second one.
fn probe_file() -> Option<PathBuf> {
    std::env::var_os(MARKER).map(PathBuf::from)
}

/// Starts this test program again for the test `name` with `set` as extra variables; returns the
/// status, the text on stderr and the bytes that the probe wrote.
fn run_probe(name: &str, set: &[(&str, OsString)]) -> (bool, String, Vec<u8>) {
    let out_dir = tempfile::tempdir().unwrap();
    let file = out_dir.path().join("probe.out");
    let mut cmd = Command::new(stapel_testkit::test_binary_path());
    cmd.args(["--exact", name, "--test-threads=1"]);
    for (key, value) in set {
        cmd.env(key, value);
    }
    cmd.env(MARKER, &file);
    let out = cmd.output().unwrap();
    let written = std::fs::read(&file).unwrap_or_default();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned()
            + &String::from_utf8_lossy(&out.stdout),
        written,
    )
}

/// The names of the variables in the output of `env`.
fn names_in(env_output: &[u8]) -> Vec<String> {
    env_output
        .split(|b| *b == b'\n')
        .filter_map(|line| {
            let eq = line.iter().position(|b| *b == b'=')?;
            Some(String::from_utf8_lossy(&line[..eq]).into_owned())
        })
        .collect()
}

#[test]
fn no_variable_arrives() {
    if let Some(file) = probe_file() {
        // The second process: what a program that a test starts sees. The variable that the test sets
        // on the program itself must arrive.
        let out = Command::new("env")
            .env("GIT_SET_BY_THE_TEST", "1")
            .output()
            .unwrap();
        std::fs::write(file, out.stdout).unwrap();
        return;
    }
    let set: Vec<(&str, OsString)> = vec![
        ("GIT_DIR", "/nowhere/.git".into()),
        ("GIT_WORK_TREE", "/nowhere".into()),
        ("GIT_INDEX_FILE", "/nowhere/.git/index".into()),
        ("GIT_COMMON_DIR", "/nowhere/.git".into()),
        ("GIT_AUTHOR_NAME", "someone".into()),
        ("GIT_CONFIG_COUNT", "0".into()),
        ("GIT_EMPTY", "".into()),
        ("GIT_NOT_UTF8", OsString::from_vec(vec![b'a', 0xff, 0xfe])),
        ("GITX_A", "stays".into()),
    ];
    let (ok, text, written) = run_probe("no_variable_arrives", &set);
    assert!(ok, "the probe failed: {text}");
    let names = names_in(&written);
    let git: Vec<&String> = names
        .iter()
        .filter(|n| n.starts_with("GIT_") && n.as_str() != "GIT_SET_BY_THE_TEST")
        .collect();
    assert!(git.is_empty(), "GIT_ variables arrived: {git:?}");
    assert!(
        names.iter().any(|n| n == "GIT_SET_BY_THE_TEST"),
        "the variable that the test sets on the program did not arrive: {names:?}"
    );
    assert!(names.iter().any(|n| n == "PATH"), "PATH did not arrive");
    assert!(names.iter().any(|n| n == "GITX_A"), "GITX_A did not arrive");
}

/// Every file under `dir` with its bytes, the git folder included; a link is recorded by its target.
fn tree(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn walk(dir: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        entries.sort();
        for path in entries {
            let meta = std::fs::symlink_metadata(&path).unwrap();
            if meta.is_dir() {
                out.push((path.clone(), Vec::new()));
                walk(&path, out);
            } else if meta.file_type().is_symlink() {
                let target = std::fs::read_link(&path).unwrap();
                out.push((path, target.into_os_string().into_vec()));
            } else {
                let bytes = std::fs::read(&path).unwrap();
                out.push((path, bytes));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, &mut out);
    out
}

#[test]
fn helpers_stay_in_their_folder() {
    if probe_file().is_some() {
        // The second process: every shared helper works on the repository of its folder.
        let top = |dir: &Path| {
            common::git_in(dir, &["rev-parse", "--show-toplevel"])
                .trim()
                .to_string()
        };
        let same = |dir: &Path| {
            assert_eq!(
                std::fs::canonicalize(top(dir)).unwrap(),
                std::fs::canonicalize(dir).unwrap(),
                "git works on another repository than {}",
                dir.display()
            );
        };
        let repo = common::git_repo();
        let dir = repo.path();
        same(dir);
        common::git_config(dir, "user.email", "test-user@example.invalid");
        common::write(dir, "a.txt", "a\n");
        common::git_identity(dir, &["add", "-A"]);
        common::commit(dir, "one");
        common::write(dir, "b.txt", "b\n");
        common::commit_in(dir, "two");
        common::write(dir, "c.txt", "c\n");
        common::commit_dated(dir, "three");
        same(dir);
        let count = common::git_in(dir, &["rev-list", "--count", "HEAD"]);
        assert_eq!(count.trim(), "3", "the commits are not in the repository of the folder");
        let init = tempfile::tempdir().unwrap();
        common::git_in(init.path(), &["init", "-q"]);
        common::stapel(init.path())
            .args(["init", "--prefix", "ABC"])
            .assert()
            .success();
        assert!(
            init.path().join(".stapel").is_dir(),
            "stapel init worked on another folder"
        );
        return;
    }
    let other = common::git_repo();
    let dir = other.path();
    common::write(dir, "kept.txt", "kept\n");
    common::commit(dir, "first");
    let git_dir = dir.join(".git");
    let set: Vec<(&str, OsString)> = vec![
        ("GIT_DIR", git_dir.clone().into_os_string()),
        ("GIT_WORK_TREE", dir.to_path_buf().into_os_string()),
        ("GIT_INDEX_FILE", git_dir.join("index").into_os_string()),
        ("GIT_COMMON_DIR", git_dir.into_os_string()),
    ];
    let before = tree(dir);
    let (ok, text, _) = run_probe("helpers_stay_in_their_folder", &set);
    let after = tree(dir);
    assert!(ok, "the probe failed: {text}");
    assert!(
        before == after,
        "a file of the other repository changed: {:?}",
        before
            .iter()
            .filter(|f| !after.contains(f))
            .map(|f| &f.0)
            .chain(after.iter().filter(|f| !before.contains(f)).map(|f| &f.0))
            .collect::<Vec<_>>()
    );
}

// AC-3: a Starting test file has a Drop line, and no folder `crates/*/tests/*/` holds a `main.rs`.
#[test]
fn every_file_has_the_drop() {
    /// Whether the text of a file starts programs (a Starting test file).
    fn starts_programs(text: &str) -> bool {
        ["Command", "assert_cmd", "cargo_bin", "git::"]
            .iter()
            .any(|needle| text.contains(needle))
    }
    /// Whether the text has a Drop line, judged on the tokens of `helper_text`: the item `mod common;` or
    /// the macro item, with nothing, `;`, `}` or an inner attribute right before it.
    fn has_drop_line(text: &str) -> bool {
        let joined = stapel_core::rust_tests::helper_text(text);
        let v: Vec<&str> = joined.split(' ').collect();
        let items: [&[&str]; 2] = [
            &["mod", "common", ";"],
            &["stapel_testkit", ":", ":", "drop_git_variables", "!", "(", ")", ";"],
        ];
        (0..v.len()).any(|i| {
            if !items.iter().any(|item| v[i..].starts_with(item)) {
                return false;
            }
            match i.checked_sub(1).map(|p| v[p]) {
                None | Some(";") | Some("}") => true,
                Some("]") => {
                    // Walk back to the `[` that opens this attribute; it is inner when `# !` stands before.
                    let mut depth = 0;
                    let mut k = i - 1;
                    loop {
                        match v[k] {
                            "]" => depth += 1,
                            "[" => depth -= 1,
                            _ => {}
                        }
                        if depth == 0 || k == 0 {
                            break;
                        }
                        k -= 1;
                    }
                    k >= 2 && v[k - 1] == "!" && v[k - 2] == "#"
                }
                _ => false,
            }
        })
    }
    /// The verdict on one text: `None` when it is fine, else the reason.
    fn verdict(text: &str) -> Option<&'static str> {
        if starts_programs(text) && !has_drop_line(text) {
            Some("starts programs and has no Drop line")
        } else {
            None
        }
    }
    // The samples: (name, text, whether the verdict is a failure).
    let samples: [(&str, &str, bool); 17] = [
        (
            "line comment between",
            "use std::process::Command;\n#[cfg(any())]\n// note\nmod common;\n",
            true,
        ),
        (
            "cfg over several lines",
            "use std::process::Command;\n#[cfg(any(\n    unix,\n    windows\n))]\nmod common;\n",
            true,
        ),
        ("in a block comment", "use std::process::Command;\n/* mod common; */\n", true),
        ("in a string", "use std::process::Command;\nconst S: &str = \"mod common;\";\n", true),
        ("first in a block", "use std::process::Command;\nfn f() { mod common; }\n", true),
        (
            "after an inner attribute",
            "use std::process::Command;\n#![allow(dead_code)]\nmod common;\n",
            false,
        ),
        (
            "grouped import",
            "use std::process::{Command, Stdio};\nfn f() {}\n",
            true,
        ),
        (
            "first item",
            "mod common;\nuse std::process::Command;\n",
            false,
        ),
        ("module line", "use std::process::Command;\nmod common;\nfn f() {}\n", false),
        (
            "macro line",
            "use std::process::Command;\nstapel_testkit::drop_git_variables!();\n",
            false,
        ),
        ("neither", "use std::process::Command;\nfn f() {}\n", true),
        ("no program", "fn f() {}\n", false),
        ("in a comment", "use std::process::Command;\n// mod common;\n", true),
        ("in a doc comment", "use std::process::Command;\n//! mod common;\n", true),
        (
            "under cfg",
            "use std::process::Command;\n#[cfg(any())]\nmod common;\n",
            true,
        ),
        ("renamed import", "use std::process::Command as C;\nfn f() {}\n", true),
        ("git helper", "fn f() { git::init(); }\n", true),
    ];
    for (name, text, fails) in samples {
        assert_eq!(verdict(text).is_some(), fails, "sample {name:?}: {text:?}");
    }
    /// Whether a folder of `tests` holds a test program of its own.
    fn has_own_program(dir: &Path) -> bool {
        dir.join("main.rs").exists()
    }
    let sample_dir = tempfile::tempdir().unwrap();
    assert!(!has_own_program(sample_dir.path()), "sample: an empty folder");
    std::fs::write(sample_dir.path().join("main.rs"), "fn main() {}\n").unwrap();
    assert!(has_own_program(sample_dir.path()), "sample: a folder with a main.rs");
    // The real files.
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let mut seen = 0;
    let mut problems: Vec<String> = Vec::new();
    for krate in std::fs::read_dir(&crates).unwrap() {
        let tests = krate.unwrap().path().join("tests");
        let Ok(entries) = std::fs::read_dir(&tests) else { continue };
        for entry in entries {
            let path = entry.unwrap().path();
            let shown = path.strip_prefix(&crates).unwrap().display().to_string();
            if path.is_dir() {
                if has_own_program(&path) {
                    problems.push(format!("{shown}/main.rs: a test program of its own"));
                }
            } else if path.extension().is_some_and(|e| e == "rs") {
                seen += 1;
                let text = std::fs::read_to_string(&path).unwrap();
                if let Some(reason) = verdict(&text) {
                    problems.push(format!("{shown}: {reason}"));
                }
            }
        }
    }
    assert!(seen > 50, "the scan found only {seen} test files");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

// AC-8: every `common` module has the Drop line with the macro; `mod common;` is not enough there.
#[test]
fn common_modules_have_the_drop() {
    /// Whether the code of the module, as `helper_text` gives it, holds the macro item with nothing, `;`
    /// or `}` right before it.
    fn has_macro_line(text: &str) -> bool {
        let joined = stapel_core::rust_tests::helper_text(text);
        let v: Vec<&str> = joined.split(' ').collect();
        let item = ["stapel_testkit", ":", ":", "drop_git_variables", "!", "(", ")", ";"];
        (0..v.len()).any(|i| {
            v[i..].starts_with(&item)
                && matches!(i.checked_sub(1).map(|p| v[p]), None | Some(";") | Some("}"))
        })
    }
    let samples: [(&str, &str, bool); 3] = [
        ("macro line", "use std::path::Path;\nstapel_testkit::drop_git_variables!();\n", true),
        ("no line", "use std::path::Path;\nfn f() {}\n", false),
        ("only mod common", "use std::path::Path;\nmod common;\n", false),
    ];
    for (name, text, has) in samples {
        assert_eq!(has_macro_line(text), has, "sample {name:?}: {text:?}");
    }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let mut seen = 0;
    let mut problems: Vec<String> = Vec::new();
    for krate in std::fs::read_dir(&crates).unwrap() {
        let tests = krate.unwrap().path().join("tests");
        for module in [tests.join("common").join("mod.rs"), tests.join("common.rs")] {
            if !module.is_file() {
                continue;
            }
            seen += 1;
            let text = std::fs::read_to_string(&module).unwrap();
            if !has_macro_line(&text) {
                let shown = module.strip_prefix(&crates).unwrap().display();
                problems.push(format!("{shown}: no Drop line with the macro"));
            }
        }
    }
    assert!(seen >= 1, "the scan found no common module");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
