# STP-87 — One Markdown reader, one git wrapper, one process wrapper, one list of machine files, shared test helpers

## Description

Source: `docs/PLAN.md`, phase 5, item 5.15d (ledger 2026-12-22, widened on 2026-12-31 and 2027-01-01). It comes after 5.15c (STP-86). The spec was
written while STP-86 waited for its build; STP-86 is closed and merged into this branch since 2027-01-01.

### Frame

**Problem.** Table rows, headings and fences have several readers, so
`stapel brief` cuts a cell at a `|` in backticks and `stapel lint` does not, and two readers can disagree on where a requirement ends. Each start of git builds its own command.

**Plan item:** 5.15d.

**Kind:** refactor

**Risk tags:** `guard` (the list of denied files, the reader of the Contract), `data` (the merge of a spec delta), `interface` (the brief, the lint).

**Non-goals.** One text for all git errors; another way to stop a process; a finding for a line of the spec delta that
no block takes (6.4a); a common rule for list items; test helpers with two copies.

**Promise (closed list).**

1. One Markdown rule. One module of `stapel-core` finds headings, code fences, HTML comments and tables in `ticket.md`, the spec delta and the spec tree.
   The behaviour changes only as the table Changes says.
2. One wrapper for git and one for child processes. Each start of a program goes through them, with the arguments, the folder, the
   variables, the streams and the error text of today.
3. One list of the seven machine files of a ticket folder, for the guard, the dirty tree and the import. Each keeps its other files and its rule for upper case.
4. Shared test helpers. A helper with three or more equal copies in `crates/stapel-cli/tests` stands once in `tests/common`.
5. Leftovers. The crate `stapel-mcp` and `steps::step_tests` are gone; the suite of a check reads each output of cargo once;
   the 13 deferred findings of STP-86 are closed.
6. A test keeps items 1 to 3 and 5 so: it fails when a source file starts a program, splits a table row, lists the machine files or reads the check record by itself.

**Not promised.** Markdown beyond this rule: setext headings, indented code, fences in a quote or a list item, a table with no separator line; other files with `#` or `|`
(TOML, shell commands); a lone carriage return in the places block.

**Prior art.** STP-73 (the Row rule and `ticket::scan`; its findings XRP-1, XRP-2, CRP-1 to CRP-3, CRN-1, CRN-4, XRN-5 are taken here), STP-71 (XR5-4, XR5-5),
STP-81 (the settings of git in `git_read.rs`), STP-85 (D4-1, X4-3, X1-5, R4-2), STP-86 (the test on the source, the comparison of two binaries; X1-8, X2-2 to X2-6, R1-3, R2-1 to R2-4, R4-1, XM-1).

**Size.** About 900 source lines change, 900 test lines go away, 700 test lines are new; 12 Plan steps, the limit. When a step must be added before
the code review, step 1 (the helpers) goes into a ticket of its own by a new decision of the person. Route: full, auto (risk tags).

<!-- stapel:places:begin -->
- places: 58 indexed, 0 unknown, 0 new, 0 not indexed
- place: crates/stapel-cli/src/cargo.rs
- place: crates/stapel-cli/src/check_run/cargo_pyramid.rs
- place: crates/stapel-cli/src/check_run/cargo.rs
- place: crates/stapel-cli/src/check_run/junit_pyramid.rs
- place: crates/stapel-cli/src/check.rs
- place: crates/stapel-cli/src/close.rs
- place: crates/stapel-cli/src/depends.rs
- place: crates/stapel-cli/src/export.rs
- place: crates/stapel-cli/src/grammar.rs
- place: crates/stapel-cli/src/index.rs
- place: crates/stapel-cli/src/init.rs
- place: crates/stapel-cli/src/lint.rs
- place: crates/stapel-cli/src/new.rs
- place: crates/stapel-cli/src/next.rs
- place: crates/stapel-cli/src/page.rs
- place: crates/stapel-cli/src/places_block.rs
- place: crates/stapel-cli/src/plan_kinds.rs
- place: crates/stapel-cli/src/precise.rs
- place: crates/stapel-cli/src/pyramid.rs
- place: crates/stapel-cli/src/review.rs
- place: crates/stapel-cli/src/spec_check.rs
- place: crates/stapel-cli/src/suites.rs
- place: crates/stapel-cli/src/tokens.rs
- place: crates/stapel-cli/src/upkeep.rs
- place: crates/stapel-core/src/brief.rs
- place: crates/stapel-core/src/child.rs
- place: crates/stapel-core/src/contract.rs
- place: crates/stapel-core/src/dialog.rs
- place: crates/stapel-core/src/git_read.rs
- place: crates/stapel-core/src/git.rs
- place: crates/stapel-core/src/grant.rs
- place: crates/stapel-core/src/guard.rs
- place: crates/stapel-core/src/identity.rs
- place: crates/stapel-core/src/inbox.rs
- place: crates/stapel-core/src/lib.rs
- place: crates/stapel-core/src/libtest.rs
- place: crates/stapel-core/src/machine_files.rs
- place: crates/stapel-core/src/markdown.rs
- place: crates/stapel-core/src/next.rs
- place: crates/stapel-core/src/page.rs
- place: crates/stapel-core/src/parallel.rs
- place: crates/stapel-core/src/review.rs
- place: crates/stapel-core/src/runner.rs
- place: crates/stapel-core/src/seen.rs
- place: crates/stapel-core/src/spec_delta.rs
- place: crates/stapel-core/src/spec_tree.rs
- place: crates/stapel-core/src/steps.rs
- place: crates/stapel-core/src/ticket.rs
- place: crates/stapel-core/src/tickets.rs
- place: crates/stapel-core/src/trust.rs
- place: crates/stapel-core/src/worktree.rs
- place: crates/stapel-lsp/src/lib.rs
- place: crates/stapel-cli/src/check/suite.rs
- place: crates/stapel-cli/src/check/steps.rs
- place: crates/stapel-cli/src/check/record.rs
- place: crates/stapel-cli/src/before.rs
- place: crates/stapel-cli/src/check_run/mod.rs
- place: crates/stapel-testkit/src/lib.rs
- radius: 49 dependent, 1 unit, 59 test, 72 system

```
unit crates/stapel-cli/src/table_props.rs
system crates/stapel-cli/tests/answer.rs
system crates/stapel-cli/tests/answer_permit.rs
system crates/stapel-cli/tests/attention.rs
system crates/stapel-cli/tests/brief.rs
system crates/stapel-cli/tests/brief_places.rs
system crates/stapel-cli/tests/build_permit.rs
system crates/stapel-cli/tests/cargo_lock.rs
test crates/stapel-cli/tests/check.rs
test crates/stapel-cli/tests/check_cache.rs
test crates/stapel-cli/tests/check_failing.rs
test crates/stapel-cli/tests/check_guards.rs
system crates/stapel-cli/tests/check_history.rs
system crates/stapel-cli/tests/check_history_reason.rs
system crates/stapel-cli/tests/check_junit.rs
system crates/stapel-cli/tests/check_levels.rs
system crates/stapel-cli/tests/check_node.rs
system crates/stapel-cli/tests/check_project.rs
test crates/stapel-cli/tests/check_queue.rs
system crates/stapel-cli/tests/check_spec.rs
test crates/stapel-cli/tests/check_target_change.rs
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
test crates/stapel-cli/tests/depends.rs
test crates/stapel-cli/tests/e2e_cargo.rs
system crates/stapel-cli/tests/export.rs
system crates/stapel-cli/tests/fixtures.rs
system crates/stapel-cli/tests/flow.rs
test crates/stapel-cli/tests/git_calls.rs
system crates/stapel-cli/tests/grammar_build.rs
```
- left out: 141 of 181 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-31: Decision (the person): the differences between the Markdown readers go away in this ticket: one rule for all commands now. `docs/PLAN.md` says so, and 6.4a is narrowed.
- 2026-12-31: Decision (the person): only the test helpers with three or more equal copies move.
- 2026-12-31: Decision (the person): a test on the source keeps the result.
- 2026-12-31: Decision (agent): the rule is that of `ticket::scan` and `ticket::table_cells`, because the hashes of the confirmed sections and the Contract use it already.
- 2026-12-31: Decision (agent): one point of that rule changes: the closing `#` of a heading count only after a blank, as in CommonMark. Without this a requirement `C#` would lose its last character.
- 2026-12-31: Decision (agent): a line with one blank before `### Spec delta` is a heading, and it gets the fault `bad spec delta heading`. The Contract counts such a Delta today and the reader of the Delta does not see it.
- 2026-12-31: Decision (agent): an HTML comment that no line closes gives the finding `comment not closed` in a tree file. Without it the new rule would hide the rest of the file with no message.
- 2026-12-31: Decision (agent): each call of git keeps its error text, its streams and its variables. Some calls drop `GIT_DIR` and others do not; one behaviour here would be a change that nobody asked for.
- 2026-12-31: Assumption (agent): a changed output for a closed ticket is accepted when the table Changes explains it; the comparison before code review lists each one.
- 2026-12-31: Assumption (agent): a criterion of a step marked `Refactor:` names old tests that guard the behaviour, as STP-83 says.
- 2027-01-01: Decision (the person): the 13 deferred findings of STP-86 go into this plan item (ledger 2027-01-01).
- 2027-01-01: Decision (agent): they make no new Plan step: the findings are missing tests, comments, one lookup of the test binary, and git calls for a step that the check record leaves out. The tests go into coverage commits of steps 3, 10 and 11, where the brief has room, the lookup into step 1, the comments and the git calls into step 11, the rule for the check record into step 12.
- 2027-01-01: Decision (agent): no test counts the git calls for a step after the first 200; the record and the output of such a ticket are guarded by the old test, and the reviewer reads the code.
- 2027-01-01: Decision (person): AC-24 stays without a test that counts the git calls (finding CR1); AC-7 names the end of the paragraph of the risk tags (finding CR2).
- 2027-01-01: Decision (agent): the criteria in the packs of `stapel review start` and `stapel depends` follow the one rule too. The build of step 6 found this reader, which the table Changes did not name; the decision of 2026-12-31 (one rule for all commands) covers it. It goes into step 7.

## Spec

Terms:

- **Block line**: a line that opens, closes or stands in a Fence or a Comment.
- **Heading**: a line that is no Block line, with at most three blanks, one to six `#`, a blank or a tab, and a title. Blanks and tabs around the title go away. Then a run of `#` at its end goes away when a blank or a tab stands before it. A title that is empty before this, as in `#` alone, makes no Heading; a title of only `#`, as in `## ##`, stays as it is.
- **Fence**: it opens with three or more backticks or tildes after at most three blanks; a line of backticks with another backtick after the run opens none. It closes with a run of the same character, at least as long, and only white space after it.
- **Comment**: it opens with `<!--` after at most three blanks and ends with the first line that holds `-->`.
- **Table**: consecutive lines that are no Block lines and start with `|` after at most three blanks; the second line is a separator. A `|` in backticks or after `\` splits no cell. A separator has only cells of `-` and `:`, each with a `-`.
- **Source test**: `crates/stapel-cli/tests/source_layout.rs`, which STP-86 makes.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a section of `ticket.md` is read THE headings, fences and comments follow the Terms: `## C#` has the title `C#`, `## Spec ##` the title `Spec`. | `markdown_read::closing_run`, `markdown_read::fences_and_comments`, `parse::fence_variants` |
| AC-2 | WHEN `stapel brief` reads the criteria, the terms and the tables of the Test plan THE rows, the cells and the end of a table follow the Terms. | `brief::tables_by_the_one_rule`, `brief::first_table_of_the_test_plan`, `brief::open_block_hides_its_section`, `brief::prints_the_brief` |
| AC-3 | WHEN `stapel brief` prints the Frame THE Frame starts and ends at a Heading; a `#` line in a Fence or a Comment does not end it. Its places block is the one of `stapel places`. | `brief::frame_by_the_one_rule`, `brief::places_as_stapel_places` |
| AC-4 | WHEN `stapel lint` collects the tests that a ticket names THE tables and the bounds of the section Plan follow the Terms. | `lint::block_lines_name_no_test`, `lint::open_block_hides_its_section`, `lint::table_cells_by_one_rule` |
| AC-5 | WHEN the Test plan, the table Kinds or a pyramid Decision is read THE section, the table and the Block lines follow the Terms; a table with no separator is no table. | `plan_kinds::kinds_by_the_one_rule`, `plan_kinds::open_block_hides_its_section`, `plan_kinds::kinds_table_missing` |
| AC-6 | WHEN `stapel places` or the lint looks for the Frame and the markers THE Frame has the bounds that `stapel brief` prints, and a marker in a Fence or in a Comment of several lines is no marker. | `places::frame_by_the_one_rule`, `places::fenced_markers` |
| AC-7 | WHEN `stapel next`, `stapel inbox` or a review looks for `### Frame` or its risk tags THE Heading of level 3 with the title `Frame` counts, as in the Contract; a Heading ends the paragraph of the risk tags, `#tag` does not. | `next::frame_by_the_one_rule`, `review::criteria_by_the_one_rule`, `review::risk_tags_as_in_the_contract` |
| AC-20 | WHEN the Contract, the page or a pack reads the criteria THE row `\| AC-<n> \|` counts after at most three blanks; in a pack its cells follow the Terms, `\\|` stays. | `contract::indented_rows`, `review::criteria_by_the_one_rule` |
| AC-8 | WHEN the lint reads a tree file THE headings, Fences and Comments follow the Terms; a line of a Comment is no text, no mark and no line of `## Removed`. | `spec_tree::lines_by_the_one_rule`, `spec_tree::closing_fence_with_trailing_blanks` |
| AC-9 | IF a Comment of a tree file is not closed THEN the lint prints `spec: <file>:<line>: comment not closed` with the line that opens it. | `spec_tree::comment_not_closed` |
| AC-10 | WHEN a spec delta is read THE Headings follow the Terms; IF a Heading of level 3 has the words `spec delta` in any case and its line is not exactly `### Spec delta` (white space at the end is allowed) THEN the fault is `bad spec delta heading: <line>`, as today. | `spec_delta_read::indented_headings`, `spec_delta::delta_placement` |
| AC-11 | WHEN a requirement is read, hashed, replaced or removed THE tree check, hash, merge and page take the same lines. | `spec_delta_read::one_end_for_all`, `spec_delta_read::reads_and_merges`, `spec_delta::page_of_a_removed_title` |
| AC-12 | WHEN a command calls git THE number, the order, the arguments, the folder, the `GIT_` variables and the process group of the calls stay as today. | `git_calls::calls_match_the_golden` |
| AC-13 | IF git is missing or fails THEN the text, the stream and the exit code of the command stay as today. | `git_calls::failure_texts` |
| AC-14 | WHEN a run reaches its time limit THE processes are stopped as today: a run of the check with all it started, a run of `stapel pyramid` and `stapel suite` with its group. | `check::time_limit_kills_nested_groups`, `check_project::time_limit_stops_a_command`, `pyramid_time::time_limit` |
| AC-15 | WHEN the suite of a check ends THE counts, the failing names and the slowest targets stay as today, also when a failing file was lost and a Message holds a nested run. | `check_failing::lost_file_with_a_nested_run`, `check_failing::nested_failures_in_the_suite` |
| AC-16 | WHEN the helpers have moved THE names of the tests are the same as before and the tests pass; `stapel check` compares the names for a ticket of this kind and fails on a lost test. | `refactor_suite::lost_test`, `check_cache::a_changed_key_runs_the_step`, `pyramid_guard::when_it_runs`, `check_history::prints_the_full_check_form` |
| AC-17 | WHEN an agent writes one of the seven machine files, or only such a file is changed, THE guard denies the write and the tree is not dirty, as today; the guard also denies a name in upper case, and the dirty tree does not know it. | `hook::machine_files_of_each_reader`, `hook::denies_machine_file_writes_even_with_build`, `check::machine_files_keep_a_check_current` |
| AC-18 | IF a source file breaks a rule of the table Layout THEN a test fails and prints the file, the line and the rule. | `source_layout::one_place_for_each_rule`, `source_layout::no_fence_read_by_bytes` |
| AC-19 | WHEN the members of the workspace are listed THE crate `stapel-mcp` is not there. | `cli::no_empty_crates`, `cli::workspace_has_seven_members` |
| AC-21 | WHEN a check has project commands, guards, the pyramid guard and a target point THE lines stand in this order; WHEN it is refused after the check copy was made THE slot, the copy and the lock are freed in this order, as today. | `check_guards::order_of_the_last_parts`, `check_queue::late_refusal_frees_in_order` |
| AC-22 | WHEN a check record has two neighbour fields of the order of STP-86 THE order holds for each pair, and `stapel next` and `stapel close` refuse the odd records that `stapel status` refuses, as today. | `refactor_suite::record_order_of_rare_fields`, `check_cache::odd_records_for_next_and_close` |
| AC-23 | WHEN a command or a subcommand gets one argument too many, or a command that refuses by itself gets a wrong key or folder, THE text, the stream and the exit code stay as today. | `cli::wrong_calls_of_every_command` |
| AC-24 | IF a ticket has more than 200 steps THEN the check computes no key for the record of the steps that it leaves out (a cached step still looks up its key); the output and the record stay as today. | `check::record_caps_long_lists` |
| AC-25 | IF `main.rs` has code beside the dispatch in `fn main`, or a field beside the command in `struct Cli`, THEN a test fails and prints the line. | `source_layout::main_only_dispatches` |

**Changes.** Every change of behaviour of this ticket. What is not here stays byte by byte.

| Reader | Today | After |
|---|---|---|
| `stapel brief`: criteria, cases, Inputs, External states | a row starts in the first column; each bar splits a cell; a row in a Fence counts; the separator may have blanks between its `-` | the Table of the Terms |
| `stapel brief`: headings of the Test plan and the end of the terms | `#` or a bar in the first column, also in a Fence | a Heading; the first line that starts a row and is no Block line |
| `stapel brief`, `stapel places`: the Frame | a heading in a Fence or a Comment starts or ends it | it does not |
| `stapel brief`, the lint, Kinds: a Fence or a Comment of `ticket.md` that no line closes | it hides the later sections, as `ticket::scan` reads them; the rest of its own section is read | it hides the rest of its own section too; `stapel brief` then refuses a step whose criterion is not found, with the text of today |
| `stapel places`, `stapel brief`: a marker in a Comment of several lines | a marker | no marker |
| the risk tags: their label | a line in a Block and a line below the next Heading count | as in the Contract |
| the lint: tests in tables | a table in a Fence or a Comment names tests | it names none |
| the lint: the section Plan | only the line `## Plan`, also in a Fence; it ends at `## ` in the first column | the Heading of level 2 `Plan`, up to the next Heading of level 2 |
| the lint: the line number of a delta finding | from the first line that reads as the section title, also in a Fence | from the Heading |
| Kinds and the planned tests | the first column; each bar splits; a line with three backticks or tildes switches a Fence on or off; no separator needed | the Terms |
| the pyramid Decision | the same simple Fence rule | the Terms: a line in a longer Fence or in a Comment is no Decision |
| `stapel next`, `stapel inbox`, risk tags | exactly `### Frame` in the first column, also in a Fence | the Heading of level 3 `Frame` |
| the criterion rows of the Contract and of the page | any number of blanks before the row | at most three |
| the criteria in the pack of a review and of `stapel depends` | the first column; each bar splits a cell, so the text ends at a bar in backticks; a row in a Fence or a Comment counts | the Terms |
| the risk tags: the end of their paragraph | each line with `#` in the first column | a Heading, as well as a blank line and a new label |
| a tree file | a heading needs the first column and a blank; a line with backticks after the opening run opens a Fence; a Fence closes only with blanks or tabs after it; a Comment is text | the Terms; a Comment is skipped; a Comment not closed is a finding |
| the merge and the hash of a requirement | as a tree file, but `#` alone and a tab after `#` also make a heading | the Terms |
| the spec delta | a heading needs the first column; `#` alone is a heading | the Terms; `### Spec delta` with a blank before it is a fault |
| every reader that uses `ticket::scan` | `#` at the end of a title goes away also with no blank before it | it stays |
| `stapel check` of a ticket with more than 200 steps | it asks git for the key of each step for the record | only for the first 200; the output and the record are the same |

**Layout.** The Source test gets these rules. It reads the code of a line without its line comment; an allowed line is named with its file, its text and a
reason, and an allowed line that is gone fails the test, as in STP-86.

| Text in `crates/*/src` | Only in | Allowed lines |
|---|---|---|
| `Command::new(` with no letter, digit or `_` before it (`ProjectCommand::new(` of STP-86 is another type) | `crates/stapel-core/src/child.rs` | none |
| `"git"` as the program of a start | `crates/stapel-core/src/git.rs` | none |
| `split('\|')`, `starts_with('\|')`, `strip_prefix('\|')` | `crates/stapel-core/src/markdown.rs` | none |
| `b'~'`, the byte of a backtick, and `"#"` as an item of a list | `crates/stapel-core/src/markdown.rs` | 1: the list in `crates/stapel-core/src/contract.rs` that cuts the rest of the Spec for the round id |
| `starts_with(` or `strip_prefix(` with a text that begins with `#`, three backticks or three tildes | `crates/stapel-core/src/markdown.rs` | ten lines: two in `records.rs` (comments of TOML), four in `init.rs` (the mark `# stapel:` and a comment of a settings file), two in `junit.rs` (character references), one in `review_block.rs` (the text that it wrote itself), one in `crates/stapel-index/src/lib.rs` (a Rust attribute) |
| `"<!--"` or `"-->"` as a whole text | `crates/stapel-core/src/markdown.rs` | one line in `junit.rs` (a comment of XML) |
| `"report.md"` or `"merge-request.md"` in a list, that is, on a line that holds only this text and a comma | `crates/stapel-core/src/machine_files.rs` | none |
| `fn step_tests` | the runner modules | none |
| `reading_of_run(` | its definition and one call | none |
| `check_record::path_in(`, and `path_in(` in a file that imports it from `check_record` | `crates/stapel-core/src/check_record.rs` | one line in `crates/stapel-cli/src/check/record.rs` (it appends the record) |

### Guarantees

- **Promised:** item 1 by AC-1 to AC-11 and AC-20; item 2 by AC-12 to AC-14; item 3 by AC-17; item 4 by AC-16; item 5 by AC-15, AC-18, AC-19 and AC-21 to AC-25; item 6 by AC-18.
- **Not promised:** the Frame's list.
- **After the merge:** nothing to run in a project. A ticket with a bar in backticks can get another brief; a tree file can get the finding `comment not closed`.

## Test plan

New tests go into the files that hold the old ones, and into two new files: `crates/stapel-core/tests/markdown_read.rs` and `crates/stapel-cli/tests/git_calls.rs`.
The tests of the calls put a script `git` first on `PATH`; it writes its arguments, its folder, its `GIT_` variables and whether it is in the
process group of `stapel` to a file and then starts the real git.
Light tests through `stapel cargo` with `-j 4` and `--test-threads=4`: the targets that the criteria name. In steps 3 to 7 also `attention`, `brief_places`, `close_delta`,
`contract`, `criteria_review`, `inbox`, `lsp`, `ok_page`, `page`, `review`, `review_block`, `spec_links`, `spec_pack` and `check_spec`; in steps 8 to 10 also `cargo_lock`, `depends`, `export`,
`grammar_build`, `guard_programs`, `history_speed`, `hook_failures`, `init`, `init_local`, `new`, `new_branch`, `parallel`, `precise`, `pyramid_junit`, `runner_names`, `suites` and `trust`.
Step 1 runs each changed target. The full suite runs in `stapel check`. Before each GREEN and each commit `refactor:` also `ticket_drift` (the ticket lint) and `fixtures` (the private-data test).

Old tests that change, each with a line `history:`: `cli::workspace_has_seven_members` (the list of the members), `cli::no_empty_crates` (it stays and
names the crate `mcp` too), the old test function `stub_packages_are_empty` in `cli.rs` (it reads only the `lib.rs` of the crate `stapel-mcp` and goes away with it), and the allowed lines of `runner_names::only_runner_modules_name_junit` that start cargo. `source_layout::shared_files_stay_small` of STP-86 changes too: its allowed lines `"runs.jsonl",` of `guard.rs` and `worktree.rs` become one line of `machine_files.rs`. In step 1 the helpers leave their files, and no test function changes. The other old
tests that a criterion names are guards: they pass before and after and do not change, also `spec_delta::delta_placement`, which expects the fault for two blanks after `###`. New cases go only into the new tests. Another
old test that must change is a sign of a change that the table Changes does not name: the builder stops and reports it.

| Category | Cases | Tests |
|---|---|---|
| Headings | `## C#`; `## Spec ##`; `## ##`; `#` alone; a tab after `#`; seven `#`; three and four blanks | `markdown_read::closing_run` |
| Fences | each kind; a longer run; backticks after the opening run; U+00A0 after the closing run; a Fence in a Comment and a Comment in a Fence; CRLF; a lone CR; text after `-->` | `markdown_read::fences_and_comments`, `parse::fence_variants` |
| Brief tables | a bar in backticks and an escaped bar in the last cell; three and four blanks; a table in a Fence before the real one; a separator with blanks in a cell; no separator; a Comment that no line closes before the criteria (refused, exit 1 and the text of today) | `brief::tables_by_the_one_rule` |
| Brief, Test plan | a run of rows with no separator before the first Table | `brief::first_table_of_the_test_plan` |
| Brief, places | a Comment with three backticks, and one with a whole places block, before the real block: as `stapel places` | `brief::places_as_stapel_places` |
| Risk tags | the label in a Fence, in a Comment and below the next Heading; a second Frame with the label | `review::risk_tags_as_in_the_contract` |
| Page of a Delta | a removed requirement with `##` and with blanks at the end of its title: the line that the close writes | `spec_delta::page_of_a_removed_title` |
| Source, other forms | a Fence read by its bytes, a list of prefixes | `source_layout::no_fence_read_by_bytes` |
| Brief Frame | `# x` in a Fence and in a Comment; a Heading with two blanks; a Frame heading in a Fence before the real one | `brief::frame_by_the_one_rule` |
| Lint | a table and a line `## Plan` in a Fence and in a Comment; `## Plan ##`; a delta finding below a fenced `## Description` | `lint::block_lines_name_no_test` |
| Kinds | a bar in backticks; three blanks; a Fence of four backticks with a line of three; no separator; a Decision in a Comment | `plan_kinds::kinds_by_the_one_rule` |
| Open block | a Fence and a Comment that no line closes, before the criteria with the Plan in front of the Spec, before a table of tests, and before the table of the planned tests and Kinds: the row "that no line closes" of Changes | `brief::open_block_hides_its_section`, `lint::open_block_hides_its_section`, `plan_kinds::open_block_hides_its_section` |
| Places | the cases of the Brief Frame; a marker in a Comment of several lines; the second run changes nothing | `places::frame_by_the_one_rule` |
| Frame of the other readers | `### Frame` after one blank, with `###` at the end, in a Fence; `#### Frame`; the risk tags of each | `next::frame_by_the_one_rule` |
| Rows of the Contract | a changed criterion with three and with four blanks before its row: the criteria review and the page | `contract::indented_rows` |
| Criteria of a pack | a bar in backticks; 3 and 4 blanks; a fenced row; risk tags with `#tag` | `review::criteria_by_the_one_rule` |
| Tree | the row "a tree file"; a text or a mark only in a Comment | `spec_tree::lines_by_the_one_rule` |
| Tree, open Comment | in a requirement, after `## Out of scope`, in the last line; a Comment that opens in a Fence (no finding) | `spec_tree::comment_not_closed` |
| Delta | one blank before `### Spec delta`, before `### Decisions` after the Delta and before `#### ADDED`; `#` alone in a block; a tab after `####` | `spec_delta_read::indented_headings` |
| Merge | for each line that the old readers judged in two ways: the tree check, `requirement_text`, MODIFIED, REMOVED and ADDED after it | `spec_delta_read::one_end_for_all` |
| Git calls | `init`, `new`, `ok`, `status`, `next`, `brief`, `places`, `lint`, `depends`, `review start`, `export`, `check --list`, `check`, `suite`, `pyramid`, `q symbol`, `inbox`, `page`, `close`, with `GIT_DIR` and `GIT_INDEX_FILE` set and not set | `git_calls::calls_match_the_golden` |
| Git failures | git missing; git that exits 128 with two lines; a folder outside a repository; for each of these commands | `git_calls::failure_texts` |
| Processes | the nested group of a check; a project command; a slow run of the pyramid | `check::time_limit_kills_nested_groups`, `check_project::time_limit_stops_a_command`, `pyramid_time::time_limit` |
| Suite output | two failing files and a nested run in the first Message | `check_failing::lost_file_with_a_nested_run` |
| Source | this repository; made-up files: each rule broken once, the same text in a line comment (allowed), an allowed line, an allowed line that is gone | `source_layout::one_place_for_each_rule` |
| Machine files | each of the seven files, and `state.json` in upper case, for the guard, for the dirty tree of a check, for `stapel new` and for the file of an import; `spec-hashes.jsonl`, the ledger and another JSON file under `.stapel/` | `hook::machine_files_of_each_reader` |
| Order of a check | a project command, a guard, the pyramid guard and a target point in one check; a refusal after the copy was made: the copy is gone before the lock is free | `check_guards::order_of_the_last_parts`, `check_queue::late_refusal_frees_in_order` |
| Record order | `pyramid` beside `ticket_kind`; `history` beside `end`; `end` beside each `_truncated` field that a closed ticket can have; a refactor record under junit | `refactor_suite::record_order_of_rare_fields` |
| Odd records | each odd record of the old test, for `stapel next` and `stapel close` | `check_cache::odd_records_for_next_and_close` |
| Wrong calls | one argument too many for every command and subcommand, the list made from the help; a wrong key, a bare folder and a missing file for `ok`, `page`, `status`, `close` and the subcommands of `tokens` | `cli::wrong_calls_of_every_command` |
| Cut record | 250 steps, one with a long label | `check::record_caps_long_lists` |
| `main.rs` | this repository; made-up files: a statement before and after the dispatch, a second field of `Cli`, the same text in a line comment (allowed) | `source_layout::main_only_dispatches` |
| Workspace | the folder and the member are gone | `cli::no_empty_crates`, `cli::workspace_has_seven_members` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | golden | `git_calls::calls_match_the_golden`, `git_calls::failure_texts`, `brief::prints_the_brief`, `check_history::prints_the_full_check_form`, `cli::wrong_calls_of_every_command` |
| system | example | `brief::first_table_of_the_test_plan`, `brief::places_as_stapel_places`, `review::risk_tags_as_in_the_contract`, `spec_delta::page_of_a_removed_title`, `brief::open_block_hides_its_section`, `lint::open_block_hides_its_section`, `plan_kinds::open_block_hides_its_section`, `brief::tables_by_the_one_rule`, `brief::frame_by_the_one_rule`, `lint::block_lines_name_no_test`, `lint::table_cells_by_one_rule`, `plan_kinds::kinds_by_the_one_rule`, `plan_kinds::kinds_table_missing`, `places::frame_by_the_one_rule`, `places::fenced_markers`, `next::frame_by_the_one_rule`, `contract::indented_rows`, `review::criteria_by_the_one_rule`, `hook::machine_files_of_each_reader`, `refactor_suite::lost_test`, `spec_tree::lines_by_the_one_rule`, `spec_tree::closing_fence_with_trailing_blanks`, `spec_tree::comment_not_closed`, `spec_delta::delta_placement`, `check::time_limit_kills_nested_groups`, `check_project::time_limit_stops_a_command`, `pyramid_time::time_limit`, `check_failing::lost_file_with_a_nested_run`, `check_failing::nested_failures_in_the_suite`, `check_cache::a_changed_key_runs_the_step`, `pyramid_guard::when_it_runs`, `hook::denies_machine_file_writes_even_with_build`, `check::machine_files_keep_a_check_current`, `refactor::changed_old_test_needs_a_reason`, `precise::indexer_failures`, `check_guards::order_of_the_last_parts`, `check_queue::late_refusal_frees_in_order`, `refactor_suite::record_order_of_rare_fields`, `check_cache::odd_records_for_next_and_close`, `check::record_caps_long_lists` |
| library-api | example | `markdown_read::closing_run`, `markdown_read::fences_and_comments`, `parse::fence_variants`, `spec_delta_read::indented_headings`, `spec_delta_read::one_end_for_all`, `spec_delta_read::reads_and_merges`, `source_layout::one_place_for_each_rule`, `source_layout::no_fence_read_by_bytes`, `source_layout::main_only_dispatches`, `cli::no_empty_crates`, `cli::workspace_has_seven_members` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `ticket.md` | UTF-8 text | 0 / not bounded | no section, as today | not UTF-8: refused as today | lines; CRLF and a lone CR end a line | `markdown_read::fences_and_comments` |
| A table row | text of a line | one bar / not bounded | no cell | no separator: no Table | by the Terms | `brief::tables_by_the_one_rule` |
| A tree file | UTF-8 text with LF | 0 / not bounded | the findings of today | a carriage return or no UTF-8: refused as today | lines | `spec_tree::lines_by_the_one_rule` |
| The output of git | bytes | 0 / not bounded | as today for each call | as today for each call | bytes; each caller decodes as today | `git_calls::failure_texts` |
| A standard output of cargo | text | 0 / 16 MiB, as today | no test, as today | as today | Own lines | `check_failing::lost_file_with_a_nested_run` |
| A source line | Rust text | 0 / not bounded | clean | not UTF-8: the test fails | exact text outside line comments | `source_layout::one_place_for_each_rule` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | history shape; shallow clone; object format; submodules; commit messages with control bytes; renames | the arguments do not change | `git_calls::calls_match_the_golden` |
| git | detached HEAD; linked worktrees | as today | not promised |
| git | paths with spaces, newlines, glob characters or non-UTF-8 bytes | each caller decodes as today | not promised |
| git | dirty tree | a machine file does not make it dirty, as today | `check::machine_files_keep_a_check_current` |
| git | configuration and hooks | as today | not promised |
| git | `GIT_*` environment | the calls that drop `GIT_DIR`, `GIT_WORK_TREE` and `GIT_INDEX_FILE` today drop them, the others pass them on | `git_calls::calls_match_the_golden` |
| cargo | workspace members | one crate less; the lock file changes in the same commit | `cli::workspace_has_seven_members` |
| cargo | custom targets; `.cargo/config.toml`; environment; offline; build scripts | as today: the wrapper sets the same variables | not promised |
| cargo | output format of libtest: child output | read once for each run | `check_failing::lost_file_with_a_nested_run` |
| claude-code | the hook before a tool call | the guard denies the same files | `hook::denies_machine_file_writes_even_with_build` |
| claude-code | permission mode; transcripts; settings | not read by the changed code | not promised |
| scip-indexer | not found; exits non-zero; output on its streams | started through the wrapper, as today | `precise::indexer_failures` |
| scip-indexer | hangs; reads stdin; other states | as today | not promised |
| os | processes: signals, process groups, children that leave the group | git stays in the group of `stapel`, a run and the editor have their own, as today | `git_calls::calls_match_the_golden`, `check::time_limit_kills_nested_groups` |
| os | case-insensitive names; symlinks; permissions; clock; WSL | as today | not promised |

### Abuse

| Attempt of a careless agent | Outcome | Test |
|---|---|---|
| gives all calls of git one error text or drops `GIT_DIR` everywhere | the golden files differ | `git_calls::failure_texts` |
| starts git or cargo directly in a new command | the test names the file, the line and the rule | `source_layout::one_place_for_each_rule` |
| changes an old Markdown test so that a change passes that the table Changes does not name | the check asks for a reason, and the reviewer sees it | `refactor::changed_old_test_needs_a_reason` |
| hides a requirement or a mark in a Comment of the tree | the requirement has no text or its Comment is not closed: a finding | `spec_tree::lines_by_the_one_rule` |
| puts a second `### Frame` or a promise in a Fence | the readers of the Frame and the Contract see the same Frame | `next::frame_by_the_one_rule` |
| leaves a machine file out of the one list, or gives all readers one rule for upper case | the test of the seven files fails | `hook::machine_files_of_each_reader` |

**Review Focus:** a line that two readers judge in two ways (`spec_delta_read::one_end_for_all`); a Comment that swallows the rest of a file
(`spec_tree::comment_not_closed`); a bar in backticks in the last cell of a criterion (`brief::tables_by_the_one_rule`); a git call that loses its variables
(`git_calls::calls_match_the_golden`); a nested process that outlives the limit (`check::time_limit_kills_nested_groups`).

**Author self-check.** Done on 2026-12-31: each promise item maps to criteria in Guarantees, each criterion to a test in the Test plan, the Proof and the
Plan; each row of the table Changes was read in the code of `d050680a` (Design, Facts). Again after spec review round 1 (12 findings, all patched), and on 2027-01-01 after the merge of STP-86: the Layout rules were tried on the merged code.

## Design

### Facts

Read in the code at `d050680a`, before STP-86; the counts F-5, F-7 and F-8 were taken again after the merge of STP-86 (2027-01-01):

- F-1: the readers of tables are `ticket::table_cells` (the lint, the links), `brief::cells` with its own separator rule, and `plan_kinds::cells`. The readers of headings are
  `ticket::scan`, `spec_delta::heading_level`, `is_heading` of `spec_tree.rs`, and one equal `is_heading` in both `brief.rs` and `places_block.rs`. The readers of fences
  are `ticket::scan`, `spec_tree::Fence`, the simple switch of `plan_kinds.rs` (twice), and one equal rule in both `brief.rs` and `places_block.rs`.
- F-2: `inbox.rs`, `next.rs` and `review.rs` of `stapel-core` compare a line with `### Frame` as text; `lint.rs` searches `## Plan` as text.
- F-3: XR5-4 and XR5-5 of STP-71 are done since STP-73: the None lines use `ticket::scan`, the lint uses `table_cells`.
- F-4: in the tickets of this repository 28 table rows hold a bar in backticks and 19 an escaped bar; three closed tickets have table lines with blanks before them;
  no table and no heading stands in a fence. There is no spec tree here yet (6.2), so no confirmed requirement changes its hash.
- F-5: 44 starts of git stand in 26 files, and 16 starts of other programs in 11 files of `stapel-cli`, `stapel-core` and `stapel-lsp`. `depends.rs` and `parallel.rs` drop three `GIT_` variables; `review.rs` and `export.rs` set
  `GIT_INDEX_FILE`; `page.rs` lets git write to the terminal; three readers keep a `git cat-file --batch` open.
- F-6: two loops wait for a child: `runner.rs` stops the whole tree of processes and looks each 50 ms, `wait_or_kill` of `pyramid.rs` stops only the group and looks each 20 ms.
- F-7: equal lists of the seven machine files stand in `guard.rs` and `worktree.rs`; `records.rs` reads the second one. Around the list each reader has its own rule: the guard adds `stapel.toml`, the ledger,
  `spec-hashes.jsonl` and `.claude/settings.json` and ignores case; `worktree.rs` adds the ledger and compares exactly; `records.rs` adds the ledger and ignores case; `new.rs` also passes over each JSON file under `.stapel/`. These rules stay.
- F-8: counted by the text of the function: 71 groups of equal helpers, 25 of them with three or more copies (934 lines can go), all in `crates/stapel-cli/tests`. `write` has 43 equal copies.
- F-9: `reading_of_run` reads the output of one cargo run four times: for the failing names, for the slowest targets, for the counts and for the passing names.
- F-10: the workspace takes its members from `crates/*`, so removing the folder removes the member; `Cargo.lock` and `CLAUDE.md` name the crate too. `docs/PLAN.md` names it as well and changes only on `main`.

### The parts

**Markdown.** `crates/stapel-core/src/markdown.rs` (new) takes `scan`, `table_cells`, `is_table_line`, `is_table_separator` and `ends_open` from `ticket.rs`, which exports them again. Its core is a
state `Blocks` with one method that takes the next line and says whether it opens, closes or stands in a Fence or a Comment; `scan` uses it, and so do the readers that need byte offsets
(`places_block.rs`). `tables` gives the tables of scanned lines: the header, the rows and the line numbers; `is_row` and `row_run_end` serve the readers that go line by line, and `has_heading` the
readers that ask only for one Heading. `is_open` and `ends_open` say that no line closed a block.
Each reader still decides which level and which title it wants. `Fence` of `spec_tree.rs`, `heading_level`, the three `is_heading`, both `cells` and the fence switches go away. The merge compares
the title of a Heading and not the text of the line, so the tree check and the merge take the same lines.

**Git.** `crates/stapel-core/src/git.rs` (new) has a type `Git`: `Git::at(folder)` or `Git::here()`, then `args`, `env`, `without_git_variables` and `quiet`, then one of `output`, `status`
and `batch`; `command` gives the prepared start to a caller that sets its own streams or waits itself. It gives the raw result or the error of the start, and the caller writes its own text. `steps::git` and `steps::git_text` keep
their names and use it. No caller gets another argument, stream or variable.

**Child processes.** `crates/stapel-core/src/child.rs` (new) has the one start of a program, which stays in the group of `stapel` unless the caller asks for a group of its own, then `own_group`, `kill_group`, `kill_tree` and one waiting loop `wait_loop` with the pause and the way
to stop as parameters. `Git` uses it. `runner.rs` and `pyramid.rs` keep their functions and call it. The mark of the held cargo lock on a child is set by `cargo::mark_held`; `check/prepare.rs` still sets it on its own process.

**The rest.** `crates/stapel-core/src/machine_files.rs` (new) has only the list; `guard.rs`, `worktree.rs` and `records.rs` read it, each in its own rule (F-7), and `new.rs` does not change for it. The suite reads each output once and keeps the reading beside the standard error of the run, in place of a copy of
both streams; the failing names, the slowest targets, the counts and the passing names take the reading. The two comments of `libtest.rs` and of `reading_of_run` say what the two outputs of the doc tests proved.
The stage of the steps computes a key for the record only for a step that the record keeps; the search for a cached step still computes its key. The comments of `before.rs` and `check_run/mod.rs` name the files of the stages, and `Runner::of` says what a `pin` must not set. `grammar_library` of
`stapel-testkit` calls `test_binary_path`.

The Source test reads the text of one line. It does not see a program name or a prefix that stands in a variable, `split_once` or `find` with a bar, a renamed import, or a list of machine files on one line; a reviewer reads those.

Rejected: a crate for Markdown, because the rule is about 200 lines and no other project needs a part of CommonMark; one error text for git, because the texts are a part of the
interface; a test that forbids equal test helpers, because the person chose the test only for the source.

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `markdown_read::closing_run`, `markdown_read::fences_and_comments`, `parse::fence_variants` |
| AC-2 | `brief::tables_by_the_one_rule`, `brief::first_table_of_the_test_plan`, `brief::open_block_hides_its_section`, `brief::prints_the_brief` |
| AC-3 | `brief::frame_by_the_one_rule`, `brief::places_as_stapel_places` |
| AC-4 | `lint::block_lines_name_no_test`, `lint::open_block_hides_its_section`, `lint::table_cells_by_one_rule` |
| AC-5 | `plan_kinds::kinds_by_the_one_rule`, `plan_kinds::open_block_hides_its_section`, `plan_kinds::kinds_table_missing` |
| AC-6 | `places::frame_by_the_one_rule`, `places::fenced_markers` |
| AC-7 | `next::frame_by_the_one_rule`, `review::criteria_by_the_one_rule`, `review::risk_tags_as_in_the_contract` |
| AC-8 | `spec_tree::lines_by_the_one_rule`, `spec_tree::closing_fence_with_trailing_blanks` |
| AC-20 | `contract::indented_rows`, `review::criteria_by_the_one_rule` |
| AC-9 | `spec_tree::comment_not_closed` |
| AC-10 | `spec_delta_read::indented_headings`, `spec_delta::delta_placement` |
| AC-11 | `spec_delta_read::one_end_for_all`, `spec_delta_read::reads_and_merges`, `spec_delta::page_of_a_removed_title` |
| AC-12 | `git_calls::calls_match_the_golden` |
| AC-13 | `git_calls::failure_texts` |
| AC-14 | `check::time_limit_kills_nested_groups`, `check_project::time_limit_stops_a_command`, `pyramid_time::time_limit` |
| AC-15 | `check_failing::lost_file_with_a_nested_run`, `check_failing::nested_failures_in_the_suite` |
| AC-16 | `refactor_suite::lost_test`, `check_cache::a_changed_key_runs_the_step`, `pyramid_guard::when_it_runs`, `check_history::prints_the_full_check_form` |
| AC-17 | `hook::machine_files_of_each_reader`, `hook::denies_machine_file_writes_even_with_build`, `check::machine_files_keep_a_check_current` |
| AC-18 | `source_layout::one_place_for_each_rule`, `source_layout::no_fence_read_by_bytes` |
| AC-19 | `cli::no_empty_crates`, `cli::workspace_has_seven_members` |
| AC-21 | `check_guards::order_of_the_last_parts`, `check_queue::late_refusal_frees_in_order` |
| AC-22 | `refactor_suite::record_order_of_rare_fields`, `check_cache::odd_records_for_next_and_close` |
| AC-23 | `cli::wrong_calls_of_every_command` |
| AC-24 | `check::record_caps_long_lists` |
| AC-25 | `source_layout::main_only_dispatches` |

Before code review the orchestrator compares the binary of the base with the one of the branch, as in STP-85 and STP-86: `stapel lint` and `stapel status` for every ticket of this repository, `stapel brief` for every
step of every ticket, `stapel check --list` and `--history`, `stapel inbox`, and `stapel check` on a small cargo and a small junit repository. Every difference is listed in the Review with its row of the table Changes; a
difference with no row is a defect. It reads one output first, so that two equal errors prove nothing.

## Plan

Route: full (tags `guard`, `data`, `interface`), auto. STP-86 is closed and merged into this branch; the Facts, the files and the steps fit its code.

1. Refactor: the shared test helpers (AC-16; tests `refactor_suite::lost_test`, `check_cache::a_changed_key_runs_the_step`, `pyramid_guard::when_it_runs`, `check_history::prints_the_full_check_form`):
   `crates/stapel-cli/tests/common/mod.rs`, the test files of `crates/stapel-cli/tests` with a copy, and the one lookup in `crates/stapel-testkit/src/lib.rs`; with a line `history:`; no test function changes.
2. The missing guards (AC-12, AC-13, AC-15; tests `git_calls::calls_match_the_golden`, `git_calls::failure_texts`, `check_failing::lost_file_with_a_nested_run`): one commit
   `STP-87 step 2 coverage:` in `crates/stapel-cli/tests/git_calls.rs` and `crates/stapel-cli/tests/check_failing.rs`; only new tests and golden files, no code.
3. Refactor: the module of the Markdown rule (AC-1, AC-6, AC-22, AC-23; tests `parse::fence_variants`, `places::fenced_markers`, `refactor_suite::record_order_of_rare_fields`, `check_cache::odd_records_for_next_and_close`,
   `cli::wrong_calls_of_every_command`): first a commit `STP-87 step 3 coverage:` with the last three tests in `crates/stapel-cli/tests/refactor_suite.rs`, `crates/stapel-cli/tests/check_cache.rs` and `crates/stapel-cli/tests/cli.rs`; then `crates/stapel-core/src/markdown.rs`, `crates/stapel-core/src/ticket.rs` and
   `crates/stapel-core/src/lib.rs`; `scan` and the table functions move with no change, and no reader changes yet.
4. The brief by the one rule (AC-1, AC-2, AC-3; tests `markdown_read::closing_run`, `markdown_read::fences_and_comments`, `brief::tables_by_the_one_rule`, `brief::frame_by_the_one_rule`): RED in
   `crates/stapel-core/tests/markdown_read.rs` and `crates/stapel-cli/tests/brief.rs`; GREEN in `crates/stapel-core/src/markdown.rs` and `crates/stapel-core/src/brief.rs`.
5. The lint and the Kinds by the one rule (AC-4, AC-5; tests `lint::block_lines_name_no_test`, `plan_kinds::kinds_by_the_one_rule`): RED in `crates/stapel-cli/tests/lint.rs` and
   `crates/stapel-cli/tests/plan_kinds.rs`; GREEN in `crates/stapel-cli/src/lint.rs` and `crates/stapel-cli/src/plan_kinds.rs`.
6. The Frame and the rows by the one rule (AC-6, AC-7, AC-20; tests `places::frame_by_the_one_rule`, `next::frame_by_the_one_rule`, `contract::indented_rows`): RED in `crates/stapel-cli/tests/places.rs`, `crates/stapel-cli/tests/next.rs` and `crates/stapel-cli/tests/contract.rs`; GREEN in
   `crates/stapel-cli/src/places_block.rs`, `crates/stapel-core/src/next.rs`, `crates/stapel-core/src/inbox.rs`, `crates/stapel-core/src/review.rs`, `crates/stapel-core/src/contract.rs` and `crates/stapel-core/src/page.rs`.
7. The tree, the delta, the packs (AC-8 to AC-11, AC-20; tests `review::criteria_by_the_one_rule`, `spec_tree::lines_by_the_one_rule`, `spec_tree::comment_not_closed`, `spec_delta_read::indented_headings`, `spec_delta_read::one_end_for_all`): RED in
   `crates/stapel-cli/tests/spec_tree.rs`, `crates/stapel-cli/tests/review.rs` and `crates/stapel-core/tests/spec_delta_read.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs`, `crates/stapel-core/src/spec_delta.rs`, `crates/stapel-core/src/review.rs` and
   `crates/stapel-core/src/brief.rs` (without `cells`).
8. Refactor: the one start of a program and the wrapper for git in `stapel-core` (AC-12, AC-13, AC-14; tests `git_calls::calls_match_the_golden`, `git_calls::failure_texts`, `check::time_limit_kills_nested_groups`):
   `crates/stapel-core/src/child.rs`, `crates/stapel-core/src/git.rs`, `crates/stapel-core/src/lib.rs`, `crates/stapel-core/src/runner.rs`, `crates/stapel-core/src/steps.rs`, `crates/stapel-core/src/git_read.rs`,
   `crates/stapel-core/src/tickets.rs`, `crates/stapel-core/src/dialog.rs`, `crates/stapel-core/src/identity.rs`, `crates/stapel-core/src/parallel.rs`, `crates/stapel-core/src/guard.rs`,
   `crates/stapel-core/src/grant.rs`, `crates/stapel-core/src/seen.rs` and `crates/stapel-core/src/trust.rs`.
9. Refactor: git in `stapel-cli` (AC-12, AC-13; tests `git_calls::calls_match_the_golden`, `git_calls::failure_texts`): `crates/stapel-cli/src/page.rs`, `crates/stapel-cli/src/grammar.rs`,
   `crates/stapel-cli/src/depends.rs`, `crates/stapel-cli/src/export.rs`, `crates/stapel-cli/src/tokens.rs`, `crates/stapel-cli/src/cargo.rs`, `crates/stapel-cli/src/index.rs`, `crates/stapel-cli/src/close.rs`,
   `crates/stapel-cli/src/review.rs`, `crates/stapel-cli/src/spec_check.rs`, `crates/stapel-cli/src/new.rs`, `crates/stapel-cli/src/init.rs`, `crates/stapel-cli/src/precise.rs`, `crates/stapel-cli/src/suites.rs`,
   `crates/stapel-cli/src/upkeep.rs` and `crates/stapel-cli/src/next.rs`.
10. Refactor: the other child processes (AC-14, AC-25; tests `check::time_limit_kills_nested_groups`, `check_project::time_limit_stops_a_command`, `pyramid_time::time_limit`, `source_layout::main_only_dispatches`): first a commit
    `STP-87 step 10 coverage:` with the last test in `crates/stapel-cli/tests/source_layout.rs`; then `crates/stapel-cli/src/pyramid.rs`,
    `crates/stapel-cli/src/check_run/cargo_pyramid.rs`, `crates/stapel-cli/src/check_run/junit_pyramid.rs`, `crates/stapel-cli/src/suites.rs`, `crates/stapel-cli/src/cargo.rs`, `crates/stapel-cli/src/grammar.rs`,
    `crates/stapel-cli/src/new.rs`, `crates/stapel-cli/src/page.rs`, `crates/stapel-cli/src/precise.rs`, `crates/stapel-lsp/src/lib.rs` and, with a line `history:`, `crates/stapel-cli/tests/runner_names.rs`.
11. Refactor: one reading for each run (AC-15, AC-21, AC-24; tests `check_failing::lost_file_with_a_nested_run`, `check_failing::nested_failures_in_the_suite`, `check::record_caps_long_lists`, and the new
    `check_guards::order_of_the_last_parts`, `check_queue::late_refusal_frees_in_order`): first a commit
    `STP-87 step 11 coverage:` with the new tests in `crates/stapel-cli/tests/check_guards.rs` and `crates/stapel-cli/tests/check_queue.rs`; then `crates/stapel-cli/src/check/suite.rs` (from STP-86), `crates/stapel-cli/src/check.rs`, `crates/stapel-cli/src/check_run/cargo.rs`,
    `crates/stapel-cli/src/check/steps.rs`, `crates/stapel-cli/src/check/record.rs`, the comments of `crates/stapel-core/src/libtest.rs`, `crates/stapel-cli/src/before.rs` and `crates/stapel-cli/src/check_run/mod.rs`, and `crates/stapel-core/src/steps.rs` without `step_tests`.
12. The source keeps it so (AC-17, AC-18, AC-19; tests `hook::machine_files_of_each_reader`, `source_layout::one_place_for_each_rule`, `cli::no_empty_crates`, `cli::workspace_has_seven_members`): first a commit
    `STP-87 step 12 coverage:` with the test in `crates/stapel-cli/tests/hook.rs`; then RED in `crates/stapel-cli/tests/source_layout.rs` and
    `crates/stapel-cli/tests/cli.rs`; it fails, because the list of the machine files stands twice and the crate is there. GREEN, with a line `history:` for the allowed lines of `runs.jsonl` in `crates/stapel-cli/tests/source_layout.rs`, in `crates/stapel-core/src/machine_files.rs`, `crates/stapel-core/src/lib.rs`,
    `crates/stapel-core/src/guard.rs`, `crates/stapel-core/src/worktree.rs`, `crates/stapel-core/src/records.rs`, `Cargo.lock` and `CLAUDE.md`, and without the folder of the crate `stapel-mcp`. The closed tickets STP-1 and STP-39
    keep the name of the removed test without its module, so that the ticket lint does not look for it.

After step 12 the commits `STP-87 step 4 coverage:` and `STP-87 step 5 coverage:` add the three tests `open_block_hides_its_section` of `brief.rs`, `lint.rs` and `plan_kinds.rs`: the build of steps 4 and 5 had no case
in which the old and the new reader differ on a block that no line closes.

Fix steps of code review round 1:

13. The brief reads as the others (AC-2, AC-3, AC-18; tests `brief::first_table_of_the_test_plan`, `brief::places_as_stapel_places`, `source_layout::no_fence_read_by_bytes`; finding X1-1): RED in `crates/stapel-cli/tests/brief.rs`
    and `crates/stapel-cli/tests/source_layout.rs`; GREEN in `crates/stapel-core/src/brief.rs`: the Fence code of `block_ranges` goes away, and the Cases, Inputs and External states take the first Table.
14. Two readers of titles and labels (AC-7, AC-11; tests `review::risk_tags_as_in_the_contract`, `spec_delta::page_of_a_removed_title`; findings CS1, R1-1, X1-8): RED in `crates/stapel-cli/tests/review.rs` and
    `crates/stapel-cli/tests/spec_delta.rs`; GREEN in `crates/stapel-core/src/review.rs` and `crates/stapel-core/src/spec_delta.rs`.
15. Refactor: stricter helpers, no code of the product (AC-12; test `git_calls::calls_match_the_golden`): in `crates/stapel-cli/tests/git_calls.rs` and `crates/stapel-cli/tests/common/mod.rs`, with a line `history:`.
    `GIT_WORK_TREE` is set too, and `git_in` fails on bytes that are no UTF-8.
16. Refactor: stricter tests, no code of the product (AC-18, AC-22; tests `source_layout::one_place_for_each_rule`, `check_cache::odd_records_for_next_and_close`): in `crates/stapel-cli/tests/source_layout.rs`,
    `crates/stapel-cli/tests/check_cache.rs` and `crates/stapel-cli/tests/review.rs`, with a line `history:`. Bytes that are no UTF-8 reach the record file, an allowed line is named by its whole text, and the comment of the risk tag cases fits them.

Fix steps of code review round 2:

17. The label in a second Frame (AC-7; test `review::risk_tags_as_in_the_contract`; finding X2-2): RED in `crates/stapel-cli/tests/review.rs` adds the case to the test; GREEN in `crates/stapel-core/src/review.rs`: the label is found in each Frame, as the Contract does.
18. Refactor: tests that do not depend on the shell, no code of the product (AC-12, AC-18; tests `git_calls::calls_match_the_golden`, `source_layout::no_fence_read_by_bytes`): in `crates/stapel-cli/tests/git_calls.rs` and
    `crates/stapel-cli/tests/source_layout.rs`, with a line `history:`. The test sets `GIT_EDITOR` itself, and the allowed line of the second Source test is named by its whole text.

## Review

Comparison (2027-01-01), the binary of the base of the build against the one of step 12 (`45f08fe9`), before code review:

- For the 79 tickets of `main`, run in the main checkout: `stapel lint`, `stapel status`, `stapel brief` for each step, `stapel check --list` and `--history`: 1470 outputs, all equal byte by
  byte with their exit codes. Of them 14 briefs refuse the key and 110 outputs of `check` refuse a ticket with no steps to check: they prove little.
- In two scratch clones, with the closes and the confirmations taken out of `state.json`, so that no ticket refuses for them: `stapel page`, the written pages and `stapel review start --stage spec`
  with its packs for 78 tickets, `stapel inbox` and `stapel next`: equal. STP-1 has the old format and refuses.
- The pack of `stapel depends` for STP-88 against this ticket: one line differs, as the table Changes says: the text of AC-20 no longer ends at a bar in backticks. The pack of code review
  round 1 of this ticket is equal.
- An earlier comparison of `lint` and `page` in the worktree was worth nothing: each output was the same refusal. It was made again as the first two points say.
- After the fix steps 13 to 16 the first two comparisons were made again with the binary of step 16 (`7f61887e`): all outputs, pages and packs are equal again.
- Not compared: `stapel close`.

Found in the build, older than this ticket and not repaired, because the Contract keeps the calls of git: with `GIT_WORK_TREE` in the environment the calls in the check copy get it too, and `stapel check` gives a false
`no-red`. The binary of the base does the same. It may also run `git checkout --force` and `git clean -fdx` on the real work tree; that was not tried. It needs a ticket of its own. Round 2 read the code and says that the real tree can change.

The small cargo and junit repositories of the Proof section: the person ran the comparison of `stapel check` on 2027-01-01, old program against the program of step 18. For each repository 13 output files are the same and 0 differ; the runs hold a step that passes, one that is `not-green` and one that is `unverified`. Rounds 1 to 3 and the merge round are in the table below; the full check ran at level `head` with the suite before and after the ticket.


<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 0 | 8 | 4 | 0 | patch 12 |
| code-review | 1 | drift, external, reviewer | 0 | 5 | 9 | 0 | defer 4, patch 10 |
| code-review | 2 | drift, external, reviewer | 0 | 1 | 8 | 0 | defer 3, no-change 2, patch 4 |
| code-review | 3 | drift, external, reviewer | 0 | 0 | 6 | 0 | defer 5, no-change 1 |
| code-review | merge:075f8bd8 | drift, external, reviewer | 0 | 0 | 5 | 0 | defer 2, no-change 2, patch 1 |
| criteria-review | c-1f86d8995418 | external | 0 | 0 | 2 | 0 | no-change 2 |
| criteria-review | c-49e1f378ae36 | external | 0 | 0 | 2 | 0 | patch 2 |
| criteria-review | c-e3900e3640b6 | external | 0 | 2 | 3 | 0 | no-change 2, patch 3 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | 96220f8 | 2027-01-01T12:39:37Z | pass 5, refactor 6 |
| head | pass | 3f73502 | 2027-01-01T14:52:00Z | cached 4, pass 4, refactor 9 |
<!-- stapel:review:end -->

## Summary

Every command reads headings, fences, comments and tables of a ticket and of the spec tree by one rule, in `crates/stapel-core/src/markdown.rs`. All calls of git go through `git.rs`, all starts of
other programs through `child.rs`, and the seven machine files stand in one list. The test files share their helpers, and the empty crate `stapel-mcp` is gone. Tests fail when a source file
goes around one of these places in a form that they know; Design names the forms that they do not see. The thirteen deferred findings of STP-86 are closed.

What changes for a person is in the table Changes. In this repository only the text of criteria with a bar in backticks differs, in the packs for the reviewers of eleven tickets, this one included.

Full check: 2027 tests passed, 0 failed, no lost test; 1995 before the ticket.

For the person to decide, not part of this ticket:

- **A defect from before this ticket that can lose files.** With `GIT_WORK_TREE` in the environment, `stapel check` runs `git checkout --force` and `git clean -fdx` of its copy with that variable. By reading, they then work on the
  real tree: edits can be lost, and ignored files go away. Seen: a false `no-red`; the loss itself was not tried. It needs a ticket of its own, soon.
- D1-2 (outside the promise): the Source tests see only some text forms.
- X2-6 (outside the promise): a lone carriage return gives `stapel places` and the brief two line counts.
- RM-1: `docs/PLAN.md` names the removed crate `stapel-mcp` in one line; it changes on `main` after the merge.

Deferred, inside the promise, all LOW:

- D1-1, D3-1: a criterion row after a tab, or with two blanks before `AC`, counts for the Contract and the page, not for the brief and the packs. Older than this ticket.
- X2-3: the Contract ends a part at a places marker in a Fence. Older than this ticket.
- X3-3: of two labels of the risk tags in one Frame only the first is read. Older than this ticket; the Contract reports the second label.
- X1-5, X1-7, D2-1, D3-2: missing tests: a git failure after the first call, some call sites of git, the time limit of `stapel suite`, the end of the section Plan in the lint.
- X3-1, X3-2: `git_calls` fails in a bare test run in a terminal, and with a git that prints translated texts. Under `stapel` it passes.
- XM-1: `check_record::FILE` is still public, so a new reader could go past the rule on the check record. No code does; the smallest repair is to make it private.

Decisions of the agent: AC-24 speaks of the key for the record only; the crate name leaves two closed tickets (STP-1, STP-39) without the module before the name of the removed test; the run of `git_calls` with
`GIT_WORK_TREE` leaves out `check`, so that no golden file holds the defect above.

What did not go well:

- The first comparison of `lint` and `page` was made in the worktree, where each call refuses the key. 79 equal refusals were taken for a result until they were read.
- A Fence reader stayed in `brief.rs` after step 6, although Fact F-1 named it. Round 1 found it.
- The golden of `git_calls` was made in the shell of an agent and failed in every other one. Round 2 found it, before the full check.
- Step 15 first changed a golden file, which only a RED may do; its commit was made again.
- The Plan has 18 steps in place of 12. No round had a HIGH finding; six MEDIUM findings came in rounds 1 and 2.

