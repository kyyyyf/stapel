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

#[test]
fn rule_file_by_runner() {
    const CARGO_RULES: &str = ".stapel/config/test-kinds/cargo.toml";
    const JUNIT_RULES_FILE: &str = ".stapel/config/test-kinds/junit.toml";
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();

    // `stapel init` wrote both files; each lists the known names, and the junit one is the shipped asset.
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/junit.toml");
    let shipped = std::fs::read_to_string(&shipped)
        .unwrap_or_else(|e| panic!("{}: {e}", shipped.display()));
    let installed = std::fs::read_to_string(dir.join(JUNIT_RULES_FILE))
        .unwrap_or_else(|e| panic!("init wrote no {JUNIT_RULES_FILE}: {e}"));
    assert_eq!(installed, shipped);
    let known = |text: &str, key: &str, names: &[&str]| {
        let table: toml::Table = text.parse().unwrap();
        let list: Vec<&str> = table[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        for name in names {
            assert!(list.contains(name), "{key} lacks {name}: {list:?}");
        }
    };
    let levels = ["unit", "component", "library-api", "system", "e2e"];
    let techniques = ["example", "golden", "property-based"];
    let cargo_text = std::fs::read_to_string(dir.join(CARGO_RULES)).unwrap();
    for text in [&installed, &cargo_text] {
        known(text, "levels", &levels);
        known(text, "techniques", &techniques);
    }

    let toml_path = dir.join(".stapel/stapel.toml");
    let plain = std::fs::read_to_string(&toml_path).unwrap();
    let junit = format!(
        "{plain}\n[check]\nrunner = \"junit\"\ncommand = \"true {{file}}\"\nreport = \"junit.xml\"\n"
    );
    let pyramid = || {
        let mut command = stapel(dir);
        command
            .args(["pyramid", "--list"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD");
        command
    };

    // A junit project with only `junit.toml`: that one is read.
    std::fs::write(&toml_path, &junit).unwrap();
    std::fs::remove_file(dir.join(CARGO_RULES)).unwrap();
    pyramid().assert().success();

    // A junit project with only `cargo.toml`: exit 2, the refusal names `junit.toml`, not the other.
    std::fs::write(dir.join(CARGO_RULES), &cargo_text).unwrap();
    std::fs::remove_file(dir.join(JUNIT_RULES_FILE)).unwrap();
    let out = pyramid().assert().code(2);
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(stderr.contains(JUNIT_RULES_FILE), "stderr: {stderr}");
    assert!(!stderr.contains("cargo.toml"), "stderr: {stderr}");
    assert_eq!(String::from_utf8(out.get_output().stdout.clone()).unwrap(), "");

    // A cargo project (no runner) with only `cargo.toml`: that one is read.
    std::fs::write(&toml_path, &plain).unwrap();
    pyramid().assert().success();

    // A cargo project with only `junit.toml`: exit 2, the refusal names `cargo.toml`, not the other.
    std::fs::write(dir.join(JUNIT_RULES_FILE), &installed).unwrap();
    std::fs::remove_file(dir.join(CARGO_RULES)).unwrap();
    let out = pyramid().assert().code(2);
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(stderr.contains(CARGO_RULES), "stderr: {stderr}");
    assert!(!stderr.contains("junit.toml"), "stderr: {stderr}");

    // A changed rule in `junit.toml` gives another kind with no code change.
    std::fs::write(&toml_path, &junit).unwrap();
    write(
        dir,
        JUNIT_RULES_FILE,
        "levels = [\"unit\", \"e2e\"]\n\
         techniques = [\"example\"]\n\n\
         [[level]]\nname = \"e2e\"\npath = \"src/**\"\n\n\
         [[level]]\nname = \"unit\"\n\n\
         [[technique]]\nname = \"example\"\n",
    );
    write(dir, "src/a.test.ts", "it('in src', () => {});\n");
    write(dir, "b.test.ts", "it('outside', () => {});\n");
    git_in(dir, &["add", "src/a.test.ts", "b.test.ts"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let out = pyramid().assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("e2e example src/a.test.ts:1 in src"), "stdout: {stdout}");
    assert!(stdout.contains("unit example b.test.ts:1 outside"), "stdout: {stdout}");
}

/// The lines of the tests of `stapel pyramid --list` for a junit project that holds `files` (path and
/// text), each stored in git, with the rule file `stapel init` wrote; the lines come before `level unit`.
fn listed_junit_tests(files: &[(&str, &str)]) -> Vec<String> {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n",
    );
    std::fs::write(&toml, text).unwrap();
    for (file, body) in files {
        write(dir, file, body);
        git_in(dir, &["add", file]);
    }
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let out = stapel(dir)
        .args(["pyramid", "--list"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let at = stdout
        .find("level unit")
        .unwrap_or_else(|| panic!("no level line in: {stdout}"));
    stdout[..at].lines().map(str::to_string).collect()
}

#[test]
fn levels_of_junit_rules() {
    let listed = listed_junit_tests(&[
        ("e2e/a.test.ts", "it('a', () => {});\n"),
        ("web/b.e2e.test.ts", "it('b', () => {});\n"),
        ("test/c.test.ts", "it('c', () => { spawn('x'); });\n"),
        ("tests/d.test.ts", "it('d', () => {});\n"),
        ("src/__tests__/e.test.ts", "it('e', () => {});\n"),
        ("src/f.spec.ts", "it('f', () => {});\n"),
        (
            "src/g.test.ts",
            "it('g1', () => { fork('x'); });\n\
             it('g2', () => { execa('x'); });\n\
             it('g3', () => { spawnSync('x'); });\n\
             it('g4', () => { forkJoin(x); });\n",
        ),
    ]);
    let expected = [
        "e2e example e2e/a.test.ts:1 a",
        "unit example src/__tests__/e.test.ts:1 e",
        "unit example src/f.spec.ts:1 f",
        "system example src/g.test.ts:1 g1",
        "system example src/g.test.ts:2 g2",
        "system example src/g.test.ts:3 g3",
        "system example src/g.test.ts:4 g4",
        "system example test/c.test.ts:1 c",
        "library-api example tests/d.test.ts:1 d",
        "e2e example web/b.e2e.test.ts:1 b",
    ];
    assert_eq!(listed, expected);
}

#[test]
fn techniques_of_junit_rules() {
    let listed = listed_junit_tests(&[(
        "t.test.ts",
        "it('p1', () => { fc.assert(x); });\n\
         it('p2', () => { fc.property(x); });\n\
         it('g1', () => { expect(x).toMatchSnapshot(); });\n\
         it('g2', () => { expect(x).toMatchInlineSnapshot(); });\n\
         it('s', () => { child_process.execFile(x); });\n\
         it('n', () => { expect(1).toBe(1); });\n",
    )]);
    let expected = [
        "unit property-based t.test.ts:1 p1",
        "unit property-based t.test.ts:2 p2",
        "unit golden t.test.ts:3 g1",
        "unit golden t.test.ts:4 g2",
        "system example t.test.ts:5 s",
        "unit example t.test.ts:6 n",
    ];
    assert_eq!(listed, expected);
}

#[test]
fn report_cases() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n",
    );
    std::fs::write(&toml, text).unwrap();
    write(dir, "a.test.ts", "it('works', () => {});\n");
    write(dir, "b.test.ts", "it('works', () => {});\n");
    git_in(dir, &["add", "a.test.ts", "b.test.ts"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let top = dir.canonicalize().unwrap();
    let report = format!(
        "<?xml version=\"1.0\"?>\n<testsuites><testsuite name=\"s\">\n\
         <testcase classname=\"works\" name=\"works\" time=\"0.1\"/>\n\
         <testcase classname=\"works\" name=\"works\" time=\"0.1\" file=\"./b.test.ts\"/>\n\
         <testcase classname=\"works\" name=\"works\" time=\"0.1\"/>\n\
         <testcase classname=\"other\" name=\"other\" time=\"0.1\" file=\"{top}/e2e/o.test.ts\"/>\n\
         <testcase classname=\"lost\" name=\"lost\" time=\"0.1\"/>\n\
         <testcase classname=\"back\" name=\"back\" time=\"0.1\" file=\"sub\\c.test.ts\"/>\n\
         <testcase classname=\"outside\" name=\"outside\" time=\"0.1\" file=\"/elsewhere/x.test.ts\"/>\n\
         <testcase classname=\"notes\" name=\"notes\" time=\"0.1\" file=\"data/notes.txt\"/>\n\
         </testsuite></testsuites>\n",
        top = top.display()
    );
    write(dir, "junit.xml", &report);
    let out = stapel(dir)
        .args(["pyramid", "--list"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    let mut listed: Vec<&str> = lines
        .iter()
        .copied()
        .take_while(|l| !l.starts_with("level "))
        .collect();
    listed.sort_unstable();
    let mut expected = vec![
        "unit example a.test.ts:1 works",
        "unit example b.test.ts:1 works",
        "- example -:- works",
        "e2e example e2e/o.test.ts:- other",
        "- example -:- lost",
        "unit example sub/c.test.ts:- back",
        "- example -:- outside",
        "unit example data/notes.txt:- notes",
    ];
    expected.sort_unstable();
    assert_eq!(listed, expected, "stdout: {stdout}");
    for line in [
        "level unit 4",
        "level e2e 1",
        "no-level 3",
        "technique example 8",
        "unlevelled -:- works",
        "unlevelled -:- lost",
        "unlevelled -:- outside",
    ] {
        assert!(lines.contains(&line), "no line {line:?} in: {stdout}");
    }
    assert!(
        !stdout.contains("unfound"),
        "no unfound line is printed: {stdout}"
    );
}

#[test]
fn case_file_pairing() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"junit\"\ncommand = \"sh run.sh {file}\"\nreport = \"junit.xml\"\n",
    );
    std::fs::write(&toml, text).unwrap();
    // The level of each file tells which test a case took: e2e, library-api, unit, system.
    for (rel, body) in [
        ("e2e/a.test.ts", "it('works', () => {});\n"),
        ("tests/b.test.ts", "it('works', () => {});\n"),
        ("s/c.test.ts", "it('also', () => {});\n"),
        ("s/d.test.ts", "it('also', () => { spawn('x'); });\n"),
        ("p/plain.test.ts", "it('same 1', () => {});\n"),
        ("e2e/tpl.test.ts", "it.each([1])('same %i', () => {});\n"),
    ] {
        write(dir, rel, body);
        git_in(dir, &["add", rel]);
    }
    // Each case of a pair has its own time. The case with a file comes after the case with none.
    write(
        dir,
        "run.sh",
        "printf '<testsuites><testsuite name=\"s\">\\n\
         <testcase classname=\"c\" name=\"works\" time=\"0.1\"/>\\n\
         <testcase classname=\"c\" name=\"works\" time=\"0.2\" file=\"./tests/b.test.ts\"/>\\n\
         <testcase classname=\"c\" name=\"also\" time=\"0.4\"/>\\n\
         <testcase classname=\"c\" name=\"also\" time=\"0.8\" file=\"./s/c.test.ts\"/>\\n\
         <testcase classname=\"c\" name=\"same 1\" time=\"1.6\"/>\\n\
         </testsuite></testsuites>\\n' > junit.xml\n",
    );
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let out = stapel(dir)
        .args(["pyramid", "--time"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    // `works` of b took the case with its file; a took the case with none. `also` of c took the case with
    // its file although the case with none comes first; d took the case with none. The plain test `same 1`
    // took its case before the template `same %i`, which has none.
    for line in [
        "level unit 2 2.4s",
        "level library-api 1 0.2s",
        "level system 1 0.4s",
        "level e2e 2 0.1s",
    ] {
        assert!(lines.contains(&line), "no line {line:?} in: {stdout}");
    }
}

#[test]
fn each_templates() {
    /// The lines before the `level` lines of `pyramid --list`, and the whole output, of a junit fixture
    /// with the stored `files` and the report of the cases `names`.
    fn listed(files: &[(&str, &str)], names: &[&str]) -> (Vec<String>, String) {
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let repo = stapel_repo();
        let dir = repo.path();
        let toml = dir.join(".stapel/stapel.toml");
        let mut text = std::fs::read_to_string(&toml).unwrap();
        text.push_str(
            "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n",
        );
        std::fs::write(&toml, text).unwrap();
        for (file, body) in files {
            write(dir, file, body);
            git_in(dir, &["add", file]);
        }
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        let mut report = String::from("<?xml version=\"1.0\"?>\n<testsuites><testsuite name=\"s\">\n");
        for name in names {
            report.push_str(&format!("<testcase classname=\"c\" name=\"{name}\" time=\"0.1\"/>\n"));
        }
        report.push_str("</testsuite></testsuites>\n");
        write(dir, "junit.xml", &report);
        let out = stapel(dir)
            .args(["pyramid", "--list"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        let at = stdout
            .find("level ")
            .unwrap_or_else(|| panic!("no level line in: {stdout}"));
        (stdout[..at].lines().map(str::to_string).collect(), stdout)
    }
    let count = |lines: &[String], needle: &str| lines.iter().filter(|l| l.contains(needle)).count();

    // AC-9: three cases for the first template, none for the second.
    let (lines, stdout) = listed(
        &[(
            "a.test.ts",
            "test.each([[1, 2], [2, 3], [3, 4]])('adds %i and %i', () => {});\n\
             it.each([1])('unused %s', () => {});\n",
        )],
        &["adds 1 and 2", "adds 2 and 3", "adds 3 and 4"],
    );
    assert_eq!(count(&lines, "a.test.ts:1 "), 3, "{stdout}");
    assert_eq!(count(&lines, "a.test.ts:2 "), 1, "{stdout}");
    assert_eq!(lines.len(), 4, "{stdout}");
    assert!(stdout.contains("level unit 4"), "{stdout}");

    // A plain test of equal name goes before a template; of two templates the first matches.
    let (lines, stdout) = listed(
        &[(
            "a.test.ts",
            "it('adds 1 and 2', () => {});\n\
             it.each([1])('adds %i and %i', () => {});\n\
             it.each([1])('adds %i and %i', () => {});\n",
        )],
        &["adds 1 and 2", "adds 5 and 6", "adds 7 and 8"],
    );
    assert_eq!(count(&lines, "a.test.ts:1 "), 1, "{stdout}");
    assert_eq!(count(&lines, "a.test.ts:2 "), 2, "{stdout}");
    assert_eq!(count(&lines, "a.test.ts:3 "), 1, "{stdout}");
    assert_eq!(lines.len(), 4, "{stdout}");
    assert!(!stdout.contains("-:-"), "{stdout}");

    // `describe.each` makes its tests template tests.
    let (lines, stdout) = listed(
        &[(
            "a.test.ts",
            "describe.each([1, 2])('%s', () => {\n  it('works', () => {});\n});\n",
        )],
        &["1 works", "2 works"],
    );
    assert_eq!(count(&lines, "a.test.ts:2 "), 2, "{stdout}");
    assert_eq!(lines.len(), 2, "{stdout}");

    // `$a`, `$a.b`, `${a}` and `%%` in titles.
    let (lines, stdout) = listed(
        &[(
            "a.test.ts",
            "it.each([1])('hi $a', () => {});\n\
             it.each([1])('v $a.b', () => {});\n\
             it.each([1])(`t ${a}`, () => {});\n\
             it.each([1])('100%% of %s', () => {});\n",
        )],
        &["hi 1", "v x", "t y", "100% of 5"],
    );
    for line in 1..=4 {
        assert_eq!(count(&lines, &format!("a.test.ts:{line} ")), 1, "{stdout}");
    }
    assert_eq!(lines.len(), 4, "{stdout}");
    assert!(!stdout.contains("-:-"), "{stdout}");

    // 30 wildcards against a long name with no match end with no match.
    let title = "%s".repeat(30) + "b";
    let long = "a".repeat(5000);
    let (lines, stdout) = listed(
        &[("a.test.ts", &format!("it.each([1])('{title}', () => {{}});\n"))],
        &[&long],
    );
    assert_eq!(count(&lines, "a.test.ts:1 "), 1, "{stdout}");
    assert_eq!(count(&lines, "-:- "), 1, "{stdout}");
    assert_eq!(lines.len(), 2, "{stdout}");
}

#[test]
fn unreadable_report() {
    /// The stdout and stderr of `pyramid --list` in a junit fixture with the stored test file `a.test.ts`
    /// and the report `junit.xml` of the given text (no report file with `None`).
    fn run(report: Option<&str>) -> (String, String) {
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let repo = stapel_repo();
        let dir = repo.path();
        let toml = dir.join(".stapel/stapel.toml");
        let mut text = std::fs::read_to_string(&toml).unwrap();
        text.push_str(
            "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n",
        );
        std::fs::write(&toml, text).unwrap();
        write(dir, "a.test.ts", "it('works', () => {});\n");
        git_in(dir, &["add", "a.test.ts"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        if let Some(report) = report {
            write(dir, "junit.xml", report);
        }
        let out = stapel(dir)
            .args(["pyramid", "--list"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        (
            String::from_utf8(out.get_output().stdout.clone()).unwrap(),
            String::from_utf8(out.get_output().stderr.clone()).unwrap(),
        )
    }
    let alone = |stdout: &str| {
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(lines[0], "unit example a.test.ts:1 works", "{stdout}");
        assert!(lines.contains(&"level unit 1"), "{stdout}");
        assert!(!stdout.contains("-:-"), "{stdout}");
    };

    for (label, report) in [("not XML", "this is not a report\n"), ("empty", "")] {
        let (stdout, stderr) = run(Some(report));
        alone(&stdout);
        let line = stderr
            .lines()
            .find(|l| l.contains("junit.xml"))
            .unwrap_or_else(|| panic!("{label}: no warning in: {stderr}"));
        assert!(line.starts_with("warning: junit.xml: "), "{label}: {line}");
        assert!(
            line.ends_with("; the report adds no tests"),
            "{label}: {line}"
        );
        // STP-64 AC-5: the fixture has no target, so the note of the proposal comes with the warning.
        assert!(
            stderr.contains("note: no pyramid target; see stapel pyramid propose\n"),
            "{label}: {stderr}"
        );
        assert_eq!(stderr.lines().count(), 2, "{label}: {stderr}");
    }

    let (stdout, stderr) = run(None);
    alone(&stdout);
    assert!(!stderr.contains("warning"), "no report file, no warning: {stderr}");
}

#[test]
fn report_text() {
    fn golden(name: &str) -> String {
        let file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/golden")
            .join(name);
        std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    }
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = stapel_repo();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\n",
    );
    std::fs::write(&toml, text).unwrap();
    let files = [
        ("e2e/a.test.ts", "it('e2e one', () => {});\n"),
        (
            "src/gold.test.ts",
            "it('gold one', () => { expect(1).toMatchSnapshot(); });\n",
        ),
        (
            "src/prop.test.ts",
            "it('prop one', () => { fc.assert(fc.property(fc.integer(), () => true)); });\n",
        ),
        ("src/sys.test.ts", "it('sys one', () => { spawn('x'); });\n"),
        ("src/unit.test.ts", "it('unit one', () => {});\n"),
        ("tests/lib.test.ts", "it('lib one', () => {});\n"),
    ];
    for (rel, body) in files {
        write(dir, rel, body);
        git_in(dir, &["add", rel]);
    }
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    write(
        dir,
        "junit.xml",
        "<?xml version=\"1.0\"?>\n<testsuites><testsuite name=\"s\">\n\
         <testcase classname=\"c\" name=\"unit one\" time=\"0.1\"/>\n\
         <testcase classname=\"c\" name=\"back\" time=\"0.1\" file=\"sub/c.test.ts\"/>\n\
         <testcase classname=\"c\" name=\"lost\" time=\"0.1\"/>\n\
         </testsuite></testsuites>\n",
    );
    let stdout = |args: &[&str]| -> String {
        let out = stapel(dir)
            .arg("pyramid")
            .args(args)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        String::from_utf8(out.get_output().stdout.clone()).unwrap()
    };
    assert_eq!(stdout(&[]), golden("pyramid_junit_report.txt"));
    assert_eq!(stdout(&["--list"]), golden("pyramid_junit_list.txt"));
}
