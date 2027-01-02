# STP-91 — Tests that cannot touch the real repository

## Description

Source: `docs/PLAN.md`, phase 5, item 5.15f (ledger 2027-01-02). Git sets `GIT_` variables for its hooks, and a person can export them.

### Frame

**Problem.** The tests start git, `stapel` and shell scripts in temporary folders, and each of these programs gets the `GIT_` variables of the test process. When the tests run from a git hook
of a linked worktree, `GIT_DIR` names the repository of the person: the `git init`, `git config` and `git commit` of a fixture then work on that repository.

**Plan item:** 5.15f.

**Risk tags:** none

**Non-goals.** A change in the program `stapel`; the same protection for the tests of a project that uses stapel.

**Promise (closed list).**

1. A program that an integration test of this workspace starts (a file `crates/*/tests/*.rs`) gets no `GIT_` variable of the shell or the hook that started the tests. A variable that the test itself sets still arrives.
2. With the variables of another repository set, the shared helpers of the tests work on their own temporary repository and change nothing in the other one.
3. A new test file that starts a program without this protection fails a test.
4. The deferred findings of STP-90 about `crates/stapel-cli/tests/check_git_variables.rs` are closed: X1-4, R1-1, X2-1, R2-1, X2-2, X2-3, D2-1, R2-2.

**Not promised.** A program that a test file starts only through a helper of another crate: the scan of item 3 reads the text of the file. Linux before the CI run after the merge: there is no Linux on this machine.
The local helper of `crates/stapel-cli/tests/git_calls.rs`, which drops the same variables again: it stays. Unit tests inside `crates/*/src`: none starts a program today. What cargo itself does before a test starts. Other systems than macOS and Linux. Other variables, such as `HOME`.

**Prior art.** STP-90 (the check drops four variables of its own process; the helper `stapel` of its test file drops them for one program only).

**Size.** About 40 lines in the test kit, 10 in old test files and 250 test lines; 2 Plan steps. Route: full, auto (more than 100 lines).

<!-- stapel:places:begin -->
- places: 8 indexed, 0 unknown, 0 new, 1 not indexed
- place: crates/stapel-testkit/src/lib.rs
- place: crates/stapel-cli/tests/common/mod.rs
- place: crates/stapel-cli/tests/check_git_variables.rs
- place: crates/stapel-cli/tests/cli.rs
- place: crates/stapel-cli/tests/grammar_library.rs
- place: crates/stapel-core/tests/git_read.rs
- place: crates/stapel-core/tests/red_fails_closed.rs
- place: crates/stapel-core/tests/spec_delta_read.rs
- place: crates/stapel-core/Cargo.toml
- radius: 0 dependent, 0 unit, 120 test, 0 system

```
test crates/stapel-cli/tests/answer.rs
test crates/stapel-cli/tests/answer_permit.rs
test crates/stapel-cli/tests/attention.rs
test crates/stapel-cli/tests/brief.rs
test crates/stapel-cli/tests/brief_places.rs
test crates/stapel-cli/tests/build_permit.rs
test crates/stapel-cli/tests/cargo_lock.rs
test crates/stapel-cli/tests/check.rs
test crates/stapel-cli/tests/check_cache.rs
test crates/stapel-cli/tests/check_failing.rs
test crates/stapel-cli/tests/check_git_variables.rs
test crates/stapel-cli/tests/check_guards.rs
test crates/stapel-cli/tests/check_history.rs
test crates/stapel-cli/tests/check_history_reason.rs
test crates/stapel-cli/tests/check_junit.rs
test crates/stapel-cli/tests/check_levels.rs
test crates/stapel-cli/tests/check_node.rs
test crates/stapel-cli/tests/check_project.rs
test crates/stapel-cli/tests/check_queue.rs
test crates/stapel-cli/tests/check_spec.rs
test crates/stapel-cli/tests/check_target_change.rs
test crates/stapel-cli/tests/check_times.rs
test crates/stapel-cli/tests/cli_config.rs
test crates/stapel-cli/tests/close.rs
test crates/stapel-cli/tests/close_agent.rs
test crates/stapel-cli/tests/close_delta.rs
test crates/stapel-cli/tests/close_ledger.rs
test crates/stapel-cli/tests/close_report.rs
test crates/stapel-cli/tests/closed_pipe.rs
test crates/stapel-cli/tests/contract.rs
test crates/stapel-cli/tests/criteria_review.rs
test crates/stapel-cli/tests/decisions.rs
test crates/stapel-cli/tests/depends.rs
test crates/stapel-cli/tests/e2e_cargo.rs
test crates/stapel-cli/tests/export.rs
test crates/stapel-cli/tests/fixtures.rs
test crates/stapel-cli/tests/flow.rs
test crates/stapel-cli/tests/git_calls.rs
test crates/stapel-cli/tests/grammar_build.rs
test crates/stapel-cli/tests/grammar_library.rs
```
- left out: 80 of 120 lines
<!-- stapel:places:end -->

### Decisions

- 2027-01-02: Decision (person): this is the next ticket, before 5.4 and 5.9a (ledger, STP-90).
- 2027-01-02: Decision (agent): the variables are dropped once, when a test program starts, and not at each start of git. About 110 places in 45 files start git directly, and scripts, hooks and `stapel` start it too; one drop covers them all and no place can be missed.
- 2027-01-02: Decision (agent): every variable whose name starts with `GIT_` is dropped, not only the four of STP-90. The author, the date or the configuration of a hook also changes the result of a fixture.
- 2027-01-02: Decision (agent): no new external package. The drop is a start-up function of the object file, about 15 lines; a trial on macOS worked with and without optimization (Design, F-3).
- 2027-01-02: Assumption (agent): the start-up function works on Linux in the same way through `.init_array`; the CI run on `ubuntu-latest` after the merge shows it, because the tests of AC-1 and AC-2 run there.
- 2027-01-02: Decision (agent): `stapel-core` gets `stapel-testkit` as a dev-dependency, because three of its test files start git.
- 2027-01-02: Decision (agent): the drop stands in the test program and not in each helper, which the text of item 5.15f names. So it also protects the direct calls of git and the files without the shared helpers. The purpose of the item is the same; the `stapel ok` of this Contract confirms it.
- 2027-01-02: Decision (person): the two local commits of step 1 are replaced by a new pair. The first RED held the test kit too, and the check refuses a RED that changes code; the Plan of step 1 says it right now.
- 2027-01-02: Decision (agent): after code review round 1 the scan looks for the word `Command` in any form, and a new test reads each module `common` (AC-8). Both stay inside item 3 of the promise.
- 2027-01-02: Decision (person): the scan reads a file with the lexer of `stapel-core` and not line by line (CR1 of the criteria review).

## Spec

Terms:

- **Hook variables**: every environment variable whose name starts with `GIT_` and that the test process has when it starts.
- **Start-up drop**: the removal of the Hook variables from the test process before its first test runs.
- **Starting test file**: a file `crates/*/tests/*.rs` whose text holds `Command`, `assert_cmd`, `cargo_bin` or `git::`.
- **Drop line**: the item `mod common;` or the item `stapel_testkit::drop_git_variables!();` in the code of a file as `helper_text` of `crates/stapel-core/src/rust_tests.rs` gives it: without comments and without test functions. Right before the item stands nothing, a `;`, a `}` or an inner attribute `#![...]`. So an item under `#[...]` or as the first one in a block does not count.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a test process starts with Hook variables THE programs that its tests start get none of them; the other variables, and a `GIT_` variable that the test sets on the program, arrive. | `test_git_variables::no_variable_arrives` |
| AC-2 | WHEN Hook variables name another repository THE shared helpers of `crates/stapel-cli/tests/common/mod.rs` that start git or `stapel` work on the repository of their folder, and every file of the other repository, its git folder included, stays as it was. | `test_git_variables::helpers_stay_in_their_folder` |
| AC-3 | IF a Starting test file has no Drop line, or a folder `crates/*/tests/*/` holds a test program of its own (`main.rs`), THEN a test fails and names the file. | `test_git_variables::every_file_has_the_drop` |
| AC-4 | IF git finds the repository only through `GIT_DIR` THEN the refused `stapel check` leaves every file of that git folder as it was. | `check_git_variables::only_through_git_dir` |
| AC-5 | WHEN a Repository variable of STP-90 names another repository THE `stapel check` leaves every file of the git folder of that repository as it was. | `check_git_variables::another_repository` |
| AC-6 | IF a `pre-commit` hook starts `stapel check` while a change is only in the index and the file in the work tree equals `HEAD` THEN the check exits 2 and its message holds `uncommitted changes`. | `check_git_variables::staged_only_in_pre_commit` |
| AC-7 | WHEN a `pre-commit` hook of `git commit -a` starts `stapel check` THE entries of the index of the repository stay as they were, not only those of the temporary index of the hook. | `check_git_variables::refused_in_pre_commit` |
| AC-8 | IF a module `common` (`crates/*/tests/common/mod.rs` or `crates/*/tests/common.rs`) has no Drop line with the macro THEN a test fails and names the file. | `test_git_variables::common_modules_have_the_drop` |

### Guarantees

- **Promised:** item 1 by AC-1; item 2 by AC-2; item 3 by AC-3 and AC-8; item 4 by AC-1 and AC-2 (X1-4, R1-1), AC-4 (X2-1, R2-1), AC-5 (X2-2, its part b), AC-6 (R2-2), AC-7 (D2-1), and by two repairs with no
  criterion: `check_git_variables::empty_or_missing` takes the State of the main checkout before the check (X2-2, its part d), and the comment at the top of the file names all criteria of STP-90 (X2-3, seen by review only).
- **Not promised:** the Frame's list.
- **After the merge:** the CI run on Linux shows AC-1 and AC-2 there.

## Test plan

New file `crates/stapel-cli/tests/test_git_variables.rs`. A test of AC-1 or AC-2 starts its own test program again (its path comes from `stapel_testkit::test_binary_path`, `--exact` with its own name) with the variables set and with one marker variable
`STAPEL_TEST_PROBE`; the second process sees the marker and does the work of the probe, and the first one judges. All repositories are temporary, so a failing test touches nothing real.
The cases of `test_git_variables::helpers_stay_in_their_folder` are the helpers `git_repo`, `git_config`, `git_in`, `git_identity`, `commit`, `commit_in`, `commit_dated` and `stapel`.
`test_git_variables::every_file_has_the_drop` scans the real files and a small table of sample texts, good and bad.
The program does not change, so the tests of step 2 pass when they are written. The builder shows that each one can fail with a short change that is taken back (a file written into the git folder, a Drop line taken out) and reports it.
A stricter test that fails on the unchanged program is a defect of `stapel`: the builder stops, and it becomes a finding for a ticket of its own.
Changed old tests, all in `crates/stapel-cli/tests/check_git_variables.rs`: `check_git_variables::only_through_git_dir`, `check_git_variables::another_repository`, `check_git_variables::empty_or_missing`, `check_git_variables::refused_in_pre_commit`. They become
stricter, and the local helper `stapel` of that file goes away, since the Start-up drop does its work.
Light tests through `stapel cargo` with `-j 4` and `--test-threads=4`: the targets `test_git_variables`, `check_git_variables`, `git_calls`, `cli`, `grammar_library`, `hooks_install`, `init_local`, `source_layout`, `runner_names` of `stapel-cli`, and
`git_read`, `red_fails_closed`, `spec_delta_read` of `stapel-core`; before each GREEN also `ticket_drift` (the ticket lint) and `fixtures` (the private-data test). The full suite runs in `stapel check`.

| Category | Cases | Tests |
|---|---|---|
| Environment | the four variables that name a repository; `GIT_AUTHOR_NAME`, `GIT_CONFIG_COUNT`; an empty value; a value that is not UTF-8; `PATH` and a variable `GITX_A` stay; a `GIT_` variable that the test sets on a program arrives | `test_git_variables::no_variable_arrives` |
| Another repository | all four variables name it; each shared helper | `test_git_variables::helpers_stay_in_their_folder` |
| Scan | real files; samples: each form of the Drop line; neither; no program; the line in each form of comment, in a string, first in a block, under `#[cfg(any())]` (also with a comment between, also over several lines), after `#![allow(dead_code)]` (passes); `use std::process::Command as C;` and `use std::process::{Command, Stdio};` with no Drop line; a `main.rs` in a folder | `test_git_variables::every_file_has_the_drop` |
| Modules | each real `common` module; samples: the line of the macro, no line, only `mod common;` | `test_git_variables::common_modules_have_the_drop` |
| Git folder apart | every file of it | `check_git_variables::only_through_git_dir` |
| Foreign git folder | every file of it; each variable alone and all four | `check_git_variables::another_repository` |
| Main checkout first | the State of the main checkout is taken before the check; each variable empty and with a missing path | `check_git_variables::empty_or_missing` |
| Only staged | main checkout; linked worktree | `check_git_variables::staged_only_in_pre_commit` |
| Two indexes | `git commit -a` in the main checkout and in a linked worktree | `check_git_variables::refused_in_pre_commit` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `test_git_variables::no_variable_arrives`, `test_git_variables::helpers_stay_in_their_folder`, `test_git_variables::every_file_has_the_drop`, `test_git_variables::common_modules_have_the_drop`, `check_git_variables::only_through_git_dir`, `check_git_variables::another_repository`, `check_git_variables::empty_or_missing`, `check_git_variables::staged_only_in_pre_commit`, `check_git_variables::refused_in_pre_commit` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| A Hook variable | name and value | none / not bounded | dropped | a value that is not UTF-8: dropped | the name decides, the value is not read | `test_git_variables::no_variable_arrives` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | `GIT_*` environment | dropped for every test program that starts a program | `test_git_variables::no_variable_arrives` |
| git | hooks | the variables of a hook are the case of AC-2 | `test_git_variables::helpers_stay_in_their_folder` |
| git | linked worktrees | the hook cases run there too | `check_git_variables::staged_only_in_pre_commit` |
| git | every other dimension | as today | not promised |
| os | macOS and Linux | both start the function; another system does not compile the tests | not promised |
| cargo | every dimension | as today | not promised |

**Review Focus:** the start-up function left out by the linker (`test_git_variables::no_variable_arrives`); a test program without the module `common` (`test_git_variables::every_file_has_the_drop`);
a helper that gets the variables back (`test_git_variables::helpers_stay_in_their_folder`); a test that needs a variable it sets itself (`test_git_variables::no_variable_arrives`).

**Author self-check.** Done on 2027-01-02: each promise item maps to criteria in Guarantees, each criterion to a test in the Test plan, the Proof and the Plan; the Facts come from the code at `8f7f380d` and from the trial. Again after spec review round 1 (9 findings), and after code review round 1.

## Design

### Facts

- F-1: about 110 calls start git directly in the integration tests, in `crates/stapel-cli/tests` (45 files) and in `crates/stapel-core/tests` (three files); others start `stapel`, `sh` and hook scripts.
- F-2: each test file of `stapel-cli` that starts a program has the module `common`, except `crates/stapel-cli/tests/cli.rs` and `crates/stapel-cli/tests/grammar_library.rs`. In `stapel-core` the files are
  `crates/stapel-core/tests/git_read.rs`, `crates/stapel-core/tests/red_fails_closed.rs` and `crates/stapel-core/tests/spec_delta_read.rs`.
- F-3: a trial on macOS with a test program of one file: a function in the section `__DATA,__mod_init_func` removed the variables with a given prefix before the first test, with optimization 0 and 3, also one with an empty value; `PATH` stayed.
- F-4: at the start of a process there is one thread, so the change of the environment is safe there.
- F-5: `stapel-testkit` is named only under `dev-dependencies` (`cli::workspace_has_seven_members`).

### The change

`crates/stapel-testkit/src/lib.rs` gets the function `drop_git_variables` (unsafe: one thread), which removes every variable of the process whose name starts with `GIT_`, and the macro `drop_git_variables!`, which
places a static pointer to a start-up function in the section of the system: `__DATA,__mod_init_func` on macOS, `.init_array` on Linux. The macro stands in the crate of the test itself, so the linker keeps it. On
another system the macro is a compile error. `crates/stapel-cli/tests/common/mod.rs` holds the line `stapel_testkit::drop_git_variables!();` for every file with that module; the five files of F-2 hold it themselves.

Rejected: a helper `git()` in place of each direct call, because scripts, hooks and `stapel` would still get the variables and 45 files would change; the package `ctor`, a new dependency for 15 lines;
`[env]` in a cargo configuration file, which can set a variable but cannot remove one.

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `test_git_variables::no_variable_arrives` |
| AC-2 | `test_git_variables::helpers_stay_in_their_folder` |
| AC-3 | `test_git_variables::every_file_has_the_drop` |
| AC-4 | `check_git_variables::only_through_git_dir` |
| AC-5 | `check_git_variables::another_repository` |
| AC-6 | `check_git_variables::staged_only_in_pre_commit` |
| AC-7 | `check_git_variables::refused_in_pre_commit` |
| AC-8 | `test_git_variables::common_modules_have_the_drop` |

## Plan

Route: full, auto.

1. The Start-up drop (AC-1, AC-2; tests `test_git_variables::no_variable_arrives`, `test_git_variables::helpers_stay_in_their_folder`): RED adds only `crates/stapel-cli/tests/test_git_variables.rs`; GREEN adds the
   function and the macro in `crates/stapel-testkit/src/lib.rs`, the line of the macro in `crates/stapel-cli/tests/common/mod.rs`, `crates/stapel-cli/tests/cli.rs`, `crates/stapel-cli/tests/grammar_library.rs`,
   `crates/stapel-core/tests/git_read.rs`, `crates/stapel-core/tests/red_fails_closed.rs` and `crates/stapel-core/tests/spec_delta_read.rs`, and the dev-dependency in `crates/stapel-core/Cargo.toml` with `Cargo.lock`.
2. Tests only (AC-3 to AC-7; tests `test_git_variables::every_file_has_the_drop`, `check_git_variables::staged_only_in_pre_commit`, `check_git_variables::only_through_git_dir`, `check_git_variables::another_repository`,
   `check_git_variables::empty_or_missing`, `check_git_variables::refused_in_pre_commit`): one commit `step 2 coverage:` with a line `history:`, in `crates/stapel-cli/tests/check_git_variables.rs` and, only the one new function with its helpers inside it, in
   `crates/stapel-cli/tests/test_git_variables.rs`.
3. Tests only (R1-1 to R1-4; AC-3, AC-8; tests `test_git_variables::common_modules_have_the_drop`, `test_git_variables::every_file_has_the_drop`): one commit `step 3 coverage:` with a line `history:`, in
   `crates/stapel-cli/tests/test_git_variables.rs`, with the comment at its top.

## Review

Spec review: no HIGH finding; the Drop line got an exact definition, and Linux before the CI run went to Not promised.

Criteria review after code review round 1: the first new rule for the scan refused two files that are protected (`#![allow(...)]` before `mod common;`), a HIGH finding. The person chose to read the files with the lexer.
The next round left one LOW finding about a contrived form.

Code review round 1: the drop itself had no defect. The scan missed `use std::process::{Command, ...}` (HIGH) and did not look into the module `common` (MEDIUM); step 3 repairs both. Round 2 left three LOW findings about the samples of the scan.

The Proof has no row for `check_git_variables::empty_or_missing`, because the ticket lint refuses a row without a criterion; the Test plan and Guarantees name it.

The first two commits of step 1 were replaced before any review, with the consent of the person: their RED held the test kit too, which the check refuses.

Trials of the builder: each new or stricter test but `check_git_variables::staged_only_in_pre_commit` was seen to fail with a short change that was taken back. That one shares its hook script with `check_git_variables::refused_in_pre_commit`, whose trial failed as it must.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 0 | 3 | 6 | 0 | defer 1, patch 8 |
| code-review | 1 | reviewer | 1 | 1 | 4 | 0 | no-change 2, patch 4 |
| code-review | 2 | reviewer | 0 | 0 | 3 | 0 | defer 2, no-change 1 |
| criteria-review | c-3d7b14182bfe | external | 1 | 0 | 3 | 0 | patch 4 |
| criteria-review | c-74a6eb95da17 | external | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-88:fae4c2da:3a4f4c7a | depends | 0 | 0 | 1 | 0 | open 1 |
| dependency | STP-89:7061b6f1:3a4f4c7a | depends | 0 | 1 | 0 | 0 | no-change 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | a4c0f07 | 2027-01-02T14:06:16Z | pass 1 |
| head | pass | f12c13b | 2027-01-02T16:19:00Z | cached 1 |
<!-- stapel:review:end -->

## Summary

A test program of this workspace removes every `GIT_` variable from its environment before its first test. So git, `stapel`, scripts and hooks that a test starts can no longer work on the repository of the person, also when a git hook starts the tests. The program `stapel` did not change.

What changes for a person who writes tests: a new test file that starts a program needs `mod common;` or the line `stapel_testkit::drop_git_variables!();`. A test names the file that lacks it. On a system other than macOS and Linux the tests do not compile.

Full check: 2041 tests passed, 0 failed; 2036 before the ticket. Not shown yet: Linux. The CI run after the merge shows it.

Closed from STP-90: X1-4, R1-1, X2-1, R2-1, X2-2, X2-3, D2-1, R2-2.

Deferred:

- R2-1, LOW: `test_git_variables::common_modules_have_the_drop` refuses an inner attribute right before the macro, which the Term allows. The failure is on the safe side.
- R2-3, LOW: some conditions of the scan have no sample of their own.
- SR1-1, outside: the drop stands in the test program and not in each helper, as the text of item 5.15f says. The person confirmed the promise with this difference.

After this ticket STP-89 merges main and adds the line to its new test files that start a program.

What did not go well: the Plan put the test kit into the RED of step 1, and the first two definitions of the scan were too narrow, then too strict. A text rule over many files is tried on the real files before the spec review.
