# STP-77 — The tests under the new cargo and the Rust update

## Description

Source: `docs/PLAN.md`, phase 3b, item 3.2d, beside STP-75 (ledger 2026-12-22).

### Frame

**Problem.** 28 test files look for the grammar libraries in the folder of the test executable. Cargo 1.100 puts
the library of each package into a folder of its own, so about 260 tests fail with it, and Rust stays pinned
to 1.93.1. 26 of these files hold a copy of the same fake `cargo`, in three forms.

**Plan item:** 3.2d.

**Risk tags:** none. The product code of `stapel` does not change.

**Non-goals.** New warnings of the newer clippy or a new form of rustfmt; the behaviour of `stapel` or of
`stapel grammar build`; the update of a dependency; the panic of `rust-analyzer scip`; the follow-ups of plan
item 3.2e.

**Promise (closed list).**

1. One shared function of the tests finds the library of a grammar package, in the folder layout of cargo 1.93
   and in that of cargo 1.100. In the new layout it does not take a library that is newer than the running test, and of the others
   it takes the newest. With no library it fails with a message that names the package and the folder.
2. One shared fake `cargo` takes the place of the 26 copies. No test file looks for a library on its own.
3. `rust-toolchain.toml` names Rust 1.100.1. The full `stapel check` passes with it on this machine, with a
   case-sensitive temporary folder that is not a symlink, as before. The push workflow passes with it on GitHub
   on a trial branch before the close.

**Not promised.** Another layout of a later cargo; a target folder whose file times cannot be read or were
changed by hand or by a copy; the right Library when another variant of it (another lock file, other features)
was built after it and the test was linked again later (the remedy is to clean the target folder); a build with `--target` or with a separate build folder of cargo; the update of the `stable` toolchain of
a machine.

**Size.** About 100 new lines, about 700 removed lines of test helpers; 4 Plan steps. Route: full (more than 100
changed lines), auto.

<!-- stapel:places:begin -->
- places: 30 indexed, 0 unknown, 3 new, 3 not indexed
- new: crates/stapel-testkit/Cargo.toml
- new: crates/stapel-testkit/src/lib.rs
- place: crates/stapel-cli/Cargo.toml
- place: Cargo.lock
- place: rust-toolchain.toml
- new: crates/stapel-cli/tests/grammar_library.rs
- place: crates/stapel-cli/tests/cli.rs
- place: crates/stapel-cli/tests/pilot.rs
- place: crates/stapel-cli/tests/check_target_change.rs
- place: crates/stapel-cli/tests/e2e_cargo.rs
- place: crates/stapel-cli/tests/grammar_load.rs
- place: crates/stapel-cli/tests/impact_query.rs
- place: crates/stapel-cli/tests/import_graph.rs
- place: crates/stapel-cli/tests/index_query.rs
- place: crates/stapel-cli/tests/places.rs
- place: crates/stapel-cli/tests/plan_kinds.rs
- place: crates/stapel-cli/tests/precise.rs
- place: crates/stapel-cli/tests/pyramid_flags.rs
- place: crates/stapel-cli/tests/pyramid_guard.rs
- place: crates/stapel-cli/tests/pyramid_junit.rs
- place: crates/stapel-cli/tests/pyramid_propose.rs
- place: crates/stapel-cli/tests/pyramid_rules.rs
- place: crates/stapel-cli/tests/pyramid_set.rs
- place: crates/stapel-cli/tests/pyramid_target.rs
- place: crates/stapel-cli/tests/pyramid_time.rs
- place: crates/stapel-cli/tests/pyramid.rs
- place: crates/stapel-cli/tests/radius_unnamed.rs
- place: crates/stapel-cli/tests/reach_query.rs
- place: crates/stapel-cli/tests/refs_query.rs
- place: crates/stapel-cli/tests/review_radius.rs
- place: crates/stapel-cli/tests/spec_pack.rs
- place: crates/stapel-cli/tests/suites.rs
- place: crates/stapel-cli/tests/tests_query.rs
- place: crates/stapel-cli/tests/ts_graph.rs
- place: crates/stapel-cli/tests/ts_index.rs
- place: crates/stapel-cli/tests/ts_query.rs
- nothing depends on the places
<!-- stapel:places:end -->

### Decisions

- 2026-12-22, the person (STP-74): the tests get this ticket before the Rust update; until then Rust is 1.93.1.
- 2026-12-22, agent: the new version is 1.100.1, the stable version of today and the one of the trial of STP-74.
- 2026-12-22, agent: the shared functions are in a crate for tests, `stapel-testkit`, and not in
  `crates/stapel-cli/tests/common/mod.rs`: in a crate they have tests that fail first.
- 2026-12-22, agent: the copies of the fake `cargo` become one function, because each of them holds the lookup.
- 2026-12-22, agent: the person pushes the branch to `ci-trial` before the close, as in STP-74.

## Spec

Terms:

- **Library**: the file `libstapel_grammar_rust` or `libstapel_grammar_typescript` with the ending `.dylib` on
  macOS and `.so` on Linux.
- **Package**: the cargo package that makes a Library, `stapel-grammar-rust` or `stapel-grammar-typescript`.
- **Old layout**: the test executable is in a folder with the name `deps`, and each Library is beside it.
- **New layout**: the test executable is in `build/<package>/<hash>/out/`, and a Library is in
  `build/<Package>/<hash>/out/` of the same `build` folder, with another hash. One Package may have several hashes.
- **Fake cargo**: the function `fake_cargo_path` of the crate `stapel-testkit`; it writes a shell script with the
  name `cargo` into the folder it is given and returns a `PATH` with that folder first.
- **Lookup**: the function `library_for` of the crate `stapel-testkit`; it takes the path of a test executable and
  a Package.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN the test executable is in the Old layout THE Lookup returns the Library beside it and compares no times, also when a `build` folder with the New layout is in the same target folder. | `grammar_library::old_layout` |
| AC-2 | WHEN the test executable is in the New layout THE Lookup returns the Library of the asked Package from the folder of that Package, also when an old `deps` folder holds a Library of the same name; a hash folder with no Library is passed over. | `grammar_library::new_layout` |
| AC-3 | WHEN several hash folders of the Package hold a Library THE Lookup leaves out each one whose modification time is after that of the test executable, and returns the newest of the rest. | `grammar_library::newest_before_the_test` |
| AC-4 | IF no Library is left, or the executable is in neither layout, THEN THE Lookup returns an error that names the Package and the folder of the search. | `grammar_library::no_library` |
| AC-5 | THE workspace has the crate `stapel-testkit`; it is not published, and only `dev-dependencies` name it. | `cli::workspace_has_seven_members` |
| AC-6 | WHEN the script of the Fake cargo runs in a folder where the first `name = "..."` line of `Cargo.toml` names a Package THE script copies the Library of that Package under its own file name to `release/` in the folder after `--target-dir`, or in `target` without that option, and exits 0; IF the name is another one THEN it exits 1 and copies nothing. | `grammar_library::fake_cargo_copies_the_named_library` |
| AC-7 | THE test files of the workspace hold no lookup of their own: none contains `current_exe` or a function `fake_cargo_path`. | `grammar_library::one_lookup` |
| AC-8 | THE `rust-toolchain.toml` in the top folder of this repository names one exact Rust version, 1.100.1 or later, and the component `rust-analyzer`. | `pilot::toolchain_is_pinned` |

## Test plan

Test files: `crates/stapel-cli/tests/grammar_library.rs` (new), `crates/stapel-cli/tests/cli.rs` and
`crates/stapel-cli/tests/pilot.rs`. Light tests through `stapel cargo` with `-j 4` and `--test-threads=4`: these
three targets; in step 3 also every test file that the step changes; before each GREEN also `ticket_drift` (the
ticket lint) and `fixtures` (the private-data test). `cli::workspace_has_seven_members` keeps its name, because
closed tickets name it; it still counts the seven crates of the product and now also asks for the crate for tests.

| Category | Cases | Tests |
|---|---|---|
| Old layout | a Library beside the executable; a newer one in `build/` that is not taken | `grammar_library::old_layout` |
| New layout | both Packages; an old `deps` folder; a hash folder with only a fingerprint | `grammar_library::new_layout` |
| Several builds | older, newest before the test, newer than the test; the same time as the test is taken | `grammar_library::newest_before_the_test` |
| No library | none in the Old layout; none in the New layout; only a newer one; an executable in another folder | `grammar_library::no_library` |
| Real build | the fake `cargo` with each real Package; no `--target-dir`; another name | `grammar_library::fake_cargo_copies_the_named_library` |
| One lookup | every `.rs` file under `crates/*/tests/`; the searched words are built in the test, so it does not find itself | `grammar_library::one_lookup` |
| Workspace | the members; no crate has `stapel-testkit` in `dependencies` or `build-dependencies` | `cli::workspace_has_seven_members` |
| Rust version | three numbers, at least 1.100.1; the component | `pilot::toolchain_is_pinned` |

The run on GitHub (promise item 3) has no test here: the Review section records the trial branch, its commit and
the result. The same is done for the run of `stapel check`.

### Kinds

| Level | Technique | Tests |
|---|---|---|
| library-api | example | `grammar_library::old_layout`, `grammar_library::new_layout`, `grammar_library::newest_before_the_test`, `grammar_library::no_library`, `grammar_library::fake_cargo_copies_the_named_library`, `grammar_library::one_lookup` |
| system | example | `cli::workspace_has_seven_members`, `pilot::toolchain_is_pinned` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| path of the executable | path | — | error of AC-4 | another folder: error of AC-4 | — | `grammar_library::no_library` |
| Package | name | two names | error of AC-4 | another name: error of AC-4 | exact | `grammar_library::no_library` |
| modification times | time of the file system | none / not bounded | error of AC-4 | not readable: not promised | that of the file system; equal to the test is taken | `grammar_library::newest_before_the_test` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| cargo | layout of 1.93 and of 1.100 | both | `grammar_library::old_layout`, `grammar_library::new_layout` |
| cargo | several builds of one package in one target folder (other features, another lock file) | the newest that is not newer than the test | `grammar_library::newest_before_the_test` |
| cargo | custom targets, wrappers, `.cargo/config.toml`, `CARGO_*`, offline | the tests read only the folder of their own executable | not promised |
| os | macOS and Linux endings of a Library | both by `cfg!` | `grammar_library::fake_cargo_copies_the_named_library` on each machine |
| cargo | another variant built between the Library of the test and a new link of the test | the wrong variant may be taken | not promised |
| os | case-insensitive file systems, symlinks in the temporary folder | 17 old tests fail there with both versions (F-2); the check runs in a case-sensitive folder | not promised |
| os | clock skew, files copied with new times | the times are those of one build on one machine | not promised |
| git | all dimensions | the tests of this ticket read no git state | not promised |
| claude-code | all dimensions | not read or run | not promised |

**Review Focus:** a test that needs the Rust Library also for another manifest name, because nine copies ignore the
name (step 3 runs every changed file); a test that passes with a missing Library
(`grammar_library::no_library`); a Library of an earlier lock file (`grammar_library::newest_before_the_test`);
a test that reads the text output of cargo (the full check with 1.100.1).

**Author self-check.** Done on 2026-12-22, again after spec review round 1: each promise item maps to criteria (1: AC-1 to AC-5; 2: AC-6, AC-7;
3: AC-8 and the records in Review).

## Design

### Facts

- F-1: measured with 1.100.1: the test is in `debug/build/stapel-cli/<hash>/out/`, the Library in
  `debug/build/stapel-grammar-rust/<hash>/out/`. The target folder had five hash folders for each Package after
  two test builds and one clippy run.
- F-2: measured on 2026-12-22: with the Libraries linked beside the tests, the whole suite with 1.100.1 has 17
  failing tests of 10 files. The same 17 tests fail with 1.93.1 under the same temporary folder, which is a
  symlink and ignores the case of names. So 1.100.1 breaks nothing but the lookup on this machine.
- F-3: cargo builds a Library before it links a test that depends on it, so the Library of a test is never newer
  than the test.
- F-4: `index_query::refuses_a_changed_library` takes any other library beside the test as a wrong one.
- F-5: `stapel grammar build` runs cargo in a build folder with the manifest of one Package, never with the
  `Cargo.toml` of a test repository. The fake `cargo` has three forms: nine files always copy the Rust Library, seventeen choose it by the
  name in `Cargo.toml`.

### Shape

- `crates/stapel-testkit` (`publish = false`; depends on both Packages, so cargo always builds them):
  `library_for(exe, package) -> Result<PathBuf, String>`; `grammar_library(package) -> PathBuf`, which calls it with
  the running executable and panics with its error; `fake_cargo_path(bin) -> String`, which writes the script and
  returns the `PATH` that has it first.
- `crates/stapel-cli/Cargo.toml` gets it as a dev-dependency.
- The 28 test files call `stapel_testkit::fake_cargo_path` and `stapel_testkit::grammar_library`; their assertions do
  not change. `refuses_a_changed_library` takes the TypeScript Library as the wrong one.
- `rust-toolchain.toml`: the channel.

Rejected: the fingerprint files of cargo, which name the exact build but are a private format; the messages of a
nested `cargo build`, because nested builds crashed the machine (STP-4); a copy of the Libraries by a build script.

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `grammar_library::old_layout` |
| AC-2 | `grammar_library::new_layout` |
| AC-3 | `grammar_library::newest_before_the_test` |
| AC-4 | `grammar_library::no_library` |
| AC-5 | `cli::workspace_has_seven_members` |
| AC-6 | `grammar_library::fake_cargo_copies_the_named_library` |
| AC-7 | `grammar_library::one_lookup` |
| AC-8 | `pilot::toolchain_is_pinned` |

## Plan

Route: full, auto. Each step names its files by path.

1. The Lookup (AC-1, AC-2, AC-3, AC-4, AC-5; tests `grammar_library::old_layout`, `grammar_library::new_layout`,
   `grammar_library::newest_before_the_test`, `grammar_library::no_library`, `cli::workspace_has_seven_members`): RED in
   `crates/stapel-cli/tests/grammar_library.rs` and `crates/stapel-cli/tests/cli.rs`; GREEN in
   `crates/stapel-testkit/Cargo.toml`, `crates/stapel-testkit/src/lib.rs`, `crates/stapel-cli/Cargo.toml` and
   `Cargo.lock`.
2. The fake `cargo` (AC-6; test `grammar_library::fake_cargo_copies_the_named_library`): RED in
   `crates/stapel-cli/tests/grammar_library.rs`; GREEN in `crates/stapel-testkit/src/lib.rs`.
3. The test files (AC-7; test `grammar_library::one_lookup`): RED in
   `crates/stapel-cli/tests/grammar_library.rs`; GREEN in the 28 files under `crates/stapel-cli/tests/` that the
   failing test lists. This GREEN changes helpers of tests and no assertion.
4. The Rust version (AC-8; test `pilot::toolchain_is_pinned`): RED in `crates/stapel-cli/tests/pilot.rs`; GREEN in
   `rust-toolchain.toml`.

After step 4 the full `stapel check` runs with the new version, and the person pushes the branch `ci-trial`. Each
fault that a run shows becomes a fix step.

## Review

Runs with Rust 1.100.1, both on commit 52d29606:

| Where | Run | Result |
|---|---|---|
| this machine, a case-sensitive temporary folder | `stapel check STP-77` | pass: 4 steps, 1741 tests; the suite took 999 s |
| GitHub, branch `ci-trial` | https://github.com/kyyyyf/stapel/actions/runs/51129373432 | green: every test, e2e included; 10 minutes (13.5 minutes with 1.93.1) |

Code review round 1: `stapel-reviewer`. It read the crate, its tests and a part of the 28 changed files. The
orchestrator read every added line and every removed assertion of step 3: only the copies of the lookup went
away, and the number of tests is the same before and after (1984 `#[test]` marks).

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 0 | 2 | 5 | 1 | defer 1, no-change 3, patch 4 |
| code-review | 1 | reviewer | 0 | 0 | 3 | 1 | no-change 4 |
| dependency | STP-75:7d92132e:c0f932f6 | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-76:5303397d:c0f932f6 | depends | 0 | 0 | 1 | 0 | no-change 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 52d2960 | 2026-12-22T18:12:55Z | pass 4 |
<!-- stapel:review:end -->

## Summary

This repository is on Rust 1.100.1. The new crate for tests `stapel-testkit` finds the grammar libraries in the
folder layout of the old and of the new cargo, and holds the one fake `cargo` that took the place of 26 copies.
The full check and the run on GitHub pass with the new version. The product code of `stapel` did not change.

Decisions of the agent: the version 1.100.1; a crate of its own for the shared functions; one fake `cargo`. Step 3
removed about 1500 lines of copies, twice the estimate of the Frame.

For the person:

- The plan asks that the lookup never takes a library of an older build. It takes the newest one that is not newer
  than the test. It can be wrong when another variant was built in between, for example with another lock file; the
  remedy is to clean the target folder. The exact answer is only in private files of cargo.
- SR1-8, outside the promise: the test of the version accepts 1.100.1 or later, so the next update changes only
  `rust-toolchain.toml`.
- The clippy of 1.100.1 gives about 100 new warnings. No check of this repository runs clippy.
- An open ticket gets the new version when it merges main; its next build is then a full one.

Measures: spec review found 2 MEDIUM findings and one false HIGH; code review found no fault of the code. Wall
time of the build and the checks: about one hour.
