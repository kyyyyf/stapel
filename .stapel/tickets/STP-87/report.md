# Report STP-87

## Decisions

- 2026-12-31: Decision (agent): the rule is that of `ticket::scan` and `ticket::table_cells`, because the hashes of the confirmed sections and the Contract use it already.
- 2026-12-31: Decision (agent): one point of that rule changes: the closing `#` of a heading count only after a blank, as in CommonMark. Without this a requirement `C#` would lose its last character.
- 2026-12-31: Decision (agent): a line with one blank before `### Spec delta` is a heading, and it gets the fault `bad spec delta heading`. The Contract counts such a Delta today and the reader of the Delta does not see it.
- 2026-12-31: Decision (agent): an HTML comment that no line closes gives the finding `comment not closed` in a tree file. Without it the new rule would hide the rest of the file with no message.
- 2026-12-31: Decision (agent): each call of git keeps its error text, its streams and its variables. Some calls drop `GIT_DIR` and others do not; one behaviour here would be a change that nobody asked for.
- 2026-12-31: Assumption (agent): a changed output for a closed ticket is accepted when the table Changes explains it; the comparison before code review lists each one.
- 2026-12-31: Assumption (agent): a criterion of a step marked `Refactor:` names old tests that guard the behaviour, as STP-83 says.
- 2027-01-01: Decision (agent): they make no new Plan step: the findings are missing tests, comments, one lookup of the test binary, and git calls for a step that the check record leaves out. The tests go into coverage commits of steps 3, 10 and 11, where the brief has room, the lookup into step 1, the comments and the git calls into step 11, the rule for the check record into step 12.
- 2027-01-01: Decision (agent): no test counts the git calls for a step after the first 200; the record and the output of such a ticket are guarded by the old test, and the reviewer reads the code.
- 2027-01-01: Decision (agent): the criteria in the packs of `stapel review start` and `stapel depends` follow the one rule too. The build of step 6 found this reader, which the table Changes did not name; the decision of 2026-12-31 (one rule for all commands) covers it. It goes into step 7.

## Spec changes

```diff
- | AC-2 | WHEN `stapel brief` reads the criteria, the terms and the tables of the Test plan THE rows, the cells and the end of a table follow the Terms. | `brief::tables_by_the_one_rule`, `brief::prints_the_brief` |
- | AC-3 | WHEN `stapel brief` prints the Frame THE Frame starts and ends at a Heading; a `#` line in a Fence or a Comment does not end it. | `brief::frame_by_the_one_rule` |
- | AC-4 | WHEN `stapel lint` collects the tests that a ticket names THE tables and the bounds of the section Plan follow the Terms. | `lint::block_lines_name_no_test`, `lint::table_cells_by_one_rule` |
- | AC-5 | WHEN the Test plan, the table Kinds or a pyramid Decision is read THE section, the table and the Block lines follow the Terms; a table with no separator is no table. | `plan_kinds::kinds_by_the_one_rule`, `plan_kinds::kinds_table_missing` |
+ | AC-2 | WHEN `stapel brief` reads the criteria, the terms and the tables of the Test plan THE rows, the cells and the end of a table follow the Terms. | `brief::tables_by_the_one_rule`, `brief::first_table_of_the_test_plan`, `brief::open_block_hides_its_section`, `brief::prints_the_brief` |
+ | AC-3 | WHEN `stapel brief` prints the Frame THE Frame starts and ends at a Heading; a `#` line in a Fence or a Comment does not end it. Its places block is the one of `stapel places`. | `brief::frame_by_the_one_rule`, `brief::places_as_stapel_places` |
+ | AC-4 | WHEN `stapel lint` collects the tests that a ticket names THE tables and the bounds of the section Plan follow the Terms. | `lint::block_lines_name_no_test`, `lint::open_block_hides_its_section`, `lint::table_cells_by_one_rule` |
+ | AC-5 | WHEN the Test plan, the table Kinds or a pyramid Decision is read THE section, the table and the Block lines follow the Terms; a table with no separator is no table. | `plan_kinds::kinds_by_the_one_rule`, `plan_kinds::open_block_hides_its_section`, `plan_kinds::kinds_table_missing` |
- | AC-7 | WHEN `stapel next`, `stapel inbox` or a review looks for `### Frame` or its risk tags THE Heading of level 3 with the title `Frame` counts, as in the Contract. | `next::frame_by_the_one_rule` |
- | AC-20 | WHEN the Contract or the page reads the criteria THE row `\| AC-<n> \|` counts after at most three blanks; a line with more blanks is text. | `contract::indented_rows` |
+ | AC-7 | WHEN `stapel next`, `stapel inbox` or a review looks for `### Frame` or its risk tags THE Heading of level 3 with the title `Frame` counts, as in the Contract; a Heading ends the paragraph of the risk tags, `#tag` does not. | `next::frame_by_the_one_rule`, `review::criteria_by_the_one_rule`, `review::risk_tags_as_in_the_contract` |
+ | AC-20 | WHEN the Contract, the page or a pack reads the criteria THE row `\| AC-<n> \|` counts after at most three blanks; in a pack its cells follow the Terms, `\\|` stays. | `contract::indented_rows`, `review::criteria_by_the_one_rule` |
- | AC-11 | WHEN a requirement is read, hashed, replaced or removed THE tree check, the hash and the merge take the same lines. | `spec_delta_read::one_end_for_all`, `spec_delta_read::reads_and_merges` |
+ | AC-11 | WHEN a requirement is read, hashed, replaced or removed THE tree check, hash, merge and page take the same lines. | `spec_delta_read::one_end_for_all`, `spec_delta_read::reads_and_merges`, `spec_delta::page_of_a_removed_title` |
- | AC-18 | IF a source file breaks a rule of the table Layout THEN a test fails and prints the file, the line and the rule. | `source_layout::one_place_for_each_rule` |
+ | AC-18 | IF a source file breaks a rule of the table Layout THEN a test fails and prints the file, the line and the rule. | `source_layout::one_place_for_each_rule`, `source_layout::no_fence_read_by_bytes` |
- | AC-24 | IF a ticket has more than 200 steps THEN the check computes no key for the steps that the record leaves out; the output and the record stay as today. | `check::record_caps_long_lists` |
+ | AC-24 | IF a ticket has more than 200 steps THEN the check computes no key for the record of the steps that it leaves out (a cached step still looks up its key); the output and the record stay as today. | `check::record_caps_long_lists` |
- | `stapel places`: a marker in a Comment of several lines | a marker | no marker |
+ | `stapel places`, `stapel brief`: a marker in a Comment of several lines | a marker | no marker |
+ | the risk tags: their label | a line in a Block and a line below the next Heading count | as in the Contract |
+ | the criteria in the pack of a review and of `stapel depends` | the first column; each bar splits a cell, so the text ends at a bar in backticks; a row in a Fence or a Comment counts | the Terms |
+ | the risk tags: the end of their paragraph | each line with `#` in the first column | a Heading, as well as a blank line and a new label |
- | `stapel check` of a ticket with more than 200 steps | it asks git for the key of each step | only for the first 200; the output and the record are the same |
+ | `stapel check` of a ticket with more than 200 steps | it asks git for the key of each step for the record | only for the first 200; the output and the record are the same |
+ | `b'~'`, the byte of a backtick, and `"#"` as an item of a list | `crates/stapel-core/src/markdown.rs` | 1: the list in `crates/stapel-core/src/contract.rs` that cuts the rest of the Spec for the round id |
```

## Deferred findings

- D1-1 LOW inside: AC-20 says a criterion row is `| AC-<n> |` after at most three blanks, and the pack, the brief and the depends pack read it one way. The Contract collapses white space with `one_space` (contract.rs:213,223) and the page trims the line (page.rs:435,449). So a row led by a tab, or with two blanks inside, as in `\t| AC-1 | x |` or `| AC-1 | x |`, is a criterion of the Contract and the page. It is no criterion of `brief::criterion_row` (brief.rs:30-35, `strip_prefix("| AC-")` after `trim_start_matches(' ')`) nor of the review pack. The Contract and the page then list a row that the pack and the brief do not. `contract::indented_rows` tries only 3 and 4 blanks, so no test fails.
- D1-2 LOW outside: The Layout rules 3 and 4 match only literal calls, so Markdown reading outside markdown.rs passes `source_layout::one_place_for_each_rule`. Examples: `["- ", "* ", "|", "#"].iter().any(|p| start.starts_with(p))` in contract.rs:316 reads a bar and `#` through an array, and brief.rs:576 `strip_prefix("| AC-")` reads the row start with its own spacing rule. Item 1 promises one Markdown rule, and these lines read Markdown beside `markdown::table_cells` and `markdown::scan`. The test is green, so a reader of the tests would take the rule as closed. Not a break of AC-18 as written.
- X1-5 LOW inside: `git_calls::failure_texts` (an empty PATH and SPY_FAIL) lets only the first git call of each command fail. The error text, stream and exit code of each later moved call are not proved for AC-13 by it, for example the file list, the path of the hooks, the merge base and the changed paths. If one of these call sites lost its own text, the test would stay green. By reading, the texts are equal today.
- X1-7 LOW inside: The commands of the golden of `git_calls` do not reach some moved call sites: `git log` of the tokens, the pack of a merge round, `git show HEAD:` of the dialog, precise, upkeep, the hooks path of the guard and `seen.rs`. A wrong argument or folder there does not change the golden of AC-12. By reading, all of them keep their arguments, folder and streams.
- D2-1 LOW inside: AC-14 names `stapel suite` with its group, but no listed test proves the group kill at the suite start (suites.rs:418-436). `pyramid_time::time_limit` reaches `wait_or_kill` only through the pyramid. The existing limit case of `suites::run_faults` (suites.rs:688) uses `sleep 60` with no assertion on time or on survivors. If the suite call dropped the group kill, the child would live on. The test would only take 60 s and still pass.
- X2-3 LOW inside: A missed reader of a marker: crates/stapel-core/src/contract.rs:97 ends a part at `t.line.trim() == PLACES_BEGIN`. It does not use `is_marker`, so it also stops at a marker in a Fence, in a Comment of several lines, or after an indent. `stapel places` and the brief now say that such a line is no marker. Case: a Promise quotes the begin marker in a Fence; the text of the Promise after it is not in the Contract, so a change there is not seen. This is older than the ticket, but Changes does not name it.
- X2-6 LOW outside: A lone carriage return in ticket.md gives two line counts: `places_block::read` splits only at a line feed, while `markdown::scan`, and so the brief, also ends a line at a lone CR. Case: a Heading or a marker after a lone CR bounds the Frame for the brief and not for `stapel places`. It was the same before the ticket, and `Not promised` names a lone CR in the places block. `review_block::locate` refuses such a text; the places block could do the same.
- D3-1 LOW inside: AC-20 says the Contract, the page and the pack count a row `| AC-<n> |` after at most three blanks, by one rule. The readers disagree on a row led by a tab (`\t| AC-1 | x |`). `contract::criterion_row` (contract.rs:219-224) builds its text with `one_space`, which strips tabs, so the Contract counts the row. `page::logical_lines` (page.rs:435-449) uses `s.line.trim()`, so the page counts it. `brief::criterion_row` (brief.rs:30-35) and `review::criteria` (review.rs:11-22) strip only spaces, and `table_cells` (markdown.rs:37-42) also rejects a tab. So the brief, the review pack and the `depends` pack do not count it. In the Terms a blank is a space and a tab-led line is no Table line. No test has a tab before a row: `contract::indented_rows` and `review::criteria_by_the_one_rule` use spaces only.
- D3-2 LOW inside: The row of Changes for the lint Plan section changes its end from `## ` in the first column to the next Heading of level 2. The code does this (lint.rs:83-94). `lint::block_lines_name_no_test` tests only the start of the Plan: a `## Plan` in a Fence or a Comment, and `## Plan ##`. In every case the real Plan is the last section. No test has a `## X` line inside a Fence in the Plan, or an indented ` ## Next` after the Plan. A wrong end (the old first-column rule, or a Fence line that ends the section) keeps all tests green. Example: a Plan, then a fenced `## Fake` that holds `1. Fake (test x::gone)`, must keep the item of the Plan, and ` ## Next` must end it.
- X3-1 LOW inside: `git_calls::calls_match_the_golden` still depends on the shell, through `STAPEL_CARGO_LOCK_HELD`. The comment at crates/stapel-cli/tests/git_calls.rs:15-17 says the result is the same in an agent shell, in CI and in a plain terminal; step 18 says the tests do not depend on the shell. Neither `stapel()` nor `run()` sets or removes this variable. Without it `cargo::take` (crates/stapel-cli/src/cargo.rs:141-173) calls `worktree_path`, which starts `git rev-parse --show-toplevel`, and `branch_ticket_key`, which reads the branch through git. `check` (check/prepare.rs:471) and `suite` (suites.rs:391) both call `take`. The golden was made with the variable set: `check` has 106 calls and no `rev-parse --show-toplevel`; `suite` has 5 calls and only the one of `index::toplevel`. Failing case: plain `cargo test --test git_calls` in a terminal. The blocks `check` and `suite` get more calls, so the test fails with unchanged code; the run also takes the real slots under `~/.cache/stapel`. Under `stapel check`, `stapel suite` and `stapel cargo` the variable is set, so the test passes there. Repair: set `STAPEL_CARGO_LOCK_HELD` to a fixed value in `stapel()` of this test; the golden stays.
- X3-2 LOW inside: `git_calls::failure_texts` depends on the language of the shell. Line 196 of crates/stapel-cli/tests/golden/git_failures.txt (`export`, outside a repository) is a message of the real git: `fatal: not a git repository (or any of the parent directories): .git`. The test sets no `LC_ALL` or `LANG`, and `git.rs` sets none for the call. Failing case: a git with translations and a shell with, for example, `LANG=ru_RU.UTF-8` or `LANG=de_DE.UTF-8`. Git then prints the translated text and the test fails with unchanged code. `LANG` is in `ENV_ALLOW` (crates/stapel-core/src/runner.rs:264), so this case also reaches the suite of `stapel check`. Repair: set `LC_ALL=C` in `stapel()` of this test.
- X3-3 LOW inside: `review::frame_tags` (crates/stapel-core/src/review.rs:375-393) reads only the first label in each Frame, while `contract::part_texts` (contract.rs:86-109) finds each label in a Frame. Case: one `### Frame` with the line `**Risk tags:** none`, a blank line, and then the line `**Risk tags:** ` followed by `data` in backticks. The Contract holds both texts; `frame_tags` returns no tag, so the round gets one reviewer and not three. At the level `spec` the fact `risk tags stands twice` shows the fault; at the level `all` `broken_facts` returns before that check. The first-label rule is older than this ticket, but AC-7 and the comment of step 17 say `as in the Contract`, and `review::risk_tags_as_in_the_contract` has two Frames and no case with two labels in one Frame.
- RM-1 LOW outside: docs/PLAN.md line 375 still lists `stapel-mcp` in the crate order; STP-87 removes the crate (AC-19), so after the merge to main the plan names a crate that does not exist. The plan changes only on main, and F-10 already says so. It needs a one-line edit on main after the merge, not a change in the ticket.
- XM-1 LOW inside: The deferred finding X1-8 of STP-86, which this ticket takes as closed, names two open ways to the check record: `check_record::path_in` and `check_record::FILE`. The new Layout rule covers only `path_in`. `FILE` is still `pub` in crates/stapel-core/src/check_record.rs:14, and no file outside check_record.rs uses it. Failing case: a new reader in crates/*/src does `std::fs::read_to_string(dir.join(stapel_core::check_record::FILE))` and takes `v["result"]` from its own JSON. The line holds neither the text `runs.jsonl` nor `path_in(`, so `source_layout::shared_files_stay_small` and `source_layout::one_place_for_each_rule` both pass. Promise item 6 says that the test fails when a source file reads the check record by itself. The limits listed in Design do not name this way. No code does it today. Smallest repair: make `FILE` private.

## Changed old tests

old tests: 107 changed
  crates/stapel-cli/tests/answer_permit.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_cache.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_failing.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_guards.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_history.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_history_reason.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_junit.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_levels.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_node.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_project.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_queue.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_spec.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_target_change.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/check_times.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/close_agent.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/close_delta.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/close_report.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/closed_pipe.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/common/mod.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/contract.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/criteria_review.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/e2e_cargo.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/export.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/fixtures.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/guard_forms.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/guard_programs.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/history_speed.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/hook.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/hook_failures.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/hook_post.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/impact_query.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/import_graph.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/index_query.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/ledger_rules.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/lint.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/next_provisional.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/next_pyramid_review.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/ok_all.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/page.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/places.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/plan_kinds.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/process_rules.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/pyramid.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/pyramid_accept.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/pyramid_flags.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/pyramid_guard.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/pyramid_junit.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/pyramid_propose.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/pyramid_rules.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/pyramid_set.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/pyramid_target.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/pyramid_time.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::pack_lists_unnamed by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::all_or_none_named by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::no_list by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::name_forms by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::script_stem_names_nothing by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::unit_lines by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::unnamed_limit by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::lint_warns by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::lint_after_merge by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::lint_radius_unknown by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::lint_without_radius by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::unit_segment_next_to_name by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::unit_name_beside_test_file by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::pack_base_remote_branch by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::pack_base_fallback by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/radius_unnamed.rs::lint_stdout_unchanged by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/reach_query.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/records.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/refactor.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/refactor_suite.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/refs_query.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/review_block.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/review_radius.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/runner_names.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/safe_writes.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/seen_reviews.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/source_layout.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/spec_delta.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/spec_links.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/spec_pack.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/spec_tree.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/suites.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/tests_query.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/ticket_drift.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/token_records.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/tokens.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/triage.rs by f5c049f: helpers of old tests moved to tests/common; no test function or test name changed
  crates/stapel-cli/tests/lint.rs by c7f1338: RED
  crates/stapel-cli/tests/spec_tree.rs by 7c915ab: RED
  crates/stapel-core/tests/spec_delta_read.rs by 7c915ab: RED
  crates/stapel-cli/tests/runner_names.rs by 2bad4f6: the allowed lines of runner_names::only_runner_modules_name_junit that start cargo name child::command("cargo") now, since the start of cargo in cargo.rs and grammar.rs goes through stapel_core::child
  crates/stapel-cli/tests/cli.rs by c65de16: RED
  crates/stapel-cli/tests/cli.rs::no_empty_crates by c65de16: RED
  crates/stapel-cli/tests/cli.rs::stub_packages_are_empty by c65de16: RED
  crates/stapel-cli/tests/source_layout.rs by 45f08fe: source_layout.rs: the two allowed lines of runs.jsonl in guard.rs and worktree.rs become one line of machine_files.rs, because the list stands once
  crates/stapel-cli/tests/common/mod.rs by 328f18b: the run with the variables set now sets GIT_WORK_TREE too, except for the check; git_in fails on bytes that are no UTF-8
  crates/stapel-cli/tests/git_calls.rs by 328f18b: the run with the variables set now sets GIT_WORK_TREE too, except for the check; git_in fails on bytes that are no UTF-8
  crates/stapel-cli/tests/git_calls.rs::calls_match_the_golden by 328f18b: the run with the variables set now sets GIT_WORK_TREE too, except for the check; git_in fails on bytes that are no UTF-8
  crates/stapel-cli/tests/check_cache.rs::odd_records_for_next_and_close by 7f61887: the three test functions are made stricter; no assertion is dropped
  crates/stapel-cli/tests/source_layout.rs::one_place_for_each_rule by 7f61887: the three test functions are made stricter; no assertion is dropped
  crates/stapel-cli/tests/review.rs::risk_tags_as_in_the_contract by 249a2da: RED
  crates/stapel-cli/tests/git_calls.rs by 4d487cc: the golden of git_calls was made in an agent shell with GIT_EDITOR=true, so the test failed in CI and a plain terminal; the allowed line of the source test was a fragment and now is the whole line, as
  crates/stapel-cli/tests/source_layout.rs::no_fence_read_by_bytes by 4d487cc: the golden of git_calls was made in an agent shell with GIT_EDITOR=true, so the test failed in CI and a plain terminal; the allowed line of the source test was a fragment and now is the whole line, as
