//! STP-55: the section `## Blast radius` of `pack.md` and the file `radius.md` of `stapel review start`.
//! The library comes from the dev-dependency `stapel-grammar-rust`; a fake `cargo` on `PATH` copies it where
//! `stapel grammar build` looks, so no test runs a nested cargo build (STP-4).

mod common;

use common::{git_in, set_section, stapel, stapel_repo};
use std::path::{Path, PathBuf};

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

const SPEC: &str = "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
| AC-1 | first criterion | `t::a` |\n\n**Guarantees**\n\n- A widget stays whole.";

/// The fixture: a repository with a Rust package (`src/a.rs` uses `src/b.rs`; `tests/t.rs` reaches `b.rs`;
/// `src/e.rs` is a leaf that nothing declares), the grammar library built in its common folder, and the
/// linked worktree of ticket ABC-1 made by `stapel new`, with a Spec that has a criterion, committed.
struct Fixture {
    _repo: tempfile::TempDir,
    _scratch: tempfile::TempDir,
    wt: PathBuf,
    home: PathBuf,
}

impl Fixture {
    fn new() -> Fixture {
        Fixture::with_base(&[])
    }

    /// The fixture with `extra` files in the base commit too.
    fn with_base(extra: &[(&str, &str)]) -> Fixture {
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
        write(dir, "src/e.rs", "fn e() {}\n");
        write(dir, "tests/t.rs", "use demo::b::f;\n");
        for (rel, text) in extra {
            write(dir, rel, text);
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
        set_section(&wt, "ABC-1", "Spec", SPEC);
        Fixture {
            _repo: repo,
            _scratch: scratch,
            wt,
            home,
        }
    }

    /// Writes `files`, commits everything in the worktree.
    fn commit(&self, files: &[(&str, &str)]) {
        for (rel, text) in files {
            write(&self.wt, rel, text);
        }
        git_in(&self.wt, &["add", "-A"]);
        git_in(&self.wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
    }

    fn start(&self, round: &str) -> assert_cmd::assert::Assert {
        stapel(&self.wt)
            .args(["review", "start", "ABC-1", "--round", round])
            .env("HOME", &self.home)
            .assert()
    }

    fn folder(&self, round: u32) -> PathBuf {
        self.wt.join(format!(".stapel/scratch/review/ABC-1-r{round}"))
    }

    fn pack(&self, round: u32) -> String {
        std::fs::read_to_string(self.folder(round).join("pack.md")).unwrap()
    }

    fn radius(&self, round: u32) -> String {
        std::fs::read_to_string(self.folder(round).join("radius.md")).unwrap()
    }

}

/// The section of `pack`: from `## Blast radius` to the line before `## Spec`.
fn section_of(pack: &str) -> &str {
    let from = pack.find("## Blast radius\n").expect("no Blast radius section");
    let to = pack.find("## Spec\n").unwrap();
    assert!(
        pack.find("## Stat\n").unwrap() < from && from < to,
        "the section is not between Stat and Spec"
    );
    &pack[from..to]
}

#[test]
fn section_of_round_one() {
    let fx = Fixture::new();
    fx.commit(&[("src/b.rs", "pub fn f() {}\npub fn g() {}\n")]);
    fx.start("1").code(0);
    let pack = fx.pack(1);
    let folder = ".stapel/scratch/review/ABC-1-r1";
    // The diff holds `src/b.rs` and the two files of the ticket (`state.json`, `ticket.md`).
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/review_radius_pack.md");
    let golden = std::fs::read_to_string(path)
        .unwrap()
        .replace("<folder>", folder);
    assert_eq!(section_of(&pack), golden);
    // The section follows the Stat block directly.
    assert!(pack.contains("```\n\n## Blast radius\n"), "{pack}");
    assert_eq!(fx.radius(1), "dependent src/a.rs\ntest tests/t.rs\n");
    // The Review block that `review start` writes into `ticket.md` (STP-39) is the only change.
    let status = || git_in(&fx.wt, &["status", "--porcelain", "--", ".", ":!.stapel/tickets"]);
    assert_eq!(status(), "");
    assert_eq!(git_in(&fx.wt, &["status", "--porcelain"]), " M .stapel/tickets/ABC-1/ticket.md\n");
    // A second run of the round writes the same section and radius.md.
    fx.start("1").code(0);
    assert_eq!(section_of(&fx.pack(1)), golden);
    assert_eq!(fx.radius(1), "dependent src/a.rs\ntest tests/t.rs\n");
    assert_eq!(status(), "");
}

#[test]
fn no_radius() {
    // Only `.md` and `.txt` files change: no indexed path.
    let fx = Fixture::new();
    fx.commit(&[("notes.md", "a\n"), ("more.txt", "b\n")]);
    fx.start("1").code(0);
    assert_eq!(
        section_of(&fx.pack(1)),
        "## Blast radius\n\n- changed: 0 indexed, 0 unknown, 0 removed, 4 not indexed\n\
         - no changed path is indexed\n\n"
    );
    assert_eq!(fx.radius(1), "- no changed path is indexed\n");

    // A Rust file that nothing depends on and no test reaches: an empty radius.
    let fx = Fixture::new();
    fx.commit(&[("src/e.rs", "fn e() {}\nfn e2() {}\n")]);
    fx.start("1").code(0);
    assert_eq!(
        section_of(&fx.pack(1)),
        "## Blast radius\n\n- changed: 1 indexed, 0 unknown, 0 removed, 2 not indexed\n\
         - nothing depends on the changed paths\n\n"
    );
    assert_eq!(fx.radius(1), "- nothing depends on the changed paths\n");
}

#[test]
fn same_as_impact() {
    // Only `src/b.rs` and `src/c.rs` change, so they are the indexed changed paths. `src/a.rs` uses `b.rs`
    // (a dependent), `tests/t.rs` reaches `b.rs`, and `c.rs` has an inline test module.
    let fx = Fixture::new();
    fx.commit(&[
        ("src/b.rs", "pub fn f() {}\npub fn g() {}\n"),
        (
            "src/c.rs",
            "pub fn h() {}\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n",
        ),
    ]);
    fx.start("1").code(0);
    let out = stapel(&fx.wt)
        .args(["q", "impact", "src/b.rs", "src/c.rs"])
        .env("HOME", &fx.home)
        .assert()
        .code(0);
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(lines.iter().any(|l| l.starts_with("unit src/c.rs:")), "{stdout}");
    assert!(lines.iter().any(|l| l.starts_with("test ")), "{stdout}");
    assert!(lines.contains(&"dependent src/a.rs"), "{stdout}");
    // `radius.md` is the stdout of `stapel q impact`, line for line.
    assert_eq!(fx.radius(1), stdout);
    // The block is the same lines in section order: unit, test and system lines, then dependent lines.
    let mut ordered: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| !l.starts_with("dependent "))
        .collect();
    ordered.extend(lines.iter().copied().filter(|l| l.starts_with("dependent ")));
    let pack = fx.pack(1);
    let section = section_of(&pack);
    let open = section.find("```\n").expect("no fenced block") + 4;
    let close = open + section[open..].find("```\n").expect("block not closed");
    let block: Vec<&str> = section[open..close].lines().collect();
    assert_eq!(block, ordered, "{section}");
    assert!(!section.contains("left out"), "{section}");
}

#[test]
fn changed_set() {
    let moved = "pub fn moved() {}\npub fn again() {}\npub fn third() {}\npub fn fourth() {}\n";
    let base = [
        ("src/o.rs", moved),
        ("src/d.rs", "pub fn gone() {}\n"),
        ("src/s p.rs", "pub fn s() {}\n"),
        ("README.md", "one\n"),
    ];
    // The diff adds `src/n.rs`, changes `src/b.rs`, `README.md` and `src/s p.rs`, renames `src/o.rs` to
    // `src/p.rs` and deletes `src/d.rs`; the second round of the check sets `diff.renames = copies`.
    for copies in [false, true] {
        let fx = Fixture::with_base(&base);
        if copies {
            git_in(&fx.wt, &["config", "diff.renames", "copies"]);
        }
        // The files of the ticket go into the base branch first, so they stay out of the diff.
        git_in(&fx.wt, &["add", "-A", ".stapel/tickets"]);
        git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: ticket"]);
        git_in(fx._repo.path(), &["merge", "-q", "--ff-only", "ABC-1"]);
        git_in(&fx.wt, &["rm", "-q", "src/o.rs", "src/d.rs"]);
        let files = [
            ("src/n.rs", "pub fn n() {}\n"),
            ("src/b.rs", "pub fn f() {}\npub fn g() {}\n"),
            ("src/p.rs", moved),
            ("src/s p.rs", "pub fn s() {}\npub fn s2() {}\n"),
            ("README.md", "two\n"),
        ];
        for (rel, text) in files {
            write(&fx.wt, rel, text);
            git_in(&fx.wt, &["add", "--", rel]);
        }
        git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
        fx.start("1").code(0);
        let pack = fx.pack(1);
        let section = section_of(&pack);
        let lines: Vec<&str> = section.lines().collect();
        assert_eq!(
            lines[2],
            "- changed: 4 indexed, 0 unknown, 2 removed, 1 not indexed",
            "{section}"
        );
        assert_eq!(lines[3], "- removed: src/d.rs", "{section}");
        assert_eq!(lines[4], "- removed: src/o.rs", "{section}");
        // The radius is that of `stapel q impact` on the four indexed paths.
        let out = stapel(&fx.wt)
            .args(["q", "impact", "src/n.rs", "src/b.rs", "src/p.rs", "src/s p.rs"])
            .env("HOME", &fx.home)
            .assert()
            .code(0);
        let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        assert_eq!(fx.radius(1), stdout);
        assert!(stdout.contains("dependent src/a.rs"), "{stdout}");
    }
}

/// The test files `tests/t1.rs` to `tests/t{n}.rs`; each reaches `src/b.rs`.
fn many_tests(n: usize) -> Vec<(String, String)> {
    (1..=n)
        .map(|i| (format!("tests/t{i}.rs"), "use demo::b::f;\n".to_string()))
        .collect()
}

/// The lines of the fenced block of `section`.
fn block_of(section: &str) -> Vec<&str> {
    let open = section.find("```\n").expect("no fenced block") + 4;
    let close = open + section[open..].find("```\n").expect("block not closed");
    section[open..close].lines().collect()
}

#[test]
fn line_limit() {
    // (extra test files, the key line, lines listed, lines left out)
    let cases: [(usize, Option<&str>, usize, usize); 4] = [
        (3, Some("radius_lines = 2"), 2, 3),
        (3, Some("radius_lines = 0"), 0, 5),
        (3, None, 5, 0),
        (43, None, 40, 5),
    ];
    for (extra, key, listed, left) in cases {
        let files = many_tests(extra);
        let refs: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let fx = Fixture::with_base(&refs);
        if let Some(key) = key {
            let path = fx.wt.join(".stapel/stapel.toml");
            let text = std::fs::read_to_string(&path).unwrap();
            std::fs::write(&path, format!("{text}\n[review]\n{key}\n")).unwrap();
        }
        fx.commit(&[("src/b.rs", "pub fn f() {}\npub fn g() {}\n")]);
        fx.start("1").code(0);
        let radius = fx.radius(1);
        let lines: Vec<&str> = radius.lines().collect();
        let total = listed + left;
        assert_eq!(lines.len(), total, "{key:?}: {radius}");
        let mut ordered: Vec<&str> = lines
            .iter()
            .copied()
            .filter(|l| !l.starts_with("dependent "))
            .collect();
        ordered.extend(lines.iter().copied().filter(|l| l.starts_with("dependent ")));
        let pack = fx.pack(1);
        let section = section_of(&pack);
        assert_eq!(block_of(section), ordered[..listed], "{key:?}: {section}");
        let left_out = format!("- left out: {left} of {total} lines\n");
        if left == 0 {
            assert!(!section.contains("left out"), "{key:?}: {section}");
        } else {
            assert!(section.contains(&format!("```\n{left_out}")), "{key:?}: {section}");
        }
    }
}

/// The library files of the fixture: `(record json files, library files)` of the common folder.
fn library_files(fx: &Fixture) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut records, mut libraries) = (Vec::new(), Vec::new());
    let root = fx._repo.path().join(".git/stapel/grammars");
    for folder in std::fs::read_dir(root).unwrap() {
        for entry in std::fs::read_dir(folder.unwrap().path()).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if !name.contains("rust") {
                continue;
            }
            if name.ends_with(".json") {
                records.push(path);
            } else {
                libraries.push(path);
            }
        }
    }
    (records, libraries)
}

/// The ticket files go into the base branch first, so they stay out of the diff.
fn settle(fx: &Fixture) {
    git_in(&fx.wt, &["add", "-A", ".stapel/tickets"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: ticket"]);
    git_in(fx._repo.path(), &["merge", "-q", "--ff-only", "ABC-1"]);
}

fn stderr_text(assert: assert_cmd::assert::Assert) -> String {
    String::from_utf8(assert.get_output().stderr.clone()).unwrap()
}

#[test]
fn radius_unknown() {
    let missing = "no grammar library for rust: run stapel grammar build";

    // The library is removed: the path is unknown, the command still writes the pack and exits 0.
    let fx = Fixture::new();
    settle(&fx);
    let (records, _) = library_files(&fx);
    assert!(!records.is_empty());
    for record in records {
        std::fs::remove_file(record).unwrap();
    }
    fx.commit(&[("src/b.rs", "pub fn f() {}\npub fn g() {}\n"), ("more.txt", "b\n")]);
    let err = stderr_text(fx.start("1").code(0));
    assert!(
        err.contains(&format!("stapel: review: radius unknown for 1 paths: {missing}\n")),
        "{err}"
    );
    assert!(!err.lines().any(|l| l.starts_with("index:")), "{err}");
    let pack = fx.pack(1);
    let section = section_of(&pack);
    let lines: Vec<&str> = section.lines().collect();
    assert_eq!(
        lines[2],
        "- changed: 0 indexed, 1 unknown, 0 removed, 1 not indexed",
        "{section}"
    );
    assert_eq!(lines[3], format!("- radius unknown for 1 paths: {missing}"), "{section}");
    assert_eq!(lines[4], "- no changed path is indexed", "{section}");
    assert!(fx.radius(1).contains(&format!("- radius unknown for 1 paths: {missing}\n")));

    // A first run with a radius, a second run of the round after the library is removed.
    let fx = Fixture::new();
    fx.commit(&[("src/b.rs", "pub fn f() {}\npub fn g() {}\n")]);
    fx.start("1").code(0);
    assert!(fx.radius(1).contains("dependent src/a.rs"));
    let (records, _) = library_files(&fx);
    for record in records {
        std::fs::remove_file(record).unwrap();
    }
    fx.start("1").code(0);
    let radius = fx.radius(1);
    assert!(radius.contains(&format!("- radius unknown for 1 paths: {missing}\n")), "{radius}");
    assert!(!radius.contains("src/a.rs") && !radius.contains("tests/t.rs"), "{radius}");
    assert!(!fx.pack(1).contains("src/a.rs"), "{}", fx.pack(1));

    // A library file of another content: the refusal of STP-44 is the reason.
    let fx = Fixture::new();
    settle(&fx);
    let (_, libraries) = library_files(&fx);
    assert!(!libraries.is_empty());
    for library in libraries {
        std::fs::write(library, "other content\n").unwrap();
    }
    fx.commit(&[("src/b.rs", "pub fn f() {}\npub fn g() {}\n")]);
    let err = stderr_text(fx.start("1").code(0));
    let line = err
        .lines()
        .find(|l| l.starts_with("stapel: review: radius unknown for 1 paths: grammar library "))
        .unwrap_or_else(|| panic!("{err}"));
    assert!(
        line.ends_with("refused: content hash differs from its record; run stapel grammar build"),
        "{line}"
    );
    let reason = line.strip_prefix("stapel: review: radius unknown for 1 paths: ").unwrap();
    let pack = fx.pack(1);
    let section = section_of(&pack);
    assert!(section.contains(&format!("\n- radius unknown for 1 paths: {reason}\n")), "{section}");
    assert!(section.contains("- changed: 0 indexed, 1 unknown, 0 removed, 0 not indexed\n"), "{section}");

    // The index folder cannot be made: a regular file is tracked at `.stapel/index`.
    let fx = Fixture::new();
    write(&fx.wt, ".stapel/index", "not a folder\n");
    git_in(&fx.wt, &["add", "-f", ".stapel/index"]);
    fx.commit(&[("src/b.rs", "pub fn f() {}\npub fn g() {}\n")]);
    let err = stderr_text(fx.start("1").code(0));
    assert!(!err.lines().any(|l| l.starts_with("index:")), "{err}");
    let line = err
        .lines()
        .find(|l| l.starts_with("stapel: review: radius unknown: "))
        .unwrap_or_else(|| panic!("{err}"));
    let reason = line.strip_prefix("stapel: review: radius unknown: ").unwrap();
    assert!(!reason.is_empty(), "{line}");
    assert_eq!(
        section_of(&fx.pack(1)),
        format!("## Blast radius\n\n- radius unknown: {reason}\n\n")
    );
    assert_eq!(fx.radius(1), format!("- radius unknown: {reason}\n"));
}

#[test]
fn unknown_beside_a_radius() {
    use std::os::unix::fs::PermissionsExt;
    let missing = "no grammar library for rust: run stapel grammar build";
    let fx = Fixture::new();
    // A TypeScript file and the test that imports it go into the base branch with the ticket files.
    write(&fx.wt, "web/util.ts", "export function u() {}\n");
    write(&fx.wt, "web/util.test.ts", "import { u } from './util';\n");
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: base files"]);
    git_in(fx._repo.path(), &["merge", "-q", "--ff-only", "ABC-1"]);
    // The typescript library comes from the dev-dependency through a fake cargo of this test.
    let ext = if cfg!(target_os = "macos") { "dylib" } else { "so" };
    let deps = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let bin = fx._scratch.path().join("tsbin");
    std::fs::create_dir_all(&bin).unwrap();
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
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    stapel(fx._repo.path())
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &fx.home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    // The rust library is removed; the typescript library stays.
    let (records, _) = library_files(&fx);
    assert!(!records.is_empty());
    for record in records {
        std::fs::remove_file(record).unwrap();
    }
    fx.commit(&[
        ("src/b.rs", "pub fn f() {}\npub fn g() {}\n"),
        ("web/util.ts", "export function u() {}\nexport function v() {}\n"),
    ]);
    let err = stderr_text(fx.start("1").code(0));
    assert!(
        err.contains(&format!("stapel: review: radius unknown for 1 paths: {missing}\n")),
        "{err}"
    );
    let pack = fx.pack(1);
    let section = section_of(&pack);
    let lines: Vec<&str> = section.lines().collect();
    assert_eq!(
        lines[2],
        "- changed: 1 indexed, 1 unknown, 0 removed, 0 not indexed",
        "{section}"
    );
    assert_eq!(lines[3], format!("- radius unknown for 1 paths: {missing}"), "{section}");
    assert!(lines[4].starts_with("- radius: "), "{section}");
    assert_eq!(block_of(section), ["test web/util.test.ts"], "{section}");
    assert_eq!(
        fx.radius(1),
        format!("- radius unknown for 1 paths: {missing}\ntest web/util.test.ts\n")
    );
}

#[test]
fn radius_lines_setting() {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let path = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&path).unwrap();
    for value in ["-1", "10001", "\"4\"", "1.5"] {
        std::fs::write(&path, format!("{base}\n[review]\nradius_lines = {value}\n")).unwrap();
        let out = stapel(dir).arg("next").output().unwrap();
        assert_eq!(out.status.code(), Some(1), "radius_lines = {value}: {out:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("review.radius_lines must be a whole number from 0 to 10000"),
            "radius_lines = {value}: {stderr}"
        );
    }
    std::fs::write(&path, format!("{base}\n[review]\nother = 1\n")).unwrap();
    let out = stapel(dir).arg("next").output().unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown field"), "{out:?}");
    for value in ["0", "40", "10000"] {
        std::fs::write(&path, format!("{base}\n[review]\nradius_lines = {value}\n")).unwrap();
        let out = stapel(dir).arg("status").output().unwrap();
        assert!(out.status.success(), "radius_lines = {value}: {out:?}");
    }
}

#[test]
fn pyramid_checks_the_setting() {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let path = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&path).unwrap();
    let cases = [
        ("[review]\nradius_lines = -1\n", "review.radius_lines must be a whole number from 0 to 10000"),
        ("[review]\nother = 1\n", "unknown field"),
    ];
    for (text, message) in cases {
        std::fs::write(&path, format!("{base}\n{text}")).unwrap();
        for args in [&["pyramid"][..], &["pyramid", "--list"][..]] {
            let out = stapel(dir).args(args).output().unwrap();
            assert_eq!(out.status.code(), Some(1), "{args:?} {text}: {out:?}");
            assert!(
                String::from_utf8_lossy(&out.stderr).contains(message),
                "{args:?} {text}: {out:?}"
            );
            assert!(out.stdout.is_empty(), "{args:?} {text}: {out:?}");
        }
    }
    std::fs::write(&path, format!("{base}\n[review]\nradius_lines = 5\n")).unwrap();
    let out = stapel(dir).arg("pyramid").output().unwrap();
    assert!(
        !String::from_utf8_lossy(&out.stderr).contains("radius_lines"),
        "{out:?}"
    );
}

// AC-5 (CR3-1, XR3-4): `stapel pyramid` checks the configuration on each of its paths.
#[test]
fn pyramid_checks_every_path() {
    use std::os::unix::fs::PermissionsExt;
    let message = "review.radius_lines must be a whole number from 0 to 10000";
    let scratch = tempfile::tempdir().unwrap();
    // A stand-in cargo that logs each run, outside the repository.
    let log = scratch.path().join("log");
    let cargo = scratch.path().join("cargo");
    std::fs::write(&cargo, format!("#!/bin/sh\necho \"$@\" >> '{}'\nexit 0\n", log.display()))
        .unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();

    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let path = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&path).unwrap();

    // `--time` with a bad setting: refused, and the stand-in cargo does not run.
    std::fs::write(
        &path,
        format!(
            "{base}\n[check]\ncargo = \"{}\"\n\n[review]\nradius_lines = -1\n",
            cargo.display()
        ),
    )
    .unwrap();
    let out = stapel(dir).args(["pyramid", "--time"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains(message), "{out:?}");
    assert!(!log.exists(), "the build ran: {out:?}");

    // The junit runner with a bad setting: refused, and its command does not run.
    let ran = scratch.path().join("ran");
    std::fs::write(
        &path,
        format!(
            "{base}\n[check]\nrunner = \"junit\"\ncommand = \"touch {} {{file}}\"\nreport = \"junit.xml\"\n\n[review]\nradius_lines = -1\n",
            ran.display()
        ),
    )
    .unwrap();
    for args in [&["pyramid", "--time"][..], &["pyramid"][..]] {
        let out = stapel(dir).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{args:?}: {out:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains(message), "{args:?}: {out:?}");
        assert!(!ran.exists(), "{args:?}: the command ran: {out:?}");
    }

    // A valid configuration and none: exit 0 and the report.
    std::fs::write(&path, format!("{base}\n[review]\nradius_lines = 5\n")).unwrap();
    let out = stapel(dir).arg("pyramid").output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(!out.stdout.is_empty(), "{out:?}");
    std::fs::remove_file(&path).unwrap();
    let out = stapel(dir).arg("pyramid").output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(!out.stdout.is_empty(), "{out:?}");
}

#[test]
fn merge_pack_unchanged() {
    let fx = Fixture::new();
    let found = "{\"id\":\"R1-1\",\"stage\":\"code-review\",\"round\":1,\"severity\":\"LOW\",\"claim\":\"A claim.\",\"fate\":\"fixed\"}\n";
    fx.commit(&[
        ("src/b.rs", "pub fn f() {}\npub fn g() {}\n"),
        (".stapel/tickets/ABC-1/findings.jsonl", found),
    ]);
    // The base branch gains the close of another ticket; the ticket branch merges it.
    let main = fx._repo.path();
    let base = git_in(main, &["symbolic-ref", "--short", "HEAD"]).trim().to_string();
    let rel = ".stapel/tickets/ABC-0/state.json";
    write(
        main,
        rel,
        "{\"key\":\"ABC-0\",\"closed\":{\"by\":\"test-user\",\"at\":\"2026-01-02T10:00:00Z\",\"reason\":\"done\"}}",
    );
    git_in(main, &["add", rel]);
    git_in(main, &["commit", "-q", "-m", "close"]);
    git_in(&fx.wt, &["merge", "-q", "--no-edit", &base]);

    fx.start("merge").code(0);
    let folder = fx.wt.join(".stapel/scratch/review/ABC-1-rmerge");
    let pack = std::fs::read_to_string(folder.join("pack.md")).unwrap();
    assert!(folder.join("merge.patch").is_file());
    assert!(!pack.contains("## Blast radius"), "{pack}");
    assert!(!folder.join("radius.md").exists());

    // Round 2 holds the section as round 1 does.
    fx.start("1").code(0);
    let first = fx.pack(1);
    fx.start("2").code(0);
    let first = section_of(&first).replace("ABC-1-r1", "ABC-1-r2");
    assert_eq!(section_of(&fx.pack(2)), first);
    assert!(fx.folder(2).join("radius.md").is_file());
}

// AC-9: after `stapel init` the three agent files that read `pack.md` each hold one line that names the
// section `Blast radius`, `pack.md` and `radius.md`, and says it lists the files and tests the diff reaches.
#[test]
fn agents_read_the_radius() {
    let repo = common::git_repo();
    let dir = repo.path();
    stapel(dir).args(["init", "--prefix", "ABC"]).assert().success();
    for name in ["stapel-reviewer", "stapel-external-reviewer", "stapel-drift"] {
        let text = std::fs::read_to_string(dir.join(format!(".claude/agents/{name}.md"))).unwrap();
        let lines: Vec<&str> = text.lines().filter(|l| l.contains("Blast radius")).collect();
        assert_eq!(lines.len(), 1, "{name}: {lines:?}");
        let line = lines[0];
        assert!(line.contains("pack.md"), "{name}: {line}");
        assert!(line.contains("radius.md"), "{name}: {line}");
        assert!(line.contains("files") && line.contains("tests"), "{name}: {line}");
    }
}
