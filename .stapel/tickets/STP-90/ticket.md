# STP-90 — stapel check works only in its own copy when GIT_ variables are set

## Description

Source: `docs/PLAN.md`, phase 5, item 5.15e (ledger 2027-01-01). Git sets such variables for its hooks, and a person can export them.

### Frame

**Problem.** `stapel check` passes the `GIT_` variables of its environment to every git call, also to `git checkout --force` and `git clean -fdx` of the
check copy. Git then works on the real tree: ignored files are lost, the branch is left with a detached `HEAD`, and the check gives a false `no-red`.

**Plan item:** 5.15e.

**Risk tags:** `data` (files and the branch of the person).

**Non-goals.** A change in another command; a message about the variables; a second way to name the repository of a check.

**Promise (closed list).**

1. `stapel check`, with each of its options, works on the repository of the folder it runs in, whatever `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` and `GIT_COMMON_DIR` say.
   Its result is the result without them.
2. With these variables set, `stapel check` changes no file, no branch, no `HEAD` and no index entry of the repository, or of the one that a variable names,
   other than the records it writes today.
3. `stapel check` can run from a git hook.

**Not promised.** The other variables of git, such as `GIT_OBJECT_DIRECTORY`, `GIT_NAMESPACE` and `GIT_CONFIG_COUNT`: they reach git as today. A repository that git finds only
through `GIT_DIR`: the check refuses it. The other commands of `stapel`, which pass the variables on or drop them as today. Files lost before this ticket.

**Prior art.** STP-87 (`Git::without_git_variables` for `stapel depends`; the test of the git calls, which leaves `check` out of its run with `GIT_WORK_TREE`).

**Size.** About 20 source lines and 250 test lines; 1 Plan step. Route: full, auto (risk tag).

<!-- stapel:places:begin -->
- places: 2 indexed, 0 unknown, 0 new, 0 not indexed
- place: crates/stapel-core/src/git.rs
- place: crates/stapel-cli/src/check.rs
- radius: 95 dependent, 1 unit, 19 test, 107 system

```
unit crates/stapel-cli/src/table_props.rs
system crates/stapel-cli/tests/answer.rs
system crates/stapel-cli/tests/answer_permit.rs
system crates/stapel-cli/tests/attention.rs
system crates/stapel-cli/tests/brief.rs
system crates/stapel-cli/tests/brief_places.rs
system crates/stapel-cli/tests/build_permit.rs
system crates/stapel-cli/tests/cargo_lock.rs
system crates/stapel-cli/tests/check.rs
test crates/stapel-cli/tests/check_cache.rs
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
system crates/stapel-cli/tests/fixtures.rs
system crates/stapel-cli/tests/flow.rs
system crates/stapel-cli/tests/git_calls.rs
system crates/stapel-cli/tests/grammar_build.rs
```
- left out: 182 of 222 lines
<!-- stapel:places:end -->

### Decisions

- 2027-01-01: Decision (person): this defect is a ticket of its own, before 5.4 and 5.9a (ledger, STP-87).
- 2027-01-01: Decision (agent): the trial ran on small new repositories (Design, Facts). `GIT_DIR` alone is a defect too: the check passes and leaves `HEAD` detached.
- 2027-01-01: Decision (agent): `stapel new` stays out. The trial showed no change of the repository with `GIT_DIR`, with `GIT_WORK_TREE` beside it, or with `GIT_INDEX_FILE`.
- 2027-01-01: Decision (agent): the check drops the variables and does not refuse. A git hook sets some of them by itself, and the folder already names the repository.
- 2027-01-01: Decision (agent): no message. In a hook the line would come at each run, and nobody has to act on it.
- 2027-01-01: Assumption (agent): `GIT_COMMON_DIR` is dropped although the trial showed no damage with the right folder in it; with another repository in it the check would read foreign commits.

## Spec

Terms:

- **Repository variables**: `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` and `GIT_COMMON_DIR`.
- **State of a repository**: its tracked, untracked and ignored files with their content, its `HEAD`, its branches and the entries of its index; without the records that a check writes today.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN Repository variables name the repository of the folder THE `stapel check` gives the exit code and the step and suite results of a run without them, in the main checkout and in a linked worktree. | `check_git_variables::same_result` |
| AC-2 | WHEN Repository variables name the repository of the folder THE `stapel check` leaves the State of a repository as it was, an ignored file and the branch of `HEAD` included. | `check_git_variables::nothing_moves` |
| AC-3 | WHEN a Repository variable names another repository, is empty or names a missing path THE `stapel check` judges the ticket of its own folder and leaves the State of both repositories as it was. | `check_git_variables::another_repository` |
| AC-4 | WHEN a Repository variable names another repository THE `stapel check --list` and `stapel check --history` print what they print without it. | `check_git_variables::list_and_history` |
| AC-5 | WHEN a git hook starts `stapel check` THE check passes and leaves the State of the repository as it was. | `check_git_variables::from_a_git_hook` |
| AC-6 | WHEN `stapel check` calls git THE call has none of the Repository variables. The calls of the other commands stay as today. | `git_calls::calls_match_the_golden` |
| AC-7 | IF git finds the repository only through `GIT_DIR` THEN `stapel check` exits 2, prints the text of git that the folder is not a git repository, and changes nothing. | `check_git_variables::only_through_git_dir` |

### Guarantees

- **Promised:** item 1 by AC-1, AC-3, AC-4, AC-6 and AC-7; item 2 by AC-2, AC-3 and AC-6; item 3 by AC-5.
- **Not promised:** the Frame's list.
- **After the merge:** nothing to run in a project.

## Test plan

One new file, `crates/stapel-cli/tests/check_git_variables.rs`. Each test makes its own repositories in temporary folders, with the fake cargo of `crates/stapel-cli/tests/common/mod.rs`, and sets the
variables only on the process it starts. Each test that expects a passing check first asserts that the same check without the variables passes, so that a broken fixture fails.
Old test that changes, with its golden file `crates/stapel-cli/tests/golden/git_calls.txt`, in the RED commit: `git_calls::calls_match_the_golden` runs `check` and `check --list` with
`GIT_WORK_TREE` too and expects the calls of the run without the variables. Nothing else in the golden file changes.
Light tests through `stapel cargo` with `-j 4` and `--test-threads=4`: the targets `check_git_variables`, `git_calls`, `check`, `check_levels`, `check_history`, `check_queue`, `check_guards`,
`check_junit`, `check_project`, `depends`, `parallel` and `source_layout`; before the GREEN also `ticket_drift` (the ticket lint) and `fixtures` (the private-data test). The full suite runs in `stapel check`.

| Category | Cases | Tests |
|---|---|---|
| Result | `GIT_DIR`; `GIT_WORK_TREE`; both; all four; each in the main checkout and in a linked worktree | `check_git_variables::same_result` |
| State | the same cases; an ignored file, and `HEAD` on its branch | `check_git_variables::nothing_moves` |
| Another repository | each variable alone and all four, with a second repository that has its own ignored file, commits and index; `GIT_DIR` empty; `GIT_INDEX_FILE` with a missing path, which is not created | `check_git_variables::another_repository` |
| Reading options | `--list` and `--history` with `GIT_DIR` of a second repository | `check_git_variables::list_and_history` |
| Hook | a `post-commit` hook in a linked worktree that starts the check | `check_git_variables::from_a_git_hook` |
| Calls | every command of the old test, `check` with `GIT_WORK_TREE` too | `git_calls::calls_match_the_golden` |
| No repository | a folder with `.stapel/` and no `.git`, its git folder elsewhere and named by `GIT_DIR` | `check_git_variables::only_through_git_dir` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | golden | `git_calls::calls_match_the_golden` |
| system | example | `check_git_variables::same_result`, `check_git_variables::nothing_moves`, `check_git_variables::another_repository`, `check_git_variables::list_and_history`, `check_git_variables::from_a_git_hook`, `check_git_variables::only_through_git_dir` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| A Repository variable | path | not set / not bounded | dropped like any value | a missing path: dropped | the value is not read | `check_git_variables::another_repository` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | `GIT_*` environment: the Repository variables | dropped for the whole check | `check_git_variables::same_result` |
| git | `GIT_*` environment: the other variables | as today | not promised |
| git | linked worktrees | the worktree of the folder is checked | `check_git_variables::same_result` |
| git | hooks | a check that a hook starts works | `check_git_variables::from_a_git_hook` |
| git | dirty tree: ignored files | they stay | `check_git_variables::nothing_moves` |
| git | dirty tree: staged, unstaged, untracked files | refused as today, judged by the own index of the folder | not promised |
| git | history shape; shallow clone; object format; submodules; odd paths; control bytes; other configuration | as today | not promised |
| cargo | environment of the runs | a run gets only the allowed variables, as today | not promised |
| os | processes, names, time | as today | not promised |

**Review Focus:** a git call before the variables are dropped (`git_calls::calls_match_the_golden`); a `HEAD` that is detached while the check passes (`check_git_variables::nothing_moves`);
a variable with an empty value or a missing path (`check_git_variables::another_repository`); the own `GIT_INDEX_FILE` of `stapel export` and `stapel review start` (`git_calls::calls_match_the_golden`).

**Author self-check.** Done on 2027-01-01: each promise item maps to criteria in Guarantees, each criterion to a test in the Test plan, the Proof and the Plan; the Facts come from the code at `9268c8b3` and from the trial.

## Design

### Facts

- F-1: the trial of 2027-01-01 with the binary of `d050680a`, one new repository for each case, the check in a linked worktree:

| Variables | Result of the check | Damage |
|---|---|---|
| none | pass | none |
| `GIT_DIR` | pass | `HEAD` detached |
| `GIT_WORK_TREE` | `no-red`, exit 1 | the ignored file is lost |
| `GIT_DIR`, `GIT_WORK_TREE` | `no-red`, exit 1 | both |
| `GIT_INDEX_FILE`, `GIT_COMMON_DIR` or `GIT_OBJECT_DIRECTORY` with the right path; `core.worktree` through `GIT_CONFIG_COUNT` | pass | none |

- F-2: every start of git goes through `Git::command` in `crates/stapel-core/src/git.rs`; a check makes 106 calls in the fixture of `git_calls`, most of them through `steps::git`, which other commands share.
- F-3: the runs of cargo and of project commands in a check get only an allowed list of variables (`allowed_env_command` in `crates/stapel-core/src/runner.rs`), so only git calls are affected.
- F-4: the check already sets two variables of its own process while it has one thread (`crates/stapel-cli/src/check/prepare.rs`).
- F-5: only `stapel check` makes a check copy and cleans it.

### The change

`crates/stapel-core/src/git.rs` gets one function that removes the Repository variables from the environment of the process. `command` in `crates/stapel-cli/src/check.rs` calls it first, before the first git
call and before any thread, so no later call can miss it. `without_git_variables` keeps its three variables for its callers.

Rejected: `without_git_variables` on the calls of the copy only, because the calls in the repository would still read another repository or index; the same drop in `Git::command` for every command,
because the other commands would change without a need; a refusal, because a hook could not run the check.

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `check_git_variables::same_result` |
| AC-2 | `check_git_variables::nothing_moves` |
| AC-3 | `check_git_variables::another_repository` |
| AC-4 | `check_git_variables::list_and_history` |
| AC-5 | `check_git_variables::from_a_git_hook` |
| AC-6 | `git_calls::calls_match_the_golden` |
| AC-7 | `check_git_variables::only_through_git_dir` |

Before the close the person runs the script of the trial again with the new binary; each case must give `pass` and no change.

## Plan

Route: full (tag `data`), auto.

1. The check drops the Repository variables (AC-1 to AC-7; tests `check_git_variables::same_result`, `check_git_variables::nothing_moves`, `check_git_variables::another_repository`,
   `check_git_variables::list_and_history`, `check_git_variables::from_a_git_hook`, `check_git_variables::only_through_git_dir`, `git_calls::calls_match_the_golden`): RED in
   `crates/stapel-cli/tests/check_git_variables.rs` (new), `crates/stapel-cli/tests/git_calls.rs` and `crates/stapel-cli/tests/golden/git_calls.txt`;
   GREEN in `crates/stapel-core/src/git.rs` and `crates/stapel-cli/src/check.rs`.

## Review

TODO

## Summary

TODO
