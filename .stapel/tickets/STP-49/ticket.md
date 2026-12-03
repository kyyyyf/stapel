# STP-49 — stapel q tests and stapel q impact

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2; the draft `.stapel/features/structural-index.md`, ticket 3 of
its Breakdown (R7, R8, R11 for `tests` and `impact`).

### Frame

**Problem.** An agent does not know which files depend on the files it edits and which tests cover them.
STP-47 stored the import graph, but no query reads it; plan item 5.3 needs the blast radius as one answer.

**Plan item:** 5.2.

**Risk tags:** `interface` (the commands `stapel q tests` and `stapel q impact`, their lines, JSON and exit
codes), `data` (the index stores the `#[cfg(test)]` mark of a module item and the mention tokens of a file; the `extractor` number changes).

**Non-goals.** The TypeScript adapter (ticket 4); test functions (`#[test]`) as answers, only files and
inline test modules; which subcommand a system test runs; coverage-based or runtime mapping of tests;
benches, examples and doc tests; a folder as PATH; a `--depth` option; plan items 5.3 and 5.5; the STP-47
deferred findings (SR1-11, SR2-12, drift-1, drift-4, cr3-4).

**Promise (closed list).** The words *test root*, *binary*, *binary mention*, *reach* and *dependents* are
defined in the Spec Terms.

1. Unit tests: the index marks `mod` items with `#[cfg(test)]`; each inline test module of a file F is a
   test of kind `unit` printed as `F:line`, and the module file of each `#[cfg(test)] mod x;` of F is one
   printed as its path.
2. Import tests: a test root other than F whose reach holds F is a test of F of kind `test`.
3. System tests: a test root of a package P is a test of kind `system` of every file in the reach of a
   binary B of P when a file in its reach holds a binary mention of B (`CARGO_BIN_EXE_<B>`,
   `cargo_bin("<B>")`, `cargo_bin!("<B>")`), matched with the binaries of the tree at each query.
4. `stapel q tests PATH [--json]` prints the tests of PATH, one line `<kind> <path>` or
   `unit <path>:<line>`, in path and line order; `--json`: one array of `{"kind","path","line"}`.
5. `stapel q impact PATH... [--json]` prints `dependent <path>` for each dependent of the PATH set, then
   the tests of the set and of the files that reach it, each path once (`unit` before `test` before
   `system`); `--json` as in item 4.
6. Input and exit: PATH is relative to the current folder (or absolute inside the tree) and must name an
   indexed Rust file, else `stapel: not an indexed Rust file: <PATH>`, exit 1. Nothing to print:
   `stapel: no tests of <PATH>` or `stapel: nothing depends on <PATH...>`, exit 1. A library line comes
   first and exits 2; the freshness and file rules of `stapel q symbol` (STP-44) apply.
7. The `extractor` of the index stamp rises, so an older index is re-parsed by the next query.

8. A `[[bin]]` table with a `name` and a `path` that is a binary file of the layout names that binary.

Not promised: what STP-44 and STP-47 do not promise; attribute forms other than `#[cfg(test)]`; a
`[[bin]]` path outside the layout; a mention built at run time (one in a comment or a reached `src` helper counts); a
`#[cfg(test)] mod x;` with no file; escaping of paths with spaces; non-Rust tests; a size or time bound.

**Prior art.** STP-44 (`crates/stapel-cli/src/index.rs`, the stamp and `extractor`), STP-47
(`crates/stapel-index/src/graph.rs`, `files.<path>.imports`); `jest --findRelatedTests` and `nx affected`
(the reverse import closure as the blast radius); the Cargo target layout and the `CARGO_BIN_EXE_<name>`
variable of integration tests; `assert_cmd::cargo::cargo_bin`.

**Size.** About 450 source and 700 test lines; about 10 Plan steps. Route: full, auto (risk tags).

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-03: Decision (system tests, the human, recommended): a test root that runs a binary of its
  package is a test of every file that binary reaches, printed with the kind `system`. Rejected: imports
  only; binary tests only in `impact`.
- 2026-12-03: Decision (depth, the human, recommended): `impact` follows the import graph transitively.
  Rejected: direct dependents only; a `--depth N` option.
- 2026-12-03: Decision (inline tests, the human, recommended): `#[cfg(test)]` modules count, an inline one
  as `path:line`, a module file as its path. Rejected: module files only; `tests/` only.
- 2026-12-03: Decision (output, the human, recommended): one line `<kind> <path>` per file, `dependent`
  lines first. Rejected: two blocks with headers; paths only.
- 2026-12-03: Decision (input, agent): PATH is relative to the current folder, like git paths, and a PATH
  that is not an indexed Rust file exits 1 with its own message, since symbol and refs use exit 1 for a
  failed search and exit 2 only after a library line.
- 2026-12-03: Decision (dependents, agent): a dependent that is itself a test is printed only as a test,
  so each file appears once in the answer.
- 2026-12-03, Decision (spec review round 1, agent): the index stores the raw mention tokens of a file,
  not binary names, and matches them with the binaries at each query, because the binaries come from
  `Cargo.toml` and the layout, not from the file's bytes (SR1-1).
- 2026-12-03, Decision (spec review round 1, agent): `cargo_bin!("<B>")` of assert_cmd 2.0.17 counts as a
  mention (SR1-5).
- 2026-12-03, Decision (spec review round 1, agent): in `impact` a path is printed once, with the kind
  `unit` before `test` before `system`; the dependents are the reaching files less the tests of the set and
  of those files (SR1-3, SR1-4).
- 2026-12-03, Decision (spec review round 1, agent): a library line wins over the PATH checks; with no
  tests or no answer `--json` prints nothing, as `stapel q symbol` (SR1-8).
- 2026-12-03, Decision (spec review round 1, agent): a time bound of the reach stays outside the promise;
  the stand records it and the Summary lists it (SR1-13, deferred).

## Spec

Terms (the other terms are those of STP-44 and STP-47: file list, indexed file, library line, path order,
index stamp, package, crate root, module file, imports):

- **Query**: `stapel index`, `stapel q symbol`, `refs`, `tests` or `impact`.
- **Test module**: a `mod` item (`mod x;` or `mod x { … }`) with `#[cfg(test)]` among the outer attributes
  right before it: the scan goes back over `attribute_item` nodes and comments (line, block and doc) and
  stops at any other node. `#[cfg(not(test))]`, `#[cfg(all(test, …))]`, `#[cfg_attr(…)]`, `#[test]` and
  an inner `#![cfg(test)]` do not make one.
- **Test root**: a crate root under the `tests/` folder of a package: `tests/<n>.rs` or `tests/<n>/main.rs`.
- **Binary** of a package: its `src/main.rs`, named by the package name as written (with `-`, whatever
  the folder is called), and each `src/bin/<n>.rs` and `src/bin/<n>/main.rs`, named `<n>`, when it is an
  indexed file; a `[[bin]]` table of the package's `Cargo.toml` with a string `name` and a string `path`
  equal to one of these files (relative to the package folder) names that file `name` instead.
- **Mention token** of a file: the longest run of letters, digits, `_` and `-` after each
  `CARGO_BIN_EXE_`, and the string between the quotes after each `cargo_bin(` and `cargo_bin!(` followed by
  white space (spaces, tabs, newlines) or none and `"`, found in the bytes of the file; the index stores
  them per file. A file holds a **binary mention** of B when one of its tokens equals B.
- **Reach** of a file: the file and every file reached from it through the stored `imports`, transitively,
  with the `mod` edges from a parent to its module files: a file that uses the crate root (`use pkg::Foo`
  with `Foo` in `src/lib.rs`) reaches every module of the crate, as cargo links the whole crate.
- **Tests of a file F**, by path (and line), each with the first kind that fits:
  - `unit`: each inline test module of F, as `F:<line of the mod>`, and the module file of each `mod x;`
    test module of F, as its path;
  - `test`: each test root T other than F whose reach holds F;
  - `system`: each test root T of a package P, other than F, when the reach of a binary B of the same
    package P holds F and a file in the reach of T holds a binary mention of B.
- **Reaching files** of a set S: the indexed files outside S whose reach holds a file of S. The **tests
  of the answer** are the tests of the files of S and of the reaching files, each path (and line) once with
  the first kind in the order `unit`, `test`, `system`; the **dependents** are the reaching files that are
  not the path of a test line with no line (a test root or a test module file): a file with an inline test
  module is a dependent and also has its `unit <path>:<line>` line.
- **Test line**: `<kind> <path>` or `unit <path>:<line>`; **dependent line**: `dependent <path>`. A JSON
  object of either is `{"kind","path","line"}` with `line` null for a file.
- **Answer order**: dependent lines in path order, then test lines in path order, then line order.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a Rust file holds `#[cfg(test)] mod x;` or `#[cfg(test)] mod x { … }`, also with a line, block or doc comment or another attribute between, at the top or inside an inline module THE its module item is marked as a test module; IF the attribute stands on another item (`#[cfg(test)] fn f() {}` before a bare `mod m;`), or is `#[cfg(not(test))]`, `#[cfg(all(test, unix))]` or `#[test]` THEN the `mod` is not marked. | `grammar_load::cfg_test_modules` |
| AC-2 | WHEN `stapel q tests PATH` runs on a file with an inline test module and a test module file THE it prints `unit <path>:<line>` and `unit <module file>`, with paths relative to the top of the tree, in answer order, and exits 0. | `tests_query::unit_tests` |
| AC-3 | WHEN a test root reaches PATH through its own imports, through `tests/common/mod.rs` or through the library name of a workspace package THE `stapel q tests PATH` prints `test <root>`; a test root that does not reach PATH, and PATH itself when it is a test root, print nothing. | `tests_query::import_tests` |
| AC-4 | WHEN a test root of a package, or a file in its reach, holds a binary mention of a binary of that package whose reach holds PATH THE `stapel q tests PATH` prints `system <root>`; IF the mention names a binary of another package, or the token is longer (`CARGO_BIN_EXE_pkgx`) THEN it prints nothing for it; a root that is a `test` of PATH prints only `test`. | `tests_query::system_tests` |
| AC-5 | WHEN `stapel q tests PATH --json` runs THE it prints one JSON array of the objects of the test lines of AC-2 to AC-4 in answer order; `[]` after a library line. | `tests_query::tests_json` |
| AC-6 | IF PATH, taken relative to the current folder, names no indexed Rust file (missing, not `.rs`, ignored by git, a symlink, a folder, outside the tree) THEN `stapel q tests` prints `stapel: not an indexed Rust file: <PATH>`, PATH as given, on standard error and exits 1 with no standard output; an absolute PATH inside the tree is accepted. | `tests_query::tests_refusals` |
| AC-7 | IF an indexed PATH has no tests THEN `stapel q tests` prints `stapel: no tests of <PATH>` and exits 1 with no standard output, also with `--json`; IF a library line was printed THEN it exits 2 with no such message and no PATH message, as `stapel q symbol` does (STP-44 AC-4, AC-15). | `tests_query::tests_not_found` |
| AC-8 | WHEN the stored index has the `extractor` of the stapel before this ticket and rows with no test mark and no mention tokens THE the next `stapel q tests` re-parses every indexed file, prints the `index:` line and answers with the unit tests. | `tests_query::old_index_rebuilt` |
| AC-9 | WHEN `stapel q impact PATH...` runs THE it prints a dependent line for each dependent in path order: a chain `c.rs` → `b.rs` → `a.rs` gives `b.rs` and `c.rs`, two PATHs that share a reaching file give it once, PATH files are not printed, a `mod` cycle is answered and the query ends. | `impact_query::impact_dependents` |
| AC-10 | WHEN `stapel q impact PATH...` runs THE after the dependent lines it prints the tests of the answer in answer order: a test root that reaches a PATH prints only as `test`, a test module file only as `unit`, the system tests of a binary that is a reaching file are printed, a path that is a `test` of one PATH and a `system` of another prints once as `test`, a test root in the PATH set that reaches another PATH prints as `test`, and a dependent with an inline test module prints both its dependent line and its `unit <path>:<line>` line. | `impact_query::impact_text` |
| AC-11 | WHEN `stapel q impact PATH... --json` runs THE it prints one JSON array of the objects of AC-9 and AC-10 in their order, `kind` being `dependent`, `unit`, `test` or `system`; `[]` after a library line. | `impact_query::impact_json` |
| AC-12 | IF no file reaches the PATH set and it has no tests THEN `stapel q impact` prints `stapel: nothing depends on <PATH...>` (the paths as given, joined by spaces) and exits 1 with no standard output, also with `--json`; IF one of several PATHs is not an indexed Rust file THEN it prints the message of AC-6 for the first such PATH, exit 1; no PATH is a usage error, exit 2. | `impact_query::impact_refusals` |
| AC-13 | WHEN, outside stapel, a file gains `use crate::x`, a test root gains a binary mention, a file gains a test module, `src/bin/tool.rs` is added for an unchanged root that mentions `tool`, or the package is renamed to the name an unchanged root mentions THE the next `stapel q impact` prints the `index:` line of STP-44 AC-9 when a file changed and answers for the tree as it is now. | `impact_query::impact_sees_edits` |
| AC-14 | IF `stapel q tests` runs in a bare repository or inside the `.git` folder of a working tree THEN it prints `stapel: not a git working tree` and exits 1, as STP-47 AC-16. | `tests_query::tests_bare_refused` |
| AC-15 | IF `stapel q impact` runs in a bare repository or inside the `.git` folder of a working tree THEN it prints `stapel: not a git working tree` and exits 1, as STP-47 AC-16. | `impact_query::impact_bare_refused` |
| AC-16 | WHEN a package's `Cargo.toml` has `[[bin]]` with `name = "B"` and `path` equal to `src/main.rs`, `src/bin/<n>.rs` or `src/bin/<n>/main.rs` THE that file is the binary B, so a root that mentions B is a `system` test of its reach and a root that mentions only the layout name is not; IF the `path` is another file THEN the table names no binary. | `tests_query::bin_table_names` |

## Test plan

Integration tests in `crates/stapel-cli/tests/`: new files `tests_query.rs` and `impact_query.rs`; a new
test in `grammar_load.rs`. The library comes from the dev-dependency as in STP-44; no test runs a nested
cargo build. Light tests: `stapel cargo test -j 4 -p stapel-cli --test tests_query -- --test-threads=4`
(and `--test impact_query`, `--test grammar_load`); before each GREEN also `--test ticket_drift` (the
ticket lint) and `--test fixtures` (the private-data test).

| Category | Cases | Tests |
|---|---|---|
| Test mark | `#[cfg(test)] mod t;`, `#[cfg(test)] mod t { }`, `/// doc`, `/** doc */`, `// note` and `#[allow(x)]` between, inside `mod outer { }`; `#[cfg(test)] fn f() {}` then `mod m;`; `#[cfg(test)] use x;` then `mod n;`; `#[cfg(not(test))]`, `#[cfg(all(test, unix))]`, `#[test] fn f()`, a bare `mod m;` | `grammar_load::cfg_test_modules` |
| Unit | `src/a.rs` with `#[cfg(test)] mod tests { }` at line 5 and `#[cfg(test)] mod more;` (`src/a/more.rs`); two inline test modules in one file; `#[cfg(test)] mod gone;` with no file (nothing) | `tests_query::unit_tests` |
| Import tests | `tests/t.rs` with `use pkg::a::f`; `tests/u.rs` through `mod common;` and `tests/common/mod.rs` with `use pkg::a`; `tests/v/main.rs` reaching through `pkg::b` that uses `crate::a`; `tests/w.rs` reaching nothing; PATH a test root; `tests/x.rs` with only `use pkg::Foo` (`Foo` in `src/lib.rs`, which declares `mod a;`): `test` of `src/a.rs` through the `mod` edge | `tests_query::import_tests` |
| System tests | `tests/s.rs` with `env!("CARGO_BIN_EXE_my-tool")` for package `my-tool` in a folder named `x`; `tests/c.rs` with `cargo_bin("my-tool")`; `tests/m.rs` with `cargo_bin!("my-tool")`; `tests/n.rs` with `cargo_bin(` and `"my-tool"` on the next line; `tests/h.rs` whose `tests/common/mod.rs` holds the mention; `src/bin/tool.rs` and `CARGO_BIN_EXE_tool`; a file of a second package reached by the binary; `CARGO_BIN_EXE_my-toolx`, `cargo_bin("other")`; packages P and Q both with `src/bin/tool.rs`, a root of Q mentioning `tool`: not a system test of P's files; a root that imports PATH and mentions the binary: only `test` | `tests_query::system_tests` |
| Tests JSON | the Unit fixture with a test module file: the array equals the text lines field by field, `line` null for files; a missing library: `[]`, exit 2 | `tests_query::tests_json` |
| Refusals | PATH from a subfolder (`../src/a.rs`), `./src/a.rs`, an absolute path inside the tree: accepted; a missing file, `README.md`, an ignored `.rs`, a symlink `.rs`, `src/`, `../../x.rs`, `""`: the message with PATH as given, exit 1, no output | `tests_query::tests_refusals` |
| Not found | a file with no tests: `stapel: no tests of ./src/b.rs` as given, exit 1, no output, also `--json`; the record removed with a good PATH and with `README.md`: the missing line, exit 2, no other message | `tests_query::tests_not_found` |
| Old index | an `index.json` with the stamp of this stapel version, the `extractor` number before this ticket and rows of four elements with no mention tokens: the next query prints `index: <n> parsed` and the unit tests | `tests_query::old_index_rebuilt` |
| Dependents | a chain `c.rs` → `b.rs` → `a.rs`; `a.rs` and `d.rs` sharing `b.rs`; a `mod` cycle of two files; a PATH given twice; PATH files absent from the lines; `c.rs` with an inline test module still a dependent | `impact_query::impact_dependents` |
| Impact text | a test root reaching `a.rs` (only `test`); `src/b/t.rs` as `#[cfg(test)] mod t;` of `b.rs` using `a.rs` (only `unit`); `tests/common/mod.rs` as a dependent; the binary root a reaching file, with its system tests; `tests/t.rs` a `test` of `a.rs` and a `system` of `d.rs` (once, `test`); `tests/t.rs` and `a.rs` both PATHs (`test tests/t.rs`); `c.rs` with an inline test module: `dependent src/c.rs` and `unit src/c.rs:<line>` | `impact_query::impact_text` |
| Impact JSON | the Impact text fixture: the array equals the text lines; a missing library: `[]`, exit 2 | `impact_query::impact_json` |
| Impact refusals | a leaf file with no reaching file and no tests: the message with two PATHs as given, exit 1, no output, also `--json`; a good and a missing PATH; no PATH: exit 2 | `impact_query::impact_refusals` |
| Freshness | outside stapel: add `use crate::a::f;` to `src/c.rs`; add `cargo_bin("pkg")` to a test root; add `#[cfg(test)] mod t { }`; add `src/bin/tool.rs` with the root that mentions `tool` unchanged; rename the package to the mentioned name with the root unchanged: each next query answers for the tree as it is | `impact_query::impact_sees_edits` |
| Bare and `.git` | `q tests x.rs` in a bare clone and in `.git`: the message, exit 1 | `tests_query::tests_bare_refused` |
| Bare and `.git` | `q impact x.rs` in a bare clone and in `.git`: the message, exit 1 | `impact_query::impact_bare_refused` |
| Binary tables | package `pkg-cli` with `[[bin]] name = "tool"`, `path = "src/main.rs"`: a root with `cargo_bin("tool")` is a `system` test of `src/main.rs` and its reach, a root with `cargo_bin("pkg-cli")` is not; `[[bin]] name = "two"`, `path = "src/bin/x.rs"`: `CARGO_BIN_EXE_two` counts, `CARGO_BIN_EXE_x` does not; `[[bin]] name = "far"`, `path = "tools/far.rs"`: nothing | `tests_query::bin_table_names` |
| Help (fix step 12, XR1-1) | `stapel q tests --help` names `unit`, `test` and `system`; `stapel q impact --help` names `dependent`, `unit`, `test` and `system` | `tests_query::help_names_kinds` |
| Binary folders (fix step 13, XR2-1) | `src/bin/tool/main.rs` with a root mentioning `CARGO_BIN_EXE_tool`: `system` of it and its module file; `[[bin]] name = "three"`, `path = "src/bin/z/main.rs"`: `CARGO_BIN_EXE_three` counts, `CARGO_BIN_EXE_z` does not | `tests_query::bin_folder_main` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `PATH` of `stapel q tests` | path | one character / any | `""`: not an indexed Rust file, exit 1 | not an indexed Rust file: exit 1; a path starting with `-` is a usage error unless after `--` | `.` and `..` resolved against the current folder; absolute inside the tree accepted | `tests_query::tests_refusals` |
| `PATH...` of `stapel q impact` | paths | one / any count | none: usage error, exit 2 | as `q tests`, first bad PATH named | as `q tests`; a repeat counts once | `impact_query::impact_refusals` |
| `--json` of `stapel q tests` | flag | — | absent: text | — | — | `tests_query::tests_json` |
| `--json` of `stapel q impact` | flag | — | absent: text | — | — | `impact_query::impact_json` |
| a Rust file's attributes before a `mod` | Rust source | none / any count | no attribute: not a test module | syntax errors: what the parse finds | exactly `#[cfg(test)]` | `grammar_load::cfg_test_modules` |
| a Rust file's bytes for mention tokens | bytes | 0 bytes / 1,048,576 bytes | no token | non-UTF-8 bytes: matched as bytes | the longest run of Terms | `tests_query::system_tests` |
| the index in `.stapel/index/` | JSON | — | missing: built | the `extractor` before this ticket: rebuilt | exact | `tests_query::old_index_rebuilt` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | a bare repository; the `.git` folder of a working tree | refused, exit 1 | `tests_query::tests_bare_refused`, `impact_query::impact_bare_refused` |
| git | the current folder below the top of the tree | PATH resolved against it | `tests_query::tests_refusals` |
| git | an ignored file; an untracked file not ignored | ignored: not indexed, exit 1; untracked: indexed (STP-44) | `tests_query::tests_refusals` |
| git | the other dimensions of STP-44 (worktrees, dirty tree, path names, configuration) | as STP-44 | the tests of STP-44 |
| cargo | binary targets by layout (`src/main.rs`, `src/bin/`); test targets `tests/<n>.rs`, `tests/<n>/main.rs` | handled | `tests_query::system_tests`, `tests_query::import_tests` |
| cargo | a workspace of several packages; a package name that differs from its folder name | handled; the binary of `src/main.rs` takes the package name | `tests_query::system_tests` |
| cargo | the same binary name in two packages | each root matches only binaries of its own package | `tests_query::system_tests` |
| cargo | the binary name with `-` in `CARGO_BIN_EXE_<name>` | matched as written | `tests_query::system_tests` |
| cargo | `[[bin]]` with `name` and a `path` of the layout (`stapel-cli`: `name = "stapel"`, `path = "src/main.rs"`) | handled | `tests_query::bin_table_names` |
| cargo | a `[[bin]]` path outside the layout, `[[test]]` with a path, `autobins = false`, `autotests = false`, `harness = false` | not promised | — |
| cargo | build scripts and `include!` of files outside `src` | not promised | — |
| assert_cmd | `cargo_bin("<B>")`, `Command::cargo_bin("<B>")`, `cargo_bin!("<B>")` | handled by the tokens of Terms | `tests_query::system_tests` |
| assert_cmd | a binary name held in a variable or a const | not promised | — |
| os | a symlink PATH | not indexed (STP-44), exit 1 | `tests_query::tests_refusals` |
| os | case-insensitive file systems | not promised | — |

**Review Focus:** a reach through a `mod` cycle longer than two files (AC-9 has two); the size of the
answer of `impact` on a file of `stapel-core` and the time of the reach of every test root on this
repository (the stand records both, SR1-13); a token of `CARGO_BIN_EXE_` at the end of a file with no
character after it (no test).

## Design

### Facts

- F-1: `crates/stapel-index/src/lib.rs` `walk_modules` makes a `ModuleItem` `{line, kind, chain, path}` for
  each `mod_item`, `use` leaf and path; it sees no attributes. In `tree-sitter-rust` 0.24.2 the outer
  attributes of an item are `attribute_item` siblings before it, with comment siblings between.
- F-2: `crates/stapel-cli/src/index.rs` stores each file's module items as rows `[line, kind, chain, path]`
  and computes `imports` at every query with `stapel_index::graph::imports`; `EXTRACTOR` in the stamp
  makes the next query re-parse every file when it changes.
- F-3: `crates/stapel-index/src/graph.rs` has `packages`, `crate_roots` and `module_file`; test roots and
  binaries are crate roots of its layout.
- F-4: the system tests of this repository use `env!("CARGO_BIN_EXE_stapel")`,
  `assert_cmd::cargo::cargo_bin("stapel")` and `Command::cargo_bin("stapel")`, some through
  `crates/stapel-cli/tests/common/mod.rs`.

### Shape

- `stapel-index`: `ModuleItem` gains `test: bool`, set by `walk_modules` from the `attribute_item`
  siblings before a `mod_item`; a function `mention_tokens(&[u8]) -> Vec<String>`; `EXTRACTOR` rises once.
- `stapel-index::graph`: `binaries(files, packages) -> Vec<(package dir, name, path)>` and
  `test_roots(files, packages) -> Vec<(package dir, path)>`, from the layout of `crate_roots`;
  `reach(imports, start) -> BTreeSet<path>`.
- `stapel-cli/src/index.rs`: rows gain a fifth element `test`; each file entry stores `mentions`, its
  mention tokens (cached with the file's hash, matched with the binaries at each query); `tests(path,
  json)` and `impact(paths, json)` next to `refs`, sharing one function that gives the tests of a file and
  one that resolves a PATH against the current folder to a top-relative path.
- `stapel-cli/src/main.rs`: `q tests PATH [--json]`, `q impact PATH... [--json]`.

### Decisions (before the build)

- 2026-12-03, agent: mention tokens are found by a byte search, not by the parse, so a mention in a
  string literal or a macro counts; the tokens are stored per file, so a query does not read every file.
- 2026-12-03, Decision (stand before code review, agent): `[[bin]]` tables with a layout path name their
  binary, because `stapel-cli` names `src/main.rs` `stapel` that way and without it this repository gets no
  `system` test at all (the stand: `q tests crates/stapel-core/src/time.rs` printed none); this widens the
  promise (item 8) and adds step 11.
- 2026-12-03, Decision (spec review round 2, agent): the reach follows the `mod` edges too, so a test
  root that uses the crate root is a `test` of every module of the crate, because cargo builds the test
  against the whole crate; a narrower reach over `use` and path edges only is listed in the Summary (SR2-3).
- 2026-12-03, agent: the reach is computed per query from the stored `imports`, not stored, because it
  depends on every file.
- 2026-12-03, agent: step 2 stores both the test mark and the mention tokens and raises `EXTRACTOR` once,
  so one old-index test covers both fields (SR1-12).
- 2026-12-03, agent: before code review the orchestrator runs `stapel q tests` and `stapel q impact` on a
  file of `stapel-core` in this repository as a stand and records in Review the counts and the times.

### Decisions (as built)

- `stapel-index`: `EXTRACTOR` is 5; `mention_tokens` gives the tokens in source order without repeats;
  `is_test_module` walks the previous siblings of a `mod_item` over comments and attributes and compares
  each attribute with its white space removed to `#[cfg(test)]`.
- `stapel-index::graph`: `test_roots`, `binaries` (`(name, file, package folder)`, a `[[bin]]` table
  renames a layout file), `package_dir` (the longest package folder holding a file) and
  `test_module_files` (the module file of each `#[cfg(test)] mod x;` by its declaring file); `Package`
  gains `bins`.
- `stapel-cli/src/index.rs`: rows `[line, kind, chain, path, test]` and `mentions` per file; `Built`
  carries the test roots, binaries, package folders and test module files; `Built::reach` is a depth-first
  walk over the stored `imports`, kept in a memo of `Built` so each file's reach is computed at most once per
  query (step 14), and the package list of `is_system_test` is built once; `test_lines` gives the tests of
  one file with a rank (0 unit, 1 test, 2 system); `impact` dedups by (path, line) keeping the lowest rank,
  then sorts by path and line; `top_relative` folds `.` and `..` and canonicalizes the folder part only,
  so a symlinked `.rs` stays refused.
- The library line comes before the PATH checks in both commands; `--json` prints `[]` only then.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `grammar_load::cfg_test_modules` |
| AC-2 | `tests_query::unit_tests` |
| AC-3 | `tests_query::import_tests` |
| AC-4 | `tests_query::system_tests` |
| AC-5 | `tests_query::tests_json` |
| AC-6 | `tests_query::tests_refusals` |
| AC-7 | `tests_query::tests_not_found` |
| AC-8 | `tests_query::old_index_rebuilt` |
| AC-9 | `impact_query::impact_dependents` |
| AC-10 | `impact_query::impact_text` |
| AC-11 | `impact_query::impact_json` |
| AC-12 | `impact_query::impact_refusals` |
| AC-13 | `impact_query::impact_sees_edits` |
| AC-14 | `tests_query::tests_bare_refused` |
| AC-15 | `impact_query::impact_bare_refused` |
| AC-16 | `tests_query::bin_table_names` |

## Plan

Route: full (tags `interface`, `data`), auto.

1. Test mark (AC-1; test `grammar_load::cfg_test_modules`): the RED adds the test; the GREEN adds
   `ModuleItem::test` and reads the attributes in `walk_modules`.
2. Unit tests (AC-2, AC-8, AC-14; tests `tests_query::unit_tests`, `tests_query::old_index_rebuilt`,
   `tests_query::tests_bare_refused`): the RED adds the tests; the GREEN stores the mark and the mention
   tokens, raises `EXTRACTOR` and adds `stapel q tests` in text form only, for unit tests.
3. Refusals (AC-6, AC-7; tests `tests_query::tests_refusals`, `tests_query::tests_not_found`): the RED adds
   the tests; the GREEN resolves PATH against the current folder and adds the messages.
4. Tests JSON (AC-5; test `tests_query::tests_json`): the RED adds the test; the GREEN adds `--json`.
5. Import tests (AC-3; test `tests_query::import_tests`): the RED adds the test; the GREEN adds the test
   roots and the reach.
6. System tests (AC-4; test `tests_query::system_tests`): the RED adds the test; the GREEN adds the
   binaries and matches the tokens.
7. Impact dependents (AC-9, AC-12, AC-15; tests `impact_query::impact_dependents`,
   `impact_query::impact_refusals`, `impact_query::impact_bare_refused`): the RED adds the tests; the GREEN
   adds `stapel q impact` with the dependent lines in text form only.
8. Impact tests (AC-10; test `impact_query::impact_text`): the RED adds the test; the GREEN adds the tests
   of the answer.
9. Impact JSON (AC-11; test `impact_query::impact_json`): the RED adds the test; the GREEN adds `--json`.
10. Freshness (AC-13; test `impact_query::impact_sees_edits`): a coverage commit, because the queries of
    steps 2 to 9 already re-parse and match the tokens at each query.
11. Binary tables (AC-16; test `tests_query::bin_table_names`): the RED adds the test; the GREEN reads
    the `[[bin]]` tables of each package.
12. Fix step, code review round 1 (XR1-1; test `tests_query::help_names_kinds`): the RED adds a test that
    `stapel q tests --help` names the kinds `unit`, `test` and `system` and `stapel q impact --help` names
    `dependent` and the test kinds; the GREEN rewrites the clap help and the doc comments of
    `index::tests` and `index::impact`.
13. Fix step, code review round 2 (XR2-1; test `tests_query::bin_folder_main`): a coverage commit for the
    binary form `src/bin/<n>/main.rs`, plain and named by a `[[bin]]` table; if the test fails, a GREEN
    fixes `graph::binaries`.
14. Fix step, the person's choice at the close (CR1-6, XR1-6; tests `impact_query::impact_text`,
    `tests_query::system_tests`): a refactor commit with no behaviour change and no new test: the reach of
    each file is computed at most once per query and the package list of `is_system_test` once per query;
    the tests of steps 2 to 13 guard it, and the orchestrator measures the stand again.

## Review

Stand, 2026-12-03, this repository at the GREEN of step 11, debug build of the branch run as
`target/debug/stapel`, the grammar library of the common folder:

- `stapel q tests crates/stapel-core/src/time.rs`: 66 lines (60 `system`, 5 `test`, 1 `unit`), 1.2 s; the
  first query after the stamp change parsed 151 files in 4.5 s.
- `stapel q impact crates/stapel-core/src/config.rs`: 116 lines (49 `dependent`, 58 `system`, 9 `test`),
  1.5 s; `.stapel/index/index.json` 1.56 MB.
- Before step 11 the same `q tests` printed no `system` line, because `stapel-cli` names its binary by
  `[[bin]] name = "stapel"`; this led to promise item 8 (confirmed by `stapel ok`).
- After step 14 (reach memo): the same two answers byte for byte; `q impact` 0.56 s user time (was 1.42 s),
  `q tests` 0.46 s (was 0.55 s).

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 1 | 10 | 4 | 0 | defer 1, patch 14 |
| spec-review | 2 | reviewer | 1 | 2 | 2 | 0 | patch 5 |
| code-review | 1 | drift, external, reviewer | 0 | 2 | 16 | 0 | defer 3, open 11, patch 4 |
| code-review | 2 | external, reviewer | 0 | 1 | 7 | 0 | defer 1, open 6, patch 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | 3ba1857 | 2026-12-03T09:10:41Z | pass 9 |
| head | pass | 251ef3c | 2026-12-03T10:56:23Z | cached 10, pass 1 |
<!-- stapel:review:end -->

## Summary

The ticket adds `stapel q tests PATH [--json]` and `stapel q impact PATH... [--json]`: the `#[cfg(test)]`
mark of module items, the mention tokens of a file (`CARGO_BIN_EXE_`, `cargo_bin(`, `cargo_bin!(`), test
roots, binaries by the Cargo layout and by `[[bin]]` tables with a layout path, the transitive reach over
the stored imports, and the kinds `unit`, `test`, `system` and `dependent`. 14 Plan steps: 11 RED/GREEN
pairs, the coverage commits of steps 3 (part), 10 and 13, and the refactor of step 14 (a reach memo, the
person's choice at the close). Stand: `q impact` on a file of `stapel-core` answers with 116 lines in
0.56 s of user time (1.42 s before step 14).

Spec review: two rounds (20 findings, 19 patched, SR1-13 deferred). Code review: two rounds with
stapel-reviewer and the external reviewer (opus), and stapel-drift once before round 1. Round 1: one
MEDIUM inside the promise (XR1-1, stale help), fixed by step 12. Round 2: one MEDIUM (XR2-1, no test of
`src/bin/<n>/main.rs`), covered by step 13 with no code change; no third round, because the only change
after round 2 is a test that passed on the reviewed code.

For the person to decide (deferred, outside the promise):

- XR1-2 and SR2-3: the reach follows every stored edge, also the `mod` edges and the `use` leaves of
  `#[cfg(test)]` code, so the answers are wider than what cargo builds (stand: 60 `system` of 66 lines
  for `crates/stapel-core/src/time.rs`). A narrower reach would leave out edges of test modules for test
  roots and binaries, and could follow `use` and path edges only.
- SR1-13: no time bound of an answer. (CR1-6, XR1-6 and CR2-2, the reach computed again per call, were
  fixed by step 14 at the person's choice before the close.)
- XR1-7, CR1-7: `Command::cargo_bin(env!("CARGO_PKG_NAME"))` and `cargo_bin_cmd!` give no mention.
- XR2-4: `#[cfg(test)] #[path = "x.rs"] mod tests;` gives no unit line.

Agent decisions to overrule:

- 2026-12-03: the reach follows the `mod` edges (SR2-3), so a test that uses the crate root is a `test`
  of every module of the crate.
- 2026-12-03: `[[bin]]` tables with a layout path name their binary (promise item 8), added after the
  stand showed no `system` line in this repository; confirmed by `stapel ok`.
- 2026-12-03: a library line comes before the PATH checks; with nothing found `--json` prints nothing.

LOW findings left open (no fix in this ticket): drift-1 and CR1-4 (fixed by step 12), CR1-1/XR1-3 (AC-9
says a `mod` cycle, the test has a `use` cycle; no cycle of three files), CR1-2/XR1-4 (no `#![cfg(test)]`,
`cfg_attr` or cross-package library case), CR1-3 (no test of a token at the end of a file or of a root
package with a member), CR1-5 (no `system` object in `impact_json`), CR1-8 (copied test helpers),
XR1-5/CR2-3 (`top_relative` folds `..` lexically), XR1-8, XR1-9 (STP-48 token journal in the diff),
CR2-1 (a test module file in the PATH set prints as `unit`), CR2-4, XR2-2 (help: each path once,
absolute PATH), XR2-3 (`test_roots` matches every package prefix, `binaries` the longest).

Check: the suite inside `stapel check` ran 735–782 s (1314–1316 tests); the first head check failed on
step 3, because a test depended on TMPDIR being a symlinked folder; the RED was rebuilt by a fixup.
