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
         cp '{lib}' \"$T/release/libstapel_grammar_rust.{ext}\"\n\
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
