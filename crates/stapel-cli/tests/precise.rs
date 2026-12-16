//! STP-68: `stapel index --precise` and the stored SCIP indexes. The indexer of the tests is a shell
//! script in the temporary folder that copies a fixture to its `{output}` argument.

mod common;

use common::{git_repo, stapel};
use scip::types::{Document, Index, Occurrence};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn commit_all(dir: &Path, message: &str) {
    git(dir, &["config", "user.email", "test-user"]);
    git(dir, &["config", "user.name", "test-user"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

fn occ(line: i32, symbol: &str, roles: i32) -> Occurrence {
    let mut o = Occurrence::new();
    o.range = vec![line, 4, 7];
    o.symbol = symbol.to_string();
    o.symbol_roles = roles;
    o
}

fn doc(path: &str, occurrences: Vec<Occurrence>) -> Document {
    let mut d = Document::new();
    d.relative_path = path.to_string();
    d.occurrences = occurrences;
    d
}

/// Writes an index of `documents` to `path`.
fn write_index(path: &Path, documents: Vec<Document>) {
    let mut index = Index::new();
    index.documents = documents;
    scip::write_message_to_file(path, index).expect("write the fixture");
}

/// The script of the indexer: `sh ind.sh LANGUAGE FIXTURE --out={output}`. It logs its folder, its
/// standard input size, its arguments, copies the holder line of the cargo lock, prints noise on stdout
/// and stderr, and copies the fixture to the output.
fn write_script(path: &Path, ctl: &Path) {
    let script = format!(
        "D='{ctl}'\n\
         L=\"$1\"\n\
         echo \"$L pwd=$(pwd) stdin=$(cat | wc -c | tr -d ' ') args=$*\" >> \"$D/log\"\n\
         cat \"$HOME/.cache/stapel/cargo.lock\" > \"$D/holder-$L\"\n\
         echo \"NOISE from $L\"\n\
         echo \"NOISE-ERR from $L\" >&2\n\
         O=\"${{3#--out=}}\"\n\
         echo \"$O\" > \"$D/out-$L\"\n\
         cp \"$2\" \"$O\"\n",
        ctl = ctl.display()
    );
    std::fs::write(path, script).unwrap();
}

struct Setup {
    repo: tempfile::TempDir,
    home: tempfile::TempDir,
    aux: tempfile::TempDir,
}

impl Setup {
    fn dir(&self) -> &Path {
        self.repo.path()
    }

    fn ctl(&self) -> PathBuf {
        self.aux.path().join("ctl")
    }
}

fn setup() -> Setup {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let home = tempfile::tempdir().unwrap();
    let aux = tempfile::tempdir().unwrap();
    let ctl = aux.path().join("ctl");
    std::fs::create_dir_all(&ctl).unwrap();
    let script = aux.path().join("ind.sh");
    write_script(&script, &ctl);
    write_index(
        &aux.path().join("rust.fixture"),
        vec![
            doc(
                "src/a.rs",
                vec![
                    occ(0, "rust-analyzer cargo demo 0.1.0 a/run().", 1),
                    occ(3, "rust-analyzer cargo demo 0.1.0 a/run().", 0),
                ],
            ),
            doc(
                "src/b.rs",
                vec![
                    occ(1, "rust-analyzer cargo demo 0.1.0 b/go().", 1),
                    occ(2, "rust-analyzer cargo demo 0.1.0 a/run().", 0),
                ],
            ),
        ],
    );
    write_index(
        &aux.path().join("typescript.fixture"),
        vec![doc(
            "src/a.ts",
            vec![
                occ(0, "scip-typescript npm demo 1.0.0 src/`a.ts`/run().", 1),
                occ(5, "scip-typescript npm demo 1.0.0 src/`a.ts`/run().", 0),
            ],
        )],
    );
    let config = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&config).unwrap();
    std::fs::write(
        &config,
        format!(
            "{text}\n[cargo]\nslots = 1\n\n[precise]\nrust = \"/bin/sh {s} rust {r} --out={{output}}\"\ntypescript = \"/bin/sh {s} typescript {t} --out={{output}}\"\n",
            s = script.display(),
            r = aux.path().join("rust.fixture").display(),
            t = aux.path().join("typescript.fixture").display(),
        ),
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("src/deep")).unwrap();
    std::fs::write(dir.join("src/a.rs"), "pub fn run() {}\n").unwrap();
    commit_all(dir, "initial");
    Setup { repo, home, aux }
}

// STP-68 AC-4: each indexer runs once in the top folder under a cargo slot, and its files are stored;
// while every cargo slot is held, the run waits.
#[test]
fn index_runs_the_indexers() {
    let s = setup();
    let dir = s.dir();
    let head = git(dir, &["rev-parse", "HEAD"]);
    // A dirty tree: the run records HEAD, not the edit.
    std::fs::write(dir.join("src/a.rs"), "pub fn run() { 1; }\n").unwrap();
    std::fs::write(dir.join("src/new.rs"), "pub fn fresh() {}\n").unwrap();

    // Hold the only slot; the run starts from a subfolder and must wait.
    let lock_dir = s.home.path().join(".cache/stapel");
    std::fs::create_dir_all(&lock_dir).unwrap();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(lock_dir.join("cargo.lock"))
        .unwrap();
    held.lock().unwrap();
    let out_file = s.aux.path().join("stdout");
    let err_file = s.aux.path().join("stderr");
    let mut child = Command::new(assert_cmd::cargo::cargo_bin("stapel"))
        .args(["index", "--precise"])
        .current_dir(dir.join("src/deep"))
        .env("HOME", s.home.path())
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .env_remove("CLAUDE_PROJECT_DIR")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir().canonicalize().unwrap())
        .stdin(Stdio::null())
        .stdout(std::fs::File::create(&out_file).unwrap())
        .stderr(std::fs::File::create(&err_file).unwrap())
        .spawn()
        .unwrap();
    let end = Instant::now() + Duration::from_secs(30);
    while !std::fs::read_to_string(&err_file)
        .unwrap_or_default()
        .contains("waiting for the cargo lock")
    {
        assert!(Instant::now() < end, "no waiting line");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!s.ctl().join("log").exists(), "the indexer ran while the slot was held");
    held.unlock().unwrap();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < end, "the run did not end");
        std::thread::sleep(Duration::from_millis(20));
    };
    let stdout = std::fs::read_to_string(&out_file).unwrap();
    let stderr = std::fs::read_to_string(&err_file).unwrap();
    assert!(status.success(), "stdout: {stdout}\nstderr: {stderr}");
    let short = &head[..12];
    assert_eq!(
        stdout,
        format!(
            "precise rust: {short}, 2 documents, 4 occurrences\nprecise typescript: {short}, 1 documents, 2 occurrences\n"
        )
    );
    assert!(stderr.contains("NOISE from rust") && stderr.contains("NOISE-ERR from rust"), "{stderr}");
    assert!(stderr.contains("NOISE from typescript"), "{stderr}");

    // One run per language, in the top folder, with an empty stdin and the words in order.
    let top = dir.canonicalize().unwrap();
    let store = top.join(".stapel/index/precise");
    let log = std::fs::read_to_string(s.ctl().join("log")).unwrap();
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines.len(), 2, "{log}");
    for (line, lang) in lines.iter().zip(["rust", "typescript"]) {
        assert!(line.starts_with(&format!("{lang} pwd=")), "{line}");
        let pwd = line.split(" pwd=").nth(1).unwrap().split(" stdin=").next().unwrap();
        assert_eq!(Path::new(pwd).canonicalize().unwrap(), top, "{line}");
        assert!(line.contains(" stdin=0 "), "{line}");
        let output = std::fs::read_to_string(s.ctl().join(format!("out-{lang}"))).unwrap();
        let output = PathBuf::from(output.trim());
        assert_eq!(output.file_name().unwrap().to_string_lossy(), format!("{lang}.scip.new"));
        assert_eq!(output.parent().unwrap().canonicalize().unwrap(), store);
        // The run holds a cargo slot: the holder line is in the lock file.
        let holder = std::fs::read_to_string(s.ctl().join(format!("holder-{lang}"))).unwrap();
        assert!(!holder.trim().is_empty(), "no holder line for {lang}");
    }

    // The stored files: the index, the commit with a newline, no `.new` file left.
    for lang in ["rust", "typescript"] {
        assert!(dir.join(format!(".stapel/index/precise/{lang}.scip")).is_file(), "{lang}.scip");
        assert!(!dir.join(format!(".stapel/index/precise/{lang}.scip.new")).exists());
        assert_eq!(
            std::fs::read_to_string(dir.join(format!(".stapel/index/precise/{lang}.commit"))).unwrap(),
            format!("{head}\n")
        );
    }
    assert_eq!(
        std::fs::read(dir.join(".stapel/index/precise/rust.scip")).unwrap(),
        std::fs::read(s.aux.path().join("rust.fixture")).unwrap()
    );
}

/// Replaces the `[precise]` table of the repository at `dir` with `lines`.
fn set_precise(dir: &Path, lines: &str) {
    let config = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&config).unwrap();
    // The table at a line start, not the commented example of the starter.
    let cut = text.find("\n[precise]").expect("the table") + 1;
    std::fs::write(&config, format!("{}[precise]\n{lines}", &text[..cut])).unwrap();
}

// STP-68 AC-5: no `[precise]` table and no commit refuse the run with exit 1 and run no indexer.
#[test]
fn refusals() {
    // No table.
    let s = setup();
    let dir = s.dir();
    let config = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&config).unwrap();
    let cut = text.find("[precise]").unwrap();
    std::fs::write(&config, &text[..cut]).unwrap();
    let out = stapel(dir).args(["index", "--precise"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("precise: no [precise] table in .stapel/stapel.toml"), "{stderr}");
    assert!(!s.ctl().join("log").exists(), "an indexer ran");
    assert!(!dir.join(".stapel/index/precise").exists() || std::fs::read_dir(dir.join(".stapel/index/precise")).unwrap().next().is_none());

    // No commit.
    let s = setup();
    let dir = s.dir();
    git(dir, &["update-ref", "-d", "HEAD"]);
    let out = stapel(dir).args(["index", "--precise"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("precise: no commit"), "{stderr}");
    assert!(!s.ctl().join("log").exists(), "an indexer ran");
}

// STP-68 AC-6: a failed indexer exits 1 with its line, the other language runs, the stored files of
// the failed language stay, and no `.scip.new` is left; a stale `.scip.new` is removed first.
#[test]
fn indexer_failures() {
    let s = setup();
    let dir = s.dir();
    stapel(dir).args(["index", "--precise"]).assert().success();
    let store = dir.join(".stapel/index/precise");
    let scip_before = std::fs::read(store.join("rust.scip")).unwrap();
    let commit_before = std::fs::read(store.join("rust.commit")).unwrap();
    let aux = s.aux.path();
    std::fs::write(aux.join("exit3.sh"), "exit 3\n").unwrap();
    std::fs::write(aux.join("nothing.sh"), "exit 0\n").unwrap();
    std::fs::write(aux.join("garbage.sh"), "echo 'not a scip index at all' > \"$1\"\n").unwrap();
    let ts = format!(
        "typescript = \"/bin/sh {} typescript {} --out={{output}}\"\n",
        aux.join("ind.sh").display(),
        aux.join("typescript.fixture").display()
    );
    let cases: [(String, &str); 4] = [
        ("/nonexistent/indexer {output}".to_string(), "precise rust: cannot start: "),
        (format!("/bin/sh {} {{output}}", aux.join("exit3.sh").display()), "precise rust: exited with code 3"),
        (format!("/bin/sh {} {{output}}", aux.join("nothing.sh").display()), "precise rust: no index written"),
        (format!("/bin/sh {} {{output}}", aux.join("garbage.sh").display()), "precise rust: not a SCIP index: "),
    ];
    for (command, expected) in cases {
        set_precise(dir, &format!("rust = \"{command}\"\n{ts}"));
        // A `.scip.new` left by a killed run.
        std::fs::write(store.join("rust.scip.new"), b"stale").unwrap();
        let _ = std::fs::remove_file(s.ctl().join("log"));
        let out = stapel(dir).args(["index", "--precise"]).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{expected}: {stderr}");
        assert!(stderr.contains(expected), "{expected}: {stderr}");
        assert!(stderr.matches("not a SCIP index: ").count() == usize::from(expected.contains("not a SCIP index")),"{expected}: cause repeated: {stderr}");
        // The other language still ran.
        let log = std::fs::read_to_string(s.ctl().join("log")).unwrap_or_default();
        assert!(log.contains("typescript pwd="), "{expected}: {log}");
        assert!(String::from_utf8_lossy(&out.stdout).contains("precise typescript: "), "{expected}");
        // The stored files of the failed language are as before; no `.new` is left.
        assert_eq!(std::fs::read(store.join("rust.scip")).unwrap(), scip_before, "{expected}");
        assert_eq!(std::fs::read(store.join("rust.commit")).unwrap(), commit_before, "{expected}");
        assert!(!store.join("rust.scip.new").exists(), "{expected}: .scip.new left");
        assert!(!store.join("typescript.scip.new").exists(), "{expected}");
    }
}

// STP-68 AC-10: with no stored index the answers of `stapel q refs` are the structural ones, in text and
// in JSON, and a stored file that cannot be used changes nothing.
#[test]
fn refs_without_an_index() {
    use std::os::unix::fs::PermissionsExt;
    let repo = git_repo();
    let dir = repo.path();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    // A fake cargo that copies the grammar library cargo built next to the test executable.
    let ext = if cfg!(target_os = "macos") { "dylib" } else { "so" };
    let deps = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
    assert!(library.is_file(), "no library at {}", library.display());
    let bin = scratch.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let script = format!(
        "#!/bin/sh\nT=target\nwhile [ $# -gt 0 ]; do\n\x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\x20 shift\ndone\nmkdir -p \"$T/release\"\nN=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\ncp '{lib}' \"$T/release/lib$N.{ext}\"\nexit 0\n",
        lib = library.display()
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    std::fs::write(dir.join("a.rs"), "fn target() {}\nfn run() {\n    target();\n}\n").unwrap();
    std::fs::write(dir.join("b.rs"), "fn go() { target(); }\n").unwrap();
    commit_all(dir, "initial");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let ask = |args: &[&str]| {
        let out = stapel(dir).args(args).env("HOME", &home).output().unwrap();
        (
            out.status.code(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    };
    let text = (Some(0), "a.rs:3 target();\nb.rs:1 fn go() { target(); }\n".to_string());
    let json = serde_json::json!([
        {"path": "a.rs", "line": 3, "text": "target();"},
        {"path": "b.rs", "line": 1, "text": "fn go() { target(); }"}
    ]);
    let check = || {
        let (code, out, _) = ask(&["q", "refs", "target"]);
        assert_eq!((code, out), text);
        let (code, out, _) = ask(&["q", "refs", "target", "--json"]);
        assert_eq!(code, Some(0));
        assert_eq!(serde_json::from_str::<serde_json::Value>(&out).unwrap(), json);
        assert_eq!(out.matches('\n').count(), 1, "{out}");
        let (code, out, err) = ask(&["q", "refs", "nothing"]);
        assert_eq!((code, out.as_str()), (Some(1), ""));
        assert!(err.contains("stapel: no reference to nothing\n"), "{err}");
    };
    check();
    // An empty store, then files that the reader does not accept: the answers stay the same.
    let store = dir.join(".stapel/index/precise");
    std::fs::create_dir_all(&store).unwrap();
    check();
    std::fs::write(store.join("rust.scip"), b"not a scip index at all").unwrap();
    std::fs::write(store.join("rust.commit"), format!("{}\n", git(dir, &["rev-parse", "HEAD"]))).unwrap();
    check();
    std::fs::write(store.join("typescript.commit"), "xyz\n").unwrap();
    check();
}

// STP-68 AC-7: with a stored index `stapel q refs` starts with the `precise:` line, answers the files that
// the index holds and that are unchanged from the index, and marks every other line `imprecise `.
#[test]
fn refs_from_the_index() {
    use std::os::unix::fs::PermissionsExt;
    let repo = git_repo();
    let dir = repo.path();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let ext = if cfg!(target_os = "macos") { "dylib" } else { "so" };
    let deps = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
    assert!(library.is_file(), "no library at {}", library.display());
    let bin = scratch.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let script = format!(
        "#!/bin/sh\nT=target\nwhile [ $# -gt 0 ]; do\n\x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\x20 shift\ndone\nmkdir -p \"$T/release\"\nN=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\ncp '{lib}' \"$T/release/lib$N.{ext}\"\nexit 0\n",
        lib = library.display()
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join(".gitignore"), ".stapel/index/\n").unwrap();
    // a.rs: line 1 the definition, line 2 a comment, line 3 a reference, line 4 an external `run`
    // (no definition in the index), line 5 another symbol.
    std::fs::write(
        dir.join("src/a.rs"),
        "pub fn run() {}\n// run is the entry\nfn x() { run(); }\nfn y() { other::run(); }\nfn z() { runner(); }\n",
    )
    .unwrap();
    std::fs::write(dir.join("src/b.rs"), "use crate::a::run;\nfn go() { run(); }\n").unwrap();
    std::fs::write(dir.join("src/c.rs"), "fn q() { run(); }\n").unwrap();
    std::fs::write(dir.join("src/d.rs"), "fn q() { run(); }\n").unwrap();
    commit_all(dir, "initial");
    let head = git(dir, &["rev-parse", "HEAD"]);
    let run = "rust-analyzer cargo demo 0.1.0 a/run().";
    write_index(
        &dir.join(".stapel-fixture.scip"),
        vec![
            doc(
                "src/a.rs",
                vec![
                    occ(0, run, 1),
                    occ(2, run, 0),
                    occ(3, "rust-analyzer cargo std 1.0.0 other/run().", 0),
                    occ(4, "rust-analyzer cargo demo 0.1.0 a/runner().", 0),
                ],
            ),
            doc("src/b.rs", vec![occ(0, run, 0), occ(1, run, 0)]),
            doc("src/d.rs", vec![occ(0, run, 0)]),
        ],
    );
    let store = dir.join(".stapel/index/precise");
    std::fs::create_dir_all(&store).unwrap();
    std::fs::rename(dir.join(".stapel-fixture.scip"), store.join("rust.scip")).unwrap();
    std::fs::write(store.join("rust.commit"), format!("{head}\n")).unwrap();
    // d.rs changes after the commit of the index.
    std::fs::write(dir.join("src/d.rs"), "fn q() { run(); } // edit\n").unwrap();
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();

    let out = stapel(dir)
        .args(["q", "refs", "run"])
        .env("HOME", &home)
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert_eq!(
        stdout,
        format!(
            "precise: rust at {}, 1 changed files\n\
             src/a.rs:3 fn x() {{ run(); }}\n\
             src/b.rs:1 use crate::a::run;\n\
             src/b.rs:2 fn go() {{ run(); }}\n\
             imprecise src/c.rs:1 fn q() {{ run(); }}\n\
             imprecise src/d.rs:1 fn q() {{ run(); }} // edit\n",
            &head[..12]
        )
    );
}

/// A repository for the refs tests: the grammar library by a fake cargo, a `.gitignore` of the index
/// folder, and the structural index built.
struct Refs {
    repo: tempfile::TempDir,
    _scratch: tempfile::TempDir,
    home: PathBuf,
}

impl Refs {
    fn dir(&self) -> &Path {
        self.repo.path()
    }

    fn store(&self) -> PathBuf {
        let store = self.dir().join(".stapel/index/precise");
        std::fs::create_dir_all(&store).unwrap();
        store
    }

    /// Runs `stapel q refs NAME`: exit code, stdout, stderr.
    fn refs(&self, name: &str) -> (Option<i32>, String, String) {
        let out = stapel(self.dir())
            .args(["q", "refs", name])
            .env("HOME", &self.home)
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    }
}

/// Commits `files`, then builds the grammar library with a fake cargo.
fn refs_repo(files: &[(&str, &str)]) -> Refs {
    use std::os::unix::fs::PermissionsExt;
    let repo = git_repo();
    let dir = repo.path();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let ext = if cfg!(target_os = "macos") { "dylib" } else { "so" };
    let deps = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let library = deps.join(format!("libstapel_grammar_rust.{ext}"));
    assert!(library.is_file(), "no library at {}", library.display());
    let bin = scratch.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let script = format!(
        "#!/bin/sh\nT=target\nwhile [ $# -gt 0 ]; do\n\x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\x20 shift\ndone\nmkdir -p \"$T/release\"\nN=$(sed -n 's/^name = \"\\(.*\\)\"/\\1/p' Cargo.toml | head -1 | tr - _)\ncp '{lib}' \"$T/release/lib$N.{ext}\"\nexit 0\n",
        lib = library.display()
    );
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    std::fs::create_dir_all(dir.join("src")).unwrap();
    // TypeScript files are ignored: the structural index has no grammar for them.
    std::fs::write(dir.join(".gitignore"), ".stapel/index/\n*.ts\n").unwrap();
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
    }
    commit_all(dir, "initial");
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    Refs { repo, _scratch: scratch, home }
}

const RUN: &str = "rust-analyzer cargo demo 0.1.0 a/run().";

// STP-68 AC-8: the lines of a changed file (edited, untracked), of a file that no index holds and of a
// name that is no known name are the structural lines prefixed with `imprecise `; a deleted file gives none.
#[test]
fn refs_of_changed_files() {
    let r = refs_repo(&[
        ("src/a.rs", "pub fn run() {}\nfn x() { run(); }\n"),
        ("src/b.rs", "fn go() { run(); }\n"),
        ("src/c.rs", "fn q() { run(); }\n"),
        ("src/d.rs", "fn q() { run(); }\n"),
        ("src/f.rs", "struct S { field: u8 }\nfn m(s: S) -> u8 { s.field }\n"),
    ]);
    let dir = r.dir();
    let head = git(dir, &["rev-parse", "HEAD"]);
    let field = "rust-analyzer cargo demo 0.1.0 S#field.";
    write_index(
        &r.store().join("rust.scip"),
        vec![
            doc("src/a.rs", vec![occ(0, RUN, 1), occ(1, RUN, 0)]),
            doc("src/b.rs", vec![occ(0, RUN, 0)]),
            doc("src/d.rs", vec![occ(0, RUN, 0)]),
            doc("src/e.rs", vec![occ(0, RUN, 0)]),
            doc("src/f.rs", vec![occ(1, field, 0)]),
        ],
    );
    std::fs::write(r.store().join("rust.commit"), format!("{head}\n")).unwrap();
    // a.rs is edited, d.rs is deleted, e.rs is untracked; b.rs is unchanged, c.rs is held by no index.
    std::fs::write(dir.join("src/a.rs"), "pub fn run() {}\nfn x() { run(); }\n// edit\n").unwrap();
    std::fs::remove_file(dir.join("src/d.rs")).unwrap();
    std::fs::write(dir.join("src/e.rs"), "fn e() { run(); }\n").unwrap();

    let (code, out, err) = r.refs("run");
    assert_eq!(code, Some(0), "{err}");
    let short = &head[..12];
    assert_eq!(
        out,
        format!(
            "precise: rust at {short}, 3 changed files\n\
             imprecise src/a.rs:2 fn x() {{ run(); }}\n\
             src/b.rs:1 fn go() {{ run(); }}\n\
             imprecise src/c.rs:1 fn q() {{ run(); }}\n\
             imprecise src/e.rs:1 fn e() {{ run(); }}\n"
        ),
        "{err}"
    );
    assert!(!err.contains("warning: precise"), "{err}");

    // A name that no definition of the index has: every file is answered structurally.
    let (code, out, err) = r.refs("nothing_defined");
    assert_eq!(code, Some(1));
    assert_eq!(out, format!("precise: rust at {short}, 3 changed files\n"));
    assert!(err.contains("warning: precise: no definition named nothing_defined\n"), "{err}");
    let (code, out, err) = r.refs("field");
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(
        out,
        format!("precise: rust at {short}, 3 changed files\nimprecise src/f.rs:1 struct S {{ field: u8 }}\nimprecise src/f.rs:2 fn m(s: S) -> u8 {{ s.field }}\n")
    );
    assert!(err.contains("warning: precise: no definition named field\n"), "{err}");
}

// STP-68 AC-18: a `.scip` that the reader refuses, a `.commit` that is no commit id and a missing `.commit`
// make that language not stored, with a warning; the other language still answers.
#[test]
fn unreadable_store() {
    let r = refs_repo(&[
        ("src/a.rs", "pub fn run() {}\nfn x() { run(); }\n"),
        ("src/b.rs", "fn go() { run(); }\n"),
    ]);
    std::fs::write(r.dir().join("src/x.ts"), "export function run() {}\nrun();\n").unwrap();
    let head = git(r.dir(), &["rev-parse", "HEAD"]);
    let aux = tempfile::tempdir().unwrap();
    let good = aux.path().join("rust.good");
    write_index(
        &good,
        vec![
            doc("src/a.rs", vec![occ(0, RUN, 1), occ(1, RUN, 0)]),
            doc("src/b.rs", vec![occ(0, RUN, 0)]),
        ],
    );
    let good = std::fs::read(&good).unwrap();
    write_index(
        &r.store().join("typescript.scip"),
        vec![doc(
            "src/x.ts",
            vec![
                occ(0, "scip-typescript npm demo 1.0.0 src/`x.ts`/run().", 1),
                occ(1, "scip-typescript npm demo 1.0.0 src/`x.ts`/run().", 0),
            ],
        )],
    );
    std::fs::write(r.store().join("typescript.commit"), format!("{head}\n")).unwrap();
    let short = &head[..12];
    let ts_only = format!(
        "precise: typescript at {short}, 0 changed files\n\
         imprecise src/a.rs:2 fn x() {{ run(); }}\n\
         imprecise src/b.rs:1 fn go() {{ run(); }}\n\
         src/x.ts:2 run();\n"
    );
    let cases: [(&str, Vec<u8>, Option<String>); 4] = [
        ("truncated", good[..good.len() / 2].to_vec(), Some(format!("{head}\n"))),
        ("bad commit", good.clone(), Some("--output=x\n".to_string())),
        ("no commit", good.clone(), None),
        ("empty commit", good.clone(), Some(String::new())),
    ];
    for (label, scip, commit) in cases {
        std::fs::write(r.store().join("rust.scip"), &scip).unwrap();
        let _ = std::fs::remove_file(r.store().join("rust.commit"));
        if let Some(commit) = commit {
            std::fs::write(r.store().join("rust.commit"), commit).unwrap();
        }
        let (code, out, err) = r.refs("run");
        assert_eq!(code, Some(0), "{label}: {err}");
        assert_eq!(out, ts_only, "{label}: {err}");
        let warning = err.lines().find(|l| l.starts_with("warning: precise rust: not used: "));
        let warning = warning.unwrap_or_else(|| panic!("{label}: no warning: {err}"));
        assert!(warning.len() > "warning: precise rust: not used: ".len(), "{label}: {warning}");
        assert!(!err.contains("precise typescript"), "{label}: {err}");
    }
}

// STP-68 AC-9: the stored commit is not in the repository: every file is changed and every line is
// prefixed with `imprecise `.
#[test]
fn refs_after_a_lost_commit() {
    let r = refs_repo(&[
        ("src/a.rs", "pub fn run() {}\nfn x() { run(); }\n"),
        ("src/b.rs", "fn go() { run(); }\n"),
    ]);
    write_index(
        &r.store().join("rust.scip"),
        vec![
            doc("src/a.rs", vec![occ(0, RUN, 1), occ(1, RUN, 0)]),
            doc("src/b.rs", vec![occ(0, RUN, 0)]),
        ],
    );
    std::fs::write(r.store().join("rust.commit"), format!("{}\n", "ab".repeat(20))).unwrap();
    let (code, out, err) = r.refs("run");
    assert_eq!(code, Some(0), "{err}");
    let lines: Vec<&str> = out.lines().collect();
    assert!(lines[0].starts_with("precise: rust at abababababab, "), "{out}");
    assert_eq!(
        &lines[1..],
        [
            "imprecise src/a.rs:2 fn x() { run(); }",
            "imprecise src/b.rs:1 fn go() { run(); }",
        ],
        "{out}"
    );
}

/// Runs `stapel q impact --precise PATH...` in `r`: exit code, stdout, stderr.
fn impact_precise(r: &Refs, paths: &[&str]) -> (Option<i32>, String, String) {
    let out = stapel(r.dir())
        .args(["q", "impact", "--precise"])
        .args(paths)
        .env("HOME", &r.home)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

// STP-68 AC-11: the dependents come from the symbols of the stored index: a chain, a cycle, a file that
// names a symbol only by name, an edited PATH, a changed dependent; then the structural test lines.
#[test]
fn impact_dependents() {
    let sym = |n: &str| format!("rust-analyzer cargo demo 0.1.0 {n}().");
    let r = refs_repo(&[
        ("src/a.rs", "pub fn fa() {}\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn ta() {}\n}\n"),
        ("src/b.rs", "use crate::a::fa;\npub fn fb() { fa(); }\n"),
        ("src/c.rs", "use crate::b::fb;\npub fn fc() { fb(); }\n"),
        ("src/d.rs", "pub fn fd() { fa(); }\n"),
        ("src/x.rs", "pub fn fx() { fy(); }\n"),
        ("src/y.rs", "pub fn fy() { fx(); }\n"),
    ]);
    let dir = r.dir();
    let head = git(dir, &["rev-parse", "HEAD"]);
    write_index(
        &r.store().join("rust.scip"),
        vec![
            doc("src/a.rs", vec![occ(0, &sym("a/fa"), 1)]),
            doc("src/b.rs", vec![occ(0, &sym("a/fa"), 0), occ(1, &sym("b/fb"), 1)]),
            doc("src/c.rs", vec![occ(0, &sym("b/fb"), 0), occ(1, &sym("c/fc"), 1)]),
            doc("src/d.rs", vec![occ(0, &sym("d/fd"), 1)]),
            doc("src/x.rs", vec![occ(0, &sym("x/fx"), 1), occ(0, &sym("y/fy"), 0)]),
            doc("src/y.rs", vec![occ(0, &sym("y/fy"), 1), occ(0, &sym("x/fx"), 0)]),
        ],
    );
    std::fs::write(r.store().join("rust.commit"), format!("{head}\n")).unwrap();

    let (code, out, err) = impact_precise(&r, &["src/a.rs"]);
    assert_eq!(code, Some(0), "{err}");
    let tests = out.lines().filter(|l| !l.starts_with("dependent ")).collect::<Vec<_>>().join("\n");
    assert_eq!(out, format!("dependent src/b.rs\ndependent src/c.rs\n{tests}\n"), "chain: {err}");
    assert!(tests.contains("src/a.rs"), "the test lines of a.rs: {out}");
    // The test lines are those of the plain answer for the same PATH.
    let plain = stapel(dir).args(["q", "impact", "src/a.rs"]).env("HOME", &r.home).output().unwrap();
    let plain = String::from_utf8(plain.stdout).unwrap();
    let plain_tests = plain.lines().filter(|l| !l.starts_with("dependent ")).collect::<Vec<_>>().join("\n");
    assert_eq!(tests, plain_tests);

    // A cycle: a PATH is never its own dependent.
    let (code, out, err) = impact_precise(&r, &["src/x.rs"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(out.lines().filter(|l| l.starts_with("dependent ")).collect::<Vec<_>>(), ["dependent src/y.rs"]);
    let (_, out, _) = impact_precise(&r, &["src/x.rs", "src/y.rs"]);
    assert!(!out.contains("dependent "), "{out}");

    // An edited PATH keeps its definitions from the index; an edited dependent is imprecise and cuts the chain.
    std::fs::write(dir.join("src/a.rs"), "// edit\npub fn fa() {}\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn ta() {}\n}\n").unwrap();
    let (code, out, err) = impact_precise(&r, &["src/a.rs"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(out.lines().filter(|l| l.starts_with("dependent ")).collect::<Vec<_>>(), ["dependent src/b.rs", "dependent src/c.rs"]);
    std::fs::write(dir.join("src/b.rs"), "use crate::a::fa;\npub fn fb() { fa(); }\n// edit\n").unwrap();
    let (_, out, _) = impact_precise(&r, &["src/a.rs"]);
    assert!(!out.lines().any(|l| l.starts_with("dependent ")), "{out}");
    assert!(out.lines().any(|l| l == "imprecise dependent src/b.rs"), "{out}");
    // The unchanged c.rs behind the edited b.rs is still a dependent, and an imprecise one.
    assert!(out.lines().any(|l| l == "imprecise dependent src/c.rs"), "{out}");
}

// STP-68 AC-11 (MS-1): a `local N` symbol is scoped to one document, so files that share only locals link
// no files: neither a precise nor an imprecise dependent.
#[test]
fn local_symbols_link_no_files() {
    let r = refs_repo(&[
        ("src/a.rs", "pub fn fa() { let x = 1; let y = 2; }\n"),
        ("src/b.rs", "pub fn fb() { let x = 1; x; }\n"),
        ("src/c.rs", "pub fn fc() { let y = 2; y; }\n"),
    ]);
    let dir = r.dir();
    let head = git(dir, &["rev-parse", "HEAD"]);
    write_index(
        &r.store().join("rust.scip"),
        vec![
            doc("src/a.rs", vec![occ(0, "local 0", 1), occ(0, "local 1", 1)]),
            doc("src/b.rs", vec![occ(0, "local 0", 1), occ(0, "local 0", 0)]),
            doc("src/c.rs", vec![occ(0, "local 1", 1), occ(0, "local 1", 0)]),
        ],
    );
    std::fs::write(r.store().join("rust.commit"), format!("{head}\n")).unwrap();
    // c.rs is edited: the walk through the changed files must not reach it by `local 1` either.
    std::fs::write(dir.join("src/c.rs"), "pub fn fc() { let y = 2; y; }\n// edit\n").unwrap();

    let (code, out, err) = impact_precise(&r, &["src/a.rs"]);
    // history: the RED expected exit 0; with no dependent and no test line the answer is exit 1 with "nothing depends".
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(!out.lines().any(|l| l.contains("dependent ")), "{out}");
    assert!(err.contains("nothing depends on src/a.rs"), "{err}");
}

// STP-68 AC-11 (MS-1): a module symbol (its symbol string ends with `/`) is named by every file that
// declares or uses a path through the module, so it links no files: only the file that names `m/f().` is a
// dependent, in the precise walk and in the walk through changed files.
#[test]
fn module_symbols_link_no_files() {
    let r = refs_repo(&[
        ("src/a.rs", "pub mod m { pub fn f() {} }\n"),
        ("src/b.rs", "use crate::m;\npub fn fb() {}\n"),
        ("src/c.rs", "pub fn fc() { crate::m::f(); }\n"),
        ("src/d.rs", "use crate::m;\npub fn fd() {}\n"),
    ]);
    let dir = r.dir();
    let head = git(dir, &["rev-parse", "HEAD"]);
    let module = "rust-analyzer cargo demo 0.1.0 m/";
    let func = "rust-analyzer cargo demo 0.1.0 m/f().";
    write_index(
        &r.store().join("rust.scip"),
        vec![
            doc("src/a.rs", vec![occ(0, module, 1), occ(0, func, 1)]),
            doc("src/b.rs", vec![occ(0, module, 0)]),
            doc("src/c.rs", vec![occ(0, func, 0)]),
            doc("src/d.rs", vec![occ(0, module, 0)]),
        ],
    );
    std::fs::write(r.store().join("rust.commit"), format!("{head}\n")).unwrap();
    // d.rs is edited: the walk through the changed files must not reach it by `m/` either.
    std::fs::write(dir.join("src/d.rs"), "use crate::m;\npub fn fd() {}\n// edit\n").unwrap();

    let (code, out, err) = impact_precise(&r, &["src/a.rs"]);
    assert_eq!(code, Some(0), "{out}{err}");
    let dependents = out.lines().filter(|l| l.contains("dependent ")).collect::<Vec<_>>();
    assert_eq!(dependents, ["dependent src/c.rs"], "{out}{err}");
}

// STP-68 AC-13: no stored index: exit 1 with the line, and nothing on stdout.
#[test]
fn impact_without_an_index() {
    let r = refs_repo(&[("src/a.rs", "pub fn fa() {}\n")]);
    let (code, out, err) = impact_precise(&r, &["src/a.rs"]);
    assert_eq!(code, Some(1));
    assert_eq!(out, "");
    assert!(err.contains("no precise index: run stapel index --precise"), "{err}");
}

// STP-68 AC-12: the dependents that are imprecise files (an edited dependent, an untracked file that the
// structural answer names, every dependent of a PATH that no index holds) are `imprecise dependent` lines in
// path order among the `dependent` lines; plain impact does not change.
#[test]
fn impact_changed_files() {
    let r = refs_repo(&[
        ("Cargo.toml", "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("src/lib.rs", "mod a;\nmod b;\nmod c;\nmod d;\nmod e;\nmod w;\nmod z;\n"),
        ("src/a.rs", "pub fn fa() {}\n"),
        ("src/b.rs", "use crate::a;\npub fn fb() { a::fa(); }\n"),
        ("src/c.rs", "use crate::a;\npub fn fc() { a::fa(); }\n"),
        ("src/d.rs", "use crate::a;\npub fn fd() {}\n"),
        ("src/z.rs", "pub fn fz() {}\n"),
        ("src/w.rs", "use crate::z;\npub fn fw() { z::fz(); }\n"),
    ]);
    let dir = r.dir();
    let head = git(dir, &["rev-parse", "HEAD"]);
    let fa = "rust-analyzer cargo demo 0.1.0 a/fa().";
    write_index(
        &r.store().join("rust.scip"),
        vec![
            doc("src/lib.rs", vec![]),
            doc("src/a.rs", vec![occ(0, fa, 1)]),
            doc("src/b.rs", vec![occ(0, fa, 0)]),
            doc("src/c.rs", vec![occ(0, fa, 0)]),
            doc("src/d.rs", vec![occ(1, "rust-analyzer cargo demo 0.1.0 d/fd().", 1)]),
        ],
    );
    std::fs::write(r.store().join("rust.commit"), format!("{head}\n")).unwrap();
    // c.rs is edited; e.rs is untracked and names fa; d.rs names it structurally but its index says not.
    std::fs::write(dir.join("src/c.rs"), "use crate::a;\npub fn fc() { a::fa(); }\n// edit\n").unwrap();
    std::fs::write(dir.join("src/e.rs"), "use crate::a;\npub fn fe() { a::fa(); }\n").unwrap();

    let (code, out, err) = impact_precise(&r, &["src/a.rs"]);
    assert_eq!(code, Some(0), "{err}");
    let first: Vec<&str> = out.lines().take(3).collect();
    assert_eq!(
        first,
        ["dependent src/b.rs", "imprecise dependent src/c.rs", "imprecise dependent src/e.rs"],
        "{out}"
    );
    assert!(!out.lines().skip(3).any(|l| l.contains("dependent ")), "{out}");

    // A PATH that no index holds: only imprecise lines.
    let (code, out, err) = impact_precise(&r, &["src/z.rs"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(out.lines().filter(|l| l.contains("dependent ")).collect::<Vec<_>>(), ["imprecise dependent src/w.rs"]);

    // The default impact does not change with a store.
    let plain = |r: &Refs| {
        let out = stapel(r.dir()).args(["q", "impact", "src/a.rs"]).env("HOME", &r.home).output().unwrap();
        (out.status.code(), String::from_utf8(out.stdout).unwrap())
    };
    let with_store = plain(&r);
    assert_eq!(with_store.0, Some(0));
    assert!(!with_store.1.contains("imprecise"), "{}", with_store.1);
    std::fs::remove_dir_all(dir.join(".stapel/index/precise")).unwrap();
    assert_eq!(plain(&r), with_store);
}

// STP-68 AC-12 (XR2-1): a changed file that only the structural answer finds goes into the walk, so the
// files behind it are imprecise dependents too.
#[test]
fn walk_through_structural_changes() {
    let r = refs_repo(&[
        ("Cargo.toml", "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("src/lib.rs", "mod a;\nmod c;\nmod d;\n"),
        ("src/a.rs", "pub fn fa() {}\n"),
        ("src/c.rs", "pub fn fc() {}\n"),
        ("src/d.rs", "use crate::c;\npub fn fd() { c::fc(); }\n"),
    ]);
    let dir = r.dir();
    let head = git(dir, &["rev-parse", "HEAD"]);
    let fc = "rust-analyzer cargo demo 0.1.0 c/fc().";
    write_index(
        &r.store().join("rust.scip"),
        vec![
            doc("src/lib.rs", vec![]),
            doc("src/a.rs", vec![occ(0, "rust-analyzer cargo demo 0.1.0 a/fa().", 1)]),
            doc("src/c.rs", vec![occ(0, fc, 1)]),
            doc("src/d.rs", vec![occ(1, fc, 0)]),
        ],
    );
    std::fs::write(r.store().join("rust.commit"), format!("{head}\n")).unwrap();
    std::fs::write(dir.join("src/c.rs"), "use crate::a;\npub fn fc() { a::fa(); }\n").unwrap();

    let plain = stapel(dir).args(["q", "impact", "src/a.rs"]).env("HOME", &r.home).output().unwrap();
    let plain = String::from_utf8(plain.stdout).unwrap();
    assert!(plain.contains("dependent src/c.rs") && plain.contains("dependent src/d.rs"), "{plain}");

    let (code, out, err) = impact_precise(&r, &["src/a.rs"]);
    assert_eq!(code, Some(0), "{err}");
    let lines: Vec<&str> = out.lines().filter(|l| l.contains("dependent ")).collect();
    assert_eq!(lines, ["imprecise dependent src/c.rs", "imprecise dependent src/d.rs"], "{out}");
}

// STP-68 AC-14: with a stored index `refs --json` and `impact --precise --json` give one object per line of
// the text answer with the field `precise` (false for an `imprecise ` line); the `precise:` line goes to
// stderr; with no stored index the objects have no such field.
#[test]
fn json_fields() {
    let r = refs_repo(&[
        ("Cargo.toml", "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("src/lib.rs", "mod a;\nmod b;\nmod c;\n"),
        ("src/a.rs", "pub fn fa() {}\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn ta() {}\n}\n"),
        ("src/b.rs", "use crate::a;\npub fn fb() { a::fa(); }\n"),
        ("src/c.rs", "use crate::a;\npub fn fc() { a::fa(); }\n"),
    ]);
    let dir = r.dir();
    let head = git(dir, &["rev-parse", "HEAD"]);
    let short = &head[..12];
    let ask = |args: &[&str]| {
        let out = stapel(dir).args(args).env("HOME", &r.home).output().unwrap();
        let json: serde_json::Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stdout)));
        (out.status.code(), json, String::from_utf8(out.stderr).unwrap())
    };

    // No stored index: no field.
    let (code, json, _) = ask(&["q", "refs", "fa", "--json"]);
    assert_eq!(code, Some(0));
    assert!(json.as_array().unwrap().iter().all(|o| o.get("precise").is_none()), "{json}");

    let fa = "rust-analyzer cargo demo 0.1.0 a/fa().";
    write_index(
        &r.store().join("rust.scip"),
        vec![
            doc("src/lib.rs", vec![]),
            doc("src/a.rs", vec![occ(0, fa, 1)]),
            doc("src/b.rs", vec![occ(1, fa, 0)]),
            doc("src/c.rs", vec![occ(1, fa, 0)]),
        ],
    );
    std::fs::write(r.store().join("rust.commit"), format!("{head}\n")).unwrap();
    std::fs::write(dir.join("src/c.rs"), "use crate::a;\npub fn fc() { a::fa(); }\n// edit\n").unwrap();

    let (code, json, err) = ask(&["q", "refs", "fa", "--json"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(err.contains(&format!("precise: rust at {short}, 1 changed files\n")), "{err}");
    let by_path: Vec<(&str, bool)> = json
        .as_array()
        .unwrap()
        .iter()
        .map(|o| (o["path"].as_str().unwrap(), o["precise"].as_bool().unwrap_or_else(|| panic!("{o}"))))
        .collect();
    assert!(by_path.contains(&("src/b.rs", true)), "{json}");
    assert!(by_path.contains(&("src/c.rs", false)), "{json}");
    assert!(by_path.iter().all(|(p, t)| *t == (*p != "src/c.rs")), "{json}");

    let out = stapel(dir)
        .args(["q", "impact", "--precise", "--json", "src/a.rs"])
        .env("HOME", &r.home)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let objects = json.as_array().unwrap();
    let dependents: Vec<(&str, bool)> = objects
        .iter()
        .filter(|o| o["kind"] == "dependent")
        .map(|o| (o["path"].as_str().unwrap(), o["precise"].as_bool().unwrap()))
        .collect();
    assert_eq!(dependents, [("src/b.rs", true), ("src/c.rs", false)], "{json}");
    assert!(objects.iter().any(|o| o["kind"] == "unit"), "{json}");
    assert!(objects.iter().filter(|o| o["kind"] != "dependent").all(|o| o["precise"] == true), "{json}");
}

// STP-68 AC-15: a stored `typescript` index of two `.ts` files answers `q refs` and `q impact --precise` as a
// Rust index does: the precise lines of the importing file, no line for a comment, and the dependent.
#[test]
fn typescript_index() {
    // Both grammar libraries come from the dev-dependencies; the fake cargo copies the one of the crate it runs in.
    let r = {
        use std::os::unix::fs::PermissionsExt;
        let repo = git_repo();
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let ext = if cfg!(target_os = "macos") { "dylib" } else { "so" };
        let deps = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
        let bin = scratch.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let script = format!(
            "#!/bin/sh\nL=$(sed -n 's/^name = \"\\(.*\\)\"$/\\1/p' Cargo.toml | head -n 1 | tr - _)\nT=target\nwhile [ $# -gt 0 ]; do\n\x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\x20 shift\ndone\nmkdir -p \"$T/release\"\ncp '{deps}/lib'\"$L\".{ext} \"$T/release/lib$L.{ext}\" || exit 1\nexit 0\n",
            deps = deps.display()
        );
        let cargo = bin.join("cargo");
        std::fs::write(&cargo, script).unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
        std::fs::create_dir_all(repo.path().join("src")).unwrap();
        std::fs::write(repo.path().join(".gitignore"), ".stapel/index/\n").unwrap();
        std::fs::write(repo.path().join("src/a.ts"), "export function run() {}\n").unwrap();
        std::fs::write(repo.path().join("src/b.ts"), "import { run } from './a';\nrun();\n// run later\n").unwrap();
        commit_all(repo.path(), "initial");
        stapel(repo.path())
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        Refs { repo, _scratch: scratch, home }
    };
    let head = git(r.dir(), &["rev-parse", "HEAD"]);
    let sym ="scip-typescript npm demo 1.0.0 src/`a.ts`/run().";
    write_index(
        &r.store().join("typescript.scip"),
        vec![
            doc("src/a.ts", vec![occ(0, sym, 1)]),
            doc("src/b.ts", vec![occ(0, sym, 0), occ(1, sym, 0)]),
        ],
    );
    std::fs::write(r.store().join("typescript.commit"), format!("{head}\n")).unwrap();
    let short = &head[..12];

    let (code, out, err) = r.refs("run");
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(
        out,
        format!("precise: typescript at {short}, 0 changed files\nsrc/b.ts:1 import {{ run }} from './a';\nsrc/b.ts:2 run();\n"),
        "{err}"
    );

    let (code, out, err) = impact_precise(&r, &["src/a.ts"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(out.lines().filter(|l| l.contains("dependent ")).collect::<Vec<_>>(), ["dependent src/b.ts"], "{out}");
    let (_, out, _) = impact_precise(&r, &["src/b.ts"]);
    assert!(!out.contains("dependent "), "{out}");
}
