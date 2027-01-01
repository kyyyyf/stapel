//! STP-42: `stapel check` names the failing tests of a failing suite.

mod common;

use common::{commit, last_record, read, stapel, write};
use std::path::Path;

/// A repository with a one-crate workspace, ticket ABC-1 and one passing step, all committed.
fn repo_with_a_step() -> tempfile::TempDir {
    let repo = common::git_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n",
    );
    write(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
    write(
        dir,
        "Cargo.lock",
        "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n",
    );
    write(dir, ".gitignore", "/target\n");
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    stapel(dir).args(["new", "First"]).assert().success();
    commit(dir, "initial");
    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "#[test]\nfn needs_two() {\n    // fake: needs pub fn two\n}\n",
    );
    commit(dir, "ABC-1 step 1 RED: two is missing");
    write(
        dir,
        "crates/tiny/src/lib.rs",
        "pub fn one() {}\npub fn two() {}\n",
    );
    commit(dir, "ABC-1 step 1 GREEN: two");
    repo
}

/// A `[check] cargo` stand-in: a whole-suite run (`--workspace`) prints the file `canned` as real cargo
/// does (the `Compiling`, `Running`, `Doc-tests` and `error` lines on standard error, the rest on
/// standard output) and exits with the code in the file `code`; every other run goes to the fake cargo.
fn canned_cargo(scripts: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(scripts.join("real")).unwrap();
    let real = common::fake_cargo(&scripts.join("real"));
    let path = scripts.join("cargo");
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\ncase \"$*\" in\n*--workspace*)\n  awk '/^ *(Running|Doc-tests|Compiling) |^error/ {{ print > \"/dev/stderr\"; next }} {{ print }}' {dir}/canned\n  exit $(cat {dir}/code)\n  ;;\nesac\nexec {real} \"$@\"\n",
            dir = scripts.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_string_lossy().into_owned()
}

/// Sets `[check] cargo` to `cargo` and commits it.
fn configure(dir: &Path, cargo: &str) {
    let text = read(dir, ".stapel/stapel.toml");
    let text: String = text
        .lines()
        .map(|l| {
            if l.starts_with("timeout_secs = ") {
                format!("{l}\ncargo = \"{cargo}\"\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    write(dir, ".stapel/stapel.toml", &text);
    commit(dir, "ABC-1: the check keys");
}

/// Runs `stapel check ABC-1 --level head` with the suite printing `output` and exiting `code`;
/// returns the lines of the output and the last record.
fn check_with(
    dir: &Path,
    scripts: &Path,
    output: &str,
    code: i32,
) -> (Vec<String>, serde_json::Value) {
    std::fs::write(scripts.join("canned"), output).unwrap();
    std::fs::write(scripts.join("code"), code.to_string()).unwrap();
    let out = stapel(dir)
        .args(["check", "ABC-1", "--level", "head"])
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    assert!(
        lines.iter().any(|l| l.starts_with("suite: ")),
        "no suite line: {text}"
    );
    (lines, last_record(dir))
}

/// The line after the suite line, if any.
fn after_suite(lines: &[String]) -> Option<&str> {
    let at = lines.iter().position(|l| l.starts_with("suite: "))?;
    lines.get(at + 1).map(String::as_str)
}

fn failing_lines(lines: &[String]) -> usize {
    lines.iter().filter(|l| l.starts_with("failing:")).count()
}

// AC-8: the failing names of a failing cargo suite, with the target; a doc test after its
// `Doc-tests` line; at most 20 distinct names and the rest counted; no line and no key otherwise.
#[test]
fn cargo_names_failing_tests() {
    let repo = repo_with_a_step();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    configure(dir, &canned_cargo(scripts.path()));
    let s = scripts.path();

    // 3 failing tests in two targets.
    let two_targets = "\
   Compiling tiny v0.1.0
     Running unittests src/lib.rs (target/debug/deps/tiny-0123abcd)

running 2 tests
test alpha::first ... FAILED
test alpha::fine ... ok

failures:
    alpha::first

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/basic.rs (target/debug/deps/basic-4567ef01)

running 2 tests
test beta::second ... FAILED
test beta::third ... FAILED

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";
    let (lines, record) = check_with(dir, s, two_targets, 101);
    assert_eq!(
        after_suite(&lines),
        Some("failing: tiny alpha::first, basic beta::second, basic beta::third"),
        "{lines:?}"
    );
    assert_eq!(
        record["suite"]["failing"],
        serde_json::json!(["tiny alpha::first", "basic beta::second", "basic beta::third"]),
        "{record}"
    );
    assert_eq!(record["suite"]["failing_more"], 0, "{record}");
    assert_eq!(record["suite"]["failed"], 3, "{record}");

    // `tests::x` failing in two crates: two names, each with its binary name.
    let two_crates = "\
     Running unittests src/lib.rs (target/debug/deps/stapel_core-0123abcd)

running 1 test
test tests::x ... FAILED

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/check_junit.rs (target/debug/deps/check_junit-4567ef01)

running 1 test
test tests::x ... FAILED

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";
    let (lines, record) = check_with(dir, s, two_crates, 101);
    assert_eq!(
        after_suite(&lines),
        Some("failing: stapel_core tests::x, check_junit tests::x"),
        "{lines:?}"
    );
    assert_eq!(
        record["suite"]["failing"],
        serde_json::json!(["stapel_core tests::x", "check_junit tests::x"]),
        "{record}"
    );

    // A failing doc test after a `Doc-tests tiny` line.
    let doc = "\
     Running unittests src/lib.rs (target/debug/deps/tiny-0123abcd)

running 1 test
test fine ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests tiny

running 1 test
test src/lib.rs - one (line 3) ... FAILED

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";
    let (lines, record) = check_with(dir, s, doc, 101);
    assert_eq!(
        after_suite(&lines),
        Some("failing: doc tiny src/lib.rs - one (line 3)"),
        "{lines:?}"
    );
    assert_eq!(
        record["suite"]["failing"],
        serde_json::json!(["doc tiny src/lib.rs - one (line 3)"]),
        "{record}"
    );
    assert_eq!(record["suite"]["failing_more"], 0, "{record}");

    // 25 failing: the first 20 and `and 5 more`.
    let mut many = String::from(
        "     Running unittests src/lib.rs (target/debug/deps/tiny-0123abcd)\n\nrunning 25 tests\n",
    );
    for i in 1..=25 {
        many.push_str(&format!("test t{i:02} ... FAILED\n"));
    }
    many.push_str("\ntest result: FAILED. 0 passed; 25 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n");
    let first_20: Vec<String> = (1..=20).map(|i| format!("tiny t{i:02}")).collect();
    let (lines, record) = check_with(dir, s, &many, 101);
    assert_eq!(
        after_suite(&lines),
        Some(format!("failing: {} and 5 more", first_20.join(", ")).as_str()),
        "{lines:?}"
    );
    assert_eq!(record["suite"]["failing"], serde_json::json!(first_20), "{record}");
    assert_eq!(record["suite"]["failing_more"], 5, "{record}");

    // One name printed twice is one name.
    let twice = "\
     Running unittests src/lib.rs (target/debug/deps/tiny-0123abcd)

running 1 test
test same ... FAILED

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/tiny-0123abcd)

running 1 test
test same ... FAILED
";
    let (lines, record) = check_with(dir, s, twice, 101);
    assert_eq!(after_suite(&lines), Some("failing: tiny same"), "{lines:?}");
    assert_eq!(record["suite"]["failing"], serde_json::json!(["tiny same"]), "{record}");
    assert_eq!(record["suite"]["failing_more"], 0, "{record}");

    // A compile failure names no test: no line, no key.
    let broken = "error: could not compile `tiny` (lib) due to 1 previous error\n";
    let (lines, record) = check_with(dir, s, broken, 101);
    assert_eq!(failing_lines(&lines), 0, "{lines:?}");
    assert!(record["suite"].get("failing").is_none(), "{record}");
    assert!(record["suite"].get("failing_more").is_none(), "{record}");

    // A passing suite: no line, no key.
    let passing = "\
     Running unittests src/lib.rs (target/debug/deps/tiny-0123abcd)

running 1 test
test fine ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";
    let (lines, record) = check_with(dir, s, passing, 0);
    assert_eq!(failing_lines(&lines), 0, "{lines:?}");
    assert_eq!(record["suite"]["outcome"], "pass", "{record}");
    assert!(record["suite"].get("failing").is_none(), "{record}");
    assert!(record["suite"].get("failing_more").is_none(), "{record}");
}

// AC-9: the failing names of a failing junit suite, `<suite> <case>` of each failed case in report
// order, distinct; no line and no key without a failed case.
#[test]
fn junit_names_failing_tests() {
    let repo = common::junit_repo();
    let dir = repo.dir();
    let t = repo.tools.path();
    // The Per-file run (one argument) passes after the GREEN; the suite run prints `canned`.
    std::fs::write(
        t.join("suite.sh"),
        format!(
            "if [ \"$#\" = 1 ]; then\n  if [ -e src/ok.ts ]; then printf '%s' '<testsuites><testsuite name=\"s\"><testcase classname=\"\" name=\" one\"/></testsuite></testsuites>' > junit.xml; exit 0; fi\n  printf '%s' '<testsuites><testsuite name=\"s\"><testcase classname=\"\" name=\" one\"><failure message=\"x\"/></testcase></testsuite></testsuites>' > junit.xml\n  exit 1\nfi\ncat '{t}/canned' > junit.xml\nexit $(cat '{t}/code')\n",
            t = t.display()
        ),
    )
    .unwrap();
    let config = read(dir, ".stapel/stapel.toml");
    let config: String = config
        .lines()
        .map(|l| {
            if l.starts_with("command = ") {
                format!("command = \"sh {} {{file}}\"\n", t.join("suite.sh").display())
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    write(dir, ".stapel/stapel.toml", &config);
    commit(dir, "ABC-1: a suite command");
    write(
        dir,
        "__tests__/x.test.ts",
        "it(\"one\", () => { /* needs src/ok.ts */ });\n",
    );
    commit(dir, "ABC-1 step 1 RED: one");
    write(dir, "src/ok.ts", "export const ok = 1;\n");
    commit(dir, "ABC-1 step 1 GREEN: one");

    let report = |suites: &[(&str, Vec<(String, bool)>)]| {
        let mut xml = String::from("<testsuites>");
        for (suite, cases) in suites {
            xml.push_str(&format!("<testsuite name=\"{suite}\">"));
            for (name, failed) in cases {
                let body = if *failed { "<failure message=\"x\"/>" } else { "" };
                xml.push_str(&format!(
                    "<testcase classname=\"\" name=\" {name}\">{body}</testcase>"
                ));
            }
            xml.push_str("</testsuite>");
        }
        xml.push_str("</testsuites>\n");
        xml
    };
    let c = |name: &str, failed: bool| (name.to_string(), failed);

    // Two failed cases and one passed, in two suites.
    let xml = report(&[
        ("a", vec![c("first", true), c("fine", false)]),
        ("b", vec![c("second", true)]),
    ]);
    let (lines, record) = check_with(dir, t, &xml, 1);
    assert_eq!(after_suite(&lines), Some("failing: a first, b second"), "{lines:?}");
    assert_eq!(
        record["suite"]["failing"],
        serde_json::json!(["a first", "b second"]),
        "{record}"
    );
    assert_eq!(record["suite"]["failing_more"], 0, "{record}");
    assert_eq!(record["suite"]["failed"], 2, "{record}");

    // One failed case named twice is one name.
    let xml = report(&[("a", vec![c("same", true), c("same", true)])]);
    let (lines, record) = check_with(dir, t, &xml, 1);
    assert_eq!(after_suite(&lines), Some("failing: a same"), "{lines:?}");
    assert_eq!(record["suite"]["failing"], serde_json::json!(["a same"]), "{record}");
    assert_eq!(record["suite"]["failed"], 2, "{record}");

    // 25 failed cases: the first 20 and `and 5 more`.
    let many: Vec<(String, bool)> = (1..=25).map(|i| (format!("t{i:02}"), true)).collect();
    let xml = report(&[("a", many)]);
    let first_20: Vec<String> = (1..=20).map(|i| format!("a t{i:02}")).collect();
    let (lines, record) = check_with(dir, t, &xml, 1);
    assert_eq!(
        after_suite(&lines),
        Some(format!("failing: {} and 5 more", first_20.join(", ")).as_str()),
        "{lines:?}"
    );
    assert_eq!(record["suite"]["failing"], serde_json::json!(first_20), "{record}");
    assert_eq!(record["suite"]["failing_more"], 5, "{record}");

    // A passing report: no line, no key.
    let xml = report(&[("a", vec![c("fine", false)])]);
    let (lines, record) = check_with(dir, t, &xml, 0);
    assert_eq!(failing_lines(&lines), 0, "{lines:?}");
    assert_eq!(record["suite"]["outcome"], "pass", "{record}");
    assert!(record["suite"].get("failing").is_none(), "{record}");
    assert!(record["suite"].get("failing_more").is_none(), "{record}");
}

// STP-85 AC-19: a failing test with `#[should_panic]` keeps ` - should panic` in its name on the line
// `failing:` and in the record, beside another failing test.
#[test]
fn should_panic_name_stays() {
    let repo = repo_with_a_step();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    configure(dir, &canned_cargo(scripts.path()));
    let output = "\
     Running unittests src/lib.rs (target/debug/deps/tiny-0123abcd)

running 2 tests
test expects_a_panic - should panic ... FAILED
test plain_failure ... FAILED

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";
    let (lines, record) = check_with(dir, scripts.path(), output, 101);
    assert_eq!(
        after_suite(&lines),
        Some("failing: tiny expects_a_panic - should panic, tiny plain_failure"),
        "{lines:?}"
    );
    assert_eq!(
        record["suite"]["failing"],
        serde_json::json!(["tiny expects_a_panic - should panic", "tiny plain_failure"]),
        "{record}"
    );
    assert_eq!(record["suite"]["failed"], 2, "{record}");
}

// STP-85 AC-17: a ticket suite of 501 members runs in two cargo runs (500 and 1 names). The failing
// tests and the slowest files of each run are named: failures in both runs, in the second only, and
// one name in both runs (in two files, and in the same file).
#[test]
fn failures_of_two_runs() {
    use common::{git_config, git_in, stapel_repo};
    use std::os::unix::fs::PermissionsExt;

    /// The text of libtest for one test file: `tests` are (name, failed); a failing test has a Message.
    fn file(tests: &[(&str, bool)], secs: &str) -> String {
        let word = if tests.len() == 1 { "test" } else { "tests" };
        let mut t = format!("\nrunning {} {word}\n", tests.len());
        for (name, failed) in tests {
            let result = if *failed { "FAILED" } else { "ok" };
            t.push_str(&format!("test {name} ... {result}\n"));
        }
        let failing: Vec<&str> = tests.iter().filter(|t| t.1).map(|t| t.0).collect();
        if !failing.is_empty() {
            t.push_str("\nfailures:\n\n");
            for name in &failing {
                t.push_str(&format!("---- {name} stdout ----\nboom\n\n"));
            }
            t.push_str("\nfailures:\n");
            for name in &failing {
                t.push_str(&format!("    {name}\n"));
            }
        }
        let status = if failing.is_empty() { "ok" } else { "FAILED" };
        t.push_str(&format!(
            "\ntest result: {status}. {} passed; {} failed; 0 ignored; 0 measured; 0 filtered out; finished in {secs}s\n",
            tests.len() - failing.len(),
            failing.len()
        ));
        t
    }
    let running = |file: &str, krate: &str| {
        format!("     Running {file} (target/debug/deps/{krate}-0123abcd)\n")
    };

    let scratch = tempfile::tempdir().unwrap();
    let folder = scratch.path().join("standin");
    std::fs::create_dir_all(&folder).unwrap();
    let repo = stapel_repo();
    let dir = repo.path();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = stapel_testkit::fake_cargo_path(&scratch.path().join("bin"));
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/main.rs", "fn main() {}\n");
    let names: Vec<String> = (0..=500).map(|n| format!("m{n:03}")).collect();
    let lib: String = names
        .iter()
        .map(|n| format!("#[test]\nfn {n}() {{}}\n"))
        .collect();
    write(dir, "src/lib.rs", &lib);
    let rules = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/config/test-kinds/cargo.toml");
    write(
        dir,
        ".stapel/config/test-kinds/cargo.toml",
        &std::fs::read_to_string(&rules).unwrap(),
    );
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    // The `--workspace` run of the first 500 names prints `run1.out` and `run1.err` and exits with
    // `code1`; the run of the last name does the same with `run2` and `code2`. A build prints nothing.
    // A run of the step's test passes when the library has `fn two`.
    let script = format!(
        "#!/bin/sh\n\
         case \"$*\" in\n\
         \x20 *--workspace*)\n\
         \x20   case \"$*\" in *--no-run*) exit 0 ;; esac\n\
         \x20   case \"$*\" in *m500*) n=2 ;; *) n=1 ;; esac\n\
         \x20   cat '{d}/run'$n'.out'\n\
         \x20   cat '{d}/run'$n'.err' >&2\n\
         \x20   exit $(cat '{d}/code'$n) ;;\n\
         \x20 *) echo '     Running tests/step.rs (target/debug/deps/step-0000000000000000)' >&2\n\
         \x20    echo 'running 1 test'\n\
         \x20    if grep -q 'fn two' src/lib.rs; then\n\
         \x20      echo 'test needs_two ... ok'; echo; echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 0\n\
         \x20    fi\n\
         \x20    echo 'test needs_two ... FAILED'; echo; echo 'failures:'; echo '    needs_two'; echo\n\
         \x20    echo 'test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 101 ;;\n\
         esac\n",
        d = folder.display()
    );
    let cargo = folder.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(&format!(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ncargo = \"{}\"\njobs = 3\ntest_threads = 2\n\n[suites.ticket]\nlevels = [\"unit\"]\n",
        cargo.display()
    ));
    std::fs::write(&toml, text).unwrap();
    write(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    git_config(dir, "user.email", "test@example.invalid");
    stapel(dir).args(["new", "First"]).assert().success();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "initial"]);
    write(
        dir,
        "crates/tiny/tests/step.rs",
        "#[test]\nfn needs_two() {\n    assert_eq!(2, 2);\n}\n",
    );
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1 step 1 RED: two is missing"]);
    write(dir, "src/lib.rs", &format!("pub fn two() {{}}\n{lib}"));
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: two"]);

    // Puts the output of a run; the check at `head` follows; returns its lines and the last record.
    let check = |run1: (&str, &str, i32), run2: (&str, &str, i32)| {
        for (n, (out, err, code)) in [(1, run1), (2, run2)] {
            std::fs::write(folder.join(format!("run{n}.out")), out).unwrap();
            std::fs::write(folder.join(format!("run{n}.err")), err).unwrap();
            std::fs::write(folder.join(format!("code{n}")), code.to_string()).unwrap();
        }
        let out = stapel(dir)
            .args(["check", "ABC-1", "--level", "head"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let lines: Vec<String> = text.lines().map(str::to_string).collect();
        assert!(lines.iter().any(|l| l == "ticket suite: 501 tests"), "{text}");
        assert!(lines.iter().any(|l| l.starts_with("suite: ")), "{text}");
        (lines, last_record(dir))
    };
    let slowest = |lines: &[String]| lines.iter().find(|l| l.starts_with("slowest: ")).cloned();

    // A failing test in each run, in two files of each: the names and the slowest files of both runs.
    let run1 = format!(
        "{}{}",
        file(&[("fine", false), ("alpha", true), ("other", false)], "0.50"),
        file(&[("one_ok", false)], "4.00")
    );
    let run2 = format!(
        "{}{}",
        file(&[("beta", true), ("fine2", false)], "0.25"),
        file(&[("gamma", true), ("ok2", false)], "3.00")
    );
    let err1 = format!("{}{}", running("unittests src/lib.rs", "pkg"), running("tests/one.rs", "one"));
    let err2 = format!("{}{}", running("unittests src/lib.rs", "pkg"), running("tests/two.rs", "two"));
    let (lines, record) = check((&run1, &err1, 101), (&run2, &err2, 101));
    assert_eq!(
        after_suite(&lines),
        Some("failing: pkg alpha, pkg beta, two gamma"),
        "{lines:?}"
    );
    assert_eq!(
        record["suite"]["failing"],
        serde_json::json!(["pkg alpha", "pkg beta", "two gamma"]),
        "{record}"
    );
    assert_eq!(record["suite"]["failing_more"], 0, "{record}");
    assert_eq!(record["suite"]["passed"], 5, "{record}");
    assert_eq!(record["suite"]["failed"], 3, "{record}");
    assert_eq!(
        slowest(&lines).as_deref(),
        Some("slowest: one 4.00 s, two 3.00 s, pkg 0.50 s, pkg 0.25 s"),
        "{lines:?}"
    );

    // A failing test in the second run only.
    let run1 = file(&[("fine", false), ("other", false)], "0.10");
    let run2 = file(&[("beta", true), ("fine2", false)], "0.25");
    let err1 = running("unittests src/lib.rs", "pkg");
    let (lines, record) = check((&run1, &err1, 0), (&run2, &err1, 101));
    assert_eq!(after_suite(&lines), Some("failing: pkg beta"), "{lines:?}");
    assert_eq!(record["suite"]["failing"], serde_json::json!(["pkg beta"]), "{record}");
    assert_eq!(record["suite"]["failed"], 1, "{record}");

    // The same name in both runs, in two files: two names.
    let run1 = file(&[("same", true), ("fine", false)], "0.50");
    let run2 = file(&[("same", true), ("fine2", false)], "0.25");
    let err2 = running("tests/one.rs", "one");
    let (lines, record) = check((&run1, &err1, 101), (&run2, &err2, 101));
    assert_eq!(after_suite(&lines), Some("failing: pkg same, one same"), "{lines:?}");
    assert_eq!(
        record["suite"]["failing"],
        serde_json::json!(["pkg same", "one same"]),
        "{record}"
    );

    // The same name in both runs, in the same file: one name.
    let (lines, record) = check((&run1, &err1, 101), (&run2, &err1, 101));
    assert_eq!(after_suite(&lines), Some("failing: pkg same"), "{lines:?}");
    assert_eq!(record["suite"]["failing"], serde_json::json!(["pkg same"]), "{record}");
    assert_eq!(record["suite"]["failed"], 2, "{record}");
}

// STP-85 AC-18: a line `test result:` in a Message, or on the standard error, is not counted. Cases: a
// nested summary of passed tests, a nested summary with a failed test, and a summary of failed tests on
// the standard error of a passing suite.
#[test]
fn nested_summary_is_not_counted() {
    use std::os::unix::fs::PermissionsExt;
    let repo = repo_with_a_step();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    // A `--workspace` build prints nothing; the run prints `out` on standard output and `err` on
    // standard error, and exits with the code in `code`; every other run goes to the fake cargo.
    std::fs::create_dir_all(scripts.path().join("real")).unwrap();
    let real = common::fake_cargo(&scripts.path().join("real"));
    let cargo = scripts.path().join("cargo");
    std::fs::write(
        &cargo,
        format!(
            "#!/bin/sh\ncase \"$*\" in\n*--workspace*)\n  case \"$*\" in *--no-run*) exit 0 ;; esac\n  cat {d}/out\n  cat {d}/err >&2\n  exit $(cat {d}/code)\n  ;;\nesac\nexec {real} \"$@\"\n",
            d = scripts.path().display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    configure(dir, &cargo.to_string_lossy());
    let running = "     Running unittests src/lib.rs (target/debug/deps/tiny-0123abcd)\n";
    let check = |out: &str, err: &str, code: i32| {
        std::fs::write(scripts.path().join("out"), out).unwrap();
        std::fs::write(scripts.path().join("err"), err).unwrap();
        std::fs::write(scripts.path().join("code"), code.to_string()).unwrap();
        let out = stapel(dir)
            .args(["check", "ABC-1", "--level", "head"])
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let lines: Vec<String> = text.lines().map(str::to_string).collect();
        assert!(lines.iter().any(|l| l.starts_with("suite: ")), "{text}");
        (lines, last_record(dir))
    };

    // A nested summary of passed tests in the Message of a failing test.
    let passed = "\
running 2 tests
test alpha ... FAILED
test fine ... ok

failures:

---- alpha stdout ----
running 3 tests
test inner_a ... ok
test inner_b ... ok
test inner_c ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


failures:
    alpha

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";
    let (lines, record) = check(passed, running, 101);
    assert_eq!(after_suite(&lines), Some("failing: tiny alpha"), "{lines:?}");
    assert_eq!(record["suite"]["outcome"], "fail", "{record}");
    assert_eq!(record["suite"]["passed"], 1, "{record}");
    assert_eq!(record["suite"]["failed"], 1, "{record}");
    assert_eq!(record["suite"]["ignored"], 0, "{record}");

    // A nested summary with a failed test.
    let failed = "\
running 2 tests
test alpha ... FAILED
test fine ... ok

failures:

---- alpha stdout ----
running 4 tests
test inner_a ... ok
test inner_b ... FAILED
test inner_c ... ok
test inner_d ... ok

failures:
    inner_b

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


failures:
    alpha

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";
    let (lines, record) = check(failed, running, 101);
    assert_eq!(after_suite(&lines), Some("failing: tiny alpha"), "{lines:?}");
    assert_eq!(record["suite"]["passed"], 1, "{record}");
    assert_eq!(record["suite"]["failed"], 1, "{record}");
    assert_eq!(record["suite"]["ignored"], 0, "{record}");

    // A summary of failed tests on the standard error of a passing suite.
    let fine = "\
running 1 test
test fine ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";
    let err = format!(
        "{running}test result: FAILED. 7 passed; 3 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.00s\n"
    );
    let (lines, record) = check(fine, &err, 0);
    assert_eq!(failing_lines(&lines), 0, "{lines:?}");
    assert_eq!(record["suite"]["outcome"], "pass", "{record}");
    assert_eq!(record["suite"]["passed"], 1, "{record}");
    assert_eq!(record["suite"]["failed"], 0, "{record}");
    assert_eq!(record["suite"]["ignored"], 0, "{record}");
}

// STP-85 AC-18, X2-1: one failing file in a cargo run of the suite, whose first Message holds a nested run
// with two failing names of the file, its list and its summary, then `running 1 test` and `test zz ... FAILED`.
// The lines `failing:` and `slowest:`, the counts and the record come from the Own lines only.
#[test]
fn nested_failures_in_the_suite() {
    let repo = repo_with_a_step();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let cargo = canned_cargo(scripts.path());
    configure(dir, &cargo);
    let output = "\
     Running tests/one.rs (target/debug/deps/one-0123abcd)

running 1 test
test fine ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s

     Running tests/two.rs (target/debug/deps/two-0123abcd)

running 2 tests
test a ... FAILED
test b ... FAILED

failures:

---- a stdout ----
running 2 tests
test a ... FAILED
test b ... FAILED

failures:

---- b stdout ----
inner boom

failures:
    a
    b

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.00s

running 1 test
test zz ... FAILED

---- b stdout ----
boom


failures:
    a
    b

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.00s
";
    let (lines, record) = check_with(dir, scripts.path(), output, 101);
    assert_eq!(after_suite(&lines), Some("failing: two a, two b"), "{lines:?}");
    let slowest = lines.iter().find(|l| l.starts_with("slowest: "));
    assert_eq!(slowest.map(String::as_str), Some("slowest: two 2.00 s, one 0.10 s"), "{lines:?}");
    assert_eq!(record["suite"]["failing"], serde_json::json!(["two a", "two b"]), "{record}");
    assert_eq!(record["suite"]["passed"], 1, "{record}");
    assert_eq!(record["suite"]["failed"], 2, "{record}");
    assert_eq!(record["suite"]["ignored"], 0, "{record}");
    let targets: Vec<&str> = record["slowest"]
        .as_array()
        .map(|a| a.iter().filter_map(|o| o["target"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(targets, ["two", "one"], "{record}");
}

// STP-87 AC-15: two failing files in one cargo run of the suite (a run of the suite has no `--no-fail-fast`, but
// a canned output can hold both, and the last Closing list then names a test whose result line the first
// reading did skip: a failing file was lost). The first Message of the first file holds a nested run with its
// own failing name, its list and its summary. The lines `failing:` and `slowest:`, the counts and the record
// come from the Own lines only, and the output is read to the same result each time.
#[test]
fn lost_file_with_a_nested_run() {
    let repo = repo_with_a_step();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let cargo = canned_cargo(scripts.path());
    configure(dir, &cargo);
    let output = "\
     Running tests/one.rs (target/debug/deps/one-0123abcd)

running 3 tests
test a ... FAILED
test fine ... ok
test other ... ok

failures:

---- a stdout ----
running 1 test
test inner ... FAILED

failures:

---- inner stdout ----
nested boom

failures:
    inner

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.00s


failures:
    a

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.00s

     Running tests/two.rs (target/debug/deps/two-0123abcd)

running 2 tests
test b ... FAILED
test ok2 ... ignored

failures:

---- b stdout ----
boom


failures:
    b

test result: FAILED. 0 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.00s
";
    let (lines, record) = check_with(dir, scripts.path(), output, 101);
    assert_eq!(after_suite(&lines), Some("failing: one a, two b"), "{lines:?}");
    let slowest = lines.iter().find(|l| l.starts_with("slowest: "));
    assert_eq!(slowest.map(String::as_str), Some("slowest: two 2.00 s, one 1.00 s"), "{lines:?}");
    assert_eq!(record["suite"]["outcome"], "fail", "{record}");
    assert_eq!(record["suite"]["failing"], serde_json::json!(["one a", "two b"]), "{record}");
    assert_eq!(record["suite"]["passed"], 2, "{record}");
    assert_eq!(record["suite"]["failed"], 2, "{record}");
    assert_eq!(record["suite"]["ignored"], 1, "{record}");
    let targets: Vec<&str> = record["slowest"]
        .as_array()
        .map(|a| a.iter().filter_map(|o| o["target"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(targets, ["two", "one"], "{record}");
}

// STP-85 AC-18, X3-1: the real output of cargo 1.100.1 for a unit test file and two outputs of the doc tests
// of one crate, both failing (`--no-fail-fast` is not needed for doc tests). The standard error names two
// targets for three File outputs. The counts and the failing tests are those of all three outputs.
#[test]
fn two_outputs_of_the_doc_tests() {
    let repo = repo_with_a_step();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let cargo = canned_cargo(scripts.path());
    configure(dir, &cargo);
    let output = "\
   Compiling tiny v0.1.0 (/path/to/tiny)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.54s
     Running unittests src/lib.rs (target/debug/deps/tiny-0123abcd)

running 1 test
test unit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests tiny

running 2 tests
test src/lib.rs - ok (line 5) ... ok
test src/lib.rs - m (line 1) ... FAILED

failures:

---- src/lib.rs - m (line 1) stdout ----
Test executable failed (exit status: 101).

stderr:

thread 'main' (1) panicked at /path/to/doctest_bundle_2024.rs:6:1:
m broke
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace



failures:
    src/lib.rs - m (line 1)

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s


running 3 tests
test src/lib.rs - c (line 13) - compile fail ... FAILED
test src/lib.rs - s2 (line 17) ... ok
test src/lib.rs - s (line 9) ... FAILED

failures:

---- src/lib.rs - c (line 13) stdout ----
Test compiled successfully, but it's marked `compile_fail`.
---- src/lib.rs - s (line 9) stdout ----
Test executable failed (exit status: 101).

stderr:

thread 'main' (2) panicked at src/lib.rs:3:1:
s broke
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace



failures:
    src/lib.rs - c (line 13)
    src/lib.rs - s (line 9)

test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s

all doctests ran in 0.76s; merged doctests compilation took 0.21s
error: doctest failed, to rerun pass `--doc`
";
    let (lines, record) = check_with(dir, scripts.path(), output, 101);
    let want = [
        "doc tiny src/lib.rs - m (line 1)",
        "src/lib.rs - c (line 13) - compile fail",
        "src/lib.rs - s (line 9)",
    ];
    assert_eq!(after_suite(&lines), Some(format!("failing: {}", want.join(", ")).as_str()), "{lines:?}");
    assert_eq!(record["suite"]["failing"], serde_json::json!(want), "{record}");
    assert_eq!(record["suite"]["passed"], 3, "{record}");
    assert_eq!(record["suite"]["failed"], 3, "{record}");
    assert_eq!(record["suite"]["ignored"], 0, "{record}");
}

// STP-85 AC-18, X3-2: the standard error names one target more than the standard output has files: a
// target with no `running` line. The names of the output tell the reader that no file is lost: the last
// list names `a` and `b`, and both have a line `FAILED`. So no `zz` of a nested run is named, and the
// nested summary is not counted. The target names of the later files are moved by one, as before the
// ticket: `one` stands for the failing file and `plain` for the passing one.
#[test]
fn target_without_a_running_line() {
    let repo = repo_with_a_step();
    let dir = repo.path();
    let scripts = tempfile::tempdir().unwrap();
    let cargo = canned_cargo(scripts.path());
    configure(dir, &cargo);
    let output = "\
     Running tests/plain.rs (target/debug/deps/plain-0123abcd)
     Running tests/one.rs (target/debug/deps/one-0123abcd)

running 1 test
test fine ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s

     Running tests/two.rs (target/debug/deps/two-0123abcd)

running 2 tests
test a ... FAILED
test b ... FAILED

failures:

---- a stdout ----
running 2 tests
test a ... FAILED
test b ... FAILED

failures:

---- b stdout ----
inner boom

failures:
    a
    b

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.00s

running 1 test
test zz ... FAILED

---- b stdout ----
boom


failures:
    a
    b

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.00s
";
    let (lines, record) = check_with(dir, scripts.path(), output, 101);
    assert_eq!(after_suite(&lines), Some("failing: one a, one b"), "{lines:?}");
    let slowest = lines.iter().find(|l| l.starts_with("slowest: "));
    assert_eq!(slowest.map(String::as_str), Some("slowest: one 2.00 s, plain 0.10 s"), "{lines:?}");
    assert_eq!(record["suite"]["failing"], serde_json::json!(["one a", "one b"]), "{record}");
    assert_eq!(record["suite"]["passed"], 1, "{record}");
    assert_eq!(record["suite"]["failed"], 2, "{record}");
    assert_eq!(record["suite"]["ignored"], 0, "{record}");
}
