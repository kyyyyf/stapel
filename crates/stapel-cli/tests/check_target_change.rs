//! STP-64: `stapel check` and a change of the pyramid target that no decision names. No test runs a
//! nested cargo build (STP-4).

mod common;

use common::{read, stapel};
use std::path::{Path, PathBuf};

/// A fake cargo in `bin` that copies the library cargo built next to the test executable for the crate
/// of the manifest it runs in into the target folder of the build; returns the `PATH` that has it first.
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

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "test-user")
        .env("GIT_AUTHOR_EMAIL", "test-user.invalid")
        .env("GIT_COMMITTER_NAME", "test-user")
        .env("GIT_COMMITTER_EMAIL", "test-user.invalid")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

struct Fixture {
    repo: tempfile::TempDir,
    _scratch: tempfile::TempDir,
    home: PathBuf,
}

/// A repository with the ticket ABC-1 whose base commit has `before` after its `[guards]` table, one
/// passing step, a baseline file, and a last commit of the ticket that replaces `before` with `after`
/// in `stapel.toml`. The fake cargo is its `[check] cargo` and the grammar library is built.
fn fixture(before: &str, after: &str) -> Fixture {
    use std::os::unix::fs::PermissionsExt;
    let repo = common::git_repo();
    let dir = repo.path();
    write(
        dir,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/tiny\"]\nresolver = \"2\"\n",
    );
    write(
        dir,
        "crates/tiny/Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "crates/tiny/src/lib.rs", "pub fn one() {}\n");
    write(
        dir,
        "Cargo.lock",
        "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n",
    );
    write(dir, ".gitignore", "/target\n");
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    stapel(dir).args(["new", "First"]).assert().success();

    let scratch = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(scratch.path().join("real")).unwrap();
    let real = common::fake_cargo(&scratch.path().join("real"));
    let cargo = scratch.path().join("cargo");
    std::fs::write(&cargo, format!("#!/bin/sh\nexec {real} \"$@\"\n")).unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let head: String = read(dir, ".stapel/stapel.toml")
        .lines()
        .map(|l| {
            if l.starts_with("timeout_secs = ") {
                format!("timeout_secs = 3600\ncargo = \"{}\"\n", cargo.display())
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    let config = |tail: &str| format!("{head}\n[guards]\ndir = \"guards\"\n\n{tail}\n");
    write(dir, ".stapel/stapel.toml", &config(before));
    write(
        dir,
        "guards/pyramid.toml",
        "[levels]\nunit = 5\ncomponent = 0\nlibrary-api = 0\nsystem = 5\ne2e = 0\n",
    );
    commit(dir, "the base");
    // The ticket was made before its base commit existed: the state names the base now.
    let base = git(dir, &["rev-parse", "HEAD"]);
    let path = dir.join(".stapel/tickets/ABC-1/state.json");
    let mut state = common::state_json(dir, "ABC-1");
    state["base"] = serde_json::Value::String(base);
    std::fs::write(&path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
    commit(dir, "ABC-1: the base of the ticket");

    write(
        dir,
        "crates/tiny/tests/basic.rs",
        "// stapel: level=unit\n#[test]\nfn needs_two() {\n    // fake: needs pub fn two\n}\n",
    );
    let mut sys = String::new();
    for i in 0..5 {
        sys.push_str(&format!(
            "// stapel: level=system\n#[test]\nfn system_{i}() {{\n    // fake: needs pub fn two\n}}\n"
        ));
    }
    write(dir, "crates/tiny/tests/sys.rs", &sys);
    commit(dir, "ABC-1 step 1 RED: two is missing");
    let mut lib = String::from("pub fn one() {}\npub fn two() {}\n");
    for i in 0..4 {
        lib.push_str(&format!("#[test]\nfn unit_{i}() {{}}\n"));
    }
    write(dir, "crates/tiny/src/lib.rs", &lib);
    commit(dir, "ABC-1 step 1 GREEN: two");
    write(dir, ".stapel/stapel.toml", &config(after));
    commit(dir, "ABC-1: the target");

    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    Fixture {
        repo,
        _scratch: scratch,
        home,
    }
}

/// Exit code and the text of stdout and stderr of `stapel check ABC-1 --level <level>`.
fn check(fixture: &Fixture, level: &str) -> (i32, String) {
    let out = stapel(fixture.repo.path())
        .args(["check", "ABC-1", "--level", level])
        .env("HOME", &fixture.home)
        .output()
        .unwrap();
    (
        out.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// The last `check` record of ticket ABC-1.
fn last_record(dir: &Path) -> serde_json::Value {
    let text = read(dir, ".stapel/tickets/ABC-1/runs.jsonl");
    let line = text
        .lines()
        .rfind(|l| l.contains("\"kind\":\"check\""))
        .unwrap();
    serde_json::from_str(line).unwrap()
}

// AC-16: a target that differs from the target at the base of the ticket, with no decision that names
// it, fails the check at every level with the line to record, and the record says `undecided`.
#[test]
fn undecided_fails() {
    // (the target at the base, the target at HEAD, the form of HEAD)
    let cases: [(&str, &str, &str); 3] = [
        (
            "",
            "[pyramid.target]\nunit = [50, 100]\n",
            "tolerance 5; unit 50-100, component 0-100, library-api 0-100, system 0-100, e2e 0-100",
        ),
        (
            "[pyramid.target]\nunit = [50, 80]\n",
            "[pyramid.target]\nunit = [40, 80]\n",
            "tolerance 5; unit 40-80, component 0-100, library-api 0-100, system 0-100, e2e 0-100",
        ),
        (
            "[pyramid]\ntolerance = 5\n\n[pyramid.target]\nunit = [50, 100]\n",
            "[pyramid]\ntolerance = 7\n\n[pyramid.target]\nunit = [50, 100]\n",
            "tolerance 7; unit 50-100, component 0-100, library-api 0-100, system 0-100, e2e 0-100",
        ),
    ];
    for (before, after, form) in cases {
        let f = fixture(before, after);
        let line = format!(
            "pyramid target: changed with no decision; record: stapel ledger add --kind decision \
             --note \"pyramid target: {form}: <reason>\" ABC-1"
        );
        for level in ["steps", "head", "full"] {
            let (code, text) = check(&f, level);
            assert_eq!(code, 1, "{after} {level}: {text}");
            let lines: Vec<&str> = text
                .lines()
                .filter(|l| l.starts_with("pyramid target:"))
                .collect();
            assert_eq!(lines, [line.as_str()], "{after} {level}: {text}");
            assert!(text.contains("result: fail"), "{after} {level}: {text}");
            let record = last_record(f.repo.path());
            assert_eq!(record["result"], "fail", "{after} {level}");
            assert_eq!(record["target"]["outcome"], "undecided", "{after} {level}");
        }
    }
}

// AC-17: a decided or unchanged target passes the point with no `pyramid target:` line.
#[test]
fn decided_passes() {
    /// Appends one decision record for `ticket` with `note` to the ledger and commits it.
    fn decide(dir: &Path, ticket: &str, note: &str) {
        let path = dir.join(".stapel/process-ledger.jsonl");
        let mut text = std::fs::read_to_string(&path).unwrap_or_default();
        let record = serde_json::json!({
            "v": 1, "at": "2026-12-09", "kind": "decision", "ticket": ticket, "note": note
        });
        text.push_str(&format!("{record}\n"));
        std::fs::write(&path, text).unwrap();
        commit(dir, "the decision");
    }
    let full = |unit: &str| {
        format!(
            "tolerance 5; unit {unit}, component 0-100, library-api 0-100, system 0-100, e2e 0-100"
        )
    };
    // (name, target at the base, target at HEAD, ledger (ticket, note), base kept, outcome, exit code)
    type Case<'a> = (
        &'a str,
        &'a str,
        &'a str,
        Option<(&'a str, String)>,
        bool,
        &'a str,
        i32,
    );
    let cases: Vec<Case> = vec![
        (
            "a target decision of the ticket",
            "",
            "[pyramid.target]\nunit = [50, 100]\n",
            Some((
                "ABC-1",
                format!("pyramid target: {}: the unit level carries", full("50-100")),
            )),
            true,
            "decided",
            0,
        ),
        (
            "a removed target with a decision for none",
            "[pyramid.target]\nunit = [50, 100]\n",
            "",
            Some(("ABC-1", "pyramid target: none: no target".to_string())),
            true,
            "decided",
            0,
        ),
        (
            "only spacing, key order and comments changed",
            "[pyramid.target]\nunit = [50, 100]\nsystem = [0, 60]\n",
            "# the target\n[pyramid.target]\nsystem   = [0,60]  # system\nunit = [ 50, 100 ]\n",
            None,
            true,
            "same",
            0,
        ),
        (
            "a target naming only some levels",
            "",
            "[pyramid.target]\nunit = [50, 100]\n",
            Some((
                "ABC-1",
                format!("pyramid target: {}: some levels", full("50-100")),
            )),
            true,
            "decided",
            0,
        ),
        (
            "an added [0, 100] range",
            "[pyramid.target]\nunit = [50, 100]\n",
            "[pyramid.target]\nunit = [50, 100]\ncomponent = [0, 100]\n",
            None,
            true,
            "same",
            0,
        ),
        (
            "no base commit",
            "",
            "[pyramid.target]\nunit = [50, 100]\n",
            None,
            false,
            "no-base",
            0,
        ),
        (
            "a decision of another ticket",
            "",
            "[pyramid.target]\nunit = [50, 100]\n",
            Some((
                "ABC-2",
                format!("pyramid target: {}: other", full("50-100")),
            )),
            true,
            "undecided",
            1,
        ),
    ];
    for (name, before, after, decision, keep_base, outcome, code) in cases {
        let f = fixture(before, after);
        let dir = f.repo.path();
        if let Some((ticket, note)) = &decision {
            decide(dir, ticket, note);
        }
        if !keep_base {
            let path = dir.join(".stapel/tickets/ABC-1/state.json");
            let mut state = common::state_json(dir, "ABC-1");
            state.as_object_mut().unwrap().remove("base");
            std::fs::write(&path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
            commit(dir, "no base");
        }
        let (got, text) = check(&f, "steps");
        assert_eq!(got, code, "{name}: {text}");
        let lines = text
            .lines()
            .filter(|l| l.starts_with("pyramid target:"))
            .count();
        assert_eq!(lines, usize::from(code == 1), "{name}: {text}");
        assert_eq!(last_record(dir)["target"]["outcome"], outcome, "{name}");
    }
}

// AC-18: the base branch changed the target after the ticket base and the ticket merged it, or was
// rebased onto it: the reference commit is the merge base, so the point passes with no
// `pyramid target:` line.
#[test]
fn merged_base() {
    for how in ["merged", "rebased"] {
        let f = fixture("", "[pyramid.target]\nunit = [50, 100]\n");
        let dir = f.repo.path();
        let ticket_branch = git(dir, &["rev-parse", "--abbrev-ref", "HEAD"]);
        let base = common::state_json(dir, "ABC-1")["base"]
            .as_str()
            .unwrap()
            .to_string();
        // The ticket names `trunk` as its base branch.
        let path = dir.join(".stapel/tickets/ABC-1/state.json");
        let mut state = common::state_json(dir, "ABC-1");
        state["base_branch"] = serde_json::Value::String("trunk".into());
        std::fs::write(&path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
        commit(dir, "ABC-1: the base branch");
        // `trunk` leaves the ticket base and changes the target the way the ticket did.
        git(dir, &["branch", "trunk", &base]);
        git(dir, &["checkout", "-q", "trunk"]);
        git(dir, &["checkout", &ticket_branch, "--", ".stapel/stapel.toml"]);
        commit(dir, "trunk: the target");
        git(dir, &["checkout", "-q", &ticket_branch]);
        if how == "merged" {
            git(dir, &["merge", "-q", "--no-edit", "trunk"]);
        } else {
            git(dir, &["rebase", "-q", "trunk"]);
        }
        for level in ["steps", "head", "full"] {
            let (code, text) = check(&f, level);
            assert!(
                !text.lines().any(|l| l.starts_with("pyramid target:")),
                "{how} {level}: {text}"
            );
            assert_eq!(code, 0, "{how} {level}: {text}");
            assert_eq!(
                last_record(dir)["target"]["outcome"],
                "same",
                "{how} {level}"
            );
        }
    }
}
