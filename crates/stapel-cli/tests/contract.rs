//! STP-75: the contract of a ticket at the level `spec`.

mod common;

use common::{repo_with_ticket, set_section, stapel};
use std::path::Path;

const FRAME: &str = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                     **Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                     **Promise (closed list).** One item.\n\n**Size.** Small.";

const SPEC: &str = "| № | Criterion | Test |\n|---|---|---|\n\
                    | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |";

/// A ticket at the level `spec` with a Description section, every section confirmed once and the
/// Plan `plan`.
fn spec_ticket(plan: &str) -> tempfile::TempDir {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let toml = dir.join(".stapel/stapel.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let entry = "[[sections]]\nid = \"spec\"";
    assert!(text.contains(entry), "no spec section in: {text}");
    let mut text = text.replacen(
        entry,
        &format!(
            "[[sections]]\nid = \"description\"\ntitle = \"Description\"\nowner = \"product\"\n\n{entry}"
        ),
        1,
    );
    text = text.replacen("[\"spec\", \"design\"", "[\"description\", \"spec\", \"design\"", 1);
    text.push_str("\n[process]\ndialogs = \"spec\"\n");
    std::fs::write(&toml, text).unwrap();
    set_section(dir, "ABC-1", "Description", FRAME);
    set_section(dir, "ABC-1", "Spec", SPEC);
    set_section(dir, "ABC-1", "Plan", plan);
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    repo
}

/// Whether the guard allows a Write of `src/x.rs`.
fn write_allowed(dir: &Path) -> bool {
    let payload = serde_json::json!({
        "session_id": "test",
        "hook_event_name": "PreToolUse",
        "cwd": dir,
        "tool_name": "Write",
        "tool_input": { "file_path": dir.join("src/x.rs"), "content": "x" },
    });
    let out = stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .output()
        .unwrap();
    out.status.code() == Some(0)
}

/// The lines of `stapel status` that start with `waiting for:` or `build:`.
fn status_lines(dir: &Path) -> Vec<String> {
    let out = stapel(dir).arg("status").output().unwrap();
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .filter(|l| l.starts_with("waiting for:") || l.starts_with("build:"))
        .map(str::to_string)
        .collect()
}

// AC-3
#[test]
fn permit_holds() {
    for plan in [
        "Route: full, auto.\n\n1. One (AC-1).",
        "Route: light, auto.\n\n1. One (AC-1).",
    ] {
        let edits: [(&str, String); 5] = [
            ("Spec", SPEC.replace("does it.", "does it, changed.")),
            ("Design", "The design, changed.".to_string()),
            ("Proof", "The proof, changed.".to_string()),
            ("Plan", format!("{plan}\n2. Two (AC-1).")),
            ("Description", FRAME.replace("Small.", "Large.")),
        ];
        for (title, body) in edits {
            let repo = spec_ticket(plan);
            let dir = repo.path();
            assert!(write_allowed(dir), "{title}: fresh ticket, write allowed");
            set_section(dir, "ABC-1", title, &body);
            assert!(write_allowed(dir), "{plan} / {title}: write allowed");
            assert_eq!(
                status_lines(dir),
                ["waiting for: none", "build: allowed (contract of ABC-1)"],
                "{plan} / {title}"
            );
        }
    }
}

/// The text of `stapel next`.
fn next_text(dir: &Path) -> String {
    let out = stapel(dir).arg("next").assert().code(0).get_output().stdout.clone();
    String::from_utf8(out).unwrap()
}

/// The one action line of `stapel next`.
fn action_line(text: &str) -> String {
    let lines: Vec<&str> = text.lines().filter(|l| l.starts_with("next: ")).collect();
    assert_eq!(lines.len(), 1, "one action line in: {text}");
    lines[0].to_string()
}

/// Commits everything with `subject`; `files` are written first.
fn commit(dir: &Path, files: &[(&str, &str)], subject: &str) {
    for (rel, text) in files {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    common::git_in(dir, &["add", "-A"]);
    common::git_in(dir, &["commit", "-q", "--allow-empty", "-m", subject]);
}

/// `spec_ticket` with step 1 built: an initial commit, a RED and a GREEN.
fn built_ticket(plan: &str) -> tempfile::TempDir {
    let repo = spec_ticket(plan);
    let dir = repo.path();
    commit(dir, &[], "initial");
    commit(
        dir,
        &[("crates/tiny/tests/t1.rs", "#[test]\nfn t() {\n    assert!(true);\n}\n")],
        "ABC-1 step 1 RED: test",
    );
    commit(dir, &[("crates/tiny/src/lib.rs", "// one\n")], "ABC-1 step 1 GREEN: code");
    repo
}

// AC-4
#[test]
fn next_goes_on() {
    let full = "Route: full, auto.\n\n1. One (AC-1).";
    let light = "Route: light, auto.\n\n1. One (AC-1).";
    for plan in [full, light] {
        let two = format!("{plan}\n2. Two (AC-1).");
        let repo = built_ticket(plan);
        let dir = repo.path();

        // A changed Plan in the build.
        set_section(dir, "ABC-1", "Plan", &two);
        let text = next_text(dir);
        assert_eq!(
            action_line(&text),
            "next: build-step step 2 — stapel brief ABC-1 2",
            "{plan}: {text}"
        );
        assert!(!text.contains("provisional:"), "{plan}: {text}");

        // At write-summary.
        set_section(dir, "ABC-1", "Review", "Reviewed: nothing.");
        commit(dir, &[], "the plan and the review");
        commit(
            dir,
            &[("crates/tiny/tests/t2.rs", "#[test]\nfn t() {\n    assert!(true);\n}\n")],
            "ABC-1 step 2 RED: test",
        );
        commit(dir, &[("crates/tiny/src/lib.rs", "// two\n")], "ABC-1 step 2 GREEN: code");
        let text = next_text(dir);
        assert!(
            action_line(&text).starts_with("next: write-summary"),
            "{plan}: {text}"
        );
        assert!(!text.contains("provisional:"), "{plan}: {text}");

        // At close.
        set_section(dir, "ABC-1", "Summary", "Done.");
        commit(dir, &[], "the summary");
        let text = next_text(dir);
        assert!(action_line(&text).starts_with("next: close"), "{plan}: {text}");
        assert!(!text.contains("provisional:"), "{plan}: {text}");
    }
}

// AC-5
#[test]
fn change_stops_the_build() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    let cases: [(&str, String, &str); 5] = [
        (
            "a promise item added",
            FRAME.replace("One item.", "One item. Another item."),
            "contract: promise changed since confirmed",
        ),
        (
            "a risk tag removed",
            FRAME.replace("`guard`.", "None."),
            "contract: risk tags changed since confirmed",
        ),
        (
            "a non-goal removed",
            FRAME.replace("**Non-goals.** None.", "**Non-goals.**"),
            "contract: non-goals changed since confirmed",
        ),
        (
            "the promise missing",
            FRAME.replace("**Promise (closed list).** One item.\n\n", ""),
            "contract: promise missing",
        ),
        (
            "the promise twice",
            format!("{FRAME}\n\n**Promise (closed list).** Again."),
            "contract: promise stands twice",
        ),
    ];
    for (name, body, fact) in cases {
        let repo = spec_ticket(plan);
        let dir = repo.path();
        set_section(dir, "ABC-1", "Description", &body);
        assert!(!write_allowed(dir), "{name}: write denied");
        let text = next_text(dir);
        let action = action_line(&text);
        assert!(
            action.starts_with("next: write-page") || action.starts_with("next: confirm"),
            "{name}: {text}"
        );
        let lines: Vec<&str> = text.lines().collect();
        let at = lines
            .iter()
            .position(|l| *l == format!("blocked: {fact}"))
            .unwrap_or_else(|| panic!("{name}: no fact {fact} in: {text}"));
        let stale = lines
            .iter()
            .rposition(|l| l.contains("confirmation is stale"))
            .unwrap_or_else(|| panic!("{name}: no confirmation fact in: {text}"));
        assert!(stale < at, "{name}: contract fact after the confirmation facts: {text}");
        // The ok after the change frees the build, for a part that is there once.
        if !name.starts_with("the promise") {
            stapel(dir).args(["ok", "description"]).assert().success();
            assert!(write_allowed(dir), "{name}: write allowed after the ok");
            let text = next_text(dir);
            let action = action_line(&text);
            assert!(
                !action.starts_with("next: write-page") && !action.starts_with("next: confirm"),
                "{name}: {text}"
            );
            assert!(!text.contains("contract:"), "{name}: {text}");
        }
    }
}

// AC-7
#[test]
fn other_levels_as_before() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    let light = "Route: light, auto.\n\n1. One (AC-1).";

    /// Sets the level of the ticket in `dir`: `None` removes the `[process]` table.
    fn set_level(dir: &Path, level: Option<&str>) {
        let toml = dir.join(".stapel/stapel.toml");
        let text = std::fs::read_to_string(&toml).unwrap();
        let from = "\n[process]\ndialogs = \"spec\"\n";
        assert!(text.contains(from), "no level in: {text}");
        let to = level.map_or(String::new(), |l| format!("\n[process]\ndialogs = \"{l}\"\n"));
        std::fs::write(&toml, text.replacen(from, &to, 1)).unwrap();
    }

    /// Changes `state.json` of ABC-1 through `edit`.
    fn edit_state(dir: &Path, edit: &dyn Fn(&mut Vec<serde_json::Value>)) {
        let path = dir.join(".stapel/tickets/ABC-1/state.json");
        let mut state: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        edit(state["confirmations"].as_array_mut().unwrap());
        std::fs::write(&path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
    }

    /// The guard's answer, the text of `stapel next` without its times, and the status lines.
    fn seen(dir: &Path) -> (bool, String, Vec<String>) {
        let out = stapel(dir).arg("next").assert().code(0).get_output().stdout.clone();
        let text: Vec<String> = String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| l.split(" at 20").next().unwrap().to_string())
            .collect();
        (write_allowed(dir), text.join("\n"), status_lines(dir))
    }

    /// The exit code and the text of `stapel close`, with the folder name masked.
    fn closed(dir: &Path) -> (Option<i32>, String) {
        let out = stapel(dir)
            .args(["close", "ABC-1", "--reason", "done"])
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.code(), text.replace(&dir.display().to_string(), "<dir>"))
    }

    // The levels `all` and absent: the Plan and the Contract change, the build waits as before.
    let two = format!("{plan}\n2. Two (AC-1).");
    for level in [Some("all"), None] {
        let repo = spec_ticket(plan);
        let dir = repo.path();
        set_level(dir, level);
        set_section(dir, "ABC-1", "Plan", &two);
        set_section(dir, "ABC-1", "Description", &FRAME.replace("One item.", "Two items."));
        let (allowed, text, status) = seen(dir);
        assert!(!allowed, "{level:?}: write denied");
        assert!(action_line(&text).starts_with("next: write-page"), "{level:?}: {text}");
        assert!(!text.contains("contract:"), "{level:?}: {text}");
        assert!(
            status.iter().all(|l| !l.contains("contract of")),
            "{level:?}: {status:?}"
        );
    }

    // The level `close` with a light Plan: the Plan change is provisional, as before.
    let repo = spec_ticket(light);
    let dir = repo.path();
    set_level(dir, Some("close"));
    set_section(dir, "ABC-1", "Plan", &format!("{light}\n2. Two (AC-1)."));
    let (_, text, status) = seen(dir);
    assert!(action_line(&text).starts_with("next: build-step"), "close: {text}");
    assert!(text.contains("provisional:"), "close: {text}");
    assert!(!text.contains("contract:"), "close: {text}");
    assert!(
        status.iter().all(|l| !l.contains("contract of")),
        "close: {status:?}"
    );

    // The level `spec` with a section that has no usable confirmation: as at the level `all`.
    type Break = (&'static str, fn(&Path));
    let breaks: [Break; 6] = [
        ("no confirmation", |d| edit_state(d, &|c| c.clear())),
        ("one unconfirmed section", |d| {
            edit_state(d, &|c| c.retain(|x| x["section"] != "design"));
        }),
        ("a confirmation with no text", |d| {
            edit_state(d, &|c| {
                for x in c.iter_mut().filter(|x| x["section"] == "spec") {
                    x.as_object_mut().unwrap().remove("text");
                }
            });
        }),
        ("another normal form", |d| {
            edit_state(d, &|c| {
                for x in c.iter_mut().filter(|x| x["section"] == "spec") {
                    x["normal_form"] = serde_json::json!(0);
                }
            });
        }),
        ("a doubled heading", |d| {
            let path = d.join(".stapel/tickets/ABC-1/ticket.md");
            let text = std::fs::read_to_string(&path).unwrap();
            std::fs::write(&path, format!("{text}\n## Design\n\nAgain.\n")).unwrap();
        }),
        ("a missing heading", |d| {
            let path = d.join(".stapel/tickets/ABC-1/ticket.md");
            let text = std::fs::read_to_string(&path).unwrap();
            std::fs::write(&path, text.replacen("## Design\n", "", 1)).unwrap();
        }),
    ];
    for (name, apply) in breaks {
        let mut results = Vec::new();
        for level in ["spec", "all"] {
            let repo = spec_ticket(plan);
            let dir = repo.path();
            apply(dir);
            set_level(dir, Some(level));
            set_section(dir, "ABC-1", "Plan", &two);
            set_section(dir, "ABC-1", "Description", &FRAME.replace("One item.", "Two items."));
            results.push((seen(dir), closed(dir)));
        }
        assert_eq!(results[0], results[1], "{name}: the level spec is as the level all");
        let (seen, _) = &results[0];
        assert!(!seen.1.contains("contract:"), "{name}: {}", seen.1);
        assert!(seen.2.iter().all(|l| !l.contains("contract of")), "{name}: {:?}", seen.2);
    }
}
