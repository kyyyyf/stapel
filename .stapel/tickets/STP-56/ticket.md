# STP-56 — Rust test parse fixes and stale pyramid docs

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2d; the decision of the STP-54 Frame (2026-12-04): the eight
deferred LOW findings of STP-51 on the Rust test parse (CR2-2, CR2-3, CR2-4, XR1-6, SR1-11, XR1-7, XR2-2,
XR2-4) and DRM-1 of STP-52.

### Frame

**Problem.** `stapel pyramid` misreads some Rust tests: a byte char `b'"'` may count as a string, `->`
inside a turbofish ends it, a `mod` inside `proptest!` is not entered, and `#[tokio::test]` gives no test.
The term place of STP-51 and the docs of `rust_tests.rs` and `compiled_tests` do not say what the code
does, and some behaviours have no test.

**Plan item:** 5.2d.

**Risk tags:** none.

**Non-goals.** Custom cargo targets (`[[test]] path`, `autotests = false`, `harness = false`), `rstest`
and `test-case` (SR1-11, still deferred); the tests that `stapel check` reads as step tests (STP-4
`test_functions`, `helper_text`, `with_tests_from`), which stay as they are; the text of the closed
STP-51 ticket; new report lines.

**Promise (closed list).** For `stapel pyramid` under cargo:

1. Strings (CR2-2): a byte char `b'"'` or `b'\''` in a test body is no string for `string_contains`.
2. Turbofish (CR2-3): a `->` inside a turbofish does not close it, so `golden::<fn() -> u8>(…)` is a call
   of `golden`.
3. Modules in `proptest!` (CR2-4): a test in an inline `mod` inside `proptest! { … }` is a test, named with
   its module path.
4. Attributes (SR1-11 in part): a function whose attribute is a path of two or more words joined by `::`
   whose last word is `test`, with or without arguments (`#[tokio::test]`, `#[tokio::test(flavor =
   "multi_thread")]`, `#[async_std::test]`), is a test.
5. Place (XR1-6): the term place `src` means a file of the module tree of a library or binary crate root,
   in any folder; a `#[path]` file outside `src/` that such a root compiles is `src`. The code stays.
6. Tests of present behaviour (XR1-7, XR2-2): `binary_mention = false`, the byte order of the paths of
   two test roots that compile one file, `test_details` cases, an unknown technique rule name, and the
   plural warning `2 files skipped by the index; their tests are not counted`.
7. Docs (XR2-4, DRM-1): the module doc of `rust_tests.rs` and the doc of `compiled_tests` say what the
   code does; only the `rust` grammar library refuses the count.

Not promised: attributes with one word other than `test`; a `->` outside a turbofish in a call's generic
arguments; macros other than `proptest!` that hold a `mod`; the counts of this repository.

**Prior art.** STP-51 (`stapel pyramid`, `stapel_core::rust_tests::test_details`, `compiled_tests`), STP-52 (the
grammar library refusal), STP-54 (rule file refusals, marks).

**Size.** About 40 source and 300 test lines; 5 Plan steps. Route: light, auto.

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-04: Decision (scope, the human, at the STP-54 Frame): the eight deferred Rust LOWs of STP-51 and
  DRM-1 of STP-52 form this ticket.
- 2026-12-06: Decision (XR1-6, the human, recommended): the definition changes, not the code: a file of
  the module tree of a library or binary crate root has the place `src` in any folder. Rejected: a file
  outside `src/` gets the place `tests` or no place.
- 2026-12-06: Decision (SR1-11, the human, recommended): attributes `#[<path>::test]` give a test;
  `[[test]] path`, `autotests = false`, `harness = false` and `rstest` stay not promised. Rejected:
  attributes and `[[test]]` targets; nothing.
- 2026-12-06: Decision (DRM-1, the human, recommended): the doc of `compiled_tests` is corrected and this
  ticket's External states table records that only the `rust` library refuses; the closed STP-51 ticket is
  not edited. Rejected: editing STP-51.
- 2026-12-06: Decision (agent): the new attributes count only for `stapel pyramid`; the step tests of
  `stapel check` keep plain `#[test]`, so the check of earlier tickets does not change.

## Spec

Terms are those of STP-51, STP-53 and STP-54 (test, place, level, technique, rule file, mark), with two
changes:

- **Test** (promise item 4): a function of a compiled file with the outer attribute `#[test]` or an
  attribute whose path is two or more words joined by `::` with the last word `test`, with or without
  arguments in parentheses; at the top level, in an inline module at any depth, or inside `proptest! { … }`
  and the inline modules in it (item 3).
- **Place `src`** (item 5): the file is in the module tree of a library or binary crate root, in any
  folder; else **place `tests`**: the file is in the module tree of a test root.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN the body of a test holds the byte chars `b'"'` and `b'\''` and the char `'"'` and no string literal THE `stapel_core::rust_tests::test_details` gives the test no string. | `rust_tests::byte_chars_are_no_strings` |
| AC-2 | WHEN the body of a test calls `golden::<fn() -> u8>(x)` and `other::<Vec<u8>>(y)` THE `stapel_core::rust_tests::test_details` gives the calls `golden` and `other`. | `rust_tests::arrow_in_turbofish` |
| AC-3 | WHEN `proptest! { … }` holds `mod m { #[test] fn p(x in 0..3u8) {} }` and a `#[test] fn q` beside it THE `stapel_core::rust_tests::test_details` gives the tests `m::p` and `q`, both with the macro `proptest`. | `rust_tests::modules_in_proptest` |
| AC-4 | WHEN functions carry `#[tokio::test]`, `#[tokio::test(flavor = "multi_thread")]`, `#[async_std::test]`, `#[tokio::main]`, `#[test_case(1)]` and `#[my_test]` THE `stapel_core::rust_tests::test_details` gives tests for the first three only, `stapel_core::rust_tests::test_functions` gives none of them, and `stapel pyramid --list` lists the `#[tokio::test]` function of `src/lib.rs` as a `unit` test. | `rust_tests::path_test_attributes`, `pyramid::tests_found` |
| AC-5 | WHEN `src/lib.rs` declares `#[path = "../extra/x.rs"] mod x;` and `extra/x.rs` holds a `#[test]` function THE `stapel pyramid --list` prints that test at the level `unit`. | `pyramid::path_module_outside_src` |
| AC-6 | WHEN the rule file has a level rule `binary_mention = false` before the rule `library-api` THE `stapel pyramid` gives that level to the tests of a test root with no binary mention and not to those of a test root with one. | `pyramid::binary_mention_false` |
| AC-7 | WHEN one module file is compiled by `tests/B.rs`, which mentions a binary of the package, and by `tests/a.rs`, which does not THE `stapel pyramid --list` prints its test once at the level `system`, since `tests/B.rs` comes first in byte order. | `pyramid::shared_module_byte_order` |
| AC-8 | WHEN two Rust files are over 1 MiB THE `stapel pyramid` prints the skip warning of STP-51 AC-3 in its plural form, with the count 2 and the word their. | `pyramid::plural_skip_warning` |
| AC-9 | WHEN a test inside `proptest! { … }` has a doc comment line, a mark line above it, two attributes, a call in its signature and calls and strings in its body THE `stapel_core::rust_tests::test_details` gives the line of its `fn`, the macro `proptest`, the calls and strings of the body only, the mark and the line of the mark. | `rust_tests::details_of_a_test` |

## Test plan

Unit tests of `stapel_core::rust_tests` in `crates/stapel-core/tests/rust_tests.rs` (AC-1 to AC-4, AC-9)
and integration tests in `crates/stapel-cli/tests/pyramid.rs` on the fixtures of STP-51 (AC-4 to AC-8).
The unknown technique rule name of XR1-7 is already tested by `pyramid::rule_file_refusals` (STP-54 AC-2).
Light tests: the test targets `rust_tests` of `stapel-core` and `pyramid` of `stapel-cli` through `stapel
cargo` with `-j 4` and `--test-threads=4`; before each GREEN also `ticket_drift` (the ticket lint) and
`fixtures` (the private-data test) of `stapel-cli`.

| Name | Cases | Test |
|---|---|---|
| Byte chars | `b'"'`, `b'\''`, `'"'` in a body with no string; then `"x"` added: one string | `rust_tests::byte_chars_are_no_strings` |
| Turbofish arrow | `golden::<fn() -> u8>(x)`, `other::<Vec<u8>>(y)`, `not::<u8>` with no call | `rust_tests::arrow_in_turbofish` |
| Modules in proptest | `mod m` inside `proptest!`, a test beside it; the names and macros | `rust_tests::modules_in_proptest` |
| Path attributes | the six attributes of AC-4; `test_functions` of the same text | `rust_tests::path_test_attributes` |
| Tests found | the STP-51 case `#[tokio::test] async fn t` now listed as `unit` | `pyramid::tests_found` |
| `#[path]` outside `src/` | `src/lib.rs` with `#[path = "../extra/x.rs"] mod x;` | `pyramid::path_module_outside_src` |
| `binary_mention = false` | a rule file with a level `component` for `place = "tests"`, `binary_mention = false`; one test root with a mention, one without | `pyramid::binary_mention_false` |
| Byte order | `tests/B.rs` with a mention and `tests/a.rs` without, both `mod common;` | `pyramid::shared_module_byte_order` |
| Plural warning | two files of 1,048,577 bytes | `pyramid::plural_skip_warning` |
| Details | one test with all facts of AC-9 | `rust_tests::details_of_a_test` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| test attribute | Rust attribute | `#[test]` / a path with arguments | `#[]`: no test | one word other than `test`, a last word other than `test`: no test | the path words only, white space ignored | `rust_tests::path_test_attributes` |
| char and byte char literals | Rust literal | `'"'` / `b'\''` | — | an unclosed literal: read to the next quote | the literal as written | `rust_tests::byte_chars_are_no_strings` |
| turbofish | Rust generic arguments | `::<u8>` / nested with `->` | `::<>` | unbalanced angles: no call | `->` is no closing angle | `rust_tests::arrow_in_turbofish` |
| `binary_mention` of a rule | boolean | `false` / `true` | absent: no condition | a string: refused (STP-54) | — | `pyramid::binary_mention_false` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| grammar library | `rust` missing under cargo | refused, exit 2, as `stapel q` (DRM-1: only this library refuses) | `pyramid::no_grammar_library` |
| grammar library | `typescript` missing under cargo | no refusal, the count goes on | `pyramid::typescript_library_missing` |
| index | Rust files over 1 MiB | skipped, one warning with their count | `pyramid::tests_found`, `pyramid::plural_skip_warning` |
| cargo | a `#[path]` module file outside `src/` of a library crate root | handled: place `src` | `pyramid::path_module_outside_src` |
| cargo | custom targets (`[[test]] path`, `autotests = false`, `harness = false`) | not promised (SR1-11) | — |
| cargo | tests that `rstest`, `test-case` or another macro makes; doc tests, benches, examples | not promised | — |

**Review Focus:** an attribute `#[cfg_attr(test, tokio::test)]` (no test; the reviewer reads the scan);
a `->` in the turbofish of a method call `x.golden::<fn() -> u8>()` (`rust_tests::arrow_in_turbofish`); a
`mod` inside `proptest!` with a `#[path]` attribute (not entered as a file; not promised).

**Author self-check.** Done on 2026-12-06: promise item 1: AC-1; 2: AC-2; 3: AC-3; 4: AC-4; 5: AC-5;
6: AC-6, AC-7, AC-8, AC-9; 7: no behaviour, read by the reviewer (Plan step 3).

## Design

### Facts

- F-1: `crates/stapel-core/src/rust_tests.rs` `scan` finds tests for `test_functions`, `helper_text`,
  `with_tests_from` (`modules = false`) and for `test_details` (`modules = true`); it enters an inline
  `mod` only with `top`, which is false inside `proptest!`.
- F-2: `close_angle` counts every `>` token, so the `>` of `->` closes a turbofish early.
- F-3: the lexer reads `b'"'` as the word `b` and the char literal `'"'`, which `test_details` already
  keeps out of the strings; AC-1 is a coverage test.
- F-4: `crates/stapel-cli/src/index.rs` `compiled_tests` gives `src` to every file of a library or binary
  module tree; its doc still says that any grammar library refuses.

### Shape

- `crates/stapel-core/src/rust_tests.rs`: with `modules` the attribute check of `scan` also takes a path
  ending in `test`; the `mod` branch also holds inside `proptest!`; `close_angle` skips a `>` right after
  `-`; the module doc says what a test is and what each function reads.
- `crates/stapel-cli/src/index.rs`: the doc of `compiled_tests` names only the `rust` library and the term
  place `src`.

### Decisions (as built)

- 2026-12-06, agent (step 2): a Rust keyword before `(` is no call (`KEYWORDS` of `rust_tests.rs`: `fn`,
  `if`, `while`, `match`, `return`, `in`, `for`, `let`, `as`, `mut`, `ref`, `move`, `impl`, `dyn`,
  `where`, `else`), since the RED of AC-2 showed `fn` of `fn() -> u8` as a call. The `>` of `->` closes no
  angle only when `-` stands right before it.
- 2026-12-06, agent (step 2): inside `proptest!` the scan for the pyramid also enters a nested
  `proptest!`; the step tests of `stapel check` stay as they were.
- 2026-12-06, agent (steps 1 and 4): the coverage commits carry a `history:` line, since they add tests to
  the test files of steps 2 and 3.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `rust_tests::byte_chars_are_no_strings` |
| AC-2 | `rust_tests::arrow_in_turbofish` |
| AC-3 | `rust_tests::modules_in_proptest` |
| AC-4 | `rust_tests::path_test_attributes`, `pyramid::tests_found` |
| AC-5 | `pyramid::path_module_outside_src` |
| AC-6 | `pyramid::binary_mention_false` |
| AC-7 | `pyramid::shared_module_byte_order` |
| AC-8 | `pyramid::plural_skip_warning` |
| AC-9 | `rust_tests::details_of_a_test` |

## Plan

Route: light (about 40 source lines, no risk tags), auto.

1. Coverage of the parse (AC-1, AC-9; tests `rust_tests::byte_chars_are_no_strings`,
   `rust_tests::details_of_a_test`): one coverage commit, since the code already does it.
2. Turbofish and proptest modules (AC-2, AC-3; tests `rust_tests::arrow_in_turbofish`,
   `rust_tests::modules_in_proptest`): the RED adds the tests; the GREEN changes `close_angle` and the
   `mod` branch of `scan`.
3. Path attributes (AC-4; tests `rust_tests::path_test_attributes`, `pyramid::tests_found`): the RED adds
   the test and changes the STP-51 case of `pyramid::tests_found`; the GREEN takes the attributes with
   `modules` and corrects the docs of `rust_tests.rs` and `compiled_tests` (promise item 7).
4. Coverage of the pyramid (AC-5 to AC-8; tests `pyramid::path_module_outside_src`,
   `pyramid::binary_mention_false`, `pyramid::shared_module_byte_order`, `pyramid::plural_skip_warning`):
   one coverage commit.

## Review

Route light: the ticket lint and one `stapel-reviewer` (Sonnet), code review round 1 on the copy at
24c61a6; no spec review, drift review or external reviewer, since the ticket has no risk tags. Two
dependency rounds against STP-55 (before the build and after its change) found no dependency.

- Round 1: no HIGH or MEDIUM finding; the claims check of AC-1 to AC-9 and of the docs held; the deletion
  check found nothing removed or weakened. Four LOW findings, all deferred: CR1-1 (only `fn` of `KEYWORDS`
  is tested), CR1-2 (no test of a nested `proptest!`), CR1-3 (`#[::tokio::test]` with a leading `::` gives
  no test), CR1-4 (no test of the spaced `- >` and of unbalanced angles).
- No second round, since round 1 left no finding with the fate patch.
- Check: `stapel check STP-56` at the level `head` passed at f393f4c (1412 tests, suite 790 s); steps 2
  and 3 failed at RED and pass at GREEN and HEAD; steps 1 and 4 are coverage commits with `history:` lines.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| code-review | 1 | reviewer | 0 | 0 | 4 | 0 | defer 4 |
| dependency | STP-55:a18984d6:328b9add | depends | 0 | 0 | 1 | 0 | no-change 1 |
| dependency | STP-55:d6bf91fe:328b9add | depends | 0 | 0 | 1 | 0 | no-change 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | f393f4c | 2026-12-06T20:15:16Z | pass 2 |
<!-- stapel:review:end -->

## Summary

`stapel pyramid` now reads the Rust tests that STP-51 missed: a `->` inside a turbofish no longer ends
it, a Rust keyword before `(` is no call, an inline `mod` inside `proptest!` is entered, and an attribute
path that ends in `test` (`#[tokio::test]`, `#[async_std::test]`) gives a test; the step tests of `stapel
check` are unchanged. The term place `src` and the docs of `rust_tests.rs` and `compiled_tests` now say
what the code does (XR1-6, XR2-4, DRM-1), and the behaviours of XR1-7 and XR2-2 have tests.

- Built: 4 Plan steps on the light route (2 RED/GREEN pairs, 2 coverage commits with `history:` lines).
- Checks: `stapel check STP-56` at the level `head` passed at f393f4c (1412 tests, suite 790 s).
- Reviews: one `stapel-reviewer`, round 1: 0 HIGH, 0 MEDIUM, 4 LOW.
- Deferred, for the person to decide here or in a later ticket: CR1-1 (tests of the other keywords of
  `KEYWORDS`), CR1-2 (a nested `proptest!`), CR1-3 (`#[::tokio::test]` with a leading `::`), CR1-4 (the
  spaced `- >` and unbalanced angles); SR1-11 keeps custom cargo targets and `rstest` not promised.
- Agent decisions to overrule if wrong: keywords are no calls; the pyramid scan also enters a nested
  `proptest!`; the new attributes count only for `stapel pyramid`.
- The Frame says 5 Plan steps; the Plan has 4.
