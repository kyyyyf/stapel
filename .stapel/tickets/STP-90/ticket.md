# STP-90 — stapel check works only in its own copy when GIT_ variables are set

## Description

Source: `docs/PLAN.md`, phase 5, item 5.15e (ledger 2027-01-01). Git sets such variables for its hooks, and a person can export them.

### Frame

**Problem.** `stapel check` passes its `GIT_` variables to every git call, also to `git checkout --force` and `git clean -fdx` of the
check copy. Git then works on the real tree: ignored files are lost, the branch is left with a detached `HEAD`; the check gives a false `no-red`.

**Plan item:** 5.15e.

**Risk tags:** `data` (files, the branch).

**Non-goals.** A change in another command; a message about the variables.

**Promise (closed list).**

1. `stapel check`, with each of its options, works on the repository of the folder it runs in, whatever `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` and `GIT_COMMON_DIR` say.
   Its result is the result without them.
2. With these variables set, `stapel check` changes no file, no branch, no `HEAD` and no index entry of the repository, or of the one that a variable names,
   other than the records it writes today.
3. `stapel check` can run from a git hook on a clean tree: `post-commit`, `pre-push`. In `pre-commit` the staged change is refused as today.

**Not promised.** The other variables of git, such as `GIT_OBJECT_DIRECTORY`, `GIT_NAMESPACE` and `GIT_CONFIG_COUNT`: they reach git as today. A repository that git finds only
through `GIT_DIR`: the check refuses it. The other commands of `stapel`: as today.

**Prior art.** STP-87 (`Git::without_git_variables` for `stapel depends`; the test of the git calls, which leaves `check` out of its run with `GIT_WORK_TREE`).

**Size.** About 20 source lines and 700 test lines; 2 Plan steps. Route: full, auto (risk tag).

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
- 2027-01-01: Decision (agent): `core.worktree` through `GIT_CONFIG_COUNT` stays not promised. In the trial it named the real worktree, and the check passed with no damage, because the check copy is a linked worktree.
- 2027-01-01: Decision (agent): a repository that git finds only through `GIT_DIR` is refused from now on. Until now the check of such a repository moved its `HEAD` or cleaned its files.
- 2027-01-01: Decision (agent): after code review round 1 a step 2 with tests only closes the gaps: the refusal in `pre-commit`, and a stricter look at the git folder and the ticket folder (AC-9, AC-10).
- 2027-01-01: Decision (agent): when the folder with no `.git` lies inside another repository, that one is the repository of the folder, as for every git command; AC-7 says so.

## Spec

Terms:

- **Repository variables**: `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` and `GIT_COMMON_DIR`.
- **State of a repository**: its files with their content (ignored files too), its `HEAD`, its branches and the entries of its index (`git ls-files --stage`). Left out are only the records of a check:
  the machine files of the ticket folder, the generated block of `ticket.md`, and the folder `stapel/` of the git folder.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN Repository variables name the repository of the folder THE `stapel check` gives the exit code and the results of a run without them. | `check_git_variables::same_result` |
| AC-2 | WHEN Repository variables name the repository of the folder THE `stapel check` leaves the State of a repository as it was. | `check_git_variables::nothing_moves` |
| AC-3 | WHEN a Repository variable names another repository THE `stapel check` judges the ticket of its own folder and leaves the State of both repositories as it was. | `check_git_variables::another_repository` |
| AC-8 | WHEN a Repository variable is empty or names a missing path THE `stapel check` gives the result of a run without it and does not create the path. | `check_git_variables::empty_or_missing` |
| AC-4 | WHEN a Repository variable names another repository THE `stapel check --list` and `stapel check --history` print what they print without it. | `check_git_variables::list_and_history` |
| AC-5 | WHEN a `post-commit` or `pre-push` hook starts `stapel check` THE check passes and leaves the State of the repository as it was. | `check_git_variables::from_a_git_hook` |
| AC-6 | WHEN `stapel check` calls git THE call has none of the Repository variables. The calls of the other commands stay as today. | `git_calls::calls_match_the_golden` |
| AC-7 | IF git finds the repository only through `GIT_DIR` and no folder above is one THEN `stapel check` exits 2, its message holds `not a git repository`, and nothing changes. | `check_git_variables::only_through_git_dir` |
| AC-9 | IF a `pre-commit` hook starts `stapel check` while a tracked file is staged or changed THEN the check exits 2, its message holds `uncommitted changes`, and the State of the repository stays as it was. | `check_git_variables::refused_in_pre_commit` |
| AC-10 | WHEN all four Repository variables name the repository THE `stapel check` with each of its options leaves every branch, the settings and the list of worktrees in the git folder, and the files of the ticket folder, as they were, apart from the records of a check. | `check_git_variables::git_folder_and_ticket_stay` |

### Guarantees

- **Promised:** item 1 by AC-1, AC-3, AC-4, AC-6, AC-7 and AC-8; item 2 by AC-2, AC-3, AC-6, AC-8 and AC-10; item 3 by AC-5 and AC-9.
- **Not promised:** the Frame's list.
- **After the merge:** nothing to run in a project.

## Test plan

One new file, `crates/stapel-cli/tests/check_git_variables.rs`. Each test makes its own repositories in temporary folders, with the fake cargo of `crates/stapel-cli/tests/common/mod.rs`, and sets the
variables only on the process it starts; its helper first removes every `GIT_` variable that the test process has, except the two that `common::stapel` sets (`GIT_CEILING_DIRECTORIES`, `GIT_CONFIG_GLOBAL`). Each test that expects a passing check first asserts
that the same check without the variables passes, so that a broken fixture fails.
Old test that changes, with its golden file `crates/stapel-cli/tests/golden/git_calls.txt`, in the RED commit: `git_calls::calls_match_the_golden` runs `check` and `check --list` with all four Repository variables.
For these two commands each call of the run with the variables is compared with the call of the same place in the run without them. An equal call, with none of the four variables, is only counted; another
call is written with its place, as today. Three texts of the golden file change: the explanation at its top, and the two headers, which become
`=== check --list | set | exit 0 | 11 calls, 11 with none of the variables ===` and `=== check | set | exit 0 | 106 calls, 106 with none of the variables ===`, each with no line below it. Nothing else changes.
Light tests through `stapel cargo` with `-j 4` and `--test-threads=4`: the targets `check_git_variables`, `git_calls`, `check`, `check_levels`, `check_history`, `check_queue`, `check_guards`,
`check_junit`, `check_project`, `depends`, `parallel` and `source_layout`; before the GREEN also `ticket_drift` (the ticket lint) and `fixtures` (the private-data test). The full suite runs in `stapel check`.

| Category | Cases | Tests |
|---|---|---|
| Result | `GIT_DIR`; `GIT_WORK_TREE`; both; all four; in the main checkout and in a linked worktree; each `--level` with all four | `check_git_variables::same_result` |
| State | the same cases | `check_git_variables::nothing_moves` |
| Another repository | each variable alone; all four; the second repository has an ignored file, commits and an index | `check_git_variables::another_repository` |
| Odd values | each variable empty; each with a missing path | `check_git_variables::empty_or_missing` |
| Reading options | each variable alone; all four | `check_git_variables::list_and_history` |
| Hook | `post-commit` in the main checkout and in a linked worktree; `pre-push` in a linked worktree; the variables of F-6 are asserted | `check_git_variables::from_a_git_hook` |
| Calls | each old command; `check` and `check --list` with all four | `git_calls::calls_match_the_golden` |
| No repository | `.stapel/` and no `.git`; `GIT_DIR` names the git folder; `LC_ALL=C` | `check_git_variables::only_through_git_dir` |
| Refused hook | `pre-commit` of `git commit` with a staged change and of `git commit -a` with a changed file; in the main checkout and in a linked worktree | `check_git_variables::refused_in_pre_commit` |
| Strict State | no option, each `--level`, `--list`, `--history` in the main checkout; no option in a linked worktree; `refs/`, `packed-refs`, `HEAD`, `config`, `worktrees/`; each file of the ticket folder but the machine files, `ticket.md` without its generated block | `check_git_variables::git_folder_and_ticket_stay` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | golden | `git_calls::calls_match_the_golden` |
| system | example | `check_git_variables::same_result`, `check_git_variables::nothing_moves`, `check_git_variables::another_repository`, `check_git_variables::empty_or_missing`, `check_git_variables::list_and_history`, `check_git_variables::from_a_git_hook`, `check_git_variables::only_through_git_dir`, `check_git_variables::refused_in_pre_commit`, `check_git_variables::git_folder_and_ticket_stay` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| A Repository variable | path | not set / not bounded | dropped like any value | a missing path: dropped | the value is not read | `check_git_variables::empty_or_missing` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | `GIT_*` environment: the Repository variables | dropped for the whole check | `check_git_variables::same_result` |
| git | the other `GIT_*` variables | as today | not promised |
| git | linked worktrees | the worktree of the folder is checked | `check_git_variables::same_result` |
| git | hooks | a check that a hook starts works | `check_git_variables::from_a_git_hook` |
| git | ignored files | they stay | `check_git_variables::nothing_moves` |
| git | dirty tree: other files; history shape; shallow clone; object format; submodules; odd paths; control bytes; other configuration | as today | not promised |
| cargo, os | every dimension | as today | not promised |

**Review Focus:** a git call before the variables are dropped (`git_calls::calls_match_the_golden`); a `HEAD` that is detached while the check passes (`check_git_variables::nothing_moves`);
a variable with an empty value or a missing path (`check_git_variables::empty_or_missing`); the own `GIT_INDEX_FILE` of `stapel export` and `stapel review start` (`git_calls::calls_match_the_golden`).

**Author self-check.** Done on 2027-01-01: each promise item maps to criteria in Guarantees, each criterion to a test in the Test plan, the Proof and the Plan; the Facts come from the code at `9268c8b3` and from the trial. Again after spec review rounds 1 (9 findings) and 2 (2 findings), and after the criteria review of AC-7, AC-9 and AC-10.

## Design

### Facts

- F-1: the trial of 2027-01-01 with the binary of `d050680a`, one new repository for each case, the check in a linked worktree:

| Variables | Result of the check | Damage |
|---|---|---|
| none | pass | none |
| `GIT_DIR` | pass | `HEAD` detached |
| `GIT_WORK_TREE` | `no-red`, exit 1 | the ignored file is lost |
| `GIT_DIR`, `GIT_WORK_TREE` | `no-red`, exit 1 | both |
| `GIT_INDEX_FILE`, `GIT_COMMON_DIR` or `GIT_OBJECT_DIRECTORY` with the right path; `core.worktree` through `GIT_CONFIG_COUNT` with the path of the worktree | pass | none |

- F-2: every start of git goes through `Git::command` in `crates/stapel-core/src/git.rs`; a check makes 106 calls in the fixture of `git_calls`, most of them through `steps::git`, which other commands share.
- F-3: the runs of cargo and of project commands in a check get only an allowed list of variables (`allowed_env_command` in `crates/stapel-core/src/runner.rs`), so only git calls are affected. The programs that get the whole environment start only in `stapel pyramid --time`.
- F-4: the check already sets two variables of its own process while it has one thread (`crates/stapel-cli/src/check/prepare.rs`).
- F-5: only `stapel check` makes a check copy and cleans it.
- F-6: the variables that git gives to a hook (tried on 2027-01-01): `post-commit` in the main checkout gets `GIT_INDEX_FILE=.git/index`, in a linked worktree `GIT_DIR` and `GIT_INDEX_FILE` with full paths;
  `pre-push` gets `GIT_DIR` in a linked worktree and neither in the main checkout. The hook of the test writes its variables to a file, and the remote is a local folder.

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
| AC-8 | `check_git_variables::empty_or_missing` |
| AC-4 | `check_git_variables::list_and_history` |
| AC-5 | `check_git_variables::from_a_git_hook` |
| AC-6 | `git_calls::calls_match_the_golden` |
| AC-7 | `check_git_variables::only_through_git_dir` |
| AC-9 | `check_git_variables::refused_in_pre_commit` |
| AC-10 | `check_git_variables::git_folder_and_ticket_stay` |

The person ran the script of the trial again with the new binary on 2027-01-01: each case gave `pass` and no change.

## Plan

Route: full (tag `data`), auto.

1. The check drops the Repository variables (AC-1 to AC-8; tests `check_git_variables::same_result`, `check_git_variables::nothing_moves`, `check_git_variables::another_repository`,
   `check_git_variables::empty_or_missing`, `check_git_variables::list_and_history`, `check_git_variables::from_a_git_hook`, `check_git_variables::only_through_git_dir`, `git_calls::calls_match_the_golden`): RED in
   `crates/stapel-cli/tests/check_git_variables.rs` (new), `crates/stapel-cli/tests/git_calls.rs` and `crates/stapel-cli/tests/golden/git_calls.txt`;
   GREEN in `crates/stapel-core/src/git.rs` and `crates/stapel-cli/src/check.rs`.
2. Tests only, after code review round 1 (AC-9, AC-10; tests `check_git_variables::refused_in_pre_commit`, `check_git_variables::git_folder_and_ticket_stay`): one commit `step 2 coverage:` that adds only these two
   test functions, with their helpers inside them, to `crates/stapel-cli/tests/check_git_variables.rs`, with a line `history:`.

## Review

Spec review: round 1 found that the hook test was not shown to fail first. Git was tried: it gives `GIT_DIR` to the hooks of a linked worktree (F-6), and the test fails at RED. Round 2 left two LOW findings, both repaired.

Criteria review: its first round (`c-9483908c85f3`) gave two records that are not in the table below, because the criteria were corrected before the import: AC-9 had lost the condition of a staged or changed file (MEDIUM),
and the exception in AC-10 was unclear (LOW). Both are repaired; the next round found nothing.

Code review round 1: no defect in the code. One MEDIUM finding, the refusal in `pre-commit` without a test, and the gaps of the compared State are closed by step 2. With the call in `check.rs` taken out,
`check_git_variables::git_folder_and_ticket_stay` failed with a detached `HEAD`, so it sees the defect.

Code review round 2: no defect in the code and only LOW findings, all about the tests. Two texts of the ticket are repaired. Six findings are deferred as one repair of the test file: the loose refs of the moved git folder in
`check_git_variables::only_through_git_dir` are not compared (the note of R1-3 said they were), the git folder of the other repository is not compared, and no case of `pre-commit` differs only in the index.

Light runs: 4 tests of `check_queue` fail in the shell of an agent, because the commands are not trusted there, on the old code too (STP-85); they run in `stapel check`. `parallel` and `check_junit` need a case-sensitive `TMPDIR` on this machine and pass there.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 1 | 3 | 5 | 0 | no-change 2, patch 7 |
| spec-review | 2 | external | 0 | 0 | 2 | 0 | patch 2 |
| code-review | 1 | drift, external, reviewer | 0 | 1 | 10 | 0 | defer 2, no-change 3, patch 6 |
| code-review | 2 | drift, external, reviewer | 0 | 0 | 10 | 0 | defer 6, no-change 2, patch 2 |
| criteria-review | c-cd6fae27a8bc | external | 0 | 0 | 1 | 0 | open 1 |
| dependency | STP-88:fae4c2da:7e443f88 | depends | 0 | 0 | 1 | 0 | open 1 |
| dependency | STP-89:7061b6f1:7e443f88 | depends | 0 | 1 | 0 | 0 | no-change 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 6858eb6 | 2027-01-01T19:33:06Z | pass 1 |
<!-- stapel:review:end -->

## Summary

`stapel check` removes `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` and `GIT_COMMON_DIR` from its environment before its first git call, so it works only on the repository of its folder and in its own copy. The other commands did not change.

What changes for a person: a check with these variables set, also from a `post-commit` or `pre-push` hook, no longer detaches `HEAD`, deletes ignored files or gives a false `no-red`. A repository that git finds only through `GIT_DIR` is refused.

Full check: 2036 tests passed, 0 failed; 2027 before the ticket. The trial of F-1 was run again by the person on 2027-01-01 with the new binary: each of the seven cases gives `pass` and no change.

Deferred, inside the promise, all LOW, all about tests; the program is not touched by them:

- X1-4, R1-1: the shared helpers in `crates/stapel-cli/tests/common/mod.rs` pass the `GIT_` variables of the test process on to the git calls of a fixture. The tests started from a git hook can then work on the repository of the person. Older than this ticket, and true for the whole suite.
- X2-1, R2-1, X2-2, X2-3, D2-1, R2-2: one repair of `crates/stapel-cli/tests/check_git_variables.rs`: the loose refs in the case of AC-7, the git folder of the other repository in the case of AC-3, a `pre-commit` case that differs only in the index, and the comment at the top.

Decisions of the agent: the variables are dropped with no message; `stapel new` stays out, because the trial showed no damage; the other variables of git stay as they are.

What did not go well: the builder was not told to use the case-sensitive `TMPDIR`, so two old test files failed for it with no cause in the ticket; the criteria were corrected before the two records of their review were imported, so these stand only in the Review text.
