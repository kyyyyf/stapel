# STP-68 — Precise references through a SCIP indexer

## Description

Source: `docs/PLAN.md`, phase 5, item 5.5 (ledger 2026-12-10: taken after 3c.3 and before 5.4).

### Frame

**Problem.** `stapel q refs` and `stapel q impact` answer from the structural index, so a reference is
any line with the name and the radius fans out through every file that names it (STP-49: 60 `system` of
66 lines for one file). A SCIP indexer knows which definition each occurrence names; it is slow, so it
runs at commit boundaries and its answer names its commit. Item 5.5 first measures how much of the radius
precise references remove.

**Plan item:** 5.5.

**Risk tags:** `interface` (`[precise]`, `stapel index --precise`, `stapel q impact --precise`, new lines
of `stapel q refs`), `data` (a stored index under `.stapel/index/precise/`, outside git).

**Non-goals.** A precise default for `stapel q impact`, `stapel places` or the packs (after the
measurement and a ledger decision); running the indexer from a hook, `stapel check` or `stapel review
start`; installing an indexer; the API snapshot of 5.4; an MCP server.

**Promise (closed list).**

1. `[precise]` in `.stapel/stapel.toml` names an indexer command with `{output}` for `rust` and
   `typescript`; `stapel index --precise` runs each in the top folder without a shell, holding one cargo
   slot, and stores its SCIP file with the commit of `HEAD`; a stored file that cannot be read is not
   used.
2. A malformed `[precise]` exits 1 at load; a run with no table, no commit, or an indexer that fails or
   writes no SCIP index exits 1 with a line and keeps the stored files of that language.
3. `stapel q refs` answers each file that a stored index holds and that is unchanged since its commit
   from that index, after one `precise:` line per index; every other line gets the prefix `imprecise `.
   With no stored index the output is as today.
4. `stapel q impact --precise` gives the dependents through the symbols of the precise index, with the
   same prefix for changed files and files no index holds; plain `stapel q impact` does not change.
5. `--json` objects get a field `precise` when an index is stored.
6. Review records the measurement of the `dependent` lines on STP-62, STP-65 and STP-66 with
   `rust-analyzer scip`; the test lines stay structural.
7. The `stapel init` starter and `.stapel/config/external-states.yml` name the SCIP indexer.

Not promised: a measurement on a TypeScript project (fixtures prove TypeScript); other languages; a
command that needs a shell; a precise answer for a name with no definition in any index (it falls back to
the structural answer); a time limit for the indexer; two runs of one tree at once; a stored index made current again after its commit is gone (every file is then changed).

**Prior art.** `docs/HISTORY.md` (5.5; SCIP or an imprecise fallback), STP-44 to STP-50 (the structural
index, `stapel q`), STP-55 and STP-62 (the radius in the packs and the Frame), STP-66 (a command of
`stapel.toml` run without a shell).

**Size.** About 800 source and 1000 test lines; 11 Plan steps. Route: full, auto (risk tags).

<!-- stapel:places:begin -->
- places: 8 indexed, 0 unknown, 4 new, 5 not indexed
- place: crates/stapel-index/Cargo.toml
- place: crates/stapel-index/src/lib.rs
- new: crates/stapel-index/src/scip.rs
- new: crates/stapel-index/tests/scip_read.rs
- place: crates/stapel-cli/Cargo.toml
- new: crates/stapel-cli/src/precise.rs
- place: crates/stapel-cli/src/cargo.rs
- place: crates/stapel-cli/src/index.rs
- place: crates/stapel-cli/src/main.rs
- place: crates/stapel-core/src/config.rs
- new: crates/stapel-cli/tests/precise.rs
- place: crates/stapel-cli/tests/cli_config.rs
- place: crates/stapel-cli/tests/init.rs
- place: crates/stapel-cli/tests/pilot.rs
- place: crates/stapel-cli/assets/skill.md
- place: .stapel/config/external-states.yml
- place: .stapel/stapel.toml
- radius: 53 dependent, 1 unit, 11 test, 84 system

```
unit crates/stapel-cli/src/table_props.rs
system crates/stapel-cli/tests/answer.rs
system crates/stapel-cli/tests/attention.rs
system crates/stapel-cli/tests/brief.rs
system crates/stapel-cli/tests/brief_places.rs
system crates/stapel-cli/tests/cargo_lock.rs
system crates/stapel-cli/tests/check.rs
system crates/stapel-cli/tests/check_cache.rs
system crates/stapel-cli/tests/check_failing.rs
system crates/stapel-cli/tests/check_guards.rs
system crates/stapel-cli/tests/check_history.rs
system crates/stapel-cli/tests/check_history_reason.rs
system crates/stapel-cli/tests/check_junit.rs
system crates/stapel-cli/tests/check_levels.rs
system crates/stapel-cli/tests/check_node.rs
system crates/stapel-cli/tests/check_project.rs
system crates/stapel-cli/tests/check_target_change.rs
test crates/stapel-cli/tests/check_times.rs
system crates/stapel-cli/tests/cli.rs
system crates/stapel-cli/tests/cli_config.rs
system crates/stapel-cli/tests/close.rs
system crates/stapel-cli/tests/close_ledger.rs
system crates/stapel-cli/tests/closed_pipe.rs
system crates/stapel-cli/tests/decisions.rs
system crates/stapel-cli/tests/depends.rs
system crates/stapel-cli/tests/e2e_cargo.rs
system crates/stapel-cli/tests/export.rs
system crates/stapel-cli/tests/flow.rs
system crates/stapel-cli/tests/grammar_build.rs
test crates/stapel-cli/tests/grammar_load.rs
system crates/stapel-cli/tests/hook.rs
system crates/stapel-cli/tests/hook_guards.rs
system crates/stapel-cli/tests/hook_post.rs
system crates/stapel-cli/tests/hook_session.rs
system crates/stapel-cli/tests/hook_tokens.rs
system crates/stapel-cli/tests/hooks_install.rs
system crates/stapel-cli/tests/impact_query.rs
system crates/stapel-cli/tests/import_graph.rs
system crates/stapel-cli/tests/inbox.rs
system crates/stapel-cli/tests/index_query.rs
```
- left out: 109 of 149 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-15: Decision (the person): the ticket covers Rust and TypeScript.
- 2026-12-15: Decision (the person): the Rust indexer is `rust-analyzer scip` from `PATH`, named by a
  command in `.stapel/stapel.toml`; the person installs the component (`rustup component add
  rust-analyzer`).
- 2026-12-15: Decision (the person): SCIP files are read with the crate `scip`, a new dependency of
  `stapel-index`.
- 2026-12-15: Decision (the person): the indexer runs only through the explicit command `stapel index
  --precise`; the answer names its commit and the files changed since.
- 2026-12-15: Decision (agent): of `stapel q`, `refs` answers from the precise index; `impact` gets
  precise dependents only behind `--precise`, for the measurement of promise item 6; its default answer
  changes only after that measurement and a ledger decision.
- 2026-12-16: Decision (the person): the main commit f6d52f9c (the pyramid target near the measured
  shares, ledger 2026-12-15) broke `pilot::target_is_the_program_proposal` of STP-65; step 12 of this
  ticket changes that test to compare the target with the newest pyramid decision of the ledger (AC-19).
- 2026-12-16: Decision (the person): MS-2 (`rust-analyzer scip` 1.93.1 panics on a `tests/common/mod.rs`
  shared by several test crates) is deferred and recorded in the catalogue; a workaround is for a later ticket.
- 2026-12-16: Decision (the person): after step 15 the measurement still removed 0 % of the radius and added 6–30
  files through module symbols (`... brief/`); step 16 leaves module symbols out, then the measurement runs
  again and a ledger decision records what 5.5 gives to 5.4.
- 2026-12-16: Decision (agent): an indexer ended by a signal prints `precise <language>: exited with code
  -1 (<status>)`; not promised.
- 2026-12-16: Decision (agent): in `stapel q impact --precise --json` the test objects have `precise`
  true; `stapel index --precise` does not rebuild the structural index.

## Spec

Terms:

- **Indexer command**: the value of a key of `[precise]` split at runs of white space into words; the
  first word is the program, the others its arguments; each `{output}` inside an argument is replaced. A
  value with no `{output}` in an argument is malformed.
- **Language**: the key of `[precise]`, `rust` or `typescript`; runs, lines and the answer of a file
  that two indexes hold go by that order.
- **Precise store**: the folder `.stapel/index/precise/` of the working tree: `<language>.scip` and
  `<language>.commit` (the full commit id) per language. A **stored index** is a language whose `.scip`
  the reader accepts and whose `.commit` holds 40 or 64 lowercase hex characters and a newline.
- **Short commit**: the first 12 characters of the commit id.
- **Changed file**: a path in `git diff --name-only --no-renames <commit> --` of the working tree, or an
  untracked path that git does not ignore; when the commit object is missing, every file.
- **Precise file**: a file that a document of a stored index names by its `relative_path`, that exists,
  and that is not a changed file of that index. Every other indexed file is **imprecise**.
- **Name of a symbol**: the name of the last descriptor of a SCIP symbol string; a `local` symbol and a
  symbol that does not parse have no name.
- **Definition**: an occurrence whose `symbol_roles` has the bit `Definition` (1). A **known name** is a
  name that some definition of a stored index has.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN the bytes of a SCIP index are read THE reader gives each document's path and, per occurrence, its 1-based start line, its symbol, the name of the symbol and whether it is a definition; a range of three or four numbers gives its first number plus one, an occurrence with a range of another length is left out, and a `local` symbol or one that does not parse has no name. | `scip_read::names_of_definitions` |
| AC-2 | IF the bytes are not a SCIP index (not protobuf, or an index with no document and no metadata) THEN the reader returns an error. | `scip_read::refuses_bytes_that_are_not_scip` |
| AC-3 | IF `[precise]` holds another key than `rust` and `typescript`, a value that is not a string, an empty or white-space value, or a value with no `{output}` in an argument THEN `stapel status` exits 1; stderr holds `precise.<language> must be a command with {output} in an argument` for the empty, white-space and no-`{output}` cases; the other key and the integer are checked by the exit code only. | `cli_config::precise_table` |
| AC-4 | WHEN `stapel index --precise` runs with a valid `[precise]` THE indexer command of each language runs once, holding one slot of the cargo lock, in the top folder of the working tree with a null stdin and its stdout sent to stderr, with `{output}` replaced by `<language>.scip.new` of the precise store; then the run removes `<language>.commit`, renames the new file to `<language>.scip` and writes `<language>.commit` with the commit of `HEAD` at the start of the run; stdout holds `precise <language>: <short commit>, <d> documents, <o> occurrences` per language; the exit code is 0. | `precise::index_runs_the_indexers` |
| AC-5 | IF `stapel index --precise` runs and `[precise]` is absent, or `HEAD` has no commit THEN it exits 1 with `precise: no [precise] table in .stapel/stapel.toml` or `precise: no commit`, and runs no indexer. | `precise::refusals` |
| AC-6 | IF an indexer command cannot start, exits with a code other than 0, writes no file at its output path or writes a file the reader refuses THEN stderr holds `precise <language>: cannot start: <error>`, `precise <language>: exited with code <n>`, `precise <language>: no index written` or `precise <language>: not a SCIP index: <error>`, the other language still runs, the exit code is 1, both stored files of the failed language are byte for byte as before, and no `<language>.scip.new` is left; a `.scip.new` left by an earlier run is removed before the indexer starts. An indexer ended by a signal, and a failure to store the files after a good run, are not promised. | `precise::indexer_failures` |
| AC-7 | WHEN `stapel q refs NAME` runs with a stored index and NAME is a known name THE stdout starts with `precise: <language> at <short commit>, <n> changed files` per stored index, and for each precise file holds one line `path:line text` per line with an occurrence, not a definition, of a symbol that has a definition named exactly NAME; a line that names NAME through another symbol, or only in a comment, is not printed. | `precise::refs_from_the_index` |
| AC-8 | WHEN `stapel q refs NAME` runs with a stored index THE lines of each imprecise file are the structural lines of today for that file (with the definition lines it gives) prefixed with `imprecise `, in path order with the precise lines; a deleted file gives no line; when NAME is not a known name, stderr holds `warning: precise: no definition named <NAME>` and every file is answered so. | `precise::refs_of_changed_files` |
| AC-9 | IF the commit of a stored index is missing from the repository THEN every file is a changed file and every line of `stapel q refs` is prefixed with `imprecise `. | `precise::refs_after_a_lost_commit` |
| AC-10 | WHEN no index is stored THE stdout of `stapel q refs NAME` and of `stapel q refs NAME --json` is byte for byte the same as with no precise store, and a NAME with no line still exits 1 with `no reference to <NAME>`. | `precise::refs_without_an_index` |
| AC-11 | WHEN `stapel q impact --precise PATH...` runs with a stored index THE stdout holds `dependent <path>` for each precise file that references a symbol defined in a PATH or in a file found so, followed transitively, never a PATH itself, in path order, then the test lines of `stapel q impact` for the same PATHs; the definitions of a PATH come from the stored index even when the PATH is changed. A `local` symbol and a module symbol (one whose last descriptor ends with `/`) link no two files. | `precise::impact_dependents`, `precise::local_symbols_link_no_files`, `precise::module_symbols_link_no_files` |
| AC-12 | WHEN `stapel q impact --precise` runs THE dependents that are imprecise files, from the precise index or from the structural answer, are printed as `imprecise dependent <path>` in path order among the `dependent` lines; the walk goes on through a changed file that an index holds, with that file's definitions from the index, and every file found behind it is printed as `imprecise dependent <path>`; a PATH that no stored index holds gives only such lines; the stdout of `stapel q impact` without `--precise` is the same as with no precise store. | `precise::impact_changed_files`, `precise::walk_through_structural_changes` |
| AC-13 | IF `stapel q impact --precise` runs with no stored index THEN it exits 1 with `no precise index: run stapel index --precise`. | `precise::impact_without_an_index` |
| AC-14 | WHEN `--json` is given to `stapel q refs` or `stapel q impact --precise` with a stored index THE array has one object per line of the text answer, each with the field `precise`, false for a line prefixed with `imprecise `, true otherwise; the `precise:` lines go to stderr. | `precise::json_fields` |
| AC-15 | WHEN the stored index is a `typescript` index of TS files THE `stapel q refs` and `stapel q impact --precise` answers of AC-7 and AC-11 hold for them. | `precise::typescript_index` |
| AC-16 | WHEN `stapel init` writes a new `.stapel/stapel.toml` THE file holds the lines `# [precise]`, `# rust = "rust-analyzer scip . --output {output}"` and `# typescript = "scip-typescript index --output {output}"`, and the file loads. | `init::starter_names_precise` |
| AC-17 | WHEN `.stapel/stapel.toml` of this repository is read THE `[precise] rust` is `rust-analyzer scip . --output {output}`, and `.stapel/config/external-states.yml` has a section `scip-indexer`. | `pilot::precise_rust` |
| AC-18 | IF a `.scip` of the store is refused by the reader, its `.commit` is missing or is not 40 or 64 lowercase hex characters THEN `stapel q refs` and `stapel q impact --precise` treat that language as not stored, stderr holds `warning: precise <language>: not used: <cause>`, and the other language still answers. | `precise::unreadable_store` |
| AC-19 | WHEN the tests of this repository run THE tolerance and the ranges of `[pyramid.target]` in `.stapel/stapel.toml` equal those of the newest `decision` record of `.stapel/process-ledger.jsonl` whose note starts with `pyramid target: ` or `pyramid reviewed: `, and `[guards] dir` is `guards`. | `pilot::target_is_the_program_proposal` |

## Test plan

Test files: `crates/stapel-index/tests/scip_read.rs` (library tests of `stapel_index::scip::read`),
`crates/stapel-cli/tests/precise.rs`, `crates/stapel-cli/tests/cli_config.rs`,
`crates/stapel-cli/tests/init.rs`, `crates/stapel-cli/tests/pilot.rs`. The SCIP fixtures are built in
the tests with the crate `scip` (a dev-dependency) and written as bytes; the indexer of the tests is a
shell script in the temporary folder that copies a fixture to its `{output}` argument, or fails in a given
way. The structural index of `precise.rs` uses the grammar library of the dev-dependency, as
`refs_query.rs` does (fake cargo, no nested build). Light tests: `stapel cargo test -j 4 -p stapel-index
--test scip_read -- --test-threads=4` and `stapel cargo test -j 4 -p stapel-cli --test precise --test
cli_config --test init --test pilot --test refs_query --test impact_query -- --test-threads=4`; before each
GREEN also `--test ticket_drift` (the ticket lint) and `--test fixtures` (the private-data test).

| Category | Cases | Tests |
|---|---|---|
| Reader | two documents; a definition and two references of one symbol; two symbols of the same name in different modules; a method (`Type#method().`) and a type (`Type#`); a `local 3` symbol; lines 0-based in SCIP, 1-based out | `scip_read::names_of_definitions` |
| Reader refusal | random bytes; an empty file; a valid protobuf of an empty index | `scip_read::refuses_bytes_that_are_not_scip` |
| Config | another key, an integer, empty, white space, no `{output}`, `{output}` only in the program; a valid table loads | `cli_config::precise_table` |
| Run | both languages; words in order; the folder is the top folder (`pwd`) from a subfolder; empty stdin; indexer stdout not on stapel stdout; stored files and commit; a dirty tree records `HEAD`; waits while every cargo slot is held | `precise::index_runs_the_indexers` |
| Run refusals | no `[precise]`; a repository with no commit; no indexer ran (no record file) | `precise::refusals` |
| Indexer fails | missing program; exit 3; no file written with a stale `.scip.new` from an earlier run present; garbage written; no `.scip.new` left; a failed `rust` with a good `typescript`; the old stored files unchanged | `precise::indexer_failures` |
| Precise refs | a reference through `use`; an external symbol named NAME with no definition left out; a comment with the name left out; the definition line left out; the `precise:` line | `precise::refs_from_the_index` |
| Imprecise refs | an edited file; an untracked file; a file the index does not hold; a deleted file; the order of the lines; a NAME that is no known name (a field) with the warning | `precise::refs_of_changed_files` |
| Lost commit | the stored commit id of a commit that is not in the repository | `precise::refs_after_a_lost_commit` |
| Unreadable store | a truncated `.scip`; a `.commit` of `--output=x`; a `.scip` with no `.commit`; a good `typescript` store next to a bad `rust` one | `precise::unreadable_store` |
| No index | stdout of text and JSON equals the answer of a repository without the store | `precise::refs_without_an_index` |
| Precise impact | a chain A ← B ← C; a cycle A ↔ B (A not its own dependent); a file that names a symbol of A only by name is left out; an edited PATH; the test lines | `precise::impact_dependents` |
| Local symbols | two files that share only `local 0` and `local 1`; neither is a dependent of the other | `precise::local_symbols_link_no_files` |
| Module symbols | `a.rs` defines `m/` and `m/f().`; `b.rs` references only `m/`, `c.rs` references `m/f().`; only `c.rs` is a dependent | `precise::module_symbols_link_no_files` |
| Imprecise impact | an edited dependent; an untracked file that the structural answer names; a PATH no index holds; the default impact unchanged; an unchanged file behind an edited dependent (step 13) | `precise::impact_changed_files`, `precise::impact_dependents` |
| Walk through structural changes | `c.rs` edited to call `a.rs`, found only by the structural answer; `d.rs` calls `c.rs` and is printed as `imprecise dependent` | `precise::walk_through_structural_changes` |
| Impact refusal | `--precise` with no store | `precise::impact_without_an_index` |
| JSON | `refs --json` and `impact --precise --json`, a precise and an imprecise object; the `precise:` line on stderr | `precise::json_fields` |
| TypeScript | a `typescript` fixture of two `.ts` files: refs and impact | `precise::typescript_index` |
| Starter | the commented lines; the starter loads | `init::starter_names_precise` |
| This repository | `[precise] rust`; the section of the catalogue | `pilot::precise_rust` |
| Pyramid target | the tolerance and five ranges against the newest pyramid decision; `[guards] dir` | `pilot::target_is_the_program_proposal` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| library-api | example | `scip_read::names_of_definitions`, `scip_read::refuses_bytes_that_are_not_scip` |
| system | example | `cli_config::precise_table`, `precise::index_runs_the_indexers`, `precise::refusals`, `precise::indexer_failures`, `precise::refs_from_the_index`, `precise::refs_of_changed_files`, `precise::refs_after_a_lost_commit`, `precise::unreadable_store`, `precise::refs_without_an_index`, `precise::impact_dependents`, `precise::local_symbols_link_no_files`, `precise::module_symbols_link_no_files`, `precise::impact_changed_files`, `precise::walk_through_structural_changes`, `precise::impact_without_an_index`, `precise::json_fields`, `precise::typescript_index`, `init::starter_names_precise`, `pilot::precise_rust`, `pilot::target_is_the_program_proposal` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `[precise] rust`, `[precise] typescript` | string | two words, one with `{output}` / any length | absent key: that language does not run; empty or white space: exit 1 | no `{output}` in an argument, not a string, another key: exit 1; quotes: split as plain words, not promised | words byte for byte; every `{output}` of an argument replaced | `cli_config::precise_table`, `precise::index_runs_the_indexers` |
| `--precise` of `stapel index` | flag | — | — | — | — | `precise::index_runs_the_indexers`, `precise::refusals` |
| `--precise` of `stapel q impact` | flag | — | — | with no store: exit 1 | — | `precise::impact_dependents`, `precise::impact_without_an_index` |
| `NAME` of `stapel q refs` | string | one character / not bounded | as STP-47 | as STP-47 | the last descriptor name, byte for byte | `precise::refs_from_the_index` |
| SCIP file | protobuf bytes | an index of one document / not bounded (read whole into memory) | no document and no metadata: refused | not protobuf: refused | lines 0-based in, 1-based out; ranges of three or four numbers, only the start line read; another length left out | `scip_read::names_of_definitions`, `scip_read::refuses_bytes_that_are_not_scip` |
| `.commit` file | 40 or 64 lowercase hex characters and a newline | — | missing or empty: that language not used, warning | other content: not used, warning; a commit not in the repository: every file changed | — | `precise::unreadable_store`, `precise::refs_after_a_lost_commit` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| scip-indexer | not found on `PATH` | exit 1, line, store unchanged | `precise::indexer_failures` |
| scip-indexer | exits non-zero | exit 1, line, store unchanged | `precise::indexer_failures` |
| scip-indexer | exits 0 and writes no file, or not SCIP | exit 1, line, store unchanged | `precise::indexer_failures` |
| scip-indexer | runs for minutes, or hangs | no time limit; not promised | not promised |
| scip-indexer | reads stdin; writes to stdout and stderr | null stdin; its stdout and stderr go to the stderr of stapel | `precise::index_runs_the_indexers` |
| scip-indexer | runs cargo (metadata, build scripts) | the run holds one cargo slot while it runs | `precise::index_runs_the_indexers` |
| scip-indexer | `rust-analyzer scip` 1.93.1 panics when several test crates declare one `tests/common/mod.rs` | exit 1 with `exited with code 101`; not promised | not promised |
| scip-indexer | a stored file cut or edited by hand | that language not used, warning | `precise::unreadable_store` |
| scip-indexer | a `.scip.new` left by a killed run | removed before the indexer starts | `precise::indexer_failures` |
| scip-indexer | paths relative to another root than the top folder | read as top-relative; not promised | not promised |
| scip-indexer | a symbol with no definition in the index (external crate) | left out of the precise answer | `precise::refs_from_the_index` |
| git | dirty tree at the run | `HEAD` recorded; the dirty files are changed files | `precise::index_runs_the_indexers`, `precise::refs_of_changed_files` |
| git | the stored commit gone (rebase, gc) | every file changed | `precise::refs_after_a_lost_commit` |
| git | no commit yet | exit 1 | `precise::refusals` |
| git | renames since the commit | both paths changed (`--no-renames`) | not promised |
| git | paths with spaces or non-UTF-8 bytes | as the structural index | not promised |
| git | linked worktrees | each worktree has its own store | not promised |
| os | two runs of one tree at once | not promised | not promised |

**Review Focus:** a NAME that is a method in SCIP (`Type#name().`) and a free function of the same name
(both have the name; `scip_read::names_of_definitions`); a file that the index holds and that was deleted
since (a changed file with no lines; not promised beyond `precise::refs_of_changed_files`); a SCIP range of
three numbers against four, and of two (`scip_read::names_of_definitions`).

**Author self-check.** Done on 2026-12-15: each promise item maps to criteria (1: AC-4; 2: AC-3, AC-5,
AC-6; 3: AC-1, AC-2, AC-7 to AC-10; 4: AC-11 to AC-13; 5: AC-14; 6: the measurement of the Plan; 7: AC-16,
AC-17; 1 and 2: AC-18), AC-15 proves the TypeScript side, and AC-19 repairs a test of STP-65 (Decisions,
2026-12-16); again after spec review round 1
(2026-12-15).

## Design

### Facts

- F-1: the structural index lives in `.stapel/index/index.json`; `stapel q refs` and `impact`
  (`crates/stapel-cli/src/index.rs`) rebuild it for changed files first (STP-44).
- F-2: `refs` prints `path:line text` with `shown` (trimmed, cut at 200 characters), lines sorted and
  deduplicated per file, files in byte order; `--json` prints one array of `{path, line, text}`.
- F-3: `impact_answer` prints `dependent <path>` from `reach_of`, then `unit`, `test` and `system` lines.
- F-4: config tables use `deny_unknown_fields`, and a config error exits 1 (STP-66 `[editor]`).
- F-5: the file list of the index leaves out `.stapel/index/` (`file_list`).

### Shape

- `crates/stapel-index/Cargo.toml`: dependency `scip` (and the `protobuf` version it needs).
- `crates/stapel-index/src/scip.rs`: `pub fn read(bytes: &[u8]) -> Result<Precise, String>`; `Precise {
  documents: Vec<Document> }`, `Document { path, occurrences: Vec<Occurrence> }`, `Occurrence { line:
  u32, symbol: String, name: Option<String>, definition: bool }`; the name from
  `scip::symbol::parse_symbol`.
- `crates/stapel-core/src/config.rs`: `pub precise: Option<PreciseSettings>` with `rust` and
  `typescript` as `Option<toml::Value>`, `deny_unknown_fields`, the check in `validate`, a method
  `precise_commands(&self, output: &str) -> Vec<(&str, Vec<String>)>`; `starter_toml` gets the
  commented lines.
- `crates/stapel-cli/src/precise.rs`: the run (`std::process::Command`, `current_dir(top)`, output
  `<language>.scip.new` removed first, read, then `.commit` removed, `.scip.new` renamed and `.commit`
  written; under one slot of the cargo lock), the load of the store with its checks, the
  changed files from `git diff` and `git ls-files --others --exclude-standard`, the precise refs and the
  precise dependents.
- `crates/stapel-cli/src/index.rs`: `refs` and `impact_answer` merge the precise lines with the
  structural lines of the other files; `crates/stapel-cli/src/main.rs`: `--precise` on `Index` and on
  `Impact`.

### As built

- `crates/stapel-index/Cargo.toml`: `scip = "0.10.0"` and `protobuf = "=3.7.2"`, a direct dependency for the
  `Message` trait of `Index::parse_from_bytes`.
- `crates/stapel-core/src/config.rs`: `precise: Option<BTreeMap<String, toml::Value>>`, checked in
  `validate`; `PRECISE_COMMENT` in `starter_toml`, its explanation as a trailing comment of the `rust`
  line, since `init::writes_commented_check_otherwise` parses every line after `# [check]`.
- `crates/stapel-cli/src/precise.rs`: `run` takes a slot with the existing `cargo::take`
  (`crates/stapel-cli/src/cargo.rs` is unchanged) and does not rebuild the structural index;
  `load_one` gives no warning when both files of a language are absent; `load_changed` runs `git diff -z
  --name-only --no-renames <commit> --` and lists the untracked files; `load_all`, `refs`, `dependents`
  (transitive over the symbols; a file counts only when it exists and is unchanged) and
  `imprecise_dependents` (structural dependents that no stored index holds unchanged, and changed held
  files that reference the set, then, to a fixed point, the files behind a changed held file, with its
  definitions from the index; step 13; since step 17 every structural dependent that no index holds
  unchanged also seeds the walk). Both walks leave out `local ` symbols (step 15) and module
  symbols, those that end with `/` (step 16); each walk has its own copy of the filter (CR2-1).
- `crates/stapel-cli/src/index.rs`: `refs` prints the `precise:` lines on stdout, or on stderr with
  `--json`; the unknown-name warning keeps the `precise:` lines; `impact_answer` merges the precise and
  imprecise dependents in path order.
- The structural answer gives no definition line for a Rust function; a struct field declaration is a
  structural line.
- `crates/stapel-cli/assets/config/external-states.yml` holds the same `scip-indexer` section as
  `.stapel/config/external-states.yml`, for `init_process::installs_the_catalogues`.
- History: step 2 GREEN names the key in the message (the RED held `<language>` as literal text);
  the GREEN of steps 7 and 8 fix RED fixtures inside the test functions, with `history:` lines; the
  coverage commit of step 6 comes after its GREEN, since a coverage commit may not change helpers of a
  shared test file; steps 4, 5 and 6 found part of their behaviour built by the step before; the GREEN
  of step 15 changes the RED assertion from exit 0 to exit 1 (`nothing depends on src/a.rs`), with a
  `history:` line.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `scip_read::names_of_definitions` |
| AC-2 | `scip_read::refuses_bytes_that_are_not_scip` |
| AC-3 | `cli_config::precise_table` |
| AC-4 | `precise::index_runs_the_indexers` |
| AC-5 | `precise::refusals` |
| AC-6 | `precise::indexer_failures` |
| AC-7 | `precise::refs_from_the_index` |
| AC-8 | `precise::refs_of_changed_files` |
| AC-9 | `precise::refs_after_a_lost_commit` |
| AC-10 | `precise::refs_without_an_index` |
| AC-11 | `precise::impact_dependents`, `precise::local_symbols_link_no_files`, `precise::module_symbols_link_no_files` |
| AC-12 | `precise::impact_changed_files`, `precise::walk_through_structural_changes` |
| AC-13 | `precise::impact_without_an_index` |
| AC-14 | `precise::json_fields` |
| AC-15 | `precise::typescript_index` |
| AC-16 | `init::starter_names_precise` |
| AC-17 | `pilot::precise_rust` |
| AC-18 | `precise::unreadable_store` |
| AC-19 | `pilot::target_is_the_program_proposal` |

## Plan

Route: full (tags `interface`, `data`), auto. Each step names its files by path.

1. The reader (AC-1, AC-2; tests `scip_read::names_of_definitions`,
   `scip_read::refuses_bytes_that_are_not_scip`): RED adds `crates/stapel-index/tests/scip_read.rs` and
   the dev-dependency `scip` in `crates/stapel-index/Cargo.toml`; GREEN adds the dependency and
   `crates/stapel-index/src/scip.rs`, declared in `crates/stapel-index/src/lib.rs`.
2. The `[precise]` table (AC-3; test `cli_config::precise_table`): RED in
   `crates/stapel-cli/tests/cli_config.rs`; GREEN in `crates/stapel-core/src/config.rs`.
3. The run (AC-4; test `precise::index_runs_the_indexers`): RED adds
   `crates/stapel-cli/tests/precise.rs` and the dev-dependency `scip` in `crates/stapel-cli/Cargo.toml`;
   GREEN adds `crates/stapel-cli/src/precise.rs`, `--precise` of `Index` in
   `crates/stapel-cli/src/main.rs`, a slot in `crates/stapel-cli/src/cargo.rs`.
4. Refusals and indexer failures (AC-5, AC-6; tests `precise::refusals`, `precise::indexer_failures`): RED in `crates/stapel-cli/tests/precise.rs`;
   GREEN in `crates/stapel-cli/src/precise.rs`.
5. Precise refs (AC-7, AC-10; tests `precise::refs_from_the_index`, `precise::refs_without_an_index`):
   first a coverage commit `step 5 coverage:` with `precise::refs_without_an_index`, which passes before
   any code; then RED with `precise::refs_from_the_index` in `crates/stapel-cli/tests/precise.rs`; GREEN in `crates/stapel-cli/src/precise.rs` and
   `crates/stapel-cli/src/index.rs`.
6. Changed files and the unreadable store (AC-8, AC-9, AC-18; tests `precise::refs_of_changed_files`,
   `precise::refs_after_a_lost_commit`, `precise::unreadable_store`): RED in `crates/stapel-cli/tests/precise.rs`; GREEN in
   `crates/stapel-cli/src/precise.rs` and `crates/stapel-cli/src/index.rs`.
7. Precise impact (AC-11, AC-13; tests `precise::impact_dependents`,
   `precise::impact_without_an_index`): RED in `crates/stapel-cli/tests/precise.rs`; GREEN in
   `crates/stapel-cli/src/precise.rs`, `crates/stapel-cli/src/index.rs` and `--precise` of `Impact` in
   `crates/stapel-cli/src/main.rs`.
8. Imprecise impact (AC-12; test `precise::impact_changed_files`): RED in
   `crates/stapel-cli/tests/precise.rs`; GREEN in `crates/stapel-cli/src/index.rs`.
9. JSON (AC-14; test `precise::json_fields`): RED in `crates/stapel-cli/tests/precise.rs`; GREEN in
   `crates/stapel-cli/src/index.rs`.
10. TypeScript (AC-15; test `precise::typescript_index`): the test in
    `crates/stapel-cli/tests/precise.rs`; when it passes before any code it is a coverage commit of its
    own (`step 10 coverage:`), else RED and GREEN in `crates/stapel-cli/src/precise.rs`.
11. The starter, the catalogue and this repository (AC-16, AC-17; tests `init::starter_names_precise`,
    `pilot::precise_rust`): RED in `crates/stapel-cli/tests/init.rs` and `crates/stapel-cli/tests/pilot.rs`;
    GREEN in `crates/stapel-core/src/config.rs` (`starter_toml`), `.stapel/config/external-states.yml`
    (section `scip-indexer` with the dimensions of the External states table), `.stapel/stapel.toml`
    (`[precise] rust`) and `crates/stapel-cli/assets/skill.md` (one line on `stapel index --precise`),
    then `stapel init` for the installed skill.
12. The pyramid target test (AC-19; test `pilot::target_is_the_program_proposal`): one commit
    `step 12 coverage:` changes the test in `crates/stapel-cli/tests/pilot.rs` to read the newest pyramid
    decision of the ledger; it passes with no code change, since the data changed in main.
13. Fix step of code review round 1 (XR1-1; test `precise::impact_dependents`):
    RED changes the last block of `precise::impact_dependents` in `crates/stapel-cli/tests/precise.rs`, so
    that the unchanged c.rs behind the edited b.rs is `imprecise dependent src/c.rs`; GREEN in
    `crates/stapel-cli/src/precise.rs` (`dependents` walks on through changed held files).
14. Fix step of code review round 1 (XR1-3; test `precise::indexer_failures`): RED changes
    `precise::indexer_failures` in `crates/stapel-cli/tests/precise.rs` to assert that the garbage case
    prints `not a SCIP index: ` once; GREEN in `crates/stapel-cli/src/precise.rs` (`run_one`).
15. Fix step of the measurement (MS-1, MS-2; test `precise::local_symbols_link_no_files`): RED adds the
    test to `crates/stapel-cli/tests/precise.rs`; GREEN in `crates/stapel-cli/src/precise.rs` leaves out
    `local ` symbols in `dependents` and `imprecise_dependents`, and adds the row of the rust-analyzer panic
    to the `scip-indexer` section of `.stapel/config/external-states.yml` and
    `crates/stapel-cli/assets/config/external-states.yml`. Then the orchestrator measures again.
16. Fix step of the second measurement (MS-1; test `precise::module_symbols_link_no_files`): RED adds the
    test to `crates/stapel-cli/tests/precise.rs`; GREEN in `crates/stapel-cli/src/precise.rs` leaves out
    module symbols in `dependents` and `imprecise_dependents`. Then the orchestrator measures again.
17. Fix step of code review round 2 (XR2-1; test `precise::walk_through_structural_changes`): RED adds the
    test to `crates/stapel-cli/tests/precise.rs`; GREEN in `crates/stapel-cli/src/precise.rs`
    (`imprecise_dependents` puts the changed held files of the structural part into the walk).

After step 11 and before code review the orchestrator measures (promise item 6): the person installs
`rust-analyzer` (`rustup component add rust-analyzer`); for STP-62, STP-65 and STP-66, a temporary
worktree at the base commit of the ticket with `[precise] rust` added, `stapel index --precise` of the
branch binary, one ticket after another, and `stapel q impact` and `stapel q impact --precise` of the changed `.rs` source files of
the ticket; Review records the commits, the file lists, the two counts of `dependent` lines and the share
removed, with the run time of the indexer.

## Review

Measurement (promise item 6), 2026-12-16, `rust-analyzer` 1.93.1, the branch binary. For each ticket: a
temporary worktree at its base commit, `[precise] rust` added and the `tests` folders removed (MS-2: the
indexer panics on a shared `tests/common/mod.rs`), `stapel index --precise`, then `stapel q impact` and
`stapel q impact --precise` on the changed `.rs` files that exist at the base. Counts are `dependent` lines.

| Ticket | Base | Files | Indexer | Structural | Precise, before step 15 | After step 15 | After step 16 |
|---|---|---|---|---|---|---|---|
| STP-62 | 44558635 | `stapel-cli/src/brief.rs`, `stapel-cli/src/next.rs`, `stapel-core/src/brief.rs` | 17 s | 46 | 73 | 55 | 46 |
| STP-65 | d30e1798 | `stapel-cli/src/main.rs` (`table_props.rs` is new in STP-65) | 18 s | 0 | 77 | 30 | 0 |
| STP-66 | 245b2282 | `stapel-cli/src/page.rs`, `stapel-core/src/config.rs`, `stapel-core/src/page.rs`, `stapel-lsp/src/lib.rs` | 17 s | 52 | 75 | 58 | 53 |

After step 16 the precise answer holds every structural dependent and removes none: the share removed is
0 % on all three tickets. The one extra line of STP-66 is `table_props.rs`, a `#[cfg(test)]` module that
both answers already list as `unit`. Steps 15 and 16 came from this measurement (MS-1: `local` and module
symbols linked unrelated files). For Rust in this repository the structural index after 5.2f is already
exact at file level. A ledger decision of 2026-12-16 records that 5.5 gives only the precise references
for 5.4.

Reviewers: spec review round 1 (external); code review rounds 1, 2 and 3 (stapel-reviewer,
stapel-external-reviewer on Opus, stapel-drift on the whole ticket); the stand round is the measurement.
Round 1 gave fix steps 13 and 14 (XR1-1, XR1-3), the measurement gave 15 and 16 (MS-1), round 2 gave 17
(XR2-1). Round 3 found no HIGH or MEDIUM finding.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 0 | 9 | 4 | 0 | defer 1, patch 12 |
| code-review | 1 | drift, external, reviewer | 0 | 2 | 9 | 0 | defer 2, no-change 6, patch 3 |
| code-review | 2 | drift, external, reviewer | 0 | 1 | 10 | 0 | open 10, patch 1 |
| code-review | 3 | drift, external, reviewer | 0 | 0 | 4 | 0 | open 4 |
| code-review | stand | orchestrator | 1 | 1 | 0 | 0 | defer 1, patch 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | dd2d386 | 2026-12-16T09:24:48Z | pass 10 |
| head | pass | 0984473 | 2026-12-16T16:19:44Z | cached 14, pass 1 |
<!-- stapel:review:end -->

## Summary

`stapel index --precise` runs the SCIP indexers of `[precise]` and stores each index with the commit it is
current for; `stapel q refs` answers from it and marks the lines of changed files `imprecise`;
`stapel q impact --precise` walks the precise references and the changed files. Rust and TypeScript.

The measurement on STP-62, STP-65 and STP-66 found that the precise impact removes 0 % of the structural
radius once `local` and module symbols are left out, so 5.5 gives only the precise references for 5.4
(ledger decision of 2026-12-16).

For the person to decide at the close or in a later ticket:

- MS-2 (deferred): `rust-analyzer scip` 1.93.1 panics on this repository (a `tests/common/mod.rs` shared
  by several test crates), so the configured `[precise] rust` exits 1 here; a workaround is an index of a
  copy without test folders.
- SR1-9 (deferred, outside): the measurement counts only `dependent` lines; the test fan-out of STP-49 is
  not measured.
- CR1-1, XR1-4 (deferred): a precise dependent that is a test file prints as `dependent` and as a test
  line; with one index lost and one current, a path can print as both `dependent` and `imprecise
  dependent`.
- Round 2 and 3 LOW findings: CR2-1 (the symbol filter in two copies), CR2-2 (TypeScript not measured on
  a real index), CR2-3 (a failed rename leaves no `.commit`), XR2-3 and XR3-2 (the walk stops at a file
  no index holds), XR2-4 (glob re-exports lose their declaring file), XR2-5 (measurement caveats),
  XR2-7 (query cost not measured), DR2-1 (no two-hop test), CR3-1 (stale definitions of a changed file),
  XR3-1 (the doc comment of `imprecise_dependents` predates step 17).
- Agent decisions of 2026-12-16 in Decisions: the signal exit line and the JSON test objects.
