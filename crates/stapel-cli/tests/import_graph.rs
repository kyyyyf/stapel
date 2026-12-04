//! STP-47: the import graph the index stores as `files.<path>.imports`. The library comes from the
//! dev-dependency `stapel-grammar-rust`; a fake `cargo` on `PATH` copies it where `stapel grammar build`
//! looks, so no test runs a nested cargo build (STP-4).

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

/// The stored imports of `file`, as a list of paths.
fn imports_of(dir: &Path, file: &str) -> Vec<String> {
    let text = std::fs::read_to_string(dir.join(".stapel/index/index.json")).unwrap();
    let document: serde_json::Value = serde_json::from_str(&text).unwrap();
    let entry = &document["files"][file];
    assert!(entry.is_object(), "no entry for {file}");
    entry["imports"]
        .as_array()
        .unwrap_or_else(|| panic!("no imports stored for {file}"))
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

#[test]
fn mod_declarations() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();

    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
         [[bin]]\nname = \"cli\"\npath = \"src/cli.rs\"\n",
    );
    write(
        dir,
        "src/lib.rs",
        "mod x;\nmod main;\nmod inner {\n    mod y;\n}\nmod z {}\nmod gone;\nmod s;\nmod a;\nmod b;\n\
         fn t() { x::g(); }\n",
    );
    write(
        dir,
        "src/main.rs",
        "mod lib;\nmod main;\nmod cli;\nfn main() {}\n",
    );
    // An explicit target path is no crate root: `src/cli.rs` is a plain module of `src/main.rs`.
    write(dir, "src/cli.rs", "mod args;\n");
    write(dir, "src/cli/args.rs", "");
    write(dir, "src/args.rs", "");
    // `x.rs` wins over `x/mod.rs`.
    write(dir, "src/x.rs", "");
    write(dir, "src/x/mod.rs", "");
    // `src/lib.rs` is a crate root: its module folder is `src/`, also when `src/main.rs` enters it.
    write(dir, "src/lib/x.rs", "");
    write(dir, "src/inner/y.rs", "");
    write(dir, "src/a/mod.rs", "mod c;\nmod mod;\n");
    write(dir, "src/a/c.rs", "");
    write(dir, "src/b.rs", "mod x;\n");
    write(dir, "src/b/x.rs", "");
    write(dir, "tests/it/main.rs", "mod helpers;\n");
    write(dir, "tests/it/helpers.rs", "");
    // A symlinked module file is skipped, so `mod s;` gives no edge.
    write(dir, "src/real.rs", "");
    std::os::unix::fs::symlink("real.rs", dir.join("src/s.rs")).unwrap();

    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .timeout(std::time::Duration::from_secs(60))
        .assert()
        .success();

    assert_eq!(
        imports_of(dir, "src/lib.rs"),
        [
            "src/a/mod.rs",
            "src/b.rs",
            "src/inner/y.rs",
            "src/main.rs",
            "src/x.rs"
        ]
    );
    // `mod main;` in `src/main.rs` and `mod mod;` in `src/a/mod.rs` add no edge to the file itself.
    assert_eq!(imports_of(dir, "src/main.rs"), ["src/cli.rs", "src/lib.rs"]);
    assert_eq!(imports_of(dir, "src/cli.rs"), ["src/cli/args.rs"]);
    assert_eq!(imports_of(dir, "src/a/mod.rs"), ["src/a/c.rs"]);
    assert_eq!(imports_of(dir, "src/b.rs"), ["src/b/x.rs"]);
    assert_eq!(
        imports_of(dir, "tests/it/main.rs"),
        ["tests/it/helpers.rs"]
    );
    assert!(imports_of(dir, "src/x.rs").is_empty());

    // The query refreshes the same graph and ends.
    stapel(dir)
        .args(["q", "symbol", "main"])
        .env("HOME", &home)
        .timeout(std::time::Duration::from_secs(60))
        .assert()
        .success();
    assert_eq!(imports_of(dir, "src/main.rs"), ["src/cli.rs", "src/lib.rs"]);
}

#[test]
fn crate_paths() {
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
    write(
        dir,
        "src/lib.rs",
        "mod a;\nmod d;\nmod e;\nmod f;\nmod g;\nmod h;\nmod i;\nmod m;\npub struct Foo;\n\
         fn t() { crate::a::b::f(); }\n",
    );
    write(
        dir,
        "src/a.rs",
        "mod b;\nmod x;\nmod tests {\n    use super::*;\n}\n",
    );
    write(
        dir,
        "src/a/b.rs",
        "use crate::Foo;\nfn g() { super::x::h(); super::y(); }\n",
    );
    write(dir, "src/a/x.rs", "");
    write(dir, "src/d.rs", "fn g() { super::super::z(); }\n");
    write(dir, "src/e.rs", "fn t() { self::super::w(); }\n");
    write(
        dir,
        "src/f.rs",
        "mod a;\nfn t() { ::a::f(); ::std::fs::read(\"\"); }\n",
    );
    write(dir, "src/f/a.rs", "");
    write(dir, "src/g.rs", "pub(in crate::h) fn v() {}\n");
    write(dir, "src/h.rs", "");
    write(
        dir,
        "src/i.rs",
        "fn k() { let _ = crate::m::S { v: 1 }; }\n",
    );
    write(dir, "src/m.rs", "pub struct S { pub v: u8 }\n");

    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .timeout(std::time::Duration::from_secs(60))
        .assert()
        .success();

    assert_eq!(
        imports_of(dir, "src/lib.rs"),
        [
            "src/a.rs",
            "src/a/b.rs",
            "src/d.rs",
            "src/e.rs",
            "src/f.rs",
            "src/g.rs",
            "src/h.rs",
            "src/i.rs",
            "src/m.rs"
        ]
    );
    assert_eq!(imports_of(dir, "src/a.rs"), ["src/a/b.rs", "src/a/x.rs"]);
    assert_eq!(
        imports_of(dir, "src/a/b.rs"),
        ["src/a.rs", "src/a/x.rs", "src/lib.rs"]
    );
    assert!(imports_of(dir, "src/d.rs").is_empty());
    assert_eq!(imports_of(dir, "src/e.rs"), ["src/lib.rs"]);
    assert_eq!(imports_of(dir, "src/f.rs"), ["src/f/a.rs"]);
    assert!(imports_of(dir, "src/g.rs").is_empty());
    assert_eq!(imports_of(dir, "src/i.rs"), ["src/m.rs"]);
}

#[test]
fn relative_paths() {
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
    write(
        dir,
        "src/main.rs",
        "mod fail;\nmod cli;\nmod gone;\nmod lead;\nuse fail::Fail;\n\
         struct S;\nimpl S {\n    fn new() -> S { S }\n    fn m() -> S { Self::new() }\n}\n\
         fn main() {\n    cli::sub::run();\n    std::fs::read(\"\");\n    let _ = String::from(\"\");\n\
         \x20   let _ = fail::Kind::A;\n    gone::f();\n}\n",
    );
    write(dir, "src/fail.rs", "pub struct Fail;\npub enum Kind { A }\n");
    write(dir, "src/cli.rs", "mod sub;\n");
    write(dir, "src/cli/sub.rs", "pub fn run() {}\n");
    write(
        dir,
        "src/lead.rs",
        "mod deep;\nfn t() { ::deep::inner::f(); }\n",
    );
    write(dir, "src/lead/deep.rs", "mod inner;\n");
    write(dir, "src/lead/deep/inner.rs", "");

    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .timeout(std::time::Duration::from_secs(60))
        .assert()
        .success();

    assert_eq!(
        imports_of(dir, "src/main.rs"),
        ["src/cli.rs", "src/cli/sub.rs", "src/fail.rs", "src/lead.rs"]
    );
    assert_eq!(imports_of(dir, "src/lead.rs"), ["src/lead/deep.rs"]);
}

#[test]
fn workspace_paths() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();

    let manifest = |name: &str, extra: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{extra}")
    };
    // A virtual root manifest has no `[package]`.
    write(
        dir,
        "Cargo.toml",
        "[workspace]\nmembers = [\"pkg-a\", \"pkg-b\"]\n",
    );
    write(dir, "pkg-a/Cargo.toml", &manifest("pkg-a", ""));
    write(dir, "pkg-a/src/lib.rs", "pub mod m;\n");
    write(dir, "pkg-a/src/m.rs", "");
    write(dir, "pkg-a/tests/t.rs", "use pkg_a::m;\n");
    write(dir, "pkg-b/Cargo.toml", &manifest("pkg-b", ""));
    write(
        dir,
        "pkg-b/src/lib.rs",
        "fn t() {\n    pkg_a::m::f();\n    other::o::g();\n    pkg_g::o::g();\n    pkg_h::x();\n\
         \x20   bad::x();\n    pkg_c::k::f();\n    dup::x::f();\n    ::pkg_a::m::f();\n}\n",
    );
    // `[lib] name` wins over the package name.
    write(
        dir,
        "pkg-g/Cargo.toml",
        &manifest("pkg-g", "\n[lib]\nname = \"other\"\n"),
    );
    write(dir, "pkg-g/src/lib.rs", "pub mod o;\n");
    write(dir, "pkg-g/src/o.rs", "");
    // A package with only `src/main.rs` has no library.
    write(dir, "pkg-h/Cargo.toml", &manifest("pkg-h", ""));
    write(dir, "pkg-h/src/main.rs", "mod x;\nfn main() {}\n");
    write(dir, "pkg-h/src/x.rs", "");
    // A manifest that is not TOML is no package.
    write(dir, "bad/Cargo.toml", "not = [toml\n");
    write(dir, "bad/src/lib.rs", "pub mod x;\n");
    write(dir, "bad/src/x.rs", "");
    // A bin-only package and one library of the same library name: one library.
    write(dir, "pkg-c/Cargo.toml", &manifest("pkg-c", ""));
    write(dir, "pkg-c/src/main.rs", "fn main() {}\n");
    write(
        dir,
        "pkg-d/Cargo.toml",
        &manifest("pkg-d", "\n[lib]\nname = \"pkg_c\"\n"),
    );
    write(dir, "pkg-d/src/lib.rs", "pub mod k;\n");
    write(dir, "pkg-d/src/k.rs", "");
    // Two libraries of one name: no start.
    write(dir, "dup/Cargo.toml", &manifest("dup", ""));
    write(dir, "dup/src/lib.rs", "pub mod x;\n");
    write(dir, "dup/src/x.rs", "");
    write(dir, "fixtures/dup/Cargo.toml", &manifest("dup", ""));
    write(dir, "fixtures/dup/src/lib.rs", "pub mod x;\n");
    write(dir, "fixtures/dup/src/x.rs", "");
    // A child module of the library name wins.
    write(dir, "pkg-w/Cargo.toml", &manifest("pkg-w", ""));
    write(dir, "pkg-w/src/lib.rs", "mod pkg_a;\nfn t() { pkg_a::z(); }\n");
    write(dir, "pkg-w/src/pkg_a.rs", "");

    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .timeout(std::time::Duration::from_secs(60))
        .assert()
        .success();

    assert_eq!(
        imports_of(dir, "pkg-b/src/lib.rs"),
        ["pkg-a/src/m.rs", "pkg-d/src/k.rs", "pkg-g/src/o.rs"]
    );
    assert_eq!(imports_of(dir, "pkg-a/tests/t.rs"), ["pkg-a/src/m.rs"]);
    assert_eq!(imports_of(dir, "pkg-w/src/lib.rs"), ["pkg-w/src/pkg_a.rs"]);
}

#[test]
fn shared_files() {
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
    write(dir, "src/lib.rs", "");
    // One file under two crate roots: `super` is `tests/a.rs` for one root, `tests/b.rs` for the other.
    write(dir, "tests/a.rs", "mod common;\n");
    write(dir, "tests/b.rs", "mod common;\n");
    write(
        dir,
        "tests/common/mod.rs",
        "mod helper;\nfn g() { super::x(); }\n",
    );
    write(dir, "tests/common/helper.rs", "");

    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .timeout(std::time::Duration::from_secs(60))
        .assert()
        .success();

    assert_eq!(
        imports_of(dir, "tests/common/mod.rs"),
        ["tests/a.rs", "tests/b.rs", "tests/common/helper.rs"]
    );
    assert_eq!(imports_of(dir, "tests/a.rs"), ["tests/common/mod.rs"]);
    assert_eq!(imports_of(dir, "tests/b.rs"), ["tests/common/mod.rs"]);
}

#[test]
fn unreached_files() {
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
    write(dir, "src/lib.rs", "mod x;\n");
    write(dir, "src/x.rs", "");
    // No `mod loose;` anywhere: the file is outside the module tree.
    write(dir, "src/loose.rs", "mod q;\nfn t() { crate::x::f(); }\n");
    write(dir, "src/loose/q.rs", "");

    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .timeout(std::time::Duration::from_secs(60))
        .assert()
        .success();

    assert_eq!(imports_of(dir, "src/loose.rs"), ["src/loose/q.rs"]);
    assert_eq!(imports_of(dir, "src/lib.rs"), ["src/x.rs"]);
}

#[test]
fn graph_follows_the_tree() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    let index = |dir: &Path| {
        stapel(dir)
            .arg("index")
            .env("HOME", &home)
            .timeout(std::time::Duration::from_secs(60))
            .assert()
            .success();
    };

    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "mod x;\n");

    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    index(dir);
    // No `src/x.rs` yet: no edge.
    assert!(imports_of(dir, "src/lib.rs").is_empty());

    // Add the file; `src/lib.rs` is unchanged.
    write(dir, "src/x.rs", "");
    index(dir);
    assert_eq!(imports_of(dir, "src/lib.rs"), ["src/x.rs"]);

    // A second query with no change stores the same imports.
    index(dir);
    assert_eq!(imports_of(dir, "src/lib.rs"), ["src/x.rs"]);

    // Remove the file.
    std::fs::remove_file(dir.join("src/x.rs")).unwrap();
    index(dir);
    assert!(imports_of(dir, "src/lib.rs").is_empty());
}

#[test]
fn graph_follows_cargo_toml() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    let index = |dir: &Path| {
        stapel(dir)
            .arg("index")
            .env("HOME", &home)
            .timeout(std::time::Duration::from_secs(60))
            .assert()
            .success();
    };
    let manifest = |name: &str, extra: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{extra}")
    };

    write(
        dir,
        "Cargo.toml",
        "[workspace]\nmembers = [\"pkg-a\", \"pkg-b\"]\n",
    );
    write(dir, "pkg-a/Cargo.toml", &manifest("pkg-a", ""));
    write(dir, "pkg-a/src/lib.rs", "pub mod m;\n");
    write(dir, "pkg-a/src/m.rs", "");
    write(dir, "pkg-b/Cargo.toml", &manifest("pkg-b", ""));
    write(dir, "pkg-b/src/lib.rs", "fn t() {\n    pkg_a::m::f();\n}\n");

    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    index(dir);
    assert_eq!(imports_of(dir, "pkg-b/src/lib.rs"), ["pkg-a/src/m.rs"]);

    // Rename the package: `pkg_a` names no library any more.
    write(dir, "pkg-a/Cargo.toml", &manifest("pkg-z", ""));
    index(dir);
    assert!(imports_of(dir, "pkg-b/src/lib.rs").is_empty());

    // Set the library name back through `[lib] name`.
    write(
        dir,
        "pkg-a/Cargo.toml",
        &manifest("pkg-z", "\n[lib]\nname = \"pkg_a\"\n"),
    );
    index(dir);
    assert_eq!(imports_of(dir, "pkg-b/src/lib.rs"), ["pkg-a/src/m.rs"]);
}
