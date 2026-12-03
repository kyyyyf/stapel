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
