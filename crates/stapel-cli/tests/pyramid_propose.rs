//! STP-64: `stapel pyramid propose`. The grammar library comes from a fake cargo; no test runs a nested
//! cargo build (STP-4).

mod common;

use common::{git_in, stapel, stapel_repo};
use std::path::Path;

/// A shipped data file, read at run time so that the asset is no build input of this test.
fn shipped(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

use stapel_testkit::fake_cargo_path;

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

#[test]
fn refusals() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let data = |unit: &str, extra: &str| {
        format!(
            "tolerance = 5\n[kind.library]\nunit = {unit}\ncomponent = [0, 30]\nlibrary-api = [10, 50]\n\
             system = [0, 20]\ne2e = [0, 10]\n{extra}"
        )
    };
    let repo = stapel_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "#[test]\nfn a() {}\n");
    write(dir, ".stapel/config/test-kinds/targets.toml", &data("[50, 90]", ""));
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
    let target = dir.join(".stapel/config/test-kinds/targets.toml");
    let all_small = data("[0, 10]", "")
        .replace("[0, 30]", "[0, 10]")
        .replace("[10, 50]", "[0, 10]")
        .replace("[0, 20]", "[0, 10]");
    // (case, data text or none, arguments, a word of the cause)
    let cases: Vec<(&str, Option<String>, Vec<&str>, &str)> = vec![
        ("--kind web", Some(data("[50, 90]", "")), vec!["--kind", "web"], "web"),
        ("no signal holds", Some(data("[50, 90]", "")), vec![], "--kind"),
        ("no target data", None, vec!["--kind", "library"], "targets.toml"),
        (
            "level huge",
            Some(data("[50, 90]", "huge = [0, 10]\n")),
            vec!["--kind", "library"],
            "huge",
        ),
        ("[90, 10]", Some(data("[90, 10]", "")), vec!["--kind", "library"], "low above high"),
        ("[0, 101]", Some(data("[0, 101]", "")), vec!["--kind", "library"], "0 to 100"),
        ("lows 120", Some(data("[100, 100]", "")), vec!["--kind", "library"], "lows"),
        ("highs 80", Some(all_small), vec!["--kind", "library"], "highs"),
    ];
    for (case, text, args, word) in &cases {
        match text {
            Some(text) => std::fs::write(&target, text).unwrap(),
            None => std::fs::remove_file(&target).unwrap(),
        }
        let before_case = git_in(dir, &["status", "--porcelain"]);
        let out = stapel(dir)
            .args(["pyramid", "propose"])
            .args(args)
            .env("HOME", &home)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "case {case}: exit code");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains(word), "case {case}: cause lacks {word}: {stderr}");
        assert!(out.stdout.is_empty(), "case {case}: stdout not empty");
        assert_eq!(
            git_in(dir, &["status", "--porcelain"]),
            before_case,
            "case {case}: wrote a file"
        );
    }

    // Junit without a package.json: no signal holds.
    let repo = stapel_repo();
    let dir = repo.path();
    write(dir, ".stapel/config/test-kinds/targets.toml", &data("[50, 90]", ""));
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[check]\nrunner = \"junit\"\ncommand = \"true\"\ntimeout_secs = 60\n");
    std::fs::write(toml, text).unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(
        dir,
        &["-c", "user.email=test@example.invalid", "commit", "-q", "-m", "fixture"],
    );
    let out = stapel(dir)
        .args(["pyramid", "propose"])
        .env("HOME", &home)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "case junit without package.json: exit code");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--kind"), "case junit without package.json: {stderr}");
    assert!(out.stdout.is_empty(), "case junit without package.json: stdout not empty");
}

#[test]
fn no_target_note() {
    const NOTE: &str = "note: no pyramid target; see stapel pyramid propose";
    const TARGET: &str = "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
                          [pyramid.target]\nunit = [0, 100]\n";
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let init_stderr = |dir: &Path| {
        let out = stapel(dir)
            .args(["init", "--prefix", "ABC"])
            .env("HOME", &home)
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    let pyramid_stderr = |dir: &Path| {
        let out = stapel(dir)
            .arg("pyramid")
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stderr).into_owned()
    };

    // Init in a project with no target, then again with one.
    let repo = common::git_repo();
    let dir = repo.path();
    assert!(init_stderr(dir).contains(NOTE), "init without a target");
    let toml = dir.join(".stapel/stapel.toml");
    let original = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(&toml, format!("{original}{TARGET}")).unwrap();
    assert!(!init_stderr(dir).contains(NOTE), "init with a target");
    std::fs::write(&toml, &original).unwrap();

    // The report of `stapel pyramid`.
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "#[test]\nfn a() {}\n");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    assert!(pyramid_stderr(dir).contains(NOTE), "pyramid without a target");
    std::fs::write(&toml, format!("{original}{TARGET}")).unwrap();
    assert!(!pyramid_stderr(dir).contains(NOTE), "pyramid with a target");
}

// STP-85 AC-2: a runner name that stapel does not know takes the rules of cargo here, so the kind of a
// cargo project is detected.
#[test]
fn unknown_runner_detects_as_cargo() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "#[test]\nfn a() {}\n");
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
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[check]\nrunner = \"jest\"\n");
    std::fs::write(toml, text).unwrap();
    git_in(dir, &["add", "-A"]);
    let out = stapel(dir)
        .args(["pyramid", "propose"])
        .env("HOME", &home)
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert_eq!(stdout.lines().next(), Some("kind: library (detected)"), "{stdout}");
}
