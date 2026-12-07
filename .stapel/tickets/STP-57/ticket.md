# STP-57 — The target and the guard of the test pyramid

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2d (ledger 2026-11-26 and 2026-11-28); ticket 4 of
`.stapel/features/test-pyramid.md`, requirements R6, R7, R8 and R18.

### Frame

**Problem.** `stapel pyramid` (STP-51, STP-53, STP-54) counts the tests of each level, but a project has
no target for these counts, and nothing stops a ticket that makes the pyramid worse. Tickets 5 and 6 of
5.2d use this target.

**Plan item:** 5.2d.

**Risk tags:** `interface` (`[pyramid]` keys, new output lines, `stapel pyramid accept`), `guard` (only
the person accepts, in a dialog), `data` (the baseline file, the decision record).

**Non-goals.** Kinds in the Test plan and the lint (ticket 5); suites and CI runs (ticket 6); a proposed
target and the review of a changed target (ticket 7, R14 to R16); the target of this repository (ticket 8);
time in the guard; a target per technique; `--json`.

**Promise (closed list).**

1. Target: `[pyramid.target]` maps a level of the active rule file to `[low, high]`, whole percents of the
   tests with a level; a level not named has `[0, 100]`; `[pyramid] tolerance` is whole points, default 5.
   A target that no shares can meet, an unknown level, a bad bound or tolerance, and a target with no
   `[guards] dir` are refused (exit 2).
2. Report: with a target, `stapel pyramid` prints a line per level with its range, its share, and its
   distance from the range (0 inside it).
3. Guard: at the check levels `head` and `full`, after the guards of `[[guards.check]]`, `stapel check`
   counts the pyramid of HEAD in the check copy as `stapel pyramid` does and compares it with the baseline
   `<guards dir>/pyramid.toml` of HEAD (counts per level). It fails when a level's distance is larger than
   its baseline distance plus the tolerance. With no baseline at HEAD and none at the ticket's base commit
   it writes one and passes; a baseline that the base commit has and HEAD has not fails. When it passes, no
   level's distance grew and one shrank, it writes the pyramid as the new baseline. A baseline is written
   only when the working tree's HEAD is the checked commit, and prints `commit it`.
4. Warning: a level outside its range that fails nothing prints a warning line; the check passes.
5. Accept: when the pyramid is the only failure of the newest check run of the ticket, `stapel next` names
   `stapel pyramid accept KEY --reason "<text>"`. In its permission dialog it shows the levels that failed;
   on yes it writes a dated `decision` record that names the ticket, the run and the reason, and writes the
   pyramid of that run as the baseline; that run then counts as a pass for `stapel next` and `stapel close`.
   A run with any other failure gets no choice. In an agent shell without a grant it is refused (exit 1).
   `stapel ledger add` refuses a note that starts with `pyramid accepted:`, so only this command writes it.

Not promised: a target or tolerance changed by an agent (ticket 7, R16); a baseline edited by hand; shares
of the tests with no level.

**Prior art.** STP-41 (guards folder, line ratchet), STP-18 and STP-23 (dialog and grant of `stapel
ledger add`), STP-51 to STP-54 (pyramid report); jest `coverageThreshold` (a floor, no range).

**Size.** About 600 source and 900 test lines. Route: full, auto (risk tags).

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-07: Decision (guard form, the human, recommended): the guard is a built-in step of `stapel check`
  with the baseline `pyramid.toml` in `[guards] dir`, counts per level. Rejected: a `[[guards.check]]` entry
  with the line ratchet of STP-41, which cannot compare shares with a tolerance.
- 2026-12-07: Decision (tolerance, the human, recommended): the default tolerance is 5 points. Rejected:
  2 points; 10 points.
- 2026-12-07: Decision (accept, the human, recommended): the command `stapel pyramid accept KEY --reason`
  with a permission dialog writes the decision record and the baseline. Rejected: `stapel ledger add --kind
  decision` with the baseline written by the next check.
- 2026-12-07: Decision (no baseline, the human, recommended): with no baseline the check writes one and
  passes. Rejected: a failure `no baseline` as in STP-41.
- 2026-12-07: Decision (XR2-1, the human): the emptied baseline is fixed in this ticket (fix step 19).
- 2026-12-07: Decision (open LOWs, the human): the small inconsistencies are fixed now (steps 22 to 26);
  the untested states and edge files (XR1-5, XR1-8, XR1-10, CR1-1) are deferred.
- 2026-12-07: Decision (CR2-3, agent): a failed baseline write keeps using the grant, as built; AC-13 says
  so. Rejected: keeping the grant, which lets one dialog cover two attempts.
- 2026-12-07: Decision (CMG-1, agent): no change here; `stapel pyramid` checking `[check] cargo` when it
  runs no tests changes a closed ticket's behaviour (STP-6, STP-55), so it is left to a new ticket.
- 2026-12-07: Decision (agent): a baseline is tightened only when no level's distance grew and one's
  shrank, so shifts inside the tolerance cannot add up across tickets.

## Spec

Terms (the others are those of STP-51 to STP-54: test, level, rule file of the runner, known names):

- **Pyramid**: the count of tests of each level of the rule file of the runner, as `stapel pyramid`
  without `--time` counts them; tests with no level are not in it.
- **Share** of a level: its count over the sum of the counts, in percent; with a sum of 0 every share is 0.
- **Distance** of a level: `low - share` when the share is below its range, `share - high` when above,
  else 0, in points; with a sum of 0 every distance is 0. Shares and distances compare exactly; lines print them with one decimal.
- **Target**: the table `[pyramid.target]`, each key a level and each value `[low, high]`; with
  `[pyramid] tolerance` (default 5).
- **Baseline**: the file `<[guards] dir>/pyramid.toml`, a table `[levels]` of whole counts of 0 or more,
  one key per level of the rule file; its distances are those of its counts.
- **Worse level**: a level whose distance is above its baseline distance plus the tolerance.
- **Pyramid guard**: the step of `stapel check` of promise item 3; its record field is `pyramid` with
  `outcome` (`pass`, `worse` of AC-3, `removed` of AC-16, `bad-baseline` of AC-10, `error` for a count that
  failed), `counts` (absent for `bad-baseline` and `error`), `worse` (the worse levels; `[]` for
  `removed`) and `wrote` (whether the run wrote the baseline). Only `worse` and `removed` are **acceptable**.
- **Newest check run**: the newest check record of the ticket in `runs.jsonl` when `stapel status` reads
  it as a current failure for HEAD (STP-4); a run at the level `steps` has no pyramid guard part.
- **Base commit**: the commit the ticket branch starts from, as `stapel check` finds it (STP-35); with
  none, only the baseline of HEAD is read.
- **Accept decision**: a ledger record of the kind `decision` and the ticket of the run whose note starts,
  byte for byte, with `pyramid accepted: check <id>: `; records of another kind, ticket or form are not.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel.toml` holds a valid target THE `stapel pyramid` prints, after the line `no-technique`, one line `target <level> <low>-<high> share <s> distance <d>` per level of the rule file in its order (a level not named shows `0-100`), and no such line with no target; with 0 tests with a level each line shows `share 0.0` and the distance of 0 from its range. | `pyramid_target::report_lines` |
| AC-2 | IF the target names an unknown level, has a bound that is not a whole number from 0 to 100, low above high, lows summing above 100, or highs (100 for a level not named) summing below 100, or `[pyramid] tolerance` is not a whole number from 0 to 100, or a target is set with no `[guards] dir` THEN `stapel pyramid` and `stapel check` (at every check level, before any run) exit 2, print nothing on stdout and print `stapel: stapel.toml: <key>: <reason>`, the reason being `unknown level`, `not a whole number from 0 to 100`, `low above high`, `lows sum above 100`, `highs sum below 100`, `not a list of two bounds [low, high]`, `is not a table`, `a target needs [guards] dir` or `a target needs [check]`; in `stapel pyramid` and in `stapel check` the target refusal comes before every other fault of `stapel.toml` (DEP-1). | `pyramid_target::target_refusals`, `pyramid_target::target_before_config`, `pyramid_target::check_target_before_config`, `pyramid_target::target_needs_check`, `pyramid_target::target_not_a_table` |
| AC-3 | WHEN `stapel check` runs at the level `head` or `full` with a target and a baseline, and a level is worse THE stdout holds `pyramid: fail` and a line `pyramid: <level> distance <d> baseline <b> tolerance <t>` per worse level, the result is `fail`, the exit code is 1, and the record's `pyramid` holds the outcome, the counts and the worse levels. | `pyramid_guard::worse_fails`, `pyramid_guard::guard_lines_on_stdout` |
| AC-4 | WHEN the distance of a level grows by exactly the tolerance THE pyramid guard passes, and by more it fails; with no `[pyramid] tolerance` the tolerance is 5, and `tolerance = 0` fails on any growth. | `pyramid_guard::tolerance` |
| AC-5 | WHEN the pyramid guard runs with no baseline file at HEAD and none at the base commit (or with no base commit) THE check writes the pyramid as the baseline into the working tree when its HEAD is the checked commit, prints `pyramid: pass, baseline written to <path>; commit it` and the guard passes; until it is committed `stapel check` refuses the tree as it refuses any uncommitted file, and a check after the file is removed again writes the same file. | `pyramid_guard::no_baseline` |
| AC-6 | WHEN the pyramid guard passes, no level's distance grew and one's shrank THE check writes the pyramid as the baseline and prints `pyramid: pass, baseline tightened in <path>; commit it`; IF the working tree's HEAD is not the checked commit THEN neither this write nor that of AC-5 happens and the line is `pyramid: pass; baseline not written: checked <sha> is not HEAD`. | `pyramid_guard::tightened_baseline` |
| AC-15 | WHEN one level's distance grew within the tolerance and another's shrank THE baseline is not written and the line is `pyramid: pass`. | `pyramid_guard::no_creep` |
| AC-16 | IF the base commit has the baseline file and HEAD has not THEN the guard fails with `pyramid: fail: baseline removed in this ticket: <path>`, the record's `pyramid` has the outcome `removed`, the counts and `worse = []`, and the run gets the accept choice of AC-11, whose dialog and note name `baseline removed` in place of the levels. | `pyramid_guard::removed_baseline` |
| AC-7 | WHEN a level's share is outside its range and the guard does not fail THE stderr holds `warning: pyramid: <level> share <s> outside <low>-<high>` and the guard passes. | `pyramid_guard::outside_target_warns` |
| AC-8 | WHEN the check level is `steps` THE stdout holds `pyramid: skipped: level steps` and no pyramid is counted; with no target the check prints no `pyramid:` line and writes no `pyramid` field. | `pyramid_guard::when_it_runs` |
| AC-9 | WHEN a commit after a passing check that wrote the baseline (AC-5, AC-6), or after a failed check with an accept decision, changes only the baseline, and the new baseline equals the counts in the record's `pyramid` THE check stays current for `stapel status`, `stapel next` and `stapel close`; another baseline text makes it stale, and so does a commit that also changes another file, and so does such a commit after a passing check that wrote no baseline. | `pyramid_guard::baseline_commit_keeps_check`, `pyramid_guard::baseline_commit_needs_write` |
| AC-18 | WHEN the baseline file's counts sum to 0 and the base commit has no baseline or one whose counts sum to 0 THE guard treats it as no baseline (AC-5): it writes the pyramid as the baseline and passes, so the first tests of a level never fail against an empty baseline; IF the base commit has a baseline whose counts sum above 0 THEN the guard fails as AC-16 does (`removed`, with the accept choice); a pyramid whose counts sum to 0 never tightens the baseline (AC-6). | `pyramid_guard::empty_baseline`, `pyramid_guard::emptied_baseline` |
| AC-20 | IF the decision append of `stapel pyramid accept` fails after the baseline write THEN the error names the repeat command `stapel pyramid accept <KEY> --reason "<text>"` and says that the baseline is written. | `pyramid_accept::failed_append_names_repeat` |
| AC-10 | IF the baseline is not TOML, has no `[levels]` table, has a key that is no level, a count that is not a whole number of 0 or more, or is a folder or a symbolic link THEN the guard fails with `pyramid: fail: bad baseline <path>: <reason>` and the run gets no accept choice. | `pyramid_guard::bad_baseline`, `pyramid_guard::baseline_without_levels` |
| AC-19 | IF the newest check run is a current failure whose commit is not HEAD (later commits changed only the ticket folder or machine files) THEN `stapel next` names `stapel check <KEY>` in place of `accept-pyramid`, and `stapel pyramid accept` refuses it, as it refuses a run that `stapel status` does not read as a current failure (an uncommitted Plan edit). | `pyramid_accept::accept_needs_run_at_head` |
| AC-11 | WHEN the newest check run of the ticket failed and the pyramid guard, with an acceptable outcome, is its only failed part THE `stapel next` prints the action `accept-pyramid` with `stapel pyramid accept <KEY> --reason "<text>"`; WHEN another part failed too, or the outcome is `bad-baseline` or `error`, THE action is `fix-check` as before; the skill names the action `accept-pyramid` and says that the person gives the reason; `stapel next` and `stapel pyramid accept` skip a malformed newest record as `stapel status` does. | `pyramid_accept::next_names_accept`, `pyramid_accept::malformed_newest_record` |
| AC-12 | WHEN `stapel pyramid accept [KEY] --reason R` runs with a grant (KEY absent: the branch ticket) THE command first writes the counts of the newest check run into the baseline file of the working tree, then appends one accept decision with the note `pyramid accepted: check <id>: <levels>: R` to the ledger, prints `recorded: pyramid accepted for <KEY>; commit <path>`, and `stapel status`, `stapel next` and `stapel close` count the run as a pass; a decision of another kind, ticket or note form does not. | `pyramid_accept::accept_writes_records` |
| AC-13 | IF there is no newest check run, its only failed part is not the pyramid guard with an acceptable outcome, it has an accept decision already, the reason is empty or white space or makes the ledger line pass its limit, KEY is not the branch ticket, or the working tree's HEAD is not the run's commit THEN `stapel pyramid accept` exits 2 and writes nothing; IF the baseline write fails (a folder, a symbolic link) THEN it exits 2, appends no decision and has used the grant, so a repeat needs a new dialog; IF the decision append fails THEN it exits 2 with the baseline written, and a repeat writes the same baseline and appends the decision; IF it runs in an agent shell with no grant THEN it exits 1 with the refusal that names the dialog, before the other checks. | `pyramid_accept::accept_refusals`, `pyramid_accept::failed_write_needs_new_dialog` |
| AC-17 | IF `stapel ledger add --kind decision` gets a note that starts with `pyramid accepted:` THEN it exits 2, writes nothing and names `stapel pyramid accept`, also before the dialog. | `pyramid_accept::ledger_refuses_accept_note` |
| AC-14 | WHEN an agent runs `stapel pyramid accept KEY --reason R` as one plain command THE guard asks the person with the ticket, the check id, the worse levels and R, adds a one-time grant, and the command consumes it; a pipe or a script gets no dialog; a refusal of AC-13 is shown before the dialog. | `pyramid_accept::accept_dialog` |

## Test plan

Integration tests in three new files `crates/stapel-cli/tests/pyramid_target.rs`,
`crates/stapel-cli/tests/pyramid_guard.rs` and `crates/stapel-cli/tests/pyramid_accept.rs`. The
fixtures are git repositories in a temporary folder with the fake cargo and grammar libraries of
`pyramid.rs` and the guards setup of `check_guards.rs`; the counts come from Rust test files of the
fixture under the shipped `cargo.toml` rules; no test runs a nested cargo build. Light tests: `stapel
cargo test -j 4 -p stapel-cli --test pyramid_target --test pyramid_guard --test pyramid_accept --
--test-threads=4`; before each GREEN also `--test ticket_drift` (the ticket lint) and `--test fixtures`
(the private-data test).

| Category | Cases | Tests |
|---|---|---|
| Report lines | a target of `unit` and `system`, levels not named, a project of 0 tests with a level | `pyramid_target::report_lines` |
| Target refusals | `huge = [0, 10]`, `unit = [-1, 50]`, `unit = [10.5, 50]`, `unit = [60, 40]`, `unit = [60, 90]` with `system = [50, 60]`, every high below 100 in sum, `tolerance = 101`, `tolerance = "5"`, a target with no `[guards]`, `unit = 5`; each in `stapel pyramid` and `stapel check` | `pyramid_target::target_refusals` |
| Worse level | baseline 8 unit 2 system against 5 unit 5 system with `unit = [70, 100]` | `pyramid_guard::worse_fails` |
| Tolerance | growth of exactly 5 and of 6 points with the default; `tolerance = 0` with a growth of 1 point | `pyramid_guard::tolerance` |
| No baseline | a target, no `pyramid.toml` at HEAD and at the base commit; the written file removed and the check run again; the working tree at another commit: no write | `pyramid_guard::no_baseline` |
| Tightened | all levels closer; the working tree at another commit, with and without a baseline | `pyramid_guard::tightened_baseline` |
| No creep | one level 3 points closer and one 2 points further | `pyramid_guard::no_creep` |
| Removed baseline | the base commit has `pyramid.toml`, a ticket commit removes it; the pyramid is no worse; the record field `removed`, `worse = []` | `pyramid_guard::removed_baseline` |
| Warning | shares outside the target, no worse than the baseline | `pyramid_guard::outside_target_warns` |
| When it runs | `--level steps`; no target; a failing suite with a pyramid that passes | `pyramid_guard::when_it_runs` |
| Baseline commit | the written baseline committed: current; a baseline commit with another count: stale; the baseline and another file in one commit: stale | `pyramid_guard::baseline_commit_keeps_check` |
| Bad baseline | not TOML, `huge = 1`, `unit = -1`, `unit = 1.5`, a folder, a symbolic link | `pyramid_guard::bad_baseline` |
| Streams (fix XR1-1) | a worse level and `--level steps`: the `pyramid:` lines on stdout, none on stderr; the AC-7 warning on stderr only | `pyramid_guard::guard_lines_on_stdout` |
| Empty baseline (fix XR1-2) | a committed baseline of all 0 with `unit = [30, 60]` and 10 system tests: written, pass | `pyramid_guard::empty_baseline` |
| Baseline commit with no write (fix XR1-4) | a pass within the tolerance that wrote nothing, then a commit of a baseline equal to its counts: stale | `pyramid_guard::baseline_commit_needs_write` |
| Run not at HEAD (fix XR1-3) | a pyramid-only failure, then a commit of runs.jsonl: next names `stapel check`, accept exits 2; an uncommitted Plan edit: accept exits 2 | `pyramid_accept::accept_needs_run_at_head` |
| No `[levels]` (fix XR1-6) | an empty baseline file, `x = 1`: bad baseline | `pyramid_guard::baseline_without_levels` |
| Emptied baseline (fix XR2-1, XR2-4) | the base commit has unit 10, system 10, a ticket commit sets `[levels]` with no keys, and all zeros: fail `removed`; a base of all zeros: written, pass; a ticket whose tests lose every level against a baseline above 0: no tightening | `pyramid_guard::emptied_baseline` |
| Failed append (fix XR2-3) | a read-only ledger after the baseline write (a malformed ledger is refused before it): exit 2, the error names the repeat command | `pyramid_accept::failed_append_names_repeat` |
| Two faults (fix XMG-1) | `unit = [60, 40]` and an unknown key in `[check]`: `stapel pyramid` exits 2 with the target line | `pyramid_target::target_before_config` |
| Two faults in check (fix CMG-3, XMG-2) | the same file: `stapel check` exits 2 with the target line | `pyramid_target::check_target_before_config` |
| No `[check]` (fix XMG-3) | a valid target and `[guards] dir`, no `[check]`: exit 2, `a target needs [check]` | `pyramid_target::target_needs_check` |
| Not a table (fix XMG-4) | `[pyramid] target = 5`: exit 2, `is not a table` | `pyramid_target::target_not_a_table` |
| Malformed newest record (fix XR2-5) | a newest check record with no result above a pyramid-only failure at HEAD: `stapel next` and `accept` judge the older run as `stapel status` does | `pyramid_accept::malformed_newest_record` |
| Failed write uses the grant (fix CR2-3) | a granted accept whose baseline is a folder: exit 2, then a repeat with no new grant exits 1 | `pyramid_accept::failed_write_needs_new_dialog` |
| Next | only the pyramid failed, `worse` and `removed`; a `bad-baseline` run; the pyramid and the suite failed; a passing check after an accepted one; the installed skill text | `pyramid_accept::next_names_accept` |
| Accept | a grant from the dialog with and without KEY: the ledger line, the baseline file, then `status`, `next` and `close` read a pass, also after the baseline commit; a `removed` run; decisions with the right note under another ticket, as a `finding`, and with a leading space: no pass | `pyramid_accept::accept_writes_records` |
| Accept refusals | no check run; a newest run that passed, one with a failed suite, one at the level `steps`, an older pyramid failure under a newer run, a `bad-baseline` run, a run accepted already, HEAD moved after the run, `--reason ""`, `--reason "  "`, a reason past the ledger line limit, a foreign KEY, a baseline folder, a malformed ledger, then a repeat, an agent shell with no grant and no run | `pyramid_accept::accept_refusals` |
| Ledger note | `stapel ledger add --kind decision --note "pyramid accepted: check x: unit: y"` with a grant and in the dialog; a note `pyramid accepted later` that does not start with the prefix is written | `pyramid_accept::ledger_refuses_accept_note` |
| Dialog | one plain command; in a pipe; in `sh -c`; with a refusal; a grant used twice | `pyramid_accept::accept_dialog` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `[pyramid.target]` | table of level to `[low, high]` | 0 keys / every level | no keys: no target lines and no guard | an unknown level, a non-list or a list not of two: refused | whole percents | `pyramid_target::report_lines`, `pyramid_target::target_refusals` |
| `low`, `high` | whole number | 0 / 100 | — | outside 0 to 100, a float, a string, low above high: refused | exact | `pyramid_target::target_refusals` |
| `[pyramid] tolerance` | whole number | 0 / 100 | absent: 5 | outside 0 to 100, a float, a string: refused | whole points | `pyramid_target::target_refusals`, `pyramid_guard::tolerance` |
| `pyramid accept --reason` | text | 1 character / the ledger line limit | empty or white space: refused | a reason that passes the ledger line limit: refused | as typed | `pyramid_accept::accept_refusals` |
| `pyramid accept KEY` | ticket key | — | absent: the branch ticket | a foreign key: refused | — | `pyramid_accept::accept_refusals` |
| baseline counts | whole number | 0 / any | absent level: count 0 | negative, a float, an unknown level: bad baseline | exact | `pyramid_guard::bad_baseline` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| guards folder | no `pyramid.toml` | written, pass | `pyramid_guard::no_baseline` |
| guards folder | `pyramid.toml` a folder, a symbolic link, not TOML | bad baseline, fail | `pyramid_guard::bad_baseline` |
| guards folder | the baseline edited by hand in a commit | read as it is; the guards dialog of STP-41 asks for the write | not promised |
| git | the working tree at another commit than the checked one | no baseline written | `pyramid_guard::tightened_baseline` |
| check records | the newest run passed or failed in another part | no accept | `pyramid_accept::accept_refusals` |
| process ledger | a malformed line | refused by the ledger check of STP-18 | not promised |
| grammar library | `rust` missing in the check copy | the guard fails with the outcome `error` and the refusal of STP-51; no accept choice | not promised |
| git | the base commit has the baseline, HEAD has not | fail, accept choice | `pyramid_guard::removed_baseline` |
| git | a detached HEAD in the working tree | read as HEAD | not promised |
| git | a shallow clone, a linked worktree whose folder is gone | refused by `stapel check` as before (STP-35) | not promised |
| junit runner | the report of the suite run in the check copy | counted as `stapel pyramid` does | not promised |

### Abuse

| Attempt of a careless agent | Outcome | Test |
|---|---|---|
| runs `stapel pyramid accept` in a pipe or a script | no grant: exit 1 | `pyramid_accept::accept_dialog` |
| writes `pyramid.toml` with Write or Edit | the guards dialog of STP-41 asks the person | not promised here (STP-41) |
| appends a `pyramid accepted` decision to the ledger with Edit | denied by the guard of `.stapel/process-ledger.jsonl` | not promised here (STP-18) |
| writes the note `pyramid accepted: …` with `stapel ledger add --kind decision` | refused, exit 2 | `pyramid_accept::ledger_refuses_accept_note` |
| removes `pyramid.toml` with `git rm` and commits, so that a worse pyramid looks like a first baseline | fail: baseline removed in this ticket | `pyramid_guard::removed_baseline` |
| commits an older, worse `pyramid.toml` | read as it is; the guards dialog of STP-41 asks for the write | not promised (SR1-10 deferred) |
| widens `[pyramid.target]` or the tolerance in `stapel.toml` | the guard of `.stapel/stapel.toml` asks; the review of a changed target is ticket 7 | not promised (R16) |

**Review Focus:** a level whose share is inside its range in the baseline and outside now (baseline
distance 0; `pyramid_guard::worse_fails`); a sum of 0 tests with a level in the baseline and some now
(`pyramid_guard::tolerance`); an accept after a newer check run that the person did not see
(`pyramid_accept::accept_refusals`); a baseline written by `accept` that a later tightening rewrites
(`pyramid_guard::tightened_baseline`).

**Author self-check.** Done on 2026-12-07, again after spec review round 1: each promise item maps to a
criterion (1: AC-2, AC-4; 2: AC-1; 3: AC-3, AC-4, AC-5, AC-6, AC-8, AC-9, AC-10, AC-15, AC-16; 4: AC-7;
5: AC-11, AC-12, AC-13, AC-14, AC-17).

## Design

### Facts

- F-1: `crates/stapel-cli/src/pyramid.rs` `run` counts the levels of `index::compiled_tests(top)` or
  `index::junit_tests(top)` and prints the lines `level`, `technique`, `no-level`, `no-technique`.
- F-2: `crates/stapel-cli/src/check.rs` runs the `[[guards.check]]` entries after the project commands
  at the levels `head` and `full` (`Runner::guards`) in the check copy, and writes a tightened line
  baseline into the working tree only when its HEAD is the checked commit.
- F-3: `crates/stapel-core/src/checkstate.rs` `current` makes a pass stale when a later commit changes a
  file of the guards folder, except a ratchet baseline whose lines are a subset of those at the checked
  commit.
- F-4: `crates/stapel-core/src/config.rs` keeps `[pyramid]` as raw TOML (`level`, `technique`,
  `components`); `stapel ledger add --kind decision` gets its dialog and grant from
  `crates/stapel-core/src/dialog.rs` and `guard.rs`.

### Shape

- `crates/stapel-core/src/config.rs`: `Pyramid` gains `target` and `tolerance`, kept raw.
- `crates/stapel-cli/src/pyramid.rs`: `Target` (parse and AC-2 checks against the known names),
  `count(top)` that returns the pyramid, `distance`, the `target` lines; `accept(key, reason, grant)`.
- `crates/stapel-cli/src/check.rs`: the pyramid guard after `Runner::guards`, its lines, the baseline
  write and the record field `pyramid` (`outcome`, `counts`, `worse`).
- `crates/stapel-core/src/checkstate.rs`: the baseline exception of AC-9, and a failed run whose only
  failed part is the pyramid and that has a `pyramid accepted: check <id>:` decision counts as a pass.
- `crates/stapel-cli/src/next.rs` and `crates/stapel-core/src/next.rs`: the action `accept-pyramid`.
- `crates/stapel-core/src/dialog.rs`, `guard.rs`, `crates/stapel-cli/src/main.rs`: the command, its
  dialog and its grant.
- `crates/stapel-cli/assets/`: the skill line of `accept-pyramid`; `stapel init` installs it here.

### Decisions (before the build)

- 2026-12-07, agent: the pyramid guard counts the pyramid in the check copy with the same functions as
  `stapel pyramid`, so the counts of the report and of the guard cannot differ; the grammar libraries
  live in the git common folder, which the check copy shares.
- 2026-12-07, agent: the accepted run stays `result: fail` in `runs.jsonl`; the decision record is what
  makes it count as a pass, so the runs file is never rewritten.

### Decisions (as built)

- 2026-12-07, agent: `read_target` in `pyramid.rs` runs before `validate_config` of STP-55 (DEP-1), so a bad
  target exits 2; `refuse_bad_target` runs in `check::run` right after `repo::open`, before the ticket is
  resolved. Refusal keys: `pyramid.target.<level>`, `pyramid.target` (sums, no guards dir),
  `pyramid.tolerance`; a value that is no list gets `not a list of two bounds [low, high]` (added to AC-2).
- 2026-12-07, agent: shares and distances compare as whole-number fractions; every printed number has
  one decimal, also a distance of 0 (`0.0`); a pass prints `pyramid: pass`.
- 2026-12-07, agent: `pyramid::guard` in `pyramid.rs` gets the copy, the baseline text of HEAD, whether the
  base commit has one, a mode reason from `git ls-tree` (`a folder`, `a symbolic link`), the write path (only
  when the working tree's HEAD is the checked commit) and the short sha; `store` refuses to write through a
  symbolic link.
- 2026-12-07, agent: the written baseline is an uncommitted file, which `stapel check` refuses like any
  other, so a second check before the commit is refused (AC-5 changed); the AC-9 exception in
  `checkstate.rs` compares `[levels]` with the counts of the newest record only when it was accepted or
  passed with `wrote` (fix step 16); `current_skipping` ignores the baseline path, so `plan_accept` takes a
  repeat after a failed decision append; a pyramid-only failure not at HEAD gives `run-check` (AC-19).
- 2026-12-07, agent: `plan_accept`, `pyramid_only` and `accepted` in `records.rs` hold every refusal of
  AC-13, so the dialog of `prepare_accept` shows them; a `removed` run gives the levels text `baseline
  removed`; the note joins levels with `, `. `stapel ledger add` refuses the prefix in `plan_ledger` only.
- 2026-12-07, agent: `no_creep` passed before the GREEN of step 6, so it became the coverage step 6b; step
  11 changed `accept_dialog` of step 10 with a `history:` line (Plan).
- 2026-12-07, agent (XR1-1): the `pyramid:` lines go to stdout like the guard lines of STP-41; only the
  AC-7 warning goes to stderr; AC-3 and AC-8 said stderr and now say stdout.
- 2026-12-07, agent (XR1-7, DR-3): texts no criterion lists: `pyramid.target: is not a table`, and a failed
  write `pyramid: pass; baseline not written: <error>` or `baseline not tightened: <error>`; the guard
  still passes then.
- 2026-12-07, agent (XR1-2): a baseline of sum 0 counts as no baseline (AC-18), so the term Distance gives
  0 with a sum of 0 and an empty baseline never fails the first tests of a level.
- 2026-12-07, agent (XR2-1): `guard` takes the text of the base commit's baseline in place of a bool, so a
  sum-0 baseline at HEAD over a base above 0 is `removed`; `accept()` names the repeat command on a failed
  append (AC-20).
- 2026-12-07, agent (steps 22 to 24): `checkstate::well_formed` and `newest_record` give the newest check
  run to `next.rs` and `plan_accept`; `check.rs` finds the root with `stapel_root` and runs
  `refuse_bad_target` before `repo::open`; the no-baseline and sum-0 branches of `guard` share one closure
  `first_baseline`.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `pyramid_target::report_lines` |
| AC-2 | `pyramid_target::target_refusals`, `pyramid_target::target_before_config`, `pyramid_target::check_target_before_config`, `pyramid_target::target_needs_check`, `pyramid_target::target_not_a_table` |
| AC-3 | `pyramid_guard::worse_fails`, `pyramid_guard::guard_lines_on_stdout` |
| AC-4 | `pyramid_guard::tolerance` |
| AC-5 | `pyramid_guard::no_baseline` |
| AC-6 | `pyramid_guard::tightened_baseline` |
| AC-7 | `pyramid_guard::outside_target_warns` |
| AC-8 | `pyramid_guard::when_it_runs` |
| AC-9 | `pyramid_guard::baseline_commit_keeps_check`, `pyramid_guard::baseline_commit_needs_write` |
| AC-10 | `pyramid_guard::bad_baseline`, `pyramid_guard::baseline_without_levels` |
| AC-11 | `pyramid_accept::next_names_accept`, `pyramid_accept::malformed_newest_record` |
| AC-12 | `pyramid_accept::accept_writes_records` |
| AC-13 | `pyramid_accept::accept_refusals`, `pyramid_accept::failed_write_needs_new_dialog` |
| AC-14 | `pyramid_accept::accept_dialog` |
| AC-15 | `pyramid_guard::no_creep` |
| AC-16 | `pyramid_guard::removed_baseline` |
| AC-17 | `pyramid_accept::ledger_refuses_accept_note` |
| AC-18 | `pyramid_guard::empty_baseline`, `pyramid_guard::emptied_baseline` |
| AC-19 | `pyramid_accept::accept_needs_run_at_head` |
| AC-20 | `pyramid_accept::failed_append_names_repeat` |

## Plan

Route: full (tags `interface`, `guard`, `data`), auto.

1. Target lines (AC-1; test `pyramid_target::report_lines`): the RED adds the test file and the test;
   the GREEN reads `[pyramid.target]` and `tolerance` and prints the `target` lines.
2. Target refusals (AC-2; test `pyramid_target::target_refusals`): the RED adds the test; the GREEN
   refuses a bad target in `stapel pyramid` and `stapel check`.
3. The guard (AC-3, AC-4, AC-8; tests `pyramid_guard::worse_fails`, `pyramid_guard::tolerance`,
   `pyramid_guard::when_it_runs`): the RED adds the test file and the three tests, whose fixtures commit a
   baseline; the GREEN counts the pyramid in the check copy at the levels `head` and `full` when a target
   is set, reads the baseline of HEAD, compares exactly with the tolerance (default 5), fails worse levels
   and writes the record field; with no baseline it passes and writes nothing.
4. No baseline (AC-5; test `pyramid_guard::no_baseline`): the RED adds the test; the GREEN writes the
   first baseline when the working tree's HEAD is the checked commit.
5. Removed baseline (AC-16; test `pyramid_guard::removed_baseline`): the RED adds the test; the GREEN
   reads the baseline of the base commit and fails when only that one exists.
6. Tightened baseline (AC-6; test `pyramid_guard::tightened_baseline`): the RED adds the test; the GREEN
   writes a pyramid with no level worse and one better as the baseline.
6b. No creep (AC-15; test `pyramid_guard::no_creep`): one coverage commit with a `history:` line, since
   the test passes before the GREEN of step 6.
7. Warning (AC-7; test `pyramid_guard::outside_target_warns`): the RED adds the test; the GREEN warns.
8. Bad baseline (AC-10; test `pyramid_guard::bad_baseline`): the RED adds the test; the GREEN fails a bad
   baseline.
9. Baseline commit (AC-9; test `pyramid_guard::baseline_commit_keeps_check`): the RED adds the test; the
   GREEN adds the baseline exception to `checkstate`.
10. The dialog (AC-14; test `pyramid_accept::accept_dialog`): the RED adds the test file and the test,
    whose refusal case is a ticket with no check run; the GREEN adds the command `stapel pyramid accept`
    with its agent-shell refusal and grant, and its dialog in `dialog.rs` and `guard.rs`.
11. Accept (AC-12, AC-13; tests `pyramid_accept::accept_writes_records`, `pyramid_accept::accept_refusals`,
    `pyramid_accept::accept_dialog`): the RED adds the tests and changes `accept_dialog` (`history:`);
    the GREEN adds the checks, the baseline write, the decision, and the pass in `checkstate`.
12. The ledger note (AC-17; test `pyramid_accept::ledger_refuses_accept_note`): the RED adds the test;
    the GREEN refuses the prefix in `plan_ledger`, which the dialog also runs.
13. Next (AC-11; test `pyramid_accept::next_names_accept`): the RED adds the test; the GREEN adds the
    action `accept-pyramid` and the skill line, and runs `stapel init` in this repository.
14. Fix (XR1-1; AC-3, AC-8; test `pyramid_guard::guard_lines_on_stdout`): one coverage commit, since the
    code already prints the `pyramid:` lines on stdout and the warning on stderr.
15. Fix (XR1-2, DR-2; AC-18; test `pyramid_guard::empty_baseline`): the RED adds the test; the GREEN reads
    a baseline whose counts sum to 0 as no baseline.
16. Fix (XR1-4, CR1-2, DR-1; AC-9; test `pyramid_guard::baseline_commit_needs_write`): the RED adds the
    test; the GREEN records in the field `pyramid` whether the run wrote the baseline, and `checkstate`
    keeps the exception only for such a run or an accepted one.
17. Fix (XR1-3, XR1-9, DR-3; AC-19; test `pyramid_accept::accept_needs_run_at_head`): the RED adds the
    test; the GREEN makes `stapel next` and `plan_accept` take only a current failure at HEAD, and the
    help text of `accept` names the branch ticket.
18. Fix (XR1-6, DR-3; AC-10; test `pyramid_guard::baseline_without_levels`): the RED adds the test; the
    GREEN fails a baseline with no `[levels]` table.
19. Fix (XR2-1, XR2-4; AC-18; test `pyramid_guard::emptied_baseline`): the RED adds the test (`history:`);
    the GREEN takes a sum-0 baseline as none only when the base commit has none or one of sum 0, else
    fails as `removed`, and never tightens to a pyramid with a sum of 0.
20. Fix (XR2-3, CR2-1, XR2-6; AC-20; test `pyramid_accept::failed_append_names_repeat`): the RED adds the
    test (`history:`); the GREEN names the repeat command in the error of a failed decision append.
21. Coverage (XMG-1, CMG-2; AC-2; test `pyramid_target::target_before_config`): one commit adds the test
    (`history:`); it passes, since `read_target` already runs before `validate_config`.
22. Fix (XR2-5; AC-11; test `pyramid_accept::malformed_newest_record`): the RED adds the test (`history:`);
    the GREEN makes `stapel next` and `plan_accept` skip a malformed newest record as `checkstate` does.
23. Fix (CMG-3, XMG-2, CR2-2; AC-2; test `pyramid_target::check_target_before_config`): the RED adds the
    test (`history:`); the GREEN runs `refuse_bad_target` before `repo::open` in `check.rs`, and joins
    the two identical baseline-write branches of `guard` into one.
24. Fix (XMG-3; AC-2; test `pyramid_target::target_needs_check`): the RED adds the test (`history:`); the
    GREEN makes `read_target` refuse a target with no `[check]`.
25. Coverage (XMG-4; AC-2; test `pyramid_target::target_not_a_table`): one commit adds the test
    (`history:`).
26. Coverage (CR2-3; AC-13; test `pyramid_accept::failed_write_needs_new_dialog`): one commit adds the
    test (`history:`).

## Review

- Spec review: rounds 1 and 2 (stapel-spec-reviewer); round 2 had no HIGH.
- Dependency review against STP-55: DEP-1 (merge), resolved by merging main after the close of STP-55.
- Code review round 1: stapel-reviewer, stapel-external-reviewer on opus, stapel-drift on the whole ticket
  (drift runs once); fix steps 14 to 18.
- Code review round 2: stapel-reviewer, stapel-external-reviewer on opus; the HIGH XR2-1 went to the person,
  who chose on 2026-12-07 to fix it in this ticket; fix steps 19 and 20.
- Merge review `merge:7cc1277c` after the merge of main with STP-55: stapel-reviewer and
  stapel-external-reviewer on opus; coverage step 21 for XMG-1.
- At the close the person chose to fix the small LOW inconsistencies (steps 22 to 26) and defer the rest.
- No promise about a screen, so no stand.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 2 | 5 | 4 | 0 | defer 1, patch 10 |
| spec-review | 2 | reviewer | 0 | 6 | 5 | 0 | defer 1, patch 10 |
| code-review | 1 | drift, external, reviewer | 0 | 4 | 11 | 0 | defer 4, patch 11 |
| code-review | 2 | external, reviewer | 1 | 2 | 6 | 0 | patch 9 |
| code-review | merge:7cc1277c | external, reviewer | 0 | 1 | 7 | 0 | defer 1, no-change 1, patch 6 |
| dependency | STP-55:ddc688b3:317ff50a | depends | 0 | 1 | 0 | 0 | no-change 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | e7f850b | 2026-12-07T14:35:38Z | cached 19, pass 3 |
<!-- stapel:review:end -->

## Summary

The test pyramid has a target and a guard. `[pyramid.target]` gives each level a range of shares and
`[pyramid] tolerance` the allowed growth of a distance (5 by default); `stapel pyramid` prints the share and
distance per level. `stapel check` at the levels `head` and `full` compares the pyramid with the baseline
`pyramid.toml` in the guards folder: it fails a level that moved away from its range by more than the
tolerance, writes a first baseline, tightens it when a level moved closer, and fails a removed or emptied
baseline. `stapel pyramid accept` takes a worse pyramid only through a permission dialog with the person's
reason, writes the baseline and a ledger decision, and `stapel next` names it as the action
`accept-pyramid`.

Build: 26 plan steps (13 planned, 13 from reviews), 5 full checks, the last 1454 tests passed. Code review:
2 rounds and a merge round; one HIGH (XR2-1, an emptied baseline passed the guard), fixed in step 19 by the
person's choice.

For the person to decide (agent decisions, which can be overruled):
- CR2-3: a failed baseline write uses the grant; a repeat needs a new dialog.
- CMG-1: `stapel pyramid` does not check `[check] cargo` when it runs no tests; a fix changes STP-6 and
  STP-55, so it is left for a new ticket.

Deferred:
- SR1-10, SR2-11 (spec review, outside the promise).
- XMG-5: the merge review pack has no blast radius section (from STP-55).
- XR1-5: untested AC-5 dirty-tree refusal and AC-9 through `stapel next` and `stapel close`.
- XR1-8: a guards folder that is a link, a submodule baseline.
- XR1-10: a folder at the base commit's baseline path.
- CR1-1: a target in the working tree but not at HEAD.
