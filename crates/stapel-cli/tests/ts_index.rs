//! STP-52: `stapel index` for three languages. The libraries come from the dev-dependencies
//! `stapel-grammar-rust` and `stapel-grammar-typescript`, which cargo builds next to the test
//! executables; a fake `cargo` on `PATH` copies the one the build names where `stapel grammar build`
//! looks, so no test runs a nested cargo build (STP-4).

mod common;

use common::{git_repo, stapel};
use std::path::Path;

/// A fake cargo in `bin` that copies the library cargo built next to the test executable for the crate
/// of the manifest it runs in; returns the `PATH` that has it first.
fn fake_cargo_path(bin: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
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
    std::fs::create_dir_all(bin).unwrap();
    let script = format!(
        "#!/bin/sh\n\
         L=$(sed -n 's/^name = \"\\(.*\\)\"$/\\1/p' Cargo.toml | head -n 1 | tr - _)\n\
         T=target\n\
         while [ $# -gt 0 ]; do\n\
         \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
         \x20 shift\n\
         done\n\
         mkdir -p \"$T/release\"\n\
         cp '{deps}/lib'\"$L\".{ext} \"$T/release/lib$L.{ext}\" || exit 1\n\
         exit 0\n",
        deps = deps.display()
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    format!("{}:{}", bin.display(), std::env::var("PATH").unwrap())
}

/// A tree with `files`, both libraries built, and the output of `stapel index` in it.
fn index_of(files: &[(&str, &str)]) -> String {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
    }
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let out = stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .assert()
        .success();
    String::from_utf8(out.get_output().stdout.clone()).unwrap()
}

#[test]
fn counts_per_language() {
    let all = index_of(&[
        ("a.rs", "fn a() {}\n"),
        ("b.ts", "function f() {}\nclass C {}\n"),
        ("c.tsx", "function g() { return <div />; }\n"),
        ("d.js", "function h() {}\n"),
        ("e.py", "def e():\n    pass\n"),
    ]);
    assert_eq!(
        all,
        "rust: 1 files, 1 symbols\n\
         typescript: 1 files, 2 symbols\n\
         tsx: 2 files, 2 symbols\n\
         skipped: 1 files\n\
         syntax errors: 0 files\n"
    );

    let only_js = index_of(&[("d.js", "function h() {}\n")]);
    assert_eq!(
        only_js,
        "tsx: 1 files, 1 symbols\nskipped: 0 files\nsyntax errors: 0 files\n"
    );

    let only_ts = index_of(&[("b.ts", "function f() {}\nclass C {}\n")]);
    assert_eq!(
        only_ts,
        "typescript: 1 files, 2 symbols\nskipped: 0 files\nsyntax errors: 0 files\n"
    );
}
