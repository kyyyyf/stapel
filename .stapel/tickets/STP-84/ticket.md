# STP-84 — Two red tests of CI: the pyramid note and /dev/fd on Linux

## Description

Source: the person, 2026-12-28, in the chat of STP-82. A repair of two tests, outside the order of the plan; the findings belong
to STP-80 (plan item 5.8) and STP-68 (5.2d). STP-82 waits for it, because its close merges `main`.

### Frame

**Problem.** The run of every test after a push to `main` fails since 2026-12-24, for two reasons:

1. `guard_forms::redirections_are_writes` (STP-80) fails on Linux. It expects a denial for a path that leaves `/dev/fd` with two
   `..` and then names `.git/config`. On macOS `/dev/fd` is a folder, and two `..` reach the root. On Linux it is a link to
   `/proc/<pid>/fd`, and two `..` reach `/proc`, where the path names no file. The guard is right, the test is not.
2. `pilot::target_is_the_program_proposal` (STP-65) fails everywhere since the ledger note of 2026-12-25. The person's words
   put the ranges in brackets, `(unit 0-20, … tolerance 5)`, and the reader of the test finds no word `tolerance` with a number.

**Risk tags:** none. No file of the program changes: two test files and the crate of test helpers `stapel-testkit`.

**Non-goals.** A change of the guard; a change of the ledger; a fixed form for the text of a pyramid decision.

**Promise (closed list).**

1. The reader of the note accepts a word with brackets, a comma, a semicolon, a colon or a full stop around it.
2. The guard test names a path that reaches `.git/config` on macOS and on Linux, whatever `/dev/fd` is there.

**Not promised.** A note that names a range in another form than `<level> <low>-<high>`; other systems than macOS and Linux.

**Prior art.** STP-77 (a test helper with a RED of its own is in `stapel-testkit`).

**Size.** About 80 lines in two test files and the helper crate. Route: light, by the agent.

<!-- stapel:places:begin -->
- places: 3 indexed, 0 unknown, 0 new, 0 not indexed
- place: crates/stapel-cli/tests/pilot.rs
- place: crates/stapel-cli/tests/guard_forms.rs
- place: crates/stapel-testkit/src/lib.rs
- radius: 0 dependent, 0 unit, 30 test, 0 system

```
test crates/stapel-cli/tests/check_target_change.rs
test crates/stapel-cli/tests/depends.rs
test crates/stapel-cli/tests/e2e_cargo.rs
test crates/stapel-cli/tests/grammar_library.rs
test crates/stapel-cli/tests/grammar_load.rs
test crates/stapel-cli/tests/impact_query.rs
test crates/stapel-cli/tests/import_graph.rs
test crates/stapel-cli/tests/index_query.rs
test crates/stapel-cli/tests/places.rs
test crates/stapel-cli/tests/plan_kinds.rs
test crates/stapel-cli/tests/precise.rs
test crates/stapel-cli/tests/pyramid.rs
test crates/stapel-cli/tests/pyramid_flags.rs
test crates/stapel-cli/tests/pyramid_guard.rs
test crates/stapel-cli/tests/pyramid_junit.rs
test crates/stapel-cli/tests/pyramid_propose.rs
test crates/stapel-cli/tests/pyramid_rules.rs
test crates/stapel-cli/tests/pyramid_set.rs
test crates/stapel-cli/tests/pyramid_target.rs
test crates/stapel-cli/tests/pyramid_time.rs
test crates/stapel-cli/tests/radius_unnamed.rs
test crates/stapel-cli/tests/reach_query.rs
test crates/stapel-cli/tests/refs_query.rs
test crates/stapel-cli/tests/review_radius.rs
test crates/stapel-cli/tests/spec_pack.rs
test crates/stapel-cli/tests/suites.rs
test crates/stapel-cli/tests/tests_query.rs
test crates/stapel-cli/tests/ts_graph.rs
test crates/stapel-cli/tests/ts_index.rs
test crates/stapel-cli/tests/ts_query.rs
```
<!-- stapel:places:end -->

### Decisions

- 2026-12-28: Decision (person): a small ticket for both red tests, now.
- 2026-12-28: Assumption (agent): the test is made tolerant and the ledger note stays, because the ledger is append-only and the
  next note of the person can have brackets again.
- 2026-12-28: Assumption (agent): the Linux part is proved by the CI run after the push of `main`, because this machine has no
  Linux. On macOS the changed test passes before and after.
- 2026-12-28: Decision (agent): the reader of the note moves to `crates/stapel-testkit/src/lib.rs`, because `stapel check` does not let a
  GREEN change a helper inside a step's test file.

## Spec

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a pyramid note has brackets or punctuation around a level, a range or the tolerance THE reader of the test gives the same tolerance and ranges as without them; a note with no tolerance or no range of a level gives an error that names it. | `pilot::a_note_with_brackets_is_read` |
| AC-2 | WHEN the tests of this repository run THE newest pyramid note of the ledger agrees with `[pyramid.target]`. | `pilot::target_is_the_program_proposal` |
| AC-3 | WHEN a redirection leaves `/dev/fd` with as many `..` as its real folder is deep, and then names `.git/config`, THE guard denies it as the Write tool does. | `guard_forms::redirections_are_writes` |

## Test plan

`stapel cargo test -j 4 -p stapel-cli` with `--test-threads=4` for the targets `pilot`, `guard_forms`, `ticket_drift` (the ticket
lint) and `fixtures` (the private-data test). No file of the program changes, so no other test is in the radius.

| Category | Cases | Tests |
|---|---|---|
| Note forms | the plain form; the note of 2026-12-25 with brackets; no tolerance; a level without a range | `pilot::a_note_with_brackets_is_read` |
| Real note | the ledger and the configuration of this repository | `pilot::target_is_the_program_proposal` |
| Guard path | `/dev/..` and `/dev/fd` with the count of `..` taken from the real folder | `guard_forms::redirections_are_writes` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `pilot::a_note_with_brackets_is_read`, `pilot::target_is_the_program_proposal`, `guard_forms::redirections_are_writes` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| pyramid note | text of a ledger decision | five ranges and a tolerance / any length | error: no tolerance | a level with no range: error | whole numbers | `pilot::a_note_with_brackets_is_read` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| os | `/dev/fd` is a folder (macOS) or a link into `/proc` (Linux) | the test takes the depth from the real folder | `guard_forms::redirections_are_writes` |

**Review Focus:** a guard test that passes because the path names nothing; a reader so tolerant that it accepts a wrong note.

**Author self-check.** Done on 2026-12-28: promise item 1: AC-1 and AC-2; item 2: AC-3.

## Design

- `crates/stapel-testkit/src/lib.rs`: a function `read_note(note)` gives the tolerance and the five ranges or an error; both
  tests of `crates/stapel-cli/tests/pilot.rs` call it. It trims `( ) , ; : .` from both ends of each word.
- `crates/stapel-cli/tests/guard_forms.rs`: the count of `..` is the number of folders in the canonical path of `/dev/fd`: 2 on
  macOS, 3 on Linux (`/proc/<pid>/fd`).

### As built

- `read_note` keeps the rule of the old reader: the first `tolerance` with a number, and for each level the first word pair of
  level and range. Only the trimming of both ends of a word is new.
- The two tests of `pilot.rs` do not compile at RED, because the helper does not exist there.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `pilot::a_note_with_brackets_is_read` |
| AC-2 | `pilot::target_is_the_program_proposal` |
| AC-3 | `guard_forms::redirections_are_writes` |

## Plan

Route: light, auto.

1. The note reader and the guard path (AC-1, AC-2, AC-3; tests `pilot::a_note_with_brackets_is_read`,
   `pilot::target_is_the_program_proposal`): RED adds the new test in `crates/stapel-cli/tests/pilot.rs`, and both
   tests call `read_note`, which does not exist yet; GREEN adds it to `crates/stapel-testkit/src/lib.rs`. Then a commit `step 1 coverage:` with a `history:` line changes `guard_forms::redirections_are_writes` in
   `crates/stapel-cli/tests/guard_forms.rs`, which passes on macOS before and after.

## Review

Round 1 (stapel-reviewer): no finding. The reviewer read `resolve_hops` and followed the new path on Linux: the three `..` leave
`/proc/<pid>/fd` for the root, and the guard denies the write to `.git/config`.

The first check failed in three tests outside the ticket, because it ran without the case-sensitive temporary folder that
this machine needs; the second one ran with it.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| code-review | 1 | reviewer | 0 | 0 | 1 | 0 | open 1 |
| dependency | STP-82:f1dcee9d:0e59caaa | depends | 0 | 0 | 1 | 0 | open 1 |
| dependency | STP-82:f1dcee9d:f49ea46a | depends | 0 | 0 | 1 | 0 | open 1 |
| dependency | STP-83:dcd3c94e:0e59caaa | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-83:dcd3c94e:f49ea46a | depends | 0 | 0 | 1 | 0 | no-change 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 207f2de | 2026-12-28T18:01:12Z | pass 1 |
<!-- stapel:review:end -->

## Summary

Both red tests of CI are repaired. The reader of the pyramid note is `read_note` in `stapel-testkit` and accepts the brackets of the
person's words. The guard test takes the count of `..` from the real folder of `/dev/fd`. No file of the program changed.

Open until the push of `main`: the run on Linux. This machine has no Linux, so only the CI run proves AC-3 there.

Decided by the agent: the test became tolerant and the ledger note stays; the reader went to the helper crate, which cost a
second `stapel ok`, because a GREEN may not change a helper inside a step's test file.
