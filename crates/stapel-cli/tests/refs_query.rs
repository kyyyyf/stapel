//! STP-47: `stapel q refs NAME`. The library comes from the dev-dependency `stapel-grammar-rust`, which
//! cargo builds next to the test binaries; a fake `cargo` on `PATH` copies it where `stapel grammar build`
//! looks, so no test runs a nested cargo build (STP-4).

mod common;

use common::{git_repo, stapel};
use std::path::{Path, PathBuf};

/// The record of the pinned grammar version in `folder`: the one file `rust-<version>.json`.
fn record_file(folder: &Path) -> PathBuf {
    let mut found: Vec<PathBuf> = std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            let n = p.file_name().unwrap().to_string_lossy().into_owned();
            n.starts_with("rust-") && n.ends_with(".json")
        })
        .collect();
    assert_eq!(found.len(), 1, "records in {}: {found:?}", folder.display());
    found.remove(0)
}

/// A fake cargo in `bin` that copies the library cargo built next to the test executable into the
/// target folder of the build; returns the `PATH` that has it first.
fn fake_cargo_path(bin: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let deps: PathBuf = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
    assert!(library.is_file(), "no library at {}", library.display());
    std::fs::create_dir_all(bin).unwrap();
    let script = format!(
        "#!/bin/sh\n\
         T=target\n\
         while [ $# -gt 0 ]; do\n\
         \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
         \x20 shift\n\
         done\n\
         mkdir -p \"$T/release\"\n\
         cp '{lib}' \"$T/release/libstapel_grammar_rust.{ext}\"\n\
         exit 0\n",
        lib = library.display()
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    format!("{}:{}", bin.display(), std::env::var("PATH").unwrap())
}

fn build_grammar(dir: &Path, path: &str, home: &Path) {
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", path)
        .env("HOME", home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
}

fn stdout_of(out: assert_cmd::assert::Assert) -> String {
    String::from_utf8(out.get_output().stdout.clone()).unwrap()
}

#[test]
fn refs_text() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    // A definition and a call on one line; a definition line alone is in `a.rs`.
    std::fs::write(dir.join("B.rs"), "fn target() { target() }\n").unwrap();
    // Line 1: a definition only. Line 3: an indented line with a trailing space. Line 4: two references.
    // Lines 5 and 6: names that only start with NAME.
    std::fs::write(
        dir.join("a.rs"),
        "fn target() {}\nfn run() {\n    target(); \n    let _ = (target, target);\n    targets();\n    let target_two = 1;\n}\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("sub/deep")).unwrap();
    let head = "fn long() { x::target(); } // ";
    let long = format!("{head}{}", "y".repeat(300 - head.chars().count()));
    assert_eq!(long.chars().count(), 300);
    std::fs::write(
        dir.join("sub/deep/c.rs"),
        format!("fn deep() {{ x::target(); }}\n{long}\n"),
    )
    .unwrap();
    build_grammar(dir, &path, &home);

    let out = stapel(dir)
        .args(["q", "refs", "target"])
        .env("HOME", &home)
        .assert()
        .success();
    let cut: String = long.chars().take(200).collect();
    let expected = format!(
        "B.rs:1 fn target() {{ target() }}\n\
         a.rs:3 target();\n\
         a.rs:4 let _ = (target, target);\n\
         sub/deep/c.rs:1 fn deep() {{ x::target(); }}\n\
         sub/deep/c.rs:2 {cut}…\n"
    );
    assert_eq!(stdout_of(out), expected);

    // Case-sensitive and exact: no line holds `Target`.
    stapel(dir)
        .args(["q", "refs", "Target"])
        .env("HOME", &home)
        .assert()
        .code(1);
}

#[test]
fn refs_not_found() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(
        dir.join("a.rs"),
        "fn alpha() {}\nfn lonely() {}\nfn call() { alpha() }\nfn y() { x(); }\n",
    )
    .unwrap();
    build_grammar(dir, &path, &home);

    // No reference, and a name that is only defined: the message, no output, also with `--json`.
    for name in ["nothing", "lonely", ""] {
        for json in [false, true] {
            let mut args = vec!["q", "refs", name];
            if json {
                args.push("--json");
            }
            let out = stapel(dir)
                .args(&args)
                .env("HOME", &home)
                .assert()
                .code(1);
            let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
            assert!(
                err.contains(&format!("stapel: no reference to {name}\n")),
                "{args:?}, stderr: {err}"
            );
            assert_eq!(stdout_of(out), "", "{args:?}");
        }
    }

    // After `--` a name may start with a dash; without it the dash is a usage error.
    let out = stapel(dir)
        .args(["q", "refs", "--", "-x"])
        .env("HOME", &home)
        .assert()
        .code(1);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(err.contains("stapel: no reference to -x\n"), "stderr: {err}");
    assert_eq!(stdout_of(out), "");
    let out = stapel(dir)
        .args(["q", "refs", "-x"])
        .env("HOME", &home)
        .assert()
        .code(2);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(!err.contains("no reference to"), "stderr: {err}");

    // An index with a Rust name, then the record removed: no output, no message, exit 2.
    stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .assert()
        .success();
    let mut records = 0;
    for folder in std::fs::read_dir(dir.join(".git/stapel/grammars")).unwrap() {
        let record = record_file(&folder.unwrap().path());
        std::fs::remove_file(record).unwrap();
        records += 1;
    }
    assert_eq!(records, 1);
    let out = stapel(dir)
        .args(["q", "refs", "alpha"])
        .env("HOME", &home)
        .assert()
        .code(2);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(
        err.contains("stapel: no grammar library for rust: run stapel grammar build"),
        "stderr: {err}"
    );
    assert!(!err.contains("no reference to"), "stderr: {err}");
    assert_eq!(stdout_of(out), "");

    // A build, then the name is found.
    build_grammar(dir, &path, &home);
    let out = stapel(dir)
        .args(["q", "refs", "alpha"])
        .env("HOME", &home)
        .assert()
        .success();
    assert_eq!(stdout_of(out), "a.rs:3 fn call() { alpha() }\n");
}
