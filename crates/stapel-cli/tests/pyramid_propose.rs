//! STP-64: `stapel pyramid propose`. The grammar library comes from a fake cargo; no test runs a nested
//! cargo build (STP-4).

mod common;

use common::{git_in, stapel, stapel_repo};
use std::path::{Path, PathBuf};

/// A shipped data file, read at run time so that the asset is no build input of this test.
fn shipped(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A fake cargo in `bin` that copies the grammar library built next to the test executable into the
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

fn golden(name: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name);
    std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

#[test]
fn library_proposal() {
    let scratch = tempfile::tempdir().unwrap();
    let repo = stapel_repo();
    let dir = repo.path();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn a() {}\n#[test]\nfn b() {}\n#[test]\nfn c() {}\n",
    );
    // The target data of the shipped asset, as `stapel init` installs it.
    write(
        dir,
        ".stapel/config/test-kinds/targets.toml",
        &shipped("config/test-kinds/targets.toml"),
    );
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    git_in(dir, &["add", "-A"]);
    git_in(
        dir,
        &[
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-q",
            "-m",
            "fixture",
        ],
    );
    let before = git_in(dir, &["status", "--porcelain"]);

    let out = stapel(dir)
        .args(["pyramid", "propose"])
        .env("HOME", &home)
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert_eq!(stdout, golden("pyramid_propose_library.txt"));
    assert_eq!(git_in(dir, &["status", "--porcelain"]), before);
}

#[test]
fn detects_kinds() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let manifest = |extra: &str| {
        format!("[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{extra}")
    };
    let package = |extra: &str| format!("{{\"name\": \"pkg\", \"version\": \"1.0.0\"{extra}}}\n");
    let main = || ("src/main.rs", "fn main() {}\n".to_string());
    let lib = || ("src/lib.rs", String::new());
    // (runner, files, the kind that must be detected)
    let cases: Vec<(&str, Vec<(&str, String)>, &str)> = vec![
        ("cargo", vec![("Cargo.toml", manifest("")), main()], "program"),
        (
            "cargo",
            vec![
                ("Cargo.toml", manifest("\n[dependencies]\naxum = \"0.7\"\n")),
                lib(),
            ],
            "service",
        ),
        (
            "cargo",
            vec![
                ("Cargo.toml", manifest("\n[dependencies]\naxum-test = \"1\"\n")),
                lib(),
            ],
            "library",
        ),
        (
            "cargo",
            vec![
                ("Cargo.toml", manifest("\n[dev-dependencies]\naxum = \"0.7\"\n")),
                lib(),
            ],
            "library",
        ),
        (
            "cargo",
            vec![
                ("Cargo.toml", manifest("\n[dependencies]\naxum = \"0.7\"\n")),
                main(),
            ],
            "service",
        ),
        (
            "junit",
            vec![("package.json", package(", \"dependencies\": {\"react\": \"18\"}"))],
            "ui",
        ),
        (
            "junit",
            vec![("package.json", package(", \"dependencies\": {\"express\": \"4\"}"))],
            "service",
        ),
        (
            "junit",
            vec![("package.json", package(", \"bin\": \"cli.js\""))],
            "program",
        ),
        ("junit", vec![("package.json", package(""))], "library"),
        (
            "junit",
            vec![("package.json", package(", \"devDependencies\": {\"react\": \"18\"}"))],
            "library",
        ),
    ];
    for (n, (runner, files, kind)) in cases.iter().enumerate() {
        let repo = stapel_repo();
        let dir = repo.path();
        for (rel, text) in files {
            write(dir, rel, text);
        }
        write(
            dir,
            ".stapel/config/test-kinds/targets.toml",
            &shipped("config/test-kinds/targets.toml"),
        );
        if *runner == "junit" {
            let toml = dir.join(".stapel/stapel.toml");
            let mut text = std::fs::read_to_string(&toml).unwrap();
            text.push_str("\n[check]\nrunner = \"junit\"\ncommand = \"true\"\ntimeout_secs = 60\n");
            std::fs::write(toml, text).unwrap();
        } else {
            stapel(dir)
                .args(["grammar", "build"])
                .env("PATH", &path)
                .env("HOME", &home)
                .env_remove("STAPEL_CARGO_LOCK_HELD")
                .assert()
                .success();
        }
        git_in(dir, &["add", "-A"]);
        git_in(
            dir,
            &["-c", "user.email=test@example.invalid", "commit", "-q", "-m", "fixture"],
        );
        let out = stapel(dir)
            .args(["pyramid", "propose"])
            .env("HOME", &home)
            .assert()
            .success();
        let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        assert_eq!(
            stdout.lines().next().unwrap(),
            format!("kind: {kind} (detected)"),
            "case {n} ({runner})"
        );
    }
}

#[test]
fn kind_option() {
    let scratch = tempfile::tempdir().unwrap();
    let repo = stapel_repo();
    let dir = repo.path();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn a() {}\n#[test]\nfn b() {}\n#[test]\nfn c() {}\n",
    );
    write(
        dir,
        ".stapel/config/test-kinds/targets.toml",
        &shipped("config/test-kinds/targets.toml"),
    );
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    git_in(dir, &["add", "-A"]);
    git_in(
        dir,
        &["-c", "user.email=test@example.invalid", "commit", "-q", "-m", "fixture"],
    );
    let before = git_in(dir, &["status", "--porcelain"]);

    let out = stapel(dir)
        .args(["pyramid", "propose", "--kind", "service"])
        .env("HOME", &home)
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let expected = "kind: service (--kind)\n\
         tolerance 5\n\
         propose unit 40-80 share 100.0\n\
         propose component 10-40 share 0.0\n\
         propose library-api 0-30 share 0.0\n\
         propose system 5-30 share 0.0\n\
         propose e2e 0-10 share 0.0\n\
         write it: stapel pyramid set --kind service --reason \"<why this target fits>\"\n";
    assert_eq!(stdout, expected);
    assert_eq!(git_in(dir, &["status", "--porcelain"]), before);
}
