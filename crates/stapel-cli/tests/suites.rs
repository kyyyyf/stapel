//! STP-63: `stapel suite NAME`. The `[check] cargo` program of each fixture is a stand-in script that
//! logs its arguments; no test runs a nested cargo build (STP-4).

mod common;

use common::{git_config, git_in, stapel, stapel_repo};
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

/// The `[check] cargo` stand-in in `folder`: it appends its arguments to `folder/log`; in a run, each
/// name after `--exact` gets a line `test <name> ... ok`. Returns its path.
fn standin(folder: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(folder).unwrap();
    let script = format!(
        "#!/bin/sh\n\
         echo \"$*\" >> '{d}/log'\n\
         S=0\n\
         for a in \"$@\"; do\n\
         \x20 if [ \"$S\" = 1 ]; then echo \"test $a ... ok\"; fi\n\
         \x20 if [ \"$a\" = --exact ]; then S=1; fi\n\
         done\n\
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

/// A repository with `stapel init`, the shipped rule file, the grammar library built, two unit tests
/// `u` and `v`, one system test `sys`, and a `[check]` table that names the stand-in; `extra` is added
/// to the file `.stapel/stapel.toml` after it. Returns the repository, `HOME` and the stand-in.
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
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n#[test]\nfn v() {}\n");
    write(
        dir,
        "tests/sys.rs",
        "fn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n#[test]\nfn sys() {}\n",
    );
    write(dir, RULE_FILE, &shipped_rules());
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let cargo = standin(&scratch.join("standin"));
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(&format!(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\ncargo = \"{}\"\njobs = 3\ntest_threads = 2\n\n{extra}\n",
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

/// The standard output of `stapel suite NAME` run in `dir` that exits `code`.
fn suite_stdout(dir: &Path, home: &Path, name: &str, code: i32) -> String {
    let out = stapel(dir)
        .args(["suite", name])
        .env("HOME", home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .env_remove("GITHUB_ACTIONS")
        .assert()
        .code(code);
    String::from_utf8(out.get_output().stdout.clone()).unwrap()
}

/// The path of the line `list: <path>` of `stdout`.
fn list_path(stdout: &str) -> PathBuf {
    let path = stdout
        .lines()
        .find_map(|l| l.strip_prefix("list: "))
        .unwrap_or_else(|| panic!("no list line in: {stdout}"));
    PathBuf::from(path)
}

#[test]
fn runs_members() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();

    // The output equals the golden file; the list file is in the git dir of the repository.
    let stdout = suite_stdout(dir, &home, "push", 0);
    let list = list_path(&stdout);
    assert_eq!(
        stdout,
        golden("suite_push.txt").replace("{LIST}", &list.display().to_string())
    );
    let expected = dir.join(".git/stapel/suite-lists/push.txt");
    assert_eq!(
        list.canonicalize().unwrap(),
        expected.canonicalize().unwrap()
    );
    assert_eq!(
        std::fs::read_to_string(&list).unwrap(),
        "unit example src/lib.rs:2 u\nunit example src/lib.rs:4 v\n"
    );

    // One run of the stand-in, with `--exact` and the two unit tests, none of the system test.
    assert_eq!(
        log_lines(folder),
        ["test --workspace --locked --no-fail-fast -j 3 -- --test-threads=2 --exact u v"]
    );

    // A linked worktree: the list file is in the git dir of that worktree.
    git_config(dir, "user.email", "test@example.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "fixture"]);
    let linked = scratch.path().join("linked");
    git_in(
        dir,
        &["worktree", "add", "-q", linked.to_str().unwrap(), "-b", "other"],
    );
    std::fs::remove_file(&list).unwrap();
    let stdout = suite_stdout(&linked, &home, "push", 0);
    let list = list_path(&stdout);
    let linked_list = dir.join(".git/worktrees/linked/stapel/suite-lists/push.txt");
    assert_eq!(
        list.canonicalize().unwrap(),
        linked_list.canonicalize().unwrap()
    );
    assert!(!expected.exists());
    assert!(!linked.join(".git").is_dir());
    assert_eq!(
        stdout,
        golden("suite_push.txt").replace("{LIST}", &list.display().to_string())
    );
    assert_eq!(
        std::fs::read_to_string(&list).unwrap(),
        "unit example src/lib.rs:2 u\nunit example src/lib.rs:4 v\n"
    );
    assert_eq!(log_lines(folder).len(), 2);
}

#[test]
fn members() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, _cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    // Rules with no catch-all technique and one level: `u` has a level only, `v` a level and the
    // technique golden, `sys` neither.
    write(
        dir,
        RULE_FILE,
        "levels = [\"unit\"]\ntechniques = [\"golden\"]\n\n[[level]]\nname = \"unit\"\nplace = \"src\"\n\n\
         [[technique]]\nname = \"golden\"\ncall_prefix = \"golden\"\n",
    );
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn u() {}\n#[test]\nfn v() { golden(\"x\"); }\n",
    );
    let toml = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&toml).unwrap();
    let u = "unit - src/lib.rs:2 u\n";
    let v = "unit golden src/lib.rs:4 v\n";
    let sys = "- - tests/sys.rs:3 sys\n";
    let cases: [(&str, String); 7] = [
        ("", format!("{u}{v}{sys}")),
        ("unkinded = true\n", format!("{u}{v}{sys}")),
        ("techniques = [\"golden\"]\n", v.to_string()),
        ("levels = [\"unit\"]\n", format!("{u}{v}")),
        ("levels = [\"unit\"]\nunkinded = true\n", format!("{u}{v}{sys}")),
        ("levels = [\"unit\"]\ntechniques = [\"golden\"]\n", v.to_string()),
        (
            "techniques = [\"golden\"]\nunkinded = true\n",
            format!("{u}{v}{sys}"),
        ),
    ];
    for (table, expected) in &cases {
        std::fs::write(&toml, format!("{base}\n[suites.push]\n{table}")).unwrap();
        let stdout = suite_stdout(dir, &home, "push", 0);
        assert_eq!(
            std::fs::read_to_string(list_path(&stdout)).unwrap(),
            *expected,
            "table: {table}"
        );
    }
}

#[test]
fn member_fails() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();

    // The stand-in prints the given result lines for `u` and `v` and exits 0.
    let set_results = |lines: &str| {
        let script = format!("#!/bin/sh\n{lines}exit 0\n");
        std::fs::write(&cargo, script).unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    // The lines of the output after the line `list: <path>`.
    let tail = |stdout: &str| -> Vec<String> {
        stdout
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .map(str::to_string)
            .collect()
    };

    // One of two members fails.
    set_results("echo 'test u ... ok'\necho 'test v ... FAILED'\n");
    let stdout = suite_stdout(dir, &home, "push", 1);
    assert_eq!(
        tail(&stdout),
        ["result: 1 passed, 1 failed, 0 ignored, 0 not run", "failing: v"]
    );

    // One member is on no result line.
    set_results("echo 'test u ... ok'\n");
    let stdout = suite_stdout(dir, &home, "push", 1);
    assert_eq!(
        tail(&stdout),
        ["result: 1 passed, 0 failed, 0 ignored, 1 not run", "not run: v"]
    );

    // One member is ignored: counted, exit 0, no extra line.
    set_results("echo 'test u ... ok'\necho 'test v ... ignored'\n");
    let stdout = suite_stdout(dir, &home, "push", 0);
    assert_eq!(
        tail(&stdout),
        ["result: 1 passed, 0 failed, 1 ignored, 0 not run"]
    );
}

#[test]
fn duplicate_names() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\n");
    let dir = repo.path();
    write(dir, "tests/a.rs", "#[test]\nfn smoke() {}\n");
    write(dir, "tests/b.rs", "#[test]\nfn smoke() {}\n");
    let tail = |stdout: &str| -> Vec<String> {
        stdout
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .map(str::to_string)
            .collect()
    };

    // Two members share the name `smoke`; one result line fails and one passes, in either order.
    for lines in [
        "echo 'test smoke ... FAILED'\necho 'test smoke ... ok'\n",
        "echo 'test smoke ... ok'\necho 'test smoke ... FAILED'\n",
    ] {
        let script = format!(
            "#!/bin/sh\necho 'test u ... ok'\necho 'test v ... ok'\necho 'test sys ... ok'\n{lines}exit 0\n"
        );
        std::fs::write(&cargo, script).unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
        let stdout = suite_stdout(dir, &home, "push", 1);
        assert_eq!(
            tail(&stdout),
            ["result: 4 passed, 1 failed, 0 ignored, 0 not run", "failing: smoke"],
            "lines: {lines}"
        );
    }
}

#[test]
fn name_refusals() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.nightly]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    // The standard error of `stapel suite <args>` that exits 2.
    let refused = |args: &[&str]| -> String {
        let out = stapel(dir)
            .arg("suite")
            .args(args)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(2);
        String::from_utf8(out.get_output().stderr.clone()).unwrap()
    };

    // No name: the argument parser refuses and names the argument.
    assert!(refused(&[]).contains("<NAME>"));

    // Another name, even with a table of that name: the message names the four allowed names.
    assert_eq!(
        refused(&["nightly"]),
        "stapel: suite nightly: not one of ticket, push, release, schedule\n"
    );

    // An allowed name without a table: the message names the table.
    assert_eq!(
        refused(&["push"]),
        "stapel: suite push: no [suites.push] table\n"
    );

    // No refusal ran cargo.
    assert!(log_lines(folder).is_empty());
}

#[test]
fn table_refusals() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    let toml = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&toml).unwrap();
    // The standard error of `stapel suite push` in `dir` that exits 2, with `home` as HOME.
    let refused_in = |dir: &Path, home: &Path| -> String {
        let out = stapel(dir)
            .args(["suite", "push"])
            .env("HOME", home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(2);
        String::from_utf8(out.get_output().stderr.clone()).unwrap()
    };
    // The refusal of `stapel suite push` when the file holds `base` and then `extra`.
    let refused = |extra: &str| -> String {
        std::fs::write(&toml, format!("{base}\n{extra}\n")).unwrap();
        refused_in(dir, &home)
    };

    let cases: [(&str, &str); 14] = [
        ("[suites.push]\nlevels = []\n", "suite push: levels must be a non-empty list of names"),
        (
            "[suites.push]\ntechniques = []\n",
            "suite push: techniques must be a non-empty list of names",
        ),
        (
            "[suites.push]\nlevels = \"unit\"\n",
            "suite push: levels must be a non-empty list of names",
        ),
        ("[suites.push]\nlevels = [\"huge\"]\n", "suite push: unknown level huge"),
        (
            "[suites.push]\ntechniques = [\"fuzz\"]\n",
            "suite push: unknown technique fuzz",
        ),
        (
            "[suites.push]\nunkinded = \"yes\"\n",
            "suite push: unkinded must be a boolean",
        ),
        (
            "[suites.push]\ncron = \"0 3 * * 1\"\n",
            "suite push: cron is only for [suites.schedule]",
        ),
        (
            "[suites.push]\nlevels = [\"unit\"]\n[suites.schedule]\ncron = 5\n",
            "suite schedule: cron must be a string",
        ),
        (
            "[suites.push]\nlevels = [\"unit\"]\n[suites.schedule]\ncron = \"0 3 * * 1'\"\n",
            "suite schedule: cron must be five fields of 0-9 * , - / separated by one space",
        ),
        (
            "[suites.push]\nlevels = [\"unit\"]\ntests = [\"u\"]\n",
            "suite push: unknown key tests",
        ),
        (
            "[suites.push]\nlevels = [\"unit\"]\n[suites.nightly]\nlevels = [\"unit\"]\n",
            "suite nightly: not one of ticket, push, release, schedule",
        ),
        // A list with a name that is not a string, a cron of four fields, a cron with a double space.
        (
            "[suites.push]\nlevels = [\"unit\", 3]\n",
            "suite push: levels must be a non-empty list of names",
        ),
        (
            "[suites.push]\nlevels = [\"unit\"]\n[suites.schedule]\ncron = \"0 3 * *\"\n",
            "suite schedule: cron must be five fields of 0-9 * , - / separated by one space",
        ),
        (
            "[suites.push]\nlevels = [\"unit\"]\n[suites.schedule]\ncron = \"0  3 * * 1\"\n",
            "suite schedule: cron must be five fields of 0-9 * , - / separated by one space",
        ),
    ];
    for (extra, cause) in cases {
        let stderr = refused(extra);
        assert_eq!(stderr, format!("stapel: {cause}\n"), "table: {extra}");
    }

    // The junit runner, even with a valid table.
    std::fs::write(
        &toml,
        format!("{}\n[suites.push]\nlevels = [\"unit\"]\n", base.replace("runner = \"cargo\"", "runner = \"junit\"")),
    )
    .unwrap();
    assert_eq!(
        refused_in(dir, &home),
        "stapel: suite push: the junit runner is not supported\n"
    );

    // A missing grammar library: the folder of the libraries in the git dir is removed.
    std::fs::write(&toml, format!("{base}\n[suites.push]\nlevels = [\"unit\"]\n")).unwrap();
    std::fs::remove_dir_all(dir.join(".git/stapel/grammars")).unwrap();
    assert!(refused_in(dir, &home).contains("no grammar library for rust"));

    // A folder outside git.
    let outside = scratch.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    assert!(refused_in(&outside, &home).contains("not a git working tree"));

    // No refusal ran cargo.
    assert!(log_lines(folder).is_empty());
}

#[test]
fn push_runs_guard() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, _cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&toml).unwrap();
    let suite = "\n[suites.push]\nlevels = [\"unit\"]\n";
    let target = "\n[guards]\ndir = \"guards\"\n\n[pyramid.target]\nunit = [0, 40]\n";
    // The lines of the output after the line `list: <path>`.
    let tail = |stdout: &str| -> Vec<String> {
        stdout
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .map(str::to_string)
            .collect()
    };
    // The names and bytes of the files of the guards folder.
    let folder = |dir: &Path| -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir.join("guards"))
            .map(|rd| {
                rd.map(|e| {
                    let e = e.unwrap();
                    (
                        e.file_name().to_string_lossy().to_string(),
                        std::fs::read(e.path()).unwrap(),
                    )
                })
                .collect()
            })
            .unwrap_or_default();
        files.sort();
        files
    };
    let result = "result: 2 passed, 0 failed, 0 ignored, 0 not run";

    // A baseline that the tree makes worse: the guard lines, exit 1, the folder as before.
    std::fs::write(&toml, format!("{base}{suite}{target}")).unwrap();
    write(dir, "guards/pyramid.toml", "[levels]\nunit = 1\nsystem = 1\n");
    let before = folder(dir);
    let stdout = suite_stdout(dir, &home, "push", 1);
    assert_eq!(
        tail(&stdout),
        [
            result,
            "pyramid: fail",
            "pyramid: unit distance 26.7 baseline 10.0 tolerance 5"
        ]
    );
    assert_eq!(folder(dir), before);

    // A pyramid no worse: `pyramid: pass`, exit 0, the folder as before.
    write(dir, "guards/pyramid.toml", "[levels]\nunit = 2\nsystem = 1\n");
    let before = folder(dir);
    let stdout = suite_stdout(dir, &home, "push", 0);
    assert_eq!(tail(&stdout), [result, "pyramid: pass"]);
    assert_eq!(folder(dir), before);

    // A pyramid better than the baseline: the baseline is not tightened.
    write(dir, "guards/pyramid.toml", "[levels]\nunit = 9\nsystem = 1\n");
    let before = folder(dir);
    let stdout = suite_stdout(dir, &home, "push", 0);
    assert_eq!(tail(&stdout), [result, "pyramid: pass"]);
    assert_eq!(folder(dir), before);

    // No baseline file: its path is named, exit 0, no file is written.
    std::fs::remove_dir_all(dir.join("guards")).unwrap();
    let stdout = suite_stdout(dir, &home, "push", 0);
    assert_eq!(
        tail(&stdout),
        [result, "pyramid: no baseline at guards/pyramid.toml"]
    );
    assert!(!dir.join("guards").exists());

    // No target: no guard line.
    std::fs::write(&toml, format!("{base}{suite}\n[guards]\ndir = \"guards\"\n")).unwrap();
    write(dir, "guards/pyramid.toml", "[levels]\nunit = 1\nsystem = 1\n");
    let before = folder(dir);
    let stdout = suite_stdout(dir, &home, "push", 0);
    assert_eq!(tail(&stdout), [result]);
    assert_eq!(folder(dir), before);
}

#[test]
fn release_reports() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&toml).unwrap();
    let suites ="\n[suites.release]\nlevels = [\"unit\"]\n\n[suites.schedule]\nlevels = [\"unit\"]\n";
    let target = "\n[guards]\ndir = \"guards\"\n\n[pyramid.target]\nunit = [0, 40]\n";
    // The lines of the output after the line `list: <path>`.
    let tail = |stdout: &str| -> Vec<String> {
        stdout
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .map(str::to_string)
            .collect()
    };
    // The names and bytes of the files of the guards folder.
    let folder = |dir: &Path| -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir.join("guards"))
            .map(|rd| {
                rd.map(|e| {
                    let e = e.unwrap();
                    (
                        e.file_name().to_string_lossy().to_string(),
                        std::fs::read(e.path()).unwrap(),
                    )
                })
                .collect()
            })
            .unwrap_or_default();
        files.sort();
        files
    };
    // The lines of the report of `stapel pyramid` in `dir`.
    let report = |dir: &Path| -> Vec<String> {
        let out = stapel(dir).arg("pyramid").env("HOME", &home).assert().success();
        String::from_utf8(out.get_output().stdout.clone())
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect()
    };
    let result = "result: 2 passed, 0 failed, 0 ignored, 0 not run";
    let expect = |report: &[String], guard: &[&str]| -> Vec<String> {
        let mut all = vec![result.to_string()];
        all.extend(report.iter().cloned());
        all.extend(guard.iter().map(|l| l.to_string()));
        // STP-64: with a target, the flag lines follow; this fixture has no closed ticket.
        if report.iter().any(|l| l.starts_with("target ")) {
            all.push("pyramid: flags: 0 of 2 closed tickets with counts".to_string());
            all.push(
                "pyramid: review the target with the person: stapel pyramid propose".to_string(),
            );
        }
        all
    };

    // Outside the target and worse than the baseline: the report, the guard lines as warnings, exit 0.
    std::fs::write(&toml, format!("{base}{suites}{target}")).unwrap();
    write(dir, "guards/pyramid.toml", "[levels]\nunit = 1\nsystem = 1\n");
    let lines = report(dir);
    assert!(!lines.is_empty());
    for name in ["release", "schedule"] {
        let before = folder(dir);
        let stdout = suite_stdout(dir, &home, name, 0);
        assert_eq!(
            tail(&stdout),
            expect(
                &lines,
                &[
                    "warning: pyramid: fail",
                    "warning: pyramid: unit distance 26.7 baseline 10.0 tolerance 5"
                ]
            )
        );
        assert_eq!(folder(dir), before);
    }

    // A pyramid no worse: `pyramid: pass` has no prefix.
    write(dir, "guards/pyramid.toml", "[levels]\nunit = 2\nsystem = 1\n");
    let before = folder(dir);
    let stdout = suite_stdout(dir, &home, "release", 0);
    assert_eq!(tail(&stdout), expect(&lines, &["pyramid: pass"]));
    assert_eq!(folder(dir), before);

    // No baseline file: a warning that names the path, no file is written.
    std::fs::remove_dir_all(dir.join("guards")).unwrap();
    let stdout = suite_stdout(dir, &home, "schedule", 0);
    assert_eq!(
        tail(&stdout),
        expect(&lines, &["warning: pyramid: no baseline at guards/pyramid.toml"])
    );
    assert!(!dir.join("guards").exists());

    // No target: only the report follows.
    std::fs::write(&toml, format!("{base}{suites}\n[guards]\ndir = \"guards\"\n")).unwrap();
    write(dir, "guards/pyramid.toml", "[levels]\nunit = 1\nsystem = 1\n");
    let lines = report(dir);
    let before = folder(dir);
    let stdout = suite_stdout(dir, &home, "release", 0);
    assert_eq!(tail(&stdout), expect(&lines, &[]));
    assert_eq!(folder(dir), before);

    // A failing member: exit 1.
    use std::os::unix::fs::PermissionsExt;
    let script = "#!/bin/sh\necho 'test u ... ok'\necho 'test v ... FAILED'\nexit 0\n";
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo,std::fs::Permissions::from_mode(0o755)).unwrap();
    suite_stdout(dir, &home, "release", 1);
}

#[test]
fn run_faults() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&toml)
        .unwrap()
        .replace("timeout_secs = 3600", "timeout_secs = 10");
    std::fs::write(&toml, &base).unwrap();
    let set_script = |body: &str| {
        std::fs::write(&cargo, format!("#!/bin/sh\n{body}")).unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    // The lines of the output after the line `list: <path>`.
    let tail = |stdout: &str| -> Vec<String> {
        stdout
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .map(str::to_string)
            .collect()
    };

    // The build fails.
    set_script("echo 'error: could not compile `pkg`' >&2\nexit 101\n");
    let stdout = suite_stdout(dir, &home, "push", 1);
    assert_eq!(
        tail(&stdout),
        ["result: cargo failed: the workspace does not compile"]
    );

    // A stale lock file under `--locked`.
    set_script(
        "echo 'error: the lock file needs to be updated but --locked was passed to prevent this' >&2\nexit 101\n",
    );
    let stdout = suite_stdout(dir, &home, "push", 1);
    assert_eq!(
        tail(&stdout),
        ["result: cargo failed: Cargo.lock is out of date"]
    );

    // A failing test is no cargo fault.
    set_script("echo 'test u ... ok'\necho 'test v ... FAILED'\nexit 101\n");
    let stdout = suite_stdout(dir, &home, "push", 1);
    assert_eq!(
        tail(&stdout),
        ["result: 1 passed, 1 failed, 0 ignored, 0 not run", "failing: v"]
    );

    // The time limit runs out.
    set_script("sleep 60\n");
    let stdout = suite_stdout(dir, &home, "push", 1);
    assert_eq!(tail(&stdout), ["result: time limit after 10 s"]);

    // No member: no cargo run.
    let folder = cargo.parent().unwrap();
    std::fs::write(
        &toml,
        base.replace("levels = [\"unit\"]", "levels = [\"e2e\"]"),
    )
    .unwrap();
    set_script(&format!("echo run >> '{}/log'\nexit 0\n", folder.display()));
    let stdout = suite_stdout(dir, &home, "push", 1);
    assert_eq!(tail(&stdout), ["result: no member"]);
    assert!(log_lines(folder).is_empty());
}

#[test]
fn cargo_words_in_a_test() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    // The lines of the output after the line `list: <path>`, for a stand-in with the body `body`.
    let tail = |body: &str| -> Vec<String> {
        std::fs::write(&cargo, format!("#!/bin/sh\n{body}")).unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
        suite_stdout(dir, &home, "push", 1)
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .map(str::to_string)
            .collect()
    };
    let passed = [
        "result: 2 passed, 0 failed, 0 ignored, 0 not run".to_string(),
        "cargo exited with status 101, but no test failed".to_string(),
    ];
    let ok = "echo 'test u ... ok'\necho 'test v ... ok'\n";

    // Both texts on the standard output of a Run with results.
    let compile = "error: could not compile `pkg`";
    let locked = "error: the lock file needs to be updated but --locked was passed to prevent this";
    assert_eq!(tail(&format!("{ok}echo '{compile}'\nexit 101\n")), passed);
    assert_eq!(tail(&format!("{ok}echo '{locked}'\nexit 101\n")), passed);
    // Both texts on the standard error of a Run with results.
    assert_eq!(tail(&format!("{ok}echo '{compile}' >&2\nexit 101\n")), passed);
    assert_eq!(tail(&format!("{ok}echo '{locked}' >&2\nexit 101\n")), passed);
    // A failing test with the text: no cargo line.
    assert_eq!(
        tail(&format!(
            "echo 'test u ... ok'\necho 'test v ... FAILED'\necho '{compile}'\necho '{locked}' >&2\nexit 101\n"
        )),
        ["result: 1 passed, 1 failed, 0 ignored, 0 not run", "failing: v"]
    );
}

#[test]
fn status_without_a_failure() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    let set_script = |body: &str| {
        std::fs::write(&cargo, format!("#!/bin/sh\n{body}")).unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    // The standard output and error of `stapel suite push` that exits 1.
    let run = |dir: &Path| -> (String, String) {
        let out = stapel(dir)
            .args(["suite", "push"])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .env_remove("GITHUB_ACTIONS")
            .assert()
            .code(1);
        (
            String::from_utf8(out.get_output().stdout.clone()).unwrap(),
            String::from_utf8(out.get_output().stderr.clone()).unwrap(),
        )
    };
    let tail = |stdout: &str| -> Vec<String> {
        stdout
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .map(str::to_string)
            .collect()
    };
    let ok = "echo 'test u ... ok'\necho 'test v ... ok'\n";

    // Status 101 with every Member passed.
    set_script(&format!("{ok}exit 101\n"));
    let (stdout, stderr) = run(dir);
    assert_eq!(
        tail(&stdout),
        [
            "result: 2 passed, 0 failed, 0 ignored, 0 not run",
            "cargo exited with status 101, but no test failed"
        ]
    );
    assert!(stderr.contains("suite push: not every member passed"), "{stderr}");

    // A signal.
    set_script(&format!("{ok}kill -9 $$\n"));
    let (stdout, stderr) = run(dir);
    assert_eq!(
        tail(&stdout),
        [
            "result: 2 passed, 0 failed, 0 ignored, 0 not run",
            "cargo was stopped by a signal, but no test failed"
        ]
    );
    assert!(stderr.contains("suite push: not every member passed"), "{stderr}");

    // A Member did not run: `not run:` comes before the line of cargo.
    set_script("echo 'test u ... ok'\nexit 101\n");
    let (stdout, _) = run(dir);
    assert_eq!(
        tail(&stdout),
        [
            "result: 1 passed, 0 failed, 0 ignored, 1 not run",
            "not run: v",
            "cargo exited with status 101, but no test failed"
        ]
    );

    // Status 101 with a failed Member: no such line.
    set_script("echo 'test u ... ok'\necho 'test v ... FAILED'\nexit 101\n");
    let (stdout, _) = run(dir);
    assert_eq!(
        tail(&stdout),
        ["result: 1 passed, 1 failed, 0 ignored, 0 not run", "failing: v"]
    );

    // Two Runs: the first ends with 101, the second with 102; both run, one line for the first.
    let names: Vec<String> = (0..=500).map(|n| format!("m{n:03}")).collect();
    let lib: String = names
        .iter()
        .map(|n| format!("#[test]\nfn {n}() {{}}\n"))
        .collect();
    write(dir, "src/lib.rs", &lib);
    let two_runs = |first: &str, second: &str| {
        format!(
            "echo \"$*\" >> '{d}/log'\n\
             S=0\n\
             for a in \"$@\"; do\n\
             \x20 if [ \"$S\" = 1 ]; then echo \"test $a ... $R\"; fi\n\
             \x20 if [ \"$a\" = --exact ]; then S=1; fi\n\
             done\n\
             case \"$*\" in *m000*) exit {first} ;; *) exit {second} ;; esac\n",
            d = folder.display()
        )
    };
    set_script(&format!("R=ok\n{}", two_runs("101", "102")));
    let (stdout, _) = run(dir);
    assert_eq!(log_lines(folder).len(), 2);
    assert_eq!(
        tail(&stdout),
        [
            "result: 501 passed, 0 failed, 0 ignored, 0 not run",
            "cargo exited with status 101, but no test failed"
        ]
    );

    // Two Runs: the first ends with 0, the second with 102: the line holds 102.
    set_script(&format!("R=ok\n{}", two_runs("0", "102")));
    let (stdout, _) = run(dir);
    assert_eq!(
        tail(&stdout),
        [
            "result: 501 passed, 0 failed, 0 ignored, 0 not run",
            "cargo exited with status 102, but no test failed"
        ]
    );

    // Two Runs: a Member fails in the second, the first ends with 101: no line, every Run is done.
    set_script(&format!(
        "R=ok\ncase \"$*\" in *m000*) ;; *) R=FAILED ;; esac\n{}",
        two_runs("101", "101")
    ));
    let before = log_lines(folder).len();
    let (stdout, _) = run(dir);
    assert_eq!(log_lines(folder).len(), before + 2);
    assert_eq!(
        tail(&stdout),
        [
            "result: 500 passed, 1 failed, 0 ignored, 0 not run",
            "failing: m500"
        ]
    );
}

#[test]
fn check_runs_ticket_suite() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.ticket]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml)
        .unwrap()
        .replace("test_threads = 2", "test_threads = 2\nsuite_exclude = [\"slow\"]");
    std::fs::write(&toml, text).unwrap();
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn u() {}\n#[test]\nfn v() {}\n#[test]\nfn slow_w() {}\n",
    );
    // The stand-in also prints the summary line of libtest for the names it gets. A run with no
    // `--workspace` is a run of the step's test: it passes when the library has `fn two`.
    let script = format!(
        "#!/bin/sh\n\
         echo \"$*\" >> '{d}/log'\n\
         case \"$*\" in\n\
         \x20 *--workspace*) ;;\n\
         \x20 *) echo '     Running tests/step.rs (target/debug/deps/step-0000000000000000)' >&2\n\
         \x20    echo 'running 1 test'\n\
         \x20    if grep -q 'fn two' src/lib.rs; then\n\
         \x20      echo 'test needs_two ... ok'; echo; echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 0\n\
         \x20    fi\n\
         \x20    echo 'test needs_two ... FAILED'; echo; echo 'failures:'; echo '    needs_two'; echo\n\
         \x20    echo 'test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 101 ;;\n\
         esac\n\
         S=0\n\
         N=0\n\
         for a in \"$@\"; do\n\
         \x20 if [ \"$S\" = 1 ]; then echo \"test $a ... ok\"; N=$((N+1)); fi\n\
         \x20 if [ \"$a\" = --exact ]; then S=1; fi\n\
         done\n\
         if [ \"$S\" = 1 ]; then echo \"test result: ok. $N passed; 0 failed; 0 ignored; 0 measured\"; fi\n\
         exit 0\n",
        d = folder.display()
    );
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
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
    write(
        dir,
        "src/lib.rs",
        "pub fn two() {}\n#[test]\nfn u() {}\n#[test]\nfn v() {}\n#[test]\nfn slow_w() {}\n",
    );
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: two"]);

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
    assert_eq!(out.status.code(), Some(0), "{text}");

    // The suite run has `--exact` and the two unit tests that are not slow; no `--skip`.
    let runs: Vec<String> = log_lines(folder)
        .into_iter()
        .filter(|l| l.contains("--workspace") && !l.contains("--no-run"))
        .collect();
    assert_eq!(
        runs,
        ["test --workspace --locked -j 3 -- --test-threads=2 --exact u v"],
        "{text}"
    );

    // The check suite lines come before `suite build:`; the `suite:` line counts the members only.
    let lines: Vec<&str> = text.lines().collect();
    let at = |prefix: &str| {
        lines
            .iter()
            .position(|l| l.starts_with(prefix))
            .unwrap_or_else(|| panic!("no {prefix} line in: {text}"))
    };
    assert_eq!(lines[at("ticket suite: ")], "ticket suite: 2 tests");
    let list_line = lines[at("ticket suite list: ")];
    assert_eq!(at("ticket suite list: "), at("ticket suite: ") + 1);
    assert!(at("ticket suite list: ") < at("suite build:"), "{text}");
    assert!(
        lines[at("suite: ")].starts_with("suite: pass: 2 passed, 0 failed, 0 ignored"),
        "{text}"
    );
    let list = PathBuf::from(list_line.strip_prefix("ticket suite list: ").unwrap());
    assert_eq!(list.file_name().unwrap(), "ABC-1-ticket.txt");
    assert_eq!(
        std::fs::read_to_string(&list).unwrap(),
        "unit example src/lib.rs:3 u\nunit example src/lib.rs:5 v\n"
    );

    // The record names the selection and the number of members.
    let records = std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/runs.jsonl")).unwrap();
    let last = records
        .lines()
        .rfind(|l| l.contains("\"kind\":\"check\""))
        .unwrap();
    let record: serde_json::Value = serde_json::from_str(last).unwrap();
    assert_eq!(record["suite"]["selection"], "ticket", "{record}");
    assert_eq!(record["suite"]["members"], 2, "{record}");
}

#[test]
fn check_ticket_suite_faults() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.ticket]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    let toml = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&toml)
        .unwrap()
        .replace("timeout_secs = 3600", "timeout_secs = 10");
    std::fs::write(&toml, &base).unwrap();
    // A run with `--workspace` is a run of the suite and gets `body`; any other run is the step's test.
    let set_script = |body: &str| {
        let script = format!(
            "#!/bin/sh\n\
             echo \"$*\" >> '{d}/log'\n\
             case \"$*\" in\n\
             \x20 *--workspace*) ;;\n\
             \x20 *) echo '     Running tests/step.rs (target/debug/deps/step-0000000000000000)' >&2\n\
             \x20    echo 'running 1 test'\n\
             \x20    if [ -f src/extra.rs ]; then\n\
             \x20      echo 'test needs_two ... ok'; echo; echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 0\n\
             \x20    fi\n\
             \x20    echo 'test needs_two ... FAILED'; echo; echo 'failures:'; echo '    needs_two'; echo\n\
             \x20    echo 'test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 101 ;;\n\
             esac\n\
             {body}",
            d = folder.display()
        );
        std::fs::write(&cargo, script).unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    set_script("exit 0\n");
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
    write(dir, "src/extra.rs", "pub fn two() {}\n");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: two"]);

    // The check output and its exit code.
    let check = || -> (Option<i32>, String) {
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
        (out.status.code(), text)
    };
    let suite_line = |text: &str| -> String {
        text.lines()
            .find(|l| l.starts_with("suite: "))
            .unwrap_or_else(|| panic!("no suite line in: {text}"))
            .to_string()
    };

    // The suite does not compile.
    set_script("echo 'error: could not compile `pkg`' >&2\nexit 101\n");
    let (code, text) = check();
    assert_eq!(code, Some(1), "{text}");
    assert_eq!(
        suite_line(&text),
        "suite: fail: 0 passed, 0 failed, 0 ignored; the workspace does not compile",
        "{text}"
    );

    // The lock file is out of date.
    set_script(
        "echo 'error: the lock file needs to be updated but --locked was passed, because --locked was passed' >&2\nexit 101\n",
    );
    let (code, text) = check();
    assert_eq!(code, Some(1), "{text}");
    assert_eq!(
        suite_line(&text),
        "suite: unverified: Cargo.lock is out of date",
        "{text}"
    );

    // The time runs out.
    set_script("sleep 60\n");
    let (code, text) = check();
    assert_eq!(code, Some(1), "{text}");
    assert_eq!(
        suite_line(&text),
        "suite: unverified: the time limit of 10 s for the check ran out",
        "{text}"
    );

    // No member: the suite is unverified and no suite run starts.
    std::fs::write(
        &toml,
        base.replace("levels = [\"unit\"]", "levels = [\"e2e\"]"),
    )
    .unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1: the suite selects e2e"]);
    set_script("exit 0\n");
    std::fs::write(folder.join("log"), "").unwrap();
    let (code, text) = check();
    assert_eq!(code, Some(1), "{text}");
    assert_eq!(
        suite_line(&text),
        "suite: unverified: the ticket suite selects no test",
        "{text}"
    );
    assert!(
        !log_lines(folder).iter().any(|l| l.contains("--workspace")),
        "{text}"
    );
}

#[test]
fn check_ticket_suite_unreadable() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.ticket]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    let toml = dir.join(".stapel/stapel.toml");
    let good = std::fs::read_to_string(&toml).unwrap();
    // A run with `--workspace` is a run of the suite; any other run is the step's test.
    let script = format!(
        "#!/bin/sh\n\
         echo \"$*\" >> '{d}/log'\n\
         case \"$*\" in\n\
         \x20 *--workspace*) ;;\n\
         \x20 *) echo '     Running tests/step.rs (target/debug/deps/step-0000000000000000)' >&2\n\
         \x20    echo 'running 1 test'\n\
         \x20    if [ -f src/extra.rs ]; then\n\
         \x20      echo 'test needs_two ... ok'; echo; echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 0\n\
         \x20    fi\n\
         \x20    echo 'test needs_two ... FAILED'; echo; echo 'failures:'; echo '    needs_two'; echo\n\
         \x20    echo 'test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 101 ;;\n\
         esac\n\
         echo 'test u ... ok'\n\
         echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured'\n\
         exit 0\n",
        d = folder.display()
    );
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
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
    write(dir, "src/extra.rs", "pub fn two() {}\n");
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: two"]);

    // The table is bad in the commit and valid in the working tree: the file is committed bad, then
    // restored and hidden from `git status`, so that the check does not refuse a dirty tree.
    std::fs::write(
        &toml,
        good.replace("levels = [\"unit\"]", "levels = [\"nonsuch\"]"),
    )
    .unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1: the table is bad"]);
    std::fs::write(&toml, &good).unwrap();
    git_in(dir, &["update-index", "--skip-worktree", ".stapel/stapel.toml"]);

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
    assert_eq!(out.status.code(), Some(1), "{text}");
    let line = text
        .lines()
        .find(|l| l.starts_with("suite: "))
        .unwrap_or_else(|| panic!("no suite line in: {text}"));
    assert!(
        line.starts_with("suite: unverified: the ticket suite cannot be read: "),
        "{text}"
    );
    assert!(
        !log_lines(folder).iter().any(|l| l.contains("--workspace")),
        "{text}"
    );
    // The record is written.
    let records = std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/runs.jsonl")).unwrap();
    let last = records
        .lines()
        .rfind(|l| l.contains("\"kind\":\"check\""))
        .unwrap_or_else(|| panic!("no check record in: {text}"));
    let record: serde_json::Value = serde_json::from_str(last).unwrap();
    assert_eq!(record["suite"]["outcome"], "unverified", "{record}");
}

#[test]
fn check_without_ticket_suite() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    // No `[suites.ticket]`: the table of another suite does not change the check.
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    let toml = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&toml).unwrap();
    // A run with `--workspace` is a run of the suite; any other run is the step's test.
    let script = format!(
        "#!/bin/sh\n\
         echo \"$*\" >> '{d}/log'\n\
         case \"$*\" in\n\
         \x20 *--workspace*) ;;\n\
         \x20 *) echo '     Running tests/step.rs (target/debug/deps/step-0000000000000000)' >&2\n\
         \x20    echo 'running 1 test'\n\
         \x20    if grep -q 'fn two' src/lib.rs; then\n\
         \x20      echo 'test needs_two ... ok'; echo; echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 0\n\
         \x20    fi\n\
         \x20    echo 'test needs_two ... FAILED'; echo; echo 'failures:'; echo '    needs_two'; echo\n\
         \x20    echo 'test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 101 ;;\n\
         esac\n\
         echo 'test u ... ok'; echo 'test v ... ok'\n\
         echo 'test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured'\n\
         exit 0\n",
        d = folder.display()
    );
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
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
    write(
        dir,
        "src/lib.rs",
        "pub fn two() {}\n#[test]\nfn u() {}\n#[test]\nfn v() {}\n",
    );
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: two"]);

    let check = |level: &str| -> String {
        std::fs::write(folder.join("log"), "").unwrap();
        let out = stapel(dir)
            .args(["check", "ABC-1", "--level", level])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.code(), Some(0), "{level}: {text}");
        text
    };
    // The suite run is the run of every test: no `--exact`, no names, no check suite line.
    let expect = ["test --workspace --locked -j 3 -- --test-threads=2"];
    let assert_as_before = |level: &str, text: &str| {
        let runs: Vec<String> = log_lines(folder)
            .into_iter()
            .filter(|l| l.contains("--workspace") && !l.contains("--no-run"))
            .collect();
        assert_eq!(runs, expect, "{level}: {text}");
        assert!(!text.contains("ticket suite"), "{level}: {text}");
        assert!(
            text.lines().any(|l| l.starts_with("suite: pass: 2 passed")),
            "{level}: {text}"
        );
    };
    let text = check("head");
    assert_as_before("head without the table", &text);

    // `[suites.ticket]` at the level `full`: the same.
    std::fs::write(
        &toml,
        format!("{base}\n[suites.ticket]\nlevels = [\"unit\"]\n"),
    )
    .unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1: a ticket suite"]);
    let text = check("full");
    assert_as_before("full with the table", &text);
}

#[test]
fn bad_target() {
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    let toml = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&toml).unwrap();
    let text = format!(
        "{base}\n[suites.push]\nlevels = [\"unit\"]\n\n[suites.release]\nlevels = [\"unit\"]\n\n\
         [guards]\ndir = \"guards\"\n\n[pyramid.target]\nhuge = [0, 40]\n"
    );
    std::fs::write(&toml, text).unwrap();
    for name in ["push", "release"] {
        std::fs::write(folder.join("log"), "").unwrap();
        let out = stapel(dir)
            .args(["suite", name])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(2);
        let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        assert_eq!(
            stderr, "stapel: stapel.toml: pyramid.target.huge: unknown level\n",
            "{name}"
        );
        assert!(log_lines(folder).is_empty(), "{name}");
    }
}

#[test]
fn check_bad_suites() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    let toml = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&toml).unwrap();
    // Every cargo run is logged and passes.
    let script = format!(
        "#!/bin/sh\necho \"$*\" >> '{d}/log'\nexit 0\n",
        d = folder.display()
    );
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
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
    write(dir, "src/extra.rs", "pub fn two() {}\n");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: two"]);

    // The check at `level` exits 2 with `cause` as its whole message and runs no cargo.
    let refused = |text: &str, level: &str, cause: &str| {
        std::fs::write(&toml, text).unwrap();
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "--allow-empty", "-m", "ABC-1: the suites"]);
        std::fs::write(folder.join("log"), "").unwrap();
        let out = stapel(dir)
            .args(["check", "ABC-1", "--level", level])
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(2);
        let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        assert_eq!(stderr, format!("stapel: {cause}\n"), "{level}: {text}");
        assert!(log_lines(folder).is_empty(), "{level}: {text}");
    };

    let bad = format!("{base}\n[suites.push]\nlevels = [\"huge\"]\n");
    for level in ["steps", "head", "full"] {
        refused(&bad, level, "suite push: unknown level huge");
    }
    let junit = format!(
        "{}\n[suites.ticket]\nlevels = [\"unit\"]\n",
        base.replace("runner = \"cargo\"", "runner = \"junit\"")
    );
    refused(&junit, "full", "suite ticket: the junit runner is not supported");
}

#[test]
fn check_ticket_suite_not_run() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.ticket]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    write(dir, "src/lib.rs", "#[test]\nfn u() {}\n#[test]\nfn v() {}\n");
    // The stand-in prints a result line for every name it gets except `v`. A run with no
    // `--workspace` is a run of the step's test and passes when the library has `fn two`.
    let script = format!(
        "#!/bin/sh\n\
         echo \"$*\" >> '{d}/log'\n\
         case \"$*\" in\n\
         \x20 *--workspace*) ;;\n\
         \x20 *) echo '     Running tests/step.rs (target/debug/deps/step-0000000000000000)' >&2\n\
         \x20    echo 'running 1 test'\n\
         \x20    if grep -q 'fn two' src/lib.rs; then\n\
         \x20      echo 'test needs_two ... ok'; echo; echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 0\n\
         \x20    fi\n\
         \x20    echo 'test needs_two ... FAILED'; echo; echo 'failures:'; echo '    needs_two'; echo\n\
         \x20    echo 'test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 101 ;;\n\
         esac\n\
         S=0\n\
         N=0\n\
         for a in \"$@\"; do\n\
         \x20 if [ \"$S\" = 1 ] && [ \"$a\" != v ]; then echo \"test $a ... ok\"; N=$((N+1)); fi\n\
         \x20 if [ \"$a\" = --exact ]; then S=1; fi\n\
         done\n\
         if [ \"$S\" = 1 ]; then echo \"test result: ok. $N passed; 0 failed; 0 ignored; 0 measured\"; fi\n\
         exit 0\n",
        d = folder.display()
    );
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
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
    write(
        dir,
        "src/lib.rs",
        "pub fn two() {}\n#[test]\nfn u() {}\n#[test]\nfn v() {}\n",
    );
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: two"]);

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
    assert_eq!(out.status.code(), Some(1), "{text}");
    let line = text
        .lines()
        .find(|l| l.starts_with("suite: "))
        .unwrap_or_else(|| panic!("no suite line in: {text}"));
    assert_eq!(
        line, "suite: unverified: 1 members of the ticket suite did not run: v",
        "{text}"
    );
}

#[test]
fn many_members() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(
        scratch.path(),
        "[suites.push]\nlevels = [\"unit\"]\n\n[suites.ticket]\nlevels = [\"unit\"]\n",
    );
    let dir = repo.path();
    let folder = cargo.parent().unwrap();
    // 501 unit tests, `m000` to `m500`.
    let names: Vec<String> = (0..=500).map(|n| format!("m{n:03}")).collect();
    let lib: String = names
        .iter()
        .map(|n| format!("#[test]\nfn {n}() {{}}\n"))
        .collect();
    write(dir, "src/lib.rs", &lib);
    let first = names[..500].join(" ");
    let expected = [
        format!("test --workspace --locked -j 3 -- --test-threads=2 --exact {first}"),
        "test --workspace --locked -j 3 -- --test-threads=2 --exact m500".to_string(),
    ];
    // `stapel suite` adds `--no-fail-fast`; `stapel check` does not.
    let suite_runs = [
        format!("test --workspace --locked --no-fail-fast -j 3 -- --test-threads=2 --exact {first}"),
        "test --workspace --locked --no-fail-fast -j 3 -- --test-threads=2 --exact m500".to_string(),
    ];

    // `stapel suite push`: two runs of 500 and 1 names, 501 results.
    let stdout = suite_stdout(dir, &home, "push", 0);
    assert!(stdout.starts_with("suite push: 501 tests\n"), "{stdout}");
    assert!(
        stdout.contains("result: 501 passed, 0 failed, 0 ignored, 0 not run\n"),
        "{stdout}"
    );
    assert_eq!(log_lines(folder), suite_runs);
    assert_eq!(
        std::fs::read_to_string(list_path(&stdout)).unwrap().lines().count(),
        501
    );

    // The check at `head`: the same two runs of the suite, then the step's test.
    std::fs::remove_file(folder.join("log")).unwrap();
    let script = format!(
        "#!/bin/sh\n\
         echo \"$*\" >> '{d}/log'\n\
         case \"$*\" in\n\
         \x20 *--workspace*) ;;\n\
         \x20 *) echo '     Running tests/step.rs (target/debug/deps/step-0000000000000000)' >&2\n\
         \x20    echo 'running 1 test'\n\
         \x20    if grep -q 'fn two' src/lib.rs; then\n\
         \x20      echo 'test needs_two ... ok'; echo; echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 0\n\
         \x20    fi\n\
         \x20    echo 'test needs_two ... FAILED'; echo; echo 'failures:'; echo '    needs_two'; echo\n\
         \x20    echo 'test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'; exit 101 ;;\n\
         esac\n\
         S=0\n\
         N=0\n\
         for a in \"$@\"; do\n\
         \x20 if [ \"$S\" = 1 ]; then echo \"test $a ... ok\"; N=$((N+1)); fi\n\
         \x20 if [ \"$a\" = --exact ]; then S=1; fi\n\
         done\n\
         if [ \"$S\" = 1 ]; then echo \"test result: ok. $N passed; 0 failed; 0 ignored; 0 measured\"; fi\n\
         exit 0\n",
        d = folder.display()
    );
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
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
    assert_eq!(out.status.code(), Some(0), "{text}");
    let runs: Vec<String> = log_lines(folder)
        .into_iter()
        .filter(|l| l.contains("--workspace") && !l.contains("--no-run"))
        .collect();
    assert_eq!(runs, expected, "{text}");
    assert!(text.contains("ticket suite: 501 tests"), "{text}");
    assert!(
        text.contains("suite: pass: 501 passed, 0 failed, 0 ignored"),
        "{text}"
    );
}

// AC-11: the Messages of the failing Members, in Member order.
#[test]
fn failing_messages() {
    use std::os::unix::fs::PermissionsExt;
    // The text of one test file as libtest prints it: the result lines in the order of completion,
    // then, for each failing name that has output, its heading and its captured output (in the
    // same order), then the closing list of every failing name of the file.
    fn file(results: &[&str], headings: &[(&str, &str)], failing: &[&str]) -> String {
        let mut t = format!("\nrunning {} tests\n", results.len());
        for r in results {
            t.push_str(&format!("test {r}\n"));
        }
        if failing.is_empty() {
            t.push_str("\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n");
            return t;
        }
        t.push_str("\nfailures:\n\n");
        for (name, body) in headings {
            t.push_str(&format!("---- {name} stdout ----\n{body}\n"));
        }
        t.push_str("\nfailures:\n");
        for name in failing {
            t.push_str(&format!("    {name}\n"));
        }
        t.push_str("\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n");
        t
    }
    let none = "\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    // The lines of the output after the line `list: <path>`.
    let tail = |stdout: &str| -> Vec<String> {
        stdout
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .map(str::to_string)
            .collect()
    };

    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(
        scratch.path(),
        "[suites.push]\nlevels = [\"unit\", \"library-api\"]\n",
    );
    let dir = repo.path();
    // Members: `u`, `v`, `dup`, `more::panics`, `more::quiet` (unit) and `twin` of `tests/a.rs` and
    // of `tests/b.rs` (library-api). `dup` is also a test of `tests/sys.rs`, outside the suite.
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn u() {}\n#[test]\nfn v() {}\n#[test]\nfn dup() {}\nmod more;\n",
    );
    write(
        dir,
        "src/more.rs",
        "#[test]\n#[should_panic]\nfn panics() {}\n#[test]\nfn quiet() {}\n",
    );
    write(dir, "tests/a.rs", "#[test]\nfn twin() {}\n");
    write(dir, "tests/b.rs", "#[test]\nfn twin() {}\n");
    write(
        dir,
        "tests/sys.rs",
        "fn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n#[test]\nfn sys() {}\n#[test]\nfn dup() {}\n",
    );
    let output = [
        file(
            &[
                "u ... ok",
                "v ... FAILED",
                "dup ... FAILED",
                "more::panics - should panic ... FAILED",
                "more::quiet ... FAILED",
            ],
            &[
                (
                    "v",
                    "::error::from v\n\nthread 'v' panicked at src/lib.rs:4:8:\nv broke\n",
                ),
                (
                    "dup",
                    "lib dup says hi\n\nthread 'dup' panicked at src/lib.rs:6:10:\nlib dup broke\n",
                ),
                (
                    "more::panics",
                    "note: test did not panic as expected at src/more.rs:3:4",
                ),
            ],
            &["dup", "more::panics", "more::quiet", "v"],
        ),
        none.to_string(),
        file(
            &["twin ... FAILED"],
            &[("twin", "\nthread 'twin' panicked at tests/a.rs:2:11:\na twin broke\n")],
            &["twin"],
        ),
        file(
            &["twin ... FAILED"],
            &[("twin", "thread 'twin' panicked at tests/b.rs:2:11:\nb twin broke\n")],
            &["twin"],
        ),
        file(
            &["sys ... ok", "dup ... FAILED"],
            &[("dup", "sys dup says hi\n")],
            &["dup"],
        ),
        none.to_string(),
    ]
    .concat();
    write(scratch.path(), "libtest.txt", &output);
    std::fs::write(
        &cargo,
        format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.path().display()),
    )
    .unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let stdout = suite_stdout(dir, &home, "push", 1);
    assert_eq!(
        tail(&stdout),
        [
            // Two failing files and a third after them; the name of a Member, with its place.
            "failed: src/lib.rs:4 v",
            // A line that looks like a command starts with a bar; a blank line is a bar and a blank.
            "| ::error::from v",
            "| ",
            "| thread 'v' panicked at src/lib.rs:4:8:",
            "| v broke",
            // A Shared name (a Member and a test outside the suite): the name only, a block for each
            // Message in the order of the output.
            "failed: dup",
            "| lib dup says hi",
            "| ",
            "| thread 'dup' panicked at src/lib.rs:6:10:",
            "| lib dup broke",
            "failed: dup",
            "| sys dup says hi",
            // `should panic`: the result line has the suffix, the heading has the name only.
            "failed: src/more.rs:3 more::panics",
            "| note: test did not panic as expected at src/more.rs:3:4",
            // `more::quiet` has no output, so no heading and no block, only the line `failing:`.
            // A Shared name of two Members; a Message with a blank line at its start.
            "failed: twin",
            "| thread 'twin' panicked at tests/a.rs:2:11:",
            "| a twin broke",
            "failed: twin",
            "| thread 'twin' panicked at tests/b.rs:2:11:",
            "| b twin broke",
            "result: 1 passed, 7 failed, 0 ignored, 0 not run",
            "failing: v, dup, more::panics, more::quiet, twin",
        ]
    );

    // The release suite prints the blocks too, before `result:`.
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(
        scratch.path(),
        "[suites.release]\nlevels = [\"unit\"]\n\n[guards]\ndir = \"guards\"\n",
    );
    let dir = repo.path();
    write(dir, "guards/pyramid.toml", "[levels]\nunit = 1\nsystem = 1\n");
    write(
        scratch.path(),
        "libtest.txt",
        &file(
            &["u ... ok", "v ... FAILED"],
            &[("v", "release v says hi\n")],
            &["v"],
        ),
    );
    std::fs::write(
        &cargo,
        format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.path().display()),
    )
    .unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let stdout = suite_stdout(dir, &home, "release", 1);
    assert_eq!(
        tail(&stdout)[..4],
        [
            "failed: src/lib.rs:4 v",
            "| release v says hi",
            "result: 1 passed, 1 failed, 0 ignored, 0 not run",
            "failing: v"
        ],
        "{stdout}"
    );
}

// AC-13: a Message that holds the output of another test run is whole; its result lines do not count.
#[test]
fn nested_output() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn alpha() {}\n#[test]\nfn omega() {}\n#[test]\nfn u() {}\n",
    );
    // The Message of `omega` holds the result lines of a run in which `alpha` failed, `u` passed and
    // an unknown `zzz` failed, the heading of `alpha` (a failing name before `omega`) and of an
    // unknown name, a closing list of other names, and its result line.
    let nested = "running 3 tests\n\
                  test alpha ... FAILED\n\
                  test u ... ok\n\
                  test zzz ... FAILED\n\
                  ---- alpha stdout ----\n\
                  nested alpha text\n\
                  ---- unknown stdout ----\n\
                  nested unknown text\n\
                  \n\
                  failures:\n\
                  \x20   unknown\n\
                  \x20   zzz\n\
                  \n\
                  test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\
                  \n\
                  thread 'omega' panicked at src/lib.rs:4:10:\n\
                  omega broke\n";
    let output = format!(
        "\nrunning 3 tests\n\
         test alpha ... FAILED\n\
         test omega ... FAILED\n\
         test u ... ok\n\
         \n\
         failures:\n\
         \n\
         ---- alpha stdout ----\n\
         alpha broke\n\
         \n\
         ---- omega stdout ----\n\
         {nested}\n\
         \n\
         failures:\n\
         \x20   alpha\n\
         \x20   omega\n\
         \n\
         test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n"
    );
    write(scratch.path(), "libtest.txt", &output);
    std::fs::write(
        &cargo,
        format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.path().display()),
    )
    .unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let stdout = suite_stdout(dir, &home, "push", 1);
    let tail: Vec<&str> = stdout
        .lines()
        .skip_while(|l| !l.starts_with("list: "))
        .skip(1)
        .collect();
    assert_eq!(
        tail,
        [
            "failed: src/lib.rs:2 alpha",
            "| alpha broke",
            "failed: src/lib.rs:4 omega",
            "| running 3 tests",
            "| test alpha ... FAILED",
            "| test u ... ok",
            "| test zzz ... FAILED",
            "| ---- alpha stdout ----",
            "| nested alpha text",
            "| ---- unknown stdout ----",
            "| nested unknown text",
            "| ",
            "| failures:",
            "|     unknown",
            "|     zzz",
            "| ",
            "| test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s",
            "| ",
            "| thread 'omega' panicked at src/lib.rs:4:10:",
            "| omega broke",
            // The nested result lines are not counted: `alpha` and `omega` failed once each.
            "result: 1 passed, 2 failed, 0 ignored, 0 not run",
            "failing: alpha, omega",
        ]
    );
}

// AC-13: a Message that holds a closing list with the name of its own test and another name, and a
// result line after it, is whole; a nested run of a second file after that list is not counted.
#[test]
fn nested_list_with_the_own_name() {
    use std::os::unix::fs::PermissionsExt;
    const FINISH: &str = "test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s";
    let list = format!("failures:\n\x20   omega\n\x20   zzz\n\n{FINISH}\n");
    let run = "running 1 test\ntest inner ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let finish_line = format!("| {FINISH}");
    let cases: Vec<(&str, String, Vec<&str>)> = vec![
        (
            "list only",
            format!("omega broke\n{list}more text of omega\n"),
            vec![
                "| omega broke",
                "| failures:",
                "|     omega",
                "|     zzz",
                "| ",
                &finish_line,
                "| more text of omega",
            ],
        ),
        (
            "list and a nested run",
            format!("omega broke\n{list}{run}more text of omega\n"),
            vec![
                "| omega broke",
                "| failures:",
                "|     omega",
                "|     zzz",
                "| ",
                &finish_line,
                "| running 1 test",
                "| test inner ... ok",
                "| ",
                "| test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s",
                "| more text of omega",
            ],
        ),
    ];
    for (label, omega, lines) in cases {
        let scratch = tempfile::tempdir().unwrap();
        let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
        let dir = repo.path();
        write(
            dir,
            "src/lib.rs",
            "#[test]\nfn alpha() {}\n#[test]\nfn omega() {}\n#[test]\nfn u() {}\n",
        );
        let output = format!(
            "\nrunning 3 tests\ntest alpha ... FAILED\ntest omega ... FAILED\ntest u ... ok\n\n\
             failures:\n\n---- alpha stdout ----\nalpha broke\n\n---- omega stdout ----\n{omega}\n\
             failures:\n\x20   alpha\n\x20   omega\n\n\
             test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n"
        );
        write(scratch.path(), "libtest.txt", &output);
        std::fs::write(
            &cargo,
            format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.path().display()),
        )
        .unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
        let stdout = suite_stdout(dir, &home, "push", 1);
        let tail: Vec<&str> = stdout
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .collect();
        let mut want = vec!["failed: src/lib.rs:2 alpha", "| alpha broke", "failed: src/lib.rs:4 omega"];
        want.extend(lines);
        want.extend(["result: 1 passed, 2 failed, 0 ignored, 0 not run", "failing: alpha, omega"]);
        assert_eq!(tail, want, "{label}\n{stdout}");
    }
}

// AC-11: libtest prints the headings in the order of the result lines, and only the closing list by name.
#[test]
fn messages_in_finish_order() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn alpha() {}\n#[test]\nfn mid() {}\n#[test]\nfn zeta() {}\n",
    );
    // The tests end in the order zeta, alpha, mid. The Message of `mid` holds the heading of `zeta`,
    // whose result line came before it, so that line stays in the Message.
    let output = "\nrunning 3 tests\n\
                  test zeta ... FAILED\n\
                  test alpha ... FAILED\n\
                  test mid ... FAILED\n\
                  \n\
                  failures:\n\
                  \n\
                  ---- zeta stdout ----\n\
                  zeta broke\n\
                  \n\
                  ---- alpha stdout ----\n\
                  alpha broke\n\
                  \n\
                  ---- mid stdout ----\n\
                  mid broke\n\
                  ---- zeta stdout ----\n\
                  inner zeta text\n\
                  \n\
                  failures:\n\
                  \x20   alpha\n\
                  \x20   mid\n\
                  \x20   zeta\n\
                  \n\
                  test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";
    write(scratch.path(), "libtest.txt", output);
    std::fs::write(
        &cargo,
        format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.path().display()),
    )
    .unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let stdout = suite_stdout(dir, &home, "push", 1);
    let tail: Vec<&str> = stdout
        .lines()
        .skip_while(|l| !l.starts_with("list: "))
        .skip(1)
        .collect();
    assert_eq!(
        tail,
        [
            "failed: src/lib.rs:2 alpha",
            "| alpha broke",
            "failed: src/lib.rs:4 mid",
            "| mid broke",
            "| ---- zeta stdout ----",
            "| inner zeta text",
            "failed: src/lib.rs:6 zeta",
            "| zeta broke",
            "result: 0 passed, 3 failed, 0 ignored, 0 not run",
            "failing: alpha, mid, zeta",
        ],
        "{stdout}"
    );
    // On GitHub Actions each annotation has the text of its own test.
    let out = stapel(dir)
        .args(["suite", "push"])
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .env("GITHUB_ACTIONS", "true")
        .assert()
        .code(1);
    let on = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let annotations: Vec<&str> = on.lines().filter(|l| l.starts_with("::error ")).collect();
    assert_eq!(
        annotations,
        [
            "::error file=src/lib.rs,line=2,title=alpha::alpha broke",
            "::error file=src/lib.rs,line=4,title=mid::mid broke%0A---- zeta stdout ----%0Ainner zeta text",
            "::error file=src/lib.rs,line=6,title=zeta::zeta broke",
        ],
        "{on}"
    );
    assert!(!on.contains("no output"), "{on}");
}

// AC-8: a result line that a child process broke or that libtest did not capture is lost, as before;
// the first file of failing tests does not swallow the results of the next file.
#[test]
fn broken_result_line() {
    use std::os::unix::fs::PermissionsExt;
    const FINISH: &str = "test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s";
    // The closing part of the first file: the headings of `a` and `b`, the closing list, the result line.
    let first_tail = format!(
        "\nfailures:\n\n---- a stdout ----\na broke\n\n---- b stdout ----\nb broke\n\n\
         failures:\n\x20   a\n\x20   b\n\n{FINISH}\n\n"
    );
    // The second file: `p` passes and `q` fails. `nested` is a text that the Message of `q` holds.
    let second = |nested: &str| {
        format!(
            "running 2 tests\ntest p ... ok\ntest q ... FAILED\n\nfailures:\n\n---- q stdout ----\nq broke\n{nested}\n\
             failures:\n\x20   q\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n"
        )
    };
    let nested = format!("failures:\n\x20   zzz\n\n{FINISH}\n");
    let block = |name: &str, line: u32| vec![format!("failed: src/lib.rs:{line} {name}"), format!("| {name} broke")];
    let q_block: Vec<String> = block("q", 8)
        .into_iter()
        .chain(
            ["| failures:", "|     zzz", "| ", &format!("| {FINISH}")]
                .map(String::from),
        )
        .collect();
    let plain_q: Vec<String> = block("q", 8);
    let cases: Vec<(&str, String, String, Vec<String>, &str, &str, &str)> = vec![
        // 1: the text of a child process before `test a`; `a` has no result line.
        (
            "before test",
            format!("\nrunning 2 tests\nxyztest a ... FAILED\ntest b ... FAILED\n{first_tail}"),
            second(&nested),
            [block("b", 4), q_block].concat(),
            "result: 1 passed, 2 failed, 0 ignored, 1 not run",
            "failing: b, q",
            "not run: a",
        ),
        // 2: the text of a child process before `FAILED`; the result of `a` is `xyzFAILED`.
        (
            "before FAILED",
            format!("\nrunning 2 tests\ntest a ... xyzFAILED\ntest b ... FAILED\n{first_tail}"),
            second(""),
            [block("b", 4), plain_q.clone()].concat(),
            "result: 1 passed, 2 failed, 0 ignored, 0 not run",
            "failing: b, q",
            "",
        ),
        // 3: a line `running 3 tests` that libtest did not capture, between two result lines.
        (
            "running line",
            format!("\nrunning 2 tests\ntest a ... FAILED\nrunning 3 tests\ntest b ... FAILED\n{first_tail}"),
            second(""),
            [block("b", 4), plain_q.clone()].concat(),
            "result: 1 passed, 3 failed, 0 ignored, 0 not run",
            "failing: a, b, q",
            "",
        ),
        // 4: a result line of a name that is no Member, between two result lines.
        (
            "ghost line",
            format!("\nrunning 2 tests\ntest a ... FAILED\ntest ghost ... FAILED\ntest b ... FAILED\n{first_tail}"),
            second(""),
            [block("a", 2), block("b", 4), plain_q.clone()].concat(),
            "result: 1 passed, 3 failed, 0 ignored, 0 not run",
            "failing: a, b, q",
            "",
        ),
    ];
    for (label, head, tail_text, blocks, result, failing, not_run) in cases {
        let scratch = tempfile::tempdir().unwrap();
        let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
        let dir = repo.path();
        write(
            dir,
            "src/lib.rs",
            "#[test]\nfn a() {}\n#[test]\nfn b() {}\n#[test]\nfn p() {}\n#[test]\nfn q() {}\n",
        );
        write(scratch.path(), "libtest.txt", &format!("{head}{tail_text}"));
        std::fs::write(
            &cargo,
            format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.path().display()),
        )
        .unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
        let stdout = suite_stdout(dir, &home, "push", 1);
        let tail: Vec<&str> = stdout
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .collect();
        let mut want: Vec<&str> = blocks.iter().map(String::as_str).collect();
        want.extend([result, failing]);
        if !not_run.is_empty() {
            want.push(not_run);
        }
        assert_eq!(tail, want, "{label}\n{stdout}");
    }
}

// AC-8: a result line that was lost in the first file, a second file that passes, and a third file in which
// a test with the name of the open Message fails: the exact closing list of the third file does not end
// the Message of the first file.
#[test]
fn shared_name_after_a_broken_line() {
    use std::os::unix::fs::PermissionsExt;
    const FINISH: &str = "test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s";
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(
        scratch.path(),
        "[suites.push]\nlevels = [\"unit\", \"library-api\"]\n",
    );
    let dir = repo.path();
    // `b` is a Shared name: a test of `src/lib.rs` and of `tests/third.rs`.
    write(dir, "src/lib.rs", "#[test]\nfn a() {}\n#[test]\nfn b() {}\n");
    write(dir, "tests/second.rs", "#[test]\nfn p() {}\n");
    write(dir, "tests/third.rs", "#[test]\nfn b() {}\n#[test]\nfn q() {}\n");
    let output = format!(
        "\nrunning 2 tests\nxyztest a ... FAILED\ntest b ... FAILED\n\
         \nfailures:\n\n---- a stdout ----\na broke\n\n---- b stdout ----\nfirst b broke\n\n\
         failures:\n\x20   a\n\x20   b\n\n{FINISH}\n\n\
         running 1 test\ntest p ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
         running 2 tests\ntest b ... FAILED\ntest q ... ok\n\nfailures:\n\n---- b stdout ----\nthird b broke\n\n\
         failures:\n\x20   b\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n"
    );
    write(scratch.path(), "libtest.txt", &output);
    std::fs::write(
        &cargo,
        format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.path().display()),
    )
    .unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let stdout = suite_stdout(dir, &home, "push", 1);
    let tail: Vec<&str> = stdout
        .lines()
        .skip_while(|l| !l.starts_with("list: "))
        .skip(1)
        .collect();
    assert_eq!(
        tail,
        [
            "failed: b",
            "| first b broke",
            "failed: b",
            "| third b broke",
            "result: 2 passed, 2 failed, 0 ignored, 1 not run",
            "failing: b",
            "not run: a",
        ],
        "{stdout}"
    );
}

// AC-12: the limits of a Message: control characters, blank ends, 1000 characters, 50 lines.
#[test]
fn message_limits() {
    use std::os::unix::fs::PermissionsExt;
    // The lines `line <from>` to `line <to>`.
    fn numbered(from: usize, to: usize) -> Vec<String> {
        (from..=to).map(|n| format!("line {n}")).collect()
    }
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(
        scratch.path(),
        "[suites.push]\nlevels = [\"unit\"]\n",
    );
    let dir = repo.path();
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn a() {}\n#[test]\nfn b() {}\n#[test]\nfn c() {}\n#[test]\nfn d() {}\n#[test]\nfn e() {}\n#[test]\nfn f() {}\n",
    );
    let e1000 = "é".repeat(1000);
    let e1001 = "é".repeat(1001);
    let with_escape = format!("{}\u{1b}{}", "é".repeat(500), "é".repeat(500));
    let bodies = [
        // 50 lines: whole.
        ("a", numbered(1, 50).join("\n")),
        // 51 lines: the last 50 stay.
        ("b", numbered(1, 51).join("\n")),
        // 1000 characters stay whole; 1001 are cut to 1000 and `…`; an escape is not counted.
        ("c", format!("{e1000}\n{e1001}\n{with_escape}")),
        // Blank lines at both ends, a line of only control characters at the end, a blank inside.
        ("d", "\n\n  \nfirst\n\nlast\n\u{1b}\n \n\n".to_string()),
        // An escape character is left out, a tab stays.
        ("e", "a\u{1b}[31mred\u{1b}[0m\tb\u{7}".to_string()),
        // Control characters go first: a first line of only an escape is blank, so 50 lines stay whole.
        ("f", format!("\u{1b}\n{}", numbered(1, 50).join("\n"))),
    ];
    let mut output = String::from("\nrunning 6 tests\n");
    for (name, _) in &bodies {
        output.push_str(&format!("test {name} ... FAILED\n"));
    }
    output.push_str("\nfailures:\n\n");
    for (name, body) in &bodies {
        output.push_str(&format!("---- {name} stdout ----\n{body}\n"));
    }
    output.push_str("\nfailures:\n");
    for (name, _) in &bodies {
        output.push_str(&format!("    {name}\n"));
    }
    output.push_str("\ntest result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n");
    write(scratch.path(), "libtest.txt", &output);
    std::fs::write(
        &cargo,
        format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.path().display()),
    )
    .unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let stdout = suite_stdout(dir, &home, "push", 1);
    let tail: Vec<String> = stdout
        .lines()
        .skip_while(|l| !l.starts_with("list: "))
        .skip(1)
        .map(str::to_string)
        .collect();
    let barred = |lines: Vec<String>| lines.into_iter().map(|l| format!("| {l}"));
    let mut expected: Vec<String> = Vec::new();
    // `a`: 50 lines, nothing left out.
    expected.push("failed: src/lib.rs:2 a".to_string());
    expected.extend(barred(numbered(1, 50)));
    // `b`: 51 lines, one left out; the line of the cut has no bar.
    expected.push("failed: src/lib.rs:4 b".to_string());
    expected.push("1 earlier lines left out".to_string());
    expected.extend(barred(numbered(2, 51)));
    // `c`: 1000 characters whole, 1001 cut with `…`, 1001 with an escape whole.
    expected.push("failed: src/lib.rs:6 c".to_string());
    expected.push(format!("| {e1000}"));
    expected.push(format!("| {e1000}…"));
    expected.push(format!("| {e1000}"));
    // `d`: the blank ends and the control-only line are gone, the blank inside stays.
    expected.push("failed: src/lib.rs:8 d".to_string());
    expected.extend(barred(vec!["first".to_string(), String::new(), "last".to_string()]));
    // `e`: no escape, no bell, the tab stays.
    expected.push("failed: src/lib.rs:10 e".to_string());
    expected.push("| a[31mred[0m\tb".to_string());
    // `f`: control characters first, then blank ends, then the count of lines.
    expected.push("failed: src/lib.rs:12 f".to_string());
    expected.extend(barred(numbered(1, 50)));
    expected.push("result: 0 passed, 6 failed, 0 ignored, 0 not run".to_string());
    expected.push("failing: a, b, c, d, e, f".to_string());
    assert_eq!(tail, expected, "{stdout}");
}

// AC-14, AC-15: the error annotations of GitHub Actions: the first 10 failing names, the escapes.
#[test]
fn annotations() {
    use std::os::unix::fs::PermissionsExt;
    // The standard output of `stapel suite push` with `GITHUB_ACTIONS` set to `value`, or removed.
    fn run_with(dir: &Path, home: &Path, value: Option<&str>) -> String {
        let mut cmd = stapel(dir);
        cmd.args(["suite", "push"])
            .env("HOME", home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .env_remove("GITHUB_ACTIONS");
        if let Some(value) = value {
            cmd.env("GITHUB_ACTIONS", value);
        }
        let out = cmd.assert().code(1);
        String::from_utf8(out.get_output().stdout.clone()).unwrap()
    }
    // The text of one test file as libtest prints it when every listed test failed.
    fn failing_file(bodies: &[(&str, &str)]) -> String {
        let mut t = format!("\nrunning {} tests\n", bodies.len());
        for (name, _) in bodies {
            t.push_str(&format!("test {name} ... FAILED\n"));
        }
        t.push_str("\nfailures:\n\n");
        for (name, body) in bodies.iter().filter(|(_, b)| !b.is_empty()) {
            t.push_str(&format!("---- {name} stdout ----\n{body}\n"));
        }
        t.push_str("\nfailures:\n");
        for (name, _) in bodies {
            t.push_str(&format!("    {name}\n"));
        }
        t.push_str(&format!(
            "\ntest result: FAILED. 0 passed; {} failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n",
            bodies.len()
        ));
        t
    }
    fn install(scratch: &Path, cargo: &Path, output: &str) {
        write(scratch, "libtest.txt", output);
        std::fs::write(
            cargo,
            format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.display()),
        )
        .unwrap();
        std::fs::set_permissions(cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let annotations = |stdout: &str| -> Vec<String> {
        stdout
            .lines()
            .filter(|l| l.starts_with("::error "))
            .map(str::to_string)
            .collect()
    };

    // One file, 11 failing tests t01..t11. `t01` has escapes in its text, `t02` has no output, `t03`
    // has 51 lines, so a line is left out.
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    let lib: String = (1..=11).map(|n| format!("#[test]\nfn t{n:02}() {{}}\n")).collect();
    write(dir, "src/lib.rs", &lib);
    let lines51: Vec<String> = (1..=51).map(|n| format!("line {n}")).collect();
    let mut bodies: Vec<(String, String)> = vec![
        ("t01".to_string(), "100% a: b, c\nsecond".to_string()),
        ("t02".to_string(), String::new()),
        ("t03".to_string(), lines51.join("\n")),
    ];
    for n in 4..=11 {
        bodies.push((format!("t{n:02}"), format!("t{n:02} broke")));
    }
    let refs: Vec<(&str, &str)> = bodies.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    install(scratch.path(), &cargo, &failing_file(&refs));
    let on = run_with(dir, &home, Some("true"));
    // `true`: 10 annotations of the 11 failing names, in Member order, after the blocks and before
    // `result:`; the text of a Message has no bars and `%`, LF escaped; `:` and `,` stay in the text.
    let mut expected: Vec<String> = vec![
        "::error file=src/lib.rs,line=2,title=t01::100%25 a: b, c%0Asecond".to_string(),
        "::error file=src/lib.rs,line=4,title=t02::no output".to_string(),
        format!(
            "::error file=src/lib.rs,line=6,title=t03::1 earlier lines left out%0A{}",
            lines51[1..].join("%0A")
        ),
    ];
    for n in 4..=10 {
        expected.push(format!(
            "::error file=src/lib.rs,line={},title=t{n:02}::t{n:02} broke",
            2 * n
        ));
    }
    assert_eq!(annotations(&on), expected, "{on}");
    let all: Vec<&str> = on.lines().collect();
    let first = all.iter().position(|l| l.starts_with("::error ")).unwrap();
    assert_eq!(all[first - 1], "| t11 broke", "{on}");
    assert_eq!(all[first + 10], "result: 0 passed, 11 failed, 0 ignored, 0 not run", "{on}");
    // `false` and no value: no annotation, and the other lines are those of `true`.
    let without: Vec<&str> = all.iter().copied().filter(|l| !l.starts_with("::error ")).collect();
    for value in [Some("false"), None] {
        let off = run_with(dir, &home, value);
        assert!(annotations(&off).is_empty(), "{off}");
        assert_eq!(off.lines().collect::<Vec<_>>(), without, "{value:?}");
    }

    // A Shared name has only `title`, one annotation for its first Message; a member path with a
    // comma, a colon and a percent sign is escaped in `file`, the colons of a test name in `title`.
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(
        scratch.path(),
        "[suites.push]\nlevels = [\"unit\", \"library-api\"]\n",
    );
    let dir = repo.path();
    write(dir, "src/lib.rs", "#[test]\nfn dup() {}\n");
    write(dir, "tests/a.rs", "#[test]\nfn twin() {}\n");
    write(dir, "tests/b.rs", "#[test]\nfn twin() {}\n");
    write(dir, "tests/a,b:c%d.rs", "mod m {\n    #[test]\n    fn weird() {}\n}\n");
    write(
        dir,
        "tests/sys.rs",
        "fn m() { let _ = env!(\"CARGO_BIN_EXE_pkg\"); }\n#[test]\nfn dup() {}\n",
    );
    let output = [
        failing_file(&[("dup", "lib dup broke")]),
        failing_file(&[("twin", "a twin broke")]),
        failing_file(&[("twin", "b twin broke")]),
        failing_file(&[("m::weird", "weird broke")]),
        failing_file(&[("dup", "sys dup broke")]),
    ]
    .concat();
    install(scratch.path(), &cargo, &output);
    let shared = run_with(dir, &home, Some("true"));
    let names: Vec<&str> = shared
        .lines()
        .find_map(|l| l.strip_prefix("failing: "))
        .unwrap_or_else(|| panic!("no failing line in: {shared}"))
        .split(", ")
        .collect();
    let text_of = |name: &str| match name {
        "dup" => "::error title=dup::lib dup broke",
        "twin" => "::error title=twin::a twin broke",
        _ => "::error file=tests/a%2Cb%3Ac%25d.rs,line=3,title=m%3A%3Aweird::weird broke",
    };
    let expected: Vec<String> = names.iter().map(|n| text_of(n).to_string()).collect();
    assert_eq!(names.len(), 3, "{shared}");
    assert_eq!(annotations(&shared), expected, "{shared}");
    let before: Vec<&str> = shared.lines().take_while(|l| !l.starts_with("result: ")).collect();
    assert!(before.iter().rev().take(3).all(|l| l.starts_with("::error ")), "{shared}");
}

// STP-85, AC-14: a Message that holds two Nested runs with the name and the counts of its own file is
// whole, and no result line of a Nested run is counted.
#[test]
fn two_nested_runs_with_the_own_name() {
    use std::os::unix::fs::PermissionsExt;
    const FINISH: &str = "test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s";
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn alpha() {}\n#[test]\nfn omega() {}\n#[test]\nfn u() {}\n",
    );
    let tail_of = |output: &str| -> Vec<String> {
        write(scratch.path(), "libtest.txt", output);
        std::fs::write(
            &cargo,
            format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.path().display()),
        )
        .unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
        let stdout = suite_stdout(dir, &home, "push", 1);
        stdout
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .map(str::to_string)
            .collect()
    };
    // A whole Nested run of the file of `omega`: its counts, its heading of the own name, its closing list.
    let nested = format!(
        "running 3 tests\ntest alpha ... ok\ntest omega ... FAILED\ntest u ... ok\n\n\
         failures:\n\n---- omega stdout ----\ninner omega text\n\n\
         failures:\n\x20   omega\n\n{FINISH}\n\n"
    );
    // A Nested run that holds a whole Nested run.
    let one_in_the_other = format!(
        "running 3 tests\ntest alpha ... ok\n{nested}test omega ... FAILED\ntest u ... ok\n\n\
         failures:\n\x20   omega\n\n{FINISH}\n"
    );
    // A closing list with no line `running` and counts that do not fit the file (CX3-1).
    let list_without_run = "failures:\n\x20   omega\n\n\
         test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let cases = vec![
        ("one after the other", format!("omega broke\n{nested}between\n{nested}omega end\n")),
        ("one in the other", format!("omega broke\n{one_in_the_other}omega end\n")),
        (
            "a list with no run, then a run",
            format!("omega broke\n{list_without_run}{nested}omega end\n"),
        ),
    ];
    for (label, body) in cases {
        let output = format!(
            "\nrunning 3 tests\ntest alpha ... ok\ntest omega ... FAILED\ntest u ... ok\n\n\
             failures:\n\n---- omega stdout ----\n{body}\n\
             failures:\n\x20   omega\n\n{FINISH}\n\n"
        );
        let mut want = vec!["failed: src/lib.rs:4 omega".to_string()];
        want.extend(body.trim_end().lines().map(|l| format!("| {l}")));
        want.extend([
            "result: 2 passed, 1 failed, 0 ignored, 0 not run".to_string(),
            "failing: omega".to_string(),
        ]);
        assert_eq!(tail_of(&output), want, "{label}");
    }
}

// STP-85, AC-15: a result line of the first file is lost; a later file has a test with the name of the
// open Message that fails with no output. The Message ends at the closing list of its own file, and the
// files between are counted.
#[test]
fn shared_name_without_output() {
    use std::os::unix::fs::PermissionsExt;
    const FIRST: &str = "test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s";
    const THIRD: &str = "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s";
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn omega() {}\n#[test]\nfn x() {}\n#[test]\nfn u() {}\n#[test]\nfn p() {}\n",
    );
    let tail_of = |output: &str| -> Vec<String> {
        write(scratch.path(), "libtest.txt", output);
        std::fs::write(
            &cargo,
            format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.path().display()),
        )
        .unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
        let stdout = suite_stdout(dir, &home, "push", 1);
        stdout
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .map(str::to_string)
            .collect()
    };
    // The first file: `omega` fails with output, `x` fails too, and its result line has `lost` in it.
    let first = |lost: &str| {
        format!(
            "\nrunning 3 tests\ntest omega ... FAILED\n{lost}test u ... ok\n\n\
             failures:\n\n---- omega stdout ----\nomega broke\n\n\
             failures:\n\x20   omega\n\x20   x\n\n{FIRST}\n\n"
        )
    };
    let between = "running 1 test\ntest p ... ok\n\n\
         test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";
    let without_output = format!(
        "running 1 test\ntest omega ... FAILED\n\nfailures:\n\x20   omega\n\n{THIRD}\n\n"
    );
    let with_output = format!(
        "running 1 test\ntest omega ... FAILED\n\nfailures:\n\n---- omega stdout ----\nsecond omega broke\n\n\
         failures:\n\x20   omega\n\n{THIRD}\n\n"
    );
    let before_test = "child texttest x ... FAILED\n";
    let before_failed = "test x ... child textFAILED\n";
    let one = vec!["failed: src/lib.rs:2 omega", "| omega broke"];
    let two = vec![
        "failed: src/lib.rs:2 omega",
        "| omega broke",
        "failed: src/lib.rs:2 omega",
        "| second omega broke",
    ];
    let cases: Vec<(&str, String, Vec<&str>, &str, Option<&str>)> = vec![
        (
            "text before test, no output, a file between",
            format!("{}{between}{without_output}", first(before_test)),
            one.clone(),
            "result: 2 passed, 2 failed, 0 ignored, 1 not run",
            Some("not run: x"),
        ),
        (
            "text before FAILED, no output, a file between",
            format!("{}{between}{without_output}", first(before_failed)),
            one.clone(),
            "result: 2 passed, 2 failed, 0 ignored, 0 not run",
            None,
        ),
        (
            "text before test, no output, no file between",
            format!("{}{without_output}", first(before_test)),
            one.clone(),
            "result: 1 passed, 2 failed, 0 ignored, 2 not run",
            Some("not run: x, p"),
        ),
        (
            "text before test, with output, a file between",
            format!("{}{between}{with_output}", first(before_test)),
            two,
            "result: 2 passed, 2 failed, 0 ignored, 1 not run",
            Some("not run: x"),
        ),
    ];
    for (label, output, shown, result, not_run) in cases {
        let mut want: Vec<String> = shown.iter().map(|l| l.to_string()).collect();
        want.extend([result.to_string(), "failing: omega".to_string()]);
        want.extend(not_run.map(str::to_string));
        assert_eq!(tail_of(&output), want, "{label}");
    }
}

// STP-85, AC-16: the end of a Message by the table of ends: an Agreeing list first, then the rule of
// STP-78, then the end of the output.
#[test]
fn end_of_a_message() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    write(dir, "src/lib.rs", "#[test]\nfn omega() {}\n#[test]\nfn u() {}\n");
    let tail_of = |output: &str| -> Vec<String> {
        write(scratch.path(), "libtest.txt", output);
        std::fs::write(
            &cargo,
            format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.path().display()),
        )
        .unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
        let stdout = suite_stdout(dir, &home, "push", 1);
        stdout
            .lines()
            .skip_while(|l| !l.starts_with("list: "))
            .skip(1)
            .map(str::to_string)
            .collect()
    };
    // The line `test result:` of passed, failed, ignored and measured tests.
    let fin = |p: usize, f: usize, i: usize, m: usize| {
        let word = if f > 0 { "FAILED" } else { "ok" };
        format!(
            "test result: {word}. {p} passed; {f} failed; {i} ignored; {m} measured; 0 filtered out; finished in 0.00s"
        )
    };
    // One file of `n` tests whose failing test is `omega`: its result lines, the Message `body`, the
    // closing list `list` and its line `finish`.
    let file = |n: usize, results: &str, body: &str, list: &str, finish: &str| {
        format!(
            "\nrunning {n} tests\n{results}\nfailures:\n\n---- omega stdout ----\n{body}\n\
             failures:\n{list}\n{finish}\n\n"
        )
    };
    let base = "test omega ... FAILED\ntest u ... ok\n";
    let counts = "result: 1 passed, 1 failed, 0 ignored, 0 not run";
    // Row 1, one name too many, one lost line: the list in the Message has two other names.
    let too_many = format!(
        "omega broke\nfailures:\n\x20   omega\n\x20   x\n\x20   y\n\n{}\nmore of omega\n",
        fin(0, 3, 0, 0)
    );
    // Row 1, two lost lines.
    let two_lost = format!(
        "omega broke\nfailures:\n\x20   omega\n\x20   x\n\x20   y\n\x20   z\n\n{}\nmore of omega\n",
        fin(0, 4, 0, 0)
    );
    // Row 1, an ignored and a measured test: the ignored one has a result line, the measured one has not,
    // so two lines are lost (the measured test and `x`) and the list of four names has too many.
    let with_ignored = format!(
        "omega broke\nfailures:\n\x20   omega\n\x20   x\n\x20   y\n\x20   z\n\n{}\nmore of omega\n",
        fin(0, 4, 0, 1)
    );
    let open_run = "omega broke\nrunning 2 tests\ntest zz ... ok\n".to_string();
    let second_file = "running 1 test\ntest omega ... FAILED\n\nfailures:\n\n---- omega stdout ----\n\
         second omega\n\nfailures:\n\x20   omega\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";
    let cases: Vec<(&str, String, Vec<String>, &str)> = vec![
        (
            "row 1: a list with other names and a lost line",
            file(3, base, &too_many, "    omega\n    x\n", &fin(1, 2, 0, 0)),
            vec![too_many.clone()],
            counts,
        ),
        (
            "row 1: two lost lines",
            file(4, base, &two_lost, "    omega\n    x\n    y\n", &fin(1, 3, 0, 0)),
            vec![two_lost.clone()],
            counts,
        ),
        (
            "row 1: ignored and measured tests",
            file(
                5,
                &format!("{base}test v ... ignored\ntest b ... bench:         100 ns/iter (+/- 1)\n"),
                &with_ignored,
                "    omega\n    x\n",
                &fin(1, 2, 1, 1),
            ),
            vec![with_ignored.clone()],
            counts,
        ),
        (
            "row 2: the exact list, counts that do not add up",
            file(3, base, "omega broke\n", "    omega\n", &fin(1, 1, 0, 0)),
            vec!["omega broke\n".to_string()],
            counts,
        ),
        (
            "row 2: more results than tests, the first list with the name",
            file(
                2,
                &format!("{base}test w ... ok\n"),
                "omega broke\nfailures:\n\x20   omega\n\x20   x\n\ntest result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\nmore\n",
                "    omega\n    x\n",
                &fin(1, 2, 0, 0),
            ),
            vec![String::from("omega broke\n")],
            counts,
        ),
        (
            "row 2: the first list with the name before the heading of a later file",
            format!(
                "{}{second_file}",
                file(3, base, "first omega\n", "    omega\n    x\n", &fin(1, 1, 0, 0))
            ),
            vec!["first omega\n".to_string(), "second omega\n".to_string()],
            "result: 1 passed, 2 failed, 0 ignored, 0 not run",
        ),
        (
            "row 3: the output ends in the Message",
            "\nrunning 2 tests\ntest omega ... FAILED\ntest u ... ok\n\nfailures:\n\n---- omega stdout ----\nomega broke\nlast line\n"
                .to_string(),
            vec!["omega broke\nlast line\n".to_string()],
            counts,
        ),
        (
            "an open run, then a file with its count",
            format!(
                "{}running 2 tests\ntest q ... ok\ntest r ... ok\n\n{}\n\n",
                file(3, &format!("{base}test w ... ok\n"), &open_run, "    omega\n", &fin(2, 1, 0, 0)),
                fin(2, 0, 0, 0)
            ),
            vec![open_run.clone()],
            counts,
        ),
        (
            "text of a target with no harness between files",
            format!(
                "{}     Running tests/custom.rs (target/debug/deps/custom-1)\n\
                 running 2 tests\ntest custom_a ... ok\ntest custom_b ... FAILED\n\nfailures:\n\n\
                 ---- custom_b stdout ----\ncustom boom\n\nfailures:\n\x20   custom_b\n\n{}\n\n",
                file(3, &format!("{base}test w ... ok\n"), "omega broke\n", "    omega\n", &fin(2, 1, 0, 0)),
                fin(1, 1, 0, 0)
            ),
            vec!["omega broke\n".to_string()],
            counts,
        ),
    ];
    for (label, output, shown, result) in cases {
        let mut want: Vec<String> = Vec::new();
        for text in &shown {
            want.push("failed: src/lib.rs:2 omega".to_string());
            want.extend(text.trim_end().lines().map(|l| format!("| {l}")));
        }
        want.extend([result.to_string(), "failing: omega".to_string()]);
        assert_eq!(tail_of(&output), want, "{label}");
    }
}

// STP-85, AC-16, X2-2: a Message, then a `running` line glued to other text, so that the next file adds
// a failed name to the same File output; the Message of `t` in the next file holds a captured list with
// the old names only. That list is no exact list of the grown file, so the Message is whole.
#[test]
fn names_grow_after_a_message() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = tempfile::tempdir().unwrap();
    let (repo, home, cargo) = fixture(scratch.path(), "[suites.push]\nlevels = [\"unit\"]\n");
    let dir = repo.path();
    write(dir, "src/lib.rs", "#[test]\nfn t() {}\n#[test]\nfn u() {}\n");
    write(
        scratch.path(),
        "libtest.txt",
        "test t ... FAILED\n\nfailures:\n\n---- t stdout ----\nfirst t broke\n\n\
         failures:\n\x20   t\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
         child textrunning 2 tests\ntest t ... FAILED\ntest u ... FAILED\n\nfailures:\n\n\
         ---- t stdout ----\nsecond t starts\nfailures:\n\x20   t\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\
         second t ends\n\n\
         ---- u stdout ----\nu broke\n\n\
         failures:\n\x20   t\n\x20   u\n\n\
         test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n",
    );
    std::fs::write(
        &cargo,
        format!("#!/bin/sh\ncat '{}/libtest.txt'\nexit 101\n", scratch.path().display()),
    )
    .unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let stdout = suite_stdout(dir, &home, "push", 1);
    let tail: Vec<&str> = stdout.lines().skip_while(|l| !l.starts_with("list: ")).skip(1).collect();
    let want = [
        "failed: src/lib.rs:2 t",
        "| first t broke",
        "failed: src/lib.rs:2 t",
        "| second t starts",
        "| failures:",
        "|     t",
        "| ",
        "| test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s",
        "| second t ends",
        "failed: src/lib.rs:4 u",
        "| u broke",
    ];
    assert_eq!(&tail[..want.len().min(tail.len())], &want[..], "{stdout}");
}
