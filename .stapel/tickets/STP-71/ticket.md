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

**Promise (closed list).** All of it holds only when `.stapel/stapel.toml` has `[spec]` and the tree has
at least one requirement heading; otherwise `stapel lint` and `stapel check` behave as before (the starter
tree of `stapel init` has none).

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
   checked commit: a test named in the `Test` cell of a criterion of a closed ticket, or of the open
   ticket of the run, whose `Req` cell names the id, or a test under a mark that names it. Without one, a
   finding.
4. Where. `stapel lint` checks the working tree and the open ticket; `stapel check` checks `HEAD`, with
   the findings of STP-69 and before its test runs. A finding is one `spec:` line and exits 1.

Not promised: ids that a spec delta adds (6.4); a requirement the open ticket writes into the tree by hand
is a Known id and its criteria link it; a mark inside a block comment or a string; a test whose definition the runner data does
not describe; the links of a ticket that is not the open ticket of the branch.

**Prior art.** STP-69 (the tree, its ids and Removed lines, `spec_check`), STP-28 and STP-67 (the ticket
lint and its table parser `table_names`), STP-61 (the Kinds table, data per runner in
`.stapel/config/test-kinds/`), STP-24 (`review::criteria`); OpenSpec (scenarios under requirements);
requirement tags in the test names of BDD tools (the person chose the comment instead).

**Size.** About 400 source and 800 test lines; 7 Plan steps and 3 coverage commits. Route: full, auto (risk tag).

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
- 2026-12-21: Decision (agent, SR1-1): the rules apply only to a tree with at least one requirement, so
  the old fixtures made by `stapel init` (an empty starter tree) do not change; the old tests of
  `spec_tree.rs` and `check_spec.rs` with unlinked verified requirements change in the RED of steps 4 and
  7 and each asserts one new finding, so they fail at RED.
- 2026-12-21: Decision (agent, SR1-2): the exit 2 of `stapel check` on bad runner data is tested in
  step 7 by `check_spec::link_finding_fails_the_check`; AC-10 covers `stapel lint` only.
- 2026-12-21: Decision (agent, SR1-3): a criterion of the open ticket of the run links its existing test,
  so a requirement that the ticket writes into the tree by hand is verified by its own criteria.
- 2026-12-21: Decision (agent, SR1-4): a test name that the ticket lint cannot judge links nothing; one
  existing test of a Test cell is enough.
- 2026-12-21: Decision (agent, SR1-5): the fixtures build mark lines from pieces, so that no source line
  of this repository reads as a mark when it gets a tree.
- 2026-12-21: Decision (agent, SR1-8): a line that looks like a mark but is mis-written (`//Req:`,
  `// req:`, `// Req :`) is a mark that is not good, so it gives `bad mark`.
- 2026-12-21: Decision (agent, XR1-1, XR1-5): a criteria table is a table outside the Proof section,
  code fences and HTML comments, and a criterion row may be indented; the Proof table, which repeats the
  criteria with their tests, is not read. Rejected: a Req column in the Proof table too (each bad cell
  twice); only the Spec section (the library test and the check fixtures hold criteria tables with no
  Spec heading, and step 8 could not change them at GREEN).
- 2026-12-21: Decision (agent, XR1-2): a closed ticket of the run drops only the rules of its own
  criteria; the tree-wide rules (verified with no test, marks, runner data) still apply, because they
  judge the tree and the tests, not the ticket.
- 2026-12-21: Decision (the person, at the close): the code LOWs and the edge LOWs of rounds 1 to 4 are
  fixed in STP-71 (fix steps 13 to 16); SR1-11 with XR1-8, the wider cargo runner data, is a ticket of
  its own right after STP-71; section 7 of the plan becomes section 8.
- 2026-12-21: Decision (agent): a malformed `[check]` at the checked commit is a refusal (exit 2), as a
  malformed `[spec]` is (STP-69), not a silent fall back to cargo; a legacy `state.json` with no
  `schema_version` is not closed in the check, as in the lint, so its criteria link nothing.

## Spec

Terms (Tree, Id, Requirement and Removed line are the Terms of STP-69):

- **Criteria table**: a table of the ticket outside the Proof section (from the line `## Proof` to the
  next line that starts with `## `), code fences and HTML comments, whose header row has a cell
  `Criterion` and a separator line under it; a `|` inside a backticked span does not split a cell; its
  **criterion rows** start, after at most three leading blanks, with
  `| AC-<n> |`. The table of the Proof section, which repeats the criteria with their tests, is not one.
- **Req cell**: the cell of a criterion row under the header cell `Req`, trimmed: `none`, or one or more
  items joined by `, `, each an Id, optionally inside one pair of backticks.
- **Known id**: an id of a requirement heading of the checked tree. **Removed id**: an id of a Removed line
  of it, with its `<KEY>`.
- **None line**: a bullet of the ticket's Description section outside code fences, with its continuation
  lines (the indented lines that follow it) joined by one space, that starts with `- <YYYY-MM-DD>: `, a
  date with month 01 to 12 and day 01 to 31, and holds `AC-<n> covers no requirement: ` followed by at
  least one character that is not blank.
- **Runner data**: `.stapel/config/test-marks/<runner>.toml`, `<runner>` the `runner` of `[check]`, or
  `cargo` without `[check]`; keys `files` (globs of the test files, as the globs of
  `.stapel/config/test-kinds/`), `comment` (the comment marker), `between` (prefixes of the lines allowed
  between a mark and its test), `attributes` (the lines that make a definition a test) and `definitions`
  (prefixes of the line that defines a test). Each key is needed; no other key.
- **Mark**: a line of a listed file that `files` matches whose text, after leading spaces and tabs, is
  `<comment>`, then optional blanks, then `req` in any case, then optional blanks and `:`; it is **good**
  when it starts exactly with `<comment> Req: ` and the rest, trimmed, is items as in a Req cell (no
  `none`). A doc comment such as `/// Req: A-1` is not a mark.
- **Marked test**: the test a good mark stands above: every line after the mark up to the first other
  line, trimmed, starts with a prefix of `between`, at least one of them equals an item of `attributes`,
  and that other line, trimmed, starts with a prefix of `definitions`; the test name is the identifier
  after the prefix.
- **Linked test** of an id: a test named in the `Test` cell of a criterion row whose Req cell names the
  id, in a closed ticket or in the open ticket of the run, when the ticket lint judges that the test exists
  at the checked commit (STP-28; a name it cannot judge links nothing; one existing test of the cell is
  enough); or a marked test whose mark names the id.
- **Linking tree**: a tree with at least one requirement heading. Every rule of this ticket applies only
  to a linking tree; the empty starter tree of `stapel init` is not one.
- **Old fixtures**: the tests of `crates/stapel-cli/tests/spec_tree.rs` (step 4) and
  `crates/stapel-cli/tests/check_spec.rs` (step 7) whose trees hold a requirement with no `Mark:` line and
  no link, and expect no finding. Their RED gives those requirements `Mark: read` and adds to each changed
  test one assertion of the new finding on a further verified requirement, so each fails at RED. The
  tests of `crates/stapel-cli/tests/spec_links.rs` whose criteria table stood under `## Proof` (step 8)
  are old fixtures too: their RED moves the table under `## Spec` and adds a Proof table with AC rows.
- **Link finding**: a finding line of STP-69 form, `spec: <path>:<line>: <message>`, sorted with the tree
  findings; `<path>` of a ticket is `.stapel/tickets/<KEY>/ticket.md`.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `.stapel/stapel.toml` has no `[spec]`, or the tree is not a linking tree THE `stapel lint` and `stapel check` stdout, stderr and exit code are the same as before, also with a criteria table without a Req column, a mark that names an unknown id and a runner data file that is not TOML. | `spec_links::no_table_no_links`, `check_spec::no_tree_no_links` |
| AC-2 | IF the open ticket has a criteria table with criterion rows and no header cell `Req` THEN `stapel lint` writes the link finding `criteria table has no Req column` at the header line and exits 1. | `spec_links::missing_req_column` |
| AC-3 | IF a Req cell is empty, or is neither `none` nor items joined by `, ` THEN `stapel lint` writes `AC-<n>: empty Req cell` or `AC-<n>: bad Req cell <cell>` at the row line and exits 1. | `spec_links::bad_req_cells` |
| AC-4 | IF a Req cell names an id that is not a Known id THEN `stapel lint` writes `AC-<n>: unknown requirement <id>`, or for a Removed id `AC-<n>: requirement <id> removed in <KEY>`, at the row line and exits 1. | `spec_links::unknown_and_removed_ids` |
| AC-5 | IF a Req cell is `none` and the ticket has no None line for that criterion THEN `stapel lint` writes `AC-<n>: Req none needs a dated Decision line` at the row line and exits 1; WHEN it has one THE row gives no finding. | `spec_links::none_needs_a_decision` |
| AC-6 | WHEN the ticket is closed, or has no criterion rows THE `stapel lint` writes no link finding for its criteria; the criteria of other open tickets are not read either; the findings of AC-7, AC-9 and AC-10 are still written when the ticket of the run is closed. | `spec_links::only_the_open_ticket` |
| AC-7 | IF a requirement with no `Mark:` line has no linked test THEN `stapel lint` writes `requirement <id> is verified but no test links to it` at its heading and exits 1; a criterion of another open ticket, a criterion whose test does not exist or cannot be judged, and a `none` cell link no test, a criterion of the open ticket of the run links its existing test, and a `read` or `assumption` requirement needs none. | `spec_links::verified_needs_a_test` |
| AC-8 | WHEN a good mark stands above a test of the runner data THE test links to the ids of the mark, so a requirement linked only by it gives no AC-7 finding; two marks above one test both link it. | `spec_links::mark_links_a_test` |
| AC-9 | IF a mark is not good, names an unknown or a Removed id, or stands above no test (a blank line, other code, a function with no test attribute, the end of the file) THEN `stapel lint` writes `bad mark`, `mark names unknown requirement <id>`, `mark names requirement <id> removed in <KEY>` or `mark stands above no test` at the mark line and exits 1. | `spec_links::mark_faults` |
| AC-10 | WHEN the runner data file is missing THE marks are not read; IF it is not TOML, lacks a key, has an unknown key or a bad glob THEN `stapel lint` exits 2 with `stapel: test marks: <path>: <reason>` on stderr and writes no `spec:` line, also when the tree has findings. | `spec_links::runner_data` |
| AC-11 | WHEN `stapel check` runs on a commit whose tickets, tests, marks or runner data give a link finding THE check writes it with the tree findings, runs no test and exits 1, also when the working tree holds the fix; the ticket of the check is the open ticket at that commit; a closed ticket and a mark at that commit link their tests as AC-7 and AC-8 say, and a ticket closed at that commit, or whose `state.json` or `ticket.md` cannot be read there, keeps the findings of AC-7 and AC-9; IF the runner data at that commit is malformed THEN the check exits 2 as AC-10 says and runs no test; IF the `[check]` table of the `stapel.toml` at that commit is malformed THEN the check exits 2 with `stapel: .stapel/stapel.toml at <commit>: <reason>`, as for `[spec]`, and runs no test. | `check_spec::link_finding_fails_the_check`, `check_spec::links_at_the_commit`, `check_spec::states_at_the_commit` |
| AC-12 | WHEN the open ticket, a test file and the tree hold a link fault of each kind THE stdout of `stapel lint` equals the golden file `spec_links.txt`. | `spec_links::findings_of_broken_links` |
| AC-13 | WHEN `stapel init` runs THE file `.stapel/config/test-marks/cargo.toml` is written when it is missing and kept when it exists; its data marks `#[test]` functions with `//` comments. | `init::test_marks_data` |
| AC-14 | WHEN the module `spec_links` of `stapel-core` reads a ticket text and a test file with runner data THE result gives each criterion row with its number, line, Req items or `none` and named tests, each None line criterion, and each mark with its line, ids and marked test name. | `spec_links_read::reads_links` |

## Test plan

Test files: `crates/stapel-cli/tests/spec_links.rs` (with the golden file `spec_links.txt` in
`crates/stapel-cli/tests/golden/`), `crates/stapel-cli/tests/check_spec.rs`,
`crates/stapel-cli/tests/init.rs` and `crates/stapel-core/tests/spec_links_read.rs`. The fixtures are
temporary git repositories with `[spec]`, a tree, an open ticket and closed tickets, as in `spec_tree.rs`;
`check_spec.rs` uses the fake test runner of `tests/common`. Light tests through `stapel cargo` with `-j 4`
and `--test-threads=4`: in `stapel-cli` the targets `spec_links`, `spec_tree`, `check_spec`, `init` and
`lint`, in `stapel-core` the target `spec_links_read`; before each GREEN also `ticket_drift` (the ticket
lint) and `fixtures` (the private-data test); step 7 also `init_process`, `check`, `check_cache` and
`check_junit` (the radius of `check.rs`). The fixtures build every mark line from pieces (such as
`format!("// {}: A-1", "Req")`), so that no source line of this repository reads as a mark once it has a
tree (6.2). Coverage tests, which pass before
their code: `spec_links::no_table_no_links` (after step 2), `spec_links::only_the_open_ticket` (after step
3), `spec_links::findings_of_broken_links` (after step 7), `check_spec::no_tree_no_links` (after step
10) and `check_spec::states_at_the_commit` (step 16).

| Category | Cases | Tests |
|---|---|---|
| No table | no `[spec]`; a starter tree with no requirement; each with a 3-column criteria table, a mark `// Req: NOPE-1` above a test and a runner data file that is not TOML: output and exit as before | `spec_links::no_table_no_links` |
| Column | a criteria table with rows and no `Req`; a second criteria table with `Req`; a table with `Criterion` and no rows (no finding); a `Req` column in another table (not read); a Spec table with `Req` and a Proof table `\| Criterion \| Test \|` with AC rows (no finding); a table in a code fence of Spec (not read); an indented criterion row (read); a table inside an HTML comment (not read); a row indented by four spaces (not read) | `spec_links::missing_req_column` |
| Cells | empty; blank; `A-1,A-2`; `A-1 , A-2`; `a-1`; `A-01`; `none, A-1`; ``` `A-1` ``` (good); ``` ``A-1`` ```; `None`; a trailing `, `; a row with fewer cells than the header (`empty Req cell`); a Criterion cell holding `` `a|b` `` before a good Req cell (no finding) | `spec_links::bad_req_cells` |
| Ids | an unknown id; a Removed id; one known and one unknown in one cell; an id that is only a capability id | `spec_links::unknown_and_removed_ids` |
| None | no None line; a line with no date; a line naming `AC-10` for `AC-1`; a line with no reason; a None line under Spec, not Description; a good line; a good line wrapped after `AC-<n>` onto an indented line (good); the date `2026-99-99` (not a None line); a None line inside a code fence of Description (not one) | `spec_links::none_needs_a_decision` |
| Which ticket | a closed ticket with bad cells; an open ticket with no Spec yet; a second open ticket with bad cells; the lint of a closed ticket with a verified requirement that no test links and a mark that names an unknown id (both findings) | `spec_links::only_the_open_ticket` |
| Verified | no link; a link from another open ticket only; a link from a closed ticket whose test is missing; a closed ticket naming `not a test` (cannot be judged); through `none`; a closed ticket link with its test present, and a cell of two tests with one present (no finding); a link of the open ticket of the run with its test present (no finding); `Mark: read` and `Mark: assumption` with no link (no finding) | `spec_links::verified_needs_a_test` |
| Mark links | `// Req: A-1` above `#[test]` and `fn t()`; with `///` docs and `#[ignore]` between; two marks; a mark in a unit test module of `src/`; a mark with two ids | `spec_links::mark_links_a_test` |
| Mark faults | `// Req:`; `// Req: a-1`; `// Req: none`; `//Req: A-1`; `//  Req: A-1`; `// req: A-1`; `// Req : A-1`; an unknown id; a Removed id; a blank line between; `let x = 1;` after; a `fn` with no `#[test]`; the last line of the file; `/* Req: A-1 */` and `/// Req: A-1` (not marks) | `spec_links::mark_faults` |
| Runner data | missing (a mark-only link gives the AC-7 finding); not TOML; no `definitions`; an unknown key; `files = ["/x"]`; not TOML with a tree finding (no `spec:` line); `[check] runner = "junit"` reads `junit.toml` | `spec_links::runner_data` |
| Check | a bad Req cell committed and fixed only in the working tree: the line, exit 1, no test run; a malformed runner data file committed: exit 2, no test run; a valid tree and links: the summary line and the run as before; `[check] runner = 5` in the `stapel.toml` of the checked commit: exit 2 with `stapel: .stapel/stapel.toml at <commit>: <reason>`, no test run | `check_spec::link_finding_fails_the_check` |
| Check links | at the checked commit: a verified requirement linked only by a closed ticket whose test exists (no finding); one linked only by a committed mark (no finding); the check of a ticket closed at that commit with an unlinked verified requirement and a mark of an unknown id (both findings, exit 1); the same tree for a ticket open in the working tree and closed at the checked commit, for one whose `state.json` is not committed, and for one whose committed `state.json` is not JSON (both findings, exit 1 each); a ticket open at the checked commit with an open `state.json` and an uncommitted `ticket.md` (both findings, exit 1); a ticket closed in the working tree and open at the checked commit whose own criterion links a verified requirement to an existing test (no finding) | `check_spec::links_at_the_commit` |
| Check, no tree | a starter tree with no requirement at the checked commit, a criteria table without `Req`, a mark of an unknown id and runner data that is not TOML: the check runs as before | `check_spec::no_tree_no_links` |
| Check, states | at the checked commit, with a verified requirement linked only by the criterion of ticket XYZ-2: XYZ-2 with a `state.json` that is not JSON, and XYZ-2 with a legacy `state.json` that has `closed` and no `schema_version` (each: the AC-7 finding, exit 1); the open ticket with a `ticket.md` that is not UTF-8 (the AC-7 and mark findings, exit 1, no test run); the ticket closed in the working tree and open at the commit, its criterion linking the requirement (exit 0 and the test run of the step) | `check_spec::states_at_the_commit` |
| Old fixtures | the changed tests of `spec_tree.rs` (step 4), `check_spec.rs` (step 7) and `spec_links.rs` (step 8): `Mark: read` on their verified requirements and one asserted AC-7 finding each (steps 4 and 7); the criteria table moved under `## Spec` with a Proof table added (step 8) | the changed tests, listed by the builder of the step in its report |
| Golden | a fault of each kind of AC-2 to AC-9 in the ticket, two test files and two capability files | `spec_links::findings_of_broken_links` |
| Init | a new project gets the file; an edited copy is kept on a second run | `init::test_marks_data` |
| Library | a table with Req and Test cells; a None line; a test file with two marks and a bad mark | `spec_links_read::reads_links` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| library-api | example | `spec_links_read::reads_links` |
| system | example | `spec_links::no_table_no_links`, `spec_links::missing_req_column`, `spec_links::bad_req_cells`, `spec_links::unknown_and_removed_ids`, `spec_links::none_needs_a_decision`, `spec_links::only_the_open_ticket`, `spec_links::verified_needs_a_test`, `spec_links::mark_links_a_test`, `spec_links::mark_faults`, `spec_links::runner_data`, `check_spec::link_finding_fails_the_check`, `check_spec::links_at_the_commit`, `check_spec::no_tree_no_links`, `check_spec::states_at_the_commit`, `init::test_marks_data` |
| system | golden | `spec_links::findings_of_broken_links` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| Req cell | `none` or Ids joined by `, ` | one id / not bounded | empty or blank: `empty Req cell` | each form of the Cells row: `bad Req cell` | exact text; one space after each comma | `spec_links::bad_req_cells` |
| None line | `- <YYYY-MM-DD>: … AC-<n> covers no requirement: <reason>`, continuation lines joined | one character of reason | no reason: not a None line | no date, a date that does not exist (`2026-99-99`), another `AC-<n>`, outside Description, inside a code fence | `AC-<n>` as a whole word | `spec_links::none_needs_a_decision` |
| mark | `<comment> Req: <items>` | one id / not bounded | `// Req:`: `bad mark` | each form of the Mark faults row | exact text after leading blanks | `spec_links::mark_faults` |
| runner data | TOML, five keys | one item per list / not bounded | a missing file: marks not read | not TOML, a missing or unknown key, a bad glob: exit 2 | glob forms of `test-kinds` | `spec_links::runner_data` |
| `KEY` of `stapel lint` | ticket key | as STP-28 | the ticket of the branch | as STP-28 | — | `spec_links::only_the_open_ticket` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | no `[spec]` at the checked commit | no link finding | `spec_links::no_table_no_links` |
| git | dirty tree: the fix only in the working tree | `stapel lint` reads it; `stapel check` reads the checked commit | `check_spec::link_finding_fails_the_check` |
| git | untracked test files; ignored test files | untracked read by `stapel lint`; ignored not read | `spec_links::mark_links_a_test` |
| git | a criterion test in an untracked file | judged at `HEAD` as the ticket lint does: missing, links nothing | not promised |
| git | history shape, shallow clone, SHA-256, detached HEAD, worktrees | as STP-69 | not promised |
| git | submodules and symbolic links among the test files | skipped | not promised |
| git | paths with spaces or non-ASCII characters | `-z` output | `spec_links::mark_links_a_test` |
| tickets | a ticket folder whose `state.json` cannot be read, or has no `schema_version` (a legacy ticket), at the checked commit | not closed: its criteria link nothing, as in `stapel lint` | `check_spec::states_at_the_commit` |
| tickets | the open ticket's `ticket.md` at the checked commit is not UTF-8 | read as missing: empty criteria text | `check_spec::states_at_the_commit` |
| os | a test file that is not UTF-8 | its marks are not read | not promised |
| os | a large repository (many listed files) | only files that `files` matches are read | not promised |
| os | a case-insensitive file system: `files` globs and test paths | globs match the paths git lists, case as listed | not promised |
| tickets | a cell holding an escaped `\|` | not promised | not promised |

**Review Focus:** a mark inside a block comment or a raw string that looks like a line comment (read as a
mark; not promised); a test defined by a macro such as `proptest!` (no definition line: `mark stands above
no test`; not promised); a criteria table split in two by a blank line (two tables, each checked;
`spec_links::missing_req_column`); a `Req` header cell with backticks (not the header `Req`: missing
column; not promised).

**Author self-check.** Done on 2026-12-21, again after spec review round 1: each promise item maps to criteria (1: AC-2 to AC-6; 2: AC-8,
AC-9, AC-10, AC-13; 3: AC-7; 4: AC-11, AC-12; the condition on `[spec]`: AC-1); AC-14 fixes the library
for the trace of the next ticket of 6.3.

## Design

### Facts

- F-1: `stapel lint` (`crates/stapel-cli/src/lint.rs`, `run`) prints the tree findings of
  `spec_check::findings` after its other checks, when `config.spec_dir()` is set; a finding makes the exit
  1 and drops the `lint: <KEY> clean` line (STP-69).
- F-2: `stapel check` reads the tree at the checked commit with `spec_check::dir_at` and
  `spec_check::findings_at` before the dirty-tree refusal and every test run (STP-69 AC-18).
- F-3: `spec_check::judge` reads the tree with `spec_tree::read`, adds the missing map and glossary and
  the ids that disappeared since the base, and formats every finding with `spec_tree::lines`.
- F-4: the ticket lint judges whether a named test exists at `HEAD` with `exists` in `lint.rs`
  (`Some(true)`, `Some(false)`, or `None` for a name it cannot judge); `brief::row_number` reads `AC-<n>`
  of a criterion row and `brief::cells` splits a table row.
- F-5: `.stapel/config/test-kinds/` holds the data of `stapel pyramid` per runner, written by `stapel init`
  with `plan_create`, which never overwrites; `test_kinds::glob_fault` judges a glob.
- F-6: `tickets::list` gives every ticket folder with its status (open, closed, legacy, unreadable).

### Shape

- `crates/stapel-core/src/spec_links.rs` (new, public): `criteria(text) -> Criteria` with the header
  lines of criteria tables that lack `Req` and the `CriterionRow { n, line, req: ReqCell, tests }` rows,
  `ReqCell { Ids(Vec<String>), None, Empty, Bad(String) }`; `none_lines(text) -> Vec<u64>` (the criterion
  numbers of the None lines of the Description section); `RunnerData { files, comment, between,
  attributes, definitions }` with `parse(text) -> Result<RunnerData, String>`; `marks(text, data) ->
  Vec<Mark>` with `Mark { line, ids: Result<Vec<String>, ()>, test: Option<String> }`. Pure functions, no
  file or git access, so the trace of the next ticket reuses them.
- `crates/stapel-core/src/spec_tree.rs`: `Tree::known()` and `Tree::removed_key(id)` for the id lookups.
- `crates/stapel-cli/src/spec_check.rs`: `judge` gets a `Links` input: the open ticket's path and text (an
  empty text when the ticket of the run is closed), `linked` (the ids that a linked test exists for,
  computed by the caller from the closed tickets and the open ticket of the run with `exists` of
  `lint.rs`, at `HEAD` for the lint and at the checked commit for the check), and `Marks` (the runner data
  path and text and the listed test files with their bytes, or none when the runner data file is
  missing); it adds the link findings of AC-2 to AC-10 to the tree findings before `spec_tree::lines`; a
  malformed runner data file gives the refusal `stapel: test marks: <path>: <reason>`.
- `crates/stapel-cli/src/lint.rs`: takes the runner from `Config.check` and passes the open ticket of the
  run (an empty text when it is closed), the linked set from the closed tickets of `tickets::list`, and
  the working-tree test files; a bad runner data file is a refusal (exit 2) before any `spec:` line.
- `crates/stapel-cli/src/check.rs` through `spec_check::findings_at`: the same at the checked commit, with
  the runner read by `Config::runner_of` from the `stapel.toml` at that commit (a malformed `[check]`
  is a refusal); tickets, `state.json` and test files read with `git show`, `git ls-tree` and one
  `git cat-file --batch`; the open ticket is the ticket of the check when it is open at that commit.
- `crates/stapel-cli/src/init.rs` and `crates/stapel-cli/assets/config/test-marks/cargo.toml` (new):
  `files = ["**/*.rs"]`, `comment = "//"`, `between = ["//", "#["]`, `attributes = ["#[test]"]`,
  `definitions = ["fn ", "pub fn ", "async fn ", "pub async fn "]`; written with `plan_create`.
- `crates/stapel-cli/assets/skill.md` and its installed copy `.claude/skills/stapel/SKILL.md`: rule 3 gets
  one sentence: with `[spec]`, the criteria table has a column `Req` (ids or `none` with a dated Decision
  line `AC-<n> covers no requirement: <reason>`), and a test no criterion names may carry a mark
  `// Req: <id>` above it.

### As built

- Step 4: five old tests of `spec_tree.rs` with malformed fixtures (`title_faults`, `section_faults`,
  `sentence_faults`, `mark_faults`, `findings_of_a_broken_tree`) assert the new verified finding in their
  expected lists instead of getting `Mark: read`, since `Mark: read` would shift their asserted lines; the
  golden `spec_findings.txt` gained 4 lines. The other 11 changed old tests use `Mark: read` plus one
  asserted finding on `zz-verified.md`. The helper `capability()` of `spec_links.rs` writes `Mark: read`.
- Step 5: the cargo runner data adds `pub async fn ` to `definitions`.
- Step 7: `spec_check::findings_at` takes the key of the ticket of the check (since step 12 always given;
  its `state.json` at the checked commit says whether it is open there) and reads the tickets, the test
  files (`test_files_at`, `entries_at`) and the runner data at the checked commit; `exists` and `tree_files` of `lint.rs` are `pub(crate)` so that the check judges a test
  of a closed ticket the same way as the lint. The helper `capability()` of `check_spec.rs` writes
  `Mark: read`, and `valid_tree_passes` asserts the verified finding of `VER-1`.
- Step 8: `spec_links::criteria` skips the Proof section, code fences, HTML comments and heading lines,
  and trims the leading blanks of a row; the old fixtures of `spec_links.rs` hold their table under
  `## Spec` and end with the shared Proof table `PROOF`.
- Steps 9 to 12: `lint.rs` and `spec_check::findings_at` always pass `Links`; for a ticket of the run that
  is closed, and in the check also for one whose `state.json` or `ticket.md` cannot be read at the checked
  commit, the ticket text is empty, so only the rules of its own criteria are dropped. `check.rs` passes
  the key of the ticket also when it is closed in the working tree; a ticket open at the checked commit
  is read as the open ticket, and the key stays in its path.
- Step 13: `Config::runner_of` in `config.rs` reads the runner of a `stapel.toml` text with the `Check`
  struct of `Config`; `spec_check::linked_set` computes the linked set for the lint and the check and
  judges each test name once; `spec_check::has_requirement` tells a linking tree, and both commands read
  tickets, runner data and test files only for one; `blobs_of` reads the test files at the commit with
  one `git cat-file --batch`. The lint still takes the runner from its loaded `Config`, which parses
  `[check]` with the same struct.
- Steps 14 and 15: `none_lines` keeps its own fence reader (``` and `~~~`) and joins the indented
  continuation lines of a bullet; `is_date` checks month and day; `is_table_line` (at most three leading
  spaces, a tab does not count) applies to the header and separator lines too; `split_cells` splits
  outside backticked spans, and `brief::cells` is unchanged.
- Step 16: `check_spec::states_at_the_commit` pins a state that is not JSON, a legacy state, a
  `ticket.md` that is not UTF-8, and the XR3-1 case with the exact exit code 0 and a test run.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `spec_links::no_table_no_links`, `check_spec::no_tree_no_links` |
| AC-2 | `spec_links::missing_req_column` |
| AC-3 | `spec_links::bad_req_cells` |
| AC-4 | `spec_links::unknown_and_removed_ids` |
| AC-5 | `spec_links::none_needs_a_decision` |
| AC-6 | `spec_links::only_the_open_ticket` |
| AC-7 | `spec_links::verified_needs_a_test` |
| AC-8 | `spec_links::mark_links_a_test` |
| AC-9 | `spec_links::mark_faults` |
| AC-10 | `spec_links::runner_data` |
| AC-11 | `check_spec::link_finding_fails_the_check`, `check_spec::links_at_the_commit`, `check_spec::states_at_the_commit` |
| AC-12 | `spec_links::findings_of_broken_links` |
| AC-13 | `init::test_marks_data` |
| AC-14 | `spec_links_read::reads_links` |

## Plan

Route: full (tag `interface`), auto. Each step names its files by path.

1. The library (AC-14; test `spec_links_read::reads_links`): RED adds
   `crates/stapel-core/tests/spec_links_read.rs` only; GREEN adds `crates/stapel-core/src/spec_links.rs`
   and `crates/stapel-core/src/lib.rs`.
2. The Req column and cells (AC-2, AC-3; tests `spec_links::missing_req_column`,
   `spec_links::bad_req_cells`): RED adds `crates/stapel-cli/tests/spec_links.rs` with its fixture
   helpers; GREEN in `crates/stapel-cli/src/spec_check.rs` and `crates/stapel-cli/src/lint.rs`. After the
   GREEN, a coverage commit `step 2 coverage:` adds only the test function `spec_links::no_table_no_links`
   (AC-1).
3. Ids and `none` (AC-4, AC-5; tests `spec_links::unknown_and_removed_ids`,
   `spec_links::none_needs_a_decision`): RED in `crates/stapel-cli/tests/spec_links.rs`; GREEN in
   `crates/stapel-cli/src/spec_check.rs` and `crates/stapel-core/src/spec_tree.rs`. After the GREEN, a
   coverage commit `step 3 coverage:` adds only the test function `spec_links::only_the_open_ticket`
   (AC-6).
4. Verified (AC-7; test `spec_links::verified_needs_a_test`): RED in
   `crates/stapel-cli/tests/spec_links.rs`, and the Old fixtures of `crates/stapel-cli/tests/spec_tree.rs`
   as the Spec term says; GREEN in `crates/stapel-cli/src/spec_check.rs` and
   `crates/stapel-cli/src/lint.rs`.
5. The runner data of init (AC-13; test `init::test_marks_data`): RED in `crates/stapel-cli/tests/init.rs`;
   GREEN in `crates/stapel-cli/src/init.rs` and `crates/stapel-cli/assets/config/test-marks/cargo.toml`
   (new), and the installed copy `.stapel/config/test-marks/cargo.toml` of this repository.
6. Marks (AC-8, AC-9, AC-10; tests `spec_links::mark_links_a_test`, `spec_links::mark_faults`,
   `spec_links::runner_data`): RED in `crates/stapel-cli/tests/spec_links.rs`; GREEN in
   `crates/stapel-cli/src/spec_check.rs`, `crates/stapel-cli/src/lint.rs` and
   `crates/stapel-core/src/spec_links.rs`.
7. The check (AC-11; test `check_spec::link_finding_fails_the_check`): RED in
   `crates/stapel-cli/tests/check_spec.rs`, with its Old fixtures; GREEN in `crates/stapel-cli/src/check.rs`,
   `crates/stapel-cli/src/spec_check.rs`, `crates/stapel-cli/assets/skill.md` and
   `.claude/skills/stapel/SKILL.md`. After the GREEN, a coverage commit `step 7 coverage:` adds only the
   test function `spec_links::findings_of_broken_links` (AC-12) and its golden file `spec_links.txt`.
8. Fix of XR1-1 and XR1-5, the criteria table of the Spec section (AC-2; test
   `spec_links::missing_req_column`): RED in `crates/stapel-cli/tests/spec_links.rs`: the Column cases of
   the Test plan, and the Old fixtures of `spec_links.rs` whose criteria table stands under `## Proof`
   move it under `## Spec` and get a Proof table `| Criterion | Test |` with AC rows, so each fails at
   RED; GREEN in `crates/stapel-core/src/spec_links.rs`.
9. Fix of XR1-2, the links when the ticket of the lint is closed (AC-6; test
   `spec_links::only_the_open_ticket`): RED in `crates/stapel-cli/tests/spec_links.rs` (the new case of the
   Which ticket row); GREEN in `crates/stapel-cli/src/lint.rs`.
10. Fix of XR1-3, the links at the checked commit (AC-11; test `check_spec::links_at_the_commit`): RED in
   `crates/stapel-cli/tests/check_spec.rs`; GREEN in `crates/stapel-cli/src/spec_check.rs`. After the
   GREEN, a coverage commit `step 10 coverage:` adds only the test function `check_spec::no_tree_no_links`
   (AC-1, XR1-10).
11. Fix of XR2-1 and XR2-2, the check of a ticket whose state cannot be read at the commit (AC-11; test
   `check_spec::links_at_the_commit`): RED in `crates/stapel-cli/tests/check_spec.rs` (the new cases of the
   Check links row); GREEN in `crates/stapel-cli/src/spec_check.rs`.
12. Fix of XR3-1, XR3-2 and XR3-3, the open ticket judged at the checked commit (AC-11; test
   `check_spec::links_at_the_commit`): RED in `crates/stapel-cli/tests/check_spec.rs` (the last two cases of
   the Check links row); GREEN in `crates/stapel-cli/src/check.rs` (the key of the ticket always passed, the
   comment corrected) and `crates/stapel-cli/src/spec_check.rs` (its `state.json` at the commit decides;
   the key stays in the ticket path).
13. One reader of the links (AC-11; test `check_spec::link_finding_fails_the_check`): RED in
   `crates/stapel-cli/tests/check_spec.rs` (the case `[check] runner = 5` of the Check row); GREEN in
   `crates/stapel-core/src/config.rs` (`Config::runner_of`, the runner of a `stapel.toml` text as `Config`
   reads it), `crates/stapel-cli/src/spec_check.rs` and `crates/stapel-cli/src/lint.rs`: one function for
   the linked set, shared by the lint and the check, judges each test name once; tickets and test files
   are read only for a linking tree; one `git cat-file --batch` reads the test files at the commit.
14. Wrapped None lines (AC-5; test `spec_links::none_needs_a_decision`): RED in
   `crates/stapel-cli/tests/spec_links.rs` (the new cases of the None row); GREEN in
   `crates/stapel-core/src/spec_links.rs` (continuation lines, real dates, fences in Description).
15. The table edges (AC-2, AC-3; tests `spec_links::missing_req_column`, `spec_links::bad_req_cells`): RED
   in `crates/stapel-cli/tests/spec_links.rs` (the new cases of the Column and Cells rows); GREEN in
   `crates/stapel-core/src/spec_links.rs` (rows indented by at most three blanks, cells split outside
   backticked spans).
16. The ticket states at the checked commit (AC-11): a coverage commit `step 16 coverage:` adds only the
   test function `check_spec::states_at_the_commit` (the Check, states row) to
   `crates/stapel-cli/tests/check_spec.rs`.

## Review

Reviewers: spec review round 1 (stapel-spec-reviewer); code review rounds 1 to 4 (stapel-reviewer and
stapel-external-reviewer on Opus); stapel-drift on the whole ticket in round 1 (tag `interface`), no
finding. Round 1 gave fix steps 8 to 10 (XR1-1, XR1-5, XR1-2, XR1-3, XR1-10) and the Design and Test plan
edits of XR1-4 and XR1-7; round 2 gave fix step 11 (XR2-1, R2-1, XR2-2) and the Term edit of XR2-6;
round 3 gave fix step 12 (XR3-1, XR3-2, R3-1, XR3-3); round 4 found no HIGH or MEDIUM finding, and its
XR4-1 is a Design text edit. Step 9 of the first Plan was split in two because its brief was over the
limit. The full checks ran with a case-sensitive TMPDIR; the five `check_junit` failures of the step 7
builder came from its TMPDIR and passed in the check.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 1 | 4 | 6 | 0 | defer 1, patch 10 |
| code-review | 1 | external, reviewer | 0 | 3 | 11 | 0 | defer 1, no-change 1, patch 12 |
| code-review | 2 | external, reviewer | 0 | 1 | 11 | 0 | no-change 1, patch 11 |
| code-review | 3 | external, reviewer | 0 | 1 | 4 | 0 | patch 5 |
| code-review | 4 | external, reviewer | 0 | 0 | 3 | 0 | patch 3 |
| code-review | 5 | external, reviewer | 0 | 0 | 10 | 0 | defer 9, patch 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 485247d | 2026-12-22T06:15:19Z | cached 12, pass 3 |
<!-- stapel:review:end -->

## Summary

With `[spec]` and a tree that has a requirement, a criteria table of a ticket has a column `Req` (ids, or
`none` with a dated Decision line), and a test may carry the mark `// Req: <id>` above it; the marks are
read with the runner data `.stapel/config/test-marks/<runner>.toml`, which `stapel init` writes for cargo.
A verified requirement needs a linked test: a criterion of a closed ticket or of the open ticket of the
run whose test exists, or a mark. `stapel lint` checks the working tree and `stapel check` the checked
commit, before any test runs. The library `stapel_core::spec_links` reads the links for the trace of the
next ticket of 6.3. Plan item 6.2 moved after 6.4, and phase 7 (architecture checks and agent decisions)
was added to `docs/PLAN.md` at the person's request (ledger 2026-12-21).

For the person to decide at the close or in a later ticket:

At the close the person chose to fix the code and edge LOW findings of rounds 1 to 4 in this ticket (fix
steps 13 to 16), to take SR1-11 with XR1-8 as plan item 6.3a right after STP-71, and to renumber Out of
scope as section 8 of the plan (XR2-5).

Deferred to plan item 6.3a, which changes the same readers next (round 5, all LOW):

- SR1-11 (outside) with XR1-8: wider cargo runner data (`#[tokio::test]`, `#[rstest]`, `pub(crate) fn`)
  and a multi-line attribute between a mark and its test.
- Fence and comment readers: `none_lines` has its own fence reader, looser than `ticket::scan`, and a
  None line inside an HTML comment counts (R5-3, XR5-4); one cell reader for the STP-28 lint and the
  links (XR5-5, outside).
- State reading: the check judges "closed at the commit" with its own reader, so a `state.json` of
  another `schema_version` links in the check and not in the lint (XR5-2).
- Test gaps: single-bound dates, a `~~~` fence, a reason on the continuation line (R5-1); the old
  `assert_ne!` of the XR3-1 case (R5-2); a non-UTF-8 fixture that tells a lossy read apart (XR5-3).
- Small code points: `blobs_of` does not wait for its git child on an error, an escaped bar in a cell
  (R5-4); a second read of the tree in the lint and the dead `Option` key of `findings_at` (R5-5).
- Agent decisions of 2026-12-21 in Decisions (SR1 choices, XR1-1, XR1-2, the `[check]` refusal), open to
  overrule.
