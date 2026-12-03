//! STP-49: `stapel q impact PATH...`. The library comes from the dev-dependency `stapel-grammar-rust`; a fake
//! `cargo` on `PATH` copies it where `stapel grammar build` looks, so no test runs a nested cargo build
//! (STP-4).

mod common;

use common::{git_repo, stapel};
use std::path::{Path, PathBuf};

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

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn git(dir: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

fn stdout_of(out: assert_cmd::assert::Assert) -> String {
    String::from_utf8(out.get_output().stdout.clone()).unwrap()
}

fn stderr_of(out: &assert_cmd::assert::Assert) -> String {
    String::from_utf8(out.get_output().stderr.clone()).unwrap()
}

/// The package of the fixtures. The chain is made of `mod` edges that the crate root does not declare:
/// `src/c.rs` declares `b` (`src/c/b.rs`), which declares `a` and `d` (`src/c/b/a.rs`, `src/c/b/d.rs`);
/// `c.rs` has an inline test module. The crate root declares the cycle `p` <-> `q` (each uses the other),
/// so `src/lib.rs` reaches both. `src/e.rs` and `src/f.rs` are leaves nothing declares.
fn fixture(dir: &Path) {
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "mod p;\nmod q;\n");
    write(dir, "src/c.rs", "mod b;\n#[cfg(test)]\nmod tests {}\n");
    write(dir, "src/c/b.rs", "mod a;\nmod d;\n");
    write(dir, "src/c/b/a.rs", "pub fn f() {}\n");
    write(dir, "src/c/b/d.rs", "pub fn k() {}\n");
    write(dir, "src/p.rs", "use crate::q;\n");
    write(dir, "src/q.rs", "use crate::p;\n");
    write(dir, "src/e.rs", "fn e() {}\n");
    write(dir, "src/f.rs", "fn f() {}\n");
}

#[test]
fn impact_dependents() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    fixture(dir);
    build_grammar(dir, &path, &home);

    let query = |files: &[&str]| {
        stapel(dir)
            .args(["q", "impact"])
            .args(files)
            .env("HOME", &home)
            .assert()
            .success()
    };

    // A chain: `b.rs` and `c.rs`; PATH itself is not printed; `c.rs` has an inline test module and is
    // still a dependent.
    let dependents_of = |files: &[&str]| -> Vec<String> {
        let text = stdout_of(query(files));
        text.lines()
            .filter(|l| l.starts_with("dependent "))
            .map(str::to_string)
            .collect()
    };
    let chain = ["dependent src/c.rs", "dependent src/c/b.rs"];
    let out = query(&["src/c/b/a.rs"]);
    assert!(stdout_of(out).starts_with("dependent src/c.rs\ndependent src/c/b.rs\n"));
    assert_eq!(dependents_of(&["src/c/b/a.rs"]), chain);

    // Two PATHs that share a reaching file give it once, and the PATH files are absent.
    assert_eq!(dependents_of(&["src/c/b/a.rs", "src/c/b/d.rs"]), chain);

    // A PATH given twice counts once.
    assert_eq!(dependents_of(&["src/c/b/a.rs", "src/c/b/a.rs"]), chain);

    // The middle of the chain: only `c.rs` depends on it.
    assert_eq!(dependents_of(&["src/c/b.rs"]), ["dependent src/c.rs"]);

    // A cycle of two files is answered and the query ends: `q.rs` and the root that declares both.
    assert_eq!(
        dependents_of(&["src/p.rs"]),
        ["dependent src/lib.rs", "dependent src/q.rs"]
    );
}

#[test]
fn impact_refusals() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    fixture(dir);
    build_grammar(dir, &path, &home);

    let run = |args: &[&str]| {
        stapel(dir)
            .args(["q", "impact"])
            .args(args)
            .env("HOME", &home)
            .assert()
    };

    // Leaves with no reaching file and no tests: the paths as given, exit 1, no output.
    let out = run(&["./src/e.rs", "src/f.rs"]).code(1);
    assert!(
        stderr_of(&out).contains("stapel: nothing depends on ./src/e.rs src/f.rs\n"),
        "stderr: {}",
        stderr_of(&out)
    );
    assert_eq!(stdout_of(out), "");

    // The same with the path of a leaf only.
    let out = run(&["src/e.rs"]).code(1);
    assert!(stderr_of(&out).contains("stapel: nothing depends on src/e.rs\n"));
    assert_eq!(stdout_of(out), "");

    // A good and a missing PATH: the first bad one is named.
    let out = run(&["src/c/b/a.rs", "src/missing.rs"]).code(1);
    assert!(
        stderr_of(&out).contains("stapel: not an indexed Rust file: src/missing.rs\n"),
        "stderr: {}",
        stderr_of(&out)
    );
    assert_eq!(stdout_of(out), "");
    let out = run(&["src/zz.rs", "README.md", "src/c/b/a.rs"]).code(1);
    assert!(stderr_of(&out).contains("stapel: not an indexed Rust file: src/zz.rs\n"));
    assert_eq!(stdout_of(out), "");

    // No PATH: a usage error.
    let out = run(&[]).code(2);
    assert_eq!(stdout_of(out), "");
}

#[test]
fn impact_text() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let manifest = "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

    // Imports: `src/b/t.rs` is the module file of `#[cfg(test)] mod t;` of `b.rs` and uses `a.rs` (only
    // `unit`); `tests/t.rs` reaches `a.rs` (only `test`); `tests/u.rs` through `tests/common/mod.rs`, which
    // is a dependent; `c.rs` has an inline test module at line 3 and is a dependent too.
    let repo = git_repo();
    let dir = repo.path();
    write(dir, "Cargo.toml", manifest);
    write(dir, "src/lib.rs", "pub mod a;\npub mod b;\npub mod c;\n");
    write(dir, "src/a.rs", "pub fn f() {}\n");
    write(dir, "src/b.rs", "use crate::a;\n#[cfg(test)]\nmod t;\n");
    write(dir, "src/b/t.rs", "use crate::a;\n");
    write(dir, "src/c.rs", "use crate::a;\n#[cfg(test)]\nmod tests {}\n");
    write(dir, "tests/t.rs", "use demo::a::f;\n");
    write(dir, "tests/u.rs", "mod common;\n");
    write(dir, "tests/common/mod.rs", "use demo::a;\n");
    build_grammar(dir, &path, &home);
    let query = |dir: &Path, files: &[&str]| {
        stdout_of(
            stapel(dir)
                .args(["q", "impact"])
                .args(files)
                .env("HOME", &home)
                .assert()
                .success(),
        )
    };
    assert_eq!(
        query(dir, &["src/a.rs"]),
        "dependent src/b.rs\n\
         dependent src/c.rs\n\
         dependent src/lib.rs\n\
         dependent tests/common/mod.rs\n\
         unit src/b/t.rs\n\
         unit src/c.rs:3\n\
         test tests/t.rs\n\
         test tests/u.rs\n"
    );

    // The binary `demo` (`src/main.rs`) reaches `src/d.rs` and is a reaching file: the system tests of the
    // binary are printed. `tests/t.rs` is a `test` of `a.rs` and a `system` of `d.rs`.
    let repo = git_repo();
    let dir = repo.path();
    write(dir, "Cargo.toml", manifest);
    write(dir, "src/lib.rs", "pub mod a;\n");
    write(dir, "src/a.rs", "pub fn f() {}\n");
    write(dir, "src/main.rs", "mod d;\nfn main() {}\n");
    write(dir, "src/d.rs", "pub fn k() {}\n");
    write(
        dir,
        "tests/t.rs",
        "use demo::a::f;\nfn t() { let _ = env!(\"CARGO_BIN_EXE_demo\"); }\n",
    );
    write(
        dir,
        "tests/s.rs",
        "fn s() { let _ = env!(\"CARGO_BIN_EXE_demo\"); }\n",
    );
    build_grammar(dir, &path, &home);
    assert_eq!(
        query(dir, &["src/d.rs"]),
        "dependent src/main.rs\nsystem tests/s.rs\nsystem tests/t.rs\n"
    );

    // A path that is a `test` of one PATH and a `system` of another prints once, as `test`.
    assert_eq!(
        query(dir, &["src/a.rs", "src/d.rs"]),
        "dependent src/lib.rs\ndependent src/main.rs\nsystem tests/s.rs\ntest tests/t.rs\n"
    );

    // A test root in the PATH set that reaches another PATH prints as `test`.
    assert_eq!(
        query(dir, &["tests/t.rs", "src/a.rs"]),
        "dependent src/lib.rs\ntest tests/t.rs\n"
    );
}

#[test]
fn impact_json() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = git_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "pub mod a;\npub mod b;\npub mod c;\n");
    write(dir, "src/a.rs", "pub fn f() {}\n");
    write(dir, "src/b.rs", "use crate::a;\n#[cfg(test)]\nmod t;\n");
    write(dir, "src/b/t.rs", "use crate::a;\n");
    write(dir, "src/c.rs", "use crate::a;\n#[cfg(test)]\nmod tests {}\n");
    write(dir, "src/e.rs", "fn e() {}\n");
    write(dir, "src/f.rs", "fn f() {}\n");
    write(dir, "tests/t.rs", "use demo::a::f;\n");
    write(dir, "tests/u.rs", "mod common;\n");
    write(dir, "tests/common/mod.rs", "use demo::a;\n");
    build_grammar(dir, &path, &home);
    let run = |args: &[&str]| {
        stapel(dir)
            .args(["q", "impact"])
            .args(args)
            .env("HOME", &home)
            .assert()
    };

    // The array equals the text lines field by field, in the same order, `line` null for a file.
    let text = stdout_of(run(&["src/a.rs"]).success());
    let expected: Vec<serde_json::Value> = text
        .lines()
        .map(|l| {
            let (kind, rest) = l.split_once(' ').unwrap();
            match rest.rsplit_once(':') {
                Some((p, n)) if n.chars().all(|c| c.is_ascii_digit()) => {
                    serde_json::json!({"kind": kind, "path": p, "line": n.parse::<u64>().unwrap()})
                }
                _ => serde_json::json!({"kind": kind, "path": rest, "line": null}),
            }
        })
        .collect();
    assert_eq!(expected.len(), 8, "text: {text}");
    let out = run(&["src/a.rs", "--json"]).success();
    let json = stdout_of(out);
    let array: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(array, serde_json::Value::Array(expected));
    assert_eq!(json.lines().count(), 1, "one array: {json}");
    assert_eq!(
        array[0],
        serde_json::json!({"kind": "dependent", "path": "src/b.rs", "line": null})
    );
    assert_eq!(
        array[5],
        serde_json::json!({"kind": "unit", "path": "src/c.rs", "line": 3})
    );

    // Nothing to print: the message, exit 1, nothing on standard output.
    let out = run(&["./src/e.rs", "src/f.rs", "--json"]).code(1);
    let err = stderr_of(&out);
    assert!(
        err.contains("stapel: nothing depends on ./src/e.rs src/f.rs\n"),
        "stderr: {err}"
    );
    assert_eq!(stdout_of(out), "");

    // A missing library: `[]` and exit 2.
    for folder in std::fs::read_dir(dir.join(".git/stapel/grammars")).unwrap() {
        let folder = folder.unwrap().path();
        for entry in std::fs::read_dir(&folder).unwrap() {
            let entry = entry.unwrap().path();
            let name = entry.file_name().unwrap().to_string_lossy().into_owned();
            if name.starts_with("rust-") && name.ends_with(".json") {
                std::fs::remove_file(entry).unwrap();
            }
        }
    }
    let out = run(&["src/a.rs", "--json"]).code(2);
    let err = stderr_of(&out);
    assert!(
        err.contains("stapel: no grammar library for rust: run stapel grammar build"),
        "stderr: {err}"
    );
    assert_eq!(stdout_of(out).trim_end(), "[]");
}

#[test]
fn impact_bare_refused() {
    let work = git_repo();
    std::fs::write(work.path().join("a.rs"), "fn alpha() {}\n").unwrap();
    git(work.path(), &["add", "a.rs"]);
    git(
        work.path(),
        &["-c", "user.email=t@example.invalid", "commit", "-q", "-m", "one"],
    );
    let holder = common::bare_dir();
    let bare = holder.path().join("bare.git");
    git(
        holder.path(),
        &["clone", "-q", "--bare", work.path().to_str().unwrap(), "bare.git"],
    );
    let home = holder.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let git_dir = work.path().join(".git");
    for folder in [&bare, &git_dir] {
        let out = stapel(folder)
            .args(["q", "impact", "x.rs"])
            .env("HOME", &home)
            .assert()
            .code(1);
        assert!(
            stderr_of(&out).contains("stapel: not a git working tree\n"),
            "{folder:?}, stderr: {}",
            stderr_of(&out)
        );
        assert_eq!(stdout_of(out), "", "{folder:?}");
    }
}

#[test]
fn impact_sees_edits() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let manifest = |name: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n")
    };
    // The stdout and stderr of `stapel q impact FILE`, whatever the exit code.
    let query = |dir: &Path, file: &str| -> (String, String) {
        let out = stapel(dir)
            .args(["q", "impact", file])
            .env("HOME", &home)
            .output()
            .unwrap();
        (
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    };

    // A file gains `use crate::a::f;`.
    let repo = git_repo();
    let dir = repo.path();
    write(dir, "Cargo.toml", &manifest("demo"));
    write(dir, "src/lib.rs", "pub mod a;\nmod c;\n");
    write(dir, "src/a.rs", "pub fn f() {}\n");
    write(dir, "src/c.rs", "fn c() {}\n");
    build_grammar(dir, &path, &home);
    assert_eq!(query(dir, "src/a.rs").0, "dependent src/lib.rs\n");
    write(dir, "src/c.rs", "use crate::a::f;\nfn c() {}\n");
    let (out, err) = query(dir, "src/a.rs");
    assert!(err.contains("index: 1 parsed"), "stderr: {err}");
    assert_eq!(out, "dependent src/c.rs\ndependent src/lib.rs\n");

    // A test root gains a binary mention.
    let repo = git_repo();
    let dir = repo.path();
    write(dir, "Cargo.toml", &manifest("pkg"));
    write(dir, "src/main.rs", "mod d;\nfn main() {}\n");
    write(dir, "src/d.rs", "pub fn k() {}\n");
    write(dir, "tests/t.rs", "fn t() {}\n");
    build_grammar(dir, &path, &home);
    assert_eq!(query(dir, "src/d.rs").0, "dependent src/main.rs\n");
    write(dir, "tests/t.rs", "fn t() { let _ = cargo_bin(\"pkg\"); }\n");
    let (out, err) = query(dir, "src/d.rs");
    assert!(err.contains("index: 1 parsed"), "stderr: {err}");
    assert_eq!(out, "dependent src/main.rs\nsystem tests/t.rs\n");

    // A file gains a test module.
    let repo = git_repo();
    let dir = repo.path();
    write(dir, "Cargo.toml", &manifest("demo"));
    write(dir, "src/lib.rs", "mod e;\n");
    write(dir, "src/e.rs", "fn e() {}\n");
    build_grammar(dir, &path, &home);
    assert_eq!(query(dir, "src/e.rs").0, "dependent src/lib.rs\n");
    write(dir, "src/e.rs", "fn e() {}\n#[cfg(test)]\nmod t { }\n");
    let (out, err) = query(dir, "src/e.rs");
    assert!(err.contains("index: 1 parsed"), "stderr: {err}");
    assert_eq!(out, "dependent src/lib.rs\nunit src/e.rs:3\n");

    // `src/bin/tool.rs` is added while the root that mentions `tool` is unchanged.
    let repo = git_repo();
    let dir = repo.path();
    write(dir, "Cargo.toml", &manifest("demo"));
    write(dir, "src/lib.rs", "pub mod a;\n");
    write(dir, "src/a.rs", "pub fn f() {}\n");
    write(dir, "tests/s.rs", "fn s() { let _ = cargo_bin!(\"tool\"); }\n");
    build_grammar(dir, &path, &home);
    assert_eq!(query(dir, "src/a.rs").0, "dependent src/lib.rs\n");
    write(dir, "src/bin/tool.rs", "use demo::a;\nfn main() {}\n");
    let (out, err) = query(dir, "src/a.rs");
    assert!(err.contains("index: 1 parsed"), "stderr: {err}");
    assert_eq!(
        out,
        "dependent src/bin/tool.rs\ndependent src/lib.rs\nsystem tests/s.rs\n"
    );

    // The package is renamed to the name the unchanged root mentions.
    let repo = git_repo();
    let dir = repo.path();
    write(dir, "Cargo.toml", &manifest("demo"));
    write(dir, "src/main.rs", "mod a;\nfn main() {}\n");
    write(dir, "src/a.rs", "pub fn f() {}\n");
    write(dir, "tests/s.rs", "fn s() { let _ = cargo_bin(\"renamed\"); }\n");
    build_grammar(dir, &path, &home);
    assert_eq!(query(dir, "src/a.rs").0, "dependent src/main.rs\n");
    write(dir, "Cargo.toml", &manifest("renamed"));
    let (out, _) = query(dir, "src/a.rs");
    assert_eq!(out, "dependent src/main.rs\nsystem tests/s.rs\n");
}
