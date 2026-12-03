# STP-50 — The narrower reach of q tests and q impact

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2f (ledger 2026-12-03); the deferred findings XR1-2, SR2-3, CR1-7,
XR1-7 and XR2-4 of STP-49 and SR1-11 of STP-47.

### Frame

**Problem.** `stapel q tests` and `stapel q impact` (STP-49) answer much wider than the true blast radius.
The reach follows every stored edge: a `use` of a crate root fans out through its `mod` edges to the whole
crate, and the code of `#[cfg(test)]` modules counts as part of a binary and of a test root (numbers:
Design F-4).

**Plan item:** 5.2f.

**Risk tags:** `interface` (the lines of `stapel q tests` and `stapel q impact` change for the same tree),
`data` (the index stores the kind of each edge and the paths inside macro token trees; the `extractor`
number rises).

**Non-goals.** Which subcommand a system test runs: every test of `stapel-cli` that runs the `stapel`
binary stays a `system` test of every file the binary uses; files that only an `impl` block, a method call
or a macro called by name connect (the measure records them); a `$crate` path and
the expansion of `macro_rules!`; the TypeScript adapter; a `--depth` option; plan items 5.3 and 5.5.

**Promise (closed list).**

1. Dependency edges: the reach of a file follows only its `use` leaves and its paths of two or more
   segments, transitively; a `mod` edge from a parent to its module file is not a dependency. `mod` items
   still build the module tree that resolves the paths.
2. Macro paths: a path of two or more segments inside the token tree of a macro invocation (`say!`,
   `format!`, `assert_eq!`, any other) is a path of the file, resolved as a path in code.
3. Test code: the `use` leaves and paths inside a test module (STP-49), and those of a test module file
   and of the module files under it, are test edges. The reach of a test root, of a binary and of a file
   for its dependents does not follow test edges.
4. Unit tests through test code: in `stapel q impact`, a file F whose test edges (and the reach of their
   targets) reach the PATH set, while its reach without them does not, prints no `dependent` line, and its
   `unit` lines of STP-49 are tests of the answer. `stapel q tests PATH` prints no `unit` line of another
   file that reaches PATH through test code.
4b. Test code as PATH: in both commands, a test root is a `test` of each file of its module tree, and a
   file of test code has the `unit` line of the test module file above it.
4a. Mentions of a test root: a test root T holds a binary mention when a file of the module tree of T
   (the files that its `mod` items declare, transitively) or of its reach holds one, since cargo compiles
   that tree into the test.
5. `#[path]` modules (XR2-4): `#[path = "<literal>"] mod x;` at the top level of a file names its module
   file relative to the folder of the declaring file; with `#[cfg(test)]` it gives a `unit` line.
6. Mentions of the own binary (XR1-7, CR1-7): `cargo_bin(env!("CARGO_PKG_NAME"))` and
   `cargo_bin_cmd!()` in a file of package P are binary mentions of the binary named by P's name;
   `cargo_bin_cmd!("<B>")` is a binary mention of B.
7. The `extractor` of the index stamp rises, so an older index is re-parsed by the next query.
8. The measure: Review records a stand on this repository: the line counts of both commands for five
   files before this ticket, after items 1 and 3 and at HEAD, each removed line checked by hand.

Not promised: what STP-44, STP-47 and STP-49 do not promise; `#[path]` inside an inline module or with a
literal that is not plain; a `mod x;` inside an inline test module; a path in a macro that names a macro variable (`$x::y`); a mention built at run
time other than the forms of item 6; the exact numbers of the measure as a test.

**Prior art.** STP-49 (`Built::reach`), STP-47 (`graph::imports`, `module_file`), STP-38 (`#[path]` in
`crates/stapel-core/src/includes.rs`); `jest --findRelatedTests` follows imports only; the rustc rules of
`#[path]`; `assert_cmd` 2.0.17 `cargo_bin_cmd!()` runs the binary of `CARGO_PKG_NAME`.

**Size.** About 350 source and 650 test lines; 8 Plan steps and 8 fix steps. Route: full, auto (risk tags).

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-03: Decision (dependency edges, the human, recommended): the reach follows only `use` leaves and
  paths; a `mod` edge is no dependency, also not below a crate root. Rejected: `mod` edges except those
  from a crate root; a choice after the measure.
- 2026-12-03: Decision (test modules, the human, recommended): a test module whose edges reach S is a
  `unit` test of S, and its file is then no `dependent` through it. Rejected: test edges count nowhere.
- 2026-12-03: Decision (neighbour findings, the human): XR1-7, XR2-4 and CR1-7 of STP-49 are inside this
  ticket. Rejected (recommended): none of them.
- 2026-12-03: Decision (measure, the human, recommended): the measure is a stand recorded in the Review
  section, with each removed line checked by hand. Rejected: a test that pins the numbers on a copy of
  this repository.
- 2026-12-03: Decision (own binary, agent): `cargo_bin_cmd!()` with no argument counts with
  `cargo_bin(env!("CARGO_PKG_NAME"))`, because both run the binary of the package name.
- 2026-12-03: Decision (mentions, agent): the binary mention of a test root is searched in its module
  tree and its reach, so that `mod common;` with the mention in `tests/common/mod.rs` stays a system test
  after rule 1 (the fixture of STP-49 `tests_query::system_tests`).
- 2026-12-03: Decision (q tests, agent): the `unit` lines of other files that test PATH through test code
  show only in `stapel q impact`, so that `q tests` does not grow towards `q impact`; `q tests` gains only
  the lines of promise item 4b (spec review round 2, SR2-4).
- 2026-12-03, Decision (spec review round 1, agent): a file of test code and a file of a test root's
  module tree keep their tests although no `mod` edge reaches them: the declaring root is a `test` of a
  file of its module tree, and the test module file above a file of test code is its `unit` line (SR1-1,
  AC-10).
- 2026-12-03, Decision (spec review round 1, agent): a test-reaching file adds only its `unit` lines, so a
  root or a binary that reaches it is no test of PATH through it (SR1-2).
- 2026-12-03, Decision (spec review round 1, agent): a file entered from two crate roots, once as code and
  once through a test module, is code (SR1-5).
- 2026-12-03, Decision (spec review round 1, agent): a true test that the measure finds lost is recorded in
  Review and listed in the Summary; this ticket changes no rule for it, a new rule is a new plan item
  (SR1-6).
- 2026-12-03, Decision (spec review round 1, agent): a file named by `#[path]` declares its own module
  files in its own folder, as `mod.rs` does; `#[path]` inside an inline module is not promised (SR1-8,
  SR2-8).
- 2026-12-03, Decision (spec review round 2, agent): the test reach of F follows only the test code files
  whose `#[cfg(test)] mod x;` F itself declares, so the ancestors of F do not become test-reaching (SR2-3).
- 2026-12-03, Decision (spec review round 2, agent): a test root whose module tree file uses S but that
  never calls into that file is no test of S; a root that calls into it keeps the line through the path
  edge (SR2-5, deferred, listed in the Summary).

## Spec

Terms (the other terms are those of STP-44, STP-47 and STP-49: indexed file, library line, crate root,
module file, imports, test module, test root, binary, mention token, binary mention, test line, dependent
line, answer order):

- **Macro path**: inside the token tree of a macro invocation (`name!(…)`, `name![…]`, `name!{…}`, nested
  token trees included), the longest run of two or more segments joined by `::` with no other token
  between, a segment being an identifier, `crate`, `self` or `super`; a run right after `$` or `::` gives
  none. The token tree of an attribute and the body of a `macro_rules!` definition give none.
- **Path module file**: the file named by `#[path = "<plain literal>"]` among the outer attributes of a
  `mod x;` that is not inside an inline module, relative to the folder of the declaring file (a crate root
  too), `.` and `..` folded; it replaces the module file of STP-47 for that item, and its own `mod w;`
  items name files in its folder, as a `mod.rs` does. With no such indexed file (an empty literal, an
  absolute path, a path out of the tree) the item has no module file. Inside an inline module the
  attribute is not promised.
- **Test code file**: a file that every crate root entering it enters through a `#[cfg(test)] mod x;`
  item or from a test code file, following the `mod` items (the module tree); a file that one root enters
  as code is code. Its **test module file** is the module file of the `#[cfg(test)] mod x;` above it.
- **Test code**: the `use` leaves and paths (macro paths included) whose chain passes through an inline
  test module, and every `use` leaf and path of a test code file.
- **Use edge**: an edge of the stored `imports` that a `use` leaf or a path makes (STP-47), not one that a
  `mod` item makes. A **test edge** is a use edge of test code; the other use edges are **code edges**.
- **Reach** of a file (this ticket, in place of STP-49): the file and every file reached from it through
  code edges, transitively.
- **Test reach** of a file F: the reach of F and the reach of the target of each test edge of F, of each
  test code file whose `#[cfg(test)] mod x;` F declares, and of the test code files below those.
- **Module tree** of a test root T: T and the files its `mod` items declare, transitively.
- **Mention token** (STP-49, widened): also the token `$package` for each `cargo_bin(env!("CARGO_PKG_NAME"))`,
  `cargo_bin(` followed by white space or none and `env!("CARGO_PKG_NAME")`, and each `cargo_bin_cmd!()`
  with white space or none inside; and the string of each `cargo_bin_cmd!("<B>")` as for `cargo_bin!(`. A
  file of package P holds a **binary mention** of B when one of its tokens equals B, or is `$package` and
  B is the name of P; for a test root T, a `$package` token in a file of the module tree of T means the
  package of T, since cargo compiles that file into the test crate (spec change of step 12, XR2-2).
- **System test** (STP-49, changed): a test root T of package P, other than F, is a system test of F when
  the reach of a binary B of P holds F and a file of the module tree or of the reach of T holds a binary
  mention of B.
- **Reaching files** of a set S in `stapel q impact` (STP-49, changed): the indexed files outside S whose
  reach holds a file of S, and the **test-reaching files**: those outside S whose test reach holds a file
  of S and whose reach does not. A test-reaching file adds only its `unit` lines to the tests of the
  answer and gives no dependent line.
- **Tests of a file F** (STP-49, widened): also `test T` for each test root T other than F whose module
  tree holds F, and `unit M` for the test module file M of a test code file F (M itself included).

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN a Rust file holds `assert_eq!(crate::a::f(), 1)`, `say!("{}", out::line)` and `vec![x::y(z::w)]` THE the extracted module items hold the paths `crate::a::f`, `out::line`, `x::y` and `z::w` with their lines; IF a run has one segment, follows `$` (`$crate::a::f`, `$m::f`) or `::`, stands in an attribute (`#[serde(with = a::b)]`) or in a `macro_rules!` body (`a::b::c()` there too) THEN it gives no path; the sample `tests/data/grammar/paths.rs` now gives `crate::skipped::x`. | `grammar_load::macro_paths`, `grammar_load::sample_paths` |
| AC-2 | WHEN the stored index has the `extractor` of the stapel before this ticket THE the next `stapel q impact` re-parses every indexed file and prints a dependent whose only use of PATH is a macro path. | `reach_query::old_index_rebuilt` |
| AC-3 | WHEN `src/lib.rs` declares `pub mod a;` and `pub mod b;` and holds `Foo`, `tests/t.rs` uses `pkg::a::f`, `tests/x.rs` only `pkg::Foo`, `tests/u.rs` only declares `mod common;` (`tests/common/mod.rs` uses `pkg::b`), `tests/p.rs` calls `pkg::b::g()` and `tests/m.rs` holds `assert!(pkg::b::g())` THE `stapel q tests src/b.rs` prints exactly `test tests/m.rs` and `test tests/p.rs`, `stapel q tests src/a.rs` exactly `test tests/t.rs`, and `stapel q tests src/lib.rs` exactly `test tests/x.rs`; the STP-49 fixtures lose each line that only a `mod` edge gave. | `reach_query::code_edges_only` |
| AC-4 | WHEN `src/main.rs` declares `mod helper;` and `mod used;` and calls only `used::f()` THE `stapel q tests src/helper.rs` prints no `system` line and `stapel q tests src/used.rs` prints the system tests of the binary; `stapel q impact src/helper.rs` prints no `dependent src/main.rs` and `stapel q impact src/used.rs` prints it; the STP-49 fixtures lose each `system` line that only a `mod` edge of a binary gave. | `reach_query::binary_code_edges`, `tests_query::bin_helper_files` |
| AC-5 | WHEN a test root declares `mod common;`, calls nothing in it, and `tests/common/mod.rs` holds a binary mention of B THE the test root is a `system` test of the files in the reach of B. | `reach_query::mentions_of_module_tree` |
| AC-6 | WHEN `src/f.rs` uses `src/s.rs` only inside `#[cfg(test)] mod tests { … }` at line 3, `src/g.rs` only in its test module file `src/g/t.rs`, `src/h.rs` only in `src/h/t/deep.rs` below its test module file `src/h/t.rs`, `src/k.rs` both in code and in its test module at line 3, `src/lib.rs` holds `pub use s::k;`, and `tests/r.rs` uses `pkg::f` THE `stapel q impact src/s.rs` prints exactly `dependent src/k.rs`, `dependent src/lib.rs`, `dependent src/util.rs`, `unit src/f.rs:3`, `unit src/g/t.rs`, `unit src/h/t.rs`, `unit src/k.rs:3` and `unit src/util.rs:3`, and `stapel q tests src/s.rs` prints no line of `src/f.rs`, `src/g.rs`, `src/h.rs` or `tests/r.rs`. | `reach_query::test_code_edges`, `reach_query::test_code_path_kinds` |
| AC-7 | WHEN `src/k.rs` uses `src/s.rs` both in its code and in its inline test module at line 3 THE `stapel q impact src/s.rs` prints `dependent src/k.rs` and `unit src/k.rs:3`, as STP-49 AC-10. | `reach_query::test_code_edges` |
| AC-8 | WHEN `src/x.rs` holds `#[cfg(test)] #[path = "x_tests.rs"] mod tests;` and `#[path = "impl/y.rs"] mod y;` with a path `y::f()`, `src/impl/y.rs` holds `pub mod w;` and `w::k()`, and `src/lib.rs` holds `#[path = "other/z.rs"] mod z;` and `z::f()` THE `stapel q tests src/x.rs` prints `unit src/x_tests.rs`, `stapel q impact src/impl/y.rs` prints `dependent src/x.rs`, `stapel q impact src/impl/w.rs` prints `dependent src/impl/y.rs` and `stapel q impact src/other/z.rs` prints `dependent src/lib.rs`; IF the named file is not indexed THEN the item gives no line and no edge. | `reach_query::path_modules`, `reach_query::path_module_misses` |
| AC-9 | WHEN a test root of package `my-tool` holds `cargo_bin(env!("CARGO_PKG_NAME"))`, `Command::cargo_bin( env!("CARGO_PKG_NAME") )` or `cargo_bin_cmd!()`, or holds `cargo_bin_cmd!("my-tool")` THE it is a `system` test of the files in the reach of the binary `my-tool`; IF the `env!` form stands only in a file of package `shared` that the root reaches, or the root holds `cargo_bin_cmd!("other")` THEN it is no `system` test of them. | `reach_query::own_binary_mentions` |
| AC-10 | WHEN PATH is `tests/common/mod.rs` that `tests/u.rs` declares by `mod common;` and never calls, `src/g/t.rs` (the test module file of `src/g.rs`) or `src/h/t/deep.rs` below `src/h/t.rs` THE `stapel q tests` and `stapel q impact` print `test tests/u.rs`, `unit src/g/t.rs` and `unit src/h/t.rs` for them, and `stapel q impact` prints no `dependent` line for the declaring file. | `reach_query::test_code_paths` |

## Test plan

Integration tests in `crates/stapel-cli/tests/`: a new file `reach_query.rs`; a new test in
`grammar_load.rs`; the STP-49 tests of `tests_query.rs` and `impact_query.rs` change in step 4. The
library comes from the dev-dependency as in STP-44; no test runs a nested cargo build. Light tests:
`stapel cargo test -j 4 -p stapel-cli --test reach_query -- --test-threads=4` (and `--test grammar_load`,
`--test tests_query`, `--test impact_query`); before each GREEN also `--test ticket_drift` (the ticket
lint) and `--test fixtures` (the private-data test).

| Category | Cases | Tests |
|---|---|---|
| Macro paths | `assert_eq!(crate::a::f(), 1)`; `say!("{}", out::line)` in `say!`; nested `vec![x::y(z::w)]`; `m!{ self::a::b }`, `m![super::c::d]`; one segment `f!(x)`; `m!($crate::a::f)` and `m!($m::f)` (no path); `a::b::c()` and `$crate::a::f` in a `macro_rules!` body (no path); `m!(::std::mem::drop)` (no path); `#[serde(with = a::b)]` (no path) | `grammar_load::macro_paths` |
| Grammar sample | `tests/data/grammar/paths.rs` line 11 `helper!(crate::skipped::x);`: `paths.expected` gains the path, the comment that said it was skipped changes | `grammar_load::sample_paths` |
| Old index | an `index.json` with the stamp of this stapel version and `extractor` 5; `src/lib.rs` declaring `mod a; mod c;`, `src/c.rs` with `assert!(crate::a::f())` only, its path rows removed from the stored `modules`: the next `q impact src/a.rs` prints `index: <n> parsed` and `dependent src/c.rs` | `reach_query::old_index_rebuilt` |
| Code edges | `src/lib.rs` with `pub mod a; pub mod b; pub struct Foo;`; `tests/t.rs` with `use pkg::a::f`; `tests/x.rs` with `use pkg::Foo`; `tests/u.rs` with `mod common;` only and `tests/common/mod.rs` with `use pkg::b`; `tests/p.rs` with `fn p() { pkg::b::g(); }`; `tests/m.rs` with `assert!(pkg::b::g())` | `reach_query::code_edges_only` |
| Binary edges | `src/main.rs` with `mod helper; mod used; fn main() { used::f(); }`; `tests/s.rs` with `CARGO_BIN_EXE_pkg`; `q tests` and `q impact` on both module files | `reach_query::binary_code_edges` |
| Module tree mentions | `tests/h.rs` with `mod common;` only; `tests/common/mod.rs` with `env!("CARGO_BIN_EXE_pkg")`; a coverage test before step 4 | `reach_query::mentions_of_module_tree` |
| Test code | `src/lib.rs` declaring `pub mod f; mod g; mod h; mod k; mod s;`; `src/f.rs` with `#[cfg(test)] mod tests { use crate::s; }` at line 3; `src/g.rs` with `#[cfg(test)] mod t;` and `src/g/t.rs` using `crate::s::k`; `src/h.rs` with `#[cfg(test)] mod t;`, `src/h/t.rs` with `mod deep;` and `src/h/t/deep.rs` using `crate::s`; `src/k.rs` using `crate::s` in code and in its test module at line 3; `src/util.rs` declared by `mod util;` in `src/main.rs` and by `#[cfg(test)] mod util;` in `src/lib.rs`, using `crate::s`: code, so `dependent src/util.rs`; `tests/r.rs` that uses `pkg::f` | `reach_query::test_code_edges` |
| Test code paths | the Test code fixture and `tests/u.rs` with `mod common;` only: PATH `tests/common/mod.rs`, `src/g/t.rs`, `src/h/t/deep.rs`, each with `q tests` and `q impact` | `reach_query::test_code_paths` |
| Test code path kinds (fix step 13, CR2-2, XR2-5) | `src/m.rs` with `assert!(crate::s::k())` in an inline test module at line 3; plain paths `crate::s::k()` in `src/g/t.rs` and `src/h/t/deep.rs`: `q impact src/s.rs` prints only their `unit` lines; no `dependent src/g.rs`, `src/h.rs` or `src/h/t.rs` for PATH `src/g/t.rs` or `src/h/t/deep.rs` | `reach_query::test_code_path_kinds` |
| Path module misses (fix step 14, XR2-4, CR2-4) | `src/g.rs`, `src/e.rs` exist; `#[path = "gone.rs"] mod g;`, `#[path = ""] mod e;`, `#[path = "../../../out.rs"] mod o;` and `#[cfg(test)] #[path = "gone.rs"] mod t;`: no edge to `src/g.rs` or `src/e.rs`, no `unit` line | `reach_query::path_module_misses` |
| Binary helper files (fix step 15, XR2-3) | `p/src/bin/tool/main.rs` and a `[[bin]]` root at `cli/src/main.rs`, each with `mod helper;` and `helper::h()`: the helper beside the root has the `system` line of the root's test | `tests_query::bin_helper_files` |
| Path modules | `src/lib.rs` (a crate root) with `mod x;`, the files `src/x_tests.rs` and `src/other/z.rs`, `#[path = "other/z.rs"] mod z;` and `fn l() { z::f(); }`; `src/x.rs` with `#[cfg(test)] #[path = "x_tests.rs"] mod tests;` and `#[path = "impl/y.rs"] mod y;` with `fn x() { y::f(); }`; `src/impl/y.rs` with `pub mod w;` and `fn y() { w::k(); }`, `src/impl/w.rs`; `#[path = "gone.rs"] mod g;`, `#[path = ""] mod e;` and `#[path = "../../../out.rs"] mod o;` with no file: no line, no edge | `reach_query::path_modules` |
| Own binary | package `my-tool` with `src/main.rs` and `src/lib.rs`; roots with `cargo_bin(env!("CARGO_PKG_NAME"))`, `Command::cargo_bin( env!("CARGO_PKG_NAME") )`, `cargo_bin_cmd!()`, `cargo_bin_cmd!( )`, `cargo_bin_cmd!("my-tool")`, `cargo_bin_cmd!("other")` (nothing); a root of `my-tool` reaching a file of package `shared` that holds the `env!` form: a mention of `shared`, not of `my-tool` | `reach_query::own_binary_mentions` |
| STP-49 fixtures | tests_query::import_tests: `tests/x.rs` and `tests/u.rs` no longer `test` of `src/a.rs`, `tests/x.rs` not of `src/b.rs`; impact_query::impact_dependents: the chain becomes `use` edges and `dependent src/lib.rs` leaves the cycle answer; impact_query::impact_text, impact_json and impact_sees_edits: `dependent src/lib.rs` leaves, `src/main.rs` calls `d::k()`, impact_json's count of 8 lines and its index 5 follow the shorter answer, and the rename case of impact_sees_edits gains `a::f()` in `src/main.rs`; tests_query::system_tests: the `helper.rs` of the binary `my-tool` loses its five `system` lines; tests_query::bin_table_names: `cli/src/helper.rs` loses `system cli/tests/a.rs`; tests_query::bin_folder_main: `p/src/bin/tool/helper.rs` loses `system p/tests/t.rs`; each lost line is an assertion that fails at the RED of step 4 | the STP-49 tests named in the cases |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| the token tree of a macro invocation | Rust source | no token / the depth the parser takes (deeper: not promised) | `m!()`: no path | a run after `$` or `::`; syntax errors: what the parse finds | runs of two or more segments | `grammar_load::macro_paths` |
| the literal of `#[path = "…"]` on a `mod x;` | string literal | one character / any | `""`: no indexed file, no line | a raw string, an escape or a `cfg_attr` form: not promised | joined to the folder of the declaring file, `..` folded | `reach_query::path_modules` |
| a Rust file's bytes for the `$package` token | bytes | 0 bytes / 1,048,576 bytes | no token | `env!("CARGO_PKG_VERSION")` or a variable: no token | white space as STP-49 | `reach_query::own_binary_mentions` |
| the index in `.stapel/index/` | JSON | — | missing: built | `extractor` 5: rebuilt | exact | `reach_query::old_index_rebuilt` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| rustc | `#[path]` on `mod x;` outside an inline module, relative to the declaring file's folder | handled | `reach_query::path_modules` |
| rustc | `#[path]` inside an inline module; `#[cfg_attr(test, path = …)]` | not promised | — |
| rustc | `#[cfg(test)]` code is not built into a binary or an integration test | handled: test edges are left out of the reach | `reach_query::test_code_edges` |
| rustc | an item reached only through a trait `impl`, a method call, a glob re-export of a module the path does not name, or a macro called by name | not promised: the measure records the lines it loses | — |
| cargo | an integration test compiles its whole module tree | handled for mentions | `reach_query::mentions_of_module_tree` |
| cargo | `CARGO_PKG_NAME` is the package of the crate that holds the text | handled | `reach_query::own_binary_mentions` |
| assert_cmd | `cargo_bin_cmd!()` and `cargo_bin_cmd!("<B>")` of 2.0.17 | handled | `reach_query::own_binary_mentions` |
| assert_cmd | `cargo_bin_cmd!` with a variable | not promised | — |
| git, cargo, os | the dimensions of STP-44 and STP-49 | as there | the tests of STP-44 and STP-49 |

**Review Focus:** a macro path that names a module and not an item (`m!(crate::a)`, resolved as a path
in code); a `use` cycle of two files after `mod` edges stop counting (STP-49 AC-9 had a `mod` cycle; step 4
turns it into a `use` cycle); a test module inside a test module file (test code twice); `#[path]` with
`..` that leaves the package folder.

**Author self-check.** Done on 2026-12-03: each promise item maps to a criterion (1: AC-3, AC-4; 2: AC-1;
3: AC-6; 4: AC-6, AC-7; 4b: AC-10; 4a: AC-5; 5: AC-8; 6: AC-9; 7: AC-2); item 8 is the stand of the Review
section, run by the orchestrator after step 5 and at HEAD; AC-5 passes before step 4 and is a coverage
commit that step 4 must keep green. Spec review round 1 changes checked again on 2026-12-03.

## Design

### Facts

- F-1: `crates/stapel-index/src/lib.rs` `walk_modules` returns at a `token_tree`, so no path inside a
  macro is a module item; `EXTRACTOR` is 5.
- F-2: `crates/stapel-index/src/graph.rs` `imports` puts the `mod` edges and the `use` and path edges of
  a file into one set; `module_file` knows no `#[path]`; the STP-47 test `import_graph` reads that set as
  `files.<path>.imports`.
- F-3: `crates/stapel-cli/src/index.rs` `Built::reach` follows `imports`; `is_system_test` reads the
  mention tokens of the reach of a root; `test_lines` gives the unit lines of PATH only.
- F-4: the stand before this ticket (main at 841bde7, `q tests` / `q impact`):
  `crates/stapel-core/src/time.rs` 1 unit, 5 test, 60 system / 48 dependent;
  `crates/stapel-core/src/includes.rs` 1 test, 64 system / 10 dependent; `crates/stapel-index/src/graph.rs`
  1 test, 64 system / 4 dependent; `crates/stapel-cli/src/cargo.rs` 64 system / 9 dependent;
  `crates/stapel-cli/src/out.rs` 64 system / 5 dependent.

### Shape

- `stapel-index`: `walk_modules` enters the token tree of a `macro_invocation` and gives a `path` item
  for each macro path; `ModuleItem` gains `file: Option<String>`, the `#[path]` literal of a `mod`;
  `mention_tokens` adds `$package` and `cargo_bin_cmd!`; `EXTRACTOR` rises (to 7 as built).
- `stapel-index::graph`: `imports` keeps its result (STP-47) and a new function gives, per file, the code
  edges and the test edges; `module_file` takes the `#[path]` file first, and the folder of a file entered
  by `#[path]` is passed as for `mod.rs` at its three call sites (the walk of `imports`, `Tree::child`,
  `test_module_files`).
- `stapel-cli/src/index.rs`: each entry stores `uses` and `test_uses` edge lists beside `imports`; `reach`
  follows `uses`; a test reach and the module tree of a test root are computed per query; only `reach` is memoized in
  `Built`, the module tree is computed per call (CR2-5, XR2-6); `impact` adds the `unit` lines of the test-reaching files; rows gain the
  sixth element `file`.

### Decisions (before the build)

- 2026-12-03, agent: the stored `imports` keeps its STP-47 meaning (all edges), so the STP-47 tests stay;
  the reach reads two new lists, because the edge kind is known only in the graph walk.
- 2026-12-03, agent: the `$package` token is matched with the package of the file that holds it, as
  cargo sets `CARGO_PKG_NAME` for the crate being compiled.
- 2026-12-03, agent: the stand of promise item 8 runs after step 5 (items 1 and 3) and at HEAD; F-4 is
  its first column. The orchestrator runs it with a binary built by `stapel cargo build` and deletes
  `.stapel/index` before each column, because `EXTRACTOR` rises once in step 2 while later steps change
  what is stored (SR1-10).
- 2026-12-03, agent: step 8 raises `EXTRACTOR` from 6 to 7, because it changes the stored mention tokens
  of files that step 2's index already holds (drift-5).

### Decisions (as built)

- `stapel-index`: `token_tree_paths` collects the macro paths of each `macro_invocation`; attribute token
  trees and `macro_rules!` bodies are not entered. `ModuleItem` gains `file`, the plain `#[path]` literal
  of a `mod x;` outside an inline module (`path_literal`; a raw string or an escape gives none).
  `mention_tokens` adds `$package` (`PACKAGE_TOKEN`) for `cargo_bin(env!("CARGO_PKG_NAME"))` and
  `cargo_bin_cmd!()`, and the string of `cargo_bin_cmd!("<B>")`. `EXTRACTOR` is 7: step 2 raised it to 6
  and step 8 to 7, because the stored mention tokens changed again (agent, 2026-12-03).
- `stapel-index::graph`: `edges` gives the STP-47 `imports` (unchanged), the code edges and the test edges;
  `mod_files` gives the direct `mod` edges of each file; `test_code_files` and `in_test_module` decide test
  code; `module_file` takes the `ModuleItem` and resolves `file` against the folder of the declaring file
  with `..` folded; `mod_roots` makes a file entered by `#[path]` act as a `mod.rs`.
- `stapel-cli/src/index.rs`: each entry stores `uses` (the code edges; the Shape called them `code`) and
  `test_uses` beside `imports`, recomputed at every query; rows gain the sixth element `file`; `Built`
  carries `mod_files` and `module_tree`; `compute_reach` follows `uses`; `is_system_test` searches the
  mentions of the module tree and the reach of a root and resolves `$package` with the package of the
  root for a file of the module tree and with the package of the holding file for a file of the reach
  (step 12; `Package` now carries its name); `unit_lines` is split from `test_lines` and gives the module
  file of a `#[cfg(test)] mod x;` a `unit` line only when it is a test code file (step 16);
  `test_code_reaches` gives the test-reaching files of `impact`; `path_test_lines` adds the `unit` line
  of the test module file above a PATH of test code.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `grammar_load::macro_paths`, `grammar_load::sample_paths` |
| AC-2 | `reach_query::old_index_rebuilt` |
| AC-3 | `reach_query::code_edges_only` |
| AC-4 | `reach_query::binary_code_edges`, `tests_query::bin_helper_files` |
| AC-5 | `reach_query::mentions_of_module_tree` |
| AC-6 | `reach_query::test_code_edges`, `reach_query::test_code_path_kinds` |
| AC-7 | `reach_query::test_code_edges` |
| AC-8 | `reach_query::path_modules`, `reach_query::path_module_misses` |
| AC-9 | `reach_query::own_binary_mentions` |
| AC-10 | `reach_query::test_code_paths` |

## Plan

Route: full (tags `interface`, `data`), auto.

1. Macro paths (AC-1; tests `grammar_load::macro_paths`, `grammar_load::sample_paths`): the RED adds the
   test and changes `paths.expected`; the GREEN enters macro token trees in `walk_modules`; the builder
   runs `--test import_graph` too.
2. Old index (AC-2; test `reach_query::old_index_rebuilt`): the RED adds the test, which fails while
   `EXTRACTOR` is 5; the GREEN raises `EXTRACTOR` to 6.
3. Module tree mentions (AC-5; test `reach_query::mentions_of_module_tree`): a coverage commit, because
   the reach still follows `mod` edges (the rule: a test that passes before any code goes in a commit of
   its own).
4. Code edges (AC-3, AC-4; tests `reach_query::code_edges_only`, `reach_query::binary_code_edges`): the
   RED adds the tests and changes the eight STP-49 tests of the Test plan row STP-49 fixtures, each
   failing on a lost line; the GREEN stores the use edges apart from the `mod` edges, makes the reach
   follow them, searches the mentions of a root in its module tree and reach (step 3 stays green), and
   keeps a root a `test` of its module tree files (AC-10).
5. Test edges (AC-6, AC-7; test `reach_query::test_code_edges`): the RED adds the test; the GREEN splits
   the use edges into code and test edges and adds the `unit` lines of the test-reaching files to
   `impact`.
6. Test code paths (AC-10; test `reach_query::test_code_paths`): the RED adds the test; the GREEN gives a
   test code file the `unit` line of its test module file (the `test` line of a module tree comes in
   step 4).
7. Path modules (AC-8; test `reach_query::path_modules`): the RED adds the test; the GREEN stores the
   `#[path]` literal and lets `module_file` take it.
8. Own binary mentions (AC-9; test `reach_query::own_binary_mentions`): the RED adds the test; the GREEN
   adds the `$package` and `cargo_bin_cmd!` tokens and matches `$package` with the package name.
9. Fix step, drift round (drift-1; test `reach_query::path_modules`): the RED adds a case where
   `#[path = "/impl/y.rs"] mod y;` in `src/x.rs` gives no module file although `src/impl/y.rs` exists;
   the GREEN makes `module_file` refuse an absolute literal.
10. Fix step, drift round (drift-3; test `reach_query::test_code_paths`): the RED adds a case where
    `src/util.rs`, declared by `mod util;` in `src/main.rs` and below a `#[cfg(test)] mod` of `src/lib.rs`,
    as PATH gets no `unit` line; the GREEN makes `path_test_lines` consult the test code files.
11. Fix step, code review round 2 (XR2-1, XR2-11; test `reach_query::test_code_edges`): the RED adds a
    case where `src/util.rs` (code through `src/main.rs`, under `#[cfg(test)] mod util;` of `src/lib.rs`)
    uses `crate::s` in code and in its own test module, so `q impact src/s.rs` keeps `dependent
    src/util.rs` and prints no `unit src/util.rs`; the GREEN makes `test_code_reaches` and
    `path_test_lines` take only test code files as sources and corrects the doc comment of `tests()`.
12. Fix step, code review round 2 (XR2-2; test `reach_query::own_binary_mentions`): the RED changes the
    fixture so that a `$package` form in a file of the module tree of a root of `my-tool` (included by
    `#[path]` from package `shared`) makes the root a `system` test of `my-tool`, and adds the reach case:
    the form in `shared/src/lib.rs`, reached by `shared::x()`, does not; the GREEN matches `$package` with
    the package of the root for module tree files and with the holding file's package for reach files,
    and corrects the doc comment of `is_system_test`; its message says `spec change: AC-9, $package of a
    module tree file is the root's package`.
13. Fix step, code review round 2 (CR2-2, XR2-5; test `reach_query::test_code_path_kinds`): a coverage
    commit with a new test, as the Test plan row Test code path kinds says; the existing tests stay as
    they are (agent, 2026-12-03: a coverage commit adds tests and changes none).
14. Fix step, code review round 2 (XR2-4, CR2-4; test `reach_query::path_module_misses`): a coverage
    commit with a new test, as the row Path module misses says. If a case fails, a GREEN fixes it.
15. Fix step, code review round 2 (XR2-3; test `tests_query::bin_helper_files`): a coverage commit with a
    new test, as the row Binary helper files says; the stale comment of `bin_folder_main` (its module
    file is in its reach) stays for the close and is listed there.
16. Fix step, code review round 3 (XR3-1; test `reach_query::test_code_edges`): the RED adds `pub use
    s::k;` to `src/lib.rs` of the fixture, so `src/lib.rs` reaches `src/s.rs` and the answer keeps
    `dependent src/util.rs` and prints no `unit src/util.rs`; the GREEN gives the module file of a
    `#[cfg(test)] mod x;` a `unit` line only when it is a test code file (a code file stays a dependent).

After step 5 and at HEAD, before code review, the orchestrator runs the stand of promise item 8 and
records it in Review; a true test it finds lost goes to the Summary (Decisions, SR1-6).

## Review

**Stand of promise item 8 (2026-12-03).** Three binaries on the tree of this branch at 8e02767, each
after `rm -rf .stapel/index`: main at 841bde7 (built from `git archive`), the branch after step 5
(44b5519) and HEAD. Line counts `q tests` / `q impact`:

| File | main 841bde7 | after step 5 | HEAD |
|---|---|---|---|
| `crates/stapel-core/src/time.rs` | 61 system, 5 test, 1 unit / +48 dependent | 59 system, 7 test, 1 unit / +47 dependent | 59 system, 7 test, 1 unit / +47 dependent |
| `crates/stapel-core/src/includes.rs` | 65 system, 1 test / +10 dependent | 65 system, 1 test / +9 dependent | the same |
| `crates/stapel-index/src/graph.rs` | 65 system, 1 test / +4 dependent | 65 system / +3 dependent | the same |
| `crates/stapel-cli/src/cargo.rs` | 65 system / +9 dependent | the same | the same |
| `crates/stapel-cli/src/out.rs` | 65 system / +5 dependent | the same | the same |

(The after-step-5 column ran on the tree of 44b5519; the main and HEAD columns ran on the same tree.
Design F-4 ran on the tree of main itself, which has one test root less (`reach_query.rs`), so its
`system` counts are one lower, drift-4.)
Each line that left the answer, checked by hand:

- `dependent crates/stapel-core/src/lib.rs` (time.rs, includes.rs) and `dependent
  crates/stapel-index/src/lib.rs` (graph.rs): those roots only declare the module; true removals.
- `test crates/stapel-cli/tests/grammar_load.rs` of graph.rs: the test names no item of `graph`; it
  reached graph.rs only through the `mod` edges of `stapel_index`; a true removal.
- `system` → `test` for `crates/stapel-cli/tests/attention.rs` and `hook_tokens.rs` on time.rs: they call
  `stapel_core::time::rfc3339` inside `json!`, a macro path; the kind is now the closer one.

Repeated at c83e928 after fix steps 9 to 15: the HEAD column holds line for line (XR2-8). No true test
was lost. The answer narrows little on this repository: 59–65 `system` lines remain for
every file the `stapel` binary uses, because each of them is reached by paths in code, and which
subcommand a system test runs is a non-goal (Frame). The gain shows on library files and in the
`dependent` lines of crate roots.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 2 | 6 | 7 | 0 | defer 2, patch 13 |
| spec-review | 2 | reviewer | 2 | 5 | 6 | 0 | defer 1, patch 12 |
| code-review | 1 | drift | 0 | 1 | 4 | 0 | defer 1, patch 4 |
| code-review | 2 | external, reviewer | 0 | 6 | 12 | 0 | defer 6, patch 12 |
| code-review | 3 | external, reviewer | 0 | 1 | 9 | 0 | defer 8, patch 2 |
| code-review | 4 | reviewer | 0 | 0 | 1 | 0 | patch 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 5932b58 | 2026-12-03T17:08:32Z | cached 11, pass 1 |
<!-- stapel:review:end -->

## Summary

`stapel q tests` and `stapel q impact` now follow only the code edges (`use` leaves and paths, also in
macro token trees); a `mod` item is no dependency. Test code (inline `#[cfg(test)]` modules and the files
below a `#[cfg(test)] mod x;`) gives `unit` lines, not `dependent` or `system` lines. A test root is a
test of the files its module tree and its reach hold; `#[path]` modules resolve; `$package` and
`cargo_bin_cmd!` count as binary mentions. On this repository the answer narrows little (the stand in
Review): 59 to 65 `system` lines remain, because the binary reaches most files by code paths, which is a
non-goal; no true test was lost.

Reviews: spec review 2 rounds, drift once, code review rounds 2 to 4 (round 1 is the drift import). Fix
steps 9 to 16 patched every HIGH and MEDIUM finding inside the promise except CR2-1.

Decisions by the agent, for the person to overrule:
- 2026-12-03: the fix steps 13 to 15 add new tests instead of changing old ones, since a coverage commit
  changes no test (`test_code_path_kinds`, `path_module_misses`, `bin_helper_files`).
- 2026-12-03: CR2-1 (a file entered only by `mod helper;` inside an inline test module) is deferred: the
  Frame does not promise a `mod x;` inside an inline test module.

Deferred, outside the promise (proposals for a later ticket):
- SR1-11: `#[cfg(test)] use`, `#[cfg(test)] fn` and `cfg(all(test, ..))` modules still give code edges.
- SR1-14, CR2-6: a test-reaching file adds all its `unit` lines, also of test modules that do not touch S.
- SR2-5 (MEDIUM): a root whose module-tree file uses S but never calls into it is no test of S.
- drift-2, CR2-7: `$package` is also taken for `cargo_bin!(env!(..))` and with white space inside `env!(`.
- XR2-9: integration tests build with `--cfg test`, so `#[cfg(test)]` code in `tests/*.rs` is classed as
  test code.

Deferred, inside the promise (LOW, except CR2-1):
- CR2-1 (MEDIUM): see the decision above.
- CR2-3: a crate root that a file also declares under `#[cfg(test)] #[path]` is classed as test code.
- XR2-10, CR3-2: `test_code_files` seeds every undeclared file as code; `module_tree` is computed again in
  loops (no time was measured for it).
- CR3-1, XR3-3: the negative AC-9 case `tests/r.rs` has no positive anchor that it reaches
  `shared/src/lib.rs`.
- CR3-3, XR3-4: the comment of the STP-49 test `bin_folder_main` ("its module file is in its reach") is
  false since step 4.
- CR3-4: `old_index_rebuilt` proves a rebuild only from extractor 5, not from 6.
- XR3-5: the step-11 filter of `path_test_lines` has no test.
- XR3-6: no macro path in a test code file is tested; only in an inline test module.
