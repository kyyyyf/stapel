//! STP-59: the test lines of the blast radius that no Plan step names, in the section `## Blast radius` of
//! `pack.md` and in the file `unnamed.md` of `stapel review start`. The library comes from the
//! dev-dependency `stapel-grammar-rust`; a fake `cargo` on `PATH` copies it where `stapel grammar build`
//! looks, so no test runs a nested cargo build (STP-4).

mod common;

use common::{git_in, set_section, stapel, stapel_repo};
use std::path::{Path, PathBuf};

#[test]
fn pack_lists_unnamed() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable into the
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
        let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
        assert!(library.is_file(), "no library at {}", library.display());
        std::fs::create_dir_all(bin).unwrap();
        let script = format!(
            "#!/bin/sh\n\
             T=target\n\
             while [ $# -gt 0 ]; do\n\
             \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
             \x20 shift\n\
             done\n\
             mkdir -p \"$T/release\"\n\
             N=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\n\
             cp '{lib}' \"$T/release/lib$N.{ext}\"\n\
             exit 0\n",
            lib = library.display()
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

    // The fixture: `tests/t.rs` and `tests/u.rs` both reach `src/b.rs`; the Plan step 1 of ABC-1 names
    // `t::first` in its test list.
    let repo = stapel_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "pub mod a;\npub mod b;\n");
    write(dir, "src/a.rs", "use crate::b;\n");
    write(dir, "src/b.rs", "pub fn f() {}\n");
    write(dir, "tests/t.rs", "use demo::b::f;\n");
    write(dir, "tests/u.rs", "use demo::b::f;\n");
    git_in(dir, &["config", "user.email", "test-user.invalid"]);
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    stapel(dir).args(["new", "First"]).assert().success();
    let wt = dir.join(".claude/worktrees/ABC-1");
    set_section(
        &wt,
        "ABC-1",
        "Spec",
        "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
         | AC-1 | first criterion | `t::a` |\n\n**Guarantees**\n\n- A widget stays whole.",
    );
    set_section(
        &wt,
        "ABC-1",
        "Plan",
        "1. The first step (AC-1; test `t::first`): the change.",
    );
    write(&wt, "src/b.rs", "pub fn f() {}\npub fn g() {}\n");
    git_in(&wt, &["add", "-A"]);
    git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
    stapel(&wt)
        .args(["review", "start", "ABC-1", "--round", "1"])
        .env("HOME", &home)
        .assert()
        .code(0);

    let relative = ".stapel/scratch/review/ABC-1-r1";
    let folder = wt.join(relative);
    let pack = std::fs::read_to_string(folder.join("pack.md")).unwrap();
    let from = pack.find("## Blast radius\n").expect("no Blast radius section");
    let section = &pack[from..from + pack[from..].find("## Spec\n").unwrap()];
    let tail = format!(
        "```\n\n- not named by a Plan step: 1 of 2 test lines\n- full list: {relative}/unnamed.md\n\n```\ntest tests/u.rs\n```\n\n"
    );
    assert!(section.ends_with(&tail), "{section}");
    // The radius block lists both test lines; the unnamed block only the one that no step names.
    assert!(section.contains("- radius: 1 dependent, 0 unit, 2 test, 0 system\n"), "{section}");
    assert_eq!(section.matches("test tests/t.rs\n").count(), 1, "{section}");
    assert_eq!(section.matches("test tests/u.rs\n").count(), 2, "{section}");
    assert_eq!(
        std::fs::read_to_string(folder.join("unnamed.md")).unwrap(),
        "- not named by a Plan step: 1 of 2 test lines\ntest tests/u.rs\n"
    );
    // `radius.md` is the output of `stapel q impact`, with no unnamed line.
    assert_eq!(
        std::fs::read_to_string(folder.join("radius.md")).unwrap(),
        "dependent src/a.rs\ntest tests/t.rs\ntest tests/u.rs\n"
    );
}

#[test]
fn all_or_none_named() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable into the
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
        let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
        assert!(library.is_file(), "no library at {}", library.display());
        std::fs::create_dir_all(bin).unwrap();
        let script = format!(
            "#!/bin/sh\n\
             T=target\n\
             while [ $# -gt 0 ]; do\n\
             \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
             \x20 shift\n\
             done\n\
             mkdir -p \"$T/release\"\n\
             N=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\n\
             cp '{lib}' \"$T/release/lib$N.{ext}\"\n\
             exit 0\n",
            lib = library.display()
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

    /// The section `## Blast radius` of the pack of round 1 and the round folder, for a ticket whose Plan
    /// is `plan`; `tests/t.rs` and `tests/u.rs` both reach `src/b.rs`.
    fn run(plan: &str) -> (String, PathBuf) {
        let repo = stapel_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        write(
            dir,
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "src/lib.rs", "pub mod a;\npub mod b;\n");
        write(dir, "src/a.rs", "use crate::b;\n");
        write(dir, "src/b.rs", "pub fn f() {}\n");
        write(dir, "tests/t.rs", "use demo::b::f;\n");
        write(dir, "tests/u.rs", "use demo::b::f;\n");
        git_in(dir, &["config", "user.email", "test-user.invalid"]);
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        stapel(dir).args(["new", "First"]).assert().success();
        let wt = dir.join(".claude/worktrees/ABC-1");
        set_section(
            &wt,
            "ABC-1",
            "Spec",
            "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
             | AC-1 | first criterion | `t::a` |\n\n**Guarantees**\n\n- A widget stays whole.",
        );
        set_section(&wt, "ABC-1", "Plan", plan);
        write(&wt, "src/b.rs", "pub fn f() {}\npub fn g() {}\n");
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        stapel(&wt)
            .args(["review", "start", "ABC-1", "--round", "1"])
            .env("HOME", &home)
            .assert()
            .code(0);
        let folder = wt.join(".stapel/scratch/review/ABC-1-r1");
        let pack = std::fs::read_to_string(folder.join("pack.md")).unwrap();
        let from = pack.find("## Blast radius\n").expect("no Blast radius section");
        let section = pack[from..from + pack[from..].find("## Spec\n").unwrap()].to_string();
        // Keep the temporary folders alive until the files are read.
        let kept = tempfile::tempdir().unwrap();
        let copy = kept.keep().join("round");
        std::fs::create_dir_all(&copy).unwrap();
        for entry in std::fs::read_dir(&folder).unwrap() {
            let entry = entry.unwrap();
            if entry.path().is_file() {
                std::fs::copy(entry.path(), copy.join(entry.file_name())).unwrap();
            }
        }
        (section, copy)
    }

    let relative = ".stapel/scratch/review/ABC-1-r1";
    let all = format!(
        "```\n\n- not named by a Plan step: 2 of 2 test lines\n- full list: {relative}/unnamed.md\n\n```\ntest tests/t.rs\ntest tests/u.rs\n```\n\n"
    );
    let file = "- not named by a Plan step: 2 of 2 test lines\ntest tests/t.rs\ntest tests/u.rs\n";

    // A Plan with no step, and a Plan whose step names no test: every test line is unnamed.
    for plan in [
        "No step yet.",
        "1. The first step (AC-1; test `plain`): the change.",
    ] {
        let (section, folder) = run(plan);
        assert!(section.ends_with(&all), "{plan}: {section}");
        assert_eq!(
            std::fs::read_to_string(folder.join("unnamed.md")).unwrap(),
            file,
            "{plan}"
        );
    }

    // A Plan that names both test files: only the count line and no `unnamed.md`.
    let (section, folder) = run(
        "1. The first step (AC-1; tests `t::first`, `u::second`): the change.",
    );
    assert!(
        section.ends_with("```\n\n- not named by a Plan step: 0 of 2 test lines\n\n"),
        "{section}"
    );
    assert!(!section.contains("unnamed.md"), "{section}");
    assert_eq!(section.matches("test tests/u.rs\n").count(), 1, "{section}");
    assert!(!folder.join("unnamed.md").exists());
}

#[test]
fn no_list() {
    /// A fake cargo in `bin` that copies the library of the crate it builds, made by cargo next to the
    /// test executable, into the target folder of the build; returns the `PATH` that has it first.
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

    /// The section `## Blast radius` of round 1 and whether `unnamed.md` exists, for a ticket whose Plan
    /// names no test and whose diff changes `files`; with `no_rust` the Rust library is removed first.
    fn run(files: &[(&str, &str)], no_rust: bool) -> (String, bool) {
        let repo = stapel_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        write(
            dir,
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "src/lib.rs", "pub mod a;\npub mod b;\n");
        write(dir, "src/a.rs", "use crate::b;\n");
        write(dir, "src/b.rs", "pub fn f() {}\n");
        write(dir, "tests/t.rs", "use demo::b::f;\n");
        write(dir, "web/util.ts", "export function u() {}\n");
        write(dir, "web/util.test.ts", "import { u } from './util';\n");
        git_in(dir, &["config", "user.email", "test-user.invalid"]);
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        stapel(dir).args(["new", "First"]).assert().success();
        let wt = dir.join(".claude/worktrees/ABC-1");
        set_section(
            &wt,
            "ABC-1",
            "Spec",
            "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
             | AC-1 | first criterion | `t::a` |\n\n**Guarantees**\n\n- A widget stays whole.",
        );
        set_section(&wt, "ABC-1", "Plan", "No step yet.");
        if no_rust {
            let root = dir.join(".git/stapel/grammars");
            for folder in std::fs::read_dir(root).unwrap() {
                for entry in std::fs::read_dir(folder.unwrap().path()).unwrap() {
                    let path = entry.unwrap().path();
                    let name = path.file_name().unwrap().to_string_lossy().into_owned();
                    if name.contains("rust") && name.ends_with(".json") {
                        std::fs::remove_file(path).unwrap();
                    }
                }
            }
        }
        for (rel, text) in files {
            write(&wt, rel, text);
        }
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        stapel(&wt)
            .args(["review", "start", "ABC-1", "--round", "1"])
            .env("HOME", &home)
            .assert()
            .code(0);
        let folder = wt.join(".stapel/scratch/review/ABC-1-r1");
        let pack = std::fs::read_to_string(folder.join("pack.md")).unwrap();
        let from = pack.find("## Blast radius\n").expect("no Blast radius section");
        let section = pack[from..from + pack[from..].find("## Spec\n").unwrap()].to_string();
        (section, folder.join("unnamed.md").exists())
    }

    // `.md` files only; only a dependent line (`src/a.rs` has no test); the library removed.
    for (files, no_rust) in [
        (vec![("notes.md", "a\n")], false),
        (vec![("src/a.rs", "use crate::b;\nfn x() {}\n")], false),
        (vec![("src/b.rs", "pub fn f() {}\npub fn g() {}\n")], true),
    ] {
        let (section, written) = run(&files, no_rust);
        assert!(!section.contains("not named by a Plan step"), "{section}");
        assert!(!section.contains("unnamed.md"), "{section}");
        assert!(!written, "{section}");
    }

    // A changed `.rs` file with no library beside a changed `.ts` file that a `.ts` test reaches: the
    // unknown line, then the count line of the other path.
    let (section, written) = run(
        &[
            ("src/b.rs", "pub fn f() {}\npub fn g() {}\n"),
            ("web/util.ts", "export function u() {}\nexport function v() {}\n"),
        ],
        true,
    );
    let unknown = section.find("- radius unknown for 1 paths: ").expect(&section);
    let count = section
        .find("- not named by a Plan step: 1 of 1 test lines\n")
        .unwrap_or_else(|| panic!("{section}"));
    assert!(unknown < count, "{section}");
    assert!(section.contains("test web/util.test.ts\n"), "{section}");
    assert!(written, "{section}");
}

#[test]
fn name_forms() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable (named as
    /// the package of the folder it runs in) into the target folder of the build; returns the `PATH`.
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

    /// The text of `unnamed.md` of round 1, or `None` when there is none, for a ticket whose Plan is
    /// `plan` and whose Spec table names `spec_test`. The package `crates/stapel-cli` has `tests/t.rs`;
    /// `tests/w.test.ts` imports `web/s.ts`; the diff reaches both.
    fn run(plan: &str, spec_test: &str) -> Option<String> {
        let repo = stapel_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        write(
            dir,
            "crates/stapel-cli/Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "crates/stapel-cli/src/lib.rs", "pub mod b;\n");
        write(dir, "crates/stapel-cli/src/b.rs", "pub fn f() {}\n");
        write(dir, "crates/stapel-cli/tests/t.rs", "use demo::b::f;\n");
        write(dir, "web/s.ts", "export function s() {}\n");
        write(dir, "tests/w.test.ts", "import { s } from '../web/s';\n");
        git_in(dir, &["config", "user.email", "test-user.invalid"]);
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        stapel(dir).args(["new", "First"]).assert().success();
        let wt = dir.join(".claude/worktrees/ABC-1");
        set_section(
            &wt,
            "ABC-1",
            "Spec",
            &format!(
                "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
                 | AC-1 | first criterion | `{spec_test}` |\n\n**Guarantees**\n\n- A widget stays whole."
            ),
        );
        set_section(&wt, "ABC-1", "Plan", plan);
        write(&wt, "crates/stapel-cli/src/b.rs", "pub fn f() {}\npub fn g() {}\n");
        write(&wt, "web/s.ts", "export function s() {}\nexport function r() {}\n");
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        stapel(&wt)
            .args(["review", "start", "ABC-1", "--round", "1"])
            .env("HOME", &home)
            .assert()
            .code(0);
        std::fs::read_to_string(wt.join(".stapel/scratch/review/ABC-1-r1/unnamed.md")).ok()
    }

    let rust = "test crates/stapel-cli/tests/t.rs\n";
    let script = "test tests/w.test.ts\n";
    let count = |n: usize| format!("- not named by a Plan step: {n} of 2 test lines\n");

    // Each form of the cargo test file names it; the script test stays unnamed.
    for name in ["t::first", "stapel-cli/t::first", "cli::t::first"] {
        let plan = format!("1. The first step (AC-1; test `{name}`): the change.");
        assert_eq!(run(&plan, "t::a"), Some(format!("{}{script}", count(1))), "{name}");
    }

    // The path of a script test with `::` names it; the cargo test file stays unnamed.
    assert_eq!(
        run(
            "1. The first step (AC-1; test `tests/w.test.ts::first`): the change.",
            "t::a"
        ),
        Some(format!("{}{rust}", count(1)))
    );

    // Both forms together name both lines.
    assert_eq!(
        run(
            "1. The first step (AC-1; tests `cli::t::first`, `tests/w.test.ts::first`): the change.",
            "t::a"
        ),
        None
    );

    // A name in the step text outside its test list, and a name only in the Spec table, name nothing.
    let both = format!("{}{rust}{script}", count(2));
    assert_eq!(
        run(
            "1. The first step (AC-1; test `plain`): the change keeps `t::first` true.",
            "t::a"
        ),
        Some(both.clone())
    );
    assert_eq!(
        run("1. The first step (AC-1; test `plain`): the change.", "t::first"),
        Some(both)
    );
}

#[test]
fn script_stem_names_nothing() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable (named as
    /// the package of the folder it runs in) into the target folder of the build; returns the `PATH`.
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

    /// The text of `unnamed.md` of round 1, or `None` when there is none, for a ticket whose Plan is
    /// `plan`. The package `crates/stapel-cli` has `tests/t.rs`; `tests/w.test.ts` imports `web/s.ts`;
    /// the diff reaches both.
    fn run(plan: &str) -> Option<String> {
        let repo = stapel_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        write(
            dir,
            "crates/stapel-cli/Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "crates/stapel-cli/src/lib.rs", "pub mod b;\n");
        write(dir, "crates/stapel-cli/src/b.rs", "pub fn f() {}\n");
        write(dir, "crates/stapel-cli/tests/t.rs", "use demo::b::f;\n");
        write(dir, "web/s.ts", "export function s() {}\n");
        write(dir, "tests/w.test.ts", "import { s } from '../web/s';\n");
        git_in(dir, &["config", "user.email", "test-user.invalid"]);
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        stapel(dir).args(["new", "First"]).assert().success();
        let wt = dir.join(".claude/worktrees/ABC-1");
        set_section(
            &wt,
            "ABC-1",
            "Spec",
            "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
             | AC-1 | first criterion | `t::a` |\n\n**Guarantees**\n\n- A widget stays whole.",
        );
        set_section(&wt, "ABC-1", "Plan", plan);
        write(&wt, "crates/stapel-cli/src/b.rs", "pub fn f() {}\npub fn g() {}\n");
        write(&wt, "web/s.ts", "export function s() {}\nexport function r() {}\n");
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        stapel(&wt)
            .args(["review", "start", "ABC-1", "--round", "1"])
            .env("HOME", &home)
            .assert()
            .code(0);
        std::fs::read_to_string(wt.join(".stapel/scratch/review/ABC-1-r1/unnamed.md")).ok()
    }

    let rust = "test crates/stapel-cli/tests/t.rs\n";
    let script = "test tests/w.test.ts\n";
    let count = |n: usize| format!("- not named by a Plan step: {n} of 2 test lines\n");

    // The stem forms `w.test` and `w` name nothing; both lines stay unnamed (the Rust file is named
    // by no step here).
    for name in ["w.test::first", "w::first"] {
        let plan = format!("1. The first step (AC-1; test `{name}`): the change.");
        assert_eq!(
            run(&plan),
            Some(format!("{}{rust}{script}", count(2))),
            "{name}"
        );
    }

    // The path with `::` names the script test; the Rust file stays unnamed.
    assert_eq!(
        run("1. The first step (AC-1; test `tests/w.test.ts::first`): the change."),
        Some(format!("{}{rust}", count(1)))
    );
}

#[test]
fn unit_lines() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable (named as
    /// the package of the folder it runs in) into the target folder of the build; returns the `PATH`.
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

    /// The text of `unnamed.md` of round 1, or `None` when there is none, for a ticket whose Plan names
    /// `name` in its test list. `src/c.rs` has an inline test module and uses `src/a.rs`; `tests/c.rs`
    /// exists only when `with_file` is true; the diff changes `src/a.rs`.
    fn run(name: &str, with_file: bool) -> Option<String> {
        let repo = stapel_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        write(
            dir,
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "src/lib.rs", "pub mod a;\npub mod c;\n");
        write(dir, "src/a.rs", "pub fn f() {}\n");
        write(dir, "src/c.rs", "use crate::a;\n#[cfg(test)]\nmod tests {}\n");
        if with_file {
            write(dir, "tests/c.rs", "use demo::a::f;\n");
        }
        git_in(dir, &["config", "user.email", "test-user.invalid"]);
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        stapel(dir).args(["new", "First"]).assert().success();
        let wt = dir.join(".claude/worktrees/ABC-1");
        set_section(
            &wt,
            "ABC-1",
            "Spec",
            "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
             | AC-1 | first criterion | `plain` |\n\n**Guarantees**\n\n- A widget stays whole.",
        );
        set_section(
            &wt,
            "ABC-1",
            "Plan",
            &format!("1. The first step (AC-1; test `{name}`): the change."),
        );
        write(&wt, "src/a.rs", "pub fn f() {}\npub fn g() {}\n");
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        stapel(&wt)
            .args(["review", "start", "ABC-1", "--round", "1"])
            .env("HOME", &home)
            .assert()
            .code(0);
        std::fs::read_to_string(wt.join(".stapel/scratch/review/ABC-1-r1/unnamed.md")).ok()
    }

    // With only the `unit` line in the radius, a name with the stem before its last segment names it.
    assert_eq!(run("c::tests::inline", false), None);
    assert_eq!(run("pkg::c::inline", false), None);
    assert_eq!(
        run("other::inline", false),
        Some("- not named by a Plan step: 1 of 1 test lines\nunit src/c.rs:3\n".to_string())
    );

    // With `tests/c.rs` in the radius, `c::first` names only the `test` line.
    assert_eq!(
        run("c::first", true),
        Some("- not named by a Plan step: 1 of 2 test lines\nunit src/c.rs:3\n".to_string())
    );
}

#[test]
fn unnamed_limit() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable into the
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
        let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
        assert!(library.is_file(), "no library at {}", library.display());
        std::fs::create_dir_all(bin).unwrap();
        let script = format!(
            "#!/bin/sh\n\
             T=target\n\
             while [ $# -gt 0 ]; do\n\
             \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
             \x20 shift\n\
             done\n\
             mkdir -p \"$T/release\"\n\
             N=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\n\
             cp '{lib}' \"$T/release/lib$N.{ext}\" || exit 1\n\
             exit 0\n",
            lib = library.display()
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

    /// The tail of the section `## Blast radius` of round 1 from the count line on, and the text of
    /// `unnamed.md`, for five unnamed test files `tests/t1.rs` to `tests/t5.rs` that reach `src/b.rs`
    /// and the key line `key` of the `[review]` table (none when `None`).
    fn run(key: Option<&str>) -> (String, String) {
        let repo = stapel_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        write(
            dir,
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "src/lib.rs", "pub mod b;\n");
        write(dir, "src/b.rs", "pub fn f() {}\n");
        for i in 1..=5 {
            write(dir, &format!("tests/t{i}.rs"), "use demo::b::f;\n");
        }
        git_in(dir, &["config", "user.email", "test-user.invalid"]);
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        stapel(dir).args(["new", "First"]).assert().success();
        let wt = dir.join(".claude/worktrees/ABC-1");
        set_section(
            &wt,
            "ABC-1",
            "Spec",
            "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
             | AC-1 | first criterion | `plain` |\n\n**Guarantees**\n\n- A widget stays whole.",
        );
        set_section(
            &wt,
            "ABC-1",
            "Plan",
            "1. The first step (AC-1; test `other::first`): the change.",
        );
        if let Some(key) = key {
            let toml = wt.join(".stapel/stapel.toml");
            let text = std::fs::read_to_string(&toml).unwrap();
            std::fs::write(&toml, format!("{text}\n[review]\n{key}\n")).unwrap();
        }
        write(&wt, "src/b.rs", "pub fn f() {}\npub fn g() {}\n");
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        stapel(&wt)
            .args(["review", "start", "ABC-1", "--round", "1"])
            .env("HOME", &home)
            .assert()
            .code(0);
        let folder = wt.join(".stapel/scratch/review/ABC-1-r1");
        let pack = std::fs::read_to_string(folder.join("pack.md")).unwrap();
        let from = pack.find("## Blast radius\n").expect("no Blast radius section");
        let section = &pack[from..from + pack[from..].find("## Spec\n").unwrap()];
        let count = section
            .find("- not named by a Plan step:")
            .expect("no count line");
        (
            section[count..].to_string(),
            std::fs::read_to_string(folder.join("unnamed.md")).unwrap(),
        )
    }

    let relative = ".stapel/scratch/review/ABC-1-r1";
    let all = "test tests/t1.rs\ntest tests/t2.rs\ntest tests/t3.rs\ntest tests/t4.rs\ntest tests/t5.rs\n";
    let head = format!(
        "- not named by a Plan step: 5 of 5 test lines\n- full list: {relative}/unnamed.md\n\n```\n"
    );
    let file = format!("- not named by a Plan step: 5 of 5 test lines\n{all}");

    // (key line, lines in the block, left out)
    let cases: [(Option<&str>, &str, usize); 3] = [
        (
            Some("radius_lines = 2"),
            "test tests/t1.rs\ntest tests/t2.rs\n",
            3,
        ),
        (Some("radius_lines = 0"), "", 5),
        (None, all, 0),
    ];
    for (key, block, left) in cases {
        let (tail, unnamed) = run(key);
        let mut want = format!("{head}{block}```\n");
        if left > 0 {
            want.push_str(&format!("- left out: {left} of 5 lines\n"));
        }
        want.push('\n');
        assert_eq!(tail, want, "{key:?}");
        // `unnamed.md` holds every unnamed line, whatever the limit.
        assert_eq!(unnamed, file, "{key:?}");
    }
}

#[test]
fn lint_warns() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable into the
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
        let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
        assert!(library.is_file(), "no library at {}", library.display());
        std::fs::create_dir_all(bin).unwrap();
        let script = format!(
            "#!/bin/sh\n\
             T=target\n\
             while [ $# -gt 0 ]; do\n\
             \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
             \x20 shift\n\
             done\n\
             mkdir -p \"$T/release\"\n\
             N=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\n\
             cp '{lib}' \"$T/release/lib$N.{ext}\" || exit 1\n\
             exit 0\n",
            lib = library.display()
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

    /// The stdout, the stderr and the exit code of `stapel lint ABC-1` for the fixture of AC-1 (`tests/t.rs`
    /// and `tests/u.rs` reach `src/b.rs`; the Plan names `t::first`), with the key line `key` of the
    /// `[review]` table (none when `None`); with `no_rust` the Rust library is removed first.
    fn run(key: Option<&str>, no_rust: bool) -> (String, String, i32) {
        let repo = stapel_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        write(
            dir,
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "src/lib.rs", "pub mod a;\npub mod b;\n");
        write(dir, "src/a.rs", "use crate::b;\n");
        write(dir, "src/b.rs", "pub fn f() {}\n");
        write(dir, "tests/t.rs", "use demo::b::f;\n");
        write(dir, "tests/u.rs", "use demo::b::f;\n");
        git_in(dir, &["config", "user.email", "test-user.invalid"]);
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        stapel(dir).args(["new", "First"]).assert().success();
        let wt = dir.join(".claude/worktrees/ABC-1");
        set_section(
            &wt,
            "ABC-1",
            "Spec",
            "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
             | AC-1 | first criterion | `t::a` |\n\n**Guarantees**\n\n- A widget stays whole.",
        );
        set_section(
            &wt,
            "ABC-1",
            "Plan",
            "1. The first step (AC-1; test `t::first`): the change.",
        );
        if no_rust {
            let root = dir.join(".git/stapel/grammars");
            for folder in std::fs::read_dir(root).unwrap() {
                for entry in std::fs::read_dir(folder.unwrap().path()).unwrap() {
                    let path = entry.unwrap().path();
                    let name = path.file_name().unwrap().to_string_lossy().into_owned();
                    if name.contains("rust") && name.ends_with(".json") {
                        std::fs::remove_file(path).unwrap();
                    }
                }
            }
        }
        if let Some(key) = key {
            let toml = wt.join(".stapel/stapel.toml");
            let text = std::fs::read_to_string(&toml).unwrap();
            std::fs::write(&toml, format!("{text}\n[review]\n{key}\n")).unwrap();
        }
        write(&wt, "src/b.rs", "pub fn f() {}\npub fn g() {}\n");
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        let out = stapel(&wt)
            .args(["lint", "ABC-1"])
            .env("HOME", &home)
            .output()
            .unwrap();
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
            out.status.code().unwrap(),
        )
    }

    let (plain_out, _, plain_code) = run(None, true);
    assert!(plain_out.contains("names t::first, which does not exist"), "{plain_out}");

    let (out, err, code) = run(None, false);
    let warnings: Vec<&str> = err.lines().filter(|l| l.starts_with("stapel: lint: ")).collect();
    assert_eq!(
        warnings,
        [
            "stapel: lint: not named by a Plan step: 1 of 2 test lines",
            "stapel: lint: test tests/u.rs",
        ],
        "{err}"
    );
    // The stdout and the exit code are those of the run with the library removed.
    assert_eq!(out, plain_out);
    assert_eq!(code, plain_code);

    // A cut at `radius_lines = 0`: the count line and the left out line, no test line.
    let (out, err, code) = run(Some("radius_lines = 0"), false);
    let warnings: Vec<&str> = err.lines().filter(|l| l.starts_with("stapel: lint: ")).collect();
    assert_eq!(
        warnings,
        [
            "stapel: lint: not named by a Plan step: 1 of 2 test lines",
            "stapel: lint: left out: 1 of 1 lines",
        ],
        "{err}"
    );
    assert_eq!(out, plain_out);
    assert_eq!(code, plain_code);
}

#[test]
fn lint_after_merge() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable into the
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
        let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
        assert!(library.is_file(), "no library at {}", library.display());
        std::fs::create_dir_all(bin).unwrap();
        let script = format!(
            "#!/bin/sh\n\
             T=target\n\
             while [ $# -gt 0 ]; do\n\
             \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
             \x20 shift\n\
             done\n\
             mkdir -p \"$T/release\"\n\
             N=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\n\
             cp '{lib}' \"$T/release/lib$N.{ext}\" || exit 1\n\
             exit 0\n",
            lib = library.display()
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

    let repo = stapel_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "pub mod a;\npub mod b;\npub mod e;\n");
    write(dir, "src/a.rs", "use crate::b;\n");
    write(dir, "src/b.rs", "pub fn f() {}\n");
    write(dir, "src/e.rs", "pub fn h() {}\n");
    write(dir, "tests/t.rs", "use demo::b::f;\n");
    write(dir, "tests/u.rs", "use demo::b::f;\n");
    write(dir, "tests/v.rs", "use demo::e::h;\n");
    git_in(dir, &["config", "user.email", "test-user.invalid"]);
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    stapel(dir).args(["new", "First"]).assert().success();
    let wt = dir.join(".claude/worktrees/ABC-1");
    set_section(
        &wt,
        "ABC-1",
        "Spec",
        "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
         | AC-1 | first criterion | `t::a` |\n\n**Guarantees**\n\n- A widget stays whole.",
    );
    set_section(
        &wt,
        "ABC-1",
        "Plan",
        "1. The first step (AC-1; test `t::first`): the change.",
    );
    write(&wt, "src/b.rs", "pub fn f() {}\npub fn g() {}\n");
    git_in(&wt, &["add", "-A"]);
    git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);

    // The base branch gains a change that `tests/v.rs` reaches; the ticket branch merges it.
    let branch = git_in(dir, &["symbolic-ref", "--short", "HEAD"]).trim().to_string();
    write(dir, "src/e.rs", "pub fn h() {}\npub fn i() {}\n");
    git_in(dir, &["add", "src/e.rs"]);
    git_in(dir, &["commit", "-q", "-m", "other ticket"]);
    git_in(&wt, &["merge", "-q", "--no-edit", &branch]);

    let out = stapel(&wt)
        .args(["lint", "ABC-1"])
        .env("HOME", &home)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    let warnings: Vec<&str> = err.lines().filter(|l| l.starts_with("stapel: lint: ")).collect();
    assert_eq!(
        warnings,
        [
            "stapel: lint: not named by a Plan step: 1 of 2 test lines",
            "stapel: lint: test tests/u.rs",
        ],
        "{err}"
    );
}

#[test]
fn lint_radius_unknown() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable into the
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
        let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
        assert!(library.is_file(), "no library at {}", library.display());
        std::fs::create_dir_all(bin).unwrap();
        let script = format!(
            "#!/bin/sh\n\
             T=target\n\
             while [ $# -gt 0 ]; do\n\
             \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
             \x20 shift\n\
             done\n\
             mkdir -p \"$T/release\"\n\
             N=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\n\
             cp '{lib}' \"$T/release/lib$N.{ext}\" || exit 1\n\
             exit 0\n",
            lib = library.display()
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

    /// The stdout, the stderr and the exit code of `stapel lint ABC-1` for a ticket whose diff changes
    /// `src/b.rs`, which `tests/u.rs` reaches; `mode` is `"no_rust"` (the Rust library removed) or
    /// `"no_index"` (a regular file tracked at `.stapel/index`).
    fn run(mode: &str) -> (String, String, i32) {
        let repo = stapel_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        write(
            dir,
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "src/lib.rs", "pub mod b;\n");
        write(dir, "src/b.rs", "pub fn f() {}\n");
        write(dir, "tests/u.rs", "use demo::b::f;\n");
        git_in(dir, &["config", "user.email", "test-user.invalid"]);
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        stapel(dir).args(["new", "First"]).assert().success();
        let wt = dir.join(".claude/worktrees/ABC-1");
        set_section(
            &wt,
            "ABC-1",
            "Spec",
            "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
             | AC-1 | first criterion | `t::a` |\n\n**Guarantees**\n\n- A widget stays whole.",
        );
        set_section(
            &wt,
            "ABC-1",
            "Plan",
            "1. The first step (AC-1; test `t::first`): the change.",
        );
        if mode == "no_rust" {
            let root = dir.join(".git/stapel/grammars");
            for folder in std::fs::read_dir(root).unwrap() {
                for entry in std::fs::read_dir(folder.unwrap().path()).unwrap() {
                    let path = entry.unwrap().path();
                    let name = path.file_name().unwrap().to_string_lossy().into_owned();
                    if name.contains("rust") && name.ends_with(".json") {
                        std::fs::remove_file(path).unwrap();
                    }
                }
            }
        }
        if mode == "no_index" {
            write(&wt, ".stapel/index", "not a folder\n");
            git_in(&wt, &["add", "-f", ".stapel/index"]);
        }
        write(&wt, "src/b.rs", "pub fn f() {}\npub fn g() {}\n");
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        let out = stapel(&wt)
            .args(["lint", "ABC-1"])
            .env("HOME", &home)
            .output()
            .unwrap();
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
            out.status.code().unwrap(),
        )
    }

    let (out, err, code) = run("no_rust");
    let line = err
        .lines()
        .find(|l| l.starts_with("stapel: lint: radius unknown for 1 paths: "))
        .unwrap_or_else(|| panic!("{err}"));
    assert!(!line.ends_with(": "), "{line}");
    assert!(!err.contains("not named by a Plan step"), "{err}");

    let (index_out, index_err, index_code) = run("no_index");
    let line = index_err
        .lines()
        .find(|l| l.starts_with("stapel: lint: radius unknown: "))
        .unwrap_or_else(|| panic!("{index_err}"));
    assert!(!line.ends_with(": "), "{line}");
    assert!(!index_err.contains("not named by a Plan step"), "{index_err}");

    // The stdout and the exit code do not change.
    assert_eq!(index_out, out);
    assert_eq!(index_code, code);
}

#[test]
fn lint_without_radius() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable into the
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
        let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
        assert!(library.is_file(), "no library at {}", library.display());
        std::fs::create_dir_all(bin).unwrap();
        let script = format!(
            "#!/bin/sh\n\
             T=target\n\
             while [ $# -gt 0 ]; do\n\
             \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
             \x20 shift\n\
             done\n\
             mkdir -p \"$T/release\"\n\
             N=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\n\
             cp '{lib}' \"$T/release/lib$N.{ext}\" || exit 1\n\
             exit 0\n",
            lib = library.display()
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

    /// The stdout, the stderr and the exit code of `stapel lint ABC-1` for the fixture of AC-1; `mode`
    /// is `"open"`, `"closed"` (the `state.json` holds a closed record) or `"no_base"` (the `state.json`
    /// has no base); with `no_rust` the Rust library is removed first.
    fn run(mode: &str, no_rust: bool) -> (String, String, i32) {
        let repo = stapel_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        write(
            dir,
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "src/lib.rs", "pub mod a;\npub mod b;\n");
        write(dir, "src/a.rs", "use crate::b;\n");
        write(dir, "src/b.rs", "pub fn f() {}\n");
        write(dir, "tests/t.rs", "use demo::b::f;\n");
        write(dir, "tests/u.rs", "use demo::b::f;\n");
        git_in(dir, &["config", "user.email", "test-user.invalid"]);
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        stapel(dir).args(["new", "First"]).assert().success();
        let wt = dir.join(".claude/worktrees/ABC-1");
        set_section(
            &wt,
            "ABC-1",
            "Spec",
            "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
             | AC-1 | first criterion | `t::a` |\n\n**Guarantees**\n\n- A widget stays whole.",
        );
        set_section(
            &wt,
            "ABC-1",
            "Plan",
            "1. The first step (AC-1; test `t::first`): the change.",
        );
        if no_rust {
            let root = dir.join(".git/stapel/grammars");
            for folder in std::fs::read_dir(root).unwrap() {
                for entry in std::fs::read_dir(folder.unwrap().path()).unwrap() {
                    let path = entry.unwrap().path();
                    let name = path.file_name().unwrap().to_string_lossy().into_owned();
                    if name.contains("rust") && name.ends_with(".json") {
                        std::fs::remove_file(path).unwrap();
                    }
                }
            }
        }
        write(&wt, "src/b.rs", "pub fn f() {}\npub fn g() {}\n");
        let mut state = common::state_json(&wt, "ABC-1");
        match mode {
            "closed" => {
                state["closed"] = serde_json::json!({
                    "by": "test-user",
                    "at": "2026-01-02T00:00:00Z",
                    "reason": "done"
                });
            }
            "no_base" => {
                state.as_object_mut().unwrap().remove("base");
            }
            _ => {}
        }
        write(
            &wt,
            ".stapel/tickets/ABC-1/state.json",
            &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
        );
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        let out = stapel(&wt)
            .args(["lint", "ABC-1"])
            .env("HOME", &home)
            .output()
            .unwrap();
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
            out.status.code().unwrap(),
        )
    }

    // The open ticket gets the radius lines, so the fixture reaches them.
    let (_, err, _) = run("open", false);
    assert!(err.contains("stapel: lint: not named by a Plan step"), "{err}");

    for mode in ["closed", "no_base"] {
        let (plain_out, _, plain_code) = run(mode, true);
        let (out, err, code) = run(mode, false);
        assert!(!err.contains("stapel: lint: not named by a Plan step"), "{mode}: {err}");
        assert!(!err.contains("stapel: lint: test "), "{mode}: {err}");
        assert!(!err.contains("stapel: lint: radius unknown"), "{mode}: {err}");
        assert!(!err.contains("stapel: lint: left out"), "{mode}: {err}");
        // The stdout and the exit code are those of the run with the library removed.
        assert_eq!(out, plain_out, "{mode}");
        assert_eq!(code, plain_code, "{mode}");
    }
}

// AC-10: after `stapel init` the three agent files that read `pack.md` each hold one line with the words
// `not named by a Plan step` and `unnamed.md`, without the words `Blast radius`.
#[test]
fn agents_read_unnamed() {
    let repo = common::git_repo();
    let dir = repo.path();
    stapel(dir).args(["init", "--prefix", "ABC"]).assert().success();
    for name in ["stapel-reviewer", "stapel-external-reviewer", "stapel-drift"] {
        let text = std::fs::read_to_string(dir.join(format!(".claude/agents/{name}.md"))).unwrap();
        let lines: Vec<&str> = text
            .lines()
            .filter(|l| l.contains("not named by a Plan step"))
            .collect();
        assert_eq!(lines.len(), 1, "{name}: {lines:?}");
        let line = lines[0];
        assert!(line.contains("unnamed.md"), "{name}: {line}");
        assert!(!line.contains("Blast radius"), "{name}: {line}");
    }
}

#[test]
fn unit_segment_next_to_name() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable (named as
    /// the package of the folder it runs in) into the target folder of the build; returns the `PATH`.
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

    /// The unit lines of the text of `unnamed.md` of round 1 (empty when there is none), for a ticket
    /// whose Plan names `name` in its test list. `src/c.rs` and `src/pkg.rs` have inline test modules
    /// and use `src/a.rs`; the diff changes `src/a.rs`.
    fn run(name: &str) -> Vec<String> {
        let repo = stapel_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        write(
            dir,
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "src/lib.rs", "pub mod a;\npub mod c;\npub mod pkg;\n");
        write(dir, "src/a.rs", "pub fn f() {}\n");
        let inline = "use crate::a;\n#[cfg(test)]\nmod tests {}\n";
        write(dir, "src/c.rs", inline);
        write(dir, "src/pkg.rs", inline);
        git_in(dir, &["config", "user.email", "test-user.invalid"]);
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        stapel(dir).args(["new", "First"]).assert().success();
        let wt = dir.join(".claude/worktrees/ABC-1");
        set_section(
            &wt,
            "ABC-1",
            "Spec",
            "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
             | AC-1 | first criterion | `plain` |\n\n**Guarantees**\n\n- A widget stays whole.",
        );
        set_section(
            &wt,
            "ABC-1",
            "Plan",
            &format!("1. The first step (AC-1; test `{name}`): the change."),
        );
        write(&wt, "src/a.rs", "pub fn f() {}\npub fn g() {}\n");
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        stapel(&wt)
            .args(["review", "start", "ABC-1", "--round", "1"])
            .env("HOME", &home)
            .assert()
            .code(0);
        std::fs::read_to_string(wt.join(".stapel/scratch/review/ABC-1-r1/unnamed.md"))
            .unwrap_or_default()
            .lines()
            .filter(|l| l.starts_with("unit "))
            .map(str::to_string)
            .collect()
    }

    // A segment before the one next to the test name does not name the file.
    assert_eq!(
        run("c::other::inline"),
        vec!["unit src/c.rs:3".to_string(), "unit src/pkg.rs:3".to_string()]
    );
    // `pkg::c::inline` names `src/c.rs` by `c`, not `src/pkg.rs` by `pkg`.
    assert_eq!(run("pkg::c::inline"), vec!["unit src/pkg.rs:3".to_string()]);
}

#[test]
fn unit_name_beside_test_file() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable (named as
    /// the package of the folder it runs in) into the target folder of the build; returns the `PATH`.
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

    /// The text of `unnamed.md` of round 1, or `None` when there is none, for a ticket whose Plan names
    /// `name` in its test list. `src/c.rs` has an inline test module and uses `src/a.rs`; `tests/c.rs`
    /// uses `src/a.rs`; the diff changes `src/a.rs`, so both files are in the radius.
    fn run(name: &str) -> Option<String> {
        let repo = stapel_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        write(
            dir,
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "src/lib.rs", "pub mod a;\npub mod c;\n");
        write(dir, "src/a.rs", "pub fn f() {}\n");
        write(dir, "src/c.rs", "use crate::a;\n#[cfg(test)]\nmod tests {}\n");
        write(dir, "tests/c.rs", "use demo::a::f;\n");
        git_in(dir, &["config", "user.email", "test-user.invalid"]);
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        stapel(dir).args(["new", "First"]).assert().success();
        let wt = dir.join(".claude/worktrees/ABC-1");
        set_section(
            &wt,
            "ABC-1",
            "Spec",
            "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
             | AC-1 | first criterion | `plain` |\n\n**Guarantees**\n\n- A widget stays whole.",
        );
        set_section(
            &wt,
            "ABC-1",
            "Plan",
            &format!("1. The first step (AC-1; test `{name}`): the change."),
        );
        write(&wt, "src/a.rs", "pub fn f() {}\npub fn g() {}\n");
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        stapel(&wt)
            .args(["review", "start", "ABC-1", "--round", "1"])
            .env("HOME", &home)
            .assert()
            .code(0);
        std::fs::read_to_string(wt.join(".stapel/scratch/review/ABC-1-r1/unnamed.md")).ok()
    }

    // `c::tests::inline` names the `unit` line and, by its form `c::`, the `test` line.
    assert_eq!(run("c::tests::inline"), None);
    // `c::first` still names only the `test` line.
    assert_eq!(
        run("c::first"),
        Some("- not named by a Plan step: 1 of 2 test lines\nunit src/c.rs:3\n".to_string())
    );
}

#[test]
fn pack_base_remote_branch() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable into the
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
        let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
        assert!(library.is_file(), "no library at {}", library.display());
        std::fs::create_dir_all(bin).unwrap();
        let script = format!(
            "#!/bin/sh\n\
             T=target\n\
             while [ $# -gt 0 ]; do\n\
             \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
             \x20 shift\n\
             done\n\
             mkdir -p \"$T/release\"\n\
             N=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\n\
             cp '{lib}' \"$T/release/lib$N.{ext}\" || exit 1\n\
             exit 0\n",
            lib = library.display()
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

    let repo = stapel_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "pub mod a;\npub mod b;\npub mod e;\n");
    write(dir, "src/a.rs", "use crate::b;\n");
    write(dir, "src/b.rs", "pub fn f() {}\n");
    write(dir, "src/e.rs", "pub fn h() {}\n");
    write(dir, "tests/t.rs", "use demo::b::f;\n");
    write(dir, "tests/u.rs", "use demo::b::f;\n");
    write(dir, "tests/v.rs", "use demo::e::h;\n");
    git_in(dir, &["config", "user.email", "test-user.invalid"]);
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    stapel(dir).args(["new", "First"]).assert().success();
    let wt = dir.join(".claude/worktrees/ABC-1");
    set_section(
        &wt,
        "ABC-1",
        "Spec",
        "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
         | AC-1 | first criterion | `t::a` |\n\n**Guarantees**\n\n- A widget stays whole.",
    );
    set_section(
        &wt,
        "ABC-1",
        "Plan",
        "1. The first step (AC-1; test `t::first`): the change.",
    );
    write(&wt, "src/b.rs", "pub fn f() {}\npub fn g() {}\n");
    git_in(&wt, &["add", "-A"]);
    git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);

    // The base branch gains a change that `tests/v.rs` reaches and the ticket branch merges it; then the
    // base branch exists only as `refs/remotes/origin/<branch>`.
    let branch = git_in(dir, &["symbolic-ref", "--short", "HEAD"]).trim().to_string();
    write(dir, "src/e.rs", "pub fn h() {}\npub fn i() {}\n");
    git_in(dir, &["add", "src/e.rs"]);
    git_in(dir, &["commit", "-q", "-m", "other ticket"]);
    git_in(&wt, &["merge", "-q", "--no-edit", &branch]);
    let tip = git_in(dir, &["rev-parse", "HEAD"]).trim().to_string();
    git_in(dir, &["update-ref", &format!("refs/remotes/origin/{branch}"), &tip]);
    git_in(dir, &["update-ref", "-d", &format!("refs/heads/{branch}")]);

    let out = stapel(&wt)
        .args(["lint", "ABC-1"])
        .env("HOME", &home)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    let warnings: Vec<&str> = err.lines().filter(|l| l.starts_with("stapel: lint: ")).collect();
    assert_eq!(
        warnings,
        [
            "stapel: lint: not named by a Plan step: 1 of 2 test lines",
            "stapel: lint: test tests/u.rs",
        ],
        "{err}"
    );

    stapel(&wt)
        .args(["review", "start", "ABC-1", "--round", "1"])
        .env("HOME", &home)
        .assert()
        .success();
    let pack =
        std::fs::read_to_string(wt.join(".stapel/scratch/review/ABC-1-r1/pack.md")).unwrap();
    assert!(
        pack.contains("- not named by a Plan step: 1 of 2 test lines"),
        "{pack}"
    );
    assert!(pack.contains("test tests/u.rs\n"), "{pack}");
    assert!(!pack.contains("test tests/v.rs"), "{pack}");
}

#[test]
fn pack_base_fallback() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable into the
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
        let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
        assert!(library.is_file(), "no library at {}", library.display());
        std::fs::create_dir_all(bin).unwrap();
        let script = format!(
            "#!/bin/sh\n\
             T=target\n\
             while [ $# -gt 0 ]; do\n\
             \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
             \x20 shift\n\
             done\n\
             mkdir -p \"$T/release\"\n\
             N=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\n\
             cp '{lib}' \"$T/release/lib$N.{ext}\" || exit 1\n\
             exit 0\n",
            lib = library.display()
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

    let repo = stapel_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "src/lib.rs", "pub mod a;\npub mod b;\npub mod e;\n");
    write(dir, "src/a.rs", "use crate::b;\n");
    write(dir, "src/b.rs", "pub fn f() {}\n");
    write(dir, "src/e.rs", "pub fn h() {}\n");
    write(dir, "tests/t.rs", "use demo::b::f;\n");
    write(dir, "tests/u.rs", "use demo::b::f;\n");
    write(dir, "tests/v.rs", "use demo::e::h;\n");
    git_in(dir, &["config", "user.email", "test-user.invalid"]);
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    stapel(dir).args(["new", "First"]).assert().success();
    let wt = dir.join(".claude/worktrees/ABC-1");
    set_section(
        &wt,
        "ABC-1",
        "Spec",
        "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
         | AC-1 | first criterion | `t::a` |\n\n**Guarantees**\n\n- A widget stays whole.",
    );
    set_section(
        &wt,
        "ABC-1",
        "Plan",
        "1. The first step (AC-1; test `t::first`): the change.",
    );
    write(&wt, "src/b.rs", "pub fn f() {}\npub fn g() {}\n");
    git_in(&wt, &["add", "-A"]);
    git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);

    // The base branch gains a change that `tests/v.rs` reaches and the ticket branch merges it; then
    // neither `refs/heads/<branch>` nor `refs/remotes/origin/<branch>` exists, so the pack base is the
    // ticket base and the diff holds both changes.
    let branch = git_in(dir, &["symbolic-ref", "--short", "HEAD"]).trim().to_string();
    write(dir, "src/e.rs", "pub fn h() {}\npub fn i() {}\n");
    git_in(dir, &["add", "src/e.rs"]);
    git_in(dir, &["commit", "-q", "-m", "other ticket"]);
    git_in(&wt, &["merge", "-q", "--no-edit", &branch]);
    git_in(dir, &["update-ref", "-d", &format!("refs/heads/{branch}")]);

    let out = stapel(&wt)
        .args(["lint", "ABC-1"])
        .env("HOME", &home)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    let warnings: Vec<&str> = err.lines().filter(|l| l.starts_with("stapel: lint: ")).collect();
    assert_eq!(
        warnings,
        [
            "stapel: lint: not named by a Plan step: 2 of 3 test lines",
            "stapel: lint: test tests/u.rs",
            "stapel: lint: test tests/v.rs",
        ],
        "{err}"
    );

    stapel(&wt)
        .args(["review", "start", "ABC-1", "--round", "1"])
        .env("HOME", &home)
        .assert()
        .success();
    let pack =
        std::fs::read_to_string(wt.join(".stapel/scratch/review/ABC-1-r1/pack.md")).unwrap();
    assert!(
        pack.contains("- not named by a Plan step: 2 of 3 test lines"),
        "{pack}"
    );
    assert!(pack.contains("test tests/u.rs\n"), "{pack}");
    assert!(pack.contains("test tests/v.rs\n"), "{pack}");
}

#[test]
fn lint_stdout_unchanged() {
    /// A fake cargo in `bin` that copies the library cargo built next to the test executable into the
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
        let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
        assert!(library.is_file(), "no library at {}", library.display());
        std::fs::create_dir_all(bin).unwrap();
        let script = format!(
            "#!/bin/sh\n\
             T=target\n\
             while [ $# -gt 0 ]; do\n\
             \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
             \x20 shift\n\
             done\n\
             mkdir -p \"$T/release\"\n\
             N=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\n\
             cp '{lib}' \"$T/release/lib$N.{ext}\" || exit 1\n\
             exit 0\n",
            lib = library.display()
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

    /// The stdout, the stderr and the exit code of `stapel lint ABC-1` for the fixture of AC-1 (the files
    /// `t.rs` and `u.rs` of the tests of the package `crates/stapel-cli` reach `src/b.rs` and hold a test
    /// `first` each, so the Plan names that exist), with the Plan naming `t::first` and, when `name_both`,
    /// `u::first` too.
    fn run(name_both: bool) -> (String, String, i32) {
        let repo = stapel_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let dir = repo.path();
        write(
            dir,
            "crates/stapel-cli/Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(dir, "crates/stapel-cli/src/lib.rs", "pub mod a;\npub mod b;\n");
        write(dir, "crates/stapel-cli/src/a.rs", "use crate::b;\n");
        write(dir, "crates/stapel-cli/src/b.rs", "pub fn f() {}\n");
        write(
            dir,
            "crates/stapel-cli/tests/t.rs",
            "use demo::b::f;\n\n#[test]\nfn first() {}\n",
        );
        write(
            dir,
            "crates/stapel-cli/tests/u.rs",
            "use demo::b::f;\n\n#[test]\nfn first() {}\n",
        );
        git_in(dir, &["config", "user.email", "test-user.invalid"]);
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        stapel(dir).args(["new", "First"]).assert().success();
        let wt = dir.join(".claude/worktrees/ABC-1");
        set_section(
            &wt,
            "ABC-1",
            "Spec",
            "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
             | AC-1 | first criterion | `t::first` |\n\n**Guarantees**\n\n- A widget stays whole.",
        );
        let plan = if name_both {
            "1. The first step (AC-1; tests `t::first`, `u::first`): the change."
        } else {
            "1. The first step (AC-1; test `t::first`): the change."
        };
        set_section(&wt, "ABC-1", "Plan", plan);
        write(
            &wt,
            "crates/stapel-cli/src/b.rs",
            "pub fn f() {}\npub fn g() {}\n",
        );
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        let out = stapel(&wt)
            .args(["lint", "ABC-1"])
            .env("HOME", &home)
            .output()
            .unwrap();
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
            out.status.code().unwrap(),
        )
    }

    // Both test files named, the radius working: the stdout is the clean line, no warning.
    let clean = "spec: docs/spec: clean, 0 capabilities, 0 requirements\nlint: ABC-1 clean\n";
    let (out, err, code) = run(true);
    assert_eq!(out, clean, "{err}");
    assert_eq!(code, 0, "{err}");
    assert!(!err.contains("stapel: lint: "), "{err}");

    // `tests/u.rs` unnamed: the same stdout and exit code, the warnings on stderr only.
    let (out, err, code) = run(false);
    assert_eq!(out, clean, "{err}");
    assert_eq!(code, 0, "{err}");
    let warnings: Vec<&str> = err.lines().filter(|l| l.starts_with("stapel: lint: ")).collect();
    assert_eq!(
        warnings,
        [
            "stapel: lint: not named by a Plan step: 1 of 2 test lines",
            "stapel: lint: test crates/stapel-cli/tests/u.rs",
        ],
        "{err}"
    );
}
