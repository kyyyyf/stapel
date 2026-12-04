//! STP-50: the reach of `stapel q tests` and `stapel q impact`. The library comes from the dev-dependency
//! `stapel-grammar-rust`; a fake `cargo` on `PATH` copies it where `stapel grammar build` looks, so no test
//! runs a nested cargo build (STP-4).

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

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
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
    write(dir, "src/lib.rs", "mod a;\nmod c;\n");
    write(dir, "src/a.rs", "pub fn f() -> bool { true }\n");
    write(dir, "src/c.rs", "fn g() { assert!(crate::a::f()); }\n");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();

    // Build the index, then make it look like the one of the stapel before this ticket: the stamp
    // `extractor` 5 and no path rows for `src/c.rs`.
    stapel(dir)
        .args(["q", "impact", "src/a.rs"])
        .env("HOME", &home)
        .assert()
        .success();
    let index = dir.join(".stapel/index/index.json");
    let mut document: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&index).unwrap()).unwrap();
    document["extractor"] = serde_json::json!(5);
    document["files"]["src/c.rs"]["modules"] = serde_json::json!([]);
    std::fs::write(&index, serde_json::to_string(&document).unwrap()).unwrap();

    let out = stapel(dir)
        .args(["q", "impact", "src/a.rs"])
        .env("HOME", &home)
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(stderr.contains("index: 3 parsed"), "stderr: {stderr}");
    assert!(
        stdout.lines().any(|l| l == "dependent src/c.rs"),
        "stdout: {stdout}"
    );
}

#[test]
fn mentions_of_module_tree() {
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
    write(dir, "src/main.rs", "mod used;\nfn main() { used::f(); }\n");
    write(dir, "src/used.rs", "pub fn f() {}\n");
    // The root declares `mod common;` and calls nothing in it; the module file holds the mention.
    write(dir, "tests/h.rs", "mod common;\n");
    write(
        dir,
        "tests/common/mod.rs",
        "pub const B: &str = env!(\"CARGO_BIN_EXE_pkg\");\n",
    );
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    for file in ["src/main.rs", "src/used.rs"] {
        let out = stapel(dir)
            .args(["q", "tests", file])
            .env("HOME", &home)
            .assert()
            .success();
        let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        assert!(
            stdout.lines().any(|l| l == "system tests/h.rs"),
            "{file}: {stdout}"
        );
    }
}

#[test]
fn code_edges_only() {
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
    write(dir, "src/b.rs", "pub fn g() -> bool { true }\n");
    write(dir, "tests/t.rs", "use pkg::a::f;\n");
    write(dir, "tests/x.rs", "use pkg::Foo;\n");
    write(dir, "tests/u.rs", "mod common;\n");
    write(dir, "tests/common/mod.rs", "use pkg::b;\n");
    write(dir, "tests/p.rs", "fn p() { pkg::b::g(); }\n");
    write(dir, "tests/m.rs", "fn m() { assert!(pkg::b::g()); }\n");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let tests_of = |file: &str| {
        let out = stapel(dir)
            .args(["q", "tests", file])
            .env("HOME", &home)
            .assert()
            .success();
        String::from_utf8(out.get_output().stdout.clone()).unwrap()
    };
    assert_eq!(tests_of("src/b.rs"), "test tests/m.rs\ntest tests/p.rs\n");
    assert_eq!(tests_of("src/a.rs"), "test tests/t.rs\n");
    assert_eq!(tests_of("src/lib.rs"), "test tests/x.rs\n");
}

#[test]
fn binary_code_edges() {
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
    write(
        dir,
        "src/main.rs",
        "mod helper;\nmod used;\nfn main() { used::f(); }\n",
    );
    write(dir, "src/helper.rs", "pub fn h() {}\n");
    write(dir, "src/used.rs", "pub fn f() {}\n");
    write(
        dir,
        "tests/s.rs",
        "fn s() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n",
    );
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let query = |command: &str, file: &str| {
        let out = stapel(dir)
            .args(["q", command, file])
            .env("HOME", &home)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    assert_eq!(query("tests", "src/helper.rs"), "");
    assert_eq!(query("tests", "src/used.rs"), "system tests/s.rs\n");
    let helper = query("impact", "src/helper.rs");
    assert!(
        !helper.lines().any(|l| l == "dependent src/main.rs"),
        "helper: {helper}"
    );
    assert!(
        !helper.lines().any(|l| l.starts_with("system ")),
        "helper: {helper}"
    );
    let used = query("impact", "src/used.rs");
    assert!(
        used.lines().any(|l| l == "dependent src/main.rs"),
        "used: {used}"
    );
}

#[test]
fn test_code_edges() {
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
    write(
        dir,
        "src/lib.rs",
        "pub mod f;\nmod g;\nmod h;\nmod k;\nmod s;\n#[cfg(test)]\nmod util;\npub use s::k;\n",
    );
    write(dir, "src/main.rs", "mod util;\nfn main() {}\n");
    write(dir, "src/s.rs", "pub fn k() {}\n");
    write(
        dir,
        "src/f.rs",
        "pub fn f() {}\n#[cfg(test)]\nmod tests { use crate::s; }\n",
    );
    write(dir, "src/g.rs", "pub fn g() {}\n#[cfg(test)]\nmod t;\n");
    write(dir, "src/g/t.rs", "use crate::s::k;\n");
    write(dir, "src/h.rs", "pub fn h() {}\n#[cfg(test)]\nmod t;\n");
    write(dir, "src/h/t.rs", "mod deep;\n");
    write(dir, "src/h/t/deep.rs", "use crate::s;\n");
    write(
        dir,
        "src/k.rs",
        "use crate::s;\n#[cfg(test)]\nmod tests { use crate::s; }\n",
    );
    write(
        dir,
        "src/util.rs",
        "use crate::s;\n#[cfg(test)]\nmod tests { use crate::s; }\n",
    );
    write(dir, "tests/r.rs", "use pkg::f;\n");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let query = |command: &str, file: &str| {
        let out = stapel(dir)
            .args(["q", command, file])
            .env("HOME", &home)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    assert_eq!(
        query("impact", "src/s.rs"),
        "dependent src/k.rs\ndependent src/lib.rs\ndependent src/util.rs\nunit src/f.rs:3\nunit src/g/t.rs\nunit src/h/t.rs\nunit src/k.rs:3\nunit src/util.rs:3\n"
    );
    let tests = query("tests", "src/s.rs");
    for file in ["src/f.rs", "src/g.rs", "src/h.rs", "tests/r.rs"] {
        assert!(!tests.lines().any(|l| l.contains(file)), "{file}: {tests}");
    }
}

#[test]
fn test_code_paths() {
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
    write(
        dir,
        "src/lib.rs",
        "pub mod f;\nmod g;\nmod h;\nmod k;\nmod s;\n#[cfg(test)]\nmod util;\n",
    );
    write(dir, "src/main.rs", "mod util;\nfn main() {}\n");
    write(dir, "src/util.rs", "pub fn u() {}\n");
    write(dir, "src/s.rs", "pub fn k() {}\n");
    write(
        dir,
        "src/f.rs",
        "pub fn f() {}\n#[cfg(test)]\nmod tests { use crate::s; }\n",
    );
    write(dir, "src/g.rs", "pub fn g() {}\n#[cfg(test)]\nmod t;\n");
    write(dir, "src/g/t.rs", "use crate::s::k;\n");
    write(dir, "src/h.rs", "pub fn h() {}\n#[cfg(test)]\nmod t;\n");
    write(dir, "src/h/t.rs", "mod deep;\n");
    write(dir, "src/h/t/deep.rs", "use crate::s;\n");
    write(
        dir,
        "src/k.rs",
        "use crate::s;\n#[cfg(test)]\nmod tests { use crate::s; }\n",
    );
    write(dir, "tests/r.rs", "use pkg::f;\n");
    write(dir, "tests/u.rs", "mod common;\n");
    write(dir, "tests/common/mod.rs", "pub fn c() {}\n");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let query = |command: &str, file: &str| {
        let out = stapel(dir)
            .args(["q", command, file])
            .env("HOME", &home)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    for (file, line) in [
        ("tests/common/mod.rs", "test tests/u.rs"),
        ("src/g/t.rs", "unit src/g/t.rs"),
        ("src/h/t/deep.rs", "unit src/h/t.rs"),
    ] {
        for command in ["tests", "impact"] {
            let out = query(command, file);
            assert!(out.lines().any(|l| l == line), "{command} {file}: {out}");
            assert!(
                !out.lines().any(|l| l == "dependent tests/u.rs"),
                "{command} {file}: {out}"
            );
        }
    }
    for command in ["tests", "impact"] {
        let out = query(command, "src/util.rs");
        assert!(
            !out.lines().any(|l| l.starts_with("unit ")),
            "{command} src/util.rs: {out}"
        );
    }
}

#[test]
fn test_code_path_kinds() {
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
    write(dir, "src/lib.rs", "mod g;\nmod h;\nmod m;\nmod s;\n");
    write(dir, "src/s.rs", "pub fn k() -> bool { true }\n");
    write(
        dir,
        "src/m.rs",
        "pub fn m() {}\n#[cfg(test)]\nmod tests { fn t() { assert!(crate::s::k()); } }\n",
    );
    write(dir, "src/g.rs", "pub fn g() {}\n#[cfg(test)]\nmod t;\n");
    write(dir, "src/g/t.rs", "fn t() { crate::s::k(); }\n");
    write(dir, "src/h.rs", "pub fn h() {}\n#[cfg(test)]\nmod t;\n");
    write(dir, "src/h/t.rs", "mod deep;\n");
    write(dir, "src/h/t/deep.rs", "fn d() { crate::s::k(); }\n");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let query = |command: &str, file: &str| {
        let out = stapel(dir)
            .args(["q", command, file])
            .env("HOME", &home)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    assert_eq!(
        query("impact", "src/s.rs"),
        "unit src/g/t.rs\nunit src/h/t.rs\nunit src/m.rs:3\n"
    );
    let tests = query("tests", "src/s.rs");
    assert!(!tests.lines().any(|l| l.starts_with("unit ")), "{tests}");
    for file in ["src/g/t.rs", "src/h/t/deep.rs"] {
        for command in ["tests", "impact"] {
            let out = query(command, file);
            for gone in [
                "dependent src/g.rs",
                "dependent src/h/t.rs",
                "dependent src/h.rs",
            ] {
                assert!(!out.lines().any(|l| l == gone), "{command} {file}: {out}");
            }
        }
    }
}

#[test]
fn path_modules() {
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
    write(
        dir,
        "src/lib.rs",
        "mod x;\n#[path = \"other/z.rs\"]\nmod z;\n#[path = \"gone.rs\"]\nmod g;\n#[path = \"\"]\nmod e;\n#[path = \"../../../out.rs\"]\nmod o;\nfn l() { z::f(); }\n",
    );
    write(dir, "src/other/z.rs", "pub fn f() {}\n");
    write(
        dir,
        "src/x.rs",
        "#[cfg(test)]\n#[path = \"x_tests.rs\"]\nmod tests;\n#[path = \"impl/y.rs\"]\nmod y;\n#[path = \"/impl/q.rs\"]\nmod q;\nfn x() { y::f(); q::f(); }\n",
    );
    write(dir, "src/impl/q.rs", "pub fn f() {}\n");
    write(dir, "src/x_tests.rs", "fn t() {}\n");
    write(
        dir,
        "src/impl/y.rs",
        "pub mod w;\npub fn f() {}\nfn y() { w::k(); }\n",
    );
    write(dir, "src/impl/w.rs", "pub fn k() {}\n");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let query = |command: &str, file: &str| {
        let out = stapel(dir)
            .args(["q", command, file])
            .env("HOME", &home)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    for (command, file, line) in [
        ("tests", "src/x.rs", "unit src/x_tests.rs"),
        ("impact", "src/impl/y.rs", "dependent src/x.rs"),
        ("impact", "src/impl/w.rs", "dependent src/impl/y.rs"),
        ("impact", "src/other/z.rs", "dependent src/lib.rs"),
    ] {
        let out = query(command, file);
        assert!(out.lines().any(|l| l == line), "{command} {file}: {out}");
    }
    // An absolute literal names no module file.
    let out = query("impact", "src/impl/q.rs");
    assert!(!out.lines().any(|l| l == "dependent src/x.rs"), "{out}");
}

#[test]
fn path_module_misses() {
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
    write(
        dir,
        "src/lib.rs",
        "#[path = \"gone.rs\"]\nmod g;\n#[path = \"\"]\nmod e;\n#[path = \"../../../out.rs\"]\nmod o;\n#[cfg(test)]\n#[path = \"gone.rs\"]\nmod t;\nfn l() { g::f(); e::f(); o::f(); }\n",
    );
    for file in ["src/g.rs", "src/e.rs", "src/o.rs", "src/t.rs"] {
        write(dir, file, "pub fn f() {}\n");
    }
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let query = |command: &str, file: &str| {
        let out = stapel(dir)
            .args(["q", command, file])
            .env("HOME", &home)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    // A literal that names no file, an empty one and one that leaves the repository give no edge and
    // no fall-back to the name lookup.
    for file in ["src/g.rs", "src/e.rs", "src/o.rs", "src/t.rs"] {
        let out = query("impact", file);
        assert!(
            !out.lines().any(|l| l == "dependent src/lib.rs"),
            "impact {file}: {out}"
        );
        let out = query("tests", file);
        assert!(
            !out.lines().any(|l| l.starts_with("unit ")),
            "tests {file}: {out}"
        );
    }
}

#[test]
fn own_binary_mentions() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"my-tool\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/main.rs", "mod util;\nfn main() { util::f(); }\n");
    write(dir, "src/lib.rs", "pub fn l() {}\n");
    write(dir, "src/util.rs", "pub fn f() {}\n");
    write(
        dir,
        "tests/a.rs",
        "fn t() { Command::cargo_bin(env!(\"CARGO_PKG_NAME\")); }\n",
    );
    write(
        dir,
        "tests/b.rs",
        "fn t() { Command::cargo_bin( env!(\"CARGO_PKG_NAME\") ); }\n",
    );
    write(dir, "tests/c.rs", "fn t() { cargo_bin_cmd!(); }\n");
    write(dir, "tests/d.rs", "fn t() { cargo_bin_cmd!( ); }\n");
    write(dir, "tests/e.rs", "fn t() { cargo_bin_cmd!(\"my-tool\"); }\n");
    write(dir, "tests/f.rs", "fn t() { cargo_bin_cmd!(\"other\"); }\n");
    // The `env!` form stands in a file of the module tree of `s`, compiled into the root of `my-tool`:
    // a mention of `my-tool`. In `shared/src/lib.rs`, reached by `r`, it is a mention of `shared`.
    write(dir, "tests/r.rs", "fn t() { shared::s(); }\n");
    write(
        dir,
        "tests/s.rs",
        "#[path = \"../shared/src/helper.rs\"]\nmod helper;\n",
    );
    write(
        dir,
        "shared/Cargo.toml",
        "[package]\nname = \"shared\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(
        dir,
        "shared/src/lib.rs",
        "pub fn s() { Command::cargo_bin(env!(\"CARGO_PKG_NAME\")); }\n",
    );
    write(
        dir,
        "shared/src/helper.rs",
        "pub fn h() { Command::cargo_bin(env!(\"CARGO_PKG_NAME\")); }\n",
    );
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let out = stapel(dir)
        .args(["q", "tests", "src/util.rs"])
        .env("HOME", &home)
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    for root in ["a", "b", "c", "d", "e", "s"] {
        let line = format!("system tests/{root}.rs");
        assert!(stdout.lines().any(|l| l == line), "{line}: {stdout}");
    }
    for root in ["f", "r"] {
        let line = format!("system tests/{root}.rs");
        assert!(!stdout.lines().any(|l| l == line), "{line}: {stdout}");
    }
}
