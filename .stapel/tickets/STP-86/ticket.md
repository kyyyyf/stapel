# STP-86 — The check by its stages, one check record, the config by its sections, each command in its module

## Description

Source: `docs/PLAN.md`, phase 5, item 5.15c (ledger 2026-12-22). It comes after 5.15b (STP-85) and before 5.15d. Lane C: this spec was
written while STP-85 waited for its build. The build waits for the close of STP-85, because both change `check.rs`, `config.rs` and `main.rs`.

### Frame

**Problem.** Parallel tickets meet in three files: of the last 31 tickets 14 changed `main.rs`, 13 `config.rs` and 11 `check.rs`
(counted for the plan on 2026-12-22). `check.rs` has 3638 lines, and one function of 800 lines holds every stage of the check. The check
record is made there field by field, and seven readers in five other places take it apart by field names of their own, so a changed field
breaks a reader with no compile error.

**Plan item:** 5.15c.

**Kind:** refactor

**Risk tags:** `guard` (the code that judges a ticket moves, and the record that permits a close), `data` (the record in `runs.jsonl`).

**Non-goals.** A new field, stage, key or command; a common rule for the readers that differ today; the split of other large files
(`guard.rs`, `index.rs`, `pyramid.rs`, `init.rs`); one wrapper for git or for child processes (5.15d); a change of the runner modules of STP-85
beyond their imports.

**Promise (closed list).**

1. The check by its stages. The preparation, the steps, the suite, the guards, the record, the history report and the log stand
   each in a file of its own under `crates/stapel-cli/src/check/`; `check.rs` holds the command and the order of the stages.
2. One check record. One type in `stapel-core` knows the field names of the record; the writer and every reader use it.
3. The config by its sections. Each section of `stapel.toml` has its type, defaults and checks in a file of its own under
   `crates/stapel-core/src/config/`; `config.rs` holds `Config` and the order of the checks.
4. Each command in its module. The arguments, the help text and the start of a command stand in the module of the command;
   `main.rs` has one line for it in the list of commands and one in the dispatch.
5. Unchanged behaviour. Every output, help text, exit code, refusal and its order, and record stays as it is, byte by byte except ids and times.
   Each reader keeps its rule for odd records.
6. A test keeps it so: it fails when one of the shared files takes back what left it.

**Not promised.** The same names and signatures inside the crates, except those that old tests call; the same text of a Rust panic; no
conflict at all between parallel tickets: a new command or section still adds a line to a shared list.

**Prior art.** STP-85 (the runner modules, the test on the source, the comparison with the old binary), STP-83 (the kind), STP-35 and
STP-45 (the fields of the record), STP-57 and STP-83 (the readers of `pyramid_only`), `crates/stapel-cli/src/review.rs` (it has the types of its own arguments
already).

**Size.** About 5000 source lines move, 400 are new, and 500 test lines are new; 12 Plan steps, the limit. When a step must be
added before the code review, steps 11 and 12 (the commands) go into a ticket of their own by a new decision of the person. Route: full, auto (risk tags).

<!-- stapel:places:begin -->
- places: 38 indexed, 0 unknown, 19 new, 0 not indexed
- new: crates/stapel-core/src/check_record.rs
- place: crates/stapel-core/src/lib.rs
- place: crates/stapel-core/src/config.rs
- new: crates/stapel-core/src/config/tickets.rs
- new: crates/stapel-core/src/config/models.rs
- new: crates/stapel-core/src/config/guard.rs
- new: crates/stapel-core/src/config/check.rs
- new: crates/stapel-core/src/config/guards.rs
- new: crates/stapel-core/src/config/pyramid.rs
- new: crates/stapel-core/src/config/process.rs
- new: crates/stapel-core/src/config/cargo.rs
- new: crates/stapel-core/src/config/spec.rs
- new: crates/stapel-core/src/config/tools.rs
- place: crates/stapel-core/src/checkstate.rs
- place: crates/stapel-core/src/records.rs
- place: crates/stapel-core/src/review_block.rs
- place: crates/stapel-cli/src/check.rs
- new: crates/stapel-cli/src/check/prepare.rs
- new: crates/stapel-cli/src/check/steps.rs
- new: crates/stapel-cli/src/check/suite.rs
- new: crates/stapel-cli/src/check/guards.rs
- new: crates/stapel-cli/src/check/record.rs
- new: crates/stapel-cli/src/check/history.rs
- new: crates/stapel-cli/src/check/log.rs
- place: crates/stapel-cli/src/check_run/mod.rs
- place: crates/stapel-cli/src/check_run/cargo.rs
- place: crates/stapel-cli/src/check_run/junit.rs
- place: crates/stapel-cli/src/before.rs
- place: crates/stapel-cli/src/main.rs
- place: crates/stapel-cli/src/fail.rs
- place: crates/stapel-cli/src/upkeep.rs
- place: crates/stapel-cli/src/next.rs
- place: crates/stapel-cli/src/hook.rs
- place: crates/stapel-cli/src/lint.rs
- place: crates/stapel-cli/src/tokens.rs
- place: crates/stapel-cli/src/findings.rs
- place: crates/stapel-cli/src/review.rs
- place: crates/stapel-cli/src/ledger.rs
- place: crates/stapel-cli/src/pyramid.rs
- place: crates/stapel-cli/src/index.rs
- place: crates/stapel-cli/src/grammar.rs
- place: crates/stapel-cli/src/init.rs
- place: crates/stapel-cli/src/new.rs
- place: crates/stapel-cli/src/ok.rs
- place: crates/stapel-cli/src/page.rs
- place: crates/stapel-cli/src/status.rs
- place: crates/stapel-cli/src/trust.rs
- place: crates/stapel-cli/src/inbox.rs
- place: crates/stapel-cli/src/brief.rs
- place: crates/stapel-cli/src/places.rs
- place: crates/stapel-cli/src/depends.rs
- place: crates/stapel-cli/src/export.rs
- place: crates/stapel-cli/src/close.rs
- place: crates/stapel-cli/src/cargo.rs
- place: crates/stapel-cli/src/suites.rs
- new: crates/stapel-cli/src/lsp.rs
- place: crates/stapel-cli/tests/runner_names.rs
- radius: 41 dependent, 1 unit, 17 test, 105 system

```
unit crates/stapel-cli/src/table_props.rs
system crates/stapel-cli/tests/answer.rs
system crates/stapel-cli/tests/answer_permit.rs
system crates/stapel-cli/tests/attention.rs
system crates/stapel-cli/tests/brief.rs
system crates/stapel-cli/tests/brief_places.rs
system crates/stapel-cli/tests/build_permit.rs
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
system crates/stapel-cli/tests/check_queue.rs
system crates/stapel-cli/tests/check_spec.rs
system crates/stapel-cli/tests/check_target_change.rs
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
system crates/stapel-cli/tests/depends.rs
system crates/stapel-cli/tests/e2e_cargo.rs
system crates/stapel-cli/tests/export.rs
system crates/stapel-cli/tests/flow.rs
system crates/stapel-cli/tests/grammar_build.rs
system crates/stapel-cli/tests/guard_forms.rs
system crates/stapel-cli/tests/guard_programs.rs
```
- left out: 124 of 164 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-30: Assumption (agent): 5.15c stays one ticket, as 5.15b by the decision of the person. It fits in 12 steps, the limit, and the
  commands (steps 11 and 12) are the part that can leave without harm to the rest.
- 2026-12-30: Decision (agent): the type of the record is in `stapel-core`, because five of its readers are there or are called from there.
- 2026-12-30: Decision (agent): the type covers the JSON object and gives its fields by methods. Rejected: a struct that serde reads,
  because a record with one odd field would then be lost as a whole, and today each reader looks at its own fields only.
- 2026-12-30: Decision (agent): the readers keep their different rules (table Readers). To make them one changes which check
  permits a close or gives a cached step, and that is a change of behaviour.
- 2026-12-30: Decision (agent): `check.rs` and `config.rs` stay where they are, beside a folder of the same name. Rejected: `mod.rs`, because
  git then shows a renamed file, and a parallel ticket that changes the old path meets a conflict in the whole file.
- 2026-12-30: Decision (agent): the arguments are types of clap in the modules. Rejected: a registry that modules fill at the start, because
  the compiler then does not see a command that is missing in the dispatch.
- 2026-12-30: Decision (agent): the type names of the config sections stay, because a TOML error prints them (`expected struct Check`).
- 2026-12-30: Decision (agent): the tests that guard the moves come in the two commits `coverage:` of steps 1 and 2, as in STP-85. They pass
  before the code, so they have no RED.
- 2026-12-30: Assumption (agent): a criterion of a step marked `Refactor:` names old tests that guard the behaviour, as STP-83 says.

## Spec

Terms:

- **Shared file**: `crates/stapel-cli/src/main.rs`, `crates/stapel-cli/src/check.rs` or `crates/stapel-core/src/config.rs`.
- **Stage file**: a file under `crates/stapel-cli/src/check/`.
- **Section file**: a file under `crates/stapel-core/src/config/`.
- **Check record**: a line of `runs.jsonl` whose field `kind` is `check`.
- **Strict line**: a line that the journal reader takes: UTF-8, below 64 KiB, a JSON object, with `v` equal to 1. A **legacy line** is the same
  without `v`.
- **Loose line**: a line that is JSON, whatever its `v` and its length. When one byte of the file is not UTF-8, the file has no Loose line.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel check` ends THE record that it appends has the fields, their order and their values of today, under both runners and for a refactor ticket, and it still fits one journal line. | `check_cache::record_text`, `check::record_fits_the_journal_line`, `refactor_suite::record_fields` |
| AC-2 | WHEN a command reads `runs.jsonl` THE record that it takes, and what it takes from it, follow the table Readers, as today. | `check_cache::odd_records`, `pyramid_accept::malformed_newest_record`, `check_times::last_pass_time`, `pyramid_flags::record_no_level`, `review_block::check_writes_the_block` |
| AC-3 | WHEN `stapel check --list`, `stapel check --history` or the hook after a commit reads the history THE lines and the exit code stay as today. | `check::list_matches_golden`, `check_history::prints_the_full_check_form`, `hook_post::advice_in_history_order` |
| AC-4 | IF `stapel check` has more than one reason to refuse THEN the reason that comes first in the list Refusals wins, with the stream and the exit code of today, and no record is written. | `check_levels::first_refusal_wins`, `check_queue::refusals_do_not_wait`, `check::refusal_appends_no_record` |
| AC-5 | WHEN the steps are judged THE lines, the times and the cached steps stay as today. | `check::report_matches_golden`, `check_cache::a_changed_key_runs_the_step`, `check_times::step_times` |
| AC-6 | WHEN the suite, the ticket suite or the before run runs THE lines, the counts, the lost tests and the one time limit stay as today. | `refactor_suite::lost_test`, `refactor_suite::one_limit_for_both_runs`, `suites::check_runs_ticket_suite`, `check_times::suite_build_and_run` |
| AC-7 | WHEN the project commands, the guards, the pyramid guard and the target point run THE order, the lines and the outcomes stay as today. | `check_project::runs_the_commands`, `check_guards::the_record_lists_the_guards`, `pyramid_guard::when_it_runs`, `check_target_change::undecided_fails` |
| AC-8 | WHEN a `stapel.toml` is read THE defaults, the starter text and the messages stay as today; IF two sections have a fault THEN the message names the one that comes first today. | `core::config::first_fault_of_two`, `core::config::starter_text`, `core::config::default_config_roundtrips`, `core::config::rejects_bad_sections` |
| AC-9 | WHEN a command is called with `--help`, with wrong arguments or as today THE text, the stream and the exit code stay as today, for every command and subcommand. | `cli::help_of_every_command`, `cli::wrong_calls` |
| AC-10 | IF a Shared file or another source file breaks a rule of the table Layout THEN a test fails and prints the file, the line and the rule. | `source_layout::shared_files_stay_small` |
| AC-11 | WHEN `stapel check` ends, also by a refusal after the check copy was made, THE check copy is gone, and the lock of the check and the cargo slot are free, as today. | `check_queue::late_refusal_frees_all` |

**Refusals.** In the order of today; all exit 2 with one line on standard error, except number 14:

1. `--level` with `--list` or `--history`; 2. an unknown `--level`; 3. a bad pyramid target; 4. a bad suite table; 5. a `stapel.toml` that does not
load; 6. commands that are not trusted; 7. a key of another branch; 8. an unknown key, or no key and not exactly one open ticket; 9. a legacy or
unreadable `state.json`; 10. a bad kind line; 11. a `HEAD` with no commit; 12. a shallow clone; 13. a base outside the history, then a closed ticket with no
commit of its key; 14. a finding in the spec tree: its lines on standard output, exit 1; 15. broken findings; 16. no `[check]`; 17. a dirty tree;
18. no step commits; 19. a check inside a check. Then the check waits for the lock. With the lock held: 20. a `TMPDIR` that is missing or inside the
repository; and with the check copy made: 21. no cargo, or one inside the
repository, then a target folder that cannot be emptied; 22. a cargo that gives no version; 23. a bad Node pin,
then another Node version, after the lines `ticket:` and `level:`.

A git error can also end the check between these places and after the lines of the steps (the history commits, the old tests, the Start commit). Each stays
in its place; no test makes them.

**Readers.** Each reads the Check records of one ticket folder; "newest" is the last fitting line of the file.

| Reader | Lines | Takes | No `level` | Unknown `level` |
|---|---|---|---|---|
| `stapel status`, `stapel next`, `stapel close` | Strict | the newest with a full commit id in `head` and the `result` `pass` or `fail` | `full` | `full` |
| the dialog and the command of `stapel pyramid accept` | Strict | the same record, never an older one; with no `id` it refuses | not `steps` | not `steps` |
| `stapel next`, when the check failed: accept or a new check | Strict | the same record; with no `id` the failure counts as not accepted | not `steps` | not `steps` |
| the block of the Review section | Strict and legacy | the newest of each level | `head` | no row |
| the cached step | Loose | the last with an `id`, the `ticket`, the `result` `pass` and the same `lock`, `toolchain` and `tool`, that has a step with the outcome `pass` or `cached` and the same `red`, `green` and `tests_hash`; it gives the `from` of a `cached` step, else the `id` | not read | not read |
| `last pass` in the line of the suite | Loose | the last with the `ticket`, the `result` `pass` and `times.suite_run` | not read | not read |
| the flags of `stapel suite` and the review point of `stapel next` | Loose | the newest with `pyramid.counts` and `pyramid.no_level` | not read | not read |

When the file cannot be read, `stapel pyramid accept` refuses with the error, the block of the Review section stays and a warning names the error,
and every other reader goes on as with no record.

**Wrong types.** What a reader does today with a field of another type than the writer gives:

| Reader | Field | Result |
|---|---|---|
| `stapel pyramid accept` and `stapel next` (the failure is the pyramid guard only) | `steps`, `project` or `guards` is there and is no list, or an entry has no `outcome` | not such a failure; a missing one is accepted |
| the same | `steps_truncated`, `project_truncated` or `guards_truncated` is there and is not `false`, also `null` | not such a failure |
| the same | `before` or `old_tests` is there and has another form; `lost` is there and is no empty list | not such a failure |
| `stapel status` (counts of the baseline) | a count that is negative or no whole number | that level is left out |
| the flags | a count that is negative; one that is no whole number | taken as it is; 0 |
| the flags | `no_level` that is no whole number | the record is passed over |
| every other field and reader | another type | as if the field were missing |

So a method of the record type that both rows use says whether a field is missing or wrong.

**Layout.** A rule reads the code of a line without its line comment. An allowed line is named in the test by its file and text, with a reason;
an allowed line that is gone fails the test too.

| File | Rule |
|---|---|
| `main.rs` | no `#[arg`; no `enum` or `struct` except `Cli` and `Command`; no `fn` except `main`; each command is one line in `Command` and one line in the dispatch |
| `config.rs` | no `struct` or `enum` except `Config`; no `const` except the two of the starter file; no `fn` except `parse`, `parse_at`, `validate`, `section`, `to_toml`, `default_toml` and `starter_toml` |
| `check.rs` | at most 600 lines |
| every file of `crates/*/src` except `check_record.rs` | the text `runs.jsonl` stands only in allowed lines: the two lists of machine files (`guard.rs`, `worktree.rs`) and the advice of `next.rs` in `stapel-core` |

### Guarantees

- **Promised:** item 1 by AC-3 to AC-7, AC-10 and AC-11; item 2 by AC-1, AC-2 and AC-10; item 3 by AC-8 and AC-10; item 4 by AC-9 and AC-10; item 5 by
  AC-1 to AC-9 and AC-11; item 6 by AC-10.
- **Not promised:** the Frame's list.
- **After the merge:** nothing to run in a project. Old records stay readable, and an older `stapel` reads the new ones.

## Test plan

New tests go into the files of `crates/stapel-cli/tests/` and `crates/stapel-core/tests/` that hold the old ones, and one new file
`crates/stapel-cli/tests/source_layout.rs`. The fixtures are temporary repositories with the fake cargo of `tests/common` or a fake
junit command; no real build starts.
Light tests through `stapel cargo` with `-j 4` and `--test-threads=4`: the targets that the criteria name. In steps 3 to 9 also `check_failing`,
`check_history_reason`, `check_junit`, `check_node`, `check_spec`, `close`, `close_agent`, `next`, `next_points`, `next_pyramid_review`, `refactor`,
`runner_names` and `trust`; in step 10 also `cli_config`, `init`, `init_local`, `runner_names`, `suites` and `trust`; in steps 11
and 12 also `closed_pipe`, `ok_all`, `records`, `token_records`, `tokens` and the target of each moved command. The full suite runs in
`stapel check`. Before each commit `refactor:` and the GREEN also `ticket_drift` (the ticket lint) and `fixtures` (the private-data test).

No old test changes, with one exception: `runner_names::only_runner_modules_name_junit` of STP-85 lists allowed lines by their file. A commit
that moves such a line changes its file name in that list and says so in a line `history:`; the text and the reason of the line stay. Step 3 also adds
one allowed line, because the record has a field with the name `cargo`, and its name now stands in `check_record.rs`. Another old test that
must change is a sign of changed behaviour: the builder stops and reports it. `table_props` stays a module of `main.rs` behind `#[cfg(test)]`,
because the ticket lint finds it there.

| Category | Cases | Tests |
|---|---|---|
| Record text | the whole line with ids, times and folders replaced: a pass and a fail under cargo, with cached steps, project commands, guards, a pyramid target and a `history:` line; a pass under junit; a closed ticket | `check_cache::record_text` |
| Record size | 70 steps with long reasons; the steps cut from the end | `check::record_fits_the_journal_line` |
| Refactor record | `before`, `lost`, `old_tests` in each case | `refactor_suite::record_fields` |
| Record order | the text of the record, not the parsed object: a refactor ticket with `ticket_kind`, `before`, `lost` and `old_tests`; a record with `project_truncated`, `guards_truncated`, `history_truncated` and `steps_truncated` | `refactor_suite::record_order` |
| Odd records | for each reader: no `v`; `v` 2; no `level`; an unknown `level`; a line of 64 KiB and more; a byte that is not UTF-8 in another line; an id of 64 digits in `head`; each row of the table Wrong types; a `runs.jsonl` that is a folder | `check_cache::odd_records` |
| Readers | a newest record with no `result` or `head`; a pass, a fail and a line of another ticket; counts with no `no_level`; the rows of the block | `pyramid_accept::malformed_newest_record`, `check_times::last_pass_time`, `pyramid_flags::record_no_level`, `review_block::check_writes_the_block` |
| History | the list, the history lines, the advice of the hook | `check::list_matches_golden`, `check_history::prints_the_full_check_form`, `hook_post::advice_in_history_order` |
| Refusals | each neighbouring pair of the list Refusals that one repository can have, from 1 to 18 and from 20 to 23, with the stream and the exit code; numbers 8 and 9 pair with the next one that is possible; 19 has its own old test, `check_queue::nested_check_is_refused` | `check_levels::first_refusal_wins`, `check_queue::refusals_do_not_wait`, `check::refusal_appends_no_record` |
| Release | a refusal 21 and a refusal 23, a pass and a fail: no check copy in `git worktree list` and in `TMPDIR`, and a next check takes the lock and the slot at once | `check_queue::late_refusal_frees_all` |
| Refusal pair | a closed ticket with no commit of its key, and a finding in the spec tree: the first one wins | `check_levels::closed_ticket_before_the_spec_tree` |
| Release order | at the moment when git removes the check copy, the lock of the check is still held and the cargo slot is free | `check_queue::copy_goes_before_the_lock` |
| Steps | the golden report; a cached step for each key field; the times | `check::report_matches_golden`, `check_cache::a_changed_key_runs_the_step`, `check_times::step_times` |
| Suite | lost tests; one limit for two runs; the ticket suite; build and run times | `refactor_suite::lost_test`, `refactor_suite::one_limit_for_both_runs`, `suites::check_runs_ticket_suite`, `check_times::suite_build_and_run` |
| Guards | commands, guards, the pyramid guard and the target point, with their records | `check_project::runs_the_commands`, `check_guards::the_record_lists_the_guards`, `pyramid_guard::when_it_runs`, `check_target_change::undecided_fails` |
| Config | each neighbouring pair of sections with a fault in both; a wrong type in each section with its whole message; the starter text for cargo and for no cargo | `core::config::first_fault_of_two`, `core::config::starter_text`, `core::config::default_config_roundtrips`, `core::config::rejects_bad_sections` |
| Help | `--help` of `stapel`, of each command and of each subcommand in one golden file | `cli::help_of_every_command` |
| Wrong calls | no command; an unknown one; for each command with a needed argument the call without it; one argument too many; `tokens KEY add`; `check --list --history`; `review start` with no round; `ledger add` with a note that starts with `-` | `cli::wrong_calls` |
| Layout | this repository; made-up files: each rule broken once, the same text in a line comment (allowed), an allowed line, a second such line, an allowed line that is gone, 600 and 601 lines | `source_layout::shared_files_stay_small` |
| Command lines | `main.rs` of this repository and made-up texts: a line of `Command` is `Name(module::Type),`, a line of the dispatch is `Command::Name(args) => module::function(args),`; inline fields, a tuple of a plain type, an arm with a block and a text with one of the two lists missing are problems | `source_layout::commands_have_one_form` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | golden | `check_cache::record_text`, `cli::help_of_every_command`, `cli::wrong_calls`, `check::list_matches_golden`, `check::report_matches_golden`, `check_history::prints_the_full_check_form` |
| system | example | `check_cache::odd_records`, `check_cache::a_changed_key_runs_the_step`, `check::record_fits_the_journal_line`, `check::refusal_appends_no_record`, `check::sha256_repositories_work`, `check_queue::nested_check_is_refused`, `refactor_suite::record_fields`, `refactor_suite::lost_test`, `refactor_suite::one_limit_for_both_runs`, `pyramid_accept::malformed_newest_record`, `check_times::last_pass_time`, `check_times::step_times`, `check_times::suite_build_and_run`, `pyramid_flags::record_no_level`, `review_block::check_writes_the_block`, `hook_post::advice_in_history_order`, `check_levels::first_refusal_wins`, `refactor::changed_old_test_needs_a_reason`, `check_queue::refusals_do_not_wait`, `check_queue::late_refusal_frees_all`, `check_queue::copy_goes_before_the_lock`, `check_levels::closed_ticket_before_the_spec_tree`, `refactor_suite::record_order`, `suites::check_runs_ticket_suite`, `check_project::runs_the_commands`, `check_guards::the_record_lists_the_guards`, `pyramid_guard::when_it_runs`, `check_target_change::undecided_fails` |
| library-api | example | `core::config::first_fault_of_two`, `core::config::starter_text`, `core::config::default_config_roundtrips`, `core::config::rejects_bad_sections`, `source_layout::shared_files_stay_small`, `source_layout::commands_have_one_form` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `runs.jsonl` | JSON lines | 0 / not bounded | no record, as today | by the table Readers | lines | `check_cache::odd_records` |
| A Check record | JSON object | — / 60 KiB written | — | by the table Wrong types | the order of the fields | `check_cache::record_text` |
| `level` of a record | word | — | by the table Readers | by the table Readers | exact, lower case | `check_cache::odd_records` |
| `stapel.toml` | TOML text | 0 / not bounded | refused as today | the message of today | exact | `core::config::first_fault_of_two` |
| Command line | words | 0 / not bounded | the help on standard error, exit 2, as today | the message of clap of today | exact | `cli::wrong_calls` |
| Source line | Rust text | 0 / not bounded | clean | not UTF-8: the test fails | exact text outside line comments | `source_layout::shared_files_stay_small` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | history shape: merges, rebased, squashed, amended | the calls of today move and do not change | `check_history::prints_the_full_check_form` |
| git | shallow clone | refused as today, number 12 | `check_levels::first_refusal_wins` |
| git | detached HEAD | with a key the check runs, as today | not promised |
| git | object format | a commit id of 40 or 64 digits in `head`, as today | `check_cache::odd_records`, `check::sha256_repositories_work` |
| git | linked worktrees; submodules; commit messages with control bytes; configuration and hooks | as today | not promised |
| git | paths with spaces, glob characters or non-UTF-8 bytes; renames | as today | not promised |
| git | dirty tree | refused as today, in its place in the order | `check_levels::first_refusal_wins` |
| cargo | several packages; custom targets; `.cargo/config.toml`; environment; `Cargo.lock` out of date; build scripts | the runs are in the runner modules of STP-85 and do not change | not promised |
| cargo | output format of libtest | the reader of STP-85 does not change | not promised |
| claude-code | tool call succeeded or failed: the hook after a commit | the lines of today | `hook_post::advice_in_history_order` |
| claude-code | permission mode; environment of hooks; transcripts; settings | not read by the moved code | not promised |
| scip-indexer | every dimension | not started | not promised |
| os | processes: a check that ends frees all it holds | as today | `check_queue::late_refusal_frees_all` |
| os | processes: a killed check; process groups | as today | not promised |
| os | case-insensitive names; symlinks; permissions; clock; WSL | as today | not promised |

### Abuse

| Attempt of a careless agent | Outcome | Test |
|---|---|---|
| repairs or tidies the old code in a commit `refactor:` | the golden texts and the comparison with the old binary show the difference (see Proof) | `check_cache::record_text` |
| gives all readers one rule | the row of the reader fails | `check_cache::odd_records` |
| changes the order of the refusals while it moves them | the pair fails | `check_levels::first_refusal_wins` |
| adds the next command with its arguments to `main.rs`, or the next stage to `check.rs` | the test names the file, the line and the rule | `source_layout::shared_files_stay_small`, `source_layout::commands_have_one_form` |
| changes a golden file so that a moved text passes | the golden files are test data of steps 1 and 2: a later change needs a `history:` line, and the reviewer sees it in the pack | `refactor::changed_old_test_needs_a_reason` |
| adds its line to the list of allowed lines | the list with its reasons is in the diff, and the reviewer reads it | `source_layout::shared_files_stay_small` |

**Review Focus:** a record that one reader takes and another does not (`check_cache::odd_records`); two refusals at once
(`check_levels::first_refusal_wins`); two bad sections at once (`core::config::first_fault_of_two`); the help text of a command with subcommands
(`cli::help_of_every_command`); the order in which the locks and the copy are freed (`check_queue::copy_goes_before_the_lock`).

**Author self-check.** Done on 2026-12-30: each promise item maps to criteria in Guarantees, each criterion to a test in the Test
plan, the Proof and the Plan. Again after spec review round 1 (15 findings, all patched). The layout of the commands was tried as a prototype (Design, F-5). Done again on 2026-12-31 against the code of STP-85 (main at `d050680a`): the order of
the refusals, the order of the fields, the readers and the order of the config checks are the same; F-1, the Test plan and steps 3 and 6 were changed.

## Design

### Facts

Read in the code at `dd9643f4` and compared with `d050680a` after the merge of STP-85; "tried" means a run on 2026-12-30 with Rust 1.100.1 and clap 4.6.10:

- F-1: `check.rs` had 3638 lines and has 2771 after STP-85. `run_turn` has about 700; `Runner` has the judgment of a step, the project commands, the guards,
  the pyramid guard and the state of the suite. The runs of cargo and junit are in `check_run/` behind the trait `CheckRun`; its method `record` writes the
  fields `runner`, `cargo`, `times`, `slot_wait` and `slowest` into the record, so step 3 changes that method in both runner modules.
- F-2: the record has these fields in this order: `v`, `kind`, `id`, `at`, `ticket`, `head`, `tool`; `runner` under junit, else `cargo`,
  `times`, `slot_wait`, `slowest`; `log`, `level`, `lock`, `toolchain`, `plan_hash`, `suite_exclude`, `result`, `steps`, `suite`,
  `project_truncated`, `project`, `guards_truncated`, `guards`, `pyramid`, `ticket_kind`, `before`, `lost`, `old_tests`, `target`, `history`,
  `history_truncated`, `end`, `steps_truncated`. `serde_json` keeps the order of insertion
  in the binary, because `stapel-cli` sets its feature `preserve_order`; a build of `stapel-core` alone sorts the fields, so the test of the order is in `stapel-cli`.
- F-3: the readers are `current_skipping` and `newest_record` in `checkstate.rs`, `pyramid_only` and `plan_accept` in `records.rs`, `run_rows` in
  `review_block.rs`, `counts_of_ticket` in `upkeep.rs`, `cached_from` and `last_pass_suite_run` in `check.rs`, and the test for an open
  pyramid failure in `next.rs` of `stapel-cli`. A record with no `level` is `full` for the first and `head` for the block.
- F-4, counted at `dd9643f4`: this repository has 592 Check records in its closed and open tickets. Of them 294 have no `level`, `lock`, `toolchain` and `plan_hash`, and
  6 have no `cargo`. So old forms are real inputs of the readers.
- F-5, tried: a program with six commands of the forms used here (hidden options, a list of arguments, no arguments, optional subcommands beside
  an argument, raw trailing arguments, needed subcommands), once with all arguments in one `enum` and once with a type `Args` in a module for each command.
  For 33 command lines, 20 of them help or errors, the outputs and exit codes are equal byte by byte. The help text comes from the comment of the type `Args`.
- F-6: `Config::validate` checks in this order: `editor`, `precise`, `ci`, `cargo`, `spec`, `review`, `process`, `guards`, `worktree`, `tickets`,
  `sections`, `build`, `roles`, `check`. `guard.always_writable` comes before all of them, and `[check] cargo` against the disk after them.
- F-7: the locals of `run_turn` are freed in the reverse order of their making: the cargo slot, the check copy, the lock of the check. The fields of a
  struct are freed in the order of their declaration, so a struct for the preparation must declare them in this order.
- F-8: the tests that scan the source (`closed_pipe`, `ticket_drift`, `fixtures`) go into subfolders. Only the search for test modules in
  `ticket_drift` reads `main.rs` and `lib.rs` alone.

### The parts, as built

**The stages.** `run_turn` is a short list of calls. Each stage gives back a value or an exit code; no stage calls the next one.
The lines of the history commits and of the old tests come after the steps and before the before run, so `steps.rs` prints them, with their refusals.

| File in `crates/stapel-cli/src/check/` | Holds | Gives |
|---|---|---|
| `prepare.rs` | the refusals in their order, the lock and its wait, the copy, the program and its version, the slot, the Node pin, the level | `Prepared`, or an exit code |
| `steps.rs` | the judgment of each step, the cached step, the lines and times of a step, then the lines of the history commits and the old tests | the outcomes and their record parts |
| `suite.rs` | the exclusions, the before run, the ticket suite, the suite, the lost tests, the lines of the suite | the result and its record parts |
| `guards.rs` | the project commands, `guard_reach`, the guards, the pyramid guard, the target point | the outcomes and their record parts |
| `history.rs` | `--list`, `--history`, `history_report`, `hook_faults` | lines and an exit code |
| `log.rs` | `CheckLog` and the progress lines | — |
| `record.rs` | takes the parts of all stages, builds the Check record, cuts it, appends it, writes the Review block | whether it was written |

`check.rs` exports the names again that `lint.rs`, `next.rs`, `review.rs`, `init.rs`, `hook.rs` and `before.rs` use (`pub(crate) use`), so these files and the other stages
do not change when a function moves.

`check.rs` keeps `Args`, `run`, the order of the stages and the small helpers that several stages use (`short`, `printable`, `cut_chars`, the hashes of the lock file and
of the Plan, the lines of a step); it has 435 lines. `before.rs` stays: it is said about the before run and starts nothing. The state that the runs share (the deadline, the copy, the log, the time of the last progress line) is the struct `Runner` in
`check.rs`; the runner modules of `check_run/` get it as they get it after STP-85.

**The record.** `crates/stapel-core/src/check_record.rs` (new) has the type `CheckRecord` over the JSON object, the name of the file and the
three ways to read it: strict, strict with legacy lines, loose; `newest_well_formed` gives the newest strict record with a full `head` and a known `result`. Where a rule must tell
a missing field from a wrong one, the method gives a `Field`: absent, wrong or a value. The writer calls `CheckRecord::new` with the needed fields and one method for each other
part, in the order of F-2. The nested parts (a step, the suite, a command, a guard, the pyramid, the before run, the old tests) have types there too; the stages, `before.rs` and the pyramid
guard in `pyramid.rs` give these types and write no field name. Step 3 makes them all, so a stage that moves later changes nothing in `record.rs`. A reader gets the record by one of the three ways and asks by methods such as `result`, `head`, `level`, `steps`, `suite_outcome`,
`pyramid_counts`; `level` gives nothing when the field is missing, so that each reader fills in its own word. `pyramid_only` is a method; its rules stay.
The name of the field `cargo` stands here too, so `runner_names` of STP-85 has one more allowed line; the value still comes from the runner module.
`render` in `review_block.rs` keeps its signature, which old tests call.

**The config.** `config.rs` keeps `Config`, `parse`, `parse_at`, `to_toml`, `default_toml`, `starter_toml` and the list of checks in the order of F-6, one call for each section. The
Section files are `tickets.rs` (`[tickets]`, `[[sections]]`, `[build]`), `models.rs` (`[models]`, `[roles]`), `guard.rs` (`[guard]`), `check.rs` (`[check]`, the globs),
`guards.rs`, `pyramid.rs`, `process.rs` (`[process]`, `[worktree]`, `[repository]`, `[review]`), `cargo.rs`, `spec.rs` and `tools.rs` (`[ci]`, `[editor]`, `[precise]`). Each has its
types, defaults, checks and its part of the starter text; the template `stapel.toml` and the order of the parts stay in `config.rs`. `config.rs` exports the names again, so `stapel_core::config::Check` and the others stay valid.
The rules of `[check]` that belong to one runner are in the runner modules after STP-85 and stay there.

**The commands.** Each command module gets `pub struct Args` with `#[derive(clap::Args)]` and `pub fn command(args: Args) -> ExitCode`; the comment of `Args`
is the help text. A command with subcommands has its `enum` there too. `index.rs` has the types of `index` and of `q`, `findings.rs` those of `findings`
and of `answer`. `suite`, which has no arguments type today, gets it in `suites.rs`; `lsp` gets the new file `lsp.rs`. The refusal of a foreign key (`branch_refusal`)
stays in `fail.rs`; `ok`, `page` and `close` call it from their modules. A plain error text goes through `fail::finish` with exit code 1, as the end of `main` does today.

Rejected: a macro that makes the command list, because it hides the list from the reader and from the index; one file for each reader of the record,
because the readers belong to their commands; a limit of lines for every source file, because it would ask for splits that no ticket needs.

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `check_cache::record_text`, `check::record_fits_the_journal_line`, `refactor_suite::record_fields` |
| AC-2 | `check_cache::odd_records`, `pyramid_accept::malformed_newest_record`, `check_times::last_pass_time`, `pyramid_flags::record_no_level`, `review_block::check_writes_the_block` |
| AC-3 | `check::list_matches_golden`, `check_history::prints_the_full_check_form`, `hook_post::advice_in_history_order` |
| AC-4 | `check_levels::first_refusal_wins`, `check_queue::refusals_do_not_wait`, `check::refusal_appends_no_record` |
| AC-5 | `check::report_matches_golden`, `check_cache::a_changed_key_runs_the_step`, `check_times::step_times` |
| AC-6 | `refactor_suite::lost_test`, `refactor_suite::one_limit_for_both_runs`, `suites::check_runs_ticket_suite`, `check_times::suite_build_and_run` |
| AC-7 | `check_project::runs_the_commands`, `check_guards::the_record_lists_the_guards`, `pyramid_guard::when_it_runs`, `check_target_change::undecided_fails` |
| AC-8 | `core::config::first_fault_of_two`, `core::config::starter_text`, `core::config::default_config_roundtrips`, `core::config::rejects_bad_sections` |
| AC-9 | `cli::help_of_every_command`, `cli::wrong_calls` |
| AC-10 | `source_layout::shared_files_stay_small` |
| AC-11 | `check_queue::late_refusal_frees_all` |

Before code review the orchestrator compares the binary of the base with the one of the branch, as in STP-85: `stapel check --list` and `--history`, `stapel lint` and
`stapel status` for every ticket of this repository, `stapel inbox` and `stapel pyramid --list`; then `stapel check` at each level on a small cargo and a small junit
repository with a passing, a failing and an `unverified` step, and the appended records. The outputs must be equal byte by byte, except ids, times and
folders. It reads one output first, so that two equal errors prove nothing. Each binary also reads the records that the other one wrote. The
Review gives the number of the compared outputs.

## Plan

Route: full (tags `guard`, `data`), auto. The build starts after STP-85 is closed and merged into this branch; then the Facts, the files and the steps are compared with its code.

1. The missing guards of the check (AC-1, AC-2, AC-4; tests `check_cache::record_text`, `check_cache::odd_records`,
   `check_levels::first_refusal_wins`): one commit `STP-86 step 1 coverage:` in `crates/stapel-cli/tests/check_cache.rs` and
   `crates/stapel-cli/tests/check_levels.rs`; only new test functions and new golden files, no code.
2. The other missing guards (AC-8, AC-9, AC-11; tests `core::config::first_fault_of_two`, `core::config::starter_text`,
   `cli::help_of_every_command`, `cli::wrong_calls`, `check_queue::late_refusal_frees_all`): one commit `STP-86 step 2 coverage:` in
   `crates/stapel-core/tests/config.rs`, `crates/stapel-cli/tests/cli.rs` and `crates/stapel-cli/tests/check_queue.rs`; only new test functions and new golden files, no code.
3. Refactor: the type of the record and its writer (AC-1; tests `check_cache::record_text`, `check::record_fits_the_journal_line`,
   `refactor_suite::record_fields`): `crates/stapel-core/src/check_record.rs`, `crates/stapel-core/src/lib.rs`, `crates/stapel-cli/src/check/record.rs`,
   `crates/stapel-cli/src/check_run/mod.rs`, `crates/stapel-cli/src/check_run/cargo.rs`, `crates/stapel-cli/src/check_run/junit.rs`,
   `crates/stapel-cli/src/before.rs`, `crates/stapel-cli/src/pyramid.rs`, `crates/stapel-cli/src/check.rs` and, for the allowed line of the field `cargo` with a line `history:`,
   `crates/stapel-cli/tests/runner_names.rs`.
4. Refactor: the readers of the record (AC-2; tests `check_cache::odd_records`, `pyramid_accept::malformed_newest_record`, `check_times::last_pass_time`,
   `pyramid_flags::record_no_level`, `review_block::check_writes_the_block`): `crates/stapel-core/src/check_record.rs`,
   `crates/stapel-core/src/checkstate.rs`, `crates/stapel-core/src/records.rs`, `crates/stapel-core/src/review_block.rs`,
   `crates/stapel-cli/src/upkeep.rs`, `crates/stapel-cli/src/next.rs` and `crates/stapel-cli/src/check.rs`.
5. Refactor: the history report and the log (AC-3; tests `check::list_matches_golden`, `check_history::prints_the_full_check_form`,
   `hook_post::advice_in_history_order`): `crates/stapel-cli/src/check/history.rs`, `crates/stapel-cli/src/check/log.rs`, `crates/stapel-cli/src/check.rs`
   and the files under `check_run`.
6. Refactor: the preparation (AC-4, AC-11; tests `check_levels::first_refusal_wins`, `check_queue::refusals_do_not_wait`, `check_queue::late_refusal_frees_all`,
   `check::refusal_appends_no_record`): `crates/stapel-cli/src/check/prepare.rs` and `crates/stapel-cli/src/check.rs`.
7. Refactor: the steps (AC-5; tests `check::report_matches_golden`, `check_cache::a_changed_key_runs_the_step`, `check_times::step_times`):
   `crates/stapel-cli/src/check/steps.rs` and `crates/stapel-cli/src/check.rs`.
8. Refactor: the suite (AC-6; tests `refactor_suite::lost_test`, `refactor_suite::one_limit_for_both_runs`, `suites::check_runs_ticket_suite`,
   `check_times::suite_build_and_run`): `crates/stapel-cli/src/check/suite.rs`, `crates/stapel-cli/src/before.rs` and `crates/stapel-cli/src/check.rs`.
9. Refactor: the guards (AC-7; tests `check_project::runs_the_commands`, `check_guards::the_record_lists_the_guards`, `pyramid_guard::when_it_runs`,
   `check_target_change::undecided_fails`): `crates/stapel-cli/src/check/guards.rs` and `crates/stapel-cli/src/check.rs`.
10. Refactor: the config by its sections (AC-8; tests `core::config::first_fault_of_two`, `core::config::starter_text`,
   `core::config::default_config_roundtrips`, `core::config::rejects_bad_sections`): `crates/stapel-core/src/config.rs`,
    `crates/stapel-core/src/config/tickets.rs`, `crates/stapel-core/src/config/models.rs`, `crates/stapel-core/src/config/guard.rs`, `crates/stapel-core/src/config/check.rs`, `crates/stapel-core/src/config/guards.rs`, `crates/stapel-core/src/config/pyramid.rs`, `crates/stapel-core/src/config/process.rs`, `crates/stapel-core/src/config/cargo.rs`, `crates/stapel-core/src/config/spec.rs`,
    `crates/stapel-core/src/config/tools.rs` and, for a moved allowed line with a line `history:`, `crates/stapel-cli/tests/runner_names.rs`.
11. Refactor: the commands with subcommands (AC-9; tests `cli::help_of_every_command`, `cli::wrong_calls`): `crates/stapel-cli/src/main.rs`,
    `crates/stapel-cli/src/fail.rs`, `crates/stapel-cli/src/tokens.rs`, `crates/stapel-cli/src/findings.rs`, `crates/stapel-cli/src/review.rs`, `crates/stapel-cli/src/ledger.rs`,
    `crates/stapel-cli/src/hook.rs`, `crates/stapel-cli/src/pyramid.rs`, `crates/stapel-cli/src/index.rs` and `crates/stapel-cli/src/grammar.rs`.
12. The shared files stay small (AC-10; test `source_layout::shared_files_stay_small`): RED in `crates/stapel-cli/tests/source_layout.rs`; it fails, because
    `main.rs` still has arguments. GREEN moves the other commands from `crates/stapel-cli/src/main.rs` into
    `crates/stapel-cli/src/init.rs`, `crates/stapel-cli/src/new.rs`, `crates/stapel-cli/src/ok.rs`, `crates/stapel-cli/src/page.rs`, `crates/stapel-cli/src/status.rs`, `crates/stapel-cli/src/trust.rs`, `crates/stapel-cli/src/next.rs`, `crates/stapel-cli/src/inbox.rs`, `crates/stapel-cli/src/brief.rs`, `crates/stapel-cli/src/places.rs`, `crates/stapel-cli/src/depends.rs`, `crates/stapel-cli/src/export.rs`, `crates/stapel-cli/src/close.rs`, `crates/stapel-cli/src/check.rs`, `crates/stapel-cli/src/lint.rs`, `crates/stapel-cli/src/cargo.rs`, `crates/stapel-cli/src/suites.rs`
    and the new `crates/stapel-cli/src/lsp.rs`.
13. The guards of the layout and of one refusal pair (AC-4, AC-10; X1-1, X1-7; tests `source_layout::commands_have_one_form`,
    `check_levels::closed_ticket_before_the_spec_tree`): one commit `STP-86 step 13 coverage:` in `crates/stapel-cli/tests/source_layout.rs` and
    `crates/stapel-cli/tests/check_levels.rs`; only new test functions, no code.
14. The order of the record and of the release (AC-1, AC-11; X1-2, X1-4; tests `refactor_suite::record_order`,
    `check_queue::copy_goes_before_the_lock`): one commit `STP-86 step 14 coverage:` in `crates/stapel-cli/tests/refactor_suite.rs` and
    `crates/stapel-cli/tests/check_queue.rs`; only new test functions, no code.
15. A temp folder behind a link (AC-11; X2-1; test `check_queue::copy_goes_before_the_lock`): one commit `STP-86 step 15 coverage:` in
    `crates/stapel-cli/tests/check_queue.rs`; the test of step 14 compares resolved paths, no code.
16. The test binary by the shared helper (AC-11; the full check of 2026-12-31, `grammar_library::one_lookup`; test `check_queue::copy_goes_before_the_lock`): one
    commit `STP-86 step 16 coverage:` in `crates/stapel-testkit/src/lib.rs` and `crates/stapel-cli/tests/check_queue.rs`; no code of the product.

## Review

Comparison (2026-12-31), the binary of `d050680a` against the one of `cdd495a0`, before code review:

- For 45 closed tickets, each at the last commit of its branch: `stapel check --list` and `--history`, `stapel lint`, `stapel status` and
  `stapel next`. Then on `main` `stapel status` for every ticket, `stapel inbox` and `stapel pyramid --list`: 306 outputs, all equal byte by byte with
  their exit codes. Two of them are refusals and prove nothing; `pyramid --list` is one of them, so it was run again in the worktree of this ticket: 2013 lines, equal.
- A small cargo repository with a passing step, a step that is `not-green` and an `unverified` one: `check --list`, `--history`, `lint`, `status`, `next`,
  `stapel check` at the levels `steps`, `head` and `full`, the appended records and the ticket with its Review block: equal except ids, times and the names of
  the logs. Each binary read the records of the other one with the same result.
- The same on a small junit repository, with a project command, run by the person, because its commands need trust: 13 outputs with the records, equal in the
  same way. The steps gave `pass`, `not-green` and `unverified`.
- No code of the product changed after `cdd495a0`; steps 13 to 16 change tests and `stapel-testkit` only.
- Not compared: `stapel close`, and `stapel next` with odd records; they use the readers that `check_cache::odd_records` covers.

The commits of the steps were made again once before the review, with the same trees: the messages of the two `coverage:` commits lacked the line `history:`.

Round 1 found no change of behaviour; its findings are about tests and proof. Steps 13 and 14 add four tests and change no code. Each of them failed on a
wrong change made for the trial: a command with its arguments in `main.rs`, the spec tree read before the closed ticket, `old_tests` before `before`,
the lock of the check freed before the copy, the slot freed after it. These four tests did not run on the code before the ticket: the hook denied it to the builder. That the
order of the fields and of the release is the old one rests on the reading of all three reviewers.

Round 2 found one MEDIUM, in the new test of step 14: it failed on right code when the temp folder is behind a link, as on macOS by default. Step 15 shows
the failure and corrects it. Round 3 found nothing. Over the three rounds the reviewers compared every moved file of the check, the record, its readers, the config and the
commands with the old code, by reading. Round 4 read step 16 and found no defect; the drift reviewer did not take part in it, because no criterion changed. The merge round compared the
seams with the code of STP-85: nothing of it is lost.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 0 | 9 | 6 | 0 | patch 15 |
| code-review | 1 | drift, external, reviewer | 0 | 4 | 8 | 0 | defer 2, no-change 2, patch 8 |
| code-review | 2 | drift, external, reviewer | 0 | 1 | 10 | 0 | defer 9, no-change 1, patch 1 |
| code-review | 3 | drift, external, reviewer | 0 | 0 | 3 | 0 | no-change 3 |
| code-review | 4 | external, reviewer | 0 | 0 | 2 | 0 | defer 1, no-change 1 |
| code-review | merge:a2dc72af | drift, external, reviewer | 0 | 0 | 3 | 0 | defer 1, no-change 2 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 3ca9b13 | 2026-12-31T20:05:47Z | cached 1, refactor 9 |
<!-- stapel:review:end -->

## Summary

The check stands in seven files by its stages, and `check.rs` went from 2771 lines to 435. One type, `CheckRecord`, knows the field names of the check record; its writer
and all its readers use it. Each section of `stapel.toml` has its own file, and each command keeps its arguments, its help and its start in its module: `main.rs` went from
659 lines to 121. Two tests fail when one of these files takes back what left it. No reviewer and no comparison found a change of behaviour.

For the person to decide, not part of this ticket:

- X1-8 (deferred, outside the promise): a test that no other file takes the lines of `runs.jsonl` apart by itself.

Deferred, inside the promise, all LOW:

- X2-2: no test for the order of the project commands, the guards, the pyramid guard and the target point.
- X2-3: the release order is seen for a check that passes, not for a late refusal.
- X2-4: the layout tests do not see logic beside the dispatch in `fn main`, nor a new field of `Cli` with no `#[arg`.
- X2-5, R2-2: `cli::wrong_calls` lacks one argument too many for five subcommands, and a plain error of `ok`, `page`, `close`, `status` and `tokens`.
- X2-6, R2-1: some neighbours in the record are in no test together: `pyramid` and `ticket_kind`, `end` and the truncated fields, a refactor record under junit.
- R2-3: for a ticket with more than 200 steps the check makes git calls for the steps that the record leaves out. The output and the record are the same.
- R2-4: `stapel next` and `stapel close` have no case with an odd record; they use the function that `stapel status` tests.
- R1-3: no comment says that `pin` must keep no state, because the preparation makes a `Runner` of its own for it.
- R4-1: `stapel-testkit` looks up the test binary in two functions, `test_binary_path` and `grammar_library`.
- XM-1: the first comments of `crates/stapel-cli/src/before.rs` and `crates/stapel-cli/src/check_run/mod.rs` still send the reader to `check.rs` for code that moved.

What did not go well:

- The two coverage commits of steps 1 and 2 had no line `history:`, as in STP-85, and the check called step 12 `unverified`. The commits were made again with the same trees.
- The builder of step 12 reported that all tests passed, but its wide run had started none: the names of the files were read as a filter. The full check ran them after it.
- The first full check after the fix steps failed: the new test of step 14 looked up its own binary, and `grammar_library::one_lookup` allows that only in `stapel-testkit`. The
  light tests of the step did not hold that target. Step 16 moves the lookup.
- The Plan has 16 steps in place of 12; steps 13 to 16 add or correct tests only. No round had a HIGH finding; five MEDIUM findings came in rounds 1 and 2.

