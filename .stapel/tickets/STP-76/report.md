# Report STP-76

## Decisions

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

## Spec changes

```diff
- - **Person's input**: a Question record; a typed message, as `stapel_core::attention` reads it; or a **refusal**: a
+ - **Person's input**: a Question record; a **typed line**: a `user` line that is no sidechain, no meta line, no summary of a
+   compaction and no tool result, also a command (`/…`, `!…`), an interruption and a message with only a picture, but not a
+   line whose `origin.kind` is another than `human` and not a text that starts with `<task-notification>`,
+   `<local-command-stdout>`, `<local-command-stderr>`, `<bash-stdout>` or `<bash-stderr>`; a **local command**: a `system`
+   line that is no sidechain and no meta line, with `subtype` `local_command`, whose `content` starts with `<command-name>`
+   or `<command-message>`; a **queued message**: an
+   `attachment` line that is no sidechain, of the type `queued_command` with another `commandMode` than `task-notification`, whose `origin.kind` is
+   `human` or that has no `origin.kind` (the person wrote it while the agent worked); or a **refusal**: a
- | AC-1 | WHEN `stapel_core::answer` reads a Transcript THE result is the newest Question record with its id, its questions, options and Chosen answers, or the reason why there is none: `no question dialog in this session`, `the person wrote a message after the question dialog`, `the person refused a dialog after the question dialog`, `the transcript cannot be read` (also for a line after the Question record that is not JSON, and when the last 64 MiB hold no Person's input). | `answer_read::newest_answer` |
- | AC-2 | WHEN the main agent runs `stapel ledger add --kind decision --answer <n> --note TEXT [KEY]` in a dialog mode and there is a Permitting answer `<n>` THE guard answers `allow` with the command and its grant, no dialog comes, and the command prints `recorded: decision for <KEY>`. | `answer_permit::records_without_a_dialog` |
+ | AC-1 | WHEN `stapel_core::answer` reads a Transcript THE result is the newest Question record with its id, its questions, options and Chosen answers, or the reason why there is none: `no question dialog in this session`, `the person wrote a message after the question dialog`, `the person refused a dialog after the question dialog`, `the transcript cannot be read` (also for a line after the Question record that is not JSON, and when the last 64 MiB hold no Person's input). | `answer_read::newest_answer`, `answer_read::each_line_of_the_person`, `answer_read::system_lines_of_the_person`, `answer_read::origins_and_modes` |
+ | AC-2 | WHEN the main agent runs `stapel ledger add --kind decision --answer <n> --note TEXT [KEY]` in a dialog mode and there is a Permitting answer `<n>` THE guard answers `allow` with the command and its grant, no dialog comes, and the command prints `recorded: decision for <KEY>`. | `answer_permit::records_without_a_dialog`, `answer_permit::close_keeps_its_reason`, `answer_permit::long_answer_is_recorded` |
- | AC-6 | IF the note, the key, the kind or the answer differs from what the guard judged THEN the command exits 1 with the grant mismatch of today and writes nothing; IF the ledger got a record of that question after the guard judged THEN it exits 1 with `stapel: question <n> is already recorded; run the command again without --answer`; WHEN `--answer` is absent THE dialog, its reason and the record are as before. | `answer_permit::grant_is_bound`, `records::ledger_dialog_as_before` |
+ | AC-6 | IF the note, the key or the answer differs from what the guard judged THEN the command exits 1 with the grant mismatch of today and writes nothing; IF the ledger got a record of that question after the guard judged THEN it exits 1 with `stapel: question <n> is already recorded; run the command again without --answer`; IF the kind is another than `decision` THEN the command refuses it as in AC-5, before it looks at the grant; WHEN `--answer` is absent THE dialog, its reason and the record are as before. | `answer_permit::grant_is_bound`, `answer_permit::refusals`, `records::ledger_dialog_as_before` |
- | AC-9 | WHEN `stapel findings import` reads a finding in a project with the Rules file THE `rule` is a known id, `none` or absent, and `rule_note` is absent or a text of at most 500 characters; IF not THEN it exits 2 with, after the place `<file>:<line>: ` of today, `rule: unknown id <rule>; the ids are in .stapel/config/process-rules.toml`, `rule: <id> is retired` or `rule_note: must be a text of at most 500 characters`, and imports nothing. | `process_rules::import_checks_the_id` |
+ | AC-9 | WHEN `stapel findings import` reads a finding in a project with the Rules file THE `rule` is a known id, `none` or absent, and `rule_note` is absent or a text of 1 to 500 characters; IF not THEN it exits 2 with, after the place `<file>:<line>: ` of today, `rule: unknown id <rule>; the ids are in .stapel/config/process-rules.toml`, `rule: <id> is retired` or `rule_note: must be a text of at most 500 characters`, and imports nothing. | `process_rules::import_checks_the_id` |
- | AC-14 | THE agents of `stapel init` that write findings ask for `"rule"` as an id of the Rules file or `none` and for `"rule_note"`; the skill says that the orchestrator asks for a decision of the ledger or the plan in a question dialog and records it with `--answer <n>`. | `init_process::texts_name_the_ids_and_the_answer` |
+ | AC-14 | THE agents of `stapel init` that write findings ask for `"rule"` as an id of the Rules file or `none` and for `"rule_note"`; the skill says that the orchestrator asks for a decision of the ledger or the plan in a question dialog and records it with `--answer <n>`. | `init_process::texts_name_the_ids_and_the_answer`, `init_process::ledger_bullets_are_whole` |
```

## Deferred findings

- SR1-10 LOW outside: Any answered question permits any decision when it is the newest input, whatever the question was about. A careless agent can ask an unrelated question (a button colour) and record a plan decision with a note that claims more. The record shows both texts, and the Frame lists this as not promised. The person decides whether the guard should bind the note to the question, for example by showing the question text in the record's summary in the next dialog.
- SR1-11 LOW outside: Design says the skill gets one sentence for each of `sections-agree` and `radius-tests`, 'with no new duty'. But the non-goals say 'removing or rewording a process rule', and Frame item 3 says the skill names each id beside its rule. Adding a rule sentence to the skill widens the process text beyond the promise. The person should confirm it, or the two ids should be dropped.
- CR1R-1 MEDIUM outside: A Permitting answer is any option label of any question dialog, and nothing ties the dialog to the note: an unrelated question, or the option 'No, do not record', permits --answer 1 with any note. The record stores the question and the answer, so a later reader sees the mismatch, but the guard does not stop it.
- CR1X-4 LOW inside: In dialog.rs a question with no entry in answers gives 'was answered in the person's own words: ' with an empty text, and the person's words go into the dialog reason at full length, while the note is cut to 200 characters.
- CR1X-8 LOW outside: The decision dialog shows '(closed)' when the key is a closed ticket; the permitted --answer path writes the record to a closed ticket (a mistyped KEY) with no sign to the person. Proposal: give the dialog when the ticket is closed.
- CR1X-9 LOW inside: answer::newest_answer copies the growing carry with each new 1 MiB block, so one transcript line of tens of MiB is copied about n^2/2 times (about 450 MiB for 30 MiB). The result is correct but slow in the hook.
- CR2X-3 LOW inside: answer_decision calls plan_ledger_with with the answer before it issues the grant. When the note and the answer object together pass the 64 KiB of a journal line, the guard denies instead of asking. Failing case: a 50 KiB note with a 15 KiB answer is denied, while the same command without --answer gets the dialog.
- CR2X-5 LOW inside: Rule 2 of the skill says that at the levels all and close the orchestrator asks no question after the Frame, except intent_gap and a HIGH finding after round 2. The new bullet tells it to ask the person in a question dialog for a ledger or plan decision. The text does not say which wins during a build.
- CR2X-6 LOW inside: The old tests bad_lines_and_last, marks_quiet_rules and orders_keys_by_number delete the Rules file first, so the notice of skipped lines and the key order are tested only for a project without the file. The Id mark measures-after-close stands after the tokens sentence, while the text of the rule also asks to compare the counts per rule.
- CR6 LOW inside: AC-9 now accepts rule_note of 1 to 500 characters, so an empty note is refused, but the error still reads 'rule_note: must be a text of at most 500 characters', which is misleading for an empty note.
- CR9 LOW inside: AC-9 says rule_note is a text of 1 to 500 characters, but the error text it names is still 'rule_note: must be a text of at most 500 characters', which does not state the lower bound for an empty note. Other changes found no departure from the Contract.
- CR3R-1 LOW inside: The comment on MAX_FILE in crates/stapel-core/src/grant.rs says that JSON may write one payload byte in up to six bytes. The payload is already JSON, so no raw control byte occurs in it and the real worst case is about two times 16 KiB; the limit covers it. Only the comment is wrong.
- CR4X-2 LOW inside: No test holds an answer object of exactly 16384 or 16385 bytes, so a change of the check object.len() > MAX_PAYLOAD in dialog.rs to >= would pass every test.
- DR4-1 LOW inside: process_rules::parse checks an id as 2 to 40 characters, a letter first, only a-z, 0-9 and -, and a text that is not blank; process_rules::missing_and_bad_file does not test the lengths 1, 2, 40 and 41, the first character, the case or a text of only blanks. A looser check would pass every test.
- DR4-2 LOW outside: Two behaviours of the diff have no criterion: the guard denies --answer with a bad value or an unusable kind with the words of AC-5, and hook.rs gives the allow of a ledger record its own reason text. The tests cover both, but no criterion asks for them.
