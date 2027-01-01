//! STP-75: the contract of a ticket at the level `spec`.

mod common;

use common::{repo_with_ticket, set_section, stapel, write_allowed};
use std::path::Path;

const FRAME: &str = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                     **Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                     **Promise (closed list).** One item.\n\n**Size.** Small.";

const SPEC: &str = "| № | Criterion | Test |\n|---|---|---|\n\
                    | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |";

/// A ticket at the level `spec` with a Description section, every section confirmed once and the
/// Plan `plan`.
fn spec_ticket(plan: &str) -> tempfile::TempDir {
    let repo = unconfirmed_ticket(plan);
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(repo.path()).args(["ok", s]).assert().success();
    }
    repo
}

/// `spec_ticket` before the first `stapel ok`.
fn unconfirmed_ticket(plan: &str) -> tempfile::TempDir {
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
    repo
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
    // A code review round 1 ran (STP-75 AC-26): one LOW record of it stands.
    let record = serde_json::json!({
        "v": 1, "id": "R1", "ticket": "ABC-1", "stage": "code-review", "round": 1,
        "role": "reviewer", "severity": "LOW", "promise": "inside",
        "claim": "no finding", "catchable_at": "code", "fate": "open"
    });
    commit(
        dir,
        &[
            ("crates/tiny/src/lib.rs", "// one\n"),
            (".stapel/tickets/ABC-1/findings.jsonl", &format!("{record}\n")),
        ],
        "ABC-1 step 1 GREEN: code",
    );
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
            "contract: promise missing: a line of the Frame must start with **Promise",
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
        // A missing or doubled part is written first, not confirmed (AC-5).
        if name.starts_with("the promise") {
            assert!(action.starts_with("next: write-section Description"), "{name}: {text}");
            assert!(
                text.lines().any(|l| l == format!("blocked: {fact}")),
                "{name}: no fact {fact} in: {text}"
            );
            continue;
        }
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

    // A ticket that waits gets no permit from its fresh sections: the Description was confirmed
    // without a required part, so nothing is stale, and the guard still denies.
    let broken: [(&str, String, &str); 2] = [
        (
            "no risk tags",
            FRAME.replace("**Risk tags:** `guard`.\n\n", ""),
            "contract: risk tags missing: a line of the Frame must start with **Risk tags",
        ),
        (
            "the promise twice",
            format!("{FRAME}\n\n**Promise (closed list).** Again."),
            "contract: promise stands twice",
        ),
    ];
    for (name, body, fact) in broken {
        let repo = spec_ticket(plan);
        let dir = repo.path();
        set_section(dir, "ABC-1", "Description", &body);
        for s in ["description", "spec", "design", "proof", "plan"] {
            stapel(dir).args(["ok", s]).assert().success();
        }
        assert!(!write_allowed(dir), "{name}: write denied with every section fresh");
        let text = next_text(dir);
        let action = action_line(&text);
        assert!(action.starts_with("next: write-section Description"), "{name}: {text}");
        assert!(
            text.lines().any(|l| l == format!("blocked: {fact}")),
            "{name}: no fact {fact} in: {text}"
        );
    }

    // A requirement of the Delta that changed in the tree is asked again at the level `spec`, as at
    // the level `all`; a Delta with a finding sends the Description back to be written.
    let spec_file = "---\nid: AAA\n---\n\n# AAA title\n\n## AAA-1 — Does a thing\n\n\
                     When asked, the tool does a thing.\nMark: read\n\n## Out of scope\n\nNothing.\n";
    let delta = "### Spec delta\n\n#### MODIFIED AAA-1 — Does a thing\n\n\
                 When asked, the tool does a changed thing.\nMark: read\n\n#### REMOVED BBB-1\n";
    let repo = spec_ticket(plan);
    let dir = repo.path();
    let put = |rel: &str, text: &str| {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    put("docs/spec/aaa.md", spec_file);
    put(
        "docs/spec/bbb.md",
        "---\nid: BBB\n---\n\n# BBB title\n\n## BBB-1 — Old one\n\nWhen asked, the tool does old.\n\
         Mark: read\n\n## Out of scope\n\nNothing.\n",
    );
    put("docs/spec/README.md", "# Map\n");
    set_section(dir, "ABC-1", "Description", &format!("{FRAME}\n\n{delta}"));
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    let fact = "blocked: description: requirement AAA-1 changed since confirmed";
    let text = next_text(dir);
    assert!(!text.contains("requirement"), "unchanged tree: {text}");
    put("docs/spec/aaa.md", &spec_file.replace("does a thing.", "does a new thing."));
    for (stage, built) in [("before the steps", false), ("after step 1", true)] {
        if built {
            commit(dir, &[], "initial");
            commit(
                dir,
                &[("crates/tiny/tests/t1.rs", "#[test]\nfn t() {\n    assert!(true);\n}\n")],
                "ABC-1 step 1 RED: test",
            );
            commit(dir, &[("crates/tiny/src/lib.rs", "// one\n")], "ABC-1 step 1 GREEN: code");
        }
        let text = next_text(dir);
        assert!(text.lines().any(|l| l == fact), "{stage}: {text}");
        assert!(action_line(&text).starts_with("next: write-page"), "{stage}: {text}");
    }
    stapel(dir).args(["page", "ABC-1"]).assert().success();
    let text = next_text(dir);
    assert!(text.lines().any(|l| l == fact), "{text}");
    assert!(action_line(&text).starts_with("next: confirm"), "{text}");
    stapel(dir).args(["ok", "ABC-1"]).assert().success();
    let text = next_text(dir);
    assert!(!text.contains("requirement"), "after the ok: {text}");
    put(
        "docs/spec/bbb.md",
        "---\nid: BBB\n---\n\n# BBB title\n\n## Out of scope\n\nNothing.\n",
    );
    let text = next_text(dir);
    assert!(
        text.lines()
            .any(|l| l == "blocked: description: the spec delta has findings; run stapel lint ABC-1"),
        "{text}"
    );
    assert!(action_line(&text).starts_with("next: write-section Description"), "{text}");
}

const TWO_ROWS: &str = "| № | Criterion | Test |\n|---|---|---|\n\
                        | AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |\n\
                        | AC-2 | WHEN another thing happens THE command does that. | `next::t_two` |";

// AC-6
#[test]
fn removed_criterion_waits() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    let twice = format!("{TWO_ROWS}\n| AC-2 | WHEN it is asked again THE command does so. | `next::t_three` |");
    let header = "| № | Criterion | Test |\n|---|---|---|";
    let swapped = format!(
        "{header}\n{}\n{}",
        TWO_ROWS.lines().nth(3).unwrap(),
        TWO_ROWS.lines().nth(2).unwrap()
    );
    // (name, confirmed Spec, current Spec, the ids that are removed, whether the ok follows)
    let row_two = TWO_ROWS.lines().nth(3).unwrap();
    let cases: [(&str, String, String, &[&str], bool); 8] = [
        (
            "a row commented out",
            TWO_ROWS.into(),
            TWO_ROWS.replace(row_two, &format!("<!--\n{row_two}\n-->")),
            &["AC-2"],
            true,
        ),
        (
            "a row moved into a fence",
            TWO_ROWS.into(),
            TWO_ROWS.replace(row_two, &format!("```\n{row_two}\n```")),
            &["AC-2"],
            true,
        ),
        ("one row deleted", TWO_ROWS.into(), SPEC.into(), &["AC-2"], true),
        (
            "one row renumbered",
            TWO_ROWS.into(),
            TWO_ROWS.replace("| AC-2 |", "| AC-3 |"),
            &["AC-2"],
            true,
        ),
        ("a row moved", TWO_ROWS.into(), swapped, &[], false),
        (
            "runs of blanks",
            TWO_ROWS.into(),
            TWO_ROWS.replace("| AC-2 |", "|   AC-2    |"),
            &[],
            false,
        ),
        ("an id twice, one row left", twice, TWO_ROWS.into(), &[], false),
        ("no row left", TWO_ROWS.into(), header.into(), &["AC-1", "AC-2"], false),
    ];
    for (name, confirmed, current, removed, then_ok) in cases {
        let repo = spec_ticket(plan);
        let dir = repo.path();
        set_section(dir, "ABC-1", "Spec", &confirmed);
        for s in ["spec", "design", "proof", "plan"] {
            stapel(dir).args(["ok", s]).assert().success();
        }
        assert!(write_allowed(dir), "{name}: fresh ticket, write allowed");
        set_section(dir, "ABC-1", "Spec", &current);
        let text = next_text(dir);
        if removed.is_empty() {
            assert!(write_allowed(dir), "{name}: write allowed");
            assert!(!text.contains("removed since confirmed"), "{name}: {text}");
            let action = action_line(&text);
            assert!(
                !action.starts_with("next: write-page") && !action.starts_with("next: confirm"),
                "{name}: {text}"
            );
            continue;
        }
        assert!(!write_allowed(dir), "{name}: write denied");
        let action = action_line(&text);
        assert!(
            action.starts_with("next: write-page") || action.starts_with("next: confirm"),
            "{name}: {text}"
        );
        let lines: Vec<&str> = text.lines().collect();
        let stale = lines
            .iter()
            .rposition(|l| l.contains("confirmation is stale"))
            .unwrap_or_else(|| panic!("{name}: no confirmation fact in: {text}"));
        let mut last = stale;
        for id in removed {
            let at = lines
                .iter()
                .position(|l| *l == format!("blocked: criterion {id} removed since confirmed"))
                .unwrap_or_else(|| panic!("{name}: no fact for {id} in: {text}"));
            assert!(last < at, "{name}: removed fact out of order: {text}");
            last = at;
        }
        if then_ok {
            stapel(dir).args(["ok", "spec"]).assert().success();
            assert!(write_allowed(dir), "{name}: write allowed after the ok");
            let text = next_text(dir);
            assert!(!text.contains("removed since confirmed"), "{name}: {text}");
            let action = action_line(&text);
            assert!(
                !action.starts_with("next: write-page") && !action.starts_with("next: confirm"),
                "{name}: {text}"
            );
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

/// Turns `dir` into a checkout at the level `spec` with a Description section.
fn at_spec_level(dir: &Path) {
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
}

/// The messages `waiting for confirmation ...` that `stapel lsp` publishes for the `ticket.md` of ABC-1.
fn lsp_waiting(dir: &Path) -> Vec<String> {
    use serde_json::{Value, json};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::process::{Command, Stdio};

    let ticket = dir.join(".stapel/tickets/ABC-1/ticket.md");
    let text = std::fs::read_to_string(&ticket).unwrap();
    let uri = format!("file://{}", ticket.to_str().unwrap().replace(' ', "%20"));
    let mut child = Command::new(env!("CARGO_BIN_EXE_stapel"))
        .arg("lsp")
        .env_remove("CLAUDECODE")
        .env_remove("CLAUDE_CODE_ENTRYPOINT")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut send = |msg: Value| {
        let body = msg.to_string();
        write!(stdin, "Content-Length: {}\r\n\r\n{}", body.len(), body).unwrap();
        stdin.flush().unwrap();
    };
    let mut read = || -> Value {
        let mut len = 0;
        loop {
            let mut line = String::new();
            assert!(stdout.read_line(&mut line).unwrap() > 0, "the server closed its output");
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            if let Some(v) = line.strip_prefix("Content-Length:") {
                len = v.trim().parse::<usize>().unwrap();
            }
        }
        let mut buf = vec![0u8; len];
        stdout.read_exact(&mut buf).unwrap();
        serde_json::from_slice(&buf).unwrap()
    };
    send(json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {"processId": null, "rootUri": null, "capabilities": {}}}));
    while read().get("id") != Some(&json!(1)) {}
    send(json!({"jsonrpc": "2.0", "method": "initialized", "params": {}}));
    send(json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {"textDocument":
        {"uri": uri, "languageId": "markdown", "version": 1, "text": text}}}));
    send(json!({"jsonrpc": "2.0", "id": 2, "method": "textDocument/codeAction", "params": {
        "textDocument": {"uri": uri},
        "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 0}},
        "context": {"diagnostics": []}}}));
    let mut found = Vec::new();
    loop {
        let msg = read();
        if msg["method"] == json!("textDocument/publishDiagnostics") {
            for d in msg["params"]["diagnostics"].as_array().unwrap() {
                let m = d["message"].as_str().unwrap();
                if m.starts_with("waiting for confirmation") {
                    found.push(m.to_string());
                }
            }
        }
        if msg.get("id") == Some(&json!(2)) && msg.get("method").is_none() {
            break;
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    found
}

// AC-8
#[test]
fn other_readers() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    let two = format!("{plan}\n2. Two (AC-1).");
    let inbox_text = |dir: &Path| {
        stapel(dir).arg("inbox").assert().code(0);
        std::fs::read_to_string(dir.join(".stapel/inbox.md")).unwrap()
    };

    // The inbox and the diagnostics of the LSP server.
    // Held: the Plan changed, the Spec changed, the Design changed, outside the Contract.
    let repo = spec_ticket(plan);
    let dir = repo.path();
    // The inbox reads the ticket of the checked-out branch.
    common::git_in(dir, &["add", "-A"]);
    common::git_in(
        dir,
        &["-c", "user.email=test@example.invalid", "commit", "-q", "-m", "base"],
    );
    common::git_in(dir, &["checkout", "-q", "-b", "ABC-1"]);
    set_section(dir, "ABC-1", "Plan", &two);
    set_section(dir, "ABC-1", "Spec", &SPEC.replace("does it.", "does it, changed."));
    set_section(dir, "ABC-1", "Design", "The design, changed.");
    let text = inbox_text(dir);
    assert!(!text.contains("ABC-1 confirmation"), "held: {text}");
    let waiting = lsp_waiting(dir);
    assert!(waiting.is_empty(), "held: {waiting:?}");

    // A changed Contract: both list the waiting sections.
    set_section(dir, "ABC-1", "Description", &FRAME.replace("One item.", "Two items."));
    let text = inbox_text(dir);
    assert!(text.contains("### ABC-1 confirmation"), "changed: {text}");
    let line = text.lines().find(|l| l.starts_with("waiting: ")).unwrap_or("");
    assert!(line.contains("description"), "changed: {text}");
    let waiting = lsp_waiting(dir);
    assert!(waiting.len() >= 2, "changed: {waiting:?}");

    // A later parallel ticket with a stop of the kind `spec`.
    let blocked = |held: bool| -> bool {
        let pair = common::two_ticket_worktrees();
        for dir in [&pair.a, &pair.b] {
            at_spec_level(dir);
        }
        let a = pair.a.as_path();
        set_section(a, "ABC-1", "Description", FRAME);
        set_section(a, "ABC-1", "Spec", SPEC);
        set_section(a, "ABC-1", "Design", "The design.");
        set_section(a, "ABC-1", "Proof", "The proof.");
        set_section(a, "ABC-1", "Plan", plan);
        for s in ["description", "spec", "design", "proof", "plan"] {
            stapel(a).args(["ok", s]).assert().success();
        }
        // The Spec changes either way; only a changed Contract takes the confirmation away.
        set_section(a, "ABC-1", "Spec", &SPEC.replace("does it.", "does it, changed."));
        if !held {
            set_section(a, "ABC-1", "Description", &FRAME.replace("One item.", "Two items."));
        }
        let stop = pair.repo.path().join(".git/stapel/stops/ABC-2/ABC-1-dependency.json");
        std::fs::create_dir_all(stop.parent().unwrap()).unwrap();
        std::fs::write(
            &stop,
            serde_json::json!({"kind": "spec", "files": [], "at": "2026-01-01T10:00:00Z"}).to_string(),
        )
        .unwrap();
        let out = stapel(&pair.b).arg("next").output().unwrap();
        String::from_utf8_lossy(&out.stdout).contains("blocked: ABC-2 waits for ABC-1 (")
    };
    assert!(!blocked(true), "held: the Spec of the earlier ticket counts as confirmed");
    assert!(blocked(false), "changed Contract: the earlier Spec waits");
}

/// The stderr of the guard for a Write of `src/x.rs`; empty when the write is allowed.
fn denial(dir: &Path) -> String {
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
    String::from_utf8_lossy(&out.stderr).into_owned()
}

// AC-5
#[test]
fn broken_part_is_written_first() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    // (name, broken Frame, fact of the broken part, fact of the repaired part after the confirmation)
    let cases: [(&str, String, &str, &str); 2] = [
        (
            "no non-goals",
            FRAME.replace("**Non-goals.** None.\n\n", ""),
            "contract: non-goals missing: a line of the Frame must start with **Non-goals",
            "contract: non-goals changed since confirmed",
        ),
        (
            "the promise twice",
            format!("{FRAME}\n\n**Promise (closed list).** Again."),
            "contract: promise stands twice",
            "contract: promise changed since confirmed",
        ),
    ];
    for (name, body, fact, repaired) in cases {
        for confirmed in [false, true] {
            let stage = if confirmed { "after the ok" } else { "before the ok" };
            let repo = unconfirmed_ticket(plan);
            let dir = repo.path();
            set_section(dir, "ABC-1", "Description", &body);
            if confirmed {
                for s in ["description", "spec", "design", "proof", "plan"] {
                    stapel(dir).args(["ok", s]).assert().success();
                }
            }
            assert!(!write_allowed(dir), "{name} {stage}: write denied");
            let text = next_text(dir);
            assert!(
                action_line(&text).starts_with("next: write-section Description"),
                "{name} {stage}: {text}"
            );
            assert!(
                text.lines().any(|l| l == format!("blocked: {fact}")),
                "{name} {stage}: no fact {fact} in: {text}"
            );

            // The repair of the Frame.
            set_section(dir, "ABC-1", "Description", FRAME);
            let text = next_text(dir);
            let action = action_line(&text);
            assert!(!text.contains("missing") && !text.contains("stands twice"), "{name} {stage}: {text}");
            if confirmed {
                // The repaired part differs from the confirmed one: the person confirms it.
                assert!(
                    action.starts_with("next: write-page") || action.starts_with("next: confirm"),
                    "{name} {stage}: {text}"
                );
                assert!(
                    text.lines().any(|l| l == format!("blocked: {repaired}")),
                    "{name} {stage}: no fact {repaired} in: {text}"
                );
                assert!(!write_allowed(dir), "{name} {stage}: write denied until the ok");
                stapel(dir).args(["ok", "description"]).assert().success();
            } else {
                assert!(action.starts_with("next: spec-review"), "{name} {stage}: {text}");
                for s in ["description", "spec", "design", "proof", "plan"] {
                    stapel(dir).args(["ok", s]).assert().success();
                }
            }
            assert!(write_allowed(dir), "{name} {stage}: write allowed after the repair");
            let text = next_text(dir);
            let action = action_line(&text);
            assert!(
                !action.starts_with("next: write-section Description")
                    && !action.starts_with("next: write-page")
                    && !action.starts_with("next: confirm"),
                "{name} {stage}: {text}"
            );
            assert!(!text.contains("contract:"), "{name} {stage}: {text}");
        }
    }
}

// AC-25
#[test]
fn the_denial_names_the_facts() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    /// The Spec of `ready` after the change.
    fn changed_spec() -> String {
        SPEC.replace("does it.", "does it, always.")
    }
    /// A ticket with the changed Spec and a HIGH Criteria record of its round, and the triage `fate`
    /// of it when there is one.
    fn rejected(plan: &str, fate: Option<&str>) -> tempfile::TempDir {
        let repo = spec_ticket(plan);
        let dir = repo.path();
        set_section(dir, "ABC-1", "Spec", &changed_spec());
        stapel(dir)
            .args(["review", "start", "ABC-1", "--stage", "criteria"])
            .assert()
            .success();
        let round = common::read(dir, ".stapel/scratch/review/ABC-1-criteria/pack.md")
            .lines()
            .find_map(|l| l.strip_prefix("round: "))
            .expect("no round line in the pack")
            .to_string();
        let mut records = vec![("import", serde_json::json!({
            "id": "CR1-1", "ticket": "ABC-1", "stage": "criteria-review", "round": round,
            "role": "external", "severity": "HIGH", "promise": "inside", "claim": "weaker",
            "catchable_at": "spec", "fate": "open", "rule": "none"
        }))];
        if let Some(fate) = fate {
            records.push((
                "triage",
                serde_json::json!({"id": "CR1-1", "ticket": "ABC-1", "fate": fate, "note": "fix it"}),
            ));
        }
        for (verb, record) in records {
            let outside = tempfile::tempdir().unwrap();
            let file = outside.path().join("in.jsonl");
            std::fs::write(&file, format!("{record}\n")).unwrap();
            stapel(dir)
                .args(["findings", verb])
                .arg(&file)
                .arg("ABC-1")
                .assert()
                .success();
            commit(dir, &[], &format!("findings {verb}"));
        }
        repo
    }

    // (name, the ticket, the facts that the denial and the status name, the facts that `next` prints)
    let two_rows = {
        let repo = spec_ticket(plan);
        let dir = repo.path();
        set_section(dir, "ABC-1", "Spec", TWO_ROWS);
        for s in ["spec", "design", "proof", "plan"] {
            stapel(dir).args(["ok", s]).assert().success();
        }
        set_section(dir, "ABC-1", "Spec", SPEC);
        repo
    };
    let changed = {
        let repo = spec_ticket(plan);
        set_section(repo.path(), "ABC-1", "Description", &FRAME.replace("One item.", "Two items."));
        repo
    };
    let cases: [(&str, tempfile::TempDir, &str, bool); 4] = [
        ("a changed contract", changed, "contract: promise changed since confirmed", true),
        ("a removed criterion", two_rows, "criterion AC-2 removed since confirmed", true),
        ("a Rejected change open", rejected(plan, None), "criteria finding CR1-1: open", false),
        ("a Rejected change patch", rejected(plan, Some("patch")), "criteria finding CR1-1: patch", true),
    ];
    for (name, repo, fact, in_next) in cases {
        let dir = repo.path();
        assert!(!write_allowed(dir), "{name}: write denied");
        let reason = denial(dir);
        assert!(reason.contains(fact), "{name}: the denial does not name `{fact}`: {reason}");
        if in_next {
            let text = next_text(dir);
            assert!(
                text.lines().any(|l| l == format!("blocked: {fact}")),
                "{name}: no fact {fact} in: {text}"
            );
        }
        let out = stapel(dir).arg("status").output().unwrap();
        let status = String::from_utf8(out.stdout).unwrap();
        let lines: Vec<&str> = status.lines().collect();
        let at = lines
            .iter()
            .position(|l| l.starts_with("waiting for:"))
            .unwrap_or_else(|| panic!("{name}: no waiting line in: {status}"));
        let expected = format!("waits: {fact}");
        assert_eq!(lines.get(at + 1).copied(), Some(expected.as_str()), "{name}: {status}");
    }

    // A ticket that is Held waits for nothing: no denial of a contract, no `waits:` line.
    let repo = spec_ticket(plan);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Design", "The design, changed.");
    let out = stapel(dir).arg("status").output().unwrap();
    assert!(
        !String::from_utf8(out.stdout).unwrap().lines().any(|l| l.starts_with("waits:")),
        "a Held ticket has no waits line"
    );
    assert!(write_allowed(dir), "a Held ticket: write allowed");
}

// AC-5
#[test]
fn missing_part_names_its_label() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    // (name, part, the Frame without it)
    let cases: [(&str, &str, String); 3] = [
        (
            "risk tags",
            "risk tags",
            FRAME.replace("**Risk tags:** `guard`.\n\n", ""),
        ),
        (
            "non-goals",
            "non-goals",
            FRAME.replace("**Non-goals.** None.\n\n", ""),
        ),
        (
            "promise",
            "promise",
            FRAME.replace("**Promise (closed list).** One item.\n\n", ""),
        ),
    ];
    let expected = [
        ("risk tags", "**Risk tags"),
        ("non-goals", "**Non-goals"),
        ("promise", "**Promise"),
    ];
    for (name, part, body) in cases {
        let repo = spec_ticket(plan);
        let dir = repo.path();
        set_section(dir, "ABC-1", "Description", &body);
        let text = next_text(dir);
        let prefix = format!("blocked: contract: {part} missing: a line of the Frame must start with ");
        let fact = text
            .lines()
            .find(|l| l.starts_with(&prefix))
            .unwrap_or_else(|| panic!("{name}: no missing fact in: {text}"));
        let label = &fact[prefix.len()..];
        let want = expected.iter().find(|e| e.0 == part).unwrap().1;
        assert_eq!(label, want, "{name}: the label of the fact");
        // A line that starts with the label repairs the Frame.
        set_section(dir, "ABC-1", "Description", &format!("{body}\n\n{label}** Written again."));
        let text = next_text(dir);
        assert!(
            !text.lines().any(|l| l.contains(&format!("contract: {part} missing"))),
            "{name}: the fact stays after a line with {label}: {text}"
        );
    }
}

/// `FRAME` with the line `**Kind:** <value>` after the plan item.
fn frame_with_kind(value: &str) -> String {
    FRAME.replace(
        "**Plan item:** 1.1.\n\n",
        &format!("**Plan item:** 1.1.\n\n**Kind:** {value}\n\n"),
    )
}

// AC-1 (STP-83)
#[test]
fn kind_is_a_contract_part() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    let fact = "contract: kind changed since confirmed";
    // (name, confirmed Frame, current Frame)
    let cases: [(&str, String, String); 2] = [
        ("the line added", FRAME.to_string(), frame_with_kind("refactor")),
        ("the line removed", frame_with_kind("refactor"), FRAME.to_string()),
    ];
    for (name, confirmed, current) in cases {
        let repo = unconfirmed_ticket(plan);
        let dir = repo.path();
        set_section(dir, "ABC-1", "Description", &confirmed);
        for s in ["description", "spec", "design", "proof", "plan"] {
            stapel(dir).args(["ok", s]).assert().success();
        }
        assert!(write_allowed(dir), "{name}: fresh ticket, write allowed");
        set_section(dir, "ABC-1", "Description", &current);
        assert!(!write_allowed(dir), "{name}: write denied");
        let text = next_text(dir);
        assert!(
            text.lines().any(|l| l == format!("blocked: {fact}")),
            "{name}: no fact {fact} in: {text}"
        );
        stapel(dir).args(["ok", "description"]).assert().success();
        assert!(write_allowed(dir), "{name}: write allowed after the ok");
        let text = next_text(dir);
        assert!(!text.contains("contract:"), "{name}: {text}");
    }

    // The line changed to another value: the guard denies and the value is unknown.
    let repo = unconfirmed_ticket(plan);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Description", &frame_with_kind("refactor"));
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    set_section(dir, "ABC-1", "Description", &frame_with_kind("bug"));
    assert!(!write_allowed(dir), "the line changed: write denied");
    let text = next_text(dir);
    assert!(
        text.lines().any(|l| l == "blocked: contract: kind unknown: bug"),
        "the line changed: {text}"
    );

    // Blanks around the value do not count.
    let repo = unconfirmed_ticket(plan);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Description", &frame_with_kind("refactor"));
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    set_section(dir, "ABC-1", "Description", &FRAME.replace(
        "**Plan item:** 1.1.\n\n",
        "**Plan item:** 1.1.\n\n**Kind:**    refactor   \n\n",
    ));
    assert!(write_allowed(dir), "blanks only: write allowed");
}

// AC-2 (STP-83)
#[test]
fn unknown_kind() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    let twice = FRAME.replace(
        "**Plan item:** 1.1.\n\n",
        "**Plan item:** 1.1.\n\n**Kind:** refactor\n\n**Kind:** refactor\n\n",
    );
    let fenced = format!("{FRAME}\n\n```\n**Kind:** bug\n```");
    let outside = format!("{FRAME}\n\n### Notes\n\n**Kind:** bug");
    // (name, Frame, the fact that stands, none when the Frame has no kind)
    let cases: Vec<(&str, String, Option<&str>)> = vec![
        ("bug", frame_with_kind("bug"), Some("contract: kind unknown: bug")),
        ("capital", frame_with_kind("Refactor"), Some("contract: kind unknown: Refactor")),
        ("empty", frame_with_kind(""), Some("contract: kind unknown:")),
        (
            "more words",
            frame_with_kind("refactor now"),
            Some("contract: kind unknown: refactor now"),
        ),
        ("two lines", twice, Some("contract: kind stands twice")),
        ("a code fence", fenced, None),
        ("outside the Frame", outside, None),
    ];
    for level in ["all", "close", "spec"] {
        for (name, body, fact) in &cases {
            let repo = spec_ticket(plan);
            let dir = repo.path();
            let toml = dir.join(".stapel/stapel.toml");
            let text = std::fs::read_to_string(&toml).unwrap();
            std::fs::write(
                &toml,
                text.replacen("dialogs = \"spec\"", &format!("dialogs = \"{level}\""), 1),
            )
            .unwrap();
            set_section(dir, "ABC-1", "Description", body);
            let text = next_text(dir);
            let out = stapel(dir).arg("check").output().unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
            match fact {
                Some(fact) => {
                    assert!(
                        text.lines().any(|l| l.trim_end() == format!("blocked: {fact}")),
                        "{level} / {name}: no fact in: {text}"
                    );
                    assert!(
                        action_line(&text).starts_with("next: write-section Description"),
                        "{level} / {name}: {text}"
                    );
                    assert_eq!(out.status.code(), Some(2), "{level} / {name}: {stderr}");
                    assert!(stderr.contains(fact), "{level} / {name}: {stderr}");
                }
                None => {
                    assert!(!text.contains("contract: kind"), "{level} / {name}: {text}");
                    assert!(!stderr.contains("contract: kind"), "{level} / {name}: {stderr}");
                }
            }
        }
    }
}

// AC-27 (STP-83)
#[test]
fn pack_shows_the_kind() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    let pack_of = |frame: &str| -> String {
        let repo = unconfirmed_ticket(plan);
        let dir = repo.path();
        set_section(dir, "ABC-1", "Description", frame);
        for s in ["description", "spec", "design", "proof", "plan"] {
            stapel(dir).args(["ok", s]).assert().success();
        }
        set_section(dir, "ABC-1", "Spec", &SPEC.replace("does it.", "does it, changed."));
        stapel(dir)
            .args(["review", "start", "ABC-1", "--stage", "criteria"])
            .assert()
            .success();
        common::read(dir, ".stapel/scratch/review/ABC-1-criteria/pack.md")
    };
    let with = pack_of(&frame_with_kind("refactor"));
    assert!(with.contains("### kind\n\n**Kind:** refactor\n"), "with the line: {with}");
    let without = pack_of(FRAME);
    assert!(!without.contains("### kind"), "without the line: {without}");
    let round = |pack: &str| pack.lines().find(|l| l.starts_with("round: ")).unwrap().to_string();
    assert_ne!(round(&with), round(&without), "the kind is in the round");
}

// AC-2 (STP-83)
#[test]
fn kind_ends_at_its_line() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    // (name, the lines after `**Plan item:** 1.1.`, the fact that stands, none for a kind that is allowed)
    let cases: Vec<(&str, &str, Option<&str>)> = vec![
        (
            "plain text after a blank line",
            "**Kind:** refactor\n\nSome words of the problem.\n\n",
            None,
        ),
        (
            "an unknown label on the next line",
            "**Kind:** refactor\n**Reviewers:** none\n\n",
            None,
        ),
        (
            "an unknown label after a blank line",
            "**Kind:** refactor\n\n**Reviewers:** none\n\n",
            None,
        ),
        (
            "more words on the next line",
            "**Kind:** refactor\nand more\n\n",
            Some("contract: kind unknown: refactor and more"),
        ),
        ("star after the word", "**Kind**: bug\n\n", Some("contract: kind unknown: bug")),
        ("no colon", "**Kind** bug\n\n", Some("contract: kind unknown: bug")),
        (
            "two lines with text between",
            "**Kind:** refactor\n\nSome words.\n\n**Kind:** refactor\n\n",
            Some("contract: kind stands twice"),
        ),
    ];
    for (name, lines, fact) in cases {
        let frame = FRAME.replace("**Plan item:** 1.1.\n\n", &format!("**Plan item:** 1.1.\n\n{lines}"));
        let repo = spec_ticket(plan);
        let dir = repo.path();
        set_section(dir, "ABC-1", "Description", &frame);
        let text = next_text(dir);
        let out = stapel(dir).arg("check").output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        match fact {
            Some(fact) => {
                assert!(
                    text.lines().any(|l| l.trim_end() == format!("blocked: {fact}")),
                    "{name}: no fact in: {text}"
                );
                assert_eq!(out.status.code(), Some(2), "{name}: {stderr}");
                assert!(stderr.contains(fact), "{name}: {stderr}");
            }
            None => {
                // A kind that is added after `stapel ok` is a change of the Contract; that is no refusal of
                // its value.
                for stream in [&text, &stderr] {
                    assert!(!stream.contains("contract: kind unknown"), "{name}: {stream}");
                    assert!(!stream.contains("contract: kind stands twice"), "{name}: {stream}");
                }
            }
        }
    }
}

// AC-2 (STP-83)
#[test]
fn other_words_are_no_kind() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    // Lines that only start with the letters `**Kind`: no kind line, so no kind fact, and the
    // Frame has no kind part in the pack.
    let cases = [
        ("plural", "**Kinds:** x"),
        ("longer label", "**Kind of change:** cleanup"),
        ("both", "**Kinds:** x\n\n**Kind of change:** cleanup"),
    ];
    for (name, line) in cases {
        let frame = FRAME.replace(
            "**Plan item:** 1.1.\n\n",
            &format!("**Plan item:** 1.1.\n\n{line}\n\n"),
        );
        let repo = spec_ticket(plan);
        let dir = repo.path();
        set_section(dir, "ABC-1", "Description", &frame);
        let text = next_text(dir);
        let out = stapel(dir).arg("check").output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!text.contains("contract: kind"), "{name}: {text}");
        assert!(!stderr.contains("contract: kind"), "{name}: {stderr}");
        set_section(dir, "ABC-1", "Spec", &SPEC.replace("does it.", "does it, changed."));
        stapel(dir)
            .args(["review", "start", "ABC-1", "--stage", "criteria"])
            .assert()
            .success();
        let pack = common::read(dir, ".stapel/scratch/review/ABC-1-criteria/pack.md");
        assert!(!pack.contains("### kind"), "{name}: {pack}");
    }
}

// AC-2 (STP-83)
#[test]
fn kind_is_read_at_its_line() {
    // The kind line ends at a blank line: a label, a blank line and text after it do not change it,
    // and the pack shows the kind `refactor`.
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    let after = [
        ("a label and text", "**Reviewers:** none\n\nSome words of the problem.\n\n"),
        ("text only", "Some words of the problem.\n\n"),
        ("a label only", "**Reviewers:** none\n\n"),
    ];
    for (name, tail) in after {
        let frame = FRAME.replace(
            "**Plan item:** 1.1.\n\n",
            &format!("**Plan item:** 1.1.\n\n**Kind:** refactor\n\n{tail}"),
        );
        let repo = unconfirmed_ticket(plan);
        let dir = repo.path();
        set_section(dir, "ABC-1", "Description", &frame);
        for s in ["description", "spec", "design", "proof", "plan"] {
            stapel(dir).args(["ok", s]).assert().success();
        }
        set_section(dir, "ABC-1", "Spec", &SPEC.replace("does it.", "does it, changed."));
        stapel(dir)
            .args(["review", "start", "ABC-1", "--stage", "criteria"])
            .assert()
            .success();
        let pack = common::read(dir, ".stapel/scratch/review/ABC-1-criteria/pack.md");
        assert!(pack.contains("### kind\n\n**Kind:** refactor\n"), "{name}: {pack}");
        let text = next_text(dir);
        assert!(!text.contains("contract: kind"), "{name}: {text}");
    }
}

// AC-2 (STP-83)
#[test]
fn kind_before_a_label_is_read() {
    // A label on the very next line ends the kind line: the kind is `refactor`.
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    let frame = FRAME.replace(
        "**Plan item:** 1.1.\n\n",
        "**Plan item:** 1.1.\n\n**Kind:** refactor\n**Reviewers:** none\n\n",
    );
    let repo = unconfirmed_ticket(plan);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Description", &frame);
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    set_section(dir, "ABC-1", "Spec", &SPEC.replace("does it.", "does it, changed."));
    stapel(dir)
        .args(["review", "start", "ABC-1", "--stage", "criteria"])
        .assert()
        .success();
    let pack = common::read(dir, ".stapel/scratch/review/ABC-1-criteria/pack.md");
    assert!(pack.contains("### kind\n\n**Kind:** refactor\n"), "{pack}");
    let text = next_text(dir);
    assert!(!text.contains("contract: kind"), "{text}");
}

// AC-20
#[test]
fn indented_rows() {
    let plan = "Route: full, auto.\n\n1. One (AC-1).";
    let old_row = "| AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |";
    let new_row = "| AC-1 | WHEN a thing happens THE command does it, always. | `next::t_one` |";
    /// A ticket whose confirmed Spec has the row and whose current Spec has it changed and indented
    /// by `blanks` blanks.
    fn changed(plan: &str, blanks: usize, new_row: &str) -> tempfile::TempDir {
        let repo = spec_ticket(plan);
        let dir = repo.path();
        let row = format!("{}{new_row}", " ".repeat(blanks));
        set_section(dir, "ABC-1", "Spec", &SPEC.replace(SPEC.lines().nth(2).unwrap(), &row));
        repo
    }
    /// The pack of the criteria review.
    fn pack(dir: &Path) -> String {
        stapel(dir)
            .args(["review", "start", "ABC-1", "--stage", "criteria"])
            .assert()
            .success();
        common::read(dir, ".stapel/scratch/review/ABC-1-criteria/pack.md")
    }
    /// The page of the waiting Spec.
    fn page(dir: &Path) -> String {
        let ignore = dir.join(".gitignore");
        let mut text = std::fs::read_to_string(&ignore).unwrap_or_default();
        text.push_str("\n/.stapel/tickets/*/page.md\n");
        std::fs::write(ignore, text).unwrap();
        stapel(dir).args(["page", "ABC-1"]).assert().success();
        common::read(dir, ".stapel/tickets/ABC-1/page.md")
    }
    let mut bad: Vec<String> = Vec::new();

    // Three blanks: the row is a criterion.
    let repo = changed(plan, 3, new_row);
    let text = pack(repo.path());
    if !text.contains(&format!("AC-1 old: {old_row}\nAC-1 new: {new_row}\n")) {
        bad.push(format!("three blanks, the pack:\n{text}"));
    }
    let text = page(repo.path());
    if !text.contains(&format!("-{old_row}\n+{new_row}\n")) {
        bad.push(format!("three blanks, the page:\n{text}"));
    }

    // Four blanks: a line of text, no criterion. A new row that is indented so far is no new criterion.
    let added = "| AC-2 | WHEN another thing happens THE command does that. | `next::t_two` |";
    let repo = spec_ticket(plan);
    let dir = repo.path();
    set_section(dir, "ABC-1", "Spec", &format!("{SPEC}\n    {added}"));
    let text = pack(dir);
    if text.contains("AC-2 new:") || !text.contains("## Changed criteria\n\nnone\n") {
        bad.push(format!("four blanks, the pack names a new criterion:\n{text}"));
    }
    let text = page(dir);
    if text.contains(&format!("+{added}\n")) || !text.contains("spec, other lines: +1 -0") {
        bad.push(format!("four blanks, the page shows a row:\n{text}"));
    }
    // The same line after three blanks is a new criterion.
    set_section(dir, "ABC-1", "Spec", &format!("{SPEC}\n   {added}"));
    let text = pack(dir);
    if !text.contains(&format!("AC-2 old: none\nAC-2 new: {added}\n")) {
        bad.push(format!("three blanks, a new row, the pack:\n{text}"));
    }
    let text = page(dir);
    if !text.contains(&format!("+{added}\n")) {
        bad.push(format!("three blanks, a new row, the page:\n{text}"));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n---\n"));
}
