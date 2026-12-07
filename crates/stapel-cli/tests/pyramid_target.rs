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

/// A refusal of the target: exit 2, nothing on stdout, and the line `stapel: stapel.toml: <key>: <reason>`.
fn assert_refused(out: &std::process::Output, key: &str, reason: &str, what: &str) {
    assert_eq!(out.status.code(), Some(2), "{what}: {out:?}");
    assert!(out.stdout.is_empty(), "{what}: stdout {:?}", out.stdout);
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    let want = format!("stapel: stapel.toml: {key}: ");
    assert!(
        err.lines().any(|l| {
            l.starts_with(&want)
                && l.len() > want.len()
                && (reason.is_empty() || l[want.len()..] == *reason)
        }),
        "{what}: want {want}{reason} in {err:?}"
    );
}

#[test]
fn target_refusals() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    let original = std::fs::read_to_string(dir.join(".stapel/stapel.toml")).unwrap();
    let all_low = "unit = [0, 10]\ncomponent = [0, 10]\nlibrary-api = [0, 10]\nsystem = [0, 10]\ne2e = [0, 10]\n";
    let whole = "not a whole number from 0 to 100";
    // (the text after the original file, the key, the reason; an empty reason: any)
    let cases: Vec<(String, &str, &str)> = vec![
        (
            format!("{GUARDS}\n[pyramid.target]\nhuge = [0, 10]\n"),
            "pyramid.target.huge",
            "unknown level",
        ),
        (
            format!("{GUARDS}\n[pyramid.target]\nunit = [-1, 50]\n"),
            "pyramid.target.unit",
            whole,
        ),
        (
            format!("{GUARDS}\n[pyramid.target]\nunit = [10, 101]\n"),
            "pyramid.target.unit",
            whole,
        ),
        (
            format!("{GUARDS}\n[pyramid.target]\nunit = [10.5, 50]\n"),
            "pyramid.target.unit",
            whole,
        ),
        (
            format!("{GUARDS}\n[pyramid.target]\nunit = [\"1\", 50]\n"),
            "pyramid.target.unit",
            whole,
        ),
        (
            format!("{GUARDS}\n[pyramid.target]\nunit = [60, 40]\n"),
            "pyramid.target.unit",
            "low above high",
        ),
        (
            format!("{GUARDS}\n[pyramid.target]\nunit = [60, 90]\nsystem = [50, 60]\n"),
            "pyramid.target",
            "lows sum above 100",
        ),
        (
            format!("{GUARDS}\n[pyramid.target]\n{all_low}"),
            "pyramid.target",
            "highs sum below 100",
        ),
        (
            format!("{GUARDS}\n[pyramid]\ntolerance = 101\n[pyramid.target]\nunit = [0, 60]\n"),
            "pyramid.tolerance",
            whole,
        ),
        (
            format!("{GUARDS}\n[pyramid]\ntolerance = \"5\"\n[pyramid.target]\nunit = [0, 60]\n"),
            "pyramid.tolerance",
            whole,
        ),
        (
            "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[pyramid.target]\nunit = [0, 60]\n"
                .to_string(),
            "pyramid.target",
            "a target needs [guards] dir",
        ),
        (
            format!("{GUARDS}\n[pyramid.target]\nunit = 5\n"),
            "pyramid.target.unit",
            "",
        ),
    ];
    for (extra, key, reason) in &cases {
        std::fs::write(dir.join(".stapel/stapel.toml"), format!("{original}{extra}")).unwrap();
        let out = stapel(dir)
            .arg("pyramid")
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .output()
            .unwrap();
        assert_refused(&out, key, reason, &format!("pyramid {extra}"));
        for level in ["steps", "head", "full"] {
            let out = stapel(dir)
                .args(["check", "--level", level])
                .env("HOME", &home)
                .env_remove("STAPEL_CARGO_LOCK_HELD")
                .output()
                .unwrap();
            assert_refused(&out, key, reason, &format!("check --level {level} {extra}"));
        }
    }
}

#[test]
fn target_before_config() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    let original = std::fs::read_to_string(dir.join(".stapel/stapel.toml")).unwrap();
    let extra = "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ntiemout_secs = 5\n\n[guards]\ndir = \"guards\"\n\n[pyramid.target]\nunit = [60, 40]\n";
    std::fs::write(dir.join(".stapel/stapel.toml"), format!("{original}{extra}")).unwrap();
    let out = stapel(dir)
        .arg("pyramid")
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .output()
        .unwrap();
    assert_refused(&out, "pyramid.target.unit", "low above high", "pyramid");
}

// AC-2 (fix XMG-3): a valid target with `[guards] dir` and no `[check]` is refused with exit 2.
#[test]
fn target_needs_check() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    let original = std::fs::read_to_string(dir.join(".stapel/stapel.toml")).unwrap();
    let extra = "\n[guards]\ndir = \"guards\"\n\n[pyramid.target]\nunit = [0, 60]\n";
    std::fs::write(dir.join(".stapel/stapel.toml"), format!("{original}{extra}")).unwrap();
    let out = stapel(dir)
        .arg("pyramid")
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .output()
        .unwrap();
    assert_refused(&out, "pyramid.target", "a target needs [check]", "pyramid");
}

// AC-2 (fix XMG-4): `[pyramid] target = 5` is refused with exit 2 and the reason `is not a table`.
#[test]
fn target_not_a_table() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    let original = std::fs::read_to_string(dir.join(".stapel/stapel.toml")).unwrap();
    let extra = format!("{GUARDS}\n[pyramid]\ntarget = 5\n");
    std::fs::write(dir.join(".stapel/stapel.toml"), format!("{original}{extra}")).unwrap();
    let out = stapel(dir)
        .arg("pyramid")
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .output()
        .unwrap();
    assert_refused(&out, "pyramid.target", "is not a table", "pyramid");
    for level in ["steps", "head", "full"] {
        let out = stapel(dir)
            .args(["check", "--level", level])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .output()
            .unwrap();
        assert_refused(
            &out,
            "pyramid.target",
            "is not a table",
            &format!("check --level {level}"),
        );
    }
}

// AC-2 (fix CMG-3, XMG-2): `stapel check` refuses the target before another fault of the same file.
#[test]
fn check_target_before_config() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    let original = std::fs::read_to_string(dir.join(".stapel/stapel.toml")).unwrap();
    let extra = "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ntiemout_secs = 5\n\n[guards]\ndir = \"guards\"\n\n[pyramid.target]\nunit = [60, 40]\n";
    std::fs::write(dir.join(".stapel/stapel.toml"), format!("{original}{extra}")).unwrap();
    for level in ["steps", "head", "full"] {
        let out = stapel(dir)
            .args(["check", "--level", level])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .output()
            .unwrap();
        assert_refused(
            &out,
            "pyramid.target.unit",
            "low above high",
            &format!("check --level {level}"),
        );
    }
}
