# STP-73 — Wider runner data of the test marks

## Description

Source: `docs/PLAN.md`, phase 6, item 6.3a (ledger 2026-12-22): SR1-11 and XR1-8 of STP-71, widened by the
person on 2026-12-22 with the deferred LOW findings of code review round 5 of STP-71 (R5-1 to R5-5, XR5-2 to
XR5-5), which concern the same readers.

### Frame

**Problem.** The cargo data of the test marks knows only `#[test]` and four forms of `fn`. A mark above an
async or parameterised test gives `mark stands above no test`. An attribute over several lines gives the same
finding. The readers of STP-71 also disagree in edge cases: fences, table cells and
`state.json` have two readers each.

**Plan item:** 6.3a.

**Risk tags:** `interface` (the meaning of the entries of `.stapel/config/test-marks/<runner>.toml`, the
findings of `stapel lint` and `stapel check`).

**Non-goals.** A Rust parser for the marks; the step
tests of `stapel check` and the counts of `stapel pyramid`; a change of `stapel init` for an existing data
file; the readers of the Kinds table and of `stapel brief`; data for another runner; the trace, the hover and the navigation (the rest of 6.3); the spec
delta (STP-72) except item 8.

**Promise (closed list).**

1. Test attributes. With the shipped cargo data, a mark links a test whose attribute is a path that ends in
   `test`, or is `test_case`, with or without arguments: `#[test]`, `#[tokio::test(flavor = "x")]`,
   `#[rstest]`, `#[sqlx::test]`, `#[test_case(1)]`.
2. Test definitions. With the shipped cargo data, the test function has any visibility (`pub`,
   `pub(crate)`, `pub(super)`, `pub(in a::b)`) and may be `async`.
3. Several lines. An attribute between a mark and its test may span several lines, also the test attribute.
4. Old data. A data file written by an earlier `stapel init` is read with its earlier meaning, except that
   item 3 holds for it too and a line comment after an attribute is dropped; `stapel init` keeps it.
5. None lines. The dated Decision line of a `none` cell is read with the fence and comment rules of the
   sections of `ticket.md`: a line in a fence or an HTML comment does not count.
6. Tables. The ticket lint and the link reader split a table row by one rule: a `|` in a backticked span and
   an escaped `\|` do not split a cell, and a row may be indented by at most three blanks.
7. State. `stapel check` judges a ticket closed at the commit by the rule of the lint: a `state.json` that
   the lint cannot read links nothing.
8. Spec delta. A heading in a fence or an HTML comment, by the rules of the sections of `ticket.md`, is no
   heading of the Delta (STP-72), and a comment is no part of its texts. The merge finds the headings of a
   tree file by the fence rule of the tree check.

Not promised: an attribute and its function on one line; a block comment between a mark and its test; a raw
string with quotes or a char literal with a bracket in an attribute; a test made by a macro; a test name in a span of two or more
backticks; the time for a file with many attributes that never close.

**Prior art.** STP-71 (`spec_links.rs`), STP-51 and STP-56 (`rust_tests::is_test_path`: a path of two or
more words that ends in `test`), STP-28 (`table_names`), `ticket::scan`.

**Size.** About 200 source and 400 test lines; 5 Plan steps and 3 coverage commits; fix steps 6 to 8. Route: full, auto (risk tag).

<!-- stapel:places:begin -->
- places: 6 indexed, 0 unknown, 0 new, 1 not indexed
- place: crates/stapel-core/src/spec_links.rs
- place: crates/stapel-core/src/ticket.rs
- place: crates/stapel-core/src/state.rs
- place: crates/stapel-cli/src/lint.rs
- place: crates/stapel-cli/src/spec_check.rs
- place: crates/stapel-cli/src/check.rs
- place: crates/stapel-cli/assets/config/test-marks/cargo.toml
- radius: 51 dependent, 1 unit, 11 test, 90 system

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
- left out: 113 of 153 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-22: Decision (the person): all deferred LOW findings of round 5 of STP-71 are taken in this
  ticket, XR5-5 included; the plan item 6.3a is widened (ledger).
- 2026-12-22: Decision (the person): an attribute marks a test when its name ends in `test`, with or without
  arguments, or is `test_case`.
- 2026-12-22: Decision (the person): `stapel init` keeps an existing data file; the person of a project
  updates it by hand. This ticket updates the file of this repository.
- 2026-12-22: Decision (agent, SR1-1): the wait for the git child, the one read of the tree and the dead key
  of R5-4 and R5-5 are refactors in Design, not in the promise: no test can see them.
- 2026-12-22: Decision (agent, SR1-4): the readers of the Kinds table and of the brief stay as they are.
- 2026-12-22: Decision (agent, SR1-7): the Entry matcher runs without backtracking.
- 2026-12-22: Decision (the person, XRM-1): the Delta reader of STP-72 is corrected in this ticket, before the
  first tree of 6.2 exists: today `stapel close` removes a requirement for a `REMOVED` heading in an HTML
  comment. The plan item 6.3a is widened (ledger).

## Spec

Terms (Mark, Known id and Runner data are those of STP-71):

- **Entry**: a string of `attributes` or `definitions` in the runner data. In an Entry, `*` stands for a run
  of zero or more characters none of which is a blank, a quote (`"`, `'`) or a bracket (`(`, `)`, `[`, `]`,
  `{`, `}`), and `(...)` stands for a balanced argument list: `(`, any text, and the `)` that closes it.
  Every other character stands for itself.
- **Balanced**: the text has at least as many closing brackets (`)`, `]`, `}`) as opening ones (`(`, `[`,
  `{`), of any kind. A bracket inside a double-quoted string does not count; a `\` in a string escapes the
  next character. The `)` that closes an argument list is the first one that makes it Balanced.
- **Bracket prefix**: a string of `between` that ends in an opening bracket, such as `#[`.
- **Attribute text**: the text of a line that starts, after its blanks, with a Bracket prefix, and of the
  lines after it up to the line that makes it Balanced: each line without its blanks at both ends and
  without a line comment (the `comment` marker outside a string, to the end of the line), joined by one
  space. For a line that starts with another string of `between`, it is that line without its blanks.
- **Row rule**: a table line has at most three leading blanks and then `|`; a `|` splits it into cells,
  except in a backticked span (a run of backticks up to the next run of the same length on the line) and
  when it is escaped. Outside a span a `\` escapes the next character, so `\|` does not split and `\\|`
  does. The first `|` and a last `|` that splits are borders and give no cell; an escaped bar at the end of
  the line is text of the last cell. A run of backticks with no closing run opens no span.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a mark stands above a function with one of the attributes `#[tokio::test]`, `#[tokio::test(flavor = "multi_thread")]`, `#[rstest]`, `#[sqlx::test]`, `#[test_case(1)]` THE `stapel lint` of a project with the data that `stapel init` writes links the test to the ids of the mark; IF the only attribute is `#[cfg(test)]`, `#[doc = "a test"]` or `#[tested]` THEN it writes `mark stands above no test`. | `spec_links::wider_test_attributes`, `spec_links::test_case_without_arguments` |
| AC-2 | WHEN the test function under a mark is defined with `pub(crate) fn`, `pub(super) async fn`, `pub(in crate::a) fn` or `pub async fn` THE `stapel lint` of a project with the data that `stapel init` writes links the test to the ids of the mark. | `spec_links::wider_definitions` |
| AC-3 | WHEN an attribute between a mark and its function spans several lines, whether or not it is the test attribute THE `stapel lint` judges its Attribute text and links the test, also with the data file of STP-71; IF the attribute is not Balanced before the end of the file THEN it writes `mark stands above no test`. | `spec_links::attribute_over_lines` |
| AC-4 | WHEN `stapel_core::spec_links::marks` reads a file THE test attribute is an Attribute text that an Entry of `attributes` matches as a whole, and the definition is a line whose start an Entry of `definitions` matches, followed by the name. | `spec_links_read::entry_patterns` |
| AC-5 | WHEN the runner data is the file of STP-71 (entries without `*` and `(...)`) THE marks link the same tests as before: `#[tokio::test]` and `pub(crate) fn` link nothing; WHEN `stapel init` runs with a data file in place THE file stays as it is. | `spec_links_read::old_data_keeps_its_meaning`, `spec_links_read::data_file_of_the_earlier_init`, `init::test_marks_data` |
| AC-6 | IF the Decision line `AC-<n> covers no requirement: <reason>` lies in a fenced code block or in an HTML comment, by the rules of the sections of `ticket.md`, THEN it does not count and `stapel lint` writes `AC-<n>: Req none needs a dated Decision line`. | `spec_links::none_line_in_a_block` |
| AC-7 | WHEN `stapel lint` reads a table for the named tests of a ticket or for the links of its criteria THE cells follow the Row rule in both. | `lint::table_cells_by_one_rule`, `spec_links::escaped_bars` |
| AC-8 | IF the `state.json` of a ticket at the checked commit has another `schema_version`, or does not have the form of a state, THEN `stapel check` reads the ticket neither as closed nor as open: its criteria link nothing. | `check_spec::states_at_the_commit`, `check_spec::links_at_the_commit` |
| AC-9 | THE `.stapel/config/test-marks/cargo.toml` of this repository is the file that `stapel init` writes. | `init_process::this_repository_has_the_marks_data` |
| AC-10 | IF a heading of the Description lies in a fenced code block or in an HTML comment, by the rules of the sections of `ticket.md`, THEN it neither starts nor ends the Delta or a Block: `stapel lint` writes no Delta finding for it, its id is neither added nor removed for the links, and `stapel close` changes no requirement for it; the lines of the comment are no part of a Block text. | `spec_delta_read::headings_in_a_block`, `spec_delta::commented_delta`, `close_delta::commented_block_changes_nothing` |
| AC-11 | WHEN a requirement text of a tree file holds a fenced block with a shorter or another fence line and a heading in it THE merge of `stapel close` and the hash of the requirement take the text to its end: a Block added after it stands after the closing fence, and a MODIFIED replaces the whole text. | `close_delta::fenced_text_stays_whole`, `spec_delta_read::fences_of_a_tree_file` |

## Test plan

Test files: `crates/stapel-cli/tests/spec_links.rs`, `crates/stapel-cli/tests/check_spec.rs`,
`crates/stapel-cli/tests/lint.rs`, `crates/stapel-cli/tests/init_process.rs`,
`crates/stapel-core/tests/spec_links_read.rs` and, for step 7, `crates/stapel-cli/tests/spec_delta.rs`,
`crates/stapel-cli/tests/close_delta.rs` and `crates/stapel-core/tests/spec_delta_read.rs`. The fixtures are those of STP-71; a mark line is built from
pieces, so that no source line of this repository reads as a mark. Light tests through `stapel cargo` with
`-j 4` and `--test-threads=4`: the targets of these files, `init` and `spec_tree`, at the GREEN of step 5
also `check`, `check_junit` and `close`; before each GREEN also
`ticket_drift` (the ticket lint) and `fixtures` (the private-data test). Coverage tests, which pass before
the code: `spec_links_read::old_data_keeps_its_meaning`,
`init_process::this_repository_has_the_marks_data`, `spec_links::none_line_forms`,
`spec_links_read::data_file_of_the_earlier_init` and `spec_links::test_case_without_arguments`.

| Category | Cases | Tests |
|---|---|---|
| Attributes | each attribute of AC-1; `#[test]` after `#[case(1)]`; `#[should_panic]` under `#[tokio::test]`; the three attributes that are no test | `spec_links::wider_test_attributes` |
| Definitions | each form of AC-2; `pub(crate) struct T;` under `#[test]` (no test) | `spec_links::wider_definitions` |
| Several lines | `#[cfg_attr(` over three lines, then `#[test]`; `#[tokio::test(` over three lines; a `)` and a `]` in a string of an attribute; a line comment with a bracket and a quote inside an attribute; a string that goes over a line end; `#[test] // slow` (linked); an attribute that never closes (no test); a doc comment with an open bracket (one line); with the data file of STP-71, `#[cfg_attr(` over three lines, then `#[test]` (linked) | `spec_links::attribute_over_lines` |
| Entries | `*` that matches nothing; `*` that must not match a blank, a quote or a bracket; `(...)` with nested brackets and with a `)` in a string; an Entry that matches only a part of the Attribute text (no test); a definition Entry with `(...)`; a match with no name after it (no test); an Entry with ten `*` against an attribute of 5000 characters that does not match (ends). All attributes stand on one line (step 2 adds more lines) | `spec_links_read::entry_patterns` |
| Old data | the data text of STP-71 with each attribute of AC-1 and each definition of AC-2 | `spec_links_read::old_data_keeps_its_meaning` |
| The earlier data file (XR1-1, XR1-3) | the data file that STP-71 shipped, word for word with its comment lines: `#[test]` above each of its four definitions links, also `pub async fn`; `#[tokio::test]` and `pub(crate) fn` link nothing; the same file with an empty `comment` is refused, as in STP-71 | `spec_links_read::data_file_of_the_earlier_init` |
| `test_case` without arguments (CR1-3) | `#[test_case]` with the data that `stapel init` writes (linked) | `spec_links::test_case_without_arguments` |
| Existing data file | a hand-written file stays (test of STP-71) | `init::test_marks_data` |
| None line in a block | an HTML comment over several lines; a fence of four backticks that holds a line of three; a `~~~~` fence that holds a line `~~~` | `spec_links::none_line_in_a_block` |
| None line forms (R5-1, XR5-4) | month 13, month 00, day 32 and day 00 alone (finding); a reason on the continuation line; a continuation line with a tab; a plain `~~~` fence (finding) | `spec_links::none_line_forms` |
| Cells of the named tests | a closed ticket whose row has, before its Tests cell, a backticked bar, an escaped bar, or an escaped bar and a lone backtick; a row and a header with three leading blanks: the missing test is named each time; a row with four blanks is not read | `lint::table_cells_by_one_rule` |
| Cells of the links | an escaped bar and a lone backtick before the Req cell (no finding); a row that ends in `\|` (the bar is text of the last cell, the Req cell before it is read: no finding); `\\|` before the Req cell (it splits) | `spec_links::escaped_bars` |
| State of a closed ticket | `schema_version` 7 with `closed`; `closed` that is a string: the link counts for nothing; a `ticket.md` of a closed ticket that is not UTF-8 and has a linking criterion (XR5-3) | `check_spec::states_at_the_commit` |
| State of the open ticket | `schema_version` 7, open, with a linking criterion: the verified finding stays; the XR3-1 case with the exact exit code 0 (R5-2) | `check_spec::links_at_the_commit` |
| Headings of the Delta in a block (XRM-1) | `### Spec delta` in a comment (no Delta); a commented Block between two live Blocks (the two stay, no comment line in a text); a comment of one line in a Block text; a fence of four backticks with a line of three and a heading (text); a `~~~` fence with a line of three backticks and a heading (text) | `spec_delta_read::headings_in_a_block` |
| A commented Delta in the lint (XRM-1, CRM-2) | a commented `REMOVED` of an id that a Req cell names (no finding); a live `ADDED` that a Req cell after an escaped bar names, beside a None line (no finding) | `spec_delta::commented_delta` |
| A commented Block at the close (XRM-1) | a live `ADDED`, then a commented `REMOVED`: only the first changes the tree, with no comment line | `close_delta::commented_block_changes_nothing` |
| Fences of a tree file (XRN-1) | a requirement text with a fence of four backticks that holds a line of three and a heading, and with a `~~~` fence that holds a line of three backticks and a heading: its text and hash go to the end; a MODIFIED replaces all of it; an ADDED after it is a requirement for `spec_tree` | `spec_delta_read::fences_of_a_tree_file` |
| A fenced text at the close (XRN-1, XRN-4) | two `ADDED`, the first with a fence of four backticks that holds a line of three and a heading, a commented `### Notes` between them: both are requirements of the tree, each with a hash of its whole text | `close_delta::fenced_text_stays_whole` |
| This repository | the marks data file against a fresh `stapel init` | `init_process::this_repository_has_the_marks_data` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| library-api | example | `spec_links_read::entry_patterns`, `spec_links_read::old_data_keeps_its_meaning`, `spec_links_read::data_file_of_the_earlier_init`, `spec_delta_read::headings_in_a_block`, `spec_delta_read::fences_of_a_tree_file` |
| system | example | `close_delta::fenced_text_stays_whole`, `spec_delta::commented_delta`, `close_delta::commented_block_changes_nothing`, `spec_links::wider_test_attributes`, `spec_links::test_case_without_arguments`, `spec_links::wider_definitions`, `spec_links::attribute_over_lines`, `spec_links::none_line_in_a_block`, `spec_links::none_line_forms`, `spec_links::escaped_bars`, `lint::table_cells_by_one_rule`, `check_spec::states_at_the_commit`, `check_spec::links_at_the_commit`, `init_process::this_repository_has_the_marks_data`, `init::test_marks_data` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| Entry | string with `*` and `(...)` | one character / not bounded | matches an empty Attribute text only, as before | not a list of strings: exit 2 as in STP-71 | exact characters | `spec_links_read::entry_patterns` |
| Attribute text | one or more lines | one line / to the end of the file | — | not Balanced: no test | blanks at line ends dropped, one space between lines | `spec_links::attribute_over_lines` |
| None line | bullet of the Description | — | no line: a finding | in a fence or a comment; a bad date | exact text | `spec_links::none_line_in_a_block` |
| heading of the Delta | line of the Description | — | no Delta | in a fence or a comment: text | exact text | `spec_delta_read::headings_in_a_block` |
| table line | line of `ticket.md` | one cell / not bounded | an empty cell, as before | four or more leading blanks: not a table line | exact text of the cell, a `\` stays in it | `lint::table_cells_by_one_rule` |
| `state.json` at the commit | JSON of a state | — | not JSON | another `schema_version`; a wrong form | — | `check_spec::states_at_the_commit` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | dirty tree | the lint reads the working tree, the check the commit, as in STP-71 | `check_spec::links_at_the_commit` |
| git | `git cat-file --batch` that ends early | an error with exit 2 as before | not promised |
| git | history shape, shallow clone, SHA-256, detached HEAD, worktrees, submodules, odd paths | as in STP-71 | not promised |
| os | a test file with CRLF line ends | the blanks of each line are dropped, also the CR | not promised |
| os | symlinks, file permissions, a case-insensitive file system | as in STP-71: links are skipped, a file that cannot be read is skipped | not promised |
| git | a `state.json` at the commit that is a link or larger than the lint reads | a link does not have the form of a state; the size is not checked | not promised |
| cargo | custom targets, workspaces | the marks read files by glob, not by target | not promised |

**Review Focus:** a mark line inside an attribute of several lines (it reads as a mark and stands above no
test, as before; not promised); a raw string in an attribute (not promised); an attribute and its function
on one line (not promised); the ticket lint of the closed tickets of this repository under the Row rule
(`ticket_drift`); a lone backtick in a cell (`lint::table_cells_by_one_rule`).

**Author self-check.** Done on 2026-12-22: each promise item maps to criteria (1: AC-1, AC-4; 2: AC-2,
AC-4; 3: AC-3; 4: AC-5; 5: AC-6; 6: AC-7; 7: AC-8; AC-9 keeps this repository current).
Done again on 2026-12-22 after spec review round 1, and after the merge round (8: AC-10, AC-11).

## Design

### Facts

- F-1: `spec_links::marked_test` (`crates/stapel-core/src/spec_links.rs`) compares a whole trimmed line
  with each string of `attributes` and the start of a line with each string of `definitions`; it knows no
  attribute over several lines.
- F-2: `stapel init` writes `crates/stapel-cli/assets/config/test-marks/cargo.toml` only when the file is
  missing (`crates/stapel-cli/src/init.rs`, `plan_create`).
- F-3: `spec_links::none_lines` has a fence reader of its own; `ticket::scan`
  (`crates/stapel-core/src/ticket.rs`) gives `in_block` for the lines of fences and HTML comments.
- F-4: `lint::cells` (`crates/stapel-cli/src/lint.rs`) splits at every `|` and wants a row at column 0;
  `spec_links::split_cells` leaves backticked bars whole and accepts three blanks. The Kinds table and the
  brief have readers of their own.
- F-5: `spec_check::findings_at` (`crates/stapel-cli/src/spec_check.rs`) judges `closed` from the raw
  JSON; the lint uses `state::load` (`crates/stapel-core/src/state.rs`), which refuses another
  `schema_version` and a wrong form.
- F-6: `lint::run` reads the tree files for `has_requirement`, and `spec_check::findings` reads them again;
  `check.rs` always gives `findings_at` a key; `blobs_of` returns on an error before it waits for its child.

### Shape

- `crates/stapel-core/src/spec_links.rs`: a small matcher for an Entry with `*` and `(...)`, used as a
  whole for `attributes` and as a prefix for `definitions`, that keeps the set of reached positions, so its
  time grows with the length of the Entry times the length of the text, without backtracking; `marked_test` collects the Attribute text;
  `none_lines` reads the lines of `ticket::scan` that are not `in_block`.
- `crates/stapel-cli/assets/config/test-marks/cargo.toml`, and the same text in
  `.stapel/config/test-marks/cargo.toml`: `attributes = ["#[test]", "#[*test]", "#[*test(...)]", "#[test_case(...)]"]`,
  `definitions` with `fn `, `pub fn `, `pub(...) fn ` and the same three with `async fn `; the comment
  lines explain `*` and `(...)`. `#[test]` stays a string of `attributes`, because `init::test_marks_data`
  asserts it.
- `crates/stapel-core/src/ticket.rs`: `table_cells`, `is_table_line` and `is_table_separator` (a cell of
  `-` and `:` with at least one `-`); `spec_links.rs` and `lint.rs` drop their own.
- `crates/stapel-core/src/state.rs`: `parse(text, name) -> Loaded`, which `load` calls after it reads the
  file; `findings_at` uses it for the bytes of the commit.
- `crates/stapel-core/src/spec_delta.rs`: `read` takes the lines and the block state from `ticket::scan`; a
  line that is `in_block` has no heading level, and a line of an HTML comment (a new flag of `Scanned` in
  `ticket.rs`) is left out of a Block text: the tree reader knows no comments. `levels` serves the tree files
  only and takes its fence state from the one rule of `spec_tree::read` (the character and the length of the
  opening line), which both then share (XRN-1). The lint, the links, the page, the confirmation and the close all call `read`.
- Refactors with no change of behaviour and no test of their own, in the GREEN of step 5 (R5-4, R5-5; the
  code reviewers read them): `spec_check::findings` takes the tree files that
  the lint read; `findings_at` takes `&str` for the key; `blobs_of` waits for the child and joins the
  writer on every path.

### As built

- `attributes` of the cargo data has one string more than Shape says: `#[test_case]`, for promise item 1
  (`test_case` without arguments).
- `spec_links.rs`: `entry_ends` is the matcher; `scan` is the one counting rule of the term Balanced, used by
  `attribute_text` (the Attribute text) and `paren_end` (the `(...)` of an Entry). The comment marker comes from
  the runner data, whose reader refuses an empty one.
- A line that starts with a Bracket prefix is read as one whatever the order of the strings of `between`
  (built in step 3, asserted in `spec_links_read::entry_patterns`).
- `is_table_line` and `is_table_separator` came into `ticket.rs` in step 5, not in step 4: a line `|` or `|:|`
  under a header is no separator (asserted in `spec_links::escaped_bars`).
- `lint::run` reads the tree files once also for the Delta findings of STP-72 (`delta_lines`).
- `blobs_of` kills the child after a read error, then joins the writer and waits for the child; the read loop is
  `read_blobs`.

Rejected: a regular expression in the data (a new syntax for the person to escape in TOML, and it cannot
balance brackets); the lexer of `rust_tests.rs` (it binds the marks to Rust, while the data serves any
runner); an argument list dropped from every attribute without a sign in the Entry (it changes the meaning
of an old data file).

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `spec_links::wider_test_attributes`, `spec_links::test_case_without_arguments` |
| AC-2 | `spec_links::wider_definitions` |
| AC-3 | `spec_links::attribute_over_lines` |
| AC-4 | `spec_links_read::entry_patterns` |
| AC-5 | `spec_links_read::old_data_keeps_its_meaning`, `spec_links_read::data_file_of_the_earlier_init`, `init::test_marks_data` |
| AC-6 | `spec_links::none_line_in_a_block` |
| AC-7 | `lint::table_cells_by_one_rule`, `spec_links::escaped_bars` |
| AC-8 | `check_spec::states_at_the_commit`, `check_spec::links_at_the_commit` |
| AC-9 | `init_process::this_repository_has_the_marks_data` |
| AC-10 | `spec_delta_read::headings_in_a_block`, `spec_delta::commented_delta`, `close_delta::commented_block_changes_nothing` |
| AC-11 | `close_delta::fenced_text_stays_whole`, `spec_delta_read::fences_of_a_tree_file` |

## Plan

Route: full (tag `interface`), auto. Each step names its files by path.

1. The entries and the cargo data (AC-1, AC-2, AC-4; tests `spec_links::wider_test_attributes`,
   `spec_links::wider_definitions`, `spec_links_read::entry_patterns`): RED in
   `crates/stapel-cli/tests/spec_links.rs` and `crates/stapel-core/tests/spec_links_read.rs`; GREEN in
   `crates/stapel-core/src/spec_links.rs`, `crates/stapel-cli/assets/config/test-marks/cargo.toml` and
   `.stapel/config/test-marks/cargo.toml`. After the GREEN, a coverage commit `step 1 coverage:` adds only
   `init_process::this_repository_has_the_marks_data` (AC-9).
2. Attributes over several lines (AC-3; test `spec_links::attribute_over_lines`): RED in
   `crates/stapel-cli/tests/spec_links.rs`; GREEN in `crates/stapel-core/src/spec_links.rs`. After the
   GREEN, a coverage commit `step 2 coverage:` adds only `spec_links_read::old_data_keeps_its_meaning`
   (AC-5).
3. The None line (AC-6; test `spec_links::none_line_in_a_block`): RED in
   `crates/stapel-cli/tests/spec_links.rs`; GREEN in `crates/stapel-core/src/spec_links.rs`. After the
   GREEN, a coverage commit `step 3 coverage:` adds only the test function `spec_links::none_line_forms`.
4. One Row rule (AC-7; tests `lint::table_cells_by_one_rule`, `spec_links::escaped_bars`): RED in
   `crates/stapel-cli/tests/lint.rs` and `crates/stapel-cli/tests/spec_links.rs`; GREEN in
   `crates/stapel-core/src/ticket.rs`, `crates/stapel-core/src/spec_links.rs` and
   `crates/stapel-cli/src/lint.rs`.
5. The state at the commit (AC-8; tests `check_spec::states_at_the_commit`,
   `check_spec::links_at_the_commit`): RED in `crates/stapel-cli/tests/check_spec.rs`; GREEN in
   `crates/stapel-core/src/state.rs`, `crates/stapel-cli/src/spec_check.rs`,
   `crates/stapel-cli/src/check.rs` and `crates/stapel-cli/src/lint.rs`.
6. Fix of XR1-1, CR1-3 and XR1-3, tests only (AC-1, AC-5; tests
   `spec_links_read::data_file_of_the_earlier_init`, `spec_links::test_case_without_arguments`): a coverage
   commit `step 6 coverage:` adds only these two test functions in
   `crates/stapel-core/tests/spec_links_read.rs` and `crates/stapel-cli/tests/spec_links.rs`.
7. Fix of XRM-1 and CRM-2, the headings of the Delta in a block (AC-10; tests
   `spec_delta_read::headings_in_a_block`, `spec_delta::commented_delta`,
   `close_delta::commented_block_changes_nothing`): RED in `crates/stapel-core/tests/spec_delta_read.rs`,
   `crates/stapel-cli/tests/spec_delta.rs` and `crates/stapel-cli/tests/close_delta.rs`; GREEN in
   `crates/stapel-core/src/spec_delta.rs` and `crates/stapel-core/src/ticket.rs`.
8. Fix of XRN-1 and XRN-4, the fences of the tree files (AC-11; tests
   `spec_delta_read::fences_of_a_tree_file`, `close_delta::fenced_text_stays_whole`): RED in
   `crates/stapel-core/tests/spec_delta_read.rs` and `crates/stapel-cli/tests/close_delta.rs`; GREEN in
   `crates/stapel-core/src/spec_delta.rs` and `crates/stapel-core/src/spec_tree.rs`.

## Review

Reviewers: stapel-drift once on the diff of steps 1 to 5 before code review; rounds 1 and 2 of code review
stapel-reviewer, stapel-external-reviewer (Opus) and stapel-drift. Round 1 gave no HIGH and one MEDIUM
(XR1-1: the tests of the old data used a reduced copy of the data file of STP-71); fix step 6 closed it with
CR1-3 and XR1-3. Round 2 gave no HIGH or MEDIUM. The dependencies DEP-1 and DEP-2 ended with the merge of
STP-72 before step 1. The merge round read both tickets together and found that the Delta reader of STP-72
knew no HTML comment and no fence length (XRM-1, CRM-1); the person chose to correct it here: step 7. The
review of step 7 found the same defect in the tree files (XRN-1): step 8. The review of step 8 gave no HIGH
and one MEDIUM, XRP-1, deferred. No promise is about a screen, so no stand ran. The checks ran with a case-sensitive
`TMPDIR`; the block below names the last one.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 0 | 4 | 7 | 0 | defer 1, patch 10 |
| step-drift | step-all | drift | 0 | 0 | 4 | 0 | no-change 4 |
| code-review | 1 | external, reviewer | 0 | 1 | 10 | 0 | no-change 8, patch 3 |
| code-review | 2 | external, reviewer | 0 | 0 | 3 | 0 | defer 2, no-change 1 |
| code-review | merge:9f65601d | external, reviewer | 0 | 5 | 15 | 0 | defer 11, no-change 4, patch 5 |
| dependency | STP-72:cb66a7b0:82801b8d | depends | 0 | 2 | 0 | 0 | patch 2 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | b4ed513 | 2026-12-22T15:42:33Z | cached 6, pass 1 |
<!-- stapel:review:end -->

## Summary

STP-73 widens the runner data of the test marks (plan item 6.3a). A mark now finds a test under
`#[tokio::test(...)]`, `#[rstest]`, `#[sqlx::test]` and `#[test_case(...)]`, with any visibility and `async`,
and under an attribute over several lines; the data has the signs `*` and `(...)` for it. A None line in a
fence or an HTML comment does not count, the lint and the link reader split table rows by one rule, and
`stapel check` reads a `state.json` at the commit by the rule of the lint. An existing data file is not
changed: a project gets the wider entries when it copies them or writes the file again. 8 Plan steps: 5
planned, fix step 6 (tests only) and fix steps 7 and 8.

The spec delta of STP-72 is corrected too: a heading in a fence or an HTML comment is no part of the Delta, a
comment does not get into the tree, and `stapel close` writes, replaces and hashes a requirement text with a
fence to its end. A comment takes its whole last line, also text after `-->`.

Agent decisions for the person to overrule: SR1-1, SR1-4 and SR1-7 (Decisions, 2026-12-22); small defects of
steps 2 and 4 fixed in steps 3 and 5 with an assertion each; the wrong assertion of step 1 on a line comment
corrected in the RED of step 2; XR1-2 is no-change: a bracket in a char literal, as in `#[test_case('[')]`,
hides the test under the mark also with an old data file, where a `#[test]` below it linked before (the Frame
names the char literal as not promised).

Deferred: SR1-9 (`#[*test]` also matches names such as `#[latest]`, and `#[test_case::test_case(1)]` is not
matched); XR2-1 (the older test still calls its reduced copy the file of STP-71); CR2-1 (no test with
multibyte text); CRM-3 and XRM-2 (the title of the Description section where the config sets another one).
These are for the next ticket that touches the files.

Proposed as a ticket of its own before the first tree of 6.2, one heading and fence rule for `ticket.md`, the
Delta and the tree: XRP-3 (a `##### ` heading in a Block text and the lines under it are lost at the close with
no message), XRP-1 with CRP-2 (a line of three backticks with another backtick after them is a fence only for
the tree, so a requirement text can be cut), XRP-2 with CRP-3, CRP-1, CRN-1 with XRN-5, and the test cases of
CRN-4.
