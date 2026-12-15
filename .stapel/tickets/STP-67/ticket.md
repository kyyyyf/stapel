# STP-67 — The ticket lint on the closed STP-65

## Description

Source: `docs/PLAN.md`, phase 3c, item 3c.3a (ledger 2026-12-14, the person, in the chat of STP-66).

### Frame

**Problem.** The ticket lint `crates/stapel-cli/tests/ticket_drift.rs` fails on main since the close of
STP-65 (an escaped defect of STP-65). It checks a closed ticket fully, and STP-65 gives two kinds of
problem:

1. It names three paths of the toy project (its package folder under `crates/` and two files in it),
   which exist only in the temporary folder of an e2e test.
2. It names the unit tests `table_props::<name>`. The lint knows only the files under
   `crates/<crate>/tests/` as test files, so it says `names module table_props, which is not a test file`.
   `crates/stapel-cli/src/table_props.rs` is a module that `main.rs` declares under `#[cfg(test)]`.

Every builder runs this lint before each GREEN, so STP-66 cannot build while it fails.

**Plan item:** 3c.3a.

**Risk tags:** none.

**Non-goals.** The deferred defect STP-59 XR3-4 (a test named `plan_kinds::tests::<x>` of a module that
also holds code); a lint rule for paths of temporary folders in other tickets; a change of the `stapel`
binary.

**Promise (closed list).**

1. The lint takes a file `crates/<crate>/src/<name>.rs` as the test file of the module `<name>` when the
   crate root (`src/main.rs` or `src/lib.rs`) declares `mod <name>;` on the line right after a line
   `#[cfg(test)]`.
2. The text of STP-65 names the toy project paths in a form that the lint does not read as a path of
   this repository; its meaning does not change.
3. The lint passes on main after the merge.

Not promised: a module declared under `#[cfg(test)]` with other attributes between, or inline
(`mod x { … }`); crates other than `stapel-core` and `stapel-cli`.

**Size.** About 20 lines of the lint, 15 test lines and 4 changed words of STP-65. Route: light, auto
(no risk tags, under 100 lines).

### Decisions

- 2026-12-14: Decision (the person): a separate light ticket fixes the lint before the build of STP-66.

## Spec

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `crates/stapel-cli/src/main.rs` declares `mod table_props;` right after `#[cfg(test)]` THE map of test files of the lint holds `table_props` with the path `crates/stapel-cli/src/table_props.rs`, and no module that main.rs declares without `#[cfg(test)]`. | `ticket_drift::cfg_test_modules_are_test_files` |
| AC-2 | WHEN the lint reads every ticket of this repository THE test `ticket_drift::ticket_test_names_exist_and_every_test_is_named` passes. | `ticket_drift::ticket_test_names_exist_and_every_test_is_named` |

## Test plan

Light tests: `stapel cargo test -j 4 -p stapel-cli --test ticket_drift -- --test-threads=4` (the ticket
lint) and `--test fixtures` (the private-data test) before the GREEN.

| Category | Cases | Tests |
|---|---|---|
| Unit test modules | `table_props` under `#[cfg(test)]` is a test file; `page`, declared without it, is not | `ticket_drift::cfg_test_modules_are_test_files` |
| Every ticket | the closed STP-65 with its toy paths and `table_props` tests | `ticket_drift::ticket_test_names_exist_and_every_test_is_named` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `ticket_drift::cfg_test_modules_are_test_files`, `ticket_drift::ticket_test_names_exist_and_every_test_is_named` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| crate root lines | Rust source | one `mod` line / the whole root | no `#[cfg(test)]` module: no new entry | an attribute between `#[cfg(test)]` and `mod`: not promised | the module name byte for byte | `ticket_drift::cfg_test_modules_are_test_files` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| file system | the crate root missing | the lint panics, as for a missing `tests` folder | not promised |

**Review Focus:** a test file name in `tests/` equal to a unit module name (the `tests/` file wins, as
the map is filled first from `tests/`; not promised beyond that).

**Author self-check.** Done on 2026-12-14: item 1: AC-1; items 2 and 3: AC-2.

## Design

### Shape

- `test_files()` of `crates/stapel-cli/tests/ticket_drift.rs` reads the crate roots and adds each module
  declared right after `#[cfg(test)]` whose file `src/<name>.rs` exists, unless `tests/` has the name.
- `.stapel/tickets/STP-65/ticket.md`: each toy project path in backticks gets the prefix `<toy>/`, so the
  path filter (no `<`) skips it.

### As built

- `test_files()` fills the map from `tests/` first; a unit module whose name a `tests/` file already has
  is not added (the `tests/` file wins). Only the line pair `#[cfg(test)]` then `mod <name>;` of
  `src/main.rs` and `src/lib.rs` of `stapel-core` and `stapel-cli` is read: `pub mod`, another attribute
  between the two lines, and an inline `mod x { … }` are not (CR1-1).
- The edit of STP-65 prefixes the three backticked toy paths and the one in its As built.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `ticket_drift::cfg_test_modules_are_test_files` |
| AC-2 | `ticket_drift::ticket_test_names_exist_and_every_test_is_named` |

## Plan

Route: light, auto.

1. Unit test modules and the STP-65 text (AC-1, AC-2; tests `ticket_drift::cfg_test_modules_are_test_files`,
   `ticket_drift::ticket_test_names_exist_and_every_test_is_named`): RED adds the test to
   `crates/stapel-cli/tests/ticket_drift.rs`; GREEN changes `test_files` in the same file (a `history:`
   line, since the lint is a test file) and `.stapel/tickets/STP-65/ticket.md`.

## Review

Route light: one stapel-reviewer (round 1) on the copy at `1efd6604`; no HIGH or MEDIUM. CR1-1 (LOW, As
built was TODO) is fixed in As built. The check of `ba6169e` passed: step 1 RED failed on its assert,
the ticket suite of 1602 tests passed in 974 s.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| code-review | 1 | reviewer | 0 | 0 | 1 | 0 | open 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | ba6169e | 2026-12-15T06:29:30Z | pass 1 |
<!-- stapel:review:end -->

## Summary

The ticket lint passes again on every ticket: a module that a crate root declares under `#[cfg(test)]`
counts as a test file, and the closed STP-65 names its toy project paths with the prefix `<toy>/`. This
was an escaped defect of STP-65 (found at the Frame of STP-66): an open ticket is linted only in part, so
the close is the first full lint. For the person: none of the choices was taken by the agent alone.
