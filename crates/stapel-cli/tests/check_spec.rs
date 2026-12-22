//! STP-69: the spec tree in `stapel check`: the tree at `HEAD`, before any test runs.

mod common;

use common::{JunitRepo, git_in, junit_repo, stapel};
use std::path::Path;

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn commit(dir: &Path, message: &str) {
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

/// A capability file of one requirement, marked `read` so that it needs no linked test (STP-71 step 7).
fn capability(id: &str) -> String {
    format!(
        "---\nid: {id}\n---\n\n# {id} title\n\n## {id}-1 — Does a thing\n\nWhen asked, the tool does a thing.\nMark: read\n\n## Out of scope\n\nNothing.\n"
    )
}

/// A capability file `VER` whose one requirement has no `Mark:` line (STP-71 AC-7).
fn verified_capability() -> String {
    "---\nid: VER\n---\n\n# Ver\n\n## VER-1 — Verified\n\nWhen asked, it works.\n\n## Out of scope\n\nNothing.\n"
        .to_string()
}

/// The line of `ticket.md` of ABC-1 that holds `needle`, counted from 1.
fn line_of(dir: &Path, needle: &str) -> usize {
    let text = std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/ticket.md")).unwrap();
    text.lines().position(|l| l.contains(needle)).unwrap() + 1
}

/// Appends a criteria table with one row to the `ticket.md` of ABC-1; `req` is the `Req` cell.
fn add_criteria(dir: &Path, req: &str) {
    let path = dir.join(".stapel/tickets/ABC-1/ticket.md");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(&format!(
        "\n| № | Criterion | Req | Test |\n|---|---|---|---|\n| AC-1 | WHEN x THEN y | {req} | `__tests__/step.test.ts::adds` |\n"
    ));
    std::fs::write(path, text).unwrap();
}

/// The runner data of the junit runner: marks `//` above a `#[test] fn` in `marked/*.rs`, a folder that
/// the junit check does not take for tests (STP-71).
fn junit_marks(dir: &Path) {
    write(
        dir,
        ".stapel/config/test-marks/junit.toml",
        "files = [\"marked/*.rs\"]\ncomment = \"//\"\nbetween = [\"//\", \"#[\"]\nattributes = [\"#[test]\"]\ndefinitions = [\"fn \"]\n",
    );
}

/// Writes the state of ticket `key` as closed, with the state of ABC-1 as its base.
fn close_ticket(dir: &Path, key: &str) {
    let mut state = common::state_json(dir, "ABC-1");
    state["key"] = serde_json::json!(key);
    state["closed"] =
        serde_json::json!({"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"});
    write(
        dir,
        &format!(".stapel/tickets/{key}/state.json"),
        &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
    );
}

/// A junit repository whose `stapel.toml` has `[spec]` with `spec`, a map and a glossary, and a step 1
/// with a RED and a GREEN commit.
fn spec_repo(spec: &str) -> JunitRepo {
    let repo = junit_repo();
    let dir = repo.dir();
    let path = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, common::replace_spec_table(&text, Some(spec))).unwrap();
    write(dir, "docs/spec/README.md", "# Map\n");
    write(dir, "docs/spec/glossary.md", "# Glossary\n");
    commit(dir, "the spec tree");
    write(
        dir,
        "__tests__/step.test.ts",
        "it(\"adds\", () => { /* needs src/add.ts */ });\n",
    );
    commit(dir, "ABC-1 step 1 RED: add");
    write(dir, "src/add.ts", "export const add = 1;\n");
    commit(dir, "ABC-1 step 1 GREEN: add");
    repo
}

/// The exit code, stdout and stderr of `stapel check ABC-1`.
fn check(dir: &Path) -> (i32, String, String) {
    let out = stapel(dir).args(["check", "ABC-1"]).output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// One full `stapel check` at a time on the machine.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

// AC-18: a finding at `HEAD` fails the check before any test runs, also when the working tree has
// the fix; a malformed `[spec]` exits 2.
#[test]
fn tree_finding_fails_the_check() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/bad.md", "not a capability\n");
    commit(dir, "a broken file");
    // The fix is only in the working tree.
    write(dir, "docs/spec/bad.md", &capability("BAD"));
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.lines()
            .any(|l| l == "spec: docs/spec/bad.md:1: no front matter"),
        "{out}{err}"
    );
    assert!(!out.contains("clean"), "{out}");
    assert!(!out.contains("step 1"), "{out}");
    assert!(repo.runs().is_empty(), "{:?}", repo.runs());

    let broken = spec_repo("colour = 'red'");
    let (code, out, err) = check(broken.dir());
    assert_eq!(code, 2, "{out}{err}");
    assert!(!out.contains("spec:"), "{out}");
    assert!(broken.runs().is_empty(), "{:?}", broken.runs());
}

// AC-18: a valid tree with a Cyrillic file name gives the summary line and the check goes on.
#[test]
fn valid_tree_passes() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/область/файл.md", &capability("OBL"));
    commit(dir, "a Cyrillic file");
    let (code, out, err) = check(dir);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.lines()
            .any(|l| l == "spec: docs/spec: clean, 1 capabilities, 1 requirements"),
        "{out}{err}"
    );
    assert!(
        out.lines().any(|l| l.starts_with("step 1: pass")),
        "{out}{err}"
    );
    assert!(!repo.runs().is_empty());

    // STP-71 AC-7: a further requirement with no Mark line and no linked test fails the check.
    let runs = repo.runs().len();
    write(dir, "docs/spec/zz-verified.md", &verified_capability());
    commit(dir, "a verified requirement");
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.lines().any(|l| l
            == "spec: docs/spec/zz-verified.md:7: requirement VER-1 is verified but no test links to it"),
        "{out}{err}"
    );
    assert_eq!(repo.runs().len(), runs, "{:?}", repo.runs());
}

// STP-71 AC-11: link findings at the checked commit fail the check before any test runs, also when the
// working tree holds the fix; malformed runner data at that commit exits 2; valid links go on.
#[test]
fn link_finding_fails_the_check() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let ticket = ".stapel/tickets/ABC-1/ticket.md";
    let data = ".stapel/config/test-marks/junit.toml";

    // A bad Req cell committed, fixed only in the working tree.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/a.md", &capability("A"));
    add_criteria(dir, "NOPE-1");
    commit(dir, "a bad Req cell");
    let row = line_of(dir, "| AC-1 |");
    let text = std::fs::read_to_string(dir.join(ticket)).unwrap();
    write(dir, ticket, &text.replace("NOPE-1", "A-1"));
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.lines()
            .any(|l| l == format!("spec: {ticket}:{row}: AC-1: unknown requirement NOPE-1")),
        "{out}{err}"
    );
    assert!(!out.contains("step 1"), "{out}");
    assert!(repo.runs().is_empty(), "{:?}", repo.runs());

    // A mark above no test in a test file of the runner data of the commit.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/a.md", &capability("A"));
    write(
        dir,
        data,
        "files = [\"__tests__/*.ts\"]\ncomment = \"//\"\nbetween = [\"//\"]\nattributes = [\"//\"]\ndefinitions = [\"it(\"]\n",
    );
    write(
        dir,
        "__tests__/marked.ts",
        &format!("const x = 1;\n// {}: A-1\n", "Req"),
    );
    add_criteria(dir, "A-1");
    commit(dir, "a mark above no test");
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.lines()
            .any(|l| l == "spec: __tests__/marked.ts:2: mark stands above no test"),
        "{out}{err}"
    );
    assert!(repo.runs().is_empty(), "{:?}", repo.runs());

    // Malformed runner data committed: exit 2, no `spec:` line, no test run.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/a.md", &capability("A"));
    write(dir, data, "this is not toml =\n");
    add_criteria(dir, "A-1");
    commit(dir, "bad runner data");
    let (code, out, err) = check(dir);
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.contains(&format!("stapel: test marks: {data}:")),
        "{out}{err}"
    );
    assert!(!out.contains("spec:"), "{out}{err}");
    assert!(repo.runs().is_empty(), "{:?}", repo.runs());

    // Valid links: a verified requirement linked by the test of the open ticket; the summary line and
    // the run as before.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/v.md", &verified_capability());
    add_criteria(dir, "VER-1");
    commit(dir, "a linked requirement");
    let (code, out, err) = check(dir);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.lines()
            .any(|l| l == "spec: docs/spec: clean, 1 capabilities, 1 requirements"),
        "{out}{err}"
    );
    assert!(!repo.runs().is_empty());

    // A malformed `[check]` in the `stapel.toml` of the checked commit (a linking tree): exit 2 with
    // the refusal of `[spec]`, no test run, also when the working tree holds the fix.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/a.md", &capability("A"));
    add_criteria(dir, "A-1");
    commit(dir, "a linking tree");
    let toml_path = dir.join(".stapel/stapel.toml");
    let good = std::fs::read_to_string(&toml_path).unwrap();
    assert!(good.contains("runner = \"junit\""), "{good}");
    write(
        dir,
        ".stapel/stapel.toml",
        &good.replace("runner = \"junit\"", "runner = 5"),
    );
    commit(dir, "a malformed runner");
    write(dir, ".stapel/stapel.toml", &good);
    let short = git_in(dir, &["rev-parse", "--short=7", "HEAD"]);
    let short = short.trim();
    let (code, out, err) = check(dir);
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.lines()
            .any(|l| l.starts_with(&format!("stapel: .stapel/stapel.toml at {short}: "))),
        "{out}{err}"
    );
    assert!(!out.contains("spec:"), "{out}{err}");
    assert!(repo.runs().is_empty(), "{:?}", repo.runs());
}

// STP-71 AC-11 (XR1-3): the links are read at the checked commit: a closed ticket and a committed mark
// link a verified requirement; a ticket closed at that commit keeps the verified and mark findings.
#[test]
fn links_at_the_commit() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let clean = "spec: docs/spec: clean, 1 capabilities, 1 requirements";

    // Linked only by a closed ticket whose test exists at the commit.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/v.md", &verified_capability());
    write(
        dir,
        ".stapel/tickets/XYZ-2/ticket.md",
        "# XYZ-2: Other\n\n## Spec\n\n| № | Criterion | Req | Test |\n|---|---|---|---|\n| AC-1 | WHEN x THEN y | VER-1 | `__tests__/step.test.ts::adds` |\n",
    );
    close_ticket(dir, "XYZ-2");
    commit(dir, "a closed ticket links");
    let (code, out, err) = check(dir);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.lines().any(|l| l == clean), "{out}{err}");
    assert!(!repo.runs().is_empty());

    // Linked only by a mark in a committed test file.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/v.md", &verified_capability());
    junit_marks(dir);
    write(
        dir,
        "marked/m.rs",
        &format!("// {}: VER-1\n#[test]\nfn m() {{}}\n", "Req"),
    );
    commit(dir, "a committed mark links");
    let (code, out, err) = check(dir);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.lines().any(|l| l == clean), "{out}{err}");
    assert!(!repo.runs().is_empty());

    // The checked ticket is closed at that commit: the unlinked requirement and the mark of an
    // unknown id are findings.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/v.md", &verified_capability());
    junit_marks(dir);
    write(
        dir,
        "marked/m.rs",
        &format!("// {}: NOPE-1\n#[test]\nfn m() {{}}\n", "Req"),
    );
    close_ticket(dir, "ABC-1");
    commit(dir, "ABC-1: close");
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "{out}{err}");
    for line in [
        "spec: docs/spec/v.md:7: requirement VER-1 is verified but no test links to it",
        "spec: marked/m.rs:1: mark names unknown requirement NOPE-1",
    ] {
        assert!(out.lines().any(|l| l == line), "{line}: {out}{err}");
    }
    assert!(repo.runs().is_empty(), "{:?}", repo.runs());

    // The ticket is open in the working tree, but its state cannot be read at the commit (closed there,
    // not committed, not JSON): the same two findings (XR2-1, XR2-2).
    let state = ".stapel/tickets/ABC-1/state.json";
    for case in ["closed", "not committed", "not JSON"] {
        let repo = spec_repo("");
        let dir = repo.dir();
        write(dir, "docs/spec/v.md", &verified_capability());
        junit_marks(dir);
        write(
            dir,
            "marked/m.rs",
            &format!("// {}: NOPE-1\n#[test]\nfn m() {{}}\n", "Req"),
        );
        let open = std::fs::read_to_string(dir.join(state)).unwrap();
        match case {
            "closed" => {
                close_ticket(dir, "ABC-1");
                commit(dir, "ABC-1: close");
            }
            "not committed" => {
                git_in(dir, &["add", "-A"]);
                git_in(dir, &["rm", "-q", "--cached", state]);
                git_in(dir, &["commit", "-q", "-m", "no state"]);
            }
            _ => {
                write(dir, state, "not json\n");
                commit(dir, "a broken state");
            }
        }
        write(dir, state, &open);
        let (code, out, err) = check(dir);
        assert_eq!(code, 1, "{case}: {out}{err}");
        for line in [
            "spec: docs/spec/v.md:7: requirement VER-1 is verified but no test links to it",
            "spec: marked/m.rs:1: mark names unknown requirement NOPE-1",
        ] {
            assert!(out.lines().any(|l| l == line), "{case}: {line}: {out}{err}");
        }
        assert!(repo.runs().is_empty(), "{case}: {:?}", repo.runs());
    }

    // The ticket is open at the commit with a committed open state, but its ticket.md is not committed
    // (XR3-2): the same two findings.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/v.md", &verified_capability());
    junit_marks(dir);
    write(
        dir,
        "marked/m.rs",
        &format!("// {}: NOPE-1\n#[test]\nfn m() {{}}\n", "Req"),
    );
    git_in(dir, &["add", "-A"]);
    git_in(
        dir,
        &["rm", "-q", "--cached", ".stapel/tickets/ABC-1/ticket.md"],
    );
    git_in(dir, &["commit", "-q", "-m", "no ticket text"]);
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "no text: {out}{err}");
    for line in [
        "spec: docs/spec/v.md:7: requirement VER-1 is verified but no test links to it",
        "spec: marked/m.rs:1: mark names unknown requirement NOPE-1",
    ] {
        assert!(out.lines().any(|l| l == line), "no text: {line}: {out}{err}");
    }
    assert!(repo.runs().is_empty(), "no text: {:?}", repo.runs());

    // The ticket is closed in the working tree and open at the commit, and its own criterion links the
    // verified requirement to an existing test (XR3-1): no finding.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/v.md", &verified_capability());
    add_criteria(dir, "VER-1");
    commit(dir, "ABC-1: the own criterion links");
    close_ticket(dir, "ABC-1");
    let (code, out, err) = check(dir);
    assert!(!out.contains("is verified but no test links"), "{out}{err}");
    assert!(out.lines().any(|l| l == clean), "{out}{err}");
    assert_eq!(code, 0, "{out}{err}");

    // An open ticket of another `schema_version` (7) with a linking criterion links nothing: the verified
    // finding stays (AC-8).
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/v.md", &verified_capability());
    add_criteria(dir, "VER-1");
    let path = dir.join(".stapel/tickets/ABC-1/state.json");
    let open = std::fs::read_to_string(&path).unwrap();
    let mut state: serde_json::Value = serde_json::from_str(&open).unwrap();
    state["schema_version"] = serde_json::json!(7);
    std::fs::write(&path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
    commit(dir, "ABC-1: schema 7");
    std::fs::write(&path, open).unwrap();
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "schema 7: {out}{err}");
    assert!(
        out.lines().any(|l| l
            == "spec: docs/spec/v.md:7: requirement VER-1 is verified but no test links to it"),
        "schema 7: {out}{err}"
    );
}

// STP-71 AC-11 (R3-2, R1-3, XR4-2, R4-1): a ticket whose state cannot be read at the commit, or has no
// `schema_version`, is not closed there; a `ticket.md` that is not UTF-8 reads as missing; a ticket closed
// in the working tree and open at the commit links with its own criterion.
#[test]
fn states_at_the_commit() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let verified = "spec: docs/spec/v.md:7: requirement VER-1 is verified but no test links to it";

    // XYZ-2 links VER-1 by its criterion, but its state is not JSON, or is legacy (closed, no
    // `schema_version`): not closed, so the link counts for nothing.
    // Also a closed state of another `schema_version` (7) and one whose `closed` is a string (AC-8).
    for case in ["not JSON", "legacy", "schema 7", "closed string"] {
        let repo = spec_repo("");
        let dir = repo.dir();
        write(dir, "docs/spec/v.md", &verified_capability());
        write(
            dir,
            ".stapel/tickets/XYZ-2/ticket.md",
            "# XYZ-2: Other\n\n## Spec\n\n| № | Criterion | Req | Test |\n|---|---|---|---|\n| AC-1 | WHEN x THEN y | VER-1 | `__tests__/step.test.ts::adds` |\n",
        );
        if case == "not JSON" {
            write(dir, ".stapel/tickets/XYZ-2/state.json", "not json\n");
        } else {
            close_ticket(dir, "XYZ-2");
            let path = dir.join(".stapel/tickets/XYZ-2/state.json");
            let mut state: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            match case {
                "legacy" => {
                    state.as_object_mut().unwrap().remove("schema_version");
                }
                "schema 7" => state["schema_version"] = serde_json::json!(7),
                _ => state["closed"] = serde_json::json!("yes"),
            }
            assert!(state.get("closed").is_some(), "{state}");
            std::fs::write(&path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
        }
        commit(dir, "XYZ-2 cannot be read as closed");
        let (code, out, err) = check(dir);
        assert_eq!(code, 1, "{case}: {out}{err}");
        assert!(
            out.lines().any(|l| l == verified),
            "{case}: {out}{err}"
        );
        assert!(repo.runs().is_empty(), "{case}: {:?}", repo.runs());
    }

    // A closed ticket whose `ticket.md` is not UTF-8 and has a linking criterion links nothing (XR5-3).
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/v.md", &verified_capability());
    let mut bytes = "# XYZ-2: Other\n\n## Spec\n\n| № | Criterion | Req | Test |\n|---|---|---|---|\n| AC-1 | WHEN x THEN y | VER-1 | `__tests__/step.test.ts::adds` |\n\n".as_bytes().to_vec();
    bytes.extend_from_slice(b"\xff\xfe\n");
    std::fs::create_dir_all(dir.join(".stapel/tickets/XYZ-2")).unwrap();
    std::fs::write(dir.join(".stapel/tickets/XYZ-2/ticket.md"), bytes).unwrap();
    close_ticket(dir, "XYZ-2");
    commit(dir, "a closed ticket that is not UTF-8");
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "closed not UTF-8: {out}{err}");
    assert!(
        out.lines().any(|l| l == verified),
        "closed not UTF-8: {out}{err}"
    );

    // The open ticket's `ticket.md` is not UTF-8: read as missing, the verified and mark findings stay.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/v.md", &verified_capability());
    junit_marks(dir);
    write(
        dir,
        "marked/m.rs",
        &format!("// {}: NOPE-1\n#[test]\nfn m() {{}}\n", "Req"),
    );
    std::fs::write(
        dir.join(".stapel/tickets/ABC-1/ticket.md"),
        b"# ABC-1: Bad\n\xff\xfe\n",
    )
    .unwrap();
    commit(dir, "a ticket that is not UTF-8");
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "not UTF-8: {out}{err}");
    for line in [
        verified,
        "spec: marked/m.rs:1: mark names unknown requirement NOPE-1",
    ] {
        assert!(
            out.lines().any(|l| l == line),
            "not UTF-8: {line}: {out}{err}"
        );
    }
    assert!(repo.runs().is_empty(), "not UTF-8: {:?}", repo.runs());

    // Closed in the working tree and open at the commit, its criterion links the requirement: no finding,
    // the check goes on to the test run of step 1 and exits 0.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/v.md", &verified_capability());
    add_criteria(dir, "VER-1");
    commit(dir, "ABC-1: the own criterion links");
    close_ticket(dir, "ABC-1");
    let (code, out, err) = check(dir);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!out.contains("is verified but no test links"), "{out}{err}");
    assert!(
        out.lines().any(|l| l.starts_with("step 1: pass")),
        "{out}{err}"
    );
    assert!(!repo.runs().is_empty());
}

// STP-71 AC-1: a tree with no requirement is not a linking tree: a criteria table without `Req`, a mark of
// an unknown id and runner data that is not TOML give no finding and no refusal; the check runs as before.
#[test]
fn no_tree_no_links() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let repo = spec_repo("");
    let dir = repo.dir();
    let path = dir.join(".stapel/tickets/ABC-1/ticket.md");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("\n| № | Criterion | Test |\n|---|---|---|\n| AC-1 | WHEN x THEN y | `__tests__/step.test.ts::adds` |\n");
    std::fs::write(path, text).unwrap();
    write(
        dir,
        "marked/m.rs",
        &format!("// {}: NOPE-1\n#[test]\nfn m() {{}}\n", "Req"),
    );
    write(
        dir,
        ".stapel/config/test-marks/junit.toml",
        "this is not toml =\n",
    );
    commit(dir, "no requirement in the tree");
    let (code, out, err) = check(dir);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.lines()
            .any(|l| l == "spec: docs/spec: clean, 0 capabilities, 0 requirements"),
        "{out}{err}"
    );
    assert_eq!(out.lines().filter(|l| l.starts_with("spec:")).count(), 1, "{out}");
    assert!(
        out.lines().any(|l| l.starts_with("step 1: pass")),
        "{out}{err}"
    );
    assert!(!repo.runs().is_empty());
}

// AC-18: the `[spec]` of the checked commit rules, not the one of the working tree.
#[test]
fn config_at_the_checked_commit() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let finding = "spec: docs/spec/bad.md:1: no front matter";
    let toml = ".stapel/stapel.toml";

    // `[spec]` removed in the working tree only: the finding at `HEAD` stays.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/bad.md", "not a capability\n");
    commit(dir, "a broken file");
    let text = std::fs::read_to_string(dir.join(toml)).unwrap();
    write(dir, toml, &common::replace_spec_table(&text, None));
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.lines().any(|l| l == finding), "{out}{err}");
    assert!(repo.runs().is_empty(), "{:?}", repo.runs());

    // `dir` changed in the working tree only: the folder at `HEAD` is still read.
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/bad.md", "not a capability\n");
    commit(dir, "a broken file");
    write(dir, "other/README.md", "# Map\n");
    write(dir, "other/glossary.md", "# Glossary\n");
    let text = std::fs::read_to_string(dir.join(toml)).unwrap();
    write(
        dir,
        toml,
        &common::replace_spec_table(&text, Some("dir = 'other'")),
    );
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.lines().any(|l| l == finding), "{out}{err}");
    assert!(repo.runs().is_empty(), "{:?}", repo.runs());

    // `[spec]` only in the working tree: no spec line at all.
    let repo = junit_repo();
    let dir = repo.dir();
    let text = std::fs::read_to_string(dir.join(toml)).unwrap();
    write(dir, toml, &common::replace_spec_table(&text, None));
    commit(dir, "no spec table");
    write(dir, toml, &common::replace_spec_table(&text, Some("")));
    let (_, out, err) = check(dir);
    assert!(!out.contains("spec:"), "{out}{err}");
    assert!(!err.contains("spec:"), "{out}{err}");
}

// XR2-1: only `[spec]` of the `stapel.toml` at the checked commit is read: a key that today's stapel
// refuses elsewhere does not stop the check; a malformed `[spec]` there does, also when the working
// tree is valid.
#[test]
fn only_spec_of_the_checked_commit() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let toml = ".stapel/stapel.toml";

    // A closed ticket whose last commit holds a refused key and no `[spec]`; a later commit is valid.
    let repo = spec_repo("");
    let dir = repo.dir();
    let good = std::fs::read_to_string(dir.join(toml)).unwrap();
    let old = format!(
        "[cargo]\nslots = 99\n\n{}",
        common::replace_spec_table(&good, None)
    );
    write(dir, toml, &old);
    let mut state = common::state_json(dir, "ABC-1");
    state["closed"] =
        serde_json::json!({"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"});
    write(
        dir,
        ".stapel/tickets/ABC-1/state.json",
        &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
    );
    commit(dir, "ABC-1: close");
    write(dir, toml, &good);
    commit(dir, "XYZ-2: a valid config again");
    let (code, out, err) = check(dir);
    assert_ne!(code, 2, "{out}{err}");
    assert!(!out.contains("spec:"), "{out}{err}");
    assert!(!err.contains("cargo.slots"), "{out}{err}");
    assert!(out.contains("step 1:"), "{out}{err}");

    // A malformed `[spec]` only at `HEAD`; the working tree is valid.
    let repo = spec_repo("colour = 'red'");
    let dir = repo.dir();
    write(dir, toml, &good);
    let (code, out, err) = check(dir);
    assert_eq!(code, 2, "{out}{err}");
    assert!(!out.contains("spec:"), "{out}{err}");
    assert!(repo.runs().is_empty(), "{:?}", repo.runs());
}

// XR1-5: a closed ticket is checked at its last commit, tree included.
#[test]
fn closed_ticket_reads_its_last_commit() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let repo = spec_repo("");
    let dir = repo.dir();
    let mut state = common::state_json(dir, "ABC-1");
    state["closed"] =
        serde_json::json!({"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"});
    write(
        dir,
        ".stapel/tickets/ABC-1/state.json",
        &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
    );
    commit(dir, "ABC-1: close");
    write(dir, "docs/spec/bad.md", "not a capability\n");
    commit(dir, "XYZ-2: a later broken file");
    let (code, out, err) = check(dir);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.lines()
            .any(|l| l == "spec: docs/spec: clean, 0 capabilities, 0 requirements"),
        "{out}{err}"
    );
    assert!(!out.contains("no front matter"), "{out}{err}");
}

// AC-18 (fix XRM-1): an id of the base tree that is gone at `HEAD` without a Removed line fails the
// check before any test runs.
#[test]
fn disappeared_id_fails_the_check() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/a.md", &capability("A"));
    let mut state = common::state_json(dir, "ABC-1");
    commit(dir, "a capability");
    state["base"] = serde_json::json!(git_in(dir, &["rev-parse", "HEAD"]).trim());
    write(
        dir,
        ".stapel/tickets/ABC-1/state.json",
        &format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
    );
    commit(dir, "ABC-1: base");
    write(
        dir,
        "__tests__/step2.test.ts",
        "it(\"subs\", () => { /* needs src/sub.ts */ });\n",
    );
    commit(dir, "ABC-1 step 2 RED: sub");
    std::fs::remove_file(dir.join("docs/spec/a.md")).unwrap();
    write(dir, "src/sub.ts", "export const sub = 1;\n");
    commit(dir, "ABC-1 step 2 GREEN: sub");
    let (code, out, err) = check(dir);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.lines()
            .any(|l| l == "spec: docs/spec/a.md:7: id A-1 disappeared since the base"),
        "{out}{err}"
    );
    assert!(!out.contains("clean"), "{out}");
    assert!(repo.runs().is_empty(), "{:?}", repo.runs());
}

// STP-72 AC-19: at the checked commit the ADDED ids of the open ticket's Delta are Known ids and its
// REMOVED ids are Removed ids with the key of the ticket, in a Req cell and in a mark.
#[test]
fn delta_ids_at_the_commit() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let repo = spec_repo("");
    let dir = repo.dir();
    write(dir, "docs/spec/a.md", &capability("A"));
    junit_marks(dir);
    let mark = |id: &str, n: usize| format!("// {}: {id}\n#[test]\nfn m{n}() {{}}\n", "Req");
    write(
        dir,
        "marked/m.rs",
        &format!("{}{}", mark("A-2", 1), mark("A-1", 2)),
    );
    let ticket = ".stapel/tickets/ABC-1/ticket.md";
    let mut text = std::fs::read_to_string(dir.join(ticket)).unwrap();
    let delta = "## Description\n\n### Spec delta\n\n#### ADDED A-2 — Does more\n\nWhen asked, it does more.\n\n#### REMOVED A-1\n";
    assert!(text.contains("## Description\n"), "{text}");
    text = text.replacen("## Description\n", delta, 1);
    text.push_str(
        "\n| № | Criterion | Req | Test |\n|---|---|---|---|\n| AC-1 | added | A-2 | `__tests__/step.test.ts::adds` |\n| AC-2 | removed | A-1 | `__tests__/step.test.ts::adds` |\n",
    );
    write(dir, ticket, &text);
    commit(dir, "a delta");
    let row = line_of(dir, "| AC-2 |");
    let (code, out, err) = check(dir);
    let found: Vec<&str> = out.lines().filter(|l| l.contains("requirement A-")).collect();
    assert_eq!(
        found,
        vec![
            format!("spec: {ticket}:{row}: AC-2: requirement A-1 removed in ABC-1"),
            "spec: marked/m.rs:4: mark names requirement A-1 removed in ABC-1".to_string(),
        ],
        "{out}{err}"
    );
    assert_eq!(code, 1, "{out}{err}");
}
