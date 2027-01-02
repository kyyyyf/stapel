# Report STP-91

## Decisions

- 2027-01-02: Decision (agent): the variables are dropped once, when a test program starts, and not at each start of git. About 110 places in 45 files start git directly, and scripts, hooks and `stapel` start it too; one drop covers them all and no place can be missed.
- 2027-01-02: Decision (agent): every variable whose name starts with `GIT_` is dropped, not only the four of STP-90. The author, the date or the configuration of a hook also changes the result of a fixture.
- 2027-01-02: Decision (agent): no new external package. The drop is a start-up function of the object file, about 15 lines; a trial on macOS worked with and without optimization (Design, F-3).
- 2027-01-02: Assumption (agent): the start-up function works on Linux in the same way through `.init_array`; the CI run on `ubuntu-latest` after the merge shows it, because the tests of AC-1 and AC-2 run there.
- 2027-01-02: Decision (agent): `stapel-core` gets `stapel-testkit` as a dev-dependency, because three of its test files start git.
- 2027-01-02: Decision (agent): the drop stands in the test program and not in each helper, which the text of item 5.15f names. So it also protects the direct calls of git and the files without the shared helpers. The purpose of the item is the same; the `stapel ok` of this Contract confirms it.
- 2027-01-02: Decision (agent): after code review round 1 the scan looks for the word `Command` in any form, and a new test reads each module `common` (AC-8). Both stay inside item 3 of the promise.

## Spec changes

```diff
- - **Starting test file**: a file `crates/*/tests/*.rs` whose text holds `process::Command`, `assert_cmd`, `cargo_bin` or `git::`.
- - **Drop line**: a line that is exactly `mod common;` (the module holds the macro) or exactly `stapel_testkit::drop_git_variables!();`, with no attribute such as `#[cfg(...)]` on the line before it.
+ - **Starting test file**: a file `crates/*/tests/*.rs` whose text holds `Command`, `assert_cmd`, `cargo_bin` or `git::`.
+ - **Drop line**: the item `mod common;` or the item `stapel_testkit::drop_git_variables!();` in the code of a file as `helper_text` of `crates/stapel-core/src/rust_tests.rs` gives it: without comments and without test functions. Right before the item stands nothing, a `;`, a `}` or an inner attribute `#![...]`. So an item under `#[...]` or as the first one in a block does not count.
+ | AC-8 | IF a module `common` (`crates/*/tests/common/mod.rs` or `crates/*/tests/common.rs`) has no Drop line with the macro THEN a test fails and names the file. | `test_git_variables::common_modules_have_the_drop` |
- - **Promised:** item 1 by AC-1; item 2 by AC-2; item 3 by AC-3; item 4 by AC-1 and AC-2 (X1-4, R1-1), AC-4 (X2-1, R2-1), AC-5 (X2-2, its part b), AC-6 (R2-2), AC-7 (D2-1), and by two repairs with no
+ - **Promised:** item 1 by AC-1; item 2 by AC-2; item 3 by AC-3 and AC-8; item 4 by AC-1 and AC-2 (X1-4, R1-1), AC-4 (X2-1, R2-1), AC-5 (X2-2, its part b), AC-6 (R2-2), AC-7 (D2-1), and by two repairs with no
```

## Deferred findings

- SR1-1 MEDIUM outside: Plan item 5.15f in docs/PLAN.md (line 215) says 'the shared helpers ... The helpers drop them, and a test shows it. ... No code of the program changes.' Promise items 1 and 3 go wider. Item 1 is a start-up drop for every integration test binary, and that includes `crates/stapel-cli/tests/cli.rs`, `crates/stapel-cli/tests/grammar_library.rs` and three `stapel-core` test files that have no shared helper. Item 3 is a new guard test for future files. It also adds a dev-dependency to `stapel-core`. The Decisions log records the mechanism as an agent decision, but no dated decision from the person widens item 5.15f.
- R2-1 LOW inside: `has_macro_line` of `common_modules_have_the_drop` rejects an inner attribute before the macro item, but the Term Drop line, which AC-8 uses, allows one. Case: a new `crates/stapel-core/tests/common/mod.rs` that is `#![allow(dead_code)]` followed directly by `stapel_testkit::drop_git_variables!();` has a Drop line and runs the drop, yet the AC-8 test fails. The failure is on the safe side. Today's module passes because `use` lines stand between.
- R2-3 LOW inside: Some conditions of the scan have no sample, so no test fails if they break. (a) The three samples of `has_macro_line` stay right if its preceding-token condition is removed, and then `#[cfg(any())] stapel_testkit::drop_git_variables!();` in a `common` module would pass AC-8. (b) No sample holds only `assert_cmd` or only `cargo_bin`. (c) No sample has `}` right before the item.
