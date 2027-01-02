//! STP-91 AC-1 and AC-2: the tests of this workspace start their programs without the `GIT_` variables
//! of the shell or the hook that started the tests.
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
