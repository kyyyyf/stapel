# STP-52 — The TypeScript adapter of the structural index

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2 (ledger 2026-11-25 and 2026-12-03); ticket 4 of
`.stapel/features/structural-index.md`, requirements R9 (the proof, reworded below), R10, R13 to R17 (the
TypeScript part).

### Frame

**Problem.** The structural index knows only Rust. `stapel grammar build` builds one library, the index
loads one adapter, and the import graph, the test roots and the binaries come from Cargo manifests and
`mod` items. The pilot project of the next comparison is TypeScript with jest, so `stapel q` gives it
nothing. Plan item 5.2 promises TypeScript and Rust first.

**Plan item:** 5.2.

**Risk tags:** `interface` (the output lines of `stapel grammar build`, `stapel index` and the queries
for a second language), `data` (the index file holds the stamps and the files of several languages; a new
rule for which file an import names).

**Non-goals.** Languages other than TypeScript and JavaScript; Flow syntax; `extends` in `tsconfig.json`,
`references` (project references), `package.json` `workspaces`, `exports` and `main`, and imports of
packages under `node_modules`; the jest config (`testMatch`, `roots`, `moduleNameMapper`); `jest.mock`
paths; `unit` and `system` lines for TypeScript; type resolution; the blast radius in the process (5.3).

**Promise (closed list).**

1. Grammar: one library `typescript` from the crate `tree-sitter-typescript` at a pinned version, with
   two languages: `typescript` for `.ts`, `.mts` and `.cts`, and `tsx` for `.tsx`, `.js`, `.jsx`, `.mjs`
   and `.cjs`. `stapel grammar build` builds the Rust and the TypeScript library and prints one `built:`
   line for each; a failed build of one names its language and keeps the other.
2. Several languages: a library loads only when the tree has a file of it (R13); a missing or refused
   library stops only its files (R14, R15); a new library or query hash parses again only its files
   (R16); `stapel index` prints a count line per language.
3. Symbols and references: `stapel q symbol` and `stapel q refs` answer on TS files as on Rust, with the
   kinds of Spec.
4. Imports as data: the query file captures the module string of `import`, `export … from`, `require`
   and `import()` with a plain string literal.
5. Which file an import names: a relative path, else `paths` and then `baseUrl` of the nearest
   `tsconfig.json` (Terms); computed at every query.
6. Tests and impact: `stapel q tests` and `stapel q impact` give TS files `test` lines from the jest
   default test files and `dependent` lines through the import graph. Rust answers do not change.
7. R17: a test per language parses a sample file and compares what it finds with an expected list.

Not promised: an import string built at run time; a test file that only a jest config names; two
languages in one file (HTML, Vue); edges between Rust and TypeScript files.

**Prior art.** STP-44 (library, record, stamps), STP-47 (refs), STP-49 and STP-50 (tests, impact, reach);
the module resolution of `tsc`, the default `testMatch` of jest; `madge` and `dependency-cruiser`.

**Size.** About 1000 source and 1200 test lines; 10 Plan steps. If the Plan needs more than 12, the
`tsconfig.json` part (item 5) is split off with the person. Route: full, auto (risk tags).

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-03: Decision (order, the human): ticket 4 of 5.2 (the TypeScript adapter) is taken now as
  STP-52, in parallel with STP-51 (ledger 2026-12-03, Decisions of STP-51).
- 2026-12-03: Decision (size, the human): one ticket for the grammar, the mechanics of several languages,
  symbol, refs, the import graph, tests and impact. Rejected (recommended): two tickets, with the import
  graph, tests and impact in the second.
- 2026-12-03: Decision (R9, the human, recommended): the query file captures the imports (data); the rule
  that finds the file of an import is a small piece of code per language that the adapter entry names.
  R9 now reads: a language is a grammar library, a query file, an adapter entry and its import resolver.
  Rejected: the resolver as data too; a tree walker in code like the Rust one.
- 2026-12-03: Decision (files, the human): TypeScript, TSX and JavaScript (`.ts .mts .cts .tsx .js .jsx
  .mjs .cjs`), JavaScript through the `tsx` grammar. Rejected (recommended): only TypeScript and TSX;
  only TypeScript.
- 2026-12-03: Decision (resolution, the human): relative paths, then `paths` and `baseUrl` of
  `tsconfig.json`. Rejected (recommended): relative paths only; also `workspaces` of `package.json`.
- 2026-12-03: Decision (agent): `tree-sitter-typescript` 0.23.2 is pinned; it depends on
  `tree-sitter-language` 0.1, as `tree-sitter-rust` 0.24.2 does, and exports `LANGUAGE_TYPESCRIPT` and
  `LANGUAGE_TSX`.

## Spec

Terms (the other terms are those of STP-44, STP-47, STP-49 and STP-50: indexed file, library line, reach,
test line, dependent line, answer order):

- **Language**: an entry of the adapter table: `rust` (`.rs`), `typescript` (`.ts`, `.mts`, `.cts`) and
  `tsx` (`.tsx`, `.js`, `.jsx`, `.mjs`, `.cjs`). A **library** is the file that `stapel grammar build`
  makes for one or more languages: `rust` for `rust`, `typescript` for `typescript` and `tsx`; library
  order is `rust`, `typescript`.
- **TS file**: an indexed file of the language `typescript` or `tsx`.
- **Import string**: the text of a string literal that holds exactly one string fragment (no escape, no
  template) in one of the forms of promise item 4 and of AC-9, as the TypeScript query file captures it.
- **Owning tsconfig** of a TS file: the `tsconfig.json` in the file's folder or the nearest folder above it,
  up to the top of the tree, that is a path of the file list (tracked, or untracked and not ignored);
  there is no fall back to a tsconfig further up, and one that is a symlink gives no aliases. Its text,
  at most 1,048,576 bytes, is read as
  JSON with `//` and `/* */` comments outside strings, trailing commas and a leading BOM; a number follows
  the JSON grammar (`-inf`, `nan`, `01` make the text invalid). A `baseUrl` that starts with `/` or is of
  another type drops every alias of that tsconfig; a `paths` target that starts with `/` is dropped.
- **Candidates** of a path P, in this order: when P ends with `.js`, P with `.ts`, then `.tsx` in its place
  (`.jsx`: `.tsx`; `.mjs`: `.mts`; `.cjs`: `.cts`); P; P with each of `.ts`, `.tsx`, `.d.ts`, `.mts`,
  `.cts`, `.js`, `.jsx`, `.mjs`, `.cjs` added; `P/index` with each extension of that list. A string or
  target that names a folder (it is `.` or `..`, or ends with `/`, `/.` or `/..`) has only the `P/index`
  candidates; an empty P (the root) has `index.ts` and the rest. The first candidate that is a TS file is
  the **target**.
- **Import edge**: from a TS file F to the target of an import string S of F. An empty S, S starting with
  `/`, and a target that is F itself give none. S that is `.` or `..` or starts with `./` or `../` is
  joined to F's folder. Else the owning tsconfig's
  `compilerOptions.paths` is tried: a key with no `*` matches S exactly, a key with one `*` matches when S
  is at least as long as its prefix and suffix together, the match with the longest prefix wins, and its
  array of string targets is tried in order with `*` replaced; the targets are relative to
  `compilerOptions.baseUrl`, else to the tsconfig's folder. Then `baseUrl` joined with S is tried. Every
  path has `.` and `..` folded; a path out of the tree gives none. No target: no edge. A key or target
  with two `*`, and a value of another JSON type than this text names, gives none. The edges are computed
  at every query from the stored import strings, the file list and the tsconfig files as they are then.
  A TS file has no edge to a Rust file, nor the other way.
- **TS test file**: a TS file with a folder named `__tests__` on its path, or named `test.<ext>`,
  `spec.<ext>`, `<name>.test.<ext>` or `<name>.spec.<ext>`, with `<ext>` one of `js`, `jsx`, `ts`, `tsx`
  (the default `testMatch` of jest); in a `__tests__` folder too only those four extensions count.
- **Tests of a TS file F**: `test T` for each TS test file T other than F whose reach (through import
  edges) holds F.
- **Kinds** of TypeScript definitions (the name is that of the node's `name` field):

  | Form | Kind |
  |---|---|
  | `function f`, `function* g`, `declare function f`, each overload signature | `function` |
  | `class C`, `abstract class C`, a class expression's name (at any depth: it is an expression) | `class` |
  | a method, a method signature (an overload, a method of `declare class`) or an abstract method of a top-level class, a method signature of a top-level interface | `method` |
  | `interface I` | `interface` |
  | `type T = …` | `type` |
  | `enum E` | `enum` |
  | `namespace N`, `module N`, `namespace A.B` (the name `A.B`) | `namespace` |
  | `const`, `let` or `var` with a plain name at the top level of the file, also after `export` or `declare` and with an arrow function as its value | `variable` |
  | a destructuring declaration; a declaration inside a function, block or namespace body, and the methods of a class or interface there; a method of an object literal; `declare module "x"`; `declare global` | no definition |
  | a method named `#m`, by a string or by a computed key | not promised (no definition today) |

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `stapel grammar build` runs THE it builds the libraries `rust` and `typescript` in this order, writes the record `<library>-<version>.json` of each, and prints `built: rust <version> <path>` and `built: typescript <version> <path>`; the built-in lock of `typescript` holds the versions of the workspace's `Cargo.lock`. | `grammar_build::builds_both_libraries`, `grammar_build::typescript_lock_matches_the_workspace` |
| AC-2 | IF the cargo build of one library fails THEN `stapel grammar build` prints its cargo output and `stapel: grammar build failed for <library>` on stderr, still builds the other library, writes its record and prints its `built:` line, and exits 1; IF both fail THEN both failure lines print, `rust` first. | `grammar_build::one_build_fails` |
| AC-3 | WHEN the tree holds `a.rs`, `b.ts`, `c.tsx`, `d.js` and `e.py` and both libraries are built THE `stapel index` prints the count lines `<language>: <n> files, <m> symbols` of `rust` (1 file), `typescript` (1 file) and `tsx` (2 files), then `skipped: 1 files` and `syntax errors: 0 files`, in this order; a language has a count line only when its library loaded and the tree holds a file of it (a tree of only `d.js` prints no `typescript` line); the adapter table has the three languages and its query compiles against both TypeScript grammars; each entry names its import resolver, and `index.rs` reaches a resolver only through that name (R9). | `ts_index::counts_per_language`, `grammar_load::adapter_table_is_data`, `grammar_load::adapter_names_its_resolver`, `grammar_load::index_names_no_language` |
| AC-4 | IF the `typescript` record is missing and the tree holds a TS file THEN `stapel index`, `stapel q symbol`, `stapel q refs`, `stapel q tests` and `stapel q impact` answer for the Rust files, count the TS files as skipped, print `stapel: no grammar library for typescript: run stapel grammar build` once and exit 2, and a TS PATH gets no answer; IF the tree holds no TS file THEN no such line and exit 0; IF both libraries fail THEN one line per library, `rust` first; while a library failed, every refusal and empty answer of `q tests` and `q impact` prints its own line (the first bad PATH, or the answered PATHs only), then the library line, exit 2, and `[]` on stdout with `--json`; `stapel pyramid` (STP-51) counts the Rust tests, prints no `typescript` line and exits 0, and refuses only for the `rust` library. | `ts_index::missing_library_stops_its_language`, `ts_index::failed_library_empty_and_mixed`, `ts_index::failed_library_paths`, `ts_index::failed_library_refusals`, `ts_index::failed_library_json_and_order`, `pyramid::typescript_library_missing` |
| AC-5 | IF the `typescript` library's content hash differs from its record THEN the TS files are skipped and the line `stapel: grammar library <path> refused: content hash differs from its record; run stapel grammar build` names that library once, while the Rust files are indexed. | `ts_index::refused_library_stops_its_language` |
| AC-6 | WHEN the stored index names another `typescript` library hash or query hash than the running stapel, or has no `typescript` query stamp THE the next query prints `index: <n> parsed` with n the count of TS files of both languages, and the Rust files keep their stored entries; WHEN the `rust` library hash changes THE only the Rust files are parsed again. | `ts_index::new_hash_reparses_its_language` |
| AC-7 | WHEN a `.ts`, a `.tsx` and a `.js` file hold each form of the Kinds table THE `stapel q symbol` prints `<path>:<line> <kind> <name>` with the kind of that table, and no line for the forms with no definition. | `ts_query::symbols`, `ts_query::nested_definitions`, `ts_query::class_signatures` |
| AC-8 | WHEN `.ts`, `.tsx` and `.js` files name `k` in a call, a type, a property access, a shorthand property, an object key, an interface property, a class field, a JSX tag, a JSX attribute, `import { k as j }` and `export { k }` THE `stapel q refs k` prints each of those lines, and `stapel q refs j` the import line; IF `k` stands only in a string, a template or a comment THEN that line is not printed. | `ts_query::refs` |
| AC-9 | WHEN a TS file holds `import a from "./a"`, `import "./b"`, `export * from "./c"`, `import d = require("./d")`, `require("./e")`, `import("./f")`, `export * as h from "./h"` and `import type T = require("./t")` THE the extracted import strings are those eight with their lines; IF the argument is a variable, a template or a string with an escape, or the call is `x.require("./g")` THEN no import string; the samples `sample.ts` and `sample.tsx` give their expected definitions, references and imports. | `grammar_load::typescript_imports`, `grammar_load::typescript_sample`, `grammar_load::tsx_sample` |
| AC-10 | WHEN `src/a.ts` imports `./b`, `./c.js`, `./d`, `../e` and `./g`, with `src/b.ts`, `src/c.ts` and `src/c.js`, `src/d/index.tsx`, `e.js`, and `src/g.ts`, `src/g.tsx` and `src/g.d.ts` indexed THE `stapel q impact` of each of `src/b.ts`, `src/c.ts`, `src/d/index.tsx`, `e.js` and `src/g.ts` prints `dependent src/a.ts`, and that of `src/c.js`, `src/g.tsx` and `src/g.d.ts` prints `nothing depends on <PATH>`; IF the import string starts with `/` or leaves the tree THEN no edge; WHEN it is `.` or `..`, or ends with `/`, THE only the folder's `index` candidates are tried, the root's included. | `ts_graph::relative_imports`, `ts_graph::dot_and_slash_imports` |
| AC-11 | WHEN `tsconfig.json` (with comments, `"src/**/*"` in a string and trailing commas) sets `baseUrl` `.` and `paths` `{"@/*": ["src/*"], "@app/*": ["gone/*", "src/app/*"], "@app/x": ["src/x"], "@s/*": ["src/single"]}`, and `pkg/tsconfig.json` sets `baseUrl` `lib` THE `@app/y` of `src/m.ts` edges to `src/app/y.ts`, `@app/x` to `src/x.ts`, `@s/q` to `src/single.ts`, `src/z` to `src/z.ts`, `u` of `pkg/m.ts` to `pkg/lib/u.ts`, and `@app/y` of `pkg/m.ts` to nothing. | `ts_graph::tsconfig_paths` |
| AC-12 | IF the owning tsconfig is not JSON with comments, is over 1,048,576 bytes, is a symlink or a folder, has no `compilerOptions`, a `paths` or `baseUrl` of another type, a key or target with two `*`, or a key longer than S THEN that file or key gives no edge, prints nothing and does not stop the query, while a valid key of the same file still gives its edge; a number outside the JSON grammar makes the file invalid, and an alias target that ends with `/` tries only the folder's `index`. | `ts_graph::tsconfig_invalid`, `ts_graph::alias_folder_and_numbers` |
| AC-13 | WHEN `src/a.test.ts` imports `./a`, `__tests__/b.ts` imports `../src/b` which imports `./a`, `src/c.spec.tsx` imports nothing and `src/d.ts` imports `./a` THE `stapel q tests src/a.ts` prints exactly `test __tests__/b.ts` and `test src/a.test.ts` (with `--json` the same lines as objects), and `stapel q impact src/a.ts` prints `dependent src/b.ts`, `dependent src/d.ts`, `test __tests__/b.ts` and `test src/a.test.ts`, in this order; `stapel q impact src/c.spec.tsx` prints `nothing depends on src/c.spec.tsx`, exit 1. | `ts_query::tests_of_file`, `ts_query::impact_of_files` |
| AC-14 | IF PATH has an extension of `typescript` or `tsx` and is not indexed THEN `stapel q tests` and `stapel q impact` print `stapel: not an indexed TypeScript or JavaScript file: <PATH>` and exit 1 (2 while a library failed, AC-4); a PATH with another extension keeps the STP-49 line. | `ts_query::not_indexed` |
| AC-15 | WHEN the tree holds the Rust fixture of STP-49 `impact_text` and `web/app.ts` that imports `../src/lib` THE `stapel q impact` and `stapel q tests` of the Rust files print the lines of the Rust fixture alone, and `stapel q impact src/a.rs web/util.ts` (with `web/app.ts` importing `./util`) prints the union of both answers. | `ts_query::mixed_tree` |
| AC-16 | WHEN the index is built and then, with the importing file unchanged, its target is removed, a new better candidate is added, or a `paths` key of `tsconfig.json` changes THE the next `stapel q impact` follows the tree as it is now. | `ts_graph::edges_follow_the_tree` |

## Test plan

Integration tests in `crates/stapel-cli/tests/`: new files `ts_index.rs`, `ts_query.rs` and `ts_graph.rs`;
new tests in `grammar_build.rs` and `grammar_load.rs`; `grammar_load::adapter_table_is_data` changes in
step 2, and the old tests of `grammar_build.rs` whose fake cargo writes only the Rust library
(`grammar_build::builds_into_the_common_folder`, `grammar_build::record_keyed_by_pin`,
`grammar_build::a_failed_build_leaves_the_folder`, `grammar_build::blocked_grammar_folder`) change in step
1 where their assertions need it; each changed old test fails at its RED. The libraries come from the
dev-dependencies `stapel-grammar-rust` and the new `stapel-grammar-typescript`, through the fake cargo of
`tests/common`, as in STP-44; no test runs a nested cargo build. Light tests:
`stapel cargo test -j 4 -p stapel-cli --test ts_query -- --test-threads=4` (and `--test ts_index`,
`--test ts_graph`, `--test grammar_build`, `--test grammar_load`); before each GREEN also
`--test ticket_drift` (the ticket lint) and `--test fixtures` (the private-data test).

| Category | Cases | Tests |
|---|---|---|
| Build | both libraries built, two records, two `built:` lines in order; the `typescript` lock against the workspace lock | `grammar_build::builds_both_libraries`, `grammar_build::typescript_lock_matches_the_workspace` |
| Build fails | fake cargo fails for `typescript` only; for `rust` only; for both | `grammar_build::one_build_fails` |
| Counts | `a.rs`, `b.ts`, `c.tsx`, `d.js`, `e.py`; a tree of only `d.js`; a tree of only `b.ts`; the adapter table of three entries, the query compiled against `typescript` and `tsx` | `ts_index::counts_per_language`, `grammar_load::adapter_table_is_data` |
| Library per language | no `typescript` record with and without TS files; each of `index`, `q symbol`, `q refs`, `q tests`, `q impact` with a Rust name or PATH and with a TS PATH; both records missing | `ts_index::missing_library_stops_its_language` |
| Refused library | a `typescript` record whose hash differs; one line for two languages | `ts_index::refused_library_stops_its_language` |
| New stamps | another `libraries.typescript`; another `queries.typescript`; no `queries.typescript`; another `libraries.rust`; two TS and three Rust files | `ts_index::new_hash_reparses_its_language` |
| Definitions | each row of the Kinds table in `.ts`; `function App` in `.tsx`; `class D` in `.js` | `ts_query::symbols` |
| References | the forms of AC-8; `"k"`, `// k`, a template `` `k` `` | `ts_query::refs` |
| Import forms | the eight forms of AC-9; `export { a } from "./i"`; `import type { T } from "./u"`; `require(name)`, a template in `import(…)`, `x.require("./g")`, a string with an escape: none | `grammar_load::typescript_imports` |
| Samples | `tests/data/grammar/sample.ts` and `sample.tsx` with `.expected`, `.refs.expected` and `.imports.expected` files | `grammar_load::typescript_sample`, `grammar_load::tsx_sample` |
| Relative | the files of AC-10; `./b` with only `src/b.d.ts` in another folder; `../../out` out of the tree; `/abs`; a `.js` file that imports `./c.js` | `ts_graph::relative_imports` |
| tsconfig | the files of AC-11; no `baseUrl`: targets relative to the tsconfig's folder; `../shared/*` folded | `ts_graph::tsconfig_paths` |
| Bad tsconfig | each case of AC-12 beside a valid key `@ok/*` that must edge; an ignored `tsconfig.json`; a BOM | `ts_graph::tsconfig_invalid` |
| Changes | remove `src/b.ts`; add `src/c.ts` beside `src/c.js`; edit `paths` | `ts_graph::edges_follow_the_tree` |
| Tests | the files of AC-13; `src/x.spec.js`, `__tests__/deep/y.tsx`, `src/test.ts`, `src/a.test.mts` (no test file); `src/a.test.ts` as PATH has no line of itself; `--json` | `ts_query::tests_of_file` |
| Impact | the files of AC-13; a cycle `src/p.ts`, `src/q.ts`, `src/r.ts`; a set of two files | `ts_query::impact_of_files` |
| Not indexed | a missing `.ts`, `.js` PATH; a `.rs` PATH (the STP-49 line) | `ts_query::not_indexed` |
| Mixed tree | the STP-49 `impact_text` fixture plus `web/app.ts`; a mixed set; a coverage test | `ts_query::mixed_tree` |
| Pyramid (fix step 11, DP-1, DP-3) | a cargo package with tests and a `.ts` file: no `typescript` record (count, exit 0, no line); no `rust` record (refused, exit 2); the fake cargo of `tests/pyramid.rs` copies the Rust library bytes under the name of the crate it builds | `pyramid::typescript_library_missing` |
| Resolver by entry (fix step 12) | each adapter names a known resolver; an unknown name is refused | `grammar_load::adapter_names_its_resolver` |
| Failed library, empty and mixed (fix step 13) | no `typescript` record: a Rust PATH with no tests and no dependents; a mixed PATH set | `ts_index::failed_library_empty_and_mixed` |
| Dot and slash imports (fix step 14) | `.`, `..`, `../` to the root, a trailing `/` | `ts_graph::dot_and_slash_imports` |
| Nested definitions (fix step 15) | declarations in a function, block or namespace body; an object-literal method | `ts_query::nested_definitions` |
| Class signatures (fix step 16) | a class overload, `declare class` methods, `declare const` at the top level | `ts_query::class_signatures` |
| Alias folder and numbers (fix step 17) | `@/d/` with `d.ts` and `d/index.ts`; `-inf`, `nan`, `01` in `tsconfig.json` | `ts_graph::alias_folder_and_numbers` |
| Failed library PATHs (fix step 18) | no `typescript` record: an empty mixed impact; a mixed set with `README.md` | `ts_index::failed_library_paths` |
| No language in index.rs (fix step 19) | `crates/stapel-cli/src/index.rs` calls no `ts::` item (a whole path segment, any `stapel_index::ts` path); a textual tripwire, not a proof | `grammar_load::index_names_no_language` |
| Failed library refusals (fix step 20) | no `typescript` record, `b.ts` in the tree: `q tests` and `q impact` of `src/nope.rs`, `README.md`, `src/a.rs README.md` | `ts_index::failed_library_refusals` |
| Failed library, JSON and order (fix step 22) | no `typescript` record: `q impact README.md src/nope.rs`; each refusal class of `q tests` and `q impact` with `--json` | `ts_index::failed_library_json_and_order` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `PATH` of `stapel q tests` for a TS file | path | one character / any | `""`: as STP-49 | not indexed: `not an indexed TypeScript or JavaScript file` for an extension of `typescript` or `tsx`, else the STP-49 line, exit 1 | as STP-49 | `ts_query::not_indexed` |
| `PATH...` of `stapel q impact` for TS files | paths | one / any count, Rust and TS mixed | none: usage error, exit 2 | as `q tests` | as STP-49 | `ts_query::impact_of_files`, `ts_query::mixed_tree` |
| an import string | string literal | one character / any | `""`: no edge | an escape or a template: no import string; a leading `/`: no edge; a target that is the importing file: no edge | exact bytes, `.` and `..` folded | `grammar_load::typescript_imports`, `ts_graph::relative_imports` |
| `tsconfig.json` | JSON with comments | `{}` / 1,048,576 bytes (larger: no aliases) | `{}`: no aliases | the cases of AC-12, a `baseUrl` that starts with `/`: no aliases, no message; a target that starts with `/`: that target dropped | `paths` keys and targets with zero or one `*` | `ts_graph::tsconfig_paths`, `ts_graph::tsconfig_invalid` |
| a TS file's bytes | TypeScript, TSX or JavaScript source | 0 bytes / 1,048,576 bytes (STP-44) | no definitions | syntax errors: what the parse finds, counted | per line | `ts_query::symbols` |
| the index in `.stapel/index/` | JSON | — | missing: built | another stamp of one library or language: those files parsed again | exact | `ts_index::new_hash_reparses_its_language` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| tsc | relative imports with extension, `.js` written for a `.ts` file, folder `index`, `.d.ts` | handled | `ts_graph::relative_imports` |
| tsc | `paths` and `baseUrl` of the nearest `tsconfig.json` | handled | `ts_graph::tsconfig_paths` |
| tsc | `extends`, `references`, `rootDirs`, `moduleSuffixes`, `typeRoots`, a tsconfig with another name, the type `import("./x").T` | not promised | — |
| node | packages under `node_modules`, `package.json` `exports`, `main`, `imports` (`#x`), `workspaces` | not promised: no edge, except a tracked file that `baseUrl` reaches like any folder | — |
| jest | the default `testMatch` | handled | `ts_query::tests_of_file` |
| jest | `testMatch`, `testRegex`, `roots` and `moduleNameMapper` of a jest config | not promised | — |
| cargo | the build of two grammar crates, each under one cargo slot | handled | `grammar_build::builds_both_libraries` |
| os | a case-insensitive file system: import strings match file names byte for byte | not promised | — |
| os | a symlinked TS file or tsconfig | not indexed (STP-44): no edge, no aliases | `ts_graph::tsconfig_invalid` |
| git, os | the dimensions of STP-44 and STP-49 (worktrees, ignored and untracked files, path names with spaces) | as there, for TS files too | `ts_graph::tsconfig_invalid` (an ignored tsconfig), the tests of STP-44 |

**Review Focus:** generated `.js` files (bundles, `*.min.js`) parsed as sources (deferred SR1-21); a
tsconfig with only `extends` (deferred SR1-22); a JSX text child that holds the name; an import string with
a trailing `/` (`./d/`).

**Author self-check.** Done on 2026-12-03: each promise item maps to a criterion (1: AC-1, AC-2, AC-3;
2: AC-3, AC-4, AC-5, AC-6; 3: AC-7, AC-8; 4: AC-9; 5: AC-10, AC-11, AC-12, AC-16; 6: AC-13, AC-14, AC-15;
7: AC-9); AC-15 passes after step 9 and is the coverage commit of step 10. Spec review round 1 changes
checked again on 2026-12-03.

## Design

### Facts

- F-1: `crates/stapel-index/src/lib.rs` has one adapter (`rust`); `Library::open` takes the symbol
  `stapel_grammar_language`; `extract` treats every capture other than `name` and `ref` as a definition
  kind and drops a second definition at the same start byte unless it is `method`.
- F-2: `crates/stapel-cli/src/grammar.rs` builds only `stapel-grammar-rust` from three built-in files
  (`grammar.lock`, `standalone.toml`, `src/lib.rs`) and names `rust` in its paths and lines.
- F-3: `crates/stapel-cli/src/index.rs` `build` takes `adapters()[0]`; `index.json` keys `queries` and
  `libraries` by library name; `Built::rust_line` and `library_failure` know one library; `tests` and
  `impact` call `library_failure` before they read PATH; the loops after the Rust graph overwrite
  `imports`, `uses` and `test_uses` of every stored path.
- F-4: the STP-49 message `not an indexed Rust file: <PATH>` is quoted by the STP-49 ticket, so the ticket
  lint needs it in the code.
- F-5: the node types of `typescript` and `tsx` differ: the JSX nodes are only in `tsx`,
  `type_assertion` only in `typescript` (node-types.json of 0.23.2).

### Shape

- `crates/stapel-grammar-typescript`: a `cdylib` and `rlib` like `stapel-grammar-rust`, with its own
  `grammar.lock` and `standalone.toml`, exporting `stapel_grammar_typescript` and `stapel_grammar_tsx`.
- `stapel-index`: `Adapter` gains `symbol` (the library's function) and `resolver` (`rust` or
  `typescript`); the table holds `rust`, `typescript` and `tsx`, the last two with
  `queries/typescript.scm`, which names only nodes that both grammars have (F-5; a JSX tag name is an
  `identifier`); `extract` stores an `import` capture as an import string, not as a definition, through an
  anchored pattern `(string . (string_fragment) @import .)`; a new module `ts.rs` holds the candidates,
  the tsconfig reader (JSON with comments, no panic on any input) and the TS test file rule.
- `stapel-cli/src/grammar.rs`: a table of the libraries with their built-in files; `build` runs one cargo
  build per library in library order, each under one cargo slot; `pinned_version` takes the library.
- `stapel-cli/src/index.rs`: `build` loads each library that a candidate file needs, keeps a state per
  library, and stores `queries` by language and `libraries` by library; the import strings are stored
  under the key `import_strings`; after the Rust loops, the TS import edges are computed from them and
  added to `uses`, so `reach` serves both languages; `tests` and `impact` answer for a PATH of a healthy
  library, give a TS file the TS test lines and print the library lines after the answer.

### Decisions (before the build)

- 2026-12-03, agent: the TS answers reuse the `uses` lists and the reach of STP-50, so `impact` needs no
  second walk.
- 2026-12-03, agent: the not-indexed line keeps the STP-49 text for a PATH with no TS extension and is
  `not an indexed TypeScript or JavaScript file: <PATH>` for a PATH with one (F-4, SR1-19).
- 2026-12-03, agent: `.d.ts` files are TS files and can be targets; a `.d.ts` file has definitions.
- 2026-12-03, agent: `EXTRACTOR` rises once, in step 6, because the stored items gain import strings.
- 2026-12-03, agent: a failed library no longer stops the answer for the other library's files (SR1-7);
  the library lines print after the answer, one per library, and the exit is 2, as `q symbol` does today.
- 2026-12-03, agent: a `.js` ending tries `.ts` and `.tsx` before the path itself, as tsc does (SR1-14).
- 2026-12-03, agent: all `property_identifier` names count as references, as Rust field names do (SR1-18).

### Decisions (as built)

- `crates/stapel-grammar-typescript`: exports `stapel_grammar_typescript` and `stapel_grammar_tsx`;
  `tree-sitter-typescript` `=0.23.2` with `tree-sitter` `=0.25.10`; its `grammar.lock` comes from
  `cargo generate-lockfile` on `standalone.toml`.
- `stapel-cli/src/grammar.rs`: a table of the two libraries with their built-in files; `build` runs them in
  library order, each under its own cargo slot; `pinned_version(library)` takes the library.
- `stapel-index`: `Adapter` gains `symbol` and `resolver` (step 12); `Library::open_symbol(path, symbol)`
  loads a named function; `Extract` gains `import_strings`; captures named `_x` are helpers and give
  nothing; `EXTRACTOR` is 8. The module `ts.rs` holds `candidates`, `target`, `fold`, the JSON reader with
  comments (nesting capped at 64, JSON numbers), `read_tsconfig`, `import_edges` and `is_test_file`.
  `lib.rs` reaches it only by resolver name: `resolve_imports`, `resolver_known`, `resolver_config_names`,
  `resolver_config_limit`, `resolver_owns`, `resolver_is_test_file`, `resolver_label` (step 19); a third
  language adds a match arm there, not code in `index.rs`.
- `stapel-cli/src/index.rs`: `Built.failed` lists the failed libraries in table order, one each; a stamp
  change clears only the stored files of the languages it covers (`typescript` and `tsx` share the
  library and the query); the tsconfig files of the file list are read at every query (a symlink or an
  over-large file gives no text, a folder is skipped); `tests_answer` and `impact_answer` hold the answers;
  `not_indexed_fail` gives the two not-indexed lines.
- 2026-12-03, agent: a PATH that no language owns (`README.md`) gets the library lines when a library
  failed (step 3); since step 20 it gets its not-indexed line first, and `tests_query::tests_not_found`
  changed with it, which retires the STP-49 Test plan row "README.md with the record removed: the missing
  line, exit 2, no other message".
- 2026-12-04, agent: `index.rs` names `rust` only for `stapel pyramid` (`rust_library_failure`) and the
  default Rust not-indexed line, and `.rs` in `compiled_tests` (step 19, CR4-2).
- 2026-12-04, agent: while a library failed, `q tests` and `q impact` name the first bad PATH, print `[]`
  with `--json` on every refusal and empty answer, and exit 2 (steps 13, 18, 20, 22).
- 2026-12-03, agent: a name inside a template substitution (`${k}`) is a reference; a template with no
  substitution is not (step 5).
- 2026-12-03, agent: a `baseUrl` or `paths` of another type drops every alias of that tsconfig; a target with
  two `*` or a leading `/` drops only that target (step 8).
- 2026-12-03, agent: a symlinked `tsconfig.json` is the owning tsconfig and gives no aliases, with no fall
  back upward (step 8; Terms follow).
- 2026-12-03, agent: AC-15's mixed set is `src/a.rs web/util.ts`, because `src/lib.rs` and `web/app.ts`
  have no dependents and their union is empty (step 10).
- 2026-12-03, agent: after step 1 the fake cargo of six STP-44 to STP-50 test files wrote only the Rust
  library; the fix (copy the Rust library bytes under the name of the crate being built, so the
  `typescript` library of those tests is the Rust grammar; their trees hold no TS file) went into the RED of step 1 by a fixup
  rebase, and `index_query::missing_library` now removes only the Rust library and counts two libraries;
  `cli::workspace_has_seven_members` lists the new member (first check, both in the RED of step 1).
- 2026-12-04, agent: STP-51 closed and main was merged into STP-52 with no text conflict; `stapel
  pyramid` counts only Rust tests, so it refuses only for the `rust` library (fix step 11, DP-1, DP-3).

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `grammar_build::builds_both_libraries`, `grammar_build::typescript_lock_matches_the_workspace` |
| AC-2 | `grammar_build::one_build_fails` |
| AC-3 | `ts_index::counts_per_language`, `grammar_load::adapter_table_is_data`, `grammar_load::adapter_names_its_resolver`, `grammar_load::index_names_no_language` |
| AC-4 | `ts_index::missing_library_stops_its_language`, `ts_index::failed_library_empty_and_mixed`, `ts_index::failed_library_paths`, `ts_index::failed_library_refusals`, `ts_index::failed_library_json_and_order`, `pyramid::typescript_library_missing` |
| AC-5 | `ts_index::refused_library_stops_its_language` |
| AC-6 | `ts_index::new_hash_reparses_its_language` |
| AC-7 | `ts_query::symbols`, `ts_query::nested_definitions`, `ts_query::class_signatures` |
| AC-8 | `ts_query::refs` |
| AC-9 | `grammar_load::typescript_imports`, `grammar_load::typescript_sample`, `grammar_load::tsx_sample` |
| AC-10 | `ts_graph::relative_imports`, `ts_graph::dot_and_slash_imports` |
| AC-11 | `ts_graph::tsconfig_paths` |
| AC-12 | `ts_graph::tsconfig_invalid`, `ts_graph::alias_folder_and_numbers` |
| AC-13 | `ts_query::tests_of_file`, `ts_query::impact_of_files` |
| AC-14 | `ts_query::not_indexed` |
| AC-15 | `ts_query::mixed_tree` |
| AC-16 | `ts_graph::edges_follow_the_tree` |

## Plan

Route: full (tags `interface`, `data`), auto.

1. The TypeScript grammar library (AC-1, AC-2; tests `grammar_build::builds_both_libraries`,
   `grammar_build::typescript_lock_matches_the_workspace`, `grammar_build::one_build_fails`): the RED adds
   the tests, a fake cargo case for the second crate, and changes the old `grammar_build` tests named in
   the Test plan; the GREEN adds `crates/stapel-grammar-typescript` and the library table of
   `grammar.rs`.
2. Three languages in the index (AC-3; tests `ts_index::counts_per_language`,
   `grammar_load::adapter_table_is_data`): the RED adds the first test and changes the second; the GREEN
   adds the adapter entries, a `queries/typescript.scm` with the definition patterns of functions and
   classes only, the loading of each needed library and the count line per language; one library state
   for the run stays, so a failed library still skips every file as for Rust today.
3. A library state per library (AC-4, AC-5; tests `ts_index::missing_library_stops_its_language`,
   `ts_index::refused_library_stops_its_language`): the RED adds the tests; the GREEN keeps the state per
   library, skips only that library's files, lets the four queries answer for the other files and prints
   one line per failed library.
4. Parsing again per language (AC-6; test `ts_index::new_hash_reparses_its_language`): the RED adds the
   test; the GREEN keys the stamps by language and library and clears only the stored files they cover.
5. Definitions and references (AC-7, AC-8; tests `ts_query::symbols`, `ts_query::refs`): the RED adds the
   tests; the GREEN completes the definition and reference patterns of `queries/typescript.scm`.
6. Import strings (AC-9; tests `grammar_load::typescript_imports`, `grammar_load::typescript_sample`,
   `grammar_load::tsx_sample`): the RED adds the tests and the sample files; the GREEN adds the `import`
   patterns, stores `import_strings` and raises `EXTRACTOR`.
7. Relative imports (AC-10; test `ts_graph::relative_imports`): the RED adds the test; the GREEN adds the
   candidates and the import edges of relative strings to `uses` after the Rust loops, which gives the
   `dependent` lines of `impact`.
8. tsconfig aliases and changes (AC-11, AC-12, AC-16; tests `ts_graph::tsconfig_paths`,
   `ts_graph::tsconfig_invalid`, `ts_graph::edges_follow_the_tree`): the RED adds the tests; the GREEN
   reads the owning tsconfig at every query and resolves `paths` and `baseUrl`.
9. TS tests and impact (AC-13, AC-14; tests `ts_query::tests_of_file`, `ts_query::impact_of_files`,
   `ts_query::not_indexed`): the RED adds the tests; the GREEN adds the TS test file rule, the `test`
   lines of `q tests` and `q impact`, keeps test files out of the `dependent` lines, and adds the
   TypeScript not-indexed line.
10. Mixed tree (AC-15; test `ts_query::mixed_tree`): a coverage commit, because the Rust answers do not
    change (the rule: a test that passes before any code goes in a commit of its own).
11. Fix step after the merge of STP-51 (DP-1, DP-3; AC-4; test `pyramid::typescript_library_missing`):
    the RED makes the fake cargo of `tests/pyramid.rs` write the library of the crate it builds, as step 1
    did for the other query tests, and adds the test; the GREEN makes `compiled_tests` refuse only for the
    `rust` library.
12. Fix step of code review round 1 (DR1-1, XR1-8; R9; test `grammar_load::adapter_names_its_resolver`):
    the adapter entry gains the field `resolver` (`rust` or `typescript`), and `index.rs` picks the import
    edges of a file through the resolver its adapter names, with no call that names a language.
13. Fix step (XR1-1, XR1-2; AC-4; test `ts_index::failed_library_empty_and_mixed`): with the `typescript`
    record missing, `q tests a.rs` and `q impact a.rs` of a Rust file with no tests and no dependents
    print their empty line, then the library line, and exit 2; `q impact src/a.rs web/util.ts` answers for
    `src/a.rs`, gives no answer for `web/util.ts`, prints the library line and exits 2.
14. Fix step (XR1-3, CR1-1, CR1-2, XR1-5; AC-10; test `ts_graph::dot_and_slash_imports`): the strings
    `.` and `..` are relative like `./` and `../`; a folded path that is empty gives the candidates
    `index.ts` … of the root; a string that ends with `/` tries only `P/index` candidates.
15. Fix step (XR1-4; AC-7; test `ts_query::nested_definitions`): a function, class, interface, type,
    enum or namespace inside a function, block or namespace body gives no definition; a method gives one
    only in a class body, not in an object literal.
16. Fix step of code review round 2 (CR2-2, XR2-3, XR2-4, DR2-1, XR2-10; AC-7; tests
    `ts_query::nested_definitions`, `ts_query::class_signatures`): a method or method signature gives a
    definition only in the body of a top-level class or interface (also exported or declared), so a method of
    a nested class gives none; a method signature in a class body (an overload, a `declare class`) gives a
    `method`; a top-level `declare const`, `let` or `var` (also after `export`) gives a `variable`.
17. Fix step (CR2-4, XR2-9, DR2-2; AC-11, AC-12; test `ts_graph::alias_folder_and_numbers`): an alias or
    `baseUrl` string that ends with `/` tries only the `index` candidates of that folder; a number in
    `tsconfig.json` follows the JSON grammar, so `-inf`, `nan` or `01` make the file invalid (no edge).
18. Fix step (XR2-7, XR2-8; AC-4; test `ts_index::failed_library_paths`): with a failed library, the
    line `nothing depends on …` names only the PATHs that got an answer, and a PATH no adapter owns in a
    mixed set still gets its not-indexed line and exit 1 (2 when a library line prints).
19. Fix step (XR2-2, CR2-3; R9; test `grammar_load::index_names_no_language`): `stapel-index` gives the
    config file names a resolver reads, whether a path is one of a resolver's files and whether it is a test
    file, all by the resolver name; `index.rs` calls no `ts::` item, which the test checks by reading
    `crates/stapel-cli/src/index.rs`; the resolver list is sorted before `dedup`; an unknown resolver name
    fails `grammar_load::adapter_names_its_resolver`.
20. Fix step of code review round 3 (CR3-2, XR3-1; AC-4; test `ts_index::failed_library_refusals`): while
    a library failed and the tree holds a file of it, every refusal of `q tests` and `q impact` (a PATH not
    indexed or owned by no adapter, alone or in a set) prints its own line, then the library line, and
    exits 2; this also holds for `src/a.rs README.md`, `src/nope.rs` and `README.md` alone.
21. Fix step (CR3-1, XR3-2; R9; test `grammar_load::index_names_no_language`): the test finds `ts::` only
    as a whole path segment (not inside `tests::`) and any `stapel_index::ts` path or alias; `index.rs`
    imports `stapel_core::rust_tests` under its own name again.
22. Fix step of code review round 4 (XR4-1, XR4-2, CR4-1; AC-4; test
    `ts_index::failed_library_json_and_order`): while a library failed, `q impact README.md src/nope.rs`
    names the first bad PATH, `README.md`; with `--json`, every refusal and empty answer of `q tests` and
    `q impact` prints `[]` on stdout before the lines on stderr, as `q symbol` does; the stale comment in
    `impact_answer` goes.

## Review

Reviewers: spec review round 1 (stapel-spec-reviewer); dependency rounds against STP-51 (stapel-depends);
code review rounds 1–5, each with stapel-reviewer, stapel-external-reviewer (opus) and stapel-drift on the
whole ticket. Fix steps 11 (merge of STP-51), 12–15 (round 1), 16–19 (round 2), 20–21 (round 3), 22
(round 4); round 5 left no HIGH or MEDIUM finding. No stand: the ticket promises no screen behaviour.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 1 | 12 | 9 | 0 | defer 2, patch 20 |
| code-review | 1 | drift, external, reviewer | 0 | 5 | 15 | 0 | no-change 8, patch 12 |
| code-review | 2 | drift, external, reviewer | 0 | 7 | 10 | 0 | patch 17 |
| code-review | 3 | drift, external, reviewer | 0 | 3 | 7 | 0 | defer 1, no-change 5, patch 4 |
| code-review | 4 | drift, external, reviewer | 0 | 2 | 5 | 0 | no-change 2, patch 5 |
| code-review | 5 | reviewer | 0 | 0 | 3 | 0 | no-change 2, patch 1 |
| code-review | merge:68417807 | drift, external, reviewer | 0 | 0 | 7 | 0 | defer 2, no-change 5 |
| dependency | STP-51:104daa17:880a0508 | depends | 0 | 1 | 0 | 0 | patch 1 |
| dependency | STP-51:3fcf7cc8:b3576257 | depends | 0 | 0 | 0 | 2 | no-change 1, patch 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | cfa43d9 | 2026-12-04T11:39:29Z | cached 20, pass 1 |
<!-- stapel:review:end -->

## Summary

The TypeScript adapter: `stapel grammar build` builds the `rust` and `typescript` libraries; `stapel index`
and `stapel q symbol`, `refs`, `tests`, `impact` serve `.ts`, `.mts`, `.cts`, `.tsx`, `.js`, `.jsx`,
`.mjs` and `.cjs` files, with import edges from relative paths and the `paths` and `baseUrl` of the nearest
`tsconfig.json`; a failed library stops only its language. R9 is shown: each adapter entry names its import
resolver, and `index.rs` reaches a resolver only by that name.

Choices for the person to overrule (agent, during the build and review):
- A class expression gives a `class` definition at any depth, while a nested declaration gives none.
- While a library failed, a not-indexed PATH exits 2 (not 1) and gets the library line; `--json` prints `[]`.
- `README.md` alone with a failed library now gets its not-indexed line before the library line (the STP-49
  row of `tests_query::tests_not_found` is retired).
- `index_names_no_language` is a textual tripwire; `index.rs` still names `rust` for `stapel pyramid` and
  the Rust not-indexed line.
- No change: `#priv`, string and computed method names give no definition (CR1-5, DR3-1); an alias ending
  with `/.` or `/..` does not take the folder rule (CR3-3); failure lines of `grammar build` print after both
  cargo outputs (CR1-6); `test_lines` cost grows with files × reaching files (CR1-7, XR1-9); a part-loaded
  `typescript` library is not a state `grammar build` makes (CR1-4, XR1-7).

Deferred, for the person: SR1-21 (generated `.js` bundles parsed as sources), SR1-22 (a tsconfig with only
`extends`), DR3-2 (a tracked `tsconfig.json` deleted in the working tree lets the one above give aliases); DRM-1 and
XRM-1 (the STP-51 External states row and the `compiled_tests` doc comment still say any failed library
refuses `stapel pyramid`; only `rust` does).
