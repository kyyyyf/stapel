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
