# STP-48 — The suite time of stapel check

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2e; the finding CK2-1, deferred at the close of STP-45.

### Frame

**Problem.** The suite run inside `stapel check` took 6191 s and 7680 s in STP-47, while libtest reports
about 700 s for its 85 test binaries. Two head checks ran out of the 9000 s limit. The investigation of
2026-12-02 points to the target folder of the check, `<git common dir>/stapel/check-target`: it is shared by all
checks, and nothing in the check removes it. Its `debug/deps` holds 1 060 846 files (1 059 929 of them
`.o`), 33 GB in all; `target` of a fresh worktree holds 1075 files in `debug/deps`, 402 MB in all.

Measured, the tests of `stapel-core`:

| Run | Tree | Target folder | Wall time |
|---|---|---|---|
| `stapel cargo test` | worktree | `target` of the worktree | 20.6 s (10.5 s of them the build) |
| probe, `run_cargo_watched` (run by the person) | worktree | `target` of the worktree | 7.9 s |
| probe, `run_cargo_watched` (run by the person) | copy in `TMPDIR` | `check-target` | 655 s (85 s before the first binary) |
| `stapel cargo test` | worktree | `check-target` | 726 s |

So the cleared environment, the process group, the pipes, the closed standard input and the copy are not
the cause; the target folder is. Why a large folder slows the start of each test binary is not known.

**Plan item:** 5.2e.

**Risk tags:** `data` (the check deletes a folder under the git common dir), `interface` (a new output
line).

**Non-goals.** The mechanism inside macOS or cargo that makes the large folder slow; a change of the
cargo profile or of incremental compilation; the `target` folders of worktrees; the step cache; the time
limit `[check] timeout_secs`; the order of the steps and the suite.

**Promise (closed list).**

1. Clean: a cargo check empties its target folder before its first cargo run, while it holds the check
   lock, so no check reuses build output of an earlier check; the steps and the suite of one check still
   share the folder.
2. Only its own folder: the check removes nothing outside `<git common dir>/stapel/check-target`; when that path is
   a symbolic link, it removes the link and not what the link points to.
3. Shown: the check prints the time that the removal took.
4. Blocked: when the folder cannot be removed, the check refuses and names the path, and no cargo runs.

Not promised: a bound on the time of the suite or of a check (measured at the stand); the size that the
folder reaches within one check; the junit runner, which does not use the folder; a folder that a process
outside stapel writes to during the removal.

**Prior art.** STP-4 and STP-6 (the target folder and the lock under `.git/stapel/`), STP-27 (the folder is
shared by worktrees), STP-35 (the step cache and the time limit), STP-45 (the times of the stages).

**Size.** About 60 source and 150 test lines; about 4 Plan steps. Route: full, auto (risk tags).

### Decisions

- 2026-12-02: Decision (order, the human): plan item 5.2e is added and taken before tickets 3 and 4 of 5.2
  (ledger 2026-12-02).
- 2026-12-02: Decision (fix, the human): the check empties its target folder before every check. Rejected
  (recommended): empty it only above a number of files; also rejected: only print a warning.
- 2026-12-02: Decision (threshold key, the human): a `[check]` key with a default, asked for the case of a
  threshold; it does not apply, because the folder is emptied before every check.
- 2026-12-02: Decision (order, agent): a check refused after its clean prints no times, as it prints no `copy:` line
  now (SR1-1). A link at the path is removed, as the Frame says; a person who linked the folder to another disk
  loses the link (SR1-7, deferred).
- 2026-12-02: Assumption: the cold build costs each check some minutes; the stand measures it.

## Spec

Terms:

- **Target folder**: `<git common dir>/stapel/check-target`, the `CARGO_TARGET_DIR` of every cargo run, project
  command and guard of a check with `runner = "cargo"`.
- **Cargo check**: a `stapel check KEY` with `runner = "cargo"`, at any level, without `--list` and `--history`.
- **Clean**: the removal of the target folder by a cargo check.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a cargo check has the check lock and has validated its cargo program THE check removes what is at the path of the target folder, with all content, before it waits for the cargo slot and before its first cargo run (`cargo --version` included), in the main worktree and in a linked one; a missing folder is no error; the runs of that check, steps and suite, share the folder that its first run makes. | `check_times::clean_empties_the_target`, `cargo_lock::check_cleans_before_the_slot` |
| AC-2 | WHEN no test run of the check needs the folder (every step `cached` at the level `steps`, or a build input above the worktree) THE check cleans all the same. | `check_times::clean_without_a_test_run` |
| AC-3 | IF the path of the target folder is a symbolic link (to a folder, or dangling) or a file THEN the check removes the link or the file only; a symbolic link inside the folder is removed as a link; what a link points to keeps its content. | `check_times::clean_follows_no_link` |
| AC-4 | IF the target folder cannot be removed THEN the check exits 2 and stderr holds `stapel: check target folder not removed: <path>: <error>`; no cargo runs, no record is written and the check's copy is removed. | `check_times::unremovable_target_is_refused` |
| AC-5 | WHEN a cargo check that has cleaned prints its `copy:` line THE check prints `clean: <n> s` (whole seconds of the removal; `0` when nothing was there) between it and the `cargo slot:` line; IF the check is refused after the clean (the cargo slot, a failing `cargo --version`) THEN it prints none of these lines, as now, and the folder stays removed. | `check_times::clean_time_line`, `check::report_matches_golden`, `check::config_toolchain_build_script_and_links_are_unverified`, `check::closed_ticket_is_checked_at_its_last_commit` |
| AC-6 | IF a cargo check is refused at or before the validation of its cargo program (dirty tree, no steps, a held check lock, a `[check] cargo` that does not exist, and the other refusals there), or the call is `--list` or `--history`, or the runner is `junit`, THEN the target folder stays as it was and no `clean:` line is printed. | `check_times::no_clean_without_a_cargo_check` |

### Guarantees

- **Promised:** Frame item 1 by AC-1, AC-2 and AC-6; item 2 by AC-3; item 3 by AC-5; item 4 by AC-4. Unchanged: the
  order copy, slot, ticket of STP-45 AC-4 (`check_times::copy_and_slot_times`); the folder is the one of the
  project commands (`check_project::cargo_commands_share_the_target`); the record of the check; the step cache,
  which reads records and never the folder. Changed on purpose: every cargo check builds cold.
- **Not promised:** the Frame's list; a time for the removal (the first one takes away about a million files); a
  trace of the clean in `runs.jsonl`; the state of the folder after a removal that failed or was stopped half
  way (the next check removes the rest); that a folder of another name under `.git/stapel/` is cleaned.

The clean, as the copy, comes before the start of the time limit `[check] timeout_secs`.

**Author self-check (item 7).** Done on 2026-12-02: each promise item maps to a criterion; `Lock::take` is held
for the whole check and lies in the git common dir, so two checks of one repository never clean at once; only
`check.rs` names the folder, so no other command reads it; the cargo program is validated before the clean, so a
`[check] cargo` that fails the validation deletes nothing (XR2-4: one that passes it and fails `--version` does, AC-5); the folder is made again by cargo itself.

## Test plan

Integration tests in `crates/stapel-cli/tests/`: `check_times.rs` (fixtures `repo_with_fake_cargo`,
`recording_fake`, `configure`, `run_check`) and `check.rs` (the two goldens, the masks of `without_cargo_line`).
A new stand-in `target_fake` (in `check_times.rs`) runs the fake cargo and, at every run, `--version` included,
first lists `$CARGO_TARGET_DIR` (empty when missing) into a dump file outside the repository, then makes the folder and
adds a file of its own to it.
Light tests: `stapel cargo test -j 4 -p stapel-cli --test check_times -- --test-threads=4` and `--test check`;
before each GREEN also `--test ticket_drift` (the ticket lint) and `--test fixtures` (the private-data test).

| Category | Cases | Tests |
|---|---|---|
| Clean | a marker file and a nested folder in the target folder before the check: gone at the first run, `cargo --version`; each run adds a file: the last run sees the files of all earlier runs of its check; a second check sees no file of the first; a check in a linked worktree on a detached HEAD cleans the same folder; a `CARGO_TARGET_DIR` of the caller keeps its content | `check_times::clean_empties_the_target` |
| Before the slot | another holder has the only cargo slot: while the check waits, the old build output is gone and no cargo has run | `cargo_lock::check_cleans_before_the_slot` |
| No test run | every step `cached` at `--level steps`; a `rust-toolchain.toml` in `TMPDIR`: the marker is gone in both | `check_times::clean_without_a_test_run` |
| Links | the path is a link to a folder with a file, a dangling link, a file; a link inside the folder to a folder with a file: the files behind the links stay, the check passes and the path is then a folder of its own | `check_times::clean_follows_no_link` |
| Refusal | a folder of mode 0555 with a file in it: exit 2, the message names the path, the recording cargo ran nothing, no record, `TMPDIR` is empty (skipped where the mode does not stop the user, and the mode set back before the asserts, as in `unwritable_log_folder`) | `check_times::unremovable_target_is_refused` |
| Line | the line between `copy:` and `cargo slot:`, whole seconds, `clean: 0 s` without a folder; both goldens; a `[check] cargo` that exits 1 on `--version`: exit 2, no `clean:` line, the marker is gone | `check_times::clean_time_line`, `check::report_matches_golden`, `check::config_toolchain_build_script_and_links_are_unverified`, `check::closed_ticket_is_checked_at_its_last_commit` |
| No clean | a dirty tree, a ticket without steps, a held lock, a `[check] cargo` that does not exist, `--list`, `--history`, the runner `junit`: the marker stays, no `clean:` line | `check_times::no_clean_without_a_cargo_check` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| target folder | path in the git common dir | missing / about a million files (measured at the stand) | removed; `clean: 0 s` | a link or a file: removed as such | exact path | `check_times::clean_follows_no_link` |
| seconds of `clean:` | whole number | 0 / no bound | `0` for a missing folder | none | whole seconds, cut; that the number is the removal's own time is shown by the stand, not by a test | `check_times::clean_time_line` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | detached HEAD; linked worktrees, including ones whose folder is gone | the folder lies in the git common dir, as before; cleaned from a linked worktree on a detached HEAD; a worktree whose folder is gone plays no part | `check_times::clean_empties_the_target` |
| git | dirty tree: staged, unstaged, untracked, ignored files | refused before the clean, exit 2 | `check_times::no_clean_without_a_cargo_check` |
| git | history shape, shallow clone, object format, submodules, commit messages, paths, configuration | not read by the clean; not promised | — |
| cargo | workspace, custom targets, configuration, build scripts, lock file, offline, output format | not read by the clean: cargo builds cold in an empty folder; not promised | — |
| cargo | environment: CARGO_*, RUSTC*, RUSTFLAGS, PATH choosing another cargo | a `CARGO_TARGET_DIR` of the caller is not read; the cleaned path is the one the check sets | `check_times::clean_empties_the_target` |
| os | case-insensitive file systems; symlinks; file permissions | links: handled; permissions: refused, exit 2; the one fixed name plays no part in case rules | `check_times::clean_follows_no_link`, `check_times::unremovable_target_is_refused` |
| os | processes: signals, process groups, children that leave the group, pid reuse | a process outside the check that writes during the removal: not promised; the check lock keeps a second check out | `check_times::no_clean_without_a_cargo_check` |
| os | time: clock skew, time zones | the seconds come from a monotonic clock | `check_times::clean_time_line` |
| os | WSL: Windows binaries on PATH, memory limits of the VM | not promised | — |

**Review Focus:** a file system mounted at the path (its content is removed first, then the removal of the mount point fails and AC-4 refuses; not promised further, XR1-3); a kill during the removal (the
next check removes the rest, not promised further); a link inside the folder
(`check_times::clean_follows_no_link`); a process that writes during the removal (not promised); the caller's
`CARGO_TARGET_DIR` (`check_times::clean_empties_the_target`).

## Design

### Facts

- F-1: the check in `crates/stapel-cli/src/check.rs` takes `Lock::take(&dir)` on `check.lock` in the git common
  dir, makes the copy, validates the cargo program, waits for the cargo slot (`crate::cargo::take`), then sets
  `target = dir.join("check-target")` and runs `cargo_version`.
- F-2: the time limit starts after the slot; the `copy:` and `cargo slot:` lines are printed after
  `cargo --version`, only for the runner `cargo`.
- F-3: on Unix, `std::fs::remove_dir_all` removes a symbolic link at the path as a link and follows no link inside;
  a file at the path is an error.
- F-4: a refusal after `Worktree::create` drops the copy, which removes it.

### Shape

- `crates/stapel-core/src/worktree.rs`: a function `clean_target(path)`: `symlink_metadata`; not found: done; a folder:
  `remove_dir_all`; anything else: `remove_file`; the error text of AC-4.
- `check.rs`: after the validation of the cargo program and before the slot, for the runner `cargo`: time the
  call; an error is a refusal; print the line between the two lines of STP-45.

### Decisions (before the build)

- 2026-12-02, agent: the clean comes before the wait for the cargo slot, so a long removal holds no slot, and
  before the start of the time limit, as the copy does.

### Decisions (as built)

- Step 1 (159b74e, fcd9f41): `remove_dir_all` after the validation of the cargo program and before the slot; the
  first GREEN also did step 2's work and was narrowed by an amend before step 2 began.
- Step 2 (cd82e00, 55222ec): `clean_target` in `worktree.rs`. 2026-12-02, agent: the RED first allowed
  `cargo --version` runs in the refusal test; it now asserts that no cargo ran, and both local commits were rebuilt.
- Step 3 (e4bb9f5, d3d69e0): the time of the call is taken with a monotonic `Instant`; the line is printed with
  the two lines of STP-45.
- Step 4 (d3932cc): one coverage commit.
- `stapel check` at a82b755 (level head): pass.
- Step 5 (12a36d9): one coverage commit after code review round 1 (drift-1, CR1-1, XR1-1); moving the clean below
  `crate::cargo::take` makes it fail.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `check_times::clean_empties_the_target`, `cargo_lock::check_cleans_before_the_slot` |
| AC-2 | `check_times::clean_without_a_test_run` |
| AC-3 | `check_times::clean_follows_no_link` |
| AC-4 | `check_times::unremovable_target_is_refused` |
| AC-5 | `check_times::clean_time_line`, `check::report_matches_golden`, `check::config_toolchain_build_script_and_links_are_unverified`, `check::closed_ticket_is_checked_at_its_last_commit` |
| AC-6 | `check_times::no_clean_without_a_cargo_check` |

Changed by this ticket: `check::report_matches_golden`, `check::config_toolchain_build_script_and_links_are_unverified` and
`check::closed_ticket_is_checked_at_its_last_commit` get the new line.

Stand (Review): the wall time of the first clean, of the suite build and of the suite run in this ticket's own
check, against 6191 s and 7680 s of STP-47; the number of files in `debug/deps` after that check.

## Plan

Route: full (tags `data`, `interface`), auto.

1. Clean (AC-1, AC-2; tests `check_times::clean_empties_the_target`, `check_times::clean_without_a_test_run`): the
   RED adds the two tests; the GREEN removes the folder in `check.rs` before the cargo slot (`remove_dir_all`; a
   missing folder is no error; another error refuses the check with its plain text).
2. Links and refusal (AC-3, AC-4; tests `check_times::clean_follows_no_link`,
   `check_times::unremovable_target_is_refused`): the RED adds the two tests (they fail by the file at the path and
   by the message); the GREEN adds `clean_target` in `worktree.rs` with the AC-4 text.
3. Line (AC-5; tests `check_times::clean_time_line`, `check::report_matches_golden`,
   `check::config_toolchain_build_script_and_links_are_unverified`,
   `check::closed_ticket_is_checked_at_its_last_commit`): the RED adds the first test, the line in both goldens and
   its mask in `without_cargo_line`, and the line in the other tests; the GREEN prints the line.
4. No clean (AC-6; test `check_times::no_clean_without_a_cargo_check`): one coverage commit; the asserts are negative
   and hold before the code too.
5. Fix after code review round 1 (drift-1, CR1-1, XR1-1; test `cargo_lock::check_cleans_before_the_slot`): one
   coverage commit; while another holder has every cargo slot, the check waits and the target folder is already gone.

## Review

Spec review: round 1 by stapel-spec-reviewer; no HIGH finding.

Stand: this ticket's own check at a82b755, 2026-12-02, with the branch binary installed and 1 060 846 files in
`debug/deps`: `clean: 280 s`, `suite build: 13 s`, suite run 719 s (1298 passed), against 6191 s and 7680 s of
STP-47; steps RED, GREEN and HEAD between 4 s and 20 s each. After it `debug/deps` held 11 643 entries (11 160 of them
`.o`), 1.6 GB in all. The second check, at 7defe76 after step 5, cleaned that folder in 1 s and ran the suite in 711 s (1299 passed). The check copy was in a case-sensitive
`TMPDIR` image. No screen promise.

Code review: round 1 by stapel-reviewer, the external reviewer (Opus) and stapel-drift on the whole ticket; the
three MEDIUM findings were one gap (no test pinned the clean before the cargo slot) and fix step 5 closed it; round 2
by stapel-reviewer and the external reviewer, with no HIGH finding and one MEDIUM (CR2-1, no-change).

Process notes: two builder reports name an edit made with a script instead of Edit (the first GREEN of step 1
and step 4); the orchestrator read both diffs.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 0 | 2 | 6 | 0 | defer 2, patch 6 |
| code-review | 1 | drift, external, reviewer | 0 | 3 | 11 | 0 | defer 1, no-change 9, patch 4 |
| code-review | 2 | external, reviewer | 0 | 1 | 5 | 0 | no-change 5, patch 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 7defe76 | 2026-12-03T06:02:31Z | cached 3 |
<!-- stapel:review:end -->

## Summary

Done: every cargo check now removes `<git common dir>/stapel/check-target` after it has the check lock and has
validated its cargo program, and before it waits for the cargo slot. A link or a file at the path is removed as
such; a folder that cannot be removed refuses the check with exit 2 before any cargo run; the check prints
`clean: <n> s` between `copy:` and `cargo slot:`. The stand: the first clean took 280 s for 1 060 846 files, and
the suite ran 719 s, against 6191 s and 7680 s in STP-47; the whole check took about 20 minutes.

For the person to decide (agent decisions, overrule if wanted):

- A check refused after its clean (the cargo slot, a failing `cargo --version`) prints no times and leaves the
  folder removed (SR1-1).
- CR2-1 (MEDIUM, no-change): the refusal at the cargo slot has no test of its own; the order test of step 5 and
  the failing `--version` case of `clean_time_line` cover it together.
- XR1-3: a file system mounted at the path loses its content before the refusal; the Review Focus says so, and
  no device check was added.
- XR1-6 (no-change): a kill during a long clean leaves the copy until the next check prunes it.

Deferred, outside the promise (proposals to widen it):

- SR1-7: a person who linked `check-target` to another disk loses the link at the first check.
- SR1-8: no criterion bounds the suite time or the cold build.
- CR1-5: the first clean holds the check lock for minutes; a kill leaves a half-empty folder.

Open: why a large target folder slows the start of each test binary is not known (Frame non-goal).
