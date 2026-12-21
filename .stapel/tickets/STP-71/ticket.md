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

Terms (Tree, Id, Requirement and Removed line are the Terms of STP-69):

- **Criteria table**: a table of the ticket whose header row has a cell `Criterion` and a separator line
  under it; its **criterion rows** start with `| AC-<n> |`.
- **Req cell**: the cell of a criterion row under the header cell `Req`, trimmed: `none`, or one or more
  items joined by `, `, each an Id, optionally inside one pair of backticks.
- **Known id**: an id of a requirement heading of the checked tree. **Removed id**: an id of a Removed line
  of it, with its `<KEY>`.
- **None line**: a line of the ticket's Description section that starts with `- <YYYY-MM-DD>: ` and holds
  `AC-<n> covers no requirement: ` followed by at least one character that is not blank.
- **Runner data**: `.stapel/config/test-marks/<runner>.toml`, `<runner>` the `runner` of `[check]`, or
  `cargo` without `[check]`; keys `files` (globs of the test files, as the globs of
  `.stapel/config/test-kinds/`), `comment` (the comment marker), `between` (prefixes of the lines allowed
  between a mark and its test), `attributes` (the lines that make a definition a test) and `definitions`
  (prefixes of the line that defines a test). Each key is needed; no other key.
- **Mark**: a line of a listed file that `files` matches whose text, after leading spaces and tabs, starts
  with `<comment> Req:`; it is **good** when the rest, trimmed, is items as in a Req cell (no `none`).
- **Marked test**: the test a good mark stands above: every line after the mark up to the first other
  line, trimmed, starts with a prefix of `between`, at least one of them equals an item of `attributes`,
  and that other line, trimmed, starts with a prefix of `definitions`; the test name is the identifier
  after the prefix.
- **Linked test** of an id: a test named in the `Test` cell of a criterion row of a closed ticket whose
  Req cell names the id, when the test exists at the checked commit as the ticket lint judges named tests
  (STP-28); or a marked test whose mark names the id.
- **Link finding**: a finding line of STP-69 form, `spec: <path>:<line>: <message>`, sorted with the tree
  findings; `<path>` of a ticket is `.stapel/tickets/<KEY>/ticket.md`.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `.stapel/stapel.toml` has no `[spec]` THE `stapel lint` and `stapel check` stdout, stderr and exit code are the same as before, also with a criteria table without a Req column and a mark that names an unknown id. | `spec_links::no_table_no_links` |
| AC-2 | IF the open ticket has a criteria table with criterion rows and no header cell `Req` THEN `stapel lint` writes the link finding `criteria table has no Req column` at the header line and exits 1. | `spec_links::missing_req_column` |
| AC-3 | IF a Req cell is empty, or is neither `none` nor items joined by `, ` THEN `stapel lint` writes `AC-<n>: empty Req cell` or `AC-<n>: bad Req cell <cell>` at the row line and exits 1. | `spec_links::bad_req_cells` |
| AC-4 | IF a Req cell names an id that is not a Known id THEN `stapel lint` writes `AC-<n>: unknown requirement <id>`, or for a Removed id `AC-<n>: requirement <id> removed in <KEY>`, at the row line and exits 1. | `spec_links::unknown_and_removed_ids` |
| AC-5 | IF a Req cell is `none` and the ticket has no None line for that criterion THEN `stapel lint` writes `AC-<n>: Req none needs a dated Decision line` at the row line and exits 1; WHEN it has one THE row gives no finding. | `spec_links::none_needs_a_decision` |
| AC-6 | WHEN the ticket is closed, or has no criterion rows THE `stapel lint` writes no link finding for its criteria; the criteria of other open tickets are not read either. | `spec_links::only_the_open_ticket` |
| AC-7 | IF a requirement with no `Mark:` line has no linked test THEN `stapel lint` writes `requirement <id> is verified but no test links to it` at its heading and exits 1; a criterion of an open ticket, a criterion whose test does not exist, and a `none` cell link no test, and a `read` or `assumption` requirement needs none. | `spec_links::verified_needs_a_test` |
| AC-8 | WHEN a good mark stands above a test of the runner data THE test links to the ids of the mark, so a requirement linked only by it gives no AC-7 finding; two marks above one test both link it. | `spec_links::mark_links_a_test` |
| AC-9 | IF a mark is not good, names an unknown or a Removed id, or stands above no test (a blank line, other code, a function with no test attribute, the end of the file) THEN `stapel lint` writes `bad mark`, `mark names unknown requirement <id>`, `mark names requirement <id> removed in <KEY>` or `mark stands above no test` at the mark line and exits 1. | `spec_links::mark_faults` |
| AC-10 | WHEN the runner data file is missing THE marks are not read; IF it is not TOML, lacks a key, has an unknown key or a bad glob THEN `stapel lint` and `stapel check` exit 2 with `stapel: test marks: <path>: <reason>` on stderr and write no `spec:` line. | `spec_links::runner_data` |
| AC-11 | WHEN `stapel check` runs on a commit whose tickets, tests, marks or runner data give a link finding THE check writes it with the tree findings, runs no test and exits 1, also when the working tree holds the fix; the ticket of the check is the open ticket at that commit. | `check_spec::link_finding_fails_the_check` |
| AC-12 | WHEN the open ticket, a test file and the tree hold a link fault of each kind THE stdout of `stapel lint` equals the golden file `spec_links.txt`. | `spec_links::findings_of_broken_links` |
| AC-13 | WHEN `stapel init` runs THE file `.stapel/config/test-marks/cargo.toml` is written when it is missing and kept when it exists; its data marks `#[test]` functions with `//` comments. | `init::test_marks_data` |
| AC-14 | WHEN `stapel_core::spec_links` reads a ticket text and a test file with runner data THE result gives each criterion row with its number, line, Req items or `none` and named tests, each None line criterion, and each mark with its line, ids and marked test name. | `spec_links_read::reads_links` |

## Test plan

Test files: `crates/stapel-cli/tests/spec_links.rs` (with the golden file `spec_links.txt` in
`crates/stapel-cli/tests/golden/`), `crates/stapel-cli/tests/check_spec.rs`,
`crates/stapel-cli/tests/init.rs` and `crates/stapel-core/tests/spec_links_read.rs`. The fixtures are
temporary git repositories with `[spec]`, a tree, an open ticket and closed tickets, as in `spec_tree.rs`;
`check_spec.rs` uses the fake test runner of `tests/common`. Light tests through `stapel cargo` with `-j 4`
and `--test-threads=4`: in `stapel-cli` the targets `spec_links`, `spec_tree`, `check_spec`, `init` and
`lint`, in `stapel-core` the target `spec_links_read`; before each GREEN also `ticket_drift` (the ticket
lint) and `fixtures` (the private-data test); step 7 also `init_process`. Coverage tests, which pass before
their code: `spec_links::no_table_no_links` (after step 2), `spec_links::only_the_open_ticket` (after step
3) and `spec_links::findings_of_broken_links` (after step 7).

| Category | Cases | Tests |
|---|---|---|
| No table | no `[spec]`; a 3-column criteria table; a mark `// Req: NOPE-1` above a test: output and exit as before | `spec_links::no_table_no_links` |
| Column | a criteria table with rows and no `Req`; a second criteria table with `Req`; a table with `Criterion` and no rows (no finding); a `Req` column in another table (not read) | `spec_links::missing_req_column` |
| Cells | empty; blank; `A-1,A-2`; `A-1 , A-2`; `a-1`; `A-01`; `none, A-1`; ``` `A-1` ``` (good); ``` ``A-1`` ```; `None`; a trailing `, ` | `spec_links::bad_req_cells` |
| Ids | an unknown id; a Removed id; one known and one unknown in one cell; an id that is only a capability id | `spec_links::unknown_and_removed_ids` |
| None | no None line; a line with no date; a line naming `AC-10` for `AC-1`; a line with no reason; a None line under Spec, not Description; a good line | `spec_links::none_needs_a_decision` |
| Which ticket | a closed ticket with bad cells; an open ticket with no Spec yet; a second open ticket with bad cells | `spec_links::only_the_open_ticket` |
| Verified | no link; a link from an open ticket only; a link from a closed ticket whose test is missing; through `none`; a closed ticket link with its test present (no finding); `Mark: read` and `Mark: assumption` with no link (no finding) | `spec_links::verified_needs_a_test` |
| Mark links | `// Req: A-1` above `#[test]` and `fn t()`; with `///` docs and `#[ignore]` between; two marks; a mark in a unit test module of `src/`; a mark with two ids | `spec_links::mark_links_a_test` |
| Mark faults | `// Req:`; `// Req: a-1`; `// Req: none`; an unknown id; a Removed id; a blank line between; `let x = 1;` after; a `fn` with no `#[test]`; the last line of the file; `/* Req: A-1 */` (not a mark) | `spec_links::mark_faults` |
| Runner data | missing (a mark-only link gives the AC-7 finding); not TOML; no `definitions`; an unknown key; `files = ["/x"]`; `[check] runner = "junit"` reads `junit.toml` | `spec_links::runner_data` |
| Check | a bad Req cell committed and fixed only in the working tree: the line, exit 1, no test run; a valid tree and links: the summary line and the run as before | `check_spec::link_finding_fails_the_check` |
| Golden | a fault of each kind of AC-2 to AC-9 in the ticket, two test files and two capability files | `spec_links::findings_of_broken_links` |
| Init | a new project gets the file; an edited copy is kept on a second run | `init::test_marks_data` |
| Library | a table with Req and Test cells; a None line; a test file with two marks and a bad mark | `spec_links_read::reads_links` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| library-api | example | `spec_links_read::reads_links` |
| system | example | `spec_links::no_table_no_links`, `spec_links::missing_req_column`, `spec_links::bad_req_cells`, `spec_links::unknown_and_removed_ids`, `spec_links::none_needs_a_decision`, `spec_links::only_the_open_ticket`, `spec_links::verified_needs_a_test`, `spec_links::mark_links_a_test`, `spec_links::mark_faults`, `spec_links::runner_data`, `check_spec::link_finding_fails_the_check`, `init::test_marks_data` |
| system | golden | `spec_links::findings_of_broken_links` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| Req cell | `none` or Ids joined by `, ` | one id / not bounded | empty or blank: `empty Req cell` | each form of the Cells row: `bad Req cell` | exact text; one space after each comma | `spec_links::bad_req_cells` |
| None line | `- <YYYY-MM-DD>: … AC-<n> covers no requirement: <reason>` | one character of reason | no reason: not a None line | no date, another `AC-<n>`, outside Description | `AC-<n>` as a whole word | `spec_links::none_needs_a_decision` |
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
| tickets | a ticket folder whose `state.json` cannot be read | its criteria link nothing | not promised |
| os | a test file that is not UTF-8 | its marks are not read | not promised |
| os | a large repository (many listed files) | only files that `files` matches are read | not promised |

**Review Focus:** a mark inside a block comment or a raw string that looks like a line comment (read as a
mark; not promised); a test defined by a macro such as `proptest!` (no definition line: `mark stands above
no test`; not promised); a criteria table split in two by a blank line (two tables, each checked;
`spec_links::missing_req_column`); a `Req` header cell with backticks (not the header `Req`: missing
column; not promised).

**Author self-check.** Done on 2026-12-21: each promise item maps to criteria (1: AC-2 to AC-6; 2: AC-8,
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
- `crates/stapel-cli/src/spec_check.rs`: `judge` gets a `Links` input: the open ticket's path and text (or
  none), the texts of the closed tickets, the listed test files with their bytes, and the runner data; it
  adds the link findings of AC-2 to AC-9 to the tree findings before `spec_tree::lines`. A test named by a
  closed ticket is judged by a closure the caller passes (`exists` of `lint.rs`, at `HEAD` for the lint
  and at the checked commit for the check). `runner_data(root or commit)` reads
  `.stapel/config/test-marks/<runner>.toml` and gives the refusal `stapel: test marks: <path>: <reason>`.
- `crates/stapel-cli/src/lint.rs`: passes the open ticket of the run (none when it is closed), the closed
  tickets of `tickets::list`, the working-tree test files and `exists`; a bad runner data file is a refusal
  (exit 2) before any `spec:` line.
- `crates/stapel-cli/src/check.rs`: the same at the checked commit: tickets, `state.json` and test files
  read with `git show` and `git ls-tree`, the open ticket being the ticket of the check when it is open
  at that commit.
- `crates/stapel-cli/src/init.rs` and `crates/stapel-cli/assets/config/test-marks/cargo.toml` (new):
  `files = ["**/*.rs"]`, `comment = "//"`, `between = ["//", "#["]`, `attributes = ["#[test]"]`,
  `definitions = ["fn ", "pub fn ", "async fn "]`; written with `plan_create`.
- `crates/stapel-cli/assets/skill.md` and its installed copy `.claude/skills/stapel/SKILL.md`: rule 3 gets
  one sentence: with `[spec]`, the criteria table has a column `Req` (ids or `none` with a dated Decision
  line `AC-<n> covers no requirement: <reason>`), and a test no criterion names may carry a mark
  `// Req: <id>` above it.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `spec_links::no_table_no_links` |
| AC-2 | `spec_links::missing_req_column` |
| AC-3 | `spec_links::bad_req_cells` |
| AC-4 | `spec_links::unknown_and_removed_ids` |
| AC-5 | `spec_links::none_needs_a_decision` |
| AC-6 | `spec_links::only_the_open_ticket` |
| AC-7 | `spec_links::verified_needs_a_test` |
| AC-8 | `spec_links::mark_links_a_test` |
| AC-9 | `spec_links::mark_faults` |
| AC-10 | `spec_links::runner_data` |
| AC-11 | `check_spec::link_finding_fails_the_check` |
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
   `crates/stapel-cli/tests/spec_links.rs`; GREEN in `crates/stapel-cli/src/spec_check.rs` and
   `crates/stapel-cli/src/lint.rs`.
5. The runner data of init (AC-13; test `init::test_marks_data`): RED in `crates/stapel-cli/tests/init.rs`;
   GREEN in `crates/stapel-cli/src/init.rs` and `crates/stapel-cli/assets/config/test-marks/cargo.toml`
   (new), and the installed copy `.stapel/config/test-marks/cargo.toml` of this repository.
6. Marks (AC-8, AC-9, AC-10; tests `spec_links::mark_links_a_test`, `spec_links::mark_faults`,
   `spec_links::runner_data`): RED in `crates/stapel-cli/tests/spec_links.rs`; GREEN in
   `crates/stapel-cli/src/spec_check.rs`, `crates/stapel-cli/src/lint.rs` and
   `crates/stapel-core/src/spec_links.rs`.
7. The check (AC-11; test `check_spec::link_finding_fails_the_check`): RED in
   `crates/stapel-cli/tests/check_spec.rs`; GREEN in `crates/stapel-cli/src/check.rs`,
   `crates/stapel-cli/src/spec_check.rs`, `crates/stapel-cli/assets/skill.md` and
   `.claude/skills/stapel/SKILL.md`. After the GREEN, a coverage commit `step 7 coverage:` adds only the
   test function `spec_links::findings_of_broken_links` (AC-12) and its golden file `spec_links.txt`.

## Review

TODO

## Summary

TODO
