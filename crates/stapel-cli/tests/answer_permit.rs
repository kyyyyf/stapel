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
    let colour = question("Which colour for ABC-1?", &["Red", "Blue"], false);
    let size = question("Which size for ABC-1?", &["Small", "Large"], false);
    let comma = question("Go on with ABC-1?", &["Yes, go on", "Wait"], false);
    let multi = question("Which colours for ABC-1?", &["Red", "Green", "Blue"], true);
    let cases: Vec<(Vec<Value>, Value, usize, Option<&str>)> = vec![
        (
            vec![colour.clone()],
            json!({"Which colour for ABC-1?": "Blue"}),
            1,
            Some("ABC-1"),
        ),
        (
            vec![colour.clone(), size.clone(), comma.clone(), multi.clone()],
            json!({
                "Which colour for ABC-1?": "Red", "Which size for ABC-1?": "Large",
                "Go on with ABC-1?": "Wait", "Which colours for ABC-1?": "Red"
            }),
            3,
            None,
        ),
        (
            vec![multi.clone()],
            json!({"Which colours for ABC-1?": "Green"}),
            1,
            Some("abc-1"),
        ),
        (
            vec![multi.clone()],
            json!({"Which colours for ABC-1?": "Red, Blue"}),
            1,
            None,
        ),
        (
            vec![comma.clone()],
            json!({"Go on with ABC-1?": "Yes, go on"}),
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
    let text = "Which \"colour\" of the caf\u{e9}\nwall \u{2014} \u{fc}ber \u{4e2d}\u{6587} ABC-1?";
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
            "Which colour for ABC-1?",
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
        "Which colour for ABC-1?",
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

const PERMITS: &str = "stapel: the person's answer permits this record";
const NOT_PERMITTED: &str = "; the answer does not permit it: ";
const BAD_VALUE: &str = "stapel: --answer: must be a whole number from 1 to 99\n";
const BAD_KIND: &str = "stapel: --answer: only --kind decision has it\n";
const NO_GRANT: &str = "stapel: --answer works only in Claude Code; leave it out\n";

/// The PreToolUse hook on `command` in `mode`, from a subagent when `agent` is set, with the Transcript
/// at `transcript` when there is one.
fn hook_out(
    dir: &Path,
    command: &str,
    mode: &str,
    transcript: Option<&Path>,
    agent: Option<&str>,
) -> std::process::Output {
    let mut payload = json!({
        "tool_name": "Bash",
        "cwd": dir,
        "permission_mode": mode,
        "tool_input": { "command": command, "description": "test" },
    });
    if let Some(path) = transcript {
        payload["transcript_path"] = json!(path);
    }
    if let Some(agent) = agent {
        payload["agent_id"] = json!(agent);
    }
    stapel(dir)
        .args(["hook", "pre-tool-use"])
        .write_stdin(payload.to_string())
        .output()
        .unwrap()
}

/// The `hookSpecificOutput` of a hook answer that is JSON.
fn hook_answer(out: &std::process::Output) -> Value {
    let text = String::from_utf8_lossy(&out.stdout);
    let v: Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("no JSON answer ({e}): {text}: {:?}", out.stderr));
    v["hookSpecificOutput"].clone()
}

/// The hook asks for `command`; returns the reason of the dialog and the replaced command.
fn asked(
    dir: &Path,
    command: &str,
    transcript: Option<&Path>,
    agent: Option<&str>,
) -> (String, String) {
    let out = hook_out(dir, command, "auto", transcript, agent);
    let h = hook_answer(&out);
    assert_eq!(h["permissionDecision"], "ask", "{command}: {h}");
    (
        h["permissionDecisionReason"].as_str().unwrap().to_string(),
        h["updatedInput"]["command"].as_str().unwrap().to_string(),
    )
}

/// The hook denies `command` in `mode`: exit 2, nothing on stdout; returns stderr.
fn denied_in(dir: &Path, command: &str, mode: &str, transcript: Option<&Path>) -> String {
    let out = hook_out(dir, command, mode, transcript, None);
    assert_eq!(out.status.code(), Some(2), "{command}: {:?}", out.stdout);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "", "{command}");
    String::from_utf8_lossy(&out.stderr).to_string()
}

/// A permitted record of question `n` with `note`: the hook allows it with no dialog, and the reason of
/// the `allow` names the record; the command records it.
fn record_answer(dir: &Path, n: u32, note: &str, transcript: &Path) {
    let command = format!("stapel ledger add --kind decision --answer {n} --note '{note}' ABC-1");
    let out = hook_out(dir, &command, "auto", Some(transcript), None);
    let h = hook_answer(&out);
    assert_eq!(h["permissionDecision"], "allow", "{command}: {h}");
    assert_eq!(h["permissionDecisionReason"], PERMITS, "{command}");
    let token = common::token_of(h["updatedInput"]["command"].as_str().unwrap());
    run(
        dir,
        &[
            "--kind",
            "decision",
            "--answer",
            &n.to_string(),
            "--note",
            note,
            "ABC-1",
        ],
        &token,
    )
    .success()
    .stdout("recorded: decision for ABC-1\n");
}

fn typed_line() -> String {
    json!({
        "type": "user",
        "isSidechain": false,
        "message": {"role": "user", "content": "a message typed by the person"}
    })
    .to_string()
}

/// The two lines of a dismissed question dialog: the call and the person's refusal.
fn dismissed_lines(id: &str) -> Vec<String> {
    vec![
        json!({
            "type": "assistant",
            "isSidechain": false,
            "message": {"role": "assistant", "content": [
                {"type": "tool_use", "id": id, "name": "AskUserQuestion", "input": {}}
            ]}
        })
        .to_string(),
        json!({
            "type": "user",
            "isSidechain": false,
            "message": {"role": "user", "content": [
                {"type": "tool_result", "tool_use_id": id, "content": "The user doesn't want to proceed."}
            ]},
            "permissionDecision": {"decision": "reject", "source": "user_reject"}
        })
        .to_string(),
    ]
}

// AC-4: with no Permitting answer, or from a subagent, the guard asks with the reason of today and the
// reason why the answer does not permit it; the record after the dialog has no answer.
#[test]
fn asks_when_nothing_permits() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let files = tempfile::tempdir().unwrap();
    let folder = |name: &str| {
        let sub = files.path().join(name);
        std::fs::create_dir_all(&sub).unwrap();
        sub
    };
    let colour = || question("Which colour for ABC-1?", &["Mauve", "Teal"], false);
    let one_dialog = |name: &str| {
        transcript_of(
            &folder(name),
            "toolu_one",
            "Which colour for ABC-1?",
            &["Mauve", "Teal"],
            "Mauve",
        )
    };

    // The command with `--answer n` is asked: the reason is that of the command without it and the
    // reason `why`; the replaced command has no `--answer`; the record it makes has no `answer`.
    let check = |name: &str, n: u32, transcript: Option<&Path>, agent: Option<&str>, why: &str| {
        let note = format!("case {name}");
        let plain = format!("stapel ledger add --kind decision --note '{note}' ABC-1");
        let command =
            format!("stapel ledger add --kind decision --answer {n} --note '{note}' ABC-1");
        let (today, _) = asked(dir, &plain, transcript, agent);
        let (reason, replaced) = asked(dir, &command, transcript, agent);
        assert_eq!(reason, format!("{today}{NOT_PERMITTED}{why}"), "{name}");
        assert_eq!(replaced.split(" --grant ").next().unwrap(), plain, "{name}");
        run(
            dir,
            &["--kind", "decision", "--note", &note, "ABC-1"],
            &common::token_of(&replaced),
        )
        .success()
        .stdout("recorded: decision for ABC-1\n");
        let written = ledger(dir).unwrap();
        let last = written.lines().last().unwrap();
        assert!(last.contains(&format!("\"note\":\"{note}\"")), "{last}");
        assert!(!last.contains("\"answer\""), "{name}: {last}");
    };

    // A subagent runs it, also when the answer would permit and when a second reason holds.
    let good = one_dialog("sub");
    check("subagent", 1, Some(&good), Some("agent-1"), "a subagent runs it");
    let typed = transcript(
        &folder("sub-typed"),
        &[
            record_line("toolu_t", vec![colour()], json!({"Which colour for ABC-1?": "Mauve"})),
            typed_line(),
        ],
    );
    check("subagent and typed", 2, Some(&typed), Some("agent-1"), "a subagent runs it");

    // The reasons of the reader.
    let empty = transcript(&folder("empty"), &[json!({"type": "summary"}).to_string()]);
    check("no dialog", 1, Some(&empty), None, "no question dialog in this session");
    check(
        "typed after",
        1,
        Some(&typed),
        None,
        "the person wrote a message after the question dialog",
    );
    check(
        "typed after and no such question",
        2,
        Some(&typed),
        None,
        "the person wrote a message after the question dialog",
    );
    let mut lines = vec![record_line(
        "toolu_d",
        vec![colour()],
        json!({"Which colour for ABC-1?": "Mauve"}),
    )];
    lines.extend(dismissed_lines("toolu_x"));
    let refused = transcript(&folder("refused"), &lines);
    check(
        "dismissed after answered",
        1,
        Some(&refused),
        None,
        "the person refused a dialog after the question dialog",
    );
    let unreadable = "the transcript cannot be read";
    let missing = folder("missing").join("session.jsonl");
    check("missing file", 1, Some(&missing), None, unreadable);
    check("no transcript path", 1, None, None, unreadable);
    let mut bad = std::fs::read_to_string(&good).unwrap();
    bad.push_str("this line is no JSON\n");
    let broken = folder("broken").join("session.jsonl");
    std::fs::write(&broken, bad).unwrap();
    check("bad line after", 1, Some(&broken), None, unreadable);

    // The reasons of the question.
    check("question 2 of 1", 2, Some(&good), None, "question 2 does not exist");
    check("question 99 of 1", 99, Some(&good), None, "question 99 does not exist");
    let own = transcript_of(
        &folder("own"),
        "toolu_own",
        "Which colour for ABC-1?",
        &["Mauve", "Teal"],
        "Purple",
    );
    check(
        "own words",
        1,
        Some(&own),
        None,
        "question 1 was answered in the person's own words: Purple",
    );
    let huge = "y".repeat(20_000);
    let own_huge = transcript_of(
        &folder("own-huge"),
        "toolu_own_huge",
        "Which colour for ABC-1?",
        &["Mauve", "Teal"],
        &huge,
    );
    check(
        "own words and long",
        1,
        Some(&own_huge),
        None,
        &format!("question 1 was answered in the person's own words: {huge}"),
    );
    let long_label = "x".repeat(17_000);
    let long = transcript_of(
        &folder("long"),
        "toolu_long",
        "Which colour for ABC-1?",
        &[&long_label, "Teal"],
        &long_label,
    );
    check(
        "answer over 16 KiB",
        1,
        Some(&long),
        None,
        "the answer is longer than 16 KiB",
    );

    // One answer permits one record; the two questions of one dialog permit one record each.
    let two = transcript(
        &folder("two"),
        &[record_line(
            "toolu_two",
            vec![colour(), question("Which size for ABC-1?", &["Small", "Large"], false)],
            json!({"Which colour for ABC-1?": "Teal", "Which size for ABC-1?": "Large"}),
        )],
    );
    check_recorded_once(dir, &two, &check);
    // The same answer once more, and the ledger of the first test is not changed by it.
    record_answer(dir, 1, "case first of the good dialog", &good);
    check(
        "second record from one answer",
        1,
        Some(&good),
        None,
        "question 1 is already recorded",
    );
}

/// Both questions of `two` are recorded in turn, then each is asked for.
fn check_recorded_once(
    dir: &Path,
    two: &Path,
    check: &dyn Fn(&str, u32, Option<&Path>, Option<&str>, &str),
) {
    record_answer(dir, 1, "case two, first", two);
    record_answer(dir, 2, "case two, second", two);
    check(
        "first of two",
        1,
        Some(two),
        None,
        "question 1 is already recorded",
    );
    check(
        "second of two",
        2,
        Some(two),
        None,
        "question 2 is already recorded",
    );
}

// AC-5: `--answer` with another kind, with a bad value, or in a shell without a grant is refused and writes
// nothing; the guard refuses the same words and a run-time value; the mode `bypassPermissions` is denied as today.
#[test]
fn refusals() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let files = tempfile::tempdir().unwrap();
    let (good, _) = one_answer(files.path());
    let untouched = |what: &str| {
        assert!(ledger(dir).is_none(), "{what}: the ledger has a record");
        assert_eq!(grant_files(dir), 0, "{what}: a grant was issued");
    };
    let cli = |args: &[&str], in_agent_shell: bool| {
        let mut cmd = stapel(dir);
        cmd.args(["ledger", "add"]).args(args);
        if in_agent_shell {
            cmd.env("CLAUDECODE", "1");
        }
        cmd.assert()
    };

    // Another kind than `decision`.
    for kind in ["finding", "catches", "bogus"] {
        for shell in [false, true] {
            cli(
                &["--kind", kind, "--answer", "1", "--note", "a note", "ABC-1"],
                shell,
            )
            .code(2)
            .stdout("")
            .stderr(BAD_KIND);
            untouched(kind);
        }
    }

    // A value that is not 1 to 99 in digits, with no sign and no leading zero; also with a grant.
    for value in ["0", "01", "+1", "-1", "1e0", "100", "x", "", "1.0", "099"] {
        for shell in [false, true] {
            let args = ["--kind", "decision", "--answer", value, "--note", "a note", "ABC-1"];
            cli(&args, shell).code(2).stdout("").stderr(BAD_VALUE);
            untouched(value);
            let token = "0".repeat(32);
            let with_grant: Vec<&str> = args.iter().copied().chain(["--grant", &token]).collect();
            cli(&with_grant, shell).code(2).stdout("").stderr(BAD_VALUE);
            untouched(value);
        }
    }

    // A good value with no grant: a terminal, or a shell of an agent.
    for value in ["1", "2", "99"] {
        for shell in [false, true] {
            cli(
                &["--kind", "decision", "--answer", value, "--note", "a note", "ABC-1"],
                shell,
            )
            .code(1)
            .stdout("")
            .stderr(NO_GRANT);
            untouched(value);
        }
    }

    // The guard: the same words for a bad value and for another kind.
    for value in ["0", "01", "+1", "-1", "1e0", "100", "x", "''", "099"] {
        let command =
            format!("stapel ledger add --kind decision --answer {value} --note 'a note' ABC-1");
        assert_eq!(denied_in(dir, &command, "auto", Some(&good)), BAD_VALUE, "{value}");
    }
    let bogus = "stapel ledger add --kind bogus --answer 1 --note 'a note' ABC-1";
    assert_eq!(denied_in(dir, bogus, "auto", Some(&good)), BAD_KIND);
    // A finding record needs no dialog; the command refuses by itself.
    let finding = "stapel ledger add --kind finding --answer 1 --note 'a note' ABC-1";
    let out = hook_out(dir, finding, "auto", Some(&good), None);
    assert_eq!(out.status.code(), Some(0), "{finding}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "", "{finding}");

    // A value that is known only at run time is denied.
    for value in ["$N", "\"$N\"", "$(echo 1)", "`echo 1`"] {
        let command =
            format!("stapel ledger add --kind decision --answer {value} --note 'a note' ABC-1");
        let stderr = denied_in(dir, &command, "auto", Some(&good));
        assert!(stderr.starts_with("stapel: "), "{value}: {stderr}");
    }
    untouched("the guard");

    // The mode `bypassPermissions` is denied as without `--answer`, also with a permitting answer.
    let plain = "stapel ledger add --kind decision --note 'as asked' ABC-1";
    let today = denied_in(dir, plain, "bypassPermissions", Some(&good));
    assert!(today.contains("bypassPermissions"), "{today}");
    let with_answer = "stapel ledger add --kind decision --answer 1 --note 'as asked' ABC-1";
    assert_eq!(denied_in(dir, with_answer, "bypassPermissions", Some(&good)), today);
    untouched("bypassPermissions");
}

// The reason of an `allow` of the close stays as before, also when its text holds ` ledger add `.
#[test]
fn close_keeps_its_reason() {
    let commit = |dir: &Path, subject: &str| {
        common::git_in(dir, &["add", "-A"]);
        common::git_in(dir, &["commit", "-q", "--allow-empty", "-m", subject]);
    };
    let frame = "### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n\
                 **Risk tags:** `guard`.\n\n**Non-goals.** None.\n\n\
                 **Promise (closed list).** One item.\n\n**Size.** Small.";
    let finding = json!({
        "v": 1, "id": "R1", "ticket": "ABC-1", "stage": "code-review", "round": 1,
        "role": "reviewer", "severity": "LOW", "promise": "inside",
        "claim": "claim of R1", "catchable_at": "code", "fate": "open"
    });

    // A Settled and Finished ticket at the level `spec`, as the close at that level needs it.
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
    text.push_str("\n[process]\ndialogs = \"spec\"\n\n[check]\nrunner = \"cargo\"\ntimeout_secs = 900\n");
    std::fs::write(&toml, text).unwrap();
    common::set_section(dir, "ABC-1", "Description", frame);
    common::set_section(dir, "ABC-1", "Spec", "| № | Criterion | Test |\n|---|---|---|\n| AC-1 | WHEN a thing happens THE command does it. | `next::t_one` |");
    common::set_section(dir, "ABC-1", "Plan", "Route: full, auto.\n\n1. One (AC-1).");
    for s in ["description", "spec", "design", "proof", "plan"] {
        stapel(dir).args(["ok", s]).assert().success();
    }
    let tests = dir.join("crates/tiny/tests");
    std::fs::create_dir_all(&tests).unwrap();
    std::fs::write(tests.join("t1.rs"), "#[test]\nfn t() {\n    assert!(true);\n}\n").unwrap();
    commit(dir, "ABC-1 step 1 RED: test");
    let src = dir.join("crates/tiny/src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("lib.rs"), "// one\n").unwrap();
    commit(dir, "ABC-1 step 1 GREEN: code");
    common::set_section(dir, "ABC-1", "Review", "Reviewed: no findings.");
    common::set_section(dir, "ABC-1", "Summary", "Done.");
    std::fs::write(dir.join(".stapel/tickets/ABC-1/findings.jsonl"), format!("{finding}\n")).unwrap();
    commit(dir, "ABC-1: review and summary");
    // A reviewer agent read the pack of the code round 1 (STP-80 AC-23).
    std::fs::create_dir_all(dir.join(".git/stapel")).unwrap();
    let seen = json!({ "v": 1, "name": "ABC-1-r1", "agent": "stapel-reviewer", "round": "1", "head": "0".repeat(40) });
    std::fs::write(dir.join(".git/stapel/reviews.jsonl"), format!("{seen}\n")).unwrap();
    let head = common::git_in(dir, &["rev-parse", "HEAD"]).trim().to_string();
    let record = json!({
        "v": 1, "kind": "check", "id": "c1", "at": "2026-12-22T10:00:00Z",
        "ticket": "ABC-1", "head": head, "result": "pass", "steps": [], "level": "head",
    });
    std::fs::write(dir.join(".stapel/tickets/ABC-1/runs.jsonl"), format!("{record}\n")).unwrap();

    for command in [
        "stapel close --reason merged",
        "stapel close --reason 'merged after a ledger add of the plan'",
    ] {
        let out = hook_out(dir, command, "default", None, None);
        let h = hook_answer(&out);
        assert_eq!(h["permissionDecision"], "allow", "{command}: {h}");
        assert_eq!(
            h["permissionDecisionReason"], "stapel: the close needs no dialog",
            "{command}: {h}"
        );
    }
}

// AC-2: a label full of quotes whose answer object is just under 16 KiB is permitted and recorded word for word.
#[test]
fn long_answer_is_recorded() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let files = tempfile::tempdir().unwrap();
    let text = "Which for ABC-1?";
    let object_of = |label: &str| {
        json!({"id": "toolu_long", "n": 1, "question": text, "answer": label}).to_string()
    };
    let empty = object_of("").len();
    let quotes = (16_300 - empty - 2) / 2;
    let label = format!("a{}z", "\"".repeat(quotes));
    assert!(
        (16_000..=16_384).contains(&object_of(&label).len()),
        "{}",
        object_of(&label).len()
    );

    let transcript = transcript(
        files.path(),
        &[record_line(
            "toolu_long",
            vec![question(text, &[&label, "Other"], false)],
            json!({ text: label }),
        )],
    );
    let command = "stapel ledger add --kind decision --answer 1 --note 'chose it' ABC-1";
    let replaced = allowed(&judged(dir, command, &transcript), command);
    assert_eq!(grant_files(dir), 1);
    let biggest = std::fs::read_dir(common::grants_dir(dir))
        .unwrap()
        .map(|e| e.unwrap().metadata().unwrap().len())
        .max()
        .unwrap();
    assert!(biggest > 4096, "the grant file holds {biggest} bytes");

    let token = common::token_of(&replaced);
    run(
        dir,
        &["--kind", "decision", "--answer", "1", "--note", "chose it", "ABC-1"],
        &token,
    )
    .success()
    .stdout("recorded: decision for ABC-1\n")
    .stderr("");

    let record = ledger(dir).unwrap();
    assert_eq!(record.lines().count(), 1);
    let v: Value = serde_json::from_str(record.trim_end()).unwrap();
    assert_eq!(v["answer"]["answer"], label.as_str());
    assert_eq!(v["answer"]["question"], text);
    let size = serde_json::to_string(&v["answer"]).unwrap().len();
    assert!((16_000..=16_384).contains(&size), "the answer object holds {size} bytes");
}

/// The dialog of `command` with `transcript` ends with `why` after the reason of today, or it is permitted
/// when `why` is `None`.
fn judge(dir: &Path, transcript: &Path, n: u32, why: Option<&str>) {
    let command = format!("stapel ledger add --kind decision --answer {n} --note 'chose it' ABC-1");
    let out = hook_out(dir, &command, "auto", Some(transcript), None);
    let h = hook_answer(&out);
    match why {
        Some(why) => {
            assert_eq!(h["permissionDecision"], "ask", "{why}: {h}");
            let reason = h["permissionDecisionReason"].as_str().unwrap();
            assert!(
                reason.ends_with(&format!("{NOT_PERMITTED}{why}")),
                "{why}: {reason}"
            );
        }
        None => assert_eq!(h["permissionDecision"], "allow", "{command}: {h}"),
    }
}

// AC-25: a Permitting answer needs the key of the ticket as a whole word in its question, in any case.
#[test]
fn question_names_the_ticket() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let files = tempfile::tempdir().unwrap();
    let mut at = 0;
    let mut dialog = |text: &str| {
        at += 1;
        let sub = files.path().join(format!("d{at}"));
        std::fs::create_dir_all(&sub).unwrap();
        transcript_of(&sub, &format!("toolu_{at}"), text, &["Mauve", "Teal"], "Mauve")
    };
    let fails = "question 1 does not name ABC-1";
    for text in [
        "Which colour for ABC-1?",
        "Which colour for abc-1?",
        "Which colour for Abc-1.",
        "(ABC-1) which colour?",
        "ABC-1",
    ] {
        judge(dir, &dialog(text), 1, None);
    }
    for text in [
        "Which colour?",
        "Which colour for ABC-10?",
        "Which colour for ABC-2?",
        "Which colour for XABC-1?",
        "Which colour for ABC-1x?",
        "Which colour for ABC-1-b?",
        "Which colour for ABC 1?",
        "",
    ] {
        judge(dir, &dialog(text), 1, Some(fails));
        assert!(ledger(dir).is_none(), "{text}");
    }

    // The second question of a dialog is judged by its own text.
    let sub = files.path().join("two");
    std::fs::create_dir_all(&sub).unwrap();
    let two = transcript(
        &sub,
        &[record_line(
            "toolu_two",
            vec![
                question("Which colour for ABC-1?", &["Mauve", "Teal"], false),
                question("Which size?", &["Small", "Large"], false),
            ],
            json!({"Which colour for ABC-1?": "Mauve", "Which size?": "Large"}),
        )],
    );
    judge(dir, &two, 1, None);
    judge(dir, &two, 2, Some("question 2 does not name ABC-1"));
}

// AC-26: a label that starts with a declining word does not permit; the words are whole, in any case.
#[test]
fn declining_answer_asks() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let files = tempfile::tempdir().unwrap();
    let mut at = 0;
    let mut dialog = |label: &str| {
        at += 1;
        let sub = files.path().join(format!("d{at}"));
        std::fs::create_dir_all(&sub).unwrap();
        transcript_of(
            &sub,
            &format!("toolu_{at}"),
            "Merge ABC-1?",
            &[label, "Other"],
            label,
        )
    };
    for label in [
        "No",
        "no",
        "NO, thanks",
        "Not now",
        "NOT",
        "Do not merge",
        "do   not",
        "Don't merge",
        "Don\u{2019}t merge",
        "DON'T",
        "Cancel",
        "cancel it",
        "Skip",
        "Skip this one",
        "\u{43d}\u{435}\u{442}",
        "\u{41d}\u{435}\u{442}, \u{441}\u{43f}\u{430}\u{441}\u{438}\u{431}\u{43e}",
        "\u{43d}\u{435}",
        "\u{41d}\u{435} \u{43d}\u{430}\u{434}\u{43e}",
        "\u{43e}\u{442}\u{43c}\u{435}\u{43d}\u{430}",
        "\u{41e}\u{442}\u{43c}\u{435}\u{43d}\u{430}.",
    ] {
        judge(dir, &dialog(label), 1, Some(&format!("the answer declines: {label}")));
        assert!(ledger(dir).is_none(), "{label}");
    }
    for label in [
        "Nothing changes",
        "Notes",
        "Nobody",
        "Yes, not now",
        "Do it",
        "Do nothing",
        "Donut",
        "Cancelled",
        "Skipped",
        "Merge, do not wait",
        "\u{43d}\u{435}\u{434}\u{435}\u{43b}\u{44f}",
    ] {
        judge(dir, &dialog(label), 1, None);
    }
}

// AC-27: a decision of a closed ticket does not permit.
#[test]
fn closed_ticket_asks() {
    let repo = repo_with_ticket();
    let dir = repo.path();
    let files = tempfile::tempdir().unwrap();
    let good = transcript_of(files.path(), "toolu_c", "Merge ABC-1?", &["Mauve", "Teal"], "Mauve");
    judge(dir, &good, 1, None);

    let mut state = common::state_json(dir, "ABC-1");
    state["closed"] =
        json!({"by": "test-user", "at": "2026-01-02T00:00:00Z", "reason": "done"});
    std::fs::write(
        dir.join(".stapel/tickets/ABC-1/state.json"),
        format!("{}\n", serde_json::to_string_pretty(&state).unwrap()),
    )
    .unwrap();
    judge(dir, &good, 1, Some("ABC-1 is closed"));
    assert!(ledger(dir).is_none());
}
