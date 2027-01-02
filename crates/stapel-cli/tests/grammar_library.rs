//! STP-77 AC-1 to AC-4: the Lookup of a grammar Library in both cargo layouts.

use stapel_testkit::library_for;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

stapel_testkit::drop_git_variables!();

const RUST: &str = "stapel-grammar-rust";
const TS: &str = "stapel-grammar-typescript";

fn file_name(package: &str) -> String {
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    format!("lib{}.{ext}", package.replace('-', "_"))
}

fn touch(path: &Path, time: SystemTime) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "x").unwrap();
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(time)
        .unwrap();
}

fn at(base: SystemTime, secs: i64) -> SystemTime {
    if secs >= 0 {
        base + Duration::from_secs(secs as u64)
    } else {
        base - Duration::from_secs((-secs) as u64)
    }
}

/// The test executable of the New layout: `build/stapel-cli/<hash>/out/<exe>`.
fn new_exe(build: &Path, time: SystemTime) -> PathBuf {
    let exe = build.join("stapel-cli/aaaa/out/grammar_library-1234");
    touch(&exe, time);
    exe
}

fn new_lib(build: &Path, package: &str, hash: &str, time: SystemTime) -> PathBuf {
    let lib = build.join(package).join(hash).join("out").join(file_name(package));
    touch(&lib, time);
    lib
}

#[test]
fn old_layout() {
    let dir = tempfile::tempdir().unwrap();
    let debug = dir.path().join("debug");
    let base = SystemTime::now();
    let exe = debug.join("deps/grammar_library-1234");
    touch(&exe, base);
    // The Library beside the executable is older than a Library in `build/`.
    let beside = debug.join("deps").join(file_name(RUST));
    touch(&beside, at(base, -100));
    new_lib(&debug.join("build"), RUST, "bbbb", at(base, -1));
    let beside_ts = debug.join("deps").join(file_name(TS));
    touch(&beside_ts, at(base, 500));
    assert_eq!(library_for(&exe, RUST).unwrap(), beside);
    // No time is compared: a Library newer than the executable is taken.
    assert_eq!(library_for(&exe, TS).unwrap(), beside_ts);
}

#[test]
fn new_layout() {
    let dir = tempfile::tempdir().unwrap();
    let debug = dir.path().join("debug");
    let build = debug.join("build");
    let base = SystemTime::now();
    let exe = new_exe(&build, base);
    let rust = new_lib(&build, RUST, "bbbb", at(base, -10));
    let ts = new_lib(&build, TS, "cccc", at(base, -10));
    // An old `deps` folder holds Libraries of the same names.
    touch(&debug.join("deps").join(file_name(RUST)), at(base, -5));
    touch(&debug.join("deps").join(file_name(TS)), at(base, -5));
    // A hash folder with only a fingerprint is passed over, also when it is newer.
    touch(
        &build.join(RUST).join("dddd/out/fingerprint"),
        at(base, -1),
    );
    assert_eq!(library_for(&exe, RUST).unwrap(), rust);
    assert_eq!(library_for(&exe, TS).unwrap(), ts);
}

#[test]
fn newest_before_the_test() {
    let dir = tempfile::tempdir().unwrap();
    let build = dir.path().join("debug/build");
    let base = SystemTime::now();
    let exe = new_exe(&build, base);
    new_lib(&build, RUST, "h1", at(base, -100));
    let newest = new_lib(&build, RUST, "h2", at(base, -10));
    new_lib(&build, RUST, "h3", at(base, 10));
    new_lib(&build, RUST, "h4", at(base, 100));
    assert_eq!(library_for(&exe, RUST).unwrap(), newest);
    // The same time as the test is taken.
    let same = new_lib(&build, RUST, "h5", base);
    assert_eq!(library_for(&exe, RUST).unwrap(), same);
}

#[test]
fn no_library() {
    let base = SystemTime::now();
    // Old layout, none.
    let dir = tempfile::tempdir().unwrap();
    let deps = dir.path().join("debug/deps");
    let exe = deps.join("grammar_library-1234");
    touch(&exe, base);
    let err = library_for(&exe, RUST).unwrap_err();
    assert!(err.contains(RUST), "{err}");
    assert!(err.contains(&deps.display().to_string()), "{err}");
    // New layout, none.
    let dir = tempfile::tempdir().unwrap();
    let build = dir.path().join("debug/build");
    let exe = new_exe(&build, base);
    let err = library_for(&exe, TS).unwrap_err();
    assert!(err.contains(TS), "{err}");
    assert!(err.contains(&build.display().to_string()), "{err}");
    // New layout, only a newer one.
    new_lib(&build, TS, "h1", at(base, 10));
    let err = library_for(&exe, TS).unwrap_err();
    assert!(err.contains(TS), "{err}");
    assert!(err.contains(&build.display().to_string()), "{err}");
    // An executable in another folder.
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("elsewhere/test-1234");
    touch(&exe, base);
    touch(&dir.path().join("elsewhere").join(file_name(RUST)), base);
    let err = library_for(&exe, RUST).unwrap_err();
    assert!(err.contains(RUST), "{err}");
    // Another package name.
    let err = library_for(&exe, "other-package").unwrap_err();
    assert!(err.contains("other-package"), "{err}");
}

#[test]
fn fake_cargo_copies_the_named_library() {
    let scratch = tempfile::tempdir().unwrap();
    let bin = scratch.path().join("bin");
    let path = stapel_testkit::fake_cargo_path(&bin);
    assert!(path.starts_with(&format!("{}:", bin.display())), "{path}");
    let run = |name: &str, args: &[&str], dir: &Path| {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n\n[dependencies]\nname = \"x\"\n"),
        )
        .unwrap();
        std::process::Command::new("cargo")
            .args(args)
            .current_dir(dir)
            .env("PATH", &path)
            .status()
            .unwrap()
    };
    for package in [RUST, TS] {
        // No `--target-dir`: the copy goes to `target/release`.
        let dir = scratch.path().join(format!("a-{package}"));
        assert!(run(package, &["build", "--release"], &dir).success());
        assert!(dir.join("target/release").join(file_name(package)).is_file());
        // With `--target-dir`.
        let dir = scratch.path().join(format!("b-{package}"));
        let target = scratch.path().join(format!("t-{package}"));
        let status = run(
            package,
            &["build", "--release", "--target-dir", target.to_str().unwrap()],
            &dir,
        );
        assert!(status.success());
        assert!(target.join("release").join(file_name(package)).is_file());
        assert!(!dir.join("target").exists());
    }
    // Another name: exit 1 and nothing copied.
    let dir = scratch.path().join("c");
    let status = run("other-package", &["build", "--release"], &dir);
    assert_eq!(status.code(), Some(1));
    assert!(!dir.join("target").exists());
}

#[test]
fn one_lookup() {
    // The searched words are built here, so that this file does not hold them.
    let words = [
        format!("current_{}", "exe"),
        format!("fn fake_cargo{}", "_path"),
    ];
    fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                rs_files(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    for entry in std::fs::read_dir(crates).unwrap().flatten() {
        let tests = entry.path().join("tests");
        if tests.is_dir() {
            rs_files(&tests, &mut files);
        }
    }
    assert!(!files.is_empty());
    let mut bad: Vec<String> = files
        .iter()
        .filter(|f| {
            let text = std::fs::read_to_string(f).unwrap();
            words.iter().any(|w| text.contains(w.as_str()))
        })
        .map(|f| f.display().to_string())
        .collect();
    bad.sort();
    assert!(bad.is_empty(), "lookup of their own in {} files: {bad:#?}", bad.len());
}
