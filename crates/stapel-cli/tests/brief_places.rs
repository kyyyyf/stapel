//! STP-62 AC-1: `stapel brief KEY STEP` prints the part `## Places` with the places the step names.

mod common;

use common::{repo_with_ticket, set_section, stapel};
use std::path::Path;

const GOLDEN: &str = "tests/golden/brief_places.txt";

const FRAME: &str = "### Frame\n\n\
    **Problem.** The thing.\n\n\
    <!-- stapel:places:begin -->\n\
    - places: 2 indexed, 0 unknown, 1 new, 0 not indexed\n\
    - place: src/a.rs\n\
    - place: src/b.rs\n\
    - new: src/c.rs\n\
    <!-- stapel:places:end -->\n\n\
    **Promise.** One item.";

const PLAN: &str = "1. One. Names AC-1 and changes `b.rs` and `src/c.rs`.";

const SPEC: &str = "| № | Criterion | Test |\n|---|---|---|\n\
    | AC-1 | One. | `brief_places::names_places` |";

// AC-1
#[test]
fn names_places() {
    let repo = repo_with_ticket();
    let dir: &Path = repo.path();
    set_section(dir, "ABC-1", "Description", FRAME);
    set_section(dir, "ABC-1", "Plan", PLAN);
    set_section(dir, "ABC-1", "Spec", SPEC);
    let out = stapel(dir)
        .args(["brief", "ABC-1", "1"])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    let golden =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(GOLDEN)).unwrap();
    assert_eq!(text, golden);
}

// AC-2
#[test]
fn shared_file_name() {
    fn places_part(frame_places: &str, plan: &str) -> String {
        let repo = repo_with_ticket();
        let dir: &Path = repo.path();
        let frame = format!(
            "### Frame\n\n**Problem.** The thing.\n\n\
             <!-- stapel:places:begin -->\n{frame_places}<!-- stapel:places:end -->\n\n\
             **Promise.** One item."
        );
        set_section(dir, "ABC-1", "Description", &frame);
        set_section(dir, "ABC-1", "Plan", plan);
        set_section(
            dir,
            "ABC-1",
            "Spec",
            "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | One. | `brief_places::shared_file_name` |",
        );
        let out = stapel(dir)
            .args(["brief", "ABC-1", "1"])
            .assert()
            .code(0)
            .get_output()
            .stdout
            .clone();
        let text = String::from_utf8(out).unwrap();
        let start = text.find("## Places\n").expect("part Places");
        let rest = &text[start..];
        let end = rest.find("\n\n").unwrap_or(rest.len());
        rest[..end].to_string()
    }

    // two places with one file name; a name twice and a path once
    let part = places_part(
        "- places: 2 indexed, 0 unknown, 0 new, 0 not indexed\n\
         - place: core/brief.rs\n- place: cli/brief.rs\n",
        "1. One. Names AC-1 and changes `brief.rs` and `brief.rs` and `cli/brief.rs`.",
    );
    assert_eq!(
        part,
        "## Places\n- place: core/brief.rs\n- place: cli/brief.rs\n\
         - impact: stapel q impact core/brief.rs cli/brief.rs"
    );

    // a place at the top and a place under src, both named by the file name
    let part = places_part(
        "- place: b.rs\n- place: src/b.rs\n",
        "1. One. Names AC-1 and changes `b.rs`.",
    );
    assert_eq!(
        part,
        "## Places\n- place: b.rs\n- place: src/b.rs\n- impact: stapel q impact b.rs src/b.rs"
    );
}

// AC-3
#[test]
fn no_place_named() {
    fn places_part(n: usize) -> String {
        let repo = repo_with_ticket();
        let dir: &Path = repo.path();
        let lines: String = (1..=n).map(|i| format!("- place: src/f{i}.rs\n")).collect();
        let frame = format!(
            "### Frame\n\n**Problem.** The thing.\n\n\
             <!-- stapel:places:begin -->\n- places: {n} indexed, 0 unknown, 0 new, 0 not indexed\n{lines}<!-- stapel:places:end -->\n\n\
             **Promise.** One item."
        );
        set_section(dir, "ABC-1", "Description", &frame);
        set_section(
            dir,
            "ABC-1",
            "Plan",
            "1. One. Names AC-1 and the test `brief_places::no_place_named`.",
        );
        set_section(
            dir,
            "ABC-1",
            "Spec",
            "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | One. | `brief_places::no_place_named` |",
        );
        let out = stapel(dir)
            .args(["brief", "ABC-1", "1"])
            .assert()
            .code(0)
            .get_output()
            .stdout
            .clone();
        let text = String::from_utf8(out).unwrap();
        let start = text.find("## Places\n").expect("part Places");
        let rest = &text[start..];
        let end = rest.find("\n\n").unwrap_or(rest.len());
        rest[..end].to_string()
    }

    let head = "## Places\n- the step names no place; the first places of the block:\n";
    let first = |k: usize| -> String {
        (1..=k)
            .map(|i| format!("- place: src/f{i}.rs\n"))
            .collect()
    };
    let impact = |k: usize| -> String {
        let paths: Vec<String> = (1..=k).map(|i| format!("src/f{i}.rs")).collect();
        format!("- impact: stapel q impact {}", paths.join(" "))
    };

    assert_eq!(
        places_part(12),
        format!("{head}{}- left out: 2 of 12 places\n{}", first(10), impact(10))
    );
    assert_eq!(places_part(3), format!("{head}{}{}", first(3), impact(3)));
    assert_eq!(places_part(10), format!("{head}{}{}", first(10), impact(10)));
}

// AC-4
#[test]
fn only_new_places() {
    let repo = repo_with_ticket();
    let dir: &Path = repo.path();
    let frame = "### Frame\n\n**Problem.** The thing.\n\n\
        <!-- stapel:places:begin -->\n\
        - places: 1 indexed, 0 unknown, 1 new, 0 not indexed\n\
        - place: src/a.rs\n\
        - new: src/c.rs\n\
        <!-- stapel:places:end -->\n\n\
        **Promise.** One item.";
    set_section(dir, "ABC-1", "Description", frame);
    set_section(
        dir,
        "ABC-1",
        "Plan",
        "1. One. Names AC-1 and creates `src/c.rs`.",
    );
    set_section(
        dir,
        "ABC-1",
        "Spec",
        "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | One. | `brief_places::only_new_places` |",
    );
    let out = stapel(dir)
        .args(["brief", "ABC-1", "1"])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    let start = text.find("## Places\n").expect("part Places");
    let rest = &text[start..];
    let end = rest.find("\n\n").unwrap_or(rest.len());
    assert_eq!(&rest[..end], "## Places\n- new: src/c.rs");
    assert!(!text.contains("- impact:"));
}

// AC-5
#[test]
fn radius_unknown() {
    fn places_part(unknown: &str) -> String {
        let repo = repo_with_ticket();
        let dir: &Path = repo.path();
        let frame = format!(
            "### Frame\n\n**Problem.** The thing.\n\n\
             <!-- stapel:places:begin -->\n- places: 1 indexed, 0 unknown, 0 new, 0 not indexed\n\
             - place: src/a.rs\n{unknown}\n<!-- stapel:places:end -->\n\n\
             **Promise.** One item."
        );
        set_section(dir, "ABC-1", "Description", &frame);
        set_section(
            dir,
            "ABC-1",
            "Plan",
            "1. One. Names AC-1 and changes `src/a.rs`.",
        );
        set_section(
            dir,
            "ABC-1",
            "Spec",
            "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | One. | `brief_places::radius_unknown` |",
        );
        let out = stapel(dir)
            .args(["brief", "ABC-1", "1"])
            .assert()
            .code(0)
            .get_output()
            .stdout
            .clone();
        let text = String::from_utf8(out).unwrap();
        let start = text.find("## Places\n").expect("part Places");
        let rest = &text[start..];
        let end = rest.find("\n\n").unwrap_or(rest.len());
        rest[..end].to_string()
    }

    for line in [
        "- radius unknown: no index",
        "- radius unknown for 1 paths: missing grammar library",
    ] {
        assert_eq!(
            places_part(line),
            format!("## Places\n- place: src/a.rs\n{line}\n- impact: stapel q impact src/a.rs")
        );
    }
}

// AC-6
#[test]
fn no_block_no_part() {
    fn brief_text(frame: &str) -> String {
        let repo = repo_with_ticket();
        let dir: &Path = repo.path();
        set_section(dir, "ABC-1", "Description", frame);
        set_section(
            dir,
            "ABC-1",
            "Plan",
            "1. One. Names AC-1 and changes `src/a.rs`.",
        );
        set_section(
            dir,
            "ABC-1",
            "Spec",
            "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | One. | `brief_places::no_block_no_part` |",
        );
        let out = stapel(dir)
            .args(["brief", "ABC-1", "1"])
            .assert()
            .code(0)
            .get_output()
            .stdout
            .clone();
        String::from_utf8(out).unwrap()
    }
    let begin = "<!-- stapel:places:begin -->";
    let end = "<!-- stapel:places:end -->";
    let body = "- places: 1 indexed, 0 unknown, 0 new, 0 not indexed\n- place: src/a.rs\n";
    let wrap = |inner: &str| {
        format!("### Frame\n\n**Problem.** The thing.\n\n{inner}\n**Promise.** One item.")
    };
    let frames = [
        wrap(""),
        wrap(&format!("{begin}\n{body}")),
        wrap(&format!("{end}\n{body}{begin}\n")),
        wrap(&format!(" {begin}\n{body} {end}\n")),
        wrap(&format!("```\n{begin}\n{body}{end}\n```\n")),
        wrap(&format!("{begin}\n{body}{end}\n\n{begin}\n{body}{end}\n")),
        wrap(&format!("{begin}\n- radius unknown: x\n{end}\n")),
    ];
    for frame in &frames {
        let text = brief_text(frame);
        assert!(
            !text.lines().any(|l| l == "## Places"),
            "part Places for frame: {frame}"
        );
    }
}

// AC-7
#[test]
fn other_words() {
    fn places_part(plan: &str) -> String {
        let repo = repo_with_ticket();
        let dir: &Path = repo.path();
        let frame = "### Frame\n\n**Problem.** The thing.\n\n\
            <!-- stapel:places:begin -->\n\
            - places: 2 indexed, 0 unknown, 0 new, 0 not indexed\n\
            - place: src/a.rs\n\
            - place: b.rs\n\
            <!-- stapel:places:end -->\n\n\
            **Promise.** One item.";
        set_section(dir, "ABC-1", "Description", frame);
        set_section(dir, "ABC-1", "Plan", plan);
        set_section(
            dir,
            "ABC-1",
            "Spec",
            "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | One. | `brief_places::other_words` |",
        );
        let out = stapel(dir)
            .args(["brief", "ABC-1", "1"])
            .assert()
            .code(0)
            .get_output()
            .stdout
            .clone();
        let text = String::from_utf8(out).unwrap();
        let start = text.find("## Places\n").expect("part Places");
        let rest = &text[start..];
        let end = rest.find("\n\n").unwrap_or(rest.len());
        rest[..end].to_string()
    }

    // none of these words names a place: the step names no place
    assert_eq!(
        places_part(
            "1. One. Names AC-1 and changes `src/d.rs`, `src`, `rc/a.rs`, `a`, `./src/a.rs`, `a::run`."
        ),
        "## Places\n- the step names no place; the first places of the block:\n\
         - place: src/a.rs\n- place: b.rs\n- impact: stapel q impact src/a.rs b.rs"
    );
    // spaces inside the backticks are trimmed
    assert_eq!(
        places_part("1. One. Names AC-1 and changes `a`, `./src/a.rs` and ` b.rs `."),
        "## Places\n- place: b.rs\n- impact: stapel q impact b.rs"
    );
}

// AC-8
#[test]
fn command_quotes() {
    fn command_line(paths: &[&str]) -> String {
        let repo = repo_with_ticket();
        let dir: &Path = repo.path();
        let mut places = String::new();
        let mut plan = String::from("1. One. Names AC-1 and changes");
        for p in paths {
            places.push_str(&format!("- place: {p}\n"));
            plan.push_str(&format!(" `{p}`"));
        }
        let frame = format!(
            "### Frame\n\n**Problem.** The thing.\n\n\
             <!-- stapel:places:begin -->\n- places: 1 indexed, 0 unknown, 0 new, 0 not indexed\n\
             {places}<!-- stapel:places:end -->\n\n**Promise.** One item."
        );
        set_section(dir, "ABC-1", "Description", &frame);
        set_section(dir, "ABC-1", "Plan", &plan);
        set_section(
            dir,
            "ABC-1",
            "Spec",
            "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | One. | `brief_places::command_quotes` |",
        );
        let out = stapel(dir)
            .args(["brief", "ABC-1", "1"])
            .assert()
            .code(0)
            .get_output()
            .stdout
            .clone();
        let text = String::from_utf8(out).unwrap();
        text.lines()
            .find(|l| l.starts_with("- impact:"))
            .expect("impact line")
            .to_string()
    }

    assert_eq!(
        command_line(&["src/my file.rs"]),
        "- impact: stapel q impact 'src/my file.rs'"
    );
    assert_eq!(
        command_line(&["src/it's.rs"]),
        "- impact: stapel q impact 'src/it'\\''s.rs'"
    );
    assert_eq!(
        command_line(&["-x.rs"]),
        "- impact: stapel q impact -- -x.rs"
    );
    assert_eq!(
        command_line(&["src/a.rs", "-x.rs"]),
        "- impact: stapel q impact -- src/a.rs -x.rs"
    );
}

// AC-9
#[test]
fn size_counts_places() {
    let repo = repo_with_ticket();
    let dir: &Path = repo.path();
    let mut places = String::new();
    for k in 0..400 {
        places.push_str(&format!("- place: d{k:03}/m.rs\n"));
    }
    let frame = format!(
        "### Frame\n\n**Problem.** The thing.\n\n\
         <!-- stapel:places:begin -->\n- places: 400 indexed, 0 unknown, 0 new, 0 not indexed\n\
         {places}<!-- stapel:places:end -->\n\n**Promise.** One item."
    );
    set_section(dir, "ABC-1", "Description", &frame);
    set_section(dir, "ABC-1", "Plan", "1. One. Names AC-1 and changes `m.rs`.");
    set_section(
        dir,
        "ABC-1",
        "Spec",
        "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | One. | `brief_places::size_counts_places` |",
    );
    let out = stapel(dir)
        .args(["brief", "ABC-1", "1"])
        .assert()
        .get_output()
        .clone();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "");
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.starts_with("stapel: the brief of step 1 has "), "{err}");
    assert!(err.contains(", places "), "{err}");
}

// AC-11
#[test]
fn odd_block_lines() {
    let repo = repo_with_ticket();
    let dir: &Path = repo.path();
    let frame = "### Frame\n\n**Problem.** The thing.\n\n\
        <!-- stapel:places:begin -->\n\
        - places: 1 indexed, 0 unknown, 0 new, 0 not indexed\n\
        <!-- stapel:places:begin -->\n\
        - place: src/t.rs \n\
        <!-- stapel:places:end -->\n\n\
        **Promise.** One item.";
    set_section(dir, "ABC-1", "Description", frame);
    set_section(
        dir,
        "ABC-1",
        "Plan",
        "1. One. Names AC-1 and changes `src/t.rs` and `t.rs`.",
    );
    set_section(
        dir,
        "ABC-1",
        "Spec",
        "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | One. | `brief_places::odd_block_lines` |",
    );
    let out = stapel(dir)
        .args(["brief", "ABC-1", "1"])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    let start = text.find("## Places\n").expect("part Places");
    let rest = &text[start..];
    let end = rest.find("\n\n").unwrap_or(rest.len());
    assert_eq!(
        &rest[..end],
        "## Places\n- the step names no place; the first places of the block:\n- place: src/t.rs "
    );
    assert!(!text.contains("- impact:"));
}

// AC-10
#[test]
fn skill_and_builder_lines() {
    let repo = repo_with_ticket();
    let dir: &Path = repo.path();
    let skill = std::fs::read_to_string(dir.join(".claude/skills/stapel/SKILL.md")).unwrap();
    let builder = std::fs::read_to_string(dir.join(".claude/agents/stapel-builder.md")).unwrap();
    let skill_line = "- Each Plan step names the files it changes in backticks, by path or by file name; `stapel brief KEY STEP` lists the places of the block that the step names in its part `## Places`. [rule: step-names-files]";
    let builder_line = "The part `## Places` of the brief lists the places of your step from the places block of the Frame, and its line `- impact:` gives the command `stapel q impact` for their radius; run it from the top of the tree when you need the files and tests that depend on them.";
    assert!(skill.lines().any(|l| l == skill_line), "skill line missing");
    assert!(
        builder.lines().any(|l| l == builder_line),
        "builder line missing"
    );
}

// AC-12
#[test]
fn command_indexed_only() {
    fn part(paths: &[&str]) -> String {
        let repo = repo_with_ticket();
        let dir: &Path = repo.path();
        let mut places = String::new();
        let mut plan = String::from("1. One. Names AC-1 and changes");
        for p in paths {
            places.push_str(&format!("- place: {p}\n"));
            plan.push_str(&format!(" `{p}`"));
        }
        let frame = format!(
            "### Frame\n\n**Problem.** The thing.\n\n\
             <!-- stapel:places:begin -->\n- places: 1 indexed, 0 unknown, 0 new, 0 not indexed\n\
             {places}<!-- stapel:places:end -->\n\n**Promise.** One item."
        );
        set_section(dir, "ABC-1", "Description", &frame);
        set_section(dir, "ABC-1", "Plan", &plan);
        set_section(
            dir,
            "ABC-1",
            "Spec",
            "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | One. | `brief_places::command_indexed_only` |",
        );
        let out = stapel(dir)
            .args(["brief", "ABC-1", "1"])
            .assert()
            .code(0)
            .get_output()
            .stdout
            .clone();
        let text = String::from_utf8(out).unwrap();
        let start = text.find("## Places\n").expect("part Places");
        let rest = &text[start..];
        let end = rest.find("\n\n").unwrap_or(rest.len());
        rest[..end].to_string()
    }

    assert_eq!(
        part(&["notes/a.md", "src/b.rs", "web/c.tsx"]),
        "## Places\n- place: notes/a.md\n- place: src/b.rs\n- place: web/c.tsx\n\
         - impact: stapel q impact src/b.rs web/c.tsx"
    );
    assert_eq!(part(&["notes/a.md"]), "## Places\n- place: notes/a.md");
    assert_eq!(part(&["Makefile"]), "## Places\n- place: Makefile");
    assert_eq!(part(&["src/D.RS"]), "## Places\n- place: src/D.RS");
}

// AC-1, AC-5 (CR1-1)
#[test]
fn empty_word() {
    let repo = repo_with_ticket();
    let dir: &Path = repo.path();
    let frame = "### Frame\n\n**Problem.** The thing.\n\n\
        <!-- stapel:places:begin -->\n\
        - places: 3 indexed, 0 unknown, 0 new, 0 not indexed\n\
        - place: src/\n\
        - place: \n\
        - place: src/t.rs\n\
        <!-- stapel:places:end -->\n\n\
        **Promise.** One item.";
    set_section(dir, "ABC-1", "Description", frame);
    set_section(
        dir,
        "ABC-1",
        "Plan",
        "1. One. Names AC-1 and changes `` and `src/t.rs`.",
    );
    set_section(
        dir,
        "ABC-1",
        "Spec",
        "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | One. | `brief_places::empty_word` |",
    );
    let out = stapel(dir)
        .args(["brief", "ABC-1", "1"])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    let start = text.find("## Places\n").expect("part Places");
    let rest = &text[start..];
    let end = rest.find("\n\n").unwrap_or(rest.len());
    assert_eq!(
        &rest[..end],
        "## Places\n- place: src/t.rs\n- impact: stapel q impact src/t.rs"
    );
}

// AC-6 (CR1-3)
#[test]
fn next_counts_places() {
    fn next_line(ext: &str) -> String {
        let repo = repo_with_ticket();
        let dir: &Path = repo.path();
        let mut places = String::new();
        let mut plan = String::from("1. One. Names AC-1 and changes");
        for k in 0..170 {
            places.push_str(&format!("- place: d{k:03}/m.{ext}\n"));
            plan.push_str(&format!(" `d{k:03}/m.{ext}`"));
        }
        let frame = format!(
            "### Frame\n\n**Problem.** The thing.\n\n\
             <!-- stapel:places:begin -->\n- places: 170 indexed, 0 unknown, 0 new, 0 not indexed\n\
             {places}<!-- stapel:places:end -->\n\n**Promise.** One item."
        );
        set_section(dir, "ABC-1", "Description", &frame);
        set_section(dir, "ABC-1", "Plan", &plan);
        set_section(
            dir,
            "ABC-1",
            "Spec",
            "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | One. | `brief_places::next_counts_places` |",
        );
        for s in ["spec", "design", "proof", "plan"] {
            stapel(dir).args(["ok", s]).assert().success();
        }
        for args in [
            vec!["add", "-A"],
            vec![
                "-c",
                "user.name=test-user",
                "-c",
                "user.email=test-user@example.invalid",
                "commit",
                "-q",
                "-m",
                "initial",
            ],
        ] {
            common::git_in(dir, &args);
        }
        let out = stapel(dir)
            .arg("next")
            .assert()
            .code(0)
            .get_output()
            .stdout
            .clone();
        String::from_utf8(out)
            .unwrap()
            .lines()
            .filter(|l| l.starts_with("next: ") || l.starts_with("blocked: "))
            .collect::<Vec<&str>>()
            .join("\n")
    }

    // No adapter owns `.zz`: the brief has no command line and is under the limit.
    assert_eq!(
        next_line("zz"),
        "next: build-step step 1 — stapel brief ABC-1 1"
    );
    // `.rs` is owned: the command line makes the brief too long, and `next` refuses the step.
    let text = next_line("rs");
    assert!(
        text.contains("blocked: brief of step 1: the brief of step 1 has ")
            && text.contains("more than 1600")
            && text.contains("places "),
        "{text}"
    );
    assert!(text.contains("next: write-section Plan"), "{text}");
}
