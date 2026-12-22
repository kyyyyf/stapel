# STP-74 — The CI of the merged code

## Description

Source: `docs/PLAN.md`, phase 3b, item 3.2c, lane B beside STP-73 (ledger 2026-12-22).

### Frame

**Problem.** Tickets are merged locally and only `main` is pushed, so `stapel-check.yml` never runs on the
merged code. The workflows install `stapel` from a pinned commit:
`stapel-check.yml` still pins the merge of STP-43. `stapel init` moves the pin only when the running binary
knows its build commit, and in this repository a pin is always older than the code it checks.

**Plan item:** 3.2c.

**Risk tags:** `interface` (a new table of `stapel.toml`, the text of the workflows `stapel init` writes).

**Non-goals.** Publishing binaries (5.14); a workflow for GitLab; a new trigger or a new suite name;
`stapel check` of a ticket after its merge; a notice of a red run in the chat; a push by an agent.

**Promise (closed list).**

1. `stapel.toml` may have `[ci]` with the one key `install`: the shell command that installs `stapel` in CI,
   one non-empty line. Any other value or key is refused before `stapel init` writes a file.
2. With `[ci] install`, every workflow `stapel init` writes (check, push, release, schedule, for the cargo and
   the junit runner) has this command in the step `Install stapel` in place of the pinned `cargo install`. The
   workflows are then written also by a binary with no build commit or with a dirty one, because they name no
   commit.
3. Without `[ci] install` the text of the workflows and the messages of `stapel init` stay as they are.
4. This repository: `[ci] install` builds `stapel` from the checked-out code, and `[suites.push]` selects every
   test, e2e included. Its workflows check, push and release are the text of the current `stapel init`, and a
   test fails when they are not. `rust-toolchain.toml` pins the Rust version 1.93.1 for every machine and the CI.
5. The push workflow passes on GitHub on a trial branch before the close. Old tests that fail only on the
   Linux runner are fixed here when the fault is in the test or in the CI setup.

**Not promised.** That the install command works or is safe: it is the project's own text, `${{ }}` included.
That the tests pass with a newer cargo (a ticket of its own, before the Rust update).
A hand-edited workflow is still kept with the warning of today. A defect of `stapel` itself found on Linux, or
Linux fixes that outgrow this ticket, are proposed to the person as a ticket of their own.

**Size.** About 60 lines of code besides tests; 5 Plan steps, the last from the trial run. Route: full (tag
`interface`), auto.

<!-- stapel:places:begin -->
- places: 7 indexed, 0 unknown, 1 new, 10 not indexed
- place: crates/stapel-core/src/config.rs
- place: crates/stapel-cli/src/init.rs
- place: crates/stapel-cli/assets/stapel-check.yml
- place: crates/stapel-cli/assets/stapel-check-junit.yml
- place: crates/stapel-cli/assets/stapel-push.yml
- place: crates/stapel-cli/assets/stapel-release.yml
- place: crates/stapel-cli/assets/stapel-schedule.yml
- place: crates/stapel-cli/tests/init_workflow.rs
- place: crates/stapel-cli/tests/init_suites.rs
- place: crates/stapel-cli/tests/init_process.rs
- place: crates/stapel-cli/tests/pilot.rs
- place: crates/stapel-cli/tests/check_history_reason.rs
- place: docs/install.md
- place: .stapel/stapel.toml
- place: .github/workflows/stapel-check.yml
- place: .github/workflows/stapel-release.yml
- place: .github/workflows/stapel-push.yml
- new: rust-toolchain.toml
- radius: 58 dependent, 1 unit, 14 test, 88 system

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
- left out: 121 of 161 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-22, the person: CI takes `stapel` by an optional key of `stapel.toml` that holds the install command;
  here it builds the checked-out code. Not chosen: only a newer pin, or the latest `main` for all projects.
- 2026-12-22, the person: a push to `main` runs all tests, e2e included.
- 2026-12-22, the person: small faults of tests or of the CI setup on Linux are fixed in this ticket; a defect
  of `stapel` or a large amount of work is proposed as a ticket of its own.
- 2026-12-22, the person: before the close the person pushes the code to the branch `ci-trial` and reports the
  result of the run.
- 2026-12-22, the person, after the first trial run: this ticket pins Rust 1.93.1 in `rust-toolchain.toml`. The
  runner had cargo 1.100.1, which puts the grammar libraries into another folder, so 260 tests of 27 files did
  not find them. Those tests get a ticket of their own, and the Rust update waits for it.
- 2026-12-22, agent: the script of `check_history_reason::junit_input_with_a_reason` gets `#!/bin/sh` as its
  first line and its later comment goes to the end: Linux does not start a script without that line.

## Spec

Terms:

- **Install command**: the value of `[ci] install` in `.stapel/stapel.toml`.
- **Pinned install**: the command `cargo install --git https://github.com/kyyyyf/stapel --rev <commit>
  --locked stapel-cli` with the build commit of the running binary, as today.
- **Workflows**: `stapel-check.yml` (cargo and junit form), `stapel-push.yml`, `stapel-release.yml` and
  `stapel-schedule.yml` in `.github/workflows/`, each written under the conditions of today.

| № | Criterion | Test |
|---|---|---|
| AC-1 | IF `[ci]` has no `install`, or `install` is not a string, is empty or blank, or holds a control character (a line end included), U+2028 or U+2029, THEN every command that reads `stapel.toml` exits 1 with `ci.install must be a non-empty command on one line`; another key in `[ci]` exits 1 as an unknown field; `stapel init` then writes nothing. | `cli_config::ci_install` |
| AC-2 | WHEN `stapel init` creates `stapel.toml` THE file names `[ci]` and `install` in comment lines and loads with no Install command. | `init::starter_names_ci` |
| AC-3 | WHEN `[ci] install` is set THE `stapel init` writes `stapel-check.yml`, in the cargo and in the junit form, with the Install command as the `run` of the step `Install stapel`; every other line is as with the Pinned install. | `init_workflow::install_command` |
| AC-4 | WHEN `[ci] install` is set THE `stapel init` writes the push, release and schedule workflows with the Install command in the same way, also with no build commit; IF `[suites]` is bad THEN it writes none of them and prints the warning `no suite workflow was written` of today. | `init_suites::install_command` |
| AC-5 | WHEN `[ci] install` is set and the binary has no build commit or a dirty one THE `stapel init` writes `stapel-check.yml` and prints no warning about the build commit; in the junit form it prints the note on the step `Setup` of today. | `init_workflow::install_command_needs_no_commit` |
| AC-6 | WHEN the Install command holds `'`, `"`, `#`, `: `, `\`, `{PREFIX}`, `{COMMIT}`, `{CRON}` or `{INSTALL}` THE `run` value in the Workflows is a single-quoted YAML string, with each `'` doubled, that reads back as the exact command. | `init_workflow::install_command_is_exact`, `init_suites::install_command` |
| AC-7 | WHEN `[ci] install` is added, changed or removed and `stapel init` runs again THE unchanged `stapel-check.yml` is rewritten with `updated:`, and a hand-edited one is kept as today; IF `[ci]` is removed and the binary has no clean commit THEN the file stays and the warning of AC-8 is printed. | `init_workflow::install_command_changes` |
| AC-8 | WHEN `[ci]` is absent THE Workflows and the messages of `stapel init` are those of today. | `init_workflow::writes_the_workflow`, `init_workflow::no_build_commit`, `init_workflow::dirty_build_commit`, `init_suites::writes_workflows` |
| AC-9 | THE `stapel.toml` of this repository installs `stapel` from the checked-out code, and its `[suites.push]` selects every test. | `pilot::push_suite_runs_every_test` |
| AC-10 | THE workflows check, push and release of this repository are the files that `stapel init` writes for its `stapel.toml`. | `init_process::this_repository_has_the_workflow`, `pilot::release_workflow_runs_the_release_suite` |
| AC-11 | THE `rust-toolchain.toml` in the top folder of this repository names one exact Rust version and the component `rust-analyzer`. | `pilot::toolchain_is_pinned` |

## Test plan

Test files: `crates/stapel-cli/tests/cli_config.rs`, `crates/stapel-cli/tests/init.rs`,
`crates/stapel-cli/tests/init_workflow.rs`, `crates/stapel-cli/tests/init_suites.rs`,
`crates/stapel-cli/tests/init_process.rs`, `crates/stapel-cli/tests/check_history_reason.rs` and
`crates/stapel-cli/tests/pilot.rs`. Light tests through
`stapel cargo` with `-j 4` and `--test-threads=4`: the targets of these files and `hooks_install`; before each
GREEN also `ticket_drift` (the ticket lint) and `fixtures` (the private-data test). The tests of AC-8 exist and
do not change. The two tests of AC-10 exist, ask for a pinned commit today and change at the RED of step 4: they
ask for the text of a fresh `stapel init` in place of the pinned commit and the golden file, so they fail there,
because the `stapel.toml` of this repository has no `[ci]` yet.

| Category | Cases | Tests |
|---|---|---|
| Value of the key | a command (loads); no key, `5`, `""`, blanks, a line end, a tab, U+2028, U+2029; a second key; `stapel init` on each bad one leaves the folder as it was | `cli_config::ci_install` |
| Starter file | the comment lines; the file loads | `init::starter_names_ci` |
| Check workflow | cargo form and junit form against their golden files with the install line replaced; the marker hash fits | `init_workflow::install_command` |
| Suite workflows | push, release and schedule with a `cron` of the project, in the same way; no build commit; a command with the text of AC-6; a bad `cron` with no build commit (the warning, no file) | `init_suites::install_command` |
| Build commit | none; dirty; the junit form with none (the note) | `init_workflow::install_command_needs_no_commit` |
| Exact text | each character sequence of AC-6 in one command | `init_workflow::install_command_is_exact` |
| Second run | added, changed, removed with a build commit, removed without one (the file stays, the warning), the same (nothing changed); one hand-edited file | `init_workflow::install_command_changes` |
| No `[ci]` | the tests of today | `init_workflow::writes_the_workflow`, `init_workflow::no_build_commit`, `init_workflow::dirty_build_commit`, `init_suites::writes_workflows` |
| This repository | the settings; the three files against a fresh `stapel init`; the order of install and suite in the release workflow | `pilot::push_suite_runs_every_test`, `init_process::this_repository_has_the_workflow`, `pilot::release_workflow_runs_the_release_suite` |
| Rust version | the channel is three numbers, not a name such as `stable`; the component | `pilot::toolchain_is_pinned` |
| Linux | the script of the test starts with `#!/bin/sh` also after its change | `check_history_reason::junit_input_with_a_reason` |

The run on GitHub (promise item 5) has no test here: the Review section records the trial branch, its commit,
the address of the run and the result that the person reports.

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `cli_config::ci_install`, `init::starter_names_ci`, `init_workflow::install_command_needs_no_commit`, `init_workflow::install_command_is_exact`, `init_workflow::install_command_changes`, `init_workflow::no_build_commit`, `init_workflow::dirty_build_commit`, `pilot::push_suite_runs_every_test`, `pilot::toolchain_is_pinned`, `check_history_reason::junit_input_with_a_reason`, `pilot::release_workflow_runs_the_release_suite`, `init_process::this_repository_has_the_workflow` |
| system | golden | `init_workflow::install_command`, `init_suites::install_command`, `init_workflow::writes_the_workflow`, `init_suites::writes_workflows` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `[ci] install` | string, one line | one character that is not blank / not bounded | exit 1 | not a string, blank, a control character, U+2028, U+2029: exit 1 | exact text | `cli_config::ci_install`, `init_workflow::install_command_is_exact` |
| `[ci]` | table | one key | exit 1 (no `install`) | another key: exit 1 | — | `cli_config::ci_install` |
| build commit of the binary | text at build time | 40 or 64 digits | not needed with `[ci]` | dirty: not needed with `[ci]` | — | `init_workflow::install_command_needs_no_commit` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| GitHub Actions | the workflow is read as YAML and the command runs in `bash` | the value is a single-quoted string | `init_workflow::install_command_is_exact` |
| GitHub Actions | `${{ }}` in the command is replaced by GitHub | the text is passed on as it is | not promised |
| GitHub Actions | the job limit of 60 minutes | measured on the trial branch; a longer run is a change of this ticket | not promised for other projects |
| git | dirty tree, history shape, shallow clone, SHA-256, detached HEAD, worktrees, submodules, odd paths | `stapel init` reads no git state for the Install command | not promised |
| cargo | `Cargo.lock` out of date, network errors in the CI install | the step fails and the job is red | not promised |
| os | Linux in place of macOS: case-sensitive files, `/tmp`, process groups | the trial branch runs every test there | not promised by a local test |
| claude-code | all dimensions | not read or run | not promised |

**Review Focus:** a Pinned install line of a template that differs from the replaced text, so that the command
is silently not used (`init_workflow::install_command`, `init_suites::install_command`); the note of the junit
form with an Install command and no build commit (`init_workflow::install_command_needs_no_commit`); the local
mode, which writes no workflow with `[ci]` either (`init_workflow::local_mode_writes_no_workflow`, not
extended); a push run longer than the 60 minutes of its job (the trial branch; a fix step); a red check of an older installed `stapel` that ignores `[ci]` (not promised).

**Author self-check.** Done on 2026-12-22: each promise item maps to criteria (1: AC-1, AC-2; 2: AC-3 to AC-7;
3: AC-8; 4: AC-9 to AC-11; 5: the record in Review). Done again on 2026-12-22 after spec review round 1.

## Design

### Facts

- F-1: `plan_workflow` and `plan_suite_workflows` (`crates/stapel-cli/src/init.rs`) both replace `{PREFIX}`
  and `{COMMIT}` in a template and return early without a clean build commit.
- F-2: the five templates in `crates/stapel-cli/assets/` hold the same line of the Pinned install.
- F-3: `Config` (`crates/stapel-core/src/config.rs`) ignores an unknown table, so an older `stapel` reads a
  file with `[ci]`; `[editor] open` is kept as a raw value and judged in `validate`.
- F-4: `init_process::this_repository_has_the_workflow` and `pilot::release_workflow_runs_the_release_suite`
  demand a pinned commit in this repository.
- F-5: a suite table with no lists selects every test (`crates/stapel-cli/src/suites.rs`, `passes`), and the
  push workflow runs on every branch that is not a ticket branch, so on `main` and on `ci-trial`.

### Shape

- `crates/stapel-core/src/config.rs`: `CiSettings { install: Option<toml::Value> }` with unknown fields
  denied, its check in `validate`, a function that gives the command, and the comment of the starter file.
- `crates/stapel-cli/src/init.rs`: one function gives the text of the install `run` value, the Install command
  as a YAML string or the Pinned install, or the reason why there is none; one function fills a template and
  adds the marker line, for both callers. The install text goes in last, so nothing in it is replaced.
- The templates get `{INSTALL}` in place of the Pinned install; the golden files stay.
- `.stapel/stapel.toml` of this repository: `[ci] install = "cargo install --path crates/stapel-cli --locked"`
  and an empty `[suites.push]`.
- `docs/install.md`: a paragraph on `[ci] install`.
- `rust-toolchain.toml`: channel 1.93.1 and the component `rust-analyzer`, which `stapel index --precise` runs.

STP-73 adds a test to `crates/stapel-cli/tests/init_process.rs`; this ticket changes another test of that file.
No other file is common.

Rejected: finding out in `stapel init` that the repository is stapel itself (a special case in the code for one
project); a `[ci]` key for the time limit (no need is measured).

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `cli_config::ci_install` |
| AC-2 | `init::starter_names_ci` |
| AC-3 | `init_workflow::install_command` |
| AC-4 | `init_suites::install_command` |
| AC-5 | `init_workflow::install_command_needs_no_commit` |
| AC-6 | `init_workflow::install_command_is_exact`, `init_suites::install_command` |
| AC-7 | `init_workflow::install_command_changes` |
| AC-8 | `init_workflow::writes_the_workflow`, `init_workflow::no_build_commit`, `init_workflow::dirty_build_commit`, `init_suites::writes_workflows` |
| AC-9 | `pilot::push_suite_runs_every_test` |
| AC-10 | `init_process::this_repository_has_the_workflow`, `pilot::release_workflow_runs_the_release_suite` |
| AC-11 | `pilot::toolchain_is_pinned` |

## Plan

Route: full (tag `interface`), auto. Each step names its files by path.

1. The key (AC-1, AC-2; tests `cli_config::ci_install`, `init::starter_names_ci`): RED in
   `crates/stapel-cli/tests/cli_config.rs` and `crates/stapel-cli/tests/init.rs`; GREEN in
   `crates/stapel-core/src/config.rs`.
2. The check workflow (AC-3, AC-5, AC-6, AC-7; tests `init_workflow::install_command`,
   `init_workflow::install_command_needs_no_commit`, `init_workflow::install_command_is_exact`,
   `init_workflow::install_command_changes`): RED in `crates/stapel-cli/tests/init_workflow.rs`; GREEN in
   `crates/stapel-cli/src/init.rs`, `crates/stapel-cli/assets/stapel-check.yml` and
   `crates/stapel-cli/assets/stapel-check-junit.yml`. The suite workflows stay as they are.
3. The suite workflows (AC-4; test `init_suites::install_command`): RED in
   `crates/stapel-cli/tests/init_suites.rs`; GREEN in `crates/stapel-cli/src/init.rs`,
   `crates/stapel-cli/assets/stapel-push.yml`, `crates/stapel-cli/assets/stapel-release.yml`,
   `crates/stapel-cli/assets/stapel-schedule.yml` and `docs/install.md`.
4. This repository (AC-9, AC-10; tests `pilot::push_suite_runs_every_test`,
   `pilot::release_workflow_runs_the_release_suite`, `init_process::this_repository_has_the_workflow`): RED in
   `crates/stapel-cli/tests/pilot.rs` and `crates/stapel-cli/tests/init_process.rs`; GREEN in
   `.stapel/stapel.toml` and, written by `stapel init` of the branch, `.github/workflows/stapel-check.yml`,
   `.github/workflows/stapel-push.yml` and `.github/workflows/stapel-release.yml`.
5. The Rust version (AC-11; test `pilot::toolchain_is_pinned`): RED in `crates/stapel-cli/tests/pilot.rs`; GREEN
   in `rust-toolchain.toml`. Before the RED, a commit of its own with no behaviour change corrects the script of
   the test in `crates/stapel-cli/tests/check_history_reason.rs`.

After step 5 and before code review the person pushes the branch `ci-trial`. Each fault that the run shows
becomes a fix step.

## Review

Trial runs on GitHub (branch `ci-trial`):

| Commit | Rust | Run | Result |
|---|---|---|---|
| ed082a72 | 1.100.1 | https://github.com/kyyyyf/stapel/actions/runs/51065636262 | red: stopped at the first failing test files |
| 7778f994 | 1.100.1 | https://github.com/kyyyyf/stapel/actions/runs/51071257691 | red: 262 failed; 260 do not find the grammar libraries |
| 664b7511 | 1.93.1 | https://github.com/kyyyyf/stapel/actions/runs/51078470906 | red: only `check_history_reason::junit_input_with_a_reason`; 14.5 minutes |
| 06d35eb7 | 1.93.1 | https://github.com/kyyyyf/stapel/actions/runs/51093676019 | green: every test, e2e included; 13.5 minutes |

Code review round 1: `stapel-reviewer`, `stapel-external-reviewer` and `stapel-drift` (no finding). The green run
covers the code of the head: later commits change only the folder of this ticket.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 0 | 3 | 5 | 0 | defer 1, patch 7 |
| code-review | 1 | external, reviewer | 0 | 3 | 8 | 0 | defer 9, no-change 2 |
| dependency | STP-73:61728b87:c36af906 | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-73:6315d06b:c36af906 | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-73:6c4ac9b3:c36af906 | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-73:82801b8d:d07ceba3 | depends | 0 | 0 | 1 | 0 | no-change 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 06d35eb | 2026-12-22T15:23:27Z | pass 5 |
<!-- stapel:review:end -->

## Summary

A push to `main` now runs every test on GitHub, e2e included, with the `stapel` built from the pushed code. The
key `[ci] install` of `stapel.toml` holds the install command; a project without it keeps the pinned commit.
`rust-toolchain.toml` pins Rust 1.93.1 for every machine and the CI. The trial run of the final code is green
in 13.5 minutes; the limit of the job is 60 minutes.

Decisions of the agent: the script of `check_history_reason::junit_input_with_a_reason` starts with
`#!/bin/sh`, because Linux does not start it without that line; the LOW findings of code review round 1 are
deferred, because none changes the behaviour with an ordinary command.

For the person, outside the promise:

- XR1-2: the check workflow judges a ticket branch with the `stapel` of that branch, so a ticket that weakens
  `stapel check` passes there. No ticket branch is pushed today. Proposal: install `stapel` from `main` there.
- SR1-8, CR1-4: the push workflow runs on every branch that is not a ticket branch. Proposal: only on `main`.
- The tests do not find the grammar libraries with cargo 1.100. Proposal: plan item 3.2d, the tests first and
  then the Rust update; until then Rust is not updated.
- `stapel suite` stops at the first failing test file and prints no messages of the failing tests, so one CI
  run shows only a part of the faults.
- The first `stapel init` in a repository whose `stapel.toml` has `[suites]` writes no suite workflow, because
  the rule file of the test kinds is not there yet; the second run writes them. This was so before.

Measures: code review found no HIGH and no MEDIUM fault of the code; the trial runs found one fault of an old
test and the new folder of cargo 1.100, which no local run could show.
