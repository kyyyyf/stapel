# STP-71 — Links from criteria and tests to the spec tree

## Description

Source: `docs/PLAN.md`, phase 6, item 6.3 (ledger 2026-12-16), its first part: the links from tickets
to the tree; ticket 2 of `.stapel/features/living-spec.md` (R6, R7 and the `verified` rule of R4). The
trace, the hover (R8, R9, ticket 3) and the navigation (R23, ticket 13) are later tickets of 6.3. Item 6.2
moved after 6.4 (ledger 2026-12-21).

### Frame

**Problem.** STP-69 made the spec tree and its lint, but nothing links a requirement to the code: a
criterion does not say which requirement it covers, a test cannot say which requirement it checks, and
a requirement with no `Mark:` line counts as `verified` with no test behind it. Every later ticket of
phase 6 (the trace, the delta, the first tree) reads these links, so their form is fixed and checked
first.

**Plan item:** 6.3.

**Risk tags:** `interface` (a column `Req` in the criteria table of a ticket, a comment mark in test
code, the data of the mark per runner, new finding lines of `stapel lint` and `stapel check`).

**Non-goals.** `stapel trace`, the hover and the navigation of the tree (R8, R9, R23); the spec delta and
ids that a delta adds (6.4); the first tree of this repository (6.2) and a `[spec]` table for it; links
in closed tickets; whether a linked test really tests its requirement (the reviewers read that); marks
for runners other than cargo beyond their data.

**Promise (closed list).** All of it holds only when `.stapel/stapel.toml` has `[spec]`; without it
`stapel lint` and `stapel check` behave as before.

1. Criterion link. The criteria table of an open ticket has a column `Req`. A cell holds one or more
   requirement ids joined by `, `, or `none`. An id must be a requirement heading id of the tree; an
   unknown id, a Removed id, an empty cell, a bad form and a missing column are findings. `none` needs a
   dated Decision line of the ticket that names the criterion (`AC-<n>`) and says why it covers no
   requirement; without it, a finding. Closed tickets are not checked for links.
2. Test mark. A comment line `Req: <id>[, <id>]` directly above a test definition, among its doc
   comments and attributes, links that test to the requirements. Which files hold tests, the comment
   marker and the form of a test definition are data per runner; the data of the cargo runner is
   shipped. A mark with an unknown or Removed id, and a mark that stands above no test, are findings.
3. Verified. A requirement with no `Mark:` line (`verified`) needs a linked test that exists at the
   checked commit: a test named in the `Test` cell of a criterion of a closed ticket whose `Req` cell
   names the id, or a test under a mark that names it. Without one, a finding.
4. Where. `stapel lint` checks the working tree and the open ticket; `stapel check` checks `HEAD`, with
   the findings of STP-69 and before its test runs. A finding is one `spec:` line and exits 1.

Not promised: ids that a ticket adds to the tree (until 6.4 a criterion of new behaviour says `none`
with a Decision); a mark inside a block comment or a string; a test whose definition the runner data does
not describe; the links of a ticket that is not the open ticket of the branch.

**Prior art.** STP-69 (the tree, its ids and Removed lines, `spec_check`), STP-28 and STP-67 (the ticket
lint and its table parser `table_names`), STP-61 (the Kinds table, data per runner in
`.stapel/config/test-kinds/`), STP-24 (`review::criteria`); OpenSpec (scenarios under requirements);
requirement tags in the test names of BDD tools (the person chose the comment instead).

**Size.** About 400 source and 800 test lines; 8 to 10 Plan steps. Route: full, auto (risk tag).

<!-- stapel:places:begin -->
- places: 5 indexed, 0 unknown, 1 new, 1 not indexed
- place: crates/stapel-core/src/spec_tree.rs
- place: crates/stapel-cli/src/spec_check.rs
- place: crates/stapel-cli/src/lint.rs
- place: crates/stapel-cli/src/check.rs
- place: crates/stapel-cli/src/init.rs
- new: crates/stapel-cli/assets/config/test-marks/cargo.toml
- place: crates/stapel-cli/assets/skill.md
- radius: 8 dependent, 1 unit, 1 test, 93 system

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
system crates/stapel-cli/tests/check_times.rs
system crates/stapel-cli/tests/cli.rs
system crates/stapel-cli/tests/cli_config.rs
system crates/stapel-cli/tests/close.rs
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
system crates/stapel-cli/tests/index_query.rs
```
- left out: 63 of 103 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-21: Decision (the person): a criterion names its requirements in a fourth column `Req` of the
  criteria table: ids or `none`; `none` needs a dated Decision line naming the criterion and the reason.
- 2026-12-21: Decision (the person): a test that no criterion names links to a requirement by a comment
  line `Req: <id>` directly above the test; the comment marker and the test files are data per runner,
  the cargo runner first.
- 2026-12-21: Decision (the person): the lint demands the `Req` links only from open tickets in a
  project with a tree; closed tickets are never checked for them.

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
