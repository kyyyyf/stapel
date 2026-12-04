//! STP-52: `stapel index` for three languages. The libraries come from the dev-dependencies
//! `stapel-grammar-rust` and `stapel-grammar-typescript`, which cargo builds next to the test
//! executables; a fake `cargo` on `PATH` copies the one the build names where `stapel grammar build`
//! looks, so no test runs a nested cargo build (STP-4).

mod common;

use common::{git_repo, stapel};
use std::path::Path;

/// A fake cargo in `bin` that copies the library cargo built next to the test executable for the crate
/// of the manifest it runs in; returns the `PATH` that has it first.
fn fake_cargo_path(bin: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let deps = std::env::current_exe()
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

/// A tree with `files`, both libraries built, and the output of `stapel index` in it.
fn index_of(files: &[(&str, &str)]) -> String {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let dir = repo.path();
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
    }
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let out = stapel(dir)
        .arg("index")
        .env("HOME", &home)
        .assert()
        .success();
    String::from_utf8(out.get_output().stdout.clone()).unwrap()
}

#[test]
fn counts_per_language() {
    let all = index_of(&[
        ("a.rs", "fn a() {}\n"),
        ("b.ts", "function f() {}\nclass C {}\n"),
        ("c.tsx", "function g() { return <div />; }\n"),
        ("d.js", "function h() {}\n"),
        ("e.py", "def e():\n    pass\n"),
    ]);
    assert_eq!(
        all,
        "rust: 1 files, 1 symbols\n\
         typescript: 1 files, 2 symbols\n\
         tsx: 2 files, 2 symbols\n\
         skipped: 1 files\n\
         syntax errors: 0 files\n"
    );

    let only_js = index_of(&[("d.js", "function h() {}\n")]);
    assert_eq!(
        only_js,
        "tsx: 1 files, 1 symbols\nskipped: 0 files\nsyntax errors: 0 files\n"
    );

    let only_ts = index_of(&[("b.ts", "function f() {}\nclass C {}\n")]);
    assert_eq!(
        only_ts,
        "typescript: 1 files, 2 symbols\nskipped: 0 files\nsyntax errors: 0 files\n"
    );
}

/// A tree with `files`, in a repository with a home folder; the libraries are not built yet.
fn tree(files: &[(&str, &str)]) -> (tempfile::TempDir, tempfile::TempDir) {
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(scratch.path().join("home")).unwrap();
    for (name, text) in files {
        std::fs::write(repo.path().join(name), text).unwrap();
    }
    (repo, scratch)
}

/// Builds both libraries of the tree and returns the grammar folder of this version.
fn build_both(repo: &Path, scratch: &Path) -> std::path::PathBuf {
    let path = fake_cargo_path(&scratch.join("bin"));
    stapel(repo)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", scratch.join("home"))
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    std::fs::read_dir(repo.join(".git/stapel/grammars"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path()
        .canonicalize()
        .unwrap()
}

/// The files of `folder` whose names start with `prefix`.
fn of_library(folder: &Path, prefix: &str) -> Vec<std::path::PathBuf> {
    std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(prefix)
        })
        .collect()
}

/// Runs `stapel args` in `dir`, expects `code`, returns `(stdout, stderr)`.
fn run(dir: &Path, home: &Path, args: &[&str], code: i32) -> (String, String) {
    let out = stapel(dir)
        .args(args)
        .env("HOME", home)
        .assert()
        .code(code);
    let out = out.get_output();
    (
        String::from_utf8(out.stdout.clone()).unwrap(),
        String::from_utf8(out.stderr.clone()).unwrap(),
    )
}

const RUST_A: &str = "fn a() {}\nfn c() { a(); }\n#[cfg(test)]\nmod tests {}\n";

#[test]
fn missing_library_stops_its_language() {
    let line = "stapel: no grammar library for typescript: run stapel grammar build";
    let rust_line = "stapel: no grammar library for rust: run stapel grammar build";
    let (repo, scratch) = tree(&[("a.rs", RUST_A), ("b.ts", "function f() {}\n")]);
    let dir = repo.path();
    let home = scratch.path().join("home");
    let folder = build_both(dir, scratch.path());
    for record in of_library(&folder, "typescript-") {
        if record.extension().is_some_and(|e| e == "json") {
            std::fs::remove_file(record).unwrap();
        }
    }

    // Every query answers for the Rust files, counts the TS file as skipped, names the library once.
    let (out, err) = run(dir, &home, &["index"], 2);
    assert_eq!(
        out,
        "rust: 1 files, 3 symbols\nskipped: 1 files\nsyntax errors: 0 files\n"
    );
    assert_eq!(err.matches(line).count(), 1, "stderr: {err}");
    let (out, err) = run(dir, &home, &["q", "symbol", "a"], 2);
    assert_eq!(out, "a.rs:1 fn a\n");
    assert_eq!(err.matches(line).count(), 1, "stderr: {err}");
    let (out, err) = run(dir, &home, &["q", "refs", "a"], 2);
    assert_eq!(out, "a.rs:2 fn c() { a(); }\n");
    assert_eq!(err.matches(line).count(), 1, "stderr: {err}");
    let (out, err) = run(dir, &home, &["q", "tests", "a.rs"], 2);
    assert_eq!(out, "unit a.rs:4\n");
    assert_eq!(err.matches(line).count(), 1, "stderr: {err}");
    let (out, err) = run(dir, &home, &["q", "impact", "a.rs"], 2);
    assert_eq!(out, "unit a.rs:4\n");
    assert_eq!(err.matches(line).count(), 1, "stderr: {err}");

    // A TS PATH gets no answer.
    for query in ["tests", "impact"] {
        let (out, err) = run(dir, &home, &["q", query, "b.ts"], 2);
        assert_eq!(out, "", "q {query}");
        assert_eq!(err.matches(line).count(), 1, "q {query}, stderr: {err}");
    }

    // No TS file in the tree: no line and exit 0.
    std::fs::remove_file(dir.join("b.ts")).unwrap();
    let (out, err) = run(dir, &home, &["index"], 0);
    assert_eq!(
        out,
        "rust: 1 files, 3 symbols\nskipped: 0 files\nsyntax errors: 0 files\n"
    );
    assert!(!err.contains("typescript"), "stderr: {err}");

    // Both libraries missing: one line for each, `rust` first.
    let (bare, bare_scratch) = tree(&[("a.rs", RUST_A), ("b.ts", "function f() {}\n")]);
    let (out, err) = run(
        bare.path(),
        &bare_scratch.path().join("home"),
        &["index"],
        2,
    );
    assert_eq!(out, "skipped: 2 files\nsyntax errors: 0 files\n");
    assert_eq!(err.matches(rust_line).count(), 1, "stderr: {err}");
    assert_eq!(err.matches(line).count(), 1, "stderr: {err}");
    assert!(
        err.find(rust_line).unwrap() < err.find(line).unwrap(),
        "stderr: {err}"
    );
}

#[test]
fn failed_library_empty_and_mixed() {
    let line = "stapel: no grammar library for typescript: run stapel grammar build";
    let (repo, scratch) = tree(&[
        ("a.rs", "fn a() {}\n"),
        ("b.ts", "function f() {}\n"),
    ]);
    let dir = repo.path();
    let home = scratch.path().join("home");
    let folder = build_both(dir, scratch.path());
    for record in of_library(&folder, "typescript-") {
        if record.extension().is_some_and(|e| e == "json") {
            std::fs::remove_file(record).unwrap();
        }
    }

    // A Rust file with no tests and no dependents: the empty line, then the library line, exit 2.
    let (out, err) = run(dir, &home, &["q", "tests", "a.rs"], 2);
    assert_eq!(out, "");
    assert!(
        err.contains(&format!("stapel: no tests of a.rs\n{line}\n")),
        "q tests, stderr: {err}"
    );
    let (out, err) = run(dir, &home, &["q", "impact", "a.rs"], 2);
    assert_eq!(out, "");
    assert!(
        err.contains(&format!("stapel: nothing depends on a.rs\n{line}\n")),
        "q impact, stderr: {err}"
    );

    // A mixed PATH set: the answer for the Rust file, none for the TS file, the library line, exit 2.
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::create_dir_all(dir.join("web")).unwrap();
    std::fs::write(
        dir.join("src/a.rs"),
        "fn a() {}\n#[cfg(test)]\nmod tests {}\n",
    )
    .unwrap();
    std::fs::write(dir.join("web/util.ts"), "export function u() {}\n").unwrap();
    let (out, err) = run(dir, &home, &["q", "impact", "src/a.rs", "web/util.ts"], 2);
    assert_eq!(out, "unit src/a.rs:3\n");
    assert_eq!(err.matches(line).count(), 1, "stderr: {err}");
}

#[test]
fn failed_library_paths() {
    let line = "stapel: no grammar library for typescript: run stapel grammar build";
    let (repo, scratch) = tree(&[("a.rs", "fn a() {}\n"), ("b.ts", "function f() {}\n")]);
    let dir = repo.path();
    let home = scratch.path().join("home");
    let folder = build_both(dir, scratch.path());
    for record in of_library(&folder, "typescript-") {
        if record.extension().is_some_and(|e| e == "json") {
            std::fs::remove_file(record).unwrap();
        }
    }
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::create_dir_all(dir.join("web")).unwrap();
    std::fs::write(dir.join("src/a.rs"), "fn a() {}\n").unwrap();
    std::fs::write(dir.join("web/util.ts"), "export function u() {}\n").unwrap();
    std::fs::write(dir.join("README.md"), "text\n").unwrap();

    // An empty mixed impact names only the PATH that got an answer.
    let (out, err) = run(dir, &home, &["q", "impact", "src/a.rs", "web/util.ts"], 2);
    assert_eq!(out, "");
    assert!(
        err.contains(&format!("stapel: nothing depends on src/a.rs\n{line}\n")),
        "stderr: {err}"
    );
    assert!(!err.contains("util.ts"), "stderr: {err}");

    // A PATH no adapter owns in a mixed set gets its not-indexed line, and the library line follows.
    let (out, err) = run(
        dir,
        &home,
        &["q", "impact", "src/a.rs", "web/util.ts", "README.md"],
        2,
    );
    assert_eq!(out, "");
    assert!(
        err.contains("not an indexed Rust file: README.md"),
        "stderr: {err}"
    );
    assert_eq!(err.matches(line).count(), 1, "stderr: {err}");
}

#[test]
fn failed_library_refusals() {
    let line = "stapel: no grammar library for typescript: run stapel grammar build";
    let (repo, scratch) = tree(&[("b.ts", "function f() {}\n")]);
    let dir = repo.path();
    let home = scratch.path().join("home");
    let folder = build_both(dir, scratch.path());
    for record in of_library(&folder, "typescript-") {
        if record.extension().is_some_and(|e| e == "json") {
            std::fs::remove_file(record).unwrap();
        }
    }
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/a.rs"), "fn a() {}\n").unwrap();
    std::fs::write(dir.join("README.md"), "text\n").unwrap();

    // Each refusal prints its own line, then the library line, and exits 2.
    let cases: [(&[&str], &str); 3] = [
        (&["src/nope.rs"], "not an indexed Rust file: src/nope.rs"),
        (&["README.md"], "not an indexed Rust file: README.md"),
        (
            &["src/a.rs", "README.md"],
            "not an indexed Rust file: README.md",
        ),
    ];
    for query in ["tests", "impact"] {
        for (paths, refusal) in cases {
            // `q tests` takes one PATH.
            if query == "tests" && paths.len() > 1 {
                continue;
            }
            let mut args = vec!["q", query];
            args.extend_from_slice(paths);
            let (_, err) = run(dir, &home, &args, 2);
            assert!(
                err.contains(&format!("{refusal}\n{line}\n")),
                "q {query} {paths:?}, stderr: {err}"
            );
            assert_eq!(err.matches(line).count(), 1, "q {query} {paths:?}: {err}");
        }
    }
}

#[test]
fn failed_library_json_and_order() {
    let line = "stapel: no grammar library for typescript: run stapel grammar build";
    let (repo, scratch) = tree(&[("b.ts", "function f() {}\n")]);
    let dir = repo.path();
    let home = scratch.path().join("home");
    let folder = build_both(dir, scratch.path());
    for record in of_library(&folder, "typescript-") {
        if record.extension().is_some_and(|e| e == "json") {
            std::fs::remove_file(record).unwrap();
        }
    }
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/a.rs"), "fn a() {}\n").unwrap();
    std::fs::write(dir.join("README.md"), "text\n").unwrap();

    // The first bad PATH is named, not a later unindexed one.
    let (out, err) = run(dir, &home, &["q", "impact", "README.md", "src/nope.rs"], 2);
    assert_eq!(out, "");
    assert!(
        err.contains(&format!("not an indexed Rust file: README.md\n{line}\n")),
        "stderr: {err}"
    );
    assert!(!err.contains("nope.rs"), "stderr: {err}");

    // With --json every refusal and empty answer prints `[]` on stdout and keeps its lines on stderr.
    let cases: [(&str, &[&str], String); 6] = [
        (
            "tests",
            &["src/nope.rs"],
            format!("not an indexed Rust file: src/nope.rs\n{line}\n"),
        ),
        (
            "tests",
            &["README.md"],
            format!("not an indexed Rust file: README.md\n{line}\n"),
        ),
        ("tests", &["b.ts"], format!("{line}\n")),
        (
            "tests",
            &["src/a.rs"],
            format!("no tests of src/a.rs\n{line}\n"),
        ),
        (
            "impact",
            &["src/a.rs", "README.md"],
            format!("not an indexed Rust file: README.md\n{line}\n"),
        ),
        (
            "impact",
            &["src/a.rs"],
            format!("nothing depends on src/a.rs\n{line}\n"),
        ),
    ];
    for (query, paths, expected) in cases {
        let mut args = vec!["q", query];
        args.extend_from_slice(paths);
        args.push("--json");
        let (out, err) = run(dir, &home, &args, 2);
        assert_eq!(out, "[]\n", "q {query} {paths:?}, stderr: {err}");
        assert!(err.contains(&expected), "q {query} {paths:?}, stderr: {err}");
    }
}

#[test]
fn refused_library_stops_its_language() {
    let (repo, scratch) = tree(&[
        ("a.rs", RUST_A),
        ("b.ts", "function f() {}\n"),
        ("c.tsx", "function g() { return <div />; }\n"),
    ]);
    let dir = repo.path();
    let home = scratch.path().join("home");
    let folder = build_both(dir, scratch.path());
    let libraries: Vec<_> = of_library(&folder, "libstapel_grammar_typescript")
        .into_iter()
        .chain(of_library(&folder, "typescript-"))
        .filter(|p| !p.extension().is_some_and(|e| e == "json"))
        .collect();
    assert_eq!(libraries.len(), 1, "{libraries:?}");
    let library = &libraries[0];
    let mut bytes = std::fs::read(library).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    std::fs::write(library, bytes).unwrap();

    let (out, err) = run(dir, &home, &["index"], 2);
    assert_eq!(
        out,
        "rust: 1 files, 3 symbols\nskipped: 2 files\nsyntax errors: 0 files\n"
    );
    let line = format!(
        "stapel: grammar library {} refused: content hash differs from its record; run stapel grammar build",
        library.display()
    );
    assert_eq!(err.matches(&line).count(), 1, "stderr: {err}");
    assert_eq!(err.matches("refused").count(), 1, "stderr: {err}");
    let (out, _) = run(dir, &home, &["q", "symbol", "a"], 2);
    assert_eq!(out, "a.rs:1 fn a\n");
}

#[test]
fn new_hash_reparses_its_language() {
    let (repo, scratch) = tree(&[
        ("a.rs", RUST_A),
        ("b.rs", "fn b() {}\n"),
        ("c.rs", "fn c2() {}\n"),
        ("d.ts", "function f() {}\n"),
        ("e.tsx", "function g() { return <div />; }\n"),
    ]);
    let dir = repo.path();
    let home = scratch.path().join("home");
    build_both(dir, scratch.path());
    let (_, err) = run(dir, &home, &["index"], 0);
    assert!(!err.contains("parsed"), "stderr: {err}");
    let stored = dir.join(".stapel/index/index.json");
    let fresh = std::fs::read_to_string(&stored).unwrap();
    let other = "0".repeat(64);

    // Each case changes the stored stamps, runs a query and counts the files parsed again.
    let cases: [(&str, &str, Option<&str>, &str); 5] = [
        ("libraries", "typescript", Some(&other), "2"),
        ("queries", "typescript", Some(&other), "2"),
        ("queries", "typescript", None, "2"),
        ("libraries", "rust", Some(&other), "3"),
        ("queries", "rust", Some(&other), "3"),
    ];
    for (group, language, value, count) in cases {
        let mut document: serde_json::Value = serde_json::from_str(&fresh).unwrap();
        match value {
            Some(v) => document[group][language] = serde_json::json!(v),
            None => {
                document[group].as_object_mut().unwrap().remove(language);
            }
        }
        std::fs::write(&stored, serde_json::to_string(&document).unwrap()).unwrap();
        let (out, err) = run(dir, &home, &["q", "symbol", "a"], 0);
        assert_eq!(out, "a.rs:1 fn a\n", "{group} {language}");
        assert!(
            err.contains(&format!("index: {count} parsed, 0 removed")),
            "{group} {language}, stderr: {err}"
        );
        // The query stored the index again: a second query parses nothing.
        let (_, err) = run(dir, &home, &["q", "symbol", "a"], 0);
        assert!(!err.contains("parsed"), "{group} {language}, stderr: {err}");
    }
}
