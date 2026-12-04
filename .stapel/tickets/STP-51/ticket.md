# STP-51 — Kinds and counts of tests for cargo

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2d (ledger 2026-11-26, 2026-11-28 and 2026-12-03); ticket 1 of
`.stapel/features/test-pyramid.md`, requirements R1 (the cargo part), R2 (the cargo rule set), R4 and R5
(the counts part).

### Frame

**Problem.** No command says which kinds of tests a project has. The suite of this repository is almost
only system tests through the `stapel` binary (about 1373 tests under `crates/stapel-cli/tests/`, 72 under
`crates/stapel-core/tests/`, 6 in `src/`), and nobody sees this number without counting by hand. Plan item
5.2d needs a kind for each test first: the target, the guard, the lint and the suites of its later tickets
all count kinds.

**Plan item:** 5.2d.

**Risk tags:** `interface` (a new command `stapel pyramid` and its output lines), `data` (a new rule file
that `stapel init` installs under `.stapel/config/`).

**Non-goals.** The run time of a kind (ticket 2 of 5.2d); junit, TypeScript, project rules in
`stapel.toml` and marks in a test (ticket 3); a target, a baseline or a guard (ticket 4); the Test plan of a
ticket (ticket 5); suites and CI runs (ticket 6); tests that a macro other than `proptest!` makes
(`rstest`, `test-case`); doc tests, benches and examples; a `--json` output.

**Promise (closed list).**

1. Tests found: `stapel pyramid` reads the files of the index (STP-44: tracked files and untracked files
   that git does not ignore) with no cargo run. A test is a function with the attribute `#[test]` in a
   compiled file (the module tree of a library or binary crate root or of a test root), at the top level
   or inside an inline module at any depth, also inside a `proptest! { … }` block; a file that several
   crate roots or test roots compile gives its tests once. A file the index skips holds no test, and the
   report prints a warning with the count of such files.
2. Rules as data: the kinds come from the rule file `.stapel/config/test-kinds/cargo.toml`, which
   `stapel init` installs from the binary like `coverage-taxonomy.yml`; the rules apply in file order and
   the first that holds gives the kind; a changed rule in that file gives another kind with no code
   change. A missing or invalid rule file is refused with an exit code and a message that names the file.
3. Levels of the shipped cargo rules: a test in a file under a package's `src/` is `unit`; a test of a
   test root is `system` when a file of its module tree or its reach holds a binary mention of a binary of
   the package of the test root (as STP-50 `is_system_test` reads mentions); every other test of a test
   root is `library-api`. The shipped rules give no test the levels `component` and `e2e`.
4. Techniques of the shipped cargo rules, in this order: a test inside `proptest!` is `property-based`; a
   test whose text calls a function whose name starts with `golden`, or holds a string literal with
   `golden/`, is `golden`; every other test is `example`.
5. No kind: a test that no level rule matches has no level and is named; the counts of the levels are
   over the tests with a level, and the tests with no level are counted apart.
6. The report: `stapel pyramid` prints one line per level and per technique with its count, every level
   and technique of the rule file included with 0, then the count and the names of the tests with no
   level; `stapel pyramid --list` first prints one line per test with its level and its technique, in the
   byte order of paths and then line order.

Not promised: a kind per test where the rule gives it per file (all tests of a system test root are
system tests); the tests of a file that the index skips (over 1 MiB, STP-44); a `src/` file that a test root also compiles through `#[path]`;
paths with white space in the output; the counts of this repository as a test.

**Prior art.** STP-49 and STP-50 (`Built::is_system_test`, the binary mentions of a test root), STP-4
(`rust_tests::test_functions`), `stapel init` and `.stapel/config/coverage-taxonomy.yml` (an installed
data file checked by `init_process`); the test pyramid of Cohn and the test sizes of Google (small, medium,
large) as names of levels; `cargo nextest list` and `cargo test -- --list`, which need a build.

**Size.** About 400 source and 500 test lines; 8 Plan steps (step 3 split for its brief size). Route: full, auto (risk tags).

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-03: Decision (order, the human): plan item 5.2d is taken now as STP-51, before ticket 4 of plan
  item 5.2 (the TypeScript adapter), which may run in parallel (ledger 2026-12-03).
- 2026-12-03: Decision (finding tests, the human, recommended): the report parses the tracked files and
  runs no cargo. Rejected: `cargo test -- --list`, which needs a build under a cargo slot on every run.
- 2026-12-03: Decision (command, the human): the command is `stapel pyramid`. Rejected (recommended):
  `stapel kinds`; `stapel q kinds`.
- 2026-12-03: Decision (rule data, the human, recommended): the cargo rules are a file in the assets that
  `stapel init` installs as `.stapel/config/test-kinds/cargo.toml`. Rejected: rules only inside the binary.
- 2026-12-03: Decision (system level, the human, recommended): a test root is a system test root by the
  binary mentions of the index (STP-49, STP-50) in its module tree and its reach. Rejected: text patterns
  of the rule data in the test file alone, which miss the helper `stapel()` of `tests/common`.

## Spec

Terms (the other terms are those of STP-44, STP-47, STP-49 and STP-50: indexed file, crate root, module
file, module tree, test root, binary, binary mention, reach):

- **Package folder**: the folder of a `Cargo.toml` with a `[package]` table (STP-49).
- **Compiled file**: an indexed file in the module tree of a library or binary crate root or of a test
  root. A Rust file outside every such tree (a fixture under `tests/data/`, a file under `examples/` or
  `benches/`) is not compiled and holds no test.
- **Test**: a function of a compiled file with the outer attribute `#[test]`, at the top level or inside
  an inline module at any depth, also inside the braces of `proptest! { … }`. Its **name** is the names of
  its inline modules and its own name joined by `::` (`tests::deep::b`), counted from the file (fix step
  9); its **line** is the line of its
  `fn`. A test of a file that several crate roots or test roots compile is one test: its place is `src`
  when a library or binary crate root compiles the file, else it belongs to the first of those test roots
  in the byte order of their paths.
- **Text of a test**: the tokens of its body, from the first `{` after `fn` that stands outside
  parentheses and brackets to its closing brace, as STP-4 lexes them: comments are dropped, literals are
  kept whole as written. Its attributes and its own name are no part of it (spec change of fix step 10,
  XR1-2).
- **Rule file**: `.stapel/config/test-kinds/cargo.toml` of the repository: the arrays `levels` and
  `techniques` (the names in report order), then the tables `[[level]]` and `[[technique]]`, each with a
  key `name` that must be a name of its own array and with conditions as further keys. The rules of a
  kind apply in file order and the first whose conditions all hold gives the kind. The shipped file:
  `levels = ["unit", "component", "library-api", "system", "e2e"]`, `techniques = ["example", "golden",
  "property-based"]`; level rules `unit` (`place = "src"`), `system` (`place = "tests"`, `binary_mention
  = true`), `library-api` (`place = "tests"`); technique rules `property-based` (`in_macro =
  "proptest"`), `golden` (`call_prefix = "golden"`), `golden` (`string_contains = "golden/"`), `example`
  (no condition). A
  **name** of a level or technique is 1 to 32 characters of `a`–`z`, `0`–`9` and `-`, starts with a
  letter and is not `no-level`; a name stands in only one of the two lists. A level with no rule counts 0.
- **Conditions**: `place = "src"` (the test is in a file under the `src/` folder of a package folder and
  in the module tree of a library or binary crate root) or `place = "tests"` (in the module tree of a
  test root); `binary_mention = true` (a file of the module tree or of the reach of the test root holds a
  binary mention of a binary of the package of the test root, as STP-50 `is_system_test` reads mentions;
  `binary_mention = false` holds when there is none);
  `in_macro = "<name>"` (the test stands inside `<name>! { … }`); `call_prefix = "<p>"` (the text of the
  test holds a word that starts with `<p>` and is followed by `(`, or by a turbofish `::<…>` and `(`; white
  space between tokens does not count: a call `golden(…)`, `golden ::<u8>(…)`, a method call
  `x.golden_a(…)`, a path call `a::golden(…)`; not `golden!(…)` and not `golden::f(…)`);
  `string_contains = "<s>"` (a string literal of the text of the test, raw and byte strings included,
  holds `<s>` as written, quotes, prefix and escapes included; a char literal is no string literal). A rule with no
  condition always holds; a condition value may not be empty.
- **No level**: a test that no level rule gives a level. A test that no technique rule gives a technique
  has the technique `-`. The level lines count the tests with a level; the technique lines count every
  test, with or without a level; `no-technique` counts the tests with the technique `-`.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel init` runs in a repository with no `.stapel/config/test-kinds/cargo.toml` THE command creates the file equal to the one of this repository and prints `created: .stapel/config/test-kinds/cargo.toml`; IF the file exists with other text THEN init keeps it. | `init_process::installs_the_catalogues` |
| AC-2 | IF the rule file is missing or is a folder, is not valid TOML, names a level or technique twice or in both lists, has a name that breaks the name form, a rule with no `name` or whose name is not in its own array (a `[[level]]` named `golden`), a condition key or a `place` value it does not know, or an empty condition value (as built also: a top-level key other than the four, a missing array, a condition value of the wrong type; not tested here, XR1-4) THEN `stapel pyramid` exits 2 with `stapel: test kinds: .stapel/config/test-kinds/cargo.toml: <reason>` and prints nothing on stdout; the rule file is read before the index. | `pyramid::rule_file_refusals` |
| AC-3 | WHEN a package holds `#[test]` functions at the top level of `src/lib.rs`, in `#[cfg(test)] mod tests { … }` and in a module inside it, in a `#[cfg(test)]` inline module of a test module file, in `proptest! { … }` of `tests/p.rs`, and in `src/cli.rs` that both `src/main.rs` and `src/lib.rs` declare, `tests/data/x.rs` and `examples/e.rs` hold `#[test] fn x()`, a function has `#[tokio::test]`, an `impl` block holds a `#[test]` method and `tests/big.rs` is over 1 MiB THE `stapel pyramid --list` prints one line per test of the compiled files, each once, and none for the others, and stderr holds `warning: 1 file skipped by the index; its tests are not counted`. | `pyramid::tests_found` |
| AC-4 | WHEN `tests/s.rs` declares `mod common;` and `tests/common/mod.rs` holds `env!("CARGO_BIN_EXE_pkg")` of the binary `pkg` of the package, `tests/r.rs` calls `pkg::cli::run()` and `src/cli.rs` holds that mention, and `tests/l.rs` only calls `pkg::f()` THE `stapel pyramid` with the shipped rules gives the tests of `src/` the level `unit`, those of `tests/s.rs` and `tests/r.rs` the level `system` and those of `tests/l.rs` the level `library-api`; IF the mention names a binary of another package of the workspace or no binary THEN the tests are `library-api`. | `pyramid::levels_of_cargo_rules` |
| AC-5 | WHEN tests call `golden("a.txt")`, `golden_measure()`, `x.golden_a()`, `a::golden()`, `golden::<u8>()` or `golden("e")` inside a closure, hold the string `"tests/golden/b.txt"`, `r"golden/c"` or `b"golden/f"`, stand in `proptest!` (one also calls `golden("d")`), or only call `not_golden()`, `golden::f()` or `golden!()` or hold `golden(` in a comment THE `stapel pyramid` with the shipped rules gives them `golden` for the first nine, `property-based` for the proptest tests and `example` for the rest. | `pyramid::techniques_of_cargo_rules` |
| AC-6 | WHEN the rule file of a repository gives the place `tests` the level `component` in place of `library-api` THE `stapel pyramid` counts those tests as `component`, with no other change. | `pyramid::rules_are_data` |
| AC-7 | WHEN the rule file has no level rule for the place `tests`, or no level rule at all THE `stapel pyramid` counts the tests with no level in the line `no-level <count>` and names each in a line `unlevelled <path>:<line> <name>`, the counts of the levels hold only the other tests, and the technique lines still count every test. | `pyramid::tests_with_no_level` |
| AC-8 | WHEN a repository has tests of each level and technique and one with no level THE `stapel pyramid` prints the lines of the golden file `pyramid_report.txt`: `level <name> <count>` for each level in rule file order, `technique <name> <count>` for each technique, `no-level <count>`, `no-technique <count>`, then the `unlevelled` lines; `--list` prints the lines of `pyramid_list.txt`: first `<level> <technique> <path>:<line> <name>` per test in the byte order of paths and then line order, with `-` for no level, then the lines of `pyramid_report.txt`. | `pyramid::report_text` |
| AC-9 | IF the repository has Rust files and no grammar library THEN `stapel pyramid` exits 2 with the refusal of `stapel q` (`no grammar library for rust: run stapel grammar build`). | `pyramid::no_grammar_library` |
| AC-10 | WHEN `tests/common/mod.rs` holds `#[test] fn shared()` and both `tests/a.rs` (which holds a binary mention of the package's binary) and `tests/b.rs` (no mention) declare `mod common;` THE `stapel pyramid --list` prints `shared` once, with the level `system` of `tests/a.rs`. | `pyramid::shared_module_file` |

## Test plan

Integration tests in `crates/stapel-cli/tests/`: a new file `pyramid.rs` and the changed test
`init_process::installs_the_catalogues`; the golden files `crates/stapel-cli/tests/golden/pyramid_report.txt`
and `crates/stapel-cli/tests/golden/pyramid_list.txt`. The fixtures are git repositories in a temporary
folder with a `Cargo.toml` per package and the grammar library from the dev-dependency, as in STP-44; no
test runs a nested build. Light tests: `stapel cargo test -j 4 -p stapel-cli --test pyramid --
--test-threads=4` (and `--test init_process`); before each GREEN also `--test ticket_drift` (the ticket
lint) and `--test fixtures` (the private-data test).

| Category | Cases | Tests |
|---|---|---|
| Init | a fresh repository: the file is created, equal to this repository's, `created:` line; the new file edited before a second init is kept | `init_process::installs_the_catalogues` |
| Rule file refusals | missing; `levels = [` (not TOML); `levels = ["unit", "unit"]`; `unit` in both lists; names `-`, `no-level`, `Unit`, 33 characters; a level rule named `huge`; a condition `colour = "x"`; `place = "benches"`; `call_prefix = ""`; a `[[level]]` named `golden`; a `[[technique]]` with no `name`; a folder at the rule file path; the rule file missing and the grammar library missing: the rule file message; stdout empty, exit 2, the path in the message | `pyramid::rule_file_refusals` |
| Tests found | `src/lib.rs` with a top-level `#[test] fn a`, `#[cfg(test)] mod tests { #[test] fn b; mod deep { #[test] fn c } }`, a non-test `fn helper`, `#[cfg(test)] mod t;` whose `src/t.rs` holds `#[cfg(test)] mod inner { #[test] fn d }`; `tests/p.rs` with `proptest! { #[test] fn p(x in 0..3u8) {} }`; `tests/data/x.rs` and `examples/e.rs` with `#[test] fn x`; `src/cli.rs` declared by `src/main.rs` and `src/lib.rs` with `#[test] fn y` (once, `unit`); `#[tokio::test] async fn t`; `impl S { #[test] fn m() {} }`; `tests/big.rs` of 1,048,577 bytes with a `#[test]`; the check reads the path, line and name of each line and the warning on stderr | `pyramid::tests_found` |
| Levels | package `pkg` with `src/main.rs`, `src/lib.rs` and `src/cli.rs` holding `env!("CARGO_BIN_EXE_pkg")`; `tests/s.rs` with `mod common;`, `tests/common/mod.rs` with the mention; `tests/r.rs` with `pkg::cli::run()`; `tests/l.rs` with `pkg::f()`; a second package `tool` with a binary `tool` and `tests/s.rs` of `pkg` naming `CARGO_BIN_EXE_tool`; a mention `CARGO_BIN_EXE_none` | `pyramid::levels_of_cargo_rules` |
| Techniques | `golden("a.txt")`, `golden_measure()`, `x.golden_a()`, `a::golden()`, `golden::<u8>()`, `let f = || golden("e");`, `"tests/golden/b.txt"`, `r"golden/c"`, `b"golden/f"`, a test in `proptest!` that calls `golden("d")`, `not_golden()`, `golden::f()`, `golden!()`, `// golden(` | `pyramid::techniques_of_cargo_rules` |
| Rules as data | a package with no binary mention, `src/lib.rs` and `tests/l.rs` with top-level tests only, with the rule file edited: `component` for the place `tests`; the answer is the same before and after step 5 | `pyramid::rules_are_data` |
| No level | the Levels fixture with the level rules of the place `tests` removed; again with every level rule removed (the technique lines still count every test); a rule file with no catch-all technique rule (`no-technique` counts) | `pyramid::tests_with_no_level` |
| Report | a fixture with a unit, a library-api, a system, a golden, a property-based test and one with no level (the edited rule file): the whole stdout of `stapel pyramid` and of `--list` against the golden files | `pyramid::report_text` |
| No library | a repository with `src/lib.rs` and the grammar library path pointing to no file | `pyramid::no_grammar_library` |
| Shared module file | `tests/a.rs` with `CARGO_BIN_EXE_pkg` and `mod common;`, `tests/b.rs` with `mod common;`, `tests/common/mod.rs` with `#[test] fn shared` | `pyramid::shared_module_file` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| the rule file | TOML | one level, no rule / any | missing: exit 2 | not TOML, a repeated name, a name in both lists, a bad name, an unknown name, key or place, an empty value: exit 2 | names exact | `pyramid::rule_file_refusals` |
| `--list` | flag | — | absent: counts only | an unknown flag: the clap error, exit 2 | — | `pyramid::report_text` |
| a Rust file for tests | Rust source | 0 bytes / 1,048,576 bytes (STP-44) | no test | syntax errors: what the parse finds; a skipped file holds no test | `#[test]` as one attribute; `#[tokio::test]` and others: no test | `pyramid::tests_found` |
| `call_prefix`, `string_contains`, `in_macro` values | string | one character / any | `""`: refused | — | exact, case kept | `pyramid::techniques_of_cargo_rules` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| filesystem | the rule file missing or unreadable | refused, exit 2 | `pyramid::rule_file_refusals` |
| grammar library | missing or refused | refused, exit 2, as `stapel q` | `pyramid::no_grammar_library` |
| cargo | a test root compiles its module tree; fixtures under `tests/data/` and files of `examples/` and `benches/` are not compiled as tests here | handled | `pyramid::tests_found` |
| cargo | a module file that several test roots compile | handled: one test, first root | `pyramid::shared_module_file` |
| cargo | `CARGO_BIN_EXE_<name>` names a binary of the package of the test | handled through the mentions of STP-50 | `pyramid::levels_of_cargo_rules` |
| cargo | custom targets (`[[test]] path`, `autotests = false`, `harness = false`) | not promised (SR1-11, deferred) | — |
| cargo | tests that `rstest`, `test-case`, `#[tokio::test]` or another macro makes; doc tests, benches, examples | not promised | — |
| proptest | `#[test]` functions inside `proptest! { … }` | handled | `pyramid::tests_found` |
| git, os | the dimensions of STP-44 (a folder that is not a work tree, untracked files) | as there | the tests of STP-44 |

**Review Focus:** a test whose text holds `golden` only inside a nested macro call (`assert!(golden(…))`:
the word and `(` are tokens of the text, so it counts); a `#[test]` with other attributes before it
(`#[ignore]`, `#[should_panic]`); a test root `tests/x/main.rs` with its own `mod` files.

**Author self-check.** Done on 2026-12-03: each promise item maps to a criterion (1: AC-3, AC-10; 2: AC-1,
AC-2, AC-6; 3: AC-4; 4: AC-5; 5: AC-7; 6: AC-8); AC-9 is the refusal the index brings. Spec review rounds 1
and 2 changes checked again on 2026-12-03.

## Design

### Facts

- F-1: `crates/stapel-cli/src/index.rs` `Built` holds the test roots, the binaries, the module files of
  each file and the stored mention tokens; `is_system_test(root, file)` reads the mentions of the module
  tree and the reach of a root for the binaries of the root's package, but for one target file only.
- F-2: `crates/stapel-core/src/rust_tests.rs` `test_functions` lexes top-level `#[test]` functions and
  those in `proptest!`, not those inside a module; the index stores definitions with lines but no
  attributes.
- F-3: `crates/stapel-cli/src/init.rs` `plan_create` writes a file only when it is missing;
  `installs_the_catalogues` checks the two catalogues of `.stapel/config/`.
- F-4: this repository, by hand on 2026-12-03: 1373 `#[test]` in `crates/stapel-cli/tests/`, 72 in
  `crates/stapel-core/tests/`, 6 in `src/`; proptest in 6 files; 23 test files name `golden`.
- F-5: `file_list` in `crates/stapel-cli/src/index.rs` lists tracked files and untracked files that git
  does not ignore.

### Shape

- `crates/stapel-cli/assets/config/test-kinds/cargo.toml`: the shipped rule file; `init.rs` installs it
  with `plan_create`, and this repository gets it by `stapel init`.
- `crates/stapel-cli/src/test_kinds.rs` (new; as built in `stapel-cli`, not `stapel-core`): the rule file
  parsed with the `toml` crate (a new dependency of `stapel-cli`) and checked as AC-2 says.
- `crates/stapel-core/src/rust_tests.rs`: a function that lists every test of a file with its module
  path, line, the name of the macro it stands in, its called words and its string literals, descending
  into inline modules.
- `crates/stapel-cli/src/pyramid.rs` (new): reads the rule file, matches the rules against each test
  (`holds`) and prints the report; `crates/stapel-cli/src/index.rs` gains `compiled_tests`, which builds
  the index as `stapel q` does and walks the compiled files, and `Built::binary_mention` with
  `Built::mention_tokens`, the latter taken out of `is_system_test` with no change of its answer.

### Decisions (before the build)

- 2026-12-03, agent: the levels are named `unit`, `component`, `library-api`, `system` and `e2e`; the
  techniques `example`, `golden` and `property-based`, as R1 of the feature draft names them.
- 2026-12-03, agent (SR1-6): a test in a file that two test roots compile counts once, with the level of
  the first root in the byte order of paths, since the report counts test functions, not test binaries.
- 2026-12-03, agent (SR1-1): `binary_mention` means a binary of the package of the test root, as STP-50
  `is_system_test`; a test that runs the binary of another package is `library-api` until a project rule
  of ticket 3 says otherwise.
- 2026-12-03, agent (SR1-8): the lines that name tests with no level start with `unlevelled`, so that no
  line shares the prefix of the count line `no-level`.

### Decisions (as built)

- 2026-12-03, agent (step 3): `tests/pyramid.rs` reads the shipped rule file and the golden files at run
  time, not with `include_str!`, so that they are no build inputs of the test (STP-6 AC-4); the first
  form made steps 1 to 3 `unverified`, and the RED of step 3 was rewritten by a fixup before step 4.
- 2026-12-03, agent (step 4): a `#[test]` method inside an `impl` block is no test, since it stands
  neither at the top level nor in an inline module (AC-3).
- 2026-12-03, agent (step 4): the warning counts the Rust files of the file list that the index did not
  store, not `skipped` of the index, which also counts other files.
- 2026-12-03, agent (step 6): `rust_tests::test_details` gives each test its enclosing macros, called
  words and string literals; `test_functions` and the STP-4 helpers keep their behaviour.
- 2026-12-03, agent (fix step 9, XR1-1): `scan` carries the module prefix only for `test_details`, so a
  test is named by its module path; the report prints through `say!` (CK1-1); the plural warning says
  `their tests` (XR1-5).
- 2026-12-03, agent (fix step 10, XR1-2, XR1-8, XR1-3): calls and strings come from the body of a test
  only; a char literal is no string; `test_function_lines`, unused, is removed. Spec change of AC-5.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `init_process::installs_the_catalogues` |
| AC-2 | `pyramid::rule_file_refusals` |
| AC-3 | `pyramid::tests_found` |
| AC-4 | `pyramid::levels_of_cargo_rules` |
| AC-5 | `pyramid::techniques_of_cargo_rules` |
| AC-6 | `pyramid::rules_are_data` |
| AC-7 | `pyramid::tests_with_no_level` |
| AC-8 | `pyramid::report_text` |
| AC-9 | `pyramid::no_grammar_library` |
| AC-10 | `pyramid::shared_module_file` |

## Plan

Route: full (tags `interface`, `data`), auto.

1. Rule file installed (AC-1; test `init_process::installs_the_catalogues`): the RED adds the rule file to
   the list of the test and edits it before the second init, so it fails; the GREEN adds the asset,
   installs it in `init.rs` and runs `stapel init` in this repository.
2. Rule file read (AC-2; test `pyramid::rule_file_refusals`): the RED adds the test; the GREEN adds the
   command `stapel pyramid`, `test_kinds.rs` and its checks, and prints the zero counts.
3. Levels by place (AC-6, AC-9; tests `pyramid::rules_are_data`, `pyramid::no_grammar_library`): the RED
   adds the tests; the GREEN builds the index, lists the top-level `#[test]` functions of the compiled
   files, applies the `place` rules of the rule file, counts the levels and prints `--list` with `-` as
   the technique; until step 5 the condition `binary_mention` never holds. The tests of steps 3 to 7
   compare sets of lines, not their order.
4. Tests found (AC-3; test `pyramid::tests_found`): the RED adds the test; the GREEN finds the tests in
   inline modules at any depth and in `proptest!`, gives a file of several roots its tests once, and
   prints the warning on skipped files.
5. System level (AC-4, AC-10; tests `pyramid::levels_of_cargo_rules`, `pyramid::shared_module_file`): the
   RED adds the tests; the GREEN adds the condition `binary_mention`, the method of `Built` and the first
   root of a shared file.
6. Techniques (AC-5; test `pyramid::techniques_of_cargo_rules`): the RED adds the test; the GREEN adds the
   conditions `in_macro`, `call_prefix` and `string_contains`.
7. No level (AC-7; test `pyramid::tests_with_no_level`): the RED adds the test; the GREEN counts the tests
   with no level apart in `no-level`, prints the `unlevelled` lines and counts techniques over every test.
8. The report (AC-8; test `pyramid::report_text`): the RED adds the test and the golden files; the GREEN
   adds what only this step gives: the `no-technique` line, the count lines after the `--list` lines, and
   the byte order of paths and lines in `--list`.
9. Fix step, code review round 1 (XR1-1, CR1-1, drift-1, CK1-1, XR1-5; test `pyramid::tests_found`): the
   RED changes the expected names of the test to `tests::b`, `tests::deep::c` and `inner::d` and adds two
   tests named `same` in sibling inline modules, printed as `m1::same` and `m2::same`; the GREEN gives a
   test the names of its inline modules joined by `::`, prints the report through `say!` of `out.rs` (the
   suite test `closed_pipe::no_print_macros_outside_out`) and says `their tests` in the plural warning.
10. Fix step, code review round 1 (XR1-2, XR1-8, XR1-3; test `pyramid::techniques_of_cargo_rules`): the RED
    adds a test `fn golden_report_matches()` under `#[golden_case(1)]` with no golden call (`example`) and
    a rule file case where `string_contains = "\""` does not hold for a char literal `'"'`; the GREEN reads
    the calls and the strings of the body of a test only, counts only string literal tokens, and removes
    the unused `rust_tests::test_function_lines`; its message says `spec change: AC-5, calls and strings
    of the body only`.

## Review

**Stand on this repository (2026-12-03, branch at the GREEN of step 8).** `stapel pyramid` with the
shipped rule file: `level unit 1`, `component 0`, `library-api 81`, `system 1256`, `e2e 0`; `technique
example 1282`, `golden 51`, `property-based 5`; `no-level 0`, `no-technique 0`; 1338 tests in all, the
suite count of STP-50 (about 1329) with the 9 tests of this ticket. The one `unit` test is
`crates/stapel-core/src/time.rs:141 known_dates`, the only real `#[test]` under a `src/` folder; the other
`#[test]` texts under `src/` stand in comments and strings. The counts are not promised as a test.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 2 | 6 | 3 | 0 | defer 1, patch 10 |
| spec-review | 2 | reviewer | 0 | 5 | 4 | 0 | patch 9 |
| code-review | 1 | drift, external, reviewer | 3 | 2 | 6 | 0 | defer 3, patch 8 |
| code-review | 2 | external, reviewer | 0 | 2 | 6 | 0 | defer 5, patch 3 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | ef002b0 | 2026-12-03T19:29:04Z | pass 8 |
| head | pass | 994dcae | 2026-12-03T21:10:39Z | cached 8, pass 2 |
<!-- stapel:review:end -->

## Summary

`stapel pyramid` gives every cargo test of a repository a level and a technique from the rule file
`.stapel/config/test-kinds/cargo.toml`, which `stapel init` installs, and prints their counts and the
tests with no level; `--list` prints each test. On this repository: 1338 tests, `unit 1`,
`library-api 81`, `system 1256`; `example 1282`, `golden 51`, `property-based 5` (Review).

- Built: 8 Plan steps and 2 fix steps of code review round 1; step 3 was split for its brief size; the
  RED of step 3 was rewritten by a fixup so that the rule file is no build input of the test.
- Checks: `stapel check STP-51` at the level `head` passed at 994dcae (1338 tests, suite 705 s).
- Reviews: spec review rounds 1 and 2; code review rounds 1 (reviewer, external on opus, drift) and 2
  (reviewer, external); no third round, since round 2 left no code finding with the fate patch.
- Spec change during the build: AC-5 and the term Text of a test read calls and strings of the body only
  (fix step 10).
- Deferred, for the person to decide here or in ticket 3 of 5.2d: SR1-11 (custom cargo targets,
  `#[tokio::test]`, `rstest`), XR1-4 (tests of the extra rule file refusals), XR1-6 (a `#[path]` file
  outside `src/` gets `src`), XR1-7 (tests of `binary_mention = false`, the sort, `test_details` units, an
  unknown technique rule name), CR2-2 (`b'"'` counts as a string), CR2-3 (`->` in a turbofish), CR2-4 (a
  `mod` inside `proptest!`), XR2-2 (no test of the plural warning), XR2-4 (the module doc of
  `rust_tests.rs` is stale).
- Agent decisions to overrule if wrong: a test of a file that two roots compile counts once, with the
  first root; `binary_mention` means a binary of the test root's package; `unlevelled` names the tests
  with no level; a `#[test]` method in an `impl` is no test.
- Parallel: STP-52 (the TypeScript adapter, another session) changes `stapel-index`; this ticket adds
  `Built::binary_mention` and `compiled_tests` to `crates/stapel-cli/src/index.rs`, the likely merge point.
