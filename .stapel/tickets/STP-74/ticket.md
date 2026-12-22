# STP-74 — The CI of the merged code

## Description

Source: `docs/PLAN.md`, phase 3b, item 3.2c, lane B beside STP-73 (ledger 2026-12-22).

### Frame

**Problem.** Tickets are merged locally and only `main` is pushed, so `stapel-check.yml` never runs on the
merged code, and no workflow runs its tests. The workflows install `stapel` from a pinned commit:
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
   test fails when they are not.
5. The push workflow passes on GitHub on a trial branch before the close. Old tests that fail only on the
   Linux runner are fixed here when the fault is in the test or in the CI setup.

**Not promised.** That the install command works or is safe: it is the project's own text, `${{ }}` included.
A hand-edited workflow is still kept with the warning of today. A defect of `stapel` itself found on Linux, or
Linux fixes that outgrow this ticket, are proposed to the person as a ticket of their own.

**Size.** About 60 changed lines of code besides tests; at most 5 Plan steps. Route: full (tag `interface`),
auto.

<!-- stapel:places:begin -->
- places: 4 indexed, 0 unknown, 0 new, 9 not indexed
- place: crates/stapel-core/src/config.rs
- place: crates/stapel-cli/src/init.rs
- place: crates/stapel-cli/assets/stapel-check.yml
- place: crates/stapel-cli/assets/stapel-check-junit.yml
- place: crates/stapel-cli/assets/stapel-push.yml
- place: crates/stapel-cli/assets/stapel-release.yml
- place: crates/stapel-cli/assets/stapel-schedule.yml
- place: crates/stapel-cli/tests/init_workflow.rs
- place: crates/stapel-cli/tests/init_suites.rs
- place: docs/install.md
- place: .stapel/stapel.toml
- place: .github/workflows/stapel-check.yml
- place: .github/workflows/stapel-release.yml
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

## Spec

TODO

## Design

TODO

## Proof

TODO

## Plan

TODO

## Review

TODO

## Summary

TODO
