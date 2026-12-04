//! STP-54: `stapel pyramid` under `[check] runner = "junit"`: the tests of the TS test files. No test runs
//! jest, node or a nested cargo build (STP-4).

mod common;

use common::{git_in, stapel, stapel_repo};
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

/// The rule file of a junit fixture: one level and one technique, each for every test.
const JUNIT_RULES: &str = "levels = [\"unit\"]\n\
    techniques = [\"example\"]\n\n\
    [[level]]\nname = \"unit\"\n\n\
    [[technique]]\nname = \"example\"\n";

#[test]
fn tests_found() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    write(dir, ".stapel/config/test-kinds/junit.toml", JUNIT_RULES);
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n",
    );
    std::fs::write(&toml, text).unwrap();

    write(
        dir,
        "a.test.ts",
        "test('top test', () => {});\n\
         it('top it', () => {});\n\
         test.only('top only', () => {});\n\
         it.skip('top skip', () => {});\n\
         test.todo('top todo');\n\
         test.each([1, 2])('top each %i', (n) => {});\n\
         describe('outer', () => {\n\
         \x20 it('in outer', () => {});\n\
         \x20 describe('inner', () => {\n\
         \x20   test('in inner', () => {});\n\
         \x20   it.only('inner only', () => {});\n\
         \x20 });\n\
         });\n\
         describe.only('only suite', () => {\n\
         \x20 it('a', () => {});\n\
         });\n\
         describe.skip('skip suite', () => {\n\
         \x20 it('b', () => {});\n\
         });\n\
         describe.each([1])('each suite %i', () => {\n\
         \x20 it('c', () => {});\n\
         });\n\
         test('', () => {});\n\
         test(name, () => {});\n\
         describe('empty', () => {});\n\
         describe('nested empty', () => {\n\
         \x20 describe('deeper', () => {});\n\
         });\n",
    );
    write(dir, "b.test.js", "it('js works', () => {});\n");
    write(
        dir,
        "c.test.tsx",
        "const el = <div />;\ntest('tsx works', () => {});\n",
    );
    // A `.ts` file that is no test file holds a call of `test`, which is no test.
    write(dir, "helper.ts", "test('not a test file', () => {});\n");
    git_in(dir, &["add", "a.test.ts", "b.test.js", "c.test.tsx", "helper.ts"]);
    // Git does not ignore this one and does not track it.
    write(dir, "untracked.test.ts", "it('untracked works', () => {});\n");

    let built = stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    drop(built);

    let out = stapel(dir)
        .args(["pyramid", "--list"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    // The lines of the tests come before the line `level unit`.
    let at = stdout
        .find("level unit")
        .unwrap_or_else(|| panic!("no level line in: {stdout}"));
    let tests: Vec<&str> = stdout[..at].lines().collect();
    let expected: Vec<String> = [
        ("a.test.ts", 1, "top test"),
        ("a.test.ts", 2, "top it"),
        ("a.test.ts", 3, "top only"),
        ("a.test.ts", 4, "top skip"),
        ("a.test.ts", 5, "top todo"),
        ("a.test.ts", 6, "top each %i"),
        ("a.test.ts", 8, "outer in outer"),
        ("a.test.ts", 10, "outer inner in inner"),
        ("a.test.ts", 11, "outer inner inner only"),
        ("a.test.ts", 15, "only suite a"),
        ("a.test.ts", 18, "skip suite b"),
        ("a.test.ts", 21, "each suite %i c"),
        ("a.test.ts", 23, ""),
        ("b.test.js", 1, "js works"),
        ("c.test.tsx", 2, "tsx works"),
        ("untracked.test.ts", 1, "untracked works"),
    ]
    .iter()
    .map(|(file, line, name)| format!("unit example {file}:{line} {name}"))
    .collect();
    assert_eq!(tests, expected, "stdout: {stdout}");
}

#[test]
fn typescript_library_missing() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    write(dir, ".stapel/config/test-kinds/junit.toml", JUNIT_RULES);
    write(dir, ".stapel/config/test-kinds/cargo.toml", JUNIT_RULES);
    let toml = dir.join(".stapel/stapel.toml");
    let plain = std::fs::read_to_string(&toml).unwrap();
    let junit = format!(
        "{plain}\n[check]\nrunner = \"junit\"\ncommand = \"true {{file}}\"\nreport = \"junit.xml\"\n"
    );
    std::fs::write(&toml, &junit).unwrap();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "pub fn f() {}\n#[test]\nfn u() {}\n");
    write(dir, "a.test.ts", "it('ts works', () => {});\n");
    git_in(dir, &["add", "a.test.ts", "Cargo.toml", "src/lib.rs"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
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
    let pyramid = || {
        let mut command = stapel(dir);
        command
            .arg("pyramid")
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD");
        command
    };

    // No `typescript` record under junit with a TS test file: refused, exit 2.
    remove("typescript-");
    let out = pyramid().assert().code(2);
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert_eq!(stdout, "");
    assert!(
        stderr.contains("stapel: no grammar library for typescript: run stapel grammar build"),
        "stderr: {stderr}"
    );

    // Under cargo the same missing record says nothing.
    std::fs::write(&toml, &plain).unwrap();
    let out = pyramid().assert().success();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(!stderr.contains("typescript"), "stderr: {stderr}");

    // Under junit with no TS test file nothing is said either.
    std::fs::write(&toml, &junit).unwrap();
    std::fs::remove_file(dir.join("a.test.ts")).unwrap();
    git_in(dir, &["rm", "--cached", "-q", "a.test.ts"]);
    let out = pyramid().assert().success();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(!stderr.contains("typescript"), "stderr: {stderr}");

    // No `rust` record under junit: no Rust test is read, exit 0.
    remove("rust-");
    let out = pyramid().assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(!stderr.contains("rust"), "stderr: {stderr}");
    assert!(stdout.contains("unit 0"), "stdout: {stdout}");
}
