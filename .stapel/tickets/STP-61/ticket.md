# STP-61 — Kinds in the Test plan

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2d (ledger 2026-11-26 and 2026-11-28); ticket 5 of
`.stapel/features/test-pyramid.md`, requirements R9 and R10.

### Frame

**Problem.** STP-57 gave a project a target pyramid and a guard in `stapel check`, but the guard sees a
worse pyramid only after the code is built. A ticket's Test plan does not say which kind of test it adds,
so neither the ticket lint nor the spec review can see before code that a ticket moves the pyramid away
from its target.

**Plan item:** 5.2d.

**Risk tags:** `interface` (the `### Kinds` table of the Test plan, new lines of `stapel lint`, the spec
pack of `stapel review start`, the spec reviewer's instructions).

**Non-goals.** Suites and CI runs (ticket 6); the proposed target and the review of a changed target
(ticket 7); the target of this repository (ticket 8); kinds in this repository's own lint
`ticket_drift.rs`; a check that a built test has the kind its ticket planned; time per kind; `--json`.

**Promise (closed list).**

1. Kinds table: a ticket names the kind of each planned test in a table `### Kinds` under `## Test plan`
   with the header `| Level | Technique | Tests |`; a level and a technique are names of the active rule
   file of `test-kinds` with the project's additions.
2. Lint: when the project has `[pyramid.target]` and the ticket is open, `stapel lint KEY` fails (exit 1)
   on a missing Kinds table, on a test named in a Test plan table and in no Kinds row, on a level or a
   technique that the rule file does not know, on a Kinds row with no test, and on a test in two Kinds
   rows. A project with no target and a closed ticket give the same result as before. A bad target exits
   2 (STP-57); a bad baseline fails (exit 1); tests that cannot be counted (a missing grammar library of
   the runner's language) give a warning, and the table checks still run. The count of the Kinds rule
   stores no index cache.
3. Departure: the pyramid after the ticket is the tests that `stapel pyramid` counts in the working
   tree, plus each Kinds test that is not among them. When a level's distance from its target range after
   the ticket is larger than its distance in the baseline `<guards dir>/pyramid.toml` (no tolerance), the
   lint fails unless the ticket has a dated Decision line `- YYYY-MM-DD: Decision (pyramid, <level>): `
   with a reason, outside a code block, for each such level. With no baseline the lint compares with the
   counted tests.
4. Spec pack: `stapel review start KEY --stage spec` writes a spec `pack.md` with the ticket path and a
   pyramid section: the target, the shares and distances of the baseline and after the ticket, the
   departing levels and the kinds of the planned tests; with no target, or tests that cannot be counted,
   the section says so. It changes no file but its pack, needs no base commit and no clean tree; with
   `--round`, and for a ticket that a code round refuses, it is refused. The skill names the Kinds table
   and the command before the spec review, and `spec-reviewer.md` names the comparison.

Not promised: a built test whose kind by the rules differs from the kind its Kinds row names; kinds of a
closed ticket; the time and the build cost of counting the tests (SR1-12, deferred; its index write
part is AC-20, XR2-4).

**Prior art.** STP-57 (target, baseline, distance), STP-55 and STP-59 (review packs), STP-58 (test names
from the last cell of a row), STP-51 to STP-54 (kinds and rule files).

**Size.** About 450 source and 800 test lines. Route: full, auto (risk tags).

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-08: Decision (scope, the human): this ticket is ticket 5 of 5.2d, taken while STP-60 (5.3
  ticket 3) is open; ticket 4 of 5.3 waits for the places block of STP-60.
- 2026-12-08: Decision (kind form, the human, recommended): a table `### Kinds` with `| Level | Technique
  | Tests |`, one row per kind; the Tests cell stays last for `ticket_drift.rs`. Rejected: a Kind column in
  the Category table; a mark after each test name.
- 2026-12-08: Decision (scope of the rule, the human, recommended): kinds are required only in a project
  with `[pyramid.target]`, and only in open tickets. Rejected: in every open ticket; in closed tickets too.
- 2026-12-08: Decision (departure, the human, recommended): any growth of a level's distance against the
  baseline needs a Decision; the tolerance stays with the guard. Rejected: growth beyond the tolerance.
- 2026-12-08: Decision (spec pack, the human, recommended): `stapel review start KEY --stage spec` writes
  a spec pack file. Rejected: a block that `stapel pyramid --ticket KEY` prints into the prompt.
- 2026-12-08: Assumption: the shares are taken over the tests with a level, as in STP-57; a planned test
  counts once even when several tables name it.
- 2026-12-08: Decision (SR1-1, agent): a Kinds name and a Test plan name are the same test only when they
  are equal byte for byte; a ticket writes each test in one form. Rejected: matching the cargo forms of
  one test, which the lint of this repository already keeps equal across tables.
- 2026-12-08: Decision (SR1-2, SR1-3, agent): a planned test is already counted when the counted tests of
  the working tree hold it under any of its name forms, as `stapel lint` forms them; no HEAD check, so a
  written but uncommitted test counts once, and a junit project works when `stapel pyramid` can count it.
- 2026-12-08: Decision (SR1-12, agent): the cost of counting the tests in the lint and the spec pack is
  outside the promise and deferred to the Summary.

## Spec

Terms (the others are those of STP-57: pyramid, share, distance, target, baseline):

- **Kinds table**: the first table under a heading `### Kinds` inside `## Test plan` whose header row is
  `| Level | Technique | Tests |`; each row names one level, one technique and, in backticks, its tests.
- **Planned test**: a test name in backticks with `::` in the `Test` or `Tests` column of a table inside
  `## Test plan`, Kinds table included, read as `stapel lint` reads test columns; two names are one test
  only when they are equal byte for byte.
- **Counted tests**: the tests that `stapel pyramid` counts in the working tree; a planned test is among
  them when one of its name forms, as `stapel lint` forms them, is the name of a counted test.
- **Known names**: the levels and techniques of the rule file of the project's runner, with the project's
  additions in `stapel.toml` (STP-54).
- **Pyramid after the ticket**: the counted tests, plus one test of its Kinds level for each planned test
  of the Kinds table that is not among the counted tests.
- **Reference pyramid**: the baseline in the working tree; with no baseline file, or one whose counts sum
  to 0, the counted tests.
- **Departing level**: a level whose distance in the pyramid after the ticket is larger than its distance
  in the reference pyramid, compared exactly as in STP-57 (a pyramid of 0 tests with a level has distance
  0 at every level).
- **Pyramid Decision**: a line of `ticket.md`, outside a fenced code block, that starts with
  `- YYYY-MM-DD: Decision (pyramid, <level>): ` followed by text that is not only white space.
- **Kinds rule**: the lint checks AC-1 to AC-3, AC-5, AC-7, AC-12 to AC-15, which run only when the
  project has a target (read with the refusals of STP-57 AC-2) and the ticket is open. Their lines come
  after the lines the lint printed before, in the order AC-3, AC-1, AC-2, AC-12, AC-13, AC-5, each kind of
  line in the order of the ticket text.

| № | Criterion | Test |
|---|---|---|
| AC-3 | IF `## Test plan` has no Kinds table THEN `stapel lint` prints `<KEY>: the Test plan has no Kinds table`, runs no other Kinds check and exits 1. | `plan_kinds::kinds_table_missing` |
| AC-1 | IF a planned test is in no row of the Kinds table THEN `stapel lint` prints `<KEY>: <test> has no kind in the Kinds table` and exits 1. | `plan_kinds::test_without_kind` |
| AC-2 | IF a Kinds row names a level or a technique that is not a known name THEN `stapel lint` prints `<KEY>: Kinds row <level> <technique>: unknown level <level>`, then `<KEY>: Kinds row <level> <technique>: unknown technique <technique>`, each when its name is unknown, and exits 1. | `plan_kinds::unknown_kind` |
| AC-12 | IF a Kinds row names no test THEN `stapel lint` prints `<KEY>: Kinds row <level> <technique> names no test` and exits 1. | `plan_kinds::row_without_test` |
| AC-13 | IF one test is in two Kinds rows THEN `stapel lint` prints `<KEY>: <test> has two kinds` once and exits 1. | `plan_kinds::test_of_two_kinds` |
| AC-4 | WHEN the project has no `[pyramid.target]`, or the ticket is closed THE `stapel lint` runs no Kinds rule, and its output and exit code are those of the same ticket without a Kinds table, also when `[pyramid] tolerance` is bad. | `plan_kinds::no_target_no_rule`, `plan_kinds::tolerance_without_target` |
| AC-5 | IF a level is a departing level and the ticket has no pyramid Decision of that level THEN `stapel lint` prints `<KEY>: level <level> moves away from its target: distance <a> after the ticket, <b> before; add a dated Decision (pyramid, <level>) with its reason` (one decimal) and exits 1. | `plan_kinds::departure_needs_decision` |
| AC-6 | WHEN each departing level has a pyramid Decision THE lint prints no line of AC-5; a Decision of a level that does not depart is no fault. | `plan_kinds::decision_allows_departure` |
| AC-7 | IF the tests cannot be counted (a missing grammar library of the runner's language, cargo or junit) THEN `stapel lint` prints `warning: <KEY>: pyramid not counted: <reason>` on stderr, runs the table checks and no check of AC-5. | `plan_kinds::count_fault_warns` |
| AC-14 | IF the baseline is bad (the cases of STP-57 AC-10) THEN `stapel lint` prints `<KEY>: bad baseline <path>: <reason>`, runs no check of AC-5 and exits 1. | `plan_kinds::bad_baseline_fails` |
| AC-15 | IF the target is bad (the cases of STP-57 AC-2) and the ticket is open THEN `stapel lint` exits 2 with the refusal line of STP-57 AC-2 and prints nothing on stdout. | `plan_kinds::bad_target_refused` |
| AC-8 | WHEN `stapel review start [KEY] --stage spec` runs on an open ticket THE command writes `.stapel/scratch/review/<KEY>-spec/pack.md` with the line `ticket: .stapel/tickets/<KEY>/ticket.md`, prints `pack: .stapel/scratch/review/<KEY>-spec/pack.md` and exits 0, also with uncommitted changes and no base commit; `ticket.md`, `findings.jsonl` and the other folders under `.stapel/scratch/review/` are unchanged byte for byte, and no `tree` folder is made; with a target, no file outside the spec folder is written, the index cache included. | `spec_pack::writes_spec_pack`, `spec_pack::target_pack_files` |
| AC-9 | WHEN the project has a target and the tests are counted THE spec pack holds a section `## Pyramid` with one line `<level> <low>-<high> reference <r> distance <rd> after <a> distance <ad>` per level of the rule file in its order (shares and distances in points with one decimal), the line `departs: <level>, <level>` (or `departs: none`), and one line `planned <level> <technique>: <tests>` per Kinds row in table order. | `spec_pack::pyramid_lines` |
| AC-16 | WHEN the project has no target THE section `## Pyramid` holds the one line `no target in stapel.toml`; WHEN the tests cannot be counted it holds `pyramid not counted: <reason>` and the `planned` lines; WHEN the baseline is bad the reason is `bad baseline <path>: <reason>`, and WHEN the target is bad it is the refusal of STP-57 AC-2. | `spec_pack::pyramid_unknown`, `spec_pack::pyramid_faults`, `spec_pack::tolerance_without_target_pack` |
| AC-10 | IF `--stage spec` comes with `--round` THEN `stapel review start` prints `stapel: --round is not used with --stage spec`, exits 2 and writes nothing; IF `--stage` has another value than `code` or `spec` THEN the argument parser refuses it with exit 2; `--stage code` or no `--stage` works as before and needs `--round`. | `spec_pack::round_with_spec_refused` |
| AC-17 | IF the ticket is closed, legacy, or its Spec has no criteria THEN `stapel review start --stage spec` prints the same refusal line and exits with the same code as `--round 1` on that ticket in a clean tree with a base commit, and writes nothing. | `spec_pack::ticket_refusals` |
| AC-11 | WHEN `stapel init` installs the process THE skill holds, in rule 3, the sentence `When the project has [pyramid.target], the Test plan has a table ### Kinds with the columns Level, Technique and Tests that names the kind of each planned test.` and, in rule 4, `Before the spec review, run stapel review start KEY --stage spec and give the reviewer the path of the pack.` | `spec_pack::skill_text` |
| AC-18 | WHEN `stapel init` installs the agents THE `stapel-spec-reviewer` instructions hold the sentence `Read the ## Pyramid section of the spec pack: report each level on the departs: line that has no dated Decision (pyramid, <level>) line in the ticket, and each Kinds row whose level does not fit the test file that the Plan puts its tests in.` | `spec_pack::reviewer_text` |
| AC-19 | WHEN `stapel review start [KEY] --round N` starts a code round THE folder `.stapel/scratch/review/<KEY>-spec/` is removed, with the old round copies; `--round merge` leaves it. | `spec_pack::code_round_removes_spec_pack` |
| AC-20 | WHEN `stapel lint` counts the tests for the Kinds rule THE count stores no index cache; a lint run of an open ticket with a target and no base commit leaves `.stapel/index/` absent. | `plan_kinds::lint_count_stores_no_index` |
| AC-21 | IF the project has `[pyramid.target]` and the rule file of its runner or the runner cannot be read THEN `stapel lint` of an open ticket exits 2 with the refusal line that `stapel check` prints for it and prints nothing on stdout. | `plan_kinds::bad_rules_refused` |
| AC-22 | WHEN the project has no `[pyramid.target]` THE spec pack holds `no target in stapel.toml` also when the rule file or the runner cannot be read. | `spec_pack::bad_rules_without_target_pack` |
| AC-23 | WHEN two levels depart THE lint prints one AC-5 line per level in the order of the rule file, and the spec pack holds `departs: <level>, <level>` in the same order. | `plan_kinds::two_departing_levels`, `spec_pack::two_departing_levels_pack` |
| AC-24 | WHEN the tests are counted with a grammar library (no `pyramid not counted` line) THE lint and the spec pack store no index cache. | `plan_kinds::counted_lint_stores_no_index`, `spec_pack::counted_pack_stores_no_index` |
| AC-25 | IF a Kinds row has an empty level or technique cell THEN `stapel lint` prints `<KEY>: a Kinds row has an empty level` (or `an empty technique`) in place of the AC-2 line of that name, and exits 1. | `plan_kinds::empty_kind_cell` |
| AC-26 | IF `.stapel/scratch/review/<KEY>-spec` is a symbolic link THEN `stapel review start --stage spec` prints `stapel: .stapel/scratch/review/<KEY>-spec is a symbolic link`, exits 2 and writes nothing. | `spec_pack::symlinked_spec_folder_refused` |
| AC-27 | WHEN a code round starts THE `<KEY>-spec` folders of closed tickets are removed, as their round copies are. | `spec_pack::closed_ticket_spec_folders_removed` |

## Test plan

Integration tests in two new files `crates/stapel-cli/tests/plan_kinds.rs` and
`crates/stapel-cli/tests/spec_pack.rs`. The fixtures are git repositories in a temporary folder with the
fake cargo and grammar libraries of `pyramid_target.rs`, a `stapel.toml` with `[pyramid.target]` and
`[guards] dir`, and open tickets with a Test plan; no test runs a nested cargo build. Light tests: `stapel
cargo test -j 4 -p stapel-cli --test plan_kinds --test spec_pack -- --test-threads=4`; before each GREEN
also `--test ticket_drift` (the ticket lint) and `--test fixtures` (the private-data test).

| Category | Cases | Tests |
|---|---|---|
| Missing table | no `### Kinds`; a `### Kinds` table with another header; the Kinds table under another `##` section | `plan_kinds::kinds_table_missing` |
| No kind | a test in the Category table and in no Kinds row; a test in the Inputs table only; one test as `a::b` in the Category table and as `x::a::b` in the Kinds row | `plan_kinds::test_without_kind` |
| Unknown kind | level `huge`; technique `fuzz`; both in one row (two lines, level first); a level that only a project rule of `stapel.toml` adds: known | `plan_kinds::unknown_kind` |
| Row with no test | a row with `—` for tests; a row whose cell has a name with no `::` | `plan_kinds::row_without_test` |
| Two kinds | one test in two rows; one test twice in one row: no fault | `plan_kinds::test_of_two_kinds` |
| Rule off | no target with a Kinds fault; a closed ticket with a Kinds fault and a bad target; output and exit code equal to the ticket with no Kinds table | `plan_kinds::no_target_no_rule` |
| Departure | `unit = [70, 100]`, baseline 7 unit 3 system, 2 planned system tests; a planned test that the working tree holds uncommitted counts once; a level inside its range after the ticket; a baseline of all 0 with 10 unit tests counted | `plan_kinds::departure_needs_decision` |
| Decision | a Decision for the level; one for another level; one with no date; one in the form `Decision (pyramid):`; one inside a fenced code block; one whose reason is white space; one for a level that does not depart | `plan_kinds::decision_allows_departure` |
| Count fault | the grammar library missing, with a Kinds fault that is still printed; a junit project whose TypeScript grammar library is missing | `plan_kinds::count_fault_warns` |
| Bad baseline | a baseline `unit = -1`; one that is not TOML | `plan_kinds::bad_baseline_fails` |
| Bad target | `unit = [60, 40]`; an unknown level `huge = [0, 10]` | `plan_kinds::bad_target_refused` |
| Spec pack | an open ticket with an uncommitted `ticket.md` and no base commit; the review folder of round 1 kept; `ticket.md` and `findings.jsonl` byte for byte; no `tree` | `spec_pack::writes_spec_pack` |
| Pyramid lines | a target with one departing level; with none; no baseline | `spec_pack::pyramid_lines` |
| Pyramid unknown | no target; no grammar library | `spec_pack::pyramid_unknown` |
| Round with spec | `--stage spec --round 1`; `--stage x`; `--stage code` with no `--round`; `--stage code --round 1` | `spec_pack::round_with_spec_refused` |
| Ticket refusals | a closed ticket; a legacy ticket; a Spec with no criteria; each compared with `--round 1` | `spec_pack::ticket_refusals` |
| Skill text | the installed skill | `spec_pack::skill_text` |
| Reviewer text | the installed `stapel-spec-reviewer` | `spec_pack::reviewer_text` |
| Tolerance with no target (fix XR1-1) | `[pyramid] tolerance = 200` and no `[pyramid.target]`: output and exit code as with no `[pyramid]` | `plan_kinds::tolerance_without_target` |
| Pack faults (fix CR1-1, DR-1) | a baseline `unit = -1`; a target `unit = [60, 40]`; each with a Kinds row | `spec_pack::pyramid_faults` |
| Pack files with a target (fix XR1-2) | a target fixture with no `.stapel/index/`: the snapshot after the spec pack differs only in the spec folder | `spec_pack::target_pack_files` |
| Spec folder removed (fix CR1-4) | a spec pack, then `--round 1`: the spec folder is gone; a spec pack, then `--round merge` refused or run: the spec folder stays | `spec_pack::code_round_removes_spec_pack` |
| Tolerance with no target in the pack (fix XR2-1) | `[pyramid] tolerance = 200` and no `[pyramid.target]`: the section holds the one line `no target in stapel.toml` | `spec_pack::tolerance_without_target_pack` |
| Lint stores no index (fix XR2-4) | a target, a counted test with a grammar library, an open ticket with no base commit and no `.stapel/index/`: after `stapel lint` the folder is absent | `plan_kinds::lint_count_stores_no_index` |
| Bad rules with a target (fix XR1-3, XR2-2, CR3-1, XR3-1) | a target and `[pyramid] level` with a bad rule; a target and `runner = "junit"` with no junit rule file | `plan_kinds::bad_rules_refused` |
| Bad rules with no target (fix CR3-1, XR3-1) | no target and a bad project rule: the pack section is `no target in stapel.toml` | `spec_pack::bad_rules_without_target_pack` |
| Two departing levels (fix XR1-4) | `unit = [70, 100]`, `e2e = [5, 100]`, planned system tests: two AC-5 lines in rule-file order | `plan_kinds::two_departing_levels` |
| Two departing levels in the pack (fix XR1-4) | the same fixture: `departs: unit, e2e` | `spec_pack::two_departing_levels_pack` |
| Counted lint stores no index (fix XR3-2) | the AC-20 fixture; stderr has no `pyramid not counted` line | `plan_kinds::counted_lint_stores_no_index` |
| Counted pack stores no index (fix CR2-3) | a target, a grammar library, no `.stapel/index/`: the pack has `departs:` and the folder stays absent | `spec_pack::counted_pack_stores_no_index` |
| Empty kind cell (fix XR1-7) | a row with an empty level; one with an empty technique | `plan_kinds::empty_kind_cell` |
| Symbolic link spec folder (fix XR2-3) | `ABC-1-spec` a symbolic link to another folder: refused, the target folder unchanged | `spec_pack::symlinked_spec_folder_refused` |
| Closed tickets' spec folders (fix XR2-3) | a closed ticket with `-spec` and `-r1` folders, then `--round 1` of an open ticket: both removed | `spec_pack::closed_ticket_spec_folders_removed` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| system | example | `plan_kinds::kinds_table_missing`, `plan_kinds::test_without_kind`, `plan_kinds::unknown_kind`, `plan_kinds::row_without_test`, `plan_kinds::test_of_two_kinds`, `plan_kinds::no_target_no_rule`, `plan_kinds::departure_needs_decision`, `plan_kinds::decision_allows_departure`, `plan_kinds::count_fault_warns`, `plan_kinds::bad_baseline_fails`, `plan_kinds::bad_target_refused`, `spec_pack::writes_spec_pack`, `spec_pack::pyramid_lines`, `spec_pack::pyramid_unknown`, `spec_pack::round_with_spec_refused`, `spec_pack::ticket_refusals`, `plan_kinds::tolerance_without_target`, `spec_pack::pyramid_faults`, `spec_pack::target_pack_files`, `spec_pack::code_round_removes_spec_pack`, `spec_pack::tolerance_without_target_pack`, `plan_kinds::lint_count_stores_no_index`, `plan_kinds::bad_rules_refused`, `spec_pack::bad_rules_without_target_pack`, `plan_kinds::two_departing_levels`, `spec_pack::two_departing_levels_pack`, `plan_kinds::counted_lint_stores_no_index`, `spec_pack::counted_pack_stores_no_index`, `plan_kinds::empty_kind_cell`, `spec_pack::symlinked_spec_folder_refused`, `spec_pack::closed_ticket_spec_folders_removed` |
| system | golden | `spec_pack::skill_text`, `spec_pack::reviewer_text` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| Kinds table | Markdown table | 1 row / one row per test | no table: fault | another header: no Kinds table; an unknown name: fault | names byte for byte | `plan_kinds::kinds_table_missing`, `plan_kinds::unknown_kind` |
| Kinds row | Markdown row | 1 test / any | no test: fault | a test of two rows: fault | names byte for byte | `plan_kinds::row_without_test`, `plan_kinds::test_of_two_kinds` |
| pyramid Decision | Markdown line | — | a white-space reason: does not count | no date, another level, another form, inside a code block: does not count | the level byte for byte | `plan_kinds::decision_allows_departure` |
| `review start --stage` | `code` or `spec` | — | absent: `code` | another value: refused by the argument parser, exit 2 | — | `spec_pack::round_with_spec_refused` |
| `review start --round` with `--stage spec` | — | — | absent: allowed | present: refused | — | `spec_pack::round_with_spec_refused` |
| `[pyramid.target]` | table (STP-57) | — | absent: no Kinds rule | bad: exit 2 (STP-57 AC-2) | — | `plan_kinds::no_target_no_rule`, `plan_kinds::bad_target_refused` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| guards folder | no `pyramid.toml` | the reference pyramid is the counted one | `spec_pack::pyramid_lines` |
| guards folder | a bad `pyramid.toml` | lint fault, exit 1 | `plan_kinds::bad_baseline_fails` |
| guards folder | a baseline of all 0 | the reference pyramid is the counted one | `plan_kinds::departure_needs_decision` |
| grammar library | missing | warning; table checks still run | `plan_kinds::count_fault_warns` |
| git | a planned test written in the working tree, not committed | counted once | `plan_kinds::departure_needs_decision` |
| git | uncommitted `ticket.md`, no base commit at the spec review | read from the working tree | `spec_pack::writes_spec_pack` |
| junit runner | the TypeScript grammar library missing | warning of AC-7 | `plan_kinds::count_fault_warns` |
| junit runner | no report | counted from the test files, as `stapel pyramid` counts them | not promised |
| junit runner | a report | counted as `stapel pyramid` counts it | not promised |
| ticket state | closed, legacy | no Kinds rule; spec pack refused | `plan_kinds::no_target_no_rule`, `spec_pack::ticket_refusals` |

**Review Focus:** a planned test whose name forms match two counted tests (`plan_kinds::departure_needs_decision`);
a target level that the rule file does not have after a project rule removes it (refused by STP-57 AC-2,
`plan_kinds::bad_target_refused`); a Kinds table with a level column in another letter case
(`plan_kinds::unknown_kind`).

**Author self-check.** Done on 2026-12-08, again after spec review round 1 and after code review round
3: each promise item maps to a criterion (1: AC-1, AC-2, AC-3; 2: AC-1 to AC-4, AC-7, AC-12 to AC-15,
AC-20, AC-21, AC-24, AC-25; 3: AC-5, AC-6, AC-23; 4: AC-8 to AC-11, AC-16 to AC-19, AC-22, AC-24,
AC-26, AC-27).

## Design

### Facts

- F-1: `crates/stapel-cli/src/lint.rs` `run` resolves one ticket, reads test names from the `Test` and
  `Tests` columns of every headed table (`table_names`) and from the Plan, and exits 0, 1 or 2.
- F-2: `crates/stapel-cli/src/pyramid.rs` has `read_target`, `has_target`, `distance_of`, `level_for` and
  `read_baseline`; `run` and `guard` count the levels inline from `index::compiled_tests` or
  `index::junit_tests`.
- F-3: `crates/stapel-cli/src/review.rs` `start` takes `--round N|merge`, copies the tree and writes
  `pack.md` under `.stapel/scratch/review/<KEY>-r<N>/`; it refuses uncommitted changes.
- F-4: `crates/stapel-cli/assets/agents/spec-reviewer.md` reads the ticket and the coverage taxonomy; it
  has no pack.

### Shape

- `crates/stapel-cli/src/pyramid.rs`: `counted_tests(top, junit)` and `counts_of(kinds, tests)` shared by
  `guard` and the new code; `known_names(top)`; `target_or_refusal(top)`; `pub(crate)` on `distance_of`,
  `read_baseline`, `shown_distance`, `level_for` and `runner_of`.
- `crates/stapel-cli/src/plan_kinds.rs` (new): the Kinds table parse, the planned tests, the pyramid after
  the ticket, the departing levels and the Decision lines; used by `lint::run` and the spec pack.
- `crates/stapel-cli/src/lint.rs`: the Kinds rule after the existing checks.
- `crates/stapel-cli/src/review.rs`, `main.rs`: `--stage`, the spec pack.
- `crates/stapel-cli/assets/skill.md`, `assets/agents/spec-reviewer.md`: the text of AC-11; `stapel init`
  installs it here.

### Decisions (before the build)

- 2026-12-08, agent (SR1-7): `lint::run` reads the target with `read_target`, not `has_target`, so a bad
  target is refused (AC-15) and not read as no target; for a closed ticket it does not read the target.
- 2026-12-08, agent (SR1-10): the spec pack is a branch of `review::start` before the dirty-tree check,
  the base checks, `remove_old_copies`, `copy_head` and `review_block::write`; it writes only its own
  `pack.md`.
- 2026-12-08, agent (SR1-2): a planned test is among the counted tests when `forms_of` of a counted test
  holds its name; the HEAD `exists` check is not used.

### Decisions (as built)

- 2026-12-08, agent: `plan_kinds.rs` holds `kinds_table`, `planned_tests`, `same_test` (byte equality),
  `moves(top, text)` with `MovesFault::Count` and `MovesFault::Baseline`, `departures` and
  `has_decision(text, level)` (fences of three backticks or tildes); the lint and the spec pack both take
  their numbers from `moves` and `departures`, so they cannot differ.
- 2026-12-08, agent (step 2): the first GREEN matched names by a `::` suffix, against SR1-1; the step was
  rebuilt as one RED and one GREEN with byte equality.
- 2026-12-08, agent (step 6): the planned `counts(top, kinds)` became `counted_tests` and `counts_of`,
  because `moves` needs the counted tests as well as their counts.
- 2026-12-08, agent (step 8): `moves` reads the baseline before it counts, so a bad baseline fails even
  when the count fails; a baseline that is a folder or a symbolic link is bad, as in STP-57.
- 2026-12-08, agent (step 8, spec change AC-7): a junit project with no report is counted from its test
  files and gives no warning; AC-7 now names a missing grammar library of the runner's language, and the
  junit case of its test is a missing TypeScript grammar library.
- 2026-12-08, agent (step 10): `--stage` is a value enum `code` or `spec`; clap requires `--round` unless
  `--stage spec`; `start_spec` runs before the dirty-tree check and refuses closed, legacy and unreadable
  tickets with the lines of a code round.
- 2026-12-08, agent (step 11): the step 10 RED was rebuilt to give `writes_spec_pack` a Spec with one
  criterion, because AC-17 refuses a Spec with none.
- 2026-12-08, agent (step 12): `review::pyramid_section(top, text)`; the `planned` line joins the names
  with `, ` without backticks; a bad baseline shows `pyramid not counted: bad baseline <path>: <reason>`
  and the planned lines, a case no test checks.
- 2026-12-08, agent (step 5): `no_target_no_rule` passed before any code and is one coverage commit.
- 2026-12-08, agent (step 14, XR1-1): `target_or_refusal` returns no target before `read_target` when
  `[pyramid.target]` is absent; `stapel check` and `stapel pyramid` still refuse a bad tolerance alone.
- 2026-12-08, agent (step 15, CR1-1, DR-1): one coverage commit; a first build refused a bad target in
  the spec pack with exit 2, against AC-16, and was reset before the coverage commit.
- 2026-12-08, agent (step 16, XR1-2): `index::build_with(top, incremental, store)`; `compiled_tests`,
  `junit_tests`, `counted_tests` and `moves` take `store`; only the spec pack passes `false`.
- 2026-12-08, agent (step 17, CR1-4): `remove_old_copies` also removes `<KEY>-spec`; `--round merge` does
  not call it.
- 2026-12-08, agent (step 18, XR2-1): `plan_kinds::moves` calls `target_or_refusal` first and returns no
  target when it says so, so the lint and the spec pack agree on a bad tolerance with no target.
- 2026-12-08, agent (step 19, XR2-4): the Kinds rule of `lint::run` calls `moves` with `store` false; the
  radius warnings of STP-59 still build and store the index on their own.
- 2026-12-08, agent (step 20): `target_or_refusal` returns no target before it reads the runner or the rule
  file; with a target it refuses their errors with `?`. `runner_of` takes any runner name and treats a
  name other than `junit` as cargo, so "the runner cannot be read" is tested as `runner = "junit"` with no
  junit rule file.
- 2026-12-08, agent (steps 21, 22): coverage commits; the tests passed before any code.
- 2026-12-08, agent (step 23): the empty-cell lines replace the AC-2 line of that cell; `--round` with
  `--stage code` is required by the argument parser only.
- 2026-12-08, agent (step 24): `start_spec` refuses a symbolic link `<KEY>-spec` before it creates any
  folder; `remove_old_copies` removes `<X>-spec` of the reviewed ticket and of closed tickets.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `plan_kinds::test_without_kind` |
| AC-2 | `plan_kinds::unknown_kind` |
| AC-3 | `plan_kinds::kinds_table_missing` |
| AC-4 | `plan_kinds::no_target_no_rule`, `plan_kinds::tolerance_without_target` |
| AC-5 | `plan_kinds::departure_needs_decision` |
| AC-6 | `plan_kinds::decision_allows_departure` |
| AC-7 | `plan_kinds::count_fault_warns` |
| AC-8 | `spec_pack::writes_spec_pack`, `spec_pack::target_pack_files` |
| AC-9 | `spec_pack::pyramid_lines` |
| AC-10 | `spec_pack::round_with_spec_refused` |
| AC-11 | `spec_pack::skill_text` |
| AC-12 | `plan_kinds::row_without_test` |
| AC-13 | `plan_kinds::test_of_two_kinds` |
| AC-14 | `plan_kinds::bad_baseline_fails` |
| AC-15 | `plan_kinds::bad_target_refused` |
| AC-16 | `spec_pack::pyramid_unknown`, `spec_pack::pyramid_faults`, `spec_pack::tolerance_without_target_pack` |
| AC-17 | `spec_pack::ticket_refusals` |
| AC-18 | `spec_pack::reviewer_text` |
| AC-19 | `spec_pack::code_round_removes_spec_pack` |
| AC-20 | `plan_kinds::lint_count_stores_no_index` |
| AC-21 | `plan_kinds::bad_rules_refused` |
| AC-22 | `spec_pack::bad_rules_without_target_pack` |
| AC-23 | `plan_kinds::two_departing_levels`, `spec_pack::two_departing_levels_pack` |
| AC-24 | `plan_kinds::counted_lint_stores_no_index`, `spec_pack::counted_pack_stores_no_index` |
| AC-25 | `plan_kinds::empty_kind_cell` |
| AC-26 | `spec_pack::symlinked_spec_folder_refused` |
| AC-27 | `spec_pack::closed_ticket_spec_folders_removed` |

## Plan

Route: full (tag `interface`), auto.

1. Missing table (AC-3; test `plan_kinds::kinds_table_missing`): the RED adds the test file and the test;
   the GREEN adds `plan_kinds.rs` with the Kinds table parse, and the Kinds rule in `lint::run` when the
   target is set and the ticket is open.
2. No kind (AC-1; test `plan_kinds::test_without_kind`): the RED adds the test; the GREEN reads the
   planned tests and reports those in no Kinds row.
3. Unknown kind (AC-2; test `plan_kinds::unknown_kind`): the RED adds the test; the GREEN checks the
   Kinds names against the known names.
4. Row faults (AC-12, AC-13; tests `plan_kinds::row_without_test`, `plan_kinds::test_of_two_kinds`): the
   RED adds the two tests; the GREEN reports a row with no test and a test of two rows.
5. Rule off (AC-4; test `plan_kinds::no_target_no_rule`): one coverage commit when the test passes
   before any code, else a RED and a GREEN that keep the rule off.
6. Departure (AC-5; test `plan_kinds::departure_needs_decision`): the RED adds the test; the GREEN factors
   `counts` out of `pyramid.rs`, builds the pyramid after the ticket and the reference pyramid, and
   reports each departing level.
7. Decision (AC-6; test `plan_kinds::decision_allows_departure`): the RED adds the test; the GREEN reads
   the pyramid Decision lines outside code blocks.
8. Count and baseline faults (AC-7, AC-14; tests `plan_kinds::count_fault_warns`,
   `plan_kinds::bad_baseline_fails`): the RED adds the two tests; the GREEN warns on a count that failed
   and fails a bad baseline.
9. Bad target (AC-15; test `plan_kinds::bad_target_refused`): the RED adds the test; the GREEN refuses a
   bad target with exit 2.
10. Spec pack (AC-8, AC-10; tests `spec_pack::writes_spec_pack`, `spec_pack::round_with_spec_refused`):
    the RED adds the test file and the two tests; the GREEN adds `--stage` and writes the spec pack with
    the ticket path.
11. Ticket refusals (AC-17; test `spec_pack::ticket_refusals`): one coverage commit when the test passes
    before any code, else a RED and a GREEN.
12. Pyramid section (AC-9, AC-16; tests `spec_pack::pyramid_lines`, `spec_pack::pyramid_unknown`): the RED
    adds the two tests; the GREEN writes the `## Pyramid` section.
13. Process text (AC-11, AC-18; tests `spec_pack::skill_text`, `spec_pack::reviewer_text`): the RED adds
    the two tests; the GREEN changes `skill.md` and `agents/spec-reviewer.md` in the assets and runs
    `stapel init` in this repository.
14. Fix (XR1-1; AC-4; test `plan_kinds::tolerance_without_target`): the RED adds the test; the GREEN makes
    the lint read the target only when `[pyramid.target]` exists, so a bad tolerance alone changes nothing.
15. Fix (CR1-1, DR-1; AC-16; test `spec_pack::pyramid_faults`): one coverage commit when the test passes
    before any code (the pack already prints these lines), else a RED and a GREEN.
16. Fix (XR1-2; AC-8; test `spec_pack::target_pack_files`): the RED adds the test; the GREEN counts the
    tests of the spec pack without storing the index cache.
17. Fix (CR1-4; AC-19; test `spec_pack::code_round_removes_spec_pack`): the RED adds the test; the GREEN
    removes `.stapel/scratch/review/<KEY>-spec/` when a code round starts, with the old round copies.
18. Fix (XR2-1; AC-16; test `spec_pack::tolerance_without_target_pack`): the RED adds the test; the GREEN
    makes `plan_kinds::moves` decide "no target" with `target_or_refusal`, as the lint does, so a bad
    tolerance with no target gives `no target in stapel.toml`.
19. Fix (XR2-4; AC-20; test `plan_kinds::lint_count_stores_no_index`): the RED adds the test; the GREEN
    makes the Kinds rule of `lint::run` count with `store` false.
20. Fix (XR1-3, XR2-2, CR3-1, XR3-1; AC-21, AC-22; tests `plan_kinds::bad_rules_refused`,
    `spec_pack::bad_rules_without_target_pack`): the RED adds the two tests; the GREEN makes
    `target_or_refusal` decide "no target" first and refuse an unreadable rule file or runner when a
    target exists, and makes `moves` call it before `runner_of` and `load`.
21. Coverage (XR1-4; AC-23; tests `plan_kinds::two_departing_levels`, `spec_pack::two_departing_levels_pack`):
    one coverage commit when both pass before any code, else a RED and a GREEN.
22. Coverage (XR3-2, CR2-3; AC-24; tests `plan_kinds::counted_lint_stores_no_index`,
    `spec_pack::counted_pack_stores_no_index`): one coverage commit when both pass before any code, else a
    RED and a GREEN.
23. Fix (XR1-7; AC-25; test `plan_kinds::empty_kind_cell`): the RED adds the test; the GREEN prints the
    empty-cell lines, removes the unreachable `--round is needed with --stage code` branch, and rewraps
    rule 3 of `assets/skill.md` (then `stapel init` here).
24. Fix (XR2-3; AC-26, AC-27; tests `spec_pack::symlinked_spec_folder_refused`,
    `spec_pack::closed_ticket_spec_folders_removed`): the RED adds the two tests; the GREEN refuses a
    symbolic link spec folder and removes the spec folders of closed tickets in `remove_old_copies`.

## Review

Full route. Spec review round 1 (stapel-spec-reviewer); `stapel-depends` once, before the build (STP-60
open then, no dependency); stapel-drift once before code review; code review rounds 1 to 4 with
stapel-reviewer and stapel-external-reviewer (Opus). Rounds 3 and 4 found no HIGH or MEDIUM; rounds 3 and
4 ran because the person chose to fix LOW groups after round 3. Last check at 5ad581a: pass, 1525 tests,
suite 859 s, with the case-sensitive TMPDIR. The fix steps 18 to 24 built after round 2 and round 3.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 0 | 9 | 5 | 0 | defer 1, patch 13 |
| code-review | 1 | drift, external, reviewer | 0 | 3 | 12 | 0 | defer 6, patch 9 |
| code-review | 2 | external, reviewer | 0 | 1 | 6 | 0 | defer 2, patch 5 |
| code-review | 3 | external, reviewer | 0 | 0 | 5 | 0 | defer 1, patch 4 |
| code-review | 4 | external, reviewer | 0 | 0 | 12 | 0 | defer 11, patch 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 5ad581a | 2026-12-08T17:55:04Z | cached 17, pass 3 |
<!-- stapel:review:end -->

## Summary

With `[pyramid.target]`, an open ticket's Test plan has a `### Kinds` table that names the level and the
technique of each planned test; `stapel lint` checks the table against the rule file, counts the tests of
the working tree with the planned ones, and fails on a level that departs further from its target band
unless the ticket has a dated `Decision (pyramid, <level>)`. `stapel review start KEY --stage spec` writes a
spec pack with a `## Pyramid` section for the spec reviewer; the skill and the spec reviewer's instructions
name both. The lint count and the pack store no index cache. 24 Plan steps (seven fix steps after code
review), steps 15, 21 and 22 as coverage commits.

Measures, from `stapel tokens` (output tokens):

| Ticket | Steps | Builder | Reviewer | External | Orchestrator | Wall time |
|---|---|---|---|---|---|---|
| STP-60 | 17 | 121 197 | 36 861 | 34 709 | 116 733 | 17 h 24 min |
| STP-61 | 24 | 190 629 | 31 295 | 51 650 | 136 093 | 10 h 43 min |

HIGH and MEDIUM inside-promise code review findings: 4 MEDIUM (CR1-1, XR1-1, XR1-2, XR2-1), against 4 in
STP-60; XR2-1 and the later LOWs CR3-1 and XR3-1 are one class (the lint and the pack decide "no target"
in different places). Better: shorter
wall time with more steps. Not better: builder tokens grew with the steps, and two fix rounds came from
LOW groups the person chose to fix.

For the person to decide at the close:

- Decisions by the agent: names compared byte for byte (SR1-1); counted tests are the working tree matched
  by `forms_of` (SR1-2, SR1-3); a bad target in the pack is `pyramid not counted: <refusal>`; an unknown
  runner name is cargo, so "the runner cannot be read" is a `junit` runner with no rule file (step 20).
- Deferred, outside the promise: SR1-12 (the time and the build cost of counting the tests).
- LOW, deferred by the person, one next ticket "shared Markdown table parser": CR1-2, CR2-1 (no space after
  `):`), CR1-3 (mixed fences), CR1-5 (indented lines), DR-2, CR2-2 (own table parser), DR-3 (first table
  only), CR3-2, CR4-4 (the test cell parsed twice, `\|`), XR1-5 (wrapped Decision), XR4-2 (rule 4 line
  length, double space), XR4-8 (the rule file read three times).
- LOW, deferred by the person: CR4-1, XR4-3 (a symbolic link `pack.md` inside the spec folder is
  followed); XR4-1, XR4-4, XR4-5, XR4-6, CR4-3, CR4-2 (test gaps and the order of baseline and count).
