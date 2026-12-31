# Report STP-86

## Decisions

- 2026-12-30: Assumption (agent): 5.15c stays one ticket, as 5.15b by the decision of the person. It fits in 12 steps, the limit, and the
  commands (steps 11 and 12) are the part that can leave without harm to the rest.
- 2026-12-30: Decision (agent): the type of the record is in `stapel-core`, because five of its readers are there or are called from there.
- 2026-12-30: Decision (agent): the type covers the JSON object and gives its fields by methods. Rejected: a struct that serde reads,
  because a record with one odd field would then be lost as a whole, and today each reader looks at its own fields only.
- 2026-12-30: Decision (agent): the readers keep their different rules (table Readers). To make them one changes which check
  permits a close or gives a cached step, and that is a change of behaviour.
- 2026-12-30: Decision (agent): `check.rs` and `config.rs` stay where they are, beside a folder of the same name. Rejected: `mod.rs`, because
  git then shows a renamed file, and a parallel ticket that changes the old path meets a conflict in the whole file.
- 2026-12-30: Decision (agent): the arguments are types of clap in the modules. Rejected: a registry that modules fill at the start, because
  the compiler then does not see a command that is missing in the dispatch.
- 2026-12-30: Decision (agent): the type names of the config sections stay, because a TOML error prints them (`expected struct Check`).
- 2026-12-30: Decision (agent): the tests that guard the moves come in the two commits `coverage:` of steps 1 and 2, as in STP-85. They pass
  before the code, so they have no RED.
- 2026-12-30: Assumption (agent): a criterion of a step marked `Refactor:` names old tests that guard the behaviour, as STP-83 says.

## Spec changes

none

## Deferred findings

- R1-3 LOW inside: `prepare` builds a temporary `Runner` to call `header`, `tool_line` and `pin`, then drops it, and `run_turn` builds a second one. Today this is safe, because `pin` only reads and `CheckLog::new` writes nothing. If a `pin` ever sets `outside`, `prepared` or the log, the second `Runner` loses that state silently. No comment on `Runner::of` or on `prepare` says so, and no test covers it.
- X1-8 LOW outside: Promise item 2 says that one type knows the field names and every reader uses it. The layout test checks only the text `runs.jsonl`. A new reader that opens `check_record::path_in(dir)` and takes `v["result"]` from its own JSON passes. Proposal: keep `path_in` and `FILE` for the callers that need them, listed in the test, or check that no other file parses the lines.
- R2-1 LOW inside: The order of `end` against `steps_truncated` and `history_truncated` in the record is not pinned. refactor_suite::record_order case 2 has no `end`, because its ticket is not closed. The golden `== closed ==` has `end` but no truncation field. Failing case: in check/record.rs move `record.end(end)` after `record.steps_truncated()`, or before `record.history_truncated()`. A closed ticket with more than 200 steps then writes `steps_truncated` before `end`, and every named test stays green. ORDER lists `end` before `steps_truncated`, but no test sees both fields in one record.
- R2-2 LOW inside: cli::wrong_calls reaches none of the glue that turns a plain `Result<(), String>` into exit 1 with `stapel: <msg>`. This glue is new in close::command, ok::command, page::command, status::command and the tokens add, import, session and report arms. Every call in its list ends in a clap error, or in a command that already returns Fail (ledger, answer). Failing case: a typo that makes `ok::command` return `Fail::refused` (exit 2) instead of `Fail::from` (exit 1) for `stapel ok x` in a bare folder is not seen by wrong_calls. Only older tests, outside the Test plan of the ticket, might see it. AC-9 says the exit code stays for every command.
- R2-3 LOW inside: check/steps.rs builds a StepRecord for every step, so step_key (a `git show` and a hash) is computed for steps past 200. The old code did that only while `steps_json.len() < MAX_STEPS`. Output and record are the same, because record.rs takes the first 200 and sets `steps_truncated` from the full count. The change is only the extra git calls for a ticket with more than 200 steps, and no test or comment names it as a decision.
- R2-4 LOW inside: odd_records tests the Strict reader of the check line only through `stapel status`. `stapel next` and `stapel close` share the function `checkstate::current` by code, and the spec table lists them as readers, but no case runs them with an odd record. A future split of the two readers would pass. Failing case: `close` takes a `head` of 41 hex digits. Residual risk only; by reading, all three go through `current_skipping`.
- X2-2 LOW inside: AC-7 says that the order of the project commands, the guards, the pyramid guard and the target point stays, but none of its four named tests pins an order between these parts. check_guards::exit_code_guards pins project before guards but AC-7 does not name it. I found no test that pins guards before pyramid before target point. Case: check/guards.rs runs the pyramid guard or the target point before the guards; the output order changes, the record keeps its field order, and the named tests pass. By reading, the code has the old order. Fix: one test with all four parts that compares the positions of their lines, and exit_code_guards named in AC-7.
- X2-3 LOW inside: The release order (slot, copy, lock) is observed only for a check that passes, where the fields of the struct Prepared decide it. At a refusal after the copy is made, the locals of `prepare` decide it, and late_refusal_frees_all sees only the state after the process. Case: `_lock` declared after `wt` in prepare: the lock is free while the copy is still being removed, and both tests pass. By reading, the order of the locals is right today.
- X2-4 LOW inside: commands_have_one_form reads only the enum and the arms of the first `match cli.command {`. Case 1: command logic put in `fn main` before or after that match is not reported. Case 2: a field without `#[arg` added to `struct Cli` is not reported. Neither layout test sees them while main.rs stays below its size limit. The real main.rs has neither.
- X2-5 LOW inside: cli::wrong_calls has no case 'one argument too many' for `pyramid set`, `hook post-tool-use`, `hook session-start`, `hook subagent-stop` and `hook session-end`, while the Test plan row and AC-9 speak of every command and subcommand. Case: one of these gets an extra positional argument that is hidden from help; no golden changes.
- X2-6 LOW inside: Three neighbour pairs of the record order are in neither record_order nor the golden check_record.txt: `pyramid` before `ticket_kind`, `end` after the `_truncated` fields and `history`, and the fields of a refactor record under junit. Case: `end` written before `history` in record.rs; both tests pass because no case has both fields. By reading, the order equals the old code.
- R4-1 LOW inside: stapel-testkit has two direct lookups of the test executable: test_binary_path and grammar_library, which still calls std::env::current_exe() itself. grammar_library could call test_binary_path(). This is a duplicate, not a failing case.
- XM-1 LOW inside: Two module comments give the wrong place after the split. crates/stapel-cli/src/before.rs:2 says that check.rs starts the before run; it is started in check/suite.rs. crates/stapel-cli/src/check_run/mod.rs:2 says that the deadline, the log and the judgment of a step stay in check.rs; the log is in check/log.rs and the judgment in check/steps.rs. No behaviour is wrong.

## Changed old tests

old tests: 4 changed
  crates/stapel-cli/tests/runner_names.rs by b679f7a: the record has a field named for the default runner, now in check_record.rs, so runner_names gets one allowed line for it
  crates/stapel-cli/tests/runner_names.rs by a627f32: the allowed line of the starter example `# runner = "junit"` moved to config/check.rs; only its file changed in runner_names.rs
  crates/stapel-cli/tests/check_queue.rs::copy_goes_before_the_lock by 5df9ccf: the test of step 14 compares resolved paths; no old test changes
  crates/stapel-cli/tests/check_queue.rs::copy_goes_before_the_lock by 885c4af: the lookup of the test binary moves to stapel-testkit; no old test changes
