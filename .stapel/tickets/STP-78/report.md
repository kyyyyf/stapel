# Report STP-78

## Decisions

none

## Spec changes

```diff
- | AC-8 | WHEN `stapel suite` runs THE cargo call has `--no-fail-fast`, so the results of the test files after a failing one are counted. | `suites::runs_members`, `suites::many_members`, `e2e_cargo::suite_prints_failures` |
+ | AC-8 | WHEN `stapel suite` runs THE cargo call has `--no-fail-fast`, so the results of the test files after a failing one are counted. | `suites::runs_members`, `suites::many_members`, `suites::broken_result_line`, `suites::shared_name_after_a_broken_line`, `e2e_cargo::suite_prints_failures` |
- | AC-11 | WHEN a Member fails and has a Message THE `stapel suite` prints, between the lines `list:` and `result:` and in Member order, `failed: <path>:<line> <name>` and then each line of the Message after a bar and a blank; a Shared name has the line `failed: <name>` and one block for each Message, in the order of the output; a failing Member with no Message is only in `failing:`. | `suites::failing_messages`, `e2e_cargo::suite_prints_failures` |
+ | AC-11 | WHEN a Member fails and has a Message THE `stapel suite` prints, between the lines `list:` and `result:` and in Member order, `failed: <path>:<line> <name>` and then each line of the Message after a bar and a blank; a Shared name has the line `failed: <name>` and one block for each Message, in the order of the output; a failing Member with no Message is only in `failing:`. | `suites::failing_messages`, `suites::messages_in_finish_order`, `e2e_cargo::suite_prints_failures`, `e2e_cargo::failures_of_one_file` |
- | AC-13 | WHEN a Message itself holds the output of another test run THE Message is whole, with the limit of the Frame, and result lines inside it are not counted. | `suites::nested_output`, `e2e_cargo::suite_prints_failures` |
+ | AC-13 | WHEN a Message itself holds the output of another test run THE Message is whole, with the limit of the Frame, and result lines inside it are not counted. | `suites::nested_output`, `suites::nested_list_with_the_own_name`, `e2e_cargo::suite_prints_failures` |
```

## Deferred findings

- SR1-4 MEDIUM outside: The printed Messages have a limit for each test but none in total; when many tests fail at once the log has no bound.
- SR1-11 LOW outside: With RUST_TEST_NOCAPTURE set libtest prints no headings, so there are no Messages; the External states table does not name RUST_TEST_*.
- CX1-3 LOW inside: Verification gap: Design 'as built' says that a rule file which is there but cannot be read is refused at `stapel init`. The branch `top.join(file).exists()` of `load_with` in crates/stapel-cli/src/test_kinds.rs does this, but `init_suites::first_run_reads_the_rules` covers only an absent file and a good file. If the branch were removed, a rule file that is not UTF-8 would silently be replaced by the shipped names and no test would fail.
- CR3-1 LOW inside: The stop of `exact_list_follows` depends on the heading of the open name in the later test file. libtest prints a heading `---- name stdout ----` only when the captured output of the test is not empty. If a later file has a failing test of a Shared name with empty captured output, the exact list of that file still blocks the close. This is the CX2-1 failure again, now in a narrow case. libtest puts panic text and `Err` text into the captured output, so the case is rare and no test covers it.
- CR3-2 LOW inside: Verification gap for AC-7: `init_workflow::check_install_changes` runs only the cargo form of `stapel-check.yml`. A bug in the rewrite path for the junit form, such as a hash or marker difference when `check_install` changes, would pass every test. AC-6 does cover the junit form for the first write.
- CX3-1 LOW inside: The stop that step 12 added to `exact_list_follows` in crates/stapel-cli/src/libtest_output.rs can end a sound Message early. All result lines of the file are whole, and the Message of `omega` holds in this order: a nested closing list with `omega` and another name followed by `test result: FAILED`, a line `running 1 test`, and a nested heading `---- omega stdout ----`. The search meets that heading after the `running` line and answers no before it reaches the real exact list, so the Message closes at the nested list. The rest of its text is lost, and nested result lines after it are counted (AC-13). Before step 12 this Message stayed whole. The Frame does not exempt this case. It needs a test that prints two nested runs, both with its own name failing, so it is rare. No test shows the limit.
- CX3-2 LOW inside: The stop in `exact_list_follows` needs the heading of the open name in the later test file, but libtest prints no heading for a failing test with no output (Design F-3). Failing case: file 1 prints `xyztest a ... FAILED` and `test b ... FAILED`; in a later file only a test with the same name `b` fails, and it has no captured output. The Message of `b` of file 1 stays open up to that list, and the result lines of the files between are lost (AC-8), as in CX2-1. It needs a broken result line, a Shared name that fails in both files, no other failure in the later file, and a failure with no output, so it is very rare. No test covers it.
