//! STP-57: the target of `stapel pyramid`. No test runs a nested cargo build (STP-4).

mod common;

use common::stapel;
use std::path::{Path, PathBuf};

/// A fake cargo in `bin` that copies the library cargo built next to the test executable for the crate
/// of the manifest it runs in into the target folder of the build; returns the `PATH` that has it first.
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

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Appends `extra` to the `stapel.toml` of the repository that `stapel init` made in `dir`.
fn append_config(dir: &Path, extra: &str) {
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(extra);
    std::fs::write(&toml, text).unwrap();
}

/// The lines of `stapel pyramid` after the line `no-technique`.
fn after_no_technique(dir: &Path, home: &Path) -> Vec<String> {
    let out = stapel(dir)
        .arg("pyramid")
        .env("HOME", home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let text = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let at = text
        .lines()
        .position(|l| l.starts_with("no-technique "))
        .unwrap_or_else(|| panic!("no no-technique line in: {text}"));
    text.lines().skip(at + 1).map(str::to_string).collect()
}

/// A cargo project in a stapel repository with a grammar library built by the fake cargo.
fn project(home: &Path, path: &str, files: &[(&str, &str)]) -> tempfile::TempDir {
    let repo = common::stapel_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    for (rel, text) in files {
        write(dir, rel, text);
    }
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", path)
        .env("HOME", home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    repo
}

const GUARDS: &str =
    "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n";

#[test]
fn report_lines() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));

    // 3 unit tests and 1 library-api test: shares 75.0 and 25.0.
    let repo = project(
        &home,
        &path,
        &[
            ("src/lib.rs", "#[test]\nfn a() {}\n#[test]\nfn b() {}\n#[test]\nfn c() {}\n"),
            ("tests/plain.rs", "#[test]\nfn plain() {}\n"),
        ],
    );
    let dir = repo.path();
    assert_eq!(
        after_no_technique(dir, &home),
        Vec::<String>::new(),
        "no target, no target lines"
    );

    append_config(
        dir,
        &format!("{GUARDS}\n[pyramid.target]\nunit = [0, 60]\nsystem = [10, 20]\n"),
    );
    assert_eq!(
        after_no_technique(dir, &home),
        [
            "target unit 0-60 share 75.0 distance 15.0",
            "target component 0-100 share 0.0 distance 0.0",
            "target library-api 0-100 share 25.0 distance 0.0",
            "target system 10-20 share 0.0 distance 10.0",
            "target e2e 0-100 share 0.0 distance 0.0",
        ]
    );

    // A project of 0 tests with a level: every share is 0.0 and every distance is 0.
    let empty = project(&home, &path, &[("src/lib.rs", "pub fn f() {}\n")]);
    append_config(
        empty.path(),
        &format!("{GUARDS}\n[pyramid.target]\nunit = [30, 60]\n"),
    );
    assert_eq!(
        after_no_technique(empty.path(), &home),
        [
            "target unit 30-60 share 0.0 distance 0.0",
            "target component 0-100 share 0.0 distance 0.0",
            "target library-api 0-100 share 0.0 distance 0.0",
            "target system 0-100 share 0.0 distance 0.0",
            "target e2e 0-100 share 0.0 distance 0.0",
        ]
    );
}
