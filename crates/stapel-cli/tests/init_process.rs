//! STP-22 step 1: `stapel init` writes the process files (the skill and four agents).

mod common;

use common::{git_repo, read, snapshot, stapel};
use predicates::str::contains;
use sha2::{Digest, Sha256};
use std::path::Path;

const SKILL: &str = ".claude/skills/stapel/SKILL.md";
const AGENTS: [&str; 5] = [
    ".claude/agents/stapel-builder.md",
    ".claude/agents/stapel-drift.md",
    ".claude/agents/stapel-reviewer.md",
    ".claude/agents/stapel-spec-reviewer.md",
    ".claude/agents/stapel-external-reviewer.md",
];
const GOLDEN: &str = "tests/golden/init_agent_frontmatter.txt";

/// The frontmatter lines of `text`, from the first `---` to the next one, both included.
fn frontmatter(text: &str) -> Vec<String> {
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("---"), "no frontmatter in {text:?}");
    let mut out = vec!["---".to_string()];
    for line in lines {
        out.push(line.to_string());
        if line == "---" {
            return out;
        }
    }
    panic!("frontmatter is not closed in {text:?}");
}

/// Asserts that the file has exactly one valid marker line in its frontmatter and that the hash is
/// the SHA-256 of the file's bytes without that line and its newline; returns the version.
fn check_marker(dir: &Path, rel: &str) -> String {
    let text = read(dir, rel);
    let fm = frontmatter(&text);
    let markers: Vec<&String> = fm.iter().filter(|l| l.starts_with("# stapel:")).collect();
    assert_eq!(markers.len(), 1, "{rel}: {fm:?}");
    let line = markers[0];
    let rest = line.strip_prefix("# stapel: ").expect("marker form");
    let (version, hash) = rest.split_once(" sha256:").expect("marker form");
    let parts: Vec<&str> = version.split('.').collect();
    assert_eq!(parts.len(), 3, "{rel}: version {version}");
    assert!(parts.iter().all(|p| p.parse::<u64>().is_ok()), "{rel}");
    assert_eq!(hash.len(), 64, "{rel}");
    assert!(
        hash.chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
        "{rel}"
    );
    let without = text.replacen(&format!("{line}\n"), "", 1);
    let digest: String = Sha256::digest(without.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(digest, hash, "{rel}: the hash does not match");
    version.to_string()
}

/// A repository whose `.stapel/stapel.toml` is the starter text with `edit` applied, `init` not yet
/// run on it.
fn repo_with_config(edit: impl Fn(String) -> String) -> tempfile::TempDir {
    let scratch = git_repo();
    stapel(scratch.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let text = edit(read(scratch.path(), ".stapel/stapel.toml"));
    let repo = git_repo();
    std::fs::create_dir_all(repo.path().join(".stapel")).unwrap();
    std::fs::write(repo.path().join(".stapel/stapel.toml"), text).unwrap();
    repo
}

fn replace_line(text: String, start: &str, new: &str) -> String {
    assert!(text.lines().any(|l| l.starts_with(start)), "no {start}");
    text.lines()
        .map(|l| if l.starts_with(start) { new } else { l })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn line_of(dir: &Path, rel: &str, key: &str) -> Option<String> {
    frontmatter(&read(dir, rel))
        .into_iter()
        .find(|l| l.starts_with(key))
}

// AC-1, git dirty tree: five created lines, each file with a valid marker.
#[test]
fn creates_the_process_files() {
    let repo = git_repo();
    let dir = repo.path();
    // A dirty tree changes nothing: an untracked file is already there.
    std::fs::write(dir.join("untracked.txt"), "x").unwrap();

    let mut cmd = stapel(dir);
    let assert = cmd.args(["init", "--prefix", "ABC"]).assert().success();
    let assert = assert.stdout(contains(format!("created: {SKILL}")));
    let mut assert = assert;
    for agent in AGENTS {
        assert = assert.stdout(contains(format!("created: {agent}")));
    }
    for rel in std::iter::once(SKILL).chain(AGENTS) {
        check_marker(dir, rel);
    }
}

// AC-2: the golden file holds the four frontmatters, in process-file order, each followed by a line
// `===` except the last; the marker version is written `<version>` and the hash `<hash>`.
#[test]
fn agent_frontmatter() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();

    let mut blocks = Vec::new();
    for rel in AGENTS {
        let version = check_marker(dir, rel);
        let fm = frontmatter(&read(dir, rel)).join("\n");
        let hash_at = fm.find("sha256:").expect("marker") + "sha256:".len();
        let hash = fm[hash_at..].lines().next().unwrap().to_string();
        blocks.push(
            fm.replace(
                &format!("{version} sha256:{hash}"),
                "<version> sha256:<hash>",
            ) + "\n",
        );
    }
    let got = blocks.join("===\n");
    let want = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(GOLDEN)).unwrap();
    assert_eq!(got, want);
}

// AC-2: the model comes from the role binding; reviewers share `reviewer`; no binding, no line.
#[test]
fn model_from_the_role() {
    let repo = repo_with_config(|t| {
        let t = replace_line(
            t,
            "reviewer",
            "reviewer = { provider = \"claude-code\", model = \"claude-opus-5-5[1m]\" }",
        );
        t.lines()
            .filter(|l| !l.starts_with("drift"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    });
    let dir = repo.path();
    stapel(dir).arg("init").assert().success();

    for rel in [AGENTS[2], AGENTS[3]] {
        assert_eq!(
            line_of(dir, rel, "model:").as_deref(),
            Some("model: \"claude-opus-5-5[1m]\""),
            "{rel}"
        );
    }
    assert_eq!(
        line_of(dir, AGENTS[0], "model:").as_deref(),
        Some("model: \"claude-sonnet-5-5\"")
    );
    assert_eq!(line_of(dir, AGENTS[1], "model:"), None);
    check_marker(dir, AGENTS[1]);
}

// AC-3: the defaults, and the value of an allowed mode from the role binding.
#[test]
fn permission_mode_of_the_role() {
    let plain = git_repo();
    stapel(plain.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    assert_eq!(
        line_of(plain.path(), AGENTS[0], "permissionMode:").as_deref(),
        Some("permissionMode: acceptEdits")
    );
    for rel in &AGENTS[1..] {
        assert_eq!(
            line_of(plain.path(), rel, "permissionMode:").as_deref(),
            Some("permissionMode: default"),
            "{rel}"
        );
    }

    let set = repo_with_config(|t| {
        let t = replace_line(
            t,
            "drift",
            "drift = { provider = \"claude-code\", model = \"claude-sonnet-5-5\", permission_mode = \"plan\" }",
        );
        replace_line(
            t,
            "builder",
            "builder = { provider = \"claude-code\", model = \"claude-sonnet-5-5\", permission_mode = \"manual\" }",
        )
    });
    let dir = set.path();
    stapel(dir).arg("init").assert().success();
    assert_eq!(
        line_of(dir, AGENTS[1], "permissionMode:").as_deref(),
        Some("permissionMode: plan")
    );
    assert_eq!(
        line_of(dir, AGENTS[0], "permissionMode:").as_deref(),
        Some("permissionMode: manual")
    );
    assert_eq!(
        line_of(dir, AGENTS[2], "permissionMode:").as_deref(),
        Some("permissionMode: default")
    );
}

// AC-6: name, description, marker, in this order.
#[test]
fn skill_frontmatter() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();

    check_marker(dir, SKILL);
    let fm = frontmatter(&read(dir, SKILL));
    assert_eq!(fm.len(), 5, "{fm:?}");
    assert_eq!(fm[0], "---");
    assert_eq!(fm[1], "name: stapel");
    assert!(
        fm[2].starts_with("description: \"") && fm[2].ends_with('"') && fm[2].len() > 15,
        "{}",
        fm[2]
    );
    assert!(fm[3].starts_with("# stapel: "));
    assert_eq!(fm[4], "---");
}

// A second run changes nothing and says so.
#[test]
fn second_run_changes_nothing() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    for rel in std::iter::once(SKILL).chain(AGENTS) {
        assert!(dir.join(rel).is_file(), "{rel}");
    }
    let before = snapshot(dir);

    stapel(dir)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("already set up: nothing changed"));

    assert_eq!(snapshot(dir), before);
}

/// Runs `init` in a repository whose `role` binding is `binding`; asserts exit 1, the stderr text
/// and that nothing was written.
fn refused_binding(role: &str, binding: &str, text: &str) {
    let repo = repo_with_config(|t| replace_line(t, role, &format!("{role} = {binding}")));
    let dir = repo.path();
    let before = snapshot(dir);
    stapel(dir)
        .arg("init")
        .assert()
        .code(1)
        .stderr(contains(text));
    assert_eq!(snapshot(dir), before, "{role} {binding}");
    for rel in std::iter::once(SKILL).chain(AGENTS) {
        assert!(!dir.join(rel).exists(), "{rel}");
    }
    assert!(!dir.join(".claude/settings.json").exists());
}

// AC-4: a bypass or unknown mode refuses; `author` is not an agent role and is accepted.
#[test]
fn refuses_a_bad_permission_mode() {
    refused_binding(
        "builder",
        "{ provider = \"claude-code\", model = \"claude-sonnet-5-5\", permission_mode = \"bypassPermissions\" }",
        "stapel: [models] builder: permission_mode bypassPermissions is not allowed: it turns off the permission dialog for every call the guard lets through",
    );
    refused_binding(
        "reviewer",
        "{ provider = \"claude-code\", model = \"claude-sonnet-5-5\", permission_mode = \"yolo\" }",
        "stapel: [models] reviewer: permission_mode \"yolo\" is not one of default, acceptEdits, auto, dontAsk, plan, manual",
    );
    refused_binding(
        "drift",
        "{ provider = \"claude-code\", model = \"claude-sonnet-5-5\", permission_mode = \"Default\" }",
        "stapel: [models] drift: permission_mode \"Default\" is not one of default, acceptEdits, auto, dontAsk, plan, manual",
    );

    let repo = repo_with_config(|t| {
        replace_line(
            t,
            "author",
            "author = { provider = \"claude-code\", model = \"claude-opus-5-5\", permission_mode = \"bypassPermissions\" }",
        )
    });
    stapel(repo.path()).arg("init").assert().success();
}

// AC-5: a model that cannot be written to an agent file refuses.
#[test]
fn refuses_a_bad_model() {
    for model in ["", "[1m]", "a b", "x\\npermissionMode: plan", "x#y"] {
        let shown = model.replace("\\n", "\n");
        refused_binding(
            "builder",
            &format!("{{ provider = \"claude-code\", model = \"{model}\" }}"),
            &format!(
                "stapel: [models] builder: model \"{shown}\" cannot be written to an agent file"
            ),
        );
    }
}

/// Rewrites `rel` as an unchanged file of version 0.0.1 whose body has an extra line.
fn make_old(dir: &Path, rel: &str) {
    let text = read(dir, rel);
    let marker = frontmatter(&text)
        .into_iter()
        .find(|l| l.starts_with("# stapel:"))
        .expect("marker");
    let mut without = text.replacen(&format!("{marker}\n"), "", 1);
    without.push_str("A hand-made extra line.\n");
    let digest: String = Sha256::digest(without.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let at = without.find("\n---\n").expect("frontmatter end") + 1;
    without.insert_str(at, &format!("# stapel: 0.0.1 sha256:{digest}\n"));
    std::fs::write(dir.join(rel), without).unwrap();
}

// AC-7: an unchanged file of an older version with other text is updated; the others stay.
#[test]
fn updates_an_unchanged_file() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let want = read(dir, AGENTS[0]);
    make_old(dir, AGENTS[0]);
    assert_ne!(read(dir, AGENTS[0]), want);
    let others = read(dir, AGENTS[1]);

    let out = stapel(dir).arg("init").assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(
        stdout
            .lines()
            .any(|l| l == format!("updated: {}", AGENTS[0])),
        "{stdout}"
    );
    assert_eq!(stdout.matches("updated:").count(), 1, "{stdout}");
    assert_eq!(read(dir, AGENTS[0]), want);
    assert_eq!(read(dir, AGENTS[1]), others);
}

// AC-11: a first run ends with the restart note; a run that creates no folder prints none.
#[test]
fn restart_note() {
    let note = "note: restart Claude Code so that it loads the new agents and skill";
    let repo = git_repo();
    let dir = repo.path();
    let out = stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert_eq!(stdout.lines().last(), Some(note), "{stdout}");

    std::fs::remove_file(dir.join(AGENTS[2])).unwrap();
    let out = stapel(dir).arg("init").assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.contains(&format!("created: {}", AGENTS[2])),
        "{stdout}"
    );
    assert!(!stdout.contains("restart Claude Code"), "{stdout}");
}

const KEPT: &str =
    "is not the file stapel wrote; kept. Delete it and run stapel init to take stapel's text";

fn kept_warning(rel: &str) -> String {
    format!("warning: {rel} {KEPT}")
}

fn run_init(dir: &Path) -> (String, String) {
    let out = stapel(dir).arg("init").assert().success();
    let out = out.get_output();
    (
        String::from_utf8(out.stdout.clone()).unwrap(),
        String::from_utf8(out.stderr.clone()).unwrap(),
    )
}

/// `rel` with its marker line replaced by `marker` (removed when `None`).
fn with_marker(dir: &Path, rel: &str, marker: Option<&str>) -> String {
    let text = read(dir, rel);
    let line = frontmatter(&text)
        .into_iter()
        .find(|l| l.starts_with("# stapel:"))
        .expect("marker");
    let new = marker.map(|m| format!("{m}\n")).unwrap_or_default();
    text.replacen(&format!("{line}\n"), &new, 1)
}

/// Rewrites `rel` as an unchanged file of `version` whose body has an extra line.
fn make_version(dir: &Path, rel: &str, version: &str) {
    let without = with_marker(dir, rel, None) + "A hand-made extra line.\n";
    let digest: String = Sha256::digest(without.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let at = without.find("\n---\n").expect("frontmatter end") + 1;
    let mut text = without;
    text.insert_str(at, &format!("# stapel: {version} sha256:{digest}\n"));
    std::fs::write(dir.join(rel), text).unwrap();
}

// AC-8: an edited file is kept with the warning; the other files are written; a run that has only
// the warning does not say that nothing changed.
#[test]
fn keeps_an_edited_file() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let mut text = read(dir, AGENTS[0]);
    text.push_str("one more line\n");
    std::fs::write(dir.join(AGENTS[0]), &text).unwrap();
    std::fs::remove_file(dir.join(AGENTS[1])).unwrap();

    let (stdout, stderr) = run_init(dir);
    assert!(
        stderr.lines().any(|l| l == kept_warning(AGENTS[0])),
        "{stderr}"
    );
    assert_eq!(read(dir, AGENTS[0]), text);
    assert!(
        stdout.contains(&format!("created: {}", AGENTS[1])),
        "{stdout}"
    );
    assert!(dir.join(AGENTS[1]).is_file());

    let (stdout, stderr) = run_init(dir);
    assert!(
        stderr.lines().any(|l| l == kept_warning(AGENTS[0])),
        "{stderr}"
    );
    assert!(!stdout.contains("already set up"), "{stdout}");
    assert_eq!(read(dir, AGENTS[0]), text);
}

// AC-8: no marker line, a marker that is not valid, two markers, a marker in the body only.
#[test]
fn keeps_a_file_without_a_valid_marker() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let line = frontmatter(&read(dir, AGENTS[0]))
        .into_iter()
        .find(|l| l.starts_with("# stapel:"))
        .unwrap();
    let hash = line.split_once("sha256:").unwrap().1.to_string();
    let valid = format!("# stapel: 0.0.1 sha256:{hash}");
    let cases: Vec<(&str, String)> = vec![
        (SKILL, with_marker(dir, SKILL, None)),
        (
            AGENTS[0],
            with_marker(
                dir,
                AGENTS[0],
                Some(&format!("# stapel: 0.1 sha256:{hash}")),
            ),
        ),
        (
            AGENTS[1],
            with_marker(
                dir,
                AGENTS[1],
                Some(&format!("# stapel: 0.0.1 sha256:{}", hash.to_uppercase())),
            ),
        ),
        (
            AGENTS[2],
            with_marker(dir, AGENTS[2], Some(&format!("{line}\n{valid}"))),
        ),
        (
            AGENTS[3],
            with_marker(dir, AGENTS[3], None) + &format!("{valid}\n"),
        ),
    ];
    for (rel, text) in &cases {
        std::fs::write(dir.join(rel), text).unwrap();
    }

    let (stdout, stderr) = run_init(dir);
    for (rel, text) in &cases {
        assert!(
            stderr.lines().any(|l| l == kept_warning(rel)),
            "{rel}: {stderr}"
        );
        assert_eq!(&read(dir, rel), text, "{rel}");
    }
    assert!(!stdout.contains("already set up"), "{stdout}");
}

// AC-8: a symlink (to a copy of stapel's text, or dangling) and a file that is not UTF-8.
#[test]
fn keeps_a_symlink_and_non_utf8() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let outside = tempfile::tempdir().unwrap();
    let copy = outside.path().join("copy.md");
    std::fs::write(&copy, read(dir, AGENTS[0])).unwrap();
    let dangling = outside.path().join("missing.md");
    let mut bytes = read(dir, AGENTS[2]).into_bytes();
    bytes.push(0xff);

    std::fs::remove_file(dir.join(AGENTS[0])).unwrap();
    std::os::unix::fs::symlink(&copy, dir.join(AGENTS[0])).unwrap();
    std::fs::remove_file(dir.join(AGENTS[1])).unwrap();
    std::os::unix::fs::symlink(&dangling, dir.join(AGENTS[1])).unwrap();
    std::fs::write(dir.join(AGENTS[2]), &bytes).unwrap();

    let (stdout, stderr) = run_init(dir);
    for rel in [AGENTS[0], AGENTS[1], AGENTS[2]] {
        assert!(
            stderr.lines().any(|l| l == kept_warning(rel)),
            "{rel}: {stderr}"
        );
    }
    assert!(!stdout.contains("already set up"), "{stdout}");
    assert!(std::fs::symlink_metadata(dir.join(AGENTS[0]))
        .unwrap()
        .is_symlink());
    assert!(std::fs::symlink_metadata(dir.join(AGENTS[1]))
        .unwrap()
        .is_symlink());
    assert!(!dangling.exists(), "written through a dangling symlink");
    assert_eq!(std::fs::read(dir.join(AGENTS[2])).unwrap(), bytes);
}

// AC-9: an unchanged file of a greater version is kept with a warning; a version that is smaller
// by its numbers (0.0.10 against 0.1.x) is updated.
#[test]
fn keeps_a_newer_file() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    make_version(dir, AGENTS[0], "999.0.0");
    make_version(dir, AGENTS[1], "0.0.10");
    let newer = read(dir, AGENTS[0]);

    let (stdout, stderr) = run_init(dir);
    let own = env!("CARGO_PKG_VERSION");
    let warning = format!(
        "warning: {} was written by stapel 999.0.0, newer than this stapel {own}; kept",
        AGENTS[0]
    );
    assert!(stderr.lines().any(|l| l == warning), "{stderr}");
    assert_eq!(read(dir, AGENTS[0]), newer);
    assert!(
        stdout
            .lines()
            .any(|l| l == format!("updated: {}", AGENTS[1])),
        "{stdout}"
    );
    assert!(!stdout.contains("already set up"), "{stdout}");
}

// AC-10: a directory at a process file's path refuses before any write.
#[test]
fn refuses_a_directory() {
    let repo = git_repo();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join(".claude/agents/stapel-builder.md")).unwrap();

    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .code(1)
        .stderr(contains(
            "stapel: .claude/agents/stapel-builder.md is a directory; nothing was written",
        ));

    assert!(!dir.join(".stapel").exists());
    assert!(!dir.join(".claude/settings.json").exists());
    for rel in std::iter::once(SKILL).chain(AGENTS) {
        assert!(!dir.join(rel).is_file(), "{rel}");
    }
}

const SETTINGS: &str = ".claude/settings.json";
const SESSION_LINE: &str =
    "command -v stapel >/dev/null 2>&1 || exit 0; stapel hook session-start 2>/dev/null || exit 0";

fn settings_json(dir: &Path) -> serde_json::Value {
    serde_json::from_str(&read(dir, SETTINGS)).unwrap()
}

fn init_in(dir: &Path) -> String {
    let out = stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    String::from_utf8(out.get_output().stdout.clone()).unwrap()
}

// AC-12: a fresh install adds the SessionStart entry; a second run adds none.
#[test]
fn installs_the_session_hook() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);

    let s = settings_json(dir);
    let entries = s["hooks"]["SessionStart"].as_array().expect("SessionStart");
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["matcher"], "startup|clear|compact");
    let hooks = entries[0]["hooks"].as_array().unwrap();
    assert_eq!(hooks.len(), 1);
    assert_eq!(hooks[0]["type"], "command");
    assert_eq!(hooks[0]["command"], SESSION_LINE);
    assert_eq!(hooks[0]["timeout"], 10);

    let before = read(dir, SETTINGS);
    init_in(dir);
    assert_eq!(read(dir, SETTINGS), before);
    assert_eq!(
        settings_json(dir)["hooks"]["SessionStart"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

// AC-12: a foreign SessionStart entry stays; the session hook alone gets its own label; a
// SessionStart that is not an array refuses and leaves the file as it was.
#[test]
fn session_hook_next_to_others() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);

    let mut s = settings_json(dir);
    let foreign = serde_json::json!({
        "matcher": "startup",
        "hooks": [{ "type": "command", "command": "echo foreign" }]
    });
    s["hooks"]["SessionStart"] = serde_json::json!([foreign]);
    s["theme"] = serde_json::json!("dark");
    std::fs::write(
        dir.join(SETTINGS),
        serde_json::to_string_pretty(&s).unwrap(),
    )
    .unwrap();

    let stdout = init_in(dir);
    assert!(
        stdout
            .lines()
            .any(|l| l == "appended: .claude/settings.json (stapel session hook)"),
        "{stdout}"
    );
    let after = settings_json(dir);
    let entries = after["hooks"]["SessionStart"].as_array().unwrap();
    assert_eq!(entries.len(), 2, "{entries:?}");
    assert_eq!(entries[0], foreign);
    assert_eq!(entries[1]["hooks"][0]["command"], SESSION_LINE);
    assert_eq!(after["theme"], "dark");
    assert_eq!(after["hooks"]["PreToolUse"], s["hooks"]["PreToolUse"]);
    assert_eq!(after["hooks"]["PostToolUse"], s["hooks"]["PostToolUse"]);

    let mut bad = after.clone();
    bad["hooks"]["SessionStart"] = serde_json::json!({ "matcher": "x", "hooks": [] });
    let start = serde_json::to_string_pretty(&bad).unwrap();
    std::fs::write(dir.join(SETTINGS), &start).unwrap();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .code(1)
        .stderr(contains(
            "stapel: .claude/settings.json: the hooks.SessionStart field must be an array",
        ));
    assert_eq!(read(dir, SETTINGS), start);
}

// AC-14: the installed session line prints nothing and exits 0 when `stapel` is not on PATH.
#[test]
fn session_hook_line_without_stapel() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);

    let s = settings_json(dir);
    let line = s["hooks"]["SessionStart"][0]["hooks"][0]["command"]
        .as_str()
        .expect("the installed session line")
        .to_string();
    let empty = tempfile::tempdir().unwrap();
    let out = std::process::Command::new("/bin/sh")
        .args(["-c", &line])
        .env("PATH", empty.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert!(out.status.success(), "{:?}", out.status);
    assert!(out.stdout.is_empty(), "{:?}", out.stdout);
    assert!(out.stderr.is_empty(), "{:?}", out.stderr);
}

/// The body of a process file: the text after its frontmatter, whitespace collapsed to single spaces.
fn body_of(dir: &Path, rel: &str) -> String {
    let text = read(dir, rel);
    let fm = frontmatter(&text);
    let rest: Vec<&str> = text.lines().skip(fm.len()).collect();
    rest.join("\n")
}

fn collapsed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// AC-15, AC-16: the skill body has the four headings, nine numbered rules under the spec process and
// the two exact sentences.
#[test]
fn skill_text_holds_the_process() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let body = body_of(dir, SKILL);

    for heading in [
        "## The loop",
        "## How work is done",
        "## The spec process",
        "## Build and review",
    ] {
        assert!(body.lines().any(|l| l == heading), "no heading {heading:?}");
    }

    let mut numbers = Vec::new();
    let mut inside = false;
    for line in body.lines() {
        if line.starts_with("## ") {
            inside = line == "## The spec process";
        } else if inside {
            if let Some((n, _)) = line.split_once(". ") {
                if let Ok(n) = n.parse::<u32>() {
                    numbers.push(n);
                }
            }
        }
    }
    assert_eq!(numbers, (1..=9).collect::<Vec<u32>>());

    let flat = collapsed(&body);
    for sentence in [
        "Before the spec review, run stapel brief on every Plan step and split the steps it refuses.",
        "stapel ok runs at three points: after the spec review, before code review, and at the close.",
        "Spec changes inside the promise found during the build go to the notes and into the ticket once, confirmed by the ok before code review.",
    ] {
        assert!(flat.contains(sentence), "missing {sentence:?}");
    }
}

// STP-32 AC-10: the skill names `stapel page KEY` in the `write-page` bullet and in rule 5.
#[test]
fn skill_text_names_the_page() {
    const BULLET: &str = "- `write-page`: run `stapel page KEY` and name the path it prints in the chat; the person reads the page in the editor while the dialog of `stapel ok KEY` waits.";
    const RULE: &str = "Right after the list run `stapel page KEY`, name the path of the page in the chat, then run `stapel ok KEY` as one plain command";
    const OLD: &str = "Right after the list run `stapel ok KEY`";
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let written = collapsed(&body_of(dir, SKILL));
    let ours = collapsed(&body_of(&repo_root(), SKILL));
    for (name, flat) in [("init", written), ("repository", ours)] {
        assert!(flat.contains(BULLET), "{name}: no write-page bullet");
        assert!(flat.contains(RULE), "{name}: no rule 5 sentence");
        assert!(!flat.contains(OLD), "{name}: old rule 5 sentence");
    }
}

// STP-41 AC-14: the starter holds a commented `[guards]` example and the skill names the guards folder,
// the dialog and the commit of a tightened baseline.
#[test]
fn starter_names_guards() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let starter = read(dir, ".stapel/stapel.toml");
    for start in ["# [guards]", "# dir", "# [[guards.check]]", "# baseline"] {
        assert!(starter.lines().any(|l| l.starts_with(start)), "no {start}");
    }
    for line in starter.lines().filter(|l| l.contains("guards")) {
        assert!(line.starts_with('#'), "uncommented {line:?}");
    }
    let skill = collapsed(&body_of(dir, SKILL));
    assert!(skill.contains("`[guards] dir`"), "no folder");
    assert!(skill.contains("asks the person in a dialog"), "no dialog");
    assert!(skill.contains("tightened baseline"), "no baseline commit");
    assert!(skill.contains("`history:` line"), "no history line");
}

// STP-43 AC-4: init prints the reach warnings after every refusal check and before it writes; a
// refusal prints none.
#[test]
fn guard_reach_warning() {
    let with_guard = |t: String| {
        format!(
            "{t}\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
             [[guards.check]]\nname = \"cov\"\ncommand = 'sh scripts/cov.sh'\n"
        )
    };
    let script = |dir: &Path| {
        std::fs::create_dir_all(dir.join("scripts")).unwrap();
        std::fs::write(dir.join("scripts/cov.sh"), "exit 0\n").unwrap();
    };
    let warning = "warning: guard cov reads scripts/cov.sh outside guards; a guard's scripts and configs belong in guards";

    let repo = repo_with_config(with_guard);
    let dir = repo.path();
    script(dir);
    let (stdout, stderr) = run_init(dir);
    assert_eq!(stderr.matches(warning).count(), 1, "{stderr}");
    assert!(stdout.contains("created: "), "{stdout}");
    assert!(dir.join(SKILL).is_file());
    for rel in AGENTS {
        assert!(dir.join(rel).is_file(), "{rel}");
    }

    let repo = repo_with_config(|t| {
        with_guard(replace_line(
            t,
            "external",
            "external = { provider = \"claude-code\", model = \"claude-sonnet-5-5\", permission_mode = \"bypassPermissions\" }",
        ))
    });
    let dir = repo.path();
    script(dir);
    let before = snapshot(dir);
    let out = stapel(dir).arg("init").assert().code(1);
    let err = String::from_utf8_lossy(&out.get_output().stderr).into_owned();
    assert!(err.contains("permission_mode bypassPermissions"), "{err}");
    assert!(!err.contains("reads scripts/cov.sh"), "{err}");
    assert_eq!(snapshot(dir), before);

    let repo = repo_with_config(|t| {
        with_guard(replace_line(
            t,
            "external",
            "external = { provider = \"anthropic-api\", model = \"claude-opus-5-5\" }",
        ))
    });
    let dir = repo.path();
    script(dir);
    let before = snapshot(dir);
    let out = stapel(dir).arg("init").assert().code(1);
    let err = String::from_utf8_lossy(&out.get_output().stderr).into_owned();
    assert!(
        err.contains("[models] external: provider \"anthropic-api\" is not claude-code"),
        "{err}"
    );
    assert!(!err.contains("reads scripts/cov.sh"), "{err}");
    assert_eq!(snapshot(dir), before);

    let repo = repo_with_config(with_guard);
    let dir = repo.path();
    script(dir);
    std::fs::create_dir_all(dir.join(SKILL)).unwrap();
    let before = snapshot(dir);
    let out = stapel(dir).arg("init").assert().code(1);
    let err = String::from_utf8_lossy(&out.get_output().stderr).into_owned();
    assert!(err.contains("is a directory; nothing was written"), "{err}");
    assert!(!err.contains("reads scripts/cov.sh"), "{err}");
    assert_eq!(snapshot(dir), before);
}

// STP-46 AC-5: a script that the second line of a guard command runs gives the reach warning.
#[test]
fn guard_reach_after_newline() {
    let repo = repo_with_config(|t| {
        format!(
            "{t}\n[check]\nrunner = \"cargo\"\ntimeout_secs = 3600\n\n[guards]\ndir = \"guards\"\n\n\
             [[guards.check]]\nname = \"cov\"\ncommand = \"cargo fmt --check\\nsh scripts/cov.sh\"\n"
        )
    });
    let dir = repo.path();
    std::fs::create_dir_all(dir.join("scripts")).unwrap();
    std::fs::write(dir.join("scripts/cov.sh"), "exit 0\n").unwrap();
    let warning = "warning: guard cov reads scripts/cov.sh outside guards; a guard's scripts and configs belong in guards";
    let (stdout, stderr) = run_init(dir);
    assert_eq!(stderr.matches(warning).count(), 1, "{stderr}");
    assert!(stdout.contains("created: "), "{stdout}");
    assert!(dir.join(SKILL).is_file());
    for rel in AGENTS {
        assert!(dir.join(rel).is_file(), "{rel}");
    }
}

// STP-43 AC-5: the starter comment and the skill say that a guard's scripts and configs belong in dir.
#[test]
fn guard_reach_text() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let line = "# [guards]   # a guard's scripts and configs belong in dir: an agent edits a file outside it with no dialog";
    let starter = read(dir, ".stapel/stapel.toml");
    assert!(starter.lines().any(|l| l == line), "no starter line");
    let sentence = "A guard's scripts and configs belong in the guards folder; an agent edits a file outside it with no dialog.";
    assert!(collapsed(&body_of(dir, SKILL)).contains(sentence), "no installed sentence");
    let asset = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/skill.md"),
    )
    .unwrap();
    assert!(collapsed(&asset).contains(sentence), "no asset sentence");
}

// AC-17: each agent body holds the role lines.
#[test]
fn agent_texts_hold_their_rules() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let roles: [(&str, &[&str]); 4] = [
        (
            AGENTS[0],
            &[
                "stapel brief",
                "GREEN never changes files under tests/",
                "Write files with Edit or Write, never with sed, cat or a redirection",
                "Never git push",
                "never switch branches",
                "never run stapel ok or stapel close",
            ],
        ),
        (AGENTS[1], &["only the step's diff and its criteria"]),
        (
            AGENTS[2],
            &[
                "You work on a copy",
                "run no builds",
                "catchable_at",
                "deletion check",
                "claims check",
                "verification gap",
            ],
        ),
        (
            AGENTS[3],
            &[
                "first read only the Frame and the criteria",
                "Clear, Partial or Missing",
                "inside",
                "outside",
            ],
        ),
    ];
    for (rel, phrases) in roles {
        let flat = collapsed(&body_of(dir, rel));
        for phrase in phrases {
            assert!(flat.contains(phrase), "{rel}: missing {phrase:?}");
        }
    }
}

// STP-76 AC-14: the agents that write findings ask for a rule id and a rule note; the skill sends
// a ledger decision through a question dialog and `--answer <n>`.
#[test]
fn texts_name_the_ids_and_the_answer() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let finding_files = [
        ".claude/agents/stapel-reviewer.md",
        ".claude/agents/stapel-drift.md",
        ".claude/agents/stapel-depends.md",
        ".claude/agents/stapel-spec-reviewer.md",
        ".claude/agents/stapel-external-reviewer.md",
    ];
    for rel in finding_files {
        let body = body_of(dir, rel);
        let mut real = 0;
        for line in body.lines().filter(|l| l.starts_with("{\"id\"")) {
            if line.contains("\"claim\":\"<") {
                real += 1;
                assert!(line.contains("\"rule_note\":\"<"), "{rel}: no rule_note in {line}");
                assert!(!line.contains("\"rule\":\"<the rule"), "{rel}: old rule text in {line}");
                assert!(line.contains("\"rule\":\""), "{rel}: no rule in {line}");
            } else {
                assert!(line.contains("\"rule\":\"none\""), "{rel}: {line}");
                assert!(!line.contains("rule_note"), "{rel}: clean record has rule_note");
            }
        }
        assert!(real >= 1, "{rel}: no finding line");
        let flat = collapsed(&body);
        for phrase in [
            ".stapel/config/process-rules.toml",
            "an unknown id makes the import refuse the file",
            "at most 500 characters",
        ] {
            assert!(flat.contains(phrase), "{rel}: missing {phrase:?}");
        }
    }

    let skill = body_of(dir, SKILL);
    let flat = collapsed(&skill);
    for phrase in [
        "in a question dialog",
        "stapel ledger add --kind decision --answer <n> --note TEXT",
        "the record then comes with no dialog",
        "gives the dialog of today",
        "`rule` is an id of `.stapel/config/process-rules.toml` or `none`",
        "`rule_note`",
    ] {
        assert!(flat.contains(phrase), "skill: missing {phrase:?}");
    }
    let pyramid = skill.lines().find(|l| l.starts_with("- `review-pyramid`")).expect("bullet");
    assert!(pyramid.contains("--answer"), "{pyramid}");
}

// AC-23: the spec reviewer judges the criteria pack with its own record.
#[test]
fn spec_reviewer_judges_the_criteria() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let flat = collapsed(&body_of(dir, AGENTS[3]));
    for phrase in [
        "The pack of `--stage criteria` is a different task from the spec review.",
        "\"stage\":\"criteria-review\"",
        "the round of the pack",
        "\"role\":\"external\"",
        "`HIGH` or `MEDIUM` only for a criterion that is weaker than the one it replaces or for a change outside the Contract",
        "Otherwise return one LOW record with the claim `no departure found`.",
        "You compare each changed criterion, each added criterion and the changed Terms and Guarantees (`## Rest of the Spec` of the pack) with the Contract",
    ] {
        assert!(flat.contains(phrase), "spec reviewer text lacks {phrase:?}");
    }
}

/// The spec reviewer text that `init` writes in a new repository and the one of this repository, collapsed.
fn spec_reviewer_texts() -> [String; 2] {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let fresh = collapsed(&body_of(dir, AGENTS[3]));
    let ours = collapsed(&body_of(repo_root(), AGENTS[3]));
    [fresh, ours]
}

// STP-81 AC-14: the criteria records are numbered from the first id of the pack on.
#[test]
fn spec_reviewer_uses_the_first_id() {
    for flat in spec_reviewer_texts() {
        let phrase = "The ids of the records go from the `first id` of the pack on, one number more for each record.";
        assert!(flat.contains(phrase), "spec reviewer text lacks {phrase:?}");
    }
}

// STP-81 AC-15: `changes` of a HIGH or MEDIUM record names each changed criterion, or `rest`.
#[test]
fn spec_reviewer_names_the_changes() {
    for flat in spec_reviewer_texts() {
        for phrase in [
            "`changes` of a HIGH or MEDIUM record names each changed criterion (`AC-<n>`), or `rest`, that the claim is about, as a list.",
            "The names come from `## Changed criteria` and `## Rest of the Spec` of the pack.",
            "\"changes\":[\"AC-<n>\"]",
            "A removed criterion never appears in a pack.",
        ] {
            assert!(flat.contains(phrase), "spec reviewer text lacks {phrase:?}");
        }
    }
}

// AC-20: the skill agrees with the process it describes.
#[test]
fn skill_text_is_consistent() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let flat = collapsed(&body_of(dir, SKILL));
    for sentence in [
        "An untagged ticket gets the ticket lint and one stapel-reviewer; a tagged ticket gets stapel-reviewer, an external reviewer, and stapel-drift once before code review.",
        "A third round runs without a question when round 2 left no HIGH finding inside the promise; a HIGH finding after round 2 goes to the person.",
        "stapel ok and stapel close run only as one plain command whose permission dialog the person answers.",
        "During the build you do not read the brief; before the spec review you run stapel brief only to check each step's size.",
        "A ticket tagged guard or security has an Abuse table: each attempt of a careless agent and its outcome.",
    ] {
        assert!(flat.contains(sentence), "missing {sentence:?}");
    }
    assert!(!flat.contains("Review before merge:"));
}

// AC-21: the builder never rewrites history or drops work.
#[test]
fn builder_text_forbids_history_rewrites() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let flat = collapsed(&body_of(dir, AGENTS[0]));
    assert!(
        flat.contains("Never run git reset --hard, git stash or git checkout -- <file>."),
        "missing sentence"
    );
}

// AC-10: the builder runs the private-data test with the ticket lint before each GREEN; the skill says
// the Test plan names both.
#[test]
fn builder_runs_the_privacy_test() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let builder = collapsed(&body_of(dir, AGENTS[0]));
    assert!(
        builder.contains(
            "the private-data test of the project with the ticket lint before each GREEN"
        ),
        "builder text lacks the privacy test"
    );
    let skill = collapsed(&body_of(dir, SKILL));
    assert!(
        skill.contains("the Test plan names both"),
        "skill rule 6 lacks the Test plan sentence"
    );
}

// AC-8: the skill and the reviewer agent name the review pack.
#[test]
fn skill_text_names_the_review_pack() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let body = body_of(dir, SKILL);
    let line = body
        .lines()
        .find(|l| l.starts_with("- `code-review`:"))
        .expect("no code-review line in the skill");
    let flat_line = collapsed(line);
    assert!(
        flat_line.contains("stapel review start KEY --round N"),
        "{flat_line:?}"
    );
    assert!(
        flat_line.contains("give every reviewer it prints the path of pack.md"),
        "{flat_line:?}"
    );
    assert!(
        flat_line.contains(
            "before each next round, add a fix step to the Plan for each finding with the fate patch"
        ),
        "{flat_line:?}"
    );
    assert!(!collapsed(&body).contains("a copy (`git archive`)"));

    let reviewer = collapsed(&body_of(dir, AGENTS[2]));
    assert!(
        reviewer.contains("Read pack.md first; read files only in the review folder it names."),
        "reviewer text lacks the pack sentence"
    );
    assert!(!reviewer.contains("git archive"), "reviewer names git archive");
}

// AC-11: the drift agent reviews the whole ticket from a pack and keeps the step-drift line.
#[test]
fn drift_text_reviews_the_whole_ticket() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let drift = collapsed(&body_of(dir, AGENTS[1]));
    assert!(
        drift.contains(
            "When the orchestrator gives you a pack.md instead of a step, you review the whole ticket"
        ),
        "drift text lacks the pack sentence"
    );
    assert!(drift.contains("\"stage\":\"code-review\""), "no code-review line");
    assert!(drift.contains("\"stage\":\"step-drift\""), "no step-drift line");
    let raw = body_of(dir, AGENTS[1]);
    let first = collapsed(raw.split("\n\n").next().unwrap());
    assert!(
        first.contains("pack.md") && first.contains("diff"),
        "first paragraph does not name both inputs"
    );
    assert!(
        !drift.contains("do not look for more context"),
        "drift text still forbids more context"
    );
}

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
}

// STP-25 AC-1: this repository's config has the `description` section first and requires it.
#[test]
fn this_repository_confirms_the_description() {
    let text = std::fs::read_to_string(repo_root().join(".stapel/stapel.toml")).unwrap();
    let config = stapel_core::config::Config::parse(&text).unwrap();
    let first = &config.sections[0];
    assert_eq!(first.id, "description");
    assert_eq!(first.title, "Description");
    assert_eq!(first.owner, "product");
    assert!(first.depends_on.is_empty());
    for s in &config.sections {
        assert!(!s.depends_on.iter().any(|d| d == "description"), "{}", s.id);
    }
    assert_eq!(
        config.build.requires,
        ["description", "spec", "design", "proof"]
    );
}

// AC-18: a new repository with this repository's config gets process files equal to this repository's.
#[test]
fn this_repository_has_the_current_files() {
    let root = repo_root();
    let repo = git_repo();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join(".stapel")).unwrap();
    std::fs::copy(
        root.join(".stapel/stapel.toml"),
        dir.join(".stapel/stapel.toml"),
    )
    .unwrap();
    stapel(dir).arg("init").assert().success();
    for rel in std::iter::once(SKILL).chain(AGENTS) {
        let ours = std::fs::read(root.join(rel))
            .unwrap_or_else(|e| panic!("this repository has no {rel}: {e}"));
        let fresh = std::fs::read(dir.join(rel)).unwrap();
        assert!(ours == fresh, "{rel} differs from what init writes");
    }
}

// STP-76 AC-7: the Rules file of this repository is the one that `init` writes in a new repository.
#[test]
fn this_repository_has_the_rules_file() {
    const RULES: &str = ".stapel/config/process-rules.toml";
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let ours = std::fs::read(repo_root().join(RULES))
        .unwrap_or_else(|e| panic!("this repository has no {RULES}: {e}"));
    assert!(
        ours == std::fs::read(dir.join(RULES)).unwrap(),
        "{RULES} differs from what init writes"
    );
}

// AC-22: both catalogues are created equal to this repository's files; an edited one stays, with no
// label.
#[test]
fn installs_the_catalogues() {
    const CATALOGUES: [&str; 3] = [
        ".stapel/config/coverage-taxonomy.yml",
        ".stapel/config/external-states.yml",
        ".stapel/config/test-kinds/cargo.toml",
    ];
    let repo = git_repo();
    let dir = repo.path();
    let mut assert = stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    for rel in CATALOGUES {
        assert = assert.stdout(contains(format!("created: {rel}")));
        assert_eq!(
            std::fs::read(dir.join(rel)).unwrap(),
            std::fs::read(repo_root().join(rel)).unwrap(),
            "{rel}"
        );
    }

    std::fs::write(dir.join(CATALOGUES[0]), "edited\n").unwrap();
    std::fs::write(dir.join(CATALOGUES[2]), "edited\n").unwrap();
    let out = stapel(dir).arg("init").assert().success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).into_owned();
    for rel in CATALOGUES {
        assert!(!stdout.contains(rel), "{stdout}");
    }
    assert_eq!(read(dir, CATALOGUES[0]), "edited\n");
    assert_eq!(read(dir, CATALOGUES[2]), "edited\n");
}

// AC-19: CLAUDE.md keeps only its own rules and names the skill.
#[test]
fn claude_md_names_the_skill() {
    let text = std::fs::read_to_string(repo_root().join("CLAUDE.md")).unwrap();
    assert!(!text.lines().any(|l| l == "## The spec process"));
    assert!(!text.lines().any(|l| l == "## Build and review"));
    assert!(text.contains(".claude/skills/stapel/SKILL.md"));
}

// STP-23 AC-12: the skill names the triage commands, the fates and the two actions.
#[test]
fn skill_text_names_the_triage() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let body = body_of(dir, SKILL);
    let flat = collapsed(&body);

    assert!(flat.contains(
        "stapel findings import and stapel ledger add --kind finding or catches run without a dialog; stapel ledger add --kind decision keeps its dialog."
    ));
    assert!(!flat.contains("each import is a permission dialog"));

    // A bullet is its first line and the continuation lines that follow it.
    let bullet = |start: &str| -> String {
        let lines: Vec<&str> = body.lines().collect();
        let i = lines
            .iter()
            .position(|l| l.starts_with(start))
            .unwrap_or_else(|| panic!("no line starting {start:?}"));
        let mut parts = vec![lines[i]];
        for l in &lines[i + 1..] {
            if l.trim().is_empty() || l.starts_with("- ") || l.starts_with('#') {
                break;
            }
            parts.push(l);
        }
        collapsed(&parts.join("\n"))
    };
    let triage = bullet("- `triage`:");
    assert!(triage.contains("stapel findings triage FILE KEY"), "{triage:?}");
    assert!(
        triage.contains("patch, bad_plan, intent_gap, defer or no-change"),
        "{triage:?}"
    );
    let ask = bullet("- `ask-human`:");
    assert!(ask.contains("ask the person in the chat"), "{ask:?}");
    assert!(ask.contains("with the person's answer as the note"), "{ask:?}");
}

// AC-19: CLAUDE.md names the program that lints tickets.
#[test]
fn claude_md_names_the_ticket_lint() {
    let text = std::fs::read_to_string(repo_root().join("CLAUDE.md")).unwrap();
    assert!(text.contains("crates/stapel-cli/tests/ticket_drift.rs"));
}

// AC-23: the skill keeps the rules that CLAUDE.md held before the move.
#[test]
fn skill_text_keeps_the_old_rules() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let flat = collapsed(&body_of(dir, SKILL));
    for sentence in [
        "A GREEN commit that changes a criterion's meaning says spec change: AC-<n>, <reason> in its message; stapel check reads it.",
        "For a tagged ticket, study the prior art (earlier tickets, other tools) before the questions.",
        "stapel check runs the tests with the lock file as it is, so a stale lock file fails the check.",
        "The other actions of stapel next name their own command or file; do what they name.",
        "The ticket lint fails when",
    ] {
        assert!(flat.contains(sentence), "missing {sentence:?}");
    }
}

// AC-24: the builder makes only the GREEN when the RED exists.
#[test]
fn builder_text_for_green_step() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let flat = collapsed(&body_of(dir, AGENTS[0]));
    assert!(
        flat.contains("For green-step the RED exists: make only the GREEN."),
        "missing sentence"
    );
    assert!(!flat.contains("Run only the test command"));
}

// STP-25 AC-9: the orchestrator closes through the permission dialog.
#[test]
fn skill_text_runs_close_through_the_dialog() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let flat = collapsed(&body_of(dir, SKILL));
    for sentence in [
        "They type no stapel command.",
        "- `close`: run the command that stapel next prints, with `<text>` replaced by one sentence of why the ticket is done; the person answers its permission dialog.",
        "stapel ok and stapel close run only as one plain command whose permission dialog the person answers.",
    ] {
        assert!(flat.contains(sentence), "missing {sentence:?}");
    }
    for old in [
        "the one exception is stapel close",
        "stapel close is run by the person",
    ] {
        assert!(!flat.contains(old), "old sentence {old:?} is still there");
    }
}

// AC-25: the skill and the builder agree on the close rule, the ticket lint and the green-step line.
#[test]
fn texts_agree_on_close_lint_and_green_step() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let skill = collapsed(&body_of(dir, SKILL));
    for sentence in [
        "They type no stapel command.",
        "The ticket lint fails when a ticket names a test that does not exist, a test exists that no ticket names, a criterion quotes an output line that is not in the code, a ticket names a missing path, a tagged ticket lacks its tables or a dated self-check, a ticket tagged guard or security lacks its Abuse table, the test lists of criteria, Test plan and Proof disagree, or a CLI option is in no Inputs table.",
        "The builder runs the ticket lint before each commit.",
    ] {
        assert!(skill.contains(sentence), "skill misses {sentence:?}");
    }
    let builder = body_of(dir, AGENTS[0]);
    let green = builder
        .lines()
        .position(|l| l.starts_with("2. GREEN"))
        .expect("builder has a line that starts `2. GREEN`");
    let after = collapsed(&builder.lines().skip(green).collect::<Vec<_>>().join("\n"));
    assert!(
        after.contains("For green-step the RED exists: make only the GREEN. Skip item 1."),
        "green-step sentence missing after the GREEN item"
    );
    assert!(collapsed(&builder).contains("before each commit"));
}

// AC-2, D1-1: the marker of every written file holds the version of the binary.
#[test]
fn marker_holds_the_binary_version() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    for rel in std::iter::once(SKILL).chain(AGENTS) {
        assert_eq!(check_marker(dir, rel), env!("CARGO_PKG_VERSION"), "{rel}");
    }
}

// AC-3, D1-2: `plan` on the reviewer binding reaches both reviewer files.
#[test]
fn reviewer_mode_reaches_both_reviewers() {
    let repo = repo_with_config(|t| {
        replace_line(
            t,
            "reviewer",
            "reviewer = { provider = \"claude-code\", model = \"claude-sonnet-5-5\", permission_mode = \"plan\" }",
        )
    });
    let dir = repo.path();
    stapel(dir).arg("init").assert().success();
    for rel in [AGENTS[2], AGENTS[3]] {
        assert_eq!(
            line_of(dir, rel, "permissionMode:").as_deref(),
            Some("permissionMode: plan"),
            "{rel}"
        );
    }
}

// AC-3, E-4: a changed `reviewer` model updates both reviewer files at the next init.
#[test]
fn model_change_updates_both_reviewers() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let text = replace_line(
        read(dir, ".stapel/stapel.toml"),
        "reviewer",
        "reviewer = { provider = \"claude-code\", model = \"claude-opus-5-5[1m]\" }",
    );
    std::fs::write(dir.join(".stapel/stapel.toml"), text).unwrap();

    let (stdout, _) = run_init(dir);
    for rel in [AGENTS[2], AGENTS[3]] {
        assert!(
            stdout.lines().any(|l| l == format!("updated: {rel}")),
            "{stdout}"
        );
        assert_eq!(
            line_of(dir, rel, "model:").as_deref(),
            Some("model: \"claude-opus-5-5[1m]\""),
            "{rel}"
        );
        check_marker(dir, rel);
    }
    assert_eq!(stdout.matches("updated:").count(), 2, "{stdout}");
}

// AC-4, AC-5, D2-1: the refusals hold on `drift` and on `reviewer`, not only on `builder`.
#[test]
fn refusals_on_every_checked_role() {
    for role in ["drift", "reviewer"] {
        refused_binding(
            role,
            "{ provider = \"claude-code\", model = \"claude-sonnet-5-5\", permission_mode = \"bypassPermissions\" }",
            &format!(
                "stapel: [models] {role}: permission_mode bypassPermissions is not allowed: it turns off the permission dialog for every call the guard lets through"
            ),
        );
        refused_binding(
            role,
            "{ provider = \"claude-code\", model = \"claude-sonnet-5-5\", permission_mode = \"yolo\" }",
            &format!(
                "stapel: [models] {role}: permission_mode \"yolo\" is not one of default, acceptEdits, auto, dontAsk, plan, manual"
            ),
        );
        refused_binding(
            role,
            "{ provider = \"claude-code\", model = \"x#y\" }",
            &format!("stapel: [models] {role}: model \"x#y\" cannot be written to an agent file"),
        );
    }
}

// AC-10, D2-2, D2-3: a directory at the first or the last process path refuses and writes nothing.
#[test]
fn refuses_a_directory_at_any_process_path() {
    for rel in [SKILL, AGENTS[3]] {
        let repo = git_repo();
        let dir = repo.path();
        std::fs::create_dir_all(dir.join(rel)).unwrap();
        let before = snapshot(dir);
        stapel(dir)
            .args(["init", "--prefix", "ABC"])
            .assert()
            .code(1)
            .stderr(contains(format!(
                "stapel: {rel} is a directory; nothing was written"
            )));
        assert_eq!(snapshot(dir), before, "{rel}");
    }
}

// AC-11 (D3-4): with one of the two folders missing, the note is the last line, after `created:`.
#[test]
fn restart_note_for_one_missing_folder() {
    let note = "note: restart Claude Code so that it loads the new agents and skill";
    for (missing, created) in [(".claude/agents", AGENTS[0]), (".claude/skills", SKILL)] {
        let repo = git_repo();
        let dir = repo.path();
        stapel(dir)
            .args(["init", "--prefix", "ABC"])
            .assert()
            .success();
        std::fs::remove_dir_all(dir.join(missing)).unwrap();

        let out = stapel(dir).arg("init").assert().success();
        let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        assert_eq!(stdout.lines().last(), Some(note), "{missing}: {stdout}");
        let at = stdout
            .lines()
            .position(|l| l == format!("created: {created}"))
            .unwrap_or_else(|| panic!("{missing}: {stdout}"));
        assert!(at + 1 < stdout.lines().count(), "{missing}: {stdout}");
    }
}

// AC-7 (D3-5): the hash in the marker is the SHA-256 the test computes by hand.
#[test]
fn hash_computed_by_hand() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let want = read(dir, AGENTS[0]);
    let text = read(dir, AGENTS[0]);
    let marker = text
        .lines()
        .find(|l| l.starts_with("# stapel:"))
        .expect("marker")
        .to_string();
    let mut without = text.replacen(&format!("{marker}\n"), "", 1);
    without.push_str("Another hand-made line.\n");
    let mut hex = String::new();
    for b in Sha256::digest(without.as_bytes()) {
        hex.push_str(&format!("{b:02x}"));
    }
    let at = without.find("\n---\n").expect("frontmatter end") + 1;
    without.insert_str(at, &format!("# stapel: 0.0.1 sha256:{hex}\n"));
    std::fs::write(dir.join(AGENTS[0]), without).unwrap();

    let out = stapel(dir).arg("init").assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(
        stdout
            .lines()
            .any(|l| l == format!("updated: {}", AGENTS[0])),
        "{stdout}"
    );
    // STP-33 AC-7: the only warning is the one about the missing build commit.
    let warnings: Vec<&str> = stderr.lines().filter(|l| l.contains("warning")).collect();
    assert_eq!(warnings, vec!["warning: this stapel has no build commit, so .github/workflows/stapel-check.yml was not written; reinstall stapel from a clean checkout as docs/install.md says"], "{stderr}");
    assert_eq!(read(dir, AGENTS[0]), want);
}

// AC-9 (D3B-2): one unchanged newer file alone gives the newer warning and no `already set up`.
#[test]
fn newer_file_alone() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let text = read(dir, AGENTS[2]);
    let marker = text
        .lines()
        .find(|l| l.starts_with("# stapel:"))
        .expect("marker")
        .to_string();
    let mut without = text.replacen(&format!("{marker}\n"), "", 1);
    without.push_str("A hand-made extra line.\n");
    let mut hex = String::new();
    for b in Sha256::digest(without.as_bytes()) {
        hex.push_str(&format!("{b:02x}"));
    }
    let at = without.find("\n---\n").expect("frontmatter end") + 1;
    without.insert_str(at, &format!("# stapel: 999.0.0 sha256:{hex}\n"));
    std::fs::write(dir.join(AGENTS[2]), &without).unwrap();

    let out = stapel(dir).arg("init").assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    let own = env!("CARGO_PKG_VERSION");
    let warning = format!(
        "warning: {} was written by stapel 999.0.0, newer than this stapel {own}; kept",
        AGENTS[2]
    );
    assert!(stderr.lines().any(|l| l == warning), "{stderr}");
    assert!(!stdout.contains("already set up"), "{stdout}");
    assert_eq!(read(dir, AGENTS[2]), without);
}

// AC-9 (D3B-3): the version compares by numbers: 0.09.0 is newer than 0.1.x, though older as text.
#[test]
fn versions_compare_by_numbers() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let text = read(dir, AGENTS[1]);
    let marker = text
        .lines()
        .find(|l| l.starts_with("# stapel:"))
        .expect("marker")
        .to_string();
    let mut without = text.replacen(&format!("{marker}\n"), "", 1);
    without.push_str("A hand-made extra line.\n");
    let mut hex = String::new();
    for b in Sha256::digest(without.as_bytes()) {
        hex.push_str(&format!("{b:02x}"));
    }
    let at = without.find("\n---\n").expect("frontmatter end") + 1;
    without.insert_str(at, &format!("# stapel: 0.09.0 sha256:{hex}\n"));
    std::fs::write(dir.join(AGENTS[1]), &without).unwrap();

    let out = stapel(dir).arg("init").assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    let own = env!("CARGO_PKG_VERSION");
    let head = format!("warning: {} was written by stapel ", AGENTS[1]);
    let tail = format!(", newer than this stapel {own}; kept");
    assert!(
        stderr
            .lines()
            .any(|l| l.starts_with(&head) && l.ends_with(&tail)),
        "{stderr}"
    );
    assert!(!stdout.contains("updated:"), "{stdout}");
    assert_eq!(read(dir, AGENTS[1]), without);
}

// AC-8 (D3B-4): a version greater than the binary's with a hash that does not match gets the AC-8
// warning, not the newer one.
#[test]
fn newer_file_with_a_wrong_hash() {
    let repo = git_repo();
    let dir = repo.path();
    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let text = read(dir, AGENTS[3]);
    let marker = text
        .lines()
        .find(|l| l.starts_with("# stapel:"))
        .expect("marker")
        .to_string();
    let wrong = format!("# stapel: 999.0.0 sha256:{}", "0".repeat(64));
    let edited = text.replacen(&marker, &wrong, 1);
    std::fs::write(dir.join(AGENTS[3]), &edited).unwrap();

    let out = stapel(dir).arg("init").assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    let kept = format!(
        "warning: {} is not the file stapel wrote; kept. Delete it and run stapel init to take stapel's text",
        AGENTS[3]
    );
    assert!(stderr.lines().any(|l| l == kept), "{stderr}");
    assert!(!stderr.contains("newer than"), "{stderr}");
    assert!(!stdout.contains("already set up"), "{stdout}");
    assert_eq!(read(dir, AGENTS[3]), edited);
}

// AC-12 (D4-2): a foreign SessionStart command that contains the session command counts as installed.
#[test]
fn session_hook_inside_a_wrapper() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);

    let mut s = settings_json(dir);
    s["hooks"]["SessionStart"] = serde_json::json!([{
        "matcher": "startup",
        "hooks": [{ "type": "command", "command": "my-wrapper; stapel hook session-start" }]
    }]);
    let text = serde_json::to_string_pretty(&s).unwrap() + "\n";
    std::fs::write(dir.join(SETTINGS), &text).unwrap();

    let stdout = init_in(dir);
    assert!(!stdout.contains("session hook"), "{stdout}");
    assert!(!stdout.contains(".claude/settings.json"), "{stdout}");
    assert_eq!(read(dir, SETTINGS), text);
}

// AC-12 (D4-3): the session hook label is only for a run that changes nothing else in the file.
#[test]
fn session_hook_labels_with_other_changes() {
    let repo = git_repo();
    let dir = repo.path();
    let stdout = init_in(dir);
    assert!(
        stdout
            .lines()
            .any(|l| l == "created: .claude/settings.json"),
        "{stdout}"
    );

    // The bare PreToolUse line of an earlier version, and no SessionStart at all.
    let mut s = settings_json(dir);
    s["hooks"]["PreToolUse"][0]["hooks"][0]["command"] =
        serde_json::json!("stapel hook pre-tool-use");
    s["hooks"].as_object_mut().unwrap().remove("SessionStart");
    std::fs::write(
        dir.join(SETTINGS),
        serde_json::to_string_pretty(&s).unwrap(),
    )
    .unwrap();

    let stdout = init_in(dir);
    assert!(
        stdout
            .lines()
            .any(|l| l == "updated: .claude/settings.json (stapel hook line)"),
        "{stdout}"
    );
    assert!(!stdout.contains("session hook"), "{stdout}");
    let after = settings_json(dir);
    assert_eq!(
        after["hooks"]["SessionStart"][0]["hooks"][0]["command"],
        SESSION_LINE
    );
    assert_ne!(
        after["hooks"]["PreToolUse"][0]["hooks"][0]["command"],
        "stapel hook pre-tool-use"
    );
}

// AC-12 (D4-4, D4-6): a foreign entry in each of the four events stays in place; the local settings
// file is not touched.
#[test]
fn session_hook_keeps_every_event() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);

    let events = [
        "PreToolUse",
        "PostToolUse",
        "PostToolUseFailure",
        "SessionStart",
    ];
    let mut s = settings_json(dir);
    let mut foreign = Vec::new();
    for event in events {
        let entry = serde_json::json!({
            "matcher": "Bash",
            "hooks": [{ "type": "command", "command": format!("echo foreign {event}") }]
        });
        s["hooks"][event]
            .as_array_mut()
            .unwrap()
            .insert(0, entry.clone());
        foreign.push(entry);
    }
    // The stapel session entry is missing, so the run has one thing to add.
    s["hooks"]["SessionStart"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
    std::fs::write(
        dir.join(SETTINGS),
        serde_json::to_string_pretty(&s).unwrap(),
    )
    .unwrap();
    let local = b"{ \"permissions\": {\"allow\": [ \"Bash(ls)\" ]},\n  \"x\":1 }";
    std::fs::write(dir.join(".claude/settings.local.json"), local).unwrap();

    let stdout = init_in(dir);
    assert!(
        stdout
            .lines()
            .any(|l| l == "appended: .claude/settings.json (stapel session hook)"),
        "{stdout}"
    );
    let after = settings_json(dir);
    for (event, entry) in events.iter().zip(&foreign) {
        assert_eq!(&after["hooks"][event][0], entry, "{event}");
    }
    assert_eq!(after["hooks"]["PreToolUse"].as_array().unwrap().len(), 2);
    assert_eq!(after["hooks"]["PostToolUse"].as_array().unwrap().len(), 2);
    assert_eq!(
        after["hooks"]["PostToolUseFailure"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let session = after["hooks"]["SessionStart"].as_array().unwrap();
    assert_eq!(session.len(), 2, "{session:?}");
    assert_eq!(session[1]["hooks"][0]["command"], SESSION_LINE);
    assert_eq!(
        std::fs::read(dir.join(".claude/settings.local.json")).unwrap(),
        local
    );
}

// AC-14 (D4-7): the installed line hides a failing stapel: empty stdout and stderr, exit 0.
#[test]
fn session_hook_line_with_a_failing_stapel() {
    use std::os::unix::fs::PermissionsExt;

    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let line = settings_json(dir)["hooks"]["SessionStart"][0]["hooks"][0]["command"]
        .as_str()
        .expect("the installed session line")
        .to_string();

    let bin = tempfile::tempdir().unwrap();
    let fake = bin.path().join("stapel");
    std::fs::write(&fake, "#!/bin/sh\necho boom >&2\nexit 3\n").unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();

    let out = std::process::Command::new("/bin/sh")
        .args(["-c", &line])
        .env("PATH", bin.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{:?}", out.status);
    assert!(out.stdout.is_empty(), "{:?}", out.stdout);
    assert!(out.stderr.is_empty(), "{:?}", out.stderr);
}

// AC-17 (D5-5): the three read-only roles say they have no write access and run no builds.
#[test]
fn read_only_agents_say_so() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    for rel in [AGENTS[1], AGENTS[2], AGENTS[3]] {
        let flat = collapsed(&body_of(dir, rel));
        for phrase in ["no write access", "run no builds"] {
            assert!(flat.contains(phrase), "{rel}: missing {phrase:?}");
        }
    }
}

const ALLOW_RULES: [&str; 4] = [
    "Bash(stapel findings import:*)",
    "Bash(stapel findings triage:*)",
    "Bash(stapel ledger add --kind finding:*)",
    "Bash(stapel ledger add --kind catches:*)",
];

// AC-13: a fresh install writes the four allow rules in order; a second run adds none.
#[test]
fn installs_the_allow_rules() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);

    let s = settings_json(dir);
    let allow: Vec<&str> = s["permissions"]["allow"]
        .as_array()
        .expect("permissions.allow")
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(allow, ALLOW_RULES);

    let before = read(dir, SETTINGS);
    let stdout = init_in(dir);
    assert_eq!(read(dir, SETTINGS), before);
    assert!(
        stdout.lines().any(|l| l == "already set up: nothing changed"),
        "{stdout}"
    );
}

// AC-13: the rules go after the foreign ones, only the missing ones are added, the label is its own,
// and a decision record still asks.
#[test]
fn allow_rules_next_to_others() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);

    let mut s = settings_json(dir);
    s["permissions"] = serde_json::json!({
        "allow": ["Bash(ls:*)"],
        "deny": ["Bash(rm:*)"]
    });
    std::fs::write(
        dir.join(SETTINGS),
        serde_json::to_string_pretty(&s).unwrap(),
    )
    .unwrap();

    let stdout = init_in(dir);
    assert!(
        stdout
            .lines()
            .any(|l| l == "appended: .claude/settings.json (stapel allow rules)"),
        "{stdout}"
    );
    let after = settings_json(dir);
    let mut expected = vec!["Bash(ls:*)"];
    expected.extend(ALLOW_RULES);
    assert_eq!(after["permissions"]["allow"], serde_json::json!(expected));
    assert_eq!(after["permissions"]["deny"], serde_json::json!(["Bash(rm:*)"]));
    assert_eq!(after["hooks"], s["hooks"]);

    // One of the four present: only the other three are added.
    let mut s = after.clone();
    s["permissions"]["allow"] = serde_json::json!(["Bash(ls:*)", ALLOW_RULES[2]]);
    std::fs::write(
        dir.join(SETTINGS),
        serde_json::to_string_pretty(&s).unwrap(),
    )
    .unwrap();
    init_in(dir);
    assert_eq!(
        settings_json(dir)["permissions"]["allow"],
        serde_json::json!([
            "Bash(ls:*)",
            ALLOW_RULES[2],
            ALLOW_RULES[0],
            ALLOW_RULES[1],
            ALLOW_RULES[3]
        ])
    );

    // A decision record is not covered by any rule: the hook still asks.
    stapel(dir).args(["new", "First"]).assert().success();
    let (_, replaced) = common::ask(dir, "stapel ledger add --kind decision --note x ABC-1");
    assert!(replaced.contains("--grant"), "{replaced}");
}

// AC-13: permissions that is not an object, or allow that is not an array, refuses and writes nothing.
#[test]
fn refuses_bad_permissions() {
    for bad in [
        serde_json::json!({ "permissions": [] }),
        serde_json::json!({ "permissions": { "allow": "x" } }),
    ] {
        let repo = git_repo();
        let dir = repo.path();
        let start = serde_json::to_string_pretty(&bad).unwrap();
        std::fs::create_dir_all(dir.join(".claude")).unwrap();
        std::fs::write(dir.join(SETTINGS), &start).unwrap();

        stapel(dir)
            .args(["init", "--prefix", "ABC"])
            .assert()
            .code(1)
            .stderr(contains(
                "stapel: .claude/settings.json: the permissions.allow field must be an array",
            ));
        assert_eq!(read(dir, SETTINGS), start);
        assert!(!dir.join(".stapel").exists());
        for rel in std::iter::once(SKILL).chain(AGENTS) {
            assert!(!dir.join(rel).exists(), "{rel}");
        }
    }
}

// STP-23 AC-13 (R2-1): a null permissions.allow refuses with the same text, no panic, nothing written.
#[test]
fn refuses_a_null_allow() {
    let repo = git_repo();
    let dir = repo.path();
    let start = serde_json::to_string_pretty(&serde_json::json!({ "permissions": { "allow": null } }))
        .unwrap();
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
    std::fs::write(dir.join(SETTINGS), &start).unwrap();

    stapel(dir)
        .args(["init", "--prefix", "ABC"])
        .assert()
        .code(1)
        .stderr(contains(
            "stapel: .claude/settings.json: the permissions.allow field must be an array",
        ));
    assert_eq!(read(dir, SETTINGS), start);
    assert!(!dir.join(".stapel").exists());
    for rel in std::iter::once(SKILL).chain(AGENTS) {
        assert!(!dir.join(rel).exists(), "{rel}");
    }
}

// STP-23 AC-14: the drift body writes the stage step-drift; the skill names the kind order.
#[test]
fn drift_and_kind_order_texts() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);

    let drift = collapsed(&body_of(dir, ".claude/agents/stapel-drift.md"));
    assert!(drift.contains(r#""stage":"step-drift""#), "{drift:?}");
    assert!(drift.contains(r#""round":"step-<label>""#), "{drift:?}");
    assert!(!drift.contains(r#""stage":"drift""#), "{drift:?}");

    let skill = collapsed(&body_of(dir, SKILL));
    assert!(
        skill.contains(
            "Write stapel ledger add --kind <kind> first, so that the allow rules of stapel init match it."
        ),
        "{skill:?}"
    );
}

// STP-26 AC-12: this repository's config holds the four default `[roles]` rows.
#[test]
fn this_repository_has_the_roles_table() {
    let text = std::fs::read_to_string(repo_root().join(".stapel/stapel.toml")).unwrap();
    stapel_core::config::Config::parse(&text).unwrap();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let at = lines
        .iter()
        .position(|l| *l == "[roles]")
        .unwrap_or_else(|| panic!("no [roles] table: {text}"));
    for row in [
        "stapel-builder = \"builder\"",
        "stapel-drift = \"drift\"",
        "stapel-reviewer = \"reviewer\"",
        "stapel-spec-reviewer = \"reviewer\"",
    ] {
        assert!(lines[at..].contains(&row), "{row} missing");
    }
}

// STP-26 AC-13: the skill reads tokens recorded by the hooks and asks for no import.
#[test]
fn skill_text_names_the_token_hooks() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let flat = collapsed(&body_of(dir, SKILL));
    assert!(
        flat.contains(
            "8. **Measures after the close.** Read the measured tokens with stapel tokens KEY; the hooks record them."
        ),
        "missing the token hooks sentence"
    );
    assert!(!flat.contains("Import the measured tokens"));
}

// STP-27 AC-25: init writes the read-only agent stapel-depends and its [roles] row; this
// repository's agent file and roles row are the same.
#[test]
fn depends_agent_installed() {
    const DEPENDS: &str = ".claude/agents/stapel-depends.md";
    let repo = git_repo();
    let dir = repo.path();
    let out = init_in(dir);
    assert!(out.contains(&format!("created: {DEPENDS}")), "{out}");
    check_marker(dir, DEPENDS);
    let fm = frontmatter(&read(dir, DEPENDS));
    assert!(fm.contains(&"name: stapel-depends".to_string()), "{fm:?}");
    assert!(fm.contains(&"tools: Read, Grep, Glob".to_string()), "{fm:?}");
    let flat = collapsed(&body_of(dir, DEPENDS));
    for phrase in ["no write access", "run no builds"] {
        assert!(flat.contains(phrase), "missing {phrase:?}");
    }
    let row = "stapel-depends = \"depends\"";
    let lines: Vec<String> = read(dir, ".stapel/stapel.toml")
        .lines()
        .map(|l| l.trim().to_string())
        .collect();
    assert!(lines.contains(&row.to_string()), "no roles row in the starter file");
    let ours = std::fs::read_to_string(repo_root().join(".stapel/stapel.toml")).unwrap();
    assert!(ours.lines().any(|l| l.trim() == row), "no roles row here");
    let theirs = std::fs::read(repo_root().join(DEPENDS))
        .unwrap_or_else(|e| panic!("this repository has no {DEPENDS}: {e}"));
    assert!(theirs == std::fs::read(dir.join(DEPENDS)).unwrap(), "{DEPENDS} differs");
}

// STP-27 AC-25: the skill names worktrees, `stapel cargo`, the waits and the merge into main; the
// builder runs cargo through `stapel cargo`.
#[test]
fn skill_text_names_parallel_builds() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let flat = collapsed(&body_of(dir, SKILL));
    for phrase in [
        "`stapel new` makes a branch and a worktree for each ticket",
        "run `stapel next` after `EnterWorktree`",
        "run cargo only through `stapel cargo`",
        "the cargo lock waits with no limit",
        "start the agent `stapel-depends` and give it the pack and the round that command printed",
        "a stopped ticket waits",
        "merge the branch into main locally and remove the worktree",
    ] {
        assert!(flat.contains(phrase), "missing {phrase:?}");
    }
    let builder = collapsed(&body_of(dir, AGENTS[0]));
    assert!(builder.contains("Run cargo only through `stapel cargo`"), "{builder}");
}

// STP-27 AC-25 (D17-2 to D17-5, D31-2): the depends agent fields, the skill's wait and merge
// phrases, a `depends` model binding, and the label printed when init adds the missing row.
#[test]
fn depends_agent_fields() {
    const DEPENDS: &str = ".claude/agents/stapel-depends.md";
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let fm = frontmatter(&read(dir, DEPENDS));
    assert!(fm.contains(&"permissionMode: default".to_string()), "{fm:?}");
    let flat = collapsed(&body_of(dir, DEPENDS));
    for phrase in ["\"stage\":\"dependency\"", "\"role\":\"depends\"", "\"waits\":\"spec|code|merge\""] {
        assert!(flat.contains(phrase), "missing {phrase:?}");
    }
    let skill = collapsed(&body_of(dir, SKILL));
    for phrase in [
        "`stapel depends KEY`",
        "merge the base branch into the ticket branch",
        "combined review",
    ] {
        assert!(skill.contains(phrase), "missing {phrase:?}");
    }

    // W-4, E-5: the agent reads the pack; no dependency is one LOW record without `waits`.
    let agent_text = flat.clone();
    assert!(!agent_text.contains("No dependency is a valid answer"), "{agent_text}");
    for phrase in [
        "Read the pack of `stapel depends KEY`",
        "one LOW record with the claim `no dependency found` and no `waits`",
        "`waits` only to HIGH and MEDIUM",
    ] {
        assert!(agent_text.contains(phrase), "agent text misses {phrase:?}");
    }
    assert!(!agent_text.contains("\"severity\":\"HIGH|MEDIUM|LOW\",\"waits\""), "{agent_text}");
    for phrase in [
        "the agent reads the pack",
        "one LOW record with the claim `no dependency found` and no `waits`",
        "`waits` only to HIGH and MEDIUM",
    ] {
        assert!(skill.contains(phrase), "skill misses {phrase:?}");
    }
    // E-8: neither the skill nor CLAUDE.md keeps the second-worktree rule.
    assert!(!skill.contains("second git worktree"), "{skill}");
    let claude = collapsed(&std::fs::read_to_string(repo_root().join("CLAUDE.md")).unwrap());
    assert!(!claude.contains("second git worktree"), "CLAUDE.md keeps the old rule");

    let bound = repo_with_config(|t| {
        t.replace(
            "drift    = {",
            "depends = { provider = \"claude-code\", model = \"claude-sonnet-5-5\" }\ndrift    = {",
        )
    });
    let bdir = bound.path();
    assert!(read(bdir, ".stapel/stapel.toml").contains("depends = {"));
    stapel(bdir).arg("init").assert().success();
    assert!(bdir.join(DEPENDS).exists());

    let old = repo_with_config(|t| {
        t.lines()
            .filter(|l| l.trim() != "stapel-depends = \"depends\"")
            .map(|l| format!("{l}\n"))
            .collect()
    });
    let odir = old.path();
    stapel(odir)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("updated: .stapel/stapel.toml"));
    assert!(read(odir, ".stapel/stapel.toml").contains("stapel-depends = \"depends\""));
}

// STP-33 AC-11, STP-74 AC-10: the workflows of this repository are the files that `stapel init` writes for
// its `stapel.toml`; `docs/install.md` holds the install command.
#[test]
fn this_repository_has_the_workflow() {
    let root = repo_root();
    let repo = git_repo();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join(".stapel")).unwrap();
    std::fs::copy(
        root.join(".stapel/stapel.toml"),
        dir.join(".stapel/stapel.toml"),
    )
    .unwrap();
    // No build commit: the files of this repository depend on no commit. The first run writes all the
    // workflows (STP-78 AC-1).
    stapel(dir)
        .env_remove("STAPEL_TEST_BUILD_COMMIT")
        .arg("init")
        .assert()
        .success();
    for name in ["stapel-check.yml", "stapel-push.yml", "stapel-release.yml"] {
        let rel = format!(".github/workflows/{name}");
        let ours = std::fs::read(root.join(&rel))
            .unwrap_or_else(|e| panic!("this repository has no {rel}: {e}"));
        let fresh = std::fs::read(dir.join(&rel))
            .unwrap_or_else(|e| panic!("init wrote no {rel}: {e}"));
        assert!(ours == fresh, "{rel} differs from what init writes");
    }
    let install = std::fs::read_to_string(root.join("docs/install.md")).unwrap();
    for want in ["STAPEL_BUILD_COMMIT=", "git rev-parse HEAD", "git status --porcelain"] {
        assert!(install.contains(want), "docs/install.md lacks {want}");
    }
}

/// STP-36 AC-13: the skill and the starter `stapel.toml` name the dialog level, the worktree setup,
/// the provisional sections and the `open:` lines.
#[test]
fn names_dialogs_and_setup() {
    let repo = git_repo();
    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let skill = read(repo.path(), SKILL);
    for want in [
        "dialogs = \"close\"",
        "[worktree] setup",
        "provisional",
        "open:",
        "EnterWorktree",
        ".gitignore",
    ] {
        assert!(skill.contains(want), "the skill lacks {want}");
    }
    assert!(
        !skill.contains("are confirmed by one ok before their build"),
        "the skill keeps the old fix step text"
    );
    assert!(
        !skill.contains("continue the named or the only one"),
        "the skill keeps the self-contradicting open-ticket sentence"
    );
    let flat = skill.split_whitespace().collect::<Vec<_>>().join(" ");
    for want in [
        "continue the only open ticket",
        "with several, ask the person which one",
    ] {
        assert!(flat.contains(want), "the skill lacks {want}");
    }
    let starter = read(repo.path(), ".stapel/stapel.toml");
    for want in ["# [worktree]", "# setup = "] {
        assert!(
            starter.lines().any(|l| l.starts_with(want)),
            "the starter lacks {want}"
        );
    }
    // The `[process]` table is the commented example or, since STP-75, a live table.
    assert!(
        starter.lines().any(|l| l == "[process]" || l.starts_with("# [process]")),
        "the starter lacks [process]"
    );
}

// STP-75 AC-20: a new `stapel.toml` has `[process]` with `dialogs = "spec"` and a comment that names
// the levels; an existing file keeps its level, with `close` or with no `[process]` table.
#[test]
fn starter_has_the_spec_level() {
    let fresh = git_repo();
    stapel(fresh.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let text = read(fresh.path(), ".stapel/stapel.toml");
    let config = stapel_core::config::Config::parse(&text).unwrap();
    assert_eq!(config.process.map(|p| p.dialogs), Some("spec".to_string()), "{text}");
    assert_eq!(text.matches("\n[process]\n").count(), 1, "{text}");
    let table: Vec<&str> = text
        .lines()
        .skip_while(|l| *l != "[process]")
        .take_while(|l| !l.trim().is_empty() && !l.starts_with("# [worktree]"))
        .collect();
    assert!(
        table.iter().any(|l| l.starts_with("dialogs = \"spec\"")),
        "{table:?}"
    );
    // The comment is a trailing one: `init.rs` strips the `# ` of every comment line after `# [check]`.
    let comment = table
        .iter()
        .filter_map(|l| l.split_once('#').map(|(_, c)| c))
        .collect::<Vec<_>>()
        .join(" ");
    for word in ["spec", "close", "all"] {
        assert!(comment.contains(word), "the comment of [process] lacks {word}: {comment:?}");
    }
    assert!(
        text.lines().any(|l| l.starts_with("# [worktree]")),
        "[worktree] is no longer a comment: {text}"
    );

    // An existing file keeps its level: `close`, and no `[process]` table (the level `all`).
    for level in [Some("close"), None] {
        let repo = repo_with_config(|t| common::replace_process_table(&t, level));
        let before = read(repo.path(), ".stapel/stapel.toml");
        assert_eq!(before.contains("\n[process]\n"), level.is_some(), "{before}");
        stapel(repo.path()).arg("init").assert().success();
        let after = read(repo.path(), ".stapel/stapel.toml");
        assert_eq!(after, before, "init changed the existing file");
        let config = stapel_core::config::Config::parse(&after).unwrap();
        assert_eq!(
            config.process.map(|p| p.dialogs).unwrap_or_else(|| "all".to_string()),
            level.unwrap_or("all")
        );
    }
}

// STP-75 AC-21: the `stapel.toml` of this repository has the level `spec`.
#[test]
fn this_repository_has_the_spec_level() {
    let text = std::fs::read_to_string(repo_root().join(".stapel/stapel.toml")).unwrap();
    let config = stapel_core::config::Config::parse(&text).unwrap();
    assert_eq!(config.process.map(|p| p.dialogs), Some("spec".to_string()));
}

// STP-75 AC-22: the skill names the level `spec`, the Contract, the criteria review, the close with no
// dialog, `report.md`, the one dialog of at most four questions and the assumptions of the agent; the
// sentences of the levels `all` and `close` are marked as theirs.
#[test]
fn skill_names_the_spec_level() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let flat = collapsed(&body_of(dir, SKILL));
    for phrase in [
        "`criteria-review`: run `stapel review start KEY --stage criteria`",
        "give the pack to `stapel-spec-reviewer`",
        "A HIGH or MEDIUM record waits for the person (`ask-human`)",
        "one dialog of at most four questions before the spec",
        "a dated `Assumption (agent)` or `Decision (agent)` line in Decisions that the page shows",
        "At the level `spec` there is one `stapel ok KEY`, after the spec review.",
        "The Contract is the promise, the non-goals, the risk tags and the `### Spec delta`.",
        "a change of the Contract or a removed criterion stops the build until `stapel ok KEY`",
        "At the levels `all` and `close`, after the Frame is confirmed the orchestrator asks no question in the chat,",
        "At the levels `all` and `close`, stapel ok runs at three points",
        "At the levels `all` and `close`, stapel ok and stapel close run only as one plain command whose permission dialog the person answers.",
        "At the level `spec` the close runs with no dialog",
        "The close writes `report.md`; commit it with the close and name its path in the chat.",
    ] {
        assert!(flat.contains(phrase), "the skill lacks {phrase:?}");
    }
    assert!(
        !flat.contains(" After the Frame is confirmed the orchestrator asks no question in the chat,"),
        "the rule 2 sentence of the level all is not marked as theirs"
    );
}

/// STP-75 AC-22: the skill gives the labels of the required Contract parts and says that the close with no
// dialog needs `close` as the next action.
#[test]
fn skill_names_the_labels() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let flat = collapsed(&body_of(dir, SKILL));
    for phrase in [
        "starts a line with its label: `**Risk tags`, `**Non-goals` and `**Promise`",
        "`**Not promised`",
        "only when `stapel next` names `close`",
        "otherwise the dialog names the findings or the work left",
    ] {
        assert!(flat.contains(phrase), "the skill lacks {phrase:?}");
    }
}

/// STP-75 AC-22: the skill says that a clean code review is one LOW record, and when a next round is due.
#[test]
fn skill_names_the_clean_round() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let flat = collapsed(&body_of(dir, SKILL));
    for phrase in [
        "a clean review is imported as one LOW record with the claim `no finding`",
        "at the level `spec` a pack alone is no review",
        "before each next round, add a fix step to the Plan for each finding with the fate patch",
        "At the level `spec` `stapel next` names a next round while a HIGH or MEDIUM finding with the fate `patch`, of a merge round too, has no later whole round",
    ] {
        assert!(flat.contains(phrase), "the skill lacks {phrase:?}");
    }
}

// STP-37 AC-18: the starter names `[check] project` with `{files}`; the skill names the history
/// line, the round numbers and the ledger records of the close.
#[test]
fn starter_names_project_and_history() {
    let repo = git_repo();
    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let starter = read(repo.path(), ".stapel/stapel.toml");
    assert!(
        starter
            .lines()
            .any(|l| l.starts_with('#') && l.contains("project = ") && l.contains("{files}")),
        "the starter lacks a commented project key with {{files}}"
    );
    let skill = read(repo.path(), SKILL);
    let flat = skill.split_whitespace().collect::<Vec<_>>().join(" ");
    for want in [
        "history: <reason>",
        "--round 3",
        "stapel close appends",
        "`catches`",
        "`finding`",
    ] {
        assert!(flat.contains(want), "the skill lacks {want}");
    }
}

/// STP-38 AC-12: the skill names the generated block, the merge request text and the rule counts.
#[test]
fn names_the_records() {
    let repo = git_repo();
    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let skill = read(repo.path(), SKILL);
    let flat = skill.split_whitespace().collect::<Vec<_>>().join(" ");
    for want in [
        "stapel writes the generated block of the Review section",
        "name the path of merge-request.md at the close and commit it",
        "run stapel ledger rules",
    ] {
        assert!(flat.contains(want), "the skill lacks {want}");
    }
}

// STP-43 AC-6: the finding template of the reviewer body holds the role of the agent that carries it.
#[test]
fn reviewer_role_in_the_finding_template() {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let reviewer = body_of(dir, AGENTS[2]);
    let external = body_of(dir, AGENTS[4]);
    assert!(reviewer.contains("\"role\":\"reviewer\""), "{reviewer}");
    assert!(!reviewer.contains("@ROLE@"), "{reviewer}");
    assert!(external.contains("\"role\":\"external\""), "{external}");
    assert!(!external.contains("\"role\":\"reviewer\""), "{external}");
    assert!(!external.contains("@ROLE@"), "{external}");
    assert_eq!(reviewer.replace("\"role\":\"reviewer\"", "\"role\":\"external\""), external);
}

// STP-42 AC-5: the external reviewer agent has the reviewer's body and the model of `external`; the
// starter binds `external` to Opus and maps the agent type; without `[roles]` its records get `external`.
#[test]
fn external_reviewer_agent() {
    let repo = common::repo_with_ticket();
    let dir = repo.path();
    let rel = ".claude/agents/stapel-external-reviewer.md";
    let fm = frontmatter(&read(dir, rel));
    assert_eq!(fm[1], "name: stapel-external-reviewer", "{fm:?}");
    assert!(fm.contains(&"tools: Read, Grep, Glob".to_string()), "{fm:?}");
    assert!(fm.contains(&"model: \"claude-opus-5-5\"".to_string()), "{fm:?}");
    assert_eq!(
        body_of(dir, rel),
        body_of(dir, AGENTS[2]).replace("\"role\":\"reviewer\"", "\"role\":\"external\"")
    );

    let text = read(dir, ".stapel/stapel.toml");
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.contains(&"stapel-external-reviewer = \"external\""), "{text}");
    let bound = lines.iter().find(|l| l.starts_with("external")).expect("external binding");
    assert!(bound.contains("model = \"claude-opus-5-5\""), "{bound}");

    let (head, tail) = text.split_once("[roles]\n").expect("a [roles] table");
    let rest = tail.split_once("\n\n").map_or("", |(_, r)| r);
    std::fs::write(dir.join(".stapel/stapel.toml"), format!("{head}\n{rest}")).unwrap();
    let transcript = dir.join("sub.jsonl");
    std::fs::write(
        &transcript,
        "{\"type\":\"user\",\"timestamp\":\"2026-01-01T11:00:00.000Z\",\"sessionId\":\"s-hook\",\"agentId\":\"agent-hook\",\"isSidechain\":true}\n\
         {\"type\":\"assistant\",\"timestamp\":\"2026-01-01T11:00:05.000Z\",\"sessionId\":\"s-hook\",\"agentId\":\"agent-hook\",\"isSidechain\":true,\"message\":{\"id\":\"m1\",\"model\":\"claude-opus-5-5\",\"usage\":{\"input_tokens\":1,\"output_tokens\":2,\"cache_read_input_tokens\":3,\"cache_creation_input_tokens\":4},\"stop_reason\":\"end_turn\"}}\n",
    )
    .unwrap();
    let input = serde_json::json!({
        "hook_event_name": "SubagentStop",
        "session_id": "s-hook",
        "cwd": dir,
        "agent_type": "stapel-external-reviewer",
        "agent_transcript_path": transcript,
    });
    stapel(dir)
        .args(["hook", "subagent-stop"])
        .write_stdin(input.to_string())
        .assert()
        .success();
    let records = read(dir, ".stapel/tickets/ABC-1/tokens.jsonl");
    let record: serde_json::Value =
        serde_json::from_str(records.lines().next().expect("a record")).unwrap();
    assert_eq!(record["role"], "external", "{record}");
}

/// STP-43 AC-7: an agent role bound to another provider refuses, in the order of the roles, before
/// its mode and model; `author` is not checked.
#[test]
fn refuses_a_foreign_provider() {
    for role in ["external", "builder"] {
        refused_binding(
            role,
            "{ provider = \"anthropic-api\", model = \"claude-opus-5-5\" }",
            &format!(
                "stapel: [models] {role}: provider \"anthropic-api\" is not claude-code: an agent role runs as a Claude Code agent; set provider = \"claude-code\""
            ),
        );
    }
    refused_binding(
        "reviewer",
        "{ provider = \"anthropic-api\", model = \"claude-opus-5-5\", permission_mode = \"yolo\" }",
        "stapel: [models] reviewer: provider \"anthropic-api\" is not claude-code",
    );
    let repo = repo_with_config(|t| {
        replace_line(
            t,
            "author",
            "author = { provider = \"anthropic-api\", model = \"claude-opus-5-5\" }",
        )
    });
    stapel(repo.path()).arg("init").assert().success();
}

/// STP-43 AC-7: with two foreign agent roles the first of the list is named; `drift` and `depends`
/// alone are refused.
#[test]
fn first_foreign_role_is_named() {
    let foreign = "{ provider = \"anthropic-api\", model = \"claude-opus-5-5\" }";
    let run = |roles: &[&str]| -> String {
        let repo = repo_with_config(|t| {
            roles.iter().fold(t, |t, role| {
                if *role == "depends" {
                    // the starter has no `depends` line: add one after `cheap`
                    replace_line(
                        t,
                        "cheap",
                        &format!(
                            "cheap = {{ provider = \"claude-code\", model = \"claude-haiku-4-5\" }}\n{role} = {foreign}"
                        ),
                    )
                } else {
                    replace_line(t, role, &format!("{role} = {foreign}"))
                }
            })
        });
        let dir = repo.path();
        let before = snapshot(dir);
        let out = stapel(dir).arg("init").assert().code(1);
        assert_eq!(snapshot(dir), before, "{roles:?}");
        String::from_utf8_lossy(&out.get_output().stderr).to_string()
    };
    let both = run(&["external", "builder"]);
    assert!(both.contains("[models] builder: provider"), "{both}");
    assert!(!both.contains("[models] external:"), "{both}");
    for role in ["drift", "depends"] {
        let text = run(&[role]);
        assert!(
            text.contains(&format!(
                "stapel: [models] {role}: provider \"anthropic-api\" is not claude-code"
            )),
            "{text}"
        );
    }
}

/// STP-43 AC-8: the starter binds `external` to Claude Code.
#[test]
fn starter_binds_claude_code() {
    let repo = git_repo();
    stapel(repo.path())
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success();
    let starter = read(repo.path(), ".stapel/stapel.toml");
    let line = starter
        .lines()
        .find(|l| l.starts_with("external"))
        .expect("an external line");
    assert!(line.contains("provider = \"claude-code\""), "{line}");
    assert!(line.contains("model = \"claude-opus-5-5\""), "{line}");
}

// STP-73 AC-9: the marks data file of this repository is the file that `stapel init` writes.
#[test]
fn this_repository_has_the_marks_data() {
    let rel = ".stapel/config/test-marks/cargo.toml";
    let repo = git_repo();
    stapel(repo.path()).args(["init", "--prefix", "ABC"]).assert().success();
    let ours = std::fs::read(repo_root().join(rel)).unwrap();
    let fresh = std::fs::read(repo.path().join(rel)).unwrap();
    assert!(ours == fresh, "{rel} differs from what init writes");
}

// AC-14: each ledger bullet of the skill is whole: its continuation line follows it, before the next bullet.
#[test]
fn ledger_bullets_are_whole() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let body = body_of(dir, SKILL);
    let lines: Vec<&str> = body.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("- Collect the findings of several reviews"))
        .expect("the Collect bullet");
    assert!(
        lines[at + 1].starts_with("  Write stapel ledger add --kind <kind> first"),
        "after the Collect bullet: {:?}",
        lines[at + 1]
    );
    assert!(
        lines[at + 2].starts_with("- Ask the person for a decision"),
        "after the continuation line: {:?}",
        lines[at + 2]
    );
}

// STP-79 AC-20: the skill and the agent `stapel-depends` name the kinds, the steps, the warning, the record
// without an agent and the queue; the installed files of this repository hold the same sentences.
#[test]
fn texts_name_the_kinds_and_steps() {
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let depends = ".claude/agents/stapel-depends.md";
    let skill = collapsed(&body_of(dir, SKILL));
    let agent = collapsed(&body_of(dir, depends));
    let description = read(dir, depends);
    let installed_skill = collapsed(&body_of(&repo_root().to_path_buf(), SKILL));
    let installed_agent = collapsed(&body_of(&repo_root().to_path_buf(), depends));

    for (name, text) in [("skill", &skill), ("installed skill", &installed_skill)] {
        for phrase in [
            "`spec` waits until the Spec of the earlier ticket is confirmed",
            "`code` waits until its close is merged into the branch",
            "only warn",
            "`merge-main`",
            "`stapel depends` records `no dependency found` itself",
            "only the named steps stop",
            "without `steps` the whole ticket stops",
            "waiting for stapel check:",
            "run the check in the background",
        ] {
            assert!(text.contains(phrase), "{name} lacks {phrase:?}");
        }
        assert!(
            !text.contains("`spec` or `merge` stops the later ticket"),
            "{name} still says that merge stops the later ticket"
        );
    }
    for (name, text) in [("agent", &agent), ("installed agent", &installed_agent)] {
        for phrase in [
            "`code` for a step that needs the merged code",
            "`merge` only for a conflict of text",
            "\"waits\":\"spec|code|merge\"",
            "[\"5\",\"5a\"]",
            "each later step that needs a stopped step",
            "leave `steps` out when the whole ticket depends",
        ] {
            assert!(text.contains(phrase), "{name} lacks {phrase:?}");
        }
    }
    assert!(
        description.contains("kind spec, code or merge"),
        "the description of the agent names no three kinds"
    );
}

// STP-80 AC-30: the skill says that a shell write is judged as the Write tool, names `stapel trust`, says
// that a review counts only when a reviewer agent read the pack, and asks for the ticket key in the question
// of a ledger decision; the installed files of this repository say the same.
#[test]
fn texts_name_trust_and_seen_reviews() {
    const SENTENCES: [&str; 4] = [
        "A shell write (a redirection, or a file argument of tee, cp, mv, ln, install, rm, unlink, rmdir, truncate, touch, dd, sed -i and perl -i) is judged as the Write tool for the same path; where that tool asks the person, the shell write is denied.",
        "In a clone whose `.stapel/stapel.toml` holds commands, the person runs `stapel trust` in a permission dialog; until then `stapel` starts none of them in an agent's shell, and changed commands ask again.",
        "A review counts for a close with no dialog only when a reviewer agent read the pack of that review.",
        "Name the ticket key in the question of a ledger decision, and do not start its label with a declining word.",
    ];
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let asset = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/skill.md"),
    )
    .unwrap();
    for (name, flat) in [
        ("init", collapsed(&body_of(dir, SKILL))),
        ("repository", collapsed(&body_of(repo_root(), SKILL))),
        ("asset", collapsed(&asset)),
    ] {
        for sentence in SENTENCES {
            assert!(flat.contains(sentence), "{name}: missing {sentence:?}");
        }
    }
}

// STP-83 AC-26: the skill, the builder and the reviewer cover Refactor steps.
#[test]
fn refactor_texts() {
    const SKILL_SENTENCES: [&str; 4] = [
        "A ticket whose Frame has the line `**Kind:** refactor` is a refactor ticket.",
        "A step of a refactor ticket whose text starts with `Refactor:` after its label is built by commits `<KEY> step <n> refactor: <short>`, with no RED and no GREEN.",
        "The text of a Refactor step names a criterion and an existing test.",
        "Steps that move test helpers come before a RED.",
    ];
    const BUILDER_SENTENCES: [&str; 3] = [
        "For a step whose brief header has the line `kind: refactor`, make one or more Refactor commits `<KEY> step <STEP> refactor: <short>`, with no RED and no GREEN.",
        "Run the step's tests before the first Refactor commit and after the last one.",
        "A commit that changes or removes an old test, a test helper or a test data file has a line `history: <reason>`.",
    ];
    const REVIEWER_SENTENCES: [&str; 1] = [
        "Judge each entry of `## Changed old tests` in pack.md: does the changed test still mean the same?",
    ];
    let repo = git_repo();
    let dir = repo.path();
    init_in(dir);
    let asset = |rel: &str| {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(rel))
            .unwrap()
    };
    let cases: [(&[&str], &str, &str); 3] = [
        (&SKILL_SENTENCES, SKILL, "skill.md"),
        (&BUILDER_SENTENCES, AGENTS[0], "agents/builder.md"),
        (&REVIEWER_SENTENCES, AGENTS[2], "agents/reviewer.md"),
    ];
    for (sentences, rel, source) in cases {
        for (name, flat) in [
            ("init", collapsed(&body_of(dir, rel))),
            ("repository", collapsed(&body_of(repo_root(), rel))),
            ("asset", collapsed(&asset(source))),
        ] {
            for sentence in sentences {
                assert!(flat.contains(sentence), "{rel} {name}: missing {sentence:?}");
            }
        }
    }
}
