# STP-65 — The test pyramid pilot in this repository

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2d (ledger 2026-11-26); ticket 8 of
`.stapel/features/test-pyramid.md`, requirement R17.

### Frame

**Problem.** This repository uses none of the test pyramid features that STP-54 to STP-64 built: it has
no pyramid target, no guards folder and so no pyramid baseline, no named suites, no e2e test (every test
runs a fake cargo or none) and property-based tests of only four readers. `stapel pyramid` prints
unit 1, library-api 91, system 1495, e2e 0, property-based 5, and the note that no target exists.

**Plan item:** 5.2d.

**Risk tags:** `guard` (the folder `[guards] dir` starts to exist here, so a builder's write into it asks
the person, and the pyramid guard starts to run in each `stapel check` of this repository), `data` (writes
`.stapel/stapel.toml`, a `decision` record of the ledger and the pyramid baseline).

**Non-goals.** A change of the code of `stapel` (the pilot uses the features as they are; a defect it
finds becomes a fix step only when it blocks the pilot, else a finding for a later ticket); the push and
schedule suites and their workflows for this repository; moving existing tests to other levels to reach
the target; a fix of the 34 deferred LOW findings of STP-64.

**Promise (closed list).**

1. `.stapel/stapel.toml` of this repository holds `[guards] dir`, the target of `stapel pyramid propose`
   for the kind `program` (written by `stapel pyramid set` in the person's dialog, with its `decision`
   record), `[suites.ticket]` that selects every level but e2e and the tests with no kind, and
   `[suites.release]` that selects every test.
2. `stapel pyramid` on this repository prints no `no-level` or `no-technique` test, no note of a missing
   target, an e2e count above zero and a property-based count above the five of today.
3. e2e tests run the built `stapel` with the real cargo on a small cargo project in a temporary
   folder, one at a time: `stapel check` passes on a RED/GREEN pair, `stapel check` fails on a step
   whose test passes at RED, and `stapel suite release` prints the report. A mark gives them the level
   e2e; the ticket suite does not run them, the release suite does.
4. Property-based tests of the readers of files that agents write: the jsonl journal reader of
   `findings.jsonl` and `.stapel/process-ledger.jsonl`, the Test plan readers of `plan_kinds`, and the
   junit report reader. Each holds that any input gives a result and never a panic, and that a generated
   valid input reads back.
5. The committed `.github/workflows/stapel-release.yml` of this repository, written by `stapel init`,
   runs `stapel suite release`.
6. The Summary judges each group of the 34 deferred LOW findings of STP-64 by what the pilot met; the
   person decides their fate at the close.

Not promised: that the shares reach the target (the distance is a warning); e2e tests on another runner
than cargo; that the e2e tests run in the CI push run; a time limit of the release suite beyond the
workflow's. Not a criterion: the pyramid baseline `guards/pyramid.toml` that `stapel check` of this
ticket writes; the orchestrator commits it with a `history:` line, as the process says.

**Prior art.** STP-54 and STP-51 (the kinds and their rule data), STP-57 (the target and the guard),
STP-60 (Test plan kinds and departures), STP-62 (marks), STP-63 (suites and workflows), STP-64 (the
proposal and `stapel pyramid set`).

**Size.** About 0 source and 700 test lines, a few config lines; 6 Plan steps and 4 fix steps. Route: full, auto
(risk tags).

<!-- stapel:places:begin -->
- places: 2 indexed, 0 unknown, 6 new, 1 not indexed
- place: .stapel/stapel.toml
- new: guards/pyramid.toml
- new: crates/stapel-cli/tests/pilot.rs
- new: crates/stapel-cli/tests/e2e_cargo.rs
- new: crates/stapel-core/tests/journal_props.rs
- place: crates/stapel-core/tests/junit_report.rs
- new: crates/stapel-cli/src/table_props.rs
- place: crates/stapel-cli/src/main.rs
- new: .github/workflows/stapel-release.yml
- radius: 0 dependent, 0 unit, 0 test, 88 system

```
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
system crates/stapel-cli/tests/check_target_change.rs
system crates/stapel-cli/tests/check_times.rs
system crates/stapel-cli/tests/cli.rs
system crates/stapel-cli/tests/cli_config.rs
system crates/stapel-cli/tests/close.rs
system crates/stapel-cli/tests/close_ledger.rs
system crates/stapel-cli/tests/closed_pipe.rs
system crates/stapel-cli/tests/decisions.rs
system crates/stapel-cli/tests/depends.rs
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
system crates/stapel-cli/tests/init.rs
system crates/stapel-cli/tests/init_elaborate.rs
system crates/stapel-cli/tests/init_local.rs
```
- left out: 48 of 88 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-12: Decision (the person): the target is the proposal for the kind `program` (unit 40–80 %,
  system 10–40 %); the distance from it is a warning, and a ticket that adds only system tests records a
  departure Decision.
- 2026-12-12: Decision (the person): three e2e tests: `stapel check` passes, `stapel check` fails,
  `stapel suite release` prints the report. Fix step 7 added two more e2e tests of the same runs for review findings, five in all.
- 2026-12-12: Decision (the person): property-based tests go to the readers of files that agents write:
  the jsonl journal (findings and ledger), the `plan_kinds` tables, the junit report.
- 2026-12-12: Decision (the person): the deferred LOW findings of STP-64 are judged in the Summary; the
  person decides each group at the close.

## Spec

Terms (the others are those of STP-51 to STP-64: level, technique, mark, pyramid, target, target form,
baseline, pyramid guard, suite, member, release form):

- **This repository**: the working tree that holds the test file, found from `CARGO_MANIFEST_DIR`.
- **Real cargo**: the `cargo` of `PATH` as the test process got it, with no fake cargo put before it.
- **Toy project**: a git repository that an e2e test builds in a temporary folder: a cargo workspace with one
  package `<toy>/crates/toy` with no dependency, `<toy>/crates/toy/src/lib.rs` and `<toy>/crates/toy/tests/toy.rs` (the step
  tests of `stapel check` are read from `crates/<dir>/tests/`); `.stapel/` written by `stapel init` of the built
  `stapel`, with `[check] runner = "cargo"`; the grammar library
  built in it by `stapel grammar build` with the fake cargo path and a private `HOME`, as the fixtures of
  `pyramid_guard.rs` do, so the real cargo never builds a grammar; and, for AC-6 only, `[guards] dir`,
  `[suites.release]` with no keys, `[pyramid] tolerance`
  and `[pyramid.target]` written by hand in the base commit, before the ticket, so that the target point
  of the check is `same`. The ticket is made by `stapel new` and its sections confirmed as
  `common::confirm_sections` does. The checked runs (`stapel check`, `stapel suite release`) get the real
  cargo in `PATH`, the `HOME` and `CARGO_HOME` of the test process, and a `CARGO_TARGET_DIR` in the
  temporary folder; the toy package has no dependency, so they fetch nothing.
- **e2e test**: a test of `crates/stapel-cli/tests/e2e_cargo.rs`; every such test has the mark
  `// stapel: level=e2e` above it.
- **Counted tests**: the lines of `stapel pyramid --list` in this repository.
- **Program target form**: `tolerance 5; unit 40-80, component 0-30, library-api 0-20, system 10-40,
  e2e 0-10`, the target form of `stapel pyramid propose --kind program` with the shipped target data.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel pyramid` runs in this repository THE stdout holds `no-level 0`, `no-technique 0`, `level e2e <n>` with n of 3 or more and `technique property-based <n>` with n above 5, the stderr has no line `note: no pyramid target; see stapel pyramid propose`, and `stapel pyramid --list` lists every test of `crates/stapel-cli/tests/e2e_cargo.rs` with the level `e2e`, as many as the file has `#[test]` functions. | `pilot::every_test_has_a_kind`, `pilot::every_e2e_cargo_test_is_e2e` |
| AC-2 | WHEN `stapel pyramid propose --kind program` runs in this repository THE tolerance and the ranges it prints equal `[pyramid] tolerance` and `[pyramid.target]` of `.stapel/stapel.toml`, `[guards] dir` is `guards`, and `.stapel/process-ledger.jsonl` holds a `decision` record of STP-65 whose note starts with `pyramid target: ` and the program target form and `: `. | `pilot::target_is_the_program_proposal` |
| AC-3 | WHEN `stapel suite ticket` and `stapel suite release` run in this repository with a fake cargo THE list file of `ticket` holds exactly the counted tests whose level is not `e2e`, the list file of `release` holds exactly the counted tests, and `[suites.ticket]` is exactly `levels = ["unit", "component", "library-api", "system"]` with `unkinded = true`. | `pilot::suites_leave_e2e_to_release` |
| AC-4 | WHEN `stapel check KEY` runs with the real cargo on the toy project whose step has a RED commit with a failing test and a GREEN commit that makes it pass THE exit code is 0 and the newest check record of the ticket has `result` `pass`. | `e2e_cargo::check_passes_on_real_cargo` |
| AC-5 | IF the test of the step already passes at its RED commit THEN `stapel check KEY` with the real cargo exits 1 and the newest check record of the ticket holds `no-red` for step 1 in its `steps`. | `e2e_cargo::check_fails_on_real_cargo`, `e2e_cargo::no_red_is_the_outcome_of_step_one` |
| AC-6 | WHEN `stapel suite release` runs with the real cargo on the toy project with a target and one test THE stdout holds the lines `suite release: 1 tests` and `result: 1 passed, 0 failed, 0 ignored, 0 not run`, at least one line `level <level> <count>` for each level and at least one line `technique <technique> <count>` for each technique, and the exit code is 0. | `e2e_cargo::release_suite_reports`, `e2e_cargo::release_report_has_every_kind_line` |
| AC-7 | WHEN `stapel_core::journal::read` reads a file of any bytes up to 4 KiB THE result is `Ok` and never a panic; WHEN the file holds generated JSON object lines with no key `v`, with blank lines (only ASCII white space) between them THE result has one `Entry::Legacy` per object line, each with its 1-based line number in the file, blank lines counted, and none for a blank line. | `journal_props::reader_never_panics`, `journal_props::reads_generated_lines`, `journal_props::reads_lone_cr_and_unknown_v`, `journal_props::reads_bare_cr` |
| AC-8 | WHEN `stapel_core::junit::read_report` gets any bytes THE result is `Ok` or `Err` and never a panic; WHEN it gets a generated report THE suites and test cases read back with their names and outcomes, where `error` reads as failed. | `junit_report::reader_never_panics`, `junit_report::reads_generated_reports` |
| AC-9 | WHEN the `plan_kinds` readers of the Test plan (`planned_tests`, `kinds_table`) get any text THE result is a value and never a panic; WHEN `kinds_table` gets a generated `### Kinds` table under `## Test plan` THE rows read back with their level, technique and tests; WHEN `planned_tests` gets a generated Test plan with a table of tests and a `### Kinds` table THE result is the tests of the other table in the order of the text and no test named only in the Kinds table. | `table_props::readers_never_panic`, `table_props::reads_generated_kinds_table`, `table_props::planned_tests_read_back` |
| AC-10 | WHEN the committed `.github/workflows/stapel-release.yml` of this repository is read THE file exists, its install step runs `cargo install --git https://github.com/kyyyyf/stapel --rev <commit> --locked stapel-cli` with a commit of 40 or 64 hex digits, and a later step runs `stapel suite release`. | `pilot::release_workflow_runs_the_release_suite` |

## Test plan

Test files: the new `crates/stapel-cli/tests/pilot.rs`, `crates/stapel-cli/tests/e2e_cargo.rs` and
`crates/stapel-core/tests/journal_props.rs`, the new unit module `crates/stapel-cli/src/table_props.rs`
(`#[cfg(test)]`), and `crates/stapel-core/tests/junit_report.rs`. The pilot tests read this repository;
`suites_leave_e2e_to_release` puts the fake cargo of `common::fake_cargo` first in `PATH` and computes the
expected lists from `stapel pyramid --list`. Light tests: `stapel cargo test -j 4 -p stapel-cli --test
pilot -- --test-threads=4`, `stapel cargo test -j 4 -p stapel-core --test journal_props --test
junit_report -- --test-threads=4`, `stapel cargo test -j 4 -p stapel-cli --bin stapel table_props --
--test-threads=4`; the e2e tests, which build the toy project with the real cargo, run in step 2 only:
`stapel cargo test -j 4 -p stapel-cli --test e2e_cargo -- --test-threads=4`; before each GREEN also
`--test ticket_drift` (the ticket lint) and `--test fixtures` (the private-data test); step 1 also
`--test init_process --test suites --test pyramid`.

| Category | Cases | Tests |
|---|---|---|
| Kinds of this repository | no test with no level or technique; e2e count; property-based count; the marks of the e2e tests; no note | `pilot::every_test_has_a_kind` |
| Target of this repository | tolerance and each range against the proposal; `[guards] dir`; the decision note | `pilot::target_is_the_program_proposal` |
| Suites of this repository | ticket list without the e2e tests; release list with them; the exact `[suites.ticket]` | `pilot::suites_leave_e2e_to_release` |
| Release workflow | the file exists; the pinned commit; the step `stapel suite release` after the install step | `pilot::release_workflow_runs_the_release_suite` |
| Check passes | a RED/GREEN pair with the real cargo; the record outcome | `e2e_cargo::check_passes_on_real_cargo` |
| Check fails | a test that passes at RED; `no-red`; exit 1 | `e2e_cargo::check_fails_on_real_cargo` |
| Release run | members counted; the level and technique lines; exit 0 | `e2e_cargo::release_suite_reports` |
| Journal reader | any bytes up to 4 KiB, with newlines, CR, invalid UTF-8, a BOM, a `v` key; generated object lines with blank lines of spaces, tabs or a lone CR between | `journal_props::reader_never_panics`, `journal_props::reads_generated_lines` |
| junit reader | any bytes up to 4 KiB; XML-like fragments; generated reports of 0 to 8 suites with 0 to 8 cases, names of letters, digits, `_:.-`, space, `&<>"'` and non-ASCII letters (no control character), outcomes pass, failure, error (read as failed), skipped | `junit_report::reader_never_panics`, `junit_report::reads_generated_reports` |
| Test plan readers | any text up to 4 KiB with `|`, backticks, `#` lines; generated `### Kinds` tables under `## Test plan` of 0 to 8 rows, level and technique of `[a-z-]{1,12}`, one to three tests in a cell named `<a>::<b>` with `a` and `b` of `[a-z_]{1,12}` | `table_props::readers_never_panic`, `table_props::reads_generated_kinds_table` |
| Fix: step 1 outcome | the check record of AC-5 read for step 1: its outcome is `no-red` (DR1-1, CR1-2, XR1-3) | `e2e_cargo::no_red_is_the_outcome_of_step_one` |
| Fix: every kind line | the release report of AC-6 holds `level <l> <n>` for each of the five levels and `technique <t> <n>` for each of the three techniques (DR1-2, XR1-4) | `e2e_cargo::release_report_has_every_kind_line` |
| Fix: journal edges | a blank line that ends in CR LF between object lines; a line with an unknown `v` gives an `Entry::Problem` with its line number (XR1-6) | `journal_props::reads_lone_cr_and_unknown_v` |
| Fix: planned tests | a generated Test plan with a category table and a `### Kinds` table: `planned_tests` gives the category tests in order and no test named only in Kinds (CR1-3) | `table_props::planned_tests_read_back` |
| Fix: bare CR | a CR with no LF between two objects on one line gives one `Entry::Problem` with that line number; a CR with no LF before an object reads as `Entry::Legacy` of that line; a file that ends in a CR with no LF reads as `Entry::Legacy` (CR2-1; the JSON reader takes a CR as white space, so these two cases do not show the strip of the reader, XR3-1) | `journal_props::reads_bare_cr` |
| Fix: e2e marks | every line of `stapel pyramid --list` whose path is `crates/stapel-cli/tests/e2e_cargo.rs` has the level `e2e`, and there are as many as the file has `#[test]` lines (XR2-1) | `pilot::every_e2e_cargo_test_is_e2e` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `pilot::every_test_has_a_kind`, `pilot::target_is_the_program_proposal`, `pilot::suites_leave_e2e_to_release`, `pilot::release_workflow_runs_the_release_suite`, `pilot::every_e2e_cargo_test_is_e2e` |
| e2e | example | `e2e_cargo::check_passes_on_real_cargo`, `e2e_cargo::check_fails_on_real_cargo`, `e2e_cargo::release_suite_reports`, `e2e_cargo::no_red_is_the_outcome_of_step_one`, `e2e_cargo::release_report_has_every_kind_line` |
| library-api | property-based | `journal_props::reader_never_panics`, `journal_props::reads_generated_lines`, `junit_report::reader_never_panics`, `junit_report::reads_generated_reports`, `journal_props::reads_lone_cr_and_unknown_v`, `journal_props::reads_bare_cr` |
| unit | property-based | `table_props::readers_never_panic`, `table_props::reads_generated_kinds_table`, `table_props::planned_tests_read_back` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| journal file | bytes | 0 / 4 KiB generated | empty file: no entries | invalid UTF-8, a BOM, a line that is no JSON object, an unknown `v`: an `Entry::Problem` of that line | line numbers from 1 | `journal_props::reader_never_panics`, `journal_props::reads_generated_lines` |
| junit report | bytes | 0 / 4 KiB generated | empty: `Err` | malformed XML: `Err` | names byte for byte | `junit_report::reader_never_panics`, `junit_report::reads_generated_reports` |
| Test plan text | text | 0 / 4 KiB generated | empty: no tests, no table | a broken table: no rows or fewer rows, no panic | test names byte for byte | `table_props::readers_never_panic`, `table_props::reads_generated_kinds_table` |
| `[suites.ticket] levels` | list of level names | one / five | — | an unknown level: `stapel suite` exits 2 (STP-63) | byte for byte | `pilot::suites_leave_e2e_to_release` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| cargo | `PATH` choosing another cargo | the e2e tests use the cargo of `PATH`; the pilot suite test puts the fake cargo first | `e2e_cargo::check_passes_on_real_cargo`, `pilot::suites_leave_e2e_to_release` |
| cargo | environment `CARGO_*` of the outer run | the toy project gets its own `CARGO_TARGET_DIR` in its temporary folder; other variables are inherited | `e2e_cargo::check_passes_on_real_cargo` |
| cargo | offline; network errors | the toy project has no dependency, so nothing is fetched | `e2e_cargo::check_passes_on_real_cargo` |
| cargo | `.cargo/config.toml` above the temporary folder; rustc wrappers | not promised | not promised |
| cargo | output format of libtest | read by the check as in STP-35 | `e2e_cargo::check_fails_on_real_cargo` |
| cargo slots | the outer run holds a slot | nested runs take none (held mark, F-5) | not promised (no test observes the slot) |
| cargo slots | no outer slot, all slots taken by other worktrees | the e2e test waits, with no limit | not promised |
| git | the toy project: plain history, SHA-1 | handled | `e2e_cargo::check_passes_on_real_cargo` |
| git | this repository in a linked worktree; the check copy | the pilot tests read the tree of the test file | `pilot::every_test_has_a_kind` |
| grammar library | missing in this repository | the pilot tests fail with the cause of `stapel pyramid` | not promised |
| grammar library | of the toy project | built in it by `stapel grammar build`; a failed build fails the e2e test with its output | `e2e_cargo::check_passes_on_real_cargo` |
| os | case-insensitive temporary folder | not promised (the local check uses the case-sensitive image) | not promised |
| os | a child cargo after a panic of an e2e test | each child is waited for before the test asserts, so none is left | not promised |

### Abuse

| Attempt of a careless agent | Outcome | Test |
|---|---|---|
| edits `guards/pyramid.toml` to lower the baseline | the PreToolUse guard asks the person (STP-41) | not promised here (`hook_guards`) |
| widens `[pyramid.target]` with Edit | `stapel check` fails with `pyramid target: changed with no decision` (STP-64) | not promised here (`check_target_change`) |
| drops a level from `[suites.ticket]` so that the check runs fewer tests | `pilot::suites_leave_e2e_to_release` fails | `pilot::suites_leave_e2e_to_release` |
| removes the mark of an e2e test so that it runs in the ticket suite | `pilot::every_e2e_cargo_test_is_e2e` fails on the level of that test | `pilot::every_e2e_cargo_test_is_e2e` |
| shrinks a proptest to one case | not caught | not promised |

**Review Focus:** a test whose mark gives a level the rule file lacks (`stapel pyramid` names it as an
unknown mark; `pilot::every_test_has_a_kind` counts no-level 0); a unit test in the bin crate named in
the ticket (`table_props::readers_never_panic`, read by the ticket lint and by `stapel check`); a panic in
one e2e test that poisons the static lock (`lock().unwrap_or_else(PoisonError::into_inner)`, so the
other e2e tests still run; not promised: no test panics on purpose).

**Author self-check.** Done on 2026-12-12, again after spec review rounds 1 and 2 (2026-12-13): each promise item maps to a
criterion (1: AC-2, AC-3; 2: AC-1; 3: AC-4 to AC-6; 4: AC-7 to AC-9; 5: AC-10; 6: the Summary).

## Design

### Facts

- F-1: `stapel pyramid` (`crates/stapel-cli/src/pyramid.rs`) counts the tests by
  `.stapel/config/test-kinds/cargo.toml`; a mark `// stapel: level=<name>` above a test gives its level
  ahead of the rules (STP-62). Each `#[test]` inside a `proptest!` block is one counted test.
- F-2: `stapel pyramid set` needs `[guards] dir` and `[check]`; it writes the proposal and a `decision`
  record (STP-64). The pyramid guard of `stapel check` writes `<guards dir>/pyramid.toml` when it is
  missing or the pyramid got better (STP-57).
- F-3: `[suites.<name>]` takes `levels`, `techniques` and `unkinded`; with `[suites.ticket]` the suite run
  of `stapel check` runs only its members; `stapel suite` writes its list file to
  `<git dir>/stapel/suite-lists/<name>.txt` (STP-63).
- F-4: `stapel init` writes `.github/workflows/stapel-release.yml` when `[suites.release]` exists, pinned to
  the build commit of the binary (STP-63); a binary with no clean build commit, such as the test binary,
  writes no workflow.
- F-5: the cargo lock sets `STAPEL_CARGO_LOCK_HELD` for its children, and a `stapel` with it set takes no
  slot (STP-42).
- F-6: `crates/stapel-cli` is a bin crate: `plan_kinds` is reachable only from a unit test inside the crate.
  A unit test named `plan_kinds::tests::<x>` would also name the test file `tests/plan_kinds.rs` in the
  ticket lint (STP-59 XR3-4, deferred). `crates/stapel-cli/tests/journal.rs` exists, so the new journal
  tests of `stapel-core` live in `journal_props.rs`.
- F-7: `stapel_core::journal::read` returns `Err` only for an I/O fault or a line it cannot read within its
  bound; a bad line is an `Entry::Problem`, a line with no `v` an `Entry::Legacy`, blank lines are skipped.

### Shape

- `.stapel/stapel.toml`: `[guards] dir = "guards"`; `[pyramid]` and `[pyramid.target]` written by
  `stapel pyramid set --kind program`; `[suites.ticket]` with `levels = ["unit", "component",
  "library-api", "system"]` and `unkinded = true`; `[suites.release]` with no keys.
- `guards/pyramid.toml`: written by the check of this ticket and committed with a `history:` line.
- `crates/stapel-cli/tests/e2e_cargo.rs`: the toy project helper and the five e2e tests behind one
  `static LOCK: Mutex<()>`, taken with `lock().unwrap_or_else(PoisonError::into_inner)`, so they run one at
  a time in their test process; nested `stapel` runs inherit the held mark of an outer cargo slot (F-5).
- `crates/stapel-cli/src/table_props.rs`: `#[cfg(test)] mod table_props;` in `main.rs`, so the unit tests are
  named `table_props::<x>` (F-6).
- `.github/workflows/stapel-release.yml`: written by the orchestrator with the installed `stapel` built
  from main with `STAPEL_BUILD_COMMIT` (`docs/install.md`), so the pin is a commit of origin/main; every
  other file that this `stapel init` rewrites is restored with `git restore` before the commit.

### As built

- `pilot.rs`: the nested `stapel suite` runs keep `STAPEL_CARGO_LOCK_HELD`; with it removed they wait
  forever for the lock of this worktree that the outer `stapel cargo` holds (found in step 1). The lists
  are compared by level, technique and `path:line`, since the list file names a unit test by its libtest
  name (`time::tests::known_dates`) and `stapel pyramid --list` by its name in the file
  (`tests::known_dates`); only the test lines of `--list` are read, not its count lines.
- `e2e_cargo.rs`: the toy project is a workspace with `<toy>/crates/toy`, since the step tests of the check are
  read only from `crates/<dir>/tests/`; its test has the mark `// stapel: level=unit technique=golden`;
  the config of AC-6 has `[guards] dir`, `[pyramid] tolerance = 5`, `[pyramid.target] unit = [0, 100]`
  and `[suites.release]`; the check record names its outcome `result`, and a step outcome is in `steps`.
  The three e2e tests of step 2 took about 7 s; fix step 7 brought them to five.
- `journal_props.rs`, `junit_report.rs` and `table_props.rs`: no property test found a panic or a wrong
  read-back.
- `.github/workflows/stapel-release.yml`: the installed `stapel` had no build commit (`stapel --version`
  printed `0.1.0` only), so the orchestrator built `stapel` from an archive of main `d30e1798` with
  `STAPEL_BUILD_COMMIT` and ran its `init`; the re-pin of `stapel-check.yml` that it wrote was restored.
- `guards/pyramid.toml`: written by the check of `2c65409` (unit 3, library-api 95, system 1499, e2e 3)
  and committed with a `history:` line. The check ran the ticket suite of 1597 tests in 969 s. The check
  of `fcfa8f9` after steps 7 to 9 tightened it to unit 4, library-api 96, system 1499, e2e 5 (`6db6497b`,
  with a `history:` line); it ran the ticket suite of 1599 tests in 935 s.
- `.github/workflows/stapel-release.yml` keeps the grammar build step, the manual trigger, the timeout and
  the permissions that `stapel init` writes for every suite workflow, as in `stapel-check.yml`; the tests
  that read a language index need the grammars (DR2-1). AC-10 holds only the install and suite steps.
- Fix steps 7 to 9: two e2e tests, a journal test and a `planned_tests` test were added, no old test
  changed. No step uses the fake cargo of `crates/stapel-cli/tests/common/mod.rs`: `e2e_cargo.rs` keeps
  its own `fake_cargo_path` (CR1-4), since it puts the grammar library built beside the test binary into
  the toy project, which `common::fake_cargo` does not do. Step 9 is a `step 9 coverage` commit of a
  comment and a module line only, since a commit with no step marker is not counted as the step of the
  Plan. AC-6 holds at least one line per level and technique: for `release` the suite header prints the
  counts above zero and the pyramid report prints every level and technique again (XR2-4).

### Decisions

- 2026-12-12: Decision (agent): the property tests of `plan_kinds` live in a module of their own,
  `table_props`, so that their names do not meet the deferred defect XR3-4 of STP-59 (F-6).
- 2026-12-12: Decision (agent): the property tests and the e2e tests pass on the code as it is, so they go
  in coverage commits; a property test that fails on the code makes a RED, and the fix is its GREEN.
- 2026-12-12: Decision (agent): `[suites.release]` selects every test, so the release run is the full
  report of R13; push and schedule suites are not written (non-goal).
- 2026-12-12: Decision (agent): the target and the decision record are written by the orchestrator with
  `stapel pyramid set`, whose dialog the person answers; the builder writes no line of `[pyramid]`.
- 2026-12-12: Decision (agent, SR1-3): the pyramid baseline is no criterion: the check writes it and the
  orchestrator commits it, as for every guard baseline.
- 2026-12-12: Decision (agent, SR1-5): the config step comes first, so that every later check of this
  ticket runs the ticket suite without the e2e tests.
- 2026-12-12: Decision (agent, SR1-7): the one-at-a-time run and the held cargo mark are Design, not a
  criterion: no test can observe them fail.
- 2026-12-12: Decision (agent, SR1-9; the person kept it on 2026-12-13): AC-3 holds the exact
  `[suites.ticket]`, so a dropped level fails a test.
- 2026-12-13: Decision (agent, SR2-8; corrected for XR1-1): the ticket suite leaves the e2e tests out,
  and step 2 is a coverage commit, so no check of a ticket runs them; the release suite does, here and in
  the release workflow. Before code review the orchestrator runs `stapel suite release` once in this
  repository and records its counts and result in Review, which is the done-when of ticket 8; after a fix
  step that touches the check, the suite, the pyramid or the e2e tests, it runs it again before the close.
- 2026-12-13: Decision (agent, SR2-9): `pilot::target_is_the_program_proposal` ties this repository to
  the program target; a later change of the target by a decision record also changes this test. A
  `(pyramid, <level>)` departure Decision is added if the lint asks for one after step 1.
- 2026-12-14: Decision (the person, XR1-5): AC-3 does not hold the exit codes of `stapel suite` with the
  fake cargo: the fake cargo reads the `// fake: item` markers inside the fixture strings of
  `crates/stapel-cli/tests/check.rs` as real ones and reports that this repository does not compile, so
  both runs exit 1 here. The real release run with exit 0 is recorded in Review; the defect of the fake
  cargo goes to the ledger as the deferred finding CR2-3.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `pilot::every_test_has_a_kind`, `pilot::every_e2e_cargo_test_is_e2e` |
| AC-2 | `pilot::target_is_the_program_proposal` |
| AC-3 | `pilot::suites_leave_e2e_to_release` |
| AC-4 | `e2e_cargo::check_passes_on_real_cargo` |
| AC-5 | `e2e_cargo::check_fails_on_real_cargo`, `e2e_cargo::no_red_is_the_outcome_of_step_one` |
| AC-6 | `e2e_cargo::release_suite_reports`, `e2e_cargo::release_report_has_every_kind_line` |
| AC-7 | `journal_props::reader_never_panics`, `journal_props::reads_generated_lines`, `journal_props::reads_lone_cr_and_unknown_v`, `journal_props::reads_bare_cr` |
| AC-8 | `junit_report::reader_never_panics`, `junit_report::reads_generated_reports` |
| AC-9 | `table_props::readers_never_panic`, `table_props::reads_generated_kinds_table`, `table_props::planned_tests_read_back` |
| AC-10 | `pilot::release_workflow_runs_the_release_suite` |

## Plan

Route: full (tags `guard`, `data`), auto. Each step names its files by path.

1. The pilot config (AC-2, AC-3; tests `pilot::target_is_the_program_proposal`,
   `pilot::suites_leave_e2e_to_release`): the builder's RED adds `crates/stapel-cli/tests/pilot.rs`; the
   orchestrator makes the GREEN: it adds `[guards]`, `[suites.ticket]` and `[suites.release]` to
   `.stapel/stapel.toml`, runs `stapel pyramid set --kind program`, whose dialog the person answers, for
   `[pyramid]` and the record in `.stapel/process-ledger.jsonl`, and commits both files in one GREEN
   commit. The exclusion part of AC-3 has an e2e test to leave out only after step 2; the head check
   sees it.
2. e2e tests (AC-4 to AC-6; tests `e2e_cargo::check_passes_on_real_cargo`,
   `e2e_cargo::check_fails_on_real_cargo`, `e2e_cargo::release_suite_reports`): one coverage commit that
   adds `crates/stapel-cli/tests/e2e_cargo.rs` with the toy project helper, the static lock and the marks.
3. Library reader properties (AC-7, AC-8; tests `journal_props::reader_never_panics`,
   `journal_props::reads_generated_lines`, `junit_report::reader_never_panics`,
   `junit_report::reads_generated_reports`): one coverage commit that adds
   `crates/stapel-core/tests/journal_props.rs` and the two tests in
   `crates/stapel-core/tests/junit_report.rs`.
4. Test plan reader properties (AC-9; tests `table_props::readers_never_panic`,
   `table_props::reads_generated_kinds_table`): one coverage commit that adds
   `crates/stapel-cli/src/table_props.rs` and its `#[cfg(test)]` line in `crates/stapel-cli/src/main.rs`.
5. Every test has a kind (AC-1; test `pilot::every_test_has_a_kind`): one coverage commit in
   `crates/stapel-cli/tests/pilot.rs`, since steps 1 to 4 brought the target, the e2e tests and the
   property tests it counts.
6. The release workflow (AC-10; test `pilot::release_workflow_runs_the_release_suite`): the RED adds the
   test to `crates/stapel-cli/tests/pilot.rs`; the GREEN is `.github/workflows/stapel-release.yml`
   written by the orchestrator with `stapel init`.
7. Fix step for code review round 1, e2e tests (XR1-3, XR1-4; tests
   `e2e_cargo::no_red_is_the_outcome_of_step_one`, `e2e_cargo::release_report_has_every_kind_line`): one
   coverage commit with a `history:` line that adds the two new test functions to
   `crates/stapel-cli/tests/e2e_cargo.rs`, each with the mark of level e2e; no existing test or helper
   changes; new helpers are nested in the new test functions.
8. Fix step for code review round 1, reader tests (XR1-6, CR1-3; tests
   `journal_props::reads_lone_cr_and_unknown_v`, `table_props::planned_tests_read_back`): one coverage
   commit with a `history:` line that adds the two new test functions to
   `crates/stapel-core/tests/journal_props.rs` and `crates/stapel-cli/src/table_props.rs`; no existing
   test or helper changes.
9. Comments and order (CR1-4, CR1-5, XR1-9), no behaviour change, after step 8: one commit that corrects
   the header comment of `crates/stapel-cli/tests/pilot.rs` (the e2e tests run nested real cargo under the
   held mark) and puts `#[cfg(test)] mod table_props;` in the order of the module list of
   `crates/stapel-cli/src/main.rs`; its subject is `STP-65 step 9 coverage: ... (no behaviour change, after step 8 coverage)` and
   has a `history:` line.
10. Fix step for code review round 2 (CR2-1, XR2-1; tests `journal_props::reads_bare_cr`,
   `pilot::every_e2e_cargo_test_is_e2e`): one coverage commit with a `history:` line that adds the two new
   test functions to `crates/stapel-core/tests/journal_props.rs` and `crates/stapel-cli/tests/pilot.rs`;
   no existing test or helper changes.

## Review

Release run (the done-when of ticket 8, Decision SR2-8): `stapel suite release` in this repository at
`9a1a190a` (the code of fix step 10, the head of code review round 3), with the case-sensitive `TMPDIR`,
on 2026-12-14: `suite release: 1606 tests`; `result: 1606 passed, 0 failed, 0 ignored, 0 not run`; level
unit 4, component 0, library-api 97, system 1500, e2e 5; technique example 1529, golden 63,
property-based 14; `no-level 0`, `no-technique 0`; the target lines with the distance of unit (39.8) and
system (53.4) as warnings; `pyramid: pass`; `pyramid: flags: 0 of 2 closed tickets with counts`. The
five e2e tests ran in it and passed. Earlier runs: `5a68822e` on 2026-12-13 (1600 tests, e2e 3) and
`fcfa8f9` after steps 7 to 9 on 2026-12-14 (1604 tests, e2e 5), both passed.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 2 | 3 | 4 | 0 | patch 9 |
| spec-review | 2 | external | 1 | 4 | 5 | 0 | defer 1, patch 9 |
| code-review | 1 | drift, external, reviewer | 0 | 3 | 17 | 0 | defer 3, no-change 7, patch 10 |
| code-review | 2 | drift, external, reviewer | 0 | 3 | 13 | 0 | defer 1, no-change 7, patch 8 |
| code-review | 3 | drift, external, reviewer | 0 | 1 | 10 | 0 | defer 1, no-change 5, patch 5 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | e334046 | 2026-12-14T14:01:18Z | cached 2 |
<!-- stapel:review:end -->

## Summary

The pyramid of this repository is on: `[guards] dir`, the program target set by the person, a ticket suite
without e2e tests and a release suite with all of them, five e2e tests on the real cargo, 14 property-based
tests of three readers, and `.github/workflows/stapel-release.yml`. The release run at the head passed with
1606 tests, `no-level 0`, `no-technique 0`, e2e 5; unit (0.2 %) and system (93.4 %) are far from the
target, as the Frame expected; that is a warning, not a failure.

**What the pilot met** (each for the person to judge; none changed stapel code here):

1. A nested `stapel` run that removes `STAPEL_CARGO_LOCK_HELD` in the same worktree waits forever on the
   worktree lock of its outer `stapel cargo`.
2. The list file of a suite names a unit test by its libtest name (`time::tests::known_dates`),
   `stapel pyramid --list` by its name in the file (`tests::known_dates`); a tool that compares them must
   use `path:line`.
3. The installed `stapel` had no build commit, so `stapel init` wrote no release workflow; a binary
   built with `STAPEL_BUILD_COMMIT` from main was needed. `docs/install.md` says so, but the person's
   usual install leaves it out.
4. The step tests of `stapel check` are read only from `crates/<dir>/tests/`; a toy project with
   `tests/` at its root has no step tests.
5. The fake cargo of the tests reads the `// fake: item` markers inside fixture strings of `check.rs`, so
   `stapel suite` with it exits 1 in this repository (CR2-3, deferred).
6. Every coverage commit after a step needs a `history:` line, and a fix step that only adds tests must
   name new tests; a step brief over 1600 tokens had to be split.
7. `stapel suite release` prints `pyramid: review the target with the person` on the day the target was
   set (group C below).

**The 34 deferred LOW findings of STP-64**, the person's answer of 2026-12-14:

- A, the rewrite of `stapel.toml` by `stapel pyramid set` (CR1-1, CR1-3, CR2-1, DR1-3, XR1-5, XR1-7,
  CR2-2, CR2-4, XR1-10, XR1-11, XR2-4, XR2-5): the pilot ran `set` once on a file with no `[pyramid]` and
  it wrote a file that reads back; stay deferred.
- B, the target point of the check (CR1-5, CR1-6, XR1-9, XR2-2, XR2-3): not met; stay deferred.
- C, the review point (SR1-12, XR1-6, CR2-3, XR3-5, XR3-6, XR3-7, CR3-2, CR3-3, DR3-3, XR4-2, XR4-3,
  CR4-2, CR4-3, DR4-1): met (item 7); a candidate ticket after 5.4, placed in the plan only by a decision
  record with the person.
- D, the target data and detection (XR1-8, XR1-12, XR1-13): not met; stay deferred.

**Deferred in this ticket:** SR2-10 and CR1-7 (the pilot tests write the shared suite list files),
CR1-6, XR1-8 (the pin `d30e1798` must be on origin before the release workflow runs: push main),
CR2-3 (the fake cargo markers), XR3-1 (no test sees the CR strip of the journal reader).

**Agent decisions to overrule at the close:** the `table_props` module of its own; coverage commits for
tests that pass on the code; `[suites.release]` with every test; the target written by `stapel pyramid
set`; the baseline as no criterion (SR1-3); the config step first (SR1-5); the lock and held mark as
Design (SR1-7); the release run recorded in Review before the close (SR2-8); the pilot test tied to the
program target (SR2-9).
