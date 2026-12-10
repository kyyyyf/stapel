# STP-64 — The upkeep of the pyramid target

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2d-2 (ledger 2026-11-26); ticket 7 of
`.stapel/features/test-pyramid.md`, requirements R14, R15 and R16.

### Frame

**Problem.** A project gets its pyramid target only when a person writes `[pyramid.target]` by hand, with
no proposal; nothing says when the target no longer fits; and a target can change in `stapel.toml` with no
decision of the person.

**Plan item:** 5.2d.

**Risk tags:** `interface` (the commands `stapel pyramid propose` and `stapel pyramid set`, the action
`review-pyramid` of `stapel next`, the flag lines of the release and schedule suites, a new failure of
`stapel check`), `guard` (the dialog of `stapel pyramid set` in the PreToolUse guard), `data` (writes
`.stapel/stapel.toml` and decision records of the ledger).

**Non-goals.** The pilot target and the e2e tests of this repository (ticket 8); suites of the junit
runner; kinds of project other than program, library, service and ui; a target for each crate or package
of a workspace; a comparison of the reasons of departures by their meaning.

**Promise (closed list).**

1. `stapel pyramid propose [--kind K]` takes the kind of project from `--kind` or detects it by the
   signals of a shipped data file for the runner, and prints the kind, where it came from, the proposed
   tolerance and range of each level with the current share, and the command that writes it; it writes no
   file. An unknown `--kind`, or no detected kind with no `--kind`, is refused with exit 2.
2. `stapel pyramid set [--kind K] --reason R` is a plain command with a permission dialog: it writes the
   tolerance and the ranges of the proposal into `.stapel/stapel.toml`, keeps every other line of the file
   byte for byte, and appends one `decision` record whose note names the target. In an agent's shell
   without a grant it is refused. An empty reason, no `[guards] dir`, no `[check]` table or a target in a
   form the command does not rewrite is refused with exit 2 and changes nothing.
3. `stapel init` and `stapel pyramid` in a project with no target print one line that names
   `stapel pyramid propose`.
4. The release and schedule runs of `stapel suite` print a flag line for each of: the share of tests with
   no level grew over the last N closed tickets; a level of the target got no new test in the last N
   closed tickets; one level has departure Decisions in two or more of the last N closed tickets (with
   their reasons). With a target they print one review line at every run. Flags block nothing; with less history than
   two closed tickets with counts, one line says so.
5. `stapel next` names the action `review-pyramid` before `new-ticket` when a flag of item 4 holds that
   did not hold at the last decision record about the target, or N tickets closed since that record; a
   decision record that starts `pyramid reviewed:` or `pyramid target:` ends it. N is
   `[pyramid] review_every`, 10 when absent.
6. `stapel check` fails when the target at HEAD differs from the target at the base of the ticket and no
   decision record names the target of HEAD; its line prints the note to record.

Not promised: a detected kind in a workspace whose packages are of several kinds beyond the order of the
data file; a flag from check records written before this ticket (they lack the count of tests with no
level); that a proposed target fits the project (the person decides in the dialog); a change of the target
by a commit outside a ticket.

**Prior art.** STP-57 (the target, the guard and `stapel pyramid accept` with its dialog and grant), STP-63
(the release and schedule suites), STP-60 (departure Decisions `Decision (pyramid, <level>)`), STP-51 (the
rule data of the kinds).

**Size.** About 1100 source and 1800 test lines; about 20 Plan steps. Route: full, auto (risk tags).

<!-- stapel:places:begin -->
- places: 11 indexed, 0 unknown, 9 new, 1 not indexed
- new: crates/stapel-cli/src/upkeep.rs
- place: crates/stapel-cli/src/pyramid.rs
- place: crates/stapel-cli/src/test_kinds.rs
- place: crates/stapel-cli/src/main.rs
- place: crates/stapel-cli/src/init.rs
- place: crates/stapel-cli/src/suites.rs
- place: crates/stapel-cli/src/check.rs
- place: crates/stapel-cli/src/next.rs
- place: crates/stapel-core/src/next.rs
- place: crates/stapel-core/src/dialog.rs
- place: crates/stapel-core/src/guard.rs
- place: crates/stapel-core/src/records.rs
- new: crates/stapel-cli/assets/config/test-kinds/targets.toml
- place: crates/stapel-cli/assets/skill.md
- new: crates/stapel-cli/tests/pyramid_propose.rs
- new: crates/stapel-cli/tests/pyramid_set.rs
- new: crates/stapel-cli/tests/pyramid_flags.rs
- new: crates/stapel-cli/tests/check_target_change.rs
- new: crates/stapel-cli/tests/next_pyramid_review.rs
- new: crates/stapel-cli/tests/golden/pyramid_propose_library.txt
- new: crates/stapel-cli/tests/golden/suite_release_flags.txt
- radius: 39 dependent, 0 unit, 2 test, 81 system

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
- left out: 82 of 122 lines
<!-- stapel:places:end -->

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-09: Decision (scope, the human): one ticket for R14, R15 and R16. Rejected: a split into R14
  with the check part of R16, and R15 with the rest of R16; R14 only.
- 2026-12-09: Decision (kind, the human, recommended): the kind is detected from the files of the project
  by signals in data and shown in the dialog; `--kind` overrides it. Rejected: `--kind` only; detection
  only.
- 2026-12-09: Decision (ranges, the human, recommended): the ranges of each kind are shipped data; the
  proposal shows the current share next to each range and does not bend the range to it, since a distance
  from the target is a warning (R8). Rejected: ranges widened to the current shares; the current shares
  as the target.
- 2026-12-09: Decision (dialog, the human, recommended): `stapel pyramid propose` writes nothing;
  `stapel pyramid set` writes the target and a decision record in its permission dialog; `stapel init`
  and `stapel pyramid` name the proposal. Rejected: a dialog inside `stapel init`.
- 2026-12-09: Decision (agent): the closed tickets are the tickets of the `catches` records of the ledger,
  in ledger order; a closed ticket's counts are the `pyramid` counts of its newest check record, which
  gets the count of tests with no level from this ticket on.
- 2026-12-09: Decision (agent): departures are grouped by level, since a program cannot compare free
  reasons; the flag prints the reasons for the person to judge.
- 2026-12-09: Decision (agent): a target changed by hand is recorded with
  `stapel ledger add --kind decision` and the note that the failing check prints, so no other command
  is needed for a target the proposal does not give.
- 2026-12-09: Decision (XR2-1, the human): widen promise item 5 now: a flag that already held at the
  newest review decision makes no review point; only a new flag or N closes do (AC-26). Rejected: defer
  to the pilot ticket; a plan item of its own.

## Spec

Terms (the others are those of STP-51 to STP-63: level, rule file of the runner, pyramid, share, target,
baseline, pyramid guard, departure Decision, release and schedule suites):

- **Kind of project**: one of `program`, `library`, `service`, `ui`.
- **Target data**: the file `.stapel/config/test-kinds/targets.toml` that `stapel init` installs: the
  default tolerance, the order of the kinds, for each kind a range `[low, high]` per level it names, and
  the **signals** of each runner. A signal names a kind and one condition on the files of the project;
  the kind of the first signal in file order whose condition holds is the **detected kind**. The
  conditions: a cargo `dependency` signal holds when a key of `[dependencies]` of a tracked `Cargo.toml`
  equals one of its names; a cargo `binary` signal when a tracked `Cargo.toml` has `[[bin]]` or a
  `src/main.rs` beside it; a cargo `lib` signal when a tracked `Cargo.toml` has a `src/lib.rs` beside
  it; a junit `dependency` signal when a key of `dependencies` of the tracked
  `package.json` at the top equals one of its names; a junit `bin` signal when it has the key `bin`; a
  junit `package` signal when it exists. Dev-dependencies are never read. The shipped order is `ui`,
  `service`, `program`, `library`.
- **Proposal**: the tolerance and the ranges of the kind of `--kind`, else of the detected kind, with the
  levels in the order of the rule file of the runner.
- **Target form**: `tolerance <t>; <level> <low>-<high>, ...` for every level of the rule file, in its
  order, a level not named in `[pyramid.target]` as `0-100`, with the tolerance 5 when
  `[pyramid] tolerance` is absent; `none` when the
  project has no target. Two targets are the same when their target forms are equal byte for byte.
- **Reference commit** of a ticket: the merge base of HEAD with the base branch of the ticket, as the
  review pack takes it; the ticket base when there is no such merge base; none when the ticket has no
  base. The check reads the target forms of the committed `.stapel/stapel.toml` at HEAD and at the
  reference commit.
- **Target decision**: a ledger record of the kind `decision` whose note starts, byte for byte, with
  `pyramid target: <target form>: `. **Review decision**: a ledger record of the kind `decision` whose note
  starts with `pyramid reviewed: ` or `pyramid target: `.
- **Closed tickets**: the tickets of the `catches` records of the ledger, each once, in the order of their
  first record; a ticket **closed after** a ledger record is one whose first `catches` record follows
  that record in the ledger; the **window** is the last N of them, N from `[pyramid] review_every` (a whole number from
  1 to 1000, 10 when absent). A closed ticket's **counts** are the `pyramid.counts` and
  `pyramid.no_level` of its newest check record that has both.
- **Flags**, computed over the window when the project has a target: **no-level flag** when the share of
  `no_level` in `no_level` plus the sum of the counts is higher in the newest ticket with counts than in
  the oldest; **level flag** for each level named in `[pyramid.target]` with a range that starts above 0
  and whose count in the newest ticket
  with counts is not above its count in the oldest; **departure flag** for each level with a departure
  Decision in two or more tickets of the window. The no-level and level flags need two tickets with counts
  in the window. A ticket with a sum of 0 and no test of no level has a no-level share of 0. Shares
  compare as exact fractions. `review_every` is read only when the project has a target.
- **Flag lines**, after the release form and only when the project has a target, in this order:
  `pyramid: flags: <k> of 2 closed tickets with counts` when fewer than two tickets of the window have
  counts; `pyramid: flag: no-level share <a> to <b> over <k> tickets` (shares with one decimal);
  `pyramid: flag: level <level> got no new test in <k> tickets` for each level flag in the order of the
  rule file; `pyramid: flag: departures from <level> in <k> tickets: <KEY>: <reason>; <KEY>: <reason>`
  for each departure flag; then always the review line
  `pyramid: review the target with the person: stapel pyramid propose`. In the no-level and level
  lines `<k>` is the number of window tickets with counts; in a departure line it is the number of
  window tickets with a departure Decision of that level. The golden file
  `suite_release_flags.txt` holds the lines of AC-11.
- **Review point**: the project has a target, no ticket is open on the current branch, and either N
  tickets closed after the newest review decision (all of them when there is none), or a **new flag**
  holds and at least one ticket closed after it. A flag is new when no flag of the same kind and level
  (the no-level flag; the level flag of a level; the departure flag of a level) held over the window that
  ends with the last ticket closed before the newest review decision; with no review decision every flag
  is new.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel pyramid propose` runs in a cargo fixture whose one package has only `src/lib.rs` and three counted tests THE stdout equals the golden file `pyramid_propose_library.txt` (the line `kind: library (detected)`, the tolerance, one line `propose <level> <low>-<high> share <s>` per level, the `stapel pyramid set` command), the exit code is 0 and `git status --porcelain` is as before. | `pyramid_propose::library_proposal` |
| AC-2 | WHEN `stapel pyramid propose` runs in a cargo fixture with `src/main.rs`, a cargo fixture whose package depends on `axum`, and junit fixtures whose `package.json` depends on `react`, depends on `express`, has a `bin` key, or has none of these THE kind line names `program`, `service`, `ui`, `service`, `program` and `library` in turn, each with `(detected)`; a library with `axum` only in `[dev-dependencies]` is `library`, and a package with `src/main.rs` and `axum` is `service`. | `pyramid_propose::detects_kinds` |
| AC-3 | WHEN `--kind service` is given in the library fixture of AC-1 THE kind line is `kind: service (--kind)` and the ranges are those of `service` in the target data. | `pyramid_propose::kind_option` |
| AC-4 | IF `--kind` is not a kind of project, no signal holds and no `--kind` is given, the target data is missing, or it names an unknown level, a range not of two whole numbers from 0 to 100 with low not above high, or ranges whose lows sum above 100 or highs below 100 THEN `stapel pyramid propose` exits 2 with the cause and writes nothing. | `pyramid_propose::refusals` |
| AC-5 | WHEN `stapel pyramid` or `stapel init` runs in a project with no target THE stderr holds the line `note: no pyramid target; see stapel pyramid propose`; with a target it does not. | `pyramid_propose::no_target_note` |
| AC-6 | WHEN `stapel pyramid set --kind library --reason R` runs with a grant on the ticket branch of a fixture with `[guards] dir`, `[check]` and no `[pyramid]` THE `.stapel/stapel.toml` gains the tables `[pyramid]` with the tolerance and `[pyramid.target]` with the proposal after its old bytes, the ledger gains one decision of the ticket with the note `pyramid target: <target form>: R`, `stapel pyramid` prints the target lines of the proposal, and the exit code is 0. | `pyramid_set::writes_target` |
| AC-7 | WHEN the fixture already has `[pyramid]` with a `tolerance` line and a `[pyramid.target]` table with other keys before and after them THE `stapel pyramid set` replaces only the tolerance line and the lines of `[pyramid.target]`; every other line, comments included, is byte for byte as before. | `pyramid_set::rewrites_target` |
| AC-8 | IF the reason is empty, there is no ticket, `[guards] dir` or `[check]` is absent, the target is written as an inline table, as dotted keys or with a subtable, the kind is refused as in AC-4, or the file written would not read as the proposal THEN `stapel pyramid set` exits 2 with the cause, and `.stapel/stapel.toml` and the ledger are byte for byte as before. | `pyramid_set::refusals` |
| AC-9 | IF `stapel pyramid set` runs in an agent's shell with no grant THEN it exits 1 and changes nothing. | `pyramid_set::set_dialog` |
| AC-10 | WHEN `stapel check KEY` runs the pyramid guard on a fixture with a target THE check record's `pyramid` field holds `no_level`, the count of tests with no level, next to `counts`. | `pyramid_flags::record_no_level` |
| AC-11 | WHEN `stapel suite release` runs with passing members on a fixture with a target and three closed tickets whose counts raise the no-level share, leave the level `system` with no new test, and hold `Decision (pyramid, unit)` in two of them THE stdout ends with the flag lines of the golden file `suite_release_flags.txt` and the exit code is 0. | `pyramid_flags::release_flags` |
| AC-12 | WHEN each condition of AC-11 holds alone THE release run prints only its flag line and the review line; WHEN none holds THE only line after the report is the review line. | `pyramid_flags::each_flag` |
| AC-13 | IF the window has fewer than two closed tickets with counts THEN the release run prints the line `pyramid: flags: <k> of 2 closed tickets with counts`, still prints a departure flag, and exits as the members decide. | `pyramid_flags::short_history` |
| AC-14 | WHEN `[pyramid] review_every = 2` THE window is the last two closed tickets; IF it is 0, 1001, or not a whole number THEN `stapel suite release` and `stapel next` exit 2 with the cause when the project has a target; with no target, and in `stapel suite push`, `ticket`, `stapel pyramid` and `stapel check`, the key is not read. | `pyramid_flags::review_every` |
| AC-15 | WHEN `stapel next` runs at a review point THE action is `review-pyramid`, before `new-ticket`, with the commands `stapel pyramid propose` and `stapel ledger add --kind decision --note "pyramid reviewed: <text>" <KEY>` of the newest closed ticket; IF a review decision follows the last close, a ticket is open on the branch, or the project has no target THEN the action is as before. | `next_pyramid_review::names_review` |
| AC-16 | IF the target form at HEAD differs from the target form at the reference commit and no target decision of the ticket names the target form of HEAD THEN `stapel check KEY` at every level prints `pyramid target: changed with no decision; record: stapel ledger add --kind decision --note "pyramid target: <form>: <reason>" KEY`, records `target` with the outcome `undecided` and exits 1. | `check_target_change::undecided_fails` |
| AC-17 | WHEN the changed target has a target decision of the ticket, a removed target has one for `none`, or only the spacing, the key order or the comments of the target changed, or the ticket has no base THE check passes this point, prints no `pyramid target:` line and records `target` with the outcome `decided`, `same` or `no-base`; IF the only target decision is of another ticket THEN the check fails as in AC-16. | `check_target_change::decided_passes` |
| AC-18 | WHEN the base branch changed the target after the ticket base and the ticket merged it, or the ticket branch was rebased onto it THE check reads the target of the merge base, passes this point and prints no `pyramid target:` line. | `check_target_change::merged_base` |
| AC-19 | WHEN `[pyramid]` has no `tolerance` line, `[pyramid.target]` stands with no `[pyramid]` header, the file has CRLF line ends, or it has no final line end THE `stapel pyramid set` puts the tolerance line right after the `[pyramid]` header, puts a `[pyramid]` header with it right before `[pyramid.target]`, gives new lines the line end of the first line, and adds a line end after the old last line, in turn; the file reads as the proposal. | `pyramid_set::layouts` |
| AC-20 | WHEN the agent runs `stapel pyramid set` as one plain command THE PreToolUse hook asks the person with the kind, the target form and the reason; IF it runs in a pipe or a script THEN the hook gives no dialog and no grant, and the command exits 1 as in AC-9. | `pyramid_set::hook_dialog` |
| AC-21 | WHEN `stapel suite schedule` runs on the fixture of AC-11 THE flag lines are those of `release`; WHEN `stapel suite push` or `ticket` runs, or the project has no target THE run prints no flag and no review line. | `pyramid_flags::suite_modes` |
| AC-22 | WHEN `stapel pyramid set --kind library --reason R` runs on a fixture whose `[pyramid]` has `components`, no `tolerance` and no `[pyramid.target]` THE file gains the tolerance line after the `[pyramid]` header and `[pyramid.target]` with the proposal at its end, its other lines are byte for byte as before, and the exit code is 0. | `pyramid_set::adds_target_table` |
| AC-23 | WHEN `stapel pyramid set` writes the target THE last line of stdout ends with `commit .stapel/stapel.toml and .stapel/process-ledger.jsonl`, and after a commit of those two files `stapel check` passes the target point with the outcome `decided`. | `pyramid_set::set_then_check` |
| AC-24 | IF the range of a level in `[pyramid.target]` starts at 0 THEN that level has no level flag, though its count did not grow; a level whose range starts above 0 keeps the flag of AC-12. | `pyramid_flags::optional_level` |
| AC-25 | IF the agent runs `stapel pyramid set` with its own `--grant` in a pipe or a script THEN the PreToolUse hook denies it with the grant reason, as for `stapel pyramid accept`, and issues no grant. | `pyramid_set::denies_own_grant` |
| AC-26 | IF the only flags that hold also held at the newest review decision THEN `stapel next` after one more close names no `review-pyramid`; WHEN a new flag holds, or N tickets closed after the decision THE action is `review-pyramid`; a flag is new by its kind and its level. | `next_pyramid_review::held_flag`, `next_pyramid_review::flag_kinds` |

## Test plan

Integration tests in five new files: `crates/stapel-cli/tests/pyramid_propose.rs`,
`crates/stapel-cli/tests/pyramid_set.rs`, `crates/stapel-cli/tests/pyramid_flags.rs`,
`crates/stapel-cli/tests/check_target_change.rs` and `crates/stapel-cli/tests/next_pyramid_review.rs`.
The fixtures are git repositories in a temporary folder with the grammar library and the fake cargo of
`pyramid_time.rs` and `suites.rs`, a rule file of `test-kinds`, the target data, and for the flags a
ledger with `catches` records and ticket folders with `runs.jsonl` and `ticket.md`; the dialog fixtures
are those of `pyramid_accept.rs`. Light tests: `stapel cargo test -j 4 -p stapel-cli --test
pyramid_propose --test pyramid_set --test pyramid_flags --test check_target_change --test
next_pyramid_review -- --test-threads=4`; before each GREEN also `--test ticket_drift` (the ticket lint)
and `--test fixtures` (the private-data test); steps 5, 10 to 18 and 21 also `--test pyramid --test
pyramid_target --test pyramid_guard --test suites --test check --test check_levels`; steps 1, 5 and 15
also `--test init --test init_process --test next --test next_points`; steps 6 to 9, 19 and 20 also
`--test pyramid_accept --test hook`.

| Category | Cases | Tests |
|---|---|---|
| Library proposal | one package with `src/lib.rs`, three tests; no file changed | `pyramid_propose::library_proposal` |
| Detection | cargo `src/main.rs`; cargo `axum`; cargo `axum-test` only; `axum` in `[dev-dependencies]`; `src/main.rs` with `axum`; junit `react`, `express`, `bin`, plain `package.json`, `react` in `devDependencies` | `pyramid_propose::detects_kinds` |
| Kind option | `--kind service` over a detected library | `pyramid_propose::kind_option` |
| Propose refusals | `--kind web`; junit without `package.json`; no target data; level `huge`; `[90, 10]`; `[0, 101]`; lows 120; highs 80 | `pyramid_propose::refusals` |
| No-target note | `stapel pyramid` and `stapel init` with and without a target | `pyramid_propose::no_target_note` |
| Set writes | no `[pyramid]`; the ledger record; the target lines after | `pyramid_set::writes_target` |
| Set rewrites | `[pyramid]` with tolerance and comments, `[pyramid.target]` between other tables | `pyramid_set::rewrites_target` |
| Set refusals | empty reason; on `main` with no ticket; no `[guards] dir`; no `[check]`; `target = { unit = [50, 80] }`; `target.unit = [50, 80]`; `[pyramid.target.extra]`; `--kind web`; a written file that reads as another target | `pyramid_set::refusals` |
| Set no grant | agent shell with no grant; the files byte for byte | `pyramid_set::set_dialog` |
| Set layouts | `[pyramid]` with `review_every` and no `tolerance`; `[pyramid.target]` with no `[pyramid]`; CRLF; no final newline | `pyramid_set::layouts` |
| Hook dialog | the hook on a plain command; a pipe; a script | `pyramid_set::hook_dialog` |
| Record field | the guard record with two tests of no level | `pyramid_flags::record_no_level` |
| Release flags | three closed tickets, all three flags | `pyramid_flags::release_flags` |
| Each flag | each condition alone; none; a ticket closed twice; 0 tests of no level at both ends | `pyramid_flags::each_flag` |
| Suite modes | `schedule`; `push`; `ticket`; `release` with no target | `pyramid_flags::suite_modes` |
| Short history | one closed ticket with counts and two departures; no closed ticket; a closed ticket with no `ticket.md` | `pyramid_flags::short_history` |
| Review every | `review_every = 2` over four tickets; `0`; `1001`; `"ten"`; `0` with no target; `0` in `push`, `ticket`, `stapel pyramid`, `stapel check` | `pyramid_flags::review_every` |
| Next review | ten closes with no review decision; a flag held at a review decision with one close; a review decision after the last close; an open ticket; no target | `next_pyramid_review::names_review` |
| Undecided change | a range widened; the tolerance changed; a target added; at `steps`, `head`, `full` | `check_target_change::undecided_fails` |
| Decided change | a target decision of the ticket; a removed target with `none`; only spacing, key order, comments; a target naming only some levels; an added `[0, 100]` range; the record outcomes; no base commit; a decision of another ticket | `check_target_change::decided_passes` |
| Merged base | `main` changes the target, merged into the ticket; the ticket rebased onto it | `check_target_change::merged_base` |
| Target table added | `[pyramid]` with `components` only; with `tolerance` and `[[pyramid.level]]`; the other lines byte for byte | `pyramid_set::adds_target_table` |
| Set then check | the last line of `set`; a commit of both files; `stapel check` at `steps` | `pyramid_set::set_then_check` |
| Optional level | `e2e = [0, 10]` with no e2e test over three tickets; `system = [5, 20]` with no new test | `pyramid_flags::optional_level` |
| Own grant | `echo x \| stapel pyramid set ... --grant T`; `sh -c '... --grant T'`; `--grant=T`; no grant issued | `pyramid_set::denies_own_grant` |
| Held flag | a level flag held at the review decision, one more close; a new level flag after it; N closes after it with the old flag; a departure flag held at it | `next_pyramid_review::held_flag` |
| Flag kinds | a flag over two closes and no review decision; a held level flag of `system` and a new one of `unit`; a held departure flag of `unit` and a new one of `component`; a new no-level flag beside a held level flag; a held departure flag whose line gains a third ticket | `next_pyramid_review::flag_kinds` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `--kind` | one of four kinds | — | absent: the detected kind | another word: exit 2 | byte for byte | `pyramid_propose::kind_option`, `pyramid_propose::refusals` |
| `--reason` | text | one character / no bound | empty or white space: exit 2 | — | written byte for byte | `pyramid_set::refusals` |
| `KEY` of `stapel pyramid set` | ticket key | — | absent: the ticket of the branch | no ticket: exit 2 | byte for byte | `pyramid_set::refusals` |
| `--grant` of `stapel pyramid set` | grant token of the dialog | — | absent in an agent's shell: exit 1 | a token that does not match: exit 1 | byte for byte | `pyramid_set::set_dialog`, `pyramid_set::hook_dialog` |
| `[pyramid] review_every` | whole number | 1 / 1000 | absent: 10 | 0, 1001, not a whole number: exit 2 | — | `pyramid_flags::review_every` |
| target data ranges | `[low, high]` per level | 0 / 100 | a level not named: not proposed | unknown level, bad range, lows above 100, highs below 100: exit 2 | whole numbers | `pyramid_propose::refusals` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| files of the project | several signals hold | the first in file order | `pyramid_propose::detects_kinds` |
| files of the project | no signal holds | exit 2, names `--kind` | `pyramid_propose::refusals` |
| `.stapel/stapel.toml` | a target as an inline table or dotted keys | `stapel pyramid set` exits 2 | `pyramid_set::refusals` |
| `.stapel/stapel.toml` | comments and other tables | kept byte for byte | `pyramid_set::rewrites_target` |
| `.stapel/stapel.toml` | a symbolic link, not writable | exit 2 with the cause | not promised |
| ledger | no `catches` record; a record of another kind | no closed ticket; ignored | `pyramid_flags::short_history` |
| ledger | a line that does not parse | exit 2 as other readers of the ledger | not promised |
| `runs.jsonl` of a closed ticket | missing; no check record with `no_level` | the ticket has no counts | `pyramid_flags::short_history` |
| `ticket.md` of a closed ticket | missing | the ticket gives no departure | `pyramid_flags::short_history` |
| `ticket.md` of a closed ticket | a departure reason with `;` | printed as written | not promised |
| git | no base commit | the target is not compared | `check_target_change::decided_passes` |
| git | the base branch merged into the ticket; a rebase | the merge base is the reference commit | `check_target_change::merged_base` |
| git | an uncommitted edit of the target | not read: the check reads committed files | not promised |
| git | a shallow clone with no merge base | the ticket base is the reference commit | not promised |
| git | `.stapel/stapel.toml` at the base does not parse | its target form is `none` | not promised |
| grammar library | missing | exit 2 as `stapel pyramid` | `pyramid_propose::refusals` |

### Abuse

| Attempt of a careless agent | Outcome | Test |
|---|---|---|
| runs `stapel pyramid set` in a pipe or a script | no dialog and no grant; with no grant the command exits 1 | `pyramid_set::hook_dialog`, `pyramid_set::set_dialog` |
| runs `stapel pyramid set` with its own `--grant` in a pipe or a script | the hook denies it with the grant reason | `pyramid_set::denies_own_grant` |
| raises `review_every` to 1000 to silence `review-pyramid` | not caught | not promised (SR1-12, deferred) |
| widens `[pyramid.target]` with Edit and commits | the check fails with `pyramid target: changed with no decision` | `check_target_change::undecided_fails` |
| changes only the tolerance | the same failure | `check_target_change::undecided_fails` |
| leans on an old target decision of another ticket | the same failure | `check_target_change::decided_passes` |
| writes a target decision with `stapel ledger add --kind decision` | its dialog asks the person | not promised here (STP-18) |
| appends a decision to the ledger with Edit | denied by the guard of `.stapel/process-ledger.jsonl` | not promised here (STP-18) |
| writes a review decision to silence `review-pyramid` | its dialog asks the person | not promised here (STP-18) |

**Review Focus:** a target that names only some levels (the target form lists only them;
`check_target_change::decided_passes`); a closed ticket closed twice in the ledger (counted once;
`pyramid_flags::each_flag`); a `[pyramid.target]` table that ends the file with no newline
(`pyramid_set::layouts`); a share of 0 tests with no level in both window ends
(`pyramid_flags::each_flag`, no flag).

**Author self-check.** Done on 2026-12-09, again after spec review round 1: each promise item maps to a
criterion (1: AC-1 to AC-4; 2: AC-6 to AC-9, AC-19, AC-20, AC-22, AC-23, AC-25; 3: AC-5; 4: AC-10 to
AC-14, AC-21, AC-24; 5: AC-15, AC-26; 6: AC-16 to AC-18). Again after code review round 1, for AC-22 to
AC-25, and after round 2, for AC-26.

## Design

### Facts

- F-1: `crates/stapel-cli/src/pyramid.rs` `read_target` reads and refuses `[pyramid.target]`;
  `counted_tests` and `counts_of` give the pyramid; `guard` writes the record field `pyramid`; `accept`
  is the model of a command with a grant.
- F-2: `crates/stapel-core/src/dialog.rs` `prepare_accept` and `crates/stapel-core/src/guard.rs` give the
  dialog and the grant of `stapel pyramid accept`; `crates/stapel-core/src/records.rs` `plan_accept` holds
  the checks shared by the dialog and the command.
- F-3: `crates/stapel-cli/src/plan_kinds.rs` `has_decision` finds a departure Decision of a level.
- F-4: `crates/stapel-cli/src/suites.rs` `run` prints the report and the guard lines for `release` and
  `schedule`.
- F-5: `crates/stapel-cli/src/init.rs` installs the rule files of `test-kinds` from the assets.
- F-6: `crates/stapel-core/src/next.rs` orders the actions of `stapel next`; `crates/stapel-cli/src/next.rs`
  gathers its facts.

### Shape

- `crates/stapel-cli/src/upkeep.rs` (new): the target data, the detected kind, the proposal, the closed
  tickets and their counts, the flags, the review point, and the command `set`.
- `crates/stapel-cli/assets/config/test-kinds/targets.toml` (new): the target data; `init.rs` installs it.
- `crates/stapel-cli/src/main.rs`: `stapel pyramid propose` and `stapel pyramid set`.
- `crates/stapel-core/src/records.rs`, `dialog.rs`, `guard.rs`: the plan of `pyramid set`, the target
  form, the text rewrite of `.stapel/stapel.toml`, the dialog and the grant.
- `crates/stapel-cli/src/pyramid.rs`: `no_level` in the record; the no-target note.
- `crates/stapel-cli/src/test_kinds.rs` and `crates/stapel-core/src/config.rs`: the key `review_every` of
  `[pyramid]`.
- `crates/stapel-cli/src/suites.rs`: the flag lines after the release form.
- `crates/stapel-cli/src/check.rs`: the target point at every level, before the steps.
- `crates/stapel-cli/src/next.rs`: the action `review-pyramid`; `crates/stapel-cli/assets/skill.md` names
  it.

### As built

- `upkeep.rs`: `propose` and `set`; `review_every`, `closed_tickets`, `counts_of_ticket`, `flag_lines`;
  `next_review_every` (reads the key only with a target); `review_point` (the newest closed ticket at a
  review point); `dialog_proposal` for the hook. `flag_lines` calls `flag_lines_at` with the closed
  tickets; `review_point` keeps the closed tickets at the newest review decision, works out the flags
  over them with `flag_lines_at`, and reduces each flag line with `flag_identity` to `no-level share`,
  `level <L>` or `departures from <L>`; a flag whose identity held then is not new.
- `records.rs`: `SetPlan`, `target_form`, `plan_set` (checks `[check]` before `[guards] dir`, since a
  config with `[guards]` and no `[check]` does not load), `rewrite_pyramid` with `line_end_of` for the
  layouts of AC-19.
- `dialog.rs`: `set_facts` (action `pyramid-set`, the target form, the hash of the decision record) and
  `prepare_set`, which replaces the command with `pyramid set --kind K --reason R --grant T`; the proposal
  lives in the CLI crate, so `hook.rs` registers `upkeep::dialog_proposal` in
  `stapel_core::dialog::SET_PROPOSER`, a `OnceLock` function pointer. `guard.rs` `plain_invocation` names
  `pyramid set` as a dialog action; `pyramid`, `propose`, `--list` and `--time` stay free.
- `fail.rs`: `AGENT_SHELL_SET`, the refusal of an agent's shell with no grant.
- `plan_kinds.rs`: `decision_reason` gives the reason of a departure Decision; `has_decision` uses it.
- `suites.rs`: `flag_lines` after the guard lines of `release` and `schedule`; a bad `review_every` exits 2
  after the member and report lines are printed.
- `check.rs`: `target_point` and `target_form_at`; the reference commit is `review::pack_base` taken in the
  repository, not in the check copy; `record["target"]` at every level; `pyramid.rs` `read_target_in` and
  `form_in` give the form of a table read from git.
- `next.rs`: the no-open-ticket branch names `review-pyramid` before `new-ticket`;
  `crates/stapel-core/src/next.rs` is unchanged.
- The target data ships these ranges: library unit 50-90, component 0-30, library-api 10-50, system
  0-20, e2e 0-10, tolerance 5 (and one range set per kind); the last line of `propose` is
  `write it: stapel pyramid set --kind <kind> --reason "<why this target fits>"`.

### Decisions

- 2026-12-09: Decision (agent): `stapel pyramid set` rewrites the text of `.stapel/stapel.toml`, not a
  parsed table, so that comments and order stay; it reads the result back and refuses when it does not
  read as the proposal.
- 2026-12-09: Decision (agent): a target decision counts only for its own ticket, so that an old decision
  cannot excuse a new change.
- 2026-12-09: Decision (agent, SR1-1): the target of the merge base with the base branch is the
  reference, as the review pack takes its diff, so a target change merged from the base branch needs no
  decision of this ticket.
- 2026-12-09: Decision (agent, SR1-6): AC-4 and AC-8 stay one behaviour each (a refusal with exit 2 that
  changes nothing); their tests run every case and name each failing case in the message.
- 2026-12-09: Decision (agent, SR1-8): `stapel check` does not read `review_every`.
- 2026-12-09: Decision (agent, SR2-5): AC-12, AC-14 and AC-20 stay one criterion each; their tests run
  every case and name each failing case, as for AC-4 and AC-8.
- 2026-12-09: Decision (agent, SR2-7): the target form lists every level of the rule file, so an
  explicit `[0, 100]` range is no change of the target.
- 2026-12-09: Decision (agent, build): the cargo `lib` signal detects a library, since the fixture of
  AC-1 has only `src/lib.rs` and no other cargo signal holds for it.
- 2026-12-09: Decision (agent, build): the ranges of the target data and the text of the last line of
  `stapel pyramid propose` are the builder's choice (As built).
- 2026-12-09: Decision (agent, step 16): `pyramid_guard::removed_baseline` and
  `pyramid_guard::emptied_baseline` added a target in a ticket commit, which the target point now fails;
  their fixtures put the target in the base commit and assert `target.outcome` `same`.
- 2026-12-09: Decision (agent, step 15): this repository tracks `.stapel/config/test-kinds/targets.toml`
  that `stapel init` installs, as it tracks `cargo.toml`.
- 2026-12-09: Decision (agent, DR1-1): in a pipe or a script the hook gives no dialog and no grant and
  the command refuses itself (AC-9), as for `stapel ok` and `stapel pyramid accept`; AC-20 now says so in
  place of "the hook denies it". Only a pipe or a script with its own `--grant` is denied (AC-25).
- 2026-12-09: Decision (agent, XR1-3): a level whose range starts at 0 is optional and has no level
  flag (AC-24); otherwise the flag of an empty optional level, such as `e2e = [0, 10]` in a library,
  holds after every close.
- 2026-12-09: Decision (agent, XR1-1): `stapel pyramid set` on a `[pyramid]` table with no
  `[pyramid.target]` puts the tolerance line after the `[pyramid]` header when it has none and the
  `[pyramid.target]` table at the end of the file (AC-22).
- 2026-12-09: Decision (agent, XR1-4): steps 2, 4, 13 and 21 were built as coverage commits, since
  their code came with the GREENs of steps 1 and 11; the Plan says so.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `pyramid_propose::library_proposal` |
| AC-2 | `pyramid_propose::detects_kinds` |
| AC-3 | `pyramid_propose::kind_option` |
| AC-4 | `pyramid_propose::refusals` |
| AC-5 | `pyramid_propose::no_target_note` |
| AC-6 | `pyramid_set::writes_target` |
| AC-7 | `pyramid_set::rewrites_target` |
| AC-8 | `pyramid_set::refusals` |
| AC-9 | `pyramid_set::set_dialog` |
| AC-10 | `pyramid_flags::record_no_level` |
| AC-11 | `pyramid_flags::release_flags` |
| AC-12 | `pyramid_flags::each_flag` |
| AC-13 | `pyramid_flags::short_history` |
| AC-14 | `pyramid_flags::review_every` |
| AC-15 | `next_pyramid_review::names_review` |
| AC-16 | `check_target_change::undecided_fails` |
| AC-17 | `check_target_change::decided_passes` |
| AC-18 | `check_target_change::merged_base` |
| AC-19 | `pyramid_set::layouts` |
| AC-20 | `pyramid_set::hook_dialog` |
| AC-21 | `pyramid_flags::suite_modes` |
| AC-22 | `pyramid_set::adds_target_table` |
| AC-23 | `pyramid_set::set_then_check` |
| AC-24 | `pyramid_flags::optional_level` |
| AC-25 | `pyramid_set::denies_own_grant` |
| AC-26 | `next_pyramid_review::held_flag`, `next_pyramid_review::flag_kinds` |

## Plan

Route: full (tags `interface`, `guard`, `data`), auto. Each step names its files by path.

1. Library proposal (AC-1; test `pyramid_propose::library_proposal`): the RED adds
   `crates/stapel-cli/tests/pyramid_propose.rs` with its fixture and the golden file
   `crates/stapel-cli/tests/golden/pyramid_propose_library.txt`; the GREEN adds
   `crates/stapel-cli/src/upkeep.rs`, the target data
   `crates/stapel-cli/assets/config/test-kinds/targets.toml`, its install in
   `crates/stapel-cli/src/init.rs` and the command in `crates/stapel-cli/src/main.rs`.
2. Detection (AC-2; test `pyramid_propose::detects_kinds`): one coverage commit in
   `crates/stapel-cli/tests/pyramid_propose.rs`; the signals of both runners in
   `crates/stapel-cli/src/upkeep.rs` and `crates/stapel-cli/assets/config/test-kinds/targets.toml` came
   with the GREEN of step 1.
3. Kind option (AC-3; test `pyramid_propose::kind_option`): one coverage commit in
   `crates/stapel-cli/tests/pyramid_propose.rs` when the test passes before any code, else a RED and a
   GREEN in `crates/stapel-cli/src/upkeep.rs`.
4. Propose refusals (AC-4; test `pyramid_propose::refusals`): one coverage commit in
   `crates/stapel-cli/tests/pyramid_propose.rs`; the refusals in `crates/stapel-cli/src/upkeep.rs` came
   with the GREEN of step 1.
5. No-target note (AC-5; test `pyramid_propose::no_target_note`): the RED adds the test to
   `crates/stapel-cli/tests/pyramid_propose.rs`; the GREEN prints the note in
   `crates/stapel-cli/src/pyramid.rs` and `crates/stapel-cli/src/init.rs`.
6. Set writes (AC-6; test `pyramid_set::writes_target`): the RED adds
   `crates/stapel-cli/tests/pyramid_set.rs`; the GREEN adds the plan of `pyramid set` in
   `crates/stapel-core/src/records.rs`, the command in `crates/stapel-cli/src/main.rs` and the write in
   `crates/stapel-cli/src/upkeep.rs`.
7. Set rewrites (AC-7; test `pyramid_set::rewrites_target`): the RED adds the test to
   `crates/stapel-cli/tests/pyramid_set.rs`; the GREEN replaces the tolerance line and the
   `[pyramid.target]` lines in `crates/stapel-cli/src/upkeep.rs`.
8. Set refusals (AC-8; test `pyramid_set::refusals`): the RED adds the test to
   `crates/stapel-cli/tests/pyramid_set.rs`; the GREEN refuses in `crates/stapel-core/src/records.rs` and
   `crates/stapel-cli/src/upkeep.rs`.
9. Set dialog (AC-9; test `pyramid_set::set_dialog`): the RED adds the test to
   `crates/stapel-cli/tests/pyramid_set.rs`; the GREEN refuses an agent's shell with no grant and
   uses the grant in `crates/stapel-cli/src/upkeep.rs` and `crates/stapel-core/src/dialog.rs`.
10. Record field (AC-10; test `pyramid_flags::record_no_level`): the RED adds
    `crates/stapel-cli/tests/pyramid_flags.rs`; the GREEN writes `no_level` in
    `crates/stapel-cli/src/pyramid.rs`.
11. Release flags (AC-11; test `pyramid_flags::release_flags`): the RED adds the test to
    `crates/stapel-cli/tests/pyramid_flags.rs` and the golden file
    `crates/stapel-cli/tests/golden/suite_release_flags.txt`; the GREEN computes the flags in
    `crates/stapel-cli/src/upkeep.rs` and prints them in `crates/stapel-cli/src/suites.rs`.
12. Each flag (AC-12; test `pyramid_flags::each_flag`): one coverage commit in
    `crates/stapel-cli/tests/pyramid_flags.rs` when the test passes before any code, else a RED and a
    GREEN in `crates/stapel-cli/src/upkeep.rs`.
13. Short history (AC-13; test `pyramid_flags::short_history`): one coverage commit in
    `crates/stapel-cli/tests/pyramid_flags.rs`; the history line in `crates/stapel-cli/src/upkeep.rs`
    came with the GREEN of step 11.
14. Review every (AC-14; test `pyramid_flags::review_every`): the RED adds the test to
    `crates/stapel-cli/tests/pyramid_flags.rs`; the GREEN lets `crates/stapel-cli/src/test_kinds.rs`
    accept the key and reads and refuses `review_every` in `crates/stapel-cli/src/upkeep.rs` and
    `crates/stapel-cli/src/next.rs`.
15. Next review (AC-15; test `next_pyramid_review::names_review`): the RED adds
    `crates/stapel-cli/tests/next_pyramid_review.rs`; the GREEN adds the action in
    `crates/stapel-core/src/next.rs` and `crates/stapel-cli/src/next.rs`, and names it in
    `crates/stapel-cli/assets/skill.md`.
16. Undecided change (AC-16; test `check_target_change::undecided_fails`): the RED adds
    `crates/stapel-cli/tests/check_target_change.rs`; the GREEN adds the target point in
    `crates/stapel-cli/src/check.rs`.
17. Decided change (AC-17; test `check_target_change::decided_passes`): the RED adds the test to
    `crates/stapel-cli/tests/check_target_change.rs`; the GREEN reads the target decisions of the ticket
    in `crates/stapel-cli/src/check.rs`.
18. Merged base (AC-18; test `check_target_change::merged_base`): the RED adds the test to
    `crates/stapel-cli/tests/check_target_change.rs`; the GREEN takes the reference commit from the merge
    base in `crates/stapel-cli/src/check.rs`.
19. Set layouts (AC-19; test `pyramid_set::layouts`): the RED adds the test to
    `crates/stapel-cli/tests/pyramid_set.rs`; the GREEN handles the layouts in
    `crates/stapel-cli/src/upkeep.rs`.
20. Hook dialog (AC-20; test `pyramid_set::hook_dialog`): the RED adds the test to
    `crates/stapel-cli/tests/pyramid_set.rs`; the GREEN adds the dialog in
    `crates/stapel-core/src/dialog.rs` and `crates/stapel-core/src/guard.rs`.
21. Suite modes (AC-21; test `pyramid_flags::suite_modes`): one coverage commit in
    `crates/stapel-cli/tests/pyramid_flags.rs`; the limit of the flag lines to `release` and `schedule`
    with a target in `crates/stapel-cli/src/suites.rs` came with the GREEN of step 11.

Fix steps after code review round 1:

22. Target table added (AC-22; XR1-1, CR1-2; test `pyramid_set::adds_target_table`): the RED adds the
    test to `crates/stapel-cli/tests/pyramid_set.rs`; the GREEN adds the table in
    `crates/stapel-core/src/records.rs`.
23. Set then check (AC-23; XR1-2, CR1-4; test `pyramid_set::set_then_check`): the RED adds the test to
    `crates/stapel-cli/tests/pyramid_set.rs`; the GREEN changes the last line in
    `crates/stapel-cli/src/upkeep.rs`.
24. Optional level (AC-24; XR1-3; test `pyramid_flags::optional_level`): the RED adds the test to
    `crates/stapel-cli/tests/pyramid_flags.rs`; the GREEN skips a level whose range starts at 0 in
    `crates/stapel-cli/src/upkeep.rs`.
25. Own grant (AC-25; DR1-2; test `pyramid_set::denies_own_grant`): the RED adds the test to
    `crates/stapel-cli/tests/pyramid_set.rs`; the GREEN adds `set` to the grant scan in
    `crates/stapel-core/src/guard.rs`.

Fix step after code review round 2:

26. Held flag (AC-26; XR2-1; test `next_pyramid_review::held_flag`): the RED adds the test to
    `crates/stapel-cli/tests/next_pyramid_review.rs` and changes a case of `names_review` whose flag held
    at the review decision; the GREEN compares the flags with those at the newest review decision in
    `crates/stapel-cli/src/upkeep.rs`.

Fix step after code review round 3:

27. Flag kinds (AC-26; XR3-1, XR3-2, CR3-1, DR3-1, DR3-2; test `next_pyramid_review::flag_kinds`): one
    coverage commit that adds the test to `crates/stapel-cli/tests/next_pyramid_review.rs`; then a
    commit with no behaviour change that makes the doc comment of `review_point` in
    `crates/stapel-cli/src/upkeep.rs` say new flag (XR3-3).

## Review

Reviewers: one spec review (external) in two rounds; code review in four rounds, each with
stapel-reviewer, the external reviewer on Opus and stapel-drift on the whole ticket (round 2: the drift
report had no findings). The drift review before code review ran as round 1 of code review.

- Round 1: six MEDIUM inside the promise. XR1-1 (set refused a `[pyramid]` with no target), XR1-2 (the
  last line of set named one of two files), XR1-3 (an optional level flagged after every close) and DR1-2
  (`pyramid set --grant` in a pipe not denied) became fix steps 22 to 25 (AC-22 to AC-25); DR1-1 (AC-20
  said the hook denies a pipe) and XR1-4 (Plan text of steps 2, 4, 13, 21) corrected the ticket.
- Round 2: no MEDIUM inside; XR2-1, outside, a held flag brought `review-pyramid` back after every close.
  The person widened promise item 5; fix step 26 (AC-26).
- Round 3: two MEDIUM test gaps of AC-26 (XR3-1, XR3-2); coverage fix step 27 (`flag_kinds`).
- Round 4: no HIGH or MEDIUM; the four mutations named in round 3 fail `flag_kinds`.
- The head check first failed twice on old tests that held stderr to one line
  (`hooks_install::no_warning_when_stapel_on_path`, `pyramid_junit::unreadable_report`); both now expect
  the note of AC-5 and are part of the RED of step 5. Step 24 moved old fixture ranges to `[1, 100]`:
  the `pyramid_flags` fixtures in its GREEN with a `history:` line, the helper of `next_pyramid_review` in
  its RED, since a `history:` line does not excuse a helper.
- Last checks: steps and head pass, 1587 tests in the suite.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 1 | 6 | 5 | 0 | defer 1, no-change 1, patch 10 |
| spec-review | 2 | external | 2 | 5 | 4 | 0 | no-change 1, patch 10 |
| code-review | 1 | drift, external, reviewer | 0 | 6 | 16 | 0 | bad_plan 2, defer 14, patch 6 |
| code-review | 2 | external, reviewer | 0 | 1 | 8 | 0 | defer 8, patch 1 |
| code-review | 3 | drift, external, reviewer | 0 | 2 | 11 | 0 | defer 6, patch 7 |
| code-review | 4 | drift, external, reviewer | 0 | 0 | 7 | 0 | defer 5, patch 2 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | 896a408 | 2026-12-09T20:31:31Z | cached 19, pass 1 |
| head | pass | 0cb7863 | 2026-12-09T21:24:16Z | cached 20 |
<!-- stapel:review:end -->

## Summary

Done: the target data `targets.toml` and `stapel pyramid propose` (detected kind or `--kind`);
`stapel pyramid set` with its permission dialog, the decision record and the text rewrite of
`.stapel/stapel.toml`; the no-target note of `stapel init` and `stapel pyramid`; `no_level` in the guard
record; the flag lines of `release` and `schedule`; `review_every` and the action `review-pyramid` of
`stapel next`, only for a new flag or N closes; the target point of `stapel check` at every level. 26
criteria, 27 steps (21 planned, 6 fix steps); steps 2, 3, 4, 12, 13, 21 and 27 are coverage commits.

Agent decisions for the person to overrule: the cargo `lib` signal; the ranges of the target data and
the last line of `propose`, chosen by the builder; the fixtures of `pyramid_guard::removed_baseline` and
`emptied_baseline` put the target in the base commit; this repository tracks
`.stapel/config/test-kinds/targets.toml`; in a pipe or a script the hook gives no dialog (DR1-1); a level
whose range starts at 0 has no level flag (XR1-3); set puts a missing `[pyramid.target]` at the end of
the file (XR1-1); the first case of `flag_kinds` uses two closes, since a flag needs two tickets with
counts.

Decisions of the person: XR2-1 fixed now (promise item 5 widened, AC-26); DR3-3 deferred; the LOW
findings go to the ledger, to be judged in the pilot ticket (2026-12-09). Plan item 3c.3 (the review in
the editor) was added during this ticket.

Deferred: SR1-12 (raising `review_every` to silence `review-pyramid`); DR3-3; the LOW findings: the
rewrite of set (CR1-1, CR1-3, DR1-3, XR1-5, XR1-6, XR1-7, XR1-10, XR1-11, XR1-13, CR2-1, CR2-2, CR2-4,
XR2-4, XR2-5); the target point of the check (CR1-5, CR1-6, XR1-9, XR2-2, XR2-3, CR2-3); the review point
(XR3-5, XR3-6, XR3-7, CR3-2, CR3-3, XR4-2, XR4-3, CR4-2, CR4-3, DR4-1); the target data (XR1-8, XR1-12).
