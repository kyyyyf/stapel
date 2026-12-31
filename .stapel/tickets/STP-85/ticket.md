# STP-85 — One interface of a runner: cargo and junit behind it, and one reader of the libtest output

## Description

Source: `docs/PLAN.md`, phase 5, item 5.15b (ledger 2026-12-22 and 2026-12-23), and the deferred findings CX1-3, CX3-1, CX3-2,
CR3-1 and CR3-2 of STP-78. It comes before 5.9 (any Rust project), 5.10 (TypeScript) and 5.12 (Python), which each add to a runner.
Lane C: this spec was written while STP-83 was built. The build waits for the close of STP-83: this ticket is of the kind that
STP-83 adds, and both change the same files.

### Frame

**Problem.** What stapel knows about a runner is spread over its source: the word junit stands in the code of 17 files, and the path
`crates/<dir>/tests/<file>.rs` in five. A third language would add a branch at each place, and one that is forgotten judges its
tests by the rules of cargo. The output of libtest has two readers with different rules: one drops the results of a second
failing run, so `stapel check` names only a part of the failing tests.

**Plan item:** 5.15b.

**Kind:** refactor

**Risk tags:** `guard` (the code that judges RED and GREEN moves), `interface` (the lines of `stapel check` for a failing suite).

**Non-goals.** A new runner, language or test layout (5.9, 5.10, 5.12); suites under junit; the split of `check.rs` by its stages,
of `config.rs` and of `main.rs` (5.15c); the one wrapper for child processes (5.15d); the language adapters of the index; a new
key of `stapel.toml`.

**Promise (closed list).**

1. One interface. The rules of a runner (its keys, where its tests are, how they are found, what is code, how they are run and
   counted) stand in the runner modules, one for cargo and one for junit. Other source files ask the interface and name no runner.
2. Unchanged behaviour. For both runners every output, exit code, record and refusal stays as it is, except item 3.
3. One reader of the libtest output for `stapel check`, `stapel suite` and `stapel pyramid --time`. It changes three things: a failing
   suite of several cargo runs names the failing tests and the slowest files of all runs; a result summary inside the captured
   output of a test or on the standard error is not counted; the text of a failing test is whole in the rare cases CX3-1, CX3-2 and CR3-1 of STP-78.
4. The two missing tests CX1-3 and CR3-2 of STP-78.

**Not promised.** The same names and signatures inside the crates; a captured closing list with the names and counts of its own test file
and no `running` line before it; a lost result line and wrong counts at once; the captured text of a failing test
whose result line is broken, in `stapel check`.

**Prior art.** STP-28 (the junit runner), STP-54 (the junit pyramid), STP-63 (the runs of 500 names), STP-78 (the reader of
Messages, three review rounds), STP-81 (the old binary as the oracle), STP-83 (the kind). The adapters of `crates/stapel-index`
have the same form for languages: one table, and callers that name no language.

**Size.** About 1500 source lines move, 400 are new, and 500 test lines are new; 12 Plan steps, the limit. When a step must be
added before the code review, steps 11 and 12 go into a ticket of their own by a new decision of the person. Route: full, auto (risk tags).

<!-- stapel:places:begin -->
- places: 23 indexed, 0 unknown, 7 new, 0 not indexed
- new: crates/stapel-core/src/runners/mod.rs
- new: crates/stapel-core/src/runners/cargo.rs
- new: crates/stapel-core/src/runners/junit.rs
- new: crates/stapel-core/src/libtest.rs
- place: crates/stapel-core/src/lib.rs
- place: crates/stapel-core/src/config.rs
- place: crates/stapel-core/src/checkstate.rs
- place: crates/stapel-core/src/steps.rs
- place: crates/stapel-core/src/outcomes.rs
- place: crates/stapel-core/src/build_inputs.rs
- place: crates/stapel-core/src/runner.rs
- place: crates/stapel-core/src/refactor.rs
- new: crates/stapel-cli/src/check_run/mod.rs
- new: crates/stapel-cli/src/check_run/cargo.rs
- new: crates/stapel-cli/src/check_run/junit.rs
- place: crates/stapel-cli/src/check.rs
- place: crates/stapel-cli/src/before.rs
- place: crates/stapel-cli/src/test_kinds.rs
- place: crates/stapel-cli/src/plan_kinds.rs
- place: crates/stapel-cli/src/upkeep.rs
- place: crates/stapel-cli/src/suites.rs
- place: crates/stapel-cli/src/init.rs
- place: crates/stapel-cli/src/spec_check.rs
- place: crates/stapel-cli/src/lint.rs
- place: crates/stapel-cli/src/unnamed.rs
- place: crates/stapel-cli/src/pyramid.rs
- place: crates/stapel-cli/src/index.rs
- place: crates/stapel-cli/src/next.rs
- place: crates/stapel-cli/src/main.rs
- place: crates/stapel-cli/src/libtest_output.rs
- radius: 49 dependent, 1 unit, 18 test, 104 system

```
unit crates/stapel-cli/src/table_props.rs
system crates/stapel-cli/tests/answer.rs
system crates/stapel-cli/tests/answer_permit.rs
system crates/stapel-cli/tests/attention.rs
system crates/stapel-cli/tests/brief.rs
system crates/stapel-cli/tests/brief_places.rs
system crates/stapel-cli/tests/build_permit.rs
system crates/stapel-cli/tests/cargo_lock.rs
test crates/stapel-cli/tests/check.rs
system crates/stapel-cli/tests/check_cache.rs
system crates/stapel-cli/tests/check_failing.rs
system crates/stapel-cli/tests/check_guards.rs
system crates/stapel-cli/tests/check_history.rs
system crates/stapel-cli/tests/check_history_reason.rs
system crates/stapel-cli/tests/check_junit.rs
system crates/stapel-cli/tests/check_levels.rs
system crates/stapel-cli/tests/check_node.rs
system crates/stapel-cli/tests/check_project.rs
system crates/stapel-cli/tests/check_queue.rs
system crates/stapel-cli/tests/check_spec.rs
system crates/stapel-cli/tests/check_target_change.rs
test crates/stapel-cli/tests/check_times.rs
system crates/stapel-cli/tests/cli.rs
system crates/stapel-cli/tests/cli_config.rs
system crates/stapel-cli/tests/close.rs
system crates/stapel-cli/tests/close_agent.rs
test crates/stapel-cli/tests/close_delta.rs
system crates/stapel-cli/tests/close_ledger.rs
system crates/stapel-cli/tests/close_report.rs
system crates/stapel-cli/tests/closed_pipe.rs
system crates/stapel-cli/tests/contract.rs
test crates/stapel-cli/tests/criteria_review.rs
system crates/stapel-cli/tests/decisions.rs
system crates/stapel-cli/tests/depends.rs
system crates/stapel-cli/tests/e2e_cargo.rs
system crates/stapel-cli/tests/export.rs
system crates/stapel-cli/tests/flow.rs
system crates/stapel-cli/tests/grammar_build.rs
system crates/stapel-cli/tests/guard_forms.rs
system crates/stapel-cli/tests/guard_programs.rs
```
- left out: 132 of 172 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-29: Decision (person): 5.15b stays one ticket of 12 steps. Rejected: a ticket for the interface and one for the reader.
- 2026-12-29: Decision (agent): the interface has two halves. The rules that need only git and text are in `stapel-core`; the runs,
  which need the check copy and the log, are in `stapel-cli`. One trait in `stapel-core` would pull the log and the printing into it.
- 2026-12-29: Decision (agent): a trait with one type for each runner. Rejected: an enum with a `match` in each function, because a
  new runner would again change every function.
- 2026-12-29: Decision (agent): a test reads the source and fails when a line outside the runner modules names junit or holds the text
  `"cargo"`. Without it the branches come back with the next ticket. A line is allowed by itself with a reason, never a whole file (SR1-7).
- 2026-12-29: Decision (agent): the end of a Message is found by the counts that libtest prints, not by the headings of a later
  file. The three rare cases of STP-78 come from the search in later files.
- 2026-12-29: Decision (agent, SR1-1, SR1-3): a nested run inside a Message is skipped by its own `running` line. Rejected: to look at what
  follows a list, because the text of a `harness = false` target then hides the own list and a later file wins.
- 2026-12-29: Decision (agent, SR1-4): the reader finds the lines, and each command keeps its rule for what a line means (F-9).
- 2026-12-29: Decision (agent): the rule of today stays as the last resort when no list agrees with the counts, because a child
  process can break a `running` line, and because outputs in old tests have wrong counts.
- 2026-12-29: Decision (agent): the missing tests and the tests that guard a move come in the one commit
  `coverage:` of step 1. In a Marked step such a commit would close the step before its move (SR2-2).
  They pass before the code, so they have no RED.
- 2026-12-29: Decision (agent): an unknown runner name in a raw `stapel.toml` keeps its different readings of today (F-8 in the
  Design). To make them one is a change of behaviour.
- 2026-12-29: Assumption (agent): a criterion of a step marked `Refactor:` names old tests that guard the behaviour, as STP-83 says.
- 2026-12-31: Decision (agent): `crates/stapel-cli/src/libtest_output.rs` stays and holds only the limits of a Message for `stapel suite`.
  The closed ticket STP-78 names the file, and the ticket lint refuses a missing path; a closed ticket and an old test stay as they are.
- 2026-12-31: Decision (agent, X1-1, X1-2, R1-1): a step run and `stapel pyramid --time` read their output as that of one test file, by the
  rule of today. The table of ends changed step outcomes there: `Failed` became `unverified`. The four old tests of `check.rs` that
  commit 74781913 changed get their old text back.
- 2026-12-31: Decision (agent, X2-1): each cargo run of the suite of `stapel check` is read by the rule of today too. Cargo stops at the first
  failing test file there, so the rule is exact for one run; the fault of today came from the joined runs, and they stay apart (AC-17).
  A run in which this rule loses a failing output, as in `check_failing::failures_of_two_runs`, is read by the table of ends.
- 2026-12-31: Decision (agent, X3-1, X3-2): the names of the last Closing list tell such a run, not the number of lines `running`. A real run
  of cargo 1.100.1 showed two failing outputs for one `Doc-tests` line, and a target with `harness = false` prints no line `running`.
- 2026-12-31: Decision (agent, X3-3): the limit of 12 Plan steps in the Frame is for the time before the code review. The steps 13 to 17 fix
  findings of the review and stay in this ticket.

## Spec

Terms:

- **Runner**: the value of `[check] runner`, `cargo` or `junit`.
- **Runner modules**: `crates/stapel-core/src/runners/` (the rules) and `crates/stapel-cli/src/check_run/` (the runs), each with
  `mod.rs`, `cargo.rs` and `junit.rs`.
- **File output**: what libtest prints for one test file, from its line `running <n> tests` to the next such Own line.
- **Message**: the captured output of a failing test, after its heading `---- <name> stdout ----`, as in STP-78. A heading of a name that
  has no line `FAILED` in the same File output opens no Message.
- **Own line**: a line of the output that is in no Message.
- **Closing list**: a line `failures:`, then indented names, then `test result: FAILED`.
- **Nested run**: the lines of a Message from a line `running <n> tests` to its line `test result:`. Read in order, up to the list that
  ends the Message, a line `test result:` closes the innermost open run whose `<n>` is the sum of its tests, and the runs opened inside
  it. A run that no line closes does not count.
- **Agreeing list**: a Closing list after the heading of a Message, in no Nested run, that fits the File output of the heading. Its result
  line has as many failed tests as the list has names, and its tests add up to the `<n>` of the File output. The list has every name
  with a line `FAILED` in the File output, and at most as many other names as result lines are lost. Lost is `<n>` less the lines with the result
  `ok`, `FAILED` or `ignored`; when there are more such lines than `<n>`, no list agrees.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a `stapel.toml` with `[check]` is read THE runner module checks its keys and gives its defaults, with the messages of today; an unknown runner is refused as today. | `core::config::check_section_is_validated`, `core::config::junit_check_keys`, `core::config::rejects_bad_junit_keys`, `core::config::messages_of_the_runner_keys` |
| AC-2 | WHEN a command needs the rule file, the mark file, the trusted key or the check workflow of the runner THE runner module names it, and the output stays as today. | `pyramid_junit::rule_file_by_runner`, `init_workflow::junit_setup_step`, `spec_links::runner_data`, `trust::runs_wait_for_trust`, `pyramid_propose::unknown_runner_detects_as_cargo` |
| AC-3 | WHEN the step tests of a RED commit are read THE commands `stapel check --list` and `stapel lint` find, name and sort them as today, under both runners. | `check::list_finds_added_and_changed_tests`, `check_junit::step_tests_from_the_red_commit`, `lint::lint_under_junit` |
| AC-4 | WHEN a step is judged from the history THE outcome, the reason and the notes stay as today, under both runners. | `check::outcome_order_and_static_outcomes`, `check::outcome_tests_changed_after_red`, `check_junit::tests_changed_under_junit`, `check_junit::history_outcomes_under_junit` |
| AC-5 | WHEN a commit of the ticket changes a build input or an old test THE blocked steps, the listed tests and the reasons stay as today, under both runners. | `check::helper_change_is_unverified`, `check_junit::build_input_change_is_unverified`, `refactor::changed_old_test_needs_a_reason`, `refactor::junit_old_tests` |
| AC-6 | WHEN the runner is `cargo` THE steps, the suite, the before run, the project commands and the guards run with the arguments, the environment, the log and the time limit of today. | `check_times::log_holds_every_run`, `check_levels::suite_exclude`, `check_project::cargo_commands_share_the_target`, `check::outcome_unverified_on_timeout_and_stale_lock`, `refactor_suite::lost_test` |
| AC-7 | WHEN the runner is `junit` THE steps, the suite, the before run, the project commands and the guards run and are judged as today. | `check_junit::suite_runs_the_whole_command`, `check_junit::report_shape_is_unverified`, `check_project::junit_and_full_run_the_commands`, `refactor_suite::junit_before_and_after` |
| AC-8 | WHEN `stapel pyramid` counts the tests, or runs them with `--time`, THE numbers and the lines stay as today, under both runners. | `pyramid_time::runs_per_pair_and_target`, `pyramid_time::junit_times`, `pyramid_junit::report_text`, `pyramid_time::broken_result_line` |
| AC-9 | IF a line of `crates/*/src` outside the runner modules and the test helpers `crates/stapel-testkit` holds the word junit or the text `"cargo"` in its code and is not on the list of allowed lines THEN a test fails and prints the file and the line; an allowed line that the source no longer has fails it too. | `runner_names::only_runner_modules_name_junit` |
| AC-10 | IF the rule file of cargo is there but is not UTF-8 THEN `stapel init` writes no suite workflow and warns with the name of the file. | `init_suites::unreadable_rule_file` |
| AC-11 | WHEN `[ci] check_install` changes and `stapel init` runs again under junit THE junit form of the check workflow is updated. | `init_workflow::check_install_changes_junit` |
| AC-12 | WHEN a RED has tests in the folders `a` and `a-b` of `crates` THE command `stapel check --list` prints those of `a` first. | `check::list_order_of_folders` |
| AC-13 | WHEN the captured output of a step test holds a Closing list with the name of that test and more text after it THE state of the test is `Failed`, as today. | `check::captured_list_of_the_same_name`, `check::nested_failures_in_a_step_run` |
| AC-14 | WHEN a Message holds two Nested runs in which a test with its own name fails, also with the counts of its own file, THE command `stapel suite` prints the whole Message and counts no nested result line. | `suites::two_nested_runs_with_the_own_name` |
| AC-15 | WHEN a result line of a file is lost, and in a later file a test with the name of the open Message fails with no output, THE command `stapel suite` ends the Message at the Closing list of its own file and counts the files between. | `suites::shared_name_without_output` |
| AC-16 | WHEN several Closing lists follow a heading THE reader takes the one that the table of ends gives. | `suites::end_of_a_message`, `check::many_captured_lists`, `suites::names_grow_after_a_message` |
| AC-17 | WHEN tests fail in more than one cargo run of the suite THE command `stapel check` names the failing tests of each run in `failing:` and in the record, and `slowest:` has the files of each run. | `check_failing::failures_of_two_runs` |
| AC-18 | WHEN a Message or the standard error holds a line `test result:` THE counts of the suite in `stapel check` leave it out. | `check_failing::nested_summary_is_not_counted`, `check_failing::nested_failures_in_the_suite`, `check_failing::two_outputs_of_the_doc_tests`, `check_failing::target_without_a_running_line` |
| AC-19 | WHEN a test with `#[should_panic]` fails in the suite THE line `failing:` of `stapel check` shows its name with ` - should panic`, as today. | `check_failing::should_panic_name_stays` |

The end of an open Message (AC-16) is the first row that fits. A heading of a name that failed later in the same file ends the
Message before that, as today.

| Row | Lists after the heading | The Message ends at |
|---|---|---|
| 1 | an Agreeing list with the open name | the first such list |
| 2 | none; the rule of STP-78 finds a list: the one with exactly the failed names, or the first with the open name when no exact one follows before the next heading of that name in a later file | that list |
| 3 | none of these | the end of the output |

The table is for an output that can hold several test files. A step run and a run of `stapel pyramid --time` have one test file, and the
caller says so: there the lines from the first heading to the last line `failures:` are no Own lines, as today. Each cargo run of the suite
of `stapel check` is read in the same way, because cargo stops there at the first failing test file. Only when the last
Closing list has a name with no line `FAILED` in that reading, the run has the failures of several outputs, and the table is for it. Rustdoc
prints two outputs for one crate of edition 2024, and both can fail.

### Guarantees

- **Promised:** item 1 by AC-1 to AC-9; item 2 by AC-1 to AC-8, AC-12, AC-13 and AC-19; item 3 by AC-14 to AC-18; item 4 by AC-10 and AC-11.
- **Not promised:** the Frame's list.
- **After the merge:** nothing to run in a project; no file that `stapel init` writes changes.

## Test plan

New tests go into the files of `crates/stapel-cli/tests/` that hold the old ones, and one new file `crates/stapel-cli/tests/runner_names.rs`.
The fixtures are temporary repositories with the fake cargo of `tests/common` or a fake junit command; no real build starts.
Light tests through `stapel cargo` with `-j 4` and `--test-threads=4`: the targets that the criteria name, and in the steps that
change their code also `check_cache`, `check_history`, `check_history_reason`, `check_guards`, `check_node`, `hook_post`, `next`,
`next_points`, `history_speed`, `plan_kinds`, `pyramid`, `pyramid_propose`, `pyramid_set`, `pyramid_target`, `radius_unnamed`,
`trust`, `refactor_suite` and, in `crates/stapel-core/tests/`, `config`, `red_fails_closed`, `rust_tests` and `ts_tests`. The full suite runs
in `stapel check`. Before each GREEN and each commit `refactor:` also `ticket_drift` (the ticket lint) and `fixtures` (the private-data test).

No old test changes. An old test that must change is a sign of changed behaviour: the builder stops and reports it. The four old tests that step 12
changed have their old text again since the steps 13 and 14.

| Category | Cases | Tests |
|---|---|---|
| Keys | the old tables of good and bad keys for both runners, no `[check]`, an unknown runner; the whole text of each message | `core::config::check_section_is_validated`, `core::config::junit_check_keys`, `core::config::rejects_bad_junit_keys`, `core::config::messages_of_the_runner_keys` |
| Files of a runner | the rule file, the mark file, the trusted key and the workflow for each runner; an unknown name in `stapel pyramid propose` | `pyramid_junit::rule_file_by_runner`, `init_workflow::junit_setup_step`, `spec_links::runner_data`, `trust::runs_wait_for_trust`, `pyramid_propose::unknown_runner_detects_as_cargo` |
| Step tests | added, changed, renamed and moved tests; the names in the lint | `check::list_finds_added_and_changed_tests`, `check_junit::step_tests_from_the_red_commit`, `lint::lint_under_junit` |
| Order | folders `a` and `a-b`, where the order by path differs from the order by folder | `check::list_order_of_folders` |
| History | each outcome in its order; protected files under both runners | `check::outcome_order_and_static_outcomes`, `check::outcome_tests_changed_after_red`, `check_junit::tests_changed_under_junit`, `check_junit::history_outcomes_under_junit` |
| Build inputs | a changed helper, an input glob, the changed old tests | `check::helper_change_is_unverified`, `check_junit::build_input_change_is_unverified`, `refactor::changed_old_test_needs_a_reason`, `refactor::junit_old_tests` |
| Runs under cargo | the log of each run, the exclusions, the target folder, the time limit, the lost tests | `check_times::log_holds_every_run`, `check_levels::suite_exclude`, `check_project::cargo_commands_share_the_target`, `check::outcome_unverified_on_timeout_and_stale_lock`, `refactor_suite::lost_test` |
| Runs under junit | the command with and without a file; bad reports; the project commands; the before run | `check_junit::suite_runs_the_whole_command`, `check_junit::report_shape_is_unverified`, `check_project::junit_and_full_run_the_commands`, `refactor_suite::junit_before_and_after` |
| Pyramid | the runs for each kind and target; the cases of the report | `pyramid_time::runs_per_pair_and_target`, `pyramid_time::junit_times`, `pyramid_junit::report_text` |
| Names of a runner | the source of this repository; made-up files: junit in code, in a string, in an identifier with another case, in a comment (allowed); a branch on `"cargo"`; an allowed line, a second line in the same file, an allowed line that is gone | `runner_names::only_runner_modules_name_junit` |
| Rule file | bytes that are not UTF-8 | `init_suites::unreadable_rule_file` |
| Workflow | `check_install` added, changed and removed under junit | `init_workflow::check_install_changes_junit` |
| Captured list | a nested File output with the same name and counts and text after it, at RED and at GREEN; the text of an old lock file | `check::captured_list_of_the_same_name`, `check::captured_output_and_stderr_do_not_judge` |
| Nested runs | two with the own name and counts, one after the other and one in the other; a closing list with no `running` line, then a nested run (CX3-1); a nested heading of the own name | `suites::two_nested_runs_with_the_own_name` |
| Lost line | a text before `test` and one before `FAILED`; the later test with and without output; a passing file between | `suites::shared_name_without_output` |
| One file | a step run: two failing names of the file in a nested run; a finished run of the own name, then a killed one; no closing list. `--time`: a broken result line, then `test t ... ok` in the captured output | `check::nested_failures_in_a_step_run`, `pyramid_time::broken_result_line` |
| Many lists | a Message with 20000 captured lists that hold the open name, then an exact list whose counts do not fit the file; the end of the Message and a time limit | `check::many_captured_lists` |
| End of a Message | each row of the table; ignored and measured tests; one and two lost lines; a name too many; more results than `<n>`; an open run, then a file with its count; `harness = false` text between like files | `suites::end_of_a_message` |
| Several runs | 501 members: a failing test in each run, in the second only, and with the same name in both; the slowest files | `check_failing::failures_of_two_runs` |
| Nested summary | a nested summary with passed and one with failed tests; a summary on the standard error of a passing suite | `check_failing::nested_summary_is_not_counted` |
| Nested failures in the suite | one failing file whose first Message holds a nested run with two failing names of the file, its list and its summary, then `running 1 test` and `test zz ... FAILED`; the lines `failing:` and `slowest:`, the counts and the record | `check_failing::nested_failures_in_the_suite` |
| Doc tests | the real output of rustdoc for one crate: a merged run and a standalone run, a failing test in both, one marked `compile_fail`; the counts and `failing:` | `check_failing::two_outputs_of_the_doc_tests` |
| No line `running` | a target with `harness = false`, then the file of the row above with nested failures; `failing:`, `slowest:` and the counts | `check_failing::target_without_a_running_line` |
| Names that grow | a Message, then a glued `running` line, so that the next file adds failed names to the same File output; a captured list with the old names in the next Message | `suites::names_grow_after_a_message` |
| Should panic | a failing test with `#[should_panic]` beside another failing test | `check_failing::should_panic_name_stays` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `pyramid_junit::rule_file_by_runner`, `spec_links::runner_data`, `check::list_finds_added_and_changed_tests`, `check_junit::step_tests_from_the_red_commit`, `lint::lint_under_junit`, `check::outcome_order_and_static_outcomes`, `check_junit::tests_changed_under_junit`, `check_junit::history_outcomes_under_junit`, `check::helper_change_is_unverified`, `check_junit::build_input_change_is_unverified`, `refactor::changed_old_test_needs_a_reason`, `refactor::junit_old_tests`, `refactor_suite::lost_test`, `refactor_suite::junit_before_and_after`, `trust::runs_wait_for_trust`, `pyramid_propose::unknown_runner_detects_as_cargo`, `check::outcome_unverified_on_timeout_and_stale_lock`, `check_failing::should_panic_name_stays`, `check_times::log_holds_every_run`, `check_levels::suite_exclude`, `check_project::cargo_commands_share_the_target`, `check_junit::suite_runs_the_whole_command`, `check_junit::report_shape_is_unverified`, `check_project::junit_and_full_run_the_commands`, `pyramid_time::runs_per_pair_and_target`, `pyramid_time::junit_times`, `init_suites::unreadable_rule_file`, `check::list_order_of_folders`, `check::captured_list_of_the_same_name`, `check::captured_output_and_stderr_do_not_judge`, `suites::two_nested_runs_with_the_own_name`, `suites::shared_name_without_output`, `suites::end_of_a_message`, `check_failing::failures_of_two_runs`, `check_failing::nested_summary_is_not_counted`, `check::nested_failures_in_a_step_run`, `pyramid_time::broken_result_line`, `check_failing::nested_failures_in_the_suite`, `check_failing::two_outputs_of_the_doc_tests`, `check_failing::target_without_a_running_line`, `suites::names_grow_after_a_message` |
| system | golden | `check::outcome_tests_changed_after_red`, `init_workflow::junit_setup_step`, `init_workflow::check_install_changes_junit`, `pyramid_junit::report_text` |
| library-api | example | `core::config::messages_of_the_runner_keys`, `core::config::check_section_is_validated`, `core::config::junit_check_keys`, `core::config::rejects_bad_junit_keys`, `runner_names::only_runner_modules_name_junit`, `check::many_captured_lists` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `[check] runner` | word | — | no key: `cargo` | another word: refused as today | exact, lower case | `core::config::rejects_bad_junit_keys` |
| Standard output of a run | text of libtest | 0 / 16 MiB kept, as today | no result | the causes of today | whole lines | `suites::end_of_a_message` |
| Standard error of a suite run | text of cargo | 0 / 16 MiB kept, as today | as today | — | the causes of today only; no counts from it | `check_failing::nested_summary_is_not_counted` |
| `running <n> tests` | whole number | 0 / not bounded | no number: not such a line | a broken line: rows 2 and 3 | exact | `suites::end_of_a_message` |
| Counts of `test result:` | whole numbers | 0 / not bounded | no Agreeing list | no Agreeing list | exact | `suites::end_of_a_message` |
| Names of a ticket suite | list | 0 / 500 for each run | the run of today with no name | — | exact | `check_failing::failures_of_two_runs` |
| Source line | Rust text | 0 / not bounded | clean | not UTF-8: the test fails | junit in any case, `"cargo"` exact, outside line comments | `runner_names::only_runner_modules_name_junit` |
| Rule file | TOML text | 0 / not bounded | read as today | not UTF-8: a warning and no suite workflow | bytes | `init_suites::unreadable_rule_file` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | history shape: merges, rebased, squashed, amended | the calls of today move and do not change | `check_junit::history_outcomes_under_junit` |
| git | shallow clone; object format; detached HEAD; linked worktrees; submodules | as today | not promised |
| git | paths with spaces, glob characters or non-UTF-8 bytes; renames | as today | `check::list_finds_added_and_changed_tests` |
| git | control bytes in messages; dirty tree; configuration and hooks | as today | not promised |
| cargo | several packages; package name and folder name differ | the package is read from the manifest, as today | `check::list_order_of_folders` |
| cargo | custom targets, `harness = false` | its text between two files changes no Message | `suites::end_of_a_message` |
| cargo | `.cargo/config.toml`; environment; another cargo on `PATH` | as today | `check_times::log_holds_every_run` |
| cargo | `Cargo.lock` out of date; offline | the messages of today | `check::captured_output_and_stderr_do_not_judge` |
| cargo | build scripts and `include!` | as today | `check::helper_change_is_unverified` |
| cargo | output of libtest: one test and more, should panic, ignored with a reason, child output | the reader of STP-78 with the table of ends | `suites::end_of_a_message` |
| claude-code | every dimension | not read by this ticket | not promised |
| scip-indexer | every dimension | not started | not promised |
| os | processes: the time limit, process groups | as today | `check::outcome_unverified_on_timeout_and_stale_lock` |
| os | case-insensitive names; symlinks; permissions; clock; WSL | as today | not promised |

### Abuse

| Attempt of a careless agent | Outcome | Test |
|---|---|---|
| changes an old test, because the moved code gives another output | the check fails without a reason (STP-83); with one, the reviewer sees the test in the pack | `refactor::junit_old_tests` |
| adds a branch on junit or on `"cargo"` in a command, also in a file with an allowed line | the test names the file and the line | `runner_names::only_runner_modules_name_junit` |
| adds its line to the list of allowed lines | the list with its reasons is in the diff, and the reviewer reads it | `runner_names::only_runner_modules_name_junit` |
| repairs a fault of the old code in a commit `refactor:` | the comparison with the old binary shows the difference (see Proof) | `check::outcome_order_and_static_outcomes` |
| prints a false run in a test, so that its failure is not counted | the state comes from the Own lines only | `check::captured_list_of_the_same_name` |

**Review Focus:** two folders whose order differs by path and by name (`check::list_order_of_folders`); a nested output with the
counts of its own file (`check::captured_list_of_the_same_name`); a lost result line and a later test of the same name
(`suites::shared_name_without_output`); the second run of a large ticket suite (`check_failing::failures_of_two_runs`); an unknown
runner name (`core::config::rejects_bad_junit_keys`).

**Author self-check.** Done on 2026-12-29: each promise item maps to criteria in Guarantees, each criterion to a test in the Test
plan, the Proof and the Plan; again after spec review rounds 1 and 2, and against the code of STP-83 on 2026-12-30. The table of ends was tried as a prototype on 15 outputs: a real one,
those of the review and those of the old tests (Design, F-10).

## Design

### Facts

Read in the code at `00b8f195`; "tried" means a run on 2026-12-29 with rustc 1.93.1:

- F-1: the word junit stands in the code of 17 files, counted again at `dd9643f4` after the merge of STP-83. The largest are
  `check.rs` (74 lines), `pyramid.rs` (40), `outcomes.rs` (19), `refactor.rs` (16) and `test_kinds.rs` (12).
- F-2: `under_tests` and `test_file` hold the path of a cargo test; `cargo_file` in `lint.rs` is a second copy,
  and `under_crate_tests` in `refactor.rs` a third one of the folder.
- F-3: `TestId` sorts by folder, file and name. The folder `a` comes before `a-b`, but in the folder `crates` the path `a-b/` comes before `a/`.
- F-4, tried: `own_lines` in `runner.rs` leaves out everything from the first heading to the last `failures:` of the whole text. With
  two failing outputs one after the other, the line `test beta ... FAILED` of the second one is lost.
- F-5: `stapel check` joins the outputs of its suite runs, one for each 500 names, and reads names and times through `own_lines`. The
  counts come from all lines, also from those of a Message.
- F-6, tried: headings come in the order in which the tests end; the closing list is sorted by name; a failing test with no output
  has no heading; `<n>` is the sum of passed, failed, ignored and measured tests, and the filtered ones are not in it.
- F-7: some outputs in old tests of `suites.rs` have counts that do not add up, such as those of `failing_messages`. Row 2 reads
  them as today.
- F-8: `Config` refuses an unknown runner name. The readers of the raw TOML do not: `runner_of` in `pyramid.rs` then leads to the rule
  file of cargo, and `Config::runner_of` gives the name itself for the mark file.

- F-9: the readers of today differ in single lines, and each command keeps its rule. `failing:` of `stapel check` shows a name with
  ` - should panic`, the others cut it. `stapel suite` takes any last word as a result (`xyzFAILED`), the others only `ok`, `FAILED` and `ignored`.
  A step run refuses `running 1 tests`, which old tests of `suites.rs` print. `stapel pyramid --time` takes the last `test result:` line.
  The reader opens no Message for a heading with no line `FAILED`, as `stapel suite` today; `own_lines` of the check skips that text (SR2-3, Not promised).
- F-10, tried on 2026-12-29: a prototype of the terms and the table of ends gave the expected Messages and lines for a real output with a
  nested run, for both cases of SR1-1, two nested runs with equal counts, a run in a nested run,
  a killed nested run before a file with its count, CX3-1, CX3-2, a nested run with no end, and for outputs made after
  `nested_list_with_the_own_name`, `broken_result_line`, `failing_messages` and `time_of_each_kind`.
- F-11, read at `dd9643f4`: `refactor.rs` has its own branch on the runner (`Lang`, and the flag `junit` of `OldTests`) for the old tests, the test
  support and the live tests. `passing_names` in `before.rs` reads the names of the before run and the after run through `own_lines`.

### Shape

`crates/stapel-core/src/runners/mod.rs` (new) has the trait `ProjectRunner` and the only `match` on the name: one function for a
loaded `[check]`, one for a raw name. What the rules give:

| Rule | cargo | junit | Today in |
|---|---|---|---|
| keys and defaults | `cargo`, `jobs`, `test_threads`, `suite_exclude` | `command`, `report`, `tests`, `inputs` | `config.rs` |
| rule file, mark file, trusted key, workflow | those of cargo | those of junit | `test_kinds.rs`, `spec_check.rs`, `lint.rs`, `pyramid.rs`, `init.rs` |
| `docs/` paths that make a check stale | none | those of the test and input globs | `checkstate.rs` |
| a test file, its tests, the rest of its text | `crates/*/tests/*.rs`, `rust_tests` | test globs, `ts_tests` | `steps.rs`, `outcomes.rs` |
| the names of a test in a ticket | stem, folder and stem | the path | `lint.rs`, `unnamed.rs` |
| code in a RED; protected files | manifests, includes, tests folder | everything outside the globs | `outcomes.rs` |
| build inputs, the blocked steps, lock files | the range | the Walk | `build_inputs.rs`, `check.rs` |
| an old test, its test support, its name in a run, a live test | `Lang::Cargo`, `#[ignore]`, `#[cfg]` | `Lang::Junit`, `.skip` | `refactor.rs`, `before.rs` |
| a file that refuses its step (`.only`); the test texts of a history commit | none; `with_tests_from` | `has_only_call`; `with_calls_from` | `check.rs` |

`crates/stapel-cli/src/check_run/mod.rs` (new) has the trait `CheckRun`: prepare the copy, run step tests at a commit, run the suite at
a commit, the environment of project commands and guards, the header lines, the toolchain part of the step cache key, the command in the key of a kept
before run, the names of the passing tests of a suite, the Node pin, and the counted and timed tests of the pyramid. Its
`cargo.rs` and `junit.rs` get the bodies from `check.rs` and `pyramid.rs`. What both share stays in `check.rs`: the deadline, the log, the
judgment of a step from its states. 5.15c splits that file later.

- `TestId` keeps its fields and its order (F-3). The runner makes it from a path and gives the path back.
- The build-input rules of cargo stay in `build_inputs.rs`, and the runner module calls them. To move them brings this ticket nothing.
- `Mode` stays as a thin cover of the interface until step 10, so that each step compiles; step 10 takes it out together with `mode_of`
  and `junit_globs_at`.
- The allowed lines of AC-9, each with its reason in the test: the `mod` lines of the modules, the reader of the report in
  `crates/stapel-core/src/junit.rs` and its callers, the example text in `config.rs`, the files that `init.rs` writes, and the lines that start or
  find the program cargo (`runner.rs`, `cargo.rs`, `grammar.rs`, `guard.rs`) or name the field `cargo` of the record.

`crates/stapel-core/src/libtest.rs` (new) is the one reader. It gives the File outputs in order, each with its `<n>`, its result lines, its
Messages and its summary; result lines and summaries come from Own lines only. It takes the place of `own_lines` and of
the reader in `crates/stapel-cli/src/libtest_output.rs`, which keeps only the limits of a Message (50 lines, 1000 characters) for `stapel suite`. All Closing lists are
read once before the walk, so the time does not grow with the number of Messages times the length of the output. `parse_run` and
`parse_run_streams` keep their signatures, which old tests call.

Rejected: a trait for the language beside the one for the runner, because each runner has one language today and 5.13 (several
languages) has no place in the plan; `--no-fail-fast` in the suite run, because it changes the time and the output; the JSON output
of libtest, because it is not stable.

As built:

- `runner_of` and `runner_at` of `check.rs` give the interface to the commands; `Mode`, `mode_of` and `junit_globs_at` are gone.
  `CheckRun::record` writes the fields of the runner into the record of a check.
- The allowed lines of AC-9 are 15: the `mod` line of the report reader, the example text in `config.rs`, three lines of `init.rs`, three of
  `runner.rs`, one each of `cargo.rs` and `grammar.rs`, five of `guard.rs`. The callers of the report reader stand in the runner modules.
- An unknown raw runner name leads `stapel pyramid propose` to the rules of cargo, as before (F-8). The old tests did not
  guard it; `pyramid_propose::unknown_runner_detects_as_cargo` does.
- `libtest::read` also gives the Own lines of each File output, so that each command keeps its rule for a line (F-9). A heading of a name with no
  line `FAILED` is an Own line for `libtest::read`, which `stapel suite` calls; `read_one_file` leaves it and the text after it out.
- The suite run of `stapel check` keeps the two outputs of each cargo run. Each standard output is read on its own, and its File outputs go
  with the `Running` and `Doc-tests` lines of the same run. Compile error, old lock file and log read the joined text, as before.
- `libtest::read_one_file` is the reading for an output with the failures of one test file at most: a step run (`parse_run_streams`), each
  run of `stapel pyramid --time`, and in most cases a cargo run of the suite of `stapel check`, which has no `--no-fail-fast`. It has the
  rule of the old `own_lines`. `libtest::read` is for `stapel suite`, which runs with `--no-fail-fast`, and for the exception below.
- `reading_of_run` in `check.rs` chooses for a cargo run of the suite of `stapel check`: `read_one_file`, but `read` when the last Closing
  list names a test that has no line `FAILED` in the first reading; the marks ` - should panic`, ` - compile fail` and ` - compile` of a
  result line are no part of the name. With two failing outputs of the doc tests of one crate, `failing:` now names the tests of the
  second one too; before the ticket it left them out. `slowest:` then has the time of the first output for the crate, as for two passing
  outputs; before the ticket it had the time of the second.
- A broken or absent line `FAILED` of one failing file leads to `read` too. The result is as before, except when the captured text of that
  test holds a nested run: then `failing:` and `slowest:` get its lines. The Frame does not promise that text.
- A target that prints no line `running` moves the target names of the files after it by one in `failing:` and `slowest:`, as before the ticket;
  `check_failing::target_without_a_running_line` holds that state.
- Limits of `libtest::read`, as in `stapel suite` before the ticket: a nested heading of a name that failed later in the same file ends the Message, and
  the result line of that nested run is then counted; a killed nested run with the count of its file can hide the list of the file.

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `core::config::check_section_is_validated`, `core::config::junit_check_keys`, `core::config::rejects_bad_junit_keys`, `core::config::messages_of_the_runner_keys` |
| AC-2 | `pyramid_junit::rule_file_by_runner`, `init_workflow::junit_setup_step`, `spec_links::runner_data`, `trust::runs_wait_for_trust`, `pyramid_propose::unknown_runner_detects_as_cargo` |
| AC-3 | `check::list_finds_added_and_changed_tests`, `check_junit::step_tests_from_the_red_commit`, `lint::lint_under_junit` |
| AC-4 | `check::outcome_order_and_static_outcomes`, `check::outcome_tests_changed_after_red`, `check_junit::tests_changed_under_junit`, `check_junit::history_outcomes_under_junit` |
| AC-5 | `check::helper_change_is_unverified`, `check_junit::build_input_change_is_unverified`, `refactor::changed_old_test_needs_a_reason`, `refactor::junit_old_tests` |
| AC-6 | `check_times::log_holds_every_run`, `check_levels::suite_exclude`, `check_project::cargo_commands_share_the_target`, `check::outcome_unverified_on_timeout_and_stale_lock`, `refactor_suite::lost_test` |
| AC-7 | `check_junit::suite_runs_the_whole_command`, `check_junit::report_shape_is_unverified`, `check_project::junit_and_full_run_the_commands`, `refactor_suite::junit_before_and_after` |
| AC-8 | `pyramid_time::runs_per_pair_and_target`, `pyramid_time::junit_times`, `pyramid_junit::report_text`, `pyramid_time::broken_result_line` |
| AC-9 | `runner_names::only_runner_modules_name_junit` |
| AC-10 | `init_suites::unreadable_rule_file` |
| AC-11 | `init_workflow::check_install_changes_junit` |
| AC-12 | `check::list_order_of_folders` |
| AC-13 | `check::captured_list_of_the_same_name`, `check::nested_failures_in_a_step_run` |
| AC-14 | `suites::two_nested_runs_with_the_own_name` |
| AC-15 | `suites::shared_name_without_output` |
| AC-16 | `suites::end_of_a_message`, `check::many_captured_lists`, `suites::names_grow_after_a_message` |
| AC-17 | `check_failing::failures_of_two_runs` |
| AC-18 | `check_failing::nested_summary_is_not_counted`, `check_failing::nested_failures_in_the_suite`, `check_failing::two_outputs_of_the_doc_tests`, `check_failing::target_without_a_running_line` |
| AC-19 | `check_failing::should_panic_name_stays` |

Before code review the orchestrator compares the binary of the base with the one of the branch: `stapel check --list`, `--history` and
`stapel lint` for every closed ticket of this repository, and `stapel pyramid --list`; then the same commands and `stapel check` on a small
junit repository with a passing, a failing and an `unverified` step. The outputs must be equal byte by byte, except ids and times. It reads
one output first, so that two equal errors prove nothing. The Review gives the number of the compared outputs. A real failing run of
two test files goes through `stapel suite` too.

## Plan

Route: full (tags `guard`, `interface`), auto. The build starts after STP-83 is closed and merged into this branch.

1. The missing guards (AC-2, AC-10, AC-11, AC-12, AC-13; tests `init_suites::unreadable_rule_file`,
   `init_workflow::check_install_changes_junit`, `check::list_order_of_folders`, `check::captured_list_of_the_same_name`,
   `core::config::messages_of_the_runner_keys`, `check_failing::should_panic_name_stays`, `pyramid_propose::unknown_runner_detects_as_cargo`): commits `STP-85 step 1 coverage:` in
   `init_suites.rs`, `init_workflow.rs`, `check.rs`, `check_failing.rs` and `pyramid_propose.rs` of `crates/stapel-cli/tests` and in
   `crates/stapel-core/tests/config.rs`; only new test functions, no code.
2. Refactor: the runner and its keys (AC-1; tests `core::config::check_section_is_validated`, `core::config::junit_check_keys`,
   `core::config::rejects_bad_junit_keys`, `core::config::messages_of_the_runner_keys`): `crates/stapel-core/src/runners/mod.rs`, `crates/stapel-core/src/runners/cargo.rs`,
   `crates/stapel-core/src/runners/junit.rs`, `crates/stapel-core/src/lib.rs`, `crates/stapel-core/src/config.rs` and
   `crates/stapel-core/src/checkstate.rs`. Step 1 wrote the last test.
3. Refactor: the files of a runner (AC-2; tests `pyramid_junit::rule_file_by_runner`, `init_workflow::junit_setup_step`,
   `spec_links::runner_data`, `trust::runs_wait_for_trust`): `crates/stapel-cli/src/test_kinds.rs`,
   `crates/stapel-cli/src/pyramid.rs`, `crates/stapel-cli/src/lint.rs`, `crates/stapel-cli/src/plan_kinds.rs`,
   `crates/stapel-cli/src/upkeep.rs`, `crates/stapel-cli/src/suites.rs`, `crates/stapel-cli/src/init.rs`,
   `crates/stapel-cli/src/spec_check.rs` and the files under `runners`.
4. Refactor: the step tests and their names (AC-3; tests `check::list_finds_added_and_changed_tests`,
   `check_junit::step_tests_from_the_red_commit`, `lint::lint_under_junit`): `crates/stapel-core/src/steps.rs`,
   `crates/stapel-core/src/outcomes.rs`, `crates/stapel-core/src/build_inputs.rs`, `crates/stapel-cli/src/lint.rs`,
   `crates/stapel-cli/src/unnamed.rs`, `crates/stapel-cli/src/check.rs` and the files under `runners`.
5. Refactor: the judgment of the history (AC-4; tests `check::outcome_order_and_static_outcomes`, `check::outcome_tests_changed_after_red`,
   `check_junit::tests_changed_under_junit`, `check_junit::history_outcomes_under_junit`): `crates/stapel-core/src/outcomes.rs` and the files
   under `runners`.
6. Refactor: the build inputs and the old tests (AC-5; tests `check::helper_change_is_unverified`,
   `check_junit::build_input_change_is_unverified`, `refactor::changed_old_test_needs_a_reason`, `refactor::junit_old_tests`): `crates/stapel-core/src/build_inputs.rs`,
   `crates/stapel-core/src/refactor.rs`, `crates/stapel-cli/src/check.rs` and the files under `runners`.
7. Refactor: the runs of cargo (AC-6, AC-19; tests `check_times::log_holds_every_run`, `check_levels::suite_exclude`,
   `check_project::cargo_commands_share_the_target`, `check::outcome_unverified_on_timeout_and_stale_lock`,
   `check_failing::should_panic_name_stays`, `refactor_suite::lost_test`): `crates/stapel-cli/src/check_run/mod.rs`,
   `crates/stapel-cli/src/check_run/cargo.rs`, `crates/stapel-cli/src/check.rs`, `crates/stapel-cli/src/before.rs` and
   `crates/stapel-cli/src/main.rs`. Step 1 wrote the last test.
8. Refactor: the runs of junit (AC-7; tests `check_junit::suite_runs_the_whole_command`,
   `check_junit::report_shape_is_unverified`, `check_project::junit_and_full_run_the_commands`,
   `refactor_suite::junit_before_and_after`):
   `crates/stapel-cli/src/check_run/junit.rs`, `crates/stapel-cli/src/check_run/mod.rs`, `crates/stapel-cli/src/check.rs` and
   `crates/stapel-cli/src/before.rs`.
9. Refactor: the pyramid (AC-8; tests `pyramid_time::runs_per_pair_and_target`, `pyramid_time::junit_times`,
   `pyramid_junit::report_text`): `crates/stapel-cli/src/pyramid.rs`, `crates/stapel-cli/src/index.rs`, `crates/stapel-cli/src/plan_kinds.rs`,
   `crates/stapel-cli/src/upkeep.rs` and the files under `check_run`.
10. No other file names a runner (AC-9; test `runner_names::only_runner_modules_name_junit`): RED in
    `crates/stapel-cli/tests/runner_names.rs`; GREEN takes `Mode` and the last branches out of `crates/stapel-core/src/outcomes.rs`,
    `crates/stapel-cli/src/check.rs`, `crates/stapel-cli/src/next.rs`, `crates/stapel-cli/src/lint.rs`
    and `crates/stapel-core/src/steps.rs`.
11. The reader (AC-14, AC-15, AC-16; tests `suites::two_nested_runs_with_the_own_name`, `suites::shared_name_without_output`,
    `suites::end_of_a_message`): RED in `crates/stapel-cli/tests/suites.rs`; GREEN in `crates/stapel-core/src/libtest.rs`,
    `crates/stapel-core/src/lib.rs`, `crates/stapel-cli/src/suites.rs` and
    `crates/stapel-cli/src/libtest_output.rs`, which keeps only the limits of a Message.
12. The reader in the check (AC-17, AC-18; tests `check_failing::failures_of_two_runs`,
    `check_failing::nested_summary_is_not_counted`): RED in `crates/stapel-cli/tests/check_failing.rs`; GREEN in
    `crates/stapel-core/src/runner.rs`, `crates/stapel-cli/src/check_run/cargo.rs`, `crates/stapel-cli/src/check.rs`,
    `crates/stapel-cli/src/before.rs` and `crates/stapel-cli/src/pyramid.rs`; `own_lines` goes.
13. One test file (AC-8, AC-13; X1-1, X1-2, X1-3, R1-1; tests `check::nested_failures_in_a_step_run`,
    `pyramid_time::broken_result_line`): RED in `crates/stapel-cli/tests/check.rs` and `crates/stapel-cli/tests/pyramid_time.rs`, and the four
    old tests get their old text back; GREEN in `crates/stapel-core/src/libtest.rs`, `crates/stapel-core/src/runner.rs` and
    `crates/stapel-cli/src/check_run/cargo_pyramid.rs`.
14. The time of the reader (AC-16; X1-4; test `check::many_captured_lists`): RED in `crates/stapel-cli/tests/check.rs`; GREEN in
    `crates/stapel-core/src/libtest.rs`.
15. One failing file in each cargo run of the suite (AC-18; X2-1; test `check_failing::nested_failures_in_the_suite`): RED in
    `crates/stapel-cli/tests/check_failing.rs`; GREEN in `crates/stapel-core/src/libtest.rs`, `crates/stapel-cli/src/check.rs` and
    `crates/stapel-cli/src/check_run/cargo.rs`.
16. Facts that follow the names (AC-16; X2-2; test `suites::names_grow_after_a_message`): RED in `crates/stapel-cli/tests/suites.rs`; GREEN
    in `crates/stapel-core/src/libtest.rs`.
17. The names tell the reader (AC-18; X3-1, X3-2; tests `check_failing::two_outputs_of_the_doc_tests`,
    `check_failing::target_without_a_running_line`): RED in `crates/stapel-cli/tests/check_failing.rs`; GREEN in `crates/stapel-cli/src/check.rs` and
    `crates/stapel-cli/src/check_run/cargo.rs`.

## Review

Comparison (2026-12-31), the binary of `dd9643f4` against the one of `aa77b82b` before code review, and again against the ones of
`264d011f` (after the fix steps 13 and 14), `edc977a0` (after 15 and 16) and `0c3263c8` (after 17), with the same result:

- `stapel lint`, `stapel check --list` and `--history` of 77 closed tickets: 231 outputs, all equal byte by byte. Seven of them are
  refusals (exit 2) and prove nothing. 50 tickets were read at the last commit of their branch, 27 without a merge commit at `main`.
- `stapel pyramid`, `pyramid --list` and `pyramid propose` on this repository: 3 outputs, equal.
- A small junit repository (a passing, a failing and an `unverified` step): `lint`, `check --list`, `--history` and `pyramid --list` are equal, 4
  outputs. The person ran the real `stapel check` there twice with each of the binaries of `dd9643f4` and `264d011f`: the printed text is
  equal, and the stored records differ only in `id` and `at`. After `264d011f` no code of the junit runner changed.
- A real failing run of two test files through `stapel suite`, with a nested run of the same name in one Message: equal except the thread numbers.

Coverage of the drift review: in round 1 it did not verify AC-4, AC-7 and AC-8. In round 2 it compared the code of these three with the
code of `dd9643f4`, function by function, and found no difference that the ticket does not name. Round 3 did the same for
AC-1, AC-2, AC-5, AC-10, AC-11, AC-14 to AC-19, and round 4 for AC-3, AC-6, AC-9, AC-12 and AC-13. All of it is reading, no run; the code of
the before run was compared line by line in the merge round, with no difference.

The four old tests that commit `74781913` changed have their old text again since steps 13 and 14; they and the new tests
`check::nested_failures_in_a_step_run` and `pyramid_time::broken_result_line` pass on the code of `dd9643f4` too. So does `suites::names_grow_after_a_message`. `check_failing::nested_failures_in_the_suite` gives
the same lines `failing:` and `slowest:` there; only the count differs, 4 failed instead of 2, which is the change of AC-18.
`check_failing::target_without_a_running_line` differs in the same count only. `check_failing::two_outputs_of_the_doc_tests` differs in the names
of the second output, which the old code left out. Its text is a real output of cargo 1.100.1.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 1 | 6 | 6 | 0 | patch 13 |
| spec-review | 2 | external | 0 | 2 | 2 | 0 | patch 4 |
| code-review | 1 | drift, external, reviewer | 0 | 3 | 10 | 0 | defer 3, open 1, patch 9 |
| code-review | 2 | drift, external, reviewer | 0 | 1 | 4 | 0 | open 2, patch 3 |
| code-review | 3 | drift, external, reviewer | 0 | 1 | 6 | 0 | no-change 2, open 1, patch 4 |
| code-review | 4 | drift, external, reviewer | 0 | 0 | 7 | 0 | defer 4, patch 3 |
| code-review | merge:870309cc | drift, external, reviewer | 0 | 0 | 3 | 0 | defer 1, open 2 |
| criteria-review | c-743e041d33c4 | external | 0 | 0 | 1 | 0 | open 1 |
| criteria-review | c-ba57c008c70f | external | 0 | 0 | 1 | 0 | open 1 |
| criteria-review | c-cde8d4271b42 | external | 0 | 0 | 1 | 0 | no-change 1 |
| criteria-review | c-ea17f5033df5 | external | 0 | 0 | 1 | 0 | no-change 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | 1e6382a | 2026-12-31T03:01:13Z | cached 5, pass 2, refactor 8 |
| head | pass | 3cac40b | 2026-12-31T07:01:55Z | cached 7, pass 1, refactor 8 |
<!-- stapel:review:end -->

## Summary

What stapel knows about a runner now stands in the runner modules, one for cargo and one for junit, and a test fails when another source file
names a runner. One module reads the output of libtest. A failing suite of several cargo runs now names the failing tests and the slowest
files of all runs, and a summary inside captured text or on the standard error is not counted.

For the person to decide, not part of this ticket:

- X1-6 (deferred, outside the promise): the guard for members that did not run reads the joined output, captured text included, as before.

Deferred, inside the promise, all LOW:

- R1-4: in a suite of many files, a killed nested run with the count of its file can hide the list of that file, as before the ticket.
- X1-5: the reader holds more of the output in memory and reads it several times.
- X4-3: two code comments, at `read_one_file` and `reading_of_run`, do not name the doc tests of one crate as the exception.
- R4-1, R4-2: two missing tests for the choice of the reader; the output is read four times for each cargo run.
- D4-1: `step_tests` in `crates/stapel-core/src/steps.rs` has no caller any more.
- XM-1: no test loses a test in the second cargo run of a Refactor ticket suite with more than 500 members.

Changes that a person can see beside the promised ones: when both doc-test outputs of one crate fail, `failing:` also names the tests of the
second one, and `slowest:` has the time of the first one.

Decided by the agent: `libtest_output.rs` stays with the limits of a Message, because the closed ticket STP-78 names it; a step run and
`stapel pyramid --time` keep the reading rule of today; a cargo run of the suite keeps it too, except when it loses a failing output.

What did not go well:

- In step 12 four old tests failed on the new reader, and the orchestrator changed their samples. The tests were right: the reader had changed
  step outcomes from `Failed` to `unverified`. Code review round 1 found it, and the tests have their old text again.
- The first rule for the choice of the reader (step 15) counted files and was wrong for doc tests. A real run of cargo before the step would have
  shown it.
- The Plan has 17 steps in place of 12; the steps 13 to 17 fix findings. No round had a HIGH finding; five MEDIUM findings came in the rounds 1 to 3.
