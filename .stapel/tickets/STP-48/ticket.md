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
- 2026-12-02: Assumption: the cold build costs each check some minutes; the stand measures it.

## Spec

TODO

## Design

TODO

## Proof

TODO

## Plan

TODO

## Review

TODO

## Summary

TODO
