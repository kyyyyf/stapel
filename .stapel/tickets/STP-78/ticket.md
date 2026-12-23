# STP-78 — The CI after its first runs

## Description

Source: `docs/PLAN.md`, phase 3b, item 3.2e (ledger 2026-12-22), the accepted follow-ups of STP-74. Lane C: the
spec is written while STP-75 and STP-77 build. The build comes after the merge of STP-77.

### Frame

**Problem.** The CI has five faults since STP-74. The check workflow of a ticket branch builds
`stapel` from that branch, so a ticket that weakens `stapel check` passes its own CI. The push workflow runs the
full suite on every branch that is not a ticket branch. `stapel suite` stops at the first failing test file and
prints only names. The first `stapel init` in a repository
with `[suites]` writes no suite workflow. The check workflow builds no grammars, which `[pyramid.target]` needs.

**Plan item:** 3.2e.

**Risk tags:** `interface` (a key of `[ci]`, the text of two workflows, the output of `stapel suite`).

**Non-goals.** The release and schedule workflows; a manual start of the push workflow; the suite run
and the output of `stapel check`; the junit runner in `stapel suite`; a report file or an artifact of the CI.

**Promise (closed list).**

1. Check install. `[ci]` may have the key `check_install`, a command under the rules of `install`. `stapel init`
   puts it into the step `Install stapel` of the check workflow only, in the cargo and the junit form. Without the
   key every workflow keeps its install step.
2. Push branch. The job of the push workflow runs only for the default branch of the repository on GitHub,
   whatever its name is; on another branch GitHub skips the job.
3. Every test file. `stapel suite` runs the test files after a failing one too, and it does not pass when cargo
   fails and no selected test failed.
4. Messages. `stapel suite` prints the captured output of each failing test: its last 50 lines, with the place of
   the test when no other test of the repository has its name.
5. Annotations. On GitHub Actions the first 10 names of failing tests also become error annotations.
6. First run. The first `stapel init` in a repository whose `stapel.toml` has `[suites]` writes the suite
   workflows, as the second run does today.
7. Grammars. The check workflow builds the grammars before the check.
8. This repository. Its check workflow installs `stapel` from `main`; its workflows are the text of `stapel init`.

**Not promised.** Protection from a ticket that edits the workflow or `check_install` itself: GitHub takes both
from the branch. A green check of a ticket that changes the format of `stapel.toml` or needs its own new
`stapel`: the `stapel` of `main` does not know it. Messages
after the time limit. Masking of secrets in a message. A limit on the number of messages. A message that itself holds
the heading of a later failing test of its own file, or the same closing list, may end early.

**Prior art.** STP-63 (`stapel suite`, the suite workflows), STP-74 (`[ci] install`, the CI trial), STP-53
(`own_lines` of `crates/stapel-core/src/runner.rs`, the captured output of one test file).

**Size.** About 200 source and 550 test lines; 9 Plan steps; code review round 1 added two and round 2 one. Route: full, auto (risk tag).

<!-- stapel:places:begin -->
- places: 13 indexed, 0 unknown, 1 new, 10 not indexed
- place: crates/stapel-cli/src/init.rs
- place: crates/stapel-cli/src/suites.rs
- place: crates/stapel-cli/src/test_kinds.rs
- place: crates/stapel-cli/src/main.rs
- new: crates/stapel-cli/src/libtest_output.rs
- place: crates/stapel-core/src/config.rs
- place: crates/stapel-cli/assets/stapel-push.yml
- place: crates/stapel-cli/assets/stapel-check.yml
- place: crates/stapel-cli/assets/stapel-check-junit.yml
- place: crates/stapel-cli/tests/init_suites.rs
- place: crates/stapel-cli/tests/init_workflow.rs
- place: crates/stapel-cli/tests/init_process.rs
- place: crates/stapel-cli/tests/init.rs
- place: crates/stapel-cli/tests/cli_config.rs
- place: crates/stapel-cli/tests/suites.rs
- place: crates/stapel-cli/tests/e2e_cargo.rs
- place: crates/stapel-cli/tests/pilot.rs
- place: crates/stapel-cli/tests/golden/stapel_push.yml
- place: crates/stapel-cli/tests/golden/stapel_check_cargo.yml
- place: crates/stapel-cli/tests/golden/stapel_check_junit.yml
- place: docs/install.md
- place: .stapel/stapel.toml
- place: .github/workflows/stapel-check.yml
- place: .github/workflows/stapel-push.yml
- radius: 55 dependent, 1 unit, 14 test, 88 system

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
test crates/stapel-cli/tests/check_times.rs
system crates/stapel-cli/tests/cli.rs
system crates/stapel-cli/tests/cli_config.rs
system crates/stapel-cli/tests/close.rs
test crates/stapel-cli/tests/close_delta.rs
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
- left out: 118 of 158 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-22, the person: a new key `[ci] check_install` gives the check workflow its command. Not chosen: a
  checkout of the base branch in the check workflow of every project.
- 2026-12-22, the person: the push workflow compares the branch with the default branch of GitHub. Not chosen: the
  fixed name `main`, and a manual start.
- 2026-12-22, the person: up to 50 lines for each failing test, and annotations for the first 10. The annotations
  widen plan item 3.2e (ledger 2026-12-22).
- 2026-12-22, the person: the check workflow gets the step that builds the grammars (SR1-6). It widens plan item 3.2e
  (ledger 2026-12-22).
- 2026-12-22, agent: the step stands in every check workflow, not only with `[pyramid.target]`, as in the suite
  workflows; else a target that is set later would break the CI until the next `stapel init`.
- 2026-12-22, agent: `install` stays required in `[ci]`, so the rule of STP-74 AC-1 does not change.
- 2026-12-22, agent: a line of a message is cut at 1000 characters, so that one long line does not fill the log.
- 2026-12-22, agent: each line of a message starts with `| `, because GitHub reads a line that starts with `::`,
  also after blanks, as a command.
- 2026-12-22, agent: a cargo run that fails with no failing test fails the suite. Without the early stop of cargo
  nothing else would show a test file with its own `main`, or a killed one.
- 2026-12-23, Decision (agent): a Shared name prints its line `failed: <name>` before each of its Messages, not once,
  so that each block has a heading (AC-11).
- 2026-12-23, Decision (agent): a Message that is empty after the cut counts as no Message; a blank line inside a
  Message prints as a bar and a blank (AC-11).
- 2026-12-23, Decision (agent): the order of the cut is control characters, blank lines at both ends, 1000
  characters, 50 lines (AC-12).

## Spec

Terms:

- **Member**: a test that the suite selects, as today. **Run**: one call of cargo by `stapel suite`.
- **Check command**: the value of `[ci] check_install` in `.stapel/stapel.toml`.
- **Message**: the captured output that libtest prints for a failing Member under `---- <name> stdout ----`, up to
  the heading of the next failing test of the same test file or to the closing list of that file's failing tests.
  Blank lines at both ends and control characters other than the tab are left out. Of a line over 1000 characters the
  first 1000 stay and `…` follows. Of more than 50 lines the last 50 stay, and the line `<n> earlier lines left out`
  stands before them.
- **Shared name**: a libtest name that two or more tests of the repository have, Members or not.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel init` runs for the first time in a repository whose `stapel.toml` has `[suites]` THE `stapel init` writes the workflow of each table push, release and schedule and prints `created:` for it; a second run changes nothing. | `init_suites::first_run`, `init_process::this_repository_has_the_workflow` |
| AC-2 | IF at the first run `[suites]` is bad THEN `stapel init` writes no suite workflow and warns with the cause in the table; IF the project has its own rule file of the test kinds THEN its names are the known ones. | `init_suites::first_run_reads_the_rules` |
| AC-3 | WHEN `[suites.push]` is set THE `stapel init` writes a push workflow whose job `suite` has the line `if: github.ref_name == github.event.repository.default_branch`; its trigger still leaves out the ticket branches. | `init_suites::push_runs_on_the_default_branch` |
| AC-4 | IF `check_install` is not a string, is empty or blank, or holds a control character, U+2028 or U+2029 THEN every command that reads `stapel.toml` exits 1 with `ci.check_install must be a non-empty command on one line` and `stapel init` writes nothing; IF `[ci]` has `check_install` and no `install` THEN the message on `ci.install` of today comes; it comes first when both are bad. | `cli_config::ci_check_install` |
| AC-5 | WHEN `stapel init` creates `stapel.toml` THE file names `check_install` in a comment line under `# [ci]` and loads with no Check command. | `init::starter_names_check_install` |
| AC-6 | WHEN the Check command is set THE `stapel init` writes `stapel-check.yml`, in the cargo and in the junit form, with that exact command as the single-quoted `run` of the step `Install stapel`; the push, release and schedule workflows keep `install`. | `init_workflow::check_install` |
| AC-7 | WHEN the Check command is added, changed or removed and `stapel init` runs again THE unchanged `stapel-check.yml` is rewritten with `updated:`, no other workflow changes, and a removed key gives the text with `install`. | `init_workflow::check_install_changes` |
| AC-8 | WHEN `stapel suite` runs THE cargo call has `--no-fail-fast`, so the results of the test files after a failing one are counted. | `suites::runs_members`, `suites::many_members`, `suites::broken_result_line`, `suites::shared_name_after_a_broken_line`, `e2e_cargo::suite_prints_failures` |
| AC-9 | WHEN a Run printed a result line THE text `error: could not compile` or `--locked was passed` in its output is not taken as a fault of cargo; with no result line the causes of today stay. | `suites::cargo_words_in_a_test`, `suites::run_faults` |
| AC-10 | IF cargo ends a Run that printed a result line with another status than 0 and no Member failed in any Run THEN `stapel suite` still does every Run, prints the lines `result:` and `not run:` as today, then once `cargo exited with status <n>, but no test failed` or `cargo was stopped by a signal, but no test failed` for the first such Run, and exits 1 with the error of a failed suite of today. | `suites::status_without_a_failure` |
| AC-11 | WHEN a Member fails and has a Message THE `stapel suite` prints, between the lines `list:` and `result:` and in Member order, `failed: <path>:<line> <name>` and then each line of the Message after a bar and a blank; a Shared name has the line `failed: <name>` and one block for each Message, in the order of the output; a failing Member with no Message is only in `failing:`. | `suites::failing_messages`, `suites::messages_in_finish_order`, `e2e_cargo::suite_prints_failures`, `e2e_cargo::failures_of_one_file` |
| AC-12 | WHEN a Message is over 50 lines or a line of it over 1000 characters THE printed block is cut as the term says; the line `<n> earlier lines left out` has no bar, and the bar is not counted. | `suites::message_limits` |
| AC-13 | WHEN a Message itself holds the output of another test run THE Message is whole, with the limit of the Frame, and result lines inside it are not counted. | `suites::nested_output`, `suites::nested_list_with_the_own_name`, `e2e_cargo::suite_prints_failures` |
| AC-14 | WHEN `GITHUB_ACTIONS` is `true` THE `stapel suite` prints, after the blocks of AC-11 and before `result:`, one line `::error file=<path>,line=<line>,title=<name>::<text>` for each of the first 10 failing names in Member order; the text is the first Message of the name with no bars, the line of AC-12 included, or `no output`; a Shared name has only `title`. | `suites::annotations` |
| AC-15 | THE annotation is one line: it has `%`, CR and LF as `%25`, `%0D` and `%0A`, and in `file` and `title` also `:` and `,` as `%3A` and `%2C`; IF `GITHUB_ACTIONS` is absent or another value THEN no annotation is printed. | `suites::annotations` |
| AC-16 | THE `stapel.toml` of this repository has the Check command that installs `stapel` from the branch `main` of its GitHub repository, and its workflows check, push and release are what `stapel init` writes; `docs/install.md` names `check_install`. | `pilot::check_installs_from_main`, `init_process::this_repository_has_the_workflow` |
| AC-17 | WHEN `stapel init` writes `stapel-check.yml`, in the cargo or in the junit form, THE step `Build grammars` with `run: stapel grammar build` stands between the steps `Install stapel` and `Check`. | `init_workflow::check_builds_the_grammars` |

## Test plan

Test files: `crates/stapel-cli/tests/init_suites.rs`, `crates/stapel-cli/tests/init_workflow.rs`,
`crates/stapel-cli/tests/init_process.rs`, `crates/stapel-cli/tests/init.rs`,
`crates/stapel-cli/tests/cli_config.rs`, `crates/stapel-cli/tests/suites.rs`,
`crates/stapel-cli/tests/e2e_cargo.rs` and `crates/stapel-cli/tests/pilot.rs`. Runs go through `stapel cargo` with
`-j 4` and `--test-threads=4`: the targets of these files and, of the blast radius, `pyramid_flags` (it runs
`stapel suite`) and `hooks_install`; before each GREEN also `ticket_drift` (the ticket lint) and `fixtures` (the
private-data test).

Old tests that change at a RED: `init_process::this_repository_has_the_workflow` runs `stapel init` once and not
twice (step 1); `suites::runs_members` and `suites::many_members` expect `--no-fail-fast` in the calls of
`stapel suite`, not in those of `stapel check` (step 5). The golden file
`crates/stapel-cli/tests/golden/stapel_push.yml` changes in the RED of step 2. The helper `suite_stdout` of
`crates/stapel-cli/tests/suites.rs` removes `GITHUB_ACTIONS` from the environment, so the old tests pass on GitHub.
The old tests `reruns`, `writes_workflows` and `install_command` of `crates/stapel-cli/tests/init_suites.rs` compare with
that golden file, and the tests of `crates/stapel-cli/tests/init_workflow.rs` that compare with `stapel_check_cargo.yml` and
`stapel_check_junit.yml` do the same: they fail at the RED of step 2 and pass at its GREEN, with no change of their text.

| Category | Cases | Tests |
|---|---|---|
| First run | push, release and schedule with a `cron`; a second run says nothing changed; this repository | `init_suites::first_run`, `init_process::this_repository_has_the_workflow` |
| First run, the rules | an unknown level (the warning names it, no file); a rule file of the project with a level of its own | `init_suites::first_run_reads_the_rules` |
| Push workflow | the condition under the job; the trigger | `init_suites::push_runs_on_the_default_branch` |
| Grammars | the order of the three steps, in both forms | `init_workflow::check_builds_the_grammars` |
| Value of the key | a command; `5`, `""`, blanks, a line end, a tab, U+2028, U+2029; no `install`; both bad; `stapel init` on each bad one leaves the folder as it was | `cli_config::ci_check_install` |
| Starter file | the comment line; the file loads | `init::starter_names_check_install` |
| Check workflow | both forms against the golden files with the install line replaced; a command with `'`, `#`, `{INSTALL}` and `${{ }}`; no build commit; the suite workflows keep `install` | `init_workflow::check_install` |
| Second run | added, changed, removed; a hand-edited file is kept | `init_workflow::check_install_changes` |
| Every file | the arguments of cargo, in one and in two Runs | `suites::runs_members`, `suites::many_members` |
| Causes | both texts on the standard output and error of a Run with results; the faults of today | `suites::cargo_words_in_a_test`, `suites::run_faults` |
| Status of cargo | status 101 with every Member passed; a signal; status 101 in the first of two Runs (both run, one line); status 101 with a failed Member (no such line) | `suites::status_without_a_failure` |
| Messages | two failing files; a Shared name, in the suite and outside it; `should panic`; no output; the release suite | `suites::failing_messages` |
| Limits | 50 and 51 lines; 1000 and 1001 characters, not ASCII; blank lines at both ends; an escape character and a tab | `suites::message_limits` |
| Nested output | a heading of an unknown name and of an earlier failing name; a closing list of other names; `test <member> ... ok` | `suites::nested_output` |
| Order of the headings | three failing tests of one file that end in another order than their names; a Message that holds the heading of a test that failed before it | `suites::messages_in_finish_order` |
| Broken result line | text of a child process before `test <name>` and before `FAILED`; a line `running 3 tests` between the result lines; a file after it with a passing and a failing test | `suites::broken_result_line` |
| Broken result line, Shared name | a broken line in the first file, a second file that passes, and a third file in which only a test with the name of the open Message fails | `suites::shared_name_after_a_broken_line` |
| Nested output, own name | whole result lines, and a Message with a nested closing list that holds the name of its own test and another name; the same with a nested run of a second file after that list | `suites::nested_list_with_the_own_name` |
| Annotations | `true`, absent, `false`; 11 failing tests; the escapes; a name in two files; no output | `suites::annotations` |
| Real cargo, one file | a slow failing test whose name sorts first and a fast one | `e2e_cargo::failures_of_one_file` |
| Real cargo | two failing test files and one passing after them; one Message with a nested test run | `e2e_cargo::suite_prints_failures` |
| This repository | the settings; the name of the key in `docs/install.md` | `pilot::check_installs_from_main` |

After the merge the push of `main` runs the push workflow on GitHub. The skipped job on another branch and the look
of an annotation have no test here; the Review section records what the person sees when they push.

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `init_suites::first_run_reads_the_rules`, `init_suites::push_runs_on_the_default_branch`, `init_workflow::check_builds_the_grammars`, `cli_config::ci_check_install`, `init::starter_names_check_install`, `init_workflow::check_install_changes`, `suites::many_members`, `suites::cargo_words_in_a_test`, `suites::run_faults`, `suites::status_without_a_failure`, `suites::failing_messages`, `suites::message_limits`, `suites::nested_output`, `suites::messages_in_finish_order`, `suites::broken_result_line`, `suites::shared_name_after_a_broken_line`, `suites::nested_list_with_the_own_name`, `suites::annotations`, `pilot::check_installs_from_main`, `init_process::this_repository_has_the_workflow` |
| system | golden | `init_suites::first_run`, `init_workflow::check_install`, `suites::runs_members` |
| e2e | example | `e2e_cargo::suite_prints_failures`, `e2e_cargo::failures_of_one_file` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `[ci] check_install` | string, one line | one character that is not blank / not bounded | exit 1 | not a string, blank, a control character, U+2028, U+2029: exit 1 | exact text | `cli_config::ci_check_install`, `init_workflow::check_install` |
| standard output of a Run | text of libtest, UTF-8 or replaced characters | no line / not bounded | the causes of today | a text that only looks like a result, inside a Message: not counted | the last 50 lines, 1000 characters each | `suites::message_limits`, `suites::nested_output`, `suites::run_faults` |
| status of cargo | exit code or signal | 0 / 255 | — | not 0 with no failure: exit 1 | — | `suites::status_without_a_failure` |
| `GITHUB_ACTIONS` | environment value | — | no annotation | another value than `true`: no annotation | exact | `suites::annotations` |
| `.stapel/config/test-kinds/cargo.toml` at the first run | rule file | — | absent: the text that `stapel init` writes | bad: the warning of today | — | `init_suites::first_run`, `init_suites::first_run_reads_the_rules` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| GitHub Actions | the default branch has another name than `main` | the condition reads the name from the event | `init_suites::push_runs_on_the_default_branch` |
| GitHub Actions | a line of a test that looks like a command (`::error`) | each line starts with a bar | `suites::failing_messages` |
| GitHub Actions | the old command form `##[...]` inside a line | the text is passed on as it is | not promised |
| GitHub Actions | the limit of 10 error annotations in one step | the first 10 names | `suites::annotations` |
| cargo | no network, or a fault of the grammar build in the CI | the step fails and the job is red | not promised |
| cargo | several packages and test files, one of them fails | `--no-fail-fast` | `e2e_cargo::suite_prints_failures` |
| cargo | custom targets (`harness = false`), a test process that ends early | the status of cargo | `suites::status_without_a_failure` |
| cargo | `Cargo.lock` out of date, a compile error, no network | the causes of today | `suites::run_faults` |
| cargo | `.cargo/config.toml`, wrappers, runners, `CARGO_*`, `RUST_TEST_*`, build scripts | as today | not promised |
| cargo | output of libtest: `should panic`, ignored, child output | read as today; captured output goes to the Message | `suites::failing_messages`, `suites::nested_output` |
| cargo | output that a child process writes past the capture of libtest | the broken result line is lost, as today; the results of the later test files count | `suites::broken_result_line` |
| git | history shape, shallow clone, SHA-256, detached HEAD, submodules, dirty tree, configuration, commit messages | not read by the changed code | not promised |
| git | a member path with a comma, a colon or a percent sign | escaped in `file` | `suites::annotations` |
| claude-code | all dimensions | not read or run | not promised |
| scip-indexer | all dimensions | not read or run | not promised |
| os | signals | a Run stopped by a signal | `suites::status_without_a_failure` |
| os | case-insensitive files, clocks, WSL | as today | not promised |

**Review Focus:** a nested test run that ends the Message too early (`suites::nested_output`); the tests of
`stapel suite` that run on GitHub themselves, where `GITHUB_ACTIONS` is `true` (the helper removes it); the junit
form that keeps `install` by mistake (`init_workflow::check_install`); a suite that passes because only the status
of cargo shows the fault (`suites::status_without_a_failure`); an old installed `stapel` that refuses
`check_install` as an unknown field (not promised; the Plan names the install before step 9).

**Author self-check.** Done on 2026-12-22, and again after spec review round 1: each promise item maps to criteria (1: AC-4 to AC-7; 2: AC-3; 3: AC-8 to
AC-10; 4: AC-11 to AC-13; 5: AC-14, AC-15; 6: AC-1, AC-2; 7: AC-17; 8: AC-16). Done again on 2026-12-22 after the grammar step was added.

## Design

### Facts

- F-1: at the first run `refuse_bad` of `crates/stapel-cli/src/suites.rs` reads
  `.stapel/config/test-kinds/cargo.toml` from the disk (`load` of `crates/stapel-cli/src/test_kinds.rs`), but
  `stapel init` writes its files only after the whole plan is made. So the check fails and no workflow is planned.
- F-2: `run` of `crates/stapel-cli/src/suites.rs` calls cargo without `--no-fail-fast`; it looks for the causes in
  both streams also when tests ran, and for result lines also inside captured output.
- F-3: a trial with the cargo of this machine on 2026-12-22: cargo compiles every test file before it runs the first
  one; the line `Running <file>` is on the standard error, so the standard output does not name the file; a failing
  test with no output has no heading; the list after the last `failures:` holds every failing name of the file; a
  file with its own `main` and an aborted test give status 101 and no line `FAILED`.
- F-8: a trial with rustc 1.93.1 on 2026-12-23, and the source of libtest: the headings come in the order in which the
  tests end, which is the order of their result lines; only the closing list is sorted by name. A child process that
  writes to the inherited output gives `xyztest <name> ... FAILED` with several threads and
  `test <name> ... xyzFAILED` with one.
- F-4: with `--test-threads=1` an aborted test leaves the line `test <name> ... ` with no result word: today it is
  neither passed, failed nor missing. AC-10 catches it.
- F-5: `own_lines` of `crates/stapel-core/src/runner.rs` leaves out everything from the first heading to the last
  `failures:`, so it does not fit an output of several test files. `stapel check` uses it for one file; it stays.
- F-6: `CiSettings` of `crates/stapel-core/src/config.rs` denies unknown fields, so a `stapel` without this ticket
  refuses the `stapel.toml` of step 9.
- F-7: on 2026-12-22 the steps of the check workflow ran on a clone of a small project. With `[pyramid.target]` and no
  grammars `stapel check --level full` printed `pyramid: fail: no grammar library for rust: run stapel grammar build` and
  exited 1; after the grammar build it passed. With `[suites.ticket]` and no target it passed without grammars, because
  only the level `head` reads that table.

### Shape

- `crates/stapel-cli/src/test_kinds.rs` and `crates/stapel-cli/src/suites.rs`: `load` and `refuse_bad` get a form
  that takes the text of the rule file to use when the project has none; only `crates/stapel-cli/src/init.rs` gives
  it.
- `crates/stapel-cli/assets/stapel-push.yml`: the line `if:` under the job.
- `crates/stapel-cli/assets/stapel-check.yml` and `crates/stapel-cli/assets/stapel-check-junit.yml`: the step `Build grammars`,
  with the text of the suite workflows.
- `crates/stapel-core/src/config.rs`: `check_install: Option<toml::Value>`, one shared rule for both commands, the
  comment of the starter file.
- `crates/stapel-cli/src/init.rs`: `install_text` takes the workflow: for the check workflow `check_install`, else
  `install`, else the pinned command.
- New `crates/stapel-cli/src/libtest_output.rs`: reads the standard output of a Run into result lines and Messages.
  It goes line by line: `running <n> test` opens a file; result lines outside a Message count; a heading of a name
  that failed in this file opens its Message. libtest prints the headings in the order
  of the result lines (F-8), so only the heading of a name whose result line failed later ends a Message, and so
  does `failures:` followed by exactly the failing names of the file and `test result: FAILED`.
- Fix (steps 11 and 12): when no exact closing list follows for the same test file, a result line of the file was broken. Then the first
  closing list that holds the name of the open Message and is followed by `test result: FAILED` ends the Message, so
  that the later test files are read. The Message may then hold the block of the test with the broken line.
  An exact list belongs to a later file when a line `running <n> test` and then the heading of the open name stand
  before it: a Shared name failed there too.
- `crates/stapel-cli/src/suites.rs`: the argument, the causes only for a Run with no result line, the status, the
  printing of Messages and annotations.
- `.stapel/stapel.toml` of this repository:
  `check_install = "cargo install --git https://github.com/kyyyyf/stapel --branch main --locked stapel-cli"`.
- `docs/install.md`: a paragraph on `check_install` and its limit for a ticket that changes the format.
- As built: `load_with` and `refuse_bad_with` take the shipped text of the rule file; a file on the disk wins, and a
  file that is there but cannot be read is refused.
- As built: `valid_ci_command` of `crates/stapel-core/src/config.rs` is the one rule of both commands; `install` is
  looked at first. `install_text` keeps its form: the plan of the check workflow takes `check_install` before it.
- As built: `parse` of `crates/stapel-cli/src/libtest_output.rs` gives the result lines and the Messages of one Run,
  cut already; the place of a test is found in `crates/stapel-cli/src/suites.rs`, which also escapes the annotations.
- As built: the test of the real cargo removes `GITHUB_ACTIONS` from the environment too, because it runs on GitHub.

Common files with the open tickets: `crates/stapel-core/src/config.rs`, `.stapel/stapel.toml` and
`crates/stapel-cli/tests/cli_config.rs` with STP-75; the test files that look for the grammar libraries, such as
`crates/stapel-cli/tests/suites.rs` and `crates/stapel-cli/tests/e2e_cargo.rs`, with STP-77.

Rejected: a cargo call for each test file (it would name the file of a Message, but takes one start of cargo for
each); the JSON output of libtest (not stable); a branch list in the push workflow (a project with `master` would
lose its runs with no message).

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `init_suites::first_run`, `init_process::this_repository_has_the_workflow` |
| AC-2 | `init_suites::first_run_reads_the_rules` |
| AC-3 | `init_suites::push_runs_on_the_default_branch` |
| AC-4 | `cli_config::ci_check_install` |
| AC-5 | `init::starter_names_check_install` |
| AC-6 | `init_workflow::check_install` |
| AC-7 | `init_workflow::check_install_changes` |
| AC-8 | `suites::runs_members`, `suites::many_members`, `suites::broken_result_line`, `suites::shared_name_after_a_broken_line`, `e2e_cargo::suite_prints_failures` |
| AC-9 | `suites::cargo_words_in_a_test`, `suites::run_faults` |
| AC-10 | `suites::status_without_a_failure` |
| AC-11 | `suites::failing_messages`, `suites::messages_in_finish_order`, `e2e_cargo::suite_prints_failures`, `e2e_cargo::failures_of_one_file` |
| AC-12 | `suites::message_limits` |
| AC-13 | `suites::nested_output`, `suites::nested_list_with_the_own_name`, `e2e_cargo::suite_prints_failures` |
| AC-14 | `suites::annotations` |
| AC-15 | `suites::annotations` |
| AC-16 | `pilot::check_installs_from_main`, `init_process::this_repository_has_the_workflow` |
| AC-17 | `init_workflow::check_builds_the_grammars` |

## Plan

Route: full (tag `interface`), auto. The build starts when STP-77 is on `main` and `main` is merged into this branch.

1. The first run (AC-1, AC-2; tests `init_suites::first_run`, `init_suites::first_run_reads_the_rules`,
   `init_process::this_repository_has_the_workflow`): RED in `crates/stapel-cli/tests/init_suites.rs` and
   `crates/stapel-cli/tests/init_process.rs`; GREEN in `crates/stapel-cli/src/test_kinds.rs`,
   `crates/stapel-cli/src/suites.rs` and `crates/stapel-cli/src/init.rs`.
2. The push branch and the grammars (AC-3, AC-17; tests `init_suites::push_runs_on_the_default_branch`,
   `init_workflow::check_builds_the_grammars`): RED in `crates/stapel-cli/tests/init_workflow.rs`,
   `crates/stapel-cli/tests/golden/stapel_check_cargo.yml`, `crates/stapel-cli/tests/golden/stapel_check_junit.yml`,
   `crates/stapel-cli/tests/init_suites.rs` (a new test) and `crates/stapel-cli/tests/golden/stapel_push.yml`; GREEN in
   `crates/stapel-cli/assets/stapel-push.yml`, `crates/stapel-cli/assets/stapel-check.yml`,
   `crates/stapel-cli/assets/stapel-check-junit.yml` and, written by `stapel init` of the branch,
   `.github/workflows/stapel-push.yml` and `.github/workflows/stapel-check.yml`.
3. The key (AC-4, AC-5; tests `cli_config::ci_check_install`, `init::starter_names_check_install`): RED in
   `crates/stapel-cli/tests/cli_config.rs` and `crates/stapel-cli/tests/init.rs`; GREEN in
   `crates/stapel-core/src/config.rs`.
4. The check workflow (AC-6, AC-7; tests `init_workflow::check_install`, `init_workflow::check_install_changes`): RED
   in `crates/stapel-cli/tests/init_workflow.rs`; GREEN in `crates/stapel-cli/src/init.rs`.
5. Every test file (AC-8, AC-9, AC-10; tests `suites::runs_members`, `suites::many_members`,
   `suites::cargo_words_in_a_test`, `suites::status_without_a_failure`): RED in
   `crates/stapel-cli/tests/suites.rs`; GREEN in `crates/stapel-cli/src/suites.rs`. The old tests of the causes stay.
6. The messages, with no limit yet (AC-11, AC-13; tests `suites::failing_messages`,
   `suites::nested_output`, `e2e_cargo::suite_prints_failures`): RED in `crates/stapel-cli/tests/suites.rs` and
   `crates/stapel-cli/tests/e2e_cargo.rs`; GREEN in `crates/stapel-cli/src/libtest_output.rs`,
   `crates/stapel-cli/src/suites.rs` and `crates/stapel-cli/src/main.rs`.
7. The limits (AC-12; test `suites::message_limits`): RED in `crates/stapel-cli/tests/suites.rs`; GREEN in
   `crates/stapel-cli/src/libtest_output.rs`.
8. The annotations (AC-14, AC-15; test `suites::annotations`): RED in `crates/stapel-cli/tests/suites.rs`; GREEN in
   `crates/stapel-cli/src/suites.rs`.
9. This repository (AC-16; test `pilot::check_installs_from_main`): RED in `crates/stapel-cli/tests/pilot.rs`; GREEN
   in `docs/install.md`, `.stapel/stapel.toml` and, written by `stapel init` of the branch, `.github/workflows/stapel-check.yml`. Before
   the GREEN the orchestrator installs `stapel` from this branch, when no `stapel check` runs in another worktree,
   and edits `.stapel/stapel.toml` through its dialog.
10. The order of the headings (AC-11; tests `suites::messages_in_finish_order`, `suites::failing_messages`,
    `e2e_cargo::failures_of_one_file`): RED in the text that `suites::failing_messages` gives to the suite, in
    `crates/stapel-cli/tests/suites.rs` and `crates/stapel-cli/tests/e2e_cargo.rs`; GREEN in
    `crates/stapel-cli/src/libtest_output.rs`.
11. A broken result line (AC-8; test `suites::broken_result_line`): RED in `crates/stapel-cli/tests/suites.rs`; GREEN in
    `crates/stapel-cli/src/libtest_output.rs`.
12. A Shared name after a broken line (AC-8; test `suites::shared_name_after_a_broken_line`): RED in
    `crates/stapel-cli/tests/suites.rs`; GREEN in `crates/stapel-cli/src/libtest_output.rs`. A coverage commit
    `step 12 coverage:` adds `suites::nested_list_with_the_own_name` (AC-13).

## Review

Reviewers: spec review by `stapel-spec-reviewer`; two criteria reviews by `stapel-spec-reviewer`, both clean. Code review:

| Round | Scope | Reviewers |
|---|---|---|
| 1 | steps 1 to 9, the merge of STP-75 included | reviewer, external, drift |
| 2 | steps 10 and 11, the whole ticket | reviewer, external, drift |
| 3 | step 12, the whole ticket | reviewer, external |
| merge | the merge 9825cd4a of STP-75 | reviewer, external, drift |

Round 1 found one HIGH and one MEDIUM fault, both in the reader of the libtest output; a trial with rustc 1.93.1
confirmed them (F-8). Round 2 found a MEDIUM fault in the repair. Round 3 has no HIGH and no MEDIUM finding, and the merge
round has no finding.

The full check at `c7122142` passes: 12 steps, 1800 tests, 0 failed, the pyramid holds; the tests ran 1064 s. The
end-to-end tests, which the check leaves out, pass too: 7 of 7 at `a9ead28e`. The tests of
`crates/stapel-cli/tests/suites.rs` also pass with `GITHUB_ACTIONS=true` (step 9).

Not seen yet, because it needs a push: the skipped push job on another branch, the look of an annotation on GitHub, and
the first check run that installs `stapel` from `main`.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 0 | 5 | 6 | 0 | defer 2, no-change 1, patch 8 |
| code-review | 1 | drift, external, reviewer | 1 | 1 | 3 | 0 | defer 1, no-change 2, patch 2 |
| code-review | 2 | drift, external, reviewer | 0 | 1 | 5 | 0 | no-change 2, patch 4 |
| code-review | 3 | external, reviewer | 0 | 0 | 5 | 0 | defer 4, no-change 1 |
| code-review | merge:9825cd4a | drift, external, reviewer | 0 | 0 | 3 | 0 | no-change 3 |
| criteria-review | c-5f7b0b9c511d | external | 0 | 0 | 1 | 0 | no-change 1 |
| criteria-review | c-6e85c05cc552 | external | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-75:7d92132e:bd68ab0d | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-75:f37e9d90:bd68ab0d | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-76:5303397d:bd68ab0d | depends | 0 | 0 | 1 | 0 | open 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | c712214 | 2026-12-23T15:18:43Z | cached 9, pass 3 |
<!-- stapel:review:end -->

## Summary

The CI has no known fault of plan item 3.2e any more:

- The check of a ticket branch installs `stapel` from `main` (`[ci] check_install`), so a ticket cannot weaken its own
  check. The check workflow also builds the grammars.
- The push workflow runs only on the default branch.
- `stapel suite` runs every test file after a failing one, prints the output of each failing test, and on GitHub adds up
  to 10 error annotations. It fails also when cargo fails and no test failed.
- The first `stapel init` writes the suite workflows.

What a person notices: a ticket that changes the format of `stapel.toml`, or that needs its own new `stapel`, has a red
check on GitHub until it is on `main`. This is in the Frame and in `docs/install.md`. This ticket is the first such case:
the `stapel` of `main` does not know `check_install`.

Decisions of the agent, for the person to overrule: all are in Decisions with the mark `agent`.

Deferred, all LOW:

- CX3-1: a test that prints two nested runs in which its own name fails gets a shorter Message.
- CX3-2, CR3-1: a broken result line, a Shared name that fails in two files and a failure with no output together lose the
  results of the files between; the suite still fails.
- CX1-3, CR3-2: two missing tests (a rule file that cannot be read; the junit form when `check_install` changes).
- SR1-4: no limit on the number of messages. SR1-11: `RUST_TEST_*` is not promised.

Measures: 12 steps against 23 of STP-75; 9 were planned and 3 came from code review. `ticket.md` has about 39 KB against
63 KB. Three code review rounds against five and a merge round. A fact on libtest in the Design was wrong (F-3 did not
cover the order of the headings), and the tests with stand-in output repeated the error; a test with the real cargo and
two failures in one file would have shown it before the review.
