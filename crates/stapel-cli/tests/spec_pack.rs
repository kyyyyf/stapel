//! STP-61 step 10: `stapel review start [KEY] --stage spec` writes the spec pack with the ticket path.

mod common;

use common::{repo_with_ticket, snapshot, stapel};
use std::path::Path;

const TICKET: &str = ".stapel/tickets/ABC-1/ticket.md";
const FINDINGS: &str = ".stapel/tickets/ABC-1/findings.jsonl";

fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A Spec with one criterion, which a review pack needs.
const SPEC: &str = "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | WHEN a THE b does c. | `x::y` |\n";

#[test]
fn writes_spec_pack() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Spec", SPEC);
    // The review folder of round 1 stays; the ticket has an uncommitted change and no base commit.
    put(dir, ".stapel/scratch/review/ABC-1-r1/pack.md", "round one\n");
    put(dir, ".stapel/scratch/review/ABC-1-r1/tree/a.txt", "a\n");
    put(dir, FINDINGS, "");
    let ticket = std::fs::read(dir.join(TICKET)).unwrap();
    std::fs::write(dir.join(TICKET), [ticket.as_slice(), b"\nan edit\n"].concat()).unwrap();
    let before = snapshot(dir);

    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "spec"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(0), "stdout: {stdout}\nstderr: {stderr}");
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        vec!["pack: .stapel/scratch/review/ABC-1-spec/pack.md"]
    );
    let pack = common::read(dir, ".stapel/scratch/review/ABC-1-spec/pack.md");
    assert!(
        pack.lines().any(|l| l == "ticket: .stapel/tickets/ABC-1/ticket.md"),
        "{pack}"
    );
    assert!(!dir.join(".stapel/scratch/review/ABC-1-spec/tree").exists());

    // Nothing but the new folder changed.
    let after = snapshot(dir);
    let kept: Vec<_> = after
        .iter()
        .filter(|(rel, _, _)| !rel.starts_with(".stapel/scratch/review/ABC-1-spec"))
        .collect();
    assert_eq!(kept.len(), before.len());
    for (b, a) in before.iter().zip(kept) {
        assert_eq!((&b.0, &b.1), (&a.0, &a.1));
    }
}

#[test]
fn round_with_spec_refused() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let before = snapshot(dir);

    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "spec", "--round", "1"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).trim_end(),
        "stapel: --round is not used with --stage spec"
    );
    assert!(out.stdout.is_empty());
    assert!(!dir.join(".stapel/scratch/review").exists());

    // Another value of --stage is refused by the argument parser.
    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "x", "--round", "1"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());

    // `--stage code` is the same as no `--stage`: it needs --round, and with one it works as before.
    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "code"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(!dir.join(".stapel/scratch/review").exists());

    let plain = stapel(dir)
        .args(["review", "start", "ABC-1", "--round", "1"])
        .output()
        .unwrap();
    let coded = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "code", "--round", "1"])
        .output()
        .unwrap();
    assert_eq!(plain.status.code(), coded.status.code());
    assert_eq!(plain.stdout, coded.stdout);
    assert_eq!(plain.stderr, coded.stderr);
    assert_eq!(snapshot(dir).len(), before.len());
}

#[test]
fn ticket_refusals() {
    fn git(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(["-c", "user.email=none", "-c", "user.name=test-user"])
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8(out.stdout).unwrap()
    }
    fn write_state(dir: &Path, v: &serde_json::Value) {
        std::fs::write(
            dir.join(".stapel/tickets/ABC-1/state.json"),
            serde_json::to_string_pretty(v).unwrap(),
        )
        .unwrap();
    }
    // The spec pack is refused with the line and the code of `--round 1`, and writes nothing.
    fn same_as_round(dir: &Path, what: &str) {
        let before = snapshot(dir);
        let round = stapel(dir)
            .args(["review", "start", "ABC-1", "--round", "1"])
            .output()
            .unwrap();
        let spec = stapel(dir)
            .args(["review", "start", "ABC-1", "--stage", "spec"])
            .output()
            .unwrap();
        assert_ne!(round.status.code(), Some(0), "{what}: round 1 must refuse");
        assert_eq!(spec.status.code(), round.status.code(), "{what}");
        assert_eq!(spec.stderr, round.stderr, "{what}");
        assert!(spec.stdout.is_empty(), "{what}");
        assert!(!dir.join(".stapel/scratch/review").exists(), "{what}");
        assert_eq!(snapshot(dir), before, "{what}: files changed");
    }

    // A clean tree with a base commit, and a Spec with no criteria.
    let repo = repo_with_ticket();
    let dir = repo.path();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "initial"]);
    let base = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let mut state = common::state_json(dir, "ABC-1");
    state["base"] = serde_json::json!(base);
    write_state(dir, &state);
    std::fs::write(dir.join("code.txt"), "one\n").unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: code"]);
    same_as_round(dir, "no criteria");

    // A closed ticket.
    let open = state.clone();
    state["closed"] =
        serde_json::json!({"by": "test-user", "at": "2026-10-19T10:00:00Z", "reason": "done"});
    write_state(dir, &state);
    same_as_round(dir, "closed");

    // A legacy ticket.
    state = open;
    state.as_object_mut().unwrap().remove("schema_version");
    write_state(dir, &state);
    same_as_round(dir, "legacy");
}

/// An open ticket by hand with a Spec of one criterion and the given Test plan.
fn plan_ticket(dir: &Path, tests: &str, rows: &str) {
    let text = format!(
        "# ABC-1\n\n## Spec\n\n{SPEC}\n## Test plan\n\n| Category | Cases | Tests |\n|---|---|---|\n\
         | One | a | {tests} |\n\n\
         ### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n{rows}"
    );
    put(dir, TICKET, &text);
    let state = serde_json::json!({
        "schema_version": 1, "key": "ABC-1", "title": "t", "confirmations": [],
    });
    put(dir, ".stapel/tickets/ABC-1/state.json", &state.to_string());
}

/// The lines of the section `## Pyramid` of the spec pack of ABC-1, up to the next heading.
fn pyramid_section(dir: &Path, home: &Path) -> Vec<String> {
    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "spec"])
        .env("HOME", home)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let pack = common::read(dir, ".stapel/scratch/review/ABC-1-spec/pack.md");
    let mut lines = pack.lines().skip_while(|l| *l != "## Pyramid").skip(1);
    let mut section = Vec::new();
    for line in &mut lines {
        if line.starts_with("## ") {
            break;
        }
        if !line.is_empty() {
            section.push(line.to_string());
        }
    }
    assert!(pack.lines().any(|l| l == "## Pyramid"), "{pack}");
    section
}

// AC-9: the section has one line per level with shares and distances, the departing levels and the
// planned kinds; the reference pyramid is the baseline, or the counted tests when there is no baseline.
#[test]
fn pyramid_lines() {
    /// A fake cargo that copies the library built next to the test executable into the build folder.
    fn fake_cargo_path(bin: &Path) -> String {
        use std::os::unix::fs::PermissionsExt;
        let ext = if cfg!(target_os = "macos") { "dylib" } else { "so" };
        let deps = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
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

    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = common::stapel_repo();
    let dir = repo.path();
    common::git_config(dir, "user.email", "test-user.invalid");
    put(dir, "Cargo.toml", "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n");
    put(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    put(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
    put(dir, "Cargo.lock", "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n");
    put(dir, ".gitignore", "/target\n");
    // 7 unit tests and 3 system tests.
    let mut units = String::new();
    for i in 0..7 {
        units.push_str(&format!("// stapel: level=unit\n#[test]\nfn unit_{i}() {{}}\n"));
    }
    put(dir, "crates/tiny/tests/u.rs", &units);
    let mut systems = String::new();
    for i in 0..3 {
        systems.push_str(&format!("// stapel: level=system\n#[test]\nfn sys_{i}() {{}}\n"));
    }
    put(dir, "crates/tiny/tests/s.rs", &systems);
    // The baseline differs from the counted tests: 10 unit and no system test.
    put(
        dir,
        "guards/pyramid.toml",
        "[levels]\nunit = 10\ncomponent = 0\nlibrary-api = 0\nsystem = 0\ne2e = 0\n",
    );
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [70, 100]\n",
    );
    std::fs::write(&toml, text).unwrap();
    common::git_in(dir, &["add", "-A"]);
    common::git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();

    let tail = [
        "component 0-100 reference 0.0 distance 0.0 after 0.0 distance 0.0",
        "library-api 0-100 reference 0.0 distance 0.0 after 0.0 distance 0.0",
    ];

    // Two planned system tests that no file holds: 7 unit of 12 is 58.3 %, 11.7 points below 70.
    plan_ticket(
        dir,
        "`ghost::s1`, `ghost::s2`",
        "| system | example | `ghost::s1`, `ghost::s2` |\n",
    );
    assert_eq!(
        pyramid_section(dir, &home),
        [
            "unit 70-100 reference 100.0 distance 0.0 after 58.3 distance 11.7",
            tail[0],
            tail[1],
            "system 0-100 reference 0.0 distance 0.0 after 41.7 distance 0.0",
            "e2e 0-100 reference 0.0 distance 0.0 after 0.0 distance 0.0",
            "departs: unit",
            "planned system example: ghost::s1, ghost::s2",
        ]
    );

    // Three planned unit tests: 10 unit of 13 is 76.9 %, inside its range; one line per Kinds row.
    plan_ticket(
        dir,
        "`ghost::u1`, `ghost::u2`, `ghost::u3`",
        "| unit | example | `ghost::u1`, `ghost::u2` |\n| unit | golden | `ghost::u3` |\n",
    );
    assert_eq!(
        pyramid_section(dir, &home),
        [
            "unit 70-100 reference 100.0 distance 0.0 after 76.9 distance 0.0",
            tail[0],
            tail[1],
            "system 0-100 reference 0.0 distance 0.0 after 23.1 distance 0.0",
            "e2e 0-100 reference 0.0 distance 0.0 after 0.0 distance 0.0",
            "departs: none",
            "planned unit example: ghost::u1, ghost::u2",
            "planned unit golden: ghost::u3",
        ]
    );

    // No baseline: the reference pyramid is the counted tests, 7 unit and 3 system.
    std::fs::remove_file(dir.join("guards/pyramid.toml")).unwrap();
    plan_ticket(
        dir,
        "`ghost::s1`, `ghost::s2`",
        "| system | example | `ghost::s1`, `ghost::s2` |\n",
    );
    assert_eq!(
        pyramid_section(dir, &home),
        [
            "unit 70-100 reference 70.0 distance 0.0 after 58.3 distance 11.7",
            tail[0],
            tail[1],
            "system 0-100 reference 30.0 distance 0.0 after 41.7 distance 0.0",
            "e2e 0-100 reference 0.0 distance 0.0 after 0.0 distance 0.0",
            "departs: unit",
            "planned system example: ghost::s1, ghost::s2",
        ]
    );
}

// AC-24 (fix CR2-3): a target and a grammar library, so the count succeeds; the pack has `departs:` and
// `.stapel/index/` stays absent.
#[test]
fn counted_pack_stores_no_index() {
    /// A fake cargo that copies the library built next to the test executable into the build folder.
    fn fake_cargo_path(bin: &Path) -> String {
        use std::os::unix::fs::PermissionsExt;
        let ext = if cfg!(target_os = "macos") { "dylib" } else { "so" };
        let deps = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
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

    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = common::stapel_repo();
    let dir = repo.path();
    common::git_config(dir, "user.email", "test-user.invalid");
    put(dir, "Cargo.toml", "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n");
    put(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    put(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
    put(dir, "Cargo.lock", "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n");
    put(dir, ".gitignore", "/target\n");
    put(
        dir,
        "crates/tiny/tests/u.rs",
        "// stapel: level=unit\n#[test]\nfn unit_0() {}\n",
    );
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [70, 100]\n",
    );
    std::fs::write(&toml, text).unwrap();
    common::git_in(dir, &["add", "-A"]);
    common::git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    plan_ticket(dir, "`ghost::u1`", "| unit | example | `ghost::u1` |\n");
    assert!(!dir.join(".stapel/index").exists());
    let section = pyramid_section(dir, &home);
    assert!(section.iter().any(|l| l.starts_with("departs:")), "{section:?}");
    assert!(
        !section.iter().any(|l| l.contains("pyramid not counted")),
        "{section:?}"
    );
    assert!(!dir.join(".stapel/index").exists());
}

// AC-16: with no target the section is one line; with tests that cannot be counted it says so and still
// has the planned lines.
#[test]
fn pyramid_unknown() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    plan_ticket(dir, "`x::one`", "| unit | example | `x::one` |\n");
    // A Rust file, which the count reads with the grammar library.
    put(dir, "Cargo.toml", "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n");
    put(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    put(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
    put(dir, "Cargo.lock", "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n");
    common::git_config(dir, "user.email", "test-user.invalid");
    common::git_in(dir, &["add", "-A"]);
    common::git_in(dir, &["commit", "-q", "-m", "base"]);

    // No target.
    assert_eq!(pyramid_section(dir, &home), ["no target in stapel.toml"]);

    // A target and no grammar library under the empty home.
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [0, 100]\n",
    );
    std::fs::write(&toml, text).unwrap();
    let section = pyramid_section(dir, &home);
    assert_eq!(section.len(), 2, "{section:?}");
    let reason = section[0].strip_prefix("pyramid not counted: ").unwrap_or("");
    assert!(!reason.is_empty(), "{section:?}");
    assert_eq!(section[1], "planned unit example: x::one");
}

// AC-16 (fix CR1-1, DR-1): a bad baseline gives `pyramid not counted: bad baseline <path>: <reason>` and the
// planned lines; a bad target gives `pyramid not counted:` with the refusal of STP-57 and the planned lines.
#[test]
fn pyramid_faults() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    common::git_config(dir, "user.email", "test-user.invalid");
    common::git_in(dir, &["add", "-A"]);
    common::git_in(dir, &["commit", "-q", "-m", "base"]);
    plan_ticket(dir, "`x::one`", "| unit | example | `x::one` |\n");
    let toml = dir.join(".stapel/stapel.toml");
    let original = std::fs::read_to_string(&toml).unwrap();
    let with_target = |target: &str| {
        let mut text = original.clone();
        text.push_str(
            "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
             [pyramid.target]\n",
        );
        text.push_str(target);
        std::fs::write(&toml, text).unwrap();
    };

    // A baseline with a negative count.
    with_target("unit = [0, 100]\n");
    put(dir, "guards/pyramid.toml", "[levels]\nunit = -1\n");
    let section = pyramid_section(dir, &home);
    assert_eq!(section.len(), 2, "{section:?}");
    let prefix = "pyramid not counted: bad baseline guards/pyramid.toml: ";
    assert!(
        section[0].starts_with(prefix) && section[0].len() > prefix.len(),
        "{section:?}"
    );
    assert!(
        section[0][prefix.len()..].starts_with("unit is not a whole number of 0 or more"),
        "{section:?}"
    );
    assert_eq!(section[1], "planned unit example: x::one");

    // A target with low above high: the pack is written with the refusal of STP-57 as the reason.
    std::fs::remove_file(dir.join("guards/pyramid.toml")).unwrap();
    with_target("unit = [60, 40]\n");
    assert_eq!(
        pyramid_section(dir, &home),
        [
            "pyramid not counted: stapel.toml: pyramid.target.unit: low above high",
            "planned unit example: x::one",
        ]
    );
}

// AC-16 (fix XR2-1): `[pyramid] tolerance = 200` and no `[pyramid.target]` is a project with no target; the
// section holds the one line `no target in stapel.toml`, as the lint decides.
#[test]
fn tolerance_without_target_pack() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    common::git_config(dir, "user.email", "test-user.invalid");
    common::git_in(dir, &["add", "-A"]);
    common::git_in(dir, &["commit", "-q", "-m", "base"]);
    plan_ticket(dir, "`x::one`", "| unit | example | `x::one` |\n");
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[pyramid]\ntolerance = 200\n");
    std::fs::write(&toml, text).unwrap();
    assert_eq!(pyramid_section(dir, &home), ["no target in stapel.toml"]);
}

// AC-22 (fix CR3-1, XR3-1): with no `[pyramid.target]` the section holds `no target in stapel.toml` also when
// the project rule or the rule file of the runner cannot be read.
#[test]
fn bad_rules_without_target_pack() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    common::git_config(dir, "user.email", "test-user.invalid");
    common::git_in(dir, &["add", "-A"]);
    common::git_in(dir, &["commit", "-q", "-m", "base"]);
    plan_ticket(dir, "`x::one`", "| unit | example | `x::one` |\n");
    let toml = dir.join(".stapel/stapel.toml");
    let original = std::fs::read_to_string(&toml).unwrap();
    for extra in [
        "\n[pyramid]\nlevel = 1\n",
        "\n[check]\nrunner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"\ntimeout_secs = 3600\n",
    ] {
        let _ = std::fs::remove_file(dir.join(".stapel/config/test-kinds/junit.toml"));
        std::fs::write(&toml, format!("{original}{extra}")).unwrap();
        assert_eq!(
            pyramid_section(dir, &home),
            ["no target in stapel.toml"],
            "{extra}"
        );
    }
}

// AC-8 (fix XR1-2): with a target and no `.stapel/index/`, the spec pack writes no file outside its folder,
// the index cache included.
#[test]
fn target_pack_files() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let repo = common::stapel_repo();
    let dir = repo.path();
    common::git_config(dir, "user.email", "test-user.invalid");
    put(dir, "Cargo.toml", "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n");
    put(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    put(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
    put(dir, "Cargo.lock", "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n");
    plan_ticket(dir, "`x::one`", "| unit | example | `x::one` |\n");
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [0, 100]\n",
    );
    std::fs::write(&toml, text).unwrap();
    common::git_in(dir, &["add", "-A"]);
    common::git_in(dir, &["commit", "-q", "-m", "base"]);
    assert!(!dir.join(".stapel/index").exists());
    let before = snapshot(dir);

    let _ = pyramid_section(dir, &home);

    let after = snapshot(dir);
    let kept: Vec<_> = after
        .iter()
        .filter(|(rel, _, _)| !rel.starts_with(".stapel/scratch/review/ABC-1-spec"))
        .map(|(rel, bytes, _)| (rel.clone(), bytes.clone()))
        .collect();
    let was: Vec<_> = before.iter().map(|(rel, bytes, _)| (rel.clone(), bytes.clone())).collect();
    let names: Vec<&str> = kept.iter().map(|(r, _)| r.as_str()).collect();
    assert_eq!(kept, was, "files outside the spec folder changed: {names:?}");
    assert!(!dir.join(".stapel/index").exists());
}

/// The text with every run of whitespace turned into one space.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// AC-11: the installed skill names the Kinds table in rule 3 and the spec pack command in rule 4.
#[test]
fn skill_text() {
    let repo = common::git_repo();
    let dir = repo.path();
    stapel(dir).args(["init", "--prefix", "ABC"]).assert().success();
    let skill = common::read(dir, ".claude/skills/stapel/SKILL.md");
    let rule = |from: &str, to: &str| -> String {
        let start = skill.find(from).unwrap_or_else(|| panic!("no {from}"));
        let end = skill[start..].find(to).map(|i| start + i).unwrap_or(skill.len());
        flat(&skill[start..end])
    };
    let three = rule("3. **Short criteria.**", "\n4. **");
    let four = rule("4. **One spec review, in order.**", "\n5. **");
    assert!(
        three.contains(
            "When the project has [pyramid.target], the Test plan has a table ### Kinds with the columns Level, Technique and Tests that names the kind of each planned test."
        ),
        "{three}"
    );
    assert!(
        four.contains(
            "Before the spec review, run stapel review start KEY --stage spec and give the reviewer the path of the pack."
        ),
        "{four}"
    );
}

// AC-19: a code round removes the spec pack folder; a merge round leaves it.
#[test]
fn code_round_removes_spec_pack() {
    fn git(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(["-c", "user.email=none", "-c", "user.name=test-user"])
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    let repo = repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Spec", SPEC);
    // A project ignores its scratch folder, so the packs leave the tree clean.
    put(dir, ".gitignore", "/.stapel/scratch/\n");
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "initial"]);
    let base = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let mut state = common::state_json(dir, "ABC-1");
    state["base"] = serde_json::json!(base);
    std::fs::write(
        dir.join(".stapel/tickets/ABC-1/state.json"),
        serde_json::to_string_pretty(&state).unwrap(),
    )
    .unwrap();
    std::fs::write(dir.join("code.txt"), "one\n").unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: code"]);

    let spec = dir.join(".stapel/scratch/review/ABC-1-spec");
    let spec_pack = || {
        let out = stapel(dir)
            .args(["review", "start", "ABC-1", "--stage", "spec"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
        assert!(spec.join("pack.md").is_file());
    };

    // A merge round, run or refused, leaves the spec folder.
    spec_pack();
    stapel(dir)
        .args(["review", "start", "ABC-1", "--round", "merge"])
        .output()
        .unwrap();
    assert!(spec.join("pack.md").is_file());

    // A code round removes it, and keeps the folder of its own round.
    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--round", "1"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!spec.exists());
    assert!(dir.join(".stapel/scratch/review/ABC-1-r1/pack.md").is_file());
}

// AC-23 (fix XR1-4): two departing levels are one `departs:` line in the order of the rule file.
#[test]
fn two_departing_levels_pack() {
    /// A fake cargo that copies the library built next to the test executable into the build folder.
    fn fake_cargo_path(bin: &Path) -> String {
        use std::os::unix::fs::PermissionsExt;
        let ext = if cfg!(target_os = "macos") { "dylib" } else { "so" };
        let deps = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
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

    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = common::stapel_repo();
    let dir = repo.path();
    common::git_config(dir, "user.email", "test-user.invalid");
    put(dir, "Cargo.toml", "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n");
    put(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    put(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
    put(dir, "Cargo.lock", "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n");
    put(dir, ".gitignore", "/target\n");
    // 14 unit tests and 1 e2e test, no baseline: both levels are inside their ranges now.
    let mut units = String::new();
    for i in 0..14 {
        units.push_str(&format!("// stapel: level=unit\n#[test]\nfn unit_{i}() {{}}\n"));
    }
    put(dir, "crates/tiny/tests/u.rs", &units);
    put(
        dir,
        "crates/tiny/tests/e.rs",
        "// stapel: level=e2e\n#[test]\nfn e2e_0() {}\n",
    );
    let toml = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
         [pyramid.target]\nunit = [70, 100]\ne2e = [5, 100]\n",
    );
    std::fs::write(&toml, text).unwrap();
    common::git_in(dir, &["add", "-A"]);
    common::git_in(dir, &["commit", "-q", "-m", "base"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();

    // Eight planned system tests: 23 tests, 14 unit is 60.9 %, 1 e2e is 4.3 %.
    let names: Vec<String> = (1..=8).map(|i| format!("`ghost::s{i}`")).collect();
    let names = names.join(", ");
    plan_ticket(dir, &names, &format!("| system | example | {names} |\n"));
    let section = pyramid_section(dir, &home);
    assert!(
        section.iter().any(|l| l == "departs: unit, e2e"),
        "{section:?}"
    );
    assert_eq!(
        section.iter().filter(|l| l.starts_with("departs:")).count(),
        1,
        "{section:?}"
    );
}

// AC-18: the installed spec reviewer names the comparison with the pyramid section.
#[test]
fn reviewer_text() {
    let repo = common::git_repo();
    let dir = repo.path();
    stapel(dir).args(["init", "--prefix", "ABC"]).assert().success();
    let text = flat(&common::read(dir, ".claude/agents/stapel-spec-reviewer.md"));
    assert!(
        text.contains(
            "Read the ## Pyramid section of the spec pack: report each level on the departs: line that has no dated Decision (pyramid, <level>) line in the ticket, and each Kinds row whose level does not fit the test file that the Plan puts its tests in."
        ),
        "{text}"
    );
}

// AC-26 (fix XR2-3): a symbolic link spec folder is refused, and its target stays as it was.
#[test]
fn symlinked_spec_folder_refused() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Spec", SPEC);
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("keep"), "x").unwrap();
    let review = dir.join(".stapel/scratch/review");
    std::fs::create_dir_all(&review).unwrap();
    std::os::unix::fs::symlink(outside.path(), review.join("ABC-1-spec")).unwrap();
    let before = snapshot(dir);

    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "spec"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).trim_end(),
        "stapel: .stapel/scratch/review/ABC-1-spec is a symbolic link"
    );
    assert!(out.stdout.is_empty());
    let names: Vec<_> = std::fs::read_dir(outside.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("keep")]);
    assert_eq!(snapshot(dir).len(), before.len());
}

// AC-27 (fix XR2-3): a code round removes the spec folders of closed tickets with their round copies.
#[test]
fn closed_ticket_spec_folders_removed() {
    fn git(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(["-c", "user.email=none", "-c", "user.name=test-user"])
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    let repo = repo_with_ticket();
    let dir = repo.path();
    common::set_section(dir, "ABC-1", "Spec", SPEC);
    // ABC-2 is a closed ticket: the files of ABC-1 under its key, with a close in its state.
    let two = dir.join(".stapel/tickets/ABC-2");
    std::fs::create_dir_all(&two).unwrap();
    std::fs::copy(dir.join(TICKET), two.join("ticket.md")).unwrap();
    let mut closed = common::state_json(dir, "ABC-1");
    closed["key"] = serde_json::json!("ABC-2");
    closed["closed"] =
        serde_json::json!({"by": "test-user", "at": "2026-10-19T10:00:00Z", "reason": "done"});
    std::fs::write(
        two.join("state.json"),
        serde_json::to_string_pretty(&closed).unwrap(),
    )
    .unwrap();
    put(dir, ".gitignore", "/.stapel/scratch/\n");
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "initial"]);
    let base = git(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let mut state = common::state_json(dir, "ABC-1");
    state["base"] = serde_json::json!(base);
    std::fs::write(
        dir.join(".stapel/tickets/ABC-1/state.json"),
        serde_json::to_string_pretty(&state).unwrap(),
    )
    .unwrap();
    std::fs::write(dir.join("code.txt"), "one\n").unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: code"]);

    let review = dir.join(".stapel/scratch/review");
    for name in ["ABC-2-spec", "ABC-2-r1"] {
        put(dir, &format!(".stapel/scratch/review/{name}/pack.md"), "x\n");
    }

    let out = stapel(dir)
        .args(["review", "start", "ABC-1", "--round", "1"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!review.join("ABC-2-r1").exists());
    assert!(!review.join("ABC-2-spec").exists());
    assert!(review.join("ABC-1-r1/pack.md").is_file());
}
