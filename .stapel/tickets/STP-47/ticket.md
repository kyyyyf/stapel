# STP-47 — The import graph and stapel q refs

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2; the draft `.stapel/features/structural-index.md`, ticket 2 of
its Breakdown (R6, R11 for `refs`, the import graph of R8); six findings deferred at the close of STP-44:
SR2-11, DR2-3 and XR2-2, SR1-15, XR2-4, DR2-4, CR2-3.

### Frame

**Problem.** An agent finds the places that name a function by grepping, which also hits comments and
strings. Ticket 3 (`impact`) needs a graph of which Rust file uses which. STP-44 left six small defects of
the grammar loader and the index.

**Plan item:** 5.2.

**Risk tags:** `interface` (the command `stapel q refs`, its lines and exit codes, three new refusal
lines), `data` (the index file gains references and imports; the grammar record changes its name).

**Non-goals.** `stapel q tests` and `stapel q impact` (ticket 3); a query that prints the import graph;
languages other than Rust; type or trait resolution; items 5.3 and 5.5; the STP-44 findings DR1-6, XR2-5
and XR2-6; a fallback folder for a blocked grammar folder; removal of old records and libraries.

**Promise (closed list).**

1. Refs: `stapel q refs NAME` prints one line `path:line text` for each source line that holds a
   reference named exactly NAME, in path and line order, where `text` is the line without its leading and
   trailing white space; with `--json` the same data as one JSON array. A reference is an identifier, type
   name, field name, or a name in a macro's token tree, outside comments and string literals, that is not
   the name of a definition of STP-44. None found: exit 1. The freshness, library and file rules of
   `stapel q symbol` (STP-44 items 3 to 5) apply.
2. Import graph: the index stores, for each Rust file, the indexed Rust files it uses: the module file of
   each `mod name;`, and the module file that each path starting with `crate`, `self`, `super`, the
   library name of a workspace package (also after `::`) or the name of a child module resolves to, in a
   `use` declaration or in code outside a macro's token tree. The module tree follows the file layout of
   Cargo (`src/lib.rs`, `src/main.rs`, `src/bin/`, `tests/`, `benches/`, `examples/`, each with
   `<n>.rs` and `<n>/main.rs` where Cargo finds them, `build.rs`; `name.rs` and `name/mod.rs`); its walk
   enters each file at most once per crate root, so it ends. The graph is true for the working tree at each
   query, also when only another file or a `Cargo.toml` changed.
3. Query once: the built-in query compiles once per run; a query that does not compile against the loaded
   library refuses the library with the refused line of STP-44, naming the reason (DR2-3, XR2-2, CR2-3).
4. Record: the grammar record is keyed by the pinned grammar version too, so that two worktrees of one
   stapel version with different pins do not replace each other's record (SR2-11).
5. Blocked write: when `stapel grammar build` cannot make, write or rename the grammar folder or a path in
   it, it names that path and says to run the command outside the sandbox (`! stapel grammar build`), exit 1 (SR1-15).
6. Not a working tree: `stapel grammar build` in a bare repository or inside the `.git` folder prints
   `stapel: not a git working tree`, exit 1, as `stapel index` does (XR2-4).
7. Removed count: after a stamp rebuild of STP-44 AC-10, the `index:` line counts the files that left the
   list too (DR2-4).

Not promised: what STP-44 did not promise; `#[path]` attributes and modules made by macros; `extern crate`
renames and the `package` key of a dependency; a path through a re-export (`pub use`) or a glob beyond the
module it names; a name made by a macro (`concat_idents!`, `paste!`); raw identifiers (`r#name`) matched
by their bare name; packages outside the git working tree; paths inside a macro's token tree
(`assert_eq!(crate::a::f(), 1)`: no edge); a size or time bound of the index (measured at the stand, as
the feature draft decided).

**Prior art.** STP-44 (index, loader, `stapel q symbol`, `crates/stapel-cli/src/index.rs`,
`crates/stapel-index/src/lib.rs`); the `tags.scm` reference captures of tree-sitter grammars; the module
resolution of `rust-analyzer` (file layout only).

**Size.** About 700 source and 900 test lines; about 15 Plan steps, over 12 by the person's choice.
Route: full, auto (risk tags).

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-11-28: Decision (order, the human): plan item 5.2d is taken after the rest of 5.2; the plan says so
  (ledger 2026-11-28).
- 2026-11-28: Decision (scope, the human): refs, the import graph and the six findings in one ticket,
  though it is over 12 Plan steps. Rejected (recommended): the import graph moved to ticket 3; the six
  findings as ticket 2a.
- 2026-11-28: Decision (match, the human, recommended): every name equal to NAME outside comments, strings
  and definitions. Rejected: only in files that define NAME or name it in a `use`.
- 2026-11-28: Decision (output, the human, recommended): `path:line text`, one line per source line.
  Rejected: `path:line`; `path:line:column`.
- 2026-11-28: Decision (SR1-15, the human, recommended): a clear message. Rejected: a fallback folder in the
  worktree.
- 2026-11-28: Decision (workspace, agent): the graph resolves paths between the packages of one workspace,
  because ticket 3 must list the files of `stapel-cli` that depend on a file of `stapel-core`; this answers
  the draft's open question.
- 2026-11-28: Decision (graph output, agent): the graph has no query of its own in this ticket; its tests
  read the `imports` of `.stapel/index/index.json`, the store that ticket 3 reads.
- 2026-11-28, Decision (spec review round 1, agent): a child module wins over a library name of the same
  name, and a library name of two packages gives no start, because rustc resolves the module first and a
  guess between two packages would change with the file order (SR1-7).
- 2026-11-28, Decision (spec review round 1, agent): the text of a reference line is cut after 200
  characters, so a one-line generated file does not flood the answer (SR1-10).
- 2026-11-28, Decision (spec review round 1, agent): paths inside macro token trees stay outside the
  promise; widening it is listed in the Summary for the person (SR1-11, deferred).
- 2026-11-28, Decision (spec review round 2, agent): the walk enters each file at most once per crate root,
  the first way in path order, so `#[cfg]` twins and diamonds of `mod` declarations stay bounded; a `mod`
  not walked again still gives its edge (SR2-1, SR2-7).
- 2026-11-28, Decision (spec review round 2, agent): the index stamp holds an `extractor` number, so a
  change of the tree walk rebuilds the index without a change of the query file (SR2-2).
- 2026-11-28, Decision (spec review round 2, agent): attribute tokens, enum variants, fields and locals
  stay references, as the person chose; narrowing it is listed in the Summary (SR2-12, deferred).

## Spec

Terms (the other terms are those of STP-44: file list, indexed file, Rust candidate, query, library line,
path order, index stamp, grammar folder, record):

- **Query**: `stapel index`, `stapel q symbol` or `stapel q refs`.
- **Reference**: a node of kind `identifier`, `type_identifier`, `field_identifier` or
  `shorthand_field_identifier` in the parse of an indexed Rust file, also inside a macro's token tree, that
  is not the name node of a definition (STP-44 AC-13) and not the name of a lifetime or a label (`'static`,
  `'outer`). Comments and string literals hold no such node.
- **Reference line**: `<path>:<line> <text>`, where `<text>` is that source line of the file with bytes
  that are not UTF-8 replaced by `�`, then without its leading and trailing spaces, tabs and `\r`, then,
  when it is longer than 200 characters, its first 200 characters and `…` (a text of exactly 200 is
  whole); a stored line past the end of the file as it is read gives no line.
- **Record**: `rust-<pinned version>.json` in the grammar folder (was `rust.json`), with the same fields.
- **Package**: a `Cargo.toml` of the file list, read as TOML, with a `[package]` table whose `name` is a
  string; its **library name** is the string `[lib] name`, else the package name with `-` as `_`; its
  folder is the folder of the `Cargo.toml`. Only a package with a library root has a library name for the
  Start rule.
- **Crate root**: an indexed file at one of these places of a package folder: `src/lib.rs` (the **library
  root**), `src/main.rs`, `build.rs`, and `<n>.rs` and `<n>/main.rs` in each of `src/bin/`, `tests/`,
  `benches/` and `examples/`.
- **Module**: a crate root, a module file, or an inline module (`mod x { … }`) inside one; a module has a
  **file** and a chain of inline module names in that file. The **module folder** of a file is its folder
  when it is a crate root or is named `mod.rs`, else its folder joined with its name without `.rs`.
- **Module file** of `mod x;` in a file at inline chain `m1::…::mk`: `<module folder>/m1/…/mk/x.rs` when it is
  an indexed file, else `<module folder>/m1/…/mk/x/mod.rs` when that is one, else none.
- **Module tree**: the modules reached from every crate root through `mod` declarations, walked in path
  order; per crate root a file is entered at most once, the first way it is reached, so a file reached
  from two roots has a module for each root, and a `mod` declaration whose module file was already
  entered from that root (`mod main;` in `src/main.rs`, `mod lib;` in `src/main.rs` with `mod main;` in
  `src/lib.rs`, `mod mod;` in a `mod.rs`) is not walked again; the walk ends.
- **Path**: a leaf of a `use` declaration (each leaf of a use tree with its prefix; `self` in a list names
  the prefix; `*` and `as` keep their prefix), or the outermost `scoped_identifier` or
  `scoped_type_identifier` in code outside a `use` declaration and outside a visibility (`pub(in a::b)`),
  as its segments.
- **Start** of a path in a module, the first rule that fits: `crate` gives the crate root; `self` the
  module; each `super`, also after `self` or `super`, the parent module (none above a crate root); a
  leading `::` followed by a library
  name gives that library root, followed by anything else no start; the name of a child module of the
  module (a `mod x;` with a module file, or an inline `mod x { }`) gives that child; a library name that
  exactly one package has gives
  its library root; a library name of two or more packages gives no start. Any other first segment gives
  no start.
- **Target** of a path: from its start, each next segment that names a child module (as in Start) moves to
  it, and the first segment that does not ends the walk; the target is the file of the last module
  reached.
- **Imports** of a file: the module files of all its `mod` declarations, also those the walk does not
  enter again, and the targets of its paths, for every module of the file in the module tree, without the file itself, sorted in path order and without
  repeats; stored as `files.<path>.imports` in `.stapel/index/index.json`. A file outside the module tree
  has only the module files of its `mod` declarations.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel q refs NAME` runs THE it prints one reference line for each source line that holds a reference named exactly NAME, in path order (STP-44) then line order, with the path relative to the top of the tree; a line with only the name of a definition prints nothing, a line `fn f() { f() }` prints once; a line of 300 characters prints its first 200 and `…`. | `refs_query::refs_text` |
| AC-2 | WHEN a Rust file names NAME as a call, a path segment, a type, a field access, a struct field shorthand, a `use` leaf or a token of a macro's arguments (`say!("{}", NAME)`) THE that line is a reference line; IF NAME stands only in a line comment, a block or doc comment or a string literal THEN that line is not one. | `grammar_load::reference_kinds` |
| AC-3 | WHEN `stapel q refs NAME --json` runs THE it prints one JSON array of objects `{"path","line","text"}` with the data and order of AC-1; `[]` after a library line with nothing found. | `refs_query::refs_json` |
| AC-4 | IF no reference has the name and no library line was printed THEN `stapel q refs` prints `stapel: no reference to <NAME>` on standard error and exits 1, with no standard output (`--json` too); after a library line it prints no such message and exits 2, as `stapel q symbol` does (STP-44 AC-4, AC-15); `stapel q refs -- -x` looks for `-x`. | `refs_query::refs_not_found` |
| AC-5 | WHEN a file of the list was changed, added or removed since the last query THE `stapel q refs` re-parses and prints the `index:` line as `stapel q symbol` does (STP-44 AC-9), and answers with the lines and texts of the files as they are now. | `refs_query::refs_see_edits` |
| AC-6 | WHEN a file declares `mod x;`, at its top or inside an inline module THE its imports hold the module file of `x` (`x.rs` before `x/mod.rs`), for a crate root (also `tests/<n>/main.rs`), a `mod.rs` and another file; `mod x { … }` and a `mod x;` with no module file add nothing; a `mod` whose module file the walk already entered still adds that file unless it is the file itself, is not walked again, and the query ends. | `import_graph::mod_declarations` |
| AC-7 | WHEN a path of a file starts with `crate`, `self`, `super` or `::` THE its imports hold the path's target: `crate::a::b::f` gives `a/b.rs`, `crate::Foo` the crate root, `super::x` in `a/b.rs` gives `a/x.rs` or `a.rs`; `use super::*` in `mod tests { }` of `a.rs` gives no edge; a path in code counts as one in `use`. | `import_graph::crate_paths` |
| AC-8 | WHEN a path starts with the name of a child module of the file's module (`use fail::Fail` in `main.rs` after `mod fail;`, `cli::run()` in code) THE its imports hold the path's target; a first segment that names no child module, package or keyword (`std::fs`, `String::from`) adds nothing. | `import_graph::relative_paths` |
| AC-9 | WHEN a path starts with the library name of a package of the file list THE its imports hold the target in that package, from its `src/lib.rs`: `stapel_core::config::load` gives `crates/stapel-core/src/config.rs`; the name from `[lib] name` wins over the package name; a test file of the package reaches its own library; a package with no `src/lib.rs`, a `Cargo.toml` that is not TOML or has no `[package]`, and a library name of two packages give no start; a child module of the same name wins. | `import_graph::workspace_paths` |
| AC-10 | WHEN a `use` declaration holds a tree (`use crate::{a::{b, c as d}, e::*, f::{self}}`) THE the parse gives one path per leaf with its prefix: `crate::a::b`, `crate::a::c`, `crate::e`, `crate::f`; the paths of a file come with their inline module chain. | `grammar_load::use_trees` |
| AC-11 | WHEN, with a file unchanged, another file is added or removed THE the next query stores the imports of the tree as it is now. | `import_graph::graph_follows_the_tree` |
| AC-12 | WHEN a file is reached from two crate roots (`tests/common/mod.rs` from `tests/a.rs` and `tests/b.rs`) THE its imports join the targets of both modules. | `import_graph::shared_files` |
| AC-13 | IF the built-in query does not compile against a loaded library THEN `Grammar::new` of `stapel-index` gives the reason `query does not compile: <error>`, which a query prints as the refused library line of STP-44 AC-5 (checked after the ABI). | `grammar_load::query_refusal_reason` |
| AC-14 | WHEN `stapel grammar build` runs THE it writes the record `rust-<pinned>.json` and leaves a record of another version (`rust-0.0.1.json`, `rust.json`) as it is; a query reads only the record of the pinned version, so a folder with only another record gives the missing line. | `grammar_build::record_keyed_by_pin` |
| AC-15 | IF `stapel grammar build` fails to make, write or rename `<common folder>/stapel/grammars/` or a path in it THEN it prints `stapel: cannot <verb> <path>: <error>; run stapel grammar build outside the sandbox (! stapel grammar build)`, `<verb>` being `make`, `write` or `replace`, exits 1 and leaves no build folder; a write failure of `stapel index` keeps its message with no hint. | `grammar_build::blocked_grammar_folder` |
| AC-16 | IF `stapel grammar build`, `stapel index`, `stapel q symbol` or `stapel q refs` runs in a bare repository or inside the `.git` folder of a working tree THEN it prints `stapel: not a git working tree` and exits 1, and writes nothing into the common folder. | `index_query::bare_and_git_folder_refused` |
| AC-17 | WHEN the index stamp differs from that of the running `stapel` and files left the list since the last query THE the `index:` line counts those files in `<r>` (STP-44 AC-9, AC-10). | `index_query::removed_after_a_stamp_rebuild` |
| AC-18 | WHEN the library of the pinned version parses `crates/stapel-cli/tests/data/grammar/sample.rs` THE the references found equal `sample.refs.expected`; WHEN it parses `paths.rs` of that folder THE the `mod` declarations, inline modules and paths found equal `paths.expected`. | `grammar_load::sample_refs`, `grammar_load::sample_paths` |
| AC-19 | WHEN a file is outside the module tree THE its imports hold only the module files of its `mod` declarations. | `import_graph::unreached_files` |
| AC-20 | WHEN, with a file unchanged, a `Cargo.toml` changes its package or library name THE the next query stores the imports that the new names give. | `import_graph::graph_follows_cargo_toml` |
| AC-21 | WHEN the stored index has another `extractor` number than the running `stapel`, with the same stapel version and query file THE the next query parses every indexed file and its `index:` line counts them. | `index_query::rebuilds_on_extractor_change` |

### Guarantees

- **Promised:** the Frame's promise items: item 1 by AC-1 to AC-5; item 2 by AC-6 to AC-12, AC-19 and AC-20; item 3 by
  AC-13; item 4 by AC-14; item 5 by AC-15; item 6 by AC-16; item 7 by AC-17; the stamp of STP-44 item 5 by AC-21; the sample of STP-44 item 10
  by AC-18. Unchanged: the lines and exit codes of `stapel index`, `stapel q symbol` and `stapel grammar
  build` of STP-44 other than the record name; `stapel check`, `stapel next` and the hook do not read the
  index.
- **Not promised:** the Frame's list (a path in a macro's token tree gives no edge, its names are still
  references; no size or time bound); a file of the list that is not indexed (over 1 MB, a symlink,
  unreadable) holds no `mod` declarations, so the modules below it fall out of the tree; a module file
  whose name differs from the `mod` name only in letter case (found on macOS, not on Linux); a path whose first segment is a type or an enum (`Self::new`, `Kind::A`): no edge unless it
  names a child module; Cargo targets with an explicit `path`, `autobins = false` and the like; edition 2015
  paths; a `Cargo.toml` outside the file list; two references of NAME on one line in no further order; the
  text of a line that changes between the hash and the read of one query; the hint of AC-15 for the cargo
  lock folder in `~/.cache/stapel` (its message stays as STP-42 made it).

**Author self-check (item 7).** Done on 2026-11-28: each promise item maps to a criterion; the node kinds
of AC-2 and the use tree kinds of AC-10 come from `node-types.json` of `tree-sitter-rust` 0.24.2 (F-6);
AC-15 is reached by a grammar folder of mode 555, which a test can make (the test returns early, passing,
when it runs as root, where the mode does not stop a write); AC-13 has no CLI test, because no library of
another grammar exists in the tests (Review Focus); the old tests that read `rust.json` change in the RED
of step 2 with a `history:` line; `sample.rs` and `sample.expected` do not change, the module items have
their own sample `paths.rs`; the module tree walk enters each file at most once per root, so it ends and
is bounded by files times roots (AC-6); steps 14 and 15 are coverage commits, because step 10 builds the
walk per root and computes the imports at every query.

## Test plan

Integration tests in `crates/stapel-cli/tests/`: new files `refs_query.rs` and `import_graph.rs`; new tests
in `grammar_load.rs`, `grammar_build.rs` and `index_query.rs`; data `sample.refs.expected`,
`paths.rs` and `paths.expected` in `crates/stapel-cli/tests/data/grammar/`. The
library comes from the dev-dependency as in STP-44; no test runs a nested cargo build. Light tests:
`stapel cargo test -j 4 -p stapel-cli --test refs_query -- --test-threads=4` (and `--test import_graph`,
`--test grammar_load`, `--test grammar_build`, `--test index_query`); before each GREEN also `--test
ticket_drift` and `--test fixtures` (the private-data test).

| Category | Cases | Tests |
|---|---|---|
| Refs text | `B.rs` and `a.rs` (byte order), a nested folder, a definition line alone, `fn f() { f() }`, two refs on one line, a name that is a prefix of another, an indented line with a trailing space, a line of 300 characters | `refs_query::refs_text` |
| Reference kinds | a call, `a::NAME`, a type, `x.NAME`, `S { NAME }`, `use a::NAME`, `say!("{}", NAME)`; `// NAME`, `/* NAME */`, `/// NAME`, `"NAME"`, `r"NAME"` | `grammar_load::reference_kinds` |
| Refs JSON | the Refs text fixture: the array equals the text lines field by field; after a missing library: `[]`, exit 2 | `refs_query::refs_json` |
| Refs not found | a name with no reference, a name that is only defined: the message, exit 1, no output, also with `--json`; the record removed: no message, exit 2; `-- -x` with a file naming `x` only: exit 1; an empty NAME `""`: `stapel: no reference to `, exit 1 | `refs_query::refs_not_found` |
| Refs freshness | change a line, add a file, remove a file outside stapel: the next `q refs` shows each and prints the `index:` line | `refs_query::refs_see_edits` |
| Mod | `mod x;` in `src/lib.rs`, in `src/a/mod.rs`, in `src/b.rs` (`src/b/x.rs`), in `mod inner { mod y; }` (`src/inner/y.rs`); `x.rs` and `x/mod.rs` both present; an inline `mod z { }`; `mod gone;`; `tests/it/main.rs` with `mod helpers;`; `mod main;` in `src/main.rs`; `mod lib;` in `src/main.rs` with `mod main;` in `src/lib.rs`; `mod mod;` in a `mod.rs`: the query exits 0, the imports of `src/lib.rs` hold `src/main.rs` and those of `src/main.rs` hold `src/lib.rs`, no file holds itself; `mod lib;` in `src/main.rs` with `mod x;` in `src/lib.rs` and both `src/x.rs` and `src/lib/x.rs`: only `src/x.rs`; `[[bin]] path = "src/cli.rs"` with `mod args;` in `src/cli.rs`: `src/cli/args.rs`, not `src/args.rs`; a symlink `src/s.rs` for `mod s;`: no edge, exit 0 | `import_graph::mod_declarations` |
| Crate paths | `crate::a::b::f`, `crate::Foo`, `self::c`, `super::x` from `a/b.rs`, `super::super` above a root, `self::super::x`, `::std::fs`, `::a::f` with a child module `a` (no edge), `pub(in crate::a) fn`, `use super::*` in an inline `mod tests`, a path in code and in a struct expression | `import_graph::crate_paths` |
| Child paths | `use fail::Fail` and `cli::run()` after `mod fail; mod cli;`; `std::fs::read`, `String::from`, `Self::new`; `gone::f` after `mod gone;` with no file (no edge); `fail::Kind::A` (target `fail.rs`) | `import_graph::relative_paths` |
| Workspace | two packages `pkg-a` (with `src/lib.rs`) and `pkg-b` using `pkg_a::m::f`; a `[lib] name = "other"`; `pkg-a/tests/t.rs` using `pkg_a::m`; a virtual root `Cargo.toml`; a package with only `src/main.rs`; a `Cargo.toml` that is not TOML; two packages `dup` under `dup/` and `fixtures/dup/` (one library name: no edge); `mod pkg_a;` next to the package `pkg-a` (the child module wins); a bin-only package `pkg-c` and a lib package with the library name `pkg_c` (one library: an edge) | `import_graph::workspace_paths` |
| Use trees | the tree of AC-10, `use a as b;`, `use crate::{self as c};`, nested lists three deep | `grammar_load::use_trees` |
| Graph freshness | add `src/x.rs` for an existing `mod x;`; remove it; a second query with no change stores the same imports | `import_graph::graph_follows_the_tree` |
| Cargo.toml change | rename a package; set its `[lib] name`; the importing file unchanged | `import_graph::graph_follows_cargo_toml` |
| Shared | `tests/common/mod.rs` used by `tests/a.rs` and `tests/b.rs` with `super::` paths | `import_graph::shared_files` |
| Unreached | a file `src/loose.rs` that no `mod` names, with `mod q;` and `crate::x` | `import_graph::unreached_files` |
| Query refusal | `Grammar::new` with the built-in query gives a grammar; `Grammar::with_query` naming a node the grammar has not: the reason `query does not compile: …` | `grammar_load::query_refusal_reason` |
| Record | a build writes `rust-<pinned>.json`; `rust.json` and `rust-0.0.1.json` stay byte for byte; with only `rust-0.0.1.json`, a query prints the missing line, exit 2 | `grammar_build::record_keyed_by_pin` |
| Blocked write | `<common>/stapel/grammars` of mode 555: the message names it, exit 1, no build folder; the version folder of mode 555 (`cannot write` the library); the record path `rust-<pinned>.json` made a folder (`cannot replace`); `.stapel/index` of mode 555 for `stapel index`: no hint; as root: returns early | `grammar_build::blocked_grammar_folder` |
| Bare and `.git` | the four commands in a bare clone and in `.git` of a working tree: the message, exit 1, no `stapel/` folder made in the common folder | `index_query::bare_and_git_folder_refused` |
| Removed after rebuild | an index of another stapel version, one file removed: `index: <n> parsed, 1 removed` | `index_query::removed_after_a_stamp_rebuild` |
| Extractor change | an index whose `extractor` differs from that of the running `stapel`, the query file unchanged: `index: <n> parsed, 0 removed` | `index_query::rebuilds_on_extractor_change` |
| Sample | `sample.rs` as it is against `sample.refs.expected`; `paths.rs` with `mod` declarations, inline modules, use trees and paths in code against `paths.expected` | `grammar_load::sample_refs`, `grammar_load::sample_paths` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `NAME` of `stapel q refs` | string | one character / any | no reference: exit 1 | a name starting with `-` is a usage error (exit 2) unless after `--` | exact, case-sensitive | `refs_query::refs_not_found` |
| `--json` of `stapel q refs` | flag | — | absent: text | — | — | `refs_query::refs_json` |
| a Rust file's references, `mod` declarations and paths | bytes | 0 bytes / 1,048,576 bytes | no reference, no import | syntax errors: what the parse finds | exact names | `grammar_load::reference_kinds`, `grammar_load::use_trees` |
| a `Cargo.toml` of the file list | TOML | — | no `[package]`: not a package | not TOML or unreadable: not a package | exact names, `-` as `_` | `import_graph::workspace_paths` |
| the record `rust-<pinned>.json` | JSON | — | missing: the missing line | as STP-44 | exact | `grammar_build::record_keyed_by_pin` |
| the index in `.stapel/index/` | JSON | — | missing: built | another stamp: rebuilt, removed files counted | exact | `index_query::removed_after_a_stamp_rebuild` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | a bare repository; the `.git` folder of a working tree | refused, exit 1 | `index_query::bare_and_git_folder_refused` |
| git | the other dimensions of STP-44 (worktrees, dirty tree, path names, configuration) | as STP-44 | the tests of STP-44 |
| cargo | a virtual workspace manifest; members in nested folders | every `Cargo.toml` of the file list is read; no `[package]`: not a package | `import_graph::workspace_paths` |
| cargo | `[lib] name`; a package name with `-` | handled | `import_graph::workspace_paths` |
| cargo | explicit target paths (`[lib] path`, `[[bin]] path`, `[[test]] path`), `autobins = false`, renamed dependencies, `extern crate … as` | not promised | — |
| rustc | edition 2015 paths; `#[path]`; modules made by macros; `include!` | not promised | — |
| os | a symlinked module file | skipped (STP-44), so its `mod` gives no edge | `import_graph::mod_declarations` |
| os | case-insensitive file systems | not promised | — |
| os | tests run as root (mode 555 does not stop writes) | the blocked-write test returns early | `grammar_build::blocked_grammar_folder` |
| os | a grammar folder that is not writable | the message of AC-15, exit 1 | `grammar_build::blocked_grammar_folder` |
| claude-code | a sandbox that blocks writes into the common git folder from a worktree | the message of AC-15; the person runs `! stapel grammar build` | `grammar_build::blocked_grammar_folder` |

**Review Focus:** the CLI path of the query refusal of AC-13 (no library of another grammar exists in the
tests; the library test gives the reason and the code review checks that `load` maps it to the refused
line); a `mod` cycle longer than two files (the Terms rule ends it, tests have two); one file named by two `mod` declarations of one root (a module for each way, AC-12 covers two roots); the size of `index.json` on this repository with references stored, and the query time (the stand
records both); a reference that is a raw identifier (`r#type`, not promised as its bare name); a path
segment that is both a child module and a type of the same name (the module wins, no test).

## Design

### Facts

- F-1: `crates/stapel-index/src/lib.rs` (STP-44): `extract(&Adapter, &Library, &[u8])` compiles the query on
  each call (CR2-3); `crates/stapel-cli/src/index.rs` `load` probes the ABI by an `extract` of an empty
  source and refuses only on one error text (DR2-3, XR2-2).
- F-2: `crates/stapel-cli/src/grammar.rs` `build` finds the folder only through `git rev-parse
  --git-common-dir`, which succeeds in a bare repository and inside `.git` (XR2-4); its write errors are
  `cannot make <path>: <error>` and `cannot write <path>: <error>` with no hint (SR1-15); the record is
  `rust.json` (SR2-11).
- F-3: `index.rs` `previous` returns an empty map when the stamp differs, so `removed` is 0 then (DR2-4).
- F-4: `index.rs` stores per file `sha256`, `errors` and `definitions`; the store is rewritten whole by
  each query through `grammar::write_replacing`.
- F-5: the ticket lint finds tests only in `crates/stapel-core/tests/` and `crates/stapel-cli/tests/`.
- F-6: `node-types.json` of `tree-sitter-rust` 0.24.2: `token_tree` holds `identifier`, `primitive_type`,
  `crate`, `self`, `super` and literals; `line_comment` and `block_comment` hold only `doc_comment`;
  `string_literal` and `raw_string_literal` hold only `string_content` and `escape_sequence`;
  `use_declaration.argument` is one of `identifier`, `scoped_identifier`, `scoped_use_list`, `use_list`,
  `use_as_clause`, `use_wildcard`, `crate`, `self`, `super`; `scoped_identifier.name` is `identifier` or
  `super`; `mod_item` has `name` and an optional `body`.
- F-7: `stapel-cli` has `toml` 0.9 only as a dev-dependency; `stapel-index` has no `toml`.

### Shape

- `stapel-index`: a `Grammar` (the library's language and the built-in query, compiled once by
  `Grammar::new(&Adapter, &Library) -> Result<Grammar, String>`, which runs `Parser::set_language` for the
  ABI and `Query::new` for the query; `Grammar::with_query` takes a query text for the test of AC-13);
  `extract(&Grammar, &[u8]) -> Extract { definitions, references, modules, has_errors }`, where
  `references` is a list of `(line, name)` and `modules` the `mod`, `inline` and `path` items of a tree
  walk, each with its inline chain. The query file `rust.scm` gains `@ref` captures for the four node kinds
  of Terms; the code drops a `@ref` whose start byte is that of a definition name.
- `stapel-index::graph` (new): `imports(files, packages) -> map path -> sorted paths`, a pure function over
  the stored `modules` of each file and the packages; it builds the module tree from the crate roots and
  resolves each path by the Terms.
- `stapel-cli/src/index.rs`: `load` returns a `Grammar`, or the refused line with the reason of
  `Grammar::new`; `build` stores per file `references` (name to lines) and `modules`, reads every `Cargo.toml`
  of the file list with `toml` (a new dependency of `stapel-index`), computes the imports at every query
  and stores them per file; `previous` returns the old file list apart from the reusable entries, so
  `removed` counts against it after a stamp rebuild; a new `refs(name, json)` next to `symbol`.
- The index stamp gains `extractor`, a number constant of `stapel-index` raised with each change of what
  `extract` stores; `previous` compares it with the stapel version and the query hash (SR2-2).
- The query is compiled once: `load` makes one `Grammar` per run and `build` passes it to every `extract`;
  `extract` has no query text to compile (CR2-3).
- `stapel-cli/src/grammar.rs`: `build` first calls the same `toplevel` as `stapel index`; every make,
  write and rename under the grammar folder goes through one error with the hint of AC-15, at the call
  sites in `grammar.rs`, not inside the shared `write_replacing`, so `stapel index` keeps its message;
  the record name is
  `rust-<pinned>.json`, and `index.rs` reads that name.
- `stapel-cli/src/main.rs`: `q refs NAME [--json]` next to `q symbol`.

### Decisions (before the build)

- 2026-11-28, agent: references are stored per file as name to lines, and the text of a line is read from
  the file at the answer, so the index does not store source text.
- 2026-11-28, agent: paths are stored raw per file (cached by the content hash) and resolved at every
  query, because a target depends on other files and on `Cargo.toml` (AC-11).
- 2026-11-28, agent: every outermost scoped path in code is stored, also `std::…`; the resolution drops
  the ones with no start, so a new package name needs no re-parse.
- 2026-11-28, agent: a module path segment that is also a type name resolves as a module; the graph is
  structural (plan item 5.5 makes it precise).
- 2026-11-28, agent: before code review the orchestrator runs `stapel grammar build`, `stapel q refs` on a
  function of `stapel-core` and `stapel index` in this repository as a stand, and records in Review the
  answer, the imports of `crates/stapel-cli/src/main.rs`, the size of `index.json` and the query time.

### Decisions (as built)

- Step 1 (8b1642c, 94c30b5): `Grammar::new` and `Grammar::with_query` check the ABI, then compile the
  query; `Library` holds its handle in an `Arc`, so a `Grammar` keeps the library mapped;
  `Library::Loaded` in `index.rs` holds the `Grammar`.
- Step 2 (7af5d35, 027b304): the tests find the record through a helper `record_file()` that takes the
  one `rust-*.json` of the folder.
- Step 3 (14d6297, 0e64d1a): `hinted_fail` adds the hint; a private `write_replacing_with` takes the error
  constructor; the public `write_replacing` is unchanged for `stapel index`.
- Step 4 (6f4dcdd, b761d54): `index::toplevel` is `pub(crate)`; `grammar build` calls it first.
- Step 5 (3a591b7, 9a768ba): `previous()` returns the old file list and a stamp-match flag; `removed`
  counts against the old list before a stamp mismatch clears it.
- Step 6 (1a5760b, 13957a6): `Extract::references` is a list of `(line, name)`. 2026-11-28, agent: an
  `identifier` inside a `lifetime` or a `label` is not a reference, because `'static` gave a reference
  `static`; the Terms say so.
- Step 7 (b76b925, 6ae42a3): `stapel_index::EXTRACTOR` (moved from the CLI, raised to 2); the index stores
  per file `references` as name to sorted distinct lines; the GREEN also added `--json`.
- Step 8 (acbe27a): a coverage commit; the Plan step says so.
- Step 9 (5e25180, 8d67717): `ModuleItem { line, kind, chain, path }` with kind `mod`, `inline`, `use` or
  `path`; the walk skips `token_tree` and `visibility_modifier`; the index stores `modules` per file;
  `EXTRACTOR` 3.
- Step 10 (1a29690, 6df125c): `crates/stapel-index/src/graph.rs` with `packages`, `crate_roots`,
  `lib_name` and `imports`; `toml` 0.9 in `stapel-index`; the imports are computed at every query and
  are not part of the cached entries.
- Step 11 (fea9659, d8a9f52): per crate root the module that declared each entered file; Start and Target
  as the Terms.
- Step 12 (3f10012, dd4d5f0): a leading `::` is stored as an empty first segment; `EXTRACTOR` 4.
- Step 13 (cbe465e, 584f966): `imports` walks every crate root first and resolves the paths in a second
  pass, so a library's module tree is known from every crate.
- Step 14 (280d479; 95b8e3f, 2488daf): 2026-11-28, agent: the Plan said coverage only; `unreached_files`
  failed, so a RED and a GREEN were added; the Plan step says so now.
- Step 15 (047d603): a coverage commit.
- Step 16 (166e533, d50c23b): the `mod` walk and the loop of files outside the tree skip a module file
  equal to the file itself (cr1-4, XR1-1); AC-6 says so.
- Step 17 (23f7615, 6ca3144): a file is a crate root for its module folder when it is any crate root of
  the package: `roots.contains` in the walk, `all_entered.contains_key` in `Tree::child`, whose keys are the
  crate roots (cr1-1). `super` in such a file still goes to the module that declared it in that walk
  (XR3-1, open LOW).
- Step 18 (1aca43f, 89f439d): `shown` trims only spaces, tabs and `\r` (cr1-5).
- Step 19 (9087fcf, a1a2da2): `packages` no longer reads `[lib] path` and `[[bin]] path`; only the layout
  places of the Terms are crate roots (XR2-1). 2026-12-01, agent: round 1 kept them as harmless
  (XR1-2, no-change); round 2 showed that after step 17 they changed the module tree of a promised root,
  so they were removed.
- 2026-11-28, agent: the builders of steps 1 and 2 edited test files with a Python script instead of the
  Edit tool; the content is the same; later briefs asked for Edit and Write only.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `refs_query::refs_text` |
| AC-2 | `grammar_load::reference_kinds` |
| AC-3 | `refs_query::refs_json` |
| AC-4 | `refs_query::refs_not_found` |
| AC-5 | `refs_query::refs_see_edits` |
| AC-6 | `import_graph::mod_declarations` |
| AC-7 | `import_graph::crate_paths` |
| AC-8 | `import_graph::relative_paths` |
| AC-9 | `import_graph::workspace_paths` |
| AC-10 | `grammar_load::use_trees` |
| AC-11 | `import_graph::graph_follows_the_tree` |
| AC-12 | `import_graph::shared_files` |
| AC-13 | `grammar_load::query_refusal_reason` |
| AC-14 | `grammar_build::record_keyed_by_pin` |
| AC-15 | `grammar_build::blocked_grammar_folder` |
| AC-16 | `index_query::bare_and_git_folder_refused` |
| AC-17 | `index_query::removed_after_a_stamp_rebuild` |
| AC-18 | `grammar_load::sample_refs`, `grammar_load::sample_paths` |
| AC-19 | `import_graph::unreached_files` |
| AC-20 | `import_graph::graph_follows_cargo_toml` |
| AC-21 | `index_query::rebuilds_on_extractor_change` |

## Plan

Route: full (tags `interface`, `data`), auto.

1. Query once (AC-13; test `grammar_load::query_refusal_reason`): the RED adds the test and moves
   `grammar_load::sample_symbols` and `grammar_load::all_kinds` to the `Grammar` API (a `history:` line);
   the GREEN adds `Grammar`, makes `extract` take it, and makes `load` refuse with its reason.
2. Record (AC-14; test `grammar_build::record_keyed_by_pin`): the RED adds the test and changes the
   helpers of `index_query.rs` and `grammar_build.rs` that read or write `rust.json` (a `history:` line);
   the GREEN renames the record.
3. Blocked write (AC-15; test `grammar_build::blocked_grammar_folder`): the RED adds the test; the GREEN
   adds the hint to every write error under the grammar folder.
4. Not a working tree (AC-16; test `index_query::bare_and_git_folder_refused`): the RED adds the test for
   the three commands of STP-44; the GREEN makes `grammar build` call `toplevel` first.
5. Removed after a rebuild and the extractor stamp (AC-17, AC-21; tests
   `index_query::removed_after_a_stamp_rebuild`, `index_query::rebuilds_on_extractor_change`): the RED adds
   the tests; the GREEN counts `removed` against the old file list and adds `extractor` to the stamp.
6. References in the parse (AC-2, AC-18; tests `grammar_load::reference_kinds`,
   `grammar_load::sample_refs`): the RED adds the tests and `sample.refs.expected` for `sample.rs` as it
   is; the GREEN adds the `@ref` captures and `Extract::references`.
7. Refs text (AC-1, AC-4; tests `refs_query::refs_text`, `refs_query::refs_not_found`): the RED adds the
   tests and `bare_and_git_folder_refused` gains `q refs` (a `history:` line); the GREEN stores the
   references, adds `stapel q refs` and raises `extractor`.
8. Refs JSON and freshness (AC-3, AC-5; tests `refs_query::refs_json`, `refs_query::refs_see_edits`):
   a coverage commit only, because the GREEN of step 7 already added `--json` and the re-parse.
9. Module items in the parse (AC-10, AC-18; tests `grammar_load::use_trees`, `grammar_load::sample_paths`):
   the RED adds the tests, `paths.rs` and `paths.expected`; the GREEN adds the tree walk,
   `Extract::modules` and raises `extractor`.
10. Mod declarations (AC-6; test `import_graph::mod_declarations`): the RED adds the test; the GREEN adds
    `graph::imports` with crate roots, packages from `Cargo.toml`, module files and the walk per root, and
    stores the imports computed at every query.
11. Crate paths (AC-7; test `import_graph::crate_paths`): the RED adds the test; the GREEN resolves
    `crate`, `self`, `super` and `::`.
12. Child module paths (AC-8; test `import_graph::relative_paths`): the RED adds the test; the GREEN
    resolves a first segment that names a child module.
13. Workspace paths (AC-9; test `import_graph::workspace_paths`): the RED adds the test; the GREEN resolves
    library names of packages.
14. Shared and unreached files (AC-12, AC-19; tests `import_graph::shared_files`,
    `import_graph::unreached_files`): a coverage commit for `shared_files`, because step 10 walks per
    root; a RED and a GREEN for `unreached_files`, because step 10 gave a file no root reaches no imports;
    the GREEN adds the module files of its `mod` declarations.
15. Freshness of the graph (AC-11, AC-20; tests `import_graph::graph_follows_the_tree`,
    `import_graph::graph_follows_cargo_toml`): a coverage commit only, because step 10 computes the imports
    at every query.
16. Fix: no self edge (cr1-4; AC-6; test `import_graph::mod_declarations`): the RED changes the
    test so that `mod main;` in `src/main.rs` and `mod mod;` in `src/a/mod.rs` add no edge to the file
    itself; the GREEN skips the file itself in the `mod` walk and in the loop of files outside the tree.
17. Fix: module folder of an entered crate root (cr1-1; AC-6; test
    `import_graph::mod_declarations`): the RED adds a package whose `src/main.rs` has `mod lib;` and whose
    `src/lib.rs` has `mod x;`, with `src/x.rs` and `src/lib/x.rs`, and wants only the edge to `src/x.rs`;
    the GREEN takes the module folder of any crate root of the package as its own folder.
18. Fix: the trim of a reference line (cr1-5; AC-1; test `refs_query::refs_text`): the RED adds a
    line that starts with a no-break space and wants it kept; the GREEN trims only spaces, tabs and `\r`.
19. Fix: only the layout places are crate roots (XR2-1; AC-6; test `import_graph::mod_declarations`): the
    RED adds a package with `[[bin]] name = "cli"`, `path = "src/cli.rs"`, `mod cli;` in `src/main.rs`,
    `mod args;` in `src/cli.rs`, and `src/cli/args.rs` and `src/args.rs`, and wants only the edge to
    `src/cli/args.rs`; it also adds a path `x::g()` in `src/lib.rs`, the crate root entered by `mod lib;`; the
    GREEN stops reading `[lib] path` and `[[bin]] path` as crate roots and fixes the doc comment of `shown`.

## Review

Stand, 2026-12-01, the debug binary of bf09489 in this repository:

- `stapel grammar build`: `built: rust 0.24.2 …/grammars/0.1.0/rust-efb5782f36c1ad27.dylib`, 6.6 s.
- `stapel index`: `rust: 149 files, 3638 symbols`, `skipped: 359 files`, `syntax errors: 0 files`, 4.0 s;
  `.stapel/index/index.json` is 1 471 545 bytes.
- `stapel q refs cached_from`: one line, `crates/stapel-cli/src/check.rs:762 cached_from(`, 0.47 s;
  `stapel q refs Grammar`: 18 lines.
- Imports of `crates/stapel-cli/src/main.rs`: the 26 module files of its `mod` declarations and
  `crates/stapel-lsp/src/lib.rs` (from the path `stapel_lsp::run()`); it names no other library.

Check: the head check ran out of the 9000 s limit twice with no failing test (the suite alone takes
4500–6200 s, CK2-1 of STP-45); a check at the level `steps` passed, then the head check passed with the
13 steps cached (suite 6191 s).

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 1 | 6 | 6 | 0 | defer 1, patch 12 |
| spec-review | 2 | reviewer | 0 | 6 | 6 | 0 | defer 1, patch 11 |
| code-review | 1 | drift, external, reviewer | 0 | 6 | 13 | 0 | defer 2, open 11, patch 6 |
| code-review | 2 | external, reviewer | 0 | 2 | 8 | 0 | open 7, patch 3 |
| code-review | 3 | external, reviewer | 0 | 0 | 6 | 0 | defer 1, open 5 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | 3d4001c | 2026-12-01T15:26:56Z | cached 13, pass 4 |
| head | pass | 3d4001c | 2026-12-01T19:09:23Z | cached 17 |
<!-- stapel:review:end -->

## Summary

The ticket adds `stapel q refs NAME [--json]`, the import graph stored as `files.<path>.imports` in the
index, and the six STP-44 findings (Grammar compiled once, `rust-<pinned>.json`, the sandbox hint, the bare
repository refusal, the removed count after a stamp rebuild, the `extractor` stamp). 19 steps; 1292 tests
passed in the head check before the fix steps.

Code review: three rounds with stapel-reviewer and the external reviewer (opus), and stapel-drift once
before round 1. Round 1: 6 MEDIUM inside the promise, fixed by steps 16 to 18 (self edge, module folder of
an entered crate root, trim of a reference line). Round 2: 2 MEDIUM, fixed by step 19 (no crate roots
from explicit Cargo target paths). Round 3: LOW only.

For the person to decide (deferred, outside the promise):

- SR1-11: resolve paths inside macro token trees (`assert_eq!(crate::a::f(), 1)`).
- SR2-12: whether attribute tokens, enum variants, fields and locals count as references.
- drift-1: crate roots from `[lib] path`, `[[bin]] path`, `[[test]]`, `[[bench]]` and `[[example]]`.
- drift-4: an explicit `[lib] name` with `-` is matched as `_` (Cargo refuses such a name).
- cr3-4: no size or time bound for `crate_roots`; a nested package folder can claim files by prefix.

Agent decisions to overrule:

- 2026-11-28: a lifetime or label name is not a reference (step 6; Terms).
- 2026-11-28: step 14 got a RED and a GREEN for `unreached_files` instead of coverage only.
- 2026-12-01: XR1-2 first kept the extra crate roots (no-change); after XR2-1 step 19 removed them.

LOW findings left open (no fix in this ticket): drift-2/XR2-5 (wording, now fixed in AC-6), drift-3/XR1-3
(fixed by step 17), cr1-3, cr1-6/XR1-7 (inner paths of generic paths, attribute and macro paths), cr1-7
(format), XR1-5 (one AC-15 message names the parent folder; no hint for a cargo write failure), XR1-6
(no test of the AC-13 refusal mapping), XR1-8/XR2-6/XR2-7 (Summary, Design, doc comment: done), cr2-1
(walk order with two declarations of one file), cr2-3 (one `�` per invalid sequence), XR2-3 (covered by
step 19), XR2-4 (no tab or `\r` in the trim test), XR3-1 (`super` in a crate root entered from another
root), XR3-2 (no `[lib] path` case), cr3-1, cr3-2 (a stored line past the end), cr3-3 (`use ::{a, b};`).

Check time: the suite inside `stapel check` took 6191 s (CK2-1 of STP-45); two head checks ran out of the
9000 s limit before a check at the level `steps` cached the steps. Proposal: take CK2-1 next.
