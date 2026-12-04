//! STP-49: `stapel q tests PATH`. The library comes from the dev-dependency `stapel-grammar-rust`; a fake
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

/// The package of the fixtures: `src/a.rs` with an inline test module at line 5 and a test module file,
/// `src/b.rs` with two inline test modules, `src/c.rs` with a test module that has no file.
fn unit_fixture(dir: &Path) {
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "mod a;\nmod b;\nmod c;\n");
    write(
        dir,
        "src/a.rs",
        "pub fn f() {}\n\n// note\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n\n#[cfg(test)]\nmod more;\n",
    );
    write(dir, "src/a/more.rs", "fn m() {}\n");
    write(
        dir,
        "src/b.rs",
        "pub fn g() {}\n#[cfg(test)]\nmod one {}\n#[cfg(test)]\nmod two {}\n",
    );
    write(dir, "src/c.rs", "pub fn h() {}\n#[cfg(test)]\nmod gone;\n");
}

#[test]
fn unit_tests() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    unit_fixture(dir);
    build_grammar(dir, &path, &home);

    let query = |from: &Path, file: &str| {
        stapel(from)
            .args(["q", "tests", file])
            .env("HOME", &home)
            .assert()
    };
    let out = query(dir, "src/a.rs").success();
    assert_eq!(stdout_of(out), "unit src/a.rs:5\nunit src/a/more.rs\n");

    // The same from a subfolder: paths stay relative to the top of the tree.
    let out = query(&dir.join("src"), "a.rs").success();
    assert_eq!(stdout_of(out), "unit src/a.rs:5\nunit src/a/more.rs\n");

    let out = query(dir, "src/b.rs").success();
    assert_eq!(stdout_of(out), "unit src/b.rs:3\nunit src/b.rs:5\n");

    // A test module with no file is nothing.
    let out = query(dir, "src/c.rs").code(1);
    assert_eq!(stdout_of(out), "");
}

#[test]
fn old_index_rebuilt() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "mod a;\n");
    write(dir, "src/a.rs", "#[cfg(test)]\nmod more;\n");
    write(dir, "src/a/more.rs", "fn m() {}\n");
    build_grammar(dir, &path, &home);
    stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .assert()
        .success();

    // Make the index of the stapel before this ticket: the old extractor number, rows of four
    // elements, no mention tokens.
    let file = dir.join(".stapel/index/index.json");
    let mut document: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    document["extractor"] = serde_json::json!(4);
    for (_, entry) in document["files"].as_object_mut().unwrap() {
        entry.as_object_mut().unwrap().remove("mentions");
        for row in entry["modules"].as_array_mut().unwrap() {
            row.as_array_mut().unwrap().truncate(4);
        }
    }
    std::fs::write(&file, serde_json::to_string(&document).unwrap()).unwrap();

    let out = stapel(dir)
        .args(["q", "tests", "src/a.rs"])
        .env("HOME", &home)
        .assert()
        .success();
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(err.contains("index: 3 parsed"), "stderr: {err}");
    assert_eq!(stdout_of(out), "unit src/a/more.rs\n");

    // Stored again with the new fields.
    let document: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_ne!(document["extractor"], serde_json::json!(4));
    assert!(document["files"]["src/a.rs"]["mentions"].is_array());
    assert_eq!(document["files"]["src/a.rs"]["modules"][0][4], true);
}

#[test]
fn tests_bare_refused() {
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
            .args(["q", "tests", "x.rs"])
            .env("HOME", &home)
            .assert()
            .code(1);
        let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        assert!(
            err.contains("stapel: not a git working tree\n"),
            "{folder:?}, stderr: {err}"
        );
        assert_eq!(stdout_of(out), "", "{folder:?}");
    }
}

#[test]
fn tests_refusals() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    unit_fixture(dir);
    write(dir, "README.md", "text\n");
    write(dir, ".gitignore", "ignored.rs\n");
    write(dir, "ignored.rs", "#[cfg(test)]\nmod t {}\n");
    std::os::unix::fs::symlink(dir.join("src/a.rs"), dir.join("link.rs")).unwrap();
    build_grammar(dir, &path, &home);

    let run = |from: &Path, file: &str| {
        stapel(from)
            .args(["q", "tests", file])
            .env("HOME", &home)
            .assert()
    };
    let accepted = "unit src/a.rs:5\nunit src/a/more.rs\n";

    // Accepted: from a subfolder, with `./`, absolute inside the tree.
    let out = run(&dir.join("src"), "../src/a.rs").success();
    assert_eq!(stdout_of(out), accepted);
    let out = run(dir, "./src/a.rs").success();
    assert_eq!(stdout_of(out), accepted);
    let absolute = std::fs::canonicalize(dir).unwrap().join("src/a.rs");
    let out = run(dir, absolute.to_str().unwrap()).success();
    assert_eq!(stdout_of(out), accepted);
    let given = dir.join("src/a.rs");
    let out = run(dir, given.to_str().unwrap()).success();
    assert_eq!(stdout_of(out), accepted);
    // Absolute through a symlinked folder, whatever TMPDIR is.
    let alias = scratch.path().join("alias");
    std::os::unix::fs::symlink(std::fs::canonicalize(dir).unwrap(), &alias).unwrap();
    let through = alias.join("src/a.rs");
    let out = run(dir, through.to_str().unwrap()).success();
    assert_eq!(stdout_of(out), accepted);

    // Refused: the message with PATH as given, exit 1, no output.
    let cases: [(&Path, &str); 8] = [
        (dir, "src/missing.rs"),
        (dir, "README.md"),
        (dir, "ignored.rs"),
        (dir, "link.rs"),
        (dir, "src/"),
        (dir, "src"),
        (&dir.join("src"), "../../x.rs"),
        (dir, ""),
    ];
    for (from, file) in cases {
        let out = run(from, file).code(1);
        let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        assert!(
            err.contains(&format!("stapel: not an indexed Rust file: {file}\n")),
            "{file:?}, stderr: {err}"
        );
        assert_eq!(stdout_of(out), "", "{file:?}");
    }
}

#[test]
fn tests_not_found() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    unit_fixture(dir);
    write(dir, "README.md", "text\n");
    build_grammar(dir, &path, &home);

    let run = |file: &str| {
        stapel(dir)
            .args(["q", "tests", file])
            .env("HOME", &home)
            .assert()
    };

    // No tests: the message with PATH as given.
    let out = run("./src/c.rs").code(1);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(
        err.contains("stapel: no tests of ./src/c.rs\n"),
        "stderr: {err}"
    );
    assert_eq!(stdout_of(out), "");

    // The record removed: the missing line and exit 2, no other message.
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
    for file in ["./src/c.rs", "README.md"] {
        let out = run(file).code(2);
        let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        assert!(
            err.contains("stapel: no grammar library for rust: run stapel grammar build"),
            "{file}, stderr: {err}"
        );
        assert!(!err.contains("no tests of"), "{file}, stderr: {err}");
        // A PATH no adapter owns prints its own line first, then the library line (step 20).
        assert_eq!(
            err.contains("not an indexed"),
            file == "README.md",
            "{file}, stderr: {err}"
        );
        if file == "README.md" {
            assert!(
                err.contains(
                    "stapel: not an indexed Rust file: README.md\nstapel: no grammar library for rust: run stapel grammar build\n"
                ),
                "{file}, stderr: {err}"
            );
        }
        assert_eq!(stdout_of(out), "", "{file}");
    }
}

#[test]
fn tests_json() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    unit_fixture(dir);
    build_grammar(dir, &path, &home);

    let run = |args: &[&str]| {
        stapel(dir)
            .arg("q")
            .arg("tests")
            .args(args)
            .env("HOME", &home)
            .assert()
    };

    // The array equals the text lines field by field, `line` null for a file.
    let out = run(&["src/a.rs", "--json"]).success();
    let text = stdout_of(out);
    let array: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        array,
        serde_json::json!([
            {"kind": "unit", "path": "src/a.rs", "line": 5},
            {"kind": "unit", "path": "src/a/more.rs", "line": null},
        ])
    );
    assert_eq!(text.lines().count(), 1, "one array: {text}");

    // A file with no tests: the message, exit 1, nothing on standard output.
    let out = run(&["./src/c.rs", "--json"]).code(1);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(
        err.contains("stapel: no tests of ./src/c.rs\n"),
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
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(
        err.contains("stapel: no grammar library for rust: run stapel grammar build"),
        "stderr: {err}"
    );
    assert_eq!(stdout_of(out).trim_end(), "[]");
}

#[test]
fn import_tests() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "pub mod a;\npub mod b;\npub struct Foo;\n");
    write(dir, "src/a.rs", "pub fn f() {}\n");
    write(dir, "src/b.rs", "use crate::a;\npub fn g() {}\n");
    write(dir, "tests/t.rs", "use pkg::a::f;\n");
    write(dir, "tests/u.rs", "mod common;\n");
    write(dir, "tests/common/mod.rs", "use pkg::a;\n");
    write(dir, "tests/v/main.rs", "use pkg::b;\n");
    write(dir, "tests/w.rs", "fn main() {}\n");
    write(dir, "tests/x.rs", "use pkg::Foo;\n");
    build_grammar(dir, &path, &home);

    let query = |file: &str, extra: &[&str]| {
        stapel(dir)
            .args(["q", "tests", file])
            .args(extra)
            .env("HOME", &home)
            .assert()
    };
    let out = query("src/a.rs", &[]).success();
    assert_eq!(
        stdout_of(out),
        "test tests/t.rs\ntest tests/v/main.rs\n"
    );

    // Through `pkg::b` that uses `crate::a`: the `mod` edges of the crate root and of `u` are no edge.
    let out = query("src/b.rs", &[]).success();
    assert_eq!(stdout_of(out), "test tests/v/main.rs\n");

    // `use pkg::Foo` reaches the crate root only.
    let out = query("src/lib.rs", &[]).success();
    assert_eq!(stdout_of(out), "test tests/x.rs\n");

    // A file of `tests/common` is tested through the root that declares it.
    let out = query("tests/common/mod.rs", &[]).success();
    assert_eq!(stdout_of(out), "test tests/u.rs\n");

    // A root that reaches nothing, and a root as PATH: nothing.
    for file in ["tests/w.rs", "tests/t.rs"] {
        let out = query(file, &[]).code(1);
        assert_eq!(stdout_of(out), "");
    }

    let out = query("src/a.rs", &["--json"]).success();
    let array: serde_json::Value = serde_json::from_str(&stdout_of(out)).unwrap();
    assert_eq!(
        array,
        serde_json::json!([
            {"kind": "test", "path": "tests/t.rs", "line": null},
            {"kind": "test", "path": "tests/v/main.rs", "line": null},
        ])
    );
}

#[test]
fn system_tests() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let manifest = |name: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n")
    };

    // Package `my-tool` in folder `crates/x`: the binary of `src/main.rs` is named by the package, and
    // `src/bin/tool.rs` is `tool`; a second package `shared` is reached by the binary.
    let repo = git_repo();
    let dir = repo.path();
    write(dir, "crates/x/Cargo.toml", &manifest("my-tool"));
    write(
        dir,
        "crates/x/src/main.rs",
        "mod helper;\nuse shared::z;\nfn main() {}\n",
    );
    write(dir, "crates/x/src/helper.rs", "pub fn h() {}\n");
    write(dir, "crates/x/src/bin/tool.rs", "fn main() {}\n");
    write(dir, "crates/y/Cargo.toml", &manifest("shared"));
    write(dir, "crates/y/src/lib.rs", "pub fn z() {}\n");
    write(
        dir,
        "crates/y/tests/q.rs",
        "fn q() { let _ = env!(\"CARGO_BIN_EXE_my-tool\"); }\n",
    );
    write(
        dir,
        "crates/x/tests/s.rs",
        "fn s() { let _ = env!(\"CARGO_BIN_EXE_my-tool\"); }\n",
    );
    write(
        dir,
        "crates/x/tests/c.rs",
        "fn c() { Command::cargo_bin(\"my-tool\"); }\n",
    );
    write(
        dir,
        "crates/x/tests/m.rs",
        "fn m() { Command::new(cargo_bin!(\"my-tool\")); }\n",
    );
    write(
        dir,
        "crates/x/tests/n.rs",
        "fn n() {\n    Command::cargo_bin(\n        \"my-tool\",\n    );\n}\n",
    );
    write(dir, "crates/x/tests/h.rs", "mod common;\n");
    write(
        dir,
        "crates/x/tests/common/mod.rs",
        "pub const B: &str = env!(\"CARGO_BIN_EXE_my-tool\");\n",
    );
    write(
        dir,
        "crates/x/tests/e.rs",
        "fn e() { let _ = env!(\"CARGO_BIN_EXE_my-toolx\"); }\n",
    );
    write(
        dir,
        "crates/x/tests/o.rs",
        "fn o() { Command::cargo_bin(\"other\"); }\n",
    );
    write(
        dir,
        "crates/x/tests/t.rs",
        "fn t() { let _ = env!(\"CARGO_BIN_EXE_tool\"); }\n",
    );
    build_grammar(dir, &path, &home);
    let query = |dir: &Path, file: &str, extra: &[&str]| {
        stapel(dir)
            .args(["q", "tests", file])
            .args(extra)
            .env("HOME", &home)
            .assert()
    };
    let five = "system crates/x/tests/c.rs\nsystem crates/x/tests/h.rs\nsystem crates/x/tests/m.rs\n\
                system crates/x/tests/n.rs\nsystem crates/x/tests/s.rs\n";
    for file in ["crates/x/src/main.rs", "crates/y/src/lib.rs"] {
        let out = query(dir, file, &[]).success();
        assert_eq!(stdout_of(out), five, "{file}");
    }
    // The `mod` edge to `helper.rs` is no dependency of the binary.
    let out = query(dir, "crates/x/src/helper.rs", &[]).code(1);
    assert_eq!(stdout_of(out), "");
    let out = query(dir, "crates/x/src/bin/tool.rs", &[]).success();
    assert_eq!(stdout_of(out), "system crates/x/tests/t.rs\n");
    // The mention token is longer, names another binary or another package's root: nothing.
    for file in ["crates/x/tests/e.rs", "crates/x/tests/o.rs", "crates/y/tests/q.rs"] {
        let out = query(dir, file, &[]).code(1);
        assert_eq!(stdout_of(out), "", "{file}");
    }
    let out = query(dir, "crates/y/src/lib.rs", &["--json"]).success();
    let array: serde_json::Value = serde_json::from_str(&stdout_of(out)).unwrap();
    assert_eq!(array.as_array().unwrap().len(), 5);
    assert_eq!(
        array[0],
        serde_json::json!({"kind": "system", "path": "crates/x/tests/c.rs", "line": null})
    );

    // The same binary name in two packages: each root matches the binaries of its own package.
    let repo = git_repo();
    let dir = repo.path();
    for package in ["p", "q"] {
        write(dir, &format!("{package}/Cargo.toml"), &manifest(package));
        write(dir, &format!("{package}/src/bin/tool.rs"), "fn main() {}\n");
    }
    write(
        dir,
        "q/tests/t.rs",
        "fn t() { let _ = env!(\"CARGO_BIN_EXE_tool\"); }\n",
    );
    build_grammar(dir, &path, &home);
    let out = query(dir, "q/src/bin/tool.rs", &[]).success();
    assert_eq!(stdout_of(out), "system q/tests/t.rs\n");
    let out = query(dir, "p/src/bin/tool.rs", &[]).code(1);
    assert_eq!(stdout_of(out), "");

    // A root that imports PATH and mentions the binary is a `test` only.
    let repo = git_repo();
    let dir = repo.path();
    write(dir, "Cargo.toml", &manifest("pk"));
    write(dir, "src/lib.rs", "pub mod a;\n");
    write(dir, "src/a.rs", "pub fn f() {}\n");
    write(dir, "src/main.rs", "use pk::a;\nfn main() {}\n");
    write(
        dir,
        "tests/i.rs",
        "use pk::a;\nfn i() { let _ = env!(\"CARGO_BIN_EXE_pk\"); }\n",
    );
    write(
        dir,
        "tests/j.rs",
        "fn j() { let _ = env!(\"CARGO_BIN_EXE_pk\"); }\n",
    );
    build_grammar(dir, &path, &home);
    let out = query(dir, "src/a.rs", &[]).success();
    assert_eq!(stdout_of(out), "test tests/i.rs\nsystem tests/j.rs\n");
}

#[test]
fn bin_table_names() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let manifest = |name: &str, bin: &str, file: &str| {
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
             [[bin]]\nname = \"{bin}\"\npath = \"{file}\"\n"
        )
    };
    let repo = git_repo();
    let dir = repo.path();
    // `src/main.rs` named `tool` by its table: `pkg-cli` names nothing any more.
    write(dir, "cli/Cargo.toml", &manifest("pkg-cli", "tool", "src/main.rs"));
    write(dir, "cli/src/main.rs", "mod helper;\nfn main() {}\n");
    write(dir, "cli/src/helper.rs", "pub fn h() {}\n");
    write(dir, "cli/tests/a.rs", "fn a() { Command::cargo_bin(\"tool\"); }\n");
    write(dir, "cli/tests/b.rs", "fn b() { Command::cargo_bin(\"pkg-cli\"); }\n");
    // `src/bin/x.rs` named `two`: `x` names nothing.
    write(dir, "two/Cargo.toml", &manifest("pkg-two", "two", "src/bin/x.rs"));
    write(dir, "two/src/bin/x.rs", "fn main() {}\n");
    write(
        dir,
        "two/tests/c.rs",
        "fn c() { let _ = env!(\"CARGO_BIN_EXE_two\"); }\n",
    );
    write(
        dir,
        "two/tests/d.rs",
        "fn d() { let _ = env!(\"CARGO_BIN_EXE_x\"); }\n",
    );
    // A path outside the layout names no binary.
    write(dir, "far/Cargo.toml", &manifest("pkg-far", "far", "tools/far.rs"));
    write(dir, "far/src/lib.rs", "pub fn f() {}\n");
    write(dir, "far/tools/far.rs", "fn main() {}\n");
    write(
        dir,
        "far/tests/f.rs",
        "fn f() { let _ = env!(\"CARGO_BIN_EXE_far\"); }\n",
    );
    build_grammar(dir, &path, &home);
    let query = |file: &str| {
        stapel(dir)
            .args(["q", "tests", file])
            .env("HOME", &home)
            .assert()
    };
    let out = query("cli/src/main.rs").success();
    assert_eq!(stdout_of(out), "system cli/tests/a.rs\n");
    let out = query("cli/src/helper.rs").code(1);
    assert_eq!(stdout_of(out), "");
    let out = query("two/src/bin/x.rs").success();
    assert_eq!(stdout_of(out), "system two/tests/c.rs\n");
    for file in ["far/tools/far.rs", "far/src/lib.rs"] {
        let out = query(file).code(1);
        assert_eq!(stdout_of(out), "", "{file}");
    }
}

#[test]
fn bin_folder_main() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = git_repo();
    let dir = repo.path();
    let manifest = |name: &str, table: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{table}")
    };
    // `src/bin/tool/main.rs` is the binary `tool`, its module file is in its reach.
    write(dir, "p/Cargo.toml", &manifest("pkg-p", ""));
    write(dir, "p/src/bin/tool/main.rs", "mod helper;\nfn main() {}\n");
    write(dir, "p/src/bin/tool/helper.rs", "pub fn h() {}\n");
    write(
        dir,
        "p/tests/t.rs",
        "fn t() { let _ = env!(\"CARGO_BIN_EXE_tool\"); }\n",
    );
    // `[[bin]] name = "three"` on `src/bin/z/main.rs`: `z` names nothing.
    write(
        dir,
        "q/Cargo.toml",
        &manifest(
            "pkg-q",
            "\n[[bin]]\nname = \"three\"\npath = \"src/bin/z/main.rs\"\n",
        ),
    );
    write(dir, "q/src/bin/z/main.rs", "fn main() {}\n");
    write(
        dir,
        "q/tests/s.rs",
        "fn s() { let _ = env!(\"CARGO_BIN_EXE_three\"); }\n",
    );
    write(
        dir,
        "q/tests/u.rs",
        "fn u() { let _ = env!(\"CARGO_BIN_EXE_z\"); }\n",
    );
    build_grammar(dir, &path, &home);
    let query = |file: &str| {
        stapel(dir)
            .args(["q", "tests", file])
            .env("HOME", &home)
            .assert()
    };
    let out = query("p/src/bin/tool/main.rs").success();
    assert_eq!(stdout_of(out), "system p/tests/t.rs\n");
    let out = query("p/src/bin/tool/helper.rs").code(1);
    assert_eq!(stdout_of(out), "");
    let out = query("q/src/bin/z/main.rs").success();
    assert_eq!(stdout_of(out), "system q/tests/s.rs\n");
}

#[test]
fn bin_helper_files() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = git_repo();
    let dir = repo.path();
    let manifest = |name: &str, table: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{table}")
    };
    // A binary in a bin folder: the helper beside its root is in its reach.
    write(dir, "p/Cargo.toml", &manifest("pkg-p", ""));
    write(
        dir,
        "p/src/bin/tool/main.rs",
        "mod helper;\nfn main() { helper::h(); }\n",
    );
    write(dir, "p/src/bin/tool/helper.rs", "pub fn h() {}\n");
    write(
        dir,
        "p/tests/t.rs",
        "fn t() { let _ = env!(\"CARGO_BIN_EXE_tool\"); }\n",
    );
    // A `[[bin]]` root at `cli/src/main.rs`.
    write(
        dir,
        "cli/Cargo.toml",
        &manifest(
            "pkg-cli",
            "\n[[bin]]\nname = \"tool2\"\npath = \"src/main.rs\"\n",
        ),
    );
    write(
        dir,
        "cli/src/main.rs",
        "mod helper;\nfn main() { helper::h(); }\n",
    );
    write(dir, "cli/src/helper.rs", "pub fn h() {}\n");
    write(
        dir,
        "cli/tests/a.rs",
        "fn a() { let _ = env!(\"CARGO_BIN_EXE_tool2\"); }\n",
    );
    build_grammar(dir, &path, &home);
    let query = |file: &str| {
        stapel(dir)
            .args(["q", "tests", file])
            .env("HOME", &home)
            .assert()
    };
    let out = query("p/src/bin/tool/helper.rs").success();
    assert_eq!(stdout_of(out), "system p/tests/t.rs\n");
    let out = query("cli/src/helper.rs").success();
    assert_eq!(stdout_of(out), "system cli/tests/a.rs\n");
}

#[test]
fn help_names_kinds() {
    let work = git_repo();
    let help = |command: &str| {
        let out = stapel(work.path())
            .args(["q", command, "--help"])
            .assert()
            .success();
        // Wrapped lines joined, so a line break never splits a kind and its path.
        stdout_of(out).split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let tests = help("tests");
    for line in ["`unit <path>", "`test <path>", "`system <path>"] {
        assert!(tests.contains(line), "q tests --help lacks {line}: {tests}");
    }
    let impact = help("impact");
    for line in ["`dependent <path>", "`unit <path>", "`test <path>", "`system <path>"] {
        assert!(impact.contains(line), "q impact --help lacks {line}: {impact}");
    }
}
