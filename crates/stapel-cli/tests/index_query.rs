//! STP-44: `stapel index` and the queries. The library comes from the dev-dependency
//! `stapel-grammar-rust`, which cargo builds next to the test binaries; a fake `cargo` on `PATH` copies
//! it where `stapel grammar build` looks, so no test runs a nested cargo build (STP-4).

mod common;

use common::{git_config, git_repo, stapel};
use std::path::{Path, PathBuf};

/// The record of the pinned grammar version in `folder`: the one file `rust-<version>.json` (STP-47).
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
         N=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\n\
         cp '{lib}' \"$T/release/lib$N.{ext}\"\n\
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

#[test]
fn index_prints_counts() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("two.rs"), "fn a() {}\nfn b() {}\n").unwrap();
    std::fs::write(dir.join("one.rs"), "struct S;\n").unwrap();
    std::fs::write(dir.join("none.rs"), "").unwrap();
    std::fs::write(dir.join("notes.txt"), "text\n").unwrap();
    build_grammar(dir, &path, &home);

    let out = stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .assert()
        .success();
    assert_eq!(
        stdout_of(out),
        "rust: 3 files, 3 symbols\nskipped: 1 files\nsyntax errors: 0 files\n"
    );
}

#[test]
fn worktrees_share_the_grammar() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    git_config(dir, "user.email", "test@example.invalid");
    std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
    git(dir, &["add", "a.rs"]);
    git(dir, &["commit", "-q", "-m", "first"]);
    build_grammar(dir, &path, &home);

    let tree = scratch.path().join("tree");
    git(dir, &["worktree", "add", "-q", tree.to_str().unwrap()]);
    std::fs::write(tree.join("b.rs"), "fn b() {}\nfn c() {}\n").unwrap();

    // No cargo of any kind is reachable: the worktree must not build.
    let out = stapel(&tree)
        .arg("index")
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", &home)
        .assert()
        .success();
    assert_eq!(
        stdout_of(out),
        "rust: 2 files, 3 symbols\nskipped: 0 files\nsyntax errors: 0 files\n"
    );
}

#[test]
fn file_list() {
    use std::os::unix::fs::PermissionsExt;
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    git_config(dir, "user.email", "test@example.invalid");
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
    std::fs::write(dir.join("gone.rs"), "fn gone() {}\n").unwrap();
    std::fs::write(dir.join("sub/in.rs"), "fn inner() {}\n").unwrap();
    git(dir, &["add", "a.rs", "gone.rs", "sub/in.rs"]);
    git(dir, &["commit", "-q", "-m", "first"]);
    std::fs::remove_file(dir.join("gone.rs")).unwrap();

    std::fs::write(dir.join(".gitignore"), "ignored.rs\n").unwrap();
    std::fs::write(dir.join("ignored.rs"), "fn ignored() {}\n").unwrap();
    std::fs::write(dir.join("untracked.rs"), "fn untracked() {}\n").unwrap();
    std::fs::write(dir.join("sp ace.rs"), "fn spaced() {}\n").unwrap();
    std::fs::write(dir.join("é.rs"), "fn accent() {}\n").unwrap();
    std::fs::write(dir.join("notes.txt"), "text\n").unwrap();
    std::os::unix::fs::symlink("a.rs", dir.join("link.rs")).unwrap();
    let sized = |name: &str, size: usize| {
        let mut text = b"fn sized() {}\n".to_vec();
        text.resize(size, b' ');
        std::fs::write(dir.join(name), text).unwrap();
    };
    sized("edge.rs", 1_048_576);
    sized("big.rs", 1_048_577);
    std::fs::write(dir.join("locked.rs"), "fn locked() {}\n").unwrap();
    std::fs::set_permissions(dir.join("locked.rs"), std::fs::Permissions::from_mode(0)).unwrap();
    build_grammar(dir, &path, &home);

    // From the top: 6 indexed files (a, sub/in, untracked, sp ace, é, edge); skipped: .gitignore,
    // notes.txt, link.rs, big.rs and locked.rs.
    let counts = "rust: 6 files, 6 symbols\nskipped: 5 files\nsyntax errors: 0 files\n";
    let out = stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .assert()
        .success();
    assert_eq!(stdout_of(out), counts);

    let stored = std::fs::read_to_string(dir.join(".stapel/index/index.json")).unwrap();
    let document: serde_json::Value = serde_json::from_str(&stored).unwrap();
    let mut names: Vec<&str> = document["files"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["a.rs", "edge.rs", "sp ace.rs", "sub/in.rs", "untracked.rs", "é.rs"]
    );

    // From a subfolder and a second time: the same answer.
    let out = stapel(&dir.join("sub"))
        .arg("index")
        .env("HOME", &home)
        .assert()
        .success();
    assert_eq!(stdout_of(out), counts);
    let again = std::fs::read_to_string(dir.join(".stapel/index/index.json")).unwrap();
    assert_eq!(again, stored);
    assert!(!dir.join("sub/.stapel").exists());
}

#[test]
fn missing_library() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
    std::fs::write(dir.join("b.rs"), "fn b() {}\n").unwrap();
    let line = "stapel: no grammar library for rust: run stapel grammar build";
    let expected = "skipped: 2 files\nsyntax errors: 0 files\n";

    // No grammar folder.
    let out = stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .assert()
        .code(2);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(err.contains(line), "stderr: {err}");
    assert_eq!(stdout_of(out), expected);

    // A record whose library file is gone.
    build_grammar(dir, &path, &home);
    let common = dir.join(".git/stapel/grammars");
    let mut removed = 0;
    let mut libraries = 0;
    for folder in std::fs::read_dir(&common).unwrap() {
        for entry in std::fs::read_dir(folder.unwrap().path()).unwrap() {
            let entry = entry.unwrap().path();
            let is_library = entry.extension().is_some_and(|e| e == "dylib" || e == "so");
            let is_rust = entry
                .file_name()
                .is_some_and(|n| n.to_string_lossy().contains("rust"));
            if is_library {
                libraries += 1;
            }
            if is_library && is_rust {
                std::fs::remove_file(entry).unwrap();
                removed += 1;
            }
        }
    }
    // STP-52: `stapel grammar build` builds the rust and the typescript library.
    assert_eq!(libraries, 2, "the rust and the typescript library");
    assert_eq!(removed, 1);
    let out = stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .assert()
        .code(2);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(err.contains(line), "stderr: {err}");
    assert_eq!(stdout_of(out), expected);
}

#[test]
fn no_rust_files_load_nothing() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let dir = repo.path();
    git_config(dir, "user.email", "test@example.invalid");
    let run = |counts: &str| {
        let out = stapel(dir)
            .arg("index")
            .env("HOME", &home)
            .assert()
            .success();
        let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        assert!(!err.contains("grammar"), "stderr: {err}");
        assert_eq!(stdout_of(out), counts);
    };

    std::fs::write(dir.join("README.md"), "text\n").unwrap();
    run("skipped: 1 files\nsyntax errors: 0 files\n");

    // A tracked file that is deleted from the tree.
    std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
    git(dir, &["add", "a.rs"]);
    git(dir, &["commit", "-q", "-m", "first"]);
    std::fs::remove_file(dir.join("a.rs")).unwrap();
    run("skipped: 1 files\nsyntax errors: 0 files\n");

    // Only a symlink with the extension.
    git(dir, &["rm", "-q", "--cached", "a.rs"]);
    std::os::unix::fs::symlink("README.md", dir.join("x.rs")).unwrap();
    run("skipped: 2 files\nsyntax errors: 0 files\n");
}

#[test]
fn refuses_a_changed_library() {
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let deps = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    // A library of another crate: a proc-macro library that cargo built next to the test executable.
    let other = std::fs::read_dir(&deps)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.extension().is_some_and(|e| e == ext)
                && !p
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .contains("stapel_grammar_rust")
        })
        .expect("a library of another crate");
    let sha = |path: &Path| -> String {
        let out = std::process::Command::new("shasum")
            .args(["-a", "256"])
            .arg(path)
            .output()
            .unwrap();
        String::from_utf8(out.stdout)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .to_string()
    };

    let cases = ["bytes", "version", "text", "nosymbol"];
    for case in cases {
        let repo = git_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
        build_grammar(dir, &path, &home);
        let folder = std::fs::read_dir(dir.join(".git/stapel/grammars"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path()
            .canonicalize()
            .unwrap();
        let record_path = record_file(&folder);
        let mut record: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&record_path).unwrap()).unwrap();
        let library = folder.join(record["file"].as_str().unwrap());
        let reason = match case {
            "bytes" => {
                let mut bytes = std::fs::read(&library).unwrap();
                let last = bytes.len() - 1;
                bytes[last] ^= 1;
                std::fs::write(&library, bytes).unwrap();
                "content hash differs from its record".to_string()
            }
            "version" => {
                record["version"] = serde_json::json!("0.0.1-other");
                std::fs::write(&record_path, record.to_string()).unwrap();
                "grammar version 0.0.1-other is not ".to_string()
            }
            "text" => {
                std::fs::write(&library, "not a library\n").unwrap();
                record["sha256"] = serde_json::json!(sha(&library));
                std::fs::write(&record_path, record.to_string()).unwrap();
                "cannot load: ".to_string()
            }
            _ => {
                std::fs::copy(&other, &library).unwrap();
                record["sha256"] = serde_json::json!(sha(&library));
                std::fs::write(&record_path, record.to_string()).unwrap();
                "no symbol stapel_grammar_language".to_string()
            }
        };
        let out = stapel(dir)
            .arg("index")
            .env("HOME", &home)
            .assert()
            .code(2);
        let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        let head = format!(
            "stapel: grammar library {} refused: {reason}",
            library.display()
        );
        assert!(err.contains(&head), "case {case}, stderr: {err}");
        assert!(
            err.contains("; run stapel grammar build"),
            "case {case}, stderr: {err}"
        );
        assert_eq!(
            stdout_of(out),
            "skipped: 1 files\nsyntax errors: 0 files\n",
            "case {case}"
        );
    }
}

#[test]
fn symbol_text() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::write(dir.join("B.rs"), "fn dup() {}\n").unwrap();
    std::fs::write(dir.join("a.rs"), "\nfn dup() {}\nfn dupe() {}\n").unwrap();
    std::fs::write(dir.join("sub/c.rs"), "\n\nstruct dup;\n").unwrap();
    build_grammar(dir, &path, &home);

    let out = stapel(dir)
        .args(["q", "symbol", "dup"])
        .env("HOME", &home)
        .assert()
        .success();
    assert_eq!(
        stdout_of(out),
        "B.rs:1 fn dup\na.rs:2 fn dup\nsub/c.rs:3 struct dup\n"
    );

    // The same from a subfolder: paths stay relative to the top of the tree.
    let out = stapel(&dir.join("sub"))
        .args(["q", "symbol", "dupe"])
        .env("HOME", &home)
        .assert()
        .success();
    assert_eq!(stdout_of(out), "a.rs:3 fn dupe\n");
}

#[test]
fn symbol_json() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::write(dir.join("B.rs"), "fn dup() {}\n").unwrap();
    std::fs::write(dir.join("a.rs"), "\nfn dup() {}\nfn dupe() {}\n").unwrap();
    std::fs::write(dir.join("sub/c.rs"), "\n\nstruct dup;\n").unwrap();

    // No library: the array is empty and the exit code is 2.
    let out = stapel(dir)
        .args(["q", "symbol", "dup", "--json"])
        .env("HOME", &home)
        .assert()
        .code(2);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(
        err.contains("stapel: no grammar library for rust: run stapel grammar build"),
        "stderr: {err}"
    );
    let array: serde_json::Value = serde_json::from_str(&stdout_of(out)).unwrap();
    assert_eq!(array, serde_json::json!([]));

    build_grammar(dir, &path, &home);
    let text = stdout_of(
        stapel(dir)
            .args(["q", "symbol", "dup"])
            .env("HOME", &home)
            .assert()
            .success(),
    );
    let raw = stdout_of(
        stapel(dir)
            .args(["q", "symbol", "dup", "--json"])
            .env("HOME", &home)
            .assert()
            .success(),
    );
    assert_eq!(raw.matches('\n').count(), 1, "one JSON value: {raw}");
    let array: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let items = array.as_array().unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(items.len(), 3);
    assert_eq!(items.len(), lines.len());
    for (item, line) in items.iter().zip(lines) {
        let object = item.as_object().unwrap();
        let keys: Vec<&str> = object.keys().map(String::as_str).collect();
        assert_eq!(keys, ["path", "line", "kind", "name"]);
        let rebuilt = format!(
            "{}:{} {} {}",
            object["path"].as_str().unwrap(),
            object["line"].as_u64().unwrap(),
            object["kind"].as_str().unwrap(),
            object["name"].as_str().unwrap()
        );
        assert_eq!(rebuilt, line);
    }

    // Nothing found: no standard output, exit 1.
    let out = stapel(dir)
        .args(["q", "symbol", "nothing", "--json"])
        .env("HOME", &home)
        .assert()
        .code(1);
    assert_eq!(stdout_of(out), "");
}

#[test]
fn symbol_not_found() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("a.rs"), "fn alpha() {}\n").unwrap();
    build_grammar(dir, &path, &home);

    for name in ["nothing", "Alpha", ""] {
        let out = stapel(dir)
            .args(["q", "symbol", name])
            .env("HOME", &home)
            .assert()
            .code(1);
        let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        assert!(
            err.contains(&format!("stapel: no definition of {name}\n")),
            "stderr: {err}"
        );
        assert_eq!(stdout_of(out), "", "name {name:?}");
    }
    let out = stapel(dir)
        .args(["q", "symbol", "--", "-x"])
        .env("HOME", &home)
        .assert()
        .code(1);
    assert_eq!(stdout_of(out), "");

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
        .args(["q", "symbol", "alpha"])
        .env("HOME", &home)
        .assert()
        .code(2);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(
        err.contains("stapel: no grammar library for rust: run stapel grammar build"),
        "stderr: {err}"
    );
    assert!(!err.contains("no definition of"), "stderr: {err}");
    assert_eq!(stdout_of(out), "");

    // A build, then the name is found.
    build_grammar(dir, &path, &home);
    let out = stapel(dir)
        .args(["q", "symbol", "alpha"])
        .env("HOME", &home)
        .assert()
        .success();
    assert_eq!(stdout_of(out), "a.rs:1 fn alpha\n");
}

#[test]
fn outside_git() {
    let folder = common::bare_dir();
    let home = folder.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    for args in [
        vec!["grammar", "build"],
        vec!["index"],
        vec!["q", "symbol", "x"],
    ] {
        let out = stapel(folder.path())
            .args(&args)
            .env("HOME", &home)
            .assert()
            .code(1);
        let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        assert!(
            err.contains("stapel: not a git working tree\n"),
            "{args:?}, stderr: {err}"
        );
        assert_eq!(stdout_of(out), "", "{args:?}");
    }
}

#[test]
fn bare_and_git_folder_refused() {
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
    for (folder, common_folder) in [(&bare, &bare), (&git_dir, &git_dir)] {
        for args in [
            vec!["grammar", "build"],
            vec!["index"],
            vec!["q", "symbol", "x"],
            vec!["q", "refs", "x"],
        ] {
            let out = stapel(folder)
                .args(&args)
                .env("HOME", &home)
                .assert()
                .code(1);
            let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
            assert!(
                err.contains("stapel: not a git working tree\n"),
                "{folder:?} {args:?}, stderr: {err}"
            );
            assert_eq!(stdout_of(out), "", "{folder:?} {args:?}");
            assert!(
                !common_folder.join("stapel").exists(),
                "{folder:?} {args:?}: stapel/ made"
            );
        }
    }
}

#[test]
fn sees_edits_outside_stapel() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("a.rs"), "fn one() {}\n").unwrap();
    std::fs::write(dir.join("b.rs"), "fn two() {}\n").unwrap();
    build_grammar(dir, &path, &home);

    let query = |name: &str| {
        let out = stapel(dir)
            .args(["q", "symbol", name])
            .env("HOME", &home)
            .assert()
            .success();
        let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        (stdout_of(out), err)
    };
    let (text, _) = query("one");
    assert_eq!(text, "a.rs:1 fn one\n");

    // Unchanged: no index line.
    let (text, err) = query("one");
    assert_eq!(text, "a.rs:1 fn one\n");
    assert!(!err.contains("index:"), "stderr: {err}");

    // A change, an addition and a removal outside stapel.
    std::fs::write(dir.join("a.rs"), "fn uno() {}\n").unwrap();
    std::fs::write(dir.join("c.rs"), "\nfn uno() {}\n").unwrap();
    std::fs::remove_file(dir.join("b.rs")).unwrap();
    let (text, err) = query("uno");
    assert_eq!(text, "a.rs:1 fn uno\nc.rs:2 fn uno\n");
    assert!(err.contains("index: 2 parsed, 1 removed\n"), "stderr: {err}");

    // The old names are gone.
    let out = stapel(dir)
        .args(["q", "symbol", "two"])
        .env("HOME", &home)
        .assert()
        .code(1);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(!err.contains("index:"), "stderr: {err}");

    // Unchanged again: no index line.
    let (_, err) = query("uno");
    assert!(!err.contains("index:"), "stderr: {err}");
}

#[test]
fn rebuilds_on_version_change() {
    for case in ["stapel", "queries"] {
        let repo = git_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        std::fs::write(dir.join("a.rs"), "fn one() {}\n").unwrap();
        std::fs::write(dir.join("b.rs"), "fn two() {}\n").unwrap();
        std::fs::write(dir.join("c.txt"), "text\n").unwrap();
        build_grammar(dir, &path, &home);
        let query = || {
            let out = stapel(dir)
                .args(["q", "symbol", "one"])
                .env("HOME", &home)
                .assert()
                .success();
            String::from_utf8(out.get_output().stderr.clone()).unwrap()
        };
        query();
        assert!(!query().contains("index:"), "case {case}");

        let index_path = dir.join(".stapel/index/index.json");
        let mut index: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&index_path).unwrap()).unwrap();
        if case == "stapel" {
            index["stapel"] = serde_json::json!("0.0.0-old");
        } else {
            index["queries"]["rust"] = serde_json::json!("0000");
        }
        std::fs::write(&index_path, index.to_string()).unwrap();

        let err = query();
        assert!(
            err.contains("index: 2 parsed, 0 removed\n"),
            "case {case}, stderr: {err}"
        );
        assert!(!query().contains("index:"), "case {case}");
    }
}

#[test]
fn removed_after_a_stamp_rebuild() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("a.rs"), "fn one() {}\n").unwrap();
    std::fs::write(dir.join("b.rs"), "fn two() {}\n").unwrap();
    build_grammar(dir, &path, &home);
    let query = || {
        let out = stapel(dir)
            .args(["q", "symbol", "one"])
            .env("HOME", &home)
            .assert()
            .success();
        String::from_utf8(out.get_output().stderr.clone()).unwrap()
    };
    query();

    // Another stapel version made the index, and a file left the list since.
    let index_path = dir.join(".stapel/index/index.json");
    let mut index: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&index_path).unwrap()).unwrap();
    index["stapel"] = serde_json::json!("0.0.0-old");
    std::fs::write(&index_path, index.to_string()).unwrap();
    std::fs::remove_file(dir.join("b.rs")).unwrap();

    let err = query();
    assert!(err.contains("index: 1 parsed, 1 removed\n"), "stderr: {err}");
    assert!(!query().contains("index:"));
}

#[test]
fn rebuilds_on_extractor_change() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("a.rs"), "fn one() {}\n").unwrap();
    std::fs::write(dir.join("b.rs"), "fn two() {}\n").unwrap();
    build_grammar(dir, &path, &home);
    let query = || {
        let out = stapel(dir)
            .args(["q", "symbol", "one"])
            .env("HOME", &home)
            .assert()
            .success();
        String::from_utf8(out.get_output().stderr.clone()).unwrap()
    };
    query();
    assert!(!query().contains("index:"));

    // The stored index has another extractor number than the running stapel.
    let index_path = dir.join(".stapel/index/index.json");
    let mut index: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&index_path).unwrap()).unwrap();
    index["extractor"] = serde_json::json!(0);
    std::fs::write(&index_path, index.to_string()).unwrap();

    let err = query();
    assert!(err.contains("index: 2 parsed, 0 removed\n"), "stderr: {err}");
    assert!(!query().contains("index:"));
}

#[test]
fn reparses_on_grammar_change() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("a.rs"), "fn one() {}\n").unwrap();
    std::fs::write(dir.join("b.rs"), "fn two() {}\n").unwrap();
    std::fs::write(dir.join("c.txt"), "text\n").unwrap();
    build_grammar(dir, &path, &home);
    let query = || {
        let out = stapel(dir)
            .args(["q", "symbol", "one"])
            .env("HOME", &home)
            .assert()
            .success();
        String::from_utf8(out.get_output().stderr.clone()).unwrap()
    };
    query();
    assert!(!query().contains("index:"));

    // The index was made with another library.
    let index_path = dir.join(".stapel/index/index.json");
    let mut index: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&index_path).unwrap()).unwrap();
    index["libraries"]["rust"] = serde_json::json!("0000");
    std::fs::write(&index_path, index.to_string()).unwrap();

    let err = query();
    assert!(err.contains("index: 2 parsed, 0 removed\n"), "stderr: {err}");
    assert!(!query().contains("index:"));
}

#[test]
fn syntax_errors() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("broken.rs"), "fn broken( {\nstruct Good;\n").unwrap();
    build_grammar(dir, &path, &home);

    let out = stapel(dir)
        .args(["q", "symbol", "Good"])
        .env("HOME", &home)
        .assert()
        .success();
    assert_eq!(stdout_of(out), "broken.rs:2 struct Good\n");

    let out = stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .assert()
        .success();
    let text = stdout_of(out);
    assert!(text.ends_with("syntax errors: 1 files\n"), "stdout: {text}");
}

#[test]
fn index_is_not_tracked() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("a.rs"), "fn one() {}\n").unwrap();
    build_grammar(dir, &path, &home);

    let porcelain = || {
        let out = std::process::Command::new("git")
            .args(["status", "--porcelain", "--untracked-files=all"])
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    assert!(!dir.join(".gitignore").exists());
    let before = porcelain();
    stapel(dir).arg("index").env("HOME", &home).assert().success();
    assert_eq!(porcelain(), before);
    stapel(dir)
        .args(["q", "symbol", "one"])
        .env("HOME", &home)
        .assert()
        .success();
    assert_eq!(porcelain(), before);

    let folder = dir.join(".stapel/index");
    assert_eq!(std::fs::read_to_string(folder.join(".gitignore")).unwrap(), "*\n");
    assert!(folder.join("index.json").is_file());
    assert!(!dir.join(".gitignore").exists());
}

#[test]
fn concurrent_queries() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("a.rs"), "fn one() {}\nstruct Two;\n").unwrap();
    std::fs::write(dir.join("b.rs"), "fn three() {}\n").unwrap();
    build_grammar(dir, &path, &home);

    for round in 0..20 {
        let run = |args: &[&str]| {
            stapel(dir)
                .args(args)
                .env("HOME", &home)
                .output()
                .unwrap()
        };
        let (first, second) = std::thread::scope(|scope| {
            let a = scope.spawn(|| run(&["q", "symbol", "one"]));
            let b = scope.spawn(|| run(&["index"]));
            (a.join().unwrap(), b.join().unwrap())
        });
        assert!(first.status.success(), "round {round}: {first:?}");
        assert_eq!(
            String::from_utf8(first.stdout).unwrap(),
            "a.rs:1 fn one\n",
            "round {round}"
        );
        assert!(second.status.success(), "round {round}: {second:?}");
        assert_eq!(
            String::from_utf8(second.stdout).unwrap(),
            "rust: 2 files, 3 symbols\nskipped: 0 files\nsyntax errors: 0 files\n",
            "round {round}"
        );

        let third = run(&["q", "symbol", "three"]);
        assert!(third.status.success(), "round {round}: {third:?}");
        assert_eq!(
            String::from_utf8(third.stdout).unwrap(),
            "b.rs:1 fn three\n",
            "round {round}"
        );
        // Start the next round from no index, so the two queries race to make it.
        std::fs::remove_dir_all(dir.join(".stapel/index")).unwrap();
    }
}

#[test]
fn check_order_takes_the_first_fault() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
    build_grammar(dir, &path, &home);
    let folder = std::fs::read_dir(dir.join(".git/stapel/grammars"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path()
        .canonicalize()
        .unwrap();
    let record_path = record_file(&folder);
    let mut record: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&record_path).unwrap()).unwrap();
    let library = folder.join(record["file"].as_str().unwrap());

    // Two faults at once: the bytes differ from the record and the record has another version.
    let mut bytes = std::fs::read(&library).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    std::fs::write(&library, bytes).unwrap();
    record["version"] = serde_json::json!("0.0.1-other");
    std::fs::write(&record_path, record.to_string()).unwrap();

    let out = stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .assert()
        .code(2);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(
        err.contains(&format!(
            "stapel: grammar library {} refused: grammar version 0.0.1-other is not ",
            library.display()
        )),
        "stderr: {err}"
    );
    assert!(
        !err.contains("content hash differs from its record"),
        "stderr: {err}"
    );
}

#[test]
fn no_index_line_after_a_missing_library() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("a.rs"), "fn alpha() {}\n").unwrap();
    build_grammar(dir, &path, &home);
    stapel(dir)
        .args(["q", "symbol", "alpha"])
        .env("HOME", &home)
        .assert()
        .success();

    // The record removed: the stored Rust definitions are dropped, and no index: line tells of it.
    let mut records = 0;
    for folder in std::fs::read_dir(dir.join(".git/stapel/grammars")).unwrap() {
        std::fs::remove_file(record_file(&folder.unwrap().path())).unwrap();
        records += 1;
    }
    assert_eq!(records, 1);
    let out = stapel(dir)
        .args(["q", "symbol", "alpha"])
        .env("HOME", &home)
        .assert()
        .code(2);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(
        err.contains("stapel: no grammar library for rust: run stapel grammar build"),
        "stderr: {err}"
    );
    assert!(!err.contains("index:"), "stderr: {err}");
}

#[test]
fn unreadable_record_is_missing() {
    use std::os::unix::fs::PermissionsExt;

    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("a.rs"), "fn alpha() {}\n").unwrap();
    build_grammar(dir, &path, &home);
    let line = "stapel: no grammar library for rust: run stapel grammar build";
    let folders: Vec<PathBuf> = std::fs::read_dir(dir.join(".git/stapel/grammars"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(folders.len(), 1);
    let record = record_file(&folders[0]);
    let good = std::fs::read_to_string(&record).unwrap();
    let value: serde_json::Value = serde_json::from_str(&good).unwrap();

    let check = |label: &str| {
        let out = stapel(dir)
            .args(["q", "symbol", "alpha"])
            .env("HOME", &home)
            .assert()
            .code(2);
        let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        assert!(err.contains(line), "{label}: stderr: {err}");
        assert!(!err.contains("refused"), "{label}: stderr: {err}");
    };

    // A record that is not JSON.
    std::fs::write(&record, "garbage").unwrap();
    check("garbage");

    // A record without its `sha256`.
    let mut cut = value.clone();
    cut.as_object_mut().unwrap().remove("sha256").unwrap();
    std::fs::write(&record, serde_json::to_string(&cut).unwrap()).unwrap();
    check("no sha256");

    // A library file that cannot be read.
    std::fs::write(&record, &good).unwrap();
    let file = folders[0].join(value["file"].as_str().unwrap());
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::File::open(&file).is_err() {
        check("mode 000");
    }
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
}

#[test]
fn path_order_mixes_tracked_and_untracked() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    std::fs::write(dir.join("b.rs"), "\n\nfn dup() {}\n").unwrap();
    git(dir, &["add", "b.rs"]);
    // Untracked: git prints it after the tracked file, so only the sort puts it first.
    std::fs::write(dir.join("a.rs"), "fn dup() {}\n").unwrap();
    build_grammar(dir, &path, &home);

    let out = stapel(dir)
        .args(["q", "symbol", "dup"])
        .env("HOME", &home)
        .assert()
        .success();
    assert_eq!(stdout_of(out), "a.rs:1 fn dup\nb.rs:3 fn dup\n");
}
