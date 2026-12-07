//! STP-51: `stapel pyramid`. The kinds of the tests come from the rule file
//! `.stapel/config/test-kinds/cargo.toml`; no test runs a nested cargo build (STP-4).

mod common;

use common::{git_repo, stapel};
use std::path::{Path, PathBuf};

const RULE_FILE: &str = ".stapel/config/test-kinds/cargo.toml";

/// The shipped rule file, as `stapel init` installs it. Read at run time, so that the asset is no
/// build input of this test (STP-6 AC-4).
fn shipped_rules() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A fake cargo in `bin` that copies the library cargo built next to the test executable for the crate
/// of the manifest it runs in into the target folder of the build; returns the `PATH` that has it
/// first. No test runs a nested build (STP-4).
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

/// The standard output lines of `stapel pyramid ARGS` that succeeds.
fn report(dir: &Path, home: &Path, args: &[&str]) -> Vec<String> {
    let out = stapel(dir)
        .arg("pyramid")
        .args(args)
        .env("HOME", home)
        .assert()
        .success();
    String::from_utf8(out.get_output().stdout.clone())
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

fn write_rules(dir: &Path, text: &str) {
    let path = dir.join(RULE_FILE);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// `stapel pyramid` must refuse: exit 2, nothing on stdout, and the message that names the rule file.
fn assert_refused(dir: &Path, case: &str) {
    assert_refused_naming(dir, RULE_FILE, case);
}

/// Like `assert_refused`, the message naming the rule file `file`.
fn assert_refused_naming(dir: &Path, file: &str, case: &str) {
    let out = stapel(dir).arg("pyramid").assert().code(2);
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert_eq!(stdout, "", "{case}: stdout");
    let prefix = format!("stapel: test kinds: {file}: ");
    assert!(
        stderr.starts_with(&prefix) && stderr.trim_end().len() > prefix.len(),
        "{case}: stderr {stderr:?}"
    );
}

#[test]
fn rule_file_refusals() {
    let long = "a".repeat(33);
    let cases: Vec<(&str, String)> = vec![
        ("not toml", "levels = [\n".to_string()),
        (
            "level twice",
            "levels = [\"unit\", \"unit\"]\ntechniques = [\"example\"]\n".to_string(),
        ),
        (
            "in both lists",
            "levels = [\"unit\"]\ntechniques = [\"unit\"]\n".to_string(),
        ),
        (
            "name dash",
            "levels = [\"-\"]\ntechniques = [\"example\"]\n".to_string(),
        ),
        (
            "name no-level",
            "levels = [\"no-level\"]\ntechniques = [\"example\"]\n".to_string(),
        ),
        (
            "name upper",
            "levels = [\"Unit\"]\ntechniques = [\"example\"]\n".to_string(),
        ),
        (
            "name too long",
            format!("levels = [\"{long}\"]\ntechniques = [\"example\"]\n"),
        ),
        (
            "rule of an unknown level",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[level]]\nname = \"huge\"\nplace = \"src\"\n"
                .to_string(),
        ),
        (
            "unknown condition key",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[level]]\nname = \"unit\"\ncolour = \"x\"\n"
                .to_string(),
        ),
        (
            "unknown place",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[level]]\nname = \"unit\"\nplace = \"benches\"\n"
                .to_string(),
        ),
        (
            "empty call_prefix",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[technique]]\nname = \"example\"\ncall_prefix = \"\"\n"
                .to_string(),
        ),
        (
            "level rule named as a technique",
            "levels = [\"unit\"]\ntechniques = [\"golden\"]\n[[level]]\nname = \"golden\"\nplace = \"src\"\n"
                .to_string(),
        ),
        (
            "technique rule with no name",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[technique]]\ncall_prefix = \"golden\"\n"
                .to_string(),
        ),
        (
            "levels empty",
            "levels = []\ntechniques = [\"example\"]\n".to_string(),
        ),
        (
            "techniques empty",
            "levels = [\"unit\"]\ntechniques = []\n".to_string(),
        ),
        (
            "no techniques",
            "levels = [\"unit\"]\n".to_string(),
        ),
        (
            "unknown top-level key",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\ncolour = 1\n".to_string(),
        ),
        (
            "name is a number",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[level]]\nname = 1\n".to_string(),
        ),
        (
            "binary_mention is a string",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[level]]\nname = \"unit\"\nbinary_mention = \"yes\"\n"
                .to_string(),
        ),
        (
            "technique not listed",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[technique]]\nname = \"golden\"\n"
                .to_string(),
        ),
        (
            "glob empty",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[level]]\nname = \"unit\"\npath = \"\"\n"
                .to_string(),
        ),
        (
            "glob dot slash",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[level]]\nname = \"unit\"\npath = \"./a\"\n"
                .to_string(),
        ),
        (
            "glob bracket",
            "levels = [\"unit\"]\ntechniques = [\"example\"]\n[[technique]]\nname = \"example\"\npath = \"a/[b]\"\n"
                .to_string(),
        ),
    ];
    for (case, text) in &cases {
        let repo = git_repo();
        write_rules(repo.path(), text);
        assert_refused(repo.path(), case);
    }

    // The same refusals of the rule file of the junit runner name `junit.toml`; there the conditions
    // `place`, `in_macro` and `binary_mention` are refused too.
    let junit_file = ".stapel/config/test-kinds/junit.toml";
    let head = "levels = [\"unit\"]\ntechniques = [\"example\"]\n";
    let junit_cases: Vec<(&str, String)> = vec![
        ("junit levels empty", "levels = []\ntechniques = [\"example\"]\n".to_string()),
        ("junit techniques empty", "levels = [\"unit\"]\ntechniques = []\n".to_string()),
        ("junit no techniques", "levels = [\"unit\"]\n".to_string()),
        ("junit unknown key", format!("{head}colour = 1\n")),
        ("junit name is a number", format!("{head}[[level]]\nname = 1\n")),
        (
            "junit binary_mention is a string",
            format!("{head}[[level]]\nname = \"unit\"\nbinary_mention = \"yes\"\n"),
        ),
        (
            "junit technique not listed",
            format!("{head}[[technique]]\nname = \"golden\"\n"),
        ),
        ("junit glob empty", format!("{head}[[level]]\nname = \"unit\"\npath = \"\"\n")),
        ("junit glob dot slash", format!("{head}[[level]]\nname = \"unit\"\npath = \"./a\"\n")),
        (
            "junit glob bracket",
            format!("{head}[[technique]]\nname = \"example\"\npath = \"a/[b]\"\n"),
        ),
        ("junit place", format!("{head}[[level]]\nname = \"unit\"\nplace = \"src\"\n")),
        (
            "junit in_macro",
            format!("{head}[[technique]]\nname = \"example\"\nin_macro = \"m\"\n"),
        ),
        (
            "junit binary_mention",
            format!("{head}[[level]]\nname = \"unit\"\nbinary_mention = true\n"),
        ),
    ];
    for (case, text) in &junit_cases {
        let repo = common::stapel_repo();
        let toml = repo.path().join(".stapel/stapel.toml");
        let mut config = std::fs::read_to_string(&toml).unwrap();
        config.push_str(
            "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n",
        );
        std::fs::write(&toml, config).unwrap();
        write(repo.path(), junit_file, text);
        assert_refused_naming(repo.path(), junit_file, case);
    }

    // The rule file is missing, and so is the grammar library: the rule file message.
    let repo = git_repo();
    std::fs::write(repo.path().join("lib.rs"), "#[test]\nfn a() {}\n").unwrap();
    assert_refused(repo.path(), "missing");

    // A folder at the rule file path.
    let repo = git_repo();
    std::fs::create_dir_all(repo.path().join(RULE_FILE)).unwrap();
    assert_refused(repo.path(), "folder");
}

#[test]
fn rules_are_data() {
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
    write(dir, "src/lib.rs", "pub fn f() {}\n#[test]\nfn u() {}\n");
    write(dir, "tests/l.rs", "#[test]\nfn a() {}\n#[test]\nfn b() {}\n");
    write_rules(dir, &shipped_rules());
    build_grammar(dir, &path, &home);

    // The shipped rules: the test of `src/` is `unit`, those of `tests/` are `library-api`.
    let lines = report(dir, &home, &[]);
    for want in [
        "level unit 1",
        "level component 0",
        "level library-api 2",
        "level system 0",
        "level e2e 0",
    ] {
        assert!(lines.iter().any(|l| l == want), "{want}: {lines:?}");
    }

    // The rule file edited, no code change: the place `tests` gives `component`.
    let edited = shipped_rules().replace("name = \"library-api\"", "name = \"component\"");
    assert_ne!(edited, shipped_rules());
    write_rules(dir, &edited);
    let lines = report(dir, &home, &[]);
    for want in [
        "level unit 1",
        "level component 2",
        "level library-api 0",
        "level system 0",
        "level e2e 0",
    ] {
        assert!(lines.iter().any(|l| l == want), "{want}: {lines:?}");
    }

    // `--list` names each test with its level first; the technique between varies with later steps.
    let lines = report(dir, &home, &["--list"]);
    for want in [" tests/l.rs:2 a", " tests/l.rs:4 b"] {
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("component ") && l.ends_with(want)),
            "{want}: {lines:?}"
        );
    }
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("unit ") && l.ends_with(" src/lib.rs:3 u")),
        "{lines:?}"
    );
}

#[test]
fn no_grammar_library() {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "pub fn f() {}\n#[test]\nfn u() {}\n");
    write_rules(dir, &shipped_rules());

    // No grammar library was built: the refusal of `stapel q`, exit 2, nothing on stdout.
    let out = stapel(dir)
        .arg("pyramid")
        .env("HOME", &home)
        .assert()
        .code(2);
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert_eq!(stdout, "");
    assert!(
        stderr.contains("stapel: no grammar library for rust: run stapel grammar build"),
        "stderr: {stderr}"
    );
}

#[test]
fn typescript_library_missing() {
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
    write(dir, "src/lib.rs", "pub fn f() {}\n#[test]\nfn u() {}\n");
    write(dir, "web/a.ts", "export function f() {}\n");
    write_rules(dir, &shipped_rules());
    build_grammar(dir, &path, &home);
    let grammars = dir.join(".git/stapel/grammars");
    let folder = std::fs::read_dir(&grammars)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let remove = |prefix: &str| {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let record = entry.unwrap().path();
            let name = record.file_name().unwrap().to_string_lossy().to_string();
            if name.starts_with(prefix) && name.ends_with(".json") {
                std::fs::remove_file(record).unwrap();
            }
        }
    };

    // No `typescript` record: the Rust tests are counted, no `typescript` line, exit 0.
    remove("typescript-");
    let out = stapel(dir)
        .arg("pyramid")
        .env("HOME", &home)
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(!stdout.contains("typescript"), "stdout: {stdout}");
    assert!(!stderr.contains("typescript"), "stderr: {stderr}");
    assert!(stdout.contains('1'), "stdout: {stdout}");

    // No `rust` record: refused, exit 2.
    remove("rust-");
    let out = stapel(dir).arg("pyramid").env("HOME", &home).assert().code(2);
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert_eq!(stdout, "");
    assert!(
        stderr.contains("stapel: no grammar library for rust: run stapel grammar build"),
        "stderr: {stderr}"
    );
}

#[test]
fn tests_found() {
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
        "pub mod cli;\n\
         #[test]\nfn a() {}\n\
         fn helper() {}\n\
         #[cfg(test)]\nmod tests {\n    #[test]\n    fn b() {}\n    mod deep {\n        #[test]\n        fn c() {}\n    }\n}\n\
         #[cfg(test)]\nmod t;\n\
         struct S;\nimpl S {\n    #[test]\n    fn m() {}\n}\n\
         #[tokio::test]\nasync fn t() {}\n\
         mod m1 {\n    #[test]\n    fn same() {}\n}\n\
         mod m2 {\n    #[test]\n    fn same() {}\n}\n",
    );
    write(
        dir,
        "src/t.rs",
        "#[cfg(test)]\nmod inner {\n    #[test]\n    fn d() {}\n}\n",
    );
    write(dir, "src/main.rs", "mod cli;\nfn main() {}\n");
    write(dir, "src/cli.rs", "#[test]\nfn y() {}\n");
    write(
        dir,
        "tests/p.rs",
        "proptest! {\n    #[test]\n    fn p(x in 0..3u8) {}\n}\n",
    );
    write(dir, "tests/data/x.rs", "#[test]\nfn x() {}\n");
    write(dir, "examples/e.rs", "#[test]\nfn x() {}\n");
    let mut big = String::from("#[test]\nfn big() {}\n");
    while big.len() <= 1_048_576 {
        big.push_str("// padding padding padding padding padding padding\n");
    }
    write(dir, "tests/big.rs", &big);
    write_rules(dir, &shipped_rules());
    build_grammar(dir, &path, &home);

    let out = stapel(dir)
        .args(["pyramid", "--list"])
        .env("HOME", &home)
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    // One line per test ends with its path:line and its name; the count lines come after.
    let listed: Vec<(String, String)> = stdout
        .lines()
        .filter(|l| {
            !l.starts_with("level ") && !l.starts_with("technique ") && !l.starts_with("no-")
        })
        .map(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            (
                words[words.len() - 2].to_string(),
                words[words.len() - 1].to_string(),
            )
        })
        .collect();
    let want: Vec<(String, String)> = [
        ("src/cli.rs:2", "y"),
        ("src/lib.rs:3", "a"),
        ("src/lib.rs:8", "tests::b"),
        ("src/lib.rs:11", "tests::deep::c"),
        // STP-56 AC-4: `#[tokio::test]` gives a test.
        ("src/lib.rs:22", "t"),
        ("src/lib.rs:25", "m1::same"),
        ("src/lib.rs:29", "m2::same"),
        ("src/t.rs:4", "inner::d"),
        ("tests/p.rs:3", "p"),
    ]
    .iter()
    .map(|(p, n)| (p.to_string(), n.to_string()))
    .collect();
    assert_eq!(listed, want, "stdout: {stdout}");
    assert!(
        stdout
            .lines()
            .any(|l| l.starts_with("unit ") && l.ends_with(" src/lib.rs:22 t")),
        "stdout: {stdout}"
    );
    assert!(
        stderr.contains("warning: 1 file skipped by the index; its tests are not counted"),
        "stderr: {stderr}"
    );
}

/// The `--list` entries `path:line name` of the tests of `level`, sorted.
fn at_level(lines: &[String], level: &str) -> Vec<String> {
    let mut out: Vec<String> = lines
        .iter()
        .filter(|l| l.starts_with(&format!("{level} ")))
        .map(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            format!("{} {}", words[words.len() - 2], words[words.len() - 1])
        })
        .collect();
    out.sort();
    out
}

#[test]
fn levels_of_cargo_rules() {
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
    write(dir, "src/main.rs", "fn main() {}\n");
    write(dir, "src/lib.rs", "pub mod cli;\npub fn f() {}\n");
    let cli = |name: &str| {
        format!("pub fn run() {{ let _ = env!(\"CARGO_BIN_EXE_{name}\"); }}\n#[test]\nfn u() {{}}\n")
    };
    write(dir, "src/cli.rs", &cli("pkg"));
    write(dir, "tests/s.rs", "mod common;\n#[test]\nfn s() {}\n");
    write(
        dir,
        "tests/common/mod.rs",
        "pub fn c() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n",
    );
    write(dir, "tests/r.rs", "#[test]\nfn r() { pkg::cli::run(); }\n");
    write(dir, "tests/l.rs", "#[test]\nfn l() { pkg::f(); }\n");
    write(
        dir,
        "tool/Cargo.toml",
        "[package]\nname = \"tool\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "tool/src/main.rs", "fn main() {}\n");
    write_rules(dir, &shipped_rules());
    build_grammar(dir, &path, &home);

    let lines = report(dir, &home, &["--list"]);
    assert_eq!(at_level(&lines, "unit"), ["src/cli.rs:3 u"], "{lines:?}");
    assert_eq!(
        at_level(&lines, "system"),
        ["tests/r.rs:2 r", "tests/s.rs:3 s"],
        "{lines:?}"
    );
    assert_eq!(at_level(&lines, "library-api"), ["tests/l.rs:2 l"], "{lines:?}");
    for want in ["level system 2", "level library-api 1", "level e2e 0"] {
        assert!(lines.iter().any(|l| l == want), "{want}: {lines:?}");
    }

    // The mention names a binary of another package of the workspace, or no binary: library-api.
    for other in ["tool", "none"] {
        write(
            dir,
            "tests/common/mod.rs",
            &format!("pub fn c() {{ let _ = env!(\"CARGO_BIN_EXE_{other}\"); }}\n"),
        );
        write(dir, "src/cli.rs", &cli(other));
        let lines = report(dir, &home, &["--list"]);
        assert_eq!(
            at_level(&lines, "system"),
            Vec::<String>::new(),
            "{other}: {lines:?}"
        );
        assert_eq!(
            at_level(&lines, "library-api"),
            ["tests/l.rs:2 l", "tests/r.rs:2 r", "tests/s.rs:3 s"],
            "{other}: {lines:?}"
        );
        assert_eq!(at_level(&lines, "unit"), ["src/cli.rs:3 u"], "{other}: {lines:?}");
    }
}

#[test]
fn shared_module_file() {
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
    write(dir, "src/main.rs", "fn main() {}\n");
    write(
        dir,
        "tests/a.rs",
        "mod common;\nfn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n",
    );
    write(dir, "tests/b.rs", "mod common;\n");
    write(dir, "tests/common/mod.rs", "#[test]\nfn shared() {}\n");
    write_rules(dir, &shipped_rules());
    build_grammar(dir, &path, &home);

    let lines = report(dir, &home, &["--list"]);
    assert_eq!(
        at_level(&lines, "system"),
        ["tests/common/mod.rs:2 shared"],
        "{lines:?}"
    );
    assert_eq!(
        lines.iter().filter(|l| l.ends_with(" shared")).count(),
        1,
        "{lines:?}"
    );
}

#[test]
fn techniques_of_cargo_rules() {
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
    write(dir, "src/lib.rs", "pub fn f() {}\n");
    let golden: [(&str, &str); 9] = [
        ("g_call", "golden(\"a.txt\");"),
        ("g_prefix", "golden_measure();"),
        ("g_method", "x.golden_a();"),
        ("g_path", "a::golden();"),
        ("g_turbofish", "golden::<u8>();"),
        ("g_closure", "let f = || golden(\"e\"); f();"),
        ("g_string", "let p = \"tests/golden/b.txt\";"),
        ("g_raw", "let p = r\"golden/c\";"),
        ("g_bytes", "let p = b\"golden/f\";"),
    ];
    let example: [(&str, &str); 5] = [
        ("e_other", "not_golden();"),
        ("e_path", "golden::f();"),
        ("e_macro", "golden!();"),
        ("e_comment", "// golden(\n"),
        ("e_char", "let c = '\"'; let _ = c;"),
    ];
    let mut text = String::new();
    for (name, body) in golden.iter().chain(example.iter()) {
        text.push_str(&format!("#[test]\nfn {name}() {{ {body} }}\n"));
    }
    // The name and the attributes of a test are no call of its body.
    text.push_str("#[test]\n#[golden_case(1)]\nfn golden_report_matches() {}\n");
    text.push_str(
        "proptest! {\n    #[test]\n    fn p_plain(x in 0..3u8) {}\n    #[test]\n    fn p_golden(x in 0..3u8) { golden(\"d\"); }\n}\n",
    );
    write(dir, "tests/g.rs", &text);
    write_rules(dir, &shipped_rules());
    build_grammar(dir, &path, &home);

    let technique_of = |lines: &[String], name: &str| -> String {
        let hit: Vec<&String> = lines
            .iter()
            .filter(|l| l.ends_with(&format!(" {name}")))
            .collect();
        assert_eq!(hit.len(), 1, "{name}: {lines:?}");
        hit[0].split_whitespace().nth(1).unwrap().to_string()
    };
    let lines = report(dir, &home, &["--list"]);
    for (name, _) in &golden {
        assert_eq!(technique_of(&lines, name), "golden", "{name}: {lines:?}");
    }
    for (name, _) in &example {
        assert_eq!(technique_of(&lines, name), "example", "{name}: {lines:?}");
    }
    for name in ["p_plain", "p_golden"] {
        assert_eq!(
            technique_of(&lines, name),
            "property-based",
            "{name}: {lines:?}"
        );
    }
    assert_eq!(
        technique_of(&lines, "golden_report_matches"),
        "example",
        "{lines:?}"
    );
    for want in [
        "technique example 6",
        "technique golden 9",
        "technique property-based 2",
    ] {
        assert!(lines.iter().any(|l| l == want), "{want}: {lines:?}");
    }

    // The rule file edited, no code change: the prefix `not_golden` gives `golden` to `not_golden()`.
    let edited = shipped_rules().replace("call_prefix = \"golden\"", "call_prefix = \"not_golden\"");
    assert_ne!(edited, shipped_rules());
    write_rules(dir, &edited);
    let lines = report(dir, &home, &["--list"]);
    assert_eq!(technique_of(&lines, "e_other"), "golden", "{lines:?}");
    assert_eq!(technique_of(&lines, "g_call"), "example", "{lines:?}");

    // A string literal token holds the quote; a char literal `'"'` is no string literal.
    let quoted = shipped_rules().replace("string_contains = \"golden/\"", "string_contains = \"\\\"\"");
    assert_ne!(quoted, shipped_rules());
    write_rules(dir, &quoted);
    let lines = report(dir, &home, &["--list"]);
    assert_eq!(technique_of(&lines, "g_string"), "golden", "{lines:?}");
    assert_eq!(technique_of(&lines, "e_char"), "example", "{lines:?}");
}

#[test]
fn tests_with_no_level() {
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
    write(dir, "src/main.rs", "fn main() {}\n");
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n");
    write(
        dir,
        "tests/a.rs",
        "#[test]\nfn a1() { golden(\"x\"); }\n#[test]\nfn a2() {}\n",
    );
    write(
        dir,
        "tests/b.rs",
        "fn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n#[test]\nfn b1() {}\n",
    );
    build_grammar(dir, &path, &home);

    let has = |lines: &[String], want: &str| {
        assert!(lines.iter().any(|l| l == want), "{want}: {lines:?}");
    };
    let unlevelled = |lines: &[String]| -> Vec<String> {
        lines
            .iter()
            .filter(|l| l.starts_with("unlevelled "))
            .cloned()
            .collect()
    };

    // The shipped rules give every test a level: no `unlevelled` line.
    write_rules(dir, &shipped_rules());
    let lines = report(dir, &home, &["--list"]);
    has(&lines, "no-level 0");
    assert_eq!(unlevelled(&lines), Vec::<String>::new(), "{lines:?}");

    // The level rules of the place `tests` removed: the tests of `tests/` have no level.
    let system = "[[level]]\nname = \"system\"\nplace = \"tests\"\nbinary_mention = true\n\n";
    let api = "[[level]]\nname = \"library-api\"\nplace = \"tests\"\n\n";
    let no_tests = shipped_rules().replace(system, "").replace(api, "");
    assert_ne!(no_tests, shipped_rules());
    write_rules(dir, &no_tests);
    let lines = report(dir, &home, &["--list"]);
    has(&lines, "level unit 1");
    has(&lines, "level system 0");
    has(&lines, "level library-api 0");
    has(&lines, "no-level 3");
    assert_eq!(
        unlevelled(&lines),
        [
            "unlevelled tests/a.rs:2 a1",
            "unlevelled tests/a.rs:4 a2",
            "unlevelled tests/b.rs:3 b1"
        ],
        "{lines:?}"
    );
    has(&lines, "technique golden 1");
    has(&lines, "technique example 3");
    assert!(
        lines.iter().any(|l| l.starts_with("- golden ") && l.ends_with("tests/a.rs:2 a1")),
        "{lines:?}"
    );

    // No level rule at all: every test has no level, the technique lines count every test.
    let bare = shipped_rules();
    let cut = bare.find("[[level]]").unwrap();
    let rest = &bare[cut..];
    let tech = rest.find("[[technique]]").unwrap();
    let none = format!("{}{}", &bare[..cut], &rest[tech..]);
    write_rules(dir, &none);
    let lines = report(dir, &home, &[]);
    has(&lines, "level unit 0");
    has(&lines, "no-level 4");
    assert_eq!(unlevelled(&lines).len(), 4, "{lines:?}");
    has(&lines, "technique golden 1");
    has(&lines, "technique example 3");

    // No catch-all technique rule: the tests that no technique rule matches count in `no-technique`.
    let no_catch_all = shipped_rules().replace("[[technique]]\nname = \"example\"\n", "");
    assert_ne!(no_catch_all, shipped_rules());
    write_rules(dir, &no_catch_all);
    let lines = report(dir, &home, &[]);
    has(&lines, "no-level 0");
    has(&lines, "no-technique 3");
    has(&lines, "technique golden 1");
    has(&lines, "technique example 0");
}

#[test]
fn report_text() {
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
    write(dir, "src/main.rs", "fn main() {}\n");
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n");
    write(
        dir,
        "tests/api.rs",
        "proptest! {\n    #[test]\n    fn prop(x in 0..3u8) {}\n}\n",
    );
    write(dir, "tests/gold.rs", "#[test]\nfn gold() { golden(\"x\"); }\n");
    write(
        dir,
        "tests/sys.rs",
        "fn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n#[test]\nfn sys() {}\n",
    );
    // The edited rule file: `library-api` holds only for a test in `proptest!`, so that `gold` has no level.
    let api = "[[level]]\nname = \"library-api\"\nplace = \"tests\"\n";
    let edited = shipped_rules().replace(api, &format!("{api}in_macro = \"proptest\"\n"));
    assert_ne!(edited, shipped_rules());
    write_rules(dir, &edited);
    build_grammar(dir, &path, &home);

    let golden = |name: &str| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden").join(name);
        std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    };
    let stdout = |args: &[&str]| -> String {
        let out = stapel(dir)
            .arg("pyramid")
            .args(args)
            .env("HOME", &home)
            .assert()
            .success();
        String::from_utf8(out.get_output().stdout.clone()).unwrap()
    };
    assert_eq!(stdout(&[]), golden("pyramid_report.txt"));
    assert_eq!(stdout(&["--list"]), golden("pyramid_list.txt"));

    // An unknown flag is the clap error.
    stapel(dir).args(["pyramid", "--nope"]).assert().code(2);
}

// STP-56 AC-5 (XR1-6): a `#[path]` file outside `src/` that the library root compiles is `src`.
#[test]
fn path_module_outside_src() {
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
        "#[cfg(test)]\n#[path = \"../extra/x.rs\"]\nmod x;\n",
    );
    write(dir, "extra/x.rs", "#[test]\nfn e() {}\n");
    write_rules(dir, &shipped_rules());
    build_grammar(dir, &path, &home);

    let lines = report(dir, &home, &["--list"]);
    assert_eq!(at_level(&lines, "unit"), ["extra/x.rs:2 e"], "{lines:?}");
}

// STP-56 AC-6 (XR1-7): `binary_mention = false` holds for a test root with no binary mention only.
#[test]
fn binary_mention_false() {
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
    write(dir, "src/main.rs", "fn main() {}\n");
    write(
        dir,
        "tests/with.rs",
        "#[test]\nfn w() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n",
    );
    write(dir, "tests/without.rs", "#[test]\nfn n() {}\n");
    write_rules(
        dir,
        "levels = [\"unit\", \"component\", \"library-api\", \"system\", \"e2e\"]\n\
         techniques = [\"example\"]\n\
         [[level]]\nname = \"unit\"\nplace = \"src\"\n\
         [[level]]\nname = \"component\"\nplace = \"tests\"\nbinary_mention = false\n\
         [[level]]\nname = \"library-api\"\nplace = \"tests\"\n\
         [[technique]]\nname = \"example\"\n",
    );
    build_grammar(dir, &path, &home);

    let lines = report(dir, &home, &["--list"]);
    assert_eq!(
        at_level(&lines, "component"),
        ["tests/without.rs:2 n"],
        "{lines:?}"
    );
    assert_eq!(
        at_level(&lines, "library-api"),
        ["tests/with.rs:2 w"],
        "{lines:?}"
    );
}

// STP-56 AC-7 (XR1-7): a module file of two test roots belongs to the first in byte order.
#[test]
fn shared_module_byte_order() {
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
    write(dir, "src/main.rs", "fn main() {}\n");
    // `B` (0x42) comes before `a` (0x61) in byte order, after it with case ignored.
    write(
        dir,
        "tests/B.rs",
        "mod common;\nfn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n",
    );
    write(dir, "tests/a.rs", "mod common;\n");
    write(dir, "tests/common/mod.rs", "#[test]\nfn shared() {}\n");
    write_rules(dir, &shipped_rules());
    build_grammar(dir, &path, &home);

    let lines = report(dir, &home, &["--list"]);
    assert_eq!(
        at_level(&lines, "system"),
        ["tests/common/mod.rs:2 shared"],
        "{lines:?}"
    );
    assert_eq!(
        lines.iter().filter(|l| l.ends_with(" shared")).count(),
        1,
        "{lines:?}"
    );
}

// STP-56 AC-8 (XR2-2): the skip warning of two files is plural.
#[test]
fn plural_skip_warning() {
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
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n");
    let mut big = String::from("#[test]\nfn big() {}\n");
    while big.len() <= 1_048_576 {
        big.push_str("// padding padding padding padding padding padding\n");
    }
    write(dir, "tests/big1.rs", &big);
    write(dir, "tests/big2.rs", &big);
    write_rules(dir, &shipped_rules());
    build_grammar(dir, &path, &home);

    let out = stapel(dir)
        .arg("pyramid")
        .env("HOME", &home)
        .assert()
        .success();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(
        stderr.contains("warning: 2 files skipped by the index; their tests are not counted"),
        "stderr: {stderr}"
    );
}
