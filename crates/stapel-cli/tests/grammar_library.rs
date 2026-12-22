//! STP-77 AC-1 to AC-4: the Lookup of a grammar Library in both cargo layouts.

use stapel_testkit::library_for;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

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
