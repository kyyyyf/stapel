# STP-59 — The tests of the radius that no Plan step names

## Description

Source: `docs/PLAN.md`, phase 5, item 5.3 (ledger 2026-12-04); ticket 2 of
`.stapel/features/blast-radius.md`, requirements R2 and R8 (its own measure); after STP-55, which put the
radius into `pack.md`.

### Frame

**Problem.** The section `## Blast radius` of `pack.md` lists every test that the diff reaches, and the
Plan steps name the tests the ticket runs at RED and GREEN. A reviewer must compare the two lists by hand
to see which reached tests the ticket does not exercise; for a change of `crates/stapel-core/src/brief.rs`
that is 76 test lines against the names of every step.

**Plan item:** 5.3.

**Risk tags:** `interface` (new lines of the section `## Blast radius` of `pack.md` and the new file `unnamed.md` of the round;
new warning lines of `stapel lint`).

**Non-goals.** A ticket lint failure for an unnamed test of the radius (it is a warning); the places block,
the brief (tickets 3 and 4); the merge pack; which test functions inside a reached test file the change
reaches (the radius gives files, `stapel q impact`); a radius more precise than `stapel q impact` (5.2f,
5.5); a change of `crates/stapel-cli/tests/ticket_drift.rs`, the lint of this repository (STP-58).

**Promise (closed list).**

1. `stapel review start KEY --round N` adds to the section `## Blast radius` a list of the test lines of
   the radius (kinds `unit`, `test`, `system`) whose file no Plan step names, after the radius lines, with
   their count.
2. The names of a Plan step are the backticked names with `::` of its test lists, read as `stapel lint`
   reads them (STP-28). A name names the file of a `test` or `system` line when it starts with a form of
   that path and `::`: the path itself for a script test, and no other form (CR1-2); else its stem or a
   cargo form (`<dir>/<stem>`, `<suffix>::<stem>`).
3. A name names the file of a `unit` line when its segment just before the test name, with a `tests`
   segment skipped, is the stem of that path, and the name either names no `test` or `system` line of the
   radius or has a `tests` segment just before the test name (CR1-1).
4. The list is cut at `[review] radius_lines` lines, as the radius lines are, with a `left out` line; the
   new file `unnamed.md` of the round holds the whole list; `radius.md` stays the output of `stapel q
   impact` (AC-2 of STP-55).
5. A ticket with no Plan step, or a Plan that names no test, lists every test line. A radius that is
   unknown for every path or has no test line gives no list; a radius unknown for some paths gives the
   list of the others after the unknown line.
6. `stapel lint [KEY]` of an open ticket with a ticket base computes the same list for the diff of the
   pack base (the merge base with the local base branch, else with `origin/<branch>` (XR2-3), else the
   ticket base) and HEAD and prints it as warning lines, cut the same way; its exit code and its other
   output do not change; `stapel review start` takes the same pack base. An unknown radius gives one warning line. A closed ticket or one with no base gets no
   radius line.
7. The reviewer and drift agent files of `stapel init` say what the list means.
8. The Summary records the measure of R8 against STP-53, the last closed ticket of similar size without
   the feature (as STP-55 did), with STP-55 beside it.

Not promised: tests named only in Spec, Proof or the Test plan; a test file named in a step by another
form; `unit` lines of `mod.rs`, `lib.rs` and `main.rs`; helper files of a test folder that no test name
can name; the precision of `stapel q impact`; the time the index build adds to `stapel lint`.

**Prior art.** STP-55 (the radius in the pack, `index::radius`); `stapel brief` (`explicit_tests`, the
backticked names of a step); `steps::TestId` (the name form); `stapel lint` (STP-28).

**Size.** About 180 source and 500 test lines; 9 Plan steps (16 as built, with 7 fix steps). Route: full, auto (risk tag).

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-07: Decision (scope, the human): this ticket is ticket 2 of 5.3, taken after STP-57 while STP-58
  (5.2g) is open in its own worktree.
- 2026-12-07: Decision (where, the human): the list goes into `pack.md` and into warning lines of `stapel
  lint`; the lint does not fail on it. Rejected: `pack.md` only (recommended); a lint failure.
- 2026-12-07: Decision (named, the human, recommended): a step that names any test of a file names the
  file. Rejected: names of the Spec and Test plan tables also count.
- 2026-12-07: Decision (unit lines, the human, recommended): a `unit` line is named by the last module
  segment of a name, `tests` skipped. Rejected: no `unit` lines in the list; every `unit` line listed.
- 2026-12-07: Decision (size, the human, recommended): the cut of `[review] radius_lines`, full list in
  `radius.md`. Rejected: a new key; counts only.
- 2026-12-07: Decision (agent): the full list goes into a new file `unnamed.md` of the round, not into
  `radius.md`, since AC-2 of STP-55 promises that `radius.md` is the output of `stapel q impact`.
- 2026-12-07: Decision (agent, SR1-5): a name that names a `test` or `system` line names no `unit` line,
  so `lint::name_forms` of `tests/lint.rs` does not hide the unit tests of `src/lint.rs`.
- 2026-12-07: Decision (agent, SR1-3, SR1-4): `stapel lint` prints no radius line for a closed ticket,
  whose HEAD holds the changes of later tickets, and for a ticket with no base.
- 2026-12-07: Assumption (SR1-6): the measure of R8 compares with STP-53, the last closed ticket of a
  similar size without the feature, as STP-55 did; it is not a controlled run of the same ticket twice.

## Spec

Terms:

- **Radius**, **section**, **changed set**, **unknown**: as in STP-55; the radius of `stapel lint` is that
  of the diff of the pack base and HEAD, the same diff as `pack.md`. **Pack base**: the merge base of HEAD
  with `refs/heads/<base branch>`, else with `refs/remotes/origin/<base branch>`, else the ticket base of
  STP-28.
- **Test line**: a line of the radius of kind `unit`, `test` or `system`; its **path** is the text after
  the kind, without the `:<line>` suffix of a `unit` line.
- **Plan names**: the backticked names with `::` of the test lists of every Plan step of the ticket's
  `ticket.md` in the working tree, as `stapel lint` reads them (the text from `test ` or `tests ` to the
  next `)`).
- **Forms** of a path: the path itself when it is a script test (`stapel lint`: `.ts`, `.tsx`, `.js` and
  the like), and then no other form; else its stem, and for `crates/<dir>/tests/<stem>.rs` also `<dir>/<stem>` and `<suffix>::<stem>`
  for each suffix of `<dir>` after a `-` (the forms of `lint::cargo_forms`).
- **Named**: a `test` or `system` line is named when a Plan name starts with one of its forms followed by
  `::`; a `unit` line is named when a Plan name that names no `test` or `system` line of the radius, or
  that has `tests` just before its last segment, has, just before its last segment, with one `tests` segment skipped, a segment equal to the stem of its path.
  **Unnamed**: a test line that is not named, in the order of the radius.
- **Unnamed lines** of the section, after the block of the radius and its left-out line, in this order:
  `- not named by a Plan step: <c> of <m> test lines`; when `<c>` > 0, `- full list: <folder>/unnamed.md`,
  a fenced block of the first `radius_lines` unnamed lines and, when cut, `- left out: <k> of <c> lines`.
  With `<c>` = 0 only the count line.
- **`unnamed.md`**: a file of the round folder, written only when `<c>` > 0: the count line and the `<c>`
  unnamed lines. `radius.md` does not change (STP-55).
- **Lint warnings**, on stderr: `stapel: lint: not named by a Plan step: <c> of <m> test lines`, then
  `stapel: lint: <test line>` for the first `radius_lines` unnamed lines and, when cut, `stapel: lint: left
  out: <k> of <c> lines`; with `<c>` = 0 nothing. The cut is `[review] radius_lines` of the `stapel.toml`
  that `stapel lint` already loads.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel review start KEY --round N` runs on a ticket whose diff changes `src/b.rs`, which the test roots `tests/t.rs` and `tests/u.rs` reach, and whose Plan step 1 names `t::first` in its test list THE section ends with `- not named by a Plan step: 1 of 2 test lines`, `- full list: <folder>/unnamed.md` and a block that holds only `test tests/u.rs`, and `unnamed.md` holds the same count line and `test tests/u.rs`; `radius.md` is that of STP-55. | `radius_unnamed::pack_lists_unnamed` |
| AC-2 | WHEN the radius holds `test crates/stapel-cli/tests/t.rs` and a test list names `t::first`, `stapel-cli/t::first` or `cli::t::first`, or the radius holds `test tests/w.test.ts` and a test list names `tests/w.test.ts::first` THE line is named; a name in the step text outside its test list, or only in the Spec table, names nothing; the stem name `w.test::first` does not name `test tests/w.test.ts`. | `radius_unnamed::name_forms`, `radius_unnamed::script_stem_names_nothing` |
| AC-3 | WHEN the radius holds `unit src/c.rs:<n>` and a Plan name is `c::tests::inline` or `pkg::c::inline` THE `unit` line is named; the names `other::inline` and `c::other::inline` leave it unnamed; WHEN the radius also holds `test tests/c.rs` and the only Plan name is `c::first` THE `test` line is named and the `unit` line is unnamed; WHEN the only Plan name is `c::tests::inline` THE `unit` line is named. | `radius_unnamed::unit_lines`, `radius_unnamed::unit_segment_next_to_name`, `radius_unnamed::unit_name_beside_test_file` |
| AC-4 | WHEN the unnamed lines are more than `[review] radius_lines` THE block holds the first `radius_lines` of them and `- left out: <k> of <c> lines` follows; with `radius_lines = 0` the block is empty; `unnamed.md` holds every unnamed line. | `radius_unnamed::unnamed_limit` |
| AC-5 | IF the Plan has no step or names no test THEN every test line is unnamed; IF every test line is named THEN the section holds only the line `- not named by a Plan step: 0 of <m> test lines` and no `unnamed.md` is written. | `radius_unnamed::all_or_none_named` |
| AC-6 | IF the radius is unknown for every path, holds no indexed path or has no test line THEN the section holds no unnamed lines, no `unnamed.md` is written and `review start` exits 0; IF it is unknown for some paths THEN the count line follows the unknown line and counts the test lines of the other paths. | `radius_unnamed::no_list` |
| AC-7 | WHEN `stapel lint KEY` runs on the open ticket of AC-1 THE stderr holds the lint warnings `stapel: lint: not named by a Plan step: 1 of 2 test lines` and `stapel: lint: test tests/u.rs`, cut as in AC-4, and the stdout and the exit code are those of the same run with the grammar library removed; WHEN the base branch has moved and is merged into the ticket branch THE warnings hold only the test lines of the ticket's own changes, as `pack.md` does; with a working radius and a clean ticket the stdout is exactly `lint: ABC-1 clean` and the exit code 0, as in STP-28. | `radius_unnamed::lint_warns`, `radius_unnamed::lint_after_merge`, `radius_unnamed::lint_stdout_unchanged` |
| AC-8 | IF the radius of `stapel lint` is unknown for some paths or the index cannot be built THEN stderr holds one line `stapel: lint: radius unknown for <n> paths: <reason>` or `stapel: lint: radius unknown: <reason>`, and the stdout and the exit code do not change. | `radius_unnamed::lint_radius_unknown` |
| AC-9 | IF the ticket of `stapel lint` is closed or its `state.json` has no base THEN stderr holds no line of the radius and the stdout and the exit code are those of today. | `radius_unnamed::lint_without_radius` |
| AC-10 | WHEN `stapel init` installs the agents THE files `stapel-reviewer.md`, `stapel-external-reviewer.md` and `stapel-drift.md` each hold one line with the words `not named by a Plan step` and `unnamed.md` that says the ticket's steps do not run these reached tests; the line does not hold the words `Blast radius`, so `review_radius::agents_read_the_radius` still finds one such line. | `radius_unnamed::agents_read_unnamed` |
| AC-11 | WHEN the base branch of the ticket exists only as `refs/remotes/origin/<branch>` THE pack base of `stapel review start` and of `stapel lint` is the merge base with it; IF neither ref exists THEN both take the ticket base. | `radius_unnamed::pack_base_remote_branch`, `radius_unnamed::pack_base_fallback` |

## Test plan

Integration tests in a new file `crates/stapel-cli/tests/radius_unnamed.rs`, with the fixture of
`review_radius.rs` (a Rust package and the grammar library from the dev-dependency `stapel-grammar-rust`,
copied by a fake `cargo` on `PATH`; no nested build). The TypeScript case of AC-2 uses the library of
`stapel-grammar-typescript` as `review_radius::unknown_beside_a_radius` does. Light tests: `stapel cargo
test -j 4 -p stapel-cli --test radius_unnamed --test review_radius --test review --test lint --
--test-threads=4`; before each GREEN also `--test ticket_drift` (the ticket lint) and `--test fixtures`
(the private-data test).

| Category | Cases | Tests |
|---|---|---|
| Pack | the fixture of AC-1: the section lines after the radius block, `unnamed.md`, `radius.md` unchanged | `radius_unnamed::pack_lists_unnamed` |
| Name forms | a package at `crates/stapel-cli` with `tests/t.rs`: `t::first`, `stapel-cli/t::first`, `cli::t::first` each name `test crates/stapel-cli/tests/t.rs`; a package with `tests/w.test.ts` and the typescript library: `tests/w.test.ts::first` names it; `t::first` in the step text outside its test list, and only in the Spec table: unnamed | `radius_unnamed::name_forms` |
| Unit lines | `src/c.rs` with an inline test module: `c::tests::inline`, `pkg::c::inline` name it; `other::inline` does not; with `tests/c.rs` in the radius too, `c::first` names only the `test` line | `radius_unnamed::unit_lines` |
| Limit | 5 unnamed lines with `radius_lines = 2` and `0`; the key absent | `radius_unnamed::unnamed_limit` |
| All or none | a Plan with no step: `2 of 2`; a Plan whose test lists name no test: `2 of 2`; a Plan that names both test files: only `0 of 2`, no `unnamed.md` | `radius_unnamed::all_or_none_named` |
| No list | a diff of `.md` files only; a radius with only `dependent` lines; the library removed; a changed `.rs` file with no library beside a changed `.ts` file that a `.ts` test reaches: the unknown line, then `- not named by a Plan step: 1 of 1 test lines` | `radius_unnamed::no_list` |
| Lint | the fixture of AC-1: the stderr warnings, the stdout and the exit code against a run with the library removed; a cut with `radius_lines = 0` | `radius_unnamed::lint_warns` |
| Lint after a merge (XR1-1) | the fixture of AC-1; a later base-branch commit changes `src/e.rs`, which a test `tests/v.rs` reaches, and is merged into the ticket branch: the lint warnings hold `test tests/u.rs` and not `test tests/v.rs`; the pack side of the same base is `review::pack_base`, shared with `write_pack` (XR2-1) | `radius_unnamed::lint_after_merge` |
| Unit segment (XR1-2) | `src/c.rs` with an inline test module: `c::other::inline` leaves it unnamed; `pkg::c::inline` names `unit src/c.rs` and not `unit src/pkg.rs` | `radius_unnamed::unit_segment_next_to_name` |
| Unit name beside a test file (CR1-1) | `src/c.rs` with an inline test module and `tests/c.rs`, both in the radius: `c::tests::inline` names the `unit` line; `c::first` still names only the `test` line | `radius_unnamed::unit_name_beside_test_file` |
| Script stem (CR1-2) | a package with `tests/w.test.ts` and the typescript library: `w.test::first` and `w::first` leave `test tests/w.test.ts` unnamed; `tests/w.test.ts::first` names it | `radius_unnamed::script_stem_names_nothing` |
| Lint stdout (XR1-3) | the fixture of AC-1 with both test files named, the radius working: stdout exactly `lint: ABC-1 clean`, exit 0; with `tests/u.rs` unnamed: the same stdout and exit, the warnings on stderr only | `radius_unnamed::lint_stdout_unchanged` |
| Remote base branch (XR2-3) | the fixture with the base branch only as `refs/remotes/origin/main` (the local branch deleted), a later base commit reached by `tests/v.rs` merged into the ticket: the lint warnings and the unnamed lines of `pack.md` hold `test tests/u.rs` and not `test tests/v.rs` | `radius_unnamed::pack_base_remote_branch` |
| Fallback base (CR2-2) | no local and no remote base branch: the lint warnings and `pack.md` take the ticket base of `state.json` | `radius_unnamed::pack_base_fallback` |
| Lint unknown | the library removed; the index cannot be built (a tracked file at `.stapel/index`) | `radius_unnamed::lint_radius_unknown` |
| Lint without radius | the fixture of AC-1 with the ticket closed in its `state.json`; a ticket whose `state.json` has no base: no `stapel: lint:` radius line | `radius_unnamed::lint_without_radius` |
| Agents | `stapel init` in a fixture, then the three agent files read at run time | `radius_unnamed::agents_read_unnamed` |

Old fixtures: `review_radius.rs` compares the whole section of its fixture with the golden file
`review_radius_pack.md` and `radius.md` with `stapel q impact`; the tests of `lint.rs` read the stdout
only. A step whose output change breaks an old test changes it in its RED with a `history:` line and
names it in its Plan step.

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `[review] radius_lines` | integer, as in STP-55 | 0 / 10000 | absent: 40 | as in STP-55 | exact | `radius_unnamed::unnamed_limit` |
| the Plan names | backticked names in test lists | none / any | no step or no name: every line unnamed | a name with no `::`: not a name | exact text of the file part or segment | `radius_unnamed::name_forms`, `radius_unnamed::unit_lines`, `radius_unnamed::all_or_none_named` |
| `stapel lint [KEY]` | the ticket key, as in STP-28 | — | the ticket of the branch | as in STP-28 | — | `radius_unnamed::lint_warns` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| stapel index | grammar library missing or refused | no unnamed lines; lint: one warning line, exit unchanged | `radius_unnamed::no_list`, `radius_unnamed::lint_radius_unknown` |
| stapel index | the index cannot be built | lint: `radius unknown: <reason>`, exit unchanged | `radius_unnamed::lint_radius_unknown` |
| git | dirty tree at `stapel lint` | the radius of the working tree, as `stapel q impact` gives it; not promised to match HEAD | — |
| git | shallow clone | refused by `stapel lint` before the radius (STP-28) | — |
| stapel ticket | no base in `state.json` | lint: no radius line, output and exit of today | `radius_unnamed::lint_without_radius` |
| stapel ticket | closed: HEAD holds the changes of later tickets | lint: no radius line, output and exit of today | `radius_unnamed::lint_without_radius` |
| stapel ticket | `ticket.md` changed in the working tree (the Review block of `review start`) | the Plan names of the working tree | `radius_unnamed::pack_lists_unnamed` |
| git | linked worktrees | the top folder of the worktree and the library of the common folder (STP-44) | `radius_unnamed::pack_lists_unnamed` |
| os | case-insensitive file systems | not promised | — |

**Review Focus:** two test files with the same stem in two folders (a stem name names both; not promised,
no test); a `unit` line of `lib.rs`, `mod.rs` or `main.rs` (not promised); a Plan name in the test list
of a step that has no RED yet (it counts as named, `radius_unnamed::pack_lists_unnamed`); an integration
name that shares its stem with a source file (it names only the `test` line, `radius_unnamed::unit_lines`).

**Author self-check.** Done on 2026-12-07, after code review round 2: each promise item maps to a
criterion (1: AC-1; 2: AC-2; 3: AC-3; 4: AC-4; 5: AC-5, AC-6; 6: AC-7, AC-8, AC-9, AC-11; 7: AC-10; 8:
the Summary, no test).

## Design

### Facts

- F-1: `crates/stapel-cli/src/review.rs` `radius_texts` builds the section and `radius.md` from
  `index::radius` (STP-55); `write_pack` calls it before it reads `ticket.md`.
- F-2: `crates/stapel-cli/src/index.rs` `Radius.lines` holds the `dependent` lines first, then the test
  lines; `Radius.kinds[0]` counts the `dependent` lines.
- F-3: `crates/stapel-cli/src/lint.rs` has `plan_items`, `test_lists` and `plan_names` (the names of the
  test lists of the Plan), `is_script`, `cargo_file` and `cargo_forms` (the forms of a
  `crates/<dir>/tests/<stem>.rs` file), all private; `run` prints its findings on stdout with `say!`, knows
  whether the ticket is closed, and has the ticket base (`Option`) and HEAD.
- F-5: `repo::open` in `lint::run` loads and validates `stapel.toml`, `[review] radius_lines` included;
  a bad file refuses with exit 2 before anything else (SR1-2).
- F-4: `crates/stapel-cli/assets/agents/reviewer.md` and `drift.md` hold the line about `Blast radius`
  (STP-55).

### Shape

- `crates/stapel-cli/src/unnamed.rs` (new): `pub(crate) fn unnamed(lines, names) -> (Vec<String>,
  usize)` gives the unnamed test lines in radius order and the count of test lines; `pub(crate) fn
  texts` gives the section lines and the text of `unnamed.md`; `fn names_file(name, path)` and `fn
  names_unit(name, path)` hold the two rules of the Spec (CR2-1).
- `crates/stapel-cli/src/review.rs` `pub(crate) fn pack_base`: the merge base with the base branch
  (`refs/heads/<branch>`, else `refs/remotes/origin/<branch>`, XR2-3), else the ticket base;
  `write_pack` and `lint::run` both call it (XR1-1).
- `crates/stapel-cli/src/lint.rs`: `plan_names`, `is_script`, `cargo_file` and `cargo_forms` become
  `pub(crate)`; `run`, for an open ticket with a base, computes the changed set of base and HEAD, calls
  `index::radius` and prints the lint warnings with `warn!` on stderr before its stdout result line and
  its exit (XR1-4), cut
  at `config.radius_lines()` of the `Config` that `repo::open` returns.
- `crates/stapel-cli/src/review.rs`: `changed_paths` serves the lint too (`pub(crate)`); `radius_texts`
  gets the Plan names and appends the unnamed lines to the section; `write_pack` writes `unnamed.md` and reads
  `ticket.md` before it.
- `crates/stapel-cli/assets/agents/reviewer.md` and `drift.md`: one line each; `stapel init` installs
  them into `.claude/agents/`.

### Decisions (before the build)

- 2026-12-07, agent: the matching code lives in `stapel-cli` beside `lint.rs`, since the radius and the
  Plan names are both there; no `stapel-core` change.
- 2026-12-07, agent: the lint warnings go to stderr with `warn!`, so the stdout of `stapel lint`, which
  its tests compare line by line, does not change.
- 2026-12-07, agent (SR1-2): the lint takes the cut from the `Config` it already loads; a bad `[review]
  radius_lines` refuses as it does today.

### Decisions (as built)

- 2026-12-07, agent (step 1): the unnamed lines follow a blank line after the radius block and its
  left-out line: the count line, `- full list: <folder>/unnamed.md`, a blank line, the fenced block; the
  golden file `review_radius_pack.md` pins this. `radius_texts` returns a third value, the text of
  `unnamed.md`; `write_pack` reads `ticket.md` before the radius.
- 2026-12-07, agent (step 1): the GREEN of step 1 already holds the segment rule of `unit` lines (planned
  for step 5); step 5 adds the cross-kind rule of SR1-5.
- 2026-12-07, agent (step 5): `radius_unnamed::unit_lines` passed before any code of step 5, since the
  GREEN of step 1 already holds the cross-kind rule (`named_by_file` in `unnamed()`); step 5 is one
  coverage commit with a `history:` line, not a RED and a GREEN.
- 2026-12-07, agent (step 7): `lint::run` takes the `Config` of `repo::open` and calls one helper
  `radius_warnings` before its final exits, only for an open ticket with a base; a failed `git diff` of
  the changed set gives the line `stapel: lint: radius unknown: <reason>`. The cut case of
  `radius_unnamed::lint_warns` uses `radius_lines = 0`, not 1, since the fixture of AC-1 has one unnamed
  line (Test plan row Lint).
- 2026-12-07, agent (steps 15 and 16): `radius_unnamed::pack_base_fallback` and
  `radius_unnamed::lint_stdout_unchanged` passed before any code, so both steps are coverage commits.
  The fixture of `lint_stdout_unchanged` sits under `crates/stapel-cli/` with a real `#[test] fn first` in
  each test file, since the lint's existence check of STP-28 knows only `crates/<dir>/tests/<stem>.rs`;
  its warning line reads `stapel: lint: test crates/stapel-cli/tests/u.rs`.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `radius_unnamed::pack_lists_unnamed` |
| AC-2 | `radius_unnamed::name_forms`, `radius_unnamed::script_stem_names_nothing` |
| AC-3 | `radius_unnamed::unit_lines`, `radius_unnamed::unit_segment_next_to_name`, `radius_unnamed::unit_name_beside_test_file` |
| AC-4 | `radius_unnamed::unnamed_limit` |
| AC-5 | `radius_unnamed::all_or_none_named` |
| AC-6 | `radius_unnamed::no_list` |
| AC-7 | `radius_unnamed::lint_warns`, `radius_unnamed::lint_after_merge`, `radius_unnamed::lint_stdout_unchanged` |
| AC-8 | `radius_unnamed::lint_radius_unknown` |
| AC-9 | `radius_unnamed::lint_without_radius` |
| AC-10 | `radius_unnamed::agents_read_unnamed` |
| AC-11 | `radius_unnamed::pack_base_remote_branch`, `radius_unnamed::pack_base_fallback` |

## Plan

Route: full (tag `interface`), auto.

1. The list in the pack (AC-1; tests `radius_unnamed::pack_lists_unnamed`,
   `review_radius::section_of_round_one`): the RED adds the test file with its fixture and adds the
   unnamed lines of its fixture to the golden file `review_radius_pack.md`, with a `history:` line; the
   GREEN adds `unnamed.rs` with the stem rule only, makes `plan_names` of `lint.rs` `pub(crate)`, and
   writes the section lines and `unnamed.md`, uncut.
2. All or none named (AC-5; test `radius_unnamed::all_or_none_named`): a coverage test, one commit with
   the subject `STP-59 step 2 coverage: …` and a `history:` line, since step 1 already lists every line
   or none; if a case fails, the step becomes a RED and a GREEN.
3. No list (AC-6; test `radius_unnamed::no_list`): a coverage test, one commit with the subject `STP-59
   step 3 coverage: …` and a `history:` line; if a case fails, the step becomes a RED and a GREEN.
4. The name forms (AC-2; test `radius_unnamed::name_forms`): the RED adds the test; the GREEN makes
   `is_script`, `cargo_file` and `cargo_forms` of `lint.rs` `pub(crate)` and matches every form.
5. The unit lines (AC-3; test `radius_unnamed::unit_lines`): the RED adds the test; the GREEN adds the
   segment rule of `unit` lines for names that name no `test` or `system` line.
6. The cut (AC-4; test `radius_unnamed::unnamed_limit`): the RED adds the test; the GREEN cuts the block
   at `[review] radius_lines` and writes the left-out line.
7. The lint warnings (AC-7, AC-8; tests `radius_unnamed::lint_warns`, `radius_unnamed::lint_radius_unknown`):
   the RED adds the tests; the GREEN makes `changed_paths` of `review.rs` `pub(crate)` and prints the
   warnings in `lint::run` for an open ticket with a base.
8. Lint without a radius (AC-9; test `radius_unnamed::lint_without_radius`): a coverage test, one commit
   with the subject `STP-59 step 8 coverage: …`, since step 7 already skips a closed ticket and a missing
   base; if a case fails, the step becomes a RED and a GREEN.
9. The agents (AC-10; test `radius_unnamed::agents_read_unnamed`): the RED adds the test; the GREEN adds
   one line without the words `Blast radius` to `reviewer.md` and `drift.md` of
   `crates/stapel-cli/assets/agents/` and runs `stapel init`, so
   `init_process::this_repository_has_the_current_files` and `review_radius::agents_read_the_radius` pass.
10. Fix XR1-1, the lint diff (AC-7; test `radius_unnamed::lint_after_merge`): the RED adds the test; the
   GREEN takes the pack base of `review.rs` (the merge base with the base branch, else the ticket base)
   in `lint::run` for the changed set, through one shared function of `review.rs`.
11. Fix XR1-2, the unit segment (AC-3; test `radius_unnamed::unit_segment_next_to_name`): the RED adds the
   test; the GREEN makes `names_unit` compare only the segment just before the last one, with one `tests`
   segment skipped, and corrects the doc comment of `cargo_forms` (CR1-3).
12. Fix CR1-1, a unit name beside a test file (AC-3; test `radius_unnamed::unit_name_beside_test_file`):
   the RED adds the test; the GREEN lets a name with `tests` just before its last segment name the `unit`
   line even when its first segment is a form of a `test` line.
13. Fix CR1-2, the script stem (AC-2; test `radius_unnamed::script_stem_names_nothing`): the RED adds the
   test; the GREEN gives a script test path no stem form.
14. Fix XR2-3, the remote base branch (AC-11; test `radius_unnamed::pack_base_remote_branch`): the RED
   adds the test; the GREEN makes `review::pack_base` try `refs/remotes/origin/<branch>` after
   `refs/heads/<branch>`.
15. Fix CR2-2, the fallback base (AC-11; test `radius_unnamed::pack_base_fallback`): a coverage test, one
   commit with the subject `STP-59 step 15 coverage: …` and a `history:` line, since `pack_base` already
   falls back; if it fails, the step becomes a RED and a GREEN.
16. Fix XR1-3, the lint stdout (AC-7; test `radius_unnamed::lint_stdout_unchanged`): a coverage test, one
   commit with the subject `STP-59 step 16 coverage: …` and a `history:` line; if it fails, the step
   becomes a RED and a GREEN.

## Review

Reviewers: stapel-spec-reviewer (external) once; five dependency rounds against STP-60 (two found the
merge conflict in `lint::run`, the person chose a parallel build; three found no dependency);
stapel-drift once before code review (no finding); code review rounds 1 to 3 with stapel-reviewer,
stapel-external-reviewer (opus) and stapel-drift on the whole ticket. No HIGH finding in code review.
The one MEDIUM finding, XR1-1 (the lint took another diff than the pack), got fix step 10; XR1-2 and
CR1-3 got fix step 11; XR1-4 and CR2-1 were text changes of Design, XR2-1 of the Test plan. Round 2
left only LOW findings; at the person's word CR1-1, CR1-2, XR2-3, CR2-2 and XR1-3 got fix steps 12 to
16. Round 3 left only LOW findings: DR3-1 and XR3-1 (this Summary) were fixed in the text; XR3-3,
XR3-4, CR3-1, CR3-2 and XR3-5 are deferred; XR3-2 needs no change, since the round-3 pack was written
by the installed `stapel` of main, while the binary of this branch prints `stapel: lint: not named by
a Plan step: 75 of 77 test lines` on this ticket. Full checks: 84c88b0 pass (1466 tests), 5ac63bc
pass (1468 tests), 83692c5 pass (1473 tests).

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 0 | 6 | 6 | 0 | defer 1, patch 11 |
| code-review | 1 | external, reviewer | 0 | 1 | 9 | 0 | defer 2, patch 8 |
| code-review | 2 | external, reviewer | 0 | 0 | 5 | 0 | patch 5 |
| code-review | 3 | drift, external, reviewer | 0 | 0 | 8 | 0 | defer 5, no-change 1, patch 2 |
| dependency | STP-60:0342bfa0:e3edee6f | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-60:3d93462a:4a17a359 | depends | 0 | 0 | 2 | 0 | no-change 2 |
| dependency | STP-60:47910125:4a17a359 | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-60:47910125:e3edee6f | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-60:54de6701:b2159c23 | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-60:b97995c3:b2159c23 | depends | 0 | 0 | 1 | 0 | no-change 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 0e1345c | 2026-12-07T21:00:57Z | cached 7, pass 3 |
<!-- stapel:review:end -->

## Summary

`stapel review start` now lists, after the radius lines of `pack.md`, the test lines of the radius whose
file no Plan step names, cut at `[review] radius_lines`, with the whole list in `unnamed.md`; `stapel
lint` prints the same list as warnings on stderr for an open ticket with a base, from the same diff base
as the pack, which now also takes `origin/<branch>` when the local base branch is missing. 16 Plan
steps (seven fix steps), six of them coverage commits.

Measure of R8 (promise 8), from `stapel tokens`; no controlled run, and stapel records no builder turns:

| Ticket | Steps | Builder output | Per step | Code review HIGH+MEDIUM inside | Wall time |
|---|---|---|---|---|---|
| STP-53 (without the feature) | 15 | 163 618 | 10 908 | 10 | 8 h 37 min |
| STP-55 (radius in the pack) | 10 | 105 448 | 10 545 | 5 | 61 h 20 min |
| STP-59 (radius and unnamed tests) | 16 | 134 746 | 8 422 | 1 (XR1-1) | 16 h 29 min (before the close; 13 h 11 min of it waits) |

Builder output per step fell about 23 % against STP-53; the external reviewer used 28 780 output tokens
in three rounds against 34 389 (STP-53) and 52 974 (STP-55); HIGH and MEDIUM inside-promise code review
findings went 10, 5, 1. One ticket is no trend.

For the person to decide at the close:

- Decisions by the agent: the full list in `unnamed.md`, not `radius.md` (STP-55 AC-2); a name that
  names a test file names no unit line (SR1-5); no radius lines in `stapel lint` for a closed ticket or
  one with no base (SR1-3, SR1-4); steps 2, 3, 5, 8, 15 and 16 as coverage commits.
- Deferred: SR1-10, CR1-4, XR1-6 and CR3-1 (`stapel lint` now builds and writes the index), XR3-3 (a
  stale local base branch beats a newer `origin/<branch>`), XR3-4 (`lint::tests::x` also names
  `tests/lint.rs`), CR3-2 (`lib::x` names every `lib.rs` unit line), XR3-5 (the doc comment of
  `pack_base` does not name `origin`).
- The LOW findings CR1-1, CR1-2, XR1-3, CR2-2 and XR2-3 got fix steps 12 to 16 at the person's word
  (2026-12-07). XR2-3 also changes the pack base of `stapel review start` (STP-27): an `origin/<branch>`
  now counts when the local base branch is missing.
- Merge: STP-60 also changes `lint::run`; the ticket that closes second merges main, resolves it and
  runs the combined review (DP1-1, DP1-2, DP2-1).
