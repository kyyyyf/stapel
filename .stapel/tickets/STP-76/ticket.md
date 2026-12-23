# STP-76 — One answer, one time, and fixed ids of the process rules

## Description

Source: `docs/PLAN.md`, phase 3b, item 3b-6, parts 3b-6d and 3b-6g (ledger 2026-12-22). Lane C: the spec is
written while STP-73 and STP-74 build. The build comes after the merge of STP-75.

### Frame

**Problem.** The person answers a question and then confirms the ledger record of the same decision in a second
dialog. And the field `rule` of a finding is free text: `stapel ledger rules` prints about 310 rows, so rule 9 (a
rule that caught nothing is removed) cannot be applied.

**Plan item:** 3b-6.

**Risk tags:** `guard` (a ledger decision with no dialog), `interface` (`stapel ledger add --answer`, the fields of
a finding, `.stapel/config/process-rules.toml`), `data` (a new field of the ledger record).

**Non-goals.** A typed chat message as a permit; an answer that permits another command than
`stapel ledger add --kind decision`; removing a process rule or changing what it asks; rewriting the `rule` of old
findings;
a new hook in `.claude/settings.json`.

**Promise (closed list).**

1. Answer. `stapel ledger add --kind decision --answer <n>` by the main agent runs with no dialog when the
   person's newest input of the session is a question dialog and its question `<n>` was answered with the options
   it offered. In every other case the dialog of today comes.
2. Record. The ledger record holds the agent's note and, added by stapel, the question and the answer word for
   word. One answer permits one record.
3. Rule ids. `.stapel/config/process-rules.toml`, written by `stapel init`, holds the process rules, each with a
   fixed id and one sentence, one id for one requirement; the skill names each id beside its rule. Two rules that
   stand only in agent texts today (no contradictions; radius tests in the Test plan) get a sentence in the skill.
4. Findings. The `rule` of an imported finding is a known id or `none`; free words go to `rule_note`. A project
   without the file imports as today.
5. Table. `stapel ledger rules` prints one row for each known id, one for `none` and one for all old free text,
   and marks an id that caught nothing in the newest three tickets.
6. Texts. The skill and the agents of `stapel init` say how to use items 1 and 4; the orchestrator asks for a
   decision of the ledger or the plan in a question dialog.

**Not promised.** That the note says no more than the answer (both stand in the record); protection from an agent
that forges the session transcript (5.8); one answer used in two worktrees; that a reviewer picks the best id.

**Prior art.** STP-18 and STP-23 (the ledger records and their dialog), STP-29 (`attention.rs`, the reader of the
transcript), STP-38 (`stapel ledger rules`), STP-75 (`allow` with a replaced command), STP-69 (runner data).

**Size.** About 450 source and 700 test lines; 7 Plan steps. Route: full, auto (risk tags).

<!-- stapel:places:begin -->
- places: 8 indexed, 0 unknown, 2 new, 5 not indexed
- new: crates/stapel-core/src/answer.rs
- new: crates/stapel-core/src/process_rules.rs
- place: crates/stapel-core/src/attention.rs
- place: crates/stapel-core/src/guard.rs
- place: crates/stapel-core/src/dialog.rs
- place: crates/stapel-core/src/grant.rs
- place: crates/stapel-core/src/records.rs
- place: crates/stapel-cli/src/ledger.rs
- place: crates/stapel-cli/src/main.rs
- place: crates/stapel-cli/src/init.rs
- place: crates/stapel-cli/assets/skill.md
- place: crates/stapel-cli/assets/agents/reviewer.md
- place: crates/stapel-cli/assets/agents/drift.md
- place: crates/stapel-cli/assets/agents/depends.md
- place: crates/stapel-cli/assets/agents/spec-reviewer.md
- radius: 48 dependent, 1 unit, 6 test, 93 system

```
unit crates/stapel-cli/src/table_props.rs
system crates/stapel-cli/tests/answer.rs
system crates/stapel-cli/tests/attention.rs
system crates/stapel-cli/tests/brief.rs
system crates/stapel-cli/tests/brief_places.rs
system crates/stapel-cli/tests/cargo_lock.rs
system crates/stapel-cli/tests/check.rs
system crates/stapel-cli/tests/check_cache.rs
system crates/stapel-cli/tests/check_failing.rs
system crates/stapel-cli/tests/check_guards.rs
system crates/stapel-cli/tests/check_history.rs
system crates/stapel-cli/tests/check_history_reason.rs
system crates/stapel-cli/tests/check_junit.rs
system crates/stapel-cli/tests/check_levels.rs
system crates/stapel-cli/tests/check_node.rs
system crates/stapel-cli/tests/check_project.rs
system crates/stapel-cli/tests/check_spec.rs
system crates/stapel-cli/tests/check_target_change.rs
system crates/stapel-cli/tests/check_times.rs
system crates/stapel-cli/tests/cli.rs
system crates/stapel-cli/tests/cli_config.rs
system crates/stapel-cli/tests/close.rs
system crates/stapel-cli/tests/close_delta.rs
system crates/stapel-cli/tests/close_ledger.rs
system crates/stapel-cli/tests/closed_pipe.rs
system crates/stapel-cli/tests/decisions.rs
system crates/stapel-cli/tests/depends.rs
system crates/stapel-cli/tests/e2e_cargo.rs
system crates/stapel-cli/tests/export.rs
system crates/stapel-cli/tests/flow.rs
system crates/stapel-cli/tests/grammar_build.rs
system crates/stapel-cli/tests/hook.rs
system crates/stapel-cli/tests/hook_guards.rs
system crates/stapel-cli/tests/hook_post.rs
system crates/stapel-cli/tests/hook_session.rs
system crates/stapel-cli/tests/hook_tokens.rs
system crates/stapel-cli/tests/hooks_install.rs
system crates/stapel-cli/tests/impact_query.rs
system crates/stapel-cli/tests/import_graph.rs
system crates/stapel-cli/tests/inbox.rs
```
- left out: 108 of 148 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-22: Decision (the person): only an answer in a question dialog permits the record; the agent asks for such
  decisions in that dialog. Rejected: also a typed message; no dialog for any record.
- 2026-12-22: Decision (the person): the record holds the agent's note and the answer word for word. Rejected: only
  the question and the answer.
- 2026-12-22: Decision (the person): one id for one requirement, about 30 to 40. Rejected: one id for one item of
  the skill, about 15.
- 2026-12-22: Decision (agent): the guard reads the answer from the session transcript, whose path is in every hook
  payload; no new hook. Measured on the sessions of this project: a record with `answers` has
  `permissionDecision.source` `user_temporary` in 100 of 100 cases. Rejected: a PostToolUse hook that stores each
  answer (its payload for this tool is not documented).
- 2026-12-22: Decision (agent): an answer in the person's own words does not permit the record: 5 of 231 single
  answers were such, one of them a question back to the agent.
- 2026-12-22: Decision (agent, SR1-1, SR1-2): what is unclear gives the dialog: a line that is not JSON after the
  answer, a refused or dismissed dialog after it.
- 2026-12-22: Decision (agent): `--answer` works at every level of `[process] dialogs`; without it the dialog is
  that of today.
- 2026-12-23: Decision (agent): a message that the person wrote while the agent worked is a Person's input too. Found in
  the build: Claude Code writes it as a `queued_command` line (14 of 14 cases of this project), which
  `stapel_core::attention` does not read; without it an answer from before that message would permit the record. The
  counts of `stapel_core::attention` stay as they are.
- 2026-12-23: Decision (agent, CR1X-1): every line that the person makes is a Person's input, not only what
  `stapel_core::attention` counts, which leaves out commands and messages without text. Measured on the sessions of this
  project: lines of other agents are meta lines, notifications have their own `origin.kind`.
- 2026-12-23: Decision (agent, CR2X-1, CR2X-2): a local command and a queued `!` command count too. Measured on all
  sessions of this machine: 6 of 26 commands of the person are `system` lines.
- 2026-12-23: Decision (agent, CR1X-5, CR5): another kind is no grant mismatch in AC-6, because AC-5 refuses it first.
- 2026-12-22: Decision (agent): old findings keep their text and count in one row. Rejected: a mapping of about 310
  texts to ids, which nobody can check.

## Spec

Terms:

- **Transcript**: the JSONL file `transcript_path` of the hook payload, the session record of the main agent.
- **Question record**: a `user` line of the Transcript that is no sidechain, whose `toolUseResult` has `questions`
  and `answers` and whose `permissionDecision.source` starts with `user`. Its **id** is its `tool_use_id`.
- **Person's input**: a Question record; a **typed line**: a `user` line that is no sidechain, no meta line, no summary of a
  compaction and no tool result, also a command (`/…`, `!…`), an interruption and a message with only a picture, but not a
  line whose `origin.kind` is another than `human` and not a text that starts with `<task-notification>`,
  `<local-command-stdout>`, `<local-command-stderr>`, `<bash-stdout>` or `<bash-stderr>`; a **local command**: a `system`
  line that is no sidechain and no meta line, with `subtype` `local_command`, whose `content` starts with `<command-name>`
  or `<command-message>`; a **queued message**: an
  `attachment` line that is no sidechain, of the type `queued_command` with another `commandMode` than `task-notification`, whose `origin.kind` is
  `human` or that has no `origin.kind` (the person wrote it while the agent worked); or a **refusal**: a
  tool result that is no sidechain, with `permissionDecision.decision` `reject` and a source that starts with `user`,
  or the result of a question dialog that is no Question record.
- **Chosen answer**: the text of `answers` for a question when it is the label of one of its options, or, with
  `multiSelect`, labels of its options in their order joined by `, `.
- **Permitting answer** `<n>`: the Chosen answer of question `<n>`, counted from 1, of a Question record that is the
  newest Person's input of the Transcript, with no line after it that is not JSON, when no ledger record has its id
  and number and the answer object is at most 16 KiB.
- **Rules file**: `.stapel/config/process-rules.toml`: a list `[[rule]]` with `id` (2 to 40 characters `a` to `z`, `0`
  to `9` and `-`, a letter first, no id twice, not `none`), `text` (one line, not empty) and an optional
  `retired = true`. A **known id** is the `id` of a rule that is not retired.
- **Counted finding**: as `stapel ledger rules` counts today: `inside`, `HIGH` or `MEDIUM`, verdict not `false`, fate
  not `no-change`; an absent or empty `rule` is `none`. **Free text**: the `rule` of a Counted finding that is not
  `none` and no id of the Rules file.
- **Id mark**: the text `[rule: <id>]` in the skill, after the sentence of the rule.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel_core::answer` reads a Transcript THE result is the newest Question record with its id, its questions, options and Chosen answers, or the reason why there is none: `no question dialog in this session`, `the person wrote a message after the question dialog`, `the person refused a dialog after the question dialog`, `the transcript cannot be read` (also for a line after the Question record that is not JSON, and when the last 64 MiB hold no Person's input). | `answer_read::newest_answer`, `answer_read::each_line_of_the_person`, `answer_read::system_lines_of_the_person`, `answer_read::origins_and_modes` |
| AC-2 | WHEN the main agent runs `stapel ledger add --kind decision --answer <n> --note TEXT [KEY]` in a dialog mode and there is a Permitting answer `<n>` THE guard answers `allow` with the command and its grant, no dialog comes, and the command prints `recorded: decision for <KEY>`. | `answer_permit::records_without_a_dialog`, `answer_permit::close_keeps_its_reason`, `answer_permit::long_answer_is_recorded` |
| AC-3 | WHEN AC-2 writes its record THE line has after `note` the object `"answer":{"id":"<id>","n":<n>,"question":"<question>","answer":"<answer>"}`, both texts as in the Transcript. | `answer_permit::record_holds_the_answer` |
| AC-4 | IF there is no Permitting answer `<n>`, or a subagent runs the command, THEN the guard asks with the reason of today and `; the answer does not permit it: <reason>`; the reason is the first that holds of `a subagent runs it`, those of AC-1, `question <n> does not exist`, `question <n> was answered in the person's own words: <answer>`, `question <n> is already recorded` and `the answer is longer than 16 KiB`; the record after such a dialog has no `answer`. | `answer_permit::asks_when_nothing_permits` |
| AC-5 | IF `--answer` comes with another kind than `decision`, with a value that is not 1 to 99 in digits with no sign and no leading zero, or in a shell without a grant THEN the command exits 2 with `--answer: only --kind decision has it` or `--answer: must be a whole number from 1 to 99`, or exits 1 with `--answer works only in Claude Code; leave it out`, and writes nothing. | `answer_permit::refusals` |
| AC-6 | IF the note, the key or the answer differs from what the guard judged THEN the command exits 1 with the grant mismatch of today and writes nothing; IF the ledger got a record of that question after the guard judged THEN it exits 1 with `stapel: question <n> is already recorded; run the command again without --answer`; IF the kind is another than `decision` THEN the command refuses it as in AC-5, before it looks at the grant; WHEN `--answer` is absent THE dialog, its reason and the record are as before. | `answer_permit::grant_is_bound`, `answer_permit::refusals`, `records::ledger_dialog_as_before` |
| AC-7 | WHEN `stapel init` runs in a project without the Rules file THE file is written, and it is valid; WHEN the file is there THE file stays as it is; the file of this repository is the one that `stapel init` writes. | `process_rules::init_writes_the_file`, `init_process::this_repository_has_the_rules_file` |
| AC-8 | THE skill that `stapel init` writes has the Id mark of each known id of the Rules file exactly once, and no Id mark of a retired id or of an id that the file has not. | `process_rules::skill_names_each_id` |
| AC-9 | WHEN `stapel findings import` reads a finding in a project with the Rules file THE `rule` is a known id, `none` or absent, and `rule_note` is absent or a text of 1 to 500 characters; IF not THEN it exits 2 with, after the place `<file>:<line>: ` of today, `rule: unknown id <rule>; the ids are in .stapel/config/process-rules.toml`, `rule: <id> is retired` or `rule_note: must be a text of at most 500 characters`, and imports nothing. | `process_rules::import_checks_the_id` |
| AC-10 | WHEN the project has no Rules file THE import takes any text as `rule` and does not judge `rule_note`, as before; IF the file is not valid THEN the import and `stapel ledger rules` exit 2 with `.stapel/config/process-rules.toml: <reason>`. | `process_rules::missing_and_bad_file` |
| AC-11 | WHEN `stapel ledger rules` runs in a project with the Rules file THE rows count the Counted findings: the known ids in file order, then the retired ids that have a count, marked `retired` and never `quiet`, then `none`, then `(free text)` with the sum of all Free text, equal to the golden file `ledger_rules.txt`. | `ledger_rules::rows_by_id` |
| AC-12 | WHEN the newest three tickets with findings, whatever `--last` shows, have no Free text and no count of a known id THE row of that id ends with `quiet`; IF one of the three has Free text, or there are fewer than three, THEN no row is `quiet` and the last line is `quiet: not judged, <newest such KEY> has free-text rules` or `quiet: not judged, fewer than three tickets with findings`. | `ledger_rules::quiet_needs_ids` |
| AC-13 | WHEN `stapel ledger rules` runs in a project without the Rules file THE output is as before. | `ledger_rules::counts_per_rule_and_ticket` |
| AC-14 | THE agents of `stapel init` that write findings ask for `"rule"` as an id of the Rules file or `none` and for `"rule_note"`; the skill says that the orchestrator asks for a decision of the ledger or the plan in a question dialog and records it with `--answer <n>`. | `init_process::texts_name_the_ids_and_the_answer`, `init_process::ledger_bullets_are_whole` |

### Guarantees

- **Promised:** item 1 by AC-1, AC-2, AC-4 and AC-5; item 2 by AC-3, AC-4 and AC-6; item 3 by AC-7 and AC-8; item 4
  by AC-9 and AC-10; item 5 by AC-11 to AC-13; item 6 by AC-14. Unchanged: `stapel ledger add` of the kinds
  `finding` and `catches`; the records that `stapel close` writes; every finding that is already in a file.
- **Not promised:** the Frame's list; an answer from before a compaction of the session that the Transcript no
  longer holds (the dialog comes).

## Test plan

Test files in `crates/stapel-cli/tests/`: the new files `answer_permit.rs` and `process_rules.rs`, and
`ledger_rules.rs` (golden file `ledger_rules.txt`), `records.rs` and `init_process.rs`; in `crates/stapel-core/tests/`
the new file `answer_read.rs`. A Transcript is a file that the test writes in the form of Claude Code 2.1.355, with
invented texts. Light tests through `stapel cargo` with `-j 4` and `--test-threads=4`: the targets of these files, and
`hook`, `triage`, `close_ledger`, `attention` and `init` in the steps that change their code; before each GREEN also
`ticket_drift` (the ticket lint) and `fixtures` (the private-data test). Coverage tests, which pass before their
code: `records::ledger_dialog_as_before` and `ledger_rules::counts_per_rule_and_ticket`. The latter gets, in the RED
of step 6, a fixture without the Rules file; it passes before and after.

| Category | Cases | Tests |
|---|---|---|
| Transcript | one and two Question records; a typed message after and before the record; a `<task-notification>` after it (no input); a sidechain record; a source `hook`; a dismissed dialog with no `answers`; a cut line after the record (the dialog) and before it (no matter); a refused permission dialog after the record; a dismissed dialog whose result is only a text, with no `permissionDecision`, and the same text of another tool (no input); a queued message of the person after and before the record, with no origin, with an origin without a kind, of a peer, of a task and of a sidechain; after the record a command (`<command-name>`), a `<bash-input>`, a message with only a picture and an interruption (each the typed reason), and a meta line, a command output and a line of another origin (no input); a denial by a hook after it (no input); a missing file; an empty file; a file of 20 MiB with the record 1 MiB from its end, read within 2 seconds | `answer_read::newest_answer`, `answer_read::each_line_of_the_person` |
| System lines | after the record a local command of a `system` line and a queued `!` command (the typed reason); a `system` line with the output of a command, of another `subtype`, a meta line and a sidechain one (no input) | `answer_read::system_lines_of_the_person` |
| Origins and modes | after the record a `user` line with `origin.kind` `human`, a queued line with no `commandMode` and one with an unknown mode (the typed reason) | `answer_read::origins_and_modes` |
| Permit | question 1 of one, question 3 of four; `multiSelect` with one label and with two; a label with a comma; the key given and left out; the reason of an `allow` of the close stays as before | `answer_permit::records_without_a_dialog`, `answer_permit::close_keeps_its_reason` |
| Long answer | a label full of quotes whose answer object is just under 16 KiB: permitted, recorded word for word | `answer_permit::long_answer_is_recorded` |
| Record | a question and an answer with quotes, a line end and non-ASCII letters | `answer_permit::record_holds_the_answer` |
| Asked | each reason of AC-4; a second record from the same answer; two records from two questions of one dialog (both permitted); a dismissed dialog after an answered one; two reasons at once (the first of the order); an answer over 16 KiB | `answer_permit::asks_when_nothing_permits` |
| Option refusals | `--kind finding`; `0`, `01`, `+1`, `-1`, `1e0`, `100`, `x`, empty; a terminal without a grant; the mode `bypassPermissions` (denied as today) | `answer_permit::refusals` |
| Grant | the note changed; the number changed; the grant used twice; the grant file with another answer; two grants for one question, used one after the other | `answer_permit::grant_is_bound` |
| No option | the reason, the replaced command and the record of `--kind decision` without `--answer` | `records::ledger_dialog_as_before` |
| Rules file | written, kept, valid; this repository | `process_rules::init_writes_the_file`, `init_process::this_repository_has_the_rules_file` |
| Skill ids | each mark once; no mark of a retired or unknown id; `[spec]`, `[process]` and other table names (no marks) | `process_rules::skill_names_each_id` |
| Import | a known id; `none`; no `rule`; free words; a retired id; another case; `rule_note` of 500 and 501 characters, and a number | `process_rules::import_checks_the_id` |
| Missing and bad file | no file; not TOML; an id twice; an id `none`; an id with a blank; an empty text; an unknown key | `process_rules::missing_and_bad_file` |
| Rows | known ids with and without counts, a retired id with and without a count, `none`, three free texts in two tickets | `ledger_rules::rows_by_id` |
| Quiet | three tickets with ids only; `--last 1`; Free text in the newest, in the third and in the fourth newest; free words in a LOW finding (no Free text); two tickets; a retired id | `ledger_rules::quiet_needs_ids` |
| Old project | the table without the Rules file | `ledger_rules::counts_per_rule_and_ticket` |
| Texts | the finding lines of the four agent files; the sentences of the skill | `init_process::texts_name_the_ids_and_the_answer`, `init_process::ledger_bullets_are_whole` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| library-api | example | `answer_read::newest_answer`, `answer_read::each_line_of_the_person`, `answer_read::system_lines_of_the_person`, `answer_read::origins_and_modes` |
| system | example | `answer_permit::records_without_a_dialog`, `answer_permit::record_holds_the_answer`, `answer_permit::asks_when_nothing_permits`, `answer_permit::refusals`, `answer_permit::grant_is_bound`, `records::ledger_dialog_as_before`, `process_rules::init_writes_the_file`, `process_rules::skill_names_each_id`, `process_rules::import_checks_the_id`, `process_rules::missing_and_bad_file`, `ledger_rules::quiet_needs_ids`, `ledger_rules::counts_per_rule_and_ticket`, `init_process::this_repository_has_the_rules_file`, `init_process::texts_name_the_ids_and_the_answer`, `init_process::ledger_bullets_are_whole`, `answer_permit::close_keeps_its_reason`, `answer_permit::long_answer_is_recorded` |
| system | golden | `ledger_rules::rows_by_id` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `--answer` | whole number | 1 / 99 | refused, exit 2 | 0, a sign, a leading zero, a word, 100: exit 2; more than the questions: the dialog | exact number | `answer_permit::refusals` |
| Transcript line | JSON of Claude Code | — / read line by line | an empty file: no question dialog | a line after the Question record that is not JSON: the dialog; older lines do not matter | exact texts | `answer_read::newest_answer` |
| `rule` | id or `none` | 2 / 40 characters | an absent field: as `none` | an unknown or retired id: exit 2 | exact text, case counts | `process_rules::import_checks_the_id` |
| `rule_note` | text | 1 / 500 characters | absent | longer, or no text: exit 2 | as written | `process_rules::import_checks_the_id` |
| Rules file | TOML | one rule / not bounded | no `[[rule]]`: only `none` is allowed | each fault of the row Missing and bad file: exit 2 | exact ids | `process_rules::missing_and_bad_file` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| claude-code | transcripts: main and subagent files | the main file; a subagent gets the dialog | `answer_permit::asks_when_nothing_permits` |
| claude-code | transcripts: resumed sessions, compaction | the newest Person's input of the file counts; what the file lacks gives the dialog | `answer_read::newest_answer` |
| claude-code | the answer is in the file when the hook runs | seen on 2026-12-22 in this session; a line that comes later gives the dialog | `answer_read::newest_answer` |
| claude-code | the line types of the person's own input | `user`, `attachment` (`queued_command`) and `system` (`local_command`), measured on 2026-12-23; `origin` stands at the top of a `user` line and inside `attachment` of a queued line | `answer_read::system_lines_of_the_person` |
| claude-code | another form of the record in a later version | no Question record is found: the dialog comes | `answer_read::newest_answer` |
| claude-code | permission mode; hook environment; allow rules | as for the `allow` of STP-75; another mode is denied as today | `answer_permit::refusals` |
| claude-code | PostToolUseFailure | not read | not promised |
| git | dirty tree | the ledger and the findings are read from the working tree, as before | `answer_permit::asks_when_nothing_permits` |
| git | history shape, shallow clone, SHA-256, detached HEAD, worktrees, submodules, odd paths, messages, configuration | not read | not promised |
| os | case-insensitive names, symlinks, permissions, processes, time, WSL | as before; a Transcript that cannot be read gives the dialog | `answer_read::newest_answer` |

### Abuse

| Attempt of a careless agent | Outcome | Test |
|---|---|---|
| records two decisions from one answer | the second one asks | `answer_permit::asks_when_nothing_permits` |
| uses an old answer after the person wrote something else | the dialog | `answer_permit::asks_when_nothing_permits` |
| takes a question back from the person as a yes | the dialog shows the person's words | `answer_permit::asks_when_nothing_permits` |
| writes a note that says more than the answer | the record shows both | `answer_permit::record_holds_the_answer` |
| gives `--grant` or `--answer` words filled in at run time | the denial of today for `--grant`; a run-time `--answer` is denied as well | `answer_permit::refusals` |
| invents a rule id | the import refuses it | `process_rules::import_checks_the_id` |
| edits the transcript on purpose | — | not promised |

**Review Focus:** a dialog whose person added notes to an option (`annotations`; the Chosen answer counts, the notes
are
not recorded; not promised); two questions with one text in one dialog (`answers` has one entry for both; not
promised); two `ledger add` commands that run in the same instant (the check and the append take no lock; not
promised); an
open ticket whose reviewers still have the old agent text (the import names the file:
`process_rules::import_checks_the_id`); a retired id in an old finding (its count stays: `ledger_rules::rows_by_id`).

**Author self-check.** Done on 2026-12-22, again after spec review round 1: each promise item maps to criteria in
Guarantees, each criterion to a test
in the Test plan, the Proof and the Plan.

## Design

### Facts

- F-1: the hook payload of Claude Code 2.1.355 has `transcript_path`, tried on 2026-12-22; `guard::HookInput`
  (`crates/stapel-core/src/guard.rs`) does not read it yet.
- F-2: `attention::events` (`crates/stapel-core/src/attention.rs`) finds typed messages, dialogs and question
  dialogs, but keeps no id, no question and no answer.
- F-3: a Question record has `toolUseResult.questions[].question`, `.options[].label`, `.multiSelect` and
  `toolUseResult.answers`, an object from question to answer; with `multiSelect` the labels are joined by `, `.
- F-4: `dialog::prepare_records` (`crates/stapel-core/src/dialog.rs`) judges `ledger add` with `records::plan_ledger`
  and issues a grant over kind, key and note; `crates/stapel-cli/src/ledger.rs` judges again and takes it.
- F-5: a grant (`crates/stapel-core/src/grant.rs`) is a file whose name is a hash of the token and the facts; its text
  holds only `expires_at` and is read up to 4096 bytes.
- F-6: STP-75 adds the guard decision `allow` with a replaced command and gives the agent id to `dialog::ask`.
- F-7: `records::check_record` (`crates/stapel-core/src/records.rs`) takes any text as `rule`; four agent files in
  `crates/stapel-cli/assets/agents/` ask for `the rule of the spec process that should have caught it`.
- F-8: `init.rs` writes the files of `.stapel/config/` only when they are missing.

### Shape

- `crates/stapel-core/src/answer.rs` (new): reads the Transcript, gives the newest Question record or the reason, and
  judges question `<n>`. It reads blocks from the end of the file until it has a Person's input; it judges the
  lines of the person itself, because `stapel_core::attention` counts fewer of them for its own purpose.
- `crates/stapel-core/src/guard.rs`: `HookInput.transcript_path`, given to `dialog::ask`.
- `crates/stapel-core/src/dialog.rs`: with `--answer` and a Permitting answer, a grant with the action
  `ledger-answer`, whose facts hold the kind, `<n>`, the key and the note, and `allow`; else the dialog with the reason, and
  the
  replaced command has no `--answer`.
- `crates/stapel-core/src/grant.rs`: a grant file may carry a payload, the answer object, up to 16 KiB, and the hash of the
  payload beside it. The command learns the answer only from that file, so the facts in the file name cannot hold the
  hash; a payload that does not match its hash is a grant mismatch.
- `crates/stapel-core/src/records.rs`: `check_ledger` adds the answer object; the used answers are read from the
  ledger, by
  the guard and again by the command; `plan_findings` reads the Rules file and gives its ids to `check_findings` and
  `check_record`, which have no root.
- `crates/stapel-cli/src/ledger.rs`, `crates/stapel-cli/src/main.rs`: the option `--answer`; the table by ids.
- `crates/stapel-core/src/process_rules.rs` (new): reads and checks the Rules file.
- `crates/stapel-cli/assets/config/process-rules.toml` (new) with these ids: `frame-one-page`, `frame-non-goal`,
  `frame-closed-promise`, `frame-size-split`, `frame-places`, `questions-coverage-map`, `decisions-dated`, `prior-art`,
  `criterion-one-behaviour`, `criterion-form`, `exact-output-golden`, `inputs-table`, `external-states-table`,
  `review-focus`, `kinds-table`, `abuse-table`, `requirement-link`, `step-names-tests`, `step-names-files`,
  `step-size`,
  `sections-agree`, `outside-deferred`, `change-listed`, `criterion-change-confirmed`, `design-as-built`,
  `drift-review`, `browser-stand`, `ticket-lint`, `private-data-test`, `red-green-pair`, `history-line`,
  `deletion-check`, `claims-check`, `verification-gap`, `radius-tests`, `measures-after-close`.
- `crates/stapel-cli/src/hook.rs`: the reason of an `allow` names the record of an answer, or the close as before.
- The guard denies `--answer` with a bad value or, for a kind that has a dialog, another kind, with the texts of AC-5;
  `finding` and `catches` have no dialog, and there the command itself refuses.
- An empty `rule_note` is refused as well. A folder or a broken link at the path of the Rules file is a file that is not
  valid, no missing one.
- The dependency record `no dependency found` keeps `rule` `none`; every other finding line of the agents asks for an id.
- The skill gets the Id mark after the sentence of each rule. `sections-agree` (the Frame, the Decisions, the
  criteria and
  the tables do not contradict each other) and `radius-tests` (the Test plan runs the tests of the changed paths) stand
  today only in agent texts; the skill gets one sentence for each (promise item 3).

Rejected: ids as numbers of the skill's items (they move when an item is removed); a free text beside a list of
hints (the state of today); the answer in the replaced command line (long, and the agent sees it as its own words).

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `answer_read::newest_answer`, `answer_read::each_line_of_the_person`, `answer_read::system_lines_of_the_person`, `answer_read::origins_and_modes` |
| AC-2 | `answer_permit::records_without_a_dialog`, `answer_permit::close_keeps_its_reason`, `answer_permit::long_answer_is_recorded` |
| AC-3 | `answer_permit::record_holds_the_answer` |
| AC-4 | `answer_permit::asks_when_nothing_permits` |
| AC-5 | `answer_permit::refusals` |
| AC-6 | `answer_permit::grant_is_bound`, `answer_permit::refusals`, `records::ledger_dialog_as_before` |
| AC-7 | `process_rules::init_writes_the_file`, `init_process::this_repository_has_the_rules_file` |
| AC-8 | `process_rules::skill_names_each_id` |
| AC-9 | `process_rules::import_checks_the_id` |
| AC-10 | `process_rules::missing_and_bad_file` |
| AC-11 | `ledger_rules::rows_by_id` |
| AC-12 | `ledger_rules::quiet_needs_ids` |
| AC-13 | `ledger_rules::counts_per_rule_and_ticket` |
| AC-14 | `init_process::texts_name_the_ids_and_the_answer`, `init_process::ledger_bullets_are_whole` |

## Plan

Route: full (tags `guard`, `interface`, `data`), auto. Each step names its files by path. The build starts when
STP-75 is on main and main is merged into the branch.

1. The reader of the answer (AC-1; test `answer_read::newest_answer`): RED in
   `crates/stapel-core/tests/answer_read.rs`; GREEN in `crates/stapel-core/src/answer.rs`,
   `crates/stapel-core/src/attention.rs` and `crates/stapel-core/src/lib.rs`.
2. The record with an answer (AC-2, AC-3, AC-6; tests `answer_permit::records_without_a_dialog`,
   `answer_permit::record_holds_the_answer`, `answer_permit::grant_is_bound`): RED in
   `crates/stapel-cli/tests/answer_permit.rs`; GREEN in `crates/stapel-core/src/guard.rs`,
   `crates/stapel-core/src/dialog.rs`, `crates/stapel-core/src/grant.rs`, `crates/stapel-core/src/records.rs`,
   `crates/stapel-cli/src/ledger.rs` and `crates/stapel-cli/src/main.rs`. After the GREEN, a coverage commit
   `step 2 coverage:` adds only `records::ledger_dialog_as_before`.
3. The dialog and the refusals (AC-4, AC-5; tests `answer_permit::asks_when_nothing_permits`,
   `answer_permit::refusals`): RED in `crates/stapel-cli/tests/answer_permit.rs`; GREEN in
   `crates/stapel-core/src/answer.rs`, `crates/stapel-core/src/dialog.rs`, `crates/stapel-cli/src/hook.rs` (the text
   of an `allow` with no dialog names the record, not the close) and `crates/stapel-cli/src/ledger.rs`. Step 2
   denies a command whose answer does not permit it, so that this RED fails.
4. The Rules file and the skill (AC-7, AC-8; tests `process_rules::init_writes_the_file`,
   `process_rules::skill_names_each_id`, `init_process::this_repository_has_the_rules_file`): RED in
   `crates/stapel-cli/tests/process_rules.rs` and `crates/stapel-cli/tests/init_process.rs`; GREEN in
   `crates/stapel-cli/assets/config/process-rules.toml`, `crates/stapel-cli/assets/skill.md`,
   `crates/stapel-core/src/process_rules.rs`, `crates/stapel-core/src/lib.rs`, `crates/stapel-cli/src/init.rs` and,
   written by `stapel init` of the branch, `.stapel/config/process-rules.toml` and `.claude/skills/stapel/SKILL.md`.
5. The import (AC-9, AC-10; tests `process_rules::import_checks_the_id`, `process_rules::missing_and_bad_file`): RED in
   `crates/stapel-cli/tests/process_rules.rs`; GREEN in `crates/stapel-core/src/process_rules.rs`,
   `crates/stapel-core/src/records.rs` and `crates/stapel-cli/src/ledger.rs`, where `rules` only refuses a bad file
   until step 6. A coverage commit gives `records::import_appends_all_in_order` a known id in `crates/stapel-cli/tests/records.rs`.
6. The table (AC-11, AC-12, AC-13; tests `ledger_rules::rows_by_id`, `ledger_rules::quiet_needs_ids`,
   `ledger_rules::counts_per_rule_and_ticket`): RED in `crates/stapel-cli/tests/ledger_rules.rs`; GREEN in
   `crates/stapel-cli/src/ledger.rs`.
7. The texts (AC-14; test `init_process::texts_name_the_ids_and_the_answer`): RED in
   `crates/stapel-cli/tests/init_process.rs`; GREEN in `crates/stapel-cli/assets/skill.md`,
   `crates/stapel-cli/assets/agents/reviewer.md`, `crates/stapel-cli/assets/agents/drift.md`,
   `crates/stapel-cli/assets/agents/depends.md`, `crates/stapel-cli/assets/agents/spec-reviewer.md` and the installed
   files under `.claude/` that `stapel init` of the branch writes. A coverage commit adds the Id marks of step 4 to the
   compared lines in `crates/stapel-cli/tests/places.rs` and `crates/stapel-cli/tests/brief_places.rs`.

8. The lines of the person, a fix of code review round 1 (AC-1; test `answer_read::each_line_of_the_person`): RED in
   `crates/stapel-core/tests/answer_read.rs`; GREEN in `crates/stapel-core/src/answer.rs`.
9. The bullets of the skill, a fix of code review round 1 (AC-14; test `init_process::ledger_bullets_are_whole`): RED in
   `crates/stapel-cli/tests/init_process.rs`; GREEN in `crates/stapel-cli/assets/skill.md` and the installed
   `.claude/skills/stapel/SKILL.md`; `crates/stapel-core/src/attention.rs` goes back to its text on main, because step 8
   no longer uses it. After the GREEN, a coverage commit adds `answer_permit::close_keeps_its_reason` in
   `crates/stapel-cli/tests/answer_permit.rs`.

10. The other line types of the person, a fix of code review round 2 (AC-1; test
    `answer_read::system_lines_of_the_person`): RED in `crates/stapel-core/tests/answer_read.rs`; GREEN in
    `crates/stapel-core/src/answer.rs`.

11. The origins and modes, tests only, for code review round 3 (AC-1; test `answer_read::origins_and_modes`): one
    coverage commit `step 11 coverage:` in `crates/stapel-core/tests/answer_read.rs`; no code changes.
12. The long answer, tests only, for code review round 3 (AC-2; test `answer_permit::long_answer_is_recorded`): one
    coverage commit `step 12 coverage:` in `crates/stapel-cli/tests/answer_permit.rs`; no code changes.

## Review

Reviewers: spec review by `stapel-spec-reviewer`; five rounds of the criteria review during the build, whose one MEDIUM
finding (CR5) is repaired in AC-6. Code review by `stapel-reviewer`, `stapel-external-reviewer` and `stapel-drift`:

| Round | Scope | HIGH and MEDIUM inside the promise |
|---|---|---|
| 1 | steps 1 to 7 | CR1X-1: a command or a picture after the answer did not end the permit; step 8 |
| 2 | steps 1 to 9 | CR2X-1: a local command in a `system` line did not end it either; step 10 |
| 3 | steps 1 to 10 | CR3R-3: no test held the new size limit of a grant file; step 12 |
| 4 | steps 1 to 12 | CR4X-1: the last check on record had failed; the check below answers it |
| merge | the merge 3fb8172d of STP-78 | none |

The first full check failed at step 6: its RED had changed four old tests that pass without the code. The change of these
tests now stands in a commit of its own before the RED, with a `history:` line.

The full check at `3fb8172d` passes: 12 steps, 1821 tests, 0 failed, the pyramid holds; the tests ran 1045 s.

Not tried: the guard with a real session record. The hook refuses a call from the shell of an agent, and that protection
stays. The forms of the lines come from measurements on the real records; the first real use is the first ledger
decision after the merge.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 0 | 7 | 4 | 0 | defer 2, patch 9 |
| code-review | 1 | drift, external, reviewer | 0 | 2 | 12 | 0 | defer 4, no-change 5, patch 5 |
| code-review | 2 | external, reviewer | 0 | 1 | 6 | 0 | defer 3, no-change 1, patch 3 |
| code-review | 3 | external, reviewer | 0 | 1 | 4 | 0 | defer 1, patch 4 |
| code-review | 4 | drift, external, reviewer | 0 | 1 | 4 | 0 | defer 3, no-change 1, open 1 |
| code-review | merge:3fb8172d | drift, external, reviewer | 0 | 0 | 3 | 0 | open 3 |
| criteria-review | c-09cec4a0f15a | external | 0 | 0 | 1 | 0 | defer 1 |
| criteria-review | c-1cc08b22c578 | external | 0 | 0 | 3 | 0 | open 3 |
| criteria-review | c-478a61db90e1 | external | 0 | 0 | 1 | 0 | open 1 |
| criteria-review | c-73f2c03ea937 | external | 0 | 1 | 3 | 0 | defer 1, open 2, patch 1 |
| criteria-review | c-ff311cabb2fd | external | 0 | 0 | 1 | 0 | open 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 3fb8172 | 2026-12-23T15:55:56Z | pass 10 |
<!-- stapel:review:end -->

## Summary

The person answers a question dialog once: `stapel ledger add --kind decision --answer <n>` then writes the decision with
no second dialog, and the record holds the question and the answer word for word. Anything the person does after the
answer (a message, a command, a refusal) ends the permit, and the dialog of before comes with the reason. A finding now
names the rule that should have caught it by one of 36 fixed ids, the import refuses other text, and
`stapel ledger rules` prints one row for each id instead of about 310.

Decisions of the agent, for the person to overrule: all are in Decisions with the mark `agent`. The ones a person
notices most:

- An answer in the person's own words gives the dialog.
- A command such as `/model` after the answer also ends the permit.
- Old findings keep their text and count in the one row `(free text)`; no row is `quiet` until three tickets in a row have
  only ids.

Deferred, for the person:

- CR1R-1 and SR1-10 (MEDIUM and LOW, outside): nothing checks that the answered question was about the recorded decision.
  The record shows both texts.
- CR1X-8 (LOW, outside): a record to a closed ticket comes with no dialog and no sign.
- CR2X-5 (LOW): the skill does not say how the new bullet goes with the rule "no question during the build".
- CR2X-3 (LOW): a note of 50 KiB with an answer of 15 KiB is denied instead of asked.
- CR6, CR9 (LOW): the import says `at most 500 characters` also for an empty `rule_note`.
- Tests: CR2X-6, CR4X-2, DR4-1. Texts and time: CR1X-4, CR1X-9, CR3R-1, DR4-2, SR1-11.

Measures:

- Better than STP-75: 12 steps against 23 (7 planned, 5 from code review against 12), no HIGH finding against several,
  and `ticket.md` has about 41 KB against 63 KB.
- Two of the three MEDIUM findings that needed a repair were one fault, met twice: the Spec took over what
  `stapel_core::attention` counts as a message and did not list the line types of the real session records. A measurement
  of all line types before the Spec would have caught both.
- The full check ran twice to its end, about 18 minutes each; the first run failed for the history of step 6.
- Three builders appended to a file through the shell against their instructions; the results were read and kept.
