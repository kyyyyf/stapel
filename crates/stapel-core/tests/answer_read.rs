//! The reader of the answer (STP-76, step 1): the newest Question record of a Transcript, or the reason.

use serde_json::{json, Value};
use stapel_core::answer::{self, QuestionRecord};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const NO_DIALOG: &str = "no question dialog in this session";
const TYPED: &str = "the person wrote a message after the question dialog";
const REFUSED: &str = "the person refused a dialog after the question dialog";
const UNREADABLE: &str = "the transcript cannot be read";

fn question(text: &str, labels: &[&str], multi: bool) -> Value {
    let options: Vec<Value> = labels
        .iter()
        .map(|l| json!({"label": l, "description": "an invented description"}))
        .collect();
    json!({"question": text, "header": "Pick", "options": options, "multiSelect": multi})
}

fn record_line(id: &str, questions: Vec<Value>, answers: Value, source: &str) -> String {
    json!({
        "type": "user",
        "isSidechain": false,
        "timestamp": "2026-12-22T10:00:00.000Z",
        "message": {"role": "user", "content": [
            {"type": "tool_result", "tool_use_id": id, "content": "User has answered."}
        ]},
        "permissionDecision": {"decision": "accept", "source": source},
        "toolUseResult": {"questions": questions, "answers": answers}
    })
    .to_string()
}

fn simple(id: &str, text: &str, answer: &str) -> String {
    record_line(
        id,
        vec![question(text, &["Red", "Blue"], false)],
        json!({ text: answer }),
        "user_temporary",
    )
}

fn typed_line(text: &str) -> String {
    json!({
        "type": "user",
        "timestamp": "2026-12-22T10:01:00.000Z",
        "message": {"role": "user", "content": text}
    })
    .to_string()
}

fn refusal_line(id: &str, source: &str) -> String {
    json!({
        "type": "user",
        "timestamp": "2026-12-22T10:01:00.000Z",
        "message": {"role": "user", "content": [
            {"type": "tool_result", "tool_use_id": id, "content": "refused", "is_error": true}
        ]},
        "permissionDecision": {"decision": "reject", "source": source}
    })
    .to_string()
}

fn dismissed_line(id: &str) -> String {
    json!({
        "type": "user",
        "timestamp": "2026-12-22T10:01:00.000Z",
        "message": {"role": "user", "content": [
            {"type": "tool_result", "tool_use_id": id, "content": "dismissed", "is_error": true}
        ]},
        "permissionDecision": {"decision": "accept", "source": "user_temporary"},
        "toolUseResult": {"questions": [question("Which?", &["Red", "Blue"], false)]}
    })
    .to_string()
}

fn call_line(id: &str, name: &str) -> String {
    json!({
        "type": "assistant",
        "isSidechain": false,
        "timestamp": "2026-12-22T10:00:30.000Z",
        "message": {"role": "assistant", "content": [
            {"type": "tool_use", "id": id, "name": name, "input": {}}
        ]}
    })
    .to_string()
}

fn string_result_line(id: &str) -> String {
    json!({
        "type": "user",
        "isSidechain": false,
        "timestamp": "2026-12-22T10:01:00.000Z",
        "message": {"role": "user", "content": [
            {"type": "tool_result", "tool_use_id": id, "content": "User rejected tool use", "is_error": true}
        ]},
        "toolUseResult": "User rejected tool use"
    })
    .to_string()
}

fn queued_line(origin: Option<&str>, sidechain: bool) -> String {
    let mut attachment = json!({
        "type": "queued_command",
        "commandMode": "prompt",
        "prompt": "an invented queued message"
    });
    if let Some(kind) = origin {
        attachment["origin"] = json!({ "kind": kind });
    }
    json!({
        "type": "attachment",
        "isSidechain": sidechain,
        "timestamp": "2026-12-22T10:01:00.000Z",
        "attachment": attachment
    })
    .to_string()
}

fn filler_line(bytes: usize) -> String {
    json!({"type": "assistant", "message": {"role": "assistant", "content": "x".repeat(bytes)}})
        .to_string()
}

fn write(dir: &Path, name: &str, lines: &[String]) -> PathBuf {
    let path = dir.join(name);
    let mut text = lines.join("\n");
    text.push('\n');
    std::fs::write(&path, text).unwrap();
    path
}

fn reason(path: &Path) -> String {
    match answer::newest_answer(path) {
        Ok(r) => panic!("expected a reason, got the record {}", r.id),
        Err(e) => e.to_string(),
    }
}

fn record(path: &Path) -> QuestionRecord {
    match answer::newest_answer(path) {
        Ok(r) => r,
        Err(e) => panic!("expected a record, got: {e}"),
    }
}

#[test]
fn newest_answer() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();

    // A missing file and an empty file.
    assert_eq!(reason(&d.join("missing.jsonl")), UNREADABLE);
    std::fs::write(d.join("empty.jsonl"), "").unwrap();
    assert_eq!(reason(&d.join("empty.jsonl")), NO_DIALOG);

    // One record: id, questions, options and the Chosen answer.
    let p = write(d, "one.jsonl", &[simple("toolu_1", "Which?", "Blue")]);
    let r = record(&p);
    assert_eq!(r.id, "toolu_1");
    assert_eq!(r.questions.len(), 1);
    let q = &r.questions[0];
    assert_eq!(q.question, "Which?");
    assert_eq!(q.options, vec!["Red".to_string(), "Blue".to_string()]);
    assert!(!q.multi_select);
    assert_eq!(q.answer.as_deref(), Some("Blue"));
    assert_eq!(q.chosen.as_deref(), Some("Blue"));

    // Two records: the newest counts.
    let p = write(
        d,
        "two.jsonl",
        &[simple("toolu_1", "Which?", "Red"), simple("toolu_2", "Which?", "Blue")],
    );
    let r = record(&p);
    assert_eq!(r.id, "toolu_2");
    assert_eq!(r.questions[0].chosen.as_deref(), Some("Blue"));

    // A typed message after the record gives its reason; before the record it does not matter.
    let p = write(
        d,
        "typed_after.jsonl",
        &[simple("toolu_1", "Which?", "Red"), typed_line("an invented message")],
    );
    assert_eq!(reason(&p), TYPED);
    let p = write(
        d,
        "typed_before.jsonl",
        &[typed_line("an invented message"), simple("toolu_1", "Which?", "Red")],
    );
    assert_eq!(record(&p).id, "toolu_1");

    // A task notification after the record is no input.
    let p = write(
        d,
        "notification.jsonl",
        &[
            simple("toolu_1", "Which?", "Red"),
            typed_line("<task-notification>done</task-notification>"),
        ],
    );
    assert_eq!(record(&p).id, "toolu_1");

    // A sidechain record is no Question record; a source `hook` is none either.
    let mut side: Value = serde_json::from_str(&simple("toolu_9", "Which?", "Red")).unwrap();
    side["isSidechain"] = json!(true);
    let p = write(d, "side_only.jsonl", &[side.to_string()]);
    assert_eq!(reason(&p), NO_DIALOG);
    let p = write(
        d,
        "side_after.jsonl",
        &[simple("toolu_1", "Which?", "Red"), side.to_string()],
    );
    assert_eq!(record(&p).id, "toolu_1");
    let hooked = record_line(
        "toolu_8",
        vec![question("Which?", &["Red", "Blue"], false)],
        json!({"Which?": "Red"}),
        "hook",
    );
    let p = write(d, "hook_only.jsonl", &[hooked]);
    assert_eq!(reason(&p), NO_DIALOG);

    // Another form of the record in a later version: no Question record is found.
    let other = json!({
        "type": "user",
        "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": "t"}]},
        "permissionDecision": {"decision": "accept", "source": "user"},
        "toolUseResult": {"asked": [{"q": "Which?"}], "replies": {"Which?": "Red"}}
    })
    .to_string();
    let p = write(d, "other_form.jsonl", &[other]);
    assert_eq!(reason(&p), NO_DIALOG);

    // A dismissed dialog (no `answers`) after an answered one is a refusal; alone it is too.
    let p = write(
        d,
        "dismissed.jsonl",
        &[simple("toolu_1", "Which?", "Red"), dismissed_line("toolu_2")],
    );
    assert_eq!(reason(&p), REFUSED);

    // A refused permission dialog after the record; a denial by a hook is no input.
    let p = write(
        d,
        "refused.jsonl",
        &[simple("toolu_1", "Which?", "Red"), refusal_line("toolu_3", "user_reject")],
    );
    assert_eq!(reason(&p), REFUSED);
    let p = write(
        d,
        "hook_denial.jsonl",
        &[simple("toolu_1", "Which?", "Red"), refusal_line("toolu_3", "hook")],
    );
    assert_eq!(record(&p).id, "toolu_1");

    // A cut line after the record gives the dialog; before the record it does not matter.
    let p = write(
        d,
        "cut_after.jsonl",
        &[simple("toolu_1", "Which?", "Red"), "{\"type\":\"user\",\"mess".to_string()],
    );
    assert_eq!(reason(&p), UNREADABLE);
    let p = write(
        d,
        "cut_before.jsonl",
        &["{\"type\":\"user\",\"mess".to_string(), simple("toolu_1", "Which?", "Red")],
    );
    assert_eq!(record(&p).id, "toolu_1");

    // Answers in the person's own words, with a comma, and with `multiSelect`.
    let own = record_line(
        "toolu_4",
        vec![
            question("Which?", &["Red", "Blue"], false),
            question("Go?", &["Yes, do it", "No"], false),
            question("Many?", &["A", "B", "C"], true),
            question("Many two?", &["A", "B", "C"], true),
            question("Order?", &["A", "B", "C"], true),
        ],
        json!({
            "Which?": "something else \"quoted\"\nline",
            "Go?": "Yes, do it",
            "Many?": "A",
            "Many two?": "A, C",
            "Order?": "C, A"
        }),
        "user_permanent",
    );
    let p = write(d, "own.jsonl", &[own]);
    let r = record(&p);
    assert_eq!(r.questions.len(), 5);
    assert_eq!(r.questions[0].answer.as_deref(), Some("something else \"quoted\"\nline"));
    assert_eq!(r.questions[0].chosen, None);
    assert_eq!(r.questions[1].chosen.as_deref(), Some("Yes, do it"));
    assert!(r.questions[2].multi_select);
    assert_eq!(r.questions[2].chosen.as_deref(), Some("A"));
    assert_eq!(r.questions[3].chosen.as_deref(), Some("A, C"));
    assert_eq!(r.questions[4].chosen, None);

    // A dismissed question dialog without a permissionDecision: found by the id of its call.
    let ask = call_line("toolu_5", "AskUserQuestion");
    let p = write(
        d,
        "rejected_string.jsonl",
        &[simple("toolu_1", "Which?", "Red"), ask.clone(), string_result_line("toolu_5")],
    );
    assert_eq!(reason(&p), REFUSED);
    // The same string result of another tool is no input.
    let p = write(
        d,
        "rejected_bash.jsonl",
        &[
            simple("toolu_1", "Which?", "Red"),
            call_line("toolu_6", "Bash"),
            string_result_line("toolu_6"),
        ],
    );
    assert_eq!(record(&p).id, "toolu_1");
    // The call and its result lie in two blocks.
    let p = d.join("rejected_blocks.jsonl");
    {
        let mut f = std::io::BufWriter::new(std::fs::File::create(&p).unwrap());
        writeln!(f, "{}", simple("toolu_1", "Which?", "Red")).unwrap();
        writeln!(f, "{ask}").unwrap();
        writeln!(f, "{}", filler_line(2 * 1024 * 1024)).unwrap();
        writeln!(f, "{}", string_result_line("toolu_5")).unwrap();
        f.flush().unwrap();
    }
    assert_eq!(reason(&p), REFUSED);

    // A message typed while the agent worked: a queued command of the person.
    let p = write(
        d,
        "queued_human_after.jsonl",
        &[simple("toolu_1", "Which?", "Red"), queued_line(Some("human"), false)],
    );
    assert_eq!(reason(&p), TYPED);
    let p = write(
        d,
        "queued_human_before.jsonl",
        &[queued_line(Some("human"), false), simple("toolu_1", "Which?", "Red")],
    );
    assert_eq!(record(&p).id, "toolu_1");
    for kind in ["peer", "task-notification"] {
        let p = write(
            d,
            "queued_other.jsonl",
            &[simple("toolu_1", "Which?", "Red"), queued_line(Some(kind), false)],
        );
        assert_eq!(record(&p).id, "toolu_1", "{kind}");
    }
    let p = write(
        d,
        "queued_no_origin.jsonl",
        &[simple("toolu_1", "Which?", "Red"), queued_line(None, false)],
    );
    assert_eq!(reason(&p), TYPED);
    let p = write(
        d,
        "queued_sidechain.jsonl",
        &[simple("toolu_1", "Which?", "Red"), queued_line(Some("human"), true)],
    );
    assert_eq!(record(&p).id, "toolu_1");

    // A file of 20 MiB with the record 1 MiB from its end is read within 2 seconds.
    let path = d.join("big.jsonl");
    {
        let mut f = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
        let filler = filler_line(1024 * 1024);
        for _ in 0..19 {
            writeln!(f, "{filler}").unwrap();
        }
        writeln!(f, "{}", simple("toolu_big", "Which?", "Red")).unwrap();
        writeln!(f, "{filler}").unwrap();
        f.flush().unwrap();
    }
    assert!(std::fs::metadata(&path).unwrap().len() >= 20 * 1024 * 1024);
    let start = Instant::now();
    let r = record(&path);
    assert_eq!(r.id, "toolu_big");
    assert!(start.elapsed() < Duration::from_secs(2), "took {:?}", start.elapsed());

    // The last 64 MiB hold no Person's input: the transcript cannot be read.
    let path = d.join("no_input.jsonl");
    {
        let mut f = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
        let filler = filler_line(1024 * 1024);
        writeln!(f, "{}", simple("toolu_old", "Which?", "Red")).unwrap();
        for _ in 0..70 {
            writeln!(f, "{filler}").unwrap();
        }
        f.flush().unwrap();
    }
    assert_eq!(reason(&path), UNREADABLE);
}

#[test]
fn each_line_of_the_person() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();

    // A `user` line with the given content and extra fields.
    fn user_line(content: Value, extra: Value) -> String {
        let mut v = json!({
            "type": "user",
            "timestamp": "2026-12-22T10:01:00.000Z",
            "message": {"role": "user", "content": content}
        });
        for (k, f) in extra.as_object().unwrap() {
            v[k] = f.clone();
        }
        v.to_string()
    }
    fn text_items(text: &str) -> Value {
        json!([{"type": "text", "text": text}])
    }
    let after = |name: &str, line: String| {
        write(d, name, &[simple("toolu_1", "Which?", "Red"), line])
    };

    // Each of these after the record gives the typed reason.
    let typed: Vec<(&str, String)> = vec![
        ("command", user_line(json!("<command-name>/clear</command-name>"), json!({}))),
        ("bash_input", user_line(json!("<bash-input>ls</bash-input>"), json!({}))),
        (
            "picture_only",
            user_line(
                json!([{"type": "image", "source": {"type": "base64", "data": "AAAA"}}]),
                json!({}),
            ),
        ),
        ("interrupt", user_line(text_items("[Request interrupted by user]"), json!({}))),
        (
            "interrupt_tool",
            user_line(text_items("[Request interrupted by user for tool use]"), json!({})),
        ),
        ("other_tag", user_line(json!("<b>stop</b>"), json!({}))),
        ("other_tag_items", user_line(text_items("<b>stop</b>"), json!({}))),
        (
            "queued_origin_no_kind",
            json!({
                "type": "attachment",
                "isSidechain": false,
                "attachment": {
                    "type": "queued_command",
                    "commandMode": "prompt",
                    "prompt": "an invented queued message",
                    "origin": {}
                }
            })
            .to_string(),
        ),
    ];
    for (name, line) in typed {
        let p = after(&format!("{name}.jsonl"), line);
        assert_eq!(reason(&p), TYPED, "{name}");
    }

    // Each of these after the record is no input: the record is returned.
    let none: Vec<(&str, String)> = vec![
        ("meta", user_line(json!("an invented text"), json!({"isMeta": true}))),
        (
            "compaction",
            user_line(json!("an invented summary"), json!({"isCompactSummary": true})),
        ),
        (
            "sidechain_command",
            user_line(
                json!("<command-name>/clear</command-name>"),
                json!({"isSidechain": true}),
            ),
        ),
        ("task_start", user_line(json!("<task-notification>x</task-notification>"), json!({}))),
        ("stdout", user_line(json!("<local-command-stdout>x</local-command-stdout>"), json!({}))),
        ("stderr", user_line(json!("<local-command-stderr>x</local-command-stderr>"), json!({}))),
        ("bash_stdout", user_line(json!("<bash-stdout>x</bash-stdout>"), json!({}))),
        ("bash_stderr", user_line(json!("<bash-stderr>x</bash-stderr>"), json!({}))),
        (
            "peer",
            user_line(json!("an invented plain text"), json!({"origin": {"kind": "peer"}})),
        ),
        (
            "task_origin",
            user_line(
                json!("an invented plain text"),
                json!({"origin": {"kind": "task-notification"}}),
            ),
        ),
        ("empty_list", user_line(json!([]), json!({}))),
        (
            "no_message",
            json!({"type": "user", "timestamp": "2026-12-22T10:01:00.000Z"}).to_string(),
        ),
    ];
    for (name, line) in none {
        let p = after(&format!("{name}.jsonl"), line);
        assert_eq!(record(&p).id, "toolu_1", "{name}");
    }

    // Before the record a command line changes nothing.
    let p = write(
        d,
        "command_before.jsonl",
        &[
            user_line(json!("<command-name>/clear</command-name>"), json!({})),
            simple("toolu_1", "Which?", "Red"),
        ],
    );
    assert_eq!(record(&p).id, "toolu_1");
}

#[test]
fn system_lines_of_the_person() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();

    fn system_line(subtype: &str, content: &str, extra: Value) -> String {
        let mut v = json!({
            "type": "system",
            "subtype": subtype,
            "content": content,
            "isMeta": false,
            "isSidechain": false,
            "timestamp": "2026-12-23T10:01:00.000Z"
        });
        for (k, f) in extra.as_object().unwrap() {
            v[k] = f.clone();
        }
        v.to_string()
    }
    fn queued(mode: &str, origin: Option<&str>) -> String {
        let mut attachment = json!({
            "type": "queued_command",
            "commandMode": mode,
            "prompt": "an invented queued text"
        });
        if let Some(kind) = origin {
            attachment["origin"] = json!({ "kind": kind });
        }
        json!({"type": "attachment", "isSidechain": false, "attachment": attachment}).to_string()
    }
    let after = |name: &str, line: String| {
        write(d, name, &[simple("toolu_1", "Which?", "Red"), line])
    };

    let typed: Vec<(&str, String)> = vec![
        (
            "local_name",
            system_line("local_command", "<command-name>/model</command-name>", json!({})),
        ),
        (
            "local_message",
            system_line("local_command", "<command-message>model</command-message>", json!({})),
        ),
        ("queued_bash_human", queued("bash", Some("human"))),
        ("queued_bash_no_origin", queued("bash", None)),
    ];
    for (name, line) in typed {
        let p = after(&format!("{name}.jsonl"), line);
        assert_eq!(reason(&p), TYPED, "{name}");
    }

    let none: Vec<(&str, String)> = vec![
        (
            "local_stdout",
            system_line(
                "local_command",
                "<local-command-stdout>an invented output</local-command-stdout>",
                json!({}),
            ),
        ),
        (
            "other_subtype",
            system_line("informational", "<command-name>/model</command-name>", json!({})),
        ),
        (
            "meta",
            system_line(
                "local_command",
                "<command-name>/model</command-name>",
                json!({"isMeta": true}),
            ),
        ),
        (
            "sidechain",
            system_line(
                "local_command",
                "<command-name>/model</command-name>",
                json!({"isSidechain": true}),
            ),
        ),
        ("queued_bash_peer", queued("bash", Some("peer"))),
        ("queued_task_no_origin", queued("task-notification", None)),
    ];
    for (name, line) in none {
        let p = after(&format!("{name}.jsonl"), line);
        assert_eq!(record(&p).id, "toolu_1", "{name}");
    }

    let p = write(
        d,
        "local_before.jsonl",
        &[
            system_line("local_command", "<command-name>/model</command-name>", json!({})),
            simple("toolu_1", "Which?", "Red"),
        ],
    );
    assert_eq!(record(&p).id, "toolu_1");
}

#[test]
fn origins_and_modes() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();

    fn human_user() -> String {
        json!({
            "type": "user",
            "isSidechain": false,
            "origin": {"kind": "human"},
            "timestamp": "2026-12-23T10:01:00.000Z",
            "message": {"role": "user", "content": "an invented plain text"}
        })
        .to_string()
    }
    fn queued(mode: Option<&str>, origin: Option<&str>) -> String {
        let mut attachment = json!({
            "type": "queued_command",
            "prompt": "an invented queued text"
        });
        if let Some(m) = mode {
            attachment["commandMode"] = json!(m);
        }
        if let Some(kind) = origin {
            attachment["origin"] = json!({ "kind": kind });
        }
        json!({"type": "attachment", "isSidechain": false, "attachment": attachment}).to_string()
    }

    let cases: Vec<(&str, String)> = vec![
        ("user_human", human_user()),
        ("queued_no_mode_human", queued(None, Some("human"))),
        ("queued_later_mode_human", queued(Some("later-mode"), Some("human"))),
        ("queued_no_mode_no_origin", queued(None, None)),
    ];
    for (name, line) in cases {
        let p = write(d, &format!("{name}.jsonl"), &[simple("toolu_1", "Which?", "Red"), line]);
        assert_eq!(reason(&p), TYPED, "{name}");
    }
}
