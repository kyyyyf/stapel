# STP-58 — The ticket lint reads test names only from test columns

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2g (ledger 2026-12-07); finding XMG2-3 of STP-55.

### Frame

**Problem.** The ticket lint of this repository (`crates/stapel-cli/tests/ticket_drift.rs`) reads every
backtick span `module::name` of every table row as a test name when `module` is a test file. A criterion
that names a library function such as `<test file>::<function>` therefore reads as a test of
`crates/stapel-core/tests/rust_tests.rs`. While the ticket is open the lint skips it; after the close the
lint fails on main ("names <module>::<function>, which does not exist"). This happened after the close
of STP-53 and of STP-56, and each time the next ticket edited the confirmed text of the closed ticket.

**Plan item:** 5.2g.

**Risk tags:** none.

**Non-goals.** The text of closed tickets: the edits of STP-53 and STP-56 stay; `stapel check` and every
command of the `stapel` binary; the other rules of the lint (quoted output, paths, options, tables, risk
tags); test names in Plan steps.

**Promise (closed list).**

1. In a table row the lint reads test names only from the last cell: the Test column of a criterion row
   (`| AC-`), of a risk row (`| R-`), of a Proof row and of a Test plan, Inputs or External states row.
2. A span `module::name` in another cell of a row is no test name, for each rule of the lint that reads
   test names: a missing test, a test no ticket names, the lists of criteria, Proof and Test plan, and the
   check that an open ticket is built.
3. The tickets of this repository pass the lint after the change.

Not promised: a `|` inside a backtick span of a row (the row is split at it); a last cell that is not the
Test column.

**Prior art.** STP-3 (the lint, table rows only, E-1), STP-4 AC-8 (the list rules), STP-53 and STP-56 (the
two failures).

**Size.** About 40 test-file lines; 2 Plan steps. Route: light, auto.

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-07: Decision (scope, the human): this ticket is plan item 5.2g, taken before ticket 2 of 5.3.
- 2026-12-07: Decision (agent): the Test column is the last cell of a row, since every table of the
  tickets of this repository puts its tests last; no header is read. Rejected: reading the header of each
  table.

## Spec

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a closed ticket has a criterion row whose text cell names `<test file>::<missing>` and whose Test cell names an existing test THE lint reports no problem for that row. | `ticket_drift::criterion_text_is_no_test_name` |
| AC-2 | WHEN a closed ticket has a Proof row or a risk row whose last cell names `<test file>::<function>` or a test that does not exist THE lint reports it as before. | `ticket_drift::criterion_text_is_no_test_name`, `ticket_drift::prose_mentions_are_not_test_names` |
| AC-3 | WHEN the lint runs over the tickets of this repository THE `ticket_drift::ticket_test_names_exist_and_every_test_is_named` passes. | `ticket_drift::ticket_test_names_exist_and_every_test_is_named` |
| AC-4 | WHEN a row of an earlier ticket (STP-1, STP-2, STP-3) names a missing test in a cell before its last THE lint reports it for that ticket as before; WHEN an open ticket names a library function in the text of a criterion and an existing test in its last cell THE criterion counts as built. | `ticket_drift::earlier_tickets_keep_every_cell` |

## Test plan

Light tests: the test target `ticket_drift` of `stapel-cli` through `stapel cargo` with `-j 4` and
`--test-threads=4`; before the GREEN also `fixtures` (the private-data test).

| Name | Cases | Test |
|---|---|---|
| Text cell | a criterion row with `<test file>::<missing>` in its text and an existing test in its Test cell: no problem | `ticket_drift::criterion_text_is_no_test_name` |
| Test cell | the same row with `<test file>::<missing>` in its Test cell: one problem; a Proof row with it: one problem | `ticket_drift::criterion_text_is_no_test_name` |
| Risk row | `<test file>::<function>` in the last cell of a risk row: a problem | `ticket_drift::prose_mentions_are_not_test_names` |
| Tickets | every ticket of this repository | `ticket_drift::ticket_test_names_exist_and_every_test_is_named` |
| Earlier tickets and open tickets (CR1-1, CR1-2, CR1-4) | STP-2 with a missing test in a middle cell: one problem; an open ticket with a library function in its text and an existing test last: built; `last_cell` of a row with no trailing pipe, of one cell and with trailing white space; a risk row with a missing test last: one problem | `ticket_drift::earlier_tickets_keep_every_cell` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| table row of a ticket | Markdown line starting with `\|` | one cell / any number | no last cell: no test name | a `\|` inside a span: not promised | the spans of the last cell only | `ticket_drift::criterion_text_is_no_test_name` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| tickets folder | closed and open tickets of this repository | read as before; only the cells change | `ticket_drift::ticket_test_names_exist_and_every_test_is_named` |

**Review Focus:** a test named only in a text cell of an older ticket, which the change leaves unnamed
(`ticket_drift::ticket_test_names_exist_and_every_test_is_named`).

## Design

### Facts

- F-1: `test_refs` reads the spans of every line that starts with `|`; `effective_lifecycle`,
  `list_problems`, `ticket_problems` and the named set of the main test call it.

### Shape

- `crates/stapel-cli/tests/ticket_drift.rs`: `test_refs` takes, of each row, only the text after the last
  `|` that is not the end of the row.

### Decisions (as built)

- 2026-12-07, agent (step 1): the earlier tickets STP-1, STP-2 and STP-3 (`EARLIER_TICKETS`, which keep
  their shape) still name tests in any cell for the rule "a test no ticket names"; the Proof table of
  STP-2 has a result column after its tests. Fix step 2 (CR1-1): every rule that reads test names reads every cell for them.
- 2026-12-07, agent (step 1): the Test plan row "Integration" of STP-4 named
  `hook::denies_machine_file_writes_even_with_build` only in its Cases cell; the name is added to its
  Test cell. The meaning of the row does not change.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `ticket_drift::criterion_text_is_no_test_name` |
| AC-2 | `ticket_drift::criterion_text_is_no_test_name`, `ticket_drift::prose_mentions_are_not_test_names` |
| AC-3 | `ticket_drift::ticket_test_names_exist_and_every_test_is_named` |
| AC-4 | `ticket_drift::earlier_tickets_keep_every_cell` |

## Plan

Route: light (about 20 lines, no risk tags), auto.

1. The Test column (AC-1, AC-2, AC-3; tests `ticket_drift::criterion_text_is_no_test_name`,
   `ticket_drift::prose_mentions_are_not_test_names`,
   `ticket_drift::ticket_test_names_exist_and_every_test_is_named`): the RED adds the first test; the
   GREEN changes `test_refs` in the same file, with a `history:` line, since the lint is a test file.
2. Fix step, code review round 1 (CR1-1, CR1-2, CR1-4; test `ticket_drift::earlier_tickets_keep_every_cell`):
   the RED adds the test; the GREEN makes every rule that reads test names read every cell for the
   earlier tickets, with a `history:` line.

## Review

TODO

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| code-review | 1 | reviewer | 0 | 2 | 3 | 0 | no-change 2, patch 3 |
| code-review | 2 | reviewer | 0 | 0 | 2 | 0 | no-change 2 |
| dependency | STP-57:01faa753:26206935 | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-57:01faa753:d59942e5 | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-57:11103b5e:26206935 | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-57:317ff50a:26206935 | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-57:e0d5239d:d59942e5 | depends | 0 | 0 | 1 | 0 | no-change 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | d738ec4 | 2026-12-07T14:50:44Z | cached 1, pass 1 |
<!-- stapel:review:end -->

## Summary

TODO
