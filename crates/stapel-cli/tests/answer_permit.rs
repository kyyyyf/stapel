//! STP-76, step 2: `stapel ledger add --kind decision --answer N` runs with no dialog when the person's
//! newest input is a question dialog answered with the options it offered; the record holds the answer.

mod common;

use common::{repo_with_ticket, stapel};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const LEDGER: &str = ".stapel/process-ledger.jsonl";
const MISMATCH: &str = "stapel: the grant does not match: the records, the ticket or the stapel build changed since the dialog, or the grant was used already; ask the agent to run the command again\n";
const RECORDED: &str =
    "stapel: question 1 is already recorded; run the command again without --answer\n";

/// One question of a dialog: its text, its option labels and whether it takes several.
fn question(text: &str, labels: &[&str], multi: bool) -> Value {
    let options: Vec<Value> = labels
        .iter()
        .map(|l| json!({"label": l, "description": "an invented description"}))
        .collect();
    json!({"question": text, "header": "Pick", "options": options, "multiSelect": multi})
}

/// The line of a Question record: the person answered `questions` with `answers`.
fn record_line(id: &str, questions: Vec<Value>, answers: Value) -> String {
    json!({
        "type": "user",
        "isSidechain": false,
        "timestamp": "2026-12-22T10:00:00.000Z",
        "message": {"role": "user", "content": [
            {"type": "tool_result", "tool_use_id": id, "content": "User has answered."}
        ]},
        "permissionDecision": {"decision": "accept", "source": "user_temporary"},
        "toolUseResult": {"questions": questions, "answers": answers}
    })
    .to_string()
}

/// A Transcript file with `lines`, in a folder of its own outside the repository.
fn transcript(folder: &Path, lines: &[String]) -> PathBuf {
    let path = folder.join("session.jsonl");
    std::fs::write(&path, format!("{}\n", lines.join("\n"))).unwrap();
    path
}

/// The answer of the PreToolUse hook to `command` run by the main agent in `auto` mode, with the
/// Transcript at `transcript`.
fn judged(dir: &Path, command: &str, transcript: &Path) -> Value {
    let payload = json!({
        "tool_name": "Bash",
        "cwd": dir,
        "permission_mode": "auto",
        "transcript_path": transcript,
        "tool_input": { "command": command, "description": "test" },
    });
    let out = stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    serde_json::from_slice(&out)
        .unwrap_or_else(|e| panic!("no JSON answer for {command:?}: {e}: {out:?}"))
}

/// The command of an `allow` answer; the answer shows no dialog.
fn allowed(answer: &Value, command: &str) -> String {
    let h = &answer["hookSpecificOutput"];
    assert_eq!(h["permissionDecision"], "allow", "{command}: {answer}");
    h["updatedInput"]["command"].as_str().unwrap().to_string()
}

fn ledger(dir: &Path) -> Option<String> {
    std::fs::read_to_string(dir.join(LEDGER)).ok()
}

fn grant_files(dir: &Path) -> usize {
    std::fs::read_dir(common::grants_dir(dir)).map_or(0, |d| d.count())
}

/// The shell of an agent runs `ledger add` with the grant `token`.
fn run(dir: &Path, args: &[&str], token: &str) -> assert_cmd::assert::Assert {
    stapel(dir)
        .args(["ledger", "add"])
        .args(args)
        .args(["--grant", token])
        .env("CLAUDECODE", "1")
        .assert()
}

// AC-2: each permitted form runs with no dialog, with the command and its grant, and records the decision.
#[test]
fn records_without_a_dialog() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let files = tempfile::tempdir().unwrap();
    // (the dialog's questions with their answers, the question to record, the key as typed)
    let colour = question("Which colour?", &["Red", "Blue"], false);
    let size = question("Which size?", &["Small", "Large"], false);
    let comma = question("Go on?", &["Yes, go on", "No"], false);
    let multi = question("Which colours?", &["Red", "Green", "Blue"], true);
    let cases: Vec<(Vec<Value>, Value, usize, Option<&str>)> = vec![
        (
            vec![colour.clone()],
            json!({"Which colour?": "Blue"}),
            1,
            Some("ABC-1"),
        ),
        (
            vec![colour.clone(), size.clone(), comma.clone(), multi.clone()],
            json!({
                "Which colour?": "Red", "Which size?": "Large",
                "Go on?": "No", "Which colours?": "Red"
            }),
            3,
            None,
        ),
        (
            vec![multi.clone()],
            json!({"Which colours?": "Green"}),
            1,
            Some("abc-1"),
        ),
        (
            vec![multi.clone()],
            json!({"Which colours?": "Red, Blue"}),
            1,
            None,
        ),
        (
            vec![comma.clone()],
            json!({"Go on?": "Yes, go on"}),
            1,
            Some("ABC-1"),
        ),
    ];
    for (i, (questions, answers, n, key)) in cases.into_iter().enumerate() {
        let transcript = transcript(
            files.path(),
            &[record_line(&format!("toolu_{i}"), questions, answers)],
        );
        let key_word = key.map_or(String::new(), |k| format!(" {k}"));
        let command =
            format!("stapel ledger add --kind decision --answer {n} --note 'chose it'{key_word}");
        let answer = judged(dir, &command, &transcript);
        assert_eq!(answer["hookSpecificOutput"]["hookEventName"], "PreToolUse");
        let replaced = allowed(&answer, &command);
        assert_eq!(
            replaced
                .split(" --grant ")
                .next()
                .unwrap()
                .replace(&format!(" {n} "), " N "),
            "stapel ledger add --kind decision --answer N --note 'chose it' ABC-1",
            "{command}"
        );
        assert_eq!(grant_files(dir), 1, "{command}");
        let token = common::token_of(&replaced);
        let n_text = n.to_string();
        run(
            dir,
            &[
                "--kind", "decision", "--answer", &n_text, "--note", "chose it", "ABC-1",
            ],
            &token,
        )
        .success()
        .stdout("recorded: decision for ABC-1\n")
        .stderr("");
        assert_eq!(grant_files(dir), 0, "{command}");
        assert_eq!(ledger(dir).unwrap().lines().count(), i + 1, "{command}");
    }
}

// AC-3: the line has, after `note`, the question and the answer word for word.
#[test]
fn record_holds_the_answer() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let files = tempfile::tempdir().unwrap();
    let text = "Which \"colour\" of the caf\u{e9}\nwall \u{2014} \u{fc}ber \u{4e2d}\u{6587}?";
    let label = "Gr\u{fc}n \"mint\"\nsoft \u{2014} \u{e9}t\u{e9}";
    let transcript = transcript(
        files.path(),
        &[record_line(
            "toolu_quote",
            vec![
                question("Another?", &["A", "B"], false),
                question(text, &[label, "Other"], false),
            ],
            json!({"Another?": "A", text: label}),
        )],
    );
    let command = "stapel ledger add --kind decision --answer 2 --note 'the note says more' ABC-1";
    let replaced = allowed(&judged(dir, command, &transcript), command);
    let token = common::token_of(&replaced);
    run(
        dir,
        &[
            "--kind", "decision", "--answer", "2", "--note", "the note says more", "ABC-1",
        ],
        &token,
    )
    .success()
    .stdout("recorded: decision for ABC-1\n");

    let text_of = |s: &str| serde_json::to_string(s).unwrap();
    let expected_tail = format!(
        ",\"note\":\"the note says more\",\"answer\":{{\"id\":\"toolu_quote\",\"n\":2,\"question\":{},\"answer\":{}}}}}\n",
        text_of(text),
        text_of(label)
    );
    let record = ledger(dir).unwrap();
    assert!(
        record.starts_with("{\"v\":1,\"at\":\"") && record.contains("\"kind\":\"decision\",\"ticket\":\"ABC-1\""),
        "{record}"
    );
    assert!(record.ends_with(&expected_tail), "{record}");
    assert_eq!(record.lines().count(), 1);
    let v: Value = serde_json::from_str(record.trim_end()).unwrap();
    assert_eq!(v["answer"]["question"], text);
    assert_eq!(v["answer"]["answer"], label);
}

/// A Transcript whose dialog `id` has one question, answered with `answer`.
fn transcript_of(files: &Path, id: &str, text: &str, labels: &[&str], answer: &str) -> PathBuf {
    transcript(
        files,
        &[record_line(
            id,
            vec![question(text, labels, false)],
            json!({ text: answer }),
        )],
    )
}

/// A dialog with one answered question, its Transcript and the command that records question 1.
fn one_answer(files: &Path) -> (PathBuf, &'static str) {
    (
        transcript_of(
            files,
            "toolu_bound",
            "Which colour?",
            &["Mauve", "Teal"],
            "Mauve",
        ),
        "stapel ledger add --kind decision --answer 1 --note 'as asked' ABC-1",
    )
}

const SAME: [&str; 9] = [
    "--kind", "decision", "--answer", "1", "--note", "as asked", "ABC-1", "--grant", "TOKEN",
];

/// The arguments of `SAME` with the token filled in and the word at `at` replaced.
fn args_with(token: &str, at: usize, word: &str) -> Vec<String> {
    let mut args: Vec<String> = SAME.iter().map(|s| s.to_string()).collect();
    args[8] = token.to_string();
    args[at] = word.to_string();
    args
}

fn run_args(dir: &Path, args: &[String]) -> assert_cmd::assert::Assert {
    stapel(dir)
        .args(["ledger", "add"])
        .args(args)
        .env("CLAUDECODE", "1")
        .assert()
}

// AC-6: the grant is bound to the note, the key, the answer number and the answer; it is used once; one answer
// permits one record.
#[test]
fn grant_is_bound() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let files = tempfile::tempdir().unwrap();
    let (transcript, command) = one_answer(files.path());
    let granted = |dir: &Path| {
        let replaced = allowed(&judged(dir, command, &transcript), command);
        common::token_of(&replaced)
    };

    // The note changed; the number changed; another ticket: each is a mismatch and writes nothing.
    stapel(dir).args(["new", "Second"]).assert().success();
    for (at, word) in [(5, "another note"), (3, "2"), (6, "ABC-2")] {
        let token = granted(dir);
        run_args(dir, &args_with(&token, at, word))
            .code(1)
            .stdout("")
            .stderr(MISMATCH);
        assert!(ledger(dir).is_none(), "{word}");
    }

    // The grant file with another answer: the text of the answer in the file is changed.
    let folder = common::grants_dir(dir);
    let _ = std::fs::remove_dir_all(&folder);
    let token = granted(dir);
    let mut changed = 0;
    for entry in std::fs::read_dir(&folder).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        if text.contains("Mauve") {
            std::fs::write(&path, text.replace("Mauve", "Teal")).unwrap();
            changed += 1;
        }
    }
    assert_eq!(changed, 1, "one grant file holds the answer");
    run_args(dir, &args_with(&token, 8, &token))
        .code(1)
        .stdout("")
        .stderr(MISMATCH);
    assert!(ledger(dir).is_none());

    // The grant used twice: the second run is a mismatch, the ledger has one record.
    let token = granted(dir);
    run_args(dir, &args_with(&token, 8, &token))
        .success()
        .stdout("recorded: decision for ABC-1\n");
    assert_eq!(ledger(dir).unwrap().lines().count(), 1);
    run_args(dir, &args_with(&token, 8, &token))
        .code(1)
        .stdout("")
        .stderr(MISMATCH);
    assert_eq!(ledger(dir).unwrap().lines().count(), 1);

    // Two grants for one question, judged before either was used: the second run finds the record.
    let other = tempfile::tempdir().unwrap();
    let again = transcript_of(
        other.path(),
        "toolu_again",
        "Which colour?",
        &["Mauve", "Teal"],
        "Teal",
    );
    let first = common::token_of(&allowed(&judged(dir, command, &again), command));
    let second = common::token_of(&allowed(&judged(dir, command, &again), command));
    assert_ne!(first, second);
    run_args(dir, &args_with(&first, 8, &first))
        .success()
        .stdout("recorded: decision for ABC-1\n");
    let written = ledger(dir).unwrap();
    assert_eq!(written.lines().count(), 2);
    run_args(dir, &args_with(&second, 8, &second))
        .code(1)
        .stdout("")
        .stderr(RECORDED);
    assert_eq!(ledger(dir).unwrap(), written);
}
