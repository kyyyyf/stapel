//! STP-44: `stapel grammar build`. A fake `cargo` first on `PATH` writes a library and copies what it
//! finds; no test runs a real nested cargo build (STP-4).

mod common;

use common::{git_repo, stapel};
use sha2::{Digest, Sha256};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// The version of the crate `name` in the lock file `text`.
fn locked_version(text: &str, name: &str) -> String {
    let lock: toml::Table = text.parse().unwrap();
    let packages = lock["package"].as_array().unwrap();
    packages
        .iter()
        .find(|p| p["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("no {name} in the lock"))["version"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn builds_into_the_common_folder() {
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let bin = scratch.path().join("bin");
    let ctl = scratch.path().join("ctl");
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&ctl).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    // The fake cargo: logs its arguments and folder, copies the manifest and the lock file it finds,
    // copies the holder lines of the cargo lock, then writes a library where cargo would. The library is
    // the one the crate of the manifest names (STP-52): the Rust bytes are `fake library bytes`.
    let script = format!(
        "#!/bin/sh\n\
         D='{ctl}'\n\
         L=$(sed -n 's/^name = \"\\(.*\\)\"$/\\1/p' Cargo.toml | head -n 1 | tr - _)\n\
         BYTES='fake library bytes'\n\
         if [ \"$L\" = stapel_grammar_typescript ]; then BYTES='fake typescript bytes'; fi\n\
         echo \"$*\" >> \"$D/args\"\n\
         pwd >> \"$D/pwd\"\n\
         cp Cargo.toml \"$D/manifest-$L\"\n\
         cp Cargo.lock \"$D/lock-$L\"\n\
         if [ -f src/lib.rs ]; then echo yes > \"$D/has_lib-$L\"; fi\n\
         cat \"$HOME\"/.cache/stapel/cargo*.lock > \"$D/holders-$L\" 2>/dev/null\n\
         T=target\n\
         while [ $# -gt 0 ]; do\n\
         \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
         \x20 shift\n\
         done\n\
         mkdir -p \"$T/release\"\n\
         printf '%s' \"$BYTES\" > \"$T/release/lib$L.{ext}\"\n\
         exit 0\n",
        ctl = ctl.display()
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());

    let run = || {
        stapel(repo.path())
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            // The tests run under `stapel cargo`, which sets the mark; the build must take a slot.
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
    };
    let out = run().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();

    let pinned = locked_version(
        &std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock"))
            .unwrap(),
        "tree-sitter-rust",
    );
    let digest = Sha256::digest(b"fake library bytes");
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let name = format!("rust-{}.{ext}", &hex[..16]);
    let grammars = repo.path().join(".git/stapel/grammars");
    let folder = grammars.join(env!("CARGO_PKG_VERSION"));
    let library = folder.join(&name);

    // Two lines print, `rust` then `typescript`; the first names the pinned version and the library path.
    assert_eq!(stdout.lines().count(), 2, "stdout {stdout:?}");
    assert!(
        stdout
            .lines()
            .nth(1)
            .unwrap()
            .starts_with("built: typescript "),
        "stdout {stdout:?}"
    );
    let line = stdout.lines().next().unwrap();
    let prefix = format!("built: rust {pinned} ");
    let printed = line
        .strip_prefix(&prefix)
        .unwrap_or_else(|| panic!("line {line:?}"));
    assert_eq!(
        PathBuf::from(printed).canonicalize().unwrap(),
        library.canonicalize().unwrap()
    );
    assert_eq!(std::fs::read(&library).unwrap(), b"fake library bytes");

    // The record names the version, the file and the hash.
    let record_name = format!("rust-{pinned}.json");
    let record = std::fs::read_to_string(folder.join(&record_name)).unwrap();
    assert!(record.contains(&pinned), "record {record}");
    assert!(record.contains(&name), "record {record}");
    assert!(record.contains(&hex), "record {record}");

    // The grammar folder holds the libraries and the records, nothing else; no build folder is left.
    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let ts_digest = Sha256::digest(b"fake typescript bytes");
    let ts_hex: String = ts_digest.iter().map(|b| format!("{b:02x}")).collect();
    let mut want = vec![
        name.clone(),
        record_name.clone(),
        format!("typescript-{}.{ext}", &ts_hex[..16]),
        "typescript-0.23.2.json".to_string(),
    ];
    want.sort();
    assert_eq!(names, want);
    let others: Vec<String> = std::fs::read_dir(&grammars)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(others, [env!("CARGO_PKG_VERSION")], "no build folder is left");

    // What cargo saw.
    let args = std::fs::read_to_string(ctl.join("args")).unwrap();
    assert!(
        args.starts_with("build --release --locked"),
        "cargo arguments {args:?}"
    );
    let built_in = std::fs::read_to_string(ctl.join("pwd")).unwrap();
    assert!(
        built_in.contains("/stapel/grammars/build-"),
        "build folder {built_in:?}"
    );
    assert!(ctl.join("has_lib-stapel_grammar_rust").exists(), "src/lib.rs is written");
    let manifest = std::fs::read_to_string(ctl.join("manifest-stapel_grammar_rust")).unwrap();
    assert!(
        manifest.lines().any(|l| l.trim() == "[workspace]"),
        "manifest {manifest}"
    );
    assert!(!manifest.contains(".workspace = true"), "manifest {manifest}");
    let lock = std::fs::read(ctl.join("lock-stapel_grammar_rust")).unwrap();
    let wrapper_lock = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../stapel-grammar-rust/grammar.lock"),
    )
    .unwrap();
    assert_eq!(lock, wrapper_lock, "grammar.lock is the Cargo.lock");
    let holders = std::fs::read_to_string(ctl.join("holders-stapel_grammar_rust")).unwrap();
    assert!(!holders.trim().is_empty(), "a slot of the cargo lock is held");

    // A second build of the same bytes keeps the library file.
    let inode = std::fs::metadata(&library).unwrap().ino();
    run().success();
    assert_eq!(std::fs::metadata(&library).unwrap().ino(), inode);
    assert_eq!(std::fs::read(&library).unwrap(), b"fake library bytes");
}

#[test]
fn record_keyed_by_pin() {
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let bin = scratch.path().join("bin");
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    let script = format!(
        "#!/bin/sh\n\
         L=$(sed -n 's/^name = \"\\(.*\\)\"$/\\1/p' Cargo.toml | head -n 1 | tr - _)\n\
         T=target\n\
         while [ $# -gt 0 ]; do\n\
         \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
         \x20 shift\n\
         done\n\
         mkdir -p \"$T/release\"\n\
         printf 'fake library bytes' > \"$T/release/lib$L.{ext}\"\n\
         exit 0\n"
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let workspace_lock =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock"))
            .unwrap();
    let pinned = locked_version(&workspace_lock, "tree-sitter-rust");
    let ts_pinned = locked_version(&workspace_lock, "tree-sitter-typescript");

    // Records of other versions are in the folder before the build.
    let folder = repo
        .path()
        .join(".git/stapel/grammars")
        .join(env!("CARGO_PKG_VERSION"));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("rust.json"), b"old record\n").unwrap();
    std::fs::write(folder.join("rust-0.0.1.json"), b"{\"version\":\"0.0.1\"}\n").unwrap();

    stapel(repo.path())
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let record = folder.join(format!("rust-{pinned}.json"));
    let text = std::fs::read_to_string(&record).unwrap();
    assert!(text.contains(&pinned), "record {text}");
    let ts_text =
        std::fs::read_to_string(folder.join(format!("typescript-{ts_pinned}.json"))).unwrap();
    assert!(ts_text.contains(&ts_pinned), "record {ts_text}");
    assert_eq!(std::fs::read(folder.join("rust.json")).unwrap(), b"old record\n");
    assert_eq!(
        std::fs::read(folder.join("rust-0.0.1.json")).unwrap(),
        b"{\"version\":\"0.0.1\"}\n"
    );

    // A folder with only a record of another version: a query prints the missing line.
    let other = git_repo();
    std::fs::write(other.path().join("a.rs"), "fn a() {}\n").unwrap();
    let only = other
        .path()
        .join(".git/stapel/grammars")
        .join(env!("CARGO_PKG_VERSION"));
    std::fs::create_dir_all(&only).unwrap();
    std::fs::copy(folder.join(format!("rust-{pinned}.json")), only.join("rust-0.0.1.json")).unwrap();
    for entry in std::fs::read_dir(&folder).unwrap() {
        let p = entry.unwrap().path();
        if p.extension().is_some_and(|e| e == ext) {
            std::fs::copy(&p, only.join(p.file_name().unwrap())).unwrap();
        }
    }
    let out = stapel(other.path())
        .args(["q", "symbol", "a"])
        .env("HOME", &home)
        .assert()
        .code(2);
    let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(
        err.contains("stapel: no grammar library for rust: run stapel grammar build"),
        "stderr: {err}"
    );
}

#[test]
fn a_failed_build_leaves_the_folder() {
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let bin = scratch.path().join("bin");
    let ctl = scratch.path().join("ctl");
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&ctl).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    // The fake cargo reads its mode from a file: `ok` writes a library whose bytes are the mode
    // file's second line, `fail` prints and exits 1, `empty` exits 0 and writes no library.
    let script = format!(
        "#!/bin/sh\n\
         D='{ctl}'\n\
         L=$(sed -n 's/^name = \"\\(.*\\)\"$/\\1/p' Cargo.toml | head -n 1 | tr - _)\n\
         MODE=$(head -n 1 \"$D/mode\")\n\
         BYTES=$(tail -n 1 \"$D/mode\")\n\
         T=target\n\
         while [ $# -gt 0 ]; do\n\
         \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
         \x20 shift\n\
         done\n\
         if [ \"$MODE\" = fail ]; then echo 'fake cargo exploded'; echo 'fake cargo stderr' >&2; exit 1; fi\n\
         if [ \"$MODE\" = empty ]; then exit 0; fi\n\
         mkdir -p \"$T/release\"\n\
         printf '%s' \"$BYTES\" > \"$T/release/lib$L.{ext}\"\n\
         exit 0\n",
        ctl = ctl.display()
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let run = || {
        stapel(repo.path())
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
    };
    let grammars = repo.path().join(".git/stapel/grammars");
    let folder = grammars.join(env!("CARGO_PKG_VERSION"));
    let snapshot = |dir: &Path| -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                (
                    e.file_name().to_string_lossy().into_owned(),
                    std::fs::read(e.path()).unwrap(),
                )
            })
            .collect();
        files.sort();
        files
    };

    // An earlier build gives a library and a record.
    std::fs::write(ctl.join("mode"), "ok\nearlier bytes").unwrap();
    run().success();
    let before = snapshot(&folder);
    assert_eq!(before.len(), 4, "a library and a record for each of two languages");

    for mode in ["fail", "empty"] {
        std::fs::write(ctl.join("mode"), format!("{mode}\nlater bytes")).unwrap();
        let out = run().code(1);
        let stdout = String::from_utf8_lossy(&out.get_output().stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).into_owned();
        let all = format!("{stdout}{stderr}");
        assert!(
            all.contains("stapel: grammar build failed for rust"),
            "{mode}: {all}"
        );
        assert!(
            all.contains("stapel: grammar build failed for typescript"),
            "{mode}: {all}"
        );
        if mode == "fail" {
            assert!(all.contains("fake cargo exploded"), "{mode}: {all}");
            assert!(all.contains("fake cargo stderr"), "{mode}: {all}");
        }
        assert_eq!(snapshot(&folder), before, "{mode}: the folder is unchanged");
        let others: Vec<String> = std::fs::read_dir(&grammars)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            others,
            [env!("CARGO_PKG_VERSION")],
            "{mode}: no build folder is left"
        );
    }
}

#[test]
fn blocked_grammar_folder() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::process::Command::new("id").arg("-u").output().unwrap();
    if String::from_utf8_lossy(&root.stdout).trim() == "0" {
        return;
    }
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let scratch = tempfile::tempdir().unwrap();
    let bin = scratch.path().join("bin");
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    let script = format!(
        "#!/bin/sh\n\
         T=target\n\
         while [ $# -gt 0 ]; do\n\
         \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
         \x20 shift\n\
         done\n\
         mkdir -p \"$T/release\"\n\
         printf 'fake library bytes' > \"$T/release/libstapel_grammar_rust.{ext}\"\n\
         exit 0\n"
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let pinned = locked_version(
        &std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock"))
            .unwrap(),
        "tree-sitter-rust",
    );
    let hint = "; run stapel grammar build outside the sandbox (! stapel grammar build)";
    let run = |repo: &Path| {
        let out = stapel(repo)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(1);
        String::from_utf8_lossy(&out.get_output().stderr).into_owned()
    };
    let no_build_folder = |grammars: &Path| {
        for entry in std::fs::read_dir(grammars).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            assert!(!name.starts_with("build-"), "a build folder is left: {name}");
        }
    };
    let line_with = |err: &str, start: &str| -> String {
        let line = err
            .lines()
            .find(|l| l.starts_with(start))
            .unwrap_or_else(|| panic!("no line starting {start:?} in {err:?}"));
        assert!(line.ends_with(hint), "line {line:?}");
        line.to_string()
    };

    // The grammar folder cannot be written: the build folder cannot be made.
    let repo = git_repo();
    let top = repo.path().canonicalize().unwrap();
    let grammars = top.join(".git/stapel/grammars");
    std::fs::create_dir_all(&grammars).unwrap();
    std::fs::set_permissions(&grammars, std::fs::Permissions::from_mode(0o555)).unwrap();
    let err = run(&top);
    std::fs::set_permissions(&grammars, std::fs::Permissions::from_mode(0o755)).unwrap();
    line_with(&err, &format!("stapel: cannot make {}/", grammars.display()));
    no_build_folder(&grammars);

    // The version folder cannot be written: the library cannot be written.
    let repo = git_repo();
    let top = repo.path().canonicalize().unwrap();
    let grammars = top.join(".git/stapel/grammars");
    let folder = grammars.join(env!("CARGO_PKG_VERSION"));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
    let err = run(&top);
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    line_with(&err, &format!("stapel: cannot write {}/", folder.display()));
    no_build_folder(&grammars);

    // The record path is a folder: the record cannot be replaced.
    let repo = git_repo();
    let top = repo.path().canonicalize().unwrap();
    let grammars = top.join(".git/stapel/grammars");
    let folder = grammars.join(env!("CARGO_PKG_VERSION"));
    let record = folder.join(format!("rust-{pinned}.json"));
    std::fs::create_dir_all(&record).unwrap();
    let err = run(&top);
    line_with(&err, &format!("stapel: cannot replace {}:", record.display()));
    no_build_folder(&grammars);

    // A write failure of `stapel index` keeps its message with no hint.
    let repo = git_repo();
    let top = repo.path().canonicalize().unwrap();
    std::fs::write(top.join("a.rs"), "fn a() {}\n").unwrap();
    let index = top.join(".stapel/index");
    std::fs::create_dir_all(&index).unwrap();
    std::fs::set_permissions(&index, std::fs::Permissions::from_mode(0o555)).unwrap();
    let out = stapel(&top).arg("index").env("HOME", &home).output().unwrap();
    std::fs::set_permissions(&index, std::fs::Permissions::from_mode(0o755)).unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        err.contains("cannot write") && !err.contains("outside the sandbox"),
        "stderr: {err}"
    );
}

#[test]
fn wrapper_lock_matches_the_workspace() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workspace = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
    let wrapper =
        std::fs::read_to_string(root.join("crates/stapel-grammar-rust/grammar.lock")).unwrap();
    for name in ["tree-sitter-rust", "tree-sitter"] {
        assert_eq!(
            locked_version(&wrapper, name),
            locked_version(&workspace, name),
            "{name}"
        );
    }
}

#[test]
fn standalone_manifest_matches_the_member() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../stapel-grammar-rust");
    let read = |name: &str| -> toml::Table {
        std::fs::read_to_string(dir.join(name))
            .unwrap()
            .parse()
            .unwrap()
    };
    let member = read("Cargo.toml");
    let standalone = read("standalone.toml");

    let mut expected = member["dependencies"].as_table().unwrap().clone();
    let mut got = standalone["dependencies"].as_table().unwrap().clone();
    assert!(
        got.remove("tree-sitter").is_some(),
        "the standalone manifest names tree-sitter"
    );
    // The member may name tree-sitter too; the standalone one always does.
    expected.remove("tree-sitter");
    assert_eq!(got, expected, "the same dependencies besides tree-sitter");

    let types: Vec<&str> = standalone["lib"]["crate-type"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap())
        .collect();
    assert_eq!(types, ["cdylib"]);

    let workspace = standalone["workspace"].as_table().expect("a [workspace]");
    assert!(workspace.is_empty(), "the [workspace] table is empty");
}

#[test]
fn builds_both_libraries() {
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let repo = git_repo();
    let scratch = tempfile::tempdir().unwrap();
    let bin = scratch.path().join("bin");
    let ctl = scratch.path().join("ctl");
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&ctl).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    // The fake cargo notes the crate it builds, in order, copies what it finds and the holder lines of
    // the cargo lock, and writes the library of that crate where cargo would.
    let script = format!(
        "#!/bin/sh\n\
         D='{ctl}'\n\
         L=$(sed -n 's/^name = \"\\(.*\\)\"$/\\1/p' Cargo.toml | head -n 1 | tr - _)\n\
         echo \"$L\" >> \"$D/order\"\n\
         cp Cargo.toml \"$D/manifest-$L\"\n\
         cp Cargo.lock \"$D/lock-$L\"\n\
         cp src/lib.rs \"$D/lib-$L\"\n\
         cat \"$HOME\"/.cache/stapel/cargo*.lock > \"$D/holders-$L\" 2>/dev/null\n\
         T=target\n\
         while [ $# -gt 0 ]; do\n\
         \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
         \x20 shift\n\
         done\n\
         mkdir -p \"$T/release\"\n\
         printf 'bytes of %s' \"$L\" > \"$T/release/lib$L.{ext}\"\n\
         exit 0\n",
        ctl = ctl.display()
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let out = stapel(repo.path())
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();

    let workspace =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock"))
            .unwrap();
    let folder = repo
        .path()
        .join(".git/stapel/grammars")
        .join(env!("CARGO_PKG_VERSION"));
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 2, "stdout {stdout:?}");
    for (line, (library, crate_name, grammar)) in lines.iter().zip([
        ("rust", "stapel_grammar_rust", "tree-sitter-rust"),
        ("typescript", "stapel_grammar_typescript", "tree-sitter-typescript"),
    ]) {
        let pinned = locked_version(&workspace, grammar);
        let bytes = format!("bytes of {crate_name}");
        let hex: String = Sha256::digest(bytes.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let name = format!("{library}-{}.{ext}", &hex[..16]);
        let prefix = format!("built: {library} {pinned} ");
        let printed = line
            .strip_prefix(&prefix)
            .unwrap_or_else(|| panic!("line {line:?}, want {prefix:?}"));
        assert_eq!(
            PathBuf::from(printed).canonicalize().unwrap(),
            folder.join(&name).canonicalize().unwrap()
        );
        assert_eq!(std::fs::read(folder.join(&name)).unwrap(), bytes.as_bytes());
        let record = std::fs::read_to_string(folder.join(format!("{library}-{pinned}.json"))).unwrap();
        assert!(record.contains(&pinned), "record {record}");
        assert!(record.contains(&name), "record {record}");
        assert!(record.contains(&hex), "record {record}");

        // The build saw the built-in files of its library, and held a slot of the cargo lock.
        let crate_dir = format!("../{}", crate_name.replace('_', "-"));
        let built_in = |file: &str| {
            std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(&crate_dir).join(file)).unwrap()
        };
        assert_eq!(
            std::fs::read(ctl.join(format!("lock-{crate_name}"))).unwrap(),
            built_in("grammar.lock"),
            "{library}: grammar.lock is the Cargo.lock"
        );
        assert_eq!(
            std::fs::read(ctl.join(format!("manifest-{crate_name}"))).unwrap(),
            built_in("standalone.toml"),
            "{library}: standalone.toml is the Cargo.toml"
        );
        assert_eq!(
            std::fs::read(ctl.join(format!("lib-{crate_name}"))).unwrap(),
            built_in("src/lib.rs"),
            "{library}: the wrapper source"
        );
        let holders = std::fs::read_to_string(ctl.join(format!("holders-{crate_name}"))).unwrap();
        assert!(!holders.trim().is_empty(), "{library}: a slot is held");
    }

    // One cargo run for each library, in the order of the libraries.
    let order = std::fs::read_to_string(ctl.join("order")).unwrap();
    assert_eq!(
        order.lines().collect::<Vec<_>>(),
        ["stapel_grammar_rust", "stapel_grammar_typescript"]
    );
    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names.len(), 4, "two libraries and two records: {names:?}");
    let others: Vec<String> = std::fs::read_dir(repo.path().join(".git/stapel/grammars"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(others, [env!("CARGO_PKG_VERSION")], "no build folder is left");
}

#[test]
fn typescript_lock_matches_the_workspace() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workspace = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
    let wrapper =
        std::fs::read_to_string(root.join("crates/stapel-grammar-typescript/grammar.lock")).unwrap();
    for name in ["tree-sitter-typescript", "tree-sitter", "tree-sitter-language"] {
        assert_eq!(
            locked_version(&wrapper, name),
            locked_version(&workspace, name),
            "{name}"
        );
    }
}

#[test]
fn one_build_fails() {
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let scratch = tempfile::tempdir().unwrap();
    let bin = scratch.path().join("bin");
    let ctl = scratch.path().join("ctl");
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&ctl).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    // The fake cargo fails for the crate that a file `fail-<crate>` names, and builds the other.
    let script = format!(
        "#!/bin/sh\n\
         D='{ctl}'\n\
         L=$(sed -n 's/^name = \"\\(.*\\)\"$/\\1/p' Cargo.toml | head -n 1 | tr - _)\n\
         T=target\n\
         while [ $# -gt 0 ]; do\n\
         \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
         \x20 shift\n\
         done\n\
         if [ -f \"$D/fail-$L\" ]; then echo \"fake cargo exploded for $L\"; echo \"fake cargo stderr for $L\" >&2; exit 1; fi\n\
         mkdir -p \"$T/release\"\n\
         printf 'bytes of %s' \"$L\" > \"$T/release/lib$L.{ext}\"\n\
         exit 0\n",
        ctl = ctl.display()
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let workspace =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock"))
            .unwrap();
    let versions = [
        ("rust", "stapel_grammar_rust", locked_version(&workspace, "tree-sitter-rust")),
        (
            "typescript",
            "stapel_grammar_typescript",
            locked_version(&workspace, "tree-sitter-typescript"),
        ),
    ];

    // The failing libraries of each case: `typescript` only, `rust` only, both.
    for failing in [vec![1], vec![0], vec![0, 1]] {
        let repo = git_repo();
        for entry in std::fs::read_dir(&ctl).unwrap() {
            std::fs::remove_file(entry.unwrap().path()).unwrap();
        }
        for &i in &failing {
            std::fs::write(ctl.join(format!("fail-{}", versions[i].1)), b"").unwrap();
        }
        let out = stapel(repo.path())
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .code(1);
        let stdout = String::from_utf8_lossy(&out.get_output().stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).into_owned();
        let all = format!("{stdout}{stderr}");
        let folder = repo
            .path()
            .join(".git/stapel/grammars")
            .join(env!("CARGO_PKG_VERSION"));
        let mut last = 0;
        for (i, (library, crate_name, pinned)) in versions.iter().enumerate() {
            let record = folder.join(format!("{library}-{pinned}.json"));
            let built = stdout.contains(&format!("built: {library} {pinned} "));
            if failing.contains(&i) {
                let line = format!("stapel: grammar build failed for {library}");
                let at = stderr
                    .find(&line)
                    .unwrap_or_else(|| panic!("{failing:?}: no {line:?} in {stderr:?}"));
                assert!(at >= last, "{failing:?}: the lines are in library order: {stderr:?}");
                last = at;
                assert!(
                    all.contains(&format!("fake cargo exploded for {crate_name}")),
                    "{failing:?}: {all}"
                );
                assert!(
                    all.contains(&format!("fake cargo stderr for {crate_name}")),
                    "{failing:?}: {all}"
                );
                assert!(!built && !record.exists(), "{failing:?}: {library} is not built");
            } else {
                assert!(built, "{failing:?}: no built line for {library}: {stdout:?}");
                assert!(record.exists(), "{failing:?}: no record for {library}");
                assert!(
                    !stderr.contains(&format!("failed for {library}")),
                    "{failing:?}: {stderr}"
                );
            }
        }
        let others: Vec<String> = std::fs::read_dir(repo.path().join(".git/stapel/grammars"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            others.iter().all(|n| n == env!("CARGO_PKG_VERSION")),
            "{failing:?}: no build folder is left: {others:?}"
        );
    }
}
