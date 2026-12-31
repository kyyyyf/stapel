//! STP-53: `stapel pyramid --time`. The `[check] cargo` program of each fixture is a stand-in script
//! that logs its arguments; no test runs a nested cargo build (STP-4).

mod common;

use common::{git_in, stapel, stapel_repo};
use std::path::{Path, PathBuf};

const RULE_FILE: &str = ".stapel/config/test-kinds/cargo.toml";

/// The shipped rule file, read at run time so that the asset is no build input of this test.
fn shipped_rules() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

use stapel_testkit::fake_cargo_path;

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The `[check] cargo` stand-in in `folder`: it appends its arguments to `folder/log`; while the file
/// `folder/fail-build` exists it prints a line on stderr and exits 101 on `--no-run`. In a run, the first
/// name after `--exact` is its marker: the file `folder/out-<marker>` is printed on stdout, and the file
/// `folder/sleep-<marker>` makes the run take 1 s, and the file `folder/exit-<marker>` makes the run exit
/// with the code it holds after its output. In a run that exits 0, each named test gets a line
/// `test <name> ... ok` unless the output file has a line for it or the file `folder/silent-<name>` exists. While the file `folder/long-build` exists the build sleeps 15 s,
/// and while `folder/long-run` exists each run sleeps 15 s, then each logs a line starting with `late`; a
/// stand-in that was killed logs none. Returns its path.
fn standin(folder: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(folder).unwrap();
    let script = format!(
        "#!/bin/sh\n\
         echo \"$*\" >> '{d}/log'\n\
         case \" $* \" in\n\
         \x20 *\" --no-run \"*)\n\
         \x20   if [ -e '{d}/long-build' ]; then sleep 15; echo late-build >> '{d}/log'; fi\n\
         \x20   if [ -e '{d}/fail-build' ]; then echo 'error: could not compile pkg' >&2; exit 101; fi ;;\n\
         esac\n\
         N=; S=0\n\
         for a in \"$@\"; do\n\
         \x20 if [ \"$S\" = 1 ]; then N=\"$a\"; S=0; fi\n\
         \x20 if [ \"$a\" = --exact ]; then S=1; fi\n\
         done\n\
         if [ -n \"$N\" ]; then\n\
         \x20 if [ -e '{d}/sleep-'\"$N\" ]; then sleep 1; fi\n\
         \x20 if [ -e '{d}/long-run' ]; then sleep 15; echo \"late-run $N\" >> '{d}/log'; fi\n\
         \x20 if [ -e '{d}/out-'\"$N\" ]; then cat '{d}/out-'\"$N\"; fi\n\
         \x20 if [ ! -e '{d}/exit-'\"$N\" ]; then\n\
         \x20   S=0\n\
         \x20   for a in \"$@\"; do\n\
         \x20     if [ \"$S\" = 1 ] && [ ! -e '{d}/silent-'\"$a\" ]; then\n\
         \x20       if [ ! -e '{d}/out-'\"$N\" ] || ! grep -q \"^test $a \" '{d}/out-'\"$N\"; then echo \"test $a ... ok\"; fi\n\
         \x20     fi\n\
         \x20     if [ \"$a\" = --exact ]; then S=1; fi\n\
         \x20   done\n\
         \x20 fi\n\
         \x20 if [ -e '{d}/exit-'\"$N\" ]; then exit \"$(cat '{d}/exit-'\"$N\")\"; fi\n\
         fi\n\
         exit 0\n",
        d = folder.display()
    );
    let path = folder.join("cargo");
    std::fs::write(&path, script).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// The lines the stand-in logged, none when it never ran.
fn log_lines(folder: &Path) -> Vec<String> {
    std::fs::read_to_string(folder.join("log"))
        .map(|t| t.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

/// The fixture of `pyramid::report_text` in a repository with `stapel init`, with the grammar library
/// built; `[check] cargo` names the stand-in of `folder` and `extra` is added to `[check]`.
fn fixture(scratch: &Path, extra: &str) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let repo = stapel_repo();
    let dir = repo.path();
    let home = scratch.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.join("bin"));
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
    let api = "[[level]]\nname = \"library-api\"\nplace = \"tests\"\n";
    let edited = shipped_rules().replace(api, &format!("{api}in_macro = \"proptest\"\n"));
    assert_ne!(edited, shipped_rules());
    write(dir, RULE_FILE, &edited);
    let status = stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    drop(status);
    let cargo = standin(&scratch.join("standin"));
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(&format!(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ncargo = \"{}\"\n{extra}\n",
        cargo.display()
    ));
    std::fs::write(&toml, text).unwrap();
    (repo, home, cargo)
}

fn golden(name: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name);
    std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

#[test]
fn no_run_without_the_flag() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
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

    // Without the flag: the report of STP-51, and the stand-in never ran.
    assert_eq!(stdout(&[]), golden("pyramid_report.txt"));
    assert_eq!(stdout(&["--list"]), golden("pyramid_list.txt"));
    assert_eq!(log_lines(folder), Vec::<String>::new());

    // With the flag the stand-in runs, and its first run is the build with `--no-run`.
    stapel(dir)
        .args(["pyramid", "--time"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let log = log_lines(folder);
    assert!(
        log.first().is_some_and(|l| l.contains("--no-run")),
        "log: {log:?}"
    );

    // An unknown flag is the clap error.
    stapel(dir).args(["pyramid", "--nope"]).assert().code(2);
}

#[test]
fn build_failure() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();

    // The build exits 101: the cargo output, then the line, nothing on stdout, exit 1.
    std::fs::write(folder.join("fail-build"), "").unwrap();
    let out = stapel(dir)
        .args(["pyramid", "--time"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .code(1);
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert_eq!(stdout, "");
    let output_at = stderr.find("error: could not compile pkg");
    let line_at = stderr.find("stapel: pyramid: the build of the tests failed");
    assert!(
        output_at.is_some() && line_at.is_some() && output_at < line_at,
        "stderr: {stderr}"
    );
    assert_eq!(log_lines(folder).len(), 1, "one run, the build");

    // `[check] cargo` names a file that does not exist: exit 2, the line, nothing on stdout.
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let missing = scratch.path().join("standin/no-such-cargo");
    let text = text.replace(
        &format!("cargo = \"{}\"", cargo.display()),
        &format!("cargo = \"{}\"", missing.display()),
    );
    std::fs::write(&toml, text).unwrap();
    let out = stapel(dir)
        .args(["pyramid", "--time"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .code(2);
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert_eq!(stdout, "");
    assert!(
        stderr.contains("stapel: pyramid: cargo did not start: "),
        "stderr: {stderr}"
    );
}

/// The runs of a log as `target flag -> libtest names`: a line after the build splits at ` -- `; the
/// words before it name the target (`--lib`, `--bin <name>`, `--test <name>`), the words after it that
/// start with no dash are the names. Each list is sorted; a name found twice is listed twice.
fn runs_by_target(lines: &[String]) -> std::collections::BTreeMap<String, Vec<String>> {
    let mut map: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for line in lines.iter().filter(|l| !l.contains("--no-run")) {
        let (flags, names) = line.split_once(" -- ").unwrap_or((line.as_str(), ""));
        let words: Vec<&str> = flags.split_whitespace().collect();
        let target = words
            .iter()
            .position(|w| matches!(*w, "--lib" | "--bin" | "--test"))
            .map(|i| match words[i] {
                "--lib" => "--lib".to_string(),
                flag => format!("{flag} {}", words.get(i + 1).copied().unwrap_or("")),
            })
            .unwrap_or_else(|| panic!("no target flag in the run line: {line}"));
        map.entry(target).or_default().extend(
            names
                .split_whitespace()
                .filter(|w| !w.starts_with('-'))
                .map(str::to_string),
        );
    }
    for names in map.values_mut() {
        names.sort();
    }
    map
}

#[test]
fn targets_and_libtest_names() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    write(
        dir,
        "src/lib.rs",
        "mod t;\nmod cli;\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn b() {}\n}\n",
    );
    write(
        dir,
        "src/t.rs",
        "#[cfg(test)]\nmod inner {\n    #[test]\n    fn d() {}\n    mod tests {\n        #[test]\n        fn b() {}\n    }\n}\n",
    );
    write(dir, "src/cli.rs", "#[test]\nfn y() {}\n");
    write(dir, "src/main.rs", "mod cli;\nfn main() {}\n#[test]\nfn m() {}\n");
    write(dir, "tests/a.rs", "mod common;\n#[test]\nfn top() {}\n");
    write(dir, "tests/common/mod.rs", "#[test]\nfn shared() {}\n");
    let run = || {
        let _ = stapel(dir)
            .args(["pyramid", "--time"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert();
    };
    let strings = |names: &[&str]| -> Vec<String> { names.iter().map(|n| n.to_string()).collect() };

    // The library takes the file that both crate roots declare; the binary takes its own tests.
    run();
    let log = log_lines(folder);
    assert!(log.first().is_some_and(|l| l.contains("--no-run")), "log: {log:?}");
    let runs = runs_by_target(&log);
    assert_eq!(
        runs.get("--lib"),
        Some(&strings(&["cli::y", "t::inner::d", "t::inner::tests::b", "tests::b"])),
        "log: {log:?}"
    );
    assert_eq!(runs.get("--bin pkg"), Some(&strings(&["m"])), "log: {log:?}");
    assert_eq!(
        runs.get("--test a"),
        Some(&strings(&["common::shared", "top"])),
        "log: {log:?}"
    );

    // A package with only `src/main.rs`: its tests run in the binary, the file it declares too.
    std::fs::remove_file(dir.join("src/lib.rs")).unwrap();
    std::fs::remove_file(dir.join("src/t.rs")).unwrap();
    std::fs::remove_file(folder.join("log")).unwrap();
    run();
    let log = log_lines(folder);
    let runs = runs_by_target(&log);
    assert_eq!(runs.get("--lib"), None, "log: {log:?}");
    assert_eq!(
        runs.get("--bin pkg"),
        Some(&strings(&["cli::y", "m"])),
        "log: {log:?}"
    );

    // Two binaries declare the same module: the first in the order of binary names runs it; a module
    // that a `#[path]` names has the name of its `mod`, not that of its file.
    write(
        dir,
        "sub/Cargo.toml",
        "[package]\nname = \"abc\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(
        dir,
        "sub/src/main.rs",
        "mod shared;\n#[path = \"x_impl.rs\"]\nmod x;\nfn main() {}\n",
    );
    write(dir, "sub/src/bin/zz.rs", "#[path = \"../shared.rs\"]\nmod shared;\nfn main() {}\n");
    write(dir, "sub/src/shared.rs", "#[test]\nfn s() {}\n");
    write(dir, "sub/src/x_impl.rs", "#[test]\nfn t() {}\n");
    std::fs::remove_file(folder.join("log")).unwrap();
    run();
    let log = log_lines(folder);
    let runs = runs_by_target(&log);
    assert_eq!(
        runs.get("--bin abc"),
        Some(&strings(&["shared::s", "x::t"])),
        "log: {log:?}"
    );
    assert_eq!(runs.get("--bin zz"), None, "log: {log:?}");
}

#[test]
fn runs_per_pair_and_target() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "jobs = 3\ntest_threads = 2");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    // Two tests `x`: the first in line order is an example, the second one is a golden test.
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn u() {}\n#[test]\nfn g() { golden(\"z\"); }\n#[cfg(unix)]\n#[test]\nfn x() {}\n#[cfg(windows)]\n#[test]\nfn x() { golden(\"y\"); }\n",
    );
    let run = || {
        stapel(dir)
            .args(["pyramid", "--time"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
    };
    let lines = |list: &[&str]| -> Vec<String> { list.iter().map(|l| l.to_string()).collect() };

    // The build, then the pairs in report order, each target of a pair in a run of its own: the
    // fixture rules make `prop` library-api, `sys` system, and `gold` has no level.
    run();
    assert_eq!(
        log_lines(folder),
        lines(&[
            "test --workspace --locked --no-run -j 3",
            "test --locked -j 3 -p pkg --lib -- --test-threads=2 --exact u x",
            "test --locked -j 3 -p pkg --lib -- --test-threads=2 --exact g",
            "test --locked -j 3 -p pkg --test api -- --test-threads=2 --exact prop",
            "test --locked -j 3 -p pkg --test sys -- --test-threads=2 --exact sys",
            "test --locked -j 3 -p pkg --test gold -- --test-threads=2 --exact gold",
        ])
    );

    // Without `jobs` and `test_threads` neither flag is passed.
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let text = text.replace("jobs = 3\ntest_threads = 2\n", "");
    assert!(!text.contains("jobs"));
    std::fs::write(&toml, text).unwrap();
    std::fs::remove_file(folder.join("log")).unwrap();
    run();
    assert_eq!(
        log_lines(folder),
        lines(&[
            "test --workspace --locked --no-run",
            "test --locked -p pkg --lib -- --exact u x",
            "test --locked -p pkg --lib -- --exact g",
            "test --locked -p pkg --test api -- --exact prop",
            "test --locked -p pkg --test sys -- --exact sys",
            "test --locked -p pkg --test gold -- --exact gold",
        ])
    );
}

#[test]
fn time_of_each_kind() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    // The shipped rules: a test of `tests/api.rs` with no mention of the binary is `library-api`.
    write(dir, RULE_FILE, &shipped_rules());
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn u() {}\n#[test]\nfn g() { golden(\"z\"); }\n",
    );
    write(dir, "tests/api.rs", "#[test]\nfn plain() {}\n");
    std::fs::remove_file(dir.join("tests/gold.rs")).unwrap();
    let finished = |secs: &str| -> String {
        format!(
            "running 1 test\ntest x ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in {secs}s\n"
        )
    };
    // The pair `unit` `golden` takes 2.50 s, `unit` `example` 0.40 s, `system` `example` 1.00 s; the run
    // of `library-api` `example` prints no `finished in` line and takes 1 s. The output of the run of
    // `unit` `example` holds a `finished in 30.00s` line in the captured output of a test, which counts
    // for nothing.
    write(folder, "out-g", &finished("2.50"));
    write(
        folder,
        "out-u",
        "running 1 test\ntest u ... ok\n\nfailures:\n\n---- other stdout ----\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 30.00s\n\nfailures:\n    other\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s\n",
    );
    write(folder, "out-sys", &finished("1.00"));
    write(folder, "sleep-plain", "");
    let out = stapel(dir)
        .args(["pyramid", "--time"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    for want in [
        "level unit 2 2.9s",
        "technique golden 1 2.5s",
        "level system 1 1.0s",
    ] {
        assert!(lines.contains(&want), "want {want:?} in: {stdout}");
    }
    let example = lines
        .iter()
        .find_map(|l| l.strip_prefix("technique example 3 "))
        .unwrap_or_else(|| panic!("no example line in: {stdout}"));
    let secs: f64 = example
        .strip_suffix('s')
        .and_then(|t| t.parse().ok())
        .unwrap_or_else(|| panic!("bad time {example:?}"));
    assert!(secs >= 2.3, "example time {example}");
}

/// `text` with each time (one or more digits, a point, one digit and `s`, as a word) replaced by `<t>`.
fn masked(text: &str) -> String {
    let is_time = |w: &str| -> bool {
        let Some(body) = w.strip_suffix('s') else {
            return false;
        };
        let Some((whole, frac)) = body.split_once('.') else {
            return false;
        };
        !whole.is_empty()
            && whole.bytes().all(|b| b.is_ascii_digit())
            && frac.len() == 1
            && frac.bytes().all(|b| b.is_ascii_digit())
    };
    text.lines()
        .map(|line| {
            line.split(' ')
                .map(|w| if is_time(w) { "<t>" } else { w })
                .collect::<Vec<_>>()
                .join(" ")
                + "\n"
        })
        .collect()
}

#[test]
fn report_text() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, _cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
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
    let report = golden("pyramid_time_report.txt");
    assert_eq!(masked(&stdout(&["--time"])), report);

    // With `--list` the per-test lines of STP-51 come first, unchanged.
    let list = golden("pyramid_list.txt");
    let per_test = &list[..list.find("level unit").unwrap()];
    assert!(!per_test.is_empty());
    assert_eq!(
        masked(&stdout(&["--list", "--time"])),
        format!("{per_test}{report}")
    );
}

#[test]
fn failed_tests() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    write(dir, RULE_FILE, &shipped_rules());
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn u() {}\n#[test]\nfn g() { golden(\"z\"); }\n",
    );
    write(dir, "tests/api.rs", "#[test]\nfn plain() {}\n");
    std::fs::remove_file(dir.join("tests/gold.rs")).unwrap();
    let run = || -> (String, String) {
        let out = stapel(dir)
            .args(["pyramid", "--time"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(1);
        (
            String::from_utf8(out.get_output().stdout.clone()).unwrap(),
            String::from_utf8(out.get_output().stderr.clone()).unwrap(),
        )
    };
    let line_of = |stdout: &str, prefix: &str| -> String {
        stdout
            .lines()
            .find(|l| l.starts_with(prefix))
            .unwrap_or_else(|| panic!("no line {prefix:?} in: {stdout}"))
            .to_string()
    };

    // The stand-in prints `FAILED` for `u`; the output of `g` holds a `FAILED` word, which counts for
    // nothing. The run exits 0, so no run is named.
    write(
        folder,
        "out-u",
        "running 1 test\ntest u ... FAILED\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s\n",
    );
    write(
        folder,
        "out-g",
        "running 1 test\nFAILED to match the golden file\ntest g ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.50s\n",
    );
    let (stdout, stderr) = run();
    let unit = line_of(&stdout, "level unit 2 ");
    assert!(unit.ends_with(" failed 1"), "line: {unit}");
    let example = line_of(&stdout, "technique example ");
    assert!(example.ends_with(" failed 1"), "line: {example}");
    for prefix in ["technique golden ", "level system ", "level library-api "] {
        let line = line_of(&stdout, prefix);
        assert!(!line.contains("failed"), "line: {line}");
    }
    let failed: Vec<&str> = stderr.lines().filter(|l| l.starts_with("failed: ")).collect();
    assert_eq!(failed.len(), 1, "stderr: {stderr}");
    assert!(
        failed[0].starts_with("failed: src/lib.rs:") && failed[0].ends_with(" u"),
        "stderr: {stderr}"
    );
    assert!(!stderr.contains("exited"), "stderr: {stderr}");

    // A run that exits 101 and prints a line for one of its two tests: the other one failed.
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn u() {}\n#[test]\nfn x() {}\n",
    );
    write(
        folder,
        "out-u",
        "running 2 tests\ntest u ... ok\n",
    );
    write(folder, "exit-u", "101");
    std::fs::remove_file(folder.join("out-g")).unwrap();
    let (stdout, stderr) = run();
    let unit = line_of(&stdout, "level unit 2 ");
    assert!(unit.ends_with(" failed 1"), "line: {unit}");
    let failed: Vec<&str> = stderr.lines().filter(|l| l.starts_with("failed: ")).collect();
    assert_eq!(failed.len(), 1, "stderr: {stderr}");
    assert!(
        failed[0].starts_with("failed: src/lib.rs:") && failed[0].ends_with(" x"),
        "stderr: {stderr}"
    );
    let named: Vec<&str> = stderr
        .lines()
        .filter(|l| l.starts_with("stapel: pyramid: the run of unit example "))
        .collect();
    assert_eq!(named.len(), 1, "stderr: {stderr}");
    assert!(named[0].ends_with(" exited 101"), "stderr: {stderr}");

    // The run exits 0; the captured output of the failed `u` holds a line `test x ... FAILED`, which
    // counts for nothing: only `u` failed.
    std::fs::remove_file(folder.join("exit-u")).unwrap();
    write(
        folder,
        "out-u",
        "running 2 tests\ntest u ... FAILED\ntest x ... ok\n\nfailures:\n\n---- u stdout ----\ntest x ... FAILED\n\nfailures:\n    u\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s\n",
    );
    let (stdout, stderr) = run();
    let unit = line_of(&stdout, "level unit 2 ");
    assert!(unit.ends_with(" failed 1"), "line: {unit}");
    let failed: Vec<&str> = stderr.lines().filter(|l| l.starts_with("failed: ")).collect();
    assert_eq!(failed.len(), 1, "stderr: {stderr}");
    assert!(
        failed[0].starts_with("failed: src/lib.rs:") && failed[0].ends_with(" u"),
        "stderr: {stderr}"
    );
}

#[test]
fn time_limit() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    assert!(text.contains("timeout_secs = 3600"));
    std::fs::write(&toml, text.replace("timeout_secs = 3600", "timeout_secs = 10")).unwrap();
    let run = || -> (String, String, std::time::Duration) {
        let started = std::time::Instant::now();
        let out = stapel(dir)
            .args(["pyramid", "--time"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(1);
        (
            String::from_utf8(out.get_output().stdout.clone()).unwrap(),
            String::from_utf8(out.get_output().stderr.clone()).unwrap(),
            started.elapsed(),
        )
    };
    // Each kind with a count has a run that did not finish or did not start: ` incomplete`.
    let all_incomplete = |stdout: &str| {
        let mut seen = 0;
        for line in stdout
            .lines()
            .filter(|l| l.starts_with("level ") || l.starts_with("technique "))
        {
            let count = line.split(' ').nth(2).unwrap();
            assert_eq!(line.ends_with(" incomplete"), count != "0", "line: {line}");
            seen += 1;
        }
        assert!(seen > 0, "stdout: {stdout}");
    };

    // The first run sleeps 15 s: stopped at 10 s, no further run.
    write(folder, "long-run", "");
    let (stdout, stderr, took) = run();
    assert!(took < std::time::Duration::from_secs(14), "took {took:?}");
    all_incomplete(&stdout);
    let lines: Vec<&str> = stderr
        .lines()
        .filter(|l| l.starts_with("stapel: pyramid: time limit of "))
        .collect();
    assert_eq!(
        lines,
        ["stapel: pyramid: time limit of 10 s reached in the run of unit example lib"],
        "stderr: {stderr}"
    );
    let log = log_lines(folder);
    assert_eq!(log.len(), 2, "the build and one run: {log:?}");
    assert!(log[0].contains("--no-run") && log[1].contains("--lib"), "{log:?}");

    // The build sleeps 15 s: stopped, no run at all.
    std::fs::remove_file(folder.join("long-run")).unwrap();
    std::fs::remove_file(folder.join("log")).unwrap();
    write(folder, "long-build", "");
    let (stdout, stderr, took) = run();
    assert!(took < std::time::Duration::from_secs(14), "took {took:?}");
    all_incomplete(&stdout);
    assert!(
        stderr
            .lines()
            .any(|l| l == "stapel: pyramid: time limit of 10 s reached in the build"),
        "stderr: {stderr}"
    );
    let log = log_lines(folder);
    assert_eq!(log.len(), 1, "the build only: {log:?}");

    // The stand-ins were killed: after their sleep ended, none logged a later line.
    std::thread::sleep(std::time::Duration::from_secs(6));
    let log = log_lines(folder);
    assert!(!log.iter().any(|l| l.starts_with("late")), "log: {log:?}");
}

#[test]
fn tests_not_run() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    write(dir, RULE_FILE, &shipped_rules());
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn u() {}\n#[test]\nfn g() { golden(\"z\"); }\n#[test]\n#[should_panic]\nfn zs() { panic!(); }\n",
    );
    write(dir, "tests/api.rs", "#[test]\nfn plain() {}\n");
    std::fs::remove_file(dir.join("tests/gold.rs")).unwrap();
    // `u` is reported ignored; `g` has no line in a run that exits 0; `plain` ran.
    write(folder, "silent-g", "");
    write(
        folder,
        "out-u",
        "running 2 tests\ntest u ... ignored\ntest zs - should panic ... ok\n\ntest result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n",
    );
    write(
        folder,
        "out-plain",
        "running 1 test\ntest plain ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n",
    );
    let out = stapel(dir)
        .args(["pyramid", "--time"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    let line_of = |prefix: &str| -> String {
        stdout
            .lines()
            .find(|l| l.starts_with(prefix))
            .unwrap_or_else(|| panic!("no line {prefix:?} in: {stdout}"))
            .to_string()
    };
    let unit = line_of("level unit 3 ");
    assert!(unit.ends_with(" not-run 2"), "line: {unit}");
    for prefix in ["technique example ", "technique golden "] {
        let line = line_of(prefix);
        assert!(line.ends_with(" not-run 1"), "line: {line}");
    }
    for prefix in ["level library-api ", "level system "] {
        let line = line_of(prefix);
        assert!(!line.contains("not-run"), "line: {line}");
    }
    assert!(!stdout.contains("failed"), "stdout: {stdout}");
    assert!(!stderr.contains("failed"), "stderr: {stderr}");
}

#[test]
fn takes_a_cargo_slot() {
    use std::process::Stdio;
    use std::time::{Duration, Instant};
    let wait_until = |what: &str, mut done: Box<dyn FnMut() -> bool>| {
        let end = Instant::now() + Duration::from_secs(30);
        while !done() {
            assert!(Instant::now() < end, "timed out waiting for {what}");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap().to_path_buf();
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[cargo]\nslots = 1\n");
    std::fs::write(&toml, text).unwrap();

    // The only slot is held by a stand-in process that waits for the file `release`.
    let holder = scratch.path().join("holder");
    std::fs::create_dir_all(&holder).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        let script = format!(
            "#!/bin/sh\n\
             echo started > '{d}/started'\n\
             while [ ! -e '{d}/release' ]; do sleep 0.05; done\n\
             exit 0\n",
            d = holder.display()
        );
        let path = holder.join("cargo");
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let mut hold = std::process::Command::new(assert_cmd::cargo::cargo_bin("stapel"));
    hold.args(["cargo", "hold"])
        .current_dir(dir)
        .env("HOME", &home)
        .env(
            "PATH",
            format!("{}:{}", holder.display(), std::env::var("PATH").unwrap()),
        )
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut holding = hold.spawn().unwrap();
    {
        let started = holder.join("started");
        wait_until("the holder", Box::new(move || started.exists()));
    }

    // Without the flag: no slot is taken, so no wait; the stand-in never ran.
    let out = stapel(dir)
        .arg("pyramid")
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .timeout(Duration::from_secs(20))
        .assert()
        .success();
    assert!(
        !String::from_utf8_lossy(&out.get_output().stderr).contains("waiting for the cargo lock"),
        "{out:?}"
    );
    assert_eq!(log_lines(&folder), Vec::<String>::new());

    // With the flag: the waiting line of STP-42, `waiting for the cargo lock: held by …`, and no log
    // line while the slot is held.
    let err = scratch.path().join("err");
    let mut waiter = std::process::Command::new(assert_cmd::cargo::cargo_bin("stapel"));
    waiter
        .args(["pyramid", "--time"])
        .current_dir(dir)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .stdout(Stdio::null())
        .stderr(std::fs::File::create(&err).unwrap());
    let mut waiting = waiter.spawn().unwrap();
    {
        let err = err.clone();
        wait_until(
            "the wait line",
            Box::new(move || {
                std::fs::read_to_string(&err)
                    .unwrap_or_default()
                    .contains("waiting for the cargo lock: held by ")
            }),
        );
    }
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(log_lines(&folder), Vec::<String>::new(), "ran while held");
    assert!(waiting.try_wait().unwrap().is_none());

    // The slot is freed: the build starts, and it is the first log line.
    std::fs::write(holder.join("release"), "").unwrap();
    {
        let folder = folder.clone();
        wait_until("the build", Box::new(move || !log_lines(&folder).is_empty()));
    }
    let status = waiting.wait().unwrap();
    holding.wait().unwrap();
    assert!(status.success(), "{status:?}");
    let log = log_lines(&folder);
    assert!(log[0].contains("--no-run"), "log: {log:?}");
}

#[test]
fn junit_times() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    // The `[check]` of the fixture becomes a junit one whose command is a shell script: it fails when
    // the old report is still there or when it gets an argument, and it logs the slot mark it sees.
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let text = text
        .replace(
            "runner = \"cargo\"",
            "runner = \"junit\"\ncommand = \"sh run.sh {file}\"\nreport = \"junit.xml\"",
        )
        .replace(&format!("cargo = \"{}\"\n", cargo.display()), "");
    assert!(!text.contains(&cargo.display().to_string()));
    std::fs::write(&toml, text).unwrap();
    for (rel, body) in [
        ("a.test.ts", "it('a', () => {});\n"),
        ("e2e/b.test.ts", "it('b', () => {});\n"),
        ("tests/n.test.ts", "it('nocase', () => {});\n"),
        ("src/s.test.ts", "it('s', () => {});\n"),
    ] {
        write(dir, rel, body);
        git_in(dir, &["add", rel]);
    }
    write(
        dir,
        "run.sh",
        "[ ! -e junit.xml ] || exit 7\n\
         [ \"$#\" = 0 ] || exit 8\n\
         echo \"run $STAPEL_CARGO_LOCK_HELD\" >> ran.log\n\
         printf '<testsuites><testsuite name=\"s\">\\n\
         <testcase classname=\"c\" name=\"a\" time=\"0.5\"/>\\n\
         <testcase classname=\"c\" name=\"b\" time=\"1.3\"/>\\n\
         <testcase classname=\"c\" name=\"x\" time=\"2.0\"/>\\n\
         <testcase classname=\"c\" name=\"s\" time=\"0.0\"><skipped/></testcase>\\n\
         </testsuite></testsuites>\\n' > junit.xml\n",
    );
    write(
        dir,
        "junit.xml",
        "<testsuites><testsuite name=\"old\"><testcase classname=\"c\" name=\"old\" time=\"9.0\"/></testsuite></testsuites>\n",
    );
    let out = stapel(dir)
        .args(["pyramid", "--time"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();

    // No cargo ran; the command ran once, under a slot, and the old report is gone.
    assert_eq!(log_lines(folder), Vec::<String>::new());
    let ran = std::fs::read_to_string(dir.join("ran.log")).unwrap();
    let ran: Vec<&str> = ran.lines().collect();
    assert_eq!(ran.len(), 1, "ran: {ran:?}");
    assert!(ran[0].len() > "run ".len(), "no slot mark: {ran:?}");

    // The time of a kind is the sum of the cases of its tests: matched cases of `a` and `b`, the
    // unmatched case `x` (no file, so no level), the skipped case `s` and the test `nocase` with none.
    let kind_lines: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| l.starts_with("level ") || l.starts_with("technique ") || l.starts_with("no-"))
        .collect();
    assert_eq!(
        kind_lines,
        [
            "level unit 2 0.5s not-run 1",
            "level component 0 0.0s",
            "level library-api 1 0.0s",
            "level system 0 0.0s",
            "level e2e 1 1.3s",
            "technique example 5 3.8s not-run 1",
            "technique golden 0 0.0s",
            "technique property-based 0 0.0s",
            "no-level 1 2.0s",
            "no-technique 0 0.0s",
        ],
        "stdout: {stdout}"
    );
    assert!(!stdout.contains("unfound"), "unfound line: {stdout}");
    assert!(!stdout.contains("9.0s"), "old report read: {stdout}");
}

#[test]
fn junit_failures() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let text = text
        .replace(
            "runner = \"cargo\"",
            "runner = \"junit\"\ncommand = \"sh run.sh {file}\"\nreport = \"junit.xml\"",
        )
        .replace(&format!("cargo = \"{}\"\n", cargo.display()), "")
        .replace("timeout_secs = 3600", "timeout_secs = 10");
    assert!(text.contains("timeout_secs = 10") && !text.contains("3600"));
    std::fs::write(&toml, &text).unwrap();
    let run = |code: i32| -> (String, String) {
        let out = stapel(dir)
            .args(["pyramid", "--time"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(code);
        (
            String::from_utf8(out.get_output().stdout.clone()).unwrap(),
            String::from_utf8(out.get_output().stderr.clone()).unwrap(),
        )
    };
    let old = "<testsuites><testsuite name=\"old\"><testcase classname=\"c\" name=\"old\" time=\"9.0\"/></testsuite></testsuites>\n";

    for (rel, body) in [
        ("a.test.ts", "it('a', () => {});\n"),
        ("e2e/b.test.ts", "it('b', () => {});\n"),
        ("t.test.ts", "test.each([1, 2])('t %i', () => {});\n"),
    ] {
        write(dir, rel, body);
        git_in(dir, &["add", rel]);
    }

    // A `failure` and an `error` element, two failed cases of a template test and an unmatched failed
    // case: each counts one failed test on its level and technique lines.
    write(
        dir,
        "run.sh",
        "printf '<testsuites><testsuite name=\"s\">\\n\
         <testcase classname=\"c\" name=\"a\" time=\"0.5\"><failure message=\"x\"/></testcase>\\n\
         <testcase classname=\"c\" name=\"b\" time=\"1.0\"><error message=\"y\"/></testcase>\\n\
         <testcase classname=\"c\" name=\"c\" time=\"0.5\"/>\\n\
         <testcase classname=\"c\" name=\"t 1\" time=\"0.5\"><failure message=\"x\"/></testcase>\\n\
         <testcase classname=\"c\" name=\"t 2\" time=\"0.5\"><failure message=\"x\"/></testcase>\\n\
         <testcase classname=\"c\" name=\"u\" time=\"0.5\"><failure message=\"x\"/></testcase>\\n\
         </testsuite></testsuites>\\n' > junit.xml\n\
         exit 1\n",
    );
    let (stdout, stderr) = run(1);
    for line in [
        "level unit 3 1.5s failed 3",
        "level e2e 1 1.0s failed 1",
        "technique example 6 3.5s failed 5",
        "no-level 2 1.0s failed 1",
    ] {
        assert!(stdout.lines().any(|l| l == line), "no {line:?} in: {stdout}");
    }
    assert!(!stdout.contains("unfound"), "unfound line: {stdout}");
    let failed: Vec<&str> = stderr.lines().filter(|l| l.starts_with("failed: ")).collect();
    assert_eq!(
        failed,
        [
            "failed: a.test.ts:1 a",
            "failed: e2e/b.test.ts:1 b",
            "failed: t.test.ts:1 t 1",
            "failed: t.test.ts:1 t 2",
            "failed: -:- u",
        ],
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains("pyramid: 5 tests failed, 0 runs failed"),
        "summary line: {stderr}"
    );
    assert!(
        !stderr.contains("the junit command exited"),
        "exited line with failure elements: {stderr}"
    );

    // A command that exits 3 with a clean report.
    write(
        dir,
        "run.sh",
        "printf '<testsuites><testsuite name=\"s\">\\n\
         <testcase classname=\"c\" name=\"a\" time=\"0.5\"/>\\n\
         </testsuite></testsuites>\\n' > junit.xml\n\
         exit 3\n",
    );
    let (stdout, stderr) = run(1);
    assert!(
        stderr
            .lines()
            .any(|l| l == "stapel: pyramid: the junit command exited 3"),
        "stderr: {stderr}"
    );
    assert!(
        stdout.lines().any(|l| l == "technique example 3 0.5s"),
        "stdout: {stdout}"
    );
    assert!(!stdout.contains("unfound"), "unfound line: {stdout}");

    // A command that writes no report while an old one existed.
    write(dir, "run.sh", "exit 0\n");
    write(dir, "junit.xml", old);
    let (stdout, stderr) = run(1);
    assert!(
        stderr
            .lines()
            .any(|l| l == "stapel: pyramid: junit.xml: no report"),
        "stderr: {stderr}"
    );
    assert!(!stdout.contains("9.0s"), "old report read: {stdout}");

    // A command path that does not exist: exit 2.
    std::fs::write(
        &toml,
        text.replace("sh run.sh {file}", "./no-such-program {file}"),
    )
    .unwrap();
    let (_, stderr) = run(2);
    assert!(stderr.contains("did not start"), "stderr: {stderr}");
    std::fs::write(&toml, &text).unwrap();

    // The time limit: a command that sleeps 15 s is stopped at 10 s.
    write(dir, "run.sh", "sleep 15\n");
    let started = std::time::Instant::now();
    let (stdout, stderr) = run(1);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(14),
        "took {:?}",
        started.elapsed()
    );
    assert!(!stdout.contains("unfound"), "unfound line: {stdout}");
    // A run that was stopped leaves every kind line incomplete, also a line with count 0.
    let kind_lines: Vec<&str> = stdout
        .lines()
        .filter(|l| l.starts_with("level ") || l.starts_with("technique ") || l.starts_with("no-"))
        .collect();
    assert!(!kind_lines.is_empty(), "stdout: {stdout}");
    for line in kind_lines {
        assert!(line.ends_with(" incomplete"), "line: {line}");
    }
    assert!(
        stderr
            .lines()
            .any(|l| l == "stapel: pyramid: time limit of 10 s reached in the junit run"),
        "stderr: {stderr}"
    );

    // No cargo ran in any case.
    assert_eq!(log_lines(folder), Vec::<String>::new());
}

// STP-85 AC-8 (X1-3): the own result line of the failing test `u` is broken, and its captured output holds
// the line `test u ... ok`. The run exits 101. The text of a test file is skipped from its first heading,
// so `u` has no line and is named as failed.
#[test]
fn broken_result_line() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    write(dir, RULE_FILE, &shipped_rules());
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n");
    write(dir, "tests/api.rs", "#[test]\nfn plain() {}\n");
    std::fs::remove_file(dir.join("tests/gold.rs")).unwrap();
    write(
        folder,
        "out-u",
        "running 1 test\nchild texttest u ... FAILED\n\nfailures:\n\n---- u stdout ----\ntest u ... ok\n\nfailures:\n    u\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s\n",
    );
    write(folder, "exit-u", "101");
    let out = stapel(dir)
        .args(["pyramid", "--time"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .code(1);
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    let failed: Vec<&str> = stderr.lines().filter(|l| l.starts_with("failed: ")).collect();
    assert_eq!(failed.len(), 1, "stderr: {stderr}");
    assert!(
        failed[0].starts_with("failed: src/lib.rs:") && failed[0].ends_with(" u"),
        "stderr: {stderr}"
    );
}
