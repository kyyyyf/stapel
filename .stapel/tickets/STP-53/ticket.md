# STP-53 — Run time per level and technique

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2d (ledger 2026-11-26 and 2026-11-28); ticket 2 of
`.stapel/features/test-pyramid.md`, requirement R5 (the time part: cargo by a run per level and technique,
junit by the times of its report).

### Frame

**Problem.** `stapel pyramid` (STP-51) prints how many tests of each level and technique a project has, but
not what they cost. The suite of this repository takes about 11 min in `stapel check` (STP-45), and nobody
sees which kind of test takes that time. The release report of 5.2d ticket 6 needs this time per kind.

**Plan item:** 5.2d.

**Risk tags:** `interface` (a new flag `--time` of `stapel pyramid` and its output lines; it runs the tests
of the project under the cargo slots).

**Non-goals.** Kinds of junit tests (ticket 3 of 5.2d; until then a junit test has no kind here); a time per
test in the output; a speed limit per kind as a check (out of the feature); the time in `stapel check` or in
the guard (ticket 4 reads counts only, feature Assumption 2026-11-27); suites and CI runs (ticket 6); a
`--json` output; nightly options of libtest (`--report-time`, `--format json`).

**Promise (closed list).**

1. The flag: `stapel pyramid --time` prints the report of STP-51 with the run time of each level, each
   technique and the tests with no level; without `--time` the command runs no test and prints what it
   printed before. `--list` with `--time` prints the per-test lines of STP-51 unchanged.
2. Cargo runs (`[check] runner` absent or `cargo`): one build of the tests with `--no-run`, then one run per
   pair of level and technique (no level counts as a level) and per cargo target that holds tests of that
   pair, which runs only those tests with `--exact` and their libtest names; a libtest name is named in one
   run only. The time of a run is the seconds of the libtest line `test result: … finished in <x>s`, which
   hold no cargo start and no build; the wall time of the run counts only when that line is missing. A
   kind's time is the sum of the times of the runs of its pairs, so each test runs once. A pair with no
   test makes no run and has the time 0.
3. Cargo targets and libtest names: a test of the place `src` runs in the library target of its package
   when the library crate root compiles its file, else in the binary target whose crate root compiles it;
   a test of the place `tests` runs in its test root (`--test <name>`); its libtest name is the module path
   of its file from the crate root or test root, then its STP-51 name (which holds its inline modules),
   joined by `::`.
4. Run settings: the runs use `[check] cargo`, `jobs`, `test_threads` and `timeout_secs` of the project's
   `stapel.toml` as `stapel check` does, and take one cargo slot (STP-42) for the build and all runs; the
   wait for the slot is outside the time limit.
5. Failures: IF a test fails, a run exits non-zero, or a run reaches the time limit THEN the time is still
   printed, the line of each kind with failed tests gets their count, the run that exited non-zero or
   reached the limit is named, and the command exits 1; a test that libtest reports `ignored`, or that a
   run exiting 0 does not report, is not run and marked so with no change of the exit code; IF the build
   fails THEN the command prints the build failure and exits 1 with no time lines.
6. Junit runs (`[check] runner = "junit"`): the old report is removed, then the command of `[check]
   command` runs once with the word `{file}` left out, as the suite run of `stapel check` does, under one
   cargo slot and the time limit; the time of each test case is the `time` attribute of the report of
   `[check] report`; test cases that no found test matches are counted in a line with their count and
   summed time. Until ticket 3 gives junit tests a kind, every test case of a junit project is counted
   there. A failure or error element, a non-zero exit, a missing report and a command that does not
   start are failures as under cargo.

Not promised: a time per kind that holds when tests of different pairs disturb each other (each pair runs
alone, in pair order); custom cargo targets (`[[test]] path`, `harness = false`), as in STP-51; a test of a
`src/` file that no library or binary crate root of its own package compiles; the times of this repository
as a test; a junit report with no `time` attribute (a missing time counts 0); a run whose names pass the
argument limit of the OS.

**Prior art.** STP-51 (`stapel pyramid`, `compiled_tests`, the rule file); STP-45 (`stapel check` builds with
`--no-run` first, then runs; `[check] jobs`, `test_threads`, `timeout_secs`); STP-42 (cargo slots); STP-28
(the junit suite run and report); `cargo test --exact`, which takes several filters; `cargo nextest`, which
times each test but is a separate tool.

**Size.** About 350 source and 600 test lines; 10 Plan steps (steps 2 and 4 split for their brief size). Route: full, auto (risk tag).

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-04: Decision (command, the human, recommended): the time comes from the flag
  `stapel pyramid --time`. Rejected: a subcommand `stapel pyramid time`.
- 2026-12-04: Decision (measure, the human, recommended): one build with `--no-run` under a cargo slot,
  then runs with `--exact` per target; the build is no part of the time. Rejected: one `cargo test` per
  kind over all targets (a test of the same name in another target also runs); libtest `--report-time`
  (nightly only).
- 2026-12-04: Decision (junit, the human): the junit time stays in this ticket, though junit tests get
  kinds only in ticket 3. Rejected (recommended): moving the junit time to ticket 3.
- 2026-12-04: Decision (failures, the human, recommended): a failed test or a run over the time limit
  still gives the times, marks the kind and exits 1. Rejected: a warning with exit 0; a refusal with no
  time.
- 2026-12-04: Decision (agent): runs go per pair of level and technique, not per kind, so each test runs
  once and the time of a level or a technique is the sum over its pairs; the feature asks for "a run of
  only that kind's tests", and a sum of runs of parts of it keeps that while halving the cost.
- 2026-12-04: Decision (agent): with junit, test cases that no found test matches go to a line of their
  own, since this ticket finds no junit test; ticket 3 matches them to its found tests.

## Spec

Terms (the others are those of STP-51: test, place, level, technique, rule file, no level):

- **Pair**: a level, or no level, together with a technique, or no technique (`-`). Each test has exactly
  one pair.
- **Target** of a test: for the place `src`, the library target of the package whose library crate root
  compiles the file, else the binary target whose crate root compiles it (the first binary in the byte
  order of names); for the place `tests`, the test root of STP-51 (`--test <stem>`). Its **libtest name**:
  the module path of its file from the crate root or test root, then its STP-51 name, joined by `::`
  (`cli::tests::y`, `common::shared`).
- **Run**: one `cargo test` of one target with the libtest names of the tests of one pair in it. Its
  **time** is the number `<x>` of its libtest line `test result: … finished in <x>s`; when the run prints
  no such line, the wall time from the start of the cargo process to its exit.
- **Time of a kind**: the sum of the times of the runs of the pairs of that level (or technique, or of no
  level, or of no technique), rounded once as Rust `{:.1}` and printed with the unit `s` (`0.0s`,
  `12.3s`).
- **Not run**: a test of a run that libtest reports `test <name> ... ignored`, or for which a run that
  exits 0 prints no `test <name> ...` line (a `#[cfg]`-gated test).

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel pyramid` or `stapel pyramid --list` runs without `--time` THE command starts no cargo and prints what STP-51 prints. | `pyramid_time::no_run_without_the_flag` |
| AC-2 | WHEN `stapel pyramid --time` runs under the cargo runner THE command first runs `cargo test --workspace --locked --no-run` with `-j <jobs>` when `[check] jobs` is set, then one run per pair and target: `cargo test --locked [-j <jobs>] -p <package> --lib\|--bin <name>\|--test <stem> -- [--test-threads=<n>] --exact <libtest names>`, in the order of the report lines; each libtest name of a target is named in exactly one run, that of the pair of the first test with the name in path and line order, and a pair with no test makes no run. | `pyramid_time::runs_per_pair_and_target` |
| AC-3 | WHEN a package has tests in `src/lib.rs`, in `src/t.rs` under `#[cfg(test)] mod inner`, in `src/cli.rs` that both `src/main.rs` and `src/lib.rs` declare, in `src/main.rs`, in `tests/a.rs` and in `tests/common/mod.rs` that `tests/a.rs` declares THE runs name them `--lib` `tests::b`, `--lib` `t::inner::d`, `--lib` cli::y, `--bin <name>` `m`, `--test a` `top` and `--test a` `common::shared`. | `pyramid_time::targets_and_libtest_names` |
| AC-4 | WHEN the run of the pair `unit` `golden` prints `finished in 2.50s`, that of `unit` `example` prints a captured-output block holding `finished in 30.00s` and then its own `finished in 0.40s`, that of `system` `example` `finished in 1.00s`, and a run of `library-api` `example` prints no `finished in` line and takes about 1 s THE lines print `level unit 2 2.9s`, `technique golden 1 2.5s`, `technique example 3 <t>` with `<t>` at least 2.4s and less than 30, and `level system 1 1.0s`. | `pyramid_time::time_of_each_kind` |
| AC-5 | WHEN `stapel pyramid --time` runs on the fixture of the STP-51 test report_text of pyramid.rs THE stdout, with each time (one or more digits, a point, one digit and `s`) replaced by `<t>`, equals the golden file `pyramid_time_report.txt`: `level <name> <count> <time>`, `technique <name> <count> <time>`, `no-level <count> <time>`, `no-technique <count> <time>`, then the `unlevelled` lines of STP-51; with `--list` the per-test lines of STP-51 come first, unchanged. | `pyramid_time::report_text` |
| AC-6 | IF a run prints `test <name> ... FAILED` for a test, or exits non-zero THEN the command prints every time line, counts as failed each test with a `FAILED` line and, in a run that exits non-zero, each of its tests with no `test <name> ...` line, appends ` failed <n>` to the line of each kind with failed tests, names each failed test on stderr in a line `failed: <path>:<line> <libtest name>`, names a run that exits non-zero in a line `stapel: pyramid: the run of <level> <technique> <target> exited <code>` and exits 1; a `FAILED` word in captured output is no such line. | `pyramid_time::failed_tests` |
| AC-7 | IF the wall time since the start of the build (the wait for a cargo slot not included) reaches `[check] timeout_secs` THEN the command stops the running cargo, starts no further run, prints the time lines with ` incomplete` appended to the line of each kind with a run that did not finish or did not start, prints `stapel: pyramid: time limit of <n> s reached in the run of <level> <technique> <target>` (or `in the build`) on stderr and exits 1. | `pyramid_time::time_limit` |
| AC-8 | IF the build with `--no-run` exits with a code other than 0, or the cargo program does not start THEN the command prints `stapel: pyramid: the build of the tests failed` (or `stapel: pyramid: cargo did not start: <reason>`) on stderr after the output of cargo, prints nothing on stdout and exits 1 (or 2). | `pyramid_time::build_failure` |
| AC-9 | WHEN every cargo slot is held by another process THE `stapel pyramid --time` waits with the line of STP-42 `waiting for the cargo lock: held by …` and starts the build only after a slot is free; without `--time` it takes no slot. | `pyramid_time::takes_a_cargo_slot` |
| AC-10 | WHEN `[check] runner = "junit"` and the command of `[check] command` writes a report of `[check] report` with test cases of `time="0.5"` and `time="1.3"` THE `stapel pyramid --time` removes the old report, runs the command once with the word `{file}` left out, under one cargo slot and no cargo, prints the time lines with `0.0s` and the line `unfound 2 1.8s` after `no-technique`, and exits 0. | `pyramid_time::junit_times` |
| AC-11 | WHEN a run reports `test <name> ... ignored` for a test, or exits 0 with no `test <name> ...` line for a named test THE command appends ` not-run <n>` to the line of each kind with such tests, adds no failure for them and keeps the exit code. | `pyramid_time::tests_not_run` |
| AC-12 | IF under junit a test case has a `failure` or `error` element THEN `unfound` gets ` failed <n>` and the command exits 1; IF the command exits non-zero with no such element THEN it prints `stapel: pyramid: the junit command exited <code>` and exits 1; IF the report is missing after the run (an old report was removed first) THEN it prints `stapel: pyramid: <report>: no report` and exits 1; IF the command does not start THEN it exits 2; IF the run reaches `[check] timeout_secs` THEN it is stopped and the command prints the line of AC-7 with `in the junit run` and exits 1. | `pyramid_time::junit_failures` |

## Test plan

Integration tests in a new file `crates/stapel-cli/tests/pyramid_time.rs` and the golden file
`crates/stapel-cli/tests/golden/pyramid_time_report.txt`, which the test reads at run time (no
`include_str!`). The fixtures are git repositories in a temporary folder with the grammar library from the
dev-dependency, as in STP-51, and a `[check] cargo` stand-in: a shell script in the test that appends its
arguments to a log, sleeps, fails or is ignored by markers in the test files, and prints libtest lines
(`test <name> ... ok`, `FAILED` or `ignored`, then `test result: … finished in <x>s`); no test runs a
real nested build. Light tests: `stapel cargo test -j 4 -p stapel-cli --test
pyramid_time -- --test-threads=4`; before each GREEN also `--test ticket_drift` (the ticket lint) and
`--test fixtures` (the private-data test).

| Category | Cases | Tests |
|---|---|---|
| No flag | `stapel pyramid` and `--list` on the fixture of STP-51 with the stand-in: empty log, stdout equal to `pyramid_report.txt` and `pyramid_list.txt` | `pyramid_time::no_run_without_the_flag` |
| Runs | a package with tests of three pairs in `src/lib.rs` and two test roots, `[check] jobs = 3`, `test_threads = 2`: the log holds the build line first, then one line per pair and target in report order; each test once; two tests `x` of `src/lib.rs` under `#[cfg(unix)]` and `#[cfg(windows)]`, one of them `golden`: named in one run only; again with no `jobs` and `test_threads`: no `-j` and no `--test-threads` | `pyramid_time::runs_per_pair_and_target` |
| Targets and names | the files of AC-3, a package `pkg` with `src/main.rs` and `src/lib.rs`, and `tests::b` beside `inner::tests::b`: the target flag and the libtest names in the log; a package with only `src/main.rs`: `--bin` | `pyramid_time::targets_and_libtest_names` |
| Times | the stand-in prints the `finished in` seconds of AC-4 by markers, and sleeps 1 s with no such line in the `library-api` run: the time lines | `pyramid_time::time_of_each_kind` |
| Report | the fixture of the STP-51 test report_text of pyramid.rs; stdout with times masked against the golden file; `--list --time` | `pyramid_time::report_text` |
| Failures | the stand-in prints `FAILED` for one marked test: ` failed 1` on its level and technique lines, the `failed:` line, exit 1; a test whose captured output holds `FAILED`: no failure; a run that exits 101 printing no line for one of its two tests: that test failed, the `exited 101` line | `pyramid_time::failed_tests` |
| Not run | one test reported `ignored`, one named test with no line in a run that exits 0: ` not-run 2` on their kind lines, exit 0 | `pyramid_time::tests_not_run` |
| Time limit | `timeout_secs = 10`, the stand-in sleeps 15 s in the run of the first pair: `incomplete`, the stderr line, exit 1, the stand-in killed (no later log line); again with the build sleeping: `in the build` | `pyramid_time::time_limit` |
| Build | the stand-in exits 101 on `--no-run`: stderr line, empty stdout, exit 1; `[check] cargo` names a missing file: exit 2 | `pyramid_time::build_failure` |
| Slot | `[cargo] slots = 1` and the slot held by a stand-in process (as `cargo_lock::slots_setting`): the waiting line, no log line until it is freed; without `--time`: no wait | `pyramid_time::takes_a_cargo_slot` |
| Junit | a junit `[check]` with a shell command that writes a report of two test cases; the stand-in cargo log stays empty; an old report file left before the run is gone | `pyramid_time::junit_times` |
| Junit failures | a report with a `failure` and one with an `error`; a command that exits 3 with a clean report; a command that writes no report while an old report existed; a command path that does not exist; `timeout_secs = 1` and a command that sleeps 5 s | `pyramid_time::junit_failures` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `--time` | flag | — | absent: no run | an unknown flag: the clap error, exit 2 | — | `pyramid_time::no_run_without_the_flag` |
| `[check] jobs`, `test_threads` | integer | 1 / any (config of STP-45) | absent: not passed | refused by the config load of STP-45 | exact | `pyramid_time::runs_per_pair_and_target` |
| `[check] timeout_secs` | integer seconds | 10 / 86400 (the config of STP-45) | default of the config | refused by the config load | whole seconds | `pyramid_time::time_limit` |
| junit `time` attribute | decimal seconds | 0 / any | missing: 0 | not a number: 0 | summed, printed with one decimal | `pyramid_time::junit_times` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| cargo | the build fails | exit 1, no time lines | `pyramid_time::build_failure` |
| cargo | the program missing or not executable | exit 2 | `pyramid_time::build_failure` |
| cargo | a test fails, or a run exits non-zero (abort, `process::exit`) | ` failed <n>` and exit 1; a test with no line in such a run counts as failed | `pyramid_time::failed_tests` |
| cargo | a test is `#[ignore]` or `#[cfg]`-gated out, so libtest reports it ignored or not at all | ` not-run <n>`, exit unchanged | `pyramid_time::tests_not_run` |
| cargo | a run rebuilds or cargo starts slowly | not in the time: the `finished in` seconds of libtest count | `pyramid_time::time_of_each_kind` |
| cargo | a run outlasts the time limit | stopped, ` incomplete`, exit 1 | `pyramid_time::time_limit` |
| cargo slots | all held by others | waits with no limit (STP-42) | `pyramid_time::takes_a_cargo_slot` |
| cargo | custom targets (`[[test]] path`, `harness = false`), doc tests | not promised (STP-51) | — |
| junit runner | an old report left from an earlier run | removed before the run | `pyramid_time::junit_times` |
| junit runner | report missing, a failure or error element, a non-zero exit, the command missing, the time limit | exit 1; ` failed <n>`; exit 1; exit 2; stopped, exit 1 | `pyramid_time::junit_failures` |
| junit runner | a test case with no `time` | time 0 | not promised (Not promised list) |
| os | other load on the machine changes the wall times | not promised | — |

**Review Focus:** a test whose libtest name another test of the same target also ends with (`--exact`
keeps them apart; `pyramid_time::targets_and_libtest_names` has `tests::b` and `inner::tests::b`); a
binary package with no library (`--bin`, the same test); a run whose output holds a `FAILED` word inside
captured output (`pyramid_time::failed_tests`); a `finished in` line of a captured output before the real
one (the last such line counts; `pyramid_time::time_of_each_kind`).

**Author self-check.** Done on 2026-12-04, again after spec review round 1: each promise item maps to a
criterion (1: AC-1, AC-5; 2: AC-2, AC-4; 3: AC-3; 4: AC-2, AC-7, AC-9; 5: AC-6, AC-7, AC-8, AC-11; 6:
AC-10, AC-12).

## Design

### Facts

- F-1: `crates/stapel-cli/src/pyramid.rs` `run(list)` loads the rule file, calls `index::compiled_tests`
  and prints the report; `FoundTest` has `path`, `line`, `name` (from the file), `place`, but no target.
- F-2: `crates/stapel-cli/src/index.rs` `Built` holds `test_roots`, `binaries` and the module files; the
  module path of a file from its crate root is not stored yet.
- F-3: `crates/stapel-cli/src/check.rs` runs cargo with `-j`, `--test-threads`, `--exact` and a deadline
  (`cargo_run`, `left`) and parses libtest lines (`parse_run_streams`); `stapel_core::junit` reads junit
  reports; `crates/stapel-cli/src/cargo.rs` `take` takes a cargo slot.
- F-4: `stapel_core::config::Check` holds `runner`, `cargo`, `timeout_secs`, `command`, `report`, `jobs`,
  `test_threads`.

### Shape

- `crates/stapel-cli/src/index.rs`: `FoundTest` gains `package`, `target` (`Lib`, `Bin(name)`,
  `Test(stem)`) and `libtest_name`, filled in `compiled_tests` from the module tree of the crate root or
  test root.
- `crates/stapel-cli/src/pyramid.rs` (as built, XR1-5: no new module): `run(list, time)` prints a time and
  its marks after the count when `time` holds; `plan` groups the tests by pair and target; the run loop
  takes a cargo slot, runs the build and the runs under one deadline, sums the times per kind and counts
  failed tests; `run_junit` runs the junit command once and sums the report times. Its libtest parse
  (`test_lines`, `finished_in`) is its own but reads lines through `stapel_core::runner::own_lines`, as
  `check.rs` does (since fix step 15 for `test_lines`); the junit command split and the jest variable
  follow the suite run of `check.rs`, copied, not shared. Unlike `stapel check`, the cargo runs and the
  junit command inherit the whole environment of the caller, not the allow list (XR2-2), since the times
  are of the project as the person runs it. `main.rs` adds the flag.
- `crates/stapel-index/src/graph.rs`: `mod_names` gives, for each `mod x;` edge, the names of the inline
  modules around it and the declared name `x` (fix step 14).

### Decisions (before the build)

- 2026-12-04, agent: the runs happen in the working tree, as `stapel cargo` runs, not in a check copy;
  the time is of the files as they are.
- 2026-12-04, agent: the build uses `--workspace --locked`, as the suite run of `stapel check`; a stale
  lock file fails the build (AC-8).
- 2026-12-04, agent (SR1-3): the time of a run is the `finished in` seconds of libtest, not the wall
  time of cargo, so a rebuild by `-p` feature unification and the cargo start are no part of it; the
  last such line of a run counts.
- 2026-12-04, agent (SR1-2): an ignored or unreported test is `not-run`, not failed; a project with
  `#[ignore]` tests still exits 0.
- 2026-12-04, agent: the pairs run in the order of the report lines (levels in rule file order, then no
  level; inside each, techniques in rule file order, then `-`), and targets in byte order of package and
  target name, so the log of AC-2 is stable.

### Decisions (as built)

- 2026-12-04, agent (step 2): `Built::module_path` and `Built::target_of` in `index.rs` give a test its
  target and libtest name; a `src` test goes to the library when `src/lib.rs` compiles its file, else to
  the first binary of its package that does; since fix step 14 (XR1-2, XR1-4) a module is named by its
  declared `mod` name and the inline modules around the declaration (`#[path = "x_impl.rs"] mod x;` gives
  `x`), and the binaries are taken in the byte order of their names.
- 2026-12-04, agent (step 5): the target prints as `lib`, `bin <name>` or `test <name>` in stderr lines;
  a failing command also prints the summary line `pyramid: <n> tests failed, <m> runs failed`.
- 2026-12-04, agent (step 6, intent_gap of the builder): `[check] timeout_secs` is 10 to 86400 by the
  config of STP-45, so the Time limit case uses 10 s and a stand-in that sleeps 15 s; the Inputs row
  says 10. The build, each run and the junit command run in their own process group, which is killed at
  the limit; a reader thread takes the output, so a killed shell child does not hold the pipe. A run
  killed at the limit adds no time to its kind.
- 2026-12-04, agent (step 7): the stand-in of the tests prints `test <name> ... ok` for each named test
  of a run that exits 0, unless a marker says otherwise.
- 2026-12-04, agent (step 8): `pyramid_time::takes_a_cargo_slot` passed at its first run, since `--time`
  takes the slot since step 2; it is a coverage commit with no GREEN.
- 2026-12-04, agent (step 9): `stapel_core::junit::Case` gains `time`; a missing, non-number, negative
  or non-finite value counts 0. The junit command runs in the repository top, its output goes to stderr.
- 2026-12-04, agent (fix step 11, CR1-1): a libtest line `test <name> - should panic ... <status>` counts
  for the test `<name>`.
- 2026-12-04, agent (fix step 12, CR1-2, XR1-1): the time of a run is the last `finished in` line of its
  own lines; a line inside captured output counts for nothing. The AC-4 example now has `unit` `example`
  at 0.40 s, so `level unit` is 2.9 s (spec change of AC-4, numbers only).
- 2026-12-04, agent (fix step 13, CR1-3, XR1-3): the `exited` line of junit comes only with no failure or
  error element; a junit time limit marks only the `unfound` line ` incomplete`.
- 2026-12-04, agent (fix steps 15 and 16, CR2-1, XR2-1, XR2-5): a `test <name> ...` line inside captured
  output counts for nothing; the summary line counts failed junit test cases.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `pyramid_time::no_run_without_the_flag` |
| AC-2 | `pyramid_time::runs_per_pair_and_target` |
| AC-3 | `pyramid_time::targets_and_libtest_names` |
| AC-4 | `pyramid_time::time_of_each_kind` |
| AC-5 | `pyramid_time::report_text` |
| AC-6 | `pyramid_time::failed_tests` |
| AC-7 | `pyramid_time::time_limit` |
| AC-8 | `pyramid_time::build_failure` |
| AC-9 | `pyramid_time::takes_a_cargo_slot` |
| AC-10 | `pyramid_time::junit_times` |
| AC-11 | `pyramid_time::tests_not_run` |
| AC-12 | `pyramid_time::junit_failures` |

## Plan

Route: full (tag `interface`), auto.

1. The flag and the build (AC-1, AC-8; tests `pyramid_time::no_run_without_the_flag`,
   `pyramid_time::build_failure`): the RED adds the test file with its stand-in and the two tests; the
   GREEN adds `--time`, reads `[check]`, runs the build with `--no-run` and refuses as AC-8 says.
2. Targets and libtest names (AC-3; test `pyramid_time::targets_and_libtest_names`): the RED adds the
   test, which reads only the target flag and the names of the run lines; the GREEN gives `FoundTest` its
   package, target and libtest name and makes one run per target with all its names.
3. Runs per pair (AC-2; test `pyramid_time::runs_per_pair_and_target`): the RED adds the test; the GREEN
   splits the runs per pair in report order, passes `-j` and `--test-threads`, and names a libtest name in
   one run only.
4. Times and the report (AC-4, AC-5; tests `pyramid_time::time_of_each_kind`, `pyramid_time::report_text`):
   the RED adds the tests and the golden file; the GREEN reads the `finished in` seconds of each run (the
   wall time when the line is missing), sums them per kind and prints them.
5. Failures (AC-6; test `pyramid_time::failed_tests`): the RED adds the test; the GREEN counts failed
   tests from the libtest lines and the exit code of each run.
6. The time limit (AC-7; test `pyramid_time::time_limit`): the RED adds the test; the GREEN stops at the
   deadline and marks ` incomplete`.
7. Tests not run (AC-11; test `pyramid_time::tests_not_run`): the RED adds the test; the GREEN marks
   ignored and unreported tests ` not-run <n>`.
8. The cargo slot (AC-9; test `pyramid_time::takes_a_cargo_slot`): the RED adds the test; the GREEN takes
   one slot around the build and the runs, outside the deadline.
9. Junit times (AC-10; test `pyramid_time::junit_times`): the RED adds the test; the GREEN removes the old
   report, runs the junit command once under a slot, reads the report and prints the `unfound` line.
10. Junit failures (AC-12; test `pyramid_time::junit_failures`): the RED adds the test; the GREEN counts
   failure and error elements and refuses a non-zero exit, a missing report, a missing command and the
   time limit as AC-12 says.
11. Fix step, code review round 1 (CR1-1; test `pyramid_time::tests_not_run`): the RED adds a
    `#[should_panic]` test whose run prints `test <name> - should panic ... ok` (counted, not
    `not-run`); the GREEN strips ` - should panic` from a test name of a libtest line.
12. Fix step, code review round 1 (CR1-2, XR1-1, XR1-5; test `pyramid_time::time_of_each_kind`): the RED
    adds a run whose captured output of a failing test holds `test result: ok. … finished in 30.00s`
    before its own `finished in 0.40s` line (the time is 0.4 s); the GREEN reads the libtest lines
    through `stapel_core::runner::own_lines` and takes the last `finished in` line.
13. Fix step, code review round 1 (CR1-3, XR1-3, drift-3; test `pyramid_time::junit_failures`): the RED
    asserts no `exited` line when a report with a `failure` element comes with exit 1, and, at the junit
    time limit, ` incomplete` on the `unfound` line and on no level or technique line; the GREEN prints
    the `exited` line only with no failure or error element and marks only `unfound` at the limit.
14. Fix step, code review round 1 (XR1-4, XR1-2; test `pyramid_time::targets_and_libtest_names`): the RED
    adds a package whose `src/main.rs` (bin `abc`) and `src/bin/zz.rs` both declare `mod shared;` with a
    test in `src/shared.rs` (run as `--bin abc`), and a `#[path = "x_impl.rs"] mod x;` with a test `t`
    (libtest name `x::t`); the GREEN orders binaries by name and names a module by its declared `mod`
    name.
15. Fix step, code review round 2 (CR2-1, XR2-1; test `pyramid_time::failed_tests`): the RED adds a run
    where test `a` fails and its `---- a stdout ----` block holds `test b ... FAILED` while `b` passes
    (only `a` is failed); the GREEN reads the libtest test lines through `stapel_core::runner::own_lines`.
16. Fix step, code review round 2 (XR2-5; test `pyramid_time::junit_failures`): the RED checks that the
    summary line counts the failed junit test cases; the GREEN counts them there.

## Review

**Reviewers and rounds.** Spec review round 1 (stapel-spec-reviewer); dependency review against STP-52
(stapel-depends; DP-1 and DP-2 of kind merge, so the build waited for the close of STP-52 and started on
main with STP-52 merged in); code review round 1 (stapel-reviewer, stapel-external-reviewer on opus,
stapel-drift on the whole ticket) with fix steps 11 to 14; code review round 2 (the same three; drift
found nothing) with fix steps 15 and 16. Round 2 left no HIGH finding, so no third round was run.

**Checks.** Three `stapel check` runs, each with the case-sensitive TMPDIR: after step 10, after fix step
14 and after fix step 16; every step failed at RED and passes at GREEN and HEAD (step 8 is a coverage
commit), and the suite passed 1381 tests each time (about 790 s). No stand: the ticket promises no screen
output beyond the lines its tests compare, and the times of this repository are not promised.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 2 | 4 | 5 | 0 | defer 1, patch 10 |
| code-review | 1 | drift, external, reviewer | 0 | 8 | 5 | 0 | defer 2, no-change 2, patch 9 |
| code-review | 2 | external, reviewer | 0 | 2 | 6 | 0 | defer 4, patch 4 |
| code-review | merge | external, reviewer | 0 | 0 | 5 | 0 | defer 5 |
| code-review | merge:4deca46a | external, reviewer | 0 | 0 | 5 | 0 | defer 5 |
| dependency | STP-52:c0de9fe6:ae4bbd2a | depends | 0 | 2 | 0 | 0 | patch 2 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 5c1547f | 2026-12-04T18:55:54Z | cached 13, pass 2 |
<!-- stapel:review:end -->

## Summary

`stapel pyramid --time` builds the tests once, then runs the tests of each pair of level and technique per
cargo target with `--exact`, and prints the time of each level, technique and the tests with no level
from the `finished in` seconds of libtest; failed, not-run and incomplete kinds are marked, the run stays
under one cargo slot and `[check] timeout_secs`. Under junit the command runs once and its test cases go
to the line `unfound` until ticket 3 of 5.2d gives them a kind. Without `--time` the output of STP-51 is
unchanged.

- Built: 10 Plan steps (steps 2 and 4 split for their brief size; step 8 a coverage commit, since the slot
  was taken from step 2), 4 fix steps of code review round 1 and 2 of round 2 (step 15 split).
- Waited for STP-52 (DP-1, DP-2 of kind merge); main with STP-52 was merged in before step 1, and the
  merge review round found only LOW findings.
- Checks: three passing `stapel check` runs, the last at the GREEN of fix step 16 (1381 tests, suite
  about 790 s).
- Reviews: spec review round 1; code review rounds 1 and 2 (reviewer, external on opus, drift) and the
  merge round; no third round, since round 2 left no HIGH finding.
- Spec change during the build: AC-4 numbers (a captured `finished in 30.00s` counts for nothing; `unit`
  `example` 0.40 s, `level unit 2 2.9s`); the Time limit case and the Inputs row use 10 s, the least value
  the config allows (intent_gap of step 6).
- Deferred, for the person to decide here or in a later ticket of 5.2d: SR1-11 (count ignored tests per
  pair; note when the cargo start dominates a time), CR1-4 (run stderr goes to null; a junit command split
  on single spaces; a test with no target skipped with no mark), drift-4 (unnamed junit refusals: an
  unreadable report, no command or report, an empty command, an old report that cannot be removed),
  XR2-3 (AC-4 upper bound not asserted), XR2-4 (no cargo error shown for a run that fails to compile),
  XR2-6 (a grandchild that leaves the process group can hold the pipe after the limit), XR2-7 (no test of
  `mod outer { mod inner; }`), MRG-1/XMG-2 (no `--time` test with `.ts` files), MRG-2 (a file declared
  twice is named by the first way found), XMG-1 and XMG-3 (two stale doc comments).
- Agent decisions to overrule if wrong: runs per pair, not per kind, so each test runs once; under junit
  every test case goes to `unfound`; the extra summary line `pyramid: <n> tests failed, <m> runs failed`
  (drift-1); the jest variable on the junit command as in `stapel check` (drift-2); cargo runs and the
  junit command inherit the whole environment, not the allow list of `stapel check` (XR2-2); a run killed
  at the limit adds no time to its kind.
- The merge findings were first imported with the round id `merge` (MR-1, MR-2, XM-1 to XM-3), then again
  with `merge:4deca46a` (MRG-, XMG-); the first five are duplicates.
