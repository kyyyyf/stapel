# Report STP-85

## Decisions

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

## Spec changes

```diff
- | AC-1 | WHEN a `stapel.toml` with `[check]` is read THE runner module checks its keys and gives its defaults, with the messages of today; an unknown runner is refused as today. | `config::check_section_is_validated`, `config::junit_check_keys`, `config::rejects_bad_junit_keys`, `config::messages_of_the_runner_keys` |
- | AC-2 | WHEN a command needs the rule file, the mark file, the trusted key or the check workflow of the runner THE runner module names it, and the output stays as today. | `pyramid_junit::rule_file_by_runner`, `init_workflow::junit_setup_step`, `spec_links::runner_data`, `trust::runs_wait_for_trust` |
+ | AC-1 | WHEN a `stapel.toml` with `[check]` is read THE runner module checks its keys and gives its defaults, with the messages of today; an unknown runner is refused as today. | `core::config::check_section_is_validated`, `core::config::junit_check_keys`, `core::config::rejects_bad_junit_keys`, `core::config::messages_of_the_runner_keys` |
+ | AC-2 | WHEN a command needs the rule file, the mark file, the trusted key or the check workflow of the runner THE runner module names it, and the output stays as today. | `pyramid_junit::rule_file_by_runner`, `init_workflow::junit_setup_step`, `spec_links::runner_data`, `trust::runs_wait_for_trust`, `pyramid_propose::unknown_runner_detects_as_cargo` |
- | AC-8 | WHEN `stapel pyramid` counts the tests, or runs them with `--time`, THE numbers and the lines stay as today, under both runners. | `pyramid_time::runs_per_pair_and_target`, `pyramid_time::junit_times`, `pyramid_junit::report_text` |
+ | AC-8 | WHEN `stapel pyramid` counts the tests, or runs them with `--time`, THE numbers and the lines stay as today, under both runners. | `pyramid_time::runs_per_pair_and_target`, `pyramid_time::junit_times`, `pyramid_junit::report_text`, `pyramid_time::broken_result_line` |
- | AC-12 | WHEN a RED has tests in the folders `crates/a` and `crates/a-b` THE command `stapel check --list` prints those of `a` first. | `check::list_order_of_folders` |
- | AC-13 | WHEN the captured output of a step test holds a Closing list with the name of that test and more text after it THE state of the test is `Failed`, as today. | `check::captured_list_of_the_same_name` |
+ | AC-12 | WHEN a RED has tests in the folders `a` and `a-b` of `crates` THE command `stapel check --list` prints those of `a` first. | `check::list_order_of_folders` |
+ | AC-13 | WHEN the captured output of a step test holds a Closing list with the name of that test and more text after it THE state of the test is `Failed`, as today. | `check::captured_list_of_the_same_name`, `check::nested_failures_in_a_step_run` |
- | AC-16 | WHEN several Closing lists follow a heading THE reader takes the one that the table of ends gives. | `suites::end_of_a_message` |
+ | AC-16 | WHEN several Closing lists follow a heading THE reader takes the one that the table of ends gives. | `suites::end_of_a_message`, `check::many_captured_lists`, `suites::names_grow_after_a_message` |
- | AC-18 | WHEN a Message or the standard error holds a line `test result:` THE counts of the suite in `stapel check` leave it out. | `check_failing::nested_summary_is_not_counted` |
+ | AC-18 | WHEN a Message or the standard error holds a line `test result:` THE counts of the suite in `stapel check` leave it out. | `check_failing::nested_summary_is_not_counted`, `check_failing::nested_failures_in_the_suite`, `check_failing::two_outputs_of_the_doc_tests`, `check_failing::target_without_a_running_line` |
+ The table is for an output that can hold several test files. A step run and a run of `stapel pyramid --time` have one test file, and the
+ caller says so: there the lines from the first heading to the last line `failures:` are no Own lines, as today. Each cargo run of the suite
+ of `stapel check` is read in the same way, because cargo stops there at the first failing test file. Only when the last
+ Closing list has a name with no line `FAILED` in that reading, the run has the failures of several outputs, and the table is for it. Rustdoc
+ prints two outputs for one crate of edition 2024, and both can fail.
+ 
```

## Deferred findings

- X1-5 LOW inside: `CargoRun::suite` reads each standard output four times, `libtest::read` copies every line, and `pairs` holds a second copy of both streams. For outputs near 16 MiB this costs several hundred MiB. One reading for each run is enough.
- X1-6 LOW outside: The guard for members that did not run still looks for result lines in the joined standard output and standard error, not in the Own lines. A member that did not run counts as seen when a child process prints `test <name> ... ok` on the inherited standard error. This is as before the ticket.
- R1-4 LOW inside: A run opened inside the Message and never closed stays on the stack; an Agreeing list with the same sum is then judged nested and skipped in row 1. No test covers an unclosed run with the sum of the file.
- X4-3 LOW inside: Some text is still that of step 15. The doc comment of `read_one_file` in crates/stapel-core/src/libtest.rs lists one cargo run of the suite of `stapel check` as an output with the failures of one test file at most, and the comment of `reading_of_run` says the rule is exact because cargo stops at the first failing file. Design as built repeats the first claim and says that `libtest::read` is for `stapel suite`. The two doc-test outputs prove these claims false. Also, the Review says the binaries were compared up to `edc977a0`; it does not name step 17.
- R4-1 LOW inside: Verification gap in `reading_of_run` (check.rs). The code strips the marks ` - should panic`, ` - compile fail` and ` - compile` from FAILED result names before it compares them with the last Closing list. No test fails if one of these three strips is removed: the removed strip changes only the reader that is used, not the output of the tested cases. The strips are correct by reading.
- R4-2 LOW inside: R3-3 is only partly closed. Both directions of the choice are now tested, but no test feeds the fallback `read` with a nested Message, for example a lost second output together with a nested run in the first Message. Also, `reading_of_run` reads the output 4 times for each cargo run: in `failing_of_run`, `slowest_of_run`, the count loop and `passing_names`. The cost is small. The reading could be made once and passed on.
- D4-1 LOW inside: crates/stapel-core/src/steps.rs still has `pub fn step_tests`, a one-line wrapper over `runners::cargo::step_tests`. No caller or test uses it. It keeps a second cargo-only path to the step tests beside `ProjectRunner::step_tests`. Design as built does not mention it.
- XM-1 LOW inside: No test covers the names of the passing tests when a Refactor ticket has a ticket suite of more than 500 members. `passing_names` in crates/stapel-cli/src/check_run/cargo.rs is now a loop over the cargo runs; dd9643f4 read the joined output once. If the loop took only the first run, the names of the later runs would be missing in the before run and in the after run alike, so `lost tests: none` would hide a test lost there, and the kept before result would hold too few names. `check_failing::failures_of_two_runs` has 501 members but no Refactor commit, and `refactor_suite.rs` has no suite with two runs. The code is correct by reading.

## Changed old tests

old tests: 8 changed
  crates/stapel-cli/tests/check.rs::parse_skips_captured_output by 7478191: libtest prints four spaces before each name; a line end with a backslash had removed them. No assertion changes, and the tests pass on the old reader too.
  crates/stapel-cli/tests/check.rs::captured_output_holds_a_failures_line by 7478191: libtest prints four spaces before each name; a line end with a backslash had removed them. No assertion changes, and the tests pass on the old reader too.
  crates/stapel-cli/tests/check.rs::captured_output_and_stderr_do_not_judge by 7478191: libtest prints four spaces before each name; a line end with a backslash had removed them. No assertion changes, and the tests pass on the old reader too.
  crates/stapel-cli/tests/check.rs::captured_list_of_the_same_name by 7478191: libtest prints four spaces before each name; a line end with a backslash had removed them. No assertion changes, and the tests pass on the old reader too.
  crates/stapel-cli/tests/check.rs::parse_skips_captured_output by 0037a08: RED
  crates/stapel-cli/tests/check.rs::captured_output_holds_a_failures_line by 0037a08: RED
  crates/stapel-cli/tests/check.rs::captured_output_and_stderr_do_not_judge by 0037a08: RED
  crates/stapel-cli/tests/check.rs::captured_list_of_the_same_name by 0037a08: RED
