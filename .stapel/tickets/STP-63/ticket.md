# STP-63 — Named suites and CI runs

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2d (ledger 2026-11-26 and 2026-11-28); ticket 6 of
`.stapel/features/test-pyramid.md`, requirements R11, R12 and R13.

### Frame

**Problem.** No rule says which tests run while a ticket is built, at push, and at a release or on a
schedule: `stapel check` runs the whole suite, and the only CI run is the check of a ticket branch.

**Plan item:** 5.2d.

**Risk tags:** `interface` (the `[suites]` tables of `stapel.toml`, the command `stapel suite`, the suite
run of `stapel check`, three workflow files of `stapel init`).

**Non-goals.** The proposed target and its review (ticket 7); the pilot target and the e2e tests of this
repository (ticket 8); suites of the junit runner; CI systems other than GitHub Actions; the run time per
kind (`stapel pyramid --time`); the step runs of `stapel check`.

**Promise (closed list).**

1. A project names up to four suites, `ticket`, `push`, `release` and `schedule`, as tables
   `[suites.<name>]` that select tests by level and technique; a bad table is refused with exit 2.
2. `stapel suite NAME` runs the member tests of the suite in one cargo run, prints their counts per
   level and technique and the path of a file that lists them, and exits 1 when a member fails, cargo
   fails, the time runs out or the suite has no member.
3. `stapel suite push` also runs the pyramid guard and exits 1 when the pyramid got worse; `release` and
   `schedule` print the report of `stapel pyramid` and the guard lines as warnings; none writes a file
   of the guards folder.
4. With `[suites.ticket]`, the suite run of `stapel check` at the level `head` runs only its members, with
   the outcomes of the check's suite run as before, and is unverified when a member did not run.
   Without it, or at `full`, the check is as before.
5. `stapel init` writes `.github/workflows/stapel-<name>.yml` for each valid table of `push`, `release`
   and `schedule`, by the rules of `stapel-check.yml`.

Not promised: the junit runner (refused); tests of a target that libtest does not run (`harness =
false`); a non-member that shares a libtest name with a member; that a workflow runs on GitHub (its text
is the golden file); the time of a suite run.

**Prior art.** STP-57 (target, guard), STP-54 (`stapel pyramid --time` runs tests of one kind), STP-33
(`stapel-check.yml` from `stapel init`), STP-45 (`[check] jobs`, `test_threads`).

**Size.** About 700 source and 1300 test lines; 16 Plan steps. Route: full, auto (risk tag).

<!-- stapel:places:begin -->
- places: 4 indexed, 0 unknown, 10 new, 0 not indexed
- new: crates/stapel-cli/src/suites.rs
- place: crates/stapel-cli/src/main.rs
- place: crates/stapel-cli/src/pyramid.rs
- place: crates/stapel-cli/src/check.rs
- place: crates/stapel-cli/src/init.rs
- new: crates/stapel-cli/assets/stapel-push.yml
- new: crates/stapel-cli/assets/stapel-release.yml
- new: crates/stapel-cli/assets/stapel-schedule.yml
- new: crates/stapel-cli/tests/suites.rs
- new: crates/stapel-cli/tests/init_suites.rs
- new: crates/stapel-cli/tests/golden/suite_push.txt
- new: crates/stapel-cli/tests/golden/stapel_push.yml
- new: crates/stapel-cli/tests/golden/stapel_release.yml
- new: crates/stapel-cli/tests/golden/stapel_schedule.yml
- radius: 6 dependent, 0 unit, 0 test, 81 system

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
system crates/stapel-cli/tests/init_process.rs
```
- left out: 47 of 87 lines
<!-- stapel:places:end -->

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-09: Decision (scope, the human): one ticket for R11, R12 and R13, with more than 12 Plan steps.
  Rejected: a split into 6a (suites) and 6b (workflows and the release report).
- 2026-12-09: Decision (selection, the human, recommended): a suite selects by lists of levels and
  techniques; a test with no level or no technique is a member only with `unkinded = true`. Rejected:
  kinds and name masks.
- 2026-12-09: Decision (names, the human, recommended): four fixed names `ticket`, `push`, `release`,
  `schedule`; another name is refused with exit 2. Rejected: free names with a `when` key.
- 2026-12-09: Decision (output, the human, recommended): counts on stdout and the full list of members in
  a file outside git whose path is printed. Rejected: every test name on stdout.
- 2026-12-09: Decision (agent): the junit runner runs its whole command at once and cannot run a subset,
  so a `[suites]` table with the junit runner is refused with exit 2; junit suites are left to a later
  ticket.
- 2026-12-09: Decision (agent): the push workflow runs on every push to a branch that is not a ticket
  branch (`branches-ignore` of the ticket branches, which `stapel-check.yml` covers); the release workflow
  on a published release and by hand; the schedule workflow by `cron`, `0 3 * * 1` unless
  `[suites.schedule] cron` names another.
- 2026-12-09: Decision (agent): `stapel suite push` runs the guard on the working tree and writes no
  baseline, since a CI run commits nothing.
- 2026-12-09: Assumption: the level `full` of `stapel check` means everything, so it ignores
  `[suites.ticket]`, as it ignores `[check] suite_exclude`.

- 2026-12-09: Decision (agent, SR1-1): each axis filters only when its list is present; a test with no
  name on a listed axis is a member only with `unkinded = true`.
- 2026-12-09: Decision (agent, SR1-2, SR1-13): a suite run is the one `cargo test --workspace --locked`
  run of the check with `--exact` and the libtest names of the members, so the check keeps its build,
  log, time limit and outcomes; a suite with no member runs no cargo and fails.
- 2026-12-09: Decision (agent, SR1-3): `suite_exclude` leaves out the members whose libtest name holds an
  entry, before the run, since `--skip` under `--exact` matches whole names only.
- 2026-12-09: Decision (agent, SR1-4, SR1-5): the check lines start with `ticket suite`, not `suite:`;
  the list file of a check holds the ticket key, and every list file is written to a temporary file and
  renamed.
- 2026-12-09: Decision (agent, SR1-9, SR1-10): `cron` is five fields of `0-9 * , - /` separated by one
  space; `stapel init` with a bad suite table warns and writes no suite workflow; a folder at a suite
  workflow path refuses `stapel init` as for `stapel-check.yml`.
- 2026-12-09: Decision (agent, SR1-15): a check record with a ticket suite has `"suite": {"selection":
  "ticket", "members": <n>, ...}`; such a pass counts as a head pass, since the project chose the ticket
  suite for the head check.
- 2026-12-09: Decision (SR1-16, the human): a push workflow on pull requests is deferred.
- 2026-12-09: Decision (agent, spec review round 2): a member on no result line of the run counts as not
  run and fails the suite; at most 500 names go into one cargo run; the list file of `stapel suite` lives
  in the git dir of its worktree; `suite_exclude` applies only to the check, and `stapel suite ticket`
  runs no guard; `pyramid: pass` is no warning; `cron` fields are not checked for range (GitHub refuses a
  bad one).

## Spec

Terms:

- **Suite table**: `[suites.<name>]` of `.stapel/stapel.toml`, `<name>` one of `ticket`, `push`,
  `release`, `schedule`. Keys: `levels` and `techniques`, non-empty lists of names that the active rule
  file of `test-kinds` with the project's additions knows; `unkinded`, a boolean, `false` when absent;
  `cron`, only in `[suites.schedule]`, five fields of `0-9 * , - /` separated by one space. Another name,
  another key, or another type is a **bad table**.
- **Member**: a test that `stapel pyramid` counts in the working tree (the check copy for the check) such
  that, for each axis whose list is present, its name on that axis is in the list; a test with no name on
  a listed axis is a member only with `unkinded = true`. An axis with no list takes every test, so an
  empty table or one with only `unkinded` takes every test.
- **Suite run**: `cargo test --workspace --locked`, with `-j` of `[check] jobs`, then `--`, the
  `--test-threads` of `[check] test_threads`, `--exact` and the libtest names of the members, each once,
  at most 500 names per run, runs one after another within `[check] timeout_secs`, under one cargo slot.
  `[check] suite_exclude` applies only to the check. A member **not run**: one whose libtest name is on
  no `test <name> ...` result line of the runs.
- **Suite output** of `stapel suite NAME`, stdout, in order: `suite <name>: <n> tests`; `level <l> <c>`
  and `technique <t> <c>` for each name with members, in rule-file order; `no-kind <c>`, the members with
  no name on one axis or both, when there are any; `list: <path>`, always, the file written even with no
  member; then one result line: `result: <p> passed, <f> failed, <i> ignored, <r> not run`, `result:
  cargo failed: <cause>`, `result: time limit after <s> s`, or `result: no member`; then `failing:
  <libtest names, ", ">` when members failed and `not run: <names, ", ">` when members were not run. Exit
  0 only for `<f>` = 0 and `<r>` = 0 after runs that ended. **List file**: `<git dir>/stapel/suite-lists/
  <name>.txt` of the worktree where the command runs (`<KEY>-ticket.txt` for a check), one line per member
  `<level> <technique> <path>:<line> <libtest name>` (`-` for no name), written to a temporary file and
  renamed. A golden file holds `{LIST}` for the path.
- **Guard run**: the pyramid guard of STP-57 on the working tree, with the baseline file
  `<guards dir>/pyramid.toml` of the working tree and no write; **guard lines**: the lines it prints from
  `pyramid:` on, and `pyramid: no baseline at <path>` when the file is missing; **warning form**: each
  guard line but `pyramid: pass` with `warning: ` before it. `stapel suite ticket` runs no guard.
- **Release form**: after the result line of a run that ended, the report of `stapel pyramid`, then the
  guard lines in the warning form when the project has a target; nothing after `cargo failed`, `time
  limit` or `no member`.
- **Check suite lines**: `ticket suite: <n> tests` and `ticket suite list: <path>`, before the line
  `suite build:` of the check.
- **Suite workflows**: the golden files `stapel_push.yml`, `stapel_release.yml` and
  `stapel_schedule.yml` with `{PREFIX}`, `{COMMIT}` and, in the schedule file, `{CRON}` filled in; each runs
  `stapel suite <name>`.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel suite push` runs in a fixture with `[suites.push] levels = ["unit"]` whose passing tests are two unit tests and one system test THE stdout equals the golden file `suite_push.txt` with `{LIST}` for the path, the list file holds the two unit tests, the fake cargo had one test run with `--exact` and those two names, and the exit code is 0. | `suites::runs_members` |
| AC-2 | WHEN a suite names `techniques = ["golden"]`, only `levels = ["unit"]` (with a unit test that has no technique), no list, or `levels = ["unit"]` with `unkinded = true` THE members are the golden tests; the unit tests; every test; the unit tests and the tests with no level, in turn. | `suites::members` |
| AC-3 | IF one of two members fails, or is on no result line of the run THEN `stapel suite push` prints `result: 1 passed, 1 failed, 0 ignored, 0 not run` and `failing: <name>`, or `result: 1 passed, 0 failed, 0 ignored, 1 not run` and `not run: <name>`, and exits 1; an ignored member is counted and exits 0. | `suites::member_fails` |
| AC-4 | IF NAME is absent or not one of the four names, or the suite has no table THEN `stapel suite NAME` exits 2 with a message that names the cause and runs no cargo. | `suites::name_refusals` |
| AC-5 | IF a suite table is bad (an empty list, `levels = "unit"`, an unknown level or technique, `unkinded = "yes"`, `cron` outside `schedule`, `cron = 5`, `cron = "0 3 * * 1'"`, another key, another name), the runner is junit, the grammar library is missing, or the folder is outside git THEN `stapel suite push` exits 2 with the cause and runs no cargo. | `suites::table_refusals` |
| AC-6 | WHEN `stapel suite push` runs with a target and a baseline that the working tree makes worse THE stdout holds the guard lines and the exit code is 1 though every member passed; with a pyramid no worse it prints `pyramid: pass` and exits 0; with no baseline file it prints `pyramid: no baseline at <path>`; with no target no guard line; the guards folder is byte for byte as before. | `suites::push_runs_guard` |
| AC-7 | WHEN `stapel suite release` or `stapel suite schedule` runs with passing members on a fixture outside its target and worse than its baseline THE stdout equals the suite output and the release form, the exit code is 0 and the guards folder is as before; with no target only the report follows; IF a member fails THEN the exit code is 1. | `suites::release_reports` |
| AC-8 | IF cargo fails to build or the lock file is out of date, or the time limit runs out THEN `stapel suite push` prints `result: cargo failed: <cause>` or `result: time limit after <s> s` and exits 1; IF the suite has no member THEN it prints `result: no member`, runs no cargo and exits 1. | `suites::run_faults` |
| AC-9 | WHEN `stapel check KEY` at the level `head` runs on a ticket of a fixture with `[suites.ticket] levels = ["unit"]` and `[check] suite_exclude = ["slow"]` THE suite run of the check runs the unit tests whose names do not hold `slow`, with `--exact`, the check prints the check suite lines, its `suite:` line counts only them, the list file holds the ticket key in its name, and the check record has `suite.selection` `ticket` and `suite.members`. | `suites::check_runs_ticket_suite` |
| AC-10 | IF the ticket suite fails to compile, its lock file is out of date, or its time runs out THEN the check prints the `suite:` line of the same fault without a ticket suite; IF it has no member THEN the check prints `suite: unverified: the ticket suite selects no test` and fails. | `suites::check_ticket_suite_faults` |
| AC-11 | IF the fixture has no `[suites.ticket]`, or the check runs at the level `full` THEN the suite run of the check is the run of every test as before, and the check prints no check suite line. | `suites::check_without_ticket_suite` |
| AC-12 | IF `.stapel/stapel.toml` holds a bad table of any suite name, or a suite table with the junit runner THEN `stapel check KEY` at every level exits 2 with the cause of AC-5 and runs no cargo. | `suites::check_bad_suites` |
| AC-13 | WHEN `stapel init` runs in a cargo fixture with the key `ABC-{n}` and the tables `push`, `release` and `schedule` THE three files `.github/workflows/stapel-push.yml`, `stapel-release.yml` and `stapel-schedule.yml` equal the suite workflows, the schedule file with `0 3 * * 1`, and the stdout holds `created: <path>` for each. | `init_suites::writes_workflows` |
| AC-14 | WHEN `stapel init` runs again THE unchanged suite workflows are rewritten as `stapel-check.yml` is; IF one was edited THEN it is kept and the warning of `stapel-check.yml` names it; IF its table was removed THEN the file stays as it is. | `init_suites::reruns` |
| AC-15 | IF the project has no suite table but `ticket`, its runner is junit, its key has no `<PREFIX>-{n}` form, or a suite table is bad THEN `stapel init` writes no suite workflow and warns for the bad table, and its other output and exit code are as before; IF a folder stands at a suite workflow path THEN `stapel init` exits 2 and writes nothing. | `init_suites::no_workflows` |
| AC-16 | WHEN `[suites.schedule]` has `cron = "15 2 * * *"` THE schedule workflow holds that cron in place of `0 3 * * 1`. | `init_suites::schedule_cron` |
| AC-17 | IF two members in two test files share one libtest name and one of them fails THEN `stapel suite push` counts each result line, lists the name in `failing:` and exits 1. | `suites::duplicate_names` |
| AC-18 | WHEN `stapel init` writes a suite workflow THE workflow runs `stapel grammar build` before `stapel suite <name>`. | `init_suites::writes_workflows` |
| AC-19 | IF `[pyramid] target` is bad THEN `stapel suite NAME` exits 2 with the cause that `stapel check` gives and runs no cargo. | `suites::bad_target` |
| AC-20 | WHEN `stapel suite push` runs in a linked worktree THE list file is in the git dir of that worktree, not in the common git dir. | `suites::runs_members` |
| AC-21 | IF the ticket suite cannot be selected in the check copy (its table is bad at the checked commit) THEN the check prints `suite: unverified: the ticket suite cannot be read: <cause>`, writes its record and exits 1. | `suites::check_ticket_suite_unreadable` |
| AC-22 | IF a member of the ticket suite is on no result line of the check's suite run THEN the check prints `suite: unverified: <r> members of the ticket suite did not run: <names>` and exits 1. | `suites::check_ticket_suite_not_run` |
| AC-23 | WHEN a suite has 501 members THE stapel suite run and the check's suite run each make two cargo runs, of 500 and 1 names, and count 501 results. | `suites::many_members` |

## Test plan

Integration tests in two new files `crates/stapel-cli/tests/suites.rs` and
`crates/stapel-cli/tests/init_suites.rs`. The suite fixtures are git repositories in a temporary folder
with the fake cargo and the grammar library of `pyramid_time.rs` (the fake cargo records its arguments
and can fail a named test, fail the build or sleep; no nested build), a rule file of `test-kinds`, and
`[suites.*]` tables; the check fixtures are those of `pyramid_guard.rs` and `check_times.rs`. Light
tests: `stapel cargo test -j 4 -p stapel-cli --test suites --test init_suites -- --test-threads=4`;
before each GREEN also `--test ticket_drift` (the ticket lint) and `--test fixtures` (the private-data
test); steps 9 to 12 also `--test pyramid_guard --test check --test check_times --test check_levels
--test check_failing`, steps 13 to 16 also `--test init_workflow --test init`.

| Category | Cases | Tests |
|---|---|---|
| Members run | two unit and one system test, `levels = ["unit"]`; the list file; the fake cargo arguments; a linked worktree: the list file in the git dir of the worktree | `suites::runs_members` |
| Selection | an empty `[suites.push]`; only `unkinded = true`; `techniques = ["golden"]`; `levels = ["unit"]` with a unit test of no technique; no list; `unkinded = true` with a test of no level; a test of no level, `unkinded` absent | `suites::members` |
| Member fails | one of two members fails; one is on no result line; one is ignored | `suites::member_fails` |
| Name refusals | no NAME; `stapel suite nightly`; no `[suites.push]` | `suites::name_refusals` |
| Table refusals | `levels = []`; `techniques = []`; `levels = "unit"`; `levels = ["huge"]`; `techniques = ["fuzz"]`; `unkinded = "yes"`; `cron` in `[suites.push]`; `cron = 5`; `cron = "0 3 * * 1'"`; a key `tests`; `[suites.nightly]`; `runner = "junit"`; no grammar library; a folder outside git | `suites::table_refusals` |
| Push guard | worse than the baseline; no worse; no baseline file; no target; the guards folder byte for byte | `suites::push_runs_guard` |
| Release report | `release` and `schedule`, outside the target and worse; no target; a failing member; the guards folder byte for byte | `suites::release_reports` |
| Run faults | the build fails; `--locked` with a stale lock; the time limit; no member | `suites::run_faults` |
| Check ticket suite | `[suites.ticket] levels = ["unit"]` and `suite_exclude = ["slow"]` at `head`; the record's `suite.selection` | `suites::check_runs_ticket_suite` |
| Check suite faults | compile error; stale lock; time limit; no member | `suites::check_ticket_suite_faults` |
| Check as before | no `[suites.ticket]`; `[suites.ticket]` at `full` | `suites::check_without_ticket_suite` |
| Check bad suites | `levels = ["huge"]` in `[suites.push]`, at `steps`, `head`, `full`; `[suites.ticket]` with `runner = "junit"` at `full` | `suites::check_bad_suites` |
| Workflows | key `ABC-{n}`, the three tables | `init_suites::writes_workflows` |
| Init again | unchanged; edited; table removed | `init_suites::reruns` |
| No workflows | only `[suites.ticket]`; junit runner; key `T{n}`; `levels = ["huge"]` in `[suites.push]`; a folder at `.github/workflows/stapel-push.yml` | `init_suites::no_workflows` |
| Cron | `cron = "15 2 * * *"` | `init_suites::schedule_cron` |
| Duplicate names | `tests/a.rs` and `tests/b.rs` both define `smoke`, one fails | `suites::duplicate_names` |
| Bad target | `[pyramid] target` with an unknown level, for `push` and `release` | `suites::bad_target` |
| Check suite unreadable | `[suites.ticket]` bad at HEAD, valid in the working tree | `suites::check_ticket_suite_unreadable` |
| Check suite not run | the fake cargo prints no result line for one member | `suites::check_ticket_suite_not_run` |
| Many members | 501 unit tests, `stapel suite push` and `stapel check` at `head` | `suites::many_members` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `stapel suite NAME` | one of four names | — | absent: refused by the argument parser, exit 2 | another name: exit 2 | byte for byte | `suites::name_refusals` |
| `levels`, `techniques` | list of names | 1 name / every name of the axis | `[]`: exit 2; absent: the axis takes every test | an unknown name, not a list: exit 2 | names byte for byte | `suites::members`, `suites::table_refusals` |
| `unkinded` | boolean | — | absent: `false` | not a boolean: exit 2 | — | `suites::members`, `suites::table_refusals` |
| `cron` | string of five fields | — | absent: `0 3 * * 1` | not a string, outside `schedule`, another character or field count: exit 2 | written byte for byte | `init_suites::schedule_cron`, `suites::table_refusals` |
| `[suites.<name>]` | table | none / four | none: as before | another name, another key: exit 2 | — | `suites::table_refusals`, `suites::check_without_ticket_suite` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| cargo | a member fails; a member is ignored | exit 1 with `failing:`; counted as ignored | `suites::member_fails` |
| cargo | the build fails; `Cargo.lock` out of date under `--locked` | `result: cargo failed: <cause>`, exit 1; in the check the suite line as before | `suites::run_faults`, `suites::check_ticket_suite_faults` |
| cargo | the time limit | `result: time limit after <s> s`, exit 1 | `suites::run_faults` |
| cargo | a workspace with several packages | one `--workspace` run | `suites::runs_members` |
| cargo | more members than 500 | not promised (Design splits the names into runs of 500) | not promised |
| cargo | a target with `harness = false` | not promised | not promised |
| cargo | `.cargo/config.toml`, `CARGO_*`, `RUSTFLAGS`, another cargo on `PATH` | as `stapel check` reads `[check] cargo` | not promised |
| cargo | the slots of `[cargo] slots` are taken | waits for a slot, as every cargo run | not promised |
| grammar library | missing | exit 2 with the cause of `stapel pyramid` | `suites::table_refusals` |
| guards folder | no baseline; a baseline worse; no target | the guard lines; no write | `suites::push_runs_guard` |
| git | a linked worktree | the list file in the common git dir | `suites::runs_members` |
| git | a folder outside git | exit 2 | `suites::table_refusals` |
| GitHub Actions | the workflow runs | not promised; the text is checked | not promised |

**Review Focus:** a member named by two targets of one package (`suites::runs_members`, the name once in
the run); exactly one member (`suites::members`); a ticket suite whose every member holds a
`suite_exclude` entry (`suites::check_ticket_suite_faults`, no member).

**Author self-check.** Done on 2026-12-09, again after spec review round 1: each promise item maps to a
criterion (1: AC-2, AC-4, AC-5, AC-12; 2: AC-1, AC-3, AC-8; 3: AC-6, AC-7; 4: AC-9, AC-10, AC-11; 5:
AC-13 to AC-16).

## Design

### Facts

- F-1: `crates/stapel-cli/src/pyramid.rs` `counted_tests`, `level_for` and `technique_for` give the
  tests and their kinds; `guard` prints the guard lines (STP-57); `run` prints the report.
- F-2: `crates/stapel-cli/src/check.rs` `suite` builds the one cargo run of the suite with `--skip` for
  `suite_exclude`, and classifies a compile error, a stale lock and the time limit.
- F-3: `crates/stapel-cli/src/init.rs` `plan_workflow` writes `stapel-check.yml` from an asset with
  `{PREFIX}` and `{COMMIT}`, keeps an edited file by its marker line, and `check_workflow_path` refuses a
  folder at the path.
- F-4: `crates/stapel-core/src/config.rs` reads `.stapel/stapel.toml`.

### Shape

- `crates/stapel-cli/src/suites.rs` (new): the suite tables (read and refuse), the members, the list
  file, the suite run and output, and `run(name)` for the command.
- `crates/stapel-cli/src/main.rs`: the command `suite` with one argument.
- `crates/stapel-cli/src/pyramid.rs`: the guard with a baseline read from the working tree and no write,
  and the report lines for the release form.
- `crates/stapel-cli/src/check.rs`: at `head`, with `[suites.ticket]`, the suite run passes `--exact` and
  the members in place of `--skip`; a bad table refuses before cargo.
- `crates/stapel-cli/src/init.rs` and three assets `crates/stapel-cli/assets/stapel-push.yml`,
  `stapel-release.yml`, `stapel-schedule.yml`: the suite workflows by the rules of `plan_workflow`.

### Decisions

- 2026-12-09: Decision (agent): the suite tables are read in `stapel-cli`, next to the rule files of
  `test-kinds`, since their names are checked against those files.
- 2026-12-09: Decision (XR1-6, the human): widen promise 4: the check's ticket suite is unverified when
  a member did not run (AC-22).
- 2026-12-09: Decision (agent, XR1-8): a folder at a suite workflow path exits 2 as AC-15 says, though
  a folder at `stapel-check.yml` exits 1; listed in the Summary.

### As built

- `suites.rs`: `read_tables` and `read_table` validate every `[suites.*]` table; `refuse_bad` is the
  check's entry; `select` gives the members; `list_text` and the temporary-file rename write the list;
  `run` makes chunks of 500 names, each in its own process group with the deadline of
  `[check] timeout_secs`, and classifies a cargo fault by the text of its output.
- `pyramid.rs`: `guard_run` and `guard_run_warned` run `guard` with no write; an empty head prints plain
  `pyramid: pass`; `out::capture` keeps the stdout of `say!` for the warning form.
- `check.rs`: `Runner::ticket_members` selects in the check copy at `head`; `Runner::suite(skip,
  chosen)` passes `--exact` and the names in chunks of 500 and sums the results; `refuse_bad` runs
  right after `refuse_bad_target`.
- `init.rs`: `plan_suite_workflows` after `plan_workflow`; `check_suite_paths` after
  `check_workflow_path`; `init::run` returns `Fail`, with `From<String>` mapping old errors to exit 1.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `suites::runs_members` |
| AC-2 | `suites::members` |
| AC-3 | `suites::member_fails` |
| AC-4 | `suites::name_refusals` |
| AC-5 | `suites::table_refusals` |
| AC-6 | `suites::push_runs_guard` |
| AC-7 | `suites::release_reports` |
| AC-8 | `suites::run_faults` |
| AC-9 | `suites::check_runs_ticket_suite` |
| AC-10 | `suites::check_ticket_suite_faults` |
| AC-11 | `suites::check_without_ticket_suite` |
| AC-12 | `suites::check_bad_suites` |
| AC-13 | `init_suites::writes_workflows` |
| AC-14 | `init_suites::reruns` |
| AC-15 | `init_suites::no_workflows` |
| AC-16 | `init_suites::schedule_cron` |
| AC-17 | `suites::duplicate_names` |
| AC-18 | `init_suites::writes_workflows` |
| AC-19 | `suites::bad_target` |
| AC-20 | `suites::runs_members` |
| AC-21 | `suites::check_ticket_suite_unreadable` |
| AC-22 | `suites::check_ticket_suite_not_run` |
| AC-23 | `suites::many_members` |

## Plan

Route: full (tag `interface`), auto. Each step names its files by path.

1. Members run (AC-1; test `suites::runs_members`): the RED adds `crates/stapel-cli/tests/suites.rs`
   with its fixture and the golden file `crates/stapel-cli/tests/golden/suite_push.txt`; the GREEN adds
   `crates/stapel-cli/src/suites.rs` with the suite run and the list file, and the command in
   `crates/stapel-cli/src/main.rs`.
2. Selection (AC-2; test `suites::members`): the RED adds the test to
   `crates/stapel-cli/tests/suites.rs`; the GREEN adds `techniques`, absent lists and `unkinded` in
   `crates/stapel-cli/src/suites.rs`.
3. Member fails (AC-3; test `suites::member_fails`): the RED adds the test; the GREEN prints the result
   and `failing:` lines and exits 1 in `crates/stapel-cli/src/suites.rs`.
4. Name refusals (AC-4; test `suites::name_refusals`): the RED adds the test; the GREEN refuses a name
   and a missing table in `crates/stapel-cli/src/suites.rs`.
5. Table refusals (AC-5; test `suites::table_refusals`): the RED adds the test; the GREEN refuses bad
   tables, the junit runner, a missing grammar library and a folder outside git in
   `crates/stapel-cli/src/suites.rs`.
6. Push guard (AC-6; test `suites::push_runs_guard`): the RED adds the test; the GREEN runs the guard
   with no write from `crates/stapel-cli/src/suites.rs` through `crates/stapel-cli/src/pyramid.rs`.
7. Release report (AC-7; test `suites::release_reports`): the RED adds the test; the GREEN prints the
   report and the guard lines in the warning form in `crates/stapel-cli/src/suites.rs`.
8. Run faults (AC-8; test `suites::run_faults`): the RED adds the test; the GREEN prints the fault
   result lines and refuses a suite with no member in `crates/stapel-cli/src/suites.rs`.
9. Check ticket suite (AC-9; test `suites::check_runs_ticket_suite`): the RED adds the test; the GREEN
   runs the members with `--exact` in the suite run of `crates/stapel-cli/src/check.rs`.
10. Check suite faults (AC-10; test `suites::check_ticket_suite_faults`): one coverage commit when the
    test passes before any code, else a RED and a GREEN in `crates/stapel-cli/src/check.rs`.
11. Check as before (AC-11; test `suites::check_without_ticket_suite`): one coverage commit when the test
    passes before any code, else a RED and a GREEN in `crates/stapel-cli/src/check.rs`.
12. Check bad suites (AC-12; test `suites::check_bad_suites`): the RED adds the test; the GREEN refuses
    a bad table before cargo in `crates/stapel-cli/src/check.rs`.
13. Workflows (AC-13; test `init_suites::writes_workflows`): the RED adds
    `crates/stapel-cli/tests/init_suites.rs` and the golden files
    `crates/stapel-cli/tests/golden/stapel_push.yml`, `stapel_release.yml`, `stapel_schedule.yml`; the
    GREEN adds the assets `crates/stapel-cli/assets/stapel-push.yml`, `stapel-release.yml`,
    `stapel-schedule.yml` and their writes in `crates/stapel-cli/src/init.rs`.
14. Init again (AC-14; test `init_suites::reruns`): one coverage commit when the test passes before any
    code, else a RED and a GREEN in `crates/stapel-cli/src/init.rs`.
15. No workflows (AC-15; test `init_suites::no_workflows`): the RED adds the test; the GREEN writes no
    suite workflow for the junit runner, a key with no prefix and a bad table, and refuses a folder at a
    path in `crates/stapel-cli/src/init.rs`.
16. Cron (AC-16; test `init_suites::schedule_cron`): the RED adds the test; the GREEN fills `{CRON}`
    from `[suites.schedule] cron` in `crates/stapel-cli/src/init.rs`.

Fix steps after code review round 1:

17. Duplicate names (AC-17; DR1-1, XR1-1, XR1-11; test `suites::duplicate_names`): the RED adds the
    test to `crates/stapel-cli/tests/suites.rs`; the GREEN counts each result line and keeps a failure
    of a name in `crates/stapel-cli/src/suites.rs`.
18. Grammar build in the workflows (AC-18; XR1-2; test `init_suites::writes_workflows`): the RED adds
    the step to the golden files `crates/stapel-cli/tests/golden/stapel_push.yml`, `stapel_release.yml`,
    `stapel_schedule.yml`; the GREEN adds it to the assets `crates/stapel-cli/assets/stapel-push.yml`,
    `stapel-release.yml`, `stapel-schedule.yml`.
19. Bad target (AC-19; XR1-3; test `suites::bad_target`): the RED adds the test; the GREEN refuses a bad
    target before cargo in `crates/stapel-cli/src/suites.rs`.
20. List file per worktree (AC-20; XR1-4; test `suites::runs_members`): the RED changes the worktree
    case of the test; the GREEN uses the git dir of the worktree in `crates/stapel-cli/src/suites.rs`.
21. Check suite unreadable (AC-21; XR1-5, CR1-2, XR1-12; test `suites::check_ticket_suite_unreadable`):
    the RED adds the test; the GREEN turns an error of the ticket suite selection into an unverified
    suite in `crates/stapel-cli/src/check.rs`.
22. Check suite not run (AC-22; XR1-6, CR1-3; test `suites::check_ticket_suite_not_run`): the RED adds
    the test; the GREEN compares the result lines with the members in `crates/stapel-cli/src/check.rs`.
23. Many members (AC-23; XR1-7; test `suites::many_members`): one coverage commit when the test passes
    before any code, else a RED and a GREEN in `crates/stapel-cli/src/suites.rs` and
    `crates/stapel-cli/src/check.rs`.

## Review

Reviewers: stapel-spec-reviewer (spec rounds 1 and 2); stapel-reviewer, stapel-external-reviewer
(opus) and stapel-drift (code rounds 1 and 2). Round 1 found two HIGH defects inside the promise
(XR1-1: a failure hidden by a shared libtest name; XR1-2: the workflows had no grammar build) and six
MEDIUM; fix steps 17 to 23 answer them, and round 2 confirmed each fix. Round 2 found no HIGH; its one
MEDIUM (XR2-1, a non-member with a member's name) is on the Not promised list. The steps check and the
head check, with the whole suite of 1555 tests, passed at 35f355a with a case-sensitive TMPDIR.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 2 | 11 | 3 | 0 | defer 1, patch 15 |
| spec-review | 2 | reviewer | 1 | 6 | 2 | 0 | patch 9 |
| code-review | 1 | drift, external, reviewer | 2 | 6 | 8 | 0 | defer 4, patch 12 |
| code-review | 2 | external, reviewer | 0 | 1 | 6 | 0 | defer 6, no-change 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | 35f355a | 2026-12-09T12:31:10Z | cached 14, pass 6 |
| head | pass | 35f355a | 2026-12-09T12:54:08Z | cached 20 |
<!-- stapel:review:end -->

## Summary

Done: named suites `ticket`, `push`, `release` and `schedule` as `[suites.<name>]` tables; the command
`stapel suite NAME` with counts, a list file, the push guard and the release report; the ticket suite of
`stapel check` at `head`; three workflows from `stapel init`. 23 criteria, 23 steps (16 planned, 7 fix
steps); steps 11, 14 and 23 are coverage commits.

Agent decisions for the person to overrule: junit suites refused (exit 2); the push workflow ignores
ticket branches; no baseline write in any suite run; `cron` checked for characters, not ranges; at most
500 names per cargo run; `suite_exclude` only in the check; a folder at a suite workflow path exits 2
while one at `stapel-check.yml` exits 1 (XR1-8).

Deferred: SR1-16 (the push workflow on pull requests, the person); the LOW findings, by the person on
2026-12-09: `--no-fail-fast` (CR1-1, XR1-9); a ticket table in only the working tree or HEAD, `1
members`, non-member counts in the check (CR2-1, CR2-2, XR2-4); `stapel init` exit codes and the first
init warning (XR1-8, XR2-3, XR1-10); a pyramid report error after a release run, the guard line for an
empty head (XR2-2, CR2-3).
