//! STP-64: `stapel pyramid set`. The grammar library comes from a fake cargo; no test runs a nested
//! cargo build (STP-4).

mod common;

use common::{git_in, stapel};
use std::path::{Path, PathBuf};

/// A shipped data file, read at run time so that the asset is no build input of this test.
fn shipped(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A fake cargo in `bin` that copies the grammar library built next to the test executable into the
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

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A repository with ticket ABC-1, `[check]` and `[guards] dir` in `stapel.toml` and no `[pyramid]`,
/// a library crate of three tests, the shipped target data, and everything committed.
fn fixture() -> tempfile::TempDir {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let path = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(
        "\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n",
    );
    std::fs::write(&path, text).unwrap();
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(
        dir,
        "src/lib.rs",
        "#[test]\nfn a() {}\n#[test]\nfn b() {}\n#[test]\nfn c() {}\n",
    );
    write(
        dir,
        ".stapel/config/test-kinds/targets.toml",
        &shipped("config/test-kinds/targets.toml"),
    );
    common::git_config(dir, "user.email", "test-user.invalid");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "base"]);
    repo
}

#[test]
fn writes_target() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = fixture();
    let dir = repo.path();
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let old = common::read(dir, ".stapel/stapel.toml");
    let ledger_before = std::fs::read_to_string(dir.join(".stapel/process-ledger.jsonl")).unwrap_or_default();

    stapel(dir)
        .args(["pyramid", "set", "--kind", "library", "--reason", "fits a library"])
        .env("HOME", &home)
        .assert()
        .success();

    // The old bytes stay; the two tables follow them.
    let new = common::read(dir, ".stapel/stapel.toml");
    let added = new
        .strip_prefix(old.as_str())
        .unwrap_or_else(|| panic!("the old bytes are not the start of:\n{new}"));
    assert_eq!(
        added,
        "\n[pyramid]\ntolerance = 5\n\n[pyramid.target]\nunit = [50, 90]\ncomponent = [0, 30]\n\
         library-api = [10, 50]\nsystem = [0, 20]\ne2e = [0, 10]\n"
    );

    // One decision of the ticket names the target form and the reason.
    let ledger = common::read(dir, ".stapel/process-ledger.jsonl");
    let appended = ledger
        .strip_prefix(ledger_before.as_str())
        .unwrap_or_else(|| panic!("the ledger lost its old lines:\n{ledger}"));
    assert_eq!(appended.lines().count(), 1, "{appended}");
    let record: serde_json::Value = serde_json::from_str(appended.trim()).unwrap();
    assert_eq!(record["kind"], "decision");
    assert_eq!(record["ticket"], "ABC-1");
    assert_eq!(
        record["note"],
        "pyramid target: tolerance 5; unit 50-90, component 0-30, library-api 10-50, system 0-20, \
         e2e 0-10: fits a library"
    );

    // `stapel pyramid` reads the target that was written.
    let out = stapel(dir)
        .args(["pyramid"])
        .env("HOME", &home)
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    for line in [
        "target unit 50-90 share 100.0 distance 10.0",
        "target component 0-30 share 0.0 distance 0.0",
        "target library-api 10-50 share 0.0 distance 10.0",
        "target system 0-20 share 0.0 distance 0.0",
        "target e2e 0-10 share 0.0 distance 0.0",
    ] {
        assert!(stdout.lines().any(|l| l == line), "no `{line}` in:\n{stdout}");
    }
}

#[test]
fn rewrites_target() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = fixture();
    let dir = repo.path();
    // A [pyramid] table with a tolerance line between other keys and comments, and a target table
    // between other tables.
    let tail = "\n# about the pyramid\n[pyramid]\n# before the tolerance\n\
                tolerance = 9\n# after the tolerance\n\n\
                [pyramid.target]\nunit = [1, 2]\ncomponent = [3, 4]\n\n\
                # the last table\n[extra]\nkey = \"v\"\n";
    let toml = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(&toml, format!("{base}{tail}")).unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "pyramid by hand"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let old = common::read(dir, ".stapel/stapel.toml");

    stapel(dir)
        .args(["pyramid", "set", "--kind", "library", "--reason", "fits a library"])
        .env("HOME", &home)
        .assert()
        .success();

    let expected = old
        .replace("tolerance = 9\n", "tolerance = 5\n")
        .replace(
            "unit = [1, 2]\ncomponent = [3, 4]\n",
            "unit = [50, 90]\ncomponent = [0, 30]\nlibrary-api = [10, 50]\nsystem = [0, 20]\n\
             e2e = [0, 10]\n",
        );
    assert_ne!(old, expected);
    assert_eq!(common::read(dir, ".stapel/stapel.toml"), expected);
}

#[test]
fn adds_target_table() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let target = "\n[pyramid.target]\nunit = [50, 90]\ncomponent = [0, 30]\nlibrary-api = [10, 50]\n\
                  system = [0, 20]\ne2e = [0, 10]\n";
    // (the [pyramid] text added to the fixture, the old line, the new line of the tolerance)
    let cases = [
        (
            "\n[pyramid]\ncomponents = [\"src\"]\n",
            "[pyramid]\n",
            "[pyramid]\ntolerance = 5\n",
        ),
        (
            "\n[pyramid]\ntolerance = 9\n\n[[pyramid.level]]\nname = \"component\"\n\
             path = \"tests/guards/**\"\n",
            "tolerance = 9\n",
            "tolerance = 5\n",
        ),
    ];
    for (tail, from, to) in cases {
        let repo = fixture();
        let dir = repo.path();
        let toml = dir.join(".stapel/stapel.toml");
        let base = std::fs::read_to_string(&toml).unwrap();
        std::fs::write(&toml, format!("{base}{tail}")).unwrap();
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "pyramid by hand"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        let old = common::read(dir, ".stapel/stapel.toml");

        stapel(dir)
            .args(["pyramid", "set", "--kind", "library", "--reason", "fits a library"])
            .env("HOME", &home)
            .assert()
            .success();

        let expected = format!("{}{target}", old.replacen(from, to, 1));
        assert_ne!(old, expected);
        assert_eq!(common::read(dir, ".stapel/stapel.toml"), expected);
    }
}

#[test]
fn refusals() {
    // (name, arguments after `pyramid set`, change of the file text, whether the ticket is gone, cause words)
    type Change = fn(&str) -> String;
    let cases: Vec<(&str, Vec<&str>, Change, bool, &str)> = vec![
        (
            "empty reason",
            vec!["--kind", "library", "--reason", "  "],
            |t| t.to_string(),
            false,
            "reason",
        ),
        (
            "on main with no ticket",
            vec!["--kind", "library", "--reason", "r"],
            |t| t.to_string(),
            true,
            "ticket",
        ),
        (
            "no [guards] dir",
            vec!["--kind", "library", "--reason", "r"],
            |t| t.replace("\n[guards]\ndir = \"guards\"\n", ""),
            false,
            "[guards] dir",
        ),
        (
            "no [check]",
            vec!["--kind", "library", "--reason", "r"],
            |t| {
                t.replace("\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n", "")
                    .replace("\n[guards]\ndir = \"guards\"\n", "")
            },
            false,
            "[check]",
        ),
        (
            "inline target table",
            vec!["--kind", "library", "--reason", "r"],
            |t| format!("{t}\n[pyramid]\ntarget = {{ unit = [50, 80] }}\n"),
            false,
            "[pyramid]",
        ),
        (
            "dotted target keys",
            vec!["--kind", "library", "--reason", "r"],
            |t| format!("{t}\n[pyramid]\ntolerance = 9\ntarget.unit = [50, 80]\n"),
            false,
            "[pyramid]",
        ),
        (
            "target with a subtable",
            vec!["--kind", "library", "--reason", "r"],
            |t| {
                format!(
                    "{t}\n[pyramid]\ntolerance = 9\n\n[pyramid.target]\nunit = [1, 2]\n\n\
                     [pyramid.target.extra]\nk = 1\n"
                )
            },
            false,
            "[pyramid]",
        ),
        (
            "unknown kind",
            vec!["--kind", "web", "--reason", "r"],
            |t| t.to_string(),
            false,
            "web",
        ),
        (
            "a file that reads as another target",
            vec!["--kind", "library", "--reason", "r"],
            |t| {
                format!(
                    "{t}\n[pyramid]\ntolerance = [\n  7,\n]\n\n\
                     [pyramid.target]\nunit = [1, 2]\n"
                )
            },
            false,
            "[pyramid]",
        ),
    ];
    let mut failed = Vec::new();
    for (name, args, change, no_ticket, cause) in cases {
        let repo = fixture();
        let dir = repo.path();
        if no_ticket {
            std::fs::remove_dir_all(dir.join(".stapel/tickets/ABC-1")).unwrap();
        }
        let toml = dir.join(".stapel/stapel.toml");
        let text = std::fs::read_to_string(&toml).unwrap();
        std::fs::write(&toml, change(&text)).unwrap();
        let before = std::fs::read(&toml).unwrap();
        let ledger_path = dir.join(".stapel/process-ledger.jsonl");
        let ledger_before = std::fs::read(&ledger_path).ok();
        let out = stapel(dir)
            .arg("pyramid")
            .arg("set")
            .args(&args)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        let ok = out.status.code() == Some(2)
            && stderr.contains(cause)
            && std::fs::read(&toml).unwrap() == before
            && std::fs::read(&ledger_path).ok() == ledger_before;
        if !ok {
            failed.push(format!(
                "{name}: exit {:?}, stderr `{}`",
                out.status.code(),
                stderr.trim()
            ));
        }
    }
    assert!(failed.is_empty(), "failing cases:\n{}", failed.join("\n"));
}

// AC-9: in an agent's shell `pyramid set` with no grant, or with a grant of one's own, exits 1 and
// changes neither the file nor the ledger.
#[test]
fn set_dialog() {
    let repo = fixture();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let ledger = dir.join(".stapel/process-ledger.jsonl");
    let before = std::fs::read(&toml).unwrap();
    let ledger_before = std::fs::read(&ledger).ok();
    let refusal = "only a person sets the pyramid target: this shell belongs to an agent";
    for extra in [vec![], vec!["--grant", "abc"]] {
        for var in ["CLAUDECODE", "CLAUDE_CODE_ENTRYPOINT"] {
            let want = if extra.is_empty() {
                refusal
            } else {
                "the grant does not match"
            };
            stapel(dir)
                .args(["pyramid", "set", "--kind", "library", "--reason", "fits"])
                .args(&extra)
                .env(var, "1")
                .assert()
                .code(1)
                .stderr(predicates::str::contains(want));
            assert_eq!(std::fs::read(&toml).unwrap(), before);
            assert_eq!(std::fs::read(&ledger).ok(), ledger_before);
        }
    }
}

// AC-19: the layouts of the pyramid tables that `pyramid set` completes: a `[pyramid]` table with no
// `tolerance` line, a target table with no `[pyramid]` header, CRLF line ends and no final line end.
#[test]
fn layouts() {
    const NEW: &str = "unit = [50, 90]\ncomponent = [0, 30]\nlibrary-api = [10, 50]\nsystem = [0, 20]\n\
                       e2e = [0, 10]\n";
    // (name, text added to the fixture file, the text the file reads as after the set)
    let cases: Vec<(&str, String, String)> = vec![
        (
            "[pyramid] with review_every and no tolerance",
            "\n[pyramid]\nreview_every = 4\n\n[pyramid.target]\nunit = [1, 2]\n".to_string(),
            format!("\n[pyramid]\ntolerance = 5\nreview_every = 4\n\n[pyramid.target]\n{NEW}"),
        ),
        (
            "[pyramid.target] with no [pyramid]",
            "\n[pyramid.target]\nunit = [1, 2]\n\n[extra]\nkey = \"v\"\n".to_string(),
            format!("\n[pyramid]\ntolerance = 5\n\n[pyramid.target]\n{NEW}\n[extra]\nkey = \"v\"\n"),
        ),
        (
            "CRLF line ends",
            "\r\n[pyramid]\r\nreview_every = 4\r\n\r\n[pyramid.target]\r\nunit = [1, 2]\r\n".to_string(),
            format!(
                "\r\n[pyramid]\r\ntolerance = 5\r\nreview_every = 4\r\n\r\n[pyramid.target]\r\n{}",
                NEW.replace('\n', "\r\n")
            ),
        ),
        (
            "no final line end",
            "\n[pyramid]\ntolerance = 9\n\n[pyramid.target]\nunit = [1, 2]\n\n[extra]\nkey = \"v\"".to_string(),
            format!("\n[pyramid]\ntolerance = 5\n\n[pyramid.target]\n{NEW}\n[extra]\nkey = \"v\"\n"),
        ),
    ];
    let mut failed = Vec::new();
    for (name, tail, expected_tail) in cases {
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let path = fake_cargo_path(&scratch.path().join("bin"));
        let repo = fixture();
        let dir = repo.path();
        let toml = dir.join(".stapel/stapel.toml");
        let mut base = std::fs::read_to_string(&toml).unwrap();
        if name == "CRLF line ends" {
            base = base.replace('\n', "\r\n");
        }
        std::fs::write(&toml, format!("{base}{tail}")).unwrap();
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "pyramid by hand"]);
        stapel(dir)
            .args(["grammar", "build"])
            .env("PATH", &path)
            .env("HOME", &home)
            .env_remove("STAPEL_CARGO_LOCK_HELD")
            .assert()
            .success();
        let out = stapel(dir)
            .args(["pyramid", "set", "--kind", "library", "--reason", "fits a library"])
            .env("HOME", &home)
            .output()
            .unwrap();
        let new = std::fs::read_to_string(&toml).unwrap();
        let expected = format!("{base}{expected_tail}");
        if !out.status.success() || new != expected {
            failed.push(format!(
                "{name}: exit {:?}, stderr `{}`\nnew: {new:?}\nexpected: {expected:?}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
    }
    assert!(failed.is_empty(), "failing cases:\n{}", failed.join("\n"));
}

// AC-20: the PreToolUse hook asks the person about one plain `pyramid set` command, with the kind, the
// target form and the reason, and issues the grant that the command then uses; a pipe, a script and a
// command the checks refuse get no dialog and no grant.
#[test]
fn hook_dialog() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = fixture();
    let dir = repo.path();
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();
    let toml = dir.join(".stapel/stapel.toml");
    let before = std::fs::read(&toml).unwrap();
    let grants = || std::fs::read_dir(common::grants_dir(dir)).map_or(0, |d| d.count());
    // The hook's answer: (exit code, stdout, stderr).
    let hook = |command: &str| {
        let payload = serde_json::json!({
            "tool_name": "Bash",
            "cwd": dir,
            "permission_mode": "auto",
            "tool_input": { "command": command, "description": "test" },
        });
        let out = stapel(dir)
            .args(["hook", "pre-tool-use"])
            .env("HOME", &home)
            .write_stdin(payload.to_string())
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let mut failed: Vec<String> = Vec::new();
    let mut asked = Vec::new();

    // A plain command, with and without `--kind`: the dialog, and one more grant each.
    for (name, command, kind_in_replaced) in [
        (
            "plain command with --kind",
            "stapel pyramid set --kind library --reason fits",
            true,
        ),
        (
            "plain command with a detected kind",
            "stapel pyramid set --reason fits",
            false,
        ),
    ] {
        let (code, stdout, stderr) = hook(command);
        let answer: serde_json::Value = serde_json::from_str(&stdout).unwrap_or_default();
        let h = &answer["hookSpecificOutput"];
        let reason = h["permissionDecisionReason"].as_str().unwrap_or("");
        let replaced = h["updatedInput"]["command"].as_str().unwrap_or("");
        let ok = code == Some(0)
            && h["permissionDecision"] == "ask"
            && reason.contains("library")
            && reason.contains(
                "tolerance 5; unit 50-90, component 0-30, library-api 10-50, system 0-20, e2e 0-10",
            )
            && reason.contains("reason: fits")
            && replaced.starts_with("stapel pyramid set ")
            && replaced.contains("--reason fits --grant ")
            && (!kind_in_replaced || replaced.contains("--kind library"))
            && grants() == asked.len() + 1;
        if ok {
            asked.push(replaced.to_string());
        } else {
            failed.push(format!(
                "{name}: exit {code:?}, stdout `{}`, stderr `{}`, {} grants",
                stdout.trim(),
                stderr.trim(),
                grants()
            ));
            asked.push(String::new());
        }
    }
    let grants_now = grants();

    // A pipe and a script: no dialog and no grant.
    for (name, command) in [
        ("pipe", "echo x | stapel pyramid set --kind library --reason fits"),
        ("script", "sh -c 'stapel pyramid set --kind library --reason fits'"),
    ] {
        let (code, stdout, stderr) = hook(command);
        if !(code == Some(0) && stdout.is_empty() && grants() == grants_now) {
            failed.push(format!(
                "{name}: exit {code:?}, stdout `{}`, stderr `{}`",
                stdout.trim(),
                stderr.trim()
            ));
        }
    }

    // A command the checks of the command refuse: the hook denies it and issues no grant.
    for (name, command, cause) in [
        ("empty reason", "stapel pyramid set --kind library --reason ''", "--reason"),
        ("unknown kind", "stapel pyramid set --kind galaxy --reason fits", "galaxy"),
        ("no reason", "stapel pyramid set --kind library", "reason"),
    ] {
        let (code, stdout, stderr) = hook(command);
        if !(code == Some(2) && stderr.contains(cause) && grants() == grants_now) {
            failed.push(format!(
                "{name}: exit {code:?}, stdout `{}`, stderr `{}`",
                stdout.trim(),
                stderr.trim()
            ));
        }
    }
    if std::fs::read(&toml).unwrap() != before {
        failed.push("the hook changed stapel.toml".to_string());
    }

    // The replaced command writes the target in an agent's shell, and uses the grant.
    if let Some(replaced) = asked.first().filter(|c| !c.is_empty()) {
        let words: Vec<&str> = replaced.split_whitespace().skip(1).collect();
        let out = stapel(dir)
            .args(&words)
            .env("HOME", &home)
            .env("CLAUDECODE", "1")
            .output()
            .unwrap();
        let new = std::fs::read_to_string(&toml).unwrap();
        if !(out.status.success() && new.contains("[pyramid.target]") && grants() == grants_now - 1)
        {
            failed.push(format!(
                "the replaced command: exit {:?}, stderr `{}`, {} grants",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim(),
                grants()
            ));
        }
    }
    assert!(failed.is_empty(), "failing cases:\n{}", failed.join("\n"));
}

// AC-23: the last line of `set` names both files; after a commit of them the target point of
// `stapel check` is `decided`.
#[test]
fn set_then_check() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = fake_cargo_path(&scratch.path().join("bin"));
    let repo = fixture();
    let dir = repo.path();
    // The check runs the fake cargo of the shared helpers, which compiles nothing.
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(scratch.path().join("real")).unwrap();
        let real = common::fake_cargo(&scratch.path().join("real"));
        let cargo = scratch.path().join("cargo");
        std::fs::write(&cargo, format!("#!/bin/sh\nexec {real} \"$@\"\n")).unwrap();
        std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
        let toml = dir.join(".stapel/stapel.toml");
        let text = std::fs::read_to_string(&toml).unwrap().replace(
            "timeout_secs = 3600\n",
            &format!("timeout_secs = 3600\ncargo = \"{}\"\n", cargo.display()),
        );
        std::fs::write(&toml, text).unwrap();
        write(dir, "Cargo.lock", "version = 3\n\n[[package]]\nname = \"pkg\"\nversion = \"0.1.0\"\n");
        write(dir, ".gitignore", "/target\n");
    }
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "the base of the ticket"]);
    // The state of the ticket names that commit as its base.
    let base = git_in(dir, &["rev-parse", "HEAD"]);
    let state_path = dir.join(".stapel/tickets/ABC-1/state.json");
    let mut state = common::state_json(dir, "ABC-1");
    state["base"] = serde_json::Value::String(base.trim().to_string());
    std::fs::write(&state_path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1: the base of the ticket"]);
    write(
        dir,
        "tests/basic.rs",
        "#[test]\nfn needs_two() {\n    // fake: needs pub fn two\n}\n",
    );
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1 step 1 RED: two is missing"]);
    write(
        dir,
        "src/lib.rs",
        "pub fn two() {}\n#[test]\nfn a() {}\n#[test]\nfn b() {}\n#[test]\nfn c() {}\n",
    );
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", "ABC-1 step 1 GREEN: two"]);
    stapel(dir)
        .args(["grammar", "build"])
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("STAPEL_CARGO_LOCK_HELD")
        .assert()
        .success();

    let out = stapel(dir)
        .args(["pyramid", "set", "--kind", "library", "--reason", "fits a library"])
        .env("HOME", &home)
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let last = stdout.lines().last().unwrap();
    assert!(
        last.ends_with("commit .stapel/stapel.toml and .stapel/process-ledger.jsonl"),
        "{stdout}"
    );

    git_in(
        dir,
        &["add", ".stapel/stapel.toml", ".stapel/process-ledger.jsonl"],
    );
    git_in(dir, &["commit", "-q", "-m", "ABC-1: the target"]);
    let out = stapel(dir)
        .args(["check", "ABC-1", "--level", "steps"])
        .env("HOME", &home)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!text.contains("changed with no decision"), "{text}");
    let runs = std::fs::read_to_string(dir.join(".stapel/tickets/ABC-1/runs.jsonl"))
        .unwrap_or_else(|e| panic!("no runs: {e}: {text}"));
    let line = runs
        .lines()
        .rfind(|l| l.contains("\"kind\":\"check\""))
        .unwrap_or_else(|| panic!("no check record: {text}"));
    let record: serde_json::Value = serde_json::from_str(line).unwrap();
    assert_eq!(record["target"]["outcome"], "decided", "{text}");
}

// AC-25: a `--grant` of the agent's own on `pyramid set` is denied with the grant reason, in a pipe, a
// script and after `=`, and no grant is issued.
#[test]
fn denies_own_grant() {
    let repo = fixture();
    let dir = repo.path();
    let grants = || std::fs::read_dir(common::grants_dir(dir)).map_or(0, |d| d.count());
    for command in [
        "echo x | stapel pyramid set --kind library --reason fits --grant T",
        "sh -c 'stapel pyramid set --kind library --reason fits --grant T'",
        "stapel pyramid set --kind library --reason fits --grant=T",
    ] {
        common::hook_bash(dir, command, "auto")
            .code(2)
            .stderr(predicates::str::contains(
                "a --grant comes only from the permission dialog",
            ));
    }
    assert_eq!(grants(), 0);
}
