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
