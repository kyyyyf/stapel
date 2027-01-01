//! STP-60: `stapel places KEY PATH...` writes the places block into the Frame.
//! The library comes from the dev-dependency `stapel-grammar-rust`; a fake `cargo` on `PATH` copies it where
//! `stapel grammar build` looks, so no test runs a nested cargo build (STP-4).

mod common;

use common::{git_in, set_section, stapel, stapel_repo, write};
use std::path::{Path, PathBuf};

use stapel_testkit::fake_cargo_path;

const SPEC: &str = "**Terms**\n\n- **Widget**: a thing.\n\n| № | Criterion | Test |\n|---|---|---|\n\
| AC-1 | first criterion | `t::a` |\n\n**Guarantees**\n\n- A widget stays whole.";

const FRAME: &str = "### Frame\n\n\
    **Problem.** The thing.\n\n\
    **Promise.** One item.\n\n\
    ### Decisions\n\n\
    - after the Frame.";

/// The fixture: a repository with a Rust package (`tests/t.rs` reaches `src/b.rs`; `src/a.rs` uses it and is
/// committed in the base only when `a_in_base`), the grammar library built in its common folder, and the
/// linked worktree of ticket ABC-1 made by `stapel new`, with a Spec and a Frame, committed.
struct Fixture {
    _repo: tempfile::TempDir,
    _scratch: tempfile::TempDir,
    wt: PathBuf,
    home: PathBuf,
}

impl Fixture {
    fn new(a_in_base: bool) -> Fixture {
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
        if a_in_base {
            write(dir, "src/a.rs", "use crate::b;\n");
        }
        write(dir, "src/b.rs", "pub fn f() {}\n");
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
        set_section(&wt, "ABC-1", "Description", FRAME);
        git_in(&wt, &["add", "-A"]);
        git_in(&wt, &["commit", "-q", "-m", "ABC-1: ticket"]);
        Fixture {
            _repo: repo,
            _scratch: scratch,
            wt,
            home,
        }
    }

    fn ticket(&self) -> String {
        std::fs::read_to_string(self.wt.join(".stapel/tickets/ABC-1/ticket.md")).unwrap()
    }
}

fn golden() -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/places_block.md"))
        .unwrap()
}

#[test]
fn writes_block() {
    // `src/a.rs` is a new file that the commit does not hold.
    let fx = Fixture::new(false);
    write(&fx.wt, "src/a.rs", "use crate::b;\n");
    let before = fx.ticket();
    let out = stapel(&fx.wt)
        .args(["places", "ABC-1", "src/b.rs"])
        .env("HOME", &fx.home)
        .assert()
        .code(0);
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert_eq!(
        stdout,
        "places: 1 places written to .stapel/tickets/ABC-1/ticket.md\n"
    );
    let anchor = "**Promise.** One item.\n\n### Decisions\n";
    assert!(before.contains(anchor), "{before}");
    let expected = before.replacen(
        anchor,
        &format!("**Promise.** One item.\n\n{}\n### Decisions\n", golden()),
        1,
    );
    assert_eq!(fx.ticket(), expected);
}

#[test]
fn same_as_pack() {
    let fx = Fixture::new(true);
    write(&fx.wt, "src/b.rs", "pub fn f() {}\npub fn g() {}\n");
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: change"]);
    stapel(&fx.wt)
        .args(["review", "start", "ABC-1", "--round", "1"])
        .env("HOME", &fx.home)
        .assert()
        .code(0);
    let pack = std::fs::read_to_string(
        fx.wt.join(".stapel/scratch/review/ABC-1-r1/pack.md"),
    )
    .unwrap();
    stapel(&fx.wt)
        .args(["places", "ABC-1", "src/b.rs"])
        .env("HOME", &fx.home)
        .assert()
        .code(0);
    let ticket = fx.ticket();

    // The block: from the `- radius:` line to the line before the end marker.
    let from = ticket.find("- radius:").expect("no radius line in the block");
    let to = ticket.find("<!-- stapel:places:end -->").expect("no end marker");
    let block = &ticket[from..to];

    // The pack: from the `- radius:` line to the closing fence, without the `- full list:` line.
    let from = pack.find("- radius:").expect("no radius line in the pack");
    let open = from + pack[from..].find("```\n").expect("no fence");
    let close = open + 4 + pack[open + 4..].find("```\n").expect("fence not closed") + 4;
    let section: String = pack[from..close]
        .split_inclusive('\n')
        .filter(|l| !l.starts_with("- full list:"))
        .collect();
    assert_eq!(block, section);
}

#[test]
fn rerun_replaces() {
    const BEGIN: &str = "<!-- stapel:places:begin -->";
    const END: &str = "<!-- stapel:places:end -->";
    // The text outside the block, and the block itself.
    fn split(text: &str) -> (String, String) {
        assert_eq!(text.matches(BEGIN).count(), 1, "{text}");
        assert_eq!(text.matches(END).count(), 1, "{text}");
        let from = text.find(BEGIN).unwrap();
        let to = text.find(END).unwrap() + END.len();
        (
            format!("{}{}", &text[..from], &text[to..]),
            text[from..to].to_string(),
        )
    }
    let fx = Fixture::new(true);
    write(&fx.wt, "src/c.rs", "use crate::b;\n");
    let run = |dir: &Path, paths: &[&str]| {
        let mut args = vec!["places", "ABC-1"];
        args.extend_from_slice(paths);
        stapel(dir)
            .args(args)
            .env("HOME", &fx.home)
            .assert()
            .code(0);
    };
    run(&fx.wt, &["src/b.rs"]);
    let (outside, _) = split(&fx.ticket());

    run(&fx.wt, &["./src/c.rs", "src/b.rs", "src/c.rs"]);
    let (outside_again, block) = split(&fx.ticket());
    assert_eq!(outside_again, outside);
    let lines: Vec<&str> = block
        .lines()
        .filter(|l| l.starts_with("- place: "))
        .collect();
    assert_eq!(lines, ["- place: src/c.rs", "- place: src/b.rs"], "{block}");

    // From the folder `src`, a PATH is read from there.
    run(&fx.wt.join("src"), &["c.rs"]);
    let (outside_src, block) = split(&fx.ticket());
    assert_eq!(outside_src, outside);
    assert!(block.contains("- places: 1 indexed"), "{block}");
    assert!(block.contains("- place: src/c.rs\n"), "{block}");
    assert!(!block.contains("- place: src/b.rs"), "{block}");

    // A block moved by hand inside the Frame is replaced where it stands.
    let text = fx.ticket();
    let (_, block) = split(&text);
    let without = text.replacen(&format!("\n{block}\n"), "", 1);
    let anchor = "**Problem.** The thing.\n\n";
    assert!(without.contains(anchor), "{without}");
    let moved = without.replacen(anchor, &format!("{anchor}{block}\n\n"), 1);
    std::fs::write(fx.wt.join(".stapel/tickets/ABC-1/ticket.md"), &moved).unwrap();
    run(&fx.wt, &["src/b.rs"]);
    let after = fx.ticket();
    let (outside_moved, block) = split(&after);
    assert_eq!(outside_moved, split(&moved).0);
    assert!(block.contains("- place: src/b.rs\n"), "{block}");
    assert!(
        after.find(BEGIN).unwrap() < after.find("**Promise.**").unwrap(),
        "{after}"
    );
}

#[test]
fn new_path() {
    const BEGIN: &str = "<!-- stapel:places:begin -->";
    const END: &str = "<!-- stapel:places:end -->";
    let fx = Fixture::new(true);
    let block_after = |paths: &[&str]| -> String {
        let mut args = vec!["places", "ABC-1"];
        args.extend_from_slice(paths);
        stapel(&fx.wt)
            .args(args)
            .env("HOME", &fx.home)
            .assert()
            .code(0);
        let text = fx.ticket();
        let from = text.find(BEGIN).unwrap();
        let to = text.find(END).unwrap() + END.len();
        text[from..to].to_string()
    };

    // One new and one existing place: the radius is that of the existing one.
    let block = block_after(&["src/b.rs", "src/missing.rs"]);
    assert!(
        block.contains("- places: 1 indexed, 0 unknown, 1 new, 0 not indexed\n"),
        "{block}"
    );
    assert!(block.contains("- place: src/b.rs\n"), "{block}");
    assert!(block.contains("- new: src/missing.rs\n"), "{block}");
    assert!(block.contains("- radius:"), "{block}");
    assert!(!block.contains("- no place is indexed"), "{block}");

    // Only new places: no radius at all.
    let block = block_after(&["src/x.rs", "src/y.rs"]);
    assert!(
        block.contains("- places: 0 indexed, 0 unknown, 2 new, 0 not indexed\n"),
        "{block}"
    );
    assert!(
        block.contains("- new: src/x.rs\n- new: src/y.rs\n"),
        "{block}"
    );
    assert!(block.contains("- no place is indexed\n"), "{block}");
    assert!(!block.contains("- radius:"), "{block}");

    // A place whose file has no dependent.
    write(&fx.wt, "src/lonely.rs", "pub fn l() {}\n");
    let block = block_after(&["src/lonely.rs"]);
    assert!(
        block.contains("- places: 1 indexed, 0 unknown, 0 new, 0 not indexed\n"),
        "{block}"
    );
    assert!(
        block.contains("- nothing depends on the places\n"),
        "{block}"
    );
    assert!(!block.contains("- radius:"), "{block}");
}

#[test]
fn block_limit() {
    // (the key line, lines listed, lines left out); the radius of `src/b.rs` has 5 lines: `src/a.rs`,
    // `tests/t.rs` and three more test files.
    let cases: [(Option<&str>, usize, usize); 3] = [
        (Some("radius_lines = 2"), 2, 3),
        (Some("radius_lines = 0"), 0, 5),
        (None, 5, 0),
    ];
    for (key, listed, left) in cases {
        let fx = Fixture::new(true);
        for i in 1..=3 {
            write(&fx.wt, &format!("tests/t{i}.rs"), "use demo::b::f;\n");
        }
        if let Some(key) = key {
            let path = fx.wt.join(".stapel/stapel.toml");
            let text = std::fs::read_to_string(&path).unwrap();
            std::fs::write(&path, format!("{text}\n[review]\n{key}\n")).unwrap();
        }
        stapel(&fx.wt)
            .args(["places", "ABC-1", "src/b.rs"])
            .env("HOME", &fx.home)
            .assert()
            .code(0);
        let ticket = fx.ticket();
        let from = ticket.find("<!-- stapel:places:begin -->").unwrap();
        let to = ticket.find("<!-- stapel:places:end -->").unwrap();
        let block = &ticket[from..to];
        let open = block.find("```\n").expect("no fenced block") + 4;
        let close = open + block[open..].find("```\n").expect("block not closed");
        let lines: Vec<&str> = block[open..close].lines().collect();
        assert_eq!(lines.len(), listed, "{key:?}: {block}");
        // Tests first, then the dependents.
        let tests_first = lines
            .iter()
            .take_while(|l| !l.starts_with("dependent "))
            .count();
        assert!(
            lines[tests_first..].iter().all(|l| l.starts_with("dependent ")),
            "{key:?}: {block}"
        );
        let total = listed + left;
        let left_out = format!("- left out: {left} of {total} lines\n");
        if left == 0 {
            assert!(!block.contains("left out"), "{key:?}: {block}");
        } else {
            assert!(block.contains(&format!("```\n{left_out}")), "{key:?}: {block}");
        }
        assert!(block.contains("- radius: "), "{key:?}: {block}");
    }
}

#[test]
fn radius_unknown() {
    const BEGIN: &str = "<!-- stapel:places:begin -->";
    const END: &str = "<!-- stapel:places:end -->";
    let missing = "no grammar library for rust: run stapel grammar build";
    let block_of = |fx: &Fixture| -> String {
        let text = fx.ticket();
        let from = text.find(BEGIN).unwrap();
        let to = text.find(END).unwrap() + END.len();
        text[from..to].to_string()
    };
    let stderr_of = |assert: assert_cmd::assert::Assert| -> String {
        String::from_utf8(assert.get_output().stderr.clone()).unwrap()
    };

    // The library record is removed: the place is unknown, the block says so, the exit code is 0.
    let fx = Fixture::new(true);
    let grammars = fx._repo.path().join(".git/stapel/grammars");
    let mut removed = 0;
    for folder in std::fs::read_dir(&grammars).unwrap() {
        for entry in std::fs::read_dir(folder.unwrap().path()).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if name.contains("rust") && name.ends_with(".json") {
                std::fs::remove_file(path).unwrap();
                removed += 1;
            }
        }
    }
    assert!(removed > 0);
    let err = stderr_of(
        stapel(&fx.wt)
            .args(["places", "ABC-1", "src/b.rs"])
            .env("HOME", &fx.home)
            .assert()
            .code(0),
    );
    assert!(
        err.contains(&format!("stapel: places: radius unknown for 1 paths: {missing}\n")),
        "{err}"
    );
    let block = block_of(&fx);
    assert!(
        block.contains("- places: 0 indexed, 1 unknown, 0 new, 0 not indexed\n"),
        "{block}"
    );
    assert!(
        block.contains(&format!("- radius unknown for 1 paths: {missing}\n- no place is indexed\n")),
        "{block}"
    );

    // The index folder cannot be made: a regular file is tracked at `.stapel/index`.
    let fx = Fixture::new(true);
    write(&fx.wt, ".stapel/index", "not a folder\n");
    git_in(&fx.wt, &["add", "-f", ".stapel/index"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: index file"]);
    let err = stderr_of(
        stapel(&fx.wt)
            .args(["places", "ABC-1", "src/b.rs"])
            .env("HOME", &fx.home)
            .assert()
            .code(0),
    );
    let line = err
        .lines()
        .find(|l| l.starts_with("stapel: places: radius unknown: "))
        .unwrap_or_else(|| panic!("{err}"));
    let reason = line.strip_prefix("stapel: places: radius unknown: ").unwrap();
    assert!(!reason.is_empty() && !reason.contains('\n'), "{line}");
    let block = block_of(&fx);
    assert!(
        block.contains("- places: 0 indexed, 0 unknown, 0 new, 1 not indexed\n"),
        "{block}"
    );
    assert!(block.contains("- place: src/b.rs\n"), "{block}");
    assert!(
        block.contains(&format!("- radius unknown: {reason}\n{END}")),
        "{block}"
    );
    assert!(!block.contains("- no place is indexed"), "{block}");
}

#[test]
fn refusals() {
    const BEGIN: &str = "<!-- stapel:places:begin -->";
    const END: &str = "<!-- stapel:places:end -->";
    let ticket_file = |fx: &Fixture| fx.wt.join(".stapel/tickets/ABC-1/ticket.md");
    // Runs `stapel places` from `cwd`: exit 2, `needle` in the message, ticket.md byte for byte as before.
    let refused = |fx: &Fixture, cwd: &Path, args: &[&str], needle: &str| {
        let before = std::fs::read(ticket_file(fx)).unwrap();
        let out = stapel(cwd)
            .arg("places")
            .args(args)
            .env("HOME", &fx.home)
            .assert()
            .code(2);
        let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        assert!(err.contains(needle), "{args:?}: {err}");
        assert_eq!(std::fs::read(ticket_file(fx)).unwrap(), before, "{args:?}");
    };

    let fx = Fixture::new(true);
    let wt = fx.wt.clone();
    refused(&fx, &wt, &["ABC-9", "src/b.rs"], "no ticket ABC-9");
    refused(&fx, &wt, &["ABC-1", "/etc/passwd"], "absolute");
    refused(&fx, &wt, &["ABC-1", "src/../src/b.rs"], "..");
    refused(&fx, &wt, &["ABC-1", "../x"], "..");
    refused(&fx, &wt, &["ABC-1", "."], "'.'");
    refused(&fx, &wt, &["ABC-1", "src"], "folder");
    refused(&fx, &wt, &["ABC-1", "src/b.rs", "src/a\nb.rs"], "control character");
    refused(&fx, &wt, &["ABC-1", "src/a\tb.rs"], "control character");
    // A refused path among good ones changes nothing.
    refused(&fx, &wt, &["ABC-1", "src/b.rs", "/abs"], "absolute");
    // No PATH: clap refuses with exit 2.
    refused(&fx, &wt, &["ABC-1"], "PATH");

    // The ticket of another branch: ABC-2 is merged into the branch of ABC-1.
    stapel(fx._repo.path()).args(["new", "Second"]).assert().success();
    let second = fx._repo.path().join(".claude/worktrees/ABC-2");
    git_in(&second, &["add", "-A"]);
    git_in(&second, &["commit", "-q", "-m", "ABC-2: ticket"]);
    git_in(&fx.wt, &["merge", "-q", "--no-edit", "ABC-2"]);
    refused(&fx, &wt, &["ABC-2", "src/b.rs"], "ABC-1");

    // Broken markers: a lone marker, the end first, two blocks, a block outside the Frame.
    let fx = Fixture::new(true);
    let wt = fx.wt.clone();
    let good = format!("{BEGIN}\n- places: 0 indexed, 0 unknown, 0 new, 0 not indexed\n{END}\n");
    let original = fx.ticket();
    let anchor = "**Promise.** One item.\n";
    assert!(original.contains(anchor));
    let cases = [
        format!("{anchor}\n{BEGIN}\n"),
        format!("{anchor}\n{END}\n"),
        format!("{anchor}\n{END}\n{BEGIN}\n"),
        format!("{anchor}\n{good}\n{good}"),
    ];
    for replacement in cases {
        std::fs::write(ticket_file(&fx), original.replacen(anchor, &replacement, 1)).unwrap();
        refused(&fx, &wt, &["ABC-1", "src/b.rs"], "markers");
    }
    let outside = original.replacen("- after the Frame.", &format!("- after the Frame.\n\n{good}"), 1);
    assert_ne!(outside, original);
    std::fs::write(ticket_file(&fx), outside).unwrap();
    refused(&fx, &wt, &["ABC-1", "src/b.rs"], "markers");

    // No Frame: the Description has no `### Frame` heading.
    let fx = Fixture::new(true);
    let wt = fx.wt.clone();
    let text = fx.ticket().replacen("### Frame", "### Intro", 1);
    std::fs::write(ticket_file(&fx), text).unwrap();
    refused(&fx, &wt, &["ABC-1", "src/b.rs"], "no Frame");

    // A closed ticket.
    let fx = Fixture::new(true);
    let wt = fx.wt.clone();
    let state_file = fx.wt.join(".stapel/tickets/ABC-1/state.json");
    let mut state: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&state_file).unwrap()).unwrap();
    state["closed"] = serde_json::json!({"by": "t", "at": "2026-01-01T00:00:00Z", "reason": "done"});
    std::fs::write(&state_file, serde_json::to_string_pretty(&state).unwrap()).unwrap();
    refused(&fx, &wt, &["ABC-1", "src/b.rs"], "closed");
}

#[test]
fn lint_stale() {
    const BEGIN: &str = "<!-- stapel:places:begin -->";
    const END: &str = "<!-- stapel:places:end -->";
    const STALE: &str =
        "stapel: lint: the places block differs from the index; run stapel places again";
    const UNREADABLE: &str = "stapel: lint: the places block cannot be read";
    // The exit code, stdout and stderr of `stapel lint ABC-1`.
    let lint = |fx: &Fixture| -> (i32, String, String) {
        let out = stapel(&fx.wt)
            .args(["lint", "ABC-1"])
            .env("HOME", &fx.home)
            .output()
            .unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    };
    let ticket_file = |fx: &Fixture| fx.wt.join(".stapel/tickets/ABC-1/ticket.md");

    let fx = Fixture::new(false);
    write(&fx.wt, "src/a.rs", "use crate::b;\n");
    stapel(&fx.wt)
        .args(["places", "ABC-1", "src/b.rs"])
        .env("HOME", &fx.home)
        .assert()
        .code(0);
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: places"]);
    let (code, stdout, stderr) = lint(&fx);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(!stderr.contains("places block"), "{stderr}");

    // A new dependent of `src/b.rs`.
    write(&fx.wt, "tests/u.rs", "use demo::b::f;\n");
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: a dependent"]);
    let (code_after, stdout_after, stderr_after) = lint(&fx);
    assert_eq!(code_after, code);
    assert_eq!(stdout_after, stdout);
    assert_eq!(stderr_after.matches(STALE).count(), 1, "{stderr_after}");
    assert!(!stderr_after.contains(UNREADABLE), "{stderr_after}");

    // Broken markers: a lone begin marker.
    let good = std::fs::read_to_string(ticket_file(&fx)).unwrap();
    std::fs::write(ticket_file(&fx), good.replacen(&format!("{END}\n"), "", 1)).unwrap();
    let (code_broken, stdout_broken, stderr_broken) = lint(&fx);
    assert_eq!(code_broken, code);
    assert_eq!(stdout_broken, stdout);
    assert_eq!(stderr_broken.matches(UNREADABLE).count(), 1, "{stderr_broken}");
    assert!(!stderr_broken.contains(STALE), "{stderr_broken}");

    // A block with no place line.
    let from = good.find(BEGIN).unwrap();
    let to = good.find(END).unwrap() + END.len();
    let empty = format!("{BEGIN}\n- places: 0 indexed, 0 unknown, 0 new, 0 not indexed\n{END}");
    std::fs::write(
        ticket_file(&fx),
        format!("{}{empty}{}", &good[..from], &good[to..]),
    )
    .unwrap();
    let (code_empty, stdout_empty, stderr_empty) = lint(&fx);
    assert_eq!(code_empty, code);
    assert_eq!(stdout_empty, stdout);
    assert_eq!(stderr_empty.matches(UNREADABLE).count(), 1, "{stderr_empty}");
    assert!(!stderr_empty.contains(STALE), "{stderr_empty}");
}

#[test]
fn lint_quiet() {
    const STALE: &str =
        "stapel: lint: the places block differs from the index; run stapel places again";
    const UNREADABLE: &str = "stapel: lint: the places block cannot be read";
    let lint = |fx: &Fixture| -> (i32, String, String) {
        let out = stapel(&fx.wt)
            .args(["lint", "ABC-1"])
            .env("HOME", &fx.home)
            .output()
            .unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    };
    let quiet = |stderr: &str| {
        assert!(!stderr.contains(STALE), "{stderr}");
        assert!(!stderr.contains(UNREADABLE), "{stderr}");
    };

    // No block: nothing to compare.
    let fx = Fixture::new(false);
    let (code_none, stdout_none, stderr_none) = lint(&fx);
    quiet(&stderr_none);

    // A matching block: the same output as with no block.
    stapel(&fx.wt)
        .args(["places", "ABC-1", "src/b.rs"])
        .env("HOME", &fx.home)
        .assert()
        .code(0);
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: places"]);
    let (code, stdout, stderr) = lint(&fx);
    assert_eq!((code, &stdout), (code_none, &stdout_none));
    quiet(&stderr);

    // The block becomes stale, the ticket has no step commit: one warning.
    write(&fx.wt, "tests/u.rs", "use demo::b::f;\n");
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: a dependent"]);
    let (code_before, stdout_before, stderr_before) = lint(&fx);
    assert_eq!((code_before, &stdout_before), (code, &stdout));
    assert_eq!(stderr_before.matches(STALE).count(), 1, "{stderr_before}");

    // The same stale block after a RED commit of the ticket: no warning.
    write(&fx.wt, "tests/r.rs", "#[test]\nfn r() {}\n");
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1 step 1 RED: the test"]);
    let (_, _, stderr_red) = lint(&fx);
    quiet(&stderr_red);

    // A closed ticket with a stale block and no step commit: no warning.
    let fx = Fixture::new(false);
    stapel(&fx.wt)
        .args(["places", "ABC-1", "src/b.rs"])
        .env("HOME", &fx.home)
        .assert()
        .code(0);
    write(&fx.wt, "tests/u.rs", "use demo::b::f;\n");
    let state_file = fx.wt.join(".stapel/tickets/ABC-1/state.json");
    let mut state: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&state_file).unwrap()).unwrap();
    state["closed"] = serde_json::json!({"by": "t", "at": "2026-01-01T00:00:00Z", "reason": "done"});
    std::fs::write(&state_file, serde_json::to_string_pretty(&state).unwrap()).unwrap();
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: closed"]);
    let (_, _, stderr_closed) = lint(&fx);
    quiet(&stderr_closed);
}

#[test]
fn brief_leaves_block_out() {
    let fx = Fixture::new(false);
    set_section(&fx.wt, "ABC-1", "Plan", "Route: full, auto.\n\n1. One. Names AC-1.");
    let brief = |fx: &Fixture| -> String {
        let out = stapel(&fx.wt)
            .args(["brief", "ABC-1", "1"])
            .env("HOME", &fx.home)
            .assert()
            .code(0)
            .get_output()
            .stdout
            .clone();
        String::from_utf8(out).unwrap()
    };
    let without = brief(&fx);
    stapel(&fx.wt)
        .args(["places", "ABC-1", "src/b.rs"])
        .env("HOME", &fx.home)
        .assert()
        .code(0);
    let ticket = fx.ticket();
    assert!(ticket.contains("<!-- stapel:places:begin -->"), "{ticket}");
    assert!(ticket.contains("- place: src/b.rs"), "{ticket}");
    let with = brief(&fx);
    let frame = |text: &str| -> String {
        let from = text.find("## Frame").expect("a Frame part");
        let rest = &text[from + "## Frame".len()..];
        let to = rest.find("\n## ").unwrap_or(rest.len());
        rest[..to].to_string()
    };
    let (with, without) = (frame(&with), frame(&without));
    assert!(!with.contains("stapel:places"), "{with}");
    assert!(!with.contains("- place: src/b.rs"), "{with}");
    assert_eq!(with, without);
}

#[test]
fn brief_broken_markers() {
    let fx = Fixture::new(false);
    set_section(&fx.wt, "ABC-1", "Plan", "Route: full, auto.\n\n1. One. Names AC-1.");
    let begin = "<!-- stapel:places:begin -->";
    let end = "<!-- stapel:places:end -->";
    let cases: [(&str, String); 3] = [
        ("lone begin", format!("{begin}\n- place: src/b.rs")),
        ("end first", format!("{end}\n- place: src/b.rs\n{begin}")),
        ("indented", format!("  {begin}\n- place: src/b.rs\n  {end}")),
    ];
    for (name, block) in cases {
        let description = format!(
            "### Frame\n\n**Problem.** The thing.\n\n{block}\n\n**Promise.** One item.\n\n### Decisions\n\n- after the Frame."
        );
        set_section(&fx.wt, "ABC-1", "Description", &description);
        let out = stapel(&fx.wt)
            .args(["brief", "ABC-1", "1"])
            .env("HOME", &fx.home)
            .assert()
            .code(0)
            .get_output()
            .stdout
            .clone();
        let brief = String::from_utf8(out).unwrap();
        for line in block.lines() {
            assert!(brief.lines().any(|l| l == line), "{name}: missing {line:?}\n{brief}");
        }
        assert!(brief.contains("**Promise.** One item."), "{name}: {brief}");
    }
}

#[test]
fn skill_names_places() {
    let repo = common::git_repo();
    let dir = repo.path();
    stapel(dir).args(["init", "--prefix", "ABC"]).assert().success();
    let text = std::fs::read_to_string(dir.join(".claude/skills/stapel/SKILL.md")).unwrap();
    let lines = [
        "- Before the person confirms the Frame, run `stapel places KEY PATH...` with the paths the ticket changes; it writes the places and their radius into the Frame. [rule: frame-places]",
        "- The review and drift packs carry the blast radius of the diff in the section `## Blast radius` of pack.md; reviewers read it there.",
    ];
    for line in lines {
        assert!(text.lines().any(|l| l == line), "missing line: {line}");
    }
}

#[test]
fn refuses_legacy() {
    let ticket_file = |fx: &Fixture| fx.wt.join(".stapel/tickets/ABC-1/ticket.md");
    let state_file = |fx: &Fixture| fx.wt.join(".stapel/tickets/ABC-1/state.json");
    // Runs `stapel places` with `state` as state.json: exit 2, `needle` in the message, ticket.md unchanged.
    let refused = |state: &str, needle: &str| {
        let fx = Fixture::new(true);
        std::fs::write(state_file(&fx), state).unwrap();
        let before = std::fs::read(ticket_file(&fx)).unwrap();
        let out = stapel(&fx.wt)
            .args(["places", "ABC-1", "src/b.rs"])
            .env("HOME", &fx.home)
            .assert()
            .code(2);
        let err = String::from_utf8(out.get_output().stderr.clone()).unwrap();
        assert!(err.contains(needle), "{state}: {err}");
        assert_eq!(std::fs::read(ticket_file(&fx)).unwrap(), before, "{state}");
    };
    // A legacy (STP-1) state.json: an object with no schema_version.
    refused("{\"stage\": \"build\"}", "STP-1 format");
    // An unreadable state.json.
    refused("not json", "not valid JSON");
}

#[test]
fn lint_block_at_end() {
    const END: &str = "<!-- stapel:places:end -->";
    const STALE: &str =
        "stapel: lint: the places block differs from the index; run stapel places again";
    const UNREADABLE: &str = "stapel: lint: the places block cannot be read";
    let fx = Fixture::new(false);
    let ticket_file = fx.wt.join(".stapel/tickets/ABC-1/ticket.md");
    stapel(&fx.wt)
        .args(["places", "ABC-1", "src/b.rs"])
        .env("HOME", &fx.home)
        .assert()
        .code(0);
    // The Frame and the file end with the block, no newline after the end marker.
    let text = std::fs::read_to_string(&ticket_file).unwrap();
    let to = text.find(END).unwrap() + END.len();
    std::fs::write(&ticket_file, &text[..to]).unwrap();
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: places at the end"]);
    let out = stapel(&fx.wt)
        .args(["lint", "ABC-1"])
        .env("HOME", &fx.home)
        .output()
        .unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(!stderr.contains(STALE), "{stderr}");
    assert!(!stderr.contains(UNREADABLE), "{stderr}");
}

#[test]
fn inline_markers_lint() {
    const BEGIN: &str = "<!-- stapel:places:begin -->";
    const END: &str = "<!-- stapel:places:end -->";
    const STALE: &str =
        "stapel: lint: the places block differs from the index; run stapel places again";
    const UNREADABLE: &str = "stapel: lint: the places block cannot be read";
    let lint = |fx: &Fixture| -> String {
        let out = stapel(&fx.wt)
            .args(["lint", "ABC-1"])
            .env("HOME", &fx.home)
            .output()
            .unwrap();
        String::from_utf8(out.stderr).unwrap()
    };
    let quiet = |name: &str, stderr: &str| {
        assert!(!stderr.contains(STALE), "{name}: {stderr}");
        assert!(!stderr.contains(UNREADABLE), "{name}: {stderr}");
    };
    let named = format!("{SPEC}\n\nThe block sits between `{BEGIN}` and `{END}`.");

    // Both markers in running text of the Spec, no block.
    let fx = Fixture::new(false);
    set_section(&fx.wt, "ABC-1", "Spec", &named);
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: spec names the markers"]);
    quiet("running text, no block", &lint(&fx));

    // The same before a matching block.
    let fx = Fixture::new(false);
    stapel(&fx.wt)
        .args(["places", "ABC-1", "src/b.rs"])
        .env("HOME", &fx.home)
        .assert()
        .code(0);
    set_section(&fx.wt, "ABC-1", "Spec", &named);
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: spec names the markers"]);
    quiet("running text, matching block", &lint(&fx));

    // An indented pair only.
    let fx = Fixture::new(false);
    let description = format!(
        "### Frame\n\n**Problem.** The thing.\n\n  {BEGIN}\n  - place: src/b.rs\n  {END}\n\n**Promise.** One item.\n\n### Decisions\n\n- after the Frame."
    );
    set_section(&fx.wt, "ABC-1", "Description", &description);
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: indented pair"]);
    quiet("indented pair", &lint(&fx));
}

#[test]
fn inline_markers_before_block_lint() {
    const BEGIN: &str = "<!-- stapel:places:begin -->";
    const END: &str = "<!-- stapel:places:end -->";
    const STALE: &str =
        "stapel: lint: the places block differs from the index; run stapel places again";
    const UNREADABLE: &str = "stapel: lint: the places block cannot be read";
    let fx = Fixture::new(false);
    stapel(&fx.wt)
        .args(["places", "ABC-1", "src/b.rs"])
        .env("HOME", &fx.home)
        .assert()
        .code(0);
    // Both markers in running text of the Frame, above the matching block.
    let path = fx.wt.join(".stapel/tickets/ABC-1/ticket.md");
    let text = std::fs::read_to_string(&path).unwrap();
    let old = "**Problem.** The thing.";
    assert!(text.contains(old));
    let new = format!("**Problem.** The block sits between `{BEGIN}` and `{END}`.");
    std::fs::write(&path, text.replacen(old, &new, 1)).unwrap();
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: frame names the markers"]);
    let out = stapel(&fx.wt)
        .args(["lint", "ABC-1"])
        .env("HOME", &fx.home)
        .output()
        .unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(!stderr.contains(STALE), "{stderr}");
    assert!(!stderr.contains(UNREADABLE), "{stderr}");
}

#[test]
fn inline_markers_places() {
    const BEGIN: &str = "<!-- stapel:places:begin -->";
    const END: &str = "<!-- stapel:places:end -->";
    let frames = [
        (
            "running text",
            format!("**Problem.** It names `{BEGIN}` and `{END}` in a line."),
        ),
        (
            "indented pair",
            format!("  {BEGIN}\n  - place: src/old.rs\n  {END}"),
        ),
    ];
    // The text with the whole-line block cut out.
    let outside = |text: &str| -> String {
        let mut out = String::new();
        let mut inside = false;
        for line in text.split_inclusive('\n') {
            let bare = line.trim_end_matches('\n');
            if bare == BEGIN {
                inside = true;
            }
            if !inside {
                out.push_str(line);
            }
            if bare == END {
                inside = false;
            }
        }
        out
    };
    let whole = |text: &str, marker: &str| text.lines().filter(|l| *l == marker).count();
    for (name, kept) in frames {
        let fx = Fixture::new(false);
        let description = format!(
            "### Frame\n\n{kept}\n\n**Promise.** One item.\n\n### Decisions\n\n- after the Frame."
        );
        set_section(&fx.wt, "ABC-1", "Description", &description);
        git_in(&fx.wt, &["add", "-A"]);
        git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: frame"]);
        let run = |paths: &[&str]| {
            let mut args = vec!["places", "ABC-1"];
            args.extend_from_slice(paths);
            stapel(&fx.wt)
                .args(args)
                .env("HOME", &fx.home)
                .assert()
                .code(0);
        };

        run(&["src/b.rs"]);
        let first = fx.ticket();
        assert!(first.contains(&kept), "{name}: {first}");
        assert_eq!(whole(&first, BEGIN), 1, "{name}: {first}");
        assert_eq!(whole(&first, END), 1, "{name}: {first}");
        assert!(first.contains("- place: src/b.rs"), "{name}: {first}");
        let cut = outside(&first);
        assert!(cut.contains(&kept), "{name}: {cut}");
        assert!(cut.contains("**Promise.** One item."), "{name}: {cut}");

        run(&["src/b.rs", "src/new.rs"]);
        let second = fx.ticket();
        assert!(second.contains(&kept), "{name}: {second}");
        assert_eq!(whole(&second, BEGIN), 1, "{name}: {second}");
        assert!(second.contains("- new: src/new.rs"), "{name}: {second}");
        assert_eq!(outside(&second), cut, "{name}");
    }
}

#[test]
fn crlf_ticket() {
    const STALE: &str =
        "stapel: lint: the places block differs from the index; run stapel places again";
    const UNREADABLE: &str = "stapel: lint: the places block cannot be read";
    let fx = Fixture::new(false);
    let path = fx.wt.join(".stapel/tickets/ABC-1/ticket.md");
    let crlf = fx.ticket().replace("\r\n", "\n").replace('\n', "\r\n");
    std::fs::write(&path, &crlf).unwrap();
    let run = || {
        stapel(&fx.wt)
            .args(["places", "ABC-1", "src/b.rs"])
            .env("HOME", &fx.home)
            .assert()
            .code(0);
    };
    let only_crlf = |text: &str| {
        assert!(text.contains("<!-- stapel:places:begin -->\r\n"), "{text}");
        assert_eq!(text.matches('\n').count(), text.matches("\r\n").count(), "{text:?}");
    };
    run();
    let first = fx.ticket();
    only_crlf(&first);
    run();
    let second = fx.ticket();
    only_crlf(&second);
    assert_eq!(second, first);

    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: places"]);
    let out = stapel(&fx.wt)
        .args(["lint", "ABC-1"])
        .env("HOME", &fx.home)
        .output()
        .unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(!stderr.contains(STALE), "{stderr}");
    assert!(!stderr.contains(UNREADABLE), "{stderr}");
}

#[test]
fn fenced_markers() {
    const BEGIN: &str = "<!-- stapel:places:begin -->";
    const END: &str = "<!-- stapel:places:end -->";
    const STALE: &str =
        "stapel: lint: the places block differs from the index; run stapel places again";
    const UNREADABLE: &str = "stapel: lint: the places block cannot be read";
    let fence = format!("```\n{BEGIN}\n- place: src/old.rs\n{END}\n```");
    let whole = |text: &str, marker: &str| text.lines().filter(|l| *l == marker).count();
    let lint = |fx: &Fixture| -> String {
        let out = stapel(&fx.wt)
            .args(["lint", "ABC-1"])
            .env("HOME", &fx.home)
            .output()
            .unwrap();
        String::from_utf8(out.stderr).unwrap()
    };
    let brief = |fx: &Fixture| -> String {
        let out = stapel(&fx.wt)
            .args(["brief", "ABC-1", "1"])
            .env("HOME", &fx.home)
            .assert()
            .code(0)
            .get_output()
            .stdout
            .clone();
        String::from_utf8(out).unwrap()
    };
    let places = |fx: &Fixture| {
        stapel(&fx.wt)
            .args(["places", "ABC-1", "src/b.rs"])
            .env("HOME", &fx.home)
            .assert()
            .code(0);
    };
    let quiet = |name: &str, stderr: &str| {
        assert!(!stderr.contains(STALE), "{name}: {stderr}");
        assert!(!stderr.contains(UNREADABLE), "{name}: {stderr}");
    };

    // A fenced pair in the Spec, outside the Frame.
    let fx = Fixture::new(false);
    set_section(&fx.wt, "ABC-1", "Plan", "Route: full, auto.\n\n1. One. Names AC-1.");
    set_section(&fx.wt, "ABC-1", "Spec", &format!("{SPEC}\n\n{fence}"));
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: fenced pair"]);
    places(&fx);
    let ticket = fx.ticket();
    assert_eq!(whole(&ticket, BEGIN), 2, "{ticket}");
    assert!(ticket.contains("- place: src/b.rs"), "{ticket}");
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: places"]);
    quiet("fenced pair in the Spec", &lint(&fx));
    places(&fx);
    assert_eq!(fx.ticket(), ticket);

    // A fenced pair in the Frame, above the real block.
    let fx = Fixture::new(false);
    set_section(&fx.wt, "ABC-1", "Plan", "Route: full, auto.\n\n1. One. Names AC-1.");
    let description = format!(
        "### Frame\n\n**Problem.** The thing.\n\n{fence}\n\n**Promise.** One item.\n\n### Decisions\n\n- after the Frame."
    );
    set_section(&fx.wt, "ABC-1", "Description", &description);
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: fenced pair"]);
    places(&fx);
    let ticket = fx.ticket();
    assert_eq!(whole(&ticket, BEGIN), 2, "{ticket}");
    assert!(ticket.contains(&fence), "{ticket}");
    assert!(ticket.contains("- place: src/b.rs"), "{ticket}");
    git_in(&fx.wt, &["add", "-A"]);
    git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: places"]);
    quiet("fenced pair in the Frame", &lint(&fx));
    places(&fx);
    assert_eq!(fx.ticket(), ticket);
    let shown = brief(&fx);
    for line in fence.lines() {
        assert!(shown.lines().any(|l| l == line), "missing {line:?}\n{shown}");
    }
    let from = shown.find("## Frame").expect("a Frame part");
    let rest = &shown[from + "## Frame".len()..];
    let frame = &rest[..rest.find("\n## ").unwrap_or(rest.len())];
    assert!(!frame.contains("- place: src/b.rs"), "{frame}");
}

#[test]
fn frame_by_the_one_rule() {
    const BEGIN: &str = "<!-- stapel:places:begin -->";
    const END: &str = "<!-- stapel:places:end -->";
    const STALE: &str =
        "stapel: lint: the places block differs from the index; run stapel places again";
    const UNREADABLE: &str = "stapel: lint: the places block cannot be read";
    let fx = Fixture::new(false);
    set_section(&fx.wt, "ABC-1", "Plan", "Route: full, auto.\n\n1. One. Names AC-1.");
    let mut bad: Vec<String> = Vec::new();
    // Puts `description` into the ticket, runs `stapel places`, and checks that the block stands after
    // `after` (the last line of the Frame) and that the second run and the lint change nothing.
    let mut case = |name: &str, description: &str, after: &str, whole: usize| {
        set_section(&fx.wt, "ABC-1", "Description", description);
        git_in(&fx.wt, &["add", "-A"]);
        git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: frame", "--allow-empty"]);
        let run = || {
            stapel(&fx.wt)
                .args(["places", "ABC-1", "src/b.rs"])
                .env("HOME", &fx.home)
                .assert()
                .code(0);
        };
        run();
        let first = fx.ticket();
        if !first.contains(&format!("{after}\n\n{BEGIN}\n")) {
            bad.push(format!("{name}: the block is not after {after:?}\n{first}"));
        }
        let begins = first.lines().filter(|l| *l == BEGIN).count();
        if begins != whole {
            bad.push(format!("{name}: {begins} begin lines, want {whole}\n{first}"));
        }
        run();
        if fx.ticket() != first {
            bad.push(format!("{name}: the second run changed the ticket"));
        }
        git_in(&fx.wt, &["add", "-A"]);
        git_in(&fx.wt, &["commit", "-q", "-m", "ABC-1: places"]);
        let out = stapel(&fx.wt)
            .args(["lint", "ABC-1"])
            .env("HOME", &fx.home)
            .output()
            .unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        if stderr.contains(STALE) || stderr.contains(UNREADABLE) {
            bad.push(format!("{name}: the lint reads another block\n{stderr}"));
        }
    };

    // A `#` line in a Fence and in a Comment ends nothing.
    case(
        "heading lines in a Fence and a Comment",
        "### Frame\n\n**Problem.** The thing.\n\n```\n# x\n```\n\n<!--\n# y\n-->\n\n**Promise.** Last.\n\n### Decisions\n\nNo.",
        "**Promise.** Last.",
        1,
    );
    // A Heading with two blanks ends it.
    case(
        "a Heading with two blanks",
        "### Frame\n\n**Problem.** The thing.\n\n  ## Next\n\nNot here.",
        "**Problem.** The thing.",
        1,
    );
    // `#tag` is no Heading.
    case(
        "#tag",
        "### Frame\n\n**Problem.** The thing.\n\n#tag\n\n**Promise.** Last.",
        "**Promise.** Last.",
        1,
    );
    // A Frame heading in a Fence before the real one starts nothing.
    case(
        "Frame heading in a Fence",
        "```\n### Frame\n**Problem.** Fenced.\n```\n\n### Frame\n\n**Problem.** Real.\n\n### Decisions\n\nNo.",
        "**Problem.** Real.",
        1,
    );
    // A Frame heading in a Comment, and a title with a closing run.
    case(
        "Frame heading in a Comment, closing run",
        "<!--\n### Frame\n-->\n\n### Frame ###\n\n**Problem.** Real.",
        "**Problem.** Real.",
        1,
    );
    // A marker in a Comment of several lines is no marker: the block is new, the comment stays.
    // A marker line holds `-->`, so it closes a Comment: it can only be the last line of one.
    let comment = format!("<!--\n{BEGIN}\n\n<!--\n{END}");
    case(
        "markers in a Comment of several lines",
        &format!("### Frame\n\n**Problem.** The thing.\n\n{comment}\n\n**Promise.** Last."),
        "**Promise.** Last.",
        2,
    );
    if !fx.ticket().contains(&comment) {
        bad.push(format!("the Comment changed:\n{}", fx.ticket()));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n---\n"));
}
